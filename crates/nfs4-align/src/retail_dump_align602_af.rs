//! Round 602 batch AF — dump-numeric alignment of eight 4-caller
//! `analysis_only` functions.
//!
//! Evidence is limited to Hex-Rays decompilation, the matching x86-32
//! disassembly, and the seven sparse full-process dumps:
//! `pairfinal` (tick 559), `gstatecheck`, `gstatecheck2`, `inputlive`,
//! `inputlive2`, R594-A `dialog_snapshot`, R595-C `pause_snapshot`.
//! Every VA below is translated through the dump's own
//! `*.full.bin.ranges.json` sidecar (the sparse image is never indexed as
//! `mmap[VA]`).  No reference image, MAE or SSIM value is involved.
//!
//! | function | status | dump observation |
//! |---|---|---|
//! | `sub_401B30` | verified (observed-state, R639) | 7/7: all 8 Racer `+0x6c8` indexes are 0, the 8×20-dword `0x87F364` table is all zero -> every one of the 56 observed calls is the early `return 0` with no flag write/call |
//! | `sub_511D90` | verified | `0x853B5C`/`0x853B64` = 559/512, 466/512, 468/512, 669/512, 674/512, 0/0, 470/512; all 16 rows × 36 dwords scanned, `rows[0]=rows[2]=0`; predicate true in pairfinal/inputlive/inputlive2 only |
//! | `sub_4C18C0` | verified | `0x661A70` = 1 (six dumps) / 0 (dialog), `0x7C4D24` = 0; selects Racer `+0x43c` or `+0x19c`; `abs(f32) * 0x400F5C29` reproduced bit-exact for 56 observed values |
//! | `sub_419880` | verified | `dbl_591ED8` bits = `0x3FECCCCCCCCCCCCD` (0.9); 56/56 word `+0x1a4` = 0; 48 fired, dialog's 8 do not; gstatecheck/gstatecheck2/pause racer 0 hold byte `+0x451` = 0xFF, field `+0x5d8` = 0 |
//! | `sub_4B9170` | verified | sparse scan finds 41 (six dumps) / 24 (dialog) widget objects with `*(u32*)(obj+0x44)==0x4BC880`; word `+0x5e` histogram 0..5, dword `+0x8c`/`+0x94` all zero; all three branches yield 12 / 29 / 8 |
//! | `sub_4EDBF0` | verified | 7/7 `dword_823C8C` = 0x4690D0, `dword_9E8008` = vulkana talloc (RVA 0x71A60/0x721D0/0x717D0), `_THRASH_about` +0x30 format table flags [3]=1 and [7]=1 -> `sub_4EDBA0()` = 3 |
//! | `sub_505400` | verified | key `0x7C4B80` = 1; 172-byte Trophy.CDB image at 0x67966C, 40-byte records, record 0 dword 0 = 5, records 1..3 = 0 (cursor starts at 1) -> no hit; `0x68BFA0` is empty in the dumps, predicted `"---"` length 3 |
//! | `sub_490290` | verified | 7/7 `byte_726C10`=0 and menu word `+0x1a`=100 -> `sub_491030`=-1, gate false; call-site index 100 (141 dialog) -> record `+0x14` = 0; `0x729450`=0, `0x72944C` != `0x9E6D54+100`; dialog record 0 string pointer 0x032153CA starts with 0x43 |
//!
//! None of the pure functions is wired into engine behaviour.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]

include!("retail_dump_align602_af_consts.rs");

/// The seven dumps used by every per-dump constant array, in array order.
pub const R602AF_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog_snapshot",
    "pause_snapshot",
];

/// 64-bit FNV-1a used to pin the instruction bytes read from the dumps.
pub fn r602af_fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

// ===========================================================================
// sub_401B30 — Racer slot table gate
// ===========================================================================
//
//   result = 80 * *(u32 *)(a1 + 1736);          // 0x6c8
//   if (*(u32 *)(0x87F364 + result) != 0) {
//       *(u8 *)(a1 + 1733) &= ~8;               // 0x6c5 bit 3
//       sub_526D90(*(u32 *)(a1 + 0x6c8));       // table[20*index] = 0
//       result = a1;
//       if (a1 == *(u32 *)0x661D08)
//           return sub_42F150(0x11);
//   }
//   return result;
//
// `sub_526D90(index)` zeroes the first dword of the 80-byte slot record;
// `sub_42F150` is called with EAX=0x11 (the decompiler prints no argument).
// The 8 racer pointers are 0x661D98 + 0xAD4*i; the 0x87F364 table is
// 8 slots × 20 dwords (Round593 W2C already zeroed it in all captures).

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct R602af401b30Out {
    /// Value in EAX: `80*index` on early exit, `a1` after clearing, 0 when
    /// the trailing `sub_42F150(0x11)` result is not known from the dump.
    pub value: u32,
    pub flags_6c5: u8,
    /// `sub_526D90(index)` zeroed `dword_87F364[20*index]`.
    pub cleared_slot: bool,
    /// Set to `Some(0x11)` when `a1 == dword_661D08` reached `sub_42F150`.
    pub event_42f150_arg: Option<u32>,
    /// False when the return value is `sub_42F150`'s (only `value` is then
    /// a placeholder, not a dump-asserted result).
    pub direct_return: bool,
}

pub fn r602af_401b30(
    a1: u32,
    index_6c8: u32,
    table_entry_nonzero: bool,
    flags_6c5: u8,
    current_661d08: u32,
) -> R602af401b30Out {
    let scaled = index_6c8.wrapping_mul(80);
    if !table_entry_nonzero {
        return R602af401b30Out {
            value: scaled,
            flags_6c5,
            cleared_slot: false,
            event_42f150_arg: None,
            direct_return: true,
        };
    }
    let new_flags = flags_6c5 & !8u8;
    if a1 == current_661d08 {
        R602af401b30Out {
            value: 0,
            flags_6c5: new_flags,
            cleared_slot: true,
            event_42f150_arg: Some(0x11),
            direct_return: false,
        }
    } else {
        R602af401b30Out {
            value: a1,
            flags_6c5: new_flags,
            cleared_slot: true,
            event_42f150_arg: None,
            direct_return: true,
        }
    }
}

