"""Exercise every blueprint endpoint, revision rule, and input boundary."""

import pytest


def test_empty_health_and_lists(client):
    assert client.get("/health").get_json() == {"status": "ok", "notes": 0}
    assert client.get("/notes").get_json() == {"items": [], "total": 0, "offset": 0, "limit": 20}
    assert client.get("/tags").get_json() == {"items": []}


def test_note_crud_and_etags(client):
    response = client.post("/notes", json={"title": "  Checklist  ", "body": "Keep spaces.\n", "tags": ["Work", "api", " work "]})
    assert response.status_code == 201
    assert response.headers["Location"] == "/notes/1"
    assert response.headers["ETag"] == '"1"'
    note = response.get_json()
    assert note == {
        "id": 1,
        "title": "Checklist",
        "body": "Keep spaces.\n",
        "tags": ["api", "work"],
        "archived": False,
        "revision": 1,
        "created_at": "2025-01-02T12:00:00+00:00",
        "updated_at": "2025-01-02T12:00:00+00:00",
    }
    fetched = client.get("/notes/1")
    assert fetched.get_json() == note
    assert fetched.headers["ETag"] == '"1"'
    patched = client.patch("/notes/1", json={"revision": 1, "title": "Finished", "body": "", "tags": [], "archived": True})
    assert patched.status_code == 200
    assert patched.headers["ETag"] == '"2"'
    updated = patched.get_json()
    assert (updated["title"], updated["body"], updated["tags"], updated["archived"], updated["revision"]) == ("Finished", "", [], True, 2)
    assert updated["created_at"] == note["created_at"]
    assert client.get("/health").get_json()["notes"] == 1
    assert client.get("/notes").get_json()["total"] == 0
    assert client.get("/notes?archived=true").get_json()["total"] == 1
    removed = client.delete("/notes/1?revision=2")
    assert removed.status_code == 204
    assert removed.data == b""
    assert client.get("/notes/1").status_code == 404
    assert client.delete("/notes/1?revision=2").status_code == 404
    assert client.get("/health").get_json()["notes"] == 0


def test_create_defaults(client):
    created = client.post("/notes", json={"title": "Small note"})
    assert created.status_code == 201
    note = created.get_json()
    assert (note["body"], note["tags"], note["archived"], note["revision"]) == ("", [], False, 1)


def test_filters_pagination_and_tag_counts(client, sample_data):
    for body in sample_data["notes"]:
        assert client.post("/notes", json=body).status_code == 201
    page = client.get("/notes", query_string={"q": "API", "tag": "WORK", "offset": 1, "limit": 1}).get_json()
    assert (page["total"], page["offset"], page["limit"]) == (2, 1, 1)
    assert [item["title"] for item in page["items"]] == ["Release notes"]
    assert client.get("/notes?archived=all").get_json()["total"] == 3
    archived = client.get("/notes?archived=true").get_json()
    assert [item["title"] for item in archived["items"]] == ["Old draft"]
    assert client.get("/notes?offset=99").get_json()["items"] == []
    assert client.get("/notes?q=unmatched").get_json()["total"] == 0
    assert client.get("/tags").get_json() == {"items": [
        {"name": "api", "count": 1}, {"name": "work", "count": 2}, {"name": "writing", "count": 1},
    ]}
    assert client.get("/tags?archived=true").get_json() == {"items": [{"name": "archive", "count": 1}]}
    assert len(client.get("/tags?archived=all").get_json()["items"]) == 4
    assert client.patch("/notes/1", json={"revision": 1, "tags": ["new"]}).status_code == 200
    assert client.delete("/notes/2?revision=1").status_code == 204
    assert client.get("/tags").get_json() == {"items": [{"name": "new", "count": 1}]}


def test_revision_conflicts_do_not_change_or_delete_notes(client, note):
    assert client.patch("/notes/1", json={"revision": 1, "body": "Latest"}).status_code == 200
    for response in [
        client.patch("/notes/1", json={"revision": 1, "body": "Stale"}),
        client.delete("/notes/1?revision=1"),
    ]:
        assert response.status_code == 409
        assert response.get_json()["error"] == {
            "code": "revision_conflict",
            "message": "The note changed. Read it again before writing.",
            "details": {"current_revision": 2},
        }
    current = client.get("/notes/1").get_json()
    assert (current["body"], current["revision"]) == ("Latest", 2)


