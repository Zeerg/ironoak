# `ironoak-sql`

Declarative SQL (ANSI SQL + SQLite/Postgres common extensions) grammar tables for the **Ironoak** AArch64 and x86_64 assembly AST runtime.

Uses **ABI 1** (`Grammar`) with case-insensitive keyword lexing, line (`--`) and block (`/* ... */`) comments, and canonical LR(1) parsing directly in assembly.

## Profile & Verified Benchmarks

| Metric | Value |
| :--- | :--- |
| **ABI** | ABI 1 (`Grammar`, pure byte DFA + LR(1)) |
| **Tables** | 242 symbols (133 terminals, 109 nonterminals) · 555 LR states · 312 productions · 1,021 DFA states |
| **Image Size** | `175.0 KB` compressed (`IRONOAK2`) / `1.6 MB` raw |
| **Corpus Coverage** | Passes pinned SQLite & SQL coverage baselines (`dataset/coverage/sql-all.tsv`) |

## Usage

### Rust API
```rust
use ironoak::{Language, Parser};

let mut parser = Parser::new(Language::sql());
let tree = parser.parse("SELECT id, name FROM users WHERE active = 1 ORDER BY id DESC LIMIT 10;")?;
assert!(!tree.root().has_error());
# Ok::<(), ironoak::Error>(())
```

### CLI & Loadable Extension
```sh
ironoak --language sql grammars/sql/corpus/valid.sql --stats

# Dynamic extension (.dylib on macOS, .so on Linux, .dll on Windows)
cargo build -p ironoak-sql-extension --release
ironoak --grammar ./target/release/libironoak_sql_extension.dylib grammars/sql/corpus/valid.sql
```

## Supported Syntax
- **DML / Queries:** `WITH` / `WITH RECURSIVE` CTEs, `SELECT` (`DISTINCT`, aliases, `*`, `table.*`), `FROM` subqueries, `JOIN` (`INNER`, `LEFT`, `RIGHT`, `FULL`, `CROSS`, `NATURAL`, `OUTER`, `ON`, `USING`), `WHERE`, `GROUP BY`, `HAVING`, `WINDOW` / `OVER (...)` window functions, `ORDER BY` (`ASC`/`DESC`, `NULLS FIRST`/`LAST`), `LIMIT`/`OFFSET`, and set operations (`UNION`, `UNION ALL`, `INTERSECT`, `EXCEPT`).
- **Mutations:** `INSERT INTO ... VALUES` / `SELECT` / `DEFAULT VALUES` / `ON CONFLICT DO ...` / `RETURNING`, `REPLACE INTO`, `UPDATE ... SET ... FROM ... WHERE ... RETURNING`, `DELETE FROM ... WHERE ... RETURNING`.
- **DDL & Transactions:** `CREATE`/`DROP` (`TABLE`, `VIEW`, `INDEX`, `TRIGGER`, `VIRTUAL TABLE`), `ALTER TABLE`, column/table constraints (`PRIMARY KEY`, `FOREIGN KEY ... REFERENCES`, `UNIQUE`, `CHECK`, `DEFAULT`, `NOT NULL`, `AUTOINCREMENT`, `COLLATE`, `GENERATED ALWAYS AS`), `BEGIN`/`COMMIT`/`ROLLBACK`/`SAVEPOINT`/`RELEASE`, `PRAGMA`, `EXPLAIN`, `ANALYZE`, `VACUUM`, `ATTACH`/`DETACH`.
- **Expressions:** `CASE WHEN ... THEN ... ELSE ... END`, `CAST(... AS ...)`, `EXISTS`, `IN`, `BETWEEN`, `LIKE`/`GLOB`/`REGEXP`, `IS [NOT] NULL`, `||` concatenation, JSON operators (`->`, `->>`), parameter placeholders (`?`, `:name`, `$1`, `@name`), and single/double/backtick/bracket-quoted identifiers & literals.

## Known Boundaries
- Focuses on ANSI SQL and SQLite/PostgreSQL query & DDL syntax; vendor-specific stored-procedure languages (PL/pgSQL, T-SQL procedural blocks, PL/SQL) are outside this syntax grammar.
- Syntax-only parser: does not validate table schemas, column types, or query plans.

## Corpus & Tests
- `corpus/valid.sql`: representative SQL statements validated against SQLite's parser.
- Run tests:
  ```sh
  cargo test -p ironoak --test coverage_sql --test grammar_gaps_sql
  ```
