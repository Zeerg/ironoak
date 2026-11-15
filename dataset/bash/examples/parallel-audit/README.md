# Parallel Audit

This Bash 3.2+ CLI runs bounded file checks and records every child exit status.
It uses Bash builtins and local `awk`, `wc`, `cksum`, `mkdir`, and `cat` tools.
It does not execute command strings, load plugins, or use the network.

## Jobs

A manifest has the exact header `id|operation|path`.
IDs use 1–32 ASCII letters, digits, underscores, or hyphens. The first character must be alphanumeric.
Paths are relative to the manifest directory. Parent traversal and absolute paths are invalid.
Inputs must be readable regular files of at most 1 MiB.
Paths cannot contain pipes, CR bytes, or newline bytes. Records have a 4,096-byte limit.
The manifest has at most 128 unique jobs. The CLI validates every job before creating output.

| Operation | Result |
| --- | --- |
| `lines` | Record count, including a final line without LF |
| `words` | Whitespace-separated word count |
| `cksum` | Portable CRC and byte count |
| `nonempty` | `nonempty`, or exit status 3 for an empty input |

The CLI starts batches of one to eight jobs. It records each exact child PID and calls `wait` for that PID.
It writes statuses in manifest order, not completion order.
INT and TERM handlers stop and wait for recorded children. They keep all logs.
The fixed operations and file-size limit bound the work. The CLI has no retry or polling loop.
The CLI assumes that inputs do not change during the run.

## Run

Run from the workspace root. The output directory must not exist.

```sh
mkdir -p artifacts/dataset-build/bash
bash dataset/bash/examples/parallel-audit/parallel-audit.sh --help
bash dataset/bash/examples/parallel-audit/parallel-audit.sh --manifest dataset/bash/examples/parallel-audit/fixtures/jobs.psv --output artifacts/dataset-build/bash/audit-example --jobs 3
cat artifacts/dataset-build/bash/audit-example/status.psv
cat artifacts/dataset-build/bash/audit-example/summary.txt
```

Choose another new output name for a later run.
The new directory has private permissions. Each job has separate `.out` and `.err` logs.
Existing directories and files are never reused or deleted.

## Check

```sh
bash -n dataset/bash/examples/parallel-audit/parallel-audit.sh
bash -n dataset/bash/examples/parallel-audit/jobs.bash
bash -n dataset/bash/examples/parallel-audit/test.sh
bash dataset/bash/examples/parallel-audit/test.sh
```

Tests compare serial and parallel results. They also check failure statuses, invalid jobs, and output collision safety.
Tests create and retain a private temporary directory. They perform no destructive cleanup.
Exit codes are 0 for all jobs passing, 1 for job or data errors, 2 for argument errors, and 130 for interruption.
Native checks must run separately from parser coverage checks.

Authored source uses the workspace's `MIT OR Apache-2.0` license.
