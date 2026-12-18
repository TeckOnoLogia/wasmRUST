use crate::ast::{BinOp, Ty, UnOp};
use std::mem;
use crate::wasmenc::{emit_alloc, emit_str_cmp, emit_str_eq, val};
use crate::ir::{IrArm, IrExpr, IrExprKind, IrFn, IrStmt};
use crate::typecheck::{MetaSeed, Program, TError, TFn};
use crate::wasmenc::{self, Ins, BT_EMPTY, VAL_I32, VAL_I64, VAL_F32, VAL_F64};

const HEAP_START_IR: i32 = 1024;
#[derive(Clone)]
pub struct VtEnt {
    pub data: String,
    pub addr: i32,
}
fn vt_name_idx(names: &Vec<String>, name: &String, kimp: usize) -> u32 {
    let mut i: usize = 0;
    while i < names.len() {
        if names[i] == *name {
            return (kimp + 2 + i) as u32;
        }
        i += 1;
    }
    0
}

pub struct LitPool {
    pub lits: Vec<String>,
    pub blob: Vec<u8>,
    pub offs: Vec<(String, i32, i32)>,
    pub vtabs: Vec<VtEnt>,
}

impl LitPool {
    pub fn new() -> LitPool {
        LitPool {
            lits: Vec::new(),
            blob: Vec::new(),
            offs: Vec::new(),
            vtabs: Vec::new(),
        }
    }

    pub fn add_fn(&mut self, ir: &IrFn, all_names: &Vec<String>, kimp: usize) {
        for st in ir.stmts.iter() {
            if let IrStmt::InitStr { lit, .. } = st {
                let mut found: bool = false;
                let mut i: usize = 0;
                while i < self.lits.len() {
                    if self.lits[i] == *lit {
                        found = true;
                    }
                    i += 1;
                }
                if !found {
                    self.lits.push(lit.clone());
                    let off: i32 = self.blob.len() as i32;
                    let mut blob: Vec<u8> = mem::take(&mut self.blob);
                    wasmenc::put_str_bytes(&mut blob, lit);
                    self.blob = blob;
                    self.offs.push((lit.clone(), HEAP_START_IR + off, lit.len() as i32));
                }
            }
        }
        for st in ir.stmts.iter() {
            if let IrStmt::InitVt { data, .. } = st {
                let mut found: bool = false;
                let mut i: usize = 0;
                while i < self.vtabs.len() {
                    let ent: VtEnt = self.vtabs[i].clone();
                    if ent.data == *data {
                        found = true;
                    }
                    i += 1;
                }
                if !found {
                    let mut wv: Vec<u32> = Vec::new();
                    let mut cur: String = String::new();
                    for ch in data.chars() {
                        if ch == '\u{1}' {
                            let w0: u32 = vt_name_idx(all_names, &cur, kimp);
                            wv.push(w0);
                            cur = String::new();
                        } else {
                            cur.push(ch);
                        }
                    }
                    if !cur.is_empty() {
                        let w1: u32 = vt_name_idx(all_names, &cur, kimp);
                        wv.push(w1);
                    }
                    while self.blob.len() % 4 != 0 {
                        self.blob.push(0);
                    }
                    let off: i32 = self.blob.len() as i32;
                    let mut blob0: Vec<u8> = mem::take(&mut self.blob);
                    let mut wi0: usize = 0;
                    while wi0 < wv.len() {
                        let w0: u32 = wv[wi0];
                        wasmenc::put_u8(&mut blob0, (w0 & 0xff) as u8);
                        wasmenc::put_u8(&mut blob0, ((w0 >> 8) & 0xff) as u8);
                        wasmenc::put_u8(&mut blob0, ((w0 >> 16) & 0xff) as u8);
                        wasmenc::put_u8(&mut blob0, ((w0 >> 24) & 0xff) as u8);
                        wi0 += 1;
                    }
                    self.blob = blob0;
                    self.vtabs.push(VtEnt {
                        data: data.clone(),
                        addr: HEAP_START_IR + off,
                    });
                }
            }
        }
    }

    pub fn sp_init(&self) -> i32 {
        (HEAP_START_IR + self.blob.len() as i32 + 15) & !15
    }
}

const MEM_PAGES_IR: u32 = 1024;
const HEAP_MAX_PAGES_IR: u32 = 65536;

const PARAM_BOX_SLOTS_IR: usize = crate::typecheck::PARAM_BOX_SLOTS;
const RET_BOX_SLOTS_IR: usize = 512;
const PARAM_TOTAL_MAX_IR: usize = 900;

#[derive(Clone)]
pub struct IrMeta {
    groups: Vec<u32>,
    boxed: Vec<bool>,
    boxed_ret: bool,
    rets: Vec<Ty>,
    params_wasm: Vec<Ty>,
    box_tys_flat: Vec<Ty>,
    box_tys_off: Vec<u32>,
}

fn meta_from_sig(params: &Vec<Ty>, pg: &Vec<u32>, rets: &Vec<Ty>) -> IrMeta {
    let mut groups: Vec<u32> = pg.clone();
    let mut sum: usize = 0;
    let mut gi: usize = 0;
    while gi < groups.len() {
        sum += groups[gi] as usize;
        gi += 1;
    }
    if groups.is_empty() || sum != params.len() {
        groups = vec![params.len() as u32];
    }
    let mut boxed: Vec<bool> = Vec::new();
    gi = 0;
    while gi < groups.len() {
        boxed.push(groups[gi] as usize > PARAM_BOX_SLOTS_IR);
        gi += 1;
    }
    let mut total: usize = 0;
    gi = 0;
    while gi < groups.len() {
        if boxed[gi] {
            total += 1;
        } else {
            total += groups[gi] as usize;
        }
        gi += 1;
    }
    while total > PARAM_TOTAL_MAX_IR {
        let mut big: usize = 0;
        let mut found: bool = false;
        gi = 0;
        while gi < groups.len() {
            if !boxed[gi] && groups[gi] as usize > big {
                big = groups[gi] as usize;
                found = true;
            }
            gi += 1;
        }
        if !found {
            break;
        }
        gi = 0;
        while gi < groups.len() {
            if !boxed[gi] && groups[gi] as usize == big {
                boxed[gi] = true;
                break;
            }
            gi += 1;
        }
        total = 0;
        gi = 0;
        while gi < groups.len() {
            if boxed[gi] {
                total += 1;
            } else {
                total += groups[gi] as usize;
            }
            gi += 1;
        }
    }
    let mut params_wasm: Vec<Ty> = Vec::new();
    gi = 0;
    let mut off: u32 = 0;
    while gi < groups.len() {
        if boxed[gi] {
            params_wasm.push(Ty::I32);
        } else {
            let mut j: u32 = 0;
            while j < groups[gi] {
                let pt: Ty = params[(off + j) as usize];
                params_wasm.push(pt);
                j += 1;
            }
        }
        off += groups[gi];
        gi += 1;
    }
    let mut box_tys_flat: Vec<Ty> = Vec::new();
    let mut box_tys_off: Vec<u32> = Vec::new();
    gi = 0;
    off = 0;
    while gi < groups.len() {
        box_tys_off.push(box_tys_flat.len() as u32);
        let gs: u32 = groups[gi];
        if boxed[gi] {
            let mut j: u32 = 0;
            while j < gs {
                let pt2: Ty = params[(off + j) as usize];
                box_tys_flat.push(pt2);
                j += 1;
            }
        }
        off += gs;
        gi += 1;
    }
    let boxed_ret: bool = rets.len() > RET_BOX_SLOTS_IR;
    IrMeta {
        groups,
        boxed,
        boxed_ret,
        rets: rets.clone(),
        params_wasm,
        box_tys_flat,
        box_tys_off,
    }
}

fn ir_meta_of(f: &TFn) -> IrMeta {
    meta_from_sig(&f.params, &f.param_groups, &f.rets)
}

fn val_ty(t: Ty) -> u8 {
    match t {
        Ty::I64 => VAL_I64,
        Ty::F32 => VAL_F32,
        Ty::F64 => VAL_F64,
        _ => VAL_I32,
    }
}

fn slot_bytes_ir(t: Ty) -> i32 {
    if t == Ty::I64 || t == Ty::F64 {
        8
    } else {
        4
    }
}

fn slot_ty_ir(t: Ty) -> Ty {
    if t == Ty::Str || t == Ty::U8 {
        return Ty::I32;
    }
    t
}

fn ret_off_ir(rets: &Vec<Ty>, idx: usize) -> i32 {
    let mut off: i32 = 0;
    let mut i: usize = 0;
    while i < idx {
        let t: Ty = rets[i];
        off += slot_bytes_ir(t);
        i += 1;
    }
    off
}

fn check_fn_sig(f: &TFn) -> Result<IrMeta, String> {
    let m = ir_meta_of(f);
    let np: usize = m.params_wasm.len() + if m.boxed_ret { 1 } else { 0 };
    let nr: usize = if m.boxed_ret { 0 } else { f.rets.len() };
    if np > 1000 || nr > 1000 {
        return Err(format!(
            "signatur-limit: {} params / {} rets nach boxing",
            np, nr
        ));
    }
    if f.locals.len() < f.params.len() {
        return Err(String::from("locals kleiner als params"));
    }
    Ok(m)
}

