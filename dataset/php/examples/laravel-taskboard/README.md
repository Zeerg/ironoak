# Laravel Taskboard

This application uses Laravel Framework `^12.0` with PHP 8.2 or later.
It uses the real Illuminate container, event dispatcher, router, HTTP request, and JSON response classes.
`ApplicationFactory::create()` registers services and controller routes in a new container.
The router resolves controller constructors and request arguments through that container.
`Application::handle()` binds the current request and converts expected errors to JSON.
This component-based factory does not boot the full Laravel Foundation application or use facades.

## Install and check

Run these commands from this directory:

```sh
composer --no-scripts --no-plugins install --no-interaction --prefer-dist
composer --no-scripts --no-plugins validate --no-check-publish
find bootstrap routes src tests -name '*.php' -print0 | xargs -0 -n1 php -l
php tests/run.php
```

Composer checks the framework's required PHP extensions during installation.
`bootstrap/app.php` requires `vendor/autoload.php` and returns an application instance.
No Composer scripts or plugins are needed.
The source dataset omits generated dependencies and lock files.

This example uses Laravel 12 because Composer blocked the earlier Laravel 11 dependency for security advisories.
Composer security checks stay enabled. An installation failure is not a passing test result.

The native runner uses explicit checks that throw exceptions on failure.
It returns exit code 1 if any test fails, regardless of PHP assertion settings.
Tests send requests to `Application::handle()` without a network listener.

## API

| Method and path | Result |
| --- | --- |
| `GET /tasks` | List tasks in creation order |
| `POST /tasks` | Create a task; return 201 and a `Location` header |
| `GET /tasks/{id}` | Read one task |
| `PATCH /tasks/{id}` | Change one or more fields |
| `DELETE /tasks/{id}` | Delete a task; return an empty 204 response |

Create and update bodies must be JSON objects with `Content-Type: application/json`.
Media type parameters, such as `charset=utf-8`, are accepted.

```json
{"title":"Review release notes","status":"doing","priority":2}
```

- `title` is required on creation. Its trimmed UTF-8 text must contain 1–120 bytes.
- `status` is `todo`, `doing`, or `done`. The default is `todo`.
- `priority` is an integer from 1 through 5. The default is 3.
- Unknown fields, explicit null values, and empty updates are rejected.
- IDs contain 1–9 decimal digits and start with a nonzero digit.

`GET /tasks?status=doing&q=release` combines an exact status filter with a case-insensitive title search.
The title search uses PHP `stripos`; it does not provide Unicode case folding.
`q` accepts at most 120 bytes. Unknown query keys and array-valued filters are rejected.
Lists return `{"data":[...],"total":0}`. Item responses return `{"data":{...}}`.

Expected failures return `{"error":{"code":"...","message":"..."}}`.
Field validation also includes an `error.fields` map.
Malformed JSON returns 400, missing items or routes return 404, and wrong methods return 405 with `Allow`.
Unsupported media types return 415. Invalid fields or filters return 422.
Unexpected programming exceptions reach the caller and fail the native runner.

## State and limits

Each factory call owns a separate in-memory repository and ID sequence.
Successful updates replace immutable task values only after all fields pass validation.
The example has no database, external service, cache, or persistent storage.
It is a local framework example, not a deployment template.
