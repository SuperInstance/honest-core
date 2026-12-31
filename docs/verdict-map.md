# Verdict map — fleet-evidence ↔ honest-core (J3)

*Proposed by the SuperInstance fleet integration lane, 2026-12-30. Sources:
`parallel-lineage-convergence.md` §1 (honest-core row), §2.2, §4.5, J3;
`next-builds-recommendation.md` §3 F3; `guard-order-lemma-proof.md`
(machine-checked core, Lean 4.34.1). The mapping ships in
`src/evidence.rs::verdict_from_monitor` / `evidence_verdict` with tests in
`tests/fleet_evidence_bridge.rs`.*

## The map

| fleet-evidence state | honest-core `Verdict` | code | rationale |
|---|---|---|---|
| `Monitor::verdict() == fleet_evidence::Verdict::Reject { at }` | `Accept` | `ACCEPT` | Ville threshold `1/alpha` crossed at look `at`; peek-safe by Theorem 2 |
| `Monitor::verdict() == Continue` | `Inconclusive` | `INCONCLUSIVE` | the procedure looked, the bound was not reached — never reported as acceptance (`verdict.rs` doctrine) |
| `e.rejects(alpha) == false` | `Refuse { why: Evidence, cert: Some(evidence cert) }` | `REFUSE-EVIDENCE` | the closed vocabulary's evidence refusal, finally with its producer: the refusal carries the exact-rational bound that shows the shortfall |
| input absent / tape unreadable | `CouldNotLook` | `COULD-NOT-LOOK` | fleet doctrine: absent signal is not consent |
| bound not exactly statable (`f64` magnitude/subnormal out of `i64`/`u64` rational range) | `CouldNotLook` | `COULD-NOT-LOOK` | honest-core refuses rather than approximates a certificate bound |

The e-value itself publishes as `Cert { kind: "evidence", unit: "evalue", bound: exact rational }`
— the slot `cert.rs` docs reserve ("an evidence level") and the README
attributes to `e-fixed` (log2 wealth). Both live in one crate family.

## Tape binding

An `EvidenceCert` implements the family `Row` (tag `HEVC1`), so it rides
`honest_core::Chain` exactly like `CertRow`. The fleet side records the
same decisions on a **fleet-evidence canonical tape** (published crate
`fleet-evidence 0.1.1`, MIT, byte-compatible with `tape.py`/`verify_tape.py`
— `GENESIS_HASH` 64 zeros). A tape digest quoted in an anchor row cross-
links the two chains without merging formats (convergence §4.2: cross-
verify, don't unify).

## Claim boundaries (non-negotiable)

Licensed by `guard-order-lemma-proof.md` (constants verbatim):

1. **Guarded validity** — `max(c, Q(Ĝ(E)))` with `Ĝ(x) ≤ (1−ε)x + ε`,
   `c ≤ ε`, any `Q ≤ id`: an e-value (Theorem 1, machine-checked;
   axioms `[propext, Classical.choice, Quot.sound]`, no `sorryAx`).
2. **Down-NVFP4 transport** — the E2M1 floor `q↓_s` satisfies `Q ≤ id`;
   monotonicity not needed (Corollary C1). `s_global = 2^k` required.
3. **Anytime/Ville** — sequential guarded streams are e-processes;
   `P(∃t: Π H_i ≥ 1/α) ≤ α` (Theorem 2, paper-grade).

**Never claim**: nearest-even (RNE) transport validity — falsified at
`q_rne(7/4) = 2`, giving `E[q_rne(E)] = 8/7 > 1` on `E ∈ {0, 7/4}` (§4.8);
up-rounding validity — Proposition 2 turns any upward step past 1 into an
explicit counterexample null; naive order `max(ε, q↓(E))`; log-domain
clamp. These live in code as `FORBIDDEN_CLAIMS` +
`RoundingPolicy::validity_supported()` with a test that pins them
(`tests/evidence.rs::claim_boundary_excludes_rne_and_up`).

## Sibling-crate note (convergence §4.5)

`SuperInstance/anytime-valid 0.1.1` (sibling mass wave, MIT) also ships
Rust e-values (`EValue(pub f64)`, Bernoulli betting, Hoeffding CS). It is
**not** this bridge's producer: no log-space storage, no bet-cap guard,
canonical tape, `HEVC1` rows, or reports. This PR retires the account-wide
"only Rust e-values" phrasing in favor of "only *witnessed* Rust e-values
with canonical tapes"; fleet-evidence remains the honest-core evidence
producer. The `0.1375` figure is the sampled-regime max of the proved
identity `L(x)/(x−1)` (lemma report §4 honesty flag), never a bound.
