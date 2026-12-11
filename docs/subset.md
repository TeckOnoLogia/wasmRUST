# Rust subset

wasmRUST supports a **defined subset** of Rust, not the whole
language and not the whole ecosystem. This document describes the current
state (version see [`../VERSION`](../VERSION)). It is the detailed
reference; the built-in short version `subset_doc()` in the compiler is historical
and not authoritative.

## Project tiers

| Tier | Meaning | Status |
|---|---|---|
| **T0** | no external dependencies, no build scripts | fully supported |
| **T1** | path dependencies/workspace members only | fully supported |
| **T2** | standard library/system APIs | subset (this document) |
| **T3** | registry/vendor dependencies | `vendor/<name>` or `.cargo/config.toml`; `[lib] path`, `package` aliases, feature isolation |
| **T4** | `build.rs`, proc macros, native deps (`links`, `staticlib`) | **rejected** |

`probe` classifies a project; `build`/`check` reject T4 and registry deps
without vendor sources. `--allow-unsupported` forces the attempt.

T3 is tested with **114 cases (114 green, 0 open)**. Workspace
`default-members`, `members = ["crates/*"]` globs and
`package.build = false` are supported.

## Items

- **Functions:** `fn`, `pub`, `extern "C"`, `#[no_mangle]`, generics,
  `where` clauses, lifetimes are skipped, `&self`/`&mut self`,
  `&mut` parameters with copy-back, multiple return values via tuples/structs.
- **Structs:** named fields, scalar fields, `String`, `Vec<T>`, `Option<T>`,
  named struct/enum fields, `Box` fields, `#[derive(...)]` (including Debug,
  Clone, PartialEq), struct literals, update syntax `..base`, field chains.
- **Enums:** unit, tuple, and struct variants; payloads from scalars, strings,
  Vecs, Options, Box, named structs/enums, tuples; `#[default]`;
  synthetic `__opt_*` for Option.
- **Impls:** inherent methods, trait impls, generic impls, associated
  functions/constants, `Self`, methods on primitives (subset).
- **Traits:** declarations, supertraits, default methods, bounds
  (`PartialEq`, `PartialOrd`, `Eq`, `Ord`, `Copy`, `Clone`, `Default`, among others),
  operator traits (`Add`/`Sub`/`Mul`/`Div`/`Rem`/`Neg`), `Display`, `Debug`,
  `Iterator` implementations, `From`/`Into`/`TryFrom`/`TryInto`, `Error`.
- **Modules:** `mod x;`, inline modules, `#[path]`, `use` groups, glob imports,
  `as` aliases, `pub`/`pub(crate)`/`pub(in ...)`, nested paths,
  `crate::`/`self::`/`super::`.
- **Constants/statics:** `const`, `const fn` subset, const eval (arithmetic,
  control flow, enum values, loops, assignments), `static`, `static mut`
  as typed Wasm globals.
- **Macros:** `macro_rules!` subset (0–2 parameters, literal patterns,
  fragment specifiers, repetitions, literal prefixes before repetitions with
  `,`/`;` separators, hygiene-lite); standard macros
  `format!`, `vec!`, `matches!`, `assert!`, `assert_eq!`, `assert_ne!`,
  `panic!`, `todo!`, `unimplemented!`, `include_str!`, `include_bytes!`,
  `include!`, `concat!`, `stringify!`, `write!`, `writeln!`, `cfg!`.
- **Attributes:** `#[no_mangle]`, `#[derive(...)]`, `#[cfg(...)]`/`cfg_attr`,
  `#[path]`, `#[default]`, lint/item attributes (`allow`, `warn`, `deny`,
  `forbid`, `expect`, `doc`, `must_use`, `inline`, `cold`, `track_caller`,
  `non_exhaustive`, `deprecated`, `repr`, `rustfmt::skip`) are tolerated.
  `export_name`, `link_section`, `global_allocator`, `panic_handler`, `start`,
  `target_feature`, `test` remain errors.

## Statements and control flow

- `let`/`let mut` with/without annotation, shadowing, block scopes.
- Assignment, compound assignment (`+=`, `-=`, `*=`, `/=`, `%=`, bit/shift
  variants), field/index assignment.
- `if`/`else`/`else if`, `if let`, `else if let`, `while`, `while let`, `loop`,
  `for` over ranges and iterators, `break`/`continue` (also with a value in
  `loop`), `return`, `let-else`.
- `match`:
  - enum variants (unit/tuple/struct), nested patterns, or-patterns,
    guards, `@` bindings, catch-all, `..` rest, slice patterns,
    reference patterns, literals (int/String/bool), tuples;
  - nested enum payload equality (`E::V(Inner::U)`,
    `E::V(Inner::M(5))`), also in `matches!` and `Vec<Struct>` comparisons;
    deeper combinations are still open;
  - exhaustiveness checking; uncovered variants are a compile error;
  - `match` as a statement and as an expression.
