# FastAPI Taskboard

This ASGI app stores projects and tasks in memory. Each lifespan has a separate repository.
The factory accepts a repository factory. Routes also support FastAPI dependency overrides.
The repository locks compound operations and uses immutable records.
Shutdown clears the records and closes the repository.

## Setup and tests

Use Python 3.12 or later. Run these commands from the workspace root.

```sh
uv sync --project dataset/python/examples/fastapi-taskboard
uv run --project dataset/python/examples/fastapi-taskboard pytest dataset/python/examples/fastapi-taskboard/tests
```

The project pins FastAPI 0.115.6, HTTPX 0.28.1, Pydantic 2.10.4, and pytest 8.3.4.
The pytest configuration sets the import path relative to this project.
Tests use `TestClient` as a context manager. Tests inject a fixed UTC clock.
No listener, remote service, authentication, or background worker is used.
The app does not provide durable storage or access control.

## API

| Method | Path | Result |
| --- | --- | --- |
| GET | `/health` | Repository counts and readiness |
| GET | `/openapi.json` | Generated API schema |
| POST, GET | `/projects` | Create or list projects |
| GET, PATCH, DELETE | `/projects/{project_id}` | Read, change, or delete one project |
| POST, GET | `/projects/{project_id}/tasks` | Create or list project tasks |
| GET, PATCH, DELETE | `/projects/{project_id}/tasks/{task_id}` | Read, change, or delete one task |

Lists use `offset=0` and `limit=20` by default. The maximum limit is 100.
Results use increasing IDs. The `total` field counts matches before pagination.
Project filters are `archived` and `q`. Task filters are `status`, `priority`, and `q`.
Search checks names or titles and descriptions without case sensitivity.
Task status is `todo`, `in_progress`, or `done`. Priority is an integer from 1 to 5.

Project names must be unique without case sensitivity. New tasks require an active project.
Existing tasks in an archived project remain editable and removable.
Project deletion requires an empty project unless `cascade=true` is supplied.
PATCH requires at least one field. Only `due_date` accepts an explicit JSON null.
Input models reject unknown fields. Validation failures return FastAPI's standard 422 `detail` list.
Missing records return 404. State conflicts return 409.
Domain errors use `{"error": {"code": "...", "message": "..."}}`.

## Sample requests

`sample_data.json` contains a project and two tasks. The tests use this data.
These requests describe calls through the local test client. They do not require a server.

```http
POST /projects
Content-Type: application/json

{"name":"Release checklist","description":"Track the local example release."}

POST /projects/1/tasks
Content-Type: application/json

{"title":"Review API changes","priority":5,"due_date":"2025-02-01"}

PATCH /projects/1/tasks/1
Content-Type: application/json

{"status":"done","due_date":null}

GET /projects/1/tasks?status=done&limit=10&offset=0
```
