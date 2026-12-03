use crate::ctxt::source_map::FileId;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SymbolId(u32);
impl nohash_hasher::IsEnabled for SymbolId {}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SymbolKind {
    Const,
    Var,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Symbol {
    pub id: FileId,
    pub kind: SymbolKind,
}

#[derive(Debug)]
pub struct SymbolTable {
    table: Vec<Symbol>,
}

impl SymbolTable {
    pub fn new() -> Self {
        Self { table: Vec::new() }
    }

    pub fn fresh(&mut self, id: FileId, kind: SymbolKind) -> SymbolId {
        self.table.push(Symbol { id, kind });
        SymbolId(self.table.len() as u32 - 1)
    }

    pub fn lookup(&self, id: SymbolId) -> Symbol {
        self.table[id.0 as usize]
    }
}

impl Default for SymbolTable {
    fn default() -> Self {
        Self::new()
    }
}
