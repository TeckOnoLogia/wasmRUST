use std::collections::BTreeMap;
use std::io::{BufRead, Cursor, Read, Write};
use std::net::{TcpListener, TcpStream};

use backend::{BackendKind, BuildOptions, CompileBackend, GlueMode, ManifestFile, Overrides};

mod doctor;
mod init;
mod native;
mod run;
mod test;
mod toolchain;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => {}
        Err(msg) => {
            if !msg.is_empty() {
                eprintln!("fehler: {msg}");
            }
            std::process::exit(1);
        }
    }
}

const HELP: &str = "\
wasmrustwasm — rust projekt (zip) -> wasm + js glue (zip)

gebrauch:
  wasmrustwasm build <in.zip> [-o out.zip] [--json]
                 [--glue minimal|bindgen]
                 [--target <triple>] [--dev] [--features a,b]
                 [--name <crate>] [--allow-unsupported]
  wasmrustwasm probe <in.zip|Cargo.toml>
  wasmrustwasm check <in.zip|datei.rs> [--json] [--allow-unsupported]
  wasmrustwasm ir-check <in.zip|datei.rs>
  wasmrustwasm emit-c <in.zip> [-o out.c]
  wasmrustwasm ir-emit <in.zip|datei.rs> [-o out.wasm]
  wasmrustwasm build-native <in.zip> [-o out-dir] [--binary <export>]
                 [--run <n>] [--app] [--cc clang] [--target <triple>] [--link] [--shared]
                 [--toolchain auto|host|zig|mingw|musl-gcc|path:<dir>|plugin:<name>]
                 [--toolchain-dir <dir>] [--offline]
  wasmrustwasm toolchain list|install|doctor|verify [optionen]
  wasmrustwasm run <zip|dir|datei.rs> [--main <export>] [--arg <wert>]...
                 [--json] [--timeout-ms <n>] [--features a,b] [--dev]
                 [--name <crate>] [--allow-unsupported]
  wasmrustwasm test [dir|zip|datei.rs] [--test <datei>] [--filter <substr>]
                 [--json] [--timeout-ms <n>]
  wasmrustwasm doctor [--json] [--require]
  wasmrustwasm init <dir> [--force] [--with-tests] [--json]
  wasmrustwasm serve [--host <addr>] [--port <n>]
  wasmrustwasm daemon

optionen in der eingabe-zip (optional): wasmrustwasm.toml
  [glue]  mode = \"minimal\" | \"bindgen\"   name = \"...\"?
  [build] target = \"...\"  release = true|false  backend = \"wasmrustwasm\"

das native backend (cargo/wasm-bindgen) wurde in Phase 5 entfernt; standard ist
wasmrustwasm (eigener compiler, kein llvm).

output-zip (immer store-only): <name>.wasm, <name>.js, weitere dateien.
";

pub(crate) fn usage() -> String {
    format!("ungültige argumente.\n\n{HELP}")
}

fn run(args: &[String]) -> Result<(), String> {
    if args.is_empty() {
        print!("{HELP}");
        return Ok(());
    }
    match args[0].as_str() {
        "help" | "--help" | "-h" => {
            print!("{HELP}");
            Ok(())
        }
        "build" => run_build(&args[1..]),
        "run" => run::run(&args[1..]),
        "test" => test::run(&args[1..]),
        "doctor" => doctor::run(&args[1..]),
        "init" => init::run(&args[1..]),
        "check" => run_check(&args[1..]),
        "emit-c" => run_emit_c(&args[1..]),
        "ir-emit" => run_ir_emit(&args[1..]),
        "build-native" => toolchain::run_build_native(&args[1..]),
        "toolchain" => toolchain::run_toolchain(&args[1..]),
        "probe" => run_probe(&args[1..]),
        "ir-check" => run_ir_check(&args[1..]),
        "serve" => run_serve(&args[1..]),
        "daemon" => run_daemon(),
        _ => Err(usage()),
    }
}

fn run_build(args: &[String]) -> Result<(), String> {
    let mut input: Option<String> = None;
    let mut output: Option<String> = None;
    let mut json = false;
    let mut overrides = Overrides::default();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-o" | "--output" => {
                output = args.get(i + 1).map(|s| s.to_string());
                i += 2;
            }
            "--json" => {
                json = true;
                i += 1;
            }
            "--glue" => {
                let v = args.get(i + 1).ok_or("--glue braucht wert")?;
                overrides.glue_mode = Some(
                    v.parse::<GlueModeArg>()
                        .map_err(|_| format!("unbekannter glue mode: {v}"))?
                        .0,
                );
                i += 2;
            }
            "--target" => {
                overrides.target =
                    Some(args.get(i + 1).ok_or("--target braucht wert")?.to_string());
                i += 2;
            }
            "--dev" => {
                overrides.release = Some(false);
                i += 1;
            }
            "--features" => {
                let v = args.get(i + 1).ok_or("--features braucht wert")?;
                for part in v.split(',') {
                    let nm: String = part.trim().to_string();
                    if !nm.is_empty() {
                        overrides.features.push(nm);
                    }
                }
                i += 2;
            }
            "--name" => {
                overrides.name =
                    Some(args.get(i + 1).ok_or("--name braucht wert")?.to_string());
                i += 2;
            }
            "--allow-unsupported" => {
                overrides.allow_unsupported = true;
                i += 1;
            }
            "--backend" => {
                let v = args.get(i + 1).ok_or("--backend braucht wert")?;
                overrides.backend = Some(match v.as_str() {
                    "native" => BackendKind::Native,
                    "wasmrustwasm" => BackendKind::WasmRustWasm,
                    _ => return Err(format!("unbekanntes backend: {v} (nur wasmrustwasm)")),
                });
                i += 2;
            }
            arg if arg.starts_with('-') => return Err(format!("unbekannte option: {arg}")),
            _ if input.is_none() => {
                input = Some(args[i].clone());
                i += 1;
            }
            _ => return Err(usage()),
        }
    }
    let input = input.ok_or_else(usage)?;
    let output = output.unwrap_or_else(|| default_output(&input));

    println!("wasmrustwasm build: {input} -> {output}");
    let project = read_input_project(&input)?;
    let mut gate_warnings: Vec<String> = match gate_project(&project, overrides.allow_unsupported) {
        Ok(ws) => ws,
        Err(msg) => {
            if json {
                println!(
                    "{{\"ok\":false,\"diagnostics\":[{}]}}",
                    e001_diag(msg).json()
                );
                return Err(String::new());
            }
            return Err(msg);
        }
    };
    let opts = build_options(&project, &overrides)?;
    println!(
        "crate '{}' | target '{}' | glue {:?} | out-name '{}'",
        opts.crate_name, opts.target, opts.glue_mode, opts.glue_name
    );

    let result = match opts.backend {
        BackendKind::Native => {
            return Err(String::from(
                "native-backend wurde in Phase 5 entfernt; nutze --backend wasmrustwasm",
            ));
        }
        BackendKind::WasmRustWasm => {
            backend_wasmrustwasm::CompilerBackend::new().build(&project, &opts)
        }
    };
    let result = match result {
        Ok(result) => result,
        Err(backend::Error::Compiler {
            msg,
            line,
            col,
            phase,
            len,
        }) => {
            let diag = Diag {
                code: phase_code_of(&phase).to_string(),
                phase,
                msg,
                line,
                col,
                len,
            };
            if json {
                println!("{{\"ok\":false,\"diagnostics\":[{}]}}", diag.json());
                return Err(String::new());
            }
            return Err(format!("build: {}", diag.human()));
        }
        Err(e) => {
            if json {
                let diag = Diag {
                    code: String::from("B001"),
                    phase: String::from("build"),
                    msg: format!("{e}"),
                    line: 0,
                    col: 0,
                    len: 0,
                };
                println!("{{\"ok\":false,\"diagnostics\":[{}]}}", diag.json());
                return Err(String::new());
            }
            return Err(format!("build: {e}"));
        }
    };

    let mut warnings: Vec<String> = Vec::new();
    for w in gate_warnings.drain(..) {
        warnings.push(w);
    }
    match compiler::wasmmeta::exports(&result.wasm) {
        Ok(info) => {
            let usable = info
                .func_names()
                .iter()
                .filter(|n| *n != "alloc" && *n != "memory")
                .count();
            if usable == 0 {
                warnings.push(String::from(
                    "keine exporte gefunden (kein '#[no_mangle] pub extern \"C\" fn' im projekt?)",
                ));
            }
        }
        Err(_) => {}
    }

    let out_files = output_files(&opts, result);
    let out_bytes: Vec<u8> = {
        let mut buf = Vec::new();
        zipio::write_zip_store(&out_files, Cursor::new(&mut buf))
            .map_err(|e| format!("out zip schreiben: {e}"))?;
        buf
    };
    std::fs::write(&output, out_bytes).map_err(|e| format!("{output} schreiben: {e}"))?;
    if json {
        let warnings_json: Vec<String> = warnings
            .iter()
            .map(|w| json_str(w))
            .collect();
        println!(
            "{{\"ok\":true,\"out\":{},\"files\":{},\"warnings\":[{}]}}",
            json_str(&output),
            out_files.len(),
            warnings_json.join(",")
        );
    } else {
        for w in warnings.iter() {
            eprintln!("warn: {w}");
        }
        println!("ok: {} dateien -> {output}", out_files.len());
    }
    Ok(())
}

