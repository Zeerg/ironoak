# `ironoak-toml`

Declarative TOML 1.0 grammar tables for the **Ironoak** AArch64 and x86_64 assembly AST runtime.

Uses **ABI 2** (`ModeGrammar`, 5 lexer modes) to separate bare keys, dotted keys, inline table keys, array values, and typed TOML values (RFC 3339 timestamps, numbers, multiline strings) cleanly inside the assembly mode engine.

## Profile & Verified Benchmarks

| Metric | Value |
| :--- | :--- |
| **ABI** | ABI 2 (`ModeGrammar`, 5 lexer modes) |
| **Tables** | 36 symbols (21 terminals, 15 nonterminals) · 93 LR states · 34 productions · 1,631 DFA states |
| **Image Size** | `89.4 KB` compressed (`IRONOAK2`) / `1.7 MB` raw |
| **Suite Coverage** | Passes pinned `toml-lang/toml-test` v1.0.0 valid & invalid coverage baselines |

## Usage

### Rust API
```rust
use ironoak::{Language, Parser};

let mut parser = Parser::new(Language::toml());
let tree = parser.parse("[package]\nname = \"ironoak\"\nversion = \"0.1.0\"\n")?;
assert!(!tree.root().has_error());
# Ok::<(), ironoak::Error>(())
```

### CLI & Loadable Extension
```sh
ironoak --language toml grammars/toml/corpus/valid.toml --stats

# Dynamic extension (.dylib on macOS, .so on Linux, .dll on Windows)
cargo build -p ironoak-toml-extension --release
ironoak --grammar ./target/release/libironoak_toml_extension.dylib grammars/toml/corpus/valid.toml
```

## Supported Syntax
- Standard tables `[section]`, dotted table headers `[a.b."c"]`, and array-of-tables `[[items]]`.
- Key-value pairs with bare keys, quoted keys, and dotted keys.
- Basic strings `"..."`, multiline basic strings `"""..."""`, literal strings `'...'`, multiline literal strings `'''...'''`, `#` comments.
- Booleans (`true`/`false`), integers (decimal, `0x` hex, `0o` octal, `0b` binary, `_` separators), floats (including `inf`/`nan`), RFC 3339 offset date-times, local date-times, local dates, and local times.
- Arrays (multiline with trailing commas) and inline tables `{ k = v }`.

## Known Boundaries
- Syntax-only parser: does not detect semantic duplicate keys, table redefinition conflicts, or out-of-range calendar dates (e.g. February 30).
- Follows TOML 1.0 syntax (inline tables remain single-line without trailing commas).

## Corpus & Tests
- `corpus/valid.toml`: representative TOML 1.0 fixtures validated against Python's `tomllib`.
- Pinned CI coverage runs against `toml-lang/toml-test` v1.0.0.
- Run tests:
  ```sh
  cargo test -p ironoak --test coverage_toml
  ```
