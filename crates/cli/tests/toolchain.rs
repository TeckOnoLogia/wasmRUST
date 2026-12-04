use std::collections::BTreeMap;
use std::fs;
use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_wasmrustwasm")
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .to_path_buf()
}

fn tmp_dir(name: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!(
        "wasmrustwasm_tc_{}_{}",
        name,
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).expect("tmp");
    p
}

fn host_key() -> &'static str {
    if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        "darwin-aarch64"
    } else if cfg!(all(target_os = "macos", target_arch = "x86_64")) {
        "darwin-x86_64"
    } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        "linux-x86_64"
    } else if cfg!(all(target_os = "linux", target_arch = "aarch64")) {
        "linux-aarch64"
    } else {
        "windows-x86_64"
    }
}

fn output(args: &[&str]) -> std::process::Output {
    Command::new(bin())
        .args(args)
        .output()
        .expect("cli starten")
}

fn json(out: &std::process::Output) -> Value {
    let text = String::from_utf8_lossy(&out.stdout);
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("json: {e}\nstdout: {text}"))
}

fn project_zip(dir: &Path) -> PathBuf {
    let cargo = "[package]\nname = \"tc_demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n";
    let lib = "#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 { n + 1 }\n";
    let mut map: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    map.insert(String::from("Cargo.toml"), cargo.as_bytes().to_vec());
    map.insert(String::from("src/lib.rs"), lib.as_bytes().to_vec());
    let mut buf = Vec::new();
    zipio::write_zip_store(&map, Cursor::new(&mut buf)).expect("zip");
    let p = dir.join("projekt.zip");
    fs::write(&p, buf).expect("zip write");
    p
}

fn zip_with(dir: &Path, name: &str, entries: &[(&str, &[u8], u32)]) -> PathBuf {
    let path = dir.join(name);
    let f = fs::File::create(&path).expect("zip create");
    let mut zw = zip::ZipWriter::new(f);
    for (n, data, mode) in entries {
        let opts = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored)
            .unix_permissions(*mode);
        zw.start_file(*n, opts).expect("zip entry");
        zw.write_all(data).expect("zip write");
    }
    zw.finish().expect("zip finish");
    path
}

fn hash_via_cli(path: &Path) -> (String, u64) {
    let out = output(&["toolchain", "verify", &path.to_string_lossy(), "--json"]);
    assert!(out.status.success(), "verify: {}", String::from_utf8_lossy(&out.stderr));
    let v = json(&out);
    (
        v["sha256"].as_str().expect("sha").to_string(),
        v["bytes"].as_u64().expect("bytes"),
    )
}

fn write_manifest(dir: &Path, archive: &Path, sha: &str, bytes: u64, name: &str) -> PathBuf {
    let host = host_key();
    let m = serde_json::json!({
        "schema": 1,
        "kind": "zig",
        "version": "0.13.0",
        "license": "MIT",
        "targets": ["x86_64-unknown-linux-musl"],
        "urls": {
            host: {
                "url": format!("file://{}", archive.display()),
                "sha256": sha,
                "bytes": bytes,
                "archive": "zip",
                "strip_components": 1,
                "root": "zig-0.13.0",
                "binary": "zig",
            }
        }
    });
    let p = dir.join(name);
    fs::write(&p, serde_json::to_string_pretty(&m).expect("json") + "\n").expect("manifest");
    p
}

