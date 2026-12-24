//! Round 595 Batch E: dump-numeric alignment of eight high-caller
//! `analysis_only` functions.
//!
//! Evidence is limited to the decompiled sources (`re/decompiled/all/<EA>_<name>.c`)
//! and the five sparse full-process captures (`pairfinal` tick 559,
//! `gstatecheck`, `gstatecheck2`, `inputlive`, `inputlive2`) plus the
//! read-only PE on disk where a dump code page was modified at runtime.
//! No reference image / MAE / SSIM is used.
//!
//! | function | EA | status | dump observation (same in all five dumps unless noted) |
//! |---|---|---|---|
//! | `nullsub_3` | 0x00560B04 | verified | code byte `0xC3`; thread-vtable at 0x5C5F4C holds 0x560B04 13 times |
//! | `sub_560AFC` | 0x00560AFC | verified | `mov eax,[0x9EED3C]; lea eax,[eax]` falls into the `ret`; lpTlsValue=0x0019FE68; vtable[0]=0x560AFC |
//! | `sub_4BC770` | 0x004BC770 | verified (default branch observed) | jump table index 2 -> 0x4BC798, all others -> 0x4BC7AF; two live widgets and 13 menu records have u16@+0x5e != 2 |
//! | `sub_52F670` | 0x0052F670 | verified | (int)(4.5f*65536f)=294912; ctx+196/+200=0x40900000; ctx+96/+100=0xFFC0C0C0; text entry 2=(0xFFC0C0C0,0x48000,0) |
//! | `sub_4132E0` | 0x004132E0 | verified (gate-closed branch observed) | 0x7C4CE4=0 => sub_41D590()=0 => false; 0x7C3C10=0 |
//! | `sub_413DA0` | 0x00413DA0 | partial | 0x5CCE24=0 => ids 3/11; RNG state words differ per dump; 0x5CCB94=0 so no call outcome is retained |
//! | `sub_487C50` | 0x00487C50 | verified | `mov eax,[eax+0x84]`; menu records +0x84=[0,0,0x495810,0x495210,0,...]; live widgets +0x84=0 |
//! | `sub_54CA30` | 0x0054CA30 | verified | clears EAX then falls to sub_54CA40(NULL); dumped 0x5C4470[0x38] exactly equals zero + 5C44C4(3B) + 5C44D8(dword) |
//!
//! The Python driver `build/recon/agent_round595/batch_e/verify_dump_align595_e.py`
//! re-reads every number below from the dumps; the unit tests inline the same
//! dump-observed words because the sparse images are not available to CI.

#![allow(dead_code)]

/// The five sparse captures, in the order used by all `R595_FIVE_*` arrays.
pub const R595_DUMP_NAMES: [&str; 5] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
];

// ===========================================================================
// 1. nullsub_3 @ 0x00560B04 — one-byte no-op (`ret`), thread-vtable filler
// ===========================================================================

/// Dumped code byte at 0x00560B04 (`ret`), identical in all five dumps.
pub const R595_560B04_CODE: [u8; 1] = [0xC3];

/// The first 18 dwords of the CRT thread vtable at 0x005C5F4C, identical in
/// all five dumps.  Slot 0 is `lpTlsValue` getter `sub_560AFC`; 13 slots hold
/// `nullsub_3` (0x560B04).
pub const R595_5C5F4C_VTABLE: [u32; 18] = [
    0x0056_0AFC,
    0x0056_0B04,
    0x0056_0B04,
    0x0056_0B08,
    0x0056_0B10,
    0x0056_0B04,
    0x0056_0B04,
    0x0056_0B04,
    0x0056_0B04,
    0x0056_0B04,
    0x0056_0B04,
    0x0056_0B04,
    0x0056_0B04,
    0x0056_0B04,
    0x0056_0B04,
    0x0056_0B04,
    0x0058_1648,
    0x0058_1690,
];

/// How many of the first 18 vtable slots equal 0x00560B04 in every dump.
pub const R595_560B04_REF_COUNT: usize = 13;
/// How many of the first 18 vtable slots equal 0x00560AFC in every dump.
pub const R595_560AFC_REF_COUNT: usize = 1;

/// `nullsub_3` is a no-op: one `ret` byte, no argument or global access.
pub fn r595_nullsub3() {}

/// Count function-pointer slots equal to `ea` in a dumped reference table.
pub fn r595_ref_count(table: &[u32], ea: u32) -> usize {
    table.iter().filter(|&&x| x == ea).count()
}

// ===========================================================================
// 2. sub_560AFC @ 0x00560AFC — thread-local data block getter
// ===========================================================================

/// 8-byte body at 0x00560AFC, followed by the `ret` at 0x00560B04.
/// `a1 3c ed 9e 00` = mov eax,[0x9EED3C]; `8d 40 00` = lea eax,[eax].
pub const R595_560AFC_CODE: [u8; 8] = [0xA1, 0x3C, 0xED, 0x9E, 0x00, 0x8D, 0x40, 0x00];
/// The fall-through `ret` byte at 0x00560B04.
pub const R595_560AFC_FALLTHROUGH_RET: u8 = 0xC3;

/// `dword_9EED3C` (IDA name `lpTlsValue`) in the five dumps.
pub const R595_FIVE_9EED3C_LP_TLS_VALUE: [u32; 5] = [0x0019_FE68; 5];
/// First dword of the TLS block at 0x0019FE68 in the five dumps (0xA3000; then 1, 2).
pub const R595_FIVE_TLS_BLOCK_FIRST_WORD: [u32; 5] = [0x000A_3000; 5];

/// `initrandnext_` at 0x0054CFE0 (10 bytes, all five dumps): call
/// dword ptr [0x5C5F4C]; add eax,0x0C; ret.  Its caller feeds the TLS block to
/// the C runtime's thread-data accessors.
pub const R595_54CFE0_CALLER_BYTES: [u8; 10] =
    [0xFF, 0x15, 0x4C, 0x5F, 0x5C, 0x00, 0x83, 0xC0, 0x0C, 0xC3];

/// `sub_560AFC` returns the dumped global `lpTlsValue` unchanged.
pub fn r595_560afc_lp_tls(lp_tls_value: u32) -> u32 {
    lp_tls_value
}

/// The absolute32 operand of `mov eax, [imm32]` in the dumped code bytes.
pub fn r595_560afc_global_ea(code: &[u8; 8]) -> u32 {
    assert_eq!(code[0], 0xA1);
    u32::from_le_bytes([code[1], code[2], code[3], code[4]])
}

// ===========================================================================
// 3. sub_4BC770 @ 0x004BC770 — widget draw dispatch on u16@+0x5e
// ===========================================================================

/// 88-byte body at 0x004BC770 (all five dumps identical).
pub const R595_4BC770_CODE: [u8; 88] = [
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B,
    0x45, 0xFC, 0x66, 0x8B, 0x40, 0x5E, 0x66, 0x3D, 0x05, 0x00, 0x77, 0x23, 0x25, 0xFF, 0xFF, 0x00,
    0x00, 0xFF, 0x24, 0x85, 0x4C, 0xC7, 0x4B, 0x00, 0x8B, 0x45, 0x0C, 0x50, 0xD9, 0x45, 0x08, 0x83,
    0xEC, 0x04, 0xD9, 0x1C, 0x24, 0x8B, 0x45, 0xFC, 0xE8, 0xA3, 0xE6, 0xFF, 0xFF, 0xEB, 0x13, 0x6A,
    0x00, 0xD9, 0x45, 0x08, 0x83, 0xEC, 0x04, 0xD9, 0x1C, 0x24, 0x8B, 0x45, 0xFC, 0xE8, 0xCE, 0xCB,
    0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0xC2, 0x08, 0x00,
];

