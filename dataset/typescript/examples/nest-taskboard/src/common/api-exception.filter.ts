import { ArgumentsHost, Catch, HttpException, PayloadTooLargeException } from '@nestjs/common';
import type { ExceptionFilter } from '@nestjs/common';
import { HttpAdapterHost } from '@nestjs/core';

function normalizeParserError(exception: unknown): unknown {
  if (exception instanceof Error && 'type' in exception && exception.type === 'entity.too.large'
    && 'status' in exception && exception.status === 413) {
    return new PayloadTooLargeException('The request body is too large.');
  }
  return exception;
}

@Catch()
export class ApiExceptionFilter implements ExceptionFilter {
  constructor(private readonly adapterHost: HttpAdapterHost) {}

  catch(exception: unknown, host: ArgumentsHost): void {
    exception = normalizeParserError(exception);
    const { httpAdapter } = this.adapterHost;
    const context = host.switchToHttp();
    const status = exception instanceof HttpException ? exception.getStatus() : 500;
    let message = 'An internal error occurred.';

    if (exception instanceof HttpException && status < 500) {
      const response = exception.getResponse();
      message = typeof response === 'string' ? response : exception.message;
      if (typeof response === 'object' && 'message' in response) {
        const detail: unknown = response.message;
        if (typeof detail === 'string') message = detail;
        if (Array.isArray(detail) && detail.every((value) => typeof value === 'string')) {
          message = detail.join('; ');
        }
      }
    }

    httpAdapter.reply(context.getResponse(), {
      error: { status, message },
      path: httpAdapter.getRequestUrl(context.getRequest()),
    }, status);
  }
}
