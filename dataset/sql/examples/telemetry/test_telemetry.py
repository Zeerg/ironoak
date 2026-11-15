"""Execute the telemetry SQL files only in memory."""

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


class TelemetryTests(unittest.TestCase):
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
        self.assertEqual([row[2] for row in self.db.execute("PRAGMA index_info(idx_readings_time)")], ["recorded_at"])
        self.assertEqual([row[2] for row in self.db.execute("PRAGMA index_info(idx_alerts_device_ack)")], ["device_id", "acknowledged"])
        self.assertEqual(self.db.execute("PRAGMA foreign_key_check").fetchall(), [])
        self.assertEqual(self.db.execute("PRAGMA integrity_check").fetchone(), ("ok",))

    def test_query_results(self):
        results = [self.db.execute(sql).fetchall() for sql in statements("04_queries.sql")]
        self.assertEqual(results, [
            [("humidity_cold", "Harbor cold room", 46.0, "%", "2026-11-01T09:05:00Z"),
             ("temp_cold", "Harbor cold room", 9.0, "C", "2026-11-01T09:10:00Z"),
             ("temp_packing", "Packing area", 22.0, "C", "2026-11-01T09:10:00Z")],
            [("humidity_cold", 2, 45.5, 46.0), ("temp_cold", 3, 6.17, 9.0),
             ("temp_packing", 3, 21.0, 22.0)],
            [("temp_cold", "2026-11-01T09:10:00Z", 9.0, 8.0)],
        ])

    def test_foreign_keys_checks_and_unique_readings(self):
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("INSERT INTO readings VALUES ('missing', '2026-11-01T09:00:00Z', 1, 'good')")
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("INSERT INTO readings VALUES ('temp_cold', '2026-11-01T09:00:00Z', 1, 'good')")
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("UPDATE readings SET quality = 'unknown' WHERE device_id = 'temp_cold'")
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("INSERT INTO alert_events VALUES (2, 'temp_cold', '2026-01-01T00:00:00Z', 'high_threshold', 0)")
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("UPDATE devices SET unit = '%' WHERE id = 'temp_cold'")

    def test_views_and_devices_without_samples(self):
        self.assertEqual(self.db.execute("SELECT device_id, value FROM latest_good_readings ORDER BY device_id").fetchall(),
                         [("humidity_cold", 46.0), ("temp_cold", 9.0), ("temp_packing", 22.0)])
        self.assertEqual(self.db.execute("SELECT device_id, value, threshold_high FROM open_alerts").fetchall(),
                         [("temp_cold", 9.0, 8.0)])
        self.db.execute("INSERT INTO devices (id, site_id, metric, unit) VALUES ('temp_spare', 'packing', 'temperature', 'C')")
        self.assertEqual(self.db.execute("SELECT good_samples, mean_value FROM device_statistics WHERE device_id = 'temp_spare'").fetchone(), (0, None))

    def test_repeatable_import_transaction(self):
        self.run_script("06_transaction.sql")
        self.run_script("06_transaction.sql")
        self.assertFalse(self.db.in_transaction)
        self.assertEqual(self.db.execute("SELECT COUNT(*) FROM readings").fetchone(), (11,))
        self.assertEqual(self.db.execute("SELECT device_id, value FROM latest_good_readings ORDER BY device_id").fetchall(),
                         [("humidity_cold", 47.0), ("temp_cold", 7.0), ("temp_packing", 22.0)])
        self.assertEqual(self.db.execute("SELECT good_samples, mean_value, peak_value FROM device_statistics WHERE device_id = 'temp_cold'").fetchone(), (4, 6.38, 9.0))
        self.assertEqual(self.db.execute("SELECT COUNT(*) FROM open_alerts").fetchone(), (0,))
        self.assertEqual(self.db.execute("PRAGMA foreign_key_check").fetchall(), [])


if __name__ == "__main__":
    unittest.main()
