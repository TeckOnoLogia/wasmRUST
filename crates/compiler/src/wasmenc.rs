use crate::ast::Ty;

pub const VAL_I32: u8 = 0x7f;
pub const VAL_I64: u8 = 0x7e;
pub const VAL_F32: u8 = 0x7d;
pub const VAL_F64: u8 = 0x7c;
pub const BT_EMPTY: u8 = 0x40;

pub fn put_u8(out: &mut Vec<u8>, v: u8) {
    out.push(v);
}

pub fn put_uleb(out: &mut Vec<u8>, v0: u32) {
    let mut v: u32 = v0;
    loop {
        let mut x: u8 = ((v & 0x7f) as u8) & 0x7f;
        v = v >> 7;
        if v != 0 {
            x = x | 0x80;
        }
        out.push(x);
        if v == 0 {
            break;
        }
    }
}

pub fn put_sleb32(out: &mut Vec<u8>, v0: i32) {
    let mut v: i32 = v0;
    loop {
        let x0: u8 = ((v & 0x7f) as u8) & 0x7f;
        v = v >> 7;
        let mut neg: bool = false;
        if (x0 & 0x40) != 0 {
            neg = true;
        }
        let mut done: bool = false;
        if v == 0 && !neg {
            done = true;
        }
        if v == -1 && neg {
            done = true;
        }
        let mut x: u8 = x0;
        if !done {
            x = x | 0x80;
        }
        out.push(x);
        if done {
            break;
        }
    }
}

pub fn put_sleb64(out: &mut Vec<u8>, v0: i64) {
    let mut v: i64 = v0;
    loop {
        let x0: u8 = ((v & 0x7f) as u8) & 0x7f;
        v = v >> 7;
        let mut neg: bool = false;
        if (x0 & 0x40) != 0 {
            neg = true;
        }
        let mut done: bool = false;
        if v == 0 && !neg {
            done = true;
        }
        if v == -1 && neg {
            done = true;
        }
        let mut x: u8 = x0;
        if !done {
            x = x | 0x80;
        }
        out.push(x);
        if done {
            break;
        }
    }
}

pub fn put_name(out: &mut Vec<u8>, s: &String) {
    let bs = s.as_bytes();
    put_uleb(out, bs.len() as u32);
    let mut i: usize = 0;
    while i < bs.len() {
        let c: u8 = bs[i];
        out.push(c);
        i += 1;
    }
}

pub fn encode_ins_bytes(i: Ins) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    encode_ins(&mut out, i);
    out
}

pub fn put_str_bytes(out: &mut Vec<u8>, s: &String) {
    let bs = s.as_bytes();
    let mut i: usize = 0;
    while i < bs.len() {
        let c: u8 = bs[i];
        out.push(c);
        i += 1;
    }
}

pub fn put_bytes(out: &mut Vec<u8>, src: &Vec<u8>) {
    let mut i: usize = 0;
    while i < src.len() {
        let c: u8 = src[i];
        out.push(c);
        i += 1;
    }
}

pub fn put_bytes_at(out: &mut Vec<u8>, src: &Vec<u8>, off: usize, len: usize) {
    let mut i: usize = 0;
    while i < len {
        out.push(src[off + i]);
        i += 1;
    }
}

pub fn uleb_size(v0: u32) -> usize {
    let mut v: u32 = v0;
    let mut n: usize = 1;
    while v >= 0x80 {
        v = v >> 7;
        n += 1;
    }
    n
}

pub fn put_section(out: &mut Vec<u8>, id: u8, body: &Vec<u8>) {
    put_u8(out, id);
    put_uleb(out, body.len() as u32);
    put_bytes(out, body);
}

pub fn put_header(out: &mut Vec<u8>) {
    put_u8(out, 0x00);
    put_u8(out, 0x61);
    put_u8(out, 0x73);
    put_u8(out, 0x6d);
    put_u8(out, 0x01);
    put_u8(out, 0x00);
    put_u8(out, 0x00);
    put_u8(out, 0x00);
}

pub fn header() -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    put_header(&mut out);
    out
}

pub fn put_func_type(out: &mut Vec<u8>, params: &Vec<u8>, results: &Vec<u8>) {
    put_u8(out, 0x60);
    put_uleb(out, params.len() as u32);
    put_bytes(out, params);
    put_uleb(out, results.len() as u32);
    put_bytes(out, results);
}

pub fn put_func_decl(out: &mut Vec<u8>, type_idx: u32) {
    put_uleb(out, type_idx);
}

pub fn put_import_func(out: &mut Vec<u8>, module: &String, name: &String, type_idx: u32) {
    put_name(out, module);
    put_name(out, name);
    put_u8(out, 0x00);
    put_uleb(out, type_idx);
}

pub fn put_table(out: &mut Vec<u8>, min: u32) {
    put_uleb(out, 1);
    put_u8(out, 0x70);
    put_u8(out, 0x00);
    put_uleb(out, min);
}