@pytest.mark.parametrize("method", ["get", "patch", "delete"])
def test_missing_note(client, method):
    kwargs = {"json": {"revision": 1, "title": "New"}} if method == "patch" else {}
    path = "/notes/999?revision=1" if method == "delete" else "/notes/999"
    response = getattr(client, method)(path, **kwargs)
    assert response.status_code == 404
    assert response.get_json()["error"]["code"] == "note_not_found"


@pytest.mark.parametrize("body", [
    {}, [], None, {"title": " "}, {"title": "x" * 121}, {"title": 1},
    {"title": "x", "body": None}, {"title": "x", "body": "x" * 10001},
    {"title": "x", "tags": "work"}, {"title": "x", "tags": [" "]},
    {"title": "x", "tags": [1]}, {"title": "x", "tags": ["x" * 33]},
    {"title": "x", "tags": ["tag"] * 9}, {"title": "x", "archived": 1},
    {"title": "x", "archived": None}, {"title": "x", "revision": 1},
    {"title": "x", "unexpected": True},
])
def test_create_validation(client, body):
    # Native clients omit a body for json=None, so send JSON null explicitly.
    kwargs = {"data": "null", "content_type": "application/json"} if body is None else {"json": body}
    response = client.post("/notes", **kwargs)
    assert response.status_code == 422
    assert response.get_json()["error"]["code"] == "validation_error"
    assert client.get("/health").get_json()["notes"] == 0


@pytest.mark.parametrize("body", [
    {}, {"title": "Missing revision"}, {"revision": 1},
    {"revision": True, "body": "x"}, {"revision": "1", "body": "x"},
    {"revision": 0, "body": "x"}, {"revision": 2147483648, "body": "x"},
    {"revision": 1, "title": None}, {"revision": 1, "body": None},
    {"revision": 1, "tags": None}, {"revision": 1, "archived": "false"},
    {"revision": 1, "id": 5},
])
def test_patch_validation_leaves_note_unchanged(client, note, body):
    response = client.patch("/notes/1", json=body)
    assert response.status_code == 422
    assert response.get_json()["error"]["code"] == "validation_error"
    assert client.get("/notes/1").get_json() == note


@pytest.mark.parametrize("query", [
    "limit=0", "limit=101", "limit=1.5", "offset=-1", "offset=1000001", "offset=99999999999999999999",
    "archived=maybe", "tag=", "unknown=1", "limit=1&limit=2",
])
def test_invalid_list_queries(client, query):
    response = client.get(f"/notes?{query}")
    assert response.status_code == 400
    assert response.get_json()["error"]["code"] == "invalid_query"


@pytest.mark.parametrize("query", ["", "?revision=0", "?revision=-1", "?revision=one", "?revision=1&revision=1", "?revision=1&extra=x"])
def test_delete_requires_valid_revision(client, note, query):
    response = client.delete(f"/notes/1{query}")
    assert response.status_code == 400
    assert client.get("/notes/1").get_json() == note


@pytest.mark.parametrize("query", ["archived=invalid", "q=x", "archived=all&archived=true"])
def test_tag_query_validation(client, query):
    response = client.get(f"/tags?{query}")
    assert response.status_code == 400
    assert response.get_json()["error"]["code"] == "invalid_query"


def test_json_transport_errors_and_request_limit(client):
    missing_type = client.post("/notes", data='{"title":"Wrong type"}')
    assert missing_type.status_code == 415
    assert missing_type.get_json()["error"]["code"] == "unsupported_media_type"
    malformed = client.post("/notes", data="{", content_type="application/json")
    assert malformed.status_code == 400
    assert malformed.get_json()["error"]["code"] == "bad_request"
    oversized = client.post("/notes", data="x" * 17000, content_type="application/json")
    assert oversized.status_code == 413
    assert oversized.is_json
    assert client.get("/health").get_json()["notes"] == 0


def test_native_http_errors_are_json_and_preserve_allow(client):
    missing = client.get("/unknown")
    assert missing.status_code == 404
    assert missing.get_json()["error"]["code"] == "not_found"
    wrong_method = client.put("/notes", json={"title": "No route"})
    assert wrong_method.status_code == 405
    assert wrong_method.get_json()["error"]["code"] == "method_not_allowed"
    assert {"GET", "POST"} <= set(wrong_method.headers["Allow"].split(", "))
