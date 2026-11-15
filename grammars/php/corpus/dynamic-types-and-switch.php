<?php
class DynamicTypes {
    public function __construct(
        public readonly int $userId,
        readonly protected string $name = 'guest',
        private readonly ?array $options = null,
    ) {}

    public function accepts($value, string $type): bool {
        return !$value instanceof $type || $value instanceof static;
    }
}

foreach ($groups as $group) {
    foreach ($group as $value) {
        switch ($value) {
            case 0:
            case 1;
                continue 2;
            case 2:
                switch ($value + 1) {
                    default:
                        break (2);
                }
                break;
            default:
                continue;
        }
    }
}
$result = $object instanceof $type;
$qualified = $object instanceof \Domain\Value;
$object->switch();
$continue = 1;
