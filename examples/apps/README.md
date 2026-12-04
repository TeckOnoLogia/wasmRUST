# T2 apps

Cohesive programs from the wasmRUST subset that are compared against
rustc 1.100.0 (`wasm32-unknown-unknown`). No feature snippets: every app has
parsing, data structures, error/edge paths, and a deterministic checksum.
As of round 9: **49 app files + the `app_matrix_nested` regression = 50
harness apps, 50/50 green** (45 existing including the regression + 5 new).

## Conventions

- Export: `#[no_mangle] pub extern "C" fn run(n: i32) -> i32`.
- `n` selects scenario/input (negative/small/large values); no
  String arguments (the CLI ABI is numeric).
- No external files, no network, no clock, no randomness.
- The output is a stable `i32` checksum; rustc and wasmRUST must produce
  exactly the same values.

## Apps

| File | Content | Status |
|---|---|---|
| `app_json.rs` | JSON subset: objects/arrays/strings/numbers/bool/null, escapes, depth | green |
| `app_ini.rs` | INI parser: sections, comments, duplicates (last-wins), defaults | green |
| `app_text_report.rs` | Lines/words/characters/vowels, BTreeMap frequency, top-N, punctuation | green |
| `app_calculator.rs` | Tokenizer + recursive descent (`+ - * / %`, parentheses, unary) | green |
| `app_csv.rs` | CSV: header, split/trim, numbers, filter, sums, sorting | green |
| `app_matrix.rs` | Matrix row-major (`Vec<i32>`): multiplication/transpose/trace | green |
| `app_matrix_nested.rs` | Same app with `Vec<Vec<i32>>` parameters | green (since v2.607) |
| `app_inventory.rs` | Structs/enums/HashMap, groups/sums (existing) | green |
| `app_text_stats.rs` | Words/characters/vowels + frequency (existing) | green |
| `app_ops.rs` | Index/IndexMut/Deref/Display (existing) | green |
| `app_state_machine.rs` | State machine with events, transitions, history/energy | green |
| `app_bank.rs` | Bank simulation: accounts, deposit/withdraw/transfer, error paths | green |
| `app_config_merge.rs` | Parse/merge two configs, remove, defaults, BTreeMap | green |
| `app_json_pretty.rs` | Tokenize JSON and pretty-print with indentation | green |
| `app_csv_group.rs` | Group CSV by category (sum/count/max, sorting) | green |
| `app_ledger.rs` | Ledger: accounts, postings, transfers, fees, journal/top-3 | green |
| `app_scheduler.rs` | Scheduler: priorities, deadlines, status, sorting/simulation | green |
| `app_template.rs` | Template engine: `{{placeholder}}`, BTreeMap, missing values | green |
| `app_orders.rs` | Orders: CSV groups, discount tiers, min/max, error lines | green |
| `app_diff.rs` | Diff: line/word prefixes, word sets, character difference | green |
| `app_logmerge.rs` | Merge two sorted log streams, filter levels, histogram | green |
| `app_quiz.rs` | Quiz: questions/topics, points, answers, BTreeMap evaluation | green |
| `app_route.rs` | Routing: adjacency matrix, BFS distances, reachable nodes | green |
| `app_pricing.rs` | Tiered prices, volume discount, tax, rounding, receipt format | green |
| `app_report.rs` | Sales report: grouping, top-N, percentages, sorting | green |
| `app_maze.rs` | Grid maze: walls, BFS distances, shortest path | green |
| `app_roster.rs` | Staff roster: roles, hours, score, BTreeMap sorting | green |
| `app_audit.rs` | Audit rules: event log, violations, user/action map | green |
| `app_markdown.rs` | Mini-Markdown → HTML (`#`, lists, `**bold**`, `` `code` ``) | green |
| `app_invoice.rs` | Invoice: line items, tax rates, discount, shipping, rounding | green |
| `app_sudoku.rs` | Sudoku: validate rows/columns/boxes, candidates/signature | green |
| `app_chat.rs` | Chat: classify messages, words/characters/mentions/tags | green |
| `app_wiki.rs` | Wiki: `[[links]]`, backlinks, orphans, missing targets | green |
| `app_game.rs` | Tic-tac-toe simulation plus bounded minimax | green |
| `app_metrics.rs` | Measurement series: median/percentiles/histogram; `stress(size)` | green |
| `app_calendar.rs` | Calendar: leap years, month lengths, weekdays, date addition, business days | green |
| `app_graph_metrics.rs` | Graph: degree, density, BFS, components, diameter, weights | green |
| `app_payroll.rs` | Payroll: overtime, tax brackets, bonus, sorting/sums | green |
| `app_search.rs` | Search: tokenization, inverted index, prefix/substring score, ranking | green |
| `app_pipeline.rs` | Event pipeline: parsing, validation, filters, scoring, aggregation | green |
| `app_budget.rs` | Budget: categories, plan/actual, overruns, savings rate, top deviation | green |
| `app_survey.rs` | Survey: Likert 1..5, frequencies/per-mille, mode, NPS, label lengths | green |
| `app_timesheet.rs` | Timesheet: minutes, 15-minute rounding, overtime, project/daily sums | green |
| `app_catalog.rs` | Catalog: prices/stock, sorting, substring search, median/range | green |
| `app_checklist.rs` | Checklist: status automaton, weighted progress, priorities, reopen | green |
| `app_contacts.rs` | Contact book: groups, duplicates, score, bulk import (entry/`push_str` patterns) | green |
| `app_gradebook.rs` | Gradebook: students/subjects, letter grades, pass rate, subject ranking | green |
| `app_leaderboard.rs` | Leaderboard: players/games, point buckets, ranking, entry binding form | green |
| `app_recipe.rs` | Recipe: ingredient/step parsing, scaling, shopping list (String entry with `and_modify`) | green |
| `app_ticket.rs` | Ticket system: queues, priorities, status automaton, SLA, assignees | green |

