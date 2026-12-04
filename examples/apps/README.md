# T2-Apps

Zusammenhängende Programme aus der wasmRUST-Teilmenge, die gegen
rustc 1.100.0 (`wasm32-unknown-unknown`) verglichen werden. Keine
Feature-Häppchen: jede App hat Parsing, Datenstrukturen, Fehler-/Randpfade
und eine deterministische Checksumme. Stand Runde 9: **49 App-Dateien +
`app_matrix_nested`-Regression = 50 Harness-Apps, 50/50 grün** (45 Bestand
inkl. Regression + 5 neue).

## Konventionen

- Export: `#[no_mangle] pub extern "C" fn run(n: i32) -> i32`.
- `n` wählt Szenario/Eingabe (negative/kleine/große Werte); keine
  String-Argumente (CLI-ABI ist numerisch).
- Keine externen Dateien, kein Netz, keine Uhrzeit, kein Zufall.
- Ausgabe ist eine stabile `i32`-Checksumme; rustc und wasmRUST müssen
  exakt dieselben Werte liefern.

## Apps

| Datei | Inhalt | Status |
|---|---|---|
| `app_json.rs` | JSON-Teilmenge: Objekte/Arrays/Strings/Zahlen/Bool/Null, Escapes, Tiefe | grün |
| `app_ini.rs` | INI-Parser: Sections, Kommentare, Duplikate (last-wins), Defaults | grün |
| `app_text_report.rs` | Zeilen/Wörter/Zeichen/Vokale, BTreeMap-Frequenz, Top-N, Satzzeichen | grün |
| `app_calculator.rs` | Tokenizer + rekursiver Abstieg (`+ - * / %`, Klammern, unär) | grün |
| `app_csv.rs` | CSV: Header, Split/Trim, Zahlen, Filter, Summen, Sortierung | grün |
| `app_matrix.rs` | Matrix row-major (`Vec<i32>`): Multiplikation/Transpose/Spur | grün |
| `app_matrix_nested.rs` | gleiche App mit `Vec<Vec<i32>>`-Parametern | grün (seit v2.607) |
| `app_inventory.rs` | Structs/Enums/HashMap, Gruppen/Summen (bestehend) | grün |
| `app_text_stats.rs` | Wörter/Zeichen/Vokale + Frequenz (bestehend) | grün |
| `app_ops.rs` | Index/IndexMut/Deref/Display (bestehend) | grün |
| `app_state_machine.rs` | Zustandsmaschine mit Events, Transitionen, Historie/Energie | grün |
| `app_bank.rs` | Bank-Simulation: Konten, Deposit/Withdraw/Transfer, Fehlerpfade | grün |
| `app_config_merge.rs` | Zwei Configs parsen/mergen, Remove, Defaults, BTreeMap | grün |
| `app_json_pretty.rs` | JSON tokenisieren und mit Einrückung pretty-printen | grün |
| `app_csv_group.rs` | CSV nach Kategorie gruppieren (Summe/Count/Max, Sortierung) | grün |
| `app_ledger.rs` | Ledger: Konten, Buchungen, Transfers, Gebühren, Journal/Top-3 | grün |
| `app_scheduler.rs` | Scheduler: Prioritäten, Fristen, Status, Sortierung/Simulation | grün |
| `app_template.rs` | Template-Engine: `{{platzhalter}}`, BTreeMap, fehlende Werte | grün |
| `app_orders.rs` | Orders: CSV-Gruppen, Rabattstaffel, Min/Max, Fehlerzeilen | grün |
| `app_diff.rs` | Diff: Zeilen-/Wort-Präfixe, Wortmengen, Zeichendifferenz | grün |
| `app_logmerge.rs` | Zwei sortierte Log-Streams mischen, Level filtern, Histogramm | grün |
| `app_quiz.rs` | Quiz: Fragen/Themen, Punkte, Antworten, BTreeMap-Auswertung | grün |
| `app_route.rs` | Routing: Adjazenzmatrix, BFS-Distanzen, erreichbare Knoten | grün |
| `app_pricing.rs` | Staffelpreise, Mengenrabatt, Steuer, Rundung, Belegformat | grün |
| `app_report.rs` | Verkaufsreport: Gruppierung, Top-N, Prozentwerte, Sortierung | grün |
| `app_maze.rs` | Gitter-Maze: Wände, BFS-Distanzen, kürzester Pfad | grün |
| `app_roster.rs` | Personal-Roster: Rollen, Stunden, Score, BTreeMap-Sortierung | grün |
| `app_audit.rs` | Audit-Regeln: Event-Log, Verletzungen, Benutzer-/Action-Map | grün |
| `app_markdown.rs` | Mini-Markdown → HTML (`#`, Listen, `**fett**`, `` `code` ``) | grün |
| `app_invoice.rs` | Rechnung: Positionen, Steuersätze, Rabatt, Versand, Rundung | grün |
| `app_sudoku.rs` | Sudoku: Zeilen/Spalten/Boxen validieren, Kandidaten/Signatur | grün |
| `app_chat.rs` | Chat: Nachrichten klassifizieren, Wörter/Zeichen/Mentions/Tags | grün |
| `app_wiki.rs` | Wiki: `[[Links]]`, Backlinks, Orphans, fehlende Ziele | grün |
| `app_game.rs` | Tic-Tac-Toe-Simulation plus begrenztes Minimax | grün |
| `app_metrics.rs` | Messreihe: Median/Perzentile/Histogramm; `stress(size)` | grün |
| `app_calendar.rs` | Kalender: Schaltjahre, Monatslängen, Wochentage, Datums-Addition, Werktage | grün |
| `app_graph_metrics.rs` | Graph: Grad, Dichte, BFS, Komponenten, Durchmesser, Gewichte | grün |
| `app_payroll.rs` | Payroll: Überstunden, Steuerstufen, Bonus, Sortierung/Summen | grün |
| `app_search.rs` | Suche: Tokenisierung, invertierter Index, Prefix-/Substring-Score, Ranking | grün |
| `app_pipeline.rs` | Event-Pipeline: Parsing, Validierung, Filter, Scoring, Aggregation | grün |
| `app_budget.rs` | Budget: Kategorien, Plan/Ist, Überschreitungen, Sparquote, Top-Abweichung | grün |
| `app_survey.rs` | Umfrage: Likert 1..5, Häufigkeiten/Promille, Modus, NPS, Label-Längen | grün |
| `app_timesheet.rs` | Timesheet: Minuten, 15-min-Rundung, Überstunden, Projekt-/Tagessummen | grün |
| `app_catalog.rs` | Katalog: Preise/Bestand, Sortierung, Substring-Suche, Median/Spannweite | grün |
| `app_checklist.rs` | Checkliste: Status-Automat, gewichteter Fortschritt, Prioritäten, Reopen | grün |
| `app_contacts.rs` | Kontaktbuch: Gruppen, Dubletten, Score, Bulk-Import (Entry-/push_str-Muster) | grün |
| `app_gradebook.rs` | Notenbuch: Schüler/Fächer, Buchstaben-Noten, Bestehensquote, Fach-Ranking | grün |
| `app_leaderboard.rs` | Leaderboard: Spieler/Spiele, Punktebuckets, Rangfolge, Entry-Bindungsform | grün |
| `app_recipe.rs` | Rezept: Zutaten-/Schritt-Parsing, Skalierung, Einkaufsliste (String-Entry mit `and_modify`) | grün |
| `app_ticket.rs` | Ticketsystem: Queues, Prioritäten, Status-Automat, SLA, Bearbeiter | grün |

