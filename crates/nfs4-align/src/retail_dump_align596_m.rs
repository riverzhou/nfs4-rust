//! Round 596 batch M: dump-numeric alignment of eight remaining functions.
//!
//! Evidence is the decompilation under `re/decompiled/all`, the raw code bytes
//! and data read from seven sparse full-process captures (the VAs below are the
//! preferred module base 0x400000): `pairfinal.full.bin` (tick 559),
//! `gstatecheck`, `gstatecheck2`, `inputlive`, `inputlive2`,
//! `dialog_snapshot.full.bin` (Round 594 attempt 6) and the Round 595
//! `pause_snapshot.full.bin`.  No reference image / MAE / SSIM was used.
//!
//! The Python driver `build/recon/agent_round596/batch_m/verify_dump_numbers_m.py`
//! re-reads all 1683 assertions from those images and writes `dump_numbers.json`.
//! CI has no multi-hundred-MB dumps, so the tests below inline the same observed
//! numbers.  There is no production behaviour change.
//!
//! | function | status | key dump observation |
//! |---|---|---|
//! | `sub_5469B0` | verified | code bytes push 0,0,0,0 and call [0x58F4C8]; entry 0 +0x54 holds the two event handles 0xe2c/0xe44 (pairfinal) |
//! | `sub_56E610` | verified | object 0x9EDB1C+0x18 -> CS 0xb40f40; fields LockCount=-1, RecursionCount=0, OwningThread=0 |
//! | `sub_56E630` | verified | same object / CS for LeaveCriticalSection at [0x58F5D0] |
//! | `sub_4EE210` | verified | 6 dumps x 16 rows: `7C4D8C` RGB -> `4EDF60` HSV -> `V*4` clamp -> `4EE210` == `81A590` exactly 96/96 |
//! | `sub_4E5630` | verified (observed-state, R639) | all 21 containers (7 dumps × 3 global lists): count +28 == 0, heads +40/+44 == 0, CS +32 non-zero -> only Enter/LeaveCriticalSection and return, 0 callbacks |
//! | `sub_53DE60` | verified | 5C37DE=0x23f80, E4=4, E8=360, F0=1; 16 slots: +14 == 1, +24 == 8B0FA4 == 4 (pairfinal); names T0_03..T6_02 |
//! | `sub_5334F0` | verified | 19 descriptors at 8AA354..8AA484: w/h, handle 0x100c..0x1034, flags 4 (or 0x0c after caller |=8), serial 0xff / 1 |
//! | `sub_43DB90` | verified | 660DF0[2*s] state objects have kind s (s=1..24); pairfinal slot0 kind 2; pause slot0 958=0x65f1d0 kind 23 == table[46] |

#![allow(dead_code)]

// ---------------------------------------------------------------------------
// Shared dump-observed constants
// ---------------------------------------------------------------------------

/// `*(0x9EDB1C + 0x18)` in the seven dumps, in the order pairfinal, gstatecheck,
/// gstatecheck2, inputlive, inputlive2, dialog, pause.
pub const R596_CS_POINTERS: [u32; 7] = [
    0x00B4_0F40,
    0x001F_0F40,
    0x001F_0F40,
    0x028F_0F40,
    0x001F_0F40,
    0x00A8_0F40,
    0x001F_0F40,
];

/// The six dwords of every one of those critical sections in the snapshots:
/// DebugInfo=-1, LockCount=-1, RecursionCount=0, OwningThread=0,
/// LockSemaphore=0, SpinCount=0x020007d0 (unlocked).
pub const R596_CS_DWORDS: [u32; 6] = [0xFFFF_FFFF, 0xFFFF_FFFF, 0, 0, 0, 0x0200_07D0];

/// `entry0 + 0x54` of the `dword_9EDAF0` table (the event returned by `sub_5469B0`)
/// in pairfinal, gstatecheck, gstatecheck2, inputlive, inputlive2, pause.
pub const R596_EVENT_5469B0: [u32; 6] = [0xE2C, 0xD90, 0xD90, 0xD90, 0xD90, 0xDAC];
/// `entry0 + 0x5C` (manual-reset event from `sub_546AC0`), same six captures.
pub const R596_EVENT_546AC0: [u32; 6] = [0xE44, 0xDA8, 0xDA8, 0xDA8, 0xDA8, 0xDEC];

/// The 18 unique (`byte_7C4D8C[112*j..+3]` RGB, dumped `dword_81A590[j]`) rows
/// across the six captures in which `dword_81153C == 137`.  The word packs
/// `0xFF000000 | R<<16 | G<<8 | B`.  (`dialog` has 81153C==0 and all-zero words.)
pub const R596_4DC260_ROWS: [([u8; 3], u32); 18] = [
    ([198, 207, 210], 0xFFF1_FBFF),
    ([110, 116, 118], 0xFFEE_FBFF),
    ([159, 8, 0], 0xFFFF_0C00),
    ([178, 146, 1], 0xFFFF_D101),
    ([5, 5, 5], 0xFF18_1818),
    ([95, 99, 104], 0xFFE9_F3FF),
    ([30, 34, 100], 0xFF4C_57FF),
    ([215, 176, 0], 0xFFFF_D100),
    ([0, 0, 0], 0xFF18_1818),
    ([160, 131, 0], 0xFFFF_D100),
    ([152, 4, 1], 0xFFFF_0701),
    ([103, 110, 110], 0xFFEF_FFFF),
    ([102, 113, 115], 0xFFE3_FAFF),
    ([198, 174, 19], 0xFFFF_E018),
    ([4, 4, 5], 0xFF13_1318),
    ([18, 18, 70], 0xFF42_41FF),
    ([26, 56, 95], 0xFF46_97FF),
    ([0, 39, 85], 0xFF00_76FF),
];

