# Grammar Coverage

Grammar coverage needs two kinds of evidence: syntax-family tests and complete
source-file scans. Passing a small fixture does not establish language coverage.
Report both clean files and clean bytes for source scans.

## Runtime Tests

The `coverage_*` integration suites use the shared assembly parser. They check
accepted and rejected source, named source ranges, complete tree links, and
fresh/reparse node-array equality.

| Grammar | Independent Reference | Integration Suite |
| --- | --- | --- |
| Python | Python AST compilation without execution | `coverage_python` |
| JSON | Python `json` and pinned JSONTestSuite cases | `coverage_json` |
| Go | `gofmt` syntax parsing | `coverage_go` |
| C | Clang C11 syntax checks | `coverage_c` |
| SQL | SQLite `EXPLAIN` with a fixed in-memory schema | `coverage_sql` |
| HTML | Structural syntax tests; HTML5 validity is not claimed | `coverage_html` |
| TOML | Python `tomllib` | `coverage_toml` |

Native checks require Python, Go's `gofmt`, and Clang. TOML checks require an
interpreter with `tomllib`. Set `ASAST_TOML_PYTHON` to select that interpreter.
CI installs Python 3.12 and Go. Native checks do not execute fixture source.
SQLite `EXPLAIN` compiles statements without executing their reads or writes.

```sh
cargo test -p asast --test coverage_python --test coverage_json --test coverage_go --test coverage_c --test coverage_sql --test coverage_html --test coverage_toml
cargo test --workspace
cargo test --workspace --release
cargo test -p asast --example grammar_coverage
```

CI also scans pinned JSONTestSuite inputs and all 208 valid TOML 1.0 fixtures.
CI requires all 15 Python files and 37 Go files to parse without errors.
It checks the pinned file and byte totals.
The C gate scans all 220 pinned files and 99,776 bytes. It requires at least
189 clean files and 74,523 clean bytes, with zero runtime failures.
The TOML CI manifest selects `valid/` paths from `files-toml-1.0.0`.
The complete TOML scan still reports semantic-invalid accepts separately.
This is a syntax coverage gate, not a TOML data-decoder conformance claim.

The macOS AArch64 ABI3 snapshot passed 362 workspace tests in each build profile.
Each run had 57 result groups, zero failures, and zero ignored tests.
Both strict all-targets Clippy checks and the workspace format check passed.
The release build, 11 extension checks, nine builtin checks, and C image
save/load checks passed. Corpus-runner tests, Bash corpus checks, and the
incremental example also passed.

Thirty legacy cases cover fresh, edited, and malformed input in ten unchanged
languages. Their node, token, stack, and metadata snapshots match byte for byte.
Final qualification logs use `artifacts/coverage-final-context-*.log`.
These checks do not remove the C preprocessing or TOML semantic limits.
Remote CI and Linux runtime checks were not run here.

## Corpus Runner

`crates/asast/examples/grammar_coverage.rs` scans source without executing it.
It accepts a language, a file or directory, and an optional relative-path
manifest. It sorts paths and checks every returned tree's complete structure.
Directory scans exclude symlinks and `.git`. Input read failures stop the scan.

The TSV output separates clean parses, syntax errors, invalid UTF-8, and runtime
failures. It reports file and byte counts for each expected-result group.
Resource failures are not syntax rejections. They fail the scan.
Each report records a hash of the compiled grammar image, not the current source.
This hash identifies table snapshots within the same Rust toolchain.
It is not a cryptographic checksum and need not match across Rust versions.

JSONTestSuite names beginning with `y_` require acceptance. Names beginning with
`n_` require rejection. Names beginning with `i_` have implementation-dependent
results and remain visible. A `valid` or `invalid` path component sets the same
expectation for other suites. Unclassified project files measure coverage
without assuming that every source file contains valid syntax.

```sh
cargo run -p asast --release --example grammar_coverage -- json artifacts/json-testsuite/test_parsing
cargo run -p asast --release --example grammar_coverage -- toml artifacts/toml-test/tests artifacts/toml-test/tests/files-toml-1.0.0
cargo run -p asast --release --example grammar_coverage -- python artifacts/coverage-python-itsdangerous
cargo run -p asast --release --example grammar_coverage -- go artifacts/coverage-go-example
cargo run -p asast --release --example grammar_coverage -- c artifacts/coverage-c-cjson
cargo run -p asast --release --example grammar_coverage -- c artifacts/coverage-c-testsuite
cargo run -p asast --release --example grammar_coverage -- html artifacts/coverage-html-boilerplate
cargo run -p asast --release --example grammar_coverage -- sql artifacts/coverage-sql-chinook/ChinookDatabase/DataSources/Chinook_Sqlite.sql
```

## Source Pins

Clone the recorded repository into the local directory. Check out the recorded
revision before reproducing measurements. Artifacts are not required to compile
the integration suites. They are required for the external corpus commands.

