//! Round 599 batch N: dump-numeric alignment of eight high-caller functions.
//!
//! Evidence is only the retail decompilation plus seven sparse full-process
//! dumps, each read through its own `.full.bin.ranges.json` sidecar (a VA is
//! never used as a flat `full.bin` index):
//!
//! * `pairfinal.full.bin` (tick 559), `gstatecheck.full.bin` (466),
//!   `gstatecheck2.full.bin` (468), `inputlive.full.bin` (669),
//!   `inputlive2.full.bin` (674),
//! * R594-A `dialog_snapshot.full.bin` (tick 0),
//! * R595-C `pause_snapshot.full.bin` (470).
//!
//! Every `R599N_*` constant below was read by
//! `build/recon/agent_round599/batch_n/collect_observations_n.py` into
//! `observations_n.json`, and is re-read from the dumps by
//! `verify_dump_numbers_n.py`.
//!
//! | function | status | key dump observation |
//! |---|---|---|
//! | `sub_49C440` | partial | 5 targets 0x5b83b4+0x1c*i -> heap channel; all 5 fields +88=0x3e99999a (0.3), +92=0x3f333333 (0.7) in 7/7; `7C4B40=10`, `7C4CDC=0`; no volume-table offset yields 0.7 for all five ids, so the observed fields are not attributable to this body |
//! | `sub_46F020` | verified | gate 68943c nonzero 7/7, slot mask=1 (only 689448[0]), fSwap(689440) nonzero, 689444=0; vtable+0x1c resolves in every dump; arg 18 and >19 return 0 deterministically |
//! | `sub_4206F0` | verified | 5AEBF4=1 7/7, literal ".bnk" at 5920e8; 12 table entries stride 12: success slots {0,1,2,3,4,6,7,10} in six dumps, only slot 0 in dialog; failures exactly (-1,0,0) |
//! | `sub_484CB0` | verified | 726C14=0 -> default path, ret 0; 726C9C[0]=255 (no +20 step); 726C58=352.5, 726C50=127.5 -> 225; 726C18=0; final 5C2EB4=0x3f7fff00, 5C2EB8=0x37800080 equal the tail stores |
//! | `sub_539F80` | partial | 7C4CF4=0, 7C4BEC=0 7/7; only record 661950[0]=0x65b030 (pause also 661958[0]=0x65f1d0); +0x54 field is 0 -> skip update; dbl 5A9798=0x3ff592ccf6be37df; kept gains do not satisfy the function's ratio |
//! | `sub_587FB0` | verified (observed-state, Round645 w2) | dump 0x00587FB0 executed on 7/7 dumps with their T50/T60/A12BB0 tables and scratch state (30B block, 56 words): all seven agree; byte1 high nibble = lane0 ramp bank, low nibble = lane1 bank; corrected model matches bit-exact, output lanes 0xF000AEE2/0xC1738C7C |
//! | `sub_451380` | verified | 5B0718=[1,2,2,2,2,1,1,40], pointers 5B07A0[0..6] resolve in 7/7; Round 646 x5 full-code oracle scripts the enumeration (4536F0/453660 etc.) and observes the real match->clear->commit loop for all 7 dumps (11 scenarios identical) |
//! | `sub_52E0F0` | verified (observed-state) | unique valid STRM header per dump (byte scan, state[0]==header); state[1]=1, state[2]=0 in 7/7 -> early return 0 without block walk; state[3] block has 0x100, 0x62c or 0x64c; function bytes patched by rel32 jmp at +0x3a/+0x4e |
//!
//! None of these pure functions is wired into engine behaviour.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]

fn r599n_u32le(bytes: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]])
}

/// 64-bit FNV-1a, pinning the instruction bytes embedded below to the bytes
/// read back from the dumps at the function EA.
pub fn r599n_fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

