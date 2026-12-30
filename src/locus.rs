//! Where a bound was measured: the locus `Cert` does not carry in 0.1.x.
//!
//! A [`crate::Cert`] states one bound in one unit about one kind of quantity
//! and says nothing about *where* that bound was measured. The motion family
//! records the locus outside the certificate — pose-band-cert keeps the
//! offending channel and frame in its report, clipspan keeps its per-frame
//! boxes in a JSON annex — so a consumer that reads only certificates cannot
//! locate a violation (pose-band-cert `RESULTS-L2.md` §6.4, clipspan
//! `RESULTS-L5.md` §8.2).
//!
//! This module adds the missing vocabulary **additively**: `Cert` itself is
//! untouched, so every 0.1.x consumer keeps compiling against it unchanged.
//! A 0.2.0 may fold the locus into `Cert` or into
//! [`crate::Verdict`] itself; until then this is the family's shared
//! sidecar, and [`CertRow`] is how a certificate and its locus become one
//! digest-bound chain row.
//!
//! ```
//! use honest_core::{Cert, CertRow, Chain, Outcome, Value, Verifier, WhereMeasured};
//!
//! // a band certificate for one channel at one frame
//! let cert = Cert::new("pose-band/deviation", "q16-unit", Value::int(2));
//! let row = CertRow::with_locus(cert, WhereMeasured::at(0, 0));
//!
//! let mut chain = Chain::new(b"pose-band", b"declared bands v1");
//! chain.append(&row);
//! let anchor = chain.anchor();
//!
//! // a third party replays the rows, and the anchor binds cert and locus together
//! let mut v = Verifier::new(b"pose-band", b"declared bands v1", Some(&anchor)).unwrap();
//! v.push(&row, None, true).unwrap();
//! assert_eq!(v.finish(), Ok(Outcome::Anchored { records: 1 }));
//! ```

use crate::chain::{Row, Sink};

/// Where a bound was measured.
///
/// A sidecar for [`crate::Cert`]: the certificate states the bound, this
/// states the place it was measured. Both are `Copy`, neither allocates,
/// and both are `no_std`-clean. `None` in a field means "not per this
/// index", never "zero".
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct WhereMeasured {
    /// Channel or stream index, when the bound is per channel.
    pub channel: Option<u32>,
    /// Frame or tick index, when the bound is per frame.
    pub frame: Option<u64>,
}

impl WhereMeasured {
    /// A locus naming both a channel and a frame.
    pub const fn at(channel: u32, frame: u64) -> Self {
        Self {
            channel: Some(channel),
            frame: Some(frame),
        }
    }

    /// A locus naming a channel only: the whole stream at that channel.
    pub const fn channel_only(channel: u32) -> Self {
        Self {
            channel: Some(channel),
            frame: None,
        }
    }

    /// A locus naming a frame only: every channel at that frame.
    pub const fn frame_only(frame: u64) -> Self {
        Self {
            channel: None,
            frame: Some(frame),
        }
    }

    /// A locus naming nothing: the bound is about the whole quantity.
    pub const fn whole() -> Self {
        Self {
            channel: None,
            frame: None,
        }
    }
}

/// A certificate with its measurement locus, encodable onto a chain as one
/// row, so the two are digest-bound together.
///
/// The canonical encoding is version-tagged and uses the family's
/// conventions: length-prefixed UTF-8 strings, little-endian integers.
///
/// ```text
/// "HCERT1"                     tag
/// kind   u32 len ‖ bytes
/// unit   u32 len ‖ bytes
/// bound  num i64 LE ‖ den u64 LE
/// rule   0x00 (none) | 0x01 ‖ u32 len ‖ bytes
/// locus  0x00 (none) | 0x01
///   channel  0x00 (none) | 0x01 ‖ u32 LE
///   frame    0x00 (none) | 0x01 ‖ u64 LE
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CertRow {
    /// The certificate the row carries.
    pub cert: Cert,
    /// Where it was measured, when known.
    pub locus: Option<WhereMeasured>,
}

use crate::cert::Cert;

impl CertRow {
    /// A row carrying the certificate with no locus.
    pub const fn new(cert: Cert) -> Self {
        Self { cert, locus: None }
    }

    /// A row carrying the certificate and its locus.
    pub const fn with_locus(cert: Cert, locus: WhereMeasured) -> Self {
        Self {
            cert,
            locus: Some(locus),
        }
    }
}

impl Row for CertRow {
    fn encode<S: Sink>(&self, out: &mut S) {
        out.put(b"HCERT1");
        put_str(out, self.cert.kind);
        put_str(out, self.cert.unit);
        out.put(&self.cert.bound.num().to_le_bytes());
        out.put(&self.cert.bound.den().to_le_bytes());
        put_opt_str(out, self.cert.rule);
        match self.locus {
            None => out.put(&[0]),
            Some(w) => {
                out.put(&[1]);
                put_opt_u32(out, w.channel);
                put_opt_u64(out, w.frame);
            }
        }
    }
}

fn put_str<S: Sink>(out: &mut S, s: &str) {
    out.put(&(s.len() as u32).to_le_bytes());
    out.put(s.as_bytes());
}

fn put_opt_str<S: Sink>(out: &mut S, s: Option<&str>) {
    match s {
        None => out.put(&[0]),
        Some(s) => {
            out.put(&[1]);
            put_str(out, s);
        }
    }
}

fn put_opt_u32<S: Sink>(out: &mut S, v: Option<u32>) {
    match v {
        None => out.put(&[0]),
        Some(v) => {
            out.put(&[1]);
            out.put(&v.to_le_bytes());
        }
    }
}

fn put_opt_u64<S: Sink>(out: &mut S, v: Option<u64>) {
    match v {
        None => out.put(&[0]),
        Some(v) => {
            out.put(&[1]);
            out.put(&v.to_le_bytes());
        }
    }
}
