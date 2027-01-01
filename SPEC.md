# honest-core 0.1 specification

The contract every block in the family can rely on. A change to anything
in §1–§6 is a new minor version (0.x) of this crate; codes in §3 and §4
never change meaning once published.

## 1. Time

- A `ClockId` names one clock. A `Stamp { clock, at: i64 }` is a reading in
  that clock's integer units. The core never converts units.
- `Stamp::since` and `Stamp::before` return `None` when the clocks differ,
  and `since` returns `None` on overflow. No other comparison of stamps is
  provided.
- A `Window` is `[lo, hi]` on one clock with `lo < hi`. Construction refuses
  `hi <= lo`. `contains` is inclusive and `None` across clocks.

## 2. Certificates

- `Value` is an exact rational `num / den` (`num: i64`, `den: u64 > 0`) kept
  in lowest terms, so equal values are equal field by field. Ordering is by
  cross-multiplication in `i128`.
- `Cert { kind, unit, bound, rule }`. `kind` and `unit` are `'static`
  strings; by convention `kind` is `"<crate>/<quantity>"`.
- `Cert` and `Value` implement no arithmetic. A `Rule { id, inputs,
  output_kind, output_unit, combine }` checks arity (at most 16) and each
  input's kind, in order, and returns a certificate with `rule = Some(id)`.
  `combine` returning `None` is `ComposeError::Domain`.

## 3. Decisions

`Verdict` has four variants with these wire codes:

| Variant | Code |
|---|---|
| `Accept` | `ACCEPT` |
| `Refuse { why, cert }` | the refusal's code |
| `Inconclusive` | `INCONCLUSIVE` (looked; could not decide) |
| `CouldNotLook` | `COULD-NOT-LOOK` (the input needed was absent or unreachable) |

`Refusal` (non-exhaustive; new kinds only in a new minor version):

| Variant | Code |
|---|---|
| `Stale` | `REFUSE-STALE` |
| `Budget` | `REFUSE-BUDGET` |
| `Infeasible` | `REFUSE-INFEASIBLE` |
| `Evidence` | `REFUSE-EVIDENCE` |
| `Malformed` | `REFUSE-MALFORMED` |
| `Inconsistent` | `REFUSE-INCONSISTENT` |
| `Orientation` | `REFUSE-ORIENTATION` |
| `Delta` | `REFUSE-DELTA` |
| `UncertifiedClaim` | `REFUSE-UNCERTIFIED-CLAIM` |
| `Rung` | `REFUSE-RUNG` |

Only `Accept` is an acceptance. `Inconclusive` and `CouldNotLook` are
never reported as either a pass or a fail.

`Verdict` stays these four variants. It is not `#[non_exhaustive]`.
Published consumers match it exhaustively, so a fifth variant is not
added here.

### 3a. Partial admission

`Admission` is the additive layer for a decision that may be partial:

| Variant | Code |
|---|---|
| `Decided(verdict)` | the verdict's published code |
| `PartiallyAdmitted { admitted, refused, why }` | `PARTIALLY-ADMITTED` |

A partial admission names the admitted portion (`Cert`), the refused
portion (`Cert`), and the refusal kind of the refused portion. It is
never an acceptance: `accepted()` is false, `as_verdict()` is `None`,
and the code is not `ACCEPT` and not only the refusal code.

A clean partial requires non-empty kinds and units, both bounds strictly
greater than zero, and two certificates that are not equal. `verify`
re-checks those conditions. A claimed code of `ACCEPT` on a partial
admission is refused. There is no conversion that collapses a partial
admission into `Verdict::Accept` or into a bare `Verdict::Refuse`.

This layer does not change the meaning of any published `Verdict` code.
It does not put evidence on `Accept`, and it does not add a drift code
distinct from `CouldNotLook`.

## 4. Provenance

`DRAWN < SIMULATED < SHADOWED < REAL` (least to most real). `weakest(a, b) =
min(a, b)`; `of_inputs` is the minimum, `None` for no inputs. A `Claim<T>`
pairs a value with its label; `map` keeps the label, `zip_with` takes the
weaker.

## 4a. Places (the stage as a MUD; harness notes 035, 036)

- `Address`: non-empty `/`-separated segments of `[a-z0-9._-]`, at most 255
  bytes. `within(a, b)`: `a == b` or `a` starts with `b` followed by `/`.
- `visible_to(line_room, vis, seat, seat_room)` (W1): false unless
  `line_room == seat_room`; then `Room` → true, `Seat(s)` → `s == seat`,
  `Director` → false.
- `HeldBy`: `empty`, `script`, `model`, `person`.
- `Autonomy` (lowest first): `fixture`, `shopkeeper`, `guard`, `tutor`,
  `officer`. `permits(act, prompted)`:

  | rung | Respond | Start | LeaveRoom |
  |---|---|---|---|
  | fixture | prompted | never | prompted (carries what it was handed) |
  | shopkeeper | prompted | never | never |
  | guard | prompted | yes | never |
  | tutor, officer | yes | yes | yes |

  Unprompted, the ladder is monotone. `check` returns ACCEPT or REFUSE-RUNG.
- The harness's room sources map to provenance as `Sim` → SIMULATED,
  `Real` → REAL, `Mixed` → the least real of the room's feeds.

## 5. Records

- `h_0 = SHA256(domain ‖ "/genesis" ‖ genesis)`,
  `h_n = SHA256(domain ‖ "/record" ‖ h_{n−1} ‖ row_n)`.
- A `Row` writes canonical bytes (integers little-endian) into a `Sink`;
  byte slices are rows.
- An `Anchor` is `{ genesis_sha256 = SHA256(genesis), records, head }`.
- `Verifier`: `new` fails at seq 0 on a genesis digest mismatch; `push`
  checks the caller's own verdict on the record (`accepted`) and the stored
  head if there is one, failing at the record's seq; `finish` with an anchor
  fails at seq N + 1 on a count or head mismatch; without an anchor it
  returns `Outcome::Unanchored`, which must be reported as unanchored.
  After the first failure every call returns that failure.
- `flip_campaign(buf, bits, verify, expected)` flips each listed bit in
  place, runs `verify`, restores the bit, and returns the number of flips or
  the first flip that passed or was reported at a sequence number other than
  `expected(byte_index)`.

## 6. Crossing into Python

Every block's Python wheel uses these shapes, so dictionaries from different
blocks can be mixed:

- verdict: `{"code": str, "cert": cert | None}`
- cert: `{"kind": str, "unit": str, "num": int, "den": int, "rule": str | None}`
- provenance: one of the four codes as a string
- stamp: `(clock: int, at: int)`

## 7. Non-goals

No wall-clock access, no unit conversion, no signatures (a chain proves
order and integrity against an anchor read out of band, not authorship).
