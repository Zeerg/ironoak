use ironoak::{Edit, Language, Limits, Parser, PrecompiledGrammar, Query, Tree};
use ironoak_abi::{NODE_ERROR, NONE};
use ironoak_grammar::{GrammarBuilder, Regex};

mod common;
use common::assert_tree;

#[test]
fn compatible_lr_states_keep_native_nodes_images_and_reparses() {
    for case in 0..3 {
        let build = |merge| {
            let mut g = GrammarBuilder::new();
            g.merge_compatible_states(merge);
            g.skip("space", Regex::byte(b' ').one_or_more());
            let [p, q, r, c, x, y] = (*b"pqrcxy")
                .map(|byte| g.terminal(char::from(byte).to_string(), Regex::byte(byte), true));
            let source = g.nonterminal("document", true);
            let a = g.nonterminal("A", true);
            g.production(source, [p, a, x]);
            if case == 2 {
                g.production(source, [q, r, a, y]);
                g.production(a, [c, a]);
                g.production(a, []);
            } else {
                g.production(source, [q, a, y]);
                g.production(a, [c]);
            }
            if case == 1 {
                let b = g.nonterminal("B", true);
                g.production(source, [p, b, y]);
                g.production(source, [q, b, x]);
                g.production(b, [c]);
            }
            g.start(source);
            g.compile().unwrap()
        };
        let canonical = build(false);
        let compact = build(true);
        let reference = Language::from_grammar(&canonical).unwrap();
        let language = Language::from_grammar(&compact).unwrap();
        let image = PrecompiledGrammar::from_bytes(&compact.to_bytes()).unwrap();
        let loaded = image.language();
        for (input, valid) in [
            ("pcx", true),
            ("qcy", case != 2),
            ("pcy", case == 1),
            ("qcx", case == 1),
            ("px", case == 2),
            ("qry", case == 2),
            ("qrcy", case == 2),
            ("pccccx", case == 2),
            ("qrccccy", case == 2),
            ("qrcx", false),
            ("pc", false),
            ("", false),
        ] {
            let expected = Parser::new(reference).parse(input).unwrap();
            let mut parser = Parser::new(language);
            let tree = parser.parse(input).unwrap();
            assert_eq!(
                expected.statistics().errors == 0,
                valid,
                "case={case} {input}"
            );
            assert_eq!(tree.statistics().errors == 0, valid, "case={case} {input}");
            assert_tree(&expected);
            assert_tree(&tree);
            if !valid {
                continue;
            }
            assert_eq!(expected.nodes(), tree.nodes(), "case={case} {input}");
            let restored = Parser::new(loaded).parse(input).unwrap();
            assert_eq!(restored.nodes(), tree.nodes());
            assert_eq!(restored.source(), input);
            assert_tree(&restored);
            let changed = format!("{} {}", &input[..1], &input[1..]);
            let reparsed = parser
                .reparse(
                    &changed,
                    Edit {
                        start_byte: 1,
                        old_end_byte: 1,
                        new_end_byte: 2,
                    },
                )
                .unwrap();
            let fresh = Parser::new(language).parse(&changed).unwrap();
            assert_eq!(reparsed.statistics().errors, 0);
            assert_eq!(reparsed.nodes(), fresh.nodes());
            assert_eq!(reparsed.source(), changed);
            assert_tree(&reparsed);
        }
    }
}

