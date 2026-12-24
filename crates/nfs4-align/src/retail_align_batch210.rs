//! Retail 4.50 alignment batch 210 (`0x00401000..0x00480000`).
//!
//! Each item is a deterministic Rust restatement of one Hex-Rays body from
//! `re/decompiled/all/*.c` for an entry that was still `untouched`,
//! non-library, non-thunk and `decompiled_ok` in
//! `docs/data/function_inventory.json` when this batch started. Constants
//! quoted as "pairfinal" were read from `pairfinal.full.bin` at the original
//! virtual address. Tests assert integer/float bit patterns, thresholds,
//! offsets, loop bounds and colour values numerically; no rendered image or
//! image-similarity signal is involved. Functions whose body depends on engine
//! callbacks that this standalone module cannot reproduce are marked `partial`
//! in the ledger and model only their numeric kernel.

#![allow(dead_code)]

use std::collections::BTreeMap;

const PAIRFINAL_5917E4: f64 = 0.125;
const PAIRFINAL_5917E8: f64 = -1.0;
const PAIRFINAL_5917F0: f64 = 0.216_666_666_666_666_67;
const PAIRFINAL_5917F8: f32 = 2.0;
const PAIRFINAL_5917FC: f32 = 0.050_000_000_745_058_06;
const PAIRFINAL_591DF0: f32 = 0.300_000_011_920_928_96;
const PAIRFINAL_591DF4: f32 = 0.013_333_333_656_191_826;
const PAIRFINAL_591DF8: f32 = -5.0;
const PAIRFINAL_591DFC: f32 = 1.117_575_049_400_329_6;
const PAIRFINAL_591E00: f32 = 0.447_030_007_839_202_9;
const PAIRFINAL_591E04: f32 = 0.300_000_011_920_928_96;
const PAIRFINAL_591E08: f32 = 0.050_000_000_745_058_06;
const PAIRFINAL_591E0C: f32 = 1.117_575_049_400_329_6;
const PAIRFINAL_593185: f64 = 0.75;
const PAIRFINAL_59318D: f64 = 0.45;
const PAIRFINAL_593195: f64 = 0.5;
const PAIRFINAL_59319D: f32 = 0.020_833_333_954_215_05;
const PAIRFINAL_CAP_59: u32 = 1_116_671_155; // 71.5248031616211
const PAIRFINAL_CAP_54: u32 = 1_104_581_388; // 26.821800231933594

// ---------------------------------------------------------------------------
// 0x0040xxxx: racer local / track-position kernels
// ---------------------------------------------------------------------------

/// Intermediate outcome of `sub_402D90` (0x00402D90).
#[derive(Debug, Clone, PartialEq)]
pub struct Link402d90 {
    /// `a1 + 1456`: current parent racer pointer (opaque id).
    pub parent: Option<u32>,
    /// `a1 + 1460`: link/agent that must still be null before the query runs.
    pub link_1460: u32,
    /// `a1 + 1524` / `a1 + 1772` / `a1 + 1732`.
    pub field_1524: u32,
    pub field_1772: u32,
    pub flags_1732: u8,
}

/// `sub_402D90` (0x00402D90): link a racer to its active parent when needed.
///
/// `query` is the output of `sub_40A0C0(0, &v8)`; `None` means the query failed.
/// The decompiler leaves the registers used for the post-call link assignment
/// (`v2`, `v4`, `v5`) unresolved, so this kernel keeps only the branch/event
/// semantics and the final field-copy condition. The ledger marks it partial.
pub fn sub_402d90(
    racer: &mut Link402d90,
    a2: u32,
    query: Option<u32>,
    parent_link_present: bool,
    parent_flag_1733_bit8: bool,
    parent_link_1460: u32,
    parent_1524: u32,
    parent_1772: u32,
    parent_flag_1732: u8,
    events: &mut Vec<&'static str>,
) {
    let Some(parent) = racer.parent else {
        return;
    };
    if racer.link_1460 != 0 {
        return;
    }
    let parent_id = parent;
    match query {
        Some(1) => {
            events.push(if parent_link_present {
                "sub_409600:26"
            } else {
                "sub_409600:21"
            });
            racer.parent = None;
        }
        Some(2) => {
            events.push("sub_409600:28");
            racer.parent = None;
        }
        None => {
            if parent_flag_1733_bit8 {
                events.push("sub_409600:22");
                racer.parent = None;
            }
        }
        Some(_) => {}
    }
    if a2 == 0 && racer.parent == Some(parent_id) {
        racer.field_1524 = parent_1524;
        racer.field_1772 = parent_1772;
        if parent_flag_1732 & 0x10 != 0 {
            racer.flags_1732 |= 0x10;
        } else {
            racer.flags_1732 &= !0x10;
        }
        let _ = parent_link_1460;
    }
}

/// `sub_402ED0` (0x00402ED0): speed modifier tied to the distance counter.
///
/// Three outcomes: `1.19` fallback when there is no parent, `sub_4026B0(a1,0)`
/// while `abs(dword_5CB41C) <= 13`, `0.8` when `dword_5CB424` is set, or the
/// `sub_401630` value written to +2052 with two bit-7 XOR opportunities on
/// byte +2055. Registers consumed by the second `sub_40CF60` are unresolved.
#[derive(Debug, Clone, PartialEq)]
pub struct Speed402ed0 {
    pub has_parent: bool,
    pub field_2052: f32,
    pub byte_2055: u8,
    pub byte_1449: u8,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Decision402ed0 {
    NoParent(f32),
    Near { value: i32, arg: u32 },
    FarSlow(f32),
    Far { field_2052: f32 },
}

pub fn sub_402ed0(
    racer: &mut Speed402ed0,
    dword_5cb41c: i32,
    dword_5cb424: bool,
    dword_7c4cf0: bool,
    sub_401630_value: f32,
) -> Decision402ed0 {
    if !racer.has_parent {
        return Decision402ed0::NoParent(1.190_000_1);
    }
    if dword_5cb41c.abs() <= 13 {
        return Decision402ed0::Near {
            value: dword_5cb41c,
            arg: 0,
        };
    }
    if dword_5cb424 {
        return Decision402ed0::FarSlow(0.800_000_01);
    }
    racer.field_2052 = sub_401630_value;
    if dword_7c4cf0 {
        racer.byte_2055 ^= 0x80;
    }
    if racer.byte_1449 & 2 != 0 {
        racer.byte_2055 ^= 0x80;
    }
    Decision402ed0::Far {
        field_2052: racer.field_2052,
    }
}

/// `sub_4069B0` (0x004069B0): interpolate a track point relative to a linked racer.
///
/// `follow` is the racer at `a1 + 668` (its node at +248 and flags at +1449).
/// The delta is `+15` when the parity test differs, otherwise `-15`; the
/// resulting node wraps in `[0, dword_65A9D0)`. The 84-byte row at
/// `dword_64F1A4` supplies x/y/z, which are added to the three `unk_5CBC5x`
/// constants returned through `a3`.
pub fn sub_4069b0(
    base: [f32; 3],
    follow: Option<(i32, u8)>,
    dword_7c4cf0: i32,
    dword_65a9d0: i32,
    point_table: &[[f32; 3]],
) -> ([f32; 3], Option<i32>) {
    let mut result = base;
    let Some((node, flags)) = follow else {
        return (result, None);
    };
    let differs = dword_7c4cf0 != i32::from((flags & 2) == 0);
    let delta = if differs { 15 } else { -15 };
    let wrapped = (node + delta).rem_euclid(dword_65a9d0);
    let point = point_table[wrapped as usize];
    result[0] += point[0];
    result[1] += point[1];
    result[2] += point[2];
    (result, Some(wrapped))
}

/// `sub_408F00` (0x00408F00): pick a wrapped track node half a delta away.
///
/// `v19 = sub_41C9C0(a3, racer->node)`; the signed half is `+v19/2` when
/// `(flags & 2) == 0` differs from `dword_7C4CF0`, otherwise `-v19/2`. The
/// code then wraps that offset into `[0, dword_65A9D0)` and calls
/// `sub_407B10(a1, 3, a2, 0, 0, target, 20, 0)`.
pub fn wrap_half_distance(
    node: i32,
    flags_1449: u8,
    distance: i32,
    dword_7c4cf0: i32,
    dword_65a9d0: i32,
) -> (i32, i32) {
    let differs = i32::from((flags_1449 & 2) == 0) != dword_7c4cf0;
    let half = distance / 2;
    let delta = if differs { half } else { -half };
    let wrapped = (node + delta).rem_euclid(dword_65a9d0);
    (delta, wrapped)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Dispatch408f00 {
    NoRacer,
    NoParent,
    Wrapped {
        delta: i32,
        target: i32,
        args: [i32; 8],
    },
}

pub fn sub_408f00(
    a1: i32,
    a2: i32,
    racer: Option<(i32, u8)>,
    distance: i32,
    dword_7c4cf0: i32,
    dword_65a9d0: i32,
) -> Dispatch408f00 {
    if a1 == 0 || a2 == 0 {
        return Dispatch408f00::NoRacer;
    }
    let Some((node, flags)) = racer else {
        return Dispatch408f00::NoParent;
    };
    let (delta, target) = wrap_half_distance(node, flags, distance, dword_7c4cf0, dword_65a9d0);
    Dispatch408f00::Wrapped {
        delta,
        target,
        args: [a1, 3, a2, 0, 0, target, 20, 0],
    }
}

/// State of the loop in `sub_410F90`; the three vectors correspond to
/// `dword_5CCB70` (positive offsets) and `dword_5CCB50` (negative offsets).
#[derive(Debug, Clone, PartialEq)]
pub struct Global410f90 {
    pub min_distance: i32,
    pub positive: Vec<usize>,
    pub negative: Vec<usize>,
}

impl Default for Global410f90 {
    fn default() -> Self {
        Self {
            min_distance: 10000,
            positive: Vec::new(),
            negative: Vec::new(),
        }
    }
}

/// One racer row read by `sub_410F90`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Racer410f90 {
    pub id: u32,
    pub parent_id: u32,
    pub alive: bool,
    pub flags_504: u8,
    pub flags_1448: u8,
    pub field_1524: i32,
    pub flags_1732: u8,
    pub node: i32,
}

/// `sub_410F90` (0x00410F90): nearest opponent gap and a 0..4 difficulty slot.
///
/// Iterates `dword_661A7C` racers. `sub_41C9C0` supplies the signed gap, the
/// absolute minimum starts at 10000, the threshold is 32, 16 (when
/// `dword_7C4CFC != 0`), halved when `dword_7C4CF8 != 0` and `field1524 == 0`,
/// reset to 32 by flag 0x10. `dword_5CCB4E` / high half of `dword_5CCB4A` count
/// the positive/negative candidates. Finally `+1688 = clamp(4-(min-15)/10)`.
pub fn sub_410f90(
    target: &mut Racer410f90,
    target_id: u32,
    racers: &[Racer410f90],
    globals: &mut Global410f90,
    dword_7c4cfc: bool,
    dword_7c4cf8: bool,
    fast_enabled: bool,
    gap_of: impl Fn(i32, i32) -> i32,
    dword_7c4cec_marker: i32,
) -> i32 {
    let _ = dword_7c4cec_marker;
    let target_node = target.node;
    for (i, r) in racers.iter().enumerate() {
        if r.parent_id == target_id {
            target.flags_1448 |= 0x20;
        }
        if !r.alive {
            continue;
        }
        let gap = gap_of(target_node, r.node);
        let magnitude = gap.abs();
        if magnitude < globals.min_distance {
            globals.min_distance = magnitude;
        }
        if r.flags_504 & 2 != 0 {
            let mut threshold = 32;
            if dword_7c4cfc {
                threshold = 16;
            }
            if dword_7c4cf8 && r.field_1524 == 0 {
                threshold /= 2;
            }
            if r.flags_1732 & 0x10 != 0 {
                threshold = 32;
            }
            if magnitude < threshold && fast_enabled {
                if gap >= 0 {
                    globals.positive.push(i);
                } else {
                    globals.negative.push(i);
                }
            }
        }
    }
    let raw = 4 - (globals.min_distance - 15) / 10;
    raw.clamp(0, 4)
}

/// The 16-byte entry selected by `dword_7C4D18` in `unk_5AC580`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Entry410950 {
    pub first: i32,
    pub plus4: f32,
    pub plus8: i32,
    pub plus12: f32,
}