## Bauen/Vergleichen

```sh
export CARGO_TARGET_DIR="$PWD/target"
cargo +1.100.0 build --workspace

# rustc-Referenz
rustc +1.100.0 --edition 2021 --target wasm32-unknown-unknown \
  --crate-type=cdylib -C opt-level=s -o /tmp/app.wasm examples/apps/app_json.rs

# wasmRUST
./target/debug/wasmrustwasm check examples/apps/app_json.rs --json
./target/debug/wasmrustwasm ir-emit examples/apps/app_json.rs -o /tmp/app-ours.wasm

# kompletter Vergleich + Reports (50 Apps)
node apps/run_apps.mjs
node apps/stress_limits.mjs

# CLI-Smoke (APP-47)
./target/debug/wasmrustwasm run examples/apps/app_contacts.rs --arg 5
./target/debug/wasmrustwasm test examples/apps/app_contacts.rs
./target/debug/wasmrustwasm run examples/apps/app_gradebook.rs --arg 5
./target/debug/wasmrustwasm test examples/apps/app_gradebook.rs
./target/debug/wasmrustwasm run examples/apps/app_leaderboard.rs --arg 5
./target/debug/wasmrustwasm test examples/apps/app_leaderboard.rs
./target/debug/wasmrustwasm run examples/apps/app_recipe.rs --arg 5
./target/debug/wasmrustwasm test examples/apps/app_recipe.rs
./target/debug/wasmrustwasm run examples/apps/app_ticket.rs --arg 5
./target/debug/wasmrustwasm test examples/apps/app_ticket.rs
```

