//! Round 598 Batch E -- dump-numeric alignment of eight small high-caller helpers.
//!
//! Evidence is limited to the Hex-Rays decompilation in
//! `re/decompiled/all/*.c`, the matching 32-bit bodies in
//! `re/ida/bin/nfs4.exe` (image base `0x400000`), the five sparse RDC dumps
//! `build/rdc/{pairfinal,gstatecheck,gstatecheck2,inputlive,inputlive2}.full.bin`,
//! the two capture dumps
//! `build/recon/agent_round594/capture_A/attempt6/dialog_snapshot.full.bin` and
//! `build/recon/agent_round595/capture_C/pause_snapshot.full.bin`, and the two
//! state JSONs `docs/data/{pairfinal_state,gstate_frame1435_state}.json`.
//! No reference image, MAE or SSIM input is used.
//!
//! Every VA below is addressed through that dump's `*.full.bin.ranges.json`
//! sidecar; the packed `full.bin` files are sparse and are *never* indexed by
//! VA directly.  The repository-side re-reader is
//! `build/recon/agent_round598/batch_e/verify_dump_align598_e.py`.
//!
//! Table of dump observations:
//! - `sub_46E9D0`: slots are empty in all seven dumps (`dword_689DB0=0`,
//!   `dword_689DAE=0`, the 30 `dword_689488` entries and 30 x 136-byte records
//!   are zero, `dword_741CC4=0xFFFFFFFF`) so callers are gated off and only
//!   the negative-sign passthrough is observable.
//! - `sub_488450`: dialog594 manager `0x6D70CC` count(+0x84)=2 with index array
//!   `0x67E4D78=[0,1]` (index 0/1 give 0/1, index 2 gives -1); manager
//!   `0x6D752C` count=3 array `0x67E4CA0=[0,1,2]`; `0x6C11B4` count 0 -> -1.
//! - `sub_52C680`: all seven dumps have input `dword_7C4CEC=2` and mapped
//!   output `dword_7C4CE8=0`.
//! - `_plib_malloc__0_0`: all seven dumps have `dword_5C6240=64`, live table
//!   `dword_5C6244`, slot 0 used=1 kind=4; slots 1..3 used=0 with stale
//!   kind=4, so only handle `~0` returns 4.
//! - `sub_537910`: dialog594 scratch stores a1=355.0, a2=201.0, a3=233.0,
//!   a4=387.0 (width 32 / height 32); pairfinal stores 3648/2016/2160/3840
//!   (144 x 192); both have four corner-clip flags 0.
//! - `sub_4510C0`: all seven dumps have `dword_5B0718[2]=2` (>1),
//!   `dword_5B0734[2]=12` (record bytes), `dword_7C4B80=1=dword_67BE74[0]`.
//! - `sub_489520`: dialog managers `0x6D70CC` (count 2) and `0x6D752C`
//!   (count 3) have dword@+0x62=0 -> 0; `0x6D7644` count 31 with
//!   dword@+0x62=0x240023 -> 36; `0x6C11B4` count 0 -> -1.
//! - `sub_54A830`: ticks `9E6D54/9E6D50` and timer table `9E7064+16k` in all
//!   seven dumps; due slot sets per dump are
//!   `[0,2]/[0,2]/[0,2]/[0,1,2]/[0,1,2]/[2]/[0,1,2]`.
//!
//! The unit tests inline the dump-observed words; the sparse full-process
//! dumps themselves are not part of the repository/CI.

#![allow(dead_code)]

#[cfg(test)]
use crate::retail_align_batch199::sub_537910;
#[cfg(test)]
use crate::retail_align_batch202::sub_54a830;
#[cfg(test)]
use crate::retail_align_upgrade12::{sub_4510c0_upgrade, RetailRegs};
#[cfg(test)]
use crate::retail_state_ops117::sub_46e9d0;
#[cfg(test)]
use crate::retail_state_ops145::{sub_488450, sub_489520};
#[cfg(test)]
use crate::retail_state_ops20::sub_52c680;
#[cfg(test)]
use crate::retail_state_ops87::plib_malloc_query;

/// The seven dumps used by the per-dump constant arrays, in array order:
/// five `build/rdc/*.full.bin` dumps followed by the dialog and pause captures.
pub const R598_DUMP_NAMES: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog594",
    "pause595",
];

/// `race.sim_tick` of the two state JSONs whose dump layout is referenced.
pub const R598_PAIRFINAL_TICK: u64 = 559;
pub const R598_GSTATE_TICK: u64 = 452;

/// Little-endian u32 read from a dump-observed code byte array.
pub const fn r598_le_u32(bytes: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]])
}

/// The `rel32` call target of the instruction at `bytes[off..off+5]`.
pub fn r598_rel32_target(bytes: &[u8], off: usize, next_va: u32) -> u32 {
    let rel = i32::from_le_bytes([
        bytes[off + 1],
        bytes[off + 2],
        bytes[off + 3],
        bytes[off + 4],
    ]);
    next_va.wrapping_add(rel as u32)
}

/// f32 whose raw bits were read from a dump.
pub const fn r598_f32(bits: u32) -> f32 {
    f32::from_bits(bits)
}

// ===========================================================================
// Byte-identical function bodies in all seven dumps
// ===========================================================================

