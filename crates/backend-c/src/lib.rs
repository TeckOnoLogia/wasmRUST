use compiler::ast::{BinOp, Ty, UnOp};
use compiler::typecheck::{IfPl, Program, TExpr, TStmt, TMatchArm, TFn};

fn cty(t: Ty) -> &'static str {
    match t {
        Ty::I32 | Ty::U8 => "int32_t",
        Ty::I64 => "int64_t",
        Ty::F32 => "float",
        Ty::F64 => "double",
        Ty::Bool => "bool",
        Ty::Str | Ty::Unit => "int32_t",
    }
}

fn elem_bytes(t: Ty) -> u32 {
    match t {
        Ty::U8 => 1,
        Ty::I64 | Ty::F64 => 8,
        Ty::Str => 12,
        _ => 4,
    }
}

fn int_ty(t: Ty) -> bool {
    matches!(t, Ty::I32 | Ty::I64 | Ty::Bool | Ty::U8)
}

fn float_ty(t: Ty) -> bool {
    matches!(t, Ty::F32 | Ty::F64)
}

fn user_cname(f: &TFn) -> String {
    if f.export {
        cname(&f.name)
    } else {
        format!("rt_{}", cname(&f.name))
    }
}

fn cname(name: &str) -> String {
    let mut out = String::new();
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' {
            out.push(ch);
        } else {
            out.push('_');
        }
    }
    out
}

fn func_index(prog: &Program, func: u32) -> Result<usize, String> {
    if func < 2 {
        return Err(String::from(
            "C-Backend: builtin (alloc/str_eq) nur als ausdruck",
        ));
    }
    let idx = (func - 2) as usize;
    if idx >= prog.funcs.len() {
        return Err(format!("C-Backend: unbekannter fn-index {func}"));
    }
    Ok(idx)
}

fn ret_type(idx: usize, rets: &[Ty]) -> String {
    if rets.is_empty() {
        String::from("void")
    } else if rets.len() == 1 {
        String::from(cty(rets[0]))
    } else {
        format!("rt_ret_{idx}")
    }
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
        TExpr::Call { rets, .. } => rets.first().copied().unwrap_or(Ty::Unit),
        TExpr::If { ty, .. } => *ty,
        TExpr::Unreachable(t) => *t,
        TExpr::SlotRange { .. } => Ty::Unit,
        TExpr::Unit => Ty::Unit,
    }
}

fn mut_back_slots(mut_back: &[(u32, Vec<Ty>)]) -> usize {
    let mut n: usize = 0;
    for (_b, tys) in mut_back {
        n += tys.len();
    }
    n
}

fn block_diverges(stmts: &[TStmt]) -> bool {
    for st in stmts {
        match st {
            TStmt::Return { .. } | TStmt::MultiReturn(_) | TStmt::Break | TStmt::Continue => {
                return true;
            }
            _ => {}
        }
    }
    false
}

const PRELUDE: &str = r#"#include <stdint.h>
#include <stdbool.h>
float sqrtf(float);
double sqrt(double);
float floorf(float);
double floor(double);
float ceilf(float);
double ceil(double);
float truncf(float);
double trunc(double);
float nearbyintf(float);
double nearbyint(double);
#if !defined(RT_FREESTANDING)
#include <stdio.h>
#endif

#if defined(_WIN64)
typedef unsigned long long rt_size;
#else
typedef unsigned long rt_size;
#endif

extern void *memcpy(void *dst, const void *src, rt_size n);
extern void *memmove(void *dst, const void *src, rt_size n);
extern int memcmp(const void *a, const void *b, rt_size n);
extern void abort(void);

#define RT_MEM_SIZE (64u * 1024u * 1024u)
static unsigned char rt_mem[RT_MEM_SIZE];
static int32_t rt_hp = 1024;

static void rt_trap(const char *msg) {
#if defined(RT_FREESTANDING)
    (void)msg;
#else
    fprintf(stderr, "wasmrustwasm: %s\n", msg);
#endif
    abort();
}

static void rt_check_addr(int32_t a, int32_t n) {
    if (a < 0 || n < 0 ||
        ((uint64_t)(uint32_t)a + (uint64_t)(uint32_t)n) > (uint64_t)RT_MEM_SIZE) {
        rt_trap("oob");
    }
}

static int32_t rt_alloc(int32_t n) {
    if (n < 0) {
        rt_trap("alloc: negative groesse");
    }
    int32_t p = rt_hp;
    int32_t nn = (n + 7) & ~7;
    if ((int64_t)p + (int64_t)nn > (int64_t)RT_MEM_SIZE) {
        rt_trap("speicher erschoepft");
    }
    rt_hp = p + nn;
    return p;
}

static int32_t rt_load_i32(int32_t a) {
    int32_t v;
    memcpy(&v, rt_mem + a, 4);
    return v;
}

static int64_t rt_load_i64(int32_t a) {
    int64_t v;
    memcpy(&v, rt_mem + a, 8);
    return v;
}

static float rt_load_f32(int32_t a) {
    float v;
    memcpy(&v, rt_mem + a, 4);
    return v;
}

static double rt_load_f64(int32_t a) {
    double v;
    memcpy(&v, rt_mem + a, 8);
    return v;
}

static int32_t rt_load_u8(int32_t a) {
    return (int32_t)rt_mem[a];
}