pub fn put_elem_funcs(out: &mut Vec<u8>, nfuncs: u32) {
    put_uleb(out, 1);
    put_uleb(out, 0);
    put_u8(out, 0x41);
    put_u8(out, 0x00);
    put_u8(out, 0x0B);
    put_uleb(out, nfuncs);
    let mut i: u32 = 0;
    while i < nfuncs {
        put_uleb(out, i);
        i += 1;
    }
}

pub fn put_memory(out: &mut Vec<u8>, min: u32, max: u32) {
    put_uleb(out, 1);
    put_u8(out, 0x01);
    put_uleb(out, min);
    put_uleb(out, max);
}

pub fn put_global_i32(out: &mut Vec<u8>, mutable: bool, init: i32) {
    put_uleb(out, 1);
    put_u8(out, VAL_I32);
    if mutable {
        put_u8(out, 0x01);
    } else {
        put_u8(out, 0x00);
    }
    put_u8(out, 0x41);
    put_sleb32(out, init);
    put_u8(out, 0x0B);
}

pub fn put_global_entry_i32(out: &mut Vec<u8>, mutable: bool, init: i32) {
    put_u8(out, VAL_I32);
    put_u8(out, if mutable { 0x01 } else { 0x00 });
    put_u8(out, 0x41);
    put_sleb32(out, init);
    put_u8(out, 0x0B);
}

pub fn put_global_entry_i64(out: &mut Vec<u8>, mutable: bool, init: i64) {
    put_u8(out, VAL_I64);
    put_u8(out, if mutable { 0x01 } else { 0x00 });
    put_u8(out, 0x42);
    put_sleb64(out, init);
    put_u8(out, 0x0B);
}

pub fn put_global_entry_f32(out: &mut Vec<u8>, mutable: bool, bits: i32) {
    put_u8(out, VAL_F32);
    put_u8(out, if mutable { 0x01 } else { 0x00 });
    put_u8(out, 0x43);
    let u: u32 = bits as u32;
    put_u8(out, (u & 0xff) as u8);
    put_u8(out, ((u >> 8) & 0xff) as u8);
    put_u8(out, ((u >> 16) & 0xff) as u8);
    put_u8(out, (u >> 24) as u8);
    put_u8(out, 0x0B);
}

pub fn put_global_entry_f64(out: &mut Vec<u8>, mutable: bool, bits: i64) {
    put_u8(out, VAL_F64);
    put_u8(out, if mutable { 0x01 } else { 0x00 });
    put_u8(out, 0x44);
    let u: i64 = bits;
    put_u8(out, (u & 0xff) as u8);
    put_u8(out, ((u >> 8) & 0xff) as u8);
    put_u8(out, ((u >> 16) & 0xff) as u8);
    put_u8(out, ((u >> 24) & 0xff) as u8);
    put_u8(out, ((u >> 32) & 0xff) as u8);
    put_u8(out, ((u >> 40) & 0xff) as u8);
    put_u8(out, ((u >> 48) & 0xff) as u8);
    put_u8(out, (u >> 56) as u8);
    put_u8(out, 0x0B);
}

pub fn put_export_func(out: &mut Vec<u8>, name: &String, idx: u32) {
    put_name(out, name);
    put_u8(out, 0x00);
    put_uleb(out, idx);
}

pub fn put_export_memory(out: &mut Vec<u8>, name: &String, idx: u32) {
    put_name(out, name);
    put_u8(out, 0x02);
    put_uleb(out, idx);
}

fn put_locals(out: &mut Vec<u8>, types: &Vec<u8>) {
    let mut groups: u32 = 0;
    let mut i: usize = 0;
    while i < types.len() {
        let t: u8 = types[i];
        i += 1;
        while i < types.len() {
            let t2: u8 = types[i];
            if t2 != t {
                break;
            }
            i += 1;
        }
        groups += 1;
    }
    put_uleb(out, groups);
    i = 0;
    while i < types.len() {
        let t: u8 = types[i];
        let mut n: u32 = 0;
        while i < types.len() {
            let t2: u8 = types[i];
            if t2 != t {
                break;
            }
            n += 1;
            i += 1;
        }
        put_uleb(out, n);
        put_u8(out, t);
    }
}

pub fn put_code_body_start(out: &mut Vec<u8>, local_types: &Vec<u8>) -> usize {
    let start: usize = out.len();
    put_u8(out, 0x80);
    put_u8(out, 0x80);
    put_u8(out, 0x80);
    put_u8(out, 0x80);
    put_u8(out, 0x00);
    let mut lb: Vec<u8> = Vec::new();
    put_locals(&mut lb, local_types);
    put_bytes(out, &lb);
    start
}

pub fn put_code_body_end(out: &mut Vec<u8>, start: usize) {
    let total: usize = out.len() - start;
    let len: u32 = (total - 5) as u32;
    let mut i: usize = 0;
    while i < 5 {
        let mut b: u8 = ((len >> (7 * i)) & 0x7f) as u8;
        if i < 4 {
            b |= 0x80;
        }
        out[start + i] = b;
        i += 1;
    }
}