/// `0x0046E9D0` body, identical in all seven dumps (62 bytes).
pub const R598_46E9D0_CODE: [u8; 62] = [
    0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x0F, 0xBF, 0x45, 0xFC, 0x85,
    0xC0, 0x7C, 0x25, 0x0F, 0xBF, 0x45, 0xFC, 0x8B, 0x04, 0x85, 0x88, 0x94, 0x68, 0x00, 0x50, 0x8B,
    0x10, 0xFF, 0x52, 0x20, 0x0F, 0xBF, 0x55, 0xFC, 0x89, 0xD0, 0xC1, 0xE0, 0x04, 0x01, 0xD0, 0x31,
    0xD2, 0x89, 0x14, 0xC5, 0xCC, 0x84, 0x68, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0xC3,
];
/// `0x00488450` body, identical in all seven dumps (62 bytes).
pub const R598_488450_CODE: [u8; 62] = [
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x8B, 0x45, 0xF4, 0xE8,
    0xEC, 0xF7, 0xFF, 0xFF, 0x48, 0x3B, 0x45, 0xF8, 0x7D, 0x09, 0xB8, 0xFF, 0xFF, 0xFF, 0xFF, 0x89,
    0xEC, 0x5D, 0xC3, 0x8B, 0x45, 0xF4, 0x8B, 0x80, 0xE0, 0x00, 0x00, 0x00, 0x89, 0x45, 0xFC, 0x8B,
    0x45, 0xF8, 0xC1, 0xE0, 0x02, 0x03, 0x45, 0xFC, 0x8B, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
];
/// `0x0052C680` body, identical in all seven dumps (59 bytes).
pub const R598_52C680_CODE: [u8; 59] = [
    0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x02, 0x75, 0x07,
    0x31, 0xD2, 0x89, 0x55, 0xFC, 0xEB, 0x1C, 0x83, 0x7D, 0xF8, 0x04, 0x75, 0x0F, 0xC7, 0x45, 0xFC,
    0x01, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x5A, 0xC3, 0xC7, 0x45, 0xFC, 0x02,
    0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
];
/// `0x00567C40` body, identical in all seven dumps (56 bytes).
pub const R598_567C40_CODE: [u8; 56] = [
    0x52, 0x8B, 0x15, 0x44, 0x62, 0x5C, 0x00, 0xF7, 0xD0, 0x85, 0xD2, 0x74, 0x1D, 0x85, 0xC0, 0x7C,
    0x19, 0x3B, 0x05, 0x40, 0x62, 0x5C, 0x00, 0x7D, 0x11, 0x89, 0xC2, 0xA1, 0x44, 0x62, 0x5C, 0x00,
    0xC1, 0xE2, 0x05, 0x01, 0xD0, 0x80, 0x38, 0x00, 0x75, 0x04, 0x31, 0xC0, 0x5A, 0xC3, 0x8A, 0x40,
    0x01, 0x25, 0xFF, 0x00, 0x00, 0x00, 0x5A, 0xC3,
];
/// `0x00537910` body, identical in all seven dumps (55 bytes).
pub const R598_537910_CODE: [u8; 55] = [
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x89, 0x5D, 0xF8, 0x89,
    0x4D, 0xFC, 0x8B, 0x45, 0x08, 0x50, 0x8B, 0x45, 0x08, 0x8B, 0x4D, 0xF4, 0x03, 0x4D, 0xFC, 0x8B,
    0x5D, 0xF0, 0x03, 0x5D, 0xF8, 0x8B, 0x55, 0xF4, 0x50, 0x8B, 0x45, 0xF0, 0xE8, 0xAF, 0xFB, 0xFF,
    0xFF, 0x89, 0xEC, 0x5D, 0xC2, 0x04, 0x00,
];
/// `0x004510C0` body, identical in all seven dumps (45 bytes).
pub const R598_4510C0_CODE: [u8; 45] = [
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x89, 0x5D, 0xF8, 0x89,
    0x4D, 0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x4D, 0xF8, 0x8B, 0x5D, 0xF4, 0x50, 0x8B, 0x55, 0xF0, 0xB8,
    0x02, 0x00, 0x00, 0x00, 0xE8, 0xD7, 0xFD, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0xC3,
];
/// `0x00489520` body, identical in all seven dumps (43 bytes).
pub const R598_489520_CODE: [u8; 43] = [
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xE8, 0x1F, 0xE7, 0xFF,
    0xFF, 0x85, 0xC0, 0x75, 0x09, 0xB8, 0xFF, 0xFF, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0xC3, 0x8B, 0x45,
    0xFC, 0x8B, 0x40, 0x62, 0xC1, 0xF8, 0x10, 0x89, 0xEC, 0x5D, 0xC3,
];
/// `0x0054A830` body, identical in all seven dumps (42 bytes).
pub const R598_54A830_CODE: [u8; 42] = [
    0x51, 0x52, 0x89, 0xC1, 0xA1, 0x54, 0x6D, 0x9E, 0x00, 0x01, 0xC1, 0x31, 0xD2, 0xA1, 0x54, 0x6D,
    0x9E, 0x00, 0x39, 0xC8, 0x7D, 0x04, 0x85, 0xD2, 0x74, 0x05, 0x89, 0xD0, 0x5A, 0x59, 0xC3, 0x31,
    0xC0, 0xE8, 0x3A, 0xFF, 0xFF, 0xFF, 0x89, 0xC2, 0xEB, 0xE3,
];

/// Absolute VAs referenced by these bodies (imm32 operands).
pub const R598_689488_VA: u32 = 0x0068_9488;
pub const R598_6884CC_VA: u32 = 0x0068_84CC;
pub const R598_5C6244_VA: u32 = 0x005C_6244;
pub const R598_5C6240_VA: u32 = 0x005C_6240;
pub const R598_5B0718_VA: u32 = 0x005B_0718;
pub const R598_9E6D54_VA: u32 = 0x009E_6D54;

