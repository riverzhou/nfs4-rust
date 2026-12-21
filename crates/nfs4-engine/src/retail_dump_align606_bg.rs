//! Round 606 batch BG -- dump-numeric alignment of eight 3-caller helpers.
//!
//! Every constant below is copied from the seven sparse read-only dumps
//! (pairfinal, gstatecheck, gstatecheck2, inputlive, inputlive2, dialog,
//! pause) opened through their `.full.bin.ranges.json` sidecars, or from the
//! Unicorn oracle (`oracle_bg606.py`) that executes the dumped x86-32 body
//! against the same dump's mapped memory.  No reference image, perceptual
//! metric or parameter search is involved.
//!
//! | EA | function | dump observation |
//! |---|---|---|
//! | 0x00510C90 | `sub_510C90` | 7/7 0x7C4CF4=0, 0x686370=(0x828FE8==1); qword 0x829058=0 resets the pair |
//! | 0x00546F20 | `sub_546F20` | racer0 +0x434 * 0.03125 -> 3 f32 words; +0x148 * 2.0 -> 3 f32 words |
//! | 0x00560530 | `sub_560530` | IAT 0x58F55C=GetFileAttributesA; -1 -> set_errno_nt, attrs&1 & flags&2 -> set_errno_dos(5) |
//! | 0x00567B10 | `_plib_free__0_0` | 0x5C6240=64, base nonzero; active byte only idx0 (+0x14=0) |
//! | 0x0041F360 | `sub_41F360` | 256 slot heads all 0 -> 0; 0x5CD0A0[0] into slot0 -> 1 |
//! | 0x00545020 | `sub_545020` | 0x9EDAC0=0x8C196C=0x8C1988=0 -> no release; scratch vtable+8 release |
//! | 0x0057C980 | `sub_57C980` | audio slot words + pan high bytes through the 257-entry 0x5C6884 table |
//! | 0x0047F0B0 | `sub_47F0B0` | 0x5B4742[0..7]=1, 0x5B471A[0..19]=301..319; oracle i=7..18 flips 0->1 |

#![allow(dead_code)]

pub fn r606bg_fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

// ---------------------------------------------------------------------------
// Retail code pins: each of the eight bodies has identical bytes in all seven
// dumps (SHA-256 is re-checked by verify_bg606.py).
// ---------------------------------------------------------------------------
pub const R606BG_510C90_CODE: [u8; 53] = [
    0x51, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x8B,
    0x45, 0xFC, 0x8B, 0x50, 0x04, 0x8B, 0x45, 0xFC, 0x52, 0x8B, 0x08, 0x51, 0x8B, 0x45, 0xF8, 0xE8,
    0xBC, 0xBC, 0xF5, 0xFF, 0x8B, 0x7D, 0xFC, 0xBE, 0x58, 0x90, 0x82, 0x00, 0xA5, 0xA5, 0x89, 0xEC,
    0x5D, 0x5F, 0x5E, 0x59, 0xC3,
];
pub const R606BG_510C90_CODE_FNV1A64: u64 = 0xb635a8597d4809b3;

pub const R606BG_546F20_CODE: [u8; 52] = [
    0x51, 0x89, 0xC1, 0x8B, 0x44, 0x24, 0x0C, 0x85, 0xC9, 0x7E, 0x25, 0xD9, 0x44, 0x24, 0x08, 0xD9,
    0x02, 0xD8, 0xC9, 0xD9, 0x18, 0xD9, 0x42, 0x04, 0xD8, 0xC9, 0xD9, 0x58, 0x04, 0xD9, 0x42, 0x08,
    0xD8, 0xC9, 0x83, 0xC0, 0x0C, 0x83, 0xC2, 0x0C, 0xD9, 0x58, 0xFC, 0x49, 0x75, 0xE1, 0xDD, 0xD8,
    0x59, 0xC2, 0x08, 0x00,
];
pub const R606BG_546F20_CODE_FNV1A64: u64 = 0x423b713a239bc6a5;

pub const R606BG_560530_CODE: [u8; 52] = [
    0x53, 0x51, 0x89, 0xD3, 0x50, 0x2E, 0xFF, 0x15, 0x5C, 0xF5, 0x58, 0x00, 0x83, 0xF8, 0xFF, 0x75,
    0x08, 0xE8, 0x8E, 0x8B, 0x00, 0x00, 0x59, 0x5B, 0xC3, 0xF6, 0xC3, 0x02, 0x74, 0x11, 0xA8, 0x01,
    0x74, 0x0D, 0xB8, 0x05, 0x00, 0x00, 0x00, 0xE8, 0x10, 0x8B, 0x00, 0x00, 0x59, 0x5B, 0xC3, 0x31,
    0xC0, 0x59, 0x5B, 0xC3,
];
pub const R606BG_560530_CODE_FNV1A64: u64 = 0xc72168654589ebb0;

pub const R606BG_567B10_CODE: [u8; 51] = [
    0x52, 0x8B, 0x15, 0x44, 0x62, 0x5C, 0x00, 0xF7, 0xD0, 0x85, 0xD2, 0x74, 0x1D, 0x85, 0xC0, 0x7C,
    0x19, 0x3B, 0x05, 0x40, 0x62, 0x5C, 0x00, 0x7D, 0x11, 0x89, 0xC2, 0xA1, 0x44, 0x62, 0x5C, 0x00,
    0xC1, 0xE2, 0x05, 0x01, 0xD0, 0x80, 0x38, 0x00, 0x75, 0x04, 0x31, 0xC0, 0x5A, 0xC3, 0x8B, 0x40,
    0x14, 0x5A, 0xC3,
];
pub const R606BG_567B10_CODE_FNV1A64: u64 = 0xb92cbfdef2aaf6d2;

pub const R606BG_41F360_CODE: [u8; 49] = [
    0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x55, 0xFC, 0x8D, 0x04, 0x95,
    0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0x83, 0x3C, 0xC5, 0xBC, 0xD0, 0x5C, 0x00, 0x00, 0x75, 0x07,
    0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0xC3, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A,
    0xC3,
];
pub const R606BG_41F360_CODE_FNV1A64: u64 = 0x47c15b03a2139c10;

pub const R606BG_545020_CODE: [u8; 48] = [
    0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0xE8, 0xA5, 0xA8, 0x00, 0x00, 0x3B, 0x05, 0x6C, 0x19, 0x8C,
    0x00, 0x75, 0x18, 0x8B, 0x0D, 0x88, 0x19, 0x8C, 0x00, 0x85, 0xC9, 0x74, 0x0E, 0x51, 0x8B, 0x11,
    0x31, 0xDB, 0xFF, 0x52, 0x08, 0x89, 0x1D, 0x88, 0x19, 0x8C, 0x00, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
];
pub const R606BG_545020_CODE_FNV1A64: u64 = 0xb581132e8b7608b7;

