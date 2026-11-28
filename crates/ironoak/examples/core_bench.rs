//! Compare complete parser outputs and timings with the frozen assembly baseline.

use ironoak::Language;
use ironoak::{Limits, Parser};
use ironoak_abi::{Context, Grammar, ModeGrammar, NONE, Node, OK, StackEntry, Token};
use std::{
    ffi::{CStr, CString, c_char, c_int, c_void},
    fs,
    hint::black_box,
    path::{Path, PathBuf},
    time::Instant,
};

#[cfg_attr(target_os = "linux", link(name = "dl"))]
unsafe extern "C" {
    fn dlopen(path: *const c_char, flags: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, name: *const c_char) -> *mut c_void;
    fn dlclose(handle: *mut c_void) -> c_int;
    fn dlerror() -> *const c_char;
}
type Parse = unsafe extern "C" fn(*mut Context) -> u32;

#[cfg(target_os = "macos")]
unsafe extern "C" {
    fn pthread_set_qos_class_self_np(class: u32, priority: c_int) -> c_int;
}

struct Baseline {
    handle: *mut c_void,
    parse: Parse,
}
impl Baseline {
    fn load(path: &str) -> Self {
        let path = CString::new(path).unwrap();
        let handle = unsafe { dlopen(path.as_ptr(), 2) };
        if handle.is_null() {
            panic!("baseline load: {:?}", unsafe { CStr::from_ptr(dlerror()) });
        }
        let symbol = unsafe { dlsym(handle, c"ironoak_parse".as_ptr()) };
        assert!(!symbol.is_null(), "baseline parser export missing");
        Self {
            handle,
            parse: unsafe { std::mem::transmute::<*mut c_void, Parse>(symbol) },
        }
    }
}
impl Drop for Baseline {
    fn drop(&mut self) {
        unsafe { dlclose(self.handle) };
    }
}

struct Arena {
    nodes: Vec<Node>,
    stack: Vec<StackEntry>,
    tokens: Vec<Token>,
}
impl Arena {
    fn new(bytes: usize) -> Self {
        Self {
            nodes: vec![Node::default(); (bytes * 6).max(65536)],
            stack: vec![StackEntry::default(); 65536],
            tokens: vec![Token::default(); bytes.max(65536)],
        }
    }
    fn parse_status(&mut self, grammar: &Grammar, source: &str, entry: Parse) -> Context {
        self.parse_cached(grammar, source, entry, 0)
    }
    fn parse_cached(
        &mut self,
        grammar: &Grammar,
        source: &str,
        entry: Parse,
        token_count: u32,
    ) -> Context {
        let mut context = Context {
            grammar,
            source: source.as_ptr(),
            source_len: source.len() as u64,
            nodes: self.nodes.as_mut_ptr(),
            node_capacity: self.nodes.len() as u32,
            node_count: 0,
            stack: self.stack.as_mut_ptr(),
            stack_capacity: self.stack.len() as u32,
            stack_len: 0,
            tokens: self.tokens.as_mut_ptr(),
            token_capacity: self.tokens.len() as u32,
            token_count,
            root: NONE,
            error_count: 0,
            status: OK,
            lexed_bytes: 0,
            reused_tokens: 0,
            last_error_byte: NONE,
        };
        let result = unsafe { entry(&mut context) };
        assert_eq!(result, context.status, "runtime status differs from return");
        context
    }
    fn parse(&mut self, grammar: &Grammar, source: &str, entry: Parse) -> Context {
        let context = self.parse_status(grammar, source, entry);
        assert_eq!(context.status, OK, "runtime failed");
        context
    }
    fn run(&mut self, grammar: &Grammar, source: &str, entry: Parse, owned: bool) {
        let context = self.parse(grammar, black_box(source), entry);
        if owned {
            // Match full parse API copies: saved source, owned tree source, owned node arena.
            black_box((
                source.to_owned(),
                source.to_owned(),
                self.nodes[..context.node_count as usize].to_vec(),
            ));
        }
        black_box((context.root, context.node_count, context.error_count));
    }
}