fn bin_ins(op: BinOp, operand: Ty) -> Result<Ins, String> {
    let mut ins: Ins = Ins::Unreachable;
    let mut ok: bool = false;
    if operand == Ty::I32 || operand == Ty::U8 {
        if op == BinOp::Add { ins = Ins::I32Add; ok = true; }
        else if op == BinOp::Sub { ins = Ins::I32Sub; ok = true; }
        else if op == BinOp::Mul { ins = Ins::I32Mul; ok = true; }
        else if op == BinOp::Div { ins = Ins::I32DivS; ok = true; }
        else if op == BinOp::Mod { ins = Ins::I32RemS; ok = true; }
        else if op == BinOp::Shl { ins = Ins::I32Shl; ok = true; }
        else if op == BinOp::Shr { ins = Ins::I32ShrS; ok = true; }
        else if op == BinOp::BitAnd { ins = Ins::I32And; ok = true; }
        else if op == BinOp::And { ins = Ins::I32And; ok = true; }
        else if op == BinOp::BitOr { ins = Ins::I32Or; ok = true; }
        else if op == BinOp::Or { ins = Ins::I32Or; ok = true; }
        else if op == BinOp::BitXor { ins = Ins::I32Xor; ok = true; }
        else if op == BinOp::Eq { ins = Ins::I32Eq; ok = true; }
        else if op == BinOp::Ne { ins = Ins::I32Ne; ok = true; }
        else if op == BinOp::Lt { ins = Ins::I32LtS; ok = true; }
        else if op == BinOp::Le { ins = Ins::I32LeS; ok = true; }
        else if op == BinOp::Gt { ins = Ins::I32GtS; ok = true; }
        else if op == BinOp::Ge { ins = Ins::I32GeS; ok = true; }
    } else if operand == Ty::Bool {
        if op == BinOp::Eq { ins = Ins::I32Eq; ok = true; }
        else if op == BinOp::Ne { ins = Ins::I32Ne; ok = true; }
        else if op == BinOp::And { ins = Ins::I32And; ok = true; }
        else if op == BinOp::Or { ins = Ins::I32Or; ok = true; }
    } else if operand == Ty::I64 {
        if op == BinOp::Add { ins = Ins::I64Add; ok = true; }
        else if op == BinOp::Sub { ins = Ins::I64Sub; ok = true; }
        else if op == BinOp::Mul { ins = Ins::I64Mul; ok = true; }
        else if op == BinOp::Div { ins = Ins::I64DivS; ok = true; }
        else if op == BinOp::Mod { ins = Ins::I64RemS; ok = true; }
        else if op == BinOp::Shl { ins = Ins::I64Shl; ok = true; }
        else if op == BinOp::Shr { ins = Ins::I64ShrS; ok = true; }
        else if op == BinOp::BitAnd { ins = Ins::I64And; ok = true; }
        else if op == BinOp::And { ins = Ins::I64And; ok = true; }
        else if op == BinOp::BitOr { ins = Ins::I64Or; ok = true; }
        else if op == BinOp::Or { ins = Ins::I64Or; ok = true; }
        else if op == BinOp::BitXor { ins = Ins::I64Xor; ok = true; }
        else if op == BinOp::Eq { ins = Ins::I64Eq; ok = true; }
        else if op == BinOp::Ne { ins = Ins::I64Ne; ok = true; }
        else if op == BinOp::Lt { ins = Ins::I64LtS; ok = true; }
        else if op == BinOp::Le { ins = Ins::I64LeS; ok = true; }
        else if op == BinOp::Gt { ins = Ins::I64GtS; ok = true; }
        else if op == BinOp::Ge { ins = Ins::I64GeS; ok = true; }
    } else if operand == Ty::F32 {
        if op == BinOp::Add { ins = Ins::F32Add; ok = true; }
        else if op == BinOp::Sub { ins = Ins::F32Sub; ok = true; }
        else if op == BinOp::Mul { ins = Ins::F32Mul; ok = true; }
        else if op == BinOp::Div { ins = Ins::F32Div; ok = true; }
        else if op == BinOp::Eq { ins = Ins::F32Eq; ok = true; }
        else if op == BinOp::Ne { ins = Ins::F32Ne; ok = true; }
        else if op == BinOp::Lt { ins = Ins::F32Lt; ok = true; }
        else if op == BinOp::Le { ins = Ins::F32Le; ok = true; }
        else if op == BinOp::Gt { ins = Ins::F32Gt; ok = true; }
        else if op == BinOp::Ge { ins = Ins::F32Ge; ok = true; }
    } else if operand == Ty::F64 {
        if op == BinOp::Add { ins = Ins::F64Add; ok = true; }
        else if op == BinOp::Sub { ins = Ins::F64Sub; ok = true; }
        else if op == BinOp::Mul { ins = Ins::F64Mul; ok = true; }
        else if op == BinOp::Div { ins = Ins::F64Div; ok = true; }
        else if op == BinOp::Eq { ins = Ins::F64Eq; ok = true; }
        else if op == BinOp::Ne { ins = Ins::F64Ne; ok = true; }
        else if op == BinOp::Lt { ins = Ins::F64Lt; ok = true; }
        else if op == BinOp::Le { ins = Ins::F64Le; ok = true; }
        else if op == BinOp::Gt { ins = Ins::F64Gt; ok = true; }
        else if op == BinOp::Ge { ins = Ins::F64Ge; ok = true; }
    }
    if ok {
        return Ok(ins);
    }
    Err(String::from("binär-operator auf diesem typ nicht unterstützt"))
}

struct CastRes {
    ok: bool,
    ins: Ins,
}

fn im_float_op(kind: u32, ty: Ty) -> Ins {
    if kind == 0 {
        if ty == Ty::F32 {
            return Ins::F32Sqrt;
        }
        return Ins::F64Sqrt;
    }
    if kind == 1 {
        if ty == Ty::F32 {
            return Ins::F32Floor;
        }
        return Ins::F64Floor;
    }
    if kind == 2 {
        if ty == Ty::F32 {
            return Ins::F32Ceil;
        }
        return Ins::F64Ceil;
    }
    if kind == 3 {
        if ty == Ty::F32 {
            return Ins::F32Trunc;
        }
        return Ins::F64Trunc;
    }
    if ty == Ty::F32 {
        return Ins::F32Nearest;
    }
    Ins::F64Nearest
}

fn ir_cast_ins(from: Ty, to: Ty) -> CastRes {
    let mut f0: Ty = from;
    let mut t0: Ty = to;
    if f0 == Ty::U8 || f0 == Ty::Bool || f0 == Ty::Str {
        f0 = Ty::I32;
    }
    if t0 == Ty::U8 || t0 == Ty::Bool || t0 == Ty::Str {
        t0 = Ty::I32;
    }
    if f0 == t0 {
        return CastRes { ok: false, ins: Ins::Unreachable };
    }
    if f0 == Ty::I32 && t0 == Ty::I64 {
        return CastRes { ok: true, ins: Ins::I64ExtendI32S };
    }
    if f0 == Ty::I64 && t0 == Ty::I32 {
        return CastRes { ok: true, ins: Ins::I32WrapI64 };
    }
    if f0 == Ty::I32 && t0 == Ty::F32 {
        return CastRes { ok: true, ins: Ins::F32ConvertI32S };
    }
    if f0 == Ty::I32 && t0 == Ty::F64 {
        return CastRes { ok: true, ins: Ins::F64ConvertI32S };
    }
    if f0 == Ty::I64 && t0 == Ty::F32 {
        return CastRes { ok: true, ins: Ins::F32ConvertI64S };
    }
    if f0 == Ty::I64 && t0 == Ty::F64 {
        return CastRes { ok: true, ins: Ins::F64ConvertI64S };
    }
    if f0 == Ty::F32 && t0 == Ty::I32 {
        return CastRes { ok: true, ins: Ins::I32TruncSatF32S };
    }
    if f0 == Ty::F32 && t0 == Ty::I64 {
        return CastRes { ok: true, ins: Ins::I64TruncSatF32S };
    }
    if f0 == Ty::F64 && t0 == Ty::I32 {
        return CastRes { ok: true, ins: Ins::I32TruncSatF64S };
    }
    if f0 == Ty::F64 && t0 == Ty::I64 {
        return CastRes { ok: true, ins: Ins::I64TruncSatF64S };
    }
    if f0 == Ty::F32 && t0 == Ty::F64 {
        return CastRes { ok: true, ins: Ins::F64PromoteF32 };
    }
    if f0 == Ty::F64 && t0 == Ty::F32 {
        return CastRes { ok: true, ins: Ins::F32DemoteF64 };
    }
    CastRes { ok: false, ins: Ins::Unreachable }
}

fn ir_elem_bytes(elem: Ty) -> i32 {
    if elem == Ty::U8 {
        1
    } else if elem == Ty::I64 || elem == Ty::F64 {
        8
    } else if elem == Ty::Str {
        12
    } else {
        4
    }
}

fn ir_elem_align(elem: Ty) -> u32 {
    if elem == Ty::U8 {
        0
    } else if elem == Ty::I64 || elem == Ty::F64 {
        3
    } else {
        2
    }
}

struct IrEm<'a> {
    exprs: &'a Vec<IrExpr>,
    stmts: &'a Vec<IrStmt>,
    lit_off: &'a Vec<(String, i32, i32)>,
    vt_off: &'a Vec<VtEnt>,
    slot_map: &'a Vec<u32>,
    metas: &'a Vec<IrMeta>,
    out_ptr: u32,
    boxed_ret: bool,
    ret_n: usize,
    ret_tys: Vec<Ty>,
    scratch_base: u32,
    scratch_next: usize,
    local_count: u32,
    ctrl: Vec<bool>,
    body: Vec<u8>,
    name: &'a str,
    str_cmp_idx: u32,
    alloc_idx: u32,
    imports: &'a Vec<crate::ast::ImportDecl>,
}

impl<'a> IrEm<'a> {
    fn fnptr_type_index(&self, ats: &Vec<Ty>, rets: &Vec<Ty>) -> Option<u32> {
        let mut mi: usize = 0;
        while mi < self.metas.len() {
            let m: &IrMeta = &self.metas[mi];
            if !m.boxed_ret && m.params_wasm.len() == ats.len() && m.rets.len() == rets.len() {
                let mut ok: bool = true;
                let mut j: usize = 0;
                while j < ats.len() {
                    let pa: Ty = m.params_wasm[j];
                    let aa: Ty = ats[j];
                    if pa != aa {
                        ok = false;
                    }
                    j += 1;
                }
                j = 0;
                while j < rets.len() {
                    let mr: Ty = m.rets[j];
                    let rr: Ty = rets[j];
                    if mr != rr {
                        ok = false;
                    }
                    j += 1;
                }
                if ok {
                    return Some(3 + mi as u32);
                }
            }
            mi += 1;
        }
        let mut ij: usize = 0;
        while ij < self.imports.len() {
            let im: crate::ast::ImportDecl = self.imports[ij].clone();
            let ips: Vec<Ty> = im.params.clone();
            let mut ok2: bool = ips.len() == ats.len();
            let mut rr: usize = 0;
            if im.ret != Ty::Unit {
                rr = 1;
            }
            if rr != rets.len() {
                ok2 = false;
            }
            let mut j2: usize = 0;
            while ok2 && j2 < ips.len() {
                let pp0: Ty = ips[j2];
                let aa0: Ty = ats[j2];
                if pp0 != aa0 {
                    ok2 = false;
                }
                j2 += 1;
            }
            if ok2 && rr == 1 {
                let rt0: Ty = rets[0];
                if im.ret != rt0 {
                    ok2 = false;
                }
            }
            if ok2 {
                return Some(3 + self.metas.len() as u32 + ij as u32);
            }
            ij += 1;
        }
        None
    }

    fn call_idx(&self, f: u32) -> u32 {
        if f == crate::typecheck::BUILTIN_STR_CMP_IDX {
            return self.str_cmp_idx;
        }
        if f == crate::typecheck::BUILTIN_ALLOC_IDX {
            return self.alloc_idx;
        }
        if f == 1 {
            return self.alloc_idx + 1;
        }
        if f >= crate::typecheck::BUILTIN_IMPORT_IDX {
            return f - crate::typecheck::BUILTIN_IMPORT_IDX;
        }
        f + self.alloc_idx
    }

    fn ins(&mut self, i: Ins) {
        match i {
            Ins::LocalGet(n) | Ins::LocalSet(n) => {
                if n >= self.local_count {
                    panic!("ir-emit {}: local {} >= {}", self.name, n, self.local_count);
                }
            }
            _ => {}
        }
        let mut b: Vec<u8> = mem::take(&mut self.body);
        wasmenc::encode_ins(&mut b, i);
        self.body = b;
    }

    #[allow(unused_assignments)]
    fn sl(&self, s: u32) -> u32 {
        let mut out: u32 = s;
        if (s as usize) < self.slot_map.len() {
            let sm: u32 = self.slot_map[s as usize];
            out = sm;
        } else if s >= self.scratch_base && s < self.local_count {
            out = s;
        } else {
            panic!(
                "ir-emit {}: unmapped slot {} (slot_map {}, scratch {}, local {})",
                self.name,
                s,
                self.slot_map.len(),
                self.scratch_base,
                self.local_count
            );
        }
        out
    }

    fn lg(&self, s: u32) -> Ins {
        Ins::LocalGet(self.sl(s))
    }

