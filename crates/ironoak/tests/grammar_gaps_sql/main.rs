use ironoak::{Edit, Language, Parser, PrecompiledGrammar};

const VALID: &[&str] = &[
    "PRAGMA foreign_keys = ON;",
    "PRAGMA user_version = 2;",
    "ALTER TABLE tasks ADD COLUMN version INTEGER NOT NULL DEFAULT 1 CHECK (version >= 1);",
    "ALTER TABLE orders ADD COLUMN shipped_at TEXT;",
    "CREATE VIEW open_tasks AS SELECT t.id, t.title FROM tasks AS t LEFT JOIN users AS u ON u.id = t.assignee_id WHERE t.status <> 'done';",
    "CREATE VIEW project_summary AS SELECT p.id, COUNT(t.id) AS total FROM projects AS p LEFT JOIN tasks AS t ON t.project_id = p.id GROUP BY p.id;",
    "BEGIN IMMEDIATE; UPDATE books SET stock = stock - 1 WHERE isbn = '9780000000200'; COMMIT;",
    "BEGIN EXCLUSIVE; COMMIT;",
    "BEGIN IMMEDIATE TRANSACTION; COMMIT TRANSACTION;",
    "BEGIN DEFERRED TRANSACTION; END TRANSACTION;",
    "BEGIN TRANSACTION; ROLLBACK TRANSACTION;",
    "ROLLBACK TRANSACTION TO SAVEPOINT preview; RELEASE SAVEPOINT preview;",
    "CREATE TABLE [Invoice] ([InvoiceId] INTEGER NOT NULL, [Total] NUMERIC(10,2) NOT NULL, [Name] NCHAR(120), [Body] BLOB, PRIMARY KEY ([InvoiceId]));",
    "CREATE TABLE [Artist] ([ArtistId] INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL, [Name] NVARCHAR(120));",
    "END TRANSACTION;",
    "CREATE TABLE measurements (value INTEGER, CHECK (value > 0));",
    "SELECT NOT EXISTS (SELECT 1 FROM readings WHERE readings.id = 1);",
    "SELECT ROW_NUMBER() OVER (PARTITION BY device_id ORDER BY recorded_at DESC) AS position FROM readings;",
    "INSERT INTO readings (device_id, recorded_at, value, quality) VALUES ('d', 't', 1, 'good') ON CONFLICT (device_id, recorded_at) DO UPDATE SET value = excluded.value;",
    "CREATE TABLE dated (created DATE);",
    "SELECT date('now');",
    "CREATE TABLE date (date DATE); SELECT date, date('now') FROM date;",
];

const INVALID: &[&str] = &[
    "PRAGMA foreign_keys = ;",
    "PRAGMA = ON;",
    "ALTER TABLE tasks ADD COLUMN;",
    "ALTER TABLE tasks ADD COLUMN version INTEGER DEFAULT CHECK (version > 0);",
    "CREATE VIEW broken AS SELECT FROM tasks;",
    "CREATE VIEW broken AS SELECT id FROM tasks WHERE;",
    "BEGIN; COMMIT IMMEDIATE;",
    "BEGIN TRANSACTION IMMEDIATE;",
    "CREATE TABLE bad (value INTEGER, CHECK (value >));",
    "SELECT EXISTS (SELECT FROM readings);",
    "SELECT ROW_NUMBER() OVER (PARTITION BY device_id ORDER BY) FROM readings;",
    "INSERT INTO readings (device_id) VALUES ('d') ON CONFLICT (device_id) DO UPDATE SET device_id =;",
];

