# honest-core

The shared studs of a family of small building blocks: a handful of types that
let a block say what it knows about a value, on which clock, how real its source
was, and where the receipt is. Blocks that agree on these types snap together
without glue, and none of them can quietly turn "I could not look" into "all
clear".

![An honest quantity q = (K, c, ℓ, r) and the honest-core type that carries each part](docs/figures/studs.svg)

**What it is for.** You are building a component that decides things (accept a
spend, trust a sensor, compile a rule) and other components will read its
decisions. You want four mistakes to be impossible by construction: a reading on
one clock compared with a reading on another, two error bounds of different kinds
added together, a simulated number passed off as a measurement, and a log edited
without the edit being found. honest-core gives each of those a type, plus the
verifier that checks the log.

**What it is not.** It is not a decision procedure: 0.1 defines the four verdicts
but leaves the comparison that produces them to each block (the one in this
README is example code). It is not a signature scheme: a chain proves order and
integrity against an anchor read out of band, not who wrote it. See
[What this version does and does not do](#what-this-version-does-and-does-not-do).

Each block is useful alone; blocks mesh because they agree on seven things, all
defined here:

| Stud | Types | The rule it carries |
|---|---|---|
| time | `Stamp`, `Window`, `ClockId` | A reading belongs to one clock. Readings on different clocks do not compare (`since` returns `None`). A sourced time is a window, never a point. |
| bounds | `Cert`, `Value`, `Rule` | Certificates are typed (kind, unit, exact rational bound) and have no `+`. Combining them needs a named `Rule`, and the result carries the rule's id. |
| decisions | `Verdict`, `Refusal`, `Admission` | `Verdict` stays four outcomes, never merged: accept, refuse, inconclusive (looked, could not decide), could not look. Refusals come from a closed set with stable wire codes. `Admission` adds a partial admission: the admitted portion, the refused portion, and why that portion was refused. A partial admission is never an acceptance. |
| provenance | `Provenance`, `Claim` | Every claim is `DRAWN`, `SIMULATED`, `SHADOWED` or `REAL`. A claim derived from several takes the least real. |
| places | `Address`, `Visibility`, `Autonomy`, `HeldBy` | Rooms are addresses; talk stays in the room it was said in (W1); an NPC's rung on the fixture-shopkeeper-guard-tutor-officer ladder says what it may start (`REFUSE-RUNG` otherwise); a seat says who holds it. |
| records | `Chain`, `Row`, `Anchor` | Every row lands on one domain-separated SHA-256 chain. |
| checking | `Verifier`, `flip_campaign` | A verifier trusts only the anchor, recomputes everything else, and names the first bad record. One flipped bit is reported at the record that holds it when the log stores per-record heads (with the anchor alone, at the end of the log; see below). |

`no_std`, no allocation, no dependencies, MSRV 1.70. Feature `std` adds
`std::error::Error` impls.

## Example

```toml
[dependencies]
honest-core = "0.1"
```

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

The edited row is caught, but at the end of the log (sequence number 3 = N + 1),
not at record 2: this log stores no per-record heads, so only the anchor's final
head can disagree. [A chain names the bad record only if it stores its heads](#a-chain-names-the-bad-record-only-if-it-stores-its-heads)
explains why and measures it.

The Python wheel (`pip install honest-core`, built from the same Rust) exposes the
chain, the verifier and the vocabulary with the same codes; see `python/README.md`.

## The idea, from intuition to equations

### The intuition

A careful engineer never says "the cost is 87". They say "the cost is between 80
and 95, by the meter on the north line, read at 14:02 on that meter's own clock,
and here is the log entry". Each qualifier guards against a different mistake.
The interval stops a guess from being treated as a fact. The clock stops 14:02 on
one meter from being compared with 14:01 on another that runs fast. The source
stops a number from a spreadsheet model from being filed as a measurement. The
log entry lets anyone check, later, that nothing was changed.

When they have to decide ("is the cost under the limit of 100?"), the interval gives
one of four honest answers: certainly yes, certainly no, can't tell yet (the
interval straddles 100), or can't say anything (nobody read the meter). The last
two differ: a better meter fixes the third, only a new reading fixes the fourth.
honest-core is the vocabulary for that engineer.

### Definitions

These follow "The mathematics under the fleet" (2026-12-29), which names the
structure behind all the blocks.

- **Honest quantity.** A tuple q = (K, c, ℓ, r). K is a certified set of possible
  values (an interval of exact rationals here), or ⊥, meaning nobody looked. c is
  the clock K was certified on (`ClockId`, `Stamp`, `Window`). ℓ is a reality label
  (`Provenance`). r is the receipt: the record on a chain (`Chain`, `Anchor`).
  The crate carries each part as a type; it does not bundle them into one.
- **Certificate.** `Cert { kind, unit, bound, rule }`: one bound, in one unit,
  about one kind of quantity, with the `Rule` that produced it if it was combined.
  `Value` is an exact rational `num/den` in lowest terms, ordered by
  cross-multiplication in `i128`. Neither type has any arithmetic.
- **The four verdicts.** `Accept`, `Refuse { why, cert }`, `Inconclusive` (looked,
  could not decide) and `CouldNotLook` (the input was absent or unreachable), with
  stable wire codes `ACCEPT`, `REFUSE-*`, `INCONCLUSIVE`, `COULD-NOT-LOOK`.
- **Admission** (since 0.1.3). `Decided(Verdict)`, or `PartiallyAdmitted
  { admitted, refused, why }`: part of a request admitted, part refused, both parts
  named as certificates, with the refusal kind. Wire code `PARTIALLY-ADMITTED`.
- **Locus** (since 0.1.2). `WhereMeasured { channel, frame }` names where a bound
  was measured (`None` means "not per this index", never zero); `CertRow` encodes
  a certificate with its locus as one chain row (`HCERT1`), so the anchor binds
  both.
- **The three orders.** *Information*: q ⊑ q′ when K′ ⊆ K (q′ knows more); ⊥ is
  below everything. *Reality*: `DRAWN < SIMULATED < SHADOWED < REAL`. *Influence*:
  who may affect or see whom (rooms, seats, the autonomy ladder).
- **Chain.** h₀ = SHA256(domain ‖ "/genesis" ‖ genesis),
  hₙ = SHA256(domain ‖ "/record" ‖ hₙ₋₁ ‖ rowₙ). An `Anchor` is
  (SHA256(genesis), record count N, final head), read out of band.

### The honest order and its two laws

The comparison behind every decision is: is x certainly below y? For honest
quantities,

```text
compare(x, y) = COULD-NOT-LOOK   if K_x = ⊥ or K_y = ⊥, or the clocks differ
              = ACCEPT           if sup K_x <  inf K_y      (x certainly below y)
              = REFUSE           if inf K_x >= sup K_y      (x certainly not below y)
              = INCONCLUSIVE     otherwise                  (both are still possible)
```

The verdicts are ordered COULD-NOT-LOOK < INCONCLUSIVE < ACCEPT and
COULD-NOT-LOOK < INCONCLUSIVE < REFUSE, with ACCEPT and REFUSE incomparable.
INCONCLUSIVE sits above COULD-NOT-LOOK because it carries a certificate: more
precision can resolve it. COULD-NOT-LOOK is resolved only by a new look. The math
doc names this **the honest order**: Fishburn's interval order, with Kleene's
single "unknown" split in two by what would resolve it.

honest-core 0.1 does not ship `compare`: it ships the verdicts, `Value` and the
clocks, and each block writes its own comparison (the math doc proposes adding
this one in 0.2). Here it is, written over the crate's types (it compiles and runs
as a doctest):

