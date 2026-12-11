use std::collections::BTreeMap;
use std::io::Cursor;

use backend::{BuildOptions, CompileBackend, ManifestFile};
use zipio::Project;

fn zip_bytes(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut map: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for (name, data) in files {
        map.insert((*name).to_string(), data.to_vec());
    }
    let mut buf = Vec::new();
    zipio::write_zip_store(&map, Cursor::new(&mut buf)).expect("zip schreiben");
    buf
}

fn read_output_zip(bytes: &[u8]) -> BTreeMap<String, Vec<u8>> {
    let mut out = BTreeMap::new();
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).expect("out-zip öffnen");
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).expect("entry");
        let name = entry.name().expect("entry name").to_string();
        assert_eq!(
            entry.compression(),
            zip::CompressionMethod::Stored,
            "datei {name} ist nicht store-only"
        );
        let mut buf = Vec::new();
        std::io::Read::read_to_end(&mut entry, &mut buf).expect("entry lesen");
        out.insert(name, buf);
    }
    out
}

#[test]
fn e2e_minimal_mode_kein_deb() {
    let cargo = r#"
[package]
name = "adder"
version = "0.1.0"
edition = "2021"
"#;
    let lib = r#"
#[no_mangle]
pub extern "C" fn add(a: i32, b: i32) -> i32 { a + b }

#[no_mangle]
pub extern "C" fn double_it(x: i32) -> i32 { x * 2 }
"#;
    let manifest = r#"
[glue]
mode = "minimal"
"#;
    let input = zip_bytes(&[
        ("Cargo.toml", cargo.as_bytes()),
        ("src/lib.rs", lib.as_bytes()),
        ("wasmrustwasm.toml", manifest.as_bytes()),
    ]);
    let project: Project = zipio::read_project(Cursor::new(input)).expect("input lesen");
    let cargo_src = String::from_utf8_lossy(project.get("Cargo.toml").expect("cargo")).to_string();
    let manifest_src = project
        .get("wasmrustwasm.toml")
        .map(|v| String::from_utf8_lossy(v).to_string())
        .unwrap_or_default();
    let manifest_file: ManifestFile = backend::manifest_from_toml(&manifest_src).expect("manifest");
    let opts = BuildOptions::from_manifest(
        &backend::read_crate_name(&cargo_src).expect("crate name"),
        &manifest_file,
        &Default::default(),
    )
    .expect("opts");

    let out = backend_wasmrustwasm::CompilerBackend::new()
        .build(&project, &opts)
        .expect("build läuft");

    let mut buf = Vec::new();
    let mut map: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    map.insert(format!("{}.wasm", opts.glue_name), out.wasm.clone());
    map.insert(format!("{}.js", opts.glue_name), out.glue_js.clone().into_bytes());
    map.insert(
        format!("{}.d.ts", opts.glue_name),
        out.types_ts.clone().into_bytes(),
    );
    map.insert("index.html".to_string(), out.demo_html.clone().into_bytes());
    zipio::write_zip_store(&map, Cursor::new(&mut buf)).expect("out zip");
    let files = read_output_zip(&buf);

    assert!(files.contains_key("adder.wasm"));
    let js = String::from_utf8(files.get("adder.js").expect("glue js").clone()).unwrap();
    assert!(js.contains("\"add\""));
    assert!(js.contains("\"double_it\""));
    assert!(js.contains("WebAssembly.instantiate"));

    let dts = String::from_utf8(files.get("adder.d.ts").expect("d.ts").clone()).unwrap();
    assert!(dts.contains("interface AdderExports"), "d.ts: {dts}");
    assert!(
        dts.contains("add(arg0: number, arg1: number): number;"),
        "d.ts ohne add-signatur: {dts}"
    );
    assert!(
        dts.contains("double_it(arg0: number): number;"),
        "d.ts ohne double_it-signatur: {dts}"
    );
    assert!(dts.contains("Promise<AdderExports>"), "d.ts ohne load: {dts}");

    let html = String::from_utf8(files.get("index.html").expect("index.html").clone()).unwrap();
    assert!(html.contains("<title>adder</title>"), "html: {html}");
    assert!(html.contains("./adder.js"), "html ohne glue-import: {html}");
    assert!(html.contains("\"name\":\"double_it\""), "html ohne meta: {html}");

    let wasm = files.get("adder.wasm").expect("wasm");
    assert_eq!(&wasm[0..4], b"\0asm");
}

#[test]
fn e2e_minimal_glue_syntax() {
    let cargo = r#"
[package]
name = "demo"
version = "0.1.0"
edition = "2021"
"#;
    let lib = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { n + 1 }
"#;
    let input = zip_bytes(&[
        ("Cargo.toml", cargo.as_bytes()),
        ("src/lib.rs", lib.as_bytes()),
    ]);
    let project: Project = zipio::read_project(Cursor::new(input)).expect("input lesen");
    let cargo_src = String::from_utf8_lossy(project.get("Cargo.toml").expect("cargo")).to_string();
    let opts = BuildOptions::from_manifest(
        &backend::read_crate_name(&cargo_src).expect("crate name"),
        &ManifestFile::default(),
        &Default::default(),
    )
    .expect("opts");
    let out = backend_wasmrustwasm::CompilerBackend::new()
        .build(&project, &opts)
        .expect("build läuft");
    assert!(!out.glue_js.contains("let instance = null;"));
    assert!(out.glue_js.contains("instanceState"));
    let dir = temp_dir("minimal_glue_syntax");
    let js = dir.join("demo.mjs");
    std::fs::write(&js, out.glue_js.as_bytes()).expect("glue schreiben");
    let check = std::process::Command::new("node")
        .arg("--check")
        .arg(&js)
        .output()
        .expect("node");
    assert!(
        check.status.success(),
        "glue-syntax: {}",
        String::from_utf8_lossy(&check.stderr)
    );
}

#[test]
fn e2e_bindgen_mode_abgelehnt() {
    let cargo = r#"
[package]
name = "hello-bindgen"
version = "0.1.0"
edition = "2021"
"#;
    let lib = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { n + 1 }
"#;
    let input = zip_bytes(&[
        ("Cargo.toml", cargo.as_bytes()),
        ("src/lib.rs", lib.as_bytes()),
    ]);
    let project: Project = zipio::read_project(Cursor::new(input)).expect("input lesen");
    let cargo_src = String::from_utf8_lossy(project.get("Cargo.toml").expect("cargo")).to_string();
    let mut ov = backend::Overrides::default();
    ov.glue_mode = Some(backend::GlueMode::Bindgen);
    let opts = BuildOptions::from_manifest(
        &backend::read_crate_name(&cargo_src).expect("crate name"),
        &ManifestFile::default(),
        &ov,
    )
    .expect("opts");
    let err = backend_wasmrustwasm::CompilerBackend::new()
        .build(&project, &opts)
        .err()
        .expect("bindgen muss abgelehnt werden");
    let text = format!("{err}");
    assert!(text.contains("glue mode"), "fehler: {text}");
}
#[test]
fn e2e_default_backend_wasmrustwasm() {
    let cargo = r#"
[package]
name = "demo"
version = "0.1.0"
edition = "2021"
"#;
    let lib = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { n + 1 }
"#;
    let input = zip_bytes(&[
        ("Cargo.toml", cargo.as_bytes()),
        ("src/lib.rs", lib.as_bytes()),
    ]);
    let dir = std::env::temp_dir().join("wasmrustwasm_e2e_default");
    std::fs::create_dir_all(&dir).expect("tmp");
    let in_zip = dir.join("demo.zip");
    let out_zip = dir.join("demo-out.zip");
    std::fs::write(&in_zip, &input).expect("in zip");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_wasmrustwasm"))
        .arg("build")
        .arg(in_zip.to_str().unwrap())
        .arg("-o")
        .arg(out_zip.to_str().unwrap())
        .output()
        .expect("cli");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "stdout: {stdout}\nstderr: {stderr}");
    assert!(stdout.contains("glue Minimal"), "stdout: {stdout}");
    let bytes = std::fs::read(&out_zip).expect("out zip lesen");
    let files = read_output_zip(&bytes);
    for name in ["demo.wasm", "demo.js", "demo.d.ts", "index.html"] {
        assert!(files.contains_key(name), "datei fehlt: {name}");
    }
    let wasm = files.get("demo.wasm").expect("wasm").clone();
    let wp = dir.join("demo.wasm");
    std::fs::write(&wp, &wasm).expect("wasm schreiben");
    let js = dir.join("check.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{console.log(r.instance.exports.run(5));});";
    std::fs::write(&js, script).expect("js");
    let run = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).trim(),
        "6",
        "stderr: {}",
        String::from_utf8_lossy(&run.stderr)
    );
}

fn temp_dir(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_{name}_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    dir
}

fn demo_zip(dir: &std::path::Path, name: &str) -> std::path::PathBuf {
    let cargo = r#"
[package]
name = "demo"
version = "0.1.0"
edition = "2021"
"#;
    let lib = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { n + 1 }
"#;
    let input = zip_bytes(&[
        ("Cargo.toml", cargo.as_bytes()),
        ("src/lib.rs", lib.as_bytes()),
    ]);
    let path = dir.join(name);
    std::fs::write(&path, input).expect("zip");
    path
}

#[test]
fn e2e_check_json_diagnose() {
    let dir = temp_dir("check_json");
    let good = demo_zip(&dir, "demo.zip");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_wasmrustwasm"))
        .arg("check")
        .arg(&good)
        .arg("--json")
        .output()
        .expect("cli");
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("\"ok\":true"), "stdout: {stdout}");

    let bad = dir.join("bad.rs");
    std::fs::write(&bad, "#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 { n + }\n")
        .expect("bad");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_wasmrustwasm"))
        .arg("check")
        .arg(&bad)
        .arg("--json")
        .output()
        .expect("cli");
    assert!(!out.status.success(), "check muss fehlschlagen");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("\"ok\":false"), "stdout: {stdout}");
    assert!(stdout.contains("\"phase\":\"parse\""), "stdout: {stdout}");
    assert!(stdout.contains("\"code\":\"P001\""), "stdout: {stdout}");
    assert!(stdout.contains("\"line\":2"), "stdout: {stdout}");
    assert!(stdout.contains("\"len\":1"), "span-laenge fehlt (stdout: {stdout})");

    let bad2 = dir.join("bad2.rs");
    std::fs::write(
        &bad2,
        "#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    let x: i32 = foo;\n    x\n}\n",
    )
    .expect("bad2");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_wasmrustwasm"))
        .arg("check")
        .arg(&bad2)
        .arg("--json")
        .output()
        .expect("cli");
    assert!(!out.status.success(), "check muss fehlschlagen");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("\"phase\":\"typecheck\""), "stdout: {stdout}");
    assert!(stdout.contains("\"code\":\"T001\""), "stdout: {stdout}");
    assert!(stdout.contains("\"line\":2"), "stdout: {stdout}");
    assert!(stdout.contains("\"col\":19"), "stdout: {stdout}");
    assert!(stdout.contains("\"len\":3"), "typecheck-span fehlt (stdout: {stdout})");
}

#[test]
fn e2e_emit_c_und_clang() {
    let dir = temp_dir("emit_c");
    let zip = demo_zip(&dir, "demo.zip");
    let c_path = dir.join("demo.c");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_wasmrustwasm"))
        .arg("emit-c")
        .arg(&zip)
        .arg("-o")
        .arg(&c_path)
        .output()
        .expect("cli");
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    let c = std::fs::read_to_string(&c_path).expect("c lesen");
    assert!(c.contains("int32_t run(int32_t l0)"), "c: {c}");

    let clang = std::process::Command::new("clang").arg("--version").output();
    let clang = match clang {
        Ok(o) if o.status.success() => true,
        _ => false,
    };
    if clang {
        let out = std::process::Command::new("clang")
            .arg("-std=c11")
            .arg("-c")
            .arg(&c_path)
            .arg("-o")
            .arg(dir.join("demo.o"))
            .output()
            .expect("clang");
        assert!(
            out.status.success(),
            "clang: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let lib = if cfg!(target_os = "macos") {
            dir.join("libdemo.dylib")
        } else {
            dir.join("libdemo.so")
        };
        let out = std::process::Command::new("clang")
            .arg("-std=c11")
            .arg("-shared")
            .arg("-fPIC")
            .arg(&c_path)
            .arg("-o")
            .arg(&lib)
            .output()
            .expect("clang shared");
        assert!(
            out.status.success(),
            "clang shared: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(lib.exists(), "shared library fehlt: {}", lib.display());
    }
}

#[test]
fn e2e_daemon_json_rpc() {
    use std::io::{BufRead, BufReader, Write};
    let dir = temp_dir("daemon");
    let zip = demo_zip(&dir, "demo.zip");
    let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_wasmrustwasm"))
        .arg("daemon")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::inherit())
        .spawn()
        .expect("daemon");
    let clang = std::process::Command::new("clang").arg("--version").output();
    let clang_ok = matches!(clang, Ok(o) if o.status.success());
    let native_out = dir.join("native");
    {
        let stdin = child.stdin.as_mut().expect("stdin");
        writeln!(stdin, "{{\"id\":1,\"method\":\"ping\"}}").expect("ping");
        writeln!(
            stdin,
            "{{\"id\":2,\"method\":\"check\",\"params\":{{\"path\":{:?}}}}}",
            zip.to_str().unwrap()
        )
        .expect("check");
        if clang_ok {
            writeln!(
                stdin,
                "{{\"id\":3,\"method\":\"native\",\"params\":{{\"path\":{:?},\"out\":{:?},\"main\":\"run\",\"run\":5}}}}",
                zip.to_str().unwrap(),
                native_out.to_str().unwrap()
            )
            .expect("native");
        }
        writeln!(
            stdin,
            "{{\"id\":4,\"method\":\"probe\",\"params\":{{\"path\":{:?}}}}}",
            zip.to_str().unwrap()
        )
        .expect("probe");
    }
    let stdout = child.stdout.take().expect("stdout");
    let mut lines = BufReader::new(stdout).lines();
    let first = lines.next().expect("zeile 1").expect("lesen");
    let second = lines.next().expect("zeile 2").expect("lesen");
    assert!(first.contains("\"pong\""), "erste antwort: {first}");
    assert!(second.contains("\"ok\":true"), "zweite antwort: {second}");
    if clang_ok {
        let third = lines.next().expect("zeile 3").expect("lesen");
        assert!(third.contains("\"ok\":true"), "native-antwort: {third}");
        assert!(third.contains("wert=6"), "native-antwort: {third}");
    }
    let probe_line = lines.next().expect("probe-zeile").expect("lesen");
    assert!(probe_line.contains("\"ok\":true"), "probe-antwort: {probe_line}");
    assert!(probe_line.contains("\"tier\":\"T0\""), "probe-antwort: {probe_line}");
    drop(child.stdin.take());
    let status = child.wait().expect("wait");
    assert!(status.success(), "daemon exit: {status}");
}

