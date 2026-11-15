# Django Indexing Benchmark

## Structural Index

This experiment did not achieve a general AST-engine speedup.
It replaced full parsing with a Python-only declaration scanner.
Do not use its ratios as evidence for shared-core or full-AST performance.

`PythonIndexer` adds a separate assembly declaration scanner.
It does not construct a full Python AST or validate expression syntax.
Before timing, the verifier compares every Django declaration with standard AST.
It checks kind, name, declaration byte and line spans, and enclosing declaration.
The initial run matched all 11,619 declarations across all 907 files.

The initial nine-sample release run measured these medians on the Apple M5 Pro:

| Operation | Assembly index | Standard AST baseline | Time ratio |
| --- | --- | --- | --- |
| Preloaded declaration scan versus full parsing | 8.30 ms | 312.64 ms | 37.69 |
| Read + declaration index | 18.03 ms | 538.67 ms | 29.88 |

An independent confirmation run measured 17.58 ms versus 538.24 ms for read/index:
30.61 times faster. Preloaded indexing measured 8.44 ms versus 350.40 ms for parsing.
Both runs used nine samples and matched all 11,619 declaration records.

The second row uses the original read/parse/declaration-index baseline unchanged.
Both paths read every source file and allocate owned declaration-name records.
The scanner returns the same declarations without constructing expression nodes.
This is an indexing speedup, not an equivalent full-AST parsing speedup.
Multiline non-triple f-strings and same-quote replacement expressions remain unsupported.
The Django corpus does not contain these unsupported forms.

The 23-file subset had a 3.75 time ratio for read/index work, below the 10x target.
These tiny files are mostly limited by filesystem and host overhead.
The target applies to the full Django corpus, not every individual file.

```sh
cargo build -p asast --release --example bench_python
python3.14 -m unittest tools.verify_python_index
python3.14 tools/verify_python_index.py
python3.14 tools/benchmark_django.py --fast --output artifacts/django-6.1.2/benchmark-fast-confirmation.json
```

`index-parity.json` records the exact declaration comparison.
The original run is `benchmark-fast.json`. Its historical parser-count field
names are not syntax-validation results. New runs use index-specific field names.

## Original Full Parser

Two local release runs compared asast with CPython 3.14.6 on an Apple M5 Pro.
The input was Django 6.1.2: 907 files and 5,918,998 source bytes.
Nine alternating-order samples were collected for each operation in each run.

| Operation | Asast medians, run 1 / run 2 | Standard AST medians, run 1 / run 2 |
| --- | --- | --- |
| All files, parse only | 333.09 / 322.55 ms | 339.98 / 310.02 ms |
| All files, read + parse + declaration index | 339.11 / 339.94 ms | 551.03 / 540.45 ms |
| 23 shared nonempty files, parse only | 0.0513 / 0.0487 ms | 0.2427 / 0.2398 ms |
| 23 shared nonempty files, read + parse + declaration index | 0.633 / 0.255 ms | 1.303 / 0.776 ms |

Full-corpus parse throughput was about 17 MiB/s for asast and 17–18 MiB/s for
standard AST. The small differences changed direction between runs.
There is no demonstrated full-corpus parsing advantage.

## Correctness Limit

Asast required error recovery for 734 files and reported 447,890 diagnostics
per pass. Its declaration index contained only 2,064 records. Standard AST
parsed all files and found 11,619 declarations, including classes and functions.
The apparent 1.59–1.62 time ratio for all-file indexing is not equivalent work.

Only 23 nonempty files parsed without asast diagnostics. These total 13,978 bytes
and contain three declarations. Both indexers found those three declarations.
Asast parsed this small subset about 4.7–4.9 times faster. Read/index timings
varied substantially. This subset does not represent the rest of Django.
No-diagnostic parsing is not proof of complete Python compatibility.

## Timing Boundaries

Parse-only inputs are preloaded UTF-8 strings. Index mode reads each file again,
parses it, and collects declaration names, kinds, and source positions.
The file cache is warm. Neither mode writes JSON, compresses output, or renders HTML.
Tree destruction and normal API allocations are timed. Grammar construction,
process startup, source discovery, and benchmark communication are not timed.

The Rust worker reuses preallocated parser arenas. Standard AST uses normal
CPython allocation and garbage-collection behavior. Index traversal uses each
engine's native tree representation. Full-corpus outputs differ as stated above.
The benchmark does not isolate assembly from host-language overhead.

Each sample repeats the full selected corpus. Engine order alternates between
samples. A startup handshake checks exact file and byte counts plus an FNV-1a
fingerprint over ordered paths and source bytes. Each pass must preserve its
diagnostic and declaration counts. No Django code is imported or executed.

## Reproduce

First build the Django artifacts as described in `tools/DJANGO_TREE.md`.

```sh
cargo build -p asast --release --example bench_python
python3.14 tools/benchmark_django.py
python3.14 tools/benchmark_django.py --output artifacts/django-6.1.2/benchmark-confirmation.json
```

Full samples and metadata are saved in `artifacts/django-6.1.2/benchmark.json`
and `benchmark-confirmation.json`. The Rust benchmark source is
`crates/asast/examples/bench_python.rs`.
