//! Where a claim comes from.
//!
//! Every claim in the family carries one of four labels, so a number from a
//! drawing or a simulation can never pass as a measurement:
//!
//! | Label | Meaning |
//! |---|---|
//! | `DRAWN` | authored by hand: a declared value, a sketch, a script line |
//! | `SIMULATED` | computed by a model or simulation from declared inputs |
//! | `SHADOWED` | computed live beside a real system on its real inputs, without acting (shadow mode) |
//! | `REAL` | measured from, or acted on, the real world |
//!
//! The labels are ordered from least to most real. A claim derived from
//! several inputs takes the **least** real of them ([`Provenance::weakest`]):
//! a real reading combined with a drawn constant is drawn.

/// The provenance of a claim, ordered from least to most real.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Provenance {
    /// Authored by hand.
    Drawn,
    /// Computed by a simulation or model.
    Simulated,
    /// Computed live on real inputs without acting.
    Shadowed,
    /// Measured from, or acted on, the real world.
    Real,
}

impl Provenance {
    /// Stable wire code.
    pub const fn code(self) -> &'static str {
        match self {
            Self::Drawn => "DRAWN",
            Self::Simulated => "SIMULATED",
            Self::Shadowed => "SHADOWED",
            Self::Real => "REAL",
        }
    }

    /// All four, least real first.
    pub const ALL: [Provenance; 4] = [Self::Drawn, Self::Simulated, Self::Shadowed, Self::Real];

    /// Parse a wire code.
    pub fn from_code(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.code() == s)
    }

    /// The provenance of something derived from both: the less real one.
    pub fn weakest(self, other: Self) -> Self {
        core::cmp::min(self, other)
    }

    /// The provenance of something derived from all of `inputs`; `None` if
    /// there are none (a claim from nothing has no provenance to inherit).
    pub fn of_inputs<I: IntoIterator<Item = Provenance>>(inputs: I) -> Option<Self> {
        inputs.into_iter().min()
    }
}

/// A value with its provenance. The label cannot be dropped silently:
/// reading the value without it needs [`Claim::into_parts`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Claim<T> {
    value: T,
    provenance: Provenance,
}

impl<T> Claim<T> {
    /// Label a value.
    pub const fn new(value: T, provenance: Provenance) -> Self {
        Self { value, provenance }
    }

    /// The label.
    pub const fn provenance(&self) -> Provenance {
        self.provenance
    }

    /// The value, by reference.
    pub const fn value(&self) -> &T {
        &self.value
    }

    /// Both parts.
    pub fn into_parts(self) -> (T, Provenance) {
        (self.value, self.provenance)
    }

    /// Derive a new claim from this one and another: the function's result,
    /// labelled with the less real of the two.
    pub fn zip_with<U, V, F: FnOnce(T, U) -> V>(self, other: Claim<U>, f: F) -> Claim<V> {
        let p = self.provenance.weakest(other.provenance);
        Claim::new(f(self.value, other.value), p)
    }

    /// Transform the value; the label is kept.
    pub fn map<U, F: FnOnce(T) -> U>(self, f: F) -> Claim<U> {
        Claim::new(f(self.value), self.provenance)
    }
}
