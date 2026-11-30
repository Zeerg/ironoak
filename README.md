<p align="center">
  <a href="https://github.com/ironoak-sec/ironoak/actions/workflows/ci.yml">
    <img src="https://github.com/ironoak-sec/ironoak/actions/workflows/ci.yml/badge.svg" alt="CI" />
  </a>
</p>

<p align="center">
  <img src="docs/logo.jpg" alt="Ironoak" width="320" />
</p>

<p align="center">
  <strong>A zero-dependency AArch64 and x86_64 assembly AST engine</strong>
</p>

---

## Overview

Ironoak compiles byte-regex lexers and deterministic canonical LR(1) grammars in Rust, then executes **all** lexing, parsing, tree construction, error recovery, and incremental prefix invalidation inside hand-written **AArch64** and **x86_64** assembly—with no allocator, no runtime callbacks, and no third-party dependencies.

### Why Ironoak?
- **Pure assembly runtime:** Fixed-capacity, allocation-free execution across macOS, Linux, and Windows (`aarch64` and `x86_64`), designed to reuse a single parser arena across tens of thousands of files with zero heap churn.
- **23 built-in language modes, millisecond cold boot:** All built-in grammars are precompiled at build time into RLE-compressed `IRONOAK2` images and embedded directly in the binary—eliminating startup grammar compilation.
- **Polyglot from day one:** Covers systems, web, backend, shell, database, markup, and config languages in one static binary—enabling cross-language code graphs and secondary sink parsing (e.g. parsing embedded SQL, Bash, or HTML inside application code).
- **Structural queries, parallel batch parsing & fast navigation:** Includes a flat contiguous `Tree` / `NodeRef` / `TreeCursor` API, structural S-expression `Query` matching, incremental `PrefixSnapshot` reparsing, host-adaptive multi-core `ParallelParser` / `parse_polyglot_map` scheduling, and a dedicated assembly `PythonIndexer`.
- **Zero third-party dependencies:** The core engine workspace depends only on the Rust standard library and a system assembler (`clang`).

## Roadmap

Ironoak is built in three layers:

1. **Assembly Parsing Core *(built)*** — Hand-written AArch64 + x86_64 runtime, 23 precompiled languages, ABI v1–v5 (lexer modes, lexical scope bindings, bounded disambiguation, incremental prefix resume), structural `Query` API, host-adaptive `ParallelParser`, and 18 loadable `.dylib`/`.so`/`.dll` grammar extensions.
2. **Unified Semantic IR & Intra-Procedural Taint (`crates/ir`) *(built)*** — Zero-dependency polyglot Semantic IR (`WorkspaceIr` / `FileIr`), iterative CST→IR lowerers across all 23 languages, per-function CFGs, worklist intra-procedural taint analysis (`source → sanitizer → sink`), declarative `.ioq` Query & Rule DSL, and the `ironoak-ir` CLI.
3. **Cross-File Code-Graph Indexer & Inter-Procedural SAST *(next)*** — File-hash incremental repo indexing, cross-file definition/caller/impact resolution for AI coding agents, inter-procedural taint tracking, secondary parsing of embedded SQL/Bash/HTML sinks, and SARIF reporting.

## Supported Languages

All 23 built-in language modes are compiled at build time into embedded `IRONOAK2` images (with 16 upstream language modes additionally validated against a pinned 30,160-file golden dataset and Tree-sitter corpora in CI):

