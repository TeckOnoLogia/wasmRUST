use std::path::{Path, PathBuf};

use backend::Overrides;

use crate::{build_options, read_input_project};

pub(crate) struct NativeOpts {
    pub out_dir: String,
    pub binary: Option<String>,
    pub run_arg: Option<i32>,
    pub app: bool,
    pub cc: String,
    pub target: String,
    pub link: bool,
    pub shared: bool,
}

struct NativeArtifact {
    kind: &'static str,
    path: PathBuf,
}

pub(crate) fn default_native_dir(input: &str) -> String {
    let path = Path::new(input);
    match path.file_stem() {
        Some(stem) => format!("{}-native", stem.to_string_lossy()),
        None => String::from("native-out"),
    }
}

pub(crate) fn run_build_native(args: &[String]) -> Result<(), String> {
    let mut input: Option<String> = None;
    let mut out_dir: Option<String> = None;
    let mut binary_export: Option<String> = None;
    let mut run_arg: Option<i32> = None;
    let mut app = false;
    let mut cc = String::from("clang");
    let mut target = String::new();
    let mut link = false;
    let mut shared = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-o" | "--output" => {
                out_dir = args.get(i + 1).map(|s| s.to_string());
                i += 2;
            }
            "--target" => {
                target = args.get(i + 1).ok_or("--target braucht wert")?.to_string();
                i += 2;
            }
            "--binary" => {
                binary_export = args.get(i + 1).map(|s| s.to_string());
                i += 2;
            }
            "--run" => {
                let v = args.get(i + 1).ok_or("--run braucht wert")?;
                run_arg = Some(v.parse::<i32>().map_err(|_| format!("--run wert: {v}"))?);
                i += 2;
            }
            "--app" => {
                app = true;
                i += 1;
            }
            "--link" => {
                link = true;
                i += 1;
            }
            "--shared" => {
                shared = true;
                i += 1;
            }
            "--cc" => {
                cc = args.get(i + 1).ok_or("--cc braucht wert")?.to_string();
                i += 2;
            }
            arg if arg.starts_with('-') => return Err(format!("unbekannte option: {arg}")),
            _ if input.is_none() => {
                input = Some(args[i].clone());
                i += 1;
            }
            _ => return Err(crate::usage()),
        }
    }
    let input = input.ok_or_else(crate::usage)?;
    let out_dir = out_dir.unwrap_or_else(|| default_native_dir(&input));
    if run_arg.is_some() && binary_export.is_none() {
        binary_export = Some(String::from("run"));
    }
    let opts = NativeOpts {
        out_dir,
        binary: binary_export,
        run_arg,
        app,
        cc,
        target,
        link,
        shared,
    };
    println!("{}", build_core(&input, &opts)?);
    Ok(())
}

fn tool(cmd: &str, args: &[String]) -> Result<(), String> {
    let mut child = std::process::Command::new(cmd);
    child.args(args);
    if std::env::var_os("SOURCE_DATE_EPOCH").is_none() {
        child.env("SOURCE_DATE_EPOCH", "0");
    }
    let out = child
        .output()
        .map_err(|e| format!("{cmd} starten: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "{cmd} fehlgeschlagen ({}): {}",
            out.status,
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    Ok(())
}

fn tool_ar(cmd: &str, args: &[String]) -> Result<(), String> {
    let out = std::process::Command::new(cmd)
        .args(args)
        .env("ZERO_AR_DATE", "1")
        .env("SOURCE_DATE_EPOCH", "0")
        .output()
        .map_err(|e| format!("{cmd} starten: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "{cmd} fehlgeschlagen ({}): {}",
            out.status,
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    Ok(())
}

fn normalize_coff_timestamp(path: &Path) -> Result<(), String> {
    let mut data = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if data.len() >= 8 {
        let machine = u16::from_le_bytes([data[0], data[1]]);
        if matches!(machine, 0x8664 | 0xaa64 | 0x014c | 0x01c4 | 0x01c0) && data[4..8] != [0, 0, 0, 0]
        {
            data[4..8].fill(0);
            std::fs::write(path, &data).map_err(|e| format!("{}: {e}", path.display()))?;
        }
    }
    Ok(())
}

fn archive(stat_path: &Path, obj: &Path) -> Result<(), String> {
    let args: Vec<String> = vec![
        String::from("rcs"),
        stat_path.to_string_lossy().to_string(),
        obj.to_string_lossy().to_string(),
    ];
    if tool_ar("ar", &args).is_err() {
        tool_ar("llvm-ar", &args).map_err(|e| format!("statische bibliothek: {e}"))?;
    }
    Ok(())
}

fn zig_available() -> bool {
    matches!(
        std::process::Command::new("zig").arg("version").output(),
        Ok(o) if o.status.success()
    )
}

fn host_triple() -> &'static str {
    if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        "aarch64-apple-darwin"
    } else if cfg!(all(target_os = "macos", target_arch = "x86_64")) {
        "x86_64-apple-darwin"
    } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        "x86_64-unknown-linux-gnu"
    } else if cfg!(all(target_os = "linux", target_arch = "aarch64")) {
        "aarch64-unknown-linux-gnu"
    } else if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
        "x86_64-pc-windows-msvc"
    } else if cfg!(all(target_os = "windows", target_arch = "aarch64")) {
        "aarch64-pc-windows-msvc"
    } else {
        "unknown-host"
    }
}

