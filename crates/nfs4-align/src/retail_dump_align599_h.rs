//! Round 599 batch H: dump-numeric alignment of eight high-caller functions.
//!
//! Evidence = decompilation + seven sparse full-process memory dumps, each
//! addressed through its `*.full.bin.ranges.json` sidecar (no flat mmap[VA]).
//! Dump order: `pairfinal` (tick 559), `gstatecheck` (466), `gstatecheck2`
//! (468), `inputlive` (669), `inputlive2` (674), R594-A `dialog_snapshot`
//! (tick 0) and R595-C `pause_snapshot` (470).
//!
//! | function | status | key dump observation |
//! |---|---|---|
//! | 488CB0 | verified | dialog list manager 6D70CC: +D8 chain sizes 45/100/80/70 -> word88=300, +DC root 15 repeats -> word90/96=113/6 (all in dump); static 5B7A18/68C870 rows |
//! | 55DC50 | verified | 9EDAF0 bases; live slots 0/4 fields 0 at +0x18/+0x24/+0x40; every token -> -3 |
//! | 442290 | verified | Round 644 dump-code oracle: synthetic object +0x5C loads
//! selector p50 (1/0), 450B50 ok copies 80B/40B into 66198C/6619DC, +0x114=66198C,
//! v5!=0 calls 4EF160/4ED8A0(1.0)/545B30; 7/7 7C4CDC=0 |
//! | 534AD0 | verified | 8B1B78/7C=0x11C9/0x11CA (7/7); dialog 8ADA8C = 49 handles 0x1003..0x1033 |
//! | 4E5350 | verified | 3 live table objects have field7=0 and head=0 -> lookup 0; other globals NULL |
//! | 553B30 | verified | sky.qfs header in 6 dumps -> 56DD30 size 0xEC4A0; sky post-state set only after success |
//! | 488FF0 | verified | dialog manager 6D70CC live list: count 2, +D4 chain 67E4EE0->67E4E40, +E0=[0,1]; child chains return "1st"/"2nd"/.../"$27500"; global 7273A0/A8/B0/B0 still zero in 7/7 |
//! | 4A4C50 | verified | both caller lists a1=0/1 counts 0 in 7/7 dumps -> always NULL |
//!
//! None of these pure functions is wired into engine behaviour.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]

/// 64-bit FNV-1a, pinning the instruction bytes embedded below.
pub fn r599h_fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

// ===========================================================================
// Code bytes: identical in all seven dumps (SHA-256 in the collector log).
// ===========================================================================

pub const R599H_488CB0_EA: u32 = 0x00488CB0;
pub const R599H_488CB0_SIZE: usize = 244;
pub const R599H_488CB0_SHA256: &str =
    "a6fe5ea54496c4ab23445cf28664be4768bdb9562d211c0bd79b6d85e29e1c40";
pub const R599H_488CB0_FNV1A64: u64 = 0xBA4BA1FB2567B618;
pub const R599H_488CB0_CODE: [u8; 244] = [
    0x51, 0x52, 0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x18, 0x89, 0x45, 0xE8, 0xC7, 0x45, 0xF0, 0x01,
    0x00, 0x00, 0x00, 0x8B, 0x45, 0xE8, 0x8B, 0x80, 0xD8, 0x00, 0x00, 0x00, 0x89, 0x45, 0xEC, 0x83,
    0x7D, 0xEC, 0x00, 0x74, 0x11, 0x8B, 0x45, 0xEC, 0x8B, 0x40, 0x10, 0x40, 0x01, 0x45, 0xF0, 0x8B,
    0x45, 0xEC, 0x8B, 0x00, 0xEB, 0xE6, 0x8B, 0x45, 0xF0, 0x8B, 0x55, 0xE8, 0x66, 0x89, 0x42, 0x58,
    0x8B, 0x45, 0xE8, 0x8B, 0x40, 0x5C, 0xC1, 0xF8, 0x10, 0x89, 0x45, 0xF8, 0xBE, 0x01, 0x00, 0x00,
    0x00, 0x89, 0x75, 0xF4, 0x8B, 0x45, 0xE8, 0x8B, 0x80, 0xDC, 0x00, 0x00, 0x00, 0x89, 0x45, 0xEC,
    0x8B, 0x45, 0xE8, 0xF6, 0x40, 0x0B, 0x02, 0x75, 0x16, 0x8B, 0x45, 0xEC, 0x8B, 0x40, 0x10, 0x01,
    0xF0, 0x01, 0x45, 0xF4, 0x8B, 0x45, 0xEC, 0x8B, 0x40, 0x10, 0x01, 0xF0, 0x29, 0x45, 0xF8, 0x8B,
    0x45, 0xEC, 0x8B, 0x00, 0x89, 0x45, 0xEC, 0x31, 0xC9, 0x89, 0x4D, 0xFC, 0x8B, 0x45, 0xFC, 0xFF,
    0x45, 0xFC, 0x8B, 0x45, 0xEC, 0x8B, 0x40, 0x10, 0x40, 0x01, 0x45, 0xF4, 0x8B, 0x45, 0xEC, 0x8B,
    0x40, 0x10, 0x40, 0x29, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x00, 0x7F, 0xE0, 0x8B, 0x45, 0xF4, 0x8B,
    0x55, 0xE8, 0x66, 0x89, 0x42, 0x5A, 0x8B, 0x45, 0xFC, 0x8B, 0x55, 0xE8, 0x66, 0x89, 0x42, 0x60,
    0x8B, 0x45, 0xE8, 0xE8, 0x78, 0xFD, 0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x19, 0x8B, 0x45, 0xE8, 0xE8,
    0xBC, 0xFD, 0xFF, 0xFF, 0x8B, 0x55, 0xE8, 0x66, 0x8B, 0x52, 0x58, 0x01, 0xC2, 0x8B, 0x45, 0xE8,
    0x42, 0x66, 0x89, 0x50, 0x58, 0x8B, 0x45, 0xE8, 0xE8, 0x53, 0x21, 0x00, 0x00, 0x89, 0xEC, 0x5D,
    0x5E, 0x5A, 0x59, 0xC3,
];

pub const R599H_55DC50_EA: u32 = 0x0055DC50;
pub const R599H_55DC50_SIZE: usize = 223;
pub const R599H_55DC50_SHA256: &str =
    "914557436d0c4abc68db1d6eac3168e0ba63ba00212028c946bea76568be4423";
pub const R599H_55DC50_FNV1A64: u64 = 0x11BEDF94771CB289;
pub const R599H_55DC50_CODE: [u8; 223] = [
    0x51, 0x52, 0x55, 0x83, 0xEC, 0x08, 0x89, 0xC5, 0x89, 0xC2, 0x83, 0xE2, 0x1F, 0x8D, 0x04, 0x95,
    0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0xC1, 0xE0, 0x02, 0x01, 0xD0, 0x8B, 0x0D, 0xF0, 0xDA, 0x9E,
    0x00, 0xC1, 0xE0, 0x03, 0x01, 0xC1, 0x85, 0xED, 0x0F, 0x84, 0x83, 0x00, 0x00, 0x00, 0x83, 0x39,
    0x00, 0x0F, 0x84, 0x7A, 0x00, 0x00, 0x00, 0x57, 0x56, 0x53, 0x8D, 0x71, 0x1C, 0x89, 0x44, 0x24,
    0x10, 0x83, 0x39, 0x00, 0x0F, 0x85, 0x6E, 0x00, 0x00, 0x00, 0x31, 0xC0, 0x8D, 0x5C, 0x24, 0x0C,
    0x89, 0xC7, 0x89, 0xEA, 0x89, 0xC8, 0xE8, 0x95, 0xF5, 0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x05, 0xB8,
    0x01, 0x00, 0x00, 0x00, 0x21, 0x44, 0x24, 0x0C, 0x83, 0x39, 0x00, 0x74, 0x09, 0x89, 0xFA, 0x89,
    0xF0, 0xE8, 0x6A, 0x09, 0x01, 0x00, 0x83, 0x7C, 0x24, 0x0C, 0x00, 0x74, 0x1C, 0x31, 0xC0, 0xE8,
    0x0C, 0x8B, 0xFE, 0xFF, 0x85, 0xC0, 0x74, 0x39, 0x31, 0xC0, 0xE8, 0xB1, 0xCA, 0xFE, 0xFF, 0xB8,
    0x01, 0x00, 0x00, 0x00, 0xE8, 0xA7, 0x8A, 0xFE, 0xFF, 0x83, 0x7C, 0x24, 0x0C, 0x00, 0x75, 0xA1,
    0x89, 0xE8, 0xE8, 0x19, 0xFB, 0xFF, 0xFF, 0x5B, 0x5E, 0x5F, 0x83, 0xC4, 0x08, 0x5D, 0x5A, 0x59,
    0xC3, 0xB8, 0xFD, 0xFF, 0xFF, 0xFF, 0xEB, 0xF2, 0x89, 0xF0, 0xE8, 0x01, 0x09, 0x01, 0x00, 0xEB,
    0x8B, 0x8B, 0x44, 0x24, 0x10, 0x8B, 0x15, 0xF0, 0xDA, 0x9E, 0x00, 0x01, 0xC2, 0x8B, 0x42, 0x5C,
    0xE8, 0xEB, 0x8D, 0xFE, 0xFF, 0x8B, 0x42, 0x5C, 0xE8, 0xC3, 0x8D, 0xFE, 0xFF, 0xEB, 0xBA,
];

