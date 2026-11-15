//! Generate syntax-only Bash cases. Never execute the generated commands.

use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::io;
use std::path::Path;
use std::process::ExitCode;

const VARIANTS_PER_FAMILY: usize = 40;
const COMMAND_COUNT: usize = 1000;

struct Family {
    name: &'static str,
    templates: [&'static str; 8],
}

// Each template has five variants. IDs also vary names, values, and paths.
const FAMILIES: [Family; 25] = [
    Family {
        name: "simple",
        templates: [
            r#"echo record_@ID@ alpha beta"#,
            r#"printf '%s\n' item_@ID@"#,
            r#"command printf '%s:%s\n' item_@ID@ ready"#,
            r#"builtin printf '%s\n' data_@ID@"#,
            r#"type command_@ID@"#,
            r#"cd ./directory_@ID@"#,
            r#"echo ready_@ID@ # simple command comment"#,
            r#"printf '%s\n' token_@ID@ # trailing token-boundary comment"#,
        ],
    },
    Family {
        name: "single_quote",
        templates: [
            r#"printf '%s\n' 'plain @ID@'"#,
            r#"echo 'spaces @ID@ stay together'"#,
            r#"printf '%s\n' '$HOME literal @ID@'"#,
            r#"echo 'hash # literal @ID@'"#,
            r#"printf '%s\n' 'pipe | literal @ID@'"#,
            r#"echo 'ampersand & literal @ID@'"#,
            r#"printf '%s\n' '' 'empty and @ID@'"#,
            r#"printf '%s:%s\n' 'left @ID@' 'right @ID@'"#,
        ],
    },
    Family {
        name: "double_quote",
        templates: [
            r#"printf "%s\n" "plain @ID@""#,
            r#"echo "home $HOME item_@ID@""#,
            r#"printf '%s\n' "user $USER item_@ID@""#,
            r#"echo "path ${HOME} item_@ID@""#,
            r#"printf '%s\n' "status $? item_@ID@""#,
            r#"echo "first $1 item_@ID@""#,
            r#"printf '%s\n' "all $@ item_@ID@""#,
            r#"echo "process $$ item_@ID@""#,
        ],
    },
    Family {
        name: "mixed_quote",
        templates: [
            r#"echo pre"middle @ID@"post"#,
            r#"printf '%s\n' pre'single @ID@'post"#,
            r#"echo 'left@ID@'"right""#,
            r#"printf '%s\n' item_@ID@"$HOME""#,
            r#"echo "front @ID@"' tail'"#,
            r#"printf '%s\n' raw' mid '"end_@ID@""#,
            r#"echo ""'label @ID@'suffix"#,
            r#"printf '%s\n' path_@ID@"/"${USER}"#,
        ],
    },
    Family {
        name: "escaped_word",
        templates: [
            r#"echo escaped\ space_@ID@"#,
            r#"printf '%s\n' two\ words_@ID@"#,
            r#"echo first_@ID@\ second\ third"#,
            r#"printf '%s:%s\n' left\ @ID@ right\ @ID@"#,
            r#"echo prefix_@ID@\ "quoted tail""#,
            r#"printf '%s\n' 'quoted head'\ tail_@ID@"#,
            r#"echo \ leading_@ID@"#,
            r#"echo item_@ID@\ with\ several\ spaces suffix"#,
        ],
    },
    Family {
        name: "variable",
        templates: [
            r#"echo value_@ID@ $NAME"#,
            r#"printf '%s\n' item_@ID@ $HOME $USER"#,
            r#"echo positional_@ID@ $1"#,
            r#"printf '%s\n' status_@ID@ $?"#,
            r#"echo arguments_@ID@ $@"#,
            r#"printf '%s\n' process_@ID@ $$"#,
            r#"echo prefix_@ID@$NAME/suffix"#,
            r#"printf '%s:%s\n' $NAME item_@ID@"#,
        ],
    },
    Family {
        name: "parameter",
        templates: [
            r#"echo item_@ID@ ${NAME}"#,
            r#"printf '%s\n' ${HOME} path_@ID@"#,
            r#"echo ${NAME:-fallback_@ID@}"#,
            r#"printf '%s\n' "${VALUE:-item_@ID@}""#,
            r#"echo prefix_@ID@${NAME}suffix"#,
            r#"printf '%s:%s\n' "${USER}" "${NAME:-user_@ID@}""#,
            r#"echo ${ROOT:-root_@ID@}/entry"#,
            r#"printf '%s\n' "label_@ID@:${NAME}""#,
        ],
    },
    Family {
        name: "assignment",
        templates: [
            r#"VALUE=item_@ID@"#,
            r#"VALUE='item @ID@'"#,
            r#"VALUE="home $HOME item_@ID@""#,
            r#"VALUE=item_@ID@ MODE=active"#,
            r#"VALUE=item_@ID@ echo "$VALUE""#,
            r#"ROOT=./directory_@ID@ command printf '%s\n' "$ROOT""#,
            r#"VALUE=${NAME:-item_@ID@} printf '%s\n' "$VALUE""#,
            r#"LEFT=left_@ID@ RIGHT="right @ID@" printf '%s:%s\n' "$LEFT" "$RIGHT""#,
        ],
    },
    Family {
        name: "pipeline",
        templates: [
            r#"printf '%s\n' item_@ID@ | cat"#,
            r#"echo item_@ID@ | grep item"#,
            r#"printf '%s\n' item_@ID@ | cat | wc -c"#,
            r#"echo item_@ID@ 2>&1 | cat"#,
            r#"printf '%s\n' item_@ID@ | cat 2>&1 | cat"#,
            r#"VALUE=item_@ID@ printf '%s\n' "$VALUE" | cat"#,
            r#"( echo item_@ID@ ) | cat"#,
            r#"{ echo item_@ID@; } | cat"#,
        ],
    },
    Family {
        name: "negated_pipeline",
        templates: [
            r#"! echo item_@ID@"#,
            r#"! printf '%s\n' item_@ID@ | cat"#,
            r#"! echo item_@ID@ 2>&1 | cat"#,
            r#"! ( echo item_@ID@ )"#,
            r#"! { printf '%s\n' item_@ID@; }"#,
            r#"! VALUE=item_@ID@ printf '%s\n' "$VALUE""#,
            r#"! printf '%s\n' item_@ID@ | cat | wc -l"#,
            r#"! echo item_@ID@ | cat 2>&1 | cat"#,
        ],
    },
    Family {
        name: "and_list",
        templates: [
            r#"true && echo item_@ID@"#,
            r#"echo item_@ID@ && printf '%s\n' ready"#,
            r#"true && echo item_@ID@ && pwd -P"#,
            r#"printf '%s\n' item_@ID@ | cat && echo ready"#,
            r#"( echo item_@ID@ ) && true"#,
            r#"{ echo item_@ID@; } && printf '%s\n' complete"#,
            r#"! false && echo item_@ID@"#,
            r#"VALUE=item_@ID@ true && echo "$VALUE""#,
        ],
    },
    Family {
        name: "or_list",
        templates: [
            r#"false || echo item_@ID@"#,
            r#"echo item_@ID@ || printf '%s\n' retry"#,
            r#"false || false || echo item_@ID@"#,
            r#"printf '%s\n' item_@ID@ | cat || echo fallback"#,
            r#"( echo item_@ID@ ) || false"#,
            r#"{ echo item_@ID@; } || printf '%s\n' missing"#,
            r#"! true || echo item_@ID@"#,
            r#"VALUE=item_@ID@ false || echo "$VALUE""#,
        ],
    },
    Family {
        name: "sequence",
        templates: [
            r#"echo first_@ID@; echo second_@ID@"#,
            r#"printf '%s\n' item_@ID@; pwd -P"#,
            r#"VALUE=item_@ID@; echo "$VALUE""#,
            r#"echo item_@ID@; true;"#,
            r#"printf '%s\n' item_@ID@; # list comment"#,
            r#"echo item_@ID@; echo ready # final command comment"#,
            r#"pwd -P; printf '%s\n' item_@ID@; true"#,
            r#"unset VALUE; VALUE=item_@ID@; printf '%s\n' "$VALUE""#,
        ],
    },
    Family {
        name: "background",
        templates: [
            r#"echo item_@ID@ &"#,
            r#"printf '%s\n' item_@ID@ & wait"#,
            r#"echo first_@ID@ & echo second_@ID@"#,
            r#"echo item_@ID@ | cat & wait"#,
            r#"( echo item_@ID@ ) &"#,
            r#"{ printf '%s\n' item_@ID@; } & wait"#,
            r#"true && echo item_@ID@ &"#,
            r#"echo first_@ID@ & echo second_@ID@ & wait"#,
        ],
    },
    Family {
        name: "output_redirect",
        templates: [
            r#"echo item_@ID@ > output_@ID@.txt"#,
            r#"printf '%s\n' item_@ID@ >| output_@ID@.txt"#,
            r#"echo item_@ID@ &> combined_@ID@.log"#,
            r#"> output_@ID@.txt echo item_@ID@"#,
            r#"printf '%s\n' "item @ID@" > "output @ID@.txt""#,
            r#"{ echo item_@ID@; } > group_@ID@.txt"#,
            r#"( echo item_@ID@ ) > subshell_@ID@.txt"#,
            r#"VALUE=item_@ID@ printf '%s\n' "$VALUE" > result_@ID@.txt"#,
        ],
    },
    Family {
        name: "append_redirect",
        templates: [
            r#"echo item_@ID@ >> append_@ID@.log"#,
            r#"printf '%s\n' item_@ID@ >> combined_@ID@.log 2>&1"#,
            r#">> append_@ID@.log echo item_@ID@"#,
            r#"printf '%s\n' "item @ID@" >> "append @ID@.log""#,
            r#"{ echo item_@ID@; } >> group_@ID@.log"#,
            r#"( echo item_@ID@ ) >> subshell_@ID@.log 2>&1"#,
            r#"echo item_@ID@ >> output_@ID@.log 2>> error_@ID@.log"#,
            r#"VALUE=item_@ID@ printf '%s\n' "$VALUE" >> values_@ID@.log"#,
        ],
    },
    Family {
        name: "input_redirect",
        templates: [
            r#"cat < input_@ID@.txt"#,
            r#"read VALUE < input_@ID@.txt"#,
            r#"< input_@ID@.txt cat"#,
            r#"cat <> data_@ID@.txt"#,
            r#"read VALUE <> data_@ID@.txt"#,
            r#"cat < "input @ID@.txt""#,
            r#"{ cat; } < input_@ID@.txt"#,
            r#"( cat ) <> data_@ID@.txt"#,
        ],
    },
    Family {
        name: "fd_redirect",
        templates: [
            r#"echo item_@ID@ 2> error_@ID@.log"#,
            r#"printf '%s\n' item_@ID@ 2>> error_@ID@.log"#,
            r#"echo item_@ID@ 2>&1"#,
            r#"read VALUE_@ID@ <&0"#,
            r#"cat 0< input_@ID@.txt"#,
            r#"printf '%s\n' item_@ID@ 1> output_@ID@.txt"#,
            r#"echo item_@ID@ 1>> output_@ID@.log"#,
            r#"cat 0<> data_@ID@.txt"#,
        ],
    },
    Family {
        name: "redirect_order",
        templates: [
            r#"echo item_@ID@ > output_@ID@.txt 2>&1"#,
            r#"echo item_@ID@ 2>&1 > output_@ID@.txt"#,
            r#"cat < input_@ID@.txt > output_@ID@.txt"#,
            r#"cat > output_@ID@.txt < input_@ID@.txt"#,
            r#"printf '%s\n' item_@ID@ 2>> error_@ID@.log >> output_@ID@.log"#,
            r#"printf '%s\n' item_@ID@ >> output_@ID@.log 2>> error_@ID@.log"#,
            r#"2> error_@ID@.log cat < input_@ID@.txt"#,
            r#"< input_@ID@.txt cat 2> error_@ID@.log"#,
        ],
    },
    Family {
        name: "subshell",
        templates: [
            r#"( echo item_@ID@ )"#,
            r#"( VALUE=item_@ID@; echo "$VALUE" )"#,
            r#"( echo item_@ID@; pwd -P )"#,
            r#"( printf '%s\n' item_@ID@ | cat )"#,
            r#"( true && echo item_@ID@ )"#,
            r#"( false || echo item_@ID@ )"#,
            r#"( ( echo item_@ID@ ) )"#,
            r#"( { echo item_@ID@; }; printf '%s\n' complete )"#,
        ],
    },
    Family {
        name: "brace_group",
        templates: [
            r#"{ echo item_@ID@; }"#,
            r#"{ VALUE=item_@ID@; echo "$VALUE"; }"#,
            r#"{ echo item_@ID@; pwd -P; }"#,
            r#"{ printf '%s\n' item_@ID@ | cat; }"#,
            r#"{ true && echo item_@ID@; }"#,
            r#"{ false || echo item_@ID@; }"#,
            r#"{ { echo item_@ID@; }; }"#,
            r#"{ ( echo item_@ID@ ); printf '%s\n' complete; }"#,
        ],
    },
    Family {
        name: "if",
        templates: [
            r#"if true; then echo item_@ID@; fi"#,
            r#"if false; then echo missing_@ID@; else echo item_@ID@; fi"#,
            r#"if false; then echo missing_@ID@; elif true; then echo item_@ID@; fi"#,
            r#"if false; then echo missing_@ID@; elif false; then echo retry_@ID@; else echo item_@ID@; fi"#,
            r#"if ! false; then printf '%s\n' item_@ID@; fi"#,
            r#"if printf '%s\n' item_@ID@ | cat; then echo ready; else echo missing; fi"#,
            r#"if true && true; then VALUE=item_@ID@; echo "$VALUE"; fi"#,
            r#"if true; then if false; then echo missing_@ID@; else echo item_@ID@; fi; fi"#,
        ],
    },
    Family {
        name: "while_until",
        templates: [
            r#"while false; do echo item_@ID@; done"#,
            r#"until true; do echo item_@ID@; done"#,
            r#"while false; do VALUE=item_@ID@; echo "$VALUE"; done"#,
            r#"until true; do printf '%s\n' item_@ID@ | cat; done"#,
            r#"while false && true; do echo item_@ID@; break; done"#,
            r#"until true || false; do echo item_@ID@; continue; done"#,
            r#"while ! true; do { echo item_@ID@; }; done"#,
            r#"until ! false; do ( echo item_@ID@ ); done"#,
        ],
    },
    Family {
        name: "for",
        templates: [
            r#"for item in alpha_@ID@ beta_@ID@; do echo "$item"; done"#,
            r#"for item in 'alpha @ID@' 'beta @ID@'; do printf '%s\n' "$item"; done"#,
            r#"for path in ./first_@ID@ ./second_@ID@; do echo "$path"; done"#,
            r#"for item in "${NAME:-item_@ID@}"; do echo "$item"; done"#,
            r#"for item in "$@" item_@ID@; do printf '%s\n' "$item"; done"#,
            r#"for item in first\ @ID@ second\ @ID@; do echo "$item"; done"#,
            r#"for item in item_@ID@; do true && echo "$item"; done"#,
            r#"for item in item_@ID@ other_@ID@; do if true; then echo "$item"; fi; done"#,
        ],
    },
    Family {
        name: "function",
        templates: [
            r#"task_@ID@() { echo item_@ID@; }"#,
            r#"task_@ID@() { VALUE=item_@ID@; echo "$VALUE"; }"#,
            r#"task_@ID@() { printf '%s\n' "$1" item_@ID@; }"#,
            r#"task_@ID@() { printf '%s\n' "$@" item_@ID@; }"#,
            r#"task_@ID@() { echo item_@ID@ | cat; }"#,
            r#"task_@ID@() { if true; then echo item_@ID@; fi; }"#,
            r#"task_@ID@() { ( echo item_@ID@ ); }"#,
            r#"task_@ID@() { { echo item_@ID@; }; return; }"#,
        ],
    },
];

fn generate() -> io::Result<(String, String)> {
    let mut commands = String::new();
    let mut manifest = String::from("id\tfamily\n");
    let mut unique = BTreeSet::new();

    for (family_index, family) in FAMILIES.iter().enumerate() {
        for variant in 0..VARIANTS_PER_FAMILY {
            let id = family_index * VARIANTS_PER_FAMILY + variant + 1;
            let template = family.templates[variant % family.templates.len()];
            let command = template.replace("@ID@", &format!("{id:04}"));
            if !template.contains("@ID@")
                || command.trim().is_empty()
                || command.trim_start().starts_with('#')
                || command.bytes().any(|byte| byte.is_ascii_control())
                || !unique.insert(command.clone())
            {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("invalid or duplicate command {id:04} in {}", family.name),
                ));
            }
            commands.push_str(&command);
            commands.push('\n');
            manifest.push_str(&format!("{id:04}\t{}\n", family.name));
        }
    }

    if unique.len() != COMMAND_COUNT {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "expected {COMMAND_COUNT} unique commands, got {}",
                unique.len()
            ),
        ));
    }
    Ok((commands, manifest))
}