pub fn put_code_body(out: &mut Vec<u8>, local_types: &Vec<u8>, body: &Vec<u8>) {
    let mut lb: Vec<u8> = Vec::new();
    put_locals(&mut lb, local_types);
    put_uleb(out, (lb.len() + body.len()) as u32);
    put_bytes(out, &lb);
    put_bytes(out, body);
}

pub fn put_data_active(out: &mut Vec<u8>, off: i32, bytes: &Vec<u8>) {
    put_uleb(out, 1);
    put_u8(out, 0x00);
    put_u8(out, 0x41);
    put_sleb32(out, off);
    put_u8(out, 0x0B);
    put_uleb(out, bytes.len() as u32);
    put_bytes(out, bytes);
}

pub fn put_name_section(out: &mut Vec<u8>, indices: &Vec<u32>, names: &Vec<String>) {
    let mut body: Vec<u8> = Vec::new();
    put_name_body(&mut body, indices, names);
    put_section(out, 0, &body);
}

pub fn put_name_body(out: &mut Vec<u8>, indices: &Vec<u32>, names: &Vec<String>) {
    let mut msub: Vec<u8> = Vec::new();
    let mut mb: Vec<u8> = Vec::new();
    let mnm: String = String::from("wasmrustwasm");
    put_name(&mut mb, &mnm);
    put_uleb(&mut msub, mb.len() as u32);
    put_bytes(&mut msub, &mb);
    let mut sm: Vec<u8> = Vec::new();
    put_uleb(&mut sm, indices.len() as u32);
    let mut i: usize = 0;
    while i < indices.len() {
        put_uleb(&mut sm, indices[i]);
        let nm: String = names[i].clone();
        put_name(&mut sm, &nm);
        i += 1;
    }
    let mut sub: Vec<u8> = Vec::new();
    put_u8(&mut sub, 0x00);
    put_uleb(&mut sub, msub.len() as u32);
    put_bytes(&mut sub, &msub);
    put_u8(&mut sub, 0x01);
    put_uleb(&mut sub, sm.len() as u32);
    put_bytes(&mut sub, &sm);
    let section_name: String = String::from("name");
    put_name(out, &section_name);
    put_bytes(out, &sub);
}

#[derive(Clone, Copy)]
pub enum Ins {
    Unreachable,
    Block(u8),
    Loop(u8),
    If(u8),
    Else,
    End,
    Br(u32),
    BrIf(u32),
    Return,
    Call(u32),
    CallIndirect(u32, u32),
    Drop,
    LocalGet(u32),
    LocalSet(u32),
    GlobalGet(u32),
    GlobalSet(u32),
    I32Load(u32, u32),
    I64Load(u32, u32),
    F32Load(u32, u32),
    F64Load(u32, u32),
    I32Load8U(u32, u32),
    I32Store(u32, u32),
    I64Store(u32, u32),
    F32Store(u32, u32),
    F64Store(u32, u32),
    I32Store8(u32, u32),
    MemorySize,
    MemoryGrow,
    MemoryCopy,
    I32Const(i32),
    I64Const(i64),
    F32Const(i32),
    F64Const(i64),
    I32Eqz,
    I32Eq,
    I32Ne,
    I32LtS,
    I32LtU,
    I32GtS,
    I32GtU,
    I32LeS,
    I32LeU,
    I32GeS,
    I32GeU,
    I32Add,
    I32Sub,
    I32Mul,
    I32DivS,
    I32RemS,
    I32And,
    I32Or,
    I32Xor,
    I32Shl,
    I32ShrS,
    I32ShrU,
    I64Eqz,
    I64Eq,
    I64Ne,
    I64LtS,
    I64GtS,
    I64LeS,
    I64GeS,
    I64Add,
    I64Sub,
    I64Mul,
    I64DivS,
    I64RemS,
    I64And,
    I64Or,
    I64Xor,
    I64Shl,
    I64ShrS,
    F32Eq,
    F32Ne,
    F32Lt,
    F32Gt,
    F32Le,
    F32Ge,
    F32Add,
    F32Sub,
    F32Mul,
    F32Div,
    F32Neg,
    F32Ceil,
    F32Floor,
    F32Trunc,
    F32Nearest,
    F32Sqrt,
    F64Eq,
    F64Ne,
    F64Lt,
    F64Gt,
    F64Le,
    F64Ge,
    F64Add,
    F64Sub,
    F64Mul,
    F64Div,
    F64Neg,
    F64Ceil,
    F64Floor,
    F64Trunc,
    F64Nearest,
    F64Sqrt,
    I32WrapI64,
    I64ExtendI32S,
    I32TruncF32S,
    I32TruncF64S,
    I64TruncF32S,
    I64TruncF64S,
    I32TruncSatF32S,
    I32TruncSatF64S,
    I64TruncSatF32S,
    I64TruncSatF64S,
    F32ConvertI32S,
    F32ConvertI64S,
    F64ConvertI32S,
    F64ConvertI64S,
    F64PromoteF32,
    F32DemoteF64,
    I32ReinterpretF32,
    I64ReinterpretF64,
    F32ReinterpretI32,
    F64ReinterpretI64,
}

