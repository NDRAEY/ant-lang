use crate::{
    middle::mir::{self, FuncId},
    resolve::symbol::SymbolId,
    tycheck::{TypeCheckResult, ty::StructId},
    util::NoHashMap,
};

pub struct Lowerer {
    program: mir::Program,
    tir: TypeCheckResults,
    symbol_to_func: NoHashMap<SymbolId, FuncId>,
    symbol_to_struct: NoHashMap<SymbolId, StructId>,
}

impl Lowerer {}
