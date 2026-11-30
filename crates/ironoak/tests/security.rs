use ironoak::{
    Edit, Language, Limits, ParallelConfig, ParallelParser, Parser, PrecompiledGrammar,
    PythonIndexer, Query, ironoak_language_builtin, ironoak_parser_free, ironoak_parser_new,
    ironoak_parser_parse, ironoak_parser_reparse, ironoak_tree_free, ironoak_tree_has_error,
    ironoak_tree_nodes, ironoak_tree_point_for_byte,
};
use ironoak_abi as abi;
use ironoak_grammar::{GrammarBuilder, OwnedFastTables, OwnedGrammar, Regex};

#[test]
fn nested_ironoak2_image_is_rejected() {
    // Build a valid IRONOAK2 stream whose decompressed payload starts with IRONOAK2 again.
    let inner_magic = b"IRONOAK2\x10\x00\x00\x00\x00\x00\x00\x00";
    let mut payload = Vec::new();
    payload.extend_from_slice(b"IRONOAK2");
    payload.extend_from_slice(&(inner_magic.len() as u32).to_le_bytes());
    // Literal tag: 4 words (16 bytes)
    payload.extend_from_slice(&4u32.to_le_bytes());
    payload.extend_from_slice(inner_magic);

    let err = OwnedGrammar::from_bytes(&payload).err();
    assert!(err.is_some(), "nested IRONOAK2 image must be rejected");
}

#[test]
fn oversized_ironoak2_image_is_rejected() {
    let mut payload = Vec::new();
    payload.extend_from_slice(b"IRONOAK2");
    // 256 MiB > 128 MiB cap
    payload.extend_from_slice(&(256u32 * 1024 * 1024).to_le_bytes());
    payload.extend_from_slice(&(0x8000_0001u32).to_le_bytes());
    payload.extend_from_slice(&0u32.to_le_bytes());

    let err = OwnedGrammar::from_bytes(&payload).err();
    assert!(err.is_some(), "oversized IRONOAK2 image must be rejected");
}