/// 6-entry jump table at 0x004BC74C (all five dumps identical).
pub const R595_4BC770_JUMP_TABLE: [u32; 6] = [
    0x004B_C7AF,
    0x004B_C7AF,
    0x004B_C798,
    0x004B_C7AF,
    0x004B_C7AF,
    0x004B_C7AF,
];
/// Out-of-range / non-2 default target (push 0; ... call sub_4B9390).
pub const R595_4BC770_DEFAULT_TARGET: u32 = 0x004B_C7AF;
/// Only index 2 (u16@+0x5e == 2) target (keeps a3: ... call sub_4BAE50).
pub const R595_4BC770_CASE2_TARGET: u32 = 0x004B_C798;

/// u16@+0x5e for the 13 live records at 0x68DB34+280*i, per dump.
pub const R595_FIVE_WIDGET_KINDS: [[u16; 13]; 5] = [
    [
        0, 1466, 1466, 1466, 1466, 1466, 1466, 1466, 1466, 1466, 1466, 1466, 0,
    ],
    [0, 801, 801, 801, 801, 801, 801, 801, 801, 801, 801, 801, 0],
    [0, 812, 812, 812, 812, 812, 812, 812, 812, 812, 812, 812, 0],
    [0, 803, 803, 803, 803, 803, 803, 803, 803, 803, 803, 803, 0],
    [0, 801, 801, 801, 801, 801, 801, 801, 801, 801, 801, 801, 0],
];

/// `dword_5B76E0` -> 0x694E0C and `dword_5B76C4` -> 0x694CF4 in every dump.
pub const R595_LIVE_WIDGET_PTRS: [u32; 2] = [0x0069_4E0C, 0x0069_4CF4];
/// u16@+0x5e of those two live widget records in every dump (~3, not 2).
pub const R595_FIVE_LIVE_WIDGET_KINDS: [[u16; 2]; 5] = [[3, 3]; 5];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R595WidgetPath {
    /// u16@+0x5e == 2 -> 0x4BC798 -> sub_4BAE50(a1, a2f, a3).
    Indexed,
    /// everything else -> 0x4BC7AF -> sub_4B9390(a1, a2f, 0).
    Base,
}

/// `sub_4BC770` selector: only the exact word 2 takes the a3-preserving
/// `sub_4BAE50` path; every other value (including >5) zeroes a3 and calls
/// `sub_4B9390`.
pub fn r595_4bc770_dispatch(kind: u16) -> R595WidgetPath {
    if kind == 2 {
        R595WidgetPath::Indexed
    } else {
        R595WidgetPath::Base
    }
}

/// The `cmp ax,5; ja default; jmp [eax*4+0x4BC74C]` dispatch as a pure target.
pub fn r595_4bc770_jump_target(kind: u32, table: &[u32; 6]) -> u32 {
    if kind > 5 {
        R595_4BC770_DEFAULT_TARGET
    } else {
        table[kind as usize]
    }
}

/// Convenience wrapper using the dumped jump table.
pub fn r595_4bc770_target(kind: u16) -> u32 {
    r595_4bc770_jump_target(kind as u32, &R595_4BC770_JUMP_TABLE)
}

// ===========================================================================
// 4. sub_52F670 @ 0x0052F670 — queued text draw (fixed-point scale + width)
// ===========================================================================

/// 306-byte body at 0x0052F670 as read from the pairfinal dump.
/// NOTE: offsets 0x115/0x116 (the rel32 of the `call 0x52F420` at 0x52F782)
/// differ between pairfinal (cf 70) and the other four (f4 72); the on-disk PE
/// has `e8 99 fc ff ff` there.  All other 304 bytes match all five dumps.
pub const R595_52F670_CODE: [u8; 306] = [
    0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x28, 0x89, 0x45, 0xD8, 0x89, 0x55, 0xDC, 0x89, 0x5D, 0xE0,
    0x31, 0xD2, 0x89, 0x55, 0xE4, 0x89, 0x55, 0xE8, 0x89, 0x55, 0xEC, 0x89, 0x55, 0xF0, 0xA1, 0x98,
    0x39, 0x5C, 0x00, 0x89, 0x45, 0xF4, 0xC7, 0x05, 0x98, 0x39, 0x5C, 0x00, 0x10, 0x00, 0x00, 0x00,
    0x83, 0x7D, 0xD8, 0x00, 0x75, 0x10, 0x8B, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0xA3, 0x98, 0x39, 0x5C,
    0x00, 0xE9, 0xE4, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xD8, 0x80, 0x38, 0x00, 0x75, 0x15, 0x8B, 0x45,
    0xF4, 0x31, 0xC9, 0xA3, 0x98, 0x39, 0x5C, 0x00, 0x89, 0x4D, 0xF8, 0xD9, 0x45, 0xF8, 0x89, 0xEC,
    0x5D, 0x59, 0xC3, 0xD9, 0x05, 0x28, 0x8B, 0x89, 0x00, 0xD8, 0x0D, 0xD2, 0xF8, 0x59, 0x00, 0xBA,
    0x02, 0x00, 0x00, 0x00, 0x83, 0xEC, 0x04, 0xDB, 0x1C, 0x24, 0x58, 0x8B, 0x0D, 0x3C, 0xA3, 0x89,
    0x00, 0x89, 0xC3, 0x89, 0xC8, 0xE8, 0x56, 0x2E, 0x02, 0x00, 0xD9, 0x05, 0x28, 0x8B, 0x89, 0x00,
    0xD8, 0x0D, 0xD2, 0xF8, 0x59, 0x00, 0xBA, 0x03, 0x00, 0x00, 0x00, 0x83, 0xEC, 0x04, 0xDB, 0x1C,
    0x24, 0x58, 0x8B, 0x0D, 0x3C, 0xA3, 0x89, 0x00, 0x89, 0xC3, 0x89, 0xC8, 0xE8, 0x2F, 0x2E, 0x02,
    0x00, 0x8D, 0x45, 0xF0, 0x50, 0x8D, 0x45, 0xEC, 0x8B, 0x55, 0xD8, 0x50, 0x8D, 0x4D, 0xE8, 0x8D,
    0x5D, 0xE4, 0xA1, 0x3C, 0xA3, 0x89, 0x00, 0xE8, 0x04, 0x31, 0x02, 0x00, 0x83, 0x3D, 0x24, 0x8B,
    0x89, 0x00, 0x00, 0x75, 0x42, 0xBA, 0x0C, 0x00, 0x00, 0x00, 0x8B, 0x1D, 0xA0, 0x09, 0x5C, 0x00,
    0xA1, 0x3C, 0xA3, 0x89, 0x00, 0x81, 0xCB, 0x00, 0x00, 0x00, 0xFF, 0xE8, 0xF0, 0x2D, 0x02, 0x00,
    0x8B, 0x45, 0xD8, 0x50, 0x8B, 0x45, 0xE0, 0x89, 0x45, 0xFC, 0x83, 0xEC, 0x04, 0xDB, 0x45, 0xFC,
    0xD9, 0x1C, 0x24, 0x8B, 0x45, 0xDC, 0x89, 0x45, 0xFC, 0x83, 0xEC, 0x04, 0xDB, 0x45, 0xFC, 0xD9,
    0x1C, 0x24, 0xE8, 0x0F, 0x1C, 0xCF, 0x70, 0xE8, 0xA4, 0x99, 0xF3, 0xFF, 0x8B, 0x45, 0xF4, 0xA3,
    0x98, 0x39, 0x5C, 0x00, 0x8B, 0x45, 0xEC, 0x89, 0x45, 0xF8, 0xD9, 0x45, 0xF8, 0x89, 0xEC, 0x5D,
    0x59, 0xC3,
];
/// Byte offsets whose pairfinal values differ from the other four dumps.
pub const R595_52F670_DUMP_PATCH_OFFSETS: [usize; 2] = [0x115, 0x116];
/// The other four dumps at those offsets (pairfinal has cf 70).
pub const R595_52F670_OTHER4_PATCH_BYTES: [u8; 2] = [0xF4, 0x72];
/// On-disk PE bytes of the `call 0x52F420` at 0x52F782.
pub const R595_52F670_PE_CALL_BYTES: [u8; 5] = [0xE8, 0x99, 0xFC, 0xFF, 0xFF];

