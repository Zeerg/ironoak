use ironoak::{Edit, Language, Limits, Parser, PrecompiledGrammar};
use ironoak_abi as abi;
use ironoak_grammar::{GrammarBuilder, Regex};

mod common;
use common::assert_tree;

#[test]
fn prefix_actions_keep_probe_ranges_images_and_cached_token_boundaries() {
    let mut builder = GrammarBuilder::new();
    let probe = builder.terminal("probe", Regex::literal("a bc"), true);
    let plain = builder.terminal("plain", Regex::byte(b'a'), true);
    let word = builder.terminal("word", Regex::range(b'a', b'z').one_or_more(), true);
    builder.skip("space", Regex::byte(b' ').one_or_more());
    let body = builder.lexer_mode("body");
    builder.copy_lexer_mode(ironoak_grammar::LexerMode::DEFAULT, body);
    builder.set_token_modes(probe, &[ironoak_grammar::LexerMode::DEFAULT]);
    builder.set_token_modes(plain, &[ironoak_grammar::LexerMode::DEFAULT]);
    builder.set_token_modes(word, &[body]);
    let switch = abi::ModeAction {
        operation: abi::MODE_SWITCH,
        target: body.id(),
    };
    builder.mode_action(
        ironoak_grammar::LexerMode::DEFAULT,
        probe,
        switch.with_prefix(1),
    );
    builder.mode_action(ironoak_grammar::LexerMode::DEFAULT, plain, switch);
    let document = builder.nonterminal("document", true);
    builder.production(document, [probe, word]);
    builder.production(document, [plain, word]);
    builder.start(document);
    let owned = builder.compile().unwrap();
    let language = Language::from_grammar(&owned).unwrap();
    let image = PrecompiledGrammar::from_bytes(&language.to_bytes()).unwrap();
    let loaded = image.language();
    for source in ["a bc", "a xy", "a b"] {
        let original = Parser::new(language).parse(source).unwrap();
        let restored = Parser::new(loaded).parse(source).unwrap();
        assert_eq!(original.statistics().errors, 0);
        assert_eq!(original.nodes(), restored.nodes());
        assert_eq!(original.statistics(), restored.statistics());
        assert_tree(&original);
        let mut parser = Parser::new(loaded);
        for offset in 0..=source.len() {
            let end = (offset + 1).min(source.len());
            for replacement in ["", "x", "b", "c", " ", "bc"] {
                parser.parse(source).unwrap();
                let changed = format!("{}{}{}", &source[..offset], replacement, &source[end..]);
                let incremental = parser
                    .reparse(
                        &changed,
                        Edit {
                            start_byte: offset as u32,
                            old_end_byte: end as u32,
                            new_end_byte: (offset + replacement.len()) as u32,
                        },
                    )
                    .unwrap();
                let fresh = Parser::new(loaded).parse(&changed).unwrap();
                assert_eq!(
                    incremental.nodes(),
                    fresh.nodes(),
                    "{source}: {offset} {replacement:?}"
                );
                assert_eq!(incremental.statistics().errors, fresh.statistics().errors);
                assert_tree(&incremental);
            }
        }
    }
    let mut nodes = [abi::Node::default(); 16];
    let mut stack = [abi::StackEntry::default(); 16];
    let mut tokens = [abi::Token::default(); 16];
    let descriptor = owned.as_mode_abi().unwrap();
    let mut context = abi::Context {
        grammar: &descriptor.common,
        source: b"a bc".as_ptr(),
        source_len: 4,
        nodes: nodes.as_mut_ptr(),
        node_capacity: 16,
        node_count: 0,
        stack: stack.as_mut_ptr(),
        stack_capacity: 16,
        stack_len: 0,
        tokens: tokens.as_mut_ptr(),
        token_capacity: 16,
        token_count: 0,
        root: abi::NONE,
        error_count: 0,
        status: 0,
        lexed_bytes: 0,
        reused_tokens: 0,
        last_error_byte: abi::NONE,
    };
    assert_eq!(unsafe { abi::ironoak_parse_modes(&mut context) }, abi::OK);
    assert_eq!(tokens[0].start_byte, 0);
    assert_eq!(tokens[0].end_byte, 1);
    assert_eq!(tokens[0].lookahead_end, 4);
    assert_eq!(tokens[1].start_byte, 1);
    let terminals = descriptor.common.terminal_count as usize;
    let mut actions =
        unsafe { std::slice::from_raw_parts(descriptor.mode_actions, terminals * 2) }.to_vec();
    actions[owned.symbol_id(probe).unwrap() as usize] = switch.with_prefix(5);
    let invalid = abi::ModeGrammar {
        common: unsafe { std::ptr::read(&descriptor.common) },
        mode_count: descriptor.mode_count,
        reserved: 0,
        mode_start_states: descriptor.mode_start_states,
        mode_actions: actions.as_ptr(),
    };
    context.grammar = &invalid.common;
    context.token_count = 0;
    assert_eq!(
        unsafe { abi::ironoak_parse_modes(&mut context) },
        abi::INVALID_TABLE
    );
    assert!(context.node_count <= context.node_capacity);
    assert!(context.token_count <= context.token_capacity);
}

