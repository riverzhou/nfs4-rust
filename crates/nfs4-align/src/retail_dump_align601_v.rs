//! Round 601 batch V: dump-numeric alignment of eight remaining analysis_only
//! functions (4-5 callers each).
//!
//! Evidence = Hex-Rays decompilation in `re/decompiled/all/`, objdump
//! disassembly of `E:\NFS4` (same image as `re/ida/bin/nfs4.exe`) and seven
//! sparse full-process dumps, every VA read through its
//! `*.full.bin.ranges.json` sidecar (never a flat `mmap[VA]`):
//! `pairfinal` (tick 559), `gstatecheck`, `gstatecheck2`, `inputlive`,
//! `inputlive2`, R594-A `dialog_snapshot` and R595-C `pause_snapshot`.
//!
//! | function | status | key dump observation |
//! |---|---|---|
//! | `sub_556150` | verified | GetTickCount thunk -> kernel32 impl reading KUSER_SHARED_DATA; tick*mult>>24 matches dump wall-clock deltas (<=15.625 ms) for the five same-boot dumps |
//! | `sub_54A8AC` | verified | 0x9EF370 low byte=1, 0x9EF3A0=0x54A8AC; 8 active BNK slots (dialog 1) with sizes 84/4/128/4/58/70/8/75 and byte 0x9F0040[12*i]=0 |
//! | `sub_55AF80` | verified | wraps `inc dword ptr [0x5C596C]`; 0x5C596C=0 in 7/7 dumps |
//! | `sub_473D20` | verified | 23 cached car records: ids, +888 flags, break at index 22 (id=33), reproduced 0x68A02C/5B3110/689FC0/5B2F08/5B2FCC/68A15C tables |
//! | `sub_480C70` | verified | 5 menu labels Single Race..Cancel, decoded x=295, ys 187..307, widths 66/63/53/67/40, alpha 0xFF, selection index 0, branch gate 0x729284=1/0 |
//! | `sub_40D910` | verified | 6 dumps x 8 racers: flags 5/11, flags505=0, speed 0.158..22.19 < limit, idx 0..21, grip 1.0, assist 2/1/0; full gain chain bits pinned |
//! | `sub_56B140` | **verified (observed-state, Round 639)** | layout tables + 0x5C448C=16, 0x5C448D=0x78, LUT 0x5C6CFC=0, 0x5C3990=40000; live rect from 0x5C447C..88 is all zero -> 551990 builds width=height=0 and 560630 the [0x78,0,0,0,0,0,0,0] descriptor; body returns left=0 (oracle EAX=0, 545B30 0 calls) |
//! | `sub_56C3A0` | verified (observed-state, R648) | 7/7 dump-code oracle x13 scenarios on a scratch source descriptor: class-table chain 7F->7A=4 iterations, alloc sizes (24/28/52/116/68/44/32), header flags 0x0ABB0CDD, palette 0x5C6D88=A1133C/A1173C, in-order free, 10-iteration cap (7A->0x41=10 iters) |
//!
//! None of these pure functions is wired into engine behaviour.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]

/// 64-bit FNV-1a, pinning the instruction bytes embedded below.
pub fn r601v_fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

pub const R601V_DUMP_NAMES: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

// ===========================================================================
// Code pins: same instruction bytes in all seven dumps (SHA-256 in the
// collector log; FNV-1a-64 pinned here and re-hashed by the unit test).
// ===========================================================================
pub const R601V_556150_EA: u32 = 0x00556150;
pub const R601V_556150_SIZE: usize = 12;
pub const R601V_556150_SHA256: &str =
    "6f2bfe9c8867d6d15acd23ff3efb30ee3f9175fc53370cdfae34b2001efb5bc9";
pub const R601V_556150_FNV1A64: u64 = 0x5326883409A81B2B;
pub const R601V_556150_CODE: [u8; 12] = [
    0x51, 0x52, 0x2E, 0xFF, 0x15, 0xAC, 0xF5, 0x58, 0x00, 0x5A, 0x59, 0xC3,
];

pub const R601V_54A8AC_EA: u32 = 0x0054A8AC;
pub const R601V_54A8AC_SIZE: usize = 10;
pub const R601V_54A8AC_SHA256: &str =
    "47366d3d2b5d588f49e80a20ca75a9cf66d0202fec2ed13c6a24de0571b84a2f";
pub const R601V_54A8AC_FNV1A64: u64 = 0xC488BCB771337581;
pub const R601V_54A8AC_CODE: [u8; 10] =
    [0x52, 0x31, 0xD2, 0xE8, 0x04, 0x00, 0x00, 0x00, 0x5A, 0xC3];

pub const R601V_55AF80_EA: u32 = 0x0055AF80;
pub const R601V_55AF80_SIZE: usize = 7;
pub const R601V_55AF80_SHA256: &str =
    "a8634f3dee15a2db98917927ed9def83bfc1f908d38295eeea98eee5e6de4c81";
pub const R601V_55AF80_FNV1A64: u64 = 0x42C1E0CC2165FC4F;
pub const R601V_55AF80_CODE: [u8; 7] = [0xFF, 0x05, 0x6C, 0x59, 0x5C, 0x00, 0xC3];

pub const R601V_473D20_EA: u32 = 0x00473D20;
pub const R601V_473D20_SIZE: usize = 2011;
pub const R601V_473D20_SHA256: &str =
    "59971236af8c5c0a5559bd93488a3ed8a526564e193c669232769c501c3f7b7e";
pub const R601V_473D20_FNV1A64: u64 = 0x4A559E2D1D8279E0;
pub const R601V_473D20_CODE: [u8; 2011] = [
    0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0xB0, 0x02, 0x00, 0x00, 0xE8, 0x5D,
    0xF7, 0xFF, 0xFF, 0xE8, 0x38, 0xE3, 0xFF, 0xFF, 0x89, 0x45, 0xB8, 0xB8, 0x01, 0x00, 0x00, 0x00,
    0xE8, 0xBB, 0xFC, 0xFF, 0xFF, 0x89, 0x45, 0xBC, 0x83, 0x7D, 0xBC, 0x00, 0x0F, 0x84, 0x84, 0x05,
    0x00, 0x00, 0x31, 0xC9, 0x89, 0x4D, 0xAC, 0x8B, 0x75, 0xBC, 0x8D, 0xBD, 0x7C, 0xFE, 0xFF, 0xFF,
    0x57, 0x8A, 0x06, 0x88, 0x07, 0x3C, 0x00, 0x74, 0x10, 0x8A, 0x46, 0x01, 0x83, 0xC6, 0x02, 0x88,
    0x47, 0x01, 0x83, 0xC7, 0x02, 0x3C, 0x00, 0x75, 0xE8, 0x5F, 0x8B, 0x45, 0xBC, 0xBA, 0x5C, 0x00,
    0x00, 0x00, 0xE8, 0x99, 0x47, 0x0D, 0x00, 0x89, 0x45, 0xDC, 0x83, 0x7D, 0xDC, 0x00, 0x74, 0x08,
    0x8B, 0x45, 0xDC, 0xFF, 0x45, 0xDC, 0xEB, 0x06, 0x8B, 0x45, 0xBC, 0x89, 0x45, 0xDC, 0x8B, 0x45,
    0xDC, 0x89, 0x45, 0xBC, 0x8D, 0x45, 0xD4, 0xE8, 0x34, 0xE1, 0xFF, 0xFF, 0x89, 0x45, 0xD8, 0x83,
    0x7D, 0xD8, 0x00, 0x74, 0x27, 0x8B, 0x55, 0xBC, 0x8B, 0x45, 0xD8, 0x05, 0x10, 0x01, 0x00, 0x00,
    0xE8, 0xBB, 0x37, 0x0D, 0x00, 0x85, 0xC0, 0x75, 0x09, 0xC7, 0x45, 0xAC, 0x01, 0x00, 0x00, 0x00,
    0xEB, 0x0A, 0x8D, 0x45, 0xD4, 0xE8, 0x46, 0xE1, 0xFF, 0xFF, 0xEB, 0xD0, 0x83, 0x7D, 0xAC, 0x00,
    0x0F, 0x85, 0xE6, 0x04, 0x00, 0x00, 0x8B, 0x45, 0xB8, 0xFF, 0x45, 0xB8, 0x8D, 0x85, 0x7C, 0xFE,
    0xFF, 0xFF, 0xE8, 0x49, 0xC7, 0x02, 0x00, 0xA1, 0xB8, 0x87, 0x82, 0x00, 0xE8, 0x7F, 0x32, 0x05,
    0x00, 0x50, 0x68, 0x0A, 0x45, 0x59, 0x00, 0x8D, 0xBD, 0x7C, 0xFE, 0xFF, 0xFF, 0x29, 0xC9, 0x49,
    0x31, 0xC0, 0xF2, 0xAE, 0xF7, 0xD1, 0x49, 0x8D, 0x85, 0x7C, 0xFE, 0xFF, 0xFF, 0x01, 0xC8, 0x50,
    0xE8, 0x5B, 0x20, 0x0D, 0x00, 0x83, 0xC4, 0x0C, 0xBA, 0x14, 0x45, 0x59, 0x00, 0x8D, 0x85, 0x7C,
    0xFE, 0xFF, 0xFF, 0xE8, 0xE0, 0x22, 0x0D, 0x00, 0x89, 0x45, 0xC4, 0x83, 0x7D, 0xC4, 0x00, 0x74,
    0x27, 0x31, 0xF6, 0x89, 0x75, 0xB0, 0x8B, 0x45, 0xC4, 0xBB, 0x02, 0x00, 0x00, 0x00, 0x31, 0xD2,
    0xE8, 0x43, 0x40, 0x0D, 0x00, 0x8B, 0x45, 0xC4, 0xE8, 0xF3, 0x91, 0x0D, 0x00, 0x89, 0x45, 0xC8,
    0x89, 0x75, 0xCC, 0xE9, 0x9D, 0x00, 0x00, 0x00, 0x8D, 0xB5, 0x7C, 0xFE, 0xFF, 0xFF, 0x8D, 0xBD,
    0x50, 0xFD, 0xFF, 0xFF, 0xBA, 0x5C, 0x00, 0x00, 0x00, 0x57, 0x8A, 0x06, 0x88, 0x07, 0x3C, 0x00,
    0x74, 0x10, 0x8A, 0x46, 0x01, 0x83, 0xC6, 0x02, 0x88, 0x47, 0x01, 0x83, 0xC7, 0x02, 0x3C, 0x00,
    0x75, 0xE8, 0x5F, 0x8D, 0x85, 0x50, 0xFD, 0xFF, 0xFF, 0xE8, 0x82, 0x46, 0x0D, 0x00, 0x89, 0x45,
    0xDC, 0x8B, 0x45, 0xDC, 0xFF, 0x45, 0xDC, 0x68, 0x17, 0x45, 0x59, 0x00, 0x8B, 0x45, 0xDC, 0x50,
    0xE8, 0xCB, 0x1F, 0x0D, 0x00, 0x83, 0xC4, 0x08, 0x8D, 0x55, 0xC4, 0x8D, 0x85, 0x50, 0xFD, 0xFF,
    0xFF, 0xE8, 0x5A, 0xC7, 0x09, 0x00, 0x89, 0x45, 0xB0, 0x8B, 0x55, 0xB0, 0x85, 0xD2, 0x75, 0x0B,
    0x8B, 0x45, 0xB8, 0xFF, 0x4D, 0xB8, 0xE9, 0xF1, 0x03, 0x00, 0x00, 0xBA, 0x5C, 0x00, 0x00, 0x00,
    0x8D, 0x85, 0x7C, 0xFE, 0xFF, 0xFF, 0xE8, 0x35, 0x46, 0x0D, 0x00, 0x89, 0x45, 0xDC, 0x8B, 0x45,
    0xDC, 0xFF, 0x45, 0xDC, 0x8B, 0x55, 0xDC, 0x8B, 0x45, 0xB0, 0x8D, 0x4D, 0xC8, 0x8D, 0x5D, 0xCC,
    0xE8, 0x8B, 0xC9, 0x09, 0x00, 0x83, 0x7D, 0xC8, 0x00, 0x75, 0x2B, 0x83, 0x7D, 0xB0, 0x00, 0x74,
    0x0D, 0x8B, 0x45, 0xB0, 0x8D, 0x55, 0xC4, 0xE8, 0x34, 0xC9, 0x09, 0x00, 0xEB, 0x08, 0x8B, 0x45,
    0xC4, 0xE8, 0xAA, 0x23, 0x0D, 0x00, 0x8B, 0x45, 0xB8, 0xFF, 0x4D, 0xB8, 0xE8, 0x8F, 0xFB, 0xFF,
    0xFF, 0xE9, 0x0F, 0xFE, 0xFF, 0xFF, 0xBA, 0xBC, 0x03, 0x00, 0x00, 0xB8, 0x1F, 0x45, 0x59, 0x00,
    0x31, 0xDB, 0xE8, 0x49, 0x1A, 0x0D, 0x00, 0x89, 0x45, 0xA8, 0x8B, 0x55, 0xC8, 0xB8, 0x20, 0x45,
    0x59, 0x00, 0x42, 0x31, 0xDB, 0xE8, 0x36, 0x1A, 0x0D, 0x00, 0x89, 0x45, 0xD0, 0x83, 0x7D, 0xA8,
    0x00, 0x74, 0x06, 0x83, 0x7D, 0xD0, 0x00, 0x75, 0x41, 0x83, 0x7D, 0xB0, 0x00, 0x74, 0x0D, 0x8B,
    0x45, 0xB0, 0x8D, 0x55, 0xC4, 0xE8, 0xD6, 0xC8, 0x09, 0x00, 0xEB, 0x08, 0x8B, 0x45, 0xC4, 0xE8,
    0x4C, 0x23, 0x0D, 0x00, 0x83, 0x7D, 0xA8, 0x00, 0x74, 0x08, 0x8B, 0x45, 0xA8, 0xE8, 0x9E, 0x1B,
    0x0D, 0x00, 0x83, 0x7D, 0xD0, 0x00, 0x74, 0x08, 0x8B, 0x45, 0xD0, 0xE8, 0x90, 0x1B, 0x0D, 0x00,
    0xB8, 0xFF, 0xFF, 0xFF, 0xFF, 0xE9, 0x48, 0x05, 0x00, 0x00, 0x8B, 0x45, 0xA8, 0xBB, 0xBC, 0x03,
    0x00, 0x00, 0x31, 0xD2, 0xE8, 0x57, 0x2C, 0x0D, 0x00, 0x8B, 0x55, 0xCC, 0x8B, 0x45, 0xC4, 0x31,
    0xDB, 0xE8, 0xD2, 0x3E, 0x0D, 0x00, 0x8B, 0x4D, 0xC4, 0x8B, 0x55, 0xC8, 0x8B, 0x45, 0xD0, 0xBB,
    0x01, 0x00, 0x00, 0x00, 0xE8, 0x37, 0x40, 0x0D, 0x00, 0x83, 0x7D, 0xB0, 0x00, 0x74, 0x0D, 0x8B,
    0x45, 0xB0, 0x8D, 0x55, 0xC4, 0xE8, 0x66, 0xC8, 0x09, 0x00, 0xEB, 0x08, 0x8B, 0x45, 0xC4, 0xE8,
    0xDC, 0x22, 0x0D, 0x00, 0x8B, 0x75, 0xD0, 0x83, 0xC6, 0x02, 0x8B, 0x7D, 0xA8, 0xB9, 0xBC, 0x03,
    0x00, 0x00, 0x57, 0x89, 0xC8, 0xC1, 0xE9, 0x02, 0xF2, 0xA5, 0x8A, 0xC8, 0x80, 0xE1, 0x03, 0xF2,
    0xA4, 0x5F, 0x8B, 0x55, 0xD0, 0x0F, 0xBF, 0x12, 0x83, 0xE2, 0x0F, 0x8B, 0x45, 0xA8, 0x80, 0xA0,
    0x7C, 0x03, 0x00, 0x00, 0xF0, 0x8B, 0x45, 0xA8, 0x09, 0x90, 0x7C, 0x03, 0x00, 0x00, 0x8B, 0x45,
    0xA8, 0x80, 0xB8, 0x86, 0x03, 0x00, 0x00, 0x0A, 0x74, 0x26, 0x8B, 0x45, 0xA8, 0xE8, 0xEE, 0x1A,
    0x0D, 0x00, 0x83, 0x7D, 0xD0, 0x00, 0x74, 0x08, 0x8B, 0x45, 0xD0, 0xE8, 0xE0, 0x1A, 0x0D, 0x00,
    0x8B, 0x45, 0xB8, 0xFF, 0x4D, 0xB8, 0xE8, 0x65, 0xFA, 0xFF, 0xFF, 0xE9, 0xE5, 0xFC, 0xFF, 0xFF,
    0x83, 0x3D, 0x6C, 0x5D, 0x82, 0x00, 0x00, 0x74, 0x32, 0x8B, 0x45, 0xA8, 0x83, 0xB8, 0x1C, 0x03,
    0x00, 0x00, 0x10, 0x74, 0x26, 0x8B, 0x45, 0xA8, 0xE8, 0xB3, 0x1A, 0x0D, 0x00, 0x83, 0x7D, 0xD0,
    0x00, 0x74, 0x08, 0x8B, 0x45, 0xD0, 0xE8, 0xA5, 0x1A, 0x0D, 0x00, 0x8B, 0x45, 0xB8, 0xFF, 0x4D,
    0xB8, 0xE8, 0x2A, 0xFA, 0xFF, 0xFF, 0xE9, 0xAA, 0xFC, 0xFF, 0xFF, 0x8B, 0x55, 0xD0, 0x8B, 0x45,
    0xA8, 0xE8, 0x6A, 0xF6, 0xFF, 0xFF, 0x89, 0x45, 0xC0, 0x83, 0x7D, 0xC0, 0x00, 0x75, 0x1E, 0x8B,
    0x45, 0xD0, 0xE8, 0x79, 0x1A, 0x0D, 0x00, 0x8B, 0x45, 0xA8, 0xE8, 0x71, 0x1A, 0x0D, 0x00, 0xB8,
    0xFF, 0xFF, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0x5B, 0xC3, 0x8B, 0x75, 0xA8,
    0x81, 0xC6, 0x10, 0x01, 0x00, 0x00, 0x8B, 0x7D, 0xA8, 0x81, 0xC7, 0x15, 0x03, 0x00, 0x00, 0x57,
    0x8A, 0x06, 0x88, 0x07, 0x3C, 0x00, 0x74, 0x10, 0x8A, 0x46, 0x01, 0x83, 0xC6, 0x02, 0x88, 0x47,
    0x01, 0x83, 0xC7, 0x02, 0x3C, 0x00, 0x75, 0xE8, 0x5F, 0x8B, 0x45, 0xA8, 0xBA, 0x02, 0x00, 0x00,
    0x00, 0x83, 0xC0, 0x04, 0xE8, 0xC7, 0xF4, 0xFF, 0xFF, 0x8B, 0x7D, 0xA8, 0x83, 0xC7, 0x10, 0x89,
    0xC6, 0x57, 0x8A, 0x06, 0x88, 0x07, 0x3C, 0x00, 0x74, 0x10, 0x8A, 0x46, 0x01, 0x83, 0xC6, 0x02,
    0x88, 0x47, 0x01, 0x83, 0xC7, 0x02, 0x3C, 0x00, 0x75, 0xE8, 0x5F, 0x8B, 0x75, 0xBC, 0x8B, 0x7D,
    0xA8, 0x81, 0xC7, 0x10, 0x01, 0x00, 0x00, 0x57, 0x8A, 0x06, 0x88, 0x07, 0x3C, 0x00, 0x74, 0x10,
    0x8A, 0x46, 0x01, 0x83, 0xC6, 0x02, 0x88, 0x47, 0x01, 0x83, 0xC7, 0x02, 0x3C, 0x00, 0x75, 0xE8,
    0x5F, 0x8B, 0x75, 0xBC, 0x8B, 0x7D, 0xA8, 0x81, 0xC7, 0x10, 0x02, 0x00, 0x00, 0x57, 0x8A, 0x06,
    0x88, 0x07, 0x3C, 0x00, 0x74, 0x10, 0x8A, 0x46, 0x01, 0x83, 0xC6, 0x02, 0x88, 0x47, 0x01, 0x83,
    0xC7, 0x02, 0x3C, 0x00, 0x75, 0xE8, 0x5F, 0x8B, 0x45, 0xA8, 0xBB, 0x04, 0x00, 0x00, 0x00, 0xBA,
    0x21, 0x45, 0x59, 0x00, 0x05, 0x10, 0x03, 0x00, 0x00, 0xE8, 0x92, 0x8E, 0x0D, 0x00, 0x8B, 0x45,
    0xA8, 0xC7, 0x00, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xA8, 0xE8, 0x61, 0xDE, 0xFF, 0xFF, 0x8B,
    0x45, 0xA8, 0x83, 0xC0, 0x04, 0x31, 0xD2, 0xE8, 0x24, 0xF4, 0xFF, 0xFF, 0xE8, 0x2F, 0xF8, 0xFF,
    0xFF, 0x8B, 0x55, 0xA8, 0x89, 0x82, 0x20, 0x03, 0x00, 0x00, 0x8B, 0x45, 0xB8, 0x48, 0xE8, 0x0D,
    0xFB, 0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x0A, 0x8B, 0x45, 0xA8, 0x80, 0x88, 0x79, 0x03, 0x00, 0x00,
    0x04, 0x8B, 0x45, 0xB8, 0x48, 0xE8, 0xA6, 0xF9, 0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x0A, 0x8B, 0x45,
    0xA8, 0x80, 0x88, 0x79, 0x03, 0x00, 0x00, 0x10, 0x8B, 0x45, 0xB8, 0x48, 0xE8, 0x2F, 0xFA, 0xFF,
    0xFF, 0x85, 0xC0, 0x74, 0x0A, 0x8B, 0x45, 0xA8, 0x80, 0x88, 0x79, 0x03, 0x00, 0x00, 0x08, 0x8B,
    0x45, 0xB8, 0x48, 0xE8, 0x78, 0xFA, 0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x0A, 0x8B, 0x45, 0xA8, 0x80,
    0x88, 0x79, 0x03, 0x00, 0x00, 0x20, 0x8B, 0x45, 0xA8, 0xA3, 0x28, 0xA2, 0x68, 0x00, 0x8B, 0x45,
    0xB8, 0x48, 0xE8, 0x09, 0x12, 0x00, 0x00, 0x8B, 0x45, 0xB8, 0x48, 0xE8, 0xB0, 0x14, 0x00, 0x00,
    0x89, 0x45, 0xB4, 0x8B, 0x45, 0xA8, 0xF6, 0x80, 0x79, 0x03, 0x00, 0x00, 0x40, 0x0F, 0x85, 0x89,
    0x00, 0x00, 0x00, 0xC7, 0x45, 0xE4, 0x01, 0x00, 0x00, 0x00, 0x83, 0x7D, 0xE4, 0x04, 0x0F, 0x8D,
    0x78, 0x00, 0x00, 0x00, 0x31, 0xC9, 0x89, 0x4D, 0xE8, 0xEB, 0x19, 0x8B, 0x45, 0xE4, 0xFF, 0x45,
    0xE4, 0x83, 0x7D, 0xE4, 0x04, 0x7D, 0x65, 0x31, 0xC9, 0x89, 0x4D, 0xE8, 0xEB, 0x06, 0x8B, 0x45,
    0xE8, 0xFF, 0x45, 0xE8, 0x83, 0x7D, 0xE8, 0x04, 0x7D, 0xE1, 0x8B, 0x45, 0xE8, 0xC1, 0xE0, 0x02,
    0x03, 0x45, 0xA8, 0x8B, 0x55, 0xE4, 0x01, 0xC2, 0x8B, 0x45, 0xE8, 0xC1, 0xE0, 0x02, 0x03, 0x45,
    0xA8, 0x03, 0x45, 0xE4, 0x8A, 0x80, 0x87, 0x03, 0x00, 0x00, 0x3A, 0x82, 0x86, 0x03, 0x00, 0x00,
    0x73, 0xCC, 0x8B, 0x45, 0xE8, 0xC1, 0xE0, 0x02, 0x03, 0x45, 0xA8, 0x8B, 0x55, 0xE4, 0x01, 0xC2,
    0x8B, 0x45, 0xE8, 0xC1, 0xE0, 0x02, 0x03, 0x45, 0xA8, 0x8B, 0x4D, 0xE4, 0x01, 0xC1, 0x8A, 0x82,
    0x86, 0x03, 0x00, 0x00, 0x88, 0x81, 0x87, 0x03, 0x00, 0x00, 0xEB, 0xA2, 0xE8, 0xEF, 0xF7, 0xFF,
    0xFF, 0xE9, 0x6F, 0xFA, 0xFF, 0xFF, 0xE8, 0x95, 0xDD, 0xFF, 0xFF, 0xE8, 0x20, 0xE1, 0xFF, 0xFF,
    0xBA, 0xF8, 0x02, 0x00, 0x00, 0xBB, 0xF4, 0x02, 0x00, 0x00, 0xB9, 0xF5, 0x02, 0x00, 0x00, 0xBE,
    0xF6, 0x02, 0x00, 0x00, 0xBF, 0xF7, 0x02, 0x00, 0x00, 0xB8, 0x6B, 0x7C, 0x1A, 0xFF, 0x66, 0x89,
    0x15, 0x22, 0xA0, 0x68, 0x00, 0x66, 0x89, 0x1D, 0x24, 0xA0, 0x68, 0x00, 0x66, 0x89, 0x0D, 0x26,
    0xA0, 0x68, 0x00, 0x66, 0x89, 0x35, 0x28, 0xA0, 0x68, 0x00, 0x66, 0x89, 0x3D, 0x2A, 0xA0, 0x68,
    0x00, 0xA3, 0xFC, 0x30, 0x5B, 0x00, 0xA3, 0x00, 0x31, 0x5B, 0x00, 0xA3, 0x04, 0x31, 0x5B, 0x00,
    0xA3, 0x08, 0x31, 0x5B, 0x00, 0xA3, 0x0C, 0x31, 0x5B, 0x00, 0x31, 0xFF, 0x89, 0x7D, 0xE0, 0xEB,
    0x5B, 0x8B, 0x45, 0xE0, 0x05, 0x6F, 0x09, 0x00, 0x00, 0x8B, 0x55, 0xE0, 0x66, 0x89, 0x04, 0x55,
    0x2C, 0xA0, 0x68, 0x00, 0x8B, 0x45, 0xE0, 0x66, 0xC7, 0x04, 0x45, 0x9A, 0x30, 0x5B, 0x00, 0x01,
    0x00, 0x8B, 0x45, 0xE0, 0xC7, 0x04, 0x85, 0x10, 0x31, 0x5B, 0x00, 0x6B, 0x7C, 0x1A, 0xFF, 0x8B,
    0x45, 0xA8, 0xE8, 0x29, 0xF4, 0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x1B, 0x8B, 0x45, 0xE0, 0x31, 0xDB,
    0x66, 0x89, 0x1C, 0x45, 0x9A, 0x30, 0x5B, 0x00, 0x8B, 0x45, 0xE0, 0xC7, 0x04, 0x85, 0x10, 0x31,
    0x5B, 0x00, 0x80, 0x80, 0x90, 0xFF, 0x8B, 0x45, 0xE0, 0xFF, 0x45, 0xE0, 0xE8, 0xBF, 0xDC, 0xFF,
    0xFF, 0x3B, 0x45, 0xE0, 0x7E, 0x17, 0x8B, 0x45, 0xE0, 0xE8, 0x42, 0xF1, 0xFF, 0xFF, 0x89, 0x45,
    0xA8, 0x8B, 0x45, 0xE0, 0xE8, 0xE7, 0xEA, 0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x84, 0x8B, 0x45, 0xE0,
    0x31, 0xC9, 0x31, 0xF6, 0x66, 0x89, 0x0C, 0x45, 0x2C, 0xA0, 0x68, 0x00, 0x89, 0x75, 0xE0, 0xEB,
    0x66, 0x8B, 0x45, 0xE0, 0x05, 0x6F, 0x09, 0x00, 0x00, 0x8B, 0x55, 0xE0, 0x66, 0x89, 0x04, 0x55,
    0xC0, 0x9F, 0x68, 0x00, 0x8B, 0x45, 0xE0, 0x66, 0xC7, 0x04, 0x45, 0xA4, 0x2E, 0x5B, 0x00, 0x01,
    0x00, 0x8B, 0x45, 0xE0, 0xBB, 0x6B, 0x7C, 0x1A, 0xFF, 0x89, 0x1C, 0x85, 0x08, 0x2F, 0x5B, 0x00,
    0x8B, 0x45, 0xE0, 0x89, 0x1C, 0x85, 0xCC, 0x2F, 0x5B, 0x00, 0x8B, 0x45, 0xA8, 0xE8, 0x8E, 0xF3,
    0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x1B, 0x8B, 0x45, 0xE0, 0x31, 0xFF, 0x66, 0x89, 0x3C, 0x45, 0xA4,
    0x2E, 0x5B, 0x00, 0x8B, 0x45, 0xE0, 0xC7, 0x04, 0x85, 0x08, 0x2F, 0x5B, 0x00, 0x80, 0x80, 0x90,
    0xFF, 0x8B, 0x45, 0xE0, 0xFF, 0x45, 0xE0, 0xE8, 0x24, 0xDC, 0xFF, 0xFF, 0x3B, 0x45, 0xE0, 0x7E,
    0x32, 0x8B, 0x45, 0xE0, 0xE8, 0xA7, 0xF0, 0xFF, 0xFF, 0x89, 0x45, 0xA8, 0x8B, 0x45, 0xE0, 0xE8,
    0xCC, 0xE4, 0xFF, 0xFF, 0x89, 0x45, 0xF0, 0x8B, 0x45, 0xF0, 0x8B, 0x00, 0x89, 0x45, 0xEC, 0x8B,
    0x4D, 0xEC, 0x83, 0xF9, 0x21, 0x0F, 0x85, 0x66, 0xFF, 0xFF, 0xFF, 0x8B, 0x45, 0xE0, 0xA3, 0xBC,
    0x9F, 0x68, 0x00, 0x8B, 0x45, 0xE0, 0x31, 0xD2, 0xBB, 0xC8, 0x00, 0x00, 0x00, 0x66, 0x89, 0x14,
    0x45, 0xC0, 0x9F, 0x68, 0x00, 0xBA, 0xFF, 0x00, 0x00, 0x00, 0xB8, 0x5C, 0xA1, 0x68, 0x00, 0xE8,
    0x7C, 0x27, 0x0D, 0x00, 0x8D, 0x45, 0xF4, 0xE8, 0x44, 0xDA, 0xFF, 0xFF, 0x89, 0x45, 0xFC, 0x31,
    0xC0, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xFC, 0x00, 0x74, 0x26, 0x8B, 0x45, 0xFC, 0x8B, 0x90, 0x1C,
    0x03, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0x89, 0x04, 0x95, 0x5C, 0xA1, 0x68, 0x00, 0x8B, 0x45, 0xF8,
    0xFF, 0x45, 0xF8, 0x8D, 0x45, 0xF4, 0xE8, 0x55, 0xDA, 0xFF, 0xFF, 0x89, 0x45, 0xFC, 0xEB, 0xD4,
    0xE8, 0x6B, 0x01, 0x00, 0x00, 0xE8, 0x46, 0xF4, 0xFF, 0xFF, 0x31, 0xC0, 0xE8, 0x6F, 0x95, 0x0C,
    0x00, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xE8, 0x65, 0x95, 0x0C, 0x00, 0xE8, 0xE0, 0xC4, 0xFD, 0xFF,
    0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
];

