//! Verdicts and the closed refusal vocabulary.
//!
//! Every refusal in the family is computed from ledger, geometry, timing or
//! evidence arithmetic and names which of these it is. Adding a kind is a
//! new minor version of this crate, never an ad-hoc string, so every block
//! that reads verdicts can match on all of them.

use crate::cert::Cert;

/// Why something was refused.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Refusal {
    /// Evidence older than its staleness bound.
    Stale,
    /// The spend would exceed the class's usable headroom.
    Budget,
    /// Declared infeasible under any state (over capacity, over a per-item cap).
    Infeasible,
    /// Not enough evidence: an e-value below its threshold.
    Evidence,
    /// The input does not decode or violates a declared format rule.
    Malformed,
    /// Declared constraints contradict each other.
    Inconsistent,
    /// An orientation that cannot be expressed exactly.
    Orientation,
    /// A configuration change that would breach a declared horizon.
    Delta,
    /// A claim that rests on no certificate (for example "no change"
    /// about a stream that is not reporting).
    UncertifiedClaim,
    /// An act above the actor's autonomy rung.
    Rung,
}

impl Refusal {
    /// The stable wire code, used in rows, JSON and the Python bindings.
    pub const fn code(self) -> &'static str {
        match self {
            Self::Stale => "REFUSE-STALE",
            Self::Budget => "REFUSE-BUDGET",
            Self::Infeasible => "REFUSE-INFEASIBLE",
            Self::Evidence => "REFUSE-EVIDENCE",
            Self::Malformed => "REFUSE-MALFORMED",
            Self::Inconsistent => "REFUSE-INCONSISTENT",
            Self::Orientation => "REFUSE-ORIENTATION",
            Self::Delta => "REFUSE-DELTA",
            Self::UncertifiedClaim => "REFUSE-UNCERTIFIED-CLAIM",
            Self::Rung => "REFUSE-RUNG",
        }
    }

    /// Every kind, in code order.
    pub const ALL: [Refusal; 10] = [
        Self::Stale,
        Self::Budget,
        Self::Infeasible,
        Self::Evidence,
        Self::Malformed,
        Self::Inconsistent,
        Self::Orientation,
        Self::Delta,
        Self::UncertifiedClaim,
        Self::Rung,
    ];

    /// Parse a wire code.
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|r| r.code() == code)
    }
}

impl core::fmt::Display for Refusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.code())
    }
}

/// A decision with its reason.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Verdict {
    /// Accepted.
    Accept,
    /// Refused, with the kind and, where the arithmetic has one, the
    /// certificate that shows why.
    Refuse {
        /// Which refusal.
        why: Refusal,
        /// The bound that decided it.
        cert: Option<Cert>,
    },
    /// The procedure looked and could not decide (for example a statistic
    /// inside its own error band). Never reported as acceptance.
    Inconclusive,
    /// The procedure could not look at all: the input it needs was absent,
    /// unreachable or not reporting. Neither a pass nor a fail, and never
    /// merged with either.
    CouldNotLook,
}

impl Verdict {
    /// A refusal without a certificate.
    pub const fn refuse(why: Refusal) -> Self {
        Self::Refuse { why, cert: None }
    }

    /// A refusal with the certificate that decided it.
    pub const fn refuse_with(why: Refusal, cert: Cert) -> Self {
        Self::Refuse {
            why,
            cert: Some(cert),
        }
    }

    /// Whether this is an acceptance.
    pub const fn accepted(&self) -> bool {
        matches!(self, Self::Accept)
    }

    /// The refusal kind, if refused.
    pub const fn refusal(&self) -> Option<Refusal> {
        match self {
            Self::Refuse { why, .. } => Some(*why),
            _ => None,
        }
    }

    /// The stable wire code: `ACCEPT`, `INCONCLUSIVE`, `COULD-NOT-LOOK` or
    /// the refusal code.
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Accept => "ACCEPT",
            Self::Inconclusive => "INCONCLUSIVE",
            Self::CouldNotLook => "COULD-NOT-LOOK",
            Self::Refuse { why, .. } => why.code(),
        }
    }
}
