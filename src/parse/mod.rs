pub mod ast;
pub mod errors;

use crate::{
    lex::{
        Lexer,
        token::{Token, TokenKind},
    }, parse::{
        ast::{ConstDecl, ConstValue, Decl, DeclKind, Directive, Program, TypeHint, TypeHintKind, VarDecl}, errors::ParseError,
    },
};
use miette::NamedSource;
use std::sync::Arc;
use thin_vec::thin_vec;

pub type ParseResult<T> = Result<T, ParseError>;

/// Defines a parser, an entity that uses tokens iterator (lexer)
///  to build an AST (abstract syntax tree)
pub struct Parser<'s> {
    pub(crate) source: Arc<NamedSource<String>>,
    pub(crate) lexer: Lexer<'s>,

    /// Previously consumed token
    pub(crate) previous: Option<Token>,

    /// Current token under inspection
    pub(crate) current: Option<Token>,

    /// Lookahead token
    pub(crate) next: Option<Token>,
}

impl<'s> Parser<'s> {
    pub fn new(source: Arc<NamedSource<String>>, mut lexer: Lexer<'s>) -> Self {
        let current = lexer.next();
        let next = lexer.next();
        Self {
            source,
            lexer,
            previous: None,
            current,
            next,
        }
    }

    pub fn type_hint(&mut self) -> ParseResult<TypeHint> {
        let tok = self.bump()?;
        match tok.kind {
            TokenKind::Id => Ok(TypeHint { span: tok.span, kind: TypeHintKind::Id(tok.lexeme) }),
            TokenKind::Bang => Ok(TypeHint { span: tok.span, kind: TypeHintKind::Never }),
            TokenKind::Star => {
                let ty = self.type_hint()?;
                Ok(TypeHint { span: tok.span + ty.span.clone(), kind: TypeHintKind::Ptr(Box::new(ty)) })
            },
            TokenKind::Bar => {
                let params = self.sep_by(TokenKind::Comma, |p| p.type_hint())?;
                self.expect(TokenKind::Bar);

                let result = if self.check(TokenKind::Arrow) {
                    Some(Box::new(self.type_hint()?))
                } else {
                    None
                };

                let end = self.prev()?;
                Ok(TypeHint { span: tok.span + end.span.clone(), kind: TypeHintKind::Proc { params, result } })
            },
            TokenKind::Lparen => {
                let tys = self.sep_by(TokenKind::Comma, |p| p.type_hint())?;
                let end = self.expect(TokenKind::Rparen)?;

                Ok(TypeHint { span: tok.span + end.span, kind: TypeHintKind::Tuple(tys) })
            },
            TokenKind::Lbracket => {
                if self.check(TokenKind::Rbracket) {
                    self.bump()?;
                    let ty = self.type_hint()?;
                    Ok(TypeHint { span: tok.span + ty.span.clone(), kind: TypeHintKind::Slice(Box::new(ty)) })
                } else {
                    let amount = self.expect(TokenKind::Number)?;
                    self.expect(TokenKind::Rbracket)?;
                    let ty = self.type_hint()?;
                    Ok(TypeHint { span: tok.span + ty.span.clone(), kind: TypeHintKind::Array { len: amount, ty: Box::new(ty) } })
                }
            }
            other => {
                return Err(ParseError::ExpectedOneOf {
                    got: other,
                    expected: vec![TokenKind::Id, TokenKind::Bang, TokenKind::Star, TokenKind::Bar, TokenKind::Lparen, TokenKind::Lbracket],
                    src: self.source.clone(),
                    span: tok.span.1.clone().into(),
                });
            }
        }
    }

    pub fn constant_value(&mut self) -> ParseResult<ConstValue> {
        todo!()
    }

    pub fn declaration(&mut self) -> ParseResult<Decl> {
        let names = self.sep_by(TokenKind::Comma, |p| p.bump())?;

        if names.len() > 1 {

        } else {
            let name = names.
        }

        let tok = self.bump()?;
        let (hint, is_const) = match tok.kind {
            TokenKind::DoubleColon => (None, true),
            TokenKind::Colon => {
                let hint = self.type_hint()?;
                let is_const = if self.check(TokenKind::Colon) {
                    self.bump();
                    true
                } else {
                    false
                };
                (Some(hint), is_const)
            }
            other => {
                return Err(ParseError::ExpectedOneOf {
                    got: other,
                    expected: vec![TokenKind::DoubleColon, TokenKind::Colon],
                    src: self.source.clone(),
                    span: tok.span.into().clone(),
                });
            }
        };

        let kind = if is_const {
            let values = self.sep_by(TokenKind::Comma, |p| p.constant_value())?;
            DeclKind::Const(
                names
                    .into_iter()
                    .zip(values)
                    .map(|(id, value)| ConstDecl {
                        name: id.lexeme,
                        hint,
                        value,
                    })
                    .collect(),
            )
        } else {
            let values = self.sep_by(TokenKind::Comma, |p| p.expr())?;
            DeclKind::Vars(
                names
                    .into_iter()
                    .zip(values)
                    .map(|(id, value)| VarDecl {
                        name: id.lexeme,
                        hint,
                        value,
                    })
                    .collect(),
            )
        };

        let end_span = self.prev()?.span;

        Ok(Decl {
            span: id.span + end_span,
            kind,
        })
    }

