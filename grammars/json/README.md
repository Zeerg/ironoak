# JSON

This grammar recognizes JSON text syntax from RFC 8259. It accepts one JSON
value with optional JSON whitespace before and after it. Comments, trailing
commas, non-finite numbers, and unquoted keys are not part of the grammar.

String escapes are checked as syntax. The grammar does not decode strings or
validate Unicode scalar values represented by escape sequences. In particular,
unpaired surrogate escape forms remain syntactically valid JSON text. Source
bytes must be valid UTF-8 in the assembly parser API.

`src/tests.rs` checks the exported grammar tables. The assembly integration
tests in `crates/ironoak/tests/coverage_json.rs` cover fixed syntax boundaries,
generated inputs compared with Python's `json` parser, tree ranges, and
incremental reparses. An official JSONTestSuite scan at source commit
`1ef36fa01286573e846ac449e8683f8833c5b26a` accepted all 95 required-valid
cases and rejected all 188 required-invalid cases. The scan recorded 176 syntax
diagnostics and 12 invalid-UTF-8 results. It reported 21 clean, 1 syntax error,
and 13 invalid-UTF-8 outcomes among 35 implementation-dependent cases. Results
are in `artifacts/coverage-json-public-initial.tsv`.

Deeply nested or very large inputs can encounter parser resource limits; such
limits are not syntax rules.