/// Values that differ per dump / are constant, read from the five dumps.
pub const R595_FIVE_52F670_5C3998: [u32; 5] = [0; 5];
pub const R595_FIVE_52F670_898B24: [u32; 5] = [0; 5];
pub const R595_FIVE_52F670_898B28: [u32; 5] = [0x4090_0000; 5]; // 4.5f
pub const R595_FIVE_52F670_59F8D2: [u32; 5] = [0x4780_0000; 5]; // 65536.0f
pub const R595_FIVE_52F670_59F8BA: [u32; 5] = [0x4780_0000; 5]; // 65536.0f
pub const R595_FIVE_52F670_5AA248: [u32; 5] = [0x3780_0000; 5]; // 2^-16
pub const R595_FIVE_52F670_5C09A0: [u32; 5] = [0xFFC0_C0C0; 5];
pub const R595_FIVE_52F670_CTX: [u32; 5] = [
    0x092D_5F20,
    0x0694_5F20,
    0x069F_5F20,
    0x0696_5F20,
    0x0694_5F20,
];
pub const R595_FIVE_52F670_CTX_24: [u32; 5] = [0x21; 5];
pub const R595_FIVE_52F670_CTX_96: [u32; 5] = [0xFFC0_C0C0; 5];
pub const R595_FIVE_52F670_CTX_100: [u32; 5] = [0xFFC0_C0C0; 5];
pub const R595_FIVE_52F670_CTX_196: [u32; 5] = [0x4090_0000; 5];
pub const R595_FIVE_52F670_CTX_200: [u32; 5] = [0x4090_0000; 5];
pub const R595_FIVE_52F670_CTX_204: [u32; 5] = [0x2; 5];
pub const R595_FIVE_52F670_89A338: [u32; 5] = [0; 5];

/// (color, scale, glyph-handle) triples in the dumped text-draw arrays:
/// 0x898B38+12*i = color, 0x898B3C+12*i = (int)(4.5f*65536f) = 0x48000,
/// 0x898B40+12*i = handle.  Identical in all five dumps.
pub const R595_52F670_TEXT_ENTRY0: [u32; 3] = [0xFF08_4AC6, 0x0002_B333, 0];
pub const R595_52F670_TEXT_ENTRY1: [u32; 3] = [0xFF80_8080, 0x0002_B333, 0];
/// Entry written by the style currently in the globals (0xFFC0C0C0 / 0x48000).
pub const R595_FIVE_52F670_TEXT_ENTRY2: [[u32; 3]; 5] = [[0xFFC0_C0C0, 0x0004_8000, 0]; 5];

/// `(int)(flt_898B28 * flt_59F8D2)` — x87 fld/fmul/fistp; the dumped operands
/// are exact 4.5f * 65536.0f = 294912.0 so the x87 rounding mode is irrelevant.
pub fn r595_52f670_fixed_scale(text_scale: f32, unit: f32) -> i32 {
    (text_scale * unit) as i32
}

/// `sub_552550` case 2/3 body: `*(float*)(ctx+196/200) = (double)u32 * 2^-16`.
/// (The decompiled form is a double product cast back to float; for the
/// dumped 294912 * 0x37800000 the value is exact in both precisions.)
pub fn r595_552550_scale(fixed: u32, inv_unit: f32) -> f32 {
    fixed as f32 * inv_unit
}

/// `sub_552550` case 12 body: stored dword is `dword_5C09A0 | 0xFF000000`.
pub fn r595_52f670_argb(color: u32) -> u32 {
    color | 0xFF00_0000
}

/// True when the entry test `a1 == NULL || *a1 == 0` short-circuits to 0.0f.
pub fn r595_52f670_early_out(ptr_is_null: bool, first_byte_is_zero: bool) -> bool {
    ptr_is_null || first_byte_is_zero
}

// ===========================================================================
// 5. sub_4132E0 @ 0x004132E0 — two-global status predicate
// ===========================================================================

/// 71-byte body at 0x004132E0 (all five dumps identical).
pub const R595_4132E0_CODE: [u8; 71] = [
    0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x31, 0xD2, 0x89, 0x55, 0xFC, 0xE8,
    0x9C, 0xA2, 0x00, 0x00, 0x85, 0xC0, 0x74, 0x27, 0x83, 0x7D, 0xF8, 0x00, 0x75, 0x1A, 0xA1, 0x10,
    0x3C, 0x7C, 0x00, 0x83, 0xF8, 0x01, 0x72, 0x17, 0x76, 0x05, 0x83, 0xF8, 0x02, 0x75, 0x10, 0xC7,
    0x45, 0xFC, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x07, 0xC7, 0x45, 0xFC, 0x01, 0x00, 0x00, 0x00, 0x8B,
    0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
];
/// 33-byte helper `sub_41D590` (all five dumps identical).
pub const R595_41D590_CODE: [u8; 33] = [
    0x52, 0x55, 0x89, 0xE5, 0x8B, 0x15, 0xE4, 0x4C, 0x7C, 0x00, 0x83, 0xFA, 0x0A, 0x7C, 0x0D, 0x83,
    0xFA, 0x12, 0x7F, 0x08, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x5D, 0x5A, 0xC3, 0x31, 0xC0, 0x5D, 0x5A,
    0xC3,
];

/// `dword_7C4CE4` and `dword_7C3C10` in the five dumps.
pub const R595_FIVE_7C4CE4: [u32; 5] = [0; 5];
pub const R595_FIVE_7C3C10: [u32; 5] = [0; 5];

/// `sub_41D590()`: true iff signed `dword_7C4CE4` is in [10, 18].
pub fn r595_41d590(mode_7c4ce4: i32) -> bool {
    (10..=18).contains(&mode_7c4ce4)
}

/// `sub_4132E0`: gate && (a1 != 0 || (unsigned)dword_7C3C10 in 1..=2).
pub fn r595_4132e0(gate_open: bool, a1: u32, dword_7c3c10: u32) -> bool {
    gate_open && (a1 != 0 || (dword_7c3c10 != 0 && dword_7c3c10 <= 2))
}