fn put_memarg(out: &mut Vec<u8>, align: u32, off: u32) {
    put_uleb(out, align);
    put_uleb(out, off);
}

pub fn encode_ins(out: &mut Vec<u8>, i: Ins) {
    match i {
        Ins::Unreachable => put_u8(out, 0x00),
        Ins::Block(bt) => {
            put_u8(out, 0x02);
            put_u8(out, bt);
        }
        Ins::Loop(bt) => {
            put_u8(out, 0x03);
            put_u8(out, bt);
        }
        Ins::If(bt) => {
            put_u8(out, 0x04);
            put_u8(out, bt);
        }
        Ins::Else => put_u8(out, 0x05),
        Ins::End => put_u8(out, 0x0B),
        Ins::Br(d) => {
            put_u8(out, 0x0C);
            put_uleb(out, d);
        }
        Ins::BrIf(d) => {
            put_u8(out, 0x0D);
            put_uleb(out, d);
        }
        Ins::Return => put_u8(out, 0x0F),
        Ins::Call(f) => {
            put_u8(out, 0x10);
            put_uleb(out, f);
        }
        Ins::CallIndirect(ti, tb) => {
            put_u8(out, 0x11);
            put_uleb(out, ti);
            put_uleb(out, tb);
        }
        Ins::Drop => put_u8(out, 0x1A),
        Ins::LocalGet(s) => {
            put_u8(out, 0x20);
            put_uleb(out, s);
        }
        Ins::LocalSet(s) => {
            put_u8(out, 0x21);
            put_uleb(out, s);
        }
        Ins::GlobalGet(g) => {
            put_u8(out, 0x23);
            put_uleb(out, g);
        }
        Ins::GlobalSet(g) => {
            put_u8(out, 0x24);
            put_uleb(out, g);
        }
        Ins::I32Load(a, o) => {
            put_u8(out, 0x28);
            put_memarg(out, a, o);
        }
        Ins::I64Load(a, o) => {
            put_u8(out, 0x29);
            put_memarg(out, a, o);
        }
        Ins::F32Load(a, o) => {
            put_u8(out, 0x2A);
            put_memarg(out, a, o);
        }
        Ins::F64Load(a, o) => {
            put_u8(out, 0x2B);
            put_memarg(out, a, o);
        }
        Ins::I32Load8U(a, o) => {
            put_u8(out, 0x2D);
            put_memarg(out, a, o);
        }
        Ins::I32Store(a, o) => {
            put_u8(out, 0x36);
            put_memarg(out, a, o);
        }
        Ins::I64Store(a, o) => {
            put_u8(out, 0x37);
            put_memarg(out, a, o);
        }
        Ins::F32Store(a, o) => {
            put_u8(out, 0x38);
            put_memarg(out, a, o);
        }
        Ins::F64Store(a, o) => {
            put_u8(out, 0x39);
            put_memarg(out, a, o);
        }
        Ins::I32Store8(a, o) => {
            put_u8(out, 0x3A);
            put_memarg(out, a, o);
        }
        Ins::MemorySize => {
            put_u8(out, 0x3F);
            put_u8(out, 0x00);
        }
        Ins::MemoryGrow => {
            put_u8(out, 0x40);
            put_u8(out, 0x00);
        }
        Ins::MemoryCopy => {
            put_u8(out, 0xFC);
            put_u8(out, 0x0A);
            put_u8(out, 0x00);
            put_u8(out, 0x00);
        }
        Ins::I32Const(v) => {
            put_u8(out, 0x41);
            put_sleb32(out, v);
        }
        Ins::I64Const(v) => {
            put_u8(out, 0x42);
            put_sleb64(out, v);
        }
        Ins::F32Const(bits) => {
            put_u8(out, 0x43);
            let u: u32 = bits as u32;
            put_u8(out, (u & 0xff) as u8);
            put_u8(out, ((u >> 8) & 0xff) as u8);
            put_u8(out, ((u >> 16) & 0xff) as u8);
            put_u8(out, (u >> 24) as u8);
        }
        Ins::F64Const(bits) => {
            put_u8(out, 0x44);
            let u: i64 = bits;
            put_u8(out, (u & 0xff) as u8);
            put_u8(out, ((u >> 8) & 0xff) as u8);
            put_u8(out, ((u >> 16) & 0xff) as u8);
            put_u8(out, ((u >> 24) & 0xff) as u8);
            put_u8(out, ((u >> 32) & 0xff) as u8);
            put_u8(out, ((u >> 40) & 0xff) as u8);
            put_u8(out, ((u >> 48) & 0xff) as u8);
            put_u8(out, ((u >> 56) & 0xff) as u8);
        }
        Ins::I32Eqz => put_u8(out, 0x45),
        Ins::I32Eq => put_u8(out, 0x46),
        Ins::I32Ne => put_u8(out, 0x47),
        Ins::I32LtS => put_u8(out, 0x48),
        Ins::I32LtU => put_u8(out, 0x49),
        Ins::I32GtS => put_u8(out, 0x4A),
        Ins::I32GtU => put_u8(out, 0x4B),
        Ins::I32LeS => put_u8(out, 0x4C),
        Ins::I32LeU => put_u8(out, 0x4D),
        Ins::I32GeS => put_u8(out, 0x4E),
        Ins::I32GeU => put_u8(out, 0x4F),
        Ins::I64Eqz => put_u8(out, 0x50),
        Ins::I64Eq => put_u8(out, 0x51),
        Ins::I64Ne => put_u8(out, 0x52),
        Ins::I64LtS => put_u8(out, 0x53),
        Ins::I64GtS => put_u8(out, 0x55),
        Ins::I64LeS => put_u8(out, 0x57),
        Ins::I64GeS => put_u8(out, 0x59),
        Ins::F32Eq => put_u8(out, 0x5B),
        Ins::F32Ne => put_u8(out, 0x5C),
        Ins::F32Lt => put_u8(out, 0x5D),
        Ins::F32Gt => put_u8(out, 0x5E),
        Ins::F32Le => put_u8(out, 0x5F),
        Ins::F32Ge => put_u8(out, 0x60),
        Ins::F64Eq => put_u8(out, 0x61),
        Ins::F64Ne => put_u8(out, 0x62),
        Ins::F64Lt => put_u8(out, 0x63),
        Ins::F64Gt => put_u8(out, 0x64),
        Ins::F64Le => put_u8(out, 0x65),
        Ins::F64Ge => put_u8(out, 0x66),
        Ins::I32Add => put_u8(out, 0x6A),
        Ins::I32Sub => put_u8(out, 0x6B),
        Ins::I32Mul => put_u8(out, 0x6C),
        Ins::I32DivS => put_u8(out, 0x6D),
        Ins::I32RemS => put_u8(out, 0x6F),
        Ins::I32And => put_u8(out, 0x71),
        Ins::I32Or => put_u8(out, 0x72),
        Ins::I32Xor => put_u8(out, 0x73),
        Ins::I32Shl => put_u8(out, 0x74),
        Ins::I32ShrS => put_u8(out, 0x75),
        Ins::I32ShrU => put_u8(out, 0x76),
        Ins::I64Add => put_u8(out, 0x7C),
        Ins::I64Sub => put_u8(out, 0x7D),
        Ins::I64Mul => put_u8(out, 0x7E),
        Ins::I64DivS => put_u8(out, 0x7F),
        Ins::I64RemS => put_u8(out, 0x81),
        Ins::I64And => put_u8(out, 0x83),
        Ins::I64Or => put_u8(out, 0x84),
        Ins::I64Xor => put_u8(out, 0x85),
        Ins::I64Shl => put_u8(out, 0x86),
        Ins::I64ShrS => put_u8(out, 0x87),
        Ins::F32Neg => put_u8(out, 0x8C),
        Ins::F32Ceil => put_u8(out, 0x8D),
        Ins::F32Floor => put_u8(out, 0x8E),
        Ins::F32Trunc => put_u8(out, 0x8F),
        Ins::F32Nearest => put_u8(out, 0x90),
        Ins::F32Sqrt => put_u8(out, 0x91),
        Ins::F32Add => put_u8(out, 0x92),
        Ins::F32Sub => put_u8(out, 0x93),
        Ins::F32Mul => put_u8(out, 0x94),
        Ins::F32Div => put_u8(out, 0x95),
        Ins::F64Neg => put_u8(out, 0x9A),
        Ins::F64Ceil => put_u8(out, 0x9B),
        Ins::F64Floor => put_u8(out, 0x9C),
        Ins::F64Trunc => put_u8(out, 0x9D),
        Ins::F64Nearest => put_u8(out, 0x9E),
        Ins::F64Sqrt => put_u8(out, 0x9F),
        Ins::F64Add => put_u8(out, 0xA0),
        Ins::F64Sub => put_u8(out, 0xA1),
        Ins::F64Mul => put_u8(out, 0xA2),
        Ins::F64Div => put_u8(out, 0xA3),
        Ins::I32WrapI64 => put_u8(out, 0xA7),
        Ins::I32TruncF32S => put_u8(out, 0xA8),
        Ins::I32TruncF64S => put_u8(out, 0xAA),
        Ins::I64ExtendI32S => put_u8(out, 0xAC),
        Ins::I64TruncF32S => put_u8(out, 0xAE),
        Ins::I64TruncF64S => put_u8(out, 0xB0),
        Ins::I32TruncSatF32S => {
            put_u8(out, 0xFC);
            put_uleb(out, 0);
        }
        Ins::I32TruncSatF64S => {
            put_u8(out, 0xFC);
            put_uleb(out, 2);
        }
        Ins::I64TruncSatF32S => {
            put_u8(out, 0xFC);
            put_uleb(out, 4);
        }
        Ins::I64TruncSatF64S => {
            put_u8(out, 0xFC);
            put_uleb(out, 6);
        }
        Ins::F32ConvertI32S => put_u8(out, 0xB2),
        Ins::F32ConvertI64S => put_u8(out, 0xB4),
        Ins::F32DemoteF64 => put_u8(out, 0xB6),
        Ins::F64ConvertI32S => put_u8(out, 0xB7),
        Ins::F64ConvertI64S => put_u8(out, 0xB9),
        Ins::F64PromoteF32 => put_u8(out, 0xBB),
        Ins::I32ReinterpretF32 => put_u8(out, 0xBC),
        Ins::I64ReinterpretF64 => put_u8(out, 0xBD),
        Ins::F32ReinterpretI32 => put_u8(out, 0xBE),
        Ins::F64ReinterpretI64 => put_u8(out, 0xBF),
    }
}
pub fn emit_alloc(code: &mut Vec<u8>) {
    let mut body: Vec<u8> = Vec::new();
    crate::wasmenc::encode_ins(&mut body, Ins::GlobalGet(0));
    crate::wasmenc::encode_ins(&mut body, Ins::LocalGet(0));
    crate::wasmenc::encode_ins(&mut body, Ins::I32Add);
    crate::wasmenc::encode_ins(&mut body, Ins::I32Const(15));
    crate::wasmenc::encode_ins(&mut body, Ins::I32Add);
    crate::wasmenc::encode_ins(&mut body, Ins::I32Const(-16));
    crate::wasmenc::encode_ins(&mut body, Ins::I32And);
    crate::wasmenc::encode_ins(&mut body, Ins::LocalSet(1));
    crate::wasmenc::encode_ins(&mut body, Ins::LocalGet(0));
    crate::wasmenc::encode_ins(&mut body, Ins::I32Const(0));
    crate::wasmenc::encode_ins(&mut body, Ins::I32LtS);
    crate::wasmenc::encode_ins(&mut body, Ins::LocalGet(1));
    crate::wasmenc::encode_ins(&mut body, Ins::GlobalGet(0));
    crate::wasmenc::encode_ins(&mut body, Ins::I32LtU);
    crate::wasmenc::encode_ins(&mut body, Ins::I32Or);
    crate::wasmenc::encode_ins(&mut body, Ins::If(BT_EMPTY));
    crate::wasmenc::encode_ins(&mut body, Ins::Unreachable);
    crate::wasmenc::encode_ins(&mut body, Ins::End);
    crate::wasmenc::encode_ins(&mut body, Ins::LocalGet(1));
    crate::wasmenc::encode_ins(&mut body, Ins::I32Const(65535));
    crate::wasmenc::encode_ins(&mut body, Ins::I32Add);
    crate::wasmenc::encode_ins(&mut body, Ins::I32Const(16));
    crate::wasmenc::encode_ins(&mut body, Ins::I32ShrU);
    crate::wasmenc::encode_ins(&mut body, Ins::LocalSet(2));
    crate::wasmenc::encode_ins(&mut body, Ins::MemorySize);
    crate::wasmenc::encode_ins(&mut body, Ins::LocalSet(3));
    crate::wasmenc::encode_ins(&mut body, Ins::LocalGet(2));
    crate::wasmenc::encode_ins(&mut body, Ins::LocalGet(3));
    crate::wasmenc::encode_ins(&mut body, Ins::I32GtU);
    crate::wasmenc::encode_ins(&mut body, Ins::If(BT_EMPTY));
    crate::wasmenc::encode_ins(&mut body, Ins::LocalGet(2));
    crate::wasmenc::encode_ins(&mut body, Ins::LocalGet(3));
    crate::wasmenc::encode_ins(&mut body, Ins::I32Sub);
    crate::wasmenc::encode_ins(&mut body, Ins::MemoryGrow);
    crate::wasmenc::encode_ins(&mut body, Ins::I32Const(0));
    crate::wasmenc::encode_ins(&mut body, Ins::I32LtS);
    crate::wasmenc::encode_ins(&mut body, Ins::If(BT_EMPTY));
    crate::wasmenc::encode_ins(&mut body, Ins::Unreachable);
    crate::wasmenc::encode_ins(&mut body, Ins::End);
    crate::wasmenc::encode_ins(&mut body, Ins::End);
    crate::wasmenc::encode_ins(&mut body, Ins::GlobalGet(0));
    crate::wasmenc::encode_ins(&mut body, Ins::LocalGet(1));
    crate::wasmenc::encode_ins(&mut body, Ins::GlobalSet(0));
    crate::wasmenc::encode_ins(&mut body, Ins::End);
    let lt: Vec<u8> = vec![VAL_I32, VAL_I32, VAL_I32];
    crate::wasmenc::put_code_body(code, &lt, &body);
}