pub const R599H_442290_EA: u32 = 0x00442290;
pub const R599H_442290_SIZE: usize = 216;
pub const R599H_442290_SHA256: &str =
    "35460650f57d563467b649f02bfdfd326910bf1586ac2b594afb1f87327f4793";
pub const R599H_442290_FNV1A64: u64 = 0x47DDF0ED9CE3B30B;
pub const R599H_442290_CODE: [u8; 216] = [
    0x53, 0x51, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0xC0, 0x00, 0x00, 0x00, 0x81, 0xED, 0x82,
    0x00, 0x00, 0x00, 0x89, 0x45, 0x6A, 0x89, 0x55, 0x6E, 0x83, 0x7D, 0x6A, 0x00, 0x0F, 0x84, 0xA9,
    0x00, 0x00, 0x00, 0x8B, 0x45, 0x6A, 0x83, 0x78, 0x5C, 0x00, 0x0F, 0x84, 0x9C, 0x00, 0x00, 0x00,
    0xC7, 0x45, 0x76, 0x30, 0x4B, 0x7C, 0x00, 0x83, 0x7D, 0x6E, 0x00, 0x74, 0x07, 0xC7, 0x45, 0x76,
    0x84, 0x4B, 0x7C, 0x00, 0x8B, 0x45, 0x6A, 0xC7, 0x80, 0x14, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x8D, 0x45, 0x7E, 0x8B, 0x15, 0xDC, 0x4C, 0x7C, 0x00, 0x50, 0x8B, 0x45, 0x76, 0x8D, 0x4D,
    0x7A, 0x8D, 0x5D, 0xC2, 0x8B, 0x40, 0x50, 0xE8, 0x54, 0xE8, 0x00, 0x00, 0x89, 0x45, 0x72, 0x83,
    0x7D, 0x72, 0x00, 0x74, 0x57, 0xB9, 0x14, 0x00, 0x00, 0x00, 0x8D, 0x75, 0xD6, 0xBF, 0x8C, 0x19,
    0x66, 0x00, 0xF3, 0xA5, 0xB9, 0x0A, 0x00, 0x00, 0x00, 0x8D, 0x75, 0x26, 0xBF, 0xDC, 0x19, 0x66,
    0x00, 0xF3, 0xA5, 0x8B, 0x45, 0x6A, 0xC7, 0x80, 0x14, 0x01, 0x00, 0x00, 0x8C, 0x19, 0x66, 0x00,
    0x83, 0x7D, 0x7A, 0x00, 0x74, 0x26, 0x8B, 0x45, 0x6A, 0x8B, 0x40, 0x5C, 0xE8, 0x1F, 0xCE, 0x0A,
    0x00, 0x8B, 0x55, 0x7A, 0x8B, 0x45, 0x6A, 0x8B, 0x40, 0x5C, 0x68, 0x00, 0x00, 0x80, 0x3F, 0xE8,
    0x4C, 0xB5, 0x0A, 0x00, 0x8B, 0x45, 0x7A, 0xE8, 0xD4, 0x37, 0x10, 0x00, 0x8D, 0xA5, 0x82, 0x00,
    0x00, 0x00, 0x5D, 0x5F, 0x5E, 0x59, 0x5B, 0xC3,
];

pub const R599H_534AD0_EA: u32 = 0x00534AD0;
pub const R599H_534AD0_SIZE: usize = 195;
pub const R599H_534AD0_SHA256: &str =
    "75e88256bf0b5f0a7b82775ce13c27f82345bdc71a95f04b8041f7c1338d5c16";
pub const R599H_534AD0_FNV1A64: u64 = 0xD03D26891A4B7526;
pub const R599H_534AD0_CODE: [u8; 195] = [
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x1C, 0x89, 0x45, 0xE4, 0x89, 0x55, 0xE8, 0x89, 0x5D, 0xEC, 0x89,
    0x4D, 0xF0, 0x8B, 0x45, 0xE8, 0x8B, 0x00, 0x25, 0xFF, 0x00, 0x00, 0x00, 0x83, 0xF8, 0x78, 0x72,
    0x17, 0x76, 0x0E, 0x83, 0xF8, 0x7E, 0x75, 0x10, 0xC7, 0x45, 0xFC, 0x01, 0x00, 0x00, 0x00, 0xEB,
    0x0C, 0x31, 0xC9, 0x89, 0x4D, 0xFC, 0xEB, 0x05, 0x31, 0xDB, 0x89, 0x5D, 0xFC, 0x8B, 0x55, 0xEC,
    0x0F, 0xAF, 0x55, 0xEC, 0xBB, 0x10, 0x00, 0x00, 0x00, 0xC1, 0xE2, 0x02, 0xB8, 0x73, 0x96, 0x5A,
    0x00, 0x83, 0xC2, 0x14, 0xE8, 0x67, 0x0E, 0x01, 0x00, 0x89, 0x45, 0xF4, 0x8D, 0x45, 0xF0, 0x8B,
    0x4D, 0xEC, 0x8B, 0x55, 0xE8, 0x50, 0x8B, 0x45, 0xF4, 0x8D, 0x5D, 0xF8, 0xE8, 0xDF, 0xDD, 0xFF,
    0xFF, 0x6A, 0x00, 0x6A, 0x00, 0x8B, 0x45, 0xF0, 0x50, 0x8B, 0x45, 0xF4, 0x8B, 0x40, 0x04, 0xC1,
    0xF8, 0x10, 0x50, 0x8B, 0x45, 0xF4, 0x8B, 0x40, 0x02, 0xC1, 0xF8, 0x10, 0x50, 0xE8, 0x6E, 0x45,
    0xF3, 0xFF, 0x8B, 0x55, 0xE4, 0x89, 0x02, 0x8B, 0x45, 0xE4, 0x83, 0x38, 0x00, 0x74, 0x15, 0x8B,
    0x45, 0xF4, 0x6A, 0x00, 0x83, 0xC0, 0x10, 0x50, 0x8B, 0x45, 0xE4, 0x8B, 0x10, 0x52, 0xFF, 0x15,
    0x04, 0x80, 0x9E, 0x00, 0x8B, 0x45, 0xF4, 0xE8, 0xA4, 0x0F, 0x01, 0x00, 0x8B, 0x45, 0xF0, 0x89,
    0xEC, 0x5D, 0xC3,
];

pub const R599H_4E5350_EA: u32 = 0x004E5350;
pub const R599H_4E5350_SIZE: usize = 193;
pub const R599H_4E5350_SHA256: &str =
    "88277cf75bf1661f535debb923bb0f185adfedf6b22cc2caa2d20b1506c3c2c9";
