//! Round 598 batch G: dump-numeric alignment of eight high-caller functions.
//!
//! All numbers were read through the `.ranges.json` sidecars of the seven
//! sparse full-process images (five race captures `build/rdc/{pairfinal,
//! gstatecheck,gstatecheck2,inputlive,inputlive2}.full.bin`, the R594-A
//! front-end `dialog_snapshot` and the R595-C `pause_snapshot`).  No VA is
//! used as a direct mmap index.  No reference image / MAE / SSIM was used.
//!
//! The companion driver
//! `build/recon/agent_round598/batch_g/verify_dump_numbers_g.py` re-reads every
//! value through the ranges (522 checks) and writes `dump_numbers_g.json`.
//!
//! | function | status | key dump observation |
//! |---|---|---|
//! | `sub_526230` | verified (R648 z6 oracle) | dump-code oracle: 7/7 observed `87F338=87F340=87F344=0`; constructed 87F338/87F340/probe branches give `Data\Showcase\Audio\English\Bmw5CDes`, 87F344=50/51/52, 41F4C0(100,50|48); path helpers 472D40/4725F0/4FC9D0 from dump code |
//! | `sub_486500` | verified (R649 a7 oracle) | 13-scenario dump-code oracle on 7 dumps (bounded by live `7273A8=0`); the 16-bit wide copy stops at a zero high byte, so an ASCII UTF-16 path keeps only the first char |
//! | `sub_4E5110` | verified | 3 null holders `8526B0/8526B8/852758=0`; 3 live holders `8AF090/8AF1B0/8AF2D0` -> objects with `+0x10=0x78`, `+0x20!=0`, `+0x24=1`, `+0x28/+0x2C=0`, `+0xC=0` (insert block gated off) |
//! | `sub_4509D0` | partial | 7/7 `7C4B80=67BE74[0]=1`; class-1 FILE count `+4 = 0` (0 records), all row arrays zero, `7C4BF4=0` (no mode-4 tail) |
//! | `sub_5113E0` | verified | 7/7 `8287DC=0`; x87 CW `821564=0x37F`, `821560=0x07F`; `828FDC` only pause=1; `511120` outputs `828FE8/828FEC` + `5B0834/5B0830` = 0.2/0.8, 0.0/0.2, 0.0/1.0 |
//! | `sub_448540` | verified | 7/7 `593115=10.0f`, `593119=65536.0f`; 8 racer queues all count `+0x83C=0`; stale slot0 of racer 0 is `[5,10,6,0,0,0]` in 3 dumps |
//! | `sub_49E6D0` | verified | 7/7 `8287C0=8`; `729284` switch, dialog=0 -> text path with `72B5BC=1` and style ptr `0x686BBB0`; other 6 -> 3D path with lookup 0 |
//! | `sub_48FA30` | partial | 7/7 `7C4BEC=0,7C4BF4=0,word_82650C=1`, `7C4CB4..7C4CC4=0` -> v6=false -> string 0x3BF "Assists Off"; jump table pinned; ASSISTS widgets absent from all 7 widget tables |
//!
//! The tests inline the observed words because the sparse images are not on CI.

#![allow(dead_code)]

fn r598_u32(bytes: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]])
}

/// 64-bit FNV-1a, used to pin the dumped instruction bodies.
pub fn r598_fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

fn r598_contains(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}

pub const R598_DUMPS: [&str; 7] = crate::common::DUMPS;

// ===========================================================================
// Raw instruction bytes (pairfinal, resolved via ranges.json) + code pin
// ===========================================================================

pub const R598_526230_CODE: [u8; 553] = [
    0x51, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x10, 0x01, 0x00, 0x00, 0x89, 0x45, 0xF4, 0x89,
    0x55, 0xFC, 0x89, 0x5D, 0xF8, 0x83, 0x3D, 0x38, 0xF3, 0x87, 0x00, 0x00, 0x74, 0x05, 0xE8, 0xDD,
    0xFE, 0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0x83, 0xF8, 0x33, 0x0F, 0x82, 0xEA, 0x01, 0x00, 0x00, 0x0F,
    0x86, 0xAA, 0x01, 0x00, 0x00, 0x83, 0xF8, 0x34, 0x0F, 0x84, 0xD6, 0x00, 0x00, 0x00, 0x89, 0xEC,
    0x5D, 0x5F, 0x5E, 0x59, 0xC3, 0x83, 0x7D, 0xF4, 0x00, 0x0F, 0x8C, 0xD3, 0x01, 0x00, 0x00, 0x83,
    0x7D, 0xF4, 0x31, 0x7E, 0x07, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x59, 0xC3, 0x8B, 0x45, 0xF4, 0xE8,
    0xAC, 0xCA, 0xF4, 0xFF, 0x85, 0xC0, 0x74, 0x10, 0x8B, 0x45, 0xF4, 0x8D, 0x95, 0xF0, 0xFE, 0xFF,
    0xFF, 0xE8, 0x7A, 0xC3, 0xF4, 0xFF, 0xEB, 0x2A, 0x8B, 0x45, 0xF8, 0x8B, 0x34, 0x85, 0xB8, 0xF2,
    0x5B, 0x00, 0x56, 0xB8, 0x0C, 0x00, 0x00, 0x00, 0xE8, 0x13, 0x67, 0xFD, 0xFF, 0x50, 0x68, 0x04,
    0xEE, 0x59, 0x00, 0x8D, 0x85, 0xF0, 0xFE, 0xFF, 0xFF, 0x50, 0xE8, 0xB1, 0xFB, 0x01, 0x00, 0x83,
    0xC4, 0x10, 0x8B, 0x45, 0xF4, 0xE8, 0x16, 0xC3, 0xF4, 0xFF, 0x50, 0x68, 0x0F, 0xEE, 0x59, 0x00,
    0x8D, 0xBD, 0xF0, 0xFE, 0xFF, 0xFF, 0x29, 0xC9, 0x49, 0x31, 0xC0, 0xF2, 0xAE, 0xF7, 0xD1, 0x49,
    0x8D, 0x85, 0xF0, 0xFE, 0xFF, 0xFF, 0x01, 0xC8, 0x50, 0xE8, 0x82, 0xFB, 0x01, 0x00, 0x83, 0xC4,
    0x0C, 0x8D, 0x85, 0xF0, 0xFE, 0xFF, 0xFF, 0xE8, 0xA4, 0xFB, 0xFF, 0xFF, 0x85, 0xC0, 0x0F, 0x84,
    0x3E, 0x01, 0x00, 0x00, 0xA1, 0xF0, 0x3C, 0x7C, 0x00, 0x89, 0xC2, 0xC1, 0xFA, 0x1F, 0x2B, 0xC2,
    0xD1, 0xF8, 0x89, 0xC2, 0xB8, 0x64, 0x00, 0x00, 0x00, 0xE8, 0x92, 0x91, 0xEF, 0xFF, 0x8B, 0x45,
    0xFC, 0xA3, 0x44, 0xF3, 0x87, 0x00, 0x31, 0xC0, 0xE8, 0x93, 0xFC, 0xFF, 0xFF, 0x89, 0xEC, 0x5D,
    0x5F, 0x5E, 0x59, 0xC3, 0x83, 0x7D, 0xF4, 0x00, 0x0F, 0x8C, 0x04, 0x01, 0x00, 0x00, 0x83, 0x7D,
    0xF4, 0x31, 0x7E, 0x07, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x59, 0xC3, 0x8B, 0x45, 0xF4, 0xE8, 0xDD,
    0xC9, 0xF4, 0xFF, 0x85, 0xC0, 0x74, 0x10, 0x8B, 0x45, 0xF4, 0x8D, 0x95, 0xF0, 0xFE, 0xFF, 0xFF,
    0xE8, 0xAB, 0xC2, 0xF4, 0xFF, 0xEB, 0x2A, 0x8B, 0x45, 0xF8, 0x8B, 0x14, 0x85, 0xB8, 0xF2, 0x5B,
    0x00, 0x52, 0xB8, 0x0C, 0x00, 0x00, 0x00, 0xE8, 0x44, 0x66, 0xFD, 0xFF, 0x50, 0x68, 0x17, 0xEE,
    0x59, 0x00, 0x8D, 0x85, 0xF0, 0xFE, 0xFF, 0xFF, 0x50, 0xE8, 0xE2, 0xFA, 0x01, 0x00, 0x83, 0xC4,
    0x10, 0x8B, 0x45, 0xF4, 0xE8, 0x47, 0xC2, 0xF4, 0xFF, 0x50, 0x68, 0x22, 0xEE, 0x59, 0x00, 0x8D,
    0xBD, 0xF0, 0xFE, 0xFF, 0xFF, 0x29, 0xC9, 0x49, 0x31, 0xC0, 0xF2, 0xAE, 0xF7, 0xD1, 0x49, 0x8D,
    0x85, 0xF0, 0xFE, 0xFF, 0xFF, 0x01, 0xC8, 0x50, 0xE8, 0xB3, 0xFA, 0x01, 0x00, 0x83, 0xC4, 0x0C,
    0x8D, 0x85, 0xF0, 0xFE, 0xFF, 0xFF, 0xE8, 0xD5, 0xFA, 0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x73, 0xA1,
    0xF0, 0x3C, 0x7C, 0x00, 0x89, 0xC2, 0xC1, 0xFA, 0x1F, 0x2B, 0xC2, 0xD1, 0xF8, 0x89, 0xC2, 0xB8,
    0x64, 0x00, 0x00, 0x00, 0xE8, 0xC7, 0x90, 0xEF, 0xFF, 0x8B, 0x45, 0xFC, 0xA3, 0x44, 0xF3, 0x87,
    0x00, 0x31, 0xC0, 0xE8, 0xC8, 0xFB, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x59, 0xC3, 0x83,
    0x3D, 0x40, 0xF3, 0x87, 0x00, 0x00, 0x74, 0x3A, 0xA1, 0xF0, 0x3C, 0x7C, 0x00, 0x89, 0xC2, 0xC1,
    0xFA, 0x1F, 0x2B, 0xC2, 0xD1, 0xF8, 0x89, 0xC2, 0xB8, 0x64, 0x00, 0x00, 0x00, 0xE8, 0x8E, 0x90,
    0xEF, 0xFF, 0x8B, 0x45, 0xFC, 0xA3, 0x44, 0xF3, 0x87, 0x00, 0x8B, 0x45, 0xF4, 0xE8, 0x8E, 0xFB,
    0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x59, 0xC3, 0x83, 0xF8, 0x32, 0x0F, 0x84, 0x23, 0xFE,
    0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x59, 0xC3,
];
pub const R598_526230_EA: u32 = 0x00526230;
pub const R598_526230_FNV1A64: u64 = 0xEC05DF26B46415EB;

pub const R598_486500_CODE: [u8; 422] = [
    0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x14, 0x02, 0x00, 0x00, 0x89, 0x45,
    0xFC, 0x31, 0xD2, 0x89, 0x55, 0xF4, 0xA1, 0xA8, 0x73, 0x72, 0x00, 0xE8, 0x00, 0x30, 0x00, 0x00,
    0x89, 0x45, 0xF8, 0xA1, 0xA8, 0x73, 0x72, 0x00, 0xE8, 0x83, 0x2A, 0x00, 0x00, 0x68, 0x47, 0x63,
    0x59, 0x00, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xE8, 0x94, 0x64, 0x07, 0x00, 0x50, 0x68, 0x4B, 0x63,
    0x59, 0x00, 0x8D, 0x85, 0xEC, 0xFE, 0xFF, 0xFF, 0x50, 0xE8, 0x32, 0xF9, 0x0B, 0x00, 0x83, 0xC4,
    0x10, 0x8B, 0x45, 0xFC, 0xBA, 0x57, 0x63, 0x59, 0x00, 0xE8, 0x12, 0x44, 0x0C, 0x00, 0x85, 0xC0,
    0x75, 0x62, 0x8D, 0x85, 0xEC, 0xFE, 0xFF, 0xFF, 0xE8, 0x73, 0x18, 0x0C, 0x00, 0x85, 0xC0, 0x74,
    0x53, 0xB8, 0x76, 0x03, 0x00, 0x00, 0x8D, 0xBD, 0xEC, 0xFD, 0xFF, 0xFF, 0xBB, 0x01, 0x00, 0x00,
    0x00, 0xE8, 0xFA, 0x9A, 0x0A, 0x00, 0x89, 0xC6, 0x8D, 0x55, 0xEC, 0x57, 0x8A, 0x06, 0x88, 0x07,
    0x3C, 0x00, 0x74, 0x10, 0x8A, 0x46, 0x01, 0x83, 0xC6, 0x02, 0x88, 0x47, 0x01, 0x83, 0xC7, 0x02,
    0x3C, 0x00, 0x75, 0xE8, 0x5F, 0xA1, 0xA8, 0x73, 0x72, 0x00, 0xE8, 0x61, 0x2E, 0x00, 0x00, 0x8B,
    0x55, 0xEC, 0x8D, 0x8D, 0xEC, 0xFD, 0xFF, 0xFF, 0xA1, 0xA8, 0x73, 0x72, 0x00, 0x31, 0xDB, 0xE8,
    0x3C, 0x2C, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0x50, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xE8, 0xFE, 0x63,
    0x07, 0x00, 0x50, 0x68, 0x5B, 0x63, 0x59, 0x00, 0x8D, 0x85, 0xEC, 0xFE, 0xFF, 0xFF, 0x50, 0xE8,
    0x9C, 0xF8, 0x0B, 0x00, 0x83, 0xC4, 0x10, 0x8D, 0x85, 0xEC, 0xFE, 0xFF, 0xFF, 0xE8, 0x3E, 0x46,
    0x0C, 0x00, 0x89, 0x45, 0xF0, 0x83, 0x7D, 0xF0, 0x00, 0x0F, 0x84, 0x71, 0x00, 0x00, 0x00, 0x8B,
    0x45, 0xF0, 0xE8, 0x49, 0x04, 0x00, 0x00, 0x8D, 0x55, 0xEC, 0xA1, 0xA8, 0x73, 0x72, 0x00, 0x31,
    0xDB, 0xE8, 0xFA, 0x2D, 0x00, 0x00, 0x8B, 0x4D, 0xF0, 0x8B, 0x55, 0xEC, 0xA1, 0xA8, 0x73, 0x72,
    0x00, 0x31, 0xDB, 0xE8, 0xD8, 0x2B, 0x00, 0x00, 0xEB, 0x2C, 0x8B, 0x45, 0xF0, 0xE8, 0x1E, 0x04,
    0x00, 0x00, 0x8D, 0x55, 0xEC, 0xA1, 0xA8, 0x73, 0x72, 0x00, 0x31, 0xDB, 0xE8, 0xCF, 0x2D, 0x00,
    0x00, 0x8B, 0x4D, 0xF0, 0x8B, 0x55, 0xEC, 0xA1, 0xA8, 0x73, 0x72, 0x00, 0x31, 0xDB, 0xE8, 0xAD,
    0x2B, 0x00, 0x00, 0x8B, 0x45, 0xF4, 0xFF, 0x45, 0xF4, 0x81, 0x7D, 0xF4, 0xC8, 0x00, 0x00, 0x00,
    0x7D, 0x0E, 0xE8, 0x19, 0x45, 0x0C, 0x00, 0x89, 0x45, 0xF0, 0x83, 0x7D, 0xF0, 0x00, 0x75, 0xBA,
    0xA1, 0xA8, 0x73, 0x72, 0x00, 0xE8, 0xD6, 0x15, 0x00, 0x00, 0x85, 0xC0, 0x74, 0x1F, 0xA1, 0xA8,
    0x73, 0x72, 0x00, 0xE8, 0xC8, 0x15, 0x00, 0x00, 0x3B, 0x45, 0xF8, 0x7D, 0x10, 0x8B, 0x55, 0xF8,
    0xA1, 0xA8, 0x73, 0x72, 0x00, 0x4A, 0x31, 0xDB, 0xE8, 0xE3, 0x2E, 0x00, 0x00, 0x89, 0xEC, 0x5D,
    0x5F, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
];
pub const R598_486500_EA: u32 = 0x00486500;
pub const R598_486500_FNV1A64: u64 = 0x7E1628B9CFB2328E;

