
<?php

interface Named {
    public string $fullName { get; set; }
}

class User implements Named {
    public function __construct(
        public string $username { set => strtolower($value); },
    ) {}
    public string $fullName {
        get => $this->first . " " . $this->last;
        set {
            [$this->first, $this->last] = explode(' ', $value, 2);
            $this->isModified = true;
        }
    }
    public string $foo {
        set (string $value) {
            return strtoupper($value);
        }
    }
    public string $bar = 'default' {
        final set => strtoupper($value);
    }
    public string $baz {
        &get {
          return $this->baz;
        }
    }
    public $prop {
        #[A] get {}
        #[B] set {}
    }
}

