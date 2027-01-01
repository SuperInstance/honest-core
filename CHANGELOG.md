# Changelog

## 0.1.6 (2027-01-01)

Docs-only release; no code change from 0.1.5.

- Docs: the README, which is also the crate's front page on docs.rs and crates.io,
  now explains the math behind the crate from the intuition to the exact statements,
  with figures, references, runnable examples and the numbers those examples print.
- Docs: the crate-level docs in `src/lib.rs` said the blocks "agree on five
  things" and then listed seven studs (time, bounds, decisions, provenance,
  places, records, checking). They now say seven, as the README does. No code
  change.

## 0.1.4 (2027-01-01)

Prose/metadata hygiene patch; no code change. Corrects the shipped
RESULTS "Not published" present-tense claim (0.1.3 was root-gated and
published on crates.io 2027-01-01) and adds the `homepage` field flagged
by the estate hygiene sweep. All 0.1.3 APIs, wire codes, and goldens
unchanged.

## 0.1.3 (2027-01-01)

Additive: a partially-admitted verdict. `Verdict` and its four published
codes are unchanged. Every 0.1.x consumer that matches `Verdict`
exhaustively recompiles unchanged.

- New `Admission`: `Decided(Verdict)` or `PartiallyAdmitted { admitted,
  refused, why }`. The partial case names the admitted certificate, the
  refused certificate, and the refusal kind. Its wire code is
  `PARTIALLY-ADMITTED`. It is never an acceptance, and it does not
  collapse into `Accept` or into a bare refusal.
- `Verdict` is not marked `#[non_exhaustive]` and gains no variant.
- Python wire shapes (SPEC §6) are unchanged. A partial admission is not
  yet a Python shape.
- This release does not put evidence on `Accept` and does not add a drift
  code distinct from `CouldNotLook`.

## 0.1.2 (2026-12-30)

Additive: the measurement locus. No existing type, signature or wire code
changes; every 0.1.x consumer recompiles unchanged.

- New `WhereMeasured`: a `Copy`, `no_std`-clean sidecar naming where a
  bound was measured (optional channel, optional frame). `Cert` itself is
  untouched; this gives the family one shared vocabulary for the locus
  instead of each block inventing its own (tolerance-band and FK-chain certificate practice).
- New `CertRow`: a certificate with its optional locus, canonically encoded
  (`HCERT1`, length-prefixed strings, little-endian integers), so the pair
  can ride one chain row and be digest-bound together.
- The Python wire shapes (SPEC §6) are unchanged; no Python edits.


## 0.1.1 (2026-12-29)

Metadata-only republish so this crate has a home and a source link.

- Added `repository` pointing at https://github.com/SuperInstance/honest-core; 0.1.0 was published with no repository metadata.
- Sibling path dependencies replaced by registry dependencies now that each crate has its own repository. No source changes.
- Python package metadata gained `[project.urls]`; the Python version stays 0.1.0.

## 0.1.0 (2026-12-28)

First release. See README.md and SPEC.md.