    pub fn directive(&mut self) -> ParseResult<Directive> {
        self.bump()?;
        let id = self.expect(TokenKind::Id)?;

        let args = {
            let mut args = vec![];
            while !self.check(TokenKind::Semi) {
                args.push(self.bump()?);
            }
            args
        };

        Ok(Directive {
            name: id.lexeme,
            args,
        })
    }

    pub fn program(&mut self) -> ParseResult<Program> {
        let mut program = Program::default();

        if self.current.is_some() {
            loop {
                match &self.current {
                    Some(tok) => match tok.kind {
                        TokenKind::Hash => program.directives.push(self.directive()?),
                        TokenKind::Id => program.declarations.push(self.declaration()?),
                        other => {
                            return Err(ParseError::ExpectedOneOf {
                                got: other,
                                expected: vec![TokenKind::Hash, TokenKind::Id],
                                src: self.source.clone(),
                                span: tok.span.1.clone().into(),
                            });
                        }
                    },
                    None => break,
                }
            }
        }

        Ok(program)
    }

    /// Parses separated items without open and close tokens
    pub(crate) fn sep_by<T>(
        &mut self,
        sep: TokenKind,
        mut parse_item: impl FnMut(&mut Self) -> ParseResult<T>,
    ) -> ParseResult<Vec<T>> {
        let mut items = Vec::new();

        loop {
            items.push(parse_item(self)?);
            if self.check(sep) {
                self.expect(sep)?;
            } else {
                break;
            }
        }

        Ok(items)
    }

    /// Parses separated items with open and close tokens
    pub(crate) fn sep_by_2<T>(
        &mut self,
        open: TokenKind,
        close: TokenKind,
        sep: TokenKind,
        mut parse_item: impl FnMut(&mut Self) -> ParseResult<T>,
    ) -> ParseResult<Vec<T>> {
        let mut items = Vec::new();
        self.expect(open)?;

        if !self.check(close) {
            loop {
                items.push(parse_item(self)?);
                if self.check(sep) {
                    self.expect(sep)?;
                    if self.check(close) {
                        break;
                    }
                } else {
                    break;
                }
            }
        }

        self.expect(close)?;
        Ok(items)
    }

    /// Returns whether current token kind is specified one.
    /// Returns `false` if current token is `None`.
    pub fn check(&self, tk: TokenKind) -> bool {
        match &self.current {
            Some(it) => it.kind == tk,
            None => false,
        }
    }

    /// Returns current token.
    /// Bails if current token is `None`.
    pub fn peek(&self) -> ParseResult<&Token> {
        match &self.current {
            Some(tk) => Ok(tk),
            None => Err(ParseError::UnexpectedEof {
                src: self.source.clone(),
            }),
        }
    }

    /// Returns previous token.
    /// Bails if previous token is `None`.
    pub fn prev(&self) -> ParseResult<&Token> {
        match &self.previous {
            Some(tk) => Ok(tk),
            None => Err(ParseError::UnexpectedEof {
                src: self.source.clone(),
            }),
        }
    }

    /// Compares current token kind with expected one
    /// Bails if current token is `None` and on token kinds missmatch.
    pub fn expect(&mut self, tk: TokenKind) -> ParseResult<Token> {
        match &self.current {
            Some(it) => {
                if it.kind == tk {
                    self.bump()
                } else {
                    Err(ParseError::ExpectedOne {
                        got: it.kind.clone(),
                        expected: tk,
                        src: self.source.clone(),
                        span: it.span.1.clone().into(),
                    })
                }
            }
            None => Err(ParseError::UnexpectedEof {
                src: self.source.clone(),
            }),
        }
    }

    /// Returns current token and takes a step in an iterator of tokens
    pub fn bump(&mut self) -> ParseResult<Token> {
        self.previous = self.current.take();
        self.current = self.next.take();
        self.next = self.lexer.next().transpose()?;
        Ok(self.previous.clone().unwrap())
    }
}
