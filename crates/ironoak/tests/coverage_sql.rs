use ironoak::{Edit, Language, Parser};

mod common;
use common::assert_tree;

const VALID: &[&str] = &[
    "SELECT 1",
    "SELECT a FROM items",
    "SELECT a AS value FROM items",
    "SELECT a value FROM items",
    "SELECT * FROM items",
    "SELECT i.* FROM items i",
    "SELECT a,b,c FROM items",
    "SELECT DISTINCT a FROM items",
    "SELECT a FROM items WHERE a = 1",
    "SELECT a FROM items WHERE a != 1",
    "SELECT a FROM items WHERE a <> 1",
    "SELECT a FROM items WHERE a <= 1",
    "SELECT a FROM items WHERE a >= 1",
    "SELECT a FROM items WHERE a IS NULL",
    "SELECT a FROM items WHERE a IS NOT NULL",
    "SELECT a FROM items WHERE a IN (1,2,3)",
    "SELECT a FROM items WHERE a NOT IN (1,2)",
    "SELECT a FROM items WHERE a BETWEEN 1 AND 3",
    "SELECT a FROM items WHERE a LIKE 'x%'",
    "SELECT a FROM items WHERE a = 1 AND b = 2 OR c = 3",
    "SELECT a FROM items WHERE NOT (a = 1)",
    "SELECT a FROM items ORDER BY a",
    "SELECT a FROM items ORDER BY a DESC,b ASC",
    "SELECT a FROM items LIMIT 10",
    "SELECT a FROM items LIMIT 10 OFFSET 2",
    "SELECT a FROM items GROUP BY a",
    "SELECT a, count(*) FROM items GROUP BY a HAVING count(*) > 1",
    "SELECT a FROM items UNION SELECT b FROM items",
    "SELECT a FROM items UNION ALL SELECT b FROM items",
    "WITH q AS (SELECT a FROM items) SELECT a FROM q",
    "WITH q AS (SELECT a FROM items), r AS (SELECT b FROM items) SELECT a FROM q",
    "SELECT i.a FROM items i JOIN other o ON i.a = o.a",
    "SELECT items.a FROM items LEFT JOIN other ON items.a = other.a",
    "SELECT items.a FROM items RIGHT OUTER JOIN other ON items.a = other.a",
    "SELECT CASE WHEN a = 1 THEN 'yes' ELSE 'no' END FROM items",
    "SELECT CASE a WHEN 1 THEN 'yes' END FROM items",
    "SELECT CAST(a AS INTEGER) FROM items",
    "SELECT lower(name), max(score, 2) FROM items",
    "SELECT sum(DISTINCT score) FROM items",
    "SELECT (SELECT max(a) FROM items)",
    "SELECT \"odd name\" FROM \"table name\"",
    "SELECT [odd name] FROM [table name]",
    "SELECT `odd name` FROM `table name`",
    "SELECT 'it''s text' FROM items",
    "INSERT INTO items (a,b) VALUES (1,'x')",
    "INSERT INTO items VALUES (1,'x',0,'n',2,3)",
    "INSERT INTO items DEFAULT VALUES",
    "INSERT INTO items (a,b) SELECT a,b FROM other",
    "UPDATE items SET a = 1, b = b + 1 WHERE a IS NULL",
    "DELETE FROM items WHERE a BETWEEN 1 AND 2",
    "CREATE TABLE fresh (id INTEGER PRIMARY KEY, name TEXT NOT NULL, score REAL DEFAULT 0)",
    "CREATE TABLE IF NOT EXISTS fresh (id INTEGER, parent INTEGER REFERENCES other(id))",
    "DROP TABLE IF EXISTS fresh",
    "CREATE TABLE [PlaylistTrack] ([PlaylistId] INTEGER NOT NULL, [TrackId] INTEGER NOT NULL, CONSTRAINT [PK_PlaylistTrack] PRIMARY KEY ([PlaylistId], [TrackId]), FOREIGN KEY ([PlaylistId]) REFERENCES [Playlist] ([PlaylistId]) ON DELETE NO ACTION ON UPDATE NO ACTION)",
    "CREATE TABLE child (id INTEGER, parent_id INTEGER, CONSTRAINT pk_child PRIMARY KEY (id), FOREIGN KEY (parent_id) REFERENCES parent (id) ON DELETE NO ACTION)",
    "CREATE TABLE wide (id INTEGER, title NVARCHAR(160), created DATETIME)",
    "CREATE INDEX [IFK_AlbumArtistId] ON [Album] ([ArtistId])",
    "CREATE UNIQUE INDEX ux_items_ab ON items (a,b)",
    "BEGIN",
    "BEGIN TRANSACTION",
    "COMMIT",
    "COMMIT TRANSACTION",
];

