use ironoak::{Edit, Language, Parser};
use std::io::Write;
use std::process::{Command, Stdio};

mod common;
use common::assert_tree;

fn parse(source: &str) -> ironoak::Tree<'_> {
    Parser::new(Language::toml()).parse(source).unwrap()
}

fn tomllib_python() -> Option<String> {
    std::env::var("IRONOAK_TOML_PYTHON")
        .ok()
        .into_iter()
        .chain(["python3.14", "python3.12", "python3"].map(str::to_owned))
        .find(|python| {
            Command::new(python)
                .args(["-c", "import tomllib"])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .is_ok_and(|status| status.success())
        })
}

fn tomllib_check(python: &str, valid: &[&str], invalid: &[&str]) {
    let mut input = String::new();
    for (expected, sources) in [('1', valid), ('0', invalid)] {
        for source in sources {
            input.push(expected);
            input.push(':');
            for byte in source.as_bytes() {
                input.push_str(&format!("{byte:02x}"));
            }
            input.push('\n');
        }
    }
    let script = "import sys, tomllib\nfor line in sys.stdin:\n expected, data = line.rstrip('\\n').split(':', 1)\n try: tomllib.loads(bytes.fromhex(data).decode('utf-8'))\n except Exception: actual = '0'\n else: actual = '1'\n print(actual)\n";
    let mut child = Command::new(python)
        .args(["-c", script])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "tomllib failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let actual = String::from_utf8(output.stdout).unwrap();
    let expected = std::iter::repeat_n("1", valid.len())
        .chain(std::iter::repeat_n("0", invalid.len()))
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(
        actual.trim_end(),
        expected,
        "tomllib syntax classification mismatch"
    );
}

