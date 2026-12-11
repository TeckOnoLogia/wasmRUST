# FAQ

## What is wasmRUST?

A standalone compiler for a defined Rust subset that emits
WebAssembly directly (no LLVM, no cargo/wasm-bindgen in the
production path). It can compile itself (fixpoint).

## Is this already 1.0?

No. The current state is an **Early Preview** (v2.704). T0/T1 are
production-usable; T2/T3 and native signing are being expanded. The
goal.md metric is at **51.8% "done" / 75.9% weighted** (as of
v2.704); this is deliberately counted conservatively (whole work packages).
(`goal.md` is internal and not part of this public snapshot.)

## When is the next public snapshot?

An upload is planned **as many Fridays as possible** (best effort, manually
by the maintainer, tag `snapshot-YYYY-MM-DD`). Until 1.0 these are
**pre-releases**; some weeks may be skipped. The latest Friday snapshot
is the public reference.

## Is this normal Rust?

No. It is a **subset**. T0/T1 are fully supported, T2 is a
std subset, T3 needs vendor sources, T4 is rejected. The details
are in [`subset.md`](subset.md) and [`std-api.md`](std-api.md).

## Can I build my existing Cargo project?

If it is T0/T1 (no external crates, no build scripts/proc macros):
yes. For T2/T3 only if the APIs used are in the matrix and
registry crates are available as `vendor/<name>`. `probe` classifies the
project.

```sh
wasmrustwasm probe project.zip
wasmrustwasm check project.zip --json
wasmrustwasm build project.zip -o out.zip
```

## What exactly does T4 mean?

`build.rs`, proc macros, native link dependencies, and similar
build-time dependencies. They are **rejected** in the 1.0 contract;
`--allow-unsupported` forces the attempt but is not a support promise.
Since v2.654 the J2 report lists `proc-macros` and `build.rs` explicitly as
**documented boundaries** (not open work): they require rustc/cargo-side
expansion, while the selfhost path is deliberately cargo-free and the T4
gate rejects them by design.

## Why is the WASM file so large?

`compiler.wasm` contains the entire compiler (lexer, parser, typecheck, IR,
emitter, selfhost). Approx. 18.6 MB, gzip approx. 2.4 MB. That is the price for a
compiler that runs in the browser without a server.

## How fast is the browser compiler?

On a typical laptop: T0 example ~0.5 s; stress with 20,000 functions
~1.3–1.4 s at ~230 MiB guest peak. The budgets are in the browser smoke.

## Why does my program trap without a message?

`panic!`/`assert!`/`unreachable!` produce a trap in Wasm. There is currently
no panic message/hook in the browser. The trap is intentional; the message
is an open C10 item.

## Why does `v[i]` trap out of bounds?

For scalar, String, and byte reads, the compiler has checked
`0 <= i < len` since the bounds fix and traps on OOB like rustc (`vec_index_oob`,
`vec_string_read_oob`, `vec_byte_read_oob` green). Since the String-store fix
this also applies to `v[i] = s` on `Vec<String>` (`vec_string_store_oob`
green). Since the kernel P0 fix, **23/23 bounds oracle cases are green**
(store/named/byte/VecVec/LoadAt/StrSlice). The `entry()` binding form
now writes back; open remain inline `*m.entry(..) += 1` (parser)
and String entry bindings (value copy).

## Is there `std::path`/`std::time`/`std::env`?

Partially: `std::path` (`Path`/`PathBuf`, `Path::new`, `file_name`, …),
`Duration`/`UNIX_EPOCH`, and a WASM-static `std::env` (`var`=Err,
`args`=0) exist in the core. `SystemTime::now()`, threads, and networking
are missing; the D6 platform oracles are mostly red in this environment
(32 red, 1 extension; toolchain-dependent). `hostabi/` (internal, not part
of this public snapshot) contains a host-side prototype for
`fs`/`path`/`time`/`env`/`io` with VFS/OPFS/Node,
capabilities, and ABI v1 (**141/141** tests), but not yet wired into
`build`/`run`. `fs_roundtrip` runs as an E2E test across the memory, Node,
fake OPFS, and import-ABI paths. The file/handle ABI **v1** (`file_*`,
max. 64 handles/128 MiB) is finished on the host side; the core still lacks
the handle type and `std::fs::File`/`OpenOptions`. Checklist:
`hostabi/INTEGRATION.md`.

## Why does `std::fs` work in the browser?

File I/O runs through a **VFS ABI** (OPFS/service worker), not through the
host filesystem. `read_dir`, `write`, `rename`, `copy`, etc. are available in the
subset via the VFS. `std::path` (`Path`/`PathBuf`), `std::time`
(`Duration`/`UNIX_EPOCH`), and `std::env::var` are open (D6); `std::thread`,
`std::net`, and `Metadata` as well (D4).

## Why are maps slower than in Rust?

`HashMap`/`BTreeMap` are implemented as Vec-based containers. That is sufficient for small
and medium projects, but not for high-performance
index structures. BTree containers sort during iteration. Also
`String::push_str`/`push(char)` allocate a new buffer per call;
many calls in loops are O(n²) and drive the guest memory
(5k×2 ≈ 250 MiB, 10k×1 ≈ 500 MiB, 10k×4 characters ≈ 2.0 GiB, 100k OOM).

## Does wasmRUST support traits/generics/async?

Partially: traits with bounds/default methods/operator traits, generics with
monomorphization, `dyn Trait` statically. Async is a **ready-future
subset**: `async fn`/blocks, `.await`, `block_on`, `join!`; real vtables,
GATs, a real executor/`spawn`, as well as async closures and async
struct returns are missing.

## Can I build native binaries?

Yes, via the C backend path:

```sh
wasmrustwasm build-native app.zip -o out --binary run --run 5
```

Produces C, shared library, static library, binary, and optionally a
macOS `.app`. Cross targets: `--target`; cross-linking needs `zig`.
Details: [`native.md`](native.md).

## How do I sign/notarize a `.app`?

```sh
node scripts/native_sign.mjs --path out/demo.app --dry-run
node scripts/native_sign.mjs --path out/demo.app \
  --identity "Developer ID Application: …" \
  --notary-profile "wasmrust-notary"
```

Without certificates/Apple ID it stays unsigned; the report documents that.

## How do I update `dist/`?

```sh
./scripts/check_all.sh     # builds compiler.wasm
./scripts/dist.sh          # creates dist/ + hashes
```

`dist.sh` refuses a stale Wasm (sources newer than the Wasm).

## How do I publish?

The public staging is built via `scripts/public_sync.sh`. Push only
by the owner/Friday run. No internal MDs, no PII.

## Where do I find examples?

- `examples/rust100/` — rustc 1.100 oracle
- `examples/apps/` — combined apps
- `examples/t3/` — platform/VFS cases
- `examples/builder_web/` — browser builder
- [`tutorial-t0.md`](tutorial-t0.md) — getting started

## Where do I report bugs?

If the repo is public: issue with a minimal example, `check --json` output,
version (`VERSION`), target, and expected behavior. No personal
data in issues.