```rust
use honest_core::{Cert, ClockId, Refusal, Value, Verdict};

/// A certified set [lo, hi] on one clock, or `None`: nobody looked.
#[derive(Clone, Copy)]
struct Honest {
    clock: ClockId,
    k: Option<(Value, Value)>,
}

/// The honest order: is x certainly below y?
fn compare(x: Honest, y: Honest) -> Verdict {
    let ((xl, xh), (yl, yh)) = match (x.k, y.k) {
        (Some(a), Some(b)) if x.clock == y.clock => (a, b),
        _ => return Verdict::CouldNotLook,
    };
    if xh < yl {
        Verdict::Accept
    } else if xl >= yh {
        Verdict::refuse_with(Refusal::Budget, Cert::new("example/cost-lo", "units", xl))
    } else {
        Verdict::Inconclusive
    }
}

let c = ClockId(1);
let set = |lo, hi| Honest { clock: c, k: Some((Value::int(lo), Value::int(hi))) };
let limit = set(100, 100);
assert_eq!(compare(set(80, 120), limit).code(), "INCONCLUSIVE");
assert_eq!(compare(set(84, 96), limit).code(), "ACCEPT"); // refined: moved up
assert_eq!(compare(set(104, 130), limit).code(), "REFUSE-BUDGET");
assert_eq!(compare(Honest { clock: c, k: None }, limit), Verdict::CouldNotLook);
assert_eq!(compare(Honest { clock: ClockId(2), ..set(60, 90) }, limit), Verdict::CouldNotLook);
```

