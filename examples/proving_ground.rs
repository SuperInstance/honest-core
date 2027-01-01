//! Prints every number in the README, using only the crate's public API.
//!
//! ```text
//! cargo run --release --example proving_ground          # the README's tables
//! cargo run --release --example proving_ground -- json  # the same run as JSON, for docs/figures
//! ```
//!
//! Five parts: the honest order (a four-way `compare` written here over the
//! crate's `Value`, `ClockId` and `Verdict`, since 0.1 ships the verdicts but
//! not the comparison), provenance as a meet, the record chain under bit
//! flips, the pinned ledger-contract run, and the autonomy ladder's permits
//! table. Every random case comes from a fixed SplitMix64 seed, so every run
//! prints the same numbers.

use honest_core::sha256::hex;
use honest_core::{
    flip_campaign, Act, Anchor, Autonomy, Cert, Chain, Claim, ClockId, Digest, Outcome, Provenance,
    Refusal, Value, Verdict, Verifier,
};
use std::fmt::Write as _;

// ------------------------------------------------------------------ rng

struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next_u64() % n
    }
    fn range(&mut self, lo: i64, hi: i64) -> i64 {
        lo + self.below((hi - lo + 1) as u64) as i64
    }
}

// ------------------------------------------------------- 1. honest order

/// An honest quantity reduced to what `compare` needs: a certified set
/// `[lo, hi]` of exact rationals on one clock, or `None` (nobody looked).
#[derive(Clone, Copy)]
struct Honest {
    clock: ClockId,
    k: Option<(Value, Value)>,
}

/// The honest order: is x certainly below y?
fn compare(x: Honest, y: Honest) -> Verdict {
    let ((xl, xh), (yl, yh)) = match (x.k, y.k) {
        (Some(a), Some(b)) if x.clock == y.clock => (a, b),
        _ => return Verdict::CouldNotLook,
    };
    if xh < yl {
        Verdict::Accept
    } else if xl >= yh {
        Verdict::refuse_with(Refusal::Budget, Cert::new("example/cost-lo", "units", xl))
    } else {
        Verdict::Inconclusive
    }
}

/// Height in the honest order: COULD-NOT-LOOK 0 < INCONCLUSIVE 1 < ACCEPT, REFUSE 2.
fn height(v: &Verdict) -> u8 {
    match v {
        Verdict::CouldNotLook => 0,
        Verdict::Inconclusive => 1,
        _ => 2,
    }
}

fn idx(v: &Verdict) -> usize {
    match v {
        Verdict::CouldNotLook => 0,
        Verdict::Inconclusive => 1,
        Verdict::Accept => 2,
        _ => 3,
    }
}

const VNAMES: [&str; 4] = ["COULD-NOT-LOOK", "INCONCLUSIVE", "ACCEPT", "REFUSE"];

/// Integer grid interval `[a/d, b/d]`.
fn iv(a: i64, b: i64, d: u64) -> (Value, Value) {
    (Value::ratio(a, d).unwrap(), Value::ratio(b, d).unwrap())
}

struct Grid {
    a: i64,
    b: i64,
    d: u64,
}

fn random_grid(r: &mut Rng) -> Grid {
    let d = 1 + r.below(64);
    let a = r.range(-1000, 1000);
    let b = a + r.below(400) as i64; // b == a: an exact (point) certificate
    Grid { a, b, d }
}

fn refine(r: &mut Rng, g: &Grid) -> Grid {
    let a = g.a + r.below((g.b - g.a + 1) as u64) as i64;
    let b = a + r.below((g.b - a + 1) as u64) as i64;
    Grid { a, b, d: g.d }
}

struct OrderStats {
    cases: u64,
    trans: [[u64; 4]; 4],
    down: u64,
    flips: u64,
    sound_checks: u64,
    sound_viol: u64,
    coarse_cases: u64,
    coarse_flips: u64,
    coarse_up: u64,
    decided: u64,
    decided_lost: u64,
}