static int32_t rt_ld_i32_ck(int32_t a) {
    rt_check_addr(a, 4);
    return rt_load_i32(a);
}

static int64_t rt_ld_i64_ck(int32_t a) {
    rt_check_addr(a, 8);
    return rt_load_i64(a);
}

static float rt_ld_f32_ck(int32_t a) {
    rt_check_addr(a, 4);
    return rt_load_f32(a);
}

static double rt_ld_f64_ck(int32_t a) {
    rt_check_addr(a, 8);
    return rt_load_f64(a);
}

static int32_t rt_ld_u8_ck(int32_t a) {
    rt_check_addr(a, 1);
    return rt_load_u8(a);
}

static void rt_store_i32(int32_t a, int32_t v) {
    memcpy(rt_mem + a, &v, 4);
}

static void rt_store_i64(int32_t a, int64_t v) {
    memcpy(rt_mem + a, &v, 8);
}

static void rt_store_f32(int32_t a, float v) {
    memcpy(rt_mem + a, &v, 4);
}

static void rt_store_f64(int32_t a, double v) {
    memcpy(rt_mem + a, &v, 8);
}

static void rt_store_u8(int32_t a, int32_t v) {
    rt_mem[a] = (unsigned char)(v & 0xff);
}

static void rt_memcopy(int32_t dst, int32_t src, int32_t len) {
    if (len <= 0) {
        return;
    }
    memmove(rt_mem + dst, rt_mem + src, (rt_size)len);
}

static int32_t rt_streq(int32_t p1, int32_t l1, int32_t p2, int32_t l2) {
    if (l1 != l2) {
        return 0;
    }
    if (l1 == 0) {
        return 1;
    }
    return memcmp(rt_mem + p1, rt_mem + p2, (rt_size)l1) == 0 ? 1 : 0;
}

static void rt_vec_grow(int32_t *ptr, int32_t *len, int32_t *cap, int32_t stride) {
    if (*len < *cap) {
        return;
    }
    int32_t ncap = *cap * 2 + 1;
    int32_t np = rt_alloc(ncap * stride);
    if (*len > 0) {
        rt_memcopy(np, *ptr, *len * stride);
    }
    *ptr = np;
    *cap = ncap;
}

static void rt_vec_extend(
    int32_t *dptr,
    int32_t *dlen,
    int32_t *dcap,
    int32_t sptr,
    int32_t slen,
    int32_t stride
) {
    int32_t need = *dlen + slen;
    if (need > *dcap) {
        int32_t ncap = *dcap * 2 + 1;
        if (ncap < need) {
            ncap = need;
        }
        int32_t np = rt_alloc(ncap * stride);
        if (*dlen > 0) {
            rt_memcopy(np, *dptr, *dlen * stride);
        }
        *dptr = np;
        *dcap = ncap;
    }
    if (slen > 0) {
        rt_memcopy(*dptr + *dlen * stride, sptr, slen * stride);
    }
    *dlen = need;
}

static void rt_vec_clone(
    int32_t *dptr,
    int32_t *dlen,
    int32_t *dcap,
    int32_t sptr,
    int32_t slen,
    int32_t stride
) {
    *dptr = rt_alloc(slen * stride);
    if (slen > 0) {
        rt_memcopy(*dptr, sptr, slen * stride);
    }
    *dlen = slen;
    *dcap = slen;
}

static void rt_str_push(int32_t *ptr, int32_t *len, int32_t ch) {
    int32_t nl = *len + 1;
    int32_t np = rt_alloc(nl);
    if (*len > 0) {
        rt_memcopy(np, *ptr, *len);
    }
    rt_store_u8(np + *len, ch);
    *ptr = np;
    *len = nl;
}

static int32_t rt_div_i32(int32_t a, int32_t b) {
    if (b == 0) {
        rt_trap("division durch null");
    }
    if (a == (-2147483647 - 1) && b == -1) {
        rt_trap("division overflow");
    }
    return a / b;
}

static int32_t rt_rem_i32(int32_t a, int32_t b) {
    if (b == 0) {
        rt_trap("rest durch null");
    }
    if (a == (-2147483647 - 1) && b == -1) {
        rt_trap("rest overflow");
    }
    return a % b;
}

static int64_t rt_div_i64(int64_t a, int64_t b) {
    if (b == 0) {
        rt_trap("division durch null");
    }
    if (a == (-9223372036854775807LL - 1) && b == -1) {
        rt_trap("division overflow");
    }
    return a / b;
}

static int64_t rt_rem_i64(int64_t a, int64_t b) {
    if (b == 0) {
        rt_trap("rest durch null");
    }
    if (a == (-9223372036854775807LL - 1) && b == -1) {
        rt_trap("rest overflow");
    }
    return a % b;
}

static void rt_bounds(int32_t idx, int32_t len) {
    if (idx < 0 || idx >= len) {
        rt_trap("index ausserhalb des bereichs");
    }
}

static int32_t rt_f32_bits(float v) {
    int32_t r;
    memcpy(&r, &v, 4);
    return r;
}

static int64_t rt_f64_bits(double v) {
    int64_t r;
    memcpy(&r, &v, 8);
    return r;
}

static float rt_bits_f32(int32_t v) {
    float r;
    memcpy(&r, &v, 4);
    return r;
}

