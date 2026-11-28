use ironoak::{Edit, Language, Parser};
use std::{
    io::Write,
    process::{Command, Stdio},
};

mod common;
use common::assert_tree;

#[test]
fn web_language_edits_match_full_trees() {
    for (language, source) in [
        (
            Language::php(),
            "<?php $value = 123; function f($x) { return $x + 1; } ?>",
        ),
        (
            Language::typescript(),
            "let value: number = 123; function f(x: number) { return x + 1; }",
        ),
    ] {
        let mut parser = Parser::new(language);
        let offset = source.find("123").unwrap();
        let old = parser.parse(source).unwrap();
        assert!(!old.root().has_error());
        let mut changed = source.to_owned();
        changed.replace_range(offset..offset + 3, "123456");
        let incremental = parser
            .reparse(
                &changed,
                Edit {
                    start_byte: offset as u32,
                    old_end_byte: offset as u32 + 3,
                    new_end_byte: offset as u32 + 6,
                },
            )
            .unwrap();
        let fresh = Parser::new(language).parse(&changed).unwrap();
        assert_eq!(incremental.nodes(), fresh.nodes());
        assert_eq!(incremental.statistics().errors, 0);
        assert_tree(&incremental);
    }
}

#[test]
fn php_corpus_and_full_tree_syntax() {
    let mut parser = Parser::new(Language::php());
    for source in [
        include_str!("../../../grammars/php/corpus/valid.php"),
        "<?php function add($a, $b) { return $a + $b * 2; } ?>",
        "<?php $value = [1, 2]; if ($value[0] > 0) { echo \"ok\"; } ?>",
        "<?php /* **/ function f() { // comment\n return 'a\\\'b'; } ?>",
    ] {
        let tree = parser.parse(source).unwrap();
        assert!(
            !tree.root().has_error(),
            "errors at {:?}",
            tree.errors().map(|n| n.byte_range()).collect::<Vec<_>>()
        );
        assert_tree(&tree);
    }
}

#[test]
fn typescript_corpus_and_full_tree_syntax() {
    let mut parser = Parser::new(Language::typescript());
    for source in [
        include_str!("../../../grammars/typescript/corpus/valid.ts"),
        "function add(a: number, b: number): number { return a + b * 2; }",
        "let values = [1, 2]; if (values[0] > 0) { values[0] = 3; }",
        "/* **/ function f() { // comment\n return 'a\\\'b'; }",
    ] {
        let tree = parser.parse(source).unwrap();
        assert!(
            !tree.root().has_error(),
            "errors at {:?}",
            tree.errors().map(|n| n.byte_range()).collect::<Vec<_>>()
        );
        assert_tree(&tree);
    }
}

#[test]
fn malformed_web_languages_report_errors() {
    for (language, sources) in [
        (
            Language::php(),
            [
                "<?php $x = ; ?>",
                "<?php function f( { ?>",
                "<?php $x = 'unterminated; ?>",
            ],
        ),
        (
            Language::typescript(),
            ["let x = ;", "function f( {", "let x = 'unterminated;"],
        ),
    ] {
        let mut parser = Parser::new(language);
        for source in sources {
            let tree = parser.parse(source).unwrap();
            assert!(tree.root().has_error(), "accepted {source}");
            assert_tree(&tree);
        }
    }
}

#[test]
fn php_native_syntax_check_does_not_execute_code() {
    let mut child = match Command::new("php")
        .args(["-n", "-l"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(child) => child,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return,
        Err(err) => panic!("failed to spawn php: {err}"),
    };
    child
        .stdin
        .take()
        .unwrap()
        .write_all(include_bytes!("../../../grammars/php/corpus/valid.php"))
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
