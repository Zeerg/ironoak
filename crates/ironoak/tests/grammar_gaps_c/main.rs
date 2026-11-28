use ironoak::{Language, Parser, PrecompiledGrammar};
use std::io::Write;
use std::process::{Command, Stdio};

#[path = "../common/mod.rs"]
mod common;

fn native_accepts(source: &str, expected: bool) {
    let mut child = Command::new("clang")
        .args(["-std=c11", "-fsyntax-only", "-x", "c", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("clang is required for syntax-only validation");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(source.as_bytes())
        .unwrap();
    assert_eq!(child.wait().unwrap().success(), expected, "{source}");
}

#[test]
fn c11_hex_float_and_wide_character_literals_have_exact_spans() {
    let source = "double value = 0x1.fp+3; int f(void) { return L'\\0'; } void g(void) { L\"hi\"; L\"hi\\U0001F600\"; }";
    native_accepts(source, true);
    let language = Language::c();
    let tree = Parser::new(language).parse(source).unwrap();
    common::assert_tree(&tree);
    assert_eq!(tree.statistics().errors, 0, "{}", tree.sexp());

    for text in ["0x1.fp+3", "L'\\0'", "L\"hi\"", "L\"hi\\U0001F600\""] {
        let start = source.find(text).unwrap() as u32;
        assert!(
            tree.nodes().iter().any(|node| {
                node.start_byte == start && node.end_byte == start + text.len() as u32
            }),
            "missing exact span for {text}: {}",
            tree.sexp()
        );
    }

    let image = PrecompiledGrammar::from_bytes(&language.to_bytes()).unwrap();
    let loaded = Parser::new(image.language()).parse(source).unwrap();
    assert_eq!(tree.nodes(), loaded.nodes());
    assert_eq!(tree.statistics(), loaded.statistics());
}

#[test]
fn hex_floats_keep_required_binary_exponent() {
    let language = Language::c();
    for source in ["double value = 0x1p2;", "double value = 0x.8P-1f;"] {
        native_accepts(source, true);
        let tree = Parser::new(language).parse(source).unwrap();
        common::assert_tree(&tree);
        assert_eq!(tree.statistics().errors, 0, "{source}: {}", tree.sexp());
    }
    for source in ["double value = 0x1.0;", "double value = 0x.p1;"] {
        native_accepts(source, false);
        let tree = Parser::new(language).parse(source).unwrap();
        common::assert_tree(&tree);
        assert_ne!(tree.statistics().errors, 0, "{source}: {}", tree.sexp());
    }
}

#[test]
fn qualified_parameter_arrays_preserve_parameter_declarations() {
    let language = Language::c();
    let source = "void a(int x[const 5]); void b(int x[static 5]); void c(int [volatile 5]); void d(int x[restrict *]); void e(int x[static const 5]) { x[3] = 1; }";
    native_accepts(source, true);
    let tree = Parser::new(language).parse(source).unwrap();
    common::assert_tree(&tree);
    assert_eq!(tree.statistics().errors, 0, "{}", tree.sexp());
    assert!(
        tree.nodes()
            .iter()
            .any(|node| { language.symbol_name(node.symbol) == Some("parameter_declaration") })
    );
    assert_eq!(
        tree.nodes()
            .iter()
            .filter(|node| language.symbol_name(node.symbol) == Some("parameter_declaration"))
            .count(),
        5,
        "{}",
        tree.sexp()
    );
}

#[test]
fn block_prototypes_tag_qualifiers_and_pragma_arguments_parse_as_nodes() {
    let language = Language::c();
    let cases = [
        (
            "int main(void) { char s = 1; int f1(char *); return f1(&s); }",
            "function_declarator",
            "f1(char *)",
        ),
        (
            "int f(int a), g(int a), a;",
            "function_declarator",
            "f(int a)",
        ),
        (
            "struct S { int x; }; enum E { A }; const enum E *a; enum E const *b; struct S const *c;",
            "type_specifier",
            "enum E const",
        ),
        (
            "struct S { enum { X } x; }; int f(void) { struct S s; return X; }",
            "enum_field_specifier",
            "enum { X }",
        ),
        (
            "void f(void) {\n#pragma push_macro(\"abort\")\n#pragma vendor option(1, x)\n}",
            "preproc_pragma",
            "#pragma push_macro(\"abort\")",
        ),
    ];
    let image = PrecompiledGrammar::from_bytes(&language.to_bytes()).unwrap();
    for (source, node_kind, expected_text) in cases {
        native_accepts(source, true);
        let tree = Parser::new(language).parse(source).unwrap();
        common::assert_tree(&tree);
        assert_eq!(tree.statistics().errors, 0, "{source}: {}", tree.sexp());
        let expected_start = source.find(expected_text).unwrap() as u32;
        assert!(
            tree.nodes().iter().any(|node| {
                language.symbol_name(node.symbol) == Some(node_kind)
                    && node.start_byte == expected_start
                    && node.end_byte == expected_start + expected_text.len() as u32
            }),
            "missing {node_kind}: {}",
            tree.sexp()
        );
        let loaded = Parser::new(image.language()).parse(source).unwrap();
        assert_eq!(tree.nodes(), loaded.nodes());
        assert_eq!(tree.statistics(), loaded.statistics());
    }

    let nested_definition = "int outer(void) { int inner(void) { return 0; } return 0; }";
    native_accepts(nested_definition, false);
    let tree = Parser::new(language).parse(nested_definition).unwrap();
    common::assert_tree(&tree);
    assert_ne!(
        tree.statistics().errors,
        0,
        "nested function definition was accepted: {}",
        tree.sexp()
    );
}

#[test]
fn typedef_cast_and_shadowing_are_unchanged() {
    let language = Language::c();
    let source =
        "typedef int T; int f(int T) { return (T) + 1; } T g(T value) { return (T)value; }";
    native_accepts(source, true);
    let tree = Parser::new(language).parse(source).unwrap();
    common::assert_tree(&tree);
    assert_eq!(tree.statistics().errors, 0, "{}", tree.sexp());
    assert_eq!(
        tree.nodes()
            .iter()
            .filter(|node| language.symbol_name(node.symbol) == Some("cast_expression"))
            .count(),
        1,
        "{}",
        tree.sexp()
    );
}

#[test]
fn unknown_pointer_type_candidates_keep_source_spans_and_reparse() {
    let language = Language::c();
    let source = "TSLanguage *(*lang_parser)(void);\nchar (*ptr_to_array)[];\n\
int main() {\n  T1 * b(T2 a);\n  c * d(5);\n  e(f * g);\n}\n";
    let tree = Parser::new(language).parse(source).unwrap();
    common::assert_tree(&tree);
    assert_eq!(tree.statistics().errors, 0, "{}", tree.sexp());
    for text in [
        "TSLanguage",
        "lang_parser",
        "ptr_to_array",
        "T1",
        "T2",
        "c * d(5)",
    ] {
        let start = source.find(text).unwrap() as u32;
        assert!(
            tree.nodes().iter().any(|node| {
                node.start_byte == start && node.end_byte == start + text.len() as u32
            }),
            "missing exact span for {text}: {}",
            tree.sexp()
        );
    }

    let image = PrecompiledGrammar::from_bytes(&language.to_bytes()).unwrap();
    let loaded = Parser::new(image.language()).parse(source).unwrap();
    assert_eq!(tree.nodes(), loaded.nodes());
    assert_eq!(tree.statistics(), loaded.statistics());

    let malformed = source.replace("T2 a", "T2 (");
    let malformed_tree = Parser::new(language).parse(&malformed).unwrap();
    common::assert_tree(&malformed_tree);
    assert_ne!(
        malformed_tree.statistics().errors,
        0,
        "{}",
        malformed_tree.sexp()
    );

    let changed = source.replace("d(5)", "d(6)");
    let start = source.find("5").unwrap() as u32;
    let mut parser = Parser::new(language);
    parser.parse(source).unwrap();
    let reparsed = parser
        .reparse(
            &changed,
            ironoak::Edit {
                start_byte: start,
                old_end_byte: start + 1,
                new_end_byte: start + 1,
            },
        )
        .unwrap();
    let fresh = Parser::new(language).parse(&changed).unwrap();
    assert_eq!(reparsed.nodes(), fresh.nodes());
    assert_eq!(reparsed.statistics(), fresh.statistics());
}