#[test]
fn raw_runtime_rejects_invalid_tables_with_bounded_partial_counts() {
    use ironoak_abi as abi;
    let mut builder = GrammarBuilder::new();
    let word = builder.terminal("word", Regex::byte(b'a'), true);
    let wrapper = builder.nonterminal("wrapper", true);
    let document = builder.nonterminal("document", true);
    builder.production(wrapper, [word]);
    builder.production(document, [wrapper]);
    builder.start(document);
    let owned = builder.compile().unwrap();
    let original = owned.as_abi();
    for case in 0..8 {
        // The descriptor has no owned fields. Its original tables outlive this copy.
        let mut grammar = unsafe { std::ptr::read(original) };
        let mut actions = unsafe {
            std::slice::from_raw_parts(
                grammar.parse_actions,
                (grammar.state_count * grammar.terminal_count) as usize,
            )
        }
        .to_vec();
        let mut gotos = unsafe {
            std::slice::from_raw_parts(
                grammar.parse_gotos,
                (grammar.state_count * grammar.nonterminal_count) as usize,
            )
        }
        .to_vec();
        let mut productions = unsafe {
            std::slice::from_raw_parts(grammar.productions, grammar.production_count as usize)
        }
        .to_vec();
        let mut transitions = unsafe {
            std::slice::from_raw_parts(
                grammar.lex_transitions,
                grammar.lexer_state_count as usize * 256,
            )
        }
        .to_vec();
        let expected = match case {
            0 => abi::NODE_CAPACITY,
            1 => abi::STACK_CAPACITY,
            2 => abi::TOKEN_CAPACITY,
            3 => {
                for action in actions.iter_mut().filter(|a| **a > 0 && **a != abi::ACCEPT) {
                    *action = grammar.state_count as i32 + 1;
                }
                abi::INVALID_TABLE
            }
            4 => {
                for action in actions.iter_mut().filter(|a| **a < 0) {
                    *action = -(grammar.production_count as i32 + 1);
                }
                abi::INVALID_TABLE
            }
            5 => {
                gotos.fill(grammar.state_count);
                abi::INVALID_TABLE
            }
            6 => {
                for production in &mut productions {
                    production.rhs_len = u32::MAX;
                }
                abi::INVALID_TABLE
            }
            _ => {
                transitions[b'a' as usize] = grammar.lexer_state_count;
                abi::INVALID_TABLE
            }
        };
        grammar.parse_actions = actions.as_ptr();
        grammar.parse_gotos = gotos.as_ptr();
        grammar.productions = productions.as_ptr();
        grammar.lex_transitions = transitions.as_ptr();
        let mut nodes = [abi::Node::default(); 16];
        let mut stack = [abi::StackEntry::default(); 16];
        let mut tokens = [abi::Token::default(); 16];
        let mut context = abi::Context {
            grammar: &grammar,
            source: b"a".as_ptr(),
            source_len: 1,
            nodes: nodes.as_mut_ptr(),
            node_capacity: if case == 0 { 0 } else { 16 },
            node_count: 0,
            stack: stack.as_mut_ptr(),
            stack_capacity: if case == 1 { 0 } else { 16 },
            stack_len: 0,
            tokens: tokens.as_mut_ptr(),
            token_capacity: if case == 2 { 0 } else { 16 },
            token_count: 0,
            root: NONE,
            error_count: 0,
            status: 0,
            lexed_bytes: 0,
            reused_tokens: 0,
            last_error_byte: NONE,
        };
        assert_eq!(
            unsafe { abi::ironoak_parse(&mut context) },
            expected,
            "case {case}"
        );
        assert_eq!(context.status, expected);
        assert!(context.node_count <= context.node_capacity);
        assert!(context.stack_len <= context.stack_capacity);
        assert!(context.token_count <= context.token_capacity);
    }
}

#[test]
fn recovery_keeps_order_at_child_tails_and_empty_eof_ranges() {
    let mut parser = Parser::new(Language::json());
    for source in [
        "[1,2,3] @ @ @",
        "[1,@,@,@,2]",
        "@ @ [1,2,3]",
        "{\"x\":[1,2,@,@],\"y\":[3,@]}",
        "[1,2,3",
        "{\"x\":[1,2",
        "[[] @ [] @ []]",
    ] {
        let tree = parser.parse(source).unwrap();
        assert!(tree.root().has_error());
        assert_tree(&tree);
        for error in tree.errors() {
            let mut parent = error.parent();
            while let Some(node) = parent {
                assert!(node.has_error());
                parent = node.parent();
            }
        }
    }
    let source = format!("[0]{}", " @".repeat(2000));
    let tree = Parser::new(Language::json()).parse(&source).unwrap();
    assert_eq!(tree.statistics().errors, 2000);
    assert_tree(&tree);
}

#[test]
fn dfa_self_loops_keep_tails_and_longest_match_lookahead() {
    let mut parser = Parser::new(Language::json());
    for length in 0..80 {
        let source = format!("[\"{}\",12345678901234567890,true]", "a".repeat(length));
        let first = parser.parse(&source).unwrap();
        assert!(!first.root().has_error());
        assert_tree(&first);
        let offset = source.find("123").unwrap();
        let mut changed = source.clone();
        changed.insert(offset + 3, '0');
        let incremental = parser
            .reparse(
                &changed,
                Edit {
                    start_byte: offset as u32 + 3,
                    old_end_byte: offset as u32 + 3,
                    new_end_byte: offset as u32 + 4,
                },
            )
            .unwrap();
        let fresh = Parser::new(Language::json()).parse(&changed).unwrap();
        assert_eq!(incremental.nodes(), fresh.nodes());
        for bad in [
            format!("\"{}", "a".repeat(length)),
            format!("{}x", "1".repeat(length + 1)),
        ] {
            let tree = parser.parse(&bad).unwrap();
            assert!(tree.root().has_error());
            assert_tree(&tree);
        }
    }
}