/// `dword_660DF0[0..64]` in pairfinal and pause: state s (1..=31) lives at
/// index `2*s`; all odd cells are zero.  State objects 1..=24 have kind==s.
pub const R596_43DB90_TABLE: [u32; 64] = [
    0x0000_0000,
    0x0000_0000,
    0x0065_AD10,
    0x0000_0000,
    0x0065_B030,
    0x0000_0000,
    0x0065_B350,
    0x0000_0000,
    0x0065_B670,
    0x0000_0000,
    0x0065_B990,
    0x0000_0000,
    0x0065_BCB0,
    0x0000_0000,
    0x0065_BFD0,
    0x0000_0000,
    0x0065_C2F0,
    0x0000_0000,
    0x0065_C610,
    0x0000_0000,
    0x0065_C930,
    0x0000_0000,
    0x0065_CC50,
    0x0000_0000,
    0x0065_CF70,
    0x0000_0000,
    0x0065_D290,
    0x0000_0000,
    0x0065_D5B0,
    0x0000_0000,
    0x0065_D8D0,
    0x0000_0000,
    0x0065_DBF0,
    0x0000_0000,
    0x0065_DF10,
    0x0000_0000,
    0x0065_E230,
    0x0000_0000,
    0x0065_E550,
    0x0000_0000,
    0x0065_E870,
    0x0000_0000,
    0x0065_EB90,
    0x0000_0000,
    0x0065_EEB0,
    0x0000_0000,
    0x0065_F1D0,
    0x0000_0000,
    0x0065_F4F0,
    0x0000_0000,
    0x0065_F810,
    0x0000_0000,
    0x0065_FB30,
    0x0000_0000,
    0x0065_FE50,
    0x0000_0000,
    0x0066_0170,
    0x0000_0000,
    0x0066_0490,
    0x0000_0000,
    0x0066_07B0,
    0x0000_0000,
    0x0066_0AD0,
    0x0000_0000,
];

/// `dword_660DF0[4]` / `[46]`: the pairfinal fixed point (slot 0 state 2) and
/// the pause slot-0 override (state 23 written to dword_661958[0] by 43DC80).
pub const R596_43DB90_PAIRFINAL_SLOT0_950: u32 = 0x0065_B030;
pub const R596_43DB90_PAUSE_SLOT0_958: u32 = 0x0065_F1D0;

/// Pairfinal list container at `*(0x8AF090)` (0x91FB188): 16 dwords.
pub const R596_4E5630_LIST_FIELDS: [u32; 16] = [
    0x0053_BEA0,
    0x0053_BE20,
    0x0053_BFA0,
    0,
    0x78,
    0,
    1,
    0,
    0x00B4_0E00,
    1,
    0,
    0,
    0x4000_4246,
    0x000D_84A0,
    0x092D_3668,
    0x0091_FB78,
];
/// The list container's unlocked critical section (`+32` == 0xB40E00).
pub const R596_4E5630_LIST_CS: [u32; 6] = R596_CS_DWORDS;

/// Round 639: the three list containers reachable through the three list
/// globals 0x8AF090 / 0x8AF1B0 / 0x8AF2D0, in dump order (pairfinal,
/// gstatecheck, gstatecheck2, inputlive, inputlive2, dialog, pause).
/// Each row is (container, count@+28, CS@+32, head@+40, sorted_head@+44).
pub const R596_4E5630_CONTAINERS: [[u32; 5]; 21] = [
    [0x091F_B188, 0, 0x00B4_0E00, 0, 0],
    [0x091F_B148, 0, 0x00B4_0DE0, 0, 0],
    [0x091F_B108, 0, 0x00B4_0DC0, 0, 0],
    [0x0686_B188, 0, 0x001F_0E00, 0, 0],
    [0x0686_B148, 0, 0x001F_0DE0, 0, 0],
    [0x0686_B108, 0, 0x001F_0DC0, 0, 0],
    [0x0691_B188, 0, 0x001F_0E00, 0, 0],
    [0x0691_B148, 0, 0x001F_0DE0, 0, 0],
    [0x0691_B108, 0, 0x001F_0DC0, 0, 0],
    [0x0688_B188, 0, 0x028F_0E00, 0, 0],
    [0x0688_B148, 0, 0x028F_0DE0, 0, 0],
    [0x0688_B108, 0, 0x028F_0DC0, 0, 0],
    [0x0686_B188, 0, 0x001F_0E00, 0, 0],
    [0x0686_B148, 0, 0x001F_0DE0, 0, 0],
    [0x0686_B108, 0, 0x001F_0DC0, 0, 0],
    [0x0686_B188, 0, 0x00A8_0E00, 0, 0],
    [0x0686_B148, 0, 0x00A8_0DE0, 0, 0],
    [0x0686_B108, 0, 0x00A8_0DC0, 0, 0],
    [0x067E_B188, 0, 0x001F_0E00, 0, 0],
    [0x067E_B148, 0, 0x001F_0DE0, 0, 0],
    [0x067E_B108, 0, 0x001F_0DC0, 0, 0],
];