pub const R598_4E5110_CODE: [u8; 387] = [
    0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x2C, 0x89, 0x45, 0xD4, 0x89, 0x55, 0xD8, 0x89, 0x5D,
    0xDC, 0x89, 0x4D, 0xE0, 0x83, 0x7D, 0xD4, 0x00, 0x74, 0x08, 0x8B, 0x45, 0xD4, 0x83, 0x38, 0x00,
    0x75, 0x07, 0x31, 0xC0, 0xE9, 0x54, 0x01, 0x00, 0x00, 0x8B, 0x45, 0xD4, 0x8B, 0x00, 0x89, 0x45,
    0xE4, 0x8B, 0x45, 0xE4, 0x8B, 0x40, 0x10, 0x89, 0x45, 0xEC, 0x8B, 0x45, 0xE4, 0x83, 0x78, 0x20,
    0x00, 0x74, 0x0D, 0x8B, 0x45, 0xE4, 0x8B, 0x70, 0x20, 0x56, 0xFF, 0x15, 0xF0, 0xF4, 0x58, 0x00,
    0x8B, 0x55, 0xD8, 0x8B, 0x45, 0xE4, 0x31, 0xDB, 0xE8, 0x13, 0x07, 0x00, 0x00, 0x89, 0x45, 0xE8,
    0x83, 0x7D, 0xE8, 0x00, 0x75, 0x1E, 0x8B, 0x45, 0xE4, 0x83, 0x78, 0x20, 0x00, 0x74, 0x0D, 0x8B,
    0x45, 0xE4, 0x8B, 0x48, 0x20, 0x51, 0xFF, 0x15, 0xD0, 0xF5, 0x58, 0x00, 0x31, 0xC0, 0x89, 0xEC,
    0x5D, 0x5F, 0x5E, 0xC3, 0x83, 0x7D, 0xEC, 0x00, 0x0F, 0x85, 0xA5, 0x00, 0x00, 0x00, 0x8B, 0x45,
    0xDC, 0x8B, 0x55, 0xE4, 0xFF, 0x52, 0x0C, 0x89, 0x45, 0xF0, 0x8B, 0x45, 0xE8, 0x83, 0xC0, 0x0C,
    0x8B, 0x55, 0xE4, 0xFF, 0x52, 0x0C, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xF0, 0x89, 0x45, 0xEC, 0x8B,
    0x45, 0xF0, 0x8B, 0x75, 0xF4, 0x39, 0xF0, 0x0F, 0x8E, 0x76, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xE8,
    0x8B, 0x00, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xE8, 0x8B, 0x40, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45,
    0xE8, 0xE8, 0x4A, 0x09, 0x06, 0x00, 0x8B, 0x55, 0xEC, 0xBB, 0x10, 0x00, 0x00, 0x00, 0xB8, 0x2D,
    0xA0, 0x59, 0x00, 0x83, 0xC2, 0x10, 0xE8, 0x95, 0x07, 0x06, 0x00, 0x89, 0x45, 0xE8, 0x8B, 0x45,
    0xF8, 0x8B, 0x55, 0xE8, 0x89, 0x02, 0x8B, 0x7D, 0xF8, 0x85, 0xFF, 0x74, 0x0B, 0x8B, 0x45, 0xE8,
    0x8B, 0x55, 0xF8, 0x89, 0x42, 0x04, 0xEB, 0x09, 0x8B, 0x45, 0xE8, 0x8B, 0x55, 0xE4, 0x89, 0x42,
    0x28, 0x8B, 0x45, 0xF8, 0x8B, 0x55, 0xE8, 0x89, 0x42, 0x04, 0x83, 0x7D, 0xFC, 0x00, 0x74, 0x0A,
    0x8B, 0x45, 0xE8, 0x8B, 0x55, 0xFC, 0x89, 0x02, 0xEB, 0x09, 0x8B, 0x45, 0xE8, 0x8B, 0x55, 0xE4,
    0x89, 0x42, 0x2C, 0x83, 0x7D, 0xE0, 0x00, 0x74, 0x0E, 0x8B, 0x55, 0xE8, 0x83, 0xC2, 0x0C, 0x8B,
    0x45, 0xDC, 0xFF, 0x55, 0xE0, 0xEB, 0x11, 0x8B, 0x5D, 0xEC, 0x8B, 0x55, 0xE8, 0x83, 0xC2, 0x0C,
    0x8B, 0x45, 0xDC, 0xE8, 0xF8, 0x33, 0x06, 0x00, 0x8B, 0x45, 0xE4, 0xC7, 0x40, 0x24, 0x01, 0x00,
    0x00, 0x00, 0x8B, 0x45, 0xE4, 0x83, 0x78, 0x20, 0x00, 0x74, 0x0D, 0x8B, 0x45, 0xE4, 0x8B, 0x58,
    0x20, 0x53, 0xFF, 0x15, 0xD0, 0xF5, 0x58, 0x00, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D,
    0x5F, 0x5E, 0xC3,
];
pub const R598_4E5110_EA: u32 = 0x004E5110;
pub const R598_4E5110_FNV1A64: u64 = 0x7DC6571389C17C21;

pub const R598_4509D0_CODE: [u8; 377] = [
    0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0xB8, 0x00, 0x00, 0x00, 0x81, 0xED,
    0x82, 0x00, 0x00, 0x00, 0x8D, 0x4D, 0x7A, 0xBA, 0x80, 0x4B, 0x7C, 0x00, 0xB8, 0x01, 0x00, 0x00,
    0x00, 0x31, 0xDB, 0xE8, 0xC8, 0x05, 0x00, 0x00, 0x89, 0x45, 0x72, 0x31, 0xD2, 0x89, 0x55, 0x76,
    0xEB, 0x06, 0x8B, 0x45, 0x76, 0xFF, 0x45, 0x76, 0x8B, 0x45, 0x76, 0x3B, 0x45, 0x7A, 0x7D, 0x53,
    0x8B, 0x5D, 0x76, 0x8D, 0x4D, 0xCA, 0xB8, 0x80, 0x4B, 0x7C, 0x00, 0x31, 0xD2, 0xE8, 0xCE, 0x06,
    0x00, 0x00, 0x89, 0x45, 0x72, 0x8B, 0x45, 0x76, 0x05, 0x16, 0x0A, 0x00, 0x00, 0x8B, 0x55, 0x76,
    0x66, 0x89, 0x04, 0x55, 0x90, 0x93, 0x67, 0x00, 0x8B, 0x45, 0x76, 0x66, 0xC7, 0x04, 0x45, 0xF6,
    0x93, 0x67, 0x00, 0x01, 0x00, 0x8B, 0x45, 0x76, 0xC7, 0x04, 0x85, 0x5C, 0x94, 0x67, 0x00, 0x6B,
    0x7C, 0x1A, 0xFF, 0x8B, 0x55, 0x76, 0x8B, 0x45, 0xCE, 0x66, 0x89, 0x04, 0x55, 0x24, 0x95, 0x67,
    0x00, 0xEB, 0x9F, 0x8B, 0x45, 0x76, 0x31, 0xDB, 0x66, 0x89, 0x1C, 0x45, 0x90, 0x93, 0x67, 0x00,
    0x8B, 0x55, 0x7A, 0xB9, 0x10, 0x09, 0x45, 0x00, 0xBB, 0x02, 0x00, 0x00, 0x00, 0xB8, 0x24, 0x95,
    0x67, 0x00, 0x31, 0xFF, 0xE8, 0x1F, 0x6C, 0x0F, 0x00, 0x89, 0x7D, 0x76, 0xEB, 0x06, 0x8B, 0x45,
    0x76, 0xFF, 0x45, 0x76, 0x8B, 0x45, 0x76, 0x3B, 0x45, 0x7A, 0x7D, 0x70, 0x8B, 0x45, 0x76, 0x8B,
    0x04, 0x45, 0x22, 0x95, 0x67, 0x00, 0xC1, 0xF8, 0x10, 0x89, 0x45, 0x7E, 0x8D, 0x4D, 0xCA, 0x8D,
    0x55, 0x7E, 0xB8, 0x80, 0x4B, 0x7C, 0x00, 0x31, 0xDB, 0xE8, 0x32, 0x06, 0x00, 0x00, 0x89, 0x45,
    0x72, 0x8D, 0x45, 0xD2, 0xE8, 0x87, 0x29, 0x02, 0x00, 0x8B, 0x55, 0x76, 0x89, 0x04, 0x95, 0x88,
    0x95, 0x67, 0x00, 0x8B, 0x45, 0x76, 0x8B, 0x04, 0x85, 0x88, 0x95, 0x67, 0x00, 0xE8, 0xAE, 0x1A,
    0x02, 0x00, 0x8B, 0x7D, 0x76, 0xC1, 0xE7, 0x08, 0x89, 0xC6, 0x81, 0xC7, 0x90, 0x61, 0x67, 0x00,
    0x57, 0x8A, 0x06, 0x88, 0x07, 0x3C, 0x00, 0x74, 0x10, 0x8A, 0x46, 0x01, 0x83, 0xC6, 0x02, 0x88,
    0x47, 0x01, 0x83, 0xC7, 0x02, 0x3C, 0x00, 0x75, 0xE8, 0x5F, 0xEB, 0x82, 0x83, 0x3D, 0xF4, 0x4B,
    0x7C, 0x00, 0x04, 0x75, 0x27, 0x8D, 0x4D, 0xCA, 0xBA, 0xDC, 0x4C, 0x7C, 0x00, 0x31, 0xDB, 0x31,
    0xC0, 0xE8, 0xCA, 0x05, 0x00, 0x00, 0x89, 0x45, 0x72, 0x83, 0x7D, 0x72, 0x00, 0x75, 0x0D, 0xA1,
    0x22, 0x95, 0x67, 0x00, 0xC1, 0xF8, 0x10, 0xE8, 0xE4, 0x66, 0x02, 0x00, 0x8D, 0xA5, 0x82, 0x00,
    0x00, 0x00, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
];
pub const R598_4509D0_EA: u32 = 0x004509D0;
pub const R598_4509D0_FNV1A64: u64 = 0x5985D26CA3D02CA2;

pub const R598_5113E0_CODE: [u8; 324] = [
    0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x83, 0x3D, 0xDC, 0x87,
    0x82, 0x00, 0x00, 0x75, 0x0B, 0x9B, 0xDB, 0xE3, 0x9B, 0xD9, 0x2D, 0x64, 0x15, 0x82, 0x00, 0x9B,
    0xB8, 0x03, 0x00, 0x00, 0x00, 0xE8, 0x26, 0x81, 0xF5, 0xFF, 0xE8, 0x21, 0x80, 0xF5, 0xFF, 0x8B,
    0x0D, 0xEC, 0x4B, 0x7C, 0x00, 0x83, 0xF9, 0x01, 0x75, 0x28, 0xA1, 0xDC, 0x8F, 0x82, 0x00, 0xE8,
    0x4C, 0xFF, 0xFF, 0xFF, 0xB8, 0x90, 0x3A, 0x85, 0x00, 0x31, 0xD2, 0xE8, 0x30, 0x8F, 0x00, 0x00,
    0xE8, 0x8B, 0x87, 0x00, 0x00, 0x31, 0xC0, 0xE8, 0xE4, 0xFC, 0xFF, 0xFF, 0x89, 0xCA, 0x31, 0xC0,
    0xEB, 0x32, 0xA1, 0xDC, 0x8F, 0x82, 0x00, 0xE8, 0x24, 0xFF, 0xFF, 0xFF, 0xB8, 0x90, 0x3A, 0x85,
    0x00, 0x31, 0xD2, 0xE8, 0x08, 0x8F, 0x00, 0x00, 0xE8, 0x63, 0x87, 0x00, 0x00, 0x31, 0xC0, 0xE8,
    0xBC, 0xFC, 0xFF, 0xFF, 0xE8, 0x87, 0xF9, 0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x0C, 0xB8, 0x01, 0x00,
    0x00, 0x00, 0x31, 0xD2, 0xE8, 0xA7, 0xFC, 0xFF, 0xFF, 0xE8, 0x32, 0xFF, 0xFF, 0xFF, 0x8B, 0x5D,
    0xFC, 0x85, 0xDB, 0x74, 0x3C, 0x83, 0x3D, 0xDC, 0x8F, 0x82, 0x00, 0x00, 0x75, 0x0F, 0xC7, 0x05,
    0xDC, 0x8F, 0x82, 0x00, 0x01, 0x00, 0x00, 0x00, 0xE8, 0x23, 0xFF, 0xFF, 0xFF, 0xE8, 0xBE, 0xBA,
    0xF5, 0xFF, 0xE8, 0x39, 0x7F, 0xF5, 0xFF, 0x83, 0x3D, 0x70, 0x3B, 0x85, 0x00, 0x00, 0x75, 0x05,
    0xE8, 0x0B, 0x1F, 0xF8, 0xFF, 0xE8, 0xC6, 0xBA, 0xF5, 0xFF, 0xE8, 0x71, 0x7F, 0xF5, 0xFF, 0xEB,
    0x14, 0x83, 0x3D, 0xDC, 0x8F, 0x82, 0x00, 0x00, 0x74, 0x0B, 0x89, 0x1D, 0xDC, 0x8F, 0x82, 0x00,
    0xE8, 0xFB, 0xFE, 0xFF, 0xFF, 0x83, 0x3D, 0xDC, 0x8F, 0x82, 0x00, 0x00, 0x75, 0x05, 0xE8, 0x1D,
    0xEB, 0x56, 0x02, 0xB8, 0x03, 0x00, 0x00, 0x00, 0xE8, 0x63, 0x80, 0xF5, 0xFF, 0x83, 0x3D, 0xDC,
    0x87, 0x82, 0x00, 0x00, 0x75, 0x27, 0x9B, 0xDB, 0xE3, 0x9B, 0x9B, 0xD9, 0x3D, 0x60, 0x15, 0x82,
    0x00, 0x9B, 0xA1, 0x60, 0x15, 0x82, 0x00, 0xA3, 0x64, 0x15, 0x82, 0x00, 0x25, 0xFF, 0xF0, 0xFF,
    0xFF, 0xA3, 0x60, 0x15, 0x82, 0x00, 0xD9, 0x2D, 0x60, 0x15, 0x82, 0x00, 0x9B, 0x89, 0xEC, 0x5D,
    0x5A, 0x59, 0x5B, 0xC3,
];
pub const R598_5113E0_EA: u32 = 0x005113E0;
pub const R598_5113E0_FNV1A64: u64 = 0x5B6BF20C6F4ECFF5;

pub const R598_448540_CODE: [u8; 310] = [
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x89, 0x5D, 0xF8, 0x89,
    0x4D, 0xFC, 0x8B, 0x45, 0xF0, 0x83, 0xB8, 0x3C, 0x08, 0x00, 0x00, 0x08, 0x0F, 0x8D, 0x0E, 0x01,
    0x00, 0x00, 0xD9, 0x05, 0x15, 0x31, 0x59, 0x00, 0xD9, 0xEE, 0xD9, 0x45, 0x0C, 0xD8, 0xD1, 0xDF,
    0xE0, 0x9E, 0x73, 0x04, 0xD9, 0xC9, 0xEB, 0x09, 0xD8, 0xD2, 0xDF, 0xE0, 0x9E, 0x76, 0x02, 0xD9,
    0xCA, 0xDD, 0xC1, 0xDD, 0xC2, 0xD9, 0x5D, 0x0C, 0x8B, 0x55, 0xF0, 0x8B, 0x92, 0x3C, 0x08, 0x00,
    0x00, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0xC1, 0xE0, 0x03, 0x8B, 0x55, 0xF0,
    0x01, 0xC2, 0x8B, 0x45, 0xF4, 0x89, 0x82, 0x40, 0x08, 0x00, 0x00, 0x8B, 0x55, 0xF0, 0x8B, 0x92,
    0x3C, 0x08, 0x00, 0x00, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0xC1, 0xE0, 0x03,
    0x8B, 0x55, 0xF0, 0x01, 0xC2, 0x8B, 0x45, 0xF8, 0x89, 0x82, 0x44, 0x08, 0x00, 0x00, 0x8B, 0x55,
    0xF0, 0x8B, 0x92, 0x3C, 0x08, 0x00, 0x00, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0,
    0xC1, 0xE0, 0x03, 0x8B, 0x55, 0xF0, 0x01, 0xC2, 0x8B, 0x45, 0xFC, 0x89, 0x82, 0x48, 0x08, 0x00,
    0x00, 0x8B, 0x55, 0xF0, 0x8B, 0x92, 0x3C, 0x08, 0x00, 0x00, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00,
    0x00, 0x29, 0xD0, 0xC1, 0xE0, 0x03, 0x8B, 0x55, 0xF0, 0x01, 0xC2, 0x8B, 0x45, 0x08, 0x89, 0x82,
    0x4C, 0x08, 0x00, 0x00, 0xD9, 0x45, 0x0C, 0xD8, 0x0D, 0x19, 0x31, 0x59, 0x00, 0x83, 0xEC, 0x04,
    0xDB, 0x1C, 0x24, 0x58, 0x89, 0xC2, 0x8B, 0x4D, 0xF0, 0x8B, 0x89, 0x3C, 0x08, 0x00, 0x00, 0x8D,
    0x04, 0x8D, 0x00, 0x00, 0x00, 0x00, 0x29, 0xC8, 0xC1, 0xE0, 0x03, 0x03, 0x45, 0xF0, 0x89, 0x90,
    0x50, 0x08, 0x00, 0x00, 0x8B, 0x55, 0xF0, 0x8B, 0x92, 0x3C, 0x08, 0x00, 0x00, 0x8D, 0x04, 0x95,
    0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0xC1, 0xE0, 0x03, 0x8B, 0x55, 0xF0, 0x01, 0xC2, 0x8B, 0x45,
    0x10, 0x89, 0x82, 0x54, 0x08, 0x00, 0x00, 0x8B, 0x45, 0xF0, 0xFF, 0x80, 0x3C, 0x08, 0x00, 0x00,
    0x89, 0xEC, 0x5D, 0xC2, 0x0C, 0x00,
];
pub const R598_448540_EA: u32 = 0x00448540;
pub const R598_448540_FNV1A64: u64 = 0x337E7AF03F12E8D9;