// ===========================================================================
// sub_511D90 — per-slot race-clock predicate
// ===========================================================================
//
//   BOOL f(int a1) {
//       return *(int*)0x853B5C - *(int*)0x853B64
//              - *(int*)(0x8294D0 + 144*a1)
//            > *(int*)(0x8294D8 + 144*a1);
//   }
//
// 144 = 36 dwords per row (36*a1); row[0] is at 0x8294D0, row[2] at
// 0x8294D8 (because 0x8294D8 = 0x8294D0 + 8).  Both the subtraction and
// the comparison are 32-bit signed (`sub`, `cmp`, `jle`).  `0x853B5C` is
// the live sim tick and `0x853B64` the green-light tick: in pairfinal they
// equal the `race.sim_tick` / `race.start_tick` scalars (559 / 512).

pub fn r602af_511d90(tick_853b5c: i32, start_853b64: i32, row0: i32, row2: i32) -> bool {
    tick_853b5c.wrapping_sub(start_853b64).wrapping_sub(row0) > row2
}

// ===========================================================================
// sub_4C18C0 — planar/local forward speed selector and abs scale
// ===========================================================================
//
//   if (*(u32*)0x661A70 <= *(u32*)0x7C4D24)   v1 = *(f32*)(a1 + 0x19c);
//   else                                      v1 = *(f32*)(a1 + 0x43c);
//   if (v1 < 0.0f) clear the sign bit;        // x87 fcomp/fnstsw/sahf/jbe
//   return (float)(v3 * *(f32*)0x598C68);     // bits 0x400F5C29 = 2.24f
//
// +0x19c is `planar_speed` (sqrt(vx^2+vz^2)), +0x43c is
// `local_velocity_forward` (both in docs/memory_symbols.yaml).  The compare
// is signed dword (`cmp edx,[7c4d24]; jle`).  -0.0 does NOT take the sign
// clear (it compares equal to +0.0), which the Rust `< 0.0` reproduces.

pub fn r602af_4c18c0(g_661a70: i32, g_7c4d24: i32, f19c_bits: u32, f43c_bits: u32) -> u32 {
    let src = if g_661a70 <= g_7c4d24 {
        f19c_bits
    } else {
        f43c_bits
    };
    let flags = f32::from_bits(src);
    let abs_bits = if flags < 0.0 { src & 0x7FFF_FFFF } else { src };
    (f32::from_bits(abs_bits) * f32::from_bits(R602AF_4C18C0_CONST_598C68_BITS)).to_bits()
}

// ===========================================================================
// sub_419880 — road-normal condition and race-reset trigger
// ===========================================================================
//
//   if (*(u16*)(a1 + 0x1a4) == 0 && *(f32*)(a1 + 0x80) > *(f64*)0x591ED8) {
//       *(u32*)(a1 + 0x5d8) = 0;
//       sub_4FF580(a1);            // clears gears/accelerations/velocities
//       *(u8*)(a1 + 0x451) = 0xff; // brake_input
//       sub_4F39C0(a1);            // refresh orientation-derived state
//   }
//
// `dbl_591ED8` is 0x3FECCCCCCCCCCCCD = 0.9 exactly (f64).  The float is
// compared as f64 (`fcomp qword`), so an f32 exactly at 0.9 (0x3F666666,
// which is 0.899999976) does not fire; 0x3F666667 (0.90000004) does.
// +0x80 is `local_road_normal.y`, +0x451 is `brake_input`
// (docs/memory_symbols.yaml / docs/DUMP_COVERAGE.md).  The two called
// helpers are side effects; the pure model only reports that they are due.

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct R602af419880Out {
    pub fired: bool,
    pub field_1496: u32,
    pub byte_1105: u8,
    pub call_4ff580: bool,
    pub call_4f39c0: bool,
}

pub fn r602af_419880(
    word_1a4: u16,
    f128_bits: u32,
    field_1496: u32,
    byte_1105: u8,
) -> R602af419880Out {
    let threshold = f64::from_bits(R602AF_419880_DBL_591ED8_BITS);
    let fired = word_1a4 == 0 && f64::from(f32::from_bits(f128_bits)) > threshold;
    if fired {
        R602af419880Out {
            fired: true,
            field_1496: 0,
            byte_1105: 0xFF,
            call_4ff580: true,
            call_4f39c0: true,
        }
    } else {
        R602af419880Out {
            fired: false,
            field_1496,
            byte_1105,
            call_4ff580: false,
            call_4f39c0: false,
        }
    }
}

// ===========================================================================
// sub_4B9170 — widget scroll/length selector
// ===========================================================================
//
//   if (*(u32*)0x729284 != 0) return (*(i32*)(a1 + 0x8c) >> 16) + 12;
//   if (*(u16*)(a1 + 0x5e) == 1) return (*(i32*)(a1 + 0x8c) >> 16) + 29;
//   return (*(i32*)(a1 + 0x94) >> 16) + 8;
//
// The object is one of the menu widgets whose `+0x44` dispatch slot is
// `sub_4BC880` (written by `sub_47F730` from `dword_7266C8[i]`; the active
// list is empty in these captures, but the widget pool itself is alive).
// A sparse-dump scan for the literal 0x004BC880 finds 41 candidate objects
// in six dumps and 24 in the dialog dump; their byte `+8` is 0x40 and the
// word `+0x5e` takes values 0..5.  All their dword `+0x8c` and `+0x94`
// fields are zero, so the arithmetic result is the additive constant.

pub fn r602af_4b9170(mode_729284: u32, word_5e: u16, i32_8c: i32, i32_94: i32) -> i32 {
    if mode_729284 != 0 {
        (i32_8c >> 16).wrapping_add(12)
    } else if word_5e == 1 {
        (i32_8c >> 16).wrapping_add(29)
    } else {
        (i32_94 >> 16).wrapping_add(8)
    }
}

// ===========================================================================
// sub_4EDBF0 — texture allocation dispatcher
// ===========================================================================
//
//   v5 = sub_4EDBA0();
//   if (*(fn**)0x823C8C != NULL)
//       return (*(fn**)0x823C8C)(a1, a2, v5, 0, 0);
//   return (*(fn**)0x9E8008)(a1, a2, v5, 0, 0);
//
// `sub_4EDBA0` calls `_THRASH_about@0` (dword_9E801C), takes descriptor
// `+0x30` (the 34-entry texture format support table), returns 3 when
// `*(u8*)(table + 0xc) & 1` (format 3 = R5G5B5) else 7 (A4R4G4B4; it
// complains when `+(table+0x1c)&1 == 0`).  In all seven dumps both flag
// bytes are 1, so v5 = 3.  `dword_823C8C` is 0x4690D0, a thunk that
// forwards the same five stack args to `dword_9E8008`, which points at
// vulkana.dll's `_THRASH_talloc@20` (RVA 0x71A60 / 0x721D0 / 0x717D0).

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct R602af4edbf0Plan {
    pub target: u32,
    pub args: [u32; 5],
}

