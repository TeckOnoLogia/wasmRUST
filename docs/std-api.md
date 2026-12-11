# Standard library — supported APIs

wasmRUST supports a **defined std subset**, not the complete
Rust standard library. This document summarizes the most important APIs.
The machine-readable source is:

- `compat/j2-std-report.json` — 146 verified APIs, 16 open entries
- `compat/std-api-matrix.json` — 1,032 modules / 14,123 items from rust-src 1.100; every `pub` line is classified (15,469/15,469, 0 unclassified) and all 1,032 files map to modules (`std_api_matrix_test`)

**Status:** v2.626 (2026-12-09, incl. cross-call string growth and prep messages).
"Verified" means: at least one corpus/test case covers the API; it is
not a guarantee for every special case.

## String / `&str`

| Group | APIs (excerpt) |
|---|---|
| Construction | `String::new`, `String::from`, `str::from_utf8`, `from_utf8_lossy` |
| Length/content | `len`, `is_empty`, `chars`, `bytes`, `as_str`, `as_bytes` |
| Modifying | `push`, `push_str`, `pop`, `clear`, `insert`, `insert_str`, `remove`, `truncate`, `retain`, `replace_range`, `split_off` |
| Searching | `find`, `rfind`, `contains`, `starts_with`, `ends_with`, `split_once`, `rsplit_once`; also **char patterns** (`find(':')`, `contains(',')`, …) |
| Splitting | `split`, `splitn`, `rsplitn` (forms), `split_terminator`, `split_whitespace`, `lines`; char separators (`split(';')`) |
| Trim/case | `trim`, `trim_start`, `trim_end`, `trim_matches`, `to_uppercase`, `to_lowercase` (ASCII) |
| Replacing | `replace`, `replacen` (subset) |
| Converting | `parse` (subset), `to_string`, `clone` |

**Limits:** case/trim are ASCII-practical; `String::get_mut` and the
general `rsplitn` method are listed as open in the j2 report. `replace` with an
empty pattern is a trap.

**Performance:** `push_str`/`push(char)` allocate a new buffer per call (no
amortized growth); repeated appending in loops is O(n²).
Measurement series: 5k×2 ~250 MiB, 10k×1 (`push(char)`) ~500 MiB, 10k×4 characters;
Stage 1 amortizes String locals and by-value `mut String` parameters
(40k/100k → 42–46 ms, 64 MiB); fallback O(n²) for fields, `Vec<String>`,
`&mut` params, returns, and strings with copy/comparison/format.

## `Vec<T>` and Vec-like containers

| Group | APIs (excerpt) |
|---|---|
| Construction | `Vec::new`, `with_capacity` |
| Length | `len`, `is_empty`, `clear`, `truncate`, `resize` |
| Elements | `push`, `pop`, `insert`, `remove`, `swap_remove`, `get`, `first`, `last`; `v[i].len()/is_empty()`, `v[i][j]` read/write |
| Sorting | `sort`, `sort_by`, `sort_by_key`, `sort_unstable` |
| Filtering | `retain`, `dedup`, `drain`, `split_off` |
| Iteration | `iter`, `into_iter`, `iter_mut`, `windows`, `chunks` |
| Other | `contains`, `extend`, `swap`, `resize` |

`VecDeque`, `LinkedList`, and `BinaryHeap` are supported via the Vec
representation (push/pop/front/back/peek in the documented subset).
`Vec<u8>` has stride 1 (real byte vectors). `Vec<Vec<T>>` accepts
`v.push(vec![…])` directly, also empty and as an expression.

## Collections

| Type | Support |
|---|---|
| `HashMap` | `new`, `insert`, `get`, `get_mut`, `contains_key`, `remove`, `len`, `keys`, `values`, `entry` (subset) |
| `BTreeMap` | like HashMap + sorted iteration + `range` + `into_keys`/`into_values` (subset) |
| `HashSet` | `new`, `insert`, `contains`, `remove`, `len` |
| `BTreeSet` | like HashSet + sorted iteration |
| `VecDeque` | `new`, `push_back`, `push_front`, `pop_front`, `pop_back`, `front`, `back`, `len` |
| `LinkedList` | Vec representation, push/pop/front/back |
| `BinaryHeap` | `push`, `pop`/`peek` as a max-heap subset |

