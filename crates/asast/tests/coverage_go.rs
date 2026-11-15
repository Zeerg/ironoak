use asast::{Edit, Language, Parser};
use std::{
    io::Write,
    process::{Command, Stdio},
};

mod common;
use common::assert_tree;

#[test]
fn practical_go_syntax_matches_gofmt() {
    let forms = [
        "func f() {}",
        "var x int",
        "const x = 1",
        "type T int",
        "type S struct { x int }",
        "type I interface { M() error }",
        "type I interface { Close(); io.Reader; }",
        "import \"fmt\"",
        "func f(x int) int { return x }",
        "func f(int) {}",
        "func f(x ...int) {}",
        "func f() { x := 1; x++ }",
        "func f() { x += 1 }",
        "func f() { _ = 1 + 2*3 }",
        "func f() { _ = true && false || true }",
        "func f() { _ = 1 << 2 }",
        "func f() { _ = ^1 | 2 }",
        "func f() { _ = 1.25e-2 }",
        "func f() { _ = 0xff }",
        "func f() { _ = 0b1010 }",
        "func f() { _ = 'x' }",
        "func f() { _ = '\\n' }",
        "func f() { _ = `raw` }",
        "func f() { _ = []int{} }",
        "func f() { _ = [2]int{1, 2} }",
        "func f() { _ = map[string]int{\"a\": 1} }",
        "func f() { _ = struct{ x int }{x: 1} }",
        "func f() { _ = make([]int, 2) }",
        "func f() { _ = new(int) }",
        "func f() { _ = <-ch }",
        "func f() { ch <- 1 }",
        "func f() { _ = a[1:2] }",
        "func f() { _ = a[:2] }",
        "func f() { _ = a[1:] }",
        "func f() { _ = a[:] }",
        "func f() { _ = x.(int) }",
        "func f() { if x := 1; x > 0 {} }",
        "func f() { for i := 0; i < 3; i++ {} }",
        "func f() { for range xs {} }",
        "func f() { switch x := 1; x { case 1: break; default: } }",
        "func f() { select { case ch <- 1: default: } }",
        "func f() { defer f(); go f() }",
        "func f(x interface{}) { switch v := x.(type) { case int: _ = v; default: } }",
        "func f(x interface{}) { switch x.(type) { case string: } }",
        "func f(x interface{}) { switch x.(type) { case *types.Func, *types.Var: case nil: } }",
        "func f() { if _, err = g(); err != nil {} }",
        "func f() { _, err = g() }",
        "func f() { if x, y = g(); x != y {} }",
        "func f(r []rune) { r[0], r[1] = r[1], r[0] }",
        "func f() { defer func() { f() }() }",
        "func f() { var (x int; y = 2); const (a = 1; b = 2); type (T int) }",
        "func f() { _ = map[int][]string{} }",
        "func f() (int, error) { return 1, nil }",
        "type A struct{}; func (*A) f(); type B int; func (B) f(); func external();",
        "func f() { _ = []rune(\"text\") }",
        "func f() { for i, j := 0, 3; i < j; i, j = i+1, j-1 { _ = i } }",
        "func f() { for _, c := range []struct{ in, want string }{{\"Hello\", \"world\"},} { _ = c } }",
        "var images = map[string]*Image{\"go\": {\"Gopher\", \"url\"}, \"google\": {\"Logo\", \"url\"}}",
        "func f() { conf := types.Config{Importer: importer.Default()}; info := &types.Info{Defs: make(map[*ast.Ident]types.Object)} }",
        "func f() { h := &IndentHandler{out: out, mu: &sync.Mutex{}} }",
        "func f() { x := T{}; if y := (T{}); y.ok {} }",
    ];
    let lang = Language::go();
    for form in forms {
        let source = format!("package p\n{form}\n");
        let tree = Parser::new(lang).parse(&source).unwrap();
        assert!(
            !tree.root().has_error(),
            "rejected {form:?}: {:?}",
            tree.errors().map(|n| n.byte_range()).collect::<Vec<_>>()
        );
        assert_tree(&tree);
        gofmt_accepts(&source, true);
    }
    for ty in ["int", "string", "bool", "[]byte", "map[string]int"] {
        let source = format!("package p\nfunc identity(x {ty}) {ty} {{ return x }}\n");
        let tree = Parser::new(lang).parse(&source).unwrap();
        assert!(
            !tree.root().has_error(),
            "rejected generated type {ty}: {:?}",
            tree.errors().map(|n| n.byte_range()).collect::<Vec<_>>()
        );
        assert_tree(&tree);
        gofmt_accepts(&source, true);
    }
}

