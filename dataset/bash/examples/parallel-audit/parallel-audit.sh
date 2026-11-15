#!/usr/bin/env bash
set -e -o pipefail
export LC_ALL=C
APP_DIR=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
source "$APP_DIR/../lib/common.bash"
source "$APP_DIR/jobs.bash"
CLI_NAME=parallel-audit

audit_help() {
    printf '%s\n' \
        'Usage: parallel-audit.sh --manifest FILE --output NEW_DIRECTORY [--jobs 1..8]' \
        'Operations: lines, words, cksum, nonempty. No command strings are executed.' \
        'The output parent must exist. Logs and statuses remain after failures.'
}

audit_main() {
    local manifest='' output='' parallel=2
    while (( $# > 0 )); do
        case $1 in
            --help) audit_help; return 0 ;;
            --manifest|--output|--jobs)
                (( $# >= 2 )) || { cli_error "missing value for $1"; return 2; }
                case $1 in
                    --manifest) cli_path "$2" || return 2; manifest=$CLI_PATH ;;
                    --output) cli_path "$2" || return 2; output=$CLI_PATH ;;
                    --jobs) cli_uint "$2" 1 8 || return 2; parallel=$CLI_NUMBER ;;
                esac
                shift 2 ;;
            *) cli_error "unknown argument: $1"; return 2 ;;
        esac
    done
    [[ -n $manifest && -n $output ]] || { audit_help >&2; return 2; }
    audit_load "$manifest" || return 1
    # mkdir fails if the output already exists. Never reuse another run's files.
    (umask 077; mkdir "$output") || { cli_error 'cannot create a new output directory'; return 1; }
    AUDIT_OUTPUT=$output
    audit_run "$parallel"
}

audit_main "$@"