/// `sub_410950` (0x00410950): rubber-band speed factor from rank distance.
///
/// Returns `1.0` unless there is a leader, `dword_661A80 != 0`,
/// `sub_52B0C0() >= 2`, and `1 <= rank <= v17`. The raw rank gap times
/// pairfinal `flt_5917E4=0.125` is clamped to `[flt_5917E8=-1, 1]`, then
/// `1 - abs(...)` scales the factor. The leader offset is compared against
/// `entry.plus12 * dbl_5917F0` or `entry.plus4 * dbl_5917F0`. A rank-1 leader
/// doubles the factor (`flt_5917F8=2.0`) and mode > 1 floors it at
/// `flt_5917FC=0.05`; the return is `1.0 + factor`.
pub fn sub_410950(
    rank: i32,
    field_244: i32,
    leader: Option<(i32, i32)>,
    driver_count: i32,
    dword_661a80: i32,
    entry: Entry410950,
    dword_7c4bec: i32,
) -> f32 {
    let Some((leader_rank, leader_244)) = leader else {
        return 1.0;
    };
    if dword_661a80 == 0 || driver_count < 2 {
        return 1.0;
    }
    if rank < 1 || rank > driver_count {
        return 1.0;
    }
    let raw = f64::from(leader_rank - rank) * PAIRFINAL_5917E4;
    let clamped = raw.clamp(PAIRFINAL_5917E8, 1.0);
    let scale = 1.0 - clamped.abs();
    let mut factor = 1.0f64;
    if field_244 <= leader_244 {
        let delta = (f64::from(entry.plus12) * PAIRFINAL_5917F0) as i32;
        if leader_244 - delta >= field_244 {
            factor *= scale;
        } else {
            factor = 0.0;
        }
    } else {
        let delta = (f64::from(entry.plus4) * PAIRFINAL_5917F0) as i32;
        if leader_244 + delta <= field_244 {
            factor *= scale;
        } else {
            factor = 0.0;
        }
    }
    if leader_rank == 1 {
        factor *= f64::from(PAIRFINAL_5917F8);
    }
    let mut factor = factor as f32;
    if dword_7c4bec > 1 {
        factor = factor.max(PAIRFINAL_5917FC);
    }
    1.0 + factor
}

// ---------------------------------------------------------------------------
// 0x0041xxxx: course-script helpers and racer dynamics
// ---------------------------------------------------------------------------

/// Branch outcome of `sub_414C70` (0x00414C70).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome414c70 {
    pub ret: i32,
    pub events: Vec<&'static str>,
    pub codes: Vec<i32>,
}

/// `sub_414C70` (0x00414C70): mid-race script step keyed by `dword_87EE74`.
///
/// The early result is `dword_87EE74 + 3` when that sum is `>= 14`. Otherwise
/// `sub_413E80` triggers a reset to 0, `sub_4132E0(1)` forces code 41, and
/// the two RNG thresholds `> 0x32` (of 100) select code 41 vs 122 and 120 vs
/// 121. The unknown `% v4` divisor is passed as `rng_has_hit` for the caller.
pub fn sub_414c70(
    a1_present: bool,
    script_stage: i32,
    has_blocking_state: bool,
    rand_over_50: bool,
    rand_le_50: bool,
    rng_has_hit: bool,
    parent_field_488: i32,
) -> Outcome414c70 {
    let mut events = Vec::new();
    let mut codes = Vec::new();
    let early = script_stage + 3;
    if early >= 14 {
        return Outcome414c70 {
            ret: early,
            events,
            codes,
        };
    }
    if has_blocking_state {
        events.push("sub_413DA0:0");
        codes.push(0);
    }
    if rng_has_hit {
        events.push("sub_413550:41");
        codes.push(41);
    } else {
        events.push("sub_413550:122");
        codes.push(122);
        let pick = if rand_le_50 {
            121
        } else if rand_over_50 {
            120
        } else {
            120
        };
        events.push("sub_413A80");
        codes.push(pick);
        let _ = parent_field_488;
    }
    events.push("sub_413330:1");
    events.push("sub_413DA0:10");
    events.push("sub_413330:0");
    let _ = a1_present;
    Outcome414c70 {
        ret: 1,
        events,
        codes,
    }
}

/// `sub_415140` (0x00415140): script step gated by `sub_4132E0(1)` twice.
///
/// The second probe must return 0 and `dword_87EE74 + 4 < 14`. A present
/// segment resets to 0; the payload is code 74 carrying `sub_41D060()` and
/// the tail calls `sub_413DA0(a1, 1)`.
pub fn sub_415140(
    probe_first: i32,
    probe_second: i32,
    stage: i32,
    segment_present: bool,
    payload: i32,
) -> (i32, Vec<&'static str>, i32) {
    if probe_first == 0 {
        return (0, Vec::new(), payload);
    }
    let second = probe_second;
    if second != 0 {
        return (second, Vec::new(), payload);
    }
    let tail = stage + 4;
    if tail >= 14 {
        return (tail, Vec::new(), payload);
    }
    let mut events = Vec::new();
    if segment_present {
        events.push("sub_413DA0:0");
    }
    events.push("sub_413550:74");
    events.push("sub_413F90:1");
    events.push("sub_413330:1");
    events.push("sub_413DA0:1");
    (1, events, payload)
}

/// `sub_415280` (0x00415280): copy a four-byte table row then schedule transition.
///
/// Gate: `sub_4132E0(1) == 0`, `dword_87EE74 + 4 < 14`. A present segment
/// raises code 143. The row is `*(u32 *)(dword_5CD09C + 4 * a1[248])` split
/// into `word`, `byte2`, `byte3`; a random draw over 50 raises code 142.
pub fn sub_415280(
    probe: i32,
    stage: i32,
    segment_present: bool,
    row: [u8; 4],
    rand_over_50: bool,
) -> (i32, Vec<&'static str>, [u8; 4]) {
    if probe != 0 {
        return (probe, Vec::new(), row);
    }
    let tail = stage + 4;
    if tail >= 14 {
        return (tail, Vec::new(), row);
    }
    let mut events = Vec::new();
    if !segment_present {
        return (tail, events, row);
    }
    events.push("sub_413550:143");
    events.push("sub_413F90:1");
    if rand_over_50 {
        events.push("sub_413550:142");
    }
    events.push("sub_413330:1");
    events.push("sub_413DA0:1");
    (1, events, row)
}

/// Shared racer record for the three `0x00416xxx` speed-cap updaters.
#[derive(Debug, Clone, PartialEq)]
pub struct Racer416x {
    pub field_508: i32,
    pub field_512: i32,
    pub field_684: i32,
    pub word_2044: i16,
    pub byte_1135: u8,
    pub byte_1105: u8,
    pub float_2052: f32,
    pub byte_504: u8,
    pub field_2100: i32,
    pub byte_1107: u8,
    pub byte_1449: u8,
    pub byte_2055: u8,
    pub float_2036: f32,
    pub float_2080: f32,
    pub field_1996: i32,
    pub field_1516: i32,
}

fn cap_speed_bits(value: f32, byte_504: u8) -> f32 {
    let cap = if (byte_504 as i8) >= 0 {
        PAIRFINAL_CAP_59
    } else {
        PAIRFINAL_CAP_54
    };
    let bits = value.to_bits() as i32;
    if bits <= cap as i32 {
        f32::from_bits(bits as u32)
    } else {
        f32::from_bits(cap)
    }
}

/// `sub_4168E0` (0x004168E0): apply the signed steering-angle speed scale.
///
/// `word_2044` clamps to `[-100, 100]`. The multiplier is
/// `|clamped| * pairfinal 591DF0(0.3) * 591DF4(0.013333333656) + 1.0` times
/// `sub_41C500()`. The result is capped by the sign of byte 504:
/// `71.524803` for non-negative, `26.8218` for negative. A non-zero angle
/// (`word_2044 != 0` and field 684 == 3) clears `byte_1135`; timeout sets
/// `byte_1105 = 0xFF`; flag 2 is set iff `word_2044 > -5.0` (pairfinal 591DF8).
pub fn sub_4168e0(
    racer: &mut Racer416x,
    dword_7c4cec: i32,
    dword_7c4cf0: bool,
    base_speed: f32,
    events: &mut Vec<&'static str>,
) {
    let angle = i32::from(racer.word_2044);
    if racer.field_508 - racer.field_512 < dword_7c4cec {
        if racer.field_684 == 3 && racer.word_2044 != 0 {
            racer.byte_1135 = 0;
        }
    } else {
        racer.byte_1105 = 0xFF;
        racer.float_2052 = 0.0;
        if racer.word_2044 == 0 {
            events.push("sub_417DC0");
        }
        if racer.field_684 == 3 {
            racer.byte_1135 = 1;
        }
    }
    let clamped = angle.clamp(-100, 100);
    let raw =
        f64::from(clamped.abs()) * f64::from(PAIRFINAL_591DF0) * f64::from(PAIRFINAL_591DF4) + 1.0;
    let speed = (raw * f64::from(base_speed)) as f32;
    racer.float_2052 = cap_speed_bits(speed, racer.byte_504);
    racer.field_2100 = 0;
    if racer.byte_1107 < 2 {
        racer.byte_1107 = 2;
    }
    if f64::from(racer.word_2044) <= f64::from(PAIRFINAL_591DF8) {
        racer.byte_1449 &= !2;
    } else {
        racer.byte_1449 |= 2;
    }
    if dword_7c4cf0 {
        racer.byte_2055 ^= 0x80;
    }
    if racer.byte_1449 & 2 != 0 {
        racer.byte_2055 ^= 0x80;
    }
}

/// `sub_416B30` (0x00416B30): speed cap with the small-angle branch.
///
/// When the timer condition holds: angles with `|angle| < 3` reuse
/// `field_2036`; angles `<= 5` are multiplied by
/// `(-angle * 0.3 * 0.05 + 1.0)`; larger angles zero the speed and clear
/// fields 20/24/28/2036 when `|field_2080| < pairfinal 591E00=0.44703`.
/// The same 71.5248/26.8218 cap applies. On timeout `byte_1105 = 0xFF`, and
/// `|field_2080| < 591DFC=1.117575` clears the same four fields.
pub fn sub_416b30(
    racer: &mut Racer416x,
    dword_7c4cec: i32,
    dword_7c4cf0: bool,
    base_speed: f32,
    events: &mut Vec<&'static str>,
) {
    let angle = i32::from(racer.word_2044);
    if racer.field_508 - racer.field_512 < dword_7c4cec {
        if racer.field_684 == 3 && racer.word_2044 != 0 {
            racer.byte_1135 = 0;
        }
        let mut speed = base_speed;
        if angle.abs() < 3 {
            speed = racer.float_2036;
        }
        if angle <= 5 {
            let factor =
                (f64::from(-angle) * f64::from(PAIRFINAL_591E04) * f64::from(PAIRFINAL_591E08))
                    + 1.0;
            speed = (factor * f64::from(speed)) as f32;
        } else {
            racer.float_2052 = 0.0;
            if racer.float_2080.abs() < PAIRFINAL_591E00 {
                racer.field_2100 = 0;
                racer.float_2036 = 0.0;
            }
            speed = racer.float_2052;
        }
        racer.float_2052 = cap_speed_bits(speed, racer.byte_504);
        racer.field_2100 = 0;
        if racer.byte_1107 < 2 {
            racer.byte_1107 = 2;
        }
        racer.byte_1449 &= !2;
        if dword_7c4cf0 {
            racer.byte_2055 ^= 0x80;
        }
    } else {
        if racer.word_2044 == 0 && racer.field_1996 <= 256 {
            events.push("sub_417DC0");
        }
        racer.byte_1105 = 0xFF;
        racer.float_2052 = 0.0;
        if racer.float_2080.abs() < PAIRFINAL_591DFC {
            racer.float_2036 = 0.0;
        }
        if racer.field_684 == 3 {
            racer.byte_1135 = 1;
        }
    }
}