// ===========================================================================
// 6. sub_413DA0 @ 0x00413DA0 — random voice-line selector
// ===========================================================================

/// 210-byte body at 0x00413DA0 (all five dumps identical).
pub const R595_413DA0_CODE: [u8; 210] = [
    0x53, 0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0xA1, 0x24,
    0xCE, 0x5C, 0x00, 0x85, 0xC0, 0x76, 0x26, 0x83, 0xF8, 0x01, 0x74, 0x31, 0x83, 0x7D, 0xF4, 0x00,
    0x74, 0x54, 0xB9, 0x64, 0x00, 0x00, 0x00, 0x31, 0xD2, 0xE8, 0x0A, 0x37, 0x13, 0x00, 0xF7, 0xF1,
    0x83, 0xFA, 0x32, 0x76, 0x37, 0x83, 0x7D, 0xF0, 0x00, 0x75, 0x22, 0xEB, 0x2F, 0xC7, 0x45, 0xF8,
    0x03, 0x00, 0x00, 0x00, 0xC7, 0x45, 0xFC, 0x0B, 0x00, 0x00, 0x00, 0xEB, 0xCF, 0xC7, 0x45, 0xF8,
    0x04, 0x00, 0x00, 0x00, 0xC7, 0x45, 0xFC, 0x0C, 0x00, 0x00, 0x00, 0xEB, 0xBF, 0x8B, 0x4D, 0xF0,
    0x8B, 0x5D, 0xF8, 0x31, 0xD2, 0x31, 0xC0, 0xE8, 0x44, 0xF7, 0xFF, 0xFF, 0x8B, 0x4D, 0xF0, 0xBB,
    0x0A, 0x00, 0x00, 0x00, 0xEB, 0x4D, 0xB9, 0x64, 0x00, 0x00, 0x00, 0x31, 0xD2, 0xE8, 0xB6, 0x36,
    0x13, 0x00, 0xF7, 0xF1, 0x83, 0xFA, 0x32, 0x76, 0x15, 0x8B, 0x4D, 0xF0, 0x8B, 0x5D, 0xFC, 0x31,
    0xD2, 0x31, 0xC0, 0xE8, 0x18, 0xF7, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x59, 0x5B, 0xC3, 0x31, 0xD2,
    0xE8, 0x93, 0x36, 0x13, 0x00, 0xF7, 0xF1, 0x83, 0xFA, 0x32, 0x76, 0x0F, 0x8B, 0x4D, 0xF0, 0x8B,
    0x5D, 0xF8, 0x31, 0xD2, 0x31, 0xC0, 0xE8, 0xF5, 0xF6, 0xFF, 0xFF, 0x8B, 0x4D, 0xF0, 0xBB, 0x0D,
    0x00, 0x00, 0x00, 0x31, 0xD2, 0x31, 0xC0, 0xE8, 0xE4, 0xF6, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x59,
    0x5B, 0xC3,
];

/// dword_5CCE24 (0/1 mode selector) in the five dumps.
pub const R595_FIVE_5CCE24: [u32; 5] = [0; 5];
/// dword_5CCB94 (active voice-table pointer) in the five dumps.
pub const R595_FIVE_5CCB94: [u32; 5] = [0; 5];
/// `sub_5474D8` 6-dword state at 0x5C3A68..0x5C3A7C in the five dumps.
pub const R595_FIVE_RNG_STATE: [[u32; 6]; 5] = [
    [
        0xA3A2_6D33,
        0x769B_4B7A,
        0x2ABC_21F6,
        0x87A7_7371,
        0x65BC_AE5A,
        0x74BE_D075,
    ],
    [
        0xEAF2_4B6F,
        0x6162_612D,
        0x195B_A0A1,
        0x41EC_E524,
        0x15F4_BACD,
        0x74E0_9D2A,
    ],
    [
        0x1B31_42C1,
        0xC768_1E2C,
        0x804F_DCC1,
        0x0AD7_AFE3,
        0xBFF6_E029,
        0x74E1_B86B,
    ],
    [
        0x5759_7C70,
        0x9BAC_8EB2,
        0xEF3A_6F70,
        0xCCF3_A3D8,
        0xDB72_01FF,
        0x7691_3396,
    ],
    [
        0x88CC_E849,
        0xA492_D0BB,
        0x673D_6386,
        0xFF7A_D04E,
        0xE293_2786,
        0x7692_2050,
    ],
];
/// The next `sub_5474D8` output from each dumped state — matches
/// `retail_dump_align594_b::tests::r594_413330_pan_and_slot_from_dumped_state`.
pub const R595_FIVE_RNG_NEXT: [u32; 5] = [
    0xA71C_CCE5,
    0x3272_8A59,
    0xA299_8627,
    0x0137_5402,
    0xED3D_34B1,
];
/// `R595_FIVE_RNG_NEXT[i] % 100` (the `div ecx` with ecx=0x64).
pub const R595_FIVE_RNG_NEXT_MOD100: [u32; 5] = [33, 21, 43, 2, 77];

/// `sub_413DA0` constant threshold: `cmp edx, 0x32` (3 occurrences in code).
pub const R595_413DA0_THRESHOLD: u32 = 0x32;

/// The two ids selected by dword_5CCE24: 0 -> (v12=3, v13=11),
/// 1 -> (4, 12).  For >=2 the original leaves [ebp-8]/[ebp-4] uninitialized
/// (UB), modeled as None.
pub fn r595_413da0_ids(mode_5cce24: u32) -> Option<(u32, u32)> {
    match mode_5cce24 {
        0 => Some((3, 11)),
        1 => Some((4, 12)),
        _ => None,
    }
}

/// The `sub_413550(0, 0, a1, id)` calls made by `sub_413DA0`, in order.
/// `rng1`/`rng2` are the raw `sub_5474D8` outputs; the function divides by
/// 100 and compares the remainder with 50 (`ja` / `jbe`).
pub fn r595_413da0_plan(
    mode_5cce24: u32,
    a2_nonzero: bool,
    a1_nonzero: bool,
    rng1: u32,
    rng2: u32,
) -> Option<Vec<u32>> {
    let (v12, v13) = r595_413da0_ids(mode_5cce24)?;
    let mut calls = Vec::new();
    if a2_nonzero {
        if rng1 % 100 > R595_413DA0_THRESHOLD && a1_nonzero {
            calls.push(v12);
        }
        calls.push(10);
    } else if rng1 % 100 > R595_413DA0_THRESHOLD {
        calls.push(v13);
        return Some(calls);
    } else {
        if rng2 % 100 > R595_413DA0_THRESHOLD {
            calls.push(v12);
        }
        calls.push(13);
    }
    Some(calls)
}

/// The six ids touched in mode 0/1 by `sub_413DA0` (3,4,10,11,12,13).
pub const R595_413DA0_IDS: [usize; 6] = [3, 4, 10, 11, 12, 13];
/// `[base, count]` pairs for those ids at 0x5AC940 and 0x5AC5F0 (identical
/// for these six ids in the pairfinal dump).
pub const R595_413DA0_VOICE_PAIRS: [[u32; 2]; 6] =
    [[20, 99], [0, 99], [89, 7], [36, 99], [8, 99], [34, 1]];

