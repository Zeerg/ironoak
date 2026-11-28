use ironoak::{Language, Limits, Parser, PrecompiledGrammar, Query};
use std::{hint::black_box, time::Instant};

struct LangBench {
    name: &'static str,
    language: fn() -> Language<'static>,
    corpus: &'static str,
    query_pattern: &'static str,
}

const LANGUAGES: &[LangBench] = &[
    LangBench {
        name: "json",
        language: Language::json,
        corpus: "{\"service\": \"asast\", \"port\": 8080, \"features\": [\"aarch64\", \"lr1\", \"dfa\"], \"metrics\": {\"fast\": true, \"allocations\": 0}}",
        query_pattern: "(pair (string) @key (value (_) @val))",
    },
    LangBench {
        name: "bash",
        language: Language::bash,
        corpus: include_str!("../../../../grammars/bash/corpus/commands.bash"),
        query_pattern: "(simple_command (_) @cmd)",
    },
    LangBench {
        name: "python",
        language: Language::python,
        corpus: include_str!("../../../../grammars/python/corpus/valid.py"),
        query_pattern: "(function_definition (identifier) @fn)",
    },
    LangBench {
        name: "rust",
        language: Language::rust,
        corpus: include_str!("../../../../grammars/rust/corpus/valid.rs"),
        query_pattern: "(function_item (identifier) @fn)",
    },
    LangBench {
        name: "typescript",
        language: Language::typescript,
        corpus: include_str!("../../../../grammars/typescript/corpus/valid.ts"),
        query_pattern: "(function_declaration (identifier_token) @fn)",
    },
    LangBench {
        name: "php",
        language: Language::php,
        corpus: include_str!("../../../../grammars/php/corpus/valid.php"),
        query_pattern: "(function_declaration (_) @fn)",
    },
    LangBench {
        name: "go",
        language: Language::go,
        corpus: include_str!("../../../../grammars/go/corpus/valid.go"),
        query_pattern: "(function_declaration (identifier) @fn)",
    },
    LangBench {
        name: "c",
        language: Language::c,
        corpus: include_str!("../../../../grammars/c/corpus/valid.c"),
        query_pattern: "(function_definition (identifier) @fn)",
    },
    LangBench {
        name: "sql",
        language: Language::sql,
        corpus: include_str!("../../../../grammars/sql/corpus/valid.sql"),
        query_pattern: "(select_statement (_) @clause)",
    },
    LangBench {
        name: "html",
        language: Language::html,
        corpus: include_str!("../../../../grammars/html/corpus/valid.html"),
        query_pattern: "(element (start_tag (tag_name) @tag))",
    },
    LangBench {
        name: "toml",
        language: Language::toml,
        corpus: include_str!("../../../../grammars/toml/corpus/valid.toml"),
        query_pattern: "(pair (key) @key)",
    },
];

fn measure_median_us(iterations: usize, mut op: impl FnMut()) -> f64 {
    for _ in 0..2 {
        op();
    }
    let mut samples = Vec::with_capacity(7);
    for _ in 0..7 {
        let start = Instant::now();
        for _ in 0..iterations {
            op();
        }
        samples.push(start.elapsed().as_secs_f64() * 1e6 / iterations as f64);
    }
    samples.sort_by(f64::total_cmp);
    samples[samples.len() / 2]
}

fn main() {
    println!(
        "# Multi-language release benchmark across all 11 built-in grammars (AArch64 assembly runtime)"
    );
    println!(
        "language,corpus_bytes,nodes,image_bytes,cold_init_ms,precompiled_load_us,parse_us,parse_MiB_s,cursor_us,query_us,query_matches"
    );

    for entry in LANGUAGES {
        let t0 = Instant::now();
        let lang = (entry.language)();
        let cold_init_ms = t0.elapsed().as_secs_f64() * 1e3;

        let image = lang.to_bytes();
        let precompiled_load_us = measure_median_us(20, || {
            let loaded = PrecompiledGrammar::from_bytes(black_box(&image)).unwrap();
            black_box(loaded);
        });

        let limits = Limits {
            nodes: (entry.corpus.len() * 4).max(65_536) as u32,
            stack: 32_768,
            tokens: (entry.corpus.len() * 2).max(65_536) as u32,
        };
        let mut parser = Parser::with_limits(lang, limits);
        let tree = parser.parse(entry.corpus).unwrap();
        assert!(
            !tree.root().has_error(),
            "corpus parse error for {}",
            entry.name
        );
        let node_count = tree.nodes().len();

        let parse_iters = (50_000 / entry.corpus.len().max(1)).clamp(10, 500);
        let parse_us = measure_median_us(parse_iters, || {
            let t = parser.parse(black_box(entry.corpus)).unwrap();
            black_box(t);
        });
        let parse_mib_s = (entry.corpus.len() as f64 / (parse_us * 1e-6)) / 1_048_576.0;

        let cursor_us = measure_median_us(200, || {
            let mut cursor = tree.walk();
            let mut visited = 1usize;
            while cursor.step_preorder() {
                visited += 1;
            }
            assert_eq!(visited, node_count);
            black_box(visited);
        });

        let query = Query::new(lang, entry.query_pattern).unwrap();
        let matches = tree.query(&query).len();
        let query_us = measure_median_us(200, || {
            let m = tree.query(black_box(&query));
            black_box(m);
        });

        println!(
            "{},{},{},{},{:.2},{:.1},{:.2},{:.1},{:.2},{:.2},{}",
            entry.name,
            entry.corpus.len(),
            node_count,
            image.len(),
            cold_init_ms,
            precompiled_load_us,
            parse_us,
            parse_mib_s,
            cursor_us,
            query_us,
            matches
        );
    }
}
