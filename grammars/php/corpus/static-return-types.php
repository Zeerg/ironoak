<?php
abstract class FactoryBase {
    abstract public function create(): static;
    abstract protected static function &reference(): static;
}

class StaticFactory {
    public function make(): static { return new static; }
    public function &borrow(): static { return $this; }
    public static function build(): static { return new static; }

    public function callbacks() {
        $plain = function (): static { return new static; };
        $captured = function () use ($plain): static { return $this; };
        $reference = function &(): static { return $this; };
        $static = static function (): static { return new static; };
        $staticReference = static function &(): static { return new static; };
        $arrow = fn (): static => new static;
        $staticArrow = static fn (): static => new static;
        return $plain;
    }
}