// ===========================================================================
// 7. sub_487C50 @ 0x00487C50 — menu/list field getter (u32@+0x84)
// ===========================================================================

/// 22-byte body at 0x00487C50 (all five dumps identical).
pub const R595_487C50_CODE: [u8; 22] = [
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x80, 0x84, 0x00,
    0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
];

/// Widget-record stride 280 (= 0x118) and the getter's field offset.
pub const R595_WIDGET_STRIDE: usize = 280;
pub const R595_WIDGET_FIELD84_OFFSET: usize = 0x84;

/// u32@+0x84 for the 13 live menu records at 0x68DB34+280*i (same all five).
pub const R595_FIVE_WIDGET_FIELD84: [[u32; 13]; 5] =
    [[0, 0, 0x0049_5810, 0x0049_5210, 0, 0, 0, 0, 0, 0, 0, 0, 0]; 5];

/// u32@+0x84 for the two live widget objects 0x694E0C / 0x694CF4 (same all five).
pub const R595_FIVE_LIVE_WIDGET_FIELD84: [[u32; 2]; 5] = [[0, 0]; 5];
/// dword_7273A8 (menu-current pointer guard used by 4 of the 20 callers).
pub const R595_FIVE_7273A8: [u32; 5] = [0; 5];

/// `sub_487C50` returns the dumped dword at a1+0x84 unchanged.
pub fn r595_487c50(field84: u32) -> u32 {
    field84
}

/// Read the little-endian dword at offset 0x84 of a raw widget record.
pub fn r595_487c50_from_record_bytes(record: &[u8]) -> u32 {
    u32::from_le_bytes(
        record[R595_WIDGET_FIELD84_OFFSET..R595_WIDGET_FIELD84_OFFSET + 4]
            .try_into()
            .unwrap(),
    )
}

// ===========================================================================
// 8. sub_54CA30 @ 0x0054CA30 — zero-arg submit falls into sub_54CA40(NULL)
// ===========================================================================

/// 16-byte body at 0x0054CA30 (all five dumps identical): xor eax,eax; three
/// no-op forms; falls straight into sub_54CA40's prologue at 0x0054CA40.
pub const R595_54CA30_CODE: [u8; 16] = [
    0x31, 0xC0, 0x8D, 0x80, 0x00, 0x00, 0x00, 0x00, 0x8D, 0x92, 0x00, 0x00, 0x00, 0x00, 0x8B, 0xC0,
];
/// First 16 bytes of the fall-through function sub_54CA40 (all five dumps).
pub const R595_54CA40_PROLOGUE: [u8; 16] = [
    0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xC6, 0x8B, 0x15, 0x64, 0x68, 0x5C, 0x00, 0xBD, 0x01,
];

/// dword_5C6864 (callback pointer) in the five dumps; sub_574090 with a1==NULL
/// returns 1 (both side guards, A1E350 and 9EDA8C, are 0 in the dumps).
pub const R595_FIVE_5C6864: [u32; 5] = [0x0057_4090; 5];
pub const R595_FIVE_A1E350: [u32; 5] = [0; 5];
pub const R595_FIVE_9EDA8C: [u32; 5] = [0; 5];
/// sub_54CA30's return value after the NULL submit (from sub_574090: a1==0).
pub const R595_54CA30_RET: u32 = 1;

/// Other globals the dump shows unchanged around the call.
pub const R595_FIVE_5C3994: [u32; 5] = [0; 5];
pub const R595_FIVE_5C3998: [u32; 5] = [0; 5];
pub const R595_FIVE_5C3930: [u32; 5] = [16; 5];

/// Sources copied by the sub_54CA40 NULL branch: 3 bytes @0x5C44C4 and the
/// dword @0x5C44D8, plus the 0x38-byte destination @0x5C4470, per dump.
pub const R595_FIVE_5C44C4: [[u8; 3]; 5] = [[0x10, 0x78, 0x01]; 5];
pub const R595_FIVE_5C44D8: [u32; 5] = [
    0x052E_0830,
    0x0295_0830,
    0x02A0_0830,
    0x0297_0830,
    0x0295_0830,
];
pub const R595_FIVE_5C448C: [[u8; 3]; 5] = [[0x10, 0x78, 0x01]; 5];
pub const R595_FIVE_5C44A0: [u32; 5] = [
    0x052E_0830,
    0x0295_0830,
    0x02A0_0830,
    0x0297_0830,
    0x0295_0830,
];

/// The dumped 0x5C4470 0x38-byte buffers, verbatim from the five snapshots.
pub const R595_FIVE_5C4470: [[u8; 0x38]; 5] = [
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10, 0x78,
        0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x30, 0x08, 0x2E, 0x05, 0x00, 0x00, 0x00, 0x00,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10, 0x78,
        0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x30, 0x08, 0x95, 0x02, 0x00, 0x00, 0x00, 0x00,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10, 0x78,
        0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x30, 0x08, 0xA0, 0x02, 0x00, 0x00, 0x00, 0x00,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10, 0x78,
        0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x30, 0x08, 0x97, 0x02, 0x00, 0x00, 0x00, 0x00,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10, 0x78,
        0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x30, 0x08, 0x95, 0x02, 0x00, 0x00, 0x00, 0x00,
    ],
];

/// Pure model of `sub_54CA30 -> sub_54CA40(a1=NULL)`: zero the 0x38-byte
/// submit buffer, then copy the 3 bytes at 0x5C44C4 and the dword at
/// 0x5C44D8 into the same offsets the dumped buffer shows.  Returns the
/// callback result (sub_574090 with a1==NULL -> 1).
pub fn r595_54ca30_null_finalize(buf: &mut [u8; 0x38], src_bytes: [u8; 3], src_dword: u32) -> u32 {
    *buf = [0u8; 0x38];
    buf[0x1c..0x1f].copy_from_slice(&src_bytes);
    buf[0x30..0x34].copy_from_slice(&src_dword.to_le_bytes());
    R595_54CA30_RET
}

#[cfg(test)]
mod tests {
    use super::*;

    // --- 1. nullsub_3 -----------------------------------------------------

    #[test]
    fn r595_nullsub3_dump_ret_byte_and_vtable_refs() {
        assert_eq!(R595_560B04_CODE, [0xC3]);
        // Every capture: the function is one `ret`, and the CRT thread table
        // references it from exactly 13 of its first 18 slots.
        assert_eq!(
            r595_ref_count(&R595_5C5F4C_VTABLE, 0x0056_0B04),
            R595_560B04_REF_COUNT
        );
        assert_eq!(
            r595_ref_count(&R595_5C5F4C_VTABLE, 0x0056_0AFC),
            R595_560AFC_REF_COUNT
        );
        assert_eq!(R595_560B04_REF_COUNT, 13);
        assert_eq!(R595_5C5F4C_VTABLE[0], 0x0056_0AFC);
        for &slot in &[1usize, 2, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15] {
            assert_eq!(R595_5C5F4C_VTABLE[slot], 0x0056_0B04);
        }
        assert_eq!(R595_5C5F4C_VTABLE[3], 0x0056_0B08);
        assert_eq!(R595_5C5F4C_VTABLE[4], 0x0056_0B10);
        r595_nullsub3();
    }

    // --- 2. sub_560AFC ----------------------------------------------------

