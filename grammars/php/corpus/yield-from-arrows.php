<?php
function arrowGenerators($iterator, $fallback, $ready)
{
    $plain = fn () => yield from $iterator;
    $static = static fn () => yield from $iterator;
    $typed = fn (): iterable => yield from $iterator;
    $staticTyped = static fn (): iterable => yield from $iterator;
    $coalesced = fn () => yield from $iterator ?? $fallback;
    $conditional = fn () => yield from $ready ? $iterator : $fallback;
    $assignment = fn () => yield from $copy = $iterator;
    $included = fn () => yield from include 'generators.php';
    $throwing = fn () => yield from throw new Exception;
    $nested = fn () => yield from fn () => $iterator;
    $normal = fn () => $iterator;
    yield from $iterator;
    return [$plain, $static, $typed, $staticTyped, $normal];
}
