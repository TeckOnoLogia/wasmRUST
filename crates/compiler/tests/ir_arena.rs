use compiler::ast::{BinOp, Ty, UnOp};
use compiler::ir::{lower_expr, lower_stmt, IrExprKind, IrStmt};
use compiler::typecheck::{IfPl, TExpr, TStmt};

fn int(v: i64) -> Box<TExpr> {
    Box::new(TExpr::IntLit(Ty::I32, v))
}

#[test]
fn lower_bin_baum_auf_ids() {
    let root = TExpr::Bin {
        op: BinOp::Add,
        ty: Ty::I32,
        operand: Ty::I32,
        lhs: int(2),
        rhs: Box::new(TExpr::Unary {
            op: UnOp::Neg,
            ty: Ty::I32,
            expr: int(3),
        }),
    };
    let mut arena = Vec::new();
    let mut stmts = Vec::new();
    let id = lower_expr(&root, &mut arena, &mut stmts);
    assert_eq!(id, 3);
    assert_eq!(arena.len(), 4);
    match &arena[id as usize].kind {
        IrExprKind::Bin { lhs, rhs, .. } => {
            assert_eq!(*lhs, 0);
            assert_eq!(*rhs, 2);
        }
        _ => panic!("root ist kein Bin"),
    }
    match &arena[2].kind {
        IrExprKind::Unary { expr, .. } => assert_eq!(*expr, 1),
        _ => panic!("kein Unary"),
    }
    for e in arena.iter() {
        match &e.kind {
            IrExprKind::Bin { lhs, rhs, .. } => {
                assert!((*lhs as usize) < arena.len());
                assert!((*rhs as usize) < arena.len());
            }
            IrExprKind::Unary { expr, .. } | IrExprKind::Cast { expr } => {
                assert!((*expr as usize) < arena.len());
            }
            _ => {}
        }
    }
}

#[test]
fn lower_call_und_fieldids() {
    let call = TExpr::Call {
        func: 2,
        rets: vec![Ty::I32],
        args: vec![
            TExpr::Var {
                slot: 5,
                ty: Ty::I32,
            },
            TExpr::FieldGet {
                base: 1,
                field: 2,
                ty: Ty::I32,
            },
        ],
        mut_back: Vec::new(),
    };
    let mut arena = Vec::new();
    let mut stmts = Vec::new();
    let id = lower_expr(&call, &mut arena, &mut stmts);
    assert_eq!(arena.len(), 3);
    match &arena[id as usize].kind {
        IrExprKind::Call { func, args, .. } => {
            assert_eq!(*func, 2);
            assert_eq!(args.len(), 2);
            assert_eq!(args[0], 0);
            assert_eq!(args[1], 1);
            match &arena[args[1] as usize].kind {
                IrExprKind::FieldGet { base, field } => {
                    assert_eq!(*base, 1);
                    assert_eq!(*field, 2);
                }
                _ => panic!("arg kein FieldGet"),
            }
        }
        _ => panic!("root kein Call"),
    }
}

#[test]
fn lower_if_mit_bloecken() {
    let e = TExpr::If {
        cond: int(1),
        ty: Ty::I32,
        blocks: Box::new(IfPl::One {
            then_block: vec![TStmt::Return {
                value: int(9),
                has: true,
            }],
            then_val: int(2),
            then_has: true,
            else_block: vec![TStmt::Void(int(0))],
            else_val: int(3),
            else_has: true,
        }),
    };
    let mut arena = Vec::new();
    let mut stmts = Vec::new();
    let id = lower_expr(&e, &mut arena, &mut stmts);
    assert_eq!(arena.len(), 6);
    match &arena[id as usize].kind {
        IrExprKind::If {
            cond,
            then_block,
            then_val,
            else_block,
            else_val,
            ..
        } => {
            assert!((*cond as usize) < arena.len());
            assert!((*then_val as usize) < arena.len());
            assert!((*else_val as usize) < arena.len());
            assert_eq!(then_block.len(), 1);
            assert!((then_block[0] as usize) < stmts.len());
            assert!(matches!(stmts[then_block[0] as usize], IrStmt::Return { .. }));
            assert_eq!(else_block.len(), 1);
            assert!((else_block[0] as usize) < stmts.len());
        }
        _ => panic!("root kein If"),
    }
}

