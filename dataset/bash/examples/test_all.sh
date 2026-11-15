#!/usr/bin/env bash
set -e -o pipefail
ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
FILES=(
    lib/common.bash tests/assert.bash test_all.sh
    budget-report/budget-report.sh budget-report/report.bash budget-report/test.sh
    parallel-audit/parallel-audit.sh parallel-audit/jobs.bash parallel-audit/test.sh
    stock-reconcile/stock-reconcile.sh stock-reconcile/inventory.bash stock-reconcile/test.sh
)
for file in "${FILES[@]}"; do
    bash -n "$ROOT/$file"
done
for app in budget-report parallel-audit stock-reconcile; do
    bash "$ROOT/$app/test.sh"
done
printf 'All Bash example checks complete\n'
