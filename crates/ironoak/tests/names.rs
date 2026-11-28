use ironoak::{Edit, Language, Limits, Parser, PrecompiledGrammar};
use ironoak_abi as abi;
use ironoak_grammar::{GrammarBuilder, OwnedGrammar, Regex};

mod common;
use common::assert_tree;

fn name_grammar(with_modes: bool) -> OwnedGrammar {
    let mut g = GrammarBuilder::new();
    let typedef = g.terminal("type", Regex::literal("type"), false);
    let value = g.terminal("let", Regex::literal("let"), false);
    let id = g.terminal(
        "identifier",
        Regex::choice([Regex::range(b'a', b'z'), Regex::range(b'A', b'Z')]).one_or_more(),
        true,
    );
    let type_id = g.terminal("type_identifier", Regex::choice([]), true);
    g.skip(
        "space",
        Regex::choice([Regex::byte(b' '), Regex::byte(b'\n')]).one_or_more(),
    );
    let semi = g.terminal(";", Regex::byte(b';'), false);
    let star = g.terminal("*", Regex::byte(b'*'), false);
    let equal = g.terminal("=", Regex::byte(b'='), false);
    let lp = g.terminal("(", Regex::byte(b'('), false);
    let rp = g.terminal(")", Regex::byte(b')'), false);
    let lb = g.terminal("{", Regex::byte(b'{'), false);
    let rb = g.terminal("}", Regex::byte(b'}'), false);
    let root = g.nonterminal("document", true);
    let statements = g.nonterminal("statements", false);
    let statement = g.nonterminal("statement", false);
    let type_name = g.nonterminal("declared_type_name", true);
    let value_name = g.nonterminal("declared_value_name", true);
    let block = g.nonterminal("block", true);
    let product = g.nonterminal("product", true);
    let unary = g.nonterminal("unary", false);
    let group = g.nonterminal("group", true);
    let cast = g.nonterminal("cast", true);
    g.production(root, [statements]);
    g.production(statements, []);
    g.production(statements, [statements, statement]);
    g.production(statement, [typedef, type_name, semi]);
    g.production(statement, [value, value_name, semi]);
    g.production(statement, [value, value_name, equal, product, semi]);
    g.production(statement, [product, semi]);
    g.production(statement, [block]);
    for name in [type_name, value_name] {
        g.production(name, [id]);
        g.production(name, [type_id]);
    }
    g.production(block, [lb, statements, rb]);
    g.production(product, [unary]);
    g.production(product, [product, star, unary]);
    g.production(unary, [id]);
    g.production(unary, [star, unary]);
    g.production(unary, [group]);
    g.production(unary, [cast]);
    g.production(group, [lp, product, rp]);
    g.production(cast, [lp, type_id, rp, unary]);
    g.classify_names(id);
    g.bind_name(type_name, 0, type_id);
    g.bind_name(value_name, 0, id);
    g.scope_on_shift(block, lb, 0, 1);
    g.scope_on_shift(block, rb, 1, 0);
    if with_modes {
        let open = g.terminal("quote_open", Regex::byte(b'`'), false);
        let close = g.terminal("quote_close", Regex::byte(b'`'), false);
        let text = g.terminal(
            "quoted_text",
            Regex::choice([Regex::range(b'A', b'Z'), Regex::range(b'a', b'z')]).one_or_more(),
            true,
        );
        let mode = g.lexer_mode("quoted");
        g.set_token_modes(close, &[mode]);
        g.set_token_modes(text, &[mode]);
        g.mode_action(
            ironoak_grammar::LexerMode::DEFAULT,
            open,
            abi::ModeAction {
                operation: abi::MODE_PUSH,
                target: mode.id(),
            },
        );
        g.mode_action(
            mode,
            close,
            abi::ModeAction {
                operation: abi::MODE_POP,
                target: 0,
            },
        );
        g.production(statement, [open, text, close, semi]);
    }
    g.start(root);
    g.compile().unwrap()
}

