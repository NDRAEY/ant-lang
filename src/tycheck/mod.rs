pub mod errors;
pub mod tir;
pub mod ty;

use crate::{
    ctxt::{CompileCtxt, source_map::FileId},
    lex::{span::Span, token::Token},
    parse::ast::{self, BinOp, UnOp},
    resolve::{
        Builtin, ResolvedBuiltins, hir,
        symbol::{SymbolId, SymbolTable},
    },
    tycheck::{
        errors::{Marker, TypeCheckError},
        ty::{
            Comptime, ComptimePrimitive, Enum, Struct, StructField, StructId, Type, TypeId,
            TypeTable,
        },
    },
    util::NoHashMap,
};
use miette::NamedSource;
use nohash_hasher::BuildNoHashHasher;
use std::{f64::consts, sync::Arc};
use thin_vec::{ThinVec, thin_vec};

#[derive(Debug, Clone, Copy)]
pub struct Expectation {
    span: Span,
    ty: TypeId,
}

impl Expectation {
    pub fn new(span: Span, ty: TypeId) -> Self {
        Self { span, ty }
    }
}

pub type TypeCheckResult<T> = Result<T, TypeCheckError>;

pub struct TypeCheckFnCtxt {
    return_type: TypeId,
}

pub struct TypeChecker<'a, 'b> {
    ctxt: &'a CompileCtxt,
    symbol_table: &'b SymbolTable,
    resolved_builtins: &'b ResolvedBuiltins,
    type_table: TypeTable,
    symbol_types: NoHashMap<SymbolId, TypeId>,
    function_ctxts: Vec<TypeCheckFnCtxt>,
}

impl<'a, 'b> TypeChecker<'a, 'b> {
    pub fn new(
        ctxt: &'a CompileCtxt,
        symbol_table: &'b SymbolTable,
        resolved_builtins: &'b ResolvedBuiltins,
    ) -> Self {
        Self {
            ctxt,
            symbol_table,
            resolved_builtins,
            type_table: TypeTable::new(),
            symbol_types: NoHashMap::with_hasher(BuildNoHashHasher::new()),
            function_ctxts: Vec::new(),
        }
    }

    fn named_source(&self, file: FileId) -> Arc<NamedSource<String>> {
        self.ctxt.source_map.get(file).clone()
    }

    fn function_ctxt(&self) -> Option<&TypeCheckFnCtxt> {
        self.function_ctxts.last()
    }

    fn push_function_ctxt(&mut self, return_type: TypeId) {
        self.function_ctxts.push(TypeCheckFnCtxt { return_type });
    }

    fn pop_function_ctxt(&mut self) {
        self.function_ctxts.pop();
    }

    fn with_function_ctxt<F, R>(&mut self, return_type: TypeId, f: F) -> R
    where
        F: FnOnce() -> R,
    {
        self.push_function_ctxt(return_type);
        let result = f();
        self.pop_function_ctxt();
        result
    }

    fn types_mismatch(
        &self,
        expected: &Type,
        got: &Type,
        expected_span: Span,
        got_span: Span,
    ) -> TypeCheckError {
        let expected_ty = expected.to_string(&self.type_table);
        let got_ty = got.to_string(&self.type_table);

        TypeCheckError::TypesMissmatch {
            expected: expected_ty.clone(),
            got: got_ty.clone(),
            markers: vec![
                Marker::ThisType {
                    ty: expected_ty,
                    src: self.named_source(expected_span.file),
                    span: expected_span.span,
                },
                Marker::ThisType {
                    ty: got_ty,
                    src: self.named_source(got_span.file),
                    span: got_span.span,
                },
            ],
        }
    }

