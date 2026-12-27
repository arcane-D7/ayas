//! Shared result type for the in-process gates.

/// Outcome of one in-process gate (`check-deps`, `check-size`).
pub struct Outcome {
    pub ok: bool,
    pub lines: Vec<String>,
}

impl Outcome {
    pub fn pass(lines: Vec<String>) -> Self {
        Self { ok: true, lines }
    }

    pub fn fail(lines: Vec<String>) -> Self {
        Self { ok: false, lines }
    }
}
