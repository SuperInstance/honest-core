"""Rebuild every README figure from the crate's own output.

    python3 docs/figures/make_figures.py

Runs `cargo run --release --example proving_ground -- json` (a few seconds) and
draws the SVGs next to this file. Standard library only; svgkit.py is the
drawing helper (house style: white card, text in ink, verdict colours with the
verdict word always printed).
"""

import json
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.dont_write_bytecode = True  # keep docs/figures free of __pycache__
sys.path.insert(0, HERE)
from svgkit import (AXIS, CRITICAL, GOOD, GRID, INK, INK2, PANEL, SERIES, WARN,  # noqa: E402
                    Svg, seq)

ROOT = os.path.dirname(os.path.dirname(HERE))
out = subprocess.run(
    ["cargo", "run", "--quiet", "--release", "--example", "proving_ground", "--", "json"],
    cwd=ROOT, check=True, capture_output=True, text=True).stdout
D = json.loads(out)

GREY = "#666666"
TINT = {"ACCEPT": "#e3f6e6", "REFUSE": "#fbe5e5", "INCONCLUSIVE": "#fff4d6", "COULD-NOT-LOOK": "#f1f2f4"}


def verdict_colour(code):
    if code == "ACCEPT":
        return GOOD
    if code.startswith("REFUSE"):
        return CRITICAL
    if code == "INCONCLUSIVE":
        return WARN
    return GREY


def chip(s, x, y, code, w=None, size=11):
    """A verdict chip: tinted box, coloured outline (dashed for could-not-look), the word in ink."""
    w = w or (len(code) * size * 0.62 + 16)
    key = "REFUSE" if code.startswith("REFUSE") else code
    dash = ' stroke-dasharray="4 3"' if code == "COULD-NOT-LOOK" else ""
    s.rect(x, y - 13, w, 20, fill=TINT[key], stroke=verdict_colour(code), rx=10, sw=1.5, extra=dash)
    s.text(x + w / 2, y + 1, code, size=size, anchor="middle", weight=600, mono=True)
    return w


def save(svg, name):
    svg.save(os.path.join(HERE, name))
    print("wrote", name)


# ------------------------------------------------------------ 1. hero: q = (K, c, l, r)
s = Svg(760, 358, "An honest quantity and the honest-core types that carry it",
        "An honest quantity q = (K, c, l, r): a certified set K carried by Cert and Value and "
        "judged into a Verdict or an Admission; a clock c carried by ClockId, Stamp and Window; a reality label l "
        "carried by Provenance and Claim; a receipt r carried by Chain, Anchor and Verifier. "
        "Places (Address, Visibility, Autonomy) say who may see or move it.")
s.text(24, 30, "An honest quantity q = (K, c, ℓ, r), and the stud that carries each part", size=14, weight=600)
s.text(380, 72, "q  =  (  K  ,  c  ,  ℓ  ,  r  )", size=22, anchor="middle", mono=True, weight=600)
cols = [
    ("K  certified set", "information order", ["Cert, Value, Rule", "Verdict, Refusal", "Admission"],
     ["typed bounds, never summed;", "four verdicts, never merged"], SERIES[0], 296),
    ("c  clock", "information order", ["ClockId, Stamp, Window"],
     ["no compare across clocks;", "a sourced time is a window"], SERIES[0], 336),
    ("ℓ  reality label", "reality order", ["Provenance, Claim"],
     ["DRAWN < SIMULATED <", "SHADOWED < REAL;", "derived: take the least"], SERIES[1], 380),
    ("r  receipt", "the record", ["Chain, Row, Anchor", "Verifier, flip_campaign"],
     ["trust only the anchor;", "name the first bad record"], SERIES[2], 422),
]
xs = [24, 206, 388, 570]
anchors_x = [306, 350, 396, 440]
for (head, order, types, rule, col, _), x, ax in zip(cols, xs, anchors_x):
    s.rect(x, 120, 166, 176, fill=PANEL, stroke=AXIS)
    s.rect(x, 120, 166, 5, fill=col, rx=2)
    s.text(x + 12, 146, head, size=14, weight=600)
    s.text(x + 12, 164, order, size=11, fill=INK2)
    for i, t in enumerate(types):
        s.text(x + 12, 188 + i * 17, t, size=12, mono=True)
    for i, t in enumerate(rule):
        s.text(x + 12, 248 + i * 16, t, size=11, fill=INK2)
    s.arrow(ax, 80, x + 83, 118, stroke=AXIS)
