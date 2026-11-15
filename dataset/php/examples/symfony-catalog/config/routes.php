<?php

declare(strict_types=1);

use Golden\Catalog\Http\ProductController;
use Symfony\Component\Routing\Route;
use Symfony\Component\Routing\RouteCollection;

return static function (ProductController $controller): RouteCollection {
    $routes = new RouteCollection();
    $routes->add('products_index', new Route('/products', [
        '_controller' => [$controller, 'index'],
    ], methods: ['GET']));
    $routes->add('products_create', new Route('/products', [
        '_controller' => [$controller, 'store'],
    ], methods: ['POST']));

    foreach (['GET' => 'show', 'PATCH' => 'update', 'DELETE' => 'destroy'] as $method => $action) {
        $routes->add('products_' . $action, new Route('/products/{id}', [
            '_controller' => [$controller, $action],
        ], ['id' => '[1-9][0-9]{0,8}'], methods: [$method]));
    }

    return $routes;
};
