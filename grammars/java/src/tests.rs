use ironoak::{Edit, Language, Parser};

use crate::build;

fn parser() -> Parser<'static> {
    let owned = Box::leak(Box::new(build()));
    Parser::new(Language::from_grammar(owned).unwrap())
}

#[test]
fn declarations_control_flow_and_expressions_keep_real_nodes() {
    let source = "package demo.core;\nimport java.util.List;\npublic class Box<T> { private int size = 1 + 2 * 3; public T get(int i) { while (true) return values; } T[] values; }";
    let tree = parser().parse(source).unwrap();
    assert!(!tree.root().has_error(), "{}", tree.sexp());
    let sexp = tree.sexp();
    for kind in [
        "compilation_unit",
        "class_declaration",
        "field_declaration",
        "method_declaration",
        "block",
        "while",
        "additive_expression",
        "multiplicative_expression",
    ] {
        assert!(sexp.contains(kind), "missing {kind}: {sexp}");
    }
    for node in tree.nodes() {
        assert!(node.start_byte <= node.end_byte);
        assert!(node.end_byte as usize <= source.len());
    }
}

#[test]
fn lambdas_annotations_and_generic_types_parse() {
    let source = "@Deprecated public interface Mapper<T> { T map(T value); } @interface Tag {} class Use { void run() { Mapper<String> m = x -> x; } }";
    let tree = parser().parse(source).unwrap();
    assert!(!tree.root().has_error(), "{}", tree.sexp());
    assert!(tree.sexp().contains("annotation_type_declaration"));
    let image = Language::from_grammar(&build()).unwrap().to_bytes();
    let restored = ironoak::PrecompiledGrammar::from_bytes(&image).unwrap();
    let restored_tree = Parser::new(restored.language()).parse(source).unwrap();
    assert_eq!(tree.nodes(), restored_tree.nodes());
}

#[test]
fn malformed_annotation_type_declarations_are_rejected() {
    for source in [
        "@interface {}",
        "@interface Tag { void value( }",
        "class X { @interface {} }",
    ] {
        let tree = parser().parse(source).unwrap();
        assert!(
            tree.root().has_error(),
            "accepted {source}: {}",
            tree.sexp()
        );
    }
}

#[test]
fn bounded_wildcards_keep_type_arguments_and_expression_precedence() {
    let source = "class Bounds { Class<?> any; Class<? extends TestCase> upper; Map<String, ? super Number> lower; int value = 1 + 2 * 3; }";
    let tree = parser().parse(source).unwrap();
    assert!(!tree.root().has_error(), "{}", tree.sexp());
    let sexp = tree.sexp();
    assert!(sexp.contains("type_argument"), "{}", sexp);
    assert!(sexp.contains("type_argument_list"), "{}", sexp);
    assert!(sexp.contains("additive_expression"), "{}", sexp);
    assert!(sexp.contains("multiplicative_expression"), "{}", sexp);
    let nodes = tree.nodes();
    for node in nodes {
        assert!(node.start_byte <= node.end_byte);
        assert!(node.end_byte as usize <= source.len());
    }
    assert!(nodes.iter().any(|node| {
        node.end_byte as usize - node.start_byte as usize == "Class<? extends TestCase>".len()
    }));

    for source in [
        "class X { Class<? extends> value; }",
        "class X { Class<? super> value; }",
        "class X { Class<? extends TestCase,> value; }",
    ] {
        let tree = parser().parse(source).unwrap();
        assert!(
            tree.root().has_error(),
            "accepted {source}: {}",
            tree.sexp()
        );
    }
}

#[test]
fn explicit_constructor_invocations_keep_argument_nodes() {
    let source = "class Calls { Calls() { super(test); } Calls(int value) { this(value); } }";
    let tree = parser().parse(source).unwrap();
    assert!(!tree.root().has_error(), "{}", tree.sexp());
    let sexp = tree.sexp();
    assert!(sexp.contains("argument_list"), "{}", sexp);
    assert!(sexp.contains("postfix_expression"), "{}", sexp);
    assert!(sexp.contains("qualified_name"), "{}", sexp);

    for source in [
        "class X { X() { super(,); } }",
        "class X { X() { this(1,); } }",
    ] {
        let tree = parser().parse(source).unwrap();
        assert!(
            tree.root().has_error(),
            "accepted {source}: {}",
            tree.sexp()
        );
    }
}