    fn ls(&self, s: u32) -> Ins {
        Ins::LocalSet(self.sl(s))
    }

    fn lget(&mut self, s: u32) {
        let i: Ins = self.lg(s);
        self.ins(i);
    }

    fn lset(&mut self, s: u32) {
        let i: Ins = self.ls(s);
        self.ins(i);
    }

    fn ctrl_pop(&mut self) {
        let n: usize = self.ctrl.len();
        if n > 0 {
            self.ctrl.truncate(n - 1);
        }
    }

    fn scratch_push(&mut self) -> u32 {
        let s: u32 = self.scratch_base + self.scratch_next as u32;
        self.scratch_next += 1;
        s
    }

    fn push_addr(&mut self, slot: u32, off: i32) {
        self.ins(Ins::LocalGet(slot));
        if off != 0 {
            self.ins(Ins::I32Const(off));
            self.ins(Ins::I32Add);
        }
    }

    fn callee_exists(&self, func: u32) -> bool {
        if func >= 2 {
            let i: usize = (func - 2) as usize;
            if i < self.metas.len() {
                return true;
            }
        }
        false
    }

    fn callee_meta2(&self, func: u32) -> IrMeta {
        if func >= 2 {
            let i: usize = (func - 2) as usize;
            if i < self.metas.len() {
                let m: IrMeta = self.metas[i].clone();
                return m;
            }
        }
        IrMeta {
            groups: Vec::new(),
            boxed: Vec::new(),
            boxed_ret: false,
            rets: Vec::new(),
            params_wasm: Vec::new(),
            box_tys_flat: Vec::new(),
            box_tys_off: Vec::new(),
        }
    }

    fn emit_call_args(&mut self, meta: &IrMeta, args: &Vec<u32>) -> Result<(), String> {
        let mut gi: usize = 0;
        let mut ai: usize = 0;
        while gi < meta.groups.len() {
            let gs: usize = meta.groups[gi] as usize;
            if meta.boxed[gi] {
                let mut rng_base: u32 = 0;
                let mut is_rng: bool = false;
                if ai < args.len() {
                    let eid0: u32 = args[ai];
                    let en0: IrExpr = self.exprs[eid0 as usize].clone();
                    match en0.kind {
                        IrExprKind::SlotRange { base, len } => {
                            if len as usize == gs {
                                is_rng = true;
                                rng_base = base;
                            };
                        }
                        _ => {}
                    }
                }
                if is_rng {
                    let mut size: i32 = 0;
                    let mut j: usize = 0;
                    while j < gs {
                        let t: Ty = meta.box_tys_flat[(meta.box_tys_off[gi] + j as u32) as usize];
                        size += slot_bytes_ir(t);
                        j += 1;
                    }
                    let sc: u32 = self.scratch_push();
                    self.ins(Ins::I32Const(size));
                    self.ins(Ins::Call(self.alloc_idx));
                    self.lset(sc);
                    let mut off: i32 = 0;
                    j = 0;
                    while j < gs {
                        let t: Ty = meta.box_tys_flat[(meta.box_tys_off[gi] + j as u32) as usize];
                        self.push_addr(sc, off);
                        self.lget(rng_base + j as u32);
                        let st_t: Ty = slot_ty_ir(t);
                        self.ins_store(st_t, 0);
                        off += slot_bytes_ir(t);
                        j += 1;
                    }
                    self.lget(sc);
                    ai += 1;
                    gi += 1;
                    continue;
                }
                let mut size: i32 = 0;
                let mut j: usize = 0;
                while j < gs {
                    if ai + j >= args.len() {
                        return Err(format!(
                            "ir-emit {}: boxed-call argument {} fehlt",
                            self.name,
                            ai + j
                        ));
                    }
                    let eid: u32 = args[ai + j];
                    let en: &IrExpr = &self.exprs[eid as usize];
                    let at: Ty = en.ty;
                    size += slot_bytes_ir(at);
                    j += 1;
                }
                let sc: u32 = self.scratch_push();
                self.ins(Ins::I32Const(size));
                self.ins(Ins::Call(self.alloc_idx));
                self.lset(sc);
                let mut off: i32 = 0;
                j = 0;
                while j < gs {
                    let a: u32 = args[ai + j];
                    let en: &IrExpr = &self.exprs[a as usize];
                    let t: Ty = en.ty;
                    self.push_addr(sc, off);
                    self.expr(a)?;
                    let st: Ty = slot_ty_ir(t);
                    self.ins_store(st, 0);
                    off += slot_bytes_ir(t);
                    j += 1;
                }
                self.lget(sc);
            } else {
                let mut rng_u: bool = false;
                let mut rng_base_u: u32 = 0;
                if ai < args.len() {
                    let eid_u: u32 = args[ai];
                    let en_u: IrExpr = self.exprs[eid_u as usize].clone();
                    match en_u.kind {
                        IrExprKind::SlotRange { base, len } => {
                            if len as usize == gs {
                                rng_u = true;
                                rng_base_u = base;
                            };
                        }
                        _ => {}
                    }
                }
                if rng_u {
                    let mut j: usize = 0;
                    while j < gs {
                        self.lget(rng_base_u + j as u32);
                        j += 1;
                    }
                    ai += 1;
                    gi += 1;
                    continue;
                }
                let mut j: usize = 0;
                while j < gs {
                    if ai + j >= args.len() {
                        return Err(format!(
                            "ir-emit {}: call argument {} fehlt",
                            self.name,
                            ai + j
                        ));
                    }
                    self.expr(args[ai + j])?;
                    j += 1;
                }
            }
            ai += gs;
            gi += 1;
        }
        Ok(())
    }

    fn emit_mut_back_buf(
        &mut self,
        meta: &IrMeta,
        sc: u32,
        n: u32,
        mut_back: &Vec<(u32, Vec<Ty>)>,
    ) {
        let mut gidx: usize = n as usize;
        for (b, slots) in mut_back.iter() {
            let mut sj: usize = 0;
            while sj < slots.len() {
                let ty: Ty = meta.rets[gidx];
                let off: i32 = ret_off_ir(&meta.rets, gidx);
                self.push_addr(sc, off);
                let st: Ty = slot_ty_ir(ty);
                self.ins_load(st, 0);
                self.lset(b + sj as u32);
                gidx += 1;
                sj += 1;
            }
        }
    }

    fn load_at_slot(&mut self, sc: u32, off: i32, ty: Ty) {
        self.push_addr(sc, off);
        let st: Ty = slot_ty_ir(ty);
        self.ins_load(st, 0);
    }

    fn ins_load(&mut self, elem: Ty, off: u32) {
        let a: u32 = ir_elem_align(elem);
        if elem == Ty::U8 {
            self.ins(Ins::I32Load8U(a, off));
        } else if elem == Ty::I32 || elem == Ty::Bool || elem == Ty::Str {
            self.ins(Ins::I32Load(a, off));
        } else if elem == Ty::I64 {
            self.ins(Ins::I64Load(a, off));
        } else if elem == Ty::F32 {
            self.ins(Ins::F32Load(a, off));
        } else if elem == Ty::F64 {
            self.ins(Ins::F64Load(a, off));
        }
    }

    fn ins_store(&mut self, elem: Ty, off: u32) {
        let a: u32 = ir_elem_align(elem);
        if elem == Ty::U8 {
            self.ins(Ins::I32Store8(a, off));
        } else if elem == Ty::I32 || elem == Ty::Bool || elem == Ty::Str {
            self.ins(Ins::I32Store(a, off));
        } else if elem == Ty::I64 {
            self.ins(Ins::I64Store(a, off));
        } else if elem == Ty::F32 {
            self.ins(Ins::F32Store(a, off));
        } else if elem == Ty::F64 {
            self.ins(Ins::F64Store(a, off));
        }
    }

    fn bounds_begin(&mut self, base: u32, idx: u32, ty: Ty) -> Result<u32, String> {
        let sc: u32 = self.scratch_push();
        self.expr(idx)?;
        self.lset(sc);
        self.lget(sc);
        self.ins(Ins::I32Const(0));
        self.ins(Ins::I32LtS);
        self.lget(sc);
        self.lget(base + 1);
        self.ins(Ins::I32GeS);
        self.ins(Ins::I32Or);
        self.ins(Ins::If(val_ty(ty)));
        self.ins(Ins::Unreachable);
        self.ins(Ins::Else);
        Ok(sc)
    }

    fn bounds_end(&mut self, saved: usize) {
        self.ins(Ins::End);
        self.scratch_next = saved;
    }

    fn emit_addr(&mut self, base: u32, idx: u32, elem: Ty) -> Result<(), String> {
        self.lget(base);
        self.expr(idx)?;
        let eb: i32 = ir_elem_bytes(elem);
        if eb != 1 {
            self.ins(Ins::I32Const(eb));
            self.ins(Ins::I32Mul);
        }
        self.ins(Ins::I32Add);
        Ok(())
    }

    fn emit_mut_back(&mut self, mut_back: &Vec<(u32, Vec<Ty>)>) {
        let mut mbi: usize = mut_back.len();
        while mbi > 0 {
            mbi -= 1;
            let b: u32 = mut_back[mbi].0;
            let mut sj: usize = mut_back[mbi].1.len();
            while sj > 0 {
                sj -= 1;
                self.lset(b + sj as u32);
            }
        }
    }

    fn emit_addr_slot(&mut self, base: u32, idx_slot: u32, elem: Ty) {
        self.lget(base);
        self.lget(idx_slot);
        let eb: i32 = ir_elem_bytes(elem);
        if eb != 1 {
            self.ins(Ins::I32Const(eb));
            self.ins(Ins::I32Mul);
        }
        self.ins(Ins::I32Add);
    }

    fn emit_addr_stride(&mut self, base: u32, idx: u32, stride: u32) -> Result<(), String> {
        self.lget(base);
        self.expr(idx)?;
        self.ins(Ins::I32Const(stride as i32));
        self.ins(Ins::I32Mul);
        self.ins(Ins::I32Add);
        Ok(())
    }

    fn emit_grow(&mut self, base: u32, scratch: u32, bytes: i32) {
        self.lget(base + 1);
        self.lget(base + 2);
        self.ins(Ins::I32GeS);
        self.ins(Ins::If(BT_EMPTY));
        self.lget(base + 2);
        self.ins(Ins::I32Const(2));
        self.ins(Ins::I32Mul);
        self.ins(Ins::I32Const(1));
        self.ins(Ins::I32Add);
        self.lset(scratch + 1);
        self.lget(scratch + 1);
        self.ins(Ins::I32Const(bytes));
        self.ins(Ins::I32Mul);
        self.ins(Ins::Call(self.alloc_idx));
        self.lset(scratch);
        self.lget(scratch);
        self.lget(base);
        self.lget(base + 1);
        self.ins(Ins::I32Const(bytes));
        self.ins(Ins::I32Mul);
        self.ins(Ins::MemoryCopy);
        self.lget(scratch);
        self.lset(base);
        self.lget(scratch + 1);
        self.lset(base + 2);
        self.ins(Ins::End);
    }

    fn goto_loop(&self, exit: bool) -> Result<u32, String> {
        let mut idx: Option<usize> = None;
        let mut ci: usize = 0;
        while ci < self.ctrl.len() {
            if self.ctrl[ci] {
                idx = Some(ci);
            }
            ci += 1;
        }
        let pos = match idx {
            Some(v) => v,
            None => return Err(String::from("break/continue außerhalb einer schleife")),
        };
        let depth = (self.ctrl.len() - 1 - pos) as u32;
        Ok(if exit { depth + 1 } else { depth })
    }