#[test]
fn mode_actions_replay_cached_tokens_and_nested_delimiters() {
    let mut builder = GrammarBuilder::new();
    let word = builder.terminal("word", Regex::range(b'a', b'z').one_or_more(), true);
    let quote = builder.terminal("quote", Regex::byte(b'`'), false);
    let space = builder.skip("space", Regex::byte(b' ').one_or_more());
    let open = builder.terminal("open", Regex::byte(b'{'), false);
    let close = builder.terminal("close", Regex::byte(b'}'), false);
    let document = builder.nonterminal("document", true);
    let parts = builder.nonterminal("parts", false);
    let part = builder.nonterminal("part", true);
    builder.production(document, [parts]);
    builder.production(parts, []);
    builder.production(parts, [parts, part]);
    builder.production(part, [word]);
    builder.production(part, [quote, word, quote]);
    builder.production(part, [open, parts, close]);
    builder.start(document);
    let owned = builder.compile().unwrap();
    let flat = owned.as_abi();
    let mut common = unsafe { std::ptr::read(flat) };
    common.abi_version = abi::MODE_ABI_VERSION;
    let starts = [0, 0];
    let invalid_starts = [flat.lexer_state_count, 0];
    let terminals = flat.terminal_count as usize;
    let mut actions = vec![abi::ModeAction::default(); terminals * 2];
    let quote = owned.symbol_id(quote).unwrap() as usize;
    let space = owned.symbol_id(space).unwrap() as usize;
    let open = owned.symbol_id(open).unwrap() as usize;
    let close = owned.symbol_id(close).unwrap() as usize;
    actions[quote] = abi::ModeAction {
        operation: abi::MODE_PUSH,
        target: 1,
    };
    actions[terminals + quote].operation = abi::MODE_POP;
    actions[open].operation = abi::MODE_OPEN;
    actions[close].operation = abi::MODE_CLOSE;
    actions[terminals + open].operation = abi::MODE_OPEN;
    actions[terminals + close].operation = abi::MODE_CLOSE;
    let descriptor = abi::ModeGrammar {
        common,
        mode_count: 2,
        reserved: 0,
        mode_start_states: starts.as_ptr(),
        mode_actions: actions.as_ptr(),
    };
    let language = unsafe { Language::from_mode_raw(&descriptor) }.unwrap();
    assert!(unsafe { Language::from_raw(&descriptor.common) }.is_err());
    for case in 0..11 {
        let mut invalid = abi::ModeGrammar {
            common: unsafe { std::ptr::read(&descriptor.common) },
            mode_count: 2,
            reserved: 0,
            mode_start_states: starts.as_ptr(),
            mode_actions: actions.as_ptr(),
        };
        let mut changed_actions = actions.clone();
        match case {
            0 => invalid.mode_count = 0,
            1 => invalid.mode_count = abi::MAX_LEXER_MODES + 1,
            2 => invalid.reserved = 1,
            3 => invalid.mode_start_states = invalid_starts.as_ptr(),
            4 => changed_actions[quote].target = 2,
            5 => changed_actions[quote].operation = abi::MODE_BEGIN + 1,
            6 => changed_actions[0].operation = abi::MODE_OPEN,
            8..=10 => {
                changed_actions[quote] = abi::ModeAction {
                    operation: if case == 8 {
                        abi::MODE_SWITCH
                    } else {
                        abi::MODE_ENTER
                    },
                    target: if case == 10 { 2 << 16 } else { 2 },
                };
            }
            _ => {
                changed_actions[quote] = abi::ModeAction {
                    operation: abi::MODE_POP,
                    target: 1,
                }
            }
        }
        invalid.mode_actions = changed_actions.as_ptr();
        assert!(
            unsafe { Language::from_mode_raw(&invalid) }.is_err(),
            "case {case}"
        );
    }
    for source in [
        "alpha `beta` gamma",
        "alpha { beta {gamma} }",
        "`alpha` {beta}",
    ] {
        let mut parser = Parser::new(language);
        let first = parser.parse(source).unwrap();
        let expected = Parser::new(Language::from_grammar(&owned).unwrap())
            .parse(source)
            .unwrap();
        assert_eq!(
            first.nodes(),
            expected.nodes(),
            "flat and mode wrapper nodes differ"
        );
        assert_eq!(first.statistics().errors, 0, "{}", first.sexp());
        assert_tree(&first);
        for start in 0..=source.len() {
            let old_end = (start + 1).min(source.len());
            for replacement in ["", "x", "`", "{", "}", " "] {
                let changed = format!("{}{}{}", &source[..start], replacement, &source[old_end..]);
                parser.parse(source).unwrap();
                let edit = Edit {
                    start_byte: start as u32,
                    old_end_byte: old_end as u32,
                    new_end_byte: (start + replacement.len()) as u32,
                };
                let reused = parser.reparse(&changed, edit);
                let fresh = Parser::new(language).parse(&changed);
                match (reused, fresh) {
                    (Ok(reused), Ok(fresh)) => {
                        assert_eq!(reused.nodes(), fresh.nodes(), "{changed}");
                        assert_eq!(reused.statistics().errors, fresh.statistics().errors);
                        assert_tree(&reused);
                    }
                    (Err(reused), Err(fresh)) => assert_eq!(reused.to_string(), fresh.to_string()),
                    _ => panic!("fresh and cached status differ: {changed}"),
                }
            }
        }
    }
    let mut invalid_actions = actions.clone();
    invalid_actions[space].operation = abi::MODE_POP;
    let invalid = abi::ModeGrammar {
        mode_actions: invalid_actions.as_ptr(),
        ..descriptor
    };
    let language = unsafe { Language::from_mode_raw(&invalid) }.unwrap();
    assert!(Parser::new(language).parse("alpha beta").is_err());
    let small = Limits {
        nodes: 1,
        ..Limits::default()
    };
    assert!(Parser::with_limits(language, small).parse("alpha").is_err());
    let mut deep_actions = actions.clone();
    deep_actions[terminals + quote] = actions[quote];
    let deep = abi::ModeGrammar {
        mode_actions: deep_actions.as_ptr(),
        ..invalid
    };
    let language = unsafe { Language::from_mode_raw(&deep) }.unwrap();
    assert!(
        Parser::new(language)
            .parse(&"`".repeat(64))
            .err()
            .unwrap()
            .to_string()
            .contains("lexer mode stack")
    );
    deep_actions[terminals + quote] = abi::ModeAction {
        operation: abi::MODE_ENTER,
        target: 1 << 16 | 1,
    };
    let deep = abi::ModeGrammar {
        mode_actions: deep_actions.as_ptr(),
        ..deep
    };
    let language = unsafe { Language::from_mode_raw(&deep) }.unwrap();
    assert!(
        Parser::new(language)
            .parse(&"`".repeat(64))
            .err()
            .unwrap()
            .to_string()
            .contains("lexer mode stack")
    );
}

