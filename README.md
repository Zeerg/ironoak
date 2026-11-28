<p align="center">
  <img src="docs/logo.jpg" alt="Ironoak" width="320" />
</p>

<h1 align="center">Ironoak</h1>

<p align="center">
  An AST engine with hand-written AArch64 and x86_64 assembly runtimes and Rust grammar extensions.
</p>

<p align="center">
  <a href="https://github.com/Zeerg/ironoak/actions/workflows/ci.yml">
    <img src="https://github.com/Zeerg/ironoak/actions/workflows/ci.yml/badge.svg" alt="CI" />
  </a>
</p>

The runtime performs byte lexing, LR parsing, node construction, error recovery,
token-cache invalidation, and indexed child lookup. It has no allocator, parser
callbacks, or Rust parser fallback. Rust owns buffers and compiles grammar tables.

This is a working foundation, not a Tree-sitter replacement. It uses canonical
LR(1), not GLR. Incremental parsing reuses an unchanged token prefix, then rebuilds
the tree. It does not yet reuse subtrees or provide Tree-sitter query compatibility.

## Build and Run

Requirements: an AArch64 (macOS/Linux) or x86_64 (macOS/Linux/Windows) host,
Rust 1.88 or later, Clang (`clang` or `clang-cl` on Windows), and `ar`/`lib.exe`/`llvm-lib`.
Native AArch64 macOS and x86_64 macOS (Rosetta 2) are tested; Linux ELF and Windows
COFF/Win64 builds are cross-checked. Other architectures fail the build; there is no
portable fallback. The workspace has no third-party dependencies.

```sh
cargo test --workspace
cargo build --workspace --release
cargo run -p ironoak -- examples/sample.json --stats
cargo run -p ironoak -- --language bash examples/sample.bash --stats
cargo run -p ironoak -- --language python grammars/python/corpus/valid.py --stats
cargo run -p ironoak -- --language rust grammars/rust/corpus/valid.rs --stats
cargo run -p ironoak -- --language php grammars/php/corpus/valid.php --stats
cargo run -p ironoak -- --language typescript grammars/typescript/corpus/valid.ts --stats
cargo run -p ironoak --example incremental
```

The CLI prints an S-expression with named nodes and anonymous punctuation.
It reads UTF-8 from a file or standard input. Exit codes are `0` for valid syntax,
`1` for syntax errors, and `2` for input or runtime errors.

## Rust API

```rust
use ironoak::{Edit, Language, Parser};

let mut parser = Parser::new(Language::json());
let old = parser.parse("[1,2,3,4,5]")?;
let new = parser.reparse("[1,2,3,40,5]", Edit {
    start_byte: 7,
    old_end_byte: 8,
    new_end_byte: 9,
})?;
assert!(!new.root().has_error());
assert!(new.statistics().reused_tokens > 0);
assert_eq!(old.source(), "[1,2,3,4,5]");
# Ok::<(), ironoak::Error>(())
```

`Tree` owns its source and nodes. Earlier trees stay valid after a reparse.
`NodeRef` exposes byte ranges, source bytes, parents, children, named children,
and error flags. Node IDs belong to one tree and can change after any edit.

`Parser::with_limits` sets node, stack, and token capacities. The assembly never
writes beyond these capacities. Exhaustion returns an error, not a partial tree.
The default limits are 65,536 nodes, 16,384 stack entries, and 65,536 tokens.
Source byte offsets are limited to `u32`.

## Bash Grammar and Corpus

`Language::bash()` and `--language bash` select the Bash grammar. JSON remains
the default. Both languages use the same assembly runtime.

The Bash extension supports simple commands, quoted words, assignments, variables,
pipelines, redirects, command lists, groups, functions, and common control structures.
It is a syntax subset, not a complete Bash parser. See `grammars/bash` for its
exact lexer restrictions. It does not execute commands or perform expansion.

The checked-in corpus contains exactly 1,000 distinct command lines across 25
families. Each family has 40 cases. A manifest assigns a stable ID to each case.
Tests parse every line with assembly and check each line separately with `bash -n`.
The syntax checker uses a cleared environment and never executes the commands.
Tests also parse the whole corpus as one script and check tree structure.
Bash must be installed for these tests.