## Building/comparing

The runner scripts under `apps/` (internal, not part of this public snapshot)
perform the full comparison and the reports:

```sh
export CARGO_TARGET_DIR="$PWD/target"
cargo +1.100.0 build --workspace

# rustc reference
rustc +1.100.0 --edition 2021 --target wasm32-unknown-unknown \
  --crate-type=cdylib -C opt-level=s -o /tmp/app.wasm examples/apps/app_json.rs

# wasmRUST
./target/debug/wasmrustwasm check examples/apps/app_json.rs --json
./target/debug/wasmrustwasm ir-emit examples/apps/app_json.rs -o /tmp/app-ours.wasm

# full comparison + reports (50 apps)
node apps/run_apps.mjs
node apps/stress_limits.mjs

# CLI smoke (APP-47)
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

## Subset notes (from building the apps)

The apps deliberately work around limits that are still open; minimal repros
are under `apps/findings/` (internal):

- `Vec<Vec<T>>` as a function parameter — **green since v2.607**.
- `continue` in `for ... lines()/split()`.
- Method chains directly on String returns (`f().len()`).
- `String::parse::<i32>()` (INI/CSV parse digits manually).
- `for` over `String::as_bytes()`.
- `Result` locals for error paths (apps use `if let` directly on calls).
- String field methods (`push_str`, `as_str` in ordering comparisons) on
  struct variables/fields.
- `Vec<Struct>::swap`/`sort_by`, `Vec::push(<call>)`, compound assignment on
  `v[i].field`.
- `String::as_str()` on local strings in ordering comparisons; field access
  on `clone()` of a Vec element.
- Enum values from `if` expressions or enum field assignment from a call.
- Multi-line `String::from(...,)` with trailing comma.
- Tuple return with `String` elements; `Vec<char>` via `collect` from `chars()`.
- `*m.entry(k).or_default() += 1` (compound on entry call) is a parser limit;
  workaround: `let mut c = m.entry(k).or_insert(0); *c += 1;` (entry binding form,
  since the P0 fix with write-back) or `and_modify(..).or_insert(..)`.

Rounds 4/5/6/7 found no new core limits; round 8 found three new
enum/Vec limits (`enum_if_init`, `enum_assign_call`, `vec_sort_by_struct`).
Round 9 uses the P0 patterns (`entry(..).and_modify(..).or_insert(..)`,
entry binding form, `push_str` construction in local strings/parameters) and
found a new P2 limit: the entry binding form without `let mut`
(`entry_binding_mutless`). Performance observation: a String scan
(`chars()`/`split()`/`as_str()` ordering comparison) after `push_str`
construction disables amortization and falls back to O(n²) (details:
`apps/STRESS.md` (internal), APP-44).

Details: `apps/REPORT.md`, `apps/APPS.md`, `apps/BASELINE.md`,
`apps/findings/README.md` (internal).