#[test]
fn e2e_build_json_diagnose() {
    let dir = temp_dir("build_json");
    let cargo = "[package]\nname = \"broken\"\nversion = \"0.1.0\"\nedition = \"2021\"\n";
    let lib = "#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 { n + }\n";
    let input = zip_bytes(&[
        ("Cargo.toml", cargo.as_bytes()),
        ("src/lib.rs", lib.as_bytes()),
    ]);
    let zip = dir.join("broken.zip");
    std::fs::write(&zip, input).expect("zip");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_wasmrustwasm"))
        .arg("build")
        .arg(&zip)
        .arg("-o")
        .arg(dir.join("out.zip"))
        .arg("--json")
        .output()
        .expect("cli");
    assert!(!out.status.success(), "build muss fehlschlagen");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("\"ok\":false"), "stdout: {stdout}");
    assert!(stdout.contains("\"phase\":\"parse\""), "stdout: {stdout}");
    assert!(stdout.contains("\"code\":\"P001\""), "stdout: {stdout}");

    let good = demo_zip(&dir, "good.zip");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_wasmrustwasm"))
        .arg("build")
        .arg(&good)
        .arg("-o")
        .arg(dir.join("good-out.zip"))
        .arg("--json")
        .output()
        .expect("cli");
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("\"ok\":true"), "stdout: {stdout}");
    assert!(stdout.contains("\"files\":4"), "stdout: {stdout}");
}

#[test]
fn e2e_build_ohne_exporte_warnung() {
    let dir = temp_dir("no_exports");
    let cargo = "[package]\nname = \"silent\"\nversion = \"0.1.0\"\nedition = \"2021\"\n";
    let lib = "fn main() {\n    let x = 2 + 3;\n    println!(\"{}\", x);\n}\n";
    let input = zip_bytes(&[
        ("Cargo.toml", cargo.as_bytes()),
        ("src/lib.rs", lib.as_bytes()),
    ]);
    let zip = dir.join("silent.zip");
    std::fs::write(&zip, input).expect("zip");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_wasmrustwasm"))
        .arg("build")
        .arg(&zip)
        .arg("-o")
        .arg(dir.join("out.zip"))
        .output()
        .expect("cli");
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("keine exporte"), "stderr: {stderr}");

    let out = std::process::Command::new(env!("CARGO_BIN_EXE_wasmrustwasm"))
        .arg("build")
        .arg(&zip)
        .arg("-o")
        .arg(dir.join("out2.zip"))
        .arg("--json")
        .output()
        .expect("cli");
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("\"warnings\":[\""), "stdout: {stdout}");

    let exported = demo_zip(&dir, "exported.zip");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_wasmrustwasm"))
        .arg("build")
        .arg(&exported)
        .arg("-o")
        .arg(dir.join("out3.zip"))
        .output()
        .expect("cli");
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!stderr.contains("keine exporte"), "stderr: {stderr}");
}

#[test]
fn e2e_virtual_workspace_build() {
    let dir = temp_dir("virt_ws");
    let input = zip_bytes(&[
        ("Cargo.toml", b"[workspace]\nmembers = [\"m\"]\nresolver = \"2\"\n"),
        ("m/Cargo.toml", b"[package]\nname = \"m\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
        (
            "m/src/lib.rs",
            b"#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 { n + 1 }\n",
        ),
    ]);
    let in_zip = dir.join("virt.zip");
    let out_zip = dir.join("virt-out.zip");
    std::fs::write(&in_zip, input).expect("zip");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_wasmrustwasm"))
        .arg("build")
        .arg(&in_zip)
        .arg("-o")
        .arg(&out_zip)
        .output()
        .expect("cli");
    assert!(
        out.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let files = read_output_zip(&std::fs::read(&out_zip).expect("out zip"));
    assert!(files.contains_key("m.wasm"), "dateien: {:?}", files.keys());
    let wasm = files.get("m.wasm").expect("m.wasm").clone();
    let wp = dir.join("m.wasm");
    std::fs::write(&wp, &wasm).expect("wasm");
    let js = dir.join("virt.cjs");
    std::fs::write(
        &js,
        "const fs=require('fs');WebAssembly.instantiate(fs.readFileSync(process.argv[2]),{}).then(r=>console.log(r.instance.exports.run(5)));",
    )
    .expect("js");
    let run = std::process::Command::new("node")
        .arg(&js)
        .arg(&wp)
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).trim(),
        "6",
        "stderr: {}",
        String::from_utf8_lossy(&run.stderr)
    );
}

#[test]
fn e2e_virtual_workspace_zwei_member_braucht_name() {
    let dir = temp_dir("virt_ws2");
    let input = zip_bytes(&[
        (
            "Cargo.toml",
            b"[workspace]\nmembers = [\"a\", \"b\"]\nresolver = \"2\"\n",
        ),
        ("a/Cargo.toml", b"[package]\nname = \"a\"\nversion = \"0.1.0\"\n"),
        ("a/src/lib.rs", b"pub fn f() -> i32 { 1 }\n"),
        ("b/Cargo.toml", b"[package]\nname = \"b\"\nversion = \"0.1.0\"\n"),
        ("b/src/lib.rs", b"pub fn g() -> i32 { 2 }\n"),
    ]);
    let in_zip = dir.join("virt2.zip");
    std::fs::write(&in_zip, input).expect("zip");
    let bin = env!("CARGO_BIN_EXE_wasmrustwasm");
    let out = std::process::Command::new(bin)
        .arg("build")
        .arg(&in_zip)
        .arg("-o")
        .arg(dir.join("o1.zip"))
        .output()
        .expect("cli");
    assert!(!out.status.success(), "muss ohne --name scheitern");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("--name"), "stderr: {err}");
    assert!(err.contains("a") && err.contains("b"), "stderr: {err}");

    let out = std::process::Command::new(bin)
        .arg("build")
        .arg(&in_zip)
        .arg("-o")
        .arg(dir.join("o2.zip"))
        .arg("--name")
        .arg("demo")
        .output()
        .expect("cli");
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    let files = read_output_zip(&std::fs::read(dir.join("o2.zip")).expect("out zip"));
    assert!(files.contains_key("demo.wasm"), "dateien: {:?}", files.keys());
}

#[test]
fn e2e_t4_build_ablehnung() {
    let dir = temp_dir("t4_gate");
    let input = zip_bytes(&[
        (
            "Cargo.toml",
            b"[package]\nname = \"bs\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        ),
        (
            "src/lib.rs",
            b"#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 { n }\n",
        ),
        ("build.rs", b"fn main() {}\n"),
    ]);
    let zip = dir.join("bs.zip");
    std::fs::write(&zip, input).expect("zip");
    let bin = env!("CARGO_BIN_EXE_wasmrustwasm");
    let out = std::process::Command::new(bin)
        .arg("build")
        .arg(&zip)
        .arg("-o")
        .arg(dir.join("o.zip"))
        .output()
        .expect("cli");
    assert!(!out.status.success(), "T4 muss abgelehnt werden");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("T4"), "stderr: {err}");
    assert!(err.contains("build.rs"), "stderr: {err}");
    assert!(err.contains("--allow-unsupported"), "stderr: {err}");

    let out = std::process::Command::new(bin)
        .arg("build")
        .arg(&zip)
        .arg("-o")
        .arg(dir.join("o2.zip"))
        .arg("--allow-unsupported")
        .output()
        .expect("cli");
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("T4"), "warn fehlt: {stderr}");

    let out = std::process::Command::new(bin)
        .arg("check")
        .arg(&zip)
        .output()
        .expect("cli");
    assert!(!out.status.success(), "check muss T4 ablehnen");
    let out = std::process::Command::new(bin)
        .arg("check")
        .arg(&zip)
        .arg("--allow-unsupported")
        .output()
        .expect("cli");
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
}

#[test]
fn e2e_unvendored_dep_ablehnung() {
    let dir = temp_dir("unvendored");
    let input = zip_bytes(&[
        (
            "Cargo.toml",
            b"[package]\nname = \"reg\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\nserde = \"1\"\n",
        ),
        ("src/lib.rs", b"pub fn f() -> i32 { 1 }\n"),
    ]);
    let zip = dir.join("reg.zip");
    std::fs::write(&zip, input).expect("zip");
    let bin = env!("CARGO_BIN_EXE_wasmrustwasm");
    let out = std::process::Command::new(bin)
        .arg("build")
        .arg(&zip)
        .arg("-o")
        .arg(dir.join("o.zip"))
        .output()
        .expect("cli");
    assert!(!out.status.success(), "unvendored dep muss abgelehnt werden");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("serde"), "stderr: {err}");
    assert!(err.contains("vendor"), "stderr: {err}");

    let out = std::process::Command::new(bin)
        .arg("build")
        .arg(&zip)
        .arg("-o")
        .arg(dir.join("o2.zip"))
        .arg("--allow-unsupported")
        .output()
        .expect("cli");
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
}

#[test]
fn e2e_bin_only_build_und_run() {
    let dir = temp_dir("bin_only");
    let input = zip_bytes(&[
        (
            "Cargo.toml",
            b"[package]\nname = \"binapp\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        ),
        (
            "src/main.rs",
            b"fn main() {\n    let x = 2 + 3;\n    println!(\"{}\", x);\n}\n",
        ),
    ]);
    let in_zip = dir.join("bin.zip");
    let out_zip = dir.join("bin-out.zip");
    std::fs::write(&in_zip, input).expect("zip");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_wasmrustwasm"))
        .arg("build")
        .arg(&in_zip)
        .arg("-o")
        .arg(&out_zip)
        .output()
        .expect("cli");
    assert!(
        out.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let files = read_output_zip(&std::fs::read(&out_zip).expect("out zip"));
    let wasm = files.get("binapp.wasm").expect("binapp.wasm").clone();
    let wp = dir.join("binapp.wasm");
    std::fs::write(&wp, &wasm).expect("wasm");
    let js = dir.join("bin.cjs");
    std::fs::write(
        &js,
        "const fs=require('fs');WebAssembly.instantiate(fs.readFileSync(process.argv[2]),{}).then(r=>{r.instance.exports.__main_entry();const m=r.instance.exports.memory;const dv=new DataView(m.buffer);const p=dv.getUint32(1008,true),l=dv.getUint32(1012,true);const b=new Uint8Array(m.buffer,p,l);console.log(new TextDecoder().decode(b));});",
    )
    .expect("js");
    let run = std::process::Command::new("node")
        .arg(&js)
        .arg(&wp)
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).trim(),
        "5",
        "stderr: {}",
        String::from_utf8_lossy(&run.stderr)
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!stderr.contains("keine exporte"), "wrapper-export fehlt: {stderr}");
}

#[test]
fn e2e_lib_und_main_warnung() {
    let dir = temp_dir("lib_main");
    let input = zip_bytes(&[
        (
            "Cargo.toml",
            b"[package]\nname = \"p\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        ),
        (
            "src/lib.rs",
            b"#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 { n + 1 }\n",
        ),
        ("src/main.rs", b"fn main() { this ist kaputt }\n"),
    ]);
    let zip = dir.join("p.zip");
    std::fs::write(&zip, input).expect("zip");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_wasmrustwasm"))
        .arg("check")
        .arg(&zip)
        .output()
        .expect("cli");
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("src/main.rs wird ignoriert"),
        "stderr: {stderr}"
    );
}

#[test]
fn e2e_native_c_agent() {
    let clang = std::process::Command::new("clang").arg("--version").output();
    let clang_ok = matches!(clang, Ok(o) if o.status.success());
    if !clang_ok {
        return;
    }
    let dir = temp_dir("native_c_agent");
    let zip = demo_zip(&dir, "demo.zip");
    let out_dir = dir.join("native");
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..");
    let script = root.join("scripts").join("native_c_agent.mjs");
    let mut cmd = std::process::Command::new("node");
    cmd.arg(&script)
        .arg(env!("CARGO_BIN_EXE_wasmrustwasm"))
        .arg(&zip)
        .arg(&out_dir)
        .arg("--main-run")
        .arg("run")
        .arg("--arg")
        .arg("5")
        .arg("--expect")
        .arg("6");
    if cfg!(target_os = "macos") {
        cmd.arg("--app");
    }
    let out = cmd.output().expect("node");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "agent: {stdout}\n{stderr}");
    assert!(stdout.contains("wert=6"), "stdout: {stdout}");
    let lib = std::fs::read_dir(&out_dir)
        .expect("outdir")
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .find(|n| n.starts_with("libdemo."));
    assert!(lib.is_some(), "shared library fehlt in {}", out_dir.display());
    let stat_ext = if cfg!(target_os = "windows") { "lib" } else { "a" };
    assert!(
        out_dir.join(format!("libdemo.{stat_ext}")).exists(),
        "statische bibliothek fehlt"
    );
    assert!(out_dir.join("demo").exists(), "binary fehlt");
    if cfg!(target_os = "macos") {
        assert!(
            out_dir.join("demo.app/Contents/MacOS/demo").exists(),
            "app-bundle fehlt"
        );
        let plist = std::fs::read_to_string(out_dir.join("demo.app/Contents/Info.plist"))
            .expect("Info.plist");
        assert!(plist.contains("CFBundleExecutable"), "plist: {plist}");
    }
}

