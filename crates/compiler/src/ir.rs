use crate::ast::{BinOp, Ty, UnOp};
use crate::typecheck::{TExpr, TStmt};

#[derive(Debug, Clone)]
pub struct IrExpr {
    pub ty: Ty,
    pub kind: IrExprKind,
}

#[derive(Debug, Clone)]
pub enum IrExprKind {
    IntLit(i64),
    FloatLit(f64),
    BoolLit(bool),
    Var {
        slot: u32,
    },
    Unary {
        op: UnOp,
        expr: u32,
    },
    Bin {
        op: BinOp,
        operand: Ty,
        lhs: u32,
        rhs: u32,
    },
    Call {
        func: u32,
        rets: Vec<Ty>,
        args: Vec<u32>,
        mut_back: Vec<(u32, Vec<Ty>)>,
    },
    Cast {
        expr: u32,
    },
    Bits {
        ty: Ty,
        expr: u32,
    },
    FloatOp {
        kind: u32,
        ty: Ty,
        expr: u32,
    },
    GlobalGet {
        gidx: u32,
    },
    FieldGet {
        base: u32,
        field: u32,
    },
    Load {
        base: u32,
        idx: u32,
        elem: Ty,
        off: u32,
    },
    LoadAt {
        base: u32,
        idx: u32,
        stride: u32,
        off: u32,
        ty: Ty,
    },
    LoadByte {
        base: u32,
        idx: u32,
    },
    If {
        cond: u32,
        then_block: Vec<u32>,
        then_val: u32,
        then_has: bool,
        else_block: Vec<u32>,
        else_val: u32,
        else_has: bool,
    },
    Unreachable,
    SlotRange {
        base: u32,
        len: u32,
    },
    Unit,
}

#[derive(Debug, Clone)]
pub struct IrArm {
    pub tag: u32,
    pub has_inner: bool,
    pub inner_off: u32,
    pub inner_tag: u32,
    pub binds: Vec<(u32, u32)>,
    pub pre: Vec<u32>,
    pub guard: u32,
    pub guard_has: bool,
    pub body: Vec<u32>,
}

#[derive(Debug, Clone)]
pub enum IrStmt {
    Let {
        slot: u32,
        init: u32,
        init_has: bool,
    },
    Assign {
        slot: u32,
        value: u32,
    },
    GlobalSet {
        gidx: u32,
        ty: Ty,
        value: u32,
    },
    Return {
        value: u32,
        has: bool,
    },
    While {
        cond: u32,
        body: Vec<u32>,
    },
    Loop {
        body: Vec<u32>,
    },
    Break,
    Continue,
    Drop(u32),
    Void(u32),
    InitGroup {
        base: u32,
        values: Vec<u32>,
    },
    InitStr {
        base: u32,
        lit: String,
    },
    InitVt {
        base: u32,
        data: String,
    },
    AssignField {
        base: u32,
        field: u32,
        value: u32,
    },
    AssignGroup {
        base: u32,
        values: Vec<u32>,
    },
    SetEnum {
        base: u32,
        tag: u32,
        payloads: Vec<(u32, u32)>,
    },
    StoreIndex {
        base: u32,
        idx: u32,
        value: u32,
        elem: Ty,
        off: u32,
    },
    VecPush {
        base: u32,
        value: u32,
        elem: Ty,
        scratch: u32,
    },
    VecPushStr {
        base: u32,
        ptr: u32,
        len: u32,
        scratch: u32,
    },
    VecPushComp {
        base: u32,
        elems: Vec<(u32, Ty, u32)>,
        stride: u32,
        scratch: u32,
    },
    StoreIndexComp {
        base: u32,
        idx: u32,
        elems: Vec<(u32, Ty, u32)>,
        stride: u32,
    },
    MemCopy {
        dst: u32,
        src: u32,
        len: u32,
    },
    VecClone {
        dst: u32,
        src: u32,
        stride: u32,
    },
    MoveVec {
        dst: u32,
        src: u32,
    },
    VecExtend {
        dst: u32,
        src: u32,
        stride: u32,
        scratch: u32,
    },
    StrPushChar {
        base: u32,
        ch: u32,
        scratch: u32,
    },
    StoreByte {
        addr: u32,
        value: u32,
    },
    StoreAt {
        addr: u32,
        value: u32,
    },
    StoreAtTy {
        addr: u32,
        value: u32,
        ty: Ty,
    },
    MatchEnum {
        base: u32,
        arms: Vec<IrArm>,
        wild_body: Vec<u32>,
        wild_has: bool,
    },
    CallStore {
        base: u32,
        func: u32,
        args: Vec<u32>,
        n: u32,
        mut_back: Vec<(u32, Vec<Ty>)>,
    },
    MultiReturn(Vec<u32>),
}

