//! Alignment batch 173: retail 4.50 code in `0x00401000..0x00480000`.
//!
//! Every public item restates one `re/decompiled/all/*.c` body as safe Rust and
//! has numeric assertions pinned to the decompiled constants or to the
//! `build/rdc/pairfinal.full.bin` capture.  Functions whose retail tail calls a
//! renderer, input-device vtable or other out-of-batch callback only model the
//! deterministic part here; the ledger marks those rows `partial`.
#![allow(dead_code)]

use crate::retail_align_batch165::sub_47fef0;

// ---------------------------------------------------------------------------
// 0x0041D600: per-track radius/speed threshold table
// ---------------------------------------------------------------------------

/// `sub_41D600`: returns one of the hard-coded track values selected by
/// `dword_7C4CE4` (the current track id).  The pairfinal capture has track 0;
/// all branches below are the literal constants from the decompiled body.
pub fn sub_41d600_track_value(track: u32, a1: i32) -> f64 {
    match track {
        0 => {
            if a1 > 675 || a1 <= 126 {
                22.222401
            } else {
                13.889
            }
        }
        1 => {
            if a1 > 627 {
                13.889
            } else if a1 > 393 {
                27.778
            } else if a1 > 326 || a1 <= 26 {
                13.889
            } else {
                27.778
            }
        }
        2 => 13.889,
        3 | 5 => 22.222401,
        4 => {
            if a1 > 236 || a1 <= 8 {
                22.222401
            } else {
                13.889
            }
        }
        6 => 18.0557,
        7 | 8 | 9 => 111.7575,
        10 => {
            if a1 > 630 || a1 <= 488 {
                22.3515
            } else {
                13.4109
            }
        }
        11 => {
            if a1 > 1000 {
                24.586651
            } else if a1 > 790 {
                31.292101
            } else if a1 <= 170 {
                24.586651
            } else {
                29.05695
            }
        }
        12 => 22.3515,
        13 => {
            if a1 > 1390 || a1 <= 1320 {
                22.222401
            } else {
                13.889
            }
        }
        14 => {
            if a1 > 339 || a1 <= 295 {
                22.3515
            } else {
                8.9406004
            }
        }
        15 | 16 => 22.3515,
        17 => {
            if a1 > 1630 || a1 <= 1549 {
                22.222401
            } else {
                13.889
            }
        }
        18 => {
            if a1 > 1000 || a1 <= 400 {
                20.11635
            } else {
                15.64605
            }
        }
        _ => 20.11635,
    }
}

// ---------------------------------------------------------------------------
// 0x00442F80..0x004432E0: seven clamped linear channels
// ---------------------------------------------------------------------------

const LERP_CH0_LOW: f32 = f32::from_bits(0x0000_0000); // pairfinal 0x5BA2A0 = 0.0
const LERP_CH0_HIGH: f32 = f32::from_bits(0x4000_0000); // pairfinal 0x5BA284 = 2.0
const LERP_CH1_LOW: f32 = f32::from_bits(0xBE4C_CCCD); // pairfinal 0x5BA2A4 = -0.2
const LERP_CH1_HIGH: f32 = f32::from_bits(0x3E4C_CCCD); // pairfinal 0x5BA288 = 0.2
const LERP_CH2_LOW: f32 = f32::from_bits(0x3F4C_CCCD); // pairfinal 0x5BA2A8 = 0.8
const LERP_CH2_HIGH: f32 = f32::from_bits(0x3F99_999A); // pairfinal 0x5BA28C = 1.2
const LERP_CH3_LOW: f32 = f32::from_bits(0x3F59_999A); // pairfinal 0x5BA2AC = 0.85
const LERP_CH3_HIGH: f32 = f32::from_bits(0x3F93_3333); // pairfinal 0x5BA290 = 1.15
const LERP_CH4_LOW: f32 = f32::from_bits(0x3F00_0000); // pairfinal 0x5BA2B0 = 0.5
const LERP_CH4_HIGH: f32 = f32::from_bits(0x3FC0_0000); // pairfinal 0x5BA294 = 1.5
const LERP_CH5_LOW: f32 = f32::from_bits(0x0000_0000); // pairfinal 0x5BA2B4 = 0.0
const LERP_CH5_HIGH: f32 = f32::from_bits(0x4000_0000); // pairfinal 0x5BA298 = 2.0
const LERP_CH6_LOW: f32 = f32::from_bits(0x0000_0000); // pairfinal 0x5BA2B8 = 0.0
const LERP_CH6_HIGH: f32 = f32::from_bits(0x4000_0000); // pairfinal 0x5BA29C = 2.0

/// The branch order of the `v4 <= v3`, `v1 <= v5` tests in the decompiled
/// bodies, reproduced as written (including the NaN path).
fn lerp_clamped(low: f32, high: f32, t: f32) -> f32 {
    let candidate = t * (high - low) + low;
    let v1 = if low <= candidate { candidate } else { low };
    if v1 <= high {
        if low <= candidate {
            candidate
        } else {
            low
        }
    } else {
        high
    }
}

/// `sub_442F80`: `clamp(t*(2.0-0.0)+0.0, 0.0, 2.0)`; result is stored in
/// `dword_661A14` by the retail body.
pub fn sub_442f80_channel(t: f32) -> f32 {
    lerp_clamped(LERP_CH0_LOW, LERP_CH0_HIGH, t)
}

/// `sub_443010`: clamped `t*(-0.2..0.2)` channel (stored at `dword_661A18`).
pub fn sub_443010_channel(t: f32) -> f32 {
    lerp_clamped(LERP_CH1_LOW, LERP_CH1_HIGH, t)
}

/// `sub_4430A0`: clamped `t*(0.8..1.2)` channel (stored at `dword_661A1C`).
pub fn sub_4430a0_channel(t: f32) -> f32 {
    lerp_clamped(LERP_CH2_LOW, LERP_CH2_HIGH, t)
}

/// `sub_443130`: clamped `t*(0.85..1.15)` channel (stored at `dword_661A20`).
pub fn sub_443130_channel(t: f32) -> f32 {
    lerp_clamped(LERP_CH3_LOW, LERP_CH3_HIGH, t)
}

/// `sub_4431C0`: clamped `t*(0.5..1.5)` channel (stored at `dword_661A24`).
pub fn sub_4431c0_channel(t: f32) -> f32 {
    lerp_clamped(LERP_CH4_LOW, LERP_CH4_HIGH, t)
}

/// `sub_443250`: clamped `t*(0.0..2.0)` channel (stored at `dword_661A28`).
pub fn sub_443250_channel(t: f32) -> f32 {
    lerp_clamped(LERP_CH5_LOW, LERP_CH5_HIGH, t)
}

/// `sub_4432E0`: clamped `t*(0.0..2.0)` channel (stored at `dword_661A2C`).
pub fn sub_4432e0_channel(t: f32) -> f32 {
    lerp_clamped(LERP_CH6_LOW, LERP_CH6_HIGH, t)
}

// ---------------------------------------------------------------------------
// 0x00453A10 and 0x00453B90: Win32 exception decoder
// ---------------------------------------------------------------------------

/// `sub_453A10`: maps an NTSTATUS exception code to the exact literals from
/// `re/ida/out/strings.json`; unknown codes use the `Unknown exception code
/// %08X` format.
pub fn sub_453a10_exception_name(code: u32) -> String {
    if code < 0xC000_008E {
        if code < 0xC000_001D {
            if code < 0x8000_0003 {
                if code == 0x8000_0002 {
                    return "EXCEPTION_DATATYPE_MISALIGNMENT".to_owned();
                }
            } else {
                if code <= 0x8000_0003 {
                    return "EXCEPTION_BREAKPOINT".to_owned();
                }
                if code <= 0x8000_0004 {
                    return "EXCEPTION_SINGLE_STEP".to_owned();
                }
                if code == 0xC000_0006 {
                    return "EXCEPTION_IN_PAGE_ERROR".to_owned();
                }
            }
        } else {
            if code <= 0xC000_001D {
                return "EXCEPTION_ILLEGAL_INSTRUCTION".to_owned();
            }
            if code < 0xC000_0026 {
                if code == 0xC000_0025 {
                    return "EXCEPTION_NONCONTINUABLE_EXCEPTION".to_owned();
                }
            } else {
                if code <= 0xC000_0026 {
                    return "EXCEPTION_INVALID_DISPOSITION".to_owned();
                }
                if code >= 0xC000_008C {
                    if code <= 0xC000_008C {
                        return "EXCEPTION_ARRAY_BOUNDS_EXCEEDED".to_owned();
                    }
                    return "EXCEPTION_FLT_DENORMAL_OPERAND".to_owned();
                }
            }
        }
        return format!("Unknown exception code {code:08X}");
    }
    if code <= 0xC000_008E {
        return "EXCEPTION_FLT_DIVIDE_BY_ZERO".to_owned();
    }
    if code >= 0xC000_0093 {
        if code <= 0xC000_0093 {
            return "EXCEPTION_FLT_UNDERFLOW".to_owned();
        }
        if code < 0xC000_0095 {
            return "EXCEPTION_INT_DIVIDE_BY_ZERO".to_owned();
        }
        if code <= 0xC000_0095 {
            return "EXCEPTION_INT_OVERFLOW".to_owned();
        }
        if code <= 0xC000_0096 {
            return "EXCEPTION_PRIV_INSTRUCTION".to_owned();
        }
        if code == 0xC000_00FD {
            return "EXCEPTION_STACK_OVERFLOW".to_owned();
        }
        return format!("Unknown exception code {code:08X}");
    }
    if code < 0xC000_0090 {
        return "EXCEPTION_FLT_INEXACT_RESULT".to_owned();
    }
    if code <= 0xC000_0090 {
        return "EXCEPTION_FLT_INVALID_OPERATION".to_owned();
    }
    if code <= 0xC000_0091 {
        return "EXCEPTION_FLT_OVERFLOW".to_owned();
    }
    "EXCEPTION_FLT_STACK_CHECK".to_owned()
}

