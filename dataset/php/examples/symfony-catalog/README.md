# Symfony Catalog

This application uses PHP 8.2 or later and Symfony components `^7.2`.
`ApplicationFactory::create()` returns the real Symfony `HttpKernel`.
The factory creates a repository, service, controller, event dispatcher, and request stack for each instance.
It injects the service into the controller through its constructor.
`RouterListener` uses `UrlMatcher` and a `RouteCollection` to select controller methods.
`ControllerResolver` and `ArgumentResolver` invoke those methods with the current request and route ID.
`ResponseListener` prepares responses. `ApiExceptionSubscriber` converts expected exceptions to JSON.
This documented component factory needs no full-stack Symfony kernel, bundle, container compiler, or generated files.

## Install and check

Run these commands from this directory:

```sh
composer --no-scripts --no-plugins install --no-interaction --prefer-dist
composer --no-scripts --no-plugins validate --no-check-publish
find bootstrap config src tests -name '*.php' -print0 | xargs -0 -n1 php -l
php tests/run.php
```

`bootstrap/app.php` requires `vendor/autoload.php` and returns a kernel instance.
No Composer scripts or plugins are needed.
The source dataset omits generated dependencies and lock files.

The native runner sends in-memory requests to `HttpKernel::handle()` without a network listener.
Explicit checks throw exceptions on failure. The runner returns exit code 1 if any test fails.
PHP assertion settings do not affect these checks.

## API

| Method and path | Result |
| --- | --- |
| `GET /products` | List products in creation order |
| `POST /products` | Create a product; return 201 and a `Location` header |
| `GET /products/{id}` | Read one product |
| `PATCH /products/{id}` | Change one or more fields |
| `DELETE /products/{id}` | Delete a product; return an empty 204 response |

Create and update bodies must be JSON objects with `Content-Type: application/json`.
Media type parameters, such as `charset=utf-8`, are accepted.

```json
{"name":"Pocket notebook","category":"stationery","priceCents":450}
```

- Creation requires all three fields.
- `name` is trimmed UTF-8 text with 1–120 bytes.
- `category` contains 1–30 lowercase ASCII letters, digits, or hyphens. It must start with a letter.
- `priceCents` is an integer from 0 through 1000000. Decimal currency values and numeric strings are rejected.
- Unknown fields, explicit null values, and empty updates are rejected.
- IDs contain 1–9 decimal digits and start with a nonzero digit.

`GET /products?category=stationery&maxPriceCents=500` combines category and inclusive price filters.
`maxPriceCents` uses decimal digits without a sign or leading zeros, except for `0`.
Its range matches `priceCents`. Unknown query keys and array-valued filters are rejected.
Lists return `{"data":[...],"total":0}`. Item responses return `{"data":{...}}`.

Expected failures return `{"error":{"code":"...","message":"..."}}`.
Field validation also includes an `error.fields` map.
Malformed JSON returns 400, missing items or routes return 404, and wrong methods return 405 with `Allow`.
Unsupported media types return 415. Invalid fields or filters return 422.
Unexpected programming exceptions reach the caller and fail the native runner.

## State and limits

Each factory call owns a separate in-memory repository and ID sequence.
Successful updates replace immutable product values only after all fields pass validation.
The example has no database, external service, cache, or persistent storage.
It is a local framework example, not a deployment template.
