"""Validate JSON bodies and bounded query arguments without coercing types."""

from typing import Any

from flask import request

from .errors import APIError


def json_object() -> dict[str, Any]:
    if not request.is_json:
        raise APIError(415, "unsupported_media_type", "Use an application/json request body.")
    payload = request.get_json()
    if not isinstance(payload, dict):
        raise APIError(422, "validation_error", "The request body must be a JSON object.")
    return payload


def _validate(payload: dict[str, Any], *, partial: bool) -> dict[str, Any]:
    allowed = {"title", "body", "tags", "archived"}
    if partial:
        allowed.add("revision")
    errors: dict[str, str] = {}
    changes: dict[str, Any] = {}
    unknown = payload.keys() - allowed
    if unknown:
        errors["unknown"] = f"Unknown fields: {', '.join(sorted(unknown))}."

    if "title" in payload or not partial:
        title = payload.get("title")
        if not isinstance(title, str) or not 1 <= len(title.strip()) <= 120:
            errors["title"] = "Use a nonblank string with at most 120 characters."
        else:
            changes["title"] = title.strip()

    if "body" in payload or not partial:
        body = payload.get("body", "")
        if not isinstance(body, str) or len(body) > 10000:
            errors["body"] = "Use a string with at most 10000 characters."
        else:
            changes["body"] = body

    if "tags" in payload or not partial:
        tags = payload.get("tags", [])
        if not isinstance(tags, list) or len(tags) > 8 or any(
            not isinstance(tag, str) or not 1 <= len(tag.strip().lower()) <= 32 for tag in tags
        ):
            errors["tags"] = "Use at most eight nonblank string tags, each at most 32 characters."
        else:
            changes["tags"] = tuple(sorted({tag.strip().lower() for tag in tags}))

    if "archived" in payload or not partial:
        archived = payload.get("archived", False)
        if type(archived) is not bool:
            errors["archived"] = "Use a JSON boolean."
        else:
            changes["archived"] = archived

    if partial:
        revision = payload.get("revision")
        if type(revision) is not int or not 1 <= revision <= 2147483647:
            errors["revision"] = "Use the current positive integer revision."
        if not changes:
            errors["changes"] = "Supply at least one note field."

    if errors:
        raise APIError(422, "validation_error", "The request body is invalid.", details={"fields": errors})
    return changes


def create_fields(payload: dict[str, Any]) -> dict[str, Any]:
    return _validate(payload, partial=False)


def patch_fields(payload: dict[str, Any]) -> tuple[dict[str, Any], int]:
    return _validate(payload, partial=True), payload["revision"]


def _only_query(allowed: set[str]) -> None:
    for key in request.args:
        if key not in allowed or len(request.args.getlist(key)) != 1:
            raise APIError(400, "invalid_query", "Use only supported, nonrepeated query arguments.")


def _integer(name: str, default: str, minimum: int, maximum: int) -> int:
    value = request.args.get(name, default)
    if not value.isascii() or not value.isdecimal() or len(value) > 10:
        raise APIError(400, "invalid_query", f"{name} must be a decimal integer.")
    number = int(value)
    if not minimum <= number <= maximum:
        raise APIError(400, "invalid_query", f"{name} must be between {minimum} and {maximum}.")
    return number


def _archived() -> bool | None:
    value = request.args.get("archived", "false")
    if value not in {"true", "false", "all"}:
        raise APIError(400, "invalid_query", "archived must be true, false, or all.")
    return {"true": True, "false": False, "all": None}[value]


def list_query() -> dict[str, Any]:
    _only_query({"q", "tag", "archived", "offset", "limit"})
    q = request.args.get("q", "").strip()
    tag = request.args.get("tag")
    if len(q) > 120:
        raise APIError(400, "invalid_query", "q must have at most 120 characters.")
    if tag is not None:
        tag = tag.strip().lower()
        if not 1 <= len(tag) <= 32:
            raise APIError(400, "invalid_query", "tag must have between 1 and 32 characters.")
    return {
        "q": q,
        "tag": tag,
        "archived": _archived(),
        "offset": _integer("offset", "0", 0, 1000000),
        "limit": _integer("limit", "20", 1, 100),
    }


def tag_query() -> bool | None:
    _only_query({"archived"})
    return _archived()


def delete_revision() -> int:
    _only_query({"revision"})
    if "revision" not in request.args:
        raise APIError(400, "invalid_query", "Supply the current revision before deletion.")
    return _integer("revision", "0", 1, 2147483647)
