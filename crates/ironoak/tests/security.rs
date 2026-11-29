use ironoak::{
    Edit, Language, Limits, ParallelConfig, ParallelParser, Parser, PythonIndexer, Query,
    ironoak_language_builtin, ironoak_parser_free, ironoak_parser_new, ironoak_parser_parse,
    ironoak_parser_reparse, ironoak_tree_free, ironoak_tree_has_error, ironoak_tree_nodes,
};
use ironoak_abi as abi;
use ironoak_grammar::{OwnedFastTables, OwnedGrammar};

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
    let valid_ft = unsafe { OwnedFastTables::from_grammar_and_blob(g, None, &valid_blob) };
    assert!(valid_ft.is_some(), "valid IRONFT01 blob must load");

    // 2. Oversized total_words (> 32M words / 128 MiB) must be rejected.
    let mut huge = Vec::new();
    huge.extend_from_slice(b"IRONFT01");
    huge.extend_from_slice(&(64u32 * 1024 * 1024).to_le_bytes());
    assert!(
        unsafe { OwnedFastTables::from_grammar_and_blob(g, None, &huge) }.is_none(),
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
        unsafe { OwnedFastTables::from_grammar_and_blob(g, None, &oob_base_blob) }.is_none(),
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
        unsafe { OwnedFastTables::from_grammar_and_blob(g, None, &bad_target_blob) }.is_none(),
        "IRONFT01 with out-of-bounds shift target must be rejected"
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
    // RecycledArena.initialized_nodes tracking cleanly.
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