pub fn val(t: Ty) -> u8 {
    match t {
        Ty::I32 | Ty::Bool | Ty::Str | Ty::Unit | Ty::U8 => VAL_I32,
        Ty::I64 => VAL_I64,
        Ty::F32 => VAL_F32,
        Ty::F64 => VAL_F64,
    }
}

pub fn emit_str_eq(code: &mut Vec<u8>) {
    let mut body: Vec<u8> = Vec::new();
    crate::wasmenc::encode_ins(&mut body, Ins::LocalGet(1));
    crate::wasmenc::encode_ins(&mut body, Ins::LocalGet(3));
    crate::wasmenc::encode_ins(&mut body, Ins::I32Ne);
    crate::wasmenc::encode_ins(&mut body, Ins::If(BT_EMPTY));
    crate::wasmenc::encode_ins(&mut body, Ins::I32Const(0));
    crate::wasmenc::encode_ins(&mut body, Ins::Return);
    crate::wasmenc::encode_ins(&mut body, Ins::End);
    crate::wasmenc::encode_ins(&mut body, Ins::I32Const(0));
    crate::wasmenc::encode_ins(&mut body, Ins::LocalSet(4));
    crate::wasmenc::encode_ins(&mut body, Ins::Block(BT_EMPTY));
    crate::wasmenc::encode_ins(&mut body, Ins::Loop(BT_EMPTY));
    crate::wasmenc::encode_ins(&mut body, Ins::LocalGet(4));
    crate::wasmenc::encode_ins(&mut body, Ins::LocalGet(1));
    crate::wasmenc::encode_ins(&mut body, Ins::I32GeU);
    crate::wasmenc::encode_ins(&mut body, Ins::If(BT_EMPTY));
    crate::wasmenc::encode_ins(&mut body, Ins::I32Const(1));
    crate::wasmenc::encode_ins(&mut body, Ins::Return);
    crate::wasmenc::encode_ins(&mut body, Ins::End);
    crate::wasmenc::encode_ins(&mut body, Ins::LocalGet(0));
    crate::wasmenc::encode_ins(&mut body, Ins::LocalGet(4));
    crate::wasmenc::encode_ins(&mut body, Ins::I32Add);
    crate::wasmenc::encode_ins(&mut body, Ins::I32Load8U(0, 0));
    crate::wasmenc::encode_ins(&mut body, Ins::LocalGet(2));
    crate::wasmenc::encode_ins(&mut body, Ins::LocalGet(4));
    crate::wasmenc::encode_ins(&mut body, Ins::I32Add);
    crate::wasmenc::encode_ins(&mut body, Ins::I32Load8U(0, 0));
    crate::wasmenc::encode_ins(&mut body, Ins::I32Ne);
    crate::wasmenc::encode_ins(&mut body, Ins::If(BT_EMPTY));
    crate::wasmenc::encode_ins(&mut body, Ins::I32Const(0));
    crate::wasmenc::encode_ins(&mut body, Ins::Return);
    crate::wasmenc::encode_ins(&mut body, Ins::End);
    crate::wasmenc::encode_ins(&mut body, Ins::LocalGet(4));
    crate::wasmenc::encode_ins(&mut body, Ins::I32Const(1));
    crate::wasmenc::encode_ins(&mut body, Ins::I32Add);
    crate::wasmenc::encode_ins(&mut body, Ins::LocalSet(4));
    crate::wasmenc::encode_ins(&mut body, Ins::Br(0));
    crate::wasmenc::encode_ins(&mut body, Ins::End);
    crate::wasmenc::encode_ins(&mut body, Ins::End);
    crate::wasmenc::encode_ins(&mut body, Ins::I32Const(1));
    crate::wasmenc::encode_ins(&mut body, Ins::End);
    let lt: Vec<u8> = vec![VAL_I32];
    crate::wasmenc::put_code_body(code, &lt, &body);
}

