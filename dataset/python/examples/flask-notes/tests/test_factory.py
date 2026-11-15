"""Verify app isolation, configuration, safe snapshots, and atomic revisions."""

from concurrent.futures import ThreadPoolExecutor
from threading import Barrier

from notes import create_app
from notes.errors import APIError


def test_app_instances_are_isolated():
    first_app, second_app = create_app({"TESTING": True}), create_app({"TESTING": True})
    assert first_app.extensions["note_store"] is not second_app.extensions["note_store"]
    first, second = first_app.test_client(), second_app.test_client()
    assert first.post("/notes", json={"title": "First", "tags": ["first"]}).get_json()["id"] == 1
    assert second.get("/notes").get_json()["items"] == []
    assert second.get("/notes/1").status_code == 404
    assert second.get("/tags").get_json()["items"] == []
    assert second.post("/notes", json={"title": "Second"}).get_json()["id"] == 1
    assert second.delete("/notes/1?revision=1").status_code == 204
    assert first.get("/notes/1").get_json()["title"] == "First"
    assert first.get("/health").get_json()["notes"] == 1


def test_factory_accepts_explicit_store_and_configuration(store):
    app = create_app({"TESTING": True, "MAX_CONTENT_LENGTH": 64}, store=store)
    assert app.extensions["note_store"] is store
    with app.test_client() as client:
        assert client.post("/notes", json={"title": "Injected"}).status_code == 201
        assert store.count() == 1
        response = client.post("/notes", data="x" * 65, content_type="application/json")
        assert response.status_code == 413
        assert response.is_json


def test_response_snapshots_do_not_expose_mutable_store_state(client, note, store):
    snapshot = store.get(note["id"]).to_dict()
    snapshot["tags"].append("injected")
    snapshot["title"] = "Changed outside the store"
    assert client.get(f"/notes/{note['id']}").get_json() == note


def test_competing_writes_accept_only_one_revision(store):
    note = store.create(title="Original", body="", tags=(), archived=False)
    barrier = Barrier(2)

    def write(title):
        barrier.wait(timeout=5)
        try:
            updated = store.update(note.id, revision=1, changes={"title": title})
            return updated.revision
        except APIError as error:
            return error.status

    with ThreadPoolExecutor(max_workers=2) as executor:
        futures = [executor.submit(write, title) for title in ["First writer", "Second writer"]]
        results = [future.result(timeout=10) for future in futures]
    assert sorted(results) == [2, 409]
    current = store.get(note.id)
    assert current.revision == 2
    assert current.title in {"First writer", "Second writer"}
