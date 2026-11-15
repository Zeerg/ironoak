budget_config() {
    local path=$1 line key value number=0 seen='|'
    BUDGET_CURRENCY=USD
    BUDGET_TITLE='Expense report'
    BUDGET_LIMIT=0
    [[ -n $path ]] || return 0
    cli_input "$path" || return 1
    while IFS= read -r line || [[ -n $line ]]; do
        number=$((number + 1))
        (( number <= 100 )) || { cli_error 'config exceeds 100 lines'; return 1; }
        line=${line%$'\r'}
        [[ -n $line && $line != \#* ]] || continue
        if [[ $line != *=* || ${#line} -gt 256 ]]; then
            cli_error "invalid config line $number"
            return 1
        fi
        key=${line%%=*}
        value=${line#*=}
        case $key in
            currency|title|limit_cents) ;;
            *) cli_error "unknown config key: $key"; return 1 ;;
        esac
        [[ $seen != *"|$key|"* ]] || { cli_error "duplicate config key: $key"; return 1; }
        seen=$seen$key'|'
        case $key in
            currency)
                [[ $value =~ ^[A-Z][A-Z][A-Z]$ ]] || { cli_error 'currency needs three uppercase letters'; return 1; }
                BUDGET_CURRENCY=$value ;;
            title) cli_label "$value" || return 1; BUDGET_TITLE=$value ;;
            limit_cents) cli_uint "$value" 0 999999999 || return 1; BUDGET_LIMIT=$CLI_NUMBER ;;
        esac
    done < "$path"
}

budget_date() {
    local value=$1 year month day maximum
    local pattern='^[0-9]{4}-[0-9]{2}-[0-9]{2}$'
    [[ $value =~ $pattern ]] || { cli_error "invalid date: $value"; return 1; }
    year=$((10#${value:0:4}))
    month=$((10#${value:5:2}))
    day=$((10#${value:8:2}))
    (( year >= 1 && month >= 1 && month <= 12 && day >= 1 )) || { cli_error "invalid date: $value"; return 1; }
    case $month in
        4|6|9|11) maximum=30 ;;
        2)
            maximum=28
            if (( year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) )); then maximum=29; fi ;;
        *) maximum=31 ;;
    esac
    (( day <= maximum )) || cli_error "invalid date: $value"
}

budget_load() {
    local path=$1 selected=$2 line number=0 category amount index found
    BUDGET_CATEGORIES=()
    BUDGET_TOTALS=()
    BUDGET_RECORDS=0
    BUDGET_TOTAL=0
    cli_input "$path" || return 1
    while IFS= read -r line || [[ -n $line ]]; do
        number=$((number + 1))
        (( number <= 10001 )) || { cli_error 'input exceeds 10000 records'; return 1; }
        line=${line%$'\r'}
        if (( number == 1 )); then
            [[ $line == 'date|category|cents|note' ]] || { cli_error 'invalid expense header'; return 1; }
            continue
        fi
        cli_psv_fields "$line" 4 || return 1
        budget_date "${CLI_FIELDS[0]}" || return 1
        category=${CLI_FIELDS[1]}
        cli_label "$category" || return 1
        cli_uint "${CLI_FIELDS[2]}" 0 1000000 || return 1
        amount=$CLI_NUMBER
        cli_label "${CLI_FIELDS[3]}" || return 1
        [[ -z $selected || $selected == "$category" ]] || continue
        (( BUDGET_TOTAL <= 2000000000 - amount )) || { cli_error 'total exceeds 2000000000 cents'; return 1; }
        BUDGET_RECORDS=$((BUDGET_RECORDS + 1))
        BUDGET_TOTAL=$((BUDGET_TOTAL + amount))
        found=-1
        for ((index=0; index<${#BUDGET_CATEGORIES[@]}; index++)); do
            if [[ ${BUDGET_CATEGORIES[index]} == "$category" ]]; then found=$index; break; fi
        done
        if (( found < 0 )); then
            (( ${#BUDGET_CATEGORIES[@]} < 32 )) || { cli_error 'more than 32 categories'; return 1; }
            BUDGET_CATEGORIES+=("$category")
            BUDGET_TOTALS+=("$amount")
        else
            BUDGET_TOTALS[found]=$((BUDGET_TOTALS[found] + amount))
        fi
    done < "$path"
    (( number > 0 )) || cli_error 'empty expense input'
}

budget_rows() {
    local format=$1 index
    for ((index=0; index<${#BUDGET_CATEGORIES[@]}; index++)); do
        if [[ $format == markdown ]]; then
            printf '| %s | %s |\n' "${BUDGET_CATEGORIES[index]}" "${BUDGET_TOTALS[index]}"
        else
            printf '%s\t%s\n' "${BUDGET_CATEGORIES[index]}" "${BUDGET_TOTALS[index]}"
        fi
    done | LC_ALL=C sort
}

budget_render() {
    local format=$1 state=within
    if (( BUDGET_LIMIT > 0 && BUDGET_TOTAL > BUDGET_LIMIT )); then state=over; fi
    if (( BUDGET_LIMIT == 0 )); then state=unlimited; fi
    if [[ $format == markdown ]]; then
        printf '# %s\n\nCurrency: %s\nRecords: %s\nTotal cents: %s\nLimit cents: %s\nStatus: %s\n\n' \
            "$BUDGET_TITLE" "$BUDGET_CURRENCY" "$BUDGET_RECORDS" "$BUDGET_TOTAL" "$BUDGET_LIMIT" "$state"
        printf '| Category | Cents |\n| --- | ---: |\n'
    else
        printf 'currency\t%s\nrecords\t%s\ntotal_cents\t%s\nlimit_cents\t%s\nstatus\t%s\n\ncategory\tcents\n' \
            "$BUDGET_CURRENCY" "$BUDGET_RECORDS" "$BUDGET_TOTAL" "$BUDGET_LIMIT" "$state"
    fi
    budget_rows "$format"
}