#[test]
fn toolchain_list_and_doctor_manifest() {
    let tmp = tmp_dir("list");
    let cache = tmp.join("cache");
    let manifest = repo_root().join("toolchains").join("zig.json");
    let out = output(&[
        "toolchain",
        "list",
        "--json",
        "--manifest",
        &manifest.to_string_lossy(),
        "--cache-dir",
        &cache.to_string_lossy(),
    ]);
    assert!(out.status.success(), "list: {}", String::from_utf8_lossy(&out.stderr));
    let v = json(&out);
    assert_eq!(v["kind"], "toolchain-list");
    assert_eq!(v["manifest"]["version"], "0.13.0");
    assert_eq!(v["manifest"]["license"], "MIT");
    assert!(v["manifest"]["hosts"].as_array().unwrap().len() >= 6);

    let out = output(&[
        "toolchain",
        "doctor",
        "--json",
        "--manifest",
        &manifest.to_string_lossy(),
        "--cache-dir",
        &cache.to_string_lossy(),
    ]);
    assert!(out.status.success(), "doctor: {}", String::from_utf8_lossy(&out.stderr));
    let d = json(&out);
    assert_eq!(d["kind"], "toolchain-doctor");
    assert_eq!(d["ok"], true);
    let checks = d["checks"].as_array().expect("checks");
    assert!(checks
        .iter()
        .any(|c| c["name"] == "host-entry" && c["ok"] == true));
    assert!(checks.iter().any(|c| c["name"] == "installed"));
}

#[test]
fn toolchain_install_offline_ohne_cache() {
    let tmp = tmp_dir("offline");
    let cache = tmp.join("cache");
    let manifest = repo_root().join("toolchains").join("zig.json");
    let out = output(&[
        "toolchain",
        "install",
        "zig@0.13.0",
        "--offline",
        "--manifest",
        &manifest.to_string_lossy(),
        "--cache-dir",
        &cache.to_string_lossy(),
    ]);
    assert!(!out.status.success());
    let text = String::from_utf8_lossy(&out.stderr);
    assert!(text.contains("offline"), "stderr: {text}");
    assert!(!cache.join("zig-0.13.0").exists());
}

#[test]
fn toolchain_install_from_file_und_cache() {
    let tmp = tmp_dir("install");
    let bin_script = b"#!/bin/sh\nif [ \"$1\" = version ]; then echo 0.13.0; fi\n";
    let archive = zip_with(
        &tmp,
        "zig.zip",
        &[("zig-0.13.0/zig", bin_script, 0o755)],
    );
    let (sha, bytes) = hash_via_cli(&archive);
    let manifest = write_manifest(&tmp, &archive, &sha, bytes, "manifest.json");
    let cache = tmp.join("cache");
    let out = output(&[
        "toolchain",
        "install",
        "zig@0.13.0",
        "--manifest",
        &manifest.to_string_lossy(),
        "--from-file",
        &archive.to_string_lossy(),
        "--cache-dir",
        &cache.to_string_lossy(),
        "--json",
    ]);
    assert!(out.status.success(), "install: {}", String::from_utf8_lossy(&out.stderr));
    let v = json(&out);
    assert_eq!(v["ok"], true);
    assert_eq!(v["version"], "0.13.0");
    let installed = PathBuf::from(v["path"].as_str().expect("path"));
    assert!(installed.join("zig").is_file());
    assert!(installed.join(".wasmrust-toolchain.json").is_file());

    let out = output(&[
        "toolchain",
        "list",
        "--json",
        "--manifest",
        &manifest.to_string_lossy(),
        "--cache-dir",
        &cache.to_string_lossy(),
    ]);
    let l = json(&out);
    assert_eq!(l["installed"].as_array().unwrap().len(), 1);
    assert_eq!(l["installed"][0]["version"], "0.13.0");
}

#[test]
fn toolchain_install_checksum_fehler() {
    let tmp = tmp_dir("checksum");
    let archive = zip_with(
        &tmp,
        "zig.zip",
        &[("zig-0.13.0/zig", b"#!/bin/sh\nexit 0\n".as_slice(), 0o755)],
    );
    let manifest = write_manifest(
        &tmp,
        &archive,
        "0000000000000000000000000000000000000000000000000000000000000000",
        1,
        "manifest.json",
    );
    let cache = tmp.join("cache");
    let out = output(&[
        "toolchain",
        "install",
        "zig@0.13.0",
        "--manifest",
        &manifest.to_string_lossy(),
        "--from-file",
        &archive.to_string_lossy(),
        "--cache-dir",
        &cache.to_string_lossy(),
    ]);
    assert!(!out.status.success());
    let text = String::from_utf8_lossy(&out.stderr);
    assert!(text.contains("sha256") || text.contains("groesse"), "stderr: {text}");
    assert!(!cache.join("zig-0.13.0").exists());
}