pub const R606BG_57C980_CODE: [u8; 48] = [
    0x56, 0x57, 0x89, 0xDE, 0x89, 0xCF, 0xE8, 0xB5, 0xA0, 0x00, 0x00, 0x8B, 0x16, 0x85, 0xD2, 0x7C,
    0x09, 0x8B, 0x1F, 0x85, 0xDB, 0x7C, 0x11, 0x5F, 0x5E, 0xC3, 0x6B, 0xC2, 0xFF, 0x89, 0x06, 0x8B,
    0x1F, 0x85, 0xDB, 0x7C, 0x03, 0x5F, 0x5E, 0xC3, 0x6B, 0xC3, 0xFF, 0x89, 0x07, 0x5F, 0x5E, 0xC3,
];
pub const R606BG_57C980_CODE_FNV1A64: u64 = 0xcee04f0c44a88cbf;

pub const R606BG_47F0B0_CODE: [u8; 47] = [
    0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x66, 0xC7, 0x04,
    0x45, 0x42, 0x47, 0x5B, 0x00, 0x01, 0x00, 0x8B, 0x45, 0xFC, 0x05, 0x2D, 0x01, 0x00, 0x00, 0x8B,
    0x55, 0xFC, 0x66, 0x89, 0x04, 0x55, 0x1A, 0x47, 0x5B, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
];
pub const R606BG_47F0B0_CODE_FNV1A64: u64 = 0x515eb86d05e4f5d8;

// ===========================================================================
// sub_510C90 @ 0x00510C90 -- call sub_46C970(a1, a2[0], a2[1]), then reset the
// two dwords at a2 to qword_829058.
//
//   sub_46C970: dword_686370 = dword_7C4CF4 ^ (*a1 == 1); return sub_46C900(a2)
//   sub_46C900: while (r != 0) r = dword_687B98[*(u32*)(r + 2) >> 16]();
// ===========================================================================
pub const R606BG_510C90_828FE8: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000001, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R606BG_510C90_7C4CF4: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R606BG_510C90_686370: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000001, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R606BG_510C90_QWORD_829058: u64 = 0;
pub const R606BG_510C90_829050: [[u32; 2]; 7] = [[0, 0]; 7];
pub const R606BG_510C90_DISPATCH_687B98: [u32; 6] = [
    0x0046AFA0, 0x0046AC50, 0x0046BB20, 0x0046C720, 0x0046B370, 0x0046C7F0,
];
pub const R606BG_510C90_ORACLE_RET: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R606BG_510C90_ORACLE_FLAG_AFTER: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000001, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

pub fn r606bg_46c970_flag(a1_first_dword: u32, dword_7c4cf4: u32) -> u32 {
    dword_7c4cf4 ^ u32::from(a1_first_dword == 1)
}

pub fn r606bg_510c90_pair_reset(qword_829058: u64) -> [u32; 2] {
    [qword_829058 as u32, (qword_829058 >> 32) as u32]
}

/// `sub_46C900`: walk the object chain; `node_index` is `*(u32*)(node+2)>>16`.
pub fn r606bg_46c900_walk<F, G>(head: u32, mut node_index: F, mut dispatch: G) -> u32
where
    F: FnMut(u32) -> u32,
    G: FnMut(u32) -> u32,
{
    let mut result = head;
    while result != 0 {
        result = dispatch(node_index(result));
    }
    result
}

// ===========================================================================
// sub_546F20 @ 0x00546F20 -- scale `count` 3-float vectors by a scalar.
//   EAX=count, EDX=src, [esp+4]=scale f32, [esp+8]=dst; returns dst+12*count.
//   x87 fld/fmul/fstp rounds each product once to f32, bit-identical to the
//   Rust f32 multiply on these finite dump values.
// ===========================================================================
pub const R606BG_546F20_148_BITS: [[u32; 3]; 7] = [
    [0xBF1616F5, 0x34CA0217, 0xBF4F62E7],
    [0xBF161377, 0x34C80000, 0xBF4F5E14],
    [0xBF161377, 0x34C80000, 0xBF4F5E14],
    [0xBF1616F5, 0x34CA0217, 0xBF4F62E7],
    [0xBF1616F5, 0x34CA0217, 0xBF4F62E7],
    [0x00000000, 0x00000000, 0x00000000],
    [0xBF161377, 0x34C80000, 0xBF4F5E14],
];
pub const R606BG_546F20_434_BITS: [[u32; 3]; 7] = [
    [0x00000000, 0xB6C9AC00, 0x3E2128D2],
    [0x00000000, 0x00000000, 0x00000000],
    [0x00000000, 0x00000000, 0x00000000],
    [0xB1E66666, 0xB6C63000, 0x3E1E597F],
    [0xB2666666, 0xB6C63800, 0x3E1E5901],
    [0x00000000, 0x00000000, 0x00000000],
    [0x00000000, 0x00000000, 0x00000000],
];
pub const R606BG_546F20_434_RACER1_BITS: [[u32; 3]; 7] = [
    [0x3ED66668, 0x3A2D9E00, 0x40B7613A],
    [0x00000000, 0x00000000, 0x00000000],
    [0x00000000, 0x00000000, 0x00000000],
    [0x3FD26A80, 0x3F01C38D, 0x41B0C210],
    [0x3FE2A478, 0x3F0DAB7A, 0x41B17E02],
    [0x00000000, 0x00000000, 0x00000000],
    [0x00000000, 0x00000000, 0x00000000],
];
pub const R606BG_546F20_SCALE_03125_BITS: u32 = 0x3D00_0000;
pub const R606BG_546F20_SCALE_2_BITS: u32 = 0x4000_0000;
pub const R606BG_546F20_SCALE_M2_BITS: u32 = 0xC000_0000;
pub const R606BG_546F20_OUT_434_03125: [[u32; 3]; 7] = [
    [0x00000000, 0xB449AC00, 0x3BA128D2],
    [0x00000000, 0x00000000, 0x00000000],
    [0x00000000, 0x00000000, 0x00000000],
    [0xAF666666, 0xB4463000, 0x3B9E597F],
    [0xAFE66666, 0xB4463800, 0x3B9E5901],
    [0x00000000, 0x00000000, 0x00000000],
    [0x00000000, 0x00000000, 0x00000000],
];
pub const R606BG_546F20_OUT_148_2: [[u32; 3]; 7] = [
    [0xBF9616F5, 0x354A0217, 0xBFCF62E7],
    [0xBF961377, 0x35480000, 0xBFCF5E14],
    [0xBF961377, 0x35480000, 0xBFCF5E14],
    [0xBF9616F5, 0x354A0217, 0xBFCF62E7],
    [0xBF9616F5, 0x354A0217, 0xBFCF62E7],
    [0x00000000, 0x00000000, 0x00000000],
    [0xBF961377, 0x35480000, 0xBFCF5E14],
];
pub const R606BG_546F20_OUT_434_R1_M2: [[u32; 3]; 7] = [
    [0xBF566668, 0xBAAD9E00, 0xC137613A],
    [0x80000000, 0x80000000, 0x80000000],
    [0x80000000, 0x80000000, 0x80000000],
    [0xC0526A80, 0xBF81C38D, 0xC230C210],
    [0xC062A478, 0xBF8DAB7A, 0xC2317E02],
    [0x80000000, 0x80000000, 0x80000000],
    [0x80000000, 0x80000000, 0x80000000],
];
pub const R606BG_546F20_148_9_BITS: [u32; 9] = [
    0xBF1616F5, 0x34CA0217, 0xBF4F62E7, 0x3DD14000, 0x3F7DF200, 0xBD977000, 0x3F4DBAEA, 0xBE0127BC,
    0xBF14E41D,
];
pub const R606BG_546F20_OUT_148_9_03125: [u32; 9] = [
    0xBC9616F5, 0x324A0217, 0xBCCF62E7, 0x3B514000, 0x3CFDF200, 0xBB177000, 0x3CCDBAEA, 0xBB8127BC,
    0xBC94E41D,
];
pub const R606BG_546F20_ORACLE_RET_COUNT1: u32 = 0x1001_D00C;
pub const R606BG_546F20_ORACLE_RET_COUNT3: u32 = 0x1001_D024;

