# `ironoak-c`

Declarative C11 + GNU/MSVC extension grammar tables for the **Ironoak** AArch64 and x86_64 assembly AST runtime.

Uses **ABI 4** (`AmbiguityGrammar`) with O(1) 256-bucket scoped typedef classification (ABI 3) and bounded in-place checkpoint rollback (ABI 4) to resolve classic C ambiguities (`(T)*x` cast vs multiplication, `T *x;` declaration vs expression, scoped typedef shadowing) natively in assembly without a preprocessor or external scanner.

## Profile & Verified Benchmarks

| Metric | Value |
| :--- | :--- |
| **ABI** | ABI 4 (`AmbiguityGrammar`: 2 modes, scoped name hash, in-place rollback) |
| **Tables** | 362 symbols (136 terminals, 226 nonterminals) · 10,796 LR states · 843 productions · 7,952 DFA states |
| **Image Size** | `2.9 MB` compressed (`IRONOAK2`) / `34.8 MB` raw · **23.7 ms** cold boot |
| **Corpus Parity** | **269 / 269** clean (100% vs Tree-sitter 138/269; 0 parity gaps on pinned + upstream corpora) |
| **Throughput** | **56.6 MiB/s** full parse (**2.3x** vs Tree-sitter) · `37.8 µs` `edit_end` (**2.0x** vs Tree-sitter) |

## Usage

### Rust API
```rust
use ironoak::{Language, Parser};

let mut parser = Parser::new(Language::c());
let tree = parser.parse("typedef int my_t;\nmy_t f(my_t x) { return (my_t)(x + 1); }\n")?;
assert!(!tree.root().has_error());
# Ok::<(), ironoak::Error>(())
```

### CLI & Loadable Extension
```sh
ironoak --language c grammars/c/corpus/valid.c --stats

# Dynamic extension (.dylib on macOS, .so on Linux, .dll on Windows)
cargo build -p ironoak-c-extension --release
ironoak --grammar ./target/release/libironoak_c_extension.dylib grammars/c/corpus/valid.c
```

## Supported Syntax
- Full C11 declarations, K&R and ANSI function definitions, pointer/array/function-pointer declarators, bitfields, designated initializers, compound literals, `_Static_assert`, `_Generic`, `_Alignas`/`_Alignof`, and `typeof`.
- Scoped `typedef` tracking: bindings enter the assembly hash table on declaration reduction and unlink in LIFO order on block/parameter scope exit.
- Unexpanded preprocessor directives (`#include`, `#define`, `#if`/`#ifdef`/`#ifndef`/`#elif`/`#else`/`#endif`, `#pragma`, `#error`, `#line`, `#undef`) preserved as syntax nodes alongside code.
- Common real-world GNU & MSVC extensions: `__attribute__((...))`, `__asm__`/`asm` statements, `__extension__`, `__declspec(...)`, statement expressions `({ ... })`, computed gotos, and `extern "C"` linkage blocks.

## Known Boundaries
- Parses raw unpreprocessed source text; does not expand `#define` macros or follow `#include` headers.
- Arbitrary unbalanced token-pasting macros that break C's brace/statement structure recover as error nodes rather than expanding.
- Syntax-only parser: does not perform type checking, integer constant evaluation, or ABI layout computation.

## Corpus & Tests
- `corpus/valid.c`: representative C11 and extension corpus.
- Pinned benchmarks cover `libevent`, `sqlite`, `curl`, and `c-testsuite`.
- Run tests:
  ```sh
  cargo test -p ironoak --test coverage_c --test grammar_gaps_c
  ```