static double rt_bits_f64(int64_t v) {
    double r;
    memcpy(&r, &v, 8);
    return r;
}

static int32_t rt_f32_to_i32(float v) {
    if (v != v) return 0;
    if (v >= 2147483647.0f) return 2147483647;
    if (v <= -2147483648.0f) return -2147483647 - 1;
    return (int32_t)v;
}

static int32_t rt_f64_to_i32(double v) {
    if (v != v) return 0;
    if (v >= 2147483647.0) return 2147483647;
    if (v <= -2147483648.0) return -2147483647 - 1;
    return (int32_t)v;
}

static int64_t rt_f32_to_i64(float v) {
    if (v != v) return 0;
    if (v >= 9223372036854775807.0f) return 9223372036854775807LL;
    if (v <= -9223372036854775808.0f) return -9223372036854775807LL - 1;
    return (int64_t)v;
}

static int64_t rt_f64_to_i64(double v) {
    if (v != v) return 0;
    if (v >= 9223372036854775807.0) return 9223372036854775807LL;
    if (v <= -9223372036854775808.0) return -9223372036854775807LL - 1;
    return (int64_t)v;
}
"#;

struct Emit<'a> {
    prog: &'a Program,
    out: String,
    indent: usize,
    tmp: u32,
    lit: u32,
    cur_fn: usize,
}

impl<'a> Emit<'a> {
    fn line(&mut self, s: &str) {
        for _ in 0..self.indent {
            self.out.push_str("    ");
        }
        self.out.push_str(s);
        self.out.push('\n');
    }

    fn emit_block(&mut self, stmts: &[TStmt]) -> Result<String, String> {
        let saved = self.indent;
        self.indent = 0;
        let mut out = String::new();
        for st in stmts {
            out.push_str(&self.stmt(st)?);
        }
        self.indent = saved;
        Ok(out)
    }

    fn load(&self, addr: String, ty: Ty) -> String {
        match ty {
            Ty::I64 => format!("rt_load_i64({addr})"),
            Ty::F32 => format!("rt_load_f32({addr})"),
            Ty::F64 => format!("rt_load_f64({addr})"),
            Ty::U8 => format!("rt_load_u8({addr})"),
            _ => format!("rt_load_i32({addr})"),
        }
    }

    fn store(&self, addr: String, ty: Ty, value: String) -> String {
        match ty {
            Ty::I64 => format!("rt_store_i64({addr}, (int64_t)({value}));"),
            Ty::F32 => format!("rt_store_f32({addr}, (float)({value}));"),
            Ty::F64 => format!("rt_store_f64({addr}, (double)({value}));"),
            Ty::U8 => format!("rt_store_u8({addr}, (int32_t)({value}));"),
            _ => format!("rt_store_i32({addr}, (int32_t)({value}));"),
        }
    }

    fn call_name(&mut self, func: u32, args: &[TExpr]) -> Result<String, String> {
        if func == 0 {
            if args.len() != 1 {
                return Err(String::from("C-Backend: alloc erwartet 1 argument"));
            }
            let a = self.expr(&args[0])?;
            return Ok(format!("rt_alloc((int32_t)({a}))"));
        }
        if func == 1 {
            if args.len() != 4 {
                return Err(String::from("C-Backend: str_eq erwartet 4 argumente"));
            }
            let mut parts: Vec<String> = Vec::new();
            for a in args {
                parts.push(self.expr(a)?);
            }
            return Ok(format!(
                "rt_streq((int32_t)({}), (int32_t)({}), (int32_t)({}), (int32_t)({}))",
                parts[0], parts[1], parts[2], parts[3]
            ));
        }
        let idx = func_index(self.prog, func)?;
        let name = user_cname(&self.prog.funcs[idx]);
        let mut parts: Vec<String> = Vec::new();
        for a in args {
            parts.push(self.expr(a)?);
        }
        Ok(format!("{name}({})", parts.join(", ")))
    }

    fn mut_copies(&self, r: &str, start: usize, mut_back: &[(u32, Vec<Ty>)]) -> String {
        let mut out = String::new();
        let mut gi = start;
        for (b, tys) in mut_back {
            let mut sj: usize = 0;
            while sj < tys.len() {
                out.push_str(&format!("l{} = {}.f{}; ", b + sj as u32, r, gi));
                gi += 1;
                sj += 1;
            }
        }
        out
    }

