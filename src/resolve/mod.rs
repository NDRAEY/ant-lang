pub mod errors;
pub mod hir;
pub mod symbol;

use miette::NamedSource;
use thin_vec::ThinVec;

use crate::{
    ctxt::{
        CompileCtxt,
        source_map::{FileId, SourceMap},
    },
    lex::span::Span,
    parse::ast,
    resolve::{
        errors::ResolveError,
        hir::{ExprKind, Program, TypeHint},
        symbol::{SymbolId, SymbolKind, SymbolTable},
    },
};
use std::{collections::HashMap, sync::Arc};

pub struct Scope {
    pub symbols: HashMap<String, SymbolId>,
}

impl Scope {
    pub fn new() -> Self {
        return Self {
            symbols: HashMap::new(),
        };
    }

    /// Returns `false` if symbol is already defined and symbol kind is const
    pub fn insert(&mut self, table: &SymbolTable, name: &str, sym: SymbolId) -> bool {
        if self.symbols.contains_key(name) && table.lookup(sym).kind == SymbolKind::Const {
            return false;
        }

        self.symbols.insert(name.to_owned(), sym);
        true
    }

    pub fn resolve(&self, name: &str) -> Option<SymbolId> {
        self.symbols.get(name).copied()
    }
}

pub struct Resolver<'a> {
    ctxt: &'a CompileCtxt,
    symbol_table: SymbolTable,
    scopes_chain: Vec<Scope>,
}

impl<'a> Resolver<'a> {
    pub fn new(ctxt: &'a CompileCtxt) -> Self {
        Self {
            ctxt,
            symbol_table: SymbolTable::new(),
            scopes_chain: Vec::new(),
        }
    }

    fn named_source(&self, file: FileId) -> Arc<NamedSource<String>> {
        self.ctxt.source_map.get(file).clone()
    }

    pub fn lookup(&self, span: Span, name: &str) -> Result<SymbolId, ResolveError> {
        for scope in self.scopes_chain.iter().rev() {
            if let Some(sym) = scope.resolve(name) {
                return Ok(sym);
            }
        }

        Err(ResolveError::UndefinedName {
            name: name.to_string(),
            src: self.named_source(span.file),
            span: span.span,
        })
    }

    pub fn insert(&mut self, span: Span, name: &str, sym: SymbolId) -> Result<(), ResolveError> {
        if self
            .scopes_chain
            .last_mut()
            .expect("(bug) scopes chain is empty")
            .insert(&self.symbol_table, &name, sym)
        {
            Ok(())
        } else {
            Err(ResolveError::ConstRedefinition {
                name: name.to_owned(),
                src: self.named_source(span.file),
                span: span.span,
            })
        }
    }

    fn resolve_tuple_expr(
        &mut self,
        vec: ThinVec<ast::Expr>,
    ) -> Result<hir::ExprKind, ResolveError> {
        Ok(hir::ExprKind::Tuple(
            vec.into_iter()
                .map(|a| self.resolve_expr(a))
                .collect::<Result<ThinVec<hir::Expr>, ResolveError>>()?,
        ))
    }

    fn resolve_array_expr(
        &mut self,
        vec: ThinVec<ast::Expr>,
    ) -> Result<hir::ExprKind, ResolveError> {
        Ok(hir::ExprKind::Array(
            vec.into_iter()
                .map(|a| self.resolve_expr(a))
                .collect::<Result<ThinVec<hir::Expr>, ResolveError>>()?,
        ))
    }

    fn resolve_type_hint(&mut self, hint: ast::TypeHint) -> Result<hir::TypeHint, ResolveError> {
        Ok(hir::TypeHint {
            span: hint.span,
            kind: match hint.kind {
                ast::TypeHintKind::Id(name) => {
                    hir::TypeHintKind::Id(self.lookup(hint.span, &name)?)
                }
                ast::TypeHintKind::Never => hir::TypeHintKind::Never,
                ast::TypeHintKind::Ptr(hint) => {
                    hir::TypeHintKind::Ptr(Box::new(self.resolve_type_hint(*hint)?))
                }
                ast::TypeHintKind::Proc { params, result } => hir::TypeHintKind::Proc {
                    params: params
                        .into_iter()
                        .map(|p| self.resolve_type_hint(p))
                        .collect::<Result<Vec<TypeHint>, ResolveError>>()?,
                    result: match result {
                        Some(result) => Some(Box::new(self.resolve_type_hint(*result)?)),
                        None => None,
                    },
                },
                ast::TypeHintKind::Tuple(tys) => hir::TypeHintKind::Tuple(
                    tys.into_iter()
                        .map(|p| self.resolve_type_hint(p))
                        .collect::<Result<Vec<TypeHint>, ResolveError>>()?,
                ),
                ast::TypeHintKind::Slice(ty) => {
                    hir::TypeHintKind::Slice(Box::new(self.resolve_type_hint(*ty)?))
                }
                ast::TypeHintKind::Array { len, ty } => hir::TypeHintKind::Array {
                    len,
                    ty: Box::new(self.resolve_type_hint(*ty)?),
                },
            },
        })
    }

