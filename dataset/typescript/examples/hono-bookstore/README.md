# Hono Bookstore

This application uses Hono routes, middleware, error handlers, and the Web Request API.
`createApp()` creates a new repository and service for each application instance.
No module-level data is shared between applications.
There is no database, external service, authentication, or authorization.

## Install, build, and test

Use Node.js 22 or later. Run these commands from the workspace root:

```sh
npm --prefix dataset/typescript/examples/hono-bookstore install --ignore-scripts
npm --prefix dataset/typescript/examples/hono-bookstore run build
npm --prefix dataset/typescript/examples/hono-bookstore test
```

`npm test` builds with TypeScript 5.7.3, then runs `node --import tsx --test test/*.test.ts`.
The test loader is `tsx` 4.19.2. The package manager generates the lockfile.
Tests call the real Hono application's `app.request` method. They do not open sockets.
The checks cover CRUD, filters, duplicate ISBNs, malformed JSON, field validation, missing books, deletion, and application isolation.
These commands are the intended checks. Their results are not recorded in this README.

## Run the local request demo

```sh
npm --prefix dataset/typescript/examples/hono-bookstore start
```

The demo creates and lists one book, then exits. It does not start a server.
Its `http://localhost` request URLs are in-memory addresses, not network requests.
An embedding application can import `createApp` from `src/app.ts` and call `app.request` or `app.fetch`.
This example does not supply a public listener.

| Method | Path | Result |
| --- | --- | --- |
| POST | `/books` | Create a book; return 201 and a relative `Location` header |
| GET | `/books` | Return `{ items, total }` in ID order |
| GET | `/books/:id` | Return one book |
| PATCH | `/books/:id` | Update supplied fields |
| DELETE | `/books/:id` | Delete a book; return 204 |

Book IDs are positive safe integers. Missing books return 404.
All errors use `{ error: { code, message } }`. Unexpected errors do not expose a stack trace.
Responses disable caching and content-type guessing. The request body limit is 16 KiB.
Create and update requests require `Content-Type: application/json`.
Malformed JSON returns 400. Unsupported content types return 415.

Create requests need `title`, `author`, `isbn`, and `priceCents`.
Titles and author names contain 1–120 characters after trimming.
ISBN values contain exactly 13 digits and must be unique within an application.
This example checks the ISBN format, not its checksum or registration.
`priceCents` is an integer from 0 to 1,000,000. Prices do not use floating-point currency values.
`stock` is an integer from 0 to 1,000,000 and defaults to 0.
Updates need at least one field. Null values, arrays, and unknown fields return 400.
A duplicate ISBN returns 409 without changing the existing book.

List filters are `q`, `inStock`, and `maxPriceCents`.
Filters combine with AND. `q` searches titles and author names without case sensitivity.
`inStock=true` selects positive stock. `inStock=false` selects zero stock.
Unknown or repeated query fields return 400.

## Sample request data

`fixtures/create-book.json` contains a create body.
`fixtures/update-book.json` contains an update body.
`fixtures/requests.http` shows local request shapes for an embedding application.
The example itself does not listen on the sample port.

Authored example license: `MIT OR Apache-2.0`.