fn honest_order_campaign() -> OrderStats {
    let mut r = Rng(20_261_229);
    let c = ClockId(1);
    let mut s = OrderStats {
        cases: 200_000,
        trans: [[0; 4]; 4],
        down: 0,
        flips: 0,
        sound_checks: 0,
        sound_viol: 0,
        coarse_cases: 0,
        coarse_flips: 0,
        coarse_up: 0,
        decided: 0,
        decided_lost: 0,
    };
    for _ in 0..s.cases {
        let gx = random_grid(&mut r);
        let gy = random_grid(&mut r);
        // 10% of cases: one side has not been looked at yet (⊥)
        let bottom = if r.below(10) == 0 { 1 + r.below(2) } else { 0 };
        let mk = |g: &Grid, none: bool| Honest {
            clock: c,
            k: if none { None } else { Some(iv(g.a, g.b, g.d)) },
        };
        let x = mk(&gx, bottom == 1);
        let y = mk(&gy, bottom == 2);
        let before = compare(x, y);
        // refine: anything refines ⊥ (half the time it stays ⊥)
        let rx = refine(&mut r, &gx);
        let ry = refine(&mut r, &gy);
        let stay = r.below(2) == 0;
        let x2 = mk(&rx, bottom == 1 && stay);
        let y2 = mk(&ry, bottom == 2 && stay);
        let after = compare(x2, y2);
        s.trans[idx(&before)][idx(&after)] += 1;
        if height(&after) < height(&before) {
            s.down += 1;
        }
        if height(&before) == 2 && after.code() != before.code() {
            s.flips += 1;
        }
        // soundness: true values anywhere in the certified sets (both sets known)
        if bottom == 0 {
            for _ in 0..4 {
                let tx =
                    Value::ratio(gx.a + r.below((gx.b - gx.a + 1) as u64) as i64, gx.d).unwrap();
                let ty =
                    Value::ratio(gy.a + r.below((gy.b - gy.a + 1) as u64) as i64, gy.d).unwrap();
                s.sound_checks += 1;
                let bad = match before {
                    Verdict::Accept => tx >= ty,
                    Verdict::Refuse { .. } => tx < ty,
                    _ => false,
                };
                if bad {
                    s.sound_viol += 1;
                }
            }
            // coarsen (lean): any superset
            let cx = Grid {
                a: gx.a - r.below(300) as i64,
                b: gx.b + r.below(300) as i64,
                d: gx.d,
            };
            let cy = Grid {
                a: gy.a - r.below(300) as i64,
                b: gy.b + r.below(300) as i64,
                d: gy.d,
            };
            let coarse = compare(mk(&cx, false), mk(&cy, false));
            s.coarse_cases += 1;
            if height(&before) == 2 {
                s.decided += 1;
                if height(&coarse) == 2 && coarse.code() != before.code() {
                    s.coarse_flips += 1;
                }
                if height(&coarse) < 2 {
                    s.decided_lost += 1;
                }
            }
            if height(&coarse) > height(&before) {
                s.coarse_up += 1;
            }
        }
    }
    s
}

struct Case {
    label: &'static str,
    lo: Option<i64>,
    hi: Option<i64>,
    clock: u32,
    code: &'static str,
}

