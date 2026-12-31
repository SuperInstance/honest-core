//! Evidence-level certificates: the `Cert` kind the family reserved but
//! never filled, now wired to the fleet's published evidence machinery.
//!
//! `Cert` documents an "evidence level" bound (`cert.rs` header) and
//! `Refusal::Evidence` names it in the closed vocabulary, but 0.1.x shipped
//! no producer of either. This module is that producer: an [`EvidenceCert`]
//! carries a fleet-evidence e-value as an exact-rational bound on the
//! `"evidence"` kind, records the rounding-policy conditions under which
//! its validity lemma holds, and can be anchored commit-before-reveal in
//! the plato-room-core style.
//!
//! **Claim boundaries** (source: `guard-order-lemma-proof.md`, fleet
//! handoff reports; experiment repo `SuperInstance/guard-order` commit
//! `5551319` — a git hash, not a constant). What is licensed:
//!
//! * guarded validity: `H = max(c, Q(\u{1D404}(E)))` with `\u{1D404}(x) <= (1-eps)x + eps`,
//!   `c <= eps`, `Q(y) <= y` is an e-value (Theorem 1, machine-checked);
//! * transport through **downward** quantisers (NVFP4 E2M1 floor among
//!   them) — any `Q <= id`, monotonicity not required (Corollary C1);
//! * sequential/anytime validity of the guarded stream and Ville's
//!   crossing bound (Theorem 2, paper-grade).
//!
//! What is **not** claimed, and must never be stated about this path:
//!
//! * nearest-even (RNE) transport — invalid: `q_rne(7/4) = 2 > 7/4` gives
//!   `E[q_rne(E)] = 8/7 > 1` on the two-point null `E in {0, 7/4}`;
//! * up-rounding / any upward quantiser step — excluded by the `Q <= id`
//!   hypothesis (Proposition 2: any upward step past 1 admits an explicit
//!   counterexample null);
//! * the naive order `max(eps, q_down(E))` — the clamp is an upward step
//!   at the origin (`q_down(0) = 0`).
//!
//! The commit-before-reveal scheme mirrors `plato-room-core`
//! (`src/commitment.rs`, MIT): `digest = SHA-256(salt || bytes)`; the salt
//! and the base bytes stay private until reveal; only the digest is
//! published early. Two deliberate differences from plato-room-core: the
//! committed payload here is the canonical `HEVC1` encoding of a
//! certificate (not free text), and salt entropy is the caller's
//! responsibility — this crate has no RNG, so pass bytes from a
//! `rand`-class source you control.

use crate::cert::{Cert, Value};
use crate::chain::{Row, Sink};
use crate::provenance::Provenance;
use crate::sha256::{Digest, Sha256};

/// The `"evidence"` certificate kind reserved by `cert.rs` docs.
pub const EVIDENCE_KIND: &str = "evidence";
/// The unit: a dimensionless e-value `E >= 0` with `E[E] <= 1` under the null.
pub const EVIDENCE_UNIT: &str = "evalue";

/// The rounding/quantisation policy an e-value travelled through, and
/// whether the guard-order lemma licenses e-value validity under it.
///
/// This enum is the machine-checkable form of the claim boundary in
/// `guard-order-lemma-proof.md` §3: `validity_supported()` is true exactly
/// for the policies the theorem proves and false for the ones its
/// counterexamples kill.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RoundingPolicy {
    /// No quantiser step (identity is downward: `id <= id`).
    Identity,
    /// A downward quantiser, `Q(y) <= y` for all `y` — e.g. the NVFP4 E2M1
    /// floor `q_down_s(x) = s * max{ g in G+ : s*g <= x }`. Monotonicity
    /// is not required (Theorem 1).
    Down,
    /// Round-to-nearest-even. **Invalid** as an e-value transport:
    /// `q_rne(7/4) = 2` leaks past the identity on a boundary null
    /// (`E = 8/7 > 1`, lemma report §4.8).
    NearestEven,
    /// Upward rounding. **Invalid**: any `q(x) > x` at `x >= 1` yields an
    /// explicit violating null (Proposition 2).
    Up,
}

impl RoundingPolicy {
    /// All policies.
    pub const ALL: [RoundingPolicy; 4] =
        [Self::Identity, Self::Down, Self::NearestEven, Self::Up];

    /// Stable wire code used in the canonical encoding.
    pub const fn code(self) -> &'static str {
        match self {
            Self::Identity => "identity",
            Self::Down => "down",
            Self::NearestEven => "nearest-even",
            Self::Up => "up",
        }
    }

    /// Whether the guard-order lemma licenses e-value validity through
    /// this policy. True exactly for the downward (`Q <= id`) hypothesis
    /// of Theorem 1; false for nearest-even and up, each falsified by an
    /// exact counterexample (`guard-order-lemma-proof.md` §3–4).
    pub const fn validity_supported(self) -> bool {
        matches!(self, Self::Identity | Self::Down)
    }
}