/// `sub_453B90`: appends register groups to the exception text according to
/// the three composite flag tests `0x10004`, `0x10002` and `0x10001`.  The
/// format literals are the strings at `0x5937E4`, `0x593814` and `0x593850`
/// in the retail string export.
pub fn sub_453b90_append_exception_dump(buf: &mut String, flags: u32, regs: &[u32; 51]) {
    use std::fmt::Write as _;
    if flags & 0x1_0004 != 0 {
        let _ = write!(
            buf,
            "CS={:08X}  DS={:08X}  ES={:08X}  FS={:08X}  GS={:08X}\n",
            regs[47], regs[38], regs[37], regs[36], regs[35]
        );
    }
    if flags & 0x1_0002 != 0 {
        let _ = write!(
            buf,
            "EDI={:08X}  ESI={:08X}  EAX={:08X}  EBX={:08X}  ECX={:08X}  EDX={:08X}\n",
            regs[39], regs[40], regs[44], regs[41], regs[43], regs[42]
        );
    }
    if flags & 0x1_0001 != 0 {
        let _ = write!(
            buf,
            "Eip={:08X}  Ebp={:08X}  Esp={:08X}  SS={:08X}\n",
            regs[46], regs[45], regs[49], regs[50]
        );
    }
}

// ---------------------------------------------------------------------------
// 0x0047BEB0 / 0x0046CEA0 / 0x0045CCF0
// ---------------------------------------------------------------------------

/// `sub_47BEB0`: when the object gate is true, maps the two u16 fields at
/// offsets 174 and 172 to the status codes 6, 7, 5, 7 or 0 in that order.
pub fn sub_47beb0_status(gate_nonzero: bool, field_172: u16, field_174: u16) -> i32 {
    if !gate_nonzero {
        return 0;
    }
    if field_174 == 4 {
        6
    } else if field_174 == 3 {
        7
    } else if field_172 == 4 {
        5
    } else if field_172 == 3 {
        7
    } else {
        0
    }
}

/// `sub_46CEA0`: packs the low 24 bits of the paint word and forces alpha to
/// `0xFF`.  pairfinal `dword_7C8B64 = 0xFFA0A0C8` packs to the same value.
pub fn sub_46cea0_pack_argb(rgb: u32) -> u32 {
    (rgb & 0x00FF_FFFF) | 0xFF00_0000
}

/// `sub_45CCF0`: for quarter-edge tags 1, 2, 4 and 8, subtracts the lower
/// index from the higher one and returns `(-dz, 0, dx)`; other tags return 0.
pub fn sub_45ccf0_edge_delta(edge: u32, points: &[[f32; 3]; 9]) -> [f32; 3] {
    let (hi, lo) = match edge {
        1 => (6usize, 5usize),
        2 => (7, 6),
        4 => (8, 7),
        8 => (5, 8),
        _ => return [0.0; 3],
    };
    let dx = points[hi][0] - points[lo][0];
    let dz = points[hi][2] - points[lo][2];
    [-dz, 0.0, dx]
}

// ---------------------------------------------------------------------------
// 0x00401710: speed margin floor
// ---------------------------------------------------------------------------

/// `sub_401710`: candidate = `speed - reference`, then store
/// `max(current_cap, candidate)` back as f32 and return `reference` unchanged.
/// The retail body calls `sub_41D600()` for its global side effect; that call
/// is not modelled, so this row is partial.
pub fn sub_401710_update_speed_cap(speed: f32, current_cap: f32, reference: f64) -> (f32, f64) {
    let candidate = (speed as f64 - reference) as f32;
    let updated = if (current_cap as f64) < candidate as f64 {
        candidate
    } else {
        current_cap
    };
    (updated, reference)
}

// ---------------------------------------------------------------------------
// 0x00419530: racer reset fields
// ---------------------------------------------------------------------------

/// Field snapshot written by `sub_419530`.  Names carry the retail byte
/// offsets; the fields not listed here are the four `memset` destinations with
/// compiler-dependent arguments and stay outside this model.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct RacerResetFields {
    pub f532: u32,
    pub f688: u32,
    pub f1448: u32,
    pub f1452: u32,
    pub f1456: u32,
    pub f1460: u32,
    pub f1464: u32,
    pub f1524: u32,
    pub f1644: u32,
    pub f1668: u32,
    pub f1764: u32,
    pub f1772: u32,
    pub f1892: u32,
    pub f2052: u32,
    pub f2056: u32,
    pub f2060: u32,
    pub f2064: u32,
    pub f2068: u32,
    pub f2072: u32,
    pub f2076: u32,
    pub f2080: u32,
    pub f2084: u32,
    pub f2088: u32,
    pub f2096: u32,
    pub f2100: u32,
    pub flags_504: u8,
}

/// `sub_419530`: clears the named scalar fields, stores `1.0f` bits
/// `0x3F800000` at offset 2076, applies the offset-504 flag rules and the two
/// race-mode globals (`0x7C4CFC`, `0x7C4CF8`) to offset 1524.
pub fn sub_419530_reset_fields(
    fields: &mut RacerResetFields,
    source_384: f32,
    flag_7c4cfc: bool,
    flag_7c4cf8: bool,
) -> u32 {
    let flags_504 = fields.flags_504;
    let old_f1764 = fields.f1764;
    *fields = RacerResetFields {
        f2076: 0x3F80_0000,
        f1764: old_f1764,
        flags_504,
        ..RacerResetFields::default()
    };
    if flags_504 & 0x10 != 0 {
        fields.f1448 |= 2;
    }
    if flags_504 & 0x20 != 0 && flags_504 & 4 == 0 {
        fields.f1448 |= 2;
    }
    if flags_504 & 4 != 0 {
        fields.flags_504 &= !2;
    }
    if flags_504 & 0x20 != 0 {
        fields.f1764 = source_384.to_bits();
    }
    if flag_7c4cfc {
        fields.f1524 = 1;
    }
    if flag_7c4cf8 {
        fields.f1524 = if fields.flags_504 & 4 != 0 { 2 } else { 1 };
    }
    fields.f1524
}

// ---------------------------------------------------------------------------
// 0x00417DC0: position stepping toward a target
// ---------------------------------------------------------------------------

/// State touched by `sub_417DC0`: position at +8/+12/+16, target at
/// +1920/+1924/+1928 and the flags word at +1918.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InterpStepState {
    pub pos: [f32; 3],
    pub target: [f32; 3],
    pub flags: u16,
    pub cleared_20_24_28: [u32; 3],
    pub cleared_2036: u32,
    pub motion_1107: u8,
    pub mode_1105: u8,
    pub scale_1296: u32,
    pub scale_1300: u32,
}

/// `sub_417DC0`: zeros the three +20..+28 fields and +2036, derives three
/// flag fields from `flags`, then moves each position axis toward the target
/// by at most `0.25` (`0x3E800000`); `0.25` is encoded by the signed compare
/// against `1048576000`.  Tail call `sub_5073F0(0.08f, a1+52)` is unmodelled.
pub fn sub_417dc0_step(state: &mut InterpStepState) {
    state.cleared_20_24_28 = [0; 3];
    state.cleared_2036 = 0;
    state.motion_1107 = ((state.flags >> 3) as u8) >> 4;
    state.mode_1105 = if state.flags & 0x10 != 0 { 0xFF } else { 0 };
    state.scale_1296 = if state.flags & 0x20 != 0 {
        0x4100_0000
    } else {
        0
    };
    state.scale_1300 = if state.flags & 0x40 != 0 {
        0x4100_0000
    } else {
        0
    };
    for axis in 0..3 {
        let delta = state.target[axis] - state.pos[axis];
        let step = if delta <= 0.0 {
            if delta <= -0.25 {
                -0.25
            } else {
                delta
            }
        } else if delta <= 0.25 {
            delta
        } else {
            0.25
        };
        state.pos[axis] += step;
    }
}

// ---------------------------------------------------------------------------
// Filename and path formatting (0x450190, 0x4756A0, 0x438590, 0x4385D0,
// 0x473990, 0x450120, 0x47C7E0, 0x47DBD0)
// ---------------------------------------------------------------------------

/// `sub_450190`: formats the four-digit `.DAM` filename; the retail body first
/// fills the directory with `sub_450120(0, buf)` and then rewrites the part
/// after the last backslash.  `prefix` models that directory prefix.
pub fn sub_450190_dam_name(prefix: &str, value: u32) -> String {
    format!("{prefix}{value:04}.DAM")
}

/// `sub_4756A0`: the literal path `%sCars\\%s\\car.FEC`.
pub fn sub_4756a0_car_fec_path(root: &str, car: &str) -> String {
    format!("{root}Cars\\{car}\\car.FEC")
}