Maps/sets are **Vec-based** (O(n)); BTree containers sort during
iteration. This is intended for small/medium projects, not for
high-load index structures.

## `Option` / `Result`

| Type | APIs |
|---|---|
| `Option` | `is_some`, `is_none`, `unwrap`, `expect`, `unwrap_or`, `unwrap_or_else`, `unwrap_or_default`, `map`, `and_then(fn)`, `filter(..)`, `take`, `replace` (if-let/Option locals) |
| `Result` | `is_ok`, `is_err`, `unwrap`, `expect`, `unwrap_or`, `map`, `map_err`, `ok`, `err`; Result locals with scalar/String/named payload, `match res` (statement/expression), `if let Ok/Err`; **Unit-Ok `Result<(), E>` complete** (`Ok(())`/`Err(())`, match, `if let`, return, `?`) |
| `?` | `Option`/`Result`, `From` conversion in `?` chains (subset); slot-compatible payloads; `ok_or(..)?`/`ok_or_else(..)?` |

**Result limits (v2.613):** `Result<(), E>` (unit-Ok) is complete;
chained adapters (`ok_or`, `ok_or_else`, `map_err`, `and_then`, `filter`,
`take`) are supported only in the documented individual/test forms.

## Iterators

Supported include:

- `map`, `filter`, `filter_map`, `fold`, `sum`, `count`, `any`, `all`
- `take_while(..).count()`, `skip_while(..).count()`
- `take(n).count()`, `skip(n).count()`, `rev().count()`, `bytes().count()`
- `find`, `position`, `rposition`, `min`, `max`, `min_by`, `max_by`, `min_by_key`, `max_by_key`
- `filter(..).min()/max()`, `filter(..).min_by_key()/max_by_key()`, `filter(..).min_by()/max_by()`
- `filter(..).position()`, `filter(..).find()`, `filter(..).last()`, `filter(..).any()/all()`, `filter(..).sum()`
- `enumerate`, `rev`, `take`, `skip`, `zip`, `chain`, `flat_map` (subset)
- `for` over Vecs, ranges, `split`/`lines`/`split_whitespace`, adapter chains

Not supported are arbitrary iterator trait bounds, generic
adapter combinations outside the tested patterns, and real `spawn` tasks.

## Async (D7)

- **Supported:** `async fn`, `async`/`async move` blocks, `.await`,
  `block_on`, and `join!` for ready futures (subset intrinsics), including
  yields in loops/`if`/`match`/`while let`.
- **Open:** async closures (`|x| async move { .. }`), async functions with
  struct returns, `await` in non-`async` fns, as well as real executor/
  spawn/waker semantics (oracle O32/O33). There is no IO/timer/
  thread executor.

## Formatting

- `format!`, `write!`, `writeln!`, `println!`/`print!`
- `{}`/`{:?}`/`{:#?}`/`{:#}`
- width, fill character, alignment `<`/`>`/`^`
- `{:x}`/`{:X}`/`{:b}`/`{:o}`, float precision `{:.p}`, `{:e}`/`{:E}`
- `Display`/`Debug` (derive and explicit) for the subset
- Limits: very large float magnitudes/precisions, full
  Unicode formatting, and arbitrary spec combinations are open.

## Filesystem / VFS

| API | Behavior |
|---|---|
| `fs::write`, `fs::read_to_string` | in-memory VFS |
| `fs::exists`, `fs::remove_file`, `fs::remove_dir`, `fs::remove_dir_all` | VFS |
| `fs::create_dir`, `fs::create_dir_all` | virtual directories |
| `fs::read_dir` | VFS listing, path normalization |
| `fs::rename`, `fs::copy` | VFS |
| `fs::file_size`, `fs::is_dir`, `fs::is_file` | VFS |