#[test]
fn lower_while_statement() {
    let st = TStmt::While {
        cond: Box::new(TExpr::IntLit(Ty::Bool, 1)),
        body: vec![
            TStmt::Assign {
                slot: 1,
                value: int(4),
            },
            TStmt::Continue,
        ],
    };
    let mut exprs = Vec::new();
    let mut stmts = Vec::new();
    let out = lower_stmt(&st, &mut exprs, &mut stmts);
    match &stmts[out as usize] {
        IrStmt::While { body, .. } => {
            assert_eq!(body.len(), 2);
            assert!(matches!(stmts[body[1] as usize], IrStmt::Continue));
        }
        _ => panic!("kein while"),
    }
    assert_eq!(stmts.len(), 3);
}

fn ids_ok_expr(ea: &Vec<compiler::ir::IrExpr>, sa_len: usize) -> bool {
    for e in ea.iter() {
        match &e.kind {
            IrExprKind::Unary { expr, .. } | IrExprKind::Cast { expr } | IrExprKind::Bits { expr, .. } => {
                if (*expr as usize) >= ea.len() {
                    return false;
                }
            }
            IrExprKind::Bin { lhs, rhs, .. } => {
                if (*lhs as usize) >= ea.len() || (*rhs as usize) >= ea.len() {
                    return false;
                }
            }
            IrExprKind::Call { args, .. } => {
                for a in args.iter() {
                    if (*a as usize) >= ea.len() {
                        return false;
                    }
                }
            }
            IrExprKind::Load { idx, .. }
            | IrExprKind::LoadAt { idx, .. }
            | IrExprKind::LoadByte { idx, .. } => {
                if (*idx as usize) >= ea.len() {
                    return false;
                }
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
                if (*cond as usize) >= ea.len() {
                    return false;
                }
                if *then_has && (*then_val as usize) >= ea.len() {
                    return false;
                }
                if *else_has && (*else_val as usize) >= ea.len() {
                    return false;
                }
                for b in then_block.iter().chain(else_block.iter()) {
                    if (*b as usize) >= sa_len {
                        return false;
                    }
                }
            }
            _ => {}
        }
    }
    true
}

