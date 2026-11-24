pub mod errors;
pub mod tir;
pub mod ty;

use crate::{
    ctxt::{CompileCtxt, source_map::FileId},
    lex::{
        span::Span,
        token::{self, Token},
    },
    parse::ast::{self, BinOp, UnOp},
    resolve::{
        hir,
        sym::{SymbolId, SymbolTable},
    },
    tycheck::{
        errors::TypeCheckError,
        ty::{Enum, Meta, Struct, StructId, Type, TypeId, TypeTable},
    },
    util::NoHashMap,
};
use miette::NamedSource;
use nohash_hasher::BuildNoHashHasher;
use std::sync::Arc;
use thin_vec::{ThinVec, thin_vec};

#[derive(Debug, Clone, Copy)]
pub struct TypeExpectation {
    span: Span,
    ty: TypeId,
}

impl TypeExpectation {
    pub fn new(span: Span, ty: TypeId) -> Self {
        Self { span, ty }
    }
}

pub struct TypeChecker<'a, 'b> {
    ctxt: &'a CompileCtxt,
    symbol_table: &'b SymbolTable,
    type_table: TypeTable,
    symbol_types: NoHashMap<SymbolId, TypeId>,
}

impl<'a, 'b> TypeChecker<'a, 'b> {
    pub fn new(ctxt: &'a CompileCtxt, symbol_table: &'b SymbolTable) -> Self {
        Self {
            ctxt,
            symbol_table,
            type_table: TypeTable::new(),
            symbol_types: NoHashMap::with_hasher(BuildNoHashHasher::new()),
        }
    }

    fn named_source(&self, file: FileId) -> Arc<NamedSource<String>> {
        self.ctxt.source_map.get(file).clone()
    }

    fn infer_id_type_hint(&mut self, sym: SymbolId) -> Result<TypeId, TypeCheckError> {
        Ok(*self
            .symbol_types
            .get(&sym)
            .expect("bug: no type for sym in type hint"))
    }

    fn infer_never_type_hint(&mut self) -> Result<TypeId, TypeCheckError> {
        Ok(self.type_table.intern_type(Type::Never))
    }

    fn infer_ptr_type_hint(&mut self, ty: Box<hir::TypeHint>) -> Result<TypeId, TypeCheckError> {
        let inner = self.infer_type_hint(*ty)?;

        Ok(self.type_table.intern_type(Type::Ptr(inner)))
    }

    fn infer_proc_type_hint(
        &mut self,
        params: Vec<hir::TypeHint>,
        result: Option<Box<hir::TypeHint>>,
    ) -> Result<TypeId, TypeCheckError> {
        let params = params
            .into_iter()
            .map(|p| self.infer_type_hint(p))
            .collect::<Result<Vec<_>, TypeCheckError>>()?;
        let result = match result {
            Some(ty) => self.infer_type_hint(*ty)?,
            None => self.type_table.intern_type(Type::Void),
        };

        Ok(self.type_table.intern_type(Type::Proc { params, result }))
    }

    fn infer_tuple_type_hint(&mut self, tys: Vec<hir::TypeHint>) -> Result<TypeId, TypeCheckError> {
        let tys = tys
            .into_iter()
            .map(|p| self.infer_type_hint(p))
            .collect::<Result<Vec<_>, TypeCheckError>>()?;

        Ok(self.type_table.intern_type(Type::Tuple(tys)))
    }

    fn infer_slice_type_hint(&mut self, ty: Box<hir::TypeHint>) -> Result<TypeId, TypeCheckError> {
        let ty = self.infer_type_hint(*ty)?;

        Ok(self.type_table.intern_type(Type::Slice(ty)))
    }

    fn infer_array_type_hint(
        &mut self,
        span: Span,
        len: Token,
        ty: Box<hir::TypeHint>,
    ) -> Result<TypeId, TypeCheckError> {
        let ty = self.infer_type_hint(*ty)?;
        let len = match len.lexeme.parse::<usize>() {
            Ok(len) => len,
            Err(_) => {
                return Err(TypeCheckError::InvalidArrayLength {
                    len: len.lexeme,
                    src: self.named_source(span.file),
                    span: span.span,
                });
            }
        };

        Ok(self.type_table.intern_type(Type::Array { len, ty }))
    }

