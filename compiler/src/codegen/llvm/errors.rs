use inkwell::builder::BuilderError;
use miette::Diagnostic;
use thiserror::Error;

#[derive(Error, Diagnostic, Debug)]
pub enum CodegenError {
    #[error("llvm builder error: {0}")]
    #[diagnostic(code(codegen::llvm::builder_error))]
    Builder(#[from] BuilderError),
}