fn check(grammar: &Grammar, source: &str, old: Parse, a: &mut Arena, b: &mut Arena) -> Context {
    let mode_grammar = grammar.abi_version == ironoak_abi::MODE_ABI_VERSION;
    let (left, right) = if mode_grammar {
        let descriptor = unsafe { &*(std::ptr::from_ref(grammar).cast::<ModeGrammar>()) };
        let expected = mode_tokens(descriptor, source.as_bytes());
        assert!(expected.len() <= a.tokens.len());
        a.tokens[..expected.len()].copy_from_slice(&expected);
        let mut flat = unsafe { std::ptr::read(grammar) };
        flat.abi_version = ironoak_abi::ABI_VERSION;
        let left = a.parse_cached(&flat, source, old, expected.len() as u32);
        let right = b.parse_status(grammar, source, ironoak_abi::ironoak_parse_modes);
        assert_eq!(
            b.tokens[..right.token_count as usize],
            expected,
            "mode lexer oracle differs"
        );
        assert_eq!(
            left.lexed_bytes, 0,
            "frozen parser must use only oracle tokens"
        );
        assert_eq!(right.reused_tokens, 0);
        (left, right)
    } else {
        (
            a.parse_status(grammar, source, old),
            b.parse_status(grammar, source, ironoak_abi::ironoak_parse),
        )
    };
    assert_eq!(
        (
            left.root,
            left.node_count,
            left.token_count,
            left.error_count,
            if mode_grammar { 0 } else { left.lexed_bytes },
            if mode_grammar { 0 } else { left.reused_tokens },
            left.last_error_byte,
            left.stack_len,
            left.status
        ),
        (
            right.root,
            right.node_count,
            right.token_count,
            right.error_count,
            if mode_grammar { 0 } else { right.lexed_bytes },
            if mode_grammar { 0 } else { right.reused_tokens },
            right.last_error_byte,
            right.stack_len,
            right.status
        ),
        "runtime metadata differs"
    );
    assert_eq!(
        a.nodes[..left.node_count as usize],
        b.nodes[..right.node_count as usize],
        "full tree differs"
    );
    assert_eq!(
        a.tokens[..left.token_count as usize],
        b.tokens[..right.token_count as usize],
        "token cache differs"
    );
    if right.status == OK {
        let nodes = &b.nodes[..right.node_count as usize];
        let root = &nodes[right.root as usize];
        assert_eq!((root.start_byte, root.end_byte), (0, source.len() as u32));
        assert_eq!(root.parent, NONE);
        let mut visited = vec![false; nodes.len()];
        let mut pending = vec![right.root];
        while let Some(id) = pending.pop() {
            assert!(!visited[id as usize], "duplicate or cyclic node {id}");
            visited[id as usize] = true;
            let node = &nodes[id as usize];
            assert!(node.symbol < grammar.symbol_count);
            assert!(node.start_byte <= node.end_byte && node.end_byte as usize <= source.len());
            let mut child_id = node.first_child;
            let mut last = NONE;
            let mut end = node.start_byte;
            let mut remaining = nodes.len();
            while child_id != NONE {
                assert!(remaining > 0, "cyclic siblings under node {id}");
                remaining -= 1;
                let child = &nodes[child_id as usize];
                assert_eq!(child.parent, id);
                assert!(
                    child.start_byte >= end,
                    "overlapping children under node {id}"
                );
                assert!(child.end_byte <= node.end_byte);
                if child.flags & (ironoak_abi::NODE_ERROR | ironoak_abi::NODE_HAS_ERROR) != 0 {
                    assert_ne!(node.flags & ironoak_abi::NODE_HAS_ERROR, 0);
                }
                end = child.end_byte;
                pending.push(child_id);
                last = child_id;
                child_id = child.next_sibling;
            }
            assert_eq!(node.last_child, last);
        }
        assert!(visited.iter().all(|seen| *seen), "unreachable arena node");
    }
    right
}

