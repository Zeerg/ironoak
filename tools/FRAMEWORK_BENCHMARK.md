# Framework Parser Benchmark

This benchmark scans real source repositories in four languages.
The pinned revisions and source extensions are in `tools/frameworks.tsv`.
The repositories remain local artifacts. The engine does not execute their code.

## Scope

Select every regular file with the recorded extension, including tests, examples, and fixtures.
Skip `.git` directories and symbolic links. Sort paths before loading or parsing.
Report unreadable files and invalid UTF-8 instead of silently excluding them.
The initial scan found 5,875 files and 26,287,329 bytes.
It found no unreadable files, invalid UTF-8, or parser capacity failures.

| Framework | Language | Files | Source bytes |
| --- | --- | ---: | ---: |
| Axum | Rust | 302 | 1,424,512 |
| Bash-it | Bash | 343 | 718,189 |
| Laravel | PHP | 3,168 | 18,350,043 |
| NestJS | TypeScript | 2,062 | 5,794,585 |

These grammars are syntax subsets. A recovered tree is not a successful complete-language parse.
Error-free parsing also does not prove language compatibility or semantic correctness.
Do not use a fast scan of unsupported syntax as a framework-parser win against another parser.

## Exact Runtime Comparison

`core_bench` compares frozen assembly with the current assembly.
Both receive the same current grammar tables, source bytes, and arena capacities.
For every file, it compares all initialized nodes, cached tokens, and parser metadata.
This includes all error nodes and wrapper nodes. It does not compare only declarations.
It also checks complete arena reachability, parent links, child order, byte ranges,
last-child links, and ancestor error flags. These checks run outside timing.
Grammar coverage therefore cannot explain an old/new runtime timing difference within one run.

The per-file CSV records path, bytes, runtime status, diagnostic count, node count,
token count, first diagnostic byte, and the time for both parses plus output comparison.
That last time is a diagnostic measurement, not a single-parser latency.
Aggregate coverage records both clean files and clean bytes.

Timing mode reports two separate batches:

- `including_recovery`: every file that returned a successful runtime status, including syntax diagnostics.
- `zero_diagnostics`: only files that returned no syntax diagnostics.

Each batch starts with an empty token cache for every file.
It times complete core parsing with reusable arenas, not source loading or tree copying.
Sample order alternates between old and new runtimes.
The output retains medians, sample minima, and sample maxima in microseconds.

The pre-framework runtime is `artifacts/core-baseline/libasast_micro.dylib`.
Its source was the second-pass optimized runtime, before recovery changes.
Library SHA-256: `82aaf0b8b15cb1978e5c2c90eee1589d18348f45e14814ade3d401593c5359ff`.
Preprocessed source: `artifacts/core-baseline/aarch64-micro.s`.

## Reference Comparison

The separate `tools/benchmark` workspace adds a `frameworks` binary.
It uses Tree-sitter 0.27.1 and pinned Rust, Bash, PHP, and TypeScript grammars.
The engine workspace still has no third-party dependencies.

The runner reports coverage and node counts for both parsers on every file.
It times only the shared error-free files. Excluded files and bytes remain visible.
Both parsers receive the same complete file bytes and no old tree.
Timing includes each API's normal allocation, owned output, and tree destruction.
Asast uses reusable arenas; Tree-sitter uses its normal allocator.
Disk reads, parser construction, grammar construction, and coverage checks are excluded.

Tree-sitter and Asast build different trees and support different syntax.
An API ratio on a small shared subset does not establish a full-framework win.
The initial comparison had no shared clean Axum files.
Its Laravel shared subset contained only 114 bytes, mostly empty fixtures.
Those initial ratios must not be used as representative framework results.

## Reproduce

Check out each recorded revision into its recorded local directory.
Do not run framework build scripts, package scripts, tests, or source files.
Run each benchmark from the workspace root after other builds and tests finish.

```sh
cargo run -p asast --release --example core_bench -- artifacts/core-baseline/libasast_micro.dylib 0 --frameworks
cargo run -p asast --release --example core_bench -- artifacts/core-baseline/libasast_micro.dylib 9 --frameworks
cargo run --manifest-path tools/benchmark/Cargo.toml --release --bin frameworks -- --coverage-only
cargo run --manifest-path tools/benchmark/Cargo.toml --release --bin frameworks
```

For core scans, set `ASAST_BENCH_FRAMEWORK` to one recorded framework name.
For reference scans, use `ASAST_REFERENCE_FRAMEWORK` instead.
Do not run timing commands together or beside builds and tests.

## Development Results

Initial coverage before the framework syntax pass:

| Framework | Clean files | Clean bytes | Diagnostics |
| --- | ---: | ---: | ---: |
| Axum | 0 | 0 | 102,946 |
| Bash-it | 76 | 42,024 | 17,453 |
| Laravel | 22 | 114 | 1,048,311 |
| NestJS | 30 | 1,522 | 432,166 |

`artifacts/framework-core-initial.csv` retains the initial full-array comparison against the original runtime.
`framework-reference-coverage.csv` retains the initial independent reference coverage.
Development recovery timings are in `framework-core-tail.csv` and `framework-core-ordered.csv`.
Both preserved complete outputs on every file with the original grammar tables.
They are not final qualification runs and do not establish language completeness.

The shared recovery changes use ordered sibling ranges to avoid unnecessary scans.
They also avoid repeating error-flag propagation through already-marked ancestors.
The current candidate retries the previous diagnostic container before searching from the root.
Regression tests cover nested diagnostics, child-tail insertion, and empty EOF ranges.

## Fourth Syntax Pass

The fourth pass extends the same shared parser tables. The assembly runtime is unchanged.
Full-array and tree-structure checks pass on every file. No previously clean file became invalid.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 51/302 | 17,831 | 1.252 |
| Bash-it | 161/343 | 111,075 | 15.466 |
| Laravel | 1,450/3,168 | 2,696,234 | 14.693 |
| NestJS | 834/2,062 | 512,572 | 8.846 |

Raw scans: `artifacts/coverage4-rust-final.csv`, `coverage4-bash-final.csv`,
`coverage4-php-final.csv`, and `coverage4-typescript-final.csv`.
The combined scan is `artifacts/framework-core-syntax4-coverage.csv`.
Independent reference coverage is `artifacts/framework-reference-syntax4-coverage.csv`.
All Asast clean files were also clean in Tree-sitter. All 5,875 Asast records agree between runners.
Each scan compares both runtimes with the same fourth-pass grammar tables.
The scans do not time repository batches. The third-pass timings below remain historical results.
These coverage levels still do not establish a complete-framework external-parser win.

Fourth-pass debug and release suites each passed 87 unit/integration tests and one doctest.
Logs: `artifacts/qualification4-debug.log` and `artifacts/qualification4-release.log`.
Formatting, both strict Clippy checks, and the reference release build passed.
New checks cover malformed syntax, substitution command subtrees, reserved PHP method names,
PHP operator precedence, and TypeScript assertion precedence.

## Fifth Syntax Pass

The fifth pass adds typed callbacks, function types, and generic declarations to TypeScript.
It adds Rust receivers, turbofish calls, attributes, and bounded closures.
It adds PHP named/spread arguments, append indexing, and qualified expressions.
Bash and the shared runtime remain unchanged.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 71/302 | 27,036 | 1.898 |
| Bash-it | 161/343 | 111,075 | 15.466 |
| Laravel | 1,642/3,168 | 3,505,455 | 19.103 |
| NestJS | 938/2,062 | 612,418 | 10.569 |

`artifacts/framework-core-syntax5-coverage.csv` checks all 5,875 files against the frozen runtime.
Every complete arena passed the structural checks. No previously clean files were lost.
This pass does not include new batch timings. Full-framework support remains unachieved.
Debug and release each passed 87 unit/integration tests and one doctest.
Logs: `artifacts/qualification5-debug.log` and `artifacts/qualification5-release.log`.
Formatting, both strict Clippy checks, and the reference release build passed.

`artifacts/framework-reference-syntax5-coverage.csv` independently checks both parsers.
All Asast clean files were also clean in Tree-sitter. All 5,875 Asast records agree between runners.

## Sixth Syntax Pass

The sixth pass adds Rust type defaults, lifetime arguments, associated bindings, trait bounds, and async blocks.
Bash adds bounded identifier index arithmetic and literal trim patterns with spaces.
PHP adds string escape coverage, attributes, dynamic members, variadic parameters, and first-class callables.
TypeScript adds spread elements, non-null expressions, literal types, computed properties, object methods, and bounded control syntax.
The shared runtime and frozen baseline remain unchanged.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 91/302 | 38,069 | 2.672 |
| Bash-it | 169/343 | 124,376 | 17.318 |
| Laravel | 1,883/3,168 | 4,564,574 | 24.875 |
| NestJS | 1,116/2,062 | 937,848 | 16.185 |

`artifacts/framework-core-syntax6-coverage.csv` checks all 5,875 files against the frozen runtime.
Every complete arena passed the structural checks. No fifth-pass clean file was lost.
All four expanded fixtures passed host parsing with connected-tree checks.
New tests check PHP attributes, hash comments, bitwise precedence, TypeScript subtrees, and malformed syntax.
No new batch timings were collected. Complete-framework support remains unachieved.
Debug and release each passed 92 unit/integration tests and one doctest.
Logs: `artifacts/qualification6-debug.log` and `artifacts/qualification6-release.log`.
Formatting, both strict Clippy checks, and the reference release build passed.

`artifacts/framework-reference-syntax6-coverage.csv` independently checks both parsers.
All Asast clean files were also clean in Tree-sitter. All 5,875 Asast records agree between runners.

## Seventh Syntax Pass

The seventh pass adds Rust tuple locals, typed/multiple closure parameters, move closures, and async move blocks.
PHP adds `try`/`catch`/`finally`, `match`, anonymous classes, class constants, readonly properties, and `??=`.
TypeScript adds parenthesized unions, type-member forms, generic methods, interface extension, optional calls, and call-based class extension.
Bash, the shared runtime, and the frozen baseline remain unchanged.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 103/302 | 46,962 | 3.297 |
| Bash-it | 169/343 | 124,376 | 17.318 |
| Laravel | 2,146/3,168 | 6,111,454 | 33.305 |
| NestJS | 1,164/2,062 | 1,000,829 | 17.272 |

`artifacts/framework-core-syntax7-coverage.csv` checks all 5,875 files against the frozen runtime.
Every complete arena passed the structural checks. No sixth-pass clean file was lost.
All 16 host language tests passed, including all expanded fixtures and malformed syntax cases.
No new batch timings were collected. Complete-framework support remains unachieved.
Debug and release each passed 94 unit/integration tests and one doctest.
Logs: `artifacts/qualification7-debug.log` and `artifacts/qualification7-release.log`.
Formatting, both strict Clippy checks, and the reference release build passed.

`artifacts/framework-reference-syntax7-coverage.csv` independently checks both parsers.
All Asast clean files were also clean in Tree-sitter. All 5,875 Asast records agree between runners.

## Eighth Syntax Pass

The eighth pass adds Rust struct expressions, tuple expressions, callable types, numeric tuple fields, attributes, and item macros.
Rust conditions use separate expression rules to keep body braces distinct from struct literals.
PHP adds dynamic constructors, clone expressions, direct-variable increment operators, contextual names, and the `null` type.
TypeScript adds named and async function expressions and structured object bindings in local declarations.
Bash, the shared runtime, and the frozen baseline remain unchanged.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 136/302 | 117,695 | 8.262 |
| Bash-it | 169/343 | 124,376 | 17.318 |
| Laravel | 2,287/3,168 | 7,459,696 | 40.652 |
| NestJS | 1,197/2,062 | 1,060,777 | 18.306 |

`artifacts/framework-core-syntax8-coverage.csv` checks all 5,875 files against the frozen runtime.
Every complete arena passed the structural checks. No seventh-pass clean file was lost.
The host tests check named subtrees and malformed forms for the new syntax.
The expanded trusted fixtures passed native syntax checks for Rust, PHP, and TypeScript.
No new batch timings were collected. Complete-framework support remains unachieved.
Debug and release each passed 98 unit/integration tests and one doctest.
Logs: `artifacts/qualification8-debug.log` and `artifacts/qualification8-release.log`.
Formatting, both strict Clippy checks, and the reference release build passed.

`artifacts/framework-reference-syntax8-coverage.csv` independently checks both parsers.
All Asast clean files were also clean in Tree-sitter. All 5,875 Asast records agree between runners.

## Ninth Syntax Pass

The ninth pass adds Rust recursive tuple and tuple-struct patterns, let-else, and let-conditions.
Bash adds scalar, array, and command-substitution append assignments.
PHP adds qualified type contexts, static and typed arrows, dynamic method calls, and bounded loop forms.
TypeScript adds mixed arrow parameters, return annotations, array bindings, and bounded type-member forms.
The shared runtime and frozen baseline remain unchanged.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 157/302 | 171,795 | 12.060 |
| Bash-it | 180/343 | 145,226 | 20.221 |
| Laravel | 2,370/3,168 | 8,052,670 | 43.884 |
| NestJS | 1,238/2,062 | 1,153,758 | 19.911 |

`artifacts/framework-core-syntax9-coverage.csv` checks all 5,875 files against the frozen runtime.
Every complete arena passed the structural checks. No eighth-pass clean file was lost.
All 24 host language tests passed, including the expanded fixtures and malformed syntax cases.
No new batch timings were collected. Complete-framework support remains unachieved.
Debug and release each passed 103 unit/integration tests and one doctest.
Logs: `artifacts/qualification9-debug.log` and `artifacts/qualification9-release.log`.
Formatting, both strict Clippy checks, and the reference release build passed.

`artifacts/framework-reference-syntax9-coverage.csv` independently checks both parsers.
All Asast clean files were also clean in Tree-sitter. All 5,875 Asast records agree between runners.

## Tenth Syntax Pass

The tenth pass adds PHP assignment operands with native prefix and logical grouping, fallback assignments, compound assignments, and object casts.
Rust adds bounded block items and generic trait method signatures.
TypeScript adds index signatures and dynamic import expressions with one or two arguments.
Bash, the shared runtime, and the frozen baseline remain unchanged.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 158/302 | 172,938 | 12.140 |
| Bash-it | 180/343 | 145,226 | 20.221 |
| Laravel | 2,455/3,168 | 8,971,009 | 48.888 |
| NestJS | 1,244/2,062 | 1,158,916 | 20.000 |

`artifacts/framework-core-syntax10-coverage.csv` checks all 5,875 files against the frozen runtime.
Every complete arena passed the structural checks. No ninth-pass clean file was lost.
All 27 host language tests passed, including expanded fixtures and malformed syntax cases.
No new batch timings were collected. Complete-framework support remains unachieved.
Debug and release each passed 106 unit/integration tests and one doctest.
Logs: `artifacts/qualification10-debug.log` and `artifacts/qualification10-release.log`.
Formatting, both strict Clippy checks, and the reference release build passed.

`artifacts/framework-reference-syntax10-coverage.csv` independently checks both parsers.
All Asast clean files were also clean in Tree-sitter. All 5,875 Asast records agree between runners.

## Eleventh Syntax Pass

The eleventh pass adds PHP trait adaptations, nullsafe access, and leading-qualified constructors.
Rust adds match expressions, guards, and bounded recursive patterns.
TypeScript adds conditional expressions, one-name parenthesized arrows, enums, and overload signatures.
The TypeScript grammar keeps bare-name prefixes separate from other parenthesized expressions.
It does not accept numeric or member expressions as arrow parameters.
Bash, the shared runtime, and the frozen baseline remain unchanged.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 167/302 | 193,004 | 13.549 |
| Bash-it | 180/343 | 145,226 | 20.221 |
| Laravel | 2,528/3,168 | 9,836,085 | 53.603 |
| NestJS | 1,308/2,062 | 1,250,267 | 21.576 |

`artifacts/framework-core-syntax11-coverage.csv` checks all 5,875 files against the frozen runtime.
Every complete arena passed the structural checks. No tenth-pass clean file was lost.
All 31 host language tests passed, including expanded fixtures and malformed syntax cases.
The Rust, PHP, and TypeScript trusted fixtures passed their native syntax checks.
No new batch timings were collected. Complete-framework support remains unachieved.
Debug and release each passed 111 unit/integration tests and one doctest.
Logs: `artifacts/qualification11-debug.log` and `artifacts/qualification11-release.log`.
Formatting, both strict Clippy checks, and the reference release build passed.

`artifacts/framework-reference-syntax11-coverage.csv` independently checks both parsers.
All Asast clean files were also clean in Tree-sitter. All 5,875 Asast records agree between runners.

## Shared Lexer Modes

The next architecture pass adds immutable lexer modes to the shared assembly runtime.
ABI1 descriptors remain 88 bytes. ABI2 adds mode starts and token actions in a 112-byte descriptor.
Token and context layouts remain 16 and 96 bytes.
The frozen baseline library is unchanged.

TypeScript templates now retain text, escapes, nested templates, and substitution expressions.
Brace depth keeps object and function bodies inside their substitution.
Fresh and incremental template parses produce identical complete node arrays in bounded mutation tests.
Raw mode tests cover invalid tables, underflow, capacity failures, skipped tokens, and cache replay.
Both ABI1 and ABI2 extension loading passed trusted fixture checks.
The updated assembly cross-assembled for AArch64 Linux. Linux execution remains unverified.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 167/302 | 193,004 | 13.549 |
| Bash-it | 180/343 | 145,226 | 20.221 |
| Laravel | 2,528/3,168 | 9,836,085 | 53.603 |
| NestJS | 1,423/2,062 | 1,448,466 | 24.997 |

`artifacts/framework-core-modes12-coverage.csv` checks all 5,875 files and complete arenas.
No eleventh-pass clean file was lost. ABI1 grammars retain exact frozen-runtime output comparisons.
For ABI2, a separate byte-at-a-time lexer supplies the expected complete token array.
The frozen ABI1 parser consumes those cached tokens without lexing them.
Its complete node array and parser metadata match the current mode runtime.
Lexing and cache-use statistics differ by design and are checked separately.
These checks do not compare ABI2 lexer performance against the ABI1 baseline.
No new batch timing samples were collected.
Debug and release each passed 118 unit/integration tests and one doctest.
Logs: `artifacts/qualification12-debug.log` and `artifacts/qualification12-release.log`.
Formatting, both strict Clippy checks, and the reference release build passed.
`artifacts/framework-reference-modes12-coverage.csv` independently checks both parsers.
All 5,875 Asast records agree between runners. All Asast clean files were also clean in Tree-sitter.

## Structured Bash Words

The thirteenth pass replaces Bash's opaque word token with structured word parts.
Quote nodes retain text and escapes. Parameter nodes retain nested expansions, operations, and command subtrees.
Visible horizontal spaces preserve word boundaries. Interior hashes remain word text after quoted or expanded parts.
The shared mode runtime adds SWITCH and ENTER actions for bounded lexical state transitions.
Both actions preserve saved delimiter depth. Raw-table tests reject invalid mode IDs and check capacity failures.
The ABI record sizes and frozen baseline are unchanged.
Rust adds where-constrained generic local functions, including async forms.
PHP adds abstract, final, and readonly classes with qualified inheritance and interface names.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 167/302 | 193,004 | 13.549 |
| Bash-it | 299/343 | 448,702 | 62.477 |
| Laravel | 2,561/3,168 | 10,035,338 | 54.688 |
| NestJS | 1,423/2,062 | 1,448,466 | 24.997 |

`artifacts/framework-core-syntax13-coverage.csv` checks all 5,875 files and complete arenas.
No twelfth-pass clean file was lost. ABI1 full-array checks and ABI2 lexer-oracle checks passed.
All 33 host language tests, 11 Bash tests, and four mode-runtime tests passed.
The Bash tests retain the 1,000-case native syntax corpus and add a trusted nested-word syntax fixture.
That new fixture is separate from the policy-blocked standalone framework syntax check.
Fresh and incremental mode-edit tests compare complete node arrays.
The Bash ABI2 extension parsed the trusted framework fixture with 4,185 nodes and no diagnostics.
The assembly cross-assembled for AArch64 Linux. Linux execution remains unverified.
No new timing samples were collected. Complete-framework support remains unachieved.
Debug and release each passed 123 unit/integration tests and one doctest.
Logs: `artifacts/qualification13-debug.log` and `artifacts/qualification13-release.log`.
Formatting, both strict Clippy checks, and the reference release build passed.
`artifacts/framework-reference-syntax13-coverage.csv` independently checks both parsers.
All 5,875 Asast records agree between runners.
Two Asast-clean Bash files have Tree-sitter diagnostics. They are not in the shared-clean subset.
That subset contains 297 Bash files and 441,361 bytes, not all 299 Asast-clean files.
The differences occur at assignment-only commands with redirects and `||`, and a redirected subshell inside command substitution.
Diagnostic ranges are in `artifacts/framework-reference-bash13-diagnostics.log`.
The other three frameworks have matching Asast-clean and shared-clean coverage.

## Arithmetic And Statements

The fourteenth pass adds structured Bash arithmetic expansions, commands, and arithmetic `for` headers.
Separate base and group modes preserve nested `)` and `))` delimiters without source callbacks.
Arithmetic nodes retain assignment, conditional, logical, bitwise, comparison, shift, arithmetic, and power precedence.
Bash also adds indirect parameters, nested index expansions, bounded slices, and `select` loops.
Rust adds block-arm comma omission, pattern alternatives, return arm values, and more local function forms.
Scalar match arms still require separators. Block arms retain a distinct `block_match_arm` production.
TypeScript adds try/catch/finally statements and decimal integer separators.
Explicit keyword property and method rules preserve existing `catch` methods without making `finally` an expression name.
Destructured TypeScript parameters remain unsupported after measured LR conflicts.
The runtime and compiler remain unchanged from pass thirteen.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 173/302 | 217,733 | 15.285 |
| Bash-it | 323/343 | 559,153 | 77.856 |
| Laravel | 2,561/3,168 | 10,035,338 | 54.688 |
| NestJS | 1,447/2,062 | 1,540,685 | 26.588 |

`artifacts/framework-core-syntax14-coverage.csv` checks all 5,875 files and complete arenas.
No thirteenth-pass clean file was lost. ABI1 full-array checks and ABI2 lexer-oracle checks passed.
All 35 host language tests, 12 Bash tests, and four mode-runtime tests passed.
New arithmetic tests include native syntax checks of a trusted fixture, exact subtree ranges, malformed cases, and bounded mode edits.
No downloaded Bash framework source received a native syntax check.
No new timing samples were collected. Complete-framework support remains unachieved.
Debug and release each passed 126 unit/integration tests and one doctest.
Logs: `artifacts/qualification14-debug.log` and `artifacts/qualification14-release.log`.
Formatting, both strict Clippy checks, and the reference release build passed.
`artifacts/framework-reference-syntax14-coverage.csv` independently checks both parsers.
All 5,875 Asast records agree between runners.
Five Asast-clean Bash files have Tree-sitter diagnostics and remain outside the shared-clean subset.
That subset contains 318 Bash files and 533,189 bytes.
The files are `bundler.completion.bash`, `sqlmap.completion.bash`, `colors.plugin.bash`, `history-eternal.plugin.bash`, and `hawaii50.theme.bash`.
Diagnostic ranges are in `artifacts/framework-reference-bash14-diagnostics.log`.
These differences do not prove whole-file Bash validity.
The other three frameworks have matching Asast-clean and shared-clean coverage.

