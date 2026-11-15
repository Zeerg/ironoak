<?php

declare(strict_types=1);

namespace Golden\Catalog\Domain;

final readonly class Product
{
    public function __construct(
        public int $id,
        public string $name,
        public string $category,
        public int $priceCents,
    ) {
    }

    /** @return array{id: int, name: string, category: string, priceCents: int} */
    public function toArray(): array
    {
        return [
            'id' => $this->id,
            'name' => $this->name,
            'category' => $this->category,
            'priceCents' => $this->priceCents,
        ];
    }
}
