# honest-core

The shared studs of a family of small building blocks. Each block is useful
alone; blocks mesh because they agree on seven things, all defined here:

| Stud | Types | The rule it carries |
|---|---|---|
| time | `Stamp`, `Window`, `ClockId` | A reading belongs to one clock. Readings on different clocks do not compare (`since` returns `None`). A sourced time is a window, never a point. |
| bounds | `Cert`, `Value`, `Rule` | Certificates are typed (kind, unit, exact rational bound) and have no `+`. Combining them needs a named `Rule`, and the result carries the rule's id. |
| decisions | `Verdict`, `Refusal`, `Admission` | `Verdict` stays four outcomes, never merged: accept, refuse, inconclusive (looked, could not decide), could not look. Refusals come from a closed set with stable wire codes. `Admission` adds a partial admission: the admitted portion, the refused portion, and why that portion was refused. A partial admission is never an acceptance. |
| provenance | `Provenance`, `Claim` | Every claim is `DRAWN`, `SIMULATED`, `SHADOWED` or `REAL`. A claim derived from several takes the least real. |
| places | `Address`, `Visibility`, `Autonomy`, `HeldBy` | Rooms are addresses; talk stays in the room it was said in (W1); an NPC's rung on the fixture-shopkeeper-guard-tutor-officer ladder says what it may start (`REFUSE-RUNG` otherwise); a seat says who holds it. |
| records | `Chain`, `Row`, `Anchor` | Every row lands on one domain-separated SHA-256 chain. |
| checking | `Verifier`, `flip_campaign` | A verifier trusts only the anchor, recomputes everything else, and names the first bad record. One flipped bit is reported at the record that holds it. |

`no_std`, no allocation, no dependencies, MSRV 1.70. Feature `std` adds
`std::error::Error` impls.

## Example

```rust
use honest_core::{Anchor, Chain, Claim, Outcome, Provenance, Refusal, Verdict, Verifier};

// a block writes rows onto a chain and hands out the anchor
let genesis = b"declared constraints v1";
let mut chain = Chain::new(b"demo", genesis);
chain.append(b"row 1");
chain.append(b"row 2");
let anchor: Anchor = chain.anchor();

// a third party recomputes from the genesis and rows, trusting only the anchor
let mut v = Verifier::new(b"demo", genesis, Some(&anchor)).unwrap();
v.push(b"row 1", None, true).unwrap();
let bad = v.push(b"row 2 (edited)", None, true).and_then(|_| v.clone().finish());
assert!(bad.is_err());

// decisions and claims use one vocabulary across blocks
let refused = Verdict::refuse(Refusal::Stale);
assert_eq!(refused.code(), "REFUSE-STALE");
assert_eq!(Verdict::CouldNotLook.code(), "COULD-NOT-LOOK");

// a partial admission names both portions; it is not an acceptance
use honest_core::{Admission, Cert, Value};
let partial = Admission::partial(
    Cert::new("budget-meter/charged", "quanta", Value::int(100)),
    Cert::new("budget-meter/overspend", "quanta", Value::int(100)),
    Refusal::Budget,
)
.unwrap();
assert_eq!(partial.code(), "PARTIALLY-ADMITTED");
assert!(!partial.accepted());
assert_eq!(partial.as_verdict(), None);
let measured = Claim::new(21.5f32, Provenance::Real);
let modelled = Claim::new(0.5f32, Provenance::Simulated);
assert_eq!(measured.zip_with(modelled, |a, b| a + b).provenance(), Provenance::Simulated);

// an unanchored check says what it is
let mut v = Verifier::new(b"demo", genesis, None).unwrap();
v.push(b"row 1", None, true).unwrap();
assert_eq!(v.finish(), Ok(Outcome::Unanchored { records: 1 }));
```

## Proven against

- **SHA-256**: FIPS 180-4 examples and the NIST one-million-`a` vector.
- **Chain**: with domain `LCv0` the chain is byte for byte the paper 12
  ledger contract v0 chain. The tests replay that contract's pinned run
  (seed 1, 2,000 decisions) to its published head
  `c7324586…6575cb0e`, and a flip campaign (every bit of three whole record
  lines plus a stride through the rest, and every bit of the genesis) is
  reported at exactly the right sequence number.

## The family

| Block | What it adds | Studs it uses |
|---|---|---|
| [`e-fixed`](../e-fixed) | anytime-valid evidence in integer Q16, dominated by the true martingale | `Cert` (log2 wealth), `Verdict` (`REFUSE-EVIDENCE`) |
| [`honest-silence`](../honest-silence) | quiet versus dead: four stream states, receiver-clock liveness, beacon arithmetic, reach rings | `Stamp`, `Cert` (gate ε, age, reach), `Verdict` (`REFUSE-STALE`, `REFUSE-UNCERTIFIED-CLAIM`), `Claim` |
| [`actor-clocks`](../actor-clocks) | per-actor clocks with bounded offsets, sourced windows and orderings, exact integer STN, dice-free sampling | `ClockId`, `Window`, `Provenance`, `Verdict` (`REFUSE-INCONSISTENT`) |

Each block also ships a Python wheel built from the same Rust; verdicts,
certificates and provenance cross into Python as the same codes and
dictionary shapes (`SPEC.md` §6), so Python code can mix blocks too.

## Licence

MIT.
