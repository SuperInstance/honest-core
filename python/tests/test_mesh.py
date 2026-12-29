"""The blocks mesh in Python: one verdict vocabulary, one provenance order."""
import pytest

import honest_core as hc

hs = pytest.importorskip("honest_silence")
ef = pytest.importorskip("e_fixed")
ac = pytest.importorskip("actor_clocks")


def test_blocks_share_one_vocabulary():
    # a watch's freshness checks become evidence for an e-process
    live = hs.Liveness(1000, 100, 10)
    w = hs.Watch(live, provenance="SHADOWED")
    w.on_frame(0, {"seq": 1, "state": "UNCHANGED-CERTIFIED", "beacon": False})
    e = ef.EFixed(8)
    for now in range(0, 3000, 100):
        e.observe(hc.accepted(w.fresh(now)))
    verdicts = [w.fresh(2500), w.claim_unchanged(500), e.verdict(ef.threshold_for_alpha(1, 20))]
    known = set(hc.refusal_codes()) | set(hc.verdict_codes())
    assert all(v["code"] in known for v in verdicts)
    assert all(set(v) == {"code", "cert"} for v in verdicts)
    # a claim built from a shadowed stream and drawn dossier windows is drawn
    net = ac.Network([{"id": 0, "offset": [0, 0]}], [{"id": "a", "clock": 0, "window": [0, 9], "source": "s"}])
    assert hc.weakest(w.claim_at(0)["provenance"], net.provenance()) == "DRAWN"