#[test]
fn toml_10_valid_syntax_cases() {
    let cases = [
        r####"four = """# no comment
# nor this
#also not comment"""#is_comment

arr3 = [ "#", '#', """###""" ]
"####,
        r##"str3 = """\
       The quick brown \
       fox jumps over \
       the lazy dog.\
       """
"##,
        r##"empty-4 = """\
   \
   \  
   """
"##,
        r##"escaped = """\u03B4 \U000003B4"""
continued = """a\
  b"""
"##,
        r####"str4 = """Here are two quotation marks: "". Simple enough."""
# str5 = """Here are three quotation marks: """."""  # INVALID
str5 = """Here are three quotation marks: ""\"."""
str6 = """Here are fifteen quotation marks: ""\"""\"""\"""\"""\""""""

# "This," she said, "is just a pointless statement."
str7 = """"This," she said, "is just a pointless statement.""""
"####,
        r####"end_esc = "String does not end here\" but ends here\\"
lit_end_esc = 'String ends here\\'

multiline_unicode = """
\u00a0"""

multiline_not_unicode = """
\\u0041"""

multiline_end_esc = """When will it end? \\\"""...""\\\" should be here\\\""""

lit_multiline_not_unicode = '''
\u007f'''

lit_multiline_end = '''There is no escape\\'''
"####,
        "",
        "# comment",
        "name = \"value\"",
        "name = 'value'",
        "enabled = true",
        "enabled = false",
        "n = 0",
        "n = 1",
        "n = -1",
        "n = +1",
        "n = 1_000",
        "n = 0xDEAD",
        "n = 0o755",
        "n = 0b1010",
        "n = 1.0",
        "n = -1.25",
        "n = 5e+22",
        "n = 6.626e-34",
        "n = inf",
        "n = -inf",
        "n = nan",
        "n = 1979-05-27",
        "n = 07:32:00",
        "n = 1979-05-27T07:32:00Z",
        "n = 1979-05-27t07:32:00z",
        "n = 1979-05-27 07:32:00-07:00",
        "n = 1979-05-27T07:32:00.999999+00:00",
        "n = []",
        "n = [1]",
        "n = [1, 2, 3]",
        "n = [1,]",
        "n = [\n  1,\n  2,\n]",
        "n = [\n]",
        "n = [[1], [2]]",
        "n = {a = 1}",
        "n = {a = 1, b = 2}",
        "a.b = 1",
        "'a.b'.c = 1",
        "[table]",
        "[table]\na = 1",
        "[[products]]\nname = 'x'",
        "a = \"line\\nfeed\"",
        "a = \"\\u0041\\U0001F600\"",
        "a = '''literal\ntext'''",
        "a = \"\"\"multi\nline\"\"\"",
        r#"a = """The quick brown \

  fox jumps over \
    the lazy dog.\
       """"#,
        r#"a = """\
    \
   \
   \  
   """"#,
        r#"a = "\u0000""#,
        r#"a = "\uD7ff""#,
        r#"a = "\uE000""#,
        r#"a = "\U0000d7ff""#,
        r#"a = "\U0000e000""#,
        r#"a = "\U00010000""#,
        r#"a = "\U0010ffff""#,
        r#"a = """\u03B4""""#,
        r#"a = """\U0000D7FF""""#,
        "a = [1,# comment\n2#,9\n,#9\n3#]\n,4]",
        "a = \"\"\"\"one quote\"\"\"\"",
        "a = \"\"\"\"\"two quotes\"\"\"\"\"",
        "a = \"\"\"a\\\\  \n  b\"\"\"",
        "inf = 1",
        "nan = 2",
        "001 = 3",
        "2001-02-03 = 4",
        "\"escaped\\\"key\" = 4",
        "\"\\n\" = 1\n\"\\b\" = 2\n\"\\u00c0\" = 3\n\"\\\"\" = 4\n[\"backsp\\b\\b\"]\n[\"\\\"quoted\\\"\"]\nquote = true\n[\"a.b\".\"\\u00c0\"]",
        "plain = 1\n\"with.dot\" = 2\n[plain_table]\nplain = 3\n\"with.dot\" = 4\n[table.withdot]\nplain = 5\n\"key.with.dots\" = 6\n\"escaped\\u002edot\" = 7",
        "\n\"\\u0000\" = \"null\"\n'\\u0000' = \"different key\"\n\"\\u0008 \\u000c \\U00000041 \\u007f \\u0080 \\u00ff \\ud7ff \\ue000 \\uffff \\U00010000 \\U0010ffff\" = \"escaped key\"\n\"~ \\u0080 \\u00ff \\ud7ff \\ue000 \\uffff \\U00010000 \\U0010ffff\" = \"basic key\"\n'l ~ \\u0080 \\u00ff \\ud7ff \\ue000 \\uffff \\U00010000 \\U0010ffff' = \"literal key\"",
        "\"a b\" = 1\n\" c d \" = 2\n\"  much  \\t  whitespace  \\t\\n  \\r\\n  \" = 3\n[ \" tbl \" ]\n\"\\ttab\\ttab\\t\" = \"tab\"",
        "nested = {a = [1], b = {c = 2}}",
        "nested = {a = [], b = {c = []}}",
        "a = [\n\n1,\n\n2,\n\n]",
        "3.14 = 1",
        "[empty]\n",
        "# final comment\n",
        "a = 1 # trailing comment\nb = 2",
        "a = 1\n\n# gap\nb = 2",
        "a-b_2 = 4",
        "'quoted key' = 2",
    ];
    assert!(cases.len() >= 40);
    let python = tomllib_python().unwrap_or_else(|| {
        panic!("Set IRONOAK_TOML_PYTHON or install python3.14/python3.12 with tomllib")
    });
    tomllib_check(&python, &cases, &[]);
    for source in cases {
        let tree = parse(source);
        assert!(
            !tree.root().has_error(),
            "rejected valid syntax: {source:?}, errors {:?}",
            tree.errors()
                .map(|node| node.byte_range())
                .collect::<Vec<_>>()
        );
        assert_tree(&tree);
    }
    for key in ["plain", "dotted.key", "'quoted key'"] {
        for value in ["true", "-12", "[1, 2]"] {
            let source = format!("{key} = {value}");
            let tree = parse(&source);
            assert!(
                !tree.root().has_error(),
                "rejected generated syntax: {source}"
            );
            assert_tree(&tree);
        }
    }
}

#[test]
fn toml_10_malformed_syntax_cases() {
    let cases = [
        "a =",
        "= 1",
        "a 1",
        "a..b = 1",
        ".a = 1",
        "a. = 1",
        "a = 01",
        "a = 00",
        "a = 1__0",
        "a = _1",
        "a = 0x",
        "a = 0x_FF",
        "a = 0o8",
        "a = 0b2",
        "a = 1.",
        "a = .1",
        "a = 1e",
        "a = 1e+",
        "a = 1_",
        "a = +",
        "a = \"bad\\q\"",
        "a = \"bad\\u12\"",
        "a = \"unterminated",
        "a = 'unterminated",
        "a = [1,,2]",
        "a = [1 2]",
        "a = {a = 1,}",
        "[table",
        "[[table]",
        "[[table]]]",
        "a = truex",
        "a = 1979-05-27T",
        "a = 1979-05-27T25:00:00Z",
        "a = 1979-05-27T07:60:00Z",
        r#"a = "\uD800""#,
        r#"a = "\uDFFF""#,
        r#"a = "\U0000D800""#,
        r#"a = "\U0000DFFF""#,
        r#"a = "\U00110000""#,
        r#"a = "\UFFFFFFFF""#,
        r#"a = """\uD801""""#,
        "a = 1979-05-27T07:32:00+99:00",
        "a = 1979-05-27T07:32:00.\n",
        "\"bad\\q\" = 1",
        "a = '''null\u{7f}'''",
        r####"str5 = """Here are three quotation marks: """.""""####,
        r#"a = '''6 apostrophes: ''''''"#,
        r#"a = '''15 apostrophes: '''''''''''''''''"#,
        r####"a = """6 quotes: """""""####,
        "+1 = 1",
        "1e+2 = 1",
        "07:32:00 = 1",
        "a = {b = [1], c = {d = }}",
    ];
    assert!(cases.len() >= 25);
    let python = tomllib_python().unwrap_or_else(|| {
        panic!("Set IRONOAK_TOML_PYTHON or install python3.14/python3.12 with tomllib")
    });
    tomllib_check(&python, &[], &cases);
    for source in cases {
        let tree = parse(source);
        assert!(
            tree.root().has_error(),
            "accepted malformed syntax: {source:?}"
        );
        assert_tree(&tree);
    }
}