#[test]
fn void_methods_with_throws_keep_parameter_and_body_nodes() {
    let source = "class DeclaresThrows { void first() throws IOException {} void second(int value) throws IOException, IllegalStateException { int result = value + 1; } }";
    let tree = parser().parse(source).unwrap();
    assert!(!tree.root().has_error(), "{}", tree.sexp());
    let sexp = tree.sexp();
    for kind in [
        "method_declaration",
        "parameters",
        "throws_list",
        "qualified_name",
        "block",
        "additive_expression",
    ] {
        assert!(sexp.contains(kind), "missing {kind}: {sexp}");
    }
    for node in tree.nodes() {
        assert!(node.start_byte <= node.end_byte);
        assert!(node.end_byte as usize <= source.len());
    }

    for source in [
        "class X { void f() throws {} }",
        "class X { void f() throws IOException, {} }",
    ] {
        let tree = parser().parse(source).unwrap();
        assert!(
            tree.root().has_error(),
            "accepted {source}: {}",
            tree.sexp()
        );
    }
}

#[test]
fn rejects_incomplete_declarations_and_reparses_expression_edits() {
    let mut parser = parser();
    for source in [
        "class {",
        "class Broken { void f( { }",
        "package x",
        "class X { int value = ; }",
    ] {
        let tree = parser.parse(source).unwrap();
        assert!(
            tree.root().has_error(),
            "accepted {source}: {}",
            tree.sexp()
        );
    }
    let source = "class X { int value = 1; }";
    let tree = parser.parse(source).unwrap();
    assert!(!tree.root().has_error(), "{}", tree.sexp());
    let changed = "class X { int value = 3; }";
    let edit = Edit {
        start_byte: 22,
        old_end_byte: 23,
        new_end_byte: 23,
    };
    let incremental = parser.reparse(changed, edit).unwrap();
    let fresh = Parser::new(Language::from_grammar(Box::leak(Box::new(build()))).unwrap())
        .parse(changed)
        .unwrap();
    assert_eq!(incremental.nodes(), fresh.nodes());
}

#[test]
fn statements_and_unnamed_methods_parse_at_program_root() {
    for source in [
        "null;",
        "value = 1;",
        "if (x) y;",
        "true;",
        "false;",
        "1 + 2;",
        "42;",
        "String.class;",
    ] {
        let tree = parser().parse(source).unwrap();
        assert!(
            !tree.root().has_error(),
            "rejected {source}: {}",
            tree.sexp()
        );
    }

    for source in ["if (true)", "value = ;"] {
        let tree = parser().parse(source).unwrap();
        assert!(
            tree.root().has_error(),
            "accepted {source}: {}",
            tree.sexp()
        );
    }

    let source = "void main() {}";
    let tree = parser().parse(source).unwrap();
    assert!(!tree.root().has_error(), "{}", tree.sexp());
    assert!(tree.sexp().contains("method_declaration"));
}

#[test]
fn comments_and_numeric_literal_families_keep_source_spans() {
    let source = "// line comment\n/* block comment */ class Literals { long hex = 0xFFL; int binary = 0b1010; double scaled = 1.25e-3; char newline = '\\n'; String text = \"ok\"; }";
    let tree = parser().parse(source).unwrap();
    assert!(!tree.root().has_error(), "{}", tree.sexp());
    assert!(tree.sexp().contains("number_literal"));
    for node in tree.nodes() {
        assert!(node.start_byte <= node.end_byte);
        assert!(node.end_byte as usize <= source.len());
    }
}

