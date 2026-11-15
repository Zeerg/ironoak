<?php

class Test {
    public A&B $prop;
}

function test(A&B $a): A&B {}

function test(Type&MoreTypes &... $b) {}

function test(Type&MoreTypes &$b) {}
