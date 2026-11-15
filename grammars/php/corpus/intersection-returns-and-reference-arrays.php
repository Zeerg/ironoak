<?php
interface FirstContract {}
interface SecondContract {}
interface ThirdContract {}

function both(): FirstContract&SecondContract {}
function triple(): FirstContract&SecondContract&ThirdContract {}
function absolute(): \Ns\First&\Ns\Second {}
function &shared(): FirstContract&SecondContract {}
function oldReference(?FirstContract &$value = null): FirstContract|SecondContract {}

interface IntersectionProvider
{
    public function get(): FirstContract&SecondContract;
    public function &reference(): FirstContract&SecondContract;
}

class IntersectionReader
{
    public function read(): FirstContract&SecondContract {}
    public function &reference(): FirstContract&SecondContract {}
    public function matches($value)
    {
        return $value instanceof $this->type;
    }
}

$closure = function (): FirstContract&SecondContract {};
$reference = function &(): FirstContract&SecondContract {};
$staticClosure = static function (): FirstContract&SecondContract {};
$staticReference = static function &(): FirstContract&SecondContract {};
$arrow = fn (): FirstContract&SecondContract => $value;
$staticArrow = static fn (): FirstContract&SecondContract => $value;
$member = $value instanceof $holder->type;
$nested = $value instanceof $holder->metadata->type;
$comparison = $value instanceof $holder->type < 1;
$combined = !$value instanceof $holder->type && $ready;
$ordinary = $value instanceof FirstContract;
$variable = $value instanceof $class;
$parenthesized = $value instanceof ($classes[0]);

$references = [
    'plain' => &$options,
    'member' => &$holder->value,
    'index' => &$values[0],
    'dynamic' => &$holder->{$key},
    'static' => &Storage::$value,
    'ordinary' => $value,
    ...$others,
];