fn parser(language: Language<'_>) -> Parser<'_> {
    Parser::with_limits(
        language,
        Limits {
            nodes: 4096,
            stack: 1024,
            tokens: 4096,
        },
    )
}

#[test]
fn names_select_casts_and_restore_shadowed_bindings() {
    let owned = name_grammar(false);
    let language = Language::from_grammar(&owned).unwrap();
    for (source, casts, groups) in [
        ("(Count)*value;", 0, 1),
        ("type Count; (Count)*value;", 1, 0),
        ("type small; (small)*value;", 1, 0),
        ("type Count; let Count; (Count)*value;", 0, 1),
        (
            "type Count; { let Count; (Count)*value; } (Count)*value;",
            1,
            1,
        ),
        ("type Count; let Count = (Count)*value;", 0, 1),
        ("{ type Count; (Count)*value; } (Count)*value;", 1, 1),
    ] {
        let tree = parser(language).parse(source).unwrap();
        assert_eq!(tree.statistics().errors, 0, "{}", tree.sexp());
        assert_tree(&tree);
        for (kind, expected) in [("cast", casts), ("group", groups)] {
            assert_eq!(
                tree.nodes()
                    .iter()
                    .filter(|n| language.symbol_name(n.symbol) == Some(kind))
                    .count(),
                expected,
                "{source}"
            );
        }
        for node in tree
            .nodes()
            .iter()
            .filter(|n| language.symbol_name(n.symbol) == Some("cast"))
        {
            assert!(matches!(
                &source[node.start_byte as usize..node.end_byte as usize],
                "(Count)*value" | "(small)*value"
            ));
        }
    }
}

#[test]
fn name_state_rebuilds_for_cached_edits_and_images() {
    let owned = name_grammar(false);
    let language = Language::from_grammar(&owned).unwrap();
    let image = PrecompiledGrammar::from_bytes(&language.to_bytes()).unwrap();
    let source = "type Count; { let Count; (Count)*value; } (Count)*value;";
    let mut incremental = parser(language);
    let expected = incremental.parse(source).unwrap();
    let loaded = parser(image.language()).parse(source).unwrap();
    assert_eq!(expected.nodes(), loaded.nodes());
    assert_eq!(expected.statistics(), loaded.statistics());
    assert_tree(&loaded);
    for start in 0..=source.len() {
        let old_end = (start + 1).min(source.len());
        for replacement in ["", "x", " ", "{", "}", ";"] {
            incremental.parse(source).unwrap();
            let changed = format!("{}{}{}", &source[..start], replacement, &source[old_end..]);
            let edit = Edit {
                start_byte: start as u32,
                old_end_byte: old_end as u32,
                new_end_byte: (start + replacement.len()) as u32,
            };
            let actual = incremental.reparse(&changed, edit).unwrap();
            let fresh = parser(language).parse(&changed).unwrap();
            assert_eq!(actual.nodes(), fresh.nodes(), "{changed}");
            assert_eq!(actual.root().id(), fresh.root().id());
            assert_eq!(actual.statistics().errors, fresh.statistics().errors);
            assert_tree(&actual);
        }
    }
    for changed in [
        "(Count)*value;",
        "type Other; (Count)*value;",
        "type Count; (Count)*value;",
    ] {
        let mut incremental = parser(language);
        incremental.parse(source).unwrap();
        let actual = incremental
            .reparse(
                changed,
                Edit {
                    start_byte: 0,
                    old_end_byte: source.len() as u32,
                    new_end_byte: changed.len() as u32,
                },
            )
            .unwrap();
        let fresh = parser(language).parse(changed).unwrap();
        assert_eq!(actual.nodes(), fresh.nodes());
    }
}

fn raw_parse(
    owned: &OwnedGrammar,
    source: &str,
    binding_capacity: usize,
    scope_capacity: usize,
) -> (u32, Vec<abi::Node>, Vec<abi::Token>) {
    let mut nodes = vec![abi::Node::default(); 512];
    let mut stack = vec![abi::StackEntry::default(); 256];
    let mut tokens = vec![abi::Token::default(); 512];
    let mut bindings = vec![abi::NameBinding::default(); binding_capacity];
    let mut scopes = vec![abi::NONE; scope_capacity];
    let mut names = abi::NameState {
        bindings: bindings.as_mut_ptr(),
        binding_capacity: binding_capacity as u32,
        binding_count: abi::NONE,
        scopes: scopes.as_mut_ptr(),
        scope_capacity: scope_capacity as u32,
        scope_count: abi::NONE,
    };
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
    // Storage is initialized and disjoint. The owner keeps every table alive.
    let status = unsafe { abi::ironoak_parse_context(&mut context, &mut names) };
    assert_eq!(status, context.status);
    assert!(names.binding_count <= names.binding_capacity);
    assert!(names.scope_count <= names.scope_capacity);
    nodes.truncate(context.node_count as usize);
    tokens.truncate(context.token_count as usize);
    (status, nodes, tokens)
}

#[test]
fn name_buffers_are_bounded_and_cached_symbols_stay_raw() {
    let owned = name_grammar(false);
    assert_eq!(
        raw_parse(&owned, "type Count;", 0, 4).0,
        abi::NAME_BINDING_CAPACITY
    );
    assert_eq!(raw_parse(&owned, "{}", 4, 1).0, abi::NAME_SCOPE_CAPACITY);
    assert_eq!(raw_parse(&owned, "", 4, 0).0, abi::NAME_SCOPE_CAPACITY);
    let source = "type Count; (Count)*value;";
    let (status, nodes, tokens) = raw_parse(&owned, source, 8, 8);
    assert_eq!(status, abi::OK);
    let language = Language::from_grammar(&owned).unwrap();
    let id = language.symbol_for_name("identifier").unwrap();
    let type_id = language.symbol_for_name("type_identifier").unwrap();
    assert!(nodes.iter().any(|n| n.symbol == type_id));
    for token in tokens {
        if &source[token.start_byte as usize..token.end_byte as usize] == "Count" {
            assert_eq!(token.symbol, id);
        }
        assert_ne!(token.symbol, type_id);
    }
}

#[test]
fn names_compose_with_modes_and_restore_scope_after_replay() {
    let owned = name_grammar(true);
    let language = Language::from_grammar(&owned).unwrap();
    let source = "type Count; `Count`; { let Count; `Count`; (Count)*value; } (Count)*value;";
    let image = PrecompiledGrammar::from_bytes(&language.to_bytes()).unwrap();
    let mut incremental = parser(language);
    let first = incremental.parse(source).unwrap();
    assert_eq!(first.statistics().errors, 0, "{}", first.sexp());
    assert_tree(&first);
    let loaded = parser(image.language()).parse(source).unwrap();
    assert_eq!(first.nodes(), loaded.nodes());
    let changed = format!("{source} ");
    let end = source.len() as u32;
    let actual = incremental
        .reparse(
            &changed,
            Edit {
                start_byte: end,
                old_end_byte: end,
                new_end_byte: end + 1,
            },
        )
        .unwrap();
    let fresh = parser(language).parse(&changed).unwrap();
    assert_eq!(actual.nodes(), fresh.nodes());
    assert!(actual.statistics().reused_tokens > 0);
}

#[test]
fn context_validation_rejects_bad_metadata_and_accepts_empty_classifiers() {
    let owned = name_grammar(false);
    let descriptor = owned.as_context_abi().unwrap();
    let count = descriptor.modes.common.production_count as usize;
    let rows = unsafe { std::slice::from_raw_parts(descriptor.reduction_actions, count) };
    let binding = rows
        .iter()
        .position(|r| r.operation == abi::REDUCE_BIND)
        .unwrap();
    for case in 0..10 {
        let mut invalid = unsafe { std::ptr::read(descriptor) };
        let mut changed_rows = rows.to_vec();
        let row = &mut changed_rows[binding];
        match case {
            0 => invalid.reserved = 1,
            1 => invalid.modes.reserved = 1,
            2 => invalid.classifiers = std::ptr::null(),
            3 => row.operation = 99,
            4 => row.child_index = abi::NONE,
            5 => row.symbol = descriptor.modes.common.terminal_count,
            6 => row.symbol = abi::EOF,
            7 => row.count = 1,
            8 | 9 => {
                *row = abi::ReductionAction {
                    operation: abi::REDUCE_POP,
                    child_index: 0,
                    symbol: 0,
                    count: if case == 8 { 0 } else { 65536 },
                }
            }
            _ => unreachable!(),
        }
        invalid.reduction_actions = changed_rows.as_ptr();
        assert!(
            unsafe { Language::from_context_raw(&invalid) }.is_err(),
            "case {case}"
        );
    }
    let mut g = GrammarBuilder::new();
    let left = g.terminal("{", Regex::byte(b'{'), false);
    let right = g.terminal("}", Regex::byte(b'}'), false);
    let root = g.nonterminal("document", true);
    g.production(root, [left, right]);
    g.scope_on_shift(root, left, 0, 1);
    g.scope_on_shift(root, right, 1, 0);
    g.start(root);
    let owned = g.compile().unwrap();
    let mut descriptor = unsafe { std::ptr::read(owned.as_context_abi().unwrap()) };
    assert_eq!(descriptor.classifier_count, 0);
    descriptor.classifiers = std::ptr::null();
    let language = unsafe { Language::from_context_raw(&descriptor) }.unwrap();
    let tree = parser(language).parse("{}").unwrap();
    assert_eq!(tree.statistics().errors, 0);
    assert_tree(&tree);
    let image = PrecompiledGrammar::from_bytes(&language.to_bytes()).unwrap();
    assert_eq!(
        parser(image.language()).parse("{}").unwrap().nodes(),
        tree.nodes()
    );
}

#[test]
fn binding_reduction_precedes_held_name_classification() {
    for (pop_scope, wrapped) in [(false, false), (true, false), (false, true), (true, true)] {
        let mut g = GrammarBuilder::new();
        let keyword = g.terminal("type", Regex::literal("type"), false);
        let id = g.terminal(
            "identifier",
            Regex::sequence([
                Regex::range(b'A', b'Z'),
                Regex::range(b'a', b'z').zero_or_more(),
            ]),
            true,
        );
        let type_id = g.terminal("type_identifier", Regex::choice([]), true);
        g.skip("space", Regex::byte(b' ').one_or_more());
        let root = g.nonterminal("document", true);
        let declaration = g.nonterminal("declaration", true);
        let source = if pop_scope {
            let value = g.terminal("let", Regex::literal("let"), false);
            let left = g.terminal("{", Regex::byte(b'{'), false);
            let right = g.terminal("}", Regex::byte(b'}'), false);
            let scope = g.nonterminal("scope", true);
            let value_name = g.nonterminal("value_declaration", true);
            g.production(root, [declaration, scope, type_id]);
            let body = if wrapped {
                let body = g.nonterminal("scope_body", true);
                g.production(scope, [body]);
                body
            } else {
                scope
            };
            g.production(body, [left, value_name, right]);
            g.production(value_name, [value, id]);
            g.production(value_name, [value, type_id]);
            g.bind_name(value_name, 1, id);
            g.scope_on_shift(body, left, 0, 1);
            g.pop_scope_on_reduce(scope, 1);
            "type Count {let Count} Count"
        } else {
            g.production(root, [declaration, type_id]);
            "type Count Count"
        };
        let name = if wrapped {
            let name = g.nonterminal("name", true);
            g.production(name, [id]);
            name
        } else {
            id
        };
        g.production(declaration, [keyword, name]);
        g.bind_name(declaration, 1, type_id);
        g.classify_names(id);
        g.start(root);
        let owned = g.compile().unwrap();
        let tree = parser(Language::from_grammar(&owned).unwrap())
            .parse(source)
            .unwrap();
        assert_eq!(
            tree.statistics().errors,
            0,
            "{source} (wrapped={wrapped}, pop_scope={pop_scope}): {}",
            tree.sexp()
        );
        assert_tree(&tree);
    }
}