// ===========================================================================
// sub_46E9D0 -- racer slot teardown
// ===========================================================================
//
// v1 = (i16)index.  v1 < 0 -> return sign-extended v1.  Otherwise:
//   eax = dword_689488[v1]; edx = [eax]; call [edx+0x20](eax)  (vtable slot 8)
//   dword_6884CC[34*v1] = 0; return 17*v1.
// `sub_46E630` refuses to allocate when `dword_689DB0 >= 30`, so there are 30
// slots (136-byte records from 0x68844C, +0x80 = `dword_6884CC`).
//
// All seven dumps: dword_689DB0=0, dword_689DAE=0, dword_741CC4=0xFFFFFFFF,
// dword_741CD4[0..16]=0xFFFFFFFF, and the 30 pointer entries at 0x689488 plus
// the 30 records (0x68844C..0x68943C) are all zero.  No caller runs because
// every caller is inside `if (dword_741CC4 != -1)`.  Consequently the positive
// branch (vtable call / clear) is *not* observed in any dump -> partial.

pub const R598_46E9D0_SLOT_COUNT: usize = 30;
pub const R598_46E9D0_ARRAY_689488: [u32; 30] = [0; 30];
pub const R598_46E9D0_689DB0: [u32; 7] = [0; 7];
pub const R598_46E9D0_689DAE: [u32; 7] = [0; 7];
pub const R598_46E9D0_741CC4: [u32; 7] = [0xFFFF_FFFF; 7];
pub const R598_46E9D0_741CD4: [u32; 16] = [0xFFFF_FFFF; 16];

// ===========================================================================
// sub_488450 -- indexed word from the manager's +0xE0 array
// ===========================================================================
//
// eax = sub_487C50(a1) = *(u32*)(a1+0x84); edx = a2.
// `dec eax; cmp eax, [ebp-8]; jge` is a *signed* comparison:
//   (count - 1) >= a2 -> return *(u32*)(*(u32*)(a1+0xE0) + 4*a2); else -1.
//
// Dump managers:
//   0x6D70CC: count=2, +0xE0=0x67E4D78 (dialog dump only) -> [0, 1, ...]
//   0x6D752C: count=3, +0xE0=0x67E4CA0 (dialog dump only) -> [0, 1, 2, ...]
//   0x6D7644: count=31, +0xE0=0 (no array in any dump)
//   0x6C11B4: count=0  (dword_5B2740), +0xE0=0
// In the six non-dialog dumps the counts are still 2/3/31 but +0xE0 is 0, so
// only the dialog dump exposes a usable lookup (index 0/1 -> 0/1, 2 -> -1).

pub const R598_488450_MGR_6D70CC: u32 = 0x006D_70CC;
pub const R598_488450_MGR_6D752C: u32 = 0x006D_752C;
pub const R598_488450_MGR_6D7644: u32 = 0x006D_7644;
pub const R598_488450_MGR_6C11B4: u32 = 0x006C_11B4;
/// `dword_5B2740` points at 0x6C11B4 in all seven dumps.
pub const R598_488450_5B2740_PTR: [u32; 7] = [0x006C_11B4; 7];
/// Manager counts at +0x84, in [6D70CC, 6D752C, 6D7644, 6C11B4] order.
pub const R598_488450_MGR_COUNTS: [i32; 4] = [2, 3, 31, 0];
/// Dword at +0x62 of the same four managers (used by sub_489520).
pub const R598_488450_MGR_FIELD62: [u32; 4] = [0, 0, 0x0024_0023, 0];
/// Dword at +0x60 of the same four managers.
pub const R598_488450_MGR_FIELD60: [u32; 4] = [6, 8, 0x0023_0000, 8];
/// +0xE0 array pointers present in the `dialog594` dump (indices 0 and 1 only).
pub const R598_488450_DIALOG_ARRAY_0: u32 = 0x067E_4D78;
pub const R598_488450_DIALOG_ARRAY_1: u32 = 0x067E_4CA0;
pub const R598_488450_DIALOG_VALUES_0: [i32; 2] = [0, 1];
pub const R598_488450_DIALOG_VALUES_1: [i32; 3] = [0, 1, 2];
/// Whether +0xE0 is non-null in each of the seven dumps.
pub const R598_488450_ARRAY_PRESENT: [bool; 7] = [false, false, false, false, false, true, false];

// ===========================================================================
// sub_52C680 -- detail-level enumeration mapper
// ===========================================================================
//
// eax==2 -> 0; eax==4 -> 1; else -> 2.  Dump: dword_7C4CEC (input) = 2 and
// dword_7C4CE8 (output, computed by the caller) = 0 in all seven dumps;
// dword_7C4D38 = 4 and dword_7C4CE4 = 0 in all seven dumps.

pub const R598_52C680_7C4CEC: [u32; 7] = [2; 7];
pub const R598_52C680_7C4CE8: [u32; 7] = [0; 7];
pub const R598_52C680_7C4CE4: [u32; 7] = [0; 7];
pub const R598_52C680_7C4D38: [u32; 7] = [4; 7];

// ===========================================================================
// _plib_malloc__0_0 -- file/pool handle -> slot kind byte
// ===========================================================================
//
// v1 = ~a1.  Valid iff table!=null, (i32)v1>=0, (u32)v1<capacity and
// table[32*v1] != 0; then return table[32*v1+1] (zero-extended u8), else 0.
// Dump: capacity=64, table pointers below; slot 0 used=1, kind(+1)=4 in all
// seven dumps; slots 1..3 used=0 but stale kind=4 (so a naive kind read would
// lie); dialog dump has slot 4 used=0, kind=4.  Hence handle ~0 (0xFFFFFFFF)
// returns 4 and every other handle observed in a dead slot returns 0.

pub const R598_567C40_CAPACITY: [u32; 7] = [64; 7];
pub const R598_567C40_TABLE_PTRS: [u32; 7] = [
    0x1BC2_0000,
    0x1BB5_0000,
    0x1BB5_0000,
    0x1BB6_0000,
    0x1BB4_0000,
    0x1BCA_0000,
    0x18F9_0000,
];
/// Used flags (`table[32*i]`) and kind bytes (`table[32*i+1]`) for slots 0..3.
pub const R598_567C40_USED: [u8; 4] = [1, 0, 0, 0];
pub const R598_567C40_KIND: [u8; 4] = [4, 4, 4, 4];
/// Dialog dump's additionally touched dead slot 4 (used=0, kind=4).
pub const R598_567C40_DIALOG_SLOT4: [u8; 2] = [0, 4];

