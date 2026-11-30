use inkwell::{
    basic_block::BasicBlock,
    builder::Builder,
    context::Context,
    module::Module,
    types::BasicTypeEnum,
    values::{FunctionValue, PointerValue},
};

use crate::{
    resolve::symbol::{SymbolId, SymbolTable},
    tycheck::{
        tir::DeferKind,
        ty::{TypeId, TypeTable},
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
    context: &'llvm Context,
    ctxt: Builder<'llvm>,
    module: Module<'llvm>,

    types: &'a TypeTable,
    symbols: &'a SymbolTable,

    ty_to_llvm: NoHashMap<TypeId, BasicTypeEnum<'llvm>>,
    sym_to_llvm: NoHashMap<SymbolId, LlvmValue<'llvm>>,

    current_function: Option<FunctionValue<'llvm>>,
    loops: Vec<LoopCtxt<'llvm>>,
    scopes: Vec<ScopeCtxt>,
}