/// Writes `3 * max(count, 0)` floats and returns how many floats were written
/// (the retail body returns the advanced destination pointer).
pub fn r606bg_546f20(count: i32, src: &[f32], scale: f32, dst: &mut [f32]) -> usize {
    let n = if count > 0 { count as usize } else { 0 };
    for i in 0..n * 3 {
        dst[i] = src[i] * scale;
    }
    n * 3
}

// ===========================================================================
// sub_560530 @ 0x00560530 -- file-attributes access check (EAX=path, DL=flags).
//   GetFileAttributesA(path) == -1            -> _set_errno_nt_()   -> -1
//   (flags & 2) && (attrs & 1)                -> _set_errno_dos_(5) -> -1
//   otherwise                                 -> 0
// `push eax` feeds the stdcall GetFileAttributesA, which pops its argument.
// ===========================================================================
pub const R606BG_560530_IAT_58F55C: [u32; 7] = [
    0x761A3580, 0x761A3580, 0x761A3580, 0x761A3580, 0x761A3580, 0x76733580, 0x76733580,
];
pub const R606BG_560530_IAT_58F570: [u32; 7] = [
    0x7619E2B0, 0x7619E2B0, 0x7619E2B0, 0x7619E2B0, 0x7619E2B0, 0x7672E2B0, 0x7672E2B0,
];
pub const R606BG_560530_ORACLE_CASES: [(u32, u32, u32, u8); 11] = [
    (0xFFFFFFFF, 0x00000000, 0xFFFFFFFF, 1),
    (0xFFFFFFFF, 0x00000002, 0xFFFFFFFF, 1),
    (0x00000010, 0x00000002, 0x00000000, 0),
    (0x00000011, 0x00000002, 0xFFFFFFFF, 2),
    (0x00000011, 0x00000000, 0x00000000, 0),
    (0x00000011, 0x00000001, 0x00000000, 0),
    (0x00000011, 0x00000003, 0xFFFFFFFF, 2),
    (0x00000001, 0x00000002, 0xFFFFFFFF, 2),
    (0x00000020, 0x00000002, 0x00000000, 0),
    (0x00000010, 0x00000003, 0x00000000, 0),
    (0x00000011, 0xFFFFFFFE, 0xFFFFFFFF, 2),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum R606Bg560530Outcome {
    Ok,
    ErrNt,
    ErrDosEio,
}

pub fn r606bg_560530(attrs: u32, flags: u32) -> R606Bg560530Outcome {
    if attrs == 0xFFFF_FFFF {
        R606Bg560530Outcome::ErrNt
    } else if (flags & 2) != 0 && (attrs & 1) != 0 {
        R606Bg560530Outcome::ErrDosEio
    } else {
        R606Bg560530Outcome::Ok
    }
}

pub fn r606bg_560530_ret(outcome: R606Bg560530Outcome) -> u32 {
    match outcome {
        R606Bg560530Outcome::Ok => 0,
        R606Bg560530Outcome::ErrNt | R606Bg560530Outcome::ErrDosEio => 0xFFFF_FFFF,
    }
}

pub fn r606bg_560530_kind(outcome: R606Bg560530Outcome) -> u8 {
    match outcome {
        R606Bg560530Outcome::Ok => 0,
        R606Bg560530Outcome::ErrNt => 1,
        R606Bg560530Outcome::ErrDosEio => 2,
    }
}

// ===========================================================================
// _plib_free__0_0 @ 0x00567B10 -- handle-table lookup.
//   idx = ~handle (u32); table = dword_5C6244, count = dword_5C6240 (64).
//   if table != 0 && (i32)idx >= 0 && (i32)idx < (i32)count
//      && *(u8*)(table + 32*idx) != 0  ->  *(u32*)(table + 32*idx + 0x14)
//   else 0.
// ===========================================================================
pub const R606BG_567B10_COUNT: [u32; 7] = [
    0x00000040, 0x00000040, 0x00000040, 0x00000040, 0x00000040, 0x00000040, 0x00000040,
];
pub const R606BG_567B10_BASE: [u32; 7] = [
    0x1BC20000, 0x1BB50000, 0x1BB50000, 0x1BB60000, 0x1BB40000, 0x1BCA0000, 0x18F90000,
];
pub const R606BG_567B10_ACTIVE_INDICES: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R606BG_567B10_ACTIVE_COUNT: [u32; 7] = [
    0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
];
pub const R606BG_567B10_ENTRY0_PAIRFINAL: [u32; 8] = [
    0x00000401, 0x00000E68, 0x00000005, 0x00004000, 0xFFFFFFFF, 0x00000000, 0x00068000, 0x002ECCF4,
];
pub const R606BG_567B10_HANDLES: [u32; 10] = [
    0xFFFFFFFF, 0x00000000, 0xFFFFFFFE, 0xFFFFFFC0, 0xFFFFFFBF, 0xFFFFFF00, 0x00000001, 0xFFFFFFC1,
    0x80000000, 0x7FFFFFFF,
];
pub const R606BG_567B10_ORACLE_RETS: [u32; 10] = [0; 10];
pub const R606BG_567B10_SCRATCH_VALUE14: u32 = 0x002E_CCF4;
pub const R606BG_567B10_SCRATCH_VALUE5: u32 = 0x0000_4000;
pub const R606BG_567B10_SCRATCH_RETS: [u32; 6] = [0, 0x002E_CCF4, 0x0000_4000, 0, 0, 0];

pub fn r606bg_567b10_lookup(
    handle: u32,
    count: u32,
    base: u32,
    active: &[bool],
    value: &[u32],
) -> u32 {
    let idx = !handle;
    if base != 0 && (idx as i32) >= 0 && (idx as i32) < (count as i32) {
        let i = idx as usize;
        if active[i] {
            return value[i];
        }
    }
    0
}

// ===========================================================================
// sub_41F360 @ 0x0041F360 -- `return dword_5CD0BC[6 * a1] != 0;` (stride 24 B).
// ===========================================================================
pub const R606BG_41F360_SLOT_HEAD_NONZERO: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R606BG_41F360_SLOT_HEAD_FIRST8: [[u32; 8]; 7] = [
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
];
pub const R606BG_41F360_SFX_NONZERO: [u32; 7] = [
    0x00000033, 0x00000033, 0x00000033, 0x00000033, 0x00000033, 0x00000000, 0x00000033,
];
pub const R606BG_41F360_SFX_FIRST8: [[u32; 8]; 7] = [
    [
        0x05C35B20, 0x05C35F38, 0x05C36288, 0x05C36318, 0x05C36488, 0x05C368A0, 0x05C36CB8,
        0x00000000,
    ],
    [
        0x032A5B20, 0x032A5F38, 0x032A6288, 0x032A6318, 0x032A6488, 0x032A68A0, 0x032A6CB8,
        0x00000000,
    ],
    [
        0x03355B20, 0x03355F38, 0x03356288, 0x03356318, 0x03356488, 0x033568A0, 0x03356CB8,
        0x00000000,
    ],
    [
        0x032C5B20, 0x032C5F38, 0x032C6288, 0x032C6318, 0x032C6488, 0x032C68A0, 0x032C6CB8,
        0x00000000,
    ],
    [
        0x032A5B20, 0x032A5F38, 0x032A6288, 0x032A6318, 0x032A6488, 0x032A68A0, 0x032A6CB8,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x03225B20, 0x03225F38, 0x03226288, 0x03226318, 0x03226488, 0x032268A0, 0x03226CB8,
        0x00000000,
    ],
];
pub const R606BG_41F360_FREE_SLOT: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R606BG_41F360_41E9F0_0_RET: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x000000FF, 0x00000000,
];
pub const R606BG_41F360_SLOT0_HEAD_AFTER: [u32; 7] = [
    0x05C35B20, 0x032A5B20, 0x03355B20, 0x032C5B20, 0x032A5B20, 0x00000000, 0x03225B20,
];
pub const R606BG_41F360_PRED_AFTER_0: [u32; 7] = [
    0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000000, 0x00000001,
];
pub const R606BG_41F360_PRED_AFTER_1: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