```sh
cargo run -p ironoak-bash --example generate_corpus
cargo run -p ironoak-bash --example generate_corpus -- --check
cargo test -p ironoak --test bash
```

Files: `grammars/bash/corpus/commands.bash` and `grammars/bash/corpus/manifest.tsv`.
Do not execute the corpus. Some cases contain redirects, loops, and file commands.

The loadable extension has a separate crate to prevent entry-point collisions
when the host links several built-in grammars:

```sh
cargo build -p ironoak-bash-extension --release
target/release/ironoak --grammar ./target/release/libironoak_bash_extension.dylib examples/sample.bash
```

On Linux, use `libironoak_bash_extension.so`.

## Python and Rust

Use `Language::python()` or `Language::rust()` in the Rust API. The CLI selects
these grammars with `--language python` or `--language rust`.
Each language also has a separate loadable extension crate.

Python supports real indentation-aware blocks. The assembly lexer emits logical
newlines, indentation increases, and indentation decreases. It ignores blank
lines and suppresses newlines inside brackets. It does not rewrite source text.
Indentation uses spaces and has a maximum of 63 nonzero levels.
Python reparses rebuild all tokens until layout-state cache reuse is implemented.

Rust uses the existing byte lexer and prefix-token cache. Both language grammars
provide named syntax nodes, expressions, functions, common control flow, and
representative valid corpora. They are syntax subsets, not compiler replacements.
See `grammars/python/README.md` and `grammars/rust/README.md` for exact limits.

```sh
cargo test -p ironoak --test languages --test layout
cargo build -p ironoak-python-extension -p ironoak-rust-extension --release
target/release/ironoak --grammar ./target/release/libironoak_python_extension.dylib grammars/python/corpus/valid.py
target/release/ironoak --grammar ./target/release/libironoak_rust_extension.dylib grammars/rust/corpus/valid.rs
```

On Linux, use `.so` instead of `.dylib`. Python corpus tests use `python3` to parse
syntax without execution. Rust corpus syntax is checked with `rustfmt`.

## PHP and TypeScript

Use `Language::php()` or `Language::typescript()` in the Rust API.
The CLI selects these grammars with `--language php` or `--language typescript`.
Both use the same assembly lexer, LR parser, recovery, and complete tree builder.
Neither uses a language-specific scanner.

PHP supports variables, functions, classes, arrays, expressions, and common control flow.
TypeScript supports typed variables and functions, interfaces, type aliases,
classes, arrays, nested template expressions, and common control flow.
Template text and substitutions use immutable lexer modes in the shared runtime.
ABI1 flat grammar extensions remain supported. Bash and TypeScript publish ABI2 mode descriptors.
A nonzero `ModeAction::with_prefix(n)` emits only the first `n` matched bytes.
The lexer keeps the complete lookahead span for edit invalidation.
Prefix actions need the updated runtime; older runtimes reject them.
Existing zero-prefix actions are unchanged.
These are syntax subsets, not complete PHP or TypeScript parsers.
See `grammars/php/README.md` and `grammars/typescript/README.md` for exact limits.
PHP corpus tests require `php` and check syntax without execution.

```sh
cargo test -p ironoak --test web_languages
cargo build -p ironoak-php-extension -p ironoak-typescript-extension --release
target/release/ironoak --grammar ./target/release/libironoak_php_extension.dylib grammars/php/corpus/valid.php
target/release/ironoak --grammar ./target/release/libironoak_typescript_extension.dylib grammars/typescript/corpus/valid.ts
```

On Linux, use `.so` instead of `.dylib`.

## Shared Core Performance

The shared runtime reduces per-byte table loads and batches lexer statistics.
A generic four-byte DFA self-loop path handles long tokens.
Unit productions still create every wrapper node, but link their child directly.
Other reductions combine child linking and error-flag propagation.
Valid parses skip recovery-only orphan passes. The node count stays in a register.
These changes do not select keywords, rewrite input, or remove production nodes.

