#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportKind {
    Func,
    Table,
    Memory,
    Global,
}

#[derive(Debug, Clone)]
pub struct ExportFunc {
    pub name: String,
    pub params: Vec<u8>,
    pub results: Vec<u8>,
}

#[derive(Debug, Default)]
pub struct ExportInfo {
    pub funcs: Vec<String>,
    pub sigs: Vec<ExportFunc>,
    pub memory: bool,
}

impl ExportInfo {
    pub fn func_names(&self) -> &[String] {
        &self.funcs
    }
}

pub fn exports(wasm: &[u8]) -> Result<ExportInfo, String> {
    if wasm.len() < 8 {
        return Err("wasm header abgeschnitten".to_string());
    }
    if wasm[0] != 0 || wasm[1] != 97 || wasm[2] != 115 || wasm[3] != 109 {
        return Err("wasm magic fehlt".to_string());
    }
    if wasm[4] != 1 || wasm[5] != 0 || wasm[6] != 0 || wasm[7] != 0 {
        return Err("wasm version != 1".to_string());
    }
    let mut pos = 8usize;
    let mut info: ExportInfo = ExportInfo {
        funcs: Vec::new(),
        sigs: Vec::new(),
        memory: false,
    };
    let mut types: Vec<u32> = Vec::new();
    let mut type_off: Vec<u32> = Vec::new();
    let mut func_types: Vec<u32> = Vec::new();
    let mut imported_funcs: u32 = 0;
    let mut export_indices: Vec<u32> = Vec::new();
    while pos < wasm.len() {
        let id: u8 = wasm[pos];
        pos += 1;
        let sz_opt: Option<u32> = u32leb(wasm, &mut pos);
        if sz_opt.is_none() {
            return Err("section size abgeschnitten".to_string());
        }
        let size: usize = sz_opt.unwrap() as usize;
        let end = pos + size;
        if end < pos {
            return Err("section size Überlauf".to_string());
        }
        if end > wasm.len() {
            return Err("section endet über dateiende".to_string());
        }
        let mut sub: Vec<u8> = Vec::new();
        let mut si: usize = pos;
        while si < end {
            sub.push(wasm[si]);
            si += 1;
        }
        if id == 1 {
            let mut tp: usize = 0;
            let cnt_opt: Option<u32> = u32leb(&sub, &mut tp);
            if cnt_opt.is_none() {
                return Err("type count abgeschnitten".to_string());
            }
            let count: u32 = cnt_opt.unwrap();
            let mut k: u32 = 0;
            while k < count {
                if tp >= sub.len() {
                    return Err("functype abgeschnitten".to_string());
                }
                if sub[tp] != 0x60 {
                    return Err("functype marker != 0x60".to_string());
                }
                tp += 1;
                type_off.push(types.len() as u32);
                let np_opt: Option<u32> = u32leb(&sub, &mut tp);
                if np_opt.is_none() {
                    return Err("param count abgeschnitten".to_string());
                }
                let np: u32 = np_opt.unwrap();
                types.push(np);
                let mut pi: u32 = 0;
                while pi < np {
                    if tp >= sub.len() {
                        return Err("param valtype abgeschnitten".to_string());
                    }
                    types.push(sub[tp] as u32);
                    tp += 1;
                    pi += 1;
                }
                let nr_opt: Option<u32> = u32leb(&sub, &mut tp);
                if nr_opt.is_none() {
                    return Err("result count abgeschnitten".to_string());
                }
                let nr: u32 = nr_opt.unwrap();
                types.push(nr);
                let mut ri: u32 = 0;
                while ri < nr {
                    if tp >= sub.len() {
                        return Err("result valtype abgeschnitten".to_string());
                    }
                    types.push(sub[tp] as u32);
                    tp += 1;
                    ri += 1;
                }
                k += 1;
            }
        } else if id == 2 {
            parse_import_section(&sub, &mut imported_funcs)?;
        } else if id == 3 {
            parse_func_section(&sub, &mut func_types)?;
        } else if id == 7 {
            parse_export_section(&sub, &mut info, &mut export_indices)?;
        }
        pos = end;
    }
    let mut ei: usize = 0;
    while ei < export_indices.len() {
        let fidx: u32 = export_indices[ei];
        let name: String = info.funcs[ei].clone();
        let mut ok: bool = false;
        if fidx >= imported_funcs {
            let di: u32 = fidx - imported_funcs;
            if (di as usize) < func_types.len() {
                let ti: u32 = func_types[di as usize];
                if (ti as usize) < type_off.len() {
                    let off: usize = type_off[ti as usize] as usize;
                    let np: u32 = types[off];
                    let mut params: Vec<u8> = Vec::new();
                    let mut pi: u32 = 0;
                    while pi < np {
                        params.push(types[off + 1 + pi as usize] as u8);
                        pi += 1;
                    }
                    let roff: usize = off + 1 + np as usize;
                    let nr: u32 = types[roff];
                    let mut results: Vec<u8> = Vec::new();
                    let mut ri: u32 = 0;
                    while ri < nr {
                        results.push(types[roff + 1 + ri as usize] as u8);
                        ri += 1;
                    }
                    info.sigs.push(ExportFunc {
                        name: name.clone(),
                        params,
                        results,
                    });
                    ok = true;
                }
            }
        }
        if !ok {
            info.sigs.push(ExportFunc {
                name,
                params: Vec::new(),
                results: Vec::new(),
            });
        }
        ei += 1;
    }
    Ok(info)
}