    #[test]
    fn r595_560afc_returns_dumped_lp_tls() {
        assert_eq!(R595_560AFC_CODE.len(), 8);
        assert_eq!(r595_560afc_global_ea(&R595_560AFC_CODE), 0x009E_ED3C);
        assert_eq!(R595_560AFC_CODE[5..], [0x8D, 0x40, 0x00]);
        assert_eq!(R595_560AFC_FALLTHROUGH_RET, 0xC3);
        assert_eq!(R595_560B04_CODE[0], R595_560AFC_FALLTHROUGH_RET);
        for i in 0..5 {
            let v = R595_FIVE_9EED3C_LP_TLS_VALUE[i];
            assert_eq!(v, 0x0019_FE68, "{}", R595_DUMP_NAMES[i]);
            assert_eq!(r595_560afc_lp_tls(v), v);
            // The TLS block is real (first dword = dumped config pointer).
            assert_eq!(R595_FIVE_TLS_BLOCK_FIRST_WORD[i], 0x000A_3000);
        }
        assert_eq!(R595_5C5F4C_VTABLE[0], 0x0056_0AFC);
    }

    #[test]
    fn r595_thread_vtable_and_caller_decode() {
        // initrandnext_ @0x54CFE0: call [0x5C5F4C]; add eax,0x0c; ret.
        assert_eq!(
            R595_54CFE0_CALLER_BYTES,
            [0xFF, 0x15, 0x4C, 0x5F, 0x5C, 0x00, 0x83, 0xC0, 0x0C, 0xC3]
        );
        assert_eq!(
            u32::from_le_bytes(R595_54CFE0_CALLER_BYTES[2..6].try_into().unwrap()),
            0x005C_5F4C
        );
        assert_eq!(R595_54CFE0_CALLER_BYTES[6..9], [0x83, 0xC0, 0x0C]);
        assert_eq!(
            r595_560afc_lp_tls(0x0019_FE68).wrapping_add(0x0C),
            0x0019_FE74
        );
    }

    // --- 3. sub_4BC770 ----------------------------------------------------

    #[test]
    fn r595_4bc770_jump_table_only_case2_indexed() {
        assert_eq!(R595_4BC770_CODE.len(), 88);
        assert_eq!(
            R595_4BC770_JUMP_TABLE,
            [
                0x004B_C7AF,
                0x004B_C7AF,
                0x004B_C798,
                0x004B_C7AF,
                0x004B_C7AF,
                0x004B_C7AF
            ]
        );
        assert_eq!(r595_4bc770_target(0), R595_4BC770_DEFAULT_TARGET);
        assert_eq!(r595_4bc770_target(1), R595_4BC770_DEFAULT_TARGET);
        assert_eq!(r595_4bc770_target(2), R595_4BC770_CASE2_TARGET);
        for k in [3u16, 4, 5, 6, 7, 1466, 0xFFFF] {
            assert_eq!(
                r595_4bc770_target(k),
                R595_4BC770_DEFAULT_TARGET,
                "kind={k}"
            );
        }
        // selector: only 2 is indexed
        assert_eq!(r595_4bc770_dispatch(2), R595WidgetPath::Indexed);
        for k in [0u16, 1, 3, 4, 5, 1466, 801, 812, 803, 0xFFFF] {
            assert_eq!(r595_4bc770_dispatch(k), R595WidgetPath::Base);
        }
        // The dumped code really is `cmp ax,5 / ja default / jmp [eax*4+0x4BC74C]`.
        assert_eq!(
            &R595_4BC770_CODE[18..28],
            &[0x66, 0x8B, 0x40, 0x5E, 0x66, 0x3D, 0x05, 0x00, 0x77, 0x23]
        );
        assert_eq!(
            u32::from_le_bytes(R595_4BC770_CODE[36..40].try_into().unwrap()),
            0x004B_C74C
        );
        // default path pushes 0 (a3 zeroing) before calling 0x4B9390.
        assert_eq!(
            &R595_4BC770_CODE[61..69],
            &[0xEB, 0x13, 0x6A, 0x00, 0xD9, 0x45, 0x08, 0x83]
        );
    }

    #[test]
    fn r595_4bc770_dumped_widget_kinds_take_base_path() {
        // Two live widget pointers (5B76E0/5B76C4) point at records whose
        // word @0x5e is 3 in every capture.
        for i in 0..5 {
            assert_eq!(R595_FIVE_LIVE_WIDGET_KINDS[i], [3, 3]);
            for &k in &R595_FIVE_LIVE_WIDGET_KINDS[i] {
                assert_eq!(r595_4bc770_dispatch(k), R595WidgetPath::Base);
                assert_eq!(r595_4bc770_target(k), 0x004B_C7AF);
            }
        }
        // The 13 menu records at 0x68DB34+280*i never carry selector 2.
        for i in 0..5 {
            for (j, &k) in R595_FIVE_WIDGET_KINDS[i].iter().enumerate() {
                assert_ne!(k, 2, "dump {i} record {j}");
                assert_eq!(r595_4bc770_dispatch(k), R595WidgetPath::Base);
            }
            assert_eq!(R595_FIVE_WIDGET_KINDS[i][0], 0);
            assert_eq!(R595_FIVE_WIDGET_KINDS[i][12], 0);
        }
        assert_eq!(R595_FIVE_WIDGET_KINDS[0][1], 1466);
        assert_eq!(R595_FIVE_WIDGET_KINDS[1][1], 801);
        assert_eq!(R595_FIVE_WIDGET_KINDS[2][1], 812);
        assert_eq!(R595_FIVE_WIDGET_KINDS[3][1], 803);
        assert_eq!(R595_FIVE_WIDGET_KINDS[4][1], 801);
        assert_eq!(R595_LIVE_WIDGET_PTRS, [0x0069_4E0C, 0x0069_4CF4]);
    }

    // --- 4. sub_52F670 ----------------------------------------------------

