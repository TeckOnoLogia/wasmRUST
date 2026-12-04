use std::path::Path;

use crate::json_str;

struct PlanFile {
    name: &'static str,
    text: String,
}

fn package_name(path: &str) -> Result<String, String> {
    let p = Path::new(path);
    let raw = match p.file_name().and_then(|n| n.to_str()) {
        Some(n) if !n.is_empty() && n != "." && n != ".." => n.to_string(),
        _ => String::from("demo"),
    };
    if raw.is_empty() || raw.starts_with('.') {
        return Err(format!("ungültiger projektname: {raw}"));
    }
    for c in raw.chars() {
        if !(c.is_ascii_alphanumeric() || c == '_' || c == '-') {
            return Err(format!(
                "ungültiger projektname '{raw}' (nur a-z, A-Z, 0-9, '_' und '-' erlaubt)"
            ));
        }
    }
    Ok(raw)
}

fn plan(pkg: &str, with_tests: bool) -> Vec<PlanFile> {
    let glue = pkg.replace('-', "_");
    let test_line = if with_tests {
        "wasmrustwasm test .\n"
    } else {
        ""
    };
    let mut files: Vec<PlanFile> = vec![
        PlanFile {
            name: "Cargo.toml",
            text: format!(
                "[package]\nname = \"{pkg}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"
            ),
        },
        PlanFile {
            name: "wasmrustwasm.toml",
            text: format!("[glue]\nmode = \"minimal\"\nname = \"{glue}\"\n"),
        },
        PlanFile {
            name: "src/lib.rs",
            text: String::from(
                "#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    n + 1\n}\n",
            ),
        },
        PlanFile {
            name: "README.md",
            text: format!(
                "# {pkg}\n\nT0-Projektgerüst für wasmRUSTwasm.\n\n\
                 ```sh\nwasmrustwasm doctor\nwasmrustwasm run . --arg 5\n{test_line}```\n\n\
                 ZIP-Build: `zip -r {pkg}.zip Cargo.toml src wasmrustwasm.toml`,\n\
                 dann `wasmrustwasm build {pkg}.zip -o {pkg}-out.zip`.\n\n\
                 `run(5)` ergibt **6**. Tests liegen unter `tests/*.rs` und exportieren\n\
                 `pub extern \"C\" fn test_*() -> i32` (0 = PASS).\n"
            ),
        },
    ];
    if with_tests {
        files.push(PlanFile {
            name: "tests/smoke.rs",
            text: String::from(
                "#[no_mangle]\npub extern \"C\" fn test_smoke() -> i32 {\n    if 2 + 2 == 4 { 0 } else { 1 }\n}\n",
            ),
        });
    }
    files
}

fn json_files(files: &[PlanFile]) -> String {
    let parts: Vec<String> = files.iter().map(|f| json_str(f.name)).collect();
    format!("[{}]", parts.join(","))
}

pub(crate) fn run(args: &[String]) -> Result<(), String> {
    let mut path: Option<String> = None;
    let mut force = false;
    let mut with_tests = false;
    let mut json = false;
    for arg in args {
        match arg.as_str() {
            "--force" => force = true,
            "--with-tests" => with_tests = true,
            "--json" => json = true,
            "-h" | "--help" => {
                println!(
                    "gebrauch: wasmrustwasm init <dir> [--force] [--with-tests] [--json]"
                );
                return Ok(());
            }
            a if a.starts_with('-') => return Err(format!("unbekannte option: {a}")),
            a if path.is_none() => path = Some(a.to_string()),
            _ => return Err(crate::usage()),
        }
    }
    let path = path.unwrap_or_else(|| String::from("demo"));
    let pkg = match package_name(&path) {
        Ok(v) => v,
        Err(m) => {
            if json {
                println!(
                    "{{\"ok\":false,\"code\":\"E_INIT_NAME\",\"message\":{},\"data\":{{}}}}",
                    json_str(&m)
                );
                return Err(String::new());
            }
            return Err(m);
        }
    };
    let files = plan(&pkg, with_tests);
    let dir = Path::new(&path);
    if dir.exists() {
        if !dir.is_dir() {
            let m = format!("{path}: existiert und ist kein verzeichnis");
            if json {
                println!(
                    "{{\"ok\":false,\"code\":\"E_INIT_PATH\",\"message\":{},\"data\":{{}}}}",
                    json_str(&m)
                );
                return Err(String::new());
            }
            return Err(m);
        }
        if !force {
            let mut has_any = false;
            if let Ok(mut rd) = std::fs::read_dir(dir) {
                has_any = rd.next().is_some();
            }
            if has_any {
                let m = format!("{path}: verzeichnis nicht leer (--force zum überschreiben)");
                if json {
                    println!(
                        "{{\"ok\":false,\"code\":\"E_INIT_EXISTS\",\"message\":{},\"data\":{{}}}}",
                        json_str(&m)
                    );
                    return Err(String::new());
                }
                return Err(m);
            }
        }
    }
    if let Err(e) = std::fs::create_dir_all(dir) {
        let m = format!("{path} anlegen: {e}");
        if json {
            println!(
                "{{\"ok\":false,\"code\":\"E_INIT_IO\",\"message\":{},\"data\":{{}}}}",
                json_str(&m)
            );
            return Err(String::new());
        }
        return Err(m);
    }
    for f in files.iter() {
        let target = dir.join(f.name);
        if let Some(parent) = target.parent() {
            if let Err(e) = std::fs::create_dir_all(parent) {
                return Err(format!("{} anlegen: {e}", parent.display()));
            }
        }
        if let Err(e) = std::fs::write(&target, f.text.as_bytes()) {
            return Err(format!("{} schreiben: {e}", target.display()));
        }
    }
    if json {
        println!(
            "{{\"ok\":true,\"code\":\"OK\",\"message\":\"\",\"data\":{{\"path\":{},\"package\":{},\"files\":{}}}}}",
            json_str(&path),
            json_str(&pkg),
            json_files(&files)
        );
    } else {
        println!("init: {path}");
        for f in files.iter() {
            println!("  {}", f.name);
        }
        println!("nächste schritte:");
        println!("  cd {path}");
        println!("  wasmrustwasm run . --arg 5");
    }
    Ok(())
}