/// `sub_416E00` (0x00416E00): timer-driven speed refresh and flag maintenance.
///
/// On the active path it takes `sub_41C500()`; a negative byte 504 clamps to
/// the pairfinal cap 26.8218 (`1104581388`). Clears flag 2 and 0x40, zeroes
/// field 2100/1516, raises byte 1107 to 2, and XORs byte 2055 bit 7 for
/// `dword_7C4CF0 != 0` and for a negative `field_2080`. The timeout path
/// raises `sub_417DC0` when `word_2044 == 0 && field_1996 <= 256`, zeros
/// speed, clears fields when `|field_2080| < 591E0C=1.117575`, and sets
/// `byte_1135 = 1` for class 3.
pub fn sub_416e00(
    racer: &mut Racer416x,
    dword_7c4cec: i32,
    dword_7c4cf0: bool,
    base_speed: f32,
    events: &mut Vec<&'static str>,
) {
    if racer.field_508 - racer.field_512 < dword_7c4cec {
        if racer.field_684 == 3 && racer.word_2044 != 0 {
            racer.byte_1135 = 0;
        }
        racer.float_2052 = base_speed;
        if (racer.byte_504 as i8) < 0 {
            racer.float_2052 = cap_speed_bits(racer.float_2052, racer.byte_504);
        }
        racer.field_2100 = 0;
        racer.byte_1449 &= !2;
        if racer.byte_1107 < 2 {
            racer.byte_1107 = 2;
        }
        if dword_7c4cf0 {
            racer.byte_2055 ^= 0x80;
        }
        if racer.float_2080 < 0.0 {
            racer.byte_2055 ^= 0x80;
        }
        racer.byte_1449 &= !0x40;
        racer.field_1516 = 0;
    } else {
        if racer.word_2044 == 0 && racer.field_1996 <= 256 {
            events.push("sub_417DC0");
        }
        racer.byte_1105 = 0xFF;
        racer.float_2052 = 0.0;
        if racer.float_2080.abs() < PAIRFINAL_591E0C {
            racer.float_2036 = 0.0;
        }
        if racer.field_684 == 3 {
            racer.byte_1135 = 1;
        }
    }
}

/// `sub_41B020` (0x0041B020): course-script step shared by the 2.5/9/50 setup.
///
/// `v4 = sub_41CA10(2.5, 9, 50)`; always calls `sub_41A180(a1,v4)`,
/// `sub_419D10(a1,v4)` and `sub_41A290(a1)`. When `a1.byte_504 & 4 == 0`,
/// additionally runs `sub_41A6B0`, `sub_41A5C0`, `sub_41A950`, `sub_41AB40`
/// and returns `sub_41A7D0(a1)`.
pub fn sub_41b020(racer_id: i32, flags_504: u8, v4: i32) -> (i32, Vec<&'static str>) {
    let mut events = vec!["sub_41A180", "sub_419D10", "sub_41A290"];
    if flags_504 & 4 == 0 {
        events.extend([
            "sub_41A6B0",
            "sub_41A5C0",
            "sub_41A950",
            "sub_41AB40",
            "sub_41A7D0",
        ]);
        let _ = v4;
        return (0, events);
    }
    let _ = v4;
    (racer_id, events)
}

/// `sub_41C4C0` (0x0041C4C0): evaluate one track-side callback pair.
///
/// `v2 = sub_4385D0()` is passed to `sub_41C360(v2, a1)`, then the residual
/// register `v1` (not recoverable from the decompiled body) is stored in
/// `dword_5CCF3C`. Only the call order and argument propagation are modelled.
pub fn sub_41c4c0(a1: f64, v2: i32) -> (i32, Vec<&'static str>) {
    let _ = a1;
    (v2, vec!["sub_4385D0", "sub_41C360"])
}

/// State used by `sub_41FB30` (`dword_5AEC04` is mirrored from `dword_7C3D0C`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct State41fb30 {
    pub mode_7c3d0c: i32,
    pub value_7c3cdc: i32,
    pub flag_5aebf4: i32,
    pub flag_5aebf8: i32,
    pub mirror_5aec04: i32,
    pub flag_5cea74: i32,
}

/// `sub_41FB30` (0x0041FB30): menu/transition state with two external probes.
///
/// `7C3D0C` 1->mirror 0, 0->mirror 1. Input 2 becomes 0 and sets
/// `5CEA74 = 1` (otherwise 0). With either `5AEBF4/5AEBF8` set it calls
/// `sub_54909C(a1)`, and when both the saved value and the reduced input are
/// in `{0,1}` it calls `sub_549A40()`; a non-negative result runs
/// `sub_42E560()` then `sub_54909C` again, otherwise both flags are cleared.
pub fn sub_41fb30(
    state: &mut State41fb30,
    a1: i32,
    mut probe_54909c: impl FnMut(i32) -> i32,
    mut probe_549a40: impl FnMut() -> i32,
    events: &mut Vec<&'static str>,
) -> i32 {
    if state.mode_7c3d0c == 1 {
        state.mirror_5aec04 = 0;
    } else if state.mode_7c3d0c == 0 {
        state.mirror_5aec04 = 1;
    }
    let saved = state.value_7c3cdc;
    let mut result = saved;
    let reduced = if a1 == 2 {
        state.flag_5cea74 = 1;
        0
    } else {
        state.flag_5cea74 = 0;
        a1
    };
    if state.flag_5aebf4 != 0 || state.flag_5aebf8 != 0 {
        result = probe_54909c(reduced);
        if (saved == 0 || saved == 1) && (reduced == 0 || reduced == 1) {
            let v4 = probe_549a40();
            if v4 >= 0 {
                events.push("sub_42E560");
                return probe_54909c(reduced);
            }
            state.flag_5aebf8 = 0;
            state.flag_5aebf4 = 0;
        }
    }
    result
}

/// Outcome of `sub_424620`, including every `sub_5474D8` call's arguments.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Outcome424620 {
    pub callback_return: Option<i32>,
    pub rng_args: Vec<(i32, i32)>,
    pub events: Vec<&'static str>,
}

/// `sub_424620` (0x00424620): incident/effect roll for track nodes 501..699.
///
/// A selection with `dword_7C4BEC == 1` saves `(v12=1, v11=a2!=0?49152:0x3FFF)`.
/// `index in {166,167} && field_472 == 10 && word_320 != 0` raises
/// `sub_42E1F0(64)`. For indexes 501..699, `rand % 5000 > 0x1374` draws
/// `rand % 37 + 90`, then either `v11` or `rand % 0xFFFF`, calls
/// `sub_5474D8(v8, v9)` and finally `sub_42E1F0(64)`.
pub fn sub_424620(
    index: i32,
    field_472: i32,
    word_320: u16,
    a2: i32,
    dword_7c4bec: i32,
    mut rng: impl FnMut() -> u64,
    mut on_64: impl FnMut(i32) -> i32,
) -> Outcome424620 {
    let mut out = Outcome424620::default();
    let selected = dword_7c4bec == 1;
    let v11 = if a2 != 0 { 49152u64 } else { 0x3FFFu64 };
    if (index == 166 || index == 167) && field_472 == 10 && word_320 != 0 {
        out.events.push("sub_42E1F0:64");
    }
    if index > 500 && index < 700 {
        let first = rng();
        if first % 5000 > 0x1374 {
            let v8 = (rng() % 0x25 + 90) as i32;
            let v9 = if selected {
                v11 as i32
            } else {
                (rng() % 0xFFFF) as i32
            };
            out.rng_args.push((v8, v9));
            out.events.push("sub_5474D8");
            out.events.push("sub_42E1F0:64");
            out.callback_return = Some(on_64(64));
        }
    }
    out
}

/// `sub_429910` (0x00429910): ray/visibility check for one racer cell.
///
/// `sub_427520(a1+8, a1+20, off_5AE5E0)` returns the classification result.
/// On success, mode != 1 calls `sub_429350`, always calls `sub_4293F0`, then
/// `sub_525800(*((*a1+1456)+488))` and returns the incoming `a2`.
pub fn sub_429910(
    racer_id: u16,
    a2: i32,
    classify_result: i32,
    dword_7c4bec: i32,
    events: &mut Vec<&'static str>,
) -> i32 {
    if classify_result < 0 {
        return classify_result;
    }
    if dword_7c4bec != 1 {
        events.push("sub_429350");
    }
    events.push("sub_4293F0");
    events.push("sub_525800");
    let _ = racer_id;
    a2
}

// ---------------------------------------------------------------------------
// 0x0042xxxx..0x0044xxxx: menu/script wiring and racer state helpers
// ---------------------------------------------------------------------------

/// One menu widget slot as used by the `sub_47EE80` lookup helpers.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Widget {
    pub byte_8: u8,
    pub byte_11: u8,
    pub field_28: bool,
    pub field_88: u32,
    pub field_132: u32,
    pub field_228: i32,
    pub field_236: i32,
    pub field_262: u8,
    pub field_268: u32,
}

/// Named widget table standing in for `sub_47EE80(name)`; missing names are
/// created zeroed, mirroring the engine's get-or-create widget lookup.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WidgetTable {
    pub slots: BTreeMap<&'static str, Widget>,
}

impl WidgetTable {
    pub fn widget(&mut self, name: &'static str) -> &mut Widget {
        self.slots.entry(name).or_default()
    }

    pub fn get(&self, name: &'static str) -> Option<&Widget> {
        self.slots.get(name)
    }
}

/// `sub_42EC20` (0x0042EC20): per-slot state advance driven by the mode selector.
///
/// The divisor registers of the two `sub_5474D8()` modulo operations are not
/// recovered by Hex-Rays (`v3`/`v5`/`v7`). The two percentage draws are passed
/// in as `roll_a`/`roll_b` (0..99); thresholds remain `<= 0x32` (50).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Slots42ec20 {
    pub state: Vec<i32>,
    pub flags_360: Vec<i32>,
    pub timer_68: Vec<i32>,
    pub timer_50: Vec<i32>,
}

pub fn sub_42ec20(
    slots: &mut Slots42ec20,
    slot: usize,
    a2: i32,
    mode_7c4ce4: i32,
    roll_a: u32,
    timer_roll: u32,
    timer_mod: u32,
    events: &mut Vec<&'static str>,
) -> i32 {
    slots.state.resize(slot + 1, 0);
    slots.flags_360.resize(slot + 1, 0);
    slots.timer_68.resize(slot + 1, 0);
    slots.timer_50.resize(slot + 1, 0);
    if slots.state[slot] != 0 {
        return slot as i32;
    }
    slots.state[slot] = 1;
    if a2 != 0 {
        slots.flags_360[slot] = 1;
        slots.timer_68[slot] = -1;
        events.push("sub_42EA40");
        return slot as i32;
    }
    if mode_7c4ce4 == 5 || (mode_7c4ce4 as u32) < 2 || mode_7c4ce4 == 4 {
        slots.flags_360[slot] = 1;
        slots.timer_68[slot] = -1;
        events.push("sub_42EAF0");
        return slot as i32;
    }
    if roll_a <= 0x32 {
        let value = if timer_mod == 0 {
            0
        } else {
            timer_roll % timer_mod
        };
        slots.timer_50[slot] = (value + 240) as i32;
        slots.flags_360[slot] = 0;
        events.push("sub_42E8C0");
    } else {
        slots.flags_360[slot] = 1;
        let value = if timer_mod == 0 {
            0
        } else {
            timer_roll % timer_mod
        };
        slots.timer_68[slot] = (value + 120) as i32;
        events.push("sub_42E9C0");
    }
    slot as i32
}

/// `sub_442370` (0x00442370): wire the player-car colour/edit screen widgets.
///
/// Widget keys follow the decompiler's `aPlayercartitle`, `aCarColorChange`,
/// `aHidethis`, `aCarSelectObj3d_1`, `aCeEditp1` symbol names. `sub_530080`
/// runs once, and a second time when `dword_7C4BEC == 1`. `HideThis.byte_8`
/// gains 0x80. Mode > 1 or `dword_7C4BF4` in {1,2} enables `CeEditP1`
/// (`byte_8 |= 1`), otherwise it gets callback 0x004420D0.
pub fn sub_442370(
    table: &mut WidgetTable,
    dword_7c4bec: i32,
    dword_7c4bf4: i32,
    title_value: u32,
    title_value_mode1: u32,
    events: &mut Vec<&'static str>,
) -> i32 {
    let w = table.widget("PlayerCarTitle");
    w.field_88 = title_value;
    events.push("sub_530080");
    if dword_7c4bec == 1 {
        w.field_88 = title_value_mode1;
        events.push("sub_530080");
    }
    table.widget("CarColorChange").field_132 = 0x0044_2130;
    table.widget("HideThis").byte_8 |= 0x80;
    let v9 = table.widget("CarSelectObj3d_1");
    events.push("sub_4481B0");
    v9.field_268 = 0x0054_13D0;
    let v10 = table.widget("CeEditP1");
    if dword_7c4bec > 1 || dword_7c4bf4 == 1 || dword_7c4bf4 == 2 {
        v10.byte_8 |= 1;
    } else {
        v10.field_132 = 0x0044_20D0;
    }
    0
}