    fn infer_type_hint(&mut self, hint: hir::TypeHint) -> Result<TypeId, TypeCheckError> {
        match hint.kind {
            hir::TypeHintKind::Id(sym) => self.infer_id_type_hint(sym),
            hir::TypeHintKind::Never => self.infer_never_type_hint(),
            hir::TypeHintKind::Ptr(ty) => self.infer_ptr_type_hint(ty),
            hir::TypeHintKind::Proc { params, result } => self.infer_proc_type_hint(params, result),
            hir::TypeHintKind::Tuple(tys) => self.infer_tuple_type_hint(tys),
            hir::TypeHintKind::Slice(ty) => self.infer_slice_type_hint(ty),
            hir::TypeHintKind::Array { len, ty } => self.infer_array_type_hint(hint.span, len, ty),
        }
    }

    fn infer_int_lit_with_expectation(
        &mut self,
        span: Span,
        expectation: TypeExpectation,
    ) -> Result<TypeId, TypeCheckError> {
        match self.type_table.get_type(expectation.ty) {
            ty::Type::S8
            | ty::Type::S16
            | ty::Type::S32
            | ty::Type::S64
            | ty::Type::U8
            | ty::Type::U16
            | ty::Type::U32
            | ty::Type::U64 => Ok(expectation.ty),
            expected => {
                return Err(TypeCheckError::TypesMissmatch {
                    expected: expected.to_string(&self.type_table),
                    got: ty::Type::S32.to_string(&self.type_table),
                    src: self.named_source(span.file),
                    expected_span: expectation.span.span,
                    got_span: span.span,
                });
            }
        }
    }

    #[inline]
    fn infer_float_lit_with_expectation(
        &mut self,
        span: Span,
        expectation: TypeExpectation,
    ) -> Result<TypeId, TypeCheckError> {
        match self.type_table.get_type(expectation.ty) {
            ty::Type::F32 | ty::Type::F64 => Ok(expectation.ty),
            expected => {
                return Err(TypeCheckError::TypesMissmatch {
                    expected: expected.to_string(&self.type_table),
                    got: Type::F32.to_string(&self.type_table),
                    src: self.named_source(span.file),
                    expected_span: expectation.span.span,
                    got_span: span.span,
                });
            }
        }
    }

    #[inline]
    fn infer_bool_lit_with_expectation(
        &mut self,
        span: Span,
        expectation: TypeExpectation,
    ) -> Result<TypeId, TypeCheckError> {
        match self.type_table.get_type(expectation.ty) {
            ty::Type::Bool => Ok(expectation.ty),
            expected => {
                return Err(TypeCheckError::TypesMissmatch {
                    expected: expected.to_string(&self.type_table),
                    got: Type::Bool.to_string(&self.type_table),
                    src: self.named_source(span.file),
                    expected_span: expectation.span.span,
                    got_span: span.span,
                });
            }
        }
    }

    fn infer_string_lit_with_expectation(
        &mut self,
        span: Span,
        expectation: TypeExpectation,
    ) -> Result<TypeId, TypeCheckError> {
        match self.type_table.get_type(expectation.ty) {
            ty::Type::Slice(ty) => {
                if *self.type_table.get_type(*ty) == Type::U8 {
                    Ok(expectation.ty)
                } else {
                    return Err(TypeCheckError::TypesMissmatch {
                        expected: self
                            .type_table
                            .get_type(expectation.ty)
                            .to_string(&self.type_table),
                        got: Type::Slice(self.type_table.intern_type(Type::U8))
                            .to_string(&self.type_table),
                        src: self.named_source(span.file),
                        expected_span: expectation.span.span,
                        got_span: span.span,
                    });
                }
            }
            expected => {
                return Err(TypeCheckError::TypesMissmatch {
                    expected: expected.to_string(&self.type_table),
                    got: Type::Slice(self.type_table.intern_type(Type::U8))
                        .to_string(&self.type_table),
                    src: self.named_source(span.file),
                    expected_span: expectation.span.span,
                    got_span: span.span,
                });
            }
        }
    }