#[test]
fn json_corpus_and_node_navigation() {
    let mut parser = Parser::new(Language::json());
    for source in [
        "null",
        "true",
        "false",
        "0",
        "-0.12e+3",
        "1234567890",
        "\"\"",
        r#""hello \u00e9 \n \" \\""#,
        "\"direct UTF-8: café\"",
        "[]",
        "{}",
        "[1,true,null,{},[]]",
        " {\"key\": [1, 2], \"nested\": {}} \n",
    ] {
        let tree = parser.parse(source).unwrap();
        assert!(!tree.root().has_error(), "{source}: {}", tree.sexp());
        assert_eq!(tree.statistics().errors, 0);
        assert_eq!(tree.errors().count(), 0);
        assert_tree(&tree);
    }
}

#[test]
fn recovery_returns_connected_bounded_trees() {
    let mut parser = Parser::new(Language::json());
    for source in [
        "",
        " ",
        "[",
        "{\"key\":",
        "[1,,2]",
        "[1 2]",
        "[1,]",
        "{\"x\" 2}",
        "null garbage",
        "true false",
        "[true @ false]",
        "01",
        "1.",
        "1e+",
        "\"unterminated",
        "\"bad\\q\"",
        "\"line\nbreak\"",
        "[é]",
        "]}",
    ] {
        let tree = parser.parse(source).unwrap();
        assert!(tree.root().has_error(), "{source}: {}", tree.sexp());
        assert!(tree.statistics().errors > 0);
        assert_eq!(tree.errors().count(), tree.statistics().errors as usize);
        assert_tree(&tree);
    }
}

fn same_tree(left: &Tree<'_>, right: &Tree<'_>) {
    assert_eq!(left.nodes(), right.nodes());
    assert_eq!(left.root().id(), right.root().id());
    assert_eq!(left.statistics().errors, right.statistics().errors);
}

#[test]
fn edit_reuses_safe_prefix_and_matches_fresh_parse() {
    let language = Language::json();
    let mut parser = Parser::new(language);
    parser.parse("[1,2,3,4,5]").unwrap();
    let tree = parser
        .reparse(
            "[1,2,3,40,5]",
            Edit {
                start_byte: 7,
                old_end_byte: 8,
                new_end_byte: 9,
            },
        )
        .unwrap();
    assert!(tree.statistics().reused_tokens >= 4);
    let fresh = Parser::new(language).parse(tree.source()).unwrap();
    assert!(tree.statistics().lexed_bytes < fresh.statistics().lexed_bytes);
    same_tree(&tree, &fresh);
    assert_tree(&tree);
}

#[test]
fn lexer_lookahead_and_eof_edits_are_invalidated() {
    let language = Language::json();
    for (old, new, start, old_end, new_end) in [
        ("1", "12", 1, 1, 2),
        ("1 ", "12 ", 1, 1, 2),
        ("[12]", "[1]", 2, 3, 2),
        ("[true]", "[true,false]", 5, 5, 11),
        ("[1,2]", "[1,@2]", 3, 3, 4),
        ("[1,2]", "[1,]", 3, 4, 3),
        ("[1] ", "[1]", 3, 4, 3),
    ] {
        let mut parser = Parser::new(language);
        parser.parse(old).unwrap();
        let changed = parser
            .reparse(
                new,
                Edit {
                    start_byte: start,
                    old_end_byte: old_end,
                    new_end_byte: new_end,
                },
            )
            .unwrap();
        let fresh = Parser::new(language).parse(new).unwrap();
        same_tree(&changed, &fresh);
        assert_tree(&changed);
    }
}

#[test]
fn invalid_edits_do_not_destroy_the_cache() {
    let mut parser = Parser::new(Language::json());
    parser.parse("[1,2]").unwrap();
    assert!(
        parser
            .reparse(
                "[1,3]",
                Edit {
                    start_byte: 1,
                    old_end_byte: 2,
                    new_end_byte: 2,
                }
            )
            .is_err()
    );
    let tree = parser
        .reparse(
            "[1,3]",
            Edit {
                start_byte: 3,
                old_end_byte: 4,
                new_end_byte: 4,
            },
        )
        .unwrap();
    assert!(!tree.root().has_error());
    let mut parser = Parser::new(Language::json());
    assert!(parser.reparse("0", Edit::default()).is_err());
    parser.parse("\"é\"").unwrap();
    assert!(
        parser
            .reparse(
                "\"è\"",
                Edit {
                    start_byte: 2,
                    old_end_byte: 3,
                    new_end_byte: 3,
                }
            )
            .is_err()
    );
}