![Seven certified sets for a cost against a limit of 100, with the verdict compare returned for each, and the order on verdicts with how 200,000 refinements moved them](docs/figures/honest-order.svg)

**Proposition 1 (monotone resolution).** If K′ₓ ⊆ Kₓ and K′ᵧ ⊆ Kᵧ (same clocks),
then compare(x′, y′) ≥ compare(x, y), and an ACCEPT or REFUSE stays exactly as it
was. *Status: proven; tested on 200,000 random refinements, 0 violations.*
Proof: shrinking Kₓ lowers or keeps sup Kₓ, shrinking Kᵧ raises or keeps inf Kᵧ,
so sup Kₓ < inf Kᵧ survives, and so does inf Kₓ ≥ sup Kᵧ. ⊥ is the bottom of the
information order, so anything refines it, and every verdict is at or above
COULD-NOT-LOOK. ∎

**Proposition 2 (soundness, and the cost of leaning).** If the true values lie in
their sets, ACCEPT implies x < y and REFUSE implies x ≥ y. Replacing either set by
any superset can turn ACCEPT or REFUSE into INCONCLUSIVE, never into the other.
*Status: proven; tested on 720,332 true-value draws and 153,285 coarsenings, 0
violations.* Proof: the first part is the definition read with the true values
inside the sets; the second is Proposition 1 with the roles of the sets swapped. ∎

This is why the fleet's **refusal lean** is safe: an approximation that rounds a
set outward (e-fixed rounds log-wealth down and thresholds up; honest-silence's
reach ring rounds up) is a superset construction, so it can cost decisions and
never correctness. On the proving ground's random sets, coarsening turned 38,542
of 153,285 decided verdicts into INCONCLUSIVE.

### A partial admission is never an acceptance

Some requests are half granted: a spend of 200 against 100 left in the budget can
be charged 100 and refused 100. Folding that into `ACCEPT` hides the refused half;
folding it into `REFUSE` hides the granted half. `Admission::PartiallyAdmitted`
keeps both halves as named certificates and the refusal kind of the refused half
(the Example above). It sits on a separate type, not on `Verdict`, so every
consumer that matches the four verdicts exhaustively still compiles: `Verdict`
gained no variant and is not `#[non_exhaustive]`.

Read in the honest order (this README's reading; the crate has no function for
it), a partial admission is not a fifth point between ACCEPT and REFUSE: it is a
pair of decided verdicts about two disjoint parts of one request, an ACCEPT on the
admitted part and a REFUSE on the refused part. `Admission::accepted()` is true only for
`Decided(Accept)`, `as_verdict()` is `None` for a partial, and `verify_code`
refuses the claimed code `ACCEPT` on it. `Admission::partial` returns `None`
unless both parts have a kind and a unit, both bounds are above zero and the two
certificates differ. *Status: read from `admission.rs`; `tests/partial.rs` (5
tests) checks each refusal and a clean partial.*

