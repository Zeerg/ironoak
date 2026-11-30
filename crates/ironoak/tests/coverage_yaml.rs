use ironoak::{
    Edit, Language, Limits, ParallelConfig, ParallelParser, Parser, PrecompiledGrammar, Query,
};

mod common;
use common::{assert_capacity_guards, assert_tree};

fn parse_yaml(source: &str) -> ironoak::Tree<'static> {
    let limits = if source.len() > 32_768 {
        Limits {
            nodes: (source.len() * 3).min(2_000_000) as u32,
            stack: (source.len() / 2).clamp(65_536, 512_000) as u32,
            tokens: source.len().clamp(65_536, 1_000_000) as u32,
        }
    } else {
        Limits::default()
    };
    let tree = Parser::with_limits(Language::yaml(), limits)
        .parse(source)
        .unwrap();
    assert_tree(&tree);
    tree
}

#[test]
fn yaml_corpus_parses_cleanly_and_matches_queries() {
    let source = include_str!("../../../grammars/yaml/corpus/valid.yml");
    let tree = parse_yaml(source);
    assert!(
        !tree.root().has_error(),
        "valid.yml had {} errors",
        tree.statistics().errors
    );
    assert_eq!(tree.root().kind(), "document");

    // Extract GitHub Actions `${{ ... }}` expressions via structural query.
    let expr_query = Query::new(Language::yaml(), "(gha_expression) @e").unwrap();
    let exprs: Vec<&str> = tree
        .query(&expr_query)
        .into_iter()
        .flat_map(|m| m.captures)
        .map(|c| std::str::from_utf8(c.node.text()).unwrap())
        .collect();
    for expected in [
        "${{ github.workflow }}",
        "${{ matrix.os }}",
        "${{ hashFiles('**/Cargo.lock') }}",
        "${{ github.event.pull_request.number }}",
        "${{ inputs.dry-run == 'true' && 1 || 0 }}",
    ] {
        assert!(
            exprs.contains(&expected),
            "missing gha_expression {expected}"
        );
    }

    // Extract `${{ fn(...) }}` calls inside expressions.
    let call_query = Query::new(Language::yaml(), "(call_expression) @c").unwrap();
    let calls: Vec<&str> = tree
        .query(&call_query)
        .into_iter()
        .flat_map(|m| m.captures)
        .map(|c| std::str::from_utf8(c.node.text()).unwrap())
        .collect();
    for expected in [
        "cancelled()",
        "hashFiles('**/Cargo.lock')",
        "contains(needs.*.result, 'failure')",
        "format('{0}-{1}', matrix.os, matrix.arch)",
    ] {
        assert!(
            calls.contains(&expected),
            "missing call_expression {expected}"
        );
    }

    // Extract GitLab CI anchors, aliases, and `!reference` tags.
    let anchor_query = Query::new(Language::yaml(), "(anchor) @a").unwrap();
    let anchors: Vec<&str> = tree
        .query(&anchor_query)
        .into_iter()
        .flat_map(|m| m.captures)
        .map(|c| std::str::from_utf8(c.node.text()).unwrap())
        .collect();
    assert!(anchors.contains(&"&default_rules"));
    assert!(anchors.contains(&"&rust_base"));

    let alias_query = Query::new(Language::yaml(), "(alias) @al").unwrap();
    let aliases: Vec<&str> = tree
        .query(&alias_query)
        .into_iter()
        .flat_map(|m| m.captures)
        .map(|c| std::str::from_utf8(c.node.text()).unwrap())
        .collect();
    assert!(aliases.contains(&"*rust_base"));

    let tag_query = Query::new(Language::yaml(), "(tag) @t").unwrap();
    let tags: Vec<&str> = tree
        .query(&tag_query)
        .into_iter()
        .flat_map(|m| m.captures)
        .map(|c| std::str::from_utf8(c.node.text()).unwrap())
        .collect();
    assert_eq!(tags.iter().filter(|&&t| t == "!reference").count(), 2);
}

