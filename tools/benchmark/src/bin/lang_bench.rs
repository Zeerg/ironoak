use ironoak::{Edit, Language, Limits, Parser};
use std::{
    env, fs,
    hint::black_box,
    path::{Path, PathBuf},
    time::Instant,
};
use tree_sitter::{InputEdit, Language as TsLanguage, Parser as TsParser, Point};

const SAMPLES: usize = 9;

fn resolve(name: &str) -> Result<(Language<'static>, TsLanguage, &'static str), String> {
    match name {
        "go" => Ok((Language::go(), tree_sitter_go::LANGUAGE.into(), "go-0.25.0")),
        "c" => Ok((Language::c(), tree_sitter_c::LANGUAGE.into(), "c-0.24.2")),
        "bash" => Ok((
            Language::bash(),
            tree_sitter_bash::LANGUAGE.into(),
            "bash-0.25.1",
        )),
        "python" => Ok((
            Language::python(),
            tree_sitter_python::LANGUAGE.into(),
            "python-0.25.0",
        )),
        "rust" => Ok((
            Language::rust(),
            tree_sitter_rust::LANGUAGE.into(),
            "rust-0.24.2",
        )),
        "php" => Ok((
            Language::php(),
            tree_sitter_php::LANGUAGE_PHP.into(),
            "php-0.25.1",
        )),
        "typescript" => Ok((
            Language::typescript(),
            tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
            "typescript-0.23.2",
        )),
        "javascript" => Ok((
            Language::javascript(),
            tree_sitter_javascript::LANGUAGE.into(),
            "javascript-0.25.0",
        )),
        "html" => Ok((
            Language::html(),
            tree_sitter_html::LANGUAGE.into(),
            "html-0.23.2",
        )),
        "java" => Ok((
            Language::java(),
            tree_sitter_java::LANGUAGE.into(),
            "java-0.23.5",
        )),
        "cpp" => Ok((
            Language::cpp(),
            tree_sitter_cpp::LANGUAGE.into(),
            "cpp-0.23.4",
        )),
        "csharp" => Ok((
            Language::csharp(),
            tree_sitter_c_sharp::LANGUAGE.into(),
            "c_sharp-0.23.5",
        )),
        _ => Err(format!("unsupported language: {name}")),
    }
}

fn load_manifest(root: &Path, manifest: &Path) -> Result<Vec<(String, String)>, String> {
    let text = fs::read_to_string(manifest).map_err(|e| format!("manifest: {e}"))?;
    let mut out = Vec::new();
    for line in text.lines() {
        let rel = line.trim();
        if rel.is_empty() {
            continue;
        }
        let full = root.join(rel);
        let bytes = fs::read(&full).map_err(|e| format!("read {rel}: {e}"))?;
        if let Ok(src) = String::from_utf8(bytes) {
            out.push((rel.to_owned(), src));
        }
    }
    Ok(out)
}

fn elapsed(iterations: usize, op: &mut impl FnMut()) -> f64 {
    let start = Instant::now();
    for _ in 0..iterations {
        op();
    }
    start.elapsed().as_secs_f64() / iterations as f64
}

fn point_at(src: &str, byte_offset: usize) -> Point {
    let mut row = 0usize;
    let mut col = 0usize;
    for b in src.as_bytes()[..byte_offset].iter().copied() {
        if b == b'\n' {
            row += 1;
            col = 0;
        } else {
            col += 1;
        }
    }
    Point { row, column: col }
}