#[test]
fn e2e_native_c_agent_cross() {
    let clang = std::process::Command::new("clang").arg("--version").output();
    if !matches!(clang, Ok(o) if o.status.success()) {
        return;
    }
    let dir = temp_dir("native_c_agent_cross");
    let zip = demo_zip(&dir, "demo.zip");
    let out_dir = dir.join("cross");
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..");
    let script = root.join("scripts").join("native_c_agent.mjs");
    let out = std::process::Command::new("node")
        .arg(&script)
        .arg(env!("CARGO_BIN_EXE_wasmrustwasm"))
        .arg(&zip)
        .arg(&out_dir)
        .arg("--target")
        .arg("x86_64-unknown-linux-musl")
        .output()
        .expect("node");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "agent-cross: {stdout}\n{stderr}");
    assert!(
        stdout.contains("target=x86_64-unknown-linux-musl"),
        "stdout: {stdout}"
    );
    let obj = out_dir.join("demo_x86_64-unknown-linux-musl.o");
    let bytes = std::fs::read(&obj).expect("objekt lesen");
    assert_eq!(&bytes[0..4], b"\x7fELF", "kein ELF-objekt");
    let stat = out_dir.join("demo_x86_64-unknown-linux-musl.a");
    let sb = std::fs::read(&stat).expect("archiv lesen");
    assert!(sb.starts_with(b"!<arch>\n"), "kein ar-archiv");
}

#[test]
fn e2e_native_c_agent_limits() {
    let clang = std::process::Command::new("clang").arg("--version").output();
    if !matches!(clang, Ok(o) if o.status.success()) {
        return;
    }
    let dir = temp_dir("native_c_agent_limits");
    let zip = demo_zip(&dir, "demo.zip");
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..");
    let script = root.join("scripts").join("native_c_agent.mjs");
    let base = |out: &str| {
        let mut cmd = std::process::Command::new("node");
        cmd.arg(&script)
            .arg(env!("CARGO_BIN_EXE_wasmrustwasm"))
            .arg(&zip)
            .arg(dir.join(out))
            .arg("--main-run")
            .arg("run");
        cmd
    };
    let out = base("limit")
        .arg("--max-zip-bytes")
        .arg("10")
        .output()
        .expect("node");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "zip-limit muss greifen");
    assert!(
        stderr.contains("too large") || stderr.contains("zu groß"),
        "stderr: {stderr}"
    );
    let out = base("timeout")
        .arg("--timeout-ms")
        .arg("1")
        .output()
        .expect("node");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "timeout muss greifen");
    assert!(
        stderr.contains("ETIMEDOUT") || stderr.to_lowercase().contains("timed out") || stderr.contains("timeout"),
        "stderr: {stderr}"
    );
}

#[test]
fn e2e_native_c_agent_selftest() {
    let clang = std::process::Command::new("clang").arg("--version").output();
    if !matches!(clang, Ok(o) if o.status.success()) {
        return;
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..");
    let script = root.join("scripts").join("native_c_agent.mjs");
    let target = std::env::var("CARGO_TARGET_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| root.join("target"));
    let out = std::process::Command::new("node")
        .arg(&script)
        .env("CARGO_TARGET_DIR", &target)
        .output()
        .expect("node");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "selbsttest: {stdout}\n{stderr}");
    assert!(stdout.contains("wert=6"), "stdout: {stdout}");
}

#[test]
fn e2e_tauri_scaffold() {
    let dir = temp_dir("tauri_scaffold");
    let out_dir = dir.join("demo-app");
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..");
    let script = root.join("scripts").join("tauri_scaffold.mjs");
    let out = std::process::Command::new("node")
        .arg(&script)
        .arg("demo-app")
        .arg(&out_dir)
        .output()
        .expect("node");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "scaffold: {stdout}\n{stderr}");
    assert!(stdout.contains("files=8"), "stdout: {stdout}");
    for rel in [
        "package.json",
        "ui/index.html",
        "src-tauri/Cargo.toml",
        "src-tauri/build.rs",
        "src-tauri/src/main.rs",
        "src-tauri/tauri.conf.json",
    ] {
        assert!(out_dir.join(rel).exists(), "datei fehlt: {rel}");
    }
    let conf: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(out_dir.join("src-tauri/tauri.conf.json")).unwrap())
            .expect("tauri.conf.json");
    assert_eq!(conf["productName"], "demo-app");
    assert_eq!(conf["app"]["withGlobalTauri"], true);
    assert_eq!(conf["build"]["frontendDist"], "../ui");
    let main_rs = std::fs::read_to_string(out_dir.join("src-tauri/src/main.rs")).unwrap();
    assert!(main_rs.contains("generate_handler![greet]"), "main.rs: {main_rs}");
}

#[test]
fn e2e_build_native() {
    let clang = std::process::Command::new("clang").arg("--version").output();
    if !matches!(clang, Ok(o) if o.status.success()) {
        return;
    }
    let dir = temp_dir("build_native");
    let zip = demo_zip(&dir, "demo.zip");
    let out_dir = dir.join("native");
    let mut cmd = std::process::Command::new(env!("CARGO_BIN_EXE_wasmrustwasm"));
    cmd.arg("build-native")
        .arg(&zip)
        .arg("-o")
        .arg(&out_dir)
        .arg("--binary")
        .arg("run")
        .arg("--run")
        .arg("5");
    if cfg!(target_os = "macos") {
        cmd.arg("--app");
    }
    let out = cmd.output().expect("cli");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "build-native: {stdout}\n{stderr}");
    assert!(stdout.contains("wert=6"), "stdout: {stdout}");
    assert!(stdout.contains("manifest="), "stdout: {stdout}");
    assert!(out_dir.join("demo.c").exists(), "c-datei fehlt");
    assert!(out_dir.join("demo").exists(), "binary fehlt");
    let lib = std::fs::read_dir(&out_dir)
        .expect("outdir")
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .find(|n| n.starts_with("libdemo."));
    assert!(lib.is_some(), "shared library fehlt");
    let stat_ext = if cfg!(target_os = "windows") { "lib" } else { "a" };
    let stat = out_dir.join(format!("libdemo.{stat_ext}"));
    assert!(stat.exists(), "statische bibliothek fehlt: {}", stat.display());
    let manifest_path = out_dir.join("demo.native.json");
    let manifest: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&manifest_path).expect("manifest fehlt"))
            .expect("manifest json");
    assert_eq!(manifest["kind"], "native-package");
    assert_eq!(manifest["name"], "demo");
    let arts = manifest["artifacts"].as_array().expect("artefakte");
    let kinds: Vec<&str> = arts
        .iter()
        .filter_map(|a| a["kind"].as_str())
        .collect();
    for need in ["c", "object", "shared", "static", "binary"] {
        assert!(kinds.contains(&need), "artefakt-art fehlt: {need} ({kinds:?})");
    }
    for a in arts.iter() {
        let sha = a["sha256"].as_str().expect("sha256");
        assert_eq!(sha.len(), 64, "sha256-laenge: {sha}");
        let rel = a["path"].as_str().expect("pfad");
        let p = out_dir.join(rel);
        assert!(p.exists(), "manifest-artefakt fehlt: {rel}");
        assert_eq!(
            std::fs::metadata(&p).expect("stat").len(),
            a["bytes"].as_u64().expect("bytes"),
            "bytes falsch: {rel}"
        );
    }
    let stub = out_dir.join("static_main.c");
    std::fs::write(
        &stub,
        "#include <stdint.h>\n#include <stdio.h>\n#include <stdlib.h>\n\
extern int32_t run(int32_t);\n\
int main(int argc, char **argv) {\n\
    int32_t n = argc > 1 ? (int32_t)atoi(argv[1]) : 0;\n\
    printf(\"%d\\n\", run(n));\n    return 0;\n}\n",
    )
    .expect("stub");
    let prog = out_dir.join("demo_static");
    let cc_out = std::process::Command::new("clang")
        .arg("-std=c11")
        .arg("-O2")
        .arg("-o")
        .arg(&prog)
        .arg(&stub)
        .arg(&stat)
        .output()
        .expect("clang static link");
    assert!(
        cc_out.status.success(),
        "static link: {}",
        String::from_utf8_lossy(&cc_out.stderr)
    );
    let run = std::process::Command::new(&prog).arg("5").output().expect("static run");
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).trim(),
        "6",
        "static binary: {}",
        String::from_utf8_lossy(&run.stderr)
    );
    if !cfg!(target_os = "windows") {
        let shared_prog = out_dir.join("demo_shared");
        let link = std::process::Command::new("clang")
            .arg("-std=c11")
            .arg("-O2")
            .arg("-o")
            .arg(&shared_prog)
            .arg(&stub)
            .arg(format!("-L{}", out_dir.display()))
            .arg("-ldemo")
            .arg(format!("-Wl,-rpath,{}", out_dir.display()))
            .output()
            .expect("clang shared link");
        assert!(
            link.status.success(),
            "shared link: {}",
            String::from_utf8_lossy(&link.stderr)
        );
        let run = std::process::Command::new(&shared_prog)
            .arg("5")
            .output()
            .expect("shared run");
        assert_eq!(
            String::from_utf8_lossy(&run.stdout).trim(),
            "6",
            "shared binary: {}",
            String::from_utf8_lossy(&run.stderr)
        );
    }
    if cfg!(target_os = "macos") {
        let app_exe = out_dir.join("demo.app/Contents/MacOS/demo");
        assert!(
            out_dir.join("demo.app/Contents/Info.plist").exists(),
            "app-bundle fehlt"
        );
        assert!(app_exe.exists(), "app-executable fehlt");
        for need in ["app-executable", "app-info-plist", "app-pkginfo"] {
            assert!(kinds.contains(&need), "app-artefakt fehlt: {need}");
        }
        let app_run = std::process::Command::new(&app_exe)
            .arg("5")
            .output()
            .expect("app starten");
        assert!(
            app_run.status.success(),
            "app-start: {}",
            String::from_utf8_lossy(&app_run.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&app_run.stdout).trim(),
            "6",
            "app-ausgabe"
        );
    }
}

#[test]
fn e2e_build_native_reproducible() {
    let clang = std::process::Command::new("clang").arg("--version").output();
    if !matches!(clang, Ok(o) if o.status.success()) {
        return;
    }
    let dir = temp_dir("native_repro");
    let zip = demo_zip(&dir, "demo.zip");
    let build = |out_dir: &std::path::Path, target: &str| {
        let mut cmd = std::process::Command::new(env!("CARGO_BIN_EXE_wasmrustwasm"));
        cmd.arg("build-native").arg(&zip).arg("-o").arg(out_dir);
        if target.is_empty() {
            cmd.arg("--binary").arg("run").arg("--run").arg("5");
            if cfg!(target_os = "macos") {
                cmd.arg("--app");
            }
        } else {
            cmd.arg("--target").arg(target);
        }
        let out = cmd.output().expect("cli");
        assert!(
            out.status.success(),
            "{target}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        out
    };
    let collect = |out_dir: &std::path::Path| {
        let text = std::fs::read_to_string(out_dir.join("demo.native.json")).expect("manifest");
        let v: serde_json::Value = serde_json::from_str(&text).expect("json");
        let mut rows: Vec<(String, String)> = v["artifacts"]
            .as_array()
            .expect("artefakte")
            .iter()
            .map(|a| {
                (
                    a["path"].as_str().expect("pfad").to_string(),
                    a["sha256"].as_str().expect("sha").to_string(),
                )
            })
            .collect();
        rows.sort();
        (v, rows)
    };
    let a = dir.join("run-a");
    let b = dir.join("run-b");
    let out = build(&a, "");
    assert!(
        String::from_utf8_lossy(&out.stdout).contains("wert=6"),
        "host-lauf"
    );
    build(&b, "");
    let (ma, rows_a) = collect(&a);
    let (mb, rows_b) = collect(&b);
    assert!(!rows_a.is_empty(), "keine artefakte");
    assert_eq!(rows_a, rows_b, "host-artefakt-hashes weichen ab");
    assert_eq!(ma["totals"], mb["totals"], "manifest-totals weichen ab");
    for (rel, _) in rows_a.iter() {
        let pa = a.join(rel);
        let pb = b.join(rel);
        assert_eq!(
            std::fs::read(&pa).expect("a lesen"),
            std::fs::read(&pb).expect("b lesen"),
            "bytes weichen ab: {rel}"
        );
    }
    for target in ["x86_64-unknown-linux-gnu", "aarch64-pc-windows-msvc"] {
        let ca = dir.join(format!("{target}-a"));
        let cb = dir.join(format!("{target}-b"));
        build(&ca, target);
        build(&cb, target);
        let (_, rows_ca) = collect(&ca);
        let (_, rows_cb) = collect(&cb);
        assert!(!rows_ca.is_empty(), "{target}: keine artefakte");
        assert_eq!(rows_ca, rows_cb, "{target}: hashes weichen ab");
        for (rel, _) in rows_ca.iter() {
            assert_eq!(
                std::fs::read(ca.join(rel)).expect("ca lesen"),
                std::fs::read(cb.join(rel)).expect("cb lesen"),
                "{target}: bytes weichen ab: {rel}"
            );
        }
    }
}

#[test]
fn e2e_build_native_cross_shared() {
    let clang = std::process::Command::new("clang").arg("--version").output();
    if !matches!(clang, Ok(o) if o.status.success()) {
        return;
    }
    let dir = temp_dir("native_cross_shared");
    let zip = demo_zip(&dir, "demo.zip");
    let out_dir = dir.join("shared");
    let zig = std::process::Command::new("zig").arg("version").output();
    let has_zig = matches!(zig, Ok(o) if o.status.success());
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_wasmrustwasm"))
        .arg("build-native")
        .arg(&zip)
        .arg("-o")
        .arg(&out_dir)
        .arg("--target")
        .arg("x86_64-unknown-linux-musl")
        .arg("--shared")
        .output()
        .expect("cli");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    let manifest: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(out_dir.join("demo.native.json")).expect("manifest"),
    )
    .expect("json");
    if has_zig {
        assert!(out.status.success(), "shared: {stdout}\n{stderr}");
        assert!(stdout.contains("shared="), "stdout: {stdout}");
        let so = std::fs::read_dir(&out_dir)
            .expect("outdir")
            .filter_map(|e| e.ok().map(|x| x.path()))
            .find(|p| p.extension().map(|e| e == "so").unwrap_or(false))
            .expect("shared library fehlt");
        let bytes = std::fs::read(&so).expect("so lesen");
        assert_eq!(&bytes[0..4], b"\x7fELF", "kein ELF-shared-object");
    } else {
        assert!(!out.status.success(), "shared ohne zig darf fehlschlagen");
        assert!(
            stderr.contains("cross-shared") && stderr.contains("skip"),
            "stderr: {stderr}"
        );
        let skips = manifest["skips"].as_array().expect("skips");
        assert!(
            skips.iter().any(|s| s["kind"] == "shared"),
            "manifest-skip fehlt: {skips:?}"
        );
        assert!(
            out_dir
                .join("demo_x86_64-unknown-linux-musl.o")
                .exists(),
            "objekt fehlt trotz skip"
        );
    }
}