pub fn r606bg_41f360(slot_head: u32) -> u32 {
    u32::from(slot_head != 0)
}

// ===========================================================================
// sub_545020 @ 0x00545020 -- release the audio object when the clock matches.
//   result = sub_54F8D0() = dword_9EDAC0
//   if result == dword_8C196C && dword_8C1988 != 0 {
//       result = (*(vtable + 8))(dword_8C1988);   // one stack arg, __thiscall
//       dword_8C1988 = 0;
//   }
// ===========================================================================
pub const R606BG_545020_9EDAC0: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R606BG_545020_8C196C: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R606BG_545020_8C1988: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R606BG_545020_ORACLE_RET: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R606BG_545020_SCRATCH: [(u32, u32, u32, u32, u32); 5] = [
    (0x00000000, 0x00000000, 1, 0x00001234, 0x00000000),
    (0x00000000, 0x00000001, 1, 0x00000000, 0x1001D000),
    (0x00000000, 0x00000000, 0, 0x00000000, 0x00000000),
    (0x00000077, 0x00000077, 1, 0x00001234, 0x00000000),
    (0x00000077, 0x00000078, 1, 0x00000077, 0x1001D000),
];

pub fn r606bg_545020_should_release(current: u32, d_8c196c: u32, d_8c1988: u32) -> bool {
    current == d_8c196c && d_8c1988 != 0
}

pub fn r606bg_545020_return(current: u32, d_8c196c: u32, d_8c1988: u32, release_ret: u32) -> u32 {
    if r606bg_545020_should_release(current, d_8c196c, d_8c1988) {
        release_ret
    } else {
        current
    }
}

