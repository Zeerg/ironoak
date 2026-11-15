# Shared Core Benchmark

This benchmark compares complete parses with the previous assembly runtime.
It uses Rust, Bash, PHP, and TypeScript grammar tables without language-specific scanners.
It does not compare against Tree-sitter, CPython, PHP, or the TypeScript compiler.
It does not demonstrate a 10x gain.

## Second-Pass Results

The second pass uses the same fixtures and grammar tables.
It adds real `Parser::parse` timing and reports all times in microseconds.
Both final runs used nine samples on the same Apple M5 Pro and compiler.
Each run compares the new runtime with one frozen baseline in the same process.
The stage2 baseline is the result of the first optimization pass.
The original baseline predates both optimization passes.
Both final runs compare full node arrays, token arrays, and parser metadata.
Each includes four valid fixtures, 400 mutations, and all repeated and synthetic cases.

Files: `artifacts/core-baseline/micro-final-stage2.csv` and `micro-final-original.csv`.
The measured assembly SHA-256 was `b156ae3db83ae6347b6cc8bd58cbd4d8a4102e827eca36ac24ee4dc92579679a`.
Later framework recovery changes are measured separately in `tools/FRAMEWORK_BENCHMARK.md`.

### Full API Latency

These are real API calls, including owned source and node copies and tree destruction.
The parser is reused. Grammar and parser construction are not timed.
Brackets show the sample minimum and maximum for each run.
Both runs are shown, not just the faster result.

| Language | Bytes | Nodes | Stage2-comparison run median [range], us | Original-comparison run median [range], us |
| --- | ---: | ---: | ---: | ---: |
| Rust | 1,751 | 1,573 | 11.950 [11.871, 12.819] | 11.846 [11.820, 11.884] |
| Bash | 36,515 | 31,808 | 267.886 [262.279, 281.314] | 274.191 [249.070, 308.085] |
| PHP | 1,036 | 1,206 | 10.261 [9.573, 11.730] | 12.458 [11.911, 24.790] |
| TypeScript | 1,382 | 1,389 | 17.143 [13.879, 22.612] | 10.893 [10.759, 10.952] |

The two API batches show scheduling variation, especially for TypeScript.
They do not support a reliable single-digit API claim.
The primary paired core measurement for PHP is 9.189 us, but that excludes API copies.
Core and API batches run at different times. Do not divide their medians to estimate API overhead.

### Against Stage2

These paired `core` results isolate the second optimization pass.
All values are microseconds per complete tree. Ratios are stage2/new medians.

| Language | Input | Stage2 median, us | New median, us | Stage2/new |
| --- | --- | ---: | ---: | ---: |
| Rust | Standard | 17.451 | 14.471 | 1.206x |
| Rust | x16 | 218.249 | 178.224 | 1.225x |
| Bash | Standard | 313.181 | 251.081 | 1.247x |
| Bash | x16 | 4,941.199 | 4,075.211 | 1.213x |
| PHP | Standard | 11.436 | 9.189 | 1.244x |
| PHP | x16 | 191.850 | 151.344 | 1.268x |
| TypeScript | Standard | 18.515 | 14.658 | 1.263x |
| TypeScript | x16 | 280.332 | 231.816 | 1.209x |

Ordinary core gains range from 1.206x to 1.268x against stage2.
Copy-inclusive approximation gains range from 1.164x to 1.264x, except TypeScript x16.
TypeScript x16 owned mode regressed to 0.983x in this noisy run.
Its old range was 217.485-286.651 us; its new range was 191.494-446.787 us.
No across-the-board owned-mode gain is claimed for this pass.
Synthetic long-token core ratios range from 0.957x to 1.009x against stage2.
The second pass targets ordinary tree construction, not a further long-token speedup.
All sample ranges remain in the CSV.

### Against Original

These are cumulative results for both optimization passes.
They come from a separate run, so absolute new times can differ from the stage2 table.

| Language | Input | Original median, us | New median, us | Original/new |
| --- | --- | ---: | ---: | ---: |
| Rust | Standard | 16.261 | 11.036 | 1.473x |
| Rust | x16 | 258.385 | 177.566 | 1.455x |
| Bash | Standard | 453.696 | 346.658 | 1.309x |
| Bash | x16 | 5,763.486 | 3,825.264 | 1.507x |
| PHP | Standard | 19.719 | 13.864 | 1.422x |
| PHP | x16 | 257.561 | 189.442 | 1.360x |
| TypeScript | Standard | 14.493 | 10.125 | 1.431x |
| TypeScript | x16 | 232.262 | 163.255 | 1.423x |

