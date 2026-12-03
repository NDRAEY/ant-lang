use crate::{
    codegen::llvm::errors::CodegenError, lex::errors::LexError, parse::errors::ParseError,
    resolve::errors::ResolveError, tycheck::errors::TypeCheckError,
};
use miette::Diagnostic;
use std::io;
use thiserror::Error;

/// Defines parsing error
#[derive(Error, Diagnostic, Debug)]
pub enum CompileError {
    #[error(transparent)]
    #[diagnostic(transparent)]
    Lex(#[from] LexError),
    #[error(transparent)]
    #[diagnostic(transparent)]
    Parse(#[from] ParseError),
    #[error(transparent)]
    #[diagnostic(transparent)]
    Resolve(#[from] ResolveError),
    #[error(transparent)]
    #[diagnostic(transparent)]
    TypeCheck(#[from] TypeCheckError),
    #[error(transparent)]
    #[diagnostic(transparent)]
    Codegen(#[from] CodegenError),
    #[error(transparent)]
    IO(#[from] io::Error),
}
