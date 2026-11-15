BEGIN;
INSERT INTO authors (id, display_name) VALUES
    (1, 'Maya Chen'), (2, 'Theo Okafor'), (3, 'Inez Park');
-- Stock is the current shelf count after earlier paid orders.
INSERT INTO books (isbn, title, price_cents, stock) VALUES
    ('9780000000101', 'Practical SQLite', 3200, 8),
    ('9780000000200', 'Accessible Interfaces', 2400, 5),
    ('9780000000309', 'Field Notes on Testing', 1800, 0);
INSERT INTO book_authors (isbn, author_id) VALUES
    ('9780000000101', 1), ('9780000000200', 1),
    ('9780000000200', 2), ('9780000000309', 3);
INSERT INTO customers (id, display_name, email) VALUES
    (1, 'Maya Chen', 'maya@example.invalid'),
    (2, 'Theo Okafor', 'theo@example.invalid');
INSERT INTO orders (id, customer_id, status, created_at) VALUES
    (201, 1, 'paid', '2026-11-01T11:00:00Z'),
    (202, 2, 'pending', '2026-11-01T12:00:00Z'),
    (203, 1, 'cancelled', '2026-11-01T12:30:00Z');
INSERT INTO order_items (order_id, isbn, quantity, unit_price_cents) VALUES
    (201, '9780000000101', 2, 3200),
    (201, '9780000000200', 1, 2400),
    (202, '9780000000200', 1, 2400),
    (203, '9780000000309', 1, 1800);
COMMIT;
