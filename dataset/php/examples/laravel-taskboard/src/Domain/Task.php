<?php

declare(strict_types=1);

namespace Golden\Taskboard\Domain;

final readonly class Task
{
    public const STATUSES = ['todo', 'doing', 'done'];

    public function __construct(
        public int $id,
        public string $title,
        public string $status,
        public int $priority,
    ) {
    }

    /** @return array{id: int, title: string, status: string, priority: int} */
    public function toArray(): array
    {
        return [
            'id' => $this->id,
            'title' => $this->title,
            'status' => $this->status,
            'priority' => $this->priority,
        ];
    }
}
