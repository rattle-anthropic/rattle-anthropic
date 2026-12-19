# rattle

Dependently-typed verified systems programming toolkit modeled on **Anthropic Rattle** (`anthropics/rattle`): Rust-like ownership syntax paired with `requires` / `ensures` formal contracts in **AnTT** (Anthropic Type Theory), MIR proof obligation checking, Lean + AnTT x86-64 machine semantics (`x86-model/`), and fast incremental compilation (`<100ms` rebuilds).

<p align="center">
<img width="596" height="335" alt="image" src="https://github.com/user-attachments/assets/d2fd8018-93d7-441b-a0cf-cf15e3adee32" />

<img width="330" height="153" alt="image" src="https://github.com/user-attachments/assets/005085f4-4bae-4328-96db-10a068beae1a" />

## Formal AnTT Contracts and Verified MIR Checking
- **Contract specification parser**: checks `#[total]` annotations, `requires` preconditions, and `ensures` postconditions before unsafe boundary lowering inside [`contracts.rs`](files/src/contracts.rs).
- **MIR obligation tracker**: models SSA block verification states and discharges array-bounds proof terms via [`mir_verifier.rs`](files/src/mir_verifier.rs).

<p align="center">
<img width="1200" height="630" alt="image" src="https://github.com/user-attachments/assets/6dfba99f-784e-4446-a4d2-fe98e7a6e66b" />


## Verified x86-64 O3 Codegen and Incremental Compilation
1. Emits register-allocated x86-64 machine sequences against formal instruction invariants in [`x86_emitter.rs`](files/src/x86_emitter.rs).
2. Run the compiler pipeline summary through `cargo run -- --target x86_64-unknown-linux-gnu --opt-level 3`.

<img width="247" height="85" alt="image" src="https://github.com/user-attachments/assets/c2e2ef0a-2f87-42d8-8576-52b507f7c9fd" />