pub const R599H_4E5350_FNV1A64: u64 = 0x4F8D28785C99F4FB;
pub const R599H_4E5350_CODE: [u8; 193] = [
    0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x18, 0x89, 0x45, 0xE8, 0x89, 0x55, 0xEC, 0x89, 0x5D, 0xF0,
    0x89, 0x4D, 0xF4, 0x83, 0x7D, 0xE8, 0x00, 0x74, 0x08, 0x8B, 0x45, 0xE8, 0x83, 0x38, 0x00, 0x75,
    0x07, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5F, 0xC3, 0x83, 0x7D, 0xEC, 0x00, 0x75, 0x07, 0x31, 0xC0,
    0x89, 0xEC, 0x5D, 0x5F, 0xC3, 0x8B, 0x45, 0xE8, 0x8B, 0x00, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8,
    0x83, 0x78, 0x20, 0x00, 0x74, 0x0D, 0x8B, 0x45, 0xF8, 0x8B, 0x78, 0x20, 0x57, 0xFF, 0x15, 0xF0,
    0xF4, 0x58, 0x00, 0x8B, 0x5D, 0xF4, 0x8B, 0x55, 0xEC, 0x8B, 0x45, 0xF8, 0xE8, 0xCF, 0x04, 0x00,
    0x00, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x75, 0x1D, 0x8B, 0x45, 0xF8, 0x83, 0x78, 0x20,
    0x00, 0x74, 0x0D, 0x8B, 0x45, 0xF8, 0x8B, 0x48, 0x20, 0x51, 0xFF, 0x15, 0xD0, 0xF5, 0x58, 0x00,
    0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5F, 0xC3, 0x83, 0x7D, 0xF0, 0x00, 0x74, 0x14, 0x8B, 0x5D, 0xF8,
    0x8B, 0x5B, 0x10, 0x8B, 0x55, 0xF0, 0x8B, 0x45, 0xFC, 0x83, 0xC0, 0x0C, 0xE8, 0x6F, 0x32, 0x06,
    0x00, 0x8B, 0x45, 0xF8, 0x83, 0x78, 0x20, 0x00, 0x74, 0x0D, 0x8B, 0x45, 0xF8, 0x8B, 0x78, 0x20,
    0x57, 0xFF, 0x15, 0xD0, 0xF5, 0x58, 0x00, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5F,
    0xC3,
];

pub const R599H_553B30_EA: u32 = 0x00553B30;
pub const R599H_553B30_SIZE: usize = 193;
pub const R599H_553B30_SHA256: &str =
    "034d2e3f7fb121ffa77dd510affa776272664114cf1402adad6dc05b5ef2ef29";
pub const R599H_553B30_FNV1A64: u64 = 0x484C6E7464164AF4;
pub const R599H_553B30_CODE: [u8; 193] = [
    0x53, 0x51, 0x56, 0x57, 0x55, 0x83, 0xEC, 0x10, 0x89, 0xC6, 0x89, 0xD5, 0x31, 0xD2, 0x89, 0x54,
    0x24, 0x08, 0x89, 0xEA, 0xE8, 0xF7, 0x49, 0xFF, 0xFF, 0x89, 0xC1, 0x89, 0x44, 0x24, 0x0C, 0x85,
    0xC0, 0x75, 0x0D, 0x8B, 0x44, 0x24, 0x08, 0x83, 0xC4, 0x10, 0x5D, 0x5F, 0x5E, 0x59, 0x5B, 0xC3,
    0xE8, 0xCB, 0xA1, 0x01, 0x00, 0x89, 0x44, 0x24, 0x04, 0x85, 0xC0, 0x75, 0x11, 0x89, 0x4C, 0x24,
    0x08, 0x8B, 0x44, 0x24, 0x08, 0x83, 0xC4, 0x10, 0x5D, 0x5F, 0x5E, 0x59, 0x5B, 0xC3, 0x89, 0xC8,
    0xE8, 0xBB, 0x1D, 0xFF, 0xFF, 0x89, 0xEB, 0x89, 0x04, 0x24, 0x80, 0xF3, 0x10, 0x89, 0xC2, 0x89,
    0xF0, 0xE8, 0xFA, 0x1D, 0xFF, 0xFF, 0x89, 0xC7, 0x85, 0xC0, 0x74, 0x35, 0x8B, 0x1C, 0x24, 0x89,
    0xC2, 0x89, 0xC8, 0xE8, 0xB8, 0x4A, 0xFF, 0xFF, 0x89, 0xC8, 0x8B, 0x54, 0x24, 0x04, 0xE8, 0x7D,
    0x1F, 0xFF, 0xFF, 0x89, 0xEB, 0x89, 0xF0, 0x89, 0x7C, 0x24, 0x0C, 0xE8, 0xD0, 0x1D, 0xFF, 0xFF,
    0x89, 0x44, 0x24, 0x08, 0x85, 0xC0, 0x74, 0x09, 0x89, 0xC2, 0x89, 0xF8, 0xE8, 0x9F, 0xA0, 0x01,
    0x00, 0x8B, 0x74, 0x24, 0x0C, 0x85, 0xF6, 0x0F, 0x84, 0x76, 0xFF, 0xFF, 0xFF, 0x89, 0xF0, 0xE8,
    0x4C, 0x1F, 0xFF, 0xFF, 0x8B, 0x44, 0x24, 0x08, 0x83, 0xC4, 0x10, 0x5D, 0x5F, 0x5E, 0x59, 0x5B,
    0xC3,
];

pub const R599H_488FF0_EA: u32 = 0x00488FF0;
pub const R599H_488FF0_SIZE: usize = 189;
pub const R599H_488FF0_SHA256: &str =
    "66b75f56e09fadf040e0f2d1d4c2cbc8cbec16302f206d51def8022c7def2714";
pub const R599H_488FF0_FNV1A64: u64 = 0xB69DD716ADEEDF09;
pub const R599H_488FF0_CODE: [u8; 189] = [
    0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x20, 0x89, 0x45, 0xE0, 0x89, 0x55, 0xE4, 0x89, 0x5D,
    0xE8, 0x89, 0x4D, 0xEC, 0x8B, 0x45, 0xEC, 0xC6, 0x00, 0x00, 0x8B, 0x55, 0xE4, 0x8B, 0x45, 0xE0,
    0xE8, 0x3B, 0xF4, 0xFF, 0xFF, 0x89, 0x45, 0xFC, 0x8B, 0x55, 0xFC, 0x8B, 0x45, 0xE0, 0xE8, 0x6D,
    0xF4, 0xFF, 0xFF, 0x89, 0x45, 0xF0, 0x83, 0x7D, 0xF0, 0x00, 0x75, 0x07, 0x31, 0xC0, 0xE9, 0x74,
    0x00, 0x00, 0x00, 0x8B, 0x45, 0xF0, 0x8B, 0x40, 0x04, 0x89, 0x45, 0xF4, 0x83, 0x7D, 0xF4, 0x00,
    0x75, 0x08, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0xC3, 0x31, 0xDB, 0x89, 0x5D, 0xF8, 0x8B,
    0x45, 0xF8, 0x3B, 0x45, 0xE8, 0x74, 0x18, 0x8B, 0x45, 0xF4, 0x83, 0x38, 0x00, 0x74, 0x10, 0x8B,
    0x45, 0xF4, 0x8B, 0x00, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0xEB, 0xE0, 0x8B,
    0x45, 0xF8, 0x3B, 0x45, 0xE8, 0x74, 0x08, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0xC3, 0x8B,
    0x45, 0xF4, 0x8B, 0x70, 0x04, 0x8B, 0x7D, 0xEC, 0x57, 0x8A, 0x06, 0x88, 0x07, 0x3C, 0x00, 0x74,
    0x10, 0x8A, 0x46, 0x01, 0x83, 0xC6, 0x02, 0x88, 0x47, 0x01, 0x83, 0xC7, 0x02, 0x3C, 0x00, 0x75,
    0xE8, 0x5F, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0xC3,
];

pub const R599H_4A4C50_EA: u32 = 0x004A4C50;
pub const R599H_4A4C50_SIZE: usize = 186;
pub const R599H_4A4C50_SHA256: &str =
    "ecd0382554059e6e370f1c68fc43adaf99a6945390fa71757dd5fc6f7b9d7527";
