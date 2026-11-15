# TypeScript Examples

These applications exercise real TypeScript frameworks and common application code.
Each application records its dependencies and native test commands.

| Application | Framework | Native checks |
| --- | --- | --- |
| `nest-taskboard` | NestJS 11.0.1 | Compiled `node:test` tests with Supertest on `127.0.0.1` |
| `hono-bookstore` | Hono 4.6.14 | `node:test` tests through `app.request`, without sockets |

Use Node.js 22 or later. Each application has its own dependency installation and state.
Run the commands in each application's README from the workspace root.
Do not use a TypeScript transpiler without decorator metadata for the Nest application.
The examples need no external service, credentials, or authentication.
Authored examples use the workspace's `MIT OR Apache-2.0` license.