### Certificates are never summed

A gate's measurement error in luma and a timestamp's age in microseconds are both
"error bounds", and adding them is meaningless. `Cert` and `Value` implement no
arithmetic at all (a `compile_fail` doctest in `cert.rs` checks that `a + b` does
not compile). A combined bound must be the output of a named `Rule`, which checks
arity and each input's kind and stamps its id on the result:

```rust
use honest_core::{Cert, ComposeError, Rule, Value};

fn worst(v: &[Value]) -> Option<Value> {
    Some(v[0].max(v[1]))
}
const WORST_AGE: Rule = Rule {
    id: "demo/worst-age",
    inputs: &["demo/age", "demo/age"],
    output_kind: "demo/age-worst",
    output_unit: "us",
    combine: worst,
};
let a = Cert::new("demo/age", "us", Value::int(1200));
let b = Cert::new("demo/age", "us", Value::int(900));
let w = WORST_AGE.apply(&[a, b]).unwrap();
assert_eq!((w.bound, w.rule), (Value::int(1200), Some("demo/worst-age")));
let gate = Cert::new("demo/gate-eps", "luma", Value::int(2));
assert_eq!(WORST_AGE.apply(&[a, gate]), Err(ComposeError::Kind(1)));
```

In algebraic terms, kinds and units are sorts and a `Rule` is a typed many-input
arrow; leaving out `+` on purpose means every combined bound is a named term with
a receipt. *Status: read from the code; `tests/vocabulary.rs` checks kind and
arity refusals, and `Value`'s lowest terms and exact order on 2,000 random cases.*

### Clocks: a reading belongs to one clock

