<?php

declare(strict_types=1);

use Golden\Taskboard\Http\TaskController;
use Illuminate\Routing\Router;

return static function (Router $router): void {
    $router->get('/tasks', [TaskController::class, 'index']);
    $router->post('/tasks', [TaskController::class, 'store']);
    $router->get('/tasks/{id}', [TaskController::class, 'show'])->where('id', '[1-9][0-9]{0,8}');
    $router->patch('/tasks/{id}', [TaskController::class, 'update'])->where('id', '[1-9][0-9]{0,8}');
    $router->delete('/tasks/{id}', [TaskController::class, 'destroy'])->where('id', '[1-9][0-9]{0,8}');
};
