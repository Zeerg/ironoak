# `ironoak-go`

Declarative Go grammar tables for the **Ironoak** AArch64 and x86_64 assembly AST runtime.

Uses **ABI 2** (`ModeGrammar`, 2 lexer modes) to implement Go's Automatic Semicolon Insertion (ASI) directly in the byte DFA and mode transition table — without custom callbacks or a hand-written lexer.

## Profile & Verified Benchmarks

| Metric | Value |
| :--- | :--- |
| **ABI** | ABI 2 (`ModeGrammar`, 2 modes for ASI) |
| **Tables** | 225 symbols (85 terminals, 140 nonterminals) · 1,338 LR states · 782 productions · 3,822 DFA states |
| **Image Size** | `660.5 KB` compressed (`IRONOAK2`) / `5.0 MB` raw · **3.2 ms** cold boot |
| **Corpus Parity** | **192 / 192** clean (100%, matching Tree-sitter 192/192; 0 parity gaps on pinned + upstream corpora) |
| **Throughput** | **138.0 MiB/s** full parse (**7.9x** vs Tree-sitter) · `68.7 µs` `edit_end` |

## Usage

### Rust API
```rust
use ironoak::{Language, Parser};

let mut parser = Parser::new(Language::go());
let tree = parser.parse("package main\n\nfunc add[T ~int](a, b T) T { return a + b }\n")?;
assert!(!tree.root().has_error());
# Ok::<(), ironoak::Error>(())
```

### CLI & Loadable Extension
```sh
ironoak --language go grammars/go/corpus/valid.go --stats

# Dynamic extension (.dylib on macOS, .so on Linux, .dll on Windows)
cargo build -p ironoak-go-extension --release
ironoak --grammar ./target/release/libironoak_go_extension.dylib grammars/go/corpus/valid.go
```

## Supported Syntax
- `package` clauses, single and grouped `import` specs (blank, dot, aliased), `const` (including `iota`), `var`, `type` declarations and aliases.
- Functions and methods with receiver lists, multiple/named returns, variadic parameters (`...T`), and Go 1.18+ generics (type parameter lists, union constraints `A | B`, approximation constraints `~T`, generic instantiations).
- Composite literals (structs, slices, arrays, maps), struct field tags, `interface` types, channels (`chan`, `<-chan`, `chan<-`), `go`, `defer`, `select`, `switch`, type switches (`x.(type)`), `for` (classic, condition, `range`), labeled `break`/`continue`/`goto`, `fallthrough`, and short variable declarations (`:=`).
- Interpreted strings, raw backtick strings, rune literals, hex/octal/binary/imaginary/float numeric literals, and automatic semicolon insertion at line ends following statement-terminating tokens.

## Known Boundaries
- Syntax-only parser: does not perform Go type checking, package resolution, or constant evaluation.
- In ambiguous control headers like `if T{} == v {` where Go requires parentheses around composite literals, follows Go's standard header disambiguation rules.

## Corpus & Tests
- `corpus/valid.go`: representative Go corpus validated with `gofmt`.
- Pinned benchmarks cover `echo` and `golang/example`.
- Run tests:
  ```sh
  cargo test -p ironoak --test coverage_go --test grammar_gaps_go
  ```
