<?php

class Test {
    public (A&B)|C|null $prop;
}

function test((A&B)|(A&C) $a): A|(A&B)|(A&C)|D {}

function test((Type&MoreTypes)|A|B &... $b) {}

function test(A|B|(Type&MoreTypes)|C &$b) {}
