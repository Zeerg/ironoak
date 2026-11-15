# Python Examples

These complete applications use local test clients. They require Python 3.12 or later.
Each app has exact dependency pins, sample JSON data, and independent tests.
No app starts a public listener or uses external services, credentials, or authentication.
Storage is local and in memory. The apps do not provide durable storage or access control.

| App | Framework pins | Features | Python files |
| --- | --- | --- | --- |
| `fastapi-taskboard` | FastAPI 0.115.6, HTTPX 0.28.1, Pydantic 2.10.4 | ASGI factory and lifespan, repository dependency, project/task CRUD, search, pagination, archive rules, cascade deletion, OpenAPI | 11 |
| `flask-notes` | Flask 3.1.0 | Application factory, blueprint, note CRUD, normalized tags, search, pagination, revision conflicts, JSON errors | 8 |

Both apps pin pytest 8.3.4. The 19 Python files include seven fixture or test modules.
Tests cover all explicit endpoints, validation failures, error paths, and app-instance isolation.
FastAPI tests also cover dependency overrides and lifespan cleanup.
Flask tests also cover request limits, HTTP error headers, and competing revision writes.

## Setup

Run these commands from the workspace root.

```sh
uv sync --project dataset/python/examples/fastapi-taskboard
uv sync --project dataset/python/examples/flask-notes
```

## Native checks

Run each app with its own dependencies. The pytest settings support workspace-root imports.

```sh
uv run --project dataset/python/examples/fastapi-taskboard pytest dataset/python/examples/fastapi-taskboard/tests
uv run --project dataset/python/examples/flask-notes pytest dataset/python/examples/flask-notes/tests
```

Each app README describes its endpoints, validation rules, error responses, and sample requests.
Native tests and grammar acceptance are separate checks.