## Subset-Hinweise (aus dem App-Bau)

Die Apps umgehen bewusst noch offene Grenzen; minimale Repros stehen unter
`apps/findings/`:

- `Vec<Vec<T>>` als Funktionsparameter — **seit v2.607 grün**.
- `continue` in `for ... lines()/split()`.
- Methodenketten direkt auf String-Rückgaben (`f().len()`).
- `String::parse::<i32>()` (INI/CSV parsen Ziffern manuell).
- `for` über `String::as_bytes()`.
- `Result`-Lokale für Fehlerpfade (Apps nutzen `if let` direkt auf Aufrufen).
- String-Feld-Methoden (`push_str`, `as_str` im Ordnungsvergleich) auf
  Struct-Variablen/-Feldern.
- `Vec<Struct>::swap`/`sort_by`, `Vec::push(<Call>)`, Compound-Zuweisung auf
  `v[i].feld`.
- `String::as_str()` auf lokalen Strings im Ordnungsvergleich; Feldzugriff
  auf `clone()` eines Vec-Elements.
- Enum-Werte aus `if`-Ausdrücken bzw. Enum-Feld-Zuweisung aus einem Aufruf.
- Mehrzeiliges `String::from(...,)` mit Trailing-Comma.
- Tupel-Rückgabe mit `String`-Elementen; `Vec<char>` per `collect` aus `chars()`.
- `*m.entry(k).or_default() += 1` (Compound auf Entry-Aufruf) ist Parser-Grenze;
  Workaround: `let mut c = m.entry(k).or_insert(0); *c += 1;` (Entry-Bindungsform,
  seit dem P0-Fix mit Write-back) oder `and_modify(..).or_insert(..)`.

Runde 4/5/6/7 haben keine neuen Kern-Grenzen gefunden; Runde 8 fand drei neue
Enum-/Vec-Grenzen (`enum_if_init`, `enum_assign_call`, `vec_sort_by_struct`).
Runde 9 nutzt die P0-Muster (`entry(..).and_modify(..).or_insert(..)`,
Entry-Bindungsform, `push_str`-Aufbau in lokalen Strings/Parametern) und fand
eine neue P2-Grenze: die Entry-Bindungsform ohne `let mut`
(`entry_binding_mutless`). Performance-Beobachtung: ein String-Scan
(`chars()`/`split()`/`as_str()`-Ordnungsvergleich) nach dem `push_str`-Aufbau
deaktiviert die Amortisierung und fällt auf O(n²) zurück (Details:
`apps/STRESS.md`, APP-44).

Details: `apps/REPORT.md`, `apps/APPS.md`, `apps/BASELINE.md`,
`apps/findings/README.md`.
