# honest-core (Python)

Python wheel of the Rust crate [`honest-core`](https://crates.io/crates/honest-core):
the shared vocabulary of a family of small building blocks (`e-fixed`,
`honest-silence`, `actor-clocks`), so their results can be mixed.

- one verdict vocabulary: `ACCEPT`, the refusal codes, `INCONCLUSIVE`, `COULD-NOT-LOOK`
- provenance labels `DRAWN < SIMULATED < SHADOWED < REAL`; `weakest(...)`
- a domain-separated SHA-256 record chain and a verifier that names the first bad record

```python
import honest_core as hc

chain = hc.Chain(b"demo", b"genesis")
chain.append(b"row 1")
chain.append(b"row 2")
anchor = chain.anchor()
assert hc.verify(b"demo", b"genesis", [b"row 1", b"row 2"], anchor=anchor)["outcome"] == "ANCHORED"
bad = hc.verify(b"demo", b"genesis", [b"row 1", b"row 2!"], anchor=anchor)
assert (bad["ok"], bad["seq"]) == (False, 3)  # end of log: the head no longer matches
assert hc.weakest("REAL", "SIMULATED") == "SIMULATED"
```

Every block's wheel returns verdicts as `{"code": str, "cert": dict | None}`
and certificates as `{"kind", "unit", "num", "den", "rule"}`.

MIT licence.