    fn types_mismatch_ids(
        &self,
        expected: TypeId,
        got: TypeId,
        expected_span: Span,
        got_span: Span,
    ) -> TypeCheckError {
        let expected_ty = self
            .type_table
            .get_type(expected)
            .to_string(&self.type_table);
        let got_ty = self.type_table.get_type(got).to_string(&self.type_table);

        TypeCheckError::TypesMissmatch {
            expected: expected_ty.clone(),
            got: got_ty.clone(),
            markers: vec![
                Marker::ThisType {
                    ty: expected_ty,
                    src: self.named_source(expected_span.file),
                    span: expected_span.span,
                },
                Marker::ThisType {
                    ty: got_ty,
                    src: self.named_source(got_span.file),
                    span: got_span.span,
                },
            ],
        }
    }

    fn types_mismatch_str<S: AsRef<str>>(
        &self,
        expected: S,
        got: S,
        expected_span: Span,
        got_span: Span,
    ) -> TypeCheckError {
        TypeCheckError::TypesMissmatch {
            expected: expected.as_ref().to_owned(),
            got: got.as_ref().to_owned(),
            markers: vec![
                Marker::ThisType {
                    ty: expected.as_ref().to_owned(),
                    src: self.named_source(expected_span.file),
                    span: expected_span.span,
                },
                Marker::ThisType {
                    ty: got.as_ref().to_owned(),
                    src: self.named_source(got_span.file),
                    span: got_span.span,
                },
            ],
        }
    }

    fn types_equal(
        &mut self,
        expected: TypeId,
        got: TypeId,
        expected_span: Span,
        got_span: Span,
    ) -> TypeCheckResult<()> {
        if self.type_table.eq(expected, got) {
            Ok(())
        } else {
            Err(self.types_mismatch_ids(expected, got, expected_span, got_span))
        }
    }

    fn infer_id_type_hint(&mut self, sym: SymbolId) -> Result<TypeId, TypeCheckError> {
        Ok(*self
            .symbol_types
            .get(&sym)
            .expect("bug: no type registered for symbol in type hint"))
    }

    fn infer_never_type_hint(&mut self) -> Result<TypeId, TypeCheckError> {
        Ok(self.type_table.never())
    }

    fn infer_ptr_type_hint(&mut self, ty: &hir::TypeHint) -> Result<TypeId, TypeCheckError> {
        let inner = self.infer_type_hint(ty)?;

        Ok(self.type_table.ptr(inner))
    }

    fn infer_proc_type_hint(
        &mut self,
        params: &[hir::TypeHint],
        result: &Option<Box<hir::TypeHint>>,
    ) -> Result<TypeId, TypeCheckError> {
        let params = params
            .into_iter()
            .map(|p| self.infer_type_hint(p))
            .collect::<Result<Vec<_>, TypeCheckError>>()?;
        let result = match result {
            Some(ty) => self.infer_type_hint(ty)?,
            None => self.type_table.void(),
        };

        Ok(self.type_table.proc(params, result))
    }

    fn infer_tuple_type_hint(&mut self, tys: &[hir::TypeHint]) -> Result<TypeId, TypeCheckError> {
        let tys = tys
            .into_iter()
            .map(|p| self.infer_type_hint(p))
            .collect::<Result<Vec<_>, TypeCheckError>>()?;

        Ok(self.type_table.tuple(tys))
    }

    fn infer_slice_type_hint(&mut self, ty: &hir::TypeHint) -> Result<TypeId, TypeCheckError> {
        let ty = self.infer_type_hint(ty)?;

        Ok(self.type_table.slice(ty))
    }

    fn infer_array_type_hint(
        &mut self,
        span: Span,
        len: &Token,
        ty: &hir::TypeHint,
    ) -> Result<TypeId, TypeCheckError> {
        let ty = self.infer_type_hint(ty)?;
        let len = match len.lexeme.parse::<usize>() {
            Ok(len) => len,
            Err(_) => {
                return Err(TypeCheckError::InvalidArrayLength {
                    len: len.lexeme.clone(),
                    src: self.named_source(span.file),
                    span: span.span,
                });
            }
        };

        Ok(self.type_table.array(ty, len))
    }