    #[test]
    fn r595_52f670_dumped_scale_pipeline_and_ctx_writes() {
        assert_eq!(R595_52F670_CODE.len(), 306);
        // reported rel32 quirk: identical except the two patched bytes
        assert_eq!(R595_52F670_DUMP_PATCH_OFFSETS, [0x115, 0x116]);
        assert_eq!(R595_52F670_OTHER4_PATCH_BYTES, [0xF4, 0x72]);

        let four_point_five = f32::from_bits(R595_FIVE_52F670_898B28[0]);
        let q16 = f32::from_bits(R595_FIVE_52F670_59F8D2[0]);
        assert_eq!(four_point_five.to_bits(), 0x4090_0000);
        assert_eq!(four_point_five, 4.5);
        assert_eq!(q16.to_bits(), 0x4780_0000);
        assert_eq!(q16, 65536.0);
        let fixed = r595_52f670_fixed_scale(four_point_five, q16);
        assert_eq!(fixed, 294_912);
        assert_eq!(fixed as u32, 0x0004_8000);

        let inv = f32::from_bits(R595_FIVE_52F670_5AA248[0]);
        assert_eq!(inv.to_bits(), 0x3780_0000);
        assert_eq!(inv, 1.0 / 65536.0);
        let scaled = r595_552550_scale(fixed as u32, inv);
        assert_eq!(scaled, 4.5f32);
        assert_eq!(scaled.to_bits(), 0x4090_0000);
        assert!((scaled - 4.5).abs() < f32::EPSILON);

        let color = r595_52f670_argb(R595_FIVE_52F670_5C09A0[0]);
        assert_eq!(R595_FIVE_52F670_5C09A0[0], 0xFFC0_C0C0);
        assert_eq!(color, 0xFFC0_C0C0);
        // already includes 0xFF, OR is idempotent
        assert_eq!(r595_52f670_argb(0x00C0_C0C0), 0xFFC0_C0C0);

        for i in 0..5 {
            assert_eq!(R595_FIVE_52F670_5C3998[i], 0);
            assert_eq!(R595_FIVE_52F670_898B24[i], 0);
            assert_eq!(R595_FIVE_52F670_59F8BA[i], 0x4780_0000);
            assert_eq!(R595_FIVE_52F670_CTX_24[i], 0x21);
            assert_eq!(
                R595_FIVE_52F670_CTX_196[i],
                scaled.to_bits(),
                "{}",
                R595_DUMP_NAMES[i]
            );
            assert_eq!(R595_FIVE_52F670_CTX_200[i], scaled.to_bits());
            assert_eq!(R595_FIVE_52F670_CTX_96[i], color);
            assert_eq!(R595_FIVE_52F670_CTX_100[i], color);
            assert_eq!(R595_FIVE_52F670_CTX_204[i], 2);
            assert_eq!(R595_FIVE_52F670_89A338[i], 0);
            assert_eq!(R595_FIVE_52F670_TEXT_ENTRY2[i], [color, 0x48000, 0]);
        }
        assert_eq!(R595_52F670_TEXT_ENTRY0, [0xFF08_4AC6, 0x0002_B333, 0]);
        assert_eq!(R595_52F670_TEXT_ENTRY1, [0xFF80_8080, 0x0002_B333, 0]);

        assert!(r595_52f670_early_out(true, false));
        assert!(r595_52f670_early_out(false, true));
        assert!(!r595_52f670_early_out(false, false));
    }

    // --- 5. sub_4132E0 ----------------------------------------------------

    #[test]
    fn r595_4132e0_dump_gate_closed_all_five_and_boundaries() {
        assert_eq!(R595_4132E0_CODE.len(), 71);
        assert_eq!(R595_41D590_CODE.len(), 33);
        for i in 0..5 {
            assert_eq!(R595_FIVE_7C4CE4[i], 0);
            assert_eq!(R595_FIVE_7C3C10[i], 0);
            assert!(!r595_41d590(R595_FIVE_7C4CE4[i] as i32));
            assert!(!r595_4132e0(
                r595_41d590(R595_FIVE_7C4CE4[i] as i32),
                1,
                R595_FIVE_7C3C10[i]
            ));
            assert!(!r595_4132e0(
                r595_41d590(R595_FIVE_7C4CE4[i] as i32),
                0,
                R595_FIVE_7C3C10[i]
            ));
        }
        // helper boundaries from the dumped comparison immediates 0x0A / 0x12
        assert!(!r595_41d590(9));
        assert!(r595_41d590(10));
        assert!(r595_41d590(18));
        assert!(!r595_41d590(19));
        // predicate truth table from the decompiled branches
        assert!(r595_4132e0(true, 1, 0));
        assert!(r595_4132e0(true, 12345, 0));
        assert!(!r595_4132e0(true, 0, 0));
        assert!(r595_4132e0(true, 0, 1));
        assert!(r595_4132e0(true, 0, 2));
        assert!(!r595_4132e0(true, 0, 3));
        assert!(!r595_4132e0(false, 1, 1));
        assert_eq!(
            &R595_4132E0_CODE[35..44],
            &[0x83, 0xF8, 0x01, 0x72, 0x17, 0x76, 0x05, 0x83, 0xF8]
        );
    }

    // --- 6. sub_413DA0 ----------------------------------------------------

    #[test]
    fn r595_413da0_dump_ids_rng_and_thresholds() {
        assert_eq!(R595_413DA0_CODE.len(), 210);
        assert_eq!(
            R595_413DA0_CODE
                .windows(3)
                .filter(|w| *w == [0x83, 0xFA, 0x32])
                .count(),
            3
        );
        for i in 0..5 {
            assert_eq!(R595_FIVE_5CCE24[i], 0);
            assert_eq!(R595_FIVE_5CCB94[i], 0);
            let (v12, v13) = r595_413da0_ids(R595_FIVE_5CCE24[i]).unwrap();
            assert_eq!((v12, v13), (3, 11));
        }
        assert_eq!(r595_413da0_ids(1), Some((4, 12)));
        assert_eq!(r595_413da0_ids(2), None);

        // threshold is strictly greater than 50 (jbe skips)
        assert_eq!(r595_413da0_plan(0, true, true, 50, 0).unwrap(), vec![10]);
        assert_eq!(r595_413da0_plan(0, true, true, 51, 0).unwrap(), vec![3, 10]);
        assert_eq!(r595_413da0_plan(0, true, false, 99, 0).unwrap(), vec![10]);
        assert_eq!(r595_413da0_plan(0, false, true, 51, 0).unwrap(), vec![11]);
        assert_eq!(
            r595_413da0_plan(0, false, true, 50, 51).unwrap(),
            vec![3, 13]
        );
        assert_eq!(r595_413da0_plan(0, false, true, 50, 50).unwrap(), vec![13]);

        // The five dumped PRNG states produce the next outputs known from the
        // already aligned sub_5474D8; their remainders mod 100 drive the plan.
        for i in 0..5 {
            let r = R595_FIVE_RNG_NEXT[i] % 100;
            assert_eq!(r, R595_FIVE_RNG_NEXT_MOD100[i], "{}", R595_DUMP_NAMES[i]);
        }
        assert_eq!(R595_FIVE_RNG_NEXT_MOD100, [33, 21, 43, 2, 77]);
        let a2_plans: [Vec<u32>; 5] = std::array::from_fn(|i| {
            r595_413da0_plan(0, true, true, R595_FIVE_RNG_NEXT[i], 0).unwrap()
        });
        assert_eq!(a2_plans[0], vec![10]);
        assert_eq!(a2_plans[1], vec![10]);
        assert_eq!(a2_plans[2], vec![10]);
        assert_eq!(a2_plans[3], vec![10]);
        assert_eq!(a2_plans[4], vec![3, 10]);
        let a0_plans: [Vec<u32>; 5] = std::array::from_fn(|i| {
            r595_413da0_plan(0, false, true, R595_FIVE_RNG_NEXT[i], R595_FIVE_RNG_NEXT[i]).unwrap()
        });
        assert_eq!(a0_plans[0], vec![13]);
        assert_eq!(a0_plans[1], vec![13]);
        assert_eq!(a0_plans[2], vec![13]);
        assert_eq!(a0_plans[3], vec![13]);
        assert_eq!(a0_plans[4], vec![11]);

        // dumped generator state words (all five differ).
        assert_eq!(R595_FIVE_RNG_STATE[0][0], 0xA3A2_6D33);
        assert_eq!(R595_FIVE_RNG_STATE[4][5], 0x7692_2050);
        assert_ne!(R595_FIVE_RNG_STATE[0], R595_FIVE_RNG_STATE[1]);

        // Every id the mode-0/1 branches can emit has a loaded static pair in
        // both voice tables (base != -1, count > 0); the pairs are identical
        // for these six ids at 5AC940 and 5AC5F0.
        for (i, &id) in R595_413DA0_IDS.iter().enumerate() {
            assert!(id == 3 || id == 4 || id == 10 || id == 11 || id == 12 || id == 13);
            let pair = R595_413DA0_VOICE_PAIRS[i];
            assert_ne!(pair[0], u32::MAX);
            assert!(pair[1] > 0);
        }
        assert_eq!(R595_413DA0_VOICE_PAIRS[0], [20, 99]);
        assert_eq!(R595_413DA0_VOICE_PAIRS[2], [89, 7]);
        assert_eq!(R595_413DA0_VOICE_PAIRS[3], [36, 99]);
        assert_eq!(R595_413DA0_VOICE_PAIRS[5], [34, 1]);
    }

