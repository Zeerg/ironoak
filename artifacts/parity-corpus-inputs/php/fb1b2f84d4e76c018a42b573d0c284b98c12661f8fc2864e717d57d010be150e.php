
<?php

// old style
(new Foo())::CONSTANT;
(new Foo())::$staticProperty;
(new Foo())::staticMethod();
(new Foo())->property;
(new Foo())->method();
(new Foo())();
(new Foo(['value']))[0];

// class name
new Foo()::CONSTANT;
new Foo()::$staticProperty;
new Foo()::staticMethod();
new Foo()->property;
new Foo()->method();
new Foo()();
new Foo(['value'])[0];

// dynamic class name
new $fooClass()::CONSTANT;
new $fooClass()::$staticProperty;
new $fooClass()::staticMethod();
new $fooClass()->property;
new $fooClass()->method();
new $fooClass()();
new $fooClass(['value'])[0];

// expression
new (trim(' Foo '))()::CONSTANT;
new (trim(' Foo '))()::$staticProperty;
new (trim(' Foo '))()::staticMethod();
new (trim(' Foo '))()->property;
new (trim(' Foo '))()->method();
new (trim(' Foo '))()();
new (trim(' Foo '))(['value'])[0];

// anonymous class
new class { const CONSTANT = 'constant'; }::CONSTANT;
new class { public static $staticProperty = 'staticProperty'; }::$staticProperty;
new class { public static function staticMethod() { return 'staticMethod'; } }::staticMethod();
new class { public $property = 'property'; }->property;
new class { public function method() { return 'method'; } }->method();
new class { public function __invoke() { return '__invoke'; } }();
new class (['value']) extends ArrayObject {}[0];