Ordinary copy-inclusive approximation gains range from 1.303x to 1.481x against the original.
Synthetic long-token core gains range from 2.105x to 2.225x against the original.
These are fixture measurements, not language-wide guarantees.
PHP and TypeScript remain syntax subsets.

### Second-Pass Checks

Debug and release each passed 81 unit/integration tests and one doctest.
Formatting, strict Clippy, the release build, and AArch64 Linux assembly compilation passed.
Both dynamic grammar loads returned zero diagnostics and unchanged node counts.
A bounded read-only review found no confirmed defects.
Linux execution remains unverified.

## First-Pass Results

The first-pass run used nine samples on an Apple M5 Pro with native macOS.
The compiler was `rustc 1.97.1 (8bab26f4f 2026-07-14)` in release mode.
All other workspace builds and tests finished before timing started.
The recorded final benchmark for that pass ran once and returned success.
All four valid fixtures and 400 mutations matched the frozen runtime exactly.
Every timed input had zero diagnostics and matched the complete old tree and token cache.

The complete output is `artifacts/core-baseline/shared-final.csv`.
Times below are microseconds per complete parse. A ratio above 1 means the new runtime was faster.

### Ordinary Inputs

These are `core` mode results. Brackets show the sample minimum and maximum.
The PHP standard case and Bash x16 case have substantial timing variation.
Do not treat their median ratios as precise estimates.

| Language | Input | Bytes | Old median [range], us | New median [range], us | Old/new |
| --- | --- | ---: | ---: | ---: | ---: |
| Rust | Standard | 1,751 | 16.211 [15.992, 16.474] | 13.490 [13.282, 15.472] | 1.202x |
| Rust | x16 | 28,016 | 256.861 [255.784, 257.562] | 215.764 [215.234, 216.693] | 1.190x |
| Bash | Standard | 36,515 | 419.263 [400.598, 507.158] | 356.142 [347.822, 553.086] | 1.177x |
| Bash | x16 | 584,240 | 7,707.516 [6,860.682, 14,475.328] | 7,207.344 [5,836.323, 9,841.385] | 1.069x |
| PHP | Standard | 1,036 | 18.970 [15.617, 26.376] | 13.458 [13.049, 22.142] | 1.410x |
| PHP | x16 | 16,457 | 249.987 [226.918, 394.811] | 226.098 [211.867, 382.085] | 1.106x |
| TypeScript | Standard | 1,382 | 18.867 [17.917, 24.561] | 17.320 [16.066, 22.244] | 1.089x |
| TypeScript | x16 | 22,112 | 231.109 [229.507, 233.900] | 198.305 [196.946, 255.789] | 1.165x |

The copy-inclusive `owned` mode retains the same output and performs equal copies.
Its ordinary-input median gains range from 1.135x to 1.224x.
These are measured gains on the fixtures, not guarantees for arbitrary source.

| Language | Input | Old median, us | New median, us | Old/new |
| --- | --- | ---: | ---: | ---: |
| Rust | Standard | 16.732 | 14.270 | 1.172x |
| Rust | x16 | 268.198 | 226.906 | 1.182x |
| Bash | Standard | 438.563 | 377.634 | 1.161x |
| Bash | x16 | 6,286.215 | 5,134.125 | 1.224x |
| PHP | Standard | 17.263 | 14.538 | 1.187x |
| PHP | x16 | 254.561 | 224.341 | 1.135x |
| TypeScript | Standard | 20.243 | 17.441 | 1.161x |
| TypeScript | x16 | 242.408 | 207.173 | 1.170x |

### Synthetic Long Tokens

These inputs stress long comments and strings, not ordinary source structure.
The core medians improve 2.143x to 2.262x on these synthetic cases.
Do not apply those ratios to general parsing.

| Language | Bytes | Old core median, us | New core median, us | Core old/new | Owned old/new |
| --- | ---: | ---: | ---: | ---: | ---: |
| Rust | 213,030 | 133.523 | 62.320 | 2.143x | 2.236x |
| Bash | 213,012 | 131.891 | 59.080 | 2.232x | 2.141x |
| PHP | 213,018 | 191.260 | 84.570 | 2.262x | 2.281x |
| TypeScript | 213,020 | 134.394 | 61.451 | 2.187x | 2.057x |

### Verification