    fn if_val_ty(&self, ty: Ty, then_has: bool, then_id: u32, else_has: bool, else_id: u32) -> Ty {
        if ty != Ty::Unit {
            return ty;
        }
        if then_has && (then_id as usize) < self.exprs.len() {
            let en: &IrExpr = &self.exprs[then_id as usize];
            let t: Ty = en.ty;
            if t != Ty::Unit {
                return t;
            }
        }
        if else_has && (else_id as usize) < self.exprs.len() {
            let en: &IrExpr = &self.exprs[else_id as usize];
            let t: Ty = en.ty;
            if t != Ty::Unit {
                return t;
            }
        }
        Ty::Unit
    }

    fn match_ir(
        &mut self,
        base: u32,
        arms: &Vec<IrArm>,
        wild_body: &Vec<u32>,
        wild_has: bool,
        _i: usize,
    ) -> Result<(), String> {
        self.ins(Ins::Block(BT_EMPTY));
        self.ctrl.push(false);
        let mblock: usize = self.ctrl.len() - 1;
        for arm in arms.iter() {
            for s in arm.pre.iter() {
                self.stmt(*s)?;
            }
            self.lget(base);
            self.ins(Ins::I32Const(arm.tag as i32));
            self.ins(Ins::I32Eq);
            if arm.has_inner {
                self.lget(base + arm.inner_off);
                self.ins(Ins::I32Const(arm.inner_tag as i32));
                self.ins(Ins::I32Eq);
                self.ins(Ins::I32And);
            }
            self.ins(Ins::If(BT_EMPTY));
            self.ctrl.push(false);
            for (bind, src) in arm.binds.iter() {
                self.lget(*src);
                self.lset(*bind);
            }
            if arm.guard_has {
                self.expr(arm.guard)?;
                self.ins(Ins::If(BT_EMPTY));
                self.ctrl.push(false);
                for s in arm.body.iter() {
                    self.stmt(*s)?;
                }
                let d: u32 = (self.ctrl.len() - 1 - mblock) as u32;
                self.ins(Ins::Br(d));
                self.ins(Ins::End);
                self.ctrl_pop();
            } else {
                for s in arm.body.iter() {
                    self.stmt(*s)?;
                }
                let d: u32 = (self.ctrl.len() - 1 - mblock) as u32;
                self.ins(Ins::Br(d));
            }
            self.ins(Ins::End);
            self.ctrl_pop();
        }
        if wild_has {
            for s in wild_body.iter() {
                self.stmt(*s)?;
            }
        }
        self.ins(Ins::End);
        self.ctrl_pop();
        Ok(())
    }

    fn block_diverges(&self, ids: &Vec<u32>) -> bool {
        let mut i: usize = 0;
        while i < ids.len() {
            let id: u32 = ids[i];
            if id as usize >= self.stmts.len() {
                return false;
            }
            let st: &IrStmt = &self.stmts[id as usize];
            let term: bool = match st {
                IrStmt::Return { .. } | IrStmt::MultiReturn(_) | IrStmt::Break | IrStmt::Continue => {
                    true
                }
                IrStmt::Void(e) | IrStmt::Drop(e) => self.expr_diverges(*e),
                _ => false,
            };
            if term {
                return true;
            }
            i += 1;
        }
        false
    }

    fn expr_diverges(&self, id: u32) -> bool {
        if id as usize >= self.exprs.len() {
            return false;
        }
        let e: &IrExpr = &self.exprs[id as usize];
        match &e.kind {
            IrExprKind::Unreachable => true,
            IrExprKind::If {
                then_block,
                then_val,
                then_has,
                else_block,
                else_val,
                else_has,
                ..
            } => {
                let td: bool = self.block_diverges(then_block)
                    || (*then_has && self.expr_diverges(*then_val));
                let ed: bool = self.block_diverges(else_block)
                    || (*else_has && self.expr_diverges(*else_val));
                td && ed
            }
            _ => false,
        }
    }

    fn expr_pushes(&self, id: u32) -> i64 {
        if id as usize >= self.exprs.len() {
            return 0;
        }
        let e: &IrExpr = &self.exprs[id as usize];
        match &e.kind {
            IrExprKind::Unit | IrExprKind::Unreachable => 0 as i64,
            IrExprKind::SlotRange { len, .. } => *len as i64,
            IrExprKind::Call { rets, .. } => rets.len() as i64,
            IrExprKind::If {
                then_has,
                then_val,
                else_has,
                else_val,
                ..
            } => {
                let vty = self.if_val_ty(e.ty, *then_has, *then_val, *else_has, *else_val);
                if vty == Ty::Unit {
                    0 as i64
                } else {
                    1 as i64
                }
            }
            _ => 1 as i64,
        }
    }

    fn expr(&mut self, id: u32) -> Result<(), String> {
        if id as usize >= self.exprs.len() {
            return Err(format!(
                "ir-emit {}: expr-id {} außerhalb der arena ({})",
                self.name,
                id,
                self.exprs.len()
            ));
        }
        let node: IrExpr = self.exprs[id as usize].clone();
        match node.kind {
            IrExprKind::IntLit(v) => {
                if node.ty == Ty::I32 || node.ty == Ty::U8 {
                    self.ins(Ins::I32Const(v as i32));
                } else if node.ty == Ty::I64 {
                    self.ins(Ins::I64Const(v));
                } else {
                    return Err(String::from("int-literal mit nicht unterstütztem typ"));
                }
            }
            IrExprKind::FloatLit(v) => {
                if node.ty == Ty::F32 {
                    self.ins(Ins::F32Const(crate::bits::f32_bits(v as f32)));
                } else if node.ty == Ty::F64 {
                    self.ins(Ins::F64Const(crate::bits::f64_bits(v)));
                } else {
                    return Err(String::from("float-literal mit nicht unterstütztem typ"));
                }
            }
            IrExprKind::BoolLit(b) => {
                self.ins(Ins::I32Const(if b { 1 } else { 0 }));
            }
            IrExprKind::Var { slot } => {
                self.lget(slot);
            }
            IrExprKind::GlobalGet { gidx } => {
                self.ins(Ins::GlobalGet(gidx + 1));
            }
            IrExprKind::FieldGet { base, field } => {
                self.lget(base + field);
            }
            IrExprKind::Unary { op, expr } => {
                self.expr(expr)?;
                if op == UnOp::Not {
                    if node.ty == Ty::Bool {
                        self.ins(Ins::I32Eqz);
                    } else if node.ty == Ty::I32 {
                        self.ins(Ins::I32Const(-1));
                        self.ins(Ins::I32Xor);
                    } else if node.ty == Ty::I64 {
                        self.ins(Ins::I64Const(-1));
                        self.ins(Ins::I64Xor);
                    } else {
                        return Err(String::from("not auf diesem typ nicht unterstützt"));
                    }
                } else if node.ty == Ty::F32 {
                    self.ins(Ins::F32Neg);
                } else if node.ty == Ty::F64 {
                    self.ins(Ins::F64Neg);
                } else if node.ty == Ty::I32 {
                    self.ins(Ins::I32Const(-1));
                    self.ins(Ins::I32Mul);
                } else if node.ty == Ty::I64 {
                    self.ins(Ins::I64Const(-1));
                    self.ins(Ins::I64Mul);
                } else {
                    return Err(String::from("neg auf diesem typ nicht unterstützt"));
                }
            }
            IrExprKind::Bin {
                op,
                operand,
                lhs,
                rhs,
            } => {
                if (op == BinOp::And || op == BinOp::Or) && operand == Ty::Bool {
                    self.expr(lhs)?;
                    self.ins(Ins::If(VAL_I32));
                    if op == BinOp::And {
                        self.expr(rhs)?;
                    } else {
                        self.ins(Ins::I32Const(1));
                    }
                    self.ins(Ins::Else);
                    if op == BinOp::And {
                        self.ins(Ins::I32Const(0));
                    } else {
                        self.expr(rhs)?;
                    }
                    self.ins(Ins::End);
                } else {
                    self.expr(lhs)?;
                    self.expr(rhs)?;
                    let bi: Ins = bin_ins(op, operand)?;
                    self.ins(bi);
                }
            }
            IrExprKind::Call {
                func,
                rets,
                args,
                mut_back,
            } => {
                if func == crate::typecheck::BUILTIN_FNPTR_IDX {
                    let n: usize = args.len();
                    if n == 0 {
                        return Err(format!(
                            "ir-emit: fnptr-aufruf ohne index (fn '{}')",
                            self.name
                        ));
                    }
                    let mut ats: Vec<Ty> = Vec::new();
                    let mut ai: usize = 0;
                    while ai + 1 < n {
                        let a: u32 = args[ai];
                        self.expr(a)?;
                        let ie: &IrExpr = &self.exprs[a as usize];
                        ats.push(ie.ty);
                        ai += 1;
                    }
                    let ia: u32 = args[n - 1];
                    self.expr(ia)?;
                    let tixo: Option<u32> = self.fnptr_type_index(&ats, &rets);
                    if let Some(tix) = tixo {
                        self.ins(Ins::CallIndirect(tix, 0));
                    } else {
                        return Err(format!(
                            "ir-emit: keine call_indirect-signatur (fn '{}')",
                            self.name
                        ));
                    }
                } else {
                let sb: usize = self.scratch_next;
                if self.callee_exists(func) {
                    let meta: IrMeta = self.callee_meta2(func);
                    let mut sc: u32 = 0;
                    let boxed: bool = meta.boxed_ret;
                    if boxed {
                        sc = self.scratch_push();
                        let total: i32 = ret_off_ir(&meta.rets, meta.rets.len());
                        self.ins(Ins::I32Const(total));
                        self.ins(Ins::Call(self.alloc_idx));
                        self.lset(sc);
                    }
                    self.emit_call_args(&meta, &args)?;
                    if boxed {
                        self.lget(sc);
                    }
                    self.ins(Ins::Call(self.call_idx(func)));
                    if boxed {
                        self.emit_mut_back_buf(&meta, sc, rets.len() as u32, &mut_back);
                        let mut ri: usize = 0;
                        while ri < rets.len() {
                            let ty: Ty = meta.rets[ri];
                            let off: i32 = ret_off_ir(&meta.rets, ri);
                            self.load_at_slot(sc, off, ty);
                            ri += 1;
                        }
                    } else if !mut_back.is_empty() {
                        self.emit_mut_back(&mut_back);
                    }
                } else {
                    for a in args.iter() {
                        self.expr(*a)?;
                    }
                    self.ins(Ins::Call(self.call_idx(func)));
                }
                self.scratch_next = sb;
                }
            }
            IrExprKind::Cast { expr } => {
                let en: &IrExpr = &self.exprs[expr as usize];
                let from: Ty = en.ty;
                self.expr(expr)?;
                let cr: CastRes = ir_cast_ins(from, node.ty);
                if cr.ok {
                    let ci: Ins = cr.ins;
                    self.ins(ci);
                }
            }
            IrExprKind::Bits { ty, expr } => {
                self.expr(expr)?;
                if ty == Ty::I32 {
                    self.ins(Ins::I32ReinterpretF32);
                } else if ty == Ty::I64 {
                    self.ins(Ins::I64ReinterpretF64);
                } else if ty == Ty::F32 {
                    self.ins(Ins::F32ReinterpretI32);
                } else {
                    self.ins(Ins::F64ReinterpretI64);
                }
            }
            IrExprKind::FloatOp { kind, ty, expr } => {
                self.expr(expr)?;
                let ins0: Ins = im_float_op(kind, ty);
                self.ins(ins0);
            }
            IrExprKind::If {
                cond,
                then_block,
                then_val,
                then_has,
                else_block,
                else_val,
                else_has,
            } => {
                self.expr(cond)?;
                let vty = self.if_val_ty(node.ty, then_has, then_val, else_has, else_val);
                if vty == Ty::Unit {
                    self.ins(Ins::If(BT_EMPTY));
                } else {
                    self.ins(Ins::If(val(vty)));
                }
                self.ctrl.push(false);
                for s in then_block.iter() {
                    self.stmt(*s)?;
                }
                if then_has {
                    self.expr(then_val)?;
                }
                if !else_block.is_empty() || else_has {
                    self.ins(Ins::Else);
                    for s in else_block.iter() {
                        self.stmt(*s)?;
                    }
                    if else_has {
                        self.expr(else_val)?;
                    }
                }
                self.ins(Ins::End);
                let td: bool = self.block_diverges(&then_block)
                    || (then_has && self.expr_diverges(then_val));
                let ed: bool = self.block_diverges(&else_block)
                    || (else_has && self.expr_diverges(else_val));
                if td && ed {
                    self.ins(Ins::Unreachable);
                }
                self.ctrl_pop();
            }
            IrExprKind::Unreachable => {
                self.ins(Ins::Unreachable);
            }
            IrExprKind::SlotRange { .. } => {
                return Err(format!(
                    "ir-emit {}: slot-range nur in MultiReturn erlaubt",
                    self.name
                ));
            }
            IrExprKind::Unit => {}
            IrExprKind::Load {
                base,
                idx,
                elem,
                off,
            } => {
                let sb: usize = self.scratch_next;
                let mut le: Ty = elem;
                if elem == Ty::Str {
                    le = Ty::I32;
                }
                let sc: u32 = self.bounds_begin(base, idx, le)?;
                self.emit_addr_slot(base, sc, elem);
                self.ins_load(le, off);
                self.bounds_end(sb);
            }
            IrExprKind::LoadAt {
                base,
                idx,
                stride,
                off,
                ty,
            } => {
                self.emit_addr_stride(base, idx, stride)?;
                if off != 0 {
                    self.ins(Ins::I32Const(off as i32));
                    self.ins(Ins::I32Add);
                }
                self.ins_load(ty, 0);
            }
            IrExprKind::LoadByte { base, idx } => {
                self.lget(base);
                self.expr(idx)?;
                self.ins(Ins::I32Add);
                self.ins(Ins::I32Load8U(0, 0));
            }
        }
        Ok(())
    }