// ===========================================================================
// sub_57C980 @ 0x0057C980 -- stereo pan/volume helper (ECX=a1 ptr, EBX=a2 ptr,
// EAX/EDX = angle/scale for the inlined callee sub_586A40).
//
// sub_586A40 @ 0x00586A40 (executed from the same dump):
//   x = (i32)eax >> 6;  maskA = -(bit8(x)); maskB = -(bit9(x));
//   idx = (((x ^ maskA) & 0xFF) - maskA) & 0xFFFFFFFF;   // 0..256
//   v8 = sign_correct(0x5C6884[idx], maskB);
//   *a4 = clamp_signed(((0x10000 - v8) * edx) >> 16, 127);
//   *a3 = clamp_signed(((v8 + 0x10000) * edx) >> 16, 127);
//   return the *unclamped* *a4 value (0..65535).
// sub_57C980 then abs-normalises *a2 and *a1 (both are already 0..127, so
// those branches are defensive) and returns the last abs or the raw result.
// ===========================================================================
pub const R606BG_57C980_TABLE_5C6884: [u32; 257] = [
    0x00000000, 0x00000192, 0x00000324, 0x000004B6, 0x00000648, 0x000007DA, 0x0000096C, 0x00000AFE,
    0x00000C8F, 0x00000E21, 0x00000FB2, 0x00001144, 0x000012D5, 0x00001466, 0x000015F6, 0x00001787,
    0x00001917, 0x00001AA7, 0x00001C37, 0x00001DC7, 0x00001F56, 0x000020E5, 0x00002273, 0x00002402,
    0x00002590, 0x0000271D, 0x000028AA, 0x00002A37, 0x00002BC4, 0x00002D50, 0x00002EDB, 0x00003066,
    0x000031F1, 0x0000337B, 0x00003505, 0x0000368E, 0x00003817, 0x0000399F, 0x00003B26, 0x00003CAD,
    0x00003E33, 0x00003FB9, 0x0000413E, 0x000042C3, 0x00004447, 0x000045CA, 0x0000474D, 0x000048CE,
    0x00004A50, 0x00004BD0, 0x00004D50, 0x00004ECF, 0x0000504D, 0x000051CA, 0x00005347, 0x000054C3,
    0x0000563E, 0x000057B8, 0x00005931, 0x00005AAA, 0x00005C22, 0x00005D98, 0x00005F0E, 0x00006083,
    0x000061F7, 0x0000636A, 0x000064DC, 0x0000664D, 0x000067BD, 0x0000692D, 0x00006A9B, 0x00006C08,
    0x00006D74, 0x00006EDF, 0x00007049, 0x000071B1, 0x00007319, 0x00007480, 0x000075E5, 0x0000774A,
    0x000078AD, 0x00007A0F, 0x00007B70, 0x00007CD0, 0x00007E2E, 0x00007F8B, 0x000080E7, 0x00008242,
    0x0000839C, 0x000084F4, 0x0000864B, 0x000087A1, 0x000088F5, 0x00008A48, 0x00008B9A, 0x00008CEA,
    0x00008E39, 0x00008F87, 0x000090D3, 0x0000921E, 0x00009368, 0x000094B0, 0x000095F6, 0x0000973C,
    0x0000987F, 0x000099C1, 0x00009B02, 0x00009C42, 0x00009D7F, 0x00009EBC, 0x00009FF6, 0x0000A12F,
    0x0000A267, 0x0000A39D, 0x0000A4D2, 0x0000A605, 0x0000A736, 0x0000A866, 0x0000A994, 0x0000AAC0,
    0x0000ABEB, 0x0000AD14, 0x0000AE3B, 0x0000AF61, 0x0000B085, 0x0000B1A8, 0x0000B2C8, 0x0000B3E7,
    0x0000B504, 0x0000B620, 0x0000B73A, 0x0000B852, 0x0000B968, 0x0000BA7C, 0x0000BB8F, 0x0000BCA0,
    0x0000BDAE, 0x0000BEBC, 0x0000BFC7, 0x0000C0D0, 0x0000C1D8, 0x0000C2DE, 0x0000C3E1, 0x0000C4E3,
    0x0000C5E3, 0x0000C6E2, 0x0000C7DE, 0x0000C8D8, 0x0000C9D1, 0x0000CAC7, 0x0000CBBB, 0x0000CCAE,
    0x0000CD9F, 0x0000CE8D, 0x0000CF7A, 0x0000D064, 0x0000D14D, 0x0000D233, 0x0000D318, 0x0000D3FA,
    0x0000D4DB, 0x0000D5B9, 0x0000D695, 0x0000D770, 0x0000D848, 0x0000D91E, 0x0000D9F2, 0x0000DAC4,
    0x0000DB94, 0x0000DC61, 0x0000DD2D, 0x0000DDF6, 0x0000DEBE, 0x0000DF83, 0x0000E046, 0x0000E106,
    0x0000E1C5, 0x0000E282, 0x0000E33C, 0x0000E3F4, 0x0000E4AA, 0x0000E55E, 0x0000E60F, 0x0000E6BE,
    0x0000E76B, 0x0000E816, 0x0000E8BF, 0x0000E965, 0x0000EA09, 0x0000EAAB, 0x0000EB4B, 0x0000EBE8,
    0x0000EC83, 0x0000ED1C, 0x0000EDB2, 0x0000EE46, 0x0000EED8, 0x0000EF68, 0x0000EFF5, 0x0000F080,
    0x0000F109, 0x0000F18F, 0x0000F213, 0x0000F294, 0x0000F314, 0x0000F391, 0x0000F40B, 0x0000F484,
    0x0000F4FA, 0x0000F56D, 0x0000F5DE, 0x0000F64D, 0x0000F6BA, 0x0000F724, 0x0000F78B, 0x0000F7F1,
    0x0000F853, 0x0000F8B4, 0x0000F912, 0x0000F96E, 0x0000F9C7, 0x0000FA1E, 0x0000FA72, 0x0000FAC5,
    0x0000FB14, 0x0000FB61, 0x0000FBAC, 0x0000FBF5, 0x0000FC3B, 0x0000FC7E, 0x0000FCBF, 0x0000FCFE,
    0x0000FD3A, 0x0000FD74, 0x0000FDAB, 0x0000FDE0, 0x0000FE13, 0x0000FE43, 0x0000FE70, 0x0000FE9B,
    0x0000FEC4, 0x0000FEEA, 0x0000FF0E, 0x0000FF2F, 0x0000FF4E, 0x0000FF6A, 0x0000FF84, 0x0000FF9C,
    0x0000FFB1, 0x0000FFC3, 0x0000FFD3, 0x0000FFE1, 0x0000FFEC, 0x0000FFF4, 0x0000FFFB, 0x0000FFFE,
    0x00010000,
];
pub const R606BG_57C980_SLOT_WORDS_PAIRFINAL: [u16; 16] = [
    0, 64, 0, 1280, 64, 0, 0, 0, 31769, 63077, 12458, 13357, 0, 36679, 0, 0,
];
pub const R606BG_57C980_PAN_HIGHBYTE_PAIRFINAL: [i32; 8] = [7, 0, 4, 0, 0, 0, 0, -5];
pub const R606BG_57C980_ORACLE_CASES: [[(i32, i32, i32, u32, u32); 7]; 7] = [
    [
        (64, 7, 6, 7, 6),
        (1280, 4, 3, 4, 3),
        (31769, -5, 65531, 127, 127),
        (63077, 7, 8, 5, 8),
        (12458, -5, 65535, 127, 127),
        (13357, 4, 0, 7, 0),
        (0, 0, 0, 0, 0),
    ],
    [
        (0, 7, 7, 7, 7),
        (1344, 0, 0, 0, 0),
        (5143, -4, 65533, 127, 127),
        (11152, 7, 0, 13, 0),
        (2640, -4, 65532, 127, 127),
        (0, 0, 0, 0, 0),
        (0, 0, 0, 0, 0),
    ],
    [
        (0, 12, 12, 12, 12),
        (1344, 0, 0, 0, 0),
        (0, -4, 65532, 127, 127),
        (41693, 12, 21, 2, 21),
        (20033, -4, 65535, 127, 127),
        (12316, 0, 0, 0, 0),
        (0, 0, 0, 0, 0),
    ],
    [
        (192, 7, 6, 7, 6),
        (384, 4, 3, 4, 3),
        (37834, -5, 65528, 127, 127),
        (13545, 7, 0, 13, 0),
        (0, -5, 65531, 127, 127),
        (0, 4, 4, 4, 4),
        (0, 0, 0, 0, 0),
    ],
    [
        (256, 7, 6, 7, 6),
        (448, 4, 3, 4, 3),
        (0, -5, 65531, 127, 127),
        (39705, 7, 11, 2, 11),
        (61306, -5, 65529, 127, 127),
        (0, 4, 4, 4, 4),
        (0, 0, 0, 0, 0),
    ],
    [
        (0, 37, 37, 37, 37),
        (0, 0, 0, 0, 0),
        (0, -1, 65535, 127, 127),
        (0, 37, 37, 37, 37),
        (0, -1, 65535, 127, 127),
        (0, 0, 0, 0, 0),
        (0, 0, 0, 0, 0),
    ],
    [
        (0, 0, 0, 0, 0),
        (0, 4, 4, 4, 4),
        (1344, -1, 65535, 127, 127),
        (64, 0, 0, 0, 0),
        (0, -1, 65535, 127, 127),
        (0, 4, 4, 4, 4),
        (0, 0, 0, 0, 0),
    ],
];

pub fn r606bg_586a40(eax: i32, edx: i32, table: &[u32; 257]) -> (u32, u32, u32) {
    let x = (eax >> 6) as u32;
    let ah0 = (x >> 8) & 0xFF;
    let edx_mask = 0u32.wrapping_sub((ah0 >> 1) & 1); // CF of `shl ah, 7`
    let ah1 = (ah0 << 7) & 0xFF;
    let ecx_mask = 0u32.wrapping_sub((ah1 >> 7) & 1); // CF of `add ah, ah`
    let idx = ((x ^ ecx_mask) & 0xFF).wrapping_sub(ecx_mask) as usize;
    let v = table[idx];
    let v8 = (v ^ edx_mask).wrapping_sub(edx_mask) as i32;

    let first = (0x10000u32.wrapping_sub(v8 as u32)).wrapping_mul(edx as u32) >> 16;
    let mut out_a2 = first;
    if (first as i32) > 0x7F {
        out_a2 = 127;
    }
    let second = (edx as u32).wrapping_mul((v8 as u32).wrapping_add(0x10000)) >> 16;
    let mut out_a1 = second;
    if (second as i32) > 0x7F {
        out_a1 = 127;
    }
    (first, out_a1, out_a2)
}

