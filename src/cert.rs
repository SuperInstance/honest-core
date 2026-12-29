//! Typed certificates: bounds that are never summed.
//!
//! A certificate states one bound in one unit about one kind of quantity:
//! a quantisation error, a gate statistic's measurement error, a ledger
//! margin, an age, an evidence level. Bounds of different kinds are in
//! different units, so the type has no `Add`; a claim that needs a combined
//! bound must name a [`Rule`], and the result is a new certificate that
//! carries the rule's id.
//!
//! ```compile_fail
//! use honest_core::{Cert, Value};
//! let a = Cert::new("snap", "rad", Value::int(1));
//! let b = Cert::new("gate", "luma", Value::int(2));
//! let _ = a + b; // no Add: certificates are never summed
//! ```

/// An exact rational bound `num / den`, `den > 0`, kept in lowest terms so
/// equal values are equal field by field (and hash alike).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Value {
    num: i64,
    den: u64,
}

const fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

impl PartialOrd for Value {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Value {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        let l = self.num as i128 * other.den as i128;
        let r = other.num as i128 * self.den as i128;
        l.cmp(&r)
    }
}

impl Value {
    /// `num / den` in lowest terms; `None` if `den == 0`.
    pub const fn ratio(num: i64, den: u64) -> Option<Self> {
        if den == 0 {
            return None;
        }
        let g = gcd(num.unsigned_abs(), den);
        // g >= 1 because den >= 1, and g divides |num| exactly, so the
        // quotient's magnitude is at most |num| and fits back in i64.
        let num = ((num as i128) / (g as i128)) as i64;
        Some(Self { num, den: den / g })
    }

    /// An integer.
    pub const fn int(n: i64) -> Self {
        Self { num: n, den: 1 }
    }

    /// A Q16 fixed-point number `q / 2^16`.
    pub const fn q16(q: i64) -> Self {
        match Self::ratio(q, 1 << 16) {
            Some(v) => v,
            None => Self::int(0), // unreachable: the denominator is not zero
        }
    }

    /// Numerator.
    pub const fn num(&self) -> i64 {
        self.num
    }

    /// Denominator (> 0).
    pub const fn den(&self) -> u64 {
        self.den
    }

    /// The nearest `f64`, for display only.
    pub fn to_f64(&self) -> f64 {
        self.num as f64 / self.den as f64
    }
}

/// A typed bound. `kind` names the quantity (`"honest-silence/gate-eps"`),
/// `unit` its unit (`"q16-log2"`, `"us"`, `"bytes"`), `rule` the composition
/// rule that produced it, if any.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Cert {
    /// What quantity is bounded.
    pub kind: &'static str,
    /// The bound's unit.
    pub unit: &'static str,
    /// The bound.
    pub bound: Value,
    /// The composition rule that produced it (`None` for a measured one).
    pub rule: Option<&'static str>,
}

impl Cert {
    /// A certificate stated directly (not composed).
    pub const fn new(kind: &'static str, unit: &'static str, bound: Value) -> Self {
        Self {
            kind,
            unit,
            bound,
            rule: None,
        }
    }
}

/// A declared way to combine certificates of named kinds into a new one.
#[derive(Clone, Copy, Debug)]
pub struct Rule {
    /// The rule's id, carried by every certificate it produces.
    pub id: &'static str,
    /// The kinds it takes, in order.
    pub inputs: &'static [&'static str],
    /// The kind it produces.
    pub output_kind: &'static str,
    /// The unit it produces.
    pub output_unit: &'static str,
    /// The arithmetic; `None` means the inputs do not compose (overflow,
    /// out of domain).
    pub combine: fn(&[Value]) -> Option<Value>,
}

/// Why a [`Rule`] refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ComposeError {
    /// Wrong number of certificates.
    Arity,
    /// Certificate at this position is not of the declared kind.
    Kind(usize),
    /// The rule's arithmetic refused the values.
    Domain,
}

impl core::fmt::Display for ComposeError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Arity => f.write_str("wrong number of certificates for the rule"),
            Self::Kind(i) => write!(f, "certificate {i} is not of the rule's declared kind"),
            Self::Domain => f.write_str("the rule's arithmetic refused these values"),
        }
    }
}

#[cfg(feature = "std")]
impl std::error::Error for ComposeError {}

impl Rule {
    /// Apply the rule. At most 16 inputs.
    pub fn apply(&self, certs: &[Cert]) -> Result<Cert, ComposeError> {
        if certs.len() != self.inputs.len() || certs.len() > 16 {
            return Err(ComposeError::Arity);
        }
        let mut vals = [Value::int(0); 16];
        for (i, (c, k)) in certs.iter().zip(self.inputs).enumerate() {
            if c.kind != *k {
                return Err(ComposeError::Kind(i));
            }
            vals[i] = c.bound;
        }
        let bound = (self.combine)(&vals[..certs.len()]).ok_or(ComposeError::Domain)?;
        Ok(Cert {
            kind: self.output_kind,
            unit: self.output_unit,
            bound,
            rule: Some(self.id),
        })
    }
}
