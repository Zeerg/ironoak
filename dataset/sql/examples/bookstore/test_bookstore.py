"""Execute the bookstore SQL files only in memory."""

from pathlib import Path
import sqlite3
import unittest


ROOT = Path(__file__).resolve().parent


def statements(filename):
    pending = ""
    for line in (ROOT / filename).read_text(encoding="utf-8").splitlines(keepends=True):
        pending += line
        if sqlite3.complete_statement(pending):
            yield pending
            pending = ""
    if pending.strip():
        raise ValueError(f"Incomplete SQL in {filename}")


class BookstoreTests(unittest.TestCase):
    def setUp(self):
        self.db = sqlite3.connect(":memory:", isolation_level=None)
        self.addCleanup(self.db.close)
        for filename in ("01_schema.sql", "02_migration.sql", "03_seed.sql", "05_views.sql"):
            self.run_script(filename)

    def run_script(self, filename):
        self.db.executescript((ROOT / filename).read_text(encoding="utf-8"))

    def test_migration_indices_and_database_checks(self):
        self.assertEqual(self.db.execute("PRAGMA foreign_keys").fetchone(), (1,))
        self.assertEqual(self.db.execute("PRAGMA user_version").fetchone(), (2,))
        self.assertIn("shipped_at", [row[1] for row in self.db.execute("PRAGMA table_info(orders)")])
        for index, expected in (
            ("idx_orders_customer_status", ["customer_id", "status"]),
            ("idx_order_items_isbn", ["isbn"]),
            ("idx_inventory_isbn_time", ["isbn", "occurred_at"]),
        ):
            self.assertEqual([row[2] for row in self.db.execute(f"PRAGMA index_info({index})")], expected)
        self.assertEqual(self.db.execute("PRAGMA foreign_key_check").fetchall(), [])
        self.assertEqual(self.db.execute("PRAGMA integrity_check").fetchone(), ("ok",))

    def test_query_results(self):
        results = [self.db.execute(sql).fetchall() for sql in statements("04_queries.sql")]
        self.assertEqual(results, [
            [("Practical SQLite", "Maya Chen"), ("Accessible Interfaces", "Maya Chen"),
             ("Accessible Interfaces", "Theo Okafor"), ("Field Notes on Testing", "Inez Park")],
            [(1, "Maya Chen", 1, 8800), (2, "Theo Okafor", 0, 0)],
            [("9780000000309", "Field Notes on Testing", 0)],
        ])

    def test_foreign_keys_and_checks(self):
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("INSERT INTO order_items VALUES (999, '9780000000101', 1, 3200)")
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("INSERT INTO book_authors VALUES ('9780000000101', 999)")
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("DELETE FROM books WHERE isbn = '9780000000101'")
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("UPDATE books SET stock = -1 WHERE isbn = '9780000000101'")
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("UPDATE order_items SET quantity = 0 WHERE order_id = 201")
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("UPDATE books SET price_cents = -1 WHERE isbn = '9780000000101'")

    def test_views_and_historical_prices(self):
        self.assertEqual(self.db.execute("SELECT order_id, units, total_cents FROM order_totals ORDER BY order_id").fetchall(),
                         [(201, 3, 8800), (202, 1, 2400), (203, 1, 1800)])
        self.assertEqual(self.db.execute("SELECT units, revenue_cents FROM sales_by_book ORDER BY isbn").fetchall(),
                         [(2, 6400), (1, 2400), (0, 0)])
        self.db.execute("UPDATE books SET price_cents = 9900 WHERE isbn = '9780000000101'")
        self.assertEqual(self.db.execute("SELECT total_cents FROM order_totals WHERE order_id = 201").fetchone(), (8800,))

    def test_payment_transaction(self):
        self.run_script("06_transaction.sql")
        self.assertFalse(self.db.in_transaction)
        self.assertEqual(self.db.execute("SELECT stock FROM books WHERE isbn = '9780000000200'").fetchone(), (4,))
        self.assertEqual(self.db.execute("SELECT status, total_cents FROM order_totals WHERE order_id = 202").fetchone(), ("paid", 2400))
        self.assertEqual(self.db.execute("SELECT SUM(revenue_cents) FROM sales_by_book").fetchone(), (11200,))
        self.assertEqual(self.db.execute("SELECT price_cents FROM books WHERE isbn = '9780000000101'").fetchone(), (3200,))
        self.assertEqual(self.db.execute("SELECT delta, reason FROM inventory_movements").fetchone(), (-1, "Paid order 202"))
        self.assertEqual(self.db.execute("PRAGMA foreign_key_check").fetchall(), [])

    def test_failed_sale_can_roll_back(self):
        self.db.execute("BEGIN IMMEDIATE")
        self.db.execute("UPDATE orders SET status = 'paid' WHERE id = 203")
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("UPDATE books SET stock = stock - 1 WHERE isbn = '9780000000309'")
        self.db.execute("ROLLBACK")
        self.assertEqual(self.db.execute("SELECT status FROM orders WHERE id = 203").fetchone(), ("cancelled",))
        self.assertEqual(self.db.execute("SELECT stock FROM books WHERE isbn = '9780000000309'").fetchone(), (0,))


if __name__ == "__main__":
    unittest.main()
