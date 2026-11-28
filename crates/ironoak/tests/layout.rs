use ironoak::{Edit, Language, Limits, Parser};
use ironoak_abi as abi;
use ironoak_grammar::{GrammarBuilder, OwnedGrammar, Regex};

mod common;
use common::assert_tree;

fn grammar() -> OwnedGrammar {
    let mut g = GrammarBuilder::new();
    let word = g.terminal("identifier", Regex::range(b'a', b'z').one_or_more(), true);
    let colon = g.terminal(":", Regex::byte(b':'), false);
    let newline = g.terminal(
        "NEWLINE",
        Regex::sequence([Regex::byte(b'\r').optional(), Regex::byte(b'\n')]),
        false,
    );
    let indent = g.terminal("INDENT", Regex::Bytes(vec![]), false);
    let dedent = g.terminal("DEDENT", Regex::Bytes(vec![]), false);
    g.set_symbol_flags(newline, abi::SYMBOL_NEWLINE);
    g.set_symbol_flags(indent, abi::SYMBOL_INDENT);
    g.set_symbol_flags(dedent, abi::SYMBOL_DEDENT);
    g.skip("space", Regex::byte(b' ').one_or_more());
    g.skip(
        "comment",
        Regex::sequence([
            Regex::byte(b'#'),
            Regex::Bytes(vec![(1, 9), (11, 255)]).zero_or_more(),
        ]),
    );
    let document = g.nonterminal("document", true);
    let statements = g.nonterminal("statements", false);
    let statement = g.nonterminal("statement", true);
    g.production(document, [statements]);
    g.production(statements, []);
    g.production(statements, [statements, statement]);
    g.production(statement, [newline]);
    g.production(statement, [word, newline]);
    g.production(
        statement,
        [word, colon, newline, indent, statements, dedent],
    );
    g.start(document);
    g.compile().unwrap()
}

#[test]
fn assembly_generates_indent_dedent_and_final_newline() {
    let grammar = grammar();
    let mut parser = Parser::new(Language::from_grammar(&grammar).unwrap());
    for source in [
        "",
        "a",
        "a\n",
        "# comment\n",
        "a:\n    b\n",
        "a:\n    b",
        "a:\n    b\nc\n",
        "a:\n    b:\n        c\n    d\ne",
        "a:\n    # comment\n\n    b\nc\n",
        "a:\r\n    b\r\nc\r\n",
    ] {
        let tree = parser.parse(source).unwrap();
        assert!(!tree.root().has_error(), "{source:?}\n{}", tree.sexp());
        assert_tree(&tree);
    }
}

#[test]
fn layout_errors_recover_without_invalid_arenas() {
    let grammar = grammar();
    let mut parser = Parser::new(Language::from_grammar(&grammar).unwrap());
    for source in ["    a\n", "a:\nb\n", "a:\n    b\n  c\n", "a:\n\tb\n"] {
        let tree = parser.parse(source).unwrap();
        assert!(tree.root().has_error(), "{source:?}");
        assert_tree(&tree);
    }
}

#[test]
fn layout_reparse_rebuilds_tokens_and_matches_fresh_parse() {
    let grammar = grammar();
    let language = Language::from_grammar(&grammar).unwrap();
    let mut parser = Parser::new(language);
    parser.parse("a:\n    b\nc\n").unwrap();
    let tree = parser
        .reparse(
            "a:\n    b\n    c\n",
            Edit {
                start_byte: 9,
                old_end_byte: 9,
                new_end_byte: 13,
            },
        )
        .unwrap();
    let fresh = Parser::new(language).parse(tree.source()).unwrap();
    assert_eq!(tree.nodes(), fresh.nodes());
    assert_eq!(tree.statistics().reused_tokens, 0);
    assert!(!tree.root().has_error());
    assert_tree(&tree);
}

#[test]
fn layout_nesting_has_a_bounded_limit() {
    let grammar = grammar();
    let mut source = String::new();
    for level in 0..65 {
        source.push_str(&" ".repeat(level));
        source.push_str("a:\n");
    }
    let mut parser = Parser::with_limits(
        Language::from_grammar(&grammar).unwrap(),
        Limits {
            nodes: 10_000,
            stack: 10_000,
            tokens: 10_000,
        },
    );
    let error = match parser.parse(&source) {
        Ok(_) => panic!("expected indentation depth limit"),
        Err(error) => error,
    };
    assert!(error.0.contains("stack exhausted"));
}
