# Bash Grammar

This crate builds immutable DFA and canonical LR(1) tables for the assembly engine.
It parses a useful Bash syntax subset. It does not run commands or expand words.

## Usage

```sh
cargo run -p ironoak -- --language bash examples/sample.bash --stats
cargo test -p ironoak --test bash --test bash_dataset
```

In Rust, use `ironoak::Language::bash()`. The grammar table accessor is
`ironoak_bash::grammar() -> &'static ironoak_abi::Grammar`.
`ironoak_bash::mode_grammar()` returns the complete ABI2 descriptor.
The separate `ironoak-bash-extension` crate publishes `ironoak_grammar_v2` for dynamic loading.
It avoids duplicate entry points when the host links both Bash and JSON.

```sh
cargo build -p ironoak-bash-extension --release
target/release/ironoak --grammar ./target/release/libironoak_bash_extension.dylib examples/sample.bash
```

On Linux, use the `.so` extension instead of `.dylib`.

## Syntax Scope

Supported syntax includes command words, assignment prefixes, single and double
quotes, adjacent word parts, backslash escapes, variables, and simple parameter expansions.
It also includes pipelines, negation, logical lists, separators, redirects, groups,
`if`, `while`, `until`, `for name in words`, `for name`, and function definitions in the
`name() { ...; }`, `function name { ...; }`, and `function name() { ...; }` forms.
Newlines remain command separators. Comments begin at token boundaries.

Words contain text, escape, quote, variable, parameter, and substitution nodes.
Adjacent parts remain one word. Horizontal spaces separate words and remain visible tokens.
Single, double, and ANSI-C quotes have separate nodes. Escape sequences are not decoded.
Command and process substitutions contain full command subtrees, including inside other word parts.
Redirection targets remain words, not opened files.

The lexer uses immutable shell, word, quote, parameter, and substitution modes.
Recognized keywords remain reserved at command starts.
Arguments and array elements can contain bare keywords and isolated braces.
Case patterns also accept bare keywords and braces. Quote `esac` in case patterns.
`!` is accepted after the command name.
Loop variable names must be plain identifiers. Function names can also contain
hyphenated or dotted segments after an initial identifier.

Assignment-shaped words retain an `assignment` node even after the command name.
The parser does not apply Bash's context-sensitive assignment rules.
Redirect operators include an immediately attached numeric file descriptor.
Operators are `>`, `>>`, `<`, `<>`, `>|`, `>&`, `<&`, `&>`, `&>>`, and `<<<`.
Pipelines accept both `|` and `|&`. The corpus omits `|&` and `&>>` for Bash 3.2.

Parameter expansions support names, positional parameters, and special parameters.
Braced names support decimal and identifier indices, simple `+` or `-` index parts,
`$name`, `@`, or `*` indices, length prefixes, indirect names, default operators, slices, and slash operations.
Indices can contain commas, nested parameters, and arithmetic expansions.
Length prefixes include `${#@}`, `${#*}`, and positional parameter lengths.
Slice bounds accept numbers, names, variables, nested expansions, and left-associative `+` or `-` expressions.
Empty offsets and unary signs are supported.
Default, replacement, and trim parts can contain nested expansions, quotes, escapes, spaces, and command substitutions.
Prefix and suffix removal support one or two `%` or `#` operators.
Case conversion supports `,`, `,,`, `^`, and `^^`, with optional pattern parts.
Guarded completion expansions retain Zsh letter flags, nested targets, and `:#pattern` filters.
This does not provide a general Zsh grammar.
The AST preserves operation tokens and nested parts. It does not evaluate expansions or validate arbitrary index arithmetic.