#[test]
fn oversized_and_oob_fast_tables_blob_rejected() {
    let json_grammar = ironoak_json::tables();
    let g = json_grammar.as_abi();

    // 1. Valid build_comb_blob loads cleanly.
    let valid_blob = OwnedFastTables::build_comb_blob(json_grammar).unwrap();
    let valid_ft = OwnedFastTables::from_owned_and_blob(json_grammar, &valid_blob);
    assert!(valid_ft.is_some(), "valid IRONFT01 blob must load");

    // 2. Oversized total_words (> 32M words / 128 MiB) must be rejected.
    let mut huge = Vec::new();
    huge.extend_from_slice(b"IRONFT01");
    huge.extend_from_slice(&(64u32 * 1024 * 1024).to_le_bytes());
    assert!(
        OwnedFastTables::from_owned_and_blob(json_grammar, &huge).is_none(),
        "oversized IRONFT01 blob must be rejected"
    );

    // Helper to encode a literal IRONFT01 blob from raw u32 words.
    let encode_raw = |words: &[u32]| -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(b"IRONFT01");
        out.extend_from_slice(&(words.len() as u32).to_le_bytes());
        out.extend_from_slice(&(words.len() as u32).to_le_bytes());
        for &w in words {
            out.extend_from_slice(&w.to_le_bytes());
        }
        out
    };

    // 3. Out-of-bounds act_meta base (points beyond act_comb.len()).
    let states = g.state_count as usize;
    let mut words = vec![states as u32, 1, states as u32, 1];
    // act_meta: state 0 has base = 999_999, check = 0 -> OOB!
    words.push(999_999);
    words.push(0);
    for _ in 1..states {
        words.push(0);
        words.push(0x0000_fffe); // empty check
    }
    words.push(0xffff_0000); // act_comb[0] unused
    for _ in 0..states {
        words.push(0);
        words.push(0x0000_fffe);
    }
    words.push(0xffff_0000); // goto_comb[0] unused
    let oob_base_blob = encode_raw(&words);
    assert!(
        OwnedFastTables::from_owned_and_blob(json_grammar, &oob_base_blob).is_none(),
        "IRONFT01 with out-of-bounds act_meta base must be rejected"
    );

    // 4. Out-of-bounds shift target in act_comb (>= state_count).
    let act_comb_len = g.terminal_count as usize;
    let goto_comb_len = g.nonterminal_count as usize;
    let mut bad_target_words = vec![
        states as u32,
        act_comb_len as u32,
        states as u32,
        goto_comb_len as u32,
    ];
    for _ in 0..states {
        bad_target_words.push(0);
        bad_target_words.push(0);
    }
    // Cell 0: valid check 0, shift target = state_count (OOB, < 0x4000)
    bad_target_words.push(g.state_count);
    bad_target_words.extend(std::iter::repeat_n(
        0xffff_0000,
        act_comb_len.saturating_sub(1),
    ));
    for _ in 0..states {
        bad_target_words.push(0);
        bad_target_words.push(0x0000_fffe);
    }
    bad_target_words.extend(std::iter::repeat_n(0xffff_0000, goto_comb_len));
    let bad_target_blob = encode_raw(&bad_target_words);
    assert!(
        OwnedFastTables::from_owned_and_blob(json_grammar, &bad_target_blob).is_none(),
        "IRONFT01 with out-of-bounds shift target must be rejected"
    );

    // 5. Reserved check ID 0xffff in act_meta must be rejected (prevents matching UNUSED_COMB_CELL).
    let mut bad_check_words = vec![
        states as u32,
        act_comb_len as u32,
        states as u32,
        goto_comb_len as u32,
    ];
    bad_check_words.push(0);
    bad_check_words.push(0x0000_ffff); // forbidden check == 0xffff!
    for _ in 1..states {
        bad_check_words.push(0);
        bad_check_words.push(0x0000_fffe);
    }
    bad_check_words.push(0xffff_3fff); // payload hidden under unused check 0xffff
    bad_check_words.extend(std::iter::repeat_n(
        0xffff_0000,
        act_comb_len.saturating_sub(1),
    ));
    for _ in 0..states {
        bad_check_words.push(0);
        bad_check_words.push(0x0000_fffe);
    }
    bad_check_words.extend(std::iter::repeat_n(0xffff_0000, goto_comb_len));
    let bad_check_blob = encode_raw(&bad_check_words);
    assert!(
        OwnedFastTables::from_owned_and_blob(json_grammar, &bad_check_blob).is_none(),
        "IRONFT01 with reserved check 0xffff must be rejected"
    );

    // 6. SHIFT_WITH_SCOPE (0x4000..0x7000) on ABI 1 grammar (context == None) must be rejected.
    let mut bad_scope_words = vec![
        states as u32,
        act_comb_len as u32,
        states as u32,
        goto_comb_len as u32,
    ];
    for _ in 0..states {
        bad_scope_words.push(0);
        bad_scope_words.push(0);
    }
    bad_scope_words.push(0x0000_4000); // check 0, SHIFT_WITH_SCOPE target 0
    bad_scope_words.extend(std::iter::repeat_n(
        0xffff_0000,
        act_comb_len.saturating_sub(1),
    ));
    for _ in 0..states {
        bad_scope_words.push(0);
        bad_scope_words.push(0x0000_fffe);
    }
    bad_scope_words.extend(std::iter::repeat_n(0xffff_0000, goto_comb_len));
    let bad_scope_blob = encode_raw(&bad_scope_words);
    assert!(
        OwnedFastTables::from_owned_and_blob(json_grammar, &bad_scope_blob).is_none(),
        "IRONFT01 with SHIFT_WITH_SCOPE on ABI 1 grammar must be rejected"
    );
}

#[test]
fn query_rejects_deeply_nested_pattern_without_stack_overflow() {
    let deep = format!("{}{}", "(array ".repeat(200), ")".repeat(200));
    let err = Query::new(Language::json(), &deep);
    assert!(
        err.is_err(),
        "deeply nested query (> MAX_QUERY_DEPTH) must fail cleanly"
    );
}

#[test]
fn query_handles_deep_ast_without_stack_overflow() {
    let depth = 1_500;
    let source = format!("{}{}", "[".repeat(depth), "]".repeat(depth));
    let mut parser = Parser::with_limits(
        Language::json(),
        Limits {
            nodes: 32_768,
            stack: 8_192,
            tokens: 8_192,
        },
    );
    let tree = parser.parse(&source).unwrap();
    assert!(!tree.root().has_error());

    let query = Query::new(Language::json(), "(array)").unwrap();
    let count = tree.query(&query).len();
    assert_eq!(count, depth);
}