#[test]
fn skipped_token_actions_change_the_next_mode_and_replay() {
    let mut builder = GrammarBuilder::new();
    let first = builder.terminal("first", Regex::byte(b'a'), true);
    let second = builder.terminal("second", Regex::byte(b'a'), true);
    let separator = builder.skip("separator", Regex::byte(b' '));
    let mode = builder.lexer_mode("second");
    builder.set_token_modes(second, &[mode]);
    builder.mode_action(
        ironoak_grammar::LexerMode::DEFAULT,
        separator,
        abi::ModeAction {
            operation: abi::MODE_PUSH,
            target: mode.id(),
        },
    );
    let document = builder.nonterminal("document", true);
    builder.production(document, [first, second]);
    builder.start(document);
    let owned = builder.compile().unwrap();
    let language = Language::from_grammar(&owned).unwrap();
    let mut parser = Parser::new(language);
    let tree = parser.parse("a a").unwrap();
    assert_eq!(tree.statistics().errors, 0);
    assert_tree(&tree);
    let reused = parser
        .reparse(
            "a a",
            Edit {
                start_byte: 3,
                old_end_byte: 3,
                new_end_byte: 3,
            },
        )
        .unwrap();
    let fresh = Parser::new(language).parse("a a").unwrap();
    assert_eq!(reused.nodes(), fresh.nodes());
    assert!(reused.statistics().reused_tokens > 0);
}