fn output_files(
    opts: &BuildOptions,
    result: backend::CompileOutput,
) -> BTreeMap<String, Vec<u8>> {
    let mut out_files: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    out_files.insert(format!("{}.wasm", opts.glue_name), result.wasm);
    out_files.insert(
        format!("{}.js", opts.glue_name),
        result.glue_js.into_bytes(),
    );
    if !result.types_ts.is_empty() {
        out_files.insert(
            format!("{}.d.ts", opts.glue_name),
            result.types_ts.into_bytes(),
        );
    }
    if !result.demo_html.is_empty() {
        out_files.insert("index.html".to_string(), result.demo_html.into_bytes());
    }
    for (name, text) in &result.extras {
        out_files.insert(name.clone(), text.as_bytes().to_vec());
    }
    out_files
}

pub(crate) fn read_input_project(input: &str) -> Result<zipio::Project, String> {
    let bytes = std::fs::read(input).map_err(|e| format!("{input} lesen: {e}"))?;
    zipio::read_project(Cursor::new(bytes)).map_err(|e| format!("zip lesen ({input}): {e}"))
}

fn manifest_target_paths(cargo_toml: &str) -> (String, String) {
    let mut lib_path: String = String::from("src/lib.rs");
    let mut bin_path: String = String::from("src/main.rs");
    if let Ok(v) = toml::from_str::<toml::Value>(cargo_toml) {
        if let Some(p) = v
            .get("lib")
            .and_then(|l| l.get("path"))
            .and_then(|p| p.as_str())
        {
            lib_path = p.to_string();
        }
        if let Some(first) = v.get("bin").and_then(|b| b.as_array()).and_then(|a| a.first()) {
            if let Some(p) = first.get("path").and_then(|p| p.as_str()) {
                bin_path = p.to_string();
            }
        }
    }
    (lib_path, bin_path)
}

pub(crate) fn build_options(
    project: &zipio::Project,
    overrides: &Overrides,
) -> Result<BuildOptions, String> {
    let cargo_toml = project
        .get("Cargo.toml")
        .map(|v| String::from_utf8_lossy(v).to_string())
        .ok_or_else(|| "kein Cargo.toml im projekt".to_string())?;
    let crate_name = match overrides.name.clone() {
        Some(n) => n,
        None => {
            let (lib_path, bin_path) = manifest_target_paths(&cargo_toml);
            let has_lib = project.contains_key(&lib_path);
            let has_main = project.contains_key(&bin_path);
            let tgt = backend::read_target_name_opt(&cargo_toml, has_lib, has_main)
                .map_err(|e| format!("{e}"))?;
            match tgt {
                Some(n) => n,
                None => {
                    match backend::read_crate_name_opt(&cargo_toml).map_err(|e| format!("{e}"))? {
                        Some(n) => n,
                        None => virtual_workspace_name(&cargo_toml, project)?,
                    }
                }
            }
        }
    };
    let manifest = project
        .get("wasmrustwasm.toml")
        .map(|v| -> Result<ManifestFile, String> {
            backend::manifest_from_toml(&String::from_utf8_lossy(v)).map_err(|e| format!("{e}"))
        })
        .transpose()?
        .unwrap_or(ManifestFile::default());
    BuildOptions::from_manifest(&crate_name, &manifest, overrides).map_err(|e| format!("{e}"))
}

fn virtual_workspace_name(
    cargo_toml: &str,
    project: &zipio::Project,
) -> Result<String, String> {
    let members = workspace_members(cargo_toml);
    let mut names: Vec<String> = Vec::new();
    for m in members.iter() {
        let mp = format!("{m}/Cargo.toml");
        if let Some(b) = project.get(&mp) {
            let text = String::from_utf8_lossy(b).to_string();
            if let Ok(Some(n)) = backend::read_crate_name_opt(&text) {
                names.push(n);
            }
        }
    }
    names.sort();
    names.dedup();
    match names.len() {
        1 => Ok(names.into_iter().next().unwrap()),
        0 => Err(String::from(
            "virtueller workspace ohne paket-name: --name angeben",
        )),
        _ => Err(format!(
            "virtueller workspace mit mehreren member-namen ({}) --name angeben",
            names.join(", ")
        )),
    }
}

pub(crate) struct Diag {
    pub(crate) code: String,
    pub(crate) phase: String,
    pub(crate) msg: String,
    pub(crate) line: usize,
    pub(crate) col: usize,
    pub(crate) len: usize,
}

pub(crate) fn phase_code_of(name: &str) -> &'static str {
    match name {
        "parse" => "P001",
        "compile" => "C001",
        "typecheck" => "T001",
        "codegen" => "G001",
        "projekt" | "io" => "E001",
        _ => "B001",
    }
}

impl Diag {
    fn json(&self) -> String {
        format!(
            "{{\"code\":{},\"phase\":{},\"message\":{},\"line\":{},\"col\":{},\"len\":{}}}",
            json_str(&self.code),
            json_str(&self.phase),
            json_str(&self.msg),
            self.line,
            self.col,
            self.len
        )
    }

    pub(crate) fn human(&self) -> String {
        if self.line == 0 && self.col == 0 {
            format!("fehler [{} {}]: {}", self.code, self.phase, self.msg)
        } else {
            format!(
                "fehler [{} {}] {}:{}: {}",
                self.code, self.phase, self.line, self.col, self.msg
            )
        }
    }
}

fn compile_source(src: &str) -> Result<usize, Diag> {
    match compiler::compile(src) {
        Ok(wasm) => Ok(wasm.len()),
        Err(e) => Err(Diag {
            code: compiler::phase_code(e.phase).to_string(),
            phase: compiler::phase_name(e.phase).to_string(),
            msg: e.msg,
            line: e.line,
            col: e.col,
            len: e.len,
        }),
    }
}

fn cli_inc_walk(
    dir: &std::path::Path,
    base: &std::path::Path,
    names: &mut Vec<String>,
    datas: &mut Vec<u8>,
    offs: &mut Vec<u32>,
    lens: &mut Vec<u32>,
    budget: &mut usize,
) {
    if names.len() >= 512 || *budget >= 16 * 1024 * 1024 {
        return;
    }
    let rd = match std::fs::read_dir(dir) {
        Ok(v) => v,
        Err(_) => return,
    };
    for ent in rd.flatten() {
        let pth = ent.path();
        if pth.is_dir() {
            cli_inc_walk(&pth, base, names, datas, offs, lens, budget);
            continue;
        }
        let rel = match pth.strip_prefix(base) {
            Ok(r) => r,
            Err(_) => continue,
        };
        let rtxt = match rel.to_str() {
            Some(t) => t.to_string(),
            None => continue,
        };
        let bytes = match std::fs::read(&pth) {
            Ok(b) => b,
            Err(_) => continue,
        };
        if bytes.len() > 4 * 1024 * 1024 {
            continue;
        }
        *budget += bytes.len();
        names.push(rtxt);
        offs.push(datas.len() as u32);
        lens.push(bytes.len() as u32);
        for b in bytes.iter() {
            datas.push(*b);
        }
        if names.len() >= 512 || *budget >= 16 * 1024 * 1024 {
            return;
        }
    }
}