const INVALID: &[&str] = &[
    "SELECT",
    "SELECT FROM items",
    "SELECT a, FROM items",
    "SELECT a WHERE",
    "SELECT a FROM",
    "SELECT a FROM items WHERE",
    "SELECT a FROM items WHERE a =",
    "SELECT a FROM items WHERE a BETWEEN 1",
    "SELECT a FROM items JOIN other",
    "SELECT a FROM items JOIN other ON",
    "SELECT a FROM items LEFT JOIN ON a = 1",
    "SELECT a FROM items ORDER BY",
    "SELECT a FROM items GROUP",
    "SELECT a FROM items LIMIT",
    "SELECT a UNION",
    "WITH q AS SELECT a FROM items",
    "WITH q AS (SELECT a FROM items SELECT a",
    "SELECT CASE WHEN a THEN 1",
    "SELECT CASE WHEN a THEN 1 END ELSE 2",
    "SELECT CAST(a AS)",
    "SELECT f(1,)",
    "SELECT (1 + 2",
    "INSERT INTO items VALUES (1,)",
    "INSERT INTO items (a,) VALUES (1,2)",
    "UPDATE items SET a =",
    "UPDATE items SET WHERE a = 1",
    "DELETE items WHERE a = 1",
    "CREATE TABLE fresh (id INTEGER,)",
    "CREATE TABLE fresh ()",
    "CREATE TABLE fresh (CONSTRAINT)",
    "CREATE TABLE fresh (id INTEGER, FOREIGN KEY (id) REFERENCES)",
    "CREATE INDEX ix_items ON items ()",
    "DROP TABLE",
    "SELECT 'unterminated",
    "SELECT a FROM items WHERE a = 1 AND",
    "SELECT a FROM items WHERE a NOT IN (1,)",
];

const SQLITE_ONLY: &[&str] = &["SELECT a FROM items WHERE a IN ()"];

#[test]
fn sqlite_core_valid_sql_builds_complete_trees_and_reparses() {
    assert_eq!(VALID.len(), 62);
    let mut parser = Parser::new(Language::sql());
    for source in VALID {
        let tree = parser.parse(source).unwrap();
        assert!(
            !tree.root().has_error(),
            "rejected {source}: {}",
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
        let fresh = Parser::new(Language::sql()).parse(&changed).unwrap();
        assert_eq!(
            incremental.nodes(),
            fresh.nodes(),
            "reparse differs: {source}"
        );
        assert_tree(&incremental);
    }
}

#[test]
fn sqlite_core_malformed_sql_reports_errors() {
    assert_eq!(INVALID.len(), 36);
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
        let fresh = Parser::new(Language::sql()).parse(&changed).unwrap();
        assert_eq!(
            incremental.nodes(),
            fresh.nodes(),
            "malformed reparse differs: {source}"
        );
        assert_tree(&incremental);
    }
}

