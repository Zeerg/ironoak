# cJSON Taskboard

This application manages bounded task snapshots with the actual pinned cJSON library.
CMake compiles `../../upstream/cjson/cJSON.c` and supplies its header directory.
It does not download dependencies or copy library declarations.

## Features

- Add, complete, reopen, reprioritize, remove, list, and count tasks.
- Import validated JSON and export a canonical snapshot.
- Keep stable IDs after deletion. Never reuse an ID.
- Reject duplicate keys, unknown fields, duplicate IDs, invalid types, and trailing data.
- Keep the previous store when an import fails.
- Create output files exclusively. Never replace an existing snapshot.

Titles have 1–120 bytes. Owners have 1–48 bytes. Both need a non-space character.
Control characters and embedded NUL characters are invalid.
Priorities are integers from 1 to 5. Smaller numbers indicate higher priority.
A store holds at most 128 tasks. IDs range from 1 to 1,000,000,000.
JSON input has a 1 MiB limit. Schema version 1 requires every documented field.

## Build and test

Run these commands from the workspace root after the pinned cJSON import:

```sh
cmake -S dataset/c/examples/cjson-taskboard -B artifacts/dataset-build/cjson-taskboard -DCMAKE_BUILD_TYPE=Debug
cmake --build artifacts/dataset-build/cjson-taskboard
ctest --test-dir artifacts/dataset-build/cjson-taskboard --output-on-failure
```

Authored targets use strict warnings as errors. Upstream code keeps its own warning policy.
Tests cover lifecycle rules, capacity, validation, unordered IDs, JSON round-trip, and stream I/O.
CTest also checks fixture reports and an invalid fixture. Each test has a ten-second timeout.

## Use

Run these read-only commands from the workspace root:

```sh
artifacts/dataset-build/cjson-taskboard/taskboard --help
artifacts/dataset-build/cjson-taskboard/taskboard list dataset/c/examples/cjson-taskboard/fixtures/board.json open
artifacts/dataset-build/cjson-taskboard/taskboard stats dataset/c/examples/cjson-taskboard/fixtures/board.json
artifacts/dataset-build/cjson-taskboard/taskboard export dataset/c/examples/cjson-taskboard/fixtures/board.json
```

Use new output names for each change:

```sh
artifacts/dataset-build/cjson-taskboard/taskboard add dataset/c/examples/cjson-taskboard/fixtures/board.json artifacts/dataset-build/cjson-taskboard/added.json "Review docs" "Sam" 2
artifacts/dataset-build/cjson-taskboard/taskboard done artifacts/dataset-build/cjson-taskboard/added.json artifacts/dataset-build/cjson-taskboard/completed.json 4
artifacts/dataset-build/cjson-taskboard/taskboard priority artifacts/dataset-build/cjson-taskboard/completed.json artifacts/dataset-build/cjson-taskboard/priority.json 4 1
artifacts/dataset-build/cjson-taskboard/taskboard remove artifacts/dataset-build/cjson-taskboard/priority.json artifacts/dataset-build/cjson-taskboard/removed.json 2
```

Other commands are `init OUTPUT`, `import INPUT OUTPUT`, and `reopen INPUT OUTPUT ID`.
Exit codes are 0 for success, 1 for data or file errors, and 2 for command syntax errors.
On a write failure, a partial new output may remain for inspection.
The application does not provide concurrent editing, crash recovery, or a network service.
Native checks must run separately from parser coverage checks.

Authored source uses the workspace's `MIT OR Apache-2.0` license.