/// `sub_442690` (0x00442690): wire the second car-edit screen widgets.
///
/// `CeEditP2` uses callback 0x00442100 when mode <= 1 and `dword_7C4BF4` is
/// not 1/2, otherwise `byte_8 |= 1`. `CarColorChange_1` gets 0x004421E0.
/// `Showcase_0` is enabled then disabled again when `sub_472A50() != 0`.
/// `CarSelectObj3d_2` gets 0x00541530 after `sub_4481B0()`.
pub fn sub_442690(
    table: &mut WidgetTable,
    dword_7c4bec: i32,
    dword_7c4bf4: i32,
    showcase_visible: bool,
    events: &mut Vec<&'static str>,
) -> i32 {
    let v5 = table.widget("CeEditP2");
    if dword_7c4bec > 1 || dword_7c4bf4 == 1 || dword_7c4bf4 == 2 {
        v5.byte_8 |= 1;
    } else {
        v5.field_132 = 0x0044_2100;
    }
    table.widget("CarColorChange_1").field_132 = 0x0044_21E0;
    let v6 = table.widget("Showcase_0");
    v6.byte_8 |= 1;
    if showcase_visible {
        v6.byte_8 &= !1;
    }
    let v7 = table.widget("CarSelectObj3d_2");
    events.push("sub_4481B0");
    v7.field_268 = 0x0054_1530;
    0
}

/// `sub_442C40` (0x00442C40): traffic/opponent menu cascade wiring.
///
/// `OppNum` bit 0 is cleared, and set only for `dword_7C4BF4 == 3`.
/// `OppNumCascade` clears 0x7E then sets `0x81` in mode 3. The opponent 3D
/// object callback receives `field_236 - 5`.
pub fn sub_442c40(
    table: &mut WidgetTable,
    dword_7c4bf4: i32,
    a1: i32,
    events: &mut Vec<&'static str>,
) -> (i32, i32) {
    table.widget("TrafficButton");
    table.widget("TrafficCascade");
    events.push("sub_4429F0");
    let v9 = table.widget("OppNum");
    v9.byte_8 &= !1;
    if dword_7c4bf4 == 3 {
        v9.byte_8 |= 1;
    }
    let v10 = table.widget("OppNumCascade");
    v10.byte_8 &= 0x7E;
    if dword_7c4bf4 == 3 {
        v10.byte_8 |= 0x81;
    }
    events.push("sub_442960");
    let v11 = table.widget("Opponent3dObj");
    let arg = v11.field_236 - 5;
    let _ = a1;
    events.push("sub_442AB0");
    (0, arg)
}

/// `sub_442D10` (0x00442D10): second traffic/opponent panel setup.
///
/// `dword_5B04E4 = dword_7C4D04` when that value is in 1..4, else 0.
/// Calls `sub_442960`, wires `TrafficButton_0`/`TrafficCascade_0`, gives
/// `Opponent3dObj_0` callback 0x00541690 after `sub_4481B0()`, then assigns
/// 0x005408E0 to the `field_88` of `OpponentOppcar`, `OppNum_0` and
/// `OppNumCascade_0`.
pub fn sub_442d10(
    table: &mut WidgetTable,
    dword_7c4d04: i32,
    dword_7c4bf4: i32,
    a1: i32,
    events: &mut Vec<&'static str>,
) -> (i32, i32) {
    let v = if dword_7c4d04 >= 5 || dword_7c4d04 == 0 {
        0
    } else {
        dword_7c4d04
    };
    events.push("sub_442960");
    table.widget("TrafficButton_0");
    table.widget("TrafficCascade_0");
    events.push("sub_4429F0");
    let v10 = table.widget("Opponent3dObj_0");
    events.push("sub_4481B0");
    let arg = v10.field_228 - 5;
    let _ = (a1, dword_7c4bf4);
    events.push("sub_442AB0");
    v10.field_268 = 0x0054_1690;
    table.widget("OpponentOppcar").field_88 = 0x0054_08E0;
    table.widget("OppNum_0").field_88 = 0x0054_08E0;
    table.widget("OppNumCascade_0").field_88 = 0x0054_08E0;
    (0, v)
}

/// Outcome of `sub_444FD0` (0x00444FD0).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome444fd0 {
    pub ret: i32,
    pub meta: [i32; 3],
    pub events: Vec<&'static str>,
}

/// `sub_444FD0` (0x00444FD0): read the file header into the three-dword
/// descriptor and call `sub_503480` on the map pointer at `a1+536`.
///
/// `sub_54C0B0` failing (returns 0) or allocation returning null yields -1.
/// Success stores `sub_503480(field)` into `meta[2]`, looks the map up via
/// `sub_548660`, releases it with `sub_545B30`, and returns 0.
pub fn sub_444fd0(
    meta: [i32; 3],
    acquire_ok: bool,
    alloc_ok: bool,
    map_value: i32,
    events: &mut Vec<&'static str>,
) -> Outcome444fd0 {
    if !acquire_ok {
        return Outcome444fd0 {
            ret: -1,
            meta,
            events: Vec::new(),
        };
    }
    if !alloc_ok {
        return Outcome444fd0 {
            ret: -1,
            meta,
            events: Vec::new(),
        };
    }
    events.push("sub_548660");
    let mut out = meta;
    out[2] = map_value;
    events.push("sub_545B30");
    Outcome444fd0 {
        ret: 0,
        meta: out,
        events: events.clone(),
    }
}

/// Racer state used by `sub_44B820` (X/Z motion classes by slot).
#[derive(Debug, Clone, PartialEq)]
pub struct Racer44b820 {
    pub word_420: u16,
    pub field_472: i32,
    pub ptr_808: [bool; 4],
    pub ptr_812_byte8: [u8; 4],
    pub field_2492: [u32; 4],
}

impl Default for Racer44b820 {
    fn default() -> Self {
        Self {
            word_420: 0,
            field_472: 0,
            ptr_808: [false; 4],
            ptr_812_byte8: [0; 4],
            field_2492: [0; 4],
        }
    }
}

/// `sub_44B820` (0x0044B820): per-slot motion class dispatch.
///
/// `v16` is `field_472` when `word_420 != 0` or slot-808 is null, otherwise
/// `slot-812->byte_8 & 0x1F`. Class 1 calls `sub_44AEA0(...,1,...)` and,
/// for `a2 >= 2` with float `field_2492 > 0.5` (pairfinal `dbl_593265`),
/// calls `sub_5283A0`. Class 2 calls `sub_44AEA0(...,2,...)`; every other
/// class goes through `sub_44ADA0`.
pub fn sub_44b820(
    racer: &Racer44b820,
    a2: usize,
    classify: impl FnOnce(i32) -> i32,
    events: &mut Vec<&'static str>,
) {
    let v5 = a2 < 2;
    let v16 = if racer.word_420 != 0 || !racer.ptr_808[a2] {
        racer.field_472
    } else {
        i32::from(racer.ptr_812_byte8[a2] & 0x1F)
    };
    let kind = classify(v16 & 0xF);
    let magnitude = racer.field_2492[a2] & 0x7FFF_FFFF;
    if magnitude != 0 && kind == 1 {
        events.push("sub_44AEA0:1");
        if !v5 && f64::from(f32::from_bits(racer.field_2492[a2])) > 0.5 {
            events.push("sub_5283A0");
        }
    } else if magnitude != 0 && kind == 2 {
        events.push("sub_44AEA0:2");
    } else {
        events.push("sub_44ADA0");
    }
}

/// `sub_44DBF0` (0x0044DBF0): refresh the two cached racer values, then run
/// `sub_44D7E0`, `sub_44C430`, `sub_44BB90` and return `sub_44BD80`.
///
/// `+2316 = sub_43AC40(field_252)` and
/// `+2320 = sub_439AB0(a1+8, field_248, a1+248)`.
pub fn sub_44dbf0(
    field_252: i32,
    field_248: i32,
    resolve_2316: impl FnOnce(i32) -> i32,
    resolve_2320: impl FnOnce(i32, i32) -> i32,
    events: &mut Vec<&'static str>,
) -> (i32, i32) {
    let v2316 = resolve_2316(field_252);
    let v2320 = resolve_2320(field_248, field_248);
    events.push("sub_43AC40");
    events.push("sub_439AB0");
    events.extend(["sub_44D7E0", "sub_44C430", "sub_44BB90", "sub_44BD80"]);
    (v2316, v2320)
}

/// Racer state consumed by the two branches of `sub_44DDD0`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Racer44ddd0 {
    pub byte_4: u8,
    pub field_1136: i32,
    pub field_2108: i32,
    pub field_424: i32,
    pub field_428: u32,
    pub field_456: i32,
    pub field_2304: i32,
    pub field_2348: i32,
}

/// `sub_44DDD0` (0x0044DDD0): per-racer update with an active/retired split.
///
/// Always `field_2108 = 0`; `field_1136` is decremented when non-zero. With
/// `byte_4 != 0`: `sub_449960`; when `field_428 & 0x7fffffff != 0` and
/// `field_424 != 0`, `sub_40D0E0` then `sub_40A9A0`; then
/// `sub_44DC60/4496D0/449160/449B30/44DBF0`, clearing 428/424/456. With
/// `byte_4 == 0`: a positive `field_2304` is zeroed with `sub_448E60`,
/// `field_2348 = 0`, `sub_44DA70(a1,a2)`, `field_1136 = 0`, then
/// `sub_547C8C(_,44)` is returned.
pub fn sub_44ddd0(
    racer: &mut Racer44ddd0,
    a2: i32,
    a1_id: i32,
    events: &mut Vec<&'static str>,
) -> i32 {
    racer.field_2108 = 0;
    if racer.field_1136 != 0 {
        racer.field_1136 -= 1;
    }
    if racer.byte_4 != 0 {
        events.push("sub_449960");
        if racer.field_428 & 0x7FFF_FFFF != 0 && racer.field_424 != 0 {
            events.push("sub_40D0E0");
            events.push("sub_40A9A0");
        }
        events.extend([
            "sub_44DC60",
            "sub_4496D0",
            "sub_449160",
            "sub_449B30",
            "sub_44DBF0",
        ]);
        racer.field_428 = 0;
        racer.field_424 = 0;
        racer.field_456 = 0;
        return a1_id;
    }
    if racer.field_2304 > 0 {
        racer.field_2304 = 0;
        events.push("sub_448E60");
    }
    racer.field_2348 = 0;
    events.push("sub_44DA70");
    racer.field_1136 = 0;
    events.push("sub_547C8C:44");
    let _ = a2;
    44
}

/// `sub_4606F0` (0x004606F0): controller shortcut for handbrake/mouse buttons.
///
/// Only `(a1 & 0xFFFF) == 13` with `dword_72B5B8 != 0` and
/// `dword_729284 == 0` is eligible. `sub_4ECA00(16,270)` selects
/// `sub_44F8C0(18432)` and `(16,374)` selects `sub_44F8C0(20480)`; both
/// return 2. If neither `(16,119)` nor `(16,223)` is pressed the result is 0;
/// otherwise `sub_53AE60(a1)` and result 2.
pub fn sub_4606f0(
    a1: u32,
    dword_72b5b8: bool,
    dword_729284: bool,
    mut pressed: impl FnMut(i32, i32) -> bool,
    events: &mut Vec<&'static str>,
) -> i32 {
    if (a1 & 0xFFFF) != 13 || !dword_72b5b8 || dword_729284 {
        return 0;
    }
    if pressed(16, 270) {
        events.push("sub_44F8C0:18432");
        return 2;
    }
    if pressed(16, 374) {
        events.push("sub_44F8C0:20480");
        return 2;
    }
    if !pressed(16, 119) && !pressed(16, 223) {
        return 0;
    }
    events.push("sub_53AE60");
    2
}

/// `sub_463E50` (0x00463E50): validate a setup row and activate it.
///
/// `a1 == 3` writes 1 to `a2`; any value other than 1/3 writes 0. For
/// `a1 == 1`, `sub_4819F0` returning a negative value or one above `value`
/// fails. Otherwise `a2 = 1`; if `value != sub_4819F0`, the row is loaded
/// through `sub_4510F0`, `sub_473450`, `sub_4520F0`, `sub_476B80`,
/// `sub_451380`, `sub_4509D0` and `dword_68AB00` is cleared.
pub fn sub_463e50(
    a1: i32,
    value: i32,
    sub_4819f0: i32,
    events: &mut Vec<&'static str>,
) -> (i32, bool) {
    if a1 == 3 {
        return (2, true);
    }
    if a1 != 1 {
        return (2, false);
    }
    if sub_4819f0 < 0 || value < sub_4819f0 {
        return (2, false);
    }
    if value != sub_4819f0 {
        events.extend([
            "sub_4510F0",
            "sub_473450",
            "sub_4520F0",
            "sub_476B80",
            "sub_451380",
            "sub_4509D0",
        ]);
    }
    (2, true)
}

