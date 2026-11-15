# C Examples

These applications use C11 and native CTest tests.
Build outside the source tree under `artifacts/dataset-build`.

| Application | Features | Dependencies |
| --- | --- | --- |
| `cjson-taskboard` | Task lifecycle, validated JSON snapshots, command-line reports | Pinned cJSON source in `../../upstream/cjson` |
| `log-query` | Quoted CSV records, log filters, streaming statistics | C11 standard library |

Each application has its own CMake project, fixtures, tests, and exact commands.
Native checks and parser acceptance are separate results.
