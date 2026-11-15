# Dataset Qualification

The C-only follow-ups below were measured on macOS AArch64 on 2026-11-05.
Historical all-language parser results retain their 2026-10-31 measurement.
Historical native app results retain their 2026-10-30 qualification.
These results describe the dataset, not complete language conformance.

## Complete C Projects: 2026-11-05

Debug and release builds now parse every selected C project file without diagnostics.
This result includes the files rejected by the pinned Tree-sitter C grammar.

| Input Set | Clean Files / Selected Files | Clean Bytes / Selected Bytes | Runtime Failures |
| --- | ---: | ---: | ---: |
| Complete project C files and headers | 269 / 269 | 3,158,614 / 3,158,614 | 0 |
| Complete official C corpus | 85 / 85 | 12,829 / 12,829 | 0 |

Strict validation confirms every original path, byte count, and reference-parser identity.
All debug and release per-file fields match, including native node counts.
Every previously clean input remains clean.
No manifest was shortened and no selected source was changed.

All 49 C coverage tests pass in both builds, with no ignored tests.
The tracked inventory test checks all 269 original sources before making any edit.
It checks complete nodes and spans, source preservation, image-loaded node equality, and reparse equality with a fresh parse.
Full-source regressions and malformed controls remain enabled.
The C grammar retains both conditional branches and their actual tokens, declarations, operands, and statement bodies.
It also retains unresolved syntax without inventing types, aliases, or arguments.
No preprocessing, source rewriting, fallback parser, opaque body, or spelling-based type classification was added.
The shared native runtime, ABI, compiler, and other grammars remain unchanged by these C changes.

The independent C Test Suite now accepts 202/220 files and 95,298/99,776 bytes.
All 201 previously clean files remain clean.
The newly accepted pointer-returning function-pointer typedef also passes Clang C11 syntax checking.
The remaining 18 syntax failures stay visible, with zero runtime failures.
The original source and tracked baseline remain unchanged.

Fresh debug and release grammar factories pass.
Format checks and all-target Clippy checks for `asast` and `asast-c` pass.
Source verification preserves all 24 pinned project trees and every C source inventory record.
The canonical corpus verifier confirms stored source hashes and exact generated input bytes.
The two result documents have updated manifest records; every other manifest record remains unchanged.

Complete reports use `artifacts/c-project-all-final-debug-reference.tsv`, `artifacts/c-project-all-final-debug-upstream.tsv`,
`artifacts/c-project-all-final-release-reference.tsv`, and `artifacts/c-project-all-final-release-upstream.tsv`.
Strict totals and reference checks are recorded in `artifacts/c-project-all-final-validation.log`.
The C Test Suite report is `artifacts/c-project-all-final-c-testsuite.tsv`.
Test, factory, format, Clippy, and integrity logs use the prefix `artifacts/c-project-all-final-`.
Published source and metadata fingerprints are recorded in `artifacts/c-project-all-final-published.sha256`.
The earlier frozen fingerprints and reports remain available.

These syntax results do not prove full C conformance, resolved build semantics, call targets, reachability, or vulnerabilities.
No new all-language parser result is inferred from these C-only checks.
Remote CI and Linux qualification were not run in this session.

## Historical C Parity: 2026-11-05

Both complete C manifests pass `--require-parity` in debug and release builds.
A positive gap is an input that Tree-sitter accepts without diagnostics but ASAST rejects.
The selected paths and source bytes remain unchanged.

| Input Set | Selected Files | Selected Bytes | ASAST Clean Files / Bytes | Tree-Sitter Clean Files / Bytes | Positive Gaps |
| --- | ---: | ---: | ---: | ---: | ---: |
| Complete project C files and headers | 269 | 3,158,614 | 165 / 758,650 | 138 / 498,922 | 0 |
| Complete official C corpus | 85 | 12,829 | 85 / 12,829 | 85 / 12,829 | 0 |

Both reports have zero runtime, read, encoding, or unsupported-input failures.
All previously clean inputs remain clean.
ASAST still rejects 104 project files containing 2,399,964 bytes.
The independent C Test Suite accepts 201/220 files and 95,085/99,776 bytes.
It retains 19 syntax failures, with no runtime failures or previously clean file losses.
Its source and original 194-file, 75,505-byte clean baseline remain unchanged.