#[test]
fn query_wildcard_memoization_avoids_exponential_backtracking() {
    // 40 numeric elements in an array; pattern asks for 16 wildcards followed by a string.
    // Without (ast_idx, pat_idx) failure memoization this takes C(40, 16) > 6e10 steps.
    let elems: Vec<String> = (0..40).map(|i| i.to_string()).collect();
    let source = format!("[{}]", elems.join(", "));
    let mut parser = Parser::new(Language::json());
    let tree = parser.parse(&source).unwrap();
    assert!(!tree.root().has_error());

    let query = Query::new(
        Language::json(),
        "(array _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ (string))",
    )
    .unwrap();
    let matches = tree.query(&query);
    assert!(matches.is_empty());
}

#[test]
fn invalidate_rejects_64bit_wraparound_and_oversized_source() {
    let g = ironoak_json::grammar();
    let mut nodes = vec![abi::Node::default(); 64];
    let mut stack = vec![abi::StackEntry::default(); 64];
    let mut tokens = vec![abi::Token::default(); 64];
    let dummy_source = b"{}";

    let mut ctx = abi::Context {
        grammar: g,
        source: dummy_source.as_ptr(),
        source_len: u64::MAX,
        nodes: nodes.as_mut_ptr(),
        node_capacity: nodes.len() as u32,
        node_count: 0,
        stack: stack.as_mut_ptr(),
        stack_capacity: stack.len() as u32,
        stack_len: 0,
        tokens: tokens.as_mut_ptr(),
        token_capacity: tokens.len() as u32,
        token_count: 1,
        root: abi::NONE,
        error_count: 0,
        status: abi::OK,
        lexed_bytes: 2,
        reused_tokens: 0,
        last_error_byte: 0,
    };
    let edit = Edit {
        start_byte: 0,
        old_end_byte: 0,
        new_end_byte: 1,
    };
    let status = unsafe { abi::ironoak_invalidate(&mut ctx, &edit) };
    assert_eq!(
        status,
        abi::INVALID_ARGUMENT,
        "64-bit wraparound in ironoak_invalidate must return INVALID_ARGUMENT"
    );

    // Also verify source_len exceeding u32::MAX is rejected.
    ctx.source_len = (u32::MAX as u64) + 1;
    let status = unsafe { abi::ironoak_invalidate(&mut ctx, &edit) };
    assert_eq!(status, abi::INVALID_ARGUMENT);
}

#[test]
fn raw_parse_multi_error_orphan_recovery_preserves_stack_len() {
    // Regression test for x86_64 `.Lorphans` clobbering `r15` (`stack_len`) when
    // attaching multiple orphan errors to the same enclosing container node.
    let g = ironoak_json::grammar();
    let inputs = [
        b"[ @ , # , $ , 1 ]".as_slice(),
        b"{ @ : 1 , # : 2 , $ : 3 }".as_slice(),
        b"[ 1 , @ , # , $ , % , 2 ]".as_slice(),
    ];

    for input in inputs {
        let mut nodes = vec![abi::Node::default(); 256];
        let mut stack = vec![abi::StackEntry::default(); 64];
        let mut tokens = vec![abi::Token::default(); 256];
        let mut ctx = abi::Context {
            grammar: g,
            source: input.as_ptr(),
            source_len: input.len() as u64,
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
            status: abi::OK,
            lexed_bytes: 0,
            reused_tokens: 0,
            last_error_byte: 0,
        };

        let status = unsafe { abi::ironoak_parse(&mut ctx) };
        assert_eq!(status, abi::OK);
        assert!(ctx.error_count >= 2);
        assert!(
            ctx.stack_len <= ctx.stack_capacity && ctx.stack_len <= 4,
            "stack_len corrupted during orphan recovery: got {} (cap {})",
            ctx.stack_len,
            ctx.stack_capacity
        );
    }
}