// This byte-at-a-time oracle does not execute the assembly lexer's scan paths.
fn mode_tokens(grammar: &ModeGrammar, source: &[u8]) -> Vec<Token> {
    let common = &grammar.common;
    let transitions = unsafe {
        std::slice::from_raw_parts(
            common.lex_transitions,
            common.lexer_state_count as usize * 256,
        )
    };
    let accepts = unsafe {
        std::slice::from_raw_parts(common.lex_accepts, common.lexer_state_count as usize)
    };
    let starts = unsafe {
        std::slice::from_raw_parts(grammar.mode_start_states, grammar.mode_count as usize)
    };
    let actions = unsafe {
        std::slice::from_raw_parts(
            grammar.mode_actions,
            grammar.mode_count as usize * common.terminal_count as usize,
        )
    };
    #[derive(Default)]
    struct Frame {
        mode: usize,
        depth: u32,
        delimiter: Option<(usize, usize, u32, bool)>,
        body_start: usize,
    }
    let mut frames = vec![Frame::default()];
    let mut result = Vec::new();
    let mut position = 0;
    while position < source.len() {
        let mode = frames.last().unwrap().mode;
        let mut state = starts[mode] as usize;
        let mut cursor = position;
        let mut accepted = None;
        let mut high_water = position;
        if let Some((start, end, target, true)) = frames.last().unwrap().delimiter
            && (position == 0 || source[position - 1] == b'\n')
        {
            let mut indent = None;
            let mut mixed_indent = false;
            if target & ironoak_abi::CAPTURE_VALIDATE_INDENT != 0 {
                while cursor < source.len() {
                    high_water = cursor + 1;
                    let byte = source[cursor];
                    if !matches!(byte, b' ' | b'\t') {
                        break;
                    }
                    mixed_indent |= indent.is_some_and(|previous| previous != byte);
                    indent = Some(byte);
                    cursor += 1;
                }
            } else if target & (1 << 25) != 0 {
                while cursor < source.len() {
                    high_water = cursor + 1;
                    if source[cursor] != b'\t' {
                        break;
                    }
                    cursor += 1;
                }
            }
            let indent_end = cursor;
            let mut matches = true;
            for &byte in &source[start..end] {
                if cursor == source.len() {
                    matches = false;
                    break;
                }
                high_water = cursor + 1;
                let actual = source[cursor];
                cursor += 1;
                if byte != actual {
                    matches = false;
                    break;
                }
            }
            if matches {
                let end = cursor;
                if cursor < source.len() {
                    high_water = cursor + 1;
                    let byte = source[cursor];
                    matches = if target & ironoak_abi::CAPTURE_IDENTIFIER_BOUNDARY != 0 {
                        !byte.is_ascii_alphanumeric() && byte != b'_' && byte < 128
                    } else {
                        byte == b'\n'
                    };
                }
                if matches {
                    let mut valid_indent = !mixed_indent;
                    if let Some(indent) = indent {
                        let width = indent_end - position;
                        let mut body = frames.last().unwrap().body_start;
                        while valid_indent && body < position {
                            let mut count = 0;
                            while count < width && body < position && source[body] == indent {
                                count += 1;
                                body += 1;
                            }
                            if count < width {
                                if source[body] == b'\r' && source.get(body + 1) == Some(&b'\n') {
                                    body += 1;
                                }
                                valid_indent = source[body] == b'\n';
                            }
                            while body < position && source[body] != b'\n' {
                                body += 1;
                            }
                            body += usize::from(body < position);
                        }
                    }
                    accepted = Some((
                        if valid_indent {
                            (target >> 8) & 0xffff
                        } else {
                            ironoak_abi::ERROR
                        },
                        end,
                    ));
                }
            }
        }
        cursor = position;
        if accepted.is_none() {
            while cursor < source.len() {
                let next = transitions[state * 256 + source[cursor] as usize];
                cursor += 1;
                if next == NONE {
                    break;
                }
                state = next as usize;
                if accepts[state] != NONE {
                    accepted = Some((accepts[state], cursor));
                }
            }
        }
        let (symbol, mut end) = accepted.unwrap_or((ironoak_abi::ERROR, position + 1));
        let action = actions[mode * common.terminal_count as usize + symbol as usize];
        let prefix = (action.operation >> ironoak_abi::MODE_PREFIX_SHIFT) as usize;
        if prefix != 0 {
            assert!(prefix <= end - position);
            end = position + prefix;
        }
        result.push(Token {
            symbol,
            start_byte: position as u32,
            end_byte: end as u32,
            lookahead_end: cursor.max(high_water) as u32,
        });
        match action.operation & ironoak_abi::MODE_OPERATION_MASK {
            ironoak_abi::MODE_STAY => {}
            ironoak_abi::MODE_PUSH => {
                assert!(
                    frames.len() < ironoak_abi::MAX_MODE_DEPTH as usize,
                    "mode oracle stack limit"
                );
                frames.push(Frame {
                    mode: action.target as usize,
                    ..Frame::default()
                });
            }
            ironoak_abi::MODE_SWITCH => frames.last_mut().unwrap().mode = action.target as usize,
            ironoak_abi::MODE_ENTER => {
                assert!(frames.len() < ironoak_abi::MAX_MODE_DEPTH as usize);
                frames.last_mut().unwrap().mode = (action.target >> 16) as usize;
                frames.push(Frame {
                    mode: (action.target & 0xffff) as usize,
                    ..Frame::default()
                });
            }
            ironoak_abi::MODE_POP => {
                assert!(frames.len() > 1);
                frames.pop();
            }
            ironoak_abi::MODE_CAPTURE => {
                assert!(frames.len() > 1);
                frames.pop();
                let parent = frames.last_mut().unwrap();
                assert!(parent.delimiter.is_none());
                let trim = usize::from(action.target & (1 << 24) != 0);
                assert!(position + trim < end - trim);
                parent.delimiter = Some((position + trim, end - trim, action.target, false));
            }
            ironoak_abi::MODE_BEGIN => {
                let body_start = end;
                if action.target != 0 {
                    frames.last_mut().unwrap().mode = (action.target - 1) as usize;
                }
                if let Some((start, end, target, false)) = frames.last().unwrap().delimiter {
                    assert!(frames.len() < ironoak_abi::MAX_MODE_DEPTH as usize);
                    frames.last_mut().unwrap().delimiter = None;
                    frames.push(Frame {
                        mode: (target & 255) as usize,
                        depth: 0,
                        delimiter: Some((start, end, target, true)),
                        body_start,
                    });
                }
            }
            ironoak_abi::MODE_OPEN => frames.last_mut().unwrap().depth += 1,
            ironoak_abi::MODE_CLOSE => {
                if frames.last().unwrap().depth != 0 {
                    frames.last_mut().unwrap().depth -= 1;
                } else if frames.len() > 1 {
                    frames.pop();
                }
            }
            _ => panic!("invalid mode action"),
        }
        position = end;
    }
    result
}