    fn resolve_struct_expr(
        &mut self,
        ty: Box<ast::Expr>,
        fields: ast::StructInitFields,
    ) -> Result<hir::ExprKind, ResolveError> {
        Ok(hir::ExprKind::Struct {
            ty: match ty.kind {
                ast::ExprKind::Id(id) => self.lookup(ty.span, &id)?,
                _ => {
                    return Err(ResolveError::InvalidStructLit {
                        src: self.named_source(ty.span.file),
                        span: ty.span.span,
                    });
                }
            },
            fields: match fields {
                ast::StructInitFields::Named(vec) => hir::StructInitFields::Named(
                    vec.into_iter()
                        .map(|f| {
                            Ok(hir::StructFieldInit {
                                span: f.span,
                                name: f.name,
                                value: self.resolve_expr(f.value)?,
                            })
                        })
                        .collect::<Result<ThinVec<hir::StructFieldInit>, ResolveError>>()?,
                ),
                ast::StructInitFields::Ordered(vec) => hir::StructInitFields::Ordered(
                    vec.into_iter()
                        .map(|e| Ok(self.resolve_expr(e)?))
                        .collect::<Result<ThinVec<hir::Expr>, ResolveError>>()?,
                ),
            },
        })
    }

    fn resolve_expr(&mut self, expr: ast::Expr) -> Result<hir::Expr, ResolveError> {
        Ok(hir::Expr {
            span: expr.span,
            kind: match expr.kind {
                ast::ExprKind::Lit(lit) => hir::ExprKind::Lit(lit),
                ast::ExprKind::Tuple(vec) => self.resolve_tuple_expr(vec)?,
                ast::ExprKind::Array(vec) => self.resolve_array_expr(vec)?,
                ast::ExprKind::Struct { ty, fields } => self.resolve_struct_expr(ty, fields)?,
                ast::ExprKind::Bin { lhs, rhs, op } => todo!(),
                ast::ExprKind::Un { value, op } => todo!(),
                ast::ExprKind::Cast { value, ty } => todo!(),
                ast::ExprKind::Id(_) => todo!(),
                ast::ExprKind::Field { value, kind } => todo!(),
                ast::ExprKind::Index { value, index } => todo!(),
                ast::ExprKind::Call { value, args } => todo!(),
                ast::ExprKind::SizeOf(type_hint) => todo!(),
                ast::ExprKind::Proc {
                    params,
                    result,
                    block,
                } => todo!(),
            },
        })
    }

    fn resolve_decl_kind(
        &mut self,
        decl_kind: ast::DeclKind,
    ) -> Result<hir::DeclKind, ResolveError> {
        todo!()
    }

    fn resolve_decl(&mut self, decl: ast::Decl) -> Result<hir::Decl, ResolveError> {
        let (name, kind) = match &decl.kind {
            ast::DeclKind::Const(a) => (a.name.clone(), SymbolKind::Const),
            ast::DeclKind::Var(a) => (a.name.clone(), SymbolKind::Var),
        };
        let sym = self.symbol_table.fresh(decl.span.file, kind);
        self.insert(decl.span, &name, sym)?;

        Ok(hir::Decl {
            span: decl.span,
            kind: self.resolve_decl_kind(decl.kind),
            init: decl.init,
        })
    }

    pub fn resolve(mut self, files: Vec<ast::File>) -> Result<Program, ResolveError> {
        let mut program = Program::default();

        for file in files {
            for decl in file.declarations {
                program.declarations.push(self.resolve_decl(decl)?);
            }
        }

        Ok(program)
    }
}