- Blocks as expressions, tail expressions, early returns, diverging branches.

## Expressions

- Arithmetic, comparison, bit operations, `&&`/`||` (short-circuit), unary
  `-`/`!`, `as` casts (including saturating float→int casts).
- Function/method calls, field/index access, chains, tuples, arrays,
  struct/enum literals, `vec![...]`/`vec![x; n]`, ranges `a..b`/`a..=b`.
- Closures (expression and block body, tuple parameters, `return` in
  selectors/folds), iterator adapters (see below).
- `?` on `Option`/`Result`, `unwrap`/`expect`/`unwrap_or`/`unwrap_or_else`/
  `map`/`map_err`/`and_then` subsets, `matches!`.
- Result locals with scalar, String, and named payloads; `match res`
  (statement and expression), `if let Ok/Err`; `?` with `From` conversion
  when the payload slots match.
- `format!` with `{}`, `{:?}`, `{:#?}`, width, fill character, alignment,
  `{:x}`/`{:X}`/`{:b}`, float precision, named arguments; `Display`/`Debug`
  for own types (derive or explicit).
- `panic!`/`assert!`/`unreachable!` produce a trap (without a panic message).

## Async and futures (subset)

- `async fn`, `async`/`async move` blocks, `.await`, `block_on` for
  ready futures, `join!` executor.
- Yields in loops/`if`/`match`/`while let` are lowered as a state machine;
  nested loops and yields in `if let` are covered.
- No real IO/timer/thread executor, no net/file futures; the
  future trait objects are limited to the ready subset.

## Trait objects and `impl Trait`

- `dyn Trait` is dispatched statically (subset), including `&mut dyn` with
  copy-back; no real vtable/dynamic dispatch semantics.
- `impl Trait` returns for the scalar/String subset; generic functions
  are monomorphized.
- Associated types/constants are tolerated/resolved as far as the
  subset needs them; GATs are not supported.

## Types

| Type | Support |
|---|---|
| `i32`, `i64`, `f32`, `f64`, `bool` | full |
| `u8`/`u16`/`u32`/`u64`/`usize`/`isize` | via `i32`/`i64` (cast/normalization) |
| `char` | as an `i32` code point (ASCII practice) |
| `String`, `&str` | 2 slots `(ptr,len)`; many methods |
| `Vec<T>`, `VecDeque`, `LinkedList`, `BinaryHeap` | Vec representation; subset |
| `HashMap`, `BTreeMap`, `HashSet`, `BTreeSet` | Vec-based; subset |
| `Option<T>`, `Result<T,E>` | synthetic enums; payloads scalar/String/struct/enum/Vec; Result locals/`match res`; **Unit-Ok `Result<(), E>` complete** (`Ok(())`/`Err(())`, match, `if let`, return, `?`) |
| Tuples, arrays, `[T; N]`, const generics | subset |
| `Box<T>` | 1-pointer model; `Box::new`, deref reads, Box fields in structs/Vec elements (comparison via pointees) |
| `Rc<T>`, `Arc<T>`, `Cell<T>`, `RefCell<T>` | value subset, **no** refcount/sharing |
| `Cow<str>`, `Cow<[T]>` | value subset |
| `MaybeUninit<T>` | scalar subset |
| own structs/enums | fully within the field/payload rules |

## Standard library (excerpt)

- **String:** `new`, `from`, `len`, `is_empty`, `push`, `push_str`, `pop`,
  `clear`, `clone`, `as_str`, `to_string`, `find`, `rfind`, `contains`,
  `starts_with`, `ends_with`, `trim`/`trim_start`/`trim_end` (ASCII WS),
  `split`/`splitn`/`rsplitn`/`split_once`/`rsplit_once`/`split_terminator`/
  `split_whitespace`, `lines`, `chars`, `bytes`, `replace`, `replacen`,
  `to_uppercase`/`to_lowercase` (ASCII), `repeat`, `insert`, `insert_str`,
  `remove`, `truncate`, `retain`, `replace_range`, `strip_prefix`/`strip_suffix`,
  `get(a..b)`, `parse` subsets, `from_utf8`/`from_utf8_lossy`/`Utf8Error`;
  **char patterns** (ASCII) in `split`/`splitn`/`rsplit`/`find`/`rfind`/
  `contains`/`starts_with`/`ends_with`/`replace`/`strip_prefix`/`strip_suffix`.