/// Rebuild the 64x32-byte table from the dump-observed bytes above.
pub fn r598_567c40_pool_from_dump() -> Vec<u8> {
    let mut pool = vec![0u8; 64 * 32];
    for i in 0..4 {
        pool[32 * i] = R598_567C40_USED[i];
        pool[32 * i + 1] = R598_567C40_KIND[i];
    }
    pool
}

// ===========================================================================
// sub_537910 -- rectangle helper that shifts by the second/first argument
// ===========================================================================
//
// `sub_5374F0(a1, a2, a3 + a2, a4 + a1, a5, a5)` ->
// `sub_537150(a1, a2, a3+a2, a4+a1, a5, a5, a5, a5)`.
// `sub_537150` stores a1 -> 0x5C2F1C/0x5C2EBC, a2 -> 0x5C2EE0/0x5C2EC0,
// a3 -> 0x5C2F20/0x5C2F00, a4 -> 0x5C2EFC/0x5C2EDC, colours a5/a6/a7/a8 ->
// 0x5C2ECC/0x5C2EEC/0x5C2F0C/0x5C2F2C.  Vertices in the callee's order are
// (a1,a2),(a4,a2),(a4,a3),(a1,a3): a1/a4 are the x bounds, a2/a3 the y bounds.
//
// Dump scratch after the last sub_537150 call:
//   dialog594:  a1=355.0 a2=201.0 a3=233.0 a4=387.0, colours 0xFFFFFFFF,
//               clip flags 0x5C2ED0/EF0/F10/F30 = 0 -> width=233-201=32,
//               height=387-355=32, corners (355,201)..(387,233).
//   pairfinal: a1=3648.0 a2=2016.0 a3=2160.0 a4=3840.0 -> 144 x 192,
//               corners (3648,2016)..(3840,2160).

pub const R598_537910_SCRATCH_DIALOG_BITS: [u32; 4] =
    [0x43B1_8000, 0x4349_0000, 0x4369_0000, 0x43C1_8000];
pub const R598_537910_SCRATCH_PAIRFINAL_BITS: [u32; 4] =
    [0x4564_0000, 0x44FC_0000, 0x4507_0000, 0x4570_0000];
pub const R598_537910_DIALOG_COLORS: [u32; 4] = [0xFFFF_FFFF; 4];
pub const R598_537910_DIALOG_CLIP_FLAGS: [u32; 4] = [0; 4];
/// Duplicate scratch copies (a1/a2/a3/a4 at their second address).
pub const R598_537910_DIALOG_DUPLICATES_BITS: [u32; 4] =
    [0x43B1_8000, 0x4349_0000, 0x4369_0000, 0x43C1_8000];
pub const R598_537910_PAIRFINAL_DUPLICATES_BITS: [u32; 4] =
    [0x4564_0000, 0x44FC_0000, 0x4507_0000, 0x4570_0000];

// ===========================================================================
// sub_4510C0 -- dual-key table query wrapper with mode 2
// ===========================================================================
//
// Assembly: EAX=2, EDX=a1(entry EAX), ECX=a4(entry EBX), EBX=a2(entry EDX),
// stack=a3(entry ECX), call 0x450EC0.  The callee reads
// dword_5B0718[mode] (=2 in all seven dumps, >1 so the second key compare is
// enabled), reads 12-byte records via sub_4536F0 (dword_5B0734[2]=12), and
// compares against dword_7C4B80=1 and dword_67BE74[0]=1 (equal, so the
// `a1==1 && 7C4B80!=67BE74[0]` release branch is skipped).

pub const R598_4510C0_5B0718_2: [u32; 7] = [2; 7];
pub const R598_4510C0_5B0734_2: [u32; 7] = [12; 7];
pub const R598_4510C0_7C4B80: [u32; 7] = [1; 7];
pub const R598_4510C0_67BE74_0: [u32; 7] = [1; 7];

// ===========================================================================
// sub_489520 -- manager field +0x62 high word
// ===========================================================================
//
// if (count = *(u32*)(a1+0x84)) != 0 -> return *(i32*)(a1+0x62) >> 16, else -1.
// Dump: 0x6D70CC and 0x6D752C (dialog, counts 2/3) -> dword@+0x62 = 0 -> 0;
// 0x6D7644 (count 31) -> 0x00240023 >> 16 = 0x24 = 36; 0x6C11B4 count 0 ->
// -1.  These are the same four manager objects as sub_488450.

// (see the R598_488450_MGR_COUNTS / _FIELD62 arrays above)

// ===========================================================================
// sub_54A830 -- deadline wait loop around the 16-entry timer table
// ===========================================================================
//
// v1 = dword_9E6D54 + a1; i=0; while (dword_9E6D54 < v1 && i == 0) i = sub_54A790();
// return i.  sub_54A790 only refreshes when dword_5C3AB8 != dword_9E6D50, then
// for the 16 records at 0x9E7064+16k: if handler!=0 && tick50>=next && busy==0
// -> busy=1; call handler; result |= ret; busy=0; next = tick50 + period.
//
// All seven dumps: tick50 - tick54 = 1, except dialog594 (3) and 5C3AB8 != tick50.  The timer table
// has exactly three live slots in every dump:
//   slot 0 handler 0x5804A0 period 1, slot 1 handler 0x553C90 period 4,
//   slot 2 handler 0x54A068 period 0; busy=0 for all.
// Due sets at each dump's tick50: pairfinal [0,2], gstatecheck [0,2],
// gstatecheck2 [0,2], inputlive [0,1,2], inputlive2 [0,1,2], dialog [2],
// pause [0,1,2].  Callers pass dword_5C577C (=0), 1, dword_5C397C/10 (=12),
// so the dump's tick54 vs target is the real deadline input.

