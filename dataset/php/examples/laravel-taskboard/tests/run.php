<?php

declare(strict_types=1);

use Golden\Taskboard\Application;
use Golden\Taskboard\ApplicationFactory;
use Illuminate\Http\Request;
use Symfony\Component\HttpFoundation\Response;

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

function send(Application $app, string $method, string $uri, string $body = '', string $type = 'application/json'): Response
{
    return $app->handle(Request::create($uri, $method, [], [], [], [
        'CONTENT_TYPE' => $type,
        'HTTP_ACCEPT' => 'application/json',
    ], $body));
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
        check($booted instanceof Application, 'Bootstrap must return an application.');
        check(data(send($booted, 'GET', '/tasks'), 200) === ['data' => [], 'total' => 0], 'The repository must start empty.');
        $created = send($booted, 'POST', '/tasks', '{"title":" Review release notes ","status":"doing","priority":2}');
        $task = data($created, 201)['data'];
        check($task === ['id' => 1, 'title' => 'Review release notes', 'status' => 'doing', 'priority' => 2], 'Creation must preserve typed values.');
        check($created->headers->get('Location') === '/tasks/1', 'Missing item location.');
        check(data(send($booted, 'GET', '/tasks/1'), 200)['data'] === $task, 'Read must return the saved task.');
        $updated = data(send($booted, 'PATCH', '/tasks/1', '{"status":"done"}'), 200)['data'];
        check($updated === array_replace($task, ['status' => 'done']), 'Patch must retain omitted fields.');
        check(data(send($booted, 'GET', '/tasks?status=done'), 200)['total'] === 1, 'The update must reach the list route.');
        $deleted = send($booted, 'DELETE', '/tasks/1');
        check($deleted->getStatusCode() === 204 && $deleted->getContent() === '', 'Delete must return an empty 204 response.');
        errorCode(send($booted, 'GET', '/tasks/1'), 404, 'not_found');
        errorCode(send($booted, 'DELETE', '/tasks/1'), 404, 'not_found');
        errorCode(send($booted, 'PATCH', '/tasks/1', '{"title":"Missing"}'), 404, 'not_found');
        $next = data(send($booted, 'POST', '/tasks', '{"title":"Next task"}'), 201)['data'];
        check($next['id'] === 2 && $next['status'] === 'todo' && $next['priority'] === 3, 'IDs must not be reused; defaults must apply.');
    },
    'combined filters and query errors' => static function (): void {
        $app = ApplicationFactory::create();
        foreach (['{"title":"Release notes","status":"doing"}', '{"title":"Release build","status":"done"}', '{"title":"Write guide","status":"doing"}'] as $body) {
            data(send($app, 'POST', '/tasks', $body), 201);
        }
        $list = data(send($app, 'GET', '/tasks?status=doing&q=RELEASE'), 200);
        check($list['total'] === 1 && $list['data'][0]['id'] === 1, 'Filters must combine and ignore ASCII case.');
        check(data(send($app, 'GET', '/tasks?q=absent'), 200) === ['data' => [], 'total' => 0], 'No match must return an empty list.');
        check(array_column(data(send($app, 'GET', '/tasks'), 200)['data'], 'id') === [1, 2, 3], 'List order must follow creation order.');
        foreach (['status=unknown', 'status[]=done', 'q[]=release', 'unused=yes', 'q=' . str_repeat('x', 121)] as $query) {
            errorCode(send($app, 'GET', '/tasks?' . $query), 422, 'validation_failed');
        }
    },
    'field validation and atomic updates' => static function (): void {
        $app = ApplicationFactory::create();
        foreach (['{}', '{"title":" "}', '{"title":42}', '{"title":null}', '{"title":"Task","status":null}', '{"title":"Task","priority":"2"}', '{"title":"Task","priority":true}', '{"title":"Task","priority":0}', '{"title":"Task","priority":6}', '{"title":"Task","extra":true}'] as $body) {
            errorCode(send($app, 'POST', '/tasks', $body), 422, 'validation_failed');
        }
        errorCode(send($app, 'POST', '/tasks', json_encode(['title' => str_repeat('x', 121)], JSON_THROW_ON_ERROR)), 422, 'validation_failed');
        check(data(send($app, 'GET', '/tasks'), 200)['total'] === 0, 'Invalid creates must not write data.');
        $task = data(send($app, 'POST', '/tasks', '{"title":"Original"}'), 201)['data'];
        $numericField = send($app, 'PATCH', '/tasks/1', '{"0":true}');
        errorCode($numericField, 422, 'validation_failed');
        check(json_decode((string) $numericField->getContent(), false, 64, JSON_THROW_ON_ERROR)->error->fields instanceof stdClass, 'Field errors must remain a JSON object.');
        foreach (['{}', '{"title":null}', '{"priority":null}', '{"title":"Changed","status":"unknown"}', '{"extra":true}'] as $body) {
            $error = errorCode(send($app, 'PATCH', '/tasks/1', $body), 422, 'validation_failed');
            check(isset($error['fields']), 'Validation must identify fields.');
            check(data(send($app, 'GET', '/tasks/1'), 200)['data'] === $task, 'Failed patches must not change data.');
        }
        $boundary = data(send($app, 'PATCH', '/tasks/1', json_encode(['title' => str_repeat('x', 120), 'priority' => 5], JSON_THROW_ON_ERROR)), 200)['data'];
        check(strlen($boundary['title']) === 120 && $boundary['priority'] === 5, 'Valid boundary values must work.');
    },
    'JSON parsing and media types' => static function (): void {
        $app = ApplicationFactory::create();
        foreach (['', '{', '[]', 'null', '42', '"text"', '{"title":"Task",}'] as $body) {
            errorCode(send($app, 'POST', '/tasks', $body), 400, 'invalid_json');
        }
        errorCode(send($app, 'POST', '/tasks', '{"title":"Task"}', 'text/plain'), 415, 'unsupported_media_type');
        errorCode(send($app, 'POST', '/tasks', '{"title":"Task"}', ''), 415, 'unsupported_media_type');
        errorCode(send($app, 'POST', '/tasks?title=FromQuery', '{}'), 422, 'validation_failed');
        check(data(send($app, 'POST', '/tasks', '{"title":"Task"}', 'application/json; charset=utf-8'), 201)['data']['id'] === 1, 'JSON media type parameters must work.');
    },
    'framework route and method errors' => static function (): void {
        $app = ApplicationFactory::create();
        foreach (['/missing', '/tasks/0', '/tasks/-1', '/tasks/abc', '/tasks/9999999999'] as $uri) {
            errorCode(send($app, 'GET', $uri), 404, 'not_found');
        }
        $response = send($app, 'PUT', '/tasks');
        errorCode($response, 405, 'method_not_allowed');
        $allow = $response->headers->get('Allow', '');
        check(str_contains($allow, 'GET') && str_contains($allow, 'POST'), 'Method errors must preserve the Allow header.');
        $head = send($app, 'HEAD', '/tasks');
        check($head->getStatusCode() === 200 && $head->getContent() === '', 'HEAD must use framework response preparation.');
    },
    'application instances keep separate state' => static function (): void {
        $first = ApplicationFactory::create();
        $second = ApplicationFactory::create();
        data(send($first, 'POST', '/tasks', '{"title":"First"}'), 201);
        check(data(send($second, 'GET', '/tasks'), 200)['total'] === 0, 'Factories must not share a repository.');
        check(data(send($second, 'POST', '/tasks', '{"title":"Second"}'), 201)['data']['id'] === 1, 'Factories must have separate ID sequences.');
        check(data(send($first, 'GET', '/tasks/1'), 200)['data']['title'] === 'First', 'Interleaved requests must use the correct container.');
        check(data(send($second, 'GET', '/tasks/1'), 200)['data']['title'] === 'Second', 'Interleaved requests must retain separate values.');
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