fn expr_ty(e: &TExpr) -> Ty {
    match e {
        TExpr::IntLit(t, _) | TExpr::FloatLit(t, _) => *t,
        TExpr::BoolLit(_) => Ty::Bool,
        TExpr::Var { ty, .. } => *ty,
        TExpr::Unary { ty, .. } => *ty,
        TExpr::Bin { ty, .. } => *ty,
        TExpr::Cast { ty, .. } => *ty,
        TExpr::Bits { ty, .. } => *ty,
        TExpr::FloatOp { ty, .. } => *ty,
        TExpr::GlobalGet { ty, .. } => *ty,
        TExpr::FieldGet { ty, .. } => *ty,
        TExpr::Load { elem, .. } => *elem,
        TExpr::LoadAt { ty, .. } => *ty,
        TExpr::LoadByte { .. } => Ty::U8,
        TExpr::Call { rets, .. } => {
            if rets.is_empty() {
                Ty::Unit
            } else {
                let r0: Ty = rets[0];
                r0
            }
        }
        TExpr::If { ty, .. } => *ty,
        TExpr::Unreachable(t) => *t,
        TExpr::SlotRange { .. } => Ty::Unit,
        TExpr::Unit => Ty::Unit,
    }
}

fn lower_values(
    values: &Vec<TExpr>,
    ea: &mut Vec<IrExpr>,
    sa: &mut Vec<IrStmt>,
) -> Vec<u32> {
    let mut out: Vec<u32> = Vec::with_capacity(values.len());
    for v in values.iter() {
        out.push(lower_expr(v, ea, sa));
    }
    out
}

pub fn lower_block(
    stmts: &Vec<TStmt>,
    ea: &mut Vec<IrExpr>,
    sa: &mut Vec<IrStmt>,
) -> Vec<u32> {
    let mut out: Vec<u32> = Vec::with_capacity(stmts.len());
    for s in stmts.iter() {
        out.push(lower_stmt(s, ea, sa));
    }
    out
}

