#!/usr/bin/env bash
set -e -o pipefail
APP_DIR=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
source "$APP_DIR/../tests/assert.bash"
test_workspace
APP=(bash "$APP_DIR/parallel-audit.sh")
"${APP[@]}" --manifest "$APP_DIR/fixtures/jobs.psv" --output "$TEST_WORK/serial" --jobs 1 > "$TEST_WORK/serial.txt"
"${APP[@]}" --manifest "$APP_DIR/fixtures/jobs.psv" --output "$TEST_WORK/parallel" --jobs 3 > "$TEST_WORK/parallel.txt"
assert_file "$APP_DIR/fixtures/status.expected.psv" "$TEST_WORK/parallel/status.psv"
assert_file "$TEST_WORK/serial/status.psv" "$TEST_WORK/parallel/status.psv"
assert_file "$TEST_WORK/serial/summary.txt" "$TEST_WORK/parallel/summary.txt"
assert_contains 'jobs=3 succeeded=3 failed=0' "$TEST_WORK/parallel/summary.txt"
assert_status 1 "${APP[@]}" --manifest "$APP_DIR/fixtures/failure.psv" --output "$TEST_WORK/failure" --jobs 2
assert_contains 'empty|nonempty|3|' "$TEST_WORK/failure/status.psv"
assert_contains 'jobs=2 succeeded=1 failed=1' "$TEST_WORK/failure/summary.txt"
assert_contains 'empty input' "$TEST_WORK/failure/empty.err"
cat "$APP_DIR/fixtures/sample.txt" > "$TEST_WORK/sample.txt"
printf 'id|operation|path\nchecksum|cksum|sample.txt\n' > "$TEST_WORK/checksum.psv"
"${APP[@]}" --manifest "$TEST_WORK/checksum.psv" --output "$TEST_WORK/checksum" > "$TEST_WORK/checksum.txt"
EXPECTED_CKSUM=$(cksum < "$TEST_WORK/sample.txt")
assert_contains "checksum|cksum|0|$EXPECTED_CKSUM" "$TEST_WORK/checksum/status.psv"
assert_status 1 "${APP[@]}" --manifest "$APP_DIR/fixtures/jobs.psv" --output "$TEST_WORK/parallel"
assert_file "$APP_DIR/fixtures/status.expected.psv" "$TEST_WORK/parallel/status.psv"
assert_status 1 "${APP[@]}" --manifest "$APP_DIR/fixtures/invalid.psv" --output "$TEST_WORK/invalid"
[[ ! -e $TEST_WORK/invalid ]] || { printf 'Invalid manifest created output\n' >&2; exit 1; }
assert_status 2 "${APP[@]}" --manifest "$APP_DIR/fixtures/jobs.psv" --output "$TEST_WORK/zero" --jobs 0
assert_status 2 "${APP[@]}" --jobs
assert_status 0 "${APP[@]}" --help
printf 'parallel-audit tests complete\n'
