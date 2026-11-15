import { ApiError } from '../http/errors.js';
import type { BookFilter, BookPatch, NewBook } from './model.js';

const bookFields = ['title', 'author', 'isbn', 'priceCents', 'stock'];

function invalid(message: string): never {
  throw new ApiError(400, 'validation_error', message);
}

function text(value: unknown, field: string, maximum: number, allowEmpty = false): string {
  if (typeof value !== 'string') invalid(`${field} must be a string.`);
  const result = value.trim();
  if ((!allowEmpty && result.length === 0) || result.length > maximum) {
    invalid(`${field} must contain ${allowEmpty ? 0 : 1}–${maximum} characters.`);
  }
  return result;
}

function integer(value: unknown, field: string): number {
  if (typeof value !== 'number' || !Number.isInteger(value) || value < 0 || value > 1_000_000) {
    invalid(`${field} must be an integer from 0 to 1000000.`);
  }
  return value;
}

function bookBody(value: unknown, partial: boolean): Record<string, unknown> {
  if (value === null || typeof value !== 'object' || Array.isArray(value)) {
    invalid('The request must be an object.');
  }
  const body = value as Record<string, unknown>;
  const keys = Object.keys(body);
  if (keys.some((key) => !bookFields.includes(key))) invalid('The request contains unknown fields.');
  if (partial && keys.length === 0) invalid('An update must contain at least one field.');
  return body;
}

function isbn(value: unknown): string {
  const result = text(value, 'isbn', 13);
  if (!/^\d{13}$/.test(result)) invalid('isbn must contain exactly 13 digits.');
  return result;
}

export function parseBookInput(value: unknown, partial?: false): NewBook;
export function parseBookInput(value: unknown, partial: true): BookPatch;
export function parseBookInput(value: unknown, partial = false): BookPatch {
  const body = bookBody(value, partial);
  const result: BookPatch = {};
  if (!partial || body.title !== undefined) result.title = text(body.title, 'title', 120);
  if (!partial || body.author !== undefined) result.author = text(body.author, 'author', 120);
  if (!partial || body.isbn !== undefined) result.isbn = isbn(body.isbn);
  if (!partial || body.priceCents !== undefined) result.priceCents = integer(body.priceCents, 'priceCents');
  if (!partial || body.stock !== undefined) {
    result.stock = body.stock === undefined ? 0 : integer(body.stock, 'stock');
  }
  return result;
}

export function parseBookFilter(query: URLSearchParams): BookFilter {
  for (const key of query.keys()) {
    if (!['q', 'inStock', 'maxPriceCents'].includes(key)) invalid(`Unknown query field: ${key}.`);
    if (query.getAll(key).length !== 1) invalid(`Query field ${key} must occur once.`);
  }
  const filter: BookFilter = { q: text(query.get('q') ?? '', 'q', 120, true).toLowerCase() };
  const inStock = query.get('inStock');
  if (inStock !== null) {
    if (inStock !== 'true' && inStock !== 'false') invalid('inStock must be true or false.');
    filter.inStock = inStock === 'true';
  }
  const price = query.get('maxPriceCents');
  if (price !== null) {
    if (!/^(0|[1-9]\d*)$/.test(price)) invalid('maxPriceCents must be a nonnegative integer.');
    filter.maxPriceCents = integer(Number(price), 'maxPriceCents');
  }
  return filter;
}

export function parseBookId(value: string): number {
  const id = Number(value);
  if (!/^[1-9]\d*$/.test(value) || !Number.isSafeInteger(id)) {
    invalid('Book IDs must be positive safe integers.');
  }
  return id;
}