#[test]
fn e2e_build_native_cross_object() {
    let clang = std::process::Command::new("clang").arg("--version").output();
    if !matches!(clang, Ok(o) if o.status.success()) {
        return;
    }
    let dir = temp_dir("build_native_cross");
    let zip = demo_zip(&dir, "demo.zip");
    for (target, magic) in [
        ("x86_64-pc-windows-gnu", [0x64u8, 0x86u8]),
        ("x86_64-unknown-linux-gnu", [0x7fu8, 0x45u8]),
    ] {
        let out_dir = dir.join(target.replace(['.', '-'], "_"));
        let out = std::process::Command::new(env!("CARGO_BIN_EXE_wasmrustwasm"))
            .arg("build-native")
            .arg(&zip)
            .arg("-o")
            .arg(&out_dir)
            .arg("--target")
            .arg(target)
            .output()
            .expect("cli");
        let stdout = String::from_utf8_lossy(&out.stdout);
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{target}: {stdout}\n{stderr}");
        assert!(stdout.contains("obj="), "{target}: {stdout}");
        let obj = std::fs::read_dir(&out_dir)
            .expect("outdir")
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .find(|p| p.extension().map(|x| x == "o").unwrap_or(false))
            .unwrap_or_else(|| panic!("objekt fehlt: {target}"));
        let bytes = std::fs::read(&obj).expect("obj lesen");
        assert!(
            bytes.len() >= 2 && bytes[0] == magic[0] && bytes[1] == magic[1],
            "{target}: objekt-magic falsch: {obj:?}"
        );
    }
}

#[test]
fn e2e_build_native_platform_targets() {
    let clang = std::process::Command::new("clang").arg("--version").output();
    if !matches!(clang, Ok(o) if o.status.success()) {
        return;
    }
    let dir = temp_dir("build_native_platform");
    let zip = demo_zip(&dir, "demo.zip");
    let targets: &[(&str, &str, u32)] = &[
        ("x86_64-unknown-linux-gnu", "elf", 62),
        ("aarch64-unknown-linux-gnu", "elf", 183),
        ("x86_64-unknown-linux-musl", "elf", 62),
        ("aarch64-unknown-linux-musl", "elf", 183),
        ("x86_64-pc-windows-msvc", "coff", 0x8664),
        ("aarch64-pc-windows-msvc", "coff", 0xaa64),
        ("aarch64-apple-darwin", "macho", 0x0100000c),
        ("x86_64-apple-darwin", "macho", 0x01000007),
    ];
    for (target, format, machine) in targets {
        let out_dir = dir.join(target.replace('.', "_").replace('-', "_"));
        let out = std::process::Command::new(env!("CARGO_BIN_EXE_wasmrustwasm"))
            .arg("build-native")
            .arg(&zip)
            .arg("-o")
            .arg(&out_dir)
            .arg("--target")
            .arg(target)
            .output()
            .expect("cli");
        let stdout = String::from_utf8_lossy(&out.stdout);
        let stderr = String::from_utf8_lossy(&out.stderr);
        if !out.status.success() {
            let err = format!("{stdout}\n{stderr}");
            if err.contains("libc-header-start.h")
                || err.contains("bits/")
                || (err.contains("fatal error:") && err.contains("not found"))
            {
                eprintln!("skip {target}: cross toolchain/headers missing");
                continue;
            }
            panic!("{target}: {stdout}\n{stderr}");
        }
        assert!(stdout.contains("static="), "{target}: {stdout}");
        let entries: Vec<std::path::PathBuf> = std::fs::read_dir(&out_dir)
            .expect("outdir")
            .filter_map(|e| e.ok().map(|x| x.path()))
            .collect();
        let obj = entries
            .iter()
            .find(|p| p.extension().map(|e| e == "o").unwrap_or(false))
            .unwrap_or_else(|| panic!("objekt fehlt: {target}"));
        let b = std::fs::read(obj).expect("obj lesen");
        match *format {
            "elf" => {
                assert_eq!(&b[0..4], b"\x7fELF", "{target}: kein ELF");
                let got = u16::from_le_bytes([b[18], b[19]]) as u32;
                assert_eq!(got, *machine, "{target}: ELF-Maschine");
            }
            "coff" => {
                let got = u16::from_le_bytes([b[0], b[1]]) as u32;
                assert_eq!(got, *machine, "{target}: COFF-Maschine");
            }
            "macho" => {
                let magic = u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
                let cputype = u32::from_le_bytes([b[4], b[5], b[6], b[7]]);
                assert_eq!(magic, 0xfeedfacf, "{target}: kein Mach-O64");
                assert_eq!(cputype, *machine, "{target}: Mach-O-CPU");
            }
            _ => panic!("unbekanntes format: {format}"),
        }
        let ar_ext = if target.contains("windows") { "lib" } else { "a" };
        let stat = entries
            .iter()
            .find(|p| p.extension().map(|e| e == ar_ext).unwrap_or(false))
            .unwrap_or_else(|| panic!("statisches archiv fehlt: {target}"));
        let sb = std::fs::read(stat).expect("archiv lesen");
        assert!(sb.starts_with(b"!<arch>\n"), "{target}: kein ar-archiv");
        let manifest: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(out_dir.join("demo.native.json")).expect("manifest"),
        )
        .expect("json");
        assert_eq!(manifest["target"], *target, "{target}: manifest-target");
        let kinds: Vec<&str> = manifest["artifacts"]
            .as_array()
            .expect("artefakte")
            .iter()
            .filter_map(|a| a["kind"].as_str())
            .collect();
        assert!(kinds.contains(&"object"), "{target}: object fehlt");
        assert!(kinds.contains(&"static"), "{target}: static fehlt");
    }
}

#[test]
fn e2e_native_sign_scaffold() {
    let dir = temp_dir("native_sign");
    let app = dir.join("demo.app");
    std::fs::create_dir_all(app.join("Contents").join("MacOS")).expect("app");
    let out = dir.join("e6-signing.json");
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..");
    let script = root.join("scripts").join("native_sign.mjs");
    let run = std::process::Command::new("node")
        .arg(script)
        .arg("--path")
        .arg(&app)
        .arg("--dry-run")
        .arg("--out")
        .arg(&out)
        .output()
        .expect("node");
    let stdout = String::from_utf8_lossy(&run.stdout);
    let stderr = String::from_utf8_lossy(&run.stderr);
    assert!(run.status.success(), "sign: {stdout}\n{stderr}");
    assert!(stdout.contains("E6 dry-run"), "stdout: {stdout}");
    let v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&out).expect("report")).expect("json");
    assert_eq!(v["kind"], "e6-native-signing");
    assert_eq!(v["dryRun"], true);
    assert_eq!(v["ok"], true);
    assert!(v["notes"].as_array().map(|a| !a.is_empty()).unwrap_or(false));
}

#[test]
fn e2e_probe_cargo_tier() {
    let dir = temp_dir("probe_tier");
    let manifest = "[package]\nname = \"p\"\nversion = \"0.1.0\"\nedition = \"2021\"\n";
    let lib = "#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 { n }\n";
    let t0 = zip_bytes(&[
        ("Cargo.toml", manifest.as_bytes()),
        ("src/lib.rs", lib.as_bytes()),
    ]);
    let t0p = dir.join("t0.zip");
    std::fs::write(&t0p, t0).expect("zip");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_wasmrustwasm"))
        .arg("probe")
        .arg(&t0p)
        .output()
        .expect("cli");
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).expect("json");
    assert_eq!(v["tier"], "T0");
    assert_eq!(v["ownCompiler"], true);
    assert_eq!(v["buildScript"], false);
    assert_eq!(v["lockfile"], false);

    let t4 = zip_bytes(&[
        ("Cargo.toml", manifest.as_bytes()),
        ("build.rs", b"fn main() {}\n"),
        ("src/lib.rs", lib.as_bytes()),
    ]);
    let t4p = dir.join("t4.zip");
    std::fs::write(&t4p, t4).expect("zip");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_wasmrustwasm"))
        .arg("probe")
        .arg(&t4p)
        .output()
        .expect("cli");
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).expect("json");
    assert_eq!(v["tier"], "T4");
    assert_eq!(v["ownCompiler"], false);
    assert_eq!(v["buildScript"], true);
    assert!(v["reason"].as_str().unwrap_or("").contains("build.rs"));
}

#[test]
fn e2e_probe_custom_build_field_t4() {
    let dir = temp_dir("probe_custom_build");
    let manifest = "[package]\nname = \"cb\"\nversion = \"0.1.0\"\nedition = \"2021\"\nbuild = \"evil.rs\"\n";
    let lib = "#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 { n }\n";
    let input = zip_bytes(&[
        ("Cargo.toml", manifest.as_bytes()),
        ("evil.rs", b"fn main() {}\n"),
        ("src/lib.rs", lib.as_bytes()),
    ]);
    let p = dir.join("custombuild.zip");
    std::fs::write(&p, input).expect("zip");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_wasmrustwasm"))
        .arg("probe")
        .arg(&p)
        .output()
        .expect("cli");
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).expect("json");
    assert_eq!(v["tier"], "T4");
    assert_eq!(v["buildScript"], true);
    assert!(v["reason"].as_str().unwrap_or("").contains("package.build"));
}

#[test]
fn e2e_probe_deep_path_t4() {
    let dir = temp_dir("probe_deep_t4");
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    let root = "[package]\nname = \"root\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\nd1 = { path = \"d1\" }\n";
    files.push((String::from("Cargo.toml"), root.as_bytes().to_vec()));
    files.push((
        String::from("src/lib.rs"),
        b"#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 { n }\n".to_vec(),
    ));
    let mut prefix: String = String::from("d1");
    let mut i = 1;
    while i <= 10 {
        let name = format!("d{i}");
        let dir_name: String = prefix.clone();
        let mut entry = String::new();
        if i < 10 {
            entry = format!(
                "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\nd{} = {{ path = \"d{}\" }}\n",
                i + 1,
                i + 1
            );
        } else {
            entry = format!(
                "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"
            );
        }
        files.push((format!("{dir_name}/Cargo.toml"), entry.into_bytes()));
        files.push((
            format!("{dir_name}/src/lib.rs"),
            b"pub fn f() -> i32 { 1 }\n".to_vec(),
        ));
        if i == 10 {
            files.push((format!("{dir_name}/build.rs"), b"fn main() {}\n".to_vec()));
        }
        if i < 10 {
            prefix = format!("{prefix}/d{}", i + 1);
        }
        i += 1;
    }
    let refs: Vec<(&str, &[u8])> = files
        .iter()
        .map(|(n, d)| (n.as_str(), d.as_slice()))
        .collect();
    let input = zip_bytes(&refs);
    let p = dir.join("deep10.zip");
    std::fs::write(&p, input).expect("zip");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_wasmrustwasm"))
        .arg("check")
        .arg(&p)
        .arg("--json")
        .output()
        .expect("cli");
    assert!(
        !out.status.success(),
        "deep-T4 wurde akzeptiert: {}",
        String::from_utf8_lossy(&out.stdout)
    );
    let txt = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(txt.contains("T4"), "stdout: {txt}");
}

#[test]
fn e2e_probe_dev_dependencies_neutral() {
    let dir = temp_dir("probe_devdeps");
    let manifest = "[package]\nname = \"devdep\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dev-dependencies]\nserde = \"1\"\n";
    let input = zip_bytes(&[
        ("Cargo.toml", manifest.as_bytes()),
        ("src/lib.rs", b"#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 { n + 1 }\n"),
    ]);
    let p = dir.join("devdep.zip");
    std::fs::write(&p, input).expect("zip");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_wasmrustwasm"))
        .arg("probe")
        .arg(&p)
        .output()
        .expect("cli");
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).expect("json");
    assert_eq!(v["tier"], "T0");
    assert_eq!(v["ownCompiler"], true);
    assert_eq!(
        v["devDependencies"].as_array().map(|a| a.len()),
        Some(1)
    );
    assert_eq!(v["dependencies"].as_array().map(|a| a.len()), Some(0));
}

#[test]
fn e2e_probe_proc_macro_member_t4() {
    let dir = temp_dir("probe_procmacro");
    let input = zip_bytes(&[
        (
            "Cargo.toml",
            b"[workspace]\nmembers = [\"app\", \"derive\"]\nresolver = \"2\"\n",
        ),
        (
            "app/Cargo.toml",
            b"[package]\nname = \"app\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        ),
        (
            "app/src/lib.rs",
            b"#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 { n + 1 }\n",
        ),
        (
            "derive/Cargo.toml",
            b"[package]\nname = \"derive\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[lib]\nproc-macro = true\n",
        ),
        ("derive/src/lib.rs", b"pub fn dummy() {}\n"),
    ]);
    let p = dir.join("pm.zip");
    std::fs::write(&p, input).expect("zip");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_wasmrustwasm"))
        .arg("probe")
        .arg(&p)
        .output()
        .expect("cli");
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).expect("json");
    assert_eq!(v["tier"], "T4");
    assert_eq!(v["ownCompiler"], false);
    assert!(v["reason"].as_str().unwrap_or("").contains("proc-macro"));
}

#[test]
fn e2e_probe_pfaddep_build_rs() {
    let dir = temp_dir("probe_pfaddep_bs");
    let input = zip_bytes(&[
        (
            "Cargo.toml",
            b"[package]\nname = \"root1\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\nx = { path = \"x\" }\n",
        ),
        (
            "src/lib.rs",
            b"#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 { x::twice(n) }\n",
        ),
        ("x/Cargo.toml", b"[package]\nname = \"x\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
        ("x/src/lib.rs", b"pub fn twice(n: i32) -> i32 { n * 2 }\n"),
        ("x/build.rs", b"fn main() {}\n"),
    ]);
    let p = dir.join("t1.zip");
    std::fs::write(&p, input).expect("zip");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_wasmrustwasm"))
        .arg("probe")
        .arg(&p)
        .output()
        .expect("cli");
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).expect("json");
    assert_eq!(v["tier"], "T4");
    assert_eq!(v["ownCompiler"], false);
    assert_eq!(v["buildScript"], true);
}

