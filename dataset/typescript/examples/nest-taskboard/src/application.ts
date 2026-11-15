import { HttpAdapterHost } from '@nestjs/core';
import type { NestExpressApplication } from '@nestjs/platform-express';
import { ApiExceptionFilter } from './common/api-exception.filter';

export function configureApplication(app: NestExpressApplication): NestExpressApplication {
  app.useBodyParser('json', { limit: '16kb' });
  app.useGlobalFilters(new ApiExceptionFilter(app.get(HttpAdapterHost)));
  return app;
}
