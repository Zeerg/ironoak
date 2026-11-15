<?php
interface Contract {}
class Base {}

$plain = new class {};
$marked = new #[Marker] class {};
$constructed = new #[Marker('queue')] class(1) {};
$derived = new #[Marker] class extends Base {};
$derivedArgs = new #[Marker] class(1) extends Base {};
$contract = new #[Marker] class implements Contract {};
$contractArgs = new #[Marker] class(1) implements Contract {};
$combined = new #[Marker] class extends Base implements Contract {};
$combinedArgs = new #[Marker] #[Other(flag: true)] class(1) extends Base implements Contract {};

class ReferencePromotion
{
    public function __construct(
        private &$called,
        public int &$count,
        protected &$fallback = null,
        private array &$values = [],
        public $ordinary = null,
        protected string $label = 'item',
        public readonly int $limit = 1,
    ) {}

    public function invoke($method, $parameters)
    {
        $first = static::{$method}(...$parameters);
        $second = self::{'call'}(1);
        return $first ?? $second;
    }
}

$a = ReferencePromotion::{$method}(1);
$b = $object::{__CLASS__}();
$c = $object::{$method}(...$parameters);
$d = $object::{pick($method)}(2)->value;
$e = $object::public(3);