#[test]
fn e2e_probe_pfaddep_registry_dep_t3() {
    let dir = temp_dir("probe_pfaddep_reg");
    let input = zip_bytes(&[
        (
            "Cargo.toml",
            b"[package]\nname = \"root1\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\nx = { path = \"x\" }\n",
        ),
        ("src/lib.rs", b"pub fn f() -> i32 { 1 }\n"),
        ("x/Cargo.toml", b"[package]\nname = \"x\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\nserde = \"1\"\n"),
        ("x/src/lib.rs", b"pub fn twice(n: i32) -> i32 { n * 2 }\n"),
    ]);
    let p = dir.join("t3.zip");
    std::fs::write(&p, input).expect("zip");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_wasmrustwasm"))
        .arg("probe")
        .arg(&p)
        .output()
        .expect("cli");
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).expect("json");
    assert_eq!(v["tier"], "T3");
    assert_eq!(v["ownCompiler"], false);
    let deps = v["dependencies"].as_array().expect("deps");
    assert!(deps.iter().any(|d| d == "serde"), "deps: {deps:?}");
}

#[test]
fn e2e_build_native_cross_link() {
    let clang = std::process::Command::new("clang").arg("--version").output();
    if !matches!(clang, Ok(o) if o.status.success()) {
        return;
    }
    let zig = std::process::Command::new("zig").arg("version").output();
    let has_zig = matches!(zig, Ok(o) if o.status.success());
    let dir = temp_dir("build_native_link");
    let zip = demo_zip(&dir, "demo.zip");
    let out_dir = dir.join("link");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_wasmrustwasm"))
        .arg("build-native")
        .arg(&zip)
        .arg("-o")
        .arg(&out_dir)
        .arg("--binary")
        .arg("run")
        .arg("--target")
        .arg("x86_64-pc-windows-gnu")
        .arg("--link")
        .output()
        .expect("cli");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    let manifest: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(out_dir.join("demo.native.json")).expect("manifest"),
    )
    .expect("json");
    if !has_zig {
        assert!(!out.status.success(), "link ohne zig darf fehlschlagen");
        assert!(
            stderr.contains("cross-link") && stderr.contains("skip"),
            "stderr: {stderr}"
        );
        let skips = manifest["skips"].as_array().expect("skips");
        assert!(
            skips.iter().any(|s| s["kind"] == "link"),
            "manifest-skip fehlt: {skips:?}"
        );
        assert!(
            out_dir.join("demo_x86_64-pc-windows-gnu.o").exists(),
            "objekt fehlt trotz skip"
        );
        return;
    }
    assert!(out.status.success(), "link: {stdout}\n{stderr}");
    assert!(stdout.contains("manifest="), "stdout: {stdout}");
    let exe = out_dir.join("demo.exe");
    assert!(exe.exists(), "exe fehlt: {}", exe.display());
    let bytes = std::fs::read(&exe).expect("exe lesen");
    assert!(bytes.len() >= 2 && bytes[0] == 0x4d && bytes[1] == 0x5a, "kein MZ-header");
    let kinds: Vec<&str> = manifest["artifacts"]
        .as_array()
        .expect("artefakte")
        .iter()
        .filter_map(|a| a["kind"].as_str())
        .collect();
    assert!(kinds.contains(&"binary"), "binary im manifest fehlt: {kinds:?}");
}

#[test]
fn e2e_serve_http() {
    use std::io::{Read, Write};
    use std::net::TcpStream;
    let dir = temp_dir("serve_http");
    let zip = demo_zip(&dir, "demo.zip");
    let zip_bytes = std::fs::read(&zip).expect("zip lesen");
    let port = 18900u16 + (std::process::id() % 50) as u16;
    let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_wasmrustwasm"))
        .arg("serve")
        .arg("--port")
        .arg(port.to_string())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::inherit())
        .spawn()
        .expect("serve");
    let addr = format!("127.0.0.1:{port}");
    let mut stream: Option<TcpStream> = None;
    for _ in 0..100 {
        if let Ok(s) = TcpStream::connect(&addr) {
            stream = Some(s);
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let mut stream = stream.expect("serve nicht erreichbar");

    stream
        .write_all(b"GET /health HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n")
        .expect("health senden");
    let mut health = Vec::new();
    stream.read_to_end(&mut health).expect("health lesen");
    let health_text = String::from_utf8_lossy(&health);
    assert!(health_text.contains("200 OK"), "health: {health_text}");
    assert!(health_text.contains("wasmrustwasm-serve"), "health: {health_text}");

    let mut stream = TcpStream::connect(&addr).expect("build verbinden");
    let head = format!(
        "POST /build HTTP/1.1\r\nHost: x\r\ncontent-type: application/zip\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
        zip_bytes.len()
    );
    stream.write_all(head.as_bytes()).expect("header");
    stream.write_all(&zip_bytes).expect("body");
    let mut resp = Vec::new();
    stream.read_to_end(&mut resp).expect("antwort lesen");
    let split = resp
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .expect("header-ende");
    let head_text = String::from_utf8_lossy(&resp[..split]);
    assert!(head_text.contains("200 OK"), "antwort: {head_text}");
    assert!(head_text.contains("application/zip"), "antwort: {head_text}");
    let body = &resp[split + 4..];
    assert!(body.starts_with(b"PK"), "kein zip-body");
    let mut archive = zip::ZipArchive::new(Cursor::new(body.to_vec())).expect("zip");
    let mut names: Vec<String> = Vec::new();
    for i in 0..archive.len() {
        names.push(archive.by_index(i).expect("entry").name().expect("name").to_string());
    }
    for name in ["demo.wasm", "demo.js", "demo.d.ts", "index.html"] {
        assert!(names.iter().any(|n| n == name), "datei fehlt: {name} in {names:?}");
    }

    let mut stream = TcpStream::connect(&addr).expect("probe verbinden");
    let head = format!(
        "POST /probe HTTP/1.1\r\nHost: x\r\ncontent-type: application/zip\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
        zip_bytes.len()
    );
    stream.write_all(head.as_bytes()).expect("probe header");
    stream.write_all(&zip_bytes).expect("probe body");
    let mut probe = Vec::new();
    stream.read_to_end(&mut probe).expect("probe antwort");
    let split = probe.windows(4).position(|w| w == b"\r\n\r\n").expect("probe header-ende");
    let probe_body = String::from_utf8_lossy(&probe[split + 4..]);
    assert!(probe_body.contains("\"tier\":\"T0\""), "probe: {probe_body}");
    child.kill().ok();
    child.wait().ok();
}

#[test]
fn e2e_ir_check() {
    let dir = temp_dir("ir_check");
    let zip = demo_zip(&dir, "demo.zip");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_wasmrustwasm"))
        .arg("ir-check")
        .arg(&zip)
        .output()
        .expect("cli");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "ir-check: {stdout}\n{stderr}");
    assert!(stdout.contains("ok: 1 funktionen"), "stdout: {stdout}");
    assert!(stdout.contains("ir-exprs"), "stdout: {stdout}");
    assert!(stdout.contains("ir-stmts"), "stdout: {stdout}");
}

#[test]
fn e2e_pfadabhaengigkeit_workspace_build() {
    let dir = temp_dir("path_dep");
    let input = zip_bytes(&[
        (
            "Cargo.toml",
            b"[package]\nname = \"app\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[dependencies]\nutil = { path = \"crates/util\" }\n",
        ),
        (
            "src/lib.rs",
            b"#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 { util::triple(n) + 1 }\n",
        ),
        (
            "crates/util/Cargo.toml",
            b"[package]\nname = \"util\"\nversion = \"0.1.0\"\n",
        ),
        (
            "crates/util/src/lib.rs",
            b"mod inner;\npub fn triple(n: i32) -> i32 { inner::scale(n) * 3 }\n",
        ),
        (
            "crates/util/src/inner.rs",
            b"pub fn scale(n: i32) -> i32 { n }\n",
        ),
    ]);
    let in_zip = dir.join("app.zip");
    let out_zip = dir.join("app-out.zip");
    std::fs::write(&in_zip, input).expect("zip");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_wasmrustwasm"))
        .arg("build")
        .arg(&in_zip)
        .arg("-o")
        .arg(&out_zip)
        .output()
        .expect("cli");
    assert!(
        out.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let zip = std::fs::read(&out_zip).expect("out zip");
    let files = read_output_zip(&zip);
    let wasm = files.get("app.wasm").expect("app.wasm").clone();
    let wp = dir.join("app.wasm");
    std::fs::write(&wp, &wasm).expect("wasm");
    let js = dir.join("run.cjs");
    std::fs::write(
        &js,
        "const fs=require('fs');WebAssembly.instantiate(fs.readFileSync(process.argv[2]),{}).then(r=>console.log(r.instance.exports.run(5)));",
    )
    .expect("js");
    let run = std::process::Command::new("node")
        .arg(&js)
        .arg(&wp)
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).trim(),
        "16",
        "stderr: {}",
        String::from_utf8_lossy(&run.stderr)
    );
}

#[test]
fn e2e_wrapped_folder_pfaddep() {
    let dir = temp_dir("wrapped_pfaddep");
    let input = zip_bytes(&[
        (
            "app/Cargo.toml",
            b"[package]\nname = \"app\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[dependencies]\nutil = { path = \"crates/util\" }\n",
        ),
        (
            "app/src/lib.rs",
            b"#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 { util::triple(n) + 1 }\n",
        ),
        (
            "app/crates/util/Cargo.toml",
            b"[package]\nname = \"util\"\nversion = \"0.1.0\"\n",
        ),
        (
            "app/crates/util/src/lib.rs",
            b"pub fn triple(n: i32) -> i32 { n * 3 }\n",
        ),
    ]);
    let in_zip = dir.join("wrapped.zip");
    let out_zip = dir.join("wrapped-out.zip");
    std::fs::write(&in_zip, input).expect("zip");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_wasmrustwasm"))
        .arg("build")
        .arg(&in_zip)
        .arg("-o")
        .arg(&out_zip)
        .output()
        .expect("cli");
    assert!(
        out.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let zip = std::fs::read(&out_zip).expect("out zip");
    let files = read_output_zip(&zip);
    let wasm = files.get("app.wasm").expect("app.wasm").clone();
    let wp = dir.join("wrapped.wasm");
    std::fs::write(&wp, &wasm).expect("wasm");
    let js = dir.join("wrapped.cjs");
    std::fs::write(
        &js,
        "const fs=require('fs');WebAssembly.instantiate(fs.readFileSync(process.argv[2]),{}).then(r=>console.log(r.instance.exports.run(5)));",
    )
    .expect("js");
    let run = std::process::Command::new("node")
        .arg(&js)
        .arg(&wp)
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).trim(),
        "16",
        "stderr: {}",
        String::from_utf8_lossy(&run.stderr)
    );
}

#[test]
fn e2e_wrapped_workspace() {
    let dir = temp_dir("wrapped_workspace");
    let input = zip_bytes(&[
        (
            "ws/Cargo.toml",
            b"[workspace]\nmembers = [\"m\"]\nresolver = \"2\"\n\n[package]\nname = \"wsroot\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        ),
        ("ws/src/lib.rs", b"#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 { n + 7 }\n"),
        (
            "ws/m/Cargo.toml",
            b"[package]\nname = \"m\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        ),
        ("ws/m/src/lib.rs", b"pub fn half(n: i32) -> i32 { n / 2 }\n"),
    ]);
    let in_zip = dir.join("wswrapped.zip");
    std::fs::write(&in_zip, input).expect("zip");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_wasmrustwasm"))
        .arg("check")
        .arg(&in_zip)
        .output()
        .expect("cli");
    assert!(
        out.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let probe = std::process::Command::new(env!("CARGO_BIN_EXE_wasmrustwasm"))
        .arg("probe")
        .arg(&in_zip)
        .output()
        .expect("probe cli");
    let v: serde_json::Value = serde_json::from_slice(&probe.stdout).expect("json");
    assert_eq!(v["tier"], "T0");
    assert_eq!(v["ownCompiler"], true);
}

#[test]
fn e2e_probe_workspace_tier() {
    let dir = temp_dir("probe_workspace");
    let input = zip_bytes(&[
        (
            "Cargo.toml",
            b"[workspace]\nmembers = [\"crates/a\", \"crates/b\"]\n",
        ),
        (
            "crates/a/Cargo.toml",
            b"[package]\nname = \"a\"\nversion = \"0.1.0\"\n",
        ),
        (
            "crates/a/src/lib.rs",
            b"pub fn a_marker() -> i32 { 1 }\n",
        ),
        (
            "crates/b/Cargo.toml",
            b"[package]\nname = \"b\"\nversion = \"0.1.0\"\n",
        ),
        ("crates/b/build.rs", b"fn main() {}\n"),
        (
            "crates/b/src/lib.rs",
            b"pub fn b_marker() -> i32 { 2 }\n",
        ),
    ]);
    let p = dir.join("ws.zip");
    std::fs::write(&p, input).expect("zip");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_wasmrustwasm"))
        .arg("probe")
        .arg(&p)
        .output()
        .expect("cli");
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).expect("json");
    assert_eq!(v["workspace"], true);
    assert_eq!(v["workspaceMembers"].as_array().map(|a| a.len()), Some(2));
    assert_eq!(v["tier"], "T4");
    assert_eq!(v["buildScript"], true);
    assert_eq!(v["ownCompiler"], false);
}

#[test]
fn e2e_assert_makros() {
    let dir = temp_dir("assert_makros");
    let input = zip_bytes(&[
        (
            "Cargo.toml",
            b"[package]\nname = \"asserts\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        ),
        (
            "src/lib.rs",
            b"#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    assert!(n > 0, \"positiv\");\n    assert_eq!(n, n);\n    assert_ne!(n, n + 1);\n    if n > 100 { panic!(\"zu gross\"); }\n    n * 3\n}\n",
        ),
    ]);
    let in_zip = dir.join("asserts.zip");
    let out_zip = dir.join("asserts-out.zip");
    std::fs::write(&in_zip, input).expect("zip");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_wasmrustwasm"))
        .arg("build")
        .arg(&in_zip)
        .arg("-o")
        .arg(&out_zip)
        .output()
        .expect("cli");
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let bytes = std::fs::read(&out_zip).expect("out zip");
    let files = read_output_zip(&bytes);
    let wasm = files.get("asserts.wasm").expect("wasm").clone();
    let wp = dir.join("asserts.wasm");
    std::fs::write(&wp, &wasm).expect("wasm");
    let js = dir.join("run.cjs");
    std::fs::write(
        &js,
        "(async()=>{const fs=require('fs');const r=await WebAssembly.instantiate(fs.readFileSync(process.argv[2]),{});\
         const ok=r.instance.exports.run(5);let trapped=false;try{r.instance.exports.run(-1);}catch(e){trapped=true;}\
         console.log(ok+' '+trapped);})();",
    )
    .expect("js");
    let run = std::process::Command::new("node")
        .arg(&js)
        .arg(&wp)
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).trim(),
        "15 true",
        "stderr: {}",
        String::from_utf8_lossy(&run.stderr)
    );
}

#[test]
fn e2e_ir_emit() {
    let dir = temp_dir("ir_emit");
    let src = r#"
fn fib(n: i32) -> i32 {
    if n < 2 { n } else { fib(n - 1) + fib(n - 2) }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { fib(n) + 1 }
"#;
    let rs = dir.join("prog.rs");
    let wasm = dir.join("prog.wasm");
    std::fs::write(&rs, src).expect("rs");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_wasmrustwasm"))
        .arg("ir-emit")
        .arg(&rs)
        .arg("-o")
        .arg(&wasm)
        .output()
        .expect("cli");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "stdout: {stdout}\nstderr: {stderr}");
    assert!(stdout.contains("IR-WASM"), "stdout: {stdout}");
    let js = dir.join("run.cjs");
    std::fs::write(
        &js,
        "const fs=require('fs');WebAssembly.instantiate(fs.readFileSync(process.argv[2]),{}).then(r=>console.log(r.instance.exports.run(10)));",
    )
    .expect("js");
    let run = std::process::Command::new("node")
        .arg(&js)
        .arg(&wasm)
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).trim(),
        "56",
        "stderr: {}",
        String::from_utf8_lossy(&run.stderr)
    );
}

