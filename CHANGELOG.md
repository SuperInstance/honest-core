# Changelog

## 0.1.2 (unreleased — RFC demo branch `rfc/0.2.0-additive-demo`)

Additive: the measurement locus. No existing type, signature or wire code
changes; every 0.1.x consumer recompiles unchanged.

- New `WhereMeasured`: a `Copy`, `no_std`-clean sidecar naming where a
  bound was measured (optional channel, optional frame). `Cert` itself is
  untouched; this gives the family one shared vocabulary for the locus
  instead of each block inventing its own (pose-band-cert `RESULTS-L2.md`
  §6.4, clipspan `RESULTS-L5.md` §8.2).
- New `CertRow`: a certificate with its optional locus, canonically encoded
  (`HCERT1`, length-prefixed strings, little-endian integers), so the pair
  can ride one chain row and be digest-bound together (pose-band-cert
  `RESULTS-L2.md` §9.4).
- The Python wire shapes (SPEC §6) are unchanged; no Python edits.


## 0.1.1 (2026-12-29)

Metadata-only republish so this crate has a home and a source link.

- Added `repository` pointing at https://github.com/SuperInstance/honest-core; 0.1.0 was published with no repository metadata.
- Sibling path dependencies replaced by registry dependencies now that each crate has its own repository. No source changes.
- Python package metadata gained `[project.urls]`; the Python version stays 0.1.0.

## 0.1.0 (unreleased)

First release. See README.md and SPEC.md.
