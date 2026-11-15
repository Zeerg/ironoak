<?php
// Functions, types, defaults, and precedence.
function add(int $left, int $right = 1): int {
    return $left + $right;
}

function describe($value) {
    echo "value=", $value;
    return null;
}

class Counter {
    public $value = 0;
    private static $step = 1;

    public function increment(int $amount = 1) {
        $this->value += $amount * self::$step;
        return $this->value;
    }

    protected function reset() {
        $this->value = 0;
    }
}

$count = 2;
$next = add($count, 3);
$message = 'count';
$joined = $message . "=" . $next;
$items = [1, 2, 3,];
$record = ["name", $joined];
$first = $items[0];
$count = $count + 1 * 2;
$count -= 1;
$ok = $count > 0 && $next != 0;
$choice = $ok ? $count : $next;

if ($ok) {
    echo $choice;
} else {
    echo "empty";
}

while ($count < 5) {
    $count += 1;
}

for ($index = 0; $index < 3; $index = $index + 1) {
    echo $items[$index];
}

foreach ($items as $item) {
    echo $item;
}

$counter = new Counter();
$result = $counter->increment(add(1, 2));
?>
