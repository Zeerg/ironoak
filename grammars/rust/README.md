# `ironoak-rust`

Declarative Rust (Edition 2021 / 2024) grammar tables for the **Ironoak** AArch64 and x86_64 assembly AST runtime.

Uses **ABI 1** (`Grammar`) — pure canonical LR(1) and a 1,108-state byte DFA with zero external scanners or runtime callbacks — achieving 100% clean parity with Tree-sitter across real-world Rust crates at **6.7x** the full-parse throughput.

## Profile & Verified Benchmarks

| Metric | Value |
| :--- | :--- |
| **ABI** | ABI 1 (`Grammar`, pure byte DFA + LR(1)) |
| **Tables** | 438 symbols (111 terminals, 327 nonterminals) · 3,410 LR states · 2,121 productions · 1,108 DFA states |
| **Image Size** | `641.7 KB` compressed (`IRONOAK2`) / `7.0 MB` raw · **4.9 ms** cold boot |
| **Corpus Parity** | **620 / 620** clean (100%, matching Tree-sitter 620/620; 0 parity gaps on pinned + upstream corpora) |
| **Throughput** | **150.6 MiB/s** full parse (**6.7x** vs Tree-sitter) · `54.0 µs` `edit_end` (**1.1x** vs Tree-sitter) |

## Usage

### Rust API
```rust
use ironoak::{Language, Parser};

let mut parser = Parser::new(Language::rust());
let tree = parser.parse("pub fn add<T: Copy>(a: T, b: T) -> (T, T) { (a, b) }\n")?;
assert!(!tree.root().has_error());
# Ok::<(), ironoak::Error>(())
```

### CLI & Loadable Extension
```sh
ironoak --language rust grammars/rust/corpus/valid.rs --stats

# Dynamic extension (.dylib on macOS, .so on Linux, .dll on Windows)
cargo build -p ironoak-rust-extension --release
ironoak --grammar ./target/release/libironoak_rust_extension.dylib grammars/rust/corpus/valid.rs
```

## Supported Syntax
- Items: `fn` (`pub`, `async`, `const`, `unsafe`, `extern`), `struct` (named, tuple, unit), `enum`, `union`, `trait` (including `unsafe trait`, supertraits, associated types/consts), `impl` (inherent & trait, `where` clauses, HRTB `for<'a>`), `type`, `const`, `static`, `mod`, `use` trees, `extern crate`, `extern "C" { ... }`, inner `#![...]` and outer `#[...]` attributes.
- Generics & types: lifetimes `'a`, const generics, turbofish `::<T>`, references `&'a mut T`, raw pointers `*const T`/`*mut T`, slices `[T]`, arrays `[T; N]`, tuples, `impl Trait`, `dyn Trait`, function pointers `fn(A) -> B`, qualified paths `<T as Trait>::Assoc`.
- Expressions & patterns: closures (`move |x| ...`, `async || ...`), `match` arms with guards and `|`/`@`/`..` patterns, `if`/`if let`/`let ... else`, `while`/`while let`, `for`, `loop` with `'label`, `try` `?`, `.await`, ranges `..`/`..=`, casts `as`, struct literals, and macro invocations `foo!(...)`, `foo![...]`, `foo!{...}` & `macro_rules!`.
- Literals: decimal/hex/octal/binary integers with `_` separators and type suffixes, floats, char/byte/C-string literals, and raw strings (`r"..."`, `r#"..."#`, `r##"..."##`, `r###"..."###`).

## Known Boundaries
- Raw string delimiters are matched in the byte DFA up to 3 `#` hashes (`r###"..."###`); deeper raw-string hash counts and nested `/* /* */ */` block comments are outside the pure-DFA lexer subset.
- Macro invocation token trees (`macro_rules!` and `foo!(...)`) preserve balanced delimiter structure without expanding macros.
- Syntax-only parser: does not perform borrow checking, trait resolution, or name resolution.

## Corpus & Tests
- `corpus/valid.rs` and focused feature corpora in `grammars/rust/corpus/`.
- Pinned benchmarks cover `axum` and upstream Tree-sitter Rust fixtures.
- Run tests:
  ```sh
  cargo test -p ironoak-rust
  cargo test -p ironoak --test languages --test parity_rust
  ```