fn check_file(path: &Path, expected: &[u8]) -> io::Result<()> {
    let actual = fs::read(path)
        .map_err(|error| io::Error::new(error.kind(), format!("{}: {error}", path.display())))?;
    if actual != expected {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "{} differs; run generate_corpus without --check",
                path.display()
            ),
        ));
    }
    Ok(())
}

fn run() -> io::Result<()> {
    let mut args = env::args_os().skip(1);
    let check = match args.next() {
        None => false,
        Some(arg) if arg == "--check" => true,
        Some(_) => return Err(usage_error()),
    };
    if args.next().is_some() {
        return Err(usage_error());
    }

    let (commands, manifest) = generate()?;
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("corpus");
    let files = [
        (directory.join("commands.bash"), commands.as_bytes()),
        (directory.join("manifest.tsv"), manifest.as_bytes()),
    ];
    if check {
        for (path, expected) in files {
            check_file(&path, expected)?;
        }
    } else {
        fs::create_dir_all(&directory)?;
        for (path, contents) in files {
            fs::write(path, contents)?;
        }
    }
    Ok(())
}

fn usage_error() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidInput,
        "usage: generate_corpus [--check]",
    )
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("generate_corpus: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn output_is_deterministic_and_has_exact_counts() {
        let first = generate().unwrap();
        assert_eq!(first, generate().unwrap());
        assert!(first.0.ends_with('\n'));
        assert!(first.1.ends_with('\n'));
        let commands: Vec<_> = first.0.lines().collect();
        assert_eq!(commands.len(), COMMAND_COUNT);
        assert_eq!(
            commands.iter().copied().collect::<BTreeSet<_>>().len(),
            COMMAND_COUNT
        );
        assert_eq!(first.1.lines().count(), COMMAND_COUNT + 1);
    }

    #[test]
    fn manifest_maps_ids_to_families_in_order() {
        let (_, manifest) = generate().unwrap();
        let mut rows = manifest.lines();
        assert_eq!(rows.next(), Some("id\tfamily"));
        let names: BTreeSet<_> = FAMILIES.iter().map(|family| family.name).collect();
        assert_eq!(names.len(), 25);
        for (index, row) in rows.enumerate() {
            let family = &FAMILIES[index / VARIANTS_PER_FAMILY];
            assert_eq!(row, format!("{:04}\t{}", index + 1, family.name));
        }
    }
}
