//! Shared plumbing for the per-function retail dump alignment modules.
//!
//! Every alignment module used to redeclare the seven-dump name list, a
//! seven-field function-metadata struct, and (in newer batches) an
//! observation-row struct. Those now alias the definitions here.
//!
//! The unit of evidence is unchanged: one [`FnMeta`] per function, plus
//! [`ObsRow`] entries holding the u32 word observed at `ea` in each of the
//! seven ranges-mapped dumps in [`DUMPS`] order.

/// The seven ranges-mapped dumps every observation row covers (kit order).
pub const DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

/// Per-function metadata backing one row of `docs/FUNCTION_ALIGNMENT.md`.
#[derive(Clone, Copy, Debug)]
pub struct FnMeta {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

/// A labelled dump observation: the u32 word seen in each of the [`DUMPS`].
#[derive(Clone, Copy, Debug)]
pub struct ObsRow {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u32; 7],
}

/// Look up one observation row's seven values.
pub fn obs(rows: &[ObsRow], label: &str) -> [u32; 7] {
    rows.iter()
        .find(|r| r.label == label)
        .unwrap_or_else(|| panic!("unknown dump observation: {label}"))
        .vals
}

/// Single-line constructor for an [`ObsRow`] (a macro so the one-row-per-line
/// table layout survives `rustfmt`: unknown macro arguments are left alone).
#[macro_export]
macro_rules! obs_row {
    ($label:expr, $ea:expr, $vals:expr) => {
        $crate::common::ObsRow {
            label: $label,
            ea: $ea,
            vals: $vals,
        }
    };
}