#[test]
fn go_remaining_corpus_forms_have_exact_spans() {
    let language = Language::go();
    let cases = [
        (
            "package p\nfunc f() { _ = (*types.Package).Name }\n",
            [("selector_expression", "(*types.Package).Name"), ("", "")],
        ),
        (
            "package p\nfunc f() { <-sleep }\n",
            [
                ("expression_statement", "<-sleep"),
                ("unary_expression", "<-sleep"),
            ],
        ),
        (
            "package p\nfunc f(bufp *bytes.Buffer, buf []byte) { *bufp = buf }\n",
            [
                ("assignment_statement", "*bufp = buf"),
                ("unary_expression", "*bufp"),
            ],
        ),
    ];
    for (source, expected_nodes) in cases {
        let tree = Parser::new(language).parse(source).unwrap();
        assert!(!tree.root().has_error(), "rejected {source:?}");
        assert_tree(&tree);
        gofmt_accepts(source, true);
        for (kind, text) in expected_nodes {
            if kind.is_empty() {
                continue;
            }
            let start = source.find(text).unwrap() as u32;
            let node = tree
                .nodes()
                .iter()
                .find(|node| {
                    language.symbol_name(node.symbol) == Some(kind) && node.start_byte == start
                })
                .unwrap_or_else(|| panic!("missing exact {kind} node for {text:?}"));
            assert_eq!(
                &source[node.start_byte as usize..node.end_byte as usize],
                text
            );
        }
    }
}

#[test]
fn standalone_nested_blocks_match_gofmt_and_tree_spans() {
    let source = "package p\nfunc f() { { x := 1; _ = x } }\n";
    let language = Language::go();
    let tree = Parser::new(language).parse(source).unwrap();
    assert!(!tree.root().has_error(), "rejected {source:?}");
    assert_tree(&tree);
    gofmt_accepts(source, true);
    let text = "{ x := 1; _ = x }";
    let start = source.find(text).unwrap() as u32;
    let node = tree
        .nodes()
        .iter()
        .find(|node| language.symbol_name(node.symbol) == Some("block") && node.start_byte == start)
        .expect("missing nested block node");
    assert_eq!(
        &source[node.start_byte as usize..node.end_byte as usize],
        text
    );
}

#[test]
fn malformed_go_syntax_is_rejected() {
    let forms = [
        "func f( {}",
        "func f() { x := }",
        "func f() { return ( }",
        "var = 1",
        "func f() { if {} }",
        "func f() { for i := 0; i++ {} }",
        "func f() { switch { case: } }",
        "func f() { if x := T{}; x.ok {} }",
        "func f() { if T{} {} }",
        "func f() { select { case: } }",
        "func f() { _ = a[1:2:3:4] }",
        "func f() { _ = x.() }",
        "func f() { _ = 'ab' }",
        "func f() { _ = \"unterminated }",
        "func f() { x := 1; x + }",
        "func f() { defer 1 }",
        "func f() { go 1 }",
        "type T struct { x int",
        "func f() { _ = (1 }",
        "import (\"fmt\"",
        "func f() { _ = 0x }",
        "func f() { x := 1; ) }",
        "type (T)",
        "func f() { return 1, }",
        "func f() { x := ; }",
        "func f() { _ = f(,1) }",
        "package",
    ];
    let lang = Language::go();
    for form in forms {
        let source = format!("package p\n{form}\n");
        let tree = Parser::new(lang).parse(&source).unwrap();
        assert!(tree.root().has_error(), "accepted {form:?}");
        assert_tree(&tree);
        gofmt_accepts(&source, false);
    }
}

