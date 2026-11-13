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
    Xor,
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
        len: Token,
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
    Int(Token),
    Float(Token),
    Bool(Token),
    String(Token),
    Char(Token),
    Nil,
}

#[derive(Clone)]
pub struct StructFieldInit {
    pub span: Span,
    pub name: String,
    pub value: Expr,
}

#[derive(Clone)]
pub enum StructInitFields {
    Named(ThinVec<StructFieldInit>),
    Ordered(ThinVec<Expr>),
}

#[derive(Clone)]
pub enum FieldAccess {
    Name(String),
    Deref,
}

#[derive(Clone)]
pub enum ExprKind {
    Lit(Lit),
    Tuple(ThinVec<Expr>),
    Array(ThinVec<Expr>),
    Struct {
        ty: Box<Expr>,
        fields: StructInitFields,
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
        ty: TypeHint,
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
    Proc {
        params: Vec<ProcParam>,
        result: Option<TypeHint>,
        block: Block,
    },
}

#[derive(Clone)]
pub struct Expr {
    pub span: Span,
    pub kind: ExprKind,
}

#[derive(Clone)]
pub enum DeferKind {
    Single(Box<Stmt>),
    Block(Block),
}

#[derive(Clone)]
pub enum StmtKind {
    Decl(Decl),
    Assign {
        target: Expr,
        op: AssignOp,
        value: Expr,
    },
    If {
        condition: Expr,
        then: Block,
        else_: Option<Box<Stmt>>,
    },
    While {
        condition: Expr,
        block: Block,
    },
    For {
        init: Box<Stmt>,
        condition: Expr,
        step: Box<Stmt>,
        block: Block,
    },
    Block(Block),
    Return(Option<Expr>),
    Defer(DeferKind),
    Break,
    Continue,
    Expr(Expr),
}

impl StmtKind {
    pub fn has_closing_brace(&self) -> bool {
        match self {
            StmtKind::Decl(_)
            | StmtKind::Assign { .. }
            | StmtKind::Block(_)
            | StmtKind::Return(_)
            | StmtKind::Break
            | StmtKind::Continue
            | StmtKind::Expr(_) => false,
            StmtKind::If { .. } | StmtKind::While { .. } | StmtKind::For { .. } => true,
            StmtKind::Defer(kind) => match kind {
                DeferKind::Single(_) => false,
                DeferKind::Block(_) => true,
            },
        }
    }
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
        params: Vec<ProcParam>,
        result: Option<TypeHint>,
        block: Block,
    },
    ExternProc {
        name: String,
        params: Vec<ProcParam>,
        result: Option<TypeHint>,
    },
    Type(TypeHint),
    Value(Expr),
}

#[derive(Clone)]
pub struct ConstDecl {
    pub name: String,
    pub hint: Option<TypeHint>,
    pub value: ConstValue,
}

#[derive(Clone)]
pub struct VarDecl {
    pub name: String,
    pub hint: Option<TypeHint>,
    pub value: Expr,
}

#[derive(Clone)]
pub enum DeclKind {
    Const(ConstDecl),
    Var(VarDecl),
}

#[derive(Clone)]
pub struct Decl {
    pub span: Span,
    pub kind: DeclKind,
}

#[derive(Clone)]
pub struct Directive {
    pub name: String,
    pub args: Vec<Token>,
}

#[derive(Clone, Default)]
pub struct Program {
    pub declarations: Vec<Decl>,
    pub directives: Vec<Directive>,
}