/// Label, certified set (None: nobody looked), clock.
type CaseSpec = (&'static str, Option<(i64, i64)>, u32);

/// The cases drawn in docs/figures/honest-order.svg: cost against a limit of 100.
fn figure_cases() -> (i64, Vec<Case>) {
    let limit = Honest {
        clock: ClockId(1),
        k: Some(iv(100, 100, 1)),
    };
    let spec: [CaseSpec; 7] = [
        ("cost in [60, 90]", Some((60, 90)), 1),
        ("cost in [80, 120]", Some((80, 120)), 1),
        ("[80, 120] refined to [84, 96]", Some((84, 96)), 1),
        ("cost in [104, 130]", Some((104, 130)), 1),
        ("[60, 90] coarsened to [50, 110]", Some((50, 110)), 1),
        ("cost in [60, 90], other clock", Some((60, 90)), 2),
        ("nobody looked", None, 1),
    ];
    let cases = spec
        .iter()
        .map(|&(label, k, clock)| {
            let x = Honest {
                clock: ClockId(clock),
                k: k.map(|(a, b)| iv(a, b, 1)),
            };
            Case {
                label,
                lo: k.map(|p| p.0),
                hi: k.map(|p| p.1),
                clock,
                code: compare(x, limit).code(),
            }
        })
        .collect();
    (100, cases)
}

// ------------------------------------------------------- 2. provenance

struct ProvStats {
    meet: [[usize; 4]; 4],
    triples: u64,
    viol: u64,
    empty_is_none: bool,
    derived: [&'static str; 4],
}

fn provenance_checks() -> ProvStats {
    let all = Provenance::ALL;
    let pos = |p: Provenance| all.iter().position(|q| *q == p).unwrap();
    let mut meet = [[0; 4]; 4];
    for (i, a) in all.iter().enumerate() {
        for (j, b) in all.iter().enumerate() {
            meet[i][j] = pos(a.weakest(*b));
        }
    }
    let (mut triples, mut viol) = (0, 0);
    for a in all {
        for b in all {
            for c in all {
                triples += 1;
                let assoc = a.weakest(b).weakest(c) == a.weakest(b.weakest(c));
                let comm = a.weakest(b) == b.weakest(a);
                let idem = a.weakest(a) == a;
                let below = a.weakest(b) <= a && a.weakest(b) <= b;
                // greatest lower bound: any c below both is below the meet
                let glb = !(c <= a && c <= b) || c <= a.weakest(b);
                let list = Provenance::of_inputs([a, b, c]) == Some(a.weakest(b).weakest(c));
                if !(assoc && comm && idem && below && glb && list) {
                    viol += 1;
                }
            }
        }
    }
    // a reading, through a model, with a drawn constant
    let reading = Claim::new(21.5f32, Provenance::Real);
    let shadow = Claim::new(0.25f32, Provenance::Shadowed);
    let model = Claim::new(0.5f32, Provenance::Simulated);
    let constant = Claim::new(2.0f32, Provenance::Drawn);
    let s1 = reading.zip_with(shadow, |a, b| a + b);
    let s2 = s1.zip_with(model, |a, b| a + b);
    let s3 = s2.zip_with(constant, |a, b| a * b);
    ProvStats {
        meet,
        triples,
        viol,
        empty_is_none: Provenance::of_inputs([]).is_none(),
        derived: [
            reading.provenance().code(),
            s1.provenance().code(),
            s2.provenance().code(),
            s3.provenance().code(),
        ],
    }
}

// ------------------------------------------------------- 3. chain flips

const DOMAIN: &[u8] = b"demo";
const GEN: &[u8] = b"declared constraints v1";
const ROW: usize = 16;
const N: usize = 6;

fn rows() -> Vec<[u8; ROW]> {
    (1..=N)
        .map(|i| {
            let mut r = *b"reading 0? = 21C";
            r[9] = b'0' + i as u8;
            r
        })
        .collect()
}

/// The log as bytes: genesis, then per record the row and (optionally) the
/// stored head.
fn log_bytes(stored: bool) -> (Vec<u8>, Anchor) {
    let mut c = Chain::new(DOMAIN, GEN);
    let mut buf = GEN.to_vec();
    for r in rows() {
        let h = c.append(&r);
        buf.extend_from_slice(&r);
        if stored {
            buf.extend_from_slice(&h);
        }
    }
    (buf, c.anchor())
}

/// Verify a log image; Ok(true) anchored pass, Ok(false) unanchored pass,
/// Err(seq) of the first failure.
fn verify_small(buf: &[u8], stored: bool, anchor: Option<&Anchor>) -> Result<bool, u64> {
    let (g, rest) = buf.split_at(GEN.len());
    let mut v = Verifier::new(DOMAIN, g, anchor).map_err(|f| f.seq)?;
    let line = if stored { ROW + 32 } else { ROW };
    for l in rest.chunks_exact(line) {
        let head: Option<Digest> = if stored {
            Some(l[ROW..].try_into().unwrap())
        } else {
            None
        };
        v.push(&l[..ROW], head.as_ref(), true).map_err(|f| f.seq)?;
    }
    match v.finish().map_err(|f| f.seq)? {
        Outcome::Anchored { .. } => Ok(true),
        Outcome::Unanchored { .. } => Ok(false),
    }
}

struct FlipConfig {
    name: &'static str,
    stored: bool,
    anchored: bool,
    flips: u64,
    at_record: u64,
    at_end: u64,
    unanchored_pass: u64,
    elsewhere: u64,
    other: u64,
    points: Vec<(usize, i64)>, // (byte index, reported seq; -1 = passed unanchored)
    region: Vec<u64>,          // which record each byte belongs to (0 = genesis)
}

fn flip_configs() -> Vec<FlipConfig> {
    let mut out = Vec::new();
    for (name, stored, anchored) in [
        ("stored heads + anchor", true, true),
        ("anchor only", false, true),
        ("stored heads, no anchor", true, false),
        ("neither", false, false),
    ] {
        let (mut buf, anchor) = log_bytes(stored);
        let a = if anchored { Some(&anchor) } else { None };
        let line = if stored { ROW + 32 } else { ROW };
        let owner = |byte: usize| -> u64 {
            if byte < GEN.len() {
                0
            } else {
                ((byte - GEN.len()) / line) as u64 + 1
            }
        };
        let mut c = FlipConfig {
            name,
            stored,
            anchored,
            flips: 0,
            at_record: 0,
            at_end: 0,
            unanchored_pass: 0,
            elsewhere: 0,
            other: 0,
            points: Vec::new(),
            region: (0..buf.len()).map(owner).collect(),
        };
        assert_eq!(verify_small(&buf, stored, a), Ok(anchored));
        for bit in 0..buf.len() * 8 {
            let (byte, mask) = (bit / 8, 1u8 << (bit % 8));
            buf[byte] ^= mask;
            let got = verify_small(&buf, stored, a);
            buf[byte] ^= mask;
            c.flips += 1;
            let rep = match got {
                Err(seq) => {
                    if seq == owner(byte) {
                        c.at_record += 1;
                    } else if seq == N as u64 + 1 {
                        c.at_end += 1;
                    } else {
                        c.elsewhere += 1;
                    }
                    seq as i64
                }
                Ok(false) => {
                    c.unanchored_pass += 1;
                    -1
                }
                Ok(true) => {
                    c.other += 1;
                    -2
                }
            };
            if bit % 8 == 0 {
                c.points.push((byte, rep));
            }
        }
        out.push(c);
    }
    out
}

/// A consistent rewrite: record 3 edited and every later head recomputed.
fn rewrite_checks() -> (String, String) {
    let (_, anchor) = log_bytes(true);
    let mut c = Chain::new(DOMAIN, GEN);
    let mut buf = GEN.to_vec();
    for (i, r) in rows().into_iter().enumerate() {
        let r = if i == 2 { *b"reading 03 = 99C" } else { r };
        let h = c.append(&r);
        buf.extend_from_slice(&r);
        buf.extend_from_slice(&h);
    }
    let show = |x: Result<bool, u64>| match x {
        Ok(true) => "ANCHORED".to_string(),
        Ok(false) => "OK-UNANCHORED".to_string(),
        Err(s) => format!("FAIL seq={s}"),
    };
    (
        show(verify_small(&buf, true, None)),
        show(verify_small(&buf, true, Some(&anchor))),
    )
}

/// The small chain's heads (hex prefixes) and the walk-through of one flip.
fn small_chain_walk() -> (Vec<String>, Vec<String>) {
    let (mut buf, anchor) = log_bytes(true);
    let heads: Vec<String> = (0..N)
        .map(|i| {
            let off = GEN.len() + i * (ROW + 32) + ROW;
            let d: Digest = buf[off..off + 32].try_into().unwrap();
            String::from_utf8(hex(&d)[..8].to_vec()).unwrap()
        })
        .collect();
    // flip one bit in record 3's row and feed the verifier record by record
    let byte = GEN.len() + 2 * (ROW + 32) + 13;
    buf[byte] ^= 0x01;
    let (_, rest) = buf.split_at(GEN.len());
    let mut v = Verifier::new(DOMAIN, GEN, Some(&anchor)).unwrap();
    let mut walk = Vec::new();
    for l in rest.chunks_exact(ROW + 32) {
        let head: Digest = l[ROW..].try_into().unwrap();
        walk.push(match v.push(&l[..ROW], Some(&head), true) {
            Ok(_) => "ok".to_string(),
            Err(f) => format!("{f}"),
        });
    }
    walk.push(match v.finish() {
        Ok(o) => format!("{o:?}"),
        Err(f) => format!("{f}"),
    });
    (heads, walk)
}

// ------------------------------------------------ 4. the pinned run (LCv0)

const PIN_GENESIS: &[u8] = include_bytes!("../tests/vectors/genesis.bin");
const PIN_RECORDS: &[u8] = include_bytes!("../tests/vectors/records.bin");
const LINE: usize = 160;
const REC: usize = 128;

fn verify_pinned(genesis: &[u8], records: &[u8], a: &Anchor) -> Result<(), u64> {
    let mut v = Verifier::new(b"LCv0", genesis, Some(a)).map_err(|f| f.seq)?;
    let mut lines = records.chunks_exact(LINE);
    for line in &mut lines {
        let stored: Digest = line[REC..].try_into().unwrap();
        v.push(&line[..REC], Some(&stored), true)
            .map_err(|f| f.seq)?;
    }
    if !lines.remainder().is_empty() {
        return Err(v.records() + 1);
    }
    v.finish().map(|_| ()).map_err(|f| f.seq)
}

struct Pinned {
    head: String,
    genesis_flips: u64,
    record_flips: u64,
}

fn pinned() -> Pinned {
    let mut c = Chain::new(b"LCv0", PIN_GENESIS);
    for line in PIN_RECORDS.chunks_exact(LINE) {
        c.append(&line[..REC]);
    }
    let a = c.anchor();
    let head = String::from_utf8(hex(&a.head).to_vec()).unwrap();
    assert_eq!(verify_pinned(PIN_GENESIS, PIN_RECORDS, &a), Ok(()));
    let mut g = PIN_GENESIS.to_vec();
    let genesis_flips = flip_campaign(
        &mut g,
        0..PIN_GENESIS.len() * 8,
        |g| verify_pinned(g, PIN_RECORDS, &a),
        |_| 0,
    )
    .expect("every genesis flip is reported at seq 0");
    let mut buf = PIN_RECORDS.to_vec();
    let last = 1999 * LINE * 8;
    let bits = (0..LINE * 8)
        .chain(1000 * LINE * 8..1001 * LINE * 8)
        .chain(last..last + LINE * 8)
        .chain((0..PIN_RECORDS.len() * 8).step_by(7919));
    let record_flips = flip_campaign(
        &mut buf,
        bits,
        |b| verify_pinned(PIN_GENESIS, b, &a),
        |byte| (byte / LINE) as u64 + 1,
    )
    .expect("every record flip is reported at its line");
    Pinned {
        head,
        genesis_flips,
        record_flips,
    }
}

// ------------------------------------------------------- 5. the ladder

/// Bit 0..6: respond/start/leave, prompted then unprompted.
fn permit_set(r: Autonomy) -> u8 {
    let mut m = 0;
    for (i, act) in [Act::Respond, Act::Start, Act::LeaveRoom]
        .into_iter()
        .enumerate()
    {
        if r.permits(act, true) {
            m |= 1 << i;
        }
        if r.permits(act, false) {
            m |= 1 << (i + 3);
        }
    }
    m
}

// ------------------------------------------------------------------ main

fn yn(b: bool) -> &'static str {
    if b {
        "yes"
    } else {
        "no"
    }
}

fn main() {
    let json = std::env::args().any(|a| a == "json");
    let s = honest_order_campaign();
    let (limit, cases) = figure_cases();
    let p = provenance_checks();
    let flips = flip_configs();
    let (rw_unanchored, rw_anchored) = rewrite_checks();
    let (heads, walk) = small_chain_walk();
    let pin = pinned();

    if json {
        let mut o = String::from("{");
        write!(o, "\"limit\":{limit},\"cases\":[").unwrap();
        for (i, c) in cases.iter().enumerate() {
            let num = |x: Option<i64>| x.map_or("null".to_string(), |v| v.to_string());
            write!(
                o,
                "{}{{\"label\":\"{}\",\"lo\":{},\"hi\":{},\"clock\":{},\"code\":\"{}\"}}",
                if i > 0 { "," } else { "" },
                c.label,
                num(c.lo),
                num(c.hi),
                c.clock,
                c.code
            )
            .unwrap();
        }
        write!(o, "],\"trans\":{:?}", s.trans).unwrap();
        write!(o, ",\"meet\":{:?}", p.meet).unwrap();
        write!(o, ",\"derived\":{:?}", p.derived).unwrap();
        write!(o, ",\"heads\":{heads:?},\"walk\":{walk:?}").unwrap();
        write!(o, ",\"gen_len\":{},\"row\":{ROW},\"n\":{N}", GEN.len()).unwrap();
        o.push_str(",\"flips\":[");
        for (i, c) in flips.iter().enumerate() {
            write!(
                o,
                "{}{{\"name\":\"{}\",\"stored\":{},\"anchored\":{},\"len\":{},\"points\":{:?},\"region\":{:?}}}",
                if i > 0 { "," } else { "" },
                c.name,
                c.stored,
                c.anchored,
                c.region.len(),
                c.points.iter().map(|&(b, s)| [b as i64, s]).collect::<Vec<_>>(),
                c.region
            )
            .unwrap();
        }
        o.push_str("],\"ladder\":[");
        for (i, r) in Autonomy::ALL.into_iter().enumerate() {
            write!(
                o,
                "{}[\"{}\",{}]",
                if i > 0 { "," } else { "" },
                r.code(),
                permit_set(r)
            )
            .unwrap();
        }
        o.push_str("]}");
        println!("{o}");
        return;
    }

    println!("## 1. The honest order (compare over honest-core types)\n");
    println!("Cost against a limit of {limit} (one exact certificate on clock 1):\n");
    println!("| Case | Verdict |");
    println!("|---|---|");
    for c in &cases {
        println!("| {} | `{}` |", c.label, c.code);
    }
    println!(
        "\n{} random cases, 10% with one side not looked at; each case refined once:\n",
        s.cases
    );
    println!("| Before \\ after refinement | COULD-NOT-LOOK | INCONCLUSIVE | ACCEPT | REFUSE |");
    println!("|---|---|---|---|---|");
    for (i, row) in s.trans.iter().enumerate() {
        println!(
            "| {} | {} | {} | {} | {} |",
            VNAMES[i], row[0], row[1], row[2], row[3]
        );
    }
    println!();
    println!("| Check | Cases | Violations |");
    println!("|---|---|---|");
    println!(
        "| refinement never moves a verdict down | {} | {} |",
        s.cases, s.down
    );
    println!(
        "| refinement never turns ACCEPT into REFUSE or back | {} | {} |",
        s.cases, s.flips
    );
    println!(
        "| ACCEPT means x < y, REFUSE means x >= y, for true values drawn inside the sets | {} | {} |",
        s.sound_checks, s.sound_viol
    );
    println!(
        "| coarsening (a superset) never turns ACCEPT into REFUSE or back | {} | {} |",
        s.decided, s.coarse_flips
    );
    println!(
        "| coarsening never moves a verdict up | {} | {} |",
        s.coarse_cases, s.coarse_up
    );
    println!(
        "\nCost of leaning: coarsening turned {} of {} decided verdicts into INCONCLUSIVE.",
        s.decided_lost, s.decided
    );

    println!("\n## 2. Provenance is a meet\n");
    println!("| weakest(a, b) | DRAWN | SIMULATED | SHADOWED | REAL |");
    println!("|---|---|---|---|---|");
    for (i, row) in p.meet.iter().enumerate() {
        let names: Vec<&str> = row.iter().map(|&j| Provenance::ALL[j].code()).collect();
        println!("| {} | {} |", Provenance::ALL[i].code(), names.join(" | "));
    }
    println!(
        "\n| Check | Cases | Violations |\n|---|---|---|\n| weakest is associative, commutative, idempotent, the greatest lower bound, and of_inputs agrees | {} triples | {} |",
        p.triples, p.viol
    );
    println!(
        "\nof_inputs([]) is None: {}. A reading (REAL) + shadow (SHADOWED) + model (SIMULATED) x constant (DRAWN) is labelled, step by step: {}.",
        yn(p.empty_is_none),
        p.derived.join(" -> ")
    );

    println!("\n## 3. Where a flipped bit is reported\n");
    println!(
        "A chain of {N} records ({ROW}-byte rows, {}-byte genesis); every bit of the log flipped once:\n",
        GEN.len()
    );
    println!("| Log stores per-record heads | Anchor | Flips | Reported at the flipped record | Reported at another record | Reported at the end (seq N+1) | Passed as OK-UNANCHORED |");
    println!("|---|---|---|---|---|---|---|");
    for c in &flips {
        assert_eq!(c.other, 0, "{}", c.name);
        println!(
            "| {} | {} | {} | {} | {} | {} | {} |",
            yn(c.stored),
            yn(c.anchored),
            c.flips,
            c.at_record,
            c.elsewhere,
            c.at_end,
            c.unanchored_pass
        );
    }
    println!(
        "\nWith stored heads but no anchor, a genesis flip is reported at record 1 (the first stored head), not 0."
    );
    println!(
        "Record 3 rewritten and every later head recomputed: without an anchor `{rw_unanchored}`; with the anchor `{rw_anchored}`."
    );
    println!(
        "\nOne flipped bit in record 3, fed record by record: {}",
        walk.join(", ")
    );

    println!("\n## 4. The pinned ledger-contract v0 run\n");
    println!("| Check | Result |");
    println!("|---|---|");
    println!(
        "| replay of 2,000 records, domain LCv0, head | `{}…{}` |",
        &pin.head[..8],
        &pin.head[56..]
    );
    println!(
        "| genesis flips (every bit) reported at seq 0 | {} of {} |",
        pin.genesis_flips,
        PIN_GENESIS.len() * 8
    );
    println!(
        "| record flips (every bit of records 1, 1001, 2000, and every 7,919th bit) reported at their record | {} of {} |",
        pin.record_flips, pin.record_flips
    );

    println!("\n## 5. The autonomy ladder (Autonomy::permits)\n");
    println!("| Rung | Respond, prompted | Start, prompted | Leave room, prompted | Respond, unprompted | Start, unprompted | Leave room, unprompted |");
    println!("|---|---|---|---|---|---|---|");
    for r in Autonomy::ALL {
        let m = permit_set(r);
        let cells: Vec<&str> = (0..6).map(|i| yn(m & (1 << i) != 0)).collect();
        println!("| {} | {} |", r.code(), cells.join(" | "));
    }
    let mut unprompted_ok = true;
    let mut prompted_ok = true;
    for w in Autonomy::ALL.windows(2) {
        let (a, b) = (permit_set(w[0]), permit_set(w[1]));
        if (a >> 3) & !(b >> 3) != 0 {
            unprompted_ok = false;
        }
        if a & 7 & !(b & 7) != 0 {
            prompted_ok = false;
        }
    }
    println!(
        "\nUnprompted permissions grow along the ladder: {}. Prompted permissions grow along the ladder: {}.",
        yn(unprompted_ok),
        yn(prompted_ok)
    );
    println!("Permission sets, compared as sets:");
    for a in Autonomy::ALL {
        for b in Autonomy::ALL {
            let (x, y) = (permit_set(a), permit_set(b));
            if a < b && x == y {
                println!("- {} and {} permit the same acts", a.code(), b.code());
            } else if a < b && x & !y == 0 {
                // a's set inside b's: agrees with the ladder; not printed
            } else if a < b && y & !x == 0 {
                println!(
                    "- {} permits a strict subset of what {} permits, though it stands higher",
                    b.code(),
                    a.code()
                );
            } else if a < b {
                println!("- {} and {} are incomparable", a.code(), b.code());
            }
        }
    }
}
