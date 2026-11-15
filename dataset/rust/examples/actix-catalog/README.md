# Actix Catalog

This application uses Actix-web 4.9.0 with Rust 2021.
It stores products in a per-instance `web::Data<CatalogState>` with an `RwLock`.
The server shares that instance across its workers.
Product IDs increase within each instance. Lists use ID order.
All data is lost when the process stops.

## Build and test

Run these commands from the repository root:

```sh
cargo build --locked --manifest-path dataset/rust/examples/actix-catalog/Cargo.toml
cargo test --locked --manifest-path dataset/rust/examples/actix-catalog/Cargo.toml
cargo fmt --manifest-path dataset/rust/examples/actix-catalog/Cargo.toml -- --check
```

The first build needs registry access or an existing dependency cache.
The manifest pins all direct dependencies. `Cargo.lock` records the full dependency resolution.
Cargo generated the lock file during native checks.
Use the Rust toolchain required by the locked dependencies.
Actix-web uses only its `macros` optional feature here.
Tests use `actix_web::test::init_service` and `TestRequest`.
They do not open a network listener.

To start the optional loopback server:

```sh
cargo run --locked --manifest-path dataset/rust/examples/actix-catalog/Cargo.toml
```

The server binds to `127.0.0.1:8080`.
It is not a production deployment example.

## API

| Method | Path | Result |
| --- | --- | --- |
| GET | `/health` | Service status |
| POST | `/products` | Create a product; return 201 and a `Location` header |
| GET | `/products` | Filter and page products |
| GET | `/products/{id}` | Read one product |
| PUT | `/products/{id}` | Replace all product fields except its ID |
| DELETE | `/products/{id}` | Remove a product; return an empty 204 response |

Create and replacement payloads have the same shape:

```json
{"name":"Field notebook","category":"stationery","price_cents":1299,"in_stock":true}
```

Create response:

```json
{"data":{"id":1,"name":"Field notebook","category":"stationery","price_cents":1299,"in_stock":true}}
```

List example: `/products?category=stationery&in_stock=true&q=note&offset=0&limit=10`.
Category matching and name searches ignore case.
`total` counts all matches before pagination.
`offset` defaults to 0. `limit` defaults to 20 and must be from 1 through 100.

```json
{"data":[{"id":1,"name":"Field notebook","category":"stationery","price_cents":1299,"in_stock":true}],"total":1,"offset":0,"limit":10}
```

Names are trimmed and must contain from 1 through 120 characters.
Categories are trimmed, converted to lowercase, and must contain from 1 through 40 characters.
Prices are integer cents from 0 through 1000000000.
All four product fields are required. Unknown request fields are rejected.
JSON request bodies have a 16 KiB limit.
Invalid input returns 400. Invalid JSON media types return 415.
Oversized JSON bodies return 413. Missing products return 404.
Unknown routes return 404. Unsupported methods return 405.
Errors use one JSON shape:

```json
{"error":{"code":"not_found","message":"Product 99 was not found."}}
```

The tests cover CRUD, filtering, pagination, validation, extraction errors, and instance isolation.
Authored source uses the repository's `MIT OR Apache-2.0` license.
