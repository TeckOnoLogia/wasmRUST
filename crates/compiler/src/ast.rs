#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ty {
    I32,
    I64,
    F32,
    F64,
    Bool,
    Str,
    Unit,
    U8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OptTy {
    None,
    Some_(Ty),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PayloadTy {
    Unit,
    Scalar(Ty),
    Str,
    VecScalar(Ty),
    VecNamed(String),
    Named(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypeSource {
    I32,
    I64,
    U32,
    U64,
    U8,
    U16,
    I8,
    I16,
    Usize,
    Isize,
}

impl Ty {
    pub fn is_int(t: Ty) -> bool {
        match t {
            Ty::I32 | Ty::I64 | Ty::U8 => true,
            _ => false,
        }
    }

    pub fn is_float(t: Ty) -> bool {
        match t {
            Ty::F32 | Ty::F64 => true,
            _ => false,
        }
    }

    pub fn is_num(t: Ty) -> bool {
        Ty::is_int(t) || Ty::is_float(t)
    }

    pub fn from_source(src: TypeSource) -> Ty {
        match src {
            TypeSource::I64 | TypeSource::U64 => Ty::I64,
            _ => Ty::I32,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnOp {
    Neg,
    Not,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Shl,
    Shr,
    BitAnd,
    BitOr,
    BitXor,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
}

impl BinOp {
    pub fn is_comparison(op: BinOp) -> bool {
        match op {
            BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => true,
            _ => false,
        }
    }

    pub fn is_logical(op: BinOp) -> bool {
        match op {
            BinOp::And | BinOp::Or => true,
            _ => false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Param {
    pub name: String,
    pub ty: Ty,
    pub vec_elem: Ty,
    pub vec_name: String,
    pub ty_name: String,
    pub opt_elem: Ty,
    pub opt_name: String,
    pub mutable: bool,
    pub mut_ref: bool,
    pub by_ref: bool,
}

#[derive(Debug, Clone)]
pub struct FuncDecl {
    pub name: String,
    pub module: String,
    pub vis_pub: bool,
    pub vis_scope: String,
    pub tparams: Vec<String>,
    pub bound_names: Vec<String>,
    pub bound_traits: Vec<String>,
    pub const_names: Vec<String>,
    pub const_vals: Vec<i64>,
    pub impl_tparams: Vec<String>,
    pub impl_args: Vec<String>,
    pub export: bool,
    pub params: Vec<Param>,
    pub ret: Ty,
    pub ret_name: String,
    pub ret_gen: Vec<String>,
    pub ret_opt: Ty,
    pub ret_opt_name: String,
    pub ret_opt_tuple: Vec<(Ty, String)>,
    pub ret_vec: Ty,
    pub ret_vec_name: String,
    pub ret_tuple: Vec<Ty>,
    pub ret_res: bool,
    pub ret_ok: PayloadTy,
    pub ret_err: PayloadTy,
    pub has_self: bool,
    pub self_mut: bool,
    pub is_async: bool,
    pub is_const: bool,
    pub body: Vec<Stmt>,
}

#[derive(Debug, Clone)]
pub struct StructDecl {
    pub name: String,
    pub derive_mask: u32,
    pub tparams: Vec<String>,
    pub const_names: Vec<String>,
    pub field_arr: Vec<String>,
    pub fields: Vec<(String, Ty)>,
    pub field_names: Vec<String>,
    pub field_tys: Vec<Ty>,
    pub field_custom: Vec<Option<String>>,
    pub field_custom_flat: Vec<String>,
    pub field_vec: Vec<Ty>,
    pub field_vec_name: Vec<String>,
    pub field_opt_elem: Vec<Ty>,
    pub field_opt_name: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct EnumDecl {
    pub name: String,
    pub derive_mask: u32,
    pub tparams: Vec<String>,
    pub const_names: Vec<String>,
    pub default_variant: u32,
    pub variants: Vec<(String, Vec<Ty>)>,
    pub zero_variant: String,
    pub zero_ptys: Vec<Ty>,
    pub variant_name_flat: Vec<String>,
    pub variant_ptys_flat: Vec<Ty>,
    pub variant_ptys_off: Vec<u32>,
    pub variant_custom: Vec<Vec<Option<String>>>,
    pub variant_custom_flat: Vec<Option<String>>,
    pub variant_named: Vec<Vec<String>>,
    pub variant_widths: Vec<Vec<u32>>,
    pub variant_vec_scalar: Vec<Vec<Ty>>,
    pub variant_vec_named: Vec<Vec<String>>,
    pub variant_widths_flat: Vec<u32>,
    pub variant_vec_scalar_flat: Vec<Ty>,
    pub variant_vec_named_flat: Vec<String>,
    pub variant_named_flat: Vec<String>,
    pub variant_named_off: Vec<u32>,
    pub variant_flat_off: Vec<u32>,
}


#[derive(Debug, Clone)]
pub struct ConstDecl {
    pub name: String,
    pub ty: Ty,
    pub expr: Expr,
}

#[derive(Debug, Clone)]
pub struct TypeVis {
    pub name: String,
    pub module: String,
    pub vis: String,
    pub field_vis: Vec<String>,
}

#[derive(Debug)]
pub struct AstProgram {
    pub structs: Vec<StructDecl>,
    pub enums: Vec<EnumDecl>,
    pub consts: Vec<ConstDecl>,
    pub use_globs: Vec<String>,
    pub use_glob_mods: Vec<String>,
    pub static_muts: Vec<StaticMutDecl>,
    pub funcs: Vec<FuncDecl>,
    pub exprs: Vec<Expr>,
    pub debug_types: Vec<String>,
    pub tr_names: Vec<String>,
    pub tr_req_trait: Vec<String>,
    pub tr_req_name: Vec<String>,
    pub type_vis: Vec<TypeVis>,
    pub imports: Vec<ImportDecl>,
    pub copy_types: Vec<String>,
    pub opt_vec_names: Vec<String>,
    pub ffi_strict: bool,
}

#[derive(Debug, Clone)]
pub struct ImportDecl {
    pub name: String,
    pub module: String,
    pub params: Vec<Ty>,
    pub ret: Ty,
}

#[derive(Debug, Clone)]
pub struct StaticMutDecl {
    pub name: String,
    pub ty: Ty,
    pub expr: Expr,
}

pub const NO_EXPR: u32 = 0;


#[derive(Debug, Clone)]
pub struct Arm {
    pub variant: Option<String>,
    pub inner: Option<String>,
    pub at_bind: String,
    pub binds: Vec<String>,
    pub guard: Option<Expr>,
    pub body: Vec<Stmt>,
}

#[derive(Debug, Clone)]
pub enum Stmt {
    Let {
        name: String,
        mutable: bool,
        ty: Option<Ty>,
        ty_name: Option<String>,
        vec_elem: Option<Ty>,
        vec_name: String,
        opt_elem: Option<Ty>,
        opt_name: String,
        init: Box<Expr>,
        init_has: bool,
    },
    LetTuple {
        names: Vec<String>,
        mutable: bool,
        init: Box<Expr>,
        ty_ann: Option<String>,
    },
    AssignTuple {
        names: Vec<String>,
        value: Box<Expr>,
    },
    StoreIndex {
        var: String,
        idx: u32,
        value: Box<Expr>,
    },
    StoreFieldIndex {
        var: String,
        field: String,
        idx: u32,
        value: Box<Expr>,
    },
    StoreIndex2 {
        var: String,
        idx1: u32,
        idx2: u32,
        value: Box<Expr>,
    },
    StoreFieldIndex2 {
        var: String,
        field: String,
        idx1: u32,
        idx2: u32,
        value: Box<Expr>,
    },
    StoreIndexField {
        var: String,
        field: String,
        idx: u32,
        subfield: String,
        value: Box<Expr>,
    },
    StoreElemField {
        var: String,
        idx: u32,
        field: String,
        value: Box<Expr>,
    },
    StoreFieldElemField {
        var: String,
        field: String,
        idx: u32,
        subfield: String,
        value: Box<Expr>,
    },
    Assign {
        name: String,
        value: Box<Expr>,
    },
    AssignField {
        var: String,
        field: String,
        value: Box<Expr>,
    },
    Return {
        value: Box<Expr>,
        has: bool,
    },
    Match {
        scrutinee: String,
        field: Option<String>,
        arms: Vec<Arm>,
    },
    While {
        cond: Box<Expr>,
        body: Vec<Stmt>,
    },
    For {
        var: String,
        start: Box<Expr>,
        end: Box<Expr>,
        body: Vec<Stmt>,
    },
    ForIter {
        pat: Vec<String>,
        iter: u32,
        body: Vec<Stmt>,
    },
    Loop {
        body: Vec<Stmt>,
    },
    LetElse {
        names: Vec<String>,
        tuple: bool,
        init: Box<Expr>,
        else_body: Vec<Stmt>,
    },
    WhileLet {
        expr: Box<Expr>,
        variant: String,
        tuple: bool,
        binds: Vec<String>,
        body: Vec<Stmt>,
    },
    IfLet {
        expr: Box<Expr>,
        variant: String,
        tuple: bool,
        inner_variant: Option<String>,
        tuple_vars: Vec<(u32, String, Vec<String>)>,
        binds: Vec<String>,
        then_body: Vec<Stmt>,
        else_body: Vec<Stmt>,
    },
    Break,
    Continue,
    Expr {
        expr: Box<Expr>,
    },
    Tail {
        expr: Box<Expr>,
    },
}

#[derive(Debug, Clone)]
pub enum Expr {
    IntLit {
        value: i64,
        suffix: Ty,
    },
    FloatLit {
        value: f64,
        suffix: Ty,
    },
    BoolLit(bool),
    Var(String),
    FieldGet {
        var: String,
        field: String,
    },
    MethodCall {
        var: String,
        method: String,
        args: Vec<Expr>,
    },
    Chain {
        recv: u32,
        method: String,
        args: Vec<Expr>,
    },
    Index {
        var: String,
        idx: u32,
    },
    FieldIndex {
        var: String,
        field: String,
        idx: u32,
    },
    ElemField {
        var: String,
        idx: u32,
        field: String,
    },
    FieldElemField {
        var: String,
        field: String,
        idx: u32,
        subfield: String,
    },
    ElemFieldIndex {
        var: String,
        vfield: String,
        idx1: u32,
        sub: String,
        idx2: u32,
        sub2: String,
        idx3: u32,
    },
    FieldMethodCall {
        var: String,
        field: String,
        method: String,
        args: Vec<Expr>,
    },
    TupleLit {
        items: Vec<Expr>,
    },
    EnumIs {
        expr: u32,
        name: String,
        variant: String,
    },
    OptIs {
        expr: u32,
        some: bool,
    },
    ResLit {
        ok: bool,
        arg: u32,
    },
    Unreachable,
    VecNew {
        elem: Ty,
        name: String,
        cap: u32,
    },
    VecLit {
        items: Vec<Expr>,
    },
    VecRepeat {
        elem: u32,
        count: u32,
    },
    Range {
        start: u32,
        end: u32,
        inclusive: bool,
    },
    StructLit {
        name: String,
        fields: Vec<(String, u32)>,
        base: u32,
    },
    EnumLit {
        name: String,
        variant: String,
        args: Vec<Expr>,
    },
    Unary {
        op: UnOp,
        expr: u32,
    },
    Binary {
        op: BinOp,
        lhs: u32,
        rhs: u32,
    },
    Call {
        name: String,
        args: Vec<Expr>,
    },
    Cast {
        expr: u32,
        ty: Ty,
    },
    If {
        cond: u32,
        then_block: Vec<Stmt>,
        else_block: Vec<Stmt>,
        else_has: bool,
    },
    Question {
        expr: u32,
    },
    Await {
        expr: u32,
    },
    Join {
        items: Vec<u32>,
    },
    Block {
        body: Vec<Stmt>,
    },
    AsyncBlock {
        body: Vec<Stmt>,
    },
    OptLit {
        some: bool,
        arg: u32,
    },
    MatchE {
        scrutinee: String,
        field: Option<String>,
        arms: Vec<MArm>,
        wild: Vec<MArm>,
    },
    MatchCall {
        init: u32,
        arms: Vec<MatchCallArm>,
        wild: Vec<MatchCallArm>,
    },
    StrLit {
        value: String,
    },
    StrSlice {
        recv: u32,
        start: u32,
        end: u32,
    },
    Format {
        fmt: String,
        args: Vec<Expr>,
    },
    Print {
        fmt: String,
        args: Vec<Expr>,
    },
    Closure {
        params: Vec<String>,
        tuple: bool,
        body: u32,
    },
}

#[derive(Debug, Clone)]
pub struct MArm {
    pub variant: String,
    pub inner: Option<String>,
    pub at_bind: String,
    pub binds: Vec<String>,
    pub guard: Option<Expr>,
    pub body: Vec<Stmt>,
    pub val: Option<Expr>,
}

#[derive(Debug, Clone)]
pub enum MatchPat {
    Wild,
    NonePat,
    SomeBind(String),
    SomeLit(u32),
    SomeEnum { variant: String, binds: Vec<String> },
    SomeEnumNested { variant: String, inner_variant: String },
    ResOk(String),
    ResErr(String),
}

#[derive(Debug, Clone)]
pub struct MatchCallArm {
    pub pat: MatchPat,
    pub guard: Option<Expr>,
    pub body: Vec<Stmt>,
    pub val: Option<Expr>,
}

impl Ty {
    pub fn name(self) -> &'static str {
        match self {
            Ty::I32 => "i32",
            Ty::I64 => "i64",
            Ty::F32 => "f32",
            Ty::F64 => "f64",
            Ty::Bool => "bool",
            Ty::Str => "String",
            Ty::Unit => "()",
            Ty::U8 => "u8",
        }
    }
}

pub fn parse_type_name(name: &str) -> Option<Ty> {
    match name {
        "i32" | "u32" | "u8" | "u16" | "i8" | "i16" | "usize" | "isize" => Some(Ty::I32),
        "i64" | "u64" => Some(Ty::I64),
        "f32" => Some(Ty::F32),
        "f64" => Some(Ty::F64),
        "bool" => Some(Ty::Bool),
        "char" => Some(Ty::I32),
        "Ordering" => Some(Ty::I32),
        "Duration" | "SystemTime" => Some(Ty::I64),
        "Path" | "PathBuf" => Some(Ty::Str),
        "String" | "str" => Some(Ty::Str),
        "()" => Some(Ty::Unit),
        _ => None,
    }
}

pub fn opt_from(o: OptTy) -> Option<Ty> {
    match o {
        OptTy::None => None,
        OptTy::Some_(t) => Some(t),
    }
}

pub fn opt_to(o: Option<Ty>) -> OptTy {
    if let Some(t) = o {
        return OptTy::Some_(t);
    }
    OptTy::None
}