#[test]
fn type_switch_cases_require_types() {
    let source = "package p\nfunc f(x interface{}) { switch x.(type) { case *types.Func, *types.Var:case nil: default: } }\n";
    let language = Language::go();
    let tree = Parser::new(language).parse(source).unwrap();
    assert!(!tree.root().has_error(), "rejected {source:?}");
    assert_tree(&tree);
    gofmt_accepts(source, true);
    for (kind, text) in [
        ("type_switch_guard", "x.(type)"),
        ("type_switch_clause", "case *types.Func, *types.Var:"),
    ] {
        let start = source.find(text).unwrap() as u32;
        let node = tree
            .nodes()
            .iter()
            .find(|node| {
                language.symbol_name(node.symbol) == Some(kind) && node.start_byte == start
            })
            .unwrap_or_else(|| panic!("missing exact {kind} node for {text:?}"));
        assert_eq!(
            &source[node.start_byte as usize..node.end_byte as usize],
            text
        );
    }

    let source = "package p\nfunc f(x interface{}) { switch x.(type) { case 1: } }\n";
    let tree = Parser::new(language).parse(source).unwrap();
    assert!(tree.root().has_error(), "accepted integer type-switch case");
    assert_tree(&tree);
}

#[test]
fn newline_semicolons_match_gofmt() {
    let valid = [
        "package p\nvar (\n\tx int\n\ty = 2\n)\nfunc f() {\n\tx := 1\n\ty := 2\n\t_ = x + y\n\treturn\n}\n",
        "package p\nfunc f() {\n\t_ = 1 +\n\t\t2\n}\n",
        "package p\nfunc f() {\n\tx := 1 // line comment\n\t_ = x\n}\n",
        "package p\nvar (\n\tx int\n)\nfunc f() {}\n",
        "package p\nfunc f() {\n\treturn\n\tf()\n}\n",
        "package p\nfunc f() {\n\tswitch 1 {\n\tcase 1:\n\t\tbreak\n\tdefault:\n\t}\n}\n",
        "package p\nfunc f() { ; }\n",
    ];
    let lang = Language::go();
    for source in valid {
        let tree = Parser::new(lang).parse(source).unwrap();
        assert!(
            !tree.root().has_error(),
            "rejected {source:?}: {:?}",
            tree.errors().map(|n| n.byte_range()).collect::<Vec<_>>()
        );
        assert_tree(&tree);
        gofmt_accepts(source, true);
    }

    let invalid = [
        "package p func f() {}\n",
        "package p\nfunc f() { x := 1 y := 2 }\n",
        "package p\nvar (x int y int)\n",
    ];
    for source in invalid {
        let tree = Parser::new(lang).parse(source).unwrap();
        assert!(tree.root().has_error(), "accepted {source:?}");
        assert_tree(&tree);
        gofmt_accepts(source, false);
    }

    let source = "package p\nfunc f() {\n\tx := 1\n\t_ = x\n}\n";
    let tree = Parser::new(lang).parse(source).unwrap();
    let newline_semicolons = tree
        .nodes()
        .iter()
        .filter(|node| lang.symbol_name(node.symbol) == Some("newline_semicolon"))
        .map(|node| {
            let text = &source[node.start_byte as usize..node.end_byte as usize];
            (node.start_byte, node.end_byte, text)
        })
        .collect::<Vec<_>>();
    assert_eq!(newline_semicolons.len(), 4);
    assert!(newline_semicolons.iter().all(|(_, _, text)| *text == "\n"));

    for replacement in [" // line comment\n", "\n\n"] {
        let offset = source.find("x := 1\n").unwrap() + "x := 1".len();
        let changed = source.replacen("x := 1\n", &format!("x := 1{replacement}"), 1);
        let edit = Edit {
            start_byte: offset as u32,
            old_end_byte: offset as u32 + 1,
            new_end_byte: (offset + replacement.len()) as u32,
        };
        let mut parser = Parser::new(lang);
        parser.parse(source).unwrap();
        let incremental = parser.reparse(&changed, edit).unwrap();
        let fresh = Parser::new(lang).parse(&changed).unwrap();
        assert_eq!(incremental.nodes(), fresh.nodes());
        assert_tree(&incremental);
    }

    let commented = "package p\nfunc f() {\n\tx := 1 // note\n\t_ = x\n}\n";
    let start = commented.find("// note").unwrap();
    let end = commented.find("\n\t_ = x").unwrap() + 1;
    for offset in start..end {
        let changed = format!("{}{}", &commented[..offset], &commented[offset + 1..]);
        let edit = Edit {
            start_byte: offset as u32,
            old_end_byte: offset as u32 + 1,
            new_end_byte: offset as u32,
        };
        let mut parser = Parser::new(lang);
        parser.parse(commented).unwrap();
        let incremental = parser.reparse(&changed, edit).unwrap();
        let fresh = Parser::new(lang).parse(&changed).unwrap();
        assert_eq!(incremental.nodes(), fresh.nodes(), "edit at byte {offset}");
        assert_tree(&incremental);
    }
}