#[test]
fn bounded_arenas_fail_without_a_partial_tree() {
    for (limits, expected) in [
        (
            Limits {
                nodes: 0,
                stack: 16,
                tokens: 16,
            },
            "node arena",
        ),
        (
            Limits {
                nodes: 1,
                stack: 16,
                tokens: 16,
            },
            "node arena",
        ),
        (
            Limits {
                nodes: 16,
                stack: 1,
                tokens: 16,
            },
            "parse stack",
        ),
        (
            Limits {
                nodes: 16,
                stack: 16,
                tokens: 0,
            },
            "token arena",
        ),
    ] {
        let mut parser = Parser::with_limits(Language::json(), limits);
        let error = match parser.parse("null") {
            Ok(_) => panic!("expected {expected} exhaustion"),
            Err(error) => error,
        };
        assert!(error.0.contains(expected), "{error}");
        assert!(parser.reparse("null", Edit::default()).is_err());
    }
}

#[test]
fn third_party_grammar_and_epsilon_productions_run_in_assembly() {
    let mut grammar = GrammarBuilder::new();
    let a = grammar.terminal("a", Regex::byte(b'a'), true);
    grammar.skip("space", Regex::byte(b' ').one_or_more());
    let document = grammar.nonterminal("document", true);
    let sequence = grammar.nonterminal("sequence", true);
    grammar.production(document, [sequence]);
    grammar.production(sequence, []);
    grammar.production(sequence, [a, sequence]);
    grammar.start(document);
    let grammar = grammar.compile().unwrap();
    let language = Language::from_grammar(&grammar).unwrap();
    for source in ["", "a", "aa a", " a a "] {
        let tree = Parser::new(language).parse(source).unwrap();
        assert!(!tree.root().has_error());
        assert_tree(&tree);
    }
}

#[test]
fn prefix_cache_tracks_failed_longest_match_lookahead() {
    let mut grammar = GrammarBuilder::new();
    let short = grammar.terminal("a", Regex::byte(b'a'), true);
    let long = grammar.terminal("abc", Regex::literal("abc"), true);
    let document = grammar.nonterminal("document", true);
    grammar.production(document, [short]);
    grammar.production(document, [long]);
    grammar.start(document);
    let grammar = grammar.compile().unwrap();
    let language = Language::from_grammar(&grammar).unwrap();
    let mut parser = Parser::new(language);
    parser.parse("abx").unwrap();
    let tree = parser
        .reparse(
            "abc",
            Edit {
                start_byte: 2,
                old_end_byte: 3,
                new_end_byte: 3,
            },
        )
        .unwrap();
    assert_eq!(tree.statistics().reused_tokens, 0);
    assert!(!tree.root().has_error());
    same_tree(&tree, &Parser::new(language).parse("abc").unwrap());
}

#[test]
fn deterministic_mutation_corpus_matches_full_parse() {
    let language = Language::json();
    let source = "{\"a\":[1,true,null],\"b\":-2.5}";
    let mut parser = Parser::new(language);
    let mut fresh_parser = Parser::new(language);
    for start in 0..=source.len() {
        for replacement in ["", "0", " ", "\"", "[]", "x", ",", "é"] {
            let end = (start + 1).min(source.len());
            let changed = format!("{}{}{}", &source[..start], replacement, &source[end..]);
            parser.parse(source).unwrap();
            let tree = parser
                .reparse(
                    &changed,
                    Edit {
                        start_byte: start as u32,
                        old_end_byte: end as u32,
                        new_end_byte: (start + replacement.len()) as u32,
                    },
                )
                .unwrap();
            let fresh = fresh_parser.parse(&changed).unwrap();
            same_tree(&tree, &fresh);
            assert_tree(&tree);
        }
    }
}

#[test]
fn invalid_tokens_remain_visible_as_error_nodes() {
    let tree = Parser::new(Language::json()).parse("[1,@,2]").unwrap();
    assert!(tree.nodes().iter().any(|node| node.flags & NODE_ERROR != 0));
    assert!(tree.errors().any(|node| node.text() == b"@"));
    assert_tree(&tree);
}