    fn infer_char_lit_with_expectation(
        &mut self,
        span: Span,
        expectation: TypeExpectation,
    ) -> Result<TypeId, TypeCheckError> {
        match self.type_table.get_type(expectation.ty) {
            ty::Type::U8 => Ok(expectation.ty),
            expected => {
                return Err(TypeCheckError::TypesMissmatch {
                    expected: expected.to_string(&self.type_table),
                    got: ty::Type::U8.to_string(&self.type_table),
                    src: self.named_source(span.file),
                    expected_span: expectation.span.span,
                    got_span: span.span,
                });
            }
        }
    }

    fn infer_nil_lit_with_expectation(
        &mut self,
        span: Span,
        expectation: TypeExpectation,
    ) -> Result<TypeId, TypeCheckError> {
        match self.type_table.get_type(expectation.ty) {
            ty::Type::Ptr(_) => Ok(expectation.ty),
            expected => {
                return Err(TypeCheckError::TypesMissmatch {
                    expected: expected.to_string(&self.type_table),
                    got: Type::Ptr(self.type_table.intern_type(Type::Void))
                        .to_string(&self.type_table),
                    src: self.named_source(span.file),
                    expected_span: expectation.span.span,
                    got_span: span.span,
                });
            }
        }
    }

    fn infer_lit_expr(
        &mut self,
        span: Span,
        lit: ast::Lit,
        expectation: Option<TypeExpectation>,
    ) -> Result<tir::Expr, TypeCheckError> {
        let ty = match expectation {
            Some(expectation) => match &lit {
                ast::Lit::Int(_) => self.infer_int_lit_with_expectation(span, expectation)?,
                ast::Lit::Float(_) => self.infer_float_lit_with_expectation(span, expectation)?,
                ast::Lit::Bool(_) => self.infer_bool_lit_with_expectation(span, expectation)?,
                ast::Lit::String(_) => self.infer_string_lit_with_expectation(span, expectation)?,
                ast::Lit::Char(_) => self.infer_char_lit_with_expectation(span, expectation)?,
                ast::Lit::Nil => self.infer_nil_lit_with_expectation(span, expectation)?,
            },
            // If no expectation => fallback to default type
            None => match &lit {
                ast::Lit::Int(_) => self.type_table.intern_type(Type::S32),
                ast::Lit::Float(_) => self.type_table.intern_type(Type::F32),
                ast::Lit::Bool(_) => self.type_table.intern_type(Type::Bool),
                ast::Lit::String(_) => {
                    let u8 = self.type_table.intern_type(Type::U8);
                    self.type_table.intern_type(Type::Slice(u8))
                }
                ast::Lit::Char(_) => self.type_table.intern_type(Type::U8),
                ast::Lit::Nil => {
                    let void = self.type_table.intern_type(Type::Void);
                    self.type_table.intern_type(Type::Ptr(void))
                }
            },
        };

        Ok(tir::Expr {
            span,
            ty,
            kind: tir::ExprKind::Lit(lit),
        })
    }

    fn infer_tuple_with_expectation(
        &mut self,
        span: Span,
        vec: ThinVec<hir::Expr>,
        expectation: TypeExpectation,
    ) -> Result<tir::Expr, TypeCheckError> {
        let exprs = vec
            .into_iter()
            .map(|e| self.infer_expr(e, None))
            .collect::<Result<ThinVec<_>, TypeCheckError>>()?;
        let ty = self
            .type_table
            .intern_type(Type::Tuple(exprs.iter().map(|e| e.ty).collect()));

        if expectation.ty != ty {
            Err(TypeCheckError::TypesMissmatch {
                expected: self
                    .type_table
                    .get_type(expectation.ty)
                    .to_string(&self.type_table),
                got: self.type_table.get_type(ty).to_string(&self.type_table),
                src: self.named_source(span.file),
                expected_span: expectation.span.span,
                got_span: span.span,
            })
        } else {
            Ok(tir::Expr {
                span,
                ty: expectation.ty,
                kind: tir::ExprKind::Tuple(exprs),
            })
        }
    }

    fn infer_tuple_without_expectation(
        &mut self,
        span: Span,
        vec: ThinVec<hir::Expr>,
    ) -> Result<tir::Expr, TypeCheckError> {
        let exprs = vec
            .into_iter()
            .map(|e| self.infer_expr(e, None))
            .collect::<Result<ThinVec<_>, TypeCheckError>>()?;
        let ty = self
            .type_table
            .intern_type(Type::Tuple(exprs.iter().map(|e| e.ty).collect()));

        Ok(tir::Expr {
            span,
            ty,
            kind: tir::ExprKind::Tuple(exprs),
        })
    }