#[test]
fn toolchain_install_rejects_traversal() {
    let tmp = tmp_dir("traversal");
    let archive = zip_with(
        &tmp,
        "zig.zip",
        &[
            ("zig-0.13.0/zig", b"#!/bin/sh\nexit 0\n".as_slice(), 0o755),
            ("../evil.txt", b"evil".as_slice(), 0o644),
        ],
    );
    let (sha, bytes) = hash_via_cli(&archive);
    let manifest = write_manifest(&tmp, &archive, &sha, bytes, "manifest.json");
    let cache = tmp.join("cache");
    let out = output(&[
        "toolchain",
        "install",
        "zig@0.13.0",
        "--manifest",
        &manifest.to_string_lossy(),
        "--from-file",
        &archive.to_string_lossy(),
        "--cache-dir",
        &cache.to_string_lossy(),
    ]);
    assert!(!out.status.success());
    let text = String::from_utf8_lossy(&out.stderr);
    assert!(text.contains("archiv-name") || text.contains(".."), "stderr: {text}");
    assert!(!tmp.join("evil.txt").exists());
    assert!(!cache.join("evil.txt").exists());
}

#[cfg(unix)]
#[test]
fn toolchain_install_rejects_symlink() {
    let tmp = tmp_dir("symlink");
    let path = tmp.join("zig.zip");
    let f = fs::File::create(&path).expect("zip create");
    let mut zw = zip::ZipWriter::new(f);
    let opts = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Stored)
        .unix_permissions(0o755);
    zw.start_file("zig-0.13.0/zig", opts).expect("zig");
    zw.write_all(b"#!/bin/sh\nexit 0\n").expect("zig write");
    zw.add_symlink("zig-0.13.0/link", "ziel", opts)
        .expect("symlink");
    zw.finish().expect("zip finish");
    let archive = path;
    let (sha, bytes) = hash_via_cli(&archive);
    let manifest = write_manifest(&tmp, &archive, &sha, bytes, "manifest.json");
    let cache = tmp.join("cache");
    let out = output(&[
        "toolchain",
        "install",
        "zig@0.13.0",
        "--manifest",
        &manifest.to_string_lossy(),
        "--from-file",
        &archive.to_string_lossy(),
        "--cache-dir",
        &cache.to_string_lossy(),
    ]);
    assert!(!out.status.success());
    let text = String::from_utf8_lossy(&out.stderr);
    assert!(text.contains("symlink"), "stderr: {text}");
    assert!(!cache.join("zig-0.13.0").exists());
}

#[test]
fn toolchain_install_offline_aus_archiv_cache() {
    let tmp = tmp_dir("offcache");
    let archive = zip_with(
        &tmp,
        "zig.zip",
        &[("zig-0.13.0/zig", b"#!/bin/sh\nexit 0\n".as_slice(), 0o755)],
    );
    let (sha, bytes) = hash_via_cli(&archive);
    let manifest = write_manifest(&tmp, &archive, &sha, bytes, "manifest.json");
    let cache = tmp.join("cache");
    let first = output(&[
        "toolchain",
        "install",
        "zig@0.13.0",
        "--manifest",
        &manifest.to_string_lossy(),
        "--cache-dir",
        &cache.to_string_lossy(),
    ]);
    assert!(first.status.success(), "erster install: {}", String::from_utf8_lossy(&first.stderr));
    fs::remove_dir_all(cache.join("zig-0.13.0")).expect("install entfernen");
    let second = output(&[
        "toolchain",
        "install",
        "zig@0.13.0",
        "--offline",
        "--manifest",
        &manifest.to_string_lossy(),
        "--cache-dir",
        &cache.to_string_lossy(),
    ]);
    assert!(
        second.status.success(),
        "offline aus cache: {}",
        String::from_utf8_lossy(&second.stderr)
    );
    assert!(cache.join("zig-0.13.0").join(host_key()).join("zig").is_file());
}

