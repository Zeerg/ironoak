"""Execute the taskboard SQL files only in memory."""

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


class TaskboardTests(unittest.TestCase):
    def setUp(self):
        self.db = sqlite3.connect(":memory:", isolation_level=None)
        self.addCleanup(self.db.close)
        for filename in ("01_schema.sql", "02_migration.sql", "03_seed.sql", "05_views.sql"):
            self.run_script(filename)

    def run_script(self, filename):
        self.db.executescript((ROOT / filename).read_text(encoding="utf-8"))

    def test_migration_and_database_checks(self):
        self.assertEqual(self.db.execute("PRAGMA foreign_keys").fetchone(), (1,))
        self.assertEqual(self.db.execute("PRAGMA user_version").fetchone(), (2,))
        self.assertEqual(self.db.execute("PRAGMA foreign_key_check").fetchall(), [])
        self.assertEqual(self.db.execute("PRAGMA integrity_check").fetchone(), ("ok",))
        columns = [row[2] for row in self.db.execute("PRAGMA index_info(idx_tasks_project_status)")]
        self.assertEqual(columns, ["project_id", "status"])
        event_columns = [row[2] for row in self.db.execute("PRAGMA index_info(idx_task_events_task_time)")]
        self.assertEqual(event_columns, ["task_id", "occurred_at"])

    def test_query_results(self):
        results = [self.db.execute(sql).fetchall() for sql in statements("04_queries.sql")]
        self.assertEqual(results, [
            [(101, "Harbor release", "Publish release notes", "Maya Chen"),
             (102, "Harbor release", "Check keyboard navigation", "Theo Okafor")],
            [("prj_harbor", 3, 1, 1)],
            [(41, None, "todo", "Maya Chen"), (42, "todo", "in_progress", "Maya Chen")],
        ])

    def test_foreign_keys_and_checks(self):
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("UPDATE tasks SET assignee_id = 'usr_missing' WHERE id = 101")
        self.db.execute("INSERT INTO users VALUES ('usr_inez', 'Inez Park')")
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("UPDATE tasks SET assignee_id = 'usr_inez' WHERE id = 101")
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("DELETE FROM project_members WHERE user_id = 'usr_maya'")
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("UPDATE tasks SET status = 'blocked' WHERE id = 101")
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("UPDATE tasks SET title = '   ' WHERE id = 101")
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("UPDATE task_events SET task_id = 999 WHERE id = 41")

    def test_views_include_empty_projects(self):
        self.assertEqual(self.db.execute("SELECT id, assignee FROM open_tasks ORDER BY id").fetchall(),
                         [(101, "Maya Chen"), (102, "Theo Okafor")])
        self.db.execute("INSERT INTO projects VALUES ('prj_next', 'Next release')")
        self.assertEqual(self.db.execute("SELECT project_id, total, completed FROM project_summary ORDER BY project_id").fetchall(),
                         [("prj_harbor", 3, 1), ("prj_next", 0, 0)])

    def test_transaction_and_savepoint(self):
        self.run_script("06_transaction.sql")
        self.assertFalse(self.db.in_transaction)
        self.assertEqual(self.db.execute("SELECT status, version FROM tasks WHERE id = 101").fetchone(), ("done", 3))
        self.assertEqual(self.db.execute("SELECT title FROM tasks WHERE id = 102").fetchone(), ("Check keyboard navigation",))
        self.assertEqual(self.db.execute("SELECT id FROM open_tasks ORDER BY id").fetchall(), [(102,)])
        self.assertEqual(self.db.execute("SELECT total, completed FROM project_summary").fetchone(), (3, 2))
        self.assertEqual(self.db.execute("SELECT from_status, to_status FROM task_events WHERE id = 43").fetchone(), ("in_progress", "done"))
        self.assertEqual(self.db.execute("PRAGMA foreign_key_check").fetchall(), [])


if __name__ == "__main__":
    unittest.main()
