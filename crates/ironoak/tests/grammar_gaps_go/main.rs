use ironoak::{Language, Parser, PrecompiledGrammar};
use std::io::Write;
use std::process::{Command, Stdio};

#[path = "../common/mod.rs"]
mod common;
use common::assert_tree;

#[test]
fn embedded_fields_and_resultless_function_types_follow_go_separators() {
    let language = Language::go();
    for (source, expected) in [
        (
            "package p\ntype Handler func(*Context)\ntype Config struct { Base; *Other; io.Writer; Named int }\n",
            true,
        ),
        (
            "package p\ntype Config struct {\n Base\n Name string\n}\n",
            true,
        ),
        ("package p\ntype S struct { A int /*\n*/ B int }\n", true),
        ("package p\ntype I interface { M(); io.Reader }\n", true),
        (
            "package p\nfunc f() { x := 1 /*\n*/ y := 2; _ = x; _ = y }\n",
            true,
        ),
        ("package p\nfunc f() { x := 1 + /*\n*/ 2; _ = x }\n", true),
        (
            "package p\ntype Config struct { Base Other Third }\n",
            false,
        ),
    ] {
        let mut child = Command::new("gofmt")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("gofmt is required for syntax-only validation");
        child
            .stdin
            .take()
            .unwrap()
            .write_all(source.as_bytes())
            .unwrap();
        assert_eq!(child.wait().unwrap().success(), expected, "{source}");
        let tree = Parser::new(language).parse(source).unwrap();
        assert_eq!(
            !tree.root().has_error(),
            expected,
            "{source}: {}",
            tree.sexp()
        );
        assert_tree(&tree);
    }
}

#[test]
fn generic_go_declarations_and_constraints_have_structured_nodes() {
    let source = "package p\ntype Box[T any] struct { value T }\ntype Pair[A any, B any] struct { first A; second B }\nfunc ptr[T any](v T) *T { return &v }\nfunc pair[A any, B any](a A, b B) {}\nfunc signed[T interface{ ~int | ~int64 }](v T) T { return v }\nfunc use() { var p Pair[int, string]; var b Box[int]; _ = p; _ = b; pair[int, string](1, \"x\"); _ = values[0] }\n";
    let language = Language::go();
    let mut parser = Parser::new(language);
    let tree = parser.parse(source).unwrap();
    assert!(
        !tree.root().has_error(),
        "rejected generic source: {source}; errors: {:?}",
        tree.errors()
            .map(|node| node.byte_range())
            .collect::<Vec<_>>()
    );
    assert_tree(&tree);

    for (kind, text) in [
        ("type_parameters", "[A any, B any]"),
        ("type_parameters", "[T any]"),
        ("type_constraint", "any"),
        ("type_constraint", "interface{ ~int | ~int64 }"),
        ("index_list_expression", "pair[int, string]"),
        ("generic_type", "Pair[int, string]"),
        ("generic_type", "Box[int]"),
        ("index_expression", "values[0]"),
    ] {
        let start = source.find(text).unwrap() as u32;
        let node = tree
            .nodes()
            .iter()
            .find(|node| {
                language.symbol_name(node.symbol) == Some(kind)
                    && node.start_byte == start
                    && node.end_byte == start + text.len() as u32
            })
            .unwrap_or_else(|| panic!("missing {kind} for {text:?}"));
        assert_eq!(
            &source[node.start_byte as usize..node.end_byte as usize],
            text
        );
    }

    let bytes = language.to_bytes();
    let image = PrecompiledGrammar::from_bytes(&bytes).unwrap();
    let reparsed = Parser::new(image.language()).parse(source).unwrap();
    assert!(!reparsed.root().has_error());
    assert_tree(&reparsed);
    assert_eq!(tree.nodes(), reparsed.nodes());
}

#[test]
fn nested_standalone_blocks_are_real_block_nodes() {
    let source = "package p\nfunc f() { { x := 1; _ = x } }\n";
    let language = Language::go();
    let tree = Parser::new(language).parse(source).unwrap();
    assert!(!tree.root().has_error());
    assert_tree(&tree);
    let text = "{ x := 1; _ = x }";
    let start = source.find(text).unwrap() as u32;
    let block = tree
        .nodes()
        .iter()
        .find(|node| language.symbol_name(node.symbol) == Some("block") && node.start_byte == start)
        .expect("missing nested block node");
    assert_eq!(
        &source[block.start_byte as usize..block.end_byte as usize],
        text
    );
}