#[test]
fn raw_modes_reject_bad_actions_and_bound_partial_arenas() {
    let mut builder = GrammarBuilder::new();
    let word = builder.terminal("word", Regex::byte(b'a'), true);
    let second = builder.lexer_mode("second");
    builder.copy_lexer_mode(ironoak_grammar::LexerMode::DEFAULT, second);
    let document = builder.nonterminal("document", true);
    builder.production(document, [word]);
    builder.start(document);
    let owned = builder.compile().unwrap();
    let original = owned.as_mode_abi().unwrap();
    let symbol = owned.symbol_id(word).unwrap() as usize;
    let terminals = original.common.terminal_count as usize;
    for case in 0..11 {
        let starts = if case == 5 {
            [original.common.lexer_state_count, 0]
        } else {
            [0, 0]
        };
        let mut actions = vec![abi::ModeAction::default(); terminals * 2];
        match case {
            3 => actions[symbol].operation = abi::MODE_BEGIN + 1,
            4 => {
                actions[symbol] = abi::ModeAction {
                    operation: abi::MODE_PUSH,
                    target: 2,
                }
            }
            6 => actions[symbol].operation = abi::MODE_POP,
            10 => {
                actions[symbol] = abi::ModeAction {
                    operation: abi::MODE_BEGIN,
                    target: 3,
                }
            }
            7..=9 => {
                actions[symbol] = abi::ModeAction {
                    operation: if case == 7 {
                        abi::MODE_SWITCH
                    } else {
                        abi::MODE_ENTER
                    },
                    target: if case == 9 { 2 << 16 } else { 2 },
                };
            }
            _ => {}
        }
        let descriptor = abi::ModeGrammar {
            common: unsafe { std::ptr::read(&original.common) },
            mode_count: 2,
            reserved: 0,
            mode_start_states: starts.as_ptr(),
            mode_actions: actions.as_ptr(),
        };
        let mut nodes = [abi::Node::default(); 16];
        let mut stack = [abi::StackEntry::default(); 16];
        let mut tokens = [abi::Token::default(); 16];
        let mut context = abi::Context {
            grammar: &descriptor.common,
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
            root: abi::NONE,
            error_count: 0,
            status: 0,
            lexed_bytes: 0,
            reused_tokens: 0,
            last_error_byte: abi::NONE,
        };
        let expected = [
            abi::NODE_CAPACITY,
            abi::STACK_CAPACITY,
            abi::TOKEN_CAPACITY,
            abi::INVALID_TABLE,
            abi::INVALID_TABLE,
            abi::INVALID_TABLE,
            abi::INVALID_TABLE,
            abi::INVALID_TABLE,
            abi::INVALID_TABLE,
            abi::INVALID_TABLE,
            abi::INVALID_TABLE,
        ][case];
        assert_eq!(
            unsafe { abi::ironoak_parse_modes(&mut context) },
            expected,
            "case {case}"
        );
        assert_eq!(context.status, expected);
        assert!(context.node_count <= context.node_capacity);
        assert!(context.stack_len <= context.stack_capacity);
        assert!(context.token_count <= context.token_capacity);
        assert_eq!(
            unsafe { abi::ironoak_parse(&mut context) },
            abi::INVALID_ABI
        );
    }
}

