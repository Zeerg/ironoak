<?php
$spaces = <<<'TEXT'
    first "$literal"
      second

    TEXT;
$empty = <<<'EMPTY_TEXT'
    EMPTY_TEXT;
$values = [<<<'FIRST'
  one
  FIRST, <<<'SECOND'
    two
    SECOND];
$prefix = <<<'LABEL'
  LABELsuffix
  LABEL1
  LABEL_
  LABEL;
