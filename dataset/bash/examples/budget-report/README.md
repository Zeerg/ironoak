# Budget Report

This Bash 3.2+ CLI validates expenses and generates Markdown or TSV reports.
It uses Bash builtins and the local `sort` tool.
The shared library handles integers, labels, paths, and pipe-separated fields.

## Input

Expenses have the exact header `date|category|cents|note`.
Dates use valid Gregorian `YYYY-MM-DD` values. Amounts use integer cents, not floating-point values.
Categories and notes use 1–80 ASCII letters, digits, spaces, periods, underscores, or hyphens.
The first character must be a letter or digit.
Amounts range from 0 to 1,000,000 cents. The selected total cannot exceed 2,000,000,000 cents.
Limits are 10,000 expense records, 32 selected categories, and 4,096 bytes per record.
The CLI validates excluded records too. LF and CRLF input are accepted.

Configuration accepts `currency`, `title`, and `limit_cents` keys.
Use exact `key=value` lines. Empty lines and lines that start with `#` are ignored.
Duplicate keys, unknown keys, and shell expressions are errors. Configuration is never sourced or evaluated.
`--limit-cents` overrides configuration. A zero limit means unlimited.
Reports sort categories with `LC_ALL=C`. The complete input must pass before output starts.

## Run

Run from the workspace root:

```sh
bash dataset/bash/examples/budget-report/budget-report.sh --help
bash dataset/bash/examples/budget-report/budget-report.sh --input dataset/bash/examples/budget-report/fixtures/expenses.psv --config dataset/bash/examples/budget-report/fixtures/report.conf
bash dataset/bash/examples/budget-report/budget-report.sh --input dataset/bash/examples/budget-report/fixtures/expenses.psv --category Tools --format tsv --limit-cents 1000
```

## Check

```sh
bash -n dataset/bash/examples/budget-report/budget-report.sh
bash -n dataset/bash/examples/budget-report/report.bash
bash -n dataset/bash/examples/budget-report/test.sh
bash dataset/bash/examples/budget-report/test.sh
```

Tests compare the complete report fixture. They also check filters, limits, invalid dates, and unsafe configuration text.
Tests create and retain a private temporary directory. They perform no cleanup or host configuration changes.
Exit codes are 0 for success, 1 for invalid data or I/O errors, and 2 for argument errors.
Native checks must run separately from parser coverage checks.

Authored source uses the workspace's `MIT OR Apache-2.0` license.
