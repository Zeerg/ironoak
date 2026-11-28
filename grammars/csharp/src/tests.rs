use ironoak::{Language, Parser};

use crate::owned_grammar;

fn parser() -> Parser<'static> {
    // The grammar tables use OnceLock storage and remain live for this test process.
    let language = Language::from_grammar(owned_grammar()).expect("valid grammar");
    Parser::new(language)
}

#[test]
fn dapper_handlers_source_parses_with_exact_source() {
    let source =
        include_str!("../../../dataset/csharp/upstream/dapper/Dapper.EntityFramework/Handlers.cs");
    let mut parser = parser();
    let tree = parser.parse(source).expect("parse Dapper source");
    assert!(
        !tree.root().has_error(),
        "{} root children: {:?}",
        tree.sexp(),
        tree.root()
            .children()
            .map(|node| (node.kind(), node.byte_range()))
            .collect::<Vec<_>>()
    );
    assert_eq!(tree.source(), source);
    assert_eq!(tree.root().text(), source.as_bytes());
    assert!(tree.sexp().contains("namespace_declaration"));
    assert!(tree.sexp().contains("method_declaration"));
    assert!(tree.sexp().contains("expression_statement"));

    let method_signature = "public static void Register()";
    let start = source.find(method_signature).expect("Register method span");
    let end = start
        + source[start..]
            .find("        }")
            .expect("Register method end")
        + "        }".len();
    let method = tree.root().descendant_for_byte_range(start, end);
    assert_eq!(method.kind(), "method_declaration");
    assert_eq!(method.byte_range(), start..end);
    assert_eq!(&source.as_bytes()[start..end], method.text());
    assert!(method.text().starts_with(method_signature.as_bytes()));
    assert!(
        method
            .text()
            .windows(b"DbGeometryHandler.Default".len())
            .any(|window| window == b"DbGeometryHandler.Default")
    );

    let malformed = "class C { public void F( { } }";
    let tree = parser
        .parse(malformed)
        .expect("error recovery returns a tree");
    assert!(tree.root().has_error(), "{}", tree.sexp());
    assert_eq!(tree.source(), malformed);
    assert_eq!(tree.root().text(), malformed.as_bytes());
}

#[test]
fn declarations_and_expression_bodies_keep_exact_source() {
    let source = "using System;\nnamespace Demo { [Marker(1)] public class Counter { int value = 1; public Counter(int start) { value = start; } public event Action Changed; public int Current { get; set; } public int Add(int n) { value = value + n; return value; } public int Compare(int n) { int result = n; if (n > value) return result; else return value; } } }";
    let mut parser = parser();
    let tree = parser.parse(source).expect("parse source");
    assert!(!tree.root().has_error(), "{}", tree.sexp());
    assert_eq!(tree.source(), source);
    assert!(tree.sexp().contains("method_declaration"));
    assert!(tree.sexp().contains("local_declaration"));
    assert!(tree.sexp().contains("additive_expression"));
    let method_source = "public int Add(int n) { value = value + n; return value; }";
    let start = source.find(method_source).expect("method source span");
    let method = tree
        .root()
        .descendant_for_byte_range(start, start + method_source.len());
    assert_eq!(method.kind(), "method_declaration");
    assert_eq!(method.byte_range(), start..start + method_source.len());
    assert_eq!(method.text(), method_source.as_bytes());
    let constructor_source = "public Counter(int start) { value = start; }";
    let start = source
        .find(constructor_source)
        .expect("constructor source span");
    let constructor = tree
        .root()
        .descendant_for_byte_range(start, start + constructor_source.len());
    assert_eq!(constructor.kind(), "constructor_declaration");
    assert_eq!(
        constructor.byte_range(),
        start..start + constructor_source.len()
    );
    assert_eq!(constructor.text(), constructor_source.as_bytes());
    assert_eq!(tree.root().text(), source.as_bytes());
}

#[test]
fn malformed_parameter_list_is_not_accepted_as_a_clean_tree() {
    let source = "class C { int F(int x { return x; } }";
    let mut parser = parser();
    let tree = parser.parse(source).expect("error recovery returns a tree");
    assert!(tree.root().has_error(), "{}", tree.sexp());
    assert_eq!(tree.source(), source);
}

