use ironoak::{Language, Parser};

#[path = "../common/mod.rs"]
mod common;

#[test]
fn existing_source_retains_complete_tree() {
    let source = "<?php\n$value = 1;\n";
    let tree = Parser::new(Language::php()).parse(source).unwrap();
    assert!(!tree.root().has_error(), "{}", tree.sexp());
    common::assert_tree(&tree);
    assert_eq!(tree.source(), source);
}

#[test]
fn promoted_nullable_properties_and_abstract_method_retain_complete_tree() {
    let source = "<?php\nabstract class Example {\n    public function __construct(protected ManagerRegistry $managerRegistry, protected ?string $entityManagerName = null) {}\n    final public function handle(Envelope $envelope): Envelope { return $envelope; }\n    abstract protected function handleForManager(Envelope $envelope): Envelope;\n}\n";
    let tree = Parser::new(Language::php()).parse(source).unwrap();
    assert!(!tree.root().has_error(), "{}", tree.sexp());
    common::assert_tree(&tree);
    assert_eq!(tree.source(), source);
}

#[test]
fn php_only_official_cases_retain_complete_trees() {
    let language =
        unsafe { Language::from_mode_raw(ironoak_php::php_only_mode_grammar()) }.unwrap();

    let if_source = "if ($a==0) {\n  echo \"bad\";\n} elseif ($a==3) {\n  echo \"bad\";\n} else {\n  echo \"good\";\n}\n";
    let if_tree = Parser::new(language).parse(if_source).unwrap();
    assert!(!if_tree.root().has_error(), "{}", if_tree.sexp());
    assert!(if_tree.sexp().contains("statement_node"));
    common::assert_tree(&if_tree);

    let class_source =
        "class A {\n    public function a() {}\n    abstract public function b();\n}\n";
    let class_tree = Parser::new(language).parse(class_source).unwrap();
    assert!(!class_tree.root().has_error(), "{}", class_tree.sexp());
    assert!(class_tree.sexp().contains("class_declaration"));
    common::assert_tree(&class_tree);
}

#[test]
fn php_only_supports_comments_heredoc_and_nowdoc() {
    let language =
        unsafe { Language::from_mode_raw(ironoak_php::php_only_mode_grammar()) }.unwrap();
    let source = "/* block */\n// line\n$name = \"world\";\n$heredoc = <<<TEXT\nhello $name\nTEXT;\n$nowdoc = <<<'RAW'\nhello $name\nRAW;\necho $heredoc;\necho $nowdoc;\n";
    let tree = Parser::new(language).parse(source).unwrap();
    assert!(!tree.root().has_error(), "{}", tree.sexp());
    common::assert_tree(&tree);
    assert_eq!(tree.source(), source);
}

#[test]
fn php_only_rejects_mixed_html_and_malformed_documents() {
    let language =
        unsafe { Language::from_mode_raw(ironoak_php::php_only_mode_grammar()) }.unwrap();
    for source in ["<p>HTML</p>", "$value = <<<END\nmissing terminator\n"] {
        let tree = Parser::new(language).parse(source).unwrap();
        assert!(tree.root().has_error(), "unexpectedly accepted: {source}");
    }
}