- **Vec:** `new`, `with_capacity`, `push`/`pop`, `insert`/`remove`/`swap_remove`,
  `len`/`is_empty`/`clear`/`truncate`/`resize`, `get`/`first`/`last`,
  `iter`/`into_iter`/`iter_mut`, `sort`/`sort_by`/`sort_by_key`/`sort_unstable`,
  `retain`/`dedup`/`drain`/`split_off`/`windows`/`chunks`/`swap`/`extend`,
  `contains`/`any`/`all`/`count`/`filter`/`map`/`fold`/`sum`/`min`/`max`/
  `min_by`/`max_by`/`min_by_key`/`max_by_key`/`enumerate`/`rev`/`take`/`skip`/
  `take_while`/`skip_while`/`take(n).count`/`skip(n).count`/`rev().count`/
  `bytes().count`/`filter(..).min`/`max`/`min_by`/`max_by`/`zip`/`chain`/
  `position`/`rposition`/`find`; `Vec<Vec<T>>::push(vec![…])`;
  `v[i].len()/is_empty()`, `v[i][j]` read/write,
  `filter(..).position/find/last/any/all/sum`.
- **Option/Result:** `is_some`/`is_none`, `unwrap`/`expect`, `unwrap_or`/
  `Result` locals/methods and `match` `Ok`/`Err`,
  `unwrap_or_else`/`unwrap_or_default`, `map`/`map_err`, `and_then`, `filter`
  (scalar payloads), `ok_or`/`ok_or_else`, `?`, `is_ok`/`is_err`.
- **Formatting:** `format!`, `write!`/`writeln!`, `Display`/`Debug` (derive
  and explicit), width/alignment/fill character, hex/bin/octal, float precision,
  `{:e}`/`{:E}` subset.
- **fs/VFS:** `fs::write`, `read_to_string`, `exists`, `remove_file`,
  `remove_dir`, `remove_dir_all`, `create_dir_all`, `read_dir`, `rename`,
  `copy`, `file_size`/`is_dir`/`is_file`; in-memory VFS and OPFS binding.
- **mem/Drop:** `swap`, `replace`, `take`, `forget`, `drop`, `ManuallyDrop`
  subset, `needs_drop`; `Drop` trait and automatic scope/overwrite drops
  for the subset (struct/enum fields, Vec elements, bind drops).
- **Rc/Cell:** `Rc::new`, `Rc::clone` (value copy), `strong_count` = 1,
  `Cell::get/set/replace`, `RefCell::borrow/borrow_mut` (value subset).

## Not supported (intentional)

- **T4:** `build.rs`, proc macros, native link dependencies.
- **Registry crates** without `vendor/<name>` sources.
- **All of Rust/LLVM:** no arbitrary language features, no macro expansion
  outside the subset, no full `unsafe` program.
- **Threads/net/time/process:** `std::thread`, `std::net`, `std::time`,
  `std::process`, a real filesystem sandbox beyond the VFS.
- **Real trait-object vtables**, GATs, full refcount/sharing semantics
  (`Rc`/`Arc` are a value subset, no sharing/refcount; the `Drop` trait itself
  is supported for the subset).
- **Panic messages:** `panic!`/`assert!` trap without text.
- **Full Unicode coverage:** case/trim/format are ASCII-practical; no
  full Unicode locale/normalization layer.
- **Performance:** maps/sets are Vec-based (O(n)); BTree sorting is
  insertion-sorted. Intended for small/medium projects.

## Known individual limits (v2.626)

These cases are deliberately still open and are rejected cleanly; they are
not to be read as "already works":

- **Unit-Ok:** `Result<(), E>` is fully supported (oracle O68,
  9/9 forms green); no limit remains in annotation/local/`match`/`if let`.
- **Adapter chains:** chained Option/Result adapters such as `ok_or`,
  `ok_or_else`, `map_err`, `and_then`, `filter`, `take` (oracle O21);
  individual forms and tested chains remain available.
- **D6 platform:** `std::time::Duration` is implemented (from_*/as_*/
  subsec_*/checked_*, arithmetic; oracle 8/8). **`std::env` is implemented
  WASM-static** (`var`=Err, `var_os`=None, `args()`=0, `set_var`/`remove_var`
  trap). **`SystemTime`/`UNIX_EPOCH`/`duration_since` is implemented.**
  **`std::path` is implemented:** `Path`/`PathBuf` as a String alias,
  `Path::new`, `file_name`/`extension`/`file_stem`/`parent`, `components()`,
  `starts_with`, `to_string_lossy`; `is_absolute` = rustc-wasm (`false`).
  Export signatures with `Option`/`Result`/`String`/`Vec` are rejected under
  `#![deny(improper_ctypes_definitions)]` (6/6 compile_fail).
  D6: **28 green / 0 red / 6 rejected** (oracle, v2.626).
  `SystemTime::now()` is unimplemented on
  `wasm32-unknown-unknown` anyway.
- **D7 async edge cases:** async closures (`|x| async move { .. }`),
  async functions with struct returns, and `await` in non-`async` fns are
  open (oracle O32/O33). `async fn`/blocks, `.await`, `block_on`, and
  `join!` for ready futures work.
