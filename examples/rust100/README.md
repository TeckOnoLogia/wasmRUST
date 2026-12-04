# Rust 1.100 examples

Small, standalone programs from the wasmrustwasm subset that are built with **both**
compilers:

1. `wasmrustwasm` (`compiler::compile`)
2. original `rustc` (preferably 1.100.0) → `wasm32-unknown-unknown`

After that, both Wasm modules are invoked in Node with the same input matrix and
the return values are compared exactly (trap parity: if both trap, that counts as
a match).

## Invocation

```sh
./scripts/compare_rust100.sh
```

Requirements: `node`, `rustc` (1.100.0 recommended), and the target
`wasm32-unknown-unknown` (`rustup +1.100.0 target add wasm32-unknown-unknown`).
If 1.100.0 is missing, the test automatically uses the default `rustc` and prints a notice.

The rustc side is built with `--edition 2021` because our subset
expects `#[no_mangle]` (edition 2024 requires `#[unsafe(no_mangle)]`).

## Examples

| File | Coverage |
|---|---|
| `never_if.rs` | never-type coercion in the value `if` (`else { return ... }`), `if` without else with a diverging then branch |
| `never_match.rs` | diverging match arms (`_ => return ...`), `Option` match |
| `never_loop.rs` | `return`/`break` in `loop`/`while` |
| `unreachable_arm.rs` | `unreachable!()` as a match arm value (never type) |
| `toggle.rs` | `bool::toggle()` (Rust 1.100) |
| `strings.rs` | `String`/`&str`, `starts_with`, `push`, `clone` |
| `options.rs` | `Option<i32>` returns, `if let Some` |
| `vec_struct.rs` | `Vec<Struct>` with field reads |
| `tuple.rs` | tuple return + `let (q, r)` |
| `loops.rs` | `for` with `continue`/`break` |
| `enums.rs` | enum with several payload fields + match |
| `while_let.rs` | `while let Some(v) = opt` |
| `float_cast.rs` | saturating `as` casts (f64→i32, NaN) |
| `i64_math.rs` | `i64` return and arithmetic |
| `f64_math.rs` | `f64` return and arithmetic |
| `rpn.rs` | RPN core with `Vec<i32>`, `truncate`, `&mut` parameters |
| `tokenizer.rs` | `Vec<u8>`, ASCII predicates, checksum |
| `state_machine.rs` | struct/enum state machine with `&mut`, `match`, `return` |
| `sorting.rs` | insertion sort on `Vec<i32>` |

Not covered (deliberately outside the subset): allocator API, `DropGuard`/`Drop`,
`conjure_zst`, `UnsafeCell`, `Cow`, `Path`/`Once`/`Child`,
`str::trim_prefix`/`trim_suffix`, `Box::take`/`map`, `Vec::from_fn`.