#[test]
fn captured_delimiters_match_lines_and_replay_after_edits() {
    let mut builder = GrammarBuilder::new();
    let opener = builder.terminal("opener", Regex::byte(b'~'), false);
    let newline = builder.terminal("newline", Regex::byte(b'\n'), false);
    let delimiter = builder.terminal("delimiter", Regex::range(b'A', b'Z').one_or_more(), true);
    let quoted = builder.terminal(
        "quoted_delimiter",
        Regex::sequence([
            Regex::byte(b'\''),
            Regex::range(b'A', b'Z').one_or_more(),
            Regex::byte(b'\''),
        ]),
        true,
    );
    let text = builder.terminal(
        "body_text",
        Regex::Bytes(vec![(1, 9), (11, 255)]).one_or_more(),
        true,
    );
    let end = builder.terminal("end", Regex::choice([]), true);
    let capture = builder.lexer_mode("capture");
    let body = builder.lexer_mode("body");
    builder.set_token_modes(delimiter, &[capture]);
    builder.set_token_modes(quoted, &[capture]);
    builder.set_token_modes(text, &[body]);
    builder.set_token_modes(end, &[]);
    builder.set_token_modes(newline, &[ironoak_grammar::LexerMode::DEFAULT, body]);
    builder.mode_action(
        ironoak_grammar::LexerMode::DEFAULT,
        opener,
        abi::ModeAction {
            operation: abi::MODE_PUSH,
            target: capture.id(),
        },
    );
    builder.capture_delimiter(capture, delimiter, body, end, abi::CAPTURE_STRIP_TABS);
    builder.capture_delimiter(
        capture,
        quoted,
        body,
        end,
        abi::CAPTURE_TRIM_PAIR | abi::CAPTURE_STRIP_TABS,
    );
    builder.mode_action(
        ironoak_grammar::LexerMode::DEFAULT,
        newline,
        abi::ModeAction {
            operation: abi::MODE_BEGIN,
            target: 0,
        },
    );
    builder.mode_action(
        body,
        end,
        abi::ModeAction {
            operation: abi::MODE_POP,
            target: 0,
        },
    );
    let document = builder.nonterminal("document", true);
    let lines = builder.nonterminal("lines", false);
    let name = builder.nonterminal("name", true);
    builder.production(document, [opener, name, newline, lines, end]);
    builder.production(document, [opener, name, opener, name, newline, lines, end]);
    builder.production(document, [opener, name, newline, lines, end, newline]);
    builder.production(name, [delimiter]);
    builder.production(name, [quoted]);
    builder.production(lines, []);
    builder.production(lines, [lines, text, newline]);
    builder.production(lines, [lines, newline]);
    builder.start(document);
    let owned = builder.compile().unwrap();
    let language = Language::from_grammar(&owned).unwrap();
    let descriptor = owned.as_mode_abi().unwrap();
    let token_count = descriptor.common.terminal_count as usize;
    let original_actions = unsafe {
        std::slice::from_raw_parts(
            descriptor.mode_actions,
            descriptor.mode_count as usize * token_count,
        )
    };
    let delimiter_id = owned.symbol_id(delimiter).unwrap() as usize;
    let newline_id = owned.symbol_id(newline).unwrap() as usize;
    for case in 0..9 {
        let mut actions = original_actions.to_vec();
        let action = &mut actions[capture.id() as usize * token_count + delimiter_id];
        match case {
            0 => action.target |= 1 << 29,
            1 => action.target = (action.target & !255) | descriptor.mode_count,
            2 => action.target = (action.target & !0xffff00) | (token_count as u32) << 8,
            3 => action.target &= !0xffff00,
            4 => action.target |= 1 << 24,
            5 => actions[owned.symbol_id(opener).unwrap() as usize] = *action,
            6 => {
                actions[newline_id] = abi::ModeAction {
                    operation: abi::MODE_BEGIN,
                    target: descriptor.mode_count + 1,
                }
            }
            7 => {}
            _ => actions[body.id() as usize * token_count + newline_id].operation = abi::MODE_BEGIN,
        }
        if case == 7 {
            actions
                [capture.id() as usize * token_count + owned.symbol_id(quoted).unwrap() as usize] =
                abi::ModeAction {
                    operation: abi::MODE_PUSH,
                    target: capture.id(),
                };
        }
        let raw = abi::ModeGrammar {
            common: unsafe { std::ptr::read(&descriptor.common) },
            mode_count: descriptor.mode_count,
            reserved: 0,
            mode_start_states: descriptor.mode_start_states,
            mode_actions: actions.as_ptr(),
        };
        if case < 4 || case == 6 {
            assert!(
                unsafe { Language::from_mode_raw(&raw) }.is_err(),
                "case {case}"
            );
        }
        let source = if case == 7 {
            format!("~{}", "'A'".repeat(70))
        } else {
            "~A\nbody\nA".to_owned()
        };
        let mut nodes = vec![abi::Node::default(); 1024];
        let mut stack = vec![abi::StackEntry::default(); 1024];
        let mut tokens = vec![abi::Token::default(); 1024];
        let mut context = abi::Context {
            grammar: &raw.common,
            source: source.as_ptr(),
            source_len: source.len() as u64,
            nodes: nodes.as_mut_ptr(),
            node_capacity: nodes.len() as u32,
            node_count: 0,
            stack: stack.as_mut_ptr(),
            stack_capacity: stack.len() as u32,
            stack_len: 0,
            tokens: tokens.as_mut_ptr(),
            token_capacity: tokens.len() as u32,
            token_count: 0,
            root: abi::NONE,
            error_count: 0,
            status: 0,
            lexed_bytes: 0,
            reused_tokens: 0,
            last_error_byte: abi::NONE,
        };
        let status = unsafe { abi::ironoak_parse_modes(&mut context) };
        assert_eq!(
            status,
            if case == 7 {
                abi::MODE_CAPACITY
            } else if case == 8 {
                abi::OK
            } else {
                abi::INVALID_TABLE
            },
            "case {case}"
        );
        assert!(context.node_count <= context.node_capacity);
        assert!(context.token_count <= context.token_capacity);
        assert!(context.stack_len <= context.stack_capacity);
    }
    let duplicate = Parser::new(language).parse("~A~B\nB");
    assert!(matches!(duplicate, Err(error) if error.to_string().contains("mode stack")));
    for source in ["~TAG\nbody\nTAG", "~'TAG'\nbody\n\tTAG\n", "~X\nXY\nX"] {
        let tree = Parser::new(language).parse(source).unwrap();
        assert_eq!(tree.statistics().errors, 0, "{source}\n{}", tree.sexp());
        assert_tree(&tree);
    }
    for source in ["~TAG\nbody\nOTHER", "~TAG\nTAGsuffix\n", "~TAG\n TAG\n"] {
        let tree = Parser::new(language).parse(source).unwrap();
        assert!(tree.root().has_error(), "accepted {source}");
        assert_tree(&tree);
    }
    let source = "~TAG\nTAGsuffix\nbody\n\tTAG\n";
    let mut parser = Parser::new(language);
    for offset in 0..=source.len() {
        for replacement in ["", "X", "\n", "\t", "'", "TAG"] {
            parser.parse(source).unwrap();
            let end = (offset + 1).min(source.len());
            let mut changed = source.to_owned();
            changed.replace_range(offset..end, replacement);
            let reused = parser.reparse(
                &changed,
                Edit {
                    start_byte: offset as u32,
                    old_end_byte: end as u32,
                    new_end_byte: (offset + replacement.len()) as u32,
                },
            );
            let fresh = Parser::new(language).parse(&changed);
            match (reused, fresh) {
                (Ok(reused), Ok(fresh)) => {
                    assert_eq!(reused.nodes(), fresh.nodes(), "{offset} {replacement:?}");
                    assert_eq!(reused.statistics().errors, fresh.statistics().errors);
                    assert_tree(&reused);
                }
                (Err(reused), Err(fresh)) => assert_eq!(reused.to_string(), fresh.to_string()),
                _ => panic!("status differs at {offset}: {replacement:?}"),
            }
        }
    }
}

