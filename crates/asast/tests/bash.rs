use asast::{Edit, Language, Limits, Parser};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::Write,
    process::{Command, Stdio},
};

const COMMANDS: &str = include_str!("../../../grammars/bash/corpus/commands.bash");
const MANIFEST: &str = include_str!("../../../grammars/bash/corpus/manifest.tsv");

mod common;
use common::assert_tree;

#[test]
fn corpus_has_exactly_1000_unique_cases_in_25_families() {
    let commands: Vec<_> = COMMANDS.lines().collect();
    assert_eq!(commands.len(), 1_000);
    assert_eq!(commands.iter().collect::<BTreeSet<_>>().len(), 1_000);
    assert!(commands.iter().all(|line| !line.trim().is_empty()));
    assert_eq!(MANIFEST.lines().next(), Some("id\tfamily"));
    let mut families = BTreeMap::new();
    for (index, line) in MANIFEST.lines().skip(1).enumerate() {
        let (id, family) = line.split_once('\t').expect("manifest columns");
        assert_eq!(id, format!("{:04}", index + 1));
        *families.entry(family).or_insert(0) += 1;
    }
    assert_eq!(MANIFEST.lines().count(), 1_001);
    assert_eq!(families.len(), 25);
    assert!(families.values().all(|&count| count == 40));
}

#[test]
fn assembly_parser_accepts_all_1000_bash_commands() {
    let mut parser = Parser::new(Language::bash());
    for (index, source) in COMMANDS.lines().enumerate() {
        let tree = parser
            .parse(source)
            .unwrap_or_else(|error| panic!("case {:04}: {source}\n{error}", index + 1));
        assert_eq!(
            tree.statistics().errors,
            0,
            "case {:04}: {source}\n{}",
            index + 1,
            tree.sexp()
        );
        assert!(!tree.root().has_error(), "case {:04}: {source}", index + 1);
        assert_tree(&tree);
    }
}