/// Claims this integration is entitled to make (citations verbatim to the
/// lemma report). Consumers may echo these strings; they may not extend
/// them.
pub const GUARDED_VALIDITY_CLAIMS: &[&str] = &[
    "guarded validity: max(c, Q(guard(E))) is an e-value when guard(x) <= (1-eps)x + eps, c <= eps, Q <= id (Theorem 1, machine-checked)",
    "transport through any downward quantiser, incl. NVFP4 E2M1 floor; monotonicity not required (Corollary C1)",
    "sequential/anytime validity of the guarded stream + Ville crossing bound (Theorem 2, paper-grade)",
    "clamp boundary is sharp: c > eps fails on some null (Proposition 3)",
];

/// Claims that are explicitly out of bounds for this path. Each names its
/// falsifier. No README, report, or verdict note in the family may assert
/// any of these.
pub const FORBIDDEN_CLAIMS: &[&str] = &[
    "nearest-even (RNE) rounding preserves e-value validity — falsified: q_rne(7/4)=2>7/4, E[q_rne(E)]=8/7>1 (lemma report §4.8)",
    "up-rounding preserves e-value validity — excluded by the Q <= id hypothesis; Prop 2 builds the counterexample null",
    "the naive order max(eps, q_down(E)) is valid — the clamp is an upward step at the origin, q_down(0)=0 (§4.1)",
    "log-domain clamp or affine guard applied on the log scale is valid — E[.] = 1.0083… counterexample (§4.6)",
    "non-power-of-two global scale or reciprocal-multiply decode is valid — leaking pairs §4.3–4.4",
];

/// The exact dyadic rational an `f64` holds, as a family `Value`, or
/// `None` when `x` is NaN/infinite or the exact numerator/denominator do
/// not fit the `i64`/`u64` fields. Honest-core never approximates a
/// certificate bound: a finite e-value too big to state exactly is
/// refused, not rounded.
pub fn value_from_f64_exact(x: f64) -> Option<Value> {
    if x == 0.0 {
        return Some(Value::int(0)); // includes -0.0
    }
    if !x.is_finite() || x < 0.0 {
        return None;
    }
    let bits = x.to_bits();
    let biased = ((bits >> 52) & 0x7FF) as i32;
    let frac = bits & ((1u64 << 52) - 1);
    if biased == 0 {
        return None; // subnormal: exact form needs 2^-1074 denominators, out of range here
    }
    // x = m53 * 2^(biased-1075) with m53 = frac | 1<<52 in [2^52, 2^53).
    let m = frac | (1u64 << 52);
    let ex = biased - 1075;
    if ex >= 0 {
        if ex > 10 {
            return None; // 2^53 mantissa shifted up would breach i64::MAX
        }
        let val = (m as u128) << (ex as u32);
        if val > i64::MAX as u128 {
            return None;
        }
        Some(Value::int(val as i64))
    } else {
        let shift = -ex as u32;
        if shift > 63 {
            return None;
        }
        // Value::ratio reduces to lowest terms; gcd is const-safe there.
        Value::ratio(m as i64, 1u64 << shift)
    }
}

/// A salted SHA-256 commitment to an [`EvidenceCert`]'s base bytes, in the
/// plato-room-core scheme: `digest = SHA-256(salt || canonical_base)`.
///
/// Publish `digest` before the reveal window; keep `salt` (and the base
/// certificate) private until you choose to reveal.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Commitment {
    /// 32 private bytes. Entropy is the caller's problem — no RNG here.
    pub salt: [u8; 32],
    /// Published early: `SHA-256(salt || cert.encode_base())`.
    pub digest: Digest,
}

impl Commitment {
    /// The published digest for a salt over `cert`'s base bytes.
    pub fn digest_of(salt: &[u8; 32], cert: &EvidenceCert) -> Digest {
        let mut h = Sha256::new();
        h.update(salt);
        cert.encode_base(&mut h);
        h.finalize()
    }

    /// Build the commitment (salt + digest) for `cert`'s base bytes.
    pub fn commit(salt: [u8; 32], cert: &EvidenceCert) -> Self {
        Self {
            salt,
            digest: Self::digest_of(&salt, cert),
        }
    }

    /// Does `cert`'s base bytes plus this commitment's salt reproduce its
    /// published digest?
    pub fn verify(&self, cert: &EvidenceCert) -> bool {
        Self::digest_of(&self.salt, cert) == self.digest
    }

    /// Check a reveal against a separately-held published digest.
    pub fn verify_with(salt: &[u8; 32], published: &Digest, cert: &EvidenceCert) -> bool {
        Self::digest_of(salt, cert) == *published
    }
}