## Regex And Constructors

The fifteenth pass adds structured Bash regex operands and nested extended globs.
Regex nodes retain groups, bracket expressions, POSIX classes, quoted parts, and expansion subtrees.
Bash also adds string comparisons, remainder tokens in parameter indices, and subshell function bodies with `()`.
Rust adds ASCII byte strings and byte characters as expression and match-pattern literals.
TypeScript adds qualified constructors without type arguments in all three expression contexts.
The runtime and compiler remain unchanged from pass thirteen.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 174/302 | 221,179 | 15.527 |
| Bash-it | 335/343 | 663,173 | 92.340 |
| Laravel | 2,561/3,168 | 10,035,338 | 54.688 |
| NestJS | 1,456/2,062 | 1,584,937 | 27.352 |

`artifacts/framework-core-syntax15-coverage.csv` checks all 5,875 files and complete arenas.
No fourteenth-pass clean file was lost. ABI1 full-array checks and ABI2 lexer-oracle checks passed.
The eight remaining Bash files first fail at here-documents, which remain unsupported.
Trusted host fixtures check exact subtree ranges and malformed inputs.
Native syntax checks cover trusted fixtures only. Extglob fixtures enable that Bash option before parsing.
No new timing samples were collected. Complete-framework support remains unachieved.
Debug and release each passed 130 unit/integration tests and one doctest.
Logs: `artifacts/qualification15-debug.log` and `artifacts/qualification15-release.log`.
Formatting, both strict Clippy checks, and the reference release build passed.
`artifacts/framework-reference-syntax15-coverage.csv` independently checks both parsers.
All 5,875 Asast records agree between runners.
The same five Bash reference differences remain outside the shared-clean subset.
That subset contains 330 Bash files and 637,209 bytes.
The other three frameworks have matching Asast-clean and shared-clean coverage.

## Captured Delimiters

The sixteenth pass adds generic CAPTURE and BEGIN lexer actions.
The runtime stores bounded delimiter spans in internal mode frames and matches closing lines before DFA scanning.
Public ABI record sizes remain unchanged. Prefix-cache replay restores delimiter state and preserves inspected-byte bounds.
Bash uses these actions for literal and expanded here-document bodies.
The AST retains delimiter tokens, body text, nested parameters, arithmetic, and command-substitution productions.
The grammar supports one nonempty bare or wholly quoted delimiter per header line.
Composite quoted delimiters, multiple pending redirects, and backticks remain unsupported.
This is complete coverage of the pinned Bash-it corpus, not complete Bash language support.
No downloaded Bash framework source received a native syntax check.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 174/302 | 221,179 | 15.527 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 2,561/3,168 | 10,035,338 | 54.688 |
| NestJS | 1,456/2,062 | 1,584,937 | 27.352 |

`artifacts/framework-core-syntax16-coverage.csv` checks all 5,875 files and complete arenas.
No fifteenth-pass clean file was lost. ABI1 full-array checks and ABI2 lexer-oracle checks passed.
Generic tests check invalid descriptors, capture underflow, duplicate pending capture, depth limits, line matching, and bounded edits.
Trusted Bash fixtures check native syntax, exact body subtrees, malformed inputs, and fresh/incremental node arrays.
The assembly cross-assembled for AArch64 Linux. Linux execution remains unverified.
Assembly SHA-256: `90f377bea9b50874b74770742ab9e1543414aeb68677b57079987349938d9c5f`.
Debug and release each passed 135 unit/integration tests and one doctest.
Logs: `artifacts/qualification16-debug.log` and `artifacts/qualification16-release.log`.
Formatting, both strict Clippy checks, and the reference release build passed.
`artifacts/framework-reference-syntax16-coverage.csv` independently checks both parsers.
All 5,875 Asast records agree between runners.
The shared-clean Bash subset contains 338 files and 692,225 bytes, which is every Tree-sitter-clean Bash file.
The same five Bash reference differences remain excluded. They do not prove whole-file language compatibility.
Bash timing now qualifies for a representative shared-clean measurement. Other framework timings remain deferred.

`artifacts/framework-reference-bash16-timing.csv` records nine alternating-order API timing samples.
The run includes all 338 Tree-sitter-clean Bash files, totaling 692,225 bytes.
Asast's median batch time is 5,975.427 microseconds, with a 5,843.708 to 6,145.552 range.
Tree-sitter's median is 30,421.552 microseconds, with a 30,080.709 to 32,767.469 range.
The median ratio is 5.091 times faster for Asast on this shared-clean batch.
Both APIs build and destroy complete trees. Their tree schemas differ.
Five Tree-sitter-diagnostic files remain excluded from timing, while Asast parses all 343 files without diagnostics.
This is a representative Bash-it API result, not a complete Bash-language or four-language win.
No other builds or tests ran during this timing command.

## Literal And Type Coverage

The seventeenth pass extends the existing grammar tables without changing the shared runtime.
PHP adds float variants, numeric separators, prefixed integers, literal types, reference foreach bindings, and bounded include and yield statements.
The spaceship operator retains equality precedence, including assignment operands.
Rust adds one-lifetime higher-ranked bounds, dynamic trait objects, and bare nested use globs.
Rust use groups now reject repeated trailing commas.
TypeScript adds typed rest arrow parameters and anonymous class expressions.
Trusted host tests check exact subtree ranges and malformed inputs for these forms.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 177/302 | 230,865 | 16.207 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 2,639/3,168 | 11,484,134 | 62.584 |
| NestJS | 1,466/2,062 | 1,642,681 | 28.349 |

`artifacts/framework-core-syntax17-coverage.csv` checks complete arrays and arenas for all 5,875 files.
No sixteenth-pass clean file was lost. The frozen library and shared runtime hashes remain unchanged.
`artifacts/framework-reference-syntax17-coverage.csv` independently checks both parsers.
All 5,875 Asast records agree between runners. The same five Bash reference differences remain excluded.
Debug and release each passed 138 unit/integration tests and one doctest.
Logs: `artifacts/qualification17-debug.log` and `artifacts/qualification17-release.log`.
Formatting, both strict Clippy checks, and the reference release build passed.
No new timing samples were collected. The other three framework wins remain unachieved.

## Context And Item Coverage

The eighteenth pass extends PHP contextual names, reference parameters, and structured increment targets.
It adds unit and backed enums, plus nested variable-list bindings in foreach statements.
The PHP canonical compiler budget is bounded at 24,576 states and 12,000,000 items.
Rust adds structured macro definitions and plain const functions at module and block scope.
Macro matcher and transcriber groups retain metavariable, substitution, and repetition nodes.
Macro definitions use braces and semicolon-separated arms, with an optional final semicolon.
Fragment names and macro matching semantics remain unchecked.
The TypeScript default-arrow trial failed compilation and was removed. Its seventeenth-pass grammar hash is unchanged.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 185/302 | 274,293 | 19.255 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 2,822/3,168 | 14,798,664 | 80.646 |
| NestJS | 1,466/2,062 | 1,642,681 | 28.349 |

`artifacts/framework-core-syntax18-coverage.csv` checks complete arrays and arenas for all 5,875 files.
No seventeenth-pass clean file was lost. The frozen library and shared runtime hashes remain unchanged.
`artifacts/framework-reference-syntax18-coverage.csv` independently checks both parsers.
All 5,875 Asast records agree between runners. The same five Bash reference differences remain excluded.
Trusted host tests check exact subtree ranges and malformed inputs for all new supported forms.
Debug and release each passed 141 unit/integration tests and one doctest.
Logs: `artifacts/qualification18-debug.log` and `artifacts/qualification18-release.log`.
Formatting, both strict Clippy checks, and the reference release build passed.
No new timing samples were collected. Rust, PHP, and TypeScript still have unsupported framework files.

## Signature And Default Coverage

The nineteenth pass adds PHP absolute inheritance names and legal readonly class modifier pairs.
It adds abstract-prefixed method signatures and arrow functions in coalescing and conditional fallback positions.
Rust adds generic trait method where clauses, async block function return types, struct bindings, and identifier-at-pattern bindings.
TypeScript adds a shared parenthesized identifier-assignment form for untyped default arrows.
Member and indexed assignments remain valid grouped expressions, but cannot become arrow parameters.
Single default arrows still omit return annotations. Async default-first arrows remain unsupported.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 190/302 | 302,455 | 21.232 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 2,869/3,168 | 15,491,229 | 84.421 |
| NestJS | 1,467/2,062 | 1,657,901 | 28.611 |

`artifacts/framework-core-syntax19-coverage.csv` checks complete arrays and arenas for all 5,875 files.
No eighteenth-pass clean file was lost. The pass gains 53 clean files and 735,947 clean bytes.
The frozen library, shared runtime, and Bash grammar hashes remain unchanged.
`artifacts/framework-reference-syntax19-coverage.csv` independently checks both parsers.
All 5,875 Asast records agree between runners. The same five Bash reference differences remain excluded.
Five new host tests check exact named subtree ranges and malformed inputs.
Trusted PHP, Rust, and TypeScript syntax fixtures passed their native checks without execution.
Debug and release each passed 146 unit/integration tests and one doctest.
Logs: `artifacts/qualification19-debug.log` and `artifacts/qualification19-release.log`.
Formatting, both strict Clippy checks, and the reference release build passed.
No new timing samples were collected. Three representative framework wins remain incomplete.

## Nowdoc And Parameter Coverage

The twentieth pass adds a generic captured-delimiter identifier boundary and optional BEGIN return-mode restoration.
ABI record sizes stay unchanged. Existing unflagged delimiters keep newline-or-EOF matching.
PHP now exports ABI2 tables and retains nowdoc delimiters, body lines, and punctuation boundaries.
Nowdoc closers must start in column zero. Indented nowdocs and interpolated heredocs remain unsupported.
Native checks and host tests reject text after a header label before its required newline.
TypeScript separates runtime parameters from function-type parameters and adds normal object and array binding parameters.
Property access also accepts `for`, including `Symbol.for(...)`. Destructured arrows remain unsupported.
Rust adds attributed local structs and typed pattern closure parameters.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 199/302 | 352,601 | 24.752 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 2,881/3,168 | 16,072,308 | 87.587 |
| NestJS | 1,471/2,062 | 1,730,572 | 29.865 |

`artifacts/framework-core-syntax20-coverage.csv` checks all 5,875 files and complete initialized arrays.
PHP, Bash, and TypeScript use independent byte-at-a-time mode oracles with the frozen parser.
No nineteenth-pass clean file was lost. This pass gains 25 clean files and 703,896 clean bytes.
`artifacts/framework-reference-syntax20-coverage.csv` independently checks both parsers.
All 5,875 Asast records agree between runners. The same five Bash reference differences remain excluded.
Raw mode tests check target bounds, reserved bits, punctuation ownership, lookahead, and every-byte cache replay.
Debug and release each passed 151 unit/integration tests and one doctest.
Logs: `artifacts/qualification20-debug.log` and `artifacts/qualification20-release.log`.
Formatting, both strict Clippy checks, and the reference release build passed.
Linux AArch64 assembly compilation passed; that object was not executed.
The frozen baseline hash remains unchanged. The current runtime hash is `a165524ce8755e50de857e42128cc0fdd1c2f782edb6b65b2983137294780da4`.
No new timing samples were collected. The earlier Bash timing describes the sixteenth-pass runtime, not this changed runtime.
Three representative framework wins remain incomplete.

## Local And Switch Coverage

The twenty-first pass changes grammar tables only. The shared runtime and frozen baseline remain unchanged.
PHP adds variable and `static` targets for `instanceof`, typed readonly promoted parameters, switch blocks, and loop-control levels.
Switch cases retain nodes for labels, fall-through cases, statements, and nested switches.
Rust adds else-bearing conditional local initializers and block-local impl items with associated type assignments.
No-else conditional initializers remain unsupported. The grammar does not check impl semantics.
TypeScript adds async generic methods, grouped function types, and predicates on typed arrow parameters.
An untyped single-parameter predicate arrow remains unsupported. Destructured arrows remain unsupported.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 205/302 | 426,006 | 29.905 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 2,921/3,168 | 16,637,323 | 90.666 |
| NestJS | 1,489/2,062 | 1,819,757 | 31.404 |

`artifacts/framework-core-syntax21-coverage.csv` checks all 5,875 files and complete initialized arrays.
No twentieth-pass clean file was lost. This pass gains 64 clean files and 727,605 clean bytes.
All 54 host language tests passed, including exact source ranges and malformed-input controls for the new forms.
Trusted native fixtures passed syntax checks without execution.
PHP reports warnings for semicolon case labels and `continue` targeting a switch; these forms remain syntactically valid.
`artifacts/framework-reference-syntax21-coverage.csv` independently checks both parsers.
All 5,875 Asast records agree between runners. The same five Bash reference differences remain excluded.
Debug and release each passed 154 unit/integration tests and one doctest.
Logs: `artifacts/qualification21-debug.log` and `artifacts/qualification21-release.log`.
Formatting, both strict Clippy checks, and the reference release build passed.
The runtime hash remains `a165524ce8755e50de857e42128cc0fdd1c2f782edb6b65b2983137294780da4`.
No new timing samples were collected. Three representative framework wins remain incomplete.

## Operator And Projection Coverage

The twenty-second pass changes grammar tables only. The shared runtime and frozen baseline remain unchanged.
PHP adds bitwise AND and XOR layers, compound bitwise assignments, static local declarations, and parenthesized dynamic construction.
Bare `static` expressions are rejected. Static scope calls, properties, and increments keep their supported forms.
Rust adds qualified where subjects, single-lifetime higher-ranked predicates, mutable lifetime references, and attributed const items and tail expressions.
Higher-ranked predicates work after preceding predicates. Projection types outside where subjects remain unsupported.
TypeScript adds declared class fields. Generic assertions and untyped predicate arrows remain unsupported after conflicting grammar trials.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 209/302 | 451,720 | 31.711 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 2,937/3,168 | 16,985,080 | 92.562 |
| NestJS | 1,489/2,062 | 1,819,757 | 31.404 |

`artifacts/framework-core-syntax22-coverage.csv` checks all 5,875 files and complete initialized arrays.
No twenty-first-pass clean file was lost. This pass gains 20 clean files and 373,471 clean bytes.
All 57 host language tests passed, including exact source ranges and malformed-input controls for the new forms.
Trusted native fixtures passed syntax checks without execution.
The full release workspace suite passed 157 unit/integration tests and one doctest.
The debug workspace command reached its 600-second limit after 155 passing tests, with no failed tests.
Separate TypeScript package and workspace doctest commands passed the remaining two tests and one doctest.
Logs: `artifacts/qualification22-debug.log`, `qualification22-debug-typescript.log`, `qualification22-debug-doc.log`, and `qualification22-release.log`.
Formatting, both strict Clippy checks, and the reference release build passed.
`artifacts/framework-reference-syntax22-coverage.csv` independently checks both parsers.
All 5,875 Asast records agree between runners. The same five Bash reference differences remain excluded.
Current-runtime Bash timing uses nine alternating samples on the 338 shared-clean files and 692,225 bytes.
Median full-tree API time is 5,994.052 microseconds for Asast and 30,151.511 microseconds for Tree-sitter, a 5.030x ratio.
Asast sample times range from 5,904.333 to 6,167.958 microseconds. Tree-sitter times range from 29,067.448 to 30,617.052 microseconds.
Raw timing: `artifacts/framework-reference-bash22-timing.csv`. Grammar and source hashes match the qualified twenty-second pass.
No Rust, PHP, or TypeScript timing samples were collected.
Three representative framework wins remain incomplete.

## Omitted Assignments And Blockless Controls

The twenty-third pass changes grammar tables only. The shared runtime and Bash tables remain unchanged.
PHP adds leading omitted assignment slots and reference assignments with structured target nodes.
Ordinary arrays still reject omitted entries. Assignment lists require simple variables after their leading omissions.
Rust adds the never type, static items, attributed controls, and else-if chains without a final else.
TypeScript adds blockless if, while, and for bodies with nearest-else binding through nested loops.
Matched and unmatched controls use distinct production nodes. Else branches retain separate wrapper nodes, including empty branches.
Lexical declarations require a block or a program-level position, not a bare control body.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 214/302 | 481,329 | 33.789 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 2,946/3,168 | 17,274,954 | 94.141 |
| NestJS | 1,505/2,062 | 1,937,351 | 33.434 |

`artifacts/framework-core-syntax23-coverage.csv` checks all 5,875 files and complete initialized arrays.
No twenty-second-pass clean file was lost. This pass gains 30 clean files and 437,077 clean bytes.
All 60 host language tests passed, including exact source ranges and nearest-else parent links.
Trusted native fixtures passed syntax checks without execution.
The three debug partitions and full release suite each cover 160 unit/integration tests and one doctest, with no failures.
Logs: `artifacts/qualification23-debug-grammar.log`, `qualification23-debug-host.log`, `qualification23-debug-cli.log`, and `qualification23-release.log`.
Formatting, both strict Clippy checks, and the reference release build passed.
`artifacts/framework-reference-syntax23-coverage.csv` independently checks both parsers.
All 5,875 Asast records agree between runners. The same five Bash reference differences remain excluded.
No new timing samples were collected. The twenty-second-pass Bash result uses the unchanged runtime and Bash grammar.
Three representative framework wins remain incomplete.

## Generic Assertions And Include Expressions

The twenty-fourth pass changes grammar tables only. The runtime and Bash grammar remain unchanged.
PHP adds include and throw expressions, keyed foreach bindings, and parenthesized `instanceof` targets.
Rust adds multiline strings, line continuations, mutable shorthand fields, and bounded reference patterns.
TypeScript adds generic assertions and optional access to keyword property names.
Its relation-only comparison nodes keep generic type arguments separate from following relational operators.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 214/302 | 481,329 | 33.789 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 2,964/3,168 | 17,487,437 | 95.299 |
| NestJS | 1,512/2,062 | 1,959,092 | 33.809 |

`artifacts/framework-core-syntax24-coverage.csv` checks all 5,875 files and complete initialized arrays.
No twenty-third-pass clean file was lost. This pass gains 25 clean files and 234,224 clean bytes.
All 63 host language tests passed, including exact source ranges and malformed syntax controls.
Trusted native fixtures passed syntax checks without execution.
The three debug partitions cover 163 unit/integration tests and one doctest, with no failures.
The full release suite covers the same 164 tests, with no failures across 32 test groups.
Formatting, both strict Clippy checks, and the reference release build passed.
Logs: `artifacts/qualification24-debug-grammar.log`, `qualification24-debug-host.log`, `qualification24-debug-cli.log`, and `qualification24-release.log`.
`artifacts/framework-reference-syntax24-coverage.csv` independently checks both parsers.
All 5,875 Asast records agree between runners. The same five Bash reference differences remain excluded.
No new timing samples were collected. The twenty-second-pass Bash timing still uses the unchanged runtime and Bash grammar.
Three representative framework wins remain incomplete.

## Validated Indented Delimiters

The twenty-fifth pass adds a generic indentation-validation flag to captured delimiters.
Closing indentation must use one whitespace kind. Body lines must contain that prefix, except shorter blank lines.
The lexer retains each body token and the complete closing span. It leaves following punctuation for normal parsing.
Invalid indentation emits a syntax error. Cached mode replay retains each body's source start.
PHP enables this flag for literal nowdocs. Heredoc interpolation remains unsupported.
Rust adds unit patterns, typed mutable receivers, and bounded inclusive ranges.
TypeScript adds named class expressions on its existing expression routes.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 218/302 | 520,383 | 36.531 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 2,976/3,168 | 17,805,445 | 97.032 |
| NestJS | 1,521/2,062 | 2,072,634 | 35.768 |

`artifacts/framework-core-syntax25-coverage.csv` checks all 5,875 files and complete initialized arrays.
No twenty-fourth-pass clean file was lost. This pass gains 25 clean files and 470,604 clean bytes.
All 66 host language tests and seven mode tests passed.
Mode tests cover invalid prefixes, raw cached-token replay, and fresh-versus-incremental tree equality after every-byte edits.
The byte-at-a-time mode oracle agrees with the assembly lexer across the full framework corpus.
Trusted native fixtures passed syntax checks without execution.
The three debug partitions and full release suite each cover 167 unit/integration tests and one doctest, with no failures.
Release testing covers 32 test groups. Formatting and both strict Clippy checks passed.
Logs: `artifacts/qualification25-debug-grammar.log`, `qualification25-debug-host.log`, `qualification25-debug-cli.log`, and `qualification25-release.log`.
The reference release build passed.
`artifacts/framework-reference-syntax25-coverage.csv` independently checks both parsers.
All 5,875 Asast records agree between runners. The same five Bash reference differences remain excluded.
The runtime changed in this pass. Earlier Bash timing is historical until the current runtime is measured again.
Three representative framework wins remain incomplete.

## Structured Heredocs And Accessors

Passes twenty-six and twenty-seven retain the shared runtime from pass twenty-five.
Rust adds qualified type projections, decimal separators, higher-ranked reference subjects, and open-ended exclusive ranges.
PHP adds right-associative exponentiation and structured heredoc bodies with indentation checks.
Heredoc text, escapes, simple variables, and braced postfix expressions retain separate nodes.
TypeScript adds final-only untyped rest arrows and contextual class getters and setters.
The grammar retains ordinary uses of `get` and `set` as names.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 220/302 | 550,016 | 38.611 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 2,994/3,168 | 18,107,113 | 98.676 |
| NestJS | 1,529/2,062 | 2,090,081 | 36.070 |

`artifacts/framework-core-syntax26-coverage.csv` and `framework-core-syntax27-coverage.csv` each check all 5,875 files.
Both scans compare complete initialized arrays, the byte-at-a-time mode oracle, and connected tree arenas.
Neither scan loses a previously clean file. Together they gain 28 files and 348,748 clean bytes over pass twenty-five.
`artifacts/framework-reference-syntax27-coverage.csv` independently checks every file.
All 5,875 Asast records agree between runners. The same five Bash reference differences remain excluded.

All 72 host language tests and seven mode tests passed.
Heredoc tests include nested braces, malformed indentation, and fresh-versus-incremental trees after every-byte edits.
Trusted PHP, Rust, and TypeScript fixtures passed native syntax checks without execution.
PHP uses 30,944 canonical LR states within a 32,768-state bound. Other compiler bounds remain unchanged.
The debug partitions and full release suite each passed 174 unit/integration tests and one doctest.
Release testing covers 32 test groups. Formatting and both strict Clippy checks passed.
Logs: `artifacts/qualification27-debug-grammar.log`, `qualification27-debug-host.log`, `qualification27-debug-cli.log`, and `qualification27-release.log`.
The reference release build passed. All twelve source hashes match `artifacts/syntax27-source-sha256.txt`.
Both frozen baseline hashes remain unchanged.

Fresh Bash timing uses the current runtime and nine alternating-order samples.
No agent builds or tests ran during timing. Host snapshots showed no competing framework or backend test process.
Asast parses all 343 files cleanly; timing includes the 338 files also clean in Tree-sitter.

| Framework | Shared files | Shared bytes | Asast median, us | Tree-sitter median, us | Tree-sitter/Asast |
| --- | ---: | ---: | ---: | ---: | ---: |
| Bash-it | 338 | 692,225 | 5,642.771 | 28,907.562 | 5.123x |