    fn infer_type_hint(&mut self, hint: &hir::TypeHint) -> Result<TypeId, TypeCheckError> {
        match &hint.kind {
            hir::TypeHintKind::Id(sym) => self.infer_id_type_hint(*sym),
            hir::TypeHintKind::Never => self.infer_never_type_hint(),
            hir::TypeHintKind::Ptr(ty) => self.infer_ptr_type_hint(ty),
            hir::TypeHintKind::Proc { params, result } => self.infer_proc_type_hint(params, result),
            hir::TypeHintKind::Tuple(tys) => self.infer_tuple_type_hint(tys),
            hir::TypeHintKind::Slice(ty) => self.infer_slice_type_hint(ty),
            hir::TypeHintKind::Array { len, ty } => self.infer_array_type_hint(hint.span, len, ty),
        }
    }

    fn infer_int_lit(
        &mut self,
        span: Span,
        expectation: Expectation,
    ) -> Result<TypeId, TypeCheckError> {
        match self.type_table.get_type(expectation.ty) {
            Type::S8
            | Type::S16
            | Type::S32
            | Type::S64
            | Type::U8
            | Type::U16
            | Type::U32
            | Type::U64 => Ok(expectation.ty),
            expected => Err(self.types_mismatch_str(
                expected.to_string(&self.type_table).as_str(),
                "any int",
                expectation.span,
                span,
            )),
        }
    }

    #[inline]
    fn infer_float_lit(
        &mut self,
        span: Span,
        expectation: Expectation,
    ) -> Result<TypeId, TypeCheckError> {
        match self.type_table.get_type(expectation.ty) {
            Type::F32 | Type::F64 => Ok(expectation.ty),
            expected => Err(self.types_mismatch_str(
                expected.to_string(&self.type_table).as_str(),
                "any float",
                expectation.span,
                span,
            )),
        }
    }

    #[inline]
    fn infer_bool_lit(
        &mut self,
        span: Span,
        expectation: Expectation,
    ) -> Result<TypeId, TypeCheckError> {
        match self.type_table.get_type(expectation.ty) {
            Type::Bool => Ok(expectation.ty),
            expected => Err(self.types_mismatch(expected, &Type::Bool, expectation.span, span)),
        }
    }

    fn infer_string_lit(
        &mut self,
        span: Span,
        expectation: Expectation,
    ) -> Result<TypeId, TypeCheckError> {
        if let Type::Slice(expected) = self.type_table.get_type(expectation.ty) {
            if *self.type_table.get_type(*expected) == Type::U8 {
                Ok(expectation.ty)
            } else {
                let str = self.type_table.string();
                Err(self.types_mismatch_ids(expectation.ty, str, expectation.span, span))
            }
        } else {
            let str = self.type_table.string();
            Err(self.types_mismatch_ids(expectation.ty, str, expectation.span, span))
        }
    }

    fn infer_char_lit(
        &mut self,
        span: Span,
        expectation: Expectation,
    ) -> Result<TypeId, TypeCheckError> {
        match self.type_table.get_type(expectation.ty) {
            Type::U8 => Ok(expectation.ty),
            expected => Err(self.types_mismatch(expected, &Type::U8, expectation.span, span)),
        }
    }

    fn infer_nil_lit(
        &mut self,
        span: Span,
        expectation: Expectation,
    ) -> Result<TypeId, TypeCheckError> {
        match self.type_table.get_type(expectation.ty) {
            Type::Ptr(_) => Ok(expectation.ty),
            expected => Err(self.types_mismatch_str(
                expected.to_string(&self.type_table).as_str(),
                "any ptr",
                expectation.span,
                span,
            )),
        }
    }

    fn infer_lit_expr(
        &mut self,
        span: Span,
        lit: ast::Lit,
        expectation: Option<Expectation>,
    ) -> Result<tir::Expr, TypeCheckError> {
        Ok(tir::Expr {
            span,
            ty: match expectation {
                Some(expectation) => match &lit {
                    ast::Lit::Int(_) => self.infer_int_lit(span, expectation)?,
                    ast::Lit::Float(_) => self.infer_float_lit(span, expectation)?,
                    ast::Lit::Bool(_) => self.infer_bool_lit(span, expectation)?,
                    ast::Lit::String(_) => self.infer_string_lit(span, expectation)?,
                    ast::Lit::Char(_) => self.infer_char_lit(span, expectation)?,
                    ast::Lit::Nil => self.infer_nil_lit(span, expectation)?,
                },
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
            },
            kind: tir::ExprKind::Lit(lit),
        })
    }