#[test]
fn labeled_loops_and_transfers_have_structured_nodes() {
    let source = "package p\nfunc f() { outer: for { if true { break outer } }; again: for { continue again } }\n";
    let language = Language::go();
    let tree = Parser::new(language).parse(source).unwrap();
    assert!(
        !tree.root().has_error(),
        "rejected labeled source: {source}"
    );
    assert_tree(&tree);

    for (kind, text) in [
        (
            "labeled_statement",
            "outer: for { if true { break outer } }",
        ),
        ("break_statement", "break outer"),
        ("labeled_statement", "again: for { continue again }"),
        ("continue_statement", "continue again"),
    ] {
        let start = source.find(text).unwrap() as u32;
        let node = tree
            .nodes()
            .iter()
            .find(|node| {
                language.symbol_name(node.symbol) == Some(kind)
                    && node.start_byte == start
                    && node.end_byte == start + text.len() as u32
            })
            .unwrap_or_else(|| panic!("missing {kind} node for {text:?}"));
        assert_eq!(
            &source[node.start_byte as usize..node.end_byte as usize],
            text
        );
    }
}

#[test]
fn confirmed_framework_go_forms_have_real_nodes_and_spans() {
    let source = "package p\ntype Record struct { *Bar; io.Writer }\nfunc named() (value any, exists bool) { return nil, false }\nfunc update(c *Context) { c.Request, _ = makeRequest() }\nfunc updatePlain() { f, err = filesystem.Open(file) }\nfunc swap(r []rune) { r[0], r[1] = r[1], r[0] }\nfunc cast() { _ = []time.Time(nil) }\nfunc headers() { _ = map[string][]string{http.MethodGet: {\"GET\"}}; _ = url.Values{\"form\": {\"value\"}} }\nfunc receive(ch <-chan error) { select { case err := <-ch: _ = err; default: } }\nfunc jump() { goto Done; Done: return }\nfunc transfer(x int) { switch x { case 1: fallthrough; default: return } }\n";
    let language = Language::go();
    let tree = Parser::new(language).parse(source).unwrap();
    assert!(
        !tree.root().has_error(),
        "rejected confirmed Go forms: {source}"
    );
    assert_tree(&tree);

    for (kind, text) in [
        ("field_declaration", "*Bar"),
        ("field_declaration", "io.Writer"),
        ("return_type_list", "value any, exists bool"),
        ("assignment_statement", "c.Request, _ = makeRequest()"),
        ("assignment_statement", "f, err = filesystem.Open(file)"),
        ("assignment_statement", "r[0], r[1] = r[1], r[0]"),
        ("literal_element", "http.MethodGet: {\"GET\"}"),
        ("communication_clause", "case err := <-ch: _ = err;"),
        ("goto_statement", "goto Done"),
        ("fallthrough_statement", "fallthrough"),
    ] {
        let start = source.find(text).unwrap() as u32;
        let node = tree
            .nodes()
            .iter()
            .find(|node| {
                language.symbol_name(node.symbol) == Some(kind)
                    && node.start_byte == start
                    && node.end_byte == start + text.len() as u32
            })
            .unwrap_or_else(|| panic!("missing {kind} node for {text:?}"));
        assert_eq!(
            &source[node.start_byte as usize..node.end_byte as usize],
            text
        );
    }
}

#[test]
fn malformed_generics_reject_and_named_composite_methods_parse() {
    let language = Language::go();
    for source in [
        "package p\nfunc f[T](x T) {}\n",
        "package p\ntype Box[T any,,] struct{}\n",
        "package p\ntype Pair[A any,, B any] struct{}\n",
        "package p\ntype Box[T any struct{}\n",
        "package p\nfunc f[T any](x T) {}\nfunc g() { _ = f[1, 2]() }\n",
    ] {
        let tree = Parser::new(language).parse(source).unwrap();
        assert!(
            tree.root().has_error(),
            "accepted malformed source: {source}"
        );
        assert_tree(&tree);
    }
    let source = "package p\nfunc use() { _ = jsonBinding{}.BindBody(ctx, body); _ = pkg.yamlBinding{}.BindBody(ctx, body) }\n";
    let tree = Parser::new(language).parse(source).unwrap();
    assert!(!tree.root().has_error(), "rejected source: {}", tree.sexp());
    assert_tree(&tree);
    for text in [
        "jsonBinding{}.BindBody(ctx, body)",
        "pkg.yamlBinding{}.BindBody(ctx, body)",
    ] {
        let start = source.find(text).unwrap() as u32;
        let call = tree
            .nodes()
            .iter()
            .find(|node| {
                language.symbol_name(node.symbol) == Some("call_expression")
                    && node.start_byte == start
                    && node.end_byte == start + text.len() as u32
            })
            .expect("missing named composite method call");
        assert_eq!(
            &source[call.start_byte as usize..call.end_byte as usize],
            text
        );
    }
}
