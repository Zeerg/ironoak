use ironoak::{Edit, Language, ParallelConfig, ParallelParser, Parser, PrecompiledGrammar, Query};

mod common;
use common::{assert_capacity_guards, assert_tree};

fn parse_ruby(source: &str) -> ironoak::Tree<'static> {
    let tree = Parser::new(Language::ruby()).parse(source).unwrap();
    assert_tree(&tree);
    tree
}

#[test]
fn ruby_corpus_parses_cleanly_and_matches_queries() {
    let source = include_str!("../../../grammars/ruby/corpus/valid.rb");
    let tree = parse_ruby(source);
    assert!(
        !tree.root().has_error(),
        "valid.rb had {} errors",
        tree.statistics().errors
    );
    assert_eq!(tree.root().kind(), "program");

    let mod_query = Query::new(Language::ruby(), "(module_definition) @m").unwrap();
    assert_eq!(tree.query(&mod_query).len(), 2);

    let cls_query = Query::new(Language::ruby(), "(class_definition) @c").unwrap();
    assert_eq!(tree.query(&cls_query).len(), 1);

    let def_query = Query::new(Language::ruby(), "(method_definition) @d").unwrap();
    assert!(tree.query(&def_query).len() >= 7);

    let hd_query = Query::new(Language::ruby(), "(heredoc_body) @h").unwrap();
    assert_eq!(tree.query(&hd_query).len(), 1);
}

#[test]
fn ruby_path_and_edge_cases() {
    assert_eq!(Language::name_for_extension("rb"), Some("ruby"));
    assert_eq!(Language::name_for_path("Gemfile"), Some("ruby"));
    assert_eq!(Language::name_for_path("Rakefile"), Some("ruby"));

    let valid_cases = [
        "",
        "def foo = 1 + 2\n",
        "def bar(a, b = 1) = a + b\n",
        "def initialize(config: self.class.config, val: (@x[0] if ok)); end\n",
        "x = {} if cond\n",
        "y %= 10 if y > 13\n",
        "m = str.match(/=\\s*(\\S+)/)\n",
        "let(:src) { <<~RUBY }\n  puts 'hi'\nRUBY\n",
        "File.write(f, <<~HTML)\n  <p>#{msg}</p>\nHTML\n",
        "scope '/api', module: 'v1', if: -> { true } do\n  get :ping\nend\n",
        "return unless valid?\n",
        "alias dedup -@\n",
        "re = %r%/(.*)/%\n",
    ];
    for case in valid_cases {
        let tree = parse_ruby(case);
        assert!(
            !tree.root().has_error(),
            "expected valid Ruby, got {} errors for:\n{case}",
            tree.statistics().errors
        );
    }

    let invalid_cases = [
        "class Foo\n  def bar\n",
        "def foo(\n",
        "x = \"unterminated\n",
        "arr = [1, 2\n",
    ];
    for case in invalid_cases {
        let tree = parse_ruby(case);
        assert!(
            tree.root().has_error(),
            "expected syntax error for malformed Ruby:\n{case}"
        );
    }
}

#[test]
fn ruby_image_roundtrip_incremental_and_parallel() {
    let source = include_str!("../../../grammars/ruby/corpus/valid.rb");
    let builtin = Language::ruby();
    let image = builtin.to_bytes();
    let loaded = PrecompiledGrammar::from_bytes(&image).unwrap();
    let t1 = Parser::new(builtin).parse(source).unwrap();
    let t2 = Parser::new(loaded.language()).parse(source).unwrap();
    assert_eq!(t1.nodes(), t2.nodes());

    let offset = source.find("1.0.0").unwrap();
    let edited = format!("{}2.0.0{}", &source[..offset], &source[offset + 5..]);
    let mut parser = Parser::new(builtin);
    parser.parse(source).unwrap();
    let reparsed = parser
        .reparse(
            &edited,
            Edit {
                start_byte: offset as u32,
                old_end_byte: (offset + 5) as u32,
                new_end_byte: (offset + 5) as u32,
            },
        )
        .unwrap();
    let fresh = Parser::new(builtin).parse(&edited).unwrap();
    assert!(!reparsed.root().has_error());
    assert_eq!(reparsed.nodes(), fresh.nodes());

    let inputs = vec![source, edited.as_str(), "def hi = 'ok'\n"];
    let mut par = ParallelParser::with_config(builtin, ParallelConfig::default());
    for res in par.parse_all(&inputs) {
        assert!(!res.unwrap().root().has_error());
    }
}

#[test]
fn ruby_capacity_guards_utf8_nesting_and_sequential_reparses() {
    let corpus = include_str!("../../../grammars/ruby/corpus/valid.rb");
    assert_capacity_guards(Language::ruby(), corpus);

    let utf8_and_nested = "\
# UTF-8: 日本語 💎
module Outer
  class Inner
    def greet(name = '世界')
      data = { a: [1, { b: [2, { c: \"héllo #{name} 🚀\" }] }] }
      data[:a][1][:b][1][:c]
    end
  end
end
";
    let tree = parse_ruby(utf8_and_nested);
    assert!(
        !tree.root().has_error(),
        "UTF-8 / nested Ruby had {} errors",
        tree.statistics().errors
    );

    // Sequential multi-edit incremental reparse.
    let mut parser = Parser::new(Language::ruby());
    let s0 = "def compute(x)\n  x + 1\nend\n";
    parser.parse(s0).unwrap();
    let pos = s0.find("+ 1").unwrap();
    let s1 = format!("{}* 42 + 7{}", &s0[..pos], &s0[pos + 3..]);
    let t1 = parser
        .reparse(
            &s1,
            Edit {
                start_byte: pos as u32,
                old_end_byte: (pos + 3) as u32,
                new_end_byte: (pos + 8) as u32,
            },
        )
        .unwrap();
    assert_eq!(
        t1.nodes(),
        Parser::new(Language::ruby()).parse(&s1).unwrap().nodes()
    );

    let s2 = format!("{}- 2{}", &s1[..pos], &s1[pos + 8..]);
    let t2 = parser
        .reparse(
            &s2,
            Edit {
                start_byte: pos as u32,
                old_end_byte: (pos + 8) as u32,
                new_end_byte: (pos + 3) as u32,
            },
        )
        .unwrap();
    assert_eq!(
        t2.nodes(),
        Parser::new(Language::ruby()).parse(&s2).unwrap().nodes()
    );
}