All 33 C coverage tests pass.
Full-source tests check complete named and unnamed nodes, wrappers, spans, image loading, and reparse equivalence.
They also check source preservation, typedef scope, ordinary-name shadowing, Unicode identifiers, and malformed numeric controls.
Unresolved types, macros, keyword-only typedef forms, and incomplete numbers retain explicit syntax nodes.
These nodes do not establish resolved types, invented aliases, or invented arguments.
No source rewriting, preprocessing, fallback parser, or spelling-based type classification was added.
Unicode tables compile into the native byte lexer.
`regex-syntax` supplies Unicode data; it does not parse C source.
The shared runtime, ABI, compiler, other grammars, source pins, and old baselines remain unchanged by this C follow-up.

The canonical corpus verifier checks stored source hashes and exact generated input bytes.
The source audit also confirms all 24 pinned project trees and all 487 C dataset file records remain unchanged.
Frozen C source and dependency fingerprints are recorded in `artifacts/c-only-final-frozen.sha256`.
Complete debug reports are `artifacts/c-only-wave11-reference.tsv` and `artifacts/c-only-wave11-upstream.tsv`.
Complete release reports are `artifacts/c-only-final-release-reference.tsv` and `artifacts/c-only-final-release-upstream.tsv`.
The release C Test Suite report is `artifacts/c-only-final-release-c-testsuite.tsv`.
Workspace qualification logs use the prefix `artifacts/c-only-final-workspace-`.
Debug and release each pass 485 tests across the same 74 test suites.
The initial debug command reached its ten-minute limit without a test failure.
Separate debug library and documentation runs completed all remaining targets on the same frozen source.
`artifacts/c-only-final-workspace-summary.log` compares the complete target sets and removes duplicate results.
Workspace Clippy, format checks, and all 25 dataset and report-tool tests pass.
Use the complete C commands in `README.md` to repeat these parity checks.

These measurements do not prove full C conformance, resolved build semantics, call targets, reachability, or vulnerabilities.
They are syntax evidence for later analysis, not a validated security finding.
No new all-language coverage result is inferred from this C-only follow-up.

## Historical Inventory

| Group | Regular Files | Bytes |
| --- | ---: | ---: |
| Twenty-four pinned upstream projects | 29,856 | 379,584,843 |
| Authored apps, tests, fixtures, docs, and dependency locks | 282 | 971,944 |

The source lock also records 35 non-regular Git entries.
Those symlinks and submodules are not materialized.
Upstream committed binary fixtures and images remain in the snapshots.
Do not execute them. They are not installed dependencies or new build output.
The manifest records exact payload totals and every regular file hash.

## Historical Native Results

All 20 commands across the 16 checks below passed through the dataset runner.
Each framework app uses real dependencies and local request tests.

| Check | Result |
| --- | --- |
| FastAPI taskboard | 69 pytest cases passed |
| Flask notes | 62 pytest cases passed |
| Gin taskboard | Race-enabled package tests passed |
| Echo bookstore | Race-enabled package tests passed |
| Axum taskboard | Six integration tests passed |
| Actix catalog | Five integration tests passed |
| Nest taskboard | Nine tests and TypeScript build passed |
| Hono bookstore | Twelve tests and TypeScript build passed |
| Laravel taskboard | Six native request cases passed |
| Symfony catalog | Six native request cases passed |
| cJSON taskboard | Strict C11 build and six CTest cases passed |
| Log-query CLI | Strict C11 build and seven CTest cases passed |
| JSON scenarios | Four unittest cases passed |
| TOML scenarios | Five unittest cases passed |
| SQL scenarios | Sixteen in-memory database tests passed |
| HTML pages | Four structural test cases passed |

Go includes ten top-level test functions across the two apps.
PHP dependencies installed with Composer scripts and plugins disabled.
Composer advisory blocking stayed enabled. Laravel 11 was replaced with Laravel 12.
The Laravel lock resolves version 12.70.2.
Python tests used CPython 3.13.13. The FastAPI suite reports one dependency deprecation warning.
The separate TOML and data checks used Python 3.12.

Native dataset Bash execution and `bash -n` were blocked by the host command guard.
No native dataset Bash pass is claimed. All twelve authored shell files passed the assembly parser scan.
The three fixture-test scripts remain available, but their native behavior is unverified here.
Separate grammar tests passed 1,000 native syntax checks and the regression script with `extglob` enabled.
These syntax-only checks did not execute commands or qualify the dataset apps.

