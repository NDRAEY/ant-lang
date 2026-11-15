use crate::lex::{errors::LexError, token::TokenKind};
use miette::{Diagnostic, NamedSource, SourceSpan};
use std::sync::Arc;
use thiserror::Error;

#[derive(Error, Diagnostic, Debug)]
pub enum ResolveError {
    #[error("name `{name:?}` is not defined in scope")]
    #[diagnostic(code(res::undefined_name))]
    UndefinedName {
        name: String,
        #[source_code]
        src: Arc<NamedSource<String>>,
        #[label("got undefined name here...")]
        span: SourceSpan,
    },
    #[error("invalid struct in struct literal")]
    #[diagnostic(code(res::invalid_struct_lit))]
    InvalidStructLit {
        #[source_code]
        src: Arc<NamedSource<String>>,
        #[label("this couldn't be a struct name")]
        span: SourceSpan,
    },
    #[error("constant `{name:?}` is already defined in scope")]
    #[diagnostic(code(res::redefinition))]
    ConstRedefinition {
        name: String,
        #[source_code]
        src: Arc<NamedSource<String>>,
        #[label("redefinition here...")]
        span: SourceSpan,
    },
    #[error("name `{name:?}` couldn't be captured")]
    #[diagnostic(code(res::variable_capture))]
    VariableCapture {
        name: String,
        #[source_code]
        src: Arc<NamedSource<String>>,
        #[label("capture here...")]
        span: SourceSpan,
    },
}
