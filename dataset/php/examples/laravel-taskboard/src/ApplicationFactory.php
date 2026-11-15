<?php

declare(strict_types=1);

namespace Golden\Taskboard;

use Golden\Taskboard\Domain\TaskRepository;
use Golden\Taskboard\Service\TaskService;
use Illuminate\Container\Container;
use Illuminate\Events\Dispatcher;
use Illuminate\Http\Request;
use Illuminate\Routing\Router;

final class ApplicationFactory
{
    public static function create(): Application
    {
        $container = new Container();
        $container->instance(Container::class, $container);
        $container->instance(\Illuminate\Contracts\Container\Container::class, $container);
        $container->alias(Request::class, 'request');
        $container->singleton(TaskRepository::class);
        $container->singleton(TaskService::class);

        $events = new Dispatcher($container);
        $router = new Router($events, $container);
        $container->instance(Dispatcher::class, $events);
        $container->instance(Router::class, $router);

        $registerRoutes = require dirname(__DIR__) . '/routes/api.php';
        $registerRoutes($router);

        return new Application($container, $router);
    }
}