/// `sub_4EDBA0`: (return value, whether the "cannot support" message fires).
pub fn r602af_4edba0(fmt_byte_0c: u8, fmt_byte_1c: u8) -> (u32, bool) {
    if fmt_byte_0c & 1 != 0 {
        (3, false)
    } else {
        (7, fmt_byte_1c & 1 == 0)
    }
}

pub fn r602af_4edbf0_plan(
    a1: u32,
    a2: u32,
    v5: u32,
    hook_823c8c: u32,
    default_9e8008: u32,
) -> R602af4edbf0Plan {
    let target = if hook_823c8c != 0 {
        hook_823c8c
    } else {
        default_9e8008
    };
    R602af4edbf0Plan {
        target,
        args: [a1, a2, v5, 0, 0],
    }
}

// ===========================================================================
// sub_505400 — Trophy record lookup and currency formatter
// ===========================================================================
//
//   v4 = sub_451890(*(u32*)0x7C4B80, v3 /* 10 dwords */, (int)this);
//   if (v4 == 0) return sprintf_(0x68BFA0, "---");
//   v2 = (float)(*(f32*)(v3 + 5*4) - (double)*(i32*)0x8288B4);
//   return sub_49F820(0x68BFA0, v2);   // currency mode 0 -> "$%0.0f"
//
// `sub_451890` passes class 0 (Trophy.CDB, 40-byte records) to
// `sub_4536F0`; `sub_451570` sets the record cursor to 1 before the first
// read, so record 0 is skipped.  Round596 batch N verified that scan
// against the same 172-byte dump image: record0 dword0=5, records 1..3 are
// all zero.  With key `0x7C4B80` = 1 no record matches -> the `"---"`
// branch.  `this` (ECX) is not read by `sub_4515A0`/`sub_451570`, so its
// caller-dependent value cannot change the result.  `0x68BFA0` is empty
// in the snapshots, so the write itself was not observed there.

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum R602af505400Out {
    NoRecord {
        text: &'static str,
        len: u32,
    },
    Matched {
        delta_bits: u32,
        text: String,
        len: u32,
    },
}

/// Scan full `record_size`-byte records from index 1 for `record[0] == key`.
pub fn r602af_505400_scan(key: u32, image: &[u8], record_size: usize) -> Option<usize> {
    if record_size < 4 {
        return None;
    }
    let mut index = 1usize;
    loop {
        let offset = index.checked_mul(record_size)?;
        if offset + record_size > image.len() {
            return None;
        }
        let word = u32::from_le_bytes(image[offset..offset + 4].try_into().unwrap());
        if word == key {
            return Some(index);
        }
        index += 1;
    }
}

/// Full sub_505400 result for currency mode `dword_7C3C10 == 0` (all dumps).
pub fn r602af_505400_eval(
    key_7c4b80: u32,
    image: &[u8],
    record_size: usize,
    remaining_8288b4: i32,
) -> R602af505400Out {
    let Some(index) = r602af_505400_scan(key_7c4b80, image, record_size) else {
        return R602af505400Out::NoRecord {
            text: "---",
            len: 3,
        };
    };
    let base = index * record_size;
    let fifth = u32::from_le_bytes(image[base + 20..base + 24].try_into().unwrap());
    // x87: fild i32; fsubr m32fp (f32 - integer); fstp f32 -> stack argument.
    let delta = (f64::from(f32::from_bits(fifth)) - f64::from(remaining_8288b4)) as f32;
    let text = format!("${:.0}", delta);
    let len = text.len() as u32;
    R602af505400Out::Matched {
        delta_bits: delta.to_bits(),
        text,
        len,
    }
}

// ===========================================================================
// sub_490290 — menu help-string activation
// ===========================================================================
//
//   sub_4902F0();                       // dword_729450 = 0
//   v1 = sub_490430();                  // 1 if byte_726C10 != 0, else table test
//   if (v1 == 0) {
//       v1 = sub_480190();              // returns byte_726C10
//       if ((u8)v1 == 0) {
//           LOBYTE(v1) = (u8)a1;
//           dword_729450 = (int)a1;
//           if (a1 != NULL) {
//               if (*a1 != 0) {
//                   dword_72944C = dword_9E6D54 + 100;
//                   LOBYTE(v1) = (u8)(dword_9E6D54 + 100);
//               } else dword_729450 = 0;
//           }
//       }
//   }
//   return (char)v1;
//
// `sub_491030` returns -1 when the menu object's word +0x1a (offset 26) is
// 100, otherwise (i32@+22>>16)+(i32@+24>>16).  `sub_490430` then reads the
// 280-byte order table at 0x68DB34 (`field+8 & 0x20`, field 22/23/24/30).
// In the dumps byte_726C10=0 and word+0x1a=100 for all seven captures, so
// the gate is false and the body can run.  The callers guard themselves on
// the same word == 100 sentinel and skip the call; evaluating their index
// formula gives 100 (141 in the dialog dump) whose record +0x14 string
// pointer is NULL, so the synthetic evaluation of the body uses a1=NULL.

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct R602af490290Out {
    pub active_729450: u32,
    pub expiry_72944c: u32,
    pub ret_low: u8,
    pub wrote_expiry: bool,
}

/// `sub_491030` with the three menu fields it reads.
pub fn r602af_491030(word_26: u16, i32_22: i32, i32_24: i32) -> i32 {
    if word_26 == 100 {
        -1
    } else {
        (i32_22 >> 16).wrapping_add(i32_24 >> 16)
    }
}

/// `sub_490430`: byte_726C10 != 0 short-circuits true; otherwise a valid
/// index and the 0x68DB34 record's `(field+8 & 0x20)` and type test.
pub fn r602af_490430(
    gate_byte_726c10: u8,
    v491030: i32,
    record_field_08: u32,
    record_field_00: u32,
) -> bool {
    if gate_byte_726c10 != 0 {
        return true;
    }
    v491030 != -1 && (record_field_08 & 0x20) != 0 && matches!(record_field_00, 22 | 30 | 23 | 24)
}

