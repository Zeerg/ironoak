<?php

declare(strict_types=1);

use Golden\Catalog\ApplicationFactory;
use Symfony\Component\HttpFoundation\Request;
use Symfony\Component\HttpFoundation\Response;
use Symfony\Component\HttpKernel\HttpKernel;
use Symfony\Component\HttpKernel\HttpKernelInterface;

$booted = require dirname(__DIR__) . '/bootstrap/app.php';

set_error_handler(static function (int $severity, string $message, string $file, int $line): bool {
    if (!(error_reporting() & $severity)) {
        return false;
    }
    throw new ErrorException($message, 0, $severity, $file, $line);
});

function check(bool $condition, string $message): void
{
    if (!$condition) {
        throw new RuntimeException($message);
    }
}

function send(HttpKernelInterface $kernel, string $method, string $uri, string $body = '', string $type = 'application/json'): Response
{
    $request = Request::create($uri, $method, [], [], [], [
        'CONTENT_TYPE' => $type,
        'HTTP_ACCEPT' => 'application/json',
    ], $body);

    return $kernel->handle($request);
}

function data(Response $response, int $status): array
{
    check($response->getStatusCode() === $status, 'Unexpected status: ' . $response->getStatusCode() . ' ' . $response->getContent());
    check(str_starts_with($response->headers->get('Content-Type', ''), 'application/json'), 'Expected a JSON response.');
    $decoded = json_decode((string) $response->getContent(), true, 64, JSON_THROW_ON_ERROR);
    check(is_array($decoded), 'Expected a JSON object.');

    return $decoded;
}

function errorCode(Response $response, int $status, string $code): array
{
    $body = data($response, $status);
    check(($body['error']['code'] ?? null) === $code, 'Unexpected error code.');

    return $body['error'];
}

