# Bash Examples

These Bash 3.2+ applications use builtins and ordinary local tools.
They do not install packages, change host settings, or use the network.

| Application | Workflow |
| --- | --- |
| `budget-report` | Parse safe configuration and expense records. Generate Markdown or TSV reports. |
| `parallel-audit` | Run bounded local file checks. Collect explicit child exit statuses and logs. |
| `stock-reconcile` | Join product and order fixtures. Validate stock and produce a valuation report. |

Shared functions are in `lib/common.bash`. Shared test assertions are in `tests/assert.bash`.
Each application has help, fixtures, errors, deterministic tests, and exact README commands.

Run all syntax checks and bounded tests from the workspace root:

```sh
mkdir -p artifacts/dataset-build/bash
DATASET_TEST_TMP_ROOT="$PWD/artifacts/dataset-build/bash" bash dataset/bash/examples/test_all.sh
```

The test runner calls `bash -n` for every authored shell file before running tests.
Tests create private directories with `mktemp -d`. They print and retain those directories.
No script performs recursive deletion or destructive cleanup.
Native checks and parser acceptance are separate results.

Authored source uses the workspace's `MIT OR Apache-2.0` license.