#[test]
fn authored_sqlite_extensions_keep_named_nodes_spans_and_reparse() {
    let language = Language::sql();
    let image = language.to_bytes();
    let image_grammar = PrecompiledGrammar::from_bytes(&image).unwrap();
    let image_language = image_grammar.language();
    for (source, kind) in [
        (VALID[0], "pragma_statement"),
        (VALID[2], "alter_table_statement"),
        (VALID[4], "create_view_statement"),
        (VALID[6], "begin_statement"),
        (VALID[8], "begin_statement"),
        (VALID[9], "begin_statement"),
        (VALID[10], "begin_statement"),
        (VALID[12], "create_table_statement"),
        (VALID[13], "create_table_statement"),
        (VALID[14], "end_statement"),
        (VALID[15], "create_table_statement"),
        (VALID[16], "select_statement"),
        (VALID[17], "select_statement"),
        (VALID[18], "insert_statement"),
        (VALID[19], "create_table_statement"),
        (VALID[20], "select_statement"),
        (VALID[21], "create_table_statement"),
    ] {
        let mut parser = Parser::new(image_language);
        let tree = parser.parse(source).unwrap();
        assert!(
            !tree.root().has_error(),
            "rejected {source}: {}",
            tree.sexp()
        );
        assert_eq!(tree.source(), source);
        assert_tree(&tree);
        assert!(
            find_exact(
                tree.root(),
                kind,
                0..source.find(';').unwrap_or(source.len())
            )
            .is_some(),
            "missing {kind}: {}",
            tree.sexp()
        );
        if source.contains("AUTOINCREMENT") {
            let start = source.find("AUTOINCREMENT").unwrap();
            assert!(
                find_exact(tree.root(), "autoincrement_constraint", start..start + 13).is_some()
            );
        }
        for (feature, kind) in [
            ("CHECK (value > 0)", "check_constraint"),
            (
                "EXISTS (SELECT 1 FROM readings WHERE readings.id = 1)",
                "exists_expression",
            ),
            (
                "ROW_NUMBER() OVER (PARTITION BY device_id ORDER BY recorded_at DESC)",
                "window_function",
            ),
            (
                "ON CONFLICT (device_id, recorded_at) DO UPDATE SET value = excluded.value",
                "upsert_clause",
            ),
        ] {
            if let Some(start) = source.find(feature) {
                assert!(
                    find_exact(tree.root(), kind, start..start + feature.len()).is_some(),
                    "missing {kind} for {feature}: {}",
                    tree.sexp()
                );
            }
        }
        if source.contains("created DATE") {
            let start = source.find("DATE").unwrap();
            assert!(find_exact(tree.root(), "data_type", start..start + 4).is_some());
        }

        let changed = format!("{source} ");
        let incremental = parser
            .reparse(
                &changed,
                Edit {
                    start_byte: source.len() as u32,
                    old_end_byte: source.len() as u32,
                    new_end_byte: changed.len() as u32,
                },
            )
            .unwrap();
        let fresh = Parser::new(image_language).parse(&changed).unwrap();
        assert_eq!(
            incremental.nodes(),
            fresh.nodes(),
            "reparse differs for {source}"
        );
        assert_tree(&incremental);
    }
}

#[test]
fn malformed_sqlite_extensions_stay_errors_after_reparse() {
    let mut parser = Parser::new(Language::sql());
    for source in INVALID {
        let tree = parser.parse(source).unwrap();
        assert!(
            tree.root().has_error(),
            "accepted {source}: {}",
            tree.sexp()
        );
        assert_tree(&tree);
        let changed = format!("{source} ");
        let incremental = parser
            .reparse(
                &changed,
                Edit {
                    start_byte: source.len() as u32,
                    old_end_byte: source.len() as u32,
                    new_end_byte: changed.len() as u32,
                },
            )
            .unwrap();
        assert!(incremental.root().has_error(), "reparse accepted {source}");
        assert_tree(&incremental);
    }
}

