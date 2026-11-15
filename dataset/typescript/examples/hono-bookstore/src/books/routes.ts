import { Hono } from 'hono';
import type { Context } from 'hono';
import { ApiError } from '../http/errors.js';
import { BookService } from './service.js';
import { parseBookFilter, parseBookId, parseBookInput } from './validation.js';

async function jsonBody(context: Context): Promise<unknown> {
  const contentType = context.req.header('content-type')?.split(';')[0].trim().toLowerCase();
  if (contentType !== 'application/json') {
    throw new ApiError(415, 'unsupported_media_type', 'Use Content-Type: application/json.');
  }
  try {
    return await context.req.json<unknown>();
  } catch (error: unknown) {
    if (error instanceof SyntaxError) {
      throw new ApiError(400, 'invalid_json', 'The request body must contain valid JSON.');
    }
    throw error;
  }
}

export function bookRoutes(service: BookService): Hono {
  const routes = new Hono();

  routes.get('/', (context) => {
    const filter = parseBookFilter(new URL(context.req.url).searchParams);
    const items = service.list(filter);
    return context.json({ items, total: items.length });
  });

  routes.post('/', async (context) => {
    const book = service.create(parseBookInput(await jsonBody(context)));
    context.header('Location', `/books/${book.id}`);
    return context.json(book, 201);
  });

  routes.get('/:id', (context) => context.json(service.get(parseBookId(context.req.param('id')))));

  routes.patch('/:id', async (context) => {
    const id = parseBookId(context.req.param('id'));
    const patch = parseBookInput(await jsonBody(context), true);
    return context.json(service.update(id, patch));
  });

  routes.delete('/:id', (context) => {
    service.delete(parseBookId(context.req.param('id')));
    return context.body(null, 204);
  });

  return routes;
}