/// `sub_438590`: the literal path `%s%s\\Tr%s`.
pub fn sub_438590_track_path(root: &str, track_dir: &str, suffix: &str) -> String {
    format!("{root}{track_dir}\\Tr{suffix}")
}

/// `sub_4385D0`: the literal path `%s%s\\%s`.
pub fn sub_4385d0_track_file_path(root: &str, track_dir: &str, file: &str) -> String {
    format!("{root}{track_dir}\\{file}")
}

/// `sub_473990`: returns `<root>Cars` for non-zero `a1`, else `<root>`.
pub fn sub_473990_cars_root(root: &str, with_cars: bool) -> String {
    if with_cars {
        format!("{root}Cars")
    } else {
        root.to_owned()
    }
}

/// The seven pointers at pairfinal `0x5B07BC` in index order.
pub const SUB_450120_TABLE: [&str; 7] = [
    "Players", "Car", "Unlocked", "Tiers", "Trophy", "TierDef", "CircDef",
];

/// `sub_450120`: indices 5 and 6 are the root-level `TierDef.CDB` and
/// `CircDef.CDB`; all other indices go through `DB\` with the same `.CDB`
/// extension (`0x5B06B4` = "CDB").
pub fn sub_450120_db_path(root: &str, index: usize) -> Option<String> {
    let name = *SUB_450120_TABLE.get(index)?;
    if index == 5 || index == 6 {
        Some(format!("{root}{name}.CDB"))
    } else {
        Some(format!("{root}DB\\{name}.CDB"))
    }
}

/// `sub_47C7E0`: `"%s: %d"` with `dword_7C3C48 + 1` as the number.  The
/// pairfinal value is 0, so the first formatted number is 1.
pub fn sub_47c7e0_display_name(name: &str, counter: i32) -> String {
    format!("{name}: {}", counter.wrapping_add(1))
}

/// `sub_47DBD0`: formats `a1` with `"%d"` before calling `sub_47DB80(a3, a4,
/// a5)`.  The decimal text is modelled; the tail callback is not.
pub fn sub_47dbd0_decimal_text(value: i32) -> String {
    value.to_string()
}

/// `sub_465380`: `sscanf(a1+24, "BT%d", &v3)` then stores `v3` at
/// `dword_68AB08` and `v3+1` at `dword_7C4CE0`; the function returns 18.
/// Only the deterministic text parse is modelled; `sub_492520()` is omitted.
pub const SUB_465380_RETURN_VALUE: i32 = 18;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BtSelection {
    pub index: i32,
    pub count: i32,
}

/// `sub_465380`: parses the `BT` + decimal prefix exactly like `%d` (optional
/// leading blanks and sign) and returns `(v3, v3+1)`.
pub fn sub_465380_parse_bt(text: &str) -> Option<BtSelection> {
    let rest = text.strip_prefix("BT")?;
    let rest = rest.trim_start_matches([' ', '\t', '\n', '\r', '\x0B', '\x0C']);
    let (negative, digits_src) = if let Some(r) = rest.strip_prefix('-') {
        (true, r)
    } else if let Some(r) = rest.strip_prefix('+') {
        (false, r)
    } else {
        (false, rest)
    };
    let digits_len = digits_src
        .bytes()
        .take_while(|b| b.is_ascii_digit())
        .count();
    if digits_len == 0 {
        return None;
    }
    let value = digits_src[..digits_len].parse::<i32>().ok()?;
    let index = if negative { -value } else { value };
    Some(BtSelection {
        index,
        count: index.wrapping_add(1),
    })
}

// ---------------------------------------------------------------------------
// Name validation (0x47FF50, 0x47FFE0)
// ---------------------------------------------------------------------------

/// `sub_47FF50`: a null name fails; names longer than 8 bytes fail; every
/// byte must pass the already-verified `sub_47FEF0` filter.
pub fn sub_47ff50_valid_short_name(name: Option<&str>) -> bool {
    let Some(name) = name else {
        return false;
    };
    let bytes = name.as_bytes();
    if bytes.len() > 8 {
        return false;
    }
    bytes.iter().all(|&b| sub_47fef0(b as u32))
}

fn sub_47fc70_local(value: u32) -> bool {
    (32..=255).contains(&value)
}

fn sub_47fd20_local(value: u32) -> bool {
    sub_47fc70_local(value)
        && (value == 32 || (65..=90).contains(&value) || (97..=122).contains(&value))
}

fn sub_47fe40_local(value: u32) -> bool {
    matches!(value, 32 | 35 | 40 | 41 | 42 | 44 | 45 | 46 | 48..=57)
}

/// `sub_47FFE0`: selects the character predicate by kind.  Kinds 1 and 2 use
/// `sub_47FCA0`/`sub_47FED0`, both of which wrap `sub_47FC70` (32..=255).
pub fn sub_47ffe0_validate(kind: u32, byte: u32) -> bool {
    match kind {
        0 => sub_47fef0(byte),
        1 | 2 => sub_47fc70_local(byte),
        3 => sub_47fd20_local(byte),
        4 => sub_47fe40_local(byte),
        5 => sub_47fc70_local(byte),
        _ => false,
    }
}

// ---------------------------------------------------------------------------
// Axis / device helpers (0x46E160, 0x46E0D0, 0x46E210, 0x46E2D0, 0x46E350,
// 0x46E3D0, 0x46E450)
// ---------------------------------------------------------------------------

/// `sub_46E160`: when the second argument is 1 the value is replaced by
/// `100 - value`; the retail body then calls `sub_46F430(v3)`.
pub fn sub_46e160_axis_value(value: i32, inverted: bool) -> i32 {
    if inverted {
        100 - value
    } else {
        value
    }
}

/// `sub_46E0D0`: stores the (already evaluated) axis value into one of the two
/// row arrays at index `34*a1 + 2*a2`; when `a3 != 0` the value is mirrored
/// as `100 - value` and stored in the second array.
pub fn sub_46e0d0_store(
    a1: usize,
    a2: usize,
    measured: i32,
    a3_nonzero: bool,
    first_table: &mut [i32],
    second_table: &mut [i32],
) -> i32 {
    let value = if a3_nonzero { 100 - measured } else { measured };
    let index = 34 * a1 + 2 * a2;
    if a3_nonzero {
        second_table[index] = value;
    } else {
        first_table[index] = value;
    }
    value
}

/// Result of the 0x46E2D0/350/450/3D0 family: slot 16 or 19 expands into 16
/// recursive calls; an existing slot scales to `17 * slot` and optionally
/// submits its vtable method 88 opcode (4, 8, 16 or 32).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AxisDeviceCommand {
    Fanout16,
    PassThrough(u32),
    Submit {
        slot: u32,
        opcode: u32,
        prepares: bool,
    },
}

fn axis_device_command(
    slot: u32,
    exists: bool,
    flag_8_set: bool,
    opcode: u32,
    prepares: bool,
) -> AxisDeviceCommand {
    if slot == 16 || slot == 19 {
        AxisDeviceCommand::Fanout16
    } else if slot < 0x10 && exists {
        let scaled = slot * 17;
        if flag_8_set {
            AxisDeviceCommand::Submit {
                slot,
                opcode,
                prepares,
            }
        } else {
            AxisDeviceCommand::PassThrough(scaled)
        }
    } else {
        AxisDeviceCommand::PassThrough(slot)
    }
}

/// `sub_46E2D0`: scales index by 17 and submits opcode 4 through vtable +88.
pub fn sub_46e2d0_device_command(slot: u32, exists: bool, flag_8_set: bool) -> AxisDeviceCommand {
    axis_device_command(slot, exists, flag_8_set, 4, false)
}

/// `sub_46E350`: same path with opcode 8.
pub fn sub_46e350_device_command(slot: u32, exists: bool, flag_8_set: bool) -> AxisDeviceCommand {
    axis_device_command(slot, exists, flag_8_set, 8, false)
}

/// `sub_46E3D0`: same path with opcode 16 and an extra `sub_46EA10()` call
/// before the vtable submission (modelled by `prepares = true`).
pub fn sub_46e3d0_device_command(slot: u32, exists: bool, flag_8_set: bool) -> AxisDeviceCommand {
    axis_device_command(slot, exists, flag_8_set, 16, true)
}

/// `sub_46E450`: same path with opcode 32.
pub fn sub_46e450_device_command(slot: u32, exists: bool, flag_8_set: bool) -> AxisDeviceCommand {
    axis_device_command(slot, exists, flag_8_set, 32, false)
}

/// Result of `sub_46E210`, which uses vtable +24 with method 9 and a five-dword
/// payload `[20, 16, 0, 0, a2 != 0]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AxisPanelCommand {
    Fanout16,
    PassThrough(u32),
    Submit {
        slot: u32,
        method: u32,
        payload: [u32; 5],
    },
}

/// `sub_46E210`: the panel variant of the 17x slot rule.
pub fn sub_46e210_panel_command(
    slot: u32,
    a2_nonzero: bool,
    exists: bool,
    flag_8_set: bool,
) -> AxisPanelCommand {
    if slot == 16 || slot == 19 {
        AxisPanelCommand::Fanout16
    } else if slot < 0x10 && exists {
        let scaled = slot * 17;
        if flag_8_set {
            AxisPanelCommand::Submit {
                slot,
                method: 24,
                payload: [20, 16, 0, 0, u32::from(a2_nonzero)],
            }
        } else {
            AxisPanelCommand::PassThrough(scaled)
        }
    } else {
        AxisPanelCommand::PassThrough(slot)
    }
}

