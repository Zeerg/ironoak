# SQL Grammar

This grammar targets a practical SQLite-compatible SQL core. It parses SQL source
and preserves named syntax nodes. It does not resolve names or check schemas.

Supported forms include `SELECT` with aliases, inner/left/right joins, filters,
grouping, ordering and limits; `UNION` queries; common table expressions; scalar
expressions, functions, `CASE`, `CAST`, predicates and subqueries; basic
`INSERT` (including `DEFAULT VALUES`), `UPDATE`, `DELETE`, `CREATE TABLE`,
`CREATE INDEX`, `CREATE VIEW`, `ALTER TABLE ... ADD COLUMN`, PRAGMA assignments,
`UPSERT ... ON CONFLICT (...) DO UPDATE`, `DROP TABLE`, `BEGIN`, `COMMIT`,
`END`, `SAVEPOINT`, `ROLLBACK TO` and `RELEASE` statements. Expressions support
`EXISTS` subqueries. Window expressions support `function() OVER (PARTITION BY
... ORDER BY ...)`.

Table constraints include named composite primary keys and foreign keys with
`NO ACTION`, `CASCADE`, `RESTRICT` and `SET NULL`/`SET DEFAULT` update/delete
clauses. Indexes use simple named column lists.
Transaction statements include `BEGIN` with optional `DEFERRED`, `IMMEDIATE` or
`EXCLUSIVE` mode, and `COMMIT`, `END` and `ROLLBACK`, with optional
`TRANSACTION`. Column and table definitions support expression-based `CHECK`
constraints and `AUTOINCREMENT`. SQLite type names include `DATE`, `NVARCHAR(n)`,
`NCHAR(n)`, `CHAR(n)`, `NUMERIC(p,s)`, `BLOB` and `DATETIME`.
Identifiers support bare names, double quotes, backticks and square brackets.
Strings use SQLite single-quoted syntax with doubled quote escapes.

SQLite accepts empty `IN ()` lists, but this grammar rejects them. This is an
intentional dialect difference. The checked-in `corpus/valid.sql` statement
sequence is accepted by SQLite. The native test compiles each statement with
`EXPLAIN` against a fixed in-memory schema. It does not execute fixture writes.

This is not full SQLite or general SQL. It omits conflict clauses, `DEFAULT`
expressions inside value rows, `RETURNING`, recursive CTEs, `INTERSECT`,
`EXCEPT`, window frames, triggers, `USING` joins, comma joins, `FULL OUTER JOIN`
and most schema options. Window functions require the bounded `OVER
(PARTITION BY ... ORDER BY ...)` form. It does not enforce SQLite semantic
rules such as column counts or aggregate requirements. It does not parse Oracle,
DB2, SQL Server, MySQL or PostgreSQL administrative and dialect-specific
scripts.