fn cli_expand_includes(input: &str, text: &str) -> Result<String, Diag> {
    let p0 = std::path::Path::new(input);
    let mut base = match p0.parent() {
        Some(p) => p,
        None => std::path::Path::new("."),
    };
    if base.as_os_str().is_empty() {
        base = std::path::Path::new(".");
    }
    let mut names: Vec<String> = Vec::new();
    let mut datas: Vec<u8> = Vec::new();
    let mut offs: Vec<u32> = Vec::new();
    let mut lens: Vec<u32> = Vec::new();
    let mut budget: usize = 0;
    cli_inc_walk(base, base, &mut names, &mut datas, &mut offs, &mut lens, &mut budget);
    let incs = compiler::IncFiles {
        names,
        datas,
        offs,
        lens,
    };
    compiler::expand_includes(text, "", &incs, "cli").map_err(|m| Diag {
        code: String::from("E001"),
        phase: String::from("include"),
        msg: m,
        line: 0,
        col: 0,
        len: 0,
    })
}

pub(crate) fn project_source(input: &str) -> Result<String, Diag> {
    if input.ends_with(".rs") {
        let text = std::fs::read_to_string(input).map_err(|e| Diag {
            code: String::from("E001"),
            phase: String::from("io"),
            msg: format!("{input} lesen: {e}"),
            line: 0,
            col: 0,
            len: 0,
        })?;
        return cli_expand_includes(input, &text);
    }
    let project = read_input_project(input).map_err(|msg| Diag {
        code: String::from("E001"),
        phase: String::from("projekt"),
        msg,
        line: 0,
        col: 0,
        len: 0,
    })?;
    backend_wasmrustwasm::project_source(&project).map_err(|e| Diag {
        code: String::from("E001"),
        phase: String::from("projekt"),
        msg: format!("{e}"),
        line: 0,
        col: 0,
        len: 0,
    })
}

fn dep_table(v: &toml::Value, key: &str, out: &mut Vec<(String, bool)>) {
    if let Some(t) = v.get(key).and_then(|x| x.as_table()) {
        for (name, val) in t {
            let path = val
                .as_table()
                .map(|x| x.contains_key("path"))
                .unwrap_or(false);
            out.push((name.clone(), path));
        }
    }
}

fn probe_cargo(text: &str, label: &str, build_script: bool, lockfile: bool) -> Result<serde_json::Value, String> {
    let v: toml::Value =
        toml::from_str(text).map_err(|e| format!("Cargo.toml parse: {e}"))?;
    let mut build_script_eff: bool = build_script;
    let mut build_decl_path: String = String::new();
    if let Some(bv) = v.get("package").and_then(|p| p.get("build")) {
        if let Some(bs) = bv.as_str() {
            if !bs.is_empty() {
                build_script_eff = true;
                build_decl_path = bs.to_string();
            }
        } else if let Some(bb) = bv.as_bool() {
            build_script_eff = bb;
            if bb {
                build_decl_path = String::from("true");
            }
        }
    }
    let name = v
        .get("package")
        .and_then(|p| p.get("name"))
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string();
    let edition = v
        .get("package")
        .and_then(|p| p.get("edition"))
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string();
    let mut deps: Vec<(String, bool)> = Vec::new();
    dep_table(&v, "dependencies", &mut deps);
    if let Some(t) = v.get("target").and_then(|x| x.as_table()) {
        for (_, tv) in t {
            dep_table(tv, "dependencies", &mut deps);
        }
    }
    let mut dev_deps: Vec<String> = Vec::new();
    let mut dev_table: Vec<(String, bool)> = Vec::new();
    dep_table(&v, "dev-dependencies", &mut dev_table);
    if let Some(t) = v.get("target").and_then(|x| x.as_table()) {
        for (_, tv) in t {
            dep_table(tv, "dev-dependencies", &mut dev_table);
        }
    }
    for (n, _) in dev_table.iter() {
        dev_deps.push(n.clone());
    }
    let mut build_deps: Vec<String> = Vec::new();
    let mut build_table: Vec<(String, bool)> = Vec::new();
    dep_table(&v, "build-dependencies", &mut build_table);
    if let Some(t) = v.get("target").and_then(|x| x.as_table()) {
        for (_, tv) in t {
            dep_table(tv, "build-dependencies", &mut build_table);
        }
    }
    for (n, _) in build_table.iter() {
        build_deps.push(n.clone());
    }
    let proc_macro_lib = v
        .get("lib")
        .and_then(|l| l.get("proc-macro"))
        .and_then(|x| x.as_bool())
        .unwrap_or(false);
    let mut crate_types: Vec<String> = Vec::new();
    if let Some(arr) = v
        .get("lib")
        .and_then(|l| l.get("crate-type"))
        .and_then(|x| x.as_array())
    {
        for it in arr.iter() {
            if let Some(s) = it.as_str() {
                crate_types.push(s.to_string());
            }
        }
    }
    let links = v
        .get("package")
        .and_then(|p| p.get("links"))
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string();
    let native_link = !links.is_empty() || crate_types.iter().any(|c| c == "staticlib");
    let proc_list = [
        "serde_derive",
        "syn",
        "quote",
        "proc-macro2",
        "darling",
        "darling_core",
        "async-trait",
    ];
    let heavy_list = [
        "tauri",
        "tauri-build",
        "wry",
        "tokio",
        "windows",
        "windows-sys",
        "objc2",
        "jni",
        "bevy",
        "egui",
        "eframe",
    ];
    let mut proc_macro: Vec<String> = Vec::new();
    let mut heavy: Vec<String> = Vec::new();
    let mut path_deps: Vec<String> = Vec::new();
    let mut all_names: Vec<String> = Vec::new();
    for (n, is_path) in deps.iter() {
        all_names.push(n.clone());
        if *is_path {
            path_deps.push(n.clone());
        }
        if proc_list.iter().any(|p| p == n) {
            proc_macro.push(n.clone());
        }
        if heavy_list.iter().any(|p| p == n) {
            heavy.push(n.clone());
        }
    }
    let (tier, reason) = if native_link {
        (
            "T4",
            String::from("native link-abhängigkeit (links/staticlib)"),
        )
    } else if proc_macro_lib {
        ("T4", String::from("proc-macro-crate (lib.proc-macro = true)"))
    } else if !heavy.is_empty() {
        ("T4", format!("plattform-/öko-abhängig: {}", heavy.join(", ")))
    } else if build_script_eff {
        let reason_bs: String = if build_decl_path.is_empty() {
            String::from("build.rs vorhanden")
        } else {
            format!("build-skript deklariert (package.build = \"{build_decl_path}\")")
        };
        ("T4", reason_bs)
    } else if !proc_macro.is_empty() {
        ("T4", format!("proc-macro-abhängig: {}", proc_macro.join(", ")))
    } else if deps.is_empty() {
        ("T0", String::from("keine abhängigkeiten"))
    } else if path_deps.len() == deps.len() {
        ("T1", String::from("nur path-abhängigkeiten"))
    } else {
        ("T3", String::from("registry-abhängigkeiten"))
    };
    Ok(serde_json::json!({
        "manifest": label,
        "name": name,
        "edition": edition,
        "tier": tier,
        "reason": reason,
        "buildScript": build_script_eff,
        "lockfile": lockfile,
        "dependencies": all_names,
        "pathDependencies": path_deps,
        "procMacroDependencies": proc_macro,
        "procMacroCrate": proc_macro_lib,
        "heavyDependencies": heavy,
        "devDependencies": dev_deps,
        "buildDependencies": build_deps,
        "ownCompiler": tier == "T0" || tier == "T1",
    }))
}

fn probe_input(input: &str) -> Result<serde_json::Value, String> {
    if input.ends_with(".toml") {
        let text = std::fs::read_to_string(input)
            .map_err(|e| format!("{input} lesen: {e}"))?;
        let dir = std::path::Path::new(input)
            .parent()
            .unwrap_or_else(|| std::path::Path::new("."));
        let build_script = dir.join("build.rs").exists();
        let lockfile = dir.join("Cargo.lock").exists();
        let mut v = probe_cargo(&text, input, build_script, lockfile)?;
        let mut acc = ProbeAcc::from_value(&v);
        let mut seen = std::collections::BTreeSet::new();
        let mut stack: Vec<String> = Vec::new();
        let mut cfg_project: zipio::Project = std::collections::BTreeMap::new();
        for key in [".cargo/config.toml", ".cargo/config"] {
            if let Ok(bytes) = std::fs::read(dir.join(key)) {
                cfg_project.insert(key.to_string(), bytes);
            }
        }
        let vendor_dirs = backend_wasmrustwasm::config_vendor_dirs(&cfg_project);
        walk_disk_deps(dir, "", &text, &mut seen, &mut stack, &vendor_dirs, 0, &mut acc)?;
        apply_acc(&mut v, &acc);
        return Ok(v);
    }
    let project = read_input_project(input)?;
    probe_project(&project)
}

