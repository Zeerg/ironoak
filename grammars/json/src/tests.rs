use super::*;

// This bounded table interpreter checks the extension without linking the runtime.
// It is test-only. The extension exports no Rust lexer or parser callbacks.
fn accepts(source: &[u8]) -> bool {
    let grammar = grammar();
    // SAFETY: `grammar()` owns immutable arrays for the life of the process.
    let (transitions, lex_accepts, actions, gotos, productions, flags) = unsafe {
        (
            std::slice::from_raw_parts(
                grammar.lex_transitions,
                grammar.lexer_state_count as usize * 256,
            ),
            std::slice::from_raw_parts(grammar.lex_accepts, grammar.lexer_state_count as usize),
            std::slice::from_raw_parts(
                grammar.parse_actions,
                grammar.state_count as usize * grammar.terminal_count as usize,
            ),
            std::slice::from_raw_parts(
                grammar.parse_gotos,
                grammar.state_count as usize * grammar.nonterminal_count as usize,
            ),
            std::slice::from_raw_parts(grammar.productions, grammar.production_count as usize),
            std::slice::from_raw_parts(grammar.symbol_flags, grammar.symbol_count as usize),
        )
    };
    let mut tokens = Vec::new();
    let mut position = 0;
    while position < source.len() {
        let mut state = 0usize;
        let mut cursor = position;
        let mut accepted = None;
        while cursor < source.len() {
            let next = transitions[state * 256 + source[cursor] as usize];
            if next == ironoak_abi::NONE {
                break;
            }
            state = next as usize;
            cursor += 1;
            if lex_accepts[state] != ironoak_abi::NONE {
                accepted = Some((lex_accepts[state], cursor));
            }
        }
        let Some((symbol, end)) = accepted else {
            return false;
        };
        if flags[symbol as usize] & ironoak_abi::SYMBOL_SKIP == 0 {
            tokens.push(symbol);
        }
        position = end;
    }
    let mut stack = vec![0usize];
    let mut position = 0;
    for _ in 0..100_000 {
        let token = tokens.get(position).copied().unwrap_or(ironoak_abi::EOF);
        let action =
            actions[*stack.last().unwrap() * grammar.terminal_count as usize + token as usize];
        if action == ironoak_abi::ACCEPT {
            return position == tokens.len();
        }
        if action > 0 {
            if position == tokens.len() {
                return false;
            }
            stack.push((action - 1) as usize);
            position += 1;
        } else if action < 0 {
            let production = productions[(-action - 1) as usize];
            if production.rhs_len as usize >= stack.len() {
                return false;
            }
            stack.truncate(stack.len() - production.rhs_len as usize);
            let next = gotos[*stack.last().unwrap() * grammar.nonterminal_count as usize
                + (production.lhs - grammar.terminal_count) as usize];
            if next == ironoak_abi::NONE {
                return false;
            }
            stack.push(next as usize);
        } else {
            return false;
        }
    }
    panic!("test parser step limit reached");
}

#[test]
fn grammar_is_static_and_has_named_document_root() {
    let table = grammar();
    assert!(std::ptr::eq(table, grammar()));
    assert_eq!(ironoak_grammar_v1(), table as *const Grammar);
    assert_eq!(table.abi_version, ironoak_abi::ABI_VERSION);
    assert!(table.start_symbol >= table.terminal_count);
    assert_eq!(
        table.symbol_count,
        table.terminal_count + table.nonterminal_count
    );
    // SAFETY: All names and flags belong to the static grammar.
    let names =
        unsafe { std::slice::from_raw_parts(table.symbol_names, table.symbol_count as usize) };
    let flags =
        unsafe { std::slice::from_raw_parts(table.symbol_flags, table.symbol_count as usize) };
    let names: Vec<_> = names
        .iter()
        .map(|name| {
            let bytes = unsafe { std::slice::from_raw_parts(name.data, name.len) };
            std::str::from_utf8(bytes).unwrap()
        })
        .collect();
    assert_eq!(names[table.start_symbol as usize], "document");
    for required in [
        "document", "object", "members", "pair", "array", "elements", "value", "string", "number",
        "true", "false", "null",
    ] {
        let id = names.iter().position(|name| *name == required).unwrap();
        assert_ne!(flags[id] & ironoak_abi::SYMBOL_NAMED, 0, "{required}");
    }
}

#[test]
fn accepts_standard_json_values() {
    for source in [
        "null",
        "true",
        "false",
        "0",
        "-0",
        "1",
        "-12.345e+67",
        "1E-2",
        "0.0",
        "0e0",
        "[]",
        "{}",
        "[1,true,null,[],{}]",
        " { \"a\": [0, -2.5e10], \"b\": {\"c\":false} }\r\n",
        r#""""#,
        r#""escaped \" \\ \/ \b \f \n \r \t \u0041 \ud834\udd1e""#,
        "\"日本語 é 😀\"",
    ] {
        assert!(accepts(source.as_bytes()), "{source:?}");
    }
}

#[test]
fn rejects_malformed_json() {
    for source in [
        "",
        " ",
        "+1",
        "01",
        "-01",
        "1.",
        ".1",
        "1e",
        "1e+",
        "--1",
        "NaN",
        "Infinity",
        "true false",
        "nullx",
        "[1,]",
        "{\"a\":1,}",
        "{a:1}",
        "[1 2]",
        "{\"a\" 1}",
        "[",
        "}",
        "/*comment*/null",
        "\"unterminated",
        "\"line\nbreak\"",
        "\"tab\tbyte\"",
        "\"\u{0}\"",
        r#""\x20""#,
        r#""\v""#,
        r#""\u123""#,
        r#""\u12xz""#,
        r#""\U0041""#,
        r#""trailing\"#,
    ] {
        assert!(!accepts(source.as_bytes()), "{source:?}");
    }
    for control in 0u8..=0x1f {
        assert!(!accepts(&[b'"', control, b'"']), "control {control}");
    }
}
