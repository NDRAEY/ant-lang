pub mod errors;
pub mod hir;
pub mod symbol;

use crate::{
    ctxt::{CompileCtxt, source_map::FileId},
    lex::span::Span,
    parse::ast::{self, AssignOp, BinOp, UnOp},
    resolve::{
        errors::ResolveError,
        hir::Program,
        symbol::{Symbol, SymbolId, SymbolKind, SymbolTable},
    },
};
use miette::NamedSource;
use std::{collections::HashMap, sync::Arc};
use thin_vec::ThinVec;

#[derive(Default)]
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
                        .collect::<Result<Vec<hir::TypeHint>, ResolveError>>()?,
                    result: match result {
                        Some(result) => Some(Box::new(self.resolve_type_hint(*result)?)),
                        None => None,
                    },
                },
                ast::TypeHintKind::Tuple(tys) => hir::TypeHintKind::Tuple(
                    tys.into_iter()
                        .map(|p| self.resolve_type_hint(p))
                        .collect::<Result<Vec<hir::TypeHint>, ResolveError>>()?,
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

    fn resolve_bin_expr(
        &mut self,
        lhs: Box<ast::Expr>,
        rhs: Box<ast::Expr>,
        op: BinOp,
    ) -> Result<hir::ExprKind, ResolveError> {
        Ok(hir::ExprKind::Bin {
            lhs: Box::new(self.resolve_expr(*lhs)?),
            rhs: Box::new(self.resolve_expr(*rhs)?),
            op,
        })
    }

    fn resolve_un_expr(
        &mut self,
        value: Box<ast::Expr>,
        op: UnOp,
    ) -> Result<hir::ExprKind, ResolveError> {
        Ok(hir::ExprKind::Un {
            value: Box::new(self.resolve_expr(*value)?),
            op,
        })
    }

    fn resolve_cast_expr(
        &mut self,
        value: Box<ast::Expr>,
        ty: ast::TypeHint,
    ) -> Result<hir::ExprKind, ResolveError> {
        Ok(hir::ExprKind::Cast {
            value: Box::new(self.resolve_expr(*value)?),
            ty: self.resolve_type_hint(ty)?,
        })
    }

    fn resolve_id_expr(&mut self, span: Span, name: String) -> Result<hir::ExprKind, ResolveError> {
        Ok(hir::ExprKind::Id(self.lookup(span, &name)?))
    }

    fn resolve_field_expr(
        &mut self,
        value: Box<ast::Expr>,
        kind: ast::FieldAccess,
    ) -> Result<hir::ExprKind, ResolveError> {
        Ok(hir::ExprKind::Field {
            value: Box::new(self.resolve_expr(*value)?),
            kind,
        })
    }

    fn resolve_index_expr(
        &mut self,
        value: Box<ast::Expr>,
        index: Box<ast::Expr>,
    ) -> Result<hir::ExprKind, ResolveError> {
        Ok(hir::ExprKind::Index {
            value: Box::new(self.resolve_expr(*value)?),
            index: Box::new(self.resolve_expr(*index)?),
        })
    }

    fn resolve_call_expr(
        &mut self,
        value: Box<ast::Expr>,
        args: ThinVec<ast::Expr>,
    ) -> Result<hir::ExprKind, ResolveError> {
        Ok(hir::ExprKind::Call {
            value: Box::new(self.resolve_expr(*value)?),
            args: args
                .into_iter()
                .map(|a| self.resolve_expr(a))
                .collect::<Result<ThinVec<hir::Expr>, ResolveError>>()?,
        })
    }

    fn resolve_size_of_expr(&mut self, ty: ast::TypeHint) -> Result<hir::ExprKind, ResolveError> {
        Ok(hir::ExprKind::SizeOf(self.resolve_type_hint(ty)?))
    }

    fn resolve_proc_expr(
        &mut self,
        params: Vec<ast::ProcParam>,
        result: Option<ast::TypeHint>,
        block: ast::Block,
    ) -> Result<hir::ExprKind, ResolveError> {
        self.scopes_chain.push(Scope::default());
        let expr = Ok(hir::ExprKind::Proc {
            params: params
                .into_iter()
                .map(|p| {
                    Ok(hir::ProcParam {
                        span: p.span,
                        name: p.name,
                        hint: self.resolve_type_hint(p.hint)?,
                    })
                })
                .collect::<Result<Vec<_>, ResolveError>>()?,
            result: match result {
                Some(result) => Some(self.resolve_type_hint(result)?),
                None => None,
            },
            block: self.resolve_block(block)?,
        });
        let _ = self.scopes_chain.pop();

        expr
    }

    fn resolve_expr(&mut self, expr: ast::Expr) -> Result<hir::Expr, ResolveError> {
        Ok(hir::Expr {
            span: expr.span,
            kind: match expr.kind {
                ast::ExprKind::Lit(lit) => hir::ExprKind::Lit(lit),
                ast::ExprKind::Tuple(vec) => self.resolve_tuple_expr(vec)?,
                ast::ExprKind::Array(vec) => self.resolve_array_expr(vec)?,
                ast::ExprKind::Struct { ty, fields } => self.resolve_struct_expr(ty, fields)?,
                ast::ExprKind::Bin { lhs, rhs, op } => self.resolve_bin_expr(lhs, rhs, op)?,
                ast::ExprKind::Un { value, op } => self.resolve_un_expr(value, op)?,
                ast::ExprKind::Cast { value, ty } => self.resolve_cast_expr(value, ty)?,
                ast::ExprKind::Id(id) => self.resolve_id_expr(expr.span, id)?,
                ast::ExprKind::Field { value, kind } => self.resolve_field_expr(value, kind)?,
                ast::ExprKind::Index { value, index } => self.resolve_index_expr(value, index)?,
                ast::ExprKind::Call { value, args } => self.resolve_call_expr(value, args)?,
                ast::ExprKind::SizeOf(ty) => self.resolve_size_of_expr(ty)?,
                ast::ExprKind::Proc {
                    params,
                    result,
                    block,
                } => self.resolve_proc_expr(params, result, block)?,
            },
        })
    }

    fn resolve_assign_stmt(
        &mut self,
        target: ast::Expr,
        op: AssignOp,
        value: ast::Expr,
    ) -> Result<hir::StmtKind, ResolveError> {
        Ok(hir::StmtKind::Assign {
            target: self.resolve_expr(target)?,
            op,
            value: self.resolve_expr(value)?,
        })
    }

    fn resolve_if_stmt(
        &mut self,
        condition: ast::Expr,
        then: ast::Block,
        else_: Option<Box<ast::Stmt>>,
    ) -> Result<hir::StmtKind, ResolveError> {
        self.scopes_chain.push(Scope::default());
        let then = self.resolve_block(then)?;
        let _ = self.scopes_chain.pop();

        Ok(hir::StmtKind::If {
            condition: self.resolve_expr(condition)?,
            then,
            else_: match else_ {
                Some(stmt) => Some(Box::new(self.resolve_stmt(*stmt)?)),
                None => None,
            },
        })
    }

    fn resolve_while_stmt(
        &mut self,
        condition: ast::Expr,
        block: ast::Block,
    ) -> Result<hir::StmtKind, ResolveError> {
        self.scopes_chain.push(Scope::default());
        let block = self.resolve_block(block)?;
        let _ = self.scopes_chain.pop();

        Ok(hir::StmtKind::While {
            condition: self.resolve_expr(condition)?,
            block,
        })
    }

    fn resolve_for_stmt(
        &mut self,
        init: Box<ast::Stmt>,
        condition: ast::Expr,
        step: Box<ast::Stmt>,
        block: ast::Block,
    ) -> Result<hir::StmtKind, ResolveError> {
        self.scopes_chain.push(Scope::default());
        let init = self.resolve_stmt(*init)?;
        let step = self.resolve_stmt(*step)?;
        let block = self.resolve_block(block)?;
        let _ = self.scopes_chain.pop();

        let stmt = Ok(hir::StmtKind::For {
            init: Box::new(init),
            condition: self.resolve_expr(condition)?,
            step: Box::new(step),
            block,
        });
        self.scopes_chain.pop();

        stmt
    }

    fn resolve_return_stmt(
        &mut self,
        expr: Option<ast::Expr>,
    ) -> Result<hir::StmtKind, ResolveError> {
        Ok(hir::StmtKind::Return(match expr {
            Some(expr) => Some(self.resolve_expr(expr)?),
            None => None,
        }))
    }

    fn resolve_defer_stmt(
        &mut self,
        defer_kind: ast::DeferKind,
    ) -> Result<hir::StmtKind, ResolveError> {
        Ok(hir::StmtKind::Defer(match defer_kind {
            ast::DeferKind::Single(stmt) => {
                hir::DeferKind::Single(Box::new(self.resolve_stmt(*stmt)?))
            }
            ast::DeferKind::Block(block) => hir::DeferKind::Block(self.resolve_block(block)?),
        }))
    }

    fn resolve_stmt(&mut self, stmt: ast::Stmt) -> Result<hir::Stmt, ResolveError> {
        Ok(hir::Stmt {
            span: stmt.span,
            kind: match stmt.kind {
                ast::StmtKind::Decl(decl) => hir::StmtKind::Decl(self.resolve_decl(decl)?),
                ast::StmtKind::Assign { target, op, value } => {
                    self.resolve_assign_stmt(target, op, value)?
                }
                ast::StmtKind::If {
                    condition,
                    then,
                    else_,
                } => self.resolve_if_stmt(condition, then, else_)?,
                ast::StmtKind::While { condition, block } => {
                    self.resolve_while_stmt(condition, block)?
                }
                ast::StmtKind::For {
                    init,
                    condition,
                    step,
                    block,
                } => self.resolve_for_stmt(init, condition, step, block)?,
                ast::StmtKind::Block(block) => hir::StmtKind::Block(self.resolve_block(block)?),
                ast::StmtKind::Return(expr) => self.resolve_return_stmt(expr)?,
                ast::StmtKind::Defer(defer_kind) => self.resolve_defer_stmt(defer_kind)?,
                ast::StmtKind::Break => hir::StmtKind::Break,
                ast::StmtKind::Continue => hir::StmtKind::Continue,
                ast::StmtKind::Expr(expr) => hir::StmtKind::Expr(self.resolve_expr(expr)?),
            },
        })
    }

    fn resolve_block(&mut self, block: ast::Block) -> Result<hir::Block, ResolveError> {
        Ok(hir::Block {
            span: block.span,
            stmts: block
                .stmts
                .into_iter()
                .map(|s| self.resolve_stmt(s))
                .collect::<Result<Vec<hir::Stmt>, ResolveError>>()?,
        })
    }

    fn resolve_struct_const_value(
        &mut self,
        fields: Vec<ast::StructField>,
    ) -> Result<hir::ConstValue, ResolveError> {
        Ok(hir::ConstValue::Struct {
            fields: fields
                .into_iter()
                .map(|f| {
                    Ok(hir::StructField {
                        span: f.span,
                        name: f.name,
                        hint: self.resolve_type_hint(f.hint)?,
                    })
                })
                .collect::<Result<Vec<hir::StructField>, ResolveError>>()?,
        })
    }

    fn resolve_enum_const_value(
        &mut self,
        ty: Option<ast::TypeHint>,
        members: Vec<ast::EnumMember>,
    ) -> Result<hir::ConstValue, ResolveError> {
        Ok(hir::ConstValue::Enum {
            ty: match ty {
                Some(ty) => Some(self.resolve_type_hint(ty)?),
                None => None,
            },
            members: members
                .into_iter()
                .map(|m| {
                    let sym = self.symbol_table.fresh(m.span.file, SymbolKind::Const);
                    self.insert(m.span, &m.name, sym)?;
                    Ok(hir::EnumMember {
                        span: m.span,
                        sym,
                        value: match m.value {
                            Some(value) => Some(self.resolve_expr(value)?),
                            None => None,
                        },
                    })
                })
                .collect::<Result<Vec<_>, ResolveError>>()?,
        })
    }

    fn resolve_proc_const_value(
        &mut self,
        params: Vec<ast::ProcParam>,
        result: Option<ast::TypeHint>,
        block: ast::Block,
    ) -> Result<hir::ConstValue, ResolveError> {
        self.scopes_chain.push(Scope::default());
        let expr = Ok(hir::ConstValue::Proc {
            params: params
                .into_iter()
                .map(|p| {
                    Ok(hir::ProcParam {
                        span: p.span,
                        name: p.name,
                        hint: self.resolve_type_hint(p.hint)?,
                    })
                })
                .collect::<Result<Vec<_>, ResolveError>>()?,
            result: match result {
                Some(result) => Some(self.resolve_type_hint(result)?),
                None => None,
            },
            block: self.resolve_block(block)?,
        });
        let _ = self.scopes_chain.pop();

        expr
    }

    fn resolve_extern_proc_const_value(
        &mut self,
        name: String,
        params: Vec<ast::ProcParam>,
        result: Option<ast::TypeHint>,
    ) -> Result<hir::ConstValue, ResolveError> {
        Ok(hir::ConstValue::ExternProc {
            name,
            params: params
                .into_iter()
                .map(|p| {
                    Ok(hir::ProcParam {
                        span: p.span,
                        name: p.name,
                        hint: self.resolve_type_hint(p.hint)?,
                    })
                })
                .collect::<Result<Vec<_>, ResolveError>>()?,
            result: match result {
                Some(result) => Some(self.resolve_type_hint(result)?),
                None => None,
            },
        })
    }

    fn resolve_const_decl_kind(
        &mut self,
        span: Span,
        const_decl: ast::ConstDecl,
    ) -> Result<hir::ConstDecl, ResolveError> {
        let hint = match const_decl.hint {
            Some(hint) => Some(self.resolve_type_hint(hint)?),
            None => None,
        };

        let value = match const_decl.value {
            ast::ConstValue::Struct { fields } => self.resolve_struct_const_value(fields)?,
            ast::ConstValue::Enum { ty, members } => self.resolve_enum_const_value(ty, members)?,
            ast::ConstValue::Proc {
                params,
                result,
                block,
            } => self.resolve_proc_const_value(params, result, block)?,
            ast::ConstValue::ExternProc {
                name,
                params,
                result,
            } => self.resolve_extern_proc_const_value(name, params, result)?,
            ast::ConstValue::Type(type_hint) => todo!(),
            ast::ConstValue::Value(expr) => todo!(),
        };

        let sym = self.symbol_table.fresh(span.file, SymbolKind::Const);
        self.insert(span, &const_decl.name, sym);

        Ok(hir::ConstDecl { sym, hint, value })
    }

    fn resolve_var_decl_kind(
        &mut self,
        span: Span,
        var_decl: ast::VarDecl,
    ) -> Result<hir::VarDecl, ResolveError> {
        let hint = match var_decl.hint {
            Some(hint) => Some(self.resolve_type_hint(hint)?),
            None => None,
        };

        let value = match var_decl.value {
            Some(value) => {
                let expr = self.resolve_expr(value)?;
                Some(expr)
            }
            None => None,
        };

        let sym = self.symbol_table.fresh(span.file, SymbolKind::Const);
        self.insert(span, &var_decl.name, sym);

        Ok(hir::VarDecl { sym, hint, value })
    }

    fn resolve_decl_kind(
        &mut self,
        span: Span,
        decl_kind: ast::DeclKind,
    ) -> Result<hir::DeclKind, ResolveError> {
        match decl_kind {
            ast::DeclKind::Const(const_decl) => Ok(hir::DeclKind::Const(
                self.resolve_const_decl_kind(span, const_decl)?,
            )),
            ast::DeclKind::Var(var_decl) => Ok(hir::DeclKind::Var(
                self.resolve_var_decl_kind(span, var_decl)?,
            )),
        }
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
            kind: self.resolve_decl_kind(decl.span, decl.kind)?,
            init: decl.init,
        })
    }

    pub fn resolve(mut self, files: Vec<ast::File>) -> Result<Program, ResolveError> {
        let mut program = Program::default();

        self.scopes_chain.push(Scope::default());
        for file in files {
            for decl in file.declarations {
                program.declarations.push(self.resolve_decl(decl)?);
            }
        }

        Ok(program)
    }
}