`Stamp::since` and `Stamp::before` return `None` across clocks, and `Window::new`
refuses a window whose latest is not after its earliest. There is no other
comparison of stamps, so a block cannot compare times on two clocks until someone
declares how they relate (that is `actor-clocks`' job). *Status: read from the
code; tested on 1,000 random stamp pairs over four clocks.*

### Provenance is a meet (Biba's low-water mark)

`Provenance::weakest(a, b)` is the minimum on the four-step chain, so it is the
meet of a lattice: associative, commutative, idempotent, and the greatest lower
bound of its inputs. A claim derived from several inputs is only as real as the
least real of them. This is the low-water mark of the Biba integrity model, with
the lattice measuring how real data is rather than how trusted a person is.
*Status: proven (min on a total order); checked exhaustively on all 64 triples.*

![The provenance ladder, the table of weakest(a, b), and one derived claim falling from REAL to DRAWN](docs/figures/provenance.svg)

Two details are deliberate. `Provenance::of_inputs([])` is `None`, not `REAL`:
REAL would be the identity of the meet, and a claim from nothing has no provenance
to inherit (the same rule as "a ratio of nothing is not 1.0"). And a `Claim`'s
label changes only by building a new claim (see the list at the end for what that
leaves to the caller).

### Every never-rule is monotonicity in one of three orders

The math doc reads each "never" rule as a demand that some map be monotone in one
order. For the rules this crate carries:

| Rule, as the crate states it | Order it protects | Where it is enforced | Status |
|---|---|---|---|
| Inconclusive and could-not-look are never a pass or a fail | information | `Verdict::accepted` is true only for `Accept`; `refusal()` is `None` for both | read from code; tested |
| Certificates are never summed; only named rules combine them | information | no `Add` on `Cert` or `Value`; `Rule::apply` checks kinds | read from code; `compile_fail` doctest |
| Readings on different clocks never compare | information | `Stamp::since` and `before`, `Window::contains` return `None` | tested (1,000 cases) |
| A sourced time is never a point | information | `Window::new` refuses `hi <= lo` | tested |
| An unanchored check is never reported as a pass | information | `Outcome::Unanchored` | tested |
| A partial admission is never an acceptance | information | `Admission::accepted`, `as_verdict`, `verify_code` | read from code; tested (`tests/partial.rs`) |
| A derived claim takes the least real input | reality | `Claim::zip_with`, `Provenance::weakest` | proven; exhaustive (64 triples) |
| Talk stays in the room it was said in (W1) | influence | `visible_to` | tested |
| A rung never does what it is not permitted | influence | `Autonomy::check` returns `REFUSE-RUNG` | exhaustive (30 cases) |

### A chain names the bad record only if it stores its heads

A chain binds order: each head hashes the previous head and the row, so changing
any byte of record n changes hₙ and every head after it (barring a SHA-256
collision). Where that change is *reported* depends on what the verifier can
compare against:

- **Per-record stored heads** (the ledger-contract log stores one per line): the
  first recomputed head that disagrees is hₙ, so the fault is reported at record n.
- **Anchor only**: the only stored hash is the final head, so every edited row is
  reported at the end, sequence number N + 1 (the Example above).
- **No anchor**: stored heads still place a single flip, but a consistent rewrite
  (edit a row, recompute every later head) passes, and is reported as
  `OK-UNANCHORED`, never as a plain pass.

*Status: the first bullet is proven given SHA-256 collision resistance; all three
are measured exhaustively below on a six-record chain, every bit flipped once.*

![A six-record chain with one flipped bit in record 3, and where the verifier reports every possible single-bit flip under four set-ups](docs/figures/chain-flip.svg)

So the math doc's line "a flipped bit is reported at the exact record that holds
it" holds for logs that store per-record heads, which is the ledger-contract
format the crate's tests replay; with the anchor alone the flip is caught but
placed at the end.

### Autonomy is two-dimensional (math doc, Proposition 12)

`Autonomy::permits(act, prompted)` decides what each rung of the NPC ladder may do.
Read as sets of permitted (act, prompted) pairs, the unprompted permissions grow
up the ladder, but the prompted ones do not: a fixture may leave its room when
prompted (it carries what it was handed), while a shopkeeper and a guard never
may. So the ladder is not one chain but a product of two orders, initiative (what
it may start) and mobility (where it may go), and a hand-up "to a higher rung" is
well defined only along initiative. *Status: read from `place.rs`; all 30 (rung,
act, prompted) cases printed below.*

![The permits table for the five rungs, with the prompted leave-room column boxed, and the rungs ordered by inclusion of their permission sets](docs/figures/ladder.svg)

Two consequences the table makes plain: by permission sets a shopkeeper permits a
strict subset of what a fixture permits, though `Autonomy::Shopkeeper >
Autonomy::Fixture`; and tutor and officer permit exactly the same acts (what tells
them apart is intent, which `permits` does not check).

### A worked example

Follow the honest-order doctest by hand. The cost is certified in [80, 120] and
the limit is exactly 100. sup K = 120 is not below 100, and inf K = 80 is not at
or above 100, so both answers are possible: INCONCLUSIVE. A better meter narrows
the set to [84, 96] ⊆ [80, 120]. Now sup K = 96 < 100, so ACCEPT. Proposition 1
says the verdict could only move up, and that no further refinement of [84, 96]
can turn it into REFUSE: any subset still has sup ≤ 96. Widen [60, 90] to
[50, 110] instead, and an ACCEPT falls back to INCONCLUSIVE: the cost of leaning,
never a flip.

Then follow the Example: two rows on chain `demo`, anchor read. The verifier
recomputes h₁ from the genesis and "row 1" (fine), then h₂ from "row 2 (edited)".
With no stored head to compare against, the mismatch surfaces only when `finish`
compares h₂ with the anchor's head: a fault at sequence 3 = N + 1, the "anchor
only" row of the flip table below.

## Measured, not claimed

Every number in this section is printed by
`cargo run --release --example proving_ground` (deterministic: SplitMix64 from a
fixed seed; a few seconds). It uses only the crate's public API plus the `compare`
written above.

**The honest order.** Cost against a limit of 100 (one exact certificate on clock 1):

| Case | Verdict |
|---|---|
| cost in [60, 90] | `ACCEPT` |
| cost in [80, 120] | `INCONCLUSIVE` |
| [80, 120] refined to [84, 96] | `ACCEPT` |
| cost in [104, 130] | `REFUSE-BUDGET` |
| [60, 90] coarsened to [50, 110] | `INCONCLUSIVE` |
| cost in [60, 90], other clock | `COULD-NOT-LOOK` |
| nobody looked | `COULD-NOT-LOOK` |

200,000 random pairs of rational intervals (denominators 1 to 64, points allowed),
10% with one side not looked at; each case refined once (anything refines ⊥):

| Before \ after refinement | COULD-NOT-LOOK | INCONCLUSIVE | ACCEPT | REFUSE |
|---|---|---|---|---|
| COULD-NOT-LOOK | 10007 | 341 | 4813 | 4756 |
| INCONCLUSIVE | 0 | 6686 | 10157 | 9955 |
| ACCEPT | 0 | 0 | 76308 | 0 |
| REFUSE | 0 | 0 | 0 | 76977 |

| Check | Cases | Violations |
|---|---|---|
| refinement never moves a verdict down | 200000 | 0 |
| refinement never turns ACCEPT into REFUSE or back | 200000 | 0 |
| ACCEPT means x < y, REFUSE means x >= y, for true values drawn inside the sets | 720332 | 0 |
| coarsening (a superset) never turns ACCEPT into REFUSE or back | 153285 | 0 |
| coarsening never moves a verdict up | 180083 | 0 |

This repeats the math doc's test t3_t5 part 3 (which re-implemented the rule in
Python) on the crate's own `Value` and `Verdict`, and agrees with it: 0 verdicts
moved down, 0 flips.

