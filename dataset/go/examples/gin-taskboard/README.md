# Gin Taskboard

This application uses Gin v1.10.0 and Go 1.23.
It stores tasks in memory. A restart removes all tasks.
It has no database or external service.
The authored source uses the workspace's `MIT OR Apache-2.0` license.

## Run and test

Run these commands from the workspace root:

```sh
go -C dataset/go/examples/gin-taskboard mod tidy
go -C dataset/go/examples/gin-taskboard test ./...
go -C dataset/go/examples/gin-taskboard test -race ./...
go -C dataset/go/examples/gin-taskboard run ./cmd/server -addr 127.0.0.1:8080
```

The first command resolves dependencies and creates `go.sum` from package checksums.
Dependency downloads need network access on the first run.
Tests call `New().ServeHTTP` with `httptest` recorders. They do not start a server.
Stop the server with Ctrl-C. The command allows five seconds for shutdown.

## Structure

`New()` returns a reusable `*gin.Engine` with a new repository.
The repository uses a mutex and returns value copies in ascending ID order.
The service validates task fields and applies filters before pagination.
Handlers decode JSON and map service errors to stable JSON responses.
Middleware adds `X-App-Name: gin-taskboard` and converts panics to a generic error.
The command configures HTTP timeouts and shutdown handling.

## HTTP API

| Method | Path | Result |
| --- | --- | --- |
| GET | `/health` | `200`, with `{"status":"ok"}` |
| POST | `/api/tasks` | `201`, with a task and a `Location` header |
| GET | `/api/tasks` | `200`, with a filtered task page |
| GET | `/api/tasks/:id` | `200`, with one task |
| PUT | `/api/tasks/:id` | `200`, with the replacement task |
| DELETE | `/api/tasks/:id` | `204`, with no body |

POST and PUT accept `title`, `description`, `status`, and `priority`.
PUT replaces all editable fields. It does not apply a partial update.
The title must contain 1–120 characters after trimming.
The description can contain at most 1,000 characters after trimming.
The status must be `todo`, `doing`, or `done`. An omitted or empty status becomes `todo`.
The priority must be an integer from 1 to 3.
The application trims all text fields. It counts Unicode characters, not bytes.

Use `Content-Type: application/json`. Bodies must contain one object with known fields.
The body limit is 65,536 bytes. IDs must be positive 64-bit integers.
Unknown fields, invalid types, malformed JSON, and extra JSON values return `400`.
An unsupported content type returns `415`. An oversized body returns `413`.
Field and query validation errors return `422`.
Missing tasks return `404`. Unsupported route methods return `405`.

List parameters are `status`, `q`, `limit`, and `offset`.
`q` searches the title and description without case sensitivity.
`limit` defaults to 20 and must be 1–100. `offset` defaults to zero and cannot be negative.
Results use ascending IDs. `total` counts filtered tasks before pagination.
An empty page uses `[]`, not `null`.

```json
{"data":[{"id":1,"title":"Write tests","description":"cover handlers","status":"todo","priority":2}],"total":1,"limit":20,"offset":0}
```

Errors use one envelope. Validation fields use a fixed order.
The application does not put decoder messages or panic values in responses.

```json
{"error":{"code":"validation_failed","message":"request validation failed","fields":[{"field":"priority","message":"must be between 1 and 3"}]}}
```

## Example requests

```sh
curl -i http://127.0.0.1:8080/api/tasks -H 'Content-Type: application/json' \
  -d '{"title":"Write tests","description":"cover handlers","priority":2}'
curl 'http://127.0.0.1:8080/api/tasks?status=todo&q=tests&limit=10&offset=0'
curl http://127.0.0.1:8080/api/tasks/1
curl -X PUT http://127.0.0.1:8080/api/tasks/1 -H 'Content-Type: application/json' \
  -d '{"title":"Write tests","description":"complete","status":"done","priority":2}'
curl -i -X DELETE http://127.0.0.1:8080/api/tasks/1
```

`requests.http` contains the same workflow for HTTP clients.
Tests cover CRUD, filters, pagination, validation, missing tasks, stable errors, and factory isolation.
Repository tests exercise concurrent reads, writes, deletes, and snapshot copies.
