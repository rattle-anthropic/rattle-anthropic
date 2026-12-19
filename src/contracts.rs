#[derive(Debug, Clone)]
pub struct ContractSpec {
    pub fn_name: String,
    pub total: bool,
    pub requires: Vec<String>,
    pub ensures: Vec<String>,
}

impl ContractSpec {
    pub fn vec_at_default() -> Self {
        Self {
            fn_name: "Vec::at".to_string(),
            total: true,
            requires: vec!["index < length self.now".to_string()],
            ensures: vec!["specs.IsAt self.now index result.now".to_string()],
        }
    }

    pub fn obligation_count(&self) -> usize {
        self.requires.len() + self.ensures.len() + usize::from(self.total)
    }

    pub fn validate_non_empty(&self) -> Result<(), &'static str> {
        if self.fn_name.trim().is_empty() {
            return Err("contract function name must not be empty");
        }
        if self.requires.is_empty() && self.ensures.is_empty() {
            return Err("verified function must declare at least one requires or ensures clause");
        }
        Ok(())
    }
}
