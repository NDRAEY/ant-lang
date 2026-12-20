pub mod errors;

use std::sync::Arc;

use crate::{
    ctxt::{CompileCtxt, source_map::FileId},
    lex::span::Span,
    repr::errors::{Marker, ReprError},
    tycheck::{
        tir::{ConstDecl, ConstValue, Decl, DeclKind, Program},
        ty::{Comptime, StructId, Type, TypeId, TypeTable},
    },
    util::NoHashMap,
};
use miette::NamedSource;
use nohash_hasher::BuildNoHashHasher;

pub type ReprResult<T> = Result<T, ReprError>;

#[derive(Clone, Copy)]
enum State {
    InProgress,
    Known,
}

pub struct ReprChecker<'a> {
    ctxt: &'a CompileCtxt,
    types: &'a TypeTable,
    structs: NoHashMap<StructId, State>,
    stack: Vec<StructId>,
}

impl<'a> ReprChecker<'a> {
    pub fn new(ctxt: &'a CompileCtxt, types: &'a TypeTable) -> Self {
        Self {
            ctxt,
            types,
            structs: NoHashMap::with_capacity_and_hasher(
                types.structs_amount(),
                BuildNoHashHasher::new(),
            ),
            stack: Vec::new(),
        }
    }

    fn named_source(&self, file: FileId) -> Arc<NamedSource<String>> {
        self.ctxt.source_map.get(file).clone()
    }

    fn stack_to_markers(&self) -> Vec<Marker> {
        self.stack
            .windows(2)
            .map(|s| {
                let from = self.types.get_struct(s[0]);
                let to = self.types.get_struct(s[1]);

                Marker::Ref {
                    from: from.name.clone(),
                    to: to.name.clone(),
                    src: self.named_source(from.span.file),
                    span: from.span.span,
                }
            })
            .collect()
    }

    fn check_struct_repr(&mut self, span: Span, id: StructId) -> ReprResult<()> {
        if let Some(state) = self.structs.get(&id) {
            match state {
                State::InProgress => {
                    self.stack.push(id);
                    return Err(ReprError::InfiniteSize {
                        name: self.types.get_struct(id).name.clone(),
                        markers: self.stack_to_markers(),
                    });
                }
                State::Known => return Ok(()),
            }
        }

        self.stack.push(id);
        self.structs.insert(id, State::InProgress);

        let struct_ = self.types.get_struct(id);
        for field in &struct_.fields {
            self.check_type_repr(span, field.ty)?;
        }

        self.stack.pop();
        self.structs.insert(id, State::Known);

        Ok(())
    }

    fn check_type_repr(&mut self, span: Span, ty: TypeId) -> ReprResult<()> {
        match self.types.get_type(ty) {
            Type::Tuple(types) => {
                for ty in types {
                    self.check_type_repr(span, *ty)?;
                }

                Ok(())
            }
            Type::Array { ty, .. } => self.check_type_repr(span, *ty),
            Type::Struct(id) => self.check_struct_repr(span, *id),
            Type::Comptime(ct) => match ct {
                Comptime::Struct(id) => self.check_struct_repr(span, *id),
                _ => Ok(()),
            },
            _ => Ok(()),
        }
    }

    fn check_const_decl(&mut self, span: Span, decl: &ConstDecl) -> ReprResult<()> {
        match decl.value {
            ConstValue::Struct { .. } => self.check_type_repr(span, decl.ty),
            _ => Ok(()),
        }
    }

    fn check_decl(&mut self, decl: &Decl) -> ReprResult<()> {
        match &decl.kind {
            DeclKind::Const(const_decl) => self.check_const_decl(decl.span, const_decl),
            DeclKind::Var(_) => Ok(()),
        }
    }

    pub fn check(&mut self, program: &Program) -> ReprResult<()> {
        for decl in &program.declarations {
            self.check_decl(decl)?;
        }

        Ok(())
    }
}