// ===========================================================================
// Raw instruction bytes (pairfinal dump; identical in all seven dumps except
// sub_52E0F0 where only two rel32 displacements differ, see its constants)
// ===========================================================================
pub const R599N_49C440_EA: u32 = 0x0049C440;
pub const R599N_49C440_SIZE: usize = 428;
pub const R599N_49C440_FNV1A64: u64 = 0x52732D49AFCE78B7;
pub const R599N_49C440_CODE: [u8; 428] = [
    0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0xB0, 0x00, 0x00, 0x00, 0x81, 0xED, 0x82, 0x00,
    0x00, 0x00, 0x8D, 0x4D, 0xD2, 0xBA, 0xDC, 0x4C, 0x7C, 0x00, 0x31, 0xDB, 0x31, 0xC0, 0xE8, 0x8D,
    0x4C, 0xFB, 0xFF, 0x89, 0x45, 0x7E, 0x8B, 0x5D, 0xDE, 0xBA, 0x01, 0x00, 0x00, 0x00, 0xA1, 0x40,
    0x4B, 0x7C, 0x00, 0xE8, 0x18, 0x9C, 0xFC, 0xFF, 0xD9, 0x5D, 0x7A, 0xD9, 0x45, 0x7A, 0x83, 0xEC,
    0x04, 0xA1, 0xB4, 0x83, 0x5B, 0x00, 0xD9, 0x1C, 0x24, 0xBA, 0x01, 0x00, 0x00, 0x00, 0xE8, 0x8D,
    0xA2, 0xFF, 0xFF, 0xA1, 0xDC, 0x4C, 0x7C, 0x00, 0xE8, 0x43, 0x9C, 0xFC, 0xFF, 0xD9, 0x5D, 0x7A,
    0xD9, 0x45, 0x7A, 0x83, 0xEC, 0x04, 0xA1, 0xB4, 0x83, 0x5B, 0x00, 0xD9, 0x1C, 0x24, 0xE8, 0x2D,
    0xA2, 0xFF, 0xFF, 0x8B, 0x5D, 0xDE, 0xA1, 0x40, 0x4B, 0x7C, 0x00, 0x31, 0xD2, 0xE8, 0xCE, 0x9B,
    0xFC, 0xFF, 0xD9, 0x5D, 0x7A, 0xD9, 0x45, 0x7A, 0x83, 0xEC, 0x04, 0xA1, 0xD0, 0x83, 0x5B, 0x00,
    0xD9, 0x1C, 0x24, 0xE8, 0x48, 0xA2, 0xFF, 0xFF, 0x31, 0xD2, 0xA1, 0xDC, 0x4C, 0x7C, 0x00, 0xE8,
    0xFC, 0x9B, 0xFC, 0xFF, 0xD9, 0x5D, 0x7A, 0xD9, 0x45, 0x7A, 0x83, 0xEC, 0x04, 0xA1, 0xD0, 0x83,
    0x5B, 0x00, 0xD9, 0x1C, 0x24, 0xE8, 0xE6, 0xA1, 0xFF, 0xFF, 0x8B, 0x5D, 0xDE, 0xBA, 0x02, 0x00,
    0x00, 0x00, 0xA1, 0x40, 0x4B, 0x7C, 0x00, 0xE8, 0x84, 0x9B, 0xFC, 0xFF, 0xD9, 0x5D, 0x7A, 0xD9,
    0x45, 0x7A, 0x83, 0xEC, 0x04, 0xA1, 0xEC, 0x83, 0x5B, 0x00, 0xD9, 0x1C, 0x24, 0xBA, 0x02, 0x00,
    0x00, 0x00, 0xE8, 0xF9, 0xA1, 0xFF, 0xFF, 0xA1, 0xDC, 0x4C, 0x7C, 0x00, 0xE8, 0xAF, 0x9B, 0xFC,
    0xFF, 0xD9, 0x5D, 0x7A, 0xD9, 0x45, 0x7A, 0x83, 0xEC, 0x04, 0xA1, 0xEC, 0x83, 0x5B, 0x00, 0xD9,
    0x1C, 0x24, 0xE8, 0x99, 0xA1, 0xFF, 0xFF, 0x8B, 0x5D, 0xDE, 0xBA, 0x03, 0x00, 0x00, 0x00, 0xA1,
    0x40, 0x4B, 0x7C, 0x00, 0xE8, 0x37, 0x9B, 0xFC, 0xFF, 0xD9, 0x5D, 0x7A, 0xD9, 0x45, 0x7A, 0x83,
    0xEC, 0x04, 0xA1, 0x08, 0x84, 0x5B, 0x00, 0xD9, 0x1C, 0x24, 0xBA, 0x03, 0x00, 0x00, 0x00, 0xE8,
    0xAC, 0xA1, 0xFF, 0xFF, 0xA1, 0xDC, 0x4C, 0x7C, 0x00, 0xE8, 0x62, 0x9B, 0xFC, 0xFF, 0xD9, 0x5D,
    0x7A, 0xD9, 0x45, 0x7A, 0x83, 0xEC, 0x04, 0xA1, 0x08, 0x84, 0x5B, 0x00, 0xD9, 0x1C, 0x24, 0xE8,
    0x4C, 0xA1, 0xFF, 0xFF, 0x8B, 0x5D, 0xDE, 0xBA, 0x04, 0x00, 0x00, 0x00, 0xA1, 0x40, 0x4B, 0x7C,
    0x00, 0xE8, 0xEA, 0x9A, 0xFC, 0xFF, 0xD9, 0x5D, 0x7A, 0xD9, 0x45, 0x7A, 0x83, 0xEC, 0x04, 0xA1,
    0x24, 0x84, 0x5B, 0x00, 0xD9, 0x1C, 0x24, 0xBA, 0x04, 0x00, 0x00, 0x00, 0xE8, 0x5F, 0xA1, 0xFF,
    0xFF, 0xA1, 0xDC, 0x4C, 0x7C, 0x00, 0xE8, 0x15, 0x9B, 0xFC, 0xFF, 0xD9, 0x5D, 0x7A, 0xD9, 0x45,
    0x7A, 0x83, 0xEC, 0x04, 0xA1, 0x24, 0x84, 0x5B, 0x00, 0xD9, 0x1C, 0x24, 0xE8, 0xFF, 0xA0, 0xFF,
    0xFF, 0x8D, 0xA5, 0x82, 0x00, 0x00, 0x00, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
];
pub const R599N_46F020_EA: u32 = 0x0046F020;
pub const R599N_46F020_SIZE: usize = 359;
pub const R599N_46F020_FNV1A64: u64 = 0x7B2F958CD3047DD3;
pub const R599N_46F020_CODE: [u8; 359] = [
    0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x83, 0x3D, 0x3C, 0x94,
    0x68, 0x00, 0x00, 0x75, 0x07, 0x31, 0xC0, 0xE9, 0x44, 0x01, 0x00, 0x00, 0x31, 0xC9, 0x89, 0x4D,
    0xFC, 0x83, 0x7D, 0xF4, 0x13, 0x75, 0x2C, 0xB8, 0x11, 0x00, 0x00, 0x00, 0xE8, 0xCF, 0xFF, 0xFF,
    0xFF, 0x01, 0x45, 0xFC, 0xB8, 0x12, 0x00, 0x00, 0x00, 0xE8, 0xC2, 0xFF, 0xFF, 0xFF, 0x01, 0x45,
    0xFC, 0xB8, 0x10, 0x00, 0x00, 0x00, 0xE8, 0xB5, 0xFF, 0xFF, 0xFF, 0x01, 0x45, 0xFC, 0xE9, 0x0A,
    0x01, 0x00, 0x00, 0x8B, 0x45, 0xF4, 0x83, 0xF8, 0x11, 0x0F, 0x82, 0xE6, 0x00, 0x00, 0x00, 0x76,
    0x0A, 0x83, 0xF8, 0x12, 0x74, 0x34, 0xE9, 0x9D, 0x00, 0x00, 0x00, 0x8B, 0x0D, 0x40, 0x94, 0x68,
    0x00, 0x85, 0xC9, 0x0F, 0x84, 0xE4, 0x00, 0x00, 0x00, 0x51, 0x8B, 0x5D, 0xF4, 0x8B, 0x11, 0xFF,
    0x52, 0x1C, 0x89, 0xDA, 0xE8, 0xE7, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    0x8B, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3, 0x83, 0x3D, 0x44, 0x94, 0x68, 0x00,
    0x00, 0x0F, 0x84, 0xB6, 0x00, 0x00, 0x00, 0x8B, 0x5D, 0xF4, 0xA1, 0x44, 0x94, 0x68, 0x00, 0x50,
    0x8B, 0x10, 0xFF, 0x52, 0x1C, 0x89, 0xDA, 0xE8, 0xB4, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A,
    0x59, 0x5B, 0xC3, 0x89, 0x4D, 0xF8, 0xEB, 0x06, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x83, 0x7D,
    0xF8, 0x10, 0x0F, 0x8D, 0x85, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0x83, 0x3C, 0x85, 0x48, 0x94,
    0x68, 0x00, 0x00, 0x74, 0xE3, 0x8B, 0x5D, 0xF8, 0x8B, 0x45, 0xF8, 0x8B, 0x04, 0x85, 0x48, 0x94,
    0x68, 0x00, 0x50, 0x8B, 0x10, 0xFF, 0x52, 0x1C, 0x89, 0xDA, 0xE8, 0x71, 0x00, 0x00, 0x00, 0x85,
    0xC0, 0x74, 0xC5, 0xFF, 0x45, 0xFC, 0xEB, 0xC0, 0x83, 0x7D, 0xF4, 0x13, 0x7E, 0x09, 0x31, 0xC0,
    0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3, 0x8B, 0x45, 0xF4, 0x83, 0x3C, 0x85, 0x48, 0x94, 0x68,
    0x00, 0x00, 0x74, 0x39, 0x8B, 0x5D, 0xF4, 0x8B, 0x45, 0xF4, 0x8B, 0x04, 0x85, 0x48, 0x94, 0x68,
    0x00, 0x50, 0x8B, 0x10, 0xFF, 0x52, 0x1C, 0x89, 0xDA, 0xE8, 0x32, 0x00, 0x00, 0x00, 0x89, 0xEC,
    0x5D, 0x5A, 0x59, 0x5B, 0xC3, 0x83, 0xF8, 0x10, 0x0F, 0x84, 0x75, 0xFF, 0xFF, 0xFF, 0x83, 0x7D,
    0xF4, 0x13, 0x7E, 0xC3, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3, 0x8B, 0x45, 0xFC,
    0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
];
pub const R599N_4206F0_EA: u32 = 0x004206F0;
pub const R599N_4206F0_SIZE: usize = 329;
pub const R599N_4206F0_FNV1A64: u64 = 0x051ED57DC2187F13;
pub const R599N_4206F0_CODE: [u8; 329] = [
    0x51, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x20, 0x01, 0x00, 0x00, 0x89, 0x45, 0xE4, 0x89,
    0x55, 0xE8, 0x89, 0x5D, 0xFC, 0x83, 0x3D, 0xF4, 0xEB, 0x5A, 0x00, 0x00, 0x0F, 0x84, 0x20, 0x01,
    0x00, 0x00, 0x8B, 0x75, 0xE4, 0x8D, 0xBD, 0xE0, 0xFE, 0xFF, 0xFF, 0x57, 0x8A, 0x06, 0x88, 0x07,
    0x3C, 0x00, 0x74, 0x10, 0x8A, 0x46, 0x01, 0x83, 0xC6, 0x02, 0x88, 0x47, 0x01, 0x83, 0xC7, 0x02,
    0x3C, 0x00, 0x75, 0xE8, 0x5F, 0xBE, 0xE8, 0x20, 0x59, 0x00, 0x8D, 0xBD, 0xE0, 0xFE, 0xFF, 0xFF,
    0x57, 0x2B, 0xC9, 0x49, 0xB0, 0x00, 0xF2, 0xAE, 0x4F, 0x8A, 0x06, 0x88, 0x07, 0x3C, 0x00, 0x74,
    0x10, 0x8A, 0x46, 0x01, 0x83, 0xC6, 0x02, 0x88, 0x47, 0x01, 0x83, 0xC7, 0x02, 0x3C, 0x00, 0x75,
    0xE8, 0x5F, 0x8D, 0x85, 0xE0, 0xFE, 0xFF, 0xFF, 0xE8, 0x73, 0x76, 0x12, 0x00, 0x85, 0xC0, 0x75,
    0x31, 0x8B, 0x55, 0xE8, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0xC7, 0x04, 0x85,
    0x98, 0xF0, 0x5C, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0x8B, 0x55, 0xE8, 0x8D, 0x04, 0x95, 0x00, 0x00,
    0x00, 0x00, 0x29, 0xD0, 0x31, 0xDB, 0x89, 0x1C, 0x85, 0xA0, 0xF0, 0x5C, 0x00, 0xE9, 0x90, 0x00,
    0x00, 0x00, 0x8B, 0x55, 0xFC, 0x8D, 0x85, 0xE0, 0xFE, 0xFF, 0xFF, 0xE8, 0x90, 0x7D, 0x12, 0x00,
    0x89, 0x45, 0xEC, 0x8B, 0x55, 0xEC, 0x8D, 0x45, 0xF4, 0xE8, 0x72, 0x7A, 0x12, 0x00, 0x89, 0x45,
    0xF8, 0x83, 0x7D, 0xF8, 0x07, 0x75, 0x33, 0x8B, 0x5D, 0xFC, 0x8B, 0x45, 0xF4, 0xE8, 0xAE, 0x7A,
    0x12, 0x00, 0x89, 0xC2, 0xB8, 0xED, 0x20, 0x59, 0x00, 0xE8, 0xB2, 0x51, 0x12, 0x00, 0x89, 0x45,
    0xF0, 0x8B, 0x55, 0xF4, 0x8B, 0x45, 0xF0, 0xE8, 0xC4, 0x7A, 0x12, 0x00, 0x8B, 0x45, 0xEC, 0xE8,
    0x3C, 0x53, 0x12, 0x00, 0x8B, 0x45, 0xF0, 0x89, 0x45, 0xEC, 0x8B, 0x55, 0xE8, 0x8D, 0x04, 0x95,
    0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0x8D, 0x14, 0x85, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF4,
    0x89, 0x82, 0x98, 0xF0, 0x5C, 0x00, 0x8B, 0x55, 0xE8, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00,
    0x29, 0xD0, 0x8D, 0x14, 0x85, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xEC, 0x89, 0x82, 0xA0, 0xF0,
    0x5C, 0x00, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x59, 0xC3,
];
pub const R599N_484CB0_EA: u32 = 0x00484CB0;
pub const R599N_484CB0_SIZE: usize = 313;
pub const R599N_484CB0_FNV1A64: u64 = 0x43F7BCC9F87C0FB1;
pub const R599N_484CB0_CODE: [u8; 313] = [
    0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x31, 0xD2, 0x89, 0x55, 0xF4,
    0xC6, 0x45, 0xFC, 0x01, 0x89, 0x55, 0xF8, 0xD9, 0x05, 0x58, 0x6C, 0x72, 0x00, 0xBE, 0x00, 0xFF,
    0x7F, 0x3F, 0x89, 0x15, 0xB4, 0x2E, 0x5C, 0x00, 0xD8, 0x25, 0x50, 0x6C, 0x72, 0x00, 0x89, 0x35,
    0xB8, 0x2E, 0x5C, 0x00, 0xE8, 0x3F, 0x1F, 0x0C, 0x00, 0xDB, 0x5D, 0xF0, 0x8B, 0x3D, 0x9C, 0x6C,
    0x72, 0x00, 0x81, 0xFF, 0xFF, 0x00, 0x00, 0x00, 0x7D, 0x19, 0x8D, 0x47, 0x14, 0xA3, 0x9C, 0x6C,
    0x72, 0x00, 0x3D, 0xFF, 0x00, 0x00, 0x00, 0x7E, 0x0A, 0xC7, 0x05, 0x9C, 0x6C, 0x72, 0x00, 0xFF,
    0x00, 0x00, 0x00, 0xA1, 0x14, 0x6C, 0x72, 0x00, 0x48, 0x83, 0xF8, 0x06, 0x77, 0x37, 0xFF, 0x24,
    0x85, 0x90, 0x4C, 0x48, 0x00, 0xE8, 0x56, 0xD0, 0xFF, 0xFF, 0x89, 0x45, 0xF8, 0xEB, 0x26, 0xE8,
    0x2C, 0xD2, 0xFF, 0xFF, 0x89, 0x45, 0xF8, 0xEB, 0x1C, 0xE8, 0xF2, 0xD8, 0xFF, 0xFF, 0x89, 0x45,
    0xF8, 0xEB, 0x12, 0xE8, 0x98, 0xF7, 0xFF, 0xFF, 0x89, 0x45, 0xF8, 0xEB, 0x08, 0xE8, 0x9E, 0xDF,
    0xFF, 0xFF, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x00, 0x74, 0x23, 0x83, 0x3D, 0x18, 0x6C, 0x72,
    0x00, 0x00, 0x74, 0x0F, 0x8B, 0x45, 0xF8, 0x8D, 0x55, 0xFC, 0xFF, 0x15, 0x18, 0x6C, 0x72, 0x00,
    0x89, 0x45, 0xF4, 0x80, 0x7D, 0xFC, 0x00, 0x74, 0x05, 0xE8, 0x02, 0xFE, 0xFF, 0xFF, 0x83, 0x7D,
    0xF4, 0x02, 0x75, 0x05, 0x31, 0xD2, 0x89, 0x55, 0xF4, 0xBB, 0x00, 0xFF, 0x7F, 0x3F, 0x31, 0xC9,
    0xBF, 0x80, 0x00, 0x80, 0x37, 0x89, 0x0D, 0xB4, 0x2E, 0x5C, 0x00, 0x89, 0x1D, 0xB8, 0x2E, 0x5C,
    0x00, 0xE8, 0x6A, 0xF8, 0xFF, 0xFF, 0x89, 0x1D, 0xB4, 0x2E, 0x5C, 0x00, 0x89, 0x3D, 0xB8, 0x2E,
    0x5C, 0x00, 0x8B, 0x45, 0xF4, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0x5B, 0xC3, 0xFF, 0x15,
    0xFC, 0x6B, 0x72, 0x00, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0x5B, 0xC3, 0x31,
    0xDB, 0xFF, 0x15, 0x04, 0x6C, 0x72, 0x00, 0x89, 0x5D, 0xF8, 0xFF, 0x15, 0x08, 0x6C, 0x72, 0x00,
    0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
];
pub const R599N_539F80_EA: u32 = 0x00539F80;
pub const R599N_539F80_SIZE: usize = 287;
pub const R599N_539F80_FNV1A64: u64 = 0xC6684E993AC602E5;
pub const R599N_539F80_CODE: [u8; 287] = [
    0x53, 0x51, 0x52, 0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC,
    0x8B, 0x10, 0x83, 0xFA, 0x01, 0x75, 0x25, 0x83, 0x3D, 0xF4, 0x4C, 0x7C, 0x00, 0x00, 0x75, 0x04,
    0x89, 0xD3, 0xEB, 0x02, 0x31, 0xDB, 0xE8, 0x65, 0xFE, 0xFF, 0xFF, 0x89, 0xC2, 0xB8, 0x70, 0x3A,
    0x85, 0x00, 0xE8, 0x09, 0x03, 0xFE, 0xFF, 0xE9, 0xDB, 0x00, 0x00, 0x00, 0x83, 0x3D, 0xEC, 0x4B,
    0x7C, 0x00, 0x01, 0x75, 0x20, 0x8B, 0x1D, 0xF4, 0x4C, 0x7C, 0x00, 0xE8, 0x40, 0xFE, 0xFF, 0xFF,
    0x8B, 0x4D, 0xFC, 0x8B, 0x49, 0x04, 0xC1, 0xE1, 0x05, 0x81, 0xC1, 0x30, 0x3A, 0x85, 0x00, 0x89,
    0xC2, 0x89, 0xC8, 0xEB, 0x12, 0x8B, 0x1D, 0xF4, 0x4C, 0x7C, 0x00, 0xE8, 0x20, 0xFE, 0xFF, 0xFF,
    0x89, 0xC2, 0xB8, 0x10, 0x3A, 0x85, 0x00, 0xE8, 0xC4, 0x02, 0xFE, 0xFF, 0x8B, 0x45, 0xFC, 0x8B,
    0x40, 0x04, 0xC1, 0xE0, 0x02, 0x8B, 0xB0, 0x58, 0x19, 0x66, 0x00, 0x85, 0xF6, 0x74, 0x04, 0x89,
    0xF0, 0xEB, 0x06, 0x8B, 0x80, 0x50, 0x19, 0x66, 0x00, 0xF7, 0x40, 0x54, 0xFF, 0xFF, 0xFF, 0x7F,
    0x0F, 0x84, 0x71, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x04, 0xC1, 0xE0, 0x02, 0x8B,
    0x90, 0x58, 0x19, 0x66, 0x00, 0x85, 0xD2, 0x74, 0x04, 0x89, 0xD0, 0xEB, 0x06, 0x8B, 0x80, 0x50,
    0x19, 0x66, 0x00, 0xD9, 0x05, 0x58, 0x09, 0x5B, 0x00, 0xD8, 0x48, 0x54, 0xD9, 0x1D, 0x50, 0x09,
    0x5B, 0x00, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x04, 0xC1, 0xE0, 0x02, 0x8B, 0x88, 0x58, 0x19, 0x66,
    0x00, 0x85, 0xC9, 0x74, 0x04, 0x89, 0xC8, 0xEB, 0x06, 0x8B, 0x80, 0x50, 0x19, 0x66, 0x00, 0xD9,
    0x05, 0x5C, 0x09, 0x5B, 0x00, 0xD9, 0xE0, 0xD8, 0x48, 0x54, 0xDC, 0x0D, 0x98, 0x97, 0x5A, 0x00,
    0x8B, 0x1D, 0xF4, 0x4C, 0x7C, 0x00, 0xD9, 0x1D, 0x54, 0x09, 0x5B, 0x00, 0x85, 0xDB, 0x74, 0x07,
    0x80, 0x35, 0x53, 0x09, 0x5B, 0x00, 0x80, 0x89, 0xEC, 0x5D, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
];
pub const R599N_587FB0_EA: u32 = 0x00587FB0;
pub const R599N_587FB0_SIZE: usize = 287;
pub const R599N_587FB0_FNV1A64: u64 = 0x0AC78431E69D30B4;
pub const R599N_587FB0_CODE: [u8; 287] = [
    0x55, 0x8B, 0xEC, 0x60, 0x8B, 0x75, 0x08, 0x8B, 0x7E, 0x0C, 0x8B, 0x5E, 0x10, 0x0F, 0x6E, 0x5E,
    0x04, 0x0F, 0x62, 0x5E, 0x08, 0xB8, 0xFF, 0xFF, 0x00, 0x00, 0x0F, 0x6E, 0xF8, 0x0F, 0x62, 0xFF,
    0x0F, 0x7F, 0xFD, 0x0F, 0x72, 0xF5, 0x10, 0x33, 0xD2, 0x83, 0x3E, 0x00, 0x0F, 0x8E, 0xDB, 0x00,
    0x00, 0x00, 0x33, 0xC0, 0x8A, 0x07, 0x83, 0x2E, 0x1C, 0x8B, 0xD0, 0xC1, 0xE8, 0x04, 0x83, 0xE2,
    0x0F, 0x83, 0xC3, 0x70, 0x0F, 0x6E, 0x0C, 0x85, 0x50, 0x7B, 0x5C, 0x00, 0x0F, 0x62, 0x0C, 0x95,
    0x50, 0x7B, 0x5C, 0x00, 0x0F, 0x6E, 0x14, 0x85, 0x60, 0x7B, 0x5C, 0x00, 0x0F, 0x62, 0x14, 0x95,
    0x60, 0x7B, 0x5C, 0x00, 0x8A, 0x47, 0x01, 0xB9, 0xE4, 0xFF, 0xFF, 0xFF, 0x8B, 0xD0, 0xC1, 0xE8,
    0x04, 0x83, 0xE2, 0x0F, 0x83, 0xC7, 0x1E, 0xC1, 0xE2, 0x06, 0xC1, 0xE0, 0x06, 0x8B, 0xEA, 0x33,
    0xD2, 0x8A, 0x14, 0x39, 0xC0, 0xEA, 0x04, 0x0F, 0x7F, 0xDE, 0x0F, 0x6E, 0x84, 0x90, 0xB0, 0x2B,
    0xA1, 0x00, 0x0F, 0xF5, 0xF1, 0x8A, 0x14, 0x39, 0x80, 0xE2, 0x0F, 0x0F, 0x62, 0x84, 0x95, 0xB0,
    0x2B, 0xA1, 0x00, 0x0F, 0xDB, 0xDD, 0x0F, 0xFE, 0xF0, 0x0F, 0x72, 0xD6, 0x08, 0x0F, 0xDB, 0xF7,
    0x0F, 0xEB, 0xDE, 0x8A, 0x54, 0x39, 0x01, 0xC0, 0xEA, 0x04, 0x0F, 0x7F, 0xDE, 0x0F, 0x6E, 0x84,
    0x90, 0xB0, 0x2B, 0xA1, 0x00, 0x8A, 0x54, 0x39, 0x01, 0x80, 0xE2, 0x0F, 0x0F, 0x62, 0x84, 0x95,
    0xB0, 0x2B, 0xA1, 0x00, 0x0F, 0xF5, 0xF2, 0x0F, 0xDB, 0xDF, 0x0F, 0xFE, 0xF0, 0x0F, 0x72, 0xF6,
    0x08, 0x0F, 0xDB, 0xF5, 0x0F, 0xEB, 0xDE, 0x0F, 0x7F, 0x1C, 0x8B, 0x66, 0xFF, 0x74, 0x8B, 0x02,
    0x66, 0xFF, 0x74, 0x8B, 0x04, 0x66, 0x8F, 0x44, 0x8B, 0x02, 0x66, 0x8F, 0x44, 0x8B, 0x04, 0x83,
    0xC1, 0x02, 0x0F, 0x8C, 0x79, 0xFF, 0xFF, 0xFF, 0xE9, 0x1C, 0xFF, 0xFF, 0xFF, 0x0F, 0x7E, 0x5E,
    0x04, 0x0F, 0x73, 0xD3, 0x20, 0x0F, 0x7E, 0x5E, 0x08, 0x89, 0x5E, 0x10, 0x61, 0xC9, 0xC3,
];
pub const R599N_451380_EA: u32 = 0x00451380;
pub const R599N_451380_SIZE: usize = 285;
pub const R599N_451380_FNV1A64: u64 = 0xCD80B716BFF5873F;
pub const R599N_451380_CODE: [u8; 285] = [
    0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x28, 0x89, 0x45, 0xD8, 0x89, 0x55, 0xDC, 0x89, 0x5D, 0xE0,
    0x83, 0x7D, 0xDC, 0x00, 0x75, 0x1E, 0x83, 0x7D, 0xE0, 0x00, 0x75, 0x18, 0x83, 0x7D, 0xD8, 0x01,
    0x75, 0x05, 0xE8, 0x29, 0xED, 0xFF, 0xFF, 0x8B, 0x45, 0xD8, 0xE8, 0x51, 0x24, 0x00, 0x00, 0x89,
    0xEC, 0x5D, 0x5F, 0xC3, 0x8B, 0x45, 0xD8, 0x8B, 0x04, 0x85, 0x18, 0x07, 0x5B, 0x00, 0x89, 0x45,
    0xEC, 0x83, 0x7D, 0xEC, 0x01, 0x75, 0x0A, 0x83, 0x7D, 0xE0, 0x00, 0x0F, 0x85, 0xB0, 0x00, 0x00,
    0x00, 0x8B, 0x45, 0xD8, 0x8B, 0x04, 0x85, 0xA0, 0x07, 0x5B, 0x00, 0x89, 0x45, 0xE8, 0x8B, 0x45,
    0xE8, 0x89, 0x45, 0xFC, 0xC7, 0x45, 0xF0, 0x01, 0x00, 0x00, 0x00, 0x8B, 0x5D, 0xE8, 0x8B, 0x55,
    0xF0, 0x8B, 0x45, 0xD8, 0xE8, 0xF7, 0x22, 0x00, 0x00, 0x85, 0xC0, 0x0F, 0x84, 0x92, 0x00, 0x00,
    0x00, 0x8B, 0x45, 0xE8, 0x83, 0x38, 0x00, 0x0F, 0x84, 0x7B, 0x00, 0x00, 0x00, 0xC7, 0x45, 0xF4,
    0x01, 0x00, 0x00, 0x00, 0x83, 0x7D, 0xDC, 0x00, 0x74, 0x11, 0x8B, 0x45, 0xDC, 0x8B, 0x00, 0x8B,
    0x55, 0xFC, 0x3B, 0x02, 0x74, 0x05, 0x31, 0xFF, 0x89, 0x7D, 0xF4, 0xC7, 0x45, 0xF8, 0x01, 0x00,
    0x00, 0x00, 0x83, 0x7D, 0xE0, 0x00, 0x74, 0x12, 0x8B, 0x45, 0xE0, 0x8B, 0x00, 0x8B, 0x55, 0xFC,
    0x3B, 0x42, 0x04, 0x74, 0x05, 0x31, 0xDB, 0x89, 0x5D, 0xF8, 0x83, 0x7D, 0xF4, 0x00, 0x74, 0x38,
    0x83, 0x7D, 0xF8, 0x00, 0x74, 0x32, 0x8B, 0x45, 0xFC, 0xC7, 0x00, 0x00, 0x00, 0x00, 0x00, 0x8B,
    0x5D, 0xE8, 0x8B, 0x55, 0xF0, 0x8B, 0x45, 0xD8, 0xE8, 0xF3, 0x21, 0x00, 0x00, 0x89, 0x45, 0xE4,
    0x83, 0x7D, 0xD8, 0x01, 0x75, 0x05, 0xE8, 0x55, 0xEC, 0xFF, 0xFF, 0x83, 0x7D, 0xE4, 0x00, 0x75,
    0x07, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5F, 0xC3, 0x8B, 0x45, 0xF0, 0xFF, 0x45, 0xF0, 0xE9, 0x58,
    0xFF, 0xFF, 0xFF, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5F, 0xC3,
];
pub const R599N_52E0F0_EA: u32 = 0x0052E0F0;
pub const R599N_52E0F0_SIZE: usize = 265;
pub const R599N_52E0F0_FNV1A64: u64 = 0x75B977B939418C3A;
pub const R599N_52E0F0_CODE: [u8; 265] = [
    0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x24, 0x89, 0x45, 0xDC, 0x8B, 0x45,
    0xDC, 0x8D, 0x5D, 0xE4, 0x8D, 0x55, 0xE0, 0xE8, 0xF4, 0xE5, 0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x14,
    0x68, 0x49, 0xF5, 0x59, 0x00, 0xE8, 0xC6, 0x2F, 0xED, 0xFF, 0x83, 0xC4, 0x04, 0x31, 0xC0, 0xE9,
    0xCC, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xE4, 0xE9, 0x15, 0x33, 0xCF, 0x70, 0x0B, 0x31, 0xC0, 0x89,
    0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0x5B, 0xC3, 0x8B, 0x45, 0xE4, 0xE9, 0x0D, 0x33, 0xCF, 0x70,
    0xE8, 0x8B, 0x45, 0xE8, 0x8B, 0x40, 0x04, 0x25, 0xFF, 0xFF, 0xFF, 0x00, 0x89, 0x45, 0xF0, 0x8B,
    0x45, 0xF0, 0x8B, 0x55, 0xE8, 0x31, 0xC9, 0x89, 0x42, 0x04, 0x89, 0x4D, 0xF8, 0x8B, 0x45, 0xE0,
    0x8B, 0x58, 0x04, 0x53, 0xFF, 0x15, 0xF0, 0xF4, 0x58, 0x00, 0x8B, 0x45, 0xE4, 0x8B, 0x40, 0x08,
    0x8B, 0x75, 0xF0, 0x29, 0xF0, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x55, 0xE4, 0x89, 0x42,
    0x08, 0x8B, 0x45, 0xE0, 0x8B, 0x78, 0x04, 0x57, 0xFF, 0x15, 0xD0, 0xF5, 0x58, 0x00, 0x83, 0x7D,
    0xFC, 0x00, 0x7E, 0x59, 0x8B, 0x45, 0xE4, 0x8B, 0x40, 0x04, 0xC1, 0xE0, 0x18, 0x89, 0x45, 0xF4,
    0x8B, 0x45, 0xE8, 0x8B, 0x55, 0xF0, 0x01, 0xD0, 0x89, 0x45, 0xEC, 0x8B, 0x45, 0xEC, 0x8B, 0x40,
    0x04, 0x25, 0x00, 0x00, 0x00, 0xFF, 0x3B, 0x45, 0xF4, 0x74, 0x29, 0x8B, 0x45, 0xEC, 0x83, 0x38,
    0xFF, 0x75, 0x0B, 0x8B, 0x45, 0xE0, 0x8B, 0x40, 0x20, 0x89, 0x45, 0xEC, 0xEB, 0xDD, 0x8B, 0x45,
    0xEC, 0x8B, 0x40, 0x04, 0x25, 0xFF, 0xFF, 0xFF, 0x00, 0x89, 0x45, 0xF0, 0x8B, 0x45, 0xF0, 0x01,
    0x45, 0xEC, 0xEB, 0xC7, 0x8B, 0x45, 0xEC, 0x8B, 0x55, 0xE4, 0x89, 0x42, 0x0C, 0x8B, 0x45, 0xE8,
    0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
];
/// Per-dump FNV-1a of the 265-byte body; three variants exist across the
/// seven dumps (pairfinal, the four gstate/inputlive names, dialog/pause).
pub const R599N_52E0F0_FNV1A64_ALL: [u64; 7] = [
    0x75B977B939418C3A,
    0x107D77A35ACB5F3A,
    0x107D77A35ACB5F3A,
    0x107D77A35ACB5F3A,
    0x107D77A35ACB5F3A,
    0x01D2DD35E5C629C2,
    0x01D2DD35E5C629C2,
];
pub const R599N_52E0F0_PATCH_OFFSETS: [usize; 4] = [0x3A, 0x3B, 0x4E, 0x4F];

