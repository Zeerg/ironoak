
<?php

$a =& new B;
$a = &$x;

function test($a, &... $b) {}
function test($a, Type &... $b) {}

static fn(&$x) => $x;
fn&($x) => $x;

function() use($a, &$b) {};
function &($a) {};

foreach ($a as &$b) {}
foreach ($a as $b => &$c) {}

f(&$a);

function a(&$b) {}
function &a($b) {}

$target = &$GLOBALS['_' . \strtoupper($array)];

array('a', &$b, 'c' => 'd', 'e' => &$f);

[&$x];

list(&$v) = $x;

list('k' => &$v) = $x;

[&$v] = $x;

['k' => &$v] = $x;

class A {
    function foo() {
        $this->a = 3;
        return [&$this->a];
    }
}

