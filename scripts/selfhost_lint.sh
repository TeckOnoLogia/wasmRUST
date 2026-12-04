#!/bin/sh
# Selfhosting-Stil-Lint: meldet Host-Idiome im Compiler-Quellcode.
# Kein Hard-Fail; Ziel ist ein sinkender Trend. Siehe docs/development.md.
set -e
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
SRC="$ROOT/crates/compiler/src"
count() {
    grep -R -n -E "$1" "$SRC" 2>/dev/null | wc -l | tr -d ' '
}
printf 'selfhost-lint (%s)\n' "$SRC"
printf 'Box-Typen/Box::new:              %s\n' "$(count 'Box<|Box::new')"
printf 'HashMap/HashSet:                 %s\n' "$(count 'HashMap|HashSet')"
printf 'Option<Box|Option<Vec|Option<\(: %s\n' "$(count 'Option<Box|Option<Vec|Option<\(')"
printf 'if let Ok((..)):                 %s\n' "$(count 'if let Ok\(\(')"
printf 'Iterator-Adapter:                %s\n' "$(count '\.iter\(\)\s*\.(map|filter|position|find|any|all|count|collect|enumerate|rev|zip|take|skip)')"
printf 'Tupel-Rueckgaben (heuristisch):  %s\n' "$(count 'Result<\(|-> \(')"
printf 'ok_or_else-Ketten:               %s\n' "$(count '\.ok_or_else')"
printf 'iter().position:                 %s\n' "$(count '\.iter\(\)\.position')"