#[test]
fn explicit_error_productions_still_report_diagnostics() {
    let mut grammar = GrammarBuilder::new();
    let document = grammar.nonterminal("document", true);
    grammar.production(document, [ironoak_grammar::Symbol::ERROR]);
    grammar.start(document);
    let grammar = grammar.compile().unwrap();
    let tree = Parser::new(Language::from_grammar(&grammar).unwrap())
        .parse("@")
        .unwrap();
    assert!(tree.root().has_error());
    assert_eq!(tree.statistics().errors, 1);
    assert_eq!(tree.errors().count(), 1);
    assert_tree(&tree);
}

#[test]
fn repeated_random_edits_match_fresh_parses() {
    let language = Language::json();
    let mut parser = Parser::new(language);
    let mut fresh_parser = Parser::new(language);
    let mut source = String::from("{\"x\":[1,true,null]}");
    parser.parse(&source).unwrap();
    let replacements = [
        "", "[", "]", "{", "}", "0", "true", "false", "null", ",", " ", "\"", "\\", ":", "é", "\0",
        "\n", "-1.2e3",
    ];
    let mut random = 0xA5A5_0123_4567_89AB_u64;
    for _ in 0..1_000 {
        random = random.wrapping_mul(6364136223846793005).wrapping_add(1);
        let boundaries: Vec<_> = source
            .char_indices()
            .map(|(i, _)| i)
            .chain(std::iter::once(source.len()))
            .collect();
        let index = random as usize % boundaries.len();
        let start = boundaries[index];
        let end = boundaries[(index + ((random >> 32) as usize % 4)).min(boundaries.len() - 1)];
        let replacement = replacements[(random >> 16) as usize % replacements.len()];
        let changed = format!("{}{}{}", &source[..start], replacement, &source[end..]);
        let tree = parser
            .reparse(
                &changed,
                Edit {
                    start_byte: start as u32,
                    old_end_byte: end as u32,
                    new_end_byte: (start + replacement.len()) as u32,
                },
            )
            .unwrap();
        same_tree(&tree, &fresh_parser.parse(&changed).unwrap());
        assert_tree(&tree);
        source = changed;
    }
}

#[test]
fn arena_guards_survive_capacity_errors() {
    use ironoak_abi as abi;
    let grammar = ironoak_json::grammar();
    let node_guard = abi::Node {
        symbol: 0xdeadbeef,
        flags: 0x12345678,
        ..abi::Node::default()
    };
    let token_guard = abi::Token {
        symbol: 0xabcdef01,
        start_byte: 99,
        end_byte: 100,
        lookahead_end: 101,
    };
    for (node_capacity, stack_capacity, token_capacity, expected) in [
        (1, 32, 32, abi::NODE_CAPACITY),
        (32, 1, 32, abi::STACK_CAPACITY),
        (32, 32, 1, abi::TOKEN_CAPACITY),
    ] {
        let mut nodes = vec![node_guard; node_capacity + 2];
        let mut stack = vec![
            abi::StackEntry {
                state: 0xdeadbeef,
                node: 0xabcdef01
            };
            stack_capacity + 2
        ];
        let mut tokens = vec![token_guard; token_capacity + 2];
        let mut context = abi::Context {
            grammar,
            source: b"[1,2]".as_ptr(),
            source_len: 5,
            nodes: nodes[1..].as_mut_ptr(),
            node_capacity: node_capacity as u32,
            node_count: 0,
            stack: stack[1..].as_mut_ptr(),
            stack_capacity: stack_capacity as u32,
            stack_len: 0,
            tokens: tokens[1..].as_mut_ptr(),
            token_capacity: token_capacity as u32,
            token_count: 0,
            root: NONE,
            error_count: 0,
            status: 0,
            lexed_bytes: 0,
            reused_tokens: 0,
            last_error_byte: NONE,
        };
        // Each arena has guard records outside the valid capacity.
        assert_eq!(unsafe { abi::ironoak_parse(&mut context) }, expected);
        for index in [0, node_capacity + 1] {
            assert_eq!(nodes[index], node_guard);
        }
        for index in [0, stack_capacity + 1] {
            assert_eq!(
                (stack[index].state, stack[index].node),
                (0xdeadbeef, 0xabcdef01)
            );
        }
        for index in [0, token_capacity + 1] {
            assert_eq!(tokens[index], token_guard);
        }
    }
}

#[test]
fn parsers_share_immutable_grammar_tables_across_threads() {
    let language = Language::json();
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(move || {
                let mut parser = Parser::new(language);
                for _ in 0..32 {
                    let tree = parser.parse("{\"x\":[1,true,null]}").unwrap();
                    assert!(!tree.root().has_error());
                    assert_tree(&tree);
                }
            });
        }
    });
}

