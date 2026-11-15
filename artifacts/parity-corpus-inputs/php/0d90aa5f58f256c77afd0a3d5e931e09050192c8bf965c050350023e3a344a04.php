
<?php

class User {
    public function __construct(
        public private(set) string $name,
        public protected(set) int $age,
        private(set) string $email,
    ) {}
}