    fn stmt(&mut self, id: u32) -> Result<(), String> {
        if id as usize >= self.stmts.len() {
            return Err(format!(
                "ir-emit {}: stmt-id {} außerhalb der arena ({})",
                self.name,
                id,
                self.stmts.len()
            ));
        }
        let node: IrStmt = self.stmts[id as usize].clone();
        match node {
            IrStmt::Let {
                slot,
                init,
                init_has,
            } => {
                if init_has {
                    self.expr(init)?;
                    self.lset(slot);
                }
            }
            IrStmt::Assign { slot, value } => {
                self.expr(value)?;
                self.lset(slot);
            }
            IrStmt::GlobalSet { gidx, value, .. } => {
                self.expr(value)?;
                self.ins(Ins::GlobalSet(gidx + 1));
            }
            IrStmt::Return { value, has } => {
                if self.boxed_ret {
                    if has {
                        let node: IrExpr = self.exprs[value as usize].clone();
                        let mut direct: bool = false;
                        if let IrExprKind::Call { func, args, .. } = &node.kind {
                            if self.callee_exists(*func) {
                                let meta: IrMeta = self.callee_meta2(*func);
                                if meta.boxed_ret && meta.rets.len() == self.ret_n {
                                    self.emit_call_args(&meta, args)?;
                                    self.ins(Ins::LocalGet(self.out_ptr));
                                    self.ins(Ins::Call(self.call_idx(*func)));
                                    direct = true;
                                }
                            }
                        }
                        if !direct {
                            if self.ret_n == 1 {
                                self.push_addr(self.out_ptr, 0);
                                self.expr(value)?;
                                let en: &IrExpr = &self.exprs[value as usize];
                                let t: Ty = en.ty;
                                let st: Ty = slot_ty_ir(t);
                                self.ins_store(st, 0);
                            } else {
                                return Err(format!(
                                    "ir-emit {}: boxed-return mit einzelnem ausdruck und {} slots nicht unterstützt",
                                    self.name, self.ret_n
                                ));
                            }
                        }
                    }
                } else if has {
                    self.expr(value)?;
                }
                self.ins(Ins::Return);
            }
            IrStmt::While { cond, body } => {
                self.ins(Ins::Block(BT_EMPTY));
                self.ctrl.push(false);
                self.ins(Ins::Loop(BT_EMPTY));
                self.ctrl.push(true);
                self.expr(cond)?;
                self.ins(Ins::I32Eqz);
                let d0: u32 = self.goto_loop(true)?;
                self.ins(Ins::BrIf(d0));
                for s in body.iter() {
                    self.stmt(*s)?;
                }
                let d1: u32 = self.goto_loop(false)?;
                self.ins(Ins::Br(d1));
                self.ins(Ins::End);
                self.ctrl_pop();
                self.ins(Ins::End);
                self.ctrl_pop();
            }
            IrStmt::Loop { body } => {
                self.ins(Ins::Block(BT_EMPTY));
                self.ctrl.push(false);
                self.ins(Ins::Loop(BT_EMPTY));
                self.ctrl.push(true);
                for s in body.iter() {
                    self.stmt(*s)?;
                }
                let d1: u32 = self.goto_loop(false)?;
                self.ins(Ins::Br(d1));
                self.ins(Ins::End);
                self.ctrl_pop();
                self.ins(Ins::End);
                self.ctrl_pop();
            }
            IrStmt::Break => {
                let d = self.goto_loop(true)?;
                self.ins(Ins::Br(d));
            }
            IrStmt::Continue => {
                let d = self.goto_loop(false)?;
                self.ins(Ins::Br(d));
            }
            IrStmt::Drop(e) | IrStmt::Void(e) => {
                self.expr(e)?;
                let n: i64 = self.expr_pushes(e);
                let mut di: i64 = 0;
                while di < n {
                    self.ins(Ins::Drop);
                    di += 1;
                }
            }
            IrStmt::InitGroup { base, values } | IrStmt::AssignGroup { base, values } => {
                for v in values.iter() {
                    self.expr(*v)?;
                }
                let mut j = values.len();
                while j > 0 {
                    j -= 1;
                    self.lset(base + j as u32);
                }
            }
            IrStmt::AssignField { base, field, value } => {
                self.expr(value)?;
                self.lset(base + field);
            }
            IrStmt::InitStr { base, lit } => {
                let mut ptr: i32 = HEAP_START_IR;
                let mut len: i32 = 0;
                for (ls, lp, ln) in self.lit_off.iter() {
                    if *ls == lit {
                        ptr = *lp;
                        len = *ln;
                    }
                }
                self.ins(Ins::I32Const(ptr));
                self.lset(base);
                self.ins(Ins::I32Const(len));
                self.lset(base + 1);
            }
            IrStmt::InitVt { base, data } => {
                let mut addr: i32 = HEAP_START_IR;
                let mut i: usize = 0;
                while i < self.vt_off.len() {
                    let ent: VtEnt = self.vt_off[i].clone();
                    if ent.data == data {
                        addr = ent.addr;
                    }
                    i += 1;
                }
                self.ins(Ins::I32Const(addr));
                self.lset(base);
            }
            IrStmt::SetEnum {
                base,
                tag,
                payloads,
            } => {
                let mut offs: Vec<u32> = Vec::new();
                for (off, e) in payloads.iter() {
                    offs.push(*off);
                    self.expr(*e)?;
                }
                self.ins(Ins::I32Const(tag as i32));
                self.lset(base);
                let mut j = offs.len();
                while j > 0 {
                    j -= 1;
                    self.lset(base + offs[j]);
                }
            }
            IrStmt::MatchEnum {
                base,
                arms,
                wild_body,
                wild_has,
            } => {
                self.match_ir(base, &arms, &wild_body, wild_has, 0)?;
            }
            IrStmt::StoreIndex {
                base,
                idx,
                value,
                elem,
                off,
            } => {
                self.emit_addr(base, idx, elem)?;
                self.expr(value)?;
                let mut se: Ty = elem;
                if elem == Ty::Str {
                    se = Ty::I32;
                }
                self.ins_store(se, off);
            }
            IrStmt::VecPush {
                base,
                value,
                elem,
                scratch,
            } => {
                self.emit_grow(base, scratch, ir_elem_bytes(elem));
                self.lget(base);
                self.lget(base + 1);
                self.ins(Ins::I32Const(ir_elem_bytes(elem)));
                self.ins(Ins::I32Mul);
                self.ins(Ins::I32Add);
                self.expr(value)?;
                self.ins_store(elem, 0);
                self.lget(base + 1);
                self.ins(Ins::I32Const(1));
                self.ins(Ins::I32Add);
                self.lset(base + 1);
            }
            IrStmt::MemCopy { dst, src, len } => {
                self.expr(dst)?;
                self.expr(src)?;
                self.expr(len)?;
                self.ins(Ins::MemoryCopy);
            }
            IrStmt::VecClone { dst, src, stride } => {
                self.lget(src + 1);
                self.ins(Ins::I32Const(stride as i32));
                self.ins(Ins::I32Mul);
                self.ins(Ins::Call(self.alloc_idx));
                self.lset(dst);
                self.lget(dst);
                self.lget(src);
                self.lget(src + 1);
                self.ins(Ins::I32Const(stride as i32));
                self.ins(Ins::I32Mul);
                self.ins(Ins::MemoryCopy);
                self.lget(src + 1);
                self.lset(dst + 1);
                self.lget(src + 1);
                self.lset(dst + 2);
            }
            IrStmt::MoveVec { dst, src } => {
                self.lget(src);
                self.lset(dst);
                self.lget(src + 1);
                self.lset(dst + 1);
                self.lget(src + 2);
                self.lset(dst + 2);
                self.ins(Ins::I32Const(0));
                self.lset(src);
                self.ins(Ins::I32Const(0));
                self.lset(src + 1);
                self.ins(Ins::I32Const(0));
                self.lset(src + 2);
            }
            IrStmt::VecPushStr {
                base,
                ptr,
                len,
                scratch,
            } => {
                self.emit_grow(base, scratch, ir_elem_bytes(Ty::Str));
                self.emit_addr_slot(base, base + 1, Ty::Str);
                self.expr(ptr)?;
                self.ins_store(Ty::I32, 0);
                self.emit_addr_slot(base, base + 1, Ty::Str);
                self.expr(len)?;
                self.ins_store(Ty::I32, 4);
                self.emit_addr_slot(base, base + 1, Ty::Str);
                self.ins(Ins::I32Const(0));
                self.ins_store(Ty::I32, 8);
                self.lget(base + 1);
                self.ins(Ins::I32Const(1));
                self.ins(Ins::I32Add);
                self.lset(base + 1);
            }
            IrStmt::VecPushComp {
                base,
                elems,
                stride,
                scratch,
            } => {
                self.emit_grow(base, scratch, stride as i32);
                for (off, ty, val) in elems.iter() {
                    self.lget(base);
                    self.lget(base + 1);
                    self.ins(Ins::I32Const(stride as i32));
                    self.ins(Ins::I32Mul);
                    self.ins(Ins::I32Add);
                    if *off != 0 {
                        self.ins(Ins::I32Const(*off as i32));
                        self.ins(Ins::I32Add);
                    }
                    self.expr(*val)?;
                    self.ins_store(*ty, 0);
                }
                self.lget(base + 1);
                self.ins(Ins::I32Const(1));
                self.ins(Ins::I32Add);
                self.lset(base + 1);
            }
            IrStmt::StoreIndexComp {
                base,
                idx,
                elems,
                stride,
            } => {
                for (off, ty, val) in elems.iter() {
                    self.emit_addr_stride(base, idx, stride)?;
                    if *off != 0 {
                        self.ins(Ins::I32Const(*off as i32));
                        self.ins(Ins::I32Add);
                    }
                    self.expr(*val)?;
                    self.ins_store(*ty, 0);
                }
            }
            IrStmt::VecExtend {
                dst,
                src,
                stride,
                scratch,
            } => {
                let st: i32 = stride as i32;
                self.lget(dst + 1);
                self.lget(src + 1);
                self.ins(Ins::I32Add);
                self.lset(scratch);
                self.lget(scratch);
                self.lget(dst + 2);
                self.ins(Ins::I32GtS);
                self.ins(Ins::If(BT_EMPTY));
                self.lget(dst + 2);
                self.ins(Ins::I32Const(2));
                self.ins(Ins::I32Mul);
                self.ins(Ins::I32Const(1));
                self.ins(Ins::I32Add);
                self.lset(scratch + 1);
                self.lget(scratch + 1);
                self.lget(scratch);
                self.ins(Ins::I32LtS);
                self.ins(Ins::If(BT_EMPTY));
                self.lget(scratch);
                self.lset(scratch + 1);
                self.ins(Ins::End);
                self.lget(scratch + 1);
                self.ins(Ins::I32Const(st));
                self.ins(Ins::I32Mul);
                self.ins(Ins::Call(self.alloc_idx));
                self.lset(scratch);
                self.lget(scratch);
                self.lget(dst);
                self.lget(dst + 1);
                self.ins(Ins::I32Const(st));
                self.ins(Ins::I32Mul);
                self.ins(Ins::MemoryCopy);
                self.lget(scratch);
                self.lset(dst);
                self.lget(scratch + 1);
                self.lset(dst + 2);
                self.ins(Ins::End);
                self.lget(dst);
                self.lget(dst + 1);
                self.ins(Ins::I32Const(st));
                self.ins(Ins::I32Mul);
                self.ins(Ins::I32Add);
                self.lget(src);
                self.lget(src + 1);
                self.ins(Ins::I32Const(st));
                self.ins(Ins::I32Mul);
                self.ins(Ins::MemoryCopy);
                self.lget(dst + 1);
                self.lget(src + 1);
                self.ins(Ins::I32Add);
                self.lset(dst + 1);
            }
            IrStmt::StrPushChar { base, ch, scratch } => {
                self.lget(base + 1);
                self.ins(Ins::I32Const(1));
                self.ins(Ins::I32Add);
                self.lset(scratch);
                self.lget(scratch);
                self.ins(Ins::Call(self.alloc_idx));
                self.lset(scratch + 1);
                self.lget(scratch + 1);
                self.lget(base);
                self.lget(base + 1);
                self.ins(Ins::MemoryCopy);
                self.lget(scratch + 1);
                self.lget(base + 1);
                self.ins(Ins::I32Add);
                self.expr(ch)?;
                self.ins(Ins::I32Store8(0, 0));
                self.lget(scratch + 1);
                self.lset(base);
                self.lget(scratch);
                self.lset(base + 1);
            }
            IrStmt::StoreByte { addr, value } => {
                self.expr(addr)?;
                self.expr(value)?;
                self.ins(Ins::I32Store8(0, 0));
            }
            IrStmt::StoreAt { addr, value } => {
                self.expr(addr)?;
                self.expr(value)?;
                self.ins(Ins::I32Store(2, 0));
            }
            IrStmt::StoreAtTy { addr, value, ty } => {
                self.expr(addr)?;
                self.expr(value)?;
                self.ins_store(ty, 0);
            }
            IrStmt::CallStore {
                base,
                func,
                args,
                n,
                mut_back,
            } => {

                let sb: usize = self.scratch_next;
                if self.callee_exists(func) {
                    let meta: IrMeta = self.callee_meta2(func);
                    let mut sc: u32 = 0;
                    let boxed: bool = meta.boxed_ret;
                    if boxed {
                        sc = self.scratch_push();
                        let total: i32 = ret_off_ir(&meta.rets, meta.rets.len());
                        self.ins(Ins::I32Const(total));
                        self.ins(Ins::Call(self.alloc_idx));
                        self.lset(sc);
                    }
                    self.emit_call_args(&meta, &args)?;
                    if boxed {
                        self.lget(sc);
                    }
                    self.ins(Ins::Call(self.call_idx(func)));
                    if boxed {
                        self.emit_mut_back_buf(&meta, sc, n, &mut_back);
                        let mut ri: usize = 0;
                        while ri < n as usize {
                            let ty: Ty = meta.rets[ri];
                            let off: i32 = ret_off_ir(&meta.rets, ri);
                            self.load_at_slot(sc, off, ty);
                            self.lset(base + ri as u32);
                            ri += 1;
                        }
                    } else {
                        if !mut_back.is_empty() {
                            self.emit_mut_back(&mut_back);
                        }
                        let mut j: u32 = n;
                        while j > 0 {
                            j -= 1;
                            self.lset(base + j);
                        }
                    }
                } else {
                    for a in args.iter() {
                        self.expr(*a)?;
                    }
                    self.ins(Ins::Call(self.call_idx(func)));
                }
                self.scratch_next = sb;
            }
            IrStmt::MultiReturn(vals) => {
                if self.boxed_ret {
                    let mut hs: bool = false;
                    for v in vals.iter() {
                        let en: IrExpr = self.exprs[*v as usize].clone();
                        match en.kind {
                            IrExprKind::SlotRange { .. } => {
                                hs = true;
                            }
                            _ => {}
                        }
                    }
                    if hs {
                        return Err(format!(
                            "ir-emit {}: slot-range in boxed-return nicht unterstützt",
                            self.name
                        ));
                    }
                    if vals.len() != self.ret_n {
                        return Err(format!(
                            "ir-emit {}: boxed MultiReturn mit {} werten statt {}",
                            self.name,
                            vals.len(),
                            self.ret_n
                        ));
                    }
                    let mut i: usize = 0;
                    while i < vals.len() {
                        let v: u32 = vals[i];
                        let en: &IrExpr = &self.exprs[v as usize];
                        let ty: Ty = en.ty;
                        let off: i32 = ret_off_ir(&self.ret_tys, i);
                        self.push_addr(self.out_ptr, off);
                        self.expr(v)?;
                        let st: Ty = slot_ty_ir(ty);
                        self.ins_store(st, 0);
                        i += 1;
                    }
                } else {
                    for v in vals.iter() {
                        let en: IrExpr = self.exprs[*v as usize].clone();
                        match en.kind {
                            IrExprKind::SlotRange { base, len } => {
                                let mut j: u32 = 0;
                                while j < len {
                                    self.lget(base + j);
                                    j += 1;
                                }
                            }
                            _ => {
                                self.expr(*v)?;
                            }
                        }
                    }
                }
                self.ins(Ins::Return);
            }
        }
        Ok(())
    }
}


