use ironoak::{
    Language, Limits, ParallelConfig, ParallelParser, Parser, choose_workers_for_lengths,
    host_parallelism, parse_polyglot_map,
};

#[test]
fn choose_workers_respects_host_amdahl_and_amortization_bounds() {
    assert!(host_parallelism() >= 1);

    // Empty / single-file / zero-byte batches always stay single-threaded.
    assert_eq!(choose_workers_for_lengths(&[], 16, 128 * 1024), 1);
    assert_eq!(choose_workers_for_lengths(&[1_000_000], 16, 128 * 1024), 1);
    assert_eq!(choose_workers_for_lengths(&[0, 0, 0, 0], 16, 128 * 1024), 1);

    // Tiny batches below 2 * min_bytes_per_worker never spawn threads.
    let tiny = vec![4_096; 20]; // 80 KiB total
    assert_eq!(choose_workers_for_lengths(&tiny, 16, 128 * 1024), 1);

    // Amdahl critical-path bound: 1 giant 500 KiB file + 50 tiny 2 KiB files (600 KiB total).
    // ceil(600 / 500) = 2 workers max — spawning 16 threads cannot beat the 500 KiB file.
    let mut skewed = vec![2 * 1024; 50];
    skewed.push(500 * 1024);
    assert_eq!(choose_workers_for_lengths(&skewed, 16, 64 * 1024), 2);

    // Amortization bound: 400 KiB total with 128 KiB/worker -> floor(400 / 128) = 3 workers.
    let medium = vec![20 * 1024; 20];
    assert_eq!(choose_workers_for_lengths(&medium, 16, 128 * 1024), 3);

    // Host cap & file count cap.
    let large = vec![256 * 1024; 64]; // 16 MiB across 64 files
    assert_eq!(choose_workers_for_lengths(&large, 8, 128 * 1024), 8);
    assert_eq!(choose_workers_for_lengths(&large[..4], 16, 128 * 1024), 4);
}

#[test]
fn parallel_parser_matches_sequential_in_original_order_and_reuses_pool() {
    // Mix of tiny, medium, and large Rust sources to force LPT reordering across workers.
    let mut sources: Vec<String> = Vec::new();
    for i in 0..48 {
        let repeat = match i % 6 {
            0 => 40,
            1 => 1,
            2 => 15,
            3 => 2,
            4 => 80,
            _ => 4,
        };
        let mut src = String::new();
        for j in 0..repeat {
            src.push_str(&format!(
                "pub fn f_{i}_{j}(x: usize) -> usize {{ let y = x + {j}; y * 2 }}\n"
            ));
        }
        sources.push(src);
    }

    let mut seq_parser = Parser::new(Language::rust());
    let expected: Vec<(usize, u32, usize)> = sources
        .iter()
        .map(|s| {
            let tree = seq_parser.parse(s).expect("sequential parse");
            (
                tree.nodes().len(),
                tree.statistics().errors,
                tree.root().children().count(),
            )
        })
        .collect();

    // Force multi-worker execution with a low amortization threshold.
    let config = ParallelConfig {
        max_workers: 4,
        min_bytes_per_worker: 256,
        limits: Limits::default(),
    };
    let mut parallel = ParallelParser::with_config(Language::rust(), config);
    assert!(parallel.workers_for(&sources) >= 2);

    // First batch via parse_map (extracts compact tuple on worker thread).
    let actual_map = parallel.parse_map(&sources, |idx, res| {
        let tree = res.expect("parallel parse_map");
        (
            idx,
            tree.nodes().len(),
            tree.statistics().errors,
            tree.root().children().count(),
        )
    });
    assert_eq!(actual_map.len(), expected.len());
    for (idx, ((got_idx, nodes, errs, children), &(exp_nodes, exp_errs, exp_children))) in
        actual_map.into_iter().zip(&expected).enumerate()
    {
        assert_eq!(got_idx, idx);
        assert_eq!((nodes, errs, children), (exp_nodes, exp_errs, exp_children));
    }

    // Second batch reusing the exact same ParallelParser pool via parse_all.
    let trees = parallel.parse_all(&sources);
    assert_eq!(trees.len(), expected.len());
    for (tree_res, &(exp_nodes, exp_errs, exp_children)) in trees.into_iter().zip(&expected) {
        let tree = tree_res.expect("parallel parse_all");
        assert_eq!(
            (
                tree.nodes().len(),
                tree.statistics().errors,
                tree.root().children().count()
            ),
            (exp_nodes, exp_errs, exp_children)
        );
    }

    // Tiny batch on the same pool falls back to 1 worker inline cleanly.
    let single = parallel.parse_all(&sources[..1]);
    assert_eq!(single.len(), 1);
    assert_eq!(single[0].as_ref().unwrap().nodes().len(), expected[0].0);
}

#[test]
fn parallel_parser_propagates_per_file_capacity_errors() {
    let sources = vec![
        "{\"ok\": 1}".to_string(),
        format!("[{}]", vec!["1"; 500].join(", ")),
        "{\"also_ok\": true}".to_string(),
    ];
    let config = ParallelConfig {
        max_workers: 3,
        min_bytes_per_worker: 4,
        limits: Limits {
            nodes: 64,
            stack: 64,
            tokens: 64,
        },
    };
    let mut parallel = ParallelParser::with_config(Language::json(), config);
    let results = parallel.parse_all(&sources);
    assert!(results[0].is_ok());
    assert!(results[1].is_err());
    assert!(results[2].is_ok());
}

#[test]
fn polyglot_parallel_batch_matches_sequential_across_languages() {
    let inputs: Vec<(Language<'static>, String)> = vec![
        (Language::rust(), "fn a() -> i32 { 1 + 2 }\n".repeat(30)),
        (
            Language::python(),
            "def f(x):\n    return x + 1\n".repeat(40),
        ),
        (
            Language::json(),
            "{\"items\": [1, 2, 3, true, null]}".into(),
        ),
        (
            Language::c(),
            "int add(int a, int b) { return a + b; }\n".repeat(25),
        ),
        (
            Language::go(),
            "package p\nfunc g(x int) int { return x }\n".repeat(20),
        ),
        (
            Language::typescript(),
            "export const add = (a: number, b: number): number => a + b;\n".repeat(35),
        ),
        (Language::python(), "class C:\n    pass\n".into()),
        (Language::rust(), "struct S(u32);".into()),
    ];

    let expected: Vec<(usize, u32)> = inputs
        .iter()
        .map(|(lang, src)| {
            let mut p = Parser::new(*lang);
            let t = p.parse(src).expect("sequential polyglot parse");
            (t.nodes().len(), t.statistics().errors)
        })
        .collect();

    let config = ParallelConfig {
        max_workers: 4,
        min_bytes_per_worker: 64,
        limits: Limits::default(),
    };
    let got = parse_polyglot_map(&inputs, config, |idx, res| {
        let t = res.expect("parallel polyglot parse");
        (idx, t.nodes().len(), t.statistics().errors)
    });

    assert_eq!(got.len(), expected.len());
    for (idx, ((got_idx, nodes, errs), &(exp_nodes, exp_errs))) in
        got.into_iter().zip(&expected).enumerate()
    {
        assert_eq!(got_idx, idx);
        assert_eq!((nodes, errs), (exp_nodes, exp_errs));
    }
}
