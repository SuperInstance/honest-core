//! # honest-core
//!
//! The shared studs of a family of small building blocks (`e-fixed`,
//! `honest-silence`, `actor-clocks`, and the ones not built yet). Each block
//! is useful alone; they mesh because they agree on seven things:
//!
//! | Stud | Type | Rule it carries |
//! |---|---|---|
//! | time | [`Stamp`], [`Window`], [`ClockId`] | a reading belongs to one clock; readings on different clocks do not compare; a sourced time is a window, never a point |
//! | bounds | [`Cert`], [`Value`], [`Rule`] | certificates are typed and never summed; combining needs a named rule |
//! | decisions | [`Verdict`], [`Refusal`], [`Admission`] | [`Verdict`] stays four outcomes, never merged: accept, refuse (from a closed vocabulary with stable wire codes), inconclusive, or could not look. [`Admission`] adds a partial admission that names the admitted portion, the refused portion, and the refusal kind; a partial admission is never an acceptance |
//! | provenance | [`Provenance`], [`Claim`] | every claim is DRAWN, SIMULATED, SHADOWED or REAL; a derived claim takes the least real of its inputs |
//! | places | [`Address`], [`Visibility`], [`Autonomy`], [`HeldBy`] | rooms are addresses; talk stays in the room it was said in; an NPC's rung says what it may start |
//! | records | [`Chain`], [`Row`], [`Anchor`] | every row lands on one domain-separated SHA-256 chain |
//! | checking | [`Verifier`], [`flip_campaign`] | a verifier names the first bad record; a single flipped bit is reported where it is |
//!
//! The same types serve a simulation (stamped with its tick clock) and a
//! live sensor feed (stamped with the receiver's monotonic clock), so a block
//! built against a simulation runs unchanged on real inputs.
//!
//! `no_std`, no allocation, no dependencies. The `std` feature adds
//! `std::error::Error` impls.
//!
//! ```
//! use honest_core::{Anchor, Chain, Outcome, Verifier};
//!
//! let genesis = b"declared constraints";
//! let mut chain = Chain::new(b"demo", genesis);
//! chain.append(b"row one");
//! chain.append(b"row two");
//! let anchor: Anchor = chain.anchor(); // read out of band
//!
//! let mut v = Verifier::new(b"demo", genesis, Some(&anchor)).unwrap();
//! v.push(b"row one", None, true).unwrap();
//! v.push(b"row two", None, true).unwrap();
//! assert_eq!(v.finish(), Ok(Outcome::Anchored { records: 2 }));
//! ```
#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[cfg(feature = "std")]
extern crate std;

pub mod admission;
pub mod cert;
pub mod chain;
pub mod locus;
pub mod place;
pub mod provenance;
pub mod sha256;
pub mod time;
pub mod verdict;

pub use admission::{Admission, PartialFault};
pub use cert::{Cert, ComposeError, Rule, Value};
pub use chain::{
    flip_campaign, genesis_head, next_head, Anchor, CampaignMiss, Chain, Fault, FaultKind, Outcome,
    Row, Sink, Verifier,
};
pub use locus::{CertRow, WhereMeasured};
pub use place::{visible_to, Act, Address, Autonomy, BadAddress, HeldBy, Visibility};
pub use provenance::{Claim, Provenance};
pub use sha256::{Digest, Sha256};
pub use time::{ClockId, NotAWindow, Stamp, Window};
pub use verdict::{Refusal, Verdict};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
pub struct ReadmeDoctests;