fn elapsed(iterations: usize, mut operation: impl FnMut()) -> f64 {
    let start = Instant::now();
    for _ in 0..iterations {
        operation();
    }
    start.elapsed().as_secs_f64() / iterations as f64
}

fn compare(label: &str, grammar: &Grammar, source: &str, old: Parse, owned: bool, samples: usize) {
    if grammar.abi_version == ironoak_abi::MODE_ABI_VERSION {
        println!("timing_unavailable,{label},ABI2_has_no_frozen_lexer_baseline");
        return;
    }
    let mut a = Arena::new(source.len());
    let mut b = Arena::new(source.len());
    let result = check(grammar, source, old, &mut a, &mut b);
    assert_eq!(result.status, OK, "benchmark runtime failed: {label}");
    assert_eq!(
        result.error_count, 0,
        "benchmark fixture has recovery: {label}"
    );
    let mode = if owned { "owned" } else { "core" };
    println!(
        "input,{label},{mode},{},{},{},{}",
        source.len(),
        result.node_count,
        result.token_count,
        result.lexed_bytes
    );
    for _ in 0..3 {
        a.run(grammar, source, old, owned);
        b.run(grammar, source, ironoak_abi::ironoak_parse, owned);
    }
    let warm = elapsed(3, || a.run(grammar, source, old, owned)).max(elapsed(3, || {
        b.run(grammar, source, ironoak_abi::ironoak_parse, owned)
    }));
    let iterations = (0.08 / warm).ceil().clamp(3., 10000.) as usize;
    let mut before = Vec::new();
    let mut after = Vec::new();
    for sample in 0..samples {
        let (x, y) = if sample % 2 == 0 {
            (
                elapsed(iterations, || a.run(grammar, source, old, owned)),
                elapsed(iterations, || {
                    b.run(grammar, source, ironoak_abi::ironoak_parse, owned)
                }),
            )
        } else {
            let y = elapsed(iterations, || {
                b.run(grammar, source, ironoak_abi::ironoak_parse, owned)
            });
            (
                elapsed(iterations, || a.run(grammar, source, old, owned)),
                y,
            )
        };
        println!(
            "sample,{label},{mode},{sample},{iterations},{:.3},{:.3}",
            x * 1e6,
            y * 1e6
        );
        before.push(x);
        after.push(y);
    }
    before.sort_by(f64::total_cmp);
    after.sort_by(f64::total_cmp);
    let x = before[samples / 2];
    let y = after[samples / 2];
    println!(
        "summary,{label},{mode},{},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3}",
        source.len(),
        x * 1e6,
        y * 1e6,
        x / y,
        before[0] * 1e6,
        before[samples - 1] * 1e6,
        after[0] * 1e6,
        after[samples - 1] * 1e6
    );
}

