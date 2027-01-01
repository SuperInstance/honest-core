//! Partial admission, kept off [`Verdict`] so the published four outcomes
//! stay exhaustive.
//!
//! `Verdict` is matched exhaustively by published consumers. A fifth
//! variant, or marking that enum `#[non_exhaustive]`, would stop those
//! matches from compiling. [`Admission`] is the additive layer: a decided
//! verdict, or a partial admission that names what was admitted, what was
//! refused, and why the refused portion was refused.
//!
//! A partial admission is never an acceptance. It does not collapse into
//! `Accept`, and it does not collapse into a bare refusal.

use crate::cert::{Cert, Value};
use crate::verdict::{Refusal, Verdict};

/// Why a partial admission, or a claimed code, was refused.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PartialFault {
    /// A partial admission was claimed as `ACCEPT`.
    ClaimedAsAccept,
    /// The claimed code is not this admission's code.
    CodeMismatch,
    /// A portion certificate has an empty kind.
    EmptyKind,
    /// A portion certificate has an empty unit.
    EmptyUnit,
    /// The admitted bound is not strictly greater than zero.
    NonPositiveAdmitted,
    /// The refused bound is not strictly greater than zero.
    NonPositiveRefused,
    /// The admitted certificate and the refused certificate are equal, so
    /// the split is not named.
    PortionsNotDistinct,
}

impl core::fmt::Display for PartialFault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::ClaimedAsAccept => "a partial admission is not ACCEPT",
            Self::CodeMismatch => "claimed code does not match the admission",
            Self::EmptyKind => "a partial portion has an empty kind",
            Self::EmptyUnit => "a partial portion has an empty unit",
            Self::NonPositiveAdmitted => "the admitted portion is not positive",
            Self::NonPositiveRefused => "the refused portion is not positive",
            Self::PortionsNotDistinct => {
                "the admitted and refused portions are the same certificate"
            }
        })
    }
}

#[cfg(feature = "std")]
impl std::error::Error for PartialFault {}

/// A decision: one of the four published verdicts, or a partial admission.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Admission {
    /// One of the four outcomes published since 0.1.0. Meanings and wire
    /// codes are unchanged.
    Decided(Verdict),
    /// Part of the request was admitted and part was refused.
    ///
    /// Both portions are named. `why` is the refusal kind of the refused
    /// portion. This is not `Verdict::Accept`, and it is not a silent
    /// `Verdict::Refuse`.
    PartiallyAdmitted {
        /// What was admitted.
        admitted: Cert,
        /// What was refused.
        refused: Cert,
        /// Why the refused portion was refused.
        why: Refusal,
    },
}

impl Admission {
    /// Wrap one of the four published verdicts.
    pub const fn decided(verdict: Verdict) -> Self {
        Self::Decided(verdict)
    }

    /// A partial admission, or `None` if the portions do not name a split.
    pub fn partial(admitted: Cert, refused: Cert, why: Refusal) -> Option<Self> {
        let admission = Self::PartiallyAdmitted {
            admitted,
            refused,
            why,
        };
        match admission.verify() {
            Ok(()) => Some(admission),
            Err(_) => None,
        }
    }

    /// Whether this is a full acceptance.
    ///
    /// True only for [`Admission::Decided`] of [`Verdict::Accept`]. A
    /// partial admission is never an acceptance.
    pub const fn accepted(&self) -> bool {
        matches!(self, Self::Decided(Verdict::Accept))
    }

    /// The published verdict, if this admission is one of the four.
    ///
    /// `None` for a partial admission. There is no collapse into `Accept`
    /// or into `Refuse`.
    pub const fn as_verdict(&self) -> Option<Verdict> {
        match self {
            Self::Decided(verdict) => Some(*verdict),
            Self::PartiallyAdmitted { .. } => None,
        }
    }

    /// The admitted portion, the refused portion, and the refusal kind,
    /// if this is a partial admission.
    pub const fn portions(&self) -> Option<(Cert, Cert, Refusal)> {
        match self {
            Self::PartiallyAdmitted {
                admitted,
                refused,
                why,
            } => Some((*admitted, *refused, *why)),
            Self::Decided(_) => None,
        }
    }

    /// The stable wire code.
    ///
    /// A decided verdict keeps its published code. A partial admission is
    /// `PARTIALLY-ADMITTED`, never `ACCEPT` and never only the refusal code.
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Decided(verdict) => verdict.code(),
            Self::PartiallyAdmitted { .. } => "PARTIALLY-ADMITTED",
        }
    }

    /// Re-check a partial admission. A decided verdict is left as it is.
    ///
    /// The enum fields are public, so a stored partial is checked here
    /// rather than trusted.
    pub fn verify(&self) -> Result<(), PartialFault> {
        match self {
            Self::Decided(_) => Ok(()),
            Self::PartiallyAdmitted {
                admitted, refused, ..
            } => check_portions(admitted, refused),
        }
    }

    /// Check a claimed wire code against this admission.
    ///
    /// A partial admission claimed as `ACCEPT` is [`PartialFault::ClaimedAsAccept`].
    /// Any other mismatch is [`PartialFault::CodeMismatch`]. A structurally
    /// forged partial fails [`Admission::verify`] first.
    pub fn verify_code(&self, claimed: &str) -> Result<(), PartialFault> {
        self.verify()?;
        if matches!(self, Self::PartiallyAdmitted { .. }) && claimed == "ACCEPT" {
            return Err(PartialFault::ClaimedAsAccept);
        }
        if claimed != self.code() {
            return Err(PartialFault::CodeMismatch);
        }
        Ok(())
    }

    /// Whether this admission verifies as a full acceptance.
    ///
    /// True only for `Decided(Accept)` whose code is `ACCEPT`. A partial
    /// admission returns false, including one whose claimed code is forged
    /// to `ACCEPT`.
    pub fn verifies_as_accept(&self) -> bool {
        self.accepted() && self.code() == "ACCEPT" && self.verify().is_ok()
    }
}

impl From<Verdict> for Admission {
    fn from(verdict: Verdict) -> Self {
        Self::Decided(verdict)
    }
}

fn check_portions(admitted: &Cert, refused: &Cert) -> Result<(), PartialFault> {
    if admitted.kind.is_empty() || refused.kind.is_empty() {
        return Err(PartialFault::EmptyKind);
    }
    if admitted.unit.is_empty() || refused.unit.is_empty() {
        return Err(PartialFault::EmptyUnit);
    }
    if admitted.bound <= Value::int(0) {
        return Err(PartialFault::NonPositiveAdmitted);
    }
    if refused.bound <= Value::int(0) {
        return Err(PartialFault::NonPositiveRefused);
    }
    if admitted == refused {
        return Err(PartialFault::PortionsNotDistinct);
    }
    Ok(())
}
