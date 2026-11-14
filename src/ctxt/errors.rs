use std::io;

use crate::{
    lex::{errors::LexError, token},
    parse::errors::ParseError,
};
use miette::Diagnostic;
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
    IO(#[from] io::Error),
}
