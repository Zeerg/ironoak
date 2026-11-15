<?php

declare(strict_types=1);

namespace Golden\Taskboard\Http;

use RuntimeException;

final class ApiException extends RuntimeException
{
    /** @param array<array-key, string> $fields */
    public function __construct(
        public readonly int $status,
        public readonly string $errorCode,
        string $message,
        public readonly array $fields = [],
    ) {
        parent::__construct($message);
    }

    /** @param array<array-key, string> $fields */
    public static function validation(array $fields): self
    {
        return new self(422, 'validation_failed', 'Check the request fields.', $fields);
    }

    public function payload(): array
    {
        $error = ['code' => $this->errorCode, 'message' => $this->getMessage()];
        if ($this->fields !== []) {
            $error['fields'] = (object) $this->fields;
        }

        return ['error' => $error];
    }
}