fn probe_project(project: &zipio::Project) -> Result<serde_json::Value, String> {
    let text = project
        .get("Cargo.toml")
        .map(|b| String::from_utf8_lossy(b).to_string())
        .ok_or_else(|| String::from("Cargo.toml fehlt"))?;
    let mut v = probe_cargo(
        &text,
        "Cargo.toml",
        project.contains_key("build.rs"),
        project.contains_key("Cargo.lock"),
    )?;
    merge_workspace(&mut v, project, &text)?;
    let mut acc = ProbeAcc::from_value(&v);
    let mut seen = std::collections::BTreeSet::new();
    let mut stack: Vec<String> = Vec::new();
    let vendor_dirs = backend_wasmrustwasm::config_vendor_dirs(project);
    walk_project_deps(
        project,
        "",
        &text,
        &mut seen,
        &mut stack,
        &vendor_dirs,
        0,
        &mut acc,
    )?;
    apply_acc(&mut v, &acc);
    Ok(v)
}

fn workspace_members(text: &str) -> Vec<String> {
    let v: toml::Value = match toml::from_str(text) {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };
    let arr = match v.get("workspace").and_then(|w| w.get("members")) {
        Some(a) => a,
        None => return Vec::new(),
    };
    let mut out: Vec<String> = Vec::new();
    if let Some(items) = arr.as_array() {
        for it in items {
            if let Some(s) = it.as_str() {
                out.push(s.to_string());
            }
        }
    }
    out
}

fn tier_rank(tier: &str) -> u8 {
    match tier {
        "T0" => 0,
        "T1" => 1,
        "T2" => 2,
        "T3" => 3,
        _ => 4,
    }
}

fn merge_workspace(
    v: &mut serde_json::Value,
    project: &zipio::Project,
    root_text: &str,
) -> Result<(), String> {
    let members_raw = workspace_members(root_text);
    if members_raw.is_empty() {
        return Ok(());
    }
    let members = backend_wasmrustwasm::expand_members(project, &members_raw);
    let mut list: Vec<serde_json::Value> = Vec::new();
    let mut worst: u8 = tier_rank(v.get("tier").and_then(|t| t.as_str()).unwrap_or("T4"));
    let mut reasons: Vec<String> = Vec::new();
    let mut build_script = v
        .get("buildScript")
        .and_then(|b| b.as_bool())
        .unwrap_or(false);
    let mut deps_all: Vec<String> = Vec::new();
    for m in members.iter() {
        let mp = format!("{m}/Cargo.toml");
        let text = match project.get(&mp) {
            Some(b) => String::from_utf8_lossy(b).to_string(),
            None => {
                return Err(format!("{mp}: Cargo.toml fehlt"));
            }
        };
        let bs = project.contains_key(&format!("{m}/build.rs"));
        let lf = project.contains_key(&format!("{m}/Cargo.lock"));
        let mv = probe_cargo(&text, &mp, bs, lf)?;
        let mt = mv
            .get("tier")
            .and_then(|t| t.as_str())
            .unwrap_or("T4")
            .to_string();
        let rank = tier_rank(&mt);
        if rank > worst {
            worst = rank;
        }
        if mv
            .get("buildScript")
            .and_then(|b| b.as_bool())
            .unwrap_or(false)
        {
            build_script = true;
        }
        let mreason = mv
            .get("reason")
            .and_then(|r| r.as_str())
            .unwrap_or("")
            .to_string();
        reasons.push(format!("{m}: {mreason}"));
        if let Some(ds) = mv.get("dependencies").and_then(|d| d.as_array()) {
            for d in ds {
                if let Some(n) = d.as_str() {
                    deps_all.push(n.to_string());
                }
            }
        }
        list.push(serde_json::json!({
            "path": m,
            "name": mv.get("name").cloned().unwrap_or(serde_json::Value::Null),
            "tier": mt,
            "reason": mreason,
        }));
    }
    let tier_name = match worst {
        0 => "T0",
        1 => "T1",
        2 => "T2",
        3 => "T3",
        _ => "T4",
    };
    let obj = v
        .as_object_mut()
        .ok_or_else(|| String::from("probe: kein json-objekt"))?;
    obj.insert(String::from("workspace"), serde_json::Value::Bool(true));
    obj.insert(
        String::from("workspaceMembers"),
        serde_json::Value::Array(list),
    );
    obj.insert(
        String::from("tier"),
        serde_json::Value::String(tier_name.to_string()),
    );
    obj.insert(
        String::from("reason"),
        serde_json::Value::String(reasons.join("; ")),
    );
    obj.insert(String::from("buildScript"), serde_json::Value::Bool(build_script));
    obj.insert(
        String::from("ownCompiler"),
        serde_json::Value::Bool(worst <= 1),
    );
    obj.insert(
        String::from("dependencies"),
        serde_json::json!(deps_all),
    );
    Ok(())
}

struct ProbeAcc {
    worst: u8,
    build_script: bool,
    reasons: Vec<String>,
    deps: Vec<String>,
    unresolved: Vec<String>,
}

impl ProbeAcc {
    fn from_value(v: &serde_json::Value) -> ProbeAcc {
        ProbeAcc {
            worst: tier_rank(v.get("tier").and_then(|t| t.as_str()).unwrap_or("T4")),
            build_script: v
                .get("buildScript")
                .and_then(|b| b.as_bool())
                .unwrap_or(false),
            reasons: Vec::new(),
            deps: Vec::new(),
            unresolved: Vec::new(),
        }
    }

    fn fold(&mut self, mv: &serde_json::Value, label: &str) {
        let mt = mv
            .get("tier")
            .and_then(|t| t.as_str())
            .unwrap_or("T4")
            .to_string();
        let rank = tier_rank(&mt);
        if rank > self.worst {
            self.worst = rank;
        }
        if mv.get("buildScript").and_then(|b| b.as_bool()).unwrap_or(false) {
            self.build_script = true;
        }
        if let Some(r) = mv.get("reason").and_then(|r| r.as_str()) {
            if !r.is_empty() {
                self.reasons.push(format!("{label}: {r}"));
            }
        }
        if let Some(ds) = mv.get("dependencies").and_then(|d| d.as_array()) {
            for d in ds {
                if let Some(n) = d.as_str() {
                    self.deps.push(n.to_string());
                }
            }
        }
        if let Some(us) = mv.get("heavyDependencies").and_then(|d| d.as_array()) {
            for u in us {
                if let Some(n) = u.as_str() {
                    self.deps.push(n.to_string());
                }
            }
        }
    }
}

fn apply_acc(v: &mut serde_json::Value, acc: &ProbeAcc) {
    let tier_name = match acc.worst {
        0 => "T0",
        1 => "T1",
        2 => "T2",
        3 => "T3",
        _ => "T4",
    };
    let obj = v
        .as_object_mut()
        .ok_or_else(|| String::from("probe: kein json-objekt"))
        .expect("probe objekt");
    obj.insert(String::from("tier"), serde_json::json!(tier_name));
    obj.insert(String::from("ownCompiler"), serde_json::json!(acc.worst <= 1));
    if acc.build_script {
        obj.insert(String::from("buildScript"), serde_json::json!(true));
    }
    if !acc.reasons.is_empty() {
        let base = obj
            .get("reason")
            .and_then(|r| r.as_str())
            .unwrap_or("")
            .to_string();
        let mut all = base;
        for r in acc.reasons.iter() {
            if !all.is_empty() {
                all.push_str("; ");
            }
            all.push_str(r);
        }
        obj.insert(String::from("reason"), serde_json::json!(all));
    }
    if !acc.deps.is_empty() {
        if let Some(ds) = obj.get_mut("dependencies").and_then(|d| d.as_array_mut()) {
            for d in acc.deps.iter() {
                ds.push(serde_json::json!(d));
            }
        }
    }
    if !acc.unresolved.is_empty() {
        obj.insert(
            String::from("unresolvedDependencies"),
            serde_json::json!(acc.unresolved),
        );
    }
}

fn path_is_escape(p: &str) -> bool {
    if p.starts_with('/') || p.starts_with('\\') {
        return true;
    }
    p == ".."
        || p.starts_with("../")
        || p.contains("/../")
        || p.ends_with("/..")
}

