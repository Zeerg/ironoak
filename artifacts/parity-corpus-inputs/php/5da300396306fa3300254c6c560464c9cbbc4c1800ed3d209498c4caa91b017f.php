
<?php

clone($a, ['b' => 1]);
clone($a, withProperties: ['b' => 1]);
clone(object: $a, withProperties: ['b' => 1]);
clone(withProperties: ['b' => 1], object: $a);
clone(object: $a);
clone($a,);
clone(...$args);
clone(...);
clone();
clone($a, ?);
(clone($a, ['b' => 1]))->c();

