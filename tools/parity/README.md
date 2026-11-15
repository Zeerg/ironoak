# Grammar Parity Tests

This directory holds pinned upstream grammar inputs and comparison tools.
Reference results must include every selected case and its original source bytes.
Clean syntax counts do not establish identical trees or query compatibility.

`corpus.py fetch` snapshots official, version-tagged Tree-sitter grammars without
loading or executing their code. The first fetch records full commit IDs in
`pins.lock.json`. `extract` writes each corpus source as an independent test
input, plus provenance and root-relative manifests. `verify` checks the lock,
snapshot hashes, input hashes, and manifest inventory.

Run the commands from the repository root:

```sh
python3.12 tools/parity/corpus.py fetch
python3.12 tools/parity/corpus.py extract
python3.12 tools/parity/corpus.py verify
```

The pin list currently contains twelve language versions. Add new grammars only
with their explicit version tags and after the relevant Cargo checks pass.

Language variants in upstream cases are stored as filename suffixes, such as
`.php_only`, `.typescript`, and `.tsx`. These suffixes preserve the original
source bytes and select an explicit parser variant.

## Reference Comparisons

Build the pinned reference driver, then compare a complete extracted manifest:

```sh
cargo build --manifest-path tools/benchmark/Cargo.toml --release --bin parity
tools/benchmark/target/release/parity java artifacts/parity-corpus-inputs/java artifacts/parity-corpus-manifests/java.inputs.txt > artifacts/parity-java-upstream.tsv
python3.12 tools/parity_report.py artifacts/parity-java-upstream.tsv artifacts/parity-corpus-inputs/java artifacts/parity-corpus-manifests/java.inputs.txt
```

The driver uses the shared native Asast parser and the pinned Tree-sitter grammar.
It does not rewrite source, expand C macros, or execute input files.
The validator checks every selected path and byte count.
It reports syntax gaps separately from runtime and input-read failures.
Runtime and input-read failures fail validation.

Add `--require-parity` to the validator when all Tree-sitter-positive inputs must
parse without errors. Do not use a smaller manifest to make this check pass.
CI retains complete project and upstream reports while syntax gaps remain.
The native dataset gate also rejects losses from the existing clean-path baselines.
