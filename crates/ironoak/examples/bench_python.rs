//! Persistent benchmark worker. Input/output and grammar setup stay outside timing.

use ironoak::{Language, Limits, Parser, PythonIndexer, Tree};
use ironoak_abi::{NONE, PY_ASYNC_FUNCTION, PY_CLASS, PY_FUNCTION};
use std::{
    collections::BTreeSet,
    fs,
    hint::black_box,
    io::{self, BufRead, Write},
    path::PathBuf,
    time::Instant,
};

struct Source {
    path: PathBuf,
    text: String,
    clean: bool,
}

fn definitions(tree: &Tree<'_>, language: Language<'_>) -> Vec<(u32, String, u32, u32)> {
    let mut output = Vec::new();
    for node in tree.nodes() {
        if !matches!(
            language.symbol_name(node.symbol),
            Some("function_definition" | "class_definition")
        ) {
            continue;
        }
        let mut child = node.first_child;
        while let Some(value) = tree.nodes().get(child as usize) {
            if language.symbol_name(value.symbol) == Some("identifier") {
                let name = String::from_utf8_lossy(
                    &tree.source().as_bytes()[value.start_byte as usize..value.end_byte as usize],
                );
                output.push((
                    node.symbol,
                    name.into_owned(),
                    node.start_byte,
                    node.end_byte,
                ));
                break;
            }
            child = value.next_sibling;
        }
    }
    output
}

fn pass(
    files: &[Source],
    parser: &mut Parser<'_>,
    language: Language<'_>,
    indexer: &mut PythonIndexer,
    mode: &str,
    group: &str,
) -> Result<(usize, usize, u64, u64), Box<dyn std::error::Error>> {
    let mut clean = 0;
    let mut recovered = 0;
    let mut errors = 0;
    let mut count = 0;
    for file in files
        .iter()
        .filter(|file| group == "all" || file.clean && !file.text.is_empty())
    {
        let source;
        let text = if matches!(mode, "index" | "index_fast") {
            source = fs::read_to_string(&file.path)?;
            source.as_str()
        } else {
            file.text.as_str()
        };
        if matches!(mode, "outline" | "index_fast") {
            let declarations = indexer.index(black_box(text))?;
            count += declarations.len() as u64;
            if mode == "index_fast" {
                let records: Vec<_> = declarations
                    .iter()
                    .map(|record| {
                        (
                            record.kind,
                            text[record.name_start as usize..record.name_end as usize].to_owned(),
                            record.start_line,
                            record.end_line,
                        )
                    })
                    .collect();
                black_box(records);
            }
            black_box(declarations);
            clean += 1;
            continue;
        }
        let tree = parser.parse(black_box(text))?;
        if tree.root().has_error() {
            recovered += 1;
        } else {
            clean += 1;
        }
        errors += tree.statistics().errors as u64;
        if mode == "index" {
            let records = definitions(&tree, language);
            count += records.len() as u64;
            black_box(records);
        } else {
            black_box(tree.root().id());
        }
        black_box(tree);
    }
    Ok((clean, recovered, errors, count))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() != 2 {
        return Err("usage: bench_python SOURCE_ROOT COVERAGE_TSV".into());
    }
    let root = PathBuf::from(&args[0]);
    let report = fs::read_to_string(&args[1])?;
    let mut files = Vec::new();
    let mut names = BTreeSet::new();
    let mut fingerprint = 0xcbf29ce484222325u64;
    for row in report.lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        if fields.len() != 4 || !names.insert(fields[0]) {
            return Err("invalid coverage manifest".into());
        }
        let path = root.join(fields[0]);
        let text = fs::read_to_string(&path)?;
        for byte in fields[0].bytes().chain([0]).chain(text.bytes()).chain([0]) {
            fingerprint = (fingerprint ^ byte as u64).wrapping_mul(0x100000001b3);
        }
        files.push(Source {
            path,
            text,
            clean: fields[1] == "clean",
        });
    }
    let largest = files
        .iter()
        .map(|f| f.text.len())
        .max()
        .ok_or("empty corpus")?;
    let capacity = u32::try_from((largest * 6).max(65_536))?;
    let language = Language::python();
    let mut parser = Parser::with_limits(
        language,
        Limits {
            nodes: capacity,
            tokens: capacity,
            stack: 65_536,
        },
    );
    let mut indexer = PythonIndexer::new();
    let shared: Vec<_> = files
        .iter()
        .filter(|f| f.clean && !f.text.is_empty())
        .collect();
    println!(
        "ready\t{}\t{}\t{}\t{}\t{fingerprint:016x}",
        files.len(),
        files.iter().map(|f| f.text.len()).sum::<usize>(),
        shared.len(),
        shared.iter().map(|f| f.text.len()).sum::<usize>()
    );
    io::stdout().flush()?;
    for line in io::stdin().lock().lines() {
        let line = line?;
        if line == "quit" {
            break;
        }
        if let Some(path) = line.strip_prefix("export ") {
            let mut output = io::BufWriter::new(fs::File::create(path)?);
            writeln!(
                output,
                "path\tkind\tname\tstart_byte\tend_byte\tstart_line\tend_line\tparent_start_byte"
            )?;
            let mut count = 0;
            for file in &files {
                let declarations = indexer.index(&file.text)?;
                let name = file
                    .path
                    .strip_prefix(&root)?
                    .to_str()
                    .ok_or("non-UTF8 source path")?;
                for record in declarations {
                    let kind = match record.kind {
                        PY_CLASS => "ClassDef",
                        PY_FUNCTION => "FunctionDef",
                        PY_ASYNC_FUNCTION => "AsyncFunctionDef",
                        _ => return Err("invalid declaration kind".into()),
                    };
                    let parent = if record.parent == NONE {
                        -1i64
                    } else {
                        declarations[record.parent as usize].start_byte as i64
                    };
                    writeln!(
                        output,
                        "{name}\t{kind}\t{}\t{}\t{}\t{}\t{}\t{parent}",
                        &file.text[record.name_start as usize..record.name_end as usize],
                        record.start_byte,
                        record.end_byte,
                        record.start_line,
                        record.end_line
                    )?;
                    count += 1;
                }
            }
            output.flush()?;
            println!("exported\t{count}");
            io::stdout().flush()?;
            continue;
        }
        let fields: Vec<_> = line.split_whitespace().collect();
        if fields.len() != 3
            || !matches!(fields[0], "parse" | "index" | "outline" | "index_fast")
            || !matches!(fields[1], "all" | "shared")
        {
            return Err("invalid benchmark request".into());
        }
        let iterations: usize = fields[2].parse()?;
        if !(1..=1000).contains(&iterations) {
            return Err("invalid iteration count".into());
        }
        let start = Instant::now();
        let mut result = (0, 0, 0, 0);
        for _ in 0..iterations {
            result = pass(
                &files,
                &mut parser,
                language,
                &mut indexer,
                fields[0],
                fields[1],
            )?;
            black_box(result);
        }
        let seconds = start.elapsed().as_secs_f64() / iterations as f64;
        println!(
            "result\t{seconds:.9}\t{}\t{}\t{}\t{}",
            result.0, result.1, result.2, result.3
        );
        io::stdout().flush()?;
    }
    Ok(())
}