/// An evidence-level certificate: the family `Cert` on kind `"evidence"`,
/// plus the provenance, the rounding policy its validity depends on, the
/// declared guard `eps` (when the affine guard was applied), and an
/// optional commit-before-reveal digest.
///
/// Canonical encoding (`Row`), family conventions like `CertRow`/`HCERT1`:
///
/// ```text
/// "HEVC1"  tag
/// subject  u32 len ‖ UTF-8
/// kind     u32 len ‖ UTF-8        ("evidence")
/// unit     u32 len ‖ UTF-8        ("evalue")
/// rule     u32 len ‖ UTF-8        (0 = none)
/// bound    num i64 LE ‖ den u64 LE
/// policy   u32 len ‖ UTF-8        (RoundingPolicy::code)
/// prov     code u8                (Provenance::ALL order, least real 0)
/// commit   flag u8 (0|1) ‖ digest 32 (only when sealed)
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EvidenceCert {
    /// The underlying typed bound (kind `"evidence"`, unit `"evalue"`).
    pub cert: Cert,
    /// What the claim is about.
    pub subject: &'static str,
    /// DRAWN/SIMULATED/SHADOWED/REAL — least real wins on composition.
    pub provenance: Provenance,
    /// The rounding path the e-value travelled; gates validity claims.
    pub policy: RoundingPolicy,
    /// The declared bet-cap `eps` of the affine guard, if applied
    /// (recorded as the declared rational; the arithmetic ran on `f64`).
    pub guard_eps: Option<Value>,
    /// Commit-before-reveal digest, once sealed. The salt is never part
    /// of the certificate — it lives in the private store until reveal.
    pub commitment: Option<Digest>,
}

fn put_str<S: Sink>(out: &mut S, s: &str) {
    out.put(&(s.len() as u32).to_le_bytes());
    out.put(s.as_bytes());
}

impl EvidenceCert {
    /// A stated evidence certificate. `cert.kind`/`cert.unit` are set to
    /// the reserved evidence vocabulary; everything else is yours.
    pub const fn new(
        bound: Value,
        subject: &'static str,
        provenance: Provenance,
        policy: RoundingPolicy,
    ) -> Self {
        Self {
            cert: Cert::new(EVIDENCE_KIND, EVIDENCE_UNIT, bound),
            subject,
            provenance,
            policy,
            guard_eps: None,
            commitment: None,
        }
    }

    /// The bound as stated.
    pub const fn bound(&self) -> Value {
        self.cert.bound
    }

    /// Base bytes (never include the commitment digest): what a
    /// commitment seals.
    pub(crate) fn encode_base<S: Sink>(&self, out: &mut S) {
        out.put(b"HEVC1");
        put_str(out, self.subject);
        put_str(out, self.cert.kind);
        put_str(out, self.cert.unit);
        put_str(out, self.cert.rule.unwrap_or(""));
        out.put(&self.cert.bound.num().to_le_bytes());
        out.put(&self.cert.bound.den().to_le_bytes());
        put_str(out, self.policy.code());
        let mut pc = [0u8; 1];
        pc[0] = match self.provenance {
            Provenance::Drawn => 0,
            Provenance::Simulated => 1,
            Provenance::Shadowed => 2,
            Provenance::Real => 3,
        };
        out.put(&pc);
        match self.guard_eps {
            Some(v) => {
                out.put(&[1u8]);
                out.put(&v.num().to_le_bytes());
                out.put(&v.den().to_le_bytes());
            }
            None => out.put(&[0u8]),
        }
    }

    /// A copy sealed with a commit-before-reveal digest.
    pub const fn sealed(&self, digest: Digest) -> Self {
        let mut c = *self;
        c.commitment = Some(digest);
        c
    }

    /// Seal: commit to this certificate's base bytes under `salt` and
    /// return (commitment, sealed certificate). Publish the sealed
    /// certificate (or just its digest) before the reveal window.
    pub fn commit_before_reveal(&self, salt: [u8; 32]) -> (Commitment, Self) {
        let cm = Commitment::commit(salt, self);
        (cm, self.sealed(cm.digest))
    }

    /// Reveal check for a sealed certificate: do the private `salt` and
    /// the base certificate reproduce the digest this certificate was
    /// sealed with? The base certificate must be the *unsealed* one (a
    /// sealed copy re-encodes with the digest flag and never matches).
    pub fn reveal_matches(sealed: &EvidenceCert, salt: &[u8; 32], base: &EvidenceCert) -> bool {
        match sealed.commitment {
            Some(d) => Commitment::verify_with(salt, &d, base),
            None => false,
        }
    }
}

impl Row for EvidenceCert {
    fn encode<S: Sink>(&self, out: &mut S) {
        self.encode_base(out);
        match self.commitment {
            Some(d) => {
                out.put(&[1u8]);
                out.put(&d);
            }
            None => out.put(&[0u8]),
        }
    }
}