**Provenance.**

| weakest(a, b) | DRAWN | SIMULATED | SHADOWED | REAL |
|---|---|---|---|---|
| DRAWN | DRAWN | DRAWN | DRAWN | DRAWN |
| SIMULATED | DRAWN | SIMULATED | SIMULATED | SIMULATED |
| SHADOWED | DRAWN | SIMULATED | SHADOWED | SHADOWED |
| REAL | DRAWN | SIMULATED | SHADOWED | REAL |

| Check | Cases | Violations |
|---|---|---|
| weakest is associative, commutative, idempotent, the greatest lower bound, and of_inputs agrees | 64 triples | 0 |

**Where a flipped bit is reported.** A chain of 6 records (16-byte rows, 23-byte
genesis); every bit of the log flipped once and the log re-verified:

| Log stores per-record heads | Anchor | Flips | Reported at the flipped record | Reported at another record | Reported at the end (seq N+1) | Passed as OK-UNANCHORED |
|---|---|---|---|---|---|---|
| yes | yes | 2488 | 2488 | 0 | 0 | 0 |
| no | yes | 952 | 184 | 0 | 768 | 0 |
| yes | no | 2488 | 2304 | 184 | 0 | 0 |
| no | no | 952 | 0 | 0 | 0 | 952 |

With stored heads but no anchor, the 184 genesis flips are reported at record 1
(the first stored head) rather than 0, because without an anchor nothing vouches
for the genesis digest. With the anchor and no stored heads, only the genesis
flips (checked against the anchored digest) are placed exactly. Record 3
rewritten and every later head recomputed: without an anchor `OK-UNANCHORED`;
with the anchor `FAIL seq=7`.

**The pinned ledger-contract v0 run** (`tests/vectors`, seed 1, 2,000 decisions):

| Check | Result |
|---|---|
| replay of 2,000 records, domain LCv0, head | `c7324586…6575cb0e` |
| genesis flips (every bit) reported at seq 0 | 1120 of 1120 |
| record flips (every bit of records 1, 1001, 2000, and every 7,919th bit) reported at their record | 4164 of 4164 |

**The autonomy ladder** (`Autonomy::permits`, all 30 cases):

| Rung | Respond, prompted | Start, prompted | Leave room, prompted | Respond, unprompted | Start, unprompted | Leave room, unprompted |
|---|---|---|---|---|---|---|
| fixture | yes | no | yes | no | no | no |
| shopkeeper | yes | no | no | no | no | no |
| guard | yes | yes | no | no | yes | no |
| tutor | yes | yes | yes | yes | yes | yes |
| officer | yes | yes | yes | yes | yes | yes |

