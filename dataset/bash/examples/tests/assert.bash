# Test output remains in a private directory for inspection.

test_workspace() {
    local base=${DATASET_TEST_TMP_ROOT:-${TMPDIR:-/tmp}}
    [[ -d $base && -w $base ]] || { printf 'Invalid test directory: %s\n' "$base" >&2; exit 1; }
    TEST_WORK=$(mktemp -d "$base/dataset-bash.XXXXXX") || exit 1
    printf 'Test files: %s\n' "$TEST_WORK" >&2
}

assert_equal() {
    [[ $1 == "$2" ]] || { printf 'Expected <%s>, got <%s>\n' "$1" "$2" >&2; exit 1; }
}

assert_file() {
    diff -u "$1" "$2" || { printf 'File comparison failed\n' >&2; exit 1; }
}

assert_contains() {
    local content
    content=$(< "$2")
    [[ $content == *"$1"* ]] || { printf 'Missing text: %s\n' "$1" >&2; exit 1; }
}

assert_status() {
    local expected=$1 actual=0
    shift
    "$@" > "$TEST_WORK/stdout" 2> "$TEST_WORK/stderr" || actual=$?
    assert_equal "$expected" "$actual"
}
