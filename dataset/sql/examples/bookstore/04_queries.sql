-- A book can have more than one author.
SELECT b.title, a.display_name
FROM books AS b
JOIN book_authors AS ba ON ba.isbn = b.isbn
JOIN authors AS a ON a.id = ba.author_id
ORDER BY b.isbn, a.id;

-- Keep customers with no paid orders. Exclude pending and cancelled orders.
SELECT c.id, c.display_name, COUNT(DISTINCT o.id) AS paid_orders,
       COALESCE(SUM(oi.quantity * oi.unit_price_cents), 0) AS paid_cents
FROM customers AS c
LEFT JOIN orders AS o ON o.customer_id = c.id AND o.status = 'paid'
LEFT JOIN order_items AS oi ON oi.order_id = o.id
GROUP BY c.id, c.display_name
ORDER BY c.id;

SELECT isbn, title, stock
FROM books
WHERE stock < 3
ORDER BY stock, isbn;