#[test]
fn generated_select_combinations_keep_named_spans() {
    let mut parser = Parser::new(Language::sql());
    let projections = ["a", "count(*)", "CASE WHEN a > 0 THEN a ELSE 0 END"];
    let sources = ["items", "items AS i", "items i"];
    let predicates = ["a = 1", "a IS NOT NULL", "a BETWEEN 0 AND 9"];
    let mut count = 0;
    for projection in projections {
        for source in sources {
            for predicate in predicates {
                let sql = format!("SELECT {projection} FROM {source} WHERE {predicate}");
                let tree = parser.parse(&sql).unwrap();
                assert!(!tree.root().has_error(), "rejected {sql}: {}", tree.sexp());
                assert_tree(&tree);
                for kind in [
                    "select_statement",
                    "select_item",
                    "from_clause",
                    "where_clause",
                ] {
                    let expected_range = match kind {
                        "select_statement" => 0..sql.len(),
                        "select_item" => {
                            let start = sql.find(projection).unwrap();
                            start..start + projection.len()
                        }
                        "from_clause" => sql.find("FROM").unwrap()..sql.find(" WHERE").unwrap() + 1,
                        _ => sql.find("WHERE").unwrap()..sql.len(),
                    };
                    let node = find_node(tree.root(), kind, expected_range.clone())
                        .unwrap_or_else(|| panic!("missing {kind} at {expected_range:?} in {sql}"));
                    assert_eq!(
                        node.kind(),
                        kind,
                        "wrong node at {expected_range:?} in {sql}"
                    );
                    assert_eq!(node.byte_range(), expected_range);
                }
                count += 1;
            }
        }
    }
    assert_eq!(count, 27);
}

#[test]
fn expression_precedence_nodes_have_exact_spans() {
    let sql = "SELECT a + b * 2 FROM items WHERE a = 1 AND b IS NOT NULL OR NOT c IN (2)";
    let tree = Parser::new(Language::sql()).parse(sql).unwrap();
    assert!(!tree.root().has_error(), "{}", tree.sexp());
    assert_tree(&tree);
    for (kind, text) in [
        ("additive_expression", "a + b * 2"),
        ("multiplicative_expression", "b * 2"),
        ("and_expression", "a = 1 AND b IS NOT NULL"),
        ("or_expression", "a = 1 AND b IS NOT NULL OR NOT c IN (2)"),
        ("not_expression", "NOT c IN (2)"),
        ("predicate_expression", "c IN (2)"),
    ] {
        let start = sql.find(text).unwrap();
        let range = start..start + text.len();
        assert!(
            find_node(tree.root(), kind, range.clone()).is_some(),
            "missing {kind} {text}"
        );
    }
    for expression in [
        ("a BETWEEN 1 AND 2", "predicate_expression"),
        ("a IS NULL", "predicate_expression"),
        ("a IN (1,2)", "predicate_expression"),
        ("NOT a = 1", "not_expression"),
    ] {
        let query = format!("SELECT a FROM items WHERE {}", expression.0);
        let tree = Parser::new(Language::sql()).parse(&query).unwrap();
        assert!(!tree.root().has_error(), "{}", tree.sexp());
        assert_tree(&tree);
        let start = query.find(expression.0).unwrap();
        let range = start..start + expression.0.len();
        assert!(
            find_node(tree.root(), expression.1, range.clone()).is_some(),
            "missing {} at {range:?}",
            expression.1
        );
    }
}

