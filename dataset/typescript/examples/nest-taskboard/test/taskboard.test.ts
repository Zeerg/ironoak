import 'reflect-metadata';
import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { TestContext } from 'node:test';
import { Test } from '@nestjs/testing';
import type { NestExpressApplication } from '@nestjs/platform-express';
import request from 'supertest';
import { AppModule } from '../src/app.module';
import { configureApplication } from '../src/application';
import { TasksService } from '../src/tasks/tasks.service';

async function startApplication(t: TestContext): Promise<NestExpressApplication> {
  const moduleRef = await Test.createTestingModule({ imports: [AppModule] }).compile();
  const app = configureApplication(moduleRef.createNestApplication<NestExpressApplication>({ logger: false, bodyParser: false }));
  t.after(async () => { await app.close(); });
  await app.listen(0, '127.0.0.1');
  return app;
}

async function startClient(t: TestContext): Promise<ReturnType<typeof request>> {
  return request((await startApplication(t)).getHttpServer());
}

test('create, read, update, and delete a task through Nest HTTP', async (t) => {
  const client = await startClient(t);
  const created = await client.post('/tasks').send({ title: '  Prepare release  ' }).expect(201);
  assert.deepEqual(created.body, {
    id: 1, title: 'Prepare release', description: '', priority: 'normal', status: 'todo',
  });
  await client.get('/tasks/1').expect(200).expect(created.body);
  const updated = await client.patch('/tasks/1').send({ status: 'done', description: 'Reviewed' }).expect(200);
  assert.equal(updated.body.title, 'Prepare release');
  assert.equal(updated.body.status, 'done');
  assert.equal(updated.body.description, 'Reviewed');
  const deleted = await client.delete('/tasks/1').expect(204);
  assert.equal(deleted.text, '');
  await client.get('/tasks/1').expect(404);
  await client.get('/tasks').expect(200).expect({ items: [], total: 0 });
});

test('combine search, status, and priority filters in stable ID order', async (t) => {
  const client = await startClient(t);
  await client.post('/tasks').send({ title: 'Release notes', priority: 'high' }).expect(201);
  await client.post('/tasks').send({ title: 'Other work', description: 'Release checks', priority: 'high' }).expect(201);
  await client.post('/tasks').send({ title: 'Release draft', priority: 'low' }).expect(201);
  await client.patch('/tasks/2').send({ status: 'doing' }).expect(200);
  const found = await client.get('/tasks').query({ q: 'RELEASE', priority: 'high' }).expect(200);
  assert.equal(found.body.total, 2);
  assert.deepEqual(found.body.items.map((task: { id: number }) => task.id), [1, 2]);
  const filtered = await client.get('/tasks').query({ q: 'release', status: 'doing', priority: 'high' }).expect(200);
  assert.deepEqual(filtered.body.items.map((task: { id: number }) => task.id), [2]);
});

test('reject invalid create bodies without changing state', async (t) => {
  const client = await startClient(t);
  const bodies = [
    {}, [], { title: '   ' }, { title: 7 }, { title: 'x'.repeat(121) },
    { title: 'Task', description: 'x'.repeat(1001) }, { title: 'Task', priority: 'urgent' },
    { title: 'Task', status: 'done' }, { title: 'Task', extra: true }, { title: 'Task', priority: null },
  ];
  for (const body of bodies) {
    const response = await client.post('/tasks').send(body).expect(400);
    assert.equal(response.body.error.status, 400);
    assert.equal(typeof response.body.error.message, 'string');
    assert.equal(response.body.path, '/tasks');
  }
  await client.get('/tasks').expect(200).expect({ items: [], total: 0 });
  const created = await client.post('/tasks').send({ title: 'First valid task' }).expect(201);
  assert.equal(created.body.id, 1);
});

test('reject invalid updates and preserve the existing task', async (t) => {
  const client = await startClient(t);
  const created = await client.post('/tasks').send({ title: 'Keep this title' }).expect(201);
  for (const body of [{}, { title: '' }, { status: 'closed' }, { description: null }, { id: 9 }]) {
    await client.patch('/tasks/1').send(body).expect(400);
    await client.get('/tasks/1').expect(200).expect(created.body);
  }
  await client.patch('/tasks/1').send({ description: '' }).expect(200);
});

test('reject invalid query values and task IDs', async (t) => {
  const client = await startClient(t);
  for (const path of [
    '/tasks?status=closed', '/tasks?priority=urgent', '/tasks?unknown=true',
    '/tasks?status=todo&status=done', '/tasks?q=one&q=two',
    '/tasks/0', '/tasks/-1', '/tasks/1.5', '/tasks/nope', '/tasks/9007199254740992',
  ]) {
    await client.get(path).expect(400);
  }
});

test('return structured errors for missing tasks and repeated deletion', async (t) => {
  const client = await startClient(t);
  const missing = await client.get('/tasks/9').expect(404);
  assert.deepEqual(missing.body, {
    error: { status: 404, message: 'Task 9 was not found.' }, path: '/tasks/9',
  });
  await client.patch('/tasks/9').send({ title: 'Missing' }).expect(404);
  await client.delete('/tasks/9').expect(404);
  await client.post('/tasks').send({ title: 'Temporary' }).expect(201);
  await client.delete('/tasks/1').expect(204);
  await client.delete('/tasks/1').expect(404);
});

test('handle malformed and oversized JSON with the application exception filter', async (t) => {
  const client = await startClient(t);
  const malformed = await client.post('/tasks').set('Content-Type', 'application/json').send('{').expect(400);
  assert.equal(malformed.body.error.status, 400);
  await client.post('/tasks').set('Content-Type', 'application/json').send('null').expect(400);
  const oversized = await client.post('/tasks').send({ title: 'x'.repeat(17000) }).expect(413);
  assert.equal(oversized.body.error.status, 413);
});

test('hide unexpected internal errors from HTTP responses', async (t) => {
  const app = await startApplication(t);
  app.get(TasksService).create = () => { throw new Error('Internal implementation detail'); };
  const response = await request(app.getHttpServer()).post('/tasks').send({ title: 'Task' }).expect(500);
  assert.deepEqual(response.body, {
    error: { status: 500, message: 'An internal error occurred.' }, path: '/tasks',
  });
});

test('keep tasks and ID sequences isolated between application instances', async (t) => {
  const first = await startApplication(t);
  const second = await startApplication(t);
  await request(first.getHttpServer()).post('/tasks').send({ title: 'First app' }).expect(201);
  await request(second.getHttpServer()).get('/tasks').expect(200).expect({ items: [], total: 0 });
  const created = await request(second.getHttpServer()).post('/tasks').send({ title: 'Second app' }).expect(201);
  assert.equal(created.body.id, 1);
  await request(second.getHttpServer()).delete('/tasks/1').expect(204);
  const unchanged = await request(first.getHttpServer()).get('/tasks/1').expect(200);
  assert.equal(unchanged.body.title, 'First app');
});
