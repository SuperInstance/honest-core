import hashlib
import pathlib

import honest_core as hc

VEC = pathlib.Path(__file__).resolve().parents[2] / "tests" / "vectors"
HEAD = "c732458663f66133cca591aa2b6c5f67ffa651b2195e07674aa30f316575cb0e"


def test_sha256_matches_hashlib():
    for data in [b"", b"abc", b"a" * 1000]:
        assert hc.sha256(data) == hashlib.sha256(data).digest()


def test_chain_matches_hand_computation():
    g = hc.genesis_head(b"d", b"G")
    assert g == hashlib.sha256(b"d/genesisG").digest()
    h1 = hc.next_head(b"d", g, b"r1")
    assert h1 == hashlib.sha256(b"d/record" + g + b"r1").digest()
    c = hc.Chain(b"d", b"G")
    assert c.append(b"r1") == h1 and c.records == 1


def test_ledger_contract_pinned_run():
    genesis = (VEC / "genesis.bin").read_bytes()
    recs = (VEC / "records.bin").read_bytes()
    lines = [recs[i : i + 160] for i in range(0, len(recs), 160)]
    rows = [ln[:128] for ln in lines]
    heads = [ln[128:] for ln in lines]
    anchor = {"genesis_sha256": hashlib.sha256(genesis).digest(), "records": 2000, "head": bytes.fromhex(HEAD)}
    out = hc.verify(b"LCv0", genesis, rows, stored_heads=heads, anchor=anchor)
    assert out == {"ok": True, "outcome": "ANCHORED", "records": 2000}
    rows[700] = bytes([rows[700][0] ^ 1]) + rows[700][1:]
    out = hc.verify(b"LCv0", genesis, rows, stored_heads=heads, anchor=anchor)
    assert (out["ok"], out["seq"], out["kind"]) == (False, 701, "StoredHead")
    assert hc.verify(b"LCv0", genesis, rows[:10])["outcome"] == "UNANCHORED"


def test_vocabulary():
    assert hc.refusal_codes()[0] == "REFUSE-STALE" and len(hc.refusal_codes()) == 10 and hc.refusal_codes()[-1] == "REFUSE-RUNG"
    assert hc.verdict_codes() == ["ACCEPT", "INCONCLUSIVE", "COULD-NOT-LOOK"]
    assert hc.provenance_codes() == ["DRAWN", "SIMULATED", "SHADOWED", "REAL"]
    assert hc.weakest("REAL", "SHADOWED", "REAL") == "SHADOWED"
    assert hc.accepted({"code": "ACCEPT", "cert": None})
    assert not hc.accepted({"code": "COULD-NOT-LOOK", "cert": None})


def test_readme_example():
    text = (pathlib.Path(__file__).resolve().parents[1] / "README.md").read_text()
    code = text.split("```python")[1].split("```")[0]
    exec(compile(code, "README.md", "exec"), {})


def test_places_match_the_harness():
    assert hc.autonomy_rungs() == ["fixture", "shopkeeper", "guard", "tutor", "officer"]
    assert hc.rung_check("shopkeeper", "start")["code"] == "REFUSE-RUNG"
    assert hc.rung_check("guard", "start")["code"] == "ACCEPT"
    assert hc.rung_check("fixture", "leave_room", prompted=True)["code"] == "ACCEPT"
    assert hc.visible_to("cs/hq/cashtown", "seat:lee", "lee", "cs/hq/cashtown")
    assert not hc.visible_to("cs/hq/cashtown", "room", "lee", "cs/ridge/west-of-town")
    assert not hc.visible_to("cs/hq/cashtown", "director", "lee", "cs/hq/cashtown")
    assert hc.is_address("cs/road/chambersburg-pike") and not hc.is_address("cs//x")
