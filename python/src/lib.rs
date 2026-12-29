//! Python bindings for honest-core. Wire shapes follow SPEC.md §6.
use ::honest_core as hc;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyDict};

fn digest(b: &[u8]) -> PyResult<hc::Digest> {
    b.try_into()
        .map_err(|_| PyValueError::new_err("a digest is 32 bytes"))
}

/// SHA-256 of `data`.
#[pyfunction]
fn sha256<'py>(py: Python<'py>, data: &[u8]) -> Bound<'py, PyBytes> {
    PyBytes::new(py, &hc::Sha256::digest_parts(&[data]))
}

/// The head of an empty chain: SHA256(domain ‖ "/genesis" ‖ genesis).
#[pyfunction]
fn genesis_head<'py>(py: Python<'py>, domain: &[u8], genesis: &[u8]) -> Bound<'py, PyBytes> {
    PyBytes::new(py, &hc::genesis_head(domain, genesis))
}

/// The next head: SHA256(domain ‖ "/record" ‖ prev ‖ row).
#[pyfunction]
fn next_head<'py>(
    py: Python<'py>,
    domain: &[u8],
    prev: &[u8],
    row: &[u8],
) -> PyResult<Bound<'py, PyBytes>> {
    Ok(PyBytes::new(
        py,
        &hc::next_head(domain, &digest(prev)?, row),
    ))
}

/// An append-only chain writer that keeps only the head and the count.
#[pyclass(module = "honest_core")]
struct Chain {
    domain: Vec<u8>,
    genesis_sha256: hc::Digest,
    head: hc::Digest,
    records: u64,
}

#[pymethods]
impl Chain {
    #[new]
    fn new(domain: &[u8], genesis: &[u8]) -> Self {
        Self {
            domain: domain.to_vec(),
            genesis_sha256: hc::Sha256::digest_parts(&[genesis]),
            head: hc::genesis_head(domain, genesis),
            records: 0,
        }
    }

    /// Append one row (bytes); returns the new head.
    fn append<'py>(&mut self, py: Python<'py>, row: &[u8]) -> Bound<'py, PyBytes> {
        self.head = hc::next_head(&self.domain, &self.head, row);
        self.records += 1;
        PyBytes::new(py, &self.head)
    }

    #[getter]
    fn head<'py>(&self, py: Python<'py>) -> Bound<'py, PyBytes> {
        PyBytes::new(py, &self.head)
    }

    #[getter]
    fn records(&self) -> u64 {
        self.records
    }

    /// The anchor: {"genesis_sha256": bytes, "records": int, "head": bytes}.
    fn anchor<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        let d = PyDict::new(py);
        d.set_item("genesis_sha256", PyBytes::new(py, &self.genesis_sha256))?;
        d.set_item("records", self.records)?;
        d.set_item("head", PyBytes::new(py, &self.head))?;
        Ok(d)
    }
}

/// Verify a chain. `rows` are the records' bytes; `stored_heads`, if given,
/// one stored head per row; `anchor` a dict as returned by `Chain.anchor()`.
/// Returns {"ok": True, "outcome": "ANCHORED"|"UNANCHORED", "records": n} or
/// {"ok": False, "seq": n, "kind": str}.
#[pyfunction]
#[pyo3(signature = (domain, genesis, rows, stored_heads=None, anchor=None))]
fn verify<'py>(
    py: Python<'py>,
    domain: &[u8],
    genesis: &[u8],
    rows: Vec<Vec<u8>>,
    stored_heads: Option<Vec<Vec<u8>>>,
    anchor: Option<Bound<'py, PyDict>>,
) -> PyResult<Bound<'py, PyDict>> {
    let anchor = match anchor {
        None => None,
        Some(a) => {
            let get = |k: &str| -> PyResult<Bound<'py, PyAny>> {
                a.get_item(k)?
                    .ok_or_else(|| PyValueError::new_err(format!("anchor lacks {k}")))
            };
            Some(hc::Anchor {
                genesis_sha256: digest(&get("genesis_sha256")?.extract::<Vec<u8>>()?)?,
                records: get("records")?.extract()?,
                head: digest(&get("head")?.extract::<Vec<u8>>()?)?,
            })
        }
    };
    if let Some(h) = &stored_heads {
        if h.len() != rows.len() {
            return Err(PyValueError::new_err("one stored head per row"));
        }
    }
    let out = PyDict::new(py);
    let fail = |f: hc::Fault| -> PyResult<Bound<'py, PyDict>> {
        let d = PyDict::new(py);
        d.set_item("ok", false)?;
        d.set_item("seq", f.seq)?;
        d.set_item("kind", format!("{:?}", f.kind))?;
        Ok(d)
    };
    let mut v = match hc::Verifier::new(domain, genesis, anchor.as_ref()) {
        Ok(v) => v,
        Err(f) => return fail(f),
    };
    for (i, row) in rows.iter().enumerate() {
        let stored = match &stored_heads {
            Some(h) => Some(digest(&h[i])?),
            None => None,
        };
        if let Err(f) = v.push(row.as_slice(), stored.as_ref(), true) {
            return fail(f);
        }
    }
    match v.finish() {
        Err(f) => fail(f),
        Ok(o) => {
            out.set_item("ok", true)?;
            let (name, n) = match o {
                hc::Outcome::Anchored { records } => ("ANCHORED", records),
                hc::Outcome::Unanchored { records } => ("UNANCHORED", records),
            };
            out.set_item("outcome", name)?;
            out.set_item("records", n)?;
            Ok(out)
        }
    }
}