#[test]
fn bash_syntax_checker_accepts_each_of_the_1000_commands_without_execution() {
    for (index, source) in COMMANDS
        .lines()
        .chain(std::iter::once(include_str!(
            "../../../grammars/bash/corpus/regressions.bash"
        )))
        .enumerate()
    {
        // Clear BASH_ENV and inherited shell hooks. -n disables command execution.
        let mut child = Command::new("bash")
            .env_clear()
            .args(["--noprofile", "--norc", "-O", "extglob", "-n"])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .expect("Bash is required for syntax-only corpus verification");
        writeln!(child.stdin.take().unwrap(), "{source}").unwrap();
        let output = child.wait_with_output().unwrap();
        assert!(
            output.status.success(),
            "Bash rejected case {:04}: {source}\n{}",
            index + 1,
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn whole_corpus_parses_as_one_script() {
    let mut parser = Parser::with_limits(
        Language::bash(),
        Limits {
            nodes: 262_144,
            stack: 32_768,
            tokens: 131_072,
        },
    );
    let tree = parser.parse(COMMANDS).unwrap();
    assert_eq!(tree.statistics().errors, 0);
    assert!(!tree.root().has_error());
    assert_tree(&tree);
}

#[test]
fn common_syntax_and_multiline_scripts() {
    let mut parser = Parser::new(Language::bash());
    for source in [
        "",
        " \t\n",
        "# comment only\n",
        "echo foo#bar # comment\n",
        "echo a\"b\"'c' escaped\\ word \"$HOME\" '${literal}'",
        "NAME=value env printf '%s\\n' \"${NAME:-fallback}\"",
        "printf '%s\\n' \"${1}\" \"${10}\" \"${@}\" \"${?}\" \"${HOME:-}\"",
        "printf '%s\\n' \"${1:0:-4}\" \"${value: -2:-1}\"",
        "printf '%s\\n' one | cat && echo ok || echo fail",
        "if true; then\n echo yes\nelif false; then\n echo maybe\nelse\n echo no\nfi\n",
        "for item in alpha beta; do\n printf '%s\\n' \"$item\"\ndone\n",
        "while false; do\n echo unused\ndone\n",
        "f() { echo ok; }\nf\n",
        "(echo one; echo two) > output.txt\n",
        "{ echo one; echo two; } 2>errors.log\n",
        "echo one \\\ntwo\n",
        "[[ -x \"$HOME/bin/tool\" && \"$HOME\" ]]",
        "[[\n -x \"$HOME/bin/tool\" &&\n \"$HOME\"\n ]]",
        "printf '%s\\n' \"^origin$\"",
        "[[ source.txt -nt output.txt || source.txt -ef output.txt ]]",
        "[ \"$status\" = ready ] && [ \"$status\" != failed ]",
        "printf '%s\\n' \"${items[COMP_CWORD]}\" \"${items[@]}\" \"${#items[@]}\"",
        "printf '%s\\n' \"${COMP_WORDBREAKS/\\:/}\" \"${HOME%/*}\" \"${HOME##*/}\"",
        "case word in first|second) echo one; echo two; ;; *) ;; esac",
        "case word in (first|second)\n echo one\n echo two\n ;;\nesac\n",
        "case word in esac",
        "function example.name() { echo ok; }",
        "output=$(printf '%s\\n' first | head -n 1)",
        "echo $(printf '%s\\n' second)",
        "output=$(echo $(printf '%s\\n' nested))",
        "output=$(if true; then echo first; else echo second; fi)",
        "output=\"$(printf '%s\\n' first | head -n 1)\"",
        "echo \"$(printf '%s\\n' second)\"",
        "output=\"$(echo $(printf '%s\\n' nested))\"",
        "COMPREPLY=()",
        "commands=(first \"second value\" $(printf '%s\\n' third))",
        "commands=(\n first\n second\n)",
        "[[ -e $(command -v bash) ]]",
        "source <(printf '%s\\n' commands)",
        "printf '%s\\n' value > >(cat)",
        "read -r line <<< \"$HOME\"",
        "printf '%s\\n' \"${items[$index]}\"",
        "for item; do echo \"$item\"; done",
        "function example-name-() { echo ok; }",
        "example() { echo ok; } \\\n && echo ready",
        "echo first \\\n || echo second",
        "select item in first second; do echo \"$item\"; done",
        "local times=n=$COLUMNS tz",
        "[ ! -f \"$HOME/file\" ]",
        "[[ \"$value\" == *= ]]",
    ] {
        let tree = parser.parse(source).unwrap();
        assert_eq!(tree.statistics().errors, 0, "{source:?}\n{}", tree.sexp());
        assert_tree(&tree);
    }
}

#[test]
fn substitutions_keep_command_bodies_in_the_tree() {
    let source = "result=$(printf '%s' first | cat); echo \"$(echo second)\"";
    let language = Language::bash();
    let tree = Parser::new(language).parse(source).unwrap();
    assert_eq!(tree.statistics().errors, 0);
    for text in ["printf '%s' first", "cat", "echo second"] {
        assert!(tree.nodes().iter().any(|node| {
            language.symbol_name(node.symbol) == Some("simple_command")
                && &source[node.start_byte as usize..node.end_byte as usize] == text
        }));
    }
    assert!(
        tree.nodes()
            .iter()
            .any(|node| { language.symbol_name(node.symbol) == Some("command_substitution") })
    );
    assert_tree(&tree);
}

#[test]
fn malformed_commands_report_errors() {
    let mut parser = Parser::new(Language::bash());
    for source in [
        "echo 'unterminated",
        "echo \"unterminated",
        "echo hi &&",
        "| cat",
        "echo >",
        "if true; then echo missing",
        "for x in a; do echo missing",
        "(echo open",
        "{ echo open;",
        "echo hi || || cat",
        "echo trailing\\",
        "[[ value -nt ]]",
        "case word in first|) echo bad ;; esac",
        "case word in first) echo bad esac",
        "echo \"${items[}\"",
        "output=$(echo first",
        "echo $(echo nested &&)",
        "output=\"$(echo first) ",
        "echo \"$(echo first\"",
        "commands=(first second",
        "commands=(first | second)",
        "source <(echo missing",
        "read -r line <<<",
    ] {
        let tree = parser.parse(source).unwrap();
        assert!(
            tree.root().has_error(),
            "accepted malformed input: {source}"
        );
        assert!(tree.statistics().errors > 0);
        assert_tree(&tree);
    }
}

#[test]
fn command_structure_and_word_boundaries_are_visible_in_the_ast() {
    let language = Language::bash();
    let source = "NAME=value printf '%s\\n' a\"b\"'c' | cat >>out.log 2>&1 && echo ok";
    let tree = Parser::new(language).parse(source).unwrap();
    assert!(!tree.root().has_error());
    for kind in [
        "simple_command",
        "pipeline",
        "and_or",
        "redirect",
        "assignment",
    ] {
        assert!(
            tree.nodes()
                .iter()
                .any(|node| language.symbol_name(node.symbol) == Some(kind)),
            "missing node kind {kind}: {}",
            tree.sexp()
        );
    }
    assert!(
        tree.nodes().iter().any(|node| {
            language.symbol_name(node.symbol) == Some("word")
                && &source[node.start_byte as usize..node.end_byte as usize] == "a\"b\"'c'"
        }),
        "adjacent quoted parts must remain one word"
    );
    assert_tree(&tree);
}

#[test]
fn bash_reparse_matches_fresh_tree() {
    let mut parser = Parser::new(Language::bash());
    let old = "printf '%s\\n' alpha | cat && echo complete\n";
    let new = "printf '%s\\n' beta | cat && echo complete\n";
    let start = old.find("alpha").unwrap();
    parser.parse(old).unwrap();
    let changed = parser
        .reparse(
            new,
            Edit {
                start_byte: start as u32,
                old_end_byte: (start + 5) as u32,
                new_end_byte: (start + 4) as u32,
            },
        )
        .unwrap();
    let fresh = Parser::new(Language::bash()).parse(new).unwrap();
    assert!(changed.statistics().reused_tokens > 0);
    assert_eq!(changed.nodes(), fresh.nodes());
    assert!(!changed.root().has_error());
    assert_tree(&changed);
}

#[test]
fn structured_words_keep_nested_quotes_parameters_and_commands() {
    let source = r##"value=pre"${HOME:-${ROOT:-"/tmp root"}}"'suffix'$(printf '%s' tail)
printf '%s\n' "${items[$index]:-$(echo "${OTHER:-ready}")}" a"b"'c' "${path//old/$new}" "a"#suffix ${HOME}#tail
"##;
    let language = Language::bash();
    let tree = Parser::new(language).parse(source).unwrap();
    assert_eq!(tree.statistics().errors, 0, "{}", tree.sexp());
    for (kind, text) in [
        ("parameter_expansion", r#"${HOME:-${ROOT:-"/tmp root"}}"#),
        ("parameter_expansion", r#"${ROOT:-"/tmp root"}"#),
        ("double_quoted_string", "\"/tmp root\""),
        ("single_quoted_string", "'suffix'"),
        ("simple_command", "printf '%s' tail"),
        ("parameter_index", "[$index]"),
        ("command_substitution", "$(echo \"${OTHER:-ready}\")"),
        ("word", "a\"b\"'c'"),
        ("parameter_expansion", "${path//old/$new}"),
        ("word", "\"a\"#suffix"),
        ("word", "${HOME}#tail"),
    ] {
        assert!(
            tree.nodes().iter().any(|node| {
                language.symbol_name(node.symbol) == Some(kind)
                    && &source[node.start_byte as usize..node.end_byte as usize] == text
            }),
            "missing {kind}: {text}\n{}",
            tree.sexp()
        );
    }
    assert_tree(&tree);
    // This is a trusted fixture. Bash checks syntax without executing commands.
    let mut child = Command::new("bash")
        .env_clear()
        .args(["--noprofile", "--norc", "-n"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(source.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    for source in [
        "echo ${name:-${other}",
        "echo \"${name:-\"open}\"",
        "echo prefix$(echo nested",
        "echo ${}",
        "echo ${name[}",
        "echo \"$(echo first\"",
    ] {
        let tree = Parser::new(language).parse(source).unwrap();
        assert!(tree.root().has_error(), "accepted {source}");
        assert_tree(&tree);
    }
}

#[test]
fn arithmetic_modes_keep_precedence_nested_groups_and_for_headers() {
    let source = r#"count=$((1 + 2 * 3))
power=$((2 ** 3 ** 2))
mixed=$((((${duration:-${SECONDS}} - 1) % 12) + 144))
if ((count >= 1 && count < 20)); then ((count += 1)); fi
for ((i = 0; i < ${#values[@]}; ++i)); do echo "${values[$((i + 1))]}"; done
prefix="${!BASH_IT@}"; slice="${value:${offset}:2}"; nested="${BASH_SOURCE[${#BASH_SOURCE[@]} - 1]}"
base=$((10#${value})); empty=$(()); array=$((values[i+1] * 2))
quoted=$(("$count" - 10))
"#;
    let language = Language::bash();
    let tree = Parser::new(language).parse(source).unwrap();
    assert_eq!(tree.statistics().errors, 0, "{}", tree.sexp());
    for (kind, text) in [
        ("arithmetic_expansion", "$((1 + 2 * 3))"),
        ("arithmetic_multiplicative", "2 * 3"),
        ("arithmetic_power", "3 ** 2"),
        ("arithmetic_assignment", "count += 1"),
        (
            "arithmetic_for_header",
            "((i = 0; i < ${#values[@]}; ++i)); ",
        ),
        ("arithmetic_expansion", "$((i + 1))"),
        ("parameter_expansion", "${!BASH_IT@}"),
        ("parameter_slice", ":${offset}:2"),
    ] {
        assert!(
            tree.nodes().iter().any(|node| {
                language.symbol_name(node.symbol) == Some(kind)
                    && &source[node.start_byte as usize..node.end_byte as usize] == text
            }),
            "missing {kind}: {text}\n{}",
            tree.sexp()
        );
    }
    assert_tree(&tree);
    let mut child = Command::new("bash")
        .env_clear()
        .args(["--noprofile", "--norc", "-n"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(source.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    for source in [
        "echo $((1 +))",
        "((1 + 2)",
        "for ((i=0; i<2)); do echo bad; done",
        "echo $((values[]))",
        "echo $((1=2))",
    ] {
        let tree = Parser::new(language).parse(source).unwrap();
        assert!(tree.root().has_error(), "accepted {source}");
        assert_tree(&tree);
    }
    let original = "echo $(((1 + ${n:-2}) * 3)) next";
    let mut parser = Parser::new(language);
    for offset in 0..=original.len() {
        for replacement in ["", "x", "(", ")", "$", "{", "}", ";", "+", " "] {
            parser.parse(original).unwrap();
            let end = (offset + 1).min(original.len());
            let mut changed = original.to_owned();
            changed.replace_range(offset..end, replacement);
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
            let fresh = Parser::new(language).parse(&changed).unwrap();
            assert_eq!(
                incremental.nodes(),
                fresh.nodes(),
                "{offset} {replacement:?}"
            );
            assert_eq!(incremental.statistics().errors, fresh.statistics().errors);
            assert_tree(&incremental);
        }
    }
}

#[test]
fn regex_operands_keep_groups_classes_and_expansion_subtrees() {
    let source = r#"[[ "$line" =~ ^([[:lower:]][[:alnum:]_]*|${name:-$(printf '%s' other)})$ && -n "$line" ]]
[[ "$line" =~ '-F'[[:space:]]([[:alnum:]_]+)[[:space:]] ]]
[[ "$line" =~ [$chars] || "$line" =~ (^|:)"${HOME}"($|:) ]]
result=$(if [[ $value =~ ^[0-9]+$ ]]; then echo yes; fi)
"#;
    let language = Language::bash();
    let tree = Parser::new(language).parse(source).unwrap();
    assert_eq!(tree.statistics().errors, 0, "{}", tree.sexp());
    assert_tree(&tree);
    for (kind, text) in [
        ("regex_group", "([[:alnum:]_]+)"),
        ("regex_character_class", "[[:space:]]"),
        ("regex_character_class", "[$chars]"),
        ("regex_pattern", "(^|:)\"${HOME}\"($|:)"),
        ("parameter_expansion", "${name:-$(printf '%s' other)}"),
        ("simple_command", "printf '%s' other"),
    ] {
        assert!(
            tree.nodes().iter().any(|node| {
                language.symbol_name(node.symbol) == Some(kind)
                    && &source[node.start_byte as usize..node.end_byte as usize] == text
            }),
            "missing {kind}: {text}\n{}",
            tree.sexp()
        );
    }
    let mut child = Command::new("bash")
        .env_clear()
        .args(["--noprofile", "--norc", "-n"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(source.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    for source in [
        "[[ x =~ ]]",
        "[[ x =~ (a|b ]]",
        "[[ x =~ [abc ]]",
        "[[ x =~ ${name:-} && ]]",
        "[[ x =~ a b ]]",
    ] {
        let tree = Parser::new(language).parse(source).unwrap();
        assert!(tree.root().has_error(), "accepted {source}");
        assert_tree(&tree);
    }
    let original = r#"echo $(if [[ $x =~ ^(${name:-x}|[[:digit:]])$ ]]; then echo yes; fi) next"#;
    let mut parser = Parser::new(language);
    for offset in 0..=original.len() {
        for replacement in ["", "x", " ", "[", "]", "(", ")", "$", "{", "}", "\"", "|"] {
            parser.parse(original).unwrap();
            let end = (offset + 1).min(original.len());
            let mut changed = original.to_owned();
            changed.replace_range(offset..end, replacement);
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
            let fresh = Parser::new(language).parse(&changed).unwrap();
            assert_eq!(
                incremental.nodes(),
                fresh.nodes(),
                "{offset} {replacement:?}"
            );
            assert_eq!(incremental.statistics().errors, fresh.statistics().errors);
            assert_tree(&incremental);
        }
    }
}

#[test]
fn glob_comparisons_index_parts_and_subshell_functions_keep_nodes() {
    let source = r#"[[ $value == @(${pattern}|+(other|last)) && $a < $b || $b > $a ]]
echo ${values[$RANDOM % ${#values[@]}]} 2>out >file <input
function find-parent() ( echo "$HOME"; )
"#;
    let language = Language::bash();
    let tree = Parser::new(language).parse(source).unwrap();
    assert_eq!(tree.statistics().errors, 0, "{}", tree.sexp());
    for (kind, text) in [
        ("extended_glob", "@(${pattern}|+(other|last))"),
        ("extended_glob", "+(other|last)"),
        ("parameter_index", "[$RANDOM % ${#values[@]}]"),
        ("subshell", "( echo \"$HOME\"; )"),
        ("redirect", "2>out"),
        ("redirect", ">file"),
        ("redirect", "<input"),
    ] {
        assert!(
            tree.nodes().iter().any(|node| {
                language.symbol_name(node.symbol) == Some(kind)
                    && &source[node.start_byte as usize..node.end_byte as usize] == text
            }),
            "missing {kind}: {text}"
        );
    }
    assert_tree(&tree);
    let mut child = Command::new("bash")
        .env_clear()
        .args(["--noprofile", "--norc", "-O", "extglob", "-n"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(source.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    for source in [
        "[[ $x == @(a|b ]]",
        "[[ $x < ]]",
        "function f() ( echo missing",
    ] {
        let tree = Parser::new(language).parse(source).unwrap();
        assert!(tree.root().has_error(), "accepted {source}");
        assert_tree(&tree);
    }
}

#[test]
fn heredocs_keep_literal_text_and_nested_expansion_nodes() {
    let source = include_str!("../../../grammars/bash/corpus/heredocs.bash");
    let language = Language::bash();
    let tree = Parser::new(language).parse(source).unwrap();
    assert_eq!(tree.statistics().errors, 0, "{}", tree.sexp());
    assert_tree(&tree);
    for (kind, text) in [
        ("heredoc_header", "<< UNIQUE_END"),
        ("heredoc_close", "UNIQUE_END"),
        ("heredoc_close", "\tTAB_END"),
        ("heredoc_text", "UNIQUE_END_suffix"),
        (
            "heredoc_literal_text",
            "literal $HOME ${not_expanded} $(not_a_command) \"quotes\"",
        ),
        ("parameter_expansion", "${name:-$(printf '%s' nested)}"),
        ("simple_command", "printf '%s' nested"),
        ("arithmetic_expansion", "$((1 + 2))"),
    ] {
        assert!(
            tree.nodes().iter().any(|node| {
                language.symbol_name(node.symbol) == Some(kind)
                    && &source[node.start_byte as usize..node.end_byte as usize] == text
            }),
            "missing {kind}: {text}"
        );
    }
    let mut child = Command::new("bash")
        .env_clear()
        .args(["--noprofile", "--norc", "-n"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(source.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    for source in [
        "cat << TAG\nmissing\n",
        "cat << TAG\nTAGsuffix\n",
        "cat << TAG\n TAG\n",
    ] {
        let tree = Parser::new(language).parse(source).unwrap();
        assert!(tree.root().has_error(), "accepted {source}");
        assert_tree(&tree);
    }
    let base = "cat << 'TAG'\nTAGsuffix\n$literal\nTAG\necho next";
    let mut parser = Parser::new(language);
    for offset in 0..=base.len() {
        for replacement in ["", "X", "\n", "\t", "'", "$", "TAG"] {
            parser.parse(base).unwrap();
            let end = (offset + 1).min(base.len());
            let mut changed = base.to_owned();
            changed.replace_range(offset..end, replacement);
            let reused = parser.reparse(
                &changed,
                Edit {
                    start_byte: offset as u32,
                    old_end_byte: end as u32,
                    new_end_byte: (offset + replacement.len()) as u32,
                },
            );
            let fresh = Parser::new(language).parse(&changed);
            match (reused, fresh) {
                (Ok(reused), Ok(fresh)) => {
                    assert_eq!(reused.nodes(), fresh.nodes(), "{offset} {replacement:?}");
                    assert_eq!(reused.statistics().errors, fresh.statistics().errors);
                    assert_tree(&reused);
                }
                (Err(reused), Err(fresh)) => assert_eq!(reused.to_string(), fresh.to_string()),
                _ => panic!("status differs at {offset} {replacement:?}"),
            }
        }
    }
}

#[test]
fn structured_word_edits_replay_mode_actions() {
    let source = r#"echo "${name:-$(printf '%s' "${other:-fallback}")}" next"#;
    let language = Language::bash();
    let mut parser = Parser::new(language);
    for offset in 0..=source.len() {
        for replacement in ["", "x", "'", "\"", "$", "{", "}", "(", ")", " ", "\\"] {
            parser.parse(source).unwrap();
            let end = (offset + 1).min(source.len());
            let mut changed = source.to_owned();
            changed.replace_range(offset..end, replacement);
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
            let fresh = Parser::new(language).parse(&changed).unwrap();
            assert_eq!(
                incremental.nodes(),
                fresh.nodes(),
                "offset {offset}, {replacement:?}"
            );
            assert_eq!(incremental.statistics().errors, fresh.statistics().errors);
            assert_tree(&incremental);
        }
    }
}
