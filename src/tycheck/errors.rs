use miette::{Diagnostic, NamedSource, SourceSpan};
use std::sync::Arc;
use thiserror::Error;

#[derive(Error, Diagnostic, Debug)]
pub enum TypeCheckError {
    #[error("expected `{expected}` type, got `{got}` type")]
    #[diagnostic(code(tycheck::types_missmatch))]
    TypesMIssmatch {
        expected: String,
        got: String,
        #[source_code]
        src: Arc<NamedSource<String>>,
        #[label("this type is `{expected}`")]
        expected_span: SourceSpan,
        #[label("this type is `{got}`")]
        got_span: SourceSpan,
    },
    #[error("found unknown type")]
    #[diagnostic(code(tycheck::unknown_type))]
    UnknownType {
        #[source_code]
        src: Arc<NamedSource<String>>,
        #[label("this type is unknown")]
        span: SourceSpan,
    },
}
