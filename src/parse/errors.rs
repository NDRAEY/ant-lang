/// Imports
use crate::lex::{errors::LexError, token::TokenKind};
use miette::{Diagnostic, NamedSource, SourceSpan};
use std::sync::Arc;
use thiserror::Error;

/// Defines parsing error
#[derive(Error, Diagnostic, Debug)]
pub enum ParseError {
    #[error(transparent)]
    #[diagnostic(transparent)]
    Lex(#[from] LexError),
    #[error("unexpected token `{got:?}`. expected `{expected:?}`")]
    #[diagnostic(code(parse::unexpected_tk))]
    ExpectedOne {
        got: TokenKind,
        expected: TokenKind,
        #[source_code]
        src: Arc<NamedSource<String>>,
        #[label("got unexpected token here...")]
        span: SourceSpan,
    },
    #[error("unexpected token `{got:?}`. expected one of `{expected:?}`")]
    #[diagnostic(code(parse::unexpected_tk))]
    ExpectedOneOf {
        got: TokenKind,
        expected: Vec<TokenKind>,
        #[source_code]
        src: Arc<NamedSource<String>>,
        #[label("got unexpected token here...")]
        span: SourceSpan,
    },
    #[error("unexpected end of file.")]
    #[diagnostic(code(parse::unexpected_eof))]
    UnexpectedEof {
        #[source_code]
        src: Arc<NamedSource<String>>,
    },
}