#[cfg(unix)]
#[test]
fn build_native_fake_provider_cross() {
    use std::os::unix::fs::PermissionsExt;

    let tmp = tmp_dir("fake");
    let plugin_dir = tmp.join("plugin");
    fs::create_dir_all(&plugin_dir).expect("plugin dir");
    let fake_cc = plugin_dir.join("fake-cc");
    let fake_ar = plugin_dir.join("fake-ar");
    let fake_zig = plugin_dir.join("fake-zig");
    fs::write(
        &fake_cc,
        "#!/bin/sh\nout=\"\"\nwhile [ $# -gt 0 ]; do if [ \"$1\" = -o ]; then shift; out=\"$1\"; fi; shift; done\n[ -n \"$out\" ] && printf FAKEOBJ > \"$out\"\nexit 0\n",
    )
    .expect("cc");
    fs::write(
        &fake_ar,
        "#!/bin/sh\nprintf '!<arch>\\n' > \"$2\"\nexit 0\n",
    )
    .expect("ar");
    fs::write(
        &fake_zig,
        "#!/bin/sh\necho \"$@\" >> \"$(dirname \"$0\")/zig.args\"\nif [ \"$1\" = version ]; then echo 0.13.0; exit 0; fi\nif [ \"$1\" = cc ]; then shift; out=\"\"; while [ $# -gt 0 ]; do if [ \"$1\" = -o ]; then shift; out=\"$1\"; fi; shift; done; [ -n \"$out\" ] && printf FAKEZIG > \"$out\"; exit 0; fi\nexit 0\n",
    )
    .expect("zig");
    for p in [&fake_cc, &fake_ar, &fake_zig] {
        let mut m = fs::metadata(p).expect("meta").permissions();
        m.set_mode(0o755);
        fs::set_permissions(p, m).expect("chmod");
    }
    let plugin = serde_json::json!({
        "schema": 1,
        "kind": "custom",
        "name": "fake",
        "version": "1.2.3",
        "license": "test",
        "hosts": [host_key()],
        "targets": ["x86_64-unknown-linux-musl"],
        "cc": {"program": "fake-cc", "args": []},
        "ar": {"program": "fake-ar", "args": []},
        "zig": {"program": "fake-zig", "args": [], "rewrite_target": true}
    });
    fs::write(
        plugin_dir.join("fake.json"),
        serde_json::to_string_pretty(&plugin).expect("json"),
    )
    .expect("plugin");
    let project = project_zip(&tmp);
    let out_dir = tmp.join("out");
    let out = output(&[
        "build-native",
        &project.to_string_lossy(),
        "-o",
        &out_dir.to_string_lossy(),
        "--target",
        "x86_64-unknown-linux-musl",
        "--shared",
        "--link",
        "--toolchain",
        "plugin:fake",
        "--toolchain-dir",
        &plugin_dir.to_string_lossy(),
    ]);
    assert!(
        out.status.success(),
        "build-native: {}\n{}",
        String::from_utf8_lossy(&out.stderr),
        String::from_utf8_lossy(&out.stdout)
    );
    assert!(out_dir.join("tc_demo_x86_64-unknown-linux-musl.o").is_file());
    assert!(out_dir.join("tc_demo_x86_64-unknown-linux-musl.a").is_file());
    assert!(out_dir.join("tc_demo_x86_64-unknown-linux-musl.so").is_file());
    assert!(out_dir.join("tc_demo").is_file());
    let mf = out_dir.join("tc_demo.native.json");
    let v: Value = serde_json::from_str(&fs::read_to_string(&mf).expect("manifest")).expect("json");
    assert_eq!(v["toolchain"]["provider"], "fake");
    assert_eq!(v["toolchain"]["version"], "1.2.3");
    assert_eq!(v["toolchain"]["source"], "plugin");
    assert_eq!(v["toolchain"]["targetSupported"], true);
    let args = fs::read_to_string(plugin_dir.join("zig.args")).expect("zig args");
    assert!(
        args.contains("-target x86_64-linux-musl"),
        "ziel wurde nicht auf zig-namen uebersetzt: {args}"
    );
}

