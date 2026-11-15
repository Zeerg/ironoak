#!/usr/bin/env bash
set -e -o pipefail
export LC_ALL=C
APP_DIR=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
source "$APP_DIR/../lib/common.bash"
source "$APP_DIR/inventory.bash"
CLI_NAME=stock-reconcile

stock_help() {
    printf '%s\n' \
        'Usage: stock-reconcile.sh --catalog FILE --orders FILE [--low-stock N]' \
        '                          [--allow-backorder] [--help]' \
        'Reports follow catalog order. Stock and money use integer units.'
}

stock_main() {
    local catalog='' orders='' threshold=5 allow_backorder=no
    while (( $# > 0 )); do
        case $1 in
            --help) stock_help; return 0 ;;
            --allow-backorder) allow_backorder=yes; shift ;;
            --catalog|--orders|--low-stock)
                (( $# >= 2 )) || { cli_error "missing value for $1"; return 2; }
                case $1 in
                    --catalog) cli_path "$2" || return 2; catalog=$CLI_PATH ;;
                    --orders) cli_path "$2" || return 2; orders=$CLI_PATH ;;
                    --low-stock) cli_uint "$2" 0 1000000 || return 2; threshold=$CLI_NUMBER ;;
                esac
                shift 2 ;;
            *) cli_error "unknown argument: $1"; return 2 ;;
        esac
    done
    [[ -n $catalog && -n $orders ]] || { stock_help >&2; return 2; }
    stock_catalog "$catalog" || return 1
    stock_orders "$orders" "$allow_backorder" || return 1
    stock_valuation || return 1
    stock_render "$threshold"
}

stock_main "$@"
