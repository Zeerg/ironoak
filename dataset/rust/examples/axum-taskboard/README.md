# Axum Taskboard

This application uses Axum 0.8.4 and Tokio with Rust 2021.
It stores tasks in a per-instance `Arc<RwLock<_>>`.
Task IDs increase within each instance. Lists use ID order.
All data is lost when the process stops.

## Build and test

Run these commands from the repository root:

```sh
cargo build --locked --manifest-path dataset/rust/examples/axum-taskboard/Cargo.toml
cargo test --locked --manifest-path dataset/rust/examples/axum-taskboard/Cargo.toml
cargo fmt --manifest-path dataset/rust/examples/axum-taskboard/Cargo.toml -- --check
```

The first build needs registry access or an existing dependency cache.
The manifest pins all direct dependencies. `Cargo.lock` records the full dependency resolution.
Cargo generated the lock file during native checks.
Use the Rust toolchain required by the locked dependencies.
Tests call the real router through `tower::ServiceExt::oneshot`.
They do not open a network listener.

To start the optional loopback server:

```sh
cargo run --locked --manifest-path dataset/rust/examples/axum-taskboard/Cargo.toml
```

The server binds to `127.0.0.1:3000`.
It is not a production deployment example.

## API

| Method | Path | Result |
| --- | --- | --- |
| GET | `/health` | Service status |
| POST | `/tasks` | Create a task; return 201 and a `Location` header |
| GET | `/tasks` | Filter and page tasks |
| GET | `/tasks/{id}` | Read one task |
| PATCH | `/tasks/{id}` | Change the title, completion state, or both |
| DELETE | `/tasks/{id}` | Remove a task; return an empty 204 response |

Create payload:

```json
{"title":"Review the release notes"}
```

Create response:

```json
{"data":{"id":1,"title":"Review the release notes","completed":false}}
```

Update payload:

```json
{"title":"Review the final release notes","completed":true}
```

List example: `/tasks?completed=true&q=release&offset=0&limit=10`.
The `q` filter matches title text without case sensitivity.
`total` counts all matches before pagination.
`offset` defaults to 0. `limit` defaults to 20 and must be from 1 through 100.

```json
{"data":[{"id":1,"title":"Review the final release notes","completed":true}],"total":1,"offset":0,"limit":10}
```

Titles are trimmed and must contain from 1 through 120 characters.
An update must contain at least one non-null field.
Unknown request fields are rejected. JSON request bodies have a 16 KiB limit.
Invalid field values and query parameters return 400.
Invalid JSON syntax returns 400. Invalid JSON field types or unknown fields return 422.
Invalid JSON media types return 415.
Oversized JSON bodies return 413. Missing tasks return 404.
Unknown routes return 404. Unsupported methods return 405.
Errors use one JSON shape:

```json
{"error":{"code":"not_found","message":"Task 99 was not found."}}
```

The tests cover CRUD, filtering, pagination, validation, extraction errors, instance isolation, and concurrent creation.
Authored source uses the repository's `MIT OR Apache-2.0` license.