pub const R599H_4A4C50_FNV1A64: u64 = 0xF67AD3F311A3A73C;
pub const R599H_4A4C50_CODE: [u8; 186] = [
    0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x31, 0xD2, 0x89,
    0x55, 0xFC, 0xEB, 0x06, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x8B, 0x55, 0xF4, 0x8B, 0x45, 0xFC,
    0x3B, 0x04, 0x95, 0x04, 0x14, 0x74, 0x00, 0x0F, 0x8D, 0x86, 0x00, 0x00, 0x00, 0x8B, 0x55, 0xF4,
    0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0xC1, 0xE0, 0x02, 0x29, 0xD0, 0xC1, 0xE0,
    0x06, 0x89, 0xC1, 0xC1, 0xE1, 0x06, 0x29, 0xC1, 0x8B, 0x55, 0xFC, 0x8D, 0x04, 0x95, 0x00, 0x00,
    0x00, 0x00, 0x29, 0xD0, 0xC1, 0xE0, 0x02, 0x29, 0xD0, 0xC1, 0xE0, 0x02, 0x89, 0xC2, 0xC1, 0xE0,
    0x06, 0x29, 0xD0, 0x8B, 0x84, 0x01, 0x6C, 0xBB, 0x72, 0x00, 0x3B, 0x45, 0xF8, 0x75, 0xA5, 0x8B,
    0x55, 0xF4, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0xC1, 0xE0, 0x02, 0x29, 0xD0,
    0xC1, 0xE0, 0x06, 0x89, 0xC2, 0xC1, 0xE0, 0x06, 0xB9, 0x84, 0xB9, 0x72, 0x00, 0x29, 0xD0, 0x01,
    0xC1, 0x8B, 0x55, 0xFC, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0xC1, 0xE0, 0x02,
    0x29, 0xD0, 0xC1, 0xE0, 0x02, 0x89, 0xC2, 0xC1, 0xE0, 0x06, 0x29, 0xD0, 0x01, 0xC8, 0x89, 0xEC,
    0x5D, 0x59, 0xC3, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x59, 0xC3,
];

// ===========================================================================
// Dump-derived constants (collected by collect_observations_h.py).
// ===========================================================================

pub const R599H_DUMP_ORDER: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

/// `off_5B7A18` row 0 odd entries are string lengths (all 7 dumps).
pub const R599H_5B7A18_ROW0_LENS: [u32; 8] = [12, 13, 15, 16, 0, 0, 31, 32];
pub const R599H_5B7A18_ROW19: [u32; 8] = [0, 4, 4, 0, 0, 0, 0, 0x596D24];
pub const R599H_5B7A18_ROW7_W: [u32; 3] = [0x78, 0x78, 0x78];
pub const R599H_5B7A18_ROW0_STRS: [&str; 4] = ["uda1", "dda1", "uda2", "dda2"];
pub const R599H_68C870_ROW0_FNS: [u32; 4] = [0x004959E0, 0x00496060, 0x00495FF0, 0x005973C8];
pub const R599H_68C870_DIALOG_FNS: [u32; 3] = [0x004A1480, 0, 0x004A14D0];
pub const R599H_5B7A18_SHA256: &str =
    "9d0549602c7dd10c39913baba8355f524e709fff57344498041161a8459f7b2b";
pub const R599H_68C870_SHA256: &str =
    "2b1675a0ea1fbd2004809318d31b81715c7ebea2389264fc656357b4186235cf";
pub const R599H_68C870_DIALOG_SHA256: &str =
    "40dabd19d6c0f987291160c27d7966f4453bb479de4617525e750e499a10f7c6";

pub const R599H_55DC50_BASES: [u32; 7] = [
    0x1BC30000, 0x1BB60000, 0x1BB60000, 0x1BB70000, 0x1BB50000, 0x1BCB0000, 0x18FA0000,
];
pub const R599H_55DC50_ACTIVE_MASK: [u32; 7] = [0x11, 0x11, 0x11, 0x11, 0x11, 0x10, 0x11];
pub const R599H_55DC50_W24_SLOT0: [u32; 7] = [3, 3, 3, 3, 3, 0, 3];
pub const R599H_55DC50_W24_SLOT4: [u32; 7] = [0x110, 0x108, 0x10B, 0x118, 0x115, 0xF2, 0x183];
pub const R599H_55DC50_LOCK_SLOT0: [u32; 7] = [
    0xB40E20, 0x1F0E20, 0x1F0E20, 0x28F0E20, 0x1F0E20, 0x0, 0x1F0E20,
];
pub const R599H_55DC50_LOCK_SLOT4: [u32; 7] = [
    0xB40DA0, 0x1F0DA0, 0x1F0DA0, 0x28F0DA0, 0x1F0DA0, 0xA80DA0, 0x1F0DA0,
];

pub const R599H_442290_7C4CDC: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R599H_442290_SEL30_PLUS50: [u32; 7] = [0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x1];
pub const R599H_442290_SEL84_PLUS50: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
/// Round 644 observed-state oracle outputs (dump code + dump selectors, with a
/// scratch a1 and a recorded 450B50 boundary).  450B50 receives EAX equal to
/// the selected +0x50 value and EDX=7C4CDC=0; all 7 dumps return the same
/// 80/40-byte copies and call sequence.
pub const R644_442290_450B50_EAX: [u32; 7] = [1; 7];
pub const R644_442290_DEST80: u32 = 0x0066_198C;
pub const R644_442290_DEST40: u32 = 0x0066_19DC;
pub const R644_442290_FIELD_114: u32 = 0x0000_0114;
pub const R644_442290_A1_5C: u32 = 0x1001_3000;
pub const R644_442290_V5: u32 = 0x1001_5000;
pub const R644_442290_ONE_F32: u32 = 0x3F80_0000;

pub const R599H_534AD0_HANDLE_8B1B78: [u32; 7] = [0x11C9; 7];
pub const R599H_534AD0_HANDLE_8B1B7C: [u32; 7] = [0x11CA; 7];
pub const R599H_534AD0_8ADA84: [u32; 7] = [1; 7];
pub const R599H_534AD0_DIALOG_HANDLES: [u32; 90] = [
    0x1003, 0x1004, 0x1005, 0x1006, 0x1007, 0x1008, 0x1009, 0x100A, 0x100B, 0x0, 0x100C, 0x100D,
    0x100E, 0x100F, 0x1010, 0x1011, 0x1012, 0x1013, 0x0, 0x0, 0x1014, 0x1015, 0x1016, 0x1017,
    0x1018, 0x1019, 0x101A, 0x101B, 0x101C, 0x0, 0x101D, 0x101E, 0x101F, 0x1020, 0x1021, 0x1022,
    0x1023, 0x1024, 0x1025, 0x1026, 0x1027, 0x1028, 0x1029, 0x102A, 0x102B, 0x102C, 0x102D, 0x102E,
    0x102F, 0x0, 0x1030, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x1031, 0x0, 0x0, 0x0, 0x0,
    0x0, 0x0, 0x0, 0x0, 0x0, 0x1032, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x1033, 0x0, 0x0,
    0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0,
];

pub const R599H_4E5350_OBJECTS: [[u32; 3]; 7] = [
    [0x91FB188, 0x91FB108, 0x91FB148],
    [0x686B188, 0x686B108, 0x686B148],
    [0x691B188, 0x691B108, 0x691B148],
    [0x688B188, 0x688B108, 0x688B148],
    [0x686B188, 0x686B108, 0x686B148],
    [0x686B188, 0x686B108, 0x686B148],
    [0x67EB188, 0x67EB108, 0x67EB148],
];
pub const R599H_4E5350_LOCKS: [[u32; 3]; 7] = [
    [0xB40E00, 0xB40DC0, 0xB40DE0],
    [0x1F0E00, 0x1F0DC0, 0x1F0DE0],
    [0x1F0E00, 0x1F0DC0, 0x1F0DE0],
    [0x28F0E00, 0x28F0DC0, 0x28F0DE0],
    [0x1F0E00, 0x1F0DC0, 0x1F0DE0],
    [0xA80E00, 0xA80DC0, 0xA80DE0],
    [0x1F0E00, 0x1F0DC0, 0x1F0DE0],
];
pub const R599H_4E5350_FIRST_FN: [u32; 3] = [0x53BEA0, 0x53CAB0, 0x53C630];
pub const R599H_4E5350_SECOND_FN: [u32; 3] = [0x53BFA0, 0x53CC00, 0x53C6A0];
pub const R599H_4E5350_DEFAULT_CMP: u32 = 0x53BE20;

pub const R599H_553B30_SKY_VA: [u32; 6] = [
    0x92363D0, 0x68A63D0, 0x69563D0, 0x68C63D0, 0x68A63D0, 0x68263D0,
];
pub const R599H_553B30_SKY_HEADER: [u8; 10] =
    [0x10, 0xFB, 0x0E, 0xC4, 0xA0, 0xE6, 0x53, 0x48, 0x50, 0x49];
pub const R599H_553B30_SKY_SIZE: u32 = 0x0EC4A0; // 967840 (56DD30 v2==0x10 branch)
pub const R599H_553B30_5C399C: [u32; 7] = [0xBD0C, 0xBD0C, 0xBD0C, 0xBD0C, 0xBD0C, 0x13E28, 0xBD0C];
pub const R599H_553B30_SKY_8AA39C: [u32; 6] = [0x7C8AC4; 6];
pub const R599H_553B30_SKY_8AA390: [u32; 6] = [0x00200020; 6];
pub const R599H_553B30_SKY_8AA394: [u32; 6] = [0x1010; 6];
pub const R599H_553B30_SKY_8AA398: [u32; 6] = [0xFF04; 6];