Debug and release each passed 80 unit/integration tests and one doctest.
Formatting checks, strict Clippy, and the release workspace build passed.
Both PHP fixtures passed `php -n -l`.
TypeScript 5.9.3 parsed both TypeScript fixtures without syntax errors.
Both loadable extensions parsed their valid fixtures with zero diagnostics.
Both assembly files compiled for AArch64 Linux; Linux execution remains unverified.
A bounded assembly review found no confirmed defects. It did not measure performance.

## Changes

The shared AArch64 runtime now performs these operations:

- Load DFA pointers and state limits once per token, not once per byte.
- Batch the saturating `lexed_bytes` counter while preserving its previous values.
- Test four bytes together when each transition returns to the same accepting DFA state.
- Keep the node count in a register until the parser returns.
- Link the child of a unit production directly, while retaining its wrapper node.
- Combine child linking and error-flag propagation for other reductions.
- Skip the two recovery-only orphan passes when the diagnostic count is zero.

The second pass keeps action and symbol-flag table pointers in registers.
It initializes hot-path nodes directly and caches LR dimensions between token reads.
Multi-child reductions link the first child before the loop and write the last child once.
The goto path reuses the reduction's stack address and its already-checked next state.
Fused multiply-add instructions form LR table indexes.
The stack length stays in a register until return, including error returns.
Recovery uses a separate loop counter, so it does not overwrite the stack length.
Table-value, node-reference, and capacity checks remain in place.

The ABI, token priority, longest-match behavior, recovery output, and production nodes remain unchanged.
These changes apply to the shared runtime, not to specific keywords or declarations.

## Correctness Gate

`crates/asast/examples/core_bench.rs` loads the frozen old runtime with `dlopen`.
Both runtimes receive the same grammar and source bytes in separate, equally sized arenas.
The benchmark rejects equal entry points and equal initial parser instructions.
This detects accidental linking of the old runtime as the new runtime.

Before timing, the benchmark compares each complete initialized node and token record.
It also compares root, node count, token count, stack length, diagnostics, last error,
lexed bytes, and reused-token count. Both calls must return `OK`.
All productions remain visible, including unnamed wrapper nodes.

Each language has one valid fixture and 100 deterministic `@` insertion mutations.
Mutations must produce equal outputs. They need not parse without diagnostics.
Each timed input must produce equal outputs with zero diagnostics.
Larger repeated inputs and synthetic long-token inputs pass the same comparison.
This establishes equivalence with the old runtime, not complete language correctness.

The workspace tests also check bounded arenas, connected recovery trees, and incremental edits.
New tests cover four-byte lexer tails, unterminated tokens, and PHP/TypeScript edits.
The second pass adds raw-ABI checks for invalid shifts, reductions, gotos, DFA entries,
and production lengths, plus zero-capacity failure paths.
Native syntax checks do not execute fixture code.

## Timing Boundaries

The `core` mode times the assembly parse call with initialized, reusable arenas.
Every call starts with an empty token cache and constructs a complete tree.
It does not reuse subtrees or skip productions.

The `owned` mode adds two owned source copies and one complete node-array copy.
Both runtimes perform the same copies and destruction.
This approximates the copies in `Parser::parse`; it is not a direct API benchmark.
It excludes host validation and does not measure CLI output.

The second-pass runner also reports `api` rows for the four standard fixtures.
These time real `Parser::parse` calls with a reused parser and owned `Tree` destruction.
Both source copies, node copying, and normal API bookkeeping are included.
Parser construction, grammar validation, file reads, and CLI output are excluded.
Arena capacities match the raw benchmark and may exceed the API defaults.
The API row reports only the current runtime, not a before/after API comparison.

On macOS, the second-pass runner requests `QOS_CLASS_USER_INTERACTIVE` for its thread.
Both runtimes and API measurements receive the same request.
The runtime library and public API do not change thread priority.
This request does not pin a CPU or remove scheduling noise.

Source loading, grammar construction, output comparisons, and arena allocation are outside timing.
The benchmark warms both runtimes, then alternates engine order between samples.
Each sample repeats the parse. The iteration count targets about 80 ms per engine,
subject to a limit of 3 through 10,000 iterations.
Results use the ratio of separate old and new medians, not the median of paired ratios.
The CSV retains every sample and each engine's minimum and maximum.

The standard inputs are the checked-in valid Rust, PHP, and TypeScript fixtures,
plus Bash's 1,000-command corpus. The `_x16` inputs repeat these fixtures 16 times.
PHP repetitions retain one opening tag and one closing tag.
Repeated declarations are syntax inputs, not programs for execution or type checking.

The `_long_tokens` inputs are synthetic. Each contains a 106,496-byte comment
and a 106,496-byte string, plus a small amount of valid syntax.
They test long-token scanning and do not represent ordinary source code.

