# Parsing Benchmark

Compare the current `asast::Parser` API with Tree-sitter's Rust API on the Bash
test corpus. This separate Cargo workspace keeps reference dependencies out of
the engine workspace. `Cargo.lock` pins every dependency.

```sh
cargo run --manifest-path tools/benchmark/Cargo.toml --release
```

Reference versions: `tree-sitter 0.27.1` and `tree-sitter-bash 0.25.1`.
Run on an otherwise idle AArch64 host. Do not compare debug builds.

## Method

The benchmark first parses each corpus command with both engines. It excludes
commands that either reference parser cannot accept without an error tree.
It reports every excluded command and the final coverage count.
The current corpus has 980 shared commands. Tree-sitter reports errors for the
20 remaining commands, which use `<>` or `0<>` redirects. Bash syntax checks
accept those commands. The same 20 commands are excluded from both engines.

Full-parse tests measure a batch of separate commands, the joined script, and
16 copies of that script. Both parsers receive exactly the same source bytes.
Each full parse starts without an old tree or cached tokens.

Edit tests replace one digit near the start, middle, or end of the joined script.
They alternate the original and changed source. Tree-sitter receives `InputEdit`
and the previous tree. Asast receives `Edit` and its previous token cache.
Both incremental results are checked against a fresh parse before timing.

The benchmark warms parsers and arenas before timing. Setup, grammar compilation,
file I/O, and output formatting are excluded. Timing includes API work, node
creation, returned-tree disposal, allocations, and the APIs' normal source copies.
Asast arenas are preallocated outside timing. Tree-sitter uses its normal allocator.
One previous Tree-sitter tree remains live during incremental parsing for reuse.

There are nine samples per test. Engine order alternates between samples.
Each sample repeats operations for approximately 120 ms on the slower engine,
with at least three iterations. Medians and minimum/maximum sample means are
reported in microseconds. These ranges are not confidence intervals.

## Limits

This measures current API implementations, not assembly versus C in isolation.
The grammars differ. Asast implements a limited Bash subset. Tree-sitter supports
more syntax and has a different tree representation and lexer.
The joined script produces different node counts for each engine.

The corpus is generated, short, and cache-warm. The larger script repeats the
same corpus. Results do not represent arbitrary real-world Bash programs.
Edit tests preserve source length and change only one digit. Results do not
establish large-file edit scaling, grammar startup cost, memory efficiency,
error-recovery performance, or performance for another language.

Run several times on a quiet machine before using a result for a performance decision.
`results-m5-pro.csv` records one confirmation run on an Apple M5 Pro.

## Initial Measurements

Two release runs on the local Apple M5 Pro produced these medians.
Each time covers one complete operation. The separate-command operation parses
all 980 shared commands, not one command.

| Operation | Asast, run 1 / run 2 | Tree-sitter, run 1 / run 2 | Time ratio, run 1 / run 2 |
| --- | --- | --- | --- |
| 980 separate commands | 0.455 / 0.464 ms | 2.378 / 2.604 ms | 5.23 / 5.62 |
| 36,035-byte script | 0.365 / 0.444 ms | 2.344 / 3.962 ms | 6.42 / 8.93 |
| 576,560-byte repeated script | 5.844 / 8.706 ms | 39.550 / 65.581 ms | 6.77 / 7.53 |
| One-byte edit near start | 0.367 / 0.457 ms | 0.967 / 1.556 ms | 2.64 / 3.40 |
| One-byte edit near middle | 0.347 / 0.414 ms | 1.020 / 1.515 ms | 2.94 / 3.66 |
| One-byte edit near end | 0.335 / 0.339 ms | 0.968 / 0.982 ms | 2.89 / 2.90 |

The time ratio is Tree-sitter time divided by Asast time. Higher values favor Asast.
These runs showed substantial timing variation, especially during the confirmation
run. Do not interpret small differences or report these as stable speed guarantees.
The first run's full-script throughput was about 94 MiB/s for Asast and 14 MiB/s
for Tree-sitter. The second run's throughput was lower for both engines.

`results-first-run.csv` preserves the first run's summaries and sample ranges.
`results-m5-pro.csv` preserves all confirmation samples, input sizes, exclusions,
and summaries. Formatting, strict Clippy, and both benchmark runs passed.
No runtime optimization was made for these measurements.