#[allow(unused_assignments)]
pub fn lower_stmt(
    s: &TStmt,
    ea: &mut Vec<IrExpr>,
    sa: &mut Vec<IrStmt>,
) -> u32 {
    let mut kind: IrStmt = IrStmt::Break;
    match s {
        TStmt::Let {
            slot,
            init,
            init_has,
        } => {
            kind = IrStmt::Let {
            slot: *slot,
            init: if *init_has { lower_expr(init, ea, sa) } else { 0 },
            init_has: *init_has,
        };
        },
        TStmt::Assign { slot, value } => {
            kind = IrStmt::Assign {
            slot: *slot,
            value: lower_expr(value, ea, sa),
        };
        },
        TStmt::GlobalSet { gidx, ty, value } => {
            kind = IrStmt::GlobalSet {
            gidx: *gidx,
            ty: *ty,
            value: lower_expr(value, ea, sa),
        };
        },
        TStmt::Return { value, has } => {
            kind = IrStmt::Return {
            value: if *has { lower_expr(value, ea, sa) } else { 0 },
            has: *has,
        };
        },
        TStmt::While { cond, body } => {
            kind = IrStmt::While {
            cond: lower_expr(cond, ea, sa),
            body: lower_block(body, ea, sa),
        };
        },
        TStmt::Loop { body } => {
            kind = IrStmt::Loop {
            body: lower_block(body, ea, sa),
        };
        },
        TStmt::Break => {
            kind = IrStmt::Break;
        },
        TStmt::Continue => {
            kind = IrStmt::Continue;
        },
        TStmt::Drop(e) => {
            kind = IrStmt::Drop(lower_expr(e, ea, sa));
        },
        TStmt::Void(e) => {
            kind = IrStmt::Void(lower_expr(e, ea, sa));
        },
        TStmt::InitGroup { base, values } => {
            kind = IrStmt::InitGroup {
            base: *base,
            values: lower_values(values, ea, sa),
        };
        },
        TStmt::InitStr { base, lit } => {
            kind = IrStmt::InitStr {
            base: *base,
            lit: lit.clone(),
        };
        },
        TStmt::InitVt { base, data } => {
            kind = IrStmt::InitVt {
            base: *base,
            data: data.clone(),
        };
        },
        TStmt::AssignField { base, field, value } => {
            kind = IrStmt::AssignField {
            base: *base,
            field: *field,
            value: lower_expr(value, ea, sa),
        };
        },
        TStmt::AssignGroup { base, values } => {
            kind = IrStmt::AssignGroup {
            base: *base,
            values: lower_values(values, ea, sa),
        };
        },
        TStmt::SetEnum {
            base,
            tag,
            payloads,
        } => {
            let mut ps: Vec<(u32, u32)> = Vec::with_capacity(payloads.len());
            for (off, e) in payloads.iter() {
                ps.push((*off, lower_expr(e, ea, sa)));
            }
            kind = IrStmt::SetEnum {
                base: *base,
                tag: *tag,
                payloads: ps,
            };
        },
        TStmt::StoreIndex {
            base,
            idx,
            value,
            elem,
            off,
        } => {
            kind = IrStmt::StoreIndex {
            base: *base,
            idx: lower_expr(idx, ea, sa),
            value: lower_expr(value, ea, sa),
            elem: *elem,
            off: *off,
        };
        },
        TStmt::VecPush {
            base,
            value,
            elem,
            scratch,
        } => {
            kind = IrStmt::VecPush {
            base: *base,
            value: lower_expr(value, ea, sa),
            elem: *elem,
            scratch: *scratch,
        };
        },
        TStmt::VecPushStr {
            base,
            ptr,
            len,
            scratch,
        } => {
            kind = IrStmt::VecPushStr {
            base: *base,
            ptr: lower_expr(ptr, ea, sa),
            len: lower_expr(len, ea, sa),
            scratch: *scratch,
        };
        },
        TStmt::VecPushComp {
            base,
            elems,
            stride,
            scratch,
        } => {
            let mut es: Vec<(u32, Ty, u32)> = Vec::with_capacity(elems.len());
            for (off, ty, e) in elems.iter() {
                es.push((*off, *ty, lower_expr(e, ea, sa)));
            }
            kind = IrStmt::VecPushComp {
                base: *base,
                elems: es,
                stride: *stride,
                scratch: *scratch,
            };
        },
        TStmt::StoreIndexComp {
            base,
            idx,
            elems,
            stride,
        } => {
            let mut es: Vec<(u32, Ty, u32)> = Vec::with_capacity(elems.len());
            for (off, ty, e) in elems.iter() {
                es.push((*off, *ty, lower_expr(e, ea, sa)));
            }
            kind = IrStmt::StoreIndexComp {
                base: *base,
                idx: lower_expr(idx, ea, sa),
                elems: es,
                stride: *stride,
            };
        },
        TStmt::MemCopy { dst, src, len } => {
            kind = IrStmt::MemCopy {
            dst: lower_expr(dst, ea, sa),
            src: lower_expr(src, ea, sa),
            len: lower_expr(len, ea, sa),
        };
        },
        TStmt::VecClone { dst, src, stride } => {
            kind = IrStmt::VecClone {
            dst: *dst,
            src: *src,
            stride: *stride,
        };
        },
        TStmt::MoveVec { dst, src } => {
            kind = IrStmt::MoveVec {
            dst: *dst,
            src: *src,
        };
        },
        TStmt::VecExtend {
            dst,
            src,
            stride,
            scratch,
        } => {
            kind = IrStmt::VecExtend {
            dst: *dst,
            src: *src,
            stride: *stride,
            scratch: *scratch,
        };
        },
        TStmt::StrPushChar { base, ch, scratch } => {
            kind = IrStmt::StrPushChar {
            base: *base,
            ch: lower_expr(ch, ea, sa),
            scratch: *scratch,
        };
        },
        TStmt::StoreByte { addr, value } => {
            kind = IrStmt::StoreByte {
            addr: lower_expr(addr, ea, sa),
            value: lower_expr(value, ea, sa),
        };
        },
        TStmt::StoreAt { addr, value } => {
            kind = IrStmt::StoreAt {
            addr: lower_expr(addr, ea, sa),
            value: lower_expr(value, ea, sa),
        };
        },
        TStmt::StoreAtTy { addr, value, ty } => {
            kind = IrStmt::StoreAtTy {
            addr: lower_expr(addr, ea, sa),
            value: lower_expr(value, ea, sa),
            ty: *ty,
        };
        },
        TStmt::MatchEnum {
            base,
            arms,
            wild_body,
            wild_has,
        } => {
            let mut iarms: Vec<IrArm> = Vec::with_capacity(arms.len());
            for a in arms.iter() {
                let guard_has = a.guard.is_some();
                let guard = match &a.guard {
                    Some(g) => lower_expr(g, ea, sa),
                    None => 0,
                };
                iarms.push(IrArm {
                    tag: a.tag,
                    has_inner: a.has_inner,
                    inner_off: a.inner_off,
                    inner_tag: a.inner_tag,
                    binds: a.binds.clone(),
                    pre: lower_block(&a.pre, ea, sa),
                    guard,
                    guard_has,
                    body: lower_block(&a.body, ea, sa),
                });
            }
            kind = IrStmt::MatchEnum {
                base: *base,
                arms: iarms,
                wild_body: lower_block(wild_body, ea, sa),
                wild_has: *wild_has,
            };
        },
        TStmt::CallStore {
            base,
            func,
            args,
            n,
            mut_back,
        } => {
            kind = IrStmt::CallStore {
            base: *base,
            func: *func,
            args: lower_values(args, ea, sa),
            n: *n,
            mut_back: mut_back.clone(),
        };
        },
        TStmt::MultiReturn(vals) => {
            kind = IrStmt::MultiReturn(lower_values(vals, ea, sa));
        },
    }
    let id: u32 = sa.len() as u32;
    sa.push(kind);
    id
}