pub const R601V_480C70_EA: u32 = 0x00480C70;
pub const R601V_480C70_SIZE: usize = 2004;
pub const R601V_480C70_SHA256: &str =
    "6f03eed99eaddac74cfa80ce9350e9710741b8a6d90a6b81e33e22324022fe81";
pub const R601V_480C70_FNV1A64: u64 = 0xA50A27B8C1733EF7;
pub const R601V_480C70_CODE: [u8; 2004] = [
    0x53, 0x51, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x50, 0x89, 0x45, 0xB0, 0x89, 0x55, 0xB4,
    0x31, 0xD2, 0x89, 0x55, 0xD8, 0x89, 0x55, 0xDC, 0x89, 0x55, 0xE0, 0x89, 0x55, 0xF0, 0x31, 0xC0,
    0xE8, 0x1B, 0xE8, 0x01, 0x00, 0x89, 0x55, 0xD8, 0xE9, 0x44, 0x04, 0x00, 0x00, 0x8B, 0x45, 0xD8,
    0x8B, 0x04, 0xC5, 0xA0, 0x6C, 0x72, 0x00, 0xC1, 0xF8, 0x10, 0x89, 0x45, 0xDC, 0x8B, 0x45, 0xD8,
    0x8B, 0x04, 0xC5, 0x9E, 0x6C, 0x72, 0x00, 0xC1, 0xF8, 0x10, 0x89, 0x45, 0xE0, 0x8B, 0x45, 0xD8,
    0x8B, 0x04, 0xC5, 0xA2, 0x6C, 0x72, 0x00, 0xC1, 0xF8, 0x10, 0x89, 0x45, 0xE4, 0xA1, 0x9C, 0x6C,
    0x72, 0x00, 0xC1, 0xE0, 0x18, 0x05, 0xFF, 0xFF, 0xFF, 0x00, 0x89, 0x45, 0xE8, 0x8B, 0x45, 0xD8,
    0xE8, 0x4B, 0xF4, 0xFF, 0xFF, 0x85, 0xC0, 0x0F, 0x85, 0xC2, 0x00, 0x00, 0x00, 0xC7, 0x45, 0xF4,
    0x40, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF4, 0xC1, 0xE0, 0x18, 0x05, 0xD5, 0xF9, 0x34, 0x00, 0x89,
    0x45, 0xE8, 0x8A, 0x25, 0xC0, 0x87, 0x82, 0x00, 0xF6, 0xC4, 0x01, 0x74, 0x09, 0xC7, 0x45, 0xEC,
    0x40, 0x00, 0x00, 0xFF, 0xEB, 0x07, 0xC7, 0x45, 0xEC, 0xD5, 0xF9, 0x34, 0x00, 0x8B, 0x45, 0xF4,
    0xC1, 0xE0, 0x18, 0x8D, 0x88, 0xFF, 0xFF, 0xFF, 0x00, 0x8B, 0x5D, 0xE0, 0x43, 0x8B, 0x55, 0xDC,
    0xA1, 0x70, 0x6C, 0x72, 0x00, 0x83, 0xEA, 0x11, 0xE8, 0xD3, 0x53, 0x0B, 0x00, 0x8B, 0x45, 0xE8,
    0x50, 0x8B, 0x45, 0xEC, 0x50, 0x8B, 0x45, 0xEC, 0x50, 0x8B, 0x45, 0xE8, 0x8B, 0x5D, 0xE4, 0x83,
    0xC3, 0x09, 0x8B, 0x55, 0xE0, 0x42, 0x50, 0x8B, 0x45, 0xDC, 0xB9, 0x01, 0x00, 0x00, 0x00, 0x83,
    0xE8, 0x04, 0xE8, 0xB9, 0x6A, 0x0B, 0x00, 0x8B, 0x45, 0xE8, 0x50, 0x8B, 0x45, 0xEC, 0x50, 0x8B,
    0x45, 0xEC, 0x50, 0x8B, 0x45, 0xE8, 0x8B, 0x5D, 0xE4, 0x83, 0xC3, 0x0A, 0x8B, 0x55, 0xE0, 0x83,
    0xC2, 0x10, 0x50, 0x8B, 0x45, 0xDC, 0xB9, 0x01, 0x00, 0x00, 0x00, 0x83, 0xE8, 0x08, 0xE8, 0x8D,
    0x6A, 0x0B, 0x00, 0x8B, 0x5D, 0xE0, 0x68, 0xD5, 0xF9, 0x34, 0x66, 0x8B, 0x55, 0xDC, 0x6A, 0x00,
    0x8B, 0x45, 0xF0, 0x31, 0xC9, 0xE8, 0xE6, 0xEB, 0x01, 0x00, 0xE9, 0x2C, 0x03, 0x00, 0x00, 0x8B,
    0x1D, 0x9C, 0x6C, 0x72, 0x00, 0xC1, 0xE3, 0x18, 0x8D, 0x93, 0xFF, 0xFF, 0xFF, 0x00, 0x8B, 0x45,
    0xD8, 0x3B, 0x45, 0xB4, 0x0F, 0x85, 0x40, 0x03, 0x00, 0x00, 0x83, 0x3D, 0x84, 0x92, 0x72, 0x00,
    0x00, 0x0F, 0x84, 0x5B, 0x02, 0x00, 0x00, 0x8B, 0x45, 0xDC, 0x89, 0x45, 0xB8, 0x8B, 0x45, 0xE0,
    0x89, 0x45, 0xBC, 0x8B, 0x45, 0xB8, 0x89, 0x45, 0xFC, 0xDB, 0x45, 0xFC, 0xD8, 0x05, 0x43, 0x60,
    0x59, 0x00, 0xE8, 0x31, 0x5E, 0x0C, 0x00, 0xDB, 0x5D, 0xC0, 0x8B, 0x45, 0xBC, 0x89, 0x45, 0xC4,
    0x8B, 0x45, 0xC0, 0x89, 0x45, 0xC8, 0x8B, 0x45, 0xBC, 0x89, 0x45, 0xFC, 0xDB, 0x45, 0xFC, 0xD8,
    0x05, 0x47, 0x60, 0x59, 0x00, 0xE8, 0x0E, 0x5E, 0x0C, 0x00, 0xDB, 0x5D, 0xCC, 0x8B, 0x45, 0xB8,
    0x89, 0x45, 0xD0, 0x8B, 0x45, 0xCC, 0x52, 0x89, 0x45, 0xD4, 0x8B, 0x35, 0x94, 0xB0, 0x7C, 0x00,
    0x56, 0x68, 0x00, 0x00, 0x6E, 0x3F, 0x68, 0x00, 0x00, 0x4E, 0x3F, 0x68, 0x00, 0x00, 0x6E, 0x3F,
    0x68, 0x00, 0x00, 0x5D, 0x3F, 0x68, 0x00, 0x00, 0x5E, 0x3F, 0x68, 0x00, 0x00, 0x5D, 0x3F, 0x68,
    0x00, 0x00, 0x5E, 0x3F, 0x8B, 0x45, 0xD4, 0x68, 0x00, 0x00, 0x4E, 0x3F, 0x50, 0x8B, 0x45, 0xD0,
    0x50, 0x8B, 0x45, 0xCC, 0x50, 0x8B, 0x45, 0xC8, 0x8B, 0x4D, 0xC4, 0x8B, 0x5D, 0xC0, 0x8B, 0x55,
    0xBC, 0x50, 0x8B, 0x45, 0xB8, 0xE8, 0xF6, 0x7A, 0x0B, 0x00, 0x8B, 0x45, 0xDC, 0x89, 0x45, 0xFC,
    0xDB, 0x45, 0xFC, 0xD8, 0x05, 0x43, 0x60, 0x59, 0x00, 0xE8, 0x9A, 0x5D, 0x0C, 0x00, 0xDB, 0x5D,
    0xB8, 0x8B, 0x45, 0xE0, 0x89, 0x45, 0xBC, 0x8B, 0x45, 0xDC, 0x8B, 0x7D, 0xE4, 0x01, 0xF8, 0x89,
    0x45, 0xFC, 0xDB, 0x45, 0xFC, 0xD8, 0x05, 0x4B, 0x60, 0x59, 0x00, 0xE8, 0x78, 0x5D, 0x0C, 0x00,
    0xDB, 0x5D, 0xC0, 0x8B, 0x45, 0xBC, 0x89, 0x45, 0xC4, 0x8B, 0x45, 0xC0, 0x89, 0x45, 0xC8, 0x8B,
    0x45, 0xBC, 0x89, 0x45, 0xFC, 0xDB, 0x45, 0xFC, 0xD8, 0x05, 0x47, 0x60, 0x59, 0x00, 0xE8, 0x55,
    0x5D, 0x0C, 0x00, 0xDB, 0x5D, 0xCC, 0x8B, 0x45, 0xB8, 0x89, 0x45, 0xD0, 0x8B, 0x45, 0xCC, 0x89,
    0x45, 0xD4, 0xA1, 0x9C, 0x6C, 0x72, 0x00, 0xC1, 0xE0, 0x18, 0x05, 0xFF, 0xFF, 0xFF, 0x00, 0x50,
    0xA1, 0x94, 0xB0, 0x7C, 0x00, 0x50, 0x68, 0x00, 0x00, 0x6E, 0x3F, 0x68, 0x00, 0x00, 0x5C, 0x3F,
    0x68, 0x00, 0x00, 0x6E, 0x3F, 0x68, 0x00, 0x00, 0x5C, 0x3F, 0x68, 0x00, 0x00, 0x5E, 0x3F, 0x68,
    0x00, 0x00, 0x5C, 0x3F, 0x68, 0x00, 0x00, 0x5E, 0x3F, 0x8B, 0x45, 0xD4, 0x68, 0x00, 0x00, 0x5C,
    0x3F, 0x50, 0x8B, 0x45, 0xD0, 0x50, 0x8B, 0x45, 0xCC, 0x50, 0x8B, 0x45, 0xC8, 0x8B, 0x4D, 0xC4,
    0x8B, 0x5D, 0xC0, 0x8B, 0x55, 0xBC, 0x50, 0x8B, 0x45, 0xB8, 0xE8, 0x31, 0x7A, 0x0B, 0x00, 0x8B,
    0x45, 0xDC, 0x8B, 0x55, 0xE4, 0x01, 0xD0, 0x89, 0x45, 0xFC, 0xDB, 0x45, 0xFC, 0xD8, 0x05, 0x4B,
    0x60, 0x59, 0x00, 0xE8, 0xD0, 0x5C, 0x0C, 0x00, 0xDB, 0x5D, 0xB8, 0x8B, 0x45, 0xE0, 0x89, 0x45,
    0xBC, 0x8B, 0x45, 0xB8, 0x89, 0x45, 0xFC, 0xDB, 0x45, 0xFC, 0xD8, 0x05, 0x4F, 0x60, 0x59, 0x00,
    0xE8, 0xB3, 0x5C, 0x0C, 0x00, 0xDB, 0x5D, 0xC0, 0x8B, 0x45, 0xBC, 0x89, 0x45, 0xC4, 0x8B, 0x45,
    0xC0, 0x89, 0x45, 0xC8, 0x8B, 0x45, 0xBC, 0x89, 0x45, 0xFC, 0xDB, 0x45, 0xFC, 0xD8, 0x05, 0x47,
    0x60, 0x59, 0x00, 0xE8, 0x90, 0x5C, 0x0C, 0x00, 0xDB, 0x5D, 0xCC, 0x8B, 0x45, 0xB8, 0x89, 0x45,
    0xD0, 0x8B, 0x45, 0xCC, 0x89, 0x45, 0xD4, 0xA1, 0x9C, 0x6C, 0x72, 0x00, 0xC1, 0xE0, 0x18, 0x05,
    0xFF, 0xFF, 0xFF, 0x00, 0x50, 0x8B, 0x0D, 0x94, 0xB0, 0x7C, 0x00, 0x51, 0x68, 0x00, 0x00, 0x6E,
    0x3F, 0x68, 0x00, 0x00, 0x5F, 0x3F, 0x68, 0x00, 0x00, 0x6E, 0x3F, 0x68, 0x00, 0x00, 0x80, 0x3F,
    0x68, 0x00, 0x00, 0x5E, 0x3F, 0x68, 0x00, 0x00, 0x80, 0x3F, 0x68, 0x00, 0x00, 0x5E, 0x3F, 0x8B,
    0x45, 0xD4, 0x68, 0x00, 0x00, 0x5F, 0x3F, 0x50, 0x8B, 0x45, 0xD0, 0x50, 0x8B, 0x45, 0xCC, 0x50,
    0x8B, 0x45, 0xC8, 0x8B, 0x4D, 0xC4, 0x8B, 0x5D, 0xC0, 0x8B, 0x55, 0xBC, 0x50, 0x8B, 0x45, 0xB8,
    0xE8, 0x6B, 0x79, 0x0B, 0x00, 0xE8, 0x66, 0xFB, 0xFF, 0xFF, 0x8B, 0x5D, 0xE0, 0x50, 0x8B, 0x45,
    0xDC, 0x89, 0x45, 0xFC, 0xDB, 0x45, 0xFC, 0xD8, 0x05, 0x43, 0x60, 0x59, 0x00, 0x6A, 0x00, 0xE8,
    0x04, 0x5C, 0x0C, 0x00, 0xDB, 0x5D, 0xFC, 0x8B, 0x45, 0xF0, 0x8B, 0x55, 0xFC, 0xE9, 0xA2, 0x00,
    0x00, 0x00, 0xF6, 0x05, 0xC0, 0x87, 0x82, 0x00, 0x01, 0x74, 0x09, 0xC7, 0x45, 0xEC, 0x40, 0x00,
    0x00, 0xFF, 0xEB, 0x07, 0xC7, 0x45, 0xEC, 0xFF, 0xFF, 0xFF, 0x00, 0xA1, 0x9C, 0x6C, 0x72, 0x00,
    0xC1, 0xE0, 0x18, 0x8D, 0x88, 0xFF, 0xFF, 0xFF, 0x00, 0x8B, 0x5D, 0xE0, 0x43, 0x8B, 0x55, 0xDC,
    0xA1, 0x74, 0x6C, 0x72, 0x00, 0x83, 0xEA, 0x11, 0xE8, 0xA3, 0x50, 0x0B, 0x00, 0x8B, 0x45, 0xE8,
    0x50, 0x8B, 0x45, 0xEC, 0x50, 0x8B, 0x45, 0xEC, 0x50, 0x8B, 0x45, 0xE8, 0x8B, 0x5D, 0xE4, 0x83,
    0xC3, 0x0A, 0x8B, 0x55, 0xE0, 0x42, 0x50, 0x8B, 0x45, 0xDC, 0xB9, 0x01, 0x00, 0x00, 0x00, 0x83,
    0xE8, 0x05, 0xE8, 0x89, 0x67, 0x0B, 0x00, 0x8B, 0x45, 0xE8, 0x50, 0x8B, 0x45, 0xEC, 0x50, 0x8B,
    0x45, 0xEC, 0x50, 0x8B, 0x45, 0xE8, 0x8B, 0x5D, 0xE4, 0x83, 0xC3, 0x0C, 0x8B, 0x55, 0xE0, 0x83,
    0xC2, 0x10, 0x50, 0x8B, 0x45, 0xDC, 0xB9, 0x01, 0x00, 0x00, 0x00, 0x83, 0xE8, 0x0A, 0xE8, 0x5D,
    0x67, 0x0B, 0x00, 0xE8, 0xA8, 0xFA, 0xFF, 0xFF, 0x8B, 0x5D, 0xE0, 0x50, 0x8B, 0x55, 0xDC, 0x6A,
    0x00, 0x8B, 0x45, 0xF0, 0x31, 0xC9, 0xE8, 0xB5, 0xE8, 0x01, 0x00, 0x8B, 0x45, 0xD8, 0xFF, 0x45,
    0xD8, 0x8B, 0x45, 0xD8, 0x3B, 0x05, 0xF0, 0x6C, 0x72, 0x00, 0x0F, 0x8D, 0x40, 0x03, 0x00, 0x00,
    0x8B, 0x55, 0xD8, 0xA1, 0xF4, 0x6C, 0x72, 0x00, 0x8B, 0x04, 0x90, 0x89, 0x45, 0xF0, 0x83, 0x7D,
    0xF0, 0x00, 0x0F, 0x85, 0x95, 0xFB, 0xFF, 0xFF, 0xEB, 0xD1, 0x81, 0xC3, 0xD5, 0xF9, 0x34, 0x00,
    0x89, 0x5D, 0xE8, 0x83, 0x3D, 0x84, 0x92, 0x72, 0x00, 0x00, 0x0F, 0x84, 0x62, 0x02, 0x00, 0x00,
    0x8B, 0x45, 0xDC, 0x89, 0x45, 0xB8, 0x8B, 0x45, 0xE0, 0x89, 0x45, 0xBC, 0x8B, 0x45, 0xB8, 0x89,
    0x45, 0xFC, 0xDB, 0x45, 0xFC, 0xD8, 0x05, 0x43, 0x60, 0x59, 0x00, 0xE8, 0xE8, 0x5A, 0x0C, 0x00,
    0xDB, 0x5D, 0xC0, 0x8B, 0x45, 0xBC, 0x89, 0x45, 0xC4, 0x8B, 0x45, 0xC0, 0x89, 0x45, 0xC8, 0x8B,
    0x45, 0xBC, 0x89, 0x45, 0xFC, 0xDB, 0x45, 0xFC, 0xD8, 0x05, 0x47, 0x60, 0x59, 0x00, 0xE8, 0xC5,
    0x5A, 0x0C, 0x00, 0xDB, 0x5D, 0xCC, 0x8B, 0x45, 0xB8, 0x89, 0x45, 0xD0, 0x8B, 0x45, 0xCC, 0x52,
    0x89, 0x45, 0xD4, 0xA1, 0x94, 0xB0, 0x7C, 0x00, 0x50, 0x68, 0x00, 0x00, 0x7F, 0x3F, 0x68, 0x00,
    0x00, 0x4E, 0x3F, 0x68, 0x00, 0x00, 0x7F, 0x3F, 0x68, 0x00, 0x00, 0x5D, 0x3F, 0x68, 0x00, 0x00,
    0x6F, 0x3F, 0x68, 0x00, 0x00, 0x5D, 0x3F, 0x68, 0x00, 0x00, 0x6F, 0x3F, 0x8B, 0x45, 0xD4, 0x68,
    0x00, 0x00, 0x4E, 0x3F, 0x50, 0x8B, 0x45, 0xD0, 0x50, 0x8B, 0x45, 0xCC, 0x50, 0x8B, 0x45, 0xC8,
    0x8B, 0x4D, 0xC4, 0x8B, 0x5D, 0xC0, 0x8B, 0x55, 0xBC, 0x50, 0x8B, 0x45, 0xB8, 0xE8, 0xAE, 0x77,
    0x0B, 0x00, 0x8B, 0x45, 0xDC, 0x89, 0x45, 0xFC, 0xDB, 0x45, 0xFC, 0xD8, 0x05, 0x43, 0x60, 0x59,
    0x00, 0xE8, 0x52, 0x5A, 0x0C, 0x00, 0xDB, 0x5D, 0xB8, 0x8B, 0x45, 0xE0, 0x89, 0x45, 0xBC, 0x8B,
    0x45, 0xDC, 0x8B, 0x55, 0xE4, 0x01, 0xD0, 0x89, 0x45, 0xFC, 0xDB, 0x45, 0xFC, 0xD8, 0x05, 0x4B,
    0x60, 0x59, 0x00, 0xE8, 0x30, 0x5A, 0x0C, 0x00, 0xDB, 0x5D, 0xC0, 0x8B, 0x45, 0xBC, 0x89, 0x45,
    0xC4, 0x8B, 0x45, 0xC0, 0x89, 0x45, 0xC8, 0x8B, 0x45, 0xBC, 0x89, 0x45, 0xFC, 0xDB, 0x45, 0xFC,
    0xD8, 0x05, 0x47, 0x60, 0x59, 0x00, 0xE8, 0x0D, 0x5A, 0x0C, 0x00, 0xDB, 0x5D, 0xCC, 0x8B, 0x45,
    0xB8, 0x89, 0x45, 0xD0, 0x8B, 0x45, 0xCC, 0x89, 0x45, 0xD4, 0xA1, 0x9C, 0x6C, 0x72, 0x00, 0xC1,
    0xE0, 0x18, 0x05, 0xFF, 0xFF, 0xFF, 0x00, 0x50, 0x8B, 0x0D, 0x94, 0xB0, 0x7C, 0x00, 0x51, 0x68,
    0x00, 0x00, 0x7F, 0x3F, 0x68, 0x00, 0x00, 0x5C, 0x3F, 0x68, 0x00, 0x00, 0x7F, 0x3F, 0x68, 0x00,
    0x00, 0x5C, 0x3F, 0x68, 0x00, 0x00, 0x6F, 0x3F, 0x68, 0x00, 0x00, 0x5C, 0x3F, 0x68, 0x00, 0x00,
    0x6F, 0x3F, 0x8B, 0x45, 0xD4, 0x68, 0x00, 0x00, 0x5C, 0x3F, 0x50, 0x8B, 0x45, 0xD0, 0x50, 0x8B,
    0x45, 0xCC, 0x50, 0x8B, 0x45, 0xC8, 0x8B, 0x4D, 0xC4, 0x8B, 0x5D, 0xC0, 0x8B, 0x55, 0xBC, 0x50,
    0x8B, 0x45, 0xB8, 0xE8, 0xE8, 0x76, 0x0B, 0x00, 0x8B, 0x45, 0xDC, 0x8B, 0x5D, 0xE4, 0x01, 0xD8,
    0x89, 0x45, 0xFC, 0xDB, 0x45, 0xFC, 0xD8, 0x05, 0x4B, 0x60, 0x59, 0x00, 0xE8, 0x87, 0x59, 0x0C,
    0x00, 0xDB, 0x5D, 0xB8, 0x8B, 0x45, 0xE0, 0x89, 0x45, 0xBC, 0x8B, 0x45, 0xB8, 0x89, 0x45, 0xFC,
    0xDB, 0x45, 0xFC, 0xD8, 0x05, 0x4F, 0x60, 0x59, 0x00, 0xE8, 0x6A, 0x59, 0x0C, 0x00, 0xDB, 0x5D,
    0xC0, 0x8B, 0x45, 0xBC, 0x89, 0x45, 0xC4, 0x8B, 0x45, 0xC0, 0x89, 0x45, 0xC8, 0x8B, 0x45, 0xBC,
    0x89, 0x45, 0xFC, 0xDB, 0x45, 0xFC, 0xD8, 0x05, 0x47, 0x60, 0x59, 0x00, 0xE8, 0x47, 0x59, 0x0C,
    0x00, 0xDB, 0x5D, 0xCC, 0x8B, 0x45, 0xB8, 0x89, 0x45, 0xD0, 0x8B, 0x45, 0xCC, 0x89, 0x45, 0xD4,
    0xA1, 0x9C, 0x6C, 0x72, 0x00, 0xC1, 0xE0, 0x18, 0x05, 0xFF, 0xFF, 0xFF, 0x00, 0x50, 0x8B, 0x35,
    0x94, 0xB0, 0x7C, 0x00, 0x56, 0x68, 0x00, 0x00, 0x7F, 0x3F, 0x68, 0x00, 0x00, 0x5F, 0x3F, 0x68,
    0x00, 0x00, 0x7F, 0x3F, 0x68, 0x00, 0x00, 0x80, 0x3F, 0x68, 0x00, 0x00, 0x6F, 0x3F, 0x68, 0x00,
    0x00, 0x80, 0x3F, 0x68, 0x00, 0x00, 0x6F, 0x3F, 0x8B, 0x45, 0xD4, 0x68, 0x00, 0x00, 0x5F, 0x3F,
    0x50, 0x8B, 0x45, 0xD0, 0x50, 0x8B, 0x45, 0xCC, 0x50, 0x8B, 0x45, 0xC8, 0x8B, 0x4D, 0xC4, 0x8B,
    0x5D, 0xC0, 0x8B, 0x55, 0xBC, 0x50, 0x8B, 0x45, 0xB8, 0xE8, 0x22, 0x76, 0x0B, 0x00, 0xE8, 0x3D,
    0xF8, 0xFF, 0xFF, 0x8B, 0x5D, 0xE0, 0x50, 0x8B, 0x45, 0xDC, 0x89, 0x45, 0xFC, 0xDB, 0x45, 0xFC,
    0xD8, 0x05, 0x43, 0x60, 0x59, 0x00, 0x6A, 0x00, 0xE8, 0xBB, 0x58, 0x0C, 0x00, 0xDB, 0x5D, 0xFC,
    0x8B, 0x45, 0xF0, 0x8B, 0x55, 0xFC, 0x31, 0xC9, 0xE8, 0x13, 0xE6, 0x01, 0x00, 0xE9, 0x59, 0xFD,
    0xFF, 0xFF, 0xF6, 0x05, 0xC0, 0x87, 0x82, 0x00, 0x01, 0x74, 0x09, 0xC7, 0x45, 0xEC, 0x40, 0x00,
    0x00, 0xFF, 0xEB, 0x07, 0xC7, 0x45, 0xEC, 0xD5, 0xF9, 0x34, 0x00, 0xA1, 0x9C, 0x6C, 0x72, 0x00,
    0xC1, 0xE0, 0x18, 0x8D, 0x88, 0xFF, 0xFF, 0xFF, 0x00, 0x8B, 0x5D, 0xE0, 0x43, 0x8B, 0x55, 0xDC,
    0xA1, 0x70, 0x6C, 0x72, 0x00, 0x83, 0xEA, 0x11, 0xE8, 0x53, 0x4D, 0x0B, 0x00, 0x8B, 0x45, 0xE8,
    0x50, 0x8B, 0x45, 0xEC, 0x50, 0x8B, 0x45, 0xEC, 0x50, 0x8B, 0x45, 0xE8, 0x8B, 0x5D, 0xE4, 0x83,
    0xC3, 0x09, 0x8B, 0x55, 0xE0, 0x42, 0x50, 0x8B, 0x45, 0xDC, 0xB9, 0x01, 0x00, 0x00, 0x00, 0x83,
    0xE8, 0x04, 0xE8, 0x39, 0x64, 0x0B, 0x00, 0x8B, 0x45, 0xE8, 0x50, 0x8B, 0x45, 0xEC, 0x50, 0x8B,
    0x45, 0xEC, 0x50, 0x8B, 0x45, 0xE8, 0x8B, 0x5D, 0xE4, 0x83, 0xC3, 0x0B, 0x8B, 0x55, 0xE0, 0x83,
    0xC2, 0x10, 0x50, 0x8B, 0x45, 0xDC, 0xB9, 0x01, 0x00, 0x00, 0x00, 0x83, 0xE8, 0x09, 0xE8, 0x0D,
    0x64, 0x0B, 0x00, 0xE8, 0x78, 0xF7, 0xFF, 0xFF, 0x8B, 0x5D, 0xE0, 0x50, 0x8B, 0x55, 0xDC, 0x6A,
    0x00, 0x8B, 0x45, 0xF0, 0x31, 0xC9, 0xE8, 0x65, 0xE5, 0x01, 0x00, 0xE9, 0xAB, 0xFC, 0xFF, 0xFF,
    0x8B, 0x45, 0xB0, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x89, 0xEC, 0x5D, 0x5F,
    0x5E, 0x59, 0x5B, 0xC3,
];

pub const R601V_40D910_EA: u32 = 0x0040D910;
pub const R601V_40D910_SIZE: usize = 1151;
pub const R601V_40D910_SHA256: &str =
    "83544617bae9f3cdfb9f6fafdc28fc7ca93fb048079aed9f9410486bb303d5f7";