- **Vec index bounds:** before the fix, the R8 finding read OOB at `v[i]`
  outside the bounds and returned 0. Since the core fix, reads check
  `0 <= i < len` for scalars, String pairs, and bytes and trap on OOB
  (rustc parity; `vec_index_oob`, `vec_string_read_oob`, and
  `vec_byte_read_oob` green). Since the String-store fix, `v[i] = s` on
  `Vec<String>` also checks the bounds (`vec_string_store_oob` green).
  **Bounds cases 23/23 green (11 path classes covered):** `StoreIndex`
  scalar/named/byte, `LoadAt` named, double-index reads (inner/outer),
  double-index store, and `StrSlice` (upper/lower bound); there is no
  bounds check there.
- **`entry()` binding form (fixed):** `let mut c = m.entry(k).or_insert(0); *c += 1;`
  in a loop does not count back into the map (map stays 0; rustc
  counts correctly). This is an open P0 core finding (oracle
  `entry_count_explicit`/`map_entry_count`, differential
  `btree_entry_default`). It scales (100 keys: 0 instead of 100) and
  shows up in the mixed form as exactly one missing counter (1221 instead of
  1222). **Not affected:** the statement form
  `m.entry(k).or_insert(v);` and
  `and_modify(|v| *v += 1).or_insert(1)` work.
  `*m.entry(k).or_default() += 1` is parse-red.
- **String fields:** `field.push_str(..)`/`field.as_str()` on a local
  String field are still open (apps findings P0). `push_str` on a local
  `String` variable works; `as_str` on a local String variable
  is also open (P1).
- **Tuple String:** tuple returns with `String` elements
  (`-> (String, String)`) are still open; two separate returns or a
  struct are the workaround.
- **`Vec<char>`:** `collect::<Vec<char>>()` is open; `Vec<i32>` with
  code points or `chars()` loops are the workaround.

## Semantic limits

- **Float literals:** exact 5^k truncation, otherwise correctly rounded
  single division; extremely long mantissas (>2^53) may deviate by 1 ulp.
- **Float formatting:** subset; large magnitudes/exponents may trap
  or render differently.
- **Integers:** Rust overflow behavior of the subset; division by zero and
  `INT_MIN / -1` trap.
- **Strings:** ASCII trim/case; `replace` with an empty pattern is a trap.
- **Vec index memory:** all user index operations are bounds-checked
  (`0 <= i < len`, OOB traps like rustc): reads `v[i]` (scalar, String
  pairs, bytes, named elements), stores `v[i] = x` (scalar, named,
  byte, `Vec<String>`, `Vec<Vec<T>>`), double-index `v[i][j]` reads
  and stores (`LoadAt`/`StoreIndex`), and `StrSlice` slicing.
  Internal append/raw-pointer paths stay untouched.
- **`push_str`/`push(char)` performance:** every call allocates a new buffer
  (no amortized growth); repeated appending in loops is
  O(n²) and drives the bump allocator. Measurement series: 5k×2 ~250 MiB,
  10k×1 (`push(char)`) ~500 MiB, 10k×4 characters (`char_iter_loop`);
  Stage 1 amortizes String locals/parameters (40k/100k → 42–46 ms, 64 MiB);
  Stage 2 amortizes `self.field.push_str` when the push happens inside a
  loop in the same method (2M characters → 2 ms, constant 64 MiB) and the
  field is only mutated via `push_str`/reads; any other mutation
  (assignment, other methods) in the method disables it conservatively.
  Per-call helper methods (`add()` called in a loop) and `Vec<String>`
  elements keep the O(n²) fallback.
  Build large texts in one go or with `format!`.
- **Maps:** insertion order for HashMap; BTree iterates sorted.
- **Memory:** bump allocator, no freeing; guest memory grows up to 2 GiB.
  Large projects need corresponding memory.

## Selfhost subset

The compiler itself must stay within the subset. For changes to
`crates/compiler/src`, additionally:

- no new crates/dependencies in the core (only CLI/tests/tools may use
  convenience crates),
- no `HashMap`/iterator adapters/`Box` patterns that selfhost does not
  support (see `development.md`),
- German error messages, explicit error types instead of `anyhow`,
- new language features only with tests in the subset itself,
- run the fixpoint/selfhost gate after changes.

## Checking support

```sh
wasmrustwasm check project.zip --json
wasmrustwasm probe project.zip
```

For the browser: load the project into the builder; errors name the phase and
location. The test corpora (T0/T1/T2/T3) live under `examples/` and are
checked via `scripts/corpus.sh --report`.

## Further reading

- [`tutorial-t0.md`](tutorial-t0.md) — first build
- [`std-api.md`](std-api.md) — std APIs and open items
- [`native.md`](native.md) — native path
- [`deployment.md`](deployment.md) — delivery
