use ironoak::{Edit, Language, Parser, PrecompiledGrammar};

mod common;
use common::assert_tree;

const REGRESSIONS: &str = include_str!("../../../grammars/bash/corpus/regressions.bash");

fn assert_spans(tree: &ironoak::Tree<'_>, language: Language<'_>, expected: &[(&str, &str)]) {
    for &(kind, text) in expected {
        assert!(
            tree.nodes().iter().any(|node| {
                language.symbol_name(node.symbol) == Some(kind)
                    && &tree.source()[node.start_byte as usize..node.end_byte as usize] == text
            }),
            "missing {kind}: {text}"
        );
    }
}

#[test]
fn leading_subshells_keep_commands_separate_from_arithmetic() {
    let language = Language::bash();
    for source in [
        "out=$((run status --flag ${flags} || run status) | summarize)",
        "echo \"$((run status) | cat)tail\"",
        "echo ${value:-$((run status) | cat)}",
        "echo $(echo $((run status) | cat))",
        "echo $((foo + bar) | cat)",
    ] {
        let tree = Parser::new(language).parse(source).unwrap();
        assert_eq!(tree.statistics().errors, 0, "{source}\n{}", tree.sexp());
        assert_tree(&tree);
        assert!(
            tree.nodes()
                .iter()
                .any(|node| language.symbol_name(node.symbol) == Some("subshell"))
        );
        assert!(
            !tree
                .nodes()
                .iter()
                .any(|node| language.symbol_name(node.symbol) == Some("arithmetic_expansion"))
        );
    }
    let source = "out=$((run status) | summarize)";
    let tree = Parser::new(language).parse(source).unwrap();
    assert_spans(
        &tree,
        language,
        &[
            ("subshell_substitution_open", "$("),
            ("command_substitution", "$((run status) | summarize)"),
            ("subshell", "(run status)"),
            ("simple_command", "run status"),
            ("simple_command", "summarize"),
        ],
    );
    for source in [
        "echo $((1 + 2))",
        "echo $(((x + 2) * (y - 1)))",
        "echo $((foo + bar))",
    ] {
        let tree = Parser::new(language).parse(source).unwrap();
        assert_eq!(tree.statistics().errors, 0, "{source}\n{}", tree.sexp());
        assert!(
            tree.nodes()
                .iter()
                .any(|node| language.symbol_name(node.symbol) == Some("arithmetic_expansion"))
        );
        assert!(
            !tree
                .nodes()
                .iter()
                .any(|node| language.symbol_name(node.symbol) == Some("command_substitution"))
        );
        assert_tree(&tree);
    }
    for source in [
        "out=$((run status)",
        "out=$((run status) |)",
        "out=$((foo + ))",
        "out=$((run status))",
    ] {
        let tree = Parser::new(language).parse(source).unwrap();
        assert!(tree.root().has_error(), "accepted {source}");
        assert_tree(&tree);
    }
}

#[test]
fn dataset_syntax_keeps_complete_image_and_edit_trees() {
    let builtin = Language::bash();
    let image = PrecompiledGrammar::from_bytes(&builtin.to_bytes()).unwrap();
    let loaded = image.language();
    let original = Parser::new(builtin).parse(REGRESSIONS).unwrap();
    let restored = Parser::new(loaded).parse(REGRESSIONS).unwrap();
    assert_eq!(original.statistics().errors, 0, "{}", original.sexp());
    assert_eq!(original.nodes(), restored.nodes());
    assert_eq!(original.statistics(), restored.statistics());
    assert_tree(&original);
    assert_tree(&restored);
    for source in [
        "out=$((run status) | summarize)",
        "echo \"pre`printf x`post\"",
        "echo \"${values[@]::CWORD+1}\"",
        "case x in x) echo x; esac",
    ] {
        let mut parser = Parser::new(loaded);
        for offset in 0..=source.len() {
            let end = (offset + 1).min(source.len());
            for replacement in ["", "x", " ", "`", "$", "(", ")", "}", ";", "\""] {
                parser.parse(source).unwrap();
                let changed = format!("{}{}{}", &source[..offset], replacement, &source[end..]);
                let incremental = parser
                    .reparse(
                        &changed,
                        Edit {
                            start_byte: offset as u32,
                            old_end_byte: end as u32,
                            new_end_byte: (offset + replacement.len()) as u32,
                        },
                    )
                    .unwrap();
                let fresh = Parser::new(loaded).parse(&changed).unwrap();
                assert_eq!(
                    incremental.nodes(),
                    fresh.nodes(),
                    "{offset} {replacement:?}: {source}"
                );
                assert_eq!(incremental.statistics().errors, fresh.statistics().errors);
                assert_tree(&incremental);
            }
        }
    }
}

