use ironoak::{Edit, Language, Parser, PrecompiledGrammar};
use std::process::Command;

#[path = "../common/mod.rs"]
mod common;

fn bash_syntax_is_valid(source: &str) -> bool {
    Command::new("bash")
        .env_clear()
        .args(["--noprofile", "--norc", "-O", "extglob", "-n", "-c"])
        .arg(source)
        .status()
        .expect("run Bash syntax check")
        .success()
}

#[test]
fn existing_source_retains_complete_tree() {
    let source = "value=1\nprintf '%s\\n' \"$value\"\n";
    let tree = Parser::new(Language::bash()).parse(source).unwrap();
    assert!(!tree.root().has_error(), "{}", tree.sexp());
    common::assert_tree(&tree);
    assert_eq!(tree.source(), source);
}

#[test]
fn timed_subshells_keep_complete_bodies_and_source_spans() {
    let source = "\n(\n  ./start-server --port=80\n) &\n\ntime ( cd tests && sh run-tests.sh )\n\n";
    assert_eq!(source.len(), 73);
    assert!(bash_syntax_is_valid("time ( printf '%s' ok )\n"));
    assert!(bash_syntax_is_valid("time printf '%s' ok | tr o O\n"));
    let mut parser = Parser::new(Language::bash());
    let tree = parser.parse(source).unwrap();
    assert!(!tree.root().has_error(), "{}", tree.sexp());
    common::assert_tree(&tree);
    let mut pending = vec![tree.root()];
    let mut timed = Vec::new();
    let mut subshells = 0;
    while let Some(node) = pending.pop() {
        if node.kind() == "time_statement" {
            timed.push(node.byte_range());
        }
        subshells += usize::from(node.kind() == "subshell");
        pending.extend(node.children());
    }
    let start = source.find("time").unwrap();
    let end = source.rfind(')').unwrap() + 1;
    assert_eq!(timed.len(), 1);
    assert_eq!(timed[0], start..end);
    assert_eq!(subshells, 2);
    assert!(tree.sexp().contains("and_or"));

    let image = PrecompiledGrammar::from_bytes(&Language::bash().to_bytes()).unwrap();
    let loaded = Parser::new(image.language()).parse(source).unwrap();
    assert_eq!(tree.nodes(), loaded.nodes());

    let start = source.find("tests").unwrap();
    let changed = source.replacen("tests", "fixtures", 1);
    let incremental = parser
        .reparse(
            &changed,
            Edit {
                start_byte: start as u32,
                old_end_byte: (start + 5) as u32,
                new_end_byte: (start + 8) as u32,
            },
        )
        .unwrap();
    let fresh = Parser::new(Language::bash()).parse(&changed).unwrap();
    assert!(!incremental.root().has_error(), "{}", incremental.sexp());
    assert_eq!(incremental.nodes(), fresh.nodes());
    common::assert_tree(&incremental);
}

#[test]
fn time_words_and_malformed_timed_commands_keep_shell_boundaries() {
    for source in [
        "time\n",
        "time printf '%s' ok | tr o O\n",
        "time ! printf '%s' ok\n",
        "printf '%s' time\n",
    ] {
        assert!(bash_syntax_is_valid(source), "{source}");
        let tree = Parser::new(Language::bash()).parse(source).unwrap();
        assert!(!tree.root().has_error(), "{source}: {}", tree.sexp());
        common::assert_tree(&tree);
    }
    for source in ["time (", "time printf x |\n", "time && printf x\n"] {
        assert!(!bash_syntax_is_valid(source), "{source}");
        let tree = Parser::new(Language::bash()).parse(source).unwrap();
        assert!(
            tree.root().has_error(),
            "accepted {source}: {}",
            tree.sexp()
        );
        common::assert_tree(&tree);
    }
}

#[test]
fn case_arms_keep_all_standard_terminators_structured() {
    let source =
        "case $value in\n  a) echo first ;&\n  b) echo second ;;&\n  c) echo third ;;\nesac\n";
    assert!(bash_syntax_is_valid(
        "case value in\n  a) echo first ;;\nesac\n"
    ));
    let tree = Parser::new(Language::bash()).parse(source).unwrap();
    assert!(!tree.root().has_error(), "{}", tree.sexp());
    common::assert_tree(&tree);

    let mut arms = Vec::new();
    let mut pending = vec![tree.root()];
    while let Some(node) = pending.pop() {
        if matches!(node.kind(), "case_arm" | "case_final_arm") {
            arms.push(node.byte_range());
        }
        pending.extend(node.children());
    }
    arms.sort_by_key(|range| range.start);
    assert_eq!(arms.len(), 3, "{}", tree.sexp());
    for (range, terminator) in arms.into_iter().zip([";&", ";;&", ";;"]) {
        let text = &source[range];
        assert!(text.trim_end().ends_with(terminator), "{text:?}");
    }
}