#[allow(unused_assignments)]
pub fn encode_fn(
    f: &TFn,
    ir_exprs: &Vec<IrExpr>,
    ir_stmts: &Vec<IrStmt>,
    ir_body: &Vec<u32>,
    meta: &IrMeta,
    metas: &Vec<IrMeta>,
    lit_off: &Vec<(String, i32, i32)>,
    vt_off: &Vec<VtEnt>,
    imports: &Vec<crate::ast::ImportDecl>,
) -> Result<Vec<u8>, String> {
    let n_imports: u32 = imports.len() as u32;
    let p: usize = f.params.len();
    let mut extra: Vec<Ty> = Vec::new();
    let mut ptr_of: Vec<u32> = Vec::new();
    let mut group_start: Vec<u32> = Vec::new();
    let mut group_mat: Vec<u32> = Vec::new();
    let mut gi: usize = 0;
    while gi < meta.groups.len() {
        ptr_of.push(0);
        group_start.push(0);
        group_mat.push(0);
        gi += 1;
    }
    let mut w: u32 = 0;
    gi = 0;
    while gi < meta.groups.len() {
        let gs: u32 = meta.groups[gi];
        if meta.boxed[gi] {
            ptr_of[gi] = w;
            w += 1;
        } else {
            group_start[gi] = w;
            w += gs;
        }
        gi += 1;
    }
    let mat_base0: u32 = w + if meta.boxed_ret { 1 } else { 0 };
    let mut mt: u32 = 0;
    let mut tslot: u32 = 0;
    gi = 0;
    while gi < meta.groups.len() {
        let gs: u32 = meta.groups[gi];
        if meta.boxed[gi] {
            group_mat[gi] = mat_base0 + mt;
            let mut j: u32 = 0;
            while j < gs {
                let t: Ty = f.params[(tslot + j) as usize];
                extra.push(t);
                mt += 1;
                j += 1;
            }
        }
        tslot += gs;
        gi += 1;
    }
    let body_base: u32 = mat_base0 + mt;
    let mut slot_map: Vec<u32> = Vec::new();
    tslot = 0;
    gi = 0;
    while gi < meta.groups.len() {
        let gs: u32 = meta.groups[gi];
        if meta.boxed[gi] {
            let mut j: u32 = 0;
            while j < gs {
                slot_map.push(group_mat[gi] + j);
                j += 1;
            }
        } else {
            let mut j: u32 = 0;
            while j < gs {
                slot_map.push(group_start[gi] + j);
                j += 1;
            }
        }
        tslot += gs;
        gi += 1;
    }
    let mut s2: u32 = p as u32;
    while (s2 as usize) < f.locals.len() {
        slot_map.push(body_base + (s2 - p as u32));
        let lt: Ty = f.locals[s2 as usize];
        extra.push(lt);
        s2 += 1;
    }
    let scratch_base: u32 = body_base + (f.locals.len() - p) as u32;
    let mut k: usize = 0;
    while k < 16 {
        extra.push(Ty::I32);
        k += 1;
    }
    let local_count: u32 = meta.params_wasm.len() as u32
        + if meta.boxed_ret { 1 } else { 0 }
        + extra.len() as u32;
    let mut smi: usize = 0;
    while smi < slot_map.len() {
        let sm: u32 = slot_map[smi];
        if sm >= local_count {
            return Err(format!(
                "ir-emit {}: slot {} -> local {} >= {}",
                f.name, smi, sm, local_count
            ));
        }
        smi += 1;
    }
    let mut local_types: Vec<u8> = Vec::new();
    let mut li: usize = 0;
    while li < extra.len() {
        let et: Ty = extra[li];
        local_types.push(val(et));
        li += 1;
    }
    let out_ptr: u32 = meta.params_wasm.len() as u32;
    let mut em = IrEm {
        exprs: ir_exprs,
        stmts: ir_stmts,
        lit_off,
        vt_off,
        slot_map: &slot_map,
        metas,
        out_ptr,
        boxed_ret: meta.boxed_ret,
        ret_n: meta.rets.len(),
        ret_tys: meta.rets.clone(),
        scratch_base,
        scratch_next: 0,
        local_count,
        ctrl: Vec::new(),
        body: Vec::new(),
        name: &f.name,
        str_cmp_idx: n_imports + 2 + metas.len() as u32,
        alloc_idx: n_imports,
        imports,
    };
    tslot = 0;
    gi = 0;
    while gi < meta.groups.len() {
        let gs: u32 = meta.groups[gi];
        if meta.boxed[gi] {
            let mut off: i32 = 0;
            let mut j: u32 = 0;
            let pg: u32 = ptr_of[gi];
            while j < gs {
                let t: Ty = f.params[(tslot + j) as usize];
                em.ins(Ins::LocalGet(pg));
                if off != 0 {
                    em.ins(Ins::I32Const(off));
                    em.ins(Ins::I32Add);
                }
                let st: Ty = slot_ty_ir(t);
                em.ins_load(st, 0);
                let target: u32 = slot_map[(tslot + j) as usize];
                em.ins(Ins::LocalSet(target));
                off += slot_bytes_ir(t);
                j += 1;
            }
        }
        tslot += gs;
        gi += 1;
    }
    for s in ir_body.iter() {
        em.stmt(*s)?;
    }
    em.ins(Ins::End);
    let mut code: Vec<u8> = Vec::new();
    wasmenc::put_code_body(&mut code, &local_types, &em.body);
    Ok(code)
}