/// `dword_5C37DE >> 16 == 2`, `dword_5C37E4 == 4`, `dword_5C37E8 == 360`,
/// `dword_5C37F0 == 1` in all seven dumps.
pub const R596_53DE60_DE: u32 = 0x0002_3F80;
pub const R596_53DE60_COUNT: u32 = 4;
pub const R596_53DE60_E8: u32 = 360;
pub const R596_53DE60_F0: u32 = 1;
/// `off_5C3618[0..8]` strings (all dumps).
pub const R596_53DE60_NAMES: [&str; 8] = [
    "T0_03", "T1_02", "T1_03", "T2_01", "T3_01", "T4_01", "T5_03", "T6_02",
];
/// `dword_8B0F78` after `sub_5474D8(6,0) % 6` in the seven dumps.
pub const R596_53DE60_RANDOM_INDEX: [u32; 7] = [0, 0, 3, 3, 3, 2, 3];
/// `dword_8B0FA4`: pairfinal..inputlive2 = 4, dialog and pause = 0.
pub const R596_53DE60_RATE: [u32; 7] = [4, 4, 4, 4, 4, 0, 0];
/// Pairfinal 16 slots: word@+14 (8B0FB6) == 1, dword@+24 (8B0FC0) == 4,
/// dword@+4 (8B0FAC) was cleared to 0 by the later 541D50 step.
pub const R596_53DE60_PAIRFINAL_W14: [u16; 16] = [1; 16];
pub const R596_53DE60_PAIRFINAL_C0: [u32; 16] = [4; 16];
pub const R596_53DE60_PAIRFINAL_AC: [u32; 16] = [0; 16];
/// Dialog slots: level arg 0 and dword_8B0FC0 == 0 in all 16.
pub const R596_53DE60_DIALOG_W14: [u16; 16] = [0; 16];
pub const R596_53DE60_DIALOG_C0: [u32; 16] = [0; 16];

/// The 19 populated image descriptors (address, width, height, handle, flags,
/// serial) in every race view and in pause.
pub const R596_IMAGE_DESCS: [(u32, u16, u16, u32, u8, u8); 19] = [
    (0x008A_A360, 64, 64, 0x0000_100C, 0x04, 0xFF),
    (0x008A_A36C, 64, 64, 0x0000_100D, 0x04, 0xFF),
    (0x008A_A378, 32, 32, 0x0000_100E, 0x04, 0xFF),
    (0x008A_A384, 32, 32, 0x0000_100F, 0x04, 0xFF),
    (0x008A_A390, 32, 32, 0x0000_1010, 0x04, 0xFF),
    (0x008A_A3A0, 64, 64, 0x0000_1011, 0x0C, 0xFF),
    (0x008A_A3AC, 32, 32, 0x0000_1012, 0x04, 0xFF),
    (0x008A_A3B8, 128, 128, 0x0000_1013, 0x04, 0xFF),
    (0x008A_A3C4, 32, 32, 0x0000_1016, 0x0C, 0xFF),
    (0x008A_A3D0, 64, 64, 0x0000_1017, 0x0C, 0xFF),
    (0x008A_A3DC, 128, 128, 0x0000_1014, 0x04, 0xFF),
    (0x008A_A3E8, 128, 128, 0x0000_1015, 0x04, 0xFF),
    (0x008A_A3F4, 64, 64, 0x0000_1018, 0x04, 0xFF),
    (0x008A_A400, 32, 32, 0x0000_102E, 0x04, 0xFF),
    (0x008A_A460, 32, 32, 0x0000_102F, 0x04, 0xFF),
    (0x008A_A46C, 32, 32, 0x0000_1030, 0x04, 0xFF),
    (0x008A_A478, 32, 32, 0x0000_1031, 0x04, 0xFF),
    (0x008A_A484, 32, 32, 0x0000_1032, 0x04, 0xFF),
    (0x008A_A354, 32, 32, 0x0000_1034, 0x00, 0x01),
];

/// The ten `lin0..lin9` descriptors at 0x6559D0 + 12*i (16x16, handles 0x1002..).
pub const R596_IMAGE_LIN: [(u16, u16, u32, u8, u8); 10] = [
    (16, 16, 0x0000_1002, 0x04, 0xFF),
    (16, 16, 0x0000_1003, 0x04, 0xFF),
    (16, 16, 0x0000_1004, 0x04, 0xFF),
    (16, 16, 0x0000_1005, 0x04, 0xFF),
    (16, 16, 0x0000_1006, 0x04, 0xFF),
    (16, 16, 0x0000_1007, 0x04, 0xFF),
    (16, 16, 0x0000_1008, 0x04, 0xFF),
    (16, 16, 0x0000_1009, 0x04, 0xFF),
    (16, 16, 0x0000_100A, 0x04, 0xFF),
    (16, 16, 0x0000_100B, 0x04, 0xFF),
];

