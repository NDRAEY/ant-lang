use std::sync::Arc;

use miette::{Diagnostic, NamedSource, SourceSpan};
use thiserror::Error;

#[derive(Error, Diagnostic, Debug)]
pub enum Marker {
    #[error("struct `{from}` refers to `{to}`")]
    #[diagnostic(severity(advice))]
    Ref {
        from: String,
        to: String,
        #[source_code]
        src: Arc<NamedSource<String>>,
        #[label()]
        span: SourceSpan,
    },
}
#[derive(Error, Diagnostic, Debug)]
pub enum ReprError {
    #[error("struct `{name}` has infinite size")]
    #[diagnostic(
        code(repr::infinite_struct),
        help("use a pointer to break the cycle, e.g. `*{name}`")
    )]
    InfiniteSize {
        name: String,
        #[related]
        markers: Vec<Marker>,
    },
}
