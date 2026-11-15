
<?php

class User {
    public private(set) string $foo;
    public private(set) static string $foo;
    private(set) (Foo&Bar)|null $foo;
    private (Foo&Bar)|null $foo;
    public protected(set) string $foo;
    protected(set) string $foo;
    public function __construct(
        private(set) string $title,
        private(set) Author $author,
        private(set) int $pubYear,
    ) {}
}

