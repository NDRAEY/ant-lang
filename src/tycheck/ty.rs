use crate::resolve::symbol::SymbolId;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypeId(u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StructId(u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnumId(u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MetaId(u32);

#[derive(Debug, Clone, Eq)]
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
    Bool,
    Void,
    Never,
    Ptr(TypeId),
    Proc { params: Vec<TypeId>, result: TypeId },
    Tuple(Vec<TypeId>),
    Slice(TypeId),
    Array { ty: TypeId, len: usize },
    Struct(StructId),
    Enum(EnumId),
    Meta(MetaId),
}

impl PartialEq for Type {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (_, Self::Never) => true,
            (Self::Never, _) => true,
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
            (
                Self::Proc {
                    params: l_params,
                    result: l_result,
                },
                Self::Proc {
                    params: r_params,
                    result: r_result,
                },
            ) => l_params == r_params && l_result == r_result,
            (Self::Ptr(l0), Self::Ptr(r0)) => l0 == r0,
            (Self::Slice(l0), Self::Slice(r0)) => l0 == r0,
            (Self::Tuple(l0), Self::Tuple(r0)) => l0 == r0,
            (Self::Struct(l0), Self::Struct(r0)) => l0 == r0,
            (Self::Enum(l0), Self::Enum(r0)) => l0 == r0,
            (Self::Meta(l0), Self::Meta(r0)) => l0 == r0,
            _ => core::mem::discriminant(self) == core::mem::discriminant(other),
        }
    }
}

impl Type {
    pub fn to_string(&self, tt: &TypeTable) -> String {
        match self {
            Type::S8 => "s8".to_owned(),
            Type::S16 => "s16".to_owned(),
            Type::S32 => "s32".to_owned(),
            Type::S64 => "s64".to_owned(),
            Type::U8 => "u8".to_owned(),
            Type::U16 => "u16".to_owned(),
            Type::U32 => "u32".to_owned(),
            Type::U64 => "u64".to_owned(),
            Type::F32 => "f32".to_owned(),
            Type::F64 => "f64".to_owned(),
            Type::Bool => "bool".to_owned(),
            Type::Void => "void".to_owned(),
            Type::Never => "!".to_owned(),
            Type::Array { ty, len } => format!("[{}]{}", len, tt.get_type(*ty).to_string(tt)),
            Type::Proc { params, result } => {
                format!(
                    "|{}| {}",
                    params
                        .iter()
                        .map(|ty| tt.get_type(*ty).to_string(tt))
                        .collect::<Vec<_>>()
                        .join(","),
                    tt.get_type(*result).to_string(tt)
                )
            }
            Type::Ptr(ty) => format!("*{}", tt.get_type(*ty).to_string(tt)),
            Type::Slice(ty) => format!("[]{}", tt.get_type(*ty).to_string(tt)),
            Type::Tuple(tys) => format!(
                "({})",
                tys.iter()
                    .map(|ty| tt.get_type(*ty).to_string(tt))
                    .collect::<Vec<_>>()
                    .join(",")
            ),
            Type::Struct(id) => tt.get_struct(*id).name.clone(),
            Type::Enum(id) => tt.get_enum(*id).name.clone(),
            Type::Meta(id) => match tt.get_meta(*id) {
                Meta::Struct(id) => format!("@{}", tt.get_struct(*id).name),
                Meta::Enum(id) => format!("@{}", tt.get_enum(*id).name),
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructField {
    pub name: String,
    pub ty: TypeId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
    pub name: String,
    pub fields: Vec<StructField>,
}

impl Struct {
    pub fn field(&self, name: &str) -> Option<&StructField> {
        self.fields.iter().find(|f| f.name == name)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Enum {
    pub name: String,
    pub members: Vec<SymbolId>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Meta {
    Struct(StructId),
    Enum(EnumId),
}

pub struct TypeTable {
    types: Vec<Type>,
    structs: Vec<Struct>,
    enums: Vec<Enum>,
    metas: Vec<Meta>,
}

impl TypeTable {
    pub fn new() -> Self {
        Self {
            types: vec![],
            structs: vec![],
            enums: vec![],
            metas: vec![],
        }
    }

    pub fn intern_type(&mut self, ty: Type) -> TypeId {
        if let Some(i) = self.types.iter().position(|t| *t == ty) {
            TypeId(i as u32)
        } else {
            self.types.push(ty);
            TypeId(self.types.len() as u32 - 1)
        }
    }

    pub fn get_type(&self, id: TypeId) -> &Type {
        &self.types[id.0 as usize]
    }

    pub fn intern_struct(&mut self, s: Struct) -> StructId {
        self.structs.push(s);
        StructId(self.structs.len() as u32 - 1)
    }

    pub fn get_struct(&self, id: StructId) -> &Struct {
        &self.structs[id.0 as usize]
    }

    pub fn intern_enum(&mut self, e: Enum) -> EnumId {
        self.enums.push(e);
        EnumId(self.enums.len() as u32 - 1)
    }

    pub fn get_enum(&self, id: EnumId) -> &Enum {
        &self.enums[id.0 as usize]
    }

    pub fn intern_meta(&mut self, m: Meta) -> MetaId {
        self.metas.push(m);
        MetaId(self.metas.len() as u32 - 1)
    }

    pub fn get_meta(&self, id: MetaId) -> &Meta {
        &self.metas[id.0 as usize]
    }
}
