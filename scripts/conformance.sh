#!/usr/bin/env bash
# P0.3 Konformitaets-Harness: ein reproduzierbares Kommando.
#   scripts/conformance.sh             # Kern: gate.sh --full
#   scripts/conformance.sh --extended  # Kern + Oracle/Prep/Security/T3/Fixpoint
#
# Kern deckt UI-/Compile-Fail-/Run-Pass-Tests, rustc-Orakel (rust100_compare),
# Selfhost, Browser-Smoke und die Plattform-/Budget-Reports (check_all) ab.
set -uo pipefail
cd "$(dirname "$0")/.."
mode=core
for a in "$@"; do
  case "$a" in
    --extended) mode=extended ;;
    -h|--help) sed -n '2,8p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
    *) echo "unbekannte option: $a" >&2; exit 2 ;;
  esac
done

fail=0
echo "== core: gate.sh --full =="
./scripts/gate.sh --full || fail=1

if [ "$mode" = "extended" ]; then
  echo "== oracle (differential/fuzz/bench, --all) =="
  node oracle/run_oracle.mjs --all --write || fail=1
  echo "== prep (cases/compile-fail, --all) =="
  node prep/run_prep.mjs --all --write || fail=1
  node prep/status_matrix.mjs || fail=1
  echo "== security (strict) =="
  node security/run_security.mjs --strict || fail=1
  echo "== T3 vendor =="
  ./prep/t3-vendor/run_t3.sh || fail=1
  echo "== fixpoint =="
  cargo +1.100.0 test -p compiler --test selfhost selfhost_fixpoint -- --ignored --nocapture || fail=1
fi

if [ "$fail" != "0" ]; then echo; echo "CONFORMANCE FAIL ($mode)"; exit 1; fi
echo; echo "CONFORMANCE OK ($mode)"