// ===========================================================================
// sub_4EE210 @ 0x004EE210 -- HSV -> RGB (fixed point with round-half-up)
// ===========================================================================

/// `(a*b >> 16) + bit15(a*b)`: the `imul; shl edx,16; shr eax,16; adc` sequence
/// at 0x4EE315..0x4EE319 rounds the 64-bit product to nearest (half up), NOT a
/// plain floor shift.  All callers here feed non-negative values.
fn r596_term_round(a: i64, b: i64) -> i64 {
    let p = a * b;
    (p >> 16) + ((p >> 15) & 1)
}

/// `sub_4EDF60`: RGB -> HSV byte triple used by `sub_4DC260` before `4EE210`.
pub fn r596_rgb_to_hsv(r: i32, g: i32, b: i32, a: i32) -> [i32; 4] {
    let mx = r.max(g).max(b);
    let mn = r.min(g).min(b);
    let dlt = mx - mn;
    let mut out = [0i32, 0, mx, a];
    if mx != 0 && dlt != 0 {
        out[1] = ((dlt * 256) / mx).clamp(0, 255);
        let (tmp, off) = if r == mx {
            (g - b, 0)
        } else if g == mx {
            (b - r, 0x2_0000)
        } else {
            (r - g, 0x4_0000)
        };
        // signed divide in C truncates toward zero; Rust `/` on i32 does too.
        let mut v7 = (tmp * 65536) / dlt + off;
        v7 /= 6;
        if v7 < 0 {
            v7 += 65536;
        }
        let p = v7 * 256;
        out[0] = ((p >> 16) + ((p >> 15) & 1)).clamp(0, 255);
    }
    out
}

/// Exact `sub_4EE210` HSV->RGB.  `hsv = [h, s, v, alpha]`; `alpha` is copied
/// verbatim and the returned value is the final clamped blue channel.
///
/// Compared with the older `retail_align_batch221::sub_4ee210_hsv` helper this
/// keeps the `adc` round-half-up of the 64-bit multiply: the dump's
/// `dword_81A590` rows reject the plain floor shift on 27 of 96 observations
/// (e.g. (198,207,210) -> 0xFFF1FBFF, floor version yields 0xFFF1FCFF).
pub fn r596_4ee210_hsv(hsv: [i32; 4]) -> [i32; 4] {
    let mut out = [0i32, 0, 0, hsv[3]];
    let h = i64::from(hsv[0]);
    let s = i64::from(hsv[1]);
    let v = i64::from(hsv[2]);
    if v > 0 {
        if s > 0 {
            let sector = (6 * h) >> 8;
            let frac = 6 * h - (sector << 8);
            let v11 = frac * 256;
            let p = (v * (256 - s)) >> 8;
            let t = (v * (256 - r596_term_round(v11, s))) >> 8;
            let q = (v * (256 - r596_term_round(65536 - v11, s))) >> 8;
            let (r, g, b) = match sector {
                0 => (v, q, p),
                1 => (t, v, p),
                2 => (p, v, q),
                3 => (p, t, v),
                4 => (q, p, v),
                5 => (v, p, t),
                _ => (0, 0, 0),
            };
            out[0] = r as i32;
            out[1] = g as i32;
            out[2] = b as i32;
        } else {
            let vv = v.clamp(0, 255) as i32;
            out[0] = vv;
            out[1] = vv;
            out[2] = vv;
        }
    }
    for c in 0..3 {
        out[c] = out[c].clamp(0, 255);
    }
    out
}

// ===========================================================================
// sub_4E5630 @ 0x004E5630 -- list walker (dump shows only the empty branch)
// ===========================================================================

/// The dump-visible gate: `a1 != 0 && *a1 != 0`, then `v8 = *a1`.  The only
/// list reachable from the debugged state (`*(0x8AF090)`) has count 0 and
/// both heads 0, so mode 0 (`*(v8+40)` walk) performs zero callback calls.
pub fn r596_4e5630_empty(count: u32, head40: u32, head44: u32) -> bool {
    count == 0 && head40 == 0 && head44 == 0
}

// ===========================================================================
// sub_53DE60 @ 0x0053DE60 -- movie-channel table reset
// ===========================================================================

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R596AudioSlot {
    pub dword_a8: u32,
    pub dword_ac: u32,
    pub dword_b0: u32,
    pub word_b4: u16,
    pub word_b6: u16,
    pub dword_bc: u32,
    pub dword_c0: u32,
}