#[test]
fn tree_cursor_and_structural_queries_navigate_arena_without_allocation() {
    let source = "{\"alpha\": [10, 20], \"beta\": true}";
    let tree = Parser::new(Language::json()).parse(source).unwrap();
    assert!(!tree.root().has_error());

    let mut cursor = tree.walk();
    assert_eq!(cursor.depth(), 0);
    assert_eq!(cursor.node().kind(), "document");
    assert!(!cursor.goto_next_sibling());
    assert!(!cursor.goto_parent());

    let mut visited = vec![cursor.node().id()];
    while cursor.step_preorder() {
        visited.push(cursor.node().id());
    }
    assert_eq!(visited.len(), tree.nodes().len());

    cursor.reset(tree.root());
    assert!(cursor.goto_first_named_child());
    assert_eq!(cursor.node().kind(), "value");
    assert_eq!(cursor.depth(), 1);
    assert!(cursor.goto_first_named_child());
    assert_eq!(cursor.node().kind(), "object");
    assert_eq!(cursor.depth(), 2);

    let pairs: Vec<_> = tree.query_kind("pair").collect();
    assert_eq!(pairs.len(), 2);
    assert_eq!(
        std::str::from_utf8(pairs[0].text()).unwrap(),
        "\"alpha\": [10, 20]"
    );
    assert_eq!(
        std::str::from_utf8(pairs[1].text()).unwrap(),
        "\"beta\": true"
    );
    cursor.reset(pairs[0]);
    assert!(cursor.goto_first_named_child());
    assert_eq!(cursor.node().kind(), "string");
    let key_node = cursor.node();
    let val_node = key_node.next_named_sibling().unwrap();
    assert_eq!(val_node.kind(), "value");
    assert!(val_node.next_named_sibling().is_none());
    assert!(cursor.goto_next_named_sibling());
    assert_eq!(cursor.node().id(), val_node.id());
    assert!(!cursor.goto_next_named_sibling());
    assert!(cursor.goto_parent());
    assert_eq!(cursor.node().kind(), "pair");

    let twenty_offset = source.find("20").unwrap();
    let descendant = tree
        .root()
        .named_descendant_for_byte_range(twenty_offset, twenty_offset + 2);
    assert_eq!(descendant.kind(), "number");
    assert_eq!(descendant.text(), b"20");

    let mut byte_cursor = tree.root().walk();
    assert!(
        byte_cursor
            .goto_first_child_for_byte(twenty_offset)
            .is_some()
    );
    assert_eq!(byte_cursor.node().kind(), "value");

    let numbers: Vec<_> = tree
        .query_kind("number")
        .map(|node| std::str::from_utf8(node.text()).unwrap())
        .collect();
    assert_eq!(numbers, vec!["10", "20"]);
    assert_eq!(tree.query_kind("nonexistent_kind").count(), 0);
}

#[test]
fn precompiled_grammar_bytes_parse_through_assembly_runtime() {
    let mut builder = GrammarBuilder::new();
    let ident = builder.terminal("identifier", Regex::range(b'a', b'z').one_or_more(), true);
    let eq = builder.terminal("=", Regex::literal("="), false);
    let num = builder.terminal("number", Regex::range(b'0', b'9').one_or_more(), true);
    builder.skip("ws", Regex::bytes(b" \t\n").one_or_more());
    let doc = builder.nonterminal("document", true);
    let assign = builder.nonterminal("assignment", true);
    builder.production(doc, [assign]);
    builder.production(assign, [ident, eq, num]);
    builder.start(doc);

    let compiled = builder.compile().unwrap();
    let image = compiled.to_bytes();
    let loaded = ironoak_grammar::OwnedGrammar::from_bytes(&image).unwrap();
    let lang = Language::from_grammar(&loaded).unwrap();
    let tree = Parser::new(lang).parse("count = 42").unwrap();
    assert_tree(&tree);
    assert!(!tree.root().has_error());
    assert_eq!(tree.query_kind("assignment").count(), 1);
    assert_eq!(
        tree.query_kind("identifier").next().unwrap().text(),
        b"count"
    );
    assert_eq!(tree.query_kind("number").next().unwrap().text(), b"42");
}

