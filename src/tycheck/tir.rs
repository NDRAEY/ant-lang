use crate::{
    lex::{span::Span, token::Token},
    parse::ast::{AssignOp, BinOp, DeclInit, FieldAccess, Lit, UnOp},
    resolve::symbol::SymbolId,
    tycheck::ty::TypeId,
};
use thin_vec::ThinVec;

#[derive(Clone, Debug)]
pub struct StructFieldInit {
    pub span: Span,
    pub name: String,
    pub value: Expr,
}

#[derive(Clone, Debug)]
pub enum StructInitFields {
    Named(ThinVec<StructFieldInit>),
    Ordered(ThinVec<Expr>),
}

#[derive(Clone, Debug)]
pub enum ExprKind {
    Lit(Lit),
    Tuple(ThinVec<Expr>),
    Array(ThinVec<Expr>),
    Struct {
        ty: SymbolId,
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
        ty: TypeId,
    },
    Id(SymbolId),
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
    SizeOf(TypeId),
    Proc {
        params: Vec<ProcParam>,
        result: TypeId,
        block: Block,
    },
}

#[derive(Clone, Debug)]
pub struct Expr {
    pub span: Span,
    pub kind: ExprKind,
    pub ty: TypeId,
}

#[derive(Clone, Debug)]
pub enum DeferKind {
    Single(Box<Stmt>),
    Block(Block),
}

#[derive(Clone, Debug)]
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

#[derive(Clone, Debug)]
pub struct Stmt {
    pub span: Span,
    pub kind: StmtKind,
}

#[derive(Clone, Debug)]
pub struct Block {
    pub span: Span,
    pub stmts: Vec<Stmt>,
}

#[derive(Clone, Debug)]
pub struct StructField {
    pub span: Span,
    pub name: String,
    pub ty: TypeId,
}

#[derive(Clone, Debug)]
pub struct EnumMember {
    pub span: Span,
    pub sym: SymbolId,
    pub value: Option<Expr>,
}

#[derive(Clone, Debug)]
pub struct ProcParam {
    pub span: Span,
    pub name: String,
    pub sym: SymbolId,
    pub ty: TypeId,
}

#[derive(Clone, Debug)]
pub enum ConstValue {
    Struct {
        fields: Vec<StructField>,
    },
    Enum {
        ty: Option<TypeId>,
        members: Vec<EnumMember>,
    },
    Proc {
        params: Vec<ProcParam>,
        result: TypeId,
        block: Block,
    },
    ExternProc {
        name: String,
        params: Vec<ProcParam>,
        result: TypeId,
    },
    Type(TypeId),
    Value(Expr),
}

impl ConstValue {
    pub(crate) fn has_closing_brace(&self) -> bool {
        match self {
            ConstValue::Struct { .. } | ConstValue::Enum { .. } | ConstValue::Proc { .. } => true,
            ConstValue::ExternProc { .. } | ConstValue::Type(_) | ConstValue::Value(_) => false,
        }
    }
}

#[derive(Clone, Debug)]
pub struct ConstDecl {
    pub sym: SymbolId,
    pub ty: TypeId,
    pub value: ConstValue,
}

#[derive(Clone, Debug)]
pub struct VarDecl {
    pub sym: SymbolId,
    pub ty: TypeId,
    pub value: Option<Expr>,
}

#[derive(Clone, Debug)]
pub enum DeclKind {
    Const(ConstDecl),
    Var(VarDecl),
}

#[derive(Clone, Debug)]
pub struct Decl {
    pub span: Span,
    pub kind: DeclKind,
    pub init: DeclInit,
}

impl Decl {
    pub(crate) fn requires_semi(&self) -> bool {
        match &self.kind {
            DeclKind::Const(decl) => !decl.value.has_closing_brace(),
            DeclKind::Var(_) => true,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Directive {
    pub name: String,
    pub args: Vec<Token>,
}

#[derive(Clone, Debug, Default)]
pub struct Program {
    pub declarations: Vec<Decl>,
    pub directives: Vec<Directive>,
}