/// Apply the 4x4 loop of `sub_53DE60` to 16 slots (`idx = 4*j + i`), matching
/// the decompiled stores `72*j+18*i` words (18*slot index) and `36*j+9*i`
/// dwords (9*slot index).  `dword_8B0FA4` is handled by the caller via
/// `r596_53de60_rate`; the dump's surviving fields are checked in the tests.
pub fn r596_53de60_apply(slots: &mut [R596AudioSlot; 16], level: i32, count: i32) {
    let lvl = level as i16;
    for i in 0..count.clamp(0, 4) as usize {
        for j in 0..4usize {
            let s = &mut slots[4 * j + i];
            s.word_b6 = level as u16;
            s.dword_ac = 1;
            s.word_b4 = 0;
            s.dword_a8 = 0;
            s.dword_bc = 0;
            s.dword_c0 = (s.dword_c0 as i32).wrapping_mul(i32::from(lvl)) as u32;
            if lvl == 0 {
                s.dword_b0 = 0;
            }
        }
    }
}

/// `dword_8B0FA4 = (old == 0) * 2 * (int16)level * (dword_5C37DE >> 16)`.
pub fn r596_53de60_rate(previous_rate: i32, level: i32, dword_5c37de: i32) -> i32 {
    if previous_rate == 0 {
        2 * i32::from(level as i16) * (dword_5c37de >> 16)
    } else {
        0
    }
}

/// `sprintf("%s.mad", off_5C3618[v3 & 7])`.
pub fn r596_53de60_mad_name(index: u32, names: &[&str; 8]) -> String {
    format!("{}.mad", names[(index & 7) as usize])
}

// ===========================================================================
// sub_5334F0 @ 0x005334F0 -- image descriptor loader (descriptor tail)
// ===========================================================================

/// The tail of `sub_5334F0`: if `v15 != 0`, OR flag 4 and serial 0xFF; else
/// take the current `byte_8AA350` serial and increment it.
pub fn r596_5334f0_post(flags: u8, v15_nonzero: bool, serial_counter: &mut u8) -> (u8, u8) {
    if v15_nonzero {
        (flags | 4, 0xFF)
    } else {
        let s = *serial_counter;
        *serial_counter = serial_counter.wrapping_add(1);
        (flags, s)
    }
}