#[test]
fn point_indexing_and_sexp_queries_match_nested_patterns_and_captures() {
    let source = "{\n  \"host\": \"localhost\",\n  \"port\": 8080\n}\n";
    let lang = Language::json();
    let tree = Parser::new(lang).parse(source).unwrap();
    assert!(!tree.root().has_error());
    assert_eq!(tree.line_count(), 5);

    let query = Query::new(
        lang,
        "; match key-value pairs\n(pair (string) @key \":\" (value (_) @val))",
    )
    .unwrap();
    assert_eq!(query.pattern_count(), 1);
    assert_eq!(query.capture_names(), &["key", "val"]);

    let matches = tree.query(&query);
    assert_eq!(matches.len(), 2);
    assert_eq!(matches[0].captures[0].name, "key");
    assert_eq!(matches[0].captures[0].node.text(), b"\"host\"");
    assert_eq!(
        matches[0].captures[0].node.start_position(),
        ironoak::Point { row: 1, column: 2 }
    );
    assert_eq!(
        matches[0].captures[0].node.end_position(),
        ironoak::Point { row: 1, column: 8 }
    );
    assert_eq!(matches[0].captures[1].name, "val");
    assert_eq!(matches[0].captures[1].node.kind(), "string");
    assert_eq!(matches[0].captures[1].node.text(), b"\"localhost\"");

    assert_eq!(matches[1].captures[0].node.text(), b"\"port\"");
    assert_eq!(
        matches[1].captures[0].node.start_position(),
        ironoak::Point { row: 2, column: 2 }
    );
    assert_eq!(matches[1].captures[1].node.kind(), "number");
    assert_eq!(matches[1].captures[1].node.text(), b"8080");
    let port_pos = matches[1].captures[1].node.start_position();
    assert_eq!(port_pos, ironoak::Point { row: 2, column: 10 });
    assert_eq!(
        tree.byte_for_point(port_pos),
        Some(matches[1].captures[1].node.byte_range().start)
    );
    assert_eq!(
        tree.byte_for_point(ironoak::Point { row: 99, column: 0 }),
        None
    );

    assert!(Query::new(lang, "").is_err());
    assert!(Query::new(lang, "(unknown_kind)").is_err());
    assert!(Query::new(lang, "(pair").is_err());
}

#[test]
fn language_to_bytes_and_precompiled_grammar_round_trip_builtin_languages() {
    for (lang, sample) in [
        (Language::json(), "{\"ok\": true}"),
        (
            Language::html(),
            "<!DOCTYPE html><html><body><p>hi</p></body></html>",
        ),
    ] {
        let image = lang.to_bytes();
        let precompiled = ironoak::PrecompiledGrammar::from_bytes(&image).unwrap();
        let tree1 = Parser::new(lang).parse(sample).unwrap();
        let tree2 = Parser::new(precompiled.language()).parse(sample).unwrap();
        assert_eq!(tree1.sexp(), tree2.sexp());
        assert_eq!(tree1.nodes(), tree2.nodes());
    }
}

#[test]
fn c_ffi_host_functions_parse_reparse_and_inspect_trees() {
    unsafe {
        assert!(ironoak::ironoak_language_builtin(std::ptr::null(), 0).is_null());
        assert!(ironoak::ironoak_language_builtin(b"unknown".as_ptr(), 7).is_null());
        let grammar = ironoak::ironoak_language_builtin(b"json".as_ptr(), 4);
        assert!(!grammar.is_null());

        let parser = ironoak::ironoak_parser_new(grammar);
        assert!(!parser.is_null());

        let src1 = b"{\n  \"count\": 1\n}";
        let tree1 = ironoak::ironoak_parser_parse(parser, src1.as_ptr(), src1.len());
        assert!(!tree1.is_null());
        assert!(!ironoak::ironoak_tree_has_error(tree1));

        let mut node_count = 0u32;
        let nodes_ptr = ironoak::ironoak_tree_nodes(tree1, &mut node_count);
        assert!(!nodes_ptr.is_null());
        assert!(node_count > 0);
        let root_id = ironoak::ironoak_tree_root(tree1);
        assert!((root_id as u32) < node_count);

        let mut row = 0usize;
        let mut col = 0usize;
        ironoak::ironoak_tree_point_for_byte(tree1, 13, &mut row, &mut col);
        assert_eq!((row, col), (1, 11));
        ironoak::ironoak_tree_free(tree1);

        let src2 = b"{\n  \"count\": 2\n}";
        let edit = Edit {
            start_byte: 13,
            old_end_byte: 14,
            new_end_byte: 14,
        };
        let tree2 = ironoak::ironoak_parser_reparse(parser, src2.as_ptr(), src2.len(), &edit);
        assert!(!tree2.is_null());
        assert!(!ironoak::ironoak_tree_has_error(tree2));
        ironoak::ironoak_tree_free(tree2);

        ironoak::ironoak_parser_free(parser);
    }
}