`crates/ironoak/examples/core_bench.rs` compares the current runtime with a frozen
pre-optimization library on Rust, Bash, PHP, and TypeScript.
It checks complete node arrays, token arrays, and parser metadata before timing.
The second pass caches LR tables and dimensions, initializes hot-path nodes directly,
and reduces child-link work. All capacity and node-reference checks remain.
The final local runs measured about 12 us for the real Rust API on its 1.75 KB fixture.
PHP measured 10-12 us and TypeScript 11-17 us on their 1-1.4 KB fixtures.
The complete 36.5 KB Bash corpus took about 268-274 us through the API.
These are warm, reused-parser measurements, including owned trees and copies.
Core gains were 1.21x-1.27x against the first pass and 1.31x-1.51x against the original.
Timing noise and fixture scope remain important. Synthetic long-token gains are separate.
See `tools/CORE_BENCHMARK.md` for results, timing boundaries, and reproduction steps.
These measurements do not establish a 10x gain or a Tree-sitter comparison.

## Golden Dataset

`dataset/` contains twenty pinned upstream projects across all eleven grammars.
It also contains complete framework apps, CLI tools, database scenarios, and data fixtures.
FastAPI, Flask, Gin, Echo, Axum, Actix, NestJS, Hono, Laravel, and Symfony have testable apps.
Source locks, file hashes, native checks, and parser measurements stay separate.
See `dataset/README.md` for the source index and commands.
See `dataset/RESULTS.md` for verified results and current limits.

```sh
python3.12 tools/dataset.py verify
python3.12 tools/dataset.py check fastapi flask
```

## Framework Scans

Python, JSON, Go, C, SQL, HTML, and TOML have dedicated grammar coverage suites.
See `tools/GRAMMAR_COVERAGE.md` for native syntax checks, pinned public corpora,
the corpus runner, and the distinction between syntax and language semantics.

The framework benchmark scans pinned Axum, Bash-it, Laravel, and NestJS repositories.
It includes every matching source file, including tests, examples, and fixtures.
The scan covers 5,875 files and 26,287,329 bytes without executing framework code.
Before timing, it compares complete node arrays, token arrays, and parser metadata
against the frozen pre-framework runtime with the same current grammar tables.

Recovery timing and error-free timing remain separate. Clean file counts and
clean byte counts show the grammar limits. The Tree-sitter runner times only
files that both parsers accept without diagnostics. Small shared subsets do not
establish a complete-framework parser win.
See `tools/FRAMEWORK_BENCHMARK.md` for pins, coverage, results, and reproduction steps.

## Python Declaration Index

`PythonIndexer` is a separate assembly scanner for source navigation.
It extracts classes, functions, and async functions without constructing expression ASTs.
Each record includes the name span, declaration span, line range, and nearest declaration parent.
The scanner skips comments and quoted strings and follows logical lines and indentation.
It reuses fixed-capacity arenas and returns a borrowed record slice.

```rust
use ironoak::PythonIndexer;

let source = "class Example:\n    def method(self): pass\n";
let mut indexer = PythonIndexer::new();
let records = indexer.index(source)?;
assert_eq!(records.len(), 2);
assert_eq!(records[1].parent, 0);
# Ok::<(), ironoak::Error>(())
```

This API is a structural index, not a Python syntax validator or full AST parser.
It assumes valid Python input. It treats string contents as opaque text and does
not normalize Unicode identifiers. Syntax validation remains a separate step.
Multiline non-triple f-strings and replacement expressions that reuse the outer
quote delimiter are unsupported. These forms are not present in the Django corpus.
The existing `Parser::parse` API and its grammar limits are unchanged.

The CLI provides the same scanner without constructing a grammar:

```sh
cargo run -p ironoak --release -- --index-python --stats artifacts/django-6.1.2/source/django/db/models/query.py
```

It prints declaration TSV. A zero exit status is not a Python syntax-validation result.

The Django benchmark checks every declaration against Python 3.14 AST output
before timing. See `tools/BENCHMARK_DJANGO.md` for scope and repeatable measurements.

## Grammar Extensions

Use `ironoak-grammar` to declare byte patterns and context-free productions.
The compiler builds a DFA lexer and canonical LR(1) tables. It rejects nullable
tokens, invalid symbols, ambiguous parse actions, and compiler-limit violations.
The lexer uses maximal munch. Earlier declarations win equal-length matches.
Skip tokens participate in this priority and cannot appear in productions.