s.rect(24, 310, 712, 30, fill="#ffffff", stroke=AXIS)
s.text(36, 329, "influence order:", size=12, weight=600)
s.text(140, 329, "Address, Visibility, Autonomy, HeldBy", size=12, mono=True)
s.text(420, 329, "who may see a line, who may start or leave", size=12, fill=INK2)
save(s, "studs.svg")

# ------------------------------------------------------------ 2. the honest order on a number line
cases = D["cases"]
lim = D["limit"]
W, H = 760, 134 + 34 * len(cases) + 166
s = Svg(W, H, "The honest order: cost against a limit, four verdicts",
        "Each row is a certified set for a cost compared with a limit of 100 by the example's compare "
        "function, with the verdict it returned: ACCEPT when the whole set is below the limit, REFUSE "
        "when it is all at or above, INCONCLUSIVE when it straddles, COULD-NOT-LOOK when nobody looked "
        "or the clocks differ. Below, the order on verdicts and how 200,000 random refinements moved them.")
s.text(24, 30, "The honest order: is the cost certainly under the limit?", size=14, weight=600)
s.text(24, 48, "Each bar is a certified set K for the cost; the verdict is what compare() returned (cargo run --example proving_ground).",
       size=11, fill=INK2)
x0, x1 = 250, 560
lo_v, hi_v = 40, 140


def X(v):
    return x0 + (v - lo_v) / (hi_v - lo_v) * (x1 - x0)


top = 86
bottom = top + 34 * len(cases)
for t in range(40, 141, 20):
    s.line(X(t), top - 6, X(t), bottom, stroke=GRID)
    s.text(X(t), bottom + 16, str(t), size=11, fill=INK2, anchor="middle")
s.line(X(lim), top - 10, X(lim), bottom, stroke=INK2, dash="5 4", sw=1.5)
s.text(X(lim), top - 14, f"limit {lim}", size=11, fill=INK2, anchor="middle")
for i, c in enumerate(cases):
    y = top + 14 + 34 * i
    s.text(24, y + 4, c["label"], size=12)
    if c["lo"] is not None:
        col = SERIES[0] if c["clock"] == 1 else SERIES[1]
        s.rect(X(c["lo"]), y - 5, max(X(c["hi"]) - X(c["lo"]), 3), 10, fill=col, rx=4)
        if c["clock"] != 1:
            s.text(X(c["hi"]) + 6, y + 4, "clock 2", size=11, fill=INK2)
    else:
        s.rect(x0, y - 5, x1 - x0, 10, fill="none", stroke=GREY, rx=4, extra='stroke-dasharray="4 3"')
        s.text(X(75), y + 4, "no set", size=11, fill=INK2, anchor="middle")
    chip(s, 590, y, c["code"], w=150)

# Hasse diagram with the refinement campaign's transitions
hy = bottom + 40
s.text(24, hy, "The order on verdicts, and where 200,000 refinements moved them", size=13, weight=600)
names = ["COULD-NOT-LOOK", "INCONCLUSIVE", "ACCEPT", "REFUSE"]
T = D["trans"]
pos = {"COULD-NOT-LOOK": (110, hy + 92), "INCONCLUSIVE": (330, hy + 92),
       "ACCEPT": (560, hy + 48), "REFUSE": (560, hy + 112)}
cw = 132
for a, b in [("COULD-NOT-LOOK", "INCONCLUSIVE"), ("INCONCLUSIVE", "ACCEPT"), ("INCONCLUSIVE", "REFUSE")]:
    (ax, ay), (bx, by) = pos[a], pos[b]
    s.arrow(ax + cw / 2 + 2, ay - 3, bx - cw / 2 - 4, by - 3, stroke=INK2)
    n = T[names.index(a)][names.index(b)]
    s.text((ax + bx) / 2, (ay + by) / 2 - 10, f"{n:,}", size=11, fill=INK2, anchor="middle")
