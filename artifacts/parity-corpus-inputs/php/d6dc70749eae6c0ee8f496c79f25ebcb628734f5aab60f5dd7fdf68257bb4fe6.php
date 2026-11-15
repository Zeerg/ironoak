
<?php

namespace Foo\Bar\Baz;

function test() {
    $a = namespace\CONSTANT;
    $a = namespace\sub\CONSTANT;
    new namespace\Qux();
    new namespace\sub\Qux();
}

