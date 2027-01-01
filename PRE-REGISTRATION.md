# honest-core 0.1.3 pre-registration

Frozen before the first test of the partially-admitted verdict.
Existing 0.1.2 kills are not re-tuned. This file is not edited after the
first run of `tests/partial.rs`.

## Gap

budget-meter 0.1.0 records that honest-core has no partially-admitted
verdict: a degraded dispatch maps to `Refusal::Budget`, and the family
needs a partial verdict at the next minor. claim-binder stays gated on
U1 (band-algebra) and U3 (honest-core 0.2: evidence on Accept, and a
drift code distinct from `CouldNotLook`). This minor does not close U3.

## Design frozen here

`Verdict` stays the published four-variant enum. It is not marked
`#[non_exhaustive]`, and it gains no variant. Published consumers match
it exhaustively, including receipt-ledger `encode_verdict` and
`verdict_phrase`, pose-band-cert `campaign.rs`, and cert-telemetry
`verdict_byte`. Adding a variant, or marking the enum non-exhaustive,
would stop those matches from compiling.

The new verdict is a separate type, `Admission`:

- `Admission::Decided(Verdict)` carries one of the four published
  outcomes, with the same meanings and the same wire codes.
- `Admission::PartiallyAdmitted { admitted, refused, why }` carries why
  the decision is partial: the admitted portion (`Cert`), the refused
  portion (`Cert`), and the refusal kind for the refused portion.
  There is no conversion that collapses a partial admission into
  `Accept` or into a bare `Refuse`.

`Verdict::accepted()` is unchanged: true only for `Verdict::Accept`.
`Admission::accepted()` is true only for `Admission::Decided(Verdict::Accept)`.
A partial admission's wire code is `PARTIALLY-ADMITTED`. It is never
`ACCEPT`, and it is never reported as only the refusal code.

A clean partial admission requires all of:

- `admitted.kind` and `refused.kind` are non-empty
- `admitted.unit` and `refused.unit` are non-empty
- `admitted.bound` is strictly greater than zero
- `refused.bound` is strictly greater than zero
- the two certificates are not equal

`Admission::verify` re-checks those conditions. A stored partial is not
trusted. `Admission::verify_code` refuses a claimed code that is not the
admission's own code. `Admission::verifies_as_accept` is true only when
the admission is `Decided(Accept)` and its code is `ACCEPT`.

Python wire shapes in SPEC §6 stay the four-outcome shapes. This minor
does not add a Python partial shape. budget-meter is not rewritten here;
its `Degraded -> Refusal::Budget` mapping stays until that crate opts in.

## Kills

K-PARTIAL-NOT-ACCEPT. A clean partial admission must not verify as full
Accept. `accepted()` is false, `verifies_as_accept()` is false,
`code()` is not `ACCEPT`, and `as_verdict()` is `None`.

K-FORGED-PARTIAL. A forged partial must be refused. Each of these fails
`verify` or `verify_code`:

- claimed code `ACCEPT` on a partial admission
- claimed code equal to the refusal code alone (`REFUSE-BUDGET`) on a
  partial admission
- admitted bound less than or equal to zero
- refused bound less than or equal to zero
- admitted certificate equal to the refused certificate
- empty kind or empty unit on either portion

K-CLEAN-PARTIAL. A clean partial admission passes `verify`, reports
`PARTIALLY-ADMITTED`, and returns the admitted certificate, the refused
certificate, and the refusal kind unchanged.

## Hold

If any kill fails, the result is recorded as a failure. The kill
statements above are not rewritten to match a later run. Existing
0.1.2 tests are not edited to accommodate the new type.