for k, (px, py) in pos.items():
    chip(s, px - cw / 2, py, k, w=cw)
i_cnl = names.index("COULD-NOT-LOOK")
s.text(44, hy + 128, f"and straight from COULD-NOT-LOOK to ACCEPT {T[i_cnl][2]:,}, to REFUSE {T[i_cnl][3]:,}",
       size=11, fill=INK2)
down = sum(T[i][j] for i in range(4) for j in range(4)
           if [0, 1, 2, 2][j] < [0, 1, 2, 2][i]) + T[2][3] + T[3][2]
s.text(44, hy + 146, f"moved down, or between ACCEPT and REFUSE: {down}", size=11, fill=INK, weight=600)
save(s, "honest-order.svg")

# ------------------------------------------------------------ 3. provenance as a meet
P = ["DRAWN", "SIMULATED", "SHADOWED", "REAL"]
s = Svg(760, 320, "Provenance is a meet on a four-step ladder",
        "Left: the ladder DRAWN < SIMULATED < SHADOWED < REAL. Middle: the table of weakest(a, b) as "
        "returned by the crate, which is the minimum. Right: a derived claim, a real reading combined "
        "with a shadowed estimate, a simulated model and a drawn constant, ends DRAWN.")
s.text(24, 30, "Provenance is a meet: a claim is only as real as its least real input", size=14, weight=600)
for i, p in enumerate(P):
    y = 250 - i * 52
    s.rect(30, y - 18, 130, 30, fill=seq(0.15 + 0.25 * i), stroke=AXIS)
    s.text(95, y + 2, p, size=12, anchor="middle", weight=600, mono=True,
           fill="#ffffff" if i >= 2 else INK)
    if i < 3:
        s.arrow(95, y - 20, 95, y - 32, stroke=INK2)
s.text(95, 282, "least real at the bottom", size=11, fill=INK2, anchor="middle")
# meet table
mx, my, cell = 250, 84, 52
s.text(mx + 2 * cell + 40, 60, "weakest(a, b), from the crate", size=12, fill=INK2, anchor="middle")
for j, p in enumerate(P):
    s.text(mx + 80 + j * cell + cell / 2, my - 6, p[:4], size=11, fill=INK2, anchor="middle", mono=True)
for i, p in enumerate(P):
    s.text(mx + 72, my + i * cell + cell / 2 + 4, p, size=11, fill=INK2, anchor="end", mono=True)
    for j in range(4):
        k = D["meet"][i][j]
        x, y = mx + 80 + j * cell, my + i * cell
        s.rect(x + 1, y + 1, cell - 2, cell - 2, fill=seq(0.15 + 0.25 * k), rx=4)
        s.text(x + cell / 2, y + cell / 2 + 4, P[k][:4], size=11, anchor="middle", mono=True,
               fill="#ffffff" if k >= 2 else INK)
# derived chain
dx = 590
s.text(dx + 70, 60, "one derived claim", size=12, fill=INK2, anchor="middle")
steps = ["reading", "+ shadow", "+ model", "× constant"]
for i, (st, lab) in enumerate(zip(steps, D["derived"])):
    y = 84 + i * 52
    k = P.index(lab)
    s.rect(dx, y, 140, 38, fill=seq(0.15 + 0.25 * k), stroke=AXIS)
    s.text(dx + 10, y + 16, st, size=11, fill="#ffffff" if k >= 2 else INK2)
    s.text(dx + 10, y + 31, lab, size=12, weight=600, mono=True, fill="#ffffff" if k >= 2 else INK)
    if i < 3:
        s.arrow(dx + 70, y + 40, dx + 70, y + 50, stroke=INK2)
save(s, "provenance.svg")

# ------------------------------------------------------------ 4. the chain and where a flip is reported
F = D["flips"]
n = D["n"]
s = Svg(760, 560, "Where a flipped bit is reported",
        "Top: a six-record chain; each head hashes the previous head and the row. One bit flipped in "
        "record 3 is reported at record 3 by a verifier that reads stored heads. Bottom: every bit of "
        "the log flipped once, under four set-ups; each dot is one flipped byte, placed at the sequence "
        "number the verifier reported.")