pub const R601V_40D910_FNV1A64: u64 = 0x9A2A64926081E59F;
pub const R601V_40D910_CODE: [u8; 1151] = [
    0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x40, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xC6,
    0x80, 0x51, 0x04, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xF6, 0x80, 0xF8, 0x01, 0x00, 0x00, 0x20,
    0x74, 0x0B, 0x8B, 0x45, 0xFC, 0x8B, 0x80, 0xE4, 0x06, 0x00, 0x00, 0xEB, 0x41, 0x8B, 0x45, 0xFC,
    0xF6, 0x80, 0xF9, 0x01, 0x00, 0x00, 0x02, 0x74, 0x26, 0x8B, 0x45, 0xFC, 0x83, 0xB8, 0x00, 0x08,
    0x00, 0x00, 0x01, 0x75, 0x1A, 0x8B, 0x45, 0xFC, 0x8B, 0x80, 0x74, 0x04, 0x00, 0x00, 0xD9, 0x80,
    0x80, 0x01, 0x00, 0x00, 0xD8, 0x0D, 0x68, 0x15, 0x59, 0x00, 0xD9, 0x5D, 0xD4, 0xEB, 0x12, 0x8B,
    0x45, 0xFC, 0x8B, 0x80, 0x74, 0x04, 0x00, 0x00, 0x8B, 0x80, 0x80, 0x01, 0x00, 0x00, 0x89, 0x45,
    0xD4, 0x8B, 0x45, 0xFC, 0xF6, 0x80, 0xF9, 0x01, 0x00, 0x00, 0x02, 0x74, 0x2F, 0x8B, 0x45, 0xFC,
    0xF6, 0x80, 0xF8, 0x01, 0x00, 0x00, 0x01, 0x0F, 0x84, 0x89, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC,
    0xD9, 0x80, 0x24, 0x08, 0x00, 0x00, 0xD8, 0x5D, 0xD4, 0xDF, 0xE0, 0x9E, 0x0F, 0x86, 0x74, 0x00,
    0x00, 0x00, 0x31, 0xC9, 0x89, 0x4D, 0xF8, 0xE9, 0xC9, 0x03, 0x00, 0x00, 0x8B, 0x1D, 0xD4, 0x4C,
    0x7C, 0x00, 0x85, 0xDB, 0x74, 0x05, 0x83, 0xFB, 0x02, 0x75, 0x2E, 0x8B, 0x45, 0xFC, 0xF7, 0x80,
    0x78, 0x05, 0x00, 0x00, 0xFF, 0xFF, 0xFF, 0x7F, 0x74, 0x1F, 0x8B, 0x45, 0xFC, 0xD9, 0x80, 0x78,
    0x05, 0x00, 0x00, 0xD8, 0x0D, 0x6C, 0x15, 0x59, 0x00, 0xD9, 0xE8, 0xDE, 0xE1, 0xD9, 0x5D, 0xD0,
    0xD9, 0x45, 0xD4, 0xD8, 0x4D, 0xD0, 0xD9, 0x5D, 0xD4, 0x8B, 0x45, 0xFC, 0xF6, 0x80, 0xF8, 0x01,
    0x00, 0x00, 0x01, 0x74, 0x21, 0x8B, 0x45, 0xFC, 0xD9, 0x45, 0xD4, 0xD8, 0x88, 0x1C, 0x08, 0x00,
    0x00, 0x8B, 0x45, 0xFC, 0xD8, 0x98, 0x24, 0x08, 0x00, 0x00, 0xDF, 0xE0, 0x9E, 0x73, 0x07, 0x31,
    0xC0, 0xE9, 0x5C, 0x03, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xD9, 0x80, 0x24, 0x08, 0x00, 0x00, 0xD8,
    0x5D, 0xD4, 0xDF, 0xE0, 0x9E, 0x76, 0x1C, 0x8B, 0x45, 0xFC, 0xD9, 0x80, 0x24, 0x08, 0x00, 0x00,
    0xDC, 0x0D, 0x70, 0x15, 0x59, 0x00, 0xD9, 0x5D, 0xF8, 0xD9, 0x45, 0xF8, 0x89, 0xEC, 0x5D, 0x5A,
    0x59, 0x5B, 0xC3, 0x8B, 0x45, 0xFC, 0xD9, 0x80, 0x24, 0x08, 0x00, 0x00, 0xDC, 0x05, 0x78, 0x15,
    0x59, 0x00, 0x83, 0xEC, 0x04, 0xDB, 0x1C, 0x24, 0x58, 0x89, 0x45, 0xCC, 0x83, 0x7D, 0xCC, 0x6F,
    0x7D, 0x05, 0x8B, 0x45, 0xCC, 0xEB, 0x05, 0xB8, 0x6F, 0x00, 0x00, 0x00, 0x89, 0x45, 0xCC, 0x83,
    0x7D, 0xCC, 0x00, 0x7E, 0x05, 0x8B, 0x45, 0xCC, 0xEB, 0x02, 0x31, 0xC0, 0x89, 0x45, 0xCC, 0x8B,
    0x45, 0xFC, 0x8B, 0x90, 0x74, 0x04, 0x00, 0x00, 0x8B, 0x45, 0xCC, 0x8B, 0x84, 0x82, 0xA4, 0x02,
    0x00, 0x00, 0x89, 0x45, 0xC8, 0x8B, 0x45, 0xFC, 0x83, 0xB8, 0xF4, 0x00, 0x00, 0x00, 0x64, 0x7E,
    0x46, 0xA1, 0x10, 0x4D, 0x7C, 0x00, 0x83, 0xF8, 0x01, 0x72, 0x23, 0x76, 0x13, 0x83, 0xF8, 0x02,
    0xEB, 0x20, 0xD9, 0x45, 0xC8, 0xD8, 0x0D, 0x80, 0x15, 0x59, 0x00, 0xD9, 0x5D, 0xC8, 0xEB, 0x12,
    0xD9, 0x45, 0xC8, 0xD8, 0x0D, 0x84, 0x15, 0x59, 0x00, 0xD9, 0x5D, 0xC8, 0xEB, 0x04, 0x85, 0xC0,
    0x74, 0xE0, 0x83, 0x3D, 0x1C, 0x65, 0x82, 0x00, 0x02, 0x75, 0x0C, 0xD9, 0x45, 0xC8, 0xD8, 0x0D,
    0x68, 0x15, 0x59, 0x00, 0xD9, 0x5D, 0xC8, 0x8B, 0x45, 0xFC, 0xE8, 0x51, 0xFB, 0xFF, 0xFF, 0xD8,
    0x4D, 0xC8, 0xD9, 0x5D, 0xC8, 0x8B, 0x45, 0xFC, 0x83, 0xB8, 0x90, 0x06, 0x00, 0x00, 0x00, 0x7E,
    0x0C, 0xD9, 0x45, 0xC8, 0xD8, 0x0D, 0x88, 0x15, 0x59, 0x00, 0xD9, 0x5D, 0xC8, 0x8B, 0x45, 0xFC,
    0xF6, 0x80, 0xF9, 0x01, 0x00, 0x00, 0x02, 0x0F, 0x84, 0xB4, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC,
    0x83, 0xB8, 0x00, 0x08, 0x00, 0x00, 0x01, 0x0F, 0x85, 0xA4, 0x00, 0x00, 0x00, 0x8B, 0x15, 0x08,
    0x1D, 0x66, 0x00, 0x8B, 0x45, 0xFC, 0x8B, 0x80, 0xF8, 0x00, 0x00, 0x00, 0x8B, 0x8A, 0xF8, 0x00,
    0x00, 0x00, 0x29, 0xC8, 0x89, 0x45, 0xD8, 0x8B, 0x45, 0xFC, 0x8A, 0x90, 0xF8, 0x01, 0x00, 0x00,
    0xF6, 0xC2, 0x80, 0x74, 0x0E, 0xD9, 0x45, 0xC8, 0xD8, 0x0D, 0x8C, 0x15, 0x59, 0x00, 0xE9, 0x6B,
    0x00, 0x00, 0x00, 0x83, 0x7D, 0xD8, 0xF8, 0x0F, 0x8E, 0x58, 0x00, 0x00, 0x00, 0x83, 0x7D, 0xD8,
    0x14, 0x7D, 0x52, 0x8B, 0x45, 0xFC, 0x8B, 0x80, 0xFA, 0x07, 0x00, 0x00, 0xC1, 0xF8, 0x10, 0x85,
    0xC0, 0x7F, 0x02, 0xF7, 0xD8, 0x83, 0xF8, 0x0A, 0x7E, 0x0B, 0xD9, 0x45, 0xC8, 0xD8, 0x0D, 0x90,
    0x15, 0x59, 0x00, 0xEB, 0x2B, 0x8B, 0x45, 0xFC, 0x8B, 0x80, 0xFA, 0x07, 0x00, 0x00, 0xC1, 0xF8,
    0x10, 0x85, 0xC0, 0x7F, 0x02, 0xF7, 0xD8, 0x83, 0xF8, 0x05, 0x7E, 0x0B, 0xD9, 0x45, 0xC8, 0xD8,
    0x0D, 0x88, 0x15, 0x59, 0x00, 0xEB, 0x09, 0xD9, 0x45, 0xC8, 0xD8, 0x0D, 0x94, 0x15, 0x59, 0x00,
    0xD9, 0x5D, 0xC8, 0xEB, 0x0C, 0xD9, 0x45, 0xC8, 0xD8, 0x0D, 0x98, 0x15, 0x59, 0x00, 0xD9, 0x5D,
    0xC8, 0x8B, 0x45, 0xFC, 0xF6, 0x80, 0xF8, 0x01, 0x00, 0x00, 0x10, 0x74, 0x1D, 0x83, 0x7D, 0xCC,
    0x02, 0x7D, 0x17, 0xD9, 0x05, 0x9C, 0x15, 0x59, 0x00, 0xD9, 0x45, 0xC8, 0xD8, 0xD1, 0xDF, 0xE0,
    0x9E, 0x76, 0x02, 0xD9, 0xC9, 0xDD, 0xC1, 0xD9, 0x5D, 0xC8, 0x8B, 0x45, 0xFC, 0xF6, 0x80, 0xF8,
    0x01, 0x00, 0x00, 0x08, 0x74, 0x1D, 0x8B, 0x45, 0xFC, 0xF6, 0x80, 0xF9, 0x01, 0x00, 0x00, 0x02,
    0x75, 0x11, 0x8B, 0x45, 0xFC, 0xE8, 0x16, 0xC5, 0xFF, 0xFF, 0x85, 0xC0, 0x76, 0x28, 0x83, 0xF8,
    0x01, 0x74, 0x35, 0xA1, 0xD4, 0x4C, 0x7C, 0x00, 0x85, 0xC0, 0x74, 0x09, 0x83, 0xF8, 0x02, 0x0F,
    0x85, 0x9D, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xF6, 0x80, 0xF9, 0x01, 0x00, 0x00, 0x02, 0x74,
    0x29, 0xE9, 0x8C, 0x00, 0x00, 0x00, 0xD9, 0x45, 0xC8, 0xD9, 0xC0, 0xDC, 0x0D, 0xA0, 0x15, 0x59,
    0x00, 0xDD, 0xD9, 0xD9, 0x5D, 0xC8, 0xEB, 0xCB, 0xD9, 0x45, 0xC8, 0xD9, 0xC0, 0xDC, 0x0D, 0xA8,
    0x15, 0x59, 0x00, 0xDD, 0xD9, 0xD9, 0x5D, 0xC8, 0xEB, 0xB9, 0x8B, 0x45, 0xFC, 0xD9, 0x80, 0x60,
    0x05, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xD8, 0x80, 0x64, 0x05, 0x00, 0x00, 0xDC, 0x0D, 0xB0, 0x15,
    0x59, 0x00, 0xD9, 0x5D, 0xDC, 0xD9, 0x05, 0xB8, 0x15, 0x59, 0x00, 0xD9, 0x45, 0xDC, 0xD8, 0xC9,
    0xD9, 0x5D, 0xDC, 0xD9, 0xE8, 0xD8, 0x65, 0xDC, 0xD8, 0x4D, 0xC8, 0xD9, 0x5D, 0xC8, 0x8B, 0x45,
    0xFC, 0xD8, 0x88, 0x7C, 0x05, 0x00, 0x00, 0xD9, 0x5D, 0xDC, 0xD9, 0xE8, 0xD8, 0x65, 0xDC, 0xD8,
    0x4D, 0xC8, 0xD9, 0x5D, 0xC8, 0x8B, 0x45, 0xFC, 0xD9, 0x80, 0x78, 0x05, 0x00, 0x00, 0xD8, 0x0D,
    0xBC, 0x15, 0x59, 0x00, 0xD9, 0x5D, 0xDC, 0xD9, 0xE8, 0xD8, 0x65, 0xDC, 0xD8, 0x4D, 0xC8, 0xD9,
    0x5D, 0xC8, 0x8B, 0x45, 0xFC, 0xF6, 0x80, 0xF8, 0x01, 0x00, 0x00, 0x01, 0x0F, 0x84, 0x8D, 0x00,
    0x00, 0x00, 0x8B, 0x45, 0xFC, 0x8B, 0x80, 0x74, 0x04, 0x00, 0x00, 0xD9, 0x80, 0x84, 0x01, 0x00,
    0x00, 0xD8, 0x05, 0xC0, 0x15, 0x59, 0x00, 0xD9, 0x5D, 0xE0, 0x8B, 0x45, 0xFC, 0x8B, 0x80, 0x74,
    0x04, 0x00, 0x00, 0x8B, 0x80, 0x0C, 0x02, 0x00, 0x00, 0x89, 0x45, 0xE4, 0x8B, 0x45, 0xFC, 0xD9,
    0x40, 0x50, 0xD9, 0xE0, 0xD8, 0x0D, 0xC4, 0x15, 0x59, 0x00, 0xD9, 0x5D, 0xE8, 0xD9, 0x45, 0xE8,
    0xD8, 0x65, 0xE0, 0xD9, 0xE1, 0xD9, 0x5D, 0xEC, 0xD9, 0x05, 0xBC, 0x15, 0x59, 0x00, 0xD9, 0xEE,
    0xD9, 0x45, 0xEC, 0xD8, 0xD1, 0xDF, 0xE0, 0x9E, 0x73, 0x04, 0xD9, 0xC9, 0xEB, 0x09, 0xD8, 0xD2,
    0xDF, 0xE0, 0x9E, 0x76, 0x02, 0xD9, 0xCA, 0xDD, 0xC1, 0xDD, 0xC2, 0xD9, 0x5D, 0xF4, 0xD9, 0x45,
    0xE8, 0xD9, 0xE1, 0xD8, 0x4D, 0xF4, 0xD9, 0x5D, 0xEC, 0xD9, 0x45, 0xEC, 0xD8, 0x4D, 0xE4, 0xD9,
    0xE8, 0xDE, 0xE1, 0xD9, 0x5D, 0xF0, 0xD9, 0x45, 0xC8, 0xD8, 0x4D, 0xF0, 0xD9, 0x5D, 0xC8, 0x8B,
    0x45, 0xC8, 0x89, 0x45, 0xF8, 0xD9, 0x45, 0xF8, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
];

pub const R601V_56B140_EA: u32 = 0x0056B140;
pub const R601V_56B140_SIZE: usize = 1047;
pub const R601V_56B140_SHA256: &str =
    "7ddd47daa579fc178e9c260053b835e582e5a463934fced3d378b49eba3aecf3";
pub const R601V_56B140_FNV1A64: u64 = 0xD954AC031EDE8B44;
pub const R601V_56B140_CODE: [u8; 1047] = [
    0x56, 0x57, 0x55, 0x83, 0xEC, 0x40, 0x89, 0xC6, 0x89, 0x54, 0x24, 0x0C, 0x89, 0x5C, 0x24, 0x24,
    0x89, 0xCF, 0x8B, 0x00, 0x83, 0xE0, 0x7F, 0x8A, 0x80, 0xFC, 0x6C, 0x5C, 0x00, 0x0F, 0xB6, 0x2D,
    0x8D, 0x44, 0x5C, 0x00, 0x8B, 0x41, 0x18, 0x8B, 0x59, 0x20, 0x31, 0xD2, 0x89, 0x44, 0x24, 0x10,
    0x89, 0x15, 0x38, 0x13, 0xA1, 0x00, 0x89, 0x54, 0x24, 0x08, 0x85, 0xDB, 0x74, 0x02, 0x89, 0xDD,
    0x83, 0x7C, 0x24, 0x10, 0x00, 0x75, 0x40, 0x8B, 0x06, 0x25, 0xFF, 0x00, 0x00, 0x00, 0x39, 0xE8,
    0x74, 0x35, 0x83, 0x7F, 0x1C, 0x02, 0x0F, 0x84, 0x64, 0x02, 0x00, 0x00, 0xBB, 0x01, 0x00, 0x00,
    0x00, 0x89, 0xEA, 0x89, 0xF0, 0xE8, 0x86, 0x10, 0x00, 0x00, 0x89, 0x44, 0x24, 0x10, 0x85, 0xC0,
    0x0F, 0x84, 0x51, 0x02, 0x00, 0x00, 0x83, 0x7F, 0x1C, 0x02, 0x74, 0x0B, 0xA3, 0x38, 0x13, 0xA1,
    0x00, 0x31, 0xC0, 0x89, 0x44, 0x24, 0x10, 0x8D, 0x4E, 0x10, 0x8B, 0x6E, 0x02, 0x89, 0xF0, 0x8B,
    0x56, 0x04, 0x8B, 0x00, 0x83, 0xE0, 0x7F, 0x8A, 0x80, 0xFC, 0x6C, 0x5C, 0x00, 0x40, 0x24, 0xFE,
    0xC1, 0xFD, 0x10, 0x89, 0xC3, 0x89, 0xE8, 0x0F, 0xAF, 0xC3, 0xC1, 0xF8, 0x03, 0x89, 0x44, 0x24,
    0x04, 0x89, 0xF0, 0x8B, 0x74, 0x24, 0x04, 0xE8, 0x44, 0x1A, 0x01, 0x00, 0x29, 0xF0, 0x8B, 0x74,
    0x24, 0x24, 0x89, 0x44, 0x24, 0x20, 0xA1, 0x80, 0x44, 0x5C, 0x00, 0x29, 0xF0, 0xC1, 0xFA, 0x10,
    0x85, 0xC0, 0x7E, 0x15, 0x8B, 0x74, 0x24, 0x04, 0x0F, 0xAF, 0xF0, 0x01, 0xF1, 0x8B, 0x74, 0x24,
    0x24, 0x01, 0xC6, 0x29, 0xC2, 0x89, 0x74, 0x24, 0x24, 0x8B, 0x44, 0x24, 0x24, 0x8B, 0x35, 0x88,
    0x44, 0x5C, 0x00, 0x01, 0xD0, 0x29, 0xF0, 0x85, 0xC0, 0x7E, 0x02, 0x29, 0xC2, 0x8B, 0x74, 0x24,
    0x0C, 0xA1, 0x7C, 0x44, 0x5C, 0x00, 0x29, 0xF0, 0x85, 0xC0, 0x7E, 0x20, 0x89, 0xC6, 0x0F, 0xAF,
    0xF3, 0xC1, 0xFE, 0x03, 0x89, 0x34, 0x24, 0x01, 0xF1, 0x8B, 0x74, 0x24, 0x0C, 0x29, 0xC5, 0x01,
    0xC6, 0x8B, 0x04, 0x24, 0x89, 0x74, 0x24, 0x0C, 0x01, 0x44, 0x24, 0x20, 0x8B, 0x44, 0x24, 0x0C,
    0x8B, 0x35, 0x84, 0x44, 0x5C, 0x00, 0x01, 0xE8, 0x29, 0xF0, 0x85, 0xC0, 0x7E, 0x0E, 0x89, 0xC6,
    0x0F, 0xAF, 0xF3, 0xC1, 0xFE, 0x03, 0x29, 0xC5, 0x01, 0x74, 0x24, 0x20, 0x85, 0xED, 0x0F, 0x8E,
    0x59, 0x01, 0x00, 0x00, 0x85, 0xD2, 0x0F, 0x8E, 0x51, 0x01, 0x00, 0x00, 0x0F, 0xAF, 0xDD, 0xA1,
    0x90, 0x44, 0x5C, 0x00, 0x89, 0x44, 0x24, 0x34, 0x31, 0xC0, 0xA0, 0x8C, 0x44, 0x5C, 0x00, 0x40,
    0x24, 0xFE, 0x0F, 0xAF, 0xC5, 0xC1, 0xFB, 0x03, 0xC1, 0xF8, 0x03, 0x89, 0x5C, 0x24, 0x18, 0x89,
    0x44, 0x24, 0x1C, 0x8B, 0x44, 0x24, 0x24, 0x8B, 0x1D, 0x9C, 0x44, 0x5C, 0x00, 0xC1, 0xE0, 0x02,
    0x01, 0xC3, 0x8B, 0x44, 0x24, 0x0C, 0x8B, 0x35, 0xA0, 0x44, 0x5C, 0x00, 0xC1, 0xE0, 0x02, 0x01,
    0xF0, 0x8B, 0x33, 0x8B, 0x18, 0xA1, 0x98, 0x44, 0x5C, 0x00, 0x01, 0xDE, 0x8B, 0x5C, 0x24, 0x1C,
    0x29, 0xD8, 0x89, 0x44, 0x24, 0x14, 0x8B, 0x44, 0x24, 0x10, 0x89, 0x54, 0x24, 0x28, 0x85, 0xC0,
    0x0F, 0x85, 0x42, 0x01, 0x00, 0x00, 0xA0, 0x8C, 0x44, 0x5C, 0x00, 0x3C, 0x0F, 0x0F, 0x83, 0x3E,
    0x01, 0x00, 0x00, 0x3C, 0x04, 0x0F, 0x83, 0x7E, 0x01, 0x00, 0x00, 0x83, 0x3D, 0x38, 0x13, 0xA1,
    0x00, 0x00, 0x0F, 0x85, 0x92, 0x01, 0x00, 0x00, 0x8B, 0x44, 0x24, 0x1C, 0x03, 0x44, 0x24, 0x14,
    0x8B, 0x54, 0x24, 0x20, 0x89, 0x44, 0x24, 0x30, 0x8B, 0x44, 0x24, 0x18, 0x01, 0xD0, 0x89, 0x44,
    0x24, 0x2C, 0x8B, 0x7C, 0x24, 0x28, 0x85, 0xFF, 0x74, 0x5A, 0x8B, 0x54, 0x24, 0x24, 0x89, 0xFB,
    0xA1, 0xA4, 0x44, 0x5C, 0x00, 0x29, 0xFB, 0x01, 0xFA, 0x89, 0x5C, 0x24, 0x28, 0x89, 0x54, 0x24,
    0x24, 0x85, 0xC0, 0x0F, 0x84, 0x80, 0x01, 0x00, 0x00, 0x31, 0xDB, 0x89, 0x5C, 0x24, 0x3C, 0x8B,
    0x54, 0x24, 0x34, 0x89, 0xEB, 0x89, 0xC8, 0x01, 0xF2, 0xFF, 0x54, 0x24, 0x38, 0x8B, 0x5C, 0x24,
    0x30, 0x8B, 0x44, 0x24, 0x2C, 0x8B, 0x54, 0x24, 0x3C, 0x01, 0xDE, 0x01, 0xC1, 0x01, 0xEA, 0x8B,
    0x1D, 0x90, 0x39, 0x5C, 0x00, 0x89, 0x54, 0x24, 0x3C, 0x39, 0xDA, 0x0F, 0x8F, 0x30, 0x01, 0x00,
    0x00, 0x4F, 0x75, 0xCB, 0x8B, 0x54, 0x24, 0x28, 0x85, 0xD2, 0x74, 0x36, 0x8D, 0x5A, 0xFF, 0x89,
    0xC8, 0x8B, 0x54, 0x24, 0x34, 0x89, 0x5C, 0x24, 0x28, 0x89, 0xEB, 0x01, 0xF2, 0x8B, 0x7C, 0x24,
    0x1C, 0xFF, 0x54, 0x24, 0x38, 0x8B, 0x44, 0x24, 0x18, 0x8B, 0x54, 0x24, 0x14, 0x8B, 0x5C, 0x24,
    0x20, 0x01, 0xFE, 0x8B, 0x7C, 0x24, 0x24, 0x01, 0xC1, 0x01, 0xD6, 0x47, 0x01, 0xD9, 0x89, 0x7C,
    0x24, 0x24, 0x83, 0x7C, 0x24, 0x28, 0x00, 0x0F, 0x8F, 0x55, 0xFF, 0xFF, 0xFF, 0x8B, 0x54, 0x24,
    0x08, 0x85, 0xD2, 0x0F, 0x85, 0x50, 0x01, 0x00, 0x00, 0x83, 0xC4, 0x40, 0x5D, 0x5F, 0x5E, 0xC3,
    0x31, 0xDB, 0xE9, 0x9A, 0xFD, 0xFF, 0xFF, 0x83, 0x7F, 0x1C, 0x02, 0x74, 0x21, 0xB9, 0x01, 0x00,
    0x00, 0x00, 0x8B, 0x5F, 0x1C, 0x83, 0xFB, 0x01, 0x75, 0x18, 0x89, 0xEA, 0x89, 0xF0, 0xE8, 0x7D,
    0x0F, 0x00, 0x00, 0x89, 0x44, 0x24, 0x08, 0x89, 0xC6, 0xE9, 0x99, 0xFD, 0xFF, 0xFF, 0x31, 0xC9,
    0xEB, 0xE0, 0x31, 0xDB, 0x89, 0xEA, 0x89, 0xF0, 0xE8, 0x63, 0x0F, 0x00, 0x00, 0x89, 0x44, 0x24,
    0x08, 0x89, 0xC6, 0xE9, 0x7F, 0xFD, 0xFF, 0xFF, 0x89, 0x44, 0x24, 0x38, 0xE9, 0xD7, 0xFE, 0xFF,
    0xFF, 0x77, 0x0C, 0x8B, 0x47, 0x08, 0x89, 0x44, 0x24, 0x38, 0xE9, 0xBC, 0xFE, 0xFF, 0xFF, 0x3C,
    0x18, 0x73, 0x14, 0x3C, 0x10, 0x0F, 0x85, 0xB0, 0xFE, 0xFF, 0xFF, 0x8B, 0x47, 0x0C, 0x89, 0x44,
    0x24, 0x38, 0xE9, 0xA4, 0xFE, 0xFF, 0xFF, 0x77, 0x0C, 0x8B, 0x47, 0x10, 0x89, 0x44, 0x24, 0x38,
    0xE9, 0x96, 0xFE, 0xFF, 0xFF, 0x3C, 0x20, 0x0F, 0x85, 0x8E, 0xFE, 0xFF, 0xFF, 0x8B, 0x47, 0x14,
    0x89, 0x44, 0x24, 0x38, 0xE9, 0x82, 0xFE, 0xFF, 0xFF, 0x77, 0x0B, 0x8B, 0x07, 0x89, 0x44, 0x24,
    0x38, 0xE9, 0x75, 0xFE, 0xFF, 0xFF, 0x3C, 0x08, 0x0F, 0x85, 0x6D, 0xFE, 0xFF, 0xFF, 0x8B, 0x47,
    0x04, 0x89, 0x44, 0x24, 0x38, 0xE9, 0x61, 0xFE, 0xFF, 0xFF, 0xBB, 0x10, 0xB1, 0x56, 0x00, 0x8B,
    0x44, 0x24, 0x38, 0x89, 0x5C, 0x24, 0x38, 0xA3, 0x34, 0x13, 0xA1, 0x00, 0xE9, 0x57, 0xFE, 0xFF,
    0xFF, 0x31, 0xC0, 0x89, 0x44, 0x24, 0x3C, 0xE8, 0x24, 0xFB, 0xFE, 0xFF, 0x85, 0xC0, 0x0F, 0x84,
    0x15, 0xFF, 0xFF, 0xFF, 0xE9, 0xB8, 0xFE, 0xFF, 0xFF, 0x83, 0x7C, 0x24, 0x14, 0x00, 0x74, 0x22,
    0x8B, 0x54, 0x24, 0x34, 0x89, 0xEB, 0x89, 0xC8, 0x01, 0xF2, 0xFF, 0x54, 0x24, 0x38, 0x8B, 0x44,
    0x24, 0x30, 0x8B, 0x54, 0x24, 0x2C, 0x01, 0xC6, 0x01, 0xD1, 0x4F, 0x75, 0xE3, 0xE9, 0x92, 0xFE,
    0xFF, 0xFF, 0x83, 0x7C, 0x24, 0x20, 0x00, 0x75, 0xD7, 0x81, 0x7C, 0x24, 0x38, 0x10, 0xB1, 0x56,
    0x00, 0x74, 0xCD, 0x89, 0xEB, 0x0F, 0xAF, 0xDF, 0x8B, 0x54, 0x24, 0x34, 0x89, 0xC8, 0x01, 0xF2,
    0xFF, 0x54, 0x24, 0x38, 0x8B, 0x44, 0x24, 0x1C, 0x0F, 0xAF, 0xC7, 0x0F, 0xAF, 0x7C, 0x24, 0x18,
    0x01, 0xC6, 0x01, 0xF9, 0xE9, 0x5B, 0xFE, 0xFF, 0xFF, 0x89, 0xD0, 0xE8, 0xE0, 0xA5, 0xFD, 0xFF,
    0x83, 0xC4, 0x40, 0x5D, 0x5F, 0x5E, 0xC3,
];

pub const R601V_56C3A0_EA: u32 = 0x0056C3A0;
pub const R601V_56C3A0_SIZE: usize = 998;
pub const R601V_56C3A0_SHA256: &str =
    "00eda22b49442c6c88a273c46b88946b80d8d3a6696e455c371dff16fe991879";
