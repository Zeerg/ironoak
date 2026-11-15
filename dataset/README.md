# Golden Source Dataset

This dataset keeps upstream source separate from authored example applications.
It covers Python, JavaScript, Go, Rust, TypeScript, Java, C++, C#, PHP, C, Bash,
HTML, SQL, JSON, and TOML.
Framework source is test input. A source file is not an instruction to run it.
See `RESULTS.md` for measured inventory, native checks, and parser coverage.

## Layout

Each language directory contains `upstream/` source snapshots and `examples/`.
Each upstream project has its own directory. Keep its license and source bytes.
Examples contain complete applications, tests, and dependency manifests.
Data languages contain schemas, migrations, pages, configurations, and fixtures.

`sources.json` lists repositories and initial version or commit requests.
`sources.lock.json` pins every imported project to a full Git commit ID.
`manifest.json` records file hashes and complete file and byte totals.
Do not remove parser failures from the dataset or change upstream source.
Native checks and parser acceptance are separate results.

## Source And App Index

| Language | Upstream Projects | Authored Examples |
| --- | --- | --- |
| Python | FastAPI, Flask | FastAPI project/task API; Flask notes API |
| JavaScript | Express | No authored examples |
| Go | Gin, Echo | Gin taskboard; Echo bookstore |
| Rust | Axum, Actix-web | Axum taskboard; Actix product catalog |
| TypeScript | NestJS, Hono | Nest taskboard; Hono bookstore |
| Java | JUnit 4 | No authored examples |
| C++ | fmt | No authored examples |
| C# | Dapper | No authored examples |
| PHP | Laravel, Symfony | Laravel taskboard; Symfony catalog |
| C | cJSON, Libevent | cJSON taskboard CLI; CSV log-query CLI |
| Bash | Bash-it, Oh My Bash | Budget reports; parallel audits; stock reconciliation |
| HTML | HTML5 Boilerplate, Bootstrap | Nine complete taskboard, bookstore, and documentation pages |
| SQL | Chinook | Taskboard, bookstore, and telemetry databases |
| JSON | JSONTestSuite, JSON Schema Test Suite | API documents, schemas, events, and build configuration |
| TOML | toml-test | Package, service, deployment, logging, and tool configuration |

Upstream snapshots contain every regular file from the pinned Git tree.
This includes tests, examples, documentation, assets, and license notices.
Git `export-ignore` rules do not remove files from these snapshots.
The source lock records symlinks and submodules without materializing them.
Snapshot versions and application dependency versions have independent pins.
The examples do not replace or modify their upstream framework copies.

## Integrity

Run these commands from the workspace root with Python 3.12 or later:

```sh
python3.12 tools/dataset.py verify
python3.12 -m unittest discover -s tools -p 'test_dataset.py' -v
```

Verification checks source configuration, source tree hashes, every file hash,
executable flags, and complete file and byte totals. It does not need a network.
The manifest excludes itself. It hashes decoded source-lock data separately.
Dependency directories, compiled output, caches, and `reports/` are excluded.
Upstream files with those names are still retained and checked.
Read failures stop verification. They do not reduce the measured file set.

If snapshots are absent, restore them from their recorded commits:

```sh
python3.12 tools/dataset.py fetch
```

Fetching uses HTTPS Git repositories. It does not check out or execute source.
It rejects modified snapshots instead of overwriting them.
It checks a reused download cache's repository URL before fetching.

After an intentional dataset change, review the change and update its manifest:

```sh
python3.12 tools/dataset.py lock
python3.12 tools/dataset.py verify
```

Do not use `lock` to conceal missing or modified upstream source.
Keep the complete snapshots when transferring or committing this directory.
Upstream ignore files do not change the required manifest contents.

## Native Checks

`checks.json` lists the exact setup and test argument vectors for authored apps.
Install the named language tools before running these checks.
Python apps need uv. PHP apps need Composer. C apps need CMake and a C compiler.
Node apps need Node 22 or later and npm. Rust and Go apps need their toolchains.
All dependency lock files are included.

```sh
python3.12 tools/dataset.py check --install
python3.12 tools/dataset.py check
python3.12 tools/dataset.py check fastapi flask
python3.12 tools/dataset.py check json toml sql html
```