#[test]
fn yaml_dogfoods_ironoak_github_workflows() {
    let workflows = [
        ("ci.yml", include_str!("../../../.github/workflows/ci.yml")),
        (
            "release.yml",
            include_str!("../../../.github/workflows/release.yml"),
        ),
    ];

    let pair_query = Query::new(Language::yaml(), "(block_mapping_pair) @p").unwrap();
    let expr_query = Query::new(Language::yaml(), "(gha_expression) @e").unwrap();
    for (name, source) in workflows {
        let tree = parse_yaml(source);
        assert!(
            !tree.root().has_error(),
            "{name} had {} syntax errors",
            tree.statistics().errors
        );
        assert!(
            !tree.query(&pair_query).is_empty(),
            "{name} should produce block_mapping_pair nodes"
        );
        assert!(
            !tree.query(&expr_query).is_empty(),
            "{name} should produce gha_expression nodes"
        );
    }
}

#[test]
fn yaml_extension_and_path_resolution() {
    assert_eq!(Language::name_for_extension("yml"), Some("yaml"));
    assert_eq!(Language::name_for_extension("YAML"), Some("yaml"));
    assert_eq!(
        Language::name_for_path(".github/workflows/ci.yml"),
        Some("yaml")
    );
    assert_eq!(Language::name_for_path(".gitlab-ci.yml"), Some("yaml"));
    assert!(Language::from_path(".github/workflows/release.yml").is_some());
}

#[test]
fn yaml_valid_github_and_gitlab_edge_cases() {
    let cases = [
        "",
        "\n\n# comment only\n",
        "\u{feff}name: BOM workflow\n",
        "key: value",
        "---\nname: multi-doc\n...\n---\nother: 1\n",
        // GitHub Actions expressions: precedence, unary, index, wildcard, hex/float, hyphenated ids
        "if: ${{ !failure() && needs.build-linux.outputs.exit-code == -1 }}\n",
        "if: ${{ matrix['os-name'] == 'ubuntu-24.04' && needs.*.result[0] != null }}\n",
        "val: ${{ 0xff > 10 && 3.14 >= 1e0 && true != false }}\n",
        "quoted: \"Hello ${{ format('{0}', 'world') }}!\"\n",
        "squoted: 'SHA: ${{ github.sha }} ''escaped'''\n",
        // Block scalars with shell/JS apostrophes, brackets, colons, bash multiline quotes, Handlebars
        "run: |\n  # don't break\n  if [ -n \"$X\" ]; then\n    echo \"Workflow: [${RUN_NAME}](${RUN_URL})\"\n  fi\n",
        "run: |-\n  bash -c \"\n    echo 'ok'\n  \"\n",
        "script: >+\n  {{#if ENABLED }}\n  echo hi\n  {{/if}}\n",
        "run: |2-\n    : \"${RUNNER_TEMP:?must be set}\"\n    echo ::error::boom\n",
        // Flow collections with trailing commas, nested maps, URLs/images with colons, `${VAR}`
        "runs-on: [self-hosted, ubuntu:22.04,]\n",
        "body: [`[v${version}](${url})`, {a: 1, b: [2, 3,]},]\n",
        "json_like: {\"a\":1,\"b\":\"two\",\"c\":[true,false,null]}\n",
        // GitLab CI: anchors, aliases, merge keys, hidden jobs, `!reference`, colons in job names
        ".base: &base\n  script:\n    - echo ok\nbuild:linux:arm64:\n  <<: *base\n  rules: !reference [.default, rules]\n",
        // Indented sequence-mapping item (would fail strict Python-style layout dedent)
        "steps:\n  - env:\n      FOO: bar\n    name: sibling\n",
    ];
    for case in cases {
        let tree = parse_yaml(case);
        assert!(
            !tree.root().has_error(),
            "expected valid YAML, got {} errors for:\n{case}",
            tree.statistics().errors
        );
    }
}

#[test]
fn yaml_malformed_syntax_reports_errors_and_recovers() {
    let cases = [
        "runs-on: [ubuntu-latest\n",
        "env: { FOO: bar\n",
        "name: \"unterminated\n",
        "name: 'unterminated\n",
        "if: ${{ github.ref == 'main'\n",
        "if: ${{ github.ref == }}\n",
        "if: ${{ hashFiles('a', ) }}\n",
    ];
    for case in cases {
        let tree = parse_yaml(case);
        assert!(
            tree.root().has_error(),
            "expected syntax error for malformed YAML:\n{case}"
        );
    }
}