/// The closed refusal vocabulary, in code order.
#[pyfunction]
fn refusal_codes() -> Vec<&'static str> {
    hc::Refusal::ALL.iter().map(|r| r.code()).collect()
}

/// The four verdict outcomes' fixed codes (refusals use their own codes).
#[pyfunction]
fn verdict_codes() -> Vec<&'static str> {
    vec!["ACCEPT", "INCONCLUSIVE", "COULD-NOT-LOOK"]
}

/// The four provenance labels, least real first.
#[pyfunction]
fn provenance_codes() -> Vec<&'static str> {
    hc::Provenance::ALL.iter().map(|p| p.code()).collect()
}

/// The least real of the given provenance labels.
#[pyfunction]
#[pyo3(signature = (*codes))]
fn weakest(codes: Vec<String>) -> PyResult<&'static str> {
    let mut ps = Vec::with_capacity(codes.len());
    for c in &codes {
        ps.push(
            hc::Provenance::from_code(c)
                .ok_or_else(|| PyValueError::new_err(format!("unknown provenance {c:?}")))?,
        );
    }
    hc::Provenance::of_inputs(ps)
        .map(|p| p.code())
        .ok_or_else(|| PyValueError::new_err("no provenance given"))
}

/// Whether a verdict dict (from any block) is an acceptance.
#[pyfunction]
fn accepted(verdict: Bound<'_, PyDict>) -> PyResult<bool> {
    let code: String = verdict
        .get_item("code")?
        .ok_or_else(|| PyValueError::new_err("verdict lacks code"))?
        .extract()?;
    Ok(code == "ACCEPT")
}

/// The autonomy ladder's rung names, lowest first.
#[pyfunction]
fn autonomy_rungs() -> Vec<&'static str> {
    hc::Autonomy::ALL.iter().map(|a| a.code()).collect()
}

/// Whether a rung permits an act ("respond", "start" or "leave_room").
/// Returns a verdict dict: ACCEPT or REFUSE-RUNG.
#[pyfunction]
#[pyo3(signature = (rung, act, prompted=false))]
fn rung_check<'py>(
    py: Python<'py>,
    rung: &str,
    act: &str,
    prompted: bool,
) -> PyResult<Bound<'py, PyDict>> {
    let r = hc::Autonomy::from_code(rung)
        .ok_or_else(|| PyValueError::new_err(format!("unknown rung {rung:?}")))?;
    let a = match act {
        "respond" => hc::Act::Respond,
        "start" => hc::Act::Start,
        "leave_room" => hc::Act::LeaveRoom,
        _ => return Err(PyValueError::new_err("act is respond, start or leave_room")),
    };
    let d = PyDict::new(py);
    d.set_item("code", r.check(a, prompted).code())?;
    d.set_item("cert", py.None())?;
    Ok(d)
}

/// W1: may `seat`, standing in `seat_room`, see a line said in `line_room`?
/// `visibility` is "room", "director" or "seat:<id>".
#[pyfunction]
fn visible_to(line_room: &str, visibility: &str, seat: &str, seat_room: &str) -> PyResult<bool> {
    let bad = |_| PyValueError::new_err("bad room address");
    let (lr, sr) = (
        hc::Address::new(line_room).map_err(bad)?,
        hc::Address::new(seat_room).map_err(bad)?,
    );
    let vis = match visibility {
        "room" => hc::Visibility::Room,
        "director" => hc::Visibility::Director,
        v => match v.strip_prefix("seat:") {
            Some(s) => hc::Visibility::Seat(s),
            None => {
                return Err(PyValueError::new_err(
                    "visibility is room, director or seat:<id>",
                ))
            }
        },
    };
    Ok(hc::visible_to(&lr, vis, seat, &sr))
}

/// Whether a string is a valid room address.
#[pyfunction]
fn is_address(s: &str) -> bool {
    hc::Address::new(s).is_ok()
}

#[pymodule]
fn honest_core(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Chain>()?;
    m.add_function(wrap_pyfunction!(sha256, m)?)?;
    m.add_function(wrap_pyfunction!(genesis_head, m)?)?;
    m.add_function(wrap_pyfunction!(next_head, m)?)?;
    m.add_function(wrap_pyfunction!(verify, m)?)?;
    m.add_function(wrap_pyfunction!(refusal_codes, m)?)?;
    m.add_function(wrap_pyfunction!(verdict_codes, m)?)?;
    m.add_function(wrap_pyfunction!(provenance_codes, m)?)?;
    m.add_function(wrap_pyfunction!(weakest, m)?)?;
    m.add_function(wrap_pyfunction!(accepted, m)?)?;
    m.add_function(wrap_pyfunction!(autonomy_rungs, m)?)?;
    m.add_function(wrap_pyfunction!(rung_check, m)?)?;
    m.add_function(wrap_pyfunction!(visible_to, m)?)?;
    m.add_function(wrap_pyfunction!(is_address, m)?)?;
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    Ok(())
}