$tests = [
    'bootstrap and CRUD' => static function () use ($booted): void {
        check($booted instanceof HttpKernel, 'Bootstrap must return a Symfony HttpKernel.');
        check(data(send($booted, 'GET', '/products'), 200) === ['data' => [], 'total' => 0], 'The repository must start empty.');
        $created = send($booted, 'POST', '/products', '{"name":" Pocket notebook ","category":"stationery","priceCents":450}');
        $product = data($created, 201)['data'];
        check($product === ['id' => 1, 'name' => 'Pocket notebook', 'category' => 'stationery', 'priceCents' => 450], 'Creation must preserve typed values.');
        check($created->headers->get('Location') === '/products/1', 'Missing item location.');
        check(data(send($booted, 'GET', '/products/1'), 200)['data'] === $product, 'Read must return the saved product.');
        $updated = data(send($booted, 'PATCH', '/products/1', '{"priceCents":400}'), 200)['data'];
        check($updated === array_replace($product, ['priceCents' => 400]), 'Patch must retain omitted fields.');
        check(data(send($booted, 'GET', '/products?maxPriceCents=400'), 200)['total'] === 1, 'The update must reach the list route.');
        $deleted = send($booted, 'DELETE', '/products/1');
        check($deleted->getStatusCode() === 204 && $deleted->getContent() === '', 'Delete must return an empty 204 response.');
        errorCode(send($booted, 'GET', '/products/1'), 404, 'not_found');
        errorCode(send($booted, 'DELETE', '/products/1'), 404, 'not_found');
        errorCode(send($booted, 'PATCH', '/products/1', '{"name":"Missing"}'), 404, 'not_found');
        $next = data(send($booted, 'POST', '/products', '{"name":"Next","category":"tools","priceCents":0}'), 201)['data'];
        check($next['id'] === 2 && $next['priceCents'] === 0, 'IDs must not be reused; zero prices must work.');
    },
    'combined filters and query errors' => static function (): void {
        $kernel = ApplicationFactory::create();
        foreach (['{"name":"Notebook","category":"stationery","priceCents":450}', '{"name":"Pen","category":"stationery","priceCents":100}', '{"name":"Hammer","category":"tools","priceCents":1000}', '{"name":"Sample","category":"stationery","priceCents":0}'] as $body) {
            data(send($kernel, 'POST', '/products', $body), 201);
        }
        $list = data(send($kernel, 'GET', '/products?category=stationery&maxPriceCents=100'), 200);
        check($list['total'] === 2 && array_column($list['data'], 'id') === [2, 4], 'Filters must combine and include the price boundary.');
        check(data(send($kernel, 'GET', '/products?maxPriceCents=0'), 200)['total'] === 1, 'A zero price filter must not be ignored.');
        check(data(send($kernel, 'GET', '/products?category=books'), 200) === ['data' => [], 'total' => 0], 'No match must return an empty list.');
        check(array_column(data(send($kernel, 'GET', '/products'), 200)['data'], 'id') === [1, 2, 3, 4], 'List order must follow creation order.');
        foreach (['category[]=tools', 'category=Tools', 'maxPriceCents[]=100', 'maxPriceCents=-1', 'maxPriceCents=01', 'maxPriceCents=1.5', 'maxPriceCents=1000001', 'maxPriceCents=999999999999999999999', 'unused=yes'] as $query) {
            errorCode(send($kernel, 'GET', '/products?' . $query), 422, 'validation_failed');
        }
    },
    'field validation and atomic updates' => static function (): void {
        $kernel = ApplicationFactory::create();
        $valid = ['name' => 'Original', 'category' => 'tools', 'priceCents' => 250];
        foreach ([[], ['name' => 'Only name'], array_replace($valid, ['name' => ' ']), array_replace($valid, ['name' => null]), array_replace($valid, ['category' => 'Tools']), array_replace($valid, ['category' => null]), array_replace($valid, ['priceCents' => '250']), array_replace($valid, ['priceCents' => true]), array_replace($valid, ['priceCents' => -1]), array_replace($valid, ['priceCents' => 1000001]), array_replace($valid, ['extra' => true])] as $input) {
            $body = $input === [] ? '{}' : json_encode($input, JSON_THROW_ON_ERROR);
            errorCode(send($kernel, 'POST', '/products', $body), 422, 'validation_failed');
        }
        errorCode(send($kernel, 'POST', '/products', '{"name":"Float","category":"tools","priceCents":250.0}'), 422, 'validation_failed');
        check(data(send($kernel, 'GET', '/products'), 200)['total'] === 0, 'Invalid creates must not write data.');
        $product = data(send($kernel, 'POST', '/products', json_encode($valid, JSON_THROW_ON_ERROR)), 201)['data'];
        $numericField = send($kernel, 'PATCH', '/products/1', '{"0":true}');
        errorCode($numericField, 422, 'validation_failed');
        check(json_decode((string) $numericField->getContent(), false, 64, JSON_THROW_ON_ERROR)->error->fields instanceof stdClass, 'Field errors must remain a JSON object.');
        foreach (['{}', '{"name":null}', '{"category":null}', '{"priceCents":null}', '{"name":"Changed","priceCents":-1}', '{"extra":true}'] as $body) {
            $error = errorCode(send($kernel, 'PATCH', '/products/1', $body), 422, 'validation_failed');
            check(isset($error['fields']), 'Validation must identify fields.');
            check(data(send($kernel, 'GET', '/products/1'), 200)['data'] === $product, 'Failed patches must not change data.');
        }
        $boundary = ['name' => str_repeat('x', 120), 'category' => str_repeat('a', 30), 'priceCents' => 1000000];
        check(data(send($kernel, 'PATCH', '/products/1', json_encode($boundary, JSON_THROW_ON_ERROR)), 200)['data']['priceCents'] === 1000000, 'Valid boundary values must work.');
        foreach ([['name' => str_repeat('x', 121)], ['category' => str_repeat('a', 31)]] as $input) {
            errorCode(send($kernel, 'PATCH', '/products/1', json_encode($input, JSON_THROW_ON_ERROR)), 422, 'validation_failed');
        }
    },
    'JSON parsing and media types' => static function (): void {
        $kernel = ApplicationFactory::create();
        foreach (['', '{', '[]', 'null', '42', '"text"', '{"name":"Item",}'] as $body) {
            errorCode(send($kernel, 'POST', '/products', $body), 400, 'invalid_json');
        }
        $valid = '{"name":"Item","category":"tools","priceCents":100}';
        errorCode(send($kernel, 'POST', '/products', $valid, 'text/plain'), 415, 'unsupported_media_type');
        errorCode(send($kernel, 'POST', '/products', $valid, ''), 415, 'unsupported_media_type');
        errorCode(send($kernel, 'POST', '/products?name=FromQuery', '{}'), 422, 'validation_failed');
        check(data(send($kernel, 'POST', '/products', $valid, 'application/json; charset=utf-8'), 201)['data']['id'] === 1, 'JSON media type parameters must work.');
    },
    'framework route and method errors' => static function (): void {
        $kernel = ApplicationFactory::create();
        foreach (['/missing', '/products/0', '/products/-1', '/products/abc', '/products/9999999999'] as $uri) {
            errorCode(send($kernel, 'GET', $uri), 404, 'not_found');
        }
        $response = send($kernel, 'PUT', '/products');
        errorCode($response, 405, 'method_not_allowed');
        $allow = $response->headers->get('Allow', '');
        check(str_contains($allow, 'GET') && str_contains($allow, 'POST'), 'Method errors must preserve the Allow header.');
        $head = send($kernel, 'HEAD', '/products');
        check($head->getStatusCode() === 200 && $head->getContent() === '', 'HEAD must use framework response preparation.');
    },
    'kernel instances keep separate state' => static function (): void {
        $first = ApplicationFactory::create();
        $second = ApplicationFactory::create();
        data(send($first, 'POST', '/products', '{"name":"First","category":"tools","priceCents":100}'), 201);
        check(data(send($second, 'GET', '/products'), 200)['total'] === 0, 'Factories must not share a repository.');
        check(data(send($second, 'POST', '/products', '{"name":"Second","category":"books","priceCents":200}'), 201)['data']['id'] === 1, 'Factories must have separate ID sequences.');
        check(data(send($first, 'GET', '/products/1'), 200)['data']['name'] === 'First', 'Interleaved requests must use the correct kernel.');
        check(data(send($second, 'GET', '/products/1'), 200)['data']['name'] === 'Second', 'Interleaved requests must retain separate values.');
    },
];

$failures = 0;
foreach ($tests as $name => $test) {
    try {
        $test();
        fwrite(STDOUT, "PASS {$name}\n");
    } catch (Throwable $exception) {
        ++$failures;
        fwrite(STDERR, "FAIL {$name}: {$exception->getMessage()}\n{$exception->getTraceAsString()}\n");
    }
}
fwrite(STDOUT, sprintf("%d tests, %d failures\n", count($tests), $failures));
exit($failures === 0 ? 0 : 1);
