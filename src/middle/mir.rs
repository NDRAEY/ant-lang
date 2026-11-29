use thin_vec::ThinVec;

use crate::{
    lex::{span::Span, token::Token},
    parse::ast::{BinOp, UnOp},
    tycheck::tir::IntrinsicField,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BlockId(u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct InstId(u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LocalId(u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct StructId(u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EnumId(u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FuncId(u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ExternalFuncId(u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TypeId(u32);

#[derive(Debug, Clone, Copy, Eq, Hash)]
pub enum Type {
    S8,
    S16,
    S32,
    S64,
    U8,
    U16,
    U32,
    U64,
    F32,
    F64,
    Void,
    Never,
    Ptr(TypeId),
    Array { ty: TypeId, len: usize },
    Slice(TypeId),
    Struct(StructId),
    Func(FuncId),
    Enum(EnumId),
    INVALID,
}

impl PartialEq for Type {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Ptr(l0), Self::Ptr(r0)) => l0 == r0,
            (
                Self::Array {
                    ty: l_ty,
                    len: l_len,
                },
                Self::Array {
                    ty: r_ty,
                    len: r_len,
                },
            ) => l_ty == r_ty && l_len == r_len,
            (Self::Slice(l0), Self::Slice(r0)) => l0 == r0,
            (Self::Struct(l0), Self::Struct(r0)) => l0 == r0,
            (Self::Func(l0), Self::Func(r0)) => l0 == r0,
            (Self::Enum(l0), Self::Enum(r0)) => l0 == r0,
            (Self::Never, _) | (_, Self::Never) => true,
            _ => core::mem::discriminant(self) == core::mem::discriminant(other),
        }
    }
}

impl Type {
    pub fn is_int(&self) -> bool {
        matches!(
            self,
            Type::S8
                | Type::S16
                | Type::S32
                | Type::S64
                | Type::U8
                | Type::U16
                | Type::U32
                | Type::U64
        )
    }

    pub fn is_float(&self) -> bool {
        matches!(self, Type::F32 | Type::F64)
    }

    pub fn is_num(&self) -> bool {
        matches!(
            self,
            Type::S8
                | Type::S16
                | Type::S32
                | Type::S64
                | Type::U8
                | Type::U16
                | Type::U32
                | Type::U64
                | Type::F32
                | Type::F64
        )
    }

    pub fn is_bool(&self) -> bool {
        matches!(self, Type::U8)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum JumpCondition {
    IfZero,
    IfOne,
    Nop,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Terminator {
    Return,
    Jump(BlockId, JumpCondition),
}

#[derive(Debug, Clone)]
pub enum InstKind {
    Int {
        store_to: LocalId,
        value: Token,
    },
    Float {
        store_to: LocalId,
        value: Token,
    },
    String {
        store_to: LocalId,
        value: Token,
    },
    Char {
        store_to: LocalId,
        value: Token,
    },
    Nil {
        store_to: LocalId,
    },
    Array {
        store_to: LocalId,
        elements: ThinVec<LocalId>,
    },
    Bin {
        store_to: LocalId,
        op: BinOp,
        lhs: LocalId,
        rhs: LocalId,
    },
    Un {
        store_to: LocalId,
        op: UnOp,
        value: LocalId,
    },
    Struct {
        store_to: LocalId,
        struct_id: StructId,
        args: Vec<LocalId>,
    },
    EnumMember {
        store_to: LocalId,
        enum_id: EnumId,
    },
    Cast {
        store_to: LocalId,
        what: LocalId,
        to: LocalId,
    },
    Field {
        store_to: LocalId,
        value: LocalId,
        field: usize,
    },
    IntrinsicField {
        store_to: LocalId,
        value: LocalId,
        field: IntrinsicField,
    },
    Index {
        store_to: LocalId,
        value: LocalId,
        index: LocalId,
    },
    Call {
        store_to: LocalId,
        func: FuncId,
        args: Vec<LocalId>,
    },
    CallExternal {
        store_to: LocalId,
        func: ExternalFuncId,
        args: Vec<LocalId>,
    },
    Assign {
        target: LocalId,
        value: LocalId,
    },
    SizeOf(StructId),
    Terminator(Terminator),
}

pub struct Inst {
    pub kind: InstKind,
    pub ty: TypeId,
}

#[derive(Debug, Clone)]
pub struct Block {
    pub predecessors: Vec<BlockId>,
    pub successors: Vec<BlockId>,
    pub instructions: Vec<InstId>,
}

pub struct Func {
    pub span: Span,
    pub name: String,
    pub params: Vec<TypeId>,
    pub result: TypeId,
    pub locals: Vec<TypeId>,
    pub instructions: Vec<Inst>,
    pub enter_block: BlockId,
}

impl Func {
    pub fn add_local(&mut self, ty: TypeId) -> LocalId {
        self.locals.push(ty);
        LocalId(self.locals.len() as u32 - 1)
    }

    pub fn get_local(&self, id: LocalId) -> TypeId {
        self.locals[id.0 as usize]
    }

    pub fn add_inst(&mut self, inst: Inst) -> InstId {
        self.instructions.push(inst);
        InstId(self.instructions.len() as u32 - 1)
    }

    pub fn get_inst(&self, id: InstId) -> &Inst {
        &self.instructions[id.0 as usize]
    }
}

pub struct ExternalFunc {
    pub span: Span,
    pub name: String,
    pub params: Vec<TypeId>,
    pub result: TypeId,
    pub external_name: String,
}

pub struct StructField {
    pub span: Span,
    pub name: String,
    pub ty: TypeId,
}

pub struct Struct {
    pub span: Span,
    pub name: String,
    pub fields: Vec<StructField>,
}

pub struct EnumMember {
    pub span: Span,
    pub name: String,
    pub value: usize,
}

pub struct Enum {
    pub span: Span,
    pub name: String,
    pub repr: TypeId,
    pub members: Vec<EnumMember>,
}

pub struct Program {
    pub functions: Vec<Func>,
    pub external_functions: Vec<ExternalFunc>,
    pub structs: Vec<Struct>,
    pub enums: Vec<Enum>,
    pub types: Vec<Type>,
}

impl Program {
    pub fn intern_function(&mut self, func: Func) -> FuncId {
        self.functions.push(func);
        FuncId(self.functions.len() as u32 - 1)
    }

    pub fn get_function(&self, id: FuncId) -> &Func {
        &self.functions[id.0 as usize]
    }

    pub fn intern_external_function(&mut self, func: ExternalFunc) -> ExternalFuncId {
        self.external_functions.push(func);
        ExternalFuncId(self.external_functions.len() as u32 - 1)
    }

    pub fn get_external_function(&self, id: ExternalFuncId) -> &ExternalFunc {
        &self.external_functions[id.0 as usize]
    }

    pub fn intern_struct(&mut self, struct_: Struct) -> StructId {
        self.structs.push(struct_);
        StructId(self.structs.len() as u32 - 1)
    }

    pub fn get_struct(&self, id: StructId) -> &Struct {
        &self.structs[id.0 as usize]
    }

    pub fn intern_enum(&mut self, enum_: Enum) -> EnumId {
        self.enums.push(enum_);
        EnumId(self.enums.len() as u32 - 1)
    }

    pub fn get_enum(&self, id: EnumId) -> &Enum {
        &self.enums[id.0 as usize]
    }

    pub fn intern_type(&mut self, ty: Type) -> TypeId {
        self.types.push(ty);
        TypeId(self.types.len() as u32 - 1)
    }

    pub fn get_type(&self, id: TypeId) -> &Type {
        &self.types[id.0 as usize]
    }
}
