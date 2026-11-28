# `ironoak-cpp`

Declarative C++ (C++11–C++23) grammar tables for the **Ironoak** AArch64 and x86_64 assembly AST runtime.

Uses **ABI 5** (`PrefixGrammar`), combining scoped name classification (ABI 3), bounded in-place ambiguity checkpoint/rollback (ABI 4), and parser-selected one-step prefix token splitting (ABI 5, e.g. splitting `>>` into `>` + `>` inside nested template argument lists like `std::vector<std::pair<int, int>>`) entirely in assembly.

## Profile & Verified Benchmarks

| Metric | Value |
| :--- | :--- |
| **ABI** | ABI 5 (`PrefixGrammar`: 2 modes, scoped name hash, in-place rollback, `>>` prefix split) |
| **Tables** | 490 symbols (185 terminals, 305 nonterminals) · 3,739 LR states · 1,934 productions · 1,334 DFA states |
| **Image Size** | `1.0 MB` compressed (`IRONOAK2`) / `14.0 MB` raw · **9.2 ms** cold boot |
| **Corpus Parity** | **68 / 73** clean (93% vs Tree-sitter 34/73; 0 parity gaps on pinned + upstream corpora) |
| **Throughput** | **52.5 MiB/s** full parse (**3.7x** vs Tree-sitter) · `53.7 µs` `edit_end` (**8.1x** vs Tree-sitter) · `172.9 µs` `edit_mid` (**2.5x** vs Tree-sitter) |

## Usage

### Rust API
```rust
use ironoak::{Language, Parser};

let mut parser = Parser::new(Language::cpp());
let tree = parser.parse("template<typename T> struct Box { T value; };\n")?;
assert!(!tree.root().has_error());
# Ok::<(), ironoak::Error>(())
```

### CLI
```sh
ironoak --language cpp path/to/file.cpp --stats
```

## Supported Syntax
- Namespaces (nested, inline, anonymous, aliases), `using` declarations/directives/type aliases, and `extern "C"` linkage blocks.
- Classes, structs, unions, scoped/unscoped `enum class`, access specifiers, multiple/virtual inheritance, constructors with member initializer lists, destructors, defaulted/deleted/override/final/consteval/constexpr/noexcept/trailing-return methods, and overloaded/conversion operators.
- Templates: class/function/alias/variable templates, variadic parameter packs (`...`), fold expressions, specializations, `template` disambiguators, `requires` clauses/expressions, `concept` declarations, and nested `>>` closing angle brackets via ABI 5 prefix splitting.
- Modern C++ expressions & statements: lambdas (captures, template heads, trailing returns, `mutable`), structured bindings, range-based `for`, `if constexpr`, `try`/`catch`/`throw`, `new`/`delete`, `static_cast`/`reinterpret_cast`/`const_cast`/`dynamic_cast`, `decltype(...)`, `sizeof...`, raw string literals, and `[[attributes]]`.
- Unexpanded preprocessor directives (`#include`, `#define`, `#if`/`#elif`/`#else`/`#endif`, `#pragma`) preserved inline.

## Known Boundaries
- Parses unpreprocessed C++ source; does not expand `#define` macros or resolve `#include` headers.
- Syntax-only parser: does not perform ADL, template instantiation, overload resolution, or semantic name lookup across translation units.
- Pathological deeply nested ambiguities remain bounded by `Parser::with_ambiguity_bounds`.

## Tests
- Verified against real-world headers and tests from `fmt`, `googletest`/`gmock`, and upstream Tree-sitter C++ fixtures.
- Run tests:
  ```sh
  cargo test -p ironoak --test coverage_cpp
  ```