pub struct StreamOut {
    metas: Vec<IrMeta>,
    code_data: Vec<u8>,
    code_offs: Vec<u32>,
    code_lens: Vec<u32>,
    lits: Vec<String>,
    blob: Vec<u8>,
    offs: Vec<(String, i32, i32)>,
    vtabs: Vec<VtEnt>,
    ir_exprs: Vec<IrExpr>,
    ir_stmts: Vec<IrStmt>,
    ir_body: Vec<u32>,
    names: Vec<String>,
    exports: Vec<bool>,
    globals: Vec<crate::typecheck::GlobalInfo>,
    imports: Vec<crate::ast::ImportDecl>,
}

impl StreamOut {
    pub fn new() -> StreamOut {
        StreamOut {
            metas: Vec::new(),
            code_data: Vec::new(),
            code_offs: Vec::new(),
            code_lens: Vec::new(),
            lits: Vec::new(),
            blob: Vec::new(),
            offs: Vec::new(),
            vtabs: Vec::new(),
            ir_exprs: Vec::new(),
            ir_stmts: Vec::new(),
            ir_body: Vec::new(),
            names: Vec::new(),
            exports: Vec::new(),
            globals: Vec::new(),
            imports: Vec::new(),
        }
    }

    pub fn add_meta_from_fn(&mut self, f: &TFn) {
        let m: IrMeta = meta_from_sig(&f.params, &f.param_groups, &f.rets);
        self.metas.push(m);
        self.names.push(f.name.clone());
        self.exports.push(f.export);
    }

    pub fn add_meta(&mut self, seed: &MetaSeed) {
        let m: IrMeta = meta_from_sig(&seed.params, &seed.groups, &seed.rets);
        self.metas.push(m);
        self.names.push(seed.name.clone());
        self.exports.push(seed.export);
    }

    pub fn meta_count(&self) -> usize {
        self.metas.len()
    }

    pub fn add_fn(&mut self, idx: usize, f: &TFn) -> Result<(), TError> {
        if idx >= self.metas.len() {
            return Err(TError {
                msg: String::from("ir-stream: meta fehlt"),
            });
        }
        let mut ea: Vec<IrExpr> = mem::take(&mut self.ir_exprs);
        let mut sa: Vec<IrStmt> = mem::take(&mut self.ir_stmts);
        let mut ob: Vec<u32> = mem::take(&mut self.ir_body);
        ea.clear();
        sa.clear();
        ob.clear();
        crate::ir::lower_fn_into(&f.name, &f.body, &mut ea, &mut sa, &mut ob);
        self.ir_exprs = ea;
        self.ir_stmts = sa;
        self.ir_body = ob;
        let mut si: usize = 0;
        while si < self.ir_stmts.len() {
            let st: IrStmt = self.ir_stmts[si].clone();
            si += 1;
            if let IrStmt::InitStr { lit, .. } = st {
                let mut found: bool = false;
                let mut li: usize = 0;
                while li < self.lits.len() {
                    if self.lits[li] == lit {
                        found = true;
                    }
                    li += 1;
                }
                if !found {
                    self.lits.push(lit.clone());
                    let off: i32 = self.blob.len() as i32;
                    let mut blob: Vec<u8> = mem::take(&mut self.blob);
                    wasmenc::put_str_bytes(&mut blob, &lit);
                    self.blob = blob;
                    self.offs.push((lit.clone(), HEAP_START_IR + off, lit.len() as i32));
                }
            }
        }
        let mut si2: usize = 0;
        while si2 < self.ir_stmts.len() {
            let st2: IrStmt = self.ir_stmts[si2].clone();
            si2 += 1;
            if let IrStmt::InitVt { data, .. } = st2 {
                let mut found: bool = false;
                let mut i: usize = 0;
                while i < self.vtabs.len() {
                    let ent: VtEnt = self.vtabs[i].clone();
                    if ent.data == data {
                        found = true;
                    }
                    i += 1;
                }
                if !found {
                    let mut wv: Vec<u32> = Vec::new();
                    let mut cur: String = String::new();
                    for ch in data.chars() {
                        if ch == '\u{1}' {
                            let w0: u32 = vt_name_idx(&self.names, &cur, self.imports.len());
                            wv.push(w0);
                            cur = String::new();
                        } else {
                            cur.push(ch);
                        }
                    }
                    if !cur.is_empty() {
                        let w1: u32 = vt_name_idx(&self.names, &cur, self.imports.len());
                        wv.push(w1);
                    }
                    while self.blob.len() % 4 != 0 {
                        self.blob.push(0);
                    }
                    let off: i32 = self.blob.len() as i32;
                    let mut blob0: Vec<u8> = mem::take(&mut self.blob);
                    let mut wi0: usize = 0;
                    while wi0 < wv.len() {
                        let w0: u32 = wv[wi0];
                        wasmenc::put_u8(&mut blob0, (w0 & 0xff) as u8);
                        wasmenc::put_u8(&mut blob0, ((w0 >> 8) & 0xff) as u8);
                        wasmenc::put_u8(&mut blob0, ((w0 >> 16) & 0xff) as u8);
                        wasmenc::put_u8(&mut blob0, ((w0 >> 24) & 0xff) as u8);
                        wi0 += 1;
                    }
                    self.blob = blob0;
                    self.vtabs.push(VtEnt {
                        data: data.clone(),
                        addr: HEAP_START_IR + off,
                    });
                }
            }
        }
        let meta: IrMeta = self.metas[idx].clone();
        let code: Vec<u8> = encode_fn(
            f,
            &self.ir_exprs,
            &self.ir_stmts,
            &self.ir_body,
            &meta,
            &self.metas,
            &self.offs,
            &self.vtabs,
            &self.imports,
        )
        .map_err(|m: String| TError {
            msg: format!("ir-stream: {m}"),
        })?;
        self.code_offs.push(self.code_data.len() as u32);
        self.code_lens.push(code.len() as u32);
        let mut bi: usize = 0;
        while bi < code.len() {
            self.code_data.push(code[bi]);
            bi += 1;
        }
        Ok(())
    }

    pub fn finish(&self) -> Result<Vec<u8>, String> {
        emit_encoded(
            &self.metas,
            &self.names,
            &self.exports,
            &self.code_data,
            &self.code_offs,
            &self.code_lens,
            &self.blob,
            &self.globals,
            &self.imports,
        )
    }
}

