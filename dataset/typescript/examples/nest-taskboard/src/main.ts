import 'reflect-metadata';
import { NestFactory } from '@nestjs/core';
import type { NestExpressApplication } from '@nestjs/platform-express';
import { AppModule } from './app.module';
import { configureApplication } from './application';

async function main(): Promise<void> {
  const app = configureApplication(await NestFactory.create<NestExpressApplication>(AppModule, { bodyParser: false }));
  app.enableShutdownHooks();
  await app.listen(3000, '127.0.0.1');
}

void main().catch((error: unknown) => {
  console.error('The local taskboard could not start.', error);
  process.exitCode = 1;
});
