#!/usr/bin/env bash
# J-Treiber: Korpus-Report ueber T0-T3 + Compile-Fail-Korpus.
#   scripts/corpus.sh --list            Korpus mit Kategorie auflisten
#   scripts/corpus.sh [--min N]         Differential laufen lassen (Default min 1)
#   scripts/corpus.sh --report          Lauf + Kategorie-Report + JSON
# Kategorien:
#   t0_sprache    Sprache-Features (Patterns, Traits, Generics, Format, Control-Flow)
#   t1_std        Std-APIs (Collections, String, Vec, Options, Queue/Heap)
#   t2_apps       Kombinierte Programme (Pipeline-Charakter, 100+ Zeilen)
#   t3_plattform  Plattform-/Native-Faelle (build-native, VFS) — wachsend
#   cf            Compile-Fail-Korpus (tests/compile_fail.rs) — muss 100% gruen sein
set -uo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.local/bin:$PATH"

min=1
list=0
report=0
for a in "$@"; do
  case "$a" in
    --list) list=1 ;;
    --report) report=1 ;;
    --min) shift ;;
    *) case "$a" in [0-9]*) min="$a" ;; esac ;;
  esac
done

kat_of() {
  case "$1" in
    corpus_*) echo "t2_apps" ;;
    app_*) echo "t2_apps" ;;
    collections_*|strings_*|vec_*|btree*|hashset*|hashmap*|cow*|rc_*|options*|queue*|heap*|map_*) echo "t1_std" ;;
    plattform_*|vfs_*|native_*) echo "t3_plattform" ;;
    *) echo "t0_sprache" ;;
  esac
}

files=(examples/rust100/*.rs examples/apps/*.rs examples/t3/*.rs)
n=${#files[@]}

t0=0; t1=0; t2=0; t3=0
for f in "${files[@]}"; do
  b=$(basename "$f" .rs)
  k=$(kat_of "$b")
  case "$k" in
    t0_sprache) t0=$((t0+1)) ;;
    t1_std) t1=$((t1+1)) ;;
    t2_apps) t2=$((t2+1)) ;;
    t3_plattform) t3=$((t3+1)) ;;
  esac
done

if [ "$list" = "1" ]; then
  for f in "${files[@]}"; do
    b=$(basename "$f" .rs)
    printf '%s %s\n' "$(kat_of "$b")" "$b"
  done
  echo "Korpus: $n Programme (t0=$t0 t1=$t1 t2=$t2 t3=$t3)"
  exit 0
fi

if ! command -v rustc >/dev/null 2>&1; then
  echo "SKIP: rustc fehlt"; exit 1
fi
if ! rustc +1.100.0 --version >/dev/null 2>&1; then
  echo "SKIP: rustc 1.100.0 fehlt (rustup)"; exit 1
fi

cargo +1.100.0 test -p compiler --test rust100_compare -- --ignored --nocapture >/tmp/corpus.log 2>&1
rc100=$?
cargo +1.100.0 test -p compiler --test t3_corpus -- --nocapture >/tmp/corpus_t3.log 2>&1
rc_t3=$?
cargo +1.100.0 test -p wasmrustwasm --test t3_native -- --nocapture >/tmp/corpus_t3n.log 2>&1
rc_t3n=$?
cat /tmp/corpus_t3.log >> /tmp/corpus.log
cat /tmp/corpus_t3n.log >> /tmp/corpus.log
rc=$rc100
if [ "$rc_t3" != "0" ]; then rc=1; fi
if [ "$rc_t3n" != "0" ]; then rc=1; fi
awk '/: PASS$|: FAIL/{n=$0; sub(/: .*/,"",n); sub(/.*[\/ ]/,"",n); st="FAIL"; if ($0 ~ /: PASS$/) st="PASS"; print n" "st}' /tmp/corpus.log | sort -u > /tmp/corpus_status.txt
pass=$(grep -c ' PASS$' /tmp/corpus_status.txt)
fail=$(grep -c ' FAIL$' /tmp/corpus_status.txt)

# Kategorie-Zaehler (nur PASS-Zeilen zahlen je Kategorie)
p0=0; p1=0; p2=0; p3=0
f0=0; f1=0; f2=0; f3=0
while read -r name status; do
  [ -z "$name" ] && continue
  k=$(kat_of "$name")
  if [ "$status" = "PASS" ]; then
    case "$k" in
      t0_sprache) p0=$((p0+1)) ;;
      t1_std) p1=$((p1+1)) ;;
      t2_apps) p2=$((p2+1)) ;;
      t3_plattform) p3=$((p3+1)) ;;
    esac
  else
    case "$k" in
      t0_sprache) f0=$((f0+1)) ;;
      t1_std) f1=$((f1+1)) ;;
      t2_apps) f2=$((f2+1)) ;;
      t3_plattform) f3=$((f3+1)) ;;
    esac
  fi
done < /tmp/corpus_status.txt

# Compile-Fail-Korpus
cf=0
if cargo +1.100.0 test -p compiler --test compile_fail >/tmp/corpus_cf.log 2>&1; then
  cf=$(grep -oE '[0-9]+ passed' /tmp/corpus_cf.log | head -1 | grep -oE '[0-9]+')
fi

echo "Korpus: $n Programme, PASS=$pass, FAIL=$fail"
echo "  t0_sprache   : $p0/$t0 PASS"
echo "  t1_std       : $p1/$t1 PASS"
echo "  t2_apps      : $p2/$t2 PASS"
echo "  t3_plattform : $p3/$t3 PASS"
echo "  cf compile-fail: $cf Tests (muessen 100% gruen sein)"

if [ "$report" = "1" ]; then
  mkdir -p compat
  now=$(date -u +%Y-%m-%dT%H:%M:%SZ)
  cat > compat/corpus-report.json <<JSON
{
  "generated": "$now",
  "total": { "programs": $n, "pass": $pass, "fail": $fail },
  "t0_sprache":   { "programs": $t0, "pass": $p0, "fail": $f0 },
  "t1_std":       { "programs": $t1, "pass": $p1, "fail": $f1 },
  "t2_apps":      { "programs": $t2, "pass": $p2, "fail": $f2 },
  "t3_plattform": { "programs": $t3, "pass": $p3, "fail": $f3 },
  "compile_fail": { "tests": $cf }
}
JSON
  echo "Report: compat/corpus-report.json"
fi

if [ "$rc" != "0" ] || [ "$fail" != "0" ] || [ "$pass" -lt "$min" ]; then
  grep -E 'FAIL|PASS$' /tmp/corpus.log | tail -20
  echo "KORPUS FAIL (min $min)"; exit 1
fi
echo "KORPUS OK (min $min)"
