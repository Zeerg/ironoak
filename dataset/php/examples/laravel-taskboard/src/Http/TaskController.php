<?php

declare(strict_types=1);

namespace Golden\Taskboard\Http;

use Golden\Taskboard\Domain\Task;
use Golden\Taskboard\Service\TaskService;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;
use JsonException;
use stdClass;
use Symfony\Component\HttpFoundation\Response;

final class TaskController
{
    public function __construct(private readonly TaskService $tasks)
    {
    }

    public function index(Request $request): JsonResponse
    {
        $tasks = $this->tasks->search($request->query->all());

        return new JsonResponse([
            'data' => array_map(static fn (Task $task): array => $task->toArray(), $tasks),
            'total' => count($tasks),
        ]);
    }

    public function store(Request $request): JsonResponse
    {
        $task = $this->tasks->create($this->body($request));

        return new JsonResponse(['data' => $task->toArray()], 201, ['Location' => '/tasks/' . $task->id]);
    }

    public function show(string $id): JsonResponse
    {
        return new JsonResponse(['data' => $this->tasks->get((int) $id)->toArray()]);
    }

    public function update(Request $request, string $id): JsonResponse
    {
        return new JsonResponse(['data' => $this->tasks->update((int) $id, $this->body($request))->toArray()]);
    }

    public function destroy(string $id): Response
    {
        $this->tasks->delete((int) $id);

        return new Response('', 204);
    }

    private function body(Request $request): array
    {
        $mediaType = strtolower(trim(explode(';', $request->headers->get('Content-Type', ''))[0]));
        if ($mediaType !== 'application/json') {
            throw new ApiException(415, 'unsupported_media_type', 'Use application/json.');
        }
        try {
            $decoded = json_decode($request->getContent(), false, 64, JSON_THROW_ON_ERROR);
        } catch (JsonException) {
            throw new ApiException(400, 'invalid_json', 'Supply a valid JSON object.');
        }
        if (!$decoded instanceof stdClass) {
            throw new ApiException(400, 'invalid_json', 'Supply a JSON object.');
        }

        return get_object_vars($decoded);
    }
}
