<?php
function loadConfig($path, $fallback) {
    $config = require $path;
    $merged = merge(require_once ($path . '.php'), $fallback);
    $nested = include include_once 'inner.php';
    $ready && throw new Failure();
    $value = $ready ? $config : throw new Failure();
    $matches = $value instanceof ((string) $className);
    foreach ($handlers as ['threshold' => $threshold, 'handler' => &$handler]) {
        inspect($threshold, $handler);
    }
    foreach ($handlers as [0 => [$first, $second]]) {
        inspect($first, $second);
    }
    return require $path . '/app.php';
}
