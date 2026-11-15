<?php
$page = <<<HTML
    <script{$this->nonceAttribute()}>
    window.addEventListener('{$this->prefetchEvent}', () => { run(); });
    const values = {$assets};
    </script>
    HTML;
$quoted = <<<"TEXT"
Hello $name. Literal \$escaped and {$object->values['key']}.
Escapes \n \x41 \101 \u{41}. Literal \q, then \{$object->name}.
{ plain braces } $ 12
TEXT;
$nested = <<<NESTED
{$object->{$field}} {$object->call($first, ['key' => $second])}
NESTED;
$empty = <<<EMPTY
EMPTY;
$literal = <<<'RAW'
{$literal} $literal
RAW;
$after = 2 ** 3;