/// The abs-normalisation tail of sub_57C980 (0x57C98B..0x57C9AF).
pub fn r606bg_57c980_abs(result: i32, a1: &mut i32, a2: &mut i32) -> i32 {
    if *a2 < 0 {
        *a2 = -*a2;
        if *a1 < 0 {
            *a1 = -*a1;
            return *a1;
        }
        return *a2;
    }
    if *a1 < 0 {
        *a1 = -*a1;
        return *a1;
    }
    result
}

pub fn r606bg_57c980(eax: i32, edx: i32, a1: &mut i32, a2: &mut i32, table: &[u32; 257]) -> i32 {
    let (result, out_a1, out_a2) = r606bg_586a40(eax, edx, table);
    *a1 = out_a1 as i32;
    *a2 = out_a2 as i32;
    r606bg_57c980_abs(result as i32, a1, a2)
}

// ===========================================================================
// sub_47F0B0 @ 0x0047F0B0 -- enable one of the 19 sound/event slots.
//   word_5B4742[i] = 1;  word_5B471A[i] = (u16)(i + 301);  return i + 301.
// ===========================================================================
pub const R606BG_47F0B0_WORD_5B4742: [[u16; 19]; 7] = [
    [1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
];
pub const R606BG_47F0B0_WORD_5B471A: [[u16; 19]; 7] = [
    [
        301, 302, 303, 304, 305, 306, 307, 308, 309, 310, 311, 312, 313, 314, 315, 316, 317, 318,
        319,
    ],
    [
        301, 302, 303, 304, 305, 306, 307, 308, 309, 310, 311, 312, 313, 314, 315, 316, 317, 318,
        319,
    ],
    [
        301, 302, 303, 304, 305, 306, 307, 308, 309, 310, 311, 312, 313, 314, 315, 316, 317, 318,
        319,
    ],
    [
        301, 302, 303, 304, 305, 306, 307, 308, 309, 310, 311, 312, 313, 314, 315, 316, 317, 318,
        319,
    ],
    [
        301, 302, 303, 304, 305, 306, 307, 308, 309, 310, 311, 312, 313, 314, 315, 316, 317, 318,
        319,
    ],
    [
        301, 302, 303, 304, 305, 306, 307, 308, 309, 310, 311, 312, 313, 314, 315, 316, 317, 318,
        319,
    ],
    [
        301, 302, 303, 304, 305, 306, 307, 308, 309, 310, 311, 312, 313, 314, 315, 316, 317, 318,
        319,
    ],
];
pub const R606BG_47F0B0_ORACLE_POST_4742: [u16; 19] =
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1];
pub const R606BG_47F0B0_ORACLE_POST_471A: [u16; 19] = [
    301, 302, 303, 304, 305, 306, 307, 308, 309, 310, 311, 312, 313, 314, 315, 316, 317, 318, 319,
];
pub const R606BG_47F0B0_ORACLE_RET: [u32; 19] = [
    301, 302, 303, 304, 305, 306, 307, 308, 309, 310, 311, 312, 313, 314, 315, 316, 317, 318, 319,
];

pub fn r606bg_47f0b0(i: u32) -> (u16, u16, u32) {
    let ret = i.wrapping_add(301);
    (1u16, ret as u16, ret)
}

