import type { ErrorHandler } from 'hono';

type ApiStatus = 400 | 404 | 409 | 415 | 500;

export class ApiError extends Error {
  constructor(readonly status: ApiStatus, readonly code: string, message: string) {
    super(message);
    this.name = 'ApiError';
  }
}

export const handleError: ErrorHandler = (error, context) => {
  if (error instanceof ApiError) {
    return context.json({ error: { code: error.code, message: error.message } }, error.status);
  }
  return context.json({
    error: { code: 'internal_error', message: 'An internal error occurred.' },
  }, 500);
};