fn join_rel(dir: &str, rel: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for c in dir.split('/') {
        if !c.is_empty() && c != "." {
            parts.push(c);
        }
    }
    for c in rel.split('/') {
        if c.is_empty() || c == "." {
            continue;
        }
        if c == ".." {
            match parts.last() {
                Some(last) if *last != ".." => {
                    parts.pop();
                }
                _ => parts.push(".."),
            }
            continue;
        }
        parts.push(c);
    }
    parts.join("/")
}

fn dep_list(text: &str) -> Vec<(String, Option<String>, String, String)> {
    let v: toml::Value = match toml::from_str(text) {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };
    let mut out: Vec<(String, Option<String>, String, String)> = Vec::new();
    let mut collect = |tv: &toml::Value, target: &str| {
        if let Some(t) = tv.get("dependencies").and_then(|x| x.as_table()) {
            for (name, val) in t {
                let p = val
                    .as_table()
                    .and_then(|x| x.get("path"))
                    .and_then(|p| p.as_str())
                    .map(|p| p.to_string());
                let pkg = val
                    .as_table()
                    .and_then(|x| x.get("package"))
                    .and_then(|p| p.as_str())
                    .unwrap_or("")
                    .to_string();
                out.push((name.clone(), p, target.to_string(), pkg));
            }
        }
    };
    collect(&v, "");
    if let Some(t) = v.get("target").and_then(|x| x.as_table()) {
        for (cfg, tv) in t {
            collect(tv, cfg);
        }
    }
    out
}

fn vendor_dir_zip(
    project: &zipio::Project,
    dir: &str,
    name: &str,
    vendor_dirs: &Vec<String>,
) -> Option<String> {
    let mut vi: usize = 0;
    while vi < vendor_dirs.len() {
        let cand: String = format!("{}/{name}", vendor_dirs[vi]);
        vi += 1;
        if project.contains_key(&format!("{cand}/Cargo.toml")) {
            return Some(cand);
        }
    }
    let root_vendor = format!("vendor/{name}");
    if project.contains_key(&format!("{root_vendor}/Cargo.toml")) {
        return Some(root_vendor);
    }
    if !dir.is_empty() {
        let local = format!("{dir}/vendor/{name}");
        if project.contains_key(&format!("{local}/Cargo.toml")) {
            return Some(local);
        }
    }
    None
}

fn vendor_dir_disk(
    base: &std::path::Path,
    dir: &str,
    name: &str,
    vendor_dirs: &Vec<String>,
) -> Option<String> {
    let mut vi: usize = 0;
    while vi < vendor_dirs.len() {
        let cand: String = format!("{}/{name}", vendor_dirs[vi]);
        vi += 1;
        if base.join(format!("{cand}/Cargo.toml")).exists() {
            return Some(cand);
        }
    }
    let root_vendor = format!("vendor/{name}");
    if base.join(format!("{root_vendor}/Cargo.toml")).exists() {
        return Some(root_vendor);
    }
    if !dir.is_empty() {
        let local = format!("{dir}/vendor/{name}");
        if base.join(format!("{local}/Cargo.toml")).exists() {
            return Some(local);
        }
    }
    None
}

fn walk_project_deps(
    project: &zipio::Project,
    dir: &str,
    text: &str,
    seen: &mut std::collections::BTreeSet<String>,
    stack: &mut Vec<String>,
    vendor_dirs: &Vec<String>,
    depth: usize,
    acc: &mut ProbeAcc,
) -> Result<(), String> {
    if stack.iter().any(|d| d == dir) {
        return Err(format!("zyklische pfad-abhängigkeit bei '{dir}'"));
    }
    if depth > 32 {
        return Err(format!(
            "pfad-abhängigkeit zu tief (limit 32) bei '{dir}'"
        ));
    }
    if !seen.insert(dir.to_string()) {
        return Ok(());
    }
    stack.push(dir.to_string());
    for (name, path, target, package) in dep_list(text) {
        if !backend_wasmrustwasm::target_active(&target) {
            continue;
        }
        let lookup: &str = if package.is_empty() {
            &name
        } else {
            &package
        };
        let dep_dir = match path {
            Some(rel) => Some(join_rel(dir, &rel)),
            None => vendor_dir_zip(project, dir, lookup, vendor_dirs),
        };
        match dep_dir {
            Some(dd) => {
                if path_is_escape(&dd) {
                    return Err(format!(
                        "pfad-abhängigkeit ausserhalb des projektroots: '{dd}'"
                    ));
                }
                if stack.iter().any(|d| d == &dd) {
                    return Err(format!("zyklische pfad-abhängigkeit bei '{dd}'"));
                }
                if seen.contains(&dd) {
                    continue;
                }
                let manifest = format!("{dd}/Cargo.toml");
                let mtext = match project.get(&manifest) {
                    Some(b) => String::from_utf8_lossy(b).to_string(),
                    None => {
                        acc.unresolved.push(name);
                        continue;
                    }
                };
                let bs = project.contains_key(&format!("{dd}/build.rs"));
                let mv = probe_cargo(&mtext, &manifest, bs, false)?;
                if let Some(actual) = mv.get("name").and_then(|n| n.as_str()) {
                    if !actual.is_empty() && actual != lookup {
                        return Err(format!(
                            "abhängigkeit '{name}': package.name '{actual}' passt nicht zu '{lookup}' (package = \"{actual}\" angeben)"
                        ));
                    }
                }
                acc.fold(&mv, &dd);
                walk_project_deps(project, &dd, &mtext, seen, stack, vendor_dirs, depth + 1, acc)?;
            }
            None => {
                acc.unresolved.push(name);
            }
        }
    }
    for m in workspace_members(text) {
        let mdir = join_rel(dir, &m);
        if path_is_escape(&mdir) {
            return Err(format!(
                "workspace-member ausserhalb des projektroots: '{mdir}'"
            ));
        }
        let mmanifest = format!("{mdir}/Cargo.toml");
        if let Some(b) = project.get(&mmanifest) {
            let mtext = String::from_utf8_lossy(b).to_string();
            walk_project_deps(project, &mdir, &mtext, seen, stack, vendor_dirs, depth + 1, acc)?;
        }
    }
    stack.pop();
    Ok(())
}

fn walk_disk_deps(
    base: &std::path::Path,
    dir: &str,
    text: &str,
    seen: &mut std::collections::BTreeSet<String>,
    stack: &mut Vec<String>,
    vendor_dirs: &Vec<String>,
    depth: usize,
    acc: &mut ProbeAcc,
) -> Result<(), String> {
    if stack.iter().any(|d| d == dir) {
        return Err(format!("zyklische pfad-abhängigkeit bei '{dir}'"));
    }
    if depth > 32 {
        return Err(format!(
            "pfad-abhängigkeit zu tief (limit 32) bei '{dir}'"
        ));
    }
    if !seen.insert(dir.to_string()) {
        return Ok(());
    }
    stack.push(dir.to_string());
    for (name, path, target, package) in dep_list(text) {
        if !backend_wasmrustwasm::target_active(&target) {
            continue;
        }
        let lookup: &str = if package.is_empty() {
            &name
        } else {
            &package
        };
        let dep_dir = match path {
            Some(rel) => Some(join_rel(dir, &rel)),
            None => vendor_dir_disk(base, dir, lookup, vendor_dirs),
        };
        match dep_dir {
            Some(dd) => {
                if path_is_escape(&dd) {
                    return Err(format!(
                        "pfad-abhängigkeit ausserhalb des projektroots: '{dd}'"
                    ));
                }
                if stack.iter().any(|d| d == &dd) {
                    return Err(format!("zyklische pfad-abhängigkeit bei '{dd}'"));
                }
                if seen.contains(&dd) {
                    continue;
                }
                let manifest = base.join(format!("{dd}/Cargo.toml"));
                let mtext = match std::fs::read_to_string(&manifest) {
                    Ok(t) => t,
                    Err(_) => {
                        acc.unresolved.push(name);
                        continue;
                    }
                };
                let bs = base.join(format!("{dd}/build.rs")).exists();
                let mv = probe_cargo(
                    &mtext,
                    &manifest.to_string_lossy(),
                    bs,
                    base.join(format!("{dd}/Cargo.lock")).exists(),
                )?;
                if let Some(actual) = mv.get("name").and_then(|n| n.as_str()) {
                    if !actual.is_empty() && actual != lookup {
                        return Err(format!(
                            "abhängigkeit '{name}': package.name '{actual}' passt nicht zu '{lookup}' (package = \"{actual}\" angeben)"
                        ));
                    }
                }
                acc.fold(&mv, &dd);
                walk_disk_deps(base, &dd, &mtext, seen, stack, vendor_dirs, depth + 1, acc)?;
            }
            None => {
                acc.unresolved.push(name);
            }
        }
    }
    for m in workspace_members(text) {
        let mdir = join_rel(dir, &m);
        if path_is_escape(&mdir) {
            return Err(format!(
                "workspace-member ausserhalb des projektroots: '{mdir}'"
            ));
        }
        let mmanifest = base.join(format!("{mdir}/Cargo.toml"));
        if let Ok(mtext) = std::fs::read_to_string(&mmanifest) {
            walk_disk_deps(base, &mdir, &mtext, seen, stack, vendor_dirs, depth + 1, acc)?;
        }
    }
    stack.pop();
    Ok(())
}

