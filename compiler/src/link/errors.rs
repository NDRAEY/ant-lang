use std::io;

use inkwell::support::LLVMString;
use miette::Diagnostic;
use thiserror::Error;

#[derive(Error, Diagnostic, Debug)]
pub enum LinkError {
    #[error(transparent)]
    Llvm(#[from] LLVMString),
    #[error(transparent)]
    IO(#[from] io::Error),
    #[error("clang link error occured")]
    Clang,
}