s.text(24, 30, "A chain names the record that holds a flipped bit, when it stores its heads", size=14, weight=600)
bx, bw, gap, gw = 24, 88, 16, 70
s.rect(bx, 54, gw, 52, fill=PANEL, stroke=AXIS)
s.text(bx + gw / 2, 76, "genesis", size=12, anchor="middle", weight=600)
s.text(bx + gw / 2, 94, "seq 0", size=11, anchor="middle", fill=INK2)
walk = D["walk"]
for i in range(n):
    x = bx + gw + gap + i * (bw + gap)
    bad = walk[i].startswith("FAIL")
    flipped = i == 2
    s.rect(x, 54, bw, 52, fill=PANEL, stroke=CRITICAL if flipped else AXIS, sw=2 if flipped else 1)
    s.text(x + 8, 74, f"record {i + 1}", size=12, weight=600)
    s.text(x + 8, 94, D["heads"][i], size=11, mono=True, fill=INK2)
    s.arrow(x - gap + 2, 80, x - 2, 80, stroke=INK2)
    if flipped:
        s.text(x + bw / 2, 124, "one bit flipped", size=11, anchor="middle", fill=INK)
    col = GOOD if not bad else CRITICAL
    s.rect(x + 4, 132, bw - 8, 20, fill=TINT["ACCEPT" if not bad else "REFUSE"], stroke=col, rx=10)
    s.text(x + bw / 2, 146, "ok" if not bad else "FAIL seq=3", size=11, anchor="middle", mono=True, weight=600)
s.text(bx + gw / 2, 146, "verifier:", size=11, anchor="middle", fill=INK2)
s.text(24, 176, "Verifier::push with stored heads and the anchor; after the first failure every call returns that failure, "
       "and finish() does too.", size=11, fill=INK2)

# small multiples: reported seq against flipped byte
py0 = 206
ph = 70
for k, c in enumerate(F):
    top = py0 + k * 86
    x0, x1 = 210, 736
    L = c["len"]
    s.text(24, top + 18, c["name"], size=12, weight=600)
    s.text(24, top + 34, f"{L} bytes, {8 * L} flips", size=11, fill=INK2)
    # regions
    reg = c["region"]
    start = 0
    for b in range(1, L + 1):
        if b == L or reg[b] != reg[start]:
            xa = x0 + start / L * (x1 - x0)
            xb = x0 + b / L * (x1 - x0)
            s.rect(xa, top, xb - xa, ph - 14, fill="#f6f7f9" if reg[start] % 2 == 0 else "#eceef1", rx=0)
            s.text((xa + xb) / 2, top - 4, "genesis" if reg[start] == 0 else f"rec {reg[start]}",
                   size=10, fill=INK2, anchor="middle")
            start = b
    # y: seq 0..n+1 and "passed"
    def Y(v):
        if v < 0:
            return top + ph - 18
        return top + 4 + (n + 1 - v) / (n + 1) * (ph - 30)
    for b, v in c["points"]:
        x = x0 + (b + 0.5) / L * (x1 - x0)
        if v < 0:
            col = GREY
        elif v == reg[b]:
            col = SERIES[0]
        elif v == n + 1:
            col = SERIES[1]
        else:
            col = SERIES[2]
        s.circle(x, Y(v), r=2.6, fill=col, stroke="none", sw=0)
    s.text(x0 - 6, Y(0) + 4, "0", size=9, fill=INK2, anchor="end")
    s.text(x0 - 6, Y(n + 1) + 4, "N+1", size=9, fill=INK2, anchor="end")
    if any(v < 0 for _, v in c["points"]):
        s.text(x0 - 6, Y(-1) + 4, "OK-UNANCH.", size=9, fill=INK2, anchor="end")
ly = py0 + 4 * 86 + 2
items = [(SERIES[0], "at the flipped record"), (SERIES[2], "at another record"),
         (SERIES[1], "only at the end (N+1)"), (GREY, "passed as OK-UNANCHORED")]