The supported `case` subset accepts word patterns separated by `|` and optional opening parentheses.
Arms accept empty bodies or full command lists. Nonfinal arms can use `;;`, `;&`, or `;;&`.
The latter two terminators require Bash 4 or later. The test corpus stays compatible with Bash 3.2.
The final arm can omit a terminator. A nonempty final body needs a command separator.
Here-documents support a nonempty bare or wholly quoted delimiter and an optional `<<-` tab prefix.
The delimiter header must be last on its physical command line.
One delimiter can be pending per lexical frame. Multiple redirects on one header line remain unsupported.
Bodies retain text, variables, parameters, arithmetic, and full command-substitution subtrees.
Quoted delimiters select literal body text. Closing lines use exact source-byte matching, not a fixed delimiter list.
Composite quoted delimiter words and escaped delimiter words remain unsupported.
Missing delimiters produce diagnostics. No body content is executed or evaluated.
Extended globs retain nested alternatives, quoted parts, and expansion subtrees.
Prefixed `@(...)` forms remain part of the surrounding word.
The glob parser does not evaluate patterns. Native Bash checks enable `extglob` before parsing these fixtures.
Function definitions with `()` also accept subshell bodies.
Arithmetic expansions, arithmetic commands, and three-part arithmetic `for` headers retain precedence nodes.
They support nested groups, arrays, parameter expansions, assignment, conditional, logical, bitwise, comparison, shift, arithmetic, power, and increment operators.
Numeric forms include decimal, hexadecimal, and base prefixes. The parser does not evaluate them.
`select name in words` uses the same command-body grammar as ordinary loops.
Extended tests support file, string, variable, and shell-option unary tests,
`-eq`/`-ne`/`-lt`/`-le`/`-gt`/`-ge` numeric tests, `=`/`==`/`!=` comparisons,
`-nt`/`-ot`/`-ef` file comparisons, `<`/`>` string comparisons, single nonempty operands, `!`, and parenthesized expressions.
Regex operands after `=~` retain groups, bracket expressions, POSIX classes, quotes, and expansion subtrees.
Unquoted whitespace ends the regex operand. The parser does not evaluate or fully validate POSIX regex syntax.
Test operators are reserved by
the global lexer. The grammar also accepts them as ordinary command words.
Test expressions support `&&` and `||` with separate precedence levels.
Because the lexer is global, `[[`/`]]` and these operator spellings are reserved
as tokens outside tests too. Indexed parameters do not support general arithmetic.

Command substitution supports `$(commands)` and legacy backticks inside words, quotes, parameters, and assignment values.
Bodies contain full command trees and can nest through `$()`.
Backslash-escaped nested backticks are not parsed as nested substitutions.
Leading subshell substitutions support an identifier-led flat body followed by a pipe.
That lookahead permits simple `${name}` parameters, but not quotes, comments, escapes, or inner parentheses.
Generic lexer-prefix actions emit only `$(`. The remaining bytes form complete subshell and command nodes.
This is not general arithmetic-versus-command parse speculation.
Process substitutions support `<(commands)` and `>(commands)` with full command trees.
Here-string redirects support `<<< word` without opening or reading files.
Scalar append assignments support `name+=word`. Array assignments support
`name=(words)` and append assignments `name+=(words)`, including empty arrays
and multiline word lists.
Array assignment elements retain word and command-substitution nodes.
Indexed element assignments and associative array keys are not parsed separately.
Unsupported syntax can produce errors or remain ordinary text parts. Error-free parsing
does not prove that an arbitrary Bash script is valid.

## Corpus

`corpus/commands.bash` contains exactly 1,000 distinct command lines. The manifest
maps each line to a case ID and one of 25 families. Each family has 40 cases.
The corpus uses Bash 3.2 syntax. Tests check every line with both the assembly
parser and `bash --noprofile --norc -O extglob -n` in a cleared environment.
No generated command is executed. Do not source or run the corpus.
`corpus/regressions.bash` covers the golden dataset fixes. Tests check its syntax without execution.
The dataset scan includes all 590 Bash files and 1,665,571 bytes, with no syntax or runtime errors.

```sh
cargo run -p ironoak-bash --example generate_corpus
cargo run -p ironoak-bash --example generate_corpus -- --check
```

See `corpus/README.md` for the family list and generator contract.
