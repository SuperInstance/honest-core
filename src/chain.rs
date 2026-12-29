//! A domain-separated SHA-256 record chain, its anchor, and a verifier that
//! names the first bad record.
//!
//! ```text
//! h_0 = SHA256(domain ‖ "/genesis" ‖ genesis bytes)
//! h_n = SHA256(domain ‖ "/record"  ‖ h_{n-1} ‖ record_n)
//! ```
//!
//! With `domain = b"LCv0"` this is byte for byte the chain of the paper 12
//! ledger contract v0 (SPEC §7); the crate's tests replay that contract's
//! pinned 2,000-record run to its published head.
//!
//! A verifier trusts exactly two things, read out of band: the SHA-256 of
//! the genesis bytes, and the record count with the final head (an
//! [`Anchor`]). Everything else is recomputed. Without an anchor it can
//! check internal consistency only, and says so: [`Outcome::Unanchored`].

use crate::sha256::{Digest, Sha256};

/// Something bytes can be written into: a hasher, or a fixed buffer.
///
/// Rows of every block in the family encode themselves into a `Sink`, so a
/// row can be hashed onto a chain without being materialised.
pub trait Sink {
    /// Write bytes.
    fn put(&mut self, bytes: &[u8]);
}

impl Sink for Sha256 {
    fn put(&mut self, bytes: &[u8]) {
        self.update(bytes);
    }
}

/// A row that can be appended to a chain: a fixed or self-describing
/// canonical byte encoding (integers little-endian).
pub trait Row {
    /// Write the row's canonical bytes.
    fn encode<S: Sink>(&self, out: &mut S);
}

impl Row for [u8] {
    fn encode<S: Sink>(&self, out: &mut S) {
        out.put(self);
    }
}

impl<const N: usize> Row for [u8; N] {
    fn encode<S: Sink>(&self, out: &mut S) {
        out.put(self);
    }
}

/// The head of an empty chain: `SHA256(domain ‖ "/genesis" ‖ genesis)`.
pub fn genesis_head(domain: &[u8], genesis: &[u8]) -> Digest {
    Sha256::digest_parts(&[domain, b"/genesis", genesis])
}

/// The next head: `SHA256(domain ‖ "/record" ‖ prev ‖ row)`.
pub fn next_head<R: Row + ?Sized>(domain: &[u8], prev: &Digest, row: &R) -> Digest {
    let mut h = Sha256::new();
    h.update(domain);
    h.update(b"/record");
    h.update(prev);
    row.encode(&mut h);
    h.finalize()
}

/// The two trust roots a verifier reads out of band.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Anchor {
    /// Plain `SHA256(genesis bytes)` (no domain prefix), so `sha256sum`
    /// of the genesis file reproduces it.
    pub genesis_sha256: Digest,
    /// Number of records on the chain.
    pub records: u64,
    /// Head after the last record (`h_0` if there are none).
    pub head: Digest,
}

/// An append-only chain writer. Keeps only the head and the count.
#[derive(Clone, Debug)]
pub struct Chain<'d> {
    domain: &'d [u8],
    genesis_sha256: Digest,
    head: Digest,
    records: u64,
}

impl<'d> Chain<'d> {
    /// Start a chain from its genesis bytes.
    pub fn new(domain: &'d [u8], genesis: &[u8]) -> Self {
        Self {
            domain,
            genesis_sha256: Sha256::digest_parts(&[genesis]),
            head: genesis_head(domain, genesis),
            records: 0,
        }
    }

    /// Append one row; returns the new head.
    pub fn append<R: Row + ?Sized>(&mut self, row: &R) -> Digest {
        self.head = next_head(self.domain, &self.head, row);
        self.records += 1;
        self.head
    }

    /// The current head.
    pub fn head(&self) -> Digest {
        self.head
    }

    /// Records appended so far.
    pub fn records(&self) -> u64 {
        self.records
    }

    /// The anchor a third party needs to verify everything written so far.
    pub fn anchor(&self) -> Anchor {
        Anchor {
            genesis_sha256: self.genesis_sha256,
            records: self.records,
            head: self.head,
        }
    }
}

/// Why verification failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FaultKind {
    /// The genesis bytes do not hash to the anchored digest (seq 0).
    GenesisDigest,
    /// A stored head does not equal the recomputed one.
    StoredHead,
    /// The caller's own check rejected the record (a recomputed record
    /// differs from the stored one, for instance).
    RecordRejected,
    /// More or fewer records than the anchor says (seq N + 1).
    Count,
    /// The final head differs from the anchor (seq N + 1).
    FinalHead,
}

/// The first failure, with the sequence number that holds it: 0 for the
/// genesis, `n` for record `n`, `N + 1` for the end of the log.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Fault {
    /// Where the failure is.
    pub seq: u64,
    /// What failed.
    pub kind: FaultKind,
}

impl core::fmt::Display for Fault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "FAIL seq={} {:?}", self.seq, self.kind)
    }
}

#[cfg(feature = "std")]
impl std::error::Error for Fault {}