#[test]
fn yaml_image_roundtrip_incremental_reparse_and_parallel_match() {
    let source = include_str!("../../../grammars/yaml/corpus/valid.yml");
    let builtin = Language::yaml();
    let image = builtin.to_bytes();
    let loaded = PrecompiledGrammar::from_bytes(&image).unwrap();
    let restored_lang = loaded.language();

    let t1 = Parser::new(builtin).parse(source).unwrap();
    let t2 = Parser::new(restored_lang).parse(source).unwrap();
    assert_eq!(t1.nodes(), t2.nodes());
    assert_eq!(t1.statistics(), t2.statistics());

    // Incremental reparse edit inside a `${{ ... }}` expression.
    let needle = "hashFiles('**/Cargo.lock')";
    let offset = source.find(needle).unwrap() + "hashFiles('**/".len();
    let edited = format!(
        "{}Cargo.toml{}",
        &source[..offset],
        &source[offset + "Cargo.lock".len()..]
    );
    let mut parser = Parser::new(builtin);
    parser.parse(source).unwrap();
    let reparsed = parser
        .reparse(
            &edited,
            Edit {
                start_byte: offset as u32,
                old_end_byte: (offset + "Cargo.lock".len()) as u32,
                new_end_byte: (offset + "Cargo.toml".len()) as u32,
            },
        )
        .unwrap();
    let fresh = Parser::new(builtin).parse(&edited).unwrap();
    assert!(!reparsed.root().has_error());
    assert_eq!(reparsed.nodes(), fresh.nodes());

    // ParallelParser parity.
    let inputs = vec![
        source,
        edited.as_str(),
        "name: CI\njobs:\n  test:\n    runs-on: ubuntu-24.04\n",
    ];
    let mut par = ParallelParser::with_config(builtin, ParallelConfig::default());
    let trees = par.parse_all(&inputs);
    assert_eq!(trees.len(), 3);
    for (res, input) in trees.into_iter().zip(inputs) {
        let tree = res.unwrap();
        assert!(!tree.root().has_error(), "parallel parse failed:\n{input}");
    }
}

#[test]
fn yaml_capacity_guards_utf8_nesting_and_sequential_reparses() {
    let corpus = include_str!("../../../grammars/yaml/corpus/valid.yml");
    assert_capacity_guards(Language::yaml(), corpus);

    // Multibyte UTF-8 comments, scalars, and deeply nested flow collections.
    let utf8_and_nested = "\
# 日本語コメント 🚀
title: \"héllo — 世界 — 🎉\"
nested: {a: [1, {b: [2, {c: [3, {d: [true, false, null]}]}]}]}
script: |
  echo \"UTF-8: αβγδ\"
  echo '${{ github.actor }}'
";
    let tree = parse_yaml(utf8_and_nested);
    assert!(
        !tree.root().has_error(),
        "UTF-8 / nested YAML had {} errors",
        tree.statistics().errors
    );

    // Sequential multi-edit incremental reparse (insert then delete).
    let mut parser = Parser::new(Language::yaml());
    let s0 = "name: ci\njobs:\n  build:\n    runs-on: ubuntu-24.04\n";
    parser.parse(s0).unwrap();
    let pos = s0.find("ubuntu-24.04").unwrap();
    let s1 = format!("{}macos-15-large{}", &s0[..pos], &s0[pos + 12..]);
    let t1 = parser
        .reparse(
            &s1,
            Edit {
                start_byte: pos as u32,
                old_end_byte: (pos + 12) as u32,
                new_end_byte: (pos + 14) as u32,
            },
        )
        .unwrap();
    assert_eq!(
        t1.nodes(),
        Parser::new(Language::yaml()).parse(&s1).unwrap().nodes()
    );

    let s2 = format!("{}ubuntu-24.04{}", &s1[..pos], &s1[pos + 14..]);
    let t2 = parser
        .reparse(
            &s2,
            Edit {
                start_byte: pos as u32,
                old_end_byte: (pos + 14) as u32,
                new_end_byte: (pos + 12) as u32,
            },
        )
        .unwrap();
    assert_eq!(
        t2.nodes(),
        Parser::new(Language::yaml()).parse(&s2).unwrap().nodes()
    );
}
