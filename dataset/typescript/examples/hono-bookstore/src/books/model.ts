export interface Book {
  readonly id: number;
  title: string;
  author: string;
  isbn: string;
  priceCents: number;
  stock: number;
}

export type NewBook = Omit<Book, 'id'>;
export type BookPatch = Partial<NewBook>;

export interface BookFilter {
  q: string;
  inStock?: boolean;
  maxPriceCents?: number;
}