// ---------------------------------------------------------------------------
// fleet-evidence bridge (published crate, MIT, canonical-tape-compatible).
// ---------------------------------------------------------------------------

#[cfg(feature = "fleet-evidence")]
mod bridge {
    use super::*;

    /// The rule id recorded on guarded certificates: the validity lemma
    /// that licenses the guard → floor → clamp pipeline.
    pub const GUARD_RULE: &str =
        "guard-order/Theorem-1 (fleet-handoff guard-order-lemma-proof.md, experiment 5551319)";

    /// An e-value as an exact `Value`, refusing (never approximating)
    /// when the magnitude or form will not fit the rational fields.
    pub fn evalue_to_value(e: &fleet_evidence::EValue) -> Option<Value> {
        // ln == -inf means E = 0 exactly, representable.
        if e.ln() == f64::NEG_INFINITY {
            return Some(Value::int(0));
        }
        value_from_f64_exact(e.value())
    }

    /// Certificate an external e-value on the reserved `"evidence"` kind.
    ///
    /// `policy` records the quantisation the value travelled through;
    /// validity claims then follow [`RoundingPolicy::validity_supported`].
    /// Returns `None` when the bound cannot be stated exactly.
    pub fn evalue_cert(
        e: &fleet_evidence::EValue,
        subject: &'static str,
        provenance: Provenance,
        policy: RoundingPolicy,
    ) -> Option<EvidenceCert> {
        EvidenceCert::new(evalue_to_value(e)?, subject, provenance, policy).into()
    }

    /// Bet-capped e-value certificate: applies `EValue::guarded`
    /// (`(1-eps)e + eps`, log-space; `e = 0` maps to `eps` up to the
    /// crate's documented f64 exp/ln round-trip tolerance) and stamps
    /// the guard-order rule and the declared `eps` on the certificate.
    ///
    /// The eps recorded on the certificate is the declared rational
    /// (e.g. 0.01 → 1/100's nearest `f64` converted exactly); the guarded
    /// arithmetic ran on `f64` inside the published crate.
    /// The lemma's condition is `c <= eps` for any clamp; this path
    /// clamps at the guard floor, so it is licensed directly.
    pub fn guarded_evalue_cert(
        e: fleet_evidence::EValue,
        eps: f64,
        subject: &'static str,
        provenance: Provenance,
    ) -> Result<EvidenceCert, fleet_evidence::Error> {
        let g = e.guarded(eps)?;
        let mut c = evalue_cert(&g, subject, provenance, RoundingPolicy::Identity)
            .ok_or(fleet_evidence::Error::InvalidEValue { value: eps })?;
        c.cert.rule = Some(GUARD_RULE);
        c.guard_eps = value_from_f64_exact(eps);
        Ok(c)
    }

    /// The J3 verdict map, monitor side:
    ///
    /// | fleet-evidence `Monitor` | honest-core `Verdict` | why |
    /// |---|---|---|
    /// | `Reject { at }` | `Accept` | threshold `1/alpha` crossed at a named look; Ville bounds the peek-anytime error |
    /// | `Continue` | `Inconclusive` | the procedure looked and the bound has not been reached — never reported as acceptance, never refused |
    /// | input absent / tape unreadable | `CouldNotLook` | fleet doctrine: absent signal is not consent |
    pub fn verdict_from_monitor(v: fleet_evidence::Verdict) -> crate::Verdict {
        match v {
            fleet_evidence::Verdict::Reject { .. } => crate::Verdict::Accept,
            fleet_evidence::Verdict::Continue => crate::Verdict::Inconclusive,
        }
    }

    /// One-step evidence verdict at level `alpha`: `Accept` when the
    /// e-value reaches Ville's threshold `1/alpha`, else
    /// `REFUSE-EVIDENCE` carrying the certificate that shows the
    /// shortfall (the closed vocabulary's `Refusal::Evidence` finally
    /// has its producer).
    pub fn evidence_verdict(
        e: fleet_evidence::EValue,
        alpha: f64,
        subject: &'static str,
        provenance: Provenance,
    ) -> Result<crate::Verdict, fleet_evidence::Error> {
        if e.rejects(alpha)? {
            return Ok(crate::Verdict::Accept);
        }
        match evalue_cert(&e, subject, provenance, RoundingPolicy::Identity) {
            Some(c) => Ok(crate::Verdict::refuse_with(Refusal::Evidence, c.cert)),
            // magnitude not exactly statable: say so, do not approximate
            None => Ok(crate::Verdict::CouldNotLook),
        }
    }

    use crate::verdict::Refusal;
}

#[cfg(feature = "fleet-evidence")]
pub use bridge::{
    evalue_cert, evalue_to_value, evidence_verdict, guarded_evalue_cert, verdict_from_monitor,
    GUARD_RULE,
};