    fn infer_tuple_expr(
        &mut self,
        span: Span,
        vec: ThinVec<hir::Expr>,
        expectation: Option<TypeExpectation>,
    ) -> Result<tir::Expr, TypeCheckError> {
        match expectation {
            Some(expectation) => self.infer_tuple_with_expectation(span, vec, expectation),
            None => self.infer_tuple_without_expectation(span, vec),
        }
    }

    fn infer_array_with_expectation(
        &mut self,
        span: Span,
        vec: ThinVec<hir::Expr>,
        expectation: TypeExpectation,
    ) -> Result<tir::Expr, TypeCheckError> {
        let exprs = vec
            .into_iter()
            .map(|e| self.infer_expr(e, None))
            .collect::<Result<ThinVec<_>, TypeCheckError>>()?;
        let ty = match exprs.first() {
            Some(expected) => {
                if let Some(got) = exprs.iter().find(|e| e.ty != expected.ty) {
                    return Err(TypeCheckError::TypesMissmatch {
                        expected: self
                            .type_table
                            .get_type(expected.ty)
                            .to_string(&self.type_table),
                        got: self.type_table.get_type(got.ty).to_string(&self.type_table),
                        src: self.named_source(span.file),
                        expected_span: expected.span.span,
                        got_span: got.span.span,
                    });
                }

                expected.ty
            }
            None => {
                return Err(TypeCheckError::TypeHintNeeded {
                    src: self.named_source(span.file),
                    span: span.span,
                });
            }
        };

        if ty != expectation.ty {
            return Err(TypeCheckError::TypesMissmatch {
                expected: self
                    .type_table
                    .get_type(expectation.ty)
                    .to_string(&self.type_table),
                got: self.type_table.get_type(ty).to_string(&self.type_table),
                src: self.named_source(span.file),
                expected_span: expectation.span.span,
                got_span: span.span,
            });
        }

        Ok(tir::Expr {
            span,
            ty,
            kind: tir::ExprKind::Array(exprs),
        })
    }

    fn infer_array_without_expectation(
        &mut self,
        span: Span,
        vec: ThinVec<hir::Expr>,
    ) -> Result<tir::Expr, TypeCheckError> {
        let len = vec.len();
        let exprs = vec
            .into_iter()
            .map(|e| self.infer_expr(e, None))
            .collect::<Result<ThinVec<_>, TypeCheckError>>()?;
        let ty = match exprs.first() {
            Some(expected) => {
                if let Some(got) = exprs.iter().find(|e| e.ty != expected.ty) {
                    return Err(TypeCheckError::TypesMissmatch {
                        expected: self
                            .type_table
                            .get_type(expected.ty)
                            .to_string(&self.type_table),
                        got: self.type_table.get_type(got.ty).to_string(&self.type_table),
                        src: self.named_source(span.file),
                        expected_span: expected.span.span,
                        got_span: got.span.span,
                    });
                }

                self.type_table.intern_type(Type::Array {
                    ty: expected.ty,
                    len,
                })
            }
            None => {
                return Err(TypeCheckError::TypeHintNeeded {
                    src: self.named_source(span.file),
                    span: span.span,
                });
            }
        };

        Ok(tir::Expr {
            span,
            ty,
            kind: tir::ExprKind::Array(exprs),
        })
    }

    fn infer_array_expr(
        &mut self,
        span: Span,
        vec: ThinVec<hir::Expr>,
        expectation: Option<TypeExpectation>,
    ) -> Result<tir::Expr, TypeCheckError> {
        match expectation {
            Some(expectation) => self.infer_array_with_expectation(span, vec, expectation),
            None => self.infer_array_without_expectation(span, vec),
        }
    }