fn run_probe(args: &[String]) -> Result<(), String> {
    let input = args.first().ok_or_else(usage)?;
    let v = probe_input(input)?;
    println!(
        "{}",
        serde_json::to_string_pretty(&v).map_err(|e| format!("json: {e}"))?
    );
    Ok(())
}

pub(crate) fn gate_project(project: &zipio::Project, allow: bool) -> Result<Vec<String>, String> {
    let probe = probe_project(project)?;
    let tier = probe
        .get("tier")
        .and_then(|t| t.as_str())
        .unwrap_or("T4")
        .to_string();
    let reason = probe
        .get("reason")
        .and_then(|r| r.as_str())
        .unwrap_or("")
        .to_string();
    let mut warnings: Vec<String> = Vec::new();
    let mut unresolved: Vec<String> = Vec::new();
    if let Some(us) = probe.get("unresolvedDependencies").and_then(|u| u.as_array()) {
        for u in us {
            if let Some(n) = u.as_str() {
                unresolved.push(n.to_string());
            }
        }
    }
    if project.contains_key("src/lib.rs") && project.contains_key("src/main.rs") {
        warnings.push(String::from(
            "src/main.rs wird ignoriert (nur src/lib.rs wird kompiliert)",
        ));
    }
    if tier == "T4" {
        let msg = format!(
            "projekt ist T4 und nicht im 1.0-vertrag ({reason}) -- --allow-unsupported zum erzwingen, siehe docs/subset.md (T4)"
        );
        if !allow {
            return Err(msg);
        }
        warnings.push(msg);
    }
    if !unresolved.is_empty() {
        let msg = format!(
            "dependencies nicht aufgeloest (registry-deps ohne path/vendor): {} -- vendor/<name> anlegen oder --allow-unsupported",
            unresolved.join(", ")
        );
        if !allow {
            return Err(msg);
        }
        warnings.push(msg);
    }
    Ok(warnings)
}

fn e001_diag(msg: String) -> Diag {
    Diag {
        code: String::from("E001"),
        phase: String::from("projekt"),
        msg,
        line: 0,
        col: 0,
        len: 0,
    }
}

fn run_check(args: &[String]) -> Result<(), String> {
    let mut input: Option<String> = None;
    let mut json = false;
    let mut allow = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json = true,
            "--allow-unsupported" => allow = true,
            a if a.starts_with('-') => return Err(format!("unbekannte option: {a}")),
            a if input.is_none() => input = Some(a.to_string()),
            _ => return Err(usage()),
        }
    }
    let input = input.ok_or_else(usage)?;
    let src = if input.ends_with(".rs") {
        match project_source(&input) {
            Ok(s) => s,
            Err(d) => {
                if json {
                    println!("{{\"ok\":false,\"diagnostics\":[{}]}}", d.json());
                    return Err(String::new());
                }
                return Err(d.human());
            }
        }
    } else {
        let project = read_input_project(&input).map_err(|msg| {
            let d = e001_diag(msg);
            if json {
                println!("{{\"ok\":false,\"diagnostics\":[{}]}}", d.json());
            }
            d.human()
        })?;
        match gate_project(&project, allow) {
            Ok(ws) => {
                for w in ws.iter() {
                    eprintln!("warn: {w}");
                }
            }
            Err(msg) => {
                if json {
                    println!(
                        "{{\"ok\":false,\"diagnostics\":[{}]}}",
                        e001_diag(msg).json()
                    );
                    return Err(String::new());
                }
                return Err(msg);
            }
        }
        backend_wasmrustwasm::project_source(&project).map_err(|e| {
            let d = e001_diag(format!("{e}"));
            if json {
                println!("{{\"ok\":false,\"diagnostics\":[{}]}}", d.json());
            }
            d.human()
        })?
    };
    match compile_source(&src) {
        Ok(bytes) => {
            if json {
                println!("{{\"ok\":true,\"wasm_bytes\":{bytes}}}");
            } else {
                println!("ok: kompiliert ({bytes} bytes)");
            }
            Ok(())
        }
        Err(d) => {
            if json {
                println!("{{\"ok\":false,\"diagnostics\":[{}]}}", d.json());
                Err(String::new())
            } else {
                Err(d.human())
            }
        }
    }
}

fn ir_ids_expr(ea: &[compiler::ir::IrExpr], sa_len: usize) -> bool {
    use compiler::ir::IrExprKind;
    for e in ea {
        match &e.kind {
            IrExprKind::Unary { expr, .. } | IrExprKind::Cast { expr } | IrExprKind::Bits { expr, .. } => {
                if *expr as usize >= ea.len() {
                    return false;
                }
            }
            IrExprKind::Bin { lhs, rhs, .. } => {
                if *lhs as usize >= ea.len() || *rhs as usize >= ea.len() {
                    return false;
                }
            }
            IrExprKind::Call { args, .. } => {
                for a in args {
                    if *a as usize >= ea.len() {
                        return false;
                    }
                }
            }
            IrExprKind::Load { idx, .. }
            | IrExprKind::LoadAt { idx, .. }
            | IrExprKind::LoadByte { idx, .. } => {
                if *idx as usize >= ea.len() {
                    return false;
                }
            }
            IrExprKind::If { cond, then_block, then_val, then_has, else_block, else_val, else_has } => {
                if *cond as usize >= ea.len() || (*then_has && *then_val as usize >= ea.len())
                    || (*else_has && *else_val as usize >= ea.len())
                {
                    return false;
                }
                for b in then_block.iter().chain(else_block.iter()) {
                    if *b as usize >= sa_len {
                        return false;
                    }
                }
            }
            _ => {}
        }
    }
    true
}