#[test]
fn transaction_spellings_compile_in_sqlite_without_execution() {
    use std::io::Write;
    use std::process::Command;

    let script = r#"import sqlite3, sys
db = sqlite3.connect(':memory:')
for query in sys.stdin:
    db.execute('EXPLAIN ' + query.rstrip()).fetchall()
"#;
    let mut child = Command::new("python3")
        .args(["-c", script])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    {
        let stdin = child.stdin.as_mut().unwrap();
        for query in [
            "BEGIN TRANSACTION",
            "BEGIN DEFERRED TRANSACTION",
            "BEGIN IMMEDIATE TRANSACTION",
            "BEGIN EXCLUSIVE TRANSACTION",
            "COMMIT TRANSACTION",
            "END TRANSACTION",
            "ROLLBACK TRANSACTION",
        ] {
            writeln!(stdin, "{query}").unwrap();
        }
    }
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "SQLite rejected a transaction spelling: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

const AUTHORED_SCRIPTS: &[(&str, &str)] = &[
    (
        "taskboard schema",
        include_str!("../../../../dataset/sql/examples/taskboard/01_schema.sql"),
    ),
    (
        "taskboard migration",
        include_str!("../../../../dataset/sql/examples/taskboard/02_migration.sql"),
    ),
    (
        "taskboard views",
        include_str!("../../../../dataset/sql/examples/taskboard/05_views.sql"),
    ),
    (
        "taskboard transaction",
        include_str!("../../../../dataset/sql/examples/taskboard/06_transaction.sql"),
    ),
    (
        "bookstore schema",
        include_str!("../../../../dataset/sql/examples/bookstore/01_schema.sql"),
    ),
    (
        "bookstore migration",
        include_str!("../../../../dataset/sql/examples/bookstore/02_migration.sql"),
    ),
    (
        "bookstore views",
        include_str!("../../../../dataset/sql/examples/bookstore/05_views.sql"),
    ),
    (
        "bookstore transaction",
        include_str!("../../../../dataset/sql/examples/bookstore/06_transaction.sql"),
    ),
    (
        "telemetry schema",
        include_str!("../../../../dataset/sql/examples/telemetry/01_schema.sql"),
    ),
    (
        "telemetry migration",
        include_str!("../../../../dataset/sql/examples/telemetry/02_migration.sql"),
    ),
    (
        "telemetry seed",
        include_str!("../../../../dataset/sql/examples/telemetry/03_seed.sql"),
    ),
    (
        "telemetry queries",
        include_str!("../../../../dataset/sql/examples/telemetry/04_queries.sql"),
    ),
    (
        "telemetry views",
        include_str!("../../../../dataset/sql/examples/telemetry/05_views.sql"),
    ),
    (
        "telemetry transaction",
        include_str!("../../../../dataset/sql/examples/telemetry/06_transaction.sql"),
    ),
];

#[test]
fn authored_sqlite_scripts_parse_as_complete_trees() {
    let mut parser = Parser::new(Language::sql());
    for (name, source) in AUTHORED_SCRIPTS {
        let tree = parser.parse(source).unwrap();
        assert!(!tree.root().has_error(), "rejected {name}: {}", tree.sexp());
        assert_eq!(tree.source(), *source);
        assert_tree(&tree);
    }
}

#[test]
fn telemetry_scripts_run_in_in_memory_sqlite() {
    use std::io::Write;
    use std::process::Command;

    let script = r#"import sqlite3, sys
db = sqlite3.connect(':memory:')
db.executescript(sys.stdin.read())
"#;
    let mut child = Command::new("python3")
        .args(["-c", script])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    {
        let stdin = child.stdin.as_mut().unwrap();
        for (_, source) in AUTHORED_SCRIPTS
            .iter()
            .filter(|(name, _)| name.starts_with("telemetry"))
        {
            stdin.write_all(source.as_bytes()).unwrap();
            stdin.write_all(b"\n").unwrap();
        }
    }
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "SQLite rejected telemetry scripts: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn find_exact<'t, 'g>(
    node: ironoak::NodeRef<'t, 'g>,
    kind: &str,
    range: std::ops::Range<usize>,
) -> Option<ironoak::NodeRef<'t, 'g>> {
    if node.kind() == kind && node.byte_range() == range {
        return Some(node);
    }
    node.children()
        .find_map(|child| find_exact(child, kind, range.clone()))
}

fn assert_tree(tree: &ironoak::Tree<'_>) {
    let root = tree.root();
    assert_eq!(root.byte_range(), 0..tree.source().len());
    let mut pending = vec![root];
    while let Some(node) = pending.pop() {
        let range = node.byte_range();
        assert!(range.start <= range.end);
        assert!(range.end <= tree.source().len());
        let children = node.children().collect::<Vec<_>>();
        for child in &children {
            assert!(child.byte_range().start >= range.start);
            assert!(child.byte_range().end <= range.end);
        }
        pending.extend(children);
    }
}