    fn infer_tuple_with_expectation(
        &mut self,
        span: Span,
        vec: ThinVec<hir::Expr>,
        expectation: Expectation,
    ) -> Result<tir::Expr, TypeCheckError> {
        let elements = vec
            .into_iter()
            .map(|e| self.infer_expr(e, None))
            .collect::<Result<ThinVec<_>, TypeCheckError>>()?;
        let ty = self
            .type_table
            .tuple(elements.iter().map(|e| e.ty).collect());

        self.types_equal(expectation.ty, ty, expectation.span, span)?;

        Ok(tir::Expr {
            span,
            ty: expectation.ty,
            kind: tir::ExprKind::Tuple(elements),
        })
    }

    fn infer_tuple_without_expectation(
        &mut self,
        span: Span,
        vec: ThinVec<hir::Expr>,
    ) -> Result<tir::Expr, TypeCheckError> {
        let elements = vec
            .into_iter()
            .map(|e| self.infer_expr(e, None))
            .collect::<Result<ThinVec<_>, TypeCheckError>>()?;
        let ty = self
            .type_table
            .tuple(elements.iter().map(|e| e.ty).collect());

        Ok(tir::Expr {
            span,
            ty,
            kind: tir::ExprKind::Tuple(elements),
        })
    }

    fn infer_tuple_expr(
        &mut self,
        span: Span,
        vec: ThinVec<hir::Expr>,
        expectation: Option<Expectation>,
    ) -> Result<tir::Expr, TypeCheckError> {
        match expectation {
            Some(expectation) => self.infer_tuple_with_expectation(span, vec, expectation),
            None => self.infer_tuple_without_expectation(span, vec),
        }
    }

    fn ensure_element_types_equal(
        &mut self,
        span: Span,
        elements: &ThinVec<tir::Expr>,
    ) -> Result<TypeId, TypeCheckError> {
        let Some(first) = elements.first() else {
            return Err(TypeCheckError::TypeHintNeeded {
                src: self.named_source(span.file),
                span: span.span,
            });
        };

        for element in elements {
            self.types_equal(first.ty, element.ty, first.span, element.span)?;
        }

        Ok(first.ty)
    }

    fn infer_array_with_expectation(
        &mut self,
        span: Span,
        vec: ThinVec<hir::Expr>,
        expectation: Expectation,
    ) -> Result<tir::Expr, TypeCheckError> {
        let len = vec.len();
        let elements = vec
            .into_iter()
            .map(|e| self.infer_expr(e, None))
            .collect::<Result<ThinVec<_>, TypeCheckError>>()?;

        let element_ty = self.ensure_element_types_equal(span, &elements)?;
        let ty = self.type_table.array(element_ty, len);

        self.types_equal(expectation.ty, ty, expectation.span, span)?;

        Ok(tir::Expr {
            span,
            ty,
            kind: tir::ExprKind::Array(elements),
        })
    }

    fn infer_array_without_expectation(
        &mut self,
        span: Span,
        vec: ThinVec<hir::Expr>,
    ) -> Result<tir::Expr, TypeCheckError> {
        let len = vec.len();
        let elements = vec
            .into_iter()
            .map(|e| self.infer_expr(e, None))
            .collect::<Result<ThinVec<_>, TypeCheckError>>()?;

        let element_ty = self.ensure_element_types_equal(span, &elements)?;
        let ty = self.type_table.array(element_ty, len);

        Ok(tir::Expr {
            span,
            ty,
            kind: tir::ExprKind::Array(elements),
        })
    }

