<?php
interface ReferenceProvider
{
    public function &entry(): array;
}

abstract class ReferenceBase
{
    abstract protected function &value(): string;
}

class ReferenceNames implements ReferenceProvider
{
    private array $data = [];

    public function &entry(): array
    {
        return $this->data;
    }

    public function &plain()
    {
        return $this->data;
    }

    public static function &make(): static
    {
        static $instance;
        return $instance;
    }

    public function private(string $channel): string
    {
        return $channel;
    }

    public function protected() {}
    public function public() {}
}

function &shared(): array
{
    static $values = [];
    return $values;
}

function &untyped()
{
    static $value;
    return $value;
}

function retryLabel($callback)
{
    $attempts = 0;
    beginning:
    $attempts++;
    if ($attempts < 2) {
        goto beginning;
    }
    goto finished;
    finished:
    return $callback();
}

$object = new ReferenceNames;
$object->private('channel');
$object->protected();
$object->public();
$goto = 1;