fn ir_ids_stmt(sa: &[compiler::ir::IrStmt], ea_len: usize) -> bool {
    use compiler::ir::IrStmt;
    fn ids_ok(ids: &[u32], len: usize) -> bool {
        ids.iter().all(|i| (*i as usize) < len)
    }
    for s in sa {
        match s {
            IrStmt::Let { init, init_has, .. } => {
                if *init_has && *init as usize >= ea_len {
                    return false;
                }
            }
            IrStmt::Assign { value, .. } => {
                if *value as usize >= ea_len {
                    return false;
                }
            }
            IrStmt::Return { value, has } => {
                if *has && *value as usize >= ea_len {
                    return false;
                }
            }
            IrStmt::While { cond, body } => {
                if *cond as usize >= ea_len || !ids_ok(body, sa.len()) {
                    return false;
                }
            }
            IrStmt::Loop { body } => {
                if !ids_ok(body, sa.len()) {
                    return false;
                }
            }
            IrStmt::Drop(e) | IrStmt::Void(e) => {
                if *e as usize >= ea_len {
                    return false;
                }
            }
            IrStmt::InitGroup { values, .. } | IrStmt::AssignGroup { values, .. } => {
                if !ids_ok(values, ea_len) {
                    return false;
                }
            }
            IrStmt::AssignField { value, .. } => {
                if *value as usize >= ea_len {
                    return false;
                }
            }
            IrStmt::SetEnum { payloads, .. } => {
                for (_, e) in payloads {
                    if *e as usize >= ea_len {
                        return false;
                    }
                }
            }
            IrStmt::StoreIndex { idx, value, .. } => {
                if *idx as usize >= ea_len || *value as usize >= ea_len {
                    return false;
                }
            }
            IrStmt::VecPush { value, .. } => {
                if *value as usize >= ea_len {
                    return false;
                }
            }
            IrStmt::VecPushStr { ptr, len, .. } => {
                if *ptr as usize >= ea_len || *len as usize >= ea_len {
                    return false;
                }
            }
            IrStmt::VecPushComp { elems, .. } => {
                for (_, _, e) in elems {
                    if *e as usize >= ea_len {
                        return false;
                    }
                }
            }
            IrStmt::StoreIndexComp { idx, elems, .. } => {
                if *idx as usize >= ea_len {
                    return false;
                }
                for (_, _, e) in elems {
                    if *e as usize >= ea_len {
                        return false;
                    }
                }
            }
            IrStmt::MemCopy { dst, src, len } => {
                if *dst as usize >= ea_len || *src as usize >= ea_len || *len as usize >= ea_len {
                    return false;
                }
            }
            IrStmt::StrPushChar { ch, .. } => {
                if *ch as usize >= ea_len {
                    return false;
                }
            }
            IrStmt::StoreByte { addr, value } | IrStmt::StoreAt { addr, value } => {
                if *addr as usize >= ea_len || *value as usize >= ea_len {
                    return false;
                }
            }
            IrStmt::StoreAtTy { addr, value, .. } => {
                if *addr as usize >= ea_len || *value as usize >= ea_len {
                    return false;
                }
            }
            IrStmt::MatchEnum { arms, wild_body, wild_has, .. } => {
                for a in arms {
                    if a.guard_has && a.guard as usize >= ea_len {
                        return false;
                    }
                    if !ids_ok(&a.pre, sa.len()) || !ids_ok(&a.body, sa.len()) {
                        return false;
                    }
                }
                if *wild_has && !ids_ok(wild_body, sa.len()) {
                    return false;
                }
            }
            IrStmt::CallStore { args, .. } => {
                if !ids_ok(args, ea_len) {
                    return false;
                }
            }
            IrStmt::MultiReturn(vals) => {
                if !ids_ok(vals, ea_len) {
                    return false;
                }
            }
            _ => {}
        }
    }
    true
}

fn run_ir_check(args: &[String]) -> Result<(), String> {
    let input = args.first().ok_or_else(usage)?;
    let src = project_source(input).map_err(|d| d.human())?;
    let prog = compiler::prepare(&src)
        .map_err(|e| format!("parse: {} (zeile {}, spalte {})", e.msg, e.line, e.col))?;
    let checked = compiler::typecheck::check(prog).map_err(|e| format!("typecheck: {}", e.msg))?;
    let mut exprs: usize = 0;
    let mut stmts: usize = 0;
    for f in checked.funcs.iter() {
        let mut ea = Vec::new();
        let mut sa = Vec::new();
        compiler::ir::lower_block(&f.body, &mut ea, &mut sa);
        if !ir_ids_expr(&ea, sa.len()) {
            return Err(format!("ir: {}: IrExpr-ID außerhalb der Arena", f.name));
        }
        if !ir_ids_stmt(&sa, ea.len()) {
            return Err(format!("ir: {}: IrStmt-ID außerhalb der Arena", f.name));
        }
        exprs += ea.len();
        stmts += sa.len();
    }
    println!(
        "ok: {} funktionen, {} ir-exprs, {} ir-stmts",
        checked.funcs.len(),
        exprs,
        stmts
    );
    Ok(())
}

fn run_ir_emit(args: &[String]) -> Result<(), String> {
    let mut input: Option<String> = None;
    let mut output: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-o" | "--output" => {
                output = args.get(i + 1).map(|s| s.to_string());
                i += 2;
            }
            arg if arg.starts_with('-') => return Err(format!("unbekannte option: {arg}")),
            _ if input.is_none() => {
                input = Some(args[i].clone());
                i += 1;
            }
            _ => return Err(usage()),
        }
    }
    let input = input.ok_or_else(usage)?;
    let output = output.unwrap_or_else(|| String::from("out-ir.wasm"));
    let src = project_source(&input).map_err(|d| d.human())?;
    let prog = compiler::prepare(&src).map_err(|e| {
        format!("parse: {} (zeile {}, spalte {})", e.msg, e.line, e.col)
    })?;
    let mut irs: Vec<compiler::ir::IrFn> = Vec::new();
    let checked = compiler::typecheck::check_with_ir(prog, &mut irs)
        .map_err(|e| format!("typecheck: {}", e.msg))?;
    let wasm = compiler::irmit::emit_ir(&checked, &irs)
        .map_err(|e| format!("ir-emit: {e}"))?;
    std::fs::write(&output, &wasm).map_err(|e| format!("{output} schreiben: {e}"))?;
    println!("ok: IR-WASM ({} bytes) -> {output}", wasm.len());
    Ok(())
}

fn run_emit_c(args: &[String]) -> Result<(), String> {
    let mut input: Option<String> = None;
    let mut output: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-o" | "--output" => {
                output = args.get(i + 1).map(|s| s.to_string());
                i += 2;
            }
            arg if arg.starts_with('-') => return Err(format!("unbekannte option: {arg}")),
            _ if input.is_none() => {
                input = Some(args[i].clone());
                i += 1;
            }
            _ => return Err(usage()),
        }
    }
    let input = input.ok_or_else(usage)?;
    let output = output.unwrap_or_else(|| default_c_output(&input));
    let src = project_source(&input).map_err(|d| d.human())?;
    let prog = compiler::prepare(&src).map_err(|e| {
        format!("parse: {} (zeile {}, spalte {})", e.msg, e.line, e.col)
    })?;
    let checked =
        compiler::typecheck::check(prog).map_err(|e| format!("typecheck: {}", e.msg))?;
    let c = backend_c::emit_c(&checked).map_err(|e| format!("c-backend: {e}"))?;
    std::fs::write(&output, c).map_err(|e| format!("{output} schreiben: {e}"))?;
    println!("ok: C-Quelltext -> {output}");
    Ok(())
}

fn http_write(
    stream: &mut TcpStream,
    status: &str,
    content_type: &str,
    body: &[u8],
) {
    let head = format!(
        "HTTP/1.1 {status}\r\ncontent-type: {content_type}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body);
}

fn serve_build(body: &[u8]) -> Result<Vec<u8>, String> {
    let project =
        zipio::read_project(Cursor::new(body)).map_err(|e| format!("zip: {e}"))?;
    let opts = build_options(&project, &Overrides::default())?;
    let result = backend_wasmrustwasm::CompilerBackend::new()
        .build(&project, &opts)
        .map_err(|e| format!("build: {e}"))?;
    let files = output_files(&opts, result);
    let mut out = Vec::new();
    zipio::write_zip_store(&files, Cursor::new(&mut out))
        .map_err(|e| format!("zip schreiben: {e}"))?;
    Ok(out)
}

fn serve_conn(mut stream: TcpStream) {
    let mut reader = match stream.try_clone() {
        Ok(r) => std::io::BufReader::new(r),
        Err(_) => return,
    };
    let mut request = String::new();
    if reader.read_line(&mut request).is_err() {
        return;
    }
    let mut parts = request.split_whitespace();
    let method = parts.next().unwrap_or("");
    let path = parts.next().unwrap_or("");
    let mut content_length: usize = 0;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).is_err() {
            return;
        }
        if line == "\r\n" || line == "\n" || line.is_empty() {
            break;
        }
        let lower = line.to_ascii_lowercase();
        if let Some(v) = lower.strip_prefix("content-length:") {
            content_length = v.trim().parse::<usize>().unwrap_or(0);
        }
    }
    if method == "GET" && (path == "/health" || path == "/") {
        let body = br#"{"ok":true,"service":"wasmrustwasm-serve"}"#;
        http_write(&mut stream, "200 OK", "application/json", body);
        return;
    }
    if method == "POST" && path == "/probe" {
        let mut body = vec![0u8; content_length];
        if reader.read_exact(&mut body).is_err() {
            http_write(&mut stream, "400 Bad Request", "application/json", b"{\"error\":\"body\"}");
            return;
        }
        let resp = (|| -> Result<String, String> {
            let project = zipio::read_project(Cursor::new(&body))
                .map_err(|e| format!("zip: {e}"))?;
            let text = project
                .get("Cargo.toml")
                .map(|b| String::from_utf8_lossy(b).to_string())
                .ok_or_else(|| String::from("Cargo.toml fehlt"))?;
            let v = probe_cargo(
                &text,
                "serve",
                project.contains_key("build.rs"),
                project.contains_key("Cargo.lock"),
            )?;
            serde_json::to_string(&v).map_err(|e| format!("json: {e}"))
        })();
        match resp {
            Ok(text) => http_write(&mut stream, "200 OK", "application/json", text.as_bytes()),
            Err(e) => {
                let text = format!("{{\"error\":{}}}", json_str(&e));
                http_write(&mut stream, "400 Bad Request", "application/json", text.as_bytes());
            }
        }
        return;
    }
    if method == "POST" && path.starts_with("/build") {
        let mut body = vec![0u8; content_length];
        if reader.read_exact(&mut body).is_err() {
            http_write(&mut stream, "400 Bad Request", "application/json", b"{\"error\":\"body\"}");
            return;
        }
        match serve_build(&body) {
            Ok(zip) => http_write(&mut stream, "200 OK", "application/zip", &zip),
            Err(e) => {
                let text = format!("{{\"error\":{}}}", json_str(&e));
                http_write(&mut stream, "400 Bad Request", "application/json", text.as_bytes());
            }
        }
        return;
    }
    http_write(
        &mut stream,
        "404 Not Found",
        "application/json",
        b"{\"error\":\"nicht gefunden\"}",
    );
}