## Frozen Baseline

The baseline library was assembled before the shared-core edits.
It contains the lexer, LR parser, recovery, and complete tree construction.
It does not contain the separate Python declaration scanner.
The benchmark uses current grammar tables on both sides, including the new PHP/TypeScript subsets.
Grammar coverage changes therefore do not explain the measured runtime difference.

The second pass also uses `libasast_stage2.dylib`, frozen after the first-pass optimizations.
Its preprocessed source is `aarch64-stage2.s` in the same artifact directory.
The original library remains unchanged.

| Item | SHA-256 |
| --- | --- |
| Original `aarch64.S` | `be8120064e10082beeeb92f511d12dd7da5a347b3c7f504e2b5baf8023b2d4ea` |
| Frozen local Mach-O library | `a560c964e94931e9031cc661fcfd5716d9e5ba86d820f66e32d07234fb2ebbaf` |
| First-pass optimized `aarch64.S` | `d3cf49d78c899e6dca5be0addc53d8c99b63ab875f679e2614df75fb1367c837` |
| First-pass optimized Mach-O library | `54bd2711d27e01cd78c6eed563c5acc769129a55f7f1ab876e15e0a7ccc71e09` |

Local baseline files are in `artifacts/core-baseline/`.
`aarch64-baseline.s` is the frozen, preprocessed assembly source.
`libasast_baseline.dylib` is the original library used for timing.
These are local artifacts, not workspace dependencies.
Preserve them when moving the benchmark to another machine.
Do not build the old baseline from the current optimized source.

To rebuild the frozen preprocessed source on macOS, use a separate output path:

```sh
clang -dynamiclib -arch arm64 -x assembler artifacts/core-baseline/aarch64-baseline.s -o artifacts/core-baseline/libasast_baseline_rebuilt.dylib
```

The rebuilt library can have a different file hash because linker metadata can change.
Its source must remain the frozen baseline, not the current runtime.

## Reproduce

Run from the workspace root on AArch64 macOS. Do not run builds or tests during timing.

```sh
cargo test --workspace
cargo test --workspace --release
cargo clippy --workspace --all-targets -- -D warnings
cargo build -p asast --release --example core_bench
cargo run -p asast --release --example core_bench -- artifacts/core-baseline/libasast_stage2.dylib 9
cargo run -p asast --release --example core_bench -- artifacts/core-baseline/libasast_baseline.dylib 9
```

Use `ASAST_BENCH_LANGUAGE=rust`, `bash`, `php`, or `typescript` to select one language.
Save the CSV output if you need all samples and ranges.

The native TypeScript syntax check uses a local TypeScript 5.9.3 package.
It does not add a dependency to the engine workspace:

```sh
curl -fL https://registry.npmjs.org/typescript/-/typescript-5.9.3.tgz -o target/typescript-5.9.3.tgz
tar -xzf target/typescript-5.9.3.tgz -C target package/lib/typescript.js
node tools/check_typescript.cjs grammars/typescript/corpus/valid.ts grammars/typescript/corpus/stress.ts
```

PHP syntax checks use `php -n -l`. Neither checker executes the fixtures.
See each grammar README for its unsupported syntax.

## Measurement Limits

Early development runs were invalid. `ar crs` retained an old `runtime.o` member
after the assembly object was renamed. The linker selected that old code.
`build.rs` now recreates the exact output archive before adding the current objects.
Only runs after this fix can measure the new runtime.
The `shared-stage1.csv` and `shared-stage2.csv` files are development runs after the fix.
Several samples ran beside builds or tests and have substantial scheduling noise.
Do not select their best ratios as final results.

Second-pass development runs tested direct unit construction, LR register caching,
child linking, dimension caching, and invariant-based check removal.
`micro-stride.csv` and `micro-invariants*.csv` include rejected experiments.
Dimension caching in the source-length register gave mixed results and was removed.
Removing internal node and state checks also gave no reliable gain and was removed.
The retained version keeps those checks and caches dimensions only between token reads.
Development CSVs do not replace either final nine-sample run.

An attempted `xctrace` profile failed before useful steady-state parse samples were collected.
The optimization candidates came from source inspection and before/after measurements,
not from a successful profile ranking.

These fixtures do not establish performance on arbitrary projects or complete language grammars.
PHP and TypeScript support remains a syntax subset.
AArch64 Linux assembly compilation is checked, but Linux execution is not verified.
The Python declaration-index benchmark is separate and does not measure equivalent full-tree work.
