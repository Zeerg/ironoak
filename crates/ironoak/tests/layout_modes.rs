use ironoak::{Edit, Language, Limits, Parser};
use ironoak_abi as abi;
use ironoak_grammar::{GrammarBuilder, LexerMode, OwnedGrammar, Regex};

mod common;
use common::assert_tree;

fn grammar() -> OwnedGrammar {
    let mut g = GrammarBuilder::new();
    let text_mode = g.lexer_mode("text");
    let expression_mode = g.lexer_mode("expression");
    let expression_modes = [LexerMode::DEFAULT, expression_mode];
    let word = g.terminal("identifier", Regex::range(b'a', b'z').one_or_more(), true);
    let colon = g.terminal(":", Regex::byte(b':'), false);
    let newline = g.terminal("NEWLINE", Regex::byte(b'\n'), false);
    let indent = g.terminal("INDENT", Regex::Bytes(vec![]), false);
    let dedent = g.terminal("DEDENT", Regex::Bytes(vec![]), false);
    g.set_symbol_flags(newline, abi::SYMBOL_NEWLINE);
    g.set_symbol_flags(indent, abi::SYMBOL_INDENT);
    g.set_symbol_flags(dedent, abi::SYMBOL_DEDENT);
    let space = g.skip("space", Regex::byte(b' ').one_or_more());
    for token in [word, colon, newline, space] {
        g.set_token_modes(token, &expression_modes);
    }
    let start = g.terminal("quote_start", Regex::byte(b'`'), false);
    let end = g.terminal("quote_end", Regex::byte(b'`'), false);
    let text = g.terminal(
        "string_text",
        Regex::bytes(b"abcdefghijklmnopqrstuvwxyz \n").one_or_more(),
        true,
    );
    let field = g.terminal("field_start", Regex::byte(b'{'), false);
    let open = g.terminal("{", Regex::byte(b'{'), false);
    let close = g.terminal("}", Regex::byte(b'}'), false);
    g.set_token_modes(start, &expression_modes);
    for token in [end, text, field] {
        g.set_token_modes(token, &[text_mode]);
    }
    for token in [open, close] {
        g.set_token_modes(token, &[expression_mode]);
    }
    for token in [start, field, open] {
        g.set_symbol_flags(token, abi::SYMBOL_OPEN);
    }
    for token in [end, close] {
        g.set_symbol_flags(token, abi::SYMBOL_CLOSE);
    }
    for mode in expression_modes {
        g.mode_action(
            mode,
            start,
            abi::ModeAction {
                operation: abi::MODE_PUSH,
                target: text_mode.id(),
            },
        );
    }
    g.mode_action(
        text_mode,
        end,
        abi::ModeAction {
            operation: abi::MODE_POP,
            target: 0,
        },
    );
    g.mode_action(
        text_mode,
        field,
        abi::ModeAction {
            operation: abi::MODE_PUSH,
            target: expression_mode.id(),
        },
    );
    g.mode_action(
        expression_mode,
        open,
        abi::ModeAction {
            operation: abi::MODE_OPEN,
            target: 0,
        },
    );
    g.mode_action(
        expression_mode,
        close,
        abi::ModeAction {
            operation: abi::MODE_CLOSE,
            target: 0,
        },
    );

    let document = g.nonterminal("document", true);
    let statements = g.nonterminal("statements", false);
    let statement = g.nonterminal("statement", true);
    let template = g.nonterminal("template", true);
    let parts = g.nonterminal("parts", false);
    let interpolation = g.nonterminal("interpolation", true);
    let expression = g.nonterminal("expression", true);
    g.production(document, [statements]);
    g.production(statements, []);
    g.production(statements, [statements, statement]);
    g.production(statement, [newline]);
    g.production(statement, [word, newline]);
    g.production(statement, [template, newline]);
    g.production(
        statement,
        [word, colon, newline, indent, statements, dedent],
    );
    g.production(template, [start, parts, end]);
    g.production(parts, []);
    g.production(parts, [parts, text]);
    g.production(parts, [parts, interpolation]);
    g.production(interpolation, [field, expression, close]);
    g.production(expression, [word]);
    g.production(expression, [open, expression, close]);
    g.production(expression, [template]);
    g.start(document);
    g.compile().unwrap()
}