/// `sub_464550` (0x00464550): commit player-car selection for `a1`.
///
/// Requires `sub_473180(a2,0) >= 0` and `sub_473090() > 0`. It then calls
/// `sub_4731F0`, `sub_492550(a1)`, sets a looked-up widget's byte 262 to 1,
/// repeats `sub_492550` and the widget lookup, and ends with `sub_4A6BC0`.
/// The return value is always 2.
pub fn sub_464550(_a1: i32, v9: i32, v10: i32, events: &mut Vec<&'static str>) -> i32 {
    if v9 >= 0 && v10 > 0 {
        events.extend([
            "sub_4731F0",
            "sub_492550",
            "sub_47EE80:262",
            "sub_492550",
            "sub_47EE80",
            "sub_4A6BC0",
        ]);
    }
    2
}

/// State used by `sub_46DA70` (0x0046DA70).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct State46da70 {
    pub dword_68943c: u32,
    pub dword_687c48: u32,
    pub dword_689dac: i32,
}

/// `sub_46DA70` (0x0046DA70): lazy player-interface initialisation.
///
/// With `68943C == 0`, `sub_46D2F0` runs and the interface is rechecked.
/// When `687C48 != 0` it returns `689DAC` immediately. Otherwise `687C48 = 1`;
/// if `689DAC == 0` the virtual method at vtable+16 is invoked with
/// `(68943C, 4, sub_46F290, 68943C, 1)`, followed by `sub_46DB00()`. A
/// non-zero `689DAC` then runs `sub_46F020()` and `sub_46E1A0()`.
pub fn sub_46da70(
    state: &mut State46da70,
    created_value: Option<u32>,
    mut vtable_create: impl FnMut(u32) -> i32,
    events: &mut Vec<&'static str>,
) -> i32 {
    if state.dword_68943c == 0 {
        events.push("sub_46D2F0");
        if let Some(v) = created_value {
            state.dword_68943c = v;
        }
        if state.dword_68943c == 0 {
            return 0;
        }
    } else if state.dword_687c48 != 0 {
        return state.dword_689dac;
    }
    state.dword_687c48 = 1;
    if state.dword_689dac == 0 {
        events.push("vtable16");
        state.dword_689dac = vtable_create(state.dword_68943c);
        events.push("sub_46DB00");
    }
    if state.dword_689dac != 0 {
        events.push("sub_46F020");
        events.push("sub_46E1A0");
    }
    state.dword_689dac
}

/// `sub_46EF20` (0x0046EF20): dispatch a device index to the input backend.
///
/// First calls `sub_54F8C0`; failure returns 0. For `a1 >= 16`, 16 recurses
/// over 16 devices, 17 uses `fSwap`, 18 uses `dword_689444`, and other
/// values do nothing and return 1. For `a1 < 16`, a non-zero
/// `dword_689448[a1]` dispatches through its vtable slot 52. A failing
/// indirect call returns 0, otherwise the result is 1.
pub fn sub_46ef20(
    a1: i32,
    probe_ok: bool,
    slot_present: bool,
    call_ok: bool,
    events: &mut Vec<&'static str>,
) -> i32 {
    if !probe_ok {
        return 0;
    }
    if a1 >= 16 {
        match a1 {
            16 => {
                events.push("sub_46EF20:16");
                return 1;
            }
            17 => {
                events.push("fSwap");
                return i32::from(call_ok);
            }
            18 => {
                events.push("dword_689444");
                return i32::from(call_ok);
            }
            _ => return 1,
        }
    }
    if slot_present {
        events.push("vtable52");
        return i32::from(call_ok);
    }
    1
}

/// Outcome of `sub_4717C0` (0x004717C0).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Outcome4717c0 {
    pub globals: Option<[u32; 4]>,
    pub events: Vec<&'static str>,
}

/// `sub_4717C0` (0x004717C0): camera-operation cancel path.
///
/// When the 70x70 cell at `(x,y)` equals 6 and `sub_47ED80(a2,"CancelCameraOp")`
/// is non-zero, the four dwords at `0x689E78..84` are copied to
/// `0x7C3C98..A4`. Otherwise it runs `sub_4C19F0`, `sub_43DDE0`, two
/// `sub_43DEA0(slot, dword_660EF0[0])` calls (slots 0 and 1); when
/// `dword_729284 != 0` it additionally calls `sub_43DB90(0,...)` and, for
/// `dword_7C4BEC == 1`, `sub_43DB90(1,...)`.
pub fn sub_4717c0(
    cell_value: i32,
    cancel_callback: bool,
    source: [u32; 4],
    dword_729284: bool,
    dword_7c4bec: i32,
) -> Outcome4717c0 {
    let mut out = Outcome4717c0::default();
    if cell_value == 6 && cancel_callback {
        out.globals = Some(source);
        return out;
    }
    out.events
        .extend(["sub_4C19F0", "sub_43DDE0", "sub_43DEA0:0", "sub_43DEA0:1"]);
    if dword_729284 {
        out.events.push("sub_43DB90:0");
        if dword_7c4bec == 1 {
            out.events.push("sub_43DB90:1");
        }
    }
    out
}

/// `sub_472690` (0x00472690): format a racer file path.
///
/// `sub_4734F0(a1)` returning 0 yields `(-1, "")`. When `sub_472D40() != 0`
/// or the racer's byte at +888 has bit 3 set, it formats `"%sCars\\%s"`;
/// otherwise it concatenates `"%s%s"`. The base comes from `sub_4FC9D0`, the
/// tail from `sub_472720`.
pub fn sub_472690(
    lookup_ok: bool,
    special_dir: bool,
    racer_flag_888_bit8: bool,
    base: &str,
    name: &str,
) -> (i32, String) {
    if !lookup_ok {
        return (-1, String::new());
    }
    let path = if special_dir || racer_flag_888_bit8 {
        format!("{base}Cars\\{name}")
    } else {
        format!("{base}{name}")
    };
    (0, path)
}

/// `sub_473670` (0x00473670): drain the `dword_68A224` linked list.
///
/// Each node is popped through its first dword; nodes with `byte_888 & 8`
/// call `sub_475370()`, then every node calls `sub_4736D0()` and
/// `sub_545B30()`. At the end `dword_68A224` is set to 0 and the result is 0.
pub fn sub_473670(flags_888: &[u8], events: &mut Vec<&'static str>) -> i32 {
    for &flag in flags_888 {
        if flag & 8 != 0 {
            events.push("sub_475370");
        }
        events.push("sub_4736D0");
        events.push("sub_545B30");
    }
    events.push("dword_68A224=0");
    0
}

/// State used by `sub_47D500` (0x0047D500).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct State47d500 {
    pub word_82650c: u16,
    pub dword_68c810: i32,
    pub dword_68c80c: i32,
}

/// `sub_47D500` (0x0047D500): main opponent-menu refresh.
///
/// A zero `word_82650C` calls `sub_47D4C0`; a change of `68C810` copies it
/// into `68C80C` and calls `sub_47D370`. For `dword_7C4BF4` in {1,2} the
/// `MainOpponentBu_0` widget's field 28 is enabled, otherwise
/// `MainOpponentBu_1` is cleared. `AssistsButton_0` and `Assists_1` are
/// looked up and `sub_48FA30` is called.
pub fn sub_47d500(
    table: &mut WidgetTable,
    state: &mut State47d500,
    dword_7c4bf4: i32,
    events: &mut Vec<&'static str>,
) -> i32 {
    if state.word_82650c == 0 {
        events.push("sub_47D4C0");
        state.word_82650c = 1;
    }
    if state.dword_68c810 != state.dword_68c80c {
        state.dword_68c80c = state.dword_68c810;
        events.push("sub_47D370");
    }
    if dword_7c4bf4 == 1 || dword_7c4bf4 == 2 {
        table.widget("MainOpponentBu_0").field_28 = true;
    } else {
        table.widget("MainOpponentBu_1").field_28 = false;
    }
    table.widget("AssistsButton_0");
    table.widget("Assists_1");
    events.push("sub_48FA30");
    0
}

/// State used by `sub_47D5D0` (0x0047D5D0).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct State47d5d0 {
    pub dword_7c4d40: i32,
    pub word_5b3862: u16,
    pub dword_68c810: i32,
    pub dword_7c4bf4: i32,
    pub dword_68c80c: i32,
    pub dword_82651c: i32,
}