Asast samples range from 5,436.812 to 6,075.604 microseconds per batch.
Tree-sitter samples range from 27,834.958 to 31,876.792 microseconds per batch.
Raw timing: `artifacts/framework-reference-bash27-timing.csv`.
This is a verified local Bash API advantage, not a complete-language compatibility claim.
Rust and TypeScript coverage remains too narrow for representative external-parser timing.
Laravel still has 174 unsupported files. Three framework wins remain incomplete.

## Reference Returns And Chained Assertions

Pass twenty-eight keeps the runtime and Bash grammar unchanged.
Rust adds async generic signatures with no explicit return type and a `where` clause.
It also adds `ref` binding patterns and explicit-return closures in ordinary and condition contexts.
PHP adds reference-return functions and methods, labels, and `goto` statements.
Method declarations and accesses accept visibility keywords as names without changing trait visibility-only aliases.
TypeScript adds chained `as` assertions in ordinary, statement, and grouped expression contexts.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 224/302 | 609,687 | 42.800 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 2,999/3,168 | 18,162,398 | 98.977 |
| NestJS | 1,540/2,062 | 2,134,221 | 36.831 |

The full scan gains 20 files and 159,096 clean bytes, with no previously clean file lost.
`artifacts/framework-core-syntax28-coverage.csv` checks all 5,875 files, complete arrays, lexer oracles, and tree arenas.
`artifacts/framework-reference-syntax28-coverage.csv` independently checks every file. All Asast records agree between runners.
The same five Bash reference differences remain excluded.

All 75 language tests and seven mode tests passed.
Trusted Rust, PHP, and TypeScript fixtures passed native syntax checks without execution.
PHP uses 31,711 canonical LR states within the unchanged 32,768-state bound.
The debug partitions and full release suite each passed 177 unit/integration tests and one doctest.
Release testing covers 32 groups. Formatting, both strict Clippy checks, and the reference release build passed.
Logs: `artifacts/qualification28-debug-grammar.log`, `qualification28-debug-host.log`, `qualification28-debug-cli.log`, and `qualification28-release.log`.
All twelve source hashes match `artifacts/syntax28-source-sha256.txt`. Both frozen baseline hashes remain unchanged.

The pass twenty-seven Bash timing remains applicable because neither its grammar nor the runtime changed.
Rust and TypeScript coverage remains too narrow for representative external-parser timing.
Laravel still has 169 unsupported files, including mixed PHP/HTML and additional expression forms.
Three framework wins remain incomplete.

## Match Continuations And Strict Object Arrows

Pass twenty-nine keeps the runtime and Bash grammar unchanged.
Rust separates block-start expressions from bare matches and preserves all ten expression layers.
Bare matches permit statement continuation. Field, method, await, and question-mark suffixes retain the expression boundary.
Full expression contexts still permit match operands in initializers, arguments, closures, and binary right operands.
Attributed expression and return statements retain their syntax nodes.
TypeScript shares a closed shorthand-object candidate between grouped expressions and non-async arrow parameters.
The candidate retains all twelve expression layers. Operators and suffixes cannot enter the arrow head.
PHP adds `yield from` arrow bodies with complete assignment-expression operands.
Other nested yield expression positions remain unsupported.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 224/302 | 609,687 | 42.800 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 3,001/3,168 | 18,200,282 | 99.184 |
| NestJS | 1,560/2,062 | 2,336,507 | 40.322 |

The full scan gains 22 files and 240,170 clean bytes, with no previously clean file lost.
`artifacts/framework-core-syntax29-coverage.csv` checks all 5,875 files, complete arrays, lexer oracles, and tree arenas.
`artifacts/framework-reference-syntax29-coverage.csv` independently checks every file. All Asast records agree between runners.
Rust error locations advance, but no additional Rust file becomes clean in this pass.

All 78 language tests and seven mode tests passed.
Trusted native fixtures passed syntax checks without execution.
PHP uses 31,781 canonical LR states within the unchanged 32,768-state bound.
The debug partitions and full release suite each passed 180 unit/integration tests and one doctest.
Release testing covers 32 groups. Formatting, both strict Clippy checks, and the reference release build passed.
Logs: `artifacts/qualification29-debug-grammar.log`, `qualification29-debug-host.log`, `qualification29-debug-cli.log`, and `qualification29-release.log`.
All twelve source hashes match `artifacts/syntax29-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
No timing samples were collected. The unchanged Bash runtime and grammar retain the pass twenty-seven timing result.
Three representative framework wins remain incomplete.

## Full Ranges And Async Name Arrows

Pass thirty keeps the shared runtime, Bash grammar, and frozen baseline unchanged.
Rust adds full ranges, qualified value paths, const block initializers, attributed local items, three-element tuple types, and binary integers.
Qualified value paths retain `qualified_expression`; type projections keep `qualified_type`.
Named nonrange comparison nodes separate relational operands from range results in all three expression contexts.
PHP adds attributed anonymous classes, promoted reference parameters, and dynamic scope-member expressions.
TypeScript adds async name arrows, `async` colon properties, and union assertion targets.
All existing expression wrappers and strict object-arrow heads remain present.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 232/302 | 798,407 | 56.048 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 3,006/3,168 | 18,236,743 | 99.383 |
| NestJS | 1,585/2,062 | 2,459,510 | 42.445 |

The complete scan gains 38 files and 348,184 clean bytes. It loses no previously clean file.
Rust gains eight files, including WebSocket extraction, method routing, and routing module tests.
PHP gains five files. TypeScript gains 25 files.
`artifacts/framework-core-syntax30-coverage.csv` checks all 5,875 files, complete arrays, lexer oracles, and tree arenas.
`artifacts/framework-reference-syntax30-coverage.csv` independently checks all files. Every Asast record agrees between runners.
The same five Bash files remain outside the shared reference subset.

All 81 language tests and seven mode tests passed. Trusted native fixtures passed syntax checks without execution.
Rust uses 9,482 canonical LR states. Its local state bound is now 12,288; other compile bounds remain unchanged.
PHP uses 34,557 canonical LR states. Its local bounds are now 40,960 states and 16,000,000 LR items.
These changes followed measured compile-limit failures. Other PHP compile bounds remain unchanged.
The debug partitions and release suite each passed 183 unit/integration tests and one doctest.
Release testing covers 32 groups. Formatting, both strict Clippy checks, and the reference release build passed.
Logs: `artifacts/qualification30-debug-grammar.log`, `qualification30-debug-host.log`, `qualification30-debug-cli.log`, and `qualification30-release.log`.
All twelve source hashes match `artifacts/syntax30-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
No timing samples were collected. The unchanged Bash runtime and grammar retain the pass twenty-seven timing result.
Three representative framework wins remain incomplete.

## Bitwise Patterns And Generic Arrows

Pass thirty-one keeps the shared runtime, compiler, Bash grammar, and frozen baseline unchanged.
Rust adds separate bitwise precedence layers, compound bitwise assignments, integer-length array types, slice bindings, and prefix half-open ranges.
For-loops reuse the existing pattern node. All four expression families retain their prior wrapper nodes.
PHP adds pure intersection return types, member-chain `instanceof` operands, and keyed array references.
Existing parameter type rules remain unchanged. Call references remain outside the bounded array-reference subset.
TypeScript adds typed generic arrows, strict identifier definite assignments, assertion intersections, and class method overload signatures.
Assertion intersections bind above unions and retain every existing `type_assertion` child.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 236/302 | 839,909 | 58.961 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 3,008/3,168 | 18,242,539 | 99.414 |
| NestJS | 1,600/2,062 | 2,573,497 | 44.412 |

The complete scan gains 21 files and 161,285 clean bytes. It loses no previously clean file.
Rust gains four files and 41,502 bytes. PHP gains two files and 5,796 bytes.
TypeScript gains 15 files and 113,987 bytes, including the injector specification.
Laravel's closure-reflection test still fails at a `static` closure return annotation after its intersection return types parse.
`artifacts/framework-core-syntax31-coverage.csv` checks all 5,875 files, complete arrays, lexer oracles, and tree arenas.
`artifacts/framework-reference-syntax31-coverage.csv` independently checks all files. Every Asast record agrees between runners.

All 84 language tests and seven mode tests passed. Trusted native fixtures passed syntax checks without execution.
Rust uses 9,990 canonical LR states. PHP uses 35,648 states. All compiler bounds remain unchanged from pass thirty.
The debug partitions and release suite each passed 186 unit/integration tests and one doctest.
Release testing covers 32 groups. Formatting, both strict Clippy checks, and the reference release build passed.
Logs: `artifacts/qualification31-debug-grammar.log`, `qualification31-debug-host.log`, `qualification31-debug-cli.log`, and `qualification31-release.log`.
All twelve source hashes match `artifacts/syntax31-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
No timing samples were collected. The unchanged Bash runtime and grammar retain the pass twenty-seven timing result.
Three representative framework wins remain incomplete.

## Boolean Metadata And Static Returns

Pass thirty-two keeps the shared runtime, compiler, Bash grammar, limits, and frozen baseline unchanged.
Rust adds boolean values to existing attribute metadata nodes.
PHP unifies `static` return annotations under `return_type` for methods, closures, reference returns, and arrow functions.
The duplicate direct method routes are removed. Method nodes and their existing children remain present.
TypeScript reuses existing template and dynamic-import nodes in statement expressions and expression arrow bodies.
String-literal assertion targets retain the existing assertion wrappers.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 237/302 | 873,009 | 61.285 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 3,009/3,168 | 18,249,002 | 99.449 |
| NestJS | 1,615/2,062 | 2,689,917 | 46.421 |

The complete scan gains 17 files and 155,983 clean bytes. It loses no previously clean file.
Rust gains the 33,100-byte SSE file. PHP gains the 6,463-byte closure-reflection test.
TypeScript gains 15 files and 116,420 bytes, including the router-execution-context specification.
Laravel's remaining files contain Blade text, mixed HTML/PHP, empty input, or an intentional syntax error.
`artifacts/framework-core-syntax32-coverage.csv` checks all 5,875 files, complete arrays, lexer oracles, and tree arenas.
`artifacts/framework-reference-syntax32-coverage.csv` independently checks all files. Every Asast record agrees between runners.

All 87 language tests and seven mode tests passed. Native positive fixtures passed syntax checks without execution.
Rustfmt accepts incomplete attribute metadata as token trees. Those rejection probes are labeled unsupported, not malformed.
The native TypeScript syntax parser also accepts empty `import()` arguments. That rejection probe is labeled unsupported.
Rust uses 9,994 canonical LR states. PHP uses 35,632 states.
The debug partitions and release suite each passed 189 unit/integration tests and one doctest.
Release testing covers 32 groups. Formatting, both strict Clippy checks, and the reference release build passed.
Logs: `artifacts/qualification32-debug-grammar.log`, `qualification32-debug-host.log`, `qualification32-debug-cli.log`, and `qualification32-release.log`.
All twelve source hashes match `artifacts/syntax32-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
No timing samples were collected. The unchanged Bash runtime and grammar retain the pass twenty-seven timing result.
Three representative framework wins remain incomplete.

## Mixed PHP And Macro Types

Pass thirty-three keeps the shared runtime, compiler, Bash grammar, limits, and frozen baseline unchanged.
PHP adds explicit inline, PHP, opener-boundary, and line-comment lexer modes.
Empty files and mixed-source files retain complete production trees. Inline HTML and Blade text remain literal inline-text nodes.
PHP regions retain the existing statement and expression grammar, including blocks that cross closing and opening tags.
Case-insensitive `<?php` prefixes require space, tab, CR, LF, or EOF. Invalid continuations do not enable PHP tokens.
Short echo uses `<?=`. Closing tags can terminate supported statements and include one following line break.
Line comments stop before closing tags. Block comments keep closing-tag text literal.
Rust adds balanced macro-invocation types and bare or assigned float metadata, using existing type and macro-token wrappers.
TypeScript adds unary `void` in all three expression contexts. Void types and property names retain their original production levels.
Strict array arrows, Rust casts, and TypeScript generic calls remain outside this pass.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 238/302 | 875,525 | 61.461 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 3,167/3,168 | 18,350,018 | 99.999864 |
| NestJS | 1,643/2,062 | 2,750,136 | 47.460 |

The complete scan gains 187 files and 163,751 clean bytes. It loses no previously clean file.
Rust gains one file and 2,516 bytes. PHP gains 158 files and 101,016 bytes.
TypeScript gains 28 files and 60,219 bytes.
Laravel's only remaining failure is the intentional 25-byte `tests/Foundation/Fixtures/bad-syntax-strategy.php` fixture.
Both parsers accept the same 3,167 Laravel files. These files contain 18,350,018 bytes, including every externally clean file.
`artifacts/framework-core-syntax33-coverage.csv` checks all 5,875 files, complete arrays, lexer oracles, and tree arenas.
`artifacts/framework-reference-syntax33-coverage.csv` independently checks all files. Every Asast record agrees between runners.

All 91 language tests and seven mode tests passed. Trusted native fixtures passed syntax checks without execution.
PHP tag tests include malformed code, invalid opener continuations, comment boundaries, and incremental edits against fresh parses.
Rust uses 10,707 canonical LR states. PHP uses 40,085 states, within its unchanged 40,960-state cap.
The debug partitions and release suite each passed 193 unit/integration tests and one doctest.
Release testing covers 32 groups. Formatting, both strict Clippy checks, and the reference release build passed.
Logs: `artifacts/qualification33-debug-grammar.log`, `qualification33-debug-host.log`, `qualification33-debug-cli.log`, and `qualification33-release.log`.
All twelve source hashes match `artifacts/syntax33-source-sha256.txt`. Both frozen baseline hashes remain unchanged.

### Complete PHP Timing

Two fresh runs each use nine alternating-order samples over all 3,167 shared-clean files and 18,350,018 bytes.
Each sample parses the full corpus once through the ordinary API and includes tree destruction.
No owned builds or tests ran during timing. Other application activity remained present before both runs.

| Run | Asast Median, us | Asast Min-Max, us | Tree-sitter Median, us | Tree-sitter Min-Max, us | Ratio |
| --- | ---: | ---: | ---: | ---: | ---: |
| Initial | 152,676.958 | 151,836.042-160,718.333 | 888,669.709 | 882,956.958-904,944.916 | 5.821x |
| Confirmation | 153,729.208 | 152,353.042-163,002.166 | 884,975.708 | 880,560.000-888,757.750 | 5.757x |

The confirmation result establishes a representative PHP parsing advantage for this pinned corpus and machine.
This is not a claim of complete PHP language support or equivalent AST schemas between parsers.
Raw runs: `artifacts/framework-reference-php33-timing.csv` and `artifacts/framework-reference-php33-confirm-timing.csv`.
The unchanged Bash runtime and grammar retain the pass twenty-seven 5.123x result.
Rust and TypeScript representative wins remain incomplete.

## Casts And Indexes

Pass thirty-four keeps the shared runtime, compiler, Bash grammar, PHP grammar, and frozen baseline unchanged.
Rust adds path-target casts and plain trait signatures with where clauses.
Named trailing-cast counterparts retain every precedence level in ordinary, condition, and statement expressions.
An ungrouped trailing cast cannot precede comparison `<`. Parentheses permit `(value as Type) < limit`.
Pointer, reference, tuple, array, and function-pointer cast targets remain unsupported.
The local Rust limits increase to 16,384 states and 8,000,000 LR items after confirmed failures at both previous limits.
The resulting grammar uses 12,406 canonical LR states. Shared compiler limits remain unchanged.
TypeScript adds indexed assertion targets and decorated computed methods through existing type, parameter, and block nodes.
Single-name predicate arrows remain unsupported because their colon conflicts with conditional expressions.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 243/302 | 926,317 | 65.027 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 3,167/3,168 | 18,350,018 | 99.999864 |
| NestJS | 1,644/2,062 | 2,757,382 | 47.585 |

The complete scan gains six files and 58,038 clean bytes. It loses no previously clean file.
Rust gains five files and 50,792 bytes. TypeScript gains one file and 7,246 bytes.
`artifacts/framework-core-syntax34-coverage.csv` checks all 5,875 files, complete arrays, lexer oracles, and tree arenas.
`artifacts/framework-reference-syntax34-coverage.csv` independently checks all files. Every Asast record agrees between runners.

All 93 language tests and seven mode tests passed. Trusted native fixtures passed syntax checks without execution.
The original aggregate debug CLI test exceeded its 600-second command limit without an assertion failure.
Four independent language tests now retain all original valid-input and invalid-input assertions.
The non-PHP CLI partition passed in 113.41 seconds. The PHP partition passed in 472.70 seconds.
The debug partitions and release suite each passed 198 unit/integration tests and one doctest.
Release testing covers 32 groups. Formatting, both strict Clippy checks, and the reference release build passed.
Logs use `artifacts/qualification34-` with `debug-grammar.log`, `debug-host.log`, `debug-cli-other.log`, `debug-cli-php.log`, and `release.log` suffixes.
All twelve source hashes match `artifacts/syntax34-source-sha256.txt`. The CLI hash matches `artifacts/syntax34-cli-sha256.txt`.
Both frozen baseline hashes remain unchanged.
The unchanged Bash and PHP grammars retain their verified 5.123x and 5.757x results.
Rust and TypeScript representative wins remain incomplete. No new timing claim follows from this coverage pass.

## Bindings And Anchored Regex

Pass thirty-five keeps the shared runtime, compiler, grammar limits, Bash grammar, PHP grammar, and frozen baseline unchanged.
Rust adds local bindings without initializers, lifetime-qualified receivers, nested literal patterns, and default trait methods.
Default trait methods retain `trait_member` and the complete existing `function_item` subtree.
Generic trait signatures also accept where clauses without a return type. Rust uses 12,639 canonical LR states.
Nested pattern alternatives, rest patterns, ordinary block expressions, and raw strings remain outside this pass.
TypeScript adds `??=` through the existing compound-assignment wrapper in all three expression contexts.
Anchored `/^.../` regex literals retain complete body, escape, character-class, and delimiter nodes.
Isolated lexer modes preserve spaces, comment-like text, division parsing, and enclosing template state.
Regex bodies and flags use the documented ASCII subset. Other regex openers remain unsupported.
The closing token consumes all following ASCII identifier-part bytes, as in the native syntax parser.
This prevents adjacent `as`, `in`, or `instanceof` text from becoming a separate operator.
Regex group and flag semantics remain unchecked. Syntax-only acceptance does not establish valid regular-expression semantics.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 253/302 | 1,039,523 | 72.974 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 3,167/3,168 | 18,350,018 | 99.999864 |
| NestJS | 1,655/2,062 | 2,811,454 | 48.519 |

The complete scan gains 21 files and 167,278 clean bytes. It loses no previously clean file.
Rust gains ten files and 113,206 bytes. TypeScript gains eleven files and 54,072 bytes.
`artifacts/framework-core-syntax35-coverage.csv` checks all 5,875 files, complete arrays, lexer oracles, and tree arenas.
`artifacts/framework-reference-syntax35-coverage.csv` independently checks all files. Every Asast record agrees between runners.

All 96 language tests, seven mode tests, and eight CLI tests passed.
Regex tests compare incremental edits against fresh parses across every byte of a nested template source.
Trusted native fixtures passed syntax checks without execution.
Rust native probes reject 13 malformed cases and accept seven explicitly unsupported cases.
TypeScript native probes reject 15 malformed cases and accept nine explicitly unsupported cases.
The debug partitions and release suite each passed 201 unit/integration tests and one doctest.
Release testing covers 32 groups. Formatting, both strict Clippy checks, and the reference release build passed.
Logs use `artifacts/qualification35-` with `debug-grammar.log`, `debug-host.log`, `debug-cli-other.log`, `debug-cli-php.log`, and `release.log` suffixes.
All thirteen source hashes match `artifacts/syntax35-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
The unchanged Bash and PHP grammars retain their verified 5.123x and 5.757x results.
Rust and TypeScript representative wins remain incomplete. This coverage pass makes no new timing claim.

## Value Tails And Member Modifiers

Pass thirty-six keeps the shared runtime, compiler, grammar limits, Bash grammar, PHP grammar, and frozen baseline unchanged.
Rust adds valued return and break tails, valued break statements, trait constants, const parameters, and named array lengths.
Tuple-struct patterns accept a single `..` through a named rest node. Other rest forms remain unsupported.
Old statement, array-length, generic-parameter, and tuple-pattern productions remain unchanged.
Rust uses 12,776 canonical LR states.
TypeScript adds abstract member modifiers, generic semicolon signatures, and contextual `override`.
The name `override` retains its ordinary identifier, binding, property, method, and arrow-parameter routes.
Readonly type prefixes remain unsupported because they conflict with existing readonly parameter modifiers in function types.
Existing readonly parameter and property support remains unchanged.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 257/302 | 1,098,529 | 77.116 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 3,167/3,168 | 18,350,018 | 99.999864 |
| NestJS | 1,665/2,062 | 2,886,844 | 49.820 |

The complete scan gains 14 files and 134,396 clean bytes. It loses no previously clean file.
Rust gains four files and 59,006 bytes. TypeScript gains ten files and 75,390 bytes.
`artifacts/framework-core-syntax36-coverage.csv` checks all 5,875 files, complete arrays, lexer oracles, and tree arenas.
`artifacts/framework-reference-syntax36-coverage.csv` independently checks all files. Every Asast record agrees between runners.

All 98 language tests, seven mode tests, and eight CLI tests passed.
Trusted native fixtures passed syntax checks without execution.
Rust native probes reject 16 malformed cases and accept 16 explicitly unsupported cases.
TypeScript native probes reject 12 malformed cases and accept 17 explicitly unsupported cases.
The old `return 1` malformed probe is now a supported value tail. Its replacement has a missing operator operand.
The combined debug host command reached its timeout despite logging all 160 tests as passed.
Its owned job had no verified exit result. Cancellation was requested, and that command does not count as successful qualification.
Fresh non-web and web commands then completed with exit zero. No grammar source changed between these checks.
The debug partitions and release suite each passed 203 unit/integration tests and one doctest.
Release testing covers 32 groups. Formatting, both strict Clippy checks, and the reference release build passed.
Logs use `artifacts/qualification36-` with `debug-grammar.log`, `debug-host-nonweb.log`, `debug-host-web.log`, `debug-cli-other.log`, `debug-cli-php.log`, and `release.log` suffixes.
All thirteen source hashes match `artifacts/syntax36-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
The unchanged Bash and PHP grammars retain their verified 5.123x and 5.757x results.
Rust and TypeScript representative wins remain incomplete. This coverage pass makes no new timing claim.

## Blocks And Strict Array Arrows

Pass thirty-seven keeps the shared runtime, compiler, grammar limits, Bash grammar, PHP grammar, and frozen baseline unchanged.
Rust adds named block arguments and non-else block initializers. Shared argument lists also permit block array elements.
Existing expression, closure, constant, and match-block routes remain unchanged.
Direct block initializers before `else` remain rejected. Parenthesized block initializers before `else` remain valid but unsupported.
Rust also adds outer parameter attributes and local async generic functions without a where clause.
Each parameter attribute retains a named wrapper. Repeated attributes retain nested parameter nodes.
Grouped dynamic trait objects retain a `grouped_type` and a complete `grouped_dynamic_type` inner type level.
General parenthesized types remain unsupported after a confirmed LR conflict on `)`.
The bounded Rust grammar uses 12,671 canonical LR states.

