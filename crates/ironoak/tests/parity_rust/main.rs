use ironoak::{Language, Parser};

#[path = "../common/mod.rs"]
mod common;

#[test]
fn existing_source_retains_complete_tree() {
    let source = "fn main() {}\n";
    let tree = Parser::new(Language::rust()).parse(source).unwrap();
    assert!(!tree.root().has_error(), "{}", tree.sexp());
    common::assert_tree(&tree);
    assert_eq!(tree.source(), source);
}

#[test]
fn cfg_attributes_on_struct_expression_fields_keep_field_nodes() {
    let source = "struct Options { enabled: bool, fallback: bool }\nfn options() {\n    let _ = Options {\n        #[cfg(feature = \"enabled\")]\n        enabled: true,\n        #[cfg(not(feature = \"enabled\"))]\n        fallback: false,\n    };\n}\n";
    let tree = Parser::new(Language::rust()).parse(source).unwrap();
    assert!(!tree.root().has_error(), "{}", tree.sexp());
    common::assert_tree(&tree);
    assert!(tree.sexp().contains("struct_expression_field"));
    assert_eq!(tree.source(), source);
}