// ---------------------------------------------------------------------------
// Tracker accumulator, lookup table, menu colors, pair scaling, speed limit
// ---------------------------------------------------------------------------

/// `sub_432780`: stores `total += a2` and returns `a2`; the leading call
/// `sub_548660(a3, a1)` is not modelled.
pub fn sub_432780_accumulate(_a1: i32, a2: i32, total: &mut i32) -> i32 {
    *total = total.wrapping_add(a2);
    a2
}

/// `sub_44FEE0`: for selector 1 and equal table globals, scans the first 60
/// rows (43 dwords each) for `key` at dword 0 and copies the following 0xA8
/// bytes (42 dwords) to the output; the globals in pairfinal are both 1.
pub fn sub_44fee0_lookup(
    selector: i32,
    key: i32,
    tables_equal: bool,
    rows: &[[i32; 43]],
) -> Option<[i32; 42]> {
    if selector != 1 || !tables_equal {
        return None;
    }
    for row in rows.iter().take(60) {
        if row[0] == key {
            let mut out = [0i32; 42];
            out.copy_from_slice(&row[1..43]);
            return Some(out);
        }
    }
    None
}

/// `sub_44FB80`: one of the four menu-color pairs, plus the row-window
/// behaviour.  pairfinal has `dword_676168 = 0` and `dword_676164 = 0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuColorOutcome {
    Handled,
    Ignored,
    Draw {
        first_color: u32,
        second_color: u32,
        raised_call: bool,
        advance: i32,
    },
}

/// `sub_44FB80`: rows below the cursor and rows at/after `cursor+9` produce
/// the two immediate returns; otherwise the kind switch selects the two color
/// literals and adds 13 to `dword_676164`.  Drawing calls are not modelled.
pub fn sub_44fb80_menu_colors(cursor: i32, row: i32, kind: u32, raised: bool) -> MenuColorOutcome {
    if row < cursor {
        return MenuColorOutcome::Handled;
    }
    if cursor.wrapping_add(9) <= row {
        return MenuColorOutcome::Ignored;
    }
    let (first_color, second_color) = match kind {
        1 | 2 => (0xFF73_C8FF, 0xFF00_FADA),
        3 => (0xFF90_8080, 0xFF90_8080),
        4 => (0xFFC0_0000, 0xFFC0_0000),
        _ => (0xFF73_C8FF, 0xFF3C_9BF0),
    };
    MenuColorOutcome::Draw {
        first_color,
        second_color,
        raised_call: raised,
        advance: 13,
    }
}

/// `sub_47F400`: scales two floats by the pairfinal `flt_595F92 = 100.0` into
/// two truncated integers at `[a4][18 + 2*a5]` / `[...+1]` and signals each
/// change through `sub_46E160` (the callback result is not modelled).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct ScaledPair {
    pub first: i32,
    pub second: i32,
}

/// Returns `(old_first, second_changed, first_changed)`.
pub fn sub_47f400_apply(pair: &mut ScaledPair, a2: f32, a3: f32) -> (i32, bool, bool) {
    let second_target = (a2 * 100.0_f32) as i32;
    let first_target = (100.0_f32 * a3) as i32;
    let mut second_changed = false;
    if pair.second != second_target {
        pair.second = second_target;
        second_changed = true;
    }
    let old_first = pair.first;
    if pair.first != first_target {
        pair.first = first_target;
        return (old_first, second_changed, true);
    }
    (old_first, second_changed, false)
}

/// `sub_43ED10`: copies the racer's +668 field (or the previous +4 value when
/// zero) to +8 and selects 10.0 when `dword_7C4CF8 != 0`, otherwise 8.0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct SpeedLimitState {
    pub field_4: u32,
    pub field_8: u32,
    pub field_668: u32,
    pub racer_present: bool,
    pub flag_7c4cf8: bool,
}

/// Returns `None` when the racer pointer global is zero, else the selected
/// 8.0/10.0 speed limit; the tail `sub_43ECA0` call is not modelled.
pub fn sub_43ed10_update_limit(state: &mut SpeedLimitState) -> Option<f32> {
    if !state.racer_present {
        return None;
    }
    state.field_8 = if state.field_668 != 0 {
        state.field_668
    } else {
        state.field_4
    };
    Some(if state.flag_7c4cf8 { 10.0 } else { 8.0 })
}

// ---------------------------------------------------------------------------
// 0x00446200 / 0x00446870: four-channel blend table
// ---------------------------------------------------------------------------

/// pairfinal arrays at `0x5B0508` and `0x5B0518` (four entries each).
pub const SUB_446_BLEND_A: [f32; 4] = [1.5, 0.3, 1.45, 1.45];
pub const SUB_446_BLEND_B: [f32; 4] = [0.25, 0.125, 0.175, -1.0];

/// State shared by the two blending initiators (their tick counters differ:
/// 0x6711A0 uses cap 64, 0x6711D4 uses cap 128).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlendState {
    pub tick: i32,
    pub channel: usize,
    pub weight_a: f32,
    pub weight_b: f32,
}

impl Default for BlendState {
    fn default() -> Self {
        Self {
            tick: 0,
            channel: 0,
            weight_a: 0.0,
            weight_b: 0.0,
        }
    }
}

fn blend_step(reset: bool, state: &mut BlendState, scale: f32, cap: i32) {
    if reset {
        state.tick = 0;
        state.channel = (state.channel + 1) % 4;
        return;
    }
    let t = ((state.tick as f32) * scale).clamp(0.0, 1.0);
    let channel = state.channel & 3;
    let next_a = SUB_446_BLEND_A[channel] * t + (1.0 - t) * state.weight_a;
    let next_b = SUB_446_BLEND_B[channel] * t + (1.0 - t) * state.weight_b;
    state.weight_a = next_a;
    state.weight_b = next_b;
    let next_tick = state.tick.wrapping_add(1);
    state.tick = next_tick.clamp(0, cap);
}

/// `sub_446200`: tick scale `flt_593055 = 0.015625` (1/64), cap 64.
pub fn sub_446200_step(reset: bool, state: &mut BlendState) {
    blend_step(reset, state, 0.015625, 64);
}

/// `sub_446870`: tick scale `flt_593059 = 0.03125` (1/32), cap 128.
pub fn sub_446870_step(reset: bool, state: &mut BlendState) {
    blend_step(reset, state, 0.03125, 128);
}

// ---------------------------------------------------------------------------
// 0x00451030..0x00451150: table-query selector wrappers (opcodes 0..6)
// ---------------------------------------------------------------------------

/// Shape of the `sub_450EC0` call made by the 0x451030..0x451150 wrappers:
/// the opcode, plus whether a secondary key pointer is passed in ebx.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QuerySelectorSpec {
    pub opcode: u32,
    pub secondary_key: bool,
}

/// `sub_451030`: `sub_450EC0(0, a1, a2, nullptr, a3)`.
pub const fn sub_451030_query_spec() -> QuerySelectorSpec {
    QuerySelectorSpec {
        opcode: 0,
        secondary_key: false,
    }
}

/// `sub_451060`: `sub_450EC0(3, a1, a4, a2, a3)`.
pub const fn sub_451060_query_spec() -> QuerySelectorSpec {
    QuerySelectorSpec {
        opcode: 3,
        secondary_key: true,
    }
}

/// `sub_451090`: `sub_450EC0(4, a1, a4, a2, a3)`.
pub const fn sub_451090_query_spec() -> QuerySelectorSpec {
    QuerySelectorSpec {
        opcode: 4,
        secondary_key: true,
    }
}

/// `sub_4510C0`: `sub_450EC0(2, a1, a4, a2, a3)`.
pub const fn sub_4510c0_query_spec() -> QuerySelectorSpec {
    QuerySelectorSpec {
        opcode: 2,
        secondary_key: true,
    }
}

/// `sub_4510F0`: `sub_450EC0(1, a1, a4, a2, a3)`.
pub const fn sub_4510f0_query_spec() -> QuerySelectorSpec {
    QuerySelectorSpec {
        opcode: 1,
        secondary_key: true,
    }
}

/// `sub_451120`: `sub_450EC0(5, a1, a2, nullptr, a3)`.
pub const fn sub_451120_query_spec() -> QuerySelectorSpec {
    QuerySelectorSpec {
        opcode: 5,
        secondary_key: false,
    }
}

/// `sub_451150`: `sub_450EC0(6, a1, a2, nullptr, a3)`.
pub const fn sub_451150_query_spec() -> QuerySelectorSpec {
    QuerySelectorSpec {
        opcode: 6,
        secondary_key: false,
    }
}

// ---------------------------------------------------------------------------
// 0x004512A0..0x00451360: object-query opcode wrappers
// ---------------------------------------------------------------------------

/// `sub_4512A0`: `sub_450D70(0, a1, a2)`.
pub const fn sub_4512a0_object_opcode() -> u32 {
    0
}

/// `sub_4512C0`: `sub_450D70(3, a1, a2)`.
pub const fn sub_4512c0_object_opcode() -> u32 {
    3
}

/// `sub_4512E0`: `sub_450D70(4, a1, a2)`.
pub const fn sub_4512e0_object_opcode() -> u32 {
    4
}

