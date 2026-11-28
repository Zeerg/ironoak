use ironoak::{Edit, Language, Limits, Parser};
use std::{hint::black_box, time::Instant};
use tree_sitter::{InputEdit, Point};

const CORPUS: &str = include_str!("../../../grammars/bash/corpus/commands.bash");
const SAMPLES: usize = 9;

fn ts_parser() -> tree_sitter::Parser {
    let mut parser = tree_sitter::Parser::new();
    parser
        .set_language(&tree_sitter_bash::LANGUAGE.into())
        .unwrap();
    parser
}

fn assembly_parser(source_len: usize) -> Parser<'static> {
    Parser::with_limits(
        Language::bash(),
        Limits {
            nodes: u32::try_from((source_len * 3).max(65_536)).unwrap(),
            stack: 32_768,
            tokens: u32::try_from(source_len.max(65_536)).unwrap(),
        },
    )
}

fn elapsed(iterations: usize, operation: &mut impl FnMut()) -> f64 {
    let start = Instant::now();
    for _ in 0..iterations {
        operation();
    }
    start.elapsed().as_secs_f64() / iterations as f64
}

fn compare(name: &str, bytes: usize, mut assembly: impl FnMut(), mut ts: impl FnMut()) {
    for _ in 0..3 {
        assembly();
        ts();
    }
    let slowest = elapsed(1, &mut assembly).max(elapsed(1, &mut ts));
    let iterations = (0.12 / slowest).ceil().clamp(3.0, 10_000.0) as usize;
    let mut a = Vec::new();
    let mut t = Vec::new();
    for sample in 0..SAMPLES {
        let (av, tv) = if sample % 2 == 0 {
            (
                elapsed(iterations, &mut assembly),
                elapsed(iterations, &mut ts),
            )
        } else {
            let tv = elapsed(iterations, &mut ts);
            (elapsed(iterations, &mut assembly), tv)
        };
        println!(
            "sample,{name},{sample},{iterations},{bytes},{:.3},{:.3}",
            av * 1e6,
            tv * 1e6
        );
        a.push(av);
        t.push(tv);
    }
    a.sort_by(f64::total_cmp);
    t.sort_by(f64::total_cmp);
    let am = a[SAMPLES / 2];
    let tm = t[SAMPLES / 2];
    println!(
        "summary,{name},{bytes},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3}",
        am * 1e6,
        a[0] * 1e6,
        a[SAMPLES - 1] * 1e6,
        tm * 1e6,
        t[0] * 1e6,
        t[SAMPLES - 1] * 1e6,
        tm / am,
        bytes as f64 / am / 1_048_576.0,
        bytes as f64 / tm / 1_048_576.0
    );
}

fn full(name: &str, source: &str) {
    let mut assembly = assembly_parser(source.len());
    let mut ts = ts_parser();
    let at = assembly.parse(source).unwrap();
    let tt = ts.parse(source, None).unwrap();
    assert!(!at.root().has_error(), "asast rejected {name}");
    assert!(!tt.root_node().has_error(), "tree-sitter rejected {name}");
    println!(
        "input,{name},{},{},{}",
        source.len(),
        at.nodes().len(),
        tt.root_node().descendant_count()
    );
    drop((at, tt));
    compare(
        name,
        source.len(),
        || {
            let tree = assembly.parse(black_box(source)).unwrap();
            assert!(!tree.root().has_error());
            black_box(tree);
        },
        || {
            let tree = ts.parse(black_box(source), None).unwrap();
            assert!(!tree.root_node().has_error());
            black_box(tree);
        },
    );
}

fn commands(sources: &[&str]) {
    let bytes: usize = sources.iter().map(|s| s.len()).sum();
    let mut assembly = assembly_parser(0);
    let mut ts = ts_parser();
    compare(
        "shared_commands_separately",
        bytes,
        || {
            for source in sources {
                let tree = assembly.parse(black_box(source)).unwrap();
                assert!(!tree.root().has_error());
                black_box(tree);
            }
        },
        || {
            for source in sources {
                let tree = ts.parse(black_box(source), None).unwrap();
                assert!(!tree.root_node().has_error());
                black_box(tree);
            }
        },
    );
}

