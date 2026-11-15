# Rust Examples

These applications exercise real Rust frameworks and common application code.
Each application records its dependencies and native test commands.

| Application | Framework | Features |
| --- | --- | --- |
| `axum-taskboard` | Axum 0.8.4 | Task CRUD, completion filters, search, and pagination |
| `actix-catalog` | Actix-web 4.9.0 | Product CRUD, category filters, search, and pagination |

Both applications use Rust 2021 and independent Cargo workspaces.
Each application keeps its state in memory with a thread-safe lock.
Tests use framework clients in the current process. They do not open listeners.
The optional server binaries bind only to the loopback address.
No database or external service is required.

Run these checks from the repository root:

```sh
cargo build --locked --manifest-path dataset/rust/examples/axum-taskboard/Cargo.toml
cargo test --locked --manifest-path dataset/rust/examples/axum-taskboard/Cargo.toml
cargo build --locked --manifest-path dataset/rust/examples/actix-catalog/Cargo.toml
cargo test --locked --manifest-path dataset/rust/examples/actix-catalog/Cargo.toml
```

Cargo needs registry access or an existing dependency cache on the first build.
Each application includes a Cargo-generated `Cargo.lock` from native dependency resolution.
Use `--locked` to keep that dependency resolution.
Build outputs are not part of the dataset.
Authored examples use the repository's `MIT OR Apache-2.0` license.
