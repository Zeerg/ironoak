# Go Examples

These applications exercise real Go frameworks and common application code.
Each application records its dependencies and native test commands.

| Application | Framework | Features |
| --- | --- | --- |
| [gin-taskboard](gin-taskboard/) | Gin v1.10.0 | Task CRUD, status search, and pagination |
| [echo-bookstore](echo-bookstore/) | Echo v4.13.3 | Book CRUD, author and stock filters, and pagination |

Both modules require Go 1.23 or later. Each factory owns its in-memory state.
The tests use `httptest` recorders. They do not open network listeners.
The application READMEs include run commands, test commands, and HTTP examples.
