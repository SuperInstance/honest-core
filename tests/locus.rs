//! The additive locus: `WhereMeasured` and `CertRow`.
//!
//! These tests pin the RFC's claim: the encoding is deterministic, the locus
//! changes the row's bytes, and a chain row binds the certificate and its
//! locus together, so a tampered locus fails verification.
use honest_core::{
    Cert, CertRow, Chain, FaultKind, Outcome, Row, Sink, Value, Verifier, WhereMeasured,
};

/// A byte-capturing sink, so encodings can be compared.
struct Buf(Vec<u8>);

impl Sink for Buf {
    fn put(&mut self, bytes: &[u8]) {
        self.0.extend_from_slice(bytes);
    }
}

fn bytes_of(row: &CertRow) -> Vec<u8> {
    let mut buf = Buf(Vec::new());
    row.encode(&mut buf);
    buf.0
}

fn demo_cert() -> Cert {
    Cert::new("pose-band/deviation", "q16-unit", Value::int(2))
}

#[test]
fn encoding_is_deterministic_and_tagged() {
    let row = CertRow::with_locus(demo_cert(), WhereMeasured::at(3, 700));
    assert_eq!(bytes_of(&row), bytes_of(&row));
    let b = bytes_of(&row);
    assert_eq!(&b[..6], b"HCERT1");
    // the kind and unit strings ride in the row, length-prefixed
    assert!(b
        .windows("pose-band/deviation".len())
        .any(|w| w == b"pose-band/deviation"));
    assert!(b.windows("q16-unit".len()).any(|w| w == b"q16-unit"));
    // the row carries the certificate's fields verbatim
    assert_eq!(row.cert.kind, "pose-band/deviation");
    assert_eq!(row.locus, Some(WhereMeasured::at(3, 700)));
}

#[test]
fn locus_changes_the_row_bytes() {
    let cert = demo_cert();
    let none = bytes_of(&CertRow::new(cert));
    let whole = bytes_of(&CertRow::with_locus(cert, WhereMeasured::whole()));
    let at = bytes_of(&CertRow::with_locus(cert, WhereMeasured::at(0, 0)));
    let ch = bytes_of(&CertRow::with_locus(cert, WhereMeasured::channel_only(9)));
    assert_ne!(
        none, whole,
        "no-locus must differ from a whole-quantity locus"
    );
    assert_ne!(whole, at);
    assert_ne!(at, ch);
    assert_ne!(none, at);
}

#[test]
fn chain_binds_cert_and_locus_together() {
    let cert = demo_cert();
    let r1 = CertRow::with_locus(cert, WhereMeasured::at(0, 0));
    let r2 = CertRow::with_locus(cert, WhereMeasured::at(46, 0));
    let mut chain = Chain::new(b"pose-band", b"declared bands v1");
    chain.append(&r1);
    chain.append(&r2);
    let anchor = chain.anchor();
    // The log stores one head per record: the head after each row.
    let h2 = chain.head();

    let mut v = Verifier::new(b"pose-band", b"declared bands v1", Some(&anchor)).unwrap();
    v.push(&r1, None, true).unwrap();
    v.push(&r2, None, true).unwrap();
    assert_eq!(v.finish(), Ok(Outcome::Anchored { records: 2 }));

    // A tampered locus (frame 0 -> 1 on the second row) is not the anchored
    // chain: against the stored head of record 2, the verifier names record 2.
    let tampered = CertRow::with_locus(cert, WhereMeasured::at(46, 1));
    let mut v2 = Verifier::new(b"pose-band", b"declared bands v1", Some(&anchor)).unwrap();
    v2.push(&r1, None, true).unwrap();
    let err = v2.push(&tampered, Some(&h2), true).unwrap_err();
    assert_eq!(err.seq, 2);
    assert_eq!(err.kind, FaultKind::StoredHead);
}

#[test]
fn a_rule_borne_certificate_encodes_too() {
    // The locus is orthogonal to the rule: a composed certificate rides the
    // same row shape with its rule id.
    use honest_core::Rule;
    fn double(v: &[honest_core::Value]) -> Option<honest_core::Value> {
        Some(honest_core::Value::int(v[0].num() * 2))
    }
    const DOUBLE: Rule = Rule {
        id: "demo/double",
        inputs: &["a"],
        output_kind: "a",
        output_unit: "u",
        combine: double,
    };
    let composed = DOUBLE.apply(&[Cert::new("a", "u", Value::int(3))]).unwrap();
    let row = CertRow::with_locus(composed, WhereMeasured::frame_only(12));
    assert_eq!(row.cert.rule, Some("demo/double"));
    assert_eq!(bytes_of(&row), bytes_of(&row));
    let mut buf = Buf(Vec::new());
    row.encode(&mut buf);
    assert!(buf
        .0
        .windows("demo/double".len())
        .any(|w| w == b"demo/double"));
}