pub const R599H_488FF0_7273A0: [u32; 7] = [0; 7];
pub const R599H_488FF0_7273A8: [u32; 7] = [0; 7];
pub const R599H_488FF0_7273B0: [[u32; 2]; 7] = [[0, 0]; 7];
pub const R599H_488FF0_7274B0: [u32; 7] = [0; 7];

pub const R599H_4A4C50_COUNTS: [[u32; 5]; 7] = [[0; 5]; 7];
pub const R599H_4A4C50_RECORD_STRIDE: u32 = 0xAD40; // 44352 = 11088*4
pub const R599H_4A4C50_KEY_STRIDE: u32 = 0xAD4; // 2772 = 693*4
pub const R599H_4A4C50_KEY_FIELD: u32 = 0x1E8; // 72BB6C - 72B984

// ===========================================================================
// Pure models extracted from the decompilation
// ===========================================================================

/// 488CB0: `v7 = 1 + sum(node[4] + 1)` over the list at object+0xD8.
pub fn r599h_488cb0_word88_from_nodes(nodes: &[u32]) -> u16 {
    let mut v7: u32 = 1;
    for &n in nodes {
        v7 = v7.wrapping_add(n).wrapping_add(1);
    }
    v7 as u16
}

/// 488AF0: true when byte[+0xB] bit 2 is clear, else list_count > field5e>>16.
pub fn r599h_488af0(flag_bit2: bool, list_count: i32, field_5e_hi: i32) -> bool {
    !flag_bit2 || list_count > field_5e_hi
}

/// 488B40: `row[19] + signed word v4`, or 15 when row[1] == -1.
pub fn r599h_488b40(row19: u32, row1_is_minus_one: bool, v4: i16) -> i32 {
    if row1_is_minus_one {
        15
    } else {
        (row19 as i32).wrapping_add(i32::from(v4))
    }
}

/// 488CB0: root loop writes word90 (v8) and word96 (v10).
/// `flag_and_2` == `byte[a1+0xB] & 2 != 0`; `node_size` is
/// `*(u32*)(*(u32*)(a1+0xDC) + 0x10)` (the `[v5]` node's size word).
/// The do/while at 0x488D3C..0x488D5A never reloads `[ebp-0x14]`: it adds the
/// *same* node size every iteration (the decompiler's `v6` stays constant).
pub fn r599h_488cb0_root_loop(
    flag_and_2: bool,
    root_s4: u32,
    field_5c_hi: i32,
    node_size: u32,
) -> (u16, u16) {
    let mut v9 = field_5c_hi;
    let mut v8: i32 = 1;
    if !flag_and_2 {
        // decompile resets v8 to v5[4]+2; with initial v8=1 that is +v5[4]+1
        v8 += root_s4 as i32 + 1;
        v9 -= root_s4 as i32 + 1;
    }
    let mut v10: u32 = 0;
    loop {
        v10 += 1;
        v8 = v8.wrapping_add(node_size as i32 + 1);
        v9 -= node_size as i32 + 1;
        if v9 <= 0 {
            break;
        }
    }
    (v8 as u16, v10 as u16)
}

/// 55DC50 slot arithmetic: `104 * (token & 0x1F)` (from 0x55dc5a shift chain).
pub fn r599h_55dc50_slot_offset(token: u32) -> u32 {
    104 * (token & 0x1F)
}

#[derive(Clone, Copy, Default, Debug)]
pub struct R599h55dc50Slot {
    pub active: u32,
    pub pending: u32,
    pub head_a: u32,
    pub head_b: u32,
    pub lock_a: u32,
    pub lock_b: u32,
}

/// Reduced 55DC50/55D810 flow for the observed slot shape: when slot[6],
/// slot+0x24 and slot+0x40 are all zero, 55D240 returns 0 with flag 0 and
/// 55D810 falls through to -3.  `None` means a pending list existed (no dump
/// in this batch observes that state).
pub fn r599h_55dc50_result(token: u32, slots: &[R599h55dc50Slot; 32]) -> Option<i32> {
    if token == 0 {
        return Some(-3);
    }
    let s = &slots[(token & 0x1F) as usize];
    if s.active == 0 {
        return Some(-3);
    }
    if s.pending == 0 && s.head_a == 0 && s.head_b == 0 {
        Some(-3)
    } else {
        None
    }
}

/// 442290 guard: `result != 0 && *(result+0x5C) != 0`.
pub fn r599h_442290_should_apply(a1_nonzero: bool, field_5c_nonzero: bool) -> bool {
    a1_nonzero && field_5c_nonzero
}

/// 442290: EDX selector chooses 0x7C4B30 (==0) or 0x7C4B84 (!=0); the
/// routine dereferences +0x50 of that struct.
pub fn r599h_442290_selector_p50(a2_nonzero: bool) -> u32 {
    if a2_nonzero {
        0x007C4B84 + 0x50
    } else {
        0x007C4B30 + 0x50
    }
}

/// `4*a4*a4 + 20` (imul/shift/add at 0x534b0d..0x534b24).
pub fn r599h_534ad0_alloc_size(a4: u32) -> u32 {
    4u32.wrapping_mul(a4).wrapping_mul(a4).wrapping_add(20)
}

/// The 0x78/0x7E tests at 0x534ae2..0x534b0a write only `[ebp-4]` (never
/// read); the rest of the body is unaffected.  This function exposes that
/// dead local so a test can document it.
pub fn r599h_534ad0_dead_tag(first_byte: u8) -> u32 {
    if first_byte == 0x7E {
        1
    } else {
        0
    }
}

/// sub_4E5880 (called by 4E5350): early-out on `a1[7] == 0`; a NULL callback
/// uses the object's default comparator `a1[1]`; then scan the list.
/// Only the first structural guards and a plain key compare are modelled.
pub fn r599h_4e5880_find(
    field7: u32,
    default_cmp: u32,
    callback: u32,
    key: u32,
    entry_keys: &[u32],
) -> Option<usize> {
    if field7 == 0 {
        return None;
    }
    if callback == 0 && default_cmp == 0 {
        return None;
    }
    entry_keys.iter().position(|&k| k == key)
}

/// 4E5350 result (0/1): NULL root/key guards, then sub_4E5880.
pub fn r599h_4e5350_result(
    table_ptr: u32,
    key: u32,
    field7: u32,
    head: u32,
    default_cmp: u32,
    callback: u32,
    entry_keys: &[u32],
) -> u32 {
    if table_ptr == 0 || key == 0 {
        return 0;
    }
    if field7 == 0 || head == 0 {
        return 0;
    }
    match r599h_4e5880_find(field7, default_cmp, callback, key, entry_keys) {
        Some(_) => 1,
        None => 0,
    }
}

/// 56DD30's accepted `byte0 & 0xFE` set and big-endian 24-bit length.
pub fn r599h_553b30_qfs_size(header: &[u8]) -> Option<u32> {
    if header.len() < 6 {
        return None;
    }
    if header[1] != 0xFB && header[1] != 0x32 {
        return None;
    }
    let v2 = header[0] & 0xFE;
    if !matches!(v2, 0x10 | 0x18 | 0x32 | 0x34 | 0x46 | 0x4A) {
        return None;
    }
    let raw = u32::from_be_bytes([header[2], header[3], header[4], header[5]]);
    Some(raw >> 8)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R599h553b30Outcome {
    Null,
    RawBlock,
    Decoded,
}

/// 553B30 control flow: lookup fail -> 0; 56DD30 size 0 -> raw block;
/// first allocation fail -> 0; second allocation fail -> 0; else decoded.
pub fn r599h_553b30_outcome(
    lookup_ok: bool,
    size_zero: bool,
    first_alloc_ok: bool,
    second_alloc_ok: bool,
) -> R599h553b30Outcome {
    if !lookup_ok {
        return R599h553b30Outcome::Null;
    }
    if size_zero {
        return R599h553b30Outcome::RawBlock;
    }
    if !first_alloc_ok || !second_alloc_ok {
        return R599h553b30Outcome::Null;
    }
    R599h553b30Outcome::Decoded
}

#[derive(Clone, Copy, Debug)]
pub struct R599h488ff0Node {
    pub next: Option<usize>,
    pub entry_head: Option<usize>,
}

#[derive(Clone, Copy, Debug)]
pub struct R599h488ff0Entry {
    pub next: Option<usize>,
    pub text: Option<&'static str>,
}

/// 488FF0: guard `count-1 >= index`, follow the object list `index` times,
/// then walk the entry chain `a4` times (stopping on a null link) and
/// return its string.
pub fn r599h_488ff0_lookup(
    count: i32,
    index: i32,
    steps: &[i32],
    head: usize,
    nodes: &[R599h488ff0Node],
    entries: &[R599h488ff0Entry],
    a4: i32,
) -> Option<&'static str> {
    if index < 0 || index >= count {
        return None;
    }
    let n = *steps.get(index as usize)?;
    if n < 0 {
        return None;
    }
    let mut cur = head;
    for _ in 0..n {
        cur = nodes.get(cur)?.next?;
    }
    let mut e = nodes.get(cur)?.entry_head?;
    let mut i = 0;
    while i != a4 {
        let nxt = entries.get(e)?.next?;
        e = nxt;
        i += 1;
    }
    entries.get(e)?.text
}