pub const R598_49E6D0_CODE: [u8; 304] = [
    0x51, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x14, 0x04, 0x00, 0x00, 0x8B, 0x0D, 0x98, 0x39,
    0x5C, 0x00, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xEC, 0x89, 0x5D, 0xF0, 0x89, 0x4D, 0xF8, 0xB9, 0x10,
    0x00, 0x00, 0x00, 0x83, 0x7D, 0xF4, 0x00, 0x0F, 0x84, 0xF3, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF4,
    0x8A, 0x10, 0x89, 0x0D, 0x98, 0x39, 0x5C, 0x00, 0x84, 0xD2, 0x0F, 0x84, 0xE0, 0x00, 0x00, 0x00,
    0x8B, 0x75, 0xF4, 0x8D, 0xBD, 0xEC, 0xFB, 0xFF, 0xFF, 0x57, 0x8A, 0x06, 0x88, 0x07, 0x3C, 0x00,
    0x74, 0x10, 0x8A, 0x46, 0x01, 0x83, 0xC6, 0x02, 0x88, 0x47, 0x01, 0x83, 0xC7, 0x02, 0x3C, 0x00,
    0x75, 0xE8, 0x5F, 0xF6, 0x05, 0xC0, 0x87, 0x82, 0x00, 0x01, 0x74, 0x0F, 0xBA, 0x04, 0x00, 0x00,
    0x00, 0xB8, 0xBF, 0x02, 0x00, 0x00, 0xE8, 0x25, 0xAA, 0xFC, 0xFF, 0x83, 0x3D, 0x84, 0x92, 0x72,
    0x00, 0x00, 0x74, 0x30, 0x8B, 0x45, 0xEC, 0xE8, 0x44, 0xF6, 0xFF, 0xFF, 0x89, 0x45, 0xEC, 0x8B,
    0x45, 0xF0, 0xE8, 0x89, 0xF6, 0xFF, 0xFF, 0x89, 0x45, 0xF0, 0x8B, 0x5D, 0xF0, 0x8B, 0x55, 0xEC,
    0x8D, 0x85, 0xEC, 0xFB, 0xFF, 0xFF, 0xE8, 0xF5, 0x0E, 0x09, 0x00, 0xDD, 0xD8, 0xE8, 0x8E, 0x10,
    0x09, 0x00, 0xEB, 0x57, 0x8D, 0x85, 0xEC, 0xFB, 0xFF, 0xFF, 0x8B, 0x15, 0xBC, 0xB5, 0x72, 0x00,
    0xE8, 0xFB, 0xF7, 0xFF, 0xFF, 0x8D, 0x85, 0xEC, 0xFB, 0xFF, 0xFF, 0x50, 0x8B, 0x45, 0xF0, 0x6A,
    0x00, 0x89, 0x45, 0xFC, 0x83, 0xEC, 0x04, 0xDB, 0x45, 0xFC, 0xD9, 0x1C, 0x24, 0x8B, 0x45, 0xEC,
    0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0xA1, 0xBC, 0xB5, 0x72, 0x00, 0xDB, 0x45, 0xFC, 0xC1, 0xE0,
    0x04, 0xD9, 0x1C, 0x24, 0x8B, 0x80, 0x90, 0x84, 0x5B, 0x00, 0x31, 0xD2, 0xE8, 0x2F, 0x4E, 0x0B,
    0x00, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xE8, 0x95, 0xA9, 0xFC, 0xFF, 0xF6, 0x05, 0xC0, 0x87, 0x82,
    0x00, 0x01, 0x74, 0x0C, 0xB8, 0xBF, 0x02, 0x00, 0x00, 0x31, 0xD2, 0xE8, 0x80, 0xA9, 0xFC, 0xFF,
    0x8B, 0x4D, 0xF8, 0x89, 0x0D, 0x98, 0x39, 0x5C, 0x00, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x59, 0xC3,
];
pub const R598_49E6D0_EA: u32 = 0x0049E6D0;
pub const R598_49E6D0_FNV1A64: u64 = 0x6F84BCE6825847E5;

pub const R598_48FA30_CODE: [u8; 253] = [
    0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x31, 0xD2, 0x89,
    0x55, 0xF8, 0x89, 0x55, 0xFC, 0x83, 0x3D, 0xEC, 0x4B, 0x7C, 0x00, 0x01, 0x7E, 0x11, 0x66, 0x83,
    0x3D, 0x0C, 0x65, 0x82, 0x00, 0x00, 0x75, 0x07, 0xC7, 0x45, 0xFC, 0x01, 0x00, 0x00, 0x00, 0xA1,
    0xF4, 0x4B, 0x7C, 0x00, 0x83, 0xF8, 0x03, 0x0F, 0x87, 0x77, 0x00, 0x00, 0x00, 0xFF, 0x24, 0x85,
    0x1C, 0xFA, 0x48, 0x00, 0x83, 0x3D, 0xB4, 0x4C, 0x7C, 0x00, 0x00, 0x75, 0x1B, 0xA1, 0xB8, 0x4C,
    0x7C, 0x00, 0x85, 0xC0, 0x75, 0x12, 0x83, 0x3D, 0xBC, 0x4C, 0x7C, 0x00, 0x00, 0x75, 0x09, 0x83,
    0x3D, 0xC0, 0x4C, 0x7C, 0x00, 0x00, 0x74, 0x05, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0x45, 0xF8,
    0x83, 0x7D, 0xF8, 0x00, 0x74, 0x4B, 0xB8, 0xBE, 0x03, 0x00, 0x00, 0xEB, 0x49, 0x83, 0x3D, 0xC4,
    0x4C, 0x7C, 0x00, 0x00, 0x75, 0x09, 0x83, 0x3D, 0xC0, 0x4C, 0x7C, 0x00, 0x00, 0x74, 0x07, 0xB8,
    0x01, 0x00, 0x00, 0x00, 0xEB, 0x02, 0x31, 0xC0, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x00, 0x74,
    0x20, 0xB8, 0xBE, 0x03, 0x00, 0x00, 0xEB, 0x1E, 0x31, 0xFF, 0x89, 0x7D, 0xF8, 0xC7, 0x45, 0xFC,
    0x01, 0x00, 0x00, 0x00, 0x83, 0x7D, 0xF8, 0x00, 0x74, 0x07, 0xB8, 0xBE, 0x03, 0x00, 0x00, 0xEB,
    0x05, 0xB8, 0xBF, 0x03, 0x00, 0x00, 0xE8, 0x85, 0x05, 0x0A, 0x00, 0x8B, 0x55, 0xF0, 0x89, 0x42,
    0x58, 0x83, 0x7D, 0xFC, 0x00, 0x74, 0x13, 0x8B, 0x45, 0xF0, 0x80, 0x48, 0x08, 0x01, 0x8B, 0x45,
    0xF4, 0x80, 0x48, 0x08, 0x01, 0x89, 0xEC, 0x5D, 0x5F, 0xC3, 0x8B, 0x45, 0xF0, 0x80, 0x60, 0x08,
    0xFE, 0x8B, 0x45, 0xF4, 0x80, 0x60, 0x08, 0xFE, 0x89, 0xEC, 0x5D, 0x5F, 0xC3,
];
pub const R598_48FA30_EA: u32 = 0x0048FA30;
pub const R598_48FA30_FNV1A64: u64 = 0x08DF1B3E46AE3107;

/// Runtime-patched bytes of `sub_5113E0`:
/// * 6/7 dumps change the rel32 immediate at 0x5114E1..E2 (call 0x511320 is
///   redirected to a per-process trampoline; see `verify_dump_numbers_g.py`)
/// * `pause` also replaces the first 6 body bytes with `e9 1f 2a d2 0b 90`.
pub const R598_5113E0_NORMALIZED_FNV1A64: u64 = 0xEF47_1F71_F743_8782;
pub const R598_5113E0_REL16_AT_5114E1: [u16; 7] =
    [0x0256, 0x068A, 0x0B6B, 0x0745, 0x0B6A, 0x06BA, 0x0692];
/// `pause` entry JMP (5 bytes) plus the following 0x90 pad byte.
pub const R598_5113E0_PAUSE_ENTRY: [u8; 6] = [0xE9, 0x1F, 0x2A, 0xD2, 0x0B, 0x90];

/// `dialog` snapshot replaces the first 6 bytes of `sub_49E6D0` with a JMP to
/// 0x1CD12D2F + the 0x90 pad byte.
pub const R598_49E6D0_DIALOG_ENTRY: [u8; 6] = [0xE9, 0x2F, 0x2D, 0xD1, 0x1C, 0x90];
pub const R598_49E6D0_NORMALIZED_FNV1A64: u64 = 0xDFE7_4978_C584_4BA8;

// ===========================================================================
// sub_526230 @ 0x00526230 - CD/MD track-name builder (553 B)
// ===========================================================================
//
// a1=EAX track/station index, a2=EDX mode, a3=ECX unused argument, a4=EBX
// language index.  Mode 50 ("CD") appends "\\%sCDes"; mode 52 ("MD") appends
// "\\%sMDes"; mode 51 is a pure gate on dword_87F340.  Mode 50/52 only run for
// a1 in 0..=0x31; the path is "%sAudio\\%s" with off_5BF2B8[a4], then
// "\\%s<CDes|MDes>" with sub_4725F0(a1).  sub_525EB0 loads the audio bank; on
// non-zero result it calls sub_41F4C0(100, 7C3CF0 / 2), stores 87F344 = a2 and
// returns sub_525FD0(0).  sub_525EB0 sets 87F340 = 1, so the 7/7 observed
// 87F340==0 means the success path never ran in these snapshots.

pub const R598_526230_87F338: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R598_526230_87F340: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R598_526230_87F344: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R598_526230_7C3CF0: [u32; 7] = [
    0x00000064, 0x00000064, 0x00000064, 0x00000064, 0x00000064, 0x00000061, 0x00000061,
];
pub const R598_526230_5AEBF4: [u32; 7] = [
    0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
];
pub const R598_526230_NAME_PTRS: [u32; 8] = [
    0x0059EE35, 0x0059EE3D, 0x0059EE44, 0x0059EE4B, 0x0059EE53, 0x0059EE5B, 0x0059EE63, 0x0059EE6B,
];
pub const R598_526230_NAMES: [&str; 8] = [
    "English", "German", "French", "Spanish", "Italian", "Swedish", "English", "pgnorm",
];
pub const R598_526230_FMT_PATH: u32 = 0x0059EE04; // "%sAudio\\%s"
pub const R598_526230_FMT_CDES: u32 = 0x0059EE0F; // "\\%sCDes"
pub const R598_526230_FMT_PATH_MD: u32 = 0x0059EE17; // "%sAudio\\%s"
pub const R598_526230_FMT_MDES: u32 = 0x0059EE22; // "\\%sMDes"

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum R598526230Action {
    /// No branch matched (a2 not in {50,51,52} or a1 outside 0..=0x31).
    Return,
    /// a2 == 51 and dword_87F340 != 0: calls 525FD0(a1).
    Mode51Run,
    /// a2 == 50 (CD): "%sAudio\\%s" + "\\%sCDes".
    LoadCdes,
    /// a2 == 52 (MD): "%sAudio\\%s" + "\\%sMDes".
    LoadMdes,
}

/// Register-level branch selection of `sub_526230` (no side effects).
pub fn r598_526230_action(a1: i32, a2: u32, d_87f340: u32) -> R598526230Action {
    if a2 == 51 {
        return if d_87f340 != 0 {
            R598526230Action::Mode51Run
        } else {
            R598526230Action::Return
        };
    }
    if !(0..=0x31).contains(&a1) {
        return R598526230Action::Return;
    }
    match a2 {
        50 => R598526230Action::LoadCdes,
        52 => R598526230Action::LoadMdes,
        _ => R598526230Action::Return,
    }
}

pub fn r598_526230_suffix_va(md: bool) -> u32 {
    if md {
        R598_526230_FMT_MDES
    } else {
        R598_526230_FMT_CDES
    }
}

/// `dword_7C3CF0 / 2` exactly as the signed SAR sequence does it.
pub fn r598_526230_half_progress(v: i32) -> i32 {
    v.wrapping_sub(v >> 31) >> 1
}

// ===========================================================================
// Round 648 z6: dump-code observed-state oracle for sub_526230
// ===========================================================================
//
// The oracle at build/recon/round648/z6/oracle_526230.py executes the retail
// 0x00526230 body (553 B, identical to re/ida/bin/nfs4.exe at the same VA in
// 7/7 dumps) in Unicorn on each dump's own memory.  The real track helpers
// 0x472D40 / 0x4725F0 / 0x4FC9D0 run from dump code:
//   * 0x472D40(a1) == 0 for every a1 in 0..=49 in all seven dumps, so the
//     `sub_472620` branch is not taken in the observed state.
//   * 0x4725F0(a1) returns the 23 car names below (a1 0..=22); a1 >= 23 -> 0.
//   * 0x4FC9D0(12) -> "Data\\Showcase\\" (the "%sAudio\\%s" directory prefix).
// Only boundary callees are recorders: 0x545E80 sprintf_ (the two formats are
// "%sAudio\\%s" and "\\%sCDes"/"\\%sMDes"; the recorder implements them), plus
// 0x525EB0 / 0x41F4C0 / 0x525FD0 / 0x526130.  Both return values of 0x525EB0
// and both values of dword_87F340 are exercised (observed dumps have 0).

/// Round 648: `sub_4725F0(a1)` names in all seven dumps, for a1 0..=22.
/// a1 23..=49 returns NULL in all seven dumps.
pub const R648_526230_TRACK_NAMES: [&str; 23] = [
    "Bmw5", "BZ3R", "Bcam", "B911", "Ccam", "Ccor", "Fm50", "Ff50", "JXKR", "Elni", "Ldia", "Mcf1",
    "MClk", "MSlk", "Pfir", "P911", "PBmw", "Pcam", "Pcor", "Pdia", "Peln", "PP91", "Knoc",
];

/// Round 648: `sub_4FC9D0(12)` in all seven dumps -> `Data\Showcase\`.
pub const R648_526230_AUDIO_ROOT: &str = "Data\\Showcase\\";

/// Round 648: construct the `"%sAudio\\%s" + "\\%sCDes|MDes"` path.  The
/// suffix format strings come from the dump (`0x59EE04`, `0x59EE0F`,
/// `0x59EE17`, `0x59EE22`); the oracle saw the full result strings below.
pub fn r598_526230_path(dir: &str, language: &str, track_name: &str, md: bool) -> String {
    let suffix = if md { "MDes" } else { "CDes" };
    format!("{}Audio\\{}\\{}{}", dir, language, track_name, suffix)
}

