use crate::ctxt::source_map::FileId;
use miette::SourceSpan;
use std::{fmt::Debug, mem, ops::Add};

#[derive(PartialEq, Clone, Copy, Eq, Hash)]
pub struct Span {
    pub span: SourceSpan,
    pub file: FileId,
}

impl Span {
    pub const POISONED: Self = unsafe { mem::zeroed() };
}

impl Debug for Span {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Span").field(&self.span).finish()
    }
}

impl Add for Span {
    type Output = Span;

    /// Note: takes self's file as a new span's file
    fn add(self, rhs: Self) -> Self::Output {
        let start = self.span.offset();
        let end = rhs.span.offset() + rhs.span.len();
        Span {
            file: self.file,
            span: SourceSpan::from((start, end - start)),
        }
    }
}

impl From<Span> for SourceSpan {
    fn from(val: Span) -> Self {
        val.span
    }
}
