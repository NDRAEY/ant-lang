use std::path::PathBuf;

#[derive(Debug, Clone, Copy)]
pub enum EmitKind {
    Asm,
    Obj,
    IR,
}

#[derive(Debug, Clone)]
pub struct Emit {
    pub kind: EmitKind,
    pub output_path: Option<PathBuf>,
}