/// Round 648: the observable side effects of one `sub_526230` call, as
/// recorded by the dump-code oracle.  `a1..a4` are EAX/EDX/ECX/EBX;
/// `d338`/`d340`/`d344` are dword_87F338/87F340/87F344 before the call;
/// `probe_ok` is the return value of the boundary callee sub_525EB0 and
/// `play_ret` is the return value of sub_525FD0.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct R598526230Outcome {
    /// The built path, if a CD/MD branch was entered (set before the probe).
    pub path: Option<String>,
    /// dword_87F338 != 0 -> sub_526130() is called before anything else.
    pub called_526130: bool,
    /// `(100, dword_7C3CF0 / 2)` passed to sub_41F4C0 when it is called.
    pub volume: Option<(u32, i32)>,
    /// Value left in dword_87F344 (mode 50/51/52 on success, else d344).
    pub dword_87f344: u32,
    /// EAX argument to sub_525FD0 when it is called (0 for CD/MD, a1 for 51).
    pub play_arg: Option<u32>,
    /// Function return value (a2 on no branch, sub_525EB0's 0 on probe fail,
    /// or sub_525FD0's return value on success).
    pub ret: u32,
}

#[allow(clippy::too_many_arguments)]
pub fn r598_526230_run(
    a1: i32,
    a2: u32,
    a3: u32,
    dir: &str,
    language: &str,
    track_name: &str,
    d338: u32,
    d340: u32,
    d344: u32,
    d7c3cf0: i32,
    probe_ok: bool,
    play_ret: u32,
) -> R598526230Outcome {
    let _ = a3; // ECX is not read by the branch logic (only forwarded state).
    let half = r598_526230_half_progress(d7c3cf0);
    let mut out = R598526230Outcome {
        path: None,
        called_526130: d338 != 0,
        volume: None,
        dword_87f344: d344,
        play_arg: None,
        ret: a2,
    };
    if a2 == 51 {
        if d340 != 0 {
            out.volume = Some((100, half));
            out.dword_87f344 = 51;
            out.play_arg = Some(a1 as u32);
            out.ret = play_ret;
        }
        return out;
    }
    if !(0..=0x31).contains(&a1) {
        return out;
    }
    match a2 {
        50 | 52 => {
            out.path = Some(r598_526230_path(dir, language, track_name, a2 == 52));
            if probe_ok {
                out.volume = Some((100, half));
                out.dword_87f344 = a2;
                out.play_arg = Some(0);
                out.ret = play_ret;
            } else {
                out.ret = 0;
            }
        }
        _ => {}
    }
    out
}

// ===========================================================================
// sub_486500 @ 0x00486500 - replay/save file enumerator (422 B)
// ===========================================================================
//
// a1=EAX extension (a second register argument (kind) is unused by the body).
// Builds "%sreplay.%s" (directory from
// sub_4FC9D0(1), extension "rp4"): if a1 == "rp4" and sub_547DE0() != 0 it
// converts the wide replay path via sub_530080(0x376) and calls
// sub_489410/sub_489200.  Then it builds "%sSaves\\*.%s" with a1, enumerates
// with sub_54AC30/sub_54AB80, calls sub_486A50 + sub_489410 + sub_489200 per
// item and breaks at 200 iterations.  Finally it asks sub_487C50() twice: if
// cur != 0 && cur < initial sub_489520() it calls sub_489580(cur-1).
// sub_489520 dereferences [this+0x84] (via sub_487C50), so the observed
// dword_7273A8==0 on all 7 images means the function was never called there.

pub const R598_486500_7273A8: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R598_486500_KIND_PTRS: [u32; 4] = [0x00596368, 0x0059636C, 0x00596370, 0x00596374];
pub const R598_486500_KINDS: [&str; 4] = ["rp4", "gst", "kot", "trn"];
pub const R598_486500_STR_RP4: u32 = 0x00596347;
pub const R598_486500_FMT_REPLAY: &str = "%sreplay.%s";
pub const R598_486500_FMT_SAVES: &str = "%sSaves\\*.%s";
pub const R598_486500_ITER_LIMIT: u32 = 200;
pub const R598_486500_CMP_200_BYTES: [u8; 7] = [0x81, 0x7D, 0xF4, 0xC8, 0x00, 0x00, 0x00];
/// Round 648 z6: the dialog widget table is one global array of 70-dword
/// records split into sentinel-terminated groups.  Dialog group 111..123 is
/// the file manager screen and contains the four widgets looked up by
/// `sub_4863F0`: DESCRIPTION_BOX=116, FILE_LIST=117, loadnow=118,
/// DELETE_FILE=119.  The old "no FileList record" statement was a scan gap
/// (it only covered record names after a different group start).
pub const R648_486500_DIALOG_GROUP: [u32; 13] = [
    111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123,
];
pub const R648_486500_DESC_BOX: u32 = 116;
pub const R648_486500_FILE_LIST: u32 = 117;
pub const R648_486500_LOADNOW: u32 = 118;
pub const R648_486500_DELETE_FILE: u32 = 119;
/// The three callback slots `sub_4863F0` would write for the FILE_LIST record:
/// `v8[28]=485FD0` (only DESCRIPTION_BOX), `v8[32]=486060`, `v8[33]` for the
/// two buttons (485F20 / 485B80).  Observed: all 0 in dialog.
pub const R648_486500_FILE_LIST_CALLBACKS: [u32; 4] = [0, 0, 0, 0];
/// `dword_7274B0` / `dword_7274B4` are set by `sub_4863F0` to the DELETE_FILE
/// and loadnow widget pointers; observed 0 in 7/7 dumps.
pub const R648_486500_DIALOG_PTRS: [u32; 7] = [0; 7];

pub fn r598_486500_kind(kind: u32) -> Option<&'static str> {
    R598_486500_KINDS.get(kind as usize).copied()
}

/// `strcmp(a1,"rp4") == 0 && sub_547DE0() != 0`.
pub fn r598_486500_special_copy(ext: &str, sub_547de0_nonzero: bool) -> bool {
    ext == "rp4" && sub_547de0_nonzero
}

pub fn r598_486500_iter_stops(counter: u32) -> bool {
    counter >= R598_486500_ITER_LIMIT
}

/// Final `sub_487C50() != 0 && sub_487C50() < initial` trim predicate.
pub fn r598_486500_needs_trim(cur: i32, initial: i32) -> bool {
    cur != 0 && cur < initial
}

pub fn r598_486500_template(ext: &str) -> String {
    format!("%sSaves\\*.{}", ext)
}

// ===========================================================================
// sub_4E5110 @ 0x004E5110 - generic acquisition list insert (387 B)
// ===========================================================================
//
// a1=EAX pointer-to-holder, a2=EDX key, a3=ECX callback.  Returns 0 when
// a1==0 or *a1==0.  Otherwise obj=*a1, v10=[obj+0x10]; if [obj+0x20]!=0 it
// enters that CRITICAL_SECTION.  Calls sub_4E5880(obj,key).  On null it leaves
// the CS and returns 0.  When v10==0 it calls [obj+0xC] twice (once with a4)
// and while the first result > the second it frees/reallocates the node to
// size v11+16 and splices it into the doubly linked list ([obj+0x28]/[+0x2C]).
// Then it calls a3() if non-null else sub_548660(v4, node+0xC), sets
// [obj+0x24]=1, leaves the CS and returns 1.
//
// Dump: three holders are null (early return 0).  Three live objects have
// v10=0x78 (not 0), [obj+0xC]=0, cs!=0, flag=1, head=tail=0 -> the grow/splice
// block is gated off and the observed state is the post-flag=1 list.

pub const R598_4E5110_NULL_HOLDERS: [u32; 3] = [0x008526B0, 0x008526B8, 0x00852758];
pub const R598_4E5110_LIVE_HOLDERS: [u32; 3] = [0x008AF090, 0x008AF1B0, 0x008AF2D0];
pub const R598_4E5110_OBJ_HEAD: [[u32; 3]; 3] = [
    [0x0053BEA0, 0x0053BE20, 0x0053BFA0],
    [0x0053C630, 0x0053BE20, 0x0053C6A0],
    [0x0053CAB0, 0x0053BE20, 0x0053CC00],
];
pub const R598_4E5110_PAIRFINAL_OBJS: [u32; 3] = [0x091FB188, 0x091FB148, 0x091FB108];
pub const R598_4E5110_V10: [u32; 7] = [
    0x00000078, 0x00000078, 0x00000078, 0x00000078, 0x00000078, 0x00000078, 0x00000078,
];
pub const R598_4E5110_FLAG: [u32; 7] = [
    0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
];
pub const R598_4E5110_HEAD_TAIL: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R598_4E5110_CB_C: u32 = 0;
pub const R598_4E5110_ALLOC_NAME_VA: u32 = 0x0059A02D; // empty C string
pub const R598_4E5110_NODE_EXTRA: u32 = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R5984e5110Obj {
    pub v10: u32,
    pub cb_c: u32,
    pub cs: u32,
    pub flag: u32,
    pub head: u32,
    pub tail: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum R5984e5110Plan {
    /// a1 == null or *a1 == 0.
    EarlyReturn0,
    /// sub_4E5880 returned null: unlock if cs!=0, return 0.
    AcquireFailedReturn0 { unlock: bool },
    /// node acquired: skip/enter grow, run a3 (or sub_548660), flag=1, unlock.
    Acquired {
        grow_block: bool,
        unlock: bool,
        sets_flag: bool,
    },
}

pub fn r598_4e5110_plan(obj: Option<R5984e5110Obj>, acquire_ok: bool) -> R5984e5110Plan {
    let Some(obj) = obj else {
        return R5984e5110Plan::EarlyReturn0;
    };
    if !acquire_ok {
        return R5984e5110Plan::AcquireFailedReturn0 {
            unlock: obj.cs != 0,
        };
    }
    R5984e5110Plan::Acquired {
        grow_block: obj.v10 == 0,
        unlock: obj.cs != 0,
        sets_flag: true,
    }
}

/// Growth condition inside the `v10 == 0` block: `cb_first > cb_second`.
pub fn r598_4e5110_grow(v10: u32, cb_first: u32, cb_second: u32) -> bool {
    v10 == 0 && cb_first > cb_second
}

pub fn r598_4e5110_alloc_size(cb_result: u32) -> u32 {
    cb_result.wrapping_add(R598_4E5110_NODE_EXTRA)
}

// ===========================================================================
// sub_4509D0 @ 0x004509D0 - class-1 menu row builder (377 B)
// ===========================================================================
//
// sub_450FC0(1,&7C4B80,&count,0) counts class-1 records (the observed class-1
// FILE at 0x5C45D8 has count field +4 == 0 in all 7 images).  For each row it
// sets word_679390[i]=i+2582, word_6793F6[i]=1, dword_67945C[i]=0xFF1A7C6B,
// word_679524[i]=v6 (from sub_4510F0), then sentinel word_679390[count]=0 and
// qsort(sub_450910).  A second pass reads the sorted key at
// word_679522+2*i >> 16, calls sub_4510F0, dword_679588[i]=sub_473450() and
// copies sub_472590() into 256-byte strings at 0x676190.  Mode 4 only: if
// sub_4510F0(...,&dword_7C4CDC)==0 it calls sub_477220().  Observed mode 0,
// count 0, all arrays still zero -> only the empty-input path is observed.

pub const R598_4509D0_7C4B80: [u32; 7] = [
    0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
];
pub const R598_4509D0_67BE74_0: [u32; 7] = [
    0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
];
pub const R598_4509D0_7C4BF4: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R598_4509D0_7C4CDC: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R598_4509D0_CLASS1_FILE_PTR: [u32; 7] = [
    0x001C49E8, 0x001E4790, 0x001E4790, 0x001F4778, 0x001E4778, 0x001F46A8, 0x001E46B8,
];
pub const R598_4509D0_CLASS1_COUNT: [u32; 7] = [0; 7];
/// Round 639: `sub_450FC0`'s filter arg (EDX) is `&dword_7C4B80` and the
/// template arg is `off_5B07A0[1]=0x6796A0`; its first dword is 0 while
/// `dword_7C4B80==1`, so `sub_450EC0` rejects every record before counting.
pub const R598_4509D0_TEMPLATE_PTR: [u32; 7] = [0x0067_96A0; 7];
pub const R598_4509D0_TEMPLATE_FIRST: [u32; 7] = [0; 7];
pub const R598_4509D0_SENTINEL_679390: [u16; 7] = [0; 7];
pub const R598_4509D0_TAG_BASE: u16 = 2582;
pub const R598_4509D0_ROW_ACTIVE: u16 = 1;
pub const R598_4509D0_ROW_COLOR: u32 = 0xFF1A_7C6B;
pub const R598_4509D0_ROW_COLOR_I32: i32 = -15_041_429;
pub const R598_4509D0_CLASS1_ROW_BYTES: u32 = 0xA8;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct R5984509d0Rows {
    pub tags: Vec<u16>,
    pub active: Vec<u16>,
    pub colors: Vec<u32>,
    pub words: Vec<u16>,
}

/// First loop of `sub_4509D0` over the (observed: zero) class-1 record count.
pub fn r598_4509d0_build(count: u32, word_v6: u16) -> R5984509d0Rows {
    let n = count as usize;
    let mut rows = R5984509d0Rows {
        tags: Vec::with_capacity(n),
        active: Vec::with_capacity(n),
        colors: Vec::with_capacity(n),
        words: Vec::with_capacity(n),
    };
    let mut i: u16 = 0;
    for _ in 0..n {
        rows.tags.push(i.wrapping_add(R598_4509D0_TAG_BASE));
        rows.active.push(R598_4509D0_ROW_ACTIVE);
        rows.colors.push(R598_4509D0_ROW_COLOR);
        rows.words.push(word_v6);
        i = i.wrapping_add(1);
    }
    rows
}

/// `if (dword_7C4BF4 == 4)` tail gate.
pub fn r598_4509d0_runs_mode4_tail(d_7c4bf4: u32) -> bool {
    d_7c4bf4 == 4
}

// ===========================================================================
// sub_5113E0 @ 0x005113E0 - per-frame FPU / render-mode pump (324 B)
// ===========================================================================
//
// a1=EAX.  When dword_8287DC==0: finit + fldcw [821564] at entry, and at exit
// fninit, 821564 = 821560 (the fresh x87 CW 0x037F), then 821560 &=
// 0xFFFFF0FF (0x037F -> 0x007F) and fldcw [821560].  Both stores are visible
// 7/7: 821564=0x037F, 821560=0x007F.  Then it calls 469530(3), 469430,
// 511370(828FDC), 51A360(853A90,0), 519BC0, 511120(0,edx); if 7C4BEC!=1 and
// sub_510DF0()!=0 it calls 511120(1,0).  sub_510DF0 returns 0 when
// 7C4BEC==1 or 828FDC!=0.  511120 stores its args into 828FE8/828FEC and
// writes 5B0830/5B0834: a1==0 -> (0.2,0.8) when 510DF0()!=0 else (0.0,1.0);
// a1==1 -> (0.0,0.2).  All three output pairs are observed.

pub const R598_5113E0_8287DC: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R598_5113E0_821564: [u32; 7] = [
    0x0000037F, 0x0000037F, 0x0000037F, 0x0000037F, 0x0000037F, 0x0000037F, 0x0000037F,
];
pub const R598_5113E0_821560: [u32; 7] = [
    0x0000007F, 0x0000007F, 0x0000007F, 0x0000007F, 0x0000007F, 0x0000007F, 0x0000007F,
];
pub const R598_5113E0_7C4BEC: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R598_5113E0_828FDC: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000001,
];
pub const R598_5113E0_853A90: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R598_5113E0_853B70: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R598_5113E0_828FE8: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000001, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R598_5113E0_828FEC: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R598_5113E0_5B0834: [u32; 7] = [
    0x3E4CCCCD, 0x3E4CCCCD, 0x00000000, 0x3E4CCCCD, 0x3E4CCCCD, 0x00000000, 0x00000000,
];
pub const R598_5113E0_5B0830: [u32; 7] = [
    0x3F4CCCCD, 0x3F4CCCCD, 0x3E4CCCCD, 0x3F4CCCCD, 0x3F4CCCCD, 0x3F800000, 0x3F800000,
];
pub const R598_5113E0_CW_MASK: u32 = 0xFFFF_F0FF;
pub const R598_5113E0_SAVED_CW: u32 = 0x037F;
pub const R598_5113E0_FLOAT_CW: u32 = 0x007F;
pub const R598_5113E0_F_0_2: u32 = 0x3E4C_CCCD;
pub const R598_5113E0_F_0_8: u32 = 0x3F4C_CCCD;
pub const R598_5113E0_F_1_0: u32 = 0x3F80_0000;

/// `fnstcw` + `& 0xFFFFF0FF` (clear precision-control bits 8..11).
pub fn r598_5113e0_float_cw(saved: u32) -> u32 {
    saved & R598_5113E0_CW_MASK
}