#[test]
fn chinook_ddl_and_transaction_nodes_keep_exact_spans() {
    let table = "CREATE TABLE [PlaylistTrack] ([PlaylistId] INTEGER NOT NULL, [TrackId] INTEGER NOT NULL, CONSTRAINT [PK_PlaylistTrack] PRIMARY KEY ([PlaylistId], [TrackId]), FOREIGN KEY ([PlaylistId]) REFERENCES [Playlist] ([PlaylistId]) ON DELETE NO ACTION ON UPDATE NO ACTION)";
    let cases = [
        (
            table,
            "table_constraint",
            "CONSTRAINT [PK_PlaylistTrack] PRIMARY KEY ([PlaylistId], [TrackId])",
        ),
        (
            table,
            "table_constraint",
            "FOREIGN KEY ([PlaylistId]) REFERENCES [Playlist] ([PlaylistId]) ON DELETE NO ACTION ON UPDATE NO ACTION",
        ),
        (
            "CREATE INDEX [IFK_AlbumArtistId] ON [Album] ([ArtistId])",
            "create_index_statement",
            "CREATE INDEX [IFK_AlbumArtistId] ON [Album] ([ArtistId])",
        ),
        ("BEGIN TRANSACTION", "begin_statement", "BEGIN TRANSACTION"),
        (
            "COMMIT TRANSACTION",
            "commit_statement",
            "COMMIT TRANSACTION",
        ),
    ];
    for (sql, kind, text) in cases {
        let tree = Parser::new(Language::sql()).parse(sql).unwrap();
        assert!(!tree.root().has_error(), "rejected {sql}: {}", tree.sexp());
        assert_tree(&tree);
        let start = sql.find(text).unwrap();
        let range = start..start + text.len();
        assert!(
            find_node(tree.root(), kind, range.clone()).is_some(),
            "missing {kind} at {range:?}"
        );
    }
}

fn find_node<'t, 'g>(
    node: ironoak::NodeRef<'t, 'g>,
    kind: &str,
    range: std::ops::Range<usize>,
) -> Option<ironoak::NodeRef<'t, 'g>> {
    if node.kind() == kind && node.byte_range() == range {
        return Some(node);
    }
    node.children()
        .find_map(|child| find_node(child, kind, range.clone()))
}

#[test]
fn sqlite_explain_classifies_all_fixed_probes() {
    use std::io::Write;
    use std::process::Command;

    let script = r#"import sqlite3, sys
db = sqlite3.connect(':memory:')
db.executescript('CREATE TABLE items(a INTEGER, b TEXT, c INTEGER, name TEXT, score REAL, id INTEGER); CREATE TABLE other(a INTEGER, b TEXT, id INTEGER); CREATE TABLE "table name"("odd name"); CREATE TABLE users(id INTEGER, email TEXT, active BOOLEAN); CREATE TABLE orders(user_id INTEGER, status TEXT); CREATE TABLE Album(ArtistId INTEGER); CREATE TABLE Playlist(PlaylistId INTEGER); CREATE TABLE parent(id INTEGER);')
for line in sys.stdin:
    mode, query = line.rstrip('\n').split('\t', 1)
    try:
        db.execute('EXPLAIN ' + query).fetchall()
        accepted = True
    except sqlite3.Error:
        accepted = False
    expected = mode != 'I'
    if accepted != expected:
        raise AssertionError(('expected valid' if expected else 'expected invalid', query))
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
        for query in VALID {
            writeln!(stdin, "V\t{query}").unwrap();
        }
        for query in INVALID {
            writeln!(stdin, "I\t{query}").unwrap();
        }
        for query in SQLITE_ONLY {
            writeln!(stdin, "D\t{query}").unwrap();
        }
    }
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "SQLite EXPLAIN probe mismatch: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn original_corpus_compiles_with_sqlite_explain() {
    use std::io::Write;
    use std::process::Command;

    let script = r#"import sqlite3, sys
db = sqlite3.connect(':memory:')
db.executescript('CREATE TABLE users(id INTEGER, email TEXT, active BOOLEAN); CREATE TABLE orders(user_id INTEGER, status TEXT);')
for statement in sys.stdin.read().split(';'):
    if statement.strip():
        db.execute('EXPLAIN ' + statement).fetchall()
"#;
    let mut child = Command::new("python3")
        .args(["-c", script])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(include_bytes!("../../../grammars/sql/corpus/valid.sql"))
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "SQLite corpus EXPLAIN failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn sqlite_empty_in_list_is_documented_dialect_divergence() {
    let tree = Parser::new(Language::sql()).parse(SQLITE_ONLY[0]).unwrap();
    assert!(
        tree.root().has_error(),
        "SQLite-only syntax entered the subset"
    );
    assert_tree(&tree);
}
