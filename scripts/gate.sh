#!/usr/bin/env bash
# Gate-Stufen für Batches (siehe docs/testing.md).
#   scripts/gate.sh --quick [test-datei ...]   Build + gezielte Tests + compiler + rust100 + Selfhost-Smoke/Whole
#   scripts/gate.sh --full                      zusätzlich ./scripts/check_all.sh
#   scripts/gate.sh --extended                  --full + regressions_oracle_audit.mjs (rustc-Gegenprobe)
set -uo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.local/bin:$PATH"
CARGO="cargo +1.100.0"
mode="quick"
tests=()
for a in "$@"; do
  case "$a" in
    --full) mode="full" ;;
    --extended) mode="extended" ;;
    --quick) mode="quick" ;;
    *) tests+=("$a") ;;
  esac
done

fail=0
ok()   { echo "OK   $1"; }
bad()  { echo "FAIL $1"; fail=1; }

echo "== build --workspace =="
$CARGO build --workspace >/tmp/gate_build.log 2>&1
if [ $? -eq 0 ] && ! grep -qE '^(warning|error)' /tmp/gate_build.log; then
  ok "build (0 warnings)"
else
  grep -E '^(warning|error)' /tmp/gate_build.log | head -10
  bad "build"
fi

for t in "${tests[@]:-}"; do
  [ -n "$t" ] || continue
  echo "== test $t =="
  if $CARGO test -p compiler --test "$t" >/tmp/gate_test.log 2>&1; then ok "$t"; else bad "$t"; tail -20 /tmp/gate_test.log; fi
  grep -E '^test result' /tmp/gate_test.log | head -1 | sed 's/^/     /'
done

echo "== compiler suite =="
if $CARGO test -p compiler >/tmp/gate_compiler.log 2>&1; then ok "compiler"; else bad "compiler"; fi
grep -E '^test result' /tmp/gate_compiler.log | awk '{s+=$4; f+=$6} END {printf "     %d Tests, %d failed\n", s, f}'

echo "== rust100 oracle =="
if $CARGO test -p compiler --test rust100_compare -- --ignored --nocapture >/tmp/gate_rust100.log 2>&1; then ok "rust100"; else bad "rust100"; fi
echo "     PASS: $(grep -cE 'PASS$' /tmp/gate_rust100.log)"

echo "== selfhost smoke =="
if $CARGO test -p compiler --test selfhost selfhost_run_smoke -- --ignored --nocapture >/tmp/gate_smoke.log 2>&1; then ok "selfhost_run_smoke"; else bad "selfhost_run_smoke"; fi
grep -E '^run: ' /tmp/gate_smoke.log | head -1 | sed 's/^/     /'

echo "== selfhost whole =="
if $CARGO test -p compiler --test selfhost selfhost_whole_wall -- --ignored --nocapture >/tmp/gate_whole.log 2>&1; then ok "selfhost_whole_wall"; else bad "selfhost_whole_wall"; fi
grep -E '^whole: ' /tmp/gate_whole.log | head -1 | sed 's/^/     /'

if [ "$mode" = "full" ] || [ "$mode" = "extended" ]; then
  echo "== check_all =="
  if ./scripts/check_all.sh >/tmp/gate_all.log 2>&1; then ok "check_all"; else bad "check_all"; fi
  grep -E 'stage_|Browser-Smoke|ALL GREEN|FAILED' /tmp/gate_all.log | tail -6 | sed 's/^/     /'
fi

if [ "$mode" = "extended" ]; then
  echo "== regressions oracle audit (rustc) =="
  if node scripts/regressions_oracle_audit.mjs --quiet >/tmp/gate_audit.log 2>&1; then
    ok "regressions_oracle_audit"
  else
    bad "regressions_oracle_audit"
  fi
  tail -1 /tmp/gate_audit.log | sed 's/^/     /'
fi

if [ "$fail" != "0" ]; then echo; echo "GATE FAIL"; exit 1; fi
echo; echo "GATE OK ($mode)"
