"""Exercise project routes, validation, conflicts, and deletion rules."""

import pytest


def test_health_and_openapi(client):
    assert client.get("/health").json() == {"status": "ok", "projects": 0, "tasks": 0}
    schema = client.get("/openapi.json")
    assert schema.status_code == 200
    paths = schema.json()["paths"]
    assert set(paths) == {
        "/health",
        "/projects",
        "/projects/{project_id}",
        "/projects/{project_id}/tasks",
        "/projects/{project_id}/tasks/{task_id}",
    }
    assert set(paths["/projects/{project_id}"]) == {"get", "patch", "delete"}


def test_project_crud(client):
    created = client.post("/projects", json={"name": "  Planning  ", "description": "  Roadmap  "})
    assert created.status_code == 201
    assert created.headers["location"] == "/projects/1"
    project = created.json()
    assert project == {
        "id": 1,
        "name": "Planning",
        "description": "Roadmap",
        "archived": False,
        "created_at": "2025-01-02T12:00:00Z",
        "updated_at": "2025-01-02T12:00:00Z",
    }
    assert client.get("/projects/1").json() == project
    patched = client.patch("/projects/1", json={"name": "Delivery", "description": "", "archived": True})
    assert patched.status_code == 200
    assert patched.json()["name"] == "Delivery"
    assert patched.json()["description"] == ""
    assert patched.json()["archived"] is True
    assert client.get("/health").json()["projects"] == 1
    removed = client.delete("/projects/1")
    assert removed.status_code == 204
    assert removed.content == b""
    assert client.get("/projects/1").status_code == 404


def test_project_filters_and_pagination(client):
    for name, description in [("Alpha", "release"), ("Beta", "release"), ("Gamma", "other")]:
        assert client.post("/projects", json={"name": name, "description": description}).status_code == 201
    assert client.patch("/projects/2", json={"archived": True}).status_code == 200
    page = client.get("/projects", params={"q": "RELEASE", "offset": 1, "limit": 1}).json()
    assert (page["total"], page["offset"], page["limit"]) == (2, 1, 1)
    assert [item["name"] for item in page["items"]] == ["Beta"]
    active = client.get("/projects", params={"archived": "false"}).json()
    assert [item["name"] for item in active["items"]] == ["Alpha", "Gamma"]
    archived = client.get("/projects", params={"archived": "true"}).json()
    assert [item["name"] for item in archived["items"]] == ["Beta"]
    assert client.get("/projects?offset=99").json()["items"] == []
    assert client.get("/projects?q=missing").json()["total"] == 0


def test_duplicate_names_are_atomic(client, project):
    duplicate = client.post("/projects", json={"name": f"  {project['name'].upper()}  "})
    assert duplicate.status_code == 409
    assert duplicate.json()["error"]["code"] == "duplicate_project"
    other = client.post("/projects", json={"name": "Other"}).json()
    conflict = client.patch(f"/projects/{other['id']}", json={"name": project["name"]})
    assert conflict.status_code == 409
    assert client.get(f"/projects/{other['id']}").json()["name"] == "Other"
    assert client.patch(f"/projects/{project['id']}", json={"name": project["name"]}).status_code == 200
    assert client.get("/projects").json()["total"] == 2


def test_project_delete_requires_explicit_cascade(client, project):
    project_id = project["id"]
    assert client.post(f"/projects/{project_id}/tasks", json={"title": "Keep me"}).status_code == 201
    response = client.delete(f"/projects/{project_id}")
    assert response.status_code == 409
    assert response.json()["error"]["code"] == "project_not_empty"
    assert client.get("/health").json() == {"status": "ok", "projects": 1, "tasks": 1}
    assert client.delete(f"/projects/{project_id}?cascade=true").status_code == 204
    assert client.get("/health").json() == {"status": "ok", "projects": 0, "tasks": 0}


@pytest.mark.parametrize("method", ["get", "patch", "delete"])
def test_missing_project(client, method):
    kwargs = {"json": {"name": "New name"}} if method == "patch" else {}
    response = getattr(client, method)("/projects/999", **kwargs)
    assert response.status_code == 404
    assert response.json() == {
        "error": {"code": "project_not_found", "message": "The project does not exist."}
    }


@pytest.mark.parametrize(
    "body",
    [{}, {"name": "   "}, {"name": "x" * 121}, {"name": 7}, {"name": "Okay", "extra": True}],
)
def test_project_create_validation(client, body):
    response = client.post("/projects", json=body)
    assert response.status_code == 422
    assert isinstance(response.json()["detail"], list)
    assert client.get("/health").json()["projects"] == 0


@pytest.mark.parametrize(
    "body",
    [{}, {"name": None}, {"description": None}, {"archived": None}, {"archived": "false"}, {"id": 2}],
)
def test_project_patch_validation(client, project, body):
    response = client.patch(f"/projects/{project['id']}", json=body)
    assert response.status_code == 422
    assert client.get(f"/projects/{project['id']}").json() == project


@pytest.mark.parametrize(
    "path",
    ["/projects/0", "/projects/nope", "/projects?limit=0", "/projects?limit=101", "/projects?offset=-1", "/projects?archived=maybe"],
)
def test_project_path_and_query_validation(client, path):
    assert client.get(path).status_code == 422


def test_malformed_json_and_wrong_method(client):
    response = client.post("/projects", content="{", headers={"Content-Type": "application/json"})
    assert response.status_code == 422
    assert client.put("/projects", json={"name": "No route"}).status_code == 405
