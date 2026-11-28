use ironoak::{Language, Parser, PrecompiledGrammar};

#[path = "../common/mod.rs"]
mod common;

#[test]
fn new_language_images_preserve_complete_source_trees() {
    for (name, source) in [
        ("javascript", "const value = 1;\n"),
        (
            "java",
            include_str!(
                "../../../../dataset/java/upstream/junit4/src/main/java/org/junit/experimental/theories/DataPoint.java"
            ),
        ),
        (
            "java",
            include_str!(
                "../../../../dataset/java/upstream/junit4/src/main/java/org/junit/experimental/theories/DataPoints.java"
            ),
        ),
        ("cpp", "int main() { return 0; }\n"),
        (
            "csharp",
            include_str!("../../../../dataset/csharp/upstream/dapper/Dapper/FeatureSupport.cs"),
        ),
        ("php_only", "echo 1;\n"),
    ] {
        let language = Language::by_name(name).expect("built-in language");
        let image = PrecompiledGrammar::from_bytes(&language.to_bytes()).unwrap();
        let builtin = Parser::new(language).parse(source).unwrap();
        let loaded = Parser::new(image.language()).parse(source).unwrap();
        assert!(!builtin.root().has_error(), "{name}: {}", builtin.sexp());
        common::assert_tree(&builtin);
        common::assert_tree(&loaded);
        assert_eq!(builtin.source(), source);
        assert_eq!(builtin.nodes(), loaded.nodes());
    }
}

#[test]
fn javascript_does_not_accept_typescript_annotations() {
    let tree = Parser::new(Language::javascript())
        .parse("const value: number = 1;\n")
        .unwrap();
    assert!(tree.root().has_error());
    common::assert_tree(&tree);
}

#[test]
fn php_only_is_not_a_mixed_html_alias() {
    let source = "echo 1;\n";
    let body = Parser::new(Language::php_only()).parse(source).unwrap();
    let mixed = Parser::new(Language::php()).parse(source).unwrap();
    assert!(!body.root().has_error(), "{}", body.sexp());
    assert!(!mixed.root().has_error(), "{}", mixed.sexp());
    assert!(body.sexp().contains("statement_node"), "{}", body.sexp());
    assert!(!body.sexp().contains("inline_text"), "{}", body.sexp());
    assert!(mixed.sexp().contains("inline_text"), "{}", mixed.sexp());
    common::assert_tree(&body);
    common::assert_tree(&mixed);
    for source in ["echo ;\n", "<html>body</html>\n"] {
        let tree = Parser::new(Language::php_only()).parse(source).unwrap();
        assert!(tree.root().has_error(), "{}", tree.sexp());
        common::assert_tree(&tree);
    }
}