| Corpus | Repository | Revision | Local Directory |
| --- | --- | --- | --- |
| JSONTestSuite | `https://github.com/nst/JSONTestSuite.git` | `1ef36fa01286573e846ac449e8683f8833c5b26a` | `artifacts/json-testsuite` |
| toml-test | `https://github.com/toml-lang/toml-test.git` | `96fd088448ec0f4d9f061c730ed7854399c46faf` | `artifacts/toml-test` |
| ItsDangerous | `https://github.com/pallets/itsdangerous.git` | `672971d66a2ef9f85151e53283113f33d642dabd` | `artifacts/coverage-python-itsdangerous` |
| Go Examples | `https://github.com/golang/example.git` | `7f05d217867b2af52b0a28c6d1c91df97e1b5b39` | `artifacts/coverage-go-example` |
| cJSON | `https://github.com/DaveGamble/cJSON.git` | `6d9f2443ab071f86e5d9b43025a40929ec41c46c` | `artifacts/coverage-c-cjson` |
| C Test Suite | `https://github.com/c-testsuite/c-testsuite.git` | `5c7275656d751de0e68b2d340a95b5681858ed07` | `artifacts/coverage-c-testsuite` |
| HTML5 Boilerplate | `https://github.com/h5bp/html5-boilerplate.git` | `b6597338e695dc4a8165c5abcb2bfffa586c3ee5` | `artifacts/coverage-html-boilerplate` |
| Chinook | `https://github.com/lerocha/chinook-database.git` | `7f67772503d71ba90f19283c38e93923addb43fa` | `artifacts/coverage-sql-chinook` |

## Measured Coverage

These results use the pinned revisions above. Every successful parse passes
the complete-tree checks. All scans returned zero runtime failures.

| Grammar And Corpus | Clean Files | Clean Bytes |
| --- | --- | --- |
| Python, ItsDangerous | 15 / 15 | 59,563 / 59,563 |
| Go, Go Examples | 37 / 37 | 85,068 / 85,068 |
| C, C Test Suite | 189 / 220 | 74,523 / 99,776 |
| C, cJSON | 33 / 76 | 41,649 / 543,725 |
| JSON, required-valid JSONTestSuite | 95 / 95 | 1,190 / 1,190 |
| TOML, valid TOML 1.0 fixtures | 208 / 208 | 25,875 / 25,875 |
| HTML, HTML5 Boilerplate | 4 / 4 | 3,776 / 3,776 |
| SQL, complete Chinook SQLite source | 1 / 1 | 595,545 / 595,545 |

| Invalid Corpus Group | Rejected Files | Rejected Bytes |
| --- | --- | --- |
| JSON, required-invalid JSONTestSuite | 188 / 188 | 351,272 / 351,272 |
| TOML, invalid TOML 1.0 fixtures | 427 / 509 | 13,303 / 19,316 |

The 35 optional JSON files total 1,562 bytes. Their 21 clean files cover
1,453 bytes. One file has a syntax error; 13 contain invalid UTF-8.
The 82 accepted invalid TOML files total 6,013 bytes. They need semantic
checks for duplicate keys, table definitions, dates, or decoded-value ranges.

C uses scoped typedef bindings from declarations in the parsed source.
External header types and preprocessing limits still block large files.
Both complete C corpus denominators remain visible. The cJSON subset does not
establish project support.

Current reports use `artifacts/coverage-*-final-context.tsv`.
Each report includes its compiled-image fingerprint. The C snapshot uses image
`3564068bddc6cc1a`. Older `public-final` and C `snapshot` reports remain historical
measurements, not the current ABI3 results.

## Interpretation

JSONTestSuite checks text syntax, not decoded-value equality. The JSON grammar
does not decode strings or floating-point numbers. Surrogate escape syntax and
large numeric values therefore remain separate from decoding policy.

TOML conformance includes semantic constraints. A syntax-only parser can accept
duplicate keys, repeated tables, invalid calendar dates, or out-of-range decoded
values. Report those accepts. Do not call a syntax-only scan a full TOML decoder
conformance pass.

HTML5 parsers recover from many malformed or incomplete documents. This engine
currently checks a stricter structural subset, not HTML5 tree construction.
Do not present its rejection tests as an HTML5 validity oracle.

C has declared-name context, but not a preprocessor. Native Clang AST tests
cover 19 cast and scope cases. After `typedef int Count`, `(Count) *value` now
has a `cast_expression` node, matching Clang. Tests also cover shadowing,
prototype restoration, declaration timing, and edited source.

Macro definitions and error messages retain individual preprocessing tokens.
The parser does not expand macros, select conditional branches, or load headers.
It does not guess standard typedefs or accept arbitrary type arguments in calls.
Both conditional branches remain in the CST. Their bindings can differ from
the compiler-selected branch. Clean C counts remain syntax-acceptance counts,
not proof of general expanded-C AST equivalence.

The per-grammar READMEs list supported constructs and known limits. No result
here establishes a drop-in Tree-sitter replacement or a performance advantage.
