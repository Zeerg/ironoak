use ironoak::{
    Extension, Language, Limits, PY_ASYNC_FUNCTION, PY_CLASS, PY_FUNCTION, Parser,
    PrecompiledGrammar, PythonIndexer, Query,
};
use std::{
    ffi::OsString,
    fs::File,
    io::{self, BufWriter, Read, Write},
    path::PathBuf,
    process::ExitCode,
};

const MAX_CLI_INPUT_BYTES: u64 = u32::MAX as u64;

fn main() -> ExitCode {
    match run() {
        Ok(has_errors) => ExitCode::from(u8::from(has_errors)),
        Err(error) => {
            if let Some(io_err) = error.downcast_ref::<io::Error>()
                && io_err.kind() == io::ErrorKind::BrokenPipe
            {
                return ExitCode::SUCCESS;
            }
            eprintln!("ironoak: {error}");
            ExitCode::from(2)
        }
    }
}

fn set_once<T>(
    slot: &mut Option<T>,
    value: T,
    flag: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    if slot.replace(value).is_some() {
        return Err(format!("duplicate option: {flag}").into());
    }
    Ok(())
}

fn read_bounded_utf8(mut reader: impl Read) -> Result<String, Box<dyn std::error::Error>> {
    let mut buf = Vec::new();
    let mut limited = reader.by_ref().take(MAX_CLI_INPUT_BYTES + 1);
    limited.read_to_end(&mut buf)?;
    if buf.len() as u64 > MAX_CLI_INPUT_BYTES {
        return Err("input exceeds the 32-bit byte-offset limit".into());
    }
    Ok(String::from_utf8(buf)?)
}

fn limits_for_source(len: usize) -> Limits {
    let default = Limits::default();
    if len <= 32_768 {
        return default;
    }
    Limits {
        nodes: len
            .saturating_mul(3)
            .clamp(default.nodes as usize, 16_777_216) as u32,
        stack: (len / 2).clamp(default.stack as usize, 1_048_576) as u32,
        tokens: len.clamp(default.tokens as usize, 8_388_608) as u32,
    }
}

