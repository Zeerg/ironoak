# Stock Reconcile

This Bash 3.2+ CLI joins product and order records and calculates remaining stock value.
The application uses Bash builtins. Tests also use `diff` and `mktemp`.
It does not change input files or contact a service.

## Input and rules

Catalog input needs the exact header `sku|name|stock|unit_cents`.
Order input needs the exact header `order_id|sku|quantity`.
Both inputs accept LF and CRLF. Each record has a 4,096-byte limit.
IDs use 1–32 ASCII letters, digits, underscores, or hyphens. The first character must be alphanumeric.
Product names use the shared label rules: 1–80 ASCII letters, digits, spaces, periods, underscores, or hyphens.
The first character must be a letter or digit.

Stock and unit prices range from 0 to 1,000,000. Quantities range from 1 to 1,000,000.
The catalog holds at most 256 products. Orders hold at most 2,000 records.
SKUs and order IDs must be unique in their respective inputs.
Multiple different orders may reference the same SKU. Unknown SKUs are errors.
The CLI rejects insufficient stock unless `--allow-backorder` is present.

Reports preserve catalog order. `--low-stock` controls the inclusive low-stock threshold.
Backorders have negative remaining units and zero remaining stock value.
Money uses integer cents. Product values, total values, and ordered units have a 2,000,000,000 limit.
The CLI checks limits before multiplication or addition. It validates all data before it writes the report.

## Run

Run from the workspace root:

```sh
bash dataset/bash/examples/stock-reconcile/stock-reconcile.sh --help
bash dataset/bash/examples/stock-reconcile/stock-reconcile.sh --catalog dataset/bash/examples/stock-reconcile/fixtures/catalog.psv --orders dataset/bash/examples/stock-reconcile/fixtures/orders.psv
bash dataset/bash/examples/stock-reconcile/stock-reconcile.sh --catalog dataset/bash/examples/stock-reconcile/fixtures/catalog.psv --orders dataset/bash/examples/stock-reconcile/fixtures/backorder.psv --allow-backorder --low-stock 10
```

The report includes product rows and one summary line.
It is a report format, not another catalog input.
An order file with only its header is valid and leaves stock unchanged.

## Check

```sh
bash -n dataset/bash/examples/stock-reconcile/stock-reconcile.sh
bash -n dataset/bash/examples/stock-reconcile/inventory.bash
bash -n dataset/bash/examples/stock-reconcile/test.sh
bash dataset/bash/examples/stock-reconcile/test.sh
```

Tests compare the complete report fixture. They also check duplicates, unknown SKUs, backorders, zero orders, and value limits.
Tests create and retain a private temporary directory. They perform no destructive cleanup.
Exit codes are 0 for success, 1 for invalid data or I/O errors, and 2 for argument errors.
Native checks must run separately from parser coverage checks.

Authored source uses the workspace's `MIT OR Apache-2.0` license.
