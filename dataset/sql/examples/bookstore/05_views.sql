CREATE VIEW order_totals AS
SELECT o.id AS order_id, o.customer_id, o.status,
       COALESCE(SUM(oi.quantity), 0) AS units,
       COALESCE(SUM(oi.quantity * oi.unit_price_cents), 0) AS total_cents
FROM orders AS o
LEFT JOIN order_items AS oi ON oi.order_id = o.id
GROUP BY o.id, o.customer_id, o.status;

CREATE VIEW sales_by_book AS
SELECT b.isbn, b.title,
       COALESCE(SUM(CASE WHEN o.status = 'paid' THEN oi.quantity ELSE 0 END), 0) AS units,
       COALESCE(SUM(CASE WHEN o.status = 'paid' THEN oi.quantity * oi.unit_price_cents ELSE 0 END), 0) AS revenue_cents
FROM books AS b
LEFT JOIN order_items AS oi ON oi.isbn = b.isbn
LEFT JOIN orders AS o ON o.id = oi.order_id
GROUP BY b.isbn, b.title;
