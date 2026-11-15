<?php

abstract class Factory {
    abstract public function definition();
    abstract protected function name(): string;
    abstract protected function count(): int;
    abstract static public function make(): static;
    abstract public static function other(): static;
}

$first = $callback ?? fn ($scale) => $scale <= 1000 && $scale >= -1000;
$second = $callback ?: static fn () => null;
$third = $ready ? fn () => false : fn () => true;
$fourth = $callback ?: fn (): int => 1;
