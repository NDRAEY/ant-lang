use inkwell::{
    AddressSpace,
    basic_block::BasicBlock,
    builder::Builder,
    context::Context,
    module::Module,
    targets::TargetData,
    types::{BasicType, BasicTypeEnum},
    values::{BasicValueEnum, FunctionValue, PointerValue},
};
use nohash_hasher::BuildNoHashHasher;

use crate::{
    parse::ast::Lit,
    resolve::symbol::{SymbolId, SymbolTable},
    tycheck::{
        tir::{DeferKind, Expr, ExprKind},
        ty::{
            Type::{self},
            TypeId, TypeTable,
        },
    },
    util::NoHashMap,
};

enum LlvmValue<'llvm> {
    Local(TypeId, PointerValue<'llvm>),
    Global(TypeId, PointerValue<'llvm>),
    Func(FunctionValue<'llvm>),
}

pub struct LoopCtxt<'llvm> {
    break_block: BasicBlock<'llvm>,
    continue_block: BasicBlock<'llvm>,
}

pub struct ScopeCtxt {
    defers: Vec<DeferKind>,
}

pub struct CodeGenerator<'llvm, 'a> {
    ctxt: &'llvm Context,
    builder: Builder<'llvm>,
    module: Module<'llvm>,

    types: &'a TypeTable,
    symbols: &'a SymbolTable,

    ty_to_llvm: NoHashMap<TypeId, BasicTypeEnum<'llvm>>,
    sym_to_llvm: NoHashMap<SymbolId, LlvmValue<'llvm>>,

    current_function: Option<FunctionValue<'llvm>>,
    loops: Vec<LoopCtxt<'llvm>>,
    scopes: Vec<ScopeCtxt>,
}

impl<'llvm, 'a> CodeGenerator<'llvm, 'a> {
    pub fn new(
        ctxt: &'llvm Context,
        module_name: &str,
        types: &'a TypeTable,
        symbols: &'a SymbolTable,
    ) -> Self {
        let module = ctxt.create_module(module_name);
        let builder = ctxt.create_builder();

        Self {
            ctxt,
            module,
            builder,
            types,
            symbols,
            // Todo: specify the capacity to avoid unnecessary allocations
            ty_to_llvm: NoHashMap::with_hasher(BuildNoHashHasher::new()),
            sym_to_llvm: NoHashMap::with_hasher(BuildNoHashHasher::new()),
            current_function: None,
            loops: Vec::new(),
            scopes: Vec::new(),
        }
    }

    fn empty_type(&mut self) -> BasicTypeEnum<'llvm> {
        self.ctxt.struct_type(&[], false).into()
    }

    fn lower_type(&mut self, id: TypeId) -> BasicTypeEnum<'llvm> {
        if let Some(ty) = self.ty_to_llvm.get(&id) {
            return *ty;
        }

        let llvm_ty: BasicTypeEnum<'llvm> = match self.types.get_type(id) {
            Type::S8 | Type::U8 => self.ctxt.i8_type().into(),
            Type::S16 | Type::U16 => self.ctxt.i16_type().into(),
            Type::S32 | Type::U32 => self.ctxt.i32_type().into(),
            Type::S64 | Type::U64 => self.ctxt.i64_type().into(),
            Type::F32 => self.ctxt.f32_type().into(),
            Type::F64 => self.ctxt.f64_type().into(),
            Type::Bool => self.ctxt.bool_type().into(),
            Type::Void | Type::Never => self.empty_type(),
            Type::Ptr(_) | Type::Proc { .. } => self.ctxt.ptr_type(AddressSpace::default()).into(),
            Type::Tuple(ids) => {
                let tys: Vec<_> = ids.iter().map(|id| self.lower_type(*id)).collect();
                self.ctxt.struct_type(&tys, false).into()
            }
            Type::Slice(id) => self
                .ctxt
                .struct_type(
                    &[
                        self.ctxt.i64_type().into(),
                        self.ctxt.ptr_type(AddressSpace::default()).into(),
                    ],
                    false,
                )
                .into(),
            Type::Array { ty, len } => {
                let elem = self.lower_type(*ty);
                elem.array_type(*len as u32).into()
            }
            Type::Struct(struct_id) => {
                // Note: an opaque first, because struct body can infer itself
                let struct_ = self
                    .ctxt
                    .opaque_struct_type(&format!("struct_{struct_id:?}"));

                let fields = self
                    .types
                    .get_struct(*struct_id)
                    .fields
                    .iter()
                    .map(|f| self.lower_type(f.ty))
                    .collect::<Vec<_>>();

                struct_.set_body(&fields, false);

                struct_.into()
            }
            Type::Enum(enum_id) => {
                let repr = self.types.get_enum(*enum_id).repr;
                self.lower_type(repr)
            }
            Type::Comptime(_) => panic!("bug: comptime value in codegen"),
            Type::INVALID => unreachable!(),
        };

        self.ty_to_llvm.insert(id, llvm_ty);

        llvm_ty
    }

    fn lower_lit(&mut self, lit: Lit, ty: TypeId) -> BasicValueEnum<'llvm> {
        match lit {
            Lit::Int(token) => self
                .lower_type(ty)
                .into_int_type()
                .const_int(
                    token
                        .lexeme
                        .parse()
                        .expect("bug: invalid int during codegen"),
                    false,
                )
                .into(),
            Lit::Float(token) => self
                .lower_type(ty)
                .into_float_type()
                .const_float(
                    token
                        .lexeme
                        .parse()
                        .expect("bug: invalid int during codegen"),
                )
                .into(),
            Lit::Bool(token) => self
                .lower_type(ty)
                .into_int_type()
                .const_int(
                    token
                        .lexeme
                        .parse::<bool>()
                        .expect("bug: invalid int during codegen") as u64,
                    false,
                )
                .into(),
            Lit::String(token) => todo!(),
            // Todo: check for empty char
            Lit::Char(token) => self
                .lower_type(ty)
                .into_int_type()
                .const_int(
                    token
                        .lexeme
                        .chars()
                        .next()
                        .expect("bug: empty char literal during codegen")
                        as u64,
                    false,
                )
                .into(),
            Lit::Nil => self.lower_type(ty).into_pointer_type().const_null().into(),
        }
    }

    fn lower_expr(&mut self, expr: Expr) -> Option<BasicValueEnum<'llvm>> {
        match expr.kind {
            ExprKind::Lit(lit) => Some(self.lower_lit(lit, expr.ty)),
            ExprKind::Tuple(elements) => {
                let struct_ = self.lower_type(expr.ty).into_struct_type();
                let mut value = struct_.get_undef();

                for (i, el) in elements.into_iter().enumerate() {
                    let expr = self.lower_expr(el).unwrap();
                    value = self
                        .builder
                        .build_insert_value(value, expr, i as u32, "tuple")
                        .unwrap()
                        .into_struct_value();
                }

                Some(value)
            }
            ExprKind::Array(thin_vec) => todo!(),
            ExprKind::Struct { ty, fields } => todo!(),
            ExprKind::Bin { lhs, rhs, op } => todo!(),
            ExprKind::Un { value, op } => todo!(),
            ExprKind::Cast { value, ty } => todo!(),
            ExprKind::Id(symbol_id) => todo!(),
            ExprKind::Field { value, kind } => todo!(),
            ExprKind::IntrinsicField { value, field } => todo!(),
            ExprKind::Index { value, index } => todo!(),
            ExprKind::Call { value, args } => todo!(),
            ExprKind::SizeOf(type_id) => todo!(),
            ExprKind::Proc {
                params,
                result,
                block,
            } => todo!(),
        }
    }
}
