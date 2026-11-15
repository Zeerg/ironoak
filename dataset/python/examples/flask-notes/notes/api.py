"""Serve note CRUD, filtered lists, tag counts, and health through a blueprint."""

from typing import cast

from flask import Blueprint, Response, current_app, jsonify, url_for

from .storage import Note, NoteStore
from .validation import create_fields, delete_revision, json_object, list_query, patch_fields, tag_query

blueprint = Blueprint("notes", __name__)


def store() -> NoteStore:
    return cast(NoteStore, current_app.extensions["note_store"])


def note_response(note: Note, *, status: int = 200) -> Response:
    response = jsonify(note.to_dict())
    response.status_code = status
    response.set_etag(str(note.revision))
    return response


@blueprint.get("/health")
def health() -> Response:
    return jsonify(status="ok", notes=store().count())


@blueprint.post("/notes")
def create_note() -> Response:
    note = store().create(**create_fields(json_object()))
    response = note_response(note, status=201)
    response.headers["Location"] = url_for("notes.get_note", note_id=note.id)
    return response


@blueprint.get("/notes")
def list_notes() -> Response:
    query = list_query()
    notes, total = store().list_notes(**query)
    return jsonify(
        items=[note.to_dict() for note in notes],
        total=total,
        offset=query["offset"],
        limit=query["limit"],
    )


@blueprint.get("/notes/<int:note_id>")
def get_note(note_id: int) -> Response:
    return note_response(store().get(note_id))


@blueprint.patch("/notes/<int:note_id>")
def update_note(note_id: int) -> Response:
    changes, revision = patch_fields(json_object())
    return note_response(store().update(note_id, revision=revision, changes=changes))


@blueprint.delete("/notes/<int:note_id>")
def delete_note(note_id: int) -> Response:
    store().delete(note_id, revision=delete_revision())
    return Response(status=204)


@blueprint.get("/tags")
def list_tags() -> Response:
    return jsonify(items=store().tag_counts(archived=tag_query()))
