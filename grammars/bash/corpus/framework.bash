function check_status {
    if [ "$?" -eq 0 ]; then
        printf '%s\n' ok
    fi
}

function with_parens() {
    echo "${HOME:-/tmp}"
}

function check-count {
    [[ "$1" -lt 10 && "$1" -ge 0 ]]
}

check_status

printf '%s\n' "${HOME-default}" "${HOME:=/tmp}" "${HOME:+set}" "${HOME?missing}"
printf '%s\n' "${#HOME}" "${HOME:1:2}" "${HOME/foo/bar}" "${items[0]}"
printf '%s\n' "${NVM_DIR:-}"
printf '%s\n' "${items[COMP_CWORD]}" "${items[@]}" "${#items[@]}"
printf '%s\n' "${COMP_WORDBREAKS/\:/}" "${HOME%/*}" "${HOME##*/}"
printf '%s\n' "${COMP_WORDS[COMP_CWORD - 1]}" "${completions[@]##complete -* * -}"
printf '%s\n' $'line\nvalue'

value=pre"${HOME:-${ROOT:-"/tmp root"}}"'suffix'$(printf '%s' tail)
printf '%s\n' "${items[$index]:-$(echo "${OTHER:-ready}")}" a"b"'c' "${path//old/$new}" "a"#suffix ${HOME}#tail

count=$((1 + 2 * 3))
mixed=$((((${duration:-${SECONDS}} - 1) % 12) + 144))
if ((count >= 1 && count < 20)); then ((count += 1)); fi
for ((i = 0; i < ${#values[@]}; ++i)); do echo "${values[$((i + 1))]}"; done
prefix="${!BASH_IT@}"; slice="${value:${offset}:2}"
local_value=base=$COLUMNS
select item in first second; do echo "$item"; done
[ ! -f "$HOME/file" ]
[[ "$value" == *= ]]
[[ "$value" =~ ^([[:alnum:]_]+|${name:-$(printf '%s' other)})$ ]]
[[ "$value" == @(${pattern}|+(other|last)) && $first < $second ]]
index_value=${values[$RANDOM % ${#values[@]}]}
function inspect-subshell() ( echo "$HOME"; )

if [[ -d "$HOME" ]]; then
    printf '%s\n' available
fi

if [[ "$BASH_VERSION" != '' ]]; then
    printf '%s\n' version
fi

if [[ -s "$HOME/.bashrc" ]]; then
    printf '%s\n' sized
fi

if [[ -r "$HOME/.bashrc" ]]; then
    printf '%s\n' readable
fi

if [[ -x "$HOME/bin/tool" && "$HOME" ]]; then
    printf '%s\n' executable
fi

if [[ source.txt -nt output.txt ]]; then
    printf '%s\n' newer
fi

if [[ -x "$HOME/bin/tool" &&
    "$HOME" ]]; then
    printf '%s\n' multiline_test
fi

printf '%s\n' "^origin$"

if [ "$status" = ready ] && [ "$status" != failed ]; then
    printf '%s\n' ordinary_test
fi

if [[ -d "$HOME" || -e /tmp && ! -z "$HOME" ]]; then
    printf '%s\n' test_precedence
fi

if [[ -d "$HOME" && -s "$HOME/.bashrc" ]]; then
    printf '%s\n' combined
fi

case "$status" in
    success) printf '%s\n' ok ;;
    *) printf '%s\n' failed ;;
esac

case "$status" in
    (ready|success)
        printf '%s\n' first
        printf '%s\n' second;
        ;;
    skip) ;;
esac

function example.name() {
    printf '%s\n' dotted
}

output=$(printf '%s\n' first | head -n 1)
echo $(printf '%s\n' second)
output=$(echo $(printf '%s\n' nested))
output="$(printf '%s\n' quoted | head -n 1)"
echo "$(printf '%s\n' quoted)"

COMPREPLY=()
commands=(first "second value" $(printf '%s\n' third))
commands=(
    first
    second
)

scm_prompt+='%F{blue}'
codes+=(green yellow)
codes+=("blue value" $(printf '%s\n' nested))
output+=$(printf '%s\n' appended)
output+="$(printf '%s\n' quoted_appended)"

if [[ -e $(command -v bash) ]]; then
    printf '%s\n' found
fi

source <(printf '%s\n' commands)
read -r line <<< "$HOME"
printf '%s\n' "${items[$index]}"
for item; do
    printf '%s\n' "$item"
done