fn ids_ok_stmt(sa: &Vec<IrStmt>, ea_len: usize) -> bool {
    for s in sa.iter() {
        match s {
            IrStmt::Let { init, init_has, .. } => {
                if *init_has && (*init as usize) >= ea_len {
                    return false;
                }
            }
            IrStmt::Assign { value, .. } => {
                if (*value as usize) >= ea_len {
                    return false;
                }
            }
            IrStmt::Return { value, has } => {
                if *has && (*value as usize) >= ea_len {
                    return false;
                }
            }
            IrStmt::While { cond, body } => {
                if (*cond as usize) >= ea_len || !ids_ok_block(body, sa.len()) {
                    return false;
                }
            }
            IrStmt::Loop { body } => {
                if !ids_ok_block(body, sa.len()) {
                    return false;
                }
            }
            IrStmt::Drop(e) | IrStmt::Void(e) => {
                if (*e as usize) >= ea_len {
                    return false;
                }
            }
            IrStmt::InitGroup { values, .. } | IrStmt::AssignGroup { values, .. } => {
                if !ids_ok_block(values, ea_len) {
                    return false;
                }
            }
            IrStmt::AssignField { value, .. } => {
                if (*value as usize) >= ea_len {
                    return false;
                }
            }
            IrStmt::SetEnum { payloads, .. } => {
                for (_, e) in payloads.iter() {
                    if (*e as usize) >= ea_len {
                        return false;
                    }
                }
            }
            IrStmt::StoreIndex { idx, value, .. } => {
                if (*idx as usize) >= ea_len || (*value as usize) >= ea_len {
                    return false;
                }
            }
            IrStmt::VecPush { value, .. } => {
                if (*value as usize) >= ea_len {
                    return false;
                }
            }
            IrStmt::VecPushStr { ptr, len, .. } | IrStmt::MemCopy { dst: ptr, src: len, .. } => {
                if (*ptr as usize) >= ea_len || (*len as usize) >= ea_len {
                    return false;
                }
            }
            IrStmt::VecPushComp { elems, .. } => {
                for (_, _, e) in elems.iter() {
                    if (*e as usize) >= ea_len {
                        return false;
                    }
                }
            }
            IrStmt::StoreIndexComp { idx, elems, .. } => {
                if (*idx as usize) >= ea_len {
                    return false;
                }
                for (_, _, e) in elems.iter() {
                    if (*e as usize) >= ea_len {
                        return false;
                    }
                }
            }
            IrStmt::StrPushChar { ch, .. } => {
                if (*ch as usize) >= ea_len {
                    return false;
                }
            }
            IrStmt::StoreByte { addr, value } | IrStmt::StoreAt { addr, value } => {
                if (*addr as usize) >= ea_len || (*value as usize) >= ea_len {
                    return false;
                }
            }
            IrStmt::StoreAtTy { addr, value, .. } => {
                if (*addr as usize) >= ea_len || (*value as usize) >= ea_len {
                    return false;
                }
            }
            IrStmt::MatchEnum { arms, wild_body, wild_has, .. } => {
                for a in arms.iter() {
                    if a.guard_has && (a.guard as usize) >= ea_len {
                        return false;
                    }
                    if !ids_ok_block(&a.pre, sa.len()) || !ids_ok_block(&a.body, sa.len()) {
                        return false;
                    }
                }
                if *wild_has && !ids_ok_block(wild_body, sa.len()) {
                    return false;
                }
            }
            IrStmt::CallStore { args, .. } => {
                if !ids_ok_block(args, ea_len) {
                    return false;
                }
            }
            IrStmt::MultiReturn(vals) => {
                if !ids_ok_block(vals, ea_len) {
                    return false;
                }
            }
            _ => {}
        }
    }
    true
}

fn ids_ok_block(ids: &Vec<u32>, len: usize) -> bool {
    for id in ids.iter() {
        if (*id as usize) >= len {
            return false;
        }
    }
    true
}

#[test]
fn lower_alle_beispiele_mit_id_check() {
    use compiler::ir::{lower_block, IrStmt};
    use std::path::Path;
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/rust100");
    let files = [
        "asserts.rs",
        "enums.rs",
        "f64_math.rs",
        "float_cast.rs",
        "i64_math.rs",
        "loops.rs",
        "never_if.rs",
        "never_loop.rs",
        "never_match.rs",
        "options.rs",
        "rpn.rs",
        "sorting.rs",
        "state_machine.rs",
        "strings.rs",
        "toggle.rs",
        "tokenizer.rs",
        "tuple.rs",
        "unreachable_arm.rs",
        "vec_struct.rs",
        "while_let.rs",
    ];
    for name in files {
        let src = std::fs::read_to_string(dir.join(name)).expect("beispiel");
        let ast = compiler::parser::parse(&src).expect("parse");
        let prog = compiler::typecheck::check(ast).expect("check");
        let mut ea = Vec::new();
        let mut sa: Vec<IrStmt> = Vec::new();
        for f in prog.funcs.iter() {
            lower_block(&f.body, &mut ea, &mut sa);
        }
        assert!(
            ids_ok_expr(&ea, sa.len()),
            "{name}: IrExpr-ID außerhalb der Arena"
        );
        assert!(
            ids_ok_stmt(&sa, ea.len()),
            "{name}: IrStmt-ID außerhalb der Arena"
        );
        assert!(!ea.is_empty(), "{name}: leere Arena");
    }
}