fn captured_identifier_grammar(flags: u32) -> (ironoak_grammar::OwnedGrammar, u32, u32) {
    let mut builder = GrammarBuilder::new();
    let opener = builder.terminal("opener", Regex::byte(b'~'), false);
    let delimiter = builder.terminal("delimiter", Regex::range(b'A', b'Z').one_or_more(), true);
    let newline = builder.terminal("newline", Regex::byte(b'\n'), false);
    let suffix = builder.terminal("suffix", Regex::bytes(b";,)]"), true);
    let text = builder.terminal(
        "text",
        Regex::Bytes(vec![(0, 9), (11, 255)]).one_or_more(),
        true,
    );
    let end = builder.terminal("end", Regex::choice([]), true);
    let capture = builder.lexer_mode("capture");
    let header = builder.lexer_mode("header");
    let body = builder.lexer_mode("body");
    builder.set_token_modes(delimiter, &[capture]);
    builder.set_token_modes(text, &[body]);
    builder.set_token_modes(end, &[]);
    builder.set_token_modes(newline, &[header, body]);
    builder.mode_action(
        ironoak_grammar::LexerMode::DEFAULT,
        opener,
        abi::ModeAction {
            operation: abi::MODE_ENTER,
            target: header.id() << 16 | capture.id(),
        },
    );
    builder.capture_delimiter(
        capture,
        delimiter,
        body,
        end,
        abi::CAPTURE_IDENTIFIER_BOUNDARY | flags,
    );
    builder.mode_action(
        header,
        newline,
        abi::ModeAction {
            operation: abi::MODE_BEGIN,
            target: 1,
        },
    );
    builder.mode_action(
        body,
        end,
        abi::ModeAction {
            operation: abi::MODE_POP,
            target: 0,
        },
    );
    let document = builder.nonterminal("document", true);
    let lines = builder.nonterminal("lines", false);
    builder.production(document, [opener, delimiter, newline, lines, end, suffix]);
    builder.production(document, [opener, delimiter, newline, lines, end]);
    builder.production(lines, []);
    builder.production(lines, [lines, text, newline]);
    builder.production(lines, [lines, newline]);
    builder.start(document);
    let owned = builder.compile().unwrap();
    let end = owned.symbol_id(end).unwrap();
    let suffix = owned.symbol_id(suffix).unwrap();
    (owned, end, suffix)
}