pub const R598_54A830_TICK54: [u32; 7] = [0x0FE2, 0x0F78, 0x0F7A, 0x11AF, 0x11AF, 0x0918, 0x1650];
pub const R598_54A830_TICK50: [u32; 7] = [0x0FE3, 0x0F79, 0x0F7B, 0x11B0, 0x11B0, 0x091B, 0x1651];
pub const R598_54A830_TICK_GAP: [u32; 7] = [1, 1, 1, 1, 1, 3, 1];
pub const R598_54A830_5C3AB8: [u32; 7] = [0x0FE0, 0x0F76, 0x0F7A, 0x11AD, 0x11AF, 0x091A, 0x164D];
pub const R598_54A830_TIMER_HANDLERS: [u32; 3] = [0x0058_04A0, 0x0055_3C90, 0x0054_A068];
pub const R598_54A830_TIMER_PERIODS: [u32; 3] = [1, 4, 0];
pub const R598_54A830_TIMER_BUSY: [u32; 3] = [0, 0, 0];
pub const R598_54A830_TIMER_NEXT: [[u32; 3]; 7] = [
    [0x0FE1, 0x0FE4, 0x0FE0],
    [0x0F77, 0x0F7A, 0x0F76],
    [0x0F7B, 0x0F7E, 0x0F7A],
    [0x11AE, 0x11AF, 0x11AD],
    [0x11B0, 0x11B0, 0x11AF],
    [0x091C, 0x091E, 0x091B],
    [0x164E, 0x1651, 0x164D],
];
/// Indices of the live timer slots due at each dump's `dword_9E6D50`.
pub const R598_54A830_DUE: [&[usize]; 7] = [
    &[0, 2],
    &[0, 2],
    &[0, 2],
    &[0, 1, 2],
    &[0, 1, 2],
    &[2],
    &[0, 1, 2],
];
/// Caller-provided wait units seen in dumps: dword_5C577C=0, dword_5C397C=128
/// (128/10=12), and the literal 1 pushed by sub_571730/sub_576870.
pub const R598_54A830_5C577C: [u32; 7] = [0; 7];
pub const R598_54A830_5C397C: [u32; 7] = [0x80; 7];

// ===========================================================================
// Pure dump-shape helpers
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R598Timer {
    pub handler: u32,
    pub period: u32,
    pub next: u32,
    pub busy: u32,
}

/// The 16-entry timer table rebuilt from `R598_54A830_*` dump observations.
pub fn r598_54a830_timers(dump: usize) -> [R598Timer; 16] {
    let mut out = [R598Timer {
        handler: 0,
        period: 0,
        next: 0,
        busy: 0,
    }; 16];
    for i in 0..3 {
        out[i] = R598Timer {
            handler: R598_54A830_TIMER_HANDLERS[i],
            period: R598_54A830_TIMER_PERIODS[i],
            next: R598_54A830_TIMER_NEXT[dump][i],
            busy: R598_54A830_TIMER_BUSY[i],
        };
    }
    out
}

/// `sub_54A790`'s eligibility predicate for one timer slot.
pub fn r598_54a790_due(timer: &R598Timer, tick50: u32) -> bool {
    timer.handler != 0 && tick50 >= timer.next && timer.busy == 0
}

/// Slot indices `sub_54A790` would call at `tick50` for a dump's timer table.
pub fn r598_54a790_due_slots(timers: &[R598Timer; 16], tick50: u32) -> Vec<usize> {
    (0..16)
        .filter(|&i| r598_54a790_due(&timers[i], tick50))
        .collect()
}