fn safe_name(s: &str) -> String {
    s.chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' || ch == '.' {
                ch
            } else {
                '_'
            }
        })
        .collect()
}

fn safe_ident(s: &str) -> String {
    s.chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '_' {
                ch
            } else {
                '_'
            }
        })
        .collect()
}

fn info_plist(name: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
<plist version=\"1.0\">\n<dict>\n\
  <key>CFBundleName</key><string>{name}</string>\n\
  <key>CFBundleIdentifier</key><string>com.example.{name}</string>\n\
  <key>CFBundleExecutable</key><string>{name}</string>\n\
  <key>CFBundlePackageType</key><string>APPL</string>\n\
  <key>CFBundleVersion</key><string>0.1.0</string>\n\
  <key>CFBundleShortVersionString</key><string>0.1.0</string>\n\
  <key>NSHighResolutionCapable</key><true/>\n\
</dict>\n</plist>\n"
    )
}

fn main_stub(export: &str) -> String {
    format!(
        "#include <stdint.h>\n#include <stdio.h>\n#include <stdlib.h>\n\
extern int32_t {export}(int32_t);\n\
int main(int argc, char **argv) {{\n\
    int32_t n = argc > 1 ? (int32_t)atoi(argv[1]) : 0;\n\
    printf(\"%d\\n\", {export}(n));\n    return 0;\n}}\n"
    )
}

fn add_artifact(
    arts: &mut Vec<NativeArtifact>,
    kind: &'static str,
    path: &Path,
) -> Result<(), String> {
    if !path.exists() {
        return Err(format!("artefakt fehlt: {}", path.display()));
    }
    arts.push(NativeArtifact {
        kind,
        path: path.to_path_buf(),
    });
    Ok(())
}

fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut msg: Vec<u8> = Vec::with_capacity(data.len() + 72);
    msg.extend_from_slice(data);
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in msg.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[4 * i],
                chunk[4 * i + 1],
                chunk[4 * i + 2],
                chunk[4 * i + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let mut a = h[0];
        let mut b = h[1];
        let mut c = h[2];
        let mut d = h[3];
        let mut e = h[4];
        let mut f = h[5];
        let mut g = h[6];
        let mut hh = h[7];
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }
    let mut out = String::with_capacity(64);
    for v in h.iter() {
        out.push_str(&format!("{v:08x}"));
    }
    out
}