    fn infer_struct_named_fields(
        &mut self,
        struct_id: StructId,
        fields_initializers: ThinVec<hir::StructFieldInit>,
    ) -> Result<ThinVec<tir::StructFieldInit>, TypeCheckError> {
        let mut result = thin_vec![];

        for field_initializer in fields_initializers {
            let field = self
                .type_table
                .get_struct(struct_id)
                .field(&field_initializer.name)
                .cloned();

            match field {
                Some(field) => {
                    let expr = self.infer_expr(
                        field_initializer.value,
                        Some(TypeExpectation {
                            span: field_initializer.span,
                            ty: field.ty,
                        }),
                    )?;
                    result.push(tir::StructFieldInit {
                        span: field_initializer.span,
                        name: field.name.clone(),
                        value: expr,
                    })
                }
                None => {
                    let struct_name = self.type_table.get_struct(struct_id).name.clone();

                    return Err(TypeCheckError::UnknownStructField {
                        field: field_initializer.name,
                        struct_: struct_name,
                        src: self.named_source(field_initializer.span.file),
                        span: field_initializer.span.span,
                    });
                }
            }
        }

        Ok(result)
    }

    fn infer_struct_ordered_fields(
        &mut self,
        struct_id: StructId,
        fields_initializers: ThinVec<hir::Expr>,
    ) -> Result<ThinVec<tir::StructFieldInit>, TypeCheckError> {
        todo!()
    }

    fn infer_struct_expr(
        &mut self,
        span: Span,
        ty: SymbolId,
        fields: hir::StructInitFields,
    ) -> Result<tir::Expr, TypeCheckError> {
        let struct_ty = *self
            .symbol_types
            .get(&ty)
            .expect("bug: no struct lit sym type");

        let struct_id = match self.type_table.get_type(struct_ty) {
            Type::Meta(id) => match self.type_table.get_meta(*id) {
                ty::Meta::Struct(struct_id) => *struct_id,
                _ => {
                    return Err(TypeCheckError::NotAStructType {
                        src: self.named_source(span.file),
                        span: span.span,
                        ty: Type::Meta(*id).to_string(&self.type_table),
                    });
                }
            },
            other => {
                return Err(TypeCheckError::NotAStructType {
                    src: self.named_source(span.file),
                    span: span.span,
                    ty: other.to_string(&self.type_table),
                });
            }
        };

        let fields = match fields {
            hir::StructInitFields::Named(vec) => self.infer_struct_named_fields(struct_id, vec)?,
            hir::StructInitFields::Ordered(vec) => {
                self.infer_struct_ordered_fields(struct_id, vec)?
            }
        };

        Ok(tir::Expr {
            span,
            kind: tir::ExprKind::Struct { ty, fields },
            ty: struct_ty,
        })
    }

    fn infer_bin_expr(
        &mut self,
        span: Span,
        lhs: Box<hir::Expr>,
        rhs: Box<hir::Expr>,
        op: BinOp,
        expectation: Option<TypeExpectation>,
    ) -> Result<tir::Expr, TypeCheckError> {
        let lhs = self.infer_expr(*lhs, expectation)?;
        let rhs = self.infer_expr(*rhs, expectation)?;

        if lhs.ty != rhs.ty {
            return Err(TypeCheckError::TypesMissmatch {
                expected: self.type_table.get_type(lhs.ty).to_string(&self.type_table),
                got: self.type_table.get_type(rhs.ty).to_string(&self.type_table),
                src: self.named_source(span.file),
                expected_span: lhs.span.span,
                got_span: rhs.span.span,
            });
        }

        if !match op {
            BinOp::Add
            | BinOp::Sub
            | BinOp::Mul
            | BinOp::Div
            | BinOp::Rem
            | BinOp::Lt
            | BinOp::Le
            | BinOp::Gt
            | BinOp::Ge => match self.type_table.get_type(lhs.ty) {
                Type::S8
                | Type::S16
                | Type::S32
                | Type::S64
                | Type::U8
                | Type::U16
                | Type::U32
                | Type::U64
                | Type::F32
                | Type::F64 => true,
                _ => false,
            },
            BinOp::Rem | BinOp::Band | BinOp::Bor | BinOp::Xor | BinOp::Shl | BinOp::Shr => {
                match self.type_table.get_type(lhs.ty) {
                    Type::S8
                    | Type::S16
                    | Type::S32
                    | Type::S64
                    | Type::U8
                    | Type::U16
                    | Type::U32
                    | Type::U64 => true,
                    _ => false,
                }
            }
            BinOp::And | BinOp::Or => match self.type_table.get_type(lhs.ty) {
                Type::Bool => true,
                _ => false,
            },
            BinOp::Eq => true,
            BinOp::Ne => true,
        } {
            return Err(TypeCheckError::InvalidBinOp {
                ty: self.type_table.get_type(lhs.ty).to_string(&self.type_table),
                src: self.named_source(span.file),
                span: span.span,
            });
        }

        Ok(tir::Expr {
            span,
            ty: lhs.ty,
            kind: tir::ExprKind::Bin {
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
                op,
            },
        })
    }

