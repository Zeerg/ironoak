use ironoak::{Edit, Language, Parser};
use std::process::{Command, Stdio};

mod common;
use common::assert_tree;

fn parsed(source: &str) -> ironoak::Tree<'static> {
    // Tree borrows only the parser's language tables, not the source buffer.
    Parser::new(Language::json()).parse(source).unwrap()
}

fn assert_valid(source: &str) {
    let tree = parsed(source);
    assert!(!tree.root().has_error(), "valid JSON rejected: {source:?}");
    assert_eq!(tree.statistics().errors, 0, "{source:?}");
    assert_tree(&tree);
}

fn assert_invalid(source: &str) {
    let tree = parsed(source);
    assert!(tree.root().has_error(), "invalid JSON accepted: {source:?}");
    assert_tree(&tree);
}

fn python_results(sources: &[String]) -> Vec<bool> {
    let mut child = Command::new("python3")
        .args(["-c", "import json,sys\nfor s in sys.stdin:\n try: json.loads(s); print('1')\n except (ValueError, RecursionError): print('0')"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("python3 is required for the independent JSON reference");
    {
        use std::io::Write;
        let input = child.stdin.as_mut().unwrap();
        for source in sources {
            writeln!(input, "{source}").unwrap();
        }
    }
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(|line| line == "1")
        .collect()
}

#[test]
fn fixed_rfc8259_acceptance_and_rejection_probes() {
    let valid = [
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
        "{\"a\":1,\"b\":[false,{\"c\":null}]}",
        " \t\r\n { \"a\" : [ 0 , -2.5e10 ] } \n",
        "\"\"",
        "\"\\\" \\\\ \\/ \\b \\f \\n \\r \\t\"",
        "\"\\u0000\\u001f\\u007f\"",
        "\"\\uD800\"",
        "\"\\uDC00\"",
        "\"\\uD800\\uDC00\"",
        "\"café 日本語 😀\"",
        "[[],[[]],{\"x\":{\"y\":[]}}]",
        "{\"a\":1,\"a\":2}",
    ];
    let invalid = [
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
        "[1,,2]",
        "{,}",
        "[,]",
        "{\"a\":}",
        "{\"a\":1 \"b\":2}",
        "[1]x",
        "truex",
        "nul",
        "tru",
        "-",
        "--0",
        "00",
        "0.",
        "0e",
        "0E-",
        "1e++2",
        "1e--2",
        "1..0",
        "-+1",
        "\"\\x20\"",
        "\"\\v\"",
        "\"\\u123\"",
        "\"\\u12xz\"",
        "\"\\U0041\"",
        "\"trailing\\",
        "[true false]",
    ];
    assert!(valid.len() >= 20 && invalid.len() >= 50);
    for source in valid {
        assert_valid(source);
    }
    for source in invalid {
        assert_invalid(source);
    }

    for control in 0u8..=0x1f {
        let source = format!("\"{}\"", char::from(control));
        assert_invalid(&source);
    }
    for escaped in ["\\\"", "\\\\", "\\/", "\\b", "\\f", "\\n", "\\r", "\\t"] {
        assert_valid(&format!("\"{escaped}\""));
    }
    for digit in ['0', '1', '9', 'a', 'f', 'A', 'F'] {
        assert_valid(&format!("\"\\u{digit}0aF1\""));
    }
    for suffix in ["", "+", "-", "x", "g", "_", " "] {
        let source = format!("\"\\u12{suffix}\"");
        assert_invalid(&source);
    }
}

#[test]
fn generated_json_cases_agree_with_python_reference() {
    let scalars = [
        "null",
        "true",
        "false",
        "0",
        "-0",
        "17",
        "-3.5e+2",
        "\"text\"",
        "\"\\uD800\"",
    ];
    let mut samples = Vec::new();
    for value in scalars {
        samples.push(value.to_owned());
        samples.push(format!("[{value}]"));
        samples.push(format!("{{\"k\":{value}}}"));
    }
    for i in 0..160 {
        let a = scalars[i % scalars.len()];
        let b = scalars[(i * 7 + 3) % scalars.len()];
        samples.push(format!("[{a},{b},{{\"n{i}\":[{b},{a}]}}]"));
    }
    let mut malformed = Vec::new();
    for valid in &samples {
        malformed.push(format!("{valid},"));
        malformed.push(format!("[{valid}]x"));
        malformed.push(format!("[{valid}"));
    }
    assert!(samples.len() >= 180 && malformed.len() >= 500);
    let cases: Vec<_> = samples.iter().chain(&malformed).cloned().collect();
    let references = python_results(&cases);
    assert_eq!(references.len(), cases.len());
    for (source, reference) in cases.iter().zip(references) {
        let tree = parsed(source);
        assert_eq!(!tree.root().has_error(), reference, "{source:?}");
        assert_tree(&tree);
    }
}

#[test]
fn named_nodes_have_exact_ranges_and_full_reparse_parity() {
    let source = "{\"key\":[-0.25e+2,\"é\\n\",true,null,{\"z\":[]}]}";
    let tree = parsed(source);
    assert!(!tree.root().has_error());
    assert_tree(&tree);
    for (kind, text) in [
        ("document", source),
        (
            "object",
            "{\"key\":[-0.25e+2,\"é\\n\",true,null,{\"z\":[]}]}",
        ),
        ("pair", "\"key\":[-0.25e+2,\"é\\n\",true,null,{\"z\":[]}]"),
        ("array", "[-0.25e+2,\"é\\n\",true,null,{\"z\":[]}]"),
        ("number", "-0.25e+2"),
        ("string", "\"é\\n\""),
        ("true", "true"),
        ("null", "null"),
    ] {
        assert!(
            tree.nodes().iter().any(
                |node| Language::json().symbol_name(node.symbol) == Some(kind)
                    && &source[node.start_byte as usize..node.end_byte as usize] == text
            ),
            "missing exact {kind} span {text:?}"
        );
    }

    for insertion in 0..=source.len() {
        if !source.is_char_boundary(insertion) {
            continue;
        }
        let mut parser = Parser::new(Language::json());
        parser.parse(source).unwrap();
        let mut edited = source.to_owned();
        edited.insert(insertion, ' ');
        let incremental = parser
            .reparse(
                &edited,
                Edit {
                    start_byte: insertion as u32,
                    old_end_byte: insertion as u32,
                    new_end_byte: insertion as u32 + 1,
                },
            )
            .unwrap();
        let fresh = parsed(&edited);
        assert_eq!(incremental.nodes(), fresh.nodes(), "insert at {insertion}");
        assert_tree(&incremental);
        assert_tree(&fresh);
    }
}
