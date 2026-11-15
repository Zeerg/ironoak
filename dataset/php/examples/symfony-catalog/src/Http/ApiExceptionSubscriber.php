<?php

declare(strict_types=1);

namespace Golden\Catalog\Http;

use Symfony\Component\EventDispatcher\EventSubscriberInterface;
use Symfony\Component\HttpFoundation\JsonResponse;
use Symfony\Component\HttpFoundation\Response;
use Symfony\Component\HttpKernel\Event\ExceptionEvent;
use Symfony\Component\HttpKernel\Exception\HttpExceptionInterface;
use Symfony\Component\HttpKernel\KernelEvents;

final class ApiExceptionSubscriber implements EventSubscriberInterface
{
    public static function getSubscribedEvents(): array
    {
        return [KernelEvents::EXCEPTION => 'onException'];
    }

    public function onException(ExceptionEvent $event): void
    {
        $exception = $event->getThrowable();
        if ($exception instanceof ApiException) {
            $event->setResponse(new JsonResponse($exception->payload(), $exception->status));

            return;
        }
        if (!$exception instanceof HttpExceptionInterface) {
            return;
        }

        $status = $exception->getStatusCode();
        $code = match ($status) {
            404 => 'not_found',
            405 => 'method_not_allowed',
            default => 'http_error',
        };
        $event->setResponse(new JsonResponse([
            'error' => [
                'code' => $code,
                'message' => Response::$statusTexts[$status] ?? 'HTTP error',
            ],
        ], $status, $exception->getHeaders()));
    }
}
