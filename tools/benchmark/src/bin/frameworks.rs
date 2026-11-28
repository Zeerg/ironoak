use ironoak::{Language, Limits, Parser};
use std::{
    env, fs,
    hint::black_box,
    io,
    path::{Path, PathBuf},
    time::Instant,
};

const SAMPLES: usize = 9;

struct Input {
    path: PathBuf,
    bytes: u64,
    source: Result<String, (&'static str, String)>,
}

fn source_files(
    path: &Path,
    extensions: &[&str],
    paths: &mut Vec<(PathBuf, u64)>,
) -> io::Result<()> {
    let metadata = fs::symlink_metadata(path)?;
    if metadata.file_type().is_symlink() || path.file_name().is_some_and(|name| name == ".git") {
        return Ok(());
    }
    if metadata.is_dir() {
        for entry in fs::read_dir(path)? {
            source_files(&entry?.path(), extensions, paths)?;
        }
    } else if metadata.is_file()
        && path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| extensions.contains(&e))
    {
        paths.push((path.to_owned(), metadata.len()));
    }
    Ok(())
}

fn load((path, mut bytes): (PathBuf, u64)) -> Input {
    let source = match fs::read(&path) {
        Ok(contents) => {
            bytes = contents.len() as u64;
            String::from_utf8(contents)
                .map_err(|error| ("invalid_utf8", error.utf8_error().to_string()))
        }
        Err(error) => Err(("unreadable", error.to_string())),
    };
    Input {
        path,
        bytes,
        source,
    }
}

fn quoted(value: &str) -> String {
    format!("\"{}\"", value.replace('"', "\"\""))
}

fn elapsed(iterations: usize, operation: &mut impl FnMut()) -> f64 {
    let start = Instant::now();
    for _ in 0..iterations {
        operation();
    }
    start.elapsed().as_secs_f64() / iterations as f64
}