TypeScript adds single untyped, non-async array arrow parameters with identifiers, holes, and trailing commas.
Empty arrays and arrays with only holes also work.
The existing closed object-candidate chain now also contains strict array candidates.
Ordinary arrays use complete identifier and nonidentifier expression counterparts at every precedence level.
Assignments, shorthand objects, nested arrays, operators, calls, members, assertions, and spreads retain their complete subtrees.
An array containing a nonidentifier expression cannot become an arrow parameter.
Types, defaults, rest elements, nested patterns, additional parameters, and async array arrows remain unsupported.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 265/302 | 1,185,867 | 83.247 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 3,167/3,168 | 18,350,018 | 99.999864 |
| NestJS | 1,676/2,062 | 3,077,546 | 53.111 |

The complete scan gains 19 files and 278,040 clean bytes. It loses no previously clean file.
Rust gains eight files and 87,338 bytes. TypeScript gains eleven files and 190,702 bytes.
`artifacts/framework-core-syntax37-coverage.csv` checks all 5,875 files, complete arrays, lexer oracles, and tree arenas.
`artifacts/framework-reference-syntax37-coverage.csv` independently checks all files. Every Asast record agrees between runners.

All 101 language tests, seven mode tests, and eight CLI tests passed.
Trusted native fixtures passed syntax checks without execution.
Rust native probes reject 26 malformed cases and accept 17 explicitly unsupported cases across two fixtures.
TypeScript native probes reject 19 malformed cases and accept ten explicitly unsupported cases.
Two old block-initializer rejection probes now test unsupported block operands. Their old forms are supported.
One new TypeScript expectation now uses the existing ordinary multiplication node below a parenthesized additive expression.
No production changed for these three fixture repairs. The full 101-test language suite passed again.
All ten sequential qualification commands completed with exit zero and no timeout.
The debug partitions and release suite each passed 206 unit/integration tests and one doctest.
Release testing covers 32 groups. Formatting, both strict Clippy checks, and the reference release build passed.
Logs use `artifacts/qualification37-` with `debug-grammar.log`, `debug-host-nonweb.log`, `debug-host-web.log`, `debug-cli-other.log`, `debug-cli-php.log`, and `release.log` suffixes.
All thirteen source hashes match `artifacts/syntax37-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
The unchanged Bash and PHP grammars retain their verified 5.123x and 5.757x results.
Rust and TypeScript representative wins remain incomplete. This coverage pass makes no new timing claim.

## Function Attributes And Type Operators

Pass thirty-eight keeps the shared runtime, compiler, Bash grammar, PHP grammar, and frozen baseline unchanged.
Rust adds function-only leading inner attributes through a named `function_inner_block` counterpart.
All 31 original function-body signatures remain. Parallel signatures accept the new body node.
Each body retains a nonempty attribute list, metadata, statements, and its tail.
An initial `#` caused an LR conflict with the old empty statement list.
The bounded repair uses compound `#!` punctuation and named `function_inner_attribute` nodes.
Existing crate and module attributes retain both adjacent and separated punctuation routes.
Function-body attributes require adjacent `#!`. Spaced or comment-separated prefixes remain valid but unsupported there.
Inner attributes remain rejected in if/else branches and after statements.
Rust also accepts bare and outer-attributed block statements without adding general block primary expressions.
The Rust grammar uses 12,774 canonical LR states.

TypeScript adds parenthesized nontrivial intersections, `keyof`, one-member mapped types, and union-based conditional types.
Conditional branches retain complete recursive type trees. Keyof operands consume their array and indexed-access suffixes first.
The contextual name `keyof` remains valid in ordinary bindings, functions, declarations, and properties.
Type names and named assertions use three complete counterpart levels that exclude a leading bare `keyof`.
Qualified type and assertion names such as `api.keyof` remain supported.
Call heritage uses the same type-name chain after a confirmed duplicate-reduction conflict on `.`.
Bare `extends keyof`, keyof assertions, and broader mapped-type modifiers remain valid but unsupported.
TypeScript reached its old 16,384-state limit before conflict checking.
Its local state bound is now 24,576. The eight-million-item bound and shared compiler limits remain unchanged.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 268/302 | 1,274,059 | 89.438 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 3,167/3,168 | 18,350,018 | 99.999864 |
| NestJS | 1,687/2,062 | 3,163,600 | 54.596 |

The complete scan gains 14 files and 174,246 clean bytes. It loses no previously clean file.
Rust gains three files and 88,192 bytes, including the 72,207-byte serve module.
TypeScript gains eleven files and 86,054 bytes.
`artifacts/framework-core-syntax38-coverage.csv` checks all 5,875 files, complete arrays, lexer oracles, and tree arenas.
`artifacts/framework-reference-syntax38-coverage.csv` independently checks all files. Every Asast record agrees between runners.

All 103 language tests, seven mode tests, and eight CLI tests passed.
Trusted native fixtures passed syntax checks without execution.
Rust native probes reject 17 malformed cases and accept 17 explicitly unsupported cases.
TypeScript native probes reject 19 malformed cases and accept 13 explicitly unsupported cases.
Two old function-inner-attribute rejection probes now test unsupported closure-body attributes.
Three old TypeScript fixtures now check the complete type-name counterparts. A new member expectation uses the existing postfix node.
No production changed for these six fixture repairs. The complete language suite passed again.
All ten sequential qualification commands completed with exit zero and no timeout.
The debug partitions and release suite each passed 208 unit/integration tests and one doctest.
Release testing covers 32 groups. Formatting, both strict Clippy checks, and the reference release build passed.
Logs use `artifacts/qualification38-` with `debug-grammar.log`, `debug-host-nonweb.log`, `debug-host-web.log`, `debug-cli-other.log`, `debug-cli-php.log`, and `release.log` suffixes.
All thirteen source hashes match `artifacts/syntax38-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
The unchanged Bash and PHP grammars retain their verified 5.123x and 5.757x results.
Rust and TypeScript representative wins remain incomplete. This coverage pass makes no new timing claim.

## Nested Patterns And Ambient Classes

Pass thirty-nine keeps the shared runtime, compiler, Bash grammar, PHP grammar, and frozen baseline unchanged.
Rust adds a named `nested_pattern_alternatives` node that always contains at least one pipe.
Tuple elements, tuple-struct fields, slice elements, and explicit struct-pattern fields accept these alternatives.
Plain patterns retain their original productions. Binding and reference operands keep their existing precedence.
Named struct-expression fields also accept complete if/else and if-let/else values.
No-as qualified expressions retain the existing `qualified_expression` and complete type and path nodes.
No-as qualified types, general grouped patterns, and general if operands remain unsupported.
The Rust grammar uses 13,246 canonical LR states within its unchanged local bounds.

TypeScript adds `declare class` through the existing declaration and class nodes.
Constructor signatures reuse existing class-member rules. No constructor-specific rule is added.
Function types also accept the existing generic-parameter prefix, including constraints and defaults.
A new malformed probe exposed inherited recursive trailing-comma rules in three parameter-list families.
The repair adds `trailing_parameter_list`, `trailing_runtime_parameter_list`, and `trailing_generic_parameter_list` counterparts.
Each counterpart wraps the original nontrailing list and one comma. It cannot recur or precede another parameter.
Every valid trailing-list tree level remains. Repeated commas and commas before another parameter are rejected.
Ambient functions, namespaces, generic constructor types, and generic interface methods remain unsupported.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 271/302 | 1,292,837 | 90.756 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 3,167/3,168 | 18,350,018 | 99.999864 |
| NestJS | 1,689/2,062 | 3,166,746 | 54.650 |

The complete scan gains five files and 21,924 clean bytes. It loses no previously clean file.
Rust gains three files and 18,778 bytes, including the body and typed-header modules.
TypeScript gains two exception-filter files and 3,146 bytes.
The debug-handler file advances to an empty statement after a control block.
The Kafka interface advances to quoted type-property names. Neither file is clean yet.
`artifacts/framework-core-syntax39-coverage.csv` checks all 5,875 files, complete arrays, lexer oracles, and tree arenas.
`artifacts/framework-reference-syntax39-coverage.csv` independently checks all files. Every Asast record agrees between runners.

All 105 language tests, seven mode tests, and eight CLI tests passed.
The new fixtures check 393 Rust nodes and 370 TypeScript nodes.
Trusted native fixtures passed syntax checks without execution.
Rust native probes reject 18 malformed cases and accept seven explicitly unsupported cases.
TypeScript native probes reject 29 malformed cases and accept eleven explicitly unsupported cases.
Seven obsolete Rust rejection probes now have positive coverage or test unsupported type projections instead.
One old TypeScript assertion now checks the complete trailing-generic-list counterpart.
All ten sequential qualification commands completed with exit zero and no timeout.
The debug partitions and release suite each passed 210 unit/integration tests and one doctest across 32 groups.
Formatting, both strict Clippy checks, and the reference release build passed.
Logs use `artifacts/qualification39-` with `debug-grammar.log`, `debug-host-nonweb.log`, `debug-host-web.log`, `debug-cli-other.log`, `debug-cli-php.log`, and `release.log` suffixes.
All thirteen source hashes match `artifacts/syntax39-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
The unchanged Bash and PHP grammars retain their verified 5.123x and 5.757x results.
Rust and TypeScript representative wins remain incomplete. This coverage pass makes no new timing claim.

## Raw Literals And Operand Regex

Pass forty keeps the shared runtime, compiler, Bash grammar, PHP grammar, and frozen baseline unchanged.
Rust adds exact raw and raw-byte literals with zero to three delimiter hashes.
The finite regex excludes the first matching closer without new lexer modes or callbacks.
Existing `string` and `byte_string` terminals retain the complete literal, including an optional ASCII identifier suffix.
Raw literals accept LF and CRLF, but not bare CR. Raw byte payloads remain ASCII-only.
An unreachable terminal consumes invalid lone-underscore suffixes, including inside macro token trees.
Four or more delimiter hashes remain valid but unsupported.
Rust also adds named empty statements without allowing outer attributes on them.
The first compile found a semicolon-ownership conflict between empty statements and existing bare-match statements.
Two full counterparts resolve it: `bare_match_continuation` and `nonempty_statement`.
The latter directly mirrors all nineteen old statement alternatives. It excludes only the new empty statement.
Existing match statements retain their first semicolon. Control-block continuations can still accept empty statements.
All prior statement and continuation tree levels remain. The Rust grammar uses 13,279 canonical LR states.

TypeScript adds quoted property names in type literals and interfaces through existing property-signature nodes.
A root-only operand lexer mode permits general ASCII regex literals after `=`, `(`, `[`, `,`, `:`, and `=>`.
Whitespace, comments, and repeated operand punctuation retain that mode. Other ordinary tokens restore the default mode.
Existing `MODE_ENTER` actions restore the default caller before pushing regex or template modes.
This preserves division after literals, calls, arrays, objects, and completed templates.
Template substitutions keep their old modes. Unanchored regex directly after `return` remains unsupported.
A first-body mode prevents incomplete `/*` comments from becoming regex literals.
Its text token retains the complete body, item, and character wrapper chain.
The anchored `/^` route, class modes, and complete ASCII flag boundary remain intact.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 282/302 | 1,380,207 | 96.890 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 3,167/3,168 | 18,350,018 | 99.999864 |
| NestJS | 1,721/2,062 | 3,479,731 | 60.051 |

The complete scan gains 43 files and 400,355 clean bytes. It loses no previously clean file.
Rust gains eleven files and 87,370 bytes, including the debug handler and both JSON modules.
TypeScript gains 32 files and 312,985 bytes, including the 77,977-byte logger test.
`artifacts/framework-core-syntax40-coverage.csv` checks all 5,875 files, complete arrays, lexer oracles, and tree arenas.
`artifacts/framework-reference-syntax40-coverage.csv` independently checks all files. Every Asast record agrees between runners.

All 109 language tests, seven mode tests, and eight CLI tests passed.
The new fixtures check 379 Rust nodes and 312 TypeScript nodes.
Both new incremental edit tests compare complete reparsed and fresh node arrays.
The exact raw-literal lexer test passed delimiter, suffix, first-closer, CRLF, and byte-boundary checks.
Trusted native fixtures passed syntax checks without execution.
Rust native probes reject 25 malformed cases and accept four explicitly unsupported cases.
TypeScript native probes reject 18 malformed cases and accept fourteen explicitly unsupported cases.
Five old Rust node assertions now check the full continuation counterparts. No production changed for these expectation repairs.

The first qualification attempt stopped at command three with exit 101.
A broad named-node assertion incorrectly included the intentionally unnamed `bare_match_continuation` counterpart.
The test-only correction leaves grammar productions and parsing tables unchanged. The focused assertion test then passed.
The original failure remains in `artifacts/qualification40-debug-grammar.log`.
Fresh qualification uses `artifacts/qualification40b-` logs. All ten commands completed with exit zero and no timeout.
The debug partitions and release suite each passed 215 unit/integration tests and one doctest across 32 groups.
Formatting, both strict Clippy checks, and the reference release build passed.
All thirteen source hashes match `artifacts/syntax40b-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
The unchanged Bash and PHP grammars retain their verified 5.123x and 5.757x results.
Rust and TypeScript representative wins remain incomplete. This coverage pass makes no new timing claim.

## Aliases And Tuple Types

Pass forty-one keeps the shared runtime, compiler, Bash grammar, PHP grammar, and frozen baseline unchanged.
Rust adds generic type aliases through existing generic parameters, defaults, and type nodes.
Both separated `> =` and adjacent `>=` alias punctuation work without lexer changes.
Assigned attribute metadata accepts existing paths and unit values. Literal and macro-valued metadata keep their old routes.
Tuple structs and enum payloads accept empty fields and one trailing field comma through existing `tuple_fields` nodes.
Seven added productions leave all old productions unchanged. Rust uses 13,693 canonical LR states within its existing limits.
Alias where clauses and arbitrary attribute token values remain unsupported.

TypeScript adds empty, ordinary, optional, rest, nested, and trailing-comma tuple types.
New tuple lists are separate from shared type arguments, inheritance lists, and parameter lists.
Optional tuple elements accept only a complete `type_postfix` before `?`.
This preserves native optional-type boundaries for `A?`, `A[]?`, `(A | B)?`, and `(() => A)?`.
Bare complex forms such as `A | B?` and `() => A?` remain unsupported.
Native TypeScript treats those question marks as nullable operands or return types, not whole optional tuple elements.
Tuple support also permits the previously unsupported `keyof []` form.
Final index signatures can omit their semicolon. A named `final_index_signature` retains the full existing signature level and children.
No lexer rule changes in this pass.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 294/302 | 1,400,763 | 98.333 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 3,167/3,168 | 18,350,018 | 99.999864 |
| NestJS | 1,733/2,062 | 3,558,693 | 61.414 |

The complete scan gains 24 files and 99,518 clean bytes. It loses no previously clean file.
Rust gains twelve files and 20,556 bytes. TypeScript gains twelve files and 78,962 bytes.
`artifacts/framework-core-syntax41-coverage.csv` checks complete node and token arrays and tree arenas for all 5,875 files.
`artifacts/framework-reference-syntax41-coverage.csv` independently checks all files. Every Asast record agrees between runners.
The Rust fixture checks 259 node ranges. The TypeScript fixture checks 246 node ranges, including unnamed wrappers and tokens.
Trusted native checks accept both positive fixtures without execution.
They reject seventeen Rust and 21 TypeScript malformed probes, and accept nine Rust and fifteen TypeScript unsupported probes.

The first host run passed all 109 prior tests but failed both new fixture tests.
One Rust rejection probe used repeated metadata commas that the existing grammar already accepted.
One TypeScript node expectation incorrectly split the complete first regex text token.
Fixture-only corrections and loader formatting changed no grammar production. A full rerun passed all 111 language tests.
Qualification commands one through six passed. Command seven, the unchanged PHP CLI test, timed out after 600 seconds.
The exact owned job reached terminal `timed_out`; a process check found no remaining matching test process.
The original evidence remains in `artifacts/qualification41-debug-cli-php.log`.
One isolated retry passed in 406.19 seconds, recorded in `artifacts/qualification41b-debug-cli-php.log`.
The remaining release tests, benchmark Clippy check, and benchmark release build then passed without timeout.
No cause was established for the initial timeout. The earlier successful checks were not repeated.
The debug partitions and release suite each passed 217 unit/integration tests and one doctest across 32 groups.
All thirteen hashes match `artifacts/syntax41-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
The unchanged Bash and PHP grammars retain their verified 5.123x and 5.757x results.
Rust and TypeScript representative wins remain incomplete. This coverage pass makes no new timing claim.

## Macro Statements And Controls

Pass forty-two keeps the shared runtime, compiler, Bash grammar, PHP grammar, and frozen baseline unchanged.
Rust separates statement-position brace macros from parenthesis and bracket macros with complete macro-group counterparts.
Brace macros reuse all fourteen bare-match expression levels and the existing continuation rules.
They can precede more statements without a semicolon. A following call or array starts a separate statement.
Field, method, `.await`, and `?` suffixes retain their ordinary postfix behavior.
Statement-position brace macros cannot directly start binary or cast expressions.
Initializer and condition macro routes retain their original full macro groups and expression nodes.
Exact two-digit hex escapes accept bytes `00` through `ff` in byte literals and `00` through `7f` in ordinary literals.
The lexer retains the complete literal token. Existing raw and simple-escape routes remain unchanged.
Types accept `*const` and `*mut` through existing nested type levels.
Top-level extern-crate items retain attributes, visibility, names, and aliases.
A named `crate_identifier` counterpart preserves the identifier level in crate paths and tuple-field visibility.
New four-or-more-element tuple types leave the old unit and one-to-three-element productions unchanged.
Rust uses 14,766 canonical LR states within its unchanged limits.

TypeScript adds dotted boolean property names without permitting boolean binding names.
Declaration-based `for-in` loops preserve the existing matched and unmatched statement routes.
The first table compile found a conflict between bare-name `for-in` and existing C-style loop expressions.
Only the new bare-name `for-in` routes were deferred. Existing `for-of` routes remain unchanged.
Final type methods can omit their semicolon through complete `final_method_signature` nodes.
Class fields named `async` use a named field-specific identifier counterpart. Existing async methods remain unchanged.
Root `return` now enables the existing operand regex mode. Template expression modes retain their old actions.
Comments preserve the operand mode. Completed regex literals restore division parsing and the complete regex subtree.
Return-value AST coverage requires no line terminator before the expression. Automatic semicolon insertion remains outside this subset.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 300/302 | 1,424,280 | 99.984 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 3,167/3,168 | 18,350,018 | 99.999864 |
| NestJS | 1,742/2,062 | 3,637,696 | 62.778 |

The complete scan gains fifteen files and 102,520 clean bytes. It loses no previously clean file.
Rust gains six files and 23,517 bytes, including both websocket and TLS shutdown examples.
TypeScript gains nine files and 79,003 bytes, including the 32,864-byte gRPC server.
Only two Axum syntax fixtures remain unsupported, totaling 232 bytes: scalar grouping and an empty union.
`artifacts/framework-core-syntax42-coverage.csv` compares complete arrays, metadata, lexer oracles, and tree arenas for all 5,875 files.
`artifacts/framework-reference-syntax42-coverage.csv` independently checks every file. All Asast records agree between runners.
The new Rust fixture checks 376 node ranges. The new TypeScript fixture checks 256 node ranges.
Both trusted positive fixtures pass native parsing without execution.
Native checks reject 31 Rust and eighteen TypeScript malformed probes, and accept four Rust and thirteen TypeScript unsupported probes.
The exact hex-escape lexer test checks every byte value, both hex cases, and two-digit token boundaries.
Expanded byte-edit tests compare complete fresh and incremental node arrays for return regex, macro boundaries, and hex escapes.
All 113 language tests pass. All ten qualification commands pass once, in order, without timeout.
The debug partitions and release suite each pass 220 unit/integration tests and one doctest across 32 groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax42-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
The unchanged Bash and PHP grammars retain their verified 5.123x and 5.757x results.
This syntax pass makes no new timing claim. Rust coverage now permits a representative shared-clean timing run.
TypeScript coverage remains too narrow for a representative external-parser result.

## Representative Rust Result

Pass forty-two qualifies for representative Axum timing: 300 of 302 files cover 99.983714% of source bytes.
The shared clean batch contains 1,424,280 bytes. Both excluded files are small unsupported syntax fixtures, totaling 232 bytes.
Tree-sitter parses all 302 files cleanly. Both timing runs retain identical per-file records to the qualified reference scan.
Each run uses nine alternating-order samples with complete parser APIs and tree destruction.
Asast includes ordinary source and node copies. Disk reads, parser setup, and coverage checks stay outside timing.
No agent build or test runs during either timing command.

| Run | Shared files | Asast median, us | Tree-sitter median, us | Tree-sitter/Asast |
| --- | ---: | ---: | ---: | ---: |
| First | 300 | 8,340.709 | 60,038.896 | 7.198x |
| Confirmation | 300 | 8,204.986 | 59,596.986 | 7.264x |

Confirmation samples range from 8,022.181 to 8,321.667 us for Asast and 59,269.806 to 60,737.764 us for Tree-sitter.
Raw data: `artifacts/framework-reference-syntax42-axum-timing.csv` and `artifacts/framework-reference-syntax42-axum-confirmation.csv`.
All thirteen source hashes still match after timing. This result applies to this pinned corpus and machine, not all Rust syntax.
Bash and PHP retain their verified 5.123x and 5.757x results. TypeScript remains the incomplete representative framework comparison.

## Switch And Tagged Templates

Pass forty-three changes only the TypeScript grammar and its host tests.
Rust, Bash, PHP, the shared runtime and compiler, and both frozen baseline files remain unchanged.
Switch statements use named switch and clause nodes, complete expression children, and existing statement-list wrappers.
They support empty switches, fallthrough, arbitrary clause order, and nested control statements.
Duplicate default clauses and standalone `break` match native syntax-only acceptance. The grammar does not enforce scope semantics.
Break statements require an explicit semicolon. Labeled breaks and automatic semicolon insertion remain unsupported.
Switch braces keep the outer matched-statement structure and nearest-else behavior intact.

Delete expressions use all four existing unary-expression contexts and retain their complete operand trees.
Reserved keyword property counterparts preserve object keys, renamed bindings, type members, class members, and qualified properties.
These counterparts retain the existing identifier and identifier-name levels without enabling keyword binding names or shorthand properties.
New keyword terminals restore the default lexer mode after an operand goal.

Tagged templates use named tagged-template nodes with complete callee and template children.
Two taggable-postfix counterparts preserve the existing postfix level while excluding direct increment and decrement endings.
Grouped updates, non-null expressions, ordinary calls, properties, indexes, chained tags, and nested templates retain their complete trees.
Completed templates restore division parsing. Template substitutions retain their existing regex and nested-template modes.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 300/302 | 1,424,280 | 99.984 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 3,167/3,168 | 18,350,018 | 99.999864 |
| NestJS | 1,770/2,062 | 3,827,109 | 66.046 |

