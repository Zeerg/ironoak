import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createApp } from '../src/app.js';
import type { Book } from '../src/books/model.js';
import { BookRepository } from '../src/books/repository.js';

const sample = {
  title: 'The Local Library', author: 'Alex Example', isbn: '9780306406157', priceCents: 1800, stock: 4,
};

function send(app: ReturnType<typeof createApp>, method: string, path: string, value: unknown) {
  return app.request(`http://localhost${path}`, {
    method, headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(value),
  });
}

test('create, read, update, and delete a book through Hono', async () => {
  const app = createApp();
  const created = await send(app, 'POST', '/books', { ...sample, title: '  The Local Library  ' });
  assert.equal(created.status, 201);
  assert.equal(created.headers.get('Location'), '/books/1');
  assert.deepEqual(await created.json(), { id: 1, ...sample });
  const found = await app.request('/books/1');
  assert.equal(found.status, 200);
  assert.deepEqual(await found.json(), { id: 1, ...sample });
  const updated = await send(app, 'PATCH', '/books/1', { priceCents: 1600, stock: 0 });
  assert.equal(updated.status, 200);
  assert.deepEqual(await updated.json(), { id: 1, ...sample, priceCents: 1600, stock: 0 });
  const deleted = await app.request('/books/1', { method: 'DELETE' });
  assert.equal(deleted.status, 204);
  assert.equal(await deleted.text(), '');
  assert.equal((await app.request('/books/1')).status, 404);
  assert.equal((await app.request('/books/1', { method: 'DELETE' })).status, 404);
  assert.deepEqual(await (await app.request('/books')).json(), { items: [], total: 0 });
});

test('default missing stock to zero and accept zero price', async () => {
  const app = createApp();
  const { stock: _stock, ...input } = sample;
  const response = await send(app, 'POST', '/books', { ...input, priceCents: 0 });
  assert.equal(response.status, 201);
  const book = await response.json() as Book;
  assert.equal(book.stock, 0);
  assert.equal(book.priceCents, 0);
});

test('combine title or author search, stock, and price filters', async () => {
  const app = createApp();
  assert.equal((await send(app, 'POST', '/books', sample)).status, 201);
  assert.equal((await send(app, 'POST', '/books', {
    ...sample, title: 'Different title', isbn: '9780140328721', priceCents: 900, stock: 0,
  })).status, 201);
  assert.equal((await send(app, 'POST', '/books', {
    ...sample, title: 'Library handbook', author: 'Other Writer', isbn: '9780261103573', priceCents: 2500,
  })).status, 201);
  const combined = await app.request('/books?q=LIBRARY&inStock=true&maxPriceCents=2000');
  assert.equal(combined.status, 200);
  const result = await combined.json() as { items: Book[]; total: number };
  assert.equal(result.total, 1);
  assert.deepEqual(result.items.map((book) => book.id), [1]);
  const byAuthor = await (await app.request('/books?q=alex&inStock=false')).json() as { items: Book[] };
  assert.deepEqual(byAuthor.items.map((book) => book.id), [2]);
  const all = await (await app.request('/books')).json() as { items: Book[] };
  assert.deepEqual(all.items.map((book) => book.id), [1, 2, 3]);
});

test('reject invalid create bodies without storing books or consuming IDs', async () => {
  const app = createApp();
  const bodies = [
    null, [], {}, { ...sample, title: ' ' }, { ...sample, author: 7 },
    { ...sample, isbn: 'not-an-isbn' }, { ...sample, priceCents: 1.5 },
    { ...sample, priceCents: -1 }, { ...sample, stock: 1_000_001 },
    { ...sample, stock: null }, { ...sample, priceCents: '1800' },
    { ...sample, title: 'x'.repeat(121) }, { ...sample, id: 42 },
  ];
  for (const body of bodies) {
    const response = await send(app, 'POST', '/books', body);
    assert.equal(response.status, 400);
    assert.equal((await response.json() as { error: { code: string } }).error.code, 'validation_error');
  }
  assert.deepEqual(await (await app.request('/books')).json(), { items: [], total: 0 });
  const valid = await send(app, 'POST', '/books', sample);
  assert.equal((await valid.json() as Book).id, 1);
});

test('reject empty or invalid updates and preserve the book', async () => {
  const app = createApp();
  await send(app, 'POST', '/books', sample);
  for (const body of [{}, null, { title: '' }, { stock: -1 }, { priceCents: null }, { unknown: true }]) {
    assert.equal((await send(app, 'PATCH', '/books/1', body)).status, 400);
    assert.deepEqual(await (await app.request('/books/1')).json(), { id: 1, ...sample });
  }
});