| Language | CLI / API Key | Grammar Crate & Docs |
| :--- | :--- | :--- |
| Assembly (GAS/LLVM) | `asm` | [grammars/asm](grammars/asm/README.md) |
| Bash | `bash` | [grammars/bash](grammars/bash/README.md) |
| C | `c` | [grammars/c](grammars/c/README.md) |
| C++ | `cpp` | [grammars/cpp](grammars/cpp/README.md) |
| C# | `csharp` | [grammars/csharp](grammars/csharp/README.md) |
| Dockerfile / BuildKit | `dockerfile` | [grammars/dockerfile](grammars/dockerfile/README.md) |
| Go | `go` | [grammars/go](grammars/go/README.md) |
| HCL | `hcl` | [grammars/hcl](grammars/hcl/README.md) |
| HTML | `html` | [grammars/html](grammars/html/README.md) |
| Java | `java` | [grammars/java](grammars/java/README.md) |
| JavaScript | `javascript` | [grammars/typescript](grammars/typescript/README.md) |
| JSON | `json` | [grammars/json](grammars/json/README.md) |
| Kotlin | `kotlin` | [grammars/kotlin](grammars/kotlin/README.md) |
| PHP / PHP-only | `php`, `php_only` | [grammars/php](grammars/php/README.md) |
| Python | `python` | [grammars/python](grammars/python/README.md) |
| Ruby | `ruby` | [grammars/ruby](grammars/ruby/README.md) |
| Rust | `rust` | [grammars/rust](grammars/rust/README.md) |
| SQL | `sql` | [grammars/sql](grammars/sql/README.md) |
| Swift | `swift` | [grammars/swift](grammars/swift/README.md) |
| TOML | `toml` | [grammars/toml](grammars/toml/README.md) |
| TypeScript / TSX | `typescript` | [grammars/typescript](grammars/typescript/README.md) |
| YAML (GitHub Actions / GitLab CI) | `yaml` | [grammars/yaml](grammars/yaml/README.md) |

## Quick Start

### Requirements
- **Host:** AArch64 (macOS / Linux) or x86_64 (macOS / Linux / Windows) — all 5 OS/CPU combinations are built and tested in CI.
- **Toolchain:** Rust 1.88+, Clang (`clang` or `clang-cl` on Windows), and `ar` / `llvm-lib` / `lib.exe`.

### Build & Run
```sh
# Run the full test suite (fast optimized CI profile)
cargo test --workspace --profile ci

# Build the release CLI
cargo build -p ironoak --release

# Parse files with built-in grammars
target/release/ironoak examples/sample.json --stats
target/release/ironoak --language python grammars/python/corpus/valid.py --stats
target/release/ironoak --language rust grammars/rust/corpus/valid.rs --stats
target/release/ironoak --language typescript grammars/typescript/corpus/valid.ts --stats

# Run a structural S-expression query
target/release/ironoak --language rust --query '(function_item (identifier) @fn)' grammars/rust/corpus/valid.rs

# Fast Python declaration index (classes & functions without expression ASTs)
target/release/ironoak --index-python grammars/python/corpus/valid.py
```

The CLI reads UTF-8 from a file or stdin (`-`) and exits `0` on valid syntax, `1` on syntax errors, or `2` on input/runtime errors.

## Rust API

```rust
use ironoak::{Edit, Language, Parser, Query};

let language = Language::rust();
let mut parser = Parser::new(language);

// Parse into an owned, flat-arena syntax tree
let tree = parser.parse("fn greet() { let x = 1; }")?;
assert!(!tree.root().has_error());

// Query named nodes and captures
let query = Query::new(language, "(function_item (identifier) @name)")?;
for m in tree.query(&query) {
    for capture in m.captures {
        println!("{} = {:?}", capture.name, std::str::from_utf8(capture.node.text()));
    }
}

// Incremental prefix-snapshot reparse
let updated = parser.reparse("fn greet() { let x = 42; }", Edit {
    start_byte: 21,
    old_end_byte: 22,
    new_end_byte: 23,
})?;
assert!(updated.statistics().reused_tokens > 0);
# Ok::<(), ironoak::Error>(())
```

Custom grammars can be compiled in-process via `ironoak-grammar` or loaded dynamically at runtime from `cdylib` extension crates (`grammars/<lang>/extension`):

```sh
cargo build -p ironoak-json-extension --release
target/release/ironoak --grammar ./target/release/libironoak_json_extension.dylib examples/sample.json
```

*(Use `.so` on Linux and `ironoak_json_extension.dll` on Windows.)*

## Architecture

