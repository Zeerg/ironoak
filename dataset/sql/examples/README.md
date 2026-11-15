# SQL Examples

These three scenarios use SQLite and Python standard-library tests.
Every test creates a new `:memory:` database. No test opens or deletes a disk database.
Use Python 3.10 or later with SQLite 3.25 or later for the window query.

| Scenario | Behavior |
| --- | --- |
| `taskboard/` | Project membership, assigned tasks, audit events, status totals, and task completion |
| `bookstore/` | Book authors, historical order prices, paid sales, inventory, and payment transactions |
| `telemetry/` | Device readings, quality filters, latest values, threshold alerts, and repeatable imports |

Each directory has the same ordered entry points:

1. Run `01_schema.sql` to create version 1 tables and foreign keys.
2. Run `02_migration.sql` to add version 2 columns, tables, and indices.
3. Run `03_seed.sql` to load the named scenario records.
4. Run `04_queries.sql` to read joins, aggregates, and filtered results.
5. Run `05_views.sql` to create reusable reporting views.
6. Run `06_transaction.sql` to apply the scenario operation.

Run these commands from the repository root:

```sh
python3 -m unittest discover -s dataset/sql/examples -p 'test_*.py' -v
python3 dataset/sql/examples/taskboard/test_taskboard.py -v
python3 dataset/sql/examples/bookstore/test_bookstore.py -v
python3 dataset/sql/examples/telemetry/test_telemetry.py -v
```

The first command runs all three test files. The other commands run each scenario alone.
The tests execute every SQL file. They assert foreign keys, checks, joins, aggregates, views, index columns, and transaction results.
They also run `PRAGMA foreign_key_check` and `PRAGMA integrity_check`.
The taskboard and bookstore transactions are one-shot examples for the seeded state.
The telemetry transaction uses upserts and can run twice without duplicate readings.
The seed scripts and migrations are not repeatable imports.
No command was run when these examples were authored.
