case x in x) printf yes; esac
case x in {) : brace ;; if|then|else) : keyword; esac
case x in plugin::@(disable|enable|load)) : found ;; esac
locations=({"$CUSTOM","$ROOT"}/lib/"$name".{bash,sh})
printf '%s\n' if then else fi function case esac '{' '}' select
printf '%s\n' "${#@}" "${#*}" "${#1}"
printf '%s\n' "${values[@]::CWORD+1}" "${word::point - ${#space}}" "${word::-1}"
printf '%s\n' "${values[@]:0:${#values[@]}-1}"
printf '%s\n' "${values[$index,${SOURCE[1]},${LINE[0]}]:-0}"
printf '%s\n' "${var,}" "${var,,}" "${var^}" "${var^^[a-z]}"
case `uname` in Darwin|FreeBSD) : yes ;; *) : no; esac
exist=`ps aux | grep $user@$host | grep 22`
printf '%s\n' "prefix`printf '%s' "$(printf nested)"`suffix"
out=`(printf one; printf two) | cat`
out=`case x in x) printf yes; esac`
out=`printf x # trailing comment`
out=`printf x # protected \` end`
out=`printf x # continued \
comment`
if [[ -n ${ZSH_VERSION-} ]]; then
    unset ${(M)${(k)parameters[@]}:#__gitcomp_builtin_*} 2>/dev/null
fi
status_lines=$((run status --flag ${flags} -b 2>/dev/null || run status) | summarize)
printf '%s\n' "$((run status) | cat)tail" "${value:-$((run status) | cat)}"
printf '%s\n' "$((foo + bar) | cat)"
printf '%s\n' $((1 + 2)) $(((x + 2) * (y - 1))) $((foo + bar))