    fn infer_un_expr(
        &mut self,
        span: Span,
        value: Box<hir::Expr>,
        op: UnOp,
        expectation: Option<TypeExpectation>,
    ) -> Result<tir::Expr, TypeCheckError> {
        let value = self.infer_expr(*value, expectation)?;

        let ty = match op {
            UnOp::Neg => match self.type_table.get_type(value.ty) {
                Type::S8
                | Type::S16
                | Type::S32
                | Type::S64
                | Type::U8
                | Type::U16
                | Type::U32
                | Type::U64
                | Type::F32
                | Type::F64 => value.ty,
                other => {
                    return Err(TypeCheckError::InvalidUnOp {
                        ty: other.to_string(&self.type_table),
                        src: self.named_source(span.file),
                        span: span.span,
                    });
                }
            },
            UnOp::Not => match self.type_table.get_type(value.ty) {
                Type::Bool => value.ty,
                other => {
                    return Err(TypeCheckError::InvalidUnOp {
                        ty: other.to_string(&self.type_table),
                        src: self.named_source(span.file),
                        span: span.span,
                    });
                }
            },
            UnOp::AddressOf => match self.type_table.get_type(value.ty) {
                Type::Ptr(inner) => *inner,
                other => {
                    return Err(TypeCheckError::InvalidUnOp {
                        ty: other.to_string(&self.type_table),
                        src: self.named_source(span.file),
                        span: span.span,
                    });
                }
            },
        };

        Ok(tir::Expr {
            span,
            ty,
            kind: tir::ExprKind::Un {
                value: Box::new(value),
                op,
            },
        })
    }

    fn infer_cast_expr(
        &mut self,
        span: Span,
        value: Box<hir::Expr>,
        ty: hir::TypeHint,
    ) -> Result<tir::Expr, TypeCheckError> {
        let ty = self.infer_type_hint(ty)?;
        let value = Box::new(self.infer_expr(*value, Some(TypeExpectation { span, ty }))?);

        Ok(tir::Expr {
            span,
            kind: tir::ExprKind::Cast { value, ty },
            ty,
        })
    }

    fn infer_id_expr(
        &mut self,
        span: Span,
        sym: SymbolId,
        expectation: Option<TypeExpectation>,
    ) -> Result<tir::Expr, TypeCheckError> {
        let ty = *self
            .symbol_types
            .get(&sym)
            .expect("bug: no id lit sym type");

        let ty = match expectation {
            Some(expectation) => {
                if expectation.ty == ty {
                    expectation.ty
                } else {
                    return Err(TypeCheckError::TypesMissmatch {
                        expected: self
                            .type_table
                            .get_type(expectation.ty)
                            .to_string(&self.type_table),
                        got: self.type_table.get_type(ty).to_string(&self.type_table),
                        src: self.named_source(span.file),
                        expected_span: expectation.span.span,
                        got_span: span.span,
                    });
                }
            }
            None => ty,
        };

        Ok(tir::Expr {
            span,
            kind: tir::ExprKind::Id(sym),
            ty,
        })
    }