    fn expr(&mut self, e: &TExpr) -> Result<String, String> {
        match e {
            TExpr::SlotRange { .. } => Err(String::from(
                "C-Backend: SlotRange nur in MultiReturn erlaubt",
            )),
            TExpr::IntLit(t, v) => Ok(match t {
                Ty::I64 => format!("((int64_t){v}LL)"),
                _ => format!("((int32_t){v})"),
            }),
            TExpr::FloatLit(t, v) => {
                let mut text = format!("{v}");
                if !text.contains('.') && v.abs() >= 1.0e19 {
                    text = format!("{v:e}");
                }
                if *t == Ty::F32 {
                    Ok(format!("((float){text})"))
                } else {
                    Ok(format!("((double){text})"))
                }
            }
            TExpr::BoolLit(b) => Ok(if *b {
                String::from("true")
            } else {
                String::from("false")
            }),
            TExpr::Var { slot, .. } => Ok(format!("l{slot}")),
            TExpr::GlobalGet { gidx, .. } => {
                let mut gn: String = String::new();
                if (*gidx as usize) < self.prog.globals.len() {
                    gn = cname(&self.prog.globals[*gidx as usize].name);
                }
                Ok(gn)
            }
            TExpr::FieldGet { base, field, .. } => Ok(format!("l{}", base + field)),
            TExpr::Unary { op, ty, expr } => {
                let inner = self.expr(expr)?;
                let op_text = match op {
                    UnOp::Neg => "-",
                    UnOp::Not => {
                        if *ty == Ty::Bool {
                            "!"
                        } else {
                            "~"
                        }
                    }
                };
                Ok(format!("({op_text}({inner}))"))
            }
            TExpr::Bin {
                op,
                operand,
                lhs,
                rhs,
                ..
            } => {
                let a = self.expr(lhs)?;
                let b = self.expr(rhs)?;
                if int_ty(*operand) {
                    if *op == BinOp::Div {
                        let helper = if *operand == Ty::I64 {
                            "rt_div_i64"
                        } else {
                            "rt_div_i32"
                        };
                        return Ok(format!("{helper}(({a}), ({b}))"));
                    }
                    if *op == BinOp::Mod {
                        let helper = if *operand == Ty::I64 {
                            "rt_rem_i64"
                        } else {
                            "rt_rem_i32"
                        };
                        return Ok(format!("{helper}(({a}), ({b}))"));
                    }
                }
                let mut op_text = match op {
                    BinOp::Add => "+",
                    BinOp::Sub => "-",
                    BinOp::Mul => "*",
                    BinOp::Div => "/",
                    BinOp::Mod => "%",
                    BinOp::Shl => "<<",
                    BinOp::Shr => ">>",
                    BinOp::BitAnd => "&",
                    BinOp::BitOr => "|",
                    BinOp::BitXor => "^",
                    BinOp::Eq => "==",
                    BinOp::Ne => "!=",
                    BinOp::Lt => "<",
                    BinOp::Le => "<=",
                    BinOp::Gt => ">",
                    BinOp::Ge => ">=",
                    BinOp::And => "&&",
                    BinOp::Or => "||",
                };
                if (*op == BinOp::And || *op == BinOp::Or) && *operand != Ty::Bool {
                    if *op == BinOp::And {
                        op_text = "&";
                    } else {
                        op_text = "|";
                    }
                }
                Ok(format!("(({a}) {op_text} ({b}))"))
            }
            TExpr::Cast { ty, expr } => {
                let from = expr_ty(expr);
                let inner = self.expr(expr)?;
                if float_ty(from) && int_ty(*ty) {
                    let helper = match (from, ty) {
                        (Ty::F32, Ty::I64) => "rt_f32_to_i64",
                        (Ty::F64, Ty::I64) => "rt_f64_to_i64",
                        (Ty::F32, _) => "rt_f32_to_i32",
                        (Ty::F64, _) => "rt_f64_to_i32",
                        _ => unreachable!(),
                    };
                    return Ok(format!("{helper}({inner})"));
                }
                Ok(format!("(({}) ({inner}))", cty(*ty)))
            }
            TExpr::Bits { ty, expr } => {
                let inner = self.expr(expr)?;
                if *ty == Ty::I32 {
                    Ok(format!("rt_f32_bits({inner})"))
                } else if *ty == Ty::I64 {
                    Ok(format!("rt_f64_bits({inner})"))
                } else if *ty == Ty::F32 {
                    Ok(format!("rt_bits_f32({inner})"))
                } else {
                    Ok(format!("rt_bits_f64({inner})"))
                }
            }
            TExpr::FloatOp { kind, ty, expr } => {
                let inner = self.expr(expr)?;
                let k: u32 = *kind;
                let mut fname: &str = "sqrt";
                if k == 1 {
                    fname = "floor";
                } else if k == 2 {
                    fname = "ceil";
                } else if k == 3 {
                    fname = "trunc";
                } else if k == 4 {
                    fname = "nearbyint";
                }
                let mut name2: String = fname.to_string();
                if *ty == Ty::F32 {
                    name2 = format!("{fname}f");
                }
                Ok(format!("{name2}({inner})"))
            }
            TExpr::Call {
                func,
                rets,
                args,
                mut_back,
            } => {
                if rets.len() > 1 {
                    return Err(String::from(
                        "C-Backend: multi-return aufruf nur als CallStore",
                    ));
                }
                let call = self.call_name(*func, args)?;
                if mut_back.is_empty() {
                    return Ok(call);
                }
                let idx = func_index(self.prog, *func)?;
                let total = self.prog.funcs[idx].rets.len();
                let tmp = format!("mb{}", self.tmp);
                self.tmp += 1;
                if total == 1 {
                    if mut_back_slots(mut_back) != 1 {
                        return Err(String::from(
                            "C-Backend: mut-only aufruf mit falscher slot-zahl",
                        ));
                    }
                    let ty = cty(self.prog.funcs[idx].rets[0]);
                    let mut s = format!("({{ {ty} {tmp} = {call}; ");
                    for (b, _tys) in mut_back {
                        s.push_str(&format!("l{b} = {tmp}; "));
                    }
                    s.push_str("})");
                    return Ok(s);
                }
                let mut s = format!("({{ rt_ret_{idx} {tmp} = {call}; ");
                s.push_str(&self.mut_copies(&tmp, rets.len(), mut_back));
                if rets.is_empty() {
                    s.push_str("})");
                } else {
                    s.push_str(&format!("{tmp}.f0; }})"));
                }
                Ok(s)
            }
            TExpr::Load {
                base,
                idx,
                elem,
                off,
            } => {
                let i = self.expr(idx)?;
                let stride = elem_bytes(*elem);
                let mut addr = format!("l{base} + ((int32_t)({i})) * {stride}");
                if *off != 0 {
                    addr.push_str(&format!(" + {off}"));
                }
                let load = self.load(addr, *elem);
                Ok(format!(
                    "(rt_bounds((int32_t)({i}), l{}), {load})",
                    base + 1
                ))
            }
            TExpr::LoadAt {
                base,
                idx,
                stride,
                off,
                ty,
            } => {
                let i = self.expr(idx)?;
                let mut addr = format!("l{base} + ((int32_t)({i})) * {stride}");
                if *off != 0 {
                    addr.push_str(&format!(" + {off}"));
                }
                let fname: &str = match *ty {
                    Ty::I64 => "rt_ld_i64_ck",
                    Ty::F32 => "rt_ld_f32_ck",
                    Ty::F64 => "rt_ld_f64_ck",
                    Ty::U8 => "rt_ld_u8_ck",
                    _ => "rt_ld_i32_ck",
                };
                Ok(format!("{fname}({addr})"))
            }
            TExpr::LoadByte { base, idx } => {
                let i = self.expr(idx)?;
                Ok(format!(
                    "rt_ld_u8_ck(l{base} + (int32_t)({i}))"
                ))
            }
            TExpr::If { cond, ty, blocks } => {
                if let IfPl::One { then_block, then_val, then_has, else_block, else_val, else_has } = &**blocks {
                let c = self.expr(cond)?;
                let unit = *ty == Ty::Unit;
                let tmp = format!("t{}", self.tmp);
                self.tmp += 1;
                let mut s = String::new();
                s.push_str("({ ");
                if !unit {
                    s.push_str(&format!("{} {tmp}; ", cty(*ty)));
                }
                s.push_str(&format!("if ({c}) {{ "));
                s.push_str(&self.emit_block(then_block)?);
                if *then_has {
                    let v = self.expr(then_val)?;
                    if unit || expr_ty(then_val) == Ty::Unit {
                        s.push_str(&format!("(void)({v}); "));
                    } else {
                        s.push_str(&format!("{tmp} = {v}; "));
                    }
                } else if !unit && !block_diverges(then_block) {
                    return Err(String::from("C-Backend: if-zweig ohne wert"));
                }
                s.push_str("} else { ");
                s.push_str(&self.emit_block(else_block)?);
                if *else_has {
                    let v = self.expr(else_val)?;
                    if unit || expr_ty(else_val) == Ty::Unit {
                        s.push_str(&format!("(void)({v}); "));
                    } else {
                        s.push_str(&format!("{tmp} = {v}; "));
                    }
                } else if !unit && !block_diverges(else_block) {
                    return Err(String::from("C-Backend: if-else zweig ohne wert"));
                }
                if unit {
                    s.push_str("} })");
                } else {
                    s.push_str(&format!("}} {tmp}; }})"));
                }
                return Ok(s);
                }
                Ok(String::from("0"))
            }
            TExpr::Unreachable(_) => Ok(String::from("(rt_trap(\"unreachable\"), 0)")),
            TExpr::Unit => Ok(String::from("0")),
        }
    }