pub fn emit_str_cmp(code: &mut Vec<u8>) {
    let mut body: Vec<u8> = Vec::new();
    crate::wasmenc::encode_ins(&mut body, Ins::LocalGet(1));
    crate::wasmenc::encode_ins(&mut body, Ins::LocalSet(7));
    crate::wasmenc::encode_ins(&mut body, Ins::LocalGet(3));
    crate::wasmenc::encode_ins(&mut body, Ins::LocalGet(7));
    crate::wasmenc::encode_ins(&mut body, Ins::I32LtU);
    crate::wasmenc::encode_ins(&mut body, Ins::If(BT_EMPTY));
    crate::wasmenc::encode_ins(&mut body, Ins::LocalGet(3));
    crate::wasmenc::encode_ins(&mut body, Ins::LocalSet(7));
    crate::wasmenc::encode_ins(&mut body, Ins::End);
    crate::wasmenc::encode_ins(&mut body, Ins::I32Const(0));
    crate::wasmenc::encode_ins(&mut body, Ins::LocalSet(4));
    crate::wasmenc::encode_ins(&mut body, Ins::Block(BT_EMPTY));
    crate::wasmenc::encode_ins(&mut body, Ins::Loop(BT_EMPTY));
    crate::wasmenc::encode_ins(&mut body, Ins::LocalGet(4));
    crate::wasmenc::encode_ins(&mut body, Ins::LocalGet(7));
    crate::wasmenc::encode_ins(&mut body, Ins::I32GeU);
    crate::wasmenc::encode_ins(&mut body, Ins::If(BT_EMPTY));
    crate::wasmenc::encode_ins(&mut body, Ins::LocalGet(1));
    crate::wasmenc::encode_ins(&mut body, Ins::LocalGet(3));
    crate::wasmenc::encode_ins(&mut body, Ins::I32LtU);
    crate::wasmenc::encode_ins(&mut body, Ins::If(BT_EMPTY));
    crate::wasmenc::encode_ins(&mut body, Ins::I32Const(-1));
    crate::wasmenc::encode_ins(&mut body, Ins::Return);
    crate::wasmenc::encode_ins(&mut body, Ins::End);
    crate::wasmenc::encode_ins(&mut body, Ins::LocalGet(1));
    crate::wasmenc::encode_ins(&mut body, Ins::LocalGet(3));
    crate::wasmenc::encode_ins(&mut body, Ins::I32GtU);
    crate::wasmenc::encode_ins(&mut body, Ins::If(BT_EMPTY));
    crate::wasmenc::encode_ins(&mut body, Ins::I32Const(1));
    crate::wasmenc::encode_ins(&mut body, Ins::Return);
    crate::wasmenc::encode_ins(&mut body, Ins::End);
    crate::wasmenc::encode_ins(&mut body, Ins::I32Const(0));
    crate::wasmenc::encode_ins(&mut body, Ins::Return);
    crate::wasmenc::encode_ins(&mut body, Ins::End);
    crate::wasmenc::encode_ins(&mut body, Ins::LocalGet(0));
    crate::wasmenc::encode_ins(&mut body, Ins::LocalGet(4));
    crate::wasmenc::encode_ins(&mut body, Ins::I32Add);
    crate::wasmenc::encode_ins(&mut body, Ins::I32Load8U(0, 0));
    crate::wasmenc::encode_ins(&mut body, Ins::LocalSet(5));
    crate::wasmenc::encode_ins(&mut body, Ins::LocalGet(2));
    crate::wasmenc::encode_ins(&mut body, Ins::LocalGet(4));
    crate::wasmenc::encode_ins(&mut body, Ins::I32Add);
    crate::wasmenc::encode_ins(&mut body, Ins::I32Load8U(0, 0));
    crate::wasmenc::encode_ins(&mut body, Ins::LocalSet(6));
    crate::wasmenc::encode_ins(&mut body, Ins::LocalGet(5));
    crate::wasmenc::encode_ins(&mut body, Ins::LocalGet(6));
    crate::wasmenc::encode_ins(&mut body, Ins::I32LtU);
    crate::wasmenc::encode_ins(&mut body, Ins::If(BT_EMPTY));
    crate::wasmenc::encode_ins(&mut body, Ins::I32Const(-1));
    crate::wasmenc::encode_ins(&mut body, Ins::Return);
    crate::wasmenc::encode_ins(&mut body, Ins::End);
    crate::wasmenc::encode_ins(&mut body, Ins::LocalGet(5));
    crate::wasmenc::encode_ins(&mut body, Ins::LocalGet(6));
    crate::wasmenc::encode_ins(&mut body, Ins::I32GtU);
    crate::wasmenc::encode_ins(&mut body, Ins::If(BT_EMPTY));
    crate::wasmenc::encode_ins(&mut body, Ins::I32Const(1));
    crate::wasmenc::encode_ins(&mut body, Ins::Return);
    crate::wasmenc::encode_ins(&mut body, Ins::End);
    crate::wasmenc::encode_ins(&mut body, Ins::LocalGet(4));
    crate::wasmenc::encode_ins(&mut body, Ins::I32Const(1));
    crate::wasmenc::encode_ins(&mut body, Ins::I32Add);
    crate::wasmenc::encode_ins(&mut body, Ins::LocalSet(4));
    crate::wasmenc::encode_ins(&mut body, Ins::Br(0));
    crate::wasmenc::encode_ins(&mut body, Ins::End);
    crate::wasmenc::encode_ins(&mut body, Ins::End);
    crate::wasmenc::encode_ins(&mut body, Ins::I32Const(0));
    crate::wasmenc::encode_ins(&mut body, Ins::End);
    let lt: Vec<u8> = vec![VAL_I32, VAL_I32, VAL_I32, VAL_I32];
    crate::wasmenc::put_code_body(code, &lt, &body);
}