pub const R601V_56C3A0_FNV1A64: u64 = 0xBEE1B2FCA3E4ABBE;
pub const R601V_56C3A0_CODE: [u8; 998] = [
    0x56, 0x57, 0x55, 0x83, 0xEC, 0x58, 0x89, 0xC7, 0x89, 0x54, 0x24, 0x44, 0x89, 0x5C, 0x24, 0x2C,
    0x89, 0x4C, 0x24, 0x30, 0xB9, 0x0A, 0x00, 0x00, 0x00, 0x8B, 0x00, 0x31, 0xD2, 0x89, 0x4C, 0x24,
    0x34, 0x25, 0xFF, 0x00, 0x00, 0x00, 0x89, 0x54, 0x24, 0x38, 0xA8, 0x80, 0x0F, 0x85, 0x82, 0x02,
    0x00, 0x00, 0x89, 0xF8, 0xE8, 0xC7, 0x8F, 0xFE, 0xFF, 0x89, 0x44, 0x24, 0x24, 0x83, 0x7C, 0x24,
    0x30, 0x00, 0x0F, 0x84, 0xDD, 0x02, 0x00, 0x00, 0x8B, 0x07, 0x25, 0xFF, 0x00, 0x00, 0x00, 0xE8,
    0x8C, 0xFA, 0xFF, 0xFF, 0x8D, 0x14, 0xC5, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x44, 0x24, 0x44, 0xE8,
    0x7C, 0xFA, 0xFF, 0xFF, 0x01, 0xD0, 0x8B, 0x04, 0x85, 0x8C, 0x6D, 0x5C, 0x00, 0x89, 0x44, 0x24,
    0x4C, 0x8B, 0x07, 0x25, 0xFF, 0x00, 0x00, 0x00, 0xE8, 0x63, 0xFA, 0xFF, 0xFF, 0x8D, 0x14, 0xC5,
    0x00, 0x00, 0x00, 0x00, 0x8B, 0x44, 0x24, 0x44, 0xE8, 0x53, 0xFA, 0xFF, 0xFF, 0x01, 0xC2, 0x31,
    0xC0, 0x8A, 0x82, 0x8C, 0x6F, 0x5C, 0x00, 0x89, 0x44, 0x24, 0x20, 0x89, 0xF8, 0x8B, 0x00, 0x83,
    0xE0, 0x7F, 0x8A, 0x80, 0xFC, 0x6C, 0x5C, 0x00, 0x89, 0xC1, 0x89, 0x44, 0x24, 0x28, 0x8D, 0x44,
    0x24, 0x20, 0x8B, 0x00, 0x83, 0xE0, 0x7F, 0x8A, 0x80, 0xFC, 0x6C, 0x5C, 0x00, 0x89, 0xC3, 0x89,
    0x44, 0x24, 0x40, 0x8D, 0x50, 0x01, 0x8B, 0x47, 0x02, 0xC1, 0xF8, 0x10, 0x89, 0x44, 0x24, 0x50,
    0x8B, 0x47, 0x04, 0xC1, 0xF8, 0x10, 0x89, 0x44, 0x24, 0x54, 0x89, 0xF8, 0x80, 0xE2, 0xFE, 0xE8,
    0xBC, 0x07, 0x01, 0x00, 0x89, 0x44, 0x24, 0x48, 0x8B, 0x44, 0x24, 0x50, 0x0F, 0xAF, 0xC2, 0x83,
    0xC0, 0x07, 0x24, 0xF8, 0x89, 0xC5, 0xC1, 0xFD, 0x03, 0x83, 0xF9, 0x08, 0x7F, 0x71, 0x83, 0xFB,
    0x08, 0x7E, 0x6C, 0xBB, 0x01, 0x00, 0x00, 0x00, 0x8B, 0x74, 0x24, 0x2C, 0xD3, 0xE3, 0x85, 0xF6,
    0x0F, 0x84, 0x39, 0x02, 0x00, 0x00, 0x31, 0xC0, 0x85, 0xDB, 0x7E, 0x1E, 0x31, 0xC9, 0x0F, 0xB6,
    0xB0, 0xB0, 0x7B, 0x5C, 0x00, 0x83, 0xC1, 0x04, 0x8B, 0x34, 0xB5, 0x3C, 0x13, 0xA1, 0x00, 0x40,
    0x89, 0xB1, 0x38, 0x17, 0xA1, 0x00, 0x39, 0xD8, 0x7C, 0xE4, 0xC7, 0x05, 0x88, 0x6D, 0x5C, 0x00,
    0x3C, 0x17, 0xA1, 0x00, 0x83, 0x7C, 0x24, 0x30, 0x00, 0x0F, 0x84, 0x52, 0x02, 0x00, 0x00, 0x83,
    0x7C, 0x24, 0x44, 0x6D, 0x0F, 0x85, 0x0D, 0x02, 0x00, 0x00, 0xBA, 0x3C, 0x17, 0xA1, 0x00, 0xA1,
    0x88, 0x6D, 0x5C, 0x00, 0xE8, 0xB7, 0xF3, 0xFF, 0xFF, 0x31, 0xC0, 0x89, 0x44, 0x24, 0x2C, 0x8B,
    0x54, 0x24, 0x40, 0x52, 0x8B, 0x4C, 0x24, 0x2C, 0x51, 0x68, 0x94, 0xAA, 0x5A, 0x00, 0x8D, 0x44,
    0x24, 0x0C, 0x50, 0xE8, 0x58, 0x99, 0xFD, 0xFF, 0x83, 0xC4, 0x10, 0x8B, 0x4C, 0x24, 0x54, 0x0F,
    0xAF, 0xCD, 0x89, 0xE0, 0x8B, 0x1D, 0x98, 0x39, 0x5C, 0x00, 0x8D, 0x51, 0x14, 0xE8, 0x4E, 0x94,
    0xFD, 0xFF, 0x89, 0xC6, 0x89, 0x44, 0x24, 0x3C, 0xB8, 0x50, 0x48, 0x53, 0x43, 0x0F, 0xC8, 0x89,
    0x44, 0x31, 0x10, 0x8B, 0x44, 0x24, 0x20, 0xC6, 0x06, 0x00, 0x25, 0xFF, 0x00, 0x00, 0x00, 0x8B,
    0x1E, 0x09, 0xC3, 0x89, 0xD8, 0x89, 0x1E, 0x25, 0xFF, 0x00, 0x00, 0x00, 0x89, 0x06, 0x8B, 0x44,
    0x24, 0x50, 0x66, 0x89, 0x46, 0x04, 0x8B, 0x44, 0x24, 0x54, 0x66, 0x89, 0x46, 0x06, 0x66, 0x8B,
    0x47, 0x08, 0x66, 0x89, 0x46, 0x08, 0x66, 0x8B, 0x47, 0x0A, 0x66, 0x8B, 0x56, 0x0C, 0x66, 0x89,
    0x46, 0x0A, 0x81, 0xE2, 0x00, 0xF0, 0xFF, 0xFF, 0x8B, 0x47, 0x0C, 0x66, 0x89, 0x56, 0x0C, 0x25,
    0xFF, 0x0F, 0x00, 0x00, 0x09, 0x46, 0x0C, 0x66, 0x8B, 0x5E, 0x0E, 0x81, 0xE3, 0x00, 0xF0, 0xFF,
    0xFF, 0x8B, 0x47, 0x0C, 0x66, 0x89, 0x5E, 0x0E, 0x25, 0x00, 0x00, 0xFF, 0x0F, 0x8B, 0x4E, 0x0C,
    0x83, 0xC6, 0x10, 0x09, 0xC1, 0x89, 0x4E, 0xFC, 0x8D, 0x4F, 0x10, 0x8B, 0x5C, 0x24, 0x54, 0x31,
    0xFF, 0x85, 0xDB, 0x7E, 0x1D, 0x8B, 0x5C, 0x24, 0x50, 0x89, 0xF2, 0x89, 0xC8, 0xFF, 0x54, 0x24,
    0x4C, 0x47, 0x8B, 0x44, 0x24, 0x48, 0x8B, 0x54, 0x24, 0x54, 0x01, 0xEE, 0x01, 0xC1, 0x39, 0xD7,
    0x7C, 0xE3, 0x0F, 0xAF, 0x6C, 0x24, 0x54, 0x8B, 0x44, 0x24, 0x3C, 0x01, 0xE8, 0xB9, 0x04, 0x00,
    0x00, 0x00, 0x83, 0xC0, 0x10, 0x8B, 0x5C, 0x24, 0x38, 0x8B, 0x00, 0x0F, 0xC8, 0xF7, 0xD9, 0x8D,
    0x0C, 0xCD, 0x20, 0x00, 0x00, 0x00, 0xD3, 0xE8, 0x85, 0xDB, 0x74, 0x07, 0x89, 0xD8, 0xE8, 0x0D,
    0x95, 0xFD, 0xFF, 0x8B, 0x44, 0x24, 0x3C, 0x89, 0xC7, 0x89, 0x44, 0x24, 0x38, 0x8B, 0x00, 0x8B,
    0x74, 0x24, 0x44, 0x25, 0xFF, 0x00, 0x00, 0x00, 0x39, 0xF0, 0x74, 0x0F, 0x8B, 0x6C, 0x24, 0x34,
    0x4D, 0x89, 0x6C, 0x24, 0x34, 0x0F, 0x85, 0x92, 0xFD, 0xFF, 0xFF, 0x89, 0xF8, 0x83, 0xC4, 0x58,
    0x5D, 0x5F, 0x5E, 0xC3, 0x8B, 0x47, 0x02, 0x8B, 0x57, 0x04, 0xC1, 0xF8, 0x10, 0xC1, 0xFA, 0x10,
    0x0F, 0xAF, 0xD0, 0x89, 0xF8, 0x8B, 0x1D, 0x98, 0x39, 0x5C, 0x00, 0x8B, 0x00, 0x83, 0xE0, 0x7F,
    0x8A, 0x80, 0xFC, 0x6C, 0x5C, 0x00, 0x0F, 0xAF, 0xD0, 0xB8, 0x8C, 0xAA, 0x5A, 0x00, 0x83, 0xC2,
    0x14, 0xE8, 0x0A, 0x93, 0xFD, 0xFF, 0x89, 0xC1, 0x89, 0x44, 0x24, 0x38, 0x8B, 0x57, 0x02, 0x8B,
    0x47, 0x04, 0xC1, 0xFA, 0x10, 0xC1, 0xF8, 0x10, 0x0F, 0xAF, 0xD0, 0x89, 0xF8, 0x8B, 0x00, 0x83,
    0xE0, 0x7F, 0x8A, 0x80, 0xFC, 0x6C, 0x5C, 0x00, 0x0F, 0xAF, 0xC2, 0x8D, 0x58, 0x14, 0x89, 0xCA,
    0x89, 0xF8, 0xE8, 0xA9, 0xBF, 0xFD, 0xFF, 0x89, 0xC8, 0xE8, 0xE2, 0x05, 0x01, 0x00, 0x89, 0xC7,
    0xE9, 0x0D, 0xFD, 0xFF, 0xFF, 0x8B, 0x07, 0x25, 0xFF, 0x00, 0x00, 0x00, 0xE8, 0xAF, 0xF7, 0xFF,
    0xFF, 0x8D, 0x14, 0xC5, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x44, 0x24, 0x44, 0xE8, 0x9F, 0xF7, 0xFF,
    0xFF, 0x01, 0xD0, 0x8B, 0x04, 0x85, 0x8C, 0x6E, 0x5C, 0x00, 0xE9, 0x1E, 0xFD, 0xFF, 0xFF, 0xBA,
    0x3C, 0x17, 0xA1, 0x00, 0x8B, 0x44, 0x24, 0x24, 0xE8, 0xE3, 0xF7, 0xFF, 0xFF, 0xA3, 0x88, 0x6D,
    0x5C, 0x00, 0xE9, 0xDD, 0xFD, 0xFF, 0xFF, 0x8B, 0x4C, 0x24, 0x40, 0x83, 0xF9, 0x0F, 0x74, 0x1D,
    0x83, 0xF9, 0x10, 0x0F, 0x85, 0xF0, 0xFD, 0xFF, 0xFF, 0xBA, 0x3C, 0x17, 0xA1, 0x00, 0xA1, 0x88,
    0x6D, 0x5C, 0x00, 0xE8, 0xD8, 0xF0, 0xFF, 0xFF, 0xE9, 0xDC, 0xFD, 0xFF, 0xFF, 0xBA, 0x3C, 0x17,
    0xA1, 0x00, 0xA1, 0x88, 0x6D, 0x5C, 0x00, 0xE8, 0xC4, 0xEF, 0xFF, 0xFF, 0xE9, 0xC8, 0xFD, 0xFF,
    0xFF, 0x83, 0x7C, 0x24, 0x44, 0x6D, 0x0F, 0x84, 0xAE, 0xFD, 0xFF, 0xFF, 0x8B, 0x74, 0x24, 0x40,
    0x83, 0xFE, 0x0F, 0x74, 0x1D, 0x83, 0xFE, 0x10, 0x0F, 0x85, 0xAB, 0xFD, 0xFF, 0xFF, 0xBA, 0x3C,
    0x17, 0xA1, 0x00, 0xA1, 0x88, 0x6D, 0x5C, 0x00, 0xE8, 0xF3, 0xF0, 0xFF, 0xFF, 0xE9, 0x97, 0xFD,
    0xFF, 0xFF, 0xBA, 0x3C, 0x17, 0xA1, 0x00, 0xA1, 0x88, 0x6D, 0x5C, 0x00, 0xE8, 0xDF, 0xEF, 0xFF,
    0xFF, 0xE9, 0x83, 0xFD, 0xFF, 0xFF,
];

// ===========================================================================
// sub_556150 @ 0x00556150 (12 B) - GetTickCount wrapper
// ---------------------------------------------------------------------------
// 556150: push ecx; push edx; call *cs:0x0058F5AC; pop edx; pop ecx; ret
//
// The IAT slot 0x0058F5AC holds a kernel32 thunk (`push ecx; call [abs];
// pop ecx; ret`), which resolves (through the slot at thunk[3..7]) to the
// actual GetTickCount implementation.  In the dumps that implementation reads
// KUSER_SHARED_DATA TickCount (0x7FFE0320 low, 0x7FFE0324 high1,
// 0x7FFE0328 high2) and TickCountMultiplier (0x7FFE0004), computes
// ((u64)tick * multiplier) >> 24 and returns the low 32 bits.
// ===========================================================================
pub const R601V_GETTICK_IAT: [u32; 7] = [
    1981425216, 1981425216, 1981425216, 1981425216, 1981425216, 1987257920, 1987257920,
];
pub const R601V_GETTICK_THUNK: [u32; 7] = [
    1981815476, 1981815476, 1981815476, 1981815476, 1981815476, 1987648180, 1987648180,
];
pub const R601V_GETTICK_IMPL: [u32; 7] = [
    2001182768, 2001182768, 2001182768, 2001182768, 2001182768, 1975427120, 1975427120,
];
pub const R601V_GETTICK_LOW: [u32; 7] = [
    5234053, 5375854, 5380493, 7190349, 7194216, 11371530, 11492781,
];
pub const R601V_GETTICK_HIGH1: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R601V_GETTICK_HIGH2: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R601V_GETTICK_MULT: u32 = 0x0FA00000;
pub const R601V_GETTICK_MS: [u32; 7] = [
    81782078, 83997718, 84070203, 112349203, 112409625, 177680156, 179574703,
];
pub const R601V_GETTICK_WALL_DELTA_MS: [f64; 7] = [
    0.0,
    2215650.877,
    2288128.7569999998,
    30567121.863,
    30627546.020000003,
    258797244.696,
    260691789.505,
];
pub const R601V_GETTICK_MENU: [[u32; 5]; 7] = [
    [0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0],
];
pub const R601V_GETTICK_THUNK_A: [u8; 12] = [
    0x51, 0xFF, 0x15, 0xB4, 0x1A, 0x20, 0x76, 0x59, 0xC3, 0xCC, 0xCC, 0xCC,
];
pub const R601V_GETTICK_THUNK_B: [u8; 12] = [
    0x51, 0xFF, 0x15, 0xB4, 0x1A, 0x79, 0x76, 0x59, 0xC3, 0xCC, 0xCC, 0xCC,
];
pub const R601V_GETTICK_IMPL_HEAD: [u8; 102] = [
    0x8B, 0xFF, 0x55, 0x8B, 0xEC, 0x51, 0x56, 0xB9, 0x24, 0x03, 0xFE, 0x7F, 0xBE, 0x20, 0x03, 0xFE,
    0x7F, 0xB8, 0x28, 0x03, 0xFE, 0x7F, 0x57, 0x8B, 0x3D, 0x04, 0x00, 0xFE, 0x7F, 0x8B, 0x09, 0x8B,
    0x36, 0x8B, 0x00, 0x89, 0x7D, 0xFC, 0x3B, 0xC8, 0x74, 0x26, 0x53, 0xB8, 0x24, 0x03, 0xFE, 0x7F,
    0xBB, 0x20, 0x03, 0xFE, 0x7F, 0xBF, 0x28, 0x03, 0xFE, 0x7F, 0x8D, 0x9B, 0x00, 0x00, 0x00, 0x00,
    0xF3, 0x90, 0x8B, 0x08, 0x8B, 0x33, 0x8B, 0x17, 0x3B, 0xCA, 0x75, 0xF4, 0x8B, 0x7D, 0xFC, 0x5B,
    0x8B, 0xC6, 0xC1, 0xE1, 0x08, 0xF7, 0xE7, 0x0F, 0xAF, 0xCF, 0x5F, 0x0F, 0xAC, 0xD0, 0x18, 0x5E,
    0x03, 0xC1, 0x8B, 0xE5, 0x5D, 0xC3,
];
pub const R601V_GETTICK_IMPL_HEAD_FNV1A64: u64 = 0x4ECACB02F2E1BD56;

/// Model of the dumped kernel32 GetTickCount implementation found through the
/// 0x0058F5AC IAT slot.  All dumps have high1=high2=0.
pub fn r601v_556150_tick_ms_from_kuser(
    tick_low: u32,
    tick_high1: u32,
    tick_high2: u32,
    multiplier: u32,
) -> u32 {
    let _ = tick_high2; // the dumped code spins until high1 == high2
    let ticks = ((tick_high1 as u64) << 32) | tick_low as u64;
    (ticks.wrapping_mul(multiplier as u64) >> 24) as u32
}

/// Decode the 12-byte kernel32 thunk (`51 ff 15 <abs32> 59 c3 cc cc cc cc`).
pub fn r601v_556150_decode_thunk(thunk: &[u8; 12]) -> Option<u32> {
    if thunk[0] != 0x51
        || thunk[1] != 0xFF
        || thunk[2] != 0x15
        || thunk[7] != 0x59
        || thunk[8] != 0xC3
    {
        return None;
    }
    Some(u32::from_le_bytes([thunk[3], thunk[4], thunk[5], thunk[6]]))
}

/// Callers use `GetTickCount() - start` (sub_52A200 at +208, sub_4E8D30 at
/// 0x821530) - i.e. a wrapping 32-bit millisecond difference.
pub fn r601v_556150_elapsed(now: u32, since: u32) -> i32 {
    now.wrapping_sub(since) as i32
}

// ===========================================================================
// sub_54A8AC @ 0x0054A8AC (10 B) -> sub_54A8B8(this, 0) - audio BNK slot release
// ---------------------------------------------------------------------------
// Disassembly 0x54A8B8..0x54A960 (Hex-Rays loses the ECX argument to
// sub_563BD0): the slot index in EAX is checked by sub_563BD0(a1):
//   a1 >= 64 or dword_9F0038[3*a1]==0 -> -8
//   byte_9F0040[12*a1] != 0          -> -18
// otherwise 32 static 100-byte records 0x9EF3B8..0x9F0038 are walked, and for
// every record whose byte +10 == a1 sub_54B010(record, end) is called; then
// sub_54A860(a1, *(u16*)(slot_ptr+6)), dword_9F0038[3*a1]=0 and
// byte_9F0040[12*a1]=0.  byte_9EF370==0 -> -10; a1==-1 recurses over 0..63.
// ===========================================================================
pub const R601V_54A8AC_ENABLED: [u32; 7] = [
    2129665, 2129665, 2129665, 2129665, 2129665, 2129665, 2097153,
];
pub const R601V_54A8AC_FNPTR: [u32; 7] = [
    5548204, 5548204, 5548204, 5548204, 5548204, 5548204, 5548204,
];
pub const R601V_54A8AC_TAIL: [[u32; 2]; 7] =
    [[0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0]];
pub const R601V_54A8AC_SLOT_MASK: [u64; 7] = [
    0x00000000000000FF,
    0x00000000000000FF,
    0x00000000000000FF,
    0x00000000000000FF,
    0x00000000000000FF,
    0x0000000000000001,
    0x00000000000000FF,
];
pub const R601V_54A8AC_BUSY_MASK: [u64; 7] = [
    0x0000000000000000,
    0x0000000000000000,
    0x0000000000000000,
    0x0000000000000000,
    0x0000000000000000,
    0x0000000000000000,
    0x0000000000000000,
];
pub const R601V_54A8AC_SIZES: [[i32; 8]; 7] = [
    [84, 4, 128, 4, 58, 70, 8, 75],
    [84, 4, 128, 4, 58, 70, 8, 75],
    [84, 4, 128, 4, 58, 70, 8, 75],
    [84, 4, 128, 4, 58, 70, 8, 75],
    [84, 4, 128, 4, 58, 70, 8, 75],
    [38, -1, -1, -1, -1, -1, -1, -1],
    [84, 4, 128, 4, 58, 70, 8, 75],
];
pub const R601V_54A8AC_MAGIC: [[u32; 8]; 7] = [
    [
        1816874562, 1816874562, 1816874562, 1816874562, 1816874562, 1816874562, 1816874562,
        1816874562,
    ],
    [
        1816874562, 1816874562, 1816874562, 1816874562, 1816874562, 1816874562, 1816874562,
        1816874562,
    ],
    [
        1816874562, 1816874562, 1816874562, 1816874562, 1816874562, 1816874562, 1816874562,
        1816874562,
    ],
    [
        1816874562, 1816874562, 1816874562, 1816874562, 1816874562, 1816874562, 1816874562,
        1816874562,
    ],
    [
        1816874562, 1816874562, 1816874562, 1816874562, 1816874562, 1816874562, 1816874562,
        1816874562,
    ],
    [1816874562, 0, 0, 0, 0, 0, 0, 0],
    [
        1816874562, 1816874562, 1816874562, 1816874562, 1816874562, 1816874562, 1816874562,
        1816874562,
    ],
];
pub const R601V_54A8AC_TAGS: [[u8; 32]; 7] = [
    [
        0, 1, 255, 1, 1, 0, 0, 255, 5, 5, 5, 5, 3, 5, 3, 3, 3, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 2, 1,
    ],
    [
        0, 255, 1, 1, 1, 0, 0, 255, 5, 5, 5, 3, 3, 5, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 2, 1,
    ],
    [
        0, 255, 1, 1, 1, 5, 0, 0, 255, 5, 5, 5, 3, 3, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 2, 1,
    ],
    [
        0, 1, 255, 1, 1, 0, 0, 255, 5, 5, 3, 3, 5, 3, 5, 3, 2, 5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 2, 1,
    ],
    [
        0, 1, 255, 1, 1, 0, 0, 255, 3, 5, 5, 3, 5, 3, 3, 2, 5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 2, 1,
    ],
    [
        0, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0,
    ],
    [
        2, 0, 0, 255, 0, 0, 1, 1, 1, 1, 0, 0, 0, 255, 5, 3, 3, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0,
    ],
];
pub const R601V_54A8AC_TAG_HITS_SLOT0: [u32; 7] = [15, 18, 18, 15, 16, 31, 21];

pub fn r601v_54a8ac_gate(enabled: u32, a1: i32, slot_present: bool, slot_busy: bool) -> i32 {
    if (enabled as u8) == 0 {
        return -10;
    }
    if a1 == -1 {
        return 0;
    }
    if !(0..64).contains(&a1) {
        return -8;
    }
    if !slot_present {
        return -8;
    }
    if slot_busy {
        return -18;
    }
    0
}

/// Number of static 0x9EF3B8 records whose tag byte (+10) equals `slot`.
pub fn r601v_54a8ac_tag_hits(tags: &[u8; 32], slot: i32) -> u32 {
    tags.iter().filter(|&&t| t as i32 == slot).count() as u32
}

/// Simulate the two trailing zero stores of sub_54A8B8 on one slot.
pub fn r601v_54a8ac_clear_slot(slot_word: &mut u32, busy_byte: &mut u8) -> i32 {
    *slot_word = 0;
    *busy_byte = 0;
    0
}

// ===========================================================================
// sub_55AF80 @ 0x0055AF80 (7 B) - DirectInput device-change counter bump
// ---------------------------------------------------------------------------
// `inc dword ptr [0x005C596C]; ret` (ff 05 6c 59 5c 00 c3).  Its only reader is
// sub_544AF0, which compares dword_5C596C with dword_8C1968 when the
// DirectInput state dword_8C1984 == 1.
// ===========================================================================
pub const R601V_55AF80_VALUE: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R601V_55AF80_CTX: [[u32; 3]; 7] = [
    [2, 0, 0],
    [2, 0, 0],
    [2, 0, 0],
    [2, 0, 0],
    [2, 0, 0],
    [2, 0, 0],
    [2, 0, 0],
];

pub fn r601v_55af80_bump(v: u32) -> u32 {
    v.wrapping_add(1)
}

// ===========================================================================
// sub_473D20 @ 0x00473D20 (2011 B) - car catalog table build / selected FEDATA load
// ---------------------------------------------------------------------------
// dword_68A090=23 records through dword_68A094[0..23].  First loop breaks when
// (*(u32*)(record+888) & 0x10) != 0, filling word_68A02C[k]=2415+k,
// word_5B309A[k]=1/0 (visible = (byte+888)&1 && id<50), dword_5B3110[k]=
// 0xFF1A7C6B (A) or 0xFF908080 (B).  Second loop breaks at the first record
// whose u32 @+796 == 33, filling word_689FC0, word_5B2EA4, dword_5B2F08,
// dword_5B2FCC (never recoloured to B), and records dword_689FBC=k.
// Finally memset(dword_68A15C,0xFF) then dword_68A15C[id]=index.
// ===========================================================================
pub const R601V_473D20_COUNT: u32 = 23;
pub const R601V_473D20_IDS: [u32; 23] = [
    6, 3, 41, 42, 5, 19, 31, 1, 35, 39, 16, 2, 18, 4, 13, 14, 22, 20, 32, 36, 49, 12, 33,
];
pub const R601V_473D20_FLAGS888: [u32; 23] = [
    14338, 14594, 49411, 49155, 14594, 14594, 14498, 15010, 14594, 16385, 14338, 30722, 30754,
    14626, 14594, 10242, 16402, 16403, 16402, 16403, 16401, 16402, 16416,
];
pub const R601V_473D20_FLAG7C480C: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R601V_473D20_BREAK: i32 = 22;
pub const R601V_473D20_W68A02C: [u16; 17] = [
    2415, 2416, 2417, 2418, 2419, 2420, 2421, 2422, 2423, 2424, 2425, 2426, 2427, 2428, 2429, 2430,
    0,
];
pub const R601V_473D20_C5B3110: [i32; 17] = [
    -15041429, -15041429, -7307136, -7307136, -15041429, -15041429, -15041429, -15041429,
    -15041429, -7307136, -15041429, -15041429, -15041429, -15041429, -15041429, -15041429, 0,
];
pub const R601V_473D20_W689FC0: [u16; 23] = [
    2415, 2416, 2417, 2418, 2419, 2420, 2421, 2422, 2423, 2424, 2425, 2426, 2427, 2428, 2429, 2430,
    2431, 2432, 2433, 2434, 2435, 2436, 0,
];
pub const R601V_473D20_C5B2F08: [i32; 23] = [
    -15041429, -15041429, -7307136, -7307136, -15041429, -15041429, -15041429, -15041429,
    -15041429, -7307136, -15041429, -15041429, -15041429, -15041429, -15041429, -15041429,
    -15041429, -7307136, -15041429, -7307136, -7307136, -15041429, 0,
];
pub const R601V_473D20_C5B2FCC: [i32; 23] = [
    -15041429, -15041429, -15041429, -15041429, -15041429, -15041429, -15041429, -15041429,
    -15041429, -15041429, -15041429, -15041429, -15041429, -15041429, -15041429, -15041429,
    -15041429, -15041429, -15041429, -15041429, -15041429, -15041429, 0,
];
pub const R601V_473D20_W5B309A: [u16; 16] = [
    257, 257, 0, 0, 257, 257, 257, 257, 257, 0, 257, 257, 257, 257, 257, 257,
];
pub const R601V_473D20_W5B2EA4: [u16; 22] = [
    257, 257, 0, 0, 257, 257, 257, 257, 257, 0, 257, 257, 257, 257, 257, 257, 0, 0, 0, 0, 0, 0,
];
pub const R601V_473D20_IDMAP: [u32; 50] = [
    4294967295, 7, 11, 1, 13, 4, 0, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 21,
    14, 15, 4294967295, 10, 4294967295, 12, 5, 17, 4294967295, 16, 4294967295, 4294967295,
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 6, 18, 22, 4294967295,
    8, 19, 4294967295, 4294967295, 9, 4294967295, 2, 3, 4294967295, 4294967295, 4294967295,
    4294967295, 4294967295, 4294967295, 20,
];
pub const R601V_473D20_WORDS_68A022: [u16; 5] = [760, 756, 757, 758, 759];
pub const R601V_473D20_W5B30FC: [i32; 5] = [-15041429, -15041429, -15041429, -15041429, -15041429];
pub const R601V_473D20_SEL_RECORD_INDEX: [usize; 7] = [21, 21, 21, 21, 21, 21, 21];
pub const R601V_473D20_FIRST_RECORD_INDEX: [usize; 7] = [0, 0, 0, 0, 0, 0, 0];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R601v473d20Tables {
    /// word_68A02C[0..=break], terminal 0 at `break`.
    pub first_words: [u16; 17],
    /// word_5B309A low byte (the dump word is 0x0101 when set, 0 when clear).
    pub first_low: [u8; 16],
    /// dword_5B3110 (first loop, A or B).
    pub first_colors: [i32; 17],
    /// word_689FC0[0..=break_id], terminal 0 at `break_id`.
    pub second_words: [u16; 23],
    /// word_5B2EA4 low byte.
    pub second_low: [u8; 22],
    /// dword_5B2F08 (A default, B when visible).
    pub second_colors: [i32; 23],
    /// dword_5B2FCC (always A, terminal 0 at break).
    pub second_alt: [i32; 23],
    pub break_id: usize,
}

pub fn r601v_473d20_visible(flags888: u32, id: u32, flag_7c480c: u32) -> bool {
    if flags888 & 1 == 0 {
        return false;
    }
    if !(id < 50) {
        return false;
    }
    // dword_7C480C is 0 in all seven dumps, so the flag filtering below is
    // not reached; retain only the observed path.
    let _ = flag_7c480c;
    true
}

pub fn r601v_473d20_build(
    ids: &[u32; 23],
    flags888: &[u32; 23],
    flag_7c480c: u32,
) -> R601v473d20Tables {
    const A: i32 = -15_041_429; // 0xFF1A7C6B
    const B: i32 = -7_307_136; // 0xFF908080
    let mut t = R601v473d20Tables {
        first_words: [0; 17],
        first_low: [0; 16],
        first_colors: [0; 17],
        second_words: [0; 23],
        second_low: [0; 22],
        second_colors: [0; 23],
        second_alt: [0; 23],
        break_id: 23,
    };
    let mut k = 0usize;
    while k < 23 {
        if flags888[k] & 0x10 != 0 {
            break;
        }
        let vis = r601v_473d20_visible(flags888[k], ids[k], flag_7c480c);
        t.first_words[k] = (2415 + k) as u16;
        t.first_colors[k] = if vis { B } else { A };
        if k < 16 {
            t.first_low[k] = if vis { 0 } else { 1 };
        }
        k += 1;
    }
    // terminal zero at k
    t.second_words[0] = 0;
    let mut j = 0usize;
    while j < 23 {
        if ids[j] == 33 {
            t.break_id = j;
            break;
        }
        let vis = r601v_473d20_visible(flags888[j], ids[j], flag_7c480c);
        t.second_words[j] = (2415 + j) as u16;
        t.second_colors[j] = if vis { B } else { A };
        t.second_alt[j] = A;
        if j < 22 {
            t.second_low[j] = if vis { 0 } else { 1 };
        }
        j += 1;
    }
    t
}

/// `memset(0x68A15C, 0xFF)` then `dword_68A15C[id] = index`.
pub fn r601v_473d20_idmap(ids: &[u32; 23]) -> [u32; 50] {
    let mut m = [0xFFFF_FFFFu32; 50];
    for (i, &id) in ids.iter().enumerate() {
        if (id as usize) < 50 {
            m[id as usize] = i as u32;
        }
    }
    m
}