fn parse_import_section(sec: &[u8], imported_funcs: &mut u32) -> Result<(), String> {
    let mut pos = 0usize;
    let cnt_opt: Option<u32> = u32leb(sec, &mut pos);
    if cnt_opt.is_none() {
        return Err("import count abgeschnitten".to_string());
    }
    let count: u32 = cnt_opt.unwrap();
    let mut k: u32 = 0;
    while k < count {
        skip_name(sec, &mut pos)?;
        skip_name(sec, &mut pos)?;
        if pos >= sec.len() {
            return Err("import kind abgeschnitten".to_string());
        }
        let kind: u8 = sec[pos];
        pos += 1;
        if kind == 0 {
            let ti_opt: Option<u32> = u32leb(sec, &mut pos);
            if ti_opt.is_none() {
                return Err("import typeidx abgeschnitten".to_string());
            }
            *imported_funcs += 1;
        } else if kind == 1 {
            if pos >= sec.len() {
                return Err("import table abgeschnitten".to_string());
            }
            pos += 1;
            skip_limits(sec, &mut pos)?;
        } else if kind == 2 {
            skip_limits(sec, &mut pos)?;
        } else if kind == 3 {
            if pos + 2 > sec.len() {
                return Err("import global abgeschnitten".to_string());
            }
            pos += 2;
        } else {
            return Err(format!("unbekannter import kind: {}", kind));
        }
        k += 1;
    }
    Ok(())
}

fn parse_func_section(sec: &[u8], func_types: &mut Vec<u32>) -> Result<(), String> {
    let mut pos = 0usize;
    let cnt_opt: Option<u32> = u32leb(sec, &mut pos);
    if cnt_opt.is_none() {
        return Err("function count abgeschnitten".to_string());
    }
    let count: u32 = cnt_opt.unwrap();
    let mut k: u32 = 0;
    while k < count {
        let ti_opt: Option<u32> = u32leb(sec, &mut pos);
        if ti_opt.is_none() {
            return Err("function typeidx abgeschnitten".to_string());
        }
        func_types.push(ti_opt.unwrap());
        k += 1;
    }
    Ok(())
}

fn skip_limits(buf: &[u8], pos: &mut usize) -> Result<(), String> {
    if *pos >= buf.len() {
        return Err("limits flags abgeschnitten".to_string());
    }
    let flags: u8 = buf[*pos];
    *pos += 1;
    let min_opt: Option<u32> = u32leb(buf, pos);
    if min_opt.is_none() {
        return Err("limits min abgeschnitten".to_string());
    }
    if flags & 1 != 0 {
        let max_opt: Option<u32> = u32leb(buf, pos);
        if max_opt.is_none() {
            return Err("limits max abgeschnitten".to_string());
        }
    }
    Ok(())
}

fn skip_name(buf: &[u8], pos: &mut usize) -> Result<(), String> {
    let name: String = read_name(buf, pos)?;
    let _ = name;
    Ok(())
}

fn parse_export_section(
    sec: &[u8],
    info: &mut ExportInfo,
    export_indices: &mut Vec<u32>,
) -> Result<(), String> {
    let mut pos = 0usize;
    let cnt_opt: Option<u32> = u32leb(sec, &mut pos);
    if cnt_opt.is_none() {
        return Err("export count abgeschnitten".to_string());
    }
    let count: u32 = cnt_opt.unwrap();
    let mut k: u32 = 0;
    while k < count {
        let name: String = read_name(sec, &mut pos)?;
        if pos >= sec.len() {
            return Err("export kind abgeschnitten".to_string());
        }
        let kind: u8 = sec[pos];
        pos += 1;
        let idx_opt: Option<u32> = u32leb(sec, &mut pos);
        if idx_opt.is_none() {
            return Err("export index abgeschnitten".to_string());
        }
        if kind == 0 {
            info.funcs.push(name);
            export_indices.push(idx_opt.unwrap());
        } else if kind == 2 {
            info.memory = true;
        } else if kind == 1 || kind == 3 {
        } else {
            return Err(format!("unbekannter export kind: {}", kind));
        }
        k += 1;
    }
    Ok(())
}

fn read_name(buf: &[u8], pos: &mut usize) -> Result<String, String> {
    let ln_opt: Option<u32> = u32leb(buf, pos);
    if ln_opt.is_none() {
        return Err("name length abgeschnitten".to_string());
    }
    let len: usize = ln_opt.unwrap() as usize;
    let start: usize = *pos;
    let end = start + len;
    if end < start {
        return Err("name length Überlauf".to_string());
    }
    if end > buf.len() {
        return Err("name über dateiende".to_string());
    }
    let mut bytes: Vec<u8> = Vec::new();
    let mut i: usize = start;
    while i < end {
        bytes.push(buf[i]);
        i += 1;
    }
    *pos = end;
    let mut s: String = String::new();
    let mut bi: usize = 0;
    while bi < bytes.len() {
        let bv: u8 = bytes[bi];
        s.push((bv as u8) as char);
        bi += 1;
    }
    Ok(s)
}

fn u32leb(buf: &[u8], pos: &mut usize) -> Option<u32> {
    let mut result: u32 = 0;
    let mut shift = 0u32;
    loop {
        if shift > 28 {
            return None;
        }
        if *pos >= buf.len() {
            return None;
        }
        let byte: u8 = buf[*pos];
        *pos += 1;
        result |= ((byte & 0x7f) as u32) << shift;
        if byte & 0x80 == 0 {
            return Some(result);
        }
        shift += 7;
    }
}

#[cfg(test)]
mod tests;
