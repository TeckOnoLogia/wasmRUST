use std::process::Command;

use crate::json_str;

struct Check {
    name: &'static str,
    required: bool,
    ok: bool,
    detail: String,
}

fn run_version(program: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(program).args(args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if text.is_empty() {
        Some(String::from("ok"))
    } else {
        Some(text.lines().next().unwrap_or("").to_string())
    }
}

fn tool_check(name: &'static str, program: &str, args: &[&str], required: bool) -> Check {
    match run_version(program, args) {
        Some(detail) => Check {
            name,
            required,
            ok: true,
            detail,
        },
        None => Check {
            name,
            required,
            ok: false,
            detail: String::from("nicht gefunden"),
        },
    }
}

fn exists_check(name: &'static str, program: &str, required: bool) -> Check {
    match Command::new(program).output() {
        Ok(_) => Check {
            name,
            required,
            ok: true,
            detail: String::from("vorhanden"),
        },
        Err(_) => Check {
            name,
            required,
            ok: false,
            detail: String::from("nicht gefunden"),
        },
    }
}

fn wasm32_check() -> Check {
    let out = match Command::new("rustc")
        .args([
            "+1.100.0",
            "--print",
            "target-libdir",
            "--target",
            "wasm32-unknown-unknown",
        ])
        .output()
    {
        Ok(o) if o.status.success() => o,
        _ => {
            return Check {
                name: "wasm32-unknown-unknown",
                required: true,
                ok: false,
                detail: String::from("rustc +1.100.0 --print target-libdir fehlgeschlagen"),
            }
        }
    };
    let dir = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if dir.is_empty() {
        return Check {
            name: "wasm32-unknown-unknown",
            required: true,
            ok: false,
            detail: String::from("target-libdir leer"),
        };
    }
    let ok = std::path::Path::new(&dir).is_dir();
    Check {
        name: "wasm32-unknown-unknown",
        required: true,
        ok,
        detail: if ok {
            dir
        } else {
            format!("fehlt: {dir}")
        },
    }
}

fn write_check() -> Check {
    let dir = std::env::temp_dir().join(format!(
        "wasmrustwasm_doctor_{}_{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    let file = dir.join("probe.txt");
    let res = std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(&file, b"ok"));
    let _ = std::fs::remove_dir_all(&dir);
    match res {
        Ok(()) => Check {
            name: "schreibrechte",
            required: true,
            ok: true,
            detail: format!("temp: {}", std::env::temp_dir().display()),
        },
        Err(e) => Check {
            name: "schreibrechte",
            required: true,
            ok: false,
            detail: format!("temp nicht beschreibbar: {e}"),
        },
    }
}

fn dist_check() -> Check {
    let wasm = std::path::Path::new("dist/compiler.wasm");
    let js = std::path::Path::new("dist/wasmrust.js");
    let ok = wasm.is_file() && js.is_file();
    Check {
        name: "dist",
        required: false,
        ok,
        detail: if ok {
            String::from("dist/compiler.wasm + dist/wasmrust.js")
        } else {
            String::from("dist/compiler.wasm oder dist/wasmrust.js fehlt")
        },
    }
}

fn checks() -> Vec<Check> {
    vec![
        tool_check("rustc", "rustc", &["+1.100.0", "--version"], true),
        tool_check("cargo", "cargo", &["+1.100.0", "--version"], true),
        wasm32_check(),
        tool_check("node", "node", &["--version"], true),
        tool_check("clang", "clang", &["--version"], false),
        exists_check("ar", "ar", false),
        tool_check("llvm-ar", "llvm-ar", &["--version"], false),
        tool_check("zig", "zig", &["version"], false),
        write_check(),
        dist_check(),
    ]
}

fn json_checks(list: &[Check]) -> String {
    let mut parts: Vec<String> = Vec::new();
    for c in list.iter() {
        parts.push(format!(
            "{{\"name\":{},\"required\":{},\"ok\":{},\"detail\":{}}}",
            json_str(c.name),
            c.required,
            c.ok,
            json_str(&c.detail)
        ));
    }
    format!("[{}]", parts.join(","))
}

pub(crate) fn run(args: &[String]) -> Result<(), String> {
    let mut json = false;
    let mut require = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json = true,
            "--require" => require = true,
            "-h" | "--help" => {
                println!(
                    "gebrauch: wasmrustwasm doctor [--json] [--require]\n\
                     prüft rustc/cargo (1.100.0), wasm32-target, node, clang, ar,\n\
                     llvm-ar, zig, schreibrechte und dist/."
                );
                return Ok(());
            }
            a => return Err(format!("unbekannte option: {a}\n\n{}", crate::usage())),
        }
    }
    let list = checks();
    let required_ok = list.iter().all(|c| !c.required || c.ok);
    let missing: Vec<&str> = list
        .iter()
        .filter(|c| c.required && !c.ok)
        .map(|c| c.name)
        .collect();

    if json {
        println!(
            "{{\"ok\":{},\"code\":{},\"message\":{},\"data\":{{\"required_ok\":{},\"checks\":{},\"missing\":[{}]}}}}",
            required_ok,
            json_str(if required_ok {
                "OK"
            } else {
                "E_DOCTOR_REQUIRED"
            }),
            json_str(if required_ok {
                "alle pflicht-tools vorhanden"
            } else {
                "pflicht-tools fehlen"
            }),
            required_ok,
            json_checks(&list),
            missing
                .iter()
                .map(|n| json_str(n))
                .collect::<Vec<String>>()
                .join(",")
        );
    } else {
        println!("wasmrustwasm doctor");
        for c in list.iter() {
            let mark = if c.ok {
                "ok"
            } else if c.required {
                "fehlt"
            } else {
                "optional"
            };
            println!("[{mark:>8}] {:<22} {}", c.name, c.detail);
        }
        let passed = list.iter().filter(|c| c.ok).count();
        if required_ok {
            println!("ergebnis: OK ({passed}/{} geprüft)", list.len());
        } else {
            println!(
                "ergebnis: FEHLT ({passed}/{} geprüft): {}",
                list.len(),
                missing.join(", ")
            );
        }
    }

    if require && !required_ok {
        if json {
            return Err(String::new());
        }
        return Err(format!("pflicht-tools fehlen: {}", missing.join(", ")));
    }
    Ok(())
}
