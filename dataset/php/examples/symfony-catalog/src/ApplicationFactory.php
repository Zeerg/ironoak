<?php

declare(strict_types=1);

namespace Golden\Catalog;

use Golden\Catalog\Domain\ProductRepository;
use Golden\Catalog\Http\ApiExceptionSubscriber;
use Golden\Catalog\Http\ProductController;
use Golden\Catalog\Service\CatalogService;
use Symfony\Component\EventDispatcher\EventDispatcher;
use Symfony\Component\HttpFoundation\RequestStack;
use Symfony\Component\HttpKernel\Controller\ArgumentResolver;
use Symfony\Component\HttpKernel\Controller\ControllerResolver;
use Symfony\Component\HttpKernel\EventListener\ResponseListener;
use Symfony\Component\HttpKernel\EventListener\RouterListener;
use Symfony\Component\HttpKernel\HttpKernel;
use Symfony\Component\Routing\Matcher\UrlMatcher;
use Symfony\Component\Routing\RequestContext;

final class ApplicationFactory
{
    public static function create(): HttpKernel
    {
        $repository = new ProductRepository();
        $controller = new ProductController(new CatalogService($repository));
        $registerRoutes = require dirname(__DIR__) . '/config/routes.php';
        $matcher = new UrlMatcher($registerRoutes($controller), new RequestContext());

        $requests = new RequestStack();
        $events = new EventDispatcher();
        $events->addSubscriber(new RouterListener($matcher, $requests));
        $events->addSubscriber(new ResponseListener('UTF-8'));
        $events->addSubscriber(new ApiExceptionSubscriber());

        return new HttpKernel($events, new ControllerResolver(), $requests, new ArgumentResolver());
    }
}
