# Changelog

## Unreleased (proposal, PR `fleet-evidence-integration`)

Additive: the evidence level `Cert` docs reserved gets its producer. No
existing type, signature or wire code changes; default features keep the
crate `no_std` and zero-dependency.

- New `evidence` module: `EvidenceCert` (`Row`, tag `HEVC1`) carries a
  fleet-evidence e-value as an exact rational on kind `"evidence"`, unit
  `"evalue"`; `RoundingPolicy` + `GUARDED_VALIDITY_CLAIMS` /
  `FORBIDDEN_CLAIMS` pin the guard-order lemma's claim boundary
  (downward/identity valid; nearest-even and up invalid, named
  falsifiers — fleet-handoff `guard-order-lemma-proof.md`).
- New `Commitment`: plato-room-core-style salted commit-before-reveal
  (SHA-256(salt ‖ canonical cert bytes)), structure mirrored from
  `plato-room-core/src/commitment.rs` (MIT) with attribution; salts use
  honest-core's own zero-dep SHA-256.
- Optional feature `fleet-evidence = ["dep:fleet-evidence", "std"]` —
  published crate 0.1 (MIT), never a path dep: `evalue_cert`,
  `guarded_evalue_cert`, `verdict_from_monitor`, `evidence_verdict`
  (fleet `Reject/Continue` → `Accept/Inconclusive`; shortfall →
  `REFUSE-EVIDENCE` carrying the cert).
- New `docs/verdict-map.md` (J3 map + sibling-crate note for
  `anytime-valid 0.1.1`); tests: `tests/evidence.rs` (5, default) and
  `tests/fleet_evidence_bridge.rs` (4, feature-gated).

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