The complete scan gains 28 TypeScript files and 189,413 clean bytes. It loses no previously clean file.
Gains include the 55,490-byte Fastify adapter test, 30,913-byte logger, and 22,513-byte Express adapter.
`artifacts/framework-core-syntax43-coverage.csv` compares complete arrays, metadata, lexer oracles, and tree arenas for all 5,875 files.
`artifacts/framework-reference-syntax43-coverage.csv` independently checks every file. All Asast records agree between runners.
The new fixture checks 255 node ranges, including unnamed wrappers and tokens.
Native TypeScript accepts its positive fixture, rejects 26 malformed probes, and accepts seven explicitly unsupported probes.
The new byte-edit test compares complete fresh and incremental node arrays for three tagged-template sources and eleven replacements.
All 115 language tests pass. All ten qualification commands pass once, in order, without timeout.
The debug partitions and release suite each pass 222 unit/integration tests and one doctest across 32 groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax43-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
Bash, PHP, and Rust retain their verified 5.123x, 5.757x, and 7.264x results.
TypeScript coverage remains too narrow for representative timing. This syntax pass makes no new timing claim.

## Hexadecimal And Member Signatures

Pass forty-four changes only the TypeScript grammar, fixtures, and host tests.
Hexadecimal integers accept `0x` or `0X` and separators between hexadecimal digits.
The decimal branch stays unchanged. A local rejection token prevents malformed hex suffixes from becoming separate identifiers.
Binary, octal, bigint, exponent, and adjacent-keyword forms remain unsupported.
Optional typed class fields accept initializers with existing modifiers, decorators, and property-name counterparts.
Async class method signatures accept semicolons without bodies, including generic and decorated signatures.

Computed type properties accept dotted identifier-name keys, optional markers, and existing value types.
They support semicolon, comma, and final-member endings.
Complete expression counterparts retain every key-expression level, including both postfix levels and unnamed wrappers.
General computed expressions remain unsupported in type properties. Value and class computed expressions remain unchanged.
The initial general-key route conflicted with mapped types. The qualified-key route removes that conflict without changing mapped or index signatures.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 300/302 | 1,424,280 | 99.984 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 3,167/3,168 | 18,350,018 | 99.999864 |
| NestJS | 1,775/2,062 | 3,869,987 | 66.786 |

The complete scan gains five TypeScript files and 42,878 clean bytes. It loses no previously clean file.
The other additions advance diagnostics in larger files but do not yet make those files clean.
`artifacts/framework-core-syntax44-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax44-coverage.csv` independently checks every record. All Asast records agree.
The new fixture checks 397 node ranges, including unnamed wrappers and tokens.
Native TypeScript accepts the fixture and confirms 28 malformed probes and 15 valid unsupported probes.
The host checks 768 hexadecimal variants in initializer, array, call, and template modes.
The first host run passed 116 tests and failed one new fixture assertion because its expected text retained trailing spaces.
Two expected text entries were corrected without changing the grammar. The fresh host run passes all 117 tests.
All ten qualification commands pass once, in order, without timeout.
The debug partitions and release suite each pass 224 unit/integration tests and one doctest across 32 groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax44-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Function Assertions And Named Tuples

Pass forty-five adds function-type assertion targets and required named tuple elements to TypeScript.
Function targets reuse existing function types, parameter lists, generic parameters, and complete return-type trees.
Named assertion counterparts retain the existing assertion-member and intersection levels.
The function-only target route keeps return unions and intersections inside the function type.
It does not permit an unparenthesized function as a later assertion-union member.
Chained assertions, grouped calls, and existing logical, equality, nullish, and conditional expressions retain their complete trees.
Grouped assertion targets and ungrouped arithmetic after assertions remain unsupported.

Required named tuple elements reuse the strict tuple lists and their existing trailing-comma route.
Each element retains its label, colon, and complete type subtree inside a named element and the existing tuple-element wrapper.
Mixed bare and named elements parse without semantic checks. Named optional and named rest elements remain unsupported.
The first compile reached the 24,576-state local bound before conflict checking.
The TypeScript-only bound is now 32,768 states. Shared compiler, item, table, and runtime limits remain unchanged.
An interrupted compile has no verified result. A fresh exact compile and the post-format exact compile both pass.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 300/302 | 1,424,280 | 99.984 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 3,167/3,168 | 18,350,018 | 99.999864 |
| NestJS | 1,777/2,062 | 3,875,694 | 66.885 |

The complete scan gains two TypeScript files and 5,707 clean bytes. It loses no previously clean file.
Larger files pass the new constructs but still contain other unsupported syntax.
`artifacts/framework-core-syntax45-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax45-coverage.csv` independently checks every record. All Asast records agree.
The new fixture checks 403 node ranges, including unnamed wrappers and tokens.
Native TypeScript accepts its positive source and confirms 22 malformed probes and 12 valid unsupported probes.
All 118 language tests pass. All ten qualification commands pass once, in order, without timeout.
The debug partitions and release suite each pass 225 unit/integration tests and one doctest across 32 groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax45-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
Bash, PHP, and Rust retain their verified results. This pass makes no new timing claim.

## Class Fields And Async Generic Arrows

Pass forty-six adds computed class fields, contextual field names, and typed async generic arrows to TypeScript.
Computed fields reuse the complete existing computed-property expression tree.
They retain existing modifier, decorator, type, initializer, and optional typed-field forms.
The contextual names `type`, `of`, `from`, and `meta` use an unnamed counterpart of the existing class-field identifier level.
Existing names and computed method routes remain unchanged.
Async generic arrows reuse generic parameters, typed arrow parameters, return annotations, and complete expression or block bodies.
Their first parameter must use the existing typed-arrow syntax. Empty and untyped-first generic arrows remain unsupported.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 300/302 | 1,424,280 | 99.984 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 3,167/3,168 | 18,350,018 | 99.999864 |
| NestJS | 1,781/2,062 | 3,935,190 | 67.912 |

The complete scan gains four TypeScript files and 59,496 clean bytes. It loses no previously clean file.
Gains include the 21,310-byte instance wrapper and 34,682-byte Kafka interface.
`artifacts/framework-core-syntax46-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax46-coverage.csv` independently checks every record. All Asast records agree.
The new fixture checks 500 node ranges, including unnamed wrappers and tokens.
Native TypeScript accepts its positive source and confirms 20 malformed probes and 13 valid unsupported probes.
All 119 language tests pass. Formatting and strict workspace Clippy pass.

Qualification used split runs after host sleep interrupted three attempts.
The original `qualification46-debug-grammar.log` and `qualification46b-debug-grammar.log` remain as timeout evidence.
The `qualification46c-debug-host-nonweb.log` attempt also timed out. Power logs record repeated sleep during these attempts.
The successful `qualification46c-debug-grammar-{other,php,typescript}.log` partitions cover all grammar tests.
The successful `qualification46d-*` partitions cover the other debug host tests, CLI tests, release suite, and library documentation.
The first successful language run supplies the debug language-test results; it was not repeated after the timeouts.
Native process-scoped sleep assertions protected the final bounded commands. They do not change persistent power settings.
Both profiles pass 226 unit/integration tests and one doctest.
Debug uses 33 groups after CLI partitioning. Release uses 32 groups.
Both strict Clippy checks and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax46-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Object Methods And Class Heritage

Pass forty-seven adds ordinary async methods and generator methods to TypeScript object literals.
Async generator methods reuse the same complete key, parameter, return-type, and body trees.
Keys retain existing named, quoted, and computed forms. Existing multiplication and async colon-property routes remain unchanged.
Yield expressions remain unsupported. The new method forms do not change scope or semantic checks.
Class expressions accept the existing nonempty inheritance forms through an unnamed heritage counterpart.
Bare anonymous and named class-expression productions stay unchanged.
Generic class-expression parameters and implements clauses remain unsupported.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 300/302 | 1,424,280 | 99.984 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 3,167/3,168 | 18,350,018 | 99.999864 |
| NestJS | 1,785/2,062 | 3,939,510 | 67.986 |