    fn match_chain(
        &mut self,
        base: u32,
        arms: &[TMatchArm],
        wild_body: &[TStmt],
        wild_has: bool,
        i: usize,
    ) -> Result<String, String> {
        if i >= arms.len() {
            if wild_has {
                return self.emit_block(wild_body);
            }
            return Ok(String::new());
        }
        let arm = &arms[i];
        let mut s = String::new();
        s.push_str(&self.emit_block(&arm.pre)?);
        let mut cond = format!("l{base} == {}", arm.tag);
        if arm.has_inner {
            cond.push_str(&format!(" && l{} == {}", base + arm.inner_off, arm.inner_tag));
        }
        s.push_str(&format!("if ({cond}) {{ "));
        for (bind, src) in &arm.binds {
            s.push_str(&format!("l{bind} = l{src}; "));
        }
        if let Some(guard) = &arm.guard {
            let g = self.expr(guard)?;
            s.push_str(&format!("if ({g}) {{ "));
            s.push_str(&self.emit_block(&arm.body)?);
            s.push_str("} else { ");
            s.push_str(&self.match_chain(base, arms, wild_body, wild_has, i + 1)?);
            s.push_str("} ");
        } else {
            s.push_str(&self.emit_block(&arm.body)?);
        }
        s.push_str("} else { ");
        s.push_str(&self.match_chain(base, arms, wild_body, wild_has, i + 1)?);
        s.push_str("} ");
        Ok(s)
    }

