# Ironoak Core Architecture, DSM & Hot-Path Graphs

> **100% self-hosted architectural analysis:** Every matrix cell, module metric, assembly control-flow edge, and crate dependency in this document was extracted by **Ironoak itself** (`ironoak` + `ironoak-ir`) parsing its own Rust, AArch64/x86_64 Assembly (`.S`), C (`include/ironoak.h`), and TOML (`Cargo.toml`) codebase — **214 files (3.76 MB), 3,733 symbols, 41,363 calls, and 1,998 CFGs in 155.9 ms with 0 parse errors**.

Raw machine-readable graph data lives in [`docs/architecture/graph_data.json`](architecture/graph_data.json) and can be regenerated at any time with:

```sh
cargo run --profile ci -p ironoak-ir --example arch_graph
python3 tools/render_arch_graphs.py
```

---

## 1. Core Module Dependency Structure Matrix (DSM) & Hot Paths

![Ironoak Core Module DSM with Hot Paths](architecture/dsm_modules.svg)

### How to Read This DSM

- **Rows depend on Columns:** A cell at `(row r, col c)` reports the Ironoak-extracted coupling weight from module `r` to module `c` (`imports + resolved cross-module symbol calls + ABI/FFI links + build-time codegen edges`).
- **Strict Layered Acyclicity (0 Cross-Layer Violations):** Modules are ordered bottom-up across 6 layers (`L0 ABI` → `L1 ASM` → `L2 Compiler` → `L3 Grammars` → `L4 Host` → `L5 Semantic IR`). Every cross-layer dependency — and every single edge inside the 9-module `L2 Compiler` (`ironoak-grammar`) crate — falls strictly in the **lower triangle**, proving **0 upward architectural violations** and **0 L2 cycles**.
- **Intra-Crate Mutual Coupling (2 Dashed Amber Cells):** The only 2 entries above the diagonal live strictly *within* `L4 Host` — Rust submodules referencing shared types in their parent `ironoak/lib.rs` via `use crate::...` (`ironoak/{extension,parallel} → ironoak/lib.rs`).
- **Hot-Path Highlighting:**
  - **Orange (`runtime_hot`):** Zero-allocation parse hot path (`ironoak/lib.rs → aarch64.S / x86_64.S → ironoak-abi`, `python_index.rs → python_index*.S`, plus cold-boot `owned.rs`/`codec.rs`/`fast_tables.rs`).
  - **Teal (`ir_hot`):** Multi-core polyglot indexing, CST→IR lowering, intra-procedural CFG/taint, and `.ioq` DSL query engine.
  - **Blue (`build_cold`):** Ahead-of-time build-time grammar compilation (`build.rs → 21 grammars/* → ironoak-grammar`).

### Module Coupling & Martin Stability Telemetry (Ironoak-Extracted)

Instability is Robert C. Martin's metric $I = C_e / (C_a + C_e)$ where $C_a$ is afferent coupling (fan-in) and $C_e$ is efferent coupling (fan-out). Foundation contracts (`ironoak-abi`, `grammar/types.rs`, `ir/model.rs`) sit at $I = 0.00$ (maximally stable); leaf CLIs sit at $I = 1.00$.

