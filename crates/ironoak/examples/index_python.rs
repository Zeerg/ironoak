//! Export assembly trees and diagnostics for every Python source file in a directory.

use ironoak::{Language, Limits, Parser};
use std::{
    fs,
    io::{BufWriter, Write},
    path::{Path, PathBuf},
};

fn sources(path: &Path, output: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        if kind.is_dir() {
            sources(&entry.path(), output)?;
        } else if kind.is_file() && entry.path().extension().is_some_and(|s| s == "py") {
            output.push(entry.path());
        }
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() != 2 {
        return Err("usage: index_python SOURCE_ROOT OUTPUT_DIRECTORY".into());
    }
    let source_root = Path::new(&args[0]);
    let output = Path::new(&args[1]);
    fs::create_dir_all(output.join("ironoak-trees"))?;
    let mut files = Vec::new();
    sources(source_root, &mut files)?;
    files.sort();
    let mut coverage = BufWriter::new(fs::File::create(output.join("ironoak-coverage.tsv"))?);
    writeln!(coverage, "path\tstatus\terrors\tnodes")?;
    let language = Language::python();
    let mut clean = 0;
    let mut recovered = 0;
    let mut failed = 0;
    for path in &files {
        let relative = path.strip_prefix(source_root)?;
        let name = relative.to_str().ok_or("source path is not UTF-8")?;
        let source = fs::read_to_string(path)?;
        let capacity = u32::try_from(source.len().saturating_mul(6).max(65_536))?;
        let mut parser = Parser::with_limits(
            language,
            Limits {
                nodes: capacity,
                tokens: capacity,
                stack: 65_536,
            },
        );
        match parser.parse(&source) {
            Ok(tree) => {
                let status = if tree.root().has_error() {
                    recovered += 1;
                    "recovered"
                } else {
                    clean += 1;
                    "clean"
                };
                writeln!(
                    coverage,
                    "{name}\t{status}\t{}\t{}",
                    tree.statistics().errors,
                    tree.nodes().len()
                )?;
                let destination = output
                    .join("ironoak-trees")
                    .join(relative)
                    .with_extension("py.json");
                fs::create_dir_all(destination.parent().unwrap())?;
                let mut writer = BufWriter::new(fs::File::create(destination)?);
                write!(
                    writer,
                    "{{\"root\":{},\"errors\":{},\"nodes\":[",
                    tree.root().id(),
                    tree.statistics().errors
                )?;
                for (index, node) in tree.nodes().iter().enumerate() {
                    if index != 0 {
                        write!(writer, ",")?;
                    }
                    write!(
                        writer,
                        "[{}, {}, {}, {}, {}, {}, {}, {}]",
                        node.symbol,
                        node.flags,
                        node.start_byte,
                        node.end_byte,
                        node.first_child,
                        node.last_child,
                        node.next_sibling,
                        node.parent
                    )?;
                }
                write!(writer, "]}}")?;
            }
            Err(error) => {
                failed += 1;
                writeln!(coverage, "{name}\tfailed\t0\t0")?;
                eprintln!("{name}: {error}");
            }
        }
    }
    coverage.flush()?;
    let mut symbols = BufWriter::new(fs::File::create(output.join("ironoak-symbols.tsv"))?);
    writeln!(symbols, "id\tname")?;
    let mut id = 0;
    while let Some(name) = language.symbol_name(id) {
        writeln!(symbols, "{id}\t{name}")?;
        id += 1;
    }
    eprintln!(
        "files={} clean={clean} recovered={recovered} failed={failed}",
        files.len()
    );
    Ok(())
}