#[test]
fn captured_identifier_boundaries_preserve_suffixes_and_replay() {
    let (owned, end, suffix) = captured_identifier_grammar(0);
    let language = Language::from_grammar(&owned).unwrap();
    for punctuation in [";", ",", ")", "]", ""] {
        let source = format!("~TAG\nTAGsuffix\nTAG1\nTAG_\nTAG\u{e9}\nTAG{punctuation}");
        let tree = Parser::new(language).parse(&source).unwrap();
        assert_eq!(tree.statistics().errors, 0, "{source}\n{}", tree.sexp());
        assert_tree(&tree);
        assert!(
            tree.nodes()
                .iter()
                .any(|node| language.symbol_name(node.symbol) == Some("end")
                    && &source[node.start_byte as usize..node.end_byte as usize] == "TAG")
        );
    }
    let source = "~TAG\nTAGx\nbody\nTAG;";
    let mut nodes = vec![abi::Node::default(); 256];
    let mut stack = vec![abi::StackEntry::default(); 256];
    let mut tokens = vec![abi::Token::default(); 256];
    let mut context = abi::Context {
        grammar: owned.as_abi(),
        source: source.as_ptr(),
        source_len: source.len() as u64,
        nodes: nodes.as_mut_ptr(),
        node_capacity: nodes.len() as u32,
        node_count: 0,
        stack: stack.as_mut_ptr(),
        stack_capacity: stack.len() as u32,
        stack_len: 0,
        tokens: tokens.as_mut_ptr(),
        token_capacity: tokens.len() as u32,
        token_count: 0,
        root: abi::NONE,
        error_count: 0,
        status: 0,
        lexed_bytes: 0,
        reused_tokens: 0,
        last_error_byte: abi::NONE,
    };
    assert_eq!(unsafe { abi::ironoak_parse_modes(&mut context) }, abi::OK);
    assert_eq!(context.error_count, 0);
    let end_symbol = end;
    let token = tokens[..context.token_count as usize]
        .iter()
        .find(|token| token.symbol == end_symbol)
        .unwrap();
    assert_eq!(
        &source[token.start_byte as usize..token.end_byte as usize],
        "TAG"
    );
    assert_eq!(token.lookahead_end, token.end_byte + 1);
    assert_eq!(
        tokens[..context.token_count as usize]
            .iter()
            .find(|token| token.symbol == suffix)
            .unwrap()
            .start_byte,
        token.end_byte
    );
    let mut parser = Parser::new(language);
    for offset in 0..=source.len() {
        for replacement in ["", "A", "_", "0", ";", "\n"] {
            parser.parse(source).unwrap();
            let end = (offset + 1).min(source.len());
            let mut changed = source.to_owned();
            changed.replace_range(offset..end, replacement);
            let edit = Edit {
                start_byte: offset as u32,
                old_end_byte: end as u32,
                new_end_byte: (offset + replacement.len()) as u32,
            };
            let reused = parser.reparse(&changed, edit).unwrap();
            let fresh = Parser::new(language).parse(&changed).unwrap();
            assert_eq!(reused.nodes(), fresh.nodes(), "{offset} {replacement:?}");
            assert_eq!(reused.statistics().errors, fresh.statistics().errors);
            assert_tree(&reused);
        }
    }
}

#[test]
fn captured_indentation_checks_body_prefixes_and_replays_cached_tokens() {
    let (owned, end, _) = captured_identifier_grammar(abi::CAPTURE_VALIDATE_INDENT);
    let language = Language::from_grammar(&owned).unwrap();
    for (source, valid) in [
        ("~TAG\n  body\n  TAG;", true),
        ("~TAG\n\tbody\n\tTAG;", true),
        ("~TAG\n   body\n \n  TAG;", true),
        ("~TAG\n  \tbody\n  TAG;", true),
        ("~TAG\n  TAGsuffix\n  TAG1\n  TAG_\n  TAG;", true),
        ("~TAG\n  TAG", true),
        ("~TAG\nbody\nTAG;", true),
        ("~TAG\n body\n  TAG;", false),
        ("~TAG\n \tbody\n  TAG;", false),
        ("~TAG\n  body\n \tTAG;", false),
        ("~TAG\n  body\n\tTAG;", false),
        ("~TAG\n  body\n\t\n  TAG;", false),
        ("~TAG\n  body\n  TAGsuffix;", false),
    ] {
        let tree = Parser::new(language).parse(source).unwrap();
        assert_eq!(
            tree.statistics().errors == 0,
            valid,
            "{source}\n{}",
            tree.sexp()
        );
        assert_tree(&tree);
    }
    let source = "~TAG\n  body\n  TAG;";
    let mut nodes = [abi::Node::default(); 256];
    let mut stack = [abi::StackEntry::default(); 256];
    let mut tokens = [abi::Token::default(); 256];
    let mut context = abi::Context {
        grammar: owned.as_abi(),
        source: source.as_ptr(),
        source_len: source.len() as u64,
        nodes: nodes.as_mut_ptr(),
        node_capacity: nodes.len() as u32,
        node_count: 0,
        stack: stack.as_mut_ptr(),
        stack_capacity: stack.len() as u32,
        stack_len: 0,
        tokens: tokens.as_mut_ptr(),
        token_capacity: tokens.len() as u32,
        token_count: 0,
        root: abi::NONE,
        error_count: 0,
        status: 0,
        lexed_bytes: 0,
        reused_tokens: 0,
        last_error_byte: abi::NONE,
    };
    assert_eq!(unsafe { abi::ironoak_parse_modes(&mut context) }, abi::OK);
    let close = tokens[..context.token_count as usize]
        .iter()
        .find(|token| token.symbol == end)
        .unwrap();
    assert_eq!(
        &source[close.start_byte as usize..close.end_byte as usize],
        "  TAG"
    );
    assert_eq!(close.lookahead_end, close.end_byte + 1);
    let expected_nodes = nodes[..context.node_count as usize].to_vec();
    let expected_tokens = tokens[..context.token_count as usize].to_vec();
    assert_eq!(unsafe { abi::ironoak_parse_modes(&mut context) }, abi::OK);
    assert_eq!(context.lexed_bytes, 0);
    assert_eq!(context.reused_tokens, context.token_count);
    assert_eq!(&nodes[..context.node_count as usize], expected_nodes);
    assert_eq!(&tokens[..context.token_count as usize], expected_tokens);
    for source in [source, "~TAG\n body\n  TAG;"] {
        let mut parser = Parser::new(language);
        for offset in 0..=source.len() {
            for replacement in ["", " ", "\t", "A", "\n"] {
                parser.parse(source).unwrap();
                let end = (offset + 1).min(source.len());
                let mut changed = source.to_owned();
                changed.replace_range(offset..end, replacement);
                let reused = parser
                    .reparse(
                        &changed,
                        Edit {
                            start_byte: offset as u32,
                            old_end_byte: end as u32,
                            new_end_byte: (offset + replacement.len()) as u32,
                        },
                    )
                    .unwrap();
                let fresh = Parser::new(language).parse(&changed).unwrap();
                assert_eq!(reused.nodes(), fresh.nodes(), "{offset} {replacement:?}");
                assert_eq!(reused.statistics().errors, fresh.statistics().errors);
                assert_tree(&reused);
            }
        }
    }
}

