use crate::{
    middle::mir::{self, FuncId},
    resolve::symbol::SymbolId,
    tycheck::ty::StructId,
    util::NoHashMap,
};

pub struct Lowerer {
    program: mir::Program,
    symbol_to_func: NoHashMap<SymbolId, FuncId>,
    symbol_to_struct: NoHashMap<SymbolId, StructId>,
}

impl Lowerer {}
