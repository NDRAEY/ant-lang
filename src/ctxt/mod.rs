pub mod errors;
pub mod source_map;

use nohash_hasher::BuildNoHashHasher;

use crate::{
    ctxt::{
        errors::CompileError,
        source_map::{FileId, SourceMap},
    },
    lex::Lexer,
    parse::{Parser, ast},
    resolve::{Resolver, hir, symbol::SymbolTable},
    util::NoHashMap,
};
use std::{fs, path::PathBuf};

/// Defines compilation's input data
pub struct CompileInput {
    pub files: Vec<PathBuf>,
    pub linker_flags: Vec<String>,
}

/// Defines single compilation context that lives
/// during the compilation process and can't live less.
pub struct CompileCtxt {
    pub input: CompileInput,
    pub source_map: SourceMap,
}

impl CompileCtxt {
    pub fn new(input: CompileInput) -> Self {
        Self {
            input,
            source_map: SourceMap::new(),
        }
    }

    fn read(&mut self) -> Result<Vec<FileId>, CompileError> {
        let mut ids = Vec::new();

        for file in &self.input.files {
            match fs::read_to_string(file) {
                Ok(text) => {
                    // Safety: `read_to_string` guarantees that path has file name
                    let name = file.file_name().unwrap().to_string_lossy().to_string();
                    ids.push(self.source_map.insert(name, text))
                }
                Err(err) => return Err(err.into()),
            }
        }

        Ok(ids)
    }

    fn parse(&mut self, files: Vec<FileId>) -> Result<NoHashMap<FileId, ast::File>, CompileError> {
        let mut result = NoHashMap::with_hasher(BuildNoHashHasher::new());

        for file_id in files {
            let source = self.source_map.get(file_id);
            let lexer = Lexer::new(&self, file_id, source.inner());
            let mut parser = Parser::new(&self, file_id, lexer)?;
            result.insert(file_id, parser.file(file_id)?);
        }

        Ok(result)
    }

    fn resolve(
        &mut self,
        files: Vec<ast::File>,
    ) -> Result<(hir::Program, SymbolTable), CompileError> {
        let resolver = Resolver::new(self);
        Ok(resolver.resolve(files)?)
    }

    pub fn compile(&mut self) -> Result<(hir::Program, SymbolTable), CompileError> {
        let files = self.read()?;
        let ast = self.parse(files)?;
        let hir = self.resolve(ast.values().cloned().collect());
        hir
    }
}
