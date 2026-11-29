use ironoak::{
    Extension, Language, PY_ASYNC_FUNCTION, PY_CLASS, Parser, PrecompiledGrammar, PythonIndexer,
    Query,
};
use std::{
    io::{self, Read},
    process::ExitCode,
};

fn main() -> ExitCode {
    match run() {
        Ok(has_errors) => ExitCode::from(u8::from(has_errors)),
        Err(error) => {
            eprintln!("ironoak: {error}");
            ExitCode::from(2)
        }
    }
}

fn run() -> Result<bool, Box<dyn std::error::Error>> {
    let mut arguments = std::env::args().skip(1);
    let mut extension_path = None;
    let mut load_grammar_path = None;
    let mut save_grammar_path = None;
    let mut query_pattern = None;
    let mut language_name = None;
    let mut input_path = None;
    let mut statistics = false;
    let mut python_index = false;
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--help" | "-h" => {
                println!(
                    "Usage: ironoak [--language json|bash|python|rust|php|typescript|javascript|java|cpp|csharp|go|c|sql|html|toml|hcl | --grammar LIBRARY | --load-grammar FILE | --index-python] [--save-grammar FILE] [--query PATTERN] [--stats] [FILE|-]\n\
                    Parse JSON by default. Read UTF-8 from FILE or standard input.\n\
                    --index-python prints declaration TSV, not a full AST or syntax validation.\n\
                    --save-grammar writes a precompiled IRONOAK1 grammar image.\n\
                    --load-grammar loads a precompiled IRONOAK1/IRONOAK2 grammar image.\n\
                    --query runs a structural S-expression query and prints capture TSV.\n\
                    Grammar libraries are trusted native code.\n\
                    Exit status: 0 valid, 1 syntax errors, 2 runtime or input error."
                );
                return Ok(false);
            }
            "--grammar" => {
                extension_path = Some(
                    arguments
                        .next()
                        .ok_or("--grammar requires a library path")?,
                );
            }
            "--load-grammar" => {
                load_grammar_path = Some(
                    arguments
                        .next()
                        .ok_or("--load-grammar requires a file path")?,
                );
            }
            "--save-grammar" => {
                save_grammar_path = Some(
                    arguments
                        .next()
                        .ok_or("--save-grammar requires a file path")?,
                );
            }
            "--query" => {
                query_pattern = Some(
                    arguments
                        .next()
                        .ok_or("--query requires an S-expression pattern")?,
                );
            }
            "--stats" => statistics = true,
            "--index-python" => python_index = true,
            "--language" => {
                let name = arguments
                    .next()
                    .ok_or("--language requires json, bash, python, rust, php, typescript, go, c, sql, html, toml, or hcl")?;
                if Language::by_name(&name).is_none() {
                    return Err(format!("unknown language: {name}").into());
                }
                language_name = Some(name);
            }
            "-" => {
                if input_path.replace(argument).is_some() {
                    return Err("only one input file is supported".into());
                }
            }
            option if option.starts_with('-') => {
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
    if let Some(save_path) = &save_grammar_path {
        std::fs::write(save_path, language.to_bytes())?;
        if input_path.is_none() {
            return Ok(false);
        }
    }
    let query = query_pattern
        .as_deref()
        .map(|pat| Query::new(language, pat))
        .transpose()?;
    let mut source = String::new();
    if let Some(path) = input_path.filter(|p| p != "-") {
        source = std::fs::read_to_string(path)?;
    } else {
        io::stdin().read_to_string(&mut source)?;
    }
    if python_index {
        let mut indexer = PythonIndexer::new();
        let records = indexer.index(&source)?;
        println!("kind\tname\tstart_byte\tend_byte\tstart_line\tend_line\tparent");
        for record in records {
            let kind = match record.kind {
                PY_CLASS => "ClassDef",
                PY_ASYNC_FUNCTION => "AsyncFunctionDef",
                _ => "FunctionDef",
            };
            let parent = if record.parent == u32::MAX {
                -1
            } else {
                i64::from(record.parent)
            };
            println!(
                "{kind}\t{}\t{}\t{}\t{}\t{}\t{parent}",
                &source[record.name_start as usize..record.name_end as usize],
                record.start_byte,
                record.end_byte,
                record.start_line,
                record.end_line
            );
        }
        if statistics {
            eprintln!(
                "declarations={} bytes={} syntax_validation=false",
                records.len(),
                source.len()
            );
        }
        return Ok(false);
    }
    let tree = Parser::new(language).parse(&source)?;
    if let Some(query) = &query {
        println!("pattern\tcapture\tkind\tstart_byte\tend_byte\tstart_row\tstart_col\ttext");
        for m in tree.query(query) {
            for cap in m.captures {
                let range = cap.node.byte_range();
                let start_pos = cap.node.start_position();
                let snippet =
                    String::from_utf8_lossy(cap.node.text()).replace(['\t', '\n', '\r'], " ");
                println!(
                    "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                    m.pattern_index,
                    cap.name,
                    cap.node.kind(),
                    range.start,
                    range.end,
                    start_pos.row,
                    start_pos.column,
                    snippet
                );
            }
        }
    } else {
        println!("{}", tree.sexp());
    }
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
