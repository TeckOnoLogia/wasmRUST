# Rust-1.100-Beispiele

Kleine, eigenständige Programme aus der wasmrustwasm-Teilmenge, die mit **beiden**
Compilern gebaut werden:

1. `wasmrustwasm` (`compiler::compile`)
2. Original-`rustc` (bevorzugt 1.100.0) → `wasm32-unknown-unknown`

Danach werden beide Wasm-Module in Node mit derselben Eingabematrix aufgerufen und
die Rückgabewerte exakt verglichen (Trap-Parität: wenn beide trappen, gilt das als
Übereinstimmung).

## Aufruf

```sh
./scripts/compare_rust100.sh
```

Voraussetzungen: `node`, `rustc` (1.100.0 empfohlen) und das Target
`wasm32-unknown-unknown` (`rustup +1.100.0 target add wasm32-unknown-unknown`).
Fehlt 1.100.0, nutzt der Test automatisch den Standard-`rustc` und gibt einen Hinweis aus.

Die rustc-Seite wird mit `--edition 2021` gebaut, weil unsere Teilmenge
`#[no_mangle]` erwartet (Edition 2024 verlangt `#[unsafe(no_mangle)]`).

## Beispiele

| Datei | Abdeckung |
|---|---|
| `never_if.rs` | Never-Typ-Koerzion im Wert-`if` (`else { return ... }`), `if` ohne else mit divergierendem Then |
| `never_match.rs` | divergierende Match-Arme (`_ => return ...`), `Option`-Match |
| `never_loop.rs` | `return`/`break` in `loop`/`while` |
| `unreachable_arm.rs` | `unreachable!()` als Match-Arm-Wert (Never-Typ) |
| `toggle.rs` | `bool::toggle()` (Rust 1.100) |
| `strings.rs` | `String`/`&str`, `starts_with`, `push`, `clone` |
| `options.rs` | `Option<i32>`-Rückgaben, `if let Some` |
| `vec_struct.rs` | `Vec<Struct>` mit Feld-Reads |
| `tuple.rs` | Tupel-Rückgabe + `let (q, r)` |
| `loops.rs` | `for` mit `continue`/`break` |
| `enums.rs` | Enum mit mehreren Payload-Feldern + Match |
| `while_let.rs` | `while let Some(v) = opt` |
| `float_cast.rs` | saturierende `as`-Casts (f64→i32, NaN) |
| `i64_math.rs` | `i64`-Rückgabe und -Arithmetik |
| `f64_math.rs` | `f64`-Rückgabe und -Arithmetik |
| `rpn.rs` | RPN-Kern mit `Vec<i32>`, `truncate`, `&mut`-Parametern |
| `tokenizer.rs` | `Vec<u8>`, ASCII-Prädikate, Checksumme |
| `state_machine.rs` | Struct/Enum-Zustandsmaschine mit `&mut`, `match`, `return` |
| `sorting.rs` | Insertion-Sort auf `Vec<i32>` |

Nicht abgedeckt (bewusst außerhalb der Teilmenge): Allocator-API, `DropGuard`/`Drop`,
`conjure_zst`, `UnsafeCell`, `Cow`, `Path`/`Once`/`Child`,
`str::trim_prefix`/`trim_suffix`, `Box::take`/`map`, `Vec::from_fn`.
