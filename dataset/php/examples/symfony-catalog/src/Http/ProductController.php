<?php

declare(strict_types=1);

namespace Golden\Catalog\Http;

use Golden\Catalog\Domain\Product;
use Golden\Catalog\Service\CatalogService;
use JsonException;
use stdClass;
use Symfony\Component\HttpFoundation\JsonResponse;
use Symfony\Component\HttpFoundation\Request;
use Symfony\Component\HttpFoundation\Response;

final class ProductController
{
    public function __construct(private readonly CatalogService $catalog)
    {
    }

    public function index(Request $request): JsonResponse
    {
        $products = $this->catalog->search($request->query->all());

        return new JsonResponse([
            'data' => array_map(static fn (Product $product): array => $product->toArray(), $products),
            'total' => count($products),
        ]);
    }

    public function store(Request $request): JsonResponse
    {
        $product = $this->catalog->create($this->body($request));

        return new JsonResponse(['data' => $product->toArray()], 201, ['Location' => '/products/' . $product->id]);
    }

    public function show(string $id): JsonResponse
    {
        return new JsonResponse(['data' => $this->catalog->get((int) $id)->toArray()]);
    }

    public function update(Request $request, string $id): JsonResponse
    {
        return new JsonResponse(['data' => $this->catalog->update((int) $id, $this->body($request))->toArray()]);
    }

    public function destroy(string $id): Response
    {
        $this->catalog->delete((int) $id);

        return new Response('', 204);
    }

    private function body(Request $request): array
    {
        $mediaType = strtolower(trim(explode(';', $request->headers->get('Content-Type', ''))[0]));
        if ($mediaType !== 'application/json') {
            throw new ApiException(415, 'unsupported_media_type', 'Use application/json.');
        }
        try {
            $decoded = json_decode($request->getContent(), false, 64, JSON_THROW_ON_ERROR);
        } catch (JsonException) {
            throw new ApiException(400, 'invalid_json', 'Supply a valid JSON object.');
        }
        if (!$decoded instanceof stdClass) {
            throw new ApiException(400, 'invalid_json', 'Supply a JSON object.');
        }

        return get_object_vars($decoded);
    }
}
