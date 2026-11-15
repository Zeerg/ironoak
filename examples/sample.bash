# Parse this script. Do not execute it during tests.
MODE=demo printf '%s\n' "${HOME:-/tmp}" | cat
if true; then
    echo 'ready' > output.txt
else
    echo 'not ready' >&2
fi
for item in alpha beta gamma; do
    printf '%s\n' "$item"
done
report() { echo complete; }
report
