pub mod ast;
pub mod errors;

use crate::{
    lex::{
        Lexer,
        token::{Token, TokenKind},
    },
    parse::{
        ast::{
            AssignOp, Block, ConstDecl, ConstValue, Decl, DeclKind, DeferKind, Directive,
            EnumMember, Expr, ProcParam, Program, Stmt, StmtKind, StructField, TypeHint,
            TypeHintKind, VarDecl,
        },
        errors::ParseError,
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
    pub fn new(source: Arc<NamedSource<String>>, mut lexer: Lexer<'s>) -> ParseResult<Self> {
        let current = lexer.next().transpose()?;
        let next = lexer.next().transpose()?;

        Ok(Self {
            source,
            lexer,
            previous: None,
            current,
            next,
        })
    }

    fn expr(&mut self) -> ParseResult<Expr> {
        todo!()
    }

    fn if_stmt(&mut self) -> ParseResult<Stmt> {
        let start = self.bump()?;

        let condition = self.expr()?;
        let then = self.block()?;

        let else_ = if self.check(TokenKind::Else) {
            let start = self.bump()?;
            Some(Box::new(if self.check(TokenKind::Lbrace) {
                let block = self.block()?;
                Stmt {
                    span: start.span + block.span.clone(),
                    kind: StmtKind::Block(block),
                }
            } else {
                self.if_stmt()?
            }))
        } else {
            None
        };
        let end = self.prev()?;

        Ok(Stmt {
            span: start.span + end.span.clone(),
            kind: StmtKind::If {
                condition,
                then,
                else_,
            },
        })
    }

    fn while_stmt(&mut self) -> ParseResult<Stmt> {
        let start = self.bump()?;

        let condition = self.expr()?;
        let block = self.block()?;

        Ok(Stmt {
            span: start.span + block.span.clone(),
            kind: StmtKind::While { condition, block },
        })
    }

    fn for_stmt(&mut self) -> ParseResult<Stmt> {
        let start = self.bump()?;

        let init = Box::new(self.stmt()?);
        self.expect(TokenKind::Semi)?;
        let condition = self.expr()?;
        self.expect(TokenKind::Semi)?;
        let step = Box::new(self.stmt()?);

        let block = self.block()?;

        Ok(Stmt {
            span: start.span + block.span.clone(),
            kind: StmtKind::For {
                init,
                condition,
                step,
                block,
            },
        })
    }

    fn break_stmt(&mut self) -> ParseResult<Stmt> {
        let tok = self.bump()?;
        Ok(Stmt {
            span: tok.span,
            kind: StmtKind::Break,
        })
    }

    fn continue_stmt(&mut self) -> ParseResult<Stmt> {
        let tok = self.bump()?;
        Ok(Stmt {
            span: tok.span,
            kind: StmtKind::Continue,
        })
    }

    fn return_stmt(&mut self) -> ParseResult<Stmt> {
        let start = self.bump()?;
        if self.check(TokenKind::Semi) {
            Ok(Stmt {
                span: start.span,
                kind: StmtKind::Return(None),
            })
        } else {
            let value = self.expr()?;
            Ok(Stmt {
                span: start.span + value.span.clone(),
                kind: StmtKind::Return(Some(value)),
            })
        }
    }

    fn defer_stmt(&mut self) -> ParseResult<Stmt> {
        let start = self.bump()?;
        if self.check(TokenKind::Lbrace) {
            let block = self.block()?;
            Ok(Stmt {
                span: start.span,
                kind: StmtKind::Defer(DeferKind::Block(block)),
            })
        } else {
            let stmt = self.stmt()?;
            Ok(Stmt {
                span: start.span,
                kind: StmtKind::Defer(DeferKind::Single(Box::new(stmt))),
            })
        }
    }

    #[inline(always)]
    fn block_stmt(&mut self) -> ParseResult<Stmt> {
        let block = self.block()?;
        Ok(Stmt {
            span: block.span.clone(),
            kind: StmtKind::Block(block),
        })
    }

    fn decl_stmt(&mut self) -> ParseResult<Stmt> {
        let decl = self.declaration()?;
        Ok(Stmt {
            span: decl.span.clone(),
            kind: StmtKind::Decl(decl),
        })
    }

    /// Catches a declaration or falls through to the expression statement parsing
    fn maybe_decl_stmt(&mut self) -> ParseResult<Stmt> {
        if let Some(next) = &self.next {
            match &next.kind {
                // `:, :=, ::` => declaration
                TokenKind::Colon | TokenKind::Walrus | TokenKind::DoubleColon => self.decl_stmt(),
                // other => expression
                _ => self.expr_stmt(),
            }
        } else {
            self.expr_stmt()
        }
    }

    fn assign_op(&mut self) -> ParseResult<AssignOp> {
        let op = self.bump()?;
        match op.kind {
            TokenKind::Eq => Ok(AssignOp::Default),
            TokenKind::PlusEq => Ok(AssignOp::Add),
            TokenKind::MinusEq => Ok(AssignOp::Sub),
            TokenKind::StarEq => Ok(AssignOp::Mul),
            TokenKind::SlashEq => Ok(AssignOp::Div),
            TokenKind::PercentEq => Ok(AssignOp::Rem),
            TokenKind::AmpEq => Ok(AssignOp::Band),
            TokenKind::BarEq => Ok(AssignOp::Bor),
            TokenKind::CaretEq => Ok(AssignOp::Xor),
            other => Err(ParseError::ExpectedOneOf {
                got: other,
                expected: vec![
                    TokenKind::Eq,
                    TokenKind::PlusEq,
                    TokenKind::MinusEq,
                    TokenKind::StarEq,
                    TokenKind::SlashEq,
                    TokenKind::PercentEq,
                    TokenKind::AmpEq,
                    TokenKind::BarEq,
                    TokenKind::CaretEq,
                ],
                src: self.source.clone(),
                span: op.span.1.into(),
            }),
        }
    }

    fn assign_stmt(&mut self, target: Expr) -> ParseResult<Stmt> {
        let op = self.assign_op()?;
        let value = self.expr()?;

        Ok(Stmt {
            span: target.span.clone() + value.span.clone(),
            kind: StmtKind::Assign { target, op, value },
        })
    }

    #[inline(always)]
    fn expr_stmt(&mut self) -> ParseResult<Stmt> {
        let expr = self.expr()?;

        match self.peek()?.kind {
            TokenKind::Eq
            | TokenKind::PlusEq
            | TokenKind::MinusEq
            | TokenKind::StarEq
            | TokenKind::SlashEq
            | TokenKind::PercentEq
            | TokenKind::AmpEq
            | TokenKind::BarEq
            | TokenKind::CaretEq => self.assign_stmt(expr),
            _ => Ok(Stmt {
                span: expr.span.clone(),
                kind: StmtKind::Expr(expr),
            }),
        }
    }

    fn stmt(&mut self) -> ParseResult<Stmt> {
        match self.peek()?.kind {
            TokenKind::If => self.if_stmt(),
            TokenKind::While => self.while_stmt(),
            TokenKind::For => self.for_stmt(),
            TokenKind::Break => self.break_stmt(),
            TokenKind::Continue => self.continue_stmt(),
            TokenKind::Return => self.return_stmt(),
            TokenKind::Defer => self.defer_stmt(),
            TokenKind::Lbrace => self.block_stmt(),
            TokenKind::Id => self.maybe_decl_stmt(),
            _ => self.expr_stmt(),
        }
    }

    fn block(&mut self) -> ParseResult<Block> {
        let start = self.expect(TokenKind::Lbrace)?;

        let stmts = if self.check(TokenKind::Rbrace) {
            self.bump()?;
            vec![]
        } else {
            let mut stmts = vec![];
            while !self.check(TokenKind::Rbrace) {
                let stmt = self.stmt()?;
                if !stmt.kind.has_closing_brace() {
                    self.expect(TokenKind::Semi)?;
                }
                stmts.push(stmt);
            }
            stmts
        };

        let end = self.expect(TokenKind::Rbrace)?;

        Ok(Block {
            span: start.span + end.span,
            stmts: stmts,
        })
    }

    fn type_hint(&mut self) -> ParseResult<TypeHint> {
        let tok = self.bump()?;
        match tok.kind {
            TokenKind::Id => Ok(TypeHint {
                span: tok.span,
                kind: TypeHintKind::Id(tok.lexeme),
            }),
            TokenKind::Bang => Ok(TypeHint {
                span: tok.span,
                kind: TypeHintKind::Never,
            }),
            TokenKind::Star => {
                let ty = self.type_hint()?;
                Ok(TypeHint {
                    span: tok.span + ty.span.clone(),
                    kind: TypeHintKind::Ptr(Box::new(ty)),
                })
            }
            TokenKind::Bar => {
                let params = self.sep_by(TokenKind::Comma, |p| p.type_hint())?;
                self.expect(TokenKind::Bar);

                let result = if self.check(TokenKind::Arrow) {
                    Some(Box::new(self.type_hint()?))
                } else {
                    None
                };

                let end = self.prev()?;
                Ok(TypeHint {
                    span: tok.span + end.span.clone(),
                    kind: TypeHintKind::Proc { params, result },
                })
            }
            TokenKind::Lparen => {
                let tys = self.sep_by(TokenKind::Comma, |p| p.type_hint())?;
                let end = self.expect(TokenKind::Rparen)?;

                Ok(TypeHint {
                    span: tok.span + end.span,
                    kind: TypeHintKind::Tuple(tys),
                })
            }
            TokenKind::Lbracket => {
                if self.check(TokenKind::Rbracket) {
                    self.bump()?;
                    let ty = self.type_hint()?;
                    Ok(TypeHint {
                        span: tok.span + ty.span.clone(),
                        kind: TypeHintKind::Slice(Box::new(ty)),
                    })
                } else {
                    let amount = self.expect(TokenKind::Number)?;
                    self.expect(TokenKind::Rbracket)?;
                    let ty = self.type_hint()?;
                    Ok(TypeHint {
                        span: tok.span + ty.span.clone(),
                        kind: TypeHintKind::Array {
                            len: amount,
                            ty: Box::new(ty),
                        },
                    })
                }
            }
            other => {
                return Err(ParseError::ExpectedOneOf {
                    got: other,
                    expected: vec![
                        TokenKind::Id,
                        TokenKind::Bang,
                        TokenKind::Star,
                        TokenKind::Bar,
                        TokenKind::Lparen,
                        TokenKind::Lbracket,
                    ],
                    src: self.source.clone(),
                    span: tok.span.1.clone().into(),
                });
            }
        }
    }

    fn struct_value(&mut self) -> ParseResult<ConstValue> {
        self.bump()?;

        self.expect(TokenKind::Lbrace)?;
        let fields = self.sep_by(TokenKind::Semi, |p| {
            let name = p.expect(TokenKind::Id)?;
            p.expect(TokenKind::Colon)?;
            let hint = p.type_hint()?;
            Ok(StructField {
                span: name.span + hint.span.clone(),
                name: name.lexeme,
                hint: hint,
            })
        })?;
        self.expect(TokenKind::Rbrace)?;

        Ok(ConstValue::Struct { fields })
    }

    fn enum_value(&mut self) -> ParseResult<ConstValue> {
        self.bump()?;

        self.expect(TokenKind::Lbrace)?;
        let members = self.sep_by(TokenKind::Semi, |p| {
            let tok = p.expect(TokenKind::Id)?;
            let value = if p.check(TokenKind::DoubleColon) {
                p.bump()?;
                Some(Box::new(p.expr()?))
            } else {
                None
            };

            Ok(EnumMember {
                span: tok.span,
                name: tok.lexeme,
                value,
            })
        })?;
        self.expect(TokenKind::Rbrace)?;

        Ok(ConstValue::Enum { members })
    }

    fn proc_value(&mut self) -> ParseResult<ConstValue> {
        self.bump()?;
        let params = self.sep_by(TokenKind::Comma, |p| {
            let name = p.expect(TokenKind::Id)?;
            p.expect(TokenKind::Colon)?;
            let hint = p.type_hint()?;

            Ok(ProcParam {
                span: name.span + hint.span.clone(),
                name: name.lexeme,
                hint,
            })
        })?;
        self.expect(TokenKind::Bar)?;

        let result = if self.check(TokenKind::Arrow) {
            self.bump()?;
            Some(self.type_hint()?)
        } else {
            None
        };

        let block = self.block()?;

        Ok(ConstValue::Proc {
            params,
            result,
            block,
        })
    }

    fn extern_proc_value(&mut self) -> ParseResult<ConstValue> {
        let name = self.expect(TokenKind::String)?.lexeme;

        self.bump()?;
        let params = self.sep_by(TokenKind::Comma, |p| {
            let name = p.expect(TokenKind::Id)?;
            p.expect(TokenKind::Colon)?;
            let hint = p.type_hint()?;

            Ok(ProcParam {
                span: name.span + hint.span.clone(),
                name: name.lexeme,
                hint,
            })
        })?;
        self.expect(TokenKind::Bar)?;

        let result = if self.check(TokenKind::Arrow) {
            self.bump()?;
            Some(self.type_hint()?)
        } else {
            None
        };

        Ok(ConstValue::ExternProc {
            name,
            params,
            result,
        })
    }

    #[inline(always)]
    fn expr_value(&mut self) -> ParseResult<ConstValue> {
        let expr = self.expr()?;
        Ok(ConstValue::Value(expr))
    }

    fn constant_value(&mut self) -> ParseResult<ConstValue> {
        match self.peek()?.kind {
            TokenKind::Struct => self.struct_value(),
            TokenKind::Enum => self.enum_value(),
            TokenKind::Bar => self.proc_value(),
            TokenKind::Extern => self.extern_proc_value(),
            other => self.expr_value(),
        }
    }

    fn declaration(&mut self) -> ParseResult<Decl> {
        let name = self.bump()?;

        let tok = self.bump()?;
        let (hint, is_const) = match tok.kind {
            TokenKind::DoubleColon => (None, true),
            TokenKind::Walrus => (None, false),
            TokenKind::Colon => {
                let hint = self.type_hint()?;
                let is_const = if self.check(TokenKind::Colon) {
                    self.bump();
                    true
                } else {
                    self.expect(TokenKind::Eq);
                    false
                };
                (Some(hint), is_const)
            }
            other => {
                return Err(ParseError::ExpectedOneOf {
                    got: other,
                    expected: vec![TokenKind::DoubleColon, TokenKind::Colon],
                    src: self.source.clone(),
                    span: tok.span.1.clone().into(),
                });
            }
        };

        let kind = if is_const {
            let value = self.constant_value()?;
            DeclKind::Const(ConstDecl {
                name: name.lexeme,
                hint,
                value,
            })
        } else {
            let value = self.expr()?;
            DeclKind::Var(VarDecl {
                name: name.lexeme,
                hint,
                value,
            })
        };

        let end = self.prev()?;

        Ok(Decl {
            span: name.span + end.span.clone(),
            kind,
        })
    }

    fn directive(&mut self) -> ParseResult<Directive> {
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

    fn program(&mut self) -> ParseResult<Program> {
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

    fn sep_by<T>(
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

    /// Returns whether current token kind is specified one.
    /// Returns `false` if current token is `None`.
    fn check(&self, tk: TokenKind) -> bool {
        match &self.current {
            Some(it) => it.kind == tk,
            None => false,
        }
    }

    /// Returns current token.
    /// Bails if current token is `None`.
    fn peek(&self) -> ParseResult<&Token> {
        match &self.current {
            Some(tk) => Ok(tk),
            None => Err(ParseError::UnexpectedEof {
                src: self.source.clone(),
            }),
        }
    }

    /// Returns previous token.
    /// Bails if previous token is `None`.
    fn prev(&self) -> ParseResult<&Token> {
        match &self.previous {
            Some(tk) => Ok(tk),
            None => Err(ParseError::UnexpectedEof {
                src: self.source.clone(),
            }),
        }
    }

    /// Compares current token kind with expected one
    /// Bails if current token is `None` and on token kinds missmatch.
    fn expect(&mut self, tk: TokenKind) -> ParseResult<Token> {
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
    fn bump(&mut self) -> ParseResult<Token> {
        self.previous = self.current.take();
        self.current = self.next.take();
        self.next = self.lexer.next().transpose()?;
        Ok(self.previous.clone().unwrap())
    }
}