fn api_latency(label: &str, language: Language<'_>, source: &str, samples: usize) {
    let mut parser = Parser::with_limits(
        language,
        Limits {
            nodes: (source.len() * 6).max(65536) as u32,
            stack: 65536,
            tokens: source.len().max(65536) as u32,
        },
    );
    let mut operation = || {
        let tree = parser.parse(black_box(source)).unwrap();
        assert_eq!(tree.statistics().errors, 0);
        black_box(tree);
    };
    let warm = elapsed(3, &mut operation);
    let iterations = (0.08 / warm).ceil().clamp(3., 10000.) as usize;
    let mut times = (0..samples)
        .map(|_| elapsed(iterations, &mut operation))
        .collect::<Vec<_>>();
    times.sort_by(f64::total_cmp);
    println!(
        "api,{label},{},{:.3},{:.3},{:.3}",
        source.len(),
        times[samples / 2] * 1e6,
        times[0] * 1e6,
        times[samples - 1] * 1e6
    );
}

fn source_files(root: &Path, extensions: &[&str], files: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(root).unwrap() {
        let entry = entry.unwrap();
        let kind = entry.file_type().unwrap();
        if kind.is_dir() && entry.file_name() != ".git" {
            source_files(&entry.path(), extensions, files);
        } else if kind.is_file()
            && entry
                .path()
                .extension()
                .and_then(|s| s.to_str())
                .is_some_and(|s| extensions.contains(&s))
        {
            files.push(entry.path());
        }
    }
}

