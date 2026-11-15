<?php

declare(strict_types=1);

namespace Golden\Taskboard;

use Golden\Taskboard\Http\ApiException;
use Illuminate\Container\Container;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;
use Illuminate\Routing\Router;
use Symfony\Component\HttpFoundation\Response;
use Symfony\Component\HttpKernel\Exception\HttpExceptionInterface;

final class Application
{
    public function __construct(
        private readonly Container $container,
        private readonly Router $router,
    ) {
    }

    public function handle(Request $request): Response
    {
        $this->container->instance(Request::class, $request);

        try {
            $response = $this->router->dispatch($request);
        } catch (ApiException $exception) {
            $response = new JsonResponse($exception->payload(), $exception->status);
        } catch (HttpExceptionInterface $exception) {
            $status = $exception->getStatusCode();
            $code = match ($status) {
                404 => 'not_found',
                405 => 'method_not_allowed',
                default => 'http_error',
            };
            $message = Response::$statusTexts[$status] ?? 'HTTP error';
            $response = new JsonResponse(
                ['error' => ['code' => $code, 'message' => $message]],
                $status,
                $exception->getHeaders(),
            );
        }

        return $response->prepare($request);
    }
}
