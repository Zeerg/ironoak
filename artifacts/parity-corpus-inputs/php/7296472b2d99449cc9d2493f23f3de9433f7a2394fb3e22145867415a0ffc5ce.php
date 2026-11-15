
<?php

class Point {
    public function __construct(
        public float $x = 0.0,
        float $y = 0.0,
        private float $z = 0.0,
        private bool &$flag,
    ) {}
}

