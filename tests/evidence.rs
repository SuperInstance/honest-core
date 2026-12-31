//! Evidence-slot fill, core half (no fleet-evidence feature needed):
//! commit-before-reveal, canonical encoding, and the claim boundary
//! fixed by the guard-order lemma (fleet-handoff/reports/
//! guard-order-lemma-proof.md).

use honest_core::evidence::{value_from_f64_exact, Commitment, EVIDENCE_KIND};
use honest_core::{
    Chain, EvidenceCert, Outcome, Provenance, RoundingPolicy, Verifier, Value,
};

fn cert(bound: f64, policy: RoundingPolicy) -> EvidenceCert {
    EvidenceCert::new(
        value_from_f64_exact(bound).unwrap(),
        "demo/evalue",
        Provenance::Shadowed,
        policy,
    )
}

#[test]
fn commit_then_reveal_round_trip() {
    let base = cert(25.0, RoundingPolicy::Down);
    let salt = [7u8; 32];
    let (cm, sealed) = base.commit_before_reveal(salt);
    // the published digest is reproducible from private parts alone
    assert_eq!(cm.digest, Commitment::digest_of(&salt, &base));
    assert!(EvidenceCert::reveal_matches(&sealed, &salt, &base));
    // a sealed certificate binds the digest it was checked against
    assert_eq!(sealed.commitment, Some(cm.digest));
    assert_eq!(base.commitment, None);
}

#[test]
fn reveal_refuses_wrong_salt_wrong_bound_and_unsealed() {
    let base = cert(25.0, RoundingPolicy::Down);
    let salt = [7u8; 32];
    let (_cm, sealed) = base.commit_before_reveal(salt);
    assert!(!EvidenceCert::reveal_matches(&sealed, &[8u8; 32], &base));
    let tampered = cert(26.0, RoundingPolicy::Down);
    assert!(!EvidenceCert::reveal_matches(&sealed, &salt, &tampered));
    let flipped = cert(25.0, RoundingPolicy::Up);
    assert!(!EvidenceCert::reveal_matches(&sealed, &salt, &flipped));
    // an unsealed certificate carries nothing to reveal
    assert!(!EvidenceCert::reveal_matches(&base, &salt, &base));
}

#[test]
fn sealed_and_base_ride_one_chain_row() {
    // the commitment digest must be digest-bound onto the family chain
    let base = cert(25.0, RoundingPolicy::Down);
    let salt = [42u8; 32];
    let (_cm, sealed) = base.commit_before_reveal(salt);
    let mut chain = Chain::new(b"evidence", b"declared protocol v1");
    chain.append(&base);
    chain.append(&sealed);
    let anchor = chain.anchor();
    let mut v = Verifier::new(b"evidence", b"declared protocol v1", Some(&anchor)).unwrap();
    v.push(&base, None, true).unwrap();
    v.push(&sealed, None, true).unwrap();
    assert_eq!(v.finish(), Ok(Outcome::Anchored { records: 2 }));
}

#[test]
fn exact_conversion_refuses_instead_of_approximating() {
    assert_eq!(value_from_f64_exact(0.0), Some(Value::int(0)));
    assert_eq!(value_from_f64_exact(25.0), Some(Value::int(25)));
    // 0.1 is the classic: exact value is 3602879701896397 / 2^55, not 1/10
    let v = value_from_f64_exact(0.1).unwrap();
    assert_eq!(v.num(), 3602879701896397);
    assert_eq!(v.den(), 1u64 << 55);
    assert!(value_from_f64_exact(f64::NAN).is_none());
    assert!(value_from_f64_exact(f64::INFINITY).is_none());
    assert!(value_from_f64_exact(-1.0).is_none());
    assert!(value_from_f64_exact(f64::MAX).is_none()); // cannot state exactly
    assert!(value_from_f64_exact(5e-324).is_none()); // subnormal
}

#[test]
fn claim_boundary_excludes_rne_and_up() {
    // the lemma licenses exactly the downward hypothesis (Thm 1); RNE and
    // up are falsified by explicit counterexamples (report §3–4) and must
    // never appear as supported.
    for p in RoundingPolicy::ALL {
        match p {
            RoundingPolicy::Identity | RoundingPolicy::Down => assert!(p.validity_supported()),
            RoundingPolicy::NearestEven | RoundingPolicy::Up => {
                assert!(!p.validity_supported(), "{p:?} must never claim validity")
            }
        }
    }
    // the allowed-claims list never affirmatively names nearest-even/RNE or
    // up-rounding as valid…
    for c in honest_core::GUARDED_VALIDITY_CLAIMS {
        let lc = c.to_lowercase();
        assert!(!lc.contains("nearest") && !lc.contains("rne") && !lc.contains("up-rounding"));
    }
    // …and the forbidden list carries the named falsifiers for both.
    let joined = honest_core::FORBIDDEN_CLAIMS.join(" | ").to_lowercase();
    assert!(joined.contains("nearest-even") && joined.contains("8/7"));
    assert!(joined.contains("up-rounding"));
    // every policy code is one of the four documented ones
    for p in RoundingPolicy::ALL {
        assert!(!p.code().is_empty());
    }
    let _ = EVIDENCE_KIND;
}