#[test]
fn final_case_arms_and_adjacent_globs_parse_without_source_changes() {
    let language = Language::bash();
    for source in [
        "case x in x) echo yes\nesac\n",
        "case x in x) echo yes ;; *) esac\n",
        "case x in (x) ;; (*) echo last; esac\n",
        "case x in plugin::@(disable|enable|load)) echo found ;; esac\n",
        "case x in {) echo brace ;; if|then|else) echo keyword; esac\n",
        "case x in \\(\\)) : skip parens of shell function definition ;; {) : skip start of shell helper function ;; esac\n",
        "printf '%s\\n' if then else fi function case esac { } select\n",
        "locations=({\"$CUSTOM\",\"$ROOT\"}/lib/\"$name\".{bash,sh})\n",
        "items=(if then else fi { } ! select)\n",
        "printf '%s\\n' a*b?c+prefix@(one|two) suffix!word\n",
    ] {
        let tree = Parser::new(language).parse(source).unwrap();
        assert_eq!(tree.statistics().errors, 0, "{source}\n{}", tree.sexp());
        assert_tree(&tree);
    }
    for source in [
        "case x in x) echo missing\n",
        "case x in x echo bad ;; esac\n",
    ] {
        let tree = Parser::new(language).parse(source).unwrap();
        assert!(tree.root().has_error(), "accepted {source}");
        assert_tree(&tree);
    }
}

#[test]
fn parameter_lengths_indices_and_additive_slices_keep_nested_nodes() {
    let language = Language::bash();
    let source = r#"echo "${#@}" "${#*}" "${#1}"
echo "${values[@]::CWORD+1}" "${word::point - ${#space}}" "${word::-1}"
echo "${values[@]:0:${#values[@]}-1}" "${values[$index,${SOURCE[1]},${LINE[0]}]:-0}"
echo "${var,}" "${var,,}" "${var^}" "${var^^[a-z]}"
"#;
    let tree = Parser::new(language).parse(source).unwrap();
    assert_eq!(tree.statistics().errors, 0, "{}", tree.sexp());
    assert_tree(&tree);
    assert_spans(
        &tree,
        language,
        &[
            ("parameter_expansion", "${#@}"),
            ("parameter_expansion", "${#space}"),
            ("parameter_index", "[$index,${SOURCE[1]},${LINE[0]}]"),
            ("parameter_slice_value", "CWORD+1"),
            ("parameter_slice_value", "${#values[@]}-1"),
            ("parameter_operation", ",,"),
            ("parameter_operation", "^^[a-z]"),
        ],
    );
}

#[test]
fn guarded_completion_expansions_keep_flags_targets_and_filter_parts() {
    let language = Language::bash();
    let source = "unset ${(M)${(k)parameters[@]}:#__gitcomp_builtin_*} 2>/dev/null\n";
    let tree = Parser::new(language).parse(source).unwrap();
    assert_eq!(tree.statistics().errors, 0, "{}", tree.sexp());
    assert_tree(&tree);
    assert_spans(
        &tree,
        language,
        &[
            ("parameter_flags", "(M)"),
            ("parameter_flags", "(k)"),
            ("parameter_expansion", "${(k)parameters[@]}"),
            ("parameter_pattern_filter", ":#__gitcomp_builtin_*"),
        ],
    );
    for source in ["unset ${(Mparameters}", "unset ${(M)${(k)parameters[@]}"] {
        let tree = Parser::new(language).parse(source).unwrap();
        assert!(tree.root().has_error(), "accepted {source}");
        assert_tree(&tree);
    }
}

#[test]
fn backticks_keep_command_trees_and_restore_enclosing_word_modes() {
    let language = Language::bash();
    for source in [
        "case `uname` in Darwin|FreeBSD) echo yes ;; *) echo no; esac\n",
        "exist=`ps aux | grep $user@$host | grep 22`\n",
        r#"echo "prefix`printf '%s' "$(echo nested)"`suffix" "${value:-`printf fallback`}""#,
        "out=`(echo one; echo two) | cat`\n",
        "out=`case x in x) printf yes; esac`\n",
        "out=`printf x # trailing comment`\n",
        r#"out=`printf x # protected \` end`"#,
        "out=`printf x # continued \\\ncomment`\n",
        "echo '`literal`' escaped\\`literal\\`\n",
    ] {
        let tree = Parser::new(language).parse(source).unwrap();
        assert_eq!(tree.statistics().errors, 0, "{source}\n{}", tree.sexp());
        assert_tree(&tree);
    }
    let source = "exist=`ps aux | grep $user@$host | grep 22`\n";
    let tree = Parser::new(language).parse(source).unwrap();
    assert_spans(
        &tree,
        language,
        &[
            (
                "command_substitution",
                "`ps aux | grep $user@$host | grep 22`",
            ),
            ("simple_command", "ps aux"),
            ("simple_command", "grep $user@$host"),
            ("variable_expansion", "$host"),
        ],
    );
    for source in [
        "echo `printf x",
        "echo \"`printf x\"",
        "echo `(printf x`",
        "echo `if true; then echo x`",
        "echo `printf x |`",
        "echo `case x in x) echo ok; `",
    ] {
        let tree = Parser::new(language).parse(source).unwrap();
        assert!(tree.root().has_error(), "accepted {source}");
        assert_tree(&tree);
    }
}
