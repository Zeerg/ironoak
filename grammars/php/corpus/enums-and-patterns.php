<?php
enum Staff {
    case Taylor;
    case Joe;
}

enum Role: int {
    case User = 1;
    case Admin = 3;

    public function label(): string {
        return 'role';
    }
}

enum Status: string implements Named {
    case Ready = 'ready';
    public const DEFAULT_NAME = 'ready';
}

foreach ($payloads as [$body, $expected]) {
    inspect($body, $expected);
}
foreach ($payloads as $key => [$body, [$expected, &$value],]) {
    inspect($key, $body, $expected, $value);
}