#[test]
fn switch_and_enter_preserve_saved_mode_and_delimiter_depth() {
    let mut builder = GrammarBuilder::new();
    let a = builder.terminal("a", Regex::byte(b'a'), true);
    let b = builder.terminal("b", Regex::byte(b'b'), true);
    let open = builder.terminal("open", Regex::byte(b'('), false);
    let quote = builder.terminal("quote", Regex::byte(b'`'), false);
    let nested = builder.terminal("nested", Regex::byte(b'x'), true);
    let close = builder.terminal("close", Regex::byte(b')'), false);
    let done = builder.terminal("done", Regex::byte(b'z'), true);
    let continuation = builder.lexer_mode("continuation");
    let quoted = builder.lexer_mode("quoted");
    let resumed = builder.lexer_mode("resumed");
    builder.set_token_modes(a, &[ironoak_grammar::LexerMode::DEFAULT]);
    builder.set_token_modes(b, &[continuation]);
    builder.set_token_modes(open, &[continuation]);
    builder.set_token_modes(quote, &[continuation, quoted]);
    builder.set_token_modes(nested, &[quoted]);
    builder.set_token_modes(close, &[resumed]);
    builder.set_token_modes(done, &[resumed]);
    for (mode, token, operation, target) in [
        (
            ironoak_grammar::LexerMode::DEFAULT,
            a,
            abi::MODE_SWITCH,
            continuation.id(),
        ),
        (continuation, open, abi::MODE_OPEN, 0),
        (
            continuation,
            quote,
            abi::MODE_ENTER,
            resumed.id() << 16 | quoted.id(),
        ),
        (quoted, quote, abi::MODE_POP, 0),
        (resumed, close, abi::MODE_CLOSE, 0),
    ] {
        builder.mode_action(mode, token, abi::ModeAction { operation, target });
    }
    let document = builder.nonterminal("document", true);
    builder.production(document, [a, b, open, quote, nested, quote, close, done]);
    builder.start(document);
    let owned = builder.compile().unwrap();
    let language = Language::from_grammar(&owned).unwrap();
    let source = "ab(`x`)z";
    let mut parser = Parser::new(language);
    let tree = parser.parse(source).unwrap();
    assert_eq!(tree.statistics().errors, 0);
    assert_tree(&tree);
    for offset in 0..=source.len() {
        for replacement in ["", "x", "`", "(", ")", "a"] {
            parser.parse(source).unwrap();
            let end = (offset + 1).min(source.len());
            let mut changed = source.to_owned();
            changed.replace_range(offset..end, replacement);
            let reused = parser
                .reparse(
                    &changed,
                    Edit {
                        start_byte: offset as u32,
                        old_end_byte: end as u32,
                        new_end_byte: (offset + replacement.len()) as u32,
                    },
                )
                .unwrap();
            let fresh = Parser::new(language).parse(&changed).unwrap();
            assert_eq!(reused.nodes(), fresh.nodes());
            assert_eq!(reused.statistics().errors, fresh.statistics().errors);
        }
    }
}
