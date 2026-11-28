//! Parse every `.py` file under a directory with the Python grammar and report coverage.
//! Usage: pycorpus <dir> [--verbose]. Files are read, never executed.
use ironoak::{Language, Limits, Parser};
use std::{
    env, fs, io,
    path::{Path, PathBuf},
    time::Instant,
};

fn walk(path: &Path, out: &mut Vec<PathBuf>) -> io::Result<()> {
    let meta = fs::symlink_metadata(path)?;
    if meta.file_type().is_symlink() {
        return Ok(());
    }
    if meta.is_dir() {
        for entry in fs::read_dir(path)? {
            walk(&entry?.path(), out)?;
        }
    } else if path.extension().is_some_and(|e| e == "py") {
        out.push(path.to_owned());
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let root = PathBuf::from(args.next().ok_or("usage: pycorpus <dir> [--verbose]")?);
    let verbose = args.next().as_deref() == Some("--verbose");
    let mut paths = Vec::new();
    walk(&root, &mut paths)?;
    paths.sort();
    let (mut total, mut clean, mut bytes, mut clean_bytes, mut skipped) = (0, 0, 0u64, 0u64, 0);
    let mut failures: Vec<(PathBuf, String)> = Vec::new();
    let mut parser = Parser::with_limits(
        Language::python(),
        Limits {
            nodes: 4_000_000,
            stack: 65_536,
            tokens: 2_000_000,
        },
    );
    let start = Instant::now();
    let mut parse_time = 0.0;
    for path in &paths {
        let Ok(source) = fs::read_to_string(path) else {
            skipped += 1;
            continue;
        };
        total += 1;
        bytes += source.len() as u64;
        let t = Instant::now();
        let result = parser.parse(&source);
        parse_time += t.elapsed().as_secs_f64();
        match result {
            Ok(tree) if !tree.root().has_error() => {
                clean += 1;
                clean_bytes += source.len() as u64;
            }
            Ok(tree) => {
                let err = tree.errors().next().map(|e| e.start_position());
                let (line, snippet) = err.map_or((0, String::new()), |p| {
                    let l = source.lines().nth(p.row).unwrap_or("").trim().to_owned();
                    (p.row + 1, l)
                });
                failures.push((path.clone(), format!("{line}: {snippet}")));
            }
            Err(e) => failures.push((path.clone(), format!("error: {e}"))),
        }
    }
    println!(
        "files={total} clean={clean} ({:.1}%) bytes={bytes} clean_bytes={clean_bytes} ({:.1}%) skipped_non_utf8={skipped}",
        100.0 * clean as f64 / total.max(1) as f64,
        100.0 * clean_bytes as f64 / bytes.max(1) as f64
    );
    println!(
        "parse_time={:.3}s ({:.1} MiB/s) wall={:.3}s",
        parse_time,
        bytes as f64 / parse_time.max(1e-9) / 1_048_576.0,
        start.elapsed().as_secs_f64()
    );
    for (path, why) in failures.iter().take(if verbose { usize::MAX } else { 25 }) {
        println!(
            "FAIL {} -> {why}",
            path.strip_prefix(&root).unwrap_or(path).display()
        );
    }
    Ok(())
}