pub fn emit_encoded(
    metas: &Vec<IrMeta>,
    names: &Vec<String>,
    exports: &Vec<bool>,
    code_data: &Vec<u8>,
    code_offs: &Vec<u32>,
    code_lens: &Vec<u32>,
    blob: &Vec<u8>,
    globals: &Vec<crate::typecheck::GlobalInfo>,
    imports: &Vec<crate::ast::ImportDecl>,
) -> Result<Vec<u8>, String> {
    let nfn: usize = metas.len();
    let nimp: usize = imports.len();
    if names.len() != nfn || exports.len() != nfn || code_lens.len() != nfn {
        return Err(format!(
            "ir-emit: metas={} names={} exports={} codes={}",
            nfn,
            names.len(),
            exports.len(),
            code_lens.len()
        ));
    }
    let mut tlist: Vec<u8> = Vec::new();
    let mut next_type: u32 = 0;
    let mut ap: Vec<u8> = Vec::new();
    ap.push(VAL_I32);
    let mut ar: Vec<u8> = Vec::new();
    ar.push(VAL_I32);
    wasmenc::put_func_type(&mut tlist, &ap, &ar);
    let alloc_type = next_type;
    next_type += 1;
    let mut sp: Vec<u8> = Vec::new();
    sp.push(VAL_I32);
    sp.push(VAL_I32);
    sp.push(VAL_I32);
    sp.push(VAL_I32);
    wasmenc::put_func_type(&mut tlist, &sp, &ar);
    let str_eq_type = next_type;
    next_type += 1;
    let mut lsp: Vec<u8> = Vec::new();
    lsp.push(VAL_I32);
    lsp.push(VAL_I32);
    lsp.push(VAL_I32);
    lsp.push(VAL_I32);
    let mut lsr: Vec<u8> = Vec::new();
    lsr.push(VAL_I32);
    wasmenc::put_func_type(&mut tlist, &lsp, &lsr);
    let str_cmp_type = next_type;
    next_type += 1;
    let mut func_type_of: Vec<u32> = Vec::new();
    let mut ti: usize = 0;
    while ti < nfn {
        let meta: IrMeta = metas[ti].clone();
        let mut params: Vec<u8> = Vec::new();
        for t in meta.params_wasm.iter() {
            params.push(val(*t));
        }
        let mut results: Vec<u8> = Vec::new();
        if meta.boxed_ret {
            params.push(VAL_I32);
        } else {
            for t in meta.rets.iter() {
                results.push(val(*t));
            }
        }
        wasmenc::put_func_type(&mut tlist, &params, &results);
        func_type_of.push(next_type);
        next_type += 1;
        ti += 1;
    }
    let mut import_type_of: Vec<u32> = Vec::new();
    let mut ij: usize = 0;
    while ij < nimp {
        let im: crate::ast::ImportDecl = imports[ij].clone();
        let mut params: Vec<u8> = Vec::new();
        for t in im.params.iter() {
            params.push(val(*t));
        }
        let mut results: Vec<u8> = Vec::new();
        if im.ret != Ty::Unit {
            results.push(val(im.ret));
        }
        wasmenc::put_func_type(&mut tlist, &params, &results);
        import_type_of.push(next_type);
        next_type += 1;
        ij += 1;
    }
    let mut isec: Vec<u8> = Vec::new();
    wasmenc::put_uleb(&mut isec, nimp as u32);
    ij = 0;
    while ij < nimp {
        let im: crate::ast::ImportDecl = imports[ij].clone();
        wasmenc::put_import_func(&mut isec, &im.module, &im.name, import_type_of[ij]);
        ij += 1;
    }
    let mut tb: Vec<u8> = Vec::new();
    wasmenc::put_uleb(&mut tb, next_type);
    wasmenc::put_bytes(&mut tb, &tlist);
    let mut fsec: Vec<u8> = Vec::new();
    wasmenc::put_uleb(&mut fsec, 3 + nfn as u32);
    wasmenc::put_func_decl(&mut fsec, alloc_type);
    wasmenc::put_func_decl(&mut fsec, str_eq_type);
    for id in func_type_of.iter() {
        wasmenc::put_func_decl(&mut fsec, *id);
    }
    wasmenc::put_func_decl(&mut fsec, str_cmp_type);
    let mut tabsec: Vec<u8> = Vec::new();
    wasmenc::put_table(&mut tabsec, nimp as u32 + 3 + nfn as u32);
    let mut esec: Vec<u8> = Vec::new();
    wasmenc::put_elem_funcs(&mut esec, nimp as u32 + 3 + nfn as u32);
    let mut msec: Vec<u8> = Vec::new();
    wasmenc::put_memory(&mut msec, MEM_PAGES_IR, HEAP_MAX_PAGES_IR);
    let mut gsec: Vec<u8> = Vec::new();
    let sp0: i32 = (HEAP_START_IR + blob.len() as i32 + 15) & !15;
    wasmenc::put_uleb(&mut gsec, 1 + globals.len() as u32);
    wasmenc::put_global_entry_i32(&mut gsec, true, sp0);
    let mut gi: usize = 0;
    while gi < globals.len() {
        let g: crate::typecheck::GlobalInfo = globals[gi].clone();
        gi += 1;
        if g.ty == Ty::I32 || g.ty == Ty::U8 || g.ty == Ty::Bool {
            let mut iv: i64 = 0;
            if let crate::typecheck::GlobalVal::I(v) = g.val {
                iv = v;
            }
            wasmenc::put_global_entry_i32(&mut gsec, true, iv as i32);
        } else if g.ty == Ty::I64 {
            let mut iv: i64 = 0;
            if let crate::typecheck::GlobalVal::I(v) = g.val {
                iv = v;
            }
            wasmenc::put_global_entry_i64(&mut gsec, true, iv);
        } else if g.ty == Ty::F32 {
            let mut fv: f64 = 0.0;
            if let crate::typecheck::GlobalVal::F(v) = g.val {
                fv = v;
            }
            let bits: i32 = crate::bits::f32_bits(fv as f32);
            wasmenc::put_global_entry_f32(&mut gsec, true, bits);
        } else {
            let mut fv: f64 = 0.0;
            if let crate::typecheck::GlobalVal::F(v) = g.val {
                fv = v;
            }
            let bits: i64 = crate::bits::f64_bits(fv);
            wasmenc::put_global_entry_f64(&mut gsec, true, bits);
        }
    }
    let mut exsec: Vec<u8> = Vec::new();
    let mut en: u32 = 2;
    let mut ei: usize = 0;
    while ei < nfn {
        if exports[ei] {
            en += 1;
        }
        ei += 1;
    }
    wasmenc::put_uleb(&mut exsec, en);
    wasmenc::put_export_memory(&mut exsec, &String::from("memory"), 0);
    wasmenc::put_export_func(&mut exsec, &String::from("alloc"), nimp as u32);
    ei = 0;
    while ei < nfn {
        if exports[ei] {
            let nm: String = names[ei].clone();
            wasmenc::put_export_func(&mut exsec, &nm, (nimp + ei + 2) as u32);
        }
        ei += 1;
    }
    let mut salloc: Vec<u8> = Vec::new();
    emit_alloc(&mut salloc);
    let mut sstr: Vec<u8> = Vec::new();
    emit_str_eq(&mut sstr);
    let mut scmp: Vec<u8> = Vec::new();
    emit_str_cmp(&mut scmp);
    let mut code_total: usize = wasmenc::uleb_size(3 + nfn as u32);
    code_total += salloc.len();
    code_total += sstr.len();
    code_total += scmp.len();
    let mut ci: usize = 0;
    while ci < code_lens.len() {
        let len: usize = code_lens[ci] as usize;
        code_total += len;
        ci += 1;
    }
    let mut code: Vec<u8> = Vec::with_capacity(code_total);
    wasmenc::put_uleb(&mut code, 3 + nfn as u32);
    wasmenc::put_bytes(&mut code, &salloc);
    wasmenc::put_bytes(&mut code, &sstr);
    ci = 0;
    while ci < code_lens.len() {
        let off: usize = code_offs[ci] as usize;
        let len: usize = code_lens[ci] as usize;
        wasmenc::put_bytes_at(&mut code, code_data, off, len);
        ci += 1;
    }
    wasmenc::put_bytes(&mut code, &scmp);
    let mut dsec: Vec<u8> = Vec::new();
    if !blob.is_empty() {
        wasmenc::put_data_active(&mut dsec, HEAP_START_IR, blob);
    }
    let mut indices: Vec<u32> = Vec::new();
    let mut names_out: Vec<String> = Vec::new();
    let mut ij2: usize = 0;
    while ij2 < nimp {
        let im2: crate::ast::ImportDecl = imports[ij2].clone();
        indices.push(ij2 as u32);
        names_out.push(im2.name);
        ij2 += 1;
    }
    indices.push(nimp as u32);
    names_out.push(String::from("alloc"));
    indices.push(nimp as u32 + 1);
    names_out.push(String::from("str_eq"));
    let mut ni: usize = 0;
    while ni < nfn {
        indices.push((nimp + ni + 2) as u32);
        let nm: String = names[ni].clone();
        names_out.push(nm);
        ni += 1;
    }
    indices.push((nimp + 2 + nfn) as u32);
    names_out.push(String::from("str_cmp"));
    let mut nsec: Vec<u8> = Vec::new();
    wasmenc::put_name_body(&mut nsec, &indices, &names_out);
    let mut cap: usize = 8;
    cap += 1 + wasmenc::uleb_size(tb.len() as u32) + tb.len();
    cap += 1 + wasmenc::uleb_size(isec.len() as u32) + isec.len();
    cap += 1 + wasmenc::uleb_size(fsec.len() as u32) + fsec.len();
    cap += 1 + wasmenc::uleb_size(tabsec.len() as u32) + tabsec.len();
    cap += 1 + wasmenc::uleb_size(esec.len() as u32) + esec.len();
    cap += 1 + wasmenc::uleb_size(msec.len() as u32) + msec.len();
    cap += 1 + wasmenc::uleb_size(gsec.len() as u32) + gsec.len();
    cap += 1 + wasmenc::uleb_size(exsec.len() as u32) + exsec.len();
    cap += 1 + wasmenc::uleb_size(code.len() as u32) + code.len();
    if !dsec.is_empty() {
        cap += 1 + wasmenc::uleb_size(dsec.len() as u32) + dsec.len();
    }
    cap += 1 + wasmenc::uleb_size(nsec.len() as u32) + nsec.len();
    let mut module: Vec<u8> = Vec::with_capacity(cap);
    wasmenc::put_header(&mut module);
    wasmenc::put_section(&mut module, 1, &tb);
    wasmenc::put_section(&mut module, 2, &isec);
    wasmenc::put_section(&mut module, 3, &fsec);
    wasmenc::put_section(&mut module, 4, &tabsec);
    wasmenc::put_section(&mut module, 5, &msec);
    wasmenc::put_section(&mut module, 6, &gsec);
    wasmenc::put_section(&mut module, 7, &exsec);
    wasmenc::put_section(&mut module, 9, &esec);
    wasmenc::put_section(&mut module, 10, &code);
    if !dsec.is_empty() {
        wasmenc::put_section(&mut module, 11, &dsec);
    }
    wasmenc::put_section(&mut module, 0, &nsec);
    Ok(module)
}

pub fn compile_streamed(prog: crate::ast::AstProgram) -> Result<Vec<u8>, TError> {
    let checked: Program = crate::typecheck::check(prog)?;
    emit_streamed(&checked)
}

pub fn emit_streamed(checked: &Program) -> Result<Vec<u8>, TError> {
    let mut stream: StreamOut = StreamOut::new();
    stream.imports = checked.imports.clone();
    for f in checked.funcs.iter() {
        stream.add_meta_from_fn(f);
    }
    let mut i: usize = 0;
    for f in checked.funcs.iter() {
        stream.add_fn(i, f)?;
        i += 1;
    }
    stream.globals = checked.globals.clone();
    let bytes: Vec<u8> = stream.finish().map_err(|m: String| TError { msg: m })?;
    Ok(bytes)
}

pub fn emit_ir(prog: &Program, irs: &Vec<IrFn>) -> Result<Vec<u8>, String> {
    if prog.funcs.len() != irs.len() {
        return Err(format!(
            "ir-emit: {} funktionen, aber {} IR-funktionen",
            prog.funcs.len(),
            irs.len()
        ));
    }
    let mut metas: Vec<IrMeta> = Vec::new();
    for f in prog.funcs.iter() {
        let m: IrMeta = check_fn_sig(f).map_err(|e| format!("ir-emit: fn '{}': {e}", f.name))?;
        metas.push(m);
    }
    let mut pool: LitPool = LitPool::new();
    let mut all_names: Vec<String> = Vec::new();
    let mut ani: usize = 0;
    while ani < prog.funcs.len() {
        let f0: &TFn = &prog.funcs[ani];
        all_names.push(f0.name.clone());
        ani += 1;
    }
    let kimp0: usize = prog.imports.len();
    for ir in irs.iter() {
        pool.add_fn(ir, &all_names, kimp0);
    }
    let mut code_data: Vec<u8> = Vec::new();
    let mut code_offs: Vec<u32> = Vec::new();
    let mut code_lens: Vec<u32> = Vec::new();
    let lit_offs: &Vec<(String, i32, i32)> = &pool.offs;
    let mut names: Vec<String> = Vec::new();
    let mut exports: Vec<bool> = Vec::new();
    let mut i: usize = 0;
    while i < irs.len() {
        let f: &TFn = &prog.funcs[i];
        let ir: &IrFn = &irs[i];
        let meta: &IrMeta = &metas[i];
        let code: Vec<u8> = encode_fn(f, &ir.exprs, &ir.stmts, &ir.body, meta, &metas, lit_offs, &pool.vtabs, &prog.imports)?;
        code_offs.push(code_data.len() as u32);
        code_lens.push(code.len() as u32);
        names.push(f.name.clone());
        exports.push(f.export);
        let mut bi: usize = 0;
        while bi < code.len() {
            code_data.push(code[bi]);
            bi += 1;
        }
        i += 1;
    }
    emit_encoded(
        &metas,
        &names,
        &exports,
        &code_data,
        &code_offs,
        &code_lens,
        &pool.blob,
        &prog.globals,
        &prog.imports,
    )
}
