audit_load() {
    local manifest=$1 base line number=0 id operation relative existing size
    AUDIT_IDS=()
    AUDIT_OPERATIONS=()
    AUDIT_PATHS=()
    base=${manifest%/*}
    cli_input "$manifest" || return 1
    while IFS= read -r line || [[ -n $line ]]; do
        number=$((number + 1))
        (( number <= 129 )) || { cli_error 'manifest exceeds 128 jobs'; return 1; }
        line=${line%$'\r'}
        if (( number == 1 )); then
            [[ $line == 'id|operation|path' ]] || { cli_error 'invalid job header'; return 1; }
            continue
        fi
        cli_psv_fields "$line" 3 || return 1
        id=${CLI_FIELDS[0]}
        operation=${CLI_FIELDS[1]}
        relative=${CLI_FIELDS[2]}
        cli_identifier "$id" || return 1
        for existing in "${AUDIT_IDS[@]}"; do
            [[ $existing != "$id" ]] || { cli_error "duplicate job: $id"; return 1; }
        done
        case $operation in
            lines|words|cksum|nonempty) ;;
            *) cli_error "unsupported operation: $operation"; return 1 ;;
        esac
        case $relative in
            ''|/*|..|../*|*/../*|*/..) cli_error 'job paths must stay below the manifest directory'; return 1 ;;
        esac
        cli_path "$base/$relative" || return 1
        cli_input "$CLI_PATH" || return 1
        size=$(wc -c < "$CLI_PATH") || { cli_error 'cannot measure input'; return 1; }
        read -r size <<< "$size"
        cli_uint "$size" 0 1048576 || return 1
        AUDIT_IDS+=("$id")
        AUDIT_OPERATIONS+=("$operation")
        AUDIT_PATHS+=("$CLI_PATH")
    done < "$manifest"
    (( number > 1 )) || cli_error 'manifest needs at least one job'
}

audit_execute() {
    local operation=$1 path=$2 value
    case $operation in
        lines) awk 'END { print NR + 0 }' "$path" ;;
        words)
            value=$(wc -w < "$path") || return 1
            read -r value <<< "$value"
            printf '%s\n' "$value" ;;
        cksum) cksum < "$path" ;;
        nonempty)
            if [[ -s $path ]]; then
                printf 'nonempty\n'
            else
                printf 'empty input\n' >&2
                return 3
            fi ;;
    esac
}

audit_stop_children() {
    local pid
    for pid in "${AUDIT_PIDS[@]}"; do
        [[ -n $pid ]] || continue
        kill -TERM "$pid" 2>/dev/null || :
    done
    for pid in "${AUDIT_PIDS[@]}"; do
        [[ -n $pid ]] || continue
        wait "$pid" 2>/dev/null || :
    done
    AUDIT_PIDS=()
}

audit_interrupt() {
    trap - INT TERM EXIT
    audit_stop_children
    printf 'parallel-audit: interrupted; logs remain in %s\n' "$AUDIT_OUTPUT" >&2
    exit 130
}

audit_run() {
    local parallel=$1 start offset index slot status result succeeded=0 failed=0
    local count=${#AUDIT_IDS[@]}
    AUDIT_PIDS=()
    AUDIT_INDICES=()
    trap audit_interrupt INT TERM
    trap audit_stop_children EXIT
    printf 'id|operation|status|result\n' > "$AUDIT_OUTPUT/status.psv"
    # A batch contains at most eight children. Wait for each exact child PID.
    for ((start=0; start<count; start+=parallel)); do
        AUDIT_PIDS=()
        AUDIT_INDICES=()
        for ((offset=0; offset<parallel && start+offset<count; offset++)); do
            index=$((start + offset))
            (trap - INT TERM EXIT; audit_execute "${AUDIT_OPERATIONS[index]}" "${AUDIT_PATHS[index]}") \
                > "$AUDIT_OUTPUT/${AUDIT_IDS[index]}.out" \
                2> "$AUDIT_OUTPUT/${AUDIT_IDS[index]}.err" &
            AUDIT_PIDS+=("$!")
            AUDIT_INDICES+=("$index")
        done
        for ((slot=0; slot<${#AUDIT_PIDS[@]}; slot++)); do
            status=0
            wait "${AUDIT_PIDS[slot]}" || status=$?
            AUDIT_PIDS[slot]=''
            index=${AUDIT_INDICES[slot]}
            if (( status == 0 )); then succeeded=$((succeeded + 1)); else failed=$((failed + 1)); fi
            result=$(< "$AUDIT_OUTPUT/${AUDIT_IDS[index]}.out")
            printf '%s|%s|%s|%s\n' "${AUDIT_IDS[index]}" "${AUDIT_OPERATIONS[index]}" "$status" "$result" \
                >> "$AUDIT_OUTPUT/status.psv"
        done
    done
    printf 'jobs=%s succeeded=%s failed=%s\n' "$count" "$succeeded" "$failed" > "$AUDIT_OUTPUT/summary.txt"
    cat "$AUDIT_OUTPUT/status.psv" "$AUDIT_OUTPUT/summary.txt"
    trap - INT TERM EXIT
    (( failed == 0 ))
}