#[test]
fn mode_lexer_and_layout_filter_preserve_nested_expression_trees() {
    let grammar = grammar();
    let language = Language::from_grammar(&grammar).unwrap();
    let loaded = ironoak::PrecompiledGrammar::from_bytes(&language.to_bytes()).unwrap();
    for source in [
        "a\n",
        "`plain`",
        "a:\n    `first {value} last`\nb\n",
        "`line\nliteral { {value} } tail`\n",
        "`alpha {\n    value\n} beta`\n",
        "a:\n    `outer {`inner {value}`} tail`\nb\n",
    ] {
        let tree = Parser::new(language).parse(source).unwrap();
        assert!(!tree.root().has_error(), "{source:?}: {}", tree.sexp());
        assert_tree(&tree);
        let restored = Parser::new(loaded.language()).parse(source).unwrap();
        assert_eq!(tree.nodes(), restored.nodes(), "{source:?}");
        assert_tree(&restored);
    }
    let source = "a:\n    `outer {`inner {value}`} tail`\nb\n";
    let tree = Parser::new(language).parse(source).unwrap();
    assert!(tree.nodes().iter().any(|node| {
        language.symbol_name(node.symbol) == Some("interpolation")
            && &source[node.start_byte as usize..node.end_byte as usize] == "{value}"
    }));
    for source in [
        "a:\n`text`\n",
        "`unterminated\n",
        "`body {value`\n",
        "    `text`\n",
    ] {
        let tree = Parser::new(language).parse(source).unwrap();
        assert!(tree.root().has_error(), "{source:?}");
        assert_tree(&tree);
    }
}

#[test]
fn combined_layout_emits_exact_virtual_token_spans_at_eof() {
    let grammar = grammar();
    let language = Language::from_grammar(&grammar).unwrap();
    for (source, depth) in [
        ("a:\n    `plain`", 1),
        ("a:\n    `plain`\n", 1),
        ("a:\n    b:\n        `outer {`inner {value}`} tail`", 2),
        ("a:\n    b:\n        `outer {`inner {value}`} tail`\n", 2),
    ] {
        let tree = Parser::new(language).parse(source).unwrap();
        assert!(!tree.root().has_error(), "{source:?}: {}", tree.sexp());
        assert_tree(&tree);
        let end = source.len() as u32;
        let dedents: Vec<_> = tree
            .nodes()
            .iter()
            .filter(|node| language.symbol_name(node.symbol) == Some("DEDENT"))
            .map(|node| (node.start_byte, node.end_byte))
            .collect();
        assert_eq!(dedents, vec![(end, end); depth], "{source:?}");
        let final_newline = tree
            .nodes()
            .iter()
            .filter(|node| language.symbol_name(node.symbol) == Some("NEWLINE"))
            .map(|node| (node.start_byte, node.end_byte))
            .max()
            .unwrap();
        let start = end - u32::from(source.ends_with('\n'));
        assert_eq!(final_newline, (start, end), "{source:?}");
    }
    for source in [
        "a:\n    `text",
        "a:\n    `text {value",
        "a:\n    `text {{value}`",
        "a:\n    `text {value}}`",
    ] {
        let tree = Parser::new(language).parse(source).unwrap();
        assert!(tree.root().has_error(), "{source:?}: {}", tree.sexp());
        assert_tree(&tree);
    }
}

#[test]
fn mode_layout_edits_rebuild_tokens_and_match_fresh_trees() {
    let grammar = grammar();
    let language = Language::from_grammar(&grammar).unwrap();
    let source = "a:\n    `outer {`inner {value}`} tail`\nb\n";
    let mut parser = Parser::new(language);
    for start in 0..=source.len() {
        let old_end = (start + 1).min(source.len());
        for replacement in ["", "x", "`", "{", "}", "\n", "  "] {
            parser.parse(source).unwrap();
            let changed = format!("{}{}{}", &source[..start], replacement, &source[old_end..]);
            let reused = parser.reparse(
                &changed,
                Edit {
                    start_byte: start as u32,
                    old_end_byte: old_end as u32,
                    new_end_byte: (start + replacement.len()) as u32,
                },
            );
            let fresh = Parser::new(language).parse(&changed);
            match (reused, fresh) {
                (Ok(reused), Ok(fresh)) => {
                    assert_eq!(reused.nodes(), fresh.nodes(), "{changed:?}");
                    assert_eq!(reused.statistics().errors, fresh.statistics().errors);
                    assert_eq!(reused.statistics().reused_tokens, 0);
                    assert_tree(&reused);
                }
                (Err(reused), Err(fresh)) => assert_eq!(reused.to_string(), fresh.to_string()),
                _ => panic!("fresh/reparse status differs: {changed:?}"),
            }
        }
    }
}

#[test]
fn combined_layout_and_modes_keep_capacity_failures_bounded() {
    let grammar = grammar();
    let language = Language::from_grammar(&grammar).unwrap();
    let source = format!("{}value{}", "`x {".repeat(33), "}`".repeat(33));
    let mut parser = Parser::new(language);
    let error = parser
        .parse(&source)
        .err()
        .expect("mode capacity must fail");
    assert!(error.to_string().contains("mode stack"), "{error}");
    let mut parser = Parser::with_limits(
        language,
        Limits {
            nodes: 1,
            stack: 16,
            tokens: 16,
        },
    );
    assert!(parser.parse("`x {value}`").is_err());
}
