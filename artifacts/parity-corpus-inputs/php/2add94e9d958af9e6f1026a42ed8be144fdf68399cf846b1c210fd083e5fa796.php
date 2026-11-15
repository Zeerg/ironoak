
<?php

"This is {$great}";
"This square is {$square->width}00 centimeters broad.";

// Works, quoted keys only work using the curly brace syntax
"This works: {$arr['key']}";
"This works: {$arr[4][3]}";

// Works. When using multi-dimensional arrays, always use braces around arrays
// when inside of strings
"This works: {$arr['foo'][3]}";

"This works: " . $arr['foo'][3];

"This works too: {$obj->values[3]->name}";

"This is the value of the var named $name: {${$name}}";

"This is the value of the var named by the return value of getName(): {${getName()}}";

"This is the value of the var named by the return value of \$object->getName(): {${$object->getName()}}";

// Won't work, outputs: This is the return value of getName(): {getName()}
"This is the return value of getName(): {getName()}";

"{$foo->$bar}\n";

"{$foo->{$baz[1]}}\n";

"I'd like an {${beers::softdrink}}\n";

"I'd like an {${beers::$ale}}\n";