    fn infer_field_expr(
        &mut self,
        span: Span,
        value: Box<hir::Expr>,
        kind: ast::FieldAccess,
    ) -> Result<tir::Expr, TypeCheckError> {
        let value = Box::new(self.infer_expr(*value, None)?);
        let ty = match &kind {
            ast::FieldAccess::Name(field) => match self.type_table.get_type(value.ty) {
                Type::Struct(s) => match self.type_table.get_struct(*s).field(&field) {
                    Some(field) => field.ty,
                    None => {
                        return Err(TypeCheckError::UnknownStructField {
                            field: field.to_owned(),
                            struct_: self.type_table.get_struct(*s).name.clone(),
                            src: self.named_source(span.file),
                            span: span.span,
                        });
                    }
                },
                other => {
                    return Err(TypeCheckError::NotAStructValue {
                        ty: other.to_string(&self.type_table),
                        src: self.named_source(span.file),
                        span: span.span,
                    });
                }
            },
            ast::FieldAccess::Deref => match self.type_table.get_type(value.ty) {
                Type::Ptr(inner) => *inner,
                _ => {
                    return Err(TypeCheckError::InvalidDerefOp {
                        ty: self
                            .type_table
                            .get_type(value.ty)
                            .to_string(&self.type_table),
                        src: self.named_source(span.file),
                        span: span.span,
                    });
                }
            },
        };

        Ok(tir::Expr {
            ty,
            span,
            kind: tir::ExprKind::Field { value, kind },
        })
    }

    fn infer_expr_inner(
        &mut self,
        expr: hir::Expr,
        expectation: Option<TypeExpectation>,
    ) -> Result<tir::Expr, TypeCheckError> {
        match expr.kind {
            hir::ExprKind::Lit(lit) => self.infer_lit_expr(expr.span, lit, expectation),
            hir::ExprKind::Tuple(vec) => self.infer_tuple_expr(expr.span, vec, expectation),
            hir::ExprKind::Array(vec) => self.infer_array_expr(expr.span, vec, expectation),
            hir::ExprKind::Struct { ty, fields } => self.infer_struct_expr(expr.span, ty, fields),
            hir::ExprKind::Bin { lhs, rhs, op } => {
                self.infer_bin_expr(expr.span, lhs, rhs, op, expectation)
            }
            hir::ExprKind::Un { value, op } => {
                self.infer_un_expr(expr.span, value, op, expectation)
            }
            hir::ExprKind::Cast { value, ty } => self.infer_cast_expr(expr.span, value, ty),
            hir::ExprKind::Id(sym) => self.infer_id_expr(expr.span, sym, expectation),
            hir::ExprKind::Field { value, kind } => self.infer_field_expr(expr.span, value, kind),
            hir::ExprKind::Index { value, index } => todo!(),
            hir::ExprKind::Call { value, args } => todo!(),
            hir::ExprKind::SizeOf(hint) => todo!(),
            hir::ExprKind::Proc {
                params,
                result,
                block,
            } => todo!(),
        }
    }

    fn infer_expr(
        &mut self,
        expr: hir::Expr,
        expectation: Option<TypeExpectation>,
    ) -> Result<tir::Expr, TypeCheckError> {
        let expr = self.infer_expr_inner(expr, expectation)?;

        match expectation {
            Some(expectation) => {
                if expectation.ty == expr.ty {
                    Ok(expr)
                } else {
                    Err(TypeCheckError::TypesMissmatch {
                        expected: self
                            .type_table
                            .get_type(expectation.ty)
                            .to_string(&self.type_table),
                        got: self
                            .type_table
                            .get_type(expr.ty)
                            .to_string(&self.type_table),
                        src: self.named_source(expectation.span.file),
                        expected_span: expectation.span.span,
                        got_span: expr.span.span,
                    })
                }
            }
            None => Ok(expr),
        }
    }

    fn early_check_struct_decl(
        &mut self,
        name: &str,
        sym: SymbolId,
        fields: &[hir::StructField],
    ) -> Result<(), TypeCheckError> {
        let struct_ = Struct {
            name: name.to_owned(),
            fields: vec![],
        };

        let struct_id = self.type_table.intern_struct(struct_);
        let meta_id = self.type_table.intern_meta(Meta::Struct(struct_id));
        let type_id = self.type_table.intern_type(Type::Meta(meta_id));

        self.symbol_types.insert(sym, type_id);
        Ok(())
    }

    fn early_check_enum_decl(
        &mut self,
        name: &str,
        sym: SymbolId,
        members: &[hir::EnumMember],
    ) -> Result<(), TypeCheckError> {
        let enum_ = Enum {
            name: name.to_owned(),
            members: members.iter().map(|m| m.sym).collect(),
        };

        let enum_id = self.type_table.intern_enum(enum_);
        let meta_id = self.type_table.intern_meta(Meta::Enum(enum_id));
        let type_id = self.type_table.intern_type(Type::Meta(meta_id));

        self.symbol_types.insert(sym, type_id);
        Ok(())
    }

