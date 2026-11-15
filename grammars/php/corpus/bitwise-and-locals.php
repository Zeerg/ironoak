<?php
function counter() {
    static $count = 1, $cache;
    static $ready = false;
    return $count++;
}

$mixed = 1 | 2 ^ 3 & 4 == 5 && 6;
$flags |= JSON_UNESCAPED_UNICODE;
$flags &= $mask;
$flags ^= 4;
$right = $mask & $value = load();
$nested = $mask ^ $value |= load();
$created = new ($factory->className());
$constructed = new ($factory->className())($argument);
$built = (new ($factory->className()))->build();
