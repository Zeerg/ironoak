#!/usr/bin/env bash
set -e -o pipefail
export LC_ALL=C
APP_DIR=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
source "$APP_DIR/../lib/common.bash"
source "$APP_DIR/report.bash"
CLI_NAME=budget-report

budget_help() {
    printf '%s\n' \
        'Usage: budget-report.sh --input FILE [--config FILE]' \
        '                        [--category NAME] [--format markdown|tsv]' \
        '                        [--limit-cents N] [--help]' \
        'Configuration is key=value data. It is never executed.'
}

budget_main() {
    local input='' config='' category='' format=markdown limit=''
    while (( $# > 0 )); do
        case $1 in
            --help) budget_help; return 0 ;;
            --input|--config|--category|--format|--limit-cents)
                (( $# >= 2 )) || { cli_error "missing value for $1"; return 2; }
                case $1 in
                    --input) cli_path "$2" || return 2; input=$CLI_PATH ;;
                    --config) cli_path "$2" || return 2; config=$CLI_PATH ;;
                    --category) cli_label "$2" || return 2; category=$2 ;;
                    --format) format=$2 ;;
                    --limit-cents) cli_uint "$2" 0 999999999 || return 2; limit=$CLI_NUMBER ;;
                esac
                shift 2 ;;
            *) cli_error "unknown argument: $1"; return 2 ;;
        esac
    done
    [[ -n $input && ( $format == markdown || $format == tsv ) ]] || { budget_help >&2; return 2; }
    budget_config "$config" || return 1
    if [[ -n $limit ]]; then BUDGET_LIMIT=$limit; fi
    budget_load "$input" "$category" || return 1
    budget_render "$format"
}

budget_main "$@"
