cat << UNIQUE_END
first $HOME ${name:-$(printf '%s' nested)} $((1 + 2))
UNIQUE_END_suffix
UNIQUE_END
cat << 'LITERAL_END'
literal $HOME ${not_expanded} $(not_a_command) "quotes"
LITERAL_END
cat <<- TAB_END
	line ${value:-ready}
	TAB_END
result=$(cat << INNER_END
$(printf '%s' "${value:-inner}")
INNER_END
)
cat << EOF_END
EOF_END