fn run_serve(args: &[String]) -> Result<(), String> {
    let mut host = String::from("127.0.0.1");
    let mut port: u16 = 8787;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--host" => {
                host = args.get(i + 1).ok_or("--host braucht wert")?.to_string();
                i += 2;
            }
            "--port" => {
                port = args
                    .get(i + 1)
                    .ok_or("--port braucht wert")?
                    .parse()
                    .map_err(|_| "--port: zahl erwartet".to_string())?;
                i += 2;
            }
            arg => return Err(format!("unbekannte option: {arg}")),
        }
    }
    let listener = TcpListener::bind((host.as_str(), port))
        .map_err(|e| format!("{host}:{port} binden: {e}"))?;
    println!("wasmrustwasm serve: http://{host}:{port}");
    for stream in listener.incoming() {
        match stream {
            Ok(s) => serve_conn(s),
            Err(e) => eprintln!("verbindung: {e}"),
        }
    }
    Ok(())
}

fn run_daemon() -> Result<(), String> {
    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout();
    for line in stdin.lock().lines() {
        let line = line.map_err(|e| format!("stdin: {e}"))?;
        if line.trim().is_empty() {
            continue;
        }
        let resp = handle_rpc(&line);
        writeln!(stdout, "{resp}").map_err(|e| format!("stdout: {e}"))?;
        stdout.flush().map_err(|e| format!("stdout: {e}"))?;
    }
    Ok(())
}

fn handle_rpc(line: &str) -> String {
    let value: serde_json::Value = match serde_json::from_str(line) {
        Ok(v) => v,
        Err(e) => {
            return format!(
                "{{\"id\":null,\"ok\":false,\"error\":{}}}",
                json_str(&format!("ungültiges json: {e}"))
            );
        }
    };
    let id = value.get("id").cloned().unwrap_or(serde_json::Value::Null);
    let id_text = id.to_string();
    let method = value.get("method").and_then(|m| m.as_str()).unwrap_or("");
    let params = value.get("params").cloned().unwrap_or(serde_json::Value::Null);
    let path = params.get("path").and_then(|p| p.as_str()).unwrap_or("");
    match method {
        "ping" => format!("{{\"id\":{id_text},\"ok\":true,\"result\":\"pong\"}}"),
        "check" => {
            if path.is_empty() {
                return format!(
                    "{{\"id\":{id_text},\"ok\":false,\"error\":\"params.path fehlt\"}}"
                );
            }
            match project_source(path) {
                Ok(src) => match compile_source(&src) {
                    Ok(bytes) => {
                        format!("{{\"id\":{id_text},\"ok\":true,\"wasm_bytes\":{bytes}}}")
                    }
                    Err(d) => format!(
                        "{{\"id\":{id_text},\"ok\":false,\"diagnostics\":[{}]}}",
                        d.json()
                    ),
                },
                Err(d) => format!(
                    "{{\"id\":{id_text},\"ok\":false,\"diagnostics\":[{}]}}",
                    d.json()
                ),
            }
        }
        "probe" => {
            if path.is_empty() {
                return format!(
                    "{{\"id\":{id_text},\"ok\":false,\"error\":\"params.path fehlt\"}}"
                );
            }
            match probe_input(path) {
                Ok(v) => format!(
                    "{{\"id\":{id_text},\"ok\":true,\"result\":{}}}",
                    v.to_string()
                ),
                Err(e) => format!(
                    "{{\"id\":{id_text},\"ok\":false,\"error\":{}}}",
                    json_str(&e)
                ),
            }
        }
        "native" => {
            let out = params.get("out").and_then(|p| p.as_str()).unwrap_or("");
            if path.is_empty() || out.is_empty() {
                return format!(
                    "{{\"id\":{id_text},\"ok\":false,\"error\":\"params.path und params.out nötig\"}}"
                );
            }
            let main = params
                .get("main")
                .and_then(|p| p.as_str())
                .map(|s| s.to_string());
            let app = params.get("app").and_then(|p| p.as_bool()).unwrap_or(false);
            let run = params
                .get("run")
                .and_then(|p| p.as_i64())
                .map(|v| v as i32);
            let target = params
                .get("target")
                .and_then(|p| p.as_str())
                .unwrap_or("")
                .to_string();
            let link = params.get("link").and_then(|p| p.as_bool()).unwrap_or(false);
            let shared = params.get("shared").and_then(|p| p.as_bool()).unwrap_or(false);
            let opts = native::NativeOpts {
                out_dir: out.to_string(),
                binary: main,
                run_arg: run,
                app,
                cc: String::from("clang"),
                target,
                link,
                shared,
            };
            match native::build_core(path, &opts) {
                Ok(sum) => format!(
                    "{{\"id\":{id_text},\"ok\":true,\"result\":{}}}",
                    json_str(&sum)
                ),
                Err(e) => format!(
                    "{{\"id\":{id_text},\"ok\":false,\"error\":{}}}",
                    json_str(&e)
                ),
            }
        }
        "build" => {
            let out = params.get("out").and_then(|p| p.as_str()).unwrap_or("");
            if path.is_empty() || out.is_empty() {
                return format!(
                    "{{\"id\":{id_text},\"ok\":false,\"error\":\"params.path und params.out nötig\"}}"
                );
            }
            match build_path(path, out) {
                Ok(files) => format!(
                    "{{\"id\":{id_text},\"ok\":true,\"out\":{},\"files\":{files}}}",
                    json_str(out)
                ),
                Err(e) => format!(
                    "{{\"id\":{id_text},\"ok\":false,\"error\":{}}}",
                    json_str(&e)
                ),
            }
        }
        other => format!(
            "{{\"id\":{id_text},\"ok\":false,\"error\":{}}}",
            json_str(&format!("unbekannte methode: '{other}'"))
        ),
    }
}

fn build_path(input: &str, output: &str) -> Result<usize, String> {
    let project = read_input_project(input)?;
    let opts = build_options(&project, &Overrides::default())?;
    let result = backend_wasmrustwasm::CompilerBackend::new()
        .build(&project, &opts)
        .map_err(|e| format!("build: {e}"))?;
    let files = output_files(&opts, result);
    let mut buf = Vec::new();
    zipio::write_zip_store(&files, Cursor::new(&mut buf))
        .map_err(|e| format!("out zip schreiben: {e}"))?;
    std::fs::write(output, buf).map_err(|e| format!("{output} schreiben: {e}"))?;
    Ok(files.len())
}

pub(crate) fn json_str(s: &str) -> String {
    let mut out = String::from("\"");
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

struct GlueModeArg(GlueMode);

impl std::str::FromStr for GlueModeArg {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "bindgen" | "wasm-bindgen" | "wasm_bindgen" => Ok(GlueModeArg(GlueMode::Bindgen)),
            "minimal" => Ok(GlueModeArg(GlueMode::Minimal)),
            _ => Err(()),
        }
    }
}

fn default_output(input: &str) -> String {
    let path = std::path::Path::new(input);
    match path.file_stem() {
        Some(stem) => format!("{}-wasm.zip", stem.to_string_lossy()),
        None => "out.zip".to_string(),
    }
}

fn default_c_output(input: &str) -> String {
    let path = std::path::Path::new(input);
    match path.file_stem() {
        Some(stem) => format!("{}.c", stem.to_string_lossy()),
        None => "out.c".to_string(),
    }
}