pub fn r598_5113e0_uses_fpu_block(d_8287dc: u32) -> bool {
    d_8287dc == 0
}

pub fn r598_5113e0_special_branch(d_7c4bec: u32) -> bool {
    d_7c4bec == 1
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum R5985113Gesture {
    /// 828FE8=0, 5B0834=0.2, 5B0830=0.8: last 511120(0,..) with 510DF0()!=0.
    IdleDim,
    /// 828FE8=1, 5B0834=0.0, 5B0830=0.2: last 511120(1,0).
    ResetOne,
    /// 828FE8=0, 5B0834=0.0, 5B0830=1.0: last 511120(0,0) with 510DF0()==0.
    IdleFull,
}

/// Classify the dump-visible output of the last `sub_511120` call.
pub fn r598_5113e0_gesture(e8: u32, ec: u32, f0834: u32, f0830: u32) -> Option<R5985113Gesture> {
    if ec != 0 {
        return None;
    }
    match (e8, f0834, f0830) {
        (0, R598_5113E0_F_0_2, R598_5113E0_F_0_8) => Some(R5985113Gesture::IdleDim),
        (1, 0, R598_5113E0_F_0_2) => Some(R5985113Gesture::ResetOne),
        (0, 0, R598_5113E0_F_1_0) => Some(R5985113Gesture::IdleFull),
        _ => None,
    }
}

// ===========================================================================
// sub_448540 @ 0x00448540 - 8-slot x 24-byte event queue push (310 B)
// ===========================================================================
//
// result=EAX struct, a2=EDX, a3=ECX, a4=EBX, a5/a6/a7 on stack.  If
// [struct+0x83C] < 8 it clamps a6 to [0.0, flt_593115=10.0], stores
// [a2,a4,a3,a5] at +0,+4,+8,+12 of the 24-byte slot at struct+0x840, stores
// (int)(clamped*flt_593119=65536.0) at +16 (fistp, x87 round-to-nearest; the
// dumps' CW is 0x007F), a7 at +20, then increments [struct+0x83C].
// Caller 44B0F0 (0x44B3BE) clears +0xA05 with the explicit call
// (edx=5, ebx=10, ecx=6, a5=0, a6=0.0, a7=0) whose record is exactly the
// stale [5,10,6,0,0,0] observed in racer 0 slot 0 in 3 dumps.

pub const R598_448540_593115_BITS: [u32; 7] = [
    0x41200000, 0x41200000, 0x41200000, 0x41200000, 0x41200000, 0x41200000, 0x41200000,
];
pub const R598_448540_593119_BITS: [u32; 7] = [
    0x47800000, 0x47800000, 0x47800000, 0x47800000, 0x47800000, 0x47800000, 0x47800000,
];
pub const R598_448540_RACER_TABLE: [u32; 8] = [
    0x00661D98, 0x0066286C, 0x00663340, 0x00663E14, 0x006648E8, 0x006653BC, 0x00665E90, 0x00666964,
];
pub const R598_448540_CAPACITY: u32 = 8;
pub const R598_448540_SLOT_BYTES: u32 = 24;
pub const R598_448540_A6_MAX: f32 = 10.0;
pub const R598_448540_SCALE: f32 = 65_536.0;
pub const R598_448540_STALE_RECORD: [i32; 6] = [5, 10, 6, 0, 0, 0];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct R598448540Queue {
    pub count: u32,
    pub records: [[i32; 6]; 8],
}

pub const R598_448540_Q_COUNTS: [[u32; 8]; 7] = [[0; 8]; 7];

impl Default for R598448540Queue {
    fn default() -> Self {
        Self {
            count: 0,
            records: [[0; 6]; 8],
        }
    }
}

/// x87 clamps to [0,10]; NaN compares unordered -> C0=1 -> fxch -> 0.
pub fn r598_448540_clamp(a6: f32) -> f32 {
    if !(a6 >= 0.0) {
        0.0
    } else if a6 > R598_448540_A6_MAX {
        R598_448540_A6_MAX
    } else {
        a6
    }
}

/// `fld a6; fmul [65536.0]; fistp` with the observed CW rounding mode.
pub fn r598_448540_quantize(a6: f32) -> i32 {
    (r598_448540_clamp(a6) * R598_448540_SCALE).round_ties_even() as i32
}

/// Push one 24-byte slot; returns false (and changes nothing) when full.
#[allow(clippy::too_many_arguments)]
pub fn r598_448540_push(
    queue: &mut R598448540Queue,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: f32,
    a7: i32,
) -> bool {
    if queue.count >= R598_448540_CAPACITY {
        return false;
    }
    queue.records[queue.count as usize] = [a2, a4, a3, a5, r598_448540_quantize(a6), a7];
    queue.count += 1;
    true
}

/// Decode a dumped slot; field order is [a2, a4, a3, a5, quantized a6, a7].
pub fn r598_448540_decode(slot: [i32; 6]) -> (i32, i32, i32, i32, i32, i32) {
    (slot[0], slot[2], slot[1], slot[3], slot[4], slot[5])
}

// ===========================================================================
// sub_49E6D0 @ 0x0049E6D0 - 2D/3D text dispatcher (304 B)
// ===========================================================================
//
// a1=EAX text pointer (null checked), a2=EDX x, a3=EBX y.  The style pointer
// is resolved as [0x5B8490 + 16*dword_72B5BC] and passed in EAX to 553600.
// Saves dword_5C3998, sets it to 16, UTF-16 copies the
// string.  If (dword_8287C0 & 1) != 0 it brackets the draw with
// sub_469170(0x2BF,4)/(0x2BF,0); observed 8287C0=8 -> bit0 0, no bracket.
// If dword_729284 != 0: sub_49DDA0/49DDF0 coordinates then sub_52F670 +
// sub_52F810 (3D path).  Otherwise: sub_49DF90(text, dword_72B5BC),
// sub_553600(float(a2), float(a3), 0, text, table[eax]) and sub_469170(1).
// dword_729284=1 in six dumps (3D); dialog has 0, 72B5BC=1 and
// table[1] = 0x686BBB0 (a 0x2A-stride style object) instead of table[0]=0.

pub const R598_49E6D0_5C3998: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R598_49E6D0_8287C0: [u32; 7] = [
    0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008,
];
pub const R598_49E6D0_729284: [u32; 7] = [
    0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000000, 0x00000001,
];
pub const R598_49E6D0_72B5BC: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000001, 0x00000000,
];
pub const R598_49E6D0_TABLE_LOOKUP: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x0686BBB0, 0x00000000,
];
pub const R598_49E6D0_STYLE_OBJ_WORDS: [u32; 11] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000004, 0x0000002A, 0x00000000, 0x0000002A, 0x0000002A,
    0x0000002D, 0x00000040, 0x00000064,
];
pub const R598_49E6D0_TABLE_ROW2_FIRST: u32 = 0x5B4A_4C4B;
pub const R598_49E6D0_TABLE_ROW3_FIRST: u32 = 0x5958_4C4D;
pub const R598_49E6D0_TEMP_5C3998: u32 = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum R59849e6d0Route {
    /// dword_729284 != 0: sub_49DDA0/49DDF0 + sub_52F670/sub_52F810.
    ThreeD,
    /// dword_729284 == 0: sub_49DF90 + sub_553600 with the style word.
    Text { style_ptr: u32 },
}

pub fn r598_49e6d0_route(d_729284: u32, style_ptr: u32) -> R59849e6d0Route {
    if d_729284 != 0 {
        R59849e6d0Route::ThreeD
    } else {
        R59849e6d0Route::Text { style_ptr }
    }
}

pub fn r598_49e6d0_table_index(mode: u32) -> Option<usize> {
    if mode < 4 {
        Some(mode as usize)
    } else {
        None
    }
}

/// dword_5C3998 is saved, set to 16, then restored.
pub fn r598_49e6d0_saved_mode(saved: u32) -> u32 {
    saved
}

pub fn r598_49e6d0_has_perf_gate(d_8287c0: u32) -> bool {
    d_8287c0 & 1 != 0
}

// ===========================================================================
// sub_48FA30 @ 0x0048FA30 - "ASSISTS ON/OFF" label setter (253 B)
// ===========================================================================
//
// a1=EAX widget A, a2=EDX widget B.  Stores sub_530080(id) into [a1+0x58]
// (id = 0x3BE "Assists On" when v6 else 0x3BF "Assists Off"), then sets or
// clears bit 0 of byte+8 on both widgets; returns a2.
//
// v6 starts as (7C4BEC > 1 && word_82650C == 0) and then switches on
// 7C4BF4 via table 0x48FA1C = {0x48FA74,0x48FAD8,0x48FAD8,0x48FAAD}:
//   case 0: v6 = any of 7C4CB4/7C4CB8/7C4CBC/7C4CC0 != 0
//   case 1,2: v6 = true
//   case 3: v6 = (7C4CC4 != 0 || 7C4CC0 != 0)
// Observed 7/7: 7C4BEC=0, word_82650C=1, 7C4BF4=0, all five fields 0 ->
// v6=false -> id 0x3BF whose string table entry (dword_89A34C based) is
// "Assists Off" at offset 0x6615 (0x3BE "Assists On" at 0x660A).
// The ASSISTS widgets are not in the widget tables of any of the 7 dumps
// (pair: 13 records, dialog: 15 records), so only the decision + strings are
// observed, not the widget write.

pub const R598_48FA30_7C4BEC: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R598_48FA30_7C4BF4: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R598_48FA30_JUMP_TABLE: [u32; 4] = [0x0048FA74, 0x0048FAD8, 0x0048FAD8, 0x0048FAAD];
pub const R598_48FA30_ASSIST_STRING_OFFSETS: [u32; 2] = [0x0000660A, 0x00006615];
pub const R598_48FA30_89A34C: [u32; 7] = [
    0x05BA1A20, 0x03211A20, 0x032C1A20, 0x03231A20, 0x03211A20, 0x03211A20, 0x03191A20,
];
pub const R598_48FA30_82650C: [u16; 7] = [0x0001, 0x0001, 0x0001, 0x0001, 0x0001, 0x0001, 0x0001];
pub const R598_48FA30_FIELDS: [[u32; 5]; 7] = [
    [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000],
    [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000],
    [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000],
    [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000],
    [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000],
    [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000],
    [0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000],
];
pub const R598_48FA30_STRING_IDS: [u32; 2] = [0x3BE, 0x3BF];
pub const R598_48FA30_STRINGS: [&str; 2] = ["Assists On", "Assists Off"];
pub const R598_48FA30_CASE0: u32 = 0x0048_FA74;
pub const R598_48FA30_CASE12: u32 = 0x0048_FAD8;
pub const R598_48FA30_CASE3: u32 = 0x0048_FAAD;

/// Full v6 decision of `sub_48FA30`.
#[allow(clippy::too_many_arguments)]
pub fn r598_48fa30_v6(
    d_7c4bec: u32,
    word_82650c: u16,
    d_7c4bf4: u32,
    d_7c4cb4: u32,
    d_7c4cb8: u32,
    d_7c4cbc: u32,
    d_7c4cc0: u32,
    d_7c4cc4: u32,
) -> bool {
    let mut v6 = d_7c4bec > 1 && word_82650c == 0;
    match d_7c4bf4 {
        0 => {
            v6 = d_7c4cb4 != 0 || d_7c4cb8 != 0 || d_7c4cbc != 0 || d_7c4cc0 != 0;
        }
        1 | 2 => v6 = true,
        3 => v6 = d_7c4cc4 != 0 || d_7c4cc0 != 0,
        _ => {}
    }
    v6
}

pub fn r598_48fa30_string_id(on: bool) -> u32 {
    R598_48FA30_STRING_IDS[usize::from(!on)]
}

pub fn r598_48fa30_flags(flags: u8, on: bool) -> u8 {
    if on {
        flags | 1
    } else {
        flags & !1
    }
}

// ===========================================================================
// Round 649 a7: dump-code observed-state oracle for sub_486500
// ===========================================================================

// ---- 486500 oracle (generated) ----
/// Stub call names in the order of `R649486500Oracle::calls`.
pub const R649_486500_CALL_NAMES: [&'static str; 14] = [
    "489520", "488FB0", "4FC9D0", "545E80", "54A970", "547DE0", "530080", "489410", "489200",
    "54AC30", "54AB80", "486A50", "487C50", "489580",
];
pub const R649_486500_ORACLE_SCENARIOS: usize = 13;
pub const R649_486500_ORACLE_DIFFS: u32 = 0;

/// One dump-code observed-state oracle case for sub_486500.  `calls` is the
/// number of entries of each stub (order = R649_486500_CALL_NAMES);
/// `trim_edx` is EDX on the 489580 call (0xFFFF_FFFF when it was not called).
#[derive(Clone, Copy, Debug)]
pub struct R649486500Case {
    pub scenario: &'static str,
    pub eax: u32,
    pub v13: &'static str,
    pub v12_utf16: &'static str,
    pub calls: [u16; 14],
    pub trim_edx: u32,
}

pub const R649_486500_ORACLE: [R649486500Case; 13] = [
    R649486500Case {
        scenario: "rp4_nospecial_empty",
        eax: 0x00000000,
        v13: "X:/nfs4/Saves\\*.rp4",
        v12_utf16: "",
        calls: [1, 1, 2, 2, 1, 1, 0, 0, 0, 1, 0, 0, 1, 0],
        trim_edx: 0xFFFFFFFF,
    },
    R649486500Case {
        scenario: "rp4_special_empty",
        eax: 0x00000000,
        v13: "X:/nfs4/Saves\\*.rp4",
        v12_utf16: "X",
        calls: [1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 0, 0, 1, 0],
        trim_edx: 0xFFFFFFFF,
    },
    R649486500Case {
        scenario: "gst_special_empty",
        eax: 0x00000000,
        v13: "X:/nfs4/Saves\\*.gst",
        v12_utf16: "",
        calls: [1, 1, 2, 2, 1, 0, 0, 0, 0, 1, 0, 0, 1, 0],
        trim_edx: 0xFFFFFFFF,
    },
    R649486500Case {
        scenario: "trn_nospecial_items3",
        eax: 0x00000000,
        v13: "X:/nfs4/Saves\\*.trn",
        v12_utf16: "",
        calls: [1, 1, 2, 2, 1, 0, 0, 3, 3, 1, 3, 3, 1, 0],
        trim_edx: 0xFFFFFFFF,
    },
    R649486500Case {
        scenario: "rp4_special_items3",
        eax: 0x00000000,
        v13: "X:/nfs4/Saves\\*.rp4",
        v12_utf16: "X",
        calls: [1, 1, 2, 2, 1, 1, 1, 4, 4, 1, 3, 3, 1, 0],
        trim_edx: 0xFFFFFFFF,
    },
    R649486500Case {
        scenario: "rp4_items2_trim",
        eax: 0x00000000,
        v13: "X:/nfs4/Saves\\*.rp4",
        v12_utf16: "",
        calls: [1, 1, 2, 2, 1, 1, 0, 2, 2, 1, 2, 2, 2, 1],
        trim_edx: 0x00000004,
    },
    R649486500Case {
        scenario: "rp4_items2_cureq",
        eax: 0x00000005,
        v13: "X:/nfs4/Saves\\*.rp4",
        v12_utf16: "",
        calls: [1, 1, 2, 2, 1, 1, 0, 2, 2, 1, 2, 2, 2, 0],
        trim_edx: 0xFFFFFFFF,
    },
    R649486500Case {
        scenario: "rp4_items2_curgt",
        eax: 0x00000008,
        v13: "X:/nfs4/Saves\\*.rp4",
        v12_utf16: "",
        calls: [1, 1, 2, 2, 1, 1, 0, 2, 2, 1, 2, 2, 2, 0],
        trim_edx: 0xFFFFFFFF,
    },
    R649486500Case {
        scenario: "rp4_one_item_trim",
        eax: 0x00000000,
        v13: "X:/nfs4/Saves\\*.rp4",
        v12_utf16: "",
        calls: [1, 1, 2, 2, 1, 1, 0, 1, 1, 1, 1, 1, 2, 1],
        trim_edx: 0x00000004,
    },
    R649486500Case {
        scenario: "rp4_cap200",
        eax: 0x00000000,
        v13: "X:/nfs4/Saves\\*.rp4",
        v12_utf16: "",
        calls: [1, 1, 2, 2, 1, 1, 0, 200, 200, 1, 199, 200, 1, 0],
        trim_edx: 0xFFFFFFFF,
    },
    R649486500Case {
        scenario: "rp4_count199",
        eax: 0x00000000,
        v13: "X:/nfs4/Saves\\*.rp4",
        v12_utf16: "",
        calls: [1, 1, 2, 2, 1, 1, 0, 199, 199, 1, 199, 199, 1, 0],
        trim_edx: 0xFFFFFFFF,
    },
    R649486500Case {
        scenario: "gst_one_item_cur0_init0",
        eax: 0x00000000,
        v13: "X:/nfs4/Saves\\*.gst",
        v12_utf16: "",
        calls: [1, 1, 2, 2, 1, 0, 0, 1, 1, 1, 1, 1, 1, 0],
        trim_edx: 0xFFFFFFFF,
    },
    R649486500Case {
        scenario: "rp4_special_wide_cjk",
        eax: 0x00000000,
        v13: "X:/nfs4/Saves\\*.rp4",
        v12_utf16: "\u{5b58}\u{6863}\u{8def}\u{5f84}",
        calls: [1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 0, 0, 1, 0],
        trim_edx: 0xFFFFFFFF,
    },
];
/// FNV-1a64 over the canonical JSON of all 7 dumps x 13 scenarios.
pub const R649_486500_ORACLE_FNV64: u64 = 0xD1E28A87CCE07A5D;

