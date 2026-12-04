# T3 corpus (platform/VFS)

The programs here are compiled by `crates/compiler/tests/t3_corpus.rs`
and executed with Node via `scripts/wasm_vfs.mjs`. They are categorized
by file name (`plattform_*`, `vfs_*`, `native_*` → `t3_plattform`).

## Conventions

- Every program exports `run(n: i32) -> i32` and ends with
  `// expect-run: N` (exact return value).
- Optional: `// mount: rel/path=content` creates a file in the VFS (one line,
  no `\n`). `// out: rel/path=content` checks a file that `run` writes.
- No network/registry access; everything stays in the temporary VFS.
- New programs should only use the documented std subset
  (`docs/std-api.md`, `docs/subset.md`) so the corpus stays green.

## Programs

| File | Check |
|---|---|
| `native_ops.rs` | mixed native arithmetic/loops |
| `vfs_basic.rs` | write/read/exists/file_size/is_file/remove_file |
| `vfs_copy_cleanup.rs` | copy/rename/read_dir/remove_dir_all + output file |
| `vfs_manifest_scan.rs` | read vendor/manifest tree (read_dir, contains, file_size) |
| `vfs_registry_vendor.rs` | vendor/registry tree (alias, hyphen manifests, Cargo config, missing dir) |
| `vfs_vendor_versions.rs` | vendor versions/requirements (`0.1`, `^0.2.3`, `package` alias), lockfile, sizes |
| `vfs_workspace_default_members.rs` | workspace with `default-members`, `..` path, local vendor, and Cargo config |
| `vfs_workspace_tree.rs` | workspace tree (members, vendor, manifest/Rust file counts, output) |
| `vfs_mount_read.rs` | mounted files, sizes, directories |
| `vfs_normalize.rs` | path normalization (`./`, `..`) |
| `vfs_read_dir.rs` | listing, path variants, missing directories |
| `vfs_recursive.rs` | create_dir_all/remove_dir_all |
| `vfs_rename_copy.rs` | rename/copy/remove_file |
| `vfs_tree_walk.rs` | recursive tree walk (stack/helper function), counters + output |
| `vfs_write_out.rs` | writes `out/…` for the `out:` check |