/// `sub_47D5D0` (0x0047D5D0): set-player-name page initialisation.
///
/// When `dword_7C4D40 != 0`, clears `word_5B3862`, and in mode 3 clears
/// `68C810` and resets `7C4BF4` to 0. Runs `sub_47D4C0`, copies
/// `68C810` to `68C80C`, runs `sub_47D370`. `SetPlayerName1` is enabled for
/// `dword_82651C == 2` and receives callback 0x0048F8D0; `ShowPlayerName`'s
/// field 88 points at `byte_7C4B30`; `Escape_0` receives 0x0047D2F0; finally
/// `sub_45F2B0` runs and the result is 0.
pub fn sub_47d5d0(
    table: &mut WidgetTable,
    state: &mut State47d5d0,
    events: &mut Vec<&'static str>,
) -> i32 {
    if state.dword_7c4d40 != 0 {
        state.word_5b3862 = 0;
        if state.dword_7c4bf4 == 3 {
            state.dword_68c810 = 0;
            state.dword_7c4bf4 = 0;
        }
    }
    events.push("sub_47D4C0");
    state.dword_68c80c = state.dword_68c810;
    events.push("sub_47D370");
    let v5 = table.widget("SetPlayerName1");
    if state.dword_82651c == 2 {
        v5.byte_8 |= 1;
    }
    v5.field_132 = 0x0048_F8D0;
    table.widget("ShowPlayerName").field_88 = 0x007C_4B30;
    table.widget("Escape_0").field_132 = 0x0047_D2F0;
    events.push("sub_45F2B0");
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn racer416x() -> Racer416x {
        Racer416x {
            field_508: 10,
            field_512: 0,
            field_684: 3,
            word_2044: 0,
            byte_1135: 0,
            byte_1105: 0,
            float_2052: 0.0,
            byte_504: 0,
            field_2100: 7,
            byte_1107: 0,
            byte_1449: 0x42,
            byte_2055: 0,
            float_2036: 3.0,
            float_2080: 0.0,
            field_1996: 0,
            field_1516: 9,
        }
    }

    #[test]
    fn link_wrap_and_distance_kernels_match_decompiled_constants() {
        let mut link = Link402d90 {
            parent: Some(7),
            link_1460: 0,
            field_1524: 0,
            field_1772: 0,
            flags_1732: 0,
        };
        let mut events = Vec::new();
        sub_402d90(
            &mut link,
            0,
            None,
            false,
            false,
            0,
            11,
            22,
            0x10,
            &mut events,
        );
        assert_eq!(link.field_1524, 11);
        assert_eq!(link.field_1772, 22);
        assert_eq!(link.flags_1732, 0x10);
        assert!(events.is_empty());
        sub_402d90(&mut link, 0, None, false, true, 0, 0, 0, 0, &mut events);
        assert_eq!(events, vec!["sub_409600:22"]);
        assert_eq!(link.parent, None);
        let mut link2 = Link402d90 {
            parent: Some(9),
            link_1460: 0,
            field_1524: 0,
            field_1772: 0,
            flags_1732: 0,
        };
        let mut events2 = Vec::new();
        sub_402d90(
            &mut link2,
            0,
            Some(1),
            true,
            false,
            0,
            0,
            0,
            0,
            &mut events2,
        );
        assert_eq!(events2, vec!["sub_409600:26"]);
        let mut link3 = Link402d90 {
            parent: Some(9),
            link_1460: 0,
            field_1524: 0,
            field_1772: 0,
            flags_1732: 0,
        };
        events2.clear();
        sub_402d90(
            &mut link3,
            0,
            Some(2),
            false,
            false,
            0,
            0,
            0,
            0,
            &mut events2,
        );
        assert_eq!(events2, vec!["sub_409600:28"]);

        let mut speed = Speed402ed0 {
            has_parent: false,
            field_2052: 0.0,
            byte_2055: 0,
            byte_1449: 0,
        };
        assert_eq!(
            sub_402ed0(&mut speed, 0, false, false, 5.0),
            Decision402ed0::NoParent(1.190_000_1)
        );
        speed.has_parent = true;
        assert_eq!(
            sub_402ed0(&mut speed, -13, false, false, 5.0),
            Decision402ed0::Near { value: -13, arg: 0 }
        );
        assert_eq!(
            sub_402ed0(&mut speed, 14, true, false, 5.0),
            Decision402ed0::FarSlow(0.800_000_01)
        );
        speed.has_parent = true;
        speed.byte_1449 = 2;
        let decision = sub_402ed0(&mut speed, 14, false, true, 5.0);
        assert_eq!(decision, Decision402ed0::Far { field_2052: 5.0 });
        assert_eq!(speed.byte_2055, 0);

        let base = [1.0f32, 2.0, 3.0];
        let mut pts = [[0.0f32; 3]; 100];
        pts[13] = [10.0, 20.0, 30.0];
        pts[88] = [0.5, 0.25, 0.125];
        assert_eq!(sub_4069b0(base, None, 0, 100, &pts), (base, None));
        let (pos, node) = sub_4069b0(base, Some((98, 0)), 0, 100, &pts);
        assert_eq!(node, Some(13));
        assert_eq!(pos, [11.0, 22.0, 33.0]);
        let (_, node) = sub_4069b0(base, Some((3, 2)), 0, 100, &pts);
        assert_eq!(node, Some(88));

        assert_eq!(wrap_half_distance(10, 0, 10, 0, 100), (5, 15));
        assert_eq!(wrap_half_distance(10, 2, 10, 0, 100), (-5, 5));
        assert_eq!(wrap_half_distance(2, 0, 10, 1, 100), (-5, 97));
        assert_eq!(
            sub_408f00(77, 55, Some((10, 2)), 10, 0, 100),
            Dispatch408f00::Wrapped {
                delta: -5,
                target: 5,
                args: [77, 3, 55, 0, 0, 5, 20, 0]
            }
        );
        assert_eq!(
            sub_408f00(0, 55, Some((10, 2)), 10, 0, 100),
            Dispatch408f00::NoRacer
        );
        assert_eq!(
            sub_408f00(77, 55, None, 10, 0, 100),
            Dispatch408f00::NoParent
        );
    }

    #[test]
    fn standings_threshold_and_rubberband_kernels_match_dump_constants() {
        let target = Racer410f90 {
            id: 1,
            parent_id: 99,
            alive: true,
            flags_504: 2,
            flags_1448: 0,
            field_1524: 0,
            flags_1732: 0,
            node: 50,
        };
        let racers = [
            target,
            Racer410f90 {
                id: 2,
                parent_id: 1,
                alive: true,
                flags_504: 2,
                flags_1448: 0,
                field_1524: 0,
                flags_1732: 0x10,
                node: 50,
            },
        ];
        let mut globals = Global410f90::default();
        let slot = sub_410f90(
            &mut target.clone(),
            1,
            &racers,
            &mut globals,
            false,
            false,
            true,
            |a, b| a - b,
            0,
        );
        assert_eq!(globals.min_distance, 0);
        assert_eq!(globals.positive, vec![0, 1]);
        assert_eq!(slot, 4);
        let mut g2 = Global410f90 {
            min_distance: 40,
            positive: Vec::new(),
            negative: Vec::new(),
        };
        let racers_neg = [
            target,
            Racer410f90 {
                id: 2,
                parent_id: 1,
                alive: true,
                flags_504: 2,
                flags_1448: 0,
                field_1524: 0,
                flags_1732: 0x10,
                node: 60,
            },
        ];
        let mut t2 = target;
        let s2 = sub_410f90(
            &mut t2,
            1,
            &racers_neg,
            &mut g2,
            true,
            false,
            true,
            |a, b| a - b,
            0,
        );
        assert_eq!(g2.min_distance, 0);
        assert_eq!(g2.positive, vec![0]);
        assert_eq!(g2.negative, vec![1]);
        assert_eq!(t2.flags_1448, 0x20);
        assert_eq!(s2, 4);
        let mut g3 = Global410f90 {
            min_distance: 25,
            positive: Vec::new(),
            negative: Vec::new(),
        };
        let mut t3 = target.clone();
        let s3 = sub_410f90(
            &mut t3,
            1,
            &[],
            &mut g3,
            false,
            false,
            true,
            |a, b| a - b,
            0,
        );
        assert_eq!(s3, 3);

        let entry = Entry410950 {
            first: 1,
            plus4: 100.0,
            plus8: 3,
            plus12: 120.0,
        };
        let f = sub_410950(2, 100, Some((1, 150)), 2, 1, entry, 0);
        assert!((f - 2.75).abs() < 1e-6);
        let f2 = sub_410950(2, 100, Some((1, 150)), 2, 1, entry, 2);
        assert!((f2 - 2.75).abs() < 1e-6);
        let f3 = sub_410950(2, 100, Some((1, 90)), 2, 1, entry, 2);
        assert!((f3 - 1.05).abs() < 1e-6);
        let f4 = sub_410950(2, 200, Some((1, 150)), 2, 1, entry, 0);
        assert!((f4 - (1.0 + 2.0 * (1.0 - 0.125))).abs() < 1e-6);
        assert_eq!(sub_410950(0, 100, Some((1, 150)), 2, 1, entry, 0), 1.0);
        assert_eq!(sub_410950(2, 100, None, 2, 1, entry, 0), 1.0);
        assert_eq!(
            sub_410950(2, 100, Some((1, 150)), 2, 1, entry, 0).to_bits(),
            (2.75f32).to_bits()
        );
    }

    #[test]
    fn script_gates_and_speed_caps_match_decompiled_formulas() {
        let early = sub_414c70(true, 15, false, false, false, false, 0);
        assert_eq!(early.ret, 18);
        assert!(early.events.is_empty());
        let hit = sub_414c70(true, 0, true, false, false, true, 77);
        assert_eq!(hit.ret, 1);
        assert_eq!(hit.events[0], "sub_413DA0:0");
        assert!(hit.events.contains(&"sub_413550:41"));
        assert!(hit.codes.contains(&41));
        let miss = sub_414c70(true, 0, false, false, true, false, 77);
        assert!(miss.events.contains(&"sub_413550:122"));
        assert!(miss.events.contains(&"sub_413A80"));
        assert_eq!(*miss.codes.last().unwrap(), 121);
        let miss2 = sub_414c70(true, 0, false, true, false, false, 0);
        assert_eq!(*miss2.codes.last().unwrap(), 120);

        assert_eq!(sub_415140(0, 0, 0, false, 5), (0, vec![], 5));
        assert_eq!(sub_415140(1, 1, 0, false, 5), (1, vec![], 5));
        assert_eq!(sub_415140(1, 0, 10, false, 5), (14, vec![], 5));
        let (ret, ev, payload) = sub_415140(1, 0, 2, true, 42);
        assert_eq!(ret, 1);
        assert_eq!(payload, 42);
        assert_eq!(
            ev,
            vec![
                "sub_413DA0:0",
                "sub_413550:74",
                "sub_413F90:1",
                "sub_413330:1",
                "sub_413DA0:1"
            ]
        );

        let row = [0x34u8, 0x12, 0xAB, 0xCD];
        assert_eq!(sub_415280(7, 0, true, row, false), (7, vec![], row));
        assert_eq!(sub_415280(0, 10, true, row, false).0, 14);
        let (code, ev, out_row) = sub_415280(0, 2, true, row, true);
        assert_eq!(code, 1);
        assert_eq!(out_row, row);
        assert_eq!(
            ev,
            vec![
                "sub_413550:143",
                "sub_413F90:1",
                "sub_413550:142",
                "sub_413330:1",
                "sub_413DA0:1"
            ]
        );
        let (code2, ev2, _) = sub_415280(0, 2, false, row, false);
        assert_eq!(code2, 6);
        assert!(ev2.is_empty());
    }

    #[test]
    fn racer_speed_updaters_match_pairfinal_thresholds_and_caps() {
        let mut r = racer416x();
        r.field_508 = 0;
        let mut events = Vec::new();
        sub_4168e0(&mut r, 2, false, 1.0, &mut events);
        assert_eq!(r.float_2052.to_bits(), 1.0f32.to_bits());
        assert_eq!(r.byte_1449, 0x42);
        assert_eq!(r.byte_1107, 2);
        assert_eq!(r.field_2100, 0);
        assert_eq!(r.byte_1135, 0);
        let mut r10 = racer416x();
        r10.field_508 = 0;
        r10.word_2044 = 10;
        sub_4168e0(&mut r10, 2, false, 2.0, &mut events);
        let expect = ((10.0f64 * 0.3f32 as f64 * 0.013333333656191826f64 + 1.0) * 2.0) as f32;
        assert_eq!(r10.float_2052.to_bits(), expect.to_bits());
        let mut rcap = racer416x();
        rcap.field_508 = 0;
        rcap.byte_504 = 0x80;
        sub_4168e0(&mut rcap, 2, true, 100.0, &mut events);
        assert_eq!(rcap.float_2052.to_bits(), PAIRFINAL_CAP_54);
        assert_eq!(rcap.byte_2055, 0);
        let mut rcap2 = racer416x();
        rcap2.field_508 = 0;
        sub_4168e0(&mut rcap2, 2, false, 100.0, &mut events);
        assert_eq!(rcap2.float_2052.to_bits(), PAIRFINAL_CAP_59);

        let mut rt = racer416x();
        rt.field_508 = 10;
        rt.field_512 = 0;
        rt.field_1996 = 10;
        events.clear();
        sub_4168e0(&mut rt, 2, false, 5.0, &mut events);
        assert_eq!(events, vec!["sub_417DC0"]);
        assert_eq!(rt.byte_1105, 0xFF);
        assert_eq!(rt.float_2052.to_bits(), 5.0f32.to_bits());
        assert_eq!(rt.byte_1135, 1);
        assert_eq!(rt.byte_1449 & 2, 2);
        assert_eq!(rt.byte_1107, 2);

        // sub_416B30: small angle uses field_2036, then the 0.3*0.05 factor.
        let mut rb = racer416x();
        rb.field_508 = 0;
        rb.word_2044 = 2;
        rb.float_2036 = 3.0;
        events.clear();
        sub_416b30(&mut rb, 2, false, 9.0, &mut events);
        let expect_b = ((f64::from(2) * -1.0 * 0.3f32 as f64 * 0.05 + 1.0) * 3.0) as f32;
        assert_eq!(rb.float_2052.to_bits(), expect_b.to_bits());
        assert_eq!(rb.byte_1449 & 2, 0);

        let mut rb2 = racer416x();
        rb2.field_508 = 0;
        rb2.word_2044 = 5;
        sub_416b30(&mut rb2, 2, false, 2.0, &mut events);
        assert!((rb2.float_2052 - 1.85).abs() < 1e-6);

        let mut rb3 = racer416x();
        rb3.field_508 = 0;
        rb3.word_2044 = 6;
        rb3.float_2080 = 0.1;
        sub_416b30(&mut rb3, 2, false, 2.0, &mut events);
        assert_eq!(rb3.float_2052.to_bits(), 0.0f32.to_bits());
        assert_eq!(rb3.float_2036.to_bits(), 0.0f32.to_bits());

        let mut rbt = racer416x();
        rbt.field_508 = 10;
        rbt.field_512 = 0;
        rbt.float_2080 = 0.1;
        events.clear();
        sub_416b30(&mut rbt, 2, false, 2.0, &mut events);
        assert_eq!(events, vec!["sub_417DC0"]);
        assert_eq!(rbt.byte_1105, 0xFF);
        assert_eq!(rbt.byte_1135, 1);
        assert_eq!(rbt.float_2036.to_bits(), 0.0f32.to_bits());

        // sub_416E00
        let mut re = racer416x();
        re.field_508 = 0;
        re.byte_504 = 0x80;
        re.word_2044 = 0;
        events.clear();
        sub_416e00(&mut re, 2, true, 100.0, &mut events);
        assert_eq!(re.float_2052.to_bits(), PAIRFINAL_CAP_54);
        assert_eq!(re.byte_504 & 0x80, 0x80);
        assert_eq!(re.byte_1449 & 0x42, 0);
        assert_eq!(re.field_1516, 0);
        assert_eq!(re.byte_2055 & 0x80, 0x80);
        let mut re2 = racer416x();
        re2.field_508 = 0;
        re2.float_2080 = -1.0;
        sub_416e00(&mut re2, 2, true, 1.0, &mut events);
        assert_eq!(re2.byte_2055 & 0x80, 0);
        let mut ret = racer416x();
        ret.field_508 = 10;
        ret.field_512 = 0;
        ret.float_2080 = -0.5;
        events.clear();
        sub_416e00(&mut ret, 2, false, 1.0, &mut events);
        assert_eq!(events, vec!["sub_417DC0"]);
        assert_eq!(ret.byte_1105, 0xFF);
        assert_eq!(ret.float_2036.to_bits(), 0.0f32.to_bits());
        assert_eq!(ret.byte_1135, 1);

        let (rid, ev) = sub_41b020(55, 0, 123);
        assert_eq!(rid, 0);
        assert_eq!(
            ev,
            vec![
                "sub_41A180",
                "sub_419D10",
                "sub_41A290",
                "sub_41A6B0",
                "sub_41A5C0",
                "sub_41A950",
                "sub_41AB40",
                "sub_41A7D0"
            ]
        );
        let (rid2, ev2) = sub_41b020(55, 4, 123);
        assert_eq!(rid2, 55);
        assert_eq!(ev2, vec!["sub_41A180", "sub_419D10", "sub_41A290"]);
        assert_eq!(sub_41c4c0(1.25, 88), (88, vec!["sub_4385D0", "sub_41C360"]));
    }

    #[test]
    fn state_transition_and_scene_classification_helpers_match_decompile() {
        let mut st = State41fb30 {
            mode_7c3d0c: 1,
            value_7c3cdc: 0,
            flag_5aebf4: 1,
            flag_5aebf8: 0,
            mirror_5aec04: 99,
            flag_5cea74: 0,
        };
        let mut ev = Vec::new();
        let mut calls = Vec::new();
        let result = sub_41fb30(
            &mut st,
            2,
            |a| {
                calls.push(a);
                a + 10
            },
            || 5,
            &mut ev,
        );
        assert_eq!(st.mirror_5aec04, 0);
        assert_eq!(st.flag_5cea74, 1);
        assert_eq!(calls, vec![0, 0]);
        assert_eq!(result, 10);
        assert_eq!(ev, vec!["sub_42E560"]);
        assert_eq!(st.flag_5aebf4, 1);
        let mut st2 = State41fb30 {
            mode_7c3d0c: 0,
            value_7c3cdc: 1,
            flag_5aebf4: 0,
            flag_5aebf8: 1,
            mirror_5aec04: 99,
            flag_5cea74: 0,
        };
        ev.clear();
        let r2 = sub_41fb30(&mut st2, 2, |_| -1, || -1, &mut ev);
        assert_eq!(st2.mirror_5aec04, 1);
        assert_eq!(r2, -1);
        assert_eq!(st2.flag_5aebf4, 0);
        assert_eq!(st2.flag_5aebf8, 0);
        assert!(ev.is_empty());

        let mut rng_values = [4981u64, 0, 7].into_iter();
        let out = sub_424620(501, 10, 0, 0, 0, || rng_values.next().unwrap(), |v| v + 1);
        assert_eq!(out.rng_args, vec![(90, 7)]);
        assert_eq!(out.callback_return, Some(65));
        assert_eq!(out.events, vec!["sub_5474D8", "sub_42E1F0:64"]);
        let mut rng2 = [4980u64, 9999].into_iter();
        let out2 = sub_424620(600, 10, 0, 0, 0, || rng2.next().unwrap(), |v| v);
        assert!(out2.rng_args.is_empty());
        assert_eq!(out2.events, Vec::<&str>::new());
        let mut rng3 = [9999u64].into_iter();
        let out3 = sub_424620(166, 10, 1, 1, 1, || rng3.next().unwrap(), |v| v);
        assert!(out3.rng_args.is_empty());
        assert_eq!(out3.events, vec!["sub_42E1F0:64"]);
        assert_eq!(out3.callback_return, None);
        let mut rng5 = [4981u64, 0].into_iter();
        let out5 = sub_424620(501, 10, 0, 1, 1, || rng5.next().unwrap(), |v| v);
        assert_eq!(out5.rng_args, vec![(90, 49152)]);
        assert_eq!(out5.events, vec!["sub_5474D8", "sub_42E1F0:64"]);
        let mut rng4 = [0u64].into_iter();
        let out4 = sub_424620(700, 10, 0, 0, 1, || rng4.next().unwrap(), |v| v);
        assert!(out4.rng_args.is_empty());

        let mut events = Vec::new();
        assert_eq!(sub_429910(3, 9, -1, 0, &mut events), -1);
        assert!(events.is_empty());
        assert_eq!(sub_429910(3, 9, 0, 1, &mut events), 9);
        assert_eq!(events, vec!["sub_4293F0", "sub_525800"]);
        events.clear();
        assert_eq!(sub_429910(3, 12, 0, 0, &mut events), 12);
        assert_eq!(events, vec!["sub_429350", "sub_4293F0", "sub_525800"]);
    }

    #[test]
    fn menu_widget_wiring_and_descriptor_helpers_match_decompile() {
        let mut table = WidgetTable::default();
        let mut events = Vec::new();
        assert_eq!(sub_442370(&mut table, 0, 0, 10, 20, &mut events), 0);
        assert_eq!(table.get("PlayerCarTitle").unwrap().field_88, 10);
        assert_eq!(table.get("CarColorChange").unwrap().field_132, 0x0044_2130);
        assert_eq!(table.get("HideThis").unwrap().byte_8, 0x80);
        assert_eq!(
            table.get("CarSelectObj3d_1").unwrap().field_268,
            0x0054_13D0
        );
        assert_eq!(table.get("CeEditP1").unwrap().field_132, 0x0044_20D0);
        assert_eq!(events, vec!["sub_530080", "sub_4481B0"]);
        events.clear();
        assert_eq!(sub_442370(&mut table, 1, 1, 10, 20, &mut events), 0);
        assert_eq!(table.get("PlayerCarTitle").unwrap().field_88, 20);
        assert_eq!(table.get("CeEditP1").unwrap().byte_8 & 1, 1);
        assert_eq!(events.iter().filter(|e| **e == "sub_530080").count(), 2);

        events.clear();
        assert_eq!(sub_442690(&mut table, 0, 0, false, &mut events), 0);
        assert_eq!(table.get("CeEditP2").unwrap().field_132, 0x0044_2100);
        assert_eq!(
            table.get("CarColorChange_1").unwrap().field_132,
            0x0044_21E0
        );
        assert_eq!(table.get("Showcase_0").unwrap().byte_8 & 1, 1);
        assert_eq!(
            table.get("CarSelectObj3d_2").unwrap().field_268,
            0x0054_1530
        );
        assert_eq!(events, vec!["sub_4481B0"]);
        events.clear();
        assert_eq!(sub_442690(&mut table, 2, 0, true, &mut events), 0);
        assert_eq!(table.get("CeEditP2").unwrap().byte_8 & 1, 1);
        assert_eq!(table.get("Showcase_0").unwrap().byte_8 & 1, 0);

        events.clear();
        table.widget("Opponent3dObj").field_236 = 37;
        let (ret, arg) = sub_442c40(&mut table, 0, 0, &mut events);
        assert_eq!((ret, arg), (0, 32));
        assert_eq!(table.get("OppNum").unwrap().byte_8 & 1, 0);
        assert_eq!(table.get("OppNumCascade").unwrap().byte_8 & 0x81, 0);
        assert_eq!(events, vec!["sub_4429F0", "sub_442960", "sub_442AB0"]);
        events.clear();
        let (_, arg2) = sub_442c40(&mut table, 3, 0, &mut events);
        assert_eq!(arg2, 32);
        assert_eq!(table.get("OppNum").unwrap().byte_8 & 1, 1);
        assert_eq!(table.get("OppNumCascade").unwrap().byte_8 & 0x81, 0x81);

        let (ret, v) = sub_442d10(&mut table, 3, 0, 0, &mut events);
        assert_eq!((ret, v), (0, 3));
        assert_eq!(sub_442d10(&mut table, 5, 0, 0, &mut events).1, 0);
        assert_eq!(sub_442d10(&mut table, 0, 0, 0, &mut events).1, 0);
        table.widget("Opponent3dObj_0").field_228 = 33;
        events.clear();
        let (_, v2) = sub_442d10(&mut table, 4, 0, 0, &mut events);
        assert_eq!(v2, 4);
        assert_eq!(table.get("Opponent3dObj_0").unwrap().field_268, 0x0054_1690);
        assert_eq!(table.get("Opponent3dObj_0").unwrap().field_228, 33);
        assert_eq!(table.get("OpponentOppcar").unwrap().field_88, 0x0054_08E0);
        assert_eq!(table.get("OppNum_0").unwrap().field_88, 0x0054_08E0);
        assert_eq!(table.get("OppNumCascade_0").unwrap().field_88, 0x0054_08E0);
        assert_eq!(
            events,
            vec!["sub_442960", "sub_4429F0", "sub_4481B0", "sub_442AB0"]
        );

        events.clear();
        let bad = sub_444fd0([4096, 0, 77], false, true, 0x1234, &mut events);
        assert_eq!(bad.ret, -1);
        assert_eq!(bad.meta, [4096, 0, 77]);
        let bad2 = sub_444fd0([4096, 0, 77], true, false, 0x1234, &mut events);
        assert_eq!(bad2.ret, -1);
        let good = sub_444fd0([4096, 0, 77], true, true, 0x1234, &mut events);
        assert_eq!(good.ret, 0);
        assert_eq!(good.meta[2], 0x1234);
        assert_eq!(good.events, vec!["sub_548660", "sub_545B30"]);
    }

    #[test]
    fn slot_state_transition_matches_decompiled_branches() {
        let mut slots = Slots42ec20::default();
        let mut events = Vec::new();
        assert_eq!(sub_42ec20(&mut slots, 0, 0, 3, 0, 0, 40, &mut events), 0);
        assert_eq!((slots.state[0], slots.flags_360[0]), (1, 0));
        assert_eq!(slots.timer_50[0], 240);
        assert_eq!(events, vec!["sub_42E8C0"]);
        events.clear();
        assert_eq!(sub_42ec20(&mut slots, 0, 0, 3, 99, 0, 40, &mut events), 0);
        assert!(events.is_empty());
        events.clear();
        assert_eq!(sub_42ec20(&mut slots, 1, 1, 3, 0, 0, 40, &mut events), 1);
        assert_eq!((slots.flags_360[1], slots.timer_68[1]), (1, -1));
        assert_eq!(events, vec!["sub_42EA40"]);
        events.clear();
        assert_eq!(sub_42ec20(&mut slots, 2, 0, 5, 0, 0, 40, &mut events), 2);
        assert_eq!((slots.flags_360[2], slots.timer_68[2]), (1, -1));
        assert_eq!(events, vec!["sub_42EAF0"]);
        events.clear();
        sub_42ec20(&mut slots, 3, 0, 3, 51, 7, 40, &mut events);
        assert_eq!((slots.flags_360[3], slots.timer_68[3]), (1, 127));
        assert_eq!(events, vec!["sub_42E9C0"]);
        events.clear();
        sub_42ec20(&mut slots, 4, 0, 0, 50, 39, 40, &mut events);
        assert_eq!((slots.flags_360[4], slots.timer_68[4]), (1, -1));
        assert_eq!(events, vec!["sub_42EAF0"]);
    }

    #[test]
    fn racer_motion_and_action_helpers_match_decompile() {
        let mut r = Racer44b820::default();
        r.ptr_808[0] = true;
        r.ptr_812_byte8[0] = 0x25;
        r.field_2492[0] = 0x3F80_0000;
        let mut events = Vec::new();
        let mut seen = -1;
        sub_44b820(
            &r,
            0,
            |v| {
                seen = v;
                1
            },
            &mut events,
        );
        assert_eq!(seen, 5);
        assert_eq!(events, vec!["sub_44AEA0:1"]);
        events.clear();
        r.ptr_808[2] = true;
        r.ptr_812_byte8[2] = 2;
        r.field_2492[2] = 0x3F80_0000;
        sub_44b820(&r, 2, |_| 1, &mut events);
        assert_eq!(events, vec!["sub_44AEA0:1", "sub_5283A0"]);
        events.clear();
        sub_44b820(&r, 1, |_| 1, &mut events);
        assert_eq!(events, vec!["sub_44ADA0"]);
        events.clear();
        sub_44b820(&r, 0, |_| 2, &mut events);
        assert_eq!(events, vec!["sub_44AEA0:2"]);
        events.clear();
        sub_44b820(&r, 0, |_| 3, &mut events);
        assert_eq!(events, vec!["sub_44ADA0"]);
        r.ptr_808[1] = true;
        r.ptr_812_byte8[1] = 2;
        r.field_2492[1] = 0x3F80_0000;
        events.clear();
        sub_44b820(&r, 1, |_| 1, &mut events);
        assert_eq!(events, vec!["sub_44AEA0:1"]);
        let mut r2 = Racer44b820::default();
        r2.word_420 = 1;
        r2.field_472 = 0x16;
        r2.field_2492[0] = 0x3F80_0000;
        let mut seen2 = -1;
        events.clear();
        sub_44b820(
            &r2,
            0,
            |v| {
                seen2 = v;
                3
            },
            &mut events,
        );
        assert_eq!(seen2, 6);
        assert_eq!(events, vec!["sub_44ADA0"]);
        r2.field_2492[0] = 0;
        events.clear();
        sub_44b820(&r2, 0, |_| 1, &mut events);
        assert_eq!(events, vec!["sub_44ADA0"]);

        events.clear();
        let mut calls = Vec::new();
        let mut calls2 = Vec::new();
        let (a, b) = sub_44dbf0(
            7,
            9,
            |x| {
                calls.push(("driver", x));
                100 + x
            },
            |x, y| {
                calls2.push(("transform", x + y));
                200 + x + y
            },
            &mut events,
        );
        assert_eq!((a, b), (107, 218));
        assert_eq!(calls, vec![("driver", 7)]);
        assert_eq!(calls2, vec![("transform", 18)]);
        assert_eq!(
            events,
            vec![
                "sub_43AC40",
                "sub_439AB0",
                "sub_44D7E0",
                "sub_44C430",
                "sub_44BB90",
                "sub_44BD80"
            ]
        );

        let mut r = Racer44ddd0 {
            byte_4: 1,
            field_1136: 2,
            field_2108: 9,
            field_424: 4,
            field_428: 0x8000_0001,
            field_456: 5,
            field_2304: 3,
            field_2348: 8,
        };
        events.clear();
        assert_eq!(sub_44ddd0(&mut r, 99, 55, &mut events), 55);
        assert_eq!(r.field_2108, 0);
        assert_eq!(r.field_1136, 1);
        assert_eq!((r.field_424, r.field_428, r.field_456), (0, 0, 0));
        assert_eq!(
            events,
            vec![
                "sub_449960",
                "sub_40D0E0",
                "sub_40A9A0",
                "sub_44DC60",
                "sub_4496D0",
                "sub_449160",
                "sub_449B30",
                "sub_44DBF0"
            ]
        );
        let mut r2 = Racer44ddd0 {
            byte_4: 0,
            field_1136: 5,
            field_2108: 9,
            field_424: 4,
            field_428: 0x8000_0001,
            field_456: 5,
            field_2304: 7,
            field_2348: 8,
        };
        events.clear();
        assert_eq!(sub_44ddd0(&mut r2, 99, 55, &mut events), 44);
        assert_eq!(r2.field_2108, 0);
        assert_eq!(r2.field_1136, 0);
        assert_eq!(r2.field_2304, 0);
        assert_eq!(r2.field_2348, 0);
        assert_eq!(events, vec!["sub_448E60", "sub_44DA70", "sub_547C8C:44"]);
        r2.field_2304 = 0;
        events.clear();
        sub_44ddd0(&mut r2, 99, 55, &mut events);
        assert_eq!(events, vec!["sub_44DA70", "sub_547C8C:44"]);

        events.clear();
        let mut calls = Vec::new();
        let ret = sub_4606f0(
            13 | 0xABCD_0000,
            true,
            false,
            |k, v| {
                calls.push((k, v));
                (k, v) == (16, 270)
            },
            &mut events,
        );
        assert_eq!(ret, 2);
        assert_eq!(calls, vec![(16, 270)]);
        assert_eq!(events, vec!["sub_44F8C0:18432"]);
        events.clear();
        calls.clear();
        assert_eq!(
            sub_4606f0(
                13,
                true,
                false,
                |k, v| {
                    calls.push((k, v));
                    (k, v) == (16, 374)
                },
                &mut events
            ),
            2
        );
        assert_eq!(calls, vec![(16, 270), (16, 374)]);
        assert_eq!(events, vec!["sub_44F8C0:20480"]);
        events.clear();
        calls.clear();
        assert_eq!(
            sub_4606f0(
                13,
                true,
                false,
                |k, v| {
                    calls.push((k, v));
                    false
                },
                &mut events
            ),
            0
        );
        assert_eq!(calls, vec![(16, 270), (16, 374), (16, 119), (16, 223)]);
        assert!(events.is_empty());
        calls.clear();
        assert_eq!(
            sub_4606f0(
                13,
                true,
                false,
                |k, v| {
                    calls.push((k, v));
                    (k, v) == (16, 119)
                },
                &mut events
            ),
            2
        );
        assert_eq!(calls, vec![(16, 270), (16, 374), (16, 119)]);
        assert_eq!(events, vec!["sub_53AE60"]);
        events.clear();
        assert_eq!(sub_4606f0(12, true, false, |_, _| true, &mut events), 0);
        assert_eq!(sub_4606f0(13, false, false, |_, _| true, &mut events), 0);
        assert_eq!(sub_4606f0(13, true, true, |_, _| true, &mut events), 0);
        assert!(events.is_empty());

        events.clear();
        assert_eq!(sub_463e50(3, 0, 0, &mut events), (2, true));
        assert_eq!(sub_463e50(1, 5, 5, &mut events), (2, true));
        assert!(events.is_empty());
        assert_eq!(sub_463e50(1, 4, 5, &mut events), (2, false));
        assert_eq!(sub_463e50(1, 5, -1, &mut events), (2, false));
        assert_eq!(sub_463e50(0, 5, 5, &mut events), (2, false));
        assert_eq!(sub_463e50(1, 7, 5, &mut events), (2, true));
        assert_eq!(
            events,
            vec![
                "sub_4510F0",
                "sub_473450",
                "sub_4520F0",
                "sub_476B80",
                "sub_451380",
                "sub_4509D0"
            ]
        );
        events.clear();
        assert_eq!(sub_464550(9, -1, 10, &mut events), 2);
        assert!(events.is_empty());
        assert_eq!(sub_464550(9, 0, 10, &mut events), 2);
        assert_eq!(
            events,
            vec![
                "sub_4731F0",
                "sub_492550",
                "sub_47EE80:262",
                "sub_492550",
                "sub_47EE80",
                "sub_4A6BC0"
            ]
        );
    }

    #[test]
    fn late_menu_and_state_machine_helpers_match_decompile() {
        let mut events = Vec::new();
        let mut st = State46da70::default();
        let mut created = Vec::new();
        let r = sub_46da70(
            &mut st,
            Some(5),
            |v| {
                created.push(v);
                7
            },
            &mut events,
        );
        assert_eq!(r, 7);
        assert_eq!(created, vec![5]);
        assert_eq!(st.dword_687c48, 1);
        assert_eq!(st.dword_689dac, 7);
        assert_eq!(
            events,
            vec![
                "sub_46D2F0",
                "vtable16",
                "sub_46DB00",
                "sub_46F020",
                "sub_46E1A0"
            ]
        );
        events.clear();
        assert_eq!(
            sub_46da70(
                &mut st,
                None,
                |_| panic!("cached path must not call"),
                &mut events
            ),
            7
        );
        assert!(events.is_empty());
        let mut st0 = State46da70::default();
        events.clear();
        assert_eq!(sub_46da70(&mut st0, None, |_| 1, &mut events), 0);
        assert_eq!(events, vec!["sub_46D2F0"]);
        assert_eq!(st0.dword_687c48, 0);
        let mut st2 = State46da70 {
            dword_68943c: 5,
            dword_687c48: 0,
            dword_689dac: 0,
        };
        events.clear();
        assert_eq!(sub_46da70(&mut st2, None, |_| 0, &mut events), 0);
        assert_eq!(events, vec!["vtable16", "sub_46DB00"]);
        assert_eq!(st2.dword_687c48, 1);
        assert_eq!(st2.dword_689dac, 0);

        events.clear();
        assert_eq!(sub_46ef20(5, false, true, true, &mut events), 0);
        assert!(events.is_empty());
        assert_eq!(sub_46ef20(16, true, false, true, &mut events), 1);
        assert_eq!(events, vec!["sub_46EF20:16"]);
        events.clear();
        assert_eq!(sub_46ef20(17, true, false, false, &mut events), 0);
        assert_eq!(events, vec!["fSwap"]);
        events.clear();
        assert_eq!(sub_46ef20(18, true, false, true, &mut events), 1);
        assert_eq!(events, vec!["dword_689444"]);
        events.clear();
        assert_eq!(sub_46ef20(19, true, false, false, &mut events), 1);
        assert!(events.is_empty());
        assert_eq!(sub_46ef20(5, true, true, true, &mut events), 1);
        assert_eq!(events, vec!["vtable52"]);
        events.clear();
        assert_eq!(sub_46ef20(5, true, true, false, &mut events), 0);
        assert_eq!(events, vec!["vtable52"]);
        events.clear();
        assert_eq!(sub_46ef20(5, true, false, false, &mut events), 1);
        assert!(events.is_empty());

        let out = sub_4717c0(6, true, [1, 2, 3, 4], false, 0);
        assert_eq!(out.globals, Some([1, 2, 3, 4]));
        assert!(out.events.is_empty());
        let out2 = sub_4717c0(5, true, [1, 2, 3, 4], false, 0);
        assert!(out2.globals.is_none());
        assert_eq!(
            out2.events,
            vec!["sub_4C19F0", "sub_43DDE0", "sub_43DEA0:0", "sub_43DEA0:1"]
        );
        let out3 = sub_4717c0(6, false, [0; 4], true, 1);
        assert_eq!(
            out3.events,
            vec![
                "sub_4C19F0",
                "sub_43DDE0",
                "sub_43DEA0:0",
                "sub_43DEA0:1",
                "sub_43DB90:0",
                "sub_43DB90:1"
            ]
        );
        let out4 = sub_4717c0(6, false, [0; 4], true, 0);
        assert_eq!(out4.events.len(), 5);
        assert_eq!(out4.events[4], "sub_43DB90:0");

        assert_eq!(
            sub_472690(false, false, false, "X:\\", "car.fce"),
            (-1, String::new())
        );
        assert_eq!(
            sub_472690(true, false, false, "X:\\", "car.fce"),
            (0, "X:\\car.fce".to_string())
        );
        assert_eq!(
            sub_472690(true, true, false, "X:\\", "car.fce"),
            (0, "X:\\Cars\\car.fce".to_string())
        );
        assert_eq!(
            sub_472690(true, false, true, "X:\\", "car.fce"),
            (0, "X:\\Cars\\car.fce".to_string())
        );

        events.clear();
        assert_eq!(sub_473670(&[0, 8, 9], &mut events), 0);
        assert_eq!(
            events,
            vec![
                "sub_4736D0",
                "sub_545B30",
                "sub_475370",
                "sub_4736D0",
                "sub_545B30",
                "sub_475370",
                "sub_4736D0",
                "sub_545B30",
                "dword_68A224=0"
            ]
        );
        events.clear();
        assert_eq!(sub_473670(&[], &mut events), 0);
        assert_eq!(events, vec!["dword_68A224=0"]);

        let mut table = WidgetTable::default();
        let mut s = State47d500 {
            word_82650c: 0,
            dword_68c810: 5,
            dword_68c80c: 3,
        };
        events.clear();
        assert_eq!(sub_47d500(&mut table, &mut s, 1, &mut events), 0);
        assert_eq!(s.dword_68c80c, 5);
        assert_eq!(events, vec!["sub_47D4C0", "sub_47D370", "sub_48FA30"]);
        assert!(table.get("MainOpponentBu_0").unwrap().field_28);
        events.clear();
        assert_eq!(sub_47d500(&mut table, &mut s, 0, &mut events), 0);
        assert!(!table.get("MainOpponentBu_1").unwrap().field_28);
        assert_eq!(events, vec!["sub_48FA30"]);

        let mut table2 = WidgetTable::default();
        let mut s2 = State47d5d0 {
            dword_7c4d40: 1,
            word_5b3862: 9,
            dword_68c810: 7,
            dword_7c4bf4: 3,
            dword_68c80c: 0,
            dword_82651c: 2,
        };
        events.clear();
        assert_eq!(sub_47d5d0(&mut table2, &mut s2, &mut events), 0);
        assert_eq!(events, vec!["sub_47D4C0", "sub_47D370", "sub_45F2B0"]);
        assert_eq!(s2.word_5b3862, 0);
        assert_eq!(s2.dword_68c810, 0);
        assert_eq!(s2.dword_7c4bf4, 0);
        assert_eq!(s2.dword_68c80c, 0);
        assert_eq!(table2.get("SetPlayerName1").unwrap().byte_8 & 1, 1);
        assert_eq!(table2.get("SetPlayerName1").unwrap().field_132, 0x0048_F8D0);
        assert_eq!(table2.get("ShowPlayerName").unwrap().field_88, 0x007C_4B30);
        assert_eq!(table2.get("Escape_0").unwrap().field_132, 0x0047_D2F0);
    }
}