pub const R649_486500_ORACLE_SAMPLE_V13: &str = "X:/nfs4/Saves\\*.rp4";

/// Six direct E8 call sites of 0x486500 in the retail .code: four one-line
/// kind wrappers 485A70 (EDX=3, "trn"), 485AA0 (EDX=2, "kot"), 485AD0 (EDX=0,
/// "rp4"), 485AF0 (EDX=1, "gst"); 485DF0 (save select); 4863F0 (file-manager
/// screen init, EAX="rp4", which first installs dword_7273A8 = widget v8[32]).
pub const R649_486500_CALLSITES: [u32; 6] = [
    0x0048_5A7E,
    0x0048_5AAE,
    0x0048_5ADB,
    0x0048_5AFE,
    0x0048_5EAB,
    0x0048_64AF,
];
/// Runtime formatted save-file globs would remain in the stack buffer; 0 hits
/// in all seven dumps for "Saves\*.rp4" and "Saves\*.gst".
pub const R649_486500_SAVES_PATTERN_HITS: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
/// The only "replay.rp4" hits in 7/7 dumps are the unrelated static literals
/// inside "%sreplay.rp4" format strings at these two addresses.
pub const R649_486500_STATIC_REPLAY_STRINGS: [u32; 2] = [0x0059_61AA, 0x0059_6263];

#[cfg(test)]
mod tests {
    use super::*;

    fn code_has(code: &[u8], needle: &[u8]) -> bool {
        r598_contains(code, needle)
    }

    // ------------------------------------------------------------ 526230 --
    #[test]
    fn r598_526230_dump_radio_tables_and_guards() {
        assert_eq!(R598_526230_87F338, [0u32; 7]);
        assert_eq!(R598_526230_87F340, [0u32; 7]);
        assert_eq!(R598_526230_87F344, [0u32; 7]);
        assert_eq!(R598_526230_5AEBF4, [1u32; 7]);
        assert_eq!(R598_526230_7C3CF0, [100, 100, 100, 100, 100, 97, 97]);
        assert_eq!(
            R598_526230_NAME_PTRS,
            [0x59EE35, 0x59EE3D, 0x59EE44, 0x59EE4B, 0x59EE53, 0x59EE5B, 0x59EE63, 0x59EE6B]
        );
        assert_eq!(R598_526230_NAMES[0], "English");
        assert_eq!(R598_526230_NAMES[7], "pgnorm");
        assert_eq!(r598_526230_half_progress(100), 50);
        assert_eq!(r598_526230_half_progress(97), 48);
        assert_eq!(R598_526230_FMT_CDES, 0x0059EE0F);
        assert_eq!(R598_526230_FMT_MDES, 0x0059EE22);
    }

    #[test]
    fn r598_526230_branch_selection_and_code_pin() {
        assert_eq!(r598_526230_action(0, 50, 0), R598526230Action::LoadCdes);
        assert_eq!(r598_526230_action(0x31, 52, 0), R598526230Action::LoadMdes);
        assert_eq!(r598_526230_action(0x32, 50, 0), R598526230Action::Return);
        assert_eq!(r598_526230_action(0, 51, 0), R598526230Action::Return);
        assert_eq!(r598_526230_action(0, 51, 1), R598526230Action::Mode51Run);
        assert_eq!(r598_526230_action(0, 49, 0), R598526230Action::Return);
        assert_eq!(r598_526230_suffix_va(false), R598_526230_FMT_CDES);
        assert_eq!(r598_526230_suffix_va(true), R598_526230_FMT_MDES);
        assert_eq!(r598_fnv1a64(&R598_526230_CODE), R598_526230_FNV1A64);
        assert_eq!(R598_526230_CODE.len(), 553);
        // push 0x59EE04 / 0x59EE0F / 0x59EE22 / 0x59EE17 immediates
        assert!(code_has(&R598_526230_CODE, &[0x68, 0x04, 0xEE, 0x59, 0x00]));
        assert!(code_has(&R598_526230_CODE, &[0x68, 0x0F, 0xEE, 0x59, 0x00]));
        assert!(code_has(&R598_526230_CODE, &[0x68, 0x22, 0xEE, 0x59, 0x00]));
        // cmp eax,0x33 / 0x34 and cmp [ebp-0xc],0x31
        assert!(code_has(&R598_526230_CODE, &[0x83, 0xF8, 0x33]));
        assert!(code_has(&R598_526230_CODE, &[0x83, 0xF8, 0x34]));
        assert!(code_has(&R598_526230_CODE, &[0x83, 0x7D, 0xF4, 0x31]));
        assert!(code_has(&R598_526230_CODE, &[0xA3, 0x44, 0xF3, 0x87, 0x00]));
    }

    #[test]
    fn r648_z6_526230_dump_code_oracle_path_and_effects() {
        // Round 648 z6: observed-state oracle of the dump's own 0x00526230.
        // build/recon/round648/z6/oracle_526230.py + docs/data/round648_526230_oracle.json
        assert_eq!(R648_526230_TRACK_NAMES.len(), 23);
        assert_eq!(
            &R648_526230_TRACK_NAMES[..6],
            &["Bmw5", "BZ3R", "Bcam", "B911", "Ccam", "Ccor"]
        );
        assert_eq!(R648_526230_TRACK_NAMES[22], "Knoc");
        assert_eq!(R648_526230_AUDIO_ROOT, "Data\\Showcase\\");

        // Recorded oracle path strings (7/7 dumps for the first two: language
        // 0/2, track 0/3; pairfinal for lang 7 the other two).
        assert_eq!(
            r598_526230_path(R648_526230_AUDIO_ROOT, "English", "Bmw5", false),
            "Data\\Showcase\\Audio\\English\\Bmw5CDes"
        );
        assert_eq!(
            r598_526230_path(R648_526230_AUDIO_ROOT, "French", "B911", true),
            "Data\\Showcase\\Audio\\French\\B911MDes"
        );
        assert_eq!(
            r598_526230_path(R648_526230_AUDIO_ROOT, "pgnorm", "Ccam", false),
            "Data\\Showcase\\Audio\\pgnorm\\CcamCDes"
        );
        assert_eq!(
            r598_526230_path(R648_526230_AUDIO_ROOT, "German", "BZ3R", true),
            "Data\\Showcase\\Audio\\German\\BZ3RMDes"
        );
        assert_eq!(
            r598_526230_path(R648_526230_AUDIO_ROOT, "Spanish", "Elni", false),
            "Data\\Showcase\\Audio\\Spanish\\ElniCDes"
        );

        // CD success (mode 50, a1=0, lang=0): sub_525EB0 gets the path, then
        // sub_41F4C0(EAX=100, EDX=50), dword_87F344=50, sub_525FD0(EAX=0).
        let cd = r598_526230_run(
            0,
            50,
            0,
            R648_526230_AUDIO_ROOT,
            "English",
            "Bmw5",
            0,
            0,
            0,
            100,
            true,
            0xCAFE,
        );
        assert_eq!(
            cd.path.as_deref(),
            Some("Data\\Showcase\\Audio\\English\\Bmw5CDes")
        );
        assert!(!cd.called_526130);
        assert_eq!(cd.volume, Some((100, 50)));
        assert_eq!(cd.dword_87f344, 50);
        assert_eq!(cd.play_arg, Some(0));
        assert_eq!(cd.ret, 0xCAFE);

        // Probe failure: path was still built, but 0x525EB0 returned 0, so no
        // 0x41F4C0/0x525FD0 call, 87F344 stays 0, and the function returns 0.
        let md_fail = r598_526230_run(
            3,
            52,
            0x1111,
            R648_526230_AUDIO_ROOT,
            "French",
            "B911",
            0,
            0,
            0,
            100,
            false,
            0xCAFE,
        );
        assert_eq!(
            md_fail.path.as_deref(),
            Some("Data\\Showcase\\Audio\\French\\B911MDes")
        );
        assert_eq!(md_fail.volume, None);
        assert_eq!(md_fail.dword_87f344, 0);
        assert_eq!(md_fail.play_arg, None);
        assert_eq!(md_fail.ret, 0);

        // Mode 51, 87F340=1: sub_41F4C0(100,50), 87F344=51, sub_525FD0(a1).
        let m51 = r598_526230_run(
            7,
            51,
            0x2222,
            R648_526230_AUDIO_ROOT,
            "English",
            "Bmw5",
            0,
            1,
            0,
            100,
            false,
            0xCAFE,
        );
        assert_eq!(m51.path, None);
        assert_eq!(m51.volume, Some((100, 50)));
        assert_eq!(m51.dword_87f344, 51);
        assert_eq!(m51.play_arg, Some(7));
        assert_eq!(m51.ret, 0xCAFE);
        // Mode 51 gate closed returns a2 unchanged and touches nothing.
        let m51_off = r598_526230_run(
            7,
            51,
            0x2222,
            R648_526230_AUDIO_ROOT,
            "English",
            "Bmw5",
            0,
            0,
            0,
            100,
            false,
            0xCAFE,
        );
        assert_eq!(m51_off.volume, None);
        assert_eq!(m51_off.dword_87f344, 0);
        assert_eq!(m51_off.play_arg, None);
        assert_eq!(m51_off.ret, 51);

        // 87F338 != 0 -> sub_526130 is called at entry (recorder hit 1x/7).
        let hooked = r598_526230_run(
            0,
            50,
            0,
            R648_526230_AUDIO_ROOT,
            "English",
            "Bmw5",
            1,
            0,
            0,
            100,
            false,
            0xCAFE,
        );
        assert!(hooked.called_526130);
        assert_eq!(hooked.ret, 0);

        // 7C3CF0=97 in dialog/pause -> signed /2 = 48 is what sub_41F4C0 sees.
        let dialog = r598_526230_run(
            0,
            50,
            0,
            R648_526230_AUDIO_ROOT,
            "English",
            "Bmw5",
            0,
            0,
            0,
            97,
            true,
            0xCAFE,
        );
        assert_eq!(dialog.volume, Some((100, 48)));

        // No branch: a1=0x32/mode 50, mode 49 and mode 53 all return a2 and
        // leave 87F344 untouched (oracle: 0x32, 0x31, 0x35; no path writes).
        for &(a1, a2, ret) in &[(0x32u32, 50u32, 0x32u32), (0, 49, 0x31), (0, 53, 0x35)] {
            let r = r598_526230_run(
                a1 as i32,
                a2,
                0,
                R648_526230_AUDIO_ROOT,
                "English",
                "Bmw5",
                0,
                0,
                0,
                100,
                true,
                0xCAFE,
            );
            assert_eq!(r.path, None);
            assert_eq!(r.volume, None);
            assert_eq!(r.dword_87f344, 0);
            assert_eq!(r.ret, ret);
        }
    }

    // ------------------------------------------------------------ 486500 --
    #[test]
    fn r598_486500_dump_kinds_and_templates() {
        assert_eq!(R598_486500_7273A8, [0u32; 7]);
        assert_eq!(
            R598_486500_KIND_PTRS,
            [0x596368, 0x59636C, 0x596370, 0x596374]
        );
        assert_eq!(R598_486500_KINDS, ["rp4", "gst", "kot", "trn"]);
        assert_eq!(R598_486500_FMT_REPLAY, "%sreplay.%s");
        assert_eq!(R598_486500_FMT_SAVES, "%sSaves\\*.%s");
        assert_eq!(R598_486500_ITER_LIMIT, 200);
        assert_eq!(r598_486500_kind(0), Some("rp4"));
        assert_eq!(r598_486500_kind(3), Some("trn"));
        assert_eq!(r598_486500_kind(4), None);
        assert!(r598_486500_special_copy("rp4", true));
        assert!(!r598_486500_special_copy("rp4", false));
        assert!(!r598_486500_special_copy("gst", true));
        assert!(!r598_486500_iter_stops(199));
        assert!(r598_486500_iter_stops(200));
        assert!(r598_486500_needs_trim(5, 8));
        assert!(!r598_486500_needs_trim(0, 8));
        assert!(!r598_486500_needs_trim(8, 8));
        assert_eq!(r598_486500_template("trn"), "%sSaves\\*.trn");
    }

    #[test]
    fn r598_486500_code_pin() {
        assert_eq!(r598_fnv1a64(&R598_486500_CODE), R598_486500_FNV1A64);
        assert_eq!(R598_486500_CODE.len(), 422);
        assert_eq!(R598_486500_CMP_200_BYTES, [0x81, 0x7D, 0xF4, 0xC8, 0, 0, 0]);
        assert!(code_has(&R598_486500_CODE, &R598_486500_CMP_200_BYTES));
        // push "%sreplay.%s" (0x59634B) and "%sSaves\\*.%s" (0x59635B)
        assert!(code_has(&R598_486500_CODE, &[0x68, 0x4B, 0x63, 0x59, 0x00]));
        assert!(code_has(&R598_486500_CODE, &[0x68, 0x5B, 0x63, 0x59, 0x00]));
        // call 54AC30 / 54AB80 / 487C50 / 489580
        assert!(code_has(&R598_486500_CODE, &[0xE8, 0x3E, 0x46, 0x0C, 0x00]));
        assert!(code_has(&R598_486500_CODE, &[0xE8, 0x19, 0x45, 0x0C, 0x00]));
        assert!(code_has(&R598_486500_CODE, &[0xE8, 0xD6, 0x15, 0x00, 0x00]));
    }

    #[test]
    fn r648_z6_486500_file_list_widget_exists_but_is_uninitialized() {
        // Round 648 z6 rescan (docs/data/round648_z6_rescan.json).
        assert_eq!(
            R648_486500_DIALOG_GROUP,
            [111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123]
        );
        assert_eq!(R648_486500_DESC_BOX, 116);
        assert_eq!(R648_486500_FILE_LIST, 117);
        assert_eq!(R648_486500_LOADNOW, 118);
        assert_eq!(R648_486500_DELETE_FILE, 119);
        // The four records are named DESCRIPTION_BOX / FILE_LIST / loadnow /
        // DELETE_FILE in dialog memory (0x7170cf/0x7170df/0x7170e9/0x717102).
        // In the other six dumps none of these four names exists in the table.
        assert_eq!(R648_486500_FILE_LIST_CALLBACKS, [0, 0, 0, 0]);
        assert_eq!(R648_486500_DIALOG_PTRS, [0; 7]);
        assert_eq!(R598_486500_7273A8, [0; 7]);
        // sub_4863F0 would write these four addresses into the record / globals.
        let would_be = [0x486060u32, 0x485FD0, 0x485F20, 0x485B80];
        assert_eq!(would_be[0], 0x486060);
        assert_eq!(would_be.iter().filter(|&&x| x != 0).count(), 4);
        assert_eq!(R648_486500_FILE_LIST_CALLBACKS[0], 0);
    }

