import type { Hono } from 'hono';
import { bodyLimit } from 'hono/body-limit';

export function installMiddleware(app: Hono): void {
  app.use('*', async (context, next) => {
    await next();
    context.header('Cache-Control', 'no-store');
    context.header('X-Content-Type-Options', 'nosniff');
  });
  app.use('*', bodyLimit({
    maxSize: 16 * 1024,
    onError: (context) => context.json({
      error: { code: 'body_too_large', message: 'The request body is too large.' },
    }, 413),
  }));
}
