mod contracts;
mod mir_verifier;
mod x86_emitter;

use contracts::ContractSpec;
use mir_verifier::verify_unit;
use x86_emitter::CodegenProfile;

fn main() {
    let spec = ContractSpec::vec_at_default();
    let report = verify_unit(&spec, true);
    let profile = CodegenProfile::verified_o3();

    println!(
        "rattle-driver | unit={} | obligations={} | status={:?} | rebuild={}ms",
        report.unit_name, report.obligations, report.status, report.incremental_ms
    );
    println!(
        "codegen | target={} | O{} | x86_model_checked={}",
        profile.target_triple, profile.opt_level, profile.verify_machine_invariants
    );
    for inst in profile.emit_bounds_free_load() {
        println!("  {}", inst);
    }
}