In the browser, the VFS is bound via OPFS/service worker; native runs
use the VFS mount driver. `std::env`, `time` (except `Duration`), `thread`, `net`, `Path`, and
`Metadata` are **not** part of the 1.0 subset. (Note: `std::path`
has been implemented as a String alias since v2.613.)

**D6 limits:** **`std::time::Duration` is implemented** (`from_secs`,
`from_millis`, `from_micros`, `from_nanos`, `new`, `from_secs_f64/f32`,
`as_secs/_millis/_micros/_nanos`, `subsec_*`, `as_secs_f64/f32`,
`checked_add/sub/mul/div`, arithmetic). **`std::env` is implemented
statically for wasm targets:** `var` → always `Err`, `var_os` → `None`,
`args()` → 0 arguments, `set_var`/`remove_var` trap (rustc-wasm parity).
**`SystemTime`/`UNIX_EPOCH` is implemented:** `UNIX_EPOCH`,
`SystemTime` i64 nanoseconds, `checked_add`, `duration_since` plus
`is_ok`/`is_err` and `if let Ok(d)`; `now()` remains
unimplemented on `wasm32-unknown-unknown` (trap). **`std::path` is implemented as a
String alias:** `Path`/`PathBuf`, `Path::new` (identity),
`file_name`/`extension`/`file_stem`/`parent` (Option<String>),
`components()` (split), `starts_with`, `to_string_lossy`; `is_absolute`
matches rustc-wasm (always `false` there). Export signatures with
`Option`/`Result`/`String`/`Vec` are correctly rejected under
`#![deny(improper_ctypes_definitions)]` (all six
`compile_fail` cases). D6: **28 green / 0 red / 6 rejected** (oracle,
v2.613).

## Host ABI (D4 prototype)

`hostabi/` (internal, not part of this public snapshot) is a host-side
prototype for `fs`, `path`, `time`, `env`, and
`io` (VFS/OPFS/Node adapters, capabilities, ABI v1). It is **not** wired into
`compiler::compile`, the emitter, or the glue path; the
existing builtins/VFS remain active.

- Tests: `node hostabi/run_hostabi.mjs` → **141/141 OK**;
  `node hostabi/demo_hostabi.mjs` is the end-to-end example.
- ABI v1: `wasmrust.*` imports or HostEnv block (memory mode, pointer
  1016), stable error codes, default-deny capabilities (`clock`, `env`,
  `args`, `cwd`, `fs`, `stdio`).
- Paths POSIX/UTF-8 and limited to the VFS; env only via allowlist (no
  `process.env` mirroring); clock deterministic (fixed default).
- `fs_roundtrip` runs as an E2E test across memory, Node adapter, fake OPFS,
  and import ABI. The file/handle ABI **v1** is finished on the host side
  (`file_open/read/write/seek/tell/flush/close`, `FileTable`, max. 64
  handles/128 MiB, flags/mode deny); the core still lacks the handle type and
  `std::fs::File`/`OpenOptions`. Memory-mode handles are ABI-2.
- The integration checklist (std paths, Path/Duration/`io::Error`,
  Result signatures, Result match, HostRuntime/capabilities, native libc,
  core handle type) is in `hostabi/INTEGRATION.md`; details in
  `hostabi/REPORT.md` and `hostabi/API-MATRIX.md`.

## Memory/index limits

- `v[i]` reads (scalar/String/bytes) check `0 <= i < len`; OOB → trap
  (rustc parity, `vec_index_oob`/`vec_string_read_oob`/
  `vec_byte_read_oob` green). Since the String-store fix, `v[i] = s` on
  `Vec<String>` is also checked (`vec_string_store_oob` green).
- **Bounds cases 23/23 green (11 path classes covered):** `StoreIndex`
  scalar/named/byte, `LoadAt` named, double-index reads (inner/outer),
  double-index store, and `StrSlice` (upper/lower bound) are checked.
  Additionally, `v[i].len()`/`is_empty()` (index/field/VecVec path)
  and `Vec::with_capacity` size overflows are guarded (F13/F14).
