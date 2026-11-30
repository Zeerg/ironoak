use ironoak::{Edit, Language, ParallelConfig, ParallelParser, Parser, PrecompiledGrammar, Query};

mod common;
use common::{assert_capacity_guards, assert_tree};

fn parse_kotlin(source: &str) -> ironoak::Tree<'static> {
    let tree = Parser::new(Language::kotlin()).parse(source).unwrap();
    assert_tree(&tree);
    tree
}

#[test]
fn kotlin_corpus_parses_cleanly_and_matches_queries() {
    let source = include_str!("../../../grammars/kotlin/corpus/valid.kt");
    let tree = parse_kotlin(source);
    assert!(
        !tree.root().has_error(),
        "valid.kt had {} errors",
        tree.statistics().errors
    );
    assert_eq!(tree.root().kind(), "source_file");

    let str_query = Query::new(Language::kotlin(), "(string_literal) @s").unwrap();
    assert!(tree.query(&str_query).len() >= 4);

    let raw_query = Query::new(Language::kotlin(), "(raw_string_literal) @r").unwrap();
    assert_eq!(tree.query(&raw_query).len(), 1);

    let interp_query = Query::new(Language::kotlin(), "(interpolation) @i").unwrap();
    assert!(tree.query(&interp_query).len() >= 2);
}

#[test]
fn kotlin_path_and_edge_cases() {
    assert_eq!(Language::name_for_extension("kt"), Some("kotlin"));
    assert_eq!(Language::name_for_extension("kts"), Some("kotlin"));

    let valid_cases = [
        "",
        "/** @suppress **/\nfun ok() = Unit\n",
        "/* outer /* inner */ still comment */\nval x = 1\n",
        "val chars = charArrayOf('A', 'é', 'я', '·', '\\u0041')\n",
        "val multi = $$\"literal ${not_interp} real $${1 + 2}\"\n",
        "val raw3 = $$$\"\"\"variable: \"$${FOO}\"\"\"\"\n",
        "val clazz = String::class\n",
        "fun `handles spaces and !@#`() { println(\"${\"nested\"}\") }\n",
    ];
    for case in valid_cases {
        let tree = parse_kotlin(case);
        assert!(
            !tree.root().has_error(),
            "expected valid Kotlin, got {} errors for:\n{case}",
            tree.statistics().errors
        );
    }

    let invalid_cases = [
        "fun broken( {\n",
        "val s = \"unterminated\n",
        "val r = \"\"\"unterminated\n",
        "val a = listOf(1, 2\n",
    ];
    for case in invalid_cases {
        let tree = parse_kotlin(case);
        assert!(
            tree.root().has_error(),
            "expected syntax error for malformed Kotlin:\n{case}"
        );
    }
}

#[test]
fn kotlin_image_roundtrip_incremental_and_parallel() {
    let source = include_str!("../../../grammars/kotlin/corpus/valid.kt");
    let builtin = Language::kotlin();
    let image = builtin.to_bytes();
    let loaded = PrecompiledGrammar::from_bytes(&image).unwrap();
    let t1 = Parser::new(builtin).parse(source).unwrap();
    let t2 = Parser::new(loaded.language()).parse(source).unwrap();
    assert_eq!(t1.nodes(), t2.nodes());

    let offset = source.find("5_000L").unwrap();
    let edited = format!("{}9_000L{}", &source[..offset], &source[offset + 6..]);
    let mut parser = Parser::new(builtin);
    parser.parse(source).unwrap();
    let reparsed = parser
        .reparse(
            &edited,
            Edit {
                start_byte: offset as u32,
                old_end_byte: (offset + 6) as u32,
                new_end_byte: (offset + 6) as u32,
            },
        )
        .unwrap();
    let fresh = Parser::new(builtin).parse(&edited).unwrap();
    assert!(!reparsed.root().has_error());
    assert_eq!(reparsed.nodes(), fresh.nodes());

    let inputs = vec![source, edited.as_str(), "fun main() = println(1)\n"];
    let mut par = ParallelParser::with_config(builtin, ParallelConfig::default());
    for res in par.parse_all(&inputs) {
        assert!(!res.unwrap().root().has_error());
    }
}

#[test]
fn kotlin_capacity_guards_utf8_nesting_and_sequential_reparses() {
    let corpus = include_str!("../../../grammars/kotlin/corpus/valid.kt");
    assert_capacity_guards(Language::kotlin(), corpus);

    let utf8_and_nested = "\
/* outer /* inner 日本語 */ outer */
class Box<T>(val items: List<Map<String, List<T>>>) {
    fun label(prefix: String = \"héllo 🚀\"): String {
        return \"$prefix: ${items.map { it.keys.joinToString(\",\") }}\"
    }
}
";
    let tree = parse_kotlin(utf8_and_nested);
    assert!(
        !tree.root().has_error(),
        "UTF-8 / nested Kotlin had {} errors",
        tree.statistics().errors
    );

    // Sequential multi-edit incremental reparse.
    let mut parser = Parser::new(Language::kotlin());
    let s0 = "fun add(a: Int, b: Int): Int { return a + b }\n";
    parser.parse(s0).unwrap();
    let pos = s0.find("a + b").unwrap();
    let s1 = format!("{}(a * 2) + (b * 3){}", &s0[..pos], &s0[pos + 5..]);
    let t1 = parser
        .reparse(
            &s1,
            Edit {
                start_byte: pos as u32,
                old_end_byte: (pos + 5) as u32,
                new_end_byte: (pos + 17) as u32,
            },
        )
        .unwrap();
    assert_eq!(
        t1.nodes(),
        Parser::new(Language::kotlin()).parse(&s1).unwrap().nodes()
    );

    let s2 = format!("{}a - b{}", &s1[..pos], &s1[pos + 17..]);
    let t2 = parser
        .reparse(
            &s2,
            Edit {
                start_byte: pos as u32,
                old_end_byte: (pos + 17) as u32,
                new_end_byte: (pos + 5) as u32,
            },
        )
        .unwrap();
    assert_eq!(
        t2.nodes(),
        Parser::new(Language::kotlin()).parse(&s2).unwrap().nodes()
    );
}