fn run() -> Result<bool, Box<dyn std::error::Error>> {
    let mut arguments = std::env::args_os().skip(1);
    let mut extension_path: Option<PathBuf> = None;
    let mut load_grammar_path: Option<PathBuf> = None;
    let mut save_grammar_path: Option<PathBuf> = None;
    let mut query_pattern: Option<String> = None;
    let mut language_name: Option<String> = None;
    let mut input_path: Option<OsString> = None;
    let mut statistics = false;
    let mut python_index = false;
    let mut positional_only = false;

    let mut stdout = BufWriter::new(io::stdout().lock());

    while let Some(argument) = arguments.next() {
        if positional_only {
            if input_path.replace(argument).is_some() {
                return Err("only one input file is supported".into());
            }
            continue;
        }
        match argument.to_str() {
            Some("--") => positional_only = true,
            Some("--help" | "-h") => {
                writeln!(
                    stdout,
                    "Usage: ironoak [--language {} | --grammar LIBRARY | --load-grammar FILE | --index-python] [--save-grammar FILE] [--query PATTERN] [--stats] [--] [FILE|-]\n\
                    Parse JSON by default. Read UTF-8 from FILE or standard input.\n\
                    --index-python prints declaration TSV, not a full AST or syntax validation.\n\
                    --save-grammar writes a precompiled IRONOAK1 grammar image.\n\
                    --load-grammar loads a precompiled IRONOAK1/IRONOAK2 grammar image.\n\
                    --query runs a structural S-expression query and prints capture TSV.\n\
                    Grammar libraries are trusted native code.\n\
                    Exit status: 0 valid, 1 syntax errors, 2 runtime or input error.",
                    Language::ALL_NAMES.join("|")
                )?;
                stdout.flush()?;
                return Ok(false);
            }
            Some("--grammar") => {
                let path = arguments
                    .next()
                    .ok_or("--grammar requires a library path")?;
                set_once(&mut extension_path, PathBuf::from(path), "--grammar")?;
            }
            Some("--load-grammar") => {
                let path = arguments
                    .next()
                    .ok_or("--load-grammar requires a file path")?;
                set_once(
                    &mut load_grammar_path,
                    PathBuf::from(path),
                    "--load-grammar",
                )?;
            }
            Some("--save-grammar") => {
                let path = arguments
                    .next()
                    .ok_or("--save-grammar requires a file path")?;
                set_once(
                    &mut save_grammar_path,
                    PathBuf::from(path),
                    "--save-grammar",
                )?;
            }
            Some("--query") => {
                let raw = arguments
                    .next()
                    .ok_or("--query requires an S-expression pattern")?;
                let pat = raw
                    .into_string()
                    .map_err(|_| "--query pattern must be valid UTF-8")?;
                set_once(&mut query_pattern, pat, "--query")?;
            }
            Some("--stats") => statistics = true,
            Some("--index-python") => python_index = true,
            Some("--language") => {
                let raw = arguments.next().ok_or_else(|| {
                    format!(
                        "--language requires one of: {}",
                        Language::ALL_NAMES.join(", ")
                    )
                })?;
                let name = raw
                    .into_string()
                    .map_err(|_| "--language name must be valid UTF-8")?;
                if Language::by_name(&name).is_none() {
                    return Err(format!("unknown language: {name}").into());
                }
                set_once(&mut language_name, name, "--language")?;
            }
            Some("-") => {
                if input_path.replace(argument).is_some() {
                    return Err("only one input file is supported".into());
                }
            }
            Some(option) if option.starts_with('-') => {
                return Err(format!("unknown option: {option}").into());
            }
            _ => {
                if input_path.replace(argument).is_some() {
                    return Err("only one input file is supported".into());
                }
            }
        }
    }

    let selectors = usize::from(extension_path.is_some())
        + usize::from(language_name.is_some())
        + usize::from(load_grammar_path.is_some());
    if selectors > 1 {
        return Err("--language, --grammar, and --load-grammar cannot be used together".into());
    }
    if python_index && (selectors > 0 || save_grammar_path.is_some() || query_pattern.is_some()) {
        return Err("--index-python cannot be combined with grammar or query options".into());
    }
    // The command line explicitly selects a trusted native extension or precompiled image.
    let extension = extension_path
        .map(|path| unsafe { Extension::load(path) })
        .transpose()?;
    let precompiled = load_grammar_path
        .map(PrecompiledGrammar::load)
        .transpose()?;
    let language = match (&extension, &precompiled) {
        (Some(extension), _) => extension.language(),
        (_, Some(precompiled)) => precompiled.language(),
        (None, None) => language_name
            .as_deref()
            .and_then(Language::by_name)
            .unwrap_or_else(Language::json),
    };
    let query = query_pattern
        .as_deref()
        .map(|pat| Query::new(language, pat))
        .transpose()?;
    if let Some(save_path) = &save_grammar_path {
        std::fs::write(save_path, language.to_bytes())?;
        if input_path.is_none() && query.is_none() {
            return Ok(false);
        }
    }
    let source = if let Some(path) = input_path.filter(|p| p != "-") {
        let file = File::open(&path)?;
        if file.metadata()?.len() > MAX_CLI_INPUT_BYTES {
            return Err("input exceeds the 32-bit byte-offset limit".into());
        }
        read_bounded_utf8(file)?
    } else {
        read_bounded_utf8(io::stdin().lock())?
    };

    if python_index {
        let mut indexer = PythonIndexer::new();
        let records = indexer.index(&source)?;
        writeln!(
            stdout,
            "kind\tname\tstart_byte\tend_byte\tstart_line\tend_line\tparent"
        )?;
        for record in records {
            let kind = match record.kind {
                PY_CLASS => "ClassDef",
                PY_ASYNC_FUNCTION => "AsyncFunctionDef",
                PY_FUNCTION => "FunctionDef",
                other => {
                    return Err(format!("unknown Python declaration kind: {other}").into());
                }
            };
            let name = source
                .get(record.name_start as usize..record.name_end as usize)
                .ok_or("Python indexer returned an out-of-bounds declaration name span")?;
            let parent = if record.parent == u32::MAX {
                -1
            } else {
                i64::from(record.parent)
            };
            writeln!(
                stdout,
                "{kind}\t{name}\t{}\t{}\t{}\t{}\t{parent}",
                record.start_byte, record.end_byte, record.start_line, record.end_line
            )?;
        }
        stdout.flush()?;
        if statistics {
            eprintln!(
                "declarations={} bytes={} syntax_validation=false",
                records.len(),
                source.len()
            );
        }
        return Ok(false);
    }

    let tree = Parser::with_limits(language, limits_for_source(source.len())).parse(&source)?;
    if let Some(query) = &query {
        writeln!(
            stdout,
            "pattern\tcapture\tkind\tstart_byte\tend_byte\tstart_row\tstart_col\ttext"
        )?;
        for m in tree.query(query) {
            for cap in m.captures {
                let range = cap.node.byte_range();
                let start_pos = cap.node.start_position();
                let snippet =
                    String::from_utf8_lossy(cap.node.text()).replace(['\t', '\n', '\r'], " ");
                writeln!(
                    stdout,
                    "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                    m.pattern_index,
                    cap.name,
                    cap.node.kind(),
                    range.start,
                    range.end,
                    start_pos.row,
                    start_pos.column,
                    snippet
                )?;
            }
        }
    } else {
        writeln!(stdout, "{}", tree.sexp())?;
    }
    stdout.flush()?;
    if statistics {
        let stats = tree.statistics();
        eprintln!(
            "nodes={} errors={} lexed_bytes={} reused_tokens={}",
            tree.nodes().len(),
            stats.errors,
            stats.lexed_bytes,
            stats.reused_tokens
        );
    }
    for error in tree.errors() {
        let pos = error.start_position();
        eprintln!(
            "syntax error at bytes {}..{} (row {}, col {})",
            error.byte_range().start,
            error.byte_range().end,
            pos.row,
            pos.column
        );
    }
    Ok(tree.root().has_error())
}
