#!/usr/bin/env bash
set -e -o pipefail
APP_DIR=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
source "$APP_DIR/../tests/assert.bash"
test_workspace
APP=(bash "$APP_DIR/stock-reconcile.sh")
CATALOG=$APP_DIR/fixtures/catalog.psv
"${APP[@]}" --catalog "$CATALOG" --orders "$APP_DIR/fixtures/orders.psv" > "$TEST_WORK/report.psv"
assert_file "$APP_DIR/fixtures/report.expected.psv" "$TEST_WORK/report.psv"
assert_status 1 "${APP[@]}" --catalog "$CATALOG" --orders "$APP_DIR/fixtures/unknown.psv"
assert_equal '' "$(< "$TEST_WORK/stdout")"
assert_contains 'unknown SKU' "$TEST_WORK/stderr"
assert_status 1 "${APP[@]}" --catalog "$CATALOG" --orders "$APP_DIR/fixtures/duplicate.psv"
assert_contains 'duplicate order' "$TEST_WORK/stderr"
assert_status 1 "${APP[@]}" --catalog "$CATALOG" --orders "$APP_DIR/fixtures/backorder.psv"
assert_equal '' "$(< "$TEST_WORK/stdout")"
"${APP[@]}" --catalog "$CATALOG" --orders "$APP_DIR/fixtures/backorder.psv" --allow-backorder > "$TEST_WORK/backorder.psv"
assert_contains 'PN-1|Pencil|20|21|-1|0|backorder' "$TEST_WORK/backorder.psv"
printf 'order_id|sku|quantity\n' > "$TEST_WORK/no-orders.psv"
"${APP[@]}" --catalog "$CATALOG" --orders "$TEST_WORK/no-orders.psv" --low-stock 20 > "$TEST_WORK/no-orders-report.psv"
assert_contains 'PN-1|Pencil|20|0|20|2500|low' "$TEST_WORK/no-orders-report.psv"
assert_contains 'products=3 orders=0 units=0 remaining_value_cents=6375' "$TEST_WORK/no-orders-report.psv"
printf 'sku|name|stock|unit_cents\nX|Item|1000000|1000000\n' > "$TEST_WORK/overflow.psv"
assert_status 1 "${APP[@]}" --catalog "$TEST_WORK/overflow.psv" --orders "$TEST_WORK/no-orders.psv"
assert_equal '' "$(< "$TEST_WORK/stdout")"
assert_status 2 "${APP[@]}" --catalog "$CATALOG" --orders "$APP_DIR/fixtures/orders.psv" --low-stock '-1'
assert_status 2 "${APP[@]}" --orders
assert_status 0 "${APP[@]}" --help
printf 'stock-reconcile tests complete\n'