fn compare(name: &str, sources: &[&str], assembly: &mut Parser<'_>, ts: &mut tree_sitter::Parser) {
    let bytes: usize = sources.iter().map(|source| source.len()).sum();
    let mut a = || {
        for &source in sources {
            let tree = assembly
                .parse(black_box(source))
                .expect("asast shared input failed");
            assert_eq!(tree.statistics().errors, 0);
            assert!(!tree.root().has_error());
            black_box(tree);
        }
    };
    let mut t = || {
        for &source in sources {
            let tree = ts
                .parse(black_box(source), None)
                .expect("Tree-sitter shared input failed");
            assert!(!tree.root_node().has_error());
            black_box(tree);
        }
    };
    let warm = elapsed(1, &mut a).max(elapsed(1, &mut t));
    let iterations = (0.12 / warm).ceil().clamp(1.0, 10_000.0) as usize;
    let mut at = Vec::new();
    let mut tt = Vec::new();
    for sample in 0..SAMPLES {
        let (av, tv) = if sample % 2 == 0 {
            (elapsed(iterations, &mut a), elapsed(iterations, &mut t))
        } else {
            let tv = elapsed(iterations, &mut t);
            (elapsed(iterations, &mut a), tv)
        };
        println!(
            "sample,{name},{sample},{iterations},{},{bytes},{:.3},{:.3}",
            sources.len(),
            av * 1e6,
            tv * 1e6
        );
        at.push(av);
        tt.push(tv);
    }
    at.sort_by(f64::total_cmp);
    tt.sort_by(f64::total_cmp);
    println!(
        "summary,{name},{},{bytes},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3}",
        sources.len(),
        at[SAMPLES / 2] * 1e6,
        at[0] * 1e6,
        at[SAMPLES - 1] * 1e6,
        tt[SAMPLES / 2] * 1e6,
        tt[0] * 1e6,
        tt[SAMPLES - 1] * 1e6,
        tt[SAMPLES / 2] / at[SAMPLES / 2]
    );
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let arguments: Vec<_> = env::args().skip(1).collect();
    let coverage_only = match arguments.as_slice() {
        [] => false,
        [argument] if argument == "--coverage-only" => true,
        _ => return Err("usage: frameworks [--coverage-only]".into()),
    };
    let only = env::var("ASAST_REFERENCE_FRAMEWORK").ok();
    if only
        .as_deref()
        .is_some_and(|name| !["axum", "bash-it", "laravel", "nestjs"].contains(&name))
    {
        return Err("ASAST_REFERENCE_FRAMEWORK must be axum, bash-it, laravel, or nestjs".into());
    }
    println!(
        "# Complete framework files; skip only .git and symlinks. Never execute or import framework code."
    );
    println!("# Tree-sitter 0.27.1; Rust 0.24.2; Bash 0.25.1; PHP 0.25.1; TypeScript 0.23.2.");
    println!(
        "# Time only shared zero-diagnostic files, with nine alternating-order samples. No shared files means no timed win."
    );
    println!(
        "# Full API: ordinary asast source/node copies and Tree-sitter allocation; include tree destruction."
    );
    println!(
        "# Exclude disk reads, parser setup, and coverage checks. Times are microseconds per complete file batch."
    );
    println!(
        "# Unreadable file bytes use metadata. Blank parser fields mean unavailable. Directory scan errors stop the run."
    );
    println!(
        "# file,framework,path,bytes,asast_status,asast_errors,asast_nodes,asast_first_error_byte,ts_root_error,ts_nodes"
    );
    println!(
        "# coverage,framework,all_files,all_bytes,unreadable,invalid_utf8,asast_clean_files,asast_clean_bytes,ts_clean_files,ts_clean_bytes,shared_clean_files,shared_clean_bytes"
    );
    println!("# sample,framework,index,iterations,files,bytes,asast_batch_us,ts_batch_us");
    println!(
        "# summary,framework,files,bytes,asast_median_us,asast_min_us,asast_max_us,ts_median_us,ts_min_us,ts_max_us,ts_over_asast"
    );
    for (name, directory, extensions) in [
        ("axum", "axum", &["rs"][..]),
        ("bash-it", "bash-it", &["sh", "bash"][..]),
        ("laravel", "laravel", &["php"][..]),
        ("nestjs", "nest", &["ts"][..]),
    ] {
        if only.as_deref().is_some_and(|filter| filter != name) {
            continue;
        }
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(format!("../../artifacts/framework-{directory}"));
        let mut paths = Vec::new();
        source_files(&root, extensions, &mut paths)?;
        paths.sort();
        let inputs: Vec<_> = paths.into_iter().map(load).collect();
        let total_bytes: u64 = inputs.iter().map(|input| input.bytes).sum();
        let largest = inputs
            .iter()
            .filter_map(|input| input.source.as_ref().ok())
            .map(String::len)
            .max()
            .unwrap_or(0);
        let (language, reference): (Language<'static>, tree_sitter::Language) = match name {
            "axum" => (Language::rust(), tree_sitter_rust::LANGUAGE.into()),
            "bash-it" => (Language::bash(), tree_sitter_bash::LANGUAGE.into()),
            "laravel" => (Language::php(), tree_sitter_php::LANGUAGE_PHP.into()),
            "nestjs" => (
                Language::typescript(),
                tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
            ),
            _ => unreachable!(),
        };
        let limits = Limits {
            nodes: largest.saturating_mul(8).clamp(65_536, 2_000_000) as u32,
            stack: 65_536,
            tokens: 1_000_000,
        };
        println!(
            "limits,{name},{},{},{}",
            limits.nodes, limits.stack, limits.tokens
        );
        let mut assembly = Parser::with_limits(language, limits);
        let mut ts = tree_sitter::Parser::new();
        ts.set_language(&reference)?;
        let diagnostics = env::var_os("ASAST_REFERENCE_DIAGNOSTICS").is_some();
        let (mut unreadable, mut invalid_utf8) = (0, 0);
        let (mut ac, mut tc) = ((0, 0_u64), (0, 0_u64));
        let mut shared = Vec::new();
        let mut shared_bytes = 0_u64;
        for input in &inputs {
            let path = quoted(&input.path.strip_prefix(&root)?.to_string_lossy());
            let source = match &input.source {
                Ok(source) => source,
                Err((status, error)) => {
                    unreadable += usize::from(*status == "unreadable");
                    invalid_utf8 += usize::from(*status == "invalid_utf8");
                    println!(
                        "file,{name},{path},{},{},,,,,",
                        input.bytes,
                        quoted(&format!("{status}: {error}"))
                    );
                    continue;
                }
            };
            let (status, errors, nodes, first, clean) = match assembly.parse(source) {
                Ok(tree) => (
                    "ok".to_owned(),
                    tree.statistics().errors.to_string(),
                    tree.nodes().len().to_string(),
                    tree.errors()
                        .map(|error| error.byte_range().start)
                        .min()
                        .map_or_else(String::new, |byte| byte.to_string()),
                    tree.statistics().errors == 0 && !tree.root().has_error(),
                ),
                Err(error) => (
                    format!("error: {error}"),
                    String::new(),
                    String::new(),
                    String::new(),
                    false,
                ),
            };
            let (root_error, ts_nodes, ts_clean) = match ts.parse(source, None) {
                Some(tree) => {
                    if diagnostics && clean && tree.root_node().has_error() {
                        let mut pending = vec![tree.root_node()];
                        let mut reported = 0;
                        while let Some(node) = pending.pop() {
                            if node.is_error() || node.is_missing() {
                                eprintln!(
                                    "reference_error,{name},{path},{:?},{:?}",
                                    node.byte_range(),
                                    node.kind()
                                );
                                reported += 1;
                                if reported == 8 {
                                    break;
                                }
                            }
                            for index in (0..node.child_count()).rev() {
                                let child = node.child(index).unwrap();
                                if child.has_error() || child.is_missing() {
                                    pending.push(child);
                                }
                            }
                        }
                    }
                    (
                        tree.root_node().has_error().to_string(),
                        tree.root_node().descendant_count().to_string(),
                        !tree.root_node().has_error(),
                    )
                }
                None => ("parse_failed".to_owned(), String::new(), false),
            };
            println!(
                "file,{name},{path},{},{},{errors},{nodes},{first},{root_error},{ts_nodes}",
                input.bytes,
                quoted(&status)
            );
            if clean {
                ac.0 += 1;
                ac.1 += input.bytes;
            }
            if ts_clean {
                tc.0 += 1;
                tc.1 += input.bytes;
            }
            if clean && ts_clean {
                shared.push(source.as_str());
                shared_bytes += input.bytes;
            }
        }
        println!(
            "coverage,{name},{},{total_bytes},{unreadable},{invalid_utf8},{},{},{},{},{},{shared_bytes}",
            inputs.len(),
            ac.0,
            ac.1,
            tc.0,
            tc.1,
            shared.len()
        );
        if shared.is_empty() {
            println!("no_timing,{name},no_shared_clean_files");
        } else if !coverage_only {
            compare(name, &shared, &mut assembly, &mut ts);
        }
    }
    Ok(())
}