#[test]
fn c_ffi_supports_all_abi_versions_and_rejects_oversized_inputs() {
    let cases = [
        ("json", r#"{"a": 1}"#),
        ("toml", "key = 42\n"),
        ("c", "int main(void) { return 0; }"),
        ("rust", "fn main() { let x = 1; }"),
        ("hcl", "resource \"null\" \"a\" { x = 1 }\n"),
        ("asm", ".text\nmain:\n    ret\n"),
        (
            "yaml",
            "name: CI\njobs:\n  build:\n    runs-on: ubuntu-24.04\n",
        ),
        ("dockerfile", "FROM alpine:3.20\nRUN echo ok\n"),
        ("ruby", "def hi = 'ok'\n"),
        ("kotlin", "fun main() { println(1) }\n"),
        ("swift", "struct S { let x = 1 }\n"),
    ];

    for (name, sample) in cases {
        unsafe {
            let g = ironoak_language_builtin(name.as_ptr(), name.len());
            assert!(!g.is_null(), "builtin language {name} must resolve");
            let parser = ironoak_parser_new(g);
            assert!(
                !parser.is_null(),
                "ironoak_parser_new must support ABI of {name}"
            );

            // Oversized source_len (> u32::MAX) must be rejected without dereferencing.
            let bad = ironoak_parser_parse(parser, sample.as_ptr(), (u32::MAX as usize) + 1);
            assert!(bad.is_null());
            let edit = Edit {
                start_byte: 0,
                old_end_byte: 0,
                new_end_byte: 0,
            };
            let bad_reparse =
                ironoak_parser_reparse(parser, sample.as_ptr(), (u32::MAX as usize) + 1, &edit);
            assert!(bad_reparse.is_null());

            let tree = ironoak_parser_parse(parser, sample.as_ptr(), sample.len());
            assert!(!tree.is_null(), "C FFI parse failed for {name}");
            assert!(!ironoak_tree_has_error(tree), "unexpected error for {name}");

            let mut count = 0u32;
            let nodes_ptr = ironoak_tree_nodes(tree, &mut count);
            assert!(!nodes_ptr.is_null() && count > 0);

            ironoak_tree_free(tree);
            ironoak_parser_free(parser);
        }
    }

    // Invalid / empty / oversized language names must return null safely.
    unsafe {
        assert!(ironoak_language_builtin(b"".as_ptr(), 0).is_null());
        assert!(ironoak_language_builtin(b"json".as_ptr(), (isize::MAX as usize) + 1).is_null());
        assert!(ironoak_language_builtin(std::ptr::null(), 4).is_null());
    }
}

#[test]
fn recycled_arena_mixed_limits_and_parallel_compaction() {
    // 1. Mix small and larger node_capacity on the same thread to exercise
    // RecycledArena buffer reuse cleanly.
    let small_limits = Limits {
        nodes: 64,
        stack: 64,
        tokens: 128,
    };
    let large_limits = Limits {
        nodes: 4_096,
        stack: 256,
        tokens: 2_048,
    };

    let mut small_parser = Parser::with_limits(Language::json(), small_limits);
    let mut tree1 = small_parser.parse(r#"{"k": [1, 2, 3]}"#).unwrap();
    assert!(!tree1.root().has_error());
    tree1.shrink_to_fit();
    assert_eq!(tree1.root().text(), br#"{"k": [1, 2, 3]}"#);
    drop(tree1);

    let mut large_parser = Parser::with_limits(Language::json(), large_limits);
    let big_src = format!(
        "[{}]",
        (0..200)
            .map(|i| i.to_string())
            .collect::<Vec<_>>()
            .join(",")
    );
    let tree2 = large_parser.parse(&big_src).unwrap();
    assert!(!tree2.root().has_error());
    assert_eq!(tree2.root().text(), big_src.as_bytes());
    drop(tree2);

    // 2. ParallelParser::parse_all compacts returned Trees and recycles arenas.
    let sources: Vec<String> = (0..64)
        .map(|i| format!(r#"{{"id": {i}, "ok": true}}"#))
        .collect();
    let mut par = ParallelParser::with_config(
        Language::json(),
        ParallelConfig {
            min_bytes_per_worker: 1,
            ..ParallelConfig::default()
        },
    );
    let trees = par.parse_all(&sources);
    assert_eq!(trees.len(), sources.len());
    for (i, res) in trees.into_iter().enumerate() {
        let tree = res.unwrap();
        assert!(!tree.root().has_error());
        assert_eq!(tree.root().text(), sources[i].as_bytes());
    }
}

#[test]
fn python_indexer_handles_large_tab_indentation_safely() {
    let mut indexer = PythonIndexer::new();
    let tabs = "\t".repeat(10_000);
    let src = format!("def outer():\n{tabs}pass\ndef after():\n    return 1\n");
    let decls = indexer.index(&src).unwrap();
    assert_eq!(decls.len(), 2);
    assert_eq!(
        &src[decls[0].name_start as usize..decls[0].name_end as usize],
        "outer"
    );
    assert_eq!(
        &src[decls[1].name_start as usize..decls[1].name_end as usize],
        "after"
    );
}

#[test]
fn owned_grammar_as_abi_returns_full_abi4_descriptor() {
    let c_owned = ironoak_c::tables();
    let ambig = c_owned
        .as_ambiguity_abi()
        .expect("C grammar uses ABI 4 ambiguity descriptor");
    assert_eq!(c_owned.as_abi().abi_version, abi::AMBIGUITY_ABI_VERSION);
    assert_eq!(
        std::ptr::from_ref(c_owned.as_abi()),
        std::ptr::from_ref(&ambig.context.modes.common),
        "OwnedGrammar::as_abi() must return common inside AmbiguityGrammar for ABI 4"
    );
    assert_eq!(
        c_owned.as_context_abi().map(std::ptr::from_ref),
        Some(std::ptr::from_ref(&ambig.context)),
        "OwnedGrammar::as_context_abi() must return context inside AmbiguityGrammar for ABI 4"
    );
}

#[test]
fn query_node_limit_cross_language_and_utf8_literals() {
    // 1. Flat query exceeding MAX_QUERY_NODES is rejected without stack overflow.
    let flat = format!("(array {})", "_ ".repeat(1_500));
    assert!(
        Query::new(Language::json(), &flat).is_err(),
        "flat query exceeding MAX_QUERY_NODES must fail cleanly"
    );

    // 2. Cross-language query returns empty rather than matching colliding symbol IDs.
    let json_tree = Parser::new(Language::json())
        .parse(r#"{"a": [1, 2]}"#)
        .unwrap();
    let rust_query = Query::new(Language::rust(), "(source_file)").unwrap();
    assert!(json_tree.query(&rust_query).is_empty());

    // 3. Same-language query matches across PrecompiledGrammar roundtrip.
    let json_query = Query::new(Language::json(), "(array) @arr").unwrap();
    let roundtrip = PrecompiledGrammar::from_bytes(&Language::json().to_bytes()).unwrap();
    let rt_tree = Parser::new(roundtrip.language())
        .parse(r#"{"a": [1, 2]}"#)
        .unwrap();
    assert_eq!(rt_tree.query(&json_query).len(), 1);

    // 4. Non-ASCII UTF-8 and escape handling in quoted query literals.
    let mut b = GrammarBuilder::new();
    let arrow = b.terminal("→", Regex::literal("→"), false);
    let nl = b.terminal("\n", Regex::byte(b'\n'), false);
    let root = b.nonterminal("doc", true);
    b.production(root, [arrow, nl]);
    b.start(root);
    let owned = b.compile().unwrap();
    let lang = Language::from_grammar(&owned).unwrap();
    let tree = Parser::new(lang).parse("→\n").unwrap();
    assert!(!tree.root().has_error());

    let q_utf8 = Query::new(lang, r#"(doc "→" "\n") @d"#).unwrap();
    assert_eq!(tree.query(&q_utf8).len(), 1);
}

#[test]
fn tree_cursor_reset_switches_trees_cleanly() {
    let mut parser = Parser::new(Language::json());
    let small = parser.parse("1").unwrap();
    let large = parser
        .parse(r#"{"a": [1, 2, 3, 4, 5], "b": {"c": true}}"#)
        .unwrap();
    assert!(large.nodes().len() > small.nodes().len());

    let mut cursor = small.walk();
    assert_eq!(cursor.node().text(), b"1");

    // Switching cursor to a larger tree must update cursor.tree so indexing large IDs works.
    cursor.reset(large.root());
    assert_eq!(cursor.node().kind(), "document");
    assert_eq!(cursor.node().text(), large.source().as_bytes());
    let mut visited = 0usize;
    loop {
        visited += 1;
        let _ = cursor.node().kind();
        if !cursor.goto_first_child() {
            while !cursor.goto_next_sibling() {
                if !cursor.goto_parent() {
                    break;
                }
            }
            if cursor.depth() == 0 {
                break;
            }
        }
    }
    assert_eq!(visited, large.nodes().len());
}

#[test]
fn descendant_for_byte_range_preserves_narrowest_and_stays_in_subtree() {
    let tree = Parser::new(Language::json())
        .parse("[1, 23456789]")
        .unwrap();
    let root = tree.root();

    // At boundary byte 1 (`1` spans 1..2, `,` spans 2..3), narrowest span must win.
    let at_one = root.descendant_for_byte_range(1, 2);
    assert_eq!(at_one.text(), b"1");

    // Reversed range `start > end` must not match arbitrary unrelated spans.
    let reversed = root.descendant_for_byte_range(6, 2);
    assert!(reversed.byte_range().start <= 6 && reversed.byte_range().end >= 6);

    // `named_descendant_for_byte_range` on an unnamed leaf must not escape upward to parent.
    let lbracket = root.descendant_for_byte_range(0, 1);
    assert!(!lbracket.is_named());
    let stayed = lbracket.named_descendant_for_byte_range(0, 1);
    assert_eq!(stayed.byte_range(), lbracket.byte_range());
    assert_eq!(stayed.kind(), lbracket.kind());
}

#[test]
fn python_indexer_clears_pending_on_brackets_and_rejects_escaped_nul() {
    let mut indexer = PythonIndexer::new();
    // Brackets between `def`/`class` and an identifier must clear pending_kind.
    let decls = indexer
        .index("def (foo):\n    pass\nclass [Bar]:\n    pass\n")
        .unwrap();
    assert!(
        decls.is_empty(),
        "malformed bracketed def/class must not emit bogus declarations"
    );

    // Escaped NUL inside a string literal must be rejected with byte offset.
    let err = indexer.index("x = \"\\\0\"").unwrap_err();
    assert!(
        err.to_string().contains("byte"),
        "expected error with byte offset, got: {err}"
    );
}

#[test]
fn ironoak_parse_ambiguous_sets_status_on_null_ambig() {
    let g = ironoak_c::tables().as_abi();
    let mut nodes = vec![abi::Node::default(); 64];
    let mut stack = vec![abi::StackEntry::default(); 64];
    let mut tokens = vec![abi::Token::default(); 64];
    let input = b"int x;";
    let mut ctx = abi::Context {
        grammar: g,
        source: input.as_ptr(),
        source_len: input.len() as u64,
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
        status: abi::OK,
        lexed_bytes: 0,
        reused_tokens: 0,
        last_error_byte: 0,
    };

    let status = unsafe {
        abi::ironoak_parse_ambiguous(&mut ctx, std::ptr::null_mut(), std::ptr::null_mut())
    };
    assert_eq!(status, abi::INVALID_ARGUMENT);
    assert_eq!(
        ctx.status,
        abi::INVALID_ARGUMENT,
        "ironoak_parse_ambiguous must update ctx.status when ambig is null"
    );
}

#[test]
fn parallel_parser_reuses_arenas_across_batches_and_propagates_panics() {
    let sources: Vec<String> = (0..32)
        .map(|i| format!(r#"{{"batch": {i}, "items": [1, 2, 3]}}"#))
        .collect();
    let mut par = ParallelParser::with_config(
        Language::json(),
        ParallelConfig {
            min_bytes_per_worker: 1,
            ..ParallelConfig::default()
        },
    );
    // Run multiple batches to verify arena reclamation across thread::scope exits.
    for _ in 0..3 {
        let counts = par.parse_map(&sources, |_, res| res.unwrap().nodes().len());
        assert_eq!(counts.len(), sources.len());
        assert!(counts.iter().all(|&c| c > 0));
    }

    // Verify user closure panics preserve their original payload.
    let panic_res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _ = par.parse_map(&sources, |idx, _| {
            if idx == 5 {
                panic!("sentinel-worker-panic-payload");
            }
            idx
        });
    }));
    let payload = panic_res.expect_err("expected panic propagation");
    let msg = payload
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
        .unwrap_or("");
    assert_eq!(msg, "sentinel-worker-panic-payload");
}

#[test]
fn grammar_from_bytes_rejects_corrupted_abi1_tables() {
    let mut bytes = Language::json().to_bytes();
    // Corrupt parse_actions[0] to an out-of-range shift state (0x00ff_ffff).
    // Header is 48 bytes; symbol_ids is symbol_count*4; lex_transitions is lex_states*256*4; lex_accepts is lex_states*4.
    let g = ironoak_json::grammar();
    let actions_offset = 48 + (g.symbol_count as usize + g.lexer_state_count as usize * 257) * 4;
    bytes[actions_offset..actions_offset + 4].copy_from_slice(&0x00ff_ffffi32.to_le_bytes());
    assert!(
        OwnedGrammar::from_bytes(&bytes).is_err(),
        "OwnedGrammar::from_bytes must reject out-of-range shift action in ABI 1 image"
    );
}

#[test]
fn c_ffi_point_for_byte_zeroes_outputs_on_null_tree() {
    let mut row = 999usize;
    let mut col = 888usize;
    unsafe {
        ironoak_tree_point_for_byte(std::ptr::null(), 42, &mut row, &mut col);
    }
    assert_eq!(row, 0);
    assert_eq!(col, 0);
}
