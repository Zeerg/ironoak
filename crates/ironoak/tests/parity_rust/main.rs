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

#[test]
fn rust_2024_unsafe_attrs_double_refs_trailing_floats_and_unsafe_postfix() {
    let source = r#"#![unsafe(no_mangle)]

#[unsafe(no_mangle)]
#[unsafe(export_name = "demo")]
pub extern "C" fn demo(x: &&str, y: &&mut i32, z: &&'static str) -> usize {
    let items = [(1, 2), (3, 4)];
    let _ = items.iter().filter(|&&(a, _)| a > 0).count();
    let _ = [1, 2, 3].iter().take_while(|&&n| n < 3).count();
    let _ = (0.08 / 1.).ceil().clamp(3., 10000.) as usize;
    let _ = 3.abs();
    let _ = 0..10;
    if x.is_empty() {
        0
    } else {
        unsafe { y.abs() }
            .max(1)
            .try_into()
            .unwrap_or(0)
    }
}
"#;
    let tree = Parser::new(Language::rust()).parse(source).unwrap();
    assert!(!tree.root().has_error(), "{}", tree.sexp());
    common::assert_tree(&tree);
    assert_eq!(tree.source(), source);
}