test('reject duplicate ISBNs on creation and update without partial writes', async () => {
  const app = createApp();
  await send(app, 'POST', '/books', sample);
  const duplicate = await send(app, 'POST', '/books', { ...sample, title: 'Duplicate' });
  assert.equal(duplicate.status, 409);
  assert.equal((await duplicate.json() as { error: { code: string } }).error.code, 'duplicate_isbn');
  const second = { ...sample, title: 'Second book', isbn: '9780140328721' };
  const created = await send(app, 'POST', '/books', second);
  assert.equal((await created.json() as Book).id, 2);
  const conflict = await send(app, 'PATCH', '/books/2', { isbn: sample.isbn, title: 'Changed' });
  assert.equal(conflict.status, 409);
  assert.deepEqual(await (await app.request('/books/2')).json(), { id: 2, ...second });
  assert.equal((await send(app, 'PATCH', '/books/1', { isbn: sample.isbn })).status, 200);
  assert.equal((await app.request('/books/1', { method: 'DELETE' })).status, 204);
  assert.equal((await send(app, 'POST', '/books', sample)).status, 201);
});

test('return errors for invalid queries and IDs', async () => {
  const app = createApp();
  for (const path of [
    '/books?inStock=yes', '/books?maxPriceCents=-1', '/books?maxPriceCents=1.5',
    '/books?maxPriceCents=1000001', '/books?extra=true', '/books?q=one&q=two',
    '/books?inStock=true&inStock=false', '/books/0', '/books/-1', '/books/1.5',
    '/books/nope', '/books/9007199254740992',
  ]) {
    assert.equal((await app.request(path)).status, 400, path);
  }
});

test('return structured missing-book and missing-route errors', async () => {
  const app = createApp();
  const missing = await app.request('/books/9');
  assert.equal(missing.status, 404);
  assert.deepEqual(await missing.json(), { error: { code: 'book_not_found', message: 'Book 9 was not found.' } });
  assert.equal((await send(app, 'PATCH', '/books/9', { title: 'Missing' })).status, 404);
  assert.equal((await app.request('/books/9', { method: 'DELETE' })).status, 404);
  assert.equal((await app.request('/unknown')).status, 404);
});

test('enforce JSON parsing, body limits, and response headers', async () => {
  const app = createApp();
  const malformed = await app.request('/books', {
    method: 'POST', headers: { 'Content-Type': 'application/json' }, body: '{',
  });
  assert.equal(malformed.status, 400);
  assert.deepEqual(await malformed.json(), { error: { code: 'invalid_json', message: 'The request body must contain valid JSON.' } });
  const wrongType = await app.request('/books', { method: 'POST', body: JSON.stringify(sample) });
  assert.equal(wrongType.status, 415);
  const oversized = await send(app, 'POST', '/books', { ...sample, title: 'x'.repeat(17000) });
  assert.equal(oversized.status, 413);
  assert.deepEqual(await oversized.json(), {
    error: { code: 'body_too_large', message: 'The request body is too large.' },
  });
  assert.equal(oversized.headers.get('Cache-Control'), 'no-store');
  assert.equal(oversized.headers.get('X-Content-Type-Options'), 'nosniff');
  const largeBody = JSON.stringify({ ...sample, title: 'x'.repeat(17000) });
  const knownLength = await app.request('/books', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json', 'Content-Length': String(Buffer.byteLength(largeBody)) },
    body: largeBody,
  });
  assert.equal(knownLength.status, 413);
  assert.deepEqual(await (await app.request('/books')).json(), { items: [], total: 0 });
});

test('keep repositories and ID sequences isolated between app factories', async () => {
  const first = createApp();
  const second = createApp();
  await send(first, 'POST', '/books', sample);
  assert.deepEqual(await (await second.request('/books')).json(), { items: [], total: 0 });
  const created = await send(second, 'POST', '/books', { ...sample, title: 'Second app' });
  assert.equal(created.status, 201);
  assert.equal((await created.json() as Book).id, 1);
  await second.request('/books/1', { method: 'DELETE' });
  assert.deepEqual(await (await first.request('/books/1')).json(), { id: 1, ...sample });
});

test('hide unexpected internal errors from responses', async () => {
  const app = createApp();
  app.get('/fault', () => { throw new Error('Internal implementation detail'); });
  const response = await app.request('/fault');
  assert.equal(response.status, 500);
  assert.deepEqual(await response.json(), {
    error: { code: 'internal_error', message: 'An internal error occurred.' },
  });
});

test('repository reads and writes do not expose mutable stored objects', () => {
  const repository = new BookRepository();
  const input = { ...sample };
  const created = repository.create(input);
  input.title = 'Changed input';
  created.title = 'Changed result';
  const found = repository.find(1);
  assert.ok(found);
  found.title = 'Changed read';
  const listed = repository.all();
  listed[0].stock = 0;
  assert.deepEqual(repository.find(1), { id: 1, ...sample });
});
