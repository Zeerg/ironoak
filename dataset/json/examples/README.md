# JSON Examples

These 19 documents describe the Harbor release taskboard. All documents use valid JSON.
Error responses describe application failures. They are not malformed JSON fixtures.

| Directory | Scenario |
| --- | --- |
| `api/` | Create and update requests, task and project responses, cursor pages, errors, and an OpenAPI 3.1 contract |
| `schemas/` | JSON Schema 2020-12 contracts for task creation and stored tasks |
| `events/` | Three ordered event records for task `task_101` |
| `package.json`, `config/` | A dependency-free package manifest and a static build plan |
| `fixtures/` | A linked seed snapshot, pagination expectations, and status transition cases |

`api/task.response.json` and the pagination pages show the snapshot after event 42.
Event 43 and the update request describe the later completion of that task.
The cursor is the last task ID on the previous page. Tasks sort by ID.
The contract uses local schema references. The `.example` server is documentation only.

Run these commands from the repository root:

Use Python 3.10 or later for the resource-link tests.

```sh
python3 -m unittest discover -s dataset/json/examples -p 'test_*.py' -v
python3 -m json.tool dataset/json/examples/api/openapi.json
```

The tests parse every document with Python `json`. They reject duplicate keys and non-finite numbers.
They also check local references, resource links, cursor results, and event order.
These checks do not replace a complete OpenAPI or JSON Schema validator.
No command was run when these examples were authored.