/// What a successful verification established.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Outcome {
    /// Every record recomputed and the end matched the anchor.
    Anchored {
        /// Records verified.
        records: u64,
    },
    /// Internally consistent only: no anchor was given, so a consistent
    /// rewrite of the whole log would also pass. Report it as such
    /// (`OK-UNANCHORED`), never as a plain OK.
    Unanchored {
        /// Records checked.
        records: u64,
    },
}

/// Replays a chain from its genesis and names the first bad record.
#[derive(Clone, Debug)]
pub struct Verifier<'d, 'a> {
    domain: &'d [u8],
    anchor: Option<&'a Anchor>,
    head: Digest,
    seq: u64,
    failed: Option<Fault>,
}

impl<'d, 'a> Verifier<'d, 'a> {
    /// Start from the genesis bytes. Fails at seq 0 if they do not match
    /// the anchor.
    pub fn new(
        domain: &'d [u8],
        genesis: &[u8],
        anchor: Option<&'a Anchor>,
    ) -> Result<Self, Fault> {
        if let Some(a) = anchor {
            if Sha256::digest_parts(&[genesis]) != a.genesis_sha256 {
                return Err(Fault {
                    seq: 0,
                    kind: FaultKind::GenesisDigest,
                });
            }
        }
        Ok(Self {
            domain,
            anchor,
            head: genesis_head(domain, genesis),
            seq: 0,
            failed: None,
        })
    }

    /// Feed the next record. `stored_head`, when the log stores one per
    /// record, must equal the recomputed head. `accepted` is the caller's
    /// own verdict on the record (for example: re-running the decision
    /// procedure reproduces it byte for byte); pass `true` if there is none.
    pub fn push<R: Row + ?Sized>(
        &mut self,
        row: &R,
        stored_head: Option<&Digest>,
        accepted: bool,
    ) -> Result<Digest, Fault> {
        if let Some(f) = self.failed {
            return Err(f);
        }
        self.seq += 1;
        let seq = self.seq;
        let fail = |kind| Fault { seq, kind };
        if !accepted {
            self.failed = Some(fail(FaultKind::RecordRejected));
            return Err(fail(FaultKind::RecordRejected));
        }
        let h = next_head(self.domain, &self.head, row);
        if let Some(s) = stored_head {
            if *s != h {
                self.failed = Some(fail(FaultKind::StoredHead));
                return Err(fail(FaultKind::StoredHead));
            }
        }
        self.head = h;
        Ok(h)
    }

    /// The head so far.
    pub fn head(&self) -> Digest {
        self.head
    }

    /// Records accepted so far.
    pub fn records(&self) -> u64 {
        self.seq
    }

    /// Close the log. With an anchor, the count and head must match
    /// (failures are reported at seq N + 1).
    pub fn finish(self) -> Result<Outcome, Fault> {
        if let Some(f) = self.failed {
            return Err(f);
        }
        match self.anchor {
            None => Ok(Outcome::Unanchored { records: self.seq }),
            Some(a) => {
                let end = self.seq + 1;
                if a.records != self.seq {
                    return Err(Fault {
                        seq: end,
                        kind: FaultKind::Count,
                    });
                }
                if a.head != self.head {
                    return Err(Fault {
                        seq: end,
                        kind: FaultKind::FinalHead,
                    });
                }
                Ok(Outcome::Anchored { records: self.seq })
            }
        }
    }
}

/// Flip single bits of `buf` and check that a verifier localises each flip.
///
/// For each bit index `i` in `bits` (an iterator over bit positions,
/// `0..8 * buf.len()` for an exhaustive campaign), the bit is flipped,
/// `verify` is run on the whole buffer, and the bit is restored. `verify`
/// returns `Ok(())` if the log passes or `Err(seq)` with the sequence number
/// it reports; `expected(byte_index)` says which sequence number a change to
/// that byte must be reported at. Returns the number of flips run, or the
/// first bit index at which the verifier passed or reported the wrong
/// sequence number, with what it reported.
///
/// No allocation: the buffer is flipped in place and restored, also on the
/// failing path.
pub fn flip_campaign<I, V, E>(
    buf: &mut [u8],
    bits: I,
    mut verify: V,
    mut expected: E,
) -> Result<u64, CampaignMiss>
where
    I: IntoIterator<Item = usize>,
    V: FnMut(&[u8]) -> Result<(), u64>,
    E: FnMut(usize) -> u64,
{
    let mut runs = 0u64;
    for bit in bits {
        let (byte, mask) = (bit / 8, 1u8 << (bit % 8));
        buf[byte] ^= mask;
        let got = verify(buf);
        buf[byte] ^= mask;
        runs += 1;
        let want = expected(byte);
        match got {
            Err(seq) if seq == want => {}
            other => {
                return Err(CampaignMiss {
                    bit,
                    expected_seq: want,
                    reported: other.err(),
                })
            }
        }
    }
    Ok(runs)
}

/// A flip the verifier missed or misplaced.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CampaignMiss {
    /// The flipped bit.
    pub bit: usize,
    /// Where it had to be reported.
    pub expected_seq: u64,
    /// What the verifier reported (`None`: it passed).
    pub reported: Option<u64>,
}
