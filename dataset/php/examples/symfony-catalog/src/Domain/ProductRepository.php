<?php

declare(strict_types=1);

namespace Golden\Catalog\Domain;

final class ProductRepository
{
    /** @var array<int, Product> */
    private array $products = [];
    private int $nextId = 1;

    public function insert(string $name, string $category, int $priceCents): Product
    {
        $product = new Product($this->nextId++, $name, $category, $priceCents);
        $this->products[$product->id] = $product;

        return $product;
    }

    public function find(int $id): ?Product
    {
        return $this->products[$id] ?? null;
    }

    /** @return list<Product> */
    public function matching(?string $category, ?int $maxPriceCents): array
    {
        return array_values(array_filter(
            $this->products,
            static fn (Product $product): bool => ($category === null || $product->category === $category)
                && ($maxPriceCents === null || $product->priceCents <= $maxPriceCents),
        ));
    }

    public function replace(Product $product): void
    {
        $this->products[$product->id] = $product;
    }

    public function remove(int $id): void
    {
        unset($this->products[$id]);
    }
}
