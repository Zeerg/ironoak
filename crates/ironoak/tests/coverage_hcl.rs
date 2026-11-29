use ironoak::{Edit, Language, ParallelConfig, ParallelParser, Parser, PrecompiledGrammar, Query};

mod common;
use common::assert_tree;

fn parse_hcl(source: &str) -> ironoak::Tree<'static> {
    let tree = Parser::new(Language::hcl()).parse(source).unwrap();
    assert_tree(&tree);
    tree
}

#[test]
fn hcl_corpus_parses_cleanly_and_matches_queries() {
    let source = include_str!("../../../grammars/hcl/corpus/valid.hcl");
    let tree = parse_hcl(source);
    assert!(
        !tree.root().has_error(),
        "valid.hcl had {} errors",
        tree.statistics().errors
    );
    assert_eq!(tree.root().kind(), "config_file");

    // Verify structural queries extract top-level blocks and attributes cleanly.
    let block_query = Query::new(Language::hcl(), "(block (block_label) @label)").unwrap();
    let labels: Vec<&str> = tree
        .query(&block_query)
        .into_iter()
        .flat_map(|m| m.captures)
        .map(|c| std::str::from_utf8(c.node.text()).unwrap())
        .collect();
    assert!(labels.contains(&"\"aws_vpc\""));
    assert!(labels.contains(&"\"aws_security_group\""));
    assert!(labels.contains(&"\"ingress\""));
    assert!(labels.contains(&"\"vpc_id\""));

    let heredoc_query = Query::new(Language::hcl(), "(heredoc_template) @hd").unwrap();
    let heredocs = tree.query(&heredoc_query);
    assert_eq!(heredocs.len(), 3);
}

#[test]
fn hcl_valid_syntax_edge_cases() {
    let cases = [
        "",
        "\n\n# comment only\n// slash comment\n/* block */\n",
        "a = 1",
        "a = 1\nb = 2\n",
        "a-b-c = 42\n",
        "terraform {}\n",
        "locals { a = 1 }\n",
        "resource aws_vpc main {\n  cidr_block = \"10.0.0.0/16\"\n}\n",
        "x = a ? b ? c : d : e\n",
        "x = (1 + 2\n  * 3\n  - 4)\n",
        "x = [\n  1,\n  2,\n  3,\n]\n",
        "x = [for v in list : v * 2 if v > 0]\n",
        "x = [for k, v in map : \"${k}=${v}\"]\n",
        "x = { a = 1, b : 2 }\n",
        "x = {\n  a = 1\n  \"b\" : 2\n  (var.k) = 3,\n}\n",
        "x = { for k, v in list : k => v... if v != null }\n",
        "x = {\n  for v in list :\n  v.key => v.val\n  if v.enabled\n}\n",
        "x = a.b.0[1][*].c.*.d\n",
        "x = fn()\n",
        "x = fn(1, 2,)\n",
        "x = fn(a, b...)\n",
        "x = provider::aws::arn_parse(var.arn)\n",
        "x = \"hello ${\"nested ${var.x}\"} world\"\n",
        "x = \"${merge({ a = 1\n b = 2 }, var.c)}\"\n",
        "x = \"literal $ and % and $$ and %% and \\u0041 \\U0001F600\"\n",
        "x = \"%{ if a }yes%{ endif }\"\n",
        "x = \"%{ if a }yes%{ else }no%{ endif }\"\n",
        "x = \"%{~ for k, v in m ~}${k}%{~ endfor ~}\"\n",
        "x = <<EOF\nEOF\n",
        "x = <<EOF\nhello $world\n%plain\nEOF\n",
        "x = <<-INDENT\n    line 1\n      line 2\n  INDENT\n",
        "x = jsonencode({\n  body = <<-EOT\n    hi ${var.name}\n  EOT\n})\n",
        "x = { for = 1, in = 2, if = 3 }\n",
        "x = obj.for.in.if.true.false.null\n",
    ];
    for case in cases {
        let tree = parse_hcl(case);
        assert!(
            !tree.root().has_error(),
            "expected valid HCL, got {} errors for:\n{case}",
            tree.statistics().errors
        );
    }
}

#[test]
fn hcl_malformed_syntax_reports_errors_and_recovers() {
    let cases = [
        "a = \n",
        "a = 1 b = 2\n",
        "resource \"aws_vpc\" \"main\" {\n  a = 1\n",
        "x = [1, , 2]\n",
        "x = { a = 1 b = 2 }\n",
        "x = a ? b\n",
        "x = \"unterminated\n",
        "x = \"bad ${1 + }\"\n",
        "x = \"%{ endif }\"\n",
        "x = { for k in xs : k }\n",
        "x = <<EOF\nunterminated heredoc\n",
        "x = 1 + * 2\n",
    ];
    for case in cases {
        let tree = parse_hcl(case);
        assert!(
            tree.root().has_error(),
            "expected syntax error for malformed HCL:\n{case}"
        );
    }
}

#[test]
fn hcl_image_roundtrip_incremental_reparse_and_parallel_match() {
    let source = include_str!("../../../grammars/hcl/corpus/valid.hcl");
    let builtin = Language::hcl();
    let image = builtin.to_bytes();
    let loaded = PrecompiledGrammar::from_bytes(&image).unwrap();
    let restored_lang = loaded.language();

    let t1 = Parser::new(builtin).parse(source).unwrap();
    let t2 = Parser::new(restored_lang).parse(source).unwrap();
    assert_eq!(t1.nodes(), t2.nodes());
    assert_eq!(t1.statistics(), t2.statistics());

    // Incremental reparse edit inside an attribute value.
    let needle = "default     = \"prod\"";
    let offset = source.find(needle).unwrap() + "default     = \"".len();
    let edited = format!(
        "{}staging{}",
        &source[..offset],
        &source[offset + "prod".len()..]
    );
    let mut parser = Parser::new(builtin);
    parser.parse(source).unwrap();
    let inc = parser
        .reparse(
            &edited,
            Edit {
                start_byte: offset as u32,
                old_end_byte: (offset + "prod".len()) as u32,
                new_end_byte: (offset + "staging".len()) as u32,
            },
        )
        .unwrap();
    let fresh = Parser::new(builtin).parse(&edited).unwrap();
    assert!(!inc.root().has_error());
    assert_eq!(inc.nodes(), fresh.nodes());
    assert!(inc.statistics().reused_tokens > 0);

    // Parallel batch parsing parity.
    let batch = vec![source.to_string(), edited.clone(), "a = 1\n".into()];
    let mut par = ParallelParser::with_config(
        builtin,
        ParallelConfig {
            max_workers: 2,
            min_bytes_per_worker: 64,
            ..ParallelConfig::default()
        },
    );
    let trees = par.parse_all(&batch);
    assert_eq!(trees[0].as_ref().unwrap().nodes(), t1.nodes());
    assert_eq!(trees[1].as_ref().unwrap().nodes(), fresh.nodes());
    assert!(!trees[2].as_ref().unwrap().root().has_error());
}