/// `sub_451300`: `sub_450D70(2, a1, a2)`.
pub const fn sub_451300_object_opcode() -> u32 {
    2
}

/// `sub_451320`: `sub_450D70(1, a1, a2)`.
pub const fn sub_451320_object_opcode() -> u32 {
    1
}

/// `sub_451340`: `sub_450D70(5, a1, a2)`.
pub const fn sub_451340_object_opcode() -> u32 {
    5
}

/// `sub_451360`: `sub_450D70(6, a1, a2)`.
pub const fn sub_451360_object_opcode() -> u32 {
    6
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() <= 1e-6_f32.max(b.abs() * 1e-5)
    }

    #[test]
    fn batch173_track_radius_thresholds_match_every_switch_arm() {
        // Track 0 is the value in pairfinal (dword_7C4CE4 = 0).
        assert_eq!(sub_41d600_track_value(0, 126), 22.222401);
        assert_eq!(sub_41d600_track_value(0, 127), 13.889);
        assert_eq!(sub_41d600_track_value(0, 675), 13.889);
        assert_eq!(sub_41d600_track_value(0, 676), 22.222401);
        // Case 1.
        assert_eq!(sub_41d600_track_value(1, 26), 13.889);
        assert_eq!(sub_41d600_track_value(1, 27), 27.778);
        assert_eq!(sub_41d600_track_value(1, 326), 27.778);
        assert_eq!(sub_41d600_track_value(1, 327), 13.889);
        assert_eq!(sub_41d600_track_value(1, 393), 13.889);
        assert_eq!(sub_41d600_track_value(1, 394), 27.778);
        assert_eq!(sub_41d600_track_value(1, 627), 27.778);
        assert_eq!(sub_41d600_track_value(1, 628), 13.889);
        // Constant cases 2, 3, 5..9 and 12.
        assert_eq!(sub_41d600_track_value(2, 0), 13.889);
        assert_eq!(sub_41d600_track_value(3, 0), 22.222401);
        assert_eq!(sub_41d600_track_value(5, 0), 22.222401);
        assert_eq!(sub_41d600_track_value(6, 0), 18.0557);
        for track in 7..=9 {
            assert_eq!(sub_41d600_track_value(track, 0), 111.7575);
        }
        assert_eq!(sub_41d600_track_value(12, 0), 22.3515);
        // Case 4.
        assert_eq!(sub_41d600_track_value(4, 8), 22.222401);
        assert_eq!(sub_41d600_track_value(4, 9), 13.889);
        assert_eq!(sub_41d600_track_value(4, 236), 13.889);
        assert_eq!(sub_41d600_track_value(4, 237), 22.222401);
        // Case 10.
        assert_eq!(sub_41d600_track_value(10, 488), 22.3515);
        assert_eq!(sub_41d600_track_value(10, 489), 13.4109);
        assert_eq!(sub_41d600_track_value(10, 630), 13.4109);
        assert_eq!(sub_41d600_track_value(10, 631), 22.3515);
        // Case 11.
        assert_eq!(sub_41d600_track_value(11, 170), 24.586651);
        assert_eq!(sub_41d600_track_value(11, 171), 29.05695);
        assert_eq!(sub_41d600_track_value(11, 790), 29.05695);
        assert_eq!(sub_41d600_track_value(11, 791), 31.292101);
        assert_eq!(sub_41d600_track_value(11, 1000), 31.292101);
        assert_eq!(sub_41d600_track_value(11, 1001), 24.586651);
        // Case 13.
        assert_eq!(sub_41d600_track_value(13, 1320), 22.222401);
        assert_eq!(sub_41d600_track_value(13, 1321), 13.889);
        assert_eq!(sub_41d600_track_value(13, 1390), 13.889);
        assert_eq!(sub_41d600_track_value(13, 1391), 22.222401);
        // Case 14.
        assert_eq!(sub_41d600_track_value(14, 295), 22.3515);
        assert_eq!(sub_41d600_track_value(14, 296), 8.9406004);
        assert_eq!(sub_41d600_track_value(14, 339), 8.9406004);
        assert_eq!(sub_41d600_track_value(14, 340), 22.3515);
        // Cases 15, 16, 17, 18 and default.
        assert_eq!(sub_41d600_track_value(15, 0), 22.3515);
        assert_eq!(sub_41d600_track_value(16, 0), 22.3515);
        assert_eq!(sub_41d600_track_value(17, 1549), 22.222401);
        assert_eq!(sub_41d600_track_value(17, 1550), 13.889);
        assert_eq!(sub_41d600_track_value(17, 1630), 13.889);
        assert_eq!(sub_41d600_track_value(17, 1631), 22.222401);
        assert_eq!(sub_41d600_track_value(18, 400), 20.11635);
        assert_eq!(sub_41d600_track_value(18, 401), 15.64605);
        assert_eq!(sub_41d600_track_value(18, 1000), 15.64605);
        assert_eq!(sub_41d600_track_value(18, 1001), 20.11635);
        assert_eq!(sub_41d600_track_value(19, 0), 20.11635);
        assert_eq!(sub_41d600_track_value(0xFFFF, 500), 20.11635);
    }

    #[test]
    fn batch173_lerp_channels_match_pairfinal_limits_and_clamp() {
        type Channel = fn(f32) -> f32;
        let channels: [(Channel, u32, u32, f32, f32); 7] = [
            (sub_442f80_channel, 0x0000_0000, 0x4000_0000, 0.0, 2.0),
            (sub_443010_channel, 0xBE4C_CCCD, 0x3E4C_CCCD, -0.2, 0.2),
            (sub_4430a0_channel, 0x3F4C_CCCD, 0x3F99_999A, 0.8, 1.2),
            (sub_443130_channel, 0x3F59_999A, 0x3F93_3333, 0.85, 1.15),
            (sub_4431c0_channel, 0x3F00_0000, 0x3FC0_0000, 0.5, 1.5),
            (sub_443250_channel, 0x0000_0000, 0x4000_0000, 0.0, 2.0),
            (sub_4432e0_channel, 0x0000_0000, 0x4000_0000, 0.0, 2.0),
        ];
        let midpoints = [1.0_f32, 0.0, 1.0, 1.0, 1.0, 1.0, 1.0];
        for (index, (f, low_bits, high_bits, low, high)) in channels.iter().enumerate() {
            assert_eq!(f(-2.0).to_bits(), *low_bits, "low clamp channel {index}");
            assert_eq!(f(3.0).to_bits(), *high_bits, "high clamp channel {index}");
            assert!(close(f(0.0), *low), "t=0 channel {index}");
            assert!(close(f(1.0), *high), "t=1 channel {index}");
            assert!(
                close(f(0.5), midpoints[index]),
                "midpoint channel {index}: {} vs {}",
                f(0.5),
                midpoints[index]
            );
            // The branch first picks candidate vs low, then clamps to high.
            let t = 0.25_f32;
            let expected = lerp_clamped(*low, *high, t);
            assert_eq!(f(t).to_bits(), expected.to_bits());
        }
        assert!(close(sub_442f80_channel(0.25), 0.5));
        assert!(close(sub_443010_channel(0.25), -0.1));
    }

    #[test]
    fn batch173_exception_names_match_all_decompiled_branches() {
        let cases = [
            (0x8000_0002, "EXCEPTION_DATATYPE_MISALIGNMENT"),
            (0x8000_0003, "EXCEPTION_BREAKPOINT"),
            (0x8000_0004, "EXCEPTION_SINGLE_STEP"),
            (0xC000_0006, "EXCEPTION_IN_PAGE_ERROR"),
            (0xC000_001D, "EXCEPTION_ILLEGAL_INSTRUCTION"),
            (0xC000_0025, "EXCEPTION_NONCONTINUABLE_EXCEPTION"),
            (0xC000_0026, "EXCEPTION_INVALID_DISPOSITION"),
            (0xC000_008C, "EXCEPTION_ARRAY_BOUNDS_EXCEEDED"),
            (0xC000_008D, "EXCEPTION_FLT_DENORMAL_OPERAND"),
            (0xC000_008E, "EXCEPTION_FLT_DIVIDE_BY_ZERO"),
            (0xC000_008F, "EXCEPTION_FLT_INEXACT_RESULT"),
            (0xC000_0090, "EXCEPTION_FLT_INVALID_OPERATION"),
            (0xC000_0091, "EXCEPTION_FLT_OVERFLOW"),
            (0xC000_0092, "EXCEPTION_FLT_STACK_CHECK"),
            (0xC000_0093, "EXCEPTION_FLT_UNDERFLOW"),
            (0xC000_0094, "EXCEPTION_INT_DIVIDE_BY_ZERO"),
            (0xC000_0095, "EXCEPTION_INT_OVERFLOW"),
            (0xC000_0096, "EXCEPTION_PRIV_INSTRUCTION"),
            (0xC000_00FD, "EXCEPTION_STACK_OVERFLOW"),
        ];
        for (code, name) in cases {
            assert_eq!(sub_453a10_exception_name(code), name, "code {code:#010X}");
        }
        assert_eq!(
            sub_453a10_exception_name(0),
            "Unknown exception code 00000000"
        );
        assert_eq!(
            sub_453a10_exception_name(0xC000_001E),
            "Unknown exception code C000001E"
        );
        assert_eq!(
            sub_453a10_exception_name(0x8000_0005),
            "Unknown exception code 80000005"
        );
        assert_eq!(
            sub_453a10_exception_name(0xC000_0097),
            "Unknown exception code C0000097"
        );
    }

    #[test]
    fn batch173_exception_dump_appends_groups_for_flag_bits() {
        let mut regs = [0u32; 51];
        for (i, reg) in regs.iter_mut().enumerate() {
            *reg = 0xA500_0000 + i as u32;
        }
        let cs_group = "CS=A500002F  DS=A5000026  ES=A5000025  FS=A5000024  GS=A5000023\n";
        let gp_group =
            "EDI=A5000027  ESI=A5000028  EAX=A500002C  EBX=A5000029  ECX=A500002B  EDX=A500002A\n";
        let eip_group = "Eip=A500002E  Ebp=A500002D  Esp=A5000031  SS=A5000032\n";

        let mut buf = String::from("LOG\n");
        sub_453b90_append_exception_dump(&mut buf, 0, &regs);
        assert_eq!(buf, "LOG\n");
        sub_453b90_append_exception_dump(&mut buf, 0x4, &regs);
        assert_eq!(buf, format!("LOG\n{cs_group}"));
        sub_453b90_append_exception_dump(&mut buf, 0x2, &regs);
        assert_eq!(buf, format!("LOG\n{cs_group}{gp_group}"));
        sub_453b90_append_exception_dump(&mut buf, 0x1, &regs);
        assert_eq!(buf, format!("LOG\n{cs_group}{gp_group}{eip_group}"));

        let mut buf = String::new();
        sub_453b90_append_exception_dump(&mut buf, 0x1_0000, &regs);
        assert_eq!(buf, format!("{cs_group}{gp_group}{eip_group}"));
        assert!(buf.find(cs_group).unwrap() < buf.find(gp_group).unwrap());
        assert!(buf.find(gp_group).unwrap() < buf.find(eip_group).unwrap());
    }

    #[test]
    fn batch173_status_table_precedence_matches_sub_47beb0() {
        // Gate false always returns 0, even with matching fields.
        assert_eq!(sub_47beb0_status(false, 4, 4), 0);
        // Field 174 is checked before field 172.
        assert_eq!(sub_47beb0_status(true, 4, 4), 6);
        assert_eq!(sub_47beb0_status(true, 4, 3), 7);
        assert_eq!(sub_47beb0_status(true, 4, 0), 5);
        assert_eq!(sub_47beb0_status(true, 3, 0), 7);
        assert_eq!(sub_47beb0_status(true, 0, 4), 6);
        assert_eq!(sub_47beb0_status(true, 0, 3), 7);
        assert_eq!(sub_47beb0_status(true, 2, 2), 0);
        assert_eq!(sub_47beb0_status(true, 4, 5), 5);
    }

    #[test]
    fn batch173_argb_pack_keeps_low_24_bits_and_forces_alpha() {
        // pairfinal dword_7C8B64 is 0xFFA0A0C8.
        assert_eq!(sub_46cea0_pack_argb(0xFFA0_A0C8), 0xFFA0_A0C8);
        assert_eq!(sub_46cea0_pack_argb(0x0012_3456), 0xFF12_3456);
        assert_eq!(sub_46cea0_pack_argb(0x1234_5678), 0xFF34_5678);
        assert_eq!(sub_46cea0_pack_argb(0), 0xFF00_0000);
    }

    #[test]
    fn batch173_edge_deltas_match_sub_45ccf0_cases() {
        let mut points = [[0.0_f32; 3]; 9];
        for (i, point) in points.iter_mut().enumerate() {
            *point = [i as f32, -(i as f32), 2.0 * i as f32];
        }
        assert_eq!(sub_45ccf0_edge_delta(1, &points), [-2.0, 0.0, 1.0]);
        assert_eq!(sub_45ccf0_edge_delta(2, &points), [-2.0, 0.0, 1.0]);
        assert_eq!(sub_45ccf0_edge_delta(4, &points), [-2.0, 0.0, 1.0]);
        assert_eq!(sub_45ccf0_edge_delta(8, &points), [6.0, 0.0, -3.0]);
        assert_eq!(sub_45ccf0_edge_delta(0, &points), [0.0; 3]);
        assert_eq!(sub_45ccf0_edge_delta(3, &points), [0.0; 3]);
        assert_eq!(sub_45ccf0_edge_delta(16, &points), [0.0; 3]);

        points[5] = [10.0, 1.0, 20.0];
        points[6] = [14.0, 2.0, 23.0];
        points[7] = [18.0, 3.0, 31.0];
        points[8] = [9.0, 4.0, 2.0];
        assert_eq!(sub_45ccf0_edge_delta(1, &points), [-3.0, 0.0, 4.0]);
        assert_eq!(sub_45ccf0_edge_delta(2, &points), [-8.0, 0.0, 4.0]);
        assert_eq!(sub_45ccf0_edge_delta(4, &points), [29.0, 0.0, -9.0]);
        assert_eq!(sub_45ccf0_edge_delta(8, &points), [-18.0, 0.0, 1.0]);
    }

    #[test]
    fn batch173_speed_margin_keeps_larger_candidate() {
        let (cap, returned) = sub_401710_update_speed_cap(100.0, 5.0, 20.0);
        assert_eq!(cap, 80.0);
        assert_eq!(returned, 20.0);
        let (cap, _) = sub_401710_update_speed_cap(100.0, 90.0, 20.0);
        assert_eq!(cap, 90.0);
        let (cap, _) = sub_401710_update_speed_cap(100.0, 80.0, 20.0);
        assert_eq!(cap, 80.0);
        let (cap, _) = sub_401710_update_speed_cap(100.5, 1.0, 20.0);
        assert_eq!(cap, 80.5);
        let (cap, _) = sub_401710_update_speed_cap(10.0, 5.0, 20.0);
        assert_eq!(cap, 5.0);
    }

    #[test]
    fn batch173_reset_fields_clear_constants_and_apply_flags() {
        let mut fields = RacerResetFields {
            f532: 0xDEAD_BEEF,
            f2052: 0xDEAD_BEEF,
            f2084: 0xDEAD_BEEF,
            f2076: 0,
            flags_504: 0x30,
            ..RacerResetFields::default()
        };
        let result = sub_419530_reset_fields(&mut fields, 3.5, false, false);
        assert_eq!(result, 0);
        assert_eq!(fields.f2076, 0x3F80_0000);
        assert_eq!(fields.f1448, 2);
        assert_eq!(fields.flags_504, 0x30);
        assert_eq!(fields.f1764, 3.5_f32.to_bits());
        for value in [
            fields.f532,
            fields.f688,
            fields.f1452,
            fields.f1456,
            fields.f1460,
            fields.f1464,
            fields.f1524,
            fields.f1644,
            fields.f1668,
            fields.f1772,
            fields.f1892,
            fields.f2052,
            fields.f2056,
            fields.f2060,
            fields.f2064,
            fields.f2068,
            fields.f2072,
            fields.f2080,
            fields.f2084,
            fields.f2088,
            fields.f2096,
            fields.f2100,
        ] {
            assert_eq!(value, 0);
        }

        let mut fields = RacerResetFields {
            flags_504: 0x26,
            ..RacerResetFields::default()
        };
        assert_eq!(sub_419530_reset_fields(&mut fields, 2.0, false, false), 0);
        assert_eq!(fields.f1448, 0);
        assert_eq!(fields.flags_504, 0x24);
        assert_eq!(fields.f1764, 2.0_f32.to_bits());

        let mut fields = RacerResetFields {
            flags_504: 0x04,
            ..RacerResetFields::default()
        };
        assert_eq!(sub_419530_reset_fields(&mut fields, 0.0, false, true), 2);
        assert_eq!(fields.f1524, 2);
        assert_eq!(fields.f1448, 0);
        assert_eq!(fields.flags_504, 0x04);

        let mut fields = RacerResetFields {
            f1764: 0x1234_5678,
            flags_504: 0x10,
            ..RacerResetFields::default()
        };
        assert_eq!(sub_419530_reset_fields(&mut fields, 0.0, true, false), 1);
        assert_eq!(fields.f1448, 2);
        assert_eq!(fields.f1524, 1);
        assert_eq!(fields.f1764, 0x1234_5678);

        let mut fields = RacerResetFields::default();
        assert_eq!(sub_419530_reset_fields(&mut fields, 0.0, false, true), 1);
        assert_eq!(fields.f1524, 1);
        assert_eq!(fields.f1448, 0);
    }

    #[test]
    fn batch173_position_stepping_clamps_each_axis_to_quarter() {
        let mut state = InterpStepState {
            pos: [0.0, 0.0, 0.0],
            target: [0.5, -0.5, 0.1],
            flags: 0x20,
            cleared_20_24_28: [9; 3],
            cleared_2036: 9,
            motion_1107: 9,
            mode_1105: 9,
            scale_1296: 9,
            scale_1300: 9,
        };
        sub_417dc0_step(&mut state);
        assert_eq!(state.pos, [0.25, -0.25, 0.1]);
        assert_eq!(state.cleared_20_24_28, [0; 3]);
        assert_eq!(state.cleared_2036, 0);
        assert_eq!(state.motion_1107, 0);
        assert_eq!(state.mode_1105, 0);
        assert_eq!(state.scale_1296, 0x4100_0000);
        assert_eq!(state.scale_1300, 0);

        let mut state = InterpStepState {
            pos: [0.0, 0.0, 0.0],
            target: [0.25, -0.25, 0.0],
            flags: 0x7D0,
            cleared_20_24_28: [0; 3],
            cleared_2036: 0,
            motion_1107: 0,
            mode_1105: 0,
            scale_1296: 0,
            scale_1300: 0,
        };
        sub_417dc0_step(&mut state);
        assert_eq!(state.pos, [0.25, -0.25, 0.0]);
        assert_eq!(state.motion_1107, 15);
        assert_eq!(state.mode_1105, 0xFF);
        assert_eq!(state.scale_1296, 0);
        assert_eq!(state.scale_1300, 0x4100_0000);

        let mut state = InterpStepState {
            pos: [1.0, 2.0, 3.0],
            target: [0.9, 2.1, 3.0],
            flags: 0x80,
            cleared_20_24_28: [0; 3],
            cleared_2036: 0,
            motion_1107: 0,
            mode_1105: 0,
            scale_1296: 0,
            scale_1300: 0,
        };
        sub_417dc0_step(&mut state);
        assert!(close(state.pos[0], 0.9));
        assert!(close(state.pos[1], 2.1));
        assert_eq!(state.pos[2], 3.0);
        assert_eq!(state.motion_1107, 1);
    }

    #[test]
    fn batch173_filename_formatters_pin_decompiled_literals() {
        assert_eq!(sub_450190_dam_name("DB\\", 42), "DB\\0042.DAM");
        assert_eq!(sub_450190_dam_name("DB\\", 7), "DB\\0007.DAM");
        assert_eq!(sub_450190_dam_name("DB\\", 12345), "DB\\12345.DAM");
        assert_eq!(
            sub_4756a0_car_fec_path("D:\\NFS4\\", "skyline"),
            "D:\\NFS4\\Cars\\skyline\\car.FEC"
        );
        assert_eq!(
            sub_438590_track_path("D:\\NFS4\\", "Tracks\\", "UK"),
            "D:\\NFS4\\Tracks\\\\TrUK"
        );
        assert_eq!(
            sub_4385d0_track_file_path("D:\\NFS4\\", "Tracks\\UK\\", "TR.FRD"),
            "D:\\NFS4\\Tracks\\UK\\\\TR.FRD"
        );
        assert_eq!(sub_473990_cars_root("D:\\NFS4\\", true), "D:\\NFS4\\Cars");
        assert_eq!(sub_473990_cars_root("D:\\NFS4\\", false), "D:\\NFS4\\");
        assert_eq!(sub_47c7e0_display_name("Mas", 0), "Mas: 1");
        assert_eq!(sub_47c7e0_display_name("", 41), ": 42");
        assert_eq!(sub_47dbd0_decimal_text(0), "0");
        assert_eq!(sub_47dbd0_decimal_text(-7), "-7");
        assert_eq!(sub_47dbd0_decimal_text(12345), "12345");
    }

    #[test]
    fn batch173_db_path_uses_table_names_and_ext() {
        let expected = [
            "G:\\DB\\Players.CDB",
            "G:\\DB\\Car.CDB",
            "G:\\DB\\Unlocked.CDB",
            "G:\\DB\\Tiers.CDB",
            "G:\\DB\\Trophy.CDB",
            "G:\\TierDef.CDB",
            "G:\\CircDef.CDB",
        ];
        for (index, expect) in expected.iter().enumerate() {
            assert_eq!(
                sub_450120_db_path("G:\\", index).as_deref(),
                Some(*expect),
                "index {index}"
            );
        }
        assert_eq!(sub_450120_db_path("G:\\", 7), None);
    }

    #[test]
    fn batch173_display_names_short_names_and_char_dispatch() {
        assert!(!sub_47ff50_valid_short_name(None));
        assert!(sub_47ff50_valid_short_name(Some("")));
        assert!(sub_47ff50_valid_short_name(Some("12345678")));
        assert!(!sub_47ff50_valid_short_name(Some("123456789")));
        assert!(sub_47ff50_valid_short_name(Some("A_Z-123")));
        for bad in [
            "a*b", "abc/def", "abc:def", "abc|def", "a\\b", "a<b", "a>b", "a?b",
        ] {
            assert!(!sub_47ff50_valid_short_name(Some(bad)), "{bad:?}");
        }

        // Kind 0 delegates to the already-verified sub_47FEF0 filter.
        assert!(sub_47ffe0_validate(0, b'A' as u32));
        assert!(!sub_47ffe0_validate(0, b'*' as u32));
        for kind in [1, 2, 5] {
            assert!(!sub_47ffe0_validate(kind, 31));
            assert!(sub_47ffe0_validate(kind, 32));
            assert!(sub_47ffe0_validate(kind, 0xFF));
        }
        assert!(sub_47ffe0_validate(3, b' ' as u32));
        assert!(sub_47ffe0_validate(3, b'A' as u32));
        assert!(sub_47ffe0_validate(3, b'z' as u32));
        assert!(!sub_47ffe0_validate(3, b'[' as u32));
        assert!(!sub_47ffe0_validate(3, b'0' as u32));
        for good in [' ', '#', '(', ')', '*', ',', '-', '.', '0', '7', '9'] {
            assert!(sub_47ffe0_validate(4, good as u32), "{good:?}");
        }
        for bad in [';', ':', '/', 'a', 'A', '!'] {
            assert!(!sub_47ffe0_validate(4, bad as u32), "{bad:?}");
        }
        assert!(!sub_47ffe0_validate(6, b'A' as u32));
        assert!(!sub_47ffe0_validate(99, b'A' as u32));
    }

    #[test]
    fn batch173_bt_parse_and_axis_store_and_device_commands() {
        assert_eq!(SUB_465380_RETURN_VALUE, 18);
        assert_eq!(
            sub_465380_parse_bt("BT3"),
            Some(BtSelection { index: 3, count: 4 })
        );
        assert_eq!(
            sub_465380_parse_bt("BT0"),
            Some(BtSelection { index: 0, count: 1 })
        );
        assert_eq!(
            sub_465380_parse_bt("BT17 rest"),
            Some(BtSelection {
                index: 17,
                count: 18
            })
        );
        assert_eq!(
            sub_465380_parse_bt("BT -2"),
            Some(BtSelection {
                index: -2,
                count: -1
            })
        );
        assert_eq!(
            sub_465380_parse_bt("BT+9"),
            Some(BtSelection {
                index: 9,
                count: 10
            })
        );
        for bad in ["", "BT", "BTx", "bt3", " BT3", "B3"] {
            assert_eq!(sub_465380_parse_bt(bad), None, "{bad:?}");
        }

        assert_eq!(sub_46e160_axis_value(0, true), 100);
        assert_eq!(sub_46e160_axis_value(25, true), 75);
        assert_eq!(sub_46e160_axis_value(100, true), 0);
        assert_eq!(sub_46e160_axis_value(42, false), 42);

        let mut first = vec![0i32; 34 * 4];
        let mut second = vec![0i32; 34 * 4];
        assert_eq!(
            sub_46e0d0_store(1, 2, 25, false, &mut first, &mut second),
            25
        );
        assert_eq!(first[38], 25);
        assert_eq!(second[38], 0);
        assert_eq!(
            sub_46e0d0_store(1, 2, 25, true, &mut first, &mut second),
            75
        );
        assert_eq!(second[38], 75);
        assert_eq!(first[38], 25);
        assert_eq!(
            sub_46e0d0_store(3, 5, 100, true, &mut first, &mut second),
            0
        );
        assert_eq!(second[34 * 3 + 2 * 5], 0);

        // 0x46E2D0/350/3D0/450 all multiply slot by 17 and submit 4/8/16/32.
        assert_eq!(
            sub_46e2d0_device_command(3, true, true),
            AxisDeviceCommand::Submit {
                slot: 3,
                opcode: 4,
                prepares: false
            }
        );
        assert_eq!(
            sub_46e350_device_command(3, true, true),
            AxisDeviceCommand::Submit {
                slot: 3,
                opcode: 8,
                prepares: false
            }
        );
        assert_eq!(
            sub_46e3d0_device_command(3, true, true),
            AxisDeviceCommand::Submit {
                slot: 3,
                opcode: 16,
                prepares: true
            }
        );
        assert_eq!(
            sub_46e450_device_command(3, true, true),
            AxisDeviceCommand::Submit {
                slot: 3,
                opcode: 32,
                prepares: false
            }
        );
        for f in [
            sub_46e2d0_device_command as fn(u32, bool, bool) -> AxisDeviceCommand,
            sub_46e350_device_command,
            sub_46e3d0_device_command,
            sub_46e450_device_command,
        ] {
            assert_eq!(f(3, true, false), AxisDeviceCommand::PassThrough(51));
            assert_eq!(f(3, false, true), AxisDeviceCommand::PassThrough(3));
            assert_eq!(f(16, true, true), AxisDeviceCommand::Fanout16);
            assert_eq!(f(19, false, false), AxisDeviceCommand::Fanout16);
            assert_eq!(f(20, true, true), AxisDeviceCommand::PassThrough(20));
        }

        assert_eq!(
            sub_46e210_panel_command(5, true, true, true),
            AxisPanelCommand::Submit {
                slot: 5,
                method: 24,
                payload: [20, 16, 0, 0, 1]
            }
        );
        assert_eq!(
            sub_46e210_panel_command(5, false, true, false),
            AxisPanelCommand::PassThrough(85)
        );
        assert_eq!(
            sub_46e210_panel_command(16, true, true, true),
            AxisPanelCommand::Fanout16
        );
        assert_eq!(
            sub_46e210_panel_command(20, true, true, true),
            AxisPanelCommand::PassThrough(20)
        );
        assert_eq!(
            sub_46e210_panel_command(4, false, false, true),
            AxisPanelCommand::PassThrough(4)
        );
    }

    #[test]
    fn batch173_accumulator_lookup_menu_colors_and_limit() {
        let mut total = 0i32;
        assert_eq!(sub_432780_accumulate(7, 7, &mut total), 7);
        assert_eq!(total, 7);
        assert_eq!(sub_432780_accumulate(7, -3, &mut total), -3);
        assert_eq!(total, 4);

        assert_eq!(std::mem::size_of::<[i32; 42]>(), 0xA8);
        let mut rows = vec![[0i32; 43]; 61];
        for (i, row) in rows.iter_mut().enumerate() {
            row[0] = i as i32;
            for j in 1..43 {
                row[j] = (i * 100 + j) as i32;
            }
        }
        // pairfinal has dword_7C4B80 == dword_67BE74 == 1.
        let found = sub_44fee0_lookup(1, 59, true, &rows).expect("row 59");
        assert_eq!(found[0], 5901);
        assert_eq!(found[41], 5942);
        assert_eq!(sub_44fee0_lookup(1, 60, true, &rows), None);
        assert_eq!(sub_44fee0_lookup(0, 59, true, &rows), None);
        assert_eq!(sub_44fee0_lookup(1, 59, false, &rows), None);

        // pairfinal dword_676168 = 0, so rows 0..8 are inside the window.
        assert_eq!(
            sub_44fb80_menu_colors(0, -1, 1, false),
            MenuColorOutcome::Handled
        );
        assert_eq!(
            sub_44fb80_menu_colors(0, 9, 1, false),
            MenuColorOutcome::Ignored
        );
        assert_eq!(
            sub_44fb80_menu_colors(0, 0, 1, false),
            MenuColorOutcome::Draw {
                first_color: 0xFF73_C8FF,
                second_color: 0xFF00_FADA,
                raised_call: false,
                advance: 13
            }
        );
        assert_eq!(
            sub_44fb80_menu_colors(5, 13, 2, true),
            MenuColorOutcome::Draw {
                first_color: 0xFF73_C8FF,
                second_color: 0xFF00_FADA,
                raised_call: true,
                advance: 13
            }
        );
        assert_eq!(
            sub_44fb80_menu_colors(5, 14, 1, false),
            MenuColorOutcome::Ignored
        );
        assert_eq!(
            sub_44fb80_menu_colors(0, 3, 3, false),
            MenuColorOutcome::Draw {
                first_color: 0xFF90_8080,
                second_color: 0xFF90_8080,
                raised_call: false,
                advance: 13
            }
        );
        assert_eq!(
            sub_44fb80_menu_colors(0, 3, 4, false),
            MenuColorOutcome::Draw {
                first_color: 0xFFC0_0000,
                second_color: 0xFFC0_0000,
                raised_call: false,
                advance: 13
            }
        );
        assert_eq!(
            sub_44fb80_menu_colors(0, 3, 0, false),
            MenuColorOutcome::Draw {
                first_color: 0xFF73_C8FF,
                second_color: 0xFF3C_9BF0,
                raised_call: false,
                advance: 13
            }
        );

        let mut state = SpeedLimitState {
            field_4: 0x1111,
            field_8: 0x2222,
            field_668: 0,
            racer_present: false,
            flag_7c4cf8: true,
        };
        assert_eq!(sub_43ed10_update_limit(&mut state), None);
        assert_eq!(state.field_8, 0x2222);
        state.racer_present = true;
        assert_eq!(sub_43ed10_update_limit(&mut state), Some(10.0));
        assert_eq!(state.field_8, 0x1111);
        state.field_668 = 0x1234;
        state.flag_7c4cf8 = false;
        assert_eq!(sub_43ed10_update_limit(&mut state), Some(8.0));
        assert_eq!(state.field_8, 0x1234);
    }

    #[test]
    fn batch173_scaled_pair_and_blend_tables_and_caps() {
        let mut pair = ScaledPair::default();
        let (old, second_changed, first_changed) = sub_47f400_apply(&mut pair, 0.1234, 0.8765);
        assert_eq!((old, second_changed, first_changed), (0, true, true));
        assert_eq!(
            pair,
            ScaledPair {
                first: 87,
                second: 12
            }
        );
        let (old, second_changed, first_changed) = sub_47f400_apply(&mut pair, 0.1234, 0.8765);
        assert_eq!((old, second_changed, first_changed), (87, false, false));
        let (_, second_changed, first_changed) = sub_47f400_apply(&mut pair, 0.019, 0.0199);
        assert_eq!(
            pair,
            ScaledPair {
                first: 1,
                second: 1
            }
        );
        assert!(second_changed && first_changed);
        let (_, second_changed, first_changed) = sub_47f400_apply(&mut pair, -0.5, 0.25);
        assert_eq!(
            pair,
            ScaledPair {
                first: 25,
                second: -50
            }
        );
        assert!(second_changed && first_changed);
        assert_eq!(
            (SUB_446_BLEND_A, SUB_446_BLEND_B),
            ([1.5, 0.3, 1.45, 1.45], [0.25, 0.125, 0.175, -1.0])
        );

        // sub_446200: scale 1/64, cap 64; t = 32/64 = 0.5 on channel 0.
        let mut state = BlendState {
            tick: 32,
            channel: 0,
            weight_a: 0.0,
            weight_b: 0.0,
        };
        sub_446200_step(false, &mut state);
        assert!(close(state.weight_a, 0.75));
        assert!(close(state.weight_b, 0.125));
        assert_eq!(state.tick, 33);
        state.tick = 64;
        sub_446200_step(false, &mut state);
        assert!(close(state.weight_a, 1.5));
        assert!(close(state.weight_b, 0.25));
        assert_eq!(state.tick, 64);
        let before = state;
        sub_446200_step(true, &mut state);
        assert_eq!(state.tick, 0);
        assert_eq!(state.channel, 1);
        assert_eq!(state.weight_a, before.weight_a);
        assert_eq!(state.weight_b, before.weight_b);
        state.channel = 3;
        sub_446200_step(true, &mut state);
        assert_eq!(state.channel, 0);

        // At tick 0 the zero weights keep the values unchanged while tick = 1.
        let mut zero = BlendState::default();
        sub_446200_step(false, &mut zero);
        assert_eq!(zero.weight_a, 0.0);
        assert_eq!(zero.weight_b, 0.0);
        assert_eq!(zero.tick, 1);

        // sub_446870: scale 1/32, cap 128; tick 16 -> t = 0.5.
        let mut state = BlendState {
            tick: 16,
            channel: 0,
            weight_a: 0.0,
            weight_b: 0.0,
        };
        sub_446870_step(false, &mut state);
        assert!(close(state.weight_a, 0.75));
        assert!(close(state.weight_b, 0.125));
        assert_eq!(state.tick, 17);
        state.tick = 128;
        sub_446870_step(false, &mut state);
        assert!(close(state.weight_a, 1.5));
        assert!(close(state.weight_b, 0.25));
        assert_eq!(state.tick, 128);
        // Channel 3 uses the pairfinal outlier values 1.45 and -1.0.
        let mut state = BlendState {
            tick: 128,
            channel: 3,
            weight_a: 0.0,
            weight_b: 0.0,
        };
        sub_446870_step(false, &mut state);
        assert!(close(state.weight_a, 1.45));
        assert!(close(state.weight_b, -1.0));
    }

    #[test]
    fn batch173_query_selector_wrappers_pin_opcodes() {
        let specs = [
            (sub_451030_query_spec(), 0, false),
            (sub_451060_query_spec(), 3, true),
            (sub_451090_query_spec(), 4, true),
            (sub_4510c0_query_spec(), 2, true),
            (sub_4510f0_query_spec(), 1, true),
            (sub_451120_query_spec(), 5, false),
            (sub_451150_query_spec(), 6, false),
        ];
        for (spec, opcode, secondary) in specs {
            assert_eq!(spec.opcode, opcode);
            assert_eq!(spec.secondary_key, secondary);
        }
        let mut opcodes: Vec<u32> = specs.iter().map(|(spec, _, _)| spec.opcode).collect();
        opcodes.sort_unstable();
        assert_eq!(opcodes, vec![0, 1, 2, 3, 4, 5, 6]);
    }

    #[test]
    fn batch173_object_query_wrappers_pin_opcodes() {
        let opcodes = [
            sub_4512a0_object_opcode(),
            sub_4512c0_object_opcode(),
            sub_4512e0_object_opcode(),
            sub_451300_object_opcode(),
            sub_451320_object_opcode(),
            sub_451340_object_opcode(),
            sub_451360_object_opcode(),
        ];
        assert_eq!(opcodes, [0, 3, 4, 2, 1, 5, 6]);
        let mut sorted = opcodes;
        sorted.sort_unstable();
        assert_eq!(sorted, [0, 1, 2, 3, 4, 5, 6]);
    }
}
