<?php

declare(strict_types=1);

namespace Golden\Taskboard\Domain;

final class TaskRepository
{
    /** @var array<int, Task> */
    private array $tasks = [];
    private int $nextId = 1;

    public function insert(string $title, string $status, int $priority): Task
    {
        $task = new Task($this->nextId++, $title, $status, $priority);
        $this->tasks[$task->id] = $task;

        return $task;
    }

    public function find(int $id): ?Task
    {
        return $this->tasks[$id] ?? null;
    }

    /** @return list<Task> */
    public function matching(?string $status, string $search): array
    {
        return array_values(array_filter(
            $this->tasks,
            static fn (Task $task): bool => ($status === null || $task->status === $status)
                && ($search === '' || stripos($task->title, $search) !== false),
        ));
    }

    public function replace(Task $task): void
    {
        $this->tasks[$task->id] = $task;
    }

    public function remove(int $id): void
    {
        unset($this->tasks[$id]);
    }
}