#[test]
fn generic_base_types_keep_structure_and_source_span() {
    let source = "namespace Demo { class Base<T> {} class Derived : Base<T>, IWorker {} }";
    let mut parser = parser();
    let tree = parser.parse(source).expect("parse source");
    assert!(!tree.root().has_error(), "{}", tree.sexp());
    assert!(
        tree.sexp().contains("base_type_arguments"),
        "{}",
        tree.sexp()
    );

    let base_source = "Base<T>";
    let start = source.rfind(base_source).expect("generic base span");
    let base = tree
        .root()
        .descendant_for_byte_range(start, start + base_source.len());
    assert_eq!(base.kind(), "base_type");
    assert_eq!(base.byte_range(), start..start + base_source.len());
    assert_eq!(base.text(), base_source.as_bytes());

    let malformed = "namespace Demo { class Derived : Base<T {} }";
    let tree = parser
        .parse(malformed)
        .expect("error recovery returns a tree");
    assert!(tree.root().has_error(), "{}", tree.sexp());
    assert_eq!(tree.source(), malformed);
}

#[test]
fn nullable_member_types_keep_structure_and_source_span() {
    let source =
        "namespace Demo { class Holder { string? Name { get; set; } DbConnection? connection; } }";
    let mut parser = parser();
    let tree = parser.parse(source).expect("parse source");
    assert!(!tree.root().has_error(), "{}", tree.sexp());
    assert!(
        tree.sexp().contains("nullable_member_type"),
        "{}",
        tree.sexp()
    );

    let nullable_source = "string?";
    let start = source.find(nullable_source).expect("nullable type span");
    let nullable = tree
        .root()
        .descendant_for_byte_range(start, start + nullable_source.len());
    assert_eq!(nullable.kind(), "nullable_member_type");
    assert_eq!(nullable.byte_range(), start..start + nullable_source.len());
    assert_eq!(nullable.text(), nullable_source.as_bytes());

    let malformed = "class Holder { string? { get; set; } }";
    let tree = parser
        .parse(malformed)
        .expect("error recovery returns a tree");
    assert!(tree.root().has_error(), "{}", tree.sexp());
    assert_eq!(tree.source(), malformed);
}

#[test]
fn reparse_after_literal_edit_preserves_source_image() {
    let before = "class C { int Value = 1; }";
    let after = "class C { int Value = 12; }";
    let start = before.find('1').expect("literal") as u32;
    let mut parser = parser();
    let initial = parser.parse(before).expect("initial parse");
    assert!(!initial.root().has_error(), "{}", initial.sexp());
    let tree = parser
        .reparse(
            after,
            ironoak::Edit {
                start_byte: start,
                old_end_byte: start + 1,
                new_end_byte: start + 2,
            },
        )
        .expect("reparse literal edit");
    assert!(!tree.root().has_error(), "{}", tree.sexp());
    assert_eq!(tree.source(), after);
    assert_eq!(tree.root().text(), after.as_bytes());
}

