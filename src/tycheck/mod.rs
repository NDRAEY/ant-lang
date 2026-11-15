pub mod errors;
pub mod ty;
pub mod tir;

use crate::{
    lex::span::Span, resolve::{hir, symbol::SymbolTable}, tycheck::{
        errors::TypeCheckError,
        ty::{TypeId, TypeTable},
    },
};

pub struct TypeExpectation {
    span: Span,
    ty: TypeId,
}

impl TypeExpectation {
    pub fn new(span: Span, ty: TypeId) -> Self {
        Self { span, ty }
    }
}

pub struct TypeChecker<'a> {
    symbol_table: &'a SymbolTable,
    type_table: TypeTable,
}

impl<'a> TypeChecker<'a> {
    pub fn new(symbol_table: &'a SymbolTable) -> Self {
        Self {
            symbol_table,
            type_table: TypeTable::new(),
        }
    }

    fn infer_expr(&mut self, expr: hir::Expr, expectation: TypeExpectation) -> Result<TypeId, TypeCheckError> {
        match
    }
}
