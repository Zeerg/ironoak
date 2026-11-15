# Flask Notes

This Flask app provides a JSON notes API through a blueprint.
Each application factory call creates a separate in-memory store unless a store is supplied.
The store locks revision checks and writes together. Note records are immutable.
Tags are normalized to lowercase, deduplicated, and sorted.

## Setup and tests

Use Python 3.12 or later. Run these commands from the workspace root.

```sh
uv sync --project dataset/python/examples/flask-notes
uv run --project dataset/python/examples/flask-notes pytest dataset/python/examples/flask-notes/tests
```

The project pins Flask 3.1.0 and pytest 8.3.4.
The pytest configuration sets the import path relative to this project.
Tests use Flask's native test client and a fixed UTC clock.
No listener, remote service, authentication, or background worker is used.
The app does not provide durable storage or access control.

## API

| Method | Path | Result |
| --- | --- | --- |
| GET | `/health` | Status and total note count |
| POST, GET | `/notes` | Create a note or list notes |
| GET, PATCH, DELETE | `/notes/{note_id}` | Read, change, or delete a note |
| GET | `/tags` | Sorted tag counts |

Lists support `q`, `tag`, `archived`, `limit`, and `offset`.
Search checks titles and bodies without case sensitivity. Results use increasing IDs.
`archived=false` is the default. Use `true` for archived notes or `all` for both states.
Tag counts accept the same `archived` filter.
Lists default to `limit=20` and `offset=0`. The maximum limit is 100.
The maximum offset is 1000000. The `total` field counts matches before pagination.
Unknown or repeated query arguments return 400.

A note requires a nonblank title of at most 120 characters.
The body can have at most 10000 characters. A note can have at most eight tags.
Each tag must have 1 to 32 characters after normalization. JSON bodies cannot exceed 16 KiB.
Unknown fields, wrong JSON types, and null note fields return 422.
Wrong content types return 415. Malformed JSON returns 400.
All expected errors use `{"error": {"code": "...", "message": "..."}}`.
Validation errors also include field details. Native HTTP errors retain headers such as `Allow`.

New notes have revision 1. GET, POST, and PATCH return the revision as an `ETag`.
PATCH requires the current `revision` and at least one note field.
DELETE requires `?revision=<current revision>`. A successful PATCH increments the revision.
A stale revision returns 409 without changing the note. Missing notes return 404.
The revision is a JSON field or query argument, not an `If-Match` precondition.

## Sample requests

`sample_data.json` contains two active notes and one archived note. The tests use this data.
These requests describe calls through the local test client. They do not require a server.

```http
POST /notes
Content-Type: application/json

{"title":"API checklist","body":"Review project filters.","tags":["Work","api"]}

PATCH /notes/1
Content-Type: application/json

{"revision":1,"archived":true}

GET /notes?archived=all&tag=work&limit=10

GET /tags?archived=all

DELETE /notes/1?revision=2
```