fn frameworks(baseline: Parse, samples: usize) {
    println!("# framework_input,name,files,bytes,largest_bytes,fnv1a64,unreadable,invalid_utf8");
    println!(
        "# framework_file,name,path,bytes,status,errors,nodes,tokens,first_error_byte,parity_check_us"
    );
    println!(
        "# framework_coverage,name,files,bytes,clean_files,clean_bytes,errors,nodes,runtime_failures,unreadable,invalid_utf8"
    );
    println!("# framework_sample,name,mode,index,iterations,baseline_us,current_us");
    println!(
        "# framework_summary,name,mode,files,bytes,baseline_median_us,current_median_us,speedup,baseline_min_us,baseline_max_us,current_min_us,current_max_us"
    );
    for (name, root, extensions) in [
        ("axum", "artifacts/framework-axum", &["rs"][..]),
        (
            "bash-it",
            "artifacts/framework-bash-it",
            &["sh", "bash"][..],
        ),
        ("laravel", "artifacts/framework-laravel", &["php"][..]),
        ("nestjs", "artifacts/framework-nest", &["ts"][..]),
    ] {
        if std::env::var("IRONOAK_BENCH_FRAMEWORK").is_ok_and(|only| only != name) {
            continue;
        }
        let grammar = match name {
            "axum" => ironoak_rust::grammar(),
            "bash-it" => ironoak_bash::grammar(),
            "laravel" => ironoak_php::grammar(),
            "nestjs" => ironoak_typescript::grammar(),
            _ => unreachable!(),
        };
        let mode_grammar = grammar.abi_version == ironoak_abi::MODE_ABI_VERSION;
        assert!(
            !mode_grammar || samples == 0,
            "ABI2 mode grammars cannot use the ABI1 timing baseline"
        );
        println!(
            "framework_validation,{name},{}",
            if mode_grammar {
                "mode_lexer_oracle_and_frozen_parser"
            } else {
                "frozen_runtime_full_array_parity"
            }
        );
        let mut paths = Vec::new();
        source_files(Path::new(root), extensions, &mut paths);
        paths.sort();
        let mut inputs = Vec::new();
        let mut unreadable = 0;
        let mut invalid_utf8 = 0;
        let mut total_bytes = 0;
        let mut fingerprint = 0xcbf29ce484222325_u64;
        for path in &paths {
            let bytes = match fs::read(path) {
                Ok(bytes) => bytes,
                Err(error) => {
                    eprintln!("unreadable,{name},{}: {error}", path.display());
                    unreadable += 1;
                    continue;
                }
            };
            total_bytes += bytes.len();
            let relative = path.strip_prefix(root).unwrap().to_str().unwrap();
            for &byte in relative.as_bytes().iter().chain([0].iter()).chain(&bytes) {
                fingerprint = (fingerprint ^ u64::from(byte)).wrapping_mul(0x100000001b3);
            }
            match String::from_utf8(bytes) {
                Ok(source) => inputs.push((relative.to_owned(), source)),
                Err(_) => {
                    eprintln!("invalid_utf8,{name},{}", path.display());
                    invalid_utf8 += 1;
                }
            }
        }
        let largest = inputs.iter().map(|(_, s)| s.len()).max().unwrap_or(0);
        let mut a = Arena::new(largest.min(350_000));
        let mut b = Arena::new(largest.min(350_000));
        println!(
            "framework_input,{name},{},{total_bytes},{largest},{fingerprint:016x},{unreadable},{invalid_utf8}",
            paths.len()
        );
        let mut clean_files = 0;
        let mut clean_bytes = 0;
        let mut errors = 0_u64;
        let mut nodes = 0_u64;
        let mut failures = 0;
        let mut expected = Vec::new();
        for (path, source) in &inputs {
            let start = Instant::now();
            let result = check(grammar, source, baseline, &mut a, &mut b);
            let check_us = start.elapsed().as_secs_f64() * 1e6;
            let first_error = b.nodes[..result.node_count as usize]
                .iter()
                .filter(|node| {
                    node.flags & ironoak_abi::NODE_ERROR != 0 && node.symbol == ironoak_abi::ERROR
                })
                .map(|node| node.start_byte)
                .min()
                .unwrap_or(NONE);
            println!(
                "framework_file,{name},\"{}\",{},{},{},{},{},{first_error},{check_us:.3}",
                path.replace('"', "\"\""),
                source.len(),
                result.status,
                result.error_count,
                result.node_count,
                result.token_count
            );
            if result.status == OK {
                errors += u64::from(result.error_count);
                nodes += u64::from(result.node_count);
                if result.error_count == 0 {
                    clean_files += 1;
                    clean_bytes += source.len();
                }
            } else {
                failures += 1;
            }
            expected.push((result.status, result.error_count, result.node_count));
        }
        println!(
            "framework_coverage,{name},{},{total_bytes},{clean_files},{clean_bytes},{errors},{nodes},{failures},{unreadable},{invalid_utf8}",
            paths.len()
        );
        if samples == 0 || inputs.is_empty() {
            continue;
        }
        for clean_only in [false, true] {
            let selected = inputs
                .iter()
                .zip(&expected)
                .filter(|(_, (status, errors, _))| *status == OK && (!clean_only || *errors == 0))
                .collect::<Vec<_>>();
            if selected.is_empty() {
                continue;
            }
            let mode = if clean_only {
                "zero_diagnostics"
            } else {
                "including_recovery"
            };
            let bytes = selected
                .iter()
                .map(|((_, source), _)| source.len())
                .sum::<usize>();
            let operation = |arena: &mut Arena, parse: Parse| {
                for &((_, source), &(_, errors, nodes)) in &selected {
                    let result = arena.parse(grammar, black_box(source), parse);
                    assert_eq!((result.error_count, result.node_count), (errors, nodes));
                    black_box((result.root, result.lexed_bytes));
                }
            };
            let warm = elapsed(1, || operation(&mut a, baseline))
                .max(elapsed(1, || operation(&mut b, ironoak_abi::ironoak_parse)));
            let iterations = (0.12 / warm).ceil().clamp(1., 10000.) as usize;
            let mut old_times = Vec::new();
            let mut new_times = Vec::new();
            for sample in 0..samples {
                let (old, new) = if sample % 2 == 0 {
                    (
                        elapsed(iterations, || operation(&mut a, baseline)),
                        elapsed(iterations, || operation(&mut b, ironoak_abi::ironoak_parse)),
                    )
                } else {
                    let new = elapsed(iterations, || operation(&mut b, ironoak_abi::ironoak_parse));
                    (elapsed(iterations, || operation(&mut a, baseline)), new)
                };
                println!(
                    "framework_sample,{name},{mode},{sample},{iterations},{:.3},{:.3}",
                    old * 1e6,
                    new * 1e6
                );
                old_times.push(old);
                new_times.push(new);
            }
            old_times.sort_by(f64::total_cmp);
            new_times.sort_by(f64::total_cmp);
            println!(
                "framework_summary,{name},{mode},{},{bytes},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3}",
                selected.len(),
                old_times[samples / 2] * 1e6,
                new_times[samples / 2] * 1e6,
                old_times[samples / 2] / new_times[samples / 2],
                old_times[0] * 1e6,
                old_times[samples - 1] * 1e6,
                new_times[0] * 1e6,
                new_times[samples - 1] * 1e6
            );
        }
    }
}