#[test]
fn case_terminator_edit_reparses_to_the_fresh_tree() {
    let old = "case value in\n  a) echo first ;&\n  b) echo second ;;\nesac\n";
    let new = old.replacen(";&", ";;", 1);
    let start = old.find(";&").unwrap();
    let mut parser = Parser::new(Language::bash());
    parser.parse(old).unwrap();
    let incremental = parser
        .reparse(
            &new,
            Edit {
                start_byte: start as u32,
                old_end_byte: (start + 2) as u32,
                new_end_byte: (start + 2) as u32,
            },
        )
        .unwrap();
    let fresh = Parser::new(Language::bash()).parse(&new).unwrap();
    assert!(!incremental.root().has_error(), "{}", incremental.sexp());
    assert_eq!(incremental.nodes(), fresh.nodes());
    common::assert_tree(&incremental);
}

#[test]
fn case_final_arms_keep_empty_and_unterminated_bodies() {
    for source in [
        "case value in\n  empty)\nesac\n",
        "case value in\n  body) echo final\nesac\n",
    ] {
        assert!(bash_syntax_is_valid(source));
        let tree = Parser::new(Language::bash()).parse(source).unwrap();
        assert!(!tree.root().has_error(), "{}", tree.sexp());
        common::assert_tree(&tree);
    }
}

#[test]
fn malformed_case_arm_stays_diagnostic() {
    let source = "case value in\n  a echo missing_close ;;\nesac\n";
    assert!(!bash_syntax_is_valid(source));
    let tree = Parser::new(Language::bash()).parse(source).unwrap();
    assert!(tree.root().has_error(), "{}", tree.sexp());
    common::assert_tree(&tree);
}

#[test]
fn function_bodies_keep_structured_tests_and_conditionals() {
    for (source, body_kind) in [
        ("check() [[ -e input ]]\n", "extended_test"),
        ("function check () [[ -e input ]]\n", "extended_test"),
        ("assert()\n  if true; then return 0; fi\n", "if_statement"),
        ("foo::bar() if true; then return 0; fi\n", "if_statement"),
        (
            "function assert () if true; then return 0; fi\n",
            "if_statement",
        ),
    ] {
        assert!(bash_syntax_is_valid(source), "{source:?}");
        let tree = Parser::new(Language::bash()).parse(source).unwrap();
        assert!(!tree.root().has_error(), "{}", tree.sexp());
        common::assert_tree(&tree);
        assert_eq!(tree.source(), source);
        let mut pending = vec![tree.root()];
        let (mut functions, mut bodies) = (0, 0);
        while let Some(node) = pending.pop() {
            functions += usize::from(node.kind() == "function_definition");
            bodies += usize::from(node.kind() == body_kind);
            pending.extend(node.children());
        }
        assert_eq!((functions, bodies), (1, 1), "{}", tree.sexp());
    }
}

#[test]
fn function_body_images_and_reparses_match_fresh_trees() {
    let old = "check() [[ -e old ]]\n";
    let new = "check() [[ -e new ]]\n";
    let language = Language::bash();
    let image = PrecompiledGrammar::from_bytes(&language.to_bytes()).unwrap();
    let mut parser = Parser::new(language);
    parser.parse(old).unwrap();
    let start = old.find("old").unwrap() as u32;
    let incremental = parser
        .reparse(
            new,
            Edit {
                start_byte: start,
                old_end_byte: start + 3,
                new_end_byte: start + 3,
            },
        )
        .unwrap();
    let fresh = Parser::new(language).parse(new).unwrap();
    let loaded = Parser::new(image.language()).parse(new).unwrap();
    assert!(!incremental.root().has_error(), "{}", incremental.sexp());
    assert_eq!(incremental.nodes(), fresh.nodes());
    assert_eq!(fresh.nodes(), loaded.nodes());
    common::assert_tree(&incremental);
    common::assert_tree(&loaded);
}

#[test]
fn upstream_function_definition_forms_parse_together() {
    let source = "do_something() {\n  echo ok\n}\n\n\
run_subshell_command() (\n  true\n)\n\n\
run_test_command() [[ -e foo ]]\n\n\
function do_something_else() {\n  a | xargs -I{} find xml/{} -type f\n}\n\n\
function do_yet_another_thing {\n  echo ok\n} 2>&1\n\n\
do_nothing() { return 0; }\n\n\
foo::bar() {\n  echo what\n}\n\n\
foo::baz() {\n  echo how\n}\n\n\
assert()\n  if ! $1; then\n    return 1\n  fi\n";
    let tree = Parser::new(Language::bash()).parse(source).unwrap();
    assert!(!tree.root().has_error(), "{}", tree.sexp());
    assert_eq!(tree.source(), source);
    common::assert_tree(&tree);
}

#[test]
fn malformed_function_bodies_stay_diagnostic() {
    for source in [
        "check() [[ -e input ]\n",
        "check() if true; then return 0;\n",
        "check() echo missing_compound_body\n",
        "function check ()\n",
        "function check echo missing_compound_body\n",
    ] {
        assert!(!bash_syntax_is_valid(source), "{source:?}");
        let tree = Parser::new(Language::bash()).parse(source).unwrap();
        assert!(tree.root().has_error(), "{}", tree.sexp());
        common::assert_tree(&tree);
    }
}