#[test]
fn feature_support_nullable_types_and_conditional_access_keep_full_source() {
    let source = include_str!("../../../dataset/csharp/upstream/dapper/Dapper/FeatureSupport.cs");
    assert_eq!(source.len(), 1269);
    let language = Language::from_grammar(owned_grammar()).expect("valid grammar");
    let image = language.to_bytes();
    let loaded = ironoak::PrecompiledGrammar::from_bytes(&image).expect("grammar image");
    let mut parser = Parser::new(loaded.language());
    let tree = parser.parse(source).expect("parse complete Dapper source");
    assert!(!tree.root().has_error(), "{}", tree.sexp());
    assert_eq!(tree.source(), source);
    assert_eq!(tree.root().text(), source.as_bytes());
    assert_eq!(tree.root().byte_range(), 0..source.len());

    let parameter_text = "IDbConnection? connection";
    let parameter_start = source
        .find(parameter_text)
        .expect("nullable parameter span");
    let parameter = tree
        .root()
        .descendant_for_byte_range(parameter_start, parameter_start + parameter_text.len());
    assert_eq!(parameter.kind(), "parameter");
    assert_eq!(parameter.text(), parameter_text.as_bytes());
    assert_eq!(
        parameter.byte_range(),
        parameter_start..parameter_start + parameter_text.len()
    );
    let nullable_parameter_text = "IDbConnection?";
    let nullable_parameter_start = source
        .find(nullable_parameter_text)
        .expect("nullable parameter type span");
    let nullable_parameter = tree.root().descendant_for_byte_range(
        nullable_parameter_start,
        nullable_parameter_start + nullable_parameter_text.len(),
    );
    assert_eq!(nullable_parameter.kind(), "nullable_type");
    assert_eq!(
        nullable_parameter.text(),
        nullable_parameter_text.as_bytes()
    );

    let local_text = "string? name = connection?.GetType().Name;";
    let local_start = source.find(local_text).expect("nullable local span");
    let local = tree
        .root()
        .descendant_for_byte_range(local_start, local_start + local_text.len());
    assert_eq!(local.kind(), "local_declaration");
    assert_eq!(local.text(), local_text.as_bytes());
    assert_eq!(
        local.byte_range(),
        local_start..local_start + local_text.len()
    );

    let access_text = "connection?.GetType";
    let access_start = source.find(access_text).expect("conditional access span");
    let access = tree
        .root()
        .descendant_for_byte_range(access_start, access_start + access_text.len());
    assert_eq!(access.kind(), "conditional_access_expression");
    assert_eq!(access.text(), access_text.as_bytes());
    assert_eq!(
        access.byte_range(),
        access_start..access_start + access_text.len()
    );
    let chain_text = "connection?.GetType().Name";
    let chain_start = source
        .find(chain_text)
        .expect("conditional access chain span");
    let chain = tree
        .root()
        .descendant_for_byte_range(chain_start, chain_start + chain_text.len());
    assert_eq!(chain.kind(), "postfix_expression");
    assert_eq!(chain.text(), chain_text.as_bytes());

    let ternary = "class C { void M() { var result = flag ? left : right; } }";
    let ternary_tree = Parser::new(language).parse(ternary).unwrap();
    assert!(!ternary_tree.root().has_error(), "{}", ternary_tree.sexp());
    assert!(ternary_tree.sexp().contains("conditional_expression"));
    let nullable_ternary = "class C { void M() { string? result = flag ? left : right; } }";
    let nullable_ternary_tree = Parser::new(language).parse(nullable_ternary).unwrap();
    assert!(
        !nullable_ternary_tree.root().has_error(),
        "{}",
        nullable_ternary_tree.sexp()
    );
    assert!(
        nullable_ternary_tree
            .sexp()
            .contains("conditional_expression")
    );

    let fresh = Parser::new(loaded.language()).parse(source).unwrap();
    assert_eq!(tree.nodes(), fresh.nodes());
    assert_eq!(
        tree.nodes(),
        Parser::new(language).parse(source).unwrap().nodes()
    );
    let changed = format!("{source}\n");
    let end = source.len() as u32;
    let reparsed = parser
        .reparse(
            &changed,
            ironoak::Edit {
                start_byte: end,
                old_end_byte: end,
                new_end_byte: end + 1,
            },
        )
        .expect("reparse full-source edit");
    let fresh_changed = Parser::new(language).parse(&changed).unwrap();
    assert!(!reparsed.root().has_error(), "{}", reparsed.sexp());
    assert_eq!(reparsed.nodes(), fresh_changed.nodes());
    assert_eq!(reparsed.root().text(), changed.as_bytes());

    for malformed in [
        "class C { void M(IDbConnection? ) {} }",
        "class C { void M() { string? name = ; } }",
        "class C { void M() { var name = value?.; } }",
        "class C { void M() { var value = flag ? left; } }",
    ] {
        let malformed_tree = Parser::new(language).parse(malformed).unwrap();
        assert!(
            malformed_tree.root().has_error(),
            "{}",
            malformed_tree.sexp()
        );
        assert_eq!(malformed_tree.root().text(), malformed.as_bytes());
    }
}