    // ------------------------------------------------------------- 4E5110 --
    #[test]
    fn r598_4e5110_dump_holders_and_object_words() {
        assert_eq!(R598_4E5110_NULL_HOLDERS, [0x8526B0, 0x8526B8, 0x852758]);
        assert_eq!(R598_4E5110_LIVE_HOLDERS, [0x8AF090, 0x8AF1B0, 0x8AF2D0]);
        assert_eq!(
            R598_4E5110_OBJ_HEAD,
            [
                [0x53BEA0, 0x53BE20, 0x53BFA0],
                [0x53C630, 0x53BE20, 0x53C6A0],
                [0x53CAB0, 0x53BE20, 0x53CC00]
            ]
        );
        assert_eq!(R598_4E5110_V10, [0x78u32; 7]);
        assert_eq!(R598_4E5110_FLAG, [1u32; 7]);
        assert_eq!(R598_4E5110_HEAD_TAIL, [0u32; 7]);
        assert_eq!(R598_4E5110_CB_C, 0);
        let obj = R5984e5110Obj {
            v10: 0x78,
            cb_c: 0,
            cs: 0xB40E00,
            flag: 1,
            head: 0,
            tail: 0,
        };
        assert_eq!(r598_4e5110_plan(None, true), R5984e5110Plan::EarlyReturn0);
        assert_eq!(
            r598_4e5110_plan(Some(obj), false),
            R5984e5110Plan::AcquireFailedReturn0 { unlock: true }
        );
        assert_eq!(
            r598_4e5110_plan(Some(obj), true),
            R5984e5110Plan::Acquired {
                grow_block: false,
                unlock: true,
                sets_flag: true
            }
        );
        assert_eq!(r598_4e5110_alloc_size(0x78), 0x88);
    }

    #[test]
    fn r598_4e5110_code_pin() {
        assert_eq!(r598_fnv1a64(&R598_4E5110_CODE), R598_4E5110_FNV1A64);
        assert_eq!(R598_4E5110_CODE.len(), 387);
        // cmp [eax+0x20],0 ; cmp [ebp-0x14],0 ; cmp [ebp-0x20],0
        assert!(code_has(&R598_4E5110_CODE, &[0x83, 0x78, 0x20, 0x00]));
        assert!(code_has(&R598_4E5110_CODE, &[0x83, 0x7D, 0xEC, 0x00]));
        // EnterCriticalSection [0x58F4F0] / LeaveCriticalSection [0x58F5D0]
        assert!(code_has(
            &R598_4E5110_CODE,
            &[0xFF, 0x15, 0xF0, 0xF4, 0x58, 0x00]
        ));
        assert!(code_has(
            &R598_4E5110_CODE,
            &[0xFF, 0x15, 0xD0, 0xF5, 0x58, 0x00]
        ));
        // call [edx+0xc]
        assert!(code_has(&R598_4E5110_CODE, &[0xFF, 0x52, 0x0C]));
        // mov dword [eax+0x24],1
        assert!(code_has(
            &R598_4E5110_CODE,
            &[0xC7, 0x40, 0x24, 0x01, 0, 0, 0]
        ));
        // add edx,0x10 (v11+16 allocation)
        assert!(code_has(&R598_4E5110_CODE, &[0x83, 0xC2, 0x10]));
        assert_eq!(r598_4e5110_grow(0x78, 200, 100), false);
        assert!(r598_4e5110_grow(0, 200, 100));
        assert!(!r598_4e5110_grow(0, 100, 100));
    }

    // ------------------------------------------------------------- 4509D0 --
    #[test]
    fn r598_4509d0_dump_empty_class1_state() {
        assert_eq!(R598_4509D0_7C4B80, [1u32; 7]);
        assert_eq!(R598_4509D0_67BE74_0, [1u32; 7]);
        assert_eq!(R598_4509D0_7C4BF4, [0u32; 7]);
        assert_eq!(R598_4509D0_7C4CDC, [0u32; 7]);
        assert_eq!(R598_4509D0_CLASS1_COUNT, [0u32; 7]);
        assert_eq!(
            R598_4509D0_CLASS1_FILE_PTR,
            [0x1C49E8, 0x1E4790, 0x1E4790, 0x1F4778, 0x1E4778, 0x1F46A8, 0x1E46B8]
        );
        assert_eq!(R598_4509D0_TAG_BASE, 2582);
        assert_eq!(R598_4509D0_ROW_ACTIVE, 1);
        assert_eq!(R598_4509D0_ROW_COLOR, 0xFF1A_7C6B);
        assert_eq!(R598_4509D0_ROW_COLOR_I32, -15_041_429);
        assert_eq!(R598_4509D0_CLASS1_ROW_BYTES, 0xA8);
        // observed count is 0 -> all observed arrays remain zero
        let rows = r598_4509d0_build(0, 0);
        assert!(rows.tags.is_empty());
        assert!(rows.colors.is_empty());
        assert!(!r598_4509d0_runs_mode4_tail(0));
        assert!(r598_4509d0_runs_mode4_tail(4));
        // synthetic use of the same arithmetic (tags start at 2582)
        let synth = r598_4509d0_build(3, 0x1111);
        assert_eq!(synth.tags, vec![2582, 2583, 2584]);
        assert_eq!(synth.active, vec![1, 1, 1]);
        assert_eq!(synth.colors, vec![0xFF1A_7C6B; 3]);
        assert_eq!(synth.words, vec![0x1111; 3]);
    }

    #[test]
    fn r598_4509d0_code_pin() {
        assert_eq!(r598_fnv1a64(&R598_4509D0_CODE), R598_4509D0_FNV1A64);
        assert_eq!(R598_4509D0_CODE.len(), 377);
        // mov dword [eax*4+0x67945c], 0xff1a7c6b
        assert!(code_has(
            &R598_4509D0_CODE,
            &[0xC7, 0x04, 0x85, 0x5C, 0x94, 0x67, 0x00, 0x6B, 0x7C, 0x1A, 0xFF]
        ));
        // add eax,0xa16 (tag base) ; word store sentinel
        assert!(code_has(&R598_4509D0_CODE, &[0x05, 0x16, 0x0A, 0x00, 0x00]));
        // cmp dword [0x7c4bf4],4
        assert!(code_has(
            &R598_4509D0_CODE,
            &[0x83, 0x3D, 0xF4, 0x4B, 0x7C, 0x00, 0x04]
        ));
        // qsort helper call 0x5476A8
        assert!(code_has(&R598_4509D0_CODE, &[0xE8, 0x1F, 0x6C, 0x0F, 0x00]));
        // call 0x450fc0 at entry
        assert!(code_has(&R598_4509D0_CODE, &[0xE8, 0xC8, 0x05, 0x00, 0x00]));
    }

    /// Round 639: the empty count is not just the FILE counter.  The entry
    /// instruction sequence loads `ecx=&count, edx=&dword_7C4B80, eax=1,
    /// ebx=0`, and `sub_450EC0` filters with `*a5 == *a2`: template first
    /// dword 0 vs dword_7C4B80=1.  No record can match, so count stays 0,
    /// the second loop is skipped, the sentinel is 0 and the function returns
    /// 0 (7C4BF4=0 so the mode-4 tail is also skipped).
    #[test]
    fn r598_4509d0_dumped_filter_matches_no_records_so_count_is_zero() {
        assert_eq!(R598_4509D0_TEMPLATE_PTR, [0x0067_96A0; 7]);
        assert_eq!(R598_4509D0_TEMPLATE_FIRST, [0; 7]);
        assert_eq!(R598_4509D0_SENTINEL_679390, [0; 7]);
        assert_eq!(
            &R598_4509D0_CODE[0x14..0x1C],
            &[0x8D, 0x4D, 0x7A, 0xBA, 0x80, 0x4B, 0x7C, 0x00]
        );
        assert_eq!(&R598_4509D0_CODE[0x1C..0x21], &[0xB8, 1, 0, 0, 0]);
        assert_eq!(&R598_4509D0_CODE[0x21..0x23], &[0x31, 0xDB]);
        for d in 0..7 {
            assert_eq!(R598_4509D0_7C4B80[d], 1);
            assert_ne!(R598_4509D0_TEMPLATE_FIRST[d], R598_4509D0_7C4B80[d]);
            assert_eq!(R598_4509D0_CLASS1_COUNT[d], 0);
            assert_eq!(R598_4509D0_SENTINEL_679390[d], 0);
            assert!(!r598_4509d0_runs_mode4_tail(R598_4509D0_7C4BF4[d]));
            let rows = r598_4509d0_build(R598_4509D0_CLASS1_COUNT[d], 0);
            assert!(rows.tags.is_empty() && rows.active.is_empty() && rows.colors.is_empty());
        }
    }

    // ------------------------------------------------------------- 5113E0 --
    #[test]
    fn r598_5113e0_dump_fpu_and_mode_outputs() {
        assert_eq!(R598_5113E0_8287DC, [0u32; 7]);
        assert_eq!(R598_5113E0_821564, [0x037Fu32; 7]);
        assert_eq!(R598_5113E0_821560, [0x007Fu32; 7]);
        assert_eq!(R598_5113E0_7C4BEC, [0u32; 7]);
        assert_eq!(R598_5113E0_828FDC, [0, 0, 0, 0, 0, 0, 1]);
        assert_eq!(R598_5113E0_853A90, [0u32; 7]);
        assert_eq!(R598_5113E0_853B70, [0u32; 7]);
        assert_eq!(R598_5113E0_828FE8, [0, 0, 1, 0, 0, 0, 0]);
        assert_eq!(R598_5113E0_828FEC, [0u32; 7]);
        assert_eq!(
            R598_5113E0_5B0834,
            [0x3E4CCCCD, 0x3E4CCCCD, 0, 0x3E4CCCCD, 0x3E4CCCCD, 0, 0]
        );
        assert_eq!(
            R598_5113E0_5B0830,
            [0x3F4CCCCD, 0x3F4CCCCD, 0x3E4CCCCD, 0x3F4CCCCD, 0x3F4CCCCD, 0x3F800000, 0x3F800000]
        );
        assert_eq!(r598_5113e0_float_cw(0x037F), 0x007F);
        assert_eq!(r598_5113e0_float_cw(0x037F), R598_5113E0_FLOAT_CW);
        assert_eq!(0.2f32.to_bits(), R598_5113E0_F_0_2);
        assert_eq!(0.8f32.to_bits(), R598_5113E0_F_0_8);
        assert!(r598_5113e0_uses_fpu_block(0));
        assert!(!r598_5113e0_special_branch(0));
        assert!(r598_5113e0_uses_fpu_block(R598_5113E0_8287DC[0]));
    }

    #[test]
    fn r598_5113e0_gesture_classification_matches_seven_dumps() {
        let want = [
            R5985113Gesture::IdleDim,
            R5985113Gesture::IdleDim,
            R5985113Gesture::ResetOne,
            R5985113Gesture::IdleDim,
            R5985113Gesture::IdleDim,
            R5985113Gesture::IdleFull,
            R5985113Gesture::IdleFull,
        ];
        for i in 0..7 {
            assert_eq!(
                r598_5113e0_gesture(
                    R598_5113E0_828FE8[i],
                    R598_5113E0_828FEC[i],
                    R598_5113E0_5B0834[i],
                    R598_5113E0_5B0830[i]
                ),
                Some(want[i])
            );
        }
    }

    #[test]
    fn r598_5113e0_code_pin_and_runtime_patch_notes() {
        assert_eq!(r598_fnv1a64(&R598_5113E0_CODE), R598_5113E0_FNV1A64);
        assert_eq!(R598_5113E0_CODE.len(), 324);
        assert_eq!(
            R598_5113E0_REL16_AT_5114E1,
            [0x0256, 0x068A, 0x0B6B, 0x0745, 0x0B6A, 0x06BA, 0x0692]
        );
        assert_eq!(
            u16::from_le_bytes([R598_5113E0_CODE[0x101], R598_5113E0_CODE[0x102]]),
            R598_5113E0_REL16_AT_5114E1[0]
        );
        assert_eq!(
            R598_5113E0_PAUSE_ENTRY,
            [0xE9, 0x1F, 0x2A, 0xD2, 0x0B, 0x90]
        );
        // cmp dword [0x8287dc],0 ; fldcw [0x821564] ; fnstcw [0x821560]
        assert!(code_has(
            &R598_5113E0_CODE,
            &[0x83, 0x3D, 0xDC, 0x87, 0x82, 0x00, 0x00]
        ));
        assert!(code_has(
            &R598_5113E0_CODE,
            &[0xD9, 0x2D, 0x64, 0x15, 0x82, 0x00]
        ));
        assert!(code_has(
            &R598_5113E0_CODE,
            &[0xD9, 0x3D, 0x60, 0x15, 0x82, 0x00]
        ));
        // and eax,0xfffff0ff
        assert!(code_has(&R598_5113E0_CODE, &[0x25, 0xFF, 0xF0, 0xFF, 0xFF]));
        // cmp dword [0x7c4bec],1
        assert!(code_has(
            &R598_5113E0_CODE,
            &[0x8B, 0x0D, 0xEC, 0x4B, 0x7C, 0x00]
        ));
        assert!(code_has(&R598_5113E0_CODE, &[0x83, 0xF9, 0x01]));
    }

    // ------------------------------------------------------------- 448540 --
    #[test]
    fn r598_448540_dump_constants_and_stale_record() {
        assert_eq!(R598_448540_593115_BITS, [0x41200000u32; 7]);
        assert_eq!(R598_448540_593119_BITS, [0x47800000u32; 7]);
        assert_eq!(R598_448540_A6_MAX, 10.0f32);
        assert_eq!(R598_448540_SCALE, 65_536.0f32);
        assert_eq!(10.0f32.to_bits(), R598_448540_593115_BITS[0]);
        assert_eq!(65_536.0f32.to_bits(), R598_448540_593119_BITS[0]);
        assert_eq!(
            R598_448540_RACER_TABLE,
            [0x661D98, 0x66286C, 0x663340, 0x663E14, 0x6648E8, 0x6653BC, 0x665E90, 0x666964]
        );
        assert_eq!(R598_448540_Q_COUNTS, [[0u32; 8]; 7]);
        // The stale slot in dumps pairfinal/inputlive/inputlive2 equals the
        // explicit clear call made by 44B0F0 at 0x44B3BE.
        let mut q = R598448540Queue::default();
        assert!(r598_448540_push(&mut q, 5, 6, 10, 0, 0.0, 0));
        assert_eq!(q.records[0], R598_448540_STALE_RECORD);
        assert_eq!(r598_448540_decode(q.records[0]), (5, 6, 10, 0, 0, 0));
        assert_eq!(q.count, 1);
    }

    #[test]
    fn r598_448540_clamp_quantize_and_capacity() {
        assert_eq!(r598_448540_clamp(10.0), 10.0);
        assert_eq!(r598_448540_clamp(15.0), 10.0);
        assert_eq!(r598_448540_clamp(-1.0), 0.0);
        assert_eq!(r598_448540_clamp(f32::NAN).to_bits(), 0.0f32.to_bits());
        assert_eq!(r598_448540_quantize(10.0), 655_360);
        assert_eq!(r598_448540_quantize(0.0), 0);
        assert_eq!(r598_448540_quantize(0.5), 32_768);
        let mut q = R598448540Queue::default();
        for i in 0..8 {
            assert!(r598_448540_push(&mut q, i, 1, 2, 3, 0.0, 4));
        }
        assert_eq!(q.count, 8);
        assert!(!r598_448540_push(&mut q, 99, 1, 2, 3, 0.0, 4));
        assert_eq!(q.count, 8);
        assert_eq!(q.records[7], [7, 2, 1, 3, 0, 4]);
    }

    #[test]
    fn r598_448540_code_pin() {
        assert_eq!(r598_fnv1a64(&R598_448540_CODE), R598_448540_FNV1A64);
        assert_eq!(R598_448540_CODE.len(), 310);
        // cmp dword [eax+0x83c],8 ; jge ret
        assert!(code_has(
            &R598_448540_CODE,
            &[0x83, 0xB8, 0x3C, 0x08, 0x00, 0x00, 0x08]
        ));
        // fld dword [0x593115] ; fld dword [0x593119]
        assert!(code_has(
            &R598_448540_CODE,
            &[0xD9, 0x05, 0x15, 0x31, 0x59, 0x00]
        ));
        assert!(code_has(
            &R598_448540_CODE,
            &[0xD8, 0x0D, 0x19, 0x31, 0x59, 0x00]
        ));
        // fistp dword [esp]
        assert!(code_has(&R598_448540_CODE, &[0xDB, 0x1C, 0x24]));
        // inc dword [eax+0x83c]
        assert!(code_has(
            &R598_448540_CODE,
            &[0xFF, 0x80, 0x3C, 0x08, 0x00, 0x00]
        ));
        // ffree st(1) / ffree st(2)
        assert!(code_has(&R598_448540_CODE, &[0xDD, 0xC1, 0xDD, 0xC2]));
    }