```
Source UTF-8 bytes
       │
       ▼
┌──────────────────────────────────────────────────────────┐
│  Hand-Written Assembly Runtime (aarch64.S / x86_64.S)    │
│  • Byte DFA Lexer (8-byte/4-byte fast loops, modes,      │
│    Python indentation layout, lookahead tracking)        │
│  • Canonical LR(1) Shift-Reduce + Bounded Disambiguation │
│  • Token-Deletion Recovery & PrefixSnapshot Resume       │
│  • Zero Allocations — Strictly Bounded Caller Arenas     │
└──────────────────────────────────────────────────────────┘
       │
       ▼
┌──────────────────────────────────────────────────────────┐
│  Safe Rust Host (crates/ironoak)                         │
│  • Embedded IRONOAK2 Precompiled Tables (23 modes)       │
│  • Tree / NodeRef / TreeCursor / Query / ParallelParser  │
│  • Dynamic Extension Loader (18 cdylibs) & PythonIndexer │
└──────────────────────────────────────────────────────────┘
       │
       ▼
┌──────────────────────────────────────────────────────────┐
│  Polyglot Semantic IR & SAST Core (crates/ir)            │
│  • 23-Language CST → IR Extractors (Symbols/Calls/Scopes)│
│  • Per-Function CFG + Intra-Procedural Taint Engine      │
│  • Declarative .ioq Query & Rule DSL + ironoak-ir CLI    │
└──────────────────────────────────────────────────────────┘
```

See [docs/architecture.md](docs/architecture.md) for self-hosted DSM (Dependency Structure Matrix) graphs, hot-path pipelines, assembly control-flow diagrams, and Martin stability telemetry extracted directly by Ironoak over its own codebase.

### Workspace Layout

| Path | Responsibility |
| :--- | :--- |
| `crates/abi` | `#![no_std]` versioned C-layout ABI structs, status codes, and flags |
| `crates/grammar` | Byte-regex NFA/DFA + LR(1) table compiler and `IRONOAK1`/`IRONOAK2` serializer |
| `crates/ironoak/asm` | AArch64 and x86_64 assembly runtimes (`aarch64.S`, `x86_64.S`, `python_index*.S`) |
| `crates/ironoak/src` | Safe Rust host, buffer management, `Tree`/`Query` API, extension loader, and CLI |
| `crates/ir` | Unified polyglot Semantic IR, per-function CFG + taint engine, 23 extractors, and `.ioq` DSL |
| `grammars/*` | 21 language grammar crates (23 modes), corpora, docs, and `extension/` `cdylib` crates |
| `include/ironoak.h` | C header matching `crates/abi` |
| `dataset/` | Pinned 30,160-file golden corpus and frozen coverage baselines |
| `tools/` | Dataset verification, Tree-sitter parity harness, architecture graph renderer, and benchmark suite |

## Documentation

- [AGENTS.md](AGENTS.md) — Engineering specification, architecture invariants, and contributor/agent guide
- [docs/architecture.md](docs/architecture.md) — Self-hosted DSM architecture matrices, execution hot-path graphs, and assembly control-flow diagrams
- [docs/abi.md](docs/abi.md) — Assembly ABI specification and caller obligations
- [crates/ir/README.md](crates/ir/README.md) — Unified 23-language Semantic IR, CFG/taint engine, and `.ioq` Query & Rule DSL
- [ironoak-bench](https://github.com/ironoak-sec/ironoak-bench) — Reproducible 23-language speed benchmarks, adversarial audit, and 35,344-file Tree-sitter parity suite
- [dataset/README.md](dataset/README.md) & [dataset/RESULTS.md](dataset/RESULTS.md) — Golden dataset index and verified coverage results
- [tools/GRAMMAR_COVERAGE.md](tools/GRAMMAR_COVERAGE.md) & [tools/parity/README.md](tools/parity/README.md) — Grammar coverage suites and Tree-sitter parity methodology
- [tools/CORE_BENCHMARK.md](tools/CORE_BENCHMARK.md) & [tools/FRAMEWORK_BENCHMARK.md](tools/FRAMEWORK_BENCHMARK.md) — Runtime and framework benchmark methodology

## License

Dual-licensed under MIT or Apache-2.0.
