<?php
class ContextNames {
    public static int $instances = 0;
    public int $count = 0;
    public string $namespace = '';

    public function namespace() {
        return $this->namespace;
    }
}

$function = null;
$abstract = 'value';
$namespace = 'App';
$fn = fn ($value) => $value;
$object = new ContextNames();
(fn () => $object->namespace = 'App')->call($object);
$reduce = function (&$result, $element) {
    $result += $element;
};
function referenceValues(int &$value = 1, &...$rest) {
    $value++;
}
$object->count++;
--$object->count;
ContextNames::$instances++;
static::$instances--;
$items[0]++;
++ $object->{$name};
$object->$name--;