fn write_manifest(
    out_dir: &Path,
    name: &str,
    target: &str,
    arts: &[NativeArtifact],
    skips: &[(&str, String)],
    app: Option<&Path>,
) -> Result<String, String> {
    let mut items: Vec<serde_json::Value> = Vec::new();
    let mut total: u64 = 0;
    for a in arts.iter() {
        let data = std::fs::read(&a.path)
            .map_err(|e| format!("artefakt lesen ({}): {e}", a.path.display()))?;
        total += data.len() as u64;
        let rel = a
            .path
            .strip_prefix(out_dir)
            .unwrap_or(&a.path)
            .to_string_lossy()
            .to_string();
        items.push(serde_json::json!({
            "kind": a.kind,
            "path": rel,
            "bytes": data.len(),
            "sha256": sha256_hex(&data),
        }));
    }
    items.sort_by(|a, b| {
        a.get("path")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .cmp(b.get("path").and_then(|v| v.as_str()).unwrap_or(""))
    });
    let skip_items: Vec<serde_json::Value> = skips
        .iter()
        .map(|(kind, reason)| serde_json::json!({ "kind": kind, "reason": reason }))
        .collect();
    let mut manifest = serde_json::json!({
        "schema": 1,
        "kind": "native-package",
        "name": name,
        "target": target,
        "host": host_triple(),
        "artifacts": items,
        "skips": skip_items,
        "totals": {
            "artifacts": arts.len(),
            "bytes": total,
        },
        "deterministic": {
            "archive_zero_date": true,
            "source_date_epoch": "0 (default, env wird respektiert)",
            "coff_zero_timestamp": true,
            "macos_install_name": cfg!(target_os = "macos"),
            "linker_uuid": "content-hash (host linker default)",
        },
    });
    if let Some(a) = app {
        manifest["app"] = serde_json::Value::String(
            a.strip_prefix(out_dir)
                .unwrap_or(a)
                .to_string_lossy()
                .to_string(),
        );
    }
    let path = out_dir.join(format!("{name}.native.json"));
    std::fs::write(
        &path,
        serde_json::to_string_pretty(&manifest).map_err(|e| format!("manifest json: {e}"))? + "\n",
    )
    .map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(path.to_string_lossy().to_string())
}

