<?php

declare(strict_types=1);

namespace Golden\Catalog\Service;

use Golden\Catalog\Domain\Product;
use Golden\Catalog\Domain\ProductRepository;
use Golden\Catalog\Http\ApiException;

final class CatalogService
{
    private const CATEGORY_PATTERN = '/\A[a-z][a-z0-9-]{0,29}\z/';
    private const MAX_PRICE_CENTS = 1000000;

    public function __construct(private readonly ProductRepository $repository)
    {
    }

    /** @return list<Product> */
    public function search(array $filters): array
    {
        $errors = [];
        foreach ($filters as $key => $value) {
            if (!in_array($key, ['category', 'maxPriceCents'], true)) {
                $errors[$key] = 'Unknown filter.';
            }
        }

        $category = $filters['category'] ?? null;
        if (array_key_exists('category', $filters)
            && (!is_string($category) || preg_match(self::CATEGORY_PATTERN, $category) !== 1)) {
            $errors['category'] = 'Use a lowercase category code with 1 through 30 characters.';
        }

        $maxPrice = null;
        if (array_key_exists('maxPriceCents', $filters)) {
            $raw = $filters['maxPriceCents'];
            if (!is_string($raw) || preg_match('/\A(?:0|[1-9][0-9]{0,6})\z/', $raw) !== 1
                || (int) $raw > self::MAX_PRICE_CENTS) {
                $errors['maxPriceCents'] = 'Use decimal digits from 0 through 1000000 without leading zeros.';
            } else {
                $maxPrice = (int) $raw;
            }
        }
        if ($errors !== []) {
            throw ApiException::validation($errors);
        }

        return $this->repository->matching($category, $maxPrice);
    }

    public function get(int $id): Product
    {
        return $this->repository->find($id)
            ?? throw new ApiException(404, 'not_found', 'Product not found.');
    }

    public function create(array $input): Product
    {
        $data = $this->validate($input, false);

        return $this->repository->insert($data['name'], $data['category'], $data['priceCents']);
    }

    public function update(int $id, array $input): Product
    {
        $current = $this->get($id);
        $data = $this->validate($input, true);
        $product = new Product(
            $id,
            $data['name'] ?? $current->name,
            $data['category'] ?? $current->category,
            $data['priceCents'] ?? $current->priceCents,
        );
        $this->repository->replace($product);

        return $product;
    }

    public function delete(int $id): void
    {
        $this->get($id);
        $this->repository->remove($id);
    }

    private function validate(array $input, bool $partial): array
    {
        $errors = [];
        $data = [];
        $fields = ['name', 'category', 'priceCents'];
        foreach ($input as $key => $value) {
            if (!in_array($key, $fields, true)) {
                $errors[$key] = 'Unknown field.';
            }
        }
        if ($partial && $input === []) {
            $errors['_body'] = 'Supply at least one field.';
        }
        if (!$partial) {
            foreach ($fields as $field) {
                if (!array_key_exists($field, $input)) {
                    $errors[$field] = 'Field is required.';
                }
            }
        }
        if (array_key_exists('name', $input)) {
            $name = is_string($input['name']) ? trim($input['name']) : '';
            if ($name === '' || strlen($name) > 120) {
                $errors['name'] = 'Use a nonempty string with at most 120 bytes.';
            } else {
                $data['name'] = $name;
            }
        }
        if (array_key_exists('category', $input)) {
            if (!is_string($input['category']) || preg_match(self::CATEGORY_PATTERN, $input['category']) !== 1) {
                $errors['category'] = 'Use a lowercase category code with 1 through 30 characters.';
            } else {
                $data['category'] = $input['category'];
            }
        }
        if (array_key_exists('priceCents', $input)) {
            if (!is_int($input['priceCents']) || $input['priceCents'] < 0 || $input['priceCents'] > self::MAX_PRICE_CENTS) {
                $errors['priceCents'] = 'Use an integer from 0 through 1000000.';
            } else {
                $data['priceCents'] = $input['priceCents'];
            }
        }
        if ($errors !== []) {
            throw ApiException::validation($errors);
        }

        return $data;
    }
}