    fn stmt(&mut self, st: &TStmt) -> Result<String, String> {
        match st {
            TStmt::Let { slot, init, init_has } => {
                if *init_has {
                    let v = self.expr(init)?;
                    Ok(format!("l{slot} = {v};\n"))
                } else {
                    Ok(String::new())
                }
            }
            TStmt::Assign { slot, value } => {
                let v = self.expr(value)?;
                Ok(format!("l{slot} = {v};\n"))
            }
            TStmt::GlobalSet { gidx, value, .. } => {
                let v = self.expr(value)?;
                let mut gn: String = String::new();
                if (*gidx as usize) < self.prog.globals.len() {
                    gn = cname(&self.prog.globals[*gidx as usize].name);
                }
                Ok(format!("{gn} = {v};\n"))
            }
            TStmt::AssignField { base, field, value } => {
                let v = self.expr(value)?;
                Ok(format!("l{} = {v};\n", base + field))
            }
            TStmt::Return { value, has } => {
                let rets = &self.prog.funcs[self.cur_fn].rets;
                if rets.len() > 1 {
                    return Err(String::from(
                        "C-Backend: Return in multi-return funktion (MultiReturn erwartet)",
                    ));
                }
                if *has {
                    let v = self.expr(value)?;
                    Ok(format!("return {v};\n"))
                } else {
                    Ok(String::from("return;\n"))
                }
            }
            TStmt::MultiReturn(vals) => {
                let idx = self.cur_fn;
                let rets = &self.prog.funcs[idx].rets;
                let mut cnt: usize = 0;
                for v in vals.iter() {
                    match v {
                        TExpr::SlotRange { len, .. } => cnt += *len as usize,
                        _ => cnt += 1,
                    }
                }
                if rets.len() != cnt {
                    return Err(format!(
                        "C-Backend: MultiReturn {} werte, funktion erwartet {}",
                        cnt,
                        rets.len()
                    ));
                }
                if cnt == 0 {
                    return Ok(String::from("return;\n"));
                }
                let mut parts: Vec<String> = Vec::new();
                for v in vals {
                    match v {
                        TExpr::SlotRange { base, len } => {
                            let mut j: u32 = 0;
                            while j < *len {
                                parts.push(format!("l{}", base + j));
                                j += 1;
                            }
                        }
                        _ => {
                            parts.push(self.expr(v)?);
                        }
                    }
                }
                if cnt == 1 {
                    return Ok(format!("return {};\n", parts[0]));
                }
                Ok(format!("return (rt_ret_{idx}){{ {} }};\n", parts.join(", ")))
            }
            TStmt::While { cond, body } => {
                let c = self.expr(cond)?;
                let mut s = format!("while ({c}) {{\n");
                s.push_str(&self.emit_block(body)?);
                s.push_str("}\n");
                Ok(s)
            }
            TStmt::Loop { body } => {
                let mut s = String::from("for (;;) {\n");
                s.push_str(&self.emit_block(body)?);
                s.push_str("}\n");
                Ok(s)
            }
            TStmt::Break => Ok(String::from("break;\n")),
            TStmt::Continue => Ok(String::from("continue;\n")),
            TStmt::Void(e) | TStmt::Drop(e) => {
                if let TExpr::Call { func, rets, args, .. } = e.as_ref() {
                    if rets.len() > 1 {
                        let call = self.call_name(*func, args)?;
                        return Ok(format!("{call};\n"));
                    }
                }
                let v = self.expr(e)?;
                Ok(format!("(void)({v});\n"))
            }
            TStmt::InitGroup { base, values } | TStmt::AssignGroup { base, values } => {
                let mut s = String::new();
                for (i, v) in values.iter().enumerate() {
                    let e = self.expr(v)?;
                    s.push_str(&format!("l{} = {e};\n", base + i as u32));
                }
                Ok(s)
            }
            TStmt::InitVt { .. } => Err(String::from(
                "C-Backend: vtable-dispatch (InitVt) nicht unterstützt",
            )),
            TStmt::InitStr { base, lit } => {
                let id = self.lit;
                self.lit += 1;
                let mut bytes = String::new();
                for b in lit.as_bytes() {
                    bytes.push_str(&format!("0x{b:02x}, "));
                }
                let mut s = String::new();
                s.push_str(&format!(
                    "static const unsigned char rt_lit_{id}[] = {{ {bytes}0x00 }};\n"
                ));
                s.push_str(&format!(
                    "{{ static int32_t p = -1; if (p < 0) {{ p = rt_alloc((int32_t)sizeof(rt_lit_{id})); memcpy(rt_mem + p, rt_lit_{id}, sizeof(rt_lit_{id})); }} l{base} = p; l{} = (int32_t)sizeof(rt_lit_{id}) - 1; }}\n",
                    base + 1
                ));
                Ok(s)
            }
            TStmt::SetEnum {
                base,
                tag,
                payloads,
            } => {
                let mut vals: Vec<String> = Vec::new();
                for (_off, pe) in payloads {
                    vals.push(self.expr(pe)?);
                }
                let mut s = format!("l{base} = {tag};\n");
                for (j, (off, _)) in payloads.iter().enumerate() {
                    s.push_str(&format!("l{} = {};\n", base + off, vals[j]));
                }
                Ok(s)
            }
            TStmt::MatchEnum {
                base,
                arms,
                wild_body,
                wild_has,
            } => {
                let chain = self.match_chain(*base, arms, wild_body, *wild_has, 0)?;
                Ok(format!("{{ {chain}}}\n"))
            }
            TStmt::StoreIndex {
                base,
                idx,
                value,
                elem,
                off,
            } => {
                let i = self.expr(idx)?;
                let v = self.expr(value)?;
                let stride = elem_bytes(*elem);
                let mut addr = format!("l{base} + ((int32_t)({i})) * {stride}");
                if *off != 0 {
                    addr.push_str(&format!(" + {off}"));
                }
                let store = self.store(addr, *elem, v);
                Ok(format!("rt_bounds((int32_t)({i}), l{});\n{store}\n", base + 1))
            }
            TStmt::VecPush {
                base,
                value,
                elem,
                scratch: _,
            } => {
                let v = self.expr(value)?;
                let stride = elem_bytes(*elem);
                let mut s = format!(
                    "rt_vec_grow(&l{base}, &l{}, &l{}, {stride});\n",
                    base + 1,
                    base + 2
                );
                let addr = format!("l{base} + l{} * {stride}", base + 1);
                s.push_str(&self.store(addr, *elem, v));
                s.push('\n');
                s.push_str(&format!("l{} += 1;\n", base + 1));
                Ok(s)
            }
            TStmt::VecPushStr {
                base,
                ptr,
                len,
                scratch: _,
            } => {
                let p = self.expr(ptr)?;
                let l = self.expr(len)?;
                let mut s = format!(
                    "rt_vec_grow(&l{base}, &l{}, &l{}, 12);\n",
                    base + 1,
                    base + 2
                );
                s.push_str(&format!("rt_store_i32(l{base} + l{} * 12, (int32_t)({p}));\n", base + 1));
                s.push_str(&format!(
                    "rt_store_i32(l{base} + l{} * 12 + 4, (int32_t)({l}));\n",
                    base + 1
                ));
                s.push_str(&format!(
                    "rt_store_i32(l{base} + l{} * 12 + 8, 0);\n",
                    base + 1
                ));
                s.push_str(&format!("l{} += 1;\n", base + 1));
                Ok(s)
            }
            TStmt::VecPushComp {
                base,
                elems,
                stride,
                scratch: _,
            } => {
                let mut vals: Vec<String> = Vec::new();
                for (_off, _ty, e) in elems {
                    vals.push(self.expr(e)?);
                }
                let mut s = format!(
                    "rt_vec_grow(&l{base}, &l{}, &l{}, {stride});\n",
                    base + 1,
                    base + 2
                );
                s.push_str(&format!(
                    "{{ int32_t a = l{base} + l{} * {stride};\n",
                    base + 1
                ));
                for (j, (off, ty, _)) in elems.iter().enumerate() {
                    s.push_str(&format!("{}\n", self.store(format!("a + {off}"), *ty, vals[j].clone())));
                }
                s.push_str("}\n");
                s.push_str(&format!("l{} += 1;\n", base + 1));
                Ok(s)
            }
            TStmt::StoreIndexComp {
                base,
                idx,
                elems,
                stride,
            } => {
                let i = self.expr(idx)?;
                let mut vals: Vec<String> = Vec::new();
                for (_off, _ty, e) in elems {
                    vals.push(self.expr(e)?);
                }
                let mut s = format!("{{ rt_bounds((int32_t)({i}), l{});\n", base + 1);
                s.push_str(&format!("int32_t a = l{base} + ((int32_t)({i})) * {stride};\n"));
                for (j, (off, ty, _)) in elems.iter().enumerate() {
                    s.push_str(&format!("{}\n", self.store(format!("a + {off}"), *ty, vals[j].clone())));
                }
                s.push_str("}\n");
                Ok(s)
            }
            TStmt::MemCopy { dst, src, len } => {
                let d = self.expr(dst)?;
                let s0 = self.expr(src)?;
                let l = self.expr(len)?;
                Ok(format!(
                    "rt_memcopy((int32_t)({d}), (int32_t)({s0}), (int32_t)({l}));\n"
                ))
            }
            TStmt::VecClone { dst, src, stride } => Ok(format!(
                "rt_vec_clone(&l{dst}, &l{}, &l{}, l{src}, l{}, {stride});\n",
                dst + 1,
                dst + 2,
                src + 1
            )),
            TStmt::MoveVec { dst, src } => {
                let mut s = String::new();
                let mut i: u32 = 0;
                while i < 3 {
                    s.push_str(&format!("l{} = l{};\n", dst + i, src + i));
                    i += 1;
                }
                i = 0;
                while i < 3 {
                    s.push_str(&format!("l{} = 0;\n", src + i));
                    i += 1;
                }
                Ok(s)
            }
            TStmt::VecExtend {
                dst,
                src,
                stride,
                scratch: _,
            } => Ok(format!(
                "rt_vec_extend(&l{dst}, &l{}, &l{}, l{src}, l{}, {stride});\n",
                dst + 1,
                dst + 2,
                src + 1
            )),
            TStmt::StrPushChar {
                base,
                ch,
                scratch: _,
            } => {
                let c = self.expr(ch)?;
                Ok(format!(
                    "rt_str_push(&l{base}, &l{}, (int32_t)({c}));\n",
                    base + 1
                ))
            }
            TStmt::StoreByte { addr, value } => {
                let a = self.expr(addr)?;
                let v = self.expr(value)?;
                Ok(format!("rt_store_u8((int32_t)({a}), (int32_t)({v}));\n"))
            }
            TStmt::StoreAt { addr, value } => {
                let a = self.expr(addr)?;
                let v = self.expr(value)?;
                Ok(format!("rt_store_i32((int32_t)({a}), (int32_t)({v}));\n"))
            }
            TStmt::StoreAtTy { addr, value, ty } => {
                let a = self.expr(addr)?;
                let v = self.expr(value)?;
                Ok(format!("{}\n", self.store(format!("(int32_t)({a})"), *ty, v)))
            }
            TStmt::CallStore {
                base,
                func,
                args,
                n,
                mut_back,
            } => {
                if *func == 0 || *func == 1 {
                    let call = self.call_name(*func, args)?;
                    if *n == 0 {
                        return Ok(format!("{call};\n"));
                    }
                    return Ok(format!("l{base} = {call};\n"));
                }
                let idx = func_index(self.prog, *func)?;
                let rets = &self.prog.funcs[idx].rets;
                let extra = mut_back_slots(mut_back);
                if rets.len() != *n as usize + extra {
                    return Err(format!(
                        "C-Backend: CallStore erwartet {} slots (+{} mut), funktion liefert {}",
                        n,
                        extra,
                        rets.len()
                    ));
                }
                let call = self.call_name(*func, args)?;
                if rets.is_empty() {
                    return Ok(format!("{call};\n"));
                }
                if rets.len() == 1 {
                    if *n == 1 {
                        return Ok(format!("l{base} = {call};\n"));
                    }
                    if *n == 0 && extra == 1 {
                        let b0 = mut_back[0].0;
                        return Ok(format!("l{b0} = {call};\n"));
                    }
                    return Err(String::from(
                        "C-Backend: einzel-return passt nicht zu CallStore/mut_back",
                    ));
                }
                let tmp = format!("mb{}", self.tmp);
                self.tmp += 1;
                let mut s = format!("{{ rt_ret_{idx} {tmp} = {call};\n");
                let mut j: usize = 0;
                while j < *n as usize {
                    s.push_str(&format!("l{} = {tmp}.f{j};\n", base + j as u32));
                    j += 1;
                }
                s.push_str(&self.mut_copies(&tmp, *n as usize, mut_back));
                s.push_str("}\n");
                Ok(s)
            }
        }
    }
}