| # | Layer | Module | LOC | Symbols | Calls | Fan-In ($C_a$) | Fan-Out ($C_e$) | Instability ($I$) | Path Role |
| :-: | :--- | :--- | ---: | ---: | ---: | ---: | ---: | :-: | :--- |
| 01 | L0 ABI | `ironoak-abi (lib.rs)` | 455 | 94 | 0 | **14** | 0 | `0.00` | `abi_core` |
| 02 | L0 ABI | `include/ironoak.h` | 191 | 0 | 0 | 0 | 1 | `1.00` | `abi_core` |
| 03 | L1 ASM | `asm/aarch64.S` | 3,473 | 337 | 483 | 2 | 1 | `0.33` | `runtime_hot` |
| 04 | L1 ASM | `asm/x86_64.S` | 4,335 | 424 | 157 | 2 | 1 | `0.33` | `runtime_hot` |
| 05 | L1 ASM | `asm/python_index.S` | 690 | 69 | 158 | 2 | 1 | `0.33` | `runtime_hot` |
| 06 | L1 ASM | `asm/python_index_x86_64.S` | 784 | 87 | 35 | 2 | 1 | `0.33` | `runtime_hot` |
| 07 | L2 Compiler | `grammar/types.rs` | 151 | 18 | 11 | **7** | 0 | `0.00` | `build_cold` |
| 08 | L2 Compiler | `grammar/regex.rs` | 110 | 14 | 41 | 3 | 1 | `0.25` | `build_cold` |
| 09 | L2 Compiler | `grammar/lexer.rs` | 278 | 8 | 110 | 2 | 2 | `0.50` | `build_cold` |
| 10 | L2 Compiler | `grammar/parser.rs` | 804 | 15 | 289 | 2 | 1 | `0.33` | `build_cold` |
| 11 | L2 Compiler | `grammar/owned.rs` | 402 | 28 | 114 | **4** | 2 | `0.33` | `runtime_hot` |
| 12 | L2 Compiler | `grammar/codec.rs` | 869 | 9 | 525 | 1 | 3 | `0.75` | `runtime_hot` |
| 13 | L2 Compiler | `grammar/fast_tables.rs` | 852 | 27 | 312 | 1 | 2 | `0.67` | `runtime_hot` |
| 14 | L2 Compiler | `grammar/builder.rs` | 921 | 33 | 367 | 1 | 6 | `0.86` | `build_cold` |
| 15 | L2 Compiler | `grammar/lib.rs (facade)` | 54 | 9 | 0 | 2 | 9 | `0.82` | `build_cold` |
| 16 | L3 Grammars | `grammars/* (21 crates)` | 42,007 | 344 | 22,186 | 1 | 2 | `0.67` | `build_cold` |
| 17 | L4 Host | `ironoak/build.rs` | 250 | 4 | 108 | 1 | 6 | `0.86` | `build_cold` |
| 18 | L4 Host | `ironoak/extension.rs` | 296 | 28 | 99 | 2 | 2 | `0.50` | `tool` |
| 19 | L4 Host | `ironoak/python_index.rs` | 89 | 8 | 26 | 2 | 3 | `0.60` | `runtime_hot` |
| 20 | L4 Host | `ironoak/parallel.rs` | 378 | 23 | 133 | 2 | 1 | `0.33` | `ir_hot` |
| 21 | L4 Host | `ironoak/lib.rs` | 2,816 | 169 | 987 | **5** | **7** | `0.58` | `runtime_hot` |
| 22 | L4 Host | `ironoak/main.rs (CLI)` | 308 | 6 | 142 | 0 | 3 | `1.00` | `tool` |
| 23 | L5 Semantic IR | `ir/model.rs` | 487 | 68 | 95 | **4** | 0 | `0.00` | `ir_hot` |
| 24 | L5 Semantic IR | `ir/cfg.rs (CFG+Taint)` | 350 | 14 | 108 | 3 | 1 | `0.25` | `ir_hot` |
| 25 | L5 Semantic IR | `ir/extract/* (23 langs)` | 5,635 | 165 | 2,934 | 1 | 3 | `0.75` | `ir_hot` |
| 26 | L5 Semantic IR | `ir/dsl.rs (.ioq DSL)` | 1,546 | 70 | 719 | 2 | 2 | `0.50` | `ir_hot` |
| 27 | L5 Semantic IR | `ir/lib.rs` | 440 | 16 | 119 | 1 | 6 | `0.86` | `ir_hot` |
| 28 | L5 Semantic IR | `ir/main.rs (CLI)` | 228 | 3 | 100 | 0 | 2 | `1.00` | `tool` |

---

## 2. End-to-End Core Architecture & 4 Execution Hot Paths

![Core Architecture & 4 Execution Hot Paths](architecture/architecture_hotpaths.svg)

Ironoak separates **cold ahead-of-time compilation** from **zero-allocation runtime execution** across four distinct pipelines:

1. **Path A — Runtime Zero-Alloc Assembly Parse Hot Path (`85–530 MB/s`):**
   `Parser::parse` borrows a thread-local `RECYCLED_ARENA` (zero per-file heap allocation), validates limits, and crosses a single C-ABI call (`ironoak_parse*`) into `aarch64.S` or `x86_64.S`. The assembly core writes flat 24-byte `Node` and 16-byte `Token` records directly into caller-owned contiguous arrays and returns to `Tree` / `TreeCursor` / `Query`.
2. **Path B — ABI v5 Incremental Prefix-Resume Hot Path:**
   `Parser::reparse` invokes NEON/SSE2 `ironoak_invalidate` to compute the safe unchanged token prefix, restores the nearest 640-byte `PrefixSnapshot` (including stack, Python/YAML layout state, and mode frame 0), and parses only the edited suffix.
3. **Path C — Multi-Core Polyglot Indexing & Semantic IR Hot Path:**
   `ironoak::parse_polyglot_map` dispatches files across persistent worker threads with language-grouped Longest-Processing-Time-First (LPT) stealing and one reused `Parser` per thread per language. Each CST is lowered directly into `FileIr` by the 23 language extractors in `crates/ir/src/extract/`, feeding per-function `FunctionCfg` construction, intra-procedural taint tracking (`analyze_intra_taint`), and declarative `.ioq` queries/rules (`eval_dsl`).