    fn infer_array_expr(
        &mut self,
        span: Span,
        vec: ThinVec<hir::Expr>,
        expectation: Option<Expectation>,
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
                        Some(Expectation {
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
            Type::Comptime(Comptime::Struct(struct_id)) => *struct_id,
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
        expectation: Option<Expectation>,
    ) -> Result<tir::Expr, TypeCheckError> {
        let lhs = self.infer_expr(*lhs, expectation)?;
        let rhs = self.infer_expr(*rhs, expectation)?;

        self.types_equal(lhs.ty, rhs.ty, lhs.span, rhs.span)?;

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
            BinOp::Band | BinOp::Bor | BinOp::Xor | BinOp::Shl | BinOp::Shr => {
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
        expectation: Option<Expectation>,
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
        let ty = self.infer_type_hint(&ty)?;
        let value = Box::new(self.infer_expr(*value, Some(Expectation { span, ty }))?);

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
        expectation: Option<Expectation>,
    ) -> Result<tir::Expr, TypeCheckError> {
        let ty = *self
            .symbol_types
            .get(&sym)
            .expect("bug: no id lit sym type");

        let ty = match expectation {
            Some(expectation) => {
                self.types_equal(expectation.ty, ty, expectation.span, span)?;
                expectation.ty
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
        expectation: Option<Expectation>,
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
        expectation: Option<Expectation>,
    ) -> Result<tir::Expr, TypeCheckError> {
        let expr = self.infer_expr_inner(expr, expectation)?;

        match expectation {
            Some(expectation) => {
                self.types_equal(expectation.ty, expr.ty, expectation.span, expr.span);
                Ok(expr)
            }
            None => Ok(expr),
        }
    }

    fn register_struct_const_decl(
        &mut self,
        name: &str,
        sym: SymbolId,
    ) -> Result<(), TypeCheckError> {
        let struct_ = Struct {
            name: name.to_owned(),
            fields: vec![],
        };

        let struct_id = self.type_table.intern_struct(struct_);
        let type_id = self
            .type_table
            .intern_type(Type::Comptime(Comptime::Struct(struct_id)));

        self.symbol_types.insert(sym, type_id);

        Ok(())
    }

    fn choose_enum_type(&mut self, members_amount: usize) -> Result<TypeId, TypeCheckError> {
        if members_amount <= u8::MAX as usize {
            Ok(self.type_table.u8())
        } else if members_amount <= u16::MAX as usize {
            Ok(self.type_table.u16())
        }
        // Todo: we need to return an error if members amount > `u32::MAX`
        else {
            Ok(self.type_table.u32())
        }
    }

    fn register_enum_const_decl(
        &mut self,
        name: &str,
        sym: SymbolId,
        members: &[hir::EnumMember],
    ) -> Result<(), TypeCheckError> {
        let enum_ = Enum {
            name: name.to_owned(),
            ty: self.choose_enum_type(members.len())?,
            members: members.iter().map(|m| m.sym).collect(),
        };

        let enum_id = self.type_table.intern_enum(enum_);
        let type_id = self
            .type_table
            .intern_type(Type::Comptime(Comptime::Enum(enum_id)));

        for member in members {
            self.symbol_types
                .insert(member.sym, self.type_table.intern_type(Type::Enum(enum_id)));
        }

        self.symbol_types.insert(sym, type_id);

        Ok(())
    }

    fn register_type_const_decl(
        &mut self,
        sym: SymbolId,
        ty: &hir::TypeHint,
    ) -> Result<(), TypeCheckError> {
        let ty = self.infer_type_hint(ty)?;
        self.symbol_types.insert(sym, ty);

        Ok(())
    }

    fn register_const_decl(&mut self, constant: &hir::ConstDecl) -> Result<(), TypeCheckError> {
        match &constant.value {
            hir::ConstValue::Struct { .. } => {
                self.register_struct_const_decl(&constant.name, constant.sym)
            }
            hir::ConstValue::Enum { members, .. } => {
                self.register_enum_const_decl(&constant.name, constant.sym, &members)
            }

            // Todo: move type aliases registration into separate pass
            // cuz this way limits us to use type alias with types that are registered above
            hir::ConstValue::Type(ty) => self.register_type_const_decl(constant.sym, &ty),

            // Note: we're skipping procedures, types and values because
            // we need to register types before
            hir::ConstValue::Proc { .. }
            | hir::ConstValue::ExternProc { .. }
            | hir::ConstValue::Value(_) => Ok(()),
        }
    }

    fn infer_struct_const_decl(
        &mut self,
        sym: SymbolId,
        fields: &[hir::StructField],
    ) -> Result<(), TypeCheckError> {
        let type_id = self
            .symbol_types
            .get(&sym)
            .expect("bug: no type found for registered struct constant");
        let struct_id = match self.type_table.get_type(*type_id) {
            Type::Comptime(Comptime::Struct(id)) => *id,
            _ => panic!("bug: invalid comptime type for registered struct constant"),
        };

        let fields = fields
            .iter()
            .map(|f| {
                Ok(StructField {
                    name: f.name.to_owned(),
                    ty: self.infer_type_hint(&f.hint)?,
                })
            })
            .collect::<Result<Vec<_>, TypeCheckError>>()?;

        let struct_ = self.type_table.get_struct_mut(struct_id);
        struct_.fields = fields;

        Ok(())
    }

    fn infer_enum_const_decl(
        &mut self,
        sym: SymbolId,
        ty: &Option<hir::TypeHint>,
    ) -> Result<(), TypeCheckError> {
        if let Some(ty) = ty {
            let type_id = self
                .symbol_types
                .get(&sym)
                .expect("bug: no type found for registered enum constant");
            let enum_id = match self.type_table.get_type(*type_id) {
                Type::Comptime(Comptime::Enum(id)) => *id,
                _ => panic!("bug: invalid comptime type for registered enum constant"),
            };

            let ty = self.infer_type_hint(&ty)?;

            let enum_ = self.type_table.get_enum_mut(enum_id);
            enum_.ty = ty;
        }

        Ok(())
    }

    fn infer_proc_const_decl(
        &mut self,
        sym: SymbolId,
        params: &[hir::ProcParam],
        result: &Option<hir::TypeHint>,
    ) -> Result<(), TypeCheckError> {
        let params = params
            .iter()
            .map(|p| self.infer_type_hint(&p.hint))
            .collect::<Result<Vec<_>, TypeCheckError>>()?;
        let result = match result {
            Some(result) => self.infer_type_hint(result)?,
            None => self.type_table.void(),
        };

        self.symbol_types
            .insert(sym, self.type_table.proc(params, result));
        Ok(())
    }

    fn infer_extern_proc_const_decl(
        &mut self,
        sym: SymbolId,
        params: &[hir::ProcParam],
        result: &Option<hir::TypeHint>,
    ) -> Result<(), TypeCheckError> {
        let params = params
            .iter()
            .map(|p| self.infer_type_hint(&p.hint))
            .collect::<Result<Vec<_>, TypeCheckError>>()?;
        let result = match result {
            Some(result) => self.infer_type_hint(result)?,
            None => self.type_table.void(),
        };

        self.symbol_types
            .insert(sym, self.type_table.proc(params, result));
        Ok(())
    }

    fn infer_const_decl(&mut self, constant: &hir::ConstDecl) -> Result<(), TypeCheckError> {
        match &constant.value {
            hir::ConstValue::Struct { fields } => {
                self.infer_struct_const_decl(constant.sym, &fields)
            }
            hir::ConstValue::Enum { ty, .. } => self.infer_enum_const_decl(constant.sym, ty),
            hir::ConstValue::Proc { params, result, .. } => {
                self.infer_proc_const_decl(constant.sym, params, result)
            }
            hir::ConstValue::ExternProc { params, result, .. } => {
                self.infer_extern_proc_const_decl(constant.sym, params, result)
            }

            // Note: we're skipping values because we need an information
            // about procedure signatures and struct field types before
            // typechecking value's body
            hir::ConstValue::Value(_) => Ok(()),

            // Note: types are ready before this pass
            hir::ConstValue::Type(_) => Ok(()),
        }
    }

    fn check_proc_const_decl(
        &mut self,
        sym: SymbolId,
        params: Vec<hir::ProcParam>,
        block: hir::Block,
    ) -> Result<tir::ConstValue, TypeCheckError> {
        let type_id = self
            .symbol_types
            .get(&sym)
            .expect("bug: no type found for registered procedure");
        let (param_tys, result_ty) = match self.type_table.get_type(*type_id) {
            Type::Proc { params, result } => (params, result),
            _ => panic!("bug: invalid type for registered procedure"),
        };

        self.with_function_ctxt(*result_ty, || {
            Ok(tir::ConstValue::Proc {
                params: params
                    .into_iter()
                    .zip(param_tys)
                    .map(|(p, ty)| tir::ProcParam {
                        span: p.span,
                        name: p.name,
                        sym,
                        ty: *ty,
                    })
                    .collect(),
                result: *result_ty,
                block: self.check_block(*block),
            })
        })
    }

    fn check_value_const_decl(
        &mut self,
        sym: SymbolId,
        expr: hir::Expr,
    ) -> Result<tir::ConstValue, TypeCheckError> {
        let type_id = self
            .symbol_types
            .get(&sym)
            .expect("bug: no type found for registered value constant");
    }

    fn check_const_decl(
        &mut self,
        constant: hir::ConstDecl,
    ) -> Result<tir::ConstValue, TypeCheckError> {
        match constant.value {
            hir::ConstValue::Proc {
                params,
                result,
                block,
            } => self.check_proc_const_decl(constant.sym, params, block),
            hir::ConstValue::Value(expr) => todo!(),

            // We're done with structs, enums, types and external procedures
            hir::ConstValue::Struct { .. }
            | hir::ConstValue::Enum { .. }
            | hir::ConstValue::Type(_)
            | hir::ConstValue::ExternProc { .. } => Ok(()),
        }
    }

    fn register_builtins(&mut self, builtins: &ResolvedBuiltins) {
        for (symbol, builtin) in builtins {
            let comptime_primitive = match builtin {
                Builtin::S8 => ComptimePrimitive::S8,
                Builtin::S16 => ComptimePrimitive::S16,
                Builtin::S32 => ComptimePrimitive::S32,
                Builtin::S64 => ComptimePrimitive::S64,
                Builtin::U8 => ComptimePrimitive::U8,
                Builtin::U16 => ComptimePrimitive::U16,
                Builtin::U32 => ComptimePrimitive::U32,
                Builtin::U64 => ComptimePrimitive::U64,
                Builtin::F32 => ComptimePrimitive::F32,
                Builtin::F64 => ComptimePrimitive::F64,
                Builtin::Bool => ComptimePrimitive::Bool,
                Builtin::Void => ComptimePrimitive::Void,
            };

            self.symbol_types.insert(
                *symbol,
                self.type_table
                    .intern_type(Type::Comptime(Comptime::Primitive(comptime_primitive))),
            );
        }
    }

    fn check_program(
        mut self,
        program: hir::Program,
        builtins: &ResolvedBuiltins,
    ) -> Result<tir::Program, TypeCheckError> {
        let declarations = vec![];
        let directives = vec![];

        // 1) Register all builtins
        self.register_builtins(builtins);

        // 2) Register all constants
        for decl in &program.declarations {
            if let hir::DeclKind::Const(constant) = &decl.kind {
                self.register_const_decl(constant);
            }
        }

        // 3) Infer all constant inner types
        for decl in &program.declarations {
            if let hir::DeclKind::Const(constant) = &decl.kind {
                self.infer_const_decl(constant);
            }
        }

        // 4) Typecheck bodies
        for decl in program.declarations {
            match decl.kind {
                hir::DeclKind::Const(constant) => self.check_const_decl(constant),
                hir::DeclKind::Var(var_decl) => todo!(),
            }
        }

        Ok(tir::Program {
            declarations,
            directives,
        })
    }
}
