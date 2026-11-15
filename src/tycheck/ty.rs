#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypeId(u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StructId(u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnumId(u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MetaId(u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
    Array { ty: TypeId, size: usize },
    Slice(TypeId),
    Tuple(TypeId),
    Struct(StructId),
    Enum(EnumId),
    Meta(MetaId),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructField {
    name: String,
    ty: TypeId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
    fields: Vec<StructField>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Enum {
    members: Vec<String>,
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
        self.types.push(ty);
        TypeId(self.types.len() as u32 - 1)
    }

    pub fn get_type(&mut self, id: TypeId) -> Type {
        self.types[id.0 as usize]
    }

    pub fn intern_struct(&mut self, s: Struct) -> StructId {
        self.structs.push(s);
        StructId(self.structs.len() as u32 - 1)
    }

    pub fn get_struct(&mut self, id: StructId) -> &Struct {
        &self.structs[id.0 as usize]
    }

    pub fn intern_enum(&mut self, e: Enum) -> EnumId {
        self.enums.push(e);
        EnumId(self.enums.len() as u32 - 1)
    }

    pub fn get_enum(&mut self, id: EnumId) -> &Enum {
        &self.enums[id.0 as usize]
    }

    pub fn intern_meta(&mut self, m: Meta) -> MetaId {
        self.metas.push(m);
        MetaId(self.metas.len() as u32 - 1)
    }

    pub fn get_meta(&mut self, id: MetaId) -> &Meta {
        &self.metas[id.0 as usize]
    }
}
