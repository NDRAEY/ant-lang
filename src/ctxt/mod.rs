pub mod errors;
pub mod source_map;

use crate::{
    ctxt::{
        errors::CompileError,
        source_map::{FileId, SourceMap},
    },
    lex::Lexer,
    parse::{Parser, ast},
    resolve::{ResolveResults, Resolver},
    tycheck::{TypeCheckResults, TypeChecker},
    util::NoHashMap,
};
use nohash_hasher::BuildNoHashHasher;
use std::{fs, path::PathBuf, time::Instant};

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
        let time_before = Instant::now();
        let mut lines_counter: u64 = 0;
        let mut result = NoHashMap::with_hasher(BuildNoHashHasher::new());

        for file_id in files {
            let source = self.source_map.get(file_id);
            let lines_processed = source.inner().lines().count();
            let lexer = Lexer::new(&self, file_id, source.inner());
            let mut parser = Parser::new(&self, file_id, lexer)?;

            lines_counter += lines_processed as u64;
            result.insert(file_id, parser.file(file_id)?);
        }

        let time_elapsed = time_before.elapsed().as_secs_f64();
        println!("Parsed {} lines in {}s", lines_counter, time_elapsed);

        Ok(result)
    }

    fn resolve(&mut self, files: Vec<ast::File>) -> Result<ResolveResults, CompileError> {
        let time_before = Instant::now();
        let files_amount = files.len();

        let resolver = Resolver::new(self);
        let result = resolver.resolve(files)?;

        let time_elapsed = time_before.elapsed().as_secs_f64();
        println!("Resolved {} files in {}s", files_amount, time_elapsed);

        Ok(result)
    }

    fn typecheck(
        &mut self,
        resolve_results: ResolveResults,
    ) -> Result<TypeCheckResults, CompileError> {
        let time_before = Instant::now();
        let decls_amount = resolve_results.program.declarations.len();

        let type_checker = TypeChecker::new(self, &resolve_results.builtins);
        let result = type_checker.check_program(resolve_results.program)?;

        let time_elapsed = time_before.elapsed().as_secs_f64();
        println!(
            "Typechecked {} declarations in {}s",
            decls_amount, time_elapsed
        );

        Ok(result)
    }

    pub fn compile(&mut self) -> Result<(), CompileError> {
        let files = self.read()?;
        let ast = self.parse(files)?;
        let resolve_results = self.resolve(ast.into_values().collect())?;
        let _ = self.typecheck(resolve_results)?;
        // todo!()
        Ok(())
    }
}
