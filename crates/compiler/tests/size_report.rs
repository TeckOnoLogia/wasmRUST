#[test]
fn ir_groessen_budget() {
    let texpr = std::mem::size_of::<compiler::typecheck::TExpr>();
    let tstmt = std::mem::size_of::<compiler::typecheck::TStmt>();
    let ast_expr = std::mem::size_of::<compiler::ast::Expr>();
    let ast_stmt = std::mem::size_of::<compiler::ast::Stmt>();
    println!("groessen: TExpr={texpr} TStmt={tstmt} Expr={ast_expr} Stmt={ast_stmt}");
    assert!(texpr <= 768, "TExpr zu groß: {texpr}");
    assert!(tstmt <= 2048, "TStmt zu groß: {tstmt}");
    assert!(ast_expr <= 2048, "Expr zu groß: {ast_expr}");
    assert!(ast_stmt <= 8192, "Stmt zu groß: {ast_stmt}");
}
