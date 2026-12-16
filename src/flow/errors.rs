use miette::{Diagnostic, NamedSource, SourceSpan};
use std::sync::Arc;
use thiserror::Error;

#[derive(Error, Diagnostic, Debug)]
pub enum ControlFlowError {
    #[error("found `break` outside loop")]
    #[diagnostic(code(flow::break_outside_loop))]
    BreakOutsideLoop {
        #[source_code]
        src: Arc<NamedSource<String>>,
        #[label("got `break` here...")]
        span: SourceSpan,
    },
    #[error("found `continue` outside loop")]
    #[diagnostic(code(flow::continue_outside_loop))]
    ContinueOutsideLoop {
        #[source_code]
        src: Arc<NamedSource<String>>,
        #[label("got `continue` here...")]
        span: SourceSpan,
    },
    #[error("found `return` inside defer block")]
    #[diagnostic(code(flow::return_inside_defer))]
    ReturnInsideDefer {
        #[source_code]
        src: Arc<NamedSource<String>>,
        #[label("got `return` here...")]
        span: SourceSpan,
    },
    #[error("non-void procedure doesn't return a value in all control paths")]
    #[diagnostic(code(flow::no_return_on_all_paths))]
    NoReturnOnAllPaths {
        #[source_code]
        src: Arc<NamedSource<String>>,
        #[label("this procedure doesn't return a value in all control paths")]
        span: SourceSpan,
    },
}
