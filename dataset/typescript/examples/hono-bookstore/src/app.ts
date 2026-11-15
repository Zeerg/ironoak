import { Hono } from 'hono';
import { BookRepository } from './books/repository.js';
import { bookRoutes } from './books/routes.js';
import { BookService } from './books/service.js';
import { handleError } from './http/errors.js';
import { installMiddleware } from './http/middleware.js';

export function createApp(): Hono {
  const app = new Hono();
  const service = new BookService(new BookRepository());
  installMiddleware(app);
  app.onError(handleError);
  app.notFound((context) => context.json({
    error: { code: 'not_found', message: 'The route was not found.' },
  }, 404));
  app.route('/books', bookRoutes(service));
  return app;
}