pub(crate) fn build_core(input: &str, opts: &NativeOpts) -> Result<String, String> {
    let project = read_input_project(input)?;
    let name = build_options(&project, &Overrides::default())?.glue_name;
    let src = backend_wasmrustwasm::project_source(&project)
        .map_err(|e| format!("projekt: {e}"))?;
    let prog = compiler::prepare(&src).map_err(|e| {
        format!("parse: {} (zeile {}, spalte {})", e.msg, e.line, e.col)
    })?;
    let checked = compiler::typecheck::check(prog).map_err(|e| format!("typecheck: {}", e.msg))?;
    let export_names: Vec<String> = checked
        .funcs
        .iter()
        .filter(|f| f.export)
        .map(|f| safe_ident(&f.name))
        .collect();
    let c = backend_c::emit_c(&checked).map_err(|e| format!("c-backend: {e}"))?;
    std::fs::create_dir_all(&opts.out_dir).map_err(|e| format!("{}: {e}", opts.out_dir))?;
    let c_path = Path::new(&opts.out_dir).join(format!("{name}.c"));
    std::fs::write(&c_path, c).map_err(|e| format!("{}: {e}", c_path.display()))?;
    let mut arts: Vec<NativeArtifact> = Vec::new();
    let mut skips: Vec<(&str, String)> = Vec::new();
    add_artifact(&mut arts, "c", &c_path)?;

    if !opts.target.is_empty() {
        let safe = safe_name(&opts.target);
        let obj = Path::new(&opts.out_dir).join(format!("{name}_{safe}.o"));
        tool(
            &opts.cc,
            &[
                String::from("-target"),
                opts.target.clone(),
                String::from("-ffreestanding"),
                String::from("-DRT_FREESTANDING"),
                String::from("-std=c11"),
                String::from("-O2"),
                String::from("-c"),
                String::from("-o"),
                obj.to_string_lossy().to_string(),
                c_path.to_string_lossy().to_string(),
            ],
        )?;
        add_artifact(&mut arts, "object", &obj)?;
        if opts.target.contains("windows") {
            normalize_coff_timestamp(&obj)?;
        }
        let ar_ext: &str = if opts.target.contains("windows") { "lib" } else { "a" };
        let stat_path = Path::new(&opts.out_dir).join(format!("{name}_{safe}.{ar_ext}"));
        archive(&stat_path, &obj)?;
        add_artifact(&mut arts, "static", &stat_path)?;

        let mut shared_text = String::new();
        if opts.shared {
            if !zig_available() {
                skips.push((
                    "shared",
                    String::from("zig fehlt; cross-shared uebersprungen"),
                ));
                let manifest = write_manifest(
                    Path::new(&opts.out_dir),
                    &name,
                    &opts.target,
                    &arts,
                    &skips,
                    None,
                )?;
                return Err(format!(
                    "cross-shared: 'zig' nicht gefunden (skip) -- objekt/archiv/manifest bleiben: {manifest}"
                ));
            }
            let ext = if opts.target.contains("windows") {
                "dll"
            } else if opts.target.contains("darwin") {
                "dylib"
            } else {
                "so"
            };
            let lib = Path::new(&opts.out_dir).join(format!("{name}_{safe}.{ext}"));
            let mut args: Vec<String> = vec![
                String::from("cc"),
                String::from("-target"),
                opts.target.clone(),
                String::from("-std=c11"),
                String::from("-O2"),
                String::from("-shared"),
                String::from("-fPIC"),
                String::from("-o"),
                lib.to_string_lossy().to_string(),
                c_path.to_string_lossy().to_string(),
            ];
            if opts.target.contains("darwin") {
                args.insert(
                    5,
                    format!("-Wl,-install_name,@rpath/{name}_{safe}.{ext}"),
                );
            }
            if opts.target.contains("windows") {
                if opts.target.contains("gnu") {
                    args.push(String::from("-Wl,--export-all-symbols"));
                } else {
                    for e in export_names.iter() {
                        args.push(format!("-Wl,/EXPORT:{e}"));
                    }
                }
            }
            tool("zig", &args).map_err(|e| format!("cross-shared: {e}"))?;
            add_artifact(&mut arts, "shared", &lib)?;
            shared_text = format!(" shared={}", lib.display());
        }

        let mut bin_text = String::new();
        if opts.link {
            if !zig_available() {
                skips.push(("link", String::from("zig fehlt; cross-link uebersprungen")));
                let manifest = write_manifest(
                    Path::new(&opts.out_dir),
                    &name,
                    &opts.target,
                    &arts,
                    &skips,
                    None,
                )?;
                return Err(format!(
                    "cross-link: 'zig' nicht gefunden (skip) -- objekt/archiv/manifest bleiben: {manifest}"
                ));
            }
            let export = match &opts.binary {
                Some(e) => e.clone(),
                None => String::from("run"),
            };
            let safe_fn = safe_ident(&export);
            let stub = Path::new(&opts.out_dir).join(format!("{name}_main.c"));
            std::fs::write(&stub, main_stub(&safe_fn))
                .map_err(|e| format!("{}: {e}", stub.display()))?;
            add_artifact(&mut arts, "stub", &stub)?;
            let ext = if opts.target.contains("windows") {
                ".exe"
            } else {
                ""
            };
            let bin = Path::new(&opts.out_dir).join(format!("{name}{ext}"));
            let args: Vec<String> = vec![
                String::from("cc"),
                String::from("-target"),
                opts.target.clone(),
                String::from("-std=c11"),
                String::from("-O2"),
                String::from("-o"),
                bin.to_string_lossy().to_string(),
                c_path.to_string_lossy().to_string(),
                stub.to_string_lossy().to_string(),
            ];
            tool("zig", &args).map_err(|e| format!("cross-link: {e}"))?;
            add_artifact(&mut arts, "binary", &bin)?;
            bin_text = format!(" bin={}", bin.display());
        }
        let manifest = write_manifest(
            Path::new(&opts.out_dir),
            &name,
            &opts.target,
            &arts,
            &skips,
            None,
        )?;
        return Ok(format!(
            "ok: c={} obj={} static={}{}{} target={} manifest={}",
            c_path.display(),
            obj.display(),
            stat_path.display(),
            shared_text,
            bin_text,
            opts.target,
            manifest
        ));
    }

    let ext = if cfg!(target_os = "macos") {
        "dylib"
    } else if cfg!(target_os = "windows") {
        "dll"
    } else {
        "so"
    };
    let lib_path = Path::new(&opts.out_dir).join(format!("lib{name}.{ext}"));
    let mut lib_args: Vec<String> = vec![
        String::from("-std=c11"),
        String::from("-O2"),
        String::from("-shared"),
        String::from("-fPIC"),
        String::from("-o"),
        lib_path.to_string_lossy().to_string(),
        c_path.to_string_lossy().to_string(),
    ];
    if cfg!(target_os = "macos") {
        lib_args.insert(
            2,
            format!("-Wl,-install_name,@rpath/lib{name}.{ext}"),
        );
    }
    if cfg!(target_os = "linux") {
        lib_args.insert(2, String::from("-lm"));
    }
    if cfg!(target_os = "windows") {
        for e in export_names.iter() {
            lib_args.push(format!("-Wl,/EXPORT:{e}"));
        }
    }
    tool(&opts.cc, &lib_args)?;
    add_artifact(&mut arts, "shared", &lib_path)?;
    let obj_path = Path::new(&opts.out_dir).join(format!("{name}.o"));
    tool(
        &opts.cc,
        &[
            String::from("-std=c11"),
            String::from("-O2"),
            String::from("-fPIC"),
            String::from("-c"),
            String::from("-o"),
            obj_path.to_string_lossy().to_string(),
            c_path.to_string_lossy().to_string(),
        ],
    )?;
    add_artifact(&mut arts, "object", &obj_path)?;
    let ar_ext: &str = if cfg!(target_os = "windows") { "lib" } else { "a" };
    let stat_path = Path::new(&opts.out_dir).join(format!("lib{name}.{ar_ext}"));
    archive(&stat_path, &obj_path)?;
    add_artifact(&mut arts, "static", &stat_path)?;
    let mut bin_text = String::new();
    let mut app_path: Option<PathBuf> = None;
    if let Some(export) = &opts.binary {
        let safe = safe_ident(export);
        let stub = Path::new(&opts.out_dir).join(format!("{name}_main.c"));
        std::fs::write(&stub, main_stub(&safe)).map_err(|e| format!("{}: {e}", stub.display()))?;
        add_artifact(&mut arts, "stub", &stub)?;
        let bin_path = Path::new(&opts.out_dir).join(&name);
        let mut bin_args: Vec<String> = vec![
            String::from("-std=c11"),
            String::from("-O2"),
            String::from("-o"),
            bin_path.to_string_lossy().to_string(),
            c_path.to_string_lossy().to_string(),
            stub.to_string_lossy().to_string(),
        ];
        if cfg!(target_os = "linux") {
            bin_args.insert(1, String::from("-lm"));
        }
        tool(&opts.cc, &bin_args)?;
        add_artifact(&mut arts, "binary", &bin_path)?;
        bin_text = format!(" bin={}", bin_path.display());
        if opts.app {
            if !cfg!(target_os = "macos") {
                return Err(String::from("--app: nur auf macOS unterstuetzt"));
            }
            let app_dir = Path::new(&opts.out_dir).join(format!("{name}.app"));
            let macos = app_dir.join("Contents").join("MacOS");
            std::fs::create_dir_all(&macos).map_err(|e| format!("{}: {e}", macos.display()))?;
            let exe = macos.join(&name);
            std::fs::copy(&bin_path, &exe).map_err(|e| format!("{}: {e}", exe.display()))?;
            let plist = app_dir.join("Contents").join("Info.plist");
            std::fs::write(&plist, info_plist(&name)).map_err(|e| format!("Info.plist: {e}"))?;
            let pkginfo = app_dir.join("Contents").join("PkgInfo");
            std::fs::write(&pkginfo, "APPL????").map_err(|e| format!("PkgInfo: {e}"))?;
            add_artifact(&mut arts, "app-executable", &exe)?;
            add_artifact(&mut arts, "app-info-plist", &plist)?;
            add_artifact(&mut arts, "app-pkginfo", &pkginfo)?;
            app_path = Some(app_dir.clone());
            bin_text.push_str(&format!(" app={}", app_dir.display()));
        }
        if let Some(n) = opts.run_arg {
            let out = std::process::Command::new(&bin_path)
                .arg(n.to_string())
                .output()
                .map_err(|e| format!("bin starten: {e}"))?;
            let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
            let manifest = write_manifest(
                Path::new(&opts.out_dir),
                &name,
                host_triple(),
                &arts,
                &skips,
                app_path.as_deref(),
            )?;
            return Ok(format!(
                "ok: c={} obj={} lib={} static={}{} manifest={} wert={}",
                c_path.display(),
                obj_path.display(),
                lib_path.display(),
                stat_path.display(),
                bin_text,
                manifest,
                text
            ));
        }
    }
    let manifest = write_manifest(
        Path::new(&opts.out_dir),
        &name,
        host_triple(),
        &arts,
        &skips,
        app_path.as_deref(),
    )?;
    Ok(format!(
        "ok: c={} obj={} lib={} static={}{} manifest={}",
        c_path.display(),
        obj_path.display(),
        lib_path.display(),
        stat_path.display(),
        bin_text,
        manifest
    ))
}