- **`entry()` binding form (fixed):** `let mut c = m.entry(k).or_insert(0);
  *c += 1;` writes back; differential **34/34**, oracle entry cases
  green. Open remain inline `*m.entry(..) += 1` and String entry bindings.

## Memory / smart pointers

- `Box<T>`: 1-pointer model; `Box::new`, deref reads, `Box::into_raw`/`from_raw`
  (C9 preparation, not yet complete)
- `Rc<T>`/`Arc<T>`: value subset, `clone` = value copy, `strong_count` = 1;
  **no** refcount/sharing
- `Cell<T>`/`RefCell<T>`: value subset (`get`/`set`/`replace`/`borrow`)
- `Cow<str>`/`Cow<[T]>`: value subset
- `mem`: `swap`, `replace`, `take`, `forget`, `drop`, `ManuallyDrop` subset,
  `needs_drop`, `size_of`/`align_of` (scalar types)
- `Drop` trait and auto-drops for the subset

## Open items (j2 report)

| API/area | Status |
|---|---|
| `Result<(), E>` (unit-Ok) in annotation/local/`match`/`if let` | **fixed** (oracle O68, 9/9 forms green) |
| chained Option/Result adapters (`ok_or`, `ok_or_else`, `map_err`, `and_then`, `filter`, `take`) | open (oracle O21; individual forms available) |
| `String::get_mut`, `String::rsplitn` | open |
| String field methods (`field.push_str(..)`, `field.as_str()` on a local field) | open (apps findings P0; `as_str` also on a local String variable P1) |
| tuple return with `String` | open (apps finding) |
| `Vec<char>` via `collect` | open (apps finding) |
| `HashMap::iter().next()`, `entry().and_modify` with String defaults | open (individual forms may be available) |
| `Rc`/`Arc` refcount + drop | intentionally value subset |
| real trait-object vtables, GATs | open (C3) |
| async state machine/`spawn` | subset (ready futures) |
| async closures, async struct return, `await` in sync fn (D7) | open (oracle O32/O33) |
| `std::time::Duration` (D6) | **implemented** (from_*/as_*/subsec_*/checked_*, arithmetic; oracle 8/8) |
| `std::env` (`var`/`var_os`/`args`/`set_var`/`remove_var`, WASM-static) (D6) | **implemented** (Err/None/0 args, set/remove trap) |
| `std::path` (`Path`/`PathBuf`) (D6) | **implemented** (oracle 7/7) |
| `SystemTime`/`UNIX_EPOCH`/`duration_since` (D6) | **implemented** (oracle 4/4) |
| export ABI rejection (`Option`/`Result`/`String`/`Vec`) | **implemented** (deny attribute, 6/6) |
| export ABI rejection (`Option`/`Result`/`String`/`Vec`) | open (6 compile_fail, v2.613) |
| `std::thread`, `std::net`, `Metadata` (D4) | open |
| Vec index bounds | 23/23 oracle cases green (store/named/byte/VecVec/LoadAt/StrSlice) |
| `entry()` binding form (`let mut c = entry().or_insert(0); *c += 1`) | fixed (entry reference); inline `*m.entry(..) += 1`/String bindings open |
| `push_str`/`push(char)` growth | open (O(n²), 10k×1 ≈ 500 MiB, 10k×4 ≈ 2.0 GiB guest) |
| unsafe pointer semantics | open (C9) |
| `proc-macros`, `build.rs` | T4, rejected in the 1.0 contract |

## How do I check an API?

```sh
wasmrustwasm check project.zip --json
wasmrustwasm build project.zip -o out.zip
```

If an API is missing, the typecheck names the method and the receiver type.
For new APIs: [`development.md`](development.md) and [`testing.md`](testing.md).

## Sources

- `compat/j2-std-report.json` (146/16)
- `compat/std-api-matrix.json` (1,032 modules)
- [`subset.md`](subset.md) — language/std limits
- [`usage.md`](usage.md) — CLI/JS API
