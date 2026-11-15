import type { Book, NewBook } from './model.js';

export class BookRepository {
  private readonly books = new Map<number, Book>();
  private nextId = 1;

  all(): Book[] {
    return [...this.books.values()].map((book) => ({ ...book }));
  }

  find(id: number): Book | undefined {
    const book = this.books.get(id);
    return book === undefined ? undefined : { ...book };
  }

  findByIsbn(isbn: string): Book | undefined {
    for (const book of this.books.values()) {
      if (book.isbn === isbn) return { ...book };
    }
    return undefined;
  }

  create(input: NewBook): Book {
    return this.save({ id: this.nextId++, ...input });
  }

  save(book: Book): Book {
    this.books.set(book.id, { ...book });
    return { ...book };
  }

  delete(id: number): void {
    this.books.delete(id);
  }
}