#[allow(unused_assignments)]
pub fn lower_expr(
    e: &TExpr,
    ea: &mut Vec<IrExpr>,
    sa: &mut Vec<IrStmt>,
) -> u32 {
    let mut kind: IrExprKind = IrExprKind::Unit;
    match e {
        TExpr::IntLit(_, v) => {
            kind = IrExprKind::IntLit(*v);
        },
        TExpr::FloatLit(_, v) => {
            kind = IrExprKind::FloatLit(*v);
        },
        TExpr::BoolLit(b) => {
            kind = IrExprKind::BoolLit(*b);
        },
        TExpr::Var { slot, .. } => {
            kind = IrExprKind::Var { slot: *slot };
        },
        TExpr::GlobalGet { gidx, .. } => {
            kind = IrExprKind::GlobalGet { gidx: *gidx };
        },
        TExpr::Unary { op, expr, .. } => {
            kind = IrExprKind::Unary {
            op: *op,
            expr: lower_expr(expr, ea, sa),
        };
        },
        TExpr::Bin {
            op,
            operand,
            lhs,
            rhs,
            ..
        } => {
            kind = IrExprKind::Bin {
            op: *op,
            operand: *operand,
            lhs: lower_expr(lhs, ea, sa),
            rhs: lower_expr(rhs, ea, sa),
        };
        },
        TExpr::Call {
            func,
            rets,
            args,
            mut_back,
        } => {
            let mut ids: Vec<u32> = Vec::with_capacity(args.len());
            for a in args.iter() {
                ids.push(lower_expr(a, ea, sa));
            }
            kind = IrExprKind::Call {
                func: *func,
                rets: rets.clone(),
                args: ids,
                mut_back: mut_back.clone(),
            };
        },
        TExpr::Cast { expr, .. } => {
            kind = IrExprKind::Cast {
            expr: lower_expr(expr, ea, sa),
        };
        },
        TExpr::Bits { ty, expr } => {
            kind = IrExprKind::Bits {
            ty: *ty,
            expr: lower_expr(expr, ea, sa),
        };
        },
        TExpr::FloatOp { kind: op, ty, expr } => {
            kind = IrExprKind::FloatOp {
            kind: *op,
            ty: *ty,
            expr: lower_expr(expr, ea, sa),
        };
        },
        TExpr::FieldGet { base, field, .. } => {
            kind = IrExprKind::FieldGet {
            base: *base,
            field: *field,
        };
        },
        TExpr::Load {
            base,
            idx,
            elem,
            off,
        } => {
            kind = IrExprKind::Load {
            base: *base,
            idx: lower_expr(idx, ea, sa),
            elem: *elem,
            off: *off,
        };
        },
        TExpr::LoadAt {
            base,
            idx,
            stride,
            off,
            ty,
        } => {
            kind = IrExprKind::LoadAt {
            base: *base,
            idx: lower_expr(idx, ea, sa),
            stride: *stride,
            off: *off,
            ty: *ty,
        };
        },
        TExpr::LoadByte { base, idx } => {
            kind = IrExprKind::LoadByte {
            base: *base,
            idx: lower_expr(idx, ea, sa),
        };
        },
        TExpr::If { cond, blocks, .. } => {
            if let crate::typecheck::IfPl::One { then_block, then_val, then_has, else_block, else_val, else_has } = &**blocks {
            kind = IrExprKind::If {
            cond: lower_expr(cond, ea, sa),
            then_block: lower_block(then_block, ea, sa),
            then_val: if *then_has {
                lower_expr(then_val, ea, sa)
            } else {
                0
            },
            then_has: *then_has,
            else_block: lower_block(else_block, ea, sa),
            else_val: if *else_has {
                lower_expr(else_val, ea, sa)
            } else {
                0
            },
            else_has: *else_has,
        };
            }
        },
        TExpr::Unreachable(_) => {
            kind = IrExprKind::Unreachable;
        },
        TExpr::SlotRange { base, len } => {
            kind = IrExprKind::SlotRange {
                base: *base,
                len: *len,
            };
        }
        TExpr::Unit => {
            kind = IrExprKind::Unit;
        },
    }
    let id: u32 = ea.len() as u32;
    ea.push(IrExpr {
        ty: expr_ty(e),
        kind,
    });
    id
}

