# `ironoak-csharp`

Declarative C# grammar tables for the **Ironoak** AArch64 and x86_64 assembly AST runtime.

Uses **ABI 4** (`AmbiguityGrammar`) with in-place ambiguity checkpoint rollback to handle C#'s contextual keywords, generic `<T>` vs relational `<` expressions, cast vs parenthesized expressions, and modern C# 8–12 syntax cleanly without external scanners.

## Profile & Verified Benchmarks

| Metric | Value |
| :--- | :--- |
| **ABI** | ABI 4 (`AmbiguityGrammar`, in-place checkpoint rollback) |
| **Tables** | 395 symbols (178 terminals, 217 nonterminals) · 1,827 LR states · 934 productions · 1,011 DFA states |
| **Image Size** | `554.1 KB` compressed (`IRONOAK2`) / `6.4 MB` raw · **4.0 ms** cold boot |
| **Corpus Parity** | **156 / 157** clean (99.4%, matching Tree-sitter 156/157; 0 parity gaps on pinned + upstream corpora) |
| **Throughput** | **115.5 MiB/s** full parse (**8.4x** vs Tree-sitter) · `21.1 µs` `edit_end` (**7.8x** vs Tree-sitter) |

## Usage

### Rust API
```rust
use ironoak::{Language, Parser};

let mut parser = Parser::new(Language::csharp());
let tree = parser.parse("public record Point(int X, int Y);\n")?;
assert!(!tree.root().has_error());
# Ok::<(), ironoak::Error>(())
```

### CLI
```sh
ironoak --language csharp path/to/Program.cs --stats
```

## Supported Syntax
- File-scoped and block-scoped `namespace` declarations, `using` / `global using` / `using static` / alias directives, and top-level statements.
- `class`, `struct`, `record`, `record struct`, `interface`, `enum`, and `delegate` declarations with generics, variance (`in`/`out`), `where` constraints, attributes `[...]`, primary constructors, properties (`get`/`set`/`init`), indexers, events, operators, and expression-bodied members (`=>`).
- Modern C# expressions & statements: `async`/`await`, lambdas, LINQ query expressions (`from`/`where`/`select`/`group`/`join`/`orderby`), pattern matching (`is`, `switch` expressions & statements, relational/property/positional/list patterns), `null`-forgiving `!`, `??`/`??=`, `?.`, ranges `..`, interpolated/verbatim/raw strings, tuples, `ref`/`in`/`out`, `unsafe`/`fixed`/`stackalloc`, and preprocessor lines (`#if`/`#region`/`#nullable`/`#pragma`).

## Known Boundaries
- Syntax-only parser: does not resolve types, assemblies, partial-class merges, or preprocessor symbol branches.
- Preprocessor conditional directives (`#if`/`#else`/`#endif`) are skipped/preserved lexically rather than conditionally excluding unbalanced token sequences.

## Tests
- Verified against real-world C# repositories (including `Dapper`) and upstream Tree-sitter C# fixtures.
- Run tests:
  ```sh
  cargo test -p ironoak-csharp
  ```
