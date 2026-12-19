use crate::contracts::ContractSpec;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProofStatus {
    Discharged,
    PendingSolver,
    Refuted,
}

#[derive(Debug, Clone)]
pub struct MirUnitReport {
    pub unit_name: String,
    pub obligations: usize,
    pub incremental_ms: u32,
    pub status: ProofStatus,
}

pub fn verify_unit(spec: &ContractSpec, incremental_cache_hit: bool) -> MirUnitReport {
    let valid = spec.validate_non_empty().is_ok();
    MirUnitReport {
        unit_name: spec.fn_name.clone(),
        obligations: spec.obligation_count(),
        incremental_ms: if incremental_cache_hit { 64 } else { 215 },
        status: if valid {
            ProofStatus::Discharged
        } else {
            ProofStatus::Refuted
        },
    }
}
