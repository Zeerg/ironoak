# Nest Taskboard

This application uses real Nest modules, controllers, dependency injection, pipes, and an exception filter.
Each application instance keeps its own in-memory tasks. A restart removes all tasks.
There is no database, external service, authentication, or authorization.
Use this application only for local examples and tests.

## Install, build, and test

Use Node.js 22 or later. Run these commands from the workspace root:

```sh
npm --prefix dataset/typescript/examples/nest-taskboard install --ignore-scripts
npm --prefix dataset/typescript/examples/nest-taskboard run build
npm --prefix dataset/typescript/examples/nest-taskboard test
```

`npm test` builds with TypeScript 5.7.3, then runs `node --test dist/test/*.js`.
The compiler emits the decorator metadata that Nest needs for dependency injection.
Do not replace this build with `tsx`; its transform does not emit that metadata.
The pinned `tsx` version matches the other TypeScript example's test toolchain.
The package manager generates the lockfile. No lockfile is supplied by hand.

Tests create real Nest applications with `@nestjs/testing`.
Supertest sends HTTP requests to an ephemeral port bound only to `127.0.0.1`.
Each test closes its application. Tests need local loopback sockets, but no external network service.
The checks cover CRUD, combined filters, defaults, invalid bodies, invalid queries, missing tasks, deletion, and application isolation.
These commands are the intended checks. Their results are not recorded in this README.

## Run locally

```sh
npm --prefix dataset/typescript/examples/nest-taskboard start
```

The server binds only to `127.0.0.1:3000`. Stop it with Ctrl+C.
The application does not read a host or port from the environment.

| Method | Path | Result |
| --- | --- | --- |
| POST | `/tasks` | Create a task; return 201 |
| GET | `/tasks` | Return `{ items, total }` in ID order |
| GET | `/tasks/:id` | Return one task |
| PATCH | `/tasks/:id` | Update supplied fields |
| DELETE | `/tasks/:id` | Delete a task; return 204 |

Task IDs are positive safe integers. Missing tasks return 404.
The request body limit is 16 KiB. JSON errors use `{ error: { status, message }, path }`.
Unexpected server errors return a fixed message, without a stack trace.

Create requests need `title`. Optional fields are `description` and `priority`.
Titles contain 1–120 characters after trimming. Descriptions contain at most 1,000 characters.
Priority is `low`, `normal`, or `high`. It defaults to `normal`.
New tasks have status `todo`. Updates also accept status `todo`, `doing`, or `done`.
Updates need at least one field. Unknown fields, arrays, null, and invalid enum values return 400.
An empty description clears the description.

List filters are `status`, `priority`, and `q`.
Filters combine with AND. `q` searches titles and descriptions without case sensitivity.
Unknown or repeated query fields return 400.

## Sample requests

`fixtures/create-task.json` and `fixtures/update-task.json` contain request bodies.
With the local server running, send these requests from the workspace root:

```sh
curl --fail-with-body http://127.0.0.1:3000/tasks \
  -H 'Content-Type: application/json' \
  --data-binary @dataset/typescript/examples/nest-taskboard/fixtures/create-task.json
curl --fail-with-body 'http://127.0.0.1:3000/tasks?status=todo&priority=high&q=release'
curl --fail-with-body -X PATCH http://127.0.0.1:3000/tasks/1 \
  -H 'Content-Type: application/json' \
  --data-binary @dataset/typescript/examples/nest-taskboard/fixtures/update-task.json
curl --fail-with-body -X DELETE http://127.0.0.1:3000/tasks/1
```

Authored example license: `MIT OR Apache-2.0`.