    // ------------------------------------------------------------- 49E6D0 --
    #[test]
    fn r598_49e6d0_dump_switch_and_style_table() {
        assert_eq!(R598_49E6D0_5C3998, [0u32; 7]);
        assert_eq!(R598_49E6D0_8287C0, [8u32; 7]);
        assert_eq!(R598_49E6D0_729284, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(R598_49E6D0_72B5BC, [0, 0, 0, 0, 0, 1, 0]);
        assert_eq!(R598_49E6D0_TABLE_LOOKUP, [0, 0, 0, 0, 0, 0x686BBB0, 0]);
        assert_eq!(
            R598_49E6D0_STYLE_OBJ_WORDS,
            [0, 0, 0, 4, 0x2A, 0, 0x2A, 0x2A, 0x2D, 0x40, 0x64]
        );
        for i in 0..7 {
            assert_eq!(
                r598_49e6d0_route(R598_49E6D0_729284[i], R598_49E6D0_TABLE_LOOKUP[i]),
                match R598_49E6D0_729284[i] {
                    0 => R59849e6d0Route::Text {
                        style_ptr: R598_49E6D0_TABLE_LOOKUP[i]
                    },
                    _ => R59849e6d0Route::ThreeD,
                }
            );
        }
        assert_eq!(r598_49e6d0_route(1, 0), R59849e6d0Route::ThreeD);
        assert_eq!(
            r598_49e6d0_route(0, 0x686BBB0),
            R59849e6d0Route::Text {
                style_ptr: 0x686BBB0
            }
        );
        assert_eq!(r598_49e6d0_table_index(0), Some(0));
        assert_eq!(r598_49e6d0_table_index(1), Some(1));
        assert_eq!(r598_49e6d0_table_index(4), None);
        assert_eq!(R598_49E6D0_TABLE_ROW2_FIRST, 0x5B4A4C4B);
        assert_eq!(R598_49E6D0_TABLE_ROW3_FIRST, 0x59584C4D);
        assert!(!r598_49e6d0_has_perf_gate(8));
        assert_eq!(r598_49e6d0_saved_mode(0), 0);
        assert_eq!(R598_49E6D0_TEMP_5C3998, 16);
    }

    #[test]
    fn r598_49e6d0_code_pin_and_runtime_entry() {
        assert_eq!(r598_fnv1a64(&R598_49E6D0_CODE), R598_49E6D0_FNV1A64);
        assert_eq!(R598_49E6D0_CODE.len(), 304);
        assert_eq!(
            R598_49E6D0_DIALOG_ENTRY,
            [0xE9, 0x2F, 0x2D, 0xD1, 0x1C, 0x90]
        );
        assert_eq!(R598_49E6D0_CODE[0], 0x51);
        // cmp dword [0x729284],0 ; test byte [0x8287c0],1
        assert!(code_has(
            &R598_49E6D0_CODE,
            &[0x83, 0x3D, 0x84, 0x92, 0x72, 0x00, 0x00]
        ));
        assert!(code_has(
            &R598_49E6D0_CODE,
            &[0xF6, 0x05, 0xC0, 0x87, 0x82, 0x00, 0x01]
        ));
        // mov ecx,0x10 ; mov [0x5c3998],ecx
        assert!(code_has(&R598_49E6D0_CODE, &[0xB9, 0x10, 0x00, 0x00, 0x00]));
        assert!(code_has(
            &R598_49E6D0_CODE,
            &[0x89, 0x0D, 0x98, 0x39, 0x5C, 0x00]
        ));
        // shl eax,4 ; mov eax,[eax+0x5b8490]
        assert!(code_has(&R598_49E6D0_CODE, &[0xC1, 0xE0, 0x04]));
        assert!(code_has(
            &R598_49E6D0_CODE,
            &[0x8B, 0x80, 0x90, 0x84, 0x5B, 0x00]
        ));
    }

    // ------------------------------------------------------------- 48FA30 --
    #[test]
    fn r598_48fa30_dump_guards_jump_table_and_strings() {
        assert_eq!(R598_48FA30_7C4BEC, [0u32; 7]);
        assert_eq!(R598_48FA30_7C4BF4, [0u32; 7]);
        assert_eq!(R598_48FA30_82650C, [1u16; 7]);
        assert_eq!(R598_48FA30_FIELDS, [[0u32; 5]; 7]);
        assert_eq!(
            R598_48FA30_JUMP_TABLE,
            [0x48FA74, 0x48FAD8, 0x48FAD8, 0x48FAAD]
        );
        assert_eq!(R598_48FA30_STRING_IDS, [0x3BE, 0x3BF]);
        assert_eq!(R598_48FA30_STRINGS, ["Assists On", "Assists Off"]);
        assert_eq!(R598_48FA30_ASSIST_STRING_OFFSETS, [0x660A, 0x6615]);
        assert_eq!(
            R598_48FA30_89A34C,
            [0x5BA1A20, 0x3211A20, 0x32C1A20, 0x3231A20, 0x3211A20, 0x3211A20, 0x3191A20]
        );
        assert_eq!(R598_48FA30_CASE0, 0x48FA74);
        assert_eq!(R598_48FA30_CASE12, 0x48FAD8);
        assert_eq!(R598_48FA30_CASE3, 0x48FAAD);
        // all 7 observed states -> v6 false -> "Assists Off" (0x3BF)
        for i in 0..7 {
            let f = R598_48FA30_FIELDS[i];
            let v6 = r598_48fa30_v6(
                R598_48FA30_7C4BEC[i],
                R598_48FA30_82650C[i],
                R598_48FA30_7C4BF4[i],
                f[0],
                f[1],
                f[2],
                f[3],
                f[4],
            );
            assert!(!v6);
            assert_eq!(r598_48fa30_string_id(v6), 0x3BF);
        }
        assert_eq!(R598_48FA30_STRINGS[1], "Assists Off");
        assert_eq!(r598_48fa30_flags(0x40, false), 0x40);
        assert_eq!(r598_48fa30_flags(0x40, true), 0x41);
    }

    #[test]
    fn r598_48fa30_switch_cases_and_code_pin() {
        // case 1/2 force true; case 3 checks cc4/cc0; case 0 checks the four
        assert!(r598_48fa30_v6(0, 1, 1, 0, 0, 0, 0, 0));
        assert!(r598_48fa30_v6(0, 1, 2, 0, 0, 0, 0, 0));
        assert!(!r598_48fa30_v6(0, 1, 3, 0, 0, 0, 0, 0));
        assert!(r598_48fa30_v6(0, 1, 3, 0, 0, 0, 1, 0));
        assert!(r598_48fa30_v6(0, 1, 0, 1, 0, 0, 0, 0));
        assert!(r598_48fa30_v6(0, 1, 0, 0, 0, 0, 1, 0));
        assert!(!r598_48fa30_v6(2, 1, 0, 0, 0, 0, 0, 0));
        assert!(r598_48fa30_v6(2, 0, 4, 0, 0, 0, 0, 0));
        assert!(!r598_48fa30_v6(2, 1, 4, 0, 0, 0, 0, 0));
        assert!(!r598_48fa30_v6(2, 0, 0, 0, 0, 0, 0, 0));
        assert_eq!(r598_fnv1a64(&R598_48FA30_CODE), R598_48FA30_FNV1A64);
        assert_eq!(R598_48FA30_CODE.len(), 253);
        // jmp dword [eax*4+0x48fa1c] ; mov eax,0x3be ; mov eax,0x3bf
        assert!(code_has(
            &R598_48FA30_CODE,
            &[0xFF, 0x24, 0x85, 0x1C, 0xFA, 0x48, 0x00]
        ));
        assert!(code_has(&R598_48FA30_CODE, &[0xB8, 0xBE, 0x03, 0x00, 0x00]));
        assert!(code_has(&R598_48FA30_CODE, &[0xB8, 0xBF, 0x03, 0x00, 0x00]));
        // or byte [eax+8],1 ; and byte [eax+8],0xfe
        assert!(code_has(&R598_48FA30_CODE, &[0x80, 0x48, 0x08, 0x01]));
        assert!(code_has(&R598_48FA30_CODE, &[0x80, 0x60, 0x08, 0xFE]));
        // cmp dword [0x7c4bec],1 ; cmp word [0x82650c],0
        assert!(code_has(
            &R598_48FA30_CODE,
            &[0x83, 0x3D, 0xEC, 0x4B, 0x7C, 0x00, 0x01]
        ));
        assert!(code_has(
            &R598_48FA30_CODE,
            &[0x66, 0x83, 0x3D, 0x0C, 0x65, 0x82, 0x00, 0x00]
        ));
    }

    // ---------------------------------------------------- normalized code --
    fn normalized_5113e0_hash() -> u64 {
        let mut code = R598_5113E0_CODE;
        for b in &mut code[..6] {
            *b = 0;
        }
        code[0x101] = 0;
        code[0x102] = 0;
        r598_fnv1a64(&code)
    }

    fn normalized_49e6d0_hash() -> u64 {
        let mut code = R598_49E6D0_CODE;
        for b in &mut code[..6] {
            *b = 0;
        }
        r598_fnv1a64(&code)
    }

    #[test]
    fn r598_code_bodies_normalized_hashes() {
        assert_eq!(normalized_5113e0_hash(), R598_5113E0_NORMALIZED_FNV1A64);
        assert_eq!(normalized_49e6d0_hash(), R598_49E6D0_NORMALIZED_FNV1A64);
        for i in 0..7 {
            assert_eq!(R598_DUMPS[i].len() > 0, true);
        }
    }

    /// Round 640: the full dialog widget table (576 entries) holds three
    /// ASSISTS label/button pairs (51/50, 80/79, 471/470); running the dump
    /// code on each pair returns the button widget in EAX and writes
    /// label+0x58 = 0x3218035 ("Assists Off"), with byte+8 staying 0x48/0x40.
    #[test]
    fn r640_r7_48fa30_assists_widget_pairs_from_dialog() {
        const LABELS: [u32; 3] = [0x0069_12FC, 0x0069_32B4, 0x006A_DE5C];
        const BUTTONS: [u32; 3] = [0x0069_11E4, 0x0069_319C, 0x006A_DD44];
        const OLD58: [u32; 3] = [0x0321_8035, 0x0059_5721, 0x0059_5721];
        for i in 0..3 {
            assert_eq!(LABELS[i] - BUTTONS[i], 0x118);
            assert_ne!(OLD58[i], 0);
            assert_eq!(r598_48fa30_flags(0x48, false) & 1, 0);
            assert_eq!(r598_48fa30_flags(0x40, false) & 1, 0);
            assert_eq!(r598_48fa30_string_id(false), 0x3BF);
        }
        assert_eq!(r598_48fa30_string_id(true), 0x3BE);
        // "Assists Off" pointer in dialog = 89A34C + offset[0x3BF]
        assert_eq!(
            0x0321_1A20u32.wrapping_add(R598_48FA30_ASSIST_STRING_OFFSETS[1]),
            0x0321_8035
        );
    }

    #[test]
    fn r649_a7_486500_seven_dump_oracle_and_live_scan() {
        assert_eq!(R649_486500_ORACLE.len(), 13);
        assert_eq!(R649_486500_ORACLE_SCENARIOS, 13);
        assert_eq!(R649_486500_ORACLE_DIFFS, 0);
        assert_eq!(R649_486500_CALL_NAMES.len(), 14);
        let case = |name: &str| {
            R649_486500_ORACLE
                .iter()
                .find(|s| s.scenario == name)
                .unwrap_or_else(|| panic!("missing oracle scenario {name}"))
        };
        let idx = |stub: &str| {
            R649_486500_CALL_NAMES
                .iter()
                .position(|n| *n == stub)
                .unwrap()
        };
        let n = |name: &str, stub: &str| case(name).calls[idx(stub)];

        // Final stack-buffer contents of the two formatted templates.  The
        // format strings and the directory / extension / wide strings are
        // the dump's own bytes; only the list this and callee returns are
        // injected scratch state (the list object is 0 in all 7 dumps).
        assert_eq!(case("rp4_nospecial_empty").v13, "X:/nfs4/Saves\\*.rp4");
        assert_eq!(case("gst_special_empty").v13, "X:/nfs4/Saves\\*.gst");
        assert_eq!(case("trn_nospecial_items3").v13, "X:/nfs4/Saves\\*.trn");
        assert_eq!(case("rp4_special_empty").v12_utf16, "X");
        assert_eq!(case("rp4_special_items3").v12_utf16, "X");
        assert_eq!(case("gst_special_empty").v12_utf16, "");

        // The 16-bit copy loop stops at the first code unit whose HIGH byte is
        // zero: an ASCII UTF-16 path is truncated to its first char ("X"),
        // while a full-width CJK UTF-16 path is copied completely.
        assert_eq!(
            case("rp4_special_wide_cjk").v12_utf16,
            "\u{5b58}\u{6863}\u{8def}\u{5f84}"
        );
        assert_eq!(n("rp4_special_wide_cjk", "530080"), 1);
        assert_eq!(n("rp4_special_wide_cjk", "489410"), 1);
        assert_eq!(n("rp4_special_wide_cjk", "489200"), 1);

        // The wide replay-path branch only opens for ext "rp4" with
        // sub_547DE0() != 0: 530080(0x376) + one 489410/489200 pair.
        assert_eq!(n("rp4_special_empty", "530080"), 1);
        assert_eq!(n("rp4_special_empty", "489410"), 1);
        assert_eq!(n("rp4_special_empty", "489200"), 1);
        assert_eq!(n("rp4_special_empty", "547DE0"), 1);
        assert_eq!(n("gst_special_empty", "530080"), 0);
        assert_eq!(n("gst_special_empty", "547DE0"), 0);
        assert_eq!(n("gst_special_empty", "489410"), 0);
        assert_eq!(n("rp4_nospecial_empty", "547DE0"), 1);
        assert_eq!(n("rp4_nospecial_empty", "530080"), 0);

        // Enumeration: one 486A50 / 489410 / 489200 triple per returned item,
        // plus one 54AB80 to fetch the next handle.
        for s in ["trn_nospecial_items3", "rp4_special_items3"] {
            assert_eq!(n(s, "486A50"), 3);
            assert_eq!(n(s, "489410"), 3 + u16::from(s == "rp4_special_items3"));
            assert_eq!(n(s, "489200"), 3 + u16::from(s == "rp4_special_items3"));
            assert_eq!(n(s, "54AB80"), 3);
        }
        // 200-item cap: 200 items processed, only 199 next-iterator calls.
        assert_eq!(n("rp4_cap200", "486A50"), 200);
        assert_eq!(n("rp4_cap200", "489410"), 200);
        assert_eq!(n("rp4_cap200", "489200"), 200);
        assert_eq!(n("rp4_cap200", "54AB80"), 199);
        assert_eq!(n("rp4_count199", "486A50"), 199);
        assert_eq!(n("rp4_count199", "54AB80"), 199);

        // Final trim: 487C50 is called twice only when non-zero; 489580 gets
        // EDX = initial-1 = 4 only when 0 < cur < initial.
        assert_eq!(case("rp4_items2_trim").trim_edx, 4);
        assert_eq!(n("rp4_items2_trim", "489580"), 1);
        assert_eq!(n("rp4_items2_trim", "487C50"), 2);
        assert_eq!(case("rp4_items2_cureq").trim_edx, 0xffff_ffff);
        assert_eq!(n("rp4_items2_cureq", "489580"), 0);
        assert_eq!(case("rp4_items2_cureq").eax, 5);
        assert_eq!(n("rp4_items2_cureq", "487C50"), 2);
        assert_eq!(case("rp4_items2_curgt").eax, 8);
        assert_eq!(case("rp4_items2_curgt").trim_edx, 0xffff_ffff);
        assert_eq!(n("rp4_items2_curgt", "489580"), 0);
        assert_eq!(case("rp4_one_item_trim").trim_edx, 4);
        assert_eq!(n("rp4_one_item_trim", "489580"), 1);
        assert_eq!(case("rp4_nospecial_empty").eax, 0);
        assert_eq!(n("rp4_nospecial_empty", "487C50"), 1);

        // Live scan: the caller-local runtime pattern never exists (only the
        // unrelated static "%sreplay.rp4" literals at 0x5961AA / 0x596263).
        assert_eq!(R649_486500_SAVES_PATTERN_HITS, [0u32; 7]);
        assert_eq!(
            R649_486500_STATIC_REPLAY_STRINGS,
            [0x0059_61AA, 0x0059_6263]
        );
        assert_eq!(R598_486500_7273A8, [0u32; 7]);
        assert_eq!(
            R649_486500_CALLSITES,
            [0x485a7e, 0x485aae, 0x485adb, 0x485afe, 0x485eab, 0x4864af]
        );
    }
}