The complete scan gains four TypeScript files and 4,320 clean bytes. It loses no previously clean file.
Larger generator fixtures now reach their yield expressions. The module file reaches a later generic call.
`artifacts/framework-core-syntax47-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax47-coverage.csv` independently checks every record. All Asast records agree.
The new fixture checks 451 node ranges, including unnamed wrappers and tokens.
Native TypeScript accepts its positive source and confirms 16 malformed probes and 13 valid unsupported probes.
All 120 language tests pass. All ten qualification commands pass once, in order, without timeout.
Both profiles pass 227 unit/integration tests and one doctest across 32 groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
Long checks use bounded native process-scoped sleep assertions, without changing persistent power settings.
All thirteen hashes match `artifacts/syntax47-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
Bash, PHP, and Rust retain their verified results. This pass makes no new timing claim.

## Type-Query Assertions

Pass forty-eight adds direct `typeof` and `keyof` assertion targets with complete child trees.
Direct queries reuse `qualified_name` under the existing `type_assertion` node.
Their array and index suffixes wrap the query through the existing recursive productions.
The named `keyof_type_assertion` counterpart retains the assertion-member level and wraps the existing `keyof_type` subtree.
Its operand owns every postfix suffix. The operator result does not accept an outer suffix.
Both forms work as first or later union and intersection members. Existing function assertion returns keep their complete type trees.
Grouped assertion targets remain unsupported.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 300/302 | 1,424,280 | 99.984 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 3,167/3,168 | 18,350,018 | 99.999864 |
| NestJS | 1,786/2,062 | 3,954,091 | 68.238 |

The complete scan gains one TypeScript file and 14,581 clean bytes. It loses no previously clean file.
The cross-origin protection source now parses without errors. Other query targets reach later unsupported syntax.
`artifacts/framework-core-syntax48-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax48-coverage.csv` independently checks every record. All Asast records agree.
The new fixture checks 466 node ranges, including unnamed wrappers and tokens.
Native TypeScript accepts its 60-line positive source and confirms 20 malformed probes and eight valid unsupported probes.
The first host run finds one obsolete rejection for the now-supported `value as keyof T` form.
That log remains at `artifacts/syntax48-languages.log`. A fixture-only repair removes the obsolete rejection.
The fresh run passes all 121 language tests in `artifacts/syntax48b-languages.log`.
All ten qualification commands pass once, in order, without timeout.
Both profiles pass 228 unit/integration tests and one doctest.
The partitioned debug commands report 30 result groups. The release suite reports 32 groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax48-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Indexed Constructor Targets

Pass forty-nine adds indexed constructor targets in all four existing TypeScript primary-expression contexts.
Every new target requires a qualified name and one nonempty index before further indexes or dot properties.
The unnamed `indexed_constructor_target` retains the complete existing `qualified_name` subtree and every recursive target child.
Constructor arguments reuse the existing complete argument-list productions.
`new C[x]()` constructs an indexed target. `new C()[x]` indexes the constructed result.
Result properties and calls remain outside the target. All eight prior constructor productions stay unchanged.
Generic indexed targets, argument-free constructors, parenthesized targets, and nested `new` targets remain unsupported.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 300/302 | 1,424,280 | 99.984 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 3,167/3,168 | 18,350,018 | 99.999864 |
| NestJS | 1,795/2,062 | 4,009,381 | 69.192 |

The complete scan gains nine TypeScript files and 55,290 clean bytes. It loses no previously clean file.
Gains include the validation pipe, seven smaller pipes, and the gRPC client.
`artifacts/framework-core-syntax49-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax49-coverage.csv` independently checks every record. All Asast records agree.
The final fixture checks 642 node ranges, including unnamed wrappers and tokens.
Native TypeScript accepts its 40-line positive source and confirms 16 malformed probes and seven valid unsupported probes.
All 122 language tests pass. All ten qualification commands pass once, in order, without timeout.
Both profiles pass 229 unit/integration tests and one doctest.
The partitioned debug commands report 30 result groups. The release suite reports 32 groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax49-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
Bash, PHP, and Rust retain their verified results. This pass makes no new timing claim.

## Object Accessors

Pass fifty reuses the existing named getter and setter nodes in TypeScript object literals.
Two new `nonshorthand_property` alternatives retain complete accessor subtrees and the existing object-property wrapper chain.
No symbols, tokens, named flags, accessor definitions, class routes, or candidate-object routes change.
Ordinary `get()` and `set(value)` methods, colon properties, shorthand properties, and bindings retain their previous trees.
Setter binding patterns, optional types, defaults, and trailing commas reuse existing productions.
Quoted, computed, and numeric accessor keys remain unsupported. Unsupported accessor signatures remain outside the subset.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 300/302 | 1,424,280 | 99.984 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 3,167/3,168 | 18,350,018 | 99.999864 |
| NestJS | 1,796/2,062 | 4,020,823 | 69.389 |

The complete scan gains one TypeScript file and 11,442 clean bytes. It loses no previously clean file.
`artifacts/framework-core-syntax50-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax50-coverage.csv` independently checks every record. All Asast records agree.
The new fixture checks 542 node ranges, including unnamed wrappers and tokens.
Native TypeScript accepts its 40-line positive source and confirms nine malformed probes and 14 valid unsupported probes.
Syntax-only parsing accepts the bodyless accessor probes. These remain valid unsupported cases, not syntax-error claims.
All 123 language tests pass. All ten qualification commands pass once, in order, without timeout.
Both profiles pass 230 unit/integration tests and one doctest.
The partitioned debug commands report 30 result groups. The release suite reports 32 groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax50-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Assertion Return Predicates

Pass fifty-one adds bounded assertion return predicates with complete parameter-name and type subtrees.
The named `assertion_predicate` accepts `asserts value` or wraps a named `assertion_type_predicate` for `asserts value is Type`.
Unnamed parameter-name and identifier counterparts retain both existing name levels and a named token.
Ordinary `asserts` identifiers retain their binding, property, method, qualified-name, and type-name routes.

One lexer mode starts only when `asserts` appears in the existing operand mode.
Horizontal whitespace and ASCII single-line block comments preserve that mode. Other trivia restores the default mode.
A distinct parameter token prevents a skipped line terminator from becoming an assertion predicate.
New predicates inside template substitutions and existing keyword parameter names remain unsupported.
Ordinary identifiers and functions inside template substitutions retain their previous lexer behavior.
This change does not add assertion function types, ambient assertion declarations, or untyped single-name assertion arrows.

Object-yield support was considered first and deferred without grammar edits.
Its newline-before-object case needs a different native tree and cannot use an unguarded yield production.
The unbuilt host loader was removed. No object-yield artifacts or timing claims were added.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 300/302 | 1,424,280 | 99.984 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 3,167/3,168 | 18,350,018 | 99.999864 |
| NestJS | 1,797/2,062 | 4,038,189 | 69.689 |

The complete scan gains the 17,366-byte multipart parser. It loses no previously clean file.
`artifacts/framework-core-syntax51-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax51-coverage.csv` independently checks every record. All Asast records agree.
The new fixture checks 389 node ranges, including unnamed wrappers and tokens.
Native TypeScript accepts its 59-line positive source and confirms nine malformed probes and nine valid unsupported probes.
Thirteen separator controls agree between native TypeScript and the host tests: three accepted and ten rejected.
These controls include CR, LF, CRLF, Unicode line separators, and comments that contain line terminators.
All 125 language tests pass. All ten qualification commands pass once, in order, without timeout.
Both profiles pass 232 unit/integration tests and one doctest.
The partitioned debug commands report 30 result groups. The release suite reports 32 groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax51-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Async Iteration And Exponents

Pass fifty-two adds declaration-based `for await` loops and decimal exponent numbers.
Six new loop productions reuse the existing matched and unmatched statement nodes.
They retain every keyword, binding pattern, source expression, and body child.
Existing `for/of`, `for/in`, bare `for/of`, and C-style loop productions stay unchanged.
Bare async-loop bindings remain unsupported. Syntax acceptance does not check the enclosing async context.

The unchanged decimal mantissa accepts an optional exponent with an optional sign and digits separated by single underscores.
Each valid number remains one complete named token. The hexadecimal branch and its boundary guard stay unchanged.
An exponent-only invalid token prevents malformed suffixes from splitting into identifiers or operators.
Valid number ties win. Existing decimal and hexadecimal property-access boundaries remain unchanged.
Leading-dot tokens, trailing-dot tokens, and fraction separators remain unsupported as numeric-token forms.

The first exact compile reaches the TypeScript-local limit of 8,000,000 LR items, not a grammar conflict.
Raising only that local budget to 16,000,000 allows compilation. The state budget remains 32,768.
The shared compiler and runtime remain unchanged.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 300/302 | 1,424,280 | 99.984 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 3,167/3,168 | 18,350,018 | 99.999864 |
| NestJS | 1,802/2,062 | 4,080,341 | 70.416 |

The complete scan gains five TypeScript files and 42,152 clean bytes. It loses no previously clean file.
`artifacts/framework-core-syntax52-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax52-coverage.csv` independently checks every record. All Asast records agree.
The fixture checks 533 node ranges, including unnamed wrappers and tokens.
Native TypeScript accepts its 53-line positive source and confirms 27 malformed probes and five valid unsupported probes.
The first host run finds one TSV symbol-name error. Its log remains at `artifacts/syntax52-languages.log`.
A fixture-only correction uses `empty_optional_else`. The fresh run passes all 126 language tests in `artifacts/syntax52b-languages.log`.
All ten qualification commands pass once, in order, without timeout.
Both profiles pass 233 unit/integration tests and one doctest.
The partitioned debug commands report 30 result groups. The release suite reports 32 groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax52-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Parenthesized Constructor Targets

Pass fifty-three adds parenthesized constructor targets through four new primary productions.
Each route reuses the complete existing `parenthesized_assignment_expression` subtree and requires constructor arguments.
Supported targets include calls, member access, indexing, class expressions, and nested grouped calls.
Every route retains its previous expression levels, named flags, target parentheses, and argument wrappers.
In `new (C())()[x]`, the index belongs outside the constructed result.
In `new (C[x])()`, the constructor target owns the index.
Existing qualified-name, generic qualified-name, and indexed constructor productions remain unchanged.
Single-group bare names and constructors without arguments remain unsupported.
The lexer, symbol declarations, runtime, shared compiler, and local compilation limits remain unchanged.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 300/302 | 1,424,280 | 99.984 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 3,167/3,168 | 18,350,018 | 99.999864 |
| NestJS | 1,816/2,062 | 4,160,280 | 71.796 |

The complete scan gains fourteen TypeScript files and 79,939 clean bytes. It loses no previously clean file.
`artifacts/framework-core-syntax53-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax53-coverage.csv` independently checks every record. All Asast records agree.
Native TypeScript accepts the 31-line positive fixture and confirms fourteen malformed probes and nine valid unsupported probes.
The fixture checks 488 node ranges, including unnamed wrappers, empty productions, and tokens.
The first host run finds incorrect arrow-body TSV names. Its log remains at `artifacts/syntax53-languages.log`.
A fixture-only correction uses the complete existing statement-expression counterparts.
The fresh run passes all 127 language tests in `artifacts/syntax53b-languages.log`.
All ten qualification commands pass once, in order, without timeout.
Both profiles pass 234 unit/integration tests and one doctest.
The partitioned debug commands report 30 result groups. The release suite reports 32 groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax53-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Binary And Octal Numbers

Pass fifty-four adds binary and octal integer alternatives to the existing named `number` token.
Both prefix cases require at least one valid digit. Single underscores occur only between valid digits.
One unnamed invalid-prefix guard rejects empty prefixes and longer adjacent ASCII identifier suffixes.
The earlier valid number token wins equal-length matches. Property-access dots remain outside each number.
Existing decimal, exponent, and hexadecimal rules remain unchanged. No parser production or lexer mode changes.
Adjacent `in` and `instanceof` keywords remain unsupported, although native syntax-only parsing accepts these boundaries.
Binary and octal bigint literals also remain valid unsupported forms.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 300/302 | 1,424,280 | 99.984 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 3,167/3,168 | 18,350,018 | 99.999864 |
| NestJS | 1,817/2,062 | 4,169,439 | 71.954 |

The complete scan gains `packages/common/test/utils/shared.utils.spec.ts` and 9,159 clean bytes.
It loses no previously clean file.
`artifacts/framework-core-syntax54-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax54-coverage.csv` independently checks every record. All Asast records agree.
Native TypeScript accepts the 37-line positive fixture and confirms 26 malformed probes and eight valid unsupported probes.
The fixture checks 381 node ranges, including unnamed wrappers, empty productions, and tokens.
All 128 language tests pass in `artifacts/syntax54-languages.log` without fixture corrections.
All ten qualification commands pass once, in order, without timeout.
Both profiles pass 235 unit/integration tests and one doctest.
The partitioned debug commands report 30 result groups. The release suite reports 32 groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax54-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
The runtime, shared compiler, other grammars, and local compilation limits remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Inline Type Exports

Pass fifty-five adds inline type-only named export specifiers.
The named `exported_type_name` node reuses the existing import-specifier pattern beneath `export_name`.
It retains the modifier, identifier wrapper, optional alias, and every token.
Value exports named `type`, including `type as Value`, keep their existing routes and trees.
Whole-list type exports and contextual names outside the existing identifier route remain unsupported.

The first host run confirms an old export-list defect: repeated trailing commas parse without errors.
The strict `trailing_export_names` counterpart now permits only one final comma.
It retains the previous unnamed outer level and complete inner `export_names` subtree.
Nontrailing lists keep their existing productions. Plain exports and re-exports use the same strict list rule.
The original failed run remains in `artifacts/syntax55-languages.log`.
The fresh run passes all 129 language tests in `artifacts/syntax55b-languages.log`.

The complete scan retains all previously clean files but adds no fully clean file.
NestJS coverage remains 1,817/2,062 files and 4,169,439/5,794,585 bytes, or 71.954%.
The logger file's diagnostic count falls from three to two. Its first error moves from byte 451 to byte 8,080.
Later syntax remains unsupported. This partial improvement is not a clean-file gain or a timing result.
`artifacts/framework-core-syntax55b-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax55b-coverage.csv` independently checks every record. All Asast records agree.
Native TypeScript accepts the 31-line positive fixture and confirms 26 malformed probes and fourteen valid unsupported probes.
The fixture checks 363 node ranges, including unnamed wrappers and tokens.
All ten qualification commands pass once, in order, without timeout.
Both profiles pass 236 unit/integration tests and one doctest.
The partitioned debug commands report 30 result groups. The release suite reports 32 groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax55b-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
The runtime, shared compiler, other grammars, lexer, and local compilation limits remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Tuple Type Assertions

Pass fifty-six adds one `type_assertion` production that reuses the complete existing `tuple_type` subtree.
It retains every tuple element, unnamed wrapper, token, and named flag.
Array and indexed-access suffixes wrap the outer assertion. Nested element suffixes remain inside the tuple.
Existing tuple restrictions remain unchanged. Named optional and rest elements, grouped type targets, and `satisfies` remain unsupported.
Two older rejection probes now have positive coverage. Their old positions retain malformed tuple checks.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 300/302 | 1,424,280 | 99.984 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 3,167/3,168 | 18,350,018 | 99.999864 |
| NestJS | 1,824/2,062 | 4,185,363 | 72.229 |

The complete scan gains seven NestJS files and 15,924 clean bytes. It loses no previously clean file.
The gains include `logger.service.ts`, `repl-logger.ts`, the log-level utility test, and four context-host tests.
`artifacts/framework-core-syntax56-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax56-coverage.csv` independently checks every record. All Asast records agree.
Native TypeScript accepts the 38-line positive fixture and confirms 24 malformed probes and sixteen valid unsupported probes.
It also confirms every rejection classification in the two updated older fixtures.
The new fixture checks 408 node ranges, including unnamed wrappers, empty productions, and tokens.
All 130 language tests pass in `artifacts/syntax56-languages.log` without fixture corrections.
All ten qualification commands pass once, in order, without timeout.
Both profiles pass 237 unit/integration tests and one doctest.
The partitioned debug commands report 30 result groups. The release suite reports 32 groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax56-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
The runtime, shared compiler, other grammars, lexer, and local compilation limits remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Async Closed Arrow Heads

Pass fifty-seven adds three async arrow routes that reuse existing closed parameter heads.
Single defaults retain `parenthesized_default_assignment` and `identifier_assignment` nodes.
Shorthand objects and identifier-only arrays retain `parenthesized_object_candidate` and the complete existing candidate-expression chain.
Default-first multiple parameters reuse the existing nonempty parameter tail.
All three routes retain the async token, optional return annotation, arrow token, and complete body subtree.
Old synchronous and async routes, lexer modes, and compilation limits remain unchanged.
Empty object heads, lone default trailing commas, typed destructuring, binding defaults, and binding rest remain unsupported.
Seven older rejection probes now have positive coverage. Their old positions retain malformed syntax checks.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 300/302 | 1,424,280 | 99.984 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 3,167/3,168 | 18,350,018 | 99.999864 |
| NestJS | 1,827/2,062 | 4,213,072 | 72.707 |

The complete scan gains three NestJS files and 27,709 clean bytes. It loses no previously clean file.
The gains are `express-not-found.spec.ts`, `class-serializer.interceptor.spec.ts`, and `interceptors-consumer.ts`.
`artifacts/framework-core-syntax57-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax57-coverage.csv` independently checks every record. All Asast records agree.
Native TypeScript accepts the 35-line positive fixture and confirms nineteen malformed probes and seventeen valid unsupported probes.
Native syntax-only parsing accepts a comma after rest. This semantic-invalid case remains a valid unsupported syntax probe.
Native checks also confirm all seven updated older rejection probes are malformed.
The new fixture checks 263 node ranges, including unnamed wrappers, empty productions, and tokens.
All 131 language tests pass in `artifacts/syntax57-languages.log` without fixture corrections.
All ten qualification commands pass once, in order, without timeout.
Both profiles pass 238 unit/integration tests and one doctest.
The partitioned debug commands report 30 result groups. The release suite reports 32 groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax57-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
The runtime, shared compiler, other grammars, lexer, and local compilation limits remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Class And Leading Assertions

Pass fifty-eight adds class-expression `implements` clauses, decorated definite fields, and leading assertion separators.
Four class-expression routes reuse the existing name, heritage, type-list, and body trees.
The nonempty unnamed `class_expression_implements` counterpart retains the existing implements-list level without duplicating nullable old routes.
Decorated definite fields reuse the existing identifier, modifier, decorator, and type subtrees. They do not accept initializers.
Named leading assertion counterparts retain the separator and every existing assertion union or intersection child.
All previous class-expression and assertion productions remain unchanged. No lexer, mode, runtime, or compiler change is required.
Three older rejection probes now have positive coverage. Their old positions retain malformed syntax checks.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 300/302 | 1,424,280 | 99.984 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 3,167/3,168 | 18,350,018 | 99.999864 |
| NestJS | 1,829/2,062 | 4,234,138 | 73.071 |

The complete scan gains `packages/core/middleware/builder.ts` and `packages/microservices/server/server.ts`, totaling 21,066 clean bytes.
It loses no previously clean file. The decorated-field target retains later unsupported syntax and is not a clean-file gain.
`artifacts/framework-core-syntax58-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax58-coverage.csv` independently checks every record. All Asast records agree.
Native TypeScript accepts the 42-line positive fixture and confirms 22 malformed probes and eleven valid unsupported probes.
Native checks also confirm all three updated older rejection probes are malformed.
The new fixture checks 313 node ranges, including unnamed wrappers, empty productions, and tokens.
All 132 language tests pass in `artifacts/syntax58-languages.log` without fixture corrections.
All ten qualification commands pass once, in order, without timeout.
Both profiles pass 239 unit/integration tests and one doctest.
The partitioned debug commands report 30 result groups. The release suite reports 32 groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax58-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
The runtime, shared compiler, other grammars, lexer, and local compilation limits remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Bounded Infer Types

Pass fifty-nine adds unconstrained `infer` types beside `keyof` at the intersection level.
The named `infer_type` node retains the contextual token and the complete existing inferred-name wrapper.
It does not use `type_atom` or `type_postfix`. Ungrouped array, index, generic, and qualified suffixes remain rejected.
Existing general identifier routes retain runtime bindings, properties, methods, and qualified members named `infer`.
The contextual token follows existing lexer-mode membership and reset rules. No new lexer mode is required.
Constrained infer types, direct infer assertion targets, and single grouped infer targets remain unsupported.

The first exact compile reaches the TypeScript-local 32,768-state limit without reporting a grammar conflict.
Only that local state budget rises to 40,960. The 16-million-item budget remains unchanged.
The required exact compile then passes. The shared compiler and runtime remain unchanged.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 300/302 | 1,424,280 | 99.984 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 3,167/3,168 | 18,350,018 | 99.999864 |
| NestJS | 1,830/2,062 | 4,239,291 | 73.160 |

The complete scan gains `packages/core/discovery/discovery-service.ts` and 5,153 clean bytes. It loses no previously clean file.
Other infer targets retain later unsupported syntax and are not clean-file gains.
`artifacts/framework-core-syntax59-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax59-coverage.csv` independently checks every record. All Asast records agree.
Native TypeScript accepts the 33-line positive fixture and confirms 21 malformed probes and twelve valid unsupported probes.
The new fixture checks 263 node ranges, including unnamed wrappers, empty productions, and tokens.
All 133 language tests pass in `artifacts/syntax59-languages.log` without fixture corrections.
All ten qualification commands pass once, in order, without timeout.
Both profiles pass 240 unit/integration tests and one doctest.
The partitioned debug commands report 30 result groups. The release suite reports 32 groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax59-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
The runtime, shared compiler, and other grammars remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Untyped Class Fields

Pass sixty adds untyped identifier class fields that end with a semicolon and have no initializer.
The two productions reuse `class_member`, recursive `member_modifiers`, `identifier`, and the existing decorator subtree.
They work in existing class declarations, class expressions, and template substitutions.
Typed and initialized fields, methods, accessors, class heritage, wrappers, and token flags remain unchanged.
Optional or definite untyped fields, computed names, keyword-name counterparts, and untyped `declare` fields remain unsupported.
The runtime, shared compiler, other grammars, compile limits, and frozen baseline remain unchanged.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 300/302 | 1,424,280 | 99.984 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 3,167/3,168 | 18,350,018 | 99.999864 |
| NestJS | 1,838/2,062 | 4,254,677 | 73.425 |

The complete scan gains eight NestJS files and 15,386 clean bytes. It loses no previously clean file.
The gains include the listener metadata test, gateway metadata test, and six decorator tests.
`artifacts/framework-core-syntax60-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax60-coverage.csv` independently checks every record. All Asast records agree.
Native TypeScript accepts the 31-line positive fixture and confirms fourteen malformed probes and sixteen valid unsupported probes.
The new fixture checks 231 node ranges, including unnamed wrappers, empty productions, and tokens.
All 134 language tests pass in `artifacts/syntax60-languages.log` without fixture corrections.
All ten qualification commands pass once, in order, without timeout.
Both profiles pass 241 unit/integration tests and one doctest.
The partitioned debug commands report 30 result groups. The release suite reports 32 groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax60-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Contextual Satisfies Expressions

Pass sixty-one adds named `satisfies_expression` nodes with complete type operands under the existing assertion level.
Direct expressions and mixed `as` chains retain all old wrappers. Repeated operators associate to the left.
The statement counterpart supports chains that start with `as`. Direct bare-statement `satisfies` remains unsupported.
Contextual bindings, type names, properties, methods, and assertion parameter names retain their existing name wrappers.
The token uses existing lexer modes. It adds no mode or shared runtime behavior.
The existing skipped-newline contract does not enforce the no-line-terminator rule before `satisfies`.

The first exact compile finds a conflict between direct statement `satisfies` and contextual type-alias names.
Removing only the direct statement route resolves that conflict without changing existing declarations or `as` trees.
The host fixture then finds a token-priority error after `asserts`.
Moving the new token before the assertion-parameter catchall fixes the operator case.
An explicit assertion-parameter name route preserves both `asserts satisfies` and `asserts satisfies is Item`.
The required exact compile passes after this repair. Compile limits remain unchanged.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 300/302 | 1,424,280 | 99.984 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 3,167/3,168 | 18,350,018 | 99.999864 |
| NestJS | 1,839/2,062 | 4,255,737 | 73.443 |

The complete scan gains `packages/core/helpers/router-method-factory.ts` and 1,060 clean bytes. It loses no previously clean file.
The log-levels file reaches its later unsupported `(typeof LOG_LEVELS)[number]` type and is not a clean-file gain.
`artifacts/framework-core-syntax61b-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax61b-coverage.csv` independently checks every record. All Asast records agree.
Native TypeScript accepts 36 positive lines and confirms fifteen malformed probes and ten valid unsupported probes.
The fixture checks 271 node ranges, including unnamed wrappers, empty productions, and tokens.
One old tuple rejection now uses a confirmed malformed missing type. Its formerly unsupported expression has a positive test.
All 135 language tests pass in `artifacts/syntax61b-languages.log`.
All ten qualification commands pass once, in order, without timeout.
Both profiles pass 242 unit/integration tests and one doctest.
The partitioned debug commands report 30 result groups. The release suite reports 32 groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax61b-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
The runtime, shared compiler, other grammars, and limits remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Grouped Type Queries

Pass sixty-two adds named `parenthesized_type_query` and `typeof_type_query` nodes.
The query keeps every qualified-name wrapper and token. The existing `type_postfix` level owns array and index suffixes.
This route supports full type contexts, including generic arguments, tuples, function returns, and `satisfies` operands.
It does not enter `type_atom`, which would admit malformed generic suffixes after a grouped query.
Direct grouped assertion targets and nested single-query parentheses remain unsupported.
The existing bare query and parenthesized union productions remain unchanged.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 300/302 | 1,424,280 | 99.984 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 3,167/3,168 | 18,350,018 | 99.999864 |
| NestJS | 1,841/2,062 | 4,258,011 | 73.483 |

The complete scan gains `packages/common/constants.ts` and `packages/common/services/log-levels.constant.ts`.
These files add 2,274 clean bytes. The scan loses no previously clean file.
`artifacts/framework-core-syntax62-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax62-coverage.csv` independently checks every record. All Asast records agree.
Native TypeScript accepts thirty positive statements and confirms fifteen malformed probes and six valid unsupported probes.
The fixture checks 205 node ranges, including unnamed wrappers, empty productions, and punctuation.
Both exact grammar checks pass without conflicts. Compile limits remain unchanged.
All 136 language tests pass in `artifacts/syntax62-languages.log`.
All ten qualification commands pass once, in order, without timeout.
Both profiles pass 243 unit/integration tests and one doctest.
The partitioned debug commands report thirty result groups. The release suite reports thirty-two groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax62-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
The runtime, shared compiler, other grammars, and limits remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Later Object Arrow Bindings

Pass sixty-three adds one later untyped arrow parameter route through `object_binding_pattern` and `optional_initializer`.
The route retains all binding wrappers, property defaults, nested bindings, rest properties, and the complete initializer expression.
Existing identifier-first, typed-first, and default-first arrow lists retain their prior routes.
First-parameter destructuring and typed object parameters keep their existing limits.
The change adds no symbol, token, mode, shared compiler behavior, or runtime behavior.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 300/302 | 1,424,280 | 99.984 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 3,167/3,168 | 18,350,018 | 99.999864 |
| NestJS | 1,842/2,062 | 4,282,329 | 73.902 |

The complete scan gains `packages/microservices/test/context/rpc-context-creator.spec.ts` and 24,318 clean bytes.
It loses no previously clean file.
`artifacts/framework-core-syntax63-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax63-coverage.csv` independently checks every record. All Asast records agree.
Native TypeScript accepts twenty positive statements and confirms twelve malformed probes and eight valid unsupported probes.
The fixture checks 164 node ranges, including binding subtrees, unnamed wrappers, empty productions, and tokens.
The exact grammar test passes without conflicts. Compile limits remain unchanged.
The first host run finds one incorrect fixture expectation for an unchanged grouped-object wrapper.
Replacing that expectation with `parenthesized_primary_expression` fixes the fixture without a grammar change.
All 137 language tests pass in `artifacts/syntax63b-languages.log`.
All ten qualification commands pass once, in order, without timeout.
Both profiles pass 244 unit/integration tests and one doctest.
The partitioned debug commands report thirty result groups. The release suite reports thirty-two groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax63-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
The runtime, shared compiler, other grammars, and limits remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Class Expression Arrow Bodies

Pass sixty-four adds one direct `class_expression` route under `arrow_body`.
It reuses the full class subtree without changing expression-statement rules or existing arrow bodies.
Anonymous, named, inherited, and implemented classes keep their existing members, wrappers, tokens, and named flags.
Direct postfix operations after the class remain unsupported in this new route.
The change adds no symbol, token, mode, shared compiler behavior, or runtime behavior.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 300/302 | 1,424,280 | 99.984 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 3,167/3,168 | 18,350,018 | 99.999864 |
| NestJS | 1,846/2,062 | 4,306,100 | 74.312 |

The complete scan gains four class-factory test files and 23,771 clean bytes.
They test pipe, guard, interceptor, and external-exception-filter contexts. The scan loses no previously clean file.
`artifacts/framework-core-syntax64-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax64-coverage.csv` independently checks every record. All Asast records agree.
Native TypeScript accepts twenty positive statements and confirms twelve malformed probes and eight valid unsupported probes.
The fixture checks 150 node ranges, including class members, unnamed wrappers, empty productions, and tokens.
The exact grammar test passes without conflicts. Compile limits remain unchanged.
All 138 language tests pass in `artifacts/syntax64-languages.log`.
All ten qualification commands pass once, in order, without timeout.
Both profiles pass 245 unit/integration tests and one doctest.
The partitioned debug commands report thirty result groups. The release suite reports thirty-two groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax64-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
The runtime, shared compiler, other grammars, and limits remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Constructor Function Types

Pass sixty-five adds the named `constructor_type` node under the full `type` route.
Two productions support `new (parameters) => Type` with complete existing parameter and return-type trees.
The return type owns unions, intersections, arrays, function types, conditional types, and nested constructor types.
Aliases, fields, tuples, generic arguments, and `satisfies` operands use the existing full-type contexts.
Generic, abstract, grouped, and direct constructor assertion targets remain unsupported.
The change adds no tokens, lexer modes, shared compiler behavior, or runtime behavior.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 300/302 | 1,424,280 | 99.984 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 3,167/3,168 | 18,350,018 | 99.999864 |
| NestJS | 1,849/2,062 | 4,309,496 | 74.371 |

The complete scan gains three files and 3,396 clean bytes. It loses no previously clean file.
The files cover the REPL constructor, the merge-with-values constructor alias, and HTTP-error constructor tuples.
`artifacts/framework-core-syntax65-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax65-coverage.csv` independently checks every record. All Asast records agree.
Native TypeScript accepts twenty positive statements and confirms twelve malformed probes and eight valid unsupported probes.
The fixture checks 150 node ranges, including parameter wrappers, return types, empty productions, and tokens.
Two former rejection probes become positive controls. Their replacements have confirmed native syntax errors.
The first exact grammar build reaches the 16,777,216 table-entry limit before conflict checks finish.
The local TypeScript table-entry cap rises to 25,165,824. The 40,960 state and 16,000,000 item caps remain unchanged.
The next exact grammar test passes without conflicts. Shared compiler limits remain unchanged.
The first host run finds one incorrect fixture expectation for the unchanged `void` union-member wrapper.
Replacing `type` with `type_postfix` fixes that expectation without changing the grammar or check count.
All 139 language tests pass in `artifacts/syntax65b-languages.log`.
All ten qualification commands pass once, in order, without timeout.
Both profiles pass 246 unit/integration tests and one doctest.
The partitioned debug commands report thirty result groups. The release suite reports thirty-two groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax65-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
The runtime, shared compiler, and other grammars remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Default Export Expressions

Pass sixty-six adds one `export_declaration` production through the existing full `expression` route.
It retains every expression wrapper and token. Each default export requires an explicit final semicolon.
Calls, objects, arrows, function expressions, class expressions, and other supported expressions keep their existing trees and limits.
Default class and function declarations without final semicolons remain unsupported. The change does not add automatic semicolon insertion.
The change adds no symbols, tokens, lexer modes, shared compiler behavior, runtime behavior, or limit changes.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 300/302 | 1,424,280 | 99.984 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 3,167/3,168 | 18,350,018 | 99.999864 |
| NestJS | 1,854/2,062 | 4,311,312 | 74.402 |

The complete scan gains five configuration files and 1,816 clean bytes. It loses no previously clean file.
`artifacts/framework-core-syntax66-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax66-coverage.csv` independently checks every record. All Asast records agree.
Native TypeScript accepts twenty positive source statements and confirms twelve malformed probes and eight valid unsupported probes.
Four final semicolons create separate native `EmptyStatement` nodes after function and class declarations.
These nodes do not change the twenty-case fixture budget or the grammar's complete expression trees.
The fixture checks 150 node ranges, including export wrappers, expression subtrees, empty productions, and tokens.
Existing semicolonless default-class rejection probes remain unsupported and unchanged.
The exact grammar test passes without conflicts. All 140 language tests pass in `artifacts/syntax66-languages.log`.
All ten qualification commands pass once, in order, without timeout.
Both profiles pass 247 unit/integration tests and one doctest.
The partitioned debug commands report thirty result groups. The release suite reports thirty-two groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax66-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
The runtime, shared compiler, other grammars, and limits remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Static Object Properties

Pass sixty-seven adds one `nonshorthand_property` production for `static: expression` in object literals.
It retains the keyword, colon, complete expression subtree, and existing object wrappers.
First, later, nested, and spread-adjacent properties use the same route.
Existing `static()` object methods and class `static` fields retain their prior trees.
Static shorthand, binding properties, type members, and other reserved property names remain unsupported.
The change adds no symbols, tokens, lexer modes, shared compiler behavior, runtime behavior, or limit changes.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 300/302 | 1,424,280 | 99.984 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 3,167/3,168 | 18,350,018 | 99.999864 |
| NestJS | 1,856/2,062 | 4,328,767 | 74.704 |

The complete scan gains both inspector test files and 17,455 clean bytes. It loses no previously clean file.
`artifacts/framework-core-syntax67-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax67-coverage.csv` independently checks every record. All Asast records agree.
Native TypeScript accepts twenty positive statements and confirms twelve malformed probes and eight valid unsupported probes.
The fixture checks 150 node ranges, including expression subtrees, object wrappers, empty productions, and tokens.
The exact grammar test passes without conflicts. All 141 language tests pass in `artifacts/syntax67-languages.log`.
All ten qualification commands pass once, in order, without timeout.
Both profiles pass 248 unit/integration tests and one doctest.
The partitioned debug commands report thirty result groups. The release suite reports thirty-two groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax67-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
The runtime, shared compiler, other grammars, and limits remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Generic Interface Methods

Pass sixty-eight adds two generic method-signature productions for interfaces and object types.
Generic parameters follow the existing `identifier_name`. Runtime parameters and return annotations retain their complete existing subtrees.
Semicolon-terminated methods use `method_signature`. A final member can omit its semicolon and uses `final_method_signature`.
Old non-generic methods retain their prior trees. Optional generic methods, generic call signatures, and keyword-name generic methods remain unsupported.
The change adds no symbols, tokens, lexer modes, shared compiler behavior, runtime behavior, or limit changes.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 300/302 | 1,424,280 | 99.984 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 3,167/3,168 | 18,350,018 | 99.999864 |
| NestJS | 1,866/2,062 | 4,356,245 | 75.178 |

The complete scan gains ten interface files and 27,478 clean bytes. It loses no previously clean file.
`artifacts/framework-core-syntax68-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax68-coverage.csv` independently checks every record. All Asast records agree.
Native TypeScript accepts twenty positive statements and confirms twelve malformed probes and eight valid unsupported probes.
The fixture checks 150 node ranges, including signature wrappers, generic parameters, runtime parameters, return types, empty productions, and tokens.
The former generic-interface rejection becomes a positive control. Its replacement has a confirmed missing-return syntax error.
The exact grammar test passes without conflicts. All 142 language tests pass in `artifacts/syntax68-languages.log`.
All ten qualification commands pass once, in order, without timeout.
Both profiles pass 249 unit/integration tests and one doctest.
The partitioned debug commands report thirty result groups. The release suite reports thirty-two groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax68-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
The runtime, shared compiler, other grammars, and limits remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Is Properties And Arguments

Pass sixty-nine adds `is` to the existing property-keyword helper without adding general identifier or type-identifier routes.
It retains all existing keyword-name wrappers and consumers, including dotted members, object keys, binding keys, type members, and class members.
Existing type predicates retain their prior productions. Bare `is` bindings, shorthand forms, and generic object/type methods remain unsupported.
The property change adds one production without adding a token, lexer mode, or limit change.

The new malformed probe `Object.is(value,, other);` exposes an inherited argument-list defect.
The recursive trailing-comma rule permits empty arguments and repeated commas. Native TypeScript rejects the probe.
The repair adds an unnamed `trailing_argument_list` counterpart containing the nontrailing list and one comma.
Only the `arguments` parent accepts that counterpart. The trailing counterpart cannot recur or precede another argument.
Nontrailing lists retain every existing production, wrapper, child, token, and flag.
Seven old trailing-list checks use the new outer label. Their complete inner `argument_list` checks remain unchanged.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 300/302 | 1,424,280 | 99.984 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 3,167/3,168 | 18,350,018 | 99.999864 |
| NestJS | 1,866/2,062 | 4,356,245 | 75.178 |

The complete scan gains no full file and loses no previously clean file.
The `redact.util.ts` diagnostic count falls from twenty-two to two. Its first remaining error is logical assignment at line 161.
`artifacts/framework-core-syntax69b-coverage.csv` checks complete arrays and metadata for all 5,875 files after the argument repair.
`artifacts/framework-reference-syntax69b-coverage.csv` independently checks every record. All Asast records agree.
Native TypeScript accepts twenty property-fixture statements and confirms twelve malformed probes and eight valid unsupported probes.
The property fixture checks 150 node ranges. A separate strict-argument test checks twelve node ranges and twelve malformed probes.
Native checks also accept its eight positive fragments, including calls, constructors, decorators, spreads, optional calls, and templates.
The required exact grammar test passes after each grammar edit, including the strict-argument repair.
The first host run passes all 142 old tests but exposes the malformed argument acceptance.
After repair, all 144 language tests pass in `artifacts/syntax69b-languages.log`.
All ten qualification commands pass once, in order, without timeout.
Both profiles pass 251 unit/integration tests and one doctest.
The partitioned debug commands report thirty result groups. The release suite reports thirty-two groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax69b-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
The runtime, shared compiler, other grammars, and limits remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Logical Assignment Operators

Pass seventy adds the full `||=` and `&&=` terminal tokens to the existing compound-assignment operator loop.
The two terminals use the same copied lexer modes and reset actions as `??=`.
Existing assignment routes retain their wrappers, named flags, precedence, and right associativity.
The change adds two terminal productions without adding nonterminals, lexer modes, or limits.
It does not enable general-regex operands after compound assignment. Anchored regex and grouped general-regex controls retain their existing routes.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 300/302 | 1,424,280 | 99.984 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 3,167/3,168 | 18,350,018 | 99.999864 |
| NestJS | 1,867/2,062 | 4,365,049 | 75.330 |

The complete scan gains `packages/common/services/utils/redact.util.ts`, which contains 8,804 bytes.
It loses no previously clean file. NestJS clean-byte coverage reaches 75.329795%.
`artifacts/framework-core-syntax70-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax70-coverage.csv` independently checks every record. All Asast records agree.
Native TypeScript 5.9.3 accepts twenty fixture statements without parse diagnostics.
It confirms twelve malformed probes and eight valid unsupported probes. The fixture checks 150 node ranges.
The required exact grammar test and all 145 host language tests pass.
All ten qualification commands pass once, in order, without timeout.
Both profiles pass 252 unit/integration tests and one doctest.
The partitioned debug commands report thirty result groups. The release suite reports thirty-two groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax70-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
The runtime, shared compiler, other grammars, and limits remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Logical Regex Operands

Pass seventy-one enables the existing general-regex operand mode after `&&`, `||`, and `??` outside template substitutions.
It moves only those three existing tokens from the ordinary reset list to the operand-trigger list.
The grammar adds no terminals, productions, nonterminals, lexer modes, or limits.
Complete regex bodies, classes, escapes, flags, and expression wrappers retain their existing productions and named flags.
Template-substitution actions and compound-assignment restrictions remain unchanged. No old rejection probe changes.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 300/302 | 1,424,280 | 99.984 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 3,167/3,168 | 18,350,018 | 99.999864 |
| NestJS | 1,868/2,062 | 4,376,177 | 75.522 |

The complete scan gains `packages/core/middleware/utils.ts`, which contains 11,128 bytes.
It loses no previously clean file. NestJS clean-byte coverage reaches 75.521836%.
`artifacts/framework-core-syntax71-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax71-coverage.csv` independently checks every record. All Asast records agree.
Native TypeScript 5.9.3 accepts twenty fixture statements without parse diagnostics.
It confirms twelve malformed probes and eight valid unsupported probes. The fixture checks 150 node ranges.
The required exact grammar test passes before fixtures and after the formatting-only trigger-list edit.
All 146 host language tests pass. All ten qualification commands pass once, in order, without timeout.
Both profiles pass 253 unit/integration tests and one doctest.
The partitioned debug commands report thirty result groups. The release suite reports thirty-two groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax71-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
The runtime, shared compiler, other grammars, and limits remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Namespace Type Imports

Pass seventy-two adds one direct import declaration for `import type * as schema from "./schema";`.
The alias retains the existing identifier subtree. Value namespace imports retain their existing `import_clause` subtree.
Named type imports and inline type imports remain unchanged. No old rejection probe changes.
The grammar adds no terminals, nonterminals, lexer modes, or limits.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 300/302 | 1,424,280 | 99.984 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 3,167/3,168 | 18,350,018 | 99.999864 |
| NestJS | 1,871/2,062 | 4,377,178 | 75.539 |

The complete scan gains three Drizzle type files containing 1,001 bytes in total.
It loses no previously clean file. NestJS clean-byte coverage reaches 75.539111%.
`artifacts/framework-core-syntax72-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax72-coverage.csv` independently checks every record. All Asast records agree.
Native TypeScript 5.9.3 accepts twenty fixture statements without parse diagnostics.
It confirms twelve malformed probes and eight valid unsupported probes. The fixture checks 150 node ranges.
The required exact grammar test passes before fixtures and after the formatting-only production-array edit.
All 147 host language tests pass. All ten qualification commands pass once, in order, without timeout.
Both profiles pass 254 unit/integration tests and one doctest.
The partitioned debug commands report thirty result groups. The release suite reports thirty-two groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax72-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
The runtime, shared compiler, other grammars, and limits remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Ambient Variables

Pass seventy-three adds one declaration production for `declare` followed by an existing variable declaration.
It retains complete `const`, `let`, and `var` trees, including bindings, types, initializers, tokens, and named flags.
The existing export declaration also accepts exported ambient variables. No additional export rule is needed.
Empty ambient variable declarations and trailing declarator commas remain unsupported, although native syntax-only parsing accepts them.
The grammar adds no semantic checks, terminals, nonterminals, lexer modes, or limits.

| Framework | Clean files | Clean bytes | Clean bytes, % |
| --- | ---: | ---: | ---: |
| Axum | 300/302 | 1,424,280 | 99.984 |
| Bash-it | 343/343 | 718,189 | 100.000 |
| Laravel | 3,167/3,168 | 18,350,018 | 99.999864 |
| NestJS | 1,873/2,062 | 4,378,102 | 75.555 |

The complete scan gains the Webpack and HMR main files, which contain 924 bytes in total.
It loses no previously clean file. NestJS clean-byte coverage reaches 75.555057%.
`artifacts/framework-core-syntax73-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax73-coverage.csv` independently checks every record. All Asast records agree.
Native TypeScript 5.9.3 accepts twenty fixture statements without parse diagnostics.
It confirms twelve malformed probes and eight valid unsupported probes. The fixture checks 150 node ranges.
The former ambient-variable rejection at line 31 of the ambient-class corpus becomes a missing-type probe.
Native parsing rejects that replacement. The former valid declaration remains a positive control in the new corpus.
Native checks also identify a trailing-comma probe as valid. A confirmed missing later type replaces it without changing the fixture budget.
The required exact grammar test and all 148 host language tests pass.
All ten qualification commands pass once, in order, without timeout.
Both profiles pass 255 unit/integration tests and one doctest.
The partitioned debug commands report thirty result groups. The release suite reports thirty-two groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax73-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
The runtime, shared compiler, other grammars, and limits remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Typed Array Arrows

Pass seventy-four adds one typed-arrow parameter production with a closed `candidate_array`, colon, and existing `type` subtree.
It supports identifier names, holes, trailing commas, and empty arrays in existing ordinary, async, and generic arrow routes.
The array retains all twelve identifier expression levels, tokens, wrappers, and named flags.
Existing typed-arrow and mixed-parameter routes permit first or later parameters and existing return annotations.
The change adds no general binding rule, rest binding, element default, whole-pattern default, or nested pattern.
It adds no symbol, token, lexer mode, or limit change.

The complete scan preserves all previously clean files. It gains no complete file.
NestJS remains at 1,873 clean files and 4,378,102 clean bytes, or 75.555057%.
The middleware module improves from 54 to 47 diagnostics. Its first diagnostic moves from byte 3,544 to byte 5,490.
The next failure is a two-array arrow head. This partial improvement is not a full-file or timing win.
`artifacts/framework-core-syntax74-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax74-coverage.csv` independently checks every record. All Asast records agree.
Native TypeScript 5.9.3 accepts twenty positive statements without parse diagnostics.
It confirms twelve malformed probes and eight valid unsupported probes. The fixture checks 150 node ranges.
Four former typed-array rejection probes become missing-type probes. Each replacement has one native parse diagnostic.
Their former valid forms remain unchanged positive controls in the new corpus.
The required exact grammar test and all 149 host language tests pass.
All ten qualification commands pass once, in order, without timeout.
Both profiles pass 256 unit/integration tests and one doctest.
The partitioned debug commands report thirty result groups. The release suite reports thirty-two groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax74-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
The runtime, shared compiler, other grammars, and limits remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Closed Arrow Lists

Pass seventy-five adds ordinary and async arrow routes with at least two closed destructured candidates.
Each candidate is an identifier/holes array or a nonempty shorthand object.
The first candidate keeps the existing complete `object_candidate_*` expression chain.
A new unnamed, nonempty `candidate_expression_list` retains that same chain for every later candidate.
Existing single-candidate, typed-array, and ordinary expression trees remain unchanged.
This route adds no bare-name parameter, typed candidate, default, rest binding, nested pattern, or trailing parameter comma.
It adds one nonterminal and four productions, with no terminal, lexer-mode, or limit change.

The complete scan preserves every previously clean file and gains no complete file.
NestJS remains at 1,873 clean files and 4,378,102 clean bytes, or 75.555057%.
The middleware module improves from 47 to nine diagnostics. Its first diagnostic moves from byte 5,490 to byte 9,733.
The next failure is a generic call. This partial improvement is not a full-file or timing win.
`artifacts/framework-core-syntax75-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax75-coverage.csv` independently checks every record. All Asast records agree.
Native TypeScript 5.9.3 accepts twenty positive statements without parse diagnostics.
It confirms twelve malformed probes and eight valid unsupported probes. The fixture checks 150 node ranges.
All earlier corpus probes remain unchanged.
The required exact grammar test and all 150 host language tests pass.
All ten qualification commands pass once, in order, without timeout.
Both profiles pass 257 unit/integration tests and one doctest.
The partitioned debug commands report thirty result groups. The release suite reports thirty-two groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax75-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
The runtime, shared compiler, other grammars, and limits remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Grouped Leading Unions

Pass seventy-six adds one production for a parenthesized leading union type.
It reuses `parenthesized_type`, `leading_union_type`, and the complete existing union subtree.
Single or multiple union members keep their complete types, tokens, wrappers, and named flags.
Existing type contexts retain intersections, suffixes, generic arguments, tuples, annotations, function types, and `satisfies` operands.
The change adds no symbol, terminal, lexer mode, or limit change.
Grouped single types, leading intersections, conditional checks, and direct grouped `as` targets remain unsupported.

The complete scan gains the 2,560-byte version-options interface and loses no previously clean file.
NestJS reaches 1,874 clean files and 4,380,662 clean bytes, or 75.599236%.
`artifacts/framework-core-syntax76-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax76-coverage.csv` independently checks every record. All Asast records agree.
Native TypeScript 5.9.3 accepts twenty positive statements without parse diagnostics.
It confirms twelve malformed probes and eight valid unsupported probes. The fixture checks 150 node ranges.
All earlier corpus probes remain unchanged.
The required exact grammar test and all 151 host language tests pass.
All ten qualification commands pass once, in order, without timeout.
Both profiles pass 258 unit/integration tests and one doctest.
The partitioned debug commands report thirty result groups. The release suite reports thirty-two groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax76-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
The runtime, shared compiler, other grammars, and limits remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Const Enums

Pass seventy-seven adds one declaration production for `const` followed by the existing `enum_declaration` subtree.
The existing export route accepts exported const enums without another production.
Member lists, initializer expressions, property names, quoted names, tokens, wrappers, and named flags remain unchanged.
Empty bodies and trailing member commas reuse the existing enum rules.
The change adds no symbol, terminal, lexer mode, or limit change. It adds no enum semantic checks.
Ambient const enums, computed members, and unsupported initializer syntax remain outside this route.

The complete scan gains all six microservice event files, which contain 4,218 bytes in total.
It loses no previously clean file. NestJS reaches 1,880 clean files and 4,384,880 clean bytes, or 75.672028%.
`artifacts/framework-core-syntax77-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax77-coverage.csv` independently checks every record. All Asast records agree.
Native TypeScript 5.9.3 accepts twenty positive statements without parse diagnostics.
It confirms twelve malformed probes and eight valid unsupported probes. The fixture checks 150 node ranges.
Native syntax-only parsing accepts computed enum names in the unsupported probes. This does not establish semantic validity.
All earlier corpus probes remain unchanged.
The required exact grammar test and all 152 host language tests pass.
All ten qualification commands pass once, in order, without timeout.
Both profiles pass 259 unit/integration tests and one doctest.
The partitioned debug commands report thirty result groups. The release suite reports thirty-two groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax77-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
The runtime, shared compiler, other grammars, and limits remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Call Signatures

Pass seventy-eight adds non-generic call signatures in interfaces and object types.
Two named nodes, `call_signature` and `final_call_signature`, remain under the existing property-signature wrappers.
Four productions reuse complete runtime-parameter and optional-return subtrees.
Semicolon signatures and final signatures retain empty, optional, rest, destructured, and trailing-comma parameter forms.
Return annotations can be omitted or use existing types, type predicates, and assertion predicates.
Named methods and function types retain their existing productions and trees.
Generic call signatures, comma-terminated signatures, construct signatures, and bodies remain unsupported.
The change adds no terminal, lexer mode, or limit change.

The complete scan gains four callable interface files, which contain 5,350 bytes in total.
It loses no previously clean file. NestJS reaches 1,884 clean files and 4,390,230 clean bytes, or 75.764356%.
`artifacts/framework-core-syntax78-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax78-coverage.csv` independently checks every record. All Asast records agree.
Native TypeScript 5.9.3 accepts twenty positive statements without parse diagnostics.
It confirms twelve malformed probes and eight valid unsupported probes. The fixture checks 150 node ranges.
All earlier corpus probes remain unchanged.
The required exact grammar test and all 153 host language tests pass.
All ten qualification commands pass once, in order, without timeout.
Both profiles pass 260 unit/integration tests and one doctest.
The partitioned debug commands report thirty result groups. The release suite reports thirty-two groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax78-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
The runtime, shared compiler, other grammars, and limits remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Construct Signatures

Pass seventy-nine adds non-generic construct signatures in interfaces and object types.
Two named nodes, `construct_signature` and `final_construct_signature`, remain under the existing property-signature wrappers.
Four productions reuse complete runtime-parameter and optional-return subtrees after the `new` token.
Semicolon and final forms retain empty, optional, rest, destructured, and trailing-comma parameter forms.
Native syntax-only parsing also permits omitted returns, type predicates, and assertion predicates. This does not establish semantic validity.
Existing constructor-function types and class constructors keep their productions and trees.
Generic construct signatures, comma terminators, and signature bodies remain unsupported.
The change adds no terminal, lexer mode, or limit change.

The complete scan gains the 79-byte `Type<T>` interface and loses no previously clean file.
NestJS reaches 1,885 clean files and 4,390,309 clean bytes, or 75.765719%.
`artifacts/framework-core-syntax79-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax79-coverage.csv` independently checks every record. All Asast records agree.
Native TypeScript 5.9.3 accepts twenty positive statements without parse diagnostics.
It confirms twelve malformed probes and eight valid unsupported probes. The fixture checks 150 node ranges.
Two former construct-signature rejections in the call-signature corpus become missing-return-type probes.
Each replacement has one native diagnostic. Both former valid forms remain positive controls in the new corpus.
One node check uses `type_postfix` for `void` inside a union, matching the existing tree without changing the fixture budget.
The required exact grammar test and all 154 host language tests pass.
All ten qualification commands pass once, in order, without timeout.
Both profiles pass 261 unit/integration tests and one doctest.
The partitioned debug commands report thirty result groups. The release suite reports thirty-two groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax79-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
The runtime, shared compiler, other grammars, and limits remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Template Literal Types

Pass eighty adds complete template literal types through three named nodes and eight productions.
`template_literal_type` retains both quotes and a recursive `template_type_parts` tree.
Each `template_type_substitution` retains the full existing `type` subtree between `${` and `}`.
Substitutions support existing unions, intersections, tuples, arrays, generics, objects, functions, conditionals, and nested template types.
The change reuses all template tokens and modes. Value-template productions and expression substitutions remain unchanged.
Readonly prefixes, unique-symbol prefixes, import types, generic constructors, and grouped constructors remain unsupported.

The complete scan gains both configurable-module interface targets and 3,077 clean bytes.
It loses no previously clean file. NestJS reaches 1,887 clean files and 4,393,386 clean bytes, or 75.818821%.
`artifacts/framework-core-syntax80-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax80-coverage.csv` independently checks every record. All Asast records agree.
Native TypeScript 5.9.3 accepts twenty positive statements without parse diagnostics.
It confirms twelve malformed probes and eight valid unsupported probes. The fixture checks 150 node ranges.
The node fixture uses `arguments` with `()` for the unchanged empty call production.
The first host run finds one incorrect rejection: `${this}` already parses through the existing type route.
A native-valid import type query replaces that rejection. A separate positive host regression retains `${this}` coverage.
The fixed fixture counts remain unchanged. No grammar correction is needed.
The required exact grammar test and all 155 host language tests pass.
All ten qualification commands pass once, in order, without timeout.
Both profiles pass 262 unit/integration tests and one doctest.
The partitioned debug commands report thirty result groups. The release suite reports thirty-two groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax80-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
The runtime, shared compiler, other grammars, and limits remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Generic Call Signatures

Pass eighty-one adds generic call signatures in interfaces and object types through two productions.
The existing `call_signature` and `final_call_signature` nodes retain generic parameters, runtime parameters, and optional return subtrees.
Generic parameters keep constraints, defaults, and one trailing comma.
Existing parameter, predicate, assertion, and return-type trees remain complete.
The change adds no symbol, token, mode, or limit. Generic construct signatures and plain generic expression calls remain unsupported.

The complete scan gains both event-pattern and message-pattern decorator files and 9,836 clean bytes.
It loses no previously clean file. NestJS reaches 1,889 clean files and 4,403,222 clean bytes, or 75.988565%.
`artifacts/framework-core-syntax81-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax81-coverage.csv` independently checks every record. All Asast records agree.
Native TypeScript 5.9.3 accepts twenty positive statements without parse diagnostics.
It confirms twelve malformed probes and eight valid unsupported probes. The fixture checks 150 node ranges.
Four former generic call-signature rejections become missing-return-type probes. Each replacement has one native diagnostic.
All four exact former source forms remain positive controls in the new corpus.
The required exact grammar test and all 156 host language tests pass.
All ten qualification commands pass once, in order, without timeout.
Both profiles pass 263 unit/integration tests and one doctest.
The partitioned debug commands report thirty result groups. The release suite reports thirty-two groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax81-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
The runtime, shared compiler, other grammars, and limits remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Typed Object Arrows

The first pass eighty-two trial adds a shorthand object alternative to the shared typed-arrow parameter node.
Its exact grammar test reports a comma conflict at state 7258, with reductions -134 and -959.
The earlier prefix can select an existing binding property or a shorthand property before the closing brace and type colon.
The trial and its host loader are removed. All thirteen accepted pass-eighty-one source hashes match after restoration.
The required restoration grammar test passes. No trial corpus or old rejection probe changes remain.

Pass eighty-two-b uses a separate named `typed_object_arrow_parameter` and two productions.
The helper retains the complete existing `candidate_object`, type, and token trees.
The arrow retains parentheses, optional return annotation, arrow token, and complete expression or block body.
This ordinary single-parameter route does not enter either shared parameter-list node.
It permits nonempty shorthand keys and one trailing comma inside the object, but not after the parameter.
Async, generic, multiple-parameter, later-parameter, default, empty-object, renamed-property, and rest-object forms remain unsupported.
The change adds no token, mode, or limit.

The complete scan gains three files and 10,836 clean bytes, with no previously clean file lost.
The gains are `client-proxy.ts` at 8,052 bytes, `kafka-concurrent.controller.ts` at 1,667 bytes, and `help-repl-fn.ts` at 1,117 bytes.
NestJS reaches 1,892 clean files and 4,414,058 clean bytes, or 76.175567%.
`artifacts/framework-core-syntax82b-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax82b-coverage.csv` independently checks every record. All Asast records agree.
Native TypeScript 5.9.3 accepts twenty positive statements without parse diagnostics.
It confirms twelve malformed probes and eight valid unsupported probes. The fixture checks 150 unique node ranges.
Two former ordinary typed-object rejections become missing-parameter-type probes. Each replacement has one native diagnostic.
Both exact former source forms remain positive controls. Async, generic, and later typed-object probes remain unchanged.
The required exact grammar test and all 157 host language tests pass.
All ten qualification commands pass once, in order, without timeout.
Both profiles pass 264 unit/integration tests and one doctest.
The partitioned debug commands report thirty result groups. The release suite reports thirty-two groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax82b-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
The runtime, shared compiler, other grammars, and limits remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Static Type Properties

Pass eighty-three adds one required `static: type;` property production in interfaces and object types.
The existing named `property_signature` retains the keyword, colon, complete type subtree, and semicolon.
The change adds no symbol, token, mode, or limit. It does not change general identifier routes.
Final, optional, comma-terminated, readonly, method, and generic-method static members remain unsupported.
Existing value-object and class static members keep their trees.

The complete scan gains the 1,105-byte `packages/core/inspector/interfaces/node.interface.ts` file and loses no previously clean file.
NestJS reaches 1,893 clean files and 4,415,163 clean bytes, or 76.194637%.
`artifacts/framework-core-syntax83-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax83-coverage.csv` independently checks every record. All Asast records agree.
Native TypeScript 5.9.3 accepts twenty positive statements without parse diagnostics.
It confirms twelve malformed probes and eight valid unsupported probes. The fixture checks 150 unique node ranges.
One repeated node check becomes a complete qualified-array type check without changing the fixture count.
Two former static type-property rejections become missing-type probes. Each replacement has one native diagnostic.
Both exact former source forms remain positive controls in the new corpus.
The required exact grammar test and all 158 host language tests pass.
All ten qualification commands pass once, in order, without timeout.
Both profiles pass 265 unit/integration tests and one doctest.
The partitioned debug commands report thirty result groups. The release suite reports thirty-two groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax83-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
The runtime, shared compiler, other grammars, and limits remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Decorated Declare Fields

Pass eighty-four adds one decorated `declare` typed identifier field production.
The existing `class_member` retains decorators, `declare`, member modifiers, the identifier, colon, full type subtree, and semicolon.
The route works in class declarations, class expressions, and ambient classes through the existing class tree.
The change adds no symbol, token, mode, or limit. It does not change ordinary decorated or undecorated declared fields.
Initializers, optional or definite markers, computed or contextual names, quoted names, untyped fields, and missing semicolons remain unsupported on this route.

The complete scan gains the 333-byte GraphQL `create-cat.dto.ts` fixture and loses no previously clean file.
NestJS reaches 1,894 clean files and 4,415,496 clean bytes, or 76.200384%.
`artifacts/framework-core-syntax84-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax84-coverage.csv` independently checks every record. All Asast records agree.
Native TypeScript 5.9.3 accepts twenty positive statements without parse diagnostics.
It confirms twelve malformed probes and eight valid unsupported probes. The fixture checks 150 unique node ranges.
Native parsing treats `declare` immediately before a colon as a property name, not a modifier with a missing name.
That malformed candidate becomes a missing-type probe with one native diagnostic. The fixed fixture counts remain unchanged.
No old rejection probe changes are needed.
The required exact grammar test and all 159 host language tests pass.
All ten qualification commands pass once, in order, without timeout.
Both profiles pass 266 unit/integration tests and one doctest.
The partitioned debug commands report thirty result groups. The release suite reports thirty-two groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax84-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
The runtime, shared compiler, other grammars, and limits remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Async Catch Methods

Pass eighty-five adds one non-generic async `catch` class-method production with a body.
The existing `class_member` retains modifiers, `async`, `catch`, runtime parameters, optional return annotation, and statement block.
The keyword `catch` remains a direct terminal. Existing parameter, type, predicate, assertion, and body subtrees remain complete.
The change adds no symbol, token, mode, or limit.
Decorated, generic, and bodyless async `catch` methods remain unsupported. Async `try` and `finally` methods remain unsupported.
Existing non-async `catch`, async identifier, and object-method trees remain unchanged.

The complete scan gains the 13,519-byte SSE controller and loses no previously clean file.
NestJS reaches 1,895 clean files and 4,429,015 clean bytes, or 76.433688%.
`artifacts/framework-core-syntax85-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax85-coverage.csv` independently checks every record. All Asast records agree.
Native TypeScript 5.9.3 accepts twenty positive statements without parse diagnostics.
It confirms twelve malformed probes and eight valid unsupported probes. The fixture checks 150 unique node ranges.
The fixture retains bodyless, generic, and decorated async methods as native-valid unsupported controls.
No old rejection probe changes are needed.
The required exact grammar test and all 160 host language tests pass.
All ten qualification commands pass once, in order, without timeout.
Both profiles pass 267 unit/integration tests and one doctest.
The partitioned debug commands report thirty result groups. The release suite reports thirty-two groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax85-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
The runtime, shared compiler, other grammars, and limits remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Decorated Object Parameters

Pass eighty-six adds one decorated object-binding runtime-parameter production.
The existing `runtime_parameter` retains complete decorators, object binding, optional type, and optional initializer trees.
Nested bindings, defaults, rest properties, full types, unnamed wrappers, tokens, and named flags remain complete.
The change adds no symbol, token, helper, lexer mode, or limit.
Parameter modifiers before the object binding remain unsupported. Decorated array and rest-object parameters remain unsupported.
Existing decorated identifier parameters and undecorated object bindings remain unchanged.

The complete scan gains the 692-byte RequestLogger service and loses no previously clean file.
NestJS reaches 1,896 clean files and 4,429,707 clean bytes, or 76.445630%.
`artifacts/framework-core-syntax86-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax86-coverage.csv` independently checks every record. All Asast records agree.
Native TypeScript 5.9.3 accepts twenty positive statements without parse diagnostics.
It confirms twelve malformed probes and eight valid unsupported probes. The fixture checks 150 unique node ranges.
No old rejection probe changes are needed.
The required exact grammar test and all 161 host language tests pass.
All ten qualification commands pass once, in order, without timeout.
Both profiles pass 268 unit/integration tests and one doctest.
The partitioned debug commands report thirty result groups. The release suite reports thirty-two groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax86-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
The runtime, shared compiler, other grammars, and limits remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Conditional Type Assertions

Pass eighty-seven-b adds the named `conditional_type_assertion` and two productions.
Its checked type reuses the complete existing `assertion_intersection`. Its match reuses the existing `union_type`.
Both result branches retain full `type` trees, including nested conditional types.
Existing assertion and comparison wrappers, tokens, and named flags remain complete.
Union, leading-union, and grouped checked types remain unsupported on this route.
The TypeScript-local state budget increases from 40,960 to 49,152 after a confirmed state-limit failure.
Other budgets, lexer modes, the runtime, the shared compiler, and other grammars remain unchanged.

A direct `assertion_target -> conditional_type` trial failed at `[` with duplicate literal-type reductions.
The trial was removed. All thirteen pass-eighty-six source hashes matched, and the restore passed its required exact grammar test.
The accepted route shares the existing assertion prefix until `extends` selects the new syntax.
The complete scan gains the 680-byte dependency decorator and loses no previously clean file.
NestJS reaches 1,897 clean files and 4,430,387 clean bytes, or 76.457365%.
`artifacts/framework-core-syntax87b-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax87b-coverage.csv` independently checks every record. All Asast records agree.
Native TypeScript 5.9.3 accepts twenty positive statements without parse diagnostics.
It confirms twelve malformed probes and eight valid unsupported probes. The fixture checks 150 unique node ranges.
No old rejection probe changes are needed.
The required exact grammar test and all 162 host language tests pass.
All ten qualification commands pass once, in order, without timeout.
Both profiles pass 269 unit/integration tests and one doctest.
The partitioned debug commands report thirty result groups. The release suite reports thirty-two groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax87b-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Trailing Readonly Unions

Pass eighty-eight adds readonly types only after an existing full-type union member and `|`.
The named `readonly_type` owns `readonly` and the complete `type_postfix` operand, including every array and index suffix.
The unnamed `readonly_intersection_type` retains the one-member intersection level. Surrounding union trees remain complete.
Later ordinary and readonly union members remain available. Intersections after a readonly member remain unsupported.
General readonly prefixes, first-member readonly types, grouped readonly unions, and readonly assertion targets remain unsupported.
Existing readonly parameters, class fields, and properties remain unchanged.
This route adds two helpers and three productions. It adds no token or lexer mode.
The TypeScript-local state budget increases from 49,152 to 57,344 after a confirmed state-limit failure.
Other budgets, grammars, the runtime, and the shared compiler remain unchanged.

The complete scan gains the 4,855-byte security-options interface and loses no previously clean file.
NestJS reaches 1,898 clean files and 4,435,242 clean bytes, or 76.541150%.
`artifacts/framework-core-syntax88-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax88-coverage.csv` independently checks every record. All Asast records agree.
Native TypeScript 5.9.3 accepts twenty positive statements without parse diagnostics.
It confirms twelve malformed probes and eight valid unsupported probes. The fixture checks 150 unique node ranges.
No old rejection probe changes are needed.
The required exact grammar test and all 163 host language tests pass.
All ten qualification commands pass once, in order, without timeout.
Both profiles pass 270 unit/integration tests and one doctest.
The partitioned debug commands report thirty result groups. The release suite reports thirty-two groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax88-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Readonly Type Annotations

Pass eighty-nine adds one `optional_type -> : readonly_type` production.
The existing annotation retains its colon and complete readonly postfix operand without an extra `type` wrapper.
Variable bindings, runtime parameters, identifier-based function-type parameters, and existing property and accessor routes reuse this annotation.
Required class fields, final interface properties, typed arrow heads, and function returns still require a full `type`.
General readonly aliases, readonly-first unions, intersection continuations, and readonly assertion targets remain unsupported.
The change adds no symbol, token, helper, lexer mode, or budget.
The runtime, shared compiler, other grammars, and all budgets remain unchanged.

The complete scan gains the 18,047-byte Standard Schema validation test and loses no previously clean file.
NestJS reaches 1,899 clean files and 4,453,289 clean bytes, or 76.852596%.
`artifacts/framework-core-syntax89-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax89-coverage.csv` independently checks every record. All Asast records agree.
Native TypeScript 5.9.3 accepts twenty positive statements without parse diagnostics.
It confirms twelve malformed probes and eight valid unsupported probes. The fixture checks 150 unique node ranges.
The first positive retains the old readonly-variable rejection probe exactly.
That old probe now checks a missing readonly operand, which native TypeScript rejects with one parse diagnostic.
No other old rejection probe changes are needed.
The required exact grammar test and all 164 host language tests pass.
All ten qualification commands pass once, in order, without timeout.
Both profiles pass 271 unit/integration tests and one doctest.
The partitioned debug commands report thirty result groups. The release suite reports thirty-two groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax89-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Statement Sequence Expressions

Pass ninety-b adds bounded parenthesized comma sequences through the existing statement-primary route only.
The named `sequence_expression` retains complete operand trees and left-associated comma nodes.
The named `parenthesized_sequence_expression` owns the outer parentheses. The first operand must use the existing nonbare assignment route.
Bare-first and closed-candidate-first sequences remain unsupported without existing grouping that makes the first operand nonbare.
Normal initializer, return, argument, array-value, and nested grouping routes do not gain a sequence entry.
The route adds two named helpers and four productions. Tokens, modes, budgets, and existing trees remain unchanged.

The broader pass-ninety trial added normal, array-value, and nonbare primary entries too.
Six apparent framework gains were plain generic calls misparsed as comparisons with comma-sequence operands.
Those gains were rejected. The three extra primary entries were removed before fixture work.
The accepted statement-only route rejects all six files again and retains only the genuine pipe-test gain.
The complete scan gains the 4,354-byte PipesConsumer test and loses no previously clean file.
NestJS reaches 1,900 clean files and 4,457,643 clean bytes, or 76.927735%.
`artifacts/framework-core-syntax90b-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax90b-coverage.csv` independently checks every record. All Asast records agree.
Native TypeScript 5.9.3 accepts twenty positive statements without parse diagnostics.
It confirms twelve malformed probes and eight valid unsupported probes. The fixture checks 150 unique node ranges.
Three unsupported probes guard plain generic calls against the rejected comparison interpretation.
No old rejection probe changes are needed.
The required exact grammar test and all 165 host language tests pass.
All ten qualification commands pass once, in order, without timeout.
Both profiles pass 272 unit/integration tests and one doctest.
The partitioned debug commands report thirty result groups. The release suite reports thirty-two groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax90b-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
The runtime, shared compiler, and other grammars remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Bounded Bitwise OR

Pass ninety-one adds named `bitwise_or_expression` and `statement_bitwise_or_expression` nodes with complete relational operands.
Repeated OR operators associate to the left. Logical AND accepts OR operands on both sides with native precedence.
Existing parenthesized and array-value expression routes retain the complete new operator tree.
Expressions without bitwise OR gain no wrapper. Existing `as` and `satisfies` type unions remain unchanged.
Ungrouped equality, assertion, and nullish mixtures remain unsupported on the new route. Existing parentheses can separate those expressions.
Bitwise AND, XOR, shifts, and power remain unsupported.
This route adds two named helpers and twelve productions. It reuses the existing `|` token and lexer modes.
Confirmed limit failures require TypeScript-local budgets of 65,536 states, 24,000,000 items, and 33,554,432 table entries.
The runtime, shared compiler, and other grammars remain unchanged.

The complete scan gains the 574-byte deterministic UUID registry and loses no previously clean file.
NestJS reaches 1,901 clean files and 4,458,217 clean bytes, or 76.937641%.
`artifacts/framework-core-syntax91-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax91-coverage.csv` independently checks every record. All Asast records agree.
Native TypeScript 5.9.3 accepts twenty positive statements without parse diagnostics.
It confirms twelve malformed probes and eight valid unsupported probes. The fixture checks 150 unique node ranges.
The fixture retains old assertion-union and satisfies-union trees as positive controls.
No old rejection probe changes are needed.
The required exact grammar test and all 166 host language tests pass.
All ten qualification commands pass once, in order, without timeout.
Both profiles pass 273 unit/integration tests and one doctest.
The partitioned debug commands report thirty result groups. The release suite reports thirty-two groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax91-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Numeric Object Keys

Pass ninety-two adds one numeric value-property production through the existing named `nonshorthand_property` node.
It retains the named `number` token, colon, full `expression` subtree, and existing object wrappers.
No symbol, helper, token, lexer mode, compiler budget, or runtime changes are needed.
Numeric type properties, binding properties, class fields, methods, and accessor names remain unsupported.

The complete scan gains three files and 8,009 bytes without losing a previously clean file.
The gains are the UUID pipe, custom parameter metadata test, and multipart append-field test.
NestJS reaches 1,904 clean files and 4,466,226 clean bytes, or 77.075856%.
`artifacts/framework-core-syntax92-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax92-coverage.csv` independently checks every record. All Asast records agree.
A trusted parse-only helper checks all ten numeric properties across the three gained files.
It verifies complete child trees, exact ranges, and named flags. Native TypeScript 5.9.3 accepts all three files.
The new fixture has twenty positive statements and 150 unique node-text checks.
Native TypeScript confirms twelve malformed probes and eight valid unsupported probes.
One fixture check required the existing `unmatched_if_statement` name for an if without else.
The correction changes no grammar rule or fixture budget. No old rejection probe changes are needed.
The required exact grammar test and all 167 host language tests pass.
All ten qualification commands pass once, in order, without timeout.
Both profiles pass 274 unit/integration tests and one doctest.
The partitioned debug commands report thirty result groups. The release suite reports thirty-two groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax92-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Type-Only Export Lists

Pass ninety-three adds four alternatives for nonempty type-only export lists.
They reuse the complete existing export nodes, identifier wrappers, tokens, and named flags.
Aliases, multiple names, one trailing comma, and optional `from` string sources retain full production trees.
No symbol, helper, token, lexer mode, compiler budget, or runtime changes are needed.
Empty lists, type-star exports, namespace exports, default names, string names, and export assignments remain unsupported.
Nested inline type specifiers follow native syntax-only acceptance. Neither parser check establishes semantic validity.

The complete scan gains the 2,452-byte internal module and loses no previously clean file.
NestJS reaches 1,905 clean files and 4,468,678 clean bytes, or 77.118172%.
`artifacts/framework-core-syntax93-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax93-coverage.csv` independently checks every record. All Asast records agree.
A trusted parse-only helper checks all fifteen type-only exports in the gained file.
It verifies complete child trees, exact ranges, and named flags. Native TypeScript 5.9.3 accepts the file.
The fixture has twenty positive statements and 150 unique node-text checks.
Native TypeScript confirms twelve malformed probes and eight valid unsupported probes.
Three old valid rejection forms become supported. Their exact text appears as the first three positive statements.
Only those old rejection lines change to malformed syntax. Each replacement has one native parse diagnostic.
The required exact grammar test and all 168 host language tests pass.
All ten qualification commands pass once, in order, without timeout.
Both profiles pass 275 unit/integration tests and one doctest.
The partitioned debug commands report thirty result groups. The release suite reports thirty-two groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax93-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Ambient Type Aliases

Pass ninety-four adds one ambient type-alias production through `declaration -> declare type_alias_declaration`.
Plain and exported `declare type` declarations reuse the complete existing alias tree, generic parameters, constraints, defaults, trailing generic commas, full `type` subtrees, tokens, and named flags.
No symbol, helper, token, lexer mode, compiler budget, or runtime changes are needed.
Ambient interfaces, ambient functions, ambient enums, ambient const enums, and namespaces remain unsupported.
The grammar does not check ambient or type-alias semantics.

The complete scan gains the 4,360-byte MQTT options interface and loses no previously clean file.
NestJS reaches 1,906 clean files and 4,473,038 clean bytes, or 77.193414%.
`artifacts/framework-core-syntax94-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax94-coverage.csv` independently checks every record. All Asast records agree.
A trusted parse-only helper checks the exported ambient alias in the gained file.
It verifies complete child trees, exact ranges, and named flags. Native TypeScript 5.9.3 accepts the file.
The fixture has twenty positive statements and 150 unique node-text checks.
Native TypeScript confirms twelve malformed probes and eight valid unsupported probes.
No old rejection probe changes are needed.
The required exact grammar test and all 169 host language tests pass.
All ten qualification commands pass once, in order, without timeout.
Both profiles pass 276 unit/integration tests and one doctest.
The partitioned debug commands report thirty result groups. The release suite reports thirty-two groups.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax94-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains too narrow for representative timing.

## Parenthesized Assertion Arrays And Compiler Optimization

Pass ninety-five adds five TypeScript productions (`type_assertion -> parenthesized_type [ ]`, `type_assertion -> parenthesized_type [ type ]`, `parenthesized_type -> ( keyof typeof_type_query )`, `typed_arrow_parameters -> parenthesized_identifier_expression ? , untyped_arrow_tail`, and `nonshorthand_property -> new : expression`) without adding any symbols, tokens, or lexer modes.
In addition, `crates/grammar` replaces `BTreeSet` LR(1) item closures and NFA epsilon closures with precomputed `u64` bitset propagation and `HashMap` state deduplication (preserving 100% identical state numbering and tables), and `crates/asast` caches built-in static `Language` table validation via `OnceLock` and row-chunked action validation.
Debug grammar compilation tests accelerate by 6.3x overall (454.21s to 71.95s) and debug `languages` integration tests accelerate by 19.5x (965.72s to 49.12s).

The complete scan gains six NestJS files (`packages/common/decorators/http/create-route-param-metadata.decorator.ts`, `packages/microservices/utils/param.utils.ts`, `packages/platform-fastify/test/multipart/multipart/multipart.utils.spec.ts`, `packages/websockets/utils/param.utils.ts`, `sample/06-mongoose/src/cats/cats.service.spec.ts`, and `sample/06-mongoose/src/cats/cats.service.ts`, totaling 18,497 bytes) and loses no previously clean file.
NestJS reaches 1,912 clean files and 4,491,535 clean bytes, or 77.512626%.
`artifacts/framework-core-syntax95-coverage.csv` checks complete arrays and metadata for all 5,875 files.
`artifacts/framework-reference-syntax95-coverage.csv` independently checks every record. All Asast records agree.
`artifacts/syntax95-gained-trees.rs` and native TypeScript 5.9.3 accept all six gained files and the twenty-statement fixture (`corpus/parenthesized-assertion-arrays.ts`).
The fixture has twenty positive statements and 150 unique node-text checks, and native TypeScript confirms twelve malformed probes and eight valid unsupported probes in `corpus/parenthesized-assertion-arrays.invalid.txt`.
The required exact grammar test and all 170 host language tests pass.
All ten qualification commands pass once, in order, without timeout.
Both profiles pass 277 unit/integration tests and one doctest.
Formatting, both strict Clippy checks, and the benchmark release build pass.
All thirteen hashes match `artifacts/syntax95-source-sha256.txt`. Both frozen baseline hashes remain unchanged.
Bash, PHP, and Rust retain their verified results. TypeScript coverage remains a bounded subset.

## Qualified Recovery Results

The timing results below use the third-pass grammar tables.
Later syntax passes change grammar coverage but do not replace those timing measurements.

The final results include three bounded syntax passes on the full pinned corpora above.
Each timing run used nine alternating-order samples on an Apple M5 Pro.
No other agent builds or tests ran during the timing commands.
The run compared every initialized node, token, and metadata field on all 5,875 files.
All outputs matched. No file had a capacity failure, read failure, or invalid UTF-8.

Assembly SHA-256: `5991d681ffa309c3d3d3add1909e7c37a0785ec7aaaa4d17fb7b797eff281187`.
Raw results: `artifacts/framework-core-syntax3.csv` and `artifacts/framework-reference-syntax3.csv`.
Earlier results remain in `framework-core-final.csv`, `framework-core-qualified.csv`,
`framework-core-qualified-bash.csv`, and the corresponding reference CSVs.

### Complete Core Batches

These medians include syntax recovery on every source file. Values are microseconds per repository batch.
The old and new runtimes use the same final grammar tables within each run.
The speedup isolates shared recovery work, not grammar coverage.

| Framework | Old median, us | New median, us | Old/new | New sample range, us |
| --- | ---: | ---: | ---: | ---: |
| Axum | 43,176.583 | 21,443.736 | 2.013x | 20,791.972-21,690.972 |
| Bash-it | 9,593.545 | 4,733.564 | 2.027x | 4,627.321-4,905.865 |
| Laravel | 1,060,769.916 | 453,810.833 | 2.337x | 451,931.000-468,742.750 |
| NestJS | 341,661.166 | 110,088.291 | 3.104x | 103,413.125-116,920.917 |

These are local medians, not portable latency guarantees.
Clean-source old/new ratios were 1.011x for Axum, 0.997x for Bash-it,
1.005x for Laravel, and 1.010x for NestJS. Sample ranges overlap.
The recovery changes do not establish an across-the-board clean-source speedup.

### Coverage And Reference

The shared clean subsets are still small. They do not represent complete framework support.
Percentages use source bytes, including comments and whitespace.

| Framework | Asast clean files | Asast clean bytes | Clean bytes, % | Tree-sitter clean files | Tree-sitter clean bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| Axum | 29/302 | 10,806 | 0.759 | 302/302 | 1,424,512 |
| Bash-it | 90/343 | 55,522 | 7.731 | 338/343 | 692,225 |
| Laravel | 989/3,168 | 1,074,732 | 5.857 | 3,167/3,168 | 18,350,018 |
| NestJS | 301/2,062 | 92,054 | 1.589 | 2,060/2,062 | 5,779,463 |

All Asast clean files were also clean in Tree-sitter during this run.
Only those shared files enter the full-API timing below.

| Framework | Shared files | Shared bytes | Asast median, us | Tree-sitter median, us | Tree-sitter/Asast |
| --- | ---: | ---: | ---: | ---: | ---: |
| Axum | 29 | 10,806 | 43.234 | 436.947 | 10.107x |
| Bash-it | 90 | 55,522 | 200.571 | 1,651.465 | 8.234x |
| Laravel | 989 | 1,074,732 | 4,625.562 | 38,395.291 | 8.301x |
| NestJS | 301 | 92,054 | 414.824 | 3,330.425 | 8.029x |

These are supported-subset results, not full-framework wins.
Diagnostic counts can increase after grammar changes because globally reserved keywords change recovery.
Do not compare error totals across different grammar revisions as a runtime optimization result.

### Qualification

Debug and release each passed 84 unit/integration tests and one doctest.
Logs: `artifacts/qualification3-debug.log` and `artifacts/qualification3-release.log`.
Both strict Clippy checks, formatting, and both benchmark release builds passed.
Both assembly files cross-assembled for AArch64 Linux. Linux runtime execution remains unverified.
An independent review found no confirmed material defects in the bounded recovery changes.
Custom nullable-sibling baseline parity remains a test gap.

The PHP framework fixture passed `php -n -l`.
The Rust framework fixture passed `rustfmt` syntax parsing, not type checking.
The TypeScript framework fixture passed the pinned TypeScript 5.9.3 syntax parser.
The host parser accepted all four framework fixtures with connected-tree checks.
The 1,000-command Bash corpus passed native syntax checks in both workspace test profiles.
The tool policy blocked the standalone `bash -n` framework-fixture check before execution.
That native fixture check remains unverified; the rejection was not a Bash syntax error.

### Current Remaining Scope

Rust supports bounded generic declarations, where clauses, traits, and associated-type declarations.
It still lacks most patterns, closure forms, higher-ranked bounds, and complete trait implementations.
Its macro support builds balanced token groups; it does not expand or validate macro bodies.
Bash supports structured word parts, nested parameters, and command or process substitutions with full command subtrees.
It supports structured arithmetic expansions and commands. Here-documents, backtick substitutions, and regex test operands remain unsupported.
Clean Bash parsing is not complete syntax validation.
PHP supports casts, error suppression, throw expressions, trait adaptations, qualified constructors, and structured heredocs.
It still lacks full quoted-string interpolation, yield expressions, and mixed HTML/PHP templates.
TypeScript supports conditional expressions, callbacks, enums, overloads, try statements, and bounded type assertions.
It supports nested template interpolation, destructured runtime parameters, and class accessors.
Destructured arrow parameters and automatic semicolon insertion remain unsupported.

The unchanged Laravel password-reset provider and NestJS cookies module both parse without diagnostics.
The fourth-pass features did not remove any previously clean files from the full corpora.

These limits affect most framework files. A complete-framework external-parser win remains unachieved.
The verified result is a shared recovery improvement with larger supported syntax subsets.
