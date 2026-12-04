# T3-Korpus (Plattform/VFS)

Die Programme hier werden von `crates/compiler/tests/t3_corpus.rs` kompiliert
und über `scripts/wasm_vfs.mjs` mit Node ausgeführt. Kategorisiert werden sie
über den Dateinamen (`plattform_*`, `vfs_*`, `native_*` → `t3_plattform`).

## Konventionen

- Jedes Programm exportiert `run(n: i32) -> i32` und endet mit
  `// expect-run: N` (exakter Rückgabewert).
- Optional: `// mount: rel/pfad=inhalt` legt eine Datei im VFS an (eine Zeile,
  kein `\n`). `// out: rel/pfad=inhalt` prüft eine Datei, die `run` schreibt.
- Keine Netz-/Registry-Zugriffe; alles bleibt im temporären VFS.
- Neue Programme sollen nur die dokumentierte Std-Teilmenge nutzen
  (`docs/std-api.md`, `docs/subset.md`), damit der Korpus grün bleibt.

## Programme

| Datei | Prüfung |
|---|---|
| `native_ops.rs` | gemischte native Arithmetik/Schleifen |
| `vfs_basic.rs` | write/read/exists/file_size/is_file/remove_file |
| `vfs_copy_cleanup.rs` | copy/rename/read_dir/remove_dir_all + Ausgabedatei |
| `vfs_manifest_scan.rs` | Vendor-/Manifest-Baum lesen (read_dir, contains, file_size) |
| `vfs_registry_vendor.rs` | Vendor-/Registry-Baum (Alias-, Hyphen-Manifeste, Cargo-Config, missing-Dir) |
| `vfs_vendor_versions.rs` | Vendor-Versionen/Anforderungen (`0.1`, `^0.2.3`, `package`-Alias), Lockfile, Größen |
| `vfs_workspace_default_members.rs` | Workspace mit `default-members`, `..`-Pfad, lokalem Vendor und Cargo-Config |
| `vfs_workspace_tree.rs` | Workspace-Baum (Member, Vendor, Manifest-/Rust-Datei-Zählung, Ausgabe) |
| `vfs_mount_read.rs` | gemountete Dateien, Größen, Verzeichnisse |
| `vfs_normalize.rs` | Pfadnormalisierung (`./`, `..`) |
| `vfs_read_dir.rs` | Listing, Pfadvarianten, fehlende Verzeichnisse |
| `vfs_recursive.rs` | create_dir_all/remove_dir_all |
| `vfs_rename_copy.rs` | rename/copy/remove_file |
| `vfs_tree_walk.rs` | rekursiver Baum-Walk (Stack/Hilfsfunktion), Zähler + Ausgabe |
| `vfs_write_out.rs` | schreibt `out/…` für die `out:`-Prüfung |