Unprompted permissions grow along the ladder: yes. Prompted permissions grow along
the ladder: no.

## Proven against

- **SHA-256**: FIPS 180-4 examples and the NIST one-million-`a` vector.
- **Chain**: with domain `LCv0` the chain is byte for byte the paper 12
  ledger contract v0 chain. The tests replay that contract's pinned run
  (seed 1, 2,000 decisions) to its published head
  `c7324586…6575cb0e`, and a flip campaign (every bit of three whole record
  lines plus a stride through the rest, and every bit of the genesis) is
  reported at exactly the right sequence number.

## When to reach for it

- **You are writing a block whose decisions other code will read**, and you want
  "could not look" to be a value that cannot be mistaken for a pass.
- **You combine error bounds of different kinds** (quantisation, latency, age,
  evidence) and want each combination to be a named, reviewable rule.
- **You mix simulated and real inputs** and need every derived number to say how
  real it is, so a rehearsal can never be reported as a measurement.
- **You keep an append-only log** that a third party must be able to check from a
  short anchor, with tampering placed at the record that holds it.
- **You run on a microcontroller**: everything is `no_std`, allocation-free and
  dependency-free.

**Look elsewhere** if you need authorship (sign the anchor with a signature scheme
such as Ed25519, or use a transparency log such as Trillian); interval arithmetic
with directed rounding (the `inari` crate); general units of measure (`uom`); or
inclusion proofs for single records without a replay (a Merkle tree; a linear
chain is checked by replaying from the genesis).

**Cost.** `Chain::append` is one SHA-256 over |domain| + 7 + 32 + |row| bytes (the
bundled SHA-256 is portable Rust, no SIMD). A `Chain` and a `Verifier` hold one
32-byte head and a counter; verification is a linear replay from the genesis.
Comparing two `Value`s is two `i128` multiplications. Nothing allocates.

## How it fits the fleet

honest-core is the bottom layer of the honest-blocks family: the types that make
the fleet's "never" rules expressible. In the math doc's terms it carries the four
parts of an honest quantity and protects three orders: information (`Verdict`,
`Cert`, `Stamp`), reality (`Provenance`) and influence (places). Each block also
ships a Python wheel built from the same Rust; verdicts, certificates and
provenance cross into Python as the same codes and dictionary shapes (`SPEC.md`
§6), so Python code can mix blocks too.