pub const R599N_49C440_7C4CDC: [u32; 7] = [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
pub const R599N_49C440_7C4B40: [u32; 7] = [0x0A, 0x0A, 0x0A, 0x0A, 0x0A, 0x0A, 0x0A];
pub const R599N_49C440_TARGET_PTRS: [u32; 5] = [0x6BB28C, 0x6BB3A4, 0x6BB4BC, 0x6BB5D4, 0x6BB6EC];
pub const R599N_49C440_TARGET_PTRS_ALL: [[u32; 5]; 7] = [
    [0x6BB28C, 0x6BB3A4, 0x6BB4BC, 0x6BB5D4, 0x6BB6EC],
    [0x6BB28C, 0x6BB3A4, 0x6BB4BC, 0x6BB5D4, 0x6BB6EC],
    [0x6BB28C, 0x6BB3A4, 0x6BB4BC, 0x6BB5D4, 0x6BB6EC],
    [0x6BB28C, 0x6BB3A4, 0x6BB4BC, 0x6BB5D4, 0x6BB6EC],
    [0x6BB28C, 0x6BB3A4, 0x6BB4BC, 0x6BB5D4, 0x6BB6EC],
    [0x6BB28C, 0x6BB3A4, 0x6BB4BC, 0x6BB5D4, 0x6BB6EC],
    [0x6BB28C, 0x6BB3A4, 0x6BB4BC, 0x6BB5D4, 0x6BB6EC],
];
pub const R599N_49C440_FIELD88: [[u32; 5]; 7] = [
    [0x3E99999A, 0x3E99999A, 0x3E99999A, 0x3E99999A, 0x3E99999A],
    [0x3E99999A, 0x3E99999A, 0x3E99999A, 0x3E99999A, 0x3E99999A],
    [0x3E99999A, 0x3E99999A, 0x3E99999A, 0x3E99999A, 0x3E99999A],
    [0x3E99999A, 0x3E99999A, 0x3E99999A, 0x3E99999A, 0x3E99999A],
    [0x3E99999A, 0x3E99999A, 0x3E99999A, 0x3E99999A, 0x3E99999A],
    [0x3E99999A, 0x3E99999A, 0x3E99999A, 0x3E99999A, 0x3E99999A],
    [0x3E99999A, 0x3E99999A, 0x3E99999A, 0x3E99999A, 0x3E99999A],
];
pub const R599N_49C440_FIELD92: [[u32; 5]; 7] = [
    [0x3F333333, 0x3F333333, 0x3F333333, 0x3F333333, 0x3F333333],
    [0x3F333333, 0x3F333333, 0x3F333333, 0x3F333333, 0x3F333333],
    [0x3F333333, 0x3F333333, 0x3F333333, 0x3F333333, 0x3F333333],
    [0x3F333333, 0x3F333333, 0x3F333333, 0x3F333333, 0x3F333333],
    [0x3F333333, 0x3F333333, 0x3F333333, 0x3F333333, 0x3F333333],
    [0x3F333333, 0x3F333333, 0x3F333333, 0x3F333333, 0x3F333333],
    [0x3F333333, 0x3F333333, 0x3F333333, 0x3F333333, 0x3F333333],
];
pub const R599N_49C440_VOLUME_OBJ_PTR: [u32; 7] = [
    0x52F5120, 0x2965120, 0x2A15120, 0x2985120, 0x2965120, 0x2965120, 0x28E5120,
];
pub const R599N_49C440_VOLUME_DBL_BITS: [u64; 7] = [
    0x3FA999999999999A,
    0x3FA999999999999A,
    0x3FA999999999999A,
    0x3FA999999999999A,
    0x3FA999999999999A,
    0x3FA999999999999A,
    0x3FA999999999999A,
];
/// First 1024 bytes at volume-object+903 (identical in all 7 dumps: false).
pub const R599N_49C440_VOLUME_BYTES: [u8; 1024] = [
    13, 13, 13, 15, 17, 17, 18, 19, 16, 18, 19, 19, 9, 9, 9, 10, 15, 15, 16, 17, 0, 64, 13, 3, 0,
    48, 117, 0, 0, 80, 195, 0, 0, 128, 56, 1, 0, 255, 255, 127, 63, 81, 12, 33, 63, 61, 10, 15, 64,
    0, 1, 0, 0, 0, 0, 0, 0, 77, 66, 0, 0, 27, 6, 0, 0, 16, 91, 47, 5, 16, 81, 47, 5, 4, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 76, 100, 105, 97, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 16, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0,
    1, 0, 0, 0, 55, 1, 10, 13, 13, 13, 15, 17, 17, 18, 19, 16, 18, 19, 19, 9, 9, 9, 10, 15, 15, 16,
    17, 0, 64, 13, 3, 0, 48, 117, 0, 0, 80, 195, 0, 0, 128, 56, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];
pub const R599N_49C440_VOLUME_BYTES_ALL_IDENTICAL: bool = false;

/// Round648 observed-state oracle: run the dump's own `0x0049C440` on each of
/// the seven dumps with `sub_4510F0(0, &7C4CDC, out, 0)` yielding 0 (the
/// `4/1` selector inside `sub_450EC0` always reads Car.CDB: 168 B = one
/// 0xa8-byte record, scan starts at record #1 -> seek 0xa8 = EOF; 7/7 dump
/// cache keys `dword_67BE70[43*i]` are -1 and `7C4B80=1 != 67BE74=-1`).
/// The untouched output record therefore leaves `out[3]=v11=0`.  The real
/// body then writes channel `+92` from `volume_object[903 + 4*id]`,
/// ids `[1,0,2,3,4]` -> `[17,13,16,9,15] * 0.05`, and channel `+88` from
/// `sub_4660E0`, which is 0 because `sub_473450(out[2]=0)` gives
/// `dword_68A15C[0] = -1` -> `4734F0(-1)=0`.  Seven of seven dumps give the
/// same two bit rows.
pub const R648_49C440_ORACLE_FIELD92: [[u32; 5]; 7] = [
    [
        0x3F59_999A,
        0x3F26_6666,
        0x3F4C_CCCD,
        0x3EE6_6666,
        0x3F40_0000,
    ],
    [
        0x3F59_999A,
        0x3F26_6666,
        0x3F4C_CCCD,
        0x3EE6_6666,
        0x3F40_0000,
    ],
    [
        0x3F59_999A,
        0x3F26_6666,
        0x3F4C_CCCD,
        0x3EE6_6666,
        0x3F40_0000,
    ],
    [
        0x3F59_999A,
        0x3F26_6666,
        0x3F4C_CCCD,
        0x3EE6_6666,
        0x3F40_0000,
    ],
    [
        0x3F59_999A,
        0x3F26_6666,
        0x3F4C_CCCD,
        0x3EE6_6666,
        0x3F40_0000,
    ],
    [
        0x3F59_999A,
        0x3F26_6666,
        0x3F4C_CCCD,
        0x3EE6_6666,
        0x3F40_0000,
    ],
    [
        0x3F59_999A,
        0x3F26_6666,
        0x3F4C_CCCD,
        0x3EE6_6666,
        0x3F40_0000,
    ],
];
pub const R648_49C440_ORACLE_FIELD88: [[u32; 5]; 7] = [[0u32; 5]; 7];
/// Volume bytes read by the oracle at `object+903+4*id`, `id=0..4`
/// (`dword_68A094[10]` differs per dump, the five bytes do not).
pub const R648_49C440_ORACLE_VOLUME_BYTES: [u8; 5] = [13, 17, 16, 9, 15];
/// `dword_68A15C[0]` in 7/7 dumps -> `sub_473450` returns -1 for out[2]=0.
pub const R648_49C440_ORACLE_68A15C_0: i32 = -1;

pub const R599N_46F020_GATE_68943C: [u32; 7] = [
    0xDD6986C, 0x180DDC8C, 0x180EECFC, 0x180E260C, 0x180C7BEC, 0x180FA934, 0x17F0C38C,
];
pub const R599N_46F020_DWORD_689444: [u32; 7] = [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
pub const R599N_46F020_FSWAP_689440: [u32; 7] = [
    0xDD8A6BC, 0x181B4834, 0x1819BADC, 0x181A9154, 0x1818EE74, 0x181AA0F4, 0x17FB53D4,
];
pub const R599N_46F020_SLOT0_PTR: [u32; 7] = [
    0xDB97664, 0x181A2F1C, 0x181929AC, 0x1819DC8C, 0x18185D44, 0x6FEDBE4, 0x17FB5514,
];
pub const R599N_46F020_SLOT0_VT: [u32; 7] = [
    0x74C4D050, 0x74C7D050, 0x74C7D050, 0x74C7D050, 0x74C7D050, 0x73C2D050, 0x73C2D050,
];
pub const R599N_46F020_SLOT0_VFN: [u32; 7] = [
    0x74C355E0, 0x74C655E0, 0x74C655E0, 0x74C655E0, 0x74C655E0, 0x73C155E0, 0x73C155E0,
];
pub const R599N_46F020_FSWAP_VT: [u32; 7] = [
    0x74C4D050, 0x74C7D050, 0x74C7D050, 0x74C7D050, 0x74C7D050, 0x73C2D050, 0x73C2D050,
];
pub const R599N_46F020_FSWAP_VFN: [u32; 7] = [
    0x74C355E0, 0x74C655E0, 0x74C655E0, 0x74C655E0, 0x74C655E0, 0x73C155E0, 0x73C155E0,
];
pub const R599N_46F020_SLOT_MASK: [u32; 7] = [0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01];

pub const R599N_4206F0_ENABLED: [u32; 7] = [0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01];
pub const R599N_4206F0_ENTRIES: [[[u32; 3]; 12]; 7] = [
    [
        [0x00, 0x00, 0x634EA28],
        [0x01, 0x00, 0x63EEEB0],
        [0x02, 0x00, 0x6400028],
        [0x05, 0x00, 0x6582B98],
        [0x06, 0x00, 0x6617FF0],
        [0xFFFFFFFF, 0x00, 0x00],
        [0x03, 0x00, 0x6529258],
        [0x04, 0x00, 0x6530738],
        [0xFFFFFFFF, 0x00, 0x00],
        [0xFFFFFFFF, 0x00, 0x00],
        [0x07, 0x00, 0x6629998],
        [0xFFFFFFFF, 0x00, 0x00],
    ],
    [
        [0x00, 0x00, 0x39C69C8],
        [0x01, 0x00, 0x3A66E50],
        [0x02, 0x00, 0x3A76D60],
        [0x05, 0x00, 0x3BF98D0],
        [0x06, 0x00, 0x3C8ED28],
        [0xFFFFFFFF, 0x00, 0x00],
        [0x03, 0x00, 0x3B9FF90],
        [0x04, 0x00, 0x3BA7470],
        [0xFFFFFFFF, 0x00, 0x00],
        [0xFFFFFFFF, 0x00, 0x00],
        [0x07, 0x00, 0x3CA06D0],
        [0xFFFFFFFF, 0x00, 0x00],
    ],
    [
        [0x00, 0x00, 0x3A76D58],
        [0x01, 0x00, 0x3B171E0],
        [0x02, 0x00, 0x3B293C0],
        [0x05, 0x00, 0x3CABF30],
        [0x06, 0x00, 0x3D41388],
        [0xFFFFFFFF, 0x00, 0x00],
        [0x03, 0x00, 0x3C525F0],
        [0x04, 0x00, 0x3C59AD0],
        [0xFFFFFFFF, 0x00, 0x00],
        [0xFFFFFFFF, 0x00, 0x00],
        [0x07, 0x00, 0x3D52D30],
        [0xFFFFFFFF, 0x00, 0x00],
    ],
    [
        [0x00, 0x00, 0x39DEA28],
        [0x01, 0x00, 0x3A7EEB0],
        [0x02, 0x00, 0x3A90028],
        [0x05, 0x00, 0x3C12B98],
        [0x06, 0x00, 0x3CA7FF0],
        [0xFFFFFFFF, 0x00, 0x00],
        [0x03, 0x00, 0x3BB9258],
        [0x04, 0x00, 0x3BC0738],
        [0xFFFFFFFF, 0x00, 0x00],
        [0xFFFFFFFF, 0x00, 0x00],
        [0x07, 0x00, 0x3CB9998],
        [0xFFFFFFFF, 0x00, 0x00],
    ],
    [
        [0x00, 0x00, 0x39C5490],
        [0x01, 0x00, 0x3A65918],
        [0x02, 0x00, 0x3A76A90],
        [0x05, 0x00, 0x3BF9600],
        [0x06, 0x00, 0x3C8EA58],
        [0xFFFFFFFF, 0x00, 0x00],
        [0x03, 0x00, 0x3B9FCC0],
        [0x04, 0x00, 0x3BA71A0],
        [0xFFFFFFFF, 0x00, 0x00],
        [0xFFFFFFFF, 0x00, 0x00],
        [0x07, 0x00, 0x3CA0400],
        [0xFFFFFFFF, 0x00, 0x00],
    ],
    [
        [0x00, 0x00, 0x68714C8],
        [0xFFFFFFFF, 0x00, 0x00],
        [0xFFFFFFFF, 0x00, 0x00],
        [0xFFFFFFFF, 0x00, 0x00],
        [0xFFFFFFFF, 0x00, 0x00],
        [0xFFFFFFFF, 0x00, 0x00],
        [0xFFFFFFFF, 0x00, 0x00],
        [0xFFFFFFFF, 0x00, 0x00],
        [0xFFFFFFFF, 0x00, 0x00],
        [0xFFFFFFFF, 0x00, 0x00],
        [0xFFFFFFFF, 0x00, 0x00],
        [0xFFFFFFFF, 0x00, 0x00],
    ],
    [
        [0x00, 0x00, 0x39469C8],
        [0x01, 0x00, 0x39E6E50],
        [0x02, 0x00, 0x39F7FC8],
        [0x05, 0x00, 0x3B7AB38],
        [0x06, 0x00, 0x3C0FF90],
        [0xFFFFFFFF, 0x00, 0x00],
        [0x03, 0x00, 0x3B211F8],
        [0x04, 0x00, 0x3B286D8],
        [0xFFFFFFFF, 0x00, 0x00],
        [0xFFFFFFFF, 0x00, 0x00],
        [0x07, 0x00, 0x3C21938],
        [0xFFFFFFFF, 0x00, 0x00],
    ],
];

pub const R599N_484CB0_STATE: [u32; 7] = [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
pub const R599N_484CB0_COUNTER: [u32; 7] = [0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF];
pub const R599N_484CB0_CALLBACK_726C18: [u32; 7] = [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
pub const R599N_484CB0_HI_726C58: [u32; 7] = [
    0x43B04000, 0x43B04000, 0x43B04000, 0x43B04000, 0x43B04000, 0x43B04000, 0x43B04000,
];
pub const R599N_484CB0_LO_726C50: [u32; 7] = [
    0x42FF0000, 0x42FF0000, 0x42FF0000, 0x42FF0000, 0x42FF0000, 0x42FF0000, 0x42FF0000,
];
pub const R599N_484CB0_AFTER_5C2EB4: [u32; 7] = [
    0x3F7FFF00, 0x3F7FFF00, 0x3F7FFF00, 0x3F7FFF00, 0x3F7FFF00, 0x3F7FFF00, 0x3F7FFF00,
];
pub const R599N_484CB0_AFTER_5C2EB8: [u32; 7] = [
    0x37800080, 0x37800080, 0x37800080, 0x37800080, 0x37800080, 0x37800080, 0x37800080,
];

pub const R599N_539F80_REVERSE_7C4CF4: [u32; 7] = [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
pub const R599N_539F80_MODE_7C4BEC: [u32; 7] = [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
pub const R599N_539F80_MODE_7C3D50: [u32; 7] = [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
pub const R599N_539F80_EXTRA_7C3D5C: [u32; 7] = [0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01];
pub const R599N_539F80_PTR_853A70: [u32; 7] = [0x564, 0x564, 0x564, 0x564, 0x564, 0x00, 0x564];
pub const R599N_539F80_SCALE_5B0958: [u32; 7] = [
    0x44F00000, 0x44F00000, 0x43D84000, 0x44F00000, 0x44F00000, 0x43A00000, 0x44F00000,
];
pub const R599N_539F80_SCALE2_5B095C: [u32; 7] = [
    0x44870000, 0x44870000, 0x43870000, 0x44870000, 0x44870000, 0x43700000, 0x44870000,
];
pub const R599N_539F80_LEFT_5B0950: [u32; 7] = [
    0x44B4DA6E, 0x44B4DA6E, 0xC3A2F4D0, 0x44B4DA6E, 0x44B4DA6E, 0x440A906F, 0x44B4DA6E,
];
pub const R599N_539F80_RIGHT_5B0954: [u32; 7] = [
    0xC4B4DA6E, 0xC4B4DA6E, 0xC3A2F4D0, 0xC4B4DA6E, 0xC4B4DA6E, 0xC40A906F, 0xC4B4DA6E,
];
pub const R599N_539F80_DIST_5A9798_BITS: [u64; 7] = [
    0x3FF592CCF6BE37DF,
    0x3FF592CCF6BE37DF,
    0x3FF592CCF6BE37DF,
    0x3FF592CCF6BE37DF,
    0x3FF592CCF6BE37DF,
    0x3FF592CCF6BE37DF,
    0x3FF592CCF6BE37DF,
];
pub const R599N_539F80_RECORD0_65B030: [u32; 7] = [0x02, 0x02, 0x02, 0x02, 0x02, 0x00, 0x02];
pub const R599N_539F80_RECORD0_65F1D0: [u32; 7] = [0x17, 0x17, 0x17, 0x17, 0x17, 0x00, 0x17];
pub const R599N_539F80_FIELD84_65B030: [u32; 7] = [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
pub const R599N_539F80_FIELD84_65F1D0: [u32; 7] = [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
pub const R599N_539F80_853A10: [[u32; 4]; 7] = [
    [0x00, 0xFFFFFFC4, 0xF00, 0x870],
    [0x00, 0xFFFFFFC4, 0xF00, 0x870],
    [0x00, 0xFFFFFFC4, 0xF00, 0x870],
    [0x00, 0xFFFFFFC4, 0xF00, 0x870],
    [0x00, 0xFFFFFFC4, 0xF00, 0x870],
    [0x00, 0x00, 0x280, 0x1E0],
    [0x00, 0xFFFFFFC4, 0xF00, 0x870],
];
pub const R599N_539F80_853A30: [[u32; 8]; 7] = [
    [0x00, 0xFFFFFDE4, 0xF00, 0x870, 0x00, 0x00, 0xF00, 0x438],
    [0x00, 0xFFFFFDE4, 0xF00, 0x870, 0x00, 0x00, 0xF00, 0x438],
    [0x00, 0xFFFFFDE4, 0xF00, 0x870, 0x00, 0x00, 0xF00, 0x438],
    [0x00, 0xFFFFFDE4, 0xF00, 0x870, 0x00, 0x00, 0xF00, 0x438],
    [0x00, 0xFFFFFDE4, 0xF00, 0x870, 0x00, 0x00, 0xF00, 0x438],
    [0x00, 0xFFFFFF88, 0x280, 0x1E0, 0x00, 0x00, 0x280, 0xF0],
    [0x00, 0xFFFFFDE4, 0xF00, 0x870, 0x00, 0x00, 0xF00, 0x438],
];
pub const R599N_539F80_661950_FIRST4: [[u32; 4]; 7] = [
    [0x65B030, 0x00, 0x00, 0x00],
    [0x65B030, 0x00, 0x00, 0x00],
    [0x65B030, 0x00, 0x00, 0x00],
    [0x65B030, 0x00, 0x00, 0x00],
    [0x65B030, 0x00, 0x00, 0x00],
    [0x00, 0x00, 0x00, 0x00],
    [0x65B030, 0x00, 0x65F1D0, 0x00],
];
pub const R599N_539F80_661958_FIRST4: [[u32; 4]; 7] = [
    [0x00, 0x00, 0x00, 0x00],
    [0x00, 0x00, 0x00, 0x00],
    [0x00, 0x00, 0x00, 0x00],
    [0x00, 0x00, 0x00, 0x00],
    [0x00, 0x00, 0x00, 0x00],
    [0x00, 0x00, 0x00, 0x00],
    [0x65F1D0, 0x00, 0x00, 0x00],
];

pub const R599N_587FB0_T50: [[u32; 16]; 7] = [
    [
        0x00, 0xF00000, 0x1CCFF30, 0x188FF24, 0x00, 0xF0, 0xFF3001CC, 0xFF240188, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x3F400000, 0x00, 0x3F400000,
    ],
    [
        0x00, 0xF00000, 0x1CCFF30, 0x188FF24, 0x00, 0xF0, 0xFF3001CC, 0xFF240188, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x3F400000, 0x00, 0x3F400000,
    ],
    [
        0x00, 0xF00000, 0x1CCFF30, 0x188FF24, 0x00, 0xF0, 0xFF3001CC, 0xFF240188, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x3F400000, 0x00, 0x3F400000,
    ],
    [
        0x00, 0xF00000, 0x1CCFF30, 0x188FF24, 0x00, 0xF0, 0xFF3001CC, 0xFF240188, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x3F400000, 0x00, 0x3F400000,
    ],
    [
        0x00, 0xF00000, 0x1CCFF30, 0x188FF24, 0x00, 0xF0, 0xFF3001CC, 0xFF240188, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x3F400000, 0x00, 0x3F400000,
    ],
    [
        0x00, 0xF00000, 0x1CCFF30, 0x188FF24, 0x00, 0xF0, 0xFF3001CC, 0xFF240188, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x3F400000, 0x00, 0x3F400000,
    ],
    [
        0x00, 0xF00000, 0x1CCFF30, 0x188FF24, 0x00, 0xF0, 0xFF3001CC, 0xFF240188, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x3F400000, 0x00, 0x3F400000,
    ],
];
pub const R599N_587FB0_T60: [[u32; 16]; 7] = [
    [
        0x00, 0xF0, 0xFF3001CC, 0xFF240188, 0x00, 0x00, 0x00, 0x00, 0x00, 0x3F400000, 0x00,
        0x3F400000, 0x3F800000, 0x3E800000, 0x3F800000, 0x3E800000,
    ],
    [
        0x00, 0xF0, 0xFF3001CC, 0xFF240188, 0x00, 0x00, 0x00, 0x00, 0x00, 0x3F400000, 0x00,
        0x3F400000, 0x3F800000, 0x3E800000, 0x3F800000, 0x3E800000,
    ],
    [
        0x00, 0xF0, 0xFF3001CC, 0xFF240188, 0x00, 0x00, 0x00, 0x00, 0x00, 0x3F400000, 0x00,
        0x3F400000, 0x3F800000, 0x3E800000, 0x3F800000, 0x3E800000,
    ],
    [
        0x00, 0xF0, 0xFF3001CC, 0xFF240188, 0x00, 0x00, 0x00, 0x00, 0x00, 0x3F400000, 0x00,
        0x3F400000, 0x3F800000, 0x3E800000, 0x3F800000, 0x3E800000,
    ],
    [
        0x00, 0xF0, 0xFF3001CC, 0xFF240188, 0x00, 0x00, 0x00, 0x00, 0x00, 0x3F400000, 0x00,
        0x3F400000, 0x3F800000, 0x3E800000, 0x3F800000, 0x3E800000,
    ],
    [
        0x00, 0xF0, 0xFF3001CC, 0xFF240188, 0x00, 0x00, 0x00, 0x00, 0x00, 0x3F400000, 0x00,
        0x3F400000, 0x00, 0x00, 0x00, 0x00,
    ],
    [
        0x00, 0xF0, 0xFF3001CC, 0xFF240188, 0x00, 0x00, 0x00, 0x00, 0x00, 0x3F400000, 0x00,
        0x3F400000, 0x3F800000, 0x3E800000, 0x3F800000, 0x3E800000,
    ],
];
pub const R599N_587FB0_A12BB0: [[u32; 64]; 7] = [
    [
        0x00, 0x100000, 0x200000, 0x300000, 0x400000, 0x500000, 0x600000, 0x700000, 0xFF800000,
        0xFF900000, 0xFFA00000, 0xFFB00000, 0xFFC00000, 0xFFD00000, 0xFFE00000, 0xFFF00000, 0x00,
        0x80000, 0x100000, 0x180000, 0x200000, 0x280000, 0x300000, 0x380000, 0xFFC00000,
        0xFFC80000, 0xFFD00000, 0xFFD80000, 0xFFE00000, 0xFFE80000, 0xFFF00000, 0xFFF80000, 0x00,
        0x40000, 0x80000, 0xC0000, 0x100000, 0x140000, 0x180000, 0x1C0000, 0xFFE00000, 0xFFE40000,
        0xFFE80000, 0xFFEC0000, 0xFFF00000, 0xFFF40000, 0xFFF80000, 0xFFFC0000, 0x00, 0x20000,
        0x40000, 0x60000, 0x80000, 0xA0000, 0xC0000, 0xE0000, 0xFFF00000, 0xFFF20000, 0xFFF40000,
        0xFFF60000, 0xFFF80000, 0xFFFA0000, 0xFFFC0000, 0xFFFE0000,
    ],
    [
        0x00, 0x100000, 0x200000, 0x300000, 0x400000, 0x500000, 0x600000, 0x700000, 0xFF800000,
        0xFF900000, 0xFFA00000, 0xFFB00000, 0xFFC00000, 0xFFD00000, 0xFFE00000, 0xFFF00000, 0x00,
        0x80000, 0x100000, 0x180000, 0x200000, 0x280000, 0x300000, 0x380000, 0xFFC00000,
        0xFFC80000, 0xFFD00000, 0xFFD80000, 0xFFE00000, 0xFFE80000, 0xFFF00000, 0xFFF80000, 0x00,
        0x40000, 0x80000, 0xC0000, 0x100000, 0x140000, 0x180000, 0x1C0000, 0xFFE00000, 0xFFE40000,
        0xFFE80000, 0xFFEC0000, 0xFFF00000, 0xFFF40000, 0xFFF80000, 0xFFFC0000, 0x00, 0x20000,
        0x40000, 0x60000, 0x80000, 0xA0000, 0xC0000, 0xE0000, 0xFFF00000, 0xFFF20000, 0xFFF40000,
        0xFFF60000, 0xFFF80000, 0xFFFA0000, 0xFFFC0000, 0xFFFE0000,
    ],
    [
        0x00, 0x100000, 0x200000, 0x300000, 0x400000, 0x500000, 0x600000, 0x700000, 0xFF800000,
        0xFF900000, 0xFFA00000, 0xFFB00000, 0xFFC00000, 0xFFD00000, 0xFFE00000, 0xFFF00000, 0x00,
        0x80000, 0x100000, 0x180000, 0x200000, 0x280000, 0x300000, 0x380000, 0xFFC00000,
        0xFFC80000, 0xFFD00000, 0xFFD80000, 0xFFE00000, 0xFFE80000, 0xFFF00000, 0xFFF80000, 0x00,
        0x40000, 0x80000, 0xC0000, 0x100000, 0x140000, 0x180000, 0x1C0000, 0xFFE00000, 0xFFE40000,
        0xFFE80000, 0xFFEC0000, 0xFFF00000, 0xFFF40000, 0xFFF80000, 0xFFFC0000, 0x00, 0x20000,
        0x40000, 0x60000, 0x80000, 0xA0000, 0xC0000, 0xE0000, 0xFFF00000, 0xFFF20000, 0xFFF40000,
        0xFFF60000, 0xFFF80000, 0xFFFA0000, 0xFFFC0000, 0xFFFE0000,
    ],
    [
        0x00, 0x100000, 0x200000, 0x300000, 0x400000, 0x500000, 0x600000, 0x700000, 0xFF800000,
        0xFF900000, 0xFFA00000, 0xFFB00000, 0xFFC00000, 0xFFD00000, 0xFFE00000, 0xFFF00000, 0x00,
        0x80000, 0x100000, 0x180000, 0x200000, 0x280000, 0x300000, 0x380000, 0xFFC00000,
        0xFFC80000, 0xFFD00000, 0xFFD80000, 0xFFE00000, 0xFFE80000, 0xFFF00000, 0xFFF80000, 0x00,
        0x40000, 0x80000, 0xC0000, 0x100000, 0x140000, 0x180000, 0x1C0000, 0xFFE00000, 0xFFE40000,
        0xFFE80000, 0xFFEC0000, 0xFFF00000, 0xFFF40000, 0xFFF80000, 0xFFFC0000, 0x00, 0x20000,
        0x40000, 0x60000, 0x80000, 0xA0000, 0xC0000, 0xE0000, 0xFFF00000, 0xFFF20000, 0xFFF40000,
        0xFFF60000, 0xFFF80000, 0xFFFA0000, 0xFFFC0000, 0xFFFE0000,
    ],
    [
        0x00, 0x100000, 0x200000, 0x300000, 0x400000, 0x500000, 0x600000, 0x700000, 0xFF800000,
        0xFF900000, 0xFFA00000, 0xFFB00000, 0xFFC00000, 0xFFD00000, 0xFFE00000, 0xFFF00000, 0x00,
        0x80000, 0x100000, 0x180000, 0x200000, 0x280000, 0x300000, 0x380000, 0xFFC00000,
        0xFFC80000, 0xFFD00000, 0xFFD80000, 0xFFE00000, 0xFFE80000, 0xFFF00000, 0xFFF80000, 0x00,
        0x40000, 0x80000, 0xC0000, 0x100000, 0x140000, 0x180000, 0x1C0000, 0xFFE00000, 0xFFE40000,
        0xFFE80000, 0xFFEC0000, 0xFFF00000, 0xFFF40000, 0xFFF80000, 0xFFFC0000, 0x00, 0x20000,
        0x40000, 0x60000, 0x80000, 0xA0000, 0xC0000, 0xE0000, 0xFFF00000, 0xFFF20000, 0xFFF40000,
        0xFFF60000, 0xFFF80000, 0xFFFA0000, 0xFFFC0000, 0xFFFE0000,
    ],
    [
        0x00, 0x100000, 0x200000, 0x300000, 0x400000, 0x500000, 0x600000, 0x700000, 0xFF800000,
        0xFF900000, 0xFFA00000, 0xFFB00000, 0xFFC00000, 0xFFD00000, 0xFFE00000, 0xFFF00000, 0x00,
        0x80000, 0x100000, 0x180000, 0x200000, 0x280000, 0x300000, 0x380000, 0xFFC00000,
        0xFFC80000, 0xFFD00000, 0xFFD80000, 0xFFE00000, 0xFFE80000, 0xFFF00000, 0xFFF80000, 0x00,
        0x40000, 0x80000, 0xC0000, 0x100000, 0x140000, 0x180000, 0x1C0000, 0xFFE00000, 0xFFE40000,
        0xFFE80000, 0xFFEC0000, 0xFFF00000, 0xFFF40000, 0xFFF80000, 0xFFFC0000, 0x00, 0x20000,
        0x40000, 0x60000, 0x80000, 0xA0000, 0xC0000, 0xE0000, 0xFFF00000, 0xFFF20000, 0xFFF40000,
        0xFFF60000, 0xFFF80000, 0xFFFA0000, 0xFFFC0000, 0xFFFE0000,
    ],
    [
        0x00, 0x100000, 0x200000, 0x300000, 0x400000, 0x500000, 0x600000, 0x700000, 0xFF800000,
        0xFF900000, 0xFFA00000, 0xFFB00000, 0xFFC00000, 0xFFD00000, 0xFFE00000, 0xFFF00000, 0x00,
        0x80000, 0x100000, 0x180000, 0x200000, 0x280000, 0x300000, 0x380000, 0xFFC00000,
        0xFFC80000, 0xFFD00000, 0xFFD80000, 0xFFE00000, 0xFFE80000, 0xFFF00000, 0xFFF80000, 0x00,
        0x40000, 0x80000, 0xC0000, 0x100000, 0x140000, 0x180000, 0x1C0000, 0xFFE00000, 0xFFE40000,
        0xFFE80000, 0xFFEC0000, 0xFFF00000, 0xFFF40000, 0xFFF80000, 0xFFFC0000, 0x00, 0x20000,
        0x40000, 0x60000, 0x80000, 0xA0000, 0xC0000, 0xE0000, 0xFFF00000, 0xFFF20000, 0xFFF40000,
        0xFFF60000, 0xFFF80000, 0xFFFA0000, 0xFFFC0000, 0xFFFE0000,
    ],
];

pub const R599N_587FB0_VECTOR_INPUT: [u8; 30] = [
    0x52, 0x10, 0x19, 0x50, 0x87, 0xBE, 0xF5, 0x2C, 0x63, 0x9A, 0xD1, 0x08, 0x3F, 0x76, 0xAD, 0xE4,
    0x1B, 0x52, 0x89, 0xC0, 0xF7, 0x2E, 0x65, 0x9C, 0xD3, 0x0A, 0x41, 0x78, 0xAF, 0xE6,
];
pub const R599N_587FB0_VECTOR_OUT: [i16; 56] = [
    2048, -28672, 10240, 14016, -14464, 11617, -10240, 1294, -15608, 13366, 4096, 6581, -2345,
    13253, -14336, -6110, -8343, -17651, 0, 6015, -1678, 21053, 14336, -8018, -13862, 21735, -4096,
    -3583, -10948, 20958, 10240, -16774, -26648, -10306, -8192, -4890, -27031, 28258, 4096, -18979,
    -13054, 28953, -14336, -14475, -18383, 28289, 0, -27520, -9043, -2803, 14336, -15445, -20766,
    -29572, -4096, -16013,
];
// Round645 w2: the dump code at 0x588024/0x58802a builds **two** ramp banks from
// block[1]: high nibble -> lane 0, low nibble -> lane 1.  The old model used
// block[1]>>4 for both lanes (only lane 0 happened to match).
pub const R599N_587FB0_VECTOR_STATE: [u32; 2] = [0xF000_AEE2, 0xC173_8C7C];

pub const R599N_451380_KIND_OPCODE: [u32; 8] = [0x01, 0x02, 0x02, 0x02, 0x02, 0x01, 0x01, 0x28];
pub const R599N_451380_ENTRY_PTRS: [u32; 8] = [
    0x679678, 0x6796A0, 0x679748, 0x679754, 0x67BA04, 0x67BAB0, 0x67BB1C, 0x5B06D8,
];
pub const R599N_451380_ENTRIES: [[[u32; 8]; 7]; 7] = [
    [
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
    ],
    [
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
    ],
    [
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
    ],
    [
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
    ],
    [
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
    ],
    [
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
    ],
    [
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
    ],
];

pub const R599N_52E0F0_STRM_MAGIC: u32 = 0x4D525453;
/// Round 639: a full mapped-range byte scan for the literal `STRM` found
/// exactly one self-consistent header per dump: `u32[va]==magic`,
/// `u32[va+0x19c4]==va` and `u32[va+0x19c4+8]==0`.  Code/stack byte hits do
/// not satisfy the back-pointer.  Order matches `kit.NAMES`.
pub const R599N_52E0F0_VALID_HEADERS_PER_DUMP: [u32; 7] = [1; 7];
pub const R599N_52E0F0_HEADER: [u32; 7] = [
    0x536F964, 0x29DF964, 0x2A8F964, 0x29FF964, 0x29DF964, 0x29DF964, 0x295F964,
];
pub const R599N_52E0F0_STATE: [u32; 7] = [
    0x5371328, 0x29E1328, 0x2A91328, 0x2A01328, 0x29E1328, 0x29E1328, 0x2961328,
];
pub const R599N_52E0F0_STATE_DWORDS: [[u32; 8]; 7] = [
    [
        0x536F964, 0x01, 0x00, 0x5374B64, 0x100, 0x64C, 0x5CC, 0xFD7FFF1C,
    ],
    [
        0x29DF964, 0x01, 0x00, 0x2A10BD0, 0x6C444353, 0x64C, 0x5CC, 0x5C90FAB,
    ],
    [
        0x2A8F964, 0x01, 0x00, 0x2AC0BD0, 0x6C444353, 0x64C, 0x5CC, 0xFAF1F838,
    ],
    [
        0x29FF964, 0x01, 0x00, 0x2A1AEB0, 0x100, 0x64C, 0x5CC, 0xA5CFBC6,
    ],
    [
        0x29DF964, 0x01, 0x00, 0x29FAEB0, 0x100, 0x64C, 0x5CC, 0xFC300B09,
    ],
    [
        0x29DF964, 0x01, 0x00, 0x2A0CD78, 0x100, 0x64C, 0x5CC, 0xF6EDFEA9,
    ],
    [
        0x295F964, 0x01, 0x00, 0x2966A80, 0x100, 0x64C, 0x5CC, 0x5C90FAB,
    ],
];
pub const R599N_52E0F0_BLOCK_DWORDS: [[u32; 4]; 7] = [
    [0x100, 0x62C, 0x5B0, 0x305FB91],
    [0x100, 0x62C, 0x5B0, 0x520F8AA],
    [0x100, 0x62C, 0x5B0, 0x17D109E],
    [0x100, 0x64C, 0x5CC, 0xDFFEDF50],
    [0x100, 0x64C, 0x5CC, 0xE884EE97],
    [0x100, 0x64C, 0x5CC, 0xFEFF046C],
    [0x100, 0x64C, 0x5CC, 0x8870451],
];

// ===========================================================================
// sub_49C440 (audio channel field writer)
// ===========================================================================

/// `sub_496720`/`sub_4966E0` clamp: signed-bit test `> 1.0` then `f < 0.0`.
/// Both dump-observed fields are already in [0,1], so both clamps are identity.
pub fn r599n_49c440_clamp_bits(bits: u32) -> u32 {
    if bits as i32 > 0x3F80_0000 {
        0x3F80_0000
    } else if f32::from_bits(bits) < 0.0 {
        0
    } else {
        bits
    }
}

/// `sub_466090` raw volume for `sub_4724C0`: read byte `obj+903+4*id+off`,
/// widen through f64 `*0.05` (dbl_5944BB), then round to f32.
pub fn r599n_49c440_raw_volume_bits(byte: u8) -> u32 {
    ((f64::from(byte) * 0.05) as f32).to_bits()
}

/// The five ids in call order are 1,0,2,3,4 for targets 0..4.
pub const R599N_49C440_IDS: [usize; 5] = [1, 0, 2, 3, 4];

// ===========================================================================
// sub_46F020 (release dispatcher)
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R599n46f020Action {
    GateOff,
    SumThree,
    ReleaseSwap,
    Release444,
    Loop16,
    ReleaseSlot(u32),
    Zero,
}

/// Instruction-level dispatch table of 0x46F020..0x46F17E.
pub fn r599n_46f020_action(arg: u32, gate: u32) -> R599n46f020Action {
    if gate == 0 {
        return R599n46f020Action::GateOff;
    }
    if arg == 19 {
        return R599n46f020Action::SumThree;
    }
    if arg == 17 {
        return R599n46f020Action::ReleaseSwap;
    }
    if arg == 18 {
        return R599n46f020Action::Release444;
    }
    if arg == 16 {
        return R599n46f020Action::Loop16;
    }
    if arg > 19 {
        return R599n46f020Action::Zero;
    }
    R599n46f020Action::ReleaseSlot(arg)
}

/// 0x46F190 returns 1 iff EAX (the virtual call's return value) is 0 or 1.
pub fn r599n_46f190(rc: i32) -> bool {
    rc == 0 || rc == 1
}

/// Full dispatcher model. `release` stands in for the virtual call at
/// `[vtable+0x1c]` and returns its EAX value.
pub fn r599n_46f020_dispatch<F: FnMut(u32) -> i32>(
    arg: u32,
    gate: u32,
    slot_mask: u32,
    fswap: bool,
    has_444: bool,
    release: &mut F,
) -> i32 {
    if gate == 0 {
        return 0;
    }
    let ok = |rc: i32| -> i32 {
        if r599n_46f190(rc) {
            1
        } else {
            0
        }
    };
    if arg == 19 {
        let a = r599n_46f020_dispatch(17, gate, slot_mask, fswap, has_444, release);
        let b = r599n_46f020_dispatch(18, gate, slot_mask, fswap, has_444, release);
        let c = r599n_46f020_dispatch(16, gate, slot_mask, fswap, has_444, release);
        return a.wrapping_add(b).wrapping_add(c);
    }
    match arg {
        17 => {
            if fswap {
                ok(release(17))
            } else {
                0
            }
        }
        18 => {
            if has_444 {
                ok(release(18))
            } else {
                0
            }
        }
        16 => {
            let mut acc = 0i32;
            for i in 0..16u32 {
                if slot_mask & (1 << i) != 0 && r599n_46f190(release(i)) {
                    acc += 1;
                }
            }
            acc
        }
        a if a > 19 => 0,
        a => {
            if a < 16 && slot_mask & (1 << a) != 0 {
                ok(release(a))
            } else {
                0
            }
        }
    }
}

// ===========================================================================
// sub_4206F0 (BNK library name + table slot)
// ===========================================================================

/// A success slot is (v16, 0, v14); a failed lookup is (-1, 0, 0). The three
/// dwords live at 5CF098 + 12*i, 5CF098 + 12*i + 4 and 5CF0A0 + 12*i (which is
/// 5CF098 + 12*i + 8), so the decompiler's two array names overlap.
pub fn r599n_4206f0_entry(
    enabled: bool,
    lookup_ok: bool,
    first: u32,
    handle: u32,
) -> Option<[u32; 3]> {
    if !enabled {
        None
    } else if lookup_ok {
        Some([first, 0, handle])
    } else {
        Some([0xFFFF_FFFF, 0, 0])
    }
}

pub fn r599n_4206f0_bnk_name(stem: &str) -> String {
    let mut s = String::from(stem);
    s.push_str(".bnk");
    s
}

// ===========================================================================
// sub_484CB0 (state-machine step, gain ramp constants)
// ===========================================================================

pub const R599N_484CB0_ENTRY: [u32; 2] = [0x0000_0000, 0x3F7F_FF00];
pub const R599N_484CB0_EXIT: [u32; 2] = [0x3F7F_FF00, 0x3780_0080];
pub const R599N_484CB0_HANDLER_RET: i32 = 0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R599n484cb0Outcome {
    pub counter: u32,
    pub ret: i32,
    pub entry: [u32; 2],
    pub exit: [u32; 2],
}

/// x87 `fld hi; fsub lo; fistp` under the default round-to-nearest mode.
pub fn r599n_484cb0_span_bits(hi: u32, lo: u32) -> i32 {
    let span = f32::from_bits(hi) - f32::from_bits(lo);
    span.round_ties_even() as i32
}

/// `if (dword_726C9C[0] < 255) { += 20; clamp to 255 }`.
pub fn r599n_484cb0_counter_step(v: u32) -> u32 {
    if v < 255 {
        (v + 20).min(255)
    } else {
        v
    }
}

/// The body the 7/7 dumps take: state 726C14 == 0 -> switch default, v6=0,
/// no handler call (even though 726C18 is also 0), returns 0 after replacing
/// the two globals twice around sub_484610.
pub fn r599n_484cb0_observed_path(counter: u32, hi: u32, lo: u32) -> R599n484cb0Outcome {
    let _span = r599n_484cb0_span_bits(hi, lo);
    R599n484cb0Outcome {
        counter: r599n_484cb0_counter_step(counter),
        ret: R599N_484CB0_HANDLER_RET,
        entry: R599N_484CB0_ENTRY,
        exit: R599N_484CB0_EXIT,
    }
}

// ===========================================================================
// sub_539F80 (stereo gain writer)
// ===========================================================================

/// sub_539E10: 0 -> 90, 1 -> 75, other nonzero -> 90; +15 if 7C3D5C != 0.
pub fn r599n_539e10(mode_7c3d50: u32, extra_7c3d5c: u32) -> u32 {
    let mut v = if mode_7c3d50 == 1 { 75 } else { 90 };
    if extra_7c3d5c != 0 {
        v += 15;
    }
    v
}

/// Gain writes guarded by `dword [record+0x54] & 0x7fffffff != 0`.
/// Returns `(left, right)` f32 values or None when the guard skips the update.
pub fn r599n_539f80_gains(
    scale: f32,
    scale2: f32,
    field84_bits: u32,
    dist_bits: u64,
    reverse: bool,
) -> Option<(f32, f32)> {
    if field84_bits & 0x7FFF_FFFF == 0 {
        return None;
    }
    let f = f32::from_bits(field84_bits);
    let dist = f64::from_bits(dist_bits);
    // `fld scale; fmul [rec+54]; fstp [5B0950]` -> one f32 rounding.
    let left = scale * f;
    // `fld scale2; fchs; fmul [rec+54]; fmul qword [5A9798]; fstp [5B0954]`.
    let right = (-f64::from(scale2) * f64::from(f) * dist) as f32;
    let left = if reverse { -left } else { left };
    Some((left, right))
}

// ===========================================================================
// sub_587FB0 (28-frame stereo ADPCM-style block decoder, MMX model)
// ===========================================================================

pub const R599N_587FB0_FRAMES_PER_BLOCK: usize = 28;
pub const R599N_587FB0_INPUT_BYTES_PER_BLOCK: usize = 30;
pub const R599N_587FB0_OUTPUT_WORDS_PER_BLOCK: usize = 56;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R599n587fb0State {
    /// a1[1] and a1[2]: two dwords, each holding two i16 history lanes.
    pub lanes: [u32; 2],
}

fn r599n_pmaddwd_dword(a: u32, b: u32) -> u32 {
    let alo = a as u16 as i16 as i32;
    let ahi = (a >> 16) as u16 as i16 as i32;
    let blo = b as u16 as i16 as i32;
    let bhi = (b >> 16) as u16 as i16 as i32;
    alo.wrapping_mul(blo).wrapping_add(ahi.wrapping_mul(bhi)) as u32
}

/// Decodes one 30-byte block into 28 stereo i16 frames (56 words, 112 bytes)
/// and updates the two history dwords. Plain integer/bit arithmetic that
/// mirrors the 16-bit `pmaddwd`/`paddd`/shift/mask sequence in 0x587FB0:
/// byte 0 nibbles pick coefficient indices in T50/T60, byte 1 high nibble
/// picks lane 0's 16-dword A12BB0 ramp bank and its low nibble picks lane 1's
/// bank (0x588017..0x58802a: two separate `<<6` bank offsets), bytes 2..29
/// carry one nibble per lane per sample.
pub fn r599n_587fb0_decode_block(
    state: &mut R599n587fb0State,
    block: &[u8],
    t50: &[u32; 16],
    t60: &[u32; 16],
    ramp: &[u32; 64],
) -> [i16; 56] {
    assert!(block.len() >= 30);
    let hi = usize::from(block[0] >> 4);
    let lo = usize::from(block[0] & 0x0F);
    let bank = [usize::from(block[1] >> 4), usize::from(block[1] & 0x0F)];
    assert!(bank[0] < 4 && bank[1] < 4);
    let bank = [bank[0] * 16, bank[1] * 16];
    let c50 = [t50[hi], t50[lo]];
    let c60 = [t60[hi], t60[lo]];
    let mut out = [0i16; 56];
    for k in 0..14usize {
        let b0 = block[2 + 2 * k];
        let b1 = block[3 + 2 * k];
        let q = [
            ramp[bank[0] + usize::from(b0 >> 4)],
            ramp[bank[1] + usize::from(b0 & 0x0F)],
        ];
        let mut n = [0u32; 2];
        for j in 0..2 {
            let sum = r599n_pmaddwd_dword(state.lanes[j], c50[j]).wrapping_add(q[j]);
            n[j] = (state.lanes[j] & 0xFFFF_0000) | ((sum >> 8) & 0xFFFF);
        }
        let q2 = [
            ramp[bank[0] + usize::from(b1 >> 4)],
            ramp[bank[1] + usize::from(b1 & 0x0F)],
        ];
        let mut m = [0u32; 2];
        let mut hiw = [0i16; 2];
        for j in 0..2 {
            let sum = r599n_pmaddwd_dword(n[j], c60[j]).wrapping_add(q2[j]);
            m[j] = (n[j] & 0xFFFF) | ((sum << 8) & 0xFFFF_0000);
            hiw[j] = ((sum >> 8) & 0xFFFF) as u16 as i16;
        }
        out[k * 4] = (n[0] & 0xFFFF) as u16 as i16;
        out[k * 4 + 1] = (n[1] & 0xFFFF) as u16 as i16;
        out[k * 4 + 2] = hiw[0];
        out[k * 4 + 3] = hiw[1];
        state.lanes = m;
    }
    out
}

/// One outer loop iteration: `*a1 -= 28; v1 += 30; v2 += 112`.
pub fn r599n_587fb0_count_step(count: i32) -> i32 {
    count.wrapping_sub(28)
}

// ===========================================================================
// sub_451380 (entry key match, clear and commit loop)
// ===========================================================================

/// Precheck at 0x4513b4: `if (dword_5B0718[kind]==1 && a4!=null) return 0;`.
pub fn r599n_451380_early_zero(kind_opcode: u32, key2_present: bool) -> bool {
    kind_opcode == 1 && key2_present
}

/// `if (entry[0]!=0) { v10 = a2==null || *a2==entry[0]; ... }`.
/// All seven dump entry structs have entry[0]==0, so this is always false.
pub fn r599n_451380_entry_matches(
    key1: Option<u32>,
    key2: Option<u32>,
    entry_first: u32,
    entry_second: u32,
) -> bool {
    if entry_first == 0 {
        return false;
    }
    key1.map_or(true, |k| k == entry_first) && key2.map_or(true, |k| k == entry_second)
}

/// Result of the loop when entry[0]==0 (as observed in all 7 dumps): the
/// `entry[0]!=0` body is skipped for every i, so only the early kind==1 check
/// can return 0; otherwise the loop ends with EAX=1.
pub fn r599n_451380_zero_entry_result(kind: usize, key2_present: bool) -> i32 {
    if r599n_451380_early_zero(R599N_451380_KIND_OPCODE[kind], key2_present) {
        0
    } else {
        1
    }
}

/// Round 646 x5: observable result of the whole `sub_451380` body over a
/// scripted file enumeration (`4536F0`) and commit (`453660`).  The enumeration
/// entries are the (first, second) dword pairs written into the dump's static
/// entry slot; `None` returns 0 (end of enumeration).  `commit_results[i]` is
/// the EAX returned by the i-th `sub_453660` call (default 0).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R646X5_451380Run {
    pub ret: i32,
    /// 1-based loop indices whose record was cleared (`*v8 = 0`).
    pub cleared: Vec<usize>,
    /// 1-based loop indices for which `sub_453660` was called.
    pub commits: Vec<usize>,
    /// Number of `sub_4500D0` table-clear calls (kind==1).
    pub clear_table_calls: u32,
    pub called_453800: bool,
}

/// Full-loop model used by the Round 646 x5 dump-code oracle for 451380.
pub fn r646_x5_451380_run(
    kind: usize,
    key1: Option<u32>,
    key2: Option<u32>,
    records: &[Option<(u32, u32)>],
    commit_results: &[i32],
    ret_453800: i32,
) -> R646X5_451380Run {
    let mut out = R646X5_451380Run {
        ret: 0,
        cleared: Vec::new(),
        commits: Vec::new(),
        clear_table_calls: 0,
        called_453800: false,
    };
    if key1.is_none() && key2.is_none() {
        if kind == 1 {
            out.clear_table_calls += 1;
        }
        out.called_453800 = true;
        out.ret = ret_453800;
        return out;
    }
    if r599n_451380_early_zero(R599N_451380_KIND_OPCODE[kind], key2.is_some()) {
        return out;
    }
    for (idx, rec) in records.iter().enumerate() {
        let Some((first, second)) = *rec else { break };
        if !r599n_451380_entry_matches(key1, key2, first, second) {
            continue;
        }
        out.cleared.push(idx + 1);
        out.commits.push(idx + 1);
        // The oracle's scripted 453660 return repeats its last value (or 0
        // when the script is empty), so a second match sees the same result.
        let commit = if commit_results.is_empty() {
            0
        } else {
            commit_results[(out.commits.len() - 1).min(commit_results.len() - 1)]
        };
        if kind == 1 {
            out.clear_table_calls += 1;
        }
        if commit == 0 {
            return out;
        }
    }
    out.ret = 1;
    out
}

// ===========================================================================
// sub_52E0F0 (STRM block cursor)
// ===========================================================================

pub const R599N_52E0F0_STATE_HEADER_DELTA: u32 = 0x19C4;
pub const R599N_52E0F0_ERROR_LITERAL: &str = "STREAM_get - invalid stream handle";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R599n52e0f0Gate {
    BadMagic,
    Empty,
    NeedsBlockWalk,
}

/// sub_52C700 magic check followed by `v3[2] != 0`.
pub fn r599n_52e0f0_gate(magic: u32, remaining: u32) -> R599n52e0f0Gate {
    if magic != R599N_52E0F0_STRM_MAGIC {
        R599n52e0f0Gate::BadMagic
    } else if remaining == 0 {
        R599n52e0f0Gate::Empty
    } else {
        R599n52e0f0Gate::NeedsBlockWalk
    }
}

/// `v6 = *(u32*)(block+4) & 0xFFFFFF` and the rewritten block size field.
pub fn r599n_52e0f0_block_size(block_size_word: u32) -> u32 {
    block_size_word & 0x00FF_FFFF
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r599n_code_hashes_pin_the_same_bytes_in_all_seven_dumps() {
        assert_eq!(r599n_fnv1a64(&R599N_49C440_CODE), R599N_49C440_FNV1A64);
        assert_eq!(r599n_fnv1a64(&R599N_46F020_CODE), R599N_46F020_FNV1A64);
        assert_eq!(r599n_fnv1a64(&R599N_4206F0_CODE), R599N_4206F0_FNV1A64);
        assert_eq!(r599n_fnv1a64(&R599N_484CB0_CODE), R599N_484CB0_FNV1A64);
        assert_eq!(r599n_fnv1a64(&R599N_539F80_CODE), R599N_539F80_FNV1A64);
        assert_eq!(r599n_fnv1a64(&R599N_587FB0_CODE), R599N_587FB0_FNV1A64);
        assert_eq!(r599n_fnv1a64(&R599N_451380_CODE), R599N_451380_FNV1A64);
        assert_eq!(r599n_fnv1a64(&R599N_52E0F0_CODE), R599N_52E0F0_FNV1A64);
        // The 52E0F0 body has three variants across the seven dumps.
        assert_eq!(R599N_52E0F0_FNV1A64_ALL[0], 0x75B977B939418C3A);
        for i in 1..5 {
            assert_eq!(R599N_52E0F0_FNV1A64_ALL[i], 0x107D77A35ACB5F3A_u64);
        }
        for i in 5..7 {
            assert_eq!(R599N_52E0F0_FNV1A64_ALL[i], 0x01D2DD35E5C629C2_u64);
        }
    }

    #[test]
    fn r599n_49c440_targets_fields_and_volume_table_window() {
        assert_eq!(R599N_49C440_7C4CDC, [0u32; 7]);
        assert_eq!(R599N_49C440_7C4B40, [10u32; 7]);
        assert_eq!(
            R599N_49C440_TARGET_PTRS,
            [0x6BB28C, 0x6BB3A4, 0x6BB4BC, 0x6BB5D4, 0x6BB6EC]
        );
        for d in 0..7 {
            assert_eq!(R599N_49C440_TARGET_PTRS_ALL[d], R599N_49C440_TARGET_PTRS);
            assert_eq!(R599N_49C440_FIELD88[d], [0x3E99999A_u32; 5]);
            assert_eq!(R599N_49C440_FIELD92[d], [0x3F333333_u32; 5]);
        }
        assert_eq!(R599N_49C440_IDS, [1usize, 0, 2, 3, 4]);
        for &b in R599N_49C440_FIELD88[0]
            .iter()
            .chain(R599N_49C440_FIELD92[0].iter())
        {
            assert_eq!(r599n_49c440_clamp_bits(b), b);
        }
        assert_eq!(r599n_49c440_clamp_bits(0x3F80_0001), 0x3F80_0000);
        assert_eq!(r599n_49c440_clamp_bits(0xBF80_0000), 0x0000_0000);
        assert_eq!(r599n_49c440_clamp_bits(0x8000_0000), 0x8000_0000);
        assert_eq!(r599n_49c440_clamp_bits(0), 0);
        assert_eq!(r599n_49c440_clamp_bits(0x3F80_0000), 0x3F80_0000);
        for &bits in R599N_49C440_VOLUME_DBL_BITS.iter() {
            assert_eq!(bits, 0x3FA999999999999A);
        }
        assert_eq!(r599n_49c440_raw_volume_bits(14), 0x3F333333);
        // The 1024-byte window differs in 4 bytes (offsets 67,68,71,72) in
        // the other six dumps; the first 64 bytes are identical.
        assert!(!R599N_49C440_VOLUME_BYTES_ALL_IDENTICAL);
    }

    #[test]
    fn r599n_49c440_observed_07_not_produced_by_volume_table() {
        // If 49C440 wrote +92, then for ids [1,0,2,3,4] the same offset v11
        // into the 1024-byte volume window would have to give 0.7 five times.
        let mut any = false;
        for off in 0..(1024 - 16) {
            let mut all = true;
            for &id in R599N_49C440_IDS.iter() {
                let b = R599N_49C440_VOLUME_BYTES[off + 4 * id];
                if r599n_49c440_raw_volume_bits(b) != 0x3F333333 {
                    all = false;
                    break;
                }
            }
            if all {
                any = true;
            }
        }
        assert!(!any);
        assert_eq!(
            &R599N_49C440_VOLUME_BYTES[0..12],
            &[13, 13, 13, 15, 17, 17, 18, 19, 16, 18, 19, 19]
        );
        assert_eq!(f32::from_bits(R599N_49C440_FIELD88[0][0]), 0.3_f32);
        assert_eq!(f32::from_bits(R599N_49C440_FIELD92[0][0]), 0.7_f32);
    }

    #[test]
    fn r648_49c440_dump_code_oracle_volume_table_writes() {
        // Observed-state oracle on dump code + dump memory (all 7 dumps):
        // 4510F0 returns 0 (Car.CDB scans from record #1 -> EOF; cache keys
        // all -1), v11=0, then the real body writes the raw volume bytes.
        assert_eq!(R648_49C440_ORACLE_68A15C_0, -1);
        assert_eq!(
            R648_49C440_ORACLE_VOLUME_BYTES,
            [
                R599N_49C440_VOLUME_BYTES[0],
                R599N_49C440_VOLUME_BYTES[4],
                R599N_49C440_VOLUME_BYTES[8],
                R599N_49C440_VOLUME_BYTES[12],
                R599N_49C440_VOLUME_BYTES[16],
            ]
        );
        // bytes are indexed by raw volume id; channel order is [1,0,2,3,4].
        let by_id = R648_49C440_ORACLE_VOLUME_BYTES;
        for d in 0..7 {
            let mut expect = [0u32; 5];
            for (slot, &id) in R599N_49C440_IDS.iter().enumerate() {
                expect[slot] = r599n_49c440_raw_volume_bits(by_id[id]);
                assert_eq!(r599n_49c440_clamp_bits(expect[slot]), expect[slot]);
            }
            assert_eq!(expect, R648_49C440_ORACLE_FIELD92[d]);
            assert_eq!(R648_49C440_ORACLE_FIELD88[d], [0u32; 5]);
        }
        assert_eq!(
            R648_49C440_ORACLE_FIELD92[0],
            [
                0x3F59_999A,
                0x3F26_6666,
                0x3F4C_CCCD,
                0x3EE6_6666,
                0x3F40_0000
            ]
        );
        assert_eq!(f32::from_bits(R648_49C440_ORACLE_FIELD92[0][0]), 0.85_f32);
        assert_eq!(f32::from_bits(R648_49C440_ORACLE_FIELD92[0][1]), 0.65_f32);
        assert_eq!(f32::from_bits(R648_49C440_ORACLE_FIELD92[0][2]), 0.8_f32);
        assert_eq!(f32::from_bits(R648_49C440_ORACLE_FIELD92[0][3]), 0.45_f32);
        assert_eq!(f32::from_bits(R648_49C440_ORACLE_FIELD92[0][4]), 0.75_f32);
        // The stale stored 0.3/0.7 pair is not the result of running the body
        // in this captured state; it is what it is (7/7 dumps).
        for d in 0..7 {
            assert_eq!(R599N_49C440_FIELD88[d], [0x3E99_999A; 5]);
            assert_eq!(R599N_49C440_FIELD92[d], [0x3F33_3333; 5]);
            assert_ne!(R648_49C440_ORACLE_FIELD92[d], R599N_49C440_FIELD92[d]);
        }
    }

    #[test]
    fn r599n_46f020_dump_gate_slot_mask_and_dispatch() {
        assert!(R599N_46F020_GATE_68943C.iter().all(|&g| g != 0));
        assert_eq!(R599N_46F020_DWORD_689444, [0u32; 7]);
        assert!(R599N_46F020_FSWAP_689440.iter().all(|&g| g != 0));
        assert_eq!(R599N_46F020_SLOT_MASK, [1u32; 7]);
        for d in 0..7 {
            assert_ne!(R599N_46F020_SLOT0_PTR[d], 0);
            assert_ne!(R599N_46F020_SLOT0_VT[d], 0);
            assert_ne!(R599N_46F020_SLOT0_VFN[d], 0);
            assert_eq!(R599N_46F020_FSWAP_VT[d], R599N_46F020_SLOT0_VT[d]);
            assert_eq!(R599N_46F020_FSWAP_VFN[d], R599N_46F020_SLOT0_VFN[d]);
        }
        assert_eq!(R599N_46F020_SLOT0_VFN[0], 0x74C355E0);
        assert_eq!(R599N_46F020_SLOT0_VFN[1], 0x74C655E0);
        assert_eq!(R599N_46F020_SLOT0_VFN[5], 0x73C155E0);

        assert_eq!(r599n_46f020_action(18, 0), R599n46f020Action::GateOff);
        assert_eq!(r599n_46f020_action(19, 1), R599n46f020Action::SumThree);
        assert_eq!(r599n_46f020_action(17, 1), R599n46f020Action::ReleaseSwap);
        assert_eq!(r599n_46f020_action(18, 1), R599n46f020Action::Release444);
        assert_eq!(r599n_46f020_action(16, 1), R599n46f020Action::Loop16);
        assert_eq!(r599n_46f020_action(20, 1), R599n46f020Action::Zero);
        assert_eq!(r599n_46f020_action(0, 1), R599n46f020Action::ReleaseSlot(0));

        assert!(r599n_46f190(0));
        assert!(r599n_46f190(1));
        assert!(!r599n_46f190(2));
        assert!(!r599n_46f190(-1));

        let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::<u32>::new()));
        let seen_c = std::rc::Rc::clone(&seen);
        let mut rc_zero = move |a: u32| -> i32 {
            seen_c.borrow_mut().push(a);
            0
        };
        assert_eq!(
            r599n_46f020_dispatch(18, 1, 1, true, false, &mut rc_zero),
            0
        );
        assert_eq!(
            r599n_46f020_dispatch(20, 1, 1, true, false, &mut rc_zero),
            0
        );
        assert_eq!(
            r599n_46f020_dispatch(16, 1, 1, true, false, &mut rc_zero),
            1
        );
        assert_eq!(r599n_46f020_dispatch(0, 1, 1, true, false, &mut rc_zero), 1);
        assert_eq!(r599n_46f020_dispatch(1, 1, 1, true, false, &mut rc_zero), 0);
        assert_eq!(
            r599n_46f020_dispatch(19, 1, 1, true, false, &mut rc_zero),
            2
        );
        seen.borrow_mut().clear();
        assert_eq!(
            r599n_46f020_dispatch(16, 1, 1, true, false, &mut rc_zero),
            1
        );
        assert_eq!(*seen.borrow(), vec![0]);
        seen.borrow_mut().clear();
        assert_eq!(
            r599n_46f020_dispatch(19, 1, 1, true, false, &mut rc_zero),
            2
        );
        assert_eq!(*seen.borrow(), vec![17, 0]);

        let mut rc_fail = |_a: u32| -> i32 { -1 };
        assert_eq!(
            r599n_46f020_dispatch(16, 1, 1, true, false, &mut rc_fail),
            0
        );
        assert_eq!(
            r599n_46f020_dispatch(19, 1, 1, true, false, &mut rc_fail),
            0
        );
        assert_eq!(
            r599n_46f020_dispatch(16, 0, 1, true, false, &mut rc_zero),
            0
        );
    }

    #[test]
    fn r599n_4206f0_table_slots_match_dump_and_bnk_literal() {
        assert_eq!(R599N_4206F0_ENABLED, [1u32; 7]);
        assert_eq!(r599n_4206f0_bnk_name("CARS"), "CARS.bnk");
        let want_mask =
            (1 << 0) | (1 << 1) | (1 << 2) | (1 << 3) | (1 << 4) | (1 << 6) | (1 << 7) | (1 << 10);
        for d in 0..7 {
            let mut mask = 0u32;
            for i in 0..12usize {
                let e = R599N_4206F0_ENTRIES[d][i];
                assert_eq!(e[1], 0, "second dword always zero");
                if e[0] == 0xFFFF_FFFF {
                    assert_eq!(e[2], 0);
                    assert_eq!(e, [0xFFFF_FFFF, 0, 0]);
                } else {
                    assert_ne!(e[2], 0);
                    mask |= 1 << i;
                }
            }
            if d == 5 {
                assert_eq!(mask, 1);
                assert_eq!(R599N_4206F0_ENTRIES[d][0], [0, 0, 0x68714C8]);
            } else {
                assert_eq!(mask, want_mask);
            }
        }
        assert_eq!(R599N_4206F0_ENTRIES[0][0], [0, 0, 0x634EA28]);
        assert_eq!(R599N_4206F0_ENTRIES[0][1], [1, 0, 0x63EEEB0]);
        assert_eq!(R599N_4206F0_ENTRIES[0][2], [2, 0, 0x6400028]);
        assert_eq!(R599N_4206F0_ENTRIES[0][3], [5, 0, 0x6582B98]);
        assert_eq!(R599N_4206F0_ENTRIES[0][4], [6, 0, 0x6617FF0]);
        assert_eq!(R599N_4206F0_ENTRIES[0][5], [0xFFFF_FFFF, 0, 0]);
        assert_eq!(R599N_4206F0_ENTRIES[0][6], [3, 0, 0x6529258]);
        assert_eq!(R599N_4206F0_ENTRIES[0][7], [4, 0, 0x6530738]);
        assert_eq!(R599N_4206F0_ENTRIES[0][10], [7, 0, 0x6629998]);
        assert_eq!(r599n_4206f0_entry(false, true, 3, 0x1234), None);
        assert_eq!(
            r599n_4206f0_entry(true, false, 3, 0x1234),
            Some([0xFFFF_FFFF, 0, 0])
        );
        assert_eq!(
            r599n_4206f0_entry(true, true, 3, 0x1234),
            Some([3, 0, 0x1234])
        );
        let mut firsts: Vec<u32> = Vec::new();
        for i in 0..12usize {
            let e = R599N_4206F0_ENTRIES[0][i];
            if e[0] != 0xFFFF_FFFF {
                firsts.push(e[0]);
                assert!(e[0] <= 7);
            }
        }
        firsts.sort_unstable();
        assert_eq!(firsts, vec![0, 1, 2, 3, 4, 5, 6, 7]);
    }

    #[test]
    fn r599n_484cb0_downsample_path_matches_store_constants() {
        assert_eq!(R599N_484CB0_STATE, [0u32; 7]);
        assert_eq!(R599N_484CB0_COUNTER, [255u32; 7]);
        assert_eq!(R599N_484CB0_CALLBACK_726C18, [0u32; 7]);
        assert_eq!(R599N_484CB0_HI_726C58, [0x43B04000u32; 7]);
        assert_eq!(R599N_484CB0_LO_726C50, [0x42FF0000u32; 7]);
        assert_eq!(R599N_484CB0_AFTER_5C2EB4, [0x3F7FFF00u32; 7]);
        assert_eq!(R599N_484CB0_AFTER_5C2EB8, [0x37800080u32; 7]);
        assert_eq!(f32::from_bits(R599N_484CB0_HI_726C58[0]), 352.5_f32);
        assert_eq!(f32::from_bits(R599N_484CB0_LO_726C50[0]), 127.5_f32);
        assert_eq!(r599n_484cb0_span_bits(0x43B04000, 0x42FF0000), 225);
        assert_eq!(r599n_484cb0_counter_step(255), 255);
        assert_eq!(r599n_484cb0_counter_step(240), 255);
        assert_eq!(r599n_484cb0_counter_step(0), 20);
        assert_eq!(r599n_484cb0_counter_step(250), 255);
        assert_eq!(R599N_484CB0_ENTRY, [0, 0x3F7FFF00]);
        assert_eq!(R599N_484CB0_EXIT, [0x3F7FFF00, 0x37800080]);
        for d in 0..7 {
            let o = r599n_484cb0_observed_path(
                R599N_484CB0_COUNTER[d],
                R599N_484CB0_HI_726C58[d],
                R599N_484CB0_LO_726C50[d],
            );
            assert_eq!(o.counter, 255);
            assert_eq!(o.ret, 0);
            assert_eq!(
                o.exit,
                [R599N_484CB0_AFTER_5C2EB4[d], R599N_484CB0_AFTER_5C2EB8[d]]
            );
            assert_ne!(o.exit, o.entry);
        }
    }

    #[test]
    fn r599n_539f80_gain_guard_scale_and_record_table() {
        assert_eq!(R599N_539F80_REVERSE_7C4CF4, [0u32; 7]);
        assert_eq!(R599N_539F80_MODE_7C4BEC, [0u32; 7]);
        assert_eq!(R599N_539F80_MODE_7C3D50, [0u32; 7]);
        assert_eq!(R599N_539F80_EXTRA_7C3D5C, [1u32; 7]);
        assert_eq!(r599n_539e10(0, 1), 105);
        assert_eq!(r599n_539e10(1, 0), 75);
        assert_eq!(r599n_539e10(2, 1), 105);
        assert_eq!(R599N_539F80_DIST_5A9798_BITS, [0x3FF592CCF6BE37DFu64; 7]);
        assert_eq!(
            f64::from_bits(R599N_539F80_DIST_5A9798_BITS[0]),
            1.34834_f64
        );
        for d in 0..7 {
            assert_eq!(R599N_539F80_FIELD84_65B030[d], 0);
            assert_eq!(R599N_539F80_FIELD84_65F1D0[d], 0);
            let g = r599n_539f80_gains(
                f32::from_bits(R599N_539F80_SCALE_5B0958[d]),
                f32::from_bits(R599N_539F80_SCALE2_5B095C[d]),
                0,
                R599N_539F80_DIST_5A9798_BITS[d],
                false,
            );
            assert_eq!(g, None);
        }
        for d in 0..7 {
            if d == 5 {
                assert_eq!(R599N_539F80_661950_FIRST4[d][0], 0);
                assert_eq!(R599N_539F80_661958_FIRST4[d][0], 0);
            } else {
                assert_eq!(R599N_539F80_661950_FIRST4[d][0], 0x65B030);
                assert_eq!(R599N_539F80_661950_FIRST4[d][1], 0);
                if d == 6 {
                    assert_eq!(R599N_539F80_661950_FIRST4[d][2], 0x65F1D0);
                } else {
                    assert_eq!(R599N_539F80_661950_FIRST4[d][2], 0);
                }
            }
        }
        assert_eq!(R599N_539F80_RECORD0_65B030, [2u32, 2, 2, 2, 2, 0, 2]);
        assert_eq!(R599N_539F80_661958_FIRST4[6][0], 0x65F1D0);
        assert_eq!(R599N_539F80_661950_FIRST4[6][2], 0x65F1D0);
        assert_eq!(
            R599N_539F80_RECORD0_65F1D0,
            [0x17u32, 0x17, 0x17, 0x17, 0x17, 0, 0x17]
        );
        for d in 0..7 {
            let left = f32::from_bits(R599N_539F80_LEFT_5B0950[d]);
            let right = f32::from_bits(R599N_539F80_RIGHT_5B0954[d]);
            let scale = f32::from_bits(R599N_539F80_SCALE_5B0958[d]);
            let scale2 = f32::from_bits(R599N_539F80_SCALE2_5B095C[d]);
            let field = left / scale;
            let (_, rmodel) = r599n_539f80_gains(
                scale,
                scale2,
                field.to_bits(),
                R599N_539F80_DIST_5A9798_BITS[d],
                false,
            )
            .unwrap();
            assert_ne!(rmodel.to_bits(), right.to_bits());
        }
        let (l, r) = r599n_539f80_gains(
            1920.0,
            1080.0,
            0.75_f32.to_bits(),
            0x3FF592CCF6BE37DF,
            false,
        )
        .unwrap();
        assert_eq!(l.to_bits(), 1440.0_f32.to_bits());
        let expect_r = (-f64::from(1080.0_f32)
            * f64::from(0.75_f32)
            * f64::from_bits(0x3FF592CCF6BE37DF)) as f32;
        assert_eq!(r.to_bits(), expect_r.to_bits());
        let (lr, _) =
            r599n_539f80_gains(1920.0, 1080.0, 0.75_f32.to_bits(), 0x3FF592CCF6BE37DF, true)
                .unwrap();
        assert_eq!(lr.to_bits(), (-1440.0_f32).to_bits());
    }

    #[test]
    fn r599n_587fb0_tables_and_zero_block() {
        let t50 = R599N_587FB0_T50[0];
        let t60 = R599N_587FB0_T60[0];
        let ramp = R599N_587FB0_A12BB0[0];
        for d in 0..7 {
            assert_eq!(R599N_587FB0_A12BB0[d], ramp);
            assert_eq!(&R599N_587FB0_T50[d][..12], &t50[..12]);
            assert_eq!(&R599N_587FB0_T60[d][..12], &t60[..12]);
        }
        // T50 is identical in all seven dumps; dialog's T60 misses the last 4.
        assert_eq!(R599N_587FB0_T50[5], t50);
        assert_eq!(&R599N_587FB0_T60[5][12..], &[0, 0, 0, 0]);
        assert_eq!(&t50[12..], &[0, 0x3F400000, 0, 0x3F400000]);
        assert_eq!(
            &t60[12..],
            &[0x3F800000, 0x3E800000, 0x3F800000, 0x3E800000]
        );
        assert_eq!(t50[1], 0x00F00000);
        assert_eq!(t50[2], 0x01CCFF30);
        assert_eq!(t50[3], 0x0188FF24);
        assert_eq!(t50[5], 0x000000F0);
        assert_eq!(t60[1], 0x000000F0);
        assert_eq!(t60[2], 0xFF3001CC);
        assert_eq!(t60[3], 0xFF240188);
        for bank in 0..4usize {
            let step = 16i32 >> bank;
            for i in 0..8usize {
                assert_eq!(ramp[bank * 16 + i], (i as u32) * (step as u32) << 16);
                assert_eq!(
                    ramp[bank * 16 + 8 + i],
                    ((0xFFFF_FF80u32 >> bank).wrapping_add((i as u32) * (step as u32)) & 0xFFFF)
                        << 16
                );
            }
        }
        let mut st = R599n587fb0State { lanes: [0, 0] };
        let out = r599n_587fb0_decode_block(&mut st, &[0u8; 30], &t50, &t60, &ramp);
        assert_eq!(out, [0i16; 56]);
        assert_eq!(st.lanes, [0, 0]);
        assert_eq!(r599n_587fb0_count_step(28), 0);
        assert_eq!(r599n_587fb0_count_step(56), 28);
        assert_eq!(R599N_587FB0_FRAMES_PER_BLOCK, 28);
        assert_eq!(R599N_587FB0_INPUT_BYTES_PER_BLOCK, 30);
        assert_eq!(R599N_587FB0_OUTPUT_WORDS_PER_BLOCK, 56);
        assert_eq!(r599n_u32le(&[1, 2, 3, 4], 0), 0x04030201);
    }

    #[test]
    fn r599n_587fb0_reference_vector_from_dumped_tables() {
        let t50 = R599N_587FB0_T50[0];
        let t60 = R599N_587FB0_T60[0];
        let ramp = R599N_587FB0_A12BB0[0];
        let mut st = R599n587fb0State { lanes: [0, 0] };
        let out = r599n_587fb0_decode_block(&mut st, &R599N_587FB0_VECTOR_INPUT, &t50, &t60, &ramp);
        assert_eq!(out, R599N_587FB0_VECTOR_OUT);
        assert_eq!(st.lanes, R599N_587FB0_VECTOR_STATE);
        assert_eq!(R599N_587FB0_VECTOR_INPUT[0], 0x52);
        assert_eq!(R599N_587FB0_VECTOR_INPUT[1], 0x10);
        // 0x588017..0x58802a: T50/T60 nibble indices use the whole byte-0 nibbles,
        // while the two lanes take different ramp banks from byte 1.
        assert_eq!(
            [
                R599N_587FB0_VECTOR_INPUT[1] >> 4,
                R599N_587FB0_VECTOR_INPUT[1] & 0x0F
            ],
            [1, 0]
        );
    }

    #[test]
    fn r599n_451380_tables_entries_zero_and_observed_result() {
        assert_eq!(R599N_451380_KIND_OPCODE, [1, 2, 2, 2, 2, 1, 1, 40]);
        assert_eq!(
            R599N_451380_ENTRY_PTRS,
            [0x679678, 0x6796A0, 0x679748, 0x679754, 0x67BA04, 0x67BAB0, 0x67BB1C, 0x5B06D8]
        );
        for d in 0..7 {
            for k in 0..7usize {
                assert_eq!(R599N_451380_ENTRIES[d][k], [0u32; 8]);
                assert!(!r599n_451380_entry_matches(
                    Some(1),
                    Some(2),
                    R599N_451380_ENTRIES[d][k][0],
                    R599N_451380_ENTRIES[d][k][1]
                ));
                assert_eq!(r599n_451380_zero_entry_result(k, false), 1);
            }
            assert_eq!(r599n_451380_zero_entry_result(0, true), 0);
            assert_eq!(r599n_451380_zero_entry_result(1, true), 1);
            assert_eq!(r599n_451380_zero_entry_result(5, true), 0);
            assert_eq!(r599n_451380_zero_entry_result(6, true), 0);
        }
        assert!(r599n_451380_early_zero(1, true));
        assert!(!r599n_451380_early_zero(2, true));
        assert!(!r599n_451380_early_zero(1, false));
        assert!(r599n_451380_entry_matches(Some(5), None, 5, 99));
        assert!(r599n_451380_entry_matches(None, Some(99), 5, 99));
        assert!(!r599n_451380_entry_matches(Some(6), None, 5, 99));
        assert!(!r599n_451380_entry_matches(None, Some(98), 5, 99));
    }

    #[test]
    fn r599n_52e0f0_stream_state_is_empty_and_patched_code_is_pinned() {
        for d in 0..7 {
            assert_eq!(
                R599N_52E0F0_STATE[d],
                R599N_52E0F0_HEADER[d] + R599N_52E0F0_STATE_HEADER_DELTA
            );
            let s = R599N_52E0F0_STATE_DWORDS[d];
            assert_eq!(s[0], R599N_52E0F0_HEADER[d]);
            assert_eq!(s[1], 1);
            assert_eq!(s[2], 0);
            assert_ne!(s[3], 0);
            assert_eq!(R599N_52E0F0_BLOCK_DWORDS[d][0], 0x100);
            let b1 = R599N_52E0F0_BLOCK_DWORDS[d][1];
            assert!(b1 == 0x62C || b1 == 0x64C);
            assert_eq!(r599n_52e0f0_block_size(b1), b1);
            assert_eq!(r599n_52e0f0_block_size(0xAA00062C), 0x62C);
            assert_eq!(
                r599n_52e0f0_gate(R599N_52E0F0_STRM_MAGIC, s[2]),
                R599n52e0f0Gate::Empty
            );
            assert_eq!(r599n_52e0f0_gate(0, s[2]), R599n52e0f0Gate::BadMagic);
            assert_eq!(
                r599n_52e0f0_gate(R599N_52E0F0_STRM_MAGIC, 1),
                R599n52e0f0Gate::NeedsBlockWalk
            );
        }
        assert_eq!(R599N_52E0F0_STRM_MAGIC, 0x4D525453);
        assert_eq!(
            R599N_52E0F0_ERROR_LITERAL,
            "STREAM_get - invalid stream handle"
        );
        assert_eq!(R599N_52E0F0_PATCH_OFFSETS, [0x3A, 0x3B, 0x4E, 0x4F]);
        let b = &R599N_52E0F0_CODE;
        assert_eq!(b[0x37], 0xE9);
        assert_eq!(b[0x4B], 0xE9);
        assert_eq!(b[0x38], 0x15);
        assert_eq!(b[0x39], 0x33);
        assert_eq!(b[0x3A], 0xCF);
        assert_eq!(b[0x3B], 0x70);
    }

    /// Round 639: the dump state pointer is not just "a" stream: scanning all
    /// mapped ranges for the literal 0x4D525453 ("STRM") and checking the
    /// header+0x19c4 back-pointer leaves exactly one stream per dump, and its
    /// state[2] is 0.  Thus the observed-state early return covers every
    /// stream handle present in the seven dumps.
    #[test]
    fn r599n_52e0f0_strm_scan_finds_one_empty_stream_per_dump() {
        assert_eq!(R599N_52E0F0_VALID_HEADERS_PER_DUMP, [1u32; 7]);
        for d in 0..7 {
            assert_eq!(
                R599N_52E0F0_STATE_DWORDS[d][0], R599N_52E0F0_HEADER[d],
                "state back-pointer {d}"
            );
            assert_eq!(
                R599N_52E0F0_STATE[d],
                R599N_52E0F0_HEADER[d] + R599N_52E0F0_STATE_HEADER_DELTA
            );
            assert_eq!(R599N_52E0F0_STATE_DWORDS[d][2], 0);
            assert_eq!(
                r599n_52e0f0_gate(R599N_52E0F0_STRM_MAGIC, R599N_52E0F0_STATE_DWORDS[d][2]),
                R599n52e0f0Gate::Empty
            );
        }
    }

    /// Round 644 group 3: a Unicorn observed-state oracle executed the dump's
    /// own 0x00539F80 bytes (7/7 dumps, with each dump's own 5B0958/5B095C/
    /// 5A9798 globals) against a scratch record whose +0x54 guard is
    /// non-zero but with the scratch record pointer installed in the dump's
    /// 661950/661958 tables.  This is the previously unobserved writeback
    /// branch: left = f32(scale * field), right = f32(-scale2 * field * dist)
    /// in x87 extended precision, and the reverse flag negates left only.
    /// `sub_51A2C0` was a recorder; the remaining instructions ran for real.
    #[test]
    fn r644_g3_539f80_dump_code_oracle_gain_field_branch() {
        const LEFT_POS: [u32; 7] = [
            0x45340000, 0x45340000, 0x44223000, 0x45340000, 0x45340000, 0x43F00000, 0x45340000,
        ];
        const RIGHT_POS: [u32; 7] = [
            0xC50884F9, 0xC50884F9, 0xC40884F9, 0xC50884F9, 0xC50884F9, 0xC3F2B382, 0xC50884F9,
        ];
        const LEFT_NEG: [u32; 7] = [
            0xC5340000, 0xC5340000, 0xC4223000, 0xC5340000, 0xC5340000, 0xC3F00000, 0xC5340000,
        ];
        const RIGHT_NEG: [u32; 7] = [
            0x450884F9, 0x450884F9, 0x440884F9, 0x450884F9, 0x450884F9, 0x43F2B382, 0x450884F9,
        ];
        const LEFT_958: [u32; 7] = [
            0x45700000, 0x45700000, 0x44584000, 0x45700000, 0x45700000, 0x44200000, 0x45700000,
        ];
        const RIGHT_958: [u32; 7] = [
            0xC53606A1, 0xC53606A1, 0xC43606A1, 0xC53606A1, 0xC53606A1, 0xC421CD01, 0xC53606A1,
        ];
        for d in 0..7 {
            let scale = R599N_539F80_SCALE_5B0958[d];
            let scale2 = R599N_539F80_SCALE2_5B095C[d];
            let dist = R599N_539F80_DIST_5A9798_BITS[d];
            let (l, r) = r599n_539f80_gains(
                f32::from_bits(scale),
                f32::from_bits(scale2),
                0x3FC0_0000,
                dist,
                false,
            )
            .unwrap();
            assert_eq!((l.to_bits(), r.to_bits()), (LEFT_POS[d], RIGHT_POS[d]));
            let (l, r) = r599n_539f80_gains(
                f32::from_bits(scale),
                f32::from_bits(scale2),
                0xBFC0_0000,
                dist,
                false,
            )
            .unwrap();
            assert_eq!((l.to_bits(), r.to_bits()), (LEFT_NEG[d], RIGHT_NEG[d]));
            // 7C4CF4 != 0: left is sign-flipped with the same positive field.
            let (l, r) = r599n_539f80_gains(
                f32::from_bits(scale),
                f32::from_bits(scale2),
                0x3FC0_0000,
                dist,
                true,
            )
            .unwrap();
            assert_eq!((l.to_bits(), r.to_bits()), (LEFT_NEG[d], RIGHT_POS[d]));
            // 661958[id] wins over 661950[id]; field = 2.0.
            let (l, r) = r599n_539f80_gains(
                f32::from_bits(scale),
                f32::from_bits(scale2),
                0x4000_0000,
                dist,
                false,
            )
            .unwrap();
            assert_eq!((l.to_bits(), r.to_bits()), (LEFT_958[d], RIGHT_958[d]));
            // guard == 0 skips both stores (dump values stay untouched).
            assert_eq!(
                r599n_539f80_gains(
                    f32::from_bits(scale),
                    f32::from_bits(scale2),
                    0,
                    dist,
                    false
                ),
                None
            );
        }
        // Oracle recorder observations (identical in all 7 dumps):
        // default: 51A2C0(eax=0x853A10, edx=105, ebx=0), returns record ptr;
        // 7C4BEC=1 + id=2: eax=0x853A70; 7C3D50=1/7C3D5C=0: edx=75;
        // *a1==1: eax=0x853A70, ebx=1 (reverse=dword_7C4CF4==0), no gains.
        assert_eq!(r599n_539e10(0, 1), 105);
        assert_eq!(r599n_539e10(1, 0), 75);
        assert_eq!(0x853A30u32 + 32 * 2, 0x853A70);
    }

    /// Round 646 x5: full-code oracle of 451380 (285 B) on all seven dumps.
    /// Real dump body on the dump's own static entry slot (`0x5B07A0[kind]`);
    /// only the verified file-backed enumeration/commit callees are scripted
    /// (4536F0 writes a synthetic record into EBX and returns 1, then 0 at the
    /// terminator; 453660 returns the scripted commit result; 4500D0 and
    /// 453800 only record).  All seven dumps gave identical results for the
    /// 11 scenarios below.
    #[test]
    fn r646_x5_451380_dump_code_oracle_match_commit_path() {
        let run = |kind: usize,
                   key1: Option<u32>,
                   key2: Option<u32>,
                   records: &[Option<(u32, u32)>],
                   commits: &[i32]| {
            r646_x5_451380_run(kind, key1, key2, records, commits, 0x77)
        };
        const K1: u32 = 0x1111_1111;
        const K2: u32 = 0x2222_2222;
        let hit = [Some((K1, K2)), None];

        // match on key1 only: slot[0] cleared, 453660(kind=2,i=1,slot) once,
        // next enumeration returns 0 -> loop ends with EAX=1.
        let r = run(2, Some(K1), None, &hit, &[1]);
        assert_eq!(r.ret, 1);
        assert_eq!(r.cleared, [1]);
        assert_eq!(r.commits, [1]);
        assert_eq!(r.clear_table_calls, 0);
        assert!(!r.called_453800);

        // both keys present -> still matches.
        let r = run(2, Some(K1), Some(K2), &hit, &[1]);
        assert_eq!((r.ret, r.cleared.clone()), (1, vec![1]));
        assert_eq!(r.commits, [1]);
        // key2 only (a2=null, a4!=null) matches entry[1].
        let r = run(2, None, Some(K2), &hit, &[1]);
        assert_eq!((r.ret, r.cleared.clone()), (1, vec![1]));
        assert_eq!(r.commits, [1]);

        // kind==1: after the commit, 4500D0 is called (ECX = a3) and the
        // loop continues to the terminator; ret stays 1.
        let r = run(1, Some(K1), None, &[Some((K1, 0x3333_3333)), None], &[1]);
        assert_eq!(r.ret, 1);
        assert_eq!(r.cleared, [1]);
        assert_eq!(r.commits, [1]);
        assert_eq!(r.clear_table_calls, 1);
        assert!(!r.called_453800);

        // commit returns 0 -> the function returns 0 right after the clear.
        let r = run(2, Some(K1), None, &hit, &[0]);
        assert_eq!(r.ret, 0);
        assert_eq!(r.cleared, [1]);
        assert_eq!(r.commits, [1]);

        // key mismatch: no clear, no commit, loop ends with EAX=1.
        let r = run(2, Some(K1), None, &[Some((0x9999_9999, K2)), None], &[1]);
        assert_eq!(r.ret, 1);
        assert!(r.cleared.is_empty());
        assert!(r.commits.is_empty());

        // entry[0]==0: the whole body is skipped (slot stays zero).
        let r = run(2, Some(K1), None, &[Some((0, K2)), None], &[1]);
        assert_eq!(r.ret, 1);
        assert!(r.cleared.is_empty());
        assert!(r.commits.is_empty());

        // first record mismatches, second matches (loop i=2 clear/commit).
        let r = run(
            2,
            Some(K1),
            None,
            &[Some((0x9999_9999, 1)), Some((K1, 2)), None],
            &[1],
        );
        assert_eq!(r.ret, 1);
        assert_eq!(r.cleared, [2]);
        assert_eq!(r.commits, [2]);

        // opcode==1 (kind 0) with a4!=null -> immediate return 0, no enum.
        let r = run(0, Some(K1), Some(K2), &hit, &[1]);
        assert_eq!(r.ret, 0);
        assert!(r.cleared.is_empty());
        assert!(r.commits.is_empty());
        assert_eq!(r.clear_table_calls, 0);
        assert!(!r.called_453800);

        // a2==null && a4==null: kind1 clears the table then calls 453800;
        // kind2 calls 453800 without the table clear; ret is 453800's EAX.
        let r = run(1, None, None, &[None], &[]);
        assert_eq!(r.ret, 0x77);
        assert_eq!(r.clear_table_calls, 1);
        assert!(r.called_453800);
        assert!(r.commits.is_empty());
        let r = run(2, None, None, &[None], &[]);
        assert_eq!(r.ret, 0x77);
        assert_eq!(r.clear_table_calls, 0);
        assert!(r.called_453800);
        assert!(r.commits.is_empty());

        // two successive matching records: clear/commit at i=1 and i=2.
        let r = run(
            2,
            Some(K1),
            None,
            &[Some((K1, 1)), Some((K1, 2)), None],
            &[1],
        );
        assert_eq!(r.ret, 1);
        assert_eq!(r.cleared, [1, 2]);
        assert_eq!(r.commits, [1, 2]);
    }
}
