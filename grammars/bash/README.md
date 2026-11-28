# `ironoak-bash`

Declarative Bash grammar tables for the **Ironoak** AArch64 and x86_64 assembly AST runtime.

Uses **ABI 2** (`ModeGrammar`) with 28 lexer modes to handle structured double-quoted words, nested `$()` command substitutions, `${...}` parameter expansions, `$((...))` arithmetic expressions, `[[ ... ]]` conditional regex operands, and captured heredoc delimiters (`<<EOF`, `<<-EOF`, `<<'EOF'`) without any external C scanner or runtime callbacks.

## Profile & Verified Benchmarks

| Metric | Value |
| :--- | :--- |
| **ABI** | ABI 2 (`ModeGrammar`, 28 lexer modes) |
| **Tables** | 356 symbols (223 terminals, 133 nonterminals) · 1,164 LR states · 738 productions · 2,033 DFA states |
| **Image Size** | `426.3 KB` compressed (`IRONOAK2`) / `3.7 MB` raw |
| **Corpus Parity** | **590 / 590** clean (100% vs Tree-sitter 571/590; 0 parity gaps on pinned + upstream corpora) |
| **Throughput** | **127.3 MiB/s** full parse (**5.4x** vs Tree-sitter) · `22.2 µs` `edit_end` (**4.5x** vs Tree-sitter) |

## Usage

### Rust API
```rust
use ironoak::{Language, Parser};

let mut parser = Parser::new(Language::bash());
let tree = parser.parse("for f in *.rs; do echo \"$f\"; done\n")?;
assert!(!tree.root().has_error());
# Ok::<(), ironoak::Error>(())
```

### CLI & Loadable Extension
```sh
ironoak --language bash examples/sample.bash --stats

# Dynamic extension (.dylib on macOS, .so on Linux, .dll on Windows)
cargo build -p ironoak-bash-extension --release
ironoak --grammar ./target/release/libironoak_bash_extension.dylib examples/sample.bash
```

## Supported Syntax
- Simple commands, assignments, local/export/declare/readonly/typeset declarations, pipelines, `&&`/`||` lists, background `&`, and `;` / newline terminators.
- Structured words preserving nested `'...'`, `"..."`, `$'...'` ANSI-C strings, `$var`, `${var:-default}`, `$(...)`, backtick `` `...` ``, process substitutions `<(...)` / `>(...)`, and `$((...))` arithmetic expansions.
- Control flow: `if`/`elif`/`else`/`fi`, `for` (list & C-style `((...))`), `while`/`until`, `case`/`esac` (with `;;`, `;&`, `;;&`), `{ ...; }` brace groups, `(...)` subshells, `time`, and function definitions (`f() { ... }`, `function f { ... }`, `function f() { ... }`, compound bodies).
- Redirections (`>`, `>>`, `<`, `<<<`, `&>`, `2>&1`, fd numbers) and heredocs (`<<`, `<<-` tab-stripping, quoted/unquoted literal delimiters).
- Conditional tests `[ ... ]`, `[[ ... ]]` (including `=~` regex operands), and `(( ... ))` arithmetic commands.

## Known Boundaries
- Syntax-only parser: does not execute commands, expand aliases, or evaluate runtime shell variables.
- Keywords remain reserved at command-word starts.
- Heredoc bodies use captured literal delimiters (up to 64 nested mode frames); unclosed or dynamic runtime-computed delimiters recover as diagnostics.

## Corpus & Tests
- `corpus/commands.bash` & `corpus/manifest.tsv`: 1,000 distinct command lines across 25 families, validated against `bash -n`.
- Run tests:
  ```sh
  cargo test -p ironoak --test bash --test bash_dataset --test parity_bash
  cargo run -p ironoak-bash --example generate_corpus -- --check
  ```