fn bench_batch(label: &str, sources: &[&str], assembly: &mut Parser<'_>, ts: &mut TsParser) {
    let bytes: usize = sources.iter().map(|s| s.len()).sum();
    let mut a = || {
        for &src in sources {
            let tree = assembly.parse(black_box(src)).expect("asast parse failed");
            assert_eq!(tree.statistics().errors, 0);
            assert!(!tree.root().has_error());
            black_box(tree);
        }
    };
    let mut t = || {
        for &src in sources {
            let tree = ts.parse(black_box(src), None).expect("ts parse failed");
            assert!(!tree.root_node().has_error());
            black_box(tree);
        }
    };

    // Warmup
    let warm = elapsed(1, &mut a).max(elapsed(1, &mut t));
    let iterations = (0.15 / warm).ceil().clamp(2.0, 10_000.0) as usize;

    let mut at = Vec::with_capacity(SAMPLES);
    let mut tt = Vec::with_capacity(SAMPLES);
    for sample in 0..SAMPLES {
        let (av, tv) = if sample % 2 == 0 {
            (elapsed(iterations, &mut a), elapsed(iterations, &mut t))
        } else {
            let tv = elapsed(iterations, &mut t);
            (elapsed(iterations, &mut a), tv)
        };
        println!(
            "sample,{label},{sample},{iterations},{},{bytes},{:.3},{:.3}",
            sources.len(),
            av * 1e6,
            tv * 1e6
        );
        at.push(av);
        tt.push(tv);
    }
    at.sort_by(f64::total_cmp);
    tt.sort_by(f64::total_cmp);
    let a_med = at[SAMPLES / 2];
    let t_med = tt[SAMPLES / 2];
    let a_mib = (bytes as f64 / a_med) / 1_048_576.0;
    let t_mib = (bytes as f64 / t_med) / 1_048_576.0;
    println!(
        "summary,{label},{},{bytes},{:.3},{:.3},{:.3},{:.1},{:.3},{:.3},{:.3},{:.1},{:.3}x",
        sources.len(),
        a_med * 1e6,
        at[0] * 1e6,
        at[SAMPLES - 1] * 1e6,
        a_mib,
        t_med * 1e6,
        tt[0] * 1e6,
        tt[SAMPLES - 1] * 1e6,
        t_mib,
        t_med / a_med
    );
}

