# Log Query

This portable C11 application filters CSV logs and calculates streaming statistics.
It uses only the C11 standard library. It does not use network services or platform-specific APIs.

## Data and behavior

Input needs this exact five-column header:

```text
timestamp,level,service,duration_ms,message
```

Timestamps use UTC `YYYY-MM-DDTHH:MM:SSZ` with valid Gregorian dates from year 0001.
Leap seconds and time-zone offsets are not supported.
Levels are `DEBUG`, `INFO`, `WARN`, and `ERROR` in increasing order.
Service names have 1–63 ASCII letters, digits, periods, underscores, or hyphens.
Durations are integers from 0 to 1,000,000 milliseconds. Messages must not be empty.

The reusable CSV reader accepts quoted commas, doubled quotes, quoted newlines, LF, and CRLF.
It rejects NUL bytes, malformed quoting, bare CR separators, and excess fields.
Limits are eight fields, 255 bytes per field, 8,192 bytes per record, and 1,000,000 data records.
The query checks every record, including records that filters exclude.
All filters combine. Time bounds are inclusive. Output preserves input order.

CSV output quotes every field. Statistics include count, total, minimum, maximum, mean, and level counts.
Empty results have zero statistics. Mean duration has three decimal places.
Statistics detect integer overflow before an update.

## Build and test

Run from the workspace root:

```sh
cmake -S dataset/c/examples/log-query -B artifacts/dataset-build/log-query -DCMAKE_BUILD_TYPE=Debug
cmake --build artifacts/dataset-build/log-query
ctest --test-dir artifacts/dataset-build/log-query --output-on-failure
```

Authored targets use strict warnings as errors.
Tests cover CSV limits and round-trip, invalid dates, filters, empty statistics, and overflow.
CTest also runs fixture queries and an invalid fixture. Each test has a ten-second timeout.

## Use

```sh
artifacts/dataset-build/log-query/log-query --help
artifacts/dataset-build/log-query/log-query --input dataset/c/examples/log-query/fixtures/events.csv --min-level WARN --stats
artifacts/dataset-build/log-query/log-query --input dataset/c/examples/log-query/fixtures/events.csv --service api --contains retry
artifacts/dataset-build/log-query/log-query --input dataset/c/examples/log-query/fixtures/events.csv --since 2024-02-29T12:02:00Z --until 2024-02-29T12:04:00Z --stats
artifacts/dataset-build/log-query/log-query --input dataset/c/examples/log-query/fixtures/events.csv --min-level WARN --stats > artifacts/dataset-build/log-query/warnings.txt
diff -u dataset/c/examples/log-query/fixtures/warnings.expected.txt artifacts/dataset-build/log-query/warnings.txt
```

Exit codes are 0 for success, 1 for input or output errors, and 2 for command syntax errors.
A later invalid record can leave partial CSV output. Check the exit code before using that output.
Statistics appear only after the complete input passes validation.
Native checks must run separately from parser coverage checks.

Authored source uses the workspace's `MIT OR Apache-2.0` license.