#[test]
fn build_native_unbekannte_toolchain() {
    let tmp = tmp_dir("unknown");
    let project = project_zip(&tmp);
    let out = output(&[
        "build-native",
        &project.to_string_lossy(),
        "-o",
        &tmp.join("out").to_string_lossy(),
        "--target",
        "x86_64-unknown-linux-musl",
        "--toolchain",
        "bogus",
    ]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("unbekannte toolchain"));
}

#[test]
fn build_native_leere_path_toolchain() {
    let tmp = tmp_dir("emptypath");
    let project = project_zip(&tmp);
    let empty = tmp.join("empty");
    fs::create_dir_all(&empty).expect("empty");
    let out = output(&[
        "build-native",
        &project.to_string_lossy(),
        "-o",
        &tmp.join("out").to_string_lossy(),
        "--target",
        "x86_64-unknown-linux-musl",
        "--toolchain",
        "path:",
        "--toolchain-dir",
        &empty.to_string_lossy(),
    ]);
    assert!(!out.status.success());
    let text = String::from_utf8_lossy(&out.stderr);
    assert!(text.contains("path:") || text.contains("toolchain-dir"), "stderr: {text}");
}

#[test]
fn managed_zig_cross_shared_link() {
    let list = output(&["toolchain", "list", "--json"]);
    if !list.status.success() {
        eprintln!("managed zig: toolchain list fehlgeschlagen -> skip");
        return;
    }
    let v = json(&list);
    let has_managed = v["installed"]
        .as_array()
        .map(|a| a.iter().any(|t| t["kind"] == "zig"))
        .unwrap_or(false);
    if !has_managed {
        eprintln!("managed zig nicht installiert -> skip (toolchain install zig@0.13.0)");
        return;
    }
    let tmp = tmp_dir("managed_zig");
    let project = project_zip(&tmp);
    let cases: &[(&str, &str, &str)] = &[
        ("x86_64-unknown-linux-gnu", "x86_64-unknown-linux-gnu", "elf"),
        ("x86_64-unknown-linux-musl", "x86_64-unknown-linux-musl", "elf"),
        ("x86_64-pc-windows-gnu", "x86_64-pc-windows-gnu", "pe"),
    ];
    for (target, safe, kind) in cases {
        let out_dir = tmp.join(safe);
        let out = output(&[
            "build-native",
            &project.to_string_lossy(),
            "-o",
            &out_dir.to_string_lossy(),
            "--target",
            target,
            "--shared",
            "--binary",
            "run",
            "--link",
            "--toolchain",
            "zig",
        ]);
        assert!(
            out.status.success(),
            "{target}: {}\n{}",
            String::from_utf8_lossy(&out.stderr),
            String::from_utf8_lossy(&out.stdout)
        );
        let ext = if *kind == "pe" { "dll" } else { "so" };
        let shared = out_dir.join(format!("tc_demo_{target}.{ext}"));
        assert!(shared.is_file(), "{target}: shared fehlt");
        assert!(fs::metadata(&shared).expect("shared").len() > 0);
        let bin = if *kind == "pe" {
            out_dir.join("tc_demo.exe")
        } else {
            out_dir.join("tc_demo")
        };
        let b = fs::read(&bin).expect("binary");
        if *kind == "elf" {
            assert_eq!(&b[0..4], b"\x7fELF", "{target}: kein ELF");
        } else {
            assert!(b.len() >= 2 && b[0] == b'M' && b[1] == b'Z', "{target}: kein PE");
        }
        let mf = out_dir.join("tc_demo.native.json");
        let mv: Value =
            serde_json::from_str(&fs::read_to_string(&mf).expect("manifest")).expect("json");
        assert_eq!(mv["toolchain"]["provider"], "zig", "{target}: provider");
        assert_eq!(mv["toolchain"]["managed"], true, "{target}: managed");
        assert_eq!(mv["toolchain"]["targetSupported"], true, "{target}: target");
        assert!(mv["toolchain"]["version"].as_str().is_some(), "{target}: version");
    }
}