fn incremental(name: &str, source: &str, start: usize) {
    assert!(source.as_bytes()[start].is_ascii_digit());
    let mut changed = source.as_bytes().to_vec();
    changed[start] = if changed[start] == b'0' { b'1' } else { b'0' };
    let changed = String::from_utf8(changed).unwrap();
    let sources = [source, changed.as_str()];
    let row = source[..start].bytes().filter(|&b| b == b'\n').count();
    let column = source[..start].rfind('\n').map_or(start, |i| start - i - 1);
    let edit = Edit {
        start_byte: start as u32,
        old_end_byte: start as u32 + 1,
        new_end_byte: start as u32 + 1,
    };
    let ts_edit = InputEdit {
        start_byte: start,
        old_end_byte: start + 1,
        new_end_byte: start + 1,
        start_position: Point::new(row, column),
        old_end_position: Point::new(row, column + 1),
        new_end_position: Point::new(row, column + 1),
    };
    let mut assembly = assembly_parser(source.len());
    let mut ts = ts_parser();
    assert!(!assembly.parse(source).unwrap().root().has_error());
    let checked = assembly.reparse(&changed, edit).unwrap();
    assert!(!checked.root().has_error());
    assert_eq!(checked.nodes(), assembly.parse(&changed).unwrap().nodes());
    assembly.parse(source).unwrap();
    let mut old = ts.parse(source, None).unwrap();
    assert!(!old.root_node().has_error());
    old.edit(&ts_edit);
    let updated = ts.parse(&changed, Some(&old)).unwrap();
    let fresh = ts.parse(&changed, None).unwrap();
    assert!(!updated.root_node().has_error());
    assert_eq!(updated.root_node().to_sexp(), fresh.root_node().to_sexp());
    old = ts.parse(source, None).unwrap();
    let mut ai = 0;
    let mut ti = 0;
    println!(
        "edit,{name},{start},{row},{column},{}",
        checked.statistics().reused_tokens
    );
    compare(
        name,
        source.len(),
        || {
            ai ^= 1;
            let tree = assembly.reparse(black_box(sources[ai]), edit).unwrap();
            assert!(!tree.root().has_error());
            black_box(tree);
        },
        || {
            ti ^= 1;
            old.edit(&ts_edit);
            let tree = ts.parse(black_box(sources[ti]), Some(&old)).unwrap();
            assert!(!tree.root_node().has_error());
            black_box(&tree);
            old = tree;
        },
    );
}

fn main() {
    println!(
        "# Release API benchmark; warm parsers; tree destruction included; grammar compilation and I/O excluded."
    );
    println!(
        "# Tree-sitter 0.27.1; tree-sitter-bash 0.25.1; nine alternating-order samples; us per operation."
    );
    println!("# sample,name,index,iterations,bytes,asast_us,tree_sitter_us");
    println!(
        "# summary,name,bytes,asast_median_us,asast_min_us,asast_max_us,ts_median_us,ts_min_us,ts_max_us,ts_over_asast,asast_MiB_s,ts_MiB_s"
    );
    let mut assembly = assembly_parser(0);
    let mut ts = ts_parser();
    let mut shared = Vec::new();
    assert_eq!(CORPUS.lines().count(), 1_000);
    for (index, source) in CORPUS.lines().enumerate() {
        assert!(!assembly.parse(source).unwrap().root().has_error());
        if ts.parse(source, None).unwrap().root_node().has_error() {
            println!("excluded,{},{}", index + 1, source);
        } else {
            shared.push(source);
        }
    }
    println!("coverage,1000,{},{}", shared.len(), 1000 - shared.len());
    let script = shared.join("\n") + "\n";
    commands(&shared);
    full("shared_command_script", &script);
    full("shared_command_script_x16", &script.repeat(16));
    for (name, from) in [
        ("edit_start", 0),
        ("edit_middle", script.len() / 2),
        ("edit_end", script.len() - 100),
    ] {
        let offset = script.as_bytes()[from..]
            .iter()
            .position(u8::is_ascii_digit)
            .unwrap();
        incremental(name, &script, from + offset);
    }
}
