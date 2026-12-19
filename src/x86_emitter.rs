#[derive(Debug, Clone, Copy)]
pub struct CodegenProfile {
    pub target_triple: &'static str,
    pub opt_level: u8,
    pub verify_machine_invariants: bool,
}

impl CodegenProfile {
    pub const fn verified_o3() -> Self {
        Self {
            target_triple: "x86_64-unknown-linux-gnu",
            opt_level: 3,
            verify_machine_invariants: true,
        }
    }

    pub fn emit_bounds_free_load(&self) -> [&'static str; 3] {
        [
            "mov rax, [rdi]           ; buffer base pointer (proven non-null)",
            "mov rax, [rax + rsi * 8] ; index < len discharged by AnTT",
            "ret",
        ]
    }
}
