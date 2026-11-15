BEGIN;
ALTER TABLE orders ADD COLUMN shipped_at TEXT;
CREATE TABLE inventory_movements (
    id INTEGER PRIMARY KEY,
    isbn TEXT NOT NULL REFERENCES books(isbn) ON DELETE RESTRICT,
    delta INTEGER NOT NULL CHECK (delta <> 0),
    reason TEXT NOT NULL,
    occurred_at TEXT NOT NULL
);
CREATE INDEX idx_orders_customer_status ON orders(customer_id, status);
CREATE INDEX idx_order_items_isbn ON order_items(isbn);
CREATE INDEX idx_inventory_isbn_time ON inventory_movements(isbn, occurred_at);
PRAGMA user_version = 2;
COMMIT;