xx = 24
for col, lab in items:
    s.circle(xx + 4, ly, r=4, fill=col, stroke="none", sw=0)
    s.text(xx + 14, ly + 4, lab, size=11, fill=INK2)
    xx += 40 + len(lab) * 6.3
save(s, "chain-flip.svg")

# ------------------------------------------------------------ 5. the autonomy ladder
lad = D["ladder"]
cols5 = ["respond", "start", "leave room", "respond", "start", "leave room"]
s = Svg(760, 300, "The autonomy ladder's permits table, read as sets",
        "Left: Autonomy::permits for each rung, prompted and unprompted. Unprompted permissions grow up "
        "the ladder; prompted ones do not, because a fixture may leave its room when prompted and a "
        "shopkeeper or guard never may. Right: the rungs ordered by inclusion of their permission sets.")
s.text(24, 30, "Autonomy is two-dimensional: the permits table, read as sets", size=14, weight=600)
gx, gy, cw2, ch = 120, 78, 56, 34
s.text(gx + 1.5 * cw2, 56, "prompted", size=12, fill=INK2, anchor="middle")
s.text(gx + 4.5 * cw2, 56, "unprompted", size=12, fill=INK2, anchor="middle")
for j, cname in enumerate(cols5):
    s.text(gx + j * cw2 + cw2 / 2, gy - 6, cname, size=10, fill=INK2, anchor="middle")
s.rect(gx + 2 * cw2 - 2, gy - 2, cw2 + 4, ch * 5 + 4, fill="none", stroke=INK, rx=6, sw=1.5)
for i, (name, mask) in enumerate(lad):
    y = gy + i * ch
    s.text(gx - 10, y + ch / 2 + 4, name, size=12, anchor="end", mono=True)
    for j in range(6):
        ok = bool(mask >> j & 1)
        s.rect(gx + j * cw2 + 2, y + 2, cw2 - 4, ch - 4, fill=TINT["ACCEPT" if ok else "REFUSE"],
               stroke=GOOD if ok else CRITICAL, rx=6)
        s.text(gx + j * cw2 + cw2 / 2, y + ch / 2 + 4, "yes" if ok else "no", size=11, anchor="middle")
s.text(gx, gy + 5 * ch + 22, "ladder order: fixture < shopkeeper < guard < tutor < officer", size=11, fill=INK2)
s.text(gx, gy + 5 * ch + 38, "boxed column: a fixture leaves when prompted; a shopkeeper and a guard never do", size=11, fill=INK2)
# inclusion Hasse diagram
sets = {nm: m for nm, m in lad}
names5 = [nm for nm, _ in lad]
hx = 520
place = {"shopkeeper": (hx + 90, 236), "fixture": (hx + 20, 160), "guard": (hx + 160, 160),
         "tutor": (hx + 90, 84), "officer": (hx + 90, 84)}
s.text(hx + 90, 56, "ordered by inclusion of permission sets", size=12, fill=INK2, anchor="middle")
drawn = set()
for a in names5:
    for b in names5:
        if a == b or sets[a] == sets[b]:
            continue
        if sets[a] & ~sets[b] == 0:  # a below b; draw only covering pairs
            if any(sets[a] & ~sets[c] == 0 and sets[c] & ~sets[b] == 0 and sets[c] not in (sets[a], sets[b])
                   for c in names5):
                continue
            key = (place[a], place[b])
            if key in drawn:
                continue
            drawn.add(key)
            (ax, ay), (bx2, by) = place[a], place[b]
            s.line(ax, ay - 12, bx2, by + 12, stroke=INK2, sw=1.5)
for nm in ["shopkeeper", "fixture", "guard"]:
    px, py = place[nm]
    s.rect(px - 46, py - 12, 92, 24, fill=PANEL, stroke=AXIS, rx=12)
    s.text(px, py + 4, nm, size=12, anchor="middle", mono=True)
px, py = place["tutor"]
s.rect(px - 70, py - 12, 140, 24, fill=PANEL, stroke=AXIS, rx=12)
s.text(px, py + 4, "tutor = officer", size=12, anchor="middle", mono=True)
s.text(hx + 90, 272, "fixture and guard: incomparable", size=11, fill=INK2, anchor="middle")
save(s, "ladder.svg")