    // --- 7. sub_487C50 ----------------------------------------------------

    #[test]
    fn r595_487c50_dumped_widget_field84_bits() {
        assert_eq!(R595_487C50_CODE.len(), 22);
        assert_eq!(
            &R595_487C50_CODE[12..18],
            &[0x8B, 0x80, 0x84, 0x00, 0x00, 0x00]
        );
        assert_eq!(R595_WIDGET_STRIDE, 280);
        assert_eq!(R595_WIDGET_FIELD84_OFFSET, 0x84);
        for i in 0..5 {
            assert_eq!(R595_FIVE_7273A8[i], 0);
            assert_eq!(R595_FIVE_LIVE_WIDGET_FIELD84[i], [0, 0]);
            let row = R595_FIVE_WIDGET_FIELD84[i];
            assert_eq!(row[2], 0x0049_5810);
            assert_eq!(row[3], 0x0049_5210);
            for (j, &v) in row.iter().enumerate() {
                assert_eq!(r595_487c50(v), v);
                if j != 2 && j != 3 {
                    assert_eq!(v, 0, "record {j}");
                }
            }
            assert_eq!(r595_487c50(row[2]), 4_806_672);
            assert_eq!(r595_487c50(row[3]), 4_805_136);
        }
        // raw-record reader checks the 0x84 offset inside a 280-byte record
        let mut rec = [0u8; 280];
        rec[0x84..0x88].copy_from_slice(&0x0049_5810u32.to_le_bytes());
        assert_eq!(r595_487c50_from_record_bytes(&rec), 0x0049_5810);
        rec[0x84..0x88].copy_from_slice(&0x0049_5210u32.to_le_bytes());
        assert_eq!(r595_487c50_from_record_bytes(&rec), 0x0049_5210);
    }

    // --- 8. sub_54CA30 ----------------------------------------------------

    #[test]
    fn r595_54ca30_entry_bytes_clear_eax_and_fall_through() {
        assert_eq!(R595_54CA30_CODE.len(), 16);
        assert_eq!(&R595_54CA30_CODE[..2], &[0x31, 0xC0]); // xor eax,eax
        assert_eq!(
            &R595_54CA30_CODE[2..8],
            &[0x8D, 0x80, 0x00, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R595_54CA30_CODE[8..14],
            &[0x8D, 0x92, 0x00, 0x00, 0x00, 0x00]
        );
        assert_eq!(&R595_54CA30_CODE[14..16], &[0x8B, 0xC0]);
        assert_eq!(&R595_54CA40_PROLOGUE[..4], &[0x53, 0x51, 0x52, 0x56]);
        assert_eq!(
            &R595_54CA40_PROLOGUE[6..16],
            &[0x89, 0xC6, 0x8B, 0x15, 0x64, 0x68, 0x5C, 0x00, 0xBD, 0x01]
        );
        assert_eq!(R595_54CA30_RET, 1);
    }

    #[test]
    fn r595_54ca30_null_finalize_reproduces_dump_5c4470() {
        for i in 0..5 {
            assert_eq!(R595_FIVE_5C6864[i], 0x0057_4090);
            assert_eq!(R595_FIVE_A1E350[i], 0);
            assert_eq!(R595_FIVE_9EDA8C[i], 0);
            assert_eq!(R595_FIVE_5C3994[i], 0);
            assert_eq!(R595_FIVE_5C3998[i], 0);
            assert_eq!(R595_FIVE_5C3930[i], 16);
            assert_eq!(R595_FIVE_5C44C4[i], [0x10, 0x78, 0x01]);
            assert_eq!(R595_FIVE_5C448C[i], R595_FIVE_5C44C4[i]);
            assert_eq!(R595_FIVE_5C44A0[i], R595_FIVE_5C44D8[i]);

            let mut buf = [0xFFu8; 0x38];
            let ret = r595_54ca30_null_finalize(&mut buf, R595_FIVE_5C44C4[i], R595_FIVE_5C44D8[i]);
            assert_eq!(ret, R595_54CA30_RET);
            assert_eq!(buf, R595_FIVE_5C4470[i], "{}", R595_DUMP_NAMES[i]);
            assert_eq!(&buf[0x1c..0x1f], &R595_FIVE_5C44C4[i]);
            assert_eq!(&buf[0x30..0x34], &R595_FIVE_5C44D8[i].to_le_bytes());
            for (j, &b) in buf.iter().enumerate() {
                if !(0x1c..=0x1e).contains(&j) && !(0x30..=0x33).contains(&j) {
                    assert_eq!(b, 0, "dump {i} byte {j:#x}");
                }
            }
        }
        assert_eq!(R595_FIVE_5C44D8[0], 0x052E_0830);
        assert_eq!(R595_FIVE_5C44D8[3], 0x0297_0830);
    }

    /// Round 640: dump-code oracle of `sub_413DA0` with each dump's own
    /// 6-dword RNG state (0x5C3A68).  The captured sub_413550 EBX ids equal
    /// r595_413da0_plan(0, a2_nonzero, a1_nonzero, rng1, rng2) for
    /// a1 in {0, 0x5AC940} and a2 in {0, 1}.
    #[test]
    fn r640_r7_413da0_oracle_dump_rng_call_sequences() {
        let draws: [[u32; 2]; 7] = [
            [0xA71C_CCE5, 0xE8D3_8254],
            [0x3272_8A59, 0x2C88_D93D],
            [0xA299_8627, 0xD36C_883F],
            [0x0137_5402, 0xA0D1_B70E],
            [0xED3D_34B1, 0x39E2_7D12],
            [0xAE63_B85C, 0x795E_A953],
            [0x7160_87EA, 0x56F3_894F],
        ];
        let mode0: [&[u32]; 7] = [&[3, 13], &[13], &[13], &[13], &[11], &[3, 13], &[11]];
        assert_eq!(r595_413da0_ids(0), Some((3, 11)));
        for (i, d) in draws.iter().enumerate() {
            let r1 = d[0];
            let r2 = d[1];
            assert_eq!(
                r595_413da0_plan(0, false, false, r1, r2).unwrap(),
                mode0[i].to_vec()
            );
            assert_eq!(
                r595_413da0_plan(0, false, true, r1, r2).unwrap(),
                mode0[i].to_vec()
            );
            assert_eq!(r595_413da0_plan(0, true, false, r1, r2).unwrap(), vec![10]);
            let expected_mode1 = if i == 4 || i == 6 {
                vec![3, 10]
            } else {
                vec![10]
            };
            assert_eq!(
                r595_413da0_plan(0, true, true, r1, r2).unwrap(),
                expected_mode1
            );
        }
    }
}