fn main() {
    #[cfg(target_os = "macos")]
    assert_eq!(unsafe { pthread_set_qos_class_self_np(0x21, 0) }, 0);
    let mut args = std::env::args().skip(1);
    let baseline = Baseline::load(
        &args
            .next()
            .expect("usage: core_bench BASELINE_LIBRARY [SAMPLES]"),
    );
    assert_ne!(
        baseline.parse as usize,
        ironoak_abi::ironoak_parse as *const () as usize,
        "baseline resolved to the current parser"
    );
    assert!(
        unsafe { std::slice::from_raw_parts(baseline.parse as *const u8, 2048) }
            != unsafe { std::slice::from_raw_parts(ironoak_abi::ironoak_parse as *const u8, 2048) },
        "linked runtime still contains the frozen baseline instructions"
    );
    let samples: usize = args.next().map_or(9, |s| s.parse().unwrap());
    if args.next().as_deref() == Some("--frameworks") {
        assert!(samples == 0 || (samples >= 3 && samples % 2 == 1));
        frameworks(baseline.parse, samples);
        return;
    }
    assert!(samples >= 3 && samples % 2 == 1);
    for (name, grammar, path) in [
        (
            "bash",
            ironoak_bash::grammar(),
            "grammars/bash/corpus/commands.bash",
        ),
        (
            "rust",
            ironoak_rust::grammar(),
            "grammars/rust/corpus/valid.rs",
        ),
        (
            "php",
            ironoak_php::grammar(),
            "grammars/php/corpus/valid.php",
        ),
        (
            "typescript",
            ironoak_typescript::grammar(),
            "grammars/typescript/corpus/valid.ts",
        ),
    ] {
        if std::env::var("IRONOAK_BENCH_LANGUAGE").is_ok_and(|only| only != name) {
            continue;
        }
        let source = fs::read_to_string(path).unwrap();
        let language = unsafe { Language::from_raw(grammar) }.expect("valid benchmark grammar");
        let mut a = Arena::new(source.len());
        let mut b = Arena::new(source.len());
        check(grammar, &source, baseline.parse, &mut a, &mut b);
        for edit in (0..source.len())
            .filter(|&i| source.is_char_boundary(i))
            .step_by((source.len() / 100).max(1))
            .take(100)
        {
            let mut changed = source.clone();
            changed.insert(edit, '@');
            check(grammar, &changed, baseline.parse, &mut a, &mut b);
        }
        println!("equivalence,{name},valid_and_100_mutations,full_node_and_token_arrays");
        for owned in [false, true] {
            compare(name, grammar, &source, baseline.parse, owned, samples);
        }
        api_latency(name, language, &source, samples);
        let body = if name == "php" {
            source
                .strip_prefix("<?php")
                .unwrap_or(&source)
                .trim_end()
                .strip_suffix("?>")
                .unwrap_or(&source)
        } else {
            &source
        };
        let repeated = if name == "php" {
            format!("<?php\n{}\n?>", body.repeat(16))
        } else {
            body.repeat(16)
        };
        for owned in [false, true] {
            compare(
                &format!("{name}_x16"),
                grammar,
                &repeated,
                baseline.parse,
                owned,
                samples,
            );
        }
        let long = "abcdefghijklmnopqrstuvwxyz".repeat(4096);
        let stress = match name {
            "bash" => format!("# {long}\nprintf '%s\\n' '{long}'\n"),
            "rust" => format!("// {long}\nfn long_text() {{ let text = \"{long}\"; }}\n"),
            "php" => format!("<?php\n// {long}\n$value = \"{long}\";\n?>\n"),
            _ => format!("// {long}\nlet value: string = \"{long}\";\n"),
        };
        for owned in [false, true] {
            compare(
                &format!("{name}_long_tokens"),
                grammar,
                &stress,
                baseline.parse,
                owned,
                samples,
            );
        }
    }
}
