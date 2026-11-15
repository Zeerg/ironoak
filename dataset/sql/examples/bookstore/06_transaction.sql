-- Pay the seeded pending order and remove one copy from shelf stock.
BEGIN IMMEDIATE;
UPDATE books SET stock = stock - 1 WHERE isbn = '9780000000200';
UPDATE orders SET status = 'paid' WHERE id = 202;
INSERT INTO inventory_movements (id, isbn, delta, reason, occurred_at)
VALUES (1, '9780000000200', -1, 'Paid order 202', '2026-11-02T13:00:00Z');

-- A price preview must not alter the catalog or historical order prices.
SAVEPOINT price_preview;
UPDATE books SET price_cents = 3500 WHERE isbn = '9780000000101';
ROLLBACK TO price_preview;
RELEASE price_preview;
COMMIT;