#[test]
fn e2e_module_aufloesung() {
    let cargo = "[package]\nname = \"modproj\"\nversion = \"0.1.0\"\nedition = \"2021\"\n";
    let lib = "mod util;\n\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    util::double(n) + util::helper(3) + util::triple(2)\n}\n";
    let util = "pub fn double(x: i32) -> i32 { x * 2 }\npub fn helper(x: i32) -> i32 { x + 10 }\npub fn triple(x: i32) -> i32 { x * 3 }\n";
    let input = zip_bytes(&[
        ("Cargo.toml", cargo.as_bytes()),
        ("src/lib.rs", lib.as_bytes()),
        ("src/util.rs", util.as_bytes()),
    ]);
    let project: Project = zipio::read_project(Cursor::new(input)).expect("input lesen");
    let src = backend_wasmrustwasm::project_source(&project).expect("project source");
    assert!(src.contains("use \"util\";"), "modul-marker fehlt: {src}");
    let wasm = backend_wasmrustwasm::compile_project(&project).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_modproj_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("modproj.wasm");
    std::fs::write(&wp, &wasm).expect("wasm schreiben");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;console.log(e.run(5)+' '+e.run(0));});";
    std::fs::write(&js, script).expect("js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "29 19",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let lib_bad = "mod util;\n\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    util::double(n) + triple(2)\n}\n";
    let input2 = zip_bytes(&[
        ("Cargo.toml", cargo.as_bytes()),
        ("src/lib.rs", lib_bad.as_bytes()),
        ("src/util.rs", util.as_bytes()),
    ]);
    let project2: Project = zipio::read_project(Cursor::new(input2)).expect("input2");
    let err = backend_wasmrustwasm::compile_project(&project2).expect_err("bare call muss abgelehnt werden");
    let msg = format!("{err}");
    assert!(
        msg.contains("triple") && msg.contains("qualifiziert"),
        "meldung: {msg}"
    );

    let util_priv = "pub fn double(x: i32) -> i32 { x * 2 }\nfn secret(x: i32) -> i32 { x + 1000 }\n";
    let lib_priv = "mod util;\n\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    util::double(n) + util::secret(2)\n}\n";
    let input3 = zip_bytes(&[
        ("Cargo.toml", cargo.as_bytes()),
        ("src/lib.rs", lib_priv.as_bytes()),
        ("src/util.rs", util_priv.as_bytes()),
    ]);
    let project3: Project = zipio::read_project(Cursor::new(input3)).expect("input3");
    let err3 = backend_wasmrustwasm::compile_project(&project3).expect_err("privater aufruf muss abgelehnt werden");
    let msg3 = format!("{err3}");
    assert!(
        msg3.contains("secret") && msg3.contains("privat"),
        "meldung: {msg3}"
    );

    let lib_nested = "mod util;\n\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    util::deep::f(n) + util::deep::g(4)\n}\n";
    let util_nested = "pub mod deep;\npub fn double(x: i32) -> i32 { x * 2 }\n";
    let deep_src = "pub fn f(x: i32) -> i32 { g(x) + 1 }\npub fn g(x: i32) -> i32 { x + 20 }\n";
    let input4 = zip_bytes(&[
        ("Cargo.toml", cargo.as_bytes()),
        ("src/lib.rs", lib_nested.as_bytes()),
        ("src/util.rs", util_nested.as_bytes()),
        ("src/util/deep.rs", deep_src.as_bytes()),
    ]);
    let project4: Project = zipio::read_project(Cursor::new(input4)).expect("input4");
    let wasm4 = backend_wasmrustwasm::compile_project(&project4).expect("nested compilen");
    let dir4 = std::env::temp_dir().join(format!("wasmrustwasm_modnested_{}", std::process::id()));
    std::fs::create_dir_all(&dir4).expect("tmp4");
    let wp4 = dir4.join("nested.wasm");
    std::fs::write(&wp4, &wasm4).expect("wasm4");
    let js4 = dir4.join("run4.cjs");
    std::fs::write(&js4, "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;console.log(e.run(5)+' '+e.run(0));});").expect("js4");
    let out4 = std::process::Command::new("node")
        .arg(js4.to_str().unwrap())
        .arg(wp4.to_str().unwrap())
        .output()
        .expect("node4");
    assert_eq!(
        String::from_utf8_lossy(&out4.stdout).trim(),
        "50 45",
        "stderr: {}",
        String::from_utf8_lossy(&out4.stderr)
    );

    let lib_dup = "mod a;\nmod b;\n\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    a::helper(n) + b::helper(n)\n}\n";
    let a_src = "pub fn helper(x: i32) -> i32 { x + 1 }\n";
    let b_src = "pub fn helper(x: i32) -> i32 { x + 2 }\n";
    let input5 = zip_bytes(&[
        ("Cargo.toml", cargo.as_bytes()),
        ("src/lib.rs", lib_dup.as_bytes()),
        ("src/a.rs", a_src.as_bytes()),
        ("src/b.rs", b_src.as_bytes()),
    ]);
    let project5: Project = zipio::read_project(Cursor::new(input5)).expect("input5");
    let wasm5 = backend_wasmrustwasm::compile_project(&project5).expect("mangling compilen");
    let mut best5: i32 = -1;
    if wasm5.len() > 8 {
        best5 = 0;
    }
    assert_eq!(best5, 0);
}