#[test]
fn junit_annotation_array_values_and_defaults_keep_full_trees() {
    let sources = [
        include_str!(
            "../../../dataset/java/upstream/junit4/src/main/java/org/junit/experimental/theories/DataPoint.java"
        ),
        include_str!(
            "../../../dataset/java/upstream/junit4/src/main/java/org/junit/experimental/theories/DataPoints.java"
        ),
    ];
    let expected_lengths = [2116, 2556];
    let image = Language::from_grammar(&build()).unwrap().to_bytes();
    let restored = ironoak::PrecompiledGrammar::from_bytes(&image).unwrap();
    let mut parser = parser();
    for (source, expected_len) in sources.into_iter().zip(expected_lengths) {
        assert_eq!(source.len(), expected_len);
        let tree = parser.parse(source).unwrap();
        assert!(!tree.root().has_error(), "{}", tree.sexp());
        assert_eq!(tree.source(), source);
        assert_eq!(tree.root().byte_range(), 0..source.len());
        let nodes = tree.nodes();
        assert!(nodes.iter().any(|node| node.start_byte == 0));
        assert_eq!(
            nodes.iter().map(|node| node.end_byte as usize).max(),
            Some(source.len())
        );
        for node in nodes {
            assert!(node.start_byte <= node.end_byte);
            assert!(node.end_byte as usize <= source.len());
            assert!(source.is_char_boundary(node.start_byte as usize));
            assert!(source.is_char_boundary(node.end_byte as usize));
        }
        let sexp = tree.sexp();
        for kind in [
            "annotation_array_values",
            "annotation_element",
            "type_argument_list",
        ] {
            assert!(sexp.contains(kind), "missing {kind}: {sexp}");
        }
        let target = source.find("@Target(").unwrap() + "@Target".len();
        let target_end = source[target..].find(')').unwrap() + target + 1;
        let target_node = tree
            .root()
            .named_descendant_for_byte_range(target, target_end);
        assert_eq!(target_node.kind(), "annotation_arguments");
        assert_eq!(target_node.text(), &source.as_bytes()[target..target_end]);

        let values_start = source.find("FIELD, METHOD").unwrap();
        let values_end = values_start + "FIELD, METHOD".len();
        let values_node = target_node
            .named_children()
            .find(|node| node.kind() == "annotation_array_values")
            .unwrap();
        assert_eq!(values_node.kind(), "annotation_array_values");
        assert_eq!(values_node.byte_range(), values_start..values_end);
        assert_eq!(values_node.text(), b"FIELD, METHOD");

        for declaration in [
            "String[] value() default {};",
            "Class<? extends Throwable>[] ignoredExceptions() default {};",
        ] {
            let start = source.find(declaration).unwrap();
            let end = start + declaration.len();
            let node = tree.root().named_descendant_for_byte_range(start, end);
            assert_eq!(node.kind(), "annotation_element");
            assert_eq!(node.text(), declaration.as_bytes());
        }

        let restored_tree = Parser::new(restored.language()).parse(source).unwrap();
        assert_eq!(nodes, restored_tree.nodes());

        let declaration = "String[] value() default {};";
        let name_start = source.find(declaration).unwrap() + "String[] ".len();
        let changed = source.replacen(
            "String[] value() default {};",
            "String[] label() default {};",
            1,
        );
        let edit = Edit {
            start_byte: name_start as u32,
            old_end_byte: (name_start + "value".len()) as u32,
            new_end_byte: (name_start + "label".len()) as u32,
        };
        let reparsed = parser.reparse(&changed, edit).unwrap();
        let mut fresh_parser =
            Parser::new(Language::from_grammar(Box::leak(Box::new(build()))).unwrap());
        let fresh = fresh_parser.parse(&changed).unwrap();
        assert_eq!(reparsed.nodes(), fresh.nodes());
    }
}

#[test]
fn annotation_array_values_accept_elements_but_reject_malformed_defaults() {
    for source in [
        "@A({}) class X {}",
        "@A({ONE, TWO}) class X {}",
        "@A({ONE,}) class X {}",
        "@Tag({FIELD, METHOD,}) class X {}",
        "@interface X { String[] value() default {}; Class<? extends Throwable>[] ignored() default {}; }",
        "@interface X { int[] value() default {1,}; }",
    ] {
        let tree = parser().parse(source).unwrap();
        assert!(!tree.root().has_error(), "{}", tree.sexp());
    }
    for source in [
        "@interface X { String[] value() default {,}; }",
        "@Tag({,FIELD}) class X {}",
        "@interface Tag { int[] value() default {,1}; }",
        "class X { String value() default {}; }",
        "class X { int value() default 1; }",
        "@interface X { String value(String argument); }",
    ] {
        let tree = parser().parse(source).unwrap();
        assert!(
            tree.root().has_error(),
            "accepted {source}: {}",
            tree.sexp()
        );
    }
}
