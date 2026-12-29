//! Places, seats and NPC autonomy: the stage as a MUD the engineers build
//! (reverse-actualization harness, notes 035 and 036).
//!
//! - **Rooms are addresses.** Every beat happens somewhere with a name: an
//!   [`Address`] like `cs/hq/cashtown`. A device or a sensor is a room too.
//! - **Equipment carries its manual**, and talk about it stays beside it.
//! - **Talk stays where it was asked.** A line said in a room is seen only by
//!   seats in that room, publicly or whispered to them; director lines are
//!   seen by no seat ([`visible_to`], the stage's W1 rule).
//! - **NPCs stand on an autonomy ladder** ([`Autonomy`]): a rung is a promise
//!   about what the NPC may *start*, not how clever it is.
//! - **Seats say who holds them** ([`HeldBy`]), and rooms what feeds them:
//!   the harness's `Sim`, `Mixed` and `Real` sources map onto
//!   [`Provenance`](crate::Provenance) as `SIMULATED`, the least real of the
//!   room's feeds, and `REAL`.

/// A room address: non-empty `/`-separated segments of `[a-z0-9._-]`, no
/// empty segment, at most 255 bytes. `cs/hq/cashtown`, `thor/cam-0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Address<'a>(&'a str);

/// An address that breaks the rules.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BadAddress;

impl core::fmt::Display for BadAddress {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("an address is non-empty segments of [a-z0-9._-] joined by '/'")
    }
}

#[cfg(feature = "std")]
impl std::error::Error for BadAddress {}

impl<'a> Address<'a> {
    /// Validate an address.
    pub fn new(s: &'a str) -> Result<Self, BadAddress> {
        if s.is_empty() || s.len() > 255 {
            return Err(BadAddress);
        }
        for seg in s.split('/') {
            if seg.is_empty()
                || !seg
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"._-".contains(&b))
            {
                return Err(BadAddress);
            }
        }
        Ok(Self(s))
    }

    /// The address text.
    pub const fn as_str(&self) -> &'a str {
        self.0
    }

    /// Whether `self` is `other` or inside it (`cs/hq/cashtown` is inside `cs/hq`).
    pub fn within(&self, other: &Address<'_>) -> bool {
        self.0 == other.0
            || (self.0.len() > other.0.len()
                && self.0.starts_with(other.0)
                && self.0.as_bytes()[other.0.len()] == b'/')
    }
}

/// Who may see a line said in a room.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Visibility<'a> {
    /// Everyone in the room.
    Room,
    /// One seat in the room (a whisper).
    Seat(&'a str),
    /// The director only: no seat sees it.
    Director,
}

/// W1: whether `seat`, standing in `seat_room`, may see a line said in
/// `line_room` with `vis`. Talk stays in the room where it was said.
pub fn visible_to(
    line_room: &Address<'_>,
    vis: Visibility<'_>,
    seat: &str,
    seat_room: &Address<'_>,
) -> bool {
    if line_room != seat_room {
        return false;
    }
    match vis {
        Visibility::Room => true,
        Visibility::Seat(s) => s == seat,
        Visibility::Director => false,
    }
}

/// Who holds a seat.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum HeldBy {
    /// Nobody: the seat is open.
    Empty,
    /// Replayed lines or a fixed script.
    Script,
    /// A model.
    Model,
    /// A person.
    Person,
}

impl HeldBy {
    /// Stable wire code.
    pub const fn code(self) -> &'static str {
        match self {
            Self::Empty => "empty",
            Self::Script => "script",
            Self::Model => "model",
            Self::Person => "person",
        }
    }
}

/// What an NPC is about to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Act {
    /// Answer or act because someone used its equipment or spoke to it.
    Respond,
    /// Begin something nobody asked for, inside its own room.
    Start,
    /// Leave its room or act in another one.
    LeaveRoom,
}

/// The autonomy ladder, lowest first. A rung promises what the NPC may start.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Autonomy {
    /// Speaks only when its equipment is used; no memory. (A courier who
    /// carries one message when handed it: it moves only when used.)
    Fixture,
    /// Answers in its room and knows its regular clients; never leaves,
    /// never starts.
    Shopkeeper,
    /// Keeps its room, notices who passes, may start small talk; acts only
    /// inside its room.
    Guard,
    /// Walks a greenhorn, agent or person, through the rooms and their
    /// manuals until they can work alone.
    Tutor,
    /// Acts in the fiction on its own judgement, across rooms.
    Officer,
}

impl Autonomy {
    /// Stable wire code (the harness's rung names).
    pub const fn code(self) -> &'static str {
        match self {
            Self::Fixture => "fixture",
            Self::Shopkeeper => "shopkeeper",
            Self::Guard => "guard",
            Self::Tutor => "tutor",
            Self::Officer => "officer",
        }
    }

    /// All rungs, lowest first.
    pub const ALL: [Autonomy; 5] = [
        Self::Fixture,
        Self::Shopkeeper,
        Self::Guard,
        Self::Tutor,
        Self::Officer,
    ];

    /// Parse a rung name.
    pub fn from_code(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|a| a.code() == s)
    }

    /// Whether the rung permits `act`. `prompted` says whether someone used
    /// the NPC's equipment or spoke to it first.
    ///
    /// | rung | respond | start (in room) | leave room |
    /// |---|---|---|---|
    /// | fixture | when prompted | never | when prompted (carries what it was handed) |
    /// | shopkeeper | when prompted | never | never |
    /// | guard | when prompted | yes | never |
    /// | tutor | yes | yes | yes |
    /// | officer | yes | yes | yes |
    pub const fn permits(self, act: Act, prompted: bool) -> bool {
        match (self, act) {
            (Self::Tutor | Self::Officer, _) => true,
            (Self::Guard, Act::Start) => true,
            (_, Act::Start) => false,
            (Self::Fixture, Act::LeaveRoom) => prompted,
            (_, Act::LeaveRoom) => false,
            (_, Act::Respond) => prompted,
        }
    }

    /// `ACCEPT` if permitted, else `REFUSE-RUNG`.
    pub const fn check(self, act: Act, prompted: bool) -> crate::Verdict {
        if self.permits(act, prompted) {
            crate::Verdict::Accept
        } else {
            crate::Verdict::refuse(crate::Refusal::Rung)
        }
    }
}
