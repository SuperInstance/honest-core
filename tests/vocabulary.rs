//! Properties of the shared vocabulary: values, certificates, rules, time,
//! refusals.
mod common;
use honest_core::{Cert, ClockId, ComposeError, Refusal, Rule, Stamp, Value, Verdict, Window};

#[test]
fn prop_value_lowest_terms_and_order() {
    common::check(2, 2000, |r| {
        let n = r.range(-1_000_000, 1_000_000);
        let d = 1 + r.below(1_000_000);
        let k = 1 + r.below(1000);
        let a = Value::ratio(n, d).unwrap();
        let b = Value::ratio(n * k as i64, d * k).unwrap();
        assert_eq!(a, b);
        assert_eq!(a.num() * b.den() as i64, b.num() * a.den() as i64);
        let m = r.range(-1_000_000, 1_000_000);
        let e = 1 + r.below(1_000_000);
        let c = Value::ratio(m, e).unwrap();
        let exact = (n as i128 * e as i128).cmp(&(m as i128 * d as i128));
        assert_eq!(a.cmp(&c), exact);
    });
    assert!(Value::ratio(1, 0).is_none());
    assert_eq!(Value::ratio(i64::MIN, 1).unwrap().num(), i64::MIN);
    assert_eq!(Value::ratio(i64::MIN, 2).unwrap(), Value::int(i64::MIN / 2));
    assert_eq!(Value::q16(1 << 16), Value::int(1));
}

fn max2(v: &[Value]) -> Option<Value> {
    Some(v[0].max(v[1]))
}

const WORST: Rule = Rule {
    id: "demo/worst-of",
    inputs: &["a", "a"],
    output_kind: "a-worst",
    output_unit: "u",
    combine: max2,
};

#[test]
fn rules_check_kinds_and_tag_their_output() {
    let a = Cert::new("a", "u", Value::int(3));
    let b = Cert::new("a", "u", Value::int(5));
    let c = Cert::new("b", "u", Value::int(1));
    let out = WORST.apply(&[a, b]).unwrap();
    assert_eq!(
        (out.kind, out.bound, out.rule),
        ("a-worst", Value::int(5), Some("demo/worst-of"))
    );
    assert_eq!(WORST.apply(&[a, c]), Err(ComposeError::Kind(1)));
    assert_eq!(WORST.apply(&[a]), Err(ComposeError::Arity));
}

#[test]
fn prop_stamps_never_compare_across_clocks() {
    common::check(3, 1000, |r| {
        let (c1, c2) = (ClockId(r.below(4) as u32), ClockId(r.below(4) as u32));
        let (t1, t2) = (r.range(-1 << 40, 1 << 40), r.range(-1 << 40, 1 << 40));
        let (a, b) = (Stamp::new(c1, t1), Stamp::new(c2, t2));
        if c1 == c2 {
            assert_eq!(a.since(b), Some(t1 - t2));
            assert_eq!(a.before(b), Some(t1 < t2));
        } else {
            assert_eq!(a.since(b), None);
            assert_eq!(a.before(b), None);
        }
    });
    assert_eq!(
        Stamp::new(ClockId(0), i64::MAX).since(Stamp::new(ClockId(0), -1)),
        None
    );
}

#[test]
fn windows_refuse_points() {
    let c = ClockId(1);
    assert!(Window::new(c, 5, 5).is_err());
    assert!(Window::new(c, 6, 5).is_err());
    let w = Window::new(c, 5, 9).unwrap();
    assert_eq!(w.contains(Stamp::new(c, 9)), Some(true));
    assert_eq!(w.contains(Stamp::new(c, 10)), Some(false));
    assert_eq!(w.contains(Stamp::new(ClockId(2), 7)), None);
}

#[test]
fn refusal_codes_are_stable_and_round_trip() {
    let codes: Vec<&str> = Refusal::ALL.iter().map(|r| r.code()).collect();
    assert_eq!(
        codes,
        [
            "REFUSE-STALE",
            "REFUSE-BUDGET",
            "REFUSE-INFEASIBLE",
            "REFUSE-EVIDENCE",
            "REFUSE-MALFORMED",
            "REFUSE-INCONSISTENT",
            "REFUSE-ORIENTATION",
            "REFUSE-DELTA",
            "REFUSE-UNCERTIFIED-CLAIM",
            "REFUSE-RUNG"
        ]
    );
    for r in Refusal::ALL {
        assert_eq!(Refusal::from_code(r.code()), Some(r));
    }
    assert_eq!(Refusal::from_code("REFUSE-VIBES"), None);
    assert_eq!(Verdict::Accept.code(), "ACCEPT");
    assert_eq!(Verdict::Inconclusive.code(), "INCONCLUSIVE");
    assert!(!Verdict::Inconclusive.accepted());
    assert_eq!(
        Verdict::refuse(Refusal::Stale).refusal(),
        Some(Refusal::Stale)
    );
}

#[test]
fn could_not_look_is_its_own_outcome() {
    let v = Verdict::CouldNotLook;
    assert_eq!(v.code(), "COULD-NOT-LOOK");
    assert!(!v.accepted());
    assert_eq!(v.refusal(), None);
    assert_ne!(v, Verdict::Inconclusive);
}

#[test]
fn prop_provenance_takes_the_least_real() {
    use honest_core::{Claim, Provenance};
    common::check(4, 500, |r| {
        let n = 1 + r.below(6) as usize;
        let ps: Vec<Provenance> = (0..n)
            .map(|_| Provenance::ALL[r.below(4) as usize])
            .collect();
        let got = Provenance::of_inputs(ps.iter().copied()).unwrap();
        assert!(ps.iter().all(|&p| got <= p) && ps.contains(&got));
        let a = Claim::new(1u32, ps[0]);
        let b = Claim::new(2u32, ps[n - 1]);
        let c = a.zip_with(b, |x, y| x + y);
        assert_eq!(*c.value(), 3);
        assert_eq!(c.provenance(), ps[0].min(ps[n - 1]));
    });
    for p in Provenance::ALL {
        assert_eq!(Provenance::from_code(p.code()), Some(p));
    }
    assert_eq!(Provenance::of_inputs([]), None);
    assert!(Provenance::Drawn < Provenance::Simulated && Provenance::Shadowed < Provenance::Real);
}
