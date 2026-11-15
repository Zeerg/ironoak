import { ApiError } from '../http/errors.js';
import type { Book, BookFilter, BookPatch, NewBook } from './model.js';
import { BookRepository } from './repository.js';

export class BookService {
  constructor(private readonly repository: BookRepository) {}

  list(filter: BookFilter): Book[] {
    return this.repository.all()
      .filter((book) => `${book.title}\n${book.author}`.toLowerCase().includes(filter.q))
      .filter((book) => filter.inStock === undefined || (book.stock > 0) === filter.inStock)
      .filter((book) => filter.maxPriceCents === undefined || book.priceCents <= filter.maxPriceCents)
      .sort((left, right) => left.id - right.id);
  }

  get(id: number): Book {
    const book = this.repository.find(id);
    if (book === undefined) throw new ApiError(404, 'book_not_found', `Book ${id} was not found.`);
    return book;
  }

  create(input: NewBook): Book {
    this.checkIsbn(input.isbn);
    return this.repository.create(input);
  }

  update(id: number, patch: BookPatch): Book {
    const book = { ...this.get(id), ...patch };
    this.checkIsbn(book.isbn, id);
    return this.repository.save(book);
  }

  delete(id: number): void {
    this.get(id);
    this.repository.delete(id);
  }

  private checkIsbn(isbn: string, currentId?: number): void {
    const existing = this.repository.findByIsbn(isbn);
    if (existing !== undefined && existing.id !== currentId) {
      throw new ApiError(409, 'duplicate_isbn', 'A book with this ISBN already exists.');
    }
  }
}
