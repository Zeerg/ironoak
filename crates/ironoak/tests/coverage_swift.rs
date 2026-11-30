use ironoak::{Edit, Language, ParallelConfig, ParallelParser, Parser, PrecompiledGrammar, Query};

mod common;
use common::{assert_capacity_guards, assert_tree};

fn parse_swift(source: &str) -> ironoak::Tree<'static> {
    let tree = Parser::new(Language::swift()).parse(source).unwrap();
    assert_tree(&tree);
    tree
}

#[test]
fn swift_corpus_parses_cleanly_and_matches_queries() {
    let source = include_str!("../../../grammars/swift/corpus/valid.swift");
    let tree = parse_swift(source);
    assert!(
        !tree.root().has_error(),
        "valid.swift had {} errors",
        tree.statistics().errors
    );
    assert_eq!(tree.root().kind(), "source_file");

    let str_query = Query::new(Language::swift(), "(string_literal) @s").unwrap();
    assert!(tree.query(&str_query).len() >= 2);

    let ml_query = Query::new(Language::swift(), "(multiline_string_literal) @m").unwrap();
    assert_eq!(tree.query(&ml_query).len(), 1);

    let interp_query = Query::new(Language::swift(), "(interpolation) @i").unwrap();
    assert!(tree.query(&interp_query).len() >= 4);

    let re_query = Query::new(Language::swift(), "(regex_literal) @r").unwrap();
    assert_eq!(tree.query(&re_query).len(), 1);
}

#[test]
fn swift_path_and_edge_cases() {
    assert_eq!(Language::name_for_extension("swift"), Some("swift"));

    let valid_cases = [
        "",
        "/* outer /* inner */ end **/\nlet x = 1\n",
        "let re = /^]: (\\d+)$/\nlet div = a / b / c\n",
        "let ext = #/foo/bar/#\n",
        "let raw = #\"quote \" here \\#(1 + 2)\"#\n",
        "let raw2 = ##\"raw \"# \\##(value)\"##\n",
        "let hexFloat = 0x1.fp+3\n",
        "let `default` = [1, 2].map { $0 * 2 }\n",
        "#if canImport(Darwin)\nimport Darwin\n#endif\n",
    ];
    for case in valid_cases {
        let tree = parse_swift(case);
        assert!(
            !tree.root().has_error(),
            "expected valid Swift, got {} errors for:\n{case}",
            tree.statistics().errors
        );
    }

    let invalid_cases = [
        "func broken( {\n",
        "let s = \"unterminated\n",
        "let r = #\"unterminated\n",
        "let a = [1, 2\n",
    ];
    for case in invalid_cases {
        let tree = parse_swift(case);
        assert!(
            tree.root().has_error(),
            "expected syntax error for malformed Swift:\n{case}"
        );
    }
}

#[test]
fn swift_image_roundtrip_incremental_and_parallel() {
    let source = include_str!("../../../grammars/swift/corpus/valid.swift");
    let builtin = Language::swift();
    let image = builtin.to_bytes();
    let loaded = PrecompiledGrammar::from_bytes(&image).unwrap();
    let t1 = Parser::new(builtin).parse(source).unwrap();
    let t2 = Parser::new(loaded.language()).parse(source).unwrap();
    assert_eq!(t1.nodes(), t2.nodes());

    let offset = source.find("0x1.ep+2").unwrap();
    let edited = format!("{}0x2.ap+4{}", &source[..offset], &source[offset + 8..]);
    let mut parser = Parser::new(builtin);
    parser.parse(source).unwrap();
    let reparsed = parser
        .reparse(
            &edited,
            Edit {
                start_byte: offset as u32,
                old_end_byte: (offset + 8) as u32,
                new_end_byte: (offset + 8) as u32,
            },
        )
        .unwrap();
    let fresh = Parser::new(builtin).parse(&edited).unwrap();
    assert!(!reparsed.root().has_error());
    assert_eq!(reparsed.nodes(), fresh.nodes());

    let inputs = vec![source, edited.as_str(), "struct S { let x = 1 }\n"];
    let mut par = ParallelParser::with_config(builtin, ParallelConfig::default());
    for res in par.parse_all(&inputs) {
        assert!(!res.unwrap().root().has_error());
    }
}

#[test]
fn swift_capacity_guards_utf8_nesting_and_sequential_reparses() {
    let corpus = include_str!("../../../grammars/swift/corpus/valid.swift");
    assert_capacity_guards(Language::swift(), corpus);

    let utf8_and_nested = "\
/* outer /* inner 日本語 🦅 */ outer */
struct Container<T> {
    let values: [[String: [T]]]
    func format(_ tag: String = \"héllo\") -> String {
        return #\"raw \"\\#(tag)\" — 世界\"#
    }
}
";
    let tree = parse_swift(utf8_and_nested);
    assert!(
        !tree.root().has_error(),
        "UTF-8 / nested Swift had {} errors",
        tree.statistics().errors
    );

    // Sequential multi-edit incremental reparse.
    let mut parser = Parser::new(Language::swift());
    let s0 = "func calc(_ x: Int) -> Int {\n    return x + 1\n}\n";
    parser.parse(s0).unwrap();
    let pos = s0.find("x + 1").unwrap();
    let s1 = format!("{}(x * 10) + 5{}", &s0[..pos], &s0[pos + 5..]);
    let t1 = parser
        .reparse(
            &s1,
            Edit {
                start_byte: pos as u32,
                old_end_byte: (pos + 5) as u32,
                new_end_byte: (pos + 12) as u32,
            },
        )
        .unwrap();
    assert_eq!(
        t1.nodes(),
        Parser::new(Language::swift()).parse(&s1).unwrap().nodes()
    );

    let s2 = format!("{}x - 3{}", &s1[..pos], &s1[pos + 12..]);
    let t2 = parser
        .reparse(
            &s2,
            Edit {
                start_byte: pos as u32,
                old_end_byte: (pos + 12) as u32,
                new_end_byte: (pos + 5) as u32,
            },
        )
        .unwrap();
    assert_eq!(
        t2.nodes(),
        Parser::new(Language::swift()).parse(&s2).unwrap().nodes()
    );
}
