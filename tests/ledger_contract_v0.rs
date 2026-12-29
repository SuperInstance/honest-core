//! The chain is byte-compatible with the paper 12 ledger contract v0
//! (SPEC §7): replay its pinned 2,000-decision run (seed 1, no-apply tail
//! 100) to the published head, and localise flipped bits.
use honest_core::sha256::hex;
use honest_core::{flip_campaign, Anchor, Digest, FaultKind, Outcome, Sha256, Verifier};

const GENESIS: &[u8] = include_bytes!("vectors/genesis.bin");
const RECORDS: &[u8] = include_bytes!("vectors/records.bin");
const LINE: usize = 160;
const REC: usize = 128;
const HEAD: &str = "c732458663f66133cca591aa2b6c5f67ffa651b2195e07674aa30f316575cb0e";

fn unhex(s: &str) -> Digest {
    let mut d = [0u8; 32];
    for (i, b) in d.iter_mut().enumerate() {
        *b = u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap();
    }
    d
}

fn anchor() -> Anchor {
    Anchor {
        genesis_sha256: Sha256::digest_parts(&[GENESIS]),
        records: 2000,
        head: unhex(HEAD),
    }
}

/// Verify a records.bin image; Err(seq) of the first failure.
fn verify(genesis: &[u8], records: &[u8], a: &Anchor) -> Result<(), u64> {
    let mut v = Verifier::new(b"LCv0", genesis, Some(a)).map_err(|f| f.seq)?;
    let mut lines = records.chunks_exact(LINE);
    for line in &mut lines {
        let stored: Digest = line[REC..].try_into().unwrap();
        v.push(&line[..REC], Some(&stored), true)
            .map_err(|f| f.seq)?;
    }
    if !lines.remainder().is_empty() {
        return Err(v.records() + 1);
    }
    v.finish().map(|_| ()).map_err(|f| f.seq)
}

#[test]
fn pinned_run_replays_to_published_head() {
    assert_eq!(RECORDS.len(), 2000 * LINE);
    let a = anchor();
    assert_eq!(verify(GENESIS, RECORDS, &a), Ok(()));
    let mut v = Verifier::new(b"LCv0", GENESIS, Some(&a)).unwrap();
    for line in RECORDS.chunks_exact(LINE) {
        v.push(&line[..REC], None, true).unwrap();
    }
    assert_eq!(String::from_utf8(hex(&v.head()).to_vec()).unwrap(), HEAD);
    assert_eq!(v.finish(), Ok(Outcome::Anchored { records: 2000 }));
}

#[test]
fn unanchored_says_so() {
    let mut v = Verifier::new(b"LCv0", GENESIS, None).unwrap();
    for line in RECORDS.chunks_exact(LINE) {
        v.push(&line[..REC], Some(&line[REC..].try_into().unwrap()), true)
            .unwrap();
    }
    assert_eq!(v.finish(), Ok(Outcome::Unanchored { records: 2000 }));
}

#[test]
fn wrong_domain_fails_at_record_one() {
    let a = anchor();
    let mut v = Verifier::new(b"LCv1", GENESIS, Some(&a)).unwrap();
    let line = &RECORDS[..LINE];
    let f = v
        .push(&line[..REC], Some(&line[REC..].try_into().unwrap()), true)
        .unwrap_err();
    assert_eq!((f.seq, f.kind), (1, FaultKind::StoredHead));
}

#[test]
fn truncation_and_extension_fail_at_the_end() {
    let a = anchor();
    assert_eq!(verify(GENESIS, &RECORDS[..1999 * LINE], &a), Err(2000));
    assert_eq!(verify(GENESIS, &RECORDS[..2000 * LINE - 1], &a), Err(2000));
    let mut more = RECORDS.to_vec();
    more.extend_from_slice(&RECORDS[..LINE]);
    // the appended line's stored head cannot match: reported at 2001 = N + 1
    assert_eq!(verify(GENESIS, &more, &a), Err(2001));
}

#[test]
fn genesis_flips_fail_at_zero() {
    let a = anchor();
    let mut g = GENESIS.to_vec();
    let runs = flip_campaign(
        &mut g,
        0..GENESIS.len() * 8,
        |g| verify(g, RECORDS, &a),
        |_| 0,
    )
    .unwrap();
    assert_eq!(runs, GENESIS.len() as u64 * 8);
}

#[test]
fn record_flips_fail_at_their_line() {
    // Every bit of the first, a middle and the last line, plus a stride
    // through the rest: each must be reported at the line that holds it.
    let a = anchor();
    let mut buf = RECORDS.to_vec();
    let last = 1999 * LINE * 8;
    let bits = (0..LINE * 8)
        .chain(1000 * LINE * 8..1001 * LINE * 8)
        .chain(last..last + LINE * 8)
        .chain((0..RECORDS.len() * 8).step_by(7919));
    let runs = flip_campaign(
        &mut buf,
        bits,
        |b| verify(GENESIS, b, &a),
        |byte| (byte / LINE) as u64 + 1,
    )
    .unwrap();
    assert!(runs > 3 * 1280);
    assert_eq!(buf, RECORDS, "campaign restores the buffer");
}

#[test]
fn campaign_reports_a_blind_verifier() {
    let mut buf = vec![0u8; 4];
    let miss = flip_campaign(&mut buf, 0..32, |_| Ok(()), |_| 1).unwrap_err();
    assert_eq!((miss.bit, miss.expected_seq, miss.reported), (0, 1, None));
    assert_eq!(buf, vec![0u8; 4]);
}
