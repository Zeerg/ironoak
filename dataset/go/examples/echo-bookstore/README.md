# Echo Bookstore

This application uses Echo v4.13.3 and Go 1.23.
It stores books in memory. A restart removes all books.
It has no database or external service.
The authored source uses the workspace's `MIT OR Apache-2.0` license.

## Run and test

Run these commands from the workspace root:

```sh
go -C dataset/go/examples/echo-bookstore mod tidy
go -C dataset/go/examples/echo-bookstore test ./...
go -C dataset/go/examples/echo-bookstore test -race ./...
go -C dataset/go/examples/echo-bookstore run ./cmd/server -addr 127.0.0.1:8081
```

The first command resolves dependencies and creates `go.sum` from package checksums.
Dependency downloads need network access on the first run.
Tests call `New().ServeHTTP` with `httptest` recorders. They do not start a server.
Stop the server with Ctrl-C. The command allows five seconds for shutdown.

## Structure

`New()` returns a reusable `*echo.Echo` with a new repository.
The repository uses a mutex and returns value copies in ascending ID order.
The service validates book fields and applies filters before pagination.
Handlers decode JSON and return typed errors to the central Echo error handler.
Middleware adds `X-App-Name: echo-bookstore` and converts panics to a generic error.
The command configures HTTP timeouts and shutdown handling.

## HTTP API

| Method | Path | Result |
| --- | --- | --- |
| GET | `/health` | `200`, with `{"status":"ok"}` |
| POST | `/api/books` | `201`, with a book and a `Location` header |
| GET | `/api/books` | `200`, with a filtered book page |
| GET | `/api/books/:id` | `200`, with one book |
| PUT | `/api/books/:id` | `200`, with the replacement book |
| DELETE | `/api/books/:id` | `204`, with no body |

POST and PUT accept `title`, `author`, `year`, `price_cents`, and `stock`.
PUT replaces all editable fields. It does not apply a partial update.
The title must contain 1–200 characters after trimming.
The author must contain 1–120 characters after trimming.
The application counts Unicode characters, not bytes.
The year must be an integer from 1450 to 2100.
The price must be an integer from 0 to 10,000,000 cents.
The stock must be an integer from 0 to 1,000,000.
Omitted price and stock fields become zero. Zero prices are valid.

Use `Content-Type: application/json`. Bodies must contain one object with known fields.
The body limit is 65,536 bytes. IDs must be positive 64-bit integers.
Unknown fields, invalid types, malformed JSON, and extra JSON values return `400`.
An unsupported content type returns `415`. An oversized body returns `413`.
Field and query validation errors return `422`.
Missing books return `404`. Unsupported route methods return `405`.

List parameters are `author`, `q`, `in_stock`, `limit`, and `offset`.
`author` searches the author name. `q` searches the title.
Both searches ignore case and trim surrounding spaces.
`in_stock=true` selects positive stock. `in_stock=false` selects zero stock.
Omit `in_stock` to include all books. Other values return `422`.
`limit` defaults to 20 and must be 1–100. `offset` defaults to zero and cannot be negative.
Results use ascending IDs. `total` counts filtered books before pagination.
An empty page uses `[]`, not `null`.

```json
{"data":[{"id":1,"title":"The Go Book","author":"Ada Writer","year":2024,"price_cents":2599,"stock":4}],"total":1,"limit":20,"offset":0}
```

Errors use one envelope. Validation fields use a fixed order.
The application does not put decoder messages or panic values in responses.

```json
{"error":{"code":"validation_failed","message":"request validation failed","fields":[{"field":"year","message":"must be between 1450 and 2100"}]}}
```

## Example requests

```sh
curl -i http://127.0.0.1:8081/api/books -H 'Content-Type: application/json' \
  -d '{"title":"The Go Book","author":"Ada Writer","year":2024,"price_cents":2599,"stock":4}'
curl 'http://127.0.0.1:8081/api/books?author=ada&q=go&in_stock=true&limit=10&offset=0'
curl http://127.0.0.1:8081/api/books/1
curl -X PUT http://127.0.0.1:8081/api/books/1 -H 'Content-Type: application/json' \
  -d '{"title":"The Go Book, revised","author":"Ada Writer","year":2025,"price_cents":2799,"stock":2}'
curl -i -X DELETE http://127.0.0.1:8081/api/books/1
```

`requests.http` contains the same workflow for HTTP clients.
Tests cover CRUD, filters, pagination, validation, missing books, stable errors, and factory isolation.
Repository tests exercise concurrent reads, writes, deletes, and snapshot copies.
