use ironoak::{Edit, Language, ParallelConfig, ParallelParser, Parser, PrecompiledGrammar, Query};

mod common;
use common::{assert_capacity_guards, assert_tree};

fn parse_dockerfile(source: &str) -> ironoak::Tree<'static> {
    let tree = Parser::new(Language::dockerfile()).parse(source).unwrap();
    assert_tree(&tree);
    tree
}

#[test]
fn dockerfile_corpus_parses_cleanly_and_matches_queries() {
    let source = include_str!("../../../grammars/dockerfile/corpus/valid.Dockerfile");
    let tree = parse_dockerfile(source);
    assert!(
        !tree.root().has_error(),
        "valid.Dockerfile had {} errors",
        tree.statistics().errors
    );
    assert_eq!(tree.root().kind(), "source_file");

    let from_query = Query::new(Language::dockerfile(), "(from_instruction) @f").unwrap();
    assert_eq!(tree.query(&from_query).len(), 2);

    let stage_query = Query::new(Language::dockerfile(), "(stage_name) @s").unwrap();
    let stages: Vec<&str> = tree
        .query(&stage_query)
        .into_iter()
        .flat_map(|m| m.captures)
        .map(|c| std::str::from_utf8(c.node.text()).unwrap())
        .collect();
    assert_eq!(stages, vec!["builder", "runtime"]);

    let hd_query = Query::new(Language::dockerfile(), "(heredoc_block) @h").unwrap();
    assert_eq!(tree.query(&hd_query).len(), 2);

    let dir_query = Query::new(Language::dockerfile(), "(parser_directive) @d").unwrap();
    assert_eq!(tree.query(&dir_query).len(), 2);
}

#[test]
fn dockerfile_path_and_edge_cases() {
    assert_eq!(Language::name_for_path("Dockerfile"), Some("dockerfile"));
    assert_eq!(
        Language::name_for_path("docker/Dockerfile.prod"),
        Some("dockerfile")
    );
    assert_eq!(Language::name_for_path("Containerfile"), Some("dockerfile"));
    assert_eq!(
        Language::name_for_path("app.dockerfile"),
        Some("dockerfile")
    );

    let valid_cases = [
        "",
        "FROM scratch\n",
        "from alpine:3.20 as base\nrun apk add curl\n",
        "ENV GOFLAGS=-mod=vendor FOO= BAR=\"a=b\"\n",
        "RUN [ \"${FLAG}\" = \"true\" ] && exit 0\n",
        "RUN --mount=type=cache,target=/cache\\\n  --mount=type=bind,target=. <<EOT\necho ok\nEOT\n",
        "RUN echo hello\\\n  # comment between continuation\n  world\n",
        "HEALTHCHECK NONE\n",
        "ONBUILD COPY . /app\n",
    ];
    for case in valid_cases {
        let tree = parse_dockerfile(case);
        assert!(
            !tree.root().has_error(),
            "expected valid Dockerfile, got {} errors for:\n{case}",
            tree.statistics().errors
        );
    }

    let invalid_cases = [
        "CMD [\"echo\", \"unterminated\"\n",
        "CMD [\"echo\", \"look ma, no quote!]\n",
        "CMD [ \"echo\", [ \"nested json\" ] ]\n",
        "HEALTHCHECK\n",
        "UNKNOWN_INSTRUCTION foo\n",
    ];
    for case in invalid_cases {
        let tree = parse_dockerfile(case);
        assert!(
            tree.root().has_error(),
            "expected syntax error for malformed Dockerfile:\n{case}"
        );
    }
}

#[test]
fn dockerfile_image_roundtrip_incremental_and_parallel() {
    let source = include_str!("../../../grammars/dockerfile/corpus/valid.Dockerfile");
    let builtin = Language::dockerfile();
    let image = builtin.to_bytes();
    let loaded = PrecompiledGrammar::from_bytes(&image).unwrap();
    let t1 = Parser::new(builtin).parse(source).unwrap();
    let t2 = Parser::new(loaded.language()).parse(source).unwrap();
    assert_eq!(t1.nodes(), t2.nodes());

    let offset = source.find("8080/tcp").unwrap();
    let edited = format!("{}9090{}", &source[..offset], &source[offset + 4..]);
    let mut parser = Parser::new(builtin);
    parser.parse(source).unwrap();
    let reparsed = parser
        .reparse(
            &edited,
            Edit {
                start_byte: offset as u32,
                old_end_byte: (offset + 4) as u32,
                new_end_byte: (offset + 4) as u32,
            },
        )
        .unwrap();
    let fresh = Parser::new(builtin).parse(&edited).unwrap();
    assert!(!reparsed.root().has_error());
    assert_eq!(reparsed.nodes(), fresh.nodes());

    let inputs = vec![source, edited.as_str(), "FROM alpine:3.20\n"];
    let mut par = ParallelParser::with_config(builtin, ParallelConfig::default());
    for res in par.parse_all(&inputs) {
        assert!(!res.unwrap().root().has_error());
    }
}

#[test]
fn dockerfile_capacity_guards_utf8_and_sequential_reparses() {
    let corpus = include_str!("../../../grammars/dockerfile/corpus/valid.Dockerfile");
    assert_capacity_guards(Language::dockerfile(), corpus);

    let utf8_and_heredoc = "\
# UTF-8 comment: 日本語 🐳
FROM alpine:3.20 AS stage_one
LABEL maintainer=\"héllo@example.com\" desc=\"🚀 build\"
COPY <<\"EOF\" /etc/motd
Welcome — 世界
EOF
RUN echo \"αβγ\" && printf '%s\\n' ok
";
    let tree = parse_dockerfile(utf8_and_heredoc);
    assert!(
        !tree.root().has_error(),
        "UTF-8 / heredoc Dockerfile had {} errors",
        tree.statistics().errors
    );

    // Sequential multi-edit incremental reparse.
    let mut parser = Parser::new(Language::dockerfile());
    let s0 = "FROM alpine:3.20\nEXPOSE 8080\nCMD [\"/app\"]\n";
    parser.parse(s0).unwrap();
    let pos = s0.find("8080").unwrap();
    let s1 = format!("{}8443/tcp{}", &s0[..pos], &s0[pos + 4..]);
    let t1 = parser
        .reparse(
            &s1,
            Edit {
                start_byte: pos as u32,
                old_end_byte: (pos + 4) as u32,
                new_end_byte: (pos + 8) as u32,
            },
        )
        .unwrap();
    assert_eq!(
        t1.nodes(),
        Parser::new(Language::dockerfile())
            .parse(&s1)
            .unwrap()
            .nodes()
    );

    let s2 = format!("{}80{}", &s1[..pos], &s1[pos + 8..]);
    let t2 = parser
        .reparse(
            &s2,
            Edit {
                start_byte: pos as u32,
                old_end_byte: (pos + 8) as u32,
                new_end_byte: (pos + 2) as u32,
            },
        )
        .unwrap();
    assert_eq!(
        t2.nodes(),
        Parser::new(Language::dockerfile())
            .parse(&s2)
            .unwrap()
            .nodes()
    );
}