The `ironoak-json` crate is a complete extension example. Its JSON grammar supports
objects, arrays, numbers, keywords, UTF-8 string bytes, and JSON escape syntax.
It does not decode strings, validate surrogate pairs, or create semantic values.

Create an extension crate with `crate-type = ["cdylib"]`. Keep its tables alive
and export the versioned entry point:

```rust
use ironoak_abi::Grammar;
use ironoak_grammar::{GrammarBuilder, OwnedGrammar, Regex};
use std::sync::OnceLock;

#[unsafe(no_mangle)]
pub extern "C" fn ironoak_grammar_v1() -> *const Grammar {
    static TABLES: OnceLock<OwnedGrammar> = OnceLock::new();
    TABLES.get_or_init(|| {
        let mut grammar = GrammarBuilder::new();
        let word = grammar.terminal("word", Regex::range(b'a', b'z').one_or_more(), true);
        grammar.skip("space", Regex::byte(b' ').one_or_more());
        let document = grammar.nonterminal("document", true);
        grammar.production(document, [word]);
        grammar.start(document);
        grammar.compile().expect("valid grammar")
    }).as_abi()
}
```

Load the JSON extension on macOS:

```sh
cargo build -p ironoak-json --release
cargo run -p ironoak -- --grammar ./target/release/libironoak_json.dylib examples/sample.json
```

On Linux, use `libironoak_json.so`. The Rust host provides `unsafe Extension::load`.
A language borrows its extension, so the library cannot unload while its trees
or parsers remain in use. Extensions are trusted native code, not sandboxed data.

For an in-process grammar, use `Language::from_grammar(&owned_grammar)`. See
`cargo doc -p ironoak-grammar --open` for the builder API.

## Recovery and Incrementality

Unexpected tokens become `ERROR` nodes and are deleted from the parser input.
The parser then tries the next token in the same state. At an incomplete EOF,
it returns a document containing the partial tree and an EOF error node.
Error flags propagate to containing nodes. This is basic token-deletion recovery,
not Tree-sitter's recovery search or missing-token insertion.

Each cached token records the furthest byte inspected by the DFA. An edit
invalidates the first token whose lookahead reaches the edit, plus every later
token. This handles edits that extend a token or change a failed longer match.
The host checks the edit against both sources before it invokes assembly.
Lexing resumes after the retained prefix. LR parsing always starts at state zero.

## Layout

| Path | Responsibility |
| --- | --- |
| `crates/ironoak/asm/aarch64.S` | Entire parsing runtime |
| `crates/abi` | Versioned C-layout descriptors and records |
| `crates/grammar` | Rust byte-regex and LR(1) table compiler |
| `grammars/json` | Built-in and loadable JSON grammar |
| `grammars/bash` | Bash grammar, generator, and 1,000-command corpus |
| `grammars/python` | Python grammar and layout-aware examples |
| `grammars/rust` | Rust grammar and source examples |
| `grammars/php` | PHP subset grammar and source examples |
| `grammars/typescript` | TypeScript subset grammar and source examples |
| `crates/ironoak/src` | Safe memory host, loader, tree API, and CLI |
| `crates/ironoak/tests` | Runtime, recovery, edit, and capacity checks |
| `docs/abi.md` | Assembly ABI and caller obligations |

## Current Limits

No GLR, precedence declarations, parser-state-dependent lexing, external scanners, field
names, query language, subtree reuse, or stable cross-edit node identities.
Whitespace is cached but omitted from the tree. All productions remain visible,
so the result is a concrete syntax tree with named AST nodes.

Initial local comparisons are recorded in `tools/benchmark/README.md`.
They use generated shared Bash inputs and do not establish general performance.
The isolated benchmark workspace has Tree-sitter dependencies; the engine workspace does not.
DFA tables use 256 transitions per state. Canonical LR(1) tables can grow quickly.
The host copies source and node storage
for each returned tree. Pathological lexer patterns and recovery can take
quadratic time. The current implementation is a correctness baseline.
