use ironoak::{
    Edit, Language, Limits, ParallelConfig, ParallelParser, Parser, PrecompiledGrammar, Query,
};

mod common;
use common::assert_tree;

fn parse_asm(source: &str) -> ironoak::Tree<'static> {
    let limits = if source.len() > 32_768 {
        Limits {
            nodes: (source.len() * 3).min(2_000_000) as u32,
            stack: (source.len() / 2).clamp(65_536, 512_000) as u32,
            tokens: source.len().clamp(65_536, 1_000_000) as u32,
        }
    } else {
        Limits::default()
    };
    let tree = Parser::with_limits(Language::asm(), limits)
        .parse(source)
        .unwrap();
    assert_tree(&tree);
    tree
}

#[test]
fn asm_corpus_parses_cleanly_and_matches_queries() {
    let source = include_str!("../../../grammars/asm/corpus/valid.S");
    let tree = parse_asm(source);
    assert!(
        !tree.root().has_error(),
        "valid.S had {} errors",
        tree.statistics().errors
    );
    assert_eq!(tree.root().kind(), "program");

    // Extract labels via structural query.
    let label_query = Query::new(Language::asm(), "(label) @l").unwrap();
    let labels: Vec<&str> = tree
        .query(&label_query)
        .into_iter()
        .flat_map(|m| m.captures)
        .map(|c| std::str::from_utf8(c.node.text()).unwrap())
        .collect();
    for expected in [
        "ENTRY(aarch64_demo):",
        "1:",
        "att_demo:",
        "intel_demo:",
        "rv_demo:",
        "arm_demo:",
        ".Lmsg:",
    ] {
        assert!(labels.contains(&expected), "missing label {expected}");
    }

    // Extract instruction mnemonics.
    let mnem_query = Query::new(Language::asm(), "(instruction (mnemonic) @m)").unwrap();
    let mnemonics: Vec<&str> = tree
        .query(&mnem_query)
        .into_iter()
        .flat_map(|m| m.captures)
        .map(|c| std::str::from_utf8(c.node.text()).unwrap())
        .collect();
    for expected in ["stp", "b.hs", "tbl", "movq", "cmpxchgq", "fadd.d", "ldmia"] {
        assert!(mnemonics.contains(&expected), "missing mnemonic {expected}");
    }

    // Extract preprocessor directives and memory operands.
    let pp_query = Query::new(Language::asm(), "(preprocessor_directive) @pp").unwrap();
    assert!(tree.query(&pp_query).len() >= 7);

    let mem_query = Query::new(Language::asm(), "(memory_operand) @mem").unwrap();
    assert!(tree.query(&mem_query).len() >= 15);
}

#[test]
fn asm_dogfoods_all_ironoak_runtime_assembly_files() {
    let runtimes = [
        ("aarch64.S", include_str!("../asm/aarch64.S")),
        ("x86_64.S", include_str!("../asm/x86_64.S")),
        ("python_index.S", include_str!("../asm/python_index.S")),
        (
            "python_index_x86_64.S",
            include_str!("../asm/python_index_x86_64.S"),
        ),
    ];

    let label_query = Query::new(Language::asm(), "(label) @l").unwrap();
    for (name, source) in runtimes {
        let tree = parse_asm(source);
        assert!(
            !tree.root().has_error(),
            "{name} had {} syntax errors",
            tree.statistics().errors
        );
        let labels = tree.query(&label_query);
        assert!(
            !labels.is_empty(),
            "{name} should produce labeled entry points"
        );
    }
}

#[test]
fn asm_valid_syntax_edge_cases() {
    let cases = [
        "",
        "\n\n# full line comment\n// slash comment\n/* block */\n",
        "ret",
        "nop; nop; ret\n",
        "foo: bar: ret\n",
        "1: subs x0, x0, #1; b.ne 1b\n",
        "FOO = (1 << 4) | 0x3\n. = . + 16\n",
        "    mov x0, #(1 + 2) * 3\n",
        "    mov w9, #-1\n",
        "    movq %rax, %rbx # inline hash comment\n",
        "    movq %gs:(%rax), %rdx\n",
        "    movq %fs:0x28(%rip), %rax\n",
        "    mov dword ptr [rbx + 28], 0\n",
        "    vaddps zmm0{k1}{z}, zmm1, dword ptr [rax]{1to16}\n",
        "    add x0, \\\n        x1, #4\n",
        "SYM_FUNC_START(foo)\n    ret\nSYM_FUNC_END(foo)\n",
        "# 1 \"generated.S\"\n",
        ".section __TEXT,__text,regular,pure_instructions\n",
        ".section .note.GNU-stack,\"\",%progbits\n",
        ".p2align 4,,15\n",
        "    ldr r0, =0xdeadbeef\n",
        "    lw a1, %lo(val)(a0)\n",
        "    lock cmpxchgq %rsi, (%rdi)\n",
        "    rep; ret\n",
    ];
    for case in cases {
        let tree = parse_asm(case);
        assert!(
            !tree.root().has_error(),
            "expected valid assembly, got {} errors for:\n{case}",
            tree.statistics().errors
        );
    }
}

#[test]
fn asm_malformed_syntax_reports_errors_and_recovers() {
    let cases = [
        "main:\n    mov x0, [sp\n",
        "main:\n    mov x0, (1 + 2\n",
        "main:\n    tbl v1.16b, {v16.16b\n",
        "main:\n    mov x0, #1 +\n",
        "main:\n    mov x0, , x1\n",
        ".asciz \"unterminated\n",
        "main:\n    mov eax, dword ptr\n",
    ];
    for case in cases {
        let tree = parse_asm(case);
        assert!(
            tree.root().has_error(),
            "expected syntax error for malformed assembly:\n{case}"
        );
    }
}

#[test]
fn asm_image_roundtrip_incremental_reparse_and_parallel_match() {
    let source = include_str!("../../../grammars/asm/corpus/valid.S");
    let builtin = Language::asm();
    let image = builtin.to_bytes();
    let loaded = PrecompiledGrammar::from_bytes(&image).unwrap();
    let restored_lang = loaded.language();

    let t1 = Parser::new(builtin).parse(source).unwrap();
    let t2 = Parser::new(restored_lang).parse(source).unwrap();
    assert_eq!(t1.nodes(), t2.nodes());
    assert_eq!(t1.statistics(), t2.statistics());

    // Incremental reparse edit inside an instruction immediate.
    let needle = "movi v0.16b, #0xff";
    let offset = source.find(needle).unwrap() + "movi v0.16b, #0x".len();
    let edited = format!("{}aa{}", &source[..offset], &source[offset + 2..]);
    let mut parser = Parser::new(builtin);
    parser.parse(source).unwrap();
    let reparsed = parser
        .reparse(
            &edited,
            Edit {
                start_byte: offset as u32,
                old_end_byte: (offset + 2) as u32,
                new_end_byte: (offset + 2) as u32,
            },
        )
        .unwrap();
    let fresh = Parser::new(builtin).parse(&edited).unwrap();
    assert!(!reparsed.root().has_error());
    assert_eq!(reparsed.nodes(), fresh.nodes());

    // ParallelParser parity.
    let inputs = vec![source, edited.as_str(), ".text\nfoo:\n    ret\n"];
    let mut par = ParallelParser::with_config(builtin, ParallelConfig::default());
    let trees = par.parse_all(&inputs);
    assert_eq!(trees.len(), 3);
    for (res, input) in trees.into_iter().zip(inputs) {
        let tree = res.unwrap();
        assert!(!tree.root().has_error(), "parallel parse failed:\n{input}");
    }
}