#[test]
fn named_nodes_and_incremental_parse_match_fresh_tree() {
    let source = "package p\nfunc f() int { x := pkg.T{Field: 1}; return 1 + 2*3 }\n";
    let language = Language::go();
    let mut parser = Parser::new(language);
    let tree = parser.parse(source).unwrap();
    for (kind, text) in [
        (
            "function_declaration",
            "func f() int { x := pkg.T{Field: 1}; return 1 + 2*3 }",
        ),
        ("named_composite_literal", "pkg.T{Field: 1}"),
    ] {
        let node = tree
            .nodes()
            .iter()
            .find(|n| language.symbol_name(n.symbol) == Some(kind))
            .unwrap();
        assert_eq!(
            &source[node.start_byte as usize..node.end_byte as usize],
            text
        );
    }
    let changed = source.replace("return 1", "return 10");
    let offset = source.find("return 1").unwrap() + "return ".len();
    let incremental = parser
        .reparse(
            &changed,
            Edit {
                start_byte: offset as u32,
                old_end_byte: offset as u32 + 1,
                new_end_byte: offset as u32 + 2,
            },
        )
        .unwrap();
    let fresh = Parser::new(language).parse(&changed).unwrap();
    assert_eq!(incremental.nodes(), fresh.nodes());
    assert_tree(&incremental);
}

#[test]
fn go_binary_operator_precedence_has_expected_grouping() {
    let language = Language::go();
    for (expr, additive, multiplicative) in [
        (
            "a+b^c*d",
            &["a", "a+b", "a+b^c*d"][..],
            &["a", "b", "c", "c*d"][..],
        ),
        ("a&^b+c", &["a&^b", "a&^b+c"][..], &["a", "a&^b", "c"][..]),
    ] {
        let source = format!("package p\nfunc f() {{ _ = {expr} }}\n");
        let tree = Parser::new(language).parse(&source).unwrap();
        assert!(
            !tree.root().has_error(),
            "rejected {expr}: {:?}",
            tree.errors().map(|n| n.byte_range()).collect::<Vec<_>>()
        );
        assert_tree(&tree);
        let texts = |kind| {
            let mut spans = tree
                .nodes()
                .iter()
                .filter(|node| language.symbol_name(node.symbol) == Some(kind))
                .map(|node| &source[node.start_byte as usize..node.end_byte as usize])
                .collect::<Vec<_>>();
            spans.sort_unstable();
            spans
        };
        let mut want_additive = additive.to_vec();
        want_additive.sort_unstable();
        let mut want_multiplicative = multiplicative.to_vec();
        want_multiplicative.sort_unstable();
        assert_eq!(
            texts("additive_expression"),
            want_additive,
            "wrong additive grouping for {expr}"
        );
        assert_eq!(
            texts("multiplicative_expression"),
            want_multiplicative,
            "wrong multiplicative grouping for {expr}"
        );
        gofmt_accepts(&source, true);
    }
}

fn gofmt_accepts(source: &str, expected: bool) {
    let mut child = Command::new("gofmt")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(source.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert_eq!(
        output.status.success(),
        expected,
        "gofmt disagreed for {source:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}
