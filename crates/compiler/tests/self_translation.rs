use std::path::PathBuf;

fn compiler_src_files() -> Vec<PathBuf> {
    let mut root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    root.push("src");
    let mut out = Vec::new();
    collect(&root, &mut out);
    out.sort();
    out
}

fn collect(dir: &PathBuf, out: &mut Vec<PathBuf>) {
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                collect(&p, out);
            } else if p.extension().map(|x| x == "rs").unwrap_or(false) {
                let skip = p.file_stem().map(|s| s == "tests").unwrap_or(false);
                if !skip {
                    out.push(p);
                }
            }
        }
    }
}

fn per_file_gaps() {
    for p in compiler_src_files() {
        let src = std::fs::read_to_string(&p).unwrap_or_default();
        match compiler::compile(&src) {
            Ok(w) => println!("{}", format_args!("{}: OK ({} bytes)", p.display(), w.len())),
            Err(e) => println!(
                "{}",
                format_args!(
                    "{}: ERR [{}] {}:{} {}",
                    p.display(),
                    e.phase,
                    e.line,
                    e.col,
                    e.msg
                )
            ),
        }
    }
}

fn file_by_stem(stem: &str) -> Option<PathBuf> {
    compiler_src_files()
        .into_iter()
        .find(|p| p.file_stem().map(|s| s == stem).unwrap_or(false))
}

#[test]
fn self_translation_gaps() {
    per_file_gaps();
}

#[test]
fn typecheck_mit_ty_stub() {
    let Some(p) = file_by_stem("typecheck") else {
        eprintln!("typecheck.rs nicht gefunden");
        return;
    };
    let src = std::fs::read_to_string(&p).unwrap_or_default();
    let stub = "enum Ty { I32, I64, F32, F64, Bool, Unit, Str }\nenum OptTy { None, Some_(Ty) }\n";
    match compiler::compile(&format!("{stub}{src}")) {
        Ok(w) => println!("typecheck+ty-stub: OK ({} bytes)", w.len()),
        Err(e) => println!(
            "typecheck+ty-stub: ERR [{}] {}:{} {}",
            e.phase, e.line, e.col, e.msg
        ),
    }
}

#[test]
fn lexer_mit_ty_stub() {
    let Some(p) = file_by_stem("lexer") else {
        eprintln!("lexer.rs nicht gefunden");
        return;
    };
    let src = std::fs::read_to_string(&p).unwrap_or_default();
    let stub = "enum Ty { I32, I64, F32, F64, Bool, Unit, Str }\nenum OptTy { None, Some_(Ty) }\n";
    match compiler::compile(&format!("{stub}{src}")) {
        Ok(w) => println!("lexer+ty-stub: OK ({} bytes)", w.len()),
        Err(e) => println!(
            "lexer+ty-stub: ERR [{}] {}:{} {}",
            e.phase, e.line, e.col, e.msg
        ),
    }
}