4. **Path D — Build-Time AOT Grammar Pipeline (Cold):**
   `crates/ironoak/build.rs` compiles all 21 grammar crates (23 modes) in parallel via `ironoak-grammar` (byte-regex → NFA/DFA + canonical LR(1) + `FastTables` → word-RLE `IRONOAK2`), assembles `aarch64.S`/`x86_64.S`/`python_index*.S` via `clang` + `ar` into `libironoak_runtime.a`, and embeds the 21 `.ir2` images via `include_bytes!` for lazy millisecond cold boot.

---

## 3. Assembly Runtime Control-Flow & Hot-Loop Graph

![Assembly Runtime Hot-Loop Control-Flow Graph](architecture/asm_hotpath.svg)

Extracted directly by Ironoak's own `asm` parser (`Language::asm()`) over `crates/ironoak/asm/aarch64.S` (**335 labels, 483 branch/call edges**) and `crates/ironoak/asm/x86_64.S` (**352 labels, 157 branch/call edges**), the assembly runtime isolates its cold paths off the inner per-byte / per-token loop while maintaining strict **AArch64 ↔ x86_64 symmetry**:

| Runtime Stage | Heat Class | AArch64 Labels | x86_64 Labels | Role |
| :--- | :--- | ---: | ---: | :--- |
| **ABI v1–v5 Entrypoints** | `hot` | 6 | 6 | Public C-ABI entrypoints (+ 2 in `python_index*.S` = **8/8 verified identical**) |
| **Byte-DFA Lexer & Mode Stack** | `hot_loop` | 88 | 89 | Flat 256-byte transition DFA, SIMD/word fast-paths, ABI v2 mode & capture frames |
| **Canonical LR(1) Core & FastTables** | `hot_loop` | 43 | 50 | Action/Goto dispatch, `FastTables` combined shift/reduce, 24-byte `Node` arena push |
| **Python/YAML Indentation Layout** | `hot` | 33 | 33 | SIMD newline scan + `INDENT` / `DEDENT` emission (snapshotted in ABI v5) |
| **NEON/SSE2 Invalidate & Prefix Resume** | `hot` | 20 | 21 | Vectorized token-offset invalidation + 640-byte `PrefixSnapshot` save/restore |
| **Table Validation & Init** | `cold` | 65 | 71 | Upfront ABI version, pointer, capacity, and `FastTables` header validation |
| **ABI v3 Lexical Scope Bindings** | `cold` | 40 | 41 | Scoped name-binding stack & open-addressed classifier hash (C/C++/C#) |
| **ABI v4 Bounded Disambiguation** | `cold` | 32 | 33 | Bounded conflict decision log, checkpointing, and deterministic rollback |
| **Token-Deletion Recovery & Guards** | `cold` | 8 | 8 | Deterministic error recovery & capacity exhaustion status exits (zero OOB writes) |

---

## 4. Full Workspace 43-Crate DSM (Ironoak TOML Parser)

![Workspace 43-Crate DSM](architecture/dsm_crates.svg)

Generated directly by Ironoak's own TOML parser (`Language::toml()`) reading all **43 workspace `Cargo.toml` manifests** (`4 core crates + 21 built-in grammar crates + 18 loadable cdylib extensions`, **0 parse errors**). The matrix visually verifies three hard architectural invariants from [`AGENTS.md`](../AGENTS.md):

1. **Strict Acyclic 4-Tier Crate DAG:** 100% lower-triangular (`ironoak-abi` → `ironoak-grammar` → `21 grammar crates` → `ironoak` → `ironoak-ir` → `18 cdylib extensions`) with **0 crate cycles**.
2. **Zero Runtime External Dependencies:** `ironoak-abi`, `ironoak-grammar`, `ironoak`, `ironoak-ir`, and 19 of 21 grammar crates have **0 external crates**. Only `ironoak-c` and `ironoak-go` use `regex-syntax` at build time for Unicode identifier table expansion (never linked into the runtime binary).
3. **Cargo `#6313` `cdylib` Isolation:** All 18 `ironoak-*-extension` crates occupy the rightmost leaf block with **0 dependents**, cleanly separated from the 21 library grammar crates compiled in `crates/ironoak`'s `[build-dependencies]` (the solid blue horizontal band).

---

## 5. Self-Hosted Verification Pipeline

```mermaid
flowchart LR
    SRC["Ironoak Workspace\n214 files · 3.76 MB\n(Rust + ASM + C + TOML)"]
    IO["ironoak + ironoak-ir\nparse_polyglot_map()\n155.9 ms · 0 errors"]
    JSON["docs/architecture/graph_data.json\n3,733 symbols · 41,363 calls · 1,998 CFGs"]
    PY["tools/render_arch_graphs.py\n(zero-dep Python stdlib)"]
    SVG["4 SVG Graphs\ndsm_modules · architecture_hotpaths\nasm_hotpath · dsm_crates"]

    SRC --> IO --> JSON --> PY --> SVG
```
