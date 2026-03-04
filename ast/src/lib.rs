#[derive(Debug)]
pub struct File {
    pub funcs: Box<[Func]>
}

#[derive(Debug)]
pub struct Stmt {
    pub kind: StmtKind,
}

impl Stmt {
    pub fn new(kind: StmtKind) -> Stmt {
        Stmt { kind }
    }
}

#[derive(Debug)]
pub enum StmtKind {
    Let(Let),
    Func(Func),
    Expr(Expr),
    Semi(Expr),
}

#[derive(Debug)]
pub struct Let {
    pub name: Box<str>,
    pub ty:  Option<TypeLabel>,
    pub expr: Expr,
}

#[derive(Debug)]
pub struct Func {
    pub name: Box<str>,
    pub inputs: Box<[FuncParam]>,
    pub output: TypeLabel,
    pub body: Block,
}

#[derive(Debug)]
pub struct FuncParam {
    pub name: Box<str>,
    pub ty: TypeLabel,
}

#[derive(Debug)]
pub struct Expr {
    pub kind: ExprKind,
}

impl Expr {
    pub fn new(kind: ExprKind) -> Expr {
        Expr { kind }
    }
}

#[derive(Debug)]
pub enum ExprKind {
    Block(Block),
    If {
        cond: Box<Expr>,
        body: Box<Block>,
        // must always be another If or Block
        els: Option<Box<Expr>>,
    },
    Infix(InfixOp, Box<Expr>, Box<Expr>),
    Prefix(PrefixOp, Box<Expr>, Box<Expr>),
    Var(Box<str>),
    Int(Box<str>),
    Unit,
}

#[derive(Debug)]
pub struct Block {
    pub stmts: Box<[Stmt]>,
}

#[derive(Debug)]
pub enum InfixOp {
    Add, Sub,
    Mul, Div,
}

#[derive(Debug)]
pub enum PrefixOp {
    Pos, Neg,
}

#[derive(Debug)]
pub enum TypeLabel {
    Int,
    Unit,
    Func(Box<[TypeLabel]>, Box<TypeLabel>),
}
