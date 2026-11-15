# Corpus Regression Baselines

These TSV files record every selected file from the complete pinned dataset.
They retain syntax failures, invalid fixtures, byte totals, and grammar fingerprints.
They do not claim complete language support.

Run the same regression check as CI from the workspace root:

```sh
cargo build -p asast --release --example grammar_coverage
python3.12 tools/dataset.py fetch
python3.12 tools/dataset.py verify
python3.12 tools/dataset.py scan --baseline-dir dataset/coverage --report-dir artifacts/coverage-dataset
```

The check requires identical selected paths, file sizes, and expectation labels.
It rejects lost clean files and newly accepted invalid fixtures.
It permits newly clean valid source and newly rejected invalid fixtures.
Runtime failures and incomplete reports always fail the check.
Failures report lost file and byte totals. Gains cannot hide another file's regression.

The separate C Test Suite baseline covers all 220 pinned translation units:

```sh
target/release/examples/grammar_coverage c artifacts/coverage-c-testsuite > artifacts/coverage-c-ci.tsv
python3.12 tools/dataset.py compare dataset/coverage/c-testsuite.tsv artifacts/coverage-c-ci.tsv
```

After verified grammar improvements, scan and review every changed result:

```sh
python3.12 tools/dataset.py scan --report-dir artifacts/coverage-dataset
target/release/examples/grammar_coverage c artifacts/coverage-c-testsuite > artifacts/coverage-c-ci.tsv
cp artifacts/coverage-dataset/*-all.tsv dataset/coverage/
cp artifacts/coverage-c-ci.tsv dataset/coverage/c-testsuite.tsv
python3.12 tools/dataset.py lock
python3.12 tools/dataset.py verify
```

Commit the reviewed baselines and manifest with the grammar changes.
Do not update baselines to conceal regressions or missing source.
Generated reports and input lists stay outside this directory.
