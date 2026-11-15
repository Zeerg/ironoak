<?php

declare(strict_types=1);

namespace Golden\Taskboard\Service;

use Golden\Taskboard\Domain\Task;
use Golden\Taskboard\Domain\TaskRepository;
use Golden\Taskboard\Http\ApiException;

final class TaskService
{
    public function __construct(private readonly TaskRepository $repository)
    {
    }

    /** @return list<Task> */
    public function search(array $filters): array
    {
        $errors = [];
        foreach ($filters as $key => $value) {
            if (!in_array($key, ['status', 'q'], true)) {
                $errors[$key] = 'Unknown filter.';
            }
        }

        $status = $filters['status'] ?? null;
        if (array_key_exists('status', $filters)
            && (!is_string($status) || !in_array($status, Task::STATUSES, true))) {
            $errors['status'] = 'Use todo, doing, or done.';
        }
        $search = array_key_exists('q', $filters) ? $filters['q'] : '';
        if (!is_string($search) || strlen($search) > 120) {
            $errors['q'] = 'Use a string with at most 120 bytes.';
        }
        if ($errors !== []) {
            throw ApiException::validation($errors);
        }

        return $this->repository->matching($status, trim($search));
    }

    public function get(int $id): Task
    {
        return $this->repository->find($id)
            ?? throw new ApiException(404, 'not_found', 'Task not found.');
    }

    public function create(array $input): Task
    {
        $data = $this->validate($input, false);

        return $this->repository->insert($data['title'], $data['status'] ?? 'todo', $data['priority'] ?? 3);
    }

    public function update(int $id, array $input): Task
    {
        $current = $this->get($id);
        $data = $this->validate($input, true);
        $task = new Task(
            $id,
            $data['title'] ?? $current->title,
            $data['status'] ?? $current->status,
            $data['priority'] ?? $current->priority,
        );
        $this->repository->replace($task);

        return $task;
    }

    public function delete(int $id): void
    {
        $this->get($id);
        $this->repository->remove($id);
    }

    private function validate(array $input, bool $partial): array
    {
        $errors = [];
        $data = [];
        foreach ($input as $key => $value) {
            if (!in_array($key, ['title', 'status', 'priority'], true)) {
                $errors[$key] = 'Unknown field.';
            }
        }
        if ($partial && $input === []) {
            $errors['_body'] = 'Supply at least one field.';
        }
        if (!$partial && !array_key_exists('title', $input)) {
            $errors['title'] = 'Title is required.';
        }
        if (array_key_exists('title', $input)) {
            $title = is_string($input['title']) ? trim($input['title']) : '';
            if ($title === '' || strlen($title) > 120) {
                $errors['title'] = 'Use a nonempty string with at most 120 bytes.';
            } else {
                $data['title'] = $title;
            }
        }
        if (array_key_exists('status', $input)) {
            if (!is_string($input['status']) || !in_array($input['status'], Task::STATUSES, true)) {
                $errors['status'] = 'Use todo, doing, or done.';
            } else {
                $data['status'] = $input['status'];
            }
        }
        if (array_key_exists('priority', $input)) {
            if (!is_int($input['priority']) || $input['priority'] < 1 || $input['priority'] > 5) {
                $errors['priority'] = 'Use an integer from 1 through 5.';
            } else {
                $data['priority'] = $input['priority'];
            }
        }
        if ($errors !== []) {
            throw ApiException::validation($errors);
        }

        return $data;
    }
}