| Block | What it adds | Studs it uses |
|---|---|---|
| [`e-fixed`](https://github.com/SuperInstance/e-fixed) | anytime-valid evidence in integer Q16, dominated by the true martingale | `Cert` (log2 wealth), `Verdict` (`REFUSE-EVIDENCE`) |
| [`honest-silence`](https://github.com/SuperInstance/honest-silence) | quiet versus dead: four stream states, receiver-clock liveness, beacon arithmetic, reach rings | `Stamp`, `Cert` (gate ε, age, reach), `Verdict` (`REFUSE-STALE`, `REFUSE-UNCERTIFIED-CLAIM`), `Claim` |
| [`actor-clocks`](https://github.com/SuperInstance/actor-clocks) | per-actor clocks with bounded offsets, sourced windows and orderings, exact integer STN, dice-free sampling | `ClockId`, `Window`, `Provenance`, `Verdict` (`REFUSE-INCONSISTENT`) |
| [`tick-tape`](https://github.com/SuperInstance/tick-tape) | fixed-step clock, hashed checkpoints, rewind by replay | `Chain` (the checkpoint log), `Sink` |
| [`strip-check`](https://github.com/SuperInstance/strip-check) | typed scripts whose expected outcomes can never drive the engine | `Verdict` (`REFUSE-MALFORMED`, `REFUSE-UNCERTIFIED-CLAIM`) |

## What this version does and does not do

Checked against 0.1.5 (commit `968826c`, the default branch on 2027-01-01), with
the proving-ground example and the test suite:

1. **No `compare`.** The four verdicts and their order are defined, but no crate
   function produces them from certified sets; each block writes its own. The
   `compare` in this README is example code, and Propositions 1 and 2 are tested on
   it, not on a crate function. The math doc proposes adding it in 0.2.
2. **A flipped bit is placed at its record only when the log stores per-record
   heads** (or the caller's `accepted` check rejects the record). With the anchor
   alone, an edited row is reported at N + 1. With neither heads nor anchor, every
   flip passes as `OK-UNANCHORED` (952 of 952 above). The earlier README said "one
   flipped bit is reported at the record that holds it" without the condition; the
   stud table now states it.
3. **Promotion is not guarded.** The math doc's reality rule says a label moves up
   only through an endorsement row. Here `Claim::new` takes any label, so nothing
   stops a caller from labelling a model's output `REAL`; and `Claim::map` keeps the
   label, so `real.map(model)` stays `REAL` unless the caller zips in the model's
   own `SIMULATED` claim. The meet is enforced; the receipt for promotion is the
   caller's job.
4. **`Autonomy`'s `Ord` is the ladder, not the permissions.** `Shopkeeper >
   Fixture` although a shopkeeper permits a strict subset of a fixture's acts, and
   tutor and officer permit the same acts. Compare permissions with `permits`, not
   with `<`.
5. **No rational arithmetic.** `Value` has none on purpose; a `Rule`'s `combine`
   works on `num()` and `den()` itself and must check its own overflow (returning
   `None` gives `ComposeError::Domain`).
6. **No signatures, no wall clock, no unit conversion** (`SPEC.md` §7).
7. **Docs.** The crate-level docs in `src/lib.rs` say the blocks "agree on five
   things" and then list seven; this README says seven. The README's images are
   relative paths: they render on GitHub, and on crates.io through the `repository`
   field. `docs/` is not in `Cargo.toml`'s `include`, so the published crate
   carries neither the SVGs nor the figure script.
8. **An evidence module sits in the tree but is not built.** `src/evidence.rs`,
   `tests/evidence.rs`, `tests/fleet_evidence_bridge.rs` and `docs/verdict-map.md`
   came in with pull request #1 (a `fleet-evidence` feature). Since the 0.1.3
   snapshot, `src/lib.rs` has no `mod evidence`, and `Cargo.toml` has neither the
   feature nor `[[test]]` entries for those two files, so none of it is compiled,
   tested or published. Nothing in this README relies on it.

## Reproduce the numbers and figures

```sh
cargo test                                        # 29 tests and the doctests
cargo run --release --example proving_ground      # every number in this README
python3 docs/figures/make_figures.py              # redraw every figure from the same run
```

The figure script needs only the Python standard library; `docs/figures/svgkit.py`
draws the SVGs.

## References

Cited from memory, not re-read for this README.

- P. C. Fishburn, "Intransitive indifference with unequal indifference
  intervals", *Journal of Mathematical Psychology* 7 (1970): interval orders.
- S. C. Kleene, *Introduction to Metamathematics* (1952): three-valued logic.
- P. Cousot and R. Cousot, "Abstract interpretation", POPL 1977: sets that
  over-approximate the truth.
- K. J. Biba, "Integrity considerations for secure computer systems", MITRE
  (1977): the low-water mark.
- D. E. Denning, "A lattice model of secure information flow", CACM 19 (1976).
- S. Haber and W. S. Stornetta, "How to time-stamp a digital document",
  *Journal of Cryptology* 3 (1991): linked time-stamping.
- S. A. Crosby and D. S. Wallach, "Efficient data structures for tamper-evident
  logging", USENIX Security 2009.
- NIST FIPS 180-4, *Secure Hash Standard* (its vectors are in `tests/sha256.rs`).
- The fleet's own: "The mathematics under the fleet" (2026-12-29), Propositions
  1, 2 and 12 and the never-rule table; `SPEC.md` in this crate; the paper 12
  ledger contract v0.

## Licence

MIT OR Apache-2.0, at your option (`LICENSE-MIT`, `LICENSE-APACHE`).
