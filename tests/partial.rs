//! Pre-registered kills for the partially-admitted verdict.
//! Kill statements: PRE-REGISTRATION.md. Existing vocabulary tests are
//! not edited.
use honest_core::{Admission, Cert, PartialFault, Refusal, Value, Verdict};

fn admitted() -> Cert {
    Cert::new("budget-meter/charged", "quanta", Value::int(100))
}

fn refused() -> Cert {
    Cert::new("budget-meter/overspend", "quanta", Value::int(100))
}

fn clean() -> Admission {
    Admission::partial(admitted(), refused(), Refusal::Budget).expect("clean partial")
}

#[test]
fn existing_verdict_codes_and_acceptance_are_unchanged() {
    assert_eq!(Verdict::Accept.code(), "ACCEPT");
    assert!(Verdict::Accept.accepted());
    assert_eq!(Verdict::Inconclusive.code(), "INCONCLUSIVE");
    assert!(!Verdict::Inconclusive.accepted());
    assert_eq!(Verdict::CouldNotLook.code(), "COULD-NOT-LOOK");
    assert!(!Verdict::CouldNotLook.accepted());
    assert_eq!(Verdict::refuse(Refusal::Budget).code(), "REFUSE-BUDGET");
    assert!(!Verdict::refuse(Refusal::Budget).accepted());

    // Exhaustive match: Verdict is still the four published variants.
    let seen = match Verdict::Accept {
        Verdict::Accept => 0,
        Verdict::Refuse { .. } => 1,
        Verdict::Inconclusive => 2,
        Verdict::CouldNotLook => 3,
    };
    assert_eq!(seen, 0);
}

#[test]
fn k_partial_not_accept() {
    let partial = clean();
    assert!(!partial.accepted());
    assert!(!partial.verifies_as_accept());
    assert_ne!(partial.code(), "ACCEPT");
    assert_eq!(partial.as_verdict(), None);
    assert_eq!(
        partial.verify_code("ACCEPT"),
        Err(PartialFault::ClaimedAsAccept)
    );
}

#[test]
fn k_forged_partial_is_refused() {
    let partial = clean();
    assert_eq!(
        partial.verify_code("ACCEPT"),
        Err(PartialFault::ClaimedAsAccept)
    );
    assert_eq!(
        partial.verify_code("REFUSE-BUDGET"),
        Err(PartialFault::CodeMismatch)
    );

    let zero_admitted = Admission::PartiallyAdmitted {
        admitted: Cert::new("budget-meter/charged", "quanta", Value::int(0)),
        refused: refused(),
        why: Refusal::Budget,
    };
    assert_eq!(
        zero_admitted.verify(),
        Err(PartialFault::NonPositiveAdmitted)
    );
    assert!(!zero_admitted.verifies_as_accept());

    let zero_refused = Admission::PartiallyAdmitted {
        admitted: admitted(),
        refused: Cert::new("budget-meter/overspend", "quanta", Value::int(0)),
        why: Refusal::Budget,
    };
    assert_eq!(zero_refused.verify(), Err(PartialFault::NonPositiveRefused));

    let same = admitted();
    let indistinct = Admission::PartiallyAdmitted {
        admitted: same,
        refused: same,
        why: Refusal::Budget,
    };
    assert_eq!(indistinct.verify(), Err(PartialFault::PortionsNotDistinct));

    let empty_kind = Admission::PartiallyAdmitted {
        admitted: Cert::new("", "quanta", Value::int(100)),
        refused: refused(),
        why: Refusal::Budget,
    };
    assert_eq!(empty_kind.verify(), Err(PartialFault::EmptyKind));

    let empty_unit = Admission::PartiallyAdmitted {
        admitted: admitted(),
        refused: Cert::new("budget-meter/overspend", "", Value::int(100)),
        why: Refusal::Budget,
    };
    assert_eq!(empty_unit.verify(), Err(PartialFault::EmptyUnit));

    assert!(Admission::partial(
        Cert::new("budget-meter/charged", "quanta", Value::int(0)),
        refused(),
        Refusal::Budget
    )
    .is_none());
}

#[test]
fn k_clean_partial_passes() {
    let partial = clean();
    assert_eq!(partial.verify(), Ok(()));
    assert_eq!(partial.verify_code("PARTIALLY-ADMITTED"), Ok(()));
    assert_eq!(partial.code(), "PARTIALLY-ADMITTED");
    assert_eq!(
        partial.portions(),
        Some((admitted(), refused(), Refusal::Budget))
    );
    assert!(!partial.accepted());
    assert!(!partial.verifies_as_accept());
}

#[test]
fn decided_verdicts_keep_their_published_codes() {
    let accept = Admission::from(Verdict::Accept);
    assert!(accept.accepted());
    assert!(accept.verifies_as_accept());
    assert_eq!(accept.verify_code("ACCEPT"), Ok(()));
    assert_eq!(accept.as_verdict(), Some(Verdict::Accept));

    let refuse = Admission::decided(Verdict::refuse(Refusal::Stale));
    assert!(!refuse.accepted());
    assert!(!refuse.verifies_as_accept());
    assert_eq!(refuse.code(), "REFUSE-STALE");
    assert_eq!(refuse.as_verdict(), Some(Verdict::refuse(Refusal::Stale)));
}
