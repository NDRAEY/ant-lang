use crate::lex::{span::Span, token::Token};
use thin_vec::ThinVec;

#[derive(Clone)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Band,
    Bor,
    Xor,
    And,
    Or,
    Shl,
    Shr,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

#[derive(Clone)]
pub enum UnOp {
    Neg,
    Not,
    AddressOf,
}

#[derive(Clone)]
pub enum AssignOp {
    Default,
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Band,
    Bor,
}

#[derive(Clone)]
pub enum TypeHintKind {
    Id(String),
    Never,
    Ptr(Box<TypeHint>),
    Proc {
        params: Vec<TypeHint>,
        result: Option<Box<TypeHint>>,
    },
    Tuple(Vec<TypeHint>),
    Slice(Box<TypeHint>),
    Array {
        len: usize,
        ty: Box<TypeHint>,
    },
}

#[derive(Clone)]
pub struct TypeHint {
    pub span: Span,
    pub kind: TypeHintKind,
}

#[derive(Clone)]
pub enum Lit {
    Int(i64),
    Float(f64),
    Bool(bool),
    String(String),
    Char(char),
    Nil,
}

#[derive(Clone)]
pub struct FieldInit {
    pub name: String,
    pub value: Expr,
}

#[derive(Clone)]
pub enum InitFields {
    Named(ThinVec<FieldInit>),
    Ordered(ThinVec<Expr>),
}

#[derive(Clone)]
pub enum FieldAccess {
    Name(String),
    Number(i64),
    Deref,
}

#[derive(Clone)]
pub enum ExprKind {
    Lit(Lit),
    Tuple(ThinVec<Expr>),
    Array(ThinVec<Expr>),
    Struct {
        name: Box<Expr>,
        fields: InitFields,
    },
    Bin {
        lhs: Box<Expr>,
        rhs: Box<Expr>,
        op: BinOp,
    },
    Un {
        value: Box<Expr>,
        op: UnOp,
    },
    Cast {
        value: Box<Expr>,
        target: TypeHint,
    },
    Id(String),
    Field {
        value: Box<Expr>,
        kind: FieldAccess,
    },
    Index {
        value: Box<Expr>,
        index: Box<Expr>,
    },
    Call {
        value: Box<Expr>,
        args: ThinVec<Expr>,
    },
    SizeOf(TypeHint),
}

#[derive(Clone)]
pub struct Expr {
    pub span: Span,
    pub kind: ExprKind,
}

#[derive(Clone)]
pub enum DeferKind {
    Single(Expr),
    Block(Block),
}

#[derive(Clone)]
pub enum StmtKind {
    Decl(Box<Decl>),
    Assign {
        target: Expr,
        op: AssignOp,
        value: Option<Expr>,
    },
    If {
        cond: Expr,
        then: Block,
        else_: Option<Box<Stmt>>,
    },
    While {
        cond: Expr,
        block: Block,
    },
    For {
        init: Box<Stmt>,
        cond: Expr,
        step: Box<Stmt>,
        block: Block,
    },
    Return(Option<Box<Expr>>),
    Defer(DeferKind),
    Break,
    Continue,
    Expr(Expr),
}

#[derive(Clone)]
pub struct Stmt {
    pub span: Span,
    pub kind: StmtKind,
}

#[derive(Clone)]
pub struct Block {
    pub span: Span,
    pub stmts: Vec<Stmt>,
}

#[derive(Clone)]
pub struct StructField {
    pub span: Span,
    pub name: String,
    pub hint: TypeHint,
}

#[derive(Clone)]
pub struct EnumMember {
    pub span: Span,
    pub name: String,
    pub value: Option<Box<Expr>>,
}

#[derive(Clone)]
pub struct ProcParam {
    pub span: Span,
    pub name: String,
    pub hint: TypeHint,
}

#[derive(Clone)]
pub enum ConstValue {
    Struct {
        fields: Vec<StructField>,
    },
    Enum {
        members: Vec<EnumMember>,
    },
    Proc {
        parameters: Vec<ProcParam>,
        result: Option<TypeHint>,
        block: Block,
    },
    ExternProc {
        parameters: Vec<ProcParam>,
        result: Option<TypeHint>,
        name: String,
    },
    Type(TypeHint),
    Value(Expr),
}

#[derive(Clone)]
pub struct ConstDecl {
    pub name: String,
    pub hint: TypeHint,
    pub value: ConstValue,
}

#[derive(Clone)]
pub struct VarDecl {
    pub name: String,
    pub hint: TypeHint,
    pub value: ConstValue,
}

#[derive(Clone)]
pub enum DeclKind {
    Const(ThinVec<ConstDecl>),
    Vars(ThinVec<VarDecl>),
}

#[derive(Clone)]
pub struct Decl {
    pub span: Span,
    pub kind: DeclKind,
}

#[derive(Clone)]
pub struct Directive {
    name: String,
    params: Vec<Token>,
}

#[derive(Clone)]
pub struct Program {
    declarations: Vec<Decl>,
    directives: Vec<Directive>,
}