#[test]
fn toml_generated_arrays_keep_named_nodes_and_exact_text() {
    let numeric_key = "3.14 = 1";
    let key_tree = parse(numeric_key);
    assert!(key_tree.nodes().iter().any(|node| {
        Language::toml().symbol_name(node.symbol) == Some("key")
            && &numeric_key[node.start_byte as usize..node.end_byte as usize] == "3.14"
    }));
    assert!(!key_tree.nodes().iter().any(|node| {
        Language::toml().symbol_name(node.symbol) == Some("float")
            && &numeric_key[node.start_byte as usize..node.end_byte as usize] == "3.14"
    }));
    assert_tree(&key_tree);

    let generated = [
        "plain = true",
        "plain = -12",
        "plain = [1, 2]",
        "dotted.key = true",
        "dotted.key = -12",
        "dotted.key = [1, 2]",
        "'quoted key' = true",
        "'quoted key' = -12",
        "'quoted key' = [1, 2]",
    ];
    let python = tomllib_python().unwrap_or_else(|| {
        panic!("Set IRONOAK_TOML_PYTHON or install python3.14/python3.12 with tomllib")
    });
    tomllib_check(&python, &generated, &[]);

    let source = "values = [1, 2, 3]\nname = \"item\"\n";
    let tree = parse(source);
    assert!(tree.nodes().iter().any(|node| {
        Language::toml().symbol_name(node.symbol) == Some("array")
            && &source[node.start_byte as usize..node.end_byte as usize] == "[1, 2, 3]"
    }));
    assert!(tree.nodes().iter().any(|node| {
        Language::toml().symbol_name(node.symbol) == Some("pair")
            && &source[node.start_byte as usize..node.end_byte as usize] == "values = [1, 2, 3]"
    }));
    assert_tree(&tree);
    let offset = source.find("2").unwrap();
    let changed = source.replacen('2', "20", 1);
    let mut parser = Parser::new(Language::toml());
    parser.parse(source).unwrap();
    let incremental = parser
        .reparse(
            &changed,
            Edit {
                start_byte: offset as u32,
                old_end_byte: offset as u32 + 1,
                new_end_byte: offset as u32 + 2,
            },
        )
        .unwrap();
    let fresh = parse(&changed);
    assert_eq!(incremental.nodes(), fresh.nodes());
    assert_tree(&incremental);

    let nested_source = "object = {a = [1], b = {c = 2}}\n";
    let nested_offset = nested_source.rfind('2').unwrap();
    let nested_changed = nested_source.replacen("c = 2", "c = [3, 4]", 1);
    let mut nested_parser = Parser::new(Language::toml());
    nested_parser.parse(nested_source).unwrap();
    let nested_incremental = nested_parser
        .reparse(
            &nested_changed,
            Edit {
                start_byte: nested_offset as u32,
                old_end_byte: nested_offset as u32 + 1,
                new_end_byte: nested_offset as u32 + 6,
            },
        )
        .unwrap();
    let nested_fresh = parse(&nested_changed);
    assert_eq!(nested_incremental.nodes(), nested_fresh.nodes());
    assert_tree(&nested_incremental);

    let eof_source = "a = 1";
    let eof_changed = "a = 1\nb = 2";
    let eof = eof_source.len() as u32;
    let mut eof_parser = Parser::new(Language::toml());
    eof_parser.parse(eof_source).unwrap();
    let eof_incremental = eof_parser
        .reparse(
            eof_changed,
            Edit {
                start_byte: eof,
                old_end_byte: eof,
                new_end_byte: eof_changed.len() as u32,
            },
        )
        .unwrap();
    let eof_fresh = parse(eof_changed);
    assert_eq!(eof_incremental.nodes(), eof_fresh.nodes());
    assert_tree(&eof_incremental);
}
