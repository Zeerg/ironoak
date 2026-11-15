stock_catalog() {
    local path=$1 line number=0 sku index stock price
    STOCK_SKUS=()
    STOCK_NAMES=()
    STOCK_START=()
    STOCK_PRICES=()
    STOCK_ORDERED=()
    cli_input "$path" || return 1
    while IFS= read -r line || [[ -n $line ]]; do
        number=$((number + 1))
        (( number <= 257 )) || { cli_error 'catalog exceeds 256 products'; return 1; }
        line=${line%$'\r'}
        if (( number == 1 )); then
            [[ $line == 'sku|name|stock|unit_cents' ]] || { cli_error 'invalid catalog header'; return 1; }
            continue
        fi
        cli_psv_fields "$line" 4 || return 1
        sku=${CLI_FIELDS[0]}
        cli_identifier "$sku" || return 1
        cli_label "${CLI_FIELDS[1]}" || return 1
        for index in "${STOCK_SKUS[@]}"; do
            [[ $index != "$sku" ]] || { cli_error "duplicate SKU: $sku"; return 1; }
        done
        cli_uint "${CLI_FIELDS[2]}" 0 1000000 || return 1
        stock=$CLI_NUMBER
        cli_uint "${CLI_FIELDS[3]}" 0 1000000 || return 1
        price=$CLI_NUMBER
        if (( price > 0 && stock > 2000000000 / price )); then
            cli_error "stock value exceeds 2000000000 cents: $sku"
            return 1
        fi
        STOCK_SKUS+=("$sku")
        STOCK_NAMES+=("${CLI_FIELDS[1]}")
        STOCK_START+=("$stock")
        STOCK_PRICES+=("$price")
        STOCK_ORDERED+=(0)
    done < "$path"
    (( number > 1 )) || cli_error 'catalog needs at least one product'
}

stock_orders() {
    local path=$1 allow_backorder=$2 line number=0 order sku quantity index found existing
    local order_ids=()
    STOCK_ORDERS=0
    STOCK_UNITS=0
    cli_input "$path" || return 1
    while IFS= read -r line || [[ -n $line ]]; do
        number=$((number + 1))
        (( number <= 2001 )) || { cli_error 'orders exceed 2000 records'; return 1; }
        line=${line%$'\r'}
        if (( number == 1 )); then
            [[ $line == 'order_id|sku|quantity' ]] || { cli_error 'invalid order header'; return 1; }
            continue
        fi
        cli_psv_fields "$line" 3 || return 1
        order=${CLI_FIELDS[0]}
        sku=${CLI_FIELDS[1]}
        cli_identifier "$order" || return 1
        cli_identifier "$sku" || return 1
        for existing in "${order_ids[@]}"; do
            [[ $existing != "$order" ]] || { cli_error "duplicate order: $order"; return 1; }
        done
        cli_uint "${CLI_FIELDS[2]}" 1 1000000 || return 1
        quantity=$CLI_NUMBER
        found=-1
        for ((index=0; index<${#STOCK_SKUS[@]}; index++)); do
            if [[ ${STOCK_SKUS[index]} == "$sku" ]]; then found=$index; break; fi
        done
        (( found >= 0 )) || { cli_error "unknown SKU: $sku"; return 1; }
        (( STOCK_UNITS <= 2000000000 - quantity )) || { cli_error 'ordered units exceed 2000000000'; return 1; }
        STOCK_ORDERED[found]=$((STOCK_ORDERED[found] + quantity))
        if [[ $allow_backorder == no ]] && (( STOCK_ORDERED[found] > STOCK_START[found] )); then
            cli_error "insufficient stock: $sku"
            return 1
        fi
        order_ids+=("$order")
        STOCK_ORDERS=$((STOCK_ORDERS + 1))
        STOCK_UNITS=$((STOCK_UNITS + quantity))
    done < "$path"
    (( number > 0 )) || cli_error 'empty order input'
}

stock_valuation() {
    local index remaining value
    STOCK_VALUE=0
    for ((index=0; index<${#STOCK_SKUS[@]}; index++)); do
        remaining=$((STOCK_START[index] - STOCK_ORDERED[index]))
        if (( remaining < 0 )); then remaining=0; fi
        # Product bounds were checked before this multiplication.
        value=$((remaining * STOCK_PRICES[index]))
        (( STOCK_VALUE <= 2000000000 - value )) || { cli_error 'remaining value exceeds 2000000000 cents'; return 1; }
        STOCK_VALUE=$((STOCK_VALUE + value))
    done
}

stock_render() {
    local threshold=$1 index remaining state value
    printf 'sku|name|start|ordered|remaining|value_cents|state\n'
    for ((index=0; index<${#STOCK_SKUS[@]}; index++)); do
        remaining=$((STOCK_START[index] - STOCK_ORDERED[index]))
        state=ok
        value=0
        if (( remaining < 0 )); then
            state=backorder
        else
            value=$((remaining * STOCK_PRICES[index]))
            if (( remaining <= threshold )); then state=low; fi
        fi
        printf '%s|%s|%s|%s|%s|%s|%s\n' "${STOCK_SKUS[index]}" "${STOCK_NAMES[index]}" \
            "${STOCK_START[index]}" "${STOCK_ORDERED[index]}" "$remaining" "$value" "$state"
    done
    printf 'products=%s orders=%s units=%s remaining_value_cents=%s\n' \
        "${#STOCK_SKUS[@]}" "$STOCK_ORDERS" "$STOCK_UNITS" "$STOCK_VALUE"
}