#[test]
fn e2e_module_strikter_baum_pub_in() {
    let cargo = "[package]\nname = \"modstrict\"\nversion = \"0.1.0\"\nedition = \"2021\"\n";
    let lib = "mod util;\n\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    util::outer(n)\n}\n";
    let util = "pub(in crate::util) mod inner;\n\npub(in crate::util) fn helper(x: i32) -> i32 { x + 5 }\n\npub fn outer(x: i32) -> i32 { inner::add(helper(x)) * 2 }\n\npub struct P { pub(crate) x: i32, y: i32 }\n";
    let inner = "pub fn add(x: i32) -> i32 { x + 1 }\n";
    let orphan = "fn broken( {";
    let input = zip_bytes(&[
        ("Cargo.toml", cargo.as_bytes()),
        ("src/lib.rs", lib.as_bytes()),
        ("src/util.rs", util.as_bytes()),
        ("src/util/inner.rs", inner.as_bytes()),
        ("src/orphan.rs", orphan.as_bytes()),
    ]);
    let project: Project = zipio::read_project(Cursor::new(input)).expect("input lesen");
    let src = backend_wasmrustwasm::project_source(&project).expect("project source");
    assert!(
        !src.contains("broken") && !src.contains("use \"orphan\";"),
        "nicht-deklarierte datei wurde eingebunden: {src}"
    );
    assert!(
        src.contains("use \"util\";") && src.contains("use \"util::inner\";"),
        "modul-marker fehlen: {src}"
    );
    let wasm = backend_wasmrustwasm::compile_project(&project).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_modstrict_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("modstrict.wasm");
    std::fs::write(&wp, &wasm).expect("wasm schreiben");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;console.log(e.run(5)+' '+e.run(0));});";
    std::fs::write(&js, script).expect("js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "22 12",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn e2e_privacy_felder_typen() {
    let cargo = "[package]\nname = \"privacy\"\nversion = \"0.1.0\"\nedition = \"2021\"\n";
    let util = "pub struct P { pub(crate) x: i32, y: i32 }\npub fn make(v: i32) -> P { P { x: v, y: v + 1 } }\npub fn sum(p: &P) -> i32 { p.x + p.y }\npub struct Q { pub(in crate::util) q: i32 }\npub fn makeq(v: i32) -> Q { Q { q: v } }\nstruct Secret { pub v: i32 }\npub fn secret() -> Secret { Secret { v: 1 } }\nenum Hidden { A, B }\npub(in crate::util) fn restricted(v: i32) -> i32 { v + 9 }\npub fn call_restricted(v: i32) -> i32 { restricted(v) }\npub struct M { pub z: i32 }\nimpl M {\n    pub(in crate::util) fn secret(&self, v: i32) -> i32 { v + 1 }\n    pub fn open(&self, v: i32) -> i32 { self.secret(v) }\n}\npub fn make_m() -> M { M { z: 0 } }\n";
    let lib_ok = "mod util;\n\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    let p = util::make(n);\n    util::sum(&p) + p.x + util::call_restricted(n)\n}\n";
    let lib_bad_fn = "mod util;\n\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    util::restricted(n)\n}\n";
    let lib_bad_y = "mod util;\n\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    let p = util::make(n);\n    p.y\n}\n";
    let lib_bad_q = "mod util;\n\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    let q = util::makeq(n);\n    q.q\n}\n";
    let lib_bad_secret = "mod util;\n\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    let s = Secret { v: n };\n    s.v\n}\n";
    let lib_bad_enum = "mod util;\n\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    let h = Hidden::A;\n    n\n}\n";
    let lib_bad_slice = "mod util;\n\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    let mut v: Vec<P> = Vec::new();\n    let p = util::make(n);\n    v.push(p);\n    v[0].y\n}\n";
    let lib_bad_method = "mod util;\n\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    let m = util::make_m();\n    m.secret(n)\n}\n";
    let build = |lib: &str| {
        let input = zip_bytes(&[
            ("Cargo.toml", cargo.as_bytes()),
            ("src/lib.rs", lib.as_bytes()),
            ("src/util.rs", util.as_bytes()),
        ]);
        let project: Project = zipio::read_project(Cursor::new(input)).expect("input");
        backend_wasmrustwasm::compile_project(&project)
    };
    let wasm = build(lib_ok).expect("erlaubte zugriffe");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_priv_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("priv.wasm");
    std::fs::write(&wp, &wasm).expect("wasm");
    let js = dir.join("run.cjs");
    std::fs::write(&js, "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;console.log(e.run(5)+' '+e.run(0));});").expect("js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "30 10",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let e1 = format!("{}", build(lib_bad_y).expect_err("privates feld y"));
    assert!(e1.contains("privat"), "meldung: {e1}");
    let e2 = format!("{}", build(lib_bad_q).expect_err("pub(in)-feld q"));
    assert!(e2.contains("privat"), "meldung: {e2}");
    let e3 = format!("{}", build(lib_bad_secret).expect_err("privater struct Secret"));
    assert!(e3.contains("privat") || e3.contains("unbekannt"), "meldung: {e3}");
    let e4 = format!("{}", build(lib_bad_enum).expect_err("privates enum Hidden"));
    assert!(e4.contains("privat") || e4.contains("unbekannt"), "meldung: {e4}");
    let e5 = format!("{}", build(lib_bad_fn).expect_err("pub(in crate::util)-fn"));
    assert!(e5.contains("privat"), "meldung: {e5}");
    let e6 = format!("{}", build(lib_bad_slice).expect_err("privates feld im vec-element"));
    assert!(e6.contains("privat"), "meldung: {e6}");
    let e7 = format!("{}", build(lib_bad_method).expect_err("pub(in)-methode"));
    assert!(e7.contains("privat"), "meldung: {e7}");
}

#[test]
fn e2e_module_use_alias_und_pub_crate() {
    let cargo = "[package]\nname = \"mod7\"\nversion = \"0.1.0\"\nedition = \"2021\"\n";
    let lib = "mod util;\n\nuse util::double as dbl;\npub use util::deep::f;\n\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    dbl(n) + f(3) + util::helper(2)\n}\n";
    let util = "pub mod deep;\n\npub fn double(x: i32) -> i32 { x * 2 }\npub(crate) fn helper(x: i32) -> i32 { x + 7 }\n";
    let deep = "pub fn f(x: i32) -> i32 { g(x) + 1 }\npub fn g(x: i32) -> i32 { x + 20 }\n";
    let input = zip_bytes(&[
        ("Cargo.toml", cargo.as_bytes()),
        ("src/lib.rs", lib.as_bytes()),
        ("src/util.rs", util.as_bytes()),
        ("src/util/deep.rs", deep.as_bytes()),
    ]);
    let project: Project = zipio::read_project(Cursor::new(input)).expect("input lesen");
    let wasm = backend_wasmrustwasm::compile_project(&project).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_modalias_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("mod7.wasm");
    std::fs::write(&wp, &wasm).expect("wasm schreiben");
    let js = dir.join("run.cjs");
    std::fs::write(&js, "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;console.log(e.run(5)+' '+e.run(0));});").expect("js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "43 33",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn e2e_features_cfg() {
    let cargo_on = "[package]\nname = \"feat\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[features]\ndefault = [\"extra\"]\nextra = []\n";
    let cargo_off = "[package]\nname = \"feat\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[features]\ndefault = []\nextra = []\n";
    let lib = "#[cfg(feature = \"extra\")]\nfn bonus() -> i32 {\n    5\n}\n\n#[cfg(not(feature = \"extra\"))]\nfn bonus() -> i32 {\n    0\n}\n\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    n + bonus()\n}\n";
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_feat_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    for (cargo, want) in [(&cargo_on, "10"), (&cargo_off, "5")] {
        let input = zip_bytes(&[
            ("Cargo.toml", cargo.as_bytes()),
            ("src/lib.rs", lib.as_bytes()),
        ]);
        let project: Project = zipio::read_project(Cursor::new(input)).expect("input");
        let src = backend_wasmrustwasm::project_source(&project).expect("source");
        if want == "10" {
            assert!(src.starts_with("#[features("), "feature-direktive fehlt: {src}");
        } else {
            assert!(!src.starts_with("#[features("), "unerwartete feature-direktive: {src}");
        }
        let wasm = backend_wasmrustwasm::compile_project(&project).expect("compilen");
        let wp = dir.join(format!("feat_{want}.wasm"));
        std::fs::write(&wp, &wasm).expect("wasm");
        let js = dir.join(format!("run_{want}.cjs"));
        std::fs::write(&js, "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);WebAssembly.instantiate(b,{}).then(r=>{console.log(r.instance.exports.run(5));});").expect("js");
        let out = std::process::Command::new("node")
            .arg(js.to_str().unwrap())
            .arg(wp.to_str().unwrap())
            .output()
            .expect("node");
        assert_eq!(
            String::from_utf8_lossy(&out.stdout).trim(),
            want,
            "stderr: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

#[test]
fn e2e_features_cli_schalter() {
    let cargo = "[package]\nname = \"feat\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[features]\ndefault = []\nextra = []\n";
    let lib = "#[cfg(feature = \"extra\")]\nfn bonus() -> i32 {\n    5\n}\n\n#[cfg(not(feature = \"extra\"))]\nfn bonus() -> i32 {\n    0\n}\n\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    n + bonus()\n}\n";
    let input = zip_bytes(&[
        ("Cargo.toml", cargo.as_bytes()),
        ("src/lib.rs", lib.as_bytes()),
    ]);
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_featcli_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let in_zip = dir.join("in.zip");
    let out_zip = dir.join("out.zip");
    std::fs::write(&in_zip, &input).expect("in zip");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_wasmrustwasm"))
        .arg("build")
        .arg(in_zip.to_str().unwrap())
        .arg("-o")
        .arg(out_zip.to_str().unwrap())
        .arg("--features")
        .arg("extra")
        .output()
        .expect("cli");
    assert!(
        out.status.success(),
        "stdout: {} stderr: {}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let bytes = std::fs::read(&out_zip).expect("out zip");
    let files = read_output_zip(&bytes);
    let wasm = files.get("feat.wasm").expect("wasm").clone();
    let wp = dir.join("feat.wasm");
    std::fs::write(&wp, &wasm).expect("wasm");
    let js = dir.join("check.cjs");
    std::fs::write(&js, "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);WebAssembly.instantiate(b,{}).then(r=>{console.log(r.instance.exports.run(5));});").expect("js");
    let run = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).trim(),
        "10",
        "stderr: {}",
        String::from_utf8_lossy(&run.stderr)
    );
}

#[test]
fn e2e_feature_deps_und_vendor() {
    let cargo = "[package]\nname = \"deps\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[features]\ndefault = []\nbonus = [\"dep:liba\"]\n\n[dependencies]\nliba = { path = \"liba\", optional = true }\nlibv = \"0.2\"\n\n[target.'cfg(target_arch = \"wasm32\")'.dependencies]\nlibw = { path = \"libw\" }\n";
    let lib = "#[cfg(feature = \"bonus\")]\nfn extra() -> i32 {\n    liba::liba_value() + libw::wasm_value()\n}\n\n#[cfg(not(feature = \"bonus\"))]\nfn extra() -> i32 {\n    libw::wasm_value()\n}\n\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    n + extra() + libv::libv_value()\n}\n";
    let liba_toml = "[package]\nname = \"liba\"\nversion = \"0.1.0\"\nedition = \"2021\"\n";
    let liba_lib = "pub fn liba_value() -> i32 {\n    7\n}\n\n// marker liba_src_marker\n";
    let libw_toml = "[package]\nname = \"libw\"\nversion = \"0.1.0\"\nedition = \"2021\"\n";
    let libw_lib = "pub fn wasm_value() -> i32 {\n    3\n}\n\n// marker libw_src_marker\n";
    let libv_toml = "[package]\nname = \"libv\"\nversion = \"0.2.0\"\nedition = \"2021\"\n";
    let libv_lib = "pub fn libv_value() -> i32 {\n    11\n}\n\n// marker libv_src_marker\n";
    let input = zip_bytes(&[
        ("Cargo.toml", cargo.as_bytes()),
        ("src/lib.rs", lib.as_bytes()),
        ("liba/Cargo.toml", liba_toml.as_bytes()),
        ("liba/src/lib.rs", liba_lib.as_bytes()),
        ("libw/Cargo.toml", libw_toml.as_bytes()),
        ("libw/src/lib.rs", libw_lib.as_bytes()),
        ("vendor/libv/Cargo.toml", libv_toml.as_bytes()),
        ("vendor/libv/src/lib.rs", libv_lib.as_bytes()),
    ]);
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_deps_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let in_zip = dir.join("deps.zip");
    std::fs::write(&in_zip, &input).expect("in zip");

    let project: Project = zipio::read_project(Cursor::new(input.clone())).expect("input");
    let src_off = backend_wasmrustwasm::project_source(&project).expect("source");
    assert!(!src_off.contains("liba_src_marker"), "liba darf ohne feature fehlen");
    assert!(src_off.contains("libw_src_marker"), "target-dep fehlt");
    assert!(src_off.contains("libv_src_marker"), "vendor-dep fehlt");
    let extra = vec![String::from("bonus")];
    let src_on = backend_wasmrustwasm::project_source_opts(&project, &extra).expect("source");
    assert!(src_on.contains("liba_src_marker"), "liba fehlt mit feature");

    for (args, want) in [
        (vec![], "24"),
        (vec![String::from("--features"), String::from("bonus")], "31"),
    ] {
        let out_zip = dir.join(format!("deps_{want}.zip"));
        let mut cmd = std::process::Command::new(env!("CARGO_BIN_EXE_wasmrustwasm"));
        cmd.arg("build").arg(in_zip.to_str().unwrap()).arg("-o").arg(out_zip.to_str().unwrap());
        for a in args.iter() {
            cmd.arg(a);
        }
        let out = cmd.output().expect("cli");
        assert!(
            out.status.success(),
            "stdout: {} stderr: {}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        let bytes = std::fs::read(&out_zip).expect("out zip");
        let files = read_output_zip(&bytes);
        let wasm = files.get("deps.wasm").expect("wasm").clone();
        let wp = dir.join(format!("deps_{want}.wasm"));
        std::fs::write(&wp, &wasm).expect("wasm");
        let js = dir.join(format!("check_{want}.cjs"));
        std::fs::write(&js, "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);WebAssembly.instantiate(b,{}).then(r=>{console.log(r.instance.exports.run(10));});").expect("js");
        let run = std::process::Command::new("node")
            .arg(js.to_str().unwrap())
            .arg(wp.to_str().unwrap())
            .output()
            .expect("node");
        assert_eq!(
            String::from_utf8_lossy(&run.stdout).trim(),
            want,
            "stderr: {}",
            String::from_utf8_lossy(&run.stderr)
        );
    }
}

#[test]
fn e2e_feature_dep_feature_syntax() {
    let cargo = "[package]\nname = \"featdep\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[features]\ndefault = []\nbonus = [\"liba/extra\"]\nweak = [\"liba?/extra\"]\nweak_on = [\"dep:liba\"]\n\n[dependencies]\nliba = { path = \"liba\", optional = true }\n";
    let lib = "#[cfg(feature = \"bonus\")]\nfn extra() -> i32 {\n    liba::liba_base() + liba::liba_pick()\n}\n\n#[cfg(not(feature = \"bonus\"))]\nfn extra() -> i32 {\n    0\n}\n\n#[cfg(all(feature = \"weak\", feature = \"weak_on\"))]\nfn weak_extra() -> i32 {\n    liba::liba_pick()\n}\n\n#[cfg(not(all(feature = \"weak\", feature = \"weak_on\")))]\nfn weak_extra() -> i32 {\n    0\n}\n\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    n + extra() + weak_extra()\n}\n";
    let liba_toml = "[package]\nname = \"liba\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[features]\ndefault = []\nextra = []\n";
    let liba_lib = "#[cfg(feature = \"extra\")]\npub fn liba_pick() -> i32 {\n    5\n}\n\n#[cfg(not(feature = \"extra\"))]\npub fn liba_pick() -> i32 {\n    50\n}\n\npub fn liba_base() -> i32 {\n    1\n}\n\n// marker liba_src_marker\n";
    let input = zip_bytes(&[
        ("Cargo.toml", cargo.as_bytes()),
        ("src/lib.rs", lib.as_bytes()),
        ("liba/Cargo.toml", liba_toml.as_bytes()),
        ("liba/src/lib.rs", liba_lib.as_bytes()),
    ]);
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_featdep_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");

    let project: Project = zipio::read_project(Cursor::new(input.clone())).expect("input");
    let src_weak = backend_wasmrustwasm::project_source_opts(
        &project,
        &vec![String::from("weak")],
    )
    .expect("source weak");
    assert!(
        !src_weak.contains("liba_src_marker"),
        "schwache form 'liba?/extra' darf liba nicht aktivieren"
    );
    let src_on = backend_wasmrustwasm::project_source_opts(
        &project,
        &vec![String::from("weak_on"), String::from("weak")],
    )
    .expect("source weak_on+weak");
    assert!(src_on.contains("liba_src_marker"), "weak_on muss liba aktivieren");

    let in_zip = dir.join("featdep.zip");
    std::fs::write(&in_zip, &input).expect("in zip");
    for (feats, want) in [
        (Vec::<String>::new(), "10"),
        (vec![String::from("bonus")], "16"),
        (vec![String::from("weak")], "10"),
        (vec![String::from("weak_on"), String::from("weak")], "15"),
    ] {
        let tag: String = if feats.is_empty() {
            String::from("none")
        } else {
            feats.join("_")
        };
        let out_zip = dir.join(format!("featdep_{tag}.zip"));
        let mut cmd = std::process::Command::new(env!("CARGO_BIN_EXE_wasmrustwasm"));
        cmd.arg("build").arg(in_zip.to_str().unwrap()).arg("-o").arg(out_zip.to_str().unwrap());
        if !feats.is_empty() {
            cmd.arg("--features").arg(feats.join(","));
        }
        let out = cmd.output().expect("cli");
        assert!(
            out.status.success(),
            "features {tag}: stdout: {} stderr: {}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        let bytes = std::fs::read(&out_zip).expect("out zip");
        let files = read_output_zip(&bytes);
        let wasm = files.get("featdep.wasm").expect("wasm").clone();
        let wp = dir.join(format!("featdep_{tag}.wasm"));
        std::fs::write(&wp, &wasm).expect("wasm");
        let js = dir.join(format!("check_{tag}.cjs"));
        std::fs::write(&js, "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);WebAssembly.instantiate(b,{}).then(r=>{console.log(r.instance.exports.run(10));});").expect("js");
        let run = std::process::Command::new("node")
            .arg(js.to_str().unwrap())
            .arg(wp.to_str().unwrap())
            .output()
            .expect("node");
        assert_eq!(
            String::from_utf8_lossy(&run.stdout).trim(),
            want,
            "features {tag}: stderr: {}",
            String::from_utf8_lossy(&run.stderr)
        );
    }
}

#[test]
fn e2e_dev_profile_debug_assertions() {
    let cargo = "[package]\nname = \"devprof\"\nversion = \"0.1.0\"\nedition = \"2021\"\n";
    let lib = "#[cfg(debug_assertions)]\nfn pick() -> i32 {\n    1\n}\n\n#[cfg(not(debug_assertions))]\nfn pick() -> i32 {\n    2\n}\n\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    n + pick()\n}\n";
    let input = zip_bytes(&[
        ("Cargo.toml", cargo.as_bytes()),
        ("src/lib.rs", lib.as_bytes()),
    ]);
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_devprof_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let in_zip = dir.join("devprof.zip");
    std::fs::write(&in_zip, &input).expect("in zip");
    for (dev, want) in [(false, "12"), (true, "11")] {
        let tag: &str = if dev { "dev" } else { "release" };
        let out_zip = dir.join(format!("devprof_{tag}.zip"));
        let mut cmd = std::process::Command::new(env!("CARGO_BIN_EXE_wasmrustwasm"));
        cmd.arg("build").arg(in_zip.to_str().unwrap()).arg("-o").arg(out_zip.to_str().unwrap());
        if dev {
            cmd.arg("--dev");
        }
        let out = cmd.output().expect("cli");
        assert!(
            out.status.success(),
            "{tag}: stdout: {} stderr: {}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        let bytes = std::fs::read(&out_zip).expect("out zip");
        let files = read_output_zip(&bytes);
        let wasm = files.get("devprof.wasm").expect("wasm").clone();
        let wp = dir.join(format!("devprof_{tag}.wasm"));
        std::fs::write(&wp, &wasm).expect("wasm");
        let js = dir.join(format!("check_{tag}.cjs"));
        std::fs::write(&js, "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);WebAssembly.instantiate(b,{}).then(r=>{console.log(r.instance.exports.run(10));});").expect("js");
        let run = std::process::Command::new("node")
            .arg(js.to_str().unwrap())
            .arg(wp.to_str().unwrap())
            .output()
            .expect("node");
        assert_eq!(
            String::from_utf8_lossy(&run.stdout).trim(),
            want,
            "{tag}: stderr: {}",
            String::from_utf8_lossy(&run.stderr)
        );
    }
}

#[test]
fn e2e_manifest_target_und_profil() {
    let cargo = "[package]\nname = \"pkg\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[lib]\nname = \"mylib\"\n\n[profile.dev]\ndebug-assertions = false\n\n[profile.release]\ndebug-assertions = true\n";
    let lib = "#[cfg(debug_assertions)]\nfn pick() -> i32 {\n    1\n}\n\n#[cfg(not(debug_assertions))]\nfn pick() -> i32 {\n    2\n}\n\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    n + pick()\n}\n";
    let input = zip_bytes(&[
        ("Cargo.toml", cargo.as_bytes()),
        ("src/lib.rs", lib.as_bytes()),
    ]);
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_manifest_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let in_zip = dir.join("manifest.zip");
    std::fs::write(&in_zip, &input).expect("in zip");
    for (dev, want) in [(false, "11"), (true, "12")] {
        let tag: &str = if dev { "dev" } else { "release" };
        let out_zip = dir.join(format!("manifest_{tag}.zip"));
        let mut cmd = std::process::Command::new(env!("CARGO_BIN_EXE_wasmrustwasm"));
        cmd.arg("build").arg(in_zip.to_str().unwrap()).arg("-o").arg(out_zip.to_str().unwrap());
        if dev {
            cmd.arg("--dev");
        }
        let out = cmd.output().expect("cli");
        assert!(
            out.status.success(),
            "{tag}: stdout: {} stderr: {}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        let bytes = std::fs::read(&out_zip).expect("out zip");
        let files = read_output_zip(&bytes);
        assert!(files.contains_key("mylib.wasm"), "{tag}: wasm-name fehlt");
        assert!(files.contains_key("mylib.js"), "{tag}: glue-name fehlt");
        let wasm = files.get("mylib.wasm").expect("wasm").clone();
        let wp = dir.join(format!("mylib_{tag}.wasm"));
        std::fs::write(&wp, &wasm).expect("wasm");
        let js = dir.join(format!("check_{tag}.cjs"));
        std::fs::write(&js, "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);WebAssembly.instantiate(b,{}).then(r=>{console.log(r.instance.exports.run(10));});").expect("js");
        let run = std::process::Command::new("node")
            .arg(js.to_str().unwrap())
            .arg(wp.to_str().unwrap())
            .output()
            .expect("node");
        assert_eq!(
            String::from_utf8_lossy(&run.stdout).trim(),
            want,
            "{tag}: stderr: {}",
            String::from_utf8_lossy(&run.stderr)
        );
    }

    let bin_cargo = "[package]\nname = \"pkg2\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[[bin]]\nname = \"tool\"\npath = \"src/main.rs\"\n";
    let bin_src = "fn main() {}\n\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    n + 1\n}\n";
    let bin_input = zip_bytes(&[
        ("Cargo.toml", bin_cargo.as_bytes()),
        ("src/main.rs", bin_src.as_bytes()),
    ]);
    let bin_zip = dir.join("binproj.zip");
    std::fs::write(&bin_zip, &bin_input).expect("bin zip");
    let bin_out = dir.join("binproj_out.zip");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_wasmrustwasm"))
        .arg("build")
        .arg(bin_zip.to_str().unwrap())
        .arg("-o")
        .arg(bin_out.to_str().unwrap())
        .output()
        .expect("cli bin");
    assert!(
        out.status.success(),
        "bin: stdout: {} stderr: {}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let bytes = std::fs::read(&bin_out).expect("bin out");
    let files = read_output_zip(&bytes);
    assert!(files.contains_key("tool.wasm"), "bin-target-name fehlt");
    assert!(files.contains_key("tool.js"), "bin-glue fehlt");
}

#[test]
fn e2e_module_use_gruppen_und_glob() {
    let cargo = "[package]\nname = \"mod8\"\nversion = \"0.1.0\"\nedition = \"2021\"\n";
    let util = "pub fn double(x: i32) -> i32 { x * 2 }\npub fn helper(x: i32) -> i32 { x + 10 }\npub fn triple(x: i32) -> i32 { x * 3 }\nfn secret(x: i32) -> i32 { x + 1000 }\n";
    let lib_group = "mod util;\n\nuse util::{double, helper, triple as tri};\n\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    double(n) + helper(3) + tri(2)\n}\n";
    let input = zip_bytes(&[
        ("Cargo.toml", cargo.as_bytes()),
        ("src/lib.rs", lib_group.as_bytes()),
        ("src/util.rs", util.as_bytes()),
    ]);
    let project: Project = zipio::read_project(Cursor::new(input)).expect("input lesen");
    let wasm = backend_wasmrustwasm::compile_project(&project).expect("gruppen compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_modgrp_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("mod8.wasm");
    std::fs::write(&wp, &wasm).expect("wasm schreiben");
    let js = dir.join("run.cjs");
    std::fs::write(&js, "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;console.log(e.run(5)+' '+e.run(0));});").expect("js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "29 19",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let lib_glob = "mod util;\n\nuse util::*;\n\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    double(n) + helper(3) + triple(2)\n}\n";
    let input2 = zip_bytes(&[
        ("Cargo.toml", cargo.as_bytes()),
        ("src/lib.rs", lib_glob.as_bytes()),
        ("src/util.rs", util.as_bytes()),
    ]);
    let project2: Project = zipio::read_project(Cursor::new(input2)).expect("input2");
    let wasm2 = backend_wasmrustwasm::compile_project(&project2).expect("glob compilen");
    let wp2 = dir.join("mod8g.wasm");
    std::fs::write(&wp2, &wasm2).expect("wasm2");
    let js2 = dir.join("run2.cjs");
    std::fs::write(&js2, "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;console.log(e.run(5)+' '+e.run(0));});").expect("js2");
    let out2 = std::process::Command::new("node")
        .arg(js2.to_str().unwrap())
        .arg(wp2.to_str().unwrap())
        .output()
        .expect("node2");
    assert_eq!(
        String::from_utf8_lossy(&out2.stdout).trim(),
        "29 19",
        "stderr: {}",
        String::from_utf8_lossy(&out2.stderr)
    );

    let lib_priv = "mod util;\n\nuse util::*;\n\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    secret(2) + double(n)\n}\n";
    let input3 = zip_bytes(&[
        ("Cargo.toml", cargo.as_bytes()),
        ("src/lib.rs", lib_priv.as_bytes()),
        ("src/util.rs", util.as_bytes()),
    ]);
    let project3: Project = zipio::read_project(Cursor::new(input3)).expect("input3");
    let err = backend_wasmrustwasm::compile_project(&project3).expect_err("privater glob-import");
    let msg = format!("{err}");
    assert!(
        msg.contains("secret") && msg.contains("privat") && msg.contains("glob-import"),
        "meldung: {msg}"
    );

    let lib_unknown = "mod util;\n\nuse util::*;\n\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    nope(2) + double(n)\n}\n";
    let input4 = zip_bytes(&[
        ("Cargo.toml", cargo.as_bytes()),
        ("src/lib.rs", lib_unknown.as_bytes()),
        ("src/util.rs", util.as_bytes()),
    ]);
    let project4: Project = zipio::read_project(Cursor::new(input4)).expect("input4");
    let err4 = backend_wasmrustwasm::compile_project(&project4).expect_err("unbekannter glob-name");
    let msg4 = format!("{err4}");
    assert!(
        msg4.contains("nope") && msg4.contains("unbekannte funktion"),
        "meldung: {msg4}"
    );
}

#[test]
fn e2e_module_path_attribut() {
    let cargo = "[package]\nname = \"pathmod\"\nversion = \"0.1.0\"\nedition = \"2021\"\n";
    let lib = "#[path = \"weird/impl_a.rs\"]\nmod util;\n\nuse util::{double, triple as tri};\nuse util::sub::bump;\n\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    double(n) + tri(3) + bump(4)\n}\n";
    let impl_a = "pub mod sub;\n\npub fn double(x: i32) -> i32 { x * 2 }\npub fn triple(x: i32) -> i32 { x * 3 }\n";
    let sub = "pub fn bump(x: i32) -> i32 { x + 1 }\n";
    let input = zip_bytes(&[
        ("Cargo.toml", cargo.as_bytes()),
        ("src/lib.rs", lib.as_bytes()),
        ("src/weird/impl_a.rs", impl_a.as_bytes()),
        ("src/weird/sub.rs", sub.as_bytes()),
    ]);
    let project: Project = zipio::read_project(Cursor::new(input)).expect("input lesen");
    let src = backend_wasmrustwasm::project_source(&project).expect("project source");
    assert!(src.contains("use \"util\";"), "modul-marker fehlt: {src}");
    assert!(src.contains("use \"util::sub\";"), "kind-marker fehlt: {src}");
    assert!(!src.contains("#[path"), "path-attribut nicht entfernt: {src}");
    let wasm = backend_wasmrustwasm::compile_project(&project).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_modpath_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("pathmod.wasm");
    std::fs::write(&wp, &wasm).expect("wasm schreiben");
    let js = dir.join("run.cjs");
    std::fs::write(&js, "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;console.log(e.run(5)+' '+e.run(0));});").expect("js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "24 14",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn e2e_cfg_attr_path_modul() {
    fn run_wasm(wasm: &[u8], label: &str) -> String {
        let dir = std::env::temp_dir().join(format!(
            "wasmrustwasm_cfgpath_{}_{}",
            label,
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).expect("tmp");
        let wp = dir.join(format!("{label}.wasm"));
        std::fs::write(&wp, wasm).expect("wasm schreiben");
        let js = dir.join("run.cjs");
        std::fs::write(&js, "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;console.log(e.run(0)+' '+e.run(5));});").expect("js");
        let out = std::process::Command::new("node")
            .arg(js.to_str().unwrap())
            .arg(wp.to_str().unwrap())
            .output()
            .expect("node");
        assert!(
            out.status.success(),
            "node fehler: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    let lib = "#[cfg_attr(feature = \"alt\", path = \"weird/impl_alt.rs\")]\nmod util;\n\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    util::value(n)\n}\n";
    let util = "pub fn value(n: i32) -> i32 { n + 1 }\n";
    let alt = "pub fn value(n: i32) -> i32 { n * 10 }\n";
    let cargo_on = "[package]\nname = \"cfgpath\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[features]\ndefault = [\"alt\"]\nalt = []\n";
    let input_on = zip_bytes(&[
        ("Cargo.toml", cargo_on.as_bytes()),
        ("src/lib.rs", lib.as_bytes()),
        ("src/util.rs", util.as_bytes()),
        ("src/weird/impl_alt.rs", alt.as_bytes()),
    ]);
    let project_on: Project = zipio::read_project(Cursor::new(input_on)).expect("input on");
    let src_on = backend_wasmrustwasm::project_source(&project_on).expect("source on");
    assert!(src_on.contains("n * 10"), "alt-pfad fehlt: {src_on}");
    assert!(!src_on.contains("n + 1"), "default-pfad doppelt: {src_on}");
    assert!(!src_on.contains("#[cfg_attr"), "cfg_attr nicht entfernt: {src_on}");
    let wasm_on = backend_wasmrustwasm::compile_project(&project_on).expect("compile on");
    assert_eq!(run_wasm(&wasm_on, "on"), "0 50");

    let cargo_off = "[package]\nname = \"cfgpath2\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[features]\nalt = []\n";
    let input_off = zip_bytes(&[
        ("Cargo.toml", cargo_off.as_bytes()),
        ("src/lib.rs", lib.as_bytes()),
        ("src/util.rs", util.as_bytes()),
        ("src/weird/impl_alt.rs", alt.as_bytes()),
    ]);
    let project_off: Project = zipio::read_project(Cursor::new(input_off)).expect("input off");
    let src_off = backend_wasmrustwasm::project_source(&project_off).expect("source off");
    assert!(src_off.contains("n + 1"), "default-pfad fehlt: {src_off}");
    assert!(!src_off.contains("n * 10"), "inaktiver alt-pfad dabei: {src_off}");
    let wasm_off = backend_wasmrustwasm::compile_project(&project_off).expect("compile off");
    assert_eq!(run_wasm(&wasm_off, "off"), "1 6");

    let feats: Vec<String> = vec![String::from("alt")];
    let wasm_feat =
        backend_wasmrustwasm::compile_project_opts(&project_off, &feats).expect("compile feat");
    assert_eq!(run_wasm(&wasm_feat, "feat"), "0 50");

    let lib_bad = "#[cfg_attr(target_os = \"linux\", path = \"weird/impl_alt.rs\")]\nmod util;\n\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    util::value(n)\n}\n";
    let input_bad = zip_bytes(&[
        ("Cargo.toml", cargo_off.as_bytes()),
        ("src/lib.rs", lib_bad.as_bytes()),
        ("src/util.rs", util.as_bytes()),
        ("src/weird/impl_alt.rs", alt.as_bytes()),
    ]);
    let project_bad: Project = zipio::read_project(Cursor::new(input_bad)).expect("input bad");
    let err = backend_wasmrustwasm::compile_project(&project_bad).expect_err("bad prädikat");
    let msg = format!("{err}");
    assert!(
        msg.contains("cfg-prädikat") && msg.contains("nicht unterstützt"),
        "meldung: {msg}"
    );
}

#[test]
fn e2e_module_glob_lokal() {
    let cargo = "[package]\nname = \"globlocal\"\nversion = \"0.1.0\"\nedition = \"2021\"\n";
    let lib = "mod a;\nmod b;\nmod m;\n\nuse b::*;\n\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    f() * 100 + m::call() + n * 0\n}\n";
    let a = "pub fn f() -> i32 { 10 }\n";
    let b = "pub fn f() -> i32 { 1 }\n";
    let m = "use crate::a::*;\n\npub fn call() -> i32 {\n    f()\n}\n";
    let input = zip_bytes(&[
        ("Cargo.toml", cargo.as_bytes()),
        ("src/lib.rs", lib.as_bytes()),
        ("src/a.rs", a.as_bytes()),
        ("src/b.rs", b.as_bytes()),
        ("src/m.rs", m.as_bytes()),
    ]);
    let project: Project = zipio::read_project(Cursor::new(input)).expect("input");
    let wasm = backend_wasmrustwasm::compile_project(&project).expect("glob-lokal compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_globl_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("globl.wasm");
    std::fs::write(&wp, &wasm).expect("wasm schreiben");
    let js = dir.join("run.cjs");
    std::fs::write(&js, "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;console.log(e.run(0)+' '+e.run(5));});").expect("js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "110 110",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let lib_leak = "mod a;\nmod b;\nmod m;\n\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    f() + m::call() + n * 0\n}\n";
    let input2 = zip_bytes(&[
        ("Cargo.toml", cargo.as_bytes()),
        ("src/lib.rs", lib_leak.as_bytes()),
        ("src/a.rs", a.as_bytes()),
        ("src/b.rs", b.as_bytes()),
        ("src/m.rs", m.as_bytes()),
    ]);
    let project2: Project = zipio::read_project(Cursor::new(input2)).expect("input2");
    let err = backend_wasmrustwasm::compile_project(&project2).expect_err("glob-leak");
    let msg = format!("{err}");
    assert!(
        msg.contains("unbekannte funktion 'f'"),
        "meldung: {msg}"
    );
}