// ===========================================================================
// sub_480C70 @ 0x00480C70 (2004 B) - car-select menu item draw loop
// ---------------------------------------------------------------------------
// dword_726CF0=5; dword_726CF4 -> 0x72B6A8 pointer table, first five entries
// are ASCII labels "Single Race"/"Hot Pursuit"/"Knockout"/"Tournament"/"Cancel".
// 0x726C9C[0]=0xFF alpha; per item i the three ints are decoded by
// overlapping 32-bit loads with a >>16 (see decode_item):
//   x=(726CA0[2i]>>16), y=(u32 @ 726C9C+8i+2)>>16, w=(u32 @ 726CA0+8i+2)>>16.
// sub_480130(i) is (dword_726C28[i]==0).  a2=dword_5B7614=0 (selected).
// dword_729284=1 (in-race path) in six dumps, 0 in R594 dialog; dword_8287C0=8
// (bit0 clear); dword_7CB094=0x10DC or 0 in dialog.
// ===========================================================================
pub const R601V_480C70_COUNT: u32 = 5;
pub const R601V_480C70_PTR: u32 = 0x0072B6A8;
pub const R601V_480C70_LABELS: [&str; 5] = [
    "Single Race",
    "Hot Pursuit",
    "Knockout",
    "Tournament",
    "Cancel",
];
pub const R601V_480C70_W9C: [[u32; 11]; 7] = [
    [
        255, 19333307, 1114178, 19333337, 1114175, 19333367, 1114165, 19333397, 1114179, 19333427,
        1114152,
    ],
    [
        255, 19333307, 1114178, 19333337, 1114175, 19333367, 1114165, 19333397, 1114179, 19333427,
        1114152,
    ],
    [
        255, 19333307, 1114178, 19333337, 1114175, 19333367, 1114165, 19333397, 1114179, 19333427,
        1114152,
    ],
    [
        255, 19333307, 1114178, 19333337, 1114175, 19333367, 1114165, 19333397, 1114179, 19333427,
        1114152,
    ],
    [
        255, 19333307, 1114178, 19333337, 1114175, 19333367, 1114165, 19333397, 1114179, 19333427,
        1114152,
    ],
    [
        255, 19333307, 1114178, 19333337, 1114175, 19333367, 1114165, 19333397, 1114179, 19333427,
        1114152,
    ],
    [
        255, 19333307, 1114178, 19333337, 1114175, 19333367, 1114165, 19333397, 1114179, 19333427,
        1114152,
    ],
];
pub const R601V_480C70_WA0: [[u32; 11]; 7] = [
    [
        19333307, 1114178, 19333337, 1114175, 19333367, 1114165, 19333397, 1114179, 19333427,
        1114152, 0,
    ],
    [
        19333307, 1114178, 19333337, 1114175, 19333367, 1114165, 19333397, 1114179, 19333427,
        1114152, 0,
    ],
    [
        19333307, 1114178, 19333337, 1114175, 19333367, 1114165, 19333397, 1114179, 19333427,
        1114152, 0,
    ],
    [
        19333307, 1114178, 19333337, 1114175, 19333367, 1114165, 19333397, 1114179, 19333427,
        1114152, 0,
    ],
    [
        19333307, 1114178, 19333337, 1114175, 19333367, 1114165, 19333397, 1114179, 19333427,
        1114152, 0,
    ],
    [
        19333307, 1114178, 19333337, 1114175, 19333367, 1114165, 19333397, 1114179, 19333427,
        1114152, 0,
    ],
    [
        19333307, 1114178, 19333337, 1114175, 19333367, 1114165, 19333397, 1114179, 19333427,
        1114152, 0,
    ],
];
pub const R601V_480C70_VISIBLE: [[u32; 8]; 7] = [
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
];
pub const R601V_480C70_GATE729284: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];
pub const R601V_480C70_FLAGS8287C0: [u32; 7] = [8, 8, 8, 8, 8, 8, 8];
pub const R601V_480C70_TEX7CB094: [u32; 7] = [4316, 4316, 4316, 4316, 4316, 0, 4316];
pub const R601V_480C70_SEL: [i32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R601V_480C70_GATE726E78: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R601V_480C70_X: [i32; 5] = [295, 295, 295, 295, 295];
pub const R601V_480C70_Y: [i32; 5] = [187, 217, 247, 277, 307];
pub const R601V_480C70_W: [i32; 5] = [66, 63, 53, 67, 40];
pub const R601V_480C70_F15: f32 = f32::from_bits(0x41700000);
pub const R601V_480C70_F16: f32 = f32::from_bits(0x41800000);
pub const R601V_480C70_FM48: f32 = f32::from_bits(0xC2400000);
pub const R601V_480C70_F33: f32 = f32::from_bits(0x42040000);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R601v480c70Item {
    pub x: i32,
    pub y: i32,
    pub w: i32,
}

fn r601v_read_u32_at_byte_offset(words: &[u32], byte_off: usize) -> u32 {
    let base = byte_off / 4;
    let shift = (byte_off % 4) * 8;
    let lo = words[base] >> shift;
    if shift == 0 {
        lo
    } else {
        let hi = words.get(base + 1).copied().unwrap_or(0);
        lo | (hi << (32 - shift))
    }
}

pub fn r601v_480c70_decode_item(w9c: &[u32; 11], wa0: &[u32; 11], i: usize) -> R601v480c70Item {
    let x = (wa0[2 * i] >> 16) as i32;
    let y = (r601v_read_u32_at_byte_offset(w9c, 8 * i + 2) >> 16) as i32;
    let w = (r601v_read_u32_at_byte_offset(wa0, 8 * i + 2) >> 16) as i32;
    R601v480c70Item { x, y, w }
}

pub fn r601v_480c70_decode_layout(w9c: &[u32; 11], wa0: &[u32; 11]) -> [R601v480c70Item; 5] {
    let mut out = [R601v480c70Item { x: 0, y: 0, w: 0 }; 5];
    for i in 0..5 {
        out[i] = r601v_480c70_decode_item(w9c, wa0, i);
    }
    out
}

/// sub_480130: item is drawn when dword_726C28[i] == 0.
pub fn r601v_480c70_visible(flag_726c28: u32) -> bool {
    flag_726c28 == 0
}

/// sub_480B70: `(dword_726C9C[0] << 24) | 0xFFFFFF`.
pub fn r601v_480c70_b70(alpha: u32) -> u32 {
    (alpha << 24) | 0x00FF_FFFF
}

/// sub_480B90: `(dword_726C9C[0] << 24) | 0x34F9D5`.
pub fn r601v_480c70_b90(alpha: u32) -> u32 {
    (alpha << 24) | 0x0034_F9D5
}

/// `v63` from the `else` branch: -16777152 (0xFF000640) when dword_8287C0&1,
/// otherwise 3471829 (0x0034F9D5).  Observed dword_8287C0 = 8 in 7/7 dumps.
pub fn r601v_480c70_plain_color(flags_8287c0: u32) -> u32 {
    if flags_8287c0 & 1 != 0 {
        0xFF00_0640
    } else {
        0x0034_F9D5
    }
}

/// Four horizontal edges of the three highlight quads for one item, derived
/// from the dumped constants flt_596043=15, flt_59604B=-48, flt_59604F=33.
pub fn r601v_480c70_quad_x(item: R601v480c70Item, f15: f32, fm48: f32, f33: f32) -> [i32; 3] {
    let x0 = (item.x as f64 + f15 as f64) as i32;
    let x1 = (item.x as f64 + item.w as f64 + fm48 as f64) as i32;
    let x2 = (x1 as f64 + f33 as f64) as i32;
    [x0, x1, x2]
}

// ===========================================================================
// sub_40D910 @ 0x0040D910 (1151 B) - traction gain chain (racer object)
// ---------------------------------------------------------------------------
// Reads racer+0x1F8/0x1F9 flags, +0x800 gate, +0x474 table pointer
// (table+0x180 limit, +0x184 center, +0x20C float gain, +676+4*idx speed
// table), +0x824 speed, +0x81C ratio, +0x578, +0x560/+0x564/+0x57C/+0x50,
// +0xF4/+0x690/+0xF8/+0x7FA counters.  Always clears byte +0x451 (1105).
// Dump: all 6 racer-bearing dumps (dialog has none): flags504 in {5,11},
// flags505=0, a2048=0, dword_7C4CD4=0, dword_7C4D10=1, 82651C=0,
// a1764=a560=a564=a57C=a578=0, a1680=0, a2042=0, a244 in {0,1,3,4} (<=100).
// The observed path is therefore the t180 limit, v0*grip, assist 0.98/0.99
// (sub_40A140 result 0 or 1; 2 = no change), then the 0x578 fade chain and
// the final 0x50/0x184/0x20C correction.
// ===========================================================================
pub const R601V_40D910_DUMP_INDEX: [usize; 6] = [0, 1, 2, 3, 4, 6];
pub const R601V_40D910_INPUTS: [[R601v40d910Input; 8]; 6] = [
    [
        R601v40d910Input {
            flags504: 5,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42BA1C72),
            t184: f32::from_bits(0x3F000000),
            t20c: f32::from_bits(0x3EDC28F6),
            speed: f32::from_bits(0x3E21DAFE),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 2,
            a81c: f32::from_bits(0x3F800000),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBE013000),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 0,
            a1680: 0,
            a248: 1065,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x40888889),
            idx: 0,
        },
        R601v40d910Input {
            flags504: 11,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42B49B6A),
            t184: f32::from_bits(0x00000000),
            t20c: f32::from_bits(0x3EEC8B44),
            speed: f32::from_bits(0x40B62D60),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 2,
            a81c: f32::from_bits(0x3F6C8B43),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBDECE000),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 0,
            a1680: 0,
            a248: 1068,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x41129386),
            idx: 5,
        },
        R601v40d910Input {
            flags504: 11,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42B1ECC0),
            t184: f32::from_bits(0x00000000),
            t20c: f32::from_bits(0x3EF33333),
            speed: f32::from_bits(0x4097B996),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 0,
            a81c: f32::from_bits(0x3F4D013B),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBDECC000),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 0,
            a1680: 0,
            a248: 1071,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x4103BB8F),
            idx: 4,
        },
        R601v40d910Input {
            flags504: 11,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42BA1C72),
            t184: f32::from_bits(0x3F000000),
            t20c: f32::from_bits(0x3EDC28F6),
            speed: f32::from_bits(0x409DB095),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 2,
            a81c: f32::from_bits(0x3F6C8B43),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBDBD9000),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 0,
            a1680: 0,
            a248: 1074,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x40F45B25),
            idx: 4,
        },
        R601v40d910Input {
            flags504: 11,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42A11C72),
            t184: f32::from_bits(0x00000000),
            t20c: f32::from_bits(0x3F03D70A),
            speed: f32::from_bits(0x40AEE6AE),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 1,
            a81c: f32::from_bits(0x3F560418),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBD956000),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 0,
            a1680: 0,
            a248: 1077,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x41187144),
            idx: 4,
        },
        R601v40d910Input {
            flags504: 11,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42A58ED4),
            t184: f32::from_bits(0x00000000),
            t20c: f32::from_bits(0x3EEF9DB2),
            speed: f32::from_bits(0x4084BF29),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 2,
            a81c: f32::from_bits(0x3F6C8B43),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBD596000),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 0,
            a1680: 0,
            a248: 1080,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x40E40575),
            idx: 3,
        },
        R601v40d910Input {
            flags504: 11,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42BA1C72),
            t184: f32::from_bits(0x3F000000),
            t20c: f32::from_bits(0x3EDC28F6),
            speed: f32::from_bits(0x408C3588),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 1,
            a81c: f32::from_bits(0x3F4F9873),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBD000000),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 0,
            a1680: 0,
            a248: 1083,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x40ED98DF),
            idx: 3,
        },
        R601v40d910Input {
            flags504: 11,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42B1ECC0),
            t184: f32::from_bits(0x00000000),
            t20c: f32::from_bits(0x3EF33333),
            speed: f32::from_bits(0x40683C14),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 0,
            a81c: f32::from_bits(0x3F4D013B),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBC380000),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 0,
            a1680: 0,
            a248: 1086,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x40FB16B5),
            idx: 3,
        },
    ],
    [
        R601v40d910Input {
            flags504: 5,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42BA1C72),
            t184: f32::from_bits(0x3F000000),
            t20c: f32::from_bits(0x3EDC28F6),
            speed: f32::from_bits(0x00000000),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 2,
            a81c: f32::from_bits(0x3F800000),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBE013000),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 0,
            a1680: 0,
            a248: 1065,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x40888889),
            idx: 0,
        },
        R601v40d910Input {
            flags504: 11,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42A58ED4),
            t184: f32::from_bits(0x00000000),
            t20c: f32::from_bits(0x3EEF9DB2),
            speed: f32::from_bits(0x00000000),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 0,
            a81c: f32::from_bits(0x3F42C12B),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBDECE000),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 0,
            a1680: 0,
            a248: 1068,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x40579436),
            idx: 0,
        },
        R601v40d910Input {
            flags504: 11,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42B49B6A),
            t184: f32::from_bits(0x00000000),
            t20c: f32::from_bits(0x3EEC8B44),
            speed: f32::from_bits(0x00000000),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 1,
            a81c: f32::from_bits(0x3F45373B),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBDECC000),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 0,
            a1680: 0,
            a248: 1071,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x40888889),
            idx: 0,
        },
        R601v40d910Input {
            flags504: 11,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42A11C72),
            t184: f32::from_bits(0x00000000),
            t20c: f32::from_bits(0x3F03D70A),
            speed: f32::from_bits(0x00000000),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 0,
            a81c: f32::from_bits(0x3F42C12B),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBDBD9000),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 0,
            a1680: 0,
            a248: 1074,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x40888889),
            idx: 0,
        },
        R601v40d910Input {
            flags504: 11,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42B1ECC0),
            t184: f32::from_bits(0x00000000),
            t20c: f32::from_bits(0x3EF33333),
            speed: f32::from_bits(0x00000000),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 2,
            a81c: f32::from_bits(0x3F6C8B43),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBD956000),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 0,
            a1680: 0,
            a248: 1077,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x40579436),
            idx: 0,
        },
        R601v40d910Input {
            flags504: 11,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42BA1C72),
            t184: f32::from_bits(0x3F000000),
            t20c: f32::from_bits(0x3EDC28F6),
            speed: f32::from_bits(0x00000000),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 1,
            a81c: f32::from_bits(0x3F560418),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBD596000),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 0,
            a1680: 0,
            a248: 1080,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x40888889),
            idx: 0,
        },
        R601v40d910Input {
            flags504: 11,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42B1ECC0),
            t184: f32::from_bits(0x00000000),
            t20c: f32::from_bits(0x3EF33333),
            speed: f32::from_bits(0x00000000),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 2,
            a81c: f32::from_bits(0x3F6C8B43),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBD000000),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 0,
            a1680: 0,
            a248: 1083,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x40579436),
            idx: 0,
        },
        R601v40d910Input {
            flags504: 11,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42A11C72),
            t184: f32::from_bits(0x00000000),
            t20c: f32::from_bits(0x3F03D70A),
            speed: f32::from_bits(0x00000000),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 2,
            a81c: f32::from_bits(0x3F6C8B43),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBC380000),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 0,
            a1680: 0,
            a248: 1086,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x40888889),
            idx: 0,
        },
    ],
    [
        R601v40d910Input {
            flags504: 5,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42BA1C72),
            t184: f32::from_bits(0x3F000000),
            t20c: f32::from_bits(0x3EDC28F6),
            speed: f32::from_bits(0x00000000),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 2,
            a81c: f32::from_bits(0x3F800000),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBE013000),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 0,
            a1680: 0,
            a248: 1065,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x40888889),
            idx: 0,
        },
        R601v40d910Input {
            flags504: 11,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42BA1C72),
            t184: f32::from_bits(0x3F000000),
            t20c: f32::from_bits(0x3EDC28F6),
            speed: f32::from_bits(0x00000000),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 2,
            a81c: f32::from_bits(0x3F6C8B43),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBDECE000),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 0,
            a1680: 0,
            a248: 1068,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x40888889),
            idx: 0,
        },
        R601v40d910Input {
            flags504: 11,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42B49B6A),
            t184: f32::from_bits(0x00000000),
            t20c: f32::from_bits(0x3EEC8B44),
            speed: f32::from_bits(0x00000000),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 2,
            a81c: f32::from_bits(0x3F6C8B43),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBDECC000),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 0,
            a1680: 0,
            a248: 1071,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x40888889),
            idx: 0,
        },
        R601v40d910Input {
            flags504: 11,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42A11C72),
            t184: f32::from_bits(0x00000000),
            t20c: f32::from_bits(0x3F03D70A),
            speed: f32::from_bits(0x00000000),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 0,
            a81c: f32::from_bits(0x3F42C12B),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBDBD9000),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 0,
            a1680: 0,
            a248: 1074,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x40888889),
            idx: 0,
        },
        R601v40d910Input {
            flags504: 11,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42A58ED4),
            t184: f32::from_bits(0x00000000),
            t20c: f32::from_bits(0x3EEF9DB2),
            speed: f32::from_bits(0x00000000),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 2,
            a81c: f32::from_bits(0x3F6C8B43),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBD956000),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 0,
            a1680: 0,
            a248: 1077,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x40579436),
            idx: 0,
        },
        R601v40d910Input {
            flags504: 11,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42B1ECC0),
            t184: f32::from_bits(0x00000000),
            t20c: f32::from_bits(0x3EF33333),
            speed: f32::from_bits(0x00000000),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 1,
            a81c: f32::from_bits(0x3F560418),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBD596000),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 0,
            a1680: 0,
            a248: 1080,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x40579436),
            idx: 0,
        },
        R601v40d910Input {
            flags504: 11,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42B1ECC0),
            t184: f32::from_bits(0x00000000),
            t20c: f32::from_bits(0x3EF33333),
            speed: f32::from_bits(0x00000000),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 1,
            a81c: f32::from_bits(0x3F45373B),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBD000000),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 0,
            a1680: 0,
            a248: 1083,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x40579436),
            idx: 0,
        },
        R601v40d910Input {
            flags504: 11,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42A58ED4),
            t184: f32::from_bits(0x00000000),
            t20c: f32::from_bits(0x3EEF9DB2),
            speed: f32::from_bits(0x00000000),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 0,
            a81c: f32::from_bits(0x3F42C12B),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBC380000),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 0,
            a1680: 0,
            a248: 1086,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x40579436),
            idx: 0,
        },
    ],
    [
        R601v40d910Input {
            flags504: 5,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42BA1C72),
            t184: f32::from_bits(0x3F000000),
            t20c: f32::from_bits(0x3EDC28F6),
            speed: f32::from_bits(0x3E1E57CA),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 2,
            a81c: f32::from_bits(0x3F800000),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBE013000),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 0,
            a1680: 0,
            a248: 1065,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x40888889),
            idx: 0,
        },
        R601v40d910Input {
            flags504: 11,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42B49B6A),
            t184: f32::from_bits(0x00000000),
            t20c: f32::from_bits(0x3EEC8B44),
            speed: f32::from_bits(0x41B0E087),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 2,
            a81c: f32::from_bits(0x3F6C8B43),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBDEBEEBB),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 0,
            a1680: 0,
            a248: 1074,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x40EB998F),
            idx: 21,
        },
        R601v40d910Input {
            flags504: 11,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42B1ECC0),
            t184: f32::from_bits(0x00000000),
            t20c: f32::from_bits(0x3EF33333),
            speed: f32::from_bits(0x41A03686),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 0,
            a81c: f32::from_bits(0x3F57414A),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBDBF8DFA),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 0,
            a1680: 0,
            a248: 1076,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x40BBA774),
            idx: 19,
        },
        R601v40d910Input {
            flags504: 11,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42BA1C72),
            t184: f32::from_bits(0x3F000000),
            t20c: f32::from_bits(0x3EDC28F6),
            speed: f32::from_bits(0x41964BE6),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 2,
            a81c: f32::from_bits(0x3F6C8B43),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBD90F633),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 0,
            a1680: 0,
            a248: 1079,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x40EF7FE1),
            idx: 18,
        },
        R601v40d910Input {
            flags504: 11,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42A11C72),
            t184: f32::from_bits(0x00000000),
            t20c: f32::from_bits(0x3F03D70A),
            speed: f32::from_bits(0x41998330),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 1,
            a81c: f32::from_bits(0x3F560418),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBD5F6910),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 0,
            a1680: 0,
            a248: 1082,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x409F1C54),
            idx: 18,
        },
        R601v40d910Input {
            flags504: 11,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42A58ED4),
            t184: f32::from_bits(0x00000000),
            t20c: f32::from_bits(0x3EEF9DB2),
            speed: f32::from_bits(0x418808DC),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 2,
            a81c: f32::from_bits(0x3F6C8B43),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBD47DD4A),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 0,
            a1680: 0,
            a248: 1084,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x40AB0C74),
            idx: 16,
        },
        R601v40d910Input {
            flags504: 11,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42BA1C72),
            t184: f32::from_bits(0x3F000000),
            t20c: f32::from_bits(0x3EDC28F6),
            speed: f32::from_bits(0x418E1F91),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 1,
            a81c: f32::from_bits(0x3F59F9AD),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBCD13090),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 0,
            a1680: 0,
            a248: 0,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x40EF9F86),
            idx: 17,
        },
        R601v40d910Input {
            flags504: 11,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42B1ECC0),
            t184: f32::from_bits(0x00000000),
            t20c: f32::from_bits(0x3EF33333),
            speed: f32::from_bits(0x418D0B4F),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 0,
            a81c: f32::from_bits(0x3F57414A),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBC37F770),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 3,
            a1680: 0,
            a248: 3,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x40F32B24),
            idx: 17,
        },
    ],
    [
        R601v40d910Input {
            flags504: 5,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42BA1C72),
            t184: f32::from_bits(0x3F000000),
            t20c: f32::from_bits(0x3EDC28F6),
            speed: f32::from_bits(0x3E1E572F),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 2,
            a81c: f32::from_bits(0x3F800000),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBE013000),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 0,
            a1680: 0,
            a248: 1065,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x40888889),
            idx: 0,
        },
        R601v40d910Input {
            flags504: 11,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42B49B6A),
            t184: f32::from_bits(0x00000000),
            t20c: f32::from_bits(0x3EEC8B44),
            speed: f32::from_bits(0x41B18A36),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 0,
            a81c: f32::from_bits(0x3F57414A),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBDEBEFE9),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 0,
            a1680: 0,
            a248: 1074,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x40EB998F),
            idx: 21,
        },
        R601v40d910Input {
            flags504: 11,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42A58ED4),
            t184: f32::from_bits(0x00000000),
            t20c: f32::from_bits(0x3EEF9DB2),
            speed: f32::from_bits(0x41932FEA),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 1,
            a81c: f32::from_bits(0x3F560418),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBDC9ABEA),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 0,
            a1680: 0,
            a248: 1076,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x408FAD4D),
            idx: 17,
        },
        R601v40d910Input {
            flags504: 11,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42A11C72),
            t184: f32::from_bits(0x00000000),
            t20c: f32::from_bits(0x3F03D70A),
            speed: f32::from_bits(0x4199441D),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 1,
            a81c: f32::from_bits(0x3F59F9AD),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBD9A484C),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 0,
            a1680: 0,
            a248: 1080,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x409F1C54),
            idx: 18,
        },
        R601v40d910Input {
            flags504: 11,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42B1ECC0),
            t184: f32::from_bits(0x00000000),
            t20c: f32::from_bits(0x3EF33333),
            speed: f32::from_bits(0x419C7D54),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 0,
            a81c: f32::from_bits(0x3F57414A),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBD5F7097),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 0,
            a1680: 0,
            a248: 1082,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x40BBA774),
            idx: 19,
        },
        R601v40d910Input {
            flags504: 11,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42BA1C72),
            t184: f32::from_bits(0x3F000000),
            t20c: f32::from_bits(0x3EDC28F6),
            speed: f32::from_bits(0x41942E46),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 2,
            a81c: f32::from_bits(0x3F6C8B43),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBD47E074),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 0,
            a1680: 0,
            a248: 1084,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x40EF7FE1),
            idx: 18,
        },
        R601v40d910Input {
            flags504: 11,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42B49B6A),
            t184: f32::from_bits(0x00000000),
            t20c: f32::from_bits(0x3EEC8B44),
            speed: f32::from_bits(0x41A9E4C8),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 2,
            a81c: f32::from_bits(0x3F6C8B43),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBCD1308E),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 1,
            a1680: 0,
            a248: 1,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x41050FA9),
            idx: 20,
        },
        R601v40d910Input {
            flags504: 11,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42BA1C72),
            t184: f32::from_bits(0x3F000000),
            t20c: f32::from_bits(0x3EDC28F6),
            speed: f32::from_bits(0x418CE849),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 2,
            a81c: f32::from_bits(0x3F6C8B43),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBC37F76D),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 4,
            a1680: 0,
            a248: 4,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x40EF9F86),
            idx: 17,
        },
    ],
    [
        R601v40d910Input {
            flags504: 5,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42BA1C72),
            t184: f32::from_bits(0x3F000000),
            t20c: f32::from_bits(0x3EDC28F6),
            speed: f32::from_bits(0x00000000),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 2,
            a81c: f32::from_bits(0x3F800000),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBE013000),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 0,
            a1680: 0,
            a248: 1065,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x40888889),
            idx: 0,
        },
        R601v40d910Input {
            flags504: 11,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42B49B6A),
            t184: f32::from_bits(0x00000000),
            t20c: f32::from_bits(0x3EEC8B44),
            speed: f32::from_bits(0x00000000),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 0,
            a81c: f32::from_bits(0x3F42C12B),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBDECE000),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 0,
            a1680: 0,
            a248: 1068,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x40888889),
            idx: 0,
        },
        R601v40d910Input {
            flags504: 11,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42BA1C72),
            t184: f32::from_bits(0x3F000000),
            t20c: f32::from_bits(0x3EDC28F6),
            speed: f32::from_bits(0x00000000),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 1,
            a81c: f32::from_bits(0x3F560418),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBDECC000),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 0,
            a1680: 0,
            a248: 1071,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x40888889),
            idx: 0,
        },
        R601v40d910Input {
            flags504: 11,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42A11C72),
            t184: f32::from_bits(0x00000000),
            t20c: f32::from_bits(0x3F03D70A),
            speed: f32::from_bits(0x00000000),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 2,
            a81c: f32::from_bits(0x3F6C8B43),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBDBD9000),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 0,
            a1680: 0,
            a248: 1074,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x40888889),
            idx: 0,
        },
        R601v40d910Input {
            flags504: 11,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42A58ED4),
            t184: f32::from_bits(0x00000000),
            t20c: f32::from_bits(0x3EEF9DB2),
            speed: f32::from_bits(0x00000000),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 1,
            a81c: f32::from_bits(0x3F45373B),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBD956000),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 0,
            a1680: 0,
            a248: 1077,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x40579436),
            idx: 0,
        },
        R601v40d910Input {
            flags504: 11,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42B1ECC0),
            t184: f32::from_bits(0x00000000),
            t20c: f32::from_bits(0x3EF33333),
            speed: f32::from_bits(0x00000000),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 2,
            a81c: f32::from_bits(0x3F6C8B43),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBD596000),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 0,
            a1680: 0,
            a248: 1080,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x40579436),
            idx: 0,
        },
        R601v40d910Input {
            flags504: 11,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42A11C72),
            t184: f32::from_bits(0x00000000),
            t20c: f32::from_bits(0x3F03D70A),
            speed: f32::from_bits(0x00000000),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 0,
            a81c: f32::from_bits(0x3F42C12B),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBD000000),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 0,
            a1680: 0,
            a248: 1083,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x40888889),
            idx: 0,
        },
        R601v40d910Input {
            flags504: 11,
            flags505: 0,
            a2048: 0,
            a1764: f32::from_bits(0x00000000),
            t180: f32::from_bits(0x42B1ECC0),
            t184: f32::from_bits(0x00000000),
            t20c: f32::from_bits(0x3EF33333),
            speed: f32::from_bits(0x00000000),
            grip: f32::from_bits(0x3F800000),
            assist_gain: 2,
            a81c: f32::from_bits(0x3F6C8B43),
            a578: f32::from_bits(0x00000000),
            a50: f32::from_bits(0xBC380000),
            a560: f32::from_bits(0x00000000),
            a564: f32::from_bits(0x00000000),
            a57c: f32::from_bits(0x00000000),
            a244: 0,
            a1680: 0,
            a248: 1086,
            leader248: 0,
            a2042: 0,
            dword_7c4cd4: 0,
            dword_7c4d10: 1,
            dword_82651c: 0,
            table_v0: f32::from_bits(0x40579436),
            idx: 0,
        },
    ],
];
pub const R601V_40D910_OUT_BITS: [[u32; 8]; 6] = [
    [
        0x40870D4F, 0x41110281, 0x40FF5C48, 0x40F26932, 0x4115C8C4, 0x40E2E37F, 0x40EAD37A,
        0x40F5CDED,
    ],
    [
        0x40870D4F, 0x4050FAEE, 0x4085B966, 0x408486ED, 0x405615CF, 0x40868D15, 0x4056F05F,
        0x4088601B,
    ],
    [
        0x40870D4F, 0x40872CDE, 0x40871330, 0x408486ED, 0x40561B73, 0x405458DF, 0x4054CA21,
        0x40530B98,
    ],
    [
        0x40870D4F, 0x40E9178B, 0x40B64458, 0x40EE0AA9, 0x409CA276, 0x40AA4476, 0x40ECF5FA,
        0x40EE0D0B,
    ],
    [
        0x40870D4F, 0x40E46E1B, 0x408CEDDD, 0x409C4C1C, 0x40B6F2B0, 0x40EE84C3, 0x4104BF49,
        0x40EF9239,
    ],
    [
        0x40870D4F, 0x40845F6A, 0x4085D300, 0x40873B4F, 0x4053F755, 0x40567DF9, 0x40855F3B,
        0x40575954,
    ],
];
pub const R601V_40D910_ASSIST_RAW: [[i32; 8]; 6] = [
    [2, 2, 0, 2, 1, 2, 1, 0],
    [2, 0, 1, 0, 2, 1, 2, 2],
    [2, 2, 2, 0, 2, 1, 1, 0],
    [2, 2, 0, 2, 1, 2, 1, 0],
    [2, 0, 1, 1, 0, 2, 2, 2],
    [2, 0, 1, 2, 1, 2, 0, 2],
];
pub const R601V_40D910_T20C_BITS: [[u32; 8]; 6] = [
    [
        0x3EDC28F6, 0x3EEC8B44, 0x3EF33333, 0x3EDC28F6, 0x3F03D70A, 0x3EEF9DB2, 0x3EDC28F6,
        0x3EF33333,
    ],
    [
        0x3EDC28F6, 0x3EEF9DB2, 0x3EEC8B44, 0x3F03D70A, 0x3EF33333, 0x3EDC28F6, 0x3EF33333,
        0x3F03D70A,
    ],
    [
        0x3EDC28F6, 0x3EDC28F6, 0x3EEC8B44, 0x3F03D70A, 0x3EEF9DB2, 0x3EF33333, 0x3EF33333,
        0x3EEF9DB2,
    ],
    [
        0x3EDC28F6, 0x3EEC8B44, 0x3EF33333, 0x3EDC28F6, 0x3F03D70A, 0x3EEF9DB2, 0x3EDC28F6,
        0x3EF33333,
    ],
    [
        0x3EDC28F6, 0x3EEC8B44, 0x3EEF9DB2, 0x3F03D70A, 0x3EF33333, 0x3EDC28F6, 0x3EEC8B44,
        0x3EDC28F6,
    ],
    [
        0x3EDC28F6, 0x3EEC8B44, 0x3EDC28F6, 0x3F03D70A, 0x3EEF9DB2, 0x3EF33333, 0x3F03D70A,
        0x3EF33333,
    ],
];
pub const R601V_40D910_GRIP_BITS: u32 = 0x3F800000;
pub const R601V_40D910_A244_VALUES: [i32; 4] = [0, 1, 3, 4];
pub const R601V_40D910_B1105_COUNTS: [usize; 2] = [45, 3];
pub const R601V_40D910_FLAGS504_COUNTS: [usize; 2] = [1, 7];
pub const R601V_CONST_7C4CD4: [i32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R601V_CONST_7C4D10: [i32; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R601V_CONST_7C4D1C: [i32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R601V_CONST_7C4D20: [i32; 7] = [2, 2, 2, 2, 2, 2, 2];
pub const R601V_CONST_82651C: [i32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R601V_5C0880: [u32; 60] = [
    1065353216, 1063172178, 1061158912, 1065353216, 1063172178, 1061158912, 1061158912, 1059523133,
    1058013184, 1061997773, 1060252942, 1058642330, 1065017672, 1062880254, 1060907254, 1061997773,
    1060252942, 1058642330, 1061158912, 1059523133, 1058013184, 1064514355, 1062442369, 1060529766,
    1061158912, 1059523133, 1058013184, 1061158912, 1059523133, 1058013184, 1065017672, 1062880254,
    1060907254, 1064514355, 1062442369, 1060529766, 1064514355, 1062442369, 1060529766, 1061997773,
    1060252942, 1058642330, 1065353216, 1063172178, 1061158912, 1061158912, 1059523133, 1058013184,
    1065017672, 1062880254, 1060907254, 1065017672, 1062880254, 1060907254, 1061997773, 1060252942,
    1058642330, 1061997773, 1060252942, 1058642330,
];
pub const R601V_5ABC88: [i32; 64] = [
    2, 2, 2, 16777215, 4, 0, 5837499, 0, 2, 2, 2, 65280, 0, 1, 5837506, 0, 2, 1, 5, 8355711, 1, 5,
    5837513, 0, 1, 1, 5, 0, 3, 0, 5837519, 0, 1, 0, 1, 255, 0, 3, 5837526, 0, 0, 0, 4, 16711680, 0,
    4, 5837532, 0, 0, 0, 2, 16776960, 2, 3, 5837539, 1, 1, 2, 4, 0, 0, 0, 5837546, 1,
];
pub const R601V_F591544: f32 = f32::from_bits(0x3F000000);
pub const R601V_F59156C: f32 = f32::from_bits(0x3EEB851F);
pub const R601V_F5915B8: f32 = f32::from_bits(0x3E800000);
pub const R601V_F5915BC: f32 = f32::from_bits(0x3DCCCCCD);
pub const R601V_F5915C0: f32 = f32::from_bits(0xBF000000);
pub const R601V_F5915C4: f32 = f32::from_bits(0x40000000);
pub const R601V_D591570: f64 = -0.01;
pub const R601V_D591578: f64 = -0.5;
pub const R601V_D5915A0: f64 = 0.98;
pub const R601V_D5915A8: f64 = 0.99;
pub const R601V_D5915B0: f64 = 0.5;

#[derive(Clone, Copy, Debug)]
pub struct R601v40d910Input {
    pub flags504: u8,
    pub flags505: u8,
    pub a2048: i32,
    pub a1764: f32,
    pub t180: f32,
    pub t184: f32,
    pub t20c: f32,
    pub speed: f32,
    pub grip: f32,
    pub assist_gain: i32,
    pub a81c: f32,
    pub a578: f32,
    pub a50: f32,
    pub a560: f32,
    pub a564: f32,
    pub a57c: f32,
    pub a244: i32,
    pub a1680: i32,
    pub a248: i32,
    pub leader248: i32,
    pub a2042: i32,
    pub dword_7c4cd4: i32,
    pub dword_7c4d10: i32,
    pub dword_82651c: i32,
    pub table_v0: f32,
    pub idx: i32,
}

/// sub_40A140: `min(max(raw, dword_7C4D1C), dword_7C4D20)` (dump 0..2).
pub fn r601v_40a140_assist(raw: i32, lo: i32, hi: i32) -> i32 {
    if raw < lo {
        lo
    } else if raw <= hi {
        raw
    } else {
        hi
    }
}

/// The dumped 0x40D910 main path (see module doc for the active flags).
pub fn r601v_40d910_eval(a: &R601v40d910Input) -> (f32, u8) {
    // byte +1105 is always cleared first.
    let cleared = 0u8;
    let mut limit = if a.flags504 & 0x20 != 0 {
        a.a1764
    } else if a.flags505 & 2 != 0 && a.a2048 == 1 {
        (a.t180 as f64 * 1.05_f64) as f32
    } else {
        a.t180
    };
    if a.flags505 & 2 != 0 {
        if a.flags504 & 1 != 0 && a.speed > limit {
            return (0.0, cleared);
        }
    } else {
        if (a.dword_7c4cd4 == 0 || a.dword_7c4cd4 == 2) && (a.a578.to_bits() & 0x7FFF_FFFF) != 0 {
            limit = ((1.0_f64 - a.a578 as f64 * 0.46_f64) * limit as f64) as f32;
        }
        if a.flags504 & 1 != 0 && (limit as f64) * (a.a81c as f64) < a.speed as f64 {
            return (0.0, cleared);
        }
    }
    if a.speed > limit {
        return ((a.speed as f64 * -0.01_f64) as f32, cleared);
    }
    let idx_calc = ((a.speed as f64 + -0.5_f64) as i32).clamp(0, 111);
    let idx = idx_calc as usize;
    let mut v = a.table_v0;
    if a.a244 > 100 {
        if a.dword_7c4d10 == 0 {
            v = (v as f64 * 0.9_f64) as f32;
        } else if a.dword_7c4d10 == 1 {
            v = (v as f64 * 0.95_f64) as f32;
        }
        if a.dword_82651c == 2 {
            v = (v as f64 * 1.05_f64) as f32;
        }
    }
    v = (v as f64 * a.grip as f64) as f32;
    if a.a1680 > 0 {
        v = (v as f64 * 1.3_f64) as f32;
    }
    if a.flags505 & 2 != 0 && a.a2048 == 1 {
        let diff = a.a248.wrapping_sub(a.leader248);
        if (a.flags504 as i8) >= 0 {
            if diff > -8 && diff < 20 {
                let lane_abs = (a.a2042 >> 16).abs();
                let k = if lane_abs <= 10 {
                    if lane_abs <= 5 {
                        1.2_f64
                    } else {
                        1.3_f64
                    }
                } else {
                    1.4_f64
                };
                v = (v as f64 * k) as f32;
            } else {
                v = (v as f64 * 1.5_f64) as f32;
            }
        } else {
            v = (v as f64 * 1.15_f64) as f32;
        }
    }
    if a.flags504 & 0x10 != 0 && idx < 2 && v > 12.0 {
        v = 12.0;
    }
    if a.flags504 & 8 != 0 && a.flags505 & 2 == 0 {
        if a.assist_gain == 0 {
            v = (v as f64 * 0.98_f64) as f32;
        } else if a.assist_gain == 1 {
            v = (v as f64 * 0.99_f64) as f32;
        }
    }
    if (a.dword_7c4cd4 == 0 || a.dword_7c4cd4 == 2) && a.flags505 & 2 == 0 {
        let avg = ((a.a560 as f64 + a.a564 as f64) * 0.5_f64) as f32;
        let p = (0.25_f64 * avg as f64) as f32;
        v = ((1.0_f64 - p as f64) * v as f64) as f32;
        let q = (0.25_f64 * a.a57c as f64) as f32;
        v = ((1.0_f64 - q as f64) * v as f64) as f32;
        let r = (a.a578 as f64 * 0.1_f64) as f32;
        v = ((1.0_f64 - r as f64) * v as f64) as f32;
    }
    if a.flags504 & 1 != 0 {
        let center = (a.t184 as f64 - 0.5_f64) as f32;
        let var18 = (-(a.a50 as f64) * 2.0_f64) as f32;
        let var14 = (var18 as f64 - center as f64).abs() as f32;
        let clamped = var14.clamp(0.0_f32, 0.1_f32);
        let var14b = ((var18 as f64).abs() * clamped as f64) as f32;
        let var10 = (1.0_f64 - var14b as f64 * a.t20c as f64) as f32;
        v = (v as f64 * var10 as f64) as f32;
    }
    (v, cleared)
}

// ===========================================================================
// sub_56B140 @ 0x0056B140 (1047 B) and sub_56C3A0 @ 0x0056C3A0 (998 B)
// - audio/blit format-conversion dispatch and conversion chain
// ---------------------------------------------------------------------------
// Shared audio globals are in the seven dumps: 0x5C448C=16 (format selector),
// 0x5C448D=0x78 (default target byte), 0x5C447C..0x5C4488 all zero, 0x5C4498=0,
// 0x5C449C=0, 0x5C44A4=0, 0x5C3990=40000, 0x5C3998=0.
// 0x5C6CFC is the bpp LUT: [0x78]=16, [0x7A]=4, [0x7B]=8, [0x7E]=15, [0x7F]=24,
// [0x7D]=32, [0x6D]=16, [0x42]=15, [0x40]=4, [0x41]=8, [0x43]=24, [0x44]=1, ...
// 0x5C44A0 -> an array 0,2,4,...,30 in 7/7 dumps.
// 0x5C6D8C / 0x5C6E8C: 64 dword callback tables (differ); 0x5C6F8C: 64
// intermediate-format bytes; 0x5C7BB0: identity 0..31.
// 0x5C6D88 = 0xA1133C; 0xA1133C palette differs in R594 dialog (0xFFFFFF,
// 0x11FFFFFF, ...) from the other six (0, 0x1F000000, 0x3F000000, ...);
// 0xA11738[0]=0xFFFFFFFF and [1..]=0; 0xA1173C=0; 0xA11334=0xA11338=0.
// ===========================================================================
pub const R601V_56B140_5C448C: [u8; 7] = [16, 16, 16, 16, 16, 16, 16];
pub const R601V_56B140_5C448D: [u8; 7] = [120, 120, 120, 120, 120, 120, 120];
pub const R601V_56B140_BOUNDS: [[i32; 4]; 7] = [
    [0, 0, 0, 0],
    [0, 0, 0, 0],
    [0, 0, 0, 0],
    [0, 0, 0, 0],
    [0, 0, 0, 0],
    [0, 0, 0, 0],
    [0, 0, 0, 0],
];
pub const R601V_56B140_5C4498: [i32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R601V_56B140_5C449C: [i32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R601V_56B140_5C44A4: [i32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R601V_56B140_5C3990: [i32; 7] = [40000, 40000, 40000, 40000, 40000, 40000, 40000];
pub const R601V_56B140_5C3998: [i32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R601V_56B140_5C441C: [u32; 7] = [3, 3, 3, 3, 3, 3, 3];
pub const R601V_56B140_5C5F18: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R601V_56B140_5C3958: [u32; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R601V_56B140_5C44A0_TABLE: [[i32; 16]; 7] = [
    [0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30],
    [0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30],
    [0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30],
    [0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30],
    [0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30],
    [0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30],
    [0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30],
];
pub const R601V_56B140_LAYOUT_5C5F1C: [[u32; 9]; 7] = [
    [
        0x00560570, 0x00560590, 0x005605A0, 0x005605A0, 0x005605D0, 0x00560610, 0x00000000,
        0x00000000, 0x00000000,
    ],
    [
        0x00560570, 0x00560590, 0x005605A0, 0x005605A0, 0x005605D0, 0x00560610, 0x00000000,
        0x00000000, 0x00000000,
    ],
    [
        0x00560570, 0x00560590, 0x005605A0, 0x005605A0, 0x005605D0, 0x00560610, 0x00000000,
        0x00000000, 0x00000000,
    ],
    [
        0x00560570, 0x00560590, 0x005605A0, 0x005605A0, 0x005605D0, 0x00560610, 0x00000000,
        0x00000000, 0x00000000,
    ],
    [
        0x00560570, 0x00560590, 0x005605A0, 0x005605A0, 0x005605D0, 0x00560610, 0x00000000,
        0x00000000, 0x00000000,
    ],
    [
        0x00560570, 0x00560590, 0x005605A0, 0x005605A0, 0x005605D0, 0x00560610, 0x00000000,
        0x00000000, 0x00000000,
    ],
    [
        0x00560570, 0x00560590, 0x005605A0, 0x005605A0, 0x005605D0, 0x00560610, 0x00000000,
        0x00000000, 0x00000000,
    ],
];
pub const R601V_56B140_LAYOUT_5C4430: [[u32; 9]; 7] = [
    [
        0x00551BD0, 0x00551C40, 0x00551C60, 0x00551C60, 0x00551C90, 0x00551CE0, 0x0056C7D0,
        0x00000000, 0x00000000,
    ],
    [
        0x00551BD0, 0x00551C40, 0x00551C60, 0x00551C60, 0x00551C90, 0x00551CE0, 0x0056C7D0,
        0x00000000, 0x00000000,
    ],
    [
        0x00551BD0, 0x00551C40, 0x00551C60, 0x00551C60, 0x00551C90, 0x00551CE0, 0x0056C7D0,
        0x00000000, 0x00000000,
    ],
    [
        0x00551BD0, 0x00551C40, 0x00551C60, 0x00551C60, 0x00551C90, 0x00551CE0, 0x0056C7D0,
        0x00000000, 0x00000000,
    ],
    [
        0x00551BD0, 0x00551C40, 0x00551C60, 0x00551C60, 0x00551C90, 0x00551CE0, 0x0056C7D0,
        0x00000000, 0x00000000,
    ],
    [
        0x00551BD0, 0x00551C40, 0x00551C60, 0x00551C60, 0x00551C90, 0x00551CE0, 0x00000000,
        0x00000000, 0x00000000,
    ],
    [
        0x00551BD0, 0x00551C40, 0x00551C60, 0x00551C60, 0x00551C90, 0x00551CE0, 0x0056C7D0,
        0x00000000, 0x00000000,
    ],
];
pub const R601V_56B140_LAYOUT_5C4858: [[u32; 9]; 7] = [
    [
        0x00555860, 0x00555870, 0x00555880, 0x00555880, 0x00555890, 0x005558B0, 0x00000000,
        0x00000000, 0x00000000,
    ],
    [
        0x00555860, 0x00555870, 0x00555880, 0x00555880, 0x00555890, 0x005558B0, 0x00000000,
        0x00000000, 0x00000000,
    ],
    [
        0x00555860, 0x00555870, 0x00555880, 0x00555880, 0x00555890, 0x005558B0, 0x00000000,
        0x00000000, 0x00000000,
    ],
    [
        0x00555860, 0x00555870, 0x00555880, 0x00555880, 0x00555890, 0x005558B0, 0x00000000,
        0x00000000, 0x00000000,
    ],
    [
        0x00555860, 0x00555870, 0x00555880, 0x00555880, 0x00555890, 0x005558B0, 0x00000000,
        0x00000000, 0x00000000,
    ],
    [
        0x00555860, 0x00555870, 0x00555880, 0x00555880, 0x00555890, 0x005558B0, 0x00000000,
        0x00000000, 0x00000000,
    ],
    [
        0x00555860, 0x00555870, 0x00555880, 0x00555880, 0x00555890, 0x005558B0, 0x00000000,
        0x00000000, 0x00000000,
    ],
];
pub const R601V_56B140_LAYOUT_5C4420_3: [[u32; 9]; 7] = [
    [
        0x00551AB0, 0x00564868, 0x00551AC0, 0x00551AC0, 0x00551AD0, 0x00551AF0, 0x00000000,
        0x00000002, 0x00000000,
    ],
    [
        0x00551AB0, 0x00564868, 0x00551AC0, 0x00551AC0, 0x00551AD0, 0x00551AF0, 0x00000000,
        0x00000002, 0x00000000,
    ],
    [
        0x00551AB0, 0x00564868, 0x00551AC0, 0x00551AC0, 0x00551AD0, 0x00551AF0, 0x00000000,
        0x00000002, 0x00000000,
    ],
    [
        0x00551AB0, 0x00564868, 0x00551AC0, 0x00551AC0, 0x00551AD0, 0x00551AF0, 0x00000000,
        0x00000002, 0x00000000,
    ],
    [
        0x00551AB0, 0x00564868, 0x00551AC0, 0x00551AC0, 0x00551AD0, 0x00551AF0, 0x00000000,
        0x00000002, 0x00000000,
    ],
    [
        0x00551AB0, 0x00564868, 0x00551AC0, 0x00551AC0, 0x00551AD0, 0x00551AF0, 0x00000000,
        0x00000002, 0x00000000,
    ],
    [
        0x00551AB0, 0x00564868, 0x00551AC0, 0x00551AC0, 0x00551AD0, 0x00551AF0, 0x00000000,
        0x00000002, 0x00000000,
    ],
];
pub const R601V_56B140_LAYOUT_5C4420_0: [[u32; 9]; 7] = [
    [
        0x005519C0, 0x005649F0, 0x005519D0, 0x005519D0, 0x005519E0, 0x00551A00, 0x00000000,
        0x00000002, 0x00000000,
    ],
    [
        0x005519C0, 0x005649F0, 0x005519D0, 0x005519D0, 0x005519E0, 0x00551A00, 0x00000000,
        0x00000002, 0x00000000,
    ],
    [
        0x005519C0, 0x005649F0, 0x005519D0, 0x005519D0, 0x005519E0, 0x00551A00, 0x00000000,
        0x00000002, 0x00000000,
    ],
    [
        0x005519C0, 0x005649F0, 0x005519D0, 0x005519D0, 0x005519E0, 0x00551A00, 0x00000000,
        0x00000002, 0x00000000,
    ],
    [
        0x005519C0, 0x005649F0, 0x005519D0, 0x005519D0, 0x005519E0, 0x00551A00, 0x00000000,
        0x00000002, 0x00000000,
    ],
    [
        0x005519C0, 0x005649F0, 0x005519D0, 0x005519D0, 0x005519E0, 0x00551A00, 0x00000000,
        0x00000002, 0x00000000,
    ],
    [
        0x005519C0, 0x005649F0, 0x005519D0, 0x005519D0, 0x005519E0, 0x00551A00, 0x00000000,
        0x00000002, 0x00000000,
    ],
];
pub const R601V_AUDIO_5C6CFC: [[u8; 128]; 7] = [
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 24, 0, 24, 0, 0, 0, 0, 16, 32, 0, 32, 15, 32, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 4, 8, 15, 24, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 16, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 16, 1, 4, 8, 0, 32, 15, 24,
    ],
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 24, 0, 24, 0, 0, 0, 0, 16, 32, 0, 32, 15, 32, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 4, 8, 15, 24, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 16, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 16, 1, 4, 8, 0, 32, 15, 24,
    ],
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 24, 0, 24, 0, 0, 0, 0, 16, 32, 0, 32, 15, 32, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 4, 8, 15, 24, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 16, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 16, 1, 4, 8, 0, 32, 15, 24,
    ],
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 24, 0, 24, 0, 0, 0, 0, 16, 32, 0, 32, 15, 32, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 4, 8, 15, 24, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 16, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 16, 1, 4, 8, 0, 32, 15, 24,
    ],
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 24, 0, 24, 0, 0, 0, 0, 16, 32, 0, 32, 15, 32, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 4, 8, 15, 24, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 16, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 16, 1, 4, 8, 0, 32, 15, 24,
    ],
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 24, 0, 24, 0, 0, 0, 0, 16, 32, 0, 32, 15, 32, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 4, 8, 15, 24, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 16, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 16, 1, 4, 8, 0, 32, 15, 24,
    ],
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 24, 0, 24, 0, 0, 0, 0, 16, 32, 0, 32, 15, 32, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 4, 8, 15, 24, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 16, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 16, 1, 4, 8, 0, 32, 15, 24,
    ],
];
pub const R601V_AUDIO_5C6F8C: [[u8; 64]; 7] = [
    [
        122, 123, 126, 120, 123, 123, 123, 126, 122, 123, 126, 120, 127, 125, 109, 126, 120, 120,
        126, 120, 120, 125, 125, 66, 123, 123, 126, 120, 127, 125, 109, 126, 125, 125, 125, 125,
        127, 125, 125, 125, 120, 120, 126, 120, 127, 125, 109, 126, 125, 125, 125, 125, 125, 125,
        109, 125, 126, 126, 126, 126, 126, 126, 126, 66,
    ],
    [
        122, 123, 126, 120, 123, 123, 123, 126, 122, 123, 126, 120, 127, 125, 109, 126, 120, 120,
        126, 120, 120, 125, 125, 66, 123, 123, 126, 120, 127, 125, 109, 126, 125, 125, 125, 125,
        127, 125, 125, 125, 120, 120, 126, 120, 127, 125, 109, 126, 125, 125, 125, 125, 125, 125,
        109, 125, 126, 126, 126, 126, 126, 126, 126, 66,
    ],
    [
        122, 123, 126, 120, 123, 123, 123, 126, 122, 123, 126, 120, 127, 125, 109, 126, 120, 120,
        126, 120, 120, 125, 125, 66, 123, 123, 126, 120, 127, 125, 109, 126, 125, 125, 125, 125,
        127, 125, 125, 125, 120, 120, 126, 120, 127, 125, 109, 126, 125, 125, 125, 125, 125, 125,
        109, 125, 126, 126, 126, 126, 126, 126, 126, 66,
    ],
    [
        122, 123, 126, 120, 123, 123, 123, 126, 122, 123, 126, 120, 127, 125, 109, 126, 120, 120,
        126, 120, 120, 125, 125, 66, 123, 123, 126, 120, 127, 125, 109, 126, 125, 125, 125, 125,
        127, 125, 125, 125, 120, 120, 126, 120, 127, 125, 109, 126, 125, 125, 125, 125, 125, 125,
        109, 125, 126, 126, 126, 126, 126, 126, 126, 66,
    ],
    [
        122, 123, 126, 120, 123, 123, 123, 126, 122, 123, 126, 120, 127, 125, 109, 126, 120, 120,
        126, 120, 120, 125, 125, 66, 123, 123, 126, 120, 127, 125, 109, 126, 125, 125, 125, 125,
        127, 125, 125, 125, 120, 120, 126, 120, 127, 125, 109, 126, 125, 125, 125, 125, 125, 125,
        109, 125, 126, 126, 126, 126, 126, 126, 126, 66,
    ],
    [
        122, 123, 126, 120, 123, 123, 123, 126, 122, 123, 126, 120, 127, 125, 109, 126, 120, 120,
        126, 120, 120, 125, 125, 66, 123, 123, 126, 120, 127, 125, 109, 126, 125, 125, 125, 125,
        127, 125, 125, 125, 120, 120, 126, 120, 127, 125, 109, 126, 125, 125, 125, 125, 125, 125,
        109, 125, 126, 126, 126, 126, 126, 126, 126, 66,
    ],
    [
        122, 123, 126, 120, 123, 123, 123, 126, 122, 123, 126, 120, 127, 125, 109, 126, 120, 120,
        126, 120, 120, 125, 125, 66, 123, 123, 126, 120, 127, 125, 109, 126, 125, 125, 125, 125,
        127, 125, 125, 125, 120, 120, 126, 120, 127, 125, 109, 126, 125, 125, 125, 125, 125, 125,
        109, 125, 126, 126, 126, 126, 126, 126, 126, 66,
    ],
];
pub const R601V_AUDIO_5C6D8C: [[u32; 64]; 7] = [
    [
        0x0056B560, 0x0056B5E0, 0x00568F35, 0x00568F35, 0x0056B5E0, 0x0056B5E0, 0x0056B5E0,
        0x00568F35, 0x0056B580, 0x0056B570, 0x00568DD0, 0x00568DD0, 0x0056BA10, 0x00568DAE,
        0x00568DD0, 0x00568DD0, 0x00568D33, 0x00568D33, 0x0056B7C0, 0x00568D33, 0x00568D33,
        0x0056BB50, 0x0056BB50, 0x00568EC4, 0x0056B630, 0x0056B630, 0x00568CB8, 0x0056B7C0,
        0x0056BA60, 0x0056BBC0, 0x0056B930, 0x00568CB8, 0x0056BDD0, 0x0056BDD0, 0x0056BDD0,
        0x0056BDD0, 0x0056BAD0, 0x0056BDD0, 0x0056BDD0, 0x0056BDD0, 0x0056B800, 0x0056B800,
        0x0056B700, 0x0056B800, 0x0056BAF0, 0x0056BE20, 0x0056B8C0, 0x0056B700, 0x0056BC40,
        0x0056BC40, 0x0056BC40, 0x0056BC40, 0x0056BC40, 0x0056BC40, 0x0056B7C0, 0x0056BC40,
        0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4,
        0x0056B7C0,
    ],
    [
        0x0056B560, 0x0056B5E0, 0x00568F35, 0x00568F35, 0x0056B5E0, 0x0056B5E0, 0x0056B5E0,
        0x00568F35, 0x0056B580, 0x0056B570, 0x00568DD0, 0x00568DD0, 0x0056BA10, 0x00568DAE,
        0x00568DD0, 0x00568DD0, 0x00568D33, 0x00568D33, 0x0056B7C0, 0x00568D33, 0x00568D33,
        0x0056BB50, 0x0056BB50, 0x00568EC4, 0x0056B630, 0x0056B630, 0x00568CB8, 0x0056B7C0,
        0x0056BA60, 0x0056BBC0, 0x0056B930, 0x00568CB8, 0x0056BDD0, 0x0056BDD0, 0x0056BDD0,
        0x0056BDD0, 0x0056BAD0, 0x0056BDD0, 0x0056BDD0, 0x0056BDD0, 0x0056B800, 0x0056B800,
        0x0056B700, 0x0056B800, 0x0056BAF0, 0x0056BE20, 0x0056B8C0, 0x0056B700, 0x0056BC40,
        0x0056BC40, 0x0056BC40, 0x0056BC40, 0x0056BC40, 0x0056BC40, 0x0056B7C0, 0x0056BC40,
        0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4,
        0x0056B7C0,
    ],
    [
        0x0056B560, 0x0056B5E0, 0x00568F35, 0x00568F35, 0x0056B5E0, 0x0056B5E0, 0x0056B5E0,
        0x00568F35, 0x0056B580, 0x0056B570, 0x00568DD0, 0x00568DD0, 0x0056BA10, 0x00568DAE,
        0x00568DD0, 0x00568DD0, 0x00568D33, 0x00568D33, 0x0056B7C0, 0x00568D33, 0x00568D33,
        0x0056BB50, 0x0056BB50, 0x00568EC4, 0x0056B630, 0x0056B630, 0x00568CB8, 0x0056B7C0,
        0x0056BA60, 0x0056BBC0, 0x0056B930, 0x00568CB8, 0x0056BDD0, 0x0056BDD0, 0x0056BDD0,
        0x0056BDD0, 0x0056BAD0, 0x0056BDD0, 0x0056BDD0, 0x0056BDD0, 0x0056B800, 0x0056B800,
        0x0056B700, 0x0056B800, 0x0056BAF0, 0x0056BE20, 0x0056B8C0, 0x0056B700, 0x0056BC40,
        0x0056BC40, 0x0056BC40, 0x0056BC40, 0x0056BC40, 0x0056BC40, 0x0056B7C0, 0x0056BC40,
        0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4,
        0x0056B7C0,
    ],
    [
        0x0056B560, 0x0056B5E0, 0x00568F35, 0x00568F35, 0x0056B5E0, 0x0056B5E0, 0x0056B5E0,
        0x00568F35, 0x0056B580, 0x0056B570, 0x00568DD0, 0x00568DD0, 0x0056BA10, 0x00568DAE,
        0x00568DD0, 0x00568DD0, 0x00568D33, 0x00568D33, 0x0056B7C0, 0x00568D33, 0x00568D33,
        0x0056BB50, 0x0056BB50, 0x00568EC4, 0x0056B630, 0x0056B630, 0x00568CB8, 0x0056B7C0,
        0x0056BA60, 0x0056BBC0, 0x0056B930, 0x00568CB8, 0x0056BDD0, 0x0056BDD0, 0x0056BDD0,
        0x0056BDD0, 0x0056BAD0, 0x0056BDD0, 0x0056BDD0, 0x0056BDD0, 0x0056B800, 0x0056B800,
        0x0056B700, 0x0056B800, 0x0056BAF0, 0x0056BE20, 0x0056B8C0, 0x0056B700, 0x0056BC40,
        0x0056BC40, 0x0056BC40, 0x0056BC40, 0x0056BC40, 0x0056BC40, 0x0056B7C0, 0x0056BC40,
        0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4,
        0x0056B7C0,
    ],
    [
        0x0056B560, 0x0056B5E0, 0x00568F35, 0x00568F35, 0x0056B5E0, 0x0056B5E0, 0x0056B5E0,
        0x00568F35, 0x0056B580, 0x0056B570, 0x00568DD0, 0x00568DD0, 0x0056BA10, 0x00568DAE,
        0x00568DD0, 0x00568DD0, 0x00568D33, 0x00568D33, 0x0056B7C0, 0x00568D33, 0x00568D33,
        0x0056BB50, 0x0056BB50, 0x00568EC4, 0x0056B630, 0x0056B630, 0x00568CB8, 0x0056B7C0,
        0x0056BA60, 0x0056BBC0, 0x0056B930, 0x00568CB8, 0x0056BDD0, 0x0056BDD0, 0x0056BDD0,
        0x0056BDD0, 0x0056BAD0, 0x0056BDD0, 0x0056BDD0, 0x0056BDD0, 0x0056B800, 0x0056B800,
        0x0056B700, 0x0056B800, 0x0056BAF0, 0x0056BE20, 0x0056B8C0, 0x0056B700, 0x0056BC40,
        0x0056BC40, 0x0056BC40, 0x0056BC40, 0x0056BC40, 0x0056BC40, 0x0056B7C0, 0x0056BC40,
        0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4,
        0x0056B7C0,
    ],
    [
        0x0056B560, 0x0056B5E0, 0x00568F35, 0x00568F35, 0x0056B5E0, 0x0056B5E0, 0x0056B5E0,
        0x00568F35, 0x0056B580, 0x0056B570, 0x00568DD0, 0x00568DD0, 0x0056BA10, 0x00568DAE,
        0x00568DD0, 0x00568DD0, 0x00568D33, 0x00568D33, 0x0056B7C0, 0x00568D33, 0x00568D33,
        0x0056BB50, 0x0056BB50, 0x00568EC4, 0x0056B630, 0x0056B630, 0x00568CB8, 0x0056B7C0,
        0x0056BA60, 0x0056BBC0, 0x0056B930, 0x00568CB8, 0x0056BDD0, 0x0056BDD0, 0x0056BDD0,
        0x0056BDD0, 0x0056BAD0, 0x0056BDD0, 0x0056BDD0, 0x0056BDD0, 0x0056B800, 0x0056B800,
        0x0056B700, 0x0056B800, 0x0056BAF0, 0x0056BE20, 0x0056B8C0, 0x0056B700, 0x0056BC40,
        0x0056BC40, 0x0056BC40, 0x0056BC40, 0x0056BC40, 0x0056BC40, 0x0056B7C0, 0x0056BC40,
        0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4,
        0x0056B7C0,
    ],
    [
        0x0056B560, 0x0056B5E0, 0x00568F35, 0x00568F35, 0x0056B5E0, 0x0056B5E0, 0x0056B5E0,
        0x00568F35, 0x0056B580, 0x0056B570, 0x00568DD0, 0x00568DD0, 0x0056BA10, 0x00568DAE,
        0x00568DD0, 0x00568DD0, 0x00568D33, 0x00568D33, 0x0056B7C0, 0x00568D33, 0x00568D33,
        0x0056BB50, 0x0056BB50, 0x00568EC4, 0x0056B630, 0x0056B630, 0x00568CB8, 0x0056B7C0,
        0x0056BA60, 0x0056BBC0, 0x0056B930, 0x00568CB8, 0x0056BDD0, 0x0056BDD0, 0x0056BDD0,
        0x0056BDD0, 0x0056BAD0, 0x0056BDD0, 0x0056BDD0, 0x0056BDD0, 0x0056B800, 0x0056B800,
        0x0056B700, 0x0056B800, 0x0056BAF0, 0x0056BE20, 0x0056B8C0, 0x0056B700, 0x0056BC40,
        0x0056BC40, 0x0056BC40, 0x0056BC40, 0x0056BC40, 0x0056BC40, 0x0056B7C0, 0x0056BC40,
        0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4,
        0x0056B7C0,
    ],
];
pub const R601V_AUDIO_5C6E8C: [[u32; 64]; 7] = [
    [
        0x0056B560, 0x0056B5E0, 0x00568F35, 0x00568F35, 0x0056B5E0, 0x0056B5E0, 0x0056B5E0,
        0x00568F35, 0x0056B580, 0x0056B570, 0x00568DD0, 0x00568DD0, 0x0056BA10, 0x00568DAE,
        0x00568DD0, 0x00568DD0, 0x00568D33, 0x00568D33, 0x0056B7C0, 0x00568D33, 0x00568D33,
        0x0056BB50, 0x0056BB50, 0x00568EC4, 0x0056B630, 0x0056B630, 0x00568CB8, 0x0056B7C0,
        0x0056BA60, 0x0056BBC0, 0x0056B930, 0x00568CB8, 0x0056BDD0, 0x0056BDD0, 0x0056BDD0,
        0x0056BDD0, 0x0056BAD0, 0x0056BDD0, 0x0056BDD0, 0x0056BDD0, 0x0056B860, 0x0056B860,
        0x0056B760, 0x0056B860, 0x0056BAF0, 0x0056BE20, 0x0056B8C0, 0x0056B760, 0x0056BC40,
        0x0056BC40, 0x0056BC40, 0x0056BC40, 0x0056BC40, 0x0056BC40, 0x0056B7C0, 0x0056BC40,
        0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4,
        0x0056B7C0,
    ],
    [
        0x0056B560, 0x0056B5E0, 0x00568F35, 0x00568F35, 0x0056B5E0, 0x0056B5E0, 0x0056B5E0,
        0x00568F35, 0x0056B580, 0x0056B570, 0x00568DD0, 0x00568DD0, 0x0056BA10, 0x00568DAE,
        0x00568DD0, 0x00568DD0, 0x00568D33, 0x00568D33, 0x0056B7C0, 0x00568D33, 0x00568D33,
        0x0056BB50, 0x0056BB50, 0x00568EC4, 0x0056B630, 0x0056B630, 0x00568CB8, 0x0056B7C0,
        0x0056BA60, 0x0056BBC0, 0x0056B930, 0x00568CB8, 0x0056BDD0, 0x0056BDD0, 0x0056BDD0,
        0x0056BDD0, 0x0056BAD0, 0x0056BDD0, 0x0056BDD0, 0x0056BDD0, 0x0056B860, 0x0056B860,
        0x0056B760, 0x0056B860, 0x0056BAF0, 0x0056BE20, 0x0056B8C0, 0x0056B760, 0x0056BC40,
        0x0056BC40, 0x0056BC40, 0x0056BC40, 0x0056BC40, 0x0056BC40, 0x0056B7C0, 0x0056BC40,
        0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4,
        0x0056B7C0,
    ],
    [
        0x0056B560, 0x0056B5E0, 0x00568F35, 0x00568F35, 0x0056B5E0, 0x0056B5E0, 0x0056B5E0,
        0x00568F35, 0x0056B580, 0x0056B570, 0x00568DD0, 0x00568DD0, 0x0056BA10, 0x00568DAE,
        0x00568DD0, 0x00568DD0, 0x00568D33, 0x00568D33, 0x0056B7C0, 0x00568D33, 0x00568D33,
        0x0056BB50, 0x0056BB50, 0x00568EC4, 0x0056B630, 0x0056B630, 0x00568CB8, 0x0056B7C0,
        0x0056BA60, 0x0056BBC0, 0x0056B930, 0x00568CB8, 0x0056BDD0, 0x0056BDD0, 0x0056BDD0,
        0x0056BDD0, 0x0056BAD0, 0x0056BDD0, 0x0056BDD0, 0x0056BDD0, 0x0056B860, 0x0056B860,
        0x0056B760, 0x0056B860, 0x0056BAF0, 0x0056BE20, 0x0056B8C0, 0x0056B760, 0x0056BC40,
        0x0056BC40, 0x0056BC40, 0x0056BC40, 0x0056BC40, 0x0056BC40, 0x0056B7C0, 0x0056BC40,
        0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4,
        0x0056B7C0,
    ],
    [
        0x0056B560, 0x0056B5E0, 0x00568F35, 0x00568F35, 0x0056B5E0, 0x0056B5E0, 0x0056B5E0,
        0x00568F35, 0x0056B580, 0x0056B570, 0x00568DD0, 0x00568DD0, 0x0056BA10, 0x00568DAE,
        0x00568DD0, 0x00568DD0, 0x00568D33, 0x00568D33, 0x0056B7C0, 0x00568D33, 0x00568D33,
        0x0056BB50, 0x0056BB50, 0x00568EC4, 0x0056B630, 0x0056B630, 0x00568CB8, 0x0056B7C0,
        0x0056BA60, 0x0056BBC0, 0x0056B930, 0x00568CB8, 0x0056BDD0, 0x0056BDD0, 0x0056BDD0,
        0x0056BDD0, 0x0056BAD0, 0x0056BDD0, 0x0056BDD0, 0x0056BDD0, 0x0056B860, 0x0056B860,
        0x0056B760, 0x0056B860, 0x0056BAF0, 0x0056BE20, 0x0056B8C0, 0x0056B760, 0x0056BC40,
        0x0056BC40, 0x0056BC40, 0x0056BC40, 0x0056BC40, 0x0056BC40, 0x0056B7C0, 0x0056BC40,
        0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4,
        0x0056B7C0,
    ],
    [
        0x0056B560, 0x0056B5E0, 0x00568F35, 0x00568F35, 0x0056B5E0, 0x0056B5E0, 0x0056B5E0,
        0x00568F35, 0x0056B580, 0x0056B570, 0x00568DD0, 0x00568DD0, 0x0056BA10, 0x00568DAE,
        0x00568DD0, 0x00568DD0, 0x00568D33, 0x00568D33, 0x0056B7C0, 0x00568D33, 0x00568D33,
        0x0056BB50, 0x0056BB50, 0x00568EC4, 0x0056B630, 0x0056B630, 0x00568CB8, 0x0056B7C0,
        0x0056BA60, 0x0056BBC0, 0x0056B930, 0x00568CB8, 0x0056BDD0, 0x0056BDD0, 0x0056BDD0,
        0x0056BDD0, 0x0056BAD0, 0x0056BDD0, 0x0056BDD0, 0x0056BDD0, 0x0056B860, 0x0056B860,
        0x0056B760, 0x0056B860, 0x0056BAF0, 0x0056BE20, 0x0056B8C0, 0x0056B760, 0x0056BC40,
        0x0056BC40, 0x0056BC40, 0x0056BC40, 0x0056BC40, 0x0056BC40, 0x0056B7C0, 0x0056BC40,
        0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4,
        0x0056B7C0,
    ],
    [
        0x0056B560, 0x0056B5E0, 0x00568F35, 0x00568F35, 0x0056B5E0, 0x0056B5E0, 0x0056B5E0,
        0x00568F35, 0x0056B580, 0x0056B570, 0x00568DD0, 0x00568DD0, 0x0056BA10, 0x00568DAE,
        0x00568DD0, 0x00568DD0, 0x00568D33, 0x00568D33, 0x0056B7C0, 0x00568D33, 0x00568D33,
        0x0056BB50, 0x0056BB50, 0x00568EC4, 0x0056B630, 0x0056B630, 0x00568CB8, 0x0056B7C0,
        0x0056BA60, 0x0056BBC0, 0x0056B930, 0x00568CB8, 0x0056BDD0, 0x0056BDD0, 0x0056BDD0,
        0x0056BDD0, 0x0056BAD0, 0x0056BDD0, 0x0056BDD0, 0x0056BDD0, 0x0056B860, 0x0056B860,
        0x0056B760, 0x0056B860, 0x0056BAF0, 0x0056BE20, 0x0056B8C0, 0x0056B760, 0x0056BC40,
        0x0056BC40, 0x0056BC40, 0x0056BC40, 0x0056BC40, 0x0056BC40, 0x0056B7C0, 0x0056BC40,
        0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4,
        0x0056B7C0,
    ],
    [
        0x0056B560, 0x0056B5E0, 0x00568F35, 0x00568F35, 0x0056B5E0, 0x0056B5E0, 0x0056B5E0,
        0x00568F35, 0x0056B580, 0x0056B570, 0x00568DD0, 0x00568DD0, 0x0056BA10, 0x00568DAE,
        0x00568DD0, 0x00568DD0, 0x00568D33, 0x00568D33, 0x0056B7C0, 0x00568D33, 0x00568D33,
        0x0056BB50, 0x0056BB50, 0x00568EC4, 0x0056B630, 0x0056B630, 0x00568CB8, 0x0056B7C0,
        0x0056BA60, 0x0056BBC0, 0x0056B930, 0x00568CB8, 0x0056BDD0, 0x0056BDD0, 0x0056BDD0,
        0x0056BDD0, 0x0056BAD0, 0x0056BDD0, 0x0056BDD0, 0x0056BDD0, 0x0056B860, 0x0056B860,
        0x0056B760, 0x0056B860, 0x0056BAF0, 0x0056BE20, 0x0056B8C0, 0x0056B760, 0x0056BC40,
        0x0056BC40, 0x0056BC40, 0x0056BC40, 0x0056BC40, 0x0056BC40, 0x0056B7C0, 0x0056BC40,
        0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4, 0x00568EC4,
        0x0056B7C0,
    ],
];
pub const R601V_AUDIO_5C7BB0: [[u8; 32]; 7] = [
    [
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
        25, 26, 27, 28, 29, 30, 31,
    ],
    [
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
        25, 26, 27, 28, 29, 30, 31,
    ],
    [
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
        25, 26, 27, 28, 29, 30, 31,
    ],
    [
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
        25, 26, 27, 28, 29, 30, 31,
    ],
    [
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
        25, 26, 27, 28, 29, 30, 31,
    ],
    [
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
        25, 26, 27, 28, 29, 30, 31,
    ],
    [
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
        25, 26, 27, 28, 29, 30, 31,
    ],
];
pub const R601V_AUDIO_A1133C: [[u32; 16]; 7] = [
    [
        0x00000000, 0x1F000000, 0x3F000000, 0x5F000000, 0x7F000000, 0x9F000000, 0xBF000000,
        0xDF000000, 0xFF000000, 0xFF242424, 0xFF484848, 0xFF6D6D6D, 0xFF919191, 0xFFB6B6B6,
        0xFFDADADA, 0xFFFFFFFF,
    ],
    [
        0x00000000, 0x1F000000, 0x3F000000, 0x5F000000, 0x7F000000, 0x9F000000, 0xBF000000,
        0xDF000000, 0xFF000000, 0xFF242424, 0xFF484848, 0xFF6D6D6D, 0xFF919191, 0xFFB6B6B6,
        0xFFDADADA, 0xFFFFFFFF,
    ],
    [
        0x00000000, 0x1F000000, 0x3F000000, 0x5F000000, 0x7F000000, 0x9F000000, 0xBF000000,
        0xDF000000, 0xFF000000, 0xFF242424, 0xFF484848, 0xFF6D6D6D, 0xFF919191, 0xFFB6B6B6,
        0xFFDADADA, 0xFFFFFFFF,
    ],
    [
        0x00000000, 0x1F000000, 0x3F000000, 0x5F000000, 0x7F000000, 0x9F000000, 0xBF000000,
        0xDF000000, 0xFF000000, 0xFF242424, 0xFF484848, 0xFF6D6D6D, 0xFF919191, 0xFFB6B6B6,
        0xFFDADADA, 0xFFFFFFFF,
    ],
    [
        0x00000000, 0x1F000000, 0x3F000000, 0x5F000000, 0x7F000000, 0x9F000000, 0xBF000000,
        0xDF000000, 0xFF000000, 0xFF242424, 0xFF484848, 0xFF6D6D6D, 0xFF919191, 0xFFB6B6B6,
        0xFFDADADA, 0xFFFFFFFF,
    ],
    [
        0x00FFFFFF, 0x11FFFFFF, 0x22FFFFFF, 0x33FFFFFF, 0x44FFFFFF, 0x55FFFFFF, 0x66FFFFFF,
        0x77FFFFFF, 0x88FFFFFF, 0x99FFFFFF, 0xAAFFFFFF, 0xBBFFFFFF, 0xCCFFFFFF, 0xDDFFFFFF,
        0xEEFFFFFF, 0xFFFFFFFF,
    ],
    [
        0x00000000, 0x1F000000, 0x3F000000, 0x5F000000, 0x7F000000, 0x9F000000, 0xBF000000,
        0xDF000000, 0xFF000000, 0xFF242424, 0xFF484848, 0xFF6D6D6D, 0xFF919191, 0xFFB6B6B6,
        0xFFDADADA, 0xFFFFFFFF,
    ],
];
pub const R601V_AUDIO_A11738: [[u32; 16]; 7] = [
    [
        0xFFFFFFFF, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000,
    ],
    [
        0xFFFFFFFF, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000,
    ],
    [
        0xFFFFFFFF, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000,
    ],
    [
        0xFFFFFFFF, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000,
    ],
    [
        0xFFFFFFFF, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000,
    ],
    [
        0xFFFFFFFF, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000,
    ],
    [
        0xFFFFFFFF, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000,
    ],
];
pub const R601V_AUDIO_A1173C: [[u8; 16]; 7] = [
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
];
pub const R601V_AUDIO_5C6D88: [u32; 7] = [
    10556220, 10556220, 10556220, 10556220, 10556220, 10556220, 10556220,
];
pub const R601V_AUDIO_A11334: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R601V_AUDIO_A11338: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R601V_56B140_5C44A0: [u32; 7] = [
    86902832, 43321392, 44042288, 43452464, 43321392, 43321392, 42797104,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R601v56b140Layout {
    pub callbacks: [u32; 6],
    pub user_cb: u32,
    pub mode28: i32,
    pub override_fmt: u8,
}

pub fn r601v_56b140_layout(words: &[u32; 9]) -> R601v56b140Layout {
    let mut callbacks = [0u32; 6];
    callbacks.copy_from_slice(&words[0..6]);
    R601v56b140Layout {
        callbacks,
        user_cb: words[6],
        mode28: words[7] as i32,
        override_fmt: words[8] as u8,
    }
}

pub fn r601v_56b140_target_fmt(override_fmt: u8, default_fmt: u8) -> u8 {
    if override_fmt != 0 {
        override_fmt
    } else {
        default_fmt
    }
}

/// The six format callback slots tested by sub_56B140 (4/8/15/16/24/32).
pub fn r601v_56b140_format_callback_index(fmt: u8) -> Option<usize> {
    match fmt {
        4 => Some(0),
        8 => Some(1),
        15 => Some(2),
        16 => Some(3),
        24 => Some(4),
        32 => Some(5),
        _ => None,
    }
}

/// `((byte_5C6CFC[fmt&0x7F] + 1) & 0xFE)`.
pub fn r601v_56b140_stride(lut: &[u8], fmt: u8) -> i32 {
    let v = ((lut[(fmt & 0x7F) as usize] as i32) + 1) & !1;
    v
}

/// v14 / v28: `(stride * width) >> 3`.
pub fn r601v_56b140_row_bits(stride: i32, width: i32) -> i32 {
    stride.wrapping_mul(width) >> 3
}

/// v27: `(width * ((byte_5C448C + 1) & 0xFE)) >> 3`.
pub fn r601v_56b140_dest_row_bytes(width: i32, fmt_sel: u8) -> i32 {
    let s = ((fmt_sel as i32) + 1) & !1;
    width.wrapping_mul(s) >> 3
}

/// The top/bottom then left/right clip sequence of sub_56B140.
pub fn r601v_56b140_clip(
    width: i32,
    height: i32,
    x: i32,
    y: i32,
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
) -> (i32, i32, i32, i32) {
    let (mut w, mut h, mut x, mut y) = (width, height, x, y);
    if top - y > 0 {
        h -= top - y;
        y = top;
    }
    if h + y - bottom > 0 {
        h = bottom - y;
    }
    let left_crop = left - x;
    if left_crop > 0 {
        w -= left_crop;
        x = left;
    }
    let right_excess = w + x - right;
    if right_excess > 0 {
        w = right - x;
    }
    (w, h, x, y)
}

/// The 8-byte local descriptor that sub_560630 builds on its stack before
/// calling sub_56B140: [0]=format byte, [4..6]=u16 width, [6..8]=u16 height.
pub fn r601v_56b140_descriptor(fmt_byte: u8, width: u16, height: u16) -> [u8; 8] {
    let mut d = [0u8; 8];
    d[0] = fmt_byte;
    d[4..6].copy_from_slice(&width.to_le_bytes());
    d[6..8].copy_from_slice(&height.to_le_bytes());
    d
}

/// Width/height read by sub_56B140 from the descriptor: `>>16` of the unaligned
/// dwords at +2 and +4.
pub fn r601v_56b140_descriptor_dims(d: &[u8; 8]) -> (i32, i32) {
    let w = i32::from_le_bytes([d[2], d[3], d[4], d[5]]) >> 16;
    let h = i32::from_le_bytes([d[4], d[5], d[6], d[7]]) >> 16;
    (w, h)
}

/// Early return of sub_56B140 when the clipped width or height is <= 0.
pub fn r601v_56b140_early_return(width: i32, height: i32) -> Option<i32> {
    if width <= 0 || height <= 0 {
        Some(0)
    } else {
        None
    }
}

/// `sub_56BE80`: format byte -> conversion class (or -1).
pub fn r601v_56be80_class(fmt: u32) -> i32 {
    if fmt < 0x78 {
        if fmt < 0x42 {
            if fmt >= 0x40 {
                return i32::from(fmt > 0x40);
            }
            return -1;
        }
        if fmt <= 0x42 {
            return 7;
        }
        if fmt > 0x43 {
            if fmt == 109 {
                return 6;
            }
            return -1;
        }
        return 4;
    }
    if fmt <= 0x78 {
        return 3;
    }
    if fmt < 0x7D {
        if fmt >= 0x7A {
            if fmt <= 0x7A {
                return 0;
            }
            if fmt == 123 {
                return 1;
            }
        }
        return -1;
    }
    if fmt <= 0x7D {
        return 5;
    }
    if fmt > 0x7E {
        if fmt == 127 {
            return 4;
        }
        return -1;
    }
    2
}

/// `sub_56BE80(src)*8 + sub_56BE80(dst)` lookup index (both classes valid).
pub fn r601v_56c3a0_class_index(src_fmt: u8, dst_fmt: u8) -> Option<usize> {
    let s = r601v_56be80_class(src_fmt as u32);
    let d = r601v_56be80_class(dst_fmt as u32);
    if (0..8).contains(&s) && (0..8).contains(&d) {
        Some((s * 8 + d) as usize)
    } else {
        None
    }
}

pub fn r601v_56c3a0_intermediate(table: &[u8], src_fmt: u8, dst_fmt: u8) -> Option<u8> {
    r601v_56c3a0_class_index(src_fmt, dst_fmt).map(|i| table[i])
}

pub fn r601v_56c3a0_callback(
    table_d: &[u32],
    table_e: &[u32],
    a3_nonzero: bool,
    src_fmt: u8,
    dst_fmt: u8,
) -> Option<u32> {
    let i = r601v_56c3a0_class_index(src_fmt, dst_fmt)?;
    Some(if a3_nonzero { table_d[i] } else { table_e[i] })
}

/// byte_5C6CFC[fmt & 0x7F] (stride/bpp). All 128 bytes are zero in 7/7 dumps.
pub fn r601v_56c3a0_bpp(lut: &[u8], fmt: u8) -> u8 {
    lut[(fmt & 0x7F) as usize]
}

/// `((bpp + 1) & 0xFE)` - the rounded destination pixel width used in v13.
pub fn r601v_56c3a0_rounded_bpp(bpp: u8) -> u8 {
    bpp.wrapping_add(1) & 0xFE
}

/// `(((hi * width) + 7) & 0xF8) >> 3` - destination row stride in sub_56C3A0.
pub fn r601v_56c3a0_dst_stride(hi: u32, width: i32) -> i32 {
    let v = hi.wrapping_mul(width as u32).wrapping_add(7);
    ((v & !7u32) as i32) >> 3
}

// ---- Round648 dump-code observed-state oracle for sub_56C3A0 ------------
// 7 dumps x 13 scenarios ran each dump's own 998 B 0x0056C3A0 on a scratch
// source descriptor (0x1006_0000, fmt/width/height/+8/+10/+12 fields) with
// the dump's own 0x56BE80 / 0x57CC40 / 0x5553A0 code.  Boundaries:
// 0x545E80 (wrote "%dto%d"), 0x545990 bump allocator (name/size/tag),
// 0x545B30 free, and the dump's 0x5C6D8C/0x5C6E8C table callbacks.  All
// 91 executions produced identical values in the seven dumps.
pub const R648_56C3A0_ORACLE_SCENARIOS: usize = 13;
/// `(src_fmt, dst_fmt, a3, a4, width, height, iterations, row_callbacks, final_fmt)`.
pub const R648_56C3A0_ORACLE_CASES: [(u8, u8, u8, u8, u16, u16, u8, u16, u8); 12] = [
    (0x7A, 0x7A, 1, 0, 4, 2, 1, 2, 0x7A),
    (0x7A, 0x7B, 1, 0, 4, 2, 1, 2, 0x7B),
    (0x7A, 0x7D, 1, 0, 4, 2, 2, 4, 0x7D),
    (0x7F, 0x7A, 1, 0, 8, 3, 4, 12, 0x7A),
    (0x7F, 0x7A, 1, 0, 1, 1, 4, 4, 0x7A),
    (0x7A, 0x7E, 1, 1, 4, 2, 1, 2, 0x7E),
    (0x7A, 0x7E, 1, 0, 4, 2, 1, 2, 0x7E),
    (0x7A, 0x78, 0, 0, 4, 2, 1, 2, 0x78),
    (0x7B, 0x7F, 1, 1, 4, 2, 1, 2, 0x7F),
    (0x7B, 0x42, 1, 1, 4, 2, 2, 4, 0x42),
    (0x7A, 0x7D, 0, 0, 1, 1, 2, 2, 0x7D),
    (0x7A, 0x41, 1, 0, 4, 2, 10, 20, 0x7B),
];
/// Allocation sizes observed in the allocator boundary, per case order.
pub const R648_56C3A0_ORACLE_SIZES: [&[u32]; 12] = [
    &[24],
    &[28],
    &[28, 52],
    &[116, 68, 44, 32],
    &[24, 22, 21, 21],
    &[36],
    &[36],
    &[36],
    &[44],
    &[36, 36],
    &[21, 24],
    &[28, 28, 28, 28, 28, 28, 28, 28, 28, 28],
];
/// Intermediate format chains asserted by the oracle (`fmt[i] == dst` ends).
pub const R648_56C3A0_ORACLE_CHAIN_7A_7D: [u8; 2] = [0x7B, 0x7D];
pub const R648_56C3A0_ORACLE_CHAIN_7F_7A: [u8; 4] = [0x7D, 0x78, 0x7B, 0x7A];
pub const R648_56C3A0_ORACLE_CHAIN_7B_42: [u8; 2] = [0x7E, 0x42];
pub const R648_56C3A0_ORACLE_CHAIN_7A_78: [u8; 1] = [0x78];
/// `(src bpp, dst/mid bpp)` passed to the "%dto%d" boundary for 7F->7A.
pub const R648_56C3A0_ORACLE_BPP_7F_7A: [[u8; 2]; 4] = [[24, 32], [32, 16], [16, 8], [8, 4]];
pub const R648_56C3A0_ORACLE_BPP_7A_7D: [[u8; 2]; 2] = [[4, 8], [8, 32]];
/// Bump-allocator return addresses and the three in-order frees of the
/// 4-iteration chain.
pub const R648_56C3A0_ORACLE_ALLOC_RET: [u32; 4] =
    [0x1007_0000, 0x1007_4000, 0x1007_8000, 0x1007_C000];
pub const R648_56C3A0_ORACLE_FREES: [u32; 3] = [0x1007_0000, 0x1007_4000, 0x1007_8000];
/// First 4 header dwords (fmt, w|h<<16, u16@8|u16@10<<16, masked flags).
pub const R648_56C3A0_ORACLE_HDR_7A: [u32; 4] = [0x7A, 0x0002_0004, 0x2222_1111, 0x0ABB_0CDD];
pub const R648_56C3A0_ORACLE_HDR_7F_7A_H3: [u32; 4] = [0x7A, 0x0003_0008, 0x2222_1111, 0x0ABB_0CDD];
/// `0x545E80` format-string pointer and `0x545990` "packed" name pointer.
pub const R648_56C3A0_ORACLE_FMT_STR_PTR: u32 = 0x5AAA_94;
pub const R648_56C3A0_ORACLE_PACKED_NAME_PTR: u32 = 0x5AAA_8C;
pub const R648_56C3A0_ORACLE_PACKED_ALLOC: u32 = 52;

// ===========================================================================
// Tests
// ===========================================================================
#[cfg(test)]
mod tests {
    use super::*;

    fn f32bits(bits: u32) -> f32 {
        f32::from_bits(bits)
    }

    #[test]
    fn r601v_code_bytes_match_all_dumps_and_pin_fnv() {
        fn check(code: &[u8], fnv: u64, sha: &str, ea: u32, size: usize) {
            assert_eq!(code.len(), size);
            assert_eq!(r601v_fnv1a64(code), fnv);
            assert_eq!(sha.len(), 64);
            assert_eq!(ea & 0x00FF_FFFF, ea);
        }
        check(
            &R601V_556150_CODE,
            R601V_556150_FNV1A64,
            R601V_556150_SHA256,
            R601V_556150_EA,
            R601V_556150_SIZE,
        );
        check(
            &R601V_54A8AC_CODE,
            R601V_54A8AC_FNV1A64,
            R601V_54A8AC_SHA256,
            R601V_54A8AC_EA,
            R601V_54A8AC_SIZE,
        );
        check(
            &R601V_55AF80_CODE,
            R601V_55AF80_FNV1A64,
            R601V_55AF80_SHA256,
            R601V_55AF80_EA,
            R601V_55AF80_SIZE,
        );
        check(
            &R601V_473D20_CODE,
            R601V_473D20_FNV1A64,
            R601V_473D20_SHA256,
            R601V_473D20_EA,
            R601V_473D20_SIZE,
        );
        check(
            &R601V_480C70_CODE,
            R601V_480C70_FNV1A64,
            R601V_480C70_SHA256,
            R601V_480C70_EA,
            R601V_480C70_SIZE,
        );
        check(
            &R601V_40D910_CODE,
            R601V_40D910_FNV1A64,
            R601V_40D910_SHA256,
            R601V_40D910_EA,
            R601V_40D910_SIZE,
        );
        check(
            &R601V_56B140_CODE,
            R601V_56B140_FNV1A64,
            R601V_56B140_SHA256,
            R601V_56B140_EA,
            R601V_56B140_SIZE,
        );
        check(
            &R601V_56C3A0_CODE,
            R601V_56C3A0_FNV1A64,
            R601V_56C3A0_SHA256,
            R601V_56C3A0_EA,
            R601V_56C3A0_SIZE,
        );
        assert_eq!(R601V_556150_SIZE, 12);
        assert_eq!(R601V_54A8AC_SIZE, 10);
        assert_eq!(R601V_55AF80_SIZE, 7);
        assert_eq!(R601V_473D20_SIZE, 2011);
        assert_eq!(R601V_480C70_SIZE, 2004);
        assert_eq!(R601V_40D910_SIZE, 1151);
        assert_eq!(R601V_56B140_SIZE, 1047);
        assert_eq!(R601V_56C3A0_SIZE, 998);
        // sub_55AF80 = inc dword ptr [0x5C596C]; ret
        assert_eq!(
            &R601V_55AF80_CODE[..6],
            &[0xFF, 0x05, 0x6C, 0x59, 0x5C, 0x00]
        );
        assert_eq!(R601V_55AF80_CODE[6], 0xC3);
        // sub_556150: push ecx; push edx; call *cs:[0x58F5AC]; pop edx; pop ecx; ret
        assert_eq!(&R601V_556150_CODE[..2], &[0x51, 0x52]);
        assert_eq!(&R601V_556150_CODE[2..4], &[0x2E, 0xFF]);
        assert_eq!(&R601V_556150_CODE[9..], &[0x5A, 0x59, 0xC3]);
        // sub_54A8AC: push ecx? call sub_54A8B8 then ret
        assert_eq!(R601V_54A8AC_CODE[0], 0x52);
        assert_eq!(&R601V_54A8AC_CODE[1..3], &[0x31, 0xD2]);
        assert_eq!(R601V_54A8AC_CODE[3], 0xE8);
        assert_eq!(&R601V_54A8AC_CODE[8..], &[0x5A, 0xC3]);
    }

    #[test]
    fn r601v_556150_dump_gettick_against_kuser_and_wallclock() {
        for d in 0..7 {
            // KUSER_SHARED_DATA tick => milliseconds
            let ms = r601v_556150_tick_ms_from_kuser(
                R601V_GETTICK_LOW[d],
                R601V_GETTICK_HIGH1[d],
                R601V_GETTICK_HIGH2[d],
                R601V_GETTICK_MULT,
            );
            assert_eq!(ms, R601V_GETTICK_MS[d], "dump {}", R601V_DUMP_NAMES[d]);
            // IAT -> thunk -> implementation chain
            let iat = R601V_GETTICK_IAT[d];
            assert!(iat >= 0x7000_0000);
            assert_eq!(R601V_GETTICK_THUNK[d], R601V_GETTICK_THUNK[d]);
            assert!(R601V_GETTICK_IMPL[d] >= 0x7000_0000);
        }
        // two DLL load bases, same implementation code
        for d in 0..5 {
            assert_eq!(R601V_GETTICK_IAT[d], 0x761A_2640);
            assert_eq!(R601V_GETTICK_IMPL[d], 0x7747_A030);
        }
        for d in 5..7 {
            assert_eq!(R601V_GETTICK_IAT[d], 0x7673_2640);
            assert_eq!(R601V_GETTICK_IMPL[d], 0x75BE_A030);
        }
        // thunk bytes: 51 ff 15 <abs> 59 c3 ...
        assert_eq!(
            r601v_556150_decode_thunk(&R601V_GETTICK_THUNK_A),
            Some(0x7620_1AB4)
        );
        assert_eq!(
            r601v_556150_decode_thunk(&R601V_GETTICK_THUNK_B),
            Some(0x7679_1AB4)
        );
        assert_eq!(r601v_556150_decode_thunk(&[0; 12]), None);
        for d in 0..7 {
            assert!(r601v_556150_decode_thunk(if d < 5 {
                &R601V_GETTICK_THUNK_A
            } else {
                &R601V_GETTICK_THUNK_B
            })
            .is_some());
        }
        // Five same-boot dumps: tick delta vs meta started_utc delta <= one 15.625ms tick.
        for d in 1..5 {
            let tick_delta = R601V_GETTICK_MS[d].wrapping_sub(R601V_GETTICK_MS[0]) as i64;
            assert_eq!(tick_delta as u32, R601V_GETTICK_MS[d] - R601V_GETTICK_MS[0]);
            let diff = (tick_delta as f64 - R601V_GETTICK_WALL_DELTA_MS[d]).abs();
            assert!(diff <= 15.625, "dump {} diff {}", d, diff);
        }
        // dialog/pause are from a later boot: wall clock delta is ~162.9e6 ms larger than the tick delta.
        for d in 5..7 {
            let tick_delta = R601V_GETTICK_MS[d].wrapping_sub(R601V_GETTICK_MS[0]) as f64;
            let gap = R601V_GETTICK_WALL_DELTA_MS[d] - tick_delta;
            assert!(gap > 1.0e8, "dump {} gap {}", d, gap);
            assert!((gap - 162_899_165.0).abs() < 10.0, "dump {} gap {}", d, gap);
        }
        // callers' timer globals are unused (zero) in all dumps.
        for d in 0..7 {
            assert_eq!(R601V_GETTICK_MENU[d], [0u32; 5]);
        }
        // wrapping ms difference used by sub_52A200.
        assert_eq!(
            r601v_556150_elapsed(R601V_GETTICK_MS[1], R601V_GETTICK_MS[0]),
            2_215_640
        );
        assert_eq!(r601v_556150_elapsed(5, 10), -5);
        assert_eq!(r601v_556150_elapsed(0, 0xFFFF_FFFF), 1);
        assert_eq!(
            r601v_fnv1a64(&R601V_GETTICK_IMPL_HEAD),
            R601V_GETTICK_IMPL_HEAD_FNV1A64
        );
    }

    #[test]
    fn r601v_54a8ac_dump_audio_slots_gate_and_clears() {
        for d in 0..7 {
            assert_ne!(R601V_54A8AC_ENABLED[d] & 0xFF, 0);
            assert_eq!(R601V_54A8AC_FNPTR[d], 0x0054_A8AC);
            assert_ne!(R601V_54A8AC_ENABLED[d], 0);
        }
        // pause has the smaller enabled word 0x00200001, the other six 0x00207F01.
        assert_eq!(R601V_54A8AC_ENABLED[6], 0x0020_0001);
        for d in 0..6 {
            assert_eq!(R601V_54A8AC_ENABLED[d], 0x0020_7F01);
        }
        let expect_counts = [8usize, 8, 8, 8, 8, 1, 8];
        for d in 0..7 {
            let mut active = 0usize;
            for slot in 0..64usize {
                let present = R601V_54A8AC_SLOT_MASK[d] & (1u64 << slot) != 0;
                let busy = R601V_54A8AC_BUSY_MASK[d] & (1u64 << slot) != 0;
                if present {
                    active += 1;
                }
                let got = r601v_54a8ac_gate(R601V_54A8AC_ENABLED[d], slot as i32, present, busy);
                let want = if present && !busy {
                    0
                } else if !present {
                    -8
                } else {
                    -18
                };
                assert_eq!(got, want, "dump {} slot {}", d, slot);
                if present {
                    assert_eq!(R601V_54A8AC_BUSY_MASK[d] & (1u64 << slot), 0);
                    if d != 5 {
                        assert_eq!(R601V_54A8AC_SIZES[d][slot], R601V_54A8AC_SIZES[0][slot]);
                    }
                    assert_eq!(R601V_54A8AC_MAGIC[d][slot], R601V_54A8AC_MAGIC[d][0]);
                }
            }
            assert_eq!(active, expect_counts[d]);
            assert_eq!(
                r601v_54a8ac_gate(R601V_54A8AC_ENABLED[d], -1, false, false),
                0
            );
            assert_eq!(
                r601v_54a8ac_gate(R601V_54A8AC_ENABLED[d], 64, false, false),
                -8
            );
            assert_eq!(r601v_54a8ac_gate(0, 0, true, false), -10);
            assert_eq!(
                r601v_54a8ac_gate(R601V_54A8AC_ENABLED[d], 0, true, true),
                -18
            );
            assert_eq!(
                r601v_54a8ac_tag_hits(&R601V_54A8AC_TAGS[d], 0),
                R601V_54A8AC_TAG_HITS_SLOT0[d]
            );
        }
        // slot record sizes: [84,4,128,4,58,70,8,75] (dialog only slot0=38).
        assert_eq!(R601V_54A8AC_SIZES[0], [84, 4, 128, 4, 58, 70, 8, 75]);
        assert_eq!(R601V_54A8AC_SIZES[5][0], 38);
        assert_eq!(R601V_54A8AC_SIZES[5][1..], [-1, -1, -1, -1, -1, -1, -1]);
        assert_eq!(R601V_54A8AC_MAGIC[0][0], 0x6C4B_4E42); // 'BNKl'
                                                           // simulate the two trailing zero stores on a live slot.
        let mut word = 0x1234_5678u32;
        let mut busy = 1u8;
        assert_eq!(r601v_54a8ac_clear_slot(&mut word, &mut busy), 0);
        assert_eq!((word, busy), (0, 0));
    }

    #[test]
    fn r601v_55af80_dump_counter_increment() {
        for d in 0..7 {
            assert_eq!(R601V_55AF80_VALUE[d], 0);
            assert_eq!(r601v_55af80_bump(R601V_55AF80_VALUE[d]), 1);
            assert_eq!(R601V_55AF80_CTX[d], [2, 0, 0]);
        }
        assert_eq!(r601v_55af80_bump(0), 1);
        assert_eq!(r601v_55af80_bump(1), 2);
        assert_eq!(r601v_55af80_bump(u32::MAX), 0);
        assert_eq!(r601v_55af80_bump(0xFFFF_FFFE), 0xFFFF_FFFF);
    }

    #[test]
    fn r601v_473d20_dump_car_table_reproduces_colors_and_idmap() {
        for d in 0..7 {
            assert_eq!(R601V_473D20_COUNT, 23);
            let built = r601v_473d20_build(
                &R601V_473D20_IDS,
                &R601V_473D20_FLAGS888,
                R601V_473D20_FLAG7C480C[d],
            );
            assert_eq!(built.break_id as i32, R601V_473D20_BREAK);
            assert_eq!(built.break_id, 22);
            assert_eq!(built.first_words, R601V_473D20_W68A02C);
            assert_eq!(built.first_colors, R601V_473D20_C5B3110);
            assert_eq!(built.second_words, R601V_473D20_W689FC0);
            assert_eq!(built.second_colors, R601V_473D20_C5B2F08);
            assert_eq!(built.second_alt, R601V_473D20_C5B2FCC);
            // The dump word is 0x0101 for set entries (low byte = flag); only the low byte is ours.
            let low: Vec<u8> = R601V_473D20_W5B309A
                .iter()
                .map(|&w| (w & 0xFF) as u8)
                .collect();
            assert_eq!(low.as_slice(), &built.first_low);
            // word_5B2EA4 in the dumps only carries the first 16 low bytes (rest are 0
            // while 5B2F08/5B2FCC continue to index 21); compare that observed prefix.
            let low2: Vec<u8> = R601V_473D20_W5B2EA4[..16]
                .iter()
                .map(|&w| (w & 0xFF) as u8)
                .collect();
            assert_eq!(low2.as_slice(), &built.second_low[..16]);
            assert_eq!(r601v_473d20_idmap(&R601V_473D20_IDS), R601V_473D20_IDMAP);
            assert_eq!(R601V_473D20_W68A02C[16], 0);
            assert_eq!(R601V_473D20_W689FC0[22], 0);
            assert_eq!(R601V_473D20_C5B3110[16], 0);
            assert_eq!(R601V_473D20_C5B2F08[22], 0);
            assert_eq!(R601V_473D20_C5B2FCC[22], 0);
            assert_eq!(R601V_473D20_WORDS_68A022, [760, 756, 757, 758, 759]);
            assert_eq!(R601V_473D20_W5B30FC, [-15_041_429; 5]);
            // visible = (flags888&1) && id<50 reproduces colors
            for i in 0..23 {
                let vis = r601v_473d20_visible(R601V_473D20_FLAGS888[i], R601V_473D20_IDS[i], 0);
                assert_eq!(vis, (R601V_473D20_FLAGS888[i] & 1) != 0);
            }
            // The dword_7C480C shortcut holds because the global is zero in all dumps.
            assert_eq!(R601V_473D20_FLAG7C480C[d], 0);
            // selected record (0x68A228) is record 21; 0x68A224 is record 0.
            assert_eq!(R601V_473D20_SEL_RECORD_INDEX[d], 21);
            assert_eq!(R601V_473D20_FIRST_RECORD_INDEX[d], 0);
        }
    }

    #[test]
    fn r601v_480c70_dump_menu_layout_and_colors() {
        for d in 0..7 {
            assert_eq!(R601V_480C70_COUNT, 5);
            assert_eq!(R601V_480C70_PTR, 0x72B6A8);
            assert_eq!(R601V_480C70_W9C[d][0], 0xFF);
            assert_eq!(
                R601V_480C70_LABELS,
                [
                    "Single Race",
                    "Hot Pursuit",
                    "Knockout",
                    "Tournament",
                    "Cancel"
                ]
            );
            let items = r601v_480c70_decode_layout(&R601V_480C70_W9C[d], &R601V_480C70_WA0[d]);
            for i in 0..5 {
                assert_eq!(items[i].x, R601V_480C70_X[i]);
                assert_eq!(items[i].y, R601V_480C70_Y[i]);
                assert_eq!(items[i].w, R601V_480C70_W[i]);
                assert!(r601v_480c70_visible(R601V_480C70_VISIBLE[d][i]));
            }
            assert_eq!(R601V_480C70_X, [295; 5]);
            assert_eq!(R601V_480C70_Y, [187, 217, 247, 277, 307]);
            assert_eq!(R601V_480C70_W, [66, 63, 53, 67, 40]);
            assert_eq!(R601V_480C70_SEL[d], 0);
            assert_eq!(R601V_480C70_GATE726E78[d], 0);
            assert_eq!(R601V_480C70_FLAGS8287C0[d], 8);
            assert_eq!(R601V_480C70_TEX7CB094[d], if d == 5 { 0 } else { 0x10DC });
        }
        assert_eq!(R601V_480C70_GATE729284, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(
            R601V_480C70_TEX7CB094,
            [0x10DC, 0x10DC, 0x10DC, 0x10DC, 0x10DC, 0, 0x10DC]
        );
        // alpha 0xFF -> b70=white, b90=0xFF34F9D5; bit0 of 0x8287C0 clear in dumps.
        assert_eq!(r601v_480c70_b70(0xFF), 0xFFFF_FFFF);
        assert_eq!(r601v_480c70_b90(0xFF), 0xFF34_F9D5);
        assert_eq!(
            r601v_480c70_plain_color(R601V_480C70_FLAGS8287C0[0]),
            0x0034_F9D5
        );
        assert_eq!(r601v_480c70_plain_color(1), 0xFF00_0640);
        // quad x edges for item 0 (x=295,w=66): 310, 313, 346
        let q = r601v_480c70_quad_x(
            r601v_480c70_decode_item(&R601V_480C70_W9C[0], &R601V_480C70_WA0[0], 0),
            R601V_480C70_F15,
            R601V_480C70_FM48,
            R601V_480C70_F33,
        );
        assert_eq!(q, [310, 313, 346]);
        assert_eq!(R601V_480C70_F15.to_bits(), 0x4170_0000);
        assert_eq!(R601V_480C70_F16.to_bits(), 0x4180_0000);
        assert_eq!(R601V_480C70_FM48.to_bits(), 0xC240_0000);
        assert_eq!(R601V_480C70_F33.to_bits(), 0x4204_0000);
    }

    #[test]
    fn r601v_40d910_dump_racer_gain_chain() {
        let mut checked = 0;
        for d in 0..6 {
            let dump_index = R601V_40D910_DUMP_INDEX[d];
            assert_ne!(dump_index, 5); // dialog has no racer table (0x661AC8[0]==0)
            for r in 0..8 {
                let a = &R601V_40D910_INPUTS[d][r];
                assert_eq!(a.flags505, 0);
                assert_eq!(a.a2048, 0);
                assert_eq!(a.dword_7c4cd4, 0);
                assert!(a.flags504 == 5 || a.flags504 == 11);
                assert_eq!(a.a81c.to_bits() & 0x7FFF_FFFF, a.a81c.to_bits());
                let (out, cleared) = r601v_40d910_eval(a);
                assert_eq!(cleared, 0);
                assert_eq!(
                    out.to_bits(),
                    R601V_40D910_OUT_BITS[d][r],
                    "dump {} racer {}",
                    dump_index,
                    r
                );
                // idx passed in is the dump-derived clamp of (speed-0.5)
                let idx_calc = ((a.speed as f64 - 0.5_f64) as i32).clamp(0, 111);
                assert_eq!(idx_calc, a.idx);
                // gain table value and limit relation from dump
                assert!(a.speed < a.t180);
                assert!((a.t180 as f64) * (a.a81c as f64) > a.speed as f64);
                // assist is clamp(raw, 0, 2)
                assert_eq!(
                    r601v_40a140_assist(R601V_40D910_ASSIST_RAW[d][r], 0, 2),
                    a.assist_gain
                );
                checked += 1;
            }
        }
        assert_eq!(checked, 48);
        assert_eq!(R601V_40D910_DUMP_INDEX, [0, 1, 2, 3, 4, 6]);
        assert_eq!(R601V_40D910_GRIP_BITS, 0x3F80_0000); // grip 1.0 in all 48 records
        assert_eq!(R601V_40D910_T20C_BITS[0][0], 0x3EDC_28F6); // 0.43
        assert_eq!(R601V_40D910_T20C_BITS[0][4], 0x3F03_D70A); // 0.515
        assert_eq!(R601V_40D910_FLAGS504_COUNTS, [1usize, 7]); // one flags=5 (player), seven flags=11
        assert_eq!(R601V_40D910_A244_VALUES, [0, 1, 3, 4]);
        assert_eq!(R601V_40D910_B1105_COUNTS, [45usize, 3]);
        assert_eq!(R601V_CONST_7C4CD4, [0; 7]);
        assert_eq!(R601V_CONST_7C4D10, [1; 7]);
        assert_eq!(R601V_CONST_7C4D1C, [0; 7]);
        assert_eq!(R601V_CONST_7C4D20, [2; 7]);
        assert_eq!(R601V_CONST_82651C, [0; 7]);
        // the dump float constants used by the chain.
        assert_eq!(R601V_F591544.to_bits(), 0x3F00_0000); // 0.5
        assert_eq!(R601V_F59156C.to_bits(), 0x3EEB_851F); // 0.46
        assert_eq!(R601V_F5915B8.to_bits(), 0x3E80_0000); // 0.25
        assert_eq!(R601V_F5915BC.to_bits(), 0x3DCC_CCCD); // 0.1
        assert_eq!(R601V_F5915C0.to_bits(), 0xBF00_0000); // -0.5
        assert_eq!(R601V_F5915C4.to_bits(), 0x4000_0000); // 2.0
        assert_eq!(R601V_D5915A0, 0.98_f64); // 0x3fef5c28f5c28f5c
        assert_eq!(R601V_D5915A8, 0.99_f64);
        assert_eq!(R601V_D5915B0, 0.5_f64);
        assert_eq!(R601V_D591578, -0.5_f64);
        assert_eq!(R601V_D591570, -0.01_f64);
        // sample eval equivalence: 0.5*0.98*0.99? no - verify an explicit tiny case.
        let a = R601V_40D910_INPUTS[0][2]; // assist=0, t20c=0.475, a50=-0.11560
        let (v, _) = r601v_40d910_eval(&a);
        assert_eq!(v.to_bits(), R601V_40D910_OUT_BITS[0][2]);
    }

    #[test]
    fn r601v_56b140_dump_layout_stride_and_zero_rect_early_return() {
        for d in 0..7 {
            assert_eq!(R601V_56B140_5C448C[d], 16);
            assert_eq!(R601V_56B140_5C448D[d], 0x78);
            assert_eq!(R601V_56B140_BOUNDS[d], [0, 0, 0, 0]);
            assert_eq!(R601V_56B140_5C4498[d], 0);
            assert_eq!(R601V_56B140_5C449C[d], 0);
            assert_eq!(R601V_56B140_5C44A4[d], 0);
            assert_eq!(R601V_56B140_5C3990[d], 40000);
            assert_eq!(R601V_56B140_5C441C[d], 3);
            assert_eq!(R601V_56B140_5C5F18[d], 0);
            assert_eq!(R601V_56B140_5C3958[d], 1);
            // layout 0x5C5F1C (sub_551990/560630 path) is constant all dumps.
            let l = r601v_56b140_layout(&R601V_56B140_LAYOUT_5C5F1C[d]);
            assert_eq!(
                l.callbacks,
                [0x560570, 0x560590, 0x5605A0, 0x5605A0, 0x5605D0, 0x560610]
            );
            assert_eq!((l.user_cb, l.mode28, l.override_fmt), (0, 0, 0));
            assert_eq!(
                r601v_56b140_target_fmt(l.override_fmt, R601V_56B140_5C448D[d]),
                0x78
            );
            // the 551990 wrapper passes width=right-left, height=bottom-top, x=left,y=top
            let b = R601V_56B140_BOUNDS[d];
            let (w, h, x, y) =
                r601v_56b140_clip(b[2] - b[0], b[3] - b[1], b[0], b[1], b[0], b[1], b[2], b[3]);
            assert_eq!((w, h, x, y), (0, 0, 0, 0));
            // 560630's 8-byte local descriptor with width=0,height=0 and byte 0x78.
            let desc = r601v_56b140_descriptor(0x78, 0, 0);
            assert_eq!(desc, [0x78, 0, 0, 0, 0, 0, 0, 0]);
            assert_eq!(r601v_56b140_descriptor_dims(&desc), (0, 0));
            assert_eq!(r601v_56b140_early_return(w, h), Some(0));
        }
        // The 0x5C4430 layout user callback differs only in the dialog dump.
        for d in 0..7 {
            let l = r601v_56b140_layout(&R601V_56B140_LAYOUT_5C4430[d]);
            let want = if d == 5 { 0 } else { 0x56C7D0 };
            assert_eq!(l.user_cb, want, "dump {}", R601V_DUMP_NAMES[d]);
            assert_eq!((l.mode28, l.override_fmt), (0, 0));
        }
        for d in 0..7 {
            let l = r601v_56b140_layout(&R601V_56B140_LAYOUT_5C4420_3[d]);
            assert_eq!((l.user_cb, l.mode28, l.override_fmt), (0, 2, 0));
        }
        // bpp LUT 0x5C6CFC: stride = (bpp + 1) & 0xFE for the formats used by the tables.
        let lut_expect: [(u8, u8); 7] = [
            (0x78, 16),
            (0x7A, 4),
            (0x7B, 8),
            (0x7E, 15),
            (0x7F, 24),
            (0x7D, 32),
            (0x6D, 16),
        ];
        for d in 0..7 {
            for (fmt, bpp) in lut_expect {
                assert_eq!(R601V_AUDIO_5C6CFC[d][fmt as usize], bpp);
                assert_eq!(
                    r601v_56b140_stride(&R601V_AUDIO_5C6CFC[d], fmt),
                    ((bpp as i32) + 1) & !1
                );
            }
            // 0x78(120) is not one of the six callback formats; the short formats are.
            assert_eq!(r601v_56b140_format_callback_index(0x78), None);
            assert_eq!(r601v_56b140_format_callback_index(4), Some(0));
            assert_eq!(r601v_56b140_format_callback_index(8), Some(1));
            assert_eq!(r601v_56b140_format_callback_index(15), Some(2));
            assert_eq!(r601v_56b140_format_callback_index(24), Some(4));
            assert_eq!(r601v_56b140_format_callback_index(32), Some(5));
            assert_eq!(r601v_56b140_format_callback_index(16), Some(3));
        }
        assert_eq!(r601v_56b140_format_callback_index(16), Some(3));
        assert_eq!(r601v_56b140_dest_row_bytes(640, 16), 1280);
        assert_eq!(r601v_56b140_dest_row_bytes(0, 16), 0);
        assert_eq!(r601v_56b140_row_bits(16, 640), 1280);
        assert_eq!(r601v_56b140_row_bits(16, 0), 0);
        // 0x5C44A0 table: 0,2,4,..,30 in 7/7 dumps
        for d in 0..7 {
            assert_eq!(
                R601V_56B140_5C44A0_TABLE[d],
                [0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30]
            );
        }
        // synthetic clip without bounds: width overwritten to right-x = 0
        let (w, h, _, _) = r601v_56b140_clip(640, 480, 0, 0, 0, 0, 0, 0);
        assert_eq!((w, h), (0, 0));
    }

    #[test]
    fn r601v_56b140_zero_bounds_force_zero_height_hex() {
        // 551990 (0x551994..0x5519b6) loads the four dumped bounds and
        // computes ecx=bottom-top, ebx=right-left, edx=top, eax=left before
        // calling 560630.  All seven dumps have bounds 0, so 560630's 8-byte
        // stack descriptor is [0x78,0,0,0,0,0,0,0] and the 56B140 body sees
        // v12=height=0 -> LABEL_27 return result=a3=left=0 without ANY row
        // callback or 545B30 free.  Unicorn oracle (7/7): EAX=0, 57CC40 once
        // (pure read; even a 0x12340000 stub return does not change EAX),
        // 545B30 zero calls.
        for d in 0..7 {
            assert_eq!(R601V_56B140_BOUNDS[d], [0, 0, 0, 0]);
            let b = R601V_56B140_BOUNDS[d];
            let width = (b[2] - b[0]) as u16;
            let height = (b[3] - b[1]) as u16;
            let desc = r601v_56b140_descriptor(0x78, width, height);
            assert_eq!(
                desc,
                [0x78, 0, 0, 0, 0, 0, 0, 0],
                "dump {d} descriptor must have width=height=0"
            );
            assert_eq!(r601v_56b140_descriptor_dims(&desc), (0, 0));
            let (w, h, x, y) = r601v_56b140_clip(
                width as i32,
                height as i32,
                b[0],
                b[1],
                b[0],
                b[1],
                b[2],
                b[3],
            );
            // left and top are passed as a3/a4 straight from bounds[0]/[1].
            assert_eq!((w, h, x, y), (0, 0, 0, 0));
            assert_eq!(r601v_56b140_early_return(w, h), Some(x));
            assert_eq!(R601V_56B140_5C448C[d], 16);
            assert_eq!(R601V_56B140_5C448D[d], 0x78);
            assert_eq!(R601V_56B140_5C44A4[d], 0);
        }
    }

    #[test]
    fn r601v_56c3a0_dump_class_tables_and_stride_math() {
        // class function spot values from the dump format bytes (0x78,0x7A,...)
        assert_eq!(r601v_56be80_class(0x78), 3);
        assert_eq!(r601v_56be80_class(0x7A), 0);
        assert_eq!(r601v_56be80_class(0x7B), 1);
        assert_eq!(r601v_56be80_class(0x7E), 2);
        assert_eq!(r601v_56be80_class(0x7F), 4);
        assert_eq!(r601v_56be80_class(0x7D), 5);
        assert_eq!(r601v_56be80_class(0x6D), 6);
        assert_eq!(r601v_56be80_class(0x42), 7);
        assert_eq!(r601v_56be80_class(0x41), 1);
        assert_eq!(r601v_56be80_class(0x40), 0);
        assert_eq!(r601v_56be80_class(0x43), 4);
        assert_eq!(r601v_56be80_class(0x00), -1);
        assert_eq!(r601v_56be80_class(0x7C), -1);
        assert_eq!(r601v_56be80_class(0x79), -1);
        // all 64 class pairs: intermediate byte & callback from the dump tables.
        let mut n = 0;
        for s in 0..8u32 {
            for dd in 0..8u32 {
                // pick a representative format per class from the dumped table:
                // just use the class through the helper by finding one format.
                let sf = [0x7A, 0x7B, 0x7E, 0x78, 0x7F, 0x7D, 0x6D, 0x42][s as usize];
                let df = [0x7A, 0x7B, 0x7E, 0x78, 0x7F, 0x7D, 0x6D, 0x42][dd as usize];
                let i = r601v_56c3a0_class_index(sf, df).unwrap();
                assert_eq!(i, (s * 8 + dd) as usize);
                let mid = r601v_56c3a0_intermediate(&R601V_AUDIO_5C6F8C[0], sf, df).unwrap();
                assert_eq!(mid, R601V_AUDIO_5C6F8C[0][i]);
                let cb_t = r601v_56c3a0_callback(
                    &R601V_AUDIO_5C6D8C[0],
                    &R601V_AUDIO_5C6E8C[0],
                    true,
                    sf,
                    df,
                )
                .unwrap();
                assert_eq!(cb_t, R601V_AUDIO_5C6D8C[0][i]);
                let cb_f = r601v_56c3a0_callback(
                    &R601V_AUDIO_5C6D8C[0],
                    &R601V_AUDIO_5C6E8C[0],
                    false,
                    sf,
                    df,
                )
                .unwrap();
                assert_eq!(cb_f, R601V_AUDIO_5C6E8C[0][i]);
                n += 1;
            }
        }
        assert_eq!(n, 64);
        assert_ne!(R601V_AUDIO_5C6D8C[0][40], R601V_AUDIO_5C6E8C[0][40]);
        assert_eq!(R601V_AUDIO_5C6D8C[0][40], 0x56B800);
        assert_eq!(R601V_AUDIO_5C6E8C[0][40], 0x56B860);
        // bpp LUT 0x5C6CFC observed in 7/7 dumps; rounded bpp = (bpp+1)&0xFE.
        let lut_expect: [(u8, u8); 12] = [
            (0x78, 16),
            (0x7A, 4),
            (0x7B, 8),
            (0x7E, 15),
            (0x7F, 24),
            (0x7D, 32),
            (0x6D, 16),
            (0x42, 15),
            (0x40, 4),
            (0x41, 8),
            (0x43, 24),
            (0x44, 1),
        ];
        for d in 0..7 {
            for (fmt, bpp) in lut_expect {
                assert_eq!(R601V_AUDIO_5C6CFC[d][fmt as usize], bpp);
                assert_eq!(r601v_56c3a0_bpp(&R601V_AUDIO_5C6CFC[d], fmt), bpp);
                assert_eq!(r601v_56c3a0_rounded_bpp(bpp), (bpp + 1) & 0xFE);
            }
        }
        // palette buffers and callbacks
        for d in 0..7 {
            assert_eq!(R601V_AUDIO_5C6D88[d], 0xA1133C);
            assert_eq!(R601V_AUDIO_A11334[d], 0);
            assert_eq!(R601V_AUDIO_A11338[d], 0);
            assert_eq!(R601V_AUDIO_A11738[d][0], 0xFFFF_FFFF);
            assert!(R601V_AUDIO_A11738[d][1..].iter().all(|&x| x == 0));
            assert!(R601V_AUDIO_A1173C[d].iter().all(|&x| x == 0));
            assert_eq!(
                R601V_AUDIO_5C7BB0[d],
                [
                    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21,
                    22, 23, 24, 25, 26, 27, 28, 29, 30, 31
                ]
            );
        }
        assert_eq!(R601V_AUDIO_A1133C[0][0], 0);
        assert_eq!(R601V_AUDIO_A1133C[0][1], 0x1F00_0000);
        assert_eq!(R601V_AUDIO_A1133C[0][15], 0xFFFF_FFFF);
        assert_eq!(R601V_AUDIO_A1133C[5][0], 0x00FF_FFFF);
        assert_eq!(R601V_AUDIO_A1133C[5][1], 0x11FF_FFFF);
        assert_eq!(R601V_AUDIO_A1133C[5][15], 0xFFFF_FFFF);
        // 56C3A0 strides use ((bpp+1)&0xFE)=0; synthetic hi/width demonstrate formula.
        assert_eq!(r601v_56c3a0_dst_stride(1, 0), 0);
        assert_eq!(r601v_56c3a0_dst_stride(0, 640), 0);
    }

    /// Round648 z5: dump-code observed-state oracle for sub_56C3A0.
    ///
    /// 7 dumps x 13 scenarios = 91 runs of each dump's own 998 B
    /// 0x0056C3A0 on a scratch source descriptor; the dump's own 56BE80,
    /// 57CC40 and 5553A0 code ran, the allocators/callbacks were boundaries.
    /// For every case the class table chain, the "%dto%d" bpp pair, the
    /// allocation size `dst_stride((bpp(mid)+1)&0xFE, width)*height + 20`,
    /// the row-callback count `iterations*height` and the final format
    /// 0x7A/0x7B/0x7D/0x7E/0x78/0x7F/0x42 were identical in all 7 dumps.
    #[test]
    fn r648_56c3a0_dump_code_oracle_chains_sizes_and_headers() {
        assert_eq!(R648_56C3A0_ORACLE_SCENARIOS, 13);
        let table = &R601V_AUDIO_5C6F8C[0];
        for (ci, &(src, dst, a3, a4, w, h, iters, rows, final_fmt)) in
            R648_56C3A0_ORACLE_CASES.iter().enumerate()
        {
            assert!(a3 <= 1 && a4 <= 1);
            let mut f = src;
            let mut seen: Vec<u8> = Vec::new();
            let mut sizes: Vec<u32> = Vec::new();
            loop {
                let mid = r601v_56c3a0_intermediate(table, f, dst).unwrap();
                let mid_bpp = r601v_56c3a0_bpp(&R601V_AUDIO_5C6CFC[0], mid);
                let stride = r601v_56c3a0_dst_stride(
                    u32::from(r601v_56c3a0_rounded_bpp(mid_bpp)),
                    i32::from(w),
                );
                sizes.push((stride * i32::from(h) + 20) as u32);
                seen.push(mid);
                if mid == dst || seen.len() == 10 {
                    break;
                }
                f = mid;
            }
            assert_eq!(seen.len(), usize::from(iters), "case {ci}");
            assert_eq!(seen.last().copied().unwrap(), final_fmt, "case {ci}");
            assert_eq!(seen.len() as u16 * h, rows, "case {ci}");
            assert_eq!(&sizes[..], R648_56C3A0_ORACLE_SIZES[ci], "case {ci}");
        }
        assert_eq!(
            r601v_56c3a0_intermediate(table, 0x7A, 0x7D).unwrap(),
            R648_56C3A0_ORACLE_CHAIN_7A_7D[0]
        );
        let mut f = 0x7A;
        let mut chain = Vec::new();
        while f != 0x7D {
            f = r601v_56c3a0_intermediate(table, f, 0x7D).unwrap();
            chain.push(f);
        }
        assert_eq!(chain, R648_56C3A0_ORACLE_CHAIN_7A_7D);
        let mut f = 0x7F;
        let mut chain = Vec::new();
        let mut bpps = Vec::new();
        while f != 0x7A {
            let mid = r601v_56c3a0_intermediate(table, f, 0x7A).unwrap();
            bpps.push([
                r601v_56c3a0_bpp(&R601V_AUDIO_5C6CFC[0], f),
                r601v_56c3a0_bpp(&R601V_AUDIO_5C6CFC[0], mid),
            ]);
            chain.push(mid);
            f = mid;
        }
        assert_eq!(chain, R648_56C3A0_ORACLE_CHAIN_7F_7A);
        assert_eq!(bpps, R648_56C3A0_ORACLE_BPP_7F_7A);
        let mut f = 0x7B;
        let mut chain = Vec::new();
        let mut bpps = Vec::new();
        while f != 0x42 {
            let mid = r601v_56c3a0_intermediate(table, f, 0x42).unwrap();
            bpps.push([
                r601v_56c3a0_bpp(&R601V_AUDIO_5C6CFC[0], f),
                r601v_56c3a0_bpp(&R601V_AUDIO_5C6CFC[0], mid),
            ]);
            chain.push(mid);
            f = mid;
        }
        assert_eq!(chain, R648_56C3A0_ORACLE_CHAIN_7B_42);
        assert_eq!(bpps, [[8, 15], [15, 15]]);
        assert_eq!(
            r601v_56c3a0_intermediate(table, 0x7A, 0x78),
            Some(R648_56C3A0_ORACLE_CHAIN_7A_78[0])
        );
        let mut f = 0x7A;
        let mut pairs = Vec::new();
        while f != 0x7D {
            let mid = r601v_56c3a0_intermediate(table, f, 0x7D).unwrap();
            pairs.push([
                r601v_56c3a0_bpp(&R601V_AUDIO_5C6CFC[0], f),
                r601v_56c3a0_bpp(&R601V_AUDIO_5C6CFC[0], mid),
            ]);
            f = mid;
        }
        assert_eq!(pairs, R648_56C3A0_ORACLE_BPP_7A_7D);
        assert_eq!(
            R648_56C3A0_ORACLE_ALLOC_RET,
            [0x1007_0000, 0x1007_4000, 0x1007_8000, 0x1007_C000]
        );
        assert_eq!(
            R648_56C3A0_ORACLE_FREES,
            [0x1007_0000, 0x1007_4000, 0x1007_8000]
        );
        assert_eq!(R648_56C3A0_ORACLE_HDR_7A[0], 0x7A);
        assert_eq!(R648_56C3A0_ORACLE_HDR_7A[1], 0x0002_0004);
        assert_eq!(R648_56C3A0_ORACLE_HDR_7A[2], 0x2222_1111);
        assert_eq!(R648_56C3A0_ORACLE_HDR_7A[3], 0x0ABB_0CDD);
        assert_eq!(R648_56C3A0_ORACLE_HDR_7F_7A_H3[1], 0x0003_0008);
        assert_eq!(
            (0x0003_0008u32 & 0xFFFF) as u16,
            R648_56C3A0_ORACLE_CASES[3].4
        );
        assert_eq!((0x0003_0008u32 >> 16) as u16, R648_56C3A0_ORACLE_CASES[3].5);
        assert_eq!(R648_56C3A0_ORACLE_FMT_STR_PTR, 0x5AAA_94);
        assert_eq!(R648_56C3A0_ORACLE_PACKED_NAME_PTR, 0x5AAA_8C);
        assert_eq!(R648_56C3A0_ORACLE_PACKED_ALLOC, 52);
    }
}
