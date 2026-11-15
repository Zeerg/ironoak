<?php

$query = <<<'SQL_TEXT'
select "$value", '\\literal', {$notExpanded}
SQL_TEXTsuffix
SQL_TEXT1
SQL_TEXT_
SQL_TEXT;
$values = [<<<'FIRST'
one
FIRST, <<<'SECOND'
two
SECOND];
$empty = <<<'EMPTY_TEXT'
EMPTY_TEXT;