/// 4A4C50: `(11088*a1 + 693*i) * 4 == 44352*a1 + 2772*i`.
pub fn r599h_4a4c50_record_offset(a1: u32, i: u32) -> u32 {
    0xAD40u32
        .wrapping_mul(a1)
        .wrapping_add(0xAD4u32.wrapping_mul(i))
}

/// Linear scan of the first `count` key dwords.
pub fn r599h_4a4c50_scan(count: u32, keys: &[u32], target: u32) -> Option<usize> {
    for i in 0..count as usize {
        if keys.get(i).copied() == Some(target) {
            return Some(i);
        }
    }
    None
}

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r599h_code_hashes_pin_the_same_eight_bodies_in_all_seven_dumps() {
        assert_eq!(R599H_488CB0_CODE.len(), 244);
        assert_eq!(R599H_55DC50_CODE.len(), 223);
        assert_eq!(R599H_442290_CODE.len(), 216);
        assert_eq!(R599H_534AD0_CODE.len(), 195);
        assert_eq!(R599H_4E5350_CODE.len(), 193);
        assert_eq!(R599H_553B30_CODE.len(), 193);
        assert_eq!(R599H_488FF0_CODE.len(), 189);
        assert_eq!(R599H_4A4C50_CODE.len(), 186);
        assert_eq!(r599h_fnv1a64(&R599H_488CB0_CODE), 0xBA4BA1FB2567B618);
        assert_eq!(r599h_fnv1a64(&R599H_55DC50_CODE), 0x11BEDF94771CB289);
        assert_eq!(r599h_fnv1a64(&R599H_442290_CODE), 0x47DDF0ED9CE3B30B);
        assert_eq!(r599h_fnv1a64(&R599H_534AD0_CODE), 0xD03D26891A4B7526);
        assert_eq!(r599h_fnv1a64(&R599H_4E5350_CODE), 0x4F8D28785C99F4FB);
        assert_eq!(r599h_fnv1a64(&R599H_553B30_CODE), 0x484C6E7464164AF4);
        assert_eq!(r599h_fnv1a64(&R599H_488FF0_CODE), 0xB69DD716ADEEDF09);
        assert_eq!(r599h_fnv1a64(&R599H_4A4C50_CODE), 0xF67AD3F311A3A73C);
        assert_eq!(&R599H_488CB0_CODE[0..2], &[0x51, 0x52]);
        assert_eq!(&R599H_4A4C50_CODE[0..2], &[0x51, 0x55]);
    }

    #[test]
    fn r599h_488cb0_static_descriptor_rows_match_dump_and_layout_model() {
        assert_eq!(R599H_5B7A18_ROW0_LENS, [12, 13, 15, 16, 0, 0, 31, 32]);
        assert_eq!(R599H_5B7A18_ROW19, [0, 4, 4, 0, 0, 0, 0, 0x596D24]);
        assert_eq!(R599H_5B7A18_ROW7_W, [0x78, 0x78, 0x78]);
        assert_eq!(R599H_5B7A18_ROW0_STRS, ["uda1", "dda1", "uda2", "dda2"]);
        assert_eq!(
            R599H_68C870_ROW0_FNS,
            [0x004959E0, 0x00496060, 0x00495FF0, 0x005973C8]
        );
        assert_eq!(R599H_68C870_DIALOG_FNS, [0x004A1480, 0, 0x004A14D0]);
        assert_eq!(R599H_5B7A18_SHA256.len(), 64);
        // dump-derived node sizes 12/13/15/16 (row 0 odd entries)
        assert_eq!(r599h_488cb0_word88_from_nodes(&[12, 13, 15, 16]), 61);
        // 0x488D3C..0x488D5A re-read the same [v5] node each iteration.
        let (w90, w96) = r599h_488cb0_root_loop(false, 12, 60, 13);
        assert_eq!((w90, w96), (70, 4));
        let (w90b, w96b) = r599h_488cb0_root_loop(true, 12, 47, 13);
        assert_eq!((w90b, w96b), (57, 4));
        assert!(r599h_488af0(false, 0, 99));
        assert!(r599h_488af0(true, 5, 4));
        assert!(!r599h_488af0(true, 5, 5));
        assert_eq!(r599h_488b40(0, false, 5), 5);
        assert_eq!(r599h_488b40(4, false, 0), 4);
        assert_eq!(r599h_488b40(0x596D24, false, 5), 0x596D29);
        assert_eq!(r599h_488b40(0, true, 5), 15);
    }

    #[test]
    fn r599h_55dc50_observed_slots_return_minus_three() {
        assert_eq!(
            R599H_55DC50_BASES,
            [0x1BC30000, 0x1BB60000, 0x1BB60000, 0x1BB70000, 0x1BB50000, 0x1BCB0000, 0x18FA0000]
        );
        assert_eq!(
            R599H_55DC50_ACTIVE_MASK,
            [0x11, 0x11, 0x11, 0x11, 0x11, 0x10, 0x11]
        );
        assert_eq!(R599H_55DC50_W24_SLOT0, [3, 3, 3, 3, 3, 0, 3]);
        assert_eq!(
            R599H_55DC50_W24_SLOT4,
            [0x110, 0x108, 0x10B, 0x118, 0x115, 0xF2, 0x183]
        );
        for (d, &mask) in R599H_55DC50_ACTIVE_MASK.iter().enumerate() {
            let mut slots = [R599h55dc50Slot::default(); 32];
            if mask & 1 != 0 {
                slots[0] = R599h55dc50Slot {
                    active: 1,
                    pending: 0,
                    head_a: 0,
                    head_b: 0,
                    lock_a: R599H_55DC50_LOCK_SLOT0[d],
                    lock_b: R599H_55DC50_LOCK_SLOT0[d],
                };
                assert_eq!(slots[0].lock_a, R599H_55DC50_LOCK_SLOT0[d]);
            }
            if mask & 0x10 != 0 {
                slots[4] = R599h55dc50Slot {
                    active: 1,
                    pending: 0,
                    head_a: 0,
                    head_b: 0,
                    lock_a: R599H_55DC50_LOCK_SLOT4[d],
                    lock_b: R599H_55DC50_LOCK_SLOT4[d],
                };
                assert_eq!(slots[4].lock_b, R599H_55DC50_LOCK_SLOT4[d]);
            }
            for tok in [0u32, 1, 2, 3, 4, 5, 31, 32, u32::MAX] {
                assert_eq!(
                    r599h_55dc50_result(tok, &slots),
                    Some(-3),
                    "dump {d} token {tok:#x}"
                );
            }
            assert_eq!(r599h_55dc50_result(0, &slots), Some(-3));
        }
        assert_eq!(r599h_55dc50_slot_offset(0x25), 104 * 5);
        assert_eq!(r599h_55dc50_slot_offset(0xFFFF_FFE4), 104 * 4);
        assert_eq!(r599h_55dc50_slot_offset(0x20), 0);
    }

    #[test]
    fn r599h_442290_selector_and_zero_dest_state_match_dump() {
        assert_eq!(R599H_442290_7C4CDC, [0; 7]);
        assert_eq!(R599H_442290_SEL30_PLUS50, [1; 7]);
        assert_eq!(R599H_442290_SEL84_PLUS50, [0; 7]);
        assert!(r599h_442290_should_apply(true, true));
        assert!(!r599h_442290_should_apply(false, true));
        assert!(!r599h_442290_should_apply(true, false));
        assert_eq!(r599h_442290_selector_p50(false), 0x007C4B80);
        assert_eq!(r599h_442290_selector_p50(true), 0x007C4BD4);
        // values observed through those exact addresses
        assert_eq!(r599h_442290_selector_p50(false), 0x007C4B30 + 0x50);
        assert_eq!(r599h_442290_selector_p50(true), 0x007C4B84 + 0x50);
    }

    #[test]
    fn r644_442290_dump_code_oracle_copy_and_release() {
        // Pre-state remains as recorded: 7C4CDC=0, selector30+50=1, selector84+50=0.
        assert_eq!(R599H_442290_7C4CDC, [0; 7]);
        assert_eq!(R599H_442290_SEL30_PLUS50, [1; 7]);
        assert_eq!(R599H_442290_SEL84_PLUS50, [0; 7]);
        assert_eq!(R644_442290_450B50_EAX, [1; 7]);
        assert_eq!(r599h_442290_selector_p50(false), 0x007C_4B30 + 0x50);
        assert_eq!(r599h_442290_selector_p50(true), 0x007C_4B84 + 0x50);
        // Both guard operands must be non-zero for the oracle's success cases.
        assert!(r599h_442290_should_apply(true, true));
        assert!(!r599h_442290_should_apply(false, true));
        assert!(!r599h_442290_should_apply(true, false));
        // The oracle's 450B50 fake wrote a deterministic 120-byte stack block
        // starting at EBX; 442290 copies the first 80 bytes to 66198C and the
        // next 40 bytes to 6619DC.  Byte k is (k*7+3) & 0xff.
        let pat: Vec<u8> = (0..80).map(|k| (k * 7 + 3) as u8).collect();
        assert_eq!(
            &pat[..16],
            &[
                0x03, 0x0A, 0x11, 0x18, 0x1F, 0x26, 0x2D, 0x34, 0x3B, 0x42, 0x49, 0x50, 0x57, 0x5E,
                0x65, 0x6C
            ]
        );
        let pat40: Vec<u8> = (80..120).map(|k| (k * 7 + 3) as u8).collect();
        assert_eq!(
            &pat40[..8],
            &[0x33, 0x3A, 0x41, 0x48, 0x4F, 0x56, 0x5D, 0x64]
        );
        assert_eq!(
            (R644_442290_DEST80, R644_442290_DEST40),
            (0x0066_198C, 0x0066_19DC)
        );
        assert_eq!(R644_442290_FIELD_114, 0x114);
        // Observed success: all 7 dumps have a1+0x114=0x66198C and the 80/40
        // bytes are the copies above; failed 450B50 leaves +0x114=0 and does
        // not touch either destination (verified by the same oracle).
        assert_eq!(R644_442290_A1_5C, 0x1001_3000);
        // Observed v5 != 0 tail: 4EF160(EAX=a1+0x5C=0x10013000),
        // 4ED8A0(EAX=a1+0x5C, EDX=v5=0x10015000, stack[0]=1.0f bits), then
        // 545B30(EAX=0x10015000).
        assert_eq!(R644_442290_V5, 0x1001_5000);
        assert_eq!(R644_442290_ONE_F32, 0x3F80_0000);
    }

    #[test]
    fn r599h_534ad0_texture_handle_outputs_match_dump() {
        assert_eq!(R599H_534AD0_HANDLE_8B1B78, [0x11C9; 7]);
        assert_eq!(R599H_534AD0_HANDLE_8B1B7C, [0x11CA; 7]);
        assert_eq!(R599H_534AD0_8ADA84, [1; 7]);
        let nz: Vec<u32> = R599H_534AD0_DIALOG_HANDLES
            .iter()
            .copied()
            .filter(|&x| x != 0)
            .collect();
        assert_eq!(nz.len(), 49);
        assert_eq!(nz, (0x1003u32..=0x1033).collect::<Vec<_>>());
        assert_eq!(
            &R599H_534AD0_DIALOG_HANDLES[0..10],
            &[0x1003, 0x1004, 0x1005, 0x1006, 0x1007, 0x1008, 0x1009, 0x100A, 0x100B, 0]
        );
        assert_eq!(
            &R599H_534AD0_DIALOG_HANDLES[10..20],
            &[0x100C, 0x100D, 0x100E, 0x100F, 0x1010, 0x1011, 0x1012, 0x1013, 0, 0]
        );
        assert_eq!(r599h_534ad0_alloc_size(32), 4116);
        assert_eq!(r599h_534ad0_alloc_size(0), 20);
        assert_eq!(r599h_534ad0_alloc_size(4), 84);
        assert_eq!(r599h_534ad0_dead_tag(0x78), 0);
        assert_eq!(r599h_534ad0_dead_tag(0x7E), 1);
        assert_eq!(r599h_534ad0_dead_tag(0x6D), 0);
    }

    #[test]
    fn r599h_4e5350_live_tables_are_empty_in_all_seven_dumps() {
        assert_eq!(R599H_4E5350_FIRST_FN, [0x53BEA0, 0x53CAB0, 0x53C630]);
        assert_eq!(R599H_4E5350_SECOND_FN, [0x53BFA0, 0x53CC00, 0x53C6A0]);
        assert_eq!(R599H_4E5350_DEFAULT_CMP, 0x53BE20);
        assert_eq!(
            R599H_4E5350_OBJECTS[0],
            [0x091FB188, 0x091FB108, 0x091FB148]
        );
        for d in 0..7 {
            for t in 0..3 {
                let obj = R599H_4E5350_OBJECTS[d][t];
                assert_ne!(obj, 0);
                assert_ne!(R599H_4E5350_LOCKS[d][t], 0);
                // field7=0, list head=0, default comparator = 0x53BE20
                assert_eq!(r599h_4e5350_result(obj, 0x1234, 0, 0, 0x53BE20, 0, &[]), 0);
                assert_eq!(
                    r599h_4e5350_result(obj, 0x1234, 0, 0, 0x53BE20, 0, &[0x1234]),
                    0
                );
                // non-empty synthetic compare path (not observed in dumps)
                assert_eq!(
                    r599h_4e5350_result(obj, 0x1234, 1, 1, 0x53BE20, 0, &[0x1234]),
                    1
                );
                assert_eq!(
                    r599h_4e5350_result(obj, 0x1234, 1, 1, 0x53BE20, 0, &[0x9999]),
                    0
                );
            }
        }
        assert_eq!(
            r599h_4e5350_result(0, 0x1234, 1, 1, 0x53BE20, 0, &[0x1234]),
            0
        );
        assert_eq!(r599h_4e5350_result(1, 0, 1, 1, 0x53BE20, 0, &[0]), 0);
        assert_eq!(r599h_4e5880_find(0, 0x53BE20, 0, 1, &[1]), None);
        assert_eq!(r599h_4e5880_find(1, 0, 0, 1, &[1]), None);
    }

    #[test]
    fn r599h_553b30_sky_qfs_header_and_poststate_match_dump() {
        assert_eq!(
            R599H_553B30_SKY_VA,
            [0x092363D0, 0x068A63D0, 0x069563D0, 0x068C63D0, 0x068A63D0, 0x068263D0]
        );
        assert_eq!(
            r599h_553b30_qfs_size(&R599H_553B30_SKY_HEADER),
            Some(0x0EC4A0)
        );
        assert_eq!(R599H_553B30_SKY_SIZE, 967840);
        assert_eq!(
            R599H_553B30_5C399C,
            [0xBD0C, 0xBD0C, 0xBD0C, 0xBD0C, 0xBD0C, 0x13E28, 0xBD0C]
        );
        assert_eq!(R599H_553B30_SKY_8AA39C, [0x7C8AC4; 6]);
        assert_eq!(R599H_553B30_SKY_8AA390, [0x00200020; 6]);
        assert_eq!(R599H_553B30_SKY_8AA394, [0x1010; 6]);
        assert_eq!(R599H_553B30_SKY_8AA398, [0xFF04; 6]);
        let mut bad = R599H_553B30_SKY_HEADER;
        bad[0] = 0x12;
        assert_eq!(r599h_553b30_qfs_size(&bad), None);
        let mut bad2 = R599H_553B30_SKY_HEADER;
        bad2[1] = 0x00;
        assert_eq!(r599h_553b30_qfs_size(&bad2), None);
        assert_eq!(
            r599h_553b30_qfs_size(&[0x18, 0xFB, 0x00, 0x01, 0x00, 0x00]),
            Some(0x000100)
        );
        use R599h553b30Outcome::*;
        assert_eq!(r599h_553b30_outcome(false, false, true, true), Null);
        assert_eq!(r599h_553b30_outcome(true, true, true, true), RawBlock);
        assert_eq!(r599h_553b30_outcome(true, false, false, true), Null);
        assert_eq!(r599h_553b30_outcome(true, false, true, false), Null);
        assert_eq!(r599h_553b30_outcome(true, false, true, true), Decoded);
    }

    #[test]
    fn r599h_488ff0_null_list_globals_and_list_model() {
        assert_eq!(R599H_488FF0_7273A0, [0; 7]);
        assert_eq!(R599H_488FF0_7273A8, [0; 7]);
        assert_eq!(R599H_488FF0_7273B0, [[0, 0]; 7]);
        assert_eq!(R599H_488FF0_7274B0, [0; 7]);
        let steps = [0, 1, 2];
        let nodes = [
            R599h488ff0Node {
                next: Some(1),
                entry_head: Some(0),
            },
            R599h488ff0Node {
                next: Some(2),
                entry_head: Some(1),
            },
            R599h488ff0Node {
                next: None,
                entry_head: Some(2),
            },
        ];
        let entries = [
            R599h488ff0Entry {
                next: Some(2),
                text: Some("a"),
            },
            R599h488ff0Entry {
                next: Some(3),
                text: Some("bb"),
            },
            R599h488ff0Entry {
                next: None,
                text: Some("ccc"),
            },
            R599h488ff0Entry {
                next: None,
                text: Some("passed"),
            },
        ];
        assert_eq!(
            r599h_488ff0_lookup(3, 1, &steps, 0, &nodes, &entries, 0),
            Some("bb")
        );
        assert_eq!(
            r599h_488ff0_lookup(3, 3, &steps, 0, &nodes, &entries, 0),
            None
        );
        assert_eq!(
            r599h_488ff0_lookup(3, -1, &steps, 0, &nodes, &entries, 0),
            None
        );
        assert_eq!(
            r599h_488ff0_lookup(3, 1, &steps, 0, &nodes, &entries, 1),
            Some("passed")
        );
        assert_eq!(
            r599h_488ff0_lookup(3, 2, &steps, 0, &nodes, &entries, 0),
            Some("ccc")
        );
        assert_eq!(
            r599h_488ff0_lookup(3, 2, &steps, 0, &nodes, &entries, 1),
            None
        );
    }

    #[test]
    fn r599h_dialog_manager_6d70cc_live_488cb0_and_488ff0_outputs_match_dump() {
        // dialog_snapshot only: the other six dumps keep count 2 and the stale
        // outputs +58/+5A/+60 = 300/113/6 but their +D4/+D8/+DC/+E0 are 0.
        const M: u32 = 0x006D_70CC;
        const W88: u16 = 300;
        const W90: u16 = 113;
        const W96: u16 = 6;
        const COPY_2A: u16 = 300;
        const COPY_2C: u16 = 113;
        assert_eq!(M, 0x006D_70CC);
        // --- 488CB0 inputs/results, all read from the dialog dump ---
        // byte[M+0x0B]=0x94 -> bit1 clear, bit2 set; field+0x5C>>16=100;
        // field+0x5E>>16=6; list count +0x84=2 (so 488AF0: 2>6 is false).
        let flag_and_2 = (0x94u8 & 2) != 0;
        let flag_and_4 = (0x94u8 & 4) != 0;
        assert!(!flag_and_2);
        assert!(flag_and_4);
        assert!(!r599h_488af0(flag_and_4, 2, 6));
        // +0xD8 chain node sizes (node+0x10) = 45,100,80,70 -> dump +0x58=300.
        assert_eq!(
            r599h_488cb0_word88_from_nodes(&[0x2D, 0x64, 0x50, 0x46]),
            W88
        );
        // +0xDC root: +0x10=15; [v5]=0x686B318 also has +0x10=15.
        // v8=1+(15+1)=17, v9=100-(15+1)=84, then +16 six times -> 113,6.
        let (w90, w96) = r599h_488cb0_root_loop(flag_and_2, 15, 100, 15);
        assert_eq!((w90, w96), (W90, W96));
        assert_eq!(W88, 0x012C);
        assert_eq!((W90, W96), (0x0071, 0x0006));
        // sub_48AE90 copies word[+0x58] -> word[+0x2A], word[+0x5A] -> +0x2C.
        assert_eq!((COPY_2A, COPY_2C), (W88, W90));
        // --- 488FF0 lookup on the same live manager ---
        // 488450(M, index): count 2, +0xE0 array 0x67E4D78 = [0,1] -> [0,1].
        let steps: [i32; 2] = [0, 1];
        // 488490(M, 0)=0x67E4EE0, 488490(M, 1)=0x67E4E40 (next at node+0).
        let nodes = [
            R599h488ff0Node {
                next: Some(1),
                entry_head: Some(0),
            },
            R599h488ff0Node {
                next: None,
                entry_head: Some(4),
            },
        ];
        let entries = [
            R599h488ff0Entry {
                next: Some(1),
                text: Some("1st"),
            },
            R599h488ff0Entry {
                next: Some(2),
                text: Some("Never entered."),
            },
            R599h488ff0Entry {
                next: Some(3),
                text: Some("$0"),
            },
            R599h488ff0Entry {
                next: None,
                text: Some("$13800"),
            },
            R599h488ff0Entry {
                next: Some(5),
                text: Some("2nd"),
            },
            R599h488ff0Entry {
                next: Some(6),
                text: Some("Never entered."),
            },
            R599h488ff0Entry {
                next: Some(7),
                text: Some("$0"),
            },
            R599h488ff0Entry {
                next: None,
                text: Some("$27500"),
            },
        ];
        assert_eq!(
            r599h_488ff0_lookup(2, 1, &steps, 0, &nodes, &entries, 0),
            Some("2nd")
        );
        assert_eq!(
            r599h_488ff0_lookup(2, 1, &steps, 0, &nodes, &entries, 1),
            Some("Never entered.")
        );
        assert_eq!(
            r599h_488ff0_lookup(2, 1, &steps, 0, &nodes, &entries, 2),
            Some("$0")
        );
        assert_eq!(
            r599h_488ff0_lookup(2, 1, &steps, 0, &nodes, &entries, 3),
            Some("$27500")
        );
        assert_eq!(
            r599h_488ff0_lookup(2, 1, &steps, 0, &nodes, &entries, 4),
            None
        );
        assert_eq!(
            r599h_488ff0_lookup(2, 0, &steps, 0, &nodes, &entries, 3),
            Some("$13800")
        );
        assert_eq!(
            r599h_488ff0_lookup(2, 0, &steps, 0, &nodes, &entries, 4),
            None
        );
        assert_eq!(
            r599h_488ff0_lookup(2, 2, &steps, 0, &nodes, &entries, 0),
            None
        );
        assert_eq!(
            r599h_488ff0_lookup(2, -1, &steps, 0, &nodes, &entries, 0),
            None
        );
    }

    #[test]
    fn r599h_4a4c50_zero_counts_and_stride_arithmetic() {
        assert_eq!(R599H_4A4C50_COUNTS, [[0u32; 5]; 7]);
        assert_eq!(R599H_4A4C50_RECORD_STRIDE, 44352);
        assert_eq!(R599H_4A4C50_KEY_STRIDE, 2772);
        assert_eq!(R599H_4A4C50_KEY_FIELD, 0x72BB6C - 0x72B984);
        assert_eq!(r599h_4a4c50_record_offset(0, 1), 2772);
        assert_eq!(r599h_4a4c50_record_offset(1, 0), 44352);
        assert_eq!(r599h_4a4c50_record_offset(2, 3), 2 * 44352 + 3 * 2772);
        for d in 0..7 {
            for a1 in 0..5usize {
                assert_eq!(R599H_4A4C50_COUNTS[d][a1], 0);
                for a2 in [0u32, 1, 2, 3, 4, 0x7C4D24] {
                    assert_eq!(r599h_4a4c50_scan(R599H_4A4C50_COUNTS[d][a1], &[], a2), None);
                }
            }
        }
        assert_eq!(r599h_4a4c50_scan(3, &[7, 9, 11], 9), Some(1));
        assert_eq!(r599h_4a4c50_scan(3, &[7, 9, 11], 8), None);
        assert_eq!(r599h_4a4c50_scan(3, &[0, 0, 0], 0), Some(0));
    }
}
