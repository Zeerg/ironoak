"""Exercise nested task routes and all task filters."""

import pytest


def test_task_crud_and_nullable_due_date(client, project, sample_data):
    base = f"/projects/{project['id']}/tasks"
    created = client.post(base, json=sample_data["tasks"][0])
    assert created.status_code == 201
    task = created.json()
    assert task == {
        "id": 1,
        "project_id": project["id"],
        "title": "Review API changes",
        "description": "",
        "priority": 5,
        "status": "todo",
        "due_date": "2025-02-01",
        "created_at": "2025-01-02T12:00:00Z",
        "updated_at": "2025-01-02T12:00:00Z",
    }
    assert created.headers["location"] == f"{base}/1"
    assert client.get(f"{base}/1").json() == task
    patched = client.patch(
        f"{base}/1", json={"title": "  Reviewed  ", "description": "Complete", "status": "done", "priority": 1, "due_date": None}
    )
    assert patched.status_code == 200
    assert patched.json()["title"] == "Reviewed"
    assert patched.json()["status"] == "done"
    assert patched.json()["priority"] == 1
    assert patched.json()["due_date"] is None
    assert client.get("/health").json()["tasks"] == 1
    removed = client.delete(f"{base}/1")
    assert removed.status_code == 204
    assert removed.content == b""
    assert client.get(f"{base}/1").status_code == 404
    assert client.delete(f"{base}/1").status_code == 404


def test_task_filters_and_pagination(client, project, sample_data):
    base = f"/projects/{project['id']}/tasks"
    for body in sample_data["tasks"]:
        assert client.post(base, json=body).status_code == 201
    assert client.post(base, json={"title": "Review tests", "priority": 5}).status_code == 201
    page = client.get(base, params={"q": "REVIEW", "status": "todo", "priority": 5, "limit": 1, "offset": 1}).json()
    assert (page["total"], page["offset"], page["limit"]) == (2, 1, 1)
    assert [item["title"] for item in page["items"]] == ["Review tests"]
    assert client.get(base, params={"status": "in_progress"}).json()["total"] == 1
    assert client.get(base, params={"priority": 1}).json()["total"] == 0
    assert client.get(base, params={"offset": 99}).json()["items"] == []
    task_id = client.post(base, json={"title": "Other", "description": "Searchable detail"}).json()["id"]
    found = client.get(base, params={"q": "searchable"}).json()
    assert [item["id"] for item in found["items"]] == [task_id]


@pytest.mark.parametrize("method", ["get", "patch", "delete"])
def test_task_cannot_cross_project_boundary(client, project, method):
    other = client.post("/projects", json={"name": "Other project"}).json()
    task = client.post(f"/projects/{project['id']}/tasks", json={"title": "Private to parent"}).json()
    path = f"/projects/{other['id']}/tasks/{task['id']}"
    kwargs = {"json": {"title": "Changed"}} if method == "patch" else {}
    response = getattr(client, method)(path, **kwargs)
    assert response.status_code == 404
    assert response.json()["error"]["code"] == "task_not_found"
    assert client.get(f"/projects/{other['id']}/tasks").json()["total"] == 0
    assert client.get(f"/projects/{project['id']}/tasks/{task['id']}").json() == task


def test_archived_project_rejects_new_tasks_but_allows_cleanup(client, project):
    base = f"/projects/{project['id']}/tasks"
    task = client.post(base, json={"title": "Existing"}).json()
    assert client.patch(f"/projects/{project['id']}", json={"archived": True}).status_code == 200
    response = client.post(base, json={"title": "Rejected"})
    assert response.status_code == 409
    assert response.json()["error"]["code"] == "project_archived"
    assert client.patch(f"{base}/{task['id']}", json={"status": "done"}).status_code == 200
    assert client.delete(f"{base}/{task['id']}").status_code == 204


@pytest.mark.parametrize("method,suffix,body", [
    ("get", "", None), ("post", "", {"title": "Missing parent"}),
    ("get", "/1", None), ("patch", "/1", {"title": "New"}), ("delete", "/1", None),
])
def test_task_routes_require_existing_project(client, method, suffix, body):
    kwargs = {"json": body} if body is not None else {}
    response = getattr(client, method)(f"/projects/999/tasks{suffix}", **kwargs)
    assert response.status_code == 404
    assert response.json()["error"]["code"] == "project_not_found"


@pytest.mark.parametrize("method", ["get", "patch", "delete"])
def test_missing_task(client, project, method):
    kwargs = {"json": {"title": "New"}} if method == "patch" else {}
    response = getattr(client, method)(f"/projects/{project['id']}/tasks/999", **kwargs)
    assert response.status_code == 404
    assert response.json()["error"]["code"] == "task_not_found"


@pytest.mark.parametrize("body", [
    {}, {"title": " "}, {"title": "x", "priority": 0}, {"title": "x", "priority": 6},
    {"title": "x", "priority": True}, {"title": "x", "priority": "3"},
    {"title": "x", "status": "blocked"}, {"title": "x", "due_date": "2025-02-30"},
    {"title": "x", "unexpected": 1},
])
def test_task_create_validation(client, project, body):
    response = client.post(f"/projects/{project['id']}/tasks", json=body)
    assert response.status_code == 422
    assert client.get("/health").json()["tasks"] == 0


@pytest.mark.parametrize("body", [
    {}, {"title": None}, {"description": None}, {"status": None}, {"priority": None},
    {"title": " "}, {"priority": 1.5}, {"due_date": "not-a-date"}, {"project_id": 2},
])
def test_task_patch_validation(client, project, body):
    base = f"/projects/{project['id']}/tasks"
    task = client.post(base, json={"title": "Unchanged"}).json()
    response = client.patch(f"{base}/{task['id']}", json=body)
    assert response.status_code == 422
    assert client.get(f"{base}/{task['id']}").json() == task


@pytest.mark.parametrize("suffix", [
    "?status=invalid", "?priority=0", "?priority=6", "?limit=0", "?limit=101", "?offset=-1", "/0",
])
def test_task_query_and_path_validation(client, project, suffix):
    assert client.get(f"/projects/{project['id']}/tasks{suffix}").status_code == 422
