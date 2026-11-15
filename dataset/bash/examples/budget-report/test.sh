#!/usr/bin/env bash
set -e -o pipefail
APP_DIR=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
source "$APP_DIR/../tests/assert.bash"
test_workspace
APP=(bash "$APP_DIR/budget-report.sh")
"${APP[@]}" --input "$APP_DIR/fixtures/expenses.psv" --config "$APP_DIR/fixtures/report.conf" > "$TEST_WORK/report.md"
assert_file "$APP_DIR/fixtures/report.expected.md" "$TEST_WORK/report.md"
"${APP[@]}" --input "$APP_DIR/fixtures/expenses.psv" --config "$APP_DIR/fixtures/report.conf" --category Tools --format tsv --limit-cents 1000 > "$TEST_WORK/tools.tsv"
assert_contains $'records\t2' "$TEST_WORK/tools.tsv"
assert_contains $'total_cents\t2550' "$TEST_WORK/tools.tsv"
assert_contains $'status\tover' "$TEST_WORK/tools.tsv"
assert_status 0 "${APP[@]}" --help
assert_status 2 "${APP[@]}" --input
assert_status 2 "${APP[@]}" --input "$APP_DIR/fixtures/expenses.psv" --format html
assert_status 2 "${APP[@]}" --input "$APP_DIR/fixtures/expenses.psv" --limit-cents '1+2'
assert_status 1 "${APP[@]}" --input "$APP_DIR/fixtures/invalid.psv"
assert_equal '' "$(< "$TEST_WORK/stdout")"
assert_status 1 "${APP[@]}" --input "$APP_DIR/fixtures/expenses.psv" --config "$APP_DIR/fixtures/invalid.conf"
printf 'title=$(printf injected)\n' > "$TEST_WORK/data-only.conf"
assert_status 1 "${APP[@]}" --input "$APP_DIR/fixtures/expenses.psv" --config "$TEST_WORK/data-only.conf"
assert_status 1 "${APP[@]}" --input "$APP_DIR/fixtures/expenses.psv" --config "$APP_DIR/fixtures/duplicate.conf"
printf 'date|category|cents|note\n' > "$TEST_WORK/empty.psv"
"${APP[@]}" --input "$TEST_WORK/empty.psv" > "$TEST_WORK/empty.md"
assert_contains 'Records: 0' "$TEST_WORK/empty.md"
printf 'budget-report tests complete\n'