## Historical Parser Results

The complete scan selected 21,090 files and 134,243,397 bytes by language suffix.
It reported zero runtime failures. It did not exclude syntax failures.
Other upstream files remain in the hashed dataset inventory.

| Language | Clean Files / Selected Files | Clean Bytes / Selected Bytes |
| --- | ---: | ---: |
| Python | 1,320 / 1,385 | 3,393,005 / 4,524,039 |
| JavaScript | 36 / 142 | 34,741 / 564,484 |
| Go | 173 / 192 | 1,117,567 / 1,472,352 |
| Rust | 531 / 620 | 2,602,665 / 3,905,744 |
| TypeScript | 2,011 / 2,519 | 4,547,784 / 7,599,617 |
| Java | 109 / 471 | 69,818 / 1,450,036 |
| C++ | 5 / 73 | 2,171 / 2,580,986 |
| C# | 28 / 157 | 14,617 / 1,172,850 |
| PHP | 12,338 / 12,598 | 93,201,989 / 95,554,805 |
| C | 122 / 269 | 367,846 / 3,158,614 |
| Bash | 590 / 590 | 1,665,571 / 1,665,571 |
| HTML | 79 / 116 | 374,452 / 778,319 |
| SQL | 20 / 29 | 1,167,306 / 6,439,838 |
| JSON | 798 / 1,130 | 2,960,351 / 3,313,080 |
| TOML | 357 / 799 | 46,820 / 63,062 |

The fixtures include deliberately invalid JSON and TOML, PHP encoding fixtures,
unsupported valid syntax, and SQL dialects beyond the current grammar.
Clean counts are syntax measurements. They are not native AST equivalence claims.
The scan accepts 18,517 files and 111,566,703 bytes without diagnostics.
It retains 2,534 syntax failures and 39 invalid UTF-8 inputs.

The existing eleven language baselines remain unchanged.
Their current scans add 125 clean files and 466,970 clean bytes.
All 18,214 previously clean files remain clean, preserving 110,978,386 bytes.
Four new language baselines add 178 clean files and 121,347 clean bytes.
They retain every selected JavaScript, Java, C++, and C# input, including failures.
No source was rewritten to improve acceptance. No parser fallback was added.

| Authored Source | Clean Files / Selected Files | Clean Bytes / Selected Bytes |
| --- | ---: | ---: |
| Python | 19 / 19 | 55,372 / 55,372 |
| Go | 20 / 20 | 48,822 / 48,822 |
| SQL | 18 / 18 | 14,222 / 14,222 |
| C | 20 / 21 | 43,805 / 48,515 |

The independent C Test Suite improves from 194/220 files and 75,505/99,776 bytes
to 198/220 files and 77,361/99,776 bytes. All previously clean files remain clean.
Its source and tracked baseline remain unchanged.
The parser does not expand C headers or macros.
Raw syntax matching does not require those expansions.
Unresolved type candidates do not create typedef bindings.
Known ordinary bindings retain their expression and shadowing behavior.
Nine Chinook vendor scripts still fail. SQL dialect completeness is not claimed.

All 590 Bash project files remain clean. Their selected paths and bytes are unchanged.
Current native per-file reports, manifests, and grammar image fingerprints are in
`artifacts/coverage-final-all/`.
Regenerate them with the commands in `README.md`.

## Historical Tooling Checks

Twenty-five importer, integrity, and report-gate tests passed without network access.
They cover path safety, source preservation, file hashes, cache provenance,
interrupted publication, report symlinks, read errors, and change detection.
They also cover missing report rows, changed byte totals, hidden per-file regressions,
invalid-fixture rejection, runtime failures, and baseline preservation.
Fourteen upstream corpus-tool tests and five reference-driver tests also passed.
The upstream inventory retains 1,371 cases, 173,181 source bytes, and 99 corpus files.
The CI YAML parsed successfully. Both native jobs scan all fifteen complete corpora.
Tracked TSV baselines protect selected paths, byte sizes, and their recorded clean files.
The legacy C gate also compares all 220 files with its tracked baseline.
CI restores all twenty-four pinned snapshots and uploads complete scan reports.
The reference checks also retain all selected project files and official grammar cases.
Syntax gaps remain visible; full Tree-sitter grammar parity is not claimed.
Remote CI and Linux checks were not run in this session.