fn bench_edit(label: &str, src: &str, offset: usize, assembly: &mut Parser<'_>, ts: &mut TsParser) {
    let orig_byte = src.as_bytes()[offset];
    let new_byte = if orig_byte == b'0' { b'1' } else { b'0' };
    let mut modified_bytes = src.as_bytes().to_vec();
    modified_bytes[offset] = new_byte;
    let modified = String::from_utf8(modified_bytes).expect("utf8 edit");

    let pt_start = point_at(src, offset);
    let pt_end = point_at(src, offset + 1);
    let as_edit = Edit {
        start_byte: offset as u32,
        old_end_byte: (offset + 1) as u32,
        new_end_byte: (offset + 1) as u32,
    };
    let ts_edit = InputEdit {
        start_byte: offset,
        old_end_byte: offset + 1,
        new_end_byte: offset + 1,
        start_position: pt_start,
        old_end_position: pt_end,
        new_end_position: pt_end,
    };

    // Verify incremental correctness before timing
    let base_a = assembly.parse(src).expect("base asast parse");
    assert!(!base_a.root().has_error());
    let inc_a = assembly
        .reparse(&modified, as_edit)
        .expect("inc asast parse");
    let fresh_a = assembly.parse(&modified).expect("fresh asast parse");
    assert_eq!(
        inc_a.nodes(),
        fresh_a.nodes(),
        "incremental mismatch for {label}"
    );

    let mut base_t = ts.parse(src, None).expect("base ts parse");
    assert!(!base_t.root_node().has_error());
    base_t.edit(&ts_edit);
    let inc_t = ts.parse(&modified, Some(&base_t)).expect("inc ts parse");
    assert!(!inc_t.root_node().has_error());

    // Re-seed assembly parser with `src`
    let _ = assembly.parse(src).unwrap();
    let mut a_is_orig = true;
    let mut a = || {
        let target = if a_is_orig { modified.as_str() } else { src };
        let tree = assembly.reparse(black_box(target), as_edit).unwrap();
        assert!(!tree.root().has_error());
        black_box(tree);
        a_is_orig = !a_is_orig;
    };

    let mut cur_t = ts.parse(src, None).unwrap();
    let mut t_is_orig = true;
    let mut t = || {
        let target = if t_is_orig { modified.as_str() } else { src };
        cur_t.edit(&ts_edit);
        cur_t = ts.parse(black_box(target), Some(&cur_t)).unwrap();
        assert!(!cur_t.root_node().has_error());
        t_is_orig = !t_is_orig;
    };

    let warm = elapsed(2, &mut a).max(elapsed(2, &mut t));
    let iterations = ((0.12 / warm).ceil().clamp(4.0, 20_000.0) as usize) & !1; // even

    let mut at = Vec::with_capacity(SAMPLES);
    let mut tt = Vec::with_capacity(SAMPLES);
    for sample in 0..SAMPLES {
        let (av, tv) = if sample % 2 == 0 {
            (elapsed(iterations, &mut a), elapsed(iterations, &mut t))
        } else {
            let tv = elapsed(iterations, &mut t);
            (elapsed(iterations, &mut a), tv)
        };
        at.push(av);
        tt.push(tv);
    }
    at.sort_by(f64::total_cmp);
    tt.sort_by(f64::total_cmp);
    let a_med = at[SAMPLES / 2];
    let t_med = tt[SAMPLES / 2];
    println!(
        "edit_summary,{label},1,{},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3}x",
        src.len(),
        a_med * 1e6,
        at[0] * 1e6,
        at[SAMPLES - 1] * 1e6,
        t_med * 1e6,
        tt[0] * 1e6,
        tt[SAMPLES - 1] * 1e6,
        t_med / a_med
    );
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() != 3 {
        return Err("usage: lang_bench <language> <root> <manifest>".into());
    }
    let lang_name = &args[0];
    let root = PathBuf::from(&args[1]);
    let manifest = PathBuf::from(&args[2]);

    let t0 = Instant::now();
    let (language, ts_lang, ts_label) = resolve(lang_name)?;
    let cold_init_ms = t0.elapsed().as_secs_f64() * 1e3;
    let image_bytes = language.to_bytes().len();

    let inputs = load_manifest(&root, &manifest)?;
    let largest = inputs.iter().map(|(_, s)| s.len()).max().unwrap_or(0);
    let limits = Limits {
        nodes: largest.saturating_mul(12).clamp(65_536, 4_000_000) as u32,
        stack: 65_536,
        tokens: largest.saturating_mul(2).clamp(65_536, 2_000_000) as u32,
    };
    let mut assembly = Parser::with_limits(language, limits);
    let mut ts = TsParser::new();
    ts.set_language(&ts_lang)?;

    let mut shared: Vec<(&str, &str)> = Vec::new();
    let (mut as_clean, mut ts_clean) = (0usize, 0usize);
    let (mut as_nodes_total, mut ts_nodes_total) = (0usize, 0usize);
    let mut total_bytes = 0usize;
    let mut shared_bytes = 0usize;

    for (rel, src) in &inputs {
        total_bytes += src.len();
        let a_ok = match assembly.parse(src) {
            Ok(tree) if tree.statistics().errors == 0 && !tree.root().has_error() => {
                as_clean += 1;
                Some(tree.nodes().len())
            }
            _ => None,
        };
        let t_ok = match ts.parse(src, None) {
            Some(tree) if !tree.root_node().has_error() => {
                ts_clean += 1;
                Some(tree.root_node().descendant_count())
            }
            _ => None,
        };
        if let (Some(an), Some(tn)) = (a_ok, t_ok) {
            shared.push((rel.as_str(), src.as_str()));
            shared_bytes += src.len();
            as_nodes_total += an;
            ts_nodes_total += tn;
        }
    }

    println!(
        "# lang={lang_name} ts={ts_label} cold_init_ms={cold_init_ms:.2} image_bytes={image_bytes}"
    );
    println!(
        "# coverage: total={}/{}B asast_clean={} ts_clean={} shared={}/{}B asast_nodes={} ts_nodes={}",
        inputs.len(),
        total_bytes,
        as_clean,
        ts_clean,
        shared.len(),
        shared_bytes,
        as_nodes_total,
        ts_nodes_total
    );
    println!(
        "# summary,label,files,bytes,asast_med_us,asast_min_us,asast_max_us,asast_MiB_s,ts_med_us,ts_min_us,ts_max_us,ts_MiB_s,ts_over_asast"
    );

    let sources: Vec<&str> = shared.iter().map(|(_, s)| *s).collect();
    if !sources.is_empty() {
        bench_batch(lang_name, &sources, &mut assembly, &mut ts);
        // Find largest shared file with an ASCII digit in its middle/end for incremental edit benchmark
        if let Some((name, big)) = shared.iter().max_by_key(|(_, s)| s.len()) {
            let len = big.len();
            let find_digit = |start: usize| -> Option<usize> {
                big.as_bytes()[start..]
                    .iter()
                    .position(|b| b.is_ascii_digit())
                    .map(|off| start + off)
            };
            if let Some(pos) = find_digit(len / 2) {
                bench_edit(
                    &format!("{lang_name}:edit_mid:{name}"),
                    big,
                    pos,
                    &mut assembly,
                    &mut ts,
                );
            }
            if let Some(pos) = find_digit((len * 9) / 10) {
                bench_edit(
                    &format!("{lang_name}:edit_end:{name}"),
                    big,
                    pos,
                    &mut assembly,
                    &mut ts,
                );
            }
        }
    }
    Ok(())
}