#[test]
fn dapper_explicit_constructor_attribute_keeps_bitwise_or_structure() {
    let source = include_str!(
        "../../../dataset/csharp/upstream/dapper/Dapper/ExplicitConstructorAttribute.cs"
    );
    assert_eq!(source.len(), 502);
    let language = Language::from_grammar(owned_grammar()).expect("valid grammar");
    let image = language.to_bytes();
    let loaded = ironoak::PrecompiledGrammar::from_bytes(&image).expect("grammar image");
    let mut parser = Parser::new(loaded.language());
    let tree = parser.parse(source).expect("parse full Dapper source");
    assert!(!tree.root().has_error(), "{}", tree.sexp());
    assert_eq!(tree.source(), source);
    assert_eq!(tree.root().text(), source.as_bytes());

    let bitwise_text = "AttributeTargets.Constructor | AttributeTargets.Method";
    let bitwise_start = source.find(bitwise_text).expect("bitwise expression span");
    let bitwise = tree
        .root()
        .descendant_for_byte_range(bitwise_start, bitwise_start + bitwise_text.len());
    assert_eq!(bitwise.kind(), "bitwise_or_expression");
    assert_eq!(
        bitwise.byte_range(),
        bitwise_start..bitwise_start + bitwise_text.len()
    );
    assert_eq!(bitwise.text(), bitwise_text.as_bytes());

    let member_start = source
        .find("public sealed class ExplicitConstructorAttribute : Attribute")
        .expect("member span");
    let member_end = source.rfind("    }").expect("member body end") + "    }".len();
    let member_text = &source[member_start..member_end];
    let member = tree
        .root()
        .descendant_for_byte_range(member_start, member_end);
    assert_eq!(member.kind(), "type_declaration");
    assert_eq!(member.byte_range(), member_start..member_end);
    assert_eq!(member.text(), member_text.as_bytes());

    let attribute_text = "[AttributeUsage(AttributeTargets.Constructor | AttributeTargets.Method, AllowMultiple = false)]";
    let attribute_start = source.find(attribute_text).expect("attribute span");
    let attribute = tree
        .root()
        .descendant_for_byte_range(attribute_start, attribute_start + attribute_text.len());
    assert_eq!(attribute.kind(), "attribute_section");
    assert_eq!(
        attribute.byte_range(),
        attribute_start..attribute_start + attribute_text.len()
    );
    assert_eq!(attribute.text(), attribute_text.as_bytes());

    let fresh = Parser::new(loaded.language()).parse(source).unwrap();
    assert_eq!(tree.nodes(), fresh.nodes());
    assert_eq!(
        tree.nodes(),
        Parser::new(language).parse(source).unwrap().nodes()
    );
    let changed = format!("{source}\n");
    let end = source.len() as u32;
    let reparsed = parser
        .reparse(
            &changed,
            ironoak::Edit {
                start_byte: end,
                old_end_byte: end,
                new_end_byte: end + 1,
            },
        )
        .expect("reparse full-source edit");
    let fresh_changed = Parser::new(language).parse(&changed).unwrap();
    assert!(!reparsed.root().has_error(), "{}", reparsed.sexp());
    assert_eq!(reparsed.nodes(), fresh_changed.nodes());
    assert_eq!(reparsed.root().text(), changed.as_bytes());
}

#[test]
fn bitwise_or_precedence_associativity_and_missing_operands() {
    let mut parser = parser();
    for (expr, expected) in [
        ("a | b == c && d || e", true),
        ("a | b | c", true),
        ("a || b | c", true),
        ("a | b && c", true),
        ("a |", false),
        ("| a", false),
    ] {
        let source = format!("class C {{ void M() {{ var x = {expr}; }} }}");
        let tree = parser.parse(&source).expect("parse expression fixture");
        assert_eq!(
            !tree.root().has_error(),
            expected,
            "{}\n{}",
            expr,
            tree.sexp()
        );
        if expected {
            assert_eq!(tree.root().text(), source.as_bytes());
            assert!(
                tree.sexp().contains("bitwise_or_expression"),
                "{}",
                tree.sexp()
            );
        }
    }

    let source = "class C { void M() { var x = a | b | c; } }";
    let tree = parser.parse(source).unwrap();
    let start = source.find("a | b | c").unwrap();
    let outer = tree
        .root()
        .descendant_for_byte_range(start, start + "a | b | c".len());
    assert_eq!(outer.kind(), "bitwise_or_expression");
    let inner = outer
        .children()
        .find(|node| node.kind() == "bitwise_or_expression")
        .expect("left-associated inner OR");
    assert_eq!(inner.text(), b"a | b");

    let source = "class C { void M() { var x = a | b == c && d || e; } }";
    let tree = parser.parse(source).unwrap();
    let nodes = {
        let mut nodes = Vec::new();
        let mut pending = vec![tree.root()];
        while let Some(node) = pending.pop() {
            pending.extend(node.children());
            nodes.push(node);
        }
        nodes
    };
    for (kind, text) in [
        ("equality_expression", "b == c"),
        ("bitwise_or_expression", "a | b == c"),
        ("logical_and_expression", "a | b == c && d"),
        ("logical_or_expression", "a | b == c && d || e"),
    ] {
        assert!(
            nodes
                .iter()
                .any(|node| node.kind() == kind && node.text() == text.as_bytes()),
            "missing {kind} for {text}: {}",
            tree.sexp()
        );
    }
}
