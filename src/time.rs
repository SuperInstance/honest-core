//! Time that stays on its own clock.
//!
//! Every reading of time belongs to one clock: a simulation's fixed-step
//! tick counter, a receiver's monotonic clock, a sensor's own counter, an
//! army's watch. Two readings on different clocks are not comparable until
//! someone declares how the clocks relate, so [`Stamp::since`] returns
//! `None` across clocks instead of a number that looks meaningful.
//!
//! The same types serve simulated and real inputs: a simulation stamps with
//! its tick clock, a live feed with the receiver's monotonic clock. Units are
//! the clock's own (ticks, microseconds, seconds); the core never converts.

/// Which clock a reading belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ClockId(pub u32);

/// A reading on one clock, in that clock's integer units.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Stamp {
    /// The clock that produced the reading.
    pub clock: ClockId,
    /// The reading, in the clock's units.
    pub at: i64,
}

impl Stamp {
    /// A reading `at` on `clock`.
    pub const fn new(clock: ClockId, at: i64) -> Self {
        Self { clock, at }
    }

    /// `self − earlier` in the clock's units, or `None` if the two readings
    /// are on different clocks or the difference overflows.
    pub fn since(self, earlier: Stamp) -> Option<i64> {
        if self.clock != earlier.clock {
            return None;
        }
        self.at.checked_sub(earlier.at)
    }

    /// Whether `self` is strictly before `other`; `None` across clocks.
    pub fn before(self, other: Stamp) -> Option<bool> {
        (self.clock == other.clock).then_some(self.at < other.at)
    }
}

/// An honest time: an interval `[lo, hi]` on one clock with `lo < hi`.
///
/// A point is refused. A sourced time is never exact, and a window that
/// pretends to be a point hides the very uncertainty a reader needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Window {
    clock: ClockId,
    lo: i64,
    hi: i64,
}

/// A window that is a point or inverted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NotAWindow;

impl core::fmt::Display for NotAWindow {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("a window needs latest > earliest")
    }
}

#[cfg(feature = "std")]
impl std::error::Error for NotAWindow {}

impl Window {
    /// `[lo, hi]` on `clock`; refuses `hi <= lo`.
    pub fn new(clock: ClockId, lo: i64, hi: i64) -> Result<Self, NotAWindow> {
        if hi > lo {
            Ok(Self { clock, lo, hi })
        } else {
            Err(NotAWindow)
        }
    }

    /// The clock.
    pub fn clock(&self) -> ClockId {
        self.clock
    }

    /// Earliest.
    pub fn lo(&self) -> i64 {
        self.lo
    }

    /// Latest.
    pub fn hi(&self) -> i64 {
        self.hi
    }

    /// Whether a reading on the same clock lies inside; `None` across clocks.
    pub fn contains(&self, s: Stamp) -> Option<bool> {
        (s.clock == self.clock).then_some(self.lo <= s.at && s.at <= self.hi)
    }
}