pub fn r602af_490290(
    gate_490430_nonzero: bool,
    a1: u32,
    a1_first_byte: u8,
    now_9e6d54: u32,
    expiry_in: u32,
) -> R602af490290Out {
    // sub_4902F0() is the first call and clears dword_729450.
    if gate_490430_nonzero {
        return R602af490290Out {
            active_729450: 0,
            expiry_72944c: expiry_in,
            ret_low: 1,
            wrote_expiry: false,
        };
    }
    if a1 == 0 {
        return R602af490290Out {
            active_729450: 0,
            expiry_72944c: expiry_in,
            ret_low: 0,
            wrote_expiry: false,
        };
    }
    if a1_first_byte != 0 {
        let expiry = now_9e6d54.wrapping_add(100);
        R602af490290Out {
            active_729450: a1,
            expiry_72944c: expiry,
            ret_low: expiry as u8,
            wrote_expiry: true,
        }
    } else {
        R602af490290Out {
            active_729450: 0,
            expiry_72944c: expiry_in,
            ret_low: a1 as u8,
            wrote_expiry: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r602af_code_hashes_pin_the_same_eight_bodies_in_all_seven_dumps() {
        assert_eq!(r602af_fnv1a64(&R602AF_401B30_CODE), R602AF_401B30_FNV1A64);
        assert_eq!(r602af_fnv1a64(&R602AF_511D90_CODE), R602AF_511D90_FNV1A64);
        assert_eq!(r602af_fnv1a64(&R602AF_4C18C0_CODE), R602AF_4C18C0_FNV1A64);
        assert_eq!(r602af_fnv1a64(&R602AF_419880_CODE), R602AF_419880_FNV1A64);
        assert_eq!(r602af_fnv1a64(&R602AF_4B9170_CODE), R602AF_4B9170_FNV1A64);
        assert_eq!(r602af_fnv1a64(&R602AF_4EDBF0_CODE), R602AF_4EDBF0_FNV1A64);
        assert_eq!(r602af_fnv1a64(&R602AF_505400_CODE), R602AF_505400_FNV1A64);
        assert_eq!(r602af_fnv1a64(&R602AF_490290_CODE), R602AF_490290_FNV1A64);
        // Instruction signatures read straight from the dumps.
        assert_eq!(&R602AF_401B30_CODE[..4], &[0x52, 0x55, 0x89, 0xE5]);
        assert_eq!(&R602AF_511D90_CODE[..4], &[0x51, 0x52, 0x55, 0x89]);
        assert_eq!(&R602AF_4C18C0_CODE[..4], &[0x52, 0x55, 0x89, 0xE5]);
        assert_eq!(&R602AF_419880_CODE[..2], &[0x55, 0x89]);
        assert_eq!(&R602AF_4B9170_CODE[..3], &[0x55, 0x89, 0xE5]);
        assert_eq!(&R602AF_4EDBF0_CODE[..3], &[0x51, 0x55, 0x89]);
        assert_eq!(&R602AF_505400_CODE[..3], &[0x52, 0x55, 0x89]);
        assert_eq!(&R602AF_490290_CODE[..3], &[0x51, 0x55, 0x89]);
        // `dword_823C8C` thunk body (0x4690D0) is the same 44 bytes.
        assert_eq!(R602AF_4EDBF0_WRAPPER_4690D0_FNV1A64, 0x56C1_B1FE_149A_D3E1);
    }

    #[test]
    fn r602af_401b30_dump_racer_slots_are_inactive_and_early_exit_is_zero() {
        for d in 0..7 {
            for r in 0..8 {
                let index = R602AF_401B30_RACER_INDEX[d][r];
                let flags = R602AF_401B30_RACER_FLAGS_6C5[d][r];
                let word = R602AF_401B30_RACER_WORD_6C4[d][r];
                // The only dword the function reads to pick the slot.
                assert_eq!(index, 0, "dump {d} racer {r}");
                assert_eq!(flags, 0, "dump {d} racer {r} flags_6c5");
                assert_eq!(word, 0, "dump {d} racer {r} word_6c4");
                let slot = R602AF_401B30_TABLE_ENTRY0_DWORDS[d][index as usize];
                let out = r602af_401b30(
                    0x661D98,
                    index,
                    slot != 0,
                    flags,
                    R602AF_401B30_CURRENT_661D08[d],
                );
                assert_eq!(out.value, 0);
                assert_eq!(out.flags_6c5, flags);
                assert!(!out.cleared_slot);
                assert_eq!(out.event_42f150_arg, None);
                assert!(out.direct_return);
            }
            // All 8 slots × 20 dwords of 0x87F364 are zero in every dump.
            assert_eq!(R602AF_401B30_TABLE_NONZERO_DWORDS[d], 0);
            assert_eq!(R602AF_401B30_TABLE_ENTRY0_DWORDS[d], [0u32; 8], "dump {d}");
        }
        // dword_661D08 is racer0 in six dumps, NULL only in the dialog dump.
        assert_eq!(
            R602AF_401B30_CURRENT_661D08,
            [0x661D98, 0x661D98, 0x661D98, 0x661D98, 0x661D98, 0, 0x661D98]
        );
        // Non-zero slot branch is only known from the decompiled body.
        let out = r602af_401b30(0x1234_5678, 2, true, 0xFF, 0x661D98);
        assert_eq!(out.value, 0x1234_5678);
        assert_eq!(out.flags_6c5, 0xF7);
        assert!(out.cleared_slot);
        assert_eq!(out.event_42f150_arg, None);
        assert!(out.direct_return);
        let out = r602af_401b30(0x661D98, 2, true, 0xFF, 0x661D98);
        assert_eq!(out.flags_6c5, 0xF7);
        assert!(out.cleared_slot);
        assert_eq!(out.event_42f150_arg, Some(0x11));
        assert!(!out.direct_return);
        // Early exit returns 80*index without touching flags.
        let out = r602af_401b30(0x661D98, 3, false, 0xFF, 0x661D98);
        assert_eq!(out.value, 240);
        assert_eq!(out.flags_6c5, 0xFF);
    }

    /// Round 639 observed-state: in all seven dumps every one of the eight
    /// Racer records has index 0 and the 0x87F364 slot table is all zero, so
    /// the early `return 80*index` path is fully determined: value 0, no
    /// flag write, no 0x526D90 call, no 0x661D08 compare and no 0x42F150 call.
    #[test]
    fn r602af_401b30_observed_state_return_zero_no_writes() {
        for d in 0..7 {
            assert_eq!(R602AF_401B30_TABLE_NONZERO_DWORDS[d], 0, "dump {d}");
            assert_eq!(R602AF_401B30_TABLE_ENTRY0_DWORDS[d], [0u32; 8], "dump {d}");
            for r in 0..8 {
                let index = R602AF_401B30_RACER_INDEX[d][r];
                let flags = R602AF_401B30_RACER_FLAGS_6C5[d][r];
                assert_eq!(index, 0, "dump {d} racer {r}");
                assert_eq!(flags, 0, "dump {d} racer {r} flags_6c5");
                let out = r602af_401b30(0x661D98, index, false, flags, 0x661D98);
                assert_eq!(
                    out,
                    R602af401b30Out {
                        value: 0,
                        flags_6c5: flags,
                        cleared_slot: false,
                        event_42f150_arg: None,
                        direct_return: true,
                    },
                    "dump {d} racer {r}"
                );
            }
        }
        // 7 dumps * 8 records = 56 observed calls; all early-exit.
        assert_eq!(R602AF_401B30_RACER_INDEX.iter().flatten().count(), 56);
        assert!(R602AF_401B30_RACER_INDEX.iter().flatten().all(|&i| i == 0));
    }

    #[test]
    fn r602af_511d90_dump_ticks_and_rows_match_all_predicates() {
        assert_eq!(R602AF_511D90_TICK_853B5C, [559, 466, 468, 669, 674, 0, 470]);
        assert_eq!(
            R602AF_511D90_START_853B64,
            [512, 512, 512, 512, 512, 0, 512]
        );
        // pairfinal and gstate_frame1435 state.json scalars agree with the
        // tick globals (the latter is a third, non-dump-array snapshot).
        assert_eq!(R602AF_511D90_STATE_JSON_TICKS[0], [559, 512]);
        assert_eq!(R602AF_511D90_STATE_JSON_TICKS[1], [452, 512]);
        assert_eq!(
            [R602AF_511D90_TICK_853B5C[0], R602AF_511D90_START_853B64[0]],
            R602AF_511D90_STATE_JSON_TICKS[0]
        );
        for d in 0..7 {
            for s in 0..16 {
                let got = r602af_511d90(
                    R602AF_511D90_TICK_853B5C[d] as i32,
                    R602AF_511D90_START_853B64[d] as i32,
                    R602AF_511D90_D0_8294D0[d][s] as i32,
                    R602AF_511D90_D2_8294D8[d][s] as i32,
                );
                assert_eq!(got, R602AF_511D90_EXPECTED[d][s], "dump {d} slot {s}");
            }
        }
        assert_eq!(
            R602AF_511D90_EXPECTED,
            [
                [true; 16],
                [false; 16],
                [false; 16],
                [true; 16],
                [true; 16],
                [false; 16],
                [false; 16]
            ]
        );
        assert_eq!(R602AF_511D90_D0_8294D0, [[0u32; 16]; 7]);
        assert_eq!(R602AF_511D90_D2_8294D8, [[0u32; 16]; 7]);
        // Slots 0 and 1 carry the 33 / 32 non-zero dwords of the per-slot row,
        // so `a1` is a genuine row index 0 or 1 in the dumps; others are empty.
        assert_eq!(R602AF_511D90_ROW_NONZERO_COUNTS[0][0], 33);
        assert_eq!(R602AF_511D90_ROW_NONZERO_COUNTS[0][1], 32);
        assert_eq!(&R602AF_511D90_ROW_NONZERO_COUNTS[0][2..], &[0u32; 14]);
        // gstate_frame1435_state.json: 452-512 = -60 -> false with zero row.
        assert!(!r602af_511d90(452, 512, 0, 0));
        // Strict > boundary and signed negatives.
        assert!(!r602af_511d90(100, 20, 5, 75));
        assert!(r602af_511d90(100, 20, 5, 74));
        assert!(r602af_511d90(0, 10, 0, -11));
        assert!(!r602af_511d90(0, 10, 0, -10));
        assert!(!r602af_511d90(466, 512, 0, 0));
        assert!(r602af_511d90(559, 512, 0, 0));
    }

    #[test]
    fn r602af_4c18c0_dump_race_flag_selects_f43c_and_dialog_selects_f19c() {
        assert_eq!(R602AF_4C18C0_G_661A70, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(R602AF_4C18C0_G_7C4D24, [0; 7]);
        assert_eq!(R602AF_4C18C0_CONST_598C68_BITS, 0x400F_5C29);
        assert_eq!(f32::from_bits(R602AF_4C18C0_CONST_598C68_BITS), 2.24f32);
        assert_eq!(R602AF_4C18C0_F19C_BITS[0][0], 0x3E20_91F7);
        assert_eq!(R602AF_4C18C0_F43C_BITS[0][0], 0x3E21_28D2);
        assert_eq!(R602AF_4C18C0_F19C_BITS[3][1], 0x41B0_3AC5);
        assert_eq!(R602AF_4C18C0_F43C_BITS[3][1], 0x41B0_C210);
        for d in 0..7 {
            let dialog_global = R602AF_4C18C0_G_661A70[d] <= R602AF_4C18C0_G_7C4D24[d];
            for r in 0..8 {
                let got = r602af_4c18c0(
                    R602AF_4C18C0_G_661A70[d] as i32,
                    R602AF_4C18C0_G_7C4D24[d] as i32,
                    R602AF_4C18C0_F19C_BITS[d][r],
                    R602AF_4C18C0_F43C_BITS[d][r],
                );
                assert_eq!(got, R602AF_4C18C0_OUT_BITS[d][r], "dump {d} racer {r} bits");
                let src = if dialog_global {
                    R602AF_4C18C0_F19C_BITS[d][r]
                } else {
                    R602AF_4C18C0_F43C_BITS[d][r]
                };
                // Error bound: exactly the correctly-rounded 1-ulp f32 product.
                let want = f32::from_bits(src).abs() * 2.24f32;
                assert_eq!(f32::from_bits(got).to_bits(), want.to_bits());
            }
        }
        // nonzero speed samples exist in three dumps; gstatecheck* and pause
        // carry zero planar/local speeds (and dialog is not racing).
        assert!(R602AF_4C18C0_F43C_BITS[0].iter().any(|&b| b != 0));
        assert!(R602AF_4C18C0_F43C_BITS[3].iter().any(|&b| b != 0));
        assert!(R602AF_4C18C0_F43C_BITS[4].iter().any(|&b| b != 0));
        assert_eq!(R602AF_4C18C0_F43C_BITS[1], [0u32; 8]);
        assert_eq!(R602AF_4C18C0_F43C_BITS[2], [0u32; 8]);
        assert_eq!(R602AF_4C18C0_F43C_BITS[6], [0u32; 8]);
        // Branch edges (synthetic operands): signed `<=` selects f19c, and
        // the negative-sign flip does not touch -0.0.
        assert_eq!(
            r602af_4c18c0(0, 0, (-1.0f32).to_bits(), (2.0f32).to_bits()),
            (2.24f32).to_bits()
        );
        assert_eq!(
            r602af_4c18c0(1, 0, (1.0f32).to_bits(), (-2.0f32).to_bits()),
            (2.0f32 * 2.24f32).to_bits()
        );
        assert_eq!(
            r602af_4c18c0(1, 0, 0, (-0.0f32).to_bits()),
            (-0.0f32).to_bits()
        );
        assert_eq!(
            r602af_4c18c0(0, -1, (1.0f32).to_bits(), (2.0f32).to_bits()),
            (2.0f32 * 2.24f32).to_bits()
        );
    }

    #[test]
    fn r602af_419880_dump_road_normal_threshold_and_observe_ff_witnesses() {
        assert_eq!(R602AF_419880_DBL_591ED8_BITS, 0x3FEC_CCCC_CCCC_CCCD);
        assert_eq!(f64::from_bits(R602AF_419880_DBL_591ED8_BITS), 0.9f64);
        assert_eq!(R602AF_419880_WORD_1A4, [[0u16; 8]; 7]);
        assert_eq!(R602AF_419880_FIELD1496, [[0u32; 8]; 7]);
        // f32 values in the 7 dumps: ~0.9999 (three race dumps), 1.0
        // (gstatecheck, gstatecheck2, pause), 0.0 (dialog).
        assert_eq!(R602AF_419880_F128_BITS[0][0], 0x3F7F_FAB4);
        assert_eq!(R602AF_419880_F128_BITS[1][0], 0x3F80_0000);
        assert_eq!(R602AF_419880_F128_BITS[5][0], 0x0000_0000);
        let mut fired = 0usize;
        for d in 0..7 {
            for r in 0..8 {
                let out = r602af_419880(
                    R602AF_419880_WORD_1A4[d][r],
                    R602AF_419880_F128_BITS[d][r],
                    R602AF_419880_FIELD1496[d][r],
                    R602AF_419880_BYTE1105[d][r],
                );
                assert_eq!(out.fired, R602AF_419880_FIRED[d][r], "dump {d} racer {r}");
                assert_eq!(
                    out.byte_1105, R602AF_419880_PREDICTED_BYTE1105[d][r],
                    "dump {d} racer {r}"
                );
                if out.fired {
                    fired += 1;
                    assert_eq!(out.field_1496, 0);
                    assert_eq!(out.byte_1105, 0xFF);
                    assert!(out.call_4ff580 && out.call_4f39c0);
                } else {
                    assert_eq!(out.field_1496, R602AF_419880_FIELD1496[d][r]);
                    assert_eq!(out.byte_1105, R602AF_419880_BYTE1105[d][r]);
                    assert!(!out.call_4ff580 && !out.call_4f39c0);
                }
            }
        }
        assert_eq!(fired, 48);
        assert!(R602AF_419880_FIRED[0].iter().all(|&x| x));
        assert!(R602AF_419880_FIRED[5].iter().all(|&x| !x));
        // Observed 0xFF byte witnesses: gstatecheck, gstatecheck2, pause
        // racer 0; in all three the model fires and predicts 0xFF.
        for (i, w) in R602AF_419880_FF_WITNESSES.iter().enumerate() {
            let d = w[0] as usize;
            let r = w[1] as usize;
            assert_eq!(R602AF_419880_BYTE1105[d][r], 0xFF, "witness {i}");
            assert!(R602AF_419880_FIRED[d][r]);
            assert_eq!(R602AF_419880_PREDICTED_BYTE1105[d][r], 0xFF);
            assert_eq!(R602AF_419880_FIELD1496[d][r], 0);
        }
        // 0.9 is compared as f64 against the widened f32: 0x3F666666 is
        // 0.899999976 -> false; the next f32 0x3F666667 -> true.
        assert_eq!(0.9f32.to_bits(), 0x3F66_6666);
        assert!(!r602af_419880(0, 0x3F66_6666, 7, 3).fired);
        assert!(r602af_419880(0, 0x3F66_6667, 7, 3).fired);
        assert!(!r602af_419880(1, 1.0f32.to_bits(), 7, 3).fired);
        let out = r602af_419880(0, 1.0f32.to_bits(), 7, 3);
        assert_eq!((out.field_1496, out.byte_1105), (0, 0xFF));
        let out = r602af_419880(0, 0.0f32.to_bits(), 7, 3);
        assert_eq!((out.field_1496, out.byte_1105), (7, 3));
    }

    #[test]
    fn r602af_4b9170_dump_widget_scan_hits_all_three_branches() {
        assert_eq!(R602AF_4B9170_MODE_729284, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(R602AF_4B9170_OBJECT_COUNT, [41, 41, 41, 41, 41, 24, 41]);
        assert_eq!(R602AF_4B9170_TYPE1_COUNT, [2, 2, 2, 2, 2, 2, 2]);
        assert_eq!(R602AF_4B9170_HIST_WORD5E[0], [11, 2, 16, 10, 0, 2]);
        assert_eq!(R602AF_4B9170_HIST_WORD5E[5], [8, 2, 8, 5, 0, 1]);
        assert_eq!(R602AF_4B9170_HIST_WORD5E[1], R602AF_4B9170_HIST_WORD5E[0]);
        assert_eq!(R602AF_4B9170_HIST_WORD5E[6], R602AF_4B9170_HIST_WORD5E[0]);
        assert_eq!(
            R602AF_4B9170_RESULT_COUNTS,
            [
                [41, 0, 0],
                [41, 0, 0],
                [41, 0, 0],
                [41, 0, 0],
                [41, 0, 0],
                [0, 2, 22],
                [41, 0, 0]
            ]
        );
        assert_eq!(R602AF_4B9170_D8C_NONZERO_COUNT, [0; 7]);
        assert_eq!(R602AF_4B9170_D94_NONZERO_COUNT, [0; 7]);
        for d in 0..7 {
            let mut counts = [0u16; 3];
            for w in 0..6u16 {
                for _ in 0..R602AF_4B9170_HIST_WORD5E[d][w as usize] {
                    // The scan proved dword +0x8c and +0x94 are zero for every
                    // object in every dump.
                    let got = r602af_4b9170(R602AF_4B9170_MODE_729284[d], w, 0, 0);
                    match got {
                        12 => counts[0] += 1,
                        29 => counts[1] += 1,
                        8 => counts[2] += 1,
                        other => panic!("unexpected result {other}"),
                    }
                }
            }
            assert_eq!(counts, R602AF_4B9170_RESULT_COUNTS[d], "dump {d}");
        }
        // Only the six non-dialog dumps use the mode!=0 branch.
        assert_eq!(R602AF_4B9170_RESULT_COUNTS[5][0], 0);
        assert_eq!(R602AF_4B9170_RESULT_COUNTS[5][1], 2);
        // Synthetic arithmetic: arithmetic shift >>16 and constants.
        assert_eq!(r602af_4b9170(1, 0, 0x0003_0005, 0), 15);
        assert_eq!(r602af_4b9170(0, 1, 0x0003_0005, 0), 32);
        assert_eq!(r602af_4b9170(0, 2, 0, 0x0003_0000), 11);
        assert_eq!(r602af_4b9170(1, 1, -0x1_0000, 0), 11);
        assert_eq!(r602af_4b9170(0, 1, -0x1_0000, 0), 28);
        assert_eq!(r602af_4b9170(0, 5, 0, -0x2_0000), 6);
    }

    #[test]
    fn r602af_4edbf0_dump_about_flags_give_v5_three_and_talloc_dispatch() {
        assert_eq!(R602AF_4EDBF0_HOOK_823C8C, [0x0046_90D0; 7]);
        assert_eq!(R602AF_4EDBF0_DESC_SIGNATURE, 0x4433_4438);
        assert_eq!(R602AF_4EDBF0_DESC_SIZE, 208);
        assert_eq!(R602AF_4EDBF0_DESC_VERSION, 115);
        assert_eq!(R602AF_4EDBF0_DESC_CAPS, 0x121);
        assert_eq!(R602AF_4EDBF0_FMT_BYTE_0C, [1; 7]);
        assert_eq!(R602AF_4EDBF0_FMT_BYTE_1C, [1; 7]);
        assert_eq!(R602AF_4EDBF0_V5_4EDBA0, [3; 7]);
        assert_eq!(
            R602AF_4EDBF0_TALLOC_RVA,
            [0x71A60, 0x721D0, 0x721D0, 0x721D0, 0x721D0, 0x717D0, 0x717D0]
        );
        for d in 0..7 {
            // The stored function pointer is exactly module base + export RVA.
            assert_eq!(
                R602AF_4EDBF0_TALLOC_9E8008[d],
                R602AF_4EDBF0_VULKANA_BASE[d] + R602AF_4EDBF0_TALLOC_RVA[d]
            );
            assert!(R602AF_4EDBF0_ABOUT_9E801C[d] >= R602AF_4EDBF0_VULKANA_BASE[d]);
            let (v5, complain) =
                r602af_4edba0(R602AF_4EDBF0_FMT_BYTE_0C[d], R602AF_4EDBF0_FMT_BYTE_1C[d]);
            assert_eq!(v5, R602AF_4EDBF0_V5_4EDBA0[d]);
            assert!(!complain);
            let plan = r602af_4edbf0_plan(
                0x100,
                0x200,
                v5,
                R602AF_4EDBF0_HOOK_823C8C[d],
                R602AF_4EDBF0_TALLOC_9E8008[d],
            );
            assert_eq!(plan.target, 0x0046_90D0);
            assert_eq!(plan.args, [0x100, 0x200, 3, 0, 0]);
        }
        // Dump constant at the 0x4b6900 call site: EDX=EAX=0x100 -> talloc(256,256,3,0,0).
        let plan = r602af_4edbf0_plan(
            R602AF_4EDBF0_CALLER_4B6900_A1,
            R602AF_4EDBF0_CALLER_4B6900_A2,
            3,
            0x0046_90D0,
            0,
        );
        assert_eq!(plan.args, [0x100, 0x100, 3, 0, 0]);
        // Fallback path and the 3/7 selection edges (synthetic).
        let plan = r602af_4edbf0_plan(11, 22, 7, 0, 0x7129_1A60);
        assert_eq!(plan.target, 0x7129_1A60);
        assert_eq!(plan.args, [11, 22, 7, 0, 0]);
        assert_eq!(r602af_4edba0(0, 1), (7, false));
        assert_eq!(r602af_4edba0(0, 0), (7, true));
        assert_eq!(r602af_4edba0(1, 0), (3, false));
    }

    #[test]
    fn r602af_505400_dump_trophy_scan_misses_and_record_branch_formats() {
        assert_eq!(R602AF_505400_KEY_7C4B80, [1; 7]);
        assert_eq!(R602AF_505400_REMAINING_8288B4, [0; 7]);
        assert_eq!(R602AF_505400_CURRENCY_7C3C10, [0; 7]);
        assert_eq!(R602AF_505400_RECORD_SIZE_5B0734, [40; 7]);
        assert_eq!(R602AF_505400_BUFFER_68BFA0_FIRST4, [[0u8; 4]; 7]);
        assert_eq!(R602AF_505400_DASHES_59E04E, *b"---\0");
        assert_eq!(R602AF_505400_TROPHY_LEN, 172);
        assert_eq!(R602AF_505400_TROPHY_RECORD_DWORD0_FIRST4, [5, 0, 0, 0]);
        assert_eq!(R602AF_505400_TROPHY_RECORD1_DWORD5, 0);
        assert_eq!(
            r602af_fnv1a64(&R602AF_505400_TROPHY_BYTES),
            R602AF_505400_TROPHY_FNV1A64
        );
        // Records 1..3 are all-zero dword-0 rows, so key 1 never matches.
        for d in 0..7 {
            let hit = r602af_505400_scan(
                R602AF_505400_KEY_7C4B80[d],
                &R602AF_505400_TROPHY_BYTES,
                R602AF_505400_RECORD_SIZE_5B0734[d] as usize,
            );
            assert_eq!(hit, None);
            let out = r602af_505400_eval(
                R602AF_505400_KEY_7C4B80[d],
                &R602AF_505400_TROPHY_BYTES,
                R602AF_505400_RECORD_SIZE_5B0734[d] as usize,
                R602AF_505400_REMAINING_8288B4[d] as i32,
            );
            assert_eq!(
                out,
                R602af505400Out::NoRecord {
                    text: "---",
                    len: 3
                }
            );
            assert_eq!(R602AF_505400_EXPECTED_LEN[d], 3, "dump {d} sprintf return");
        }
        // Record 0 is deliberately skipped: key 5 is its dword 0.
        assert_eq!(r602af_505400_scan(5, &R602AF_505400_TROPHY_BYTES, 40), None);
        // Key 0 matches the zero record at index 1 (Round596 scan result).
        assert_eq!(
            r602af_505400_scan(0, &R602AF_505400_TROPHY_BYTES, 40),
            Some(1)
        );
        let out = r602af_505400_eval(0, &R602AF_505400_TROPHY_BYTES, 40, 0);
        assert_eq!(
            out,
            R602af505400Out::Matched {
                delta_bits: 0,
                text: "$0".to_string(),
                len: 2
            }
        );
        let out = r602af_505400_eval(0, &R602AF_505400_TROPHY_BYTES, 40, -5);
        assert_eq!(
            out,
            R602af505400Out::Matched {
                delta_bits: 5.0f32.to_bits(),
                text: "$5".to_string(),
                len: 2
            }
        );
        // Trailing partial record (12 bytes in the 172-byte image) is ignored.
        assert_eq!(
            r602af_505400_scan(0, &R602AF_505400_TROPHY_BYTES[..44], 40),
            None
        );
    }

    #[test]
    fn r602af_490290_dump_help_gate_and_dialog_string_branch() {
        assert_eq!(
            R602AF_490290_NOW_9E6D54,
            [4066, 3960, 3962, 4527, 4527, 2328, 5712]
        );
        assert_eq!(
            R602AF_490290_EXPIRY_72944C,
            [906, 883, 887, 884, 886, 2180, 3107]
        );
        assert_eq!(R602AF_490290_ACTIVE_729450, [0; 7]);
        assert_eq!(R602AF_490290_GATE_BYTE_726C10, [0; 7]);
        assert_eq!(R602AF_490290_MENU_WORD_26, [100; 7]);
        assert_eq!(R602AF_490290_MENU_WORD_28, [100; 7]);
        assert_eq!(
            R602AF_490290_COMPUTED_INDEX,
            [100, 100, 100, 100, 100, 141, 100]
        );
        assert_eq!(R602AF_490290_GATE_491030, [-1; 7]);
        assert_eq!(R602AF_490290_RECORD_STRING_PTR, [0; 7]);
        assert_eq!(R602AF_490290_EXPIRY_IS_NOW_PLUS_100, [false; 7]);
        for d in 0..7 {
            // sub_491030 uses menu fields +22/+24/+26.
            let v = r602af_491030(
                R602AF_490290_MENU_WORD_26[d],
                R602AF_490290_MENU_I32_22[d],
                R602AF_490290_MENU_I32_24[d],
            );
            assert_eq!(v, R602AF_490290_GATE_491030[d]);
            // Caller's index formula: (i32@+24>>16) + (i32@+22>>16).
            let idx = (R602AF_490290_MENU_I32_24[d] >> 16)
                .wrapping_add(R602AF_490290_MENU_I32_22[d] >> 16) as u32;
            assert_eq!(idx, R602AF_490290_COMPUTED_INDEX[d]);
            // Gate is false in all seven dumps (byte_726C10=0 and v=-1).
            let gate = r602af_490430(R602AF_490290_GATE_BYTE_726C10[d], v, 0, 4);
            assert!(!gate);
            // Call-site record +0x14 string pointer computed from that index
            // is NULL, so the body receives a1=NULL and changes nothing.
            let out = r602af_490290(
                gate,
                R602AF_490290_RECORD_STRING_PTR[d],
                0,
                R602AF_490290_NOW_9E6D54[d],
                R602AF_490290_EXPIRY_72944C[d],
            );
            assert_eq!(out.active_729450, R602AF_490290_ACTIVE_729450[d]);
            assert_eq!(out.expiry_72944c, R602AF_490290_EXPIRY_72944C[d]);
            assert_eq!(out.ret_low, 0);
            assert!(!out.wrote_expiry);
            // The dump's expiry was never (now+100) -> no live non-null call.
            assert_ne!(
                R602AF_490290_EXPIRY_72944C[d],
                R602AF_490290_NOW_9E6D54[d] + 100
            );
        }
        // Dialog record 0's help string pointer + first byte are live dump data.
        assert_eq!(R602AF_490290_DIALOG_HELP_STRING_PTR, 0x0321_53CA);
        assert_eq!(R602AF_490290_DIALOG_HELP_STRING_FIRST_BYTE, 0x43); // 'C'
        assert_eq!(R602AF_490290_DIALOG_EXPIRY_NOW_PLUS_100, 2428);
        assert_eq!(R602AF_490290_DIALOG_EXPIRY_LOWBYTE, 0x7C);
        let out = r602af_490290(
            false,
            R602AF_490290_DIALOG_HELP_STRING_PTR,
            R602AF_490290_DIALOG_HELP_STRING_FIRST_BYTE,
            2328,
            2180,
        );
        assert_eq!(out.active_729450, 0x0321_53CA);
        assert_eq!(out.expiry_72944c, 2428);
        assert_eq!(out.ret_low, 0x7C);
        assert!(out.wrote_expiry);
        // Empty first byte clears the active pointer, expiry unchanged.
        let out = r602af_490290(false, R602AF_490290_DIALOG_HELP_STRING_PTR, 0, 2328, 2180);
        assert_eq!(out.active_729450, 0);
        assert_eq!(out.expiry_72944c, 2180);
        assert_eq!(out.ret_low, 0xCA);
        assert!(!out.wrote_expiry);
        // Gate-true path only clears the active pointer.
        let out = r602af_490290(true, 0x1234, 0x41, 2328, 2180);
        assert_eq!(out.active_729450, 0);
        assert_eq!(out.expiry_72944c, 2180);
        assert_eq!(out.ret_low, 1);
        assert!(!out.wrote_expiry);
        // sub_490430 table test, on synthetic values.
        assert!(r602af_490430(1, -1, 0, 0));
        assert!(!r602af_490430(0, -1, 0x20, 22));
        assert!(r602af_490430(0, 3, 0x20, 22));
        assert!(r602af_490430(0, 3, 0x20, 30));
        assert!(!r602af_490430(0, 3, 0x20, 21));
        assert!(!r602af_490430(0, 3, 0x00, 22));
    }
}
