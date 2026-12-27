use crate::codegen::llvm::CodeGenerator;

#[derive(Debug, Clone)]
pub enum Target {
    X86_64,
    Aarch64,
    Unknown(String),
}

impl<'llvm, 'a> CodeGenerator<'llvm, 'a> {
    pub fn on_x86_64(&self) -> bool {
        self.target_triple.to_string().contains("x86_64")
    }

    pub fn on_aarch64(&self) -> bool {
        self.target_triple.to_string().contains("aarch64")
    }

    pub fn target(&self) -> Target {
        if self.on_x86_64() {
            Target::X86_64
        } else if self.on_aarch64() {
            Target::Aarch64
        } else {
            Target::Unknown(self.target_triple.to_string())
        }
    }
}
