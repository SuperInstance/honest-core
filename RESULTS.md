# honest-core 0.1.3 results

Candidate: additive partially-admitted verdict on published 0.1.2.
Nothing published. `src/verdict.rs` is byte-identical to published 0.1.2.

Pre-registration frozen before the first test of the new verdict.
`PRE-REGISTRATION.md` sha256
`9394a751067c8145ad04ae96f487d5f1d4a5a1b3419c8fdcf3817e2ea9d7d053`.
The file was not edited after that hash.

## Design

`Verdict` stays the four published variants: `Accept`, `Refuse`,
`Inconclusive`, `CouldNotLook`. It is not `#[non_exhaustive]`.

The new verdict is `Admission`:

- `Decided(Verdict)` keeps the published meanings and wire codes.
- `PartiallyAdmitted { admitted, refused, why }` names the admitted
  certificate, the refused certificate, and the refusal kind. Wire code
  `PARTIALLY-ADMITTED`.

`Admission::accepted()` is true only for `Decided(Accept)`.
`as_verdict()` returns `None` for a partial admission. There is no
collapse into `Accept` or into a bare `Refuse`.

A clean partial requires non-empty kinds and units, both bounds strictly
greater than zero, and two certificates that are not equal. `verify`
re-checks a stored partial. `verify_code` refuses a claimed code that is
not the admission's own code, and refuses `ACCEPT` on a partial
admission.

## Backward compatibility

Adding a fifth `Verdict` variant would break exhaustive matches.
Marking `Verdict` `#[non_exhaustive]` would also break those matches,
because a previously exhaustive enum would then require a wildcard.

Published sites that match `Verdict` exhaustively include:

- receipt-ledger `src/receipt.rs` `encode_verdict` and `src/render.rs`
  `verdict_phrase`
- pose-band-cert `src/campaign.rs`
- cert-telemetry `src/cert.rs` `verdict_byte`
- receipt-explorer `verdict_text`
- policy-chain verdict phrasing

Those matches still compile because `Verdict` did not change. The
partial verdict lives on `Admission`, which existing consumers do not
match.

## Kills

| Kill | Result |
|---|---|
| K-PARTIAL-NOT-ACCEPT | holds. Clean partial: `accepted()` false, `verifies_as_accept()` false, code is not `ACCEPT`, `as_verdict()` is `None`, claimed `ACCEPT` is `ClaimedAsAccept`. |
| K-FORGED-PARTIAL | holds. Claimed `ACCEPT`, claimed `REFUSE-BUDGET`, zero admitted bound, zero refused bound, identical portions, empty kind, and empty unit are each refused. |
| K-CLEAN-PARTIAL | holds. Clean partial passes `verify` and `verify_code("PARTIALLY-ADMITTED")`, and returns both portions and `Refusal::Budget`. |

Existing vocabulary tests were not edited. They still pass, including
the stable refusal codes and `CouldNotLook`.

## Gate

| Check | Result |
|---|---|
| `cargo test` on rustc 1.99.1 | 33 passed, 0 failed |
| `cargo test --features std` on rustc 1.99.1 | 33 passed, 0 failed |
| `cargo +1.70.0 test` | 33 passed, 0 failed |
| `cargo +1.101.0 clippy --all-targets -- -D warnings` | clean |
| `cargo +1.101.0 clippy --all-targets --all-features -- -D warnings` | clean |
| `cargo fmt --check` | clean |

Count: 7 ledger + 4 locus + 5 partial + 3 place + 3 sha256 + 7
vocabulary + 4 doctests = 33. The 0.1.2 suite was 28; the five new
tests are `tests/partial.rs`.

## Blast radius

crates.io reverse dependencies of honest-core, fetched 2027-01-01
(31): actor-clocks 0.1.1, budget-meter 0.1.0, cert-telemetry 0.1.0,
claim-sufficiency-cert 0.1.0, clipspan 0.1.1, constraint-gate 0.1.0,
constraint-vacuity-lint 0.1.0, continuity-cert 0.1.0, dna-snap 0.1.0,
e-fixed 0.1.1, first-life 0.1.1, float-rounding-cert 0.1.0, forget-cert
0.1.0, honest-silence 0.1.1, integer-island-cert 0.1.0,
life-replay-cert 0.1.1, motion-replay-cert 0.1.0, origin-receipt 0.1.0,
policy-chain 0.1.0, polis-tick0 0.1.2, polis-tick1 0.1.0,
polyglot-conformance 0.1.1, pose-band-cert 0.1.0,
proof-verification-receipt 0.1.0 (`=0.1.2`), receipt-explorer 0.1.0,
receipt-ledger 0.1.0, recognition-cert 0.1.1, relay-receipt 0.1.1
(`=0.1.2`), strip-check 0.1.1, tick-tape 0.1.1, witness-receipt 0.1.0.

In-tree consumers that are not separate crates.io reverse-deps of the
same pin: honest-core Python bindings (path), engine-drift
(`honest-core = "=0.1.1"`).

Most caret pins (`^0.1.1`, `^0.1.2`) would resolve 0.1.3 if it were
published. Exact pins `=0.1.2` and `=0.1.1` would not. This candidate
was subsequently root-gated and published as 0.1.3 on crates.io
(2027-01-01).

Re-gate against this tree, with `[patch.crates-io]` pointing at the
candidate:

| Consumer | honest-core resolved | Tests |
|---|---|---|
| receipt-ledger 0.1.0 | 0.1.3, compiled from this tree | 29 passed, 0 failed |
| budget-meter 0.1.0 | 0.1.3, compiled from this tree | 57 passed, 0 failed |
| determinism-cert 0.1.3 | not in the crate graph; the patch was unused | 23 passed, 0 failed |

determinism-cert 0.1.3 declares no honest-core dependency. Its suite
still passes. Crates that compose both determinism-cert and honest-core
(integer-island-cert, claim-sufficiency-cert, float-rounding-cert) were
listed and not re-gated in this sample.

budget-meter 0.1.0 still maps `Degraded` to `Refusal::Budget`. This
release gives the family a partial verdict; it does not rewrite
budget-meter.

## Limits

- Publication: this run did not publish; root gated and published 0.1.3
  on crates.io (2027-01-01). 0.1.4 is a prose/metadata hygiene patch
  (this correction + homepage field); no code change.
- U3 is open: `Accept` still cannot carry evidence, and there is still
  no drift code distinct from `CouldNotLook`. claim-binder stays gated
  on U1 and U3.
- Python SPEC §6 shapes are unchanged. A partial admission is not a
  Python wire shape in this release.
- `verify` checks that both portions are named and distinct. It does
  not recompute a domain identity such as admitted plus refused equals
  the request. That binding stays with the consumer.
- receipt-ledger's receipt encoding still stores a `Verdict`. A partial
  admission is not a receipt verdict until a later receipt format says
  so.
