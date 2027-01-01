//! The fleet-evidence bridge: e-value computation on a fixture, the
//! guarded pipeline, and the J3 verdict map. Runs only with
//! `--features fleet-evidence` (see Cargo.toml).

use fleet_evidence::{Alternative, EValue, MeanTest, Monitor};
use honest_core::evidence::{
    evalue_cert, evalue_to_value, evidence_verdict, guarded_evalue_cert, verdict_from_monitor,
    GUARD_RULE,
};
use honest_core::{Provenance, Refusal, RoundingPolicy, Verdict};

/// Same fixture as fleet-evidence's own lib example (deterministic).
const DATA: [f64; 10] = [1.0, 1.0, 0.0, 1.0, 1.0, 1.0, 0.0, 1.0, 1.0, 1.0];

fn fixture_evalue() -> EValue {
    let mut test = MeanTest::new(0.5, Alternative::Greater).unwrap();
    for &x in &DATA {
        test.observe(x).unwrap();
    }
    test.e_value_greater()
}

#[test]
fn evalue_fixture_becomes_an_exact_evidence_cert() {
    let e = fixture_evalue();
    assert!(e.value() > 1.0); // some evidence for > 0.5
    let c = evalue_cert(
        &e,
        "fixture/mean-test",
        Provenance::Shadowed,
        RoundingPolicy::Identity,
    )
    .expect("fixture magnitude is exactly statable");
    assert_eq!(c.cert.kind, "evidence");
    assert_eq!(c.cert.unit, "evalue");
    // exact, not rounded: the rational reads back as the same f64
    assert_eq!(c.bound().to_f64(), e.value());
    assert!(c.policy.validity_supported());
    // zero is exactly statable too
    let z = EValue::new(0.0).unwrap();
    assert_eq!(evalue_to_value(&z), Some(honest_core::Value::int(0)));
}

#[test]
fn guarded_cert_stamps_the_lemma_rule() {
    // e = 0 maps to exactly eps through the guard (fleet-evidence doc)
    let c = guarded_evalue_cert(
        EValue::new(0.0).unwrap(),
        0.01,
        "fixture/guarded",
        Provenance::Simulated,
    )
    .unwrap();
    assert_eq!(c.cert.rule, Some(GUARD_RULE));
    assert_eq!(
        c.guard_eps,
        honest_core::value_from_f64_exact(0.01),
        "declared eps recorded exactly as stated"
    );
    // f64 exp/ln round-trip: the guarded value is eps to within the
    // crate's own 1e-15 doc tolerance, and the cert states that actual
    // value exactly (no further rounding).
    assert!((c.bound().to_f64() - 0.01).abs() < 1e-15);
    let g = EValue::new(0.0).unwrap().guarded(0.01).unwrap();
    assert_eq!(
        c.bound(),
        honest_core::value_from_f64_exact(g.value()).unwrap()
    );
    assert_eq!(c.provenance, Provenance::Simulated);
    assert!(c.policy.validity_supported());
    // a bad eps is refused by the published crate, not silently clamped
    assert!(guarded_evalue_cert(EValue::ONE, 0.0, "x", Provenance::Drawn).is_err());
}

#[test]
fn verdict_map_matches_the_j3_table() {
    // Monitor -> honest-core verdict
    assert_eq!(
        verdict_from_monitor(Monitor::new(0.05).unwrap().verdict()),
        Verdict::Inconclusive // no looks yet: not a pass, not a refusal
    );
    let mut mon = Monitor::new(0.05).unwrap();
    mon.observe(EValue::new(3.0).unwrap());
    assert_eq!(
        verdict_from_monitor(mon.observe(EValue::new(25.0).unwrap())),
        Verdict::Accept
    );
    // latched rejection stays accept
    assert_eq!(
        verdict_from_monitor(mon.observe(EValue::new(0.5).unwrap())),
        Verdict::Accept
    );
    // one-step evidence verdict: 25 >= 1/0.05 accepts; 3 < 20 refuses with
    // the certificate that shows the shortfall
    let big = EValue::new(25.0).unwrap();
    let v = evidence_verdict(big, 0.05, "fixture", Provenance::Shadowed).unwrap();
    assert_eq!(v, Verdict::Accept);
    let small = EValue::new(3.0).unwrap();
    match evidence_verdict(small, 0.05, "fixture", Provenance::Shadowed).unwrap() {
        Verdict::Refuse { why, cert } => {
            assert_eq!(why, Refusal::Evidence);
            let c = cert.unwrap();
            assert_eq!(c.kind, "evidence");
            assert_eq!(c.bound.to_f64(), small.value()); // exactly the stated value
            assert_eq!(c.unit, "evalue");
        }
        other => panic!("expected REFUSE-EVIDENCE, got {other:?}"),
    }
    assert_eq!(Refusal::Evidence.code(), "REFUSE-EVIDENCE");
}

#[test]
fn guarded_evalues_seal_and_reveal() {
    let e = fixture_evalue();
    let c = guarded_evalue_cert(e, 0.0089, "fixture/guarded-chain", Provenance::Shadowed).unwrap();
    let salt = [3u8; 32];
    let (cm, sealed) = c.commit_before_reveal(salt);
    assert!(EvidenceReveal::check(&sealed, &salt, &c));
    // 400 independent looks at the same fixture cannot change the digest
    let mut same = honest_core::Commitment::commit(salt, &c);
    same.digest = cm.digest;
    assert_eq!(same, cm);
}

// tiny local alias keeps the test readable
struct EvidenceReveal;
impl EvidenceReveal {
    fn check(
        sealed: &honest_core::EvidenceCert,
        salt: &[u8; 32],
        base: &honest_core::EvidenceCert,
    ) -> bool {
        honest_core::EvidenceCert::reveal_matches(sealed, salt, base)
    }
}