The first command installs locked dependencies before it runs the tests.
Composer plugins and install scripts stay disabled. npm install scripts stay disabled.
Each command has a ten-minute limit. Logs and exit codes go to `reports/`.
These checks do not start a public server or run upstream test suites.
Application servers bind only to loopback when started manually.
The apps have no authentication and are not production deployment templates.

## Parser Measurements

Build the existing shared assembly parser's corpus runner, then scan source:

```sh
cargo build -p asast --release --example grammar_coverage
python3.12 tools/dataset.py scan
python3.12 tools/dataset.py scan --examples-only
python3.12 tools/dataset.py scan python go
```

The scan uses explicit suffix lists from `tools/dataset.py`.
C includes headers. TypeScript includes TSX and declaration files.
Each report records every selected file, its bytes, result, and first error byte.
Each successful parse also receives the existing complete-tree checks.
Reports keep syntax errors, invalid UTF-8, and runtime failures separate.
They also record the compiled grammar image fingerprint.

A completed scan is not a claim that all source parses without errors.
The dataset intentionally includes unsupported syntax and invalid conformance fixtures.
Source remains unchanged when the parser rejects it.
Native app tests establish app behavior, not assembly parser conformance.

## Complete C Checks

The 2026-11-05 C-only results are recorded separately in `RESULTS.md`.
Debug and release reports accept all 269 project inputs and all 3,158,614 selected bytes.
Both builds also accept all 85 official cases and all 12,829 source bytes, with zero runtime failures.
Keep every original path and source byte, including inputs rejected by the reference grammar.
These syntax results do not establish complete C conformance or semantic analysis.
The commands below use the recorded complete manifests and preserve the final qualification reports.
Run them from the workspace root with Python 3.14:

```sh
cargo build --manifest-path tools/benchmark/Cargo.toml --release --locked --bin parity
tools/benchmark/target/release/parity --require-parity c dataset/c artifacts/coverage-final-all/c-all.inputs.txt > artifacts/c-reference-current.tsv
python3.14 tools/parity_report.py artifacts/c-reference-current.tsv dataset/c artifacts/coverage-final-all/c-all.inputs.txt --require-parity
tools/benchmark/target/release/parity --require-parity c artifacts/parity-corpus-inputs/c artifacts/parity-corpus-manifests/c.inputs.txt > artifacts/c-upstream-current.tsv
python3.14 tools/parity_report.py artifacts/c-upstream-current.tsv artifacts/parity-corpus-inputs/c artifacts/parity-corpus-manifests/c.inputs.txt --require-parity
cargo test -p asast --locked --test coverage_c
cargo test -p asast --release --locked --test coverage_c
```

Each gate requires every manifest row and its exact byte count.
`--require-parity` alone checks only inputs accepted by the reference grammar.
The C inventory regression additionally requires all 269 project files and 3,158,614 bytes to parse cleanly.
It checks original sources, complete trees and spans, image loading, and reparse equality with fresh parsing.
Do not shorten either manifest, rewrite inputs, or replace the historical baselines.
Corpus integrity checks use stored source hashes, not case filename hashes:

```sh
python3.14 tools/parity/corpus.py verify
```

## CI Regression Checks

CI restores every pinned snapshot and verifies the complete dataset inventory.
Both native platforms scan all selected language files, including known failures.
The tracked `coverage/` TSV files are full-corpus regression baselines.
Generated reports remain in `artifacts/coverage-dataset/` and are uploaded by CI.

```sh
python3.12 tools/dataset.py scan --baseline-dir dataset/coverage --report-dir artifacts/coverage-dataset
```

The gate requires identical selected paths, byte sizes, and expectation labels.
It rejects any previously clean valid or unspecified file that becomes unclean.
It also rejects newly accepted invalid fixtures and every runtime failure.
It permits correct acceptance and rejection improvements.
File identities prevent coverage gains from concealing a different file's regression.
Row totals must match both report summaries and the complete selected inputs.
See `coverage/README.md` before updating a baseline.

## Safety

Do not execute upstream installation scripts or framework test suites by default.
Run only the documented checks for authored examples.
Use local test clients or bounded command-line tests. No public server is needed.
Do not put credentials, private source, caches, or dependency installations here.

## Licensing

Upstream projects keep their own licenses and notices.
Authored examples use the workspace's `MIT OR Apache-2.0` license.
See each application's README for its features and test commands.