/// `sub_54A790`'s state transition for one dump poll (handler results are
/// supplied by the caller): returns the OR of callback results and updates
/// every due record exactly like the retail loop.
pub fn r598_54a790_poll(
    timers: &mut [R598Timer; 16],
    tick50: u32,
    mut handler: impl FnMut(usize) -> i32,
) -> i32 {
    let mut acc = 0i32;
    for (i, timer) in timers.iter_mut().enumerate() {
        if r598_54a790_due(timer, tick50) {
            timer.busy = 1;
            acc |= handler(i);
            timer.busy = 0;
            timer.next = tick50.wrapping_add(timer.period);
        }
    }
    acc
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state_tick(file: &str, key: &str) -> u64 {
        let v: serde_json::Value = serde_json::from_str(file).unwrap();
        v["scalars"][key].as_u64().unwrap()
    }

    // -----------------------------------------------------------------
    // Shared: code bytes and state-JSON identity
    // -----------------------------------------------------------------

    #[test]
    fn r598_dump_code_bodies_and_state_json_identity() {
        assert_eq!(
            R598_DUMP_NAMES,
            [
                "pairfinal",
                "gstatecheck",
                "gstatecheck2",
                "inputlive",
                "inputlive2",
                "dialog594",
                "pause595"
            ]
        );
        assert_eq!(
            state_tick(
                include_str!("../../../docs/data/pairfinal_state.json"),
                "race.sim_tick"
            ),
            R598_PAIRFINAL_TICK
        );
        assert_eq!(
            state_tick(
                include_str!("../../../docs/data/gstate_frame1435_state.json"),
                "race.sim_tick"
            ),
            R598_GSTATE_TICK
        );

        assert_eq!(R598_46E9D0_CODE.len(), 62);
        assert_eq!(R598_488450_CODE.len(), 62);
        assert_eq!(R598_52C680_CODE.len(), 59);
        assert_eq!(R598_567C40_CODE.len(), 56);
        assert_eq!(R598_537910_CODE.len(), 55);
        assert_eq!(R598_4510C0_CODE.len(), 45);
        assert_eq!(R598_489520_CODE.len(), 43);
        assert_eq!(R598_54A830_CODE.len(), 42);

        // Immediate/opcode anchors encoded in the dump-identical bodies.
        assert_eq!(r598_le_u32(&R598_46E9D0_CODE, 0x1a), R598_689488_VA);
        assert_eq!(r598_le_u32(&R598_46E9D0_CODE, 0x34), R598_6884CC_VA);
        assert_eq!(R598_46E9D0_CODE[0x21], 0xFF);
        assert_eq!(R598_46E9D0_CODE[0x22], 0x52);
        assert_eq!(R598_46E9D0_CODE[0x23], 0x20);
        assert_eq!(r598_le_u32(&R598_488450_CODE, 0x28), 0x0000_00E0);
        assert_eq!(
            r598_rel32_target(&R598_488450_CODE, 0x0F, 0x0048_8464),
            0x0048_7C50
        );
        assert_eq!(R598_52C680_CODE[0x0d], 0x02);
        assert_eq!(R598_52C680_CODE[0x1a], 0x04);
        assert_eq!(r598_le_u32(&R598_567C40_CODE, 0x03), R598_5C6244_VA);
        assert_eq!(r598_le_u32(&R598_567C40_CODE, 0x13), R598_5C6240_VA);
        assert_eq!(r598_le_u32(&R598_567C40_CODE, 0x1c), R598_5C6244_VA);
        assert_eq!(
            r598_rel32_target(&R598_537910_CODE, 0x2C, 0x0053_7941),
            0x0053_74F0
        );
        assert_eq!(
            r598_rel32_target(&R598_4510C0_CODE, 0x24, 0x0045_10E9),
            0x0045_0EC0
        );
        assert_eq!(r598_le_u32(&R598_4510C0_CODE, 0x20), 2);
        assert_eq!(
            r598_rel32_target(&R598_489520_CODE, 0x0C, 0x0048_9531),
            0x0048_7C50
        );
        assert_eq!(R598_489520_CODE[0x23], 0x62);
        assert_eq!(r598_le_u32(&R598_54A830_CODE, 0x05), R598_9E6D54_VA);
        assert_eq!(r598_le_u32(&R598_54A830_CODE, 0x0e), R598_9E6D54_VA);
        assert_eq!(
            r598_rel32_target(&R598_54A830_CODE, 0x21, 0x0054_A856),
            0x0054_A790
        );
    }

    // -----------------------------------------------------------------
    // sub_46E9D0: only the negative (gated) passthrough is observable
    // -----------------------------------------------------------------

    #[test]
    fn r598_46e9d0_empty_slots_and_negative_passthrough() {
        assert_eq!(R598_46E9D0_689DB0, [0; 7]);
        assert_eq!(R598_46E9D0_689DAE, [0; 7]);
        assert_eq!(R598_46E9D0_741CC4, [0xFFFF_FFFF; 7]);
        assert_eq!(R598_46E9D0_741CD4, [0xFFFF_FFFF; 16]);
        assert_eq!(R598_46E9D0_ARRAY_689488, [0; 30]);
        assert_eq!(R598_46E9D0_SLOT_COUNT, 30);

        // dword_741CD4[2*dword_741CC4] would be 0xFFFFFFFF; its signed high
        // word is 0xFFFF, i.e. -1.  Callers never reach it (741CC4 == -1),
        // but the negative branch is the one the dump words encode.
        let hi_word = (R598_46E9D0_741CD4[0] as i32) >> 16;
        assert_eq!(hi_word, -1);
        let mut slots = [0u32; 34 * R598_46E9D0_SLOT_COUNT];
        assert_eq!(sub_46e9d0(hi_word, &mut slots), -1);
        assert!(slots.iter().all(|&x| x == 0));

        // Synthetic positive path: only the modelled slot clear + 17*v return.
        let mut slots = [9u32; 34 * R598_46E9D0_SLOT_COUNT];
        assert_eq!(sub_46e9d0(2, &mut slots), 34);
        assert_eq!(slots[68], 0);
        assert_eq!(slots[67], 9);
        let mut slots = [9u32; 34 * R598_46E9D0_SLOT_COUNT];
        assert_eq!(sub_46e9d0(0x8000, &mut slots), -32768);
        assert_eq!(slots[0], 9);
    }

    // -----------------------------------------------------------------
    // sub_488450: dialog manager index-array lookup and empty manager
    // -----------------------------------------------------------------

    #[test]
    fn r598_488450_dialog_manager_lookup() {
        assert_eq!(R598_488450_MGR_COUNTS, [2, 3, 31, 0]);
        assert_eq!(R598_488450_5B2740_PTR, [0x006C_11B4; 7]);
        assert_eq!(
            R598_488450_ARRAY_PRESENT,
            [false, false, false, false, false, true, false]
        );
        assert_eq!(R598_488450_DIALOG_ARRAY_0, 0x067E_4D78);
        assert_eq!(R598_488450_DIALOG_ARRAY_1, 0x067E_4CA0);

        // dialog594: manager 0x6D70CC count=2, array [0,1].
        let values = R598_488450_DIALOG_VALUES_0;
        assert_eq!(sub_488450(2, &values, 0), 0);
        assert_eq!(sub_488450(2, &values, 1), 1);
        assert_eq!(sub_488450(2, &values, 2), -1);
        assert_eq!(sub_488450(2, &values, i32::MAX), -1);

        // dialog594: manager 0x6D752C count=3, array [0,1,2].
        let values = R598_488450_DIALOG_VALUES_1;
        assert_eq!(sub_488450(3, &values, 0), 0);
        assert_eq!(sub_488450(3, &values, 1), 1);
        assert_eq!(sub_488450(3, &values, 2), 2);
        assert_eq!(sub_488450(3, &values, 3), -1);

        // 0x6C11B4 (dword_5B2740) count=0 in all seven dumps.
        assert_eq!(sub_488450(0, &[], 0), -1);
        assert_eq!(sub_488450(0, &[], 1), -1);

        // Synthetic boundary from the ledger row: count=3/[10,20,30].
        let values = [10, 20, 30];
        assert_eq!(sub_488450(3, &values, 2), 30);
        assert_eq!(sub_488450(3, &values, 3), -1);
    }

    // -----------------------------------------------------------------
    // sub_52C680: dump input 2 -> dump output 0
    // -----------------------------------------------------------------

    #[test]
    fn r598_52c680_dump_input_maps_to_output() {
        assert_eq!(R598_52C680_7C4CEC, [2; 7]);
        assert_eq!(R598_52C680_7C4CE8, [0; 7]);
        assert_eq!(R598_52C680_7C4CE4, [0; 7]);
        assert_eq!(R598_52C680_7C4D38, [4; 7]);
        for &input in &R598_52C680_7C4CEC {
            assert_eq!(sub_52c680(input), 0);
        }
        assert_eq!(sub_52c680(4), 1);
        assert_eq!(sub_52c680(0), 2);
        assert_eq!(sub_52c680(1), 2);
        assert_eq!(sub_52c680(3), 2);
        assert_eq!(sub_52c680(0x8000_0000), 2);
    }

    // -----------------------------------------------------------------
    // _plib_malloc__0_0: live slot 0 returns its kind byte 4
    // -----------------------------------------------------------------

    #[test]
    fn r598_567c40_dump_pool_live_slot_returns_kind() {
        assert_eq!(R598_567C40_CAPACITY, [64; 7]);
        assert_eq!(R598_567C40_USED, [1, 0, 0, 0]);
        assert_eq!(R598_567C40_KIND, [4, 4, 4, 4]);
        assert_eq!(R598_567C40_DIALOG_SLOT4, [0, 4]);
        assert_eq!(
            R598_567C40_TABLE_PTRS,
            [
                0x1BC2_0000u32,
                0x1BB5_0000,
                0x1BB5_0000,
                0x1BB6_0000,
                0x1BB4_0000,
                0x1BCA_0000,
                0x18F9_0000
            ]
        );

        let pool = r598_567c40_pool_from_dump();
        assert_eq!(pool.len(), 64 * 32);
        for &cap in &R598_567C40_CAPACITY {
            assert_eq!(plib_malloc_query(!0u32, &pool, cap as i32), 4);
            // slots 1..3: dead (used=0) even though kind byte is stale 4
            assert_eq!(plib_malloc_query(!1u32, &pool, cap as i32), 0);
            assert_eq!(plib_malloc_query(!2u32, &pool, cap as i32), 0);
            assert_eq!(plib_malloc_query(!3u32, &pool, cap as i32), 0);
            // out-of-range: ~a1 = 0xFFFFFFFF (negative), 64 (== cap), 63 (dead)
            assert_eq!(plib_malloc_query(0, &pool, cap as i32), 0);
            assert_eq!(plib_malloc_query(!64u32, &pool, cap as i32), 0);
            assert_eq!(plib_malloc_query(!63u32, &pool, cap as i32), 0);
        }
        // dialog594 slot 4: used=0 so even ~4 returns 0.
        assert_eq!(plib_malloc_query(!4u32, &pool, 64), 0);
    }

    // -----------------------------------------------------------------
    // sub_537910: scratch rectangle equals a3+a2 / a4+a1 rewrite
    // -----------------------------------------------------------------

    #[test]
    fn r598_537910_dialog_and_pairfinal_rect_scratch() {
        // Dialog594: a1=355, a2=201, a3=233, a4=387 (all floats stored by
        // sub_537150 after its int->f32 conversion).
        let d = R598_537910_SCRATCH_DIALOG_BITS.map(r598_f32);
        assert_eq!(d, [355.0, 201.0, 233.0, 387.0]);
        let width = d[2] as i32 - d[1] as i32;
        let height = d[3] as i32 - d[0] as i32;
        assert_eq!((width, height), (32, 32));
        let mut got = None;
        let ret = sub_537910(d[0] as i32, d[1] as i32, width, height, -1, |a| {
            got = Some(a);
            123
        });
        assert_eq!(ret, 123);
        assert_eq!(got, Some([355, 201, 233, 387, -1, -1, -1, -1]));

        // Pairfinal: a1=3648, a2=2016, a3=2160, a4=3840 -> 144 x 192.
        let p = R598_537910_SCRATCH_PAIRFINAL_BITS.map(r598_f32);
        assert_eq!(p, [3648.0, 2016.0, 2160.0, 3840.0]);
        let width = p[2] as i32 - p[1] as i32;
        let height = p[3] as i32 - p[0] as i32;
        assert_eq!((width, height), (144, 192));
        let mut got = None;
        sub_537910(p[0] as i32, p[1] as i32, width, height, -1, |a| {
            got = Some(a);
            0
        });
        assert_eq!(got, Some([3648, 2016, 2160, 3840, -1, -1, -1, -1]));

        // The duplicated scratch words, colours and clip flags in the dumps.
        assert_eq!(R598_537910_DIALOG_COLORS, [0xFFFF_FFFF; 4]);
        assert_eq!(R598_537910_DIALOG_CLIP_FLAGS, [0; 4]);
        assert_eq!(
            R598_537910_DIALOG_DUPLICATES_BITS,
            R598_537910_SCRATCH_DIALOG_BITS
        );
        assert_eq!(
            R598_537910_PAIRFINAL_DUPLICATES_BITS,
            R598_537910_SCRATCH_PAIRFINAL_BITS
        );
    }

    // -----------------------------------------------------------------
    // sub_4510C0: mode-2 hop route and dump lookup constants
    // -----------------------------------------------------------------

    #[test]
    fn r598_4510c0_hop_route_and_lookup_constants() {
        assert_eq!(R598_4510C0_5B0718_2, [2; 7]);
        assert_eq!(R598_4510C0_5B0734_2, [12; 7]);
        assert_eq!(R598_4510C0_7C4B80, [1; 7]);
        assert_eq!(R598_4510C0_67BE74_0, [1; 7]);
        assert_eq!(R598_4510C0_7C4B80, R598_4510C0_67BE74_0);

        let mut got: Option<(RetailRegs, u32)> = None;
        let ret = sub_4510c0_upgrade(0x7C4B80, 0x5B06B0, 0x0019_FF20, 0, |r, s| {
            got = Some((r, s));
            0x1234
        });
        assert_eq!(ret, 0x1234);
        let (r, s) = got.unwrap();
        assert_eq!(
            r,
            RetailRegs {
                eax: 2,
                edx: 0x7C4B80,
                ecx: 0x0019_FF20,
                ebx: 0x5B06B0
            }
        );
        assert_eq!(s, 0);
    }

    // -----------------------------------------------------------------
    // sub_489520: count gate and dword@+0x62 >> 16
    // -----------------------------------------------------------------

    #[test]
    fn r598_489520_dump_manager_returns() {
        // Dialog managers 0x6D70CC (count 2) and 0x6D752C (count 3):
        // dword@+0x62 = 0 -> 0.
        assert_eq!(
            sub_489520(R598_488450_MGR_COUNTS[0], R598_488450_MGR_FIELD62[0] as i32),
            0
        );
        assert_eq!(
            sub_489520(R598_488450_MGR_COUNTS[1], R598_488450_MGR_FIELD62[1] as i32),
            0
        );
        // 0x6D7644: count=31, dword@+0x62=0x240023 -> 0x24 = 36.
        assert_eq!(R598_488450_MGR_FIELD62[2], 0x0024_0023);
        assert_eq!(
            sub_489520(R598_488450_MGR_COUNTS[2], R598_488450_MGR_FIELD62[2] as i32),
            36
        );
        // 0x6C11B4: count=0 -> -1 regardless of +0x62.
        assert_eq!(R598_488450_MGR_COUNTS[3], 0);
        assert_eq!(
            sub_489520(R598_488450_MGR_COUNTS[3], R598_488450_MGR_FIELD62[3] as i32),
            -1
        );
        // Synthetic: arithmetic shift of a negative word stays negative.
        assert_eq!(sub_489520(1, -1), -1);
    }

    // -----------------------------------------------------------------
    // sub_54A830: deadline loop + due timer slots from all dumps
    // -----------------------------------------------------------------

    #[test]
    fn r598_54a830_deadline_and_timer_eligibility() {
        assert_eq!(
            R598_54A830_TIMER_HANDLERS,
            [0x0058_04A0, 0x0055_3C90, 0x0054_A068]
        );
        assert_eq!(R598_54A830_TIMER_PERIODS, [1, 4, 0]);
        assert_eq!(R598_54A830_TIMER_BUSY, [0, 0, 0]);
        assert_eq!(R598_54A830_5C577C, [0; 7]);
        assert_eq!(R598_54A830_5C397C, [0x80; 7]);
        for i in 0..7 {
            assert_eq!(
                R598_54A830_TICK54[i] + R598_54A830_TICK_GAP[i],
                R598_54A830_TICK50[i]
            );
            assert_ne!(R598_54A830_5C3AB8[i], R598_54A830_TICK50[i]);
            let timers = r598_54a830_timers(i);
            let due = r598_54a790_due_slots(&timers, R598_54A830_TICK50[i]);
            assert_eq!(due, R598_54A830_DUE[i]);
        }

        // Poll the pairfinal table at tick50=0xFE3 -> slots 0 and 2, new next
        // times 0xFE4 / 0xFE3, result OR of the handlers.
        let mut timers = r598_54a830_timers(0);
        let mut called = Vec::new();
        let acc = r598_54a790_poll(&mut timers, R598_54A830_TICK50[0], |i| {
            called.push(i);
            if i == 0 {
                0x10
            } else {
                0x4
            }
        });
        assert_eq!(called, [0, 2]);
        assert_eq!(acc, 0x14);
        assert_eq!(timers[0].next, 0x0FE4);
        assert_eq!(timers[1].next, 0x0FE4); // not due, unchanged
        assert_eq!(timers[2].next, 0x0FE3);
        assert!(timers.iter().all(|t| t.busy == 0));

        // sub_54A830 with the dump's tick54 and a1=0 returns immediately.
        let mut tick = R598_54A830_TICK54[0] as i32;
        let mut calls = 0;
        let ret = sub_54a830(&mut tick, 0, |_| {
            calls += 1;
            0
        });
        assert_eq!((ret, calls), (0, 0));
        assert_eq!(tick, 0x0FE2);

        // a1=1: first poll advances the global tick to tick50, returns 0;
        // the deadline is then reached so the loop exits with 0 and one call.
        let mut tick = R598_54A830_TICK54[0] as i32;
        let mut calls = 0;
        let ret = sub_54a830(&mut tick, 1, |t| {
            calls += 1;
            *t = R598_54A830_TICK50[0] as i32;
            0
        });
        assert_eq!((ret, calls, tick), (0, 1, 0x0FE3));

        // A non-zero poll result stops the loop before the deadline.
        let mut tick = 0x0FE2i32;
        let mut calls = 0;
        let ret = sub_54a830(&mut tick, 12, |_| {
            calls += 1;
            9
        });
        assert_eq!((ret, calls), (9, 1));
    }
}