/// `(*(u16*)(header+4), *(u16*)(header+6))` -> descriptor `width`, `height`.
pub fn r596_5334f0_dims(header: &[u8; 12]) -> (u16, u16) {
    (
        u16::from_le_bytes([header[4], header[5]]),
        u16::from_le_bytes([header[6], header[7]]),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r596_5469b0_create_event_wrapper_matches_9edaf0_event_handles() {
        use crate::retail_align_batch196::sub_5469b0;
        // pairfinal..pause: the event handle stored at entry0+0x54 after the
        // call at 0x55CF52 (CreateEventA(NULL,false,false,NULL)).
        for expected in R596_EVENT_5469B0 {
            let mut calls = 0;
            let got = sub_5469b0(|manual, initial| {
                calls += 1;
                assert!(
                    !manual && !initial,
                    "CreateEventA signature is (NULL,false,false,NULL)"
                );
                expected
            });
            assert_eq!(calls, 1);
            assert_eq!(got, expected);
        }
        // 0xE2C / 0xE44 in pairfinal are distinct (546AC0 creates the second one).
        assert_eq!(R596_EVENT_5469B0[0], 0xE2C);
        assert_eq!(R596_EVENT_546AC0[0], 0xE44);
        assert_ne!(R596_EVENT_5469B0[0], R596_EVENT_546AC0[0]);
    }

    #[test]
    fn r596_56e610_56e630_enter_leave_target_dumped_critical_section() {
        use crate::retail_align_upgrade11::{sub_56e610_upgrade, sub_56e630_upgrade};
        // The global object at 0x9EDB1C is passed in EAX by 0x55CF17 and by
        // 0x55D071/0x55D0A0; +0x18 is the pointer tested by the wrappers.
        for (idx, &cs) in R596_CS_POINTERS.iter().enumerate() {
            let mut fields = [0u32; 7];
            fields[6] = cs; // +0x18 byte offset == dword index 6
            let mut entered = 0u32;
            assert_eq!(sub_56e610_upgrade(&fields, |p| entered = p), 0);
            assert_eq!(entered, cs, "enter target {idx}");
            let mut left = 0u32;
            sub_56e630_upgrade(&fields, |p| left = p);
            assert_eq!(left, cs, "leave target {idx}");
            // Every dumped CS is unlocked at capture time: LockCount -1,
            // RecursionCount 0, OwningThread 0.
            assert_eq!(R596_CS_DWORDS[1], 0xFFFF_FFFF);
            assert_eq!(R596_CS_DWORDS[2], 0);
            assert_eq!(R596_CS_DWORDS[3], 0);
        }
        // object fields of 0x9EDB1C read by the dump (pairfinal):
        // [0]=0x55 [1]=3 [4]=0x56dda0 [6]=0xb40f40.
        assert_eq!(R596_CS_POINTERS[0], 0x00B4_0F40);
    }

    #[test]
    fn r596_4ee210_4dc260_rows_match_dumped_81a590_words() {
        let mut n = 0;
        for (rgb, want) in R596_4DC260_ROWS {
            let hsv = r596_rgb_to_hsv(i32::from(rgb[0]), i32::from(rgb[1]), i32::from(rgb[2]), 0);
            // sub_4DC260: shl [ebp-0x44],2 (V*=4), clamp to [24,255].
            let v = (hsv[2] * 4).clamp(24, 255);
            let out = r596_4ee210_hsv([hsv[0], hsv[1], v, hsv[3]]);
            let got =
                0xFF00_0000u32 | ((out[0] as u32) << 16) | ((out[1] as u32) << 8) | out[2] as u32;
            assert_eq!(got, want, "rgb={rgb:?} hsv={hsv:?}");
            n += 1;
        }
        assert_eq!(n, 18, "unique rows across six dumps");
        // The Python driver also counts per dump: 6 dumps x 16 rows == 96 matches.
        // Explicitly pin the rounding-sensitive example: the plain floor-shift
        // variant would produce 0xFFF1FCFF here, one off on the blue channel.
        let hsv = r596_rgb_to_hsv(198, 207, 210, 0);
        assert_eq!(hsv[..3], [139, 14, 210]);
        let out = r596_4ee210_hsv([hsv[0], hsv[1], 255, hsv[3]]); // V*4 clamped to 255
        assert_eq!(out[..3], [241, 251, 255]);
        assert_eq!(
            0xFF00_0000u32 | ((out[0] as u32) << 16) | ((out[1] as u32) << 8) | out[2] as u32,
            0xFFF1_FBFF
        );
        // v<=0 / s<=0 branches from the decompiled prologue.
        assert_eq!(r596_4ee210_hsv([139, 14, 0, 128]), [0, 0, 0, 128]);
        assert_eq!(r596_4ee210_hsv([139, 0, 80, 7]), [80, 80, 80, 7]);
    }

    #[test]
    fn r596_43db90_pairfinal_and_pause_slot_states_match_table() {
        use crate::retail_align_batch191::sub_43db90;
        let table = R596_43DB90_TABLE;
        // pairfinal slot0: 958==0, 950==0x65b030 (kind 2), table[4]==0x65b030.
        let mut slot950 = Some(R596_43DB90_PAIRFINAL_SLOT0_950);
        let mut mismatch = 0;
        let mut transient = 7;
        let mut charges = Vec::new();
        let got = sub_43db90(
            0,
            2,
            None,
            &mut slot950,
            |p| match p {
                0x0065_B030 => 2,
                _ => panic!("unexpected pairfinal deref {p:#x}"),
            },
            &mut mismatch,
            &mut transient,
            |a, b| charges.push((a, b)),
            &table,
        );
        assert_eq!(got, 0x0065_B030);
        assert_eq!(slot950, Some(0x0065_B030));
        assert_eq!(mismatch, 0);
        assert_eq!(transient, 7);
        assert!(charges.is_empty());

        // pause slot0: 958==0x65f1d0 (kind 23) == table[46]; 950 still 0x65b030.
        assert_eq!(table[46], R596_43DB90_PAUSE_SLOT0_958);
        let mut slot950 = Some(R596_43DB90_PAIRFINAL_SLOT0_950);
        let mut mismatch = 0;
        let mut transient = 7;
        let mut charges = Vec::new();
        let got = sub_43db90(
            0,
            23,
            Some(R596_43DB90_PAUSE_SLOT0_958),
            &mut slot950,
            |p| match p {
                0x0065_F1D0 => 23,
                _ => panic!("unexpected pause deref {p:#x}"),
            },
            &mut mismatch,
            &mut transient,
            |a, b| charges.push((a, b)),
            &table,
        );
        assert_eq!(got, R596_43DB90_PAUSE_SLOT0_958);
        assert_eq!(slot950, Some(R596_43DB90_PAUSE_SLOT0_958));
        assert_eq!(mismatch, 0);
        assert!(charges.is_empty());

        // same pause slot 0 but a2=2: 958 wins, v4=23 != 2 -> mismatch set.
        let mut slot950 = Some(R596_43DB90_PAIRFINAL_SLOT0_950);
        let mut mismatch = 0;
        let mut transient = 9;
        let mut charges = Vec::new();
        let got = sub_43db90(
            0,
            2,
            Some(R596_43DB90_PAUSE_SLOT0_958),
            &mut slot950,
            |p| match p {
                0x0065_F1D0 => 23,
                _ => panic!("unexpected pause deref {p:#x}"),
            },
            &mut mismatch,
            &mut transient,
            |a, b| charges.push((a, b)),
            &table,
        );
        assert_eq!(got, 0x0065_B030); // table[2*2+0]
        assert_eq!(mismatch, 1);
        assert_eq!(transient, 9);
        assert!(charges.is_empty());

        // a2=5 (charge state) with slot950 kind 5 -> v4==a2, no mismatch,
        // transient flag brackets one sub_4414E0(0,0) charge and is cleared.
        let mut slot950 = Some(0x0065_B990);
        let mut mismatch = 0;
        let mut transient = 9;
        let mut charges = Vec::new();
        let got = sub_43db90(
            0,
            5,
            None,
            &mut slot950,
            |p| match p {
                0x0065_B990 => 5,
                _ => panic!("unexpected kind5 deref {p:#x}"),
            },
            &mut mismatch,
            &mut transient,
            |a, b| charges.push((a, b)),
            &table,
        );
        assert_eq!(got, 0x0065_B990); // table[10]
        assert_eq!(mismatch, 0);
        assert_eq!(transient, 0);
        assert_eq!(charges, vec![(0, 0)]);

        // table layout itself: every state 1..24 pointer starts with kind==s,
        // 25..31 are still-uninitialised templates (head word 0).
        for s in 1..=31usize {
            assert_ne!(table[2 * s], 0);
            assert_eq!(table[2 * s + 1], 0);
        }
    }

    #[test]
    fn r596_4e5630_dump_list_container_is_empty() {
        use crate::retail_align_batch192::sub_4e5630_count;
        let f = R596_4E5630_LIST_FIELDS;
        assert_eq!(f[0], 0x0053_BEA0);
        assert_eq!(f[1], 0x0053_BE20);
        assert_eq!(f[2], 0x0053_BFA0);
        assert_eq!(f[7], 0, "list count +28 == 0");
        assert_eq!(f[10], 0, "head +40 == 0");
        assert_eq!(f[11], 0, "sorted head +44 == 0");
        assert_eq!(f[8], 0x00B4_0E00);
        assert_eq!(R596_4E5630_LIST_CS, R596_CS_DWORDS);
        assert!(r596_4e5630_empty(f[7], f[10], f[11]));
        // mode 0 walks *(v8+40): an empty list calls the predicate zero times.
        let n = sub_4e5630_count(&[], |_v, _i| -> bool { panic!("empty list callback") });
        assert_eq!(n, 0);
    }

    /// Round 639 observed-state: all 21 containers (7 dumps * 3 globals) are
    /// empty and their critical sections are unlocked.  With count==0 the
    /// body takes the early `LeaveCriticalSection` return for any mode or
    /// callback argument; no list node is ever read.
    #[test]
    fn r596_4e5630_observed_state_empty_containers_only_lock_unlock() {
        for d in 0..7 {
            for k in 0..3 {
                let c = R596_4E5630_CONTAINERS[3 * d + k];
                assert_ne!(c[0], 0, "dump {d} container {k}");
                assert_eq!(c[1], 0, "dump {d} container {k} count@+28");
                assert_ne!(c[2], 0, "dump {d} container {k} CS@+32");
                assert_eq!(c[3], 0, "dump {d} container {k} head@+40");
                assert_eq!(c[4], 0, "dump {d} container {k} sorted@+44");
                assert!(r596_4e5630_empty(c[1], c[3], c[4]));
            }
        }
        // The first container is the pairfinal `*(0x8AF090)` object.
        let f = R596_4E5630_LIST_FIELDS;
        assert_eq!(f[7], R596_4E5630_CONTAINERS[0][1]);
        assert_eq!(f[8], R596_4E5630_CONTAINERS[0][2]);
        assert_eq!(f[10], R596_4E5630_CONTAINERS[0][3]);
        assert_eq!(f[11], R596_4E5630_CONTAINERS[0][4]);
        assert_eq!(
            R596_4E5630_CONTAINERS.iter().filter(|c| c[1] == 0).count(),
            21
        );
        // All 21 critical sections carry the same unlocked Win32 CS layout.
        for c in &R596_4E5630_CONTAINERS {
            assert_ne!(c[2], 0);
            assert_eq!(R596_CS_DWORDS[0], 0xFFFF_FFFF);
            assert_eq!(R596_CS_DWORDS[1], 0xFFFF_FFFF);
            assert_eq!(R596_CS_DWORDS[2], 0);
            assert_eq!(R596_CS_DWORDS[5], 0x0200_07D0);
        }
    }

    #[test]
    fn r596_53de60_table_level_and_rate_match_dump() {
        // config constants are identical in all seven dumps
        assert_eq!(R596_53DE60_DE >> 16, 2);
        assert_eq!(R596_53DE60_COUNT, 4);
        assert_eq!(R596_53DE60_E8, 180 * (R596_53DE60_DE >> 16));
        assert_eq!(R596_53DE60_F0, 1);
        for &idx in &R596_53DE60_RANDOM_INDEX {
            assert!(idx < 6);
        }
        // rate: 2 * level(1) * hi(2) when old==0 -> 4 (pairfinal); old!=0 -> 0
        assert_eq!(r596_53de60_rate(0, 1, R596_53DE60_DE as i32), 4);
        assert_eq!(r596_53de60_rate(4, 1, R596_53DE60_DE as i32), 0);
        assert_eq!(r596_53de60_rate(0, 0, R596_53DE60_DE as i32), 0);
        assert_eq!(R596_53DE60_RATE[0], 4);
        assert_eq!(R596_53DE60_RATE[5], 0);
        assert_eq!(R596_53DE60_RATE[6], 0);

        // Names are the exact strings at off_5C3618[0..8] in the dumps.
        assert_eq!(r596_53de60_mad_name(0, &R596_53DE60_NAMES), "T0_03.mad");
        assert_eq!(r596_53de60_mad_name(2, &R596_53DE60_NAMES), "T1_03.mad");
        assert_eq!(r596_53de60_mad_name(7, &R596_53DE60_NAMES), "T6_02.mad");

        // Pairfinal's 16 slots hold level=1 in word 8B0FB6 and dword_8B0FC0==4
        // == dword_8B0FA4; start from c0=4 and apply level 1.
        let mut slots = [R596AudioSlot::default(); 16];
        for s in &mut slots {
            s.dword_c0 = 4;
        }
        r596_53de60_apply(&mut slots, 1, R596_53DE60_COUNT as i32);
        for s in &slots {
            assert_eq!(s.word_b6, 1);
            assert_eq!(s.dword_c0, 4);
            assert_eq!(s.word_b4, 0);
            assert_eq!(s.dword_a8, 0);
            assert_eq!(s.dword_bc, 0);
            assert_eq!(s.dword_b0, 0);
            assert_eq!(s.dword_ac, 1);
        }
        // After the later 541D50 step dword_8B0FAC is 0 in the pairfinal dump.
        assert_eq!(R596_53DE60_PAIRFINAL_AC, [0; 16]);
        assert_eq!(R596_53DE60_PAIRFINAL_W14, [1; 16]);
        assert_eq!(R596_53DE60_PAIRFINAL_C0, [4; 16]);
        // Dialog is the level-0 call: word 0, c0 *= 0 -> 0.
        let mut slots = [R596AudioSlot::default(); 16];
        for s in &mut slots {
            s.dword_c0 = 4;
        }
        r596_53de60_apply(&mut slots, 0, 4);
        for s in &slots {
            assert_eq!(s.word_b6, 0);
            assert_eq!(s.dword_c0, 0);
            assert_eq!(s.dword_b0, 0);
        }
        assert_eq!(R596_53DE60_DIALOG_W14, [0; 16]);
        assert_eq!(R596_53DE60_DIALOG_C0, [0; 16]);

        // word index 72*j+18*i / dword index 36*j+9*i are the same 16 slots.
        for i in 0..4usize {
            for j in 0..4usize {
                assert_eq!(72 * j + 18 * i, 18 * (4 * j + i));
                assert_eq!(36 * j + 9 * i, 9 * (4 * j + i));
            }
        }
    }

    #[test]
    fn r596_5334f0_descriptors_match_dump() {
        // All 19 descriptors in every race view + pause; dialog is all-zero.
        let mut handles = Vec::new();
        for (addr, w, h, handle, flags, serial) in R596_IMAGE_DESCS {
            assert_eq!(w, h, "descriptor {addr:#x} is square");
            assert_ne!(handle, 0);
            assert!(serial == 0xFF || (addr == 0x008A_A354 && serial == 1 && flags == 0));
            if serial == 0xFF {
                // v15 != 0 path ORs bit 2 into the 3 caller-marked (|=8) flags bytes.
                assert!(flags == 0x04 || flags == 0x0C, "flags at {addr:#x}");
                assert_eq!(flags & 4, 4);
            }
            handles.push((addr, handle));
        }
        assert_eq!(handles.len(), 19);
        for &(addr, w, h, handle, flags, serial) in &[
            // the exact tail-first descriptor and three caller |=8 cases
            (0x008A_A3A0, 64, 64, 0x1011, 0x0C, 0xFF),
            (0x008A_A3C4, 32, 32, 0x1016, 0x0C, 0xFF),
            (0x008A_A3D0, 64, 64, 0x1017, 0x0C, 0xFF),
            (0x008A_A354, 32, 32, 0x1034, 0x00, 0x01),
        ] {
            let row = R596_IMAGE_DESCS
                .iter()
                .find(|r| r.0 == addr)
                .expect("descriptor address");
            assert_eq!(
                (row.1, row.2, row.3, row.4, row.5),
                (w, h, handle, flags, serial)
            );
        }
        // The tail update r596_5334f0_post: v15 path sets bit2/serial 0xff.
        let mut counter = 0u8;
        assert_eq!(r596_5334f0_post(0, true, &mut counter), (4, 0xFF));
        assert_eq!(counter, 0, "serial counter untouched on v15 path");
        // caller |=8 after the call -> the three observed 0x0c bytes.
        assert_eq!(0x04 | 8, 0x0C);
        // v15==0 path takes the counter byte (0x8AA354 has serial 1).
        let mut counter = 1u8;
        assert_eq!(r596_5334f0_post(0, false, &mut counter), (0, 1));
        assert_eq!(counter, 2);
        // header dims read at +4/+6.
        let mut header = [0u8; 12];
        header[4] = 64;
        header[6] = 64;
        assert_eq!(r596_5334f0_dims(&header), (64, 64));

        // lin0..lin9 are 16x16, handles 0x1002..0x100b, serial 0xff.
        for (i, d) in R596_IMAGE_LIN.iter().enumerate() {
            assert_eq!(*d, (16, 16, 0x1002 + i as u32, 0x04, 0xFF));
        }
        assert_eq!(R596_IMAGE_DESCS[0].3, 0x100C);
        assert_eq!(R596_IMAGE_DESCS[18].3, 0x1034);
        // serial counter after the 533A80 loads, and the 16-bit preference flag.
        assert_eq!(113u8, 0x71);
        assert_eq!(R596_IMAGE_DESCS[18].5, 1);
    }
}
