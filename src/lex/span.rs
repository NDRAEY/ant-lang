use miette::SourceSpan;
use std::{fmt::Debug, ops::Add};

/// Represents source code span
#[derive(PartialEq, Clone, Copy, Eq)]
pub struct Span(pub SourceSpan);

impl Debug for Span {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Span").field(&self.0).finish()
    }
}

impl Add for Span {
    type Output = Span;

    fn add(self, rhs: Self) -> Self::Output {
        let start = self.0.offset();
        let end = rhs.0.offset() + rhs.0.len();
        Span(SourceSpan::from((start, end - start)))
    }
}

impl Into<SourceSpan> for Span {
    fn into(self) -> SourceSpan {
        self.0
    }
}