    fn early_check_type_decl(
        &mut self,
        sym: SymbolId,
        ty: hir::TypeHint,
    ) -> Result<(), TypeCheckError> {
        let ty = self.infer_type_hint(ty)?;
        self.symbol_types.insert(sym, ty);
        Ok(())
    }

    fn early_check_const_decl(&mut self, constant: &hir::ConstDecl) -> Result<(), TypeCheckError> {
        match constant.value {
            hir::ConstValue::Struct { fields } => {
                self.early_check_struct_decl(&constant.name, constant.sym, &fields)
            }
            hir::ConstValue::Enum { ty, members } => {
                self.early_check_enum_decl(&constant.name, constant.sym, &members)
            }
            hir::ConstValue::Type(ty) => self.early_check_type_decl(constant.sym, ty),

            // Note: we are skipping procedures and values for now cuz we need
            // type information about structs before typechecking procedures.
            //
            // Procedures will be typechecked in 2 stages:
            // 1) Collect signatures
            // 2) Typecheck bodies
            //
            hir::ConstValue::Proc { .. }
            | hir::ConstValue::ExternProc { .. }
            | hir::ConstValue::Value(_) => Ok(()),
        }
    }

    fn mid_check_struct_decl(
        &mut self,
        sym: SymbolId,
        fields: &[hir::StructField],
    ) -> Result<(), TypeCheckError> {
        let type_id = self
            .symbol_types
            .get(sym)
            .expect("bug: no type found for struct symbol that passed early check");
        let struct_id = match self.type_table.get_type(*type_id) {
            Type::Meta(meta_id) => match self.type_table.get_meta(*meta_id) {
                Meta::Struct(s) => s,
                _ => panic!("bug: invalid meta id for struct that passed early check")
            }
            _ => panic!("bug: invalid meta type for struct that passed early check")

        }

        self.symbol_types.insert(sym, type_id);
        Ok(())
    }

    fn early_check_enum_decl(
        &mut self,
        name: &str,
        sym: SymbolId,
        members: &[hir::EnumMember],
    ) -> Result<(), TypeCheckError> {
        let enum_ = Enum {
            name: name.to_owned(),
            members: members.iter().map(|m| m.sym).collect(),
        };

        let enum_id = self.type_table.intern_enum(enum_);
        let meta_id = self.type_table.intern_meta(Meta::Enum(enum_id));
        let type_id = self.type_table.intern_type(Type::Meta(meta_id));

        self.symbol_types.insert(sym, type_id);
        Ok(())
    }

    fn early_check_type_decl(
        &mut self,
        sym: SymbolId,
        ty: hir::TypeHint,
    ) -> Result<(), TypeCheckError> {
        let ty = self.infer_type_hint(ty)?;
        self.symbol_types.insert(sym, ty);
        Ok(())
    }

    fn mid_check_const(&mut self, constant: &hir::ConstDecl) -> Result<(), TypeCheckError> {
        match constant.value {
            hir::ConstValue::Struct { fields } => todo!(),
            hir::ConstValue::Enum { ty, members } => todo!(),
            hir::ConstValue::Proc {
                params,
                result,
                block,
            } => todo!(),
            hir::ConstValue::ExternProc {
                name,
                params,
                result,
            } => todo!(),
            hir::ConstValue::Type(type_hint) => todo!(),
            hir::ConstValue::Value(expr) => todo!(),
        }
    }

    fn infer_program(&mut self, program: hir::Program) -> Result<tir::Program, TypeCheckError> {
        let declarations = vec![];
        let directives = vec![];

        // 1) Predeclare constant value types
        for decl in &program.declarations {
            if let hir::DeclKind::Const(constant) = &decl.kind {
                self.early_check_const_decl(constant);
            }
        }

        // 2) Infer type hints inside constants
        for decl in &program.declarations {
            if let hir::DeclKind::Const(constant) = &decl.kind {
                self.infer_const_decl(constant);
            }
        }

        Ok(tir::Program {
            declarations,
            directives,
        })
    }
}