#[derive(Debug, Clone)]
pub struct IrFn {
    pub name: String,
    pub body: Vec<u32>,
    pub exprs: Vec<IrExpr>,
    pub stmts: Vec<IrStmt>,
}

pub fn lower_fn(name: &str, body: &Vec<TStmt>) -> IrFn {
    let mut exprs: Vec<IrExpr> = Vec::new();
    let mut stmts: Vec<IrStmt> = Vec::new();
    let ids: Vec<u32> = lower_block(body, &mut exprs, &mut stmts);
    IrFn {
        name: name.to_string(),
        body: ids,
        exprs,
        stmts,
    }
}

pub fn lower_fn_into(
    name: &str,
    body: &Vec<TStmt>,
    ea: &mut Vec<IrExpr>,
    sa: &mut Vec<IrStmt>,
    out_body: &mut Vec<u32>,
) {
    let n: usize = name.len();
    out_body.clear();
    let ids: Vec<u32> = lower_block(body, ea, sa);
    let mut i: usize = 0;
    while i < ids.len() {
        out_body.push(ids[i]);
        i += 1;
    }
    let _ = n;
}

pub fn lower_program(prog: &crate::typecheck::Program) -> Vec<IrFn> {
    let mut out: Vec<IrFn> = Vec::with_capacity(prog.funcs.len());
    for f in prog.funcs.iter() {
        let item: IrFn = lower_fn(&f.name, &f.body);
        out.push(item);
    }
    out
}
