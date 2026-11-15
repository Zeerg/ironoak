# Shared functions for Bash 3.2+. Source this file; do not execute configuration files.

cli_error() {
    printf '%s: %s\n' "${CLI_NAME:-example}" "$*" >&2
    return 1
}

cli_uint() {
    local text=$1 minimum=$2 maximum=$3
    if [[ -z $text || ${#text} -gt 9 || $text == *[!0-9]* ]]; then
        cli_error "expected an integer from $minimum to $maximum: $text"
        return 1
    fi
    CLI_NUMBER=$((10#$text))
    if (( CLI_NUMBER < minimum || CLI_NUMBER > maximum )); then
        cli_error "integer is outside $minimum..$maximum: $text"
        return 1
    fi
}

cli_label() {
    local pattern='^[A-Za-z0-9][A-Za-z0-9_. -]{0,79}$'
    [[ $1 =~ $pattern ]] || cli_error "invalid label: $1"
}

cli_identifier() {
    local pattern='^[A-Za-z0-9][A-Za-z0-9_-]{0,31}$'
    [[ $1 =~ $pattern ]] || cli_error "invalid identifier: $1"
}

cli_path() {
    if [[ -z $1 || $1 == *$'\n'* || $1 == *$'\r'* || $1 == *'|'* ]]; then
        cli_error 'invalid path'
        return 1
    fi
    case $1 in
        /*) CLI_PATH=$1 ;;
        *) CLI_PATH=./$1 ;;
    esac
}

cli_input() {
    [[ -f $1 && -r $1 ]] || cli_error "input is not a readable regular file: $1"
}

cli_psv_fields() {
    local line=$1 expected=$2 bars
    if (( ${#line} > 4096 )) || [[ $line == *$'\r'* ]]; then
        cli_error 'record is too long or contains a CR byte'
        return 1
    fi
    bars=${line//[!|]/}
    if (( ${#bars} != expected - 1 )); then
        cli_error "expected $expected pipe-separated fields"
        return 1
    fi
    CLI_FIELDS=()
    IFS='|' read -r -a CLI_FIELDS <<< "$line"
    [[ ${#CLI_FIELDS[@]} -eq $expected ]] || cli_error 'empty final field'
}