pub fn r606bg_47f0b0_apply(flags: &mut [u16; 19], tags: &mut [u16; 19], i: usize) -> u32 {
    let (flag, tag, ret) = r606bg_47f0b0(i as u32);
    flags[i] = flag;
    tags[i] = tag;
    ret
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r606bg_code_pins_match_all_seven_dump_hashes() {
        assert_eq!(
            r606bg_fnv1a64(&R606BG_510C90_CODE),
            R606BG_510C90_CODE_FNV1A64
        );
        assert_eq!(
            r606bg_fnv1a64(&R606BG_546F20_CODE),
            R606BG_546F20_CODE_FNV1A64
        );
        assert_eq!(
            r606bg_fnv1a64(&R606BG_560530_CODE),
            R606BG_560530_CODE_FNV1A64
        );
        assert_eq!(
            r606bg_fnv1a64(&R606BG_567B10_CODE),
            R606BG_567B10_CODE_FNV1A64
        );
        assert_eq!(
            r606bg_fnv1a64(&R606BG_41F360_CODE),
            R606BG_41F360_CODE_FNV1A64
        );
        assert_eq!(
            r606bg_fnv1a64(&R606BG_545020_CODE),
            R606BG_545020_CODE_FNV1A64
        );
        assert_eq!(
            r606bg_fnv1a64(&R606BG_57C980_CODE),
            R606BG_57C980_CODE_FNV1A64
        );
        assert_eq!(
            r606bg_fnv1a64(&R606BG_47F0B0_CODE),
            R606BG_47F0B0_CODE_FNV1A64
        );
        assert_eq!(R606BG_510C90_CODE.len(), 53);
        assert_eq!(R606BG_546F20_CODE.len(), 52);
        assert_eq!(R606BG_560530_CODE.len(), 52);
        assert_eq!(R606BG_567B10_CODE.len(), 51);
        assert_eq!(R606BG_41F360_CODE.len(), 49);
        assert_eq!(R606BG_545020_CODE.len(), 48);
        assert_eq!(R606BG_57C980_CODE.len(), 48);
        assert_eq!(R606BG_47F0B0_CODE.len(), 47);
    }

    #[test]
    fn r606bg_510c90_matches_dump_globals_and_oracle() {
        for i in 0..7 {
            let flag = r606bg_46c970_flag(R606BG_510C90_828FE8[i], R606BG_510C90_7C4CF4[i]);
            assert_eq!(flag, R606BG_510C90_686370[i]);
            assert_eq!(flag, R606BG_510C90_ORACLE_FLAG_AFTER[i]);
            assert_eq!(
                r606bg_510c90_pair_reset(R606BG_510C90_QWORD_829058),
                R606BG_510C90_829050[i]
            );
            assert_eq!(R606BG_510C90_ORACLE_RET[i], 0);
            // The dump-observed a2[0] (dword_829050) is 0 in all seven dumps.
            let mut idx = |_p: u32| -> u32 { 0 };
            let mut disp = |_i: u32| -> u32 { 0 };
            assert_eq!(
                r606bg_46c900_walk(R606BG_510C90_829050[i][0], &mut idx, &mut disp),
                0
            );
        }
        assert_eq!(R606BG_510C90_686370, [0, 0, 1, 0, 0, 0, 0]);
        assert_eq!(R606BG_510C90_7C4CF4, [0; 7]);
        assert_eq!(R606BG_510C90_828FE8, [0, 0, 1, 0, 0, 0, 0]);
        assert_eq!(
            R606BG_510C90_DISPATCH_687B98,
            [0x46AFA0, 0x46AC50, 0x46BB20, 0x46C720, 0x46B370, 0x46C7F0]
        );
        // Oracle scratch chain: node A (index 1) -> node B (index 2) -> 0.
        let nodes = [(0x1001D000u32, 1u32), (0x1001E000u32, 2u32)];
        let mut node_index = |p: u32| -> u32 {
            nodes
                .iter()
                .find(|(a, _)| *a == p)
                .map(|(_, i)| *i)
                .unwrap_or(0)
        };
        let mut dispatch = |i: u32| -> u32 {
            match i {
                1 => 0x1001E000,
                _ => 0,
            }
        };
        assert_eq!(
            r606bg_46c900_walk(0x1001D000, &mut node_index, &mut dispatch),
            0
        );
    }

    #[test]
    fn r606bg_546f20_matches_dump_racer_vectors_and_oracle() {
        for i in 0..7 {
            let mut dst = [0f32; 3];
            let src = R606BG_546F20_434_BITS[i].map(f32::from_bits);
            let n = r606bg_546f20(
                1,
                &src,
                f32::from_bits(R606BG_546F20_SCALE_03125_BITS),
                &mut dst,
            );
            assert_eq!(n, 3);
            assert_eq!(dst.map(f32::to_bits), R606BG_546F20_OUT_434_03125[i]);

            let mut dst = [0f32; 3];
            let src = R606BG_546F20_148_BITS[i].map(f32::from_bits);
            let n = r606bg_546f20(
                1,
                &src,
                f32::from_bits(R606BG_546F20_SCALE_2_BITS),
                &mut dst,
            );
            assert_eq!(n, 3);
            assert_eq!(dst.map(f32::to_bits), R606BG_546F20_OUT_148_2[i]);

            let mut dst = [0f32; 3];
            let src = R606BG_546F20_434_RACER1_BITS[i].map(f32::from_bits);
            let n = r606bg_546f20(
                1,
                &src,
                f32::from_bits(R606BG_546F20_SCALE_M2_BITS),
                &mut dst,
            );
            assert_eq!(n, 3);
            assert_eq!(dst.map(f32::to_bits), R606BG_546F20_OUT_434_R1_M2[i]);
        }
        let mut dst9 = [0f32; 9];
        let src9 = R606BG_546F20_148_9_BITS.map(f32::from_bits);
        let n = r606bg_546f20(
            3,
            &src9,
            f32::from_bits(R606BG_546F20_SCALE_03125_BITS),
            &mut dst9,
        );
        assert_eq!(n, 9);
        assert_eq!(dst9.map(f32::to_bits), R606BG_546F20_OUT_148_9_03125);
        let mut untouched = [1.5f32; 3];
        assert_eq!(r606bg_546f20(0, &[2.0; 3], 2.0, &mut untouched), 0);
        assert_eq!(untouched, [1.5; 3]);
        assert_eq!(r606bg_546f20(-1, &[2.0; 3], 2.0, &mut untouched), 0);
        assert_eq!(untouched, [1.5; 3]);
        assert_eq!(R606BG_546F20_ORACLE_RET_COUNT1, 0x1001_D00C);
        assert_eq!(R606BG_546F20_ORACLE_RET_COUNT3, 0x1001_D024);
    }

    #[test]
    fn r606bg_560530_matches_dump_iat_and_oracle() {
        assert_eq!(
            R606BG_560530_IAT_58F55C,
            [0x761A3580, 0x761A3580, 0x761A3580, 0x761A3580, 0x761A3580, 0x76733580, 0x76733580]
        );
        assert_eq!(
            R606BG_560530_IAT_58F570,
            [0x7619E2B0, 0x7619E2B0, 0x7619E2B0, 0x7619E2B0, 0x7619E2B0, 0x7672E2B0, 0x7672E2B0]
        );
        for &(attrs, flags, ret, kind) in R606BG_560530_ORACLE_CASES.iter() {
            let outcome = r606bg_560530(attrs, flags);
            assert_eq!(
                r606bg_560530_ret(outcome),
                ret,
                "attrs={attrs:#x} flags={flags:#x}"
            );
            assert_eq!(r606bg_560530_kind(outcome), kind);
        }
        assert_eq!(r606bg_560530(0xFFFFFFFF, 0), R606Bg560530Outcome::ErrNt);
        assert_eq!(r606bg_560530(0x11, 2), R606Bg560530Outcome::ErrDosEio);
        assert_eq!(r606bg_560530(0x11, 1), R606Bg560530Outcome::Ok);
        assert_eq!(r606bg_560530(0x20, 2), R606Bg560530Outcome::Ok);
    }

    #[test]
    fn r606bg_567b10_matches_dump_handle_table_and_oracle() {
        let entry0 = R606BG_567B10_ENTRY0_PAIRFINAL;
        assert_eq!(entry0[0] & 0xFF, 1);
        assert_eq!(entry0[5], 0);
        for i in 0..7 {
            assert_eq!(R606BG_567B10_COUNT[i], 64);
            assert_ne!(R606BG_567B10_BASE[i], 0);
            assert_eq!(R606BG_567B10_ACTIVE_COUNT[i], 1);
            assert_eq!(R606BG_567B10_ACTIVE_INDICES[i], 0);
            let mut active = [false; 64];
            active[0] = (entry0[0] & 0xFF) != 0;
            let mut value = [0u32; 64];
            value[0] = entry0[5];
            for (j, &h) in R606BG_567B10_HANDLES.iter().enumerate() {
                let got = r606bg_567b10_lookup(
                    h,
                    R606BG_567B10_COUNT[i],
                    R606BG_567B10_BASE[i],
                    &active,
                    &value,
                );
                assert_eq!(got, R606BG_567B10_ORACLE_RETS[j]);
            }
        }
        // Oracle scratch table (copied from the pairfinal dump, selectively edited).
        let mut active = [false; 64];
        active[0] = true;
        let mut value = [0u32; 64];
        value[0] = 0;
        let base = 0x1001_D000u32;
        assert_eq!(
            r606bg_567b10_lookup(0xFFFFFFFF, 64, base, &active, &value),
            R606BG_567B10_SCRATCH_RETS[0]
        );
        value[0] = entry0[7];
        assert_eq!(value[0], R606BG_567B10_SCRATCH_VALUE14);
        assert_eq!(
            r606bg_567b10_lookup(0xFFFFFFFF, 64, base, &active, &value),
            R606BG_567B10_SCRATCH_RETS[1]
        );
        active[5] = true;
        value[5] = entry0[3];
        assert_eq!(value[5], R606BG_567B10_SCRATCH_VALUE5);
        assert_eq!(
            r606bg_567b10_lookup(!5u32, 64, base, &active, &value),
            R606BG_567B10_SCRATCH_RETS[2]
        );
        assert_eq!(
            r606bg_567b10_lookup(!5u32, 5, base, &active, &value),
            R606BG_567B10_SCRATCH_RETS[3]
        );
        assert_eq!(
            r606bg_567b10_lookup(0xFFFFFFFF, 64, 0, &active, &value),
            R606BG_567B10_SCRATCH_RETS[4]
        );
        active[0] = false;
        assert_eq!(
            r606bg_567b10_lookup(0xFFFFFFFF, 64, base, &active, &value),
            R606BG_567B10_SCRATCH_RETS[5]
        );
        assert_eq!(!0xFFFFFFFFu32, 0);
        assert_eq!(!0u32, 0xFFFF_FFFF);
    }

    #[test]
    fn r606bg_41f360_matches_dump_slot_table_and_oracle() {
        for i in 0..7 {
            assert_eq!(R606BG_41F360_SLOT_HEAD_NONZERO[i], 0);
            assert_eq!(R606BG_41F360_SLOT_HEAD_FIRST8[i], [0; 8]);
            assert_eq!(R606BG_41F360_FREE_SLOT[i], 0);
            for j in 0..8 {
                let head = R606BG_41F360_SFX_FIRST8[i][j];
                assert_eq!(r606bg_41f360(head), u32::from(head != 0));
            }
            let expected_ret = if R606BG_41F360_SFX_FIRST8[i][0] != 0 {
                0
            } else {
                255
            };
            assert_eq!(R606BG_41F360_41E9F0_0_RET[i], expected_ret);
            let expected_head = if expected_ret == 0 {
                R606BG_41F360_SFX_FIRST8[i][0]
            } else {
                0
            };
            assert_eq!(R606BG_41F360_SLOT0_HEAD_AFTER[i], expected_head);
            assert_eq!(
                r606bg_41f360(R606BG_41F360_SLOT0_HEAD_AFTER[i]),
                R606BG_41F360_PRED_AFTER_0[i]
            );
            assert_eq!(R606BG_41F360_PRED_AFTER_1[i], 0);
        }
        assert_eq!(R606BG_41F360_SFX_NONZERO, [51, 51, 51, 51, 51, 0, 51]);
    }

    #[test]
    fn r606bg_545020_matches_dump_globals_and_oracle() {
        for i in 0..7 {
            assert_eq!(R606BG_545020_9EDAC0[i], 0);
            assert_eq!(R606BG_545020_8C196C[i], 0);
            assert_eq!(R606BG_545020_8C1988[i], 0);
            assert!(!r606bg_545020_should_release(
                R606BG_545020_9EDAC0[i],
                R606BG_545020_8C196C[i],
                R606BG_545020_8C1988[i]
            ));
            assert_eq!(
                r606bg_545020_return(
                    R606BG_545020_9EDAC0[i],
                    R606BG_545020_8C196C[i],
                    R606BG_545020_8C1988[i],
                    0x1234
                ),
                R606BG_545020_ORACLE_RET[i]
            );
        }
        for &(nine, c196c, has_ptr, ret, post) in R606BG_545020_SCRATCH.iter() {
            let ptr = if has_ptr != 0 { 0x1001_D000 } else { 0 };
            let release = r606bg_545020_should_release(nine, c196c, ptr);
            assert_eq!(release, has_ptr != 0 && nine == c196c);
            assert_eq!(r606bg_545020_return(nine, c196c, ptr, 0x1234), ret);
            let expected_post = if release { 0 } else { ptr };
            assert_eq!(post, expected_post);
        }
    }

    #[test]
    fn r606bg_57c980_matches_dump_audio_table_and_oracle() {
        assert_eq!(R606BG_57C980_TABLE_5C6884[0], 0);
        assert_eq!(R606BG_57C980_TABLE_5C6884[1], 0x192);
        assert_eq!(R606BG_57C980_TABLE_5C6884[240], 0xFEC4);
        assert_eq!(R606BG_57C980_TABLE_5C6884[256], 0x10000);
        assert_eq!(R606BG_57C980_SLOT_WORDS_PAIRFINAL[1], 64);
        assert_eq!(R606BG_57C980_SLOT_WORDS_PAIRFINAL[8], 31769);
        assert_eq!(R606BG_57C980_PAN_HIGHBYTE_PAIRFINAL[0], 7);
        assert_eq!(R606BG_57C980_PAN_HIGHBYTE_PAIRFINAL[7], -5);
        for cases in R606BG_57C980_ORACLE_CASES.iter() {
            for &(eax, edx, ret, a1, a2) in cases.iter() {
                let mut m1 = 0i32;
                let mut m2 = 0i32;
                let r = r606bg_57c980(eax, edx, &mut m1, &mut m2, &R606BG_57C980_TABLE_5C6884);
                assert_eq!(r, ret, "eax={eax} edx={edx}");
                assert_eq!(m1 as u32, a1);
                assert_eq!(m2 as u32, a2);
                assert!(m1 >= 0 && m1 <= 127);
                assert!(m2 >= 0 && m2 <= 127);
            }
        }
        // Defensive abs tail (not reachable through sub_586A40: *a1,*a2 are 0..127).
        let (mut a1, mut a2) = (3, 4);
        assert_eq!(r606bg_57c980_abs(5, &mut a1, &mut a2), 5);
        let (mut a1, mut a2) = (-3, 4);
        assert_eq!(r606bg_57c980_abs(5, &mut a1, &mut a2), 3);
        assert_eq!(a1, 3);
        let (mut a1, mut a2) = (3, -4);
        assert_eq!(r606bg_57c980_abs(5, &mut a1, &mut a2), 4);
        assert_eq!(a2, 4);
        let (mut a1, mut a2) = (-3, -4);
        assert_eq!(r606bg_57c980_abs(5, &mut a1, &mut a2), 3);
        assert_eq!((a1, a2), (3, 4));
    }

    #[test]
    fn r606bg_47f0b0_matches_dump_word_arrays_and_oracle() {
        for i in 0..7 {
            assert_eq!(R606BG_47F0B0_WORD_5B4742[i], R606BG_47F0B0_WORD_5B4742[0]);
            assert_eq!(R606BG_47F0B0_WORD_5B471A[i], R606BG_47F0B0_WORD_5B471A[0]);
        }
        let mut flags = R606BG_47F0B0_WORD_5B4742[0];
        let mut tags = R606BG_47F0B0_WORD_5B471A[0];
        for i in 0..7 {
            assert_eq!(flags[i], 1);
            assert_eq!(tags[i], (301 + i) as u16);
        }
        for i in 7..19 {
            assert_eq!(flags[i], 0);
            assert_eq!(tags[i], (301 + i) as u16);
        }
        for i in 7..19 {
            let ret = r606bg_47f0b0_apply(&mut flags, &mut tags, i);
            assert_eq!(ret, R606BG_47F0B0_ORACLE_RET[i]);
            assert_eq!(flags[i], 1);
            assert_eq!(tags[i], (301 + i) as u16);
        }
        assert_eq!(flags, R606BG_47F0B0_ORACLE_POST_4742);
        assert_eq!(tags, R606BG_47F0B0_ORACLE_POST_471A);
        for i in 0..19 {
            let (flag, tag, ret) = r606bg_47f0b0(i as u32);
            assert_eq!(flag, 1);
            assert_eq!(tag, (301 + i) as u16);
            assert_eq!(ret, R606BG_47F0B0_ORACLE_RET[i]);
        }
        // (i+301) is truncated to u16 for the tag, returned untruncated.
        let (_, tag, ret) = r606bg_47f0b0(0xFFFF);
        assert_eq!(ret, 0xFFFF + 301);
        assert_eq!(tag, ((0xFFFF + 301) & 0xFFFF) as u16);
    }
}
