CREATE TABLE IF NOT EXISTS users (
    id INTEGER PRIMARY KEY,
    email VARCHAR(255) NOT NULL UNIQUE,
    active BOOLEAN DEFAULT TRUE
);

INSERT INTO users (id, email, active)
VALUES (1, 'ada@example.com', TRUE), (2, 'alan@example.com', FALSE);

WITH active_users AS (
    SELECT u.id, u.email
    FROM users AS u
    WHERE u.active = TRUE AND u.email IS NOT NULL
)
SELECT
    a.id,
    a.email,
    COUNT(*) AS total_orders,
    CASE WHEN COUNT(*) > 5 THEN 'vip' ELSE 'standard' END AS tier,
    CAST(COUNT(*) AS INTEGER) AS order_count
FROM active_users a
LEFT JOIN orders o ON o.user_id = a.id
WHERE o.status IN ('paid', 'shipped')
GROUP BY a.id, a.email
HAVING COUNT(*) >= 1
ORDER BY total_orders DESC, a.id ASC
LIMIT 25 OFFSET 0;

UPDATE users SET active = FALSE WHERE id = 2;
DELETE FROM users WHERE active = FALSE;