#[test]
fn resumed_prefix_reparse_matches_fresh_nodes_across_abis() {
    let cases: &[(&str, Language<'static>, String, &str, &str)] = &[
        (
            "go",
            Language::go(),
            format!(
                "package main\n{}\nfunc tail() int {{ return 100 }}\n",
                (0..300)
                    .map(|i| format!("func f{i}(x int) int {{ return x + {i} }}\n"))
                    .collect::<String>()
            ),
            "return 100",
            "return 200",
        ),
        (
            "python",
            Language::python(),
            format!(
                "{}def tail():\n    return 100\n",
                (0..260)
                    .map(|i| format!("def f{i}(x):\n    return x + {i}\n\n"))
                    .collect::<String>()
            ),
            "return 100",
            "return 200",
        ),
        (
            "python_nested_dict",
            Language::python(),
            format!(
                "def make_schema():\n    return {{\n{}        \"tail\": {{\"value\": 100}},\n    }}\n",
                (0..260)
                    .map(|i| format!("        \"k{i}\": {{\"a\": {i}, \"b\": [1, 2, {i}]}},\n"))
                    .collect::<String>()
            ),
            "\"value\": 100",
            "\"value\": 200",
        ),
        (
            "python_indented_block",
            Language::python(),
            format!(
                "class Container:\n    def run(self, x):\n        if x:\n{}            return 100\n",
                (0..220)
                    .map(|i| format!("            x = x + {i}\n"))
                    .collect::<String>()
            ),
            "return 100",
            "return 200",
        ),
        (
            "rust",
            Language::rust(),
            format!(
                "{}fn tail() -> i32 {{ 100 }}\n",
                (0..260)
                    .map(|i| format!("fn f{i}(x: i32) -> i32 {{ x + {i} }}\n"))
                    .collect::<String>()
            ),
            "{ 100 }",
            "{ 200 }",
        ),
        (
            "php",
            Language::php(),
            format!(
                "<?php\n{}function tail() {{ return 100; }}\n",
                (0..260)
                    .map(|i| format!("function f{i}($x) {{ return $x + {i}; }}\n"))
                    .collect::<String>()
            ),
            "return 100;",
            "return 200;",
        ),
        (
            "cpp",
            Language::cpp(),
            format!(
                "typedef int my_int;\n{}my_int tail() {{ return (my_int)100; }}\n",
                (0..220)
                    .map(|i| format!("my_int f{i}(my_int x) {{ return (my_int)(x + {i}); }}\n"))
                    .collect::<String>()
            ),
            "(my_int)100",
            "(my_int)200",
        ),
    ];

    for (name, lang, src, old, new) in cases {
        assert!(src.len() >= 4096, "{name} fixture too small for resume");
        let limits = Limits {
            nodes: 262_144,
            stack: 16_384,
            tokens: 131_072,
        };
        let mut parser = Parser::with_limits(*lang, limits);
        let base = parser.parse(src).unwrap();
        assert_eq!(base.statistics().errors, 0, "{name} base");
        drop(base);

        let pos = src.rfind(old).unwrap();
        let edited = format!("{}{}{}", &src[..pos], new, &src[pos + old.len()..]);
        let edit = Edit {
            start_byte: pos as u32,
            old_end_byte: (pos + old.len()) as u32,
            new_end_byte: (pos + new.len()) as u32,
        };
        let reparsed = parser.reparse(&edited, edit).unwrap();
        let fresh = Parser::with_limits(*lang, limits).parse(&edited).unwrap();
        assert_eq!(reparsed.statistics().errors, 0, "{name} reparsed");
        assert_eq!(
            reparsed.nodes(),
            fresh.nodes(),
            "{name} resumed reparse nodes differed from fresh parse"
        );
        drop(reparsed);

        // Toggle back to original to verify snapshots survived resumed reparse.
        let back_edit = Edit {
            start_byte: pos as u32,
            old_end_byte: (pos + new.len()) as u32,
            new_end_byte: (pos + old.len()) as u32,
        };
        let restored = parser.reparse(src, back_edit).unwrap();
        let fresh_orig = Parser::with_limits(*lang, limits).parse(src).unwrap();
        assert_eq!(restored.nodes(), fresh_orig.nodes(), "{name} restored");
    }
}
