# PHP Examples

These independent applications use PHP 8.2 or later and real framework request handling.

| Application | Framework | Main features |
| --- | --- | --- |
| [laravel-taskboard](laravel-taskboard/README.md) | Laravel Framework `^12.0` | Container injection, task CRUD, status and title filters |
| [symfony-catalog](symfony-catalog/README.md) | Symfony components `^7.2` | HttpKernel events, product CRUD, category and price filters |

Each factory creates an empty, local repository. Data stays in that application instance and disappears when it is discarded.
The native test runners send in-memory requests. They do not start a public listener.
Each README lists dependency installation, syntax checks, and test commands.
Dependencies, lock files, and generated files are not included.
