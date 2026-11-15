<?php
function maybeCount(): int|false {
    return false;
}

function alwaysReady(): true {
    return true;
}

$fractions = [.1, 1., 1e3, 1.2E+3, .5e-2, 1.e3];
$numbers = [100_000, 0xC2, 0xCA_FE, 0b10_01, 0o7_1, 1_000.5_0e+1_0];
$items = [];
foreach ($items as &$value) {
    $value = .1;
}
foreach ($items as $key => &$value) {
    $value = $key;
}
include 'one.php';
include_once __DIR__ . '/two.php';
require ('three.php');
require_once $path;
function yieldItems($items) {
    $bool = true;
    yield;
    yield new Value();
    yield 'key' => $items[0];
    yield from $items;
}
$int = 1;
$from = $loader->from();
$comparison = $left <=> $right;
$ordered = $left < $middle <=> $right;
$assigned = $left <=> $value = lookup();
class LoaderNames {
    public function include() {
        $include = 'four.php';
        return $include;
    }
}
$loader->require();