pub fn emit_c(prog: &Program) -> Result<String, String> {
    let mut em = Emit {
        prog,
        out: String::new(),
        indent: 0,
        tmp: 0,
        lit: 0,
        cur_fn: 0,
    };
    em.out.push_str(PRELUDE);
    em.out.push('\n');
    for (idx, f) in prog.funcs.iter().enumerate() {
        if f.rets.len() > 1 {
            em.line(&format!("typedef struct {{"));
            for (j, t) in f.rets.iter().enumerate() {
                em.line(&format!("    {} f{j};", cty(*t)));
            }
            em.line(&format!("}} rt_ret_{idx};"));
        }
    }
    em.line("");
    for g in prog.globals.iter() {
        let mut iv: String = String::from("0");
        let mut fv: f64 = 0.0;
        match g.val {
            compiler::typecheck::GlobalVal::I(v) => {
                iv = format!("{v}");
            }
            compiler::typecheck::GlobalVal::F(v) => {
                fv = v;
            }
        }
        let init: String = if g.ty == Ty::F32 || g.ty == Ty::F64 {
            format!("{fv}")
        } else if g.ty == Ty::Bool {
            if iv == "0" {
                String::from("false")
            } else {
                String::from("true")
            }
        } else {
            iv
        };
        em.line(&format!("static {} {} = {};", cty(g.ty), cname(&g.name), init));
    }
    em.line("");
    for (idx, f) in prog.funcs.iter().enumerate() {
        let ret = ret_type(idx, &f.rets);
        let mut parts: Vec<String> = Vec::new();
        for (i, t) in f.params.iter().enumerate() {
            parts.push(format!("{} l{}", cty(*t), i));
        }
        if parts.is_empty() {
            parts.push(String::from("void"));
        }
        em.line(&format!(
            "{} {}({});",
            ret,
            user_cname(f),
            parts.join(", ")
        ));
    }
    for (idx, f) in prog.funcs.iter().enumerate() {
        emit_fn(&mut em, idx, f)?;
    }
    Ok(em.out)
}

fn emit_fn(em: &mut Emit, idx: usize, f: &TFn) -> Result<(), String> {
    em.cur_fn = idx;
    let ret = ret_type(idx, &f.rets);
    let mut parts: Vec<String> = Vec::new();
    for (i, t) in f.params.iter().enumerate() {
        parts.push(format!("{} l{}", cty(*t), i));
    }
    if parts.is_empty() {
        parts.push(String::from("void"));
    }
    em.line(&format!(
        "{} {}({}) {{",
        ret,
        user_cname(f),
        parts.join(", ")
    ));
    let mut i = f.params.len();
    while i < f.locals.len() {
        em.line(&format!("{} l{} = 0;", cty(f.locals[i]), i));
        i += 1;
    }
    let body = em.emit_block(&f.body)?;
    em.out.push_str(&body);
    em.line("}");
    Ok(())
}
