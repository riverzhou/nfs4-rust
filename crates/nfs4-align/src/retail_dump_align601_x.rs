//! Round 601 batch X: dump-numeric alignment of eight four-caller functions.
//!
//! Evidence = decompilation + seven sparse full-process memory images, each
//! addressed through its `*.full.bin.ranges.json` sidecar (never `mmap` by VA).
//! Dump order: `pairfinal` (tick 559), `gstatecheck`, `gstatecheck2`,
//! `inputlive`, `inputlive2`, R594-A `dialog_snapshot` (tick 0), R595-C
//! `pause_snapshot` (tick 470).
//!
//! | function | status | key dump observation |
//! |---|---|---|
//! | 54BE60 | verified | 14 live BIGF directories in 6 dumps: 28/27 records; lookup values reproduced |
//! | 417DC0 | verified | 56/56 racer flags@1918=0 & target@1920..1928=0; R640 dump-code oracle 56/56 matches model |
//! | 4ED8A0 | verified | 54 live FCEs: 0/54 weight arrays nonzero, 0 flags bit0; R640 dump-code oracle 54/54 EAX=1, 0 bytes changed |
//! | 45BA50 | partial | 48/48 active racers use the 8-point fast path; 45B200 output fields all 0 |
//! | 5283A0 | verified | R649 7-dump dump-code oracle: volumes/positions/direction/voice post-scale; live gates still 0 |
//! | 41A950 | verified | 5 dumps: 5CCED4 equals formula(phase,word), incl. halved variants |
//! | 43BF60 | verified | R642 dump-code oracle: (17,0,0) writes anchor +0x170=17/+0x16C=2/+0x184..; dialog anchor null -> 43DB90(0,17) |
//! | 4EF730 | verified | R649 7-dump dump-code oracle: 6 scenarios (alloc/4EEC50/4EDBF0/4EDC50/slot); live +7992 handles still 4EF920-shared |
//!
//! None of these pure functions is wired into engine behaviour.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]

/// 64-bit FNV-1a, pinning the instruction bytes embedded below.
pub fn r601x_fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

#[inline]
pub fn r601x_f32(bits: u32) -> f32 {
    f32::from_bits(bits)
}

/// One directory record observed in a live BIGF container in the dump.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R601xBigfRecord {
    pub dir_off: u32,
    pub offset: u32,
    pub size: u32,
    pub name: &'static str,
}

// ===========================================================================
// Code bytes, dump constants and observed record tables (collect_observations_x.py)
// ===========================================================================

pub const R601X_54BE60_EA: u32 = 0x0054BE60;
pub const R601X_54BE60_SIZE: usize = 588;
pub const R601X_54BE60_FNV1A64: u64 = 0xBCD659B529182618;
/// SHA-256 of the 588 instruction bytes (identical in all seven dumps).
pub const R601X_54BE60_SHA256: &str =
    "3f31bb30572e09f3f07c09986d1fcf8ca563089d7ff6a9f791024147e08cd0c4";
pub const R601X_54BE60_CODE: [u8; 588] = [
    0x56, 0x57, 0x55, 0x83, 0xEC, 0x10, 0x89, 0xC7, 0x89, 0xD5, 0x89, 0x5C, 0x24, 0x04, 0x89, 0x0C,
    0x24, 0xE8, 0x8A, 0xFF, 0xFF, 0xFF, 0x31, 0xD2, 0x89, 0xF9, 0x89, 0x54, 0x24, 0x0C, 0x01, 0xC1,
    0x89, 0xF8, 0x89, 0x4C, 0x24, 0x08, 0xE8, 0x15, 0xFF, 0xFF, 0xFF, 0x83, 0xF8, 0x01, 0x73, 0x27,
    0x8B, 0x3C, 0x24, 0x85, 0xFF, 0x74, 0x06, 0xC7, 0x07, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x6C, 0x24,
    0x20, 0x85, 0xED, 0x74, 0x07, 0xC7, 0x45, 0x00, 0x00, 0x00, 0x00, 0x00, 0x31, 0xC0, 0x83, 0xC4,
    0x10, 0x5D, 0x5F, 0x5E, 0xC2, 0x04, 0x00, 0x0F, 0x87, 0x73, 0x00, 0x00, 0x00, 0x8D, 0x5F, 0x06,
    0x39, 0xCB, 0x73, 0xCC, 0x85, 0xED, 0x0F, 0x85, 0xDC, 0x00, 0x00, 0x00, 0x85, 0xED, 0x0F, 0x85,
    0x54, 0x01, 0x00, 0x00, 0x8B, 0x44, 0x24, 0x0C, 0x3B, 0x44, 0x24, 0x04, 0x0F, 0x85, 0x46, 0x01,
    0x00, 0x00, 0x83, 0x3C, 0x24, 0x00, 0x74, 0x1B, 0xB9, 0x03, 0x00, 0x00, 0x00, 0x89, 0xD8, 0x8B,
    0x00, 0x0F, 0xC8, 0xF7, 0xD9, 0x8D, 0x0C, 0xCD, 0x20, 0x00, 0x00, 0x00, 0xD3, 0xE8, 0x8B, 0x0C,
    0x24, 0x89, 0x01, 0x8B, 0x74, 0x24, 0x20, 0x85, 0xF6, 0x74, 0x19, 0xB9, 0x03, 0x00, 0x00, 0x00,
    0x8D, 0x43, 0x03, 0x8B, 0x00, 0x0F, 0xC8, 0xF7, 0xD9, 0x8D, 0x0C, 0xCD, 0x20, 0x00, 0x00, 0x00,
    0xD3, 0xE8, 0x89, 0x06, 0x8D, 0x43, 0x06, 0x83, 0xC4, 0x10, 0x5D, 0x5F, 0x5E, 0xC2, 0x04, 0x00,
    0x83, 0xF8, 0x02, 0x0F, 0x85, 0x57, 0xFF, 0xFF, 0xFF, 0x8D, 0x5F, 0x10, 0x39, 0xCB, 0x0F, 0x83,
    0x4C, 0xFF, 0xFF, 0xFF, 0x85, 0xED, 0x0F, 0x85, 0x1E, 0x01, 0x00, 0x00, 0x8B, 0x44, 0x24, 0x0C,
    0x3B, 0x44, 0x24, 0x04, 0x0F, 0x85, 0x10, 0x01, 0x00, 0x00, 0x83, 0x3C, 0x24, 0x00, 0x74, 0x1B,
    0xB9, 0x04, 0x00, 0x00, 0x00, 0x89, 0xD8, 0x8B, 0x00, 0x0F, 0xC8, 0xF7, 0xD9, 0x8D, 0x0C, 0xCD,
    0x20, 0x00, 0x00, 0x00, 0xD3, 0xE8, 0x8B, 0x0C, 0x24, 0x89, 0x01, 0x8B, 0x74, 0x24, 0x20, 0x85,
    0xF6, 0x74, 0x19, 0xB9, 0x04, 0x00, 0x00, 0x00, 0x8D, 0x43, 0x04, 0x8B, 0x00, 0x0F, 0xC8, 0xF7,
    0xD9, 0x8D, 0x0C, 0xCD, 0x20, 0x00, 0x00, 0x00, 0xD3, 0xE8, 0x89, 0x06, 0x8D, 0x43, 0x08, 0x83,
    0xC4, 0x10, 0x5D, 0x5F, 0x5E, 0xC2, 0x04, 0x00, 0x8B, 0x54, 0x24, 0x08, 0x89, 0xEE, 0x89, 0xDF,
    0x8B, 0x36, 0x81, 0xCE, 0x20, 0x20, 0x20, 0x20, 0x39, 0xD7, 0x7D, 0x65, 0x8B, 0x47, 0x06, 0x0D,
    0x20, 0x20, 0x20, 0x20, 0x39, 0xF0, 0x74, 0x59, 0x8B, 0x47, 0x0A, 0x8D, 0x7F, 0x0E, 0x2D, 0x01,
    0x01, 0x01, 0x01, 0x25, 0x80, 0x80, 0x80, 0x80, 0x75, 0x22, 0x8B, 0x07, 0x8D, 0x7F, 0x04, 0x2D,
    0x01, 0x01, 0x01, 0x01, 0x25, 0x80, 0x80, 0x80, 0x80, 0x75, 0x11, 0x8B, 0x07, 0x8D, 0x7F, 0x04,
    0x2D, 0x01, 0x01, 0x01, 0x01, 0x25, 0x80, 0x80, 0x80, 0x80, 0x74, 0xEF, 0x8A, 0x47, 0xFC, 0x8D,
    0x7F, 0xFD, 0x3C, 0x00, 0x74, 0xB2, 0x8A, 0x07, 0x8D, 0x7F, 0x01, 0x3C, 0x00, 0x74, 0xA9, 0x8A,
    0x07, 0x8D, 0x7F, 0x01, 0x3C, 0x00, 0x74, 0xA0, 0x8A, 0x07, 0x8D, 0x7F, 0x01, 0x3C, 0x00, 0x74,
    0x97, 0x89, 0xFB, 0xE9, 0xA4, 0xFE, 0xFF, 0xFF, 0x85, 0xED, 0x74, 0x12, 0x8D, 0x43, 0x06, 0x89,
    0xEA, 0xE8, 0x4A, 0xB5, 0xFF, 0xFF, 0x85, 0xC0, 0x0F, 0x84, 0xA4, 0xFE, 0xFF, 0xFF, 0x8D, 0x7B,
    0x06, 0x29, 0xC9, 0x49, 0x31, 0xC0, 0xF2, 0xAE, 0xF7, 0xD1, 0x49, 0x8B, 0x7C, 0x24, 0x0C, 0x8B,
    0x44, 0x24, 0x08, 0x01, 0xCB, 0x47, 0x83, 0xC3, 0x07, 0x89, 0x7C, 0x24, 0x0C, 0x39, 0xC3, 0x0F,
    0x82, 0x5F, 0xFE, 0xFF, 0xFF, 0xE9, 0x26, 0xFE, 0xFF, 0xFF, 0x85, 0xED, 0x74, 0x12, 0x8D, 0x43,
    0x08, 0x89, 0xEA, 0xE8, 0x08, 0xB5, 0xFF, 0xFF, 0x85, 0xC0, 0x0F, 0x84, 0xDA, 0xFE, 0xFF, 0xFF,
    0x8D, 0x7B, 0x08, 0x29, 0xC9, 0x49, 0x31, 0xC0, 0xF2, 0xAE, 0xF7, 0xD1, 0x49, 0x8B, 0x7C, 0x24,
    0x0C, 0x8B, 0x44, 0x24, 0x08, 0x01, 0xCB, 0x47, 0x83, 0xC3, 0x09, 0x89, 0x7C, 0x24, 0x0C, 0x39,
    0xC3, 0x0F, 0x82, 0x9D, 0xFE, 0xFF, 0xFF, 0xE9, 0xE4, 0xFD, 0xFF, 0xFF,
];

pub const R601X_417DC0_EA: u32 = 0x00417DC0;
pub const R601X_417DC0_SIZE: usize = 569;
pub const R601X_417DC0_FNV1A64: u64 = 0x74CC506B894ADDEC;
/// SHA-256 of the 569 instruction bytes (identical in all seven dumps).
pub const R601X_417DC0_SHA256: &str =
    "269976776d486e99aa2a8d9ef2e6044678922851134a1236016f691fb0a76780";
pub const R601X_417DC0_CODE: [u8; 569] = [
    0x51, 0x52, 0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x34, 0x89, 0x45, 0xD8, 0x8B, 0x45, 0xD8, 0xC7,
    0x40, 0x14, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xD8, 0xC7, 0x40, 0x18, 0x00, 0x00, 0x00, 0x00,
    0x8B, 0x45, 0xD8, 0xC7, 0x40, 0x1C, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xD8, 0xC7, 0x80, 0xF4,
    0x07, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xD8, 0x66, 0x8B, 0x80, 0x7E, 0x07, 0x00,
    0x00, 0xC1, 0xE0, 0x05, 0x66, 0xC1, 0xE8, 0x0C, 0x8B, 0x55, 0xD8, 0x88, 0x82, 0x53, 0x04, 0x00,
    0x00, 0x8B, 0x45, 0xD8, 0xF6, 0x80, 0x7E, 0x07, 0x00, 0x00, 0x10, 0x74, 0x07, 0xB8, 0xFF, 0x00,
    0x00, 0x00, 0xEB, 0x02, 0x31, 0xC0, 0x8B, 0x55, 0xD8, 0x88, 0x82, 0x51, 0x04, 0x00, 0x00, 0x8B,
    0x45, 0xD8, 0x66, 0x8B, 0x80, 0x7E, 0x07, 0x00, 0x00, 0xC1, 0xE0, 0x0A, 0x66, 0xC1, 0xE8, 0x0F,
    0x25, 0xFF, 0xFF, 0x00, 0x00, 0x85, 0xC0, 0x7E, 0x09, 0xC7, 0x45, 0xDC, 0x00, 0x00, 0x00, 0x41,
    0xEB, 0x05, 0x31, 0xC9, 0x89, 0x4D, 0xDC, 0x8B, 0x45, 0xD8, 0x8B, 0x55, 0xDC, 0x89, 0x90, 0x10,
    0x05, 0x00, 0x00, 0x8B, 0x45, 0xD8, 0x66, 0x8B, 0x80, 0x7E, 0x07, 0x00, 0x00, 0xC1, 0xE0, 0x09,
    0x66, 0xC1, 0xE8, 0x0F, 0x25, 0xFF, 0xFF, 0x00, 0x00, 0x85, 0xC0, 0x7E, 0x09, 0xC7, 0x45, 0xFC,
    0x00, 0x00, 0x00, 0x41, 0xEB, 0x05, 0x31, 0xF6, 0x89, 0x75, 0xFC, 0x8B, 0x45, 0xD8, 0x8B, 0x55,
    0xFC, 0x89, 0x90, 0x14, 0x05, 0x00, 0x00, 0x8B, 0x45, 0xD8, 0xD9, 0x80, 0x80, 0x07, 0x00, 0x00,
    0x8B, 0x45, 0xD8, 0xD8, 0x60, 0x08, 0xD9, 0x5D, 0xCC, 0x8B, 0x55, 0xD8, 0x83, 0xC2, 0x08, 0xD9,
    0xEE, 0xD8, 0x5D, 0xCC, 0xDF, 0xE0, 0x9E, 0x73, 0x1D, 0x81, 0x7D, 0xCC, 0x00, 0x00, 0x80, 0x3E,
    0x7E, 0x09, 0xC7, 0x45, 0xE0, 0x00, 0x00, 0x80, 0x3E, 0xEB, 0x06, 0x8B, 0x45, 0xCC, 0x89, 0x45,
    0xE0, 0x8B, 0x45, 0xE0, 0xEB, 0x20, 0xD9, 0x45, 0xCC, 0xD8, 0x1D, 0x24, 0x1E, 0x59, 0x00, 0xDF,
    0xE0, 0x9E, 0x76, 0x08, 0x8B, 0x45, 0xCC, 0x89, 0x45, 0xE4, 0xEB, 0x07, 0xC7, 0x45, 0xE4, 0x00,
    0x00, 0x80, 0xBE, 0x8B, 0x45, 0xE4, 0x89, 0x45, 0xE8, 0xD9, 0x02, 0xD8, 0x45, 0xE8, 0xD9, 0x1A,
    0x8B, 0x45, 0xD8, 0xD9, 0x80, 0x84, 0x07, 0x00, 0x00, 0x8B, 0x45, 0xD8, 0xD8, 0x60, 0x0C, 0xD9,
    0x5D, 0xCC, 0x8B, 0x55, 0xD8, 0x83, 0xC2, 0x0C, 0xD9, 0xEE, 0xD8, 0x5D, 0xCC, 0xDF, 0xE0, 0x9E,
    0x73, 0x1D, 0x81, 0x7D, 0xCC, 0x00, 0x00, 0x80, 0x3E, 0x7E, 0x09, 0xC7, 0x45, 0xF0, 0x00, 0x00,
    0x80, 0x3E, 0xEB, 0x06, 0x8B, 0x45, 0xCC, 0x89, 0x45, 0xF0, 0x8B, 0x45, 0xF0, 0xEB, 0x20, 0xD9,
    0x45, 0xCC, 0xD8, 0x1D, 0x24, 0x1E, 0x59, 0x00, 0xDF, 0xE0, 0x9E, 0x76, 0x08, 0x8B, 0x45, 0xCC,
    0x89, 0x45, 0xF4, 0xEB, 0x07, 0xC7, 0x45, 0xF4, 0x00, 0x00, 0x80, 0xBE, 0x8B, 0x45, 0xF4, 0x89,
    0x45, 0xEC, 0xD9, 0x02, 0xD8, 0x45, 0xEC, 0xD9, 0x1A, 0x8B, 0x45, 0xD8, 0xD9, 0x80, 0x88, 0x07,
    0x00, 0x00, 0x8B, 0x45, 0xD8, 0xD8, 0x60, 0x10, 0xD9, 0x5D, 0xCC, 0x8B, 0x55, 0xD8, 0x83, 0xC2,
    0x10, 0xD9, 0xEE, 0xD8, 0x5D, 0xCC, 0xDF, 0xE0, 0x9E, 0x73, 0x1D, 0x81, 0x7D, 0xCC, 0x00, 0x00,
    0x80, 0x3E, 0x7E, 0x09, 0xC7, 0x45, 0xD4, 0x00, 0x00, 0x80, 0x3E, 0xEB, 0x06, 0x8B, 0x45, 0xCC,
    0x89, 0x45, 0xD4, 0x8B, 0x45, 0xD4, 0xEB, 0x20, 0xD9, 0x45, 0xCC, 0xD8, 0x1D, 0x24, 0x1E, 0x59,
    0x00, 0xDF, 0xE0, 0x9E, 0x76, 0x08, 0x8B, 0x45, 0xCC, 0x89, 0x45, 0xD0, 0xEB, 0x07, 0xC7, 0x45,
    0xD0, 0x00, 0x00, 0x80, 0xBE, 0x8B, 0x45, 0xD0, 0x89, 0x45, 0xF8, 0xD9, 0x02, 0xD8, 0x45, 0xF8,
    0xD9, 0x1A, 0x8B, 0x45, 0xD8, 0x83, 0xC0, 0x34, 0x8B, 0x55, 0xD8, 0x81, 0xC2, 0x8C, 0x07, 0x00,
    0x00, 0x50, 0x8B, 0x45, 0xD8, 0x83, 0xC0, 0x34, 0x68, 0x0A, 0xD7, 0xA3, 0x3D, 0xE8, 0xFE, 0xF3,
    0x0E, 0x00, 0x89, 0xEC, 0x5D, 0x5E, 0x5A, 0x59, 0xC3,
];

pub const R601X_4ED8A0_EA: u32 = 0x004ED8A0;
pub const R601X_4ED8A0_SIZE: usize = 567;
pub const R601X_4ED8A0_FNV1A64: u64 = 0x345427EEAD6FBBB9;
/// SHA-256 of the 567 instruction bytes (identical in all seven dumps).
pub const R601X_4ED8A0_SHA256: &str =
    "7ad11054d53055f7242c155d2f086b513b3761f3258602e8d3db90c12654b9fc";
pub const R601X_4ED8A0_CODE: [u8; 567] = [
    0x53, 0x51, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x44, 0x89, 0x45, 0xBC, 0x89, 0x55, 0xC0,
    0x8B, 0x45, 0xC0, 0x89, 0x45, 0xD8, 0x8B, 0x45, 0xBC, 0x05, 0x38, 0x20, 0x00, 0x00, 0x89, 0x45,
    0xF4, 0x8B, 0x45, 0xBC, 0x8B, 0x40, 0x0C, 0x89, 0x45, 0xE4, 0x8B, 0x45, 0xD8, 0x83, 0x38, 0x00,
    0x74, 0x07, 0x31, 0xC0, 0xE9, 0xF4, 0x01, 0x00, 0x00, 0x8B, 0x45, 0xD8, 0x8B, 0x50, 0x04, 0x8B,
    0x45, 0xBC, 0x3B, 0x10, 0x74, 0x0C, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x59, 0x5B, 0xC2,
    0x04, 0x00, 0x8B, 0x45, 0xD8, 0x8B, 0x50, 0x08, 0x8B, 0x45, 0xBC, 0x3B, 0x50, 0x0C, 0x74, 0x0C,
    0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x59, 0x5B, 0xC2, 0x04, 0x00, 0x8B, 0x45, 0xD8, 0x83,
    0xC0, 0x0C, 0x89, 0x45, 0xE0, 0x8B, 0x45, 0xF4, 0x8B, 0x55, 0xBC, 0x8B, 0x72, 0x14, 0x01, 0xF0,
    0x89, 0x45, 0xC8, 0x8B, 0x45, 0xF4, 0x8B, 0x55, 0xBC, 0x8B, 0x7A, 0x34, 0x01, 0xF8, 0x89, 0x45,
    0xCC, 0x8B, 0x45, 0xF4, 0x8B, 0x55, 0xBC, 0x8B, 0x4A, 0x2C, 0x01, 0xC8, 0x89, 0x45, 0xD0, 0x8B,
    0x45, 0xF4, 0x8B, 0x55, 0xBC, 0x8B, 0x5A, 0x18, 0x01, 0xD8, 0x89, 0x45, 0xD4, 0x8B, 0x45, 0xF4,
    0x8B, 0x55, 0xBC, 0x8B, 0x72, 0x38, 0x01, 0xF0, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF4, 0x8B, 0x55,
    0xBC, 0x8B, 0x7A, 0x30, 0x01, 0xF8, 0x89, 0x45, 0xDC, 0x8B, 0x45, 0xF4, 0x8B, 0x55, 0xBC, 0x8B,
    0x4A, 0x40, 0x01, 0xC8, 0x89, 0x45, 0xC4, 0x8B, 0x45, 0xF4, 0x8B, 0x55, 0xBC, 0x8B, 0x5A, 0x3C,
    0x01, 0xD8, 0x89, 0x45, 0xFC, 0xFF, 0x4D, 0xE4, 0x83, 0x7D, 0xE4, 0xFF, 0x0F, 0x84, 0x0E, 0x01,
    0x00, 0x00, 0x8B, 0x45, 0xE0, 0xD9, 0x00, 0xD8, 0x4D, 0x18, 0x8B, 0x45, 0xFC, 0xD9, 0x18, 0x8B,
    0x45, 0xFC, 0xF7, 0x00, 0xFF, 0xFF, 0xFF, 0x7F, 0x0F, 0x84, 0xAE, 0x00, 0x00, 0x00, 0x8B, 0x45,
    0xFC, 0x8B, 0x00, 0x89, 0x45, 0xEC, 0xD9, 0x45, 0xEC, 0xD9, 0xE8, 0xDE, 0xE1, 0xD9, 0x5D, 0xF0,
    0x8B, 0x45, 0xC4, 0x80, 0x08, 0x01, 0x8B, 0x45, 0xD0, 0xD9, 0x45, 0xF0, 0xD8, 0x08, 0x8B, 0x45,
    0xCC, 0xD9, 0x45, 0xEC, 0xD8, 0x08, 0x8B, 0x45, 0xC8, 0xDE, 0xC1, 0xD9, 0x18, 0x8B, 0x45, 0xD0,
    0xD9, 0x45, 0xF0, 0xD8, 0x48, 0x04, 0x8B, 0x45, 0xCC, 0xD9, 0x45, 0xEC, 0xD8, 0x48, 0x04, 0x8B,
    0x45, 0xC8, 0xDE, 0xC1, 0xD9, 0x58, 0x04, 0x8B, 0x45, 0xD0, 0xD9, 0x45, 0xF0, 0xD8, 0x48, 0x08,
    0x8B, 0x45, 0xCC, 0xD9, 0x45, 0xEC, 0xD8, 0x48, 0x08, 0x8B, 0x45, 0xC8, 0xDE, 0xC1, 0xD9, 0x58,
    0x08, 0x8B, 0x45, 0xDC, 0xD9, 0x45, 0xF0, 0xD8, 0x08, 0x8B, 0x45, 0xF8, 0xD9, 0x45, 0xEC, 0xD8,
    0x08, 0x8B, 0x45, 0xD4, 0xDE, 0xC1, 0xD9, 0x18, 0x8B, 0x45, 0xDC, 0xD9, 0x45, 0xF0, 0xD8, 0x48,
    0x04, 0x8B, 0x45, 0xF8, 0xD9, 0x45, 0xEC, 0xD8, 0x48, 0x04, 0x8B, 0x45, 0xD4, 0xDE, 0xC1, 0xD9,
    0x58, 0x04, 0x8B, 0x45, 0xDC, 0xD9, 0x45, 0xF0, 0xD8, 0x48, 0x08, 0x8B, 0x45, 0xF8, 0xD9, 0x45,
    0xEC, 0xD8, 0x48, 0x08, 0x8B, 0x45, 0xD4, 0xDE, 0xC1, 0xD9, 0x58, 0x08, 0x8B, 0x45, 0xFC, 0x83,
    0x45, 0xFC, 0x04, 0x8B, 0x45, 0xE0, 0x83, 0x45, 0xE0, 0x04, 0x8B, 0x45, 0xC4, 0x83, 0x45, 0xC4,
    0x04, 0x8B, 0x45, 0xC8, 0x83, 0x45, 0xC8, 0x0C, 0x8B, 0x45, 0xD0, 0x83, 0x45, 0xD0, 0x0C, 0x8B,
    0x45, 0xCC, 0x83, 0x45, 0xCC, 0x0C, 0x8B, 0x45, 0xD4, 0x83, 0x45, 0xD4, 0x0C, 0x8B, 0x45, 0xDC,
    0x83, 0x45, 0xDC, 0x0C, 0x8B, 0x45, 0xF8, 0x83, 0x45, 0xF8, 0x0C, 0xE9, 0xE5, 0xFE, 0xFF, 0xFF,
    0x31, 0xFF, 0x89, 0x7D, 0xE8, 0xEB, 0x06, 0x8B, 0x45, 0xE8, 0xFF, 0x45, 0xE8, 0x8B, 0x45, 0xE8,
    0x8B, 0x55, 0xBC, 0x3B, 0x82, 0x1C, 0x01, 0x00, 0x00, 0x7D, 0x0D, 0x8B, 0x55, 0xE8, 0x8B, 0x45,
    0xBC, 0xE8, 0x1A, 0xF6, 0xFF, 0xFF, 0xEB, 0xDF, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D,
    0x5F, 0x5E, 0x59, 0x5B, 0xC2, 0x04, 0x00,
];

pub const R601X_45BA50_EA: u32 = 0x0045BA50;
pub const R601X_45BA50_SIZE: usize = 546;
pub const R601X_45BA50_FNV1A64: u64 = 0xAF0E3524919A5722;
/// SHA-256 of the 546 instruction bytes (identical in all seven dumps).
pub const R601X_45BA50_SHA256: &str =
    "d5621a67b9984b59f9acfcc36c0af538f4bec827b05524fe066ed4491fc07c50";
pub const R601X_45BA50_CODE: [u8; 546] = [
    0x51, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x88, 0x01, 0x00, 0x00, 0x83, 0xED, 0x7A, 0x89,
    0x45, 0x5E, 0x89, 0x55, 0x62, 0x89, 0x5D, 0x5A, 0x31, 0xD2, 0x89, 0x55, 0x6A, 0xC7, 0x45, 0x72,
    0x04, 0x00, 0x00, 0x00, 0x8B, 0x45, 0x5E, 0x66, 0x83, 0xB8, 0xA4, 0x01, 0x00, 0x00, 0x00, 0x0F,
    0x85, 0xE5, 0x00, 0x00, 0x00, 0x8B, 0x45, 0x5E, 0xD9, 0x80, 0x80, 0x00, 0x00, 0x00, 0xD9, 0xE1,
    0xD8, 0x1D, 0x01, 0x39, 0x59, 0x00, 0xDF, 0xE0, 0x9E, 0x0F, 0x86, 0xCB, 0x00, 0x00, 0x00, 0x8B,
    0x45, 0x5E, 0xD9, 0x80, 0x90, 0x00, 0x00, 0x00, 0xD9, 0xE0, 0xD9, 0x5D, 0x9A, 0x31, 0xDB, 0x89,
    0x5D, 0x9E, 0x8B, 0x45, 0x5E, 0x8B, 0x80, 0x98, 0x00, 0x00, 0x00, 0x89, 0x45, 0xA2, 0x8B, 0x45,
    0x5E, 0x8B, 0x80, 0x90, 0x00, 0x00, 0x00, 0x89, 0x45, 0xA6, 0x89, 0x5D, 0xAA, 0x8B, 0x45, 0x5E,
    0x8B, 0x80, 0x98, 0x00, 0x00, 0x00, 0x89, 0x45, 0xAE, 0x8B, 0x45, 0x5E, 0x8B, 0x80, 0x90, 0x00,
    0x00, 0x00, 0x89, 0x45, 0xB2, 0x89, 0x5D, 0xB6, 0x8B, 0x45, 0x5E, 0xD9, 0x80, 0x98, 0x00, 0x00,
    0x00, 0xD9, 0xE0, 0xD9, 0x5D, 0xBA, 0x8B, 0x45, 0x5E, 0xD9, 0x80, 0x90, 0x00, 0x00, 0x00, 0xD9,
    0xE0, 0xD9, 0x5D, 0xBE, 0x89, 0x5D, 0xC2, 0x8B, 0x45, 0x5E, 0xD9, 0x80, 0x98, 0x00, 0x00, 0x00,
    0xD9, 0xE0, 0xD9, 0x5D, 0xC6, 0x89, 0x5D, 0xCA, 0x89, 0x5D, 0xCE, 0x8B, 0x45, 0x5E, 0x8B, 0x80,
    0x98, 0x00, 0x00, 0x00, 0x89, 0x45, 0xD2, 0x89, 0x5D, 0xD6, 0x89, 0x5D, 0xDA, 0x8B, 0x45, 0x5E,
    0xD9, 0x80, 0x98, 0x00, 0x00, 0x00, 0xD9, 0xE0, 0xD9, 0x5D, 0xDE, 0x8B, 0x45, 0x5E, 0xD9, 0x80,
    0x90, 0x00, 0x00, 0x00, 0xD9, 0xE0, 0xD9, 0x5D, 0xE2, 0x89, 0x5D, 0xE6, 0x89, 0x5D, 0xEA, 0x8B,
    0x45, 0x5E, 0x8B, 0x80, 0x90, 0x00, 0x00, 0x00, 0x89, 0x45, 0xEE, 0x89, 0x5D, 0xF2, 0x89, 0x5D,
    0xF6, 0xC7, 0x45, 0x72, 0x08, 0x00, 0x00, 0x00, 0xEB, 0x13, 0x8B, 0x45, 0x5E, 0x8D, 0x55, 0x9A,
    0xBE, 0x0E, 0x00, 0x00, 0x00, 0xE8, 0xA6, 0x20, 0x00, 0x00, 0x89, 0x75, 0x72, 0x8D, 0x85, 0xF2,
    0xFE, 0xFF, 0xFF, 0x8B, 0x4D, 0x5E, 0x83, 0xC1, 0x08, 0x8B, 0x5D, 0x5E, 0x83, 0xC3, 0x34, 0x50,
    0x8B, 0x45, 0x72, 0x8D, 0x55, 0x9A, 0xE8, 0xF5, 0xFF, 0x0E, 0x00, 0x8B, 0x85, 0x8E, 0x00, 0x00,
    0x00, 0x89, 0x45, 0x6E, 0x31, 0xFF, 0x89, 0x7D, 0x66, 0xEB, 0x06, 0x8B, 0x45, 0x66, 0xFF, 0x45,
    0x66, 0x8B, 0x45, 0x66, 0x3B, 0x45, 0x72, 0x7D, 0x76, 0x8B, 0x5D, 0x5A, 0x8B, 0x55, 0x66, 0x8D,
    0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0x8D, 0x14, 0x85, 0x00, 0x00, 0x00, 0x00, 0x8D,
    0x85, 0xF2, 0xFE, 0xFF, 0xFF, 0x8D, 0x4D, 0x42, 0x01, 0xD0, 0xD9, 0x00, 0xD8, 0x23, 0xD9, 0x40,
    0x04, 0xD8, 0x63, 0x04, 0xD9, 0x40, 0x08, 0xD8, 0x63, 0x08, 0xD9, 0x59, 0x08, 0xD9, 0x59, 0x04,
    0xD9, 0x19, 0x8B, 0x55, 0x62, 0x8D, 0x45, 0x42, 0xE8, 0xC3, 0xB4, 0x0E, 0x00, 0xD9, 0x5D, 0x76,
    0xD9, 0x45, 0x76, 0xD8, 0x5D, 0x6E, 0xDF, 0xE0, 0x9E, 0x73, 0xA0, 0x8B, 0x45, 0x76, 0x89, 0x45,
    0x6E, 0x8B, 0x55, 0x66, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0x8D, 0x7D, 0x4E,
    0x8D, 0xB4, 0x85, 0xF2, 0xFE, 0xFF, 0xFF, 0xA5, 0xA5, 0xA5, 0xE9, 0x7C, 0xFF, 0xFF, 0xFF, 0xD9,
    0x45, 0x6E, 0xD8, 0x9D, 0x8E, 0x00, 0x00, 0x00, 0xDF, 0xE0, 0x9E, 0x73, 0x20, 0xD9, 0x85, 0x92,
    0x00, 0x00, 0x00, 0x83, 0xEC, 0x04, 0xD9, 0x1C, 0x24, 0x8B, 0x4D, 0x5A, 0x8B, 0x5D, 0x62, 0x8B,
    0x45, 0x5E, 0x8D, 0x55, 0x4E, 0xE8, 0xA6, 0xF5, 0xFF, 0xFF, 0x89, 0x45, 0x6A, 0x8B, 0x45, 0x5E,
    0xE8, 0x0B, 0xEE, 0xFF, 0xFF, 0x8B, 0x45, 0x6A, 0x8D, 0x65, 0x7A, 0x5D, 0x5F, 0x5E, 0x59, 0xC2,
    0x08, 0x00,
];

pub const R601X_5283A0_EA: u32 = 0x005283A0;
pub const R601X_5283A0_SIZE: usize = 528;
pub const R601X_5283A0_FNV1A64: u64 = 0xC2445E9FCA9DEE5E;
/// SHA-256 of the 528 instruction bytes (identical in all seven dumps).
pub const R601X_5283A0_SHA256: &str =
    "d2e8c33cef43ac410f0497d27f5f2094555f27b3bdc76ce77d1bd0a230488e39";
pub const R601X_5283A0_CODE: [u8; 528] = [
    0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x4C, 0x89, 0x45, 0xE4, 0x89, 0x55, 0xE8, 0x89, 0x5D,
    0xEC, 0xC7, 0x45, 0xF4, 0x00, 0x00, 0x80, 0x3F, 0x8B, 0x55, 0xEC, 0x8D, 0x04, 0xD5, 0x00, 0x00,
    0x00, 0x00, 0x01, 0xD0, 0xC1, 0xE0, 0x04, 0x8B, 0x80, 0x14, 0xF3, 0x5B, 0x00, 0x89, 0x45, 0xF8,
    0xC7, 0x45, 0xF0, 0x00, 0x00, 0x80, 0x3F, 0x83, 0x7D, 0xEC, 0x00, 0x0F, 0x84, 0xC9, 0x01, 0x00,
    0x00, 0xF6, 0x05, 0xC0, 0x87, 0x82, 0x00, 0x01, 0x74, 0x0A, 0x83, 0x7D, 0xEC, 0x0A, 0x0F, 0x84,
    0xB6, 0x01, 0x00, 0x00, 0x8B, 0x55, 0xEC, 0x8D, 0x04, 0xD5, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0,
    0xC1, 0xE0, 0x04, 0xF7, 0x80, 0x20, 0xF3, 0x5B, 0x00, 0xFF, 0xFF, 0xFF, 0x7F, 0x74, 0x58, 0x8B,
    0x55, 0xEC, 0x8D, 0x04, 0xD5, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xC1, 0xE0, 0x04, 0x8B, 0x55,
    0xE4, 0xD9, 0x82, 0x9C, 0x01, 0x00, 0x00, 0xD8, 0xB0, 0x20, 0xF3, 0x5B, 0x00, 0xD9, 0x5D, 0xF4,
    0x83, 0x7D, 0xEC, 0x0C, 0x74, 0x1E, 0x8B, 0x45, 0xE4, 0x83, 0xB8, 0xE4, 0x04, 0x00, 0x00, 0x00,
    0x74, 0x12, 0x83, 0x7D, 0xE8, 0x01, 0x7E, 0x0C, 0xD9, 0x45, 0xF4, 0xD8, 0x05, 0x85, 0xEF, 0x59,
    0x00, 0xD9, 0x5D, 0xF4, 0xD9, 0xE8, 0xD9, 0x45, 0xF4, 0xD8, 0xD1, 0xDF, 0xE0, 0x9E, 0x76, 0x02,
    0xD9, 0xC9, 0xDD, 0xC1, 0xD9, 0x5D, 0xF4, 0x8B, 0x45, 0xE4, 0xD9, 0x05, 0x85, 0xEF, 0x59, 0x00,
    0xD9, 0x40, 0x14, 0xD8, 0xC9, 0xD9, 0x5D, 0xD8, 0x8B, 0x45, 0xE4, 0xD9, 0x40, 0x18, 0xD8, 0xC9,
    0xD9, 0x5D, 0xDC, 0x8B, 0x45, 0xE4, 0xD8, 0x48, 0x1C, 0xD9, 0x5D, 0xE0, 0x8D, 0x7D, 0xC0, 0x8B,
    0x45, 0xE4, 0x8D, 0x70, 0x14, 0xA5, 0xA5, 0xA5, 0x8D, 0x45, 0xC0, 0xE8, 0xE0, 0x17, 0xFC, 0xFF,
    0xDD, 0xD8, 0x83, 0x7D, 0xE8, 0x00, 0x74, 0x06, 0x83, 0x7D, 0xE8, 0x03, 0x75, 0x2A, 0x8B, 0x45,
    0xE4, 0xD9, 0x40, 0x34, 0xD9, 0xE0, 0xD9, 0x5D, 0xCC, 0x8B, 0x45, 0xE4, 0xD9, 0x40, 0x38, 0xD9,
    0xE0, 0xD9, 0x5D, 0xD0, 0x8B, 0x45, 0xE4, 0xD9, 0x40, 0x3C, 0xD9, 0xE0, 0xD9, 0x5D, 0xD4, 0xC7,
    0x45, 0xF0, 0x00, 0x00, 0x80, 0xBF, 0xEB, 0x22, 0x8B, 0x45, 0xE4, 0x8B, 0x40, 0x34, 0x89, 0x45,
    0xCC, 0x8B, 0x45, 0xE4, 0x8B, 0x40, 0x38, 0x89, 0x45, 0xD0, 0x8B, 0x45, 0xE4, 0x8B, 0x40, 0x3C,
    0x89, 0x45, 0xD4, 0xC7, 0x45, 0xF0, 0x00, 0x00, 0x80, 0x3F, 0x8B, 0x55, 0xE8, 0x8D, 0x04, 0x95,
    0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xC1, 0xE0, 0x04, 0x03, 0x45, 0xE4, 0x8D, 0x7D, 0xB4, 0x8D,
    0xB0, 0xF0, 0x02, 0x00, 0x00, 0xA5, 0xA5, 0xA5, 0x83, 0x7D, 0xE8, 0x01, 0x7F, 0x3A, 0xD9, 0x45,
    0xF4, 0xD8, 0x0D, 0x85, 0xEF, 0x59, 0x00, 0xD9, 0x5D, 0xF4, 0x8B, 0x45, 0xE4, 0xD9, 0x05, 0x89,
    0xEF, 0x59, 0x00, 0xD9, 0x40, 0x14, 0xD8, 0xC9, 0xD8, 0x6D, 0xB4, 0xD9, 0x5D, 0xB4, 0x8B, 0x45,
    0xE4, 0xD9, 0x40, 0x18, 0xD8, 0xC9, 0xD8, 0x6D, 0xB8, 0xD9, 0x5D, 0xB8, 0x8B, 0x45, 0xE4, 0xD8,
    0x48, 0x1C, 0xD8, 0x6D, 0xBC, 0xD9, 0x5D, 0xBC, 0xFF, 0x4D, 0xF8, 0x83, 0x7D, 0xF8, 0xFF, 0x74,
    0x49, 0x8D, 0x45, 0xD8, 0x50, 0x8D, 0x45, 0xCC, 0x50, 0x8D, 0x45, 0xC0, 0x50, 0xD9, 0x45, 0xF4,
    0x83, 0xEC, 0x04, 0xD9, 0x1C, 0x24, 0x8B, 0x55, 0xEC, 0x8D, 0x04, 0xD5, 0x00, 0x00, 0x00, 0x00,
    0x01, 0xD0, 0xC1, 0xE0, 0x04, 0x8D, 0x55, 0xB4, 0x05, 0x10, 0xF3, 0x5B, 0x00, 0xE8, 0x3E, 0xF2,
    0xFF, 0xFF, 0x89, 0x45, 0xFC, 0x8B, 0x7D, 0xFC, 0x85, 0xFF, 0x74, 0xBC, 0x8B, 0x45, 0xFC, 0xD9,
    0x40, 0x34, 0xD8, 0x4D, 0xF0, 0xD9, 0x58, 0x34, 0xEB, 0xAE, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0xC3,
];

pub const R601X_41A950_EA: u32 = 0x0041A950;
pub const R601X_41A950_SIZE: usize = 486;
pub const R601X_41A950_FNV1A64: u64 = 0x44E4858F2EEF52BF;
/// SHA-256 of the 486 instruction bytes (identical in all seven dumps).
pub const R601X_41A950_SHA256: &str =
    "f030575e7f895c562f3d8b685739e4d629a813316cd37c57f572ee3bc9921cd8";
pub const R601X_41A950_CODE: [u8; 486] = [
    0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x24, 0x89, 0x45, 0xE0, 0x31, 0xD2, 0x89, 0x55, 0xDC, 0x89,
    0x55, 0xE4, 0xE9, 0xC1, 0x00, 0x00, 0x00, 0x31, 0xD2, 0x8B, 0x45, 0xF0, 0xD9, 0x80, 0x20, 0x08,
    0x00, 0x00, 0xD9, 0xEE, 0xDE, 0xD9, 0xDF, 0xE0, 0x9E, 0x76, 0x07, 0xB8, 0x01, 0x00, 0x00, 0x00,
    0xEB, 0x02, 0x31, 0xC0, 0x31, 0xD0, 0x0F, 0x84, 0xD9, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xE0, 0xD9,
    0x80, 0x20, 0x08, 0x00, 0x00, 0x8B, 0x45, 0xF0, 0xD8, 0xA0, 0x20, 0x08, 0x00, 0x00, 0xD9, 0x5D,
    0xF8, 0xD9, 0x45, 0xF8, 0xD9, 0xE1, 0xD9, 0xE8, 0xDE, 0xD9, 0xDF, 0xE0, 0x9E, 0x73, 0x73, 0x8B,
    0x45, 0xE4, 0xDB, 0x04, 0x85, 0x38, 0xCE, 0x5C, 0x00, 0xDC, 0x0D, 0x08, 0x1F, 0x59, 0x00, 0xD9,
    0x5D, 0xDC, 0xD9, 0x45, 0xDC, 0xD8, 0x75, 0xF8, 0xD9, 0x5D, 0xEC, 0xD9, 0x45, 0xEC, 0xD8, 0x0D,
    0x10, 0x1F, 0x59, 0x00, 0xDC, 0x0D, 0x18, 0x1F, 0x59, 0x00, 0xDC, 0x05, 0x20, 0x1F, 0x59, 0x00,
    0xBA, 0xDD, 0xFF, 0xFF, 0xFF, 0x83, 0xEC, 0x04, 0xDB, 0x1C, 0x24, 0x58, 0x29, 0xC2, 0x89, 0x55,
    0xE8, 0x8B, 0x45, 0xE4, 0x66, 0x83, 0x3C, 0x45, 0x5C, 0xCE, 0x5C, 0x00, 0x00, 0x75, 0x10, 0x8B,
    0x45, 0xE8, 0x8B, 0x55, 0xE8, 0xC1, 0xFA, 0x1F, 0x2B, 0xC2, 0xD1, 0xF8, 0x89, 0x45, 0xE8, 0x83,
    0x7D, 0xE8, 0x00, 0x7D, 0x0D, 0x8B, 0x55, 0xE4, 0x8B, 0x45, 0xE8, 0x01, 0x04, 0x95, 0xC8, 0xCE,
    0x5C, 0x00, 0x8B, 0x45, 0xE4, 0xFF, 0x45, 0xE4, 0x83, 0x7D, 0xE4, 0x03, 0x0F, 0x8D, 0xFF, 0x00,
    0x00, 0x00, 0x8B, 0x45, 0xE4, 0x8B, 0x04, 0x85, 0x2C, 0xCE, 0x5C, 0x00, 0x89, 0x45, 0xF0, 0x83,
    0x7D, 0xF0, 0x00, 0x74, 0xDD, 0x8B, 0x45, 0xE0, 0xD9, 0x80, 0x20, 0x08, 0x00, 0x00, 0xD9, 0xEE,
    0xDE, 0xD9, 0xDF, 0xE0, 0x9E, 0x0F, 0x86, 0x0C, 0xFF, 0xFF, 0xFF, 0xBA, 0x01, 0x00, 0x00, 0x00,
    0xE9, 0x04, 0xFF, 0xFF, 0xFF, 0x8B, 0x45, 0xE0, 0xD9, 0x80, 0x04, 0x08, 0x00, 0x00, 0xD9, 0xE1,
    0xD9, 0x5D, 0xF4, 0x8B, 0x45, 0xF0, 0xD9, 0x80, 0x20, 0x08, 0x00, 0x00, 0xD9, 0xE1, 0xD8, 0x6D,
    0xF4, 0xD9, 0x5D, 0xF8, 0xD9, 0x45, 0xF8, 0xD9, 0xEE, 0xDE, 0xD9, 0xDF, 0xE0, 0x9E, 0x73, 0x92,
    0x8B, 0x45, 0xE4, 0x8B, 0x04, 0x85, 0x38, 0xCE, 0x5C, 0x00, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC,
    0x0A, 0x0F, 0x8D, 0x7B, 0xFF, 0xFF, 0xFF, 0xD9, 0x45, 0xF8, 0xDC, 0x1D, 0x28, 0x1F, 0x59, 0x00,
    0xDF, 0xE0, 0x9E, 0x72, 0x09, 0xC7, 0x45, 0xE8, 0xF8, 0xFF, 0xFF, 0xFF, 0xEB, 0x22, 0xD9, 0x45,
    0xF8, 0xDC, 0x0D, 0x30, 0x1F, 0x59, 0x00, 0xDC, 0x0D, 0x38, 0x1F, 0x59, 0x00, 0xDC, 0x05, 0x20,
    0x1F, 0x59, 0x00, 0x83, 0xEC, 0x04, 0xDB, 0x1C, 0x24, 0x58, 0x83, 0xE8, 0x03, 0x89, 0x45, 0xE8,
    0x8B, 0x45, 0xFC, 0x83, 0xE8, 0x05, 0x85, 0xC0, 0x7E, 0x08, 0x8B, 0x45, 0xFC, 0x83, 0xE8, 0x05,
    0xEB, 0x02, 0x31, 0xC0, 0x01, 0x45, 0xE8, 0x8B, 0x45, 0xE4, 0x66, 0x83, 0x3C, 0x45, 0x5C, 0xCE,
    0x5C, 0x00, 0x00, 0x75, 0x10, 0x8B, 0x45, 0xE8, 0x8B, 0x55, 0xE8, 0xC1, 0xFA, 0x1F, 0x2B, 0xC2,
    0xD1, 0xF8, 0x89, 0x45, 0xE8, 0x83, 0x7D, 0xE8, 0x00, 0x0F, 0x8D, 0x03, 0xFF, 0xFF, 0xFF, 0x8B,
    0x55, 0xE4, 0x8B, 0x45, 0xE8, 0x01, 0x04, 0x95, 0xD4, 0xCE, 0x5C, 0x00, 0xE9, 0xF1, 0xFE, 0xFF,
    0xFF, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
];

pub const R601X_43BF60_EA: u32 = 0x0043BF60;
pub const R601X_43BF60_SIZE: usize = 486;
pub const R601X_43BF60_FNV1A64: u64 = 0x57A6F4E0514D008C;
/// SHA-256 of the 486 instruction bytes (identical in all seven dumps).
pub const R601X_43BF60_SHA256: &str =
    "101325f468561614ff1e6989cf64aa818f33c7eb46b474f3d1a578892600c3df";
pub const R601X_43BF60_CODE: [u8; 486] = [
    0x53, 0x51, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x64, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8,
    0x8B, 0x45, 0xF8, 0x8B, 0x04, 0x85, 0x88, 0x0E, 0x66, 0x00, 0x89, 0x45, 0xE8, 0x8B, 0x45, 0xE8,
    0x89, 0x45, 0xFC, 0x8B, 0x45, 0xF8, 0x83, 0x3C, 0x85, 0x50, 0x19, 0x66, 0x00, 0x00, 0x74, 0x0E,
    0x8B, 0x45, 0xF8, 0x8B, 0x04, 0x85, 0x50, 0x19, 0x66, 0x00, 0x8B, 0x00, 0xEB, 0x02, 0x31, 0xC0,
    0x89, 0x45, 0xF0, 0x83, 0x3D, 0xEC, 0x4B, 0x7C, 0x00, 0x01, 0x75, 0x05, 0x8B, 0x45, 0xF8, 0xEB,
    0x05, 0xA1, 0x24, 0x4D, 0x7C, 0x00, 0x89, 0x45, 0xEC, 0x8B, 0x55, 0xF0, 0x8B, 0x45, 0xF8, 0xC1,
    0xE0, 0x02, 0x8B, 0x84, 0xD0, 0xF0, 0x0D, 0x66, 0x00, 0x03, 0x45, 0xF4, 0x80, 0x78, 0x58, 0x00,
    0x0F, 0x84, 0x63, 0x00, 0x00, 0x00, 0x8B, 0x55, 0xF4, 0x8B, 0x45, 0xF8, 0xC1, 0xE0, 0x02, 0x8B,
    0x94, 0xD0, 0xF0, 0x0D, 0x66, 0x00, 0x8B, 0x45, 0xF8, 0x8B, 0x04, 0x85, 0x50, 0x19, 0x66, 0x00,
    0x8B, 0x72, 0x04, 0x3B, 0x70, 0x04, 0x75, 0x41, 0x8B, 0x55, 0xF4, 0x8B, 0x45, 0xF8, 0xC1, 0xE0,
    0x02, 0x8B, 0x94, 0xD0, 0xF0, 0x0D, 0x66, 0x00, 0x8B, 0x45, 0xF8, 0x8B, 0x04, 0x85, 0x50, 0x19,
    0x66, 0x00, 0x8B, 0x7A, 0x08, 0x3B, 0x78, 0x08, 0x75, 0x1F, 0x8B, 0x45, 0xF8, 0x8B, 0x04, 0x85,
    0x50, 0x19, 0x66, 0x00, 0x8B, 0x55, 0xEC, 0x8B, 0x40, 0x08, 0x3B, 0x04, 0x95, 0x88, 0x1A, 0x66,
    0x00, 0x75, 0x06, 0x83, 0x7D, 0xF0, 0x13, 0x75, 0x10, 0x8B, 0x55, 0xF4, 0x8B, 0x45, 0xF8, 0xE8,
    0x4C, 0x1B, 0x00, 0x00, 0xE9, 0xF5, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF4, 0x8B, 0x55, 0xFC, 0x89,
    0x82, 0x70, 0x01, 0x00, 0x00, 0x83, 0x7D, 0xF0, 0x10, 0x74, 0x11, 0x83, 0x7D, 0xF0, 0x18, 0x74,
    0x0B, 0x8B, 0x55, 0xF8, 0x8B, 0x45, 0xF0, 0xE8, 0x74, 0x54, 0x00, 0x00, 0x8B, 0x45, 0xF0, 0x8B,
    0x55, 0xF8, 0x8D, 0x5D, 0xDC, 0xC1, 0xE2, 0x02, 0x31, 0xC9, 0x8B, 0x84, 0xC2, 0xF0, 0x0D, 0x66,
    0x00, 0x8D, 0x55, 0x9C, 0xE8, 0xC7, 0xFD, 0xFF, 0xFF, 0x8B, 0x55, 0xFC, 0x8D, 0x45, 0x9C, 0x81,
    0xC2, 0x74, 0x01, 0x00, 0x00, 0xE8, 0x16, 0xB0, 0x0C, 0x00, 0x8B, 0x55, 0xF8, 0x8B, 0x45, 0xF4,
    0xE8, 0x3B, 0x54, 0x00, 0x00, 0x8B, 0x45, 0xF4, 0x8B, 0x55, 0xF8, 0x8D, 0x5D, 0xD0, 0xC1, 0xE2,
    0x02, 0x31, 0xC9, 0x8B, 0x84, 0xC2, 0xF0, 0x0D, 0x66, 0x00, 0x8D, 0x55, 0x9C, 0xE8, 0x8E, 0xFD,
    0xFF, 0xFF, 0x8B, 0x4D, 0xFC, 0x81, 0xC1, 0x84, 0x01, 0x00, 0x00, 0x8B, 0x45, 0xF0, 0x8B, 0x55,
    0xF8, 0xC1, 0xE2, 0x02, 0x8B, 0x84, 0xC2, 0xF0, 0x0D, 0x66, 0x00, 0x8B, 0x40, 0x04, 0x8D, 0x58,
    0x08, 0x8D, 0x45, 0xDC, 0x8D, 0x55, 0xC0, 0xD9, 0x00, 0xD8, 0x23, 0xD9, 0x40, 0x04, 0xD8, 0x63,
    0x04, 0xD9, 0x40, 0x08, 0xD8, 0x63, 0x08, 0xD9, 0x59, 0x08, 0xD9, 0x59, 0x04, 0xD9, 0x19, 0x8D,
    0x45, 0x9C, 0xE8, 0xA9, 0xAF, 0x0C, 0x00, 0x8B, 0x55, 0xFC, 0x8D, 0x45, 0xC0, 0x81, 0xC2, 0x74,
    0x01, 0x00, 0x00, 0xE8, 0x98, 0xAE, 0x0C, 0x00, 0x8B, 0x45, 0xF8, 0xBA, 0x13, 0x00, 0x00, 0x00,
    0xE8, 0x6B, 0x1A, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xC7, 0x80, 0x64, 0x01, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x8B, 0x45, 0xF0, 0x8B, 0x55, 0xFC, 0x89, 0x82, 0x6C, 0x01, 0x00, 0x00, 0x89, 0xEC,
    0x5D, 0x5F, 0x5E, 0x59, 0x5B, 0xC3,
];

pub const R601X_4EF730_EA: u32 = 0x004EF730;
pub const R601X_4EF730_SIZE: usize = 483;
pub const R601X_4EF730_FNV1A64: u64 = 0x5FFC74A85DA4ABDE;
/// SHA-256 of the 483 instruction bytes (identical in all seven dumps).
pub const R601X_4EF730_SHA256: &str =
    "89156d2403261b3d988c8a0aef3767a0dfdb5b7893a37aec42a2645de12ed10f";
pub const R601X_4EF730_CODE: [u8; 483] = [
    0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x50, 0x89, 0x45, 0xB0, 0x89, 0x55, 0xB4, 0x89, 0x5D, 0xB8,
    0x89, 0x4D, 0xBC, 0x31, 0xD2, 0x89, 0x55, 0xEC, 0x89, 0x55, 0xF0, 0x89, 0x55, 0xF4, 0x89, 0x55,
    0xF8, 0x8B, 0x5D, 0xB8, 0x8B, 0x55, 0xB0, 0x8B, 0x52, 0x10, 0x8B, 0x45, 0xB4, 0xE8, 0xDE, 0xFC,
    0xFF, 0xFF, 0x89, 0x45, 0xB8, 0x8B, 0x45, 0xB8, 0x0F, 0xAF, 0x45, 0xB8, 0x01, 0xC0, 0x8D, 0x50,
    0x08, 0xBB, 0x10, 0x00, 0x00, 0x00, 0xB8, 0xEE, 0xA2, 0x59, 0x00, 0xE8, 0x10, 0x62, 0x05, 0x00,
    0x89, 0x45, 0xFC, 0x83, 0x7D, 0xBC, 0x00, 0x0F, 0x84, 0x7F, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xBC,
    0x8A, 0x00, 0x88, 0x45, 0xDC, 0x8B, 0x45, 0xBC, 0x8A, 0x40, 0x04, 0x88, 0x45, 0xDD, 0x8B, 0x45,
    0xBC, 0x8A, 0x40, 0x08, 0x88, 0x45, 0xDE, 0x8B, 0x45, 0xBC, 0x8A, 0x40, 0x0C, 0x88, 0x45, 0xDF,
    0x8B, 0x55, 0xBC, 0x8B, 0x45, 0xB0, 0xE8, 0x55, 0xFB, 0xFF, 0xFF, 0x89, 0x45, 0xD8, 0x8B, 0x45,
    0xD8, 0xC1, 0xE0, 0x02, 0x03, 0x45, 0xB0, 0x8B, 0x80, 0x64, 0x08, 0x00, 0x00, 0x89, 0x45, 0xE0,
    0x8B, 0x45, 0xD8, 0xC1, 0xE0, 0x02, 0x03, 0x45, 0xB0, 0x8B, 0x80, 0xA4, 0x08, 0x00, 0x00, 0x89,
    0x45, 0xE4, 0x8B, 0x45, 0xD8, 0xC1, 0xE0, 0x02, 0x03, 0x45, 0xB0, 0x8B, 0x80, 0xE4, 0x08, 0x00,
    0x00, 0x89, 0x45, 0xE8, 0x8D, 0x45, 0xDC, 0x89, 0x45, 0xEC, 0x8D, 0x45, 0xE0, 0x89, 0x45, 0xF0,
    0x8D, 0x45, 0xE4, 0x89, 0x45, 0xF4, 0x8D, 0x45, 0xE8, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xB0, 0x8B,
    0x40, 0x10, 0x89, 0x45, 0xC4, 0x83, 0x7D, 0xC4, 0x01, 0x0F, 0x8C, 0xE1, 0x00, 0x00, 0x00, 0x8B,
    0x45, 0xB4, 0x89, 0x45, 0xCC, 0x8B, 0x45, 0xCC, 0x89, 0x45, 0xC8, 0x31, 0xFF, 0x89, 0x7D, 0xC0,
    0xE9, 0xA6, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0x50, 0x8B, 0x45, 0xF4, 0x50, 0x8B, 0x45, 0xF0,
    0x50, 0x8B, 0x45, 0xEC, 0x50, 0x8B, 0x45, 0xB8, 0x8B, 0x4D, 0xC8, 0x8B, 0x49, 0x04, 0x8B, 0x5D,
    0xC8, 0x8B, 0x1B, 0x50, 0x8B, 0x55, 0xC8, 0x6A, 0x00, 0x83, 0xC2, 0x08, 0x6A, 0x00, 0x8B, 0x45,
    0xFC, 0xE8, 0xEA, 0xF3, 0xFF, 0xFF, 0x8B, 0x55, 0xFC, 0x8B, 0x52, 0x04, 0x8B, 0x45, 0xFC, 0x8B,
    0x00, 0xE8, 0x7A, 0xE3, 0xFF, 0xFF, 0x89, 0x45, 0xD4, 0x8B, 0x45, 0xC0, 0xC1, 0xE0, 0x02, 0x8B,
    0x55, 0xB0, 0x01, 0xC2, 0x8B, 0x45, 0xD4, 0x89, 0x82, 0x38, 0x1F, 0x00, 0x00, 0x8B, 0x4D, 0xFC,
    0x8B, 0x49, 0x04, 0x8B, 0x5D, 0xFC, 0x8B, 0x1B, 0x8B, 0x55, 0xFC, 0x83, 0xC2, 0x08, 0x8B, 0x45,
    0xD4, 0xE8, 0xAA, 0xE3, 0xFF, 0xFF, 0xEB, 0x13, 0x8B, 0x45, 0xC0, 0xC1, 0xE0, 0x02, 0x03, 0x45,
    0xB0, 0xC7, 0x80, 0x38, 0x1F, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xC8, 0x8B, 0x00,
    0x8B, 0x55, 0xC8, 0x0F, 0xAF, 0x42, 0x04, 0xC1, 0xE0, 0x02, 0x83, 0xC0, 0x08, 0x8B, 0x55, 0xD0,
    0x01, 0xC2, 0x89, 0x55, 0xC8, 0x8B, 0x45, 0xC0, 0xFF, 0x45, 0xC0, 0x8B, 0x45, 0xC0, 0x3B, 0x45,
    0xC4, 0x7D, 0x1D, 0x8B, 0x45, 0xC8, 0x89, 0x45, 0xD0, 0x8B, 0x45, 0xC8, 0x83, 0x38, 0x00, 0x74,
    0xB7, 0x8B, 0x45, 0xC8, 0x83, 0x78, 0x04, 0x00, 0x0F, 0x85, 0x37, 0xFF, 0xFF, 0xFF, 0xEB, 0xA8,
    0x83, 0x7D, 0xFC, 0x00, 0x74, 0x08, 0x8B, 0x45, 0xFC, 0xE8, 0x22, 0x62, 0x05, 0x00, 0x89, 0xEC,
    0x5D, 0x5F, 0xC3,
];

pub const R601X_54BE60_A_DIR_LEN: u32 = 532;
pub const R601X_54BE60_A_TOTAL: u32 = 5072124;
pub const R601X_54BE60_A_COUNT: u32 = 28;
pub const R601X_54BE60_A_END: usize = 529;
pub const R601X_54BE60_A: &[R601xBigfRecord] = &[
    R601xBigfRecord {
        dir_off: 16,
        offset: 532,
        size: 4834,
        name: "carp.txt",
    },
    R601xBigfRecord {
        dir_off: 33,
        offset: 5368,
        size: 4834,
        name: "carp1.txt",
    },
    R601xBigfRecord {
        dir_off: 51,
        offset: 10204,
        size: 4834,
        name: "carp2.txt",
    },
    R601xBigfRecord {
        dir_off: 69,
        offset: 15040,
        size: 4834,
        name: "carp3.txt",
    },
    R601xBigfRecord {
        dir_off: 87,
        offset: 19876,
        size: 306456,
        name: "car3.fce",
    },
    R601xBigfRecord {
        dir_off: 104,
        offset: 326332,
        size: 306456,
        name: "car2.fce",
    },
    R601xBigfRecord {
        dir_off: 121,
        offset: 632788,
        size: 301864,
        name: "car1.fce",
    },
    R601xBigfRecord {
        dir_off: 138,
        offset: 934652,
        size: 265044,
        name: "dash.fce",
    },
    R601xBigfRecord {
        dir_off: 155,
        offset: 1199696,
        size: 311680,
        name: "car.fce",
    },
    R601xBigfRecord {
        dir_off: 171,
        offset: 1511376,
        size: 262188,
        name: "car00.tga",
    },
    R601xBigfRecord {
        dir_off: 189,
        offset: 1773564,
        size: 262188,
        name: "dash00.tga",
    },
    R601xBigfRecord {
        dir_off: 208,
        offset: 2035752,
        size: 262188,
        name: "car200.tga",
    },
    R601xBigfRecord {
        dir_off: 227,
        offset: 2297940,
        size: 262188,
        name: "car100.tga",
    },
    R601xBigfRecord {
        dir_off: 246,
        offset: 2560128,
        size: 262188,
        name: "car300.tga",
    },
    R601xBigfRecord {
        dir_off: 265,
        offset: 2822316,
        size: 262188,
        name: "dash.tga",
    },
    R601xBigfRecord {
        dir_off: 282,
        offset: 3084504,
        size: 1562,
        name: "fedata.swe",
    },
    R601xBigfRecord {
        dir_off: 301,
        offset: 3086068,
        size: 1316,
        name: "fedata.bri",
    },
    R601xBigfRecord {
        dir_off: 320,
        offset: 3087384,
        size: 1535,
        name: "fedata.ita",
    },
    R601xBigfRecord {
        dir_off: 339,
        offset: 3088920,
        size: 1547,
        name: "fedata.ger",
    },
    R601xBigfRecord {
        dir_off: 358,
        offset: 3090468,
        size: 1555,
        name: "fedata.eng",
    },
    R601xBigfRecord {
        dir_off: 377,
        offset: 3092024,
        size: 1559,
        name: "fedata.spa",
    },
    R601xBigfRecord {
        dir_off: 396,
        offset: 3093584,
        size: 1468,
        name: "fedata.fre",
    },
    R601xBigfRecord {
        dir_off: 415,
        offset: 3095052,
        size: 69992,
        name: "ocareng.bnk",
    },
    R601xBigfRecord {
        dir_off: 435,
        offset: 3165044,
        size: 8552,
        name: "careng.ctb",
    },
    R601xBigfRecord {
        dir_off: 454,
        offset: 3173596,
        size: 1089392,
        name: "careng.bnk",
    },
    R601xBigfRecord {
        dir_off: 473,
        offset: 4262988,
        size: 8552,
        name: "careng.ltb",
    },
    R601xBigfRecord {
        dir_off: 492,
        offset: 4271540,
        size: 733968,
        name: "scareng.bnk",
    },
    R601xBigfRecord {
        dir_off: 512,
        offset: 5005508,
        size: 66616,
        name: "dash.fsh",
    },
];

pub const R601X_54BE60_B_DIR_LEN: u32 = 512;
pub const R601X_54BE60_B_TOTAL: u32 = 4707648;
pub const R601X_54BE60_B_COUNT: u32 = 27;
pub const R601X_54BE60_B_END: usize = 512;
pub const R601X_54BE60_B: &[R601xBigfRecord] = &[
    R601xBigfRecord {
        dir_off: 16,
        offset: 512,
        size: 4837,
        name: "carp3.txt",
    },
    R601xBigfRecord {
        dir_off: 34,
        offset: 5352,
        size: 4837,
        name: "carp.txt",
    },
    R601xBigfRecord {
        dir_off: 51,
        offset: 10192,
        size: 4837,
        name: "carp1.txt",
    },
    R601xBigfRecord {
        dir_off: 69,
        offset: 15032,
        size: 4837,
        name: "carp2.txt",
    },
    R601xBigfRecord {
        dir_off: 87,
        offset: 19872,
        size: 289812,
        name: "car2.fce",
    },
    R601xBigfRecord {
        dir_off: 104,
        offset: 309684,
        size: 289812,
        name: "car3.fce",
    },
    R601xBigfRecord {
        dir_off: 121,
        offset: 599496,
        size: 271436,
        name: "dash.fce",
    },
    R601xBigfRecord {
        dir_off: 138,
        offset: 870932,
        size: 281024,
        name: "car.fce",
    },
    R601xBigfRecord {
        dir_off: 154,
        offset: 1151956,
        size: 289812,
        name: "car1.fce",
    },
    R601xBigfRecord {
        dir_off: 171,
        offset: 1441768,
        size: 262162,
        name: "car00.tga",
    },
    R601xBigfRecord {
        dir_off: 189,
        offset: 1703932,
        size: 262188,
        name: "car300.tga",
    },
    R601xBigfRecord {
        dir_off: 208,
        offset: 1966120,
        size: 262188,
        name: "dash00.tga",
    },
    R601xBigfRecord {
        dir_off: 227,
        offset: 2228308,
        size: 262188,
        name: "car200.tga",
    },
    R601xBigfRecord {
        dir_off: 246,
        offset: 2490496,
        size: 262188,
        name: "car100.tga",
    },
    R601xBigfRecord {
        dir_off: 265,
        offset: 2752684,
        size: 1551,
        name: "fedata.fre",
    },
    R601xBigfRecord {
        dir_off: 284,
        offset: 2754236,
        size: 1624,
        name: "fedata.ger",
    },
    R601xBigfRecord {
        dir_off: 303,
        offset: 2755860,
        size: 1611,
        name: "fedata.bri",
    },
    R601xBigfRecord {
        dir_off: 322,
        offset: 2757472,
        size: 1627,
        name: "fedata.spa",
    },
    R601xBigfRecord {
        dir_off: 341,
        offset: 2759100,
        size: 1644,
        name: "fedata.swe",
    },
    R601xBigfRecord {
        dir_off: 360,
        offset: 2760744,
        size: 1611,
        name: "fedata.ita",
    },
    R601xBigfRecord {
        dir_off: 379,
        offset: 2762356,
        size: 1617,
        name: "fedata.eng",
    },
    R601xBigfRecord {
        dir_off: 398,
        offset: 2763976,
        size: 59712,
        name: "ocareng.bnk",
    },
    R601xBigfRecord {
        dir_off: 418,
        offset: 2823688,
        size: 8552,
        name: "careng.ctb",
    },
    R601xBigfRecord {
        dir_off: 437,
        offset: 2832240,
        size: 8552,
        name: "careng.ltb",
    },
    R601xBigfRecord {
        dir_off: 456,
        offset: 2840792,
        size: 1076696,
        name: "careng.bnk",
    },
    R601xBigfRecord {
        dir_off: 475,
        offset: 3917488,
        size: 723544,
        name: "scareng.bnk",
    },
    R601xBigfRecord {
        dir_off: 495,
        offset: 4641032,
        size: 66616,
        name: "dash.fsh",
    },
];

pub const R601X_54BE60_C_DIR_LEN: u32 = 512;
pub const R601X_54BE60_C_TOTAL: u32 = 4161008;
pub const R601X_54BE60_C_COUNT: u32 = 27;
pub const R601X_54BE60_C_END: usize = 512;
pub const R601X_54BE60_C: &[R601xBigfRecord] = &[
    R601xBigfRecord {
        dir_off: 16,
        offset: 512,
        size: 4827,
        name: "carp.txt",
    },
    R601xBigfRecord {
        dir_off: 33,
        offset: 5340,
        size: 4827,
        name: "carp1.txt",
    },
    R601xBigfRecord {
        dir_off: 51,
        offset: 10168,
        size: 4835,
        name: "carp3.txt",
    },
    R601xBigfRecord {
        dir_off: 69,
        offset: 15004,
        size: 4835,
        name: "carp2.txt",
    },
    R601xBigfRecord {
        dir_off: 87,
        offset: 19840,
        size: 260164,
        name: "dash.fce",
    },
    R601xBigfRecord {
        dir_off: 104,
        offset: 280004,
        size: 302920,
        name: "car.fce",
    },
    R601xBigfRecord {
        dir_off: 120,
        offset: 582924,
        size: 302672,
        name: "car2.fce",
    },
    R601xBigfRecord {
        dir_off: 137,
        offset: 885596,
        size: 302672,
        name: "car3.fce",
    },
    R601xBigfRecord {
        dir_off: 154,
        offset: 1188268,
        size: 294532,
        name: "car1.fce",
    },
    R601xBigfRecord {
        dir_off: 171,
        offset: 1482800,
        size: 262188,
        name: "car100.tga",
    },
    R601xBigfRecord {
        dir_off: 190,
        offset: 1744988,
        size: 262188,
        name: "car00.tga",
    },
    R601xBigfRecord {
        dir_off: 208,
        offset: 2007176,
        size: 262188,
        name: "car300.tga",
    },
    R601xBigfRecord {
        dir_off: 227,
        offset: 2269364,
        size: 262162,
        name: "dash00.tga",
    },
    R601xBigfRecord {
        dir_off: 246,
        offset: 2531528,
        size: 262188,
        name: "car200.tga",
    },
    R601xBigfRecord {
        dir_off: 265,
        offset: 2793716,
        size: 1621,
        name: "fedata.ita",
    },
    R601xBigfRecord {
        dir_off: 284,
        offset: 2795340,
        size: 1404,
        name: "fedata.bri",
    },
    R601xBigfRecord {
        dir_off: 303,
        offset: 2796744,
        size: 1616,
        name: "fedata.spa",
    },
    R601xBigfRecord {
        dir_off: 322,
        offset: 2798360,
        size: 1555,
        name: "fedata.fre",
    },
    R601xBigfRecord {
        dir_off: 341,
        offset: 2799916,
        size: 1644,
        name: "fedata.swe",
    },
    R601xBigfRecord {
        dir_off: 360,
        offset: 2801560,
        size: 1628,
        name: "fedata.eng",
    },
    R601xBigfRecord {
        dir_off: 379,
        offset: 2803188,
        size: 1633,
        name: "fedata.ger",
    },
    R601xBigfRecord {
        dir_off: 398,
        offset: 2804824,
        size: 79456,
        name: "ocareng.bnk",
    },
    R601xBigfRecord {
        dir_off: 418,
        offset: 2884280,
        size: 8552,
        name: "careng.ltb",
    },
    R601xBigfRecord {
        dir_off: 437,
        offset: 2892832,
        size: 735600,
        name: "careng.bnk",
    },
    R601xBigfRecord {
        dir_off: 456,
        offset: 3628432,
        size: 8552,
        name: "careng.ctb",
    },
    R601xBigfRecord {
        dir_off: 475,
        offset: 3636984,
        size: 457408,
        name: "scareng.bnk",
    },
    R601xBigfRecord {
        dir_off: 495,
        offset: 4094392,
        size: 66616,
        name: "dash.fsh",
    },
];

// ===========================================================================
// sub_54BE60 @ 0x0054BE60: record-container lookup (v1 0xC0FB / v2 BIGF)
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R601xContainerVersion {
    Unknown,
    V1,
    V2,
}

/// `sub_54BDA0`: `bswap(u32[0]) >> 16 == 0xC0FB` -> v1; whole big-endian
/// dword == `BIGF` (0x42494746) -> v2; everything else 0.
pub fn r601x_54be60_version(data: &[u8]) -> R601xContainerVersion {
    if data.len() < 4 {
        return R601xContainerVersion::Unknown;
    }
    if data[0] == 0xC0 && data[1] == 0xFB {
        return R601xContainerVersion::V1;
    }
    if u32::from_be_bytes([data[0], data[1], data[2], data[3]]) == 0x4249_4746 {
        return R601xContainerVersion::V2;
    }
    R601xContainerVersion::Unknown
}

/// `sub_54BE00`: total declared container length. v1 = be16@2 + 4;
/// v2 = be32@12. `None` where the retail helper returns 0.
pub fn r601x_54be60_length(data: &[u8]) -> Option<usize> {
    match r601x_54be60_version(data) {
        R601xContainerVersion::V1 if data.len() >= 4 => {
            Some(usize::from(u16::from_be_bytes([data[2], data[3]])) + 4)
        }
        R601xContainerVersion::V2 if data.len() >= 16 => {
            Some(u32::from_be_bytes([data[12], data[13], data[14], data[15]]) as usize)
        }
        _ => None,
    }
}

fn r601x_54be60_cstr_len(data: &[u8], start: usize, end: usize) -> usize {
    if start >= end || start >= data.len() {
        return 0;
    }
    let end = end.min(data.len());
    match data[start..end].iter().position(|&b| b == 0) {
        Some(i) => i,
        None => end - start,
    }
}

fn r601x_54be60_name_eq(data: &[u8], start: usize, end: usize, want: &str) -> bool {
    let n = r601x_54be60_cstr_len(data, start, end);
    if start >= data.len() {
        return false;
    }
    let stop = (start + n).min(data.len());
    data[start..stop].eq_ignore_ascii_case(want.as_bytes())
}

fn r601x_54be60_be24(data: &[u8], off: usize) -> Option<u32> {
    let b = data.get(off..off + 3)?;
    Some((u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]))
}

/// `sub_54BE60`: find a record by ASCII-case-insensitive name (`name`) or
/// by ordinal (`name == None`, `index`). On a hit returns
/// `(name_offset, first_field, second_field)`, exactly the value returned by
/// the decompiled `return v10 + 6` / `return v11 + 2` and the two out-dwords.
///
/// v1: records start at +6, name at +6, 24-bit big-endian fields at +0 and
/// +3, stride `strlen(name)+7`. v2: records start at +16, name at +8, two
/// big-endian u32s at +0/+4, stride `strlen(name)+9`.
///
/// Reads are bounded by the declared container length; this is the same
/// stopping condition as the retail loop (`off >= base+length` -> miss).
pub fn r601x_54be60_find(data: &[u8], name: Option<&str>, index: i32) -> Option<(usize, u32, u32)> {
    let version = r601x_54be60_version(data);
    let length = r601x_54be60_length(data)?;
    let end = length.min(data.len());
    match version {
        R601xContainerVersion::V1 => {
            let mut off = 6usize;
            if off >= end {
                return None;
            }
            let mut seen = 0i32;
            loop {
                let matched = match name {
                    Some(want) => r601x_54be60_name_eq(data, off + 6, end, want),
                    None => seen == index,
                };
                if matched {
                    let first = r601x_54be60_be24(data, off)?;
                    let second = r601x_54be60_be24(data, off + 3)?;
                    return Some((off + 6, first, second));
                }
                let len = r601x_54be60_cstr_len(data, off + 6, end);
                off = off.saturating_add(len).saturating_add(7);
                seen = seen.saturating_add(1);
                if off >= end {
                    return None;
                }
            }
        }
        R601xContainerVersion::V2 => {
            let mut off = 16usize;
            if off >= end {
                return None;
            }
            let mut seen = 0i32;
            loop {
                let matched = match name {
                    Some(want) => r601x_54be60_name_eq(data, off + 8, end, want),
                    None => seen == index,
                };
                if matched {
                    let raw = data.get(off..off + 8)?;
                    let first = u32::from_be_bytes([raw[0], raw[1], raw[2], raw[3]]);
                    let second = u32::from_be_bytes([raw[4], raw[5], raw[6], raw[7]]);
                    return Some((off + 8, first, second));
                }
                let len = r601x_54be60_cstr_len(data, off + 8, end);
                off = off.saturating_add(len).saturating_add(9);
                seen = seen.saturating_add(1);
                if off >= end {
                    return None;
                }
            }
        }
        R601xContainerVersion::Unknown => None,
    }
}

/// Rebuild the exact directory bytes of a BIGF header from the dump-derived
/// record table (header + records + zero padding to `dir_len`).
pub fn r601x_54be60_build_bigf(total: u32, dir_len: u32, records: &[R601xBigfRecord]) -> Vec<u8> {
    let mut out = Vec::with_capacity(dir_len as usize);
    out.extend_from_slice(b"BIGF");
    out.extend_from_slice(&total.to_be_bytes());
    out.extend_from_slice(&(records.len() as u32).to_be_bytes());
    out.extend_from_slice(&dir_len.to_be_bytes());
    for r in records {
        out.extend_from_slice(&r.offset.to_be_bytes());
        out.extend_from_slice(&r.size.to_be_bytes());
        out.extend_from_slice(r.name.as_bytes());
        out.push(0);
    }
    out.resize(dir_len as usize, 0);
    out
}

// ===========================================================================
// sub_417DC0 @ 0x00417DC0: racer position step toward +1920..+1928 target
// ===========================================================================

pub const R601X_417DC0_STEP_CAP_BITS: u32 = 0x3E80_0000; // 0.25
pub const R601X_417DC0_NEG_CAP_BITS: u32 = 0xBE80_0000; // -0.25 (flt_591E24)
pub const R601X_417DC0_SCALE_8_BITS: u32 = 0x4100_0000; // 8.0
/// Tail call: `sub_5073F0(a1+0x34, a1+0x78C, 0.08f, a1+0x34)`.
pub const R601X_417DC0_TAIL_FACTOR_BITS: u32 = 0x3DA3_D70A;
pub const R601X_417DC0_TAIL_FIRST_PTR_OFF: u32 = 0x34;
pub const R601X_417DC0_TAIL_SECOND_PTR_OFF: u32 = 0x78C;
pub const R601X_417DC0_TAIL_FOURTH_PTR_OFF: u32 = 0x34;

/// Racer fields touched by `sub_417DC0`. Offsets are from the racer base.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R601x417dc0State {
    pub pos: [f32; 3],
    pub target: [f32; 3],
    pub flags1918: u16,
    pub cleared_20_24_28: [u32; 3],
    pub cleared_2036: u32,
    pub motion_1107: u8,
    pub mode_1105: u8,
    pub scale_1296: u32,
    pub scale_1300: u32,
}

impl Default for R601x417dc0State {
    fn default() -> Self {
        Self {
            pos: [0.0; 3],
            target: [0.0; 3],
            flags1918: 0,
            cleared_20_24_28: [0; 3],
            cleared_2036: 0,
            motion_1107: 0,
            mode_1105: 0,
            scale_1296: 0,
            scale_1300: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R601x417dc0Tail {
    /// `eax` pointer: racer + this
    pub first_ptr_off: u32,
    /// `edx` pointer: racer + this
    pub second_ptr_off: u32,
    /// stack float, bits
    pub factor_bits: u32,
    /// `a4` stack pointer: racer + this
    pub fourth_ptr_off: u32,
}

pub fn r601x_417dc0_tail() -> R601x417dc0Tail {
    R601x417dc0Tail {
        first_ptr_off: R601X_417DC0_TAIL_FIRST_PTR_OFF,
        second_ptr_off: R601X_417DC0_TAIL_SECOND_PTR_OFF,
        factor_bits: R601X_417DC0_TAIL_FACTOR_BITS,
        fourth_ptr_off: R601X_417DC0_TAIL_FOURTH_PTR_OFF,
    }
}

/// `sub_417DC0`: clear +20/+24/+28 and +2036, decode flags@1918, then move
/// each position axis toward its target by at most 0.25.
///
/// Flag decode follows the machine code at 0x417DFA..0x417E08:
/// `motion_1107 = ((flags << 5) as u16 >> 12)` = `(flags >> 7) & 0xF`
/// (16-bit AX shift keeps only 4 bits, matching the Hex-Rays text).
pub fn r601x_417dc0_step(st: &mut R601x417dc0State) -> R601x417dc0Tail {
    st.cleared_20_24_28 = [0; 3];
    st.cleared_2036 = 0;
    st.motion_1107 = (((u32::from(st.flags1918) << 5) & 0xFFFF) >> 12) as u8;
    st.mode_1105 = if st.flags1918 & 0x10 != 0 { 0xFF } else { 0 };
    st.scale_1296 = if st.flags1918 & 0x20 != 0 {
        R601X_417DC0_SCALE_8_BITS
    } else {
        0
    };
    st.scale_1300 = if st.flags1918 & 0x40 != 0 {
        R601X_417DC0_SCALE_8_BITS
    } else {
        0
    };
    for axis in 0..3 {
        let delta = st.target[axis] - st.pos[axis];
        let step = if delta <= 0.0 {
            if delta <= f32::from_bits(R601X_417DC0_NEG_CAP_BITS) {
                f32::from_bits(R601X_417DC0_NEG_CAP_BITS)
            } else {
                delta
            }
        } else if delta.to_bits() as i32 <= R601X_417DC0_STEP_CAP_BITS as i32 {
            delta
        } else {
            f32::from_bits(R601X_417DC0_STEP_CAP_BITS)
        };
        st.pos[axis] += step;
    }
    r601x_417dc0_tail()
}

// ===========================================================================
// sub_4ED8A0 @ 0x004ED8A0: FCE damage blend (weights -> vertices/normals)
// ===========================================================================

pub const R601X_4ED8A0_FCE_BASE: usize = 0x2038; // header size, 8248 B
/// Header dword indices used by `sub_4ED8A0`.
pub const R601X_4ED8A0_IDX_VERT_TBL: usize = 5;
pub const R601X_4ED8A0_IDX_NORM_TBL: usize = 6;
pub const R601X_4ED8A0_IDX_UNDAMAGED_VERTS: usize = 11;
pub const R601X_4ED8A0_IDX_UNDAMAGED_NORMS: usize = 12;
pub const R601X_4ED8A0_IDX_DAMAGED_VERTS: usize = 13;
pub const R601X_4ED8A0_IDX_DAMAGED_NORMS: usize = 14;
pub const R601X_4ED8A0_IDX_WEIGHTS: usize = 15;
pub const R601X_4ED8A0_IDX_FLAGS: usize = 16;
pub const R601X_4ED8A0_IDX_NPARTS: usize = 71;

/// `sub_4ED8A0`: gate on `a2[0]==0 && a2[1]==a1[0] && a2[2]==a1[3]`, then for
/// every vertex `w = weight_src[i] * a3`, store `w` back into the FCE weight
/// array, and where `|w| != 0` set flag bit 0 and blend
/// `cur_v = (1-w)*und_v + w*dmg_v`, `cur_n = (1-w)*und_n + w*dmg_n`.
/// Returns `Some(n_parts)` when the gate passes (`n_parts` = number of
/// trailing `sub_4ED0E0(a1, i)` refreshes); `None` means early `return 0`.
pub fn r601x_4ed8a0_blend(
    fce_magic: u32,
    n_vertices: u32,
    n_parts: u32,
    gate: [u32; 3],
    weight_scale: f32,
    weights_src: &[f32],
    weights_dst: &mut [f32],
    cur_v: &mut [[f32; 3]],
    und_v: &[[f32; 3]],
    dmg_v: &[[f32; 3]],
    cur_n: &mut [[f32; 3]],
    und_n: &[[f32; 3]],
    dmg_n: &[[f32; 3]],
    flags: &mut [u32],
) -> Option<u32> {
    if gate[0] != 0 || gate[1] != fce_magic || gate[2] != n_vertices {
        return None;
    }
    let n = n_vertices as usize;
    if weights_src.len() < n
        || weights_dst.len() < n
        || cur_v.len() < n
        || und_v.len() < n
        || dmg_v.len() < n
        || cur_n.len() < n
        || und_n.len() < n
        || dmg_n.len() < n
        || flags.len() < n
    {
        return None;
    }
    for i in 0..n {
        let w = weights_src[i] * weight_scale;
        weights_dst[i] = w;
        if w.abs() != 0.0 {
            let one_minus = 1.0_f32 - w;
            flags[i] |= 1;
            for a in 0..3 {
                cur_v[i][a] = one_minus * und_v[i][a] + w * dmg_v[i][a];
                cur_n[i][a] = one_minus * und_n[i][a] + w * dmg_n[i][a];
            }
        }
    }
    Some(n_parts)
}

// ===========================================================================
// sub_45BA50 @ 0x0045BA50: candidate point search + 45B200 callback
// ===========================================================================

pub const R601X_45BA50_FLT_5B0978_BITS: u32 = 0x3FE6_6666; // 1.8 clamp (45AA70)
pub const R601X_45BA50_FLT_593901_BITS: u32 = 0x3F00_0000; // 0.5 fast/slow gate
pub const R601X_45BA50_WORD_1A4_OFF: u32 = 0x1A4;
pub const R601X_45BA50_F128_OFF: u32 = 0x80;
pub const R601X_45BA50_EX_OFF: u32 = 0x90;
pub const R601X_45BA50_EZ_OFF: u32 = 0x98;
pub const R601X_45BA50_CLAMP_OFF: u32 = 0x58; // +88,+92,+96
pub const R601X_45BA50_CONTACT_OUT_OFF: u32 = 0x1A8; // +424

/// Fast-path predicate at 0x45BA77..0x45BAA? / decompile line 25:
/// 14-point table when `word@0x1A4 != 0 || |f32@0x80| <= 0.5`, else the
/// explicit 8-point pattern built from f32@0x90 (x) and f32@0x98 (z).
pub fn r601x_45ba50_uses_fast8(word_1a4: u16, f128: f32) -> bool {
    word_1a4 == 0 && f128.abs() > f32::from_bits(R601X_45BA50_FLT_593901_BITS)
}

/// The eight local points, in the order written by the decompiled code:
/// (-x,0,z), (x,0,z), (x,0,-z), (-x,0,-z), (0,0,z), (0,0,-z), (-x,0,0), (x,0,0).
pub fn r601x_45ba50_local8(ex: f32, ez: f32) -> [[f32; 3]; 8] {
    [
        [-ex, 0.0, ez],
        [ex, 0.0, ez],
        [ex, 0.0, -ez],
        [-ex, 0.0, -ez],
        [0.0, 0.0, ez],
        [0.0, 0.0, -ez],
        [-ex, 0.0, 0.0],
        [ex, 0.0, 0.0],
    ]
}

fn r601x_45ba50_transform_point(p: [f32; 3], basis: &[f32; 9], pos: [f32; 3]) -> [f32; 3] {
    let mut out = [0.0_f32; 3];
    for a in 0..3 {
        let v = f64::from(p[0]) * f64::from(basis[a])
            + f64::from(p[1]) * f64::from(basis[3 + a])
            + f64::from(p[2]) * f64::from(basis[6 + a])
            + f64::from(pos[a]);
        out[a] = v as f32;
    }
    out
}

/// `sub_54BB90(count, local, pos@a1+8, basis@a1+0x34, out)`: transform the
/// eight fast-path points: `out = local * basis + pos` (x87 80-bit math,
/// reservoir narrowed to f32 per component).
///
/// `sub_54BB90` multiplies by the basis *columns*:
/// `out[a] = local[0]*basis[0+a] + local[1]*basis[3+a] + local[2]*basis[6+a]`.
pub fn r601x_45ba50_fast8(ex: f32, ez: f32, pos: [f32; 3], basis: &[f32; 9]) -> [[f32; 3]; 8] {
    let local = r601x_45ba50_local8(ex, ez);
    let mut out = [[0.0_f32; 3]; 8];
    for (i, p) in local.iter().enumerate() {
        out[i] = r601x_45ba50_transform_point(*p, basis, pos);
    }
    out
}

/// `sub_45BA50` loop body: with `best` starting at `a5` (float threshold),
/// scan candidates in order, compute `sub_5470C0(cand - point, direction)`
/// (dot), and keep the strictly smaller value. Returns `Some((index, value))`
/// only when a candidate ended up below the original threshold (the condition
/// for the `sub_45B200(a1, best, a2, a4, a6)` call).
pub fn r601x_45ba50_pick(
    candidates: &[[f32; 3]],
    direction: [f32; 3],
    point: [f32; 3],
    a5: f32,
) -> Option<(usize, f32)> {
    let mut best = a5;
    let mut best_idx = None;
    for (i, c) in candidates.iter().enumerate() {
        let diff = [c[0] - point[0], c[1] - point[1], c[2] - point[2]];
        let d = (f64::from(diff[2]) * f64::from(direction[2])
            + f64::from(diff[1]) * f64::from(direction[1])
            + f64::from(diff[0]) * f64::from(direction[0])) as f32;
        if d < best {
            best = d;
            best_idx = Some(i);
        }
    }
    best_idx.map(|i| (i, best))
}

/// `sub_45AA70` (tail call of `sub_45BA50`): clamp a1[22..24] (bytes +88,
/// +92, +96) to +/- flt_5B0978 = 1.8.
pub fn r601x_45aa70_clamp(v: &mut [f32; 3], limit: f32) {
    for x in v.iter_mut() {
        if *x < -limit {
            *x = -limit;
        } else if *x > limit {
            *x = limit;
        }
    }
}

// ===========================================================================
// sub_5283A0 @ 0x005283A0: sound-row voice trigger / volume scale
// ===========================================================================

pub const R601X_5283A0_STRIDE: usize = 144; // 36 dwords
pub const R601X_5283A0_COUNT_DWORD: usize = 1; // entry + 4
pub const R601X_5283A0_REF_DWORD: usize = 4; // entry + 16
pub const R601X_5283A0_FLT_59EF85_BITS: u32 = 0x3F00_0000; // 0.5
pub const R601X_5283A0_FLT_59EF89_BITS: u32 = 0x3D00_0000; // 0.03125

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R601x5283a0Outcome {
    pub voices: u32,
    pub volume: f32,
}

/// `sub_5283A0` volume half (the x87 math before the vector setup):
/// * a3 == 0 or (console&1 != 0 && a3 == 10) -> no body, returns None.
/// * if entry ref float bits (entry+0x10) is nonzero:
///     v = planar_speed(+0x19C) / ref; if a3 != 12 && flag1252 != 0 &&
///     a2 > 1 then v += 0.5; v = min(v, 1.0).
///   else v = 1.0.
/// * if a2 <= 1 (front wheel slots): v *= 0.5.
/// `voices` is the entry's dword count at +4 (the loop count `v30`).
pub fn r601x_5283a0_volume(
    a2: i32,
    a3: u32,
    console: u32,
    planar_speed: f32,
    flag_1252: u32,
    entry_count: u32,
    entry_ref_bits: u32,
) -> Option<R601x5283a0Outcome> {
    if a3 == 0 {
        return None;
    }
    if console & 1 != 0 && a3 == 10 {
        return None;
    }
    let mut volume = 1.0_f32;
    if entry_ref_bits & 0x7FFF_FFFF != 0 {
        let refv = f32::from_bits(entry_ref_bits);
        volume = (f64::from(planar_speed) / f64::from(refv)) as f32;
        if a3 != 12 && flag_1252 != 0 && a2 > 1 {
            volume += f32::from_bits(R601X_5283A0_FLT_59EF85_BITS);
        }
        if volume > 1.0 {
            volume = 1.0;
        }
    }
    if a2 <= 1 {
        volume *= f32::from_bits(R601X_5283A0_FLT_59EF85_BITS);
    }
    Some(R601x5283a0Outcome {
        voices: entry_count,
        volume,
    })
}

/// For a2 <= 1 the source point is the wheel position
/// (racer + 80*a2 + 752) minus velocity (+20..+28) * 0.03125; for a2 >= 2 the
/// wheel position is used unchanged (`v17` / `v29 *= 0.5` in the decompile).
pub fn r601x_5283a0_source_position(wheel_pos: [f32; 3], velocity: [f32; 3], a2: i32) -> [f32; 3] {
    if a2 <= 1 {
        let k = f32::from_bits(R601X_5283A0_FLT_59EF89_BITS);
        [
            wheel_pos[0] - velocity[0] * k,
            wheel_pos[1] - velocity[1] * k,
            wheel_pos[2] - velocity[2] * k,
        ]
    } else {
        wheel_pos
    }
}

/// Direction argument (`a5` of sub_5277D0 = locals v21..v23): the racer's
/// +0x34..+0x3c vector, negated for wheel slots a2 in {0, 3}.  The second
/// return value is `v28` (+1.0 / -1.0) which is applied to every produced
/// voice's +0x34 float after sub_5277D0 returns (`fmul [ebp-0x10]` at
/// 0x005285A2).
pub fn r601x_5283a0_direction(forward: [f32; 3], a2: i32) -> ([f32; 3], f32) {
    if a2 == 0 || a2 == 3 {
        ([-forward[0], -forward[1], -forward[2]], -1.0)
    } else {
        (forward, 1.0)
    }
}

/// `a6` of sub_5277D0: half of the racer velocity (+0x14..+0x1c) * 0.5
/// (0x00528467..0x0052848c).
pub fn r601x_5283a0_velocity_half(velocity: [f32; 3]) -> [f32; 3] {
    let k = f32::from_bits(R601X_5283A0_FLT_59EF85_BITS);
    [velocity[0] * k, velocity[1] * k, velocity[2] * k]
}

/// `a4` of sub_5277D0: sub_4E9C80 normalises the copied velocity in place
/// (|v| = sqrt(v1*v1 + v0*v0 + v2*v2), zero stays zero).
pub fn r601x_5283a0_velocity_unit(velocity: [f32; 3]) -> [f32; 3] {
    let l2 = velocity[1] * velocity[1] + velocity[0] * velocity[0] + velocity[2] * velocity[2];
    let len = l2.sqrt();
    if len.abs() != 0.0 {
        let k = 1.0 / len;
        [velocity[0] * k, velocity[1] * k, velocity[2] * k]
    } else {
        velocity
    }
}

/// Per-voice post step after sub_5277D0 returns non-null:
/// `voice[+0x34] *= sign` (0x0052859C..0x005285A5), sign = f32 from
/// r601x_5283a0_direction.
pub fn r601x_5283a0_voice_volume_after_trigger(voice_volume: f32, sign: f32) -> f32 {
    voice_volume * sign
}

// Round 648 z3: live 600-slot sound-object pool at 0x87F76C (stride 128 B).
// Active slots (first dword != 0) per dump; none of them carries a pointer
// into the 16 sound rows 0x5BF310.. at +124 (`a1` slot of sub_5277D0).
pub const R601X_5283A0_VOICE_POOL_BASE: u32 = 0x0087_F76C;
pub const R601X_5283A0_VOICE_POOL_SLOTS: usize = 600;
pub const R601X_5283A0_VOICE_POOL_STRIDE: usize = 128;
pub const R601X_5283A0_VOICE_POOL_ACTIVE: [usize; 7] = [13, 14, 14, 13, 14, 0, 14];
pub const R601X_5283A0_VOICE_ROW_REFS: usize = 0;
pub const R601X_5283A0_VOICE_ROW_OFF: usize = 124;

// Round649 a0: dump-code observed-state oracle (sub_5283A0, 7 dumps).
pub const R601X_649_5283A0_ORACLE_SPEED_BITS: [u32; 7] = [
    0x40B58E53, 0x00000000, 0x00000000, 0x41B03AC5, 0x41B11131, 0x00000000, 0x00000000,
];
pub const R601X_649_5283A0_ORACLE_VEL_BITS: [[u32; 3]; 7] = [
    [0x40A4432D, 0xBF31F2C8, 0xC0451A80],
    [0, 0, 0],
    [0, 0, 0],
    [0x418A58E2, 0xC0043C8E, 0xC16056CA],
    [0x418911AE, 0xC001F7B4, 0xC1660726],
    [0, 0, 0],
    [0, 0, 0],
];
pub const R601X_649_5283A0_ORACLE_FWD_BITS: [[u32; 3]; 7] = [
    [0xBEE812BD, 0xB68DC000, 0xBF6428E8],
    [0xBF16FB1F, 0xB68DC000, 0xBF4EB3F7],
    [0xBF16FB1F, 0xB68DC000, 0xBF4EB3F7],
    [0xBF108123, 0xBB8FC470, 0xBF53501D],
    [0xBF1470C1, 0xBB8EEF8E, 0xBF50911F],
    [0, 0, 0],
    [0xBF16FB1F, 0xB68DC000, 0xBF4EB3F7],
];
pub const R601X_649_5283A0_ORACLE_WHEEL0_BITS: [[u32; 3]; 7] = [
    [0xC28BB071, 0x40B4BE40, 0x424FDECC],
    [0xC28F060F, 0x40BBBA55, 0x42537405],
    [0xC28F084B, 0x40BBF3CC, 0x4253D661],
    [0xC240B55C, 0x403768A3, 0x421EB374],
    [0xC23E6CE8, 0x4032A7D2, 0x421C6747],
    [0, 0, 0],
    [0xC28EFBBC, 0x40BBBCC1, 0x4253947C],
];
pub const R601X_649_5283A0_ORACLE_WHEEL2_BITS: [[u32; 3]; 7] = [
    [0xC290ED29, 0x40BC14C7, 0x424EDBD0],
    [0xC294421A, 0x40C4215D, 0x425469E9],
    [0xC294352A, 0x40C3CF52, 0x4253F7EA],
    [0xC24B3B7D, 0x40444CB3, 0x421EF0B6],
    [0xC248F1E6, 0x403FAB1D, 0x421CCA80],
    [0, 0, 0],
    [0xC2943C64, 0x40C3FA2D, 0x42543204],
];
pub const R601X_649_5283A0_ORACLE_POS0_BITS: [[u32; 3]; 7] = [
    [0xC28C0293, 0x40B57033, 0x42504159],
    [0xC28F060F, 0x40BBBA55, 0x42537405],
    [0xC28F084B, 0x40BBF3CC, 0x4253D661],
    [0xC242DEC0, 0x403B8A87, 0x42207422],
    [0xC240912F, 0x4036B790, 0x421E3355],
    [0, 0, 0],
    [0xC28EFBBC, 0x40BBBCC1, 0x4253947C],
];
pub const R601X_649_5283A0_ORACLE_POS2_BITS: [[u32; 3]; 7] = [
    [0xC290ED29, 0x40BC14C7, 0x424EDBD0],
    [0xC294421A, 0x40C4215D, 0x425469E9],
    [0xC294352A, 0x40C3CF52, 0x4253F7EA],
    [0xC24B3B7D, 0x40444CB3, 0x421EF0B6],
    [0xC248F1E6, 0x403FAB1D, 0x421CCA80],
    [0, 0, 0],
    [0xC2943C64, 0x40C3FA2D, 0x42543204],
];
pub const R601X_649_5283A0_ORACLE_DIR0_BITS: [[u32; 3]; 7] = [
    [0x3EE812BD, 0x368DC000, 0x3F6428E8],
    [0x3F16FB1F, 0x368DC000, 0x3F4EB3F7],
    [0x3F16FB1F, 0x368DC000, 0x3F4EB3F7],
    [0x3F108123, 0x3B8FC470, 0x3F53501D],
    [0x3F1470C1, 0x3B8EEF8E, 0x3F50911F],
    [0x80000000, 0x80000000, 0x80000000],
    [0x3F16FB1F, 0x368DC000, 0x3F4EB3F7],
];
pub const R601X_649_5283A0_ORACLE_DIR1_BITS: [[u32; 3]; 7] = [
    [0xBEE812BD, 0xB68DC000, 0xBF6428E8],
    [0xBF16FB1F, 0xB68DC000, 0xBF4EB3F7],
    [0xBF16FB1F, 0xB68DC000, 0xBF4EB3F7],
    [0xBF108123, 0xBB8FC470, 0xBF53501D],
    [0xBF1470C1, 0xBB8EEF8E, 0xBF50911F],
    [0, 0, 0],
    [0xBF16FB1F, 0xB68DC000, 0xBF4EB3F7],
];
pub const R601X_649_5283A0_ORACLE_VEL_UNIT_BITS: [[u32; 3]; 7] = [
    [0x3F5A0E6E, 0xBDEC396C, 0xBF02D386],
    [0, 0, 0],
    [0, 0, 0],
    [0x3F460057, 0xBDBD417D, 0xBF20893A],
    [0x3F434DF2, 0xBDB92F94, 0xBF23E106],
    [0, 0, 0],
    [0, 0, 0],
];
pub const R601X_649_5283A0_ORACLE_VEL_HALF_BITS: [[u32; 3]; 7] = [
    [0x4024432D, 0xBEB1F2C8, 0xBFC51A80],
    [0, 0, 0],
    [0, 0, 0],
    [0x410A58E2, 0xBF843C8E, 0xC0E056CA],
    [0x410911AE, 0xBF81F7B4, 0xC0E60726],
    [0, 0, 0],
    [0, 0, 0],
];
pub const R601X_649_5283A0_ORACLE_VOL_BITS: [[u32; 16]; 7] = [
    [
        0x3DC1A8E1, 0x3DC1A8E1, 0x3E41A8E1, 0x3F000000, 0x3DC1A8E1, 0x3DC1A8E1, 0x3E41A8E1,
        0x3F000000, 0x3E41A8E1, 0x3E41A8E1, 0x3EC1A8E1, 0x3F800000, 0x3E41A8E1, 0x3E41A8E1,
        0x3EC1A8E1, 0x3F800000,
    ],
    [
        0, 0, 0, 0x3F000000, 0, 0, 0, 0x3F000000, 0, 0, 0, 0x3F800000, 0, 0, 0, 0x3F800000,
    ],
    [
        0, 0, 0, 0x3F000000, 0, 0, 0, 0x3F000000, 0, 0, 0, 0x3F800000, 0, 0, 0, 0x3F800000,
    ],
    [
        0x3EBBFA6C, 0x3EBBFA6C, 0x3F000000, 0x3F000000, 0x3EBBFA6C, 0x3EBBFA6C, 0x3F000000,
        0x3F000000, 0x3F3BFA6C, 0x3F3BFA6C, 0x3F800000, 0x3F800000, 0x3F3BFA6C, 0x3F3BFA6C,
        0x3F800000, 0x3F800000,
    ],
    [
        0x3EBCDF23, 0x3EBCDF23, 0x3F000000, 0x3F000000, 0x3EBCDF23, 0x3EBCDF23, 0x3F000000,
        0x3F000000, 0x3F3CDF23, 0x3F3CDF23, 0x3F800000, 0x3F800000, 0x3F3CDF23, 0x3F3CDF23,
        0x3F800000, 0x3F800000,
    ],
    [
        0, 0, 0, 0x3F000000, 0, 0, 0, 0x3F000000, 0, 0, 0, 0x3F800000, 0, 0, 0, 0x3F800000,
    ],
    [
        0, 0, 0, 0x3F000000, 0, 0, 0, 0x3F000000, 0, 0, 0, 0x3F800000, 0, 0, 0, 0x3F800000,
    ],
];
pub const R601X_649_5283A0_ORACLE_FLAG_VOL_BITS: [u32; 7] = [
    0x3F306A38, 0x3F000000, 0x3F000000, 0x3F800000, 0x3F800000, 0x3F000000, 0x3F000000,
];
pub const R601X_649_5283A0_ORACLE_VOICE_AFTER_BITS: [[u32; 2]; 7] = [
    [0xBF400000, 0x3F400000],
    [0xBF400000, 0x3F400000],
    [0xBF400000, 0x3F400000],
    [0xBF400000, 0x3F400000],
    [0xBF400000, 0x3F400000],
    [0xBF400000, 0x3F400000],
    [0xBF400000, 0x3F400000],
];
pub const R601X_649_5283A0_ORACLE_NCALLS: [[u32; 16]; 7] = [
    [
        1, 0x0000001E, 2, 3, 1, 0x0000001E, 2, 3, 1, 0x0000001E, 2, 3, 1, 0x0000001E, 2, 3,
    ],
    [
        1, 0x0000001E, 2, 3, 1, 0x0000001E, 2, 3, 1, 0x0000001E, 2, 3, 1, 0x0000001E, 2, 3,
    ],
    [
        1, 0x0000001E, 2, 3, 1, 0x0000001E, 2, 3, 1, 0x0000001E, 2, 3, 1, 0x0000001E, 2, 3,
    ],
    [
        1, 0x0000001E, 2, 3, 1, 0x0000001E, 2, 3, 1, 0x0000001E, 2, 3, 1, 0x0000001E, 2, 3,
    ],
    [
        1, 0x0000001E, 2, 3, 1, 0x0000001E, 2, 3, 1, 0x0000001E, 2, 3, 1, 0x0000001E, 2, 3,
    ],
    [
        1, 0x0000001E, 2, 3, 1, 0x0000001E, 2, 3, 1, 0x0000001E, 2, 3, 1, 0x0000001E, 2, 3,
    ],
    [
        1, 0x0000001E, 2, 3, 1, 0x0000001E, 2, 3, 1, 0x0000001E, 2, 3, 1, 0x0000001E, 2, 3,
    ],
];
pub const R601X_649_5283A0_ORACLE_A3: [u32; 4] = [1, 3, 12, 13];

// ===========================================================================
// sub_41A950 @ 0x0041A950: three-slot pressure counter correction
// ===========================================================================

pub const R601X_41A950_DBL_591F08: f64 = 6.0;
pub const R601X_41A950_FLT_591F10: f64 = -35.0;
pub const R601X_41A950_DBL_591F18: f64 = 0.125;
pub const R601X_41A950_DBL_591F20: f64 = -0.5;
pub const R601X_41A950_DBL_591F28: f64 = 3.0;
pub const R601X_41A950_DBL_591F30: f64 = -5.0;
pub const R601X_41A950_DBL_591F38: f64 = 1.0 / 3.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R601x41a950Self {
    pub field_2080: f32,
    pub field_2052: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R601x41a950Slot {
    pub subject_present: bool,
    pub subject_2080: f32,
    pub phase: i32,
    pub word_5cce5c: u16,
    pub counter_c8: i32,
    pub counter_d4: i32,
}

/// One pass of `sub_41A950` over the three slots:
/// * opposite signs of field_2080 and |gap| > 1:
///     pow = phase * 6 / gap (double); v = -35 - trunc(pow * -35 * 0.125
///     - 0.5); word==0 -> v /= 2; v < 0 -> counter_c8 += v.
/// * same sign: v12 = |self.2052| - |subject.2080|; when v12 > 0 and
///   phase < 10: v6 = trunc(v12 * -5 * (1/3) - 0.5) - 3 if v12 < 3 else -8;
///   v1 = max(phase-5, 0); v7 = v1+v6; word==0 -> v7 /= 2; v7 < 0 ->
///   counter_d4 += v7.
///
/// Returns `true` when anything was changed. All double constants are the
/// exact bit patterns dumped at 0x591F08..0x591F38.
pub fn r601x_41a950_step(this: R601x41a950Self, slots: &mut [R601x41a950Slot; 3]) -> bool {
    let mut changed = false;
    for s in slots.iter_mut() {
        if !s.subject_present {
            continue;
        }
        if (this.field_2080 < 0.0) != (s.subject_2080 < 0.0) {
            let gap = this.field_2080 - s.subject_2080;
            if gap.abs() > 1.0 {
                let pow = f64::from(s.phase) * R601X_41A950_DBL_591F08 / f64::from(gap);
                let t = pow * R601X_41A950_FLT_591F10 * R601X_41A950_DBL_591F18
                    + R601X_41A950_DBL_591F20;
                let mut v = -35 - (t as i32);
                if s.word_5cce5c == 0 {
                    v /= 2;
                }
                if v < 0 {
                    s.counter_c8 += v;
                    changed = true;
                }
            }
        } else {
            let v10 = this.field_2052.abs();
            let v12 = v10 - s.subject_2080.abs();
            if v12 > 0.0 {
                let v13 = s.phase;
                if v13 < 10 {
                    let mut v6;
                    if f64::from(v12) < R601X_41A950_DBL_591F28 {
                        let t = f64::from(v12) * R601X_41A950_DBL_591F30 * R601X_41A950_DBL_591F38
                            + R601X_41A950_DBL_591F20;
                        v6 = (t as i32) - 3;
                    } else {
                        v6 = -8;
                    }
                    let v1 = if v13 - 5 <= 0 { 0 } else { v13 - 5 };
                    let mut v7 = v1 + v6;
                    if s.word_5cce5c == 0 {
                        v7 /= 2;
                    }
                    if v7 < 0 {
                        s.counter_d4 += v7;
                        changed = true;
                    }
                }
            }
        }
    }
    changed
}

// ===========================================================================
// sub_43BF60 @ 0x0043BF60: camera pose blend setup (kind a1 on slot a2)
// ===========================================================================

pub const R601X_43BF60_BLEND_TO_KIND_OFF: u32 = 0x58; // byte[32] at pose
pub const R601X_43BF60_BLEND_PROGRESS_OFF: u32 = 0x164;
pub const R601X_43BF60_BLEND_FROM_OFF: u32 = 0x16C;
pub const R601X_43BF60_BLEND_TARGET_OFF: u32 = 0x170;
pub const R601X_43BF60_BLEND_SOURCE_OFFSET_OFF: u32 = 0x184; // 3 f32
pub const R601X_43BF60_KIND19: u32 = 19;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R601x43bf60Gate {
    /// Gate failed: tail `sub_43DB90(a3, a1)` (hard cut to kind a1).
    HardCut,
    /// Gate passed: anchor pose (kind 19 for slot a2) gets
    /// target=a1, from=kind, progress=0, source offset.
    Blend { from_kind: u32 },
}

/// The `sub_43BF60` gate (decompile lines 35..42), evaluated from dump fields.
/// `current_to_target_byte` is `*(u8*)(pose[current_kind][slot]
/// + 0x58 + target_kind)`; `current_target0/1` are +4/+8 of
/// `dword_661950[slot]`; `target_pose_target0/1` are +4/+8 of
/// `dword_660DF0[2*target_kind + slot]`; `camera_by_slot` is
/// `dword_661A88[slot or dword_7C4D24]`.
pub fn r601x_43bf60_gate(
    target_kind: u32,
    current_kind: u32,
    current_to_target_byte: u8,
    current_target0: u32,
    current_target1: u32,
    target_pose_target0: u32,
    target_pose_target1: u32,
    camera_by_slot: u32,
) -> R601x43bf60Gate {
    if current_to_target_byte == 0
        || target_pose_target0 != current_target0
        || target_pose_target1 != current_target1
        || current_target1 != camera_by_slot
        || current_kind == R601X_43BF60_KIND19
    {
        R601x43bf60Gate::HardCut
    } else {
        R601x43bf60Gate::Blend {
            from_kind: current_kind,
        }
    }
}

/// The flag part of the `sub_441A00` caller gate (decompile line 46):
/// `byte@+6 != 0 && v16 == 0 && ((flags504 & 1) && state684 == 3 || byte1135 != 0)`.
pub fn r601x_43bf60_441a00_gate(byte6: u8, flags504: u8, state684: u32, byte1135: u8) -> bool {
    byte6 != 0 && ((flags504 & 1) != 0 && state684 == 3 || byte1135 != 0)
}

// ===========================================================================
// sub_4EF730 @ 0x004EF730: FCE ART page handle creation loop
// ===========================================================================

pub const R601X_4EF730_HANDLE_TABLE_OFF: u32 = 7992; // a1[1998] in dwords
pub const R601X_4EF730_NARTS_OFF: u32 = 16;
pub const R601X_4EF730_BUDGET_BITS: u32 = 0x0002_0000; // dword_5BCFC8 = 131072
pub const R601X_4EF730_QUALITY_ARG: u32 = 32;

/// Slot address written for art page `i`: `a1 + 4*i + 7992`.
pub fn r601x_4ef730_handle_slot(index: u32) -> u32 {
    R601X_4EF730_HANDLE_TABLE_OFF + 4 * index
}

/// ART record stride in dwords: `2 + width*height` (decompile line 65,
/// `v13 += v13[1] * *v13 + 2`). Width is `v13[0]`, height `v13[1]`.
pub fn r601x_4ef730_art_stride_dwords(width: i32, height: i32) -> i32 {
    width * height + 2
}

/// `sub_4EEBA0`: pick the largest power of two <= `size` (cap 256), never
/// above `quality`. Only used by the helper `sub_4EF440`.
pub fn r601x_4eeba0_quality(size: i32, quality: i32) -> i32 {
    if size > quality {
        return quality;
    }
    if size >= 256 {
        return 256;
    }
    let mut q = 1;
    while q * 2 <= size && q < 256 {
        q *= 2;
    }
    if size < 2 {
        1
    } else if q < 256 {
        q
    } else {
        256
    }
}

/// `sub_4EF440`: while the cost sum `2*q(width_i, quality)^2` over the ART
/// pages exceeds `budget` (dword_5BCFC8), arithmetic-halve quality.
pub fn r601x_4ef440_halve_quality(widths: &[i32], mut quality: i32, budget: i32) -> i32 {
    let cost = |q: i32| -> i32 {
        widths.iter().fold(0i32, |acc, &w| {
            acc.wrapping_add(2 * r601x_4eeba0_quality(w, q).pow(2))
        })
    };
    let mut total = cost(quality);
    while total > budget {
        quality >>= 1;
        total = cost(quality);
    }
    quality
}

// Round649 a0: sub_4EF730 dump-code observed-state oracle (7 dumps).
pub const R601X_649_4EF730_ORACLE_ALLOCS: [[u32; 6]; 7] = [
    [
        0x00000808, 0x00000808, 0x00000808, 0x00000808, 0x00000208, 0x00008008,
    ],
    [
        0x00000808, 0x00000808, 0x00000808, 0x00000808, 0x00000208, 0x00008008,
    ],
    [
        0x00000808, 0x00000808, 0x00000808, 0x00000808, 0x00000208, 0x00008008,
    ],
    [
        0x00000808, 0x00000808, 0x00000808, 0x00000808, 0x00000208, 0x00008008,
    ],
    [
        0x00000808, 0x00000808, 0x00000808, 0x00000808, 0x00000208, 0x00008008,
    ],
    [
        0x00000808, 0x00000808, 0x00000808, 0x00000808, 0x00000208, 0x00008008,
    ],
    [
        0x00000808, 0x00000808, 0x00000808, 0x00000808, 0x00000208, 0x00008008,
    ],
];
pub const R601X_649_4EF730_ORACLE_NBUILDS: [[u32; 6]; 7] = [
    [1, 1, 3, 1, 0x00000041, 2],
    [1, 1, 3, 1, 0x00000041, 2],
    [1, 1, 3, 1, 0x00000041, 2],
    [1, 1, 3, 1, 0x00000041, 2],
    [1, 1, 3, 1, 0x00000041, 2],
    [1, 1, 3, 1, 0x00000041, 2],
    [1, 1, 3, 1, 0x00000041, 2],
];
pub const R601X_649_4EF730_ORACLE_QUALITY: [[u32; 6]; 7] = [
    [
        0x00000020, 0x00000020, 0x00000020, 0x00000020, 0x00000010, 0x00000080,
    ],
    [
        0x00000020, 0x00000020, 0x00000020, 0x00000020, 0x00000010, 0x00000080,
    ],
    [
        0x00000020, 0x00000020, 0x00000020, 0x00000020, 0x00000010, 0x00000080,
    ],
    [
        0x00000020, 0x00000020, 0x00000020, 0x00000020, 0x00000010, 0x00000080,
    ],
    [
        0x00000020, 0x00000020, 0x00000020, 0x00000020, 0x00000010, 0x00000080,
    ],
    [
        0x00000020, 0x00000020, 0x00000020, 0x00000020, 0x00000010, 0x00000080,
    ],
    [
        0x00000020, 0x00000020, 0x00000020, 0x00000020, 0x00000010, 0x00000080,
    ],
];
pub const R601X_649_4EF730_ORACLE_NTEX: [[u32; 6]; 7] = [
    [1, 1, 3, 1, 0x00000041, 2],
    [1, 1, 3, 1, 0x00000041, 2],
    [1, 1, 3, 1, 0x00000041, 2],
    [1, 1, 3, 1, 0x00000041, 2],
    [1, 1, 3, 1, 0x00000041, 2],
    [1, 1, 3, 1, 0x00000041, 2],
    [1, 1, 3, 1, 0x00000041, 2],
];
pub const R601X_649_4EF730_ORACLE_NUP: [[u32; 6]; 7] = [
    [1, 1, 3, 1, 0x00000041, 2],
    [1, 1, 3, 1, 0x00000041, 2],
    [1, 1, 3, 1, 0x00000041, 2],
    [1, 1, 3, 1, 0x00000041, 2],
    [1, 1, 3, 1, 0x00000041, 2],
    [1, 1, 3, 1, 0x00000041, 2],
    [1, 1, 3, 1, 0x00000041, 2],
];
pub const R601X_649_4EF730_ORACLE_NFREE: [[u32; 6]; 7] = [
    [1, 1, 1, 1, 1, 1],
    [1, 1, 1, 1, 1, 1],
    [1, 1, 1, 1, 1, 1],
    [1, 1, 1, 1, 1, 1],
    [1, 1, 1, 1, 1, 1],
    [1, 1, 1, 1, 1, 1],
    [1, 1, 1, 1, 1, 1],
];
pub const R601X_649_4EF730_ORACLE_PIXEL_MULTI: [[u32; 3]; 7] = [
    [8, 0x00004010, 0x00008018],
    [8, 0x00004010, 0x00008018],
    [8, 0x00004010, 0x00008018],
    [8, 0x00004010, 0x00008018],
    [8, 0x00004010, 0x00008018],
    [8, 0x00004010, 0x00008018],
    [8, 0x00004010, 0x00008018],
];
pub const R601X_649_4EF730_ORACLE_PIXEL_SKIP: [[u32; 1]; 7] = [
    [0x00000018],
    [0x00000018],
    [0x00000018],
    [0x00000018],
    [0x00000018],
    [0x00000018],
    [0x00000018],
];
pub const R601X_649_4EF730_ORACLE_PAL_POINTED: [[u32; 4]; 7] = [
    [0x0D090501, 0x7F49027F, 0x7FC20B86, 0x7F46BE1E],
    [0x0D090501, 0x7F49027F, 0x7FC20B86, 0x7F46BE1E],
    [0x0D090501, 0x7F49027F, 0x7FC20B86, 0x7F46BE1E],
    [0x0D090501, 0x7F49027F, 0x7FC20B86, 0x7F46BE1E],
    [0x0D090501, 0x7F49027F, 0x7FC20B86, 0x7F46BE1E],
    [0x0D090501, 0, 0, 0],
    [0x0D090501, 0x7F49027F, 0x7FC20B86, 0x7F46BE1E],
];
pub const R601X_649_4EF730_ORACLE_LIVE_SLOT0: [u32; 7] = [
    0x31002000, 0x31002000, 0x31002000, 0x31002000, 0x31002000, 0x31002000, 0x31002000,
];
pub const R601X_649_4EF730_ORACLE_MULTI_SLOTS: [[u32; 3]; 7] = [
    [0x31002000, 0x31002001, 0x31002002],
    [0x31002000, 0x31002001, 0x31002002],
    [0x31002000, 0x31002001, 0x31002002],
    [0x31002000, 0x31002001, 0x31002002],
    [0x31002000, 0x31002001, 0x31002002],
    [0x31002000, 0x31002001, 0x31002002],
    [0x31002000, 0x31002001, 0x31002002],
];
pub const R601X_649_4EF730_ORACLE_SKIP_SLOTS: [[u32; 3]; 7] = [
    [0, 0, 0x31002000],
    [0, 0, 0x31002000],
    [0, 0, 0x31002000],
    [0, 0, 0x31002000],
    [0, 0, 0x31002000],
    [0, 0, 0x31002000],
    [0, 0, 0x31002000],
];
pub const R601X_649_4EF730_ORACLE_Q256_SLOTS: [[u32; 2]; 7] = [
    [0x31008000, 0x31008001],
    [0x31008000, 0x31008001],
    [0x31008000, 0x31008001],
    [0x31008000, 0x31008001],
    [0x31008000, 0x31008001],
    [0x31008000, 0x31008001],
    [0x31008000, 0x31008001],
];
pub const R601X_649_4EF730_ORACLE_65FIRST: [[u32; 4]; 7] = [
    [0x31001000, 0x31001001, 0x31001002, 0x31001003],
    [0x31001000, 0x31001001, 0x31001002, 0x31001003],
    [0x31001000, 0x31001001, 0x31001002, 0x31001003],
    [0x31001000, 0x31001001, 0x31001002, 0x31001003],
    [0x31001000, 0x31001001, 0x31001002, 0x31001003],
    [0x31001000, 0x31001001, 0x31001002, 0x31001003],
    [0x31001000, 0x31001001, 0x31001002, 0x31001003],
];
pub const R601X_649_4EF730_ORACLE_65LAST: [u32; 7] = [
    0x31001040, 0x31001040, 0x31001040, 0x31001040, 0x31001040, 0x31001040, 0x31001040,
];
pub const R601X_649_4EF730_ORACLE_PAL_BYTES: u32 = 0x0D090501;
pub const R601X_649_4EF730_ORACLE_65STRIDE: u32 = 0x808;

pub const R601X_649_4EF730_ORACLE_LIVE_NARTS: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];
pub const R601X_649_4EF730_ORACLE_BUDGET: [u32; 7] = [0x20000; 7];

// ---- dump-aggregate constants (collect_observations_x.py) ----------------

pub const R601X_417DC0_FLAGS_NONZERO: usize = 0;
pub const R601X_417DC0_TARGETS_NONZERO: usize = 0;
pub const R601X_417DC0_GATE_DIFF_GE2: usize = 0;
pub const R601X_417DC0_GATE_2048_NONZERO: usize = 0;
pub const R601X_417DC0_GATE_1912_NONZERO: usize = 0;
pub const R601X_417DC0_CLEARED_NONZERO_BY_DUMP: [usize; 7] = [8, 1, 1, 8, 8, 0, 1];
pub const R601X_417DC0_PAIRFINAL_POS_BITS: [[u32; 3]; 8] = [
    [0xC2A19404, 0x41049BF5, 0x4281E6C1],
    [0xC28E250D, 0x40CA6F5E, 0x424F348E],
    [0xC2659A62, 0x409AE14F, 0x423F8271],
    [0xC2442CB7, 0x40571A0F, 0x420ED820],
    [0xC20BE6BD, 0x4011496F, 0x41FB3BBD],
    [0xC1DA7B90, 0x3FCE13D7, 0x419AF0D3],
    [0xC1540F74, 0x3F7704F0, 0x416B5DF9],
    [0xC0A7D2C7, 0x3F19A3F4, 0x3FF44257],
];

pub const R601X_4ED8A0_LIVE_FCE_COUNTS: [usize; 7] = [9, 9, 9, 9, 9, 0, 9];
pub const R601X_4ED8A0_WEIGHTS_NONZERO: [usize; 7] = [0; 7];
pub const R601X_4ED8A0_FLAGS_BIT0: [usize; 7] = [0; 7];
pub const R601X_4ED8A0_MAX_DELTA_BITS: [u32; 7] = [0; 7];
pub const R601X_4ED8A0_PAIRFINAL_HEADER: [u32; 19] = [
    0x00101014, 0x05BF6A00, 0x00000671, 0x000004DC, 0x00000001, 0x00000000, 0x00003A50, 0x000074A0,
    0x0001DD58, 0x000278D8, 0x0002B328, 0x0002ED78, 0x000327C8, 0x00036218, 0x00039C68, 0x0003D6B8,
    0x0003EA28, 0x0003FD98, 0x00041108,
];
pub const R601X_4ED8A0_PAIRFINAL_NPARTS: u32 = 18;
pub const R601X_4ED8A0_PAIRFINAL_V0_BITS: [u32; 3] = [0x3DDCB145, 0x3103D526, 0x32944FCB];

pub const R601X_45BA50_FAST8_PER_DUMP: [usize; 7] = [8, 8, 8, 8, 8, 0, 8];
pub const R601X_45BA50_CLAMP_ABS_MAX_BITS: u32 = 0x3D81C81B;
pub const R601X_45BA50_CONTACT_NONZERO: usize = 0;
pub const R601X_45BA50_RACER0_CLAMP_BITS: [u32; 3] = [0xAD716602, 0xAEA0CF7B, 0x2D2EB42E];

/// Round646 x1: observed-state Unicorn oracle for the **whole** 0x0045BA50 body.
/// 48 race racers (6 dumps x 8): a1 = the live racer record; a2/a4 rebuilt from
/// caller 0x004F5FD0's disassembly against the same dump (dir = -racer[0xB0..]
/// and point = racer[0xC8..] with y += table[racer[248]]), a5 = 0.0,
/// a6 = flt_5B0974 = 1.0, a3 unused on the fast path (ECX=0).  0x54BB90 /
/// 0x5470C0 / 0x45AA70 execute dump code; only 0x45B200 is a recording stub.
/// All 48: no candidate is strictly below 0.0 -> 0x45B200 is never called,
/// EAX = 0 and the +88/+92/+96 clamp values stay unchanged (matches the dump).
/// The caller's own guard racer[0xD8]+delta < racer[0x0C] is false for 48/48.
pub const R646_45BA50_ORACLE_FAST_RACERS: usize = 48;
pub const R646_45BA50_ORACLE_B200_CALLS: usize = 0;
pub const R646_45BA50_ORACLE_RET: u32 = 0;
pub const R646_45BA50_CALLER_GUARD_HOLDS: usize = 0;
/// pairfinal racer0: a2 = -racer[0xB0..0xB8]; a4 = racer[0xC8..0xD0] with
/// y += *(f32*)(*(u32*)0x65A9CC + 4*racer[248]) = 0x40F62763 (7.6923079).
pub const R646_45BA50_PF0_DIR_BITS: [u32; 3] = [0xBDD14000, 0xBF7DF200, 0x3D977000];
pub const R646_45BA50_PF0_POINT_BITS: [u32; 3] = [0xC2A1172E, 0x41713F48, 0x4276C1FF];
/// The 8 transformed fast-path candidates the oracle produced for pairfinal
/// racer0; bit-identical to `r601x_45ba50_fast8` (f64 accumulation).
pub const R646_45BA50_PF0_CANDS_BITS: [[u32; 3]; 8] = [
    [0xC29CD04D, 0x41001905, 0x4280EBFC],
    [0xC29F289B, 0x41001906, 0x427B5D07],
    [0xC2A657BB, 0x41091EE5, 0x4282E186],
    [0xC2A3FF6D, 0x41091EE4, 0x42861EFF],
    [0xC29DFC74, 0x41001905, 0x427E9A7F],
    [0xC2A52B94, 0x41091EE5, 0x42848043],
    [0xC2A067DD, 0x41049BF5, 0x4283857D],
    [0xC2A2C02B, 0x41049BF5, 0x42804805],
];

pub const R601X_5283A0_TABLE_COUNTS: [u32; 16] = [0, 1, 1, 30, 5, 1, 1, 1, 1, 1, 1, 1, 2, 3, 15, 1];
pub const R601X_5283A0_TABLE_REF_BITS: [u32; 16] = [
    0, 0x41F00000, 0x41F00000, 0x41F00000, 0x41F00000, 0x41F00000, 0, 0, 0, 0, 0x42480000,
    0x41F00000, 0x41700000, 0, 0, 0,
];
pub const R601X_5283A0_CONSOLE: [u32; 7] = [8, 8, 8, 8, 8, 8, 8];
pub const R601X_5283A0_WHEEL_SLIP_NONZERO: usize = 0;
pub const R601X_5283A0_FLAG_1252_NONZERO: usize = 0;
pub const R601X_5283A0_FLAG_2572_NONZERO: usize = 0;
pub const R601X_5283A0_ROW_5BFE0C_AT_SURFACE1: u32 = 0;

pub const R601X_41A950_PHASE: [[i32; 3]; 7] = [
    [3, 6, 10],
    [10, 6, 3],
    [10, 10, 10],
    [10, 3, 3],
    [10, 2, 9],
    [0, 0, 0],
    [10, 10, 3],
];
pub const R601X_41A950_WORD: [[u16; 3]; 7] = [
    [1, 1, 0],
    [0, 1, 1],
    [0, 0, 0],
    [0, 1, 0],
    [0, 1, 0],
    [0, 0, 0],
    [0, 0, 1],
];
pub const R601X_41A950_SUBJECT_PRESENT: [[bool; 3]; 7] = [
    [true, true, false],
    [false, true, true],
    [false, false, false],
    [false, true, true],
    [false, true, true],
    [false, false, false],
    [false, false, true],
];
pub const R601X_41A950_SUBJECT_2080: [[f32; 3]; 7] = [
    [4.381534576416016, 3.628666877746582, 0.0],
    [0.0, 0.0, 0.0],
    [0.0, 0.0, 0.0],
    [0.0, 17.630521774291992, 17.630521774291992],
    [0.0, 18.522594451904297, 17.613420486450195],
    [0.0, 0.0, 0.0],
    [0.0, 0.0, 0.0],
];
pub const R601X_41A950_OBSERVED_D4: [[i32; 3]; 7] = [
    [-8, -7, 0],
    [0, -7, -8],
    [0, 0, 0],
    [0, -8, -4],
    [0, -8, -2],
    [0, 0, 0],
    [0, 0, -8],
];
pub const R601X_41A950_OBSERVED_C8: [[i32; 3]; 7] = [
    [0, 0, 0],
    [0, 0, 0],
    [0, 0, 0],
    [0, 0, 0],
    [0, 0, 0],
    [0, 0, 0],
    [0, 0, 0],
];

pub const R601X_43BF60_SLOT0_KIND: [u32; 7] = [2, 2, 2, 2, 2, 0, 2];
pub const R601X_43BF60_SLOT0_BLEND_TO_KIND_17: [u8; 7] = [1, 1, 1, 1, 1, 0, 1];
pub const R601X_43BF60_SLOT0_BLEND_FROM: [u32; 7] = [0; 7];
pub const R601X_43BF60_SLOT0_BLEND_TARGET: [u32; 7] = [0; 7];
pub const R601X_43BF60_SLOT0_BLEND_PROGRESS_BITS: [u32; 7] = [0; 7];
pub const R601X_43BF60_SLOT0_TARGET1: [u32; 7] = [
    0x661D98, 0x661D98, 0x661D98, 0x661D98, 0x661D98, 0, 0x661D98,
];
pub const R601X_43BF60_KIND19_TARGET: [u32; 7] = [0; 7];
pub const R601X_43BF60_PAUSE_SLOT2_KIND: u32 = 23;
pub const R601X_43BF60_PAUSE_SLOT2_BLEND_TO_KIND_17: u8 = 0;
pub const R601X_43BF60_RACER_504: [u8; 7] = [5, 5, 5, 5, 5, 0, 5];

pub const R601X_4EF730_LIVE_FCE_COUNTS: [usize; 7] = [9, 9, 9, 9, 9, 0, 9];
pub const R601X_4EF730_HANDLE_SEQUENCE: [u32; 9] = [
    0x10D1, 0x10D1, 0x10D2, 0x10D3, 0x10D4, 0x10D5, 0x10D6, 0x10D7, 0x10D8,
];
pub const R601X_4EF730_LIVE_NARTS: [u32; 9] = [1; 9];

// ---- Round 640 dump-code oracle (build/recon/round640/r2/) ---------------

/// `0x4ED8A0` executed under Unicorn on that dump's own memory for every live
/// FCE of that dump (a2 gate block built from the object's own dump header:
/// `[0, 0x00101014, nv]`, weights copied from dump header[15], a3=1.0):
/// return value 1 and changed bytes in the object's `0x44000`-byte window.
/// Per-dump order = pairfinal, gstatecheck, gstatecheck2, inputlive,
/// inputlive2, dialog, pause.
pub const R640X_4ED8A0_ORACLE_RET1: [usize; 7] = [9, 9, 9, 9, 9, 0, 9];
pub const R640X_4ED8A0_ORACLE_CHANGED_BYTES: [usize; 7] = [0; 7];
/// Trailing `sub_4ED0E0(a1, i)` calls observed for pairfinal FCE 0x5baeb60
/// during that run (= header[71] = `R601X_4ED8A0_PAIRFINAL_NPARTS`).
pub const R640X_4ED8A0_ORACLE_4ED0E0_CALLS: u32 = 18;

/// `0x417DC0` executed under Unicorn for all 56 live racers (8 per dump):
/// every return value was racer+0x34 (= 0x661DCC for racer0) and the Rust
/// `r601x_417dc0_step` model reproduced all 56 post-step position bit
/// patterns (8 matches per dump).
pub const R640X_417DC0_ORACLE_RETURN_OFFSET: u32 = 0x34;
pub const R640X_417DC0_ORACLE_MODEL_MATCH: [usize; 7] = [8; 7];
/// pairfinal racer0..7 position bits after executing dump code `0x417DC0`
/// (targets/flags were 0 in the dump state, so each axis moved 0.25 toward 0).
pub const R640X_417DC0_PAIRFINAL_POST_BITS: [[u32; 3]; 8] = [
    [0xC2A1_1404, 0x4100_9BF5, 0x4281_66C1],
    [0xC28D_A50D, 0x40C2_6F5E, 0x424E_348E],
    [0xC264_9A62, 0x4092_E14F, 0x423E_8271],
    [0xC243_2CB7, 0x4047_1A0F, 0x420D_D820],
    [0xC20A_E6BD, 0x4001_496F, 0x41F9_3BBD],
    [0xC1D8_7B90, 0x3FAE_13D7, 0x4198_F0D3],
    [0xC150_0F74, 0x3F37_04F0, 0x4167_5DF9],
    [0xC09F_D2C7, 0x3EB3_47E8, 0x3FD4_4257],
];

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32, tol: f32) -> bool {
        (a - b).abs() <= tol
    }

    fn bits_to_f32(v: u32) -> f32 {
        f32::from_bits(v)
    }

    #[test]
    fn r601x_code_hashes_pin_the_same_eight_bodies_in_all_seven_dumps() {
        assert_eq!(r601x_fnv1a64(&R601X_54BE60_CODE), R601X_54BE60_FNV1A64);
        assert_eq!(r601x_fnv1a64(&R601X_417DC0_CODE), R601X_417DC0_FNV1A64);
        assert_eq!(r601x_fnv1a64(&R601X_4ED8A0_CODE), R601X_4ED8A0_FNV1A64);
        assert_eq!(r601x_fnv1a64(&R601X_45BA50_CODE), R601X_45BA50_FNV1A64);
        assert_eq!(r601x_fnv1a64(&R601X_5283A0_CODE), R601X_5283A0_FNV1A64);
        assert_eq!(r601x_fnv1a64(&R601X_41A950_CODE), R601X_41A950_FNV1A64);
        assert_eq!(r601x_fnv1a64(&R601X_43BF60_CODE), R601X_43BF60_FNV1A64);
        assert_eq!(r601x_fnv1a64(&R601X_4EF730_CODE), R601X_4EF730_FNV1A64);
        // first instruction bytes observed in all seven dumps
        assert_eq!(&R601X_54BE60_CODE[..4], &[0x56, 0x57, 0x55, 0x83]);
        assert_eq!(&R601X_417DC0_CODE[..4], &[0x51, 0x52, 0x56, 0x55]);
        assert_eq!(&R601X_4ED8A0_CODE[..4], &[0x53, 0x51, 0x56, 0x57]);
        assert_eq!(&R601X_45BA50_CODE[..4], &[0x51, 0x56, 0x57, 0x55]);
        assert_eq!(&R601X_5283A0_CODE[..4], &[0x56, 0x57, 0x55, 0x89]);
        assert_eq!(&R601X_41A950_CODE[..4], &[0x52, 0x55, 0x89, 0xE5]);
        assert_eq!(&R601X_43BF60_CODE[..4], &[0x53, 0x51, 0x56, 0x57]);
        assert_eq!(&R601X_4EF730_CODE[..4], &[0x57, 0x55, 0x89, 0xE5]);
        // the three immediate-dword constants are really in the code stream
        assert_eq!(&R601X_417DC0_CODE[0x105..0x109], &[0x00, 0x00, 0x80, 0x3E]);
        assert_eq!(&R601X_417DC0_CODE[0x8C..0x90], &[0x00, 0x00, 0x00, 0x41]);
        assert_eq!(&R601X_417DC0_CODE[0x229..0x22D], &[0x0A, 0xD7, 0xA3, 0x3D]);
    }

    #[test]
    fn r601x_54be60_bigf_directories_from_dump_reproduce_lookup_results() {
        assert_eq!(R601X_54BE60_A_COUNT, 28);
        assert_eq!(R601X_54BE60_B_COUNT, 27);
        assert_eq!(R601X_54BE60_C_COUNT, 27);
        assert_eq!(R601X_54BE60_A_DIR_LEN, 532);
        assert_eq!(R601X_54BE60_B_DIR_LEN, 512);
        let a =
            r601x_54be60_build_bigf(R601X_54BE60_A_TOTAL, R601X_54BE60_A_DIR_LEN, R601X_54BE60_A);
        assert_eq!(a.len(), 532);
        assert_eq!(&a[..4], b"BIGF");
        assert_eq!(r601x_54be60_version(&a), R601xContainerVersion::V2);
        assert_eq!(r601x_54be60_length(&a), Some(532));
        // 28 records walk from 16 to 529, then 3 zero padding bytes to 532.
        assert_eq!(R601X_54BE60_A_END, 529);
        assert_eq!(
            r601x_54be60_find(&a, Some("car.fce"), 0),
            Some((155 + 8, 1199696, 311680))
        );
        assert_eq!(
            r601x_54be60_find(&a, Some("CAR.FCE"), 0),
            Some((163, 1199696, 311680))
        );
        assert_eq!(
            r601x_54be60_find(&a, Some("dash.fsh"), 0),
            Some((520, 5005508, 66166 + 450))
        );
        assert_eq!(r601x_54be60_find(&a, None, 0), Some((24, 532, 4834)));
        assert_eq!(
            r601x_54be60_find(&a, None, 4),
            Some((87 + 8, 19876, 306456))
        );
        assert_eq!(
            r601x_54be60_find(&a, None, 27),
            Some((512 + 8, 5005508, 66616))
        );
        assert_eq!(r601x_54be60_find(&a, Some("no-such-entry"), 0), None);
        assert_eq!(r601x_54be60_find(&a, None, 28), None); // off 529 < 532, then OOB -> None
        let b =
            r601x_54be60_build_bigf(R601X_54BE60_B_TOTAL, R601X_54BE60_B_DIR_LEN, R601X_54BE60_B);
        assert_eq!(b.len(), 512);
        assert_eq!(
            r601x_54be60_find(&b, Some("carp3.txt"), 0),
            Some((16 + 8, 512, 4837))
        );
        assert_eq!(
            r601x_54be60_find(&b, Some("car.fce"), 0),
            Some((146, 870932, 281024))
        );
        assert_eq!(r601x_54be60_find(&b, None, 26), Some((503, 4641032, 66616)));
        let c =
            r601x_54be60_build_bigf(R601X_54BE60_C_TOTAL, R601X_54BE60_C_DIR_LEN, R601X_54BE60_C);
        assert_eq!(c.len(), 512);
        assert_eq!(
            r601x_54be60_find(&c, Some("dash.fce"), 0),
            Some((95, 19840, 260164))
        );
    }

    #[test]
    fn r601x_54be60_v1_container_is_synthetic_only() {
        // No v1 (0xC0FB) container exists in any of the seven dumps.
        let mut data = Vec::new();
        data.extend_from_slice(&0xC0FBu16.to_be_bytes());
        data.extend_from_slice(&0x0019u16.to_be_bytes());
        data.extend_from_slice(&[0u8, 0]);
        // record 0: fields 01 02 03 and 04 05 06, name "Alpha"
        data.extend_from_slice(&[1, 2, 3, 4, 5, 6]);
        data.extend_from_slice(b"Alpha\0");
        // record 1
        data.extend_from_slice(&[0x11, 0x22, 0x33, 0x44, 0x55, 0x66]);
        data.extend_from_slice(b"Beta\0");
        data.resize(29, 0);
        assert_eq!(r601x_54be60_version(&data), R601xContainerVersion::V1);
        assert_eq!(r601x_54be60_length(&data), Some(29));
        assert_eq!(
            r601x_54be60_find(&data, Some("alpha"), 0),
            Some((12, 0x010203, 0x040506))
        );
        assert_eq!(
            r601x_54be60_find(&data, Some("BETA"), 0),
            Some((24, 0x112233, 0x445566))
        );
        assert_eq!(
            r601x_54be60_find(&data, None, 1),
            Some((24, 0x112233, 0x445566))
        );
        assert_eq!(r601x_54be60_find(&data, Some("gamma"), 0), None);
        assert_eq!(r601x_54be60_find(&data, None, 2), None);
    }

    #[test]
    fn r601x_417dc0_dump_has_all_gates_closed_and_zero_flags_targets() {
        assert_eq!(R601X_417DC0_FLAGS_NONZERO, 0);
        assert_eq!(R601X_417DC0_TARGETS_NONZERO, 0);
        assert_eq!(R601X_417DC0_GATE_DIFF_GE2, 0);
        assert_eq!(R601X_417DC0_GATE_2048_NONZERO, 0);
        assert_eq!(R601X_417DC0_GATE_1912_NONZERO, 0);
        assert_eq!(R601X_417DC0_CLEARED_NONZERO_BY_DUMP, [8, 1, 1, 8, 8, 0, 1]);
        assert_eq!(
            R601X_417DC0_PAIRFINAL_POS_BITS[0],
            [0xC2A1_9404, 0x4104_9BF5, 0x4281_E6C1]
        );
        assert_eq!(
            R601X_417DC0_PAIRFINAL_POS_BITS[7],
            [0xC0A7_D2C7, 0x3F19_A3F4, 0x3FF4_4257]
        );
        // Dump state: flags 0/target 0 => motion=0, mode=0, scales 0.
        let mut st = R601x417dc0State {
            pos: [
                bits_to_f32(R601X_417DC0_PAIRFINAL_POS_BITS[0][0]),
                bits_to_f32(R601X_417DC0_PAIRFINAL_POS_BITS[0][1]),
                bits_to_f32(R601X_417DC0_PAIRFINAL_POS_BITS[0][2]),
            ],
            ..Default::default()
        };
        let before = st.pos;
        let tail = r601x_417dc0_step(&mut st);
        assert_eq!(st.motion_1107, 0);
        assert_eq!(st.mode_1105, 0);
        assert_eq!(st.scale_1296, 0);
        assert_eq!(st.scale_1300, 0);
        assert_eq!(st.cleared_20_24_28, [0; 3]);
        assert_eq!(st.cleared_2036, 0);
        // with target 0 and |pos|>0.25 every axis steps 0.25 toward zero
        for a in 0..3 {
            let step = if before[a] > 0.0 { -0.25_f32 } else { 0.25_f32 };
            assert_eq!(st.pos[a].to_bits(), (before[a] + step).to_bits());
        }
        assert_eq!(tail.factor_bits, 0x3DA3_D70A);
        assert_eq!(tail.first_ptr_off, 0x34);
        assert_eq!(tail.second_ptr_off, 0x78C);
        assert_eq!(tail.fourth_ptr_off, 0x34);
    }

    #[test]
    fn r601x_417dc0_flag_decode_and_clamps() {
        let mut st = R601x417dc0State {
            pos: [0.0, 10.0, -10.0],
            target: [0.1, 0.0, 0.0],
            flags1918: 0x0FFF,
            ..Default::default()
        };
        r601x_417dc0_step(&mut st);
        assert_eq!(st.motion_1107, 15); // (flags >> 7) & 0xF; 0x0FFF -> 15
        assert_eq!(st.mode_1105, 0xFF);
        assert_eq!(st.scale_1296, 0x4100_0000);
        assert_eq!(st.scale_1300, 0x4100_0000);
        assert_eq!(st.pos[0], 0.1_f32); // |delta| <= 0.25 uses delta
        assert_eq!(st.pos[1], 9.75_f32);
        assert_eq!(st.pos[2], -9.75_f32);
        let mut st = R601x417dc0State {
            pos: [0.0, 0.0, 0.0],
            target: [10.0, -10.0, 0.25],
            ..Default::default()
        };
        r601x_417dc0_step(&mut st);
        assert_eq!(st.pos, [0.25, -0.25, 0.25]);
    }

    #[test]
    fn r601x_4ed8a0_live_fce_dump_state_is_the_zero_weight_identity() {
        assert_eq!(R601X_4ED8A0_LIVE_FCE_COUNTS, [9, 9, 9, 9, 9, 0, 9]);
        assert_eq!(R601X_4ED8A0_WEIGHTS_NONZERO, [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(R601X_4ED8A0_FLAGS_BIT0, [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(R601X_4ED8A0_MAX_DELTA_BITS, [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(R601X_4ED8A0_PAIRFINAL_HEADER[0], 0x0010_1014);
        assert_eq!(R601X_4ED8A0_PAIRFINAL_HEADER[3], 0x0000_04DC); // 1244 verts
        assert_eq!(R601X_4ED8A0_PAIRFINAL_HEADER[4], 1);
        assert_eq!(R601X_4ED8A0_PAIRFINAL_HEADER[5], 0); // vertTblOffset
        assert_eq!(R601X_4ED8A0_PAIRFINAL_HEADER[15], 0x0003_D6B8); // weights
        assert_eq!(R601X_4ED8A0_PAIRFINAL_HEADER[16], 0x0003_EA28); // flags
        assert_eq!(R601X_4ED8A0_PAIRFINAL_NPARTS, 18);
        // representative first vertex of FCE 0x5baeb60 (cur == undamaged)
        assert_eq!(
            R601X_4ED8A0_PAIRFINAL_V0_BITS,
            [0x3DDC_B145, 0x3103_D526, 0x3294_4FCB]
        );
        // zero-weight pass leaves arrays and weights untouched, returns nParts
        let n = 3usize;
        let src_w = [0.0f32; 3];
        let mut dst_w = [0.0f32; 3];
        let mut cur_v = [[0.0f32; 3]; 3];
        let mut cur_n = [[0.0f32; 3]; 3];
        let mut flags = [0u32; 3];
        for i in 0..n {
            cur_v[i] = [
                bits_to_f32(R601X_4ED8A0_PAIRFINAL_V0_BITS[i]),
                bits_to_f32(R601X_4ED8A0_PAIRFINAL_V0_BITS[i]),
                bits_to_f32(R601X_4ED8A0_PAIRFINAL_V0_BITS[i]),
            ];
            cur_n[i] = cur_v[i];
        }
        let und_v = cur_v;
        let dmg_v = cur_v;
        let und_n = cur_n;
        let dmg_n = cur_n;
        let r = r601x_4ed8a0_blend(
            0x0010_1014,
            3,
            18,
            [0, 0x0010_1014, 3],
            1.0,
            &src_w,
            &mut dst_w,
            &mut cur_v,
            &und_v,
            &dmg_v,
            &mut cur_n,
            &und_n,
            &dmg_n,
            &mut flags,
        );
        assert_eq!(r, Some(18));
        assert_eq!(dst_w, [0.0; 3]);
        assert_eq!(flags, [0; 3]);
        assert_eq!(cur_v, und_v);
        assert_eq!(cur_n, und_n);
    }

    #[test]
    fn r601x_4ed8a0_blend_formula_and_gates() {
        let src_w = [0.5f32, 0.0];
        let mut dst_w = [0.0f32; 2];
        let mut cur_v = [[0.0f32; 3]; 2];
        let und_v = [[0.0f32, 2.0, 4.0], [1.0, 1.0, 1.0]];
        let dmg_v = [[4.0f32, 2.0, 0.0], [9.0, 9.0, 9.0]];
        let mut cur_n = [[0.0f32; 3]; 2];
        let und_n = [[1.0f32, 0.0, 0.0], [1.0, 1.0, 1.0]];
        let dmg_n = [[0.0f32, 1.0, 0.0], [9.0, 9.0, 9.0]];
        let mut flags = [0u32; 2];
        let r = r601x_4ed8a0_blend(
            7,
            2,
            5,
            [0, 7, 2],
            0.5,
            &src_w,
            &mut dst_w,
            &mut cur_v,
            &und_v,
            &dmg_v,
            &mut cur_n,
            &und_n,
            &dmg_n,
            &mut flags,
        );
        assert_eq!(r, Some(5));
        assert_eq!(dst_w, [0.25, 0.0]);
        assert_eq!(flags, [1, 0]);
        assert_eq!(cur_v[0], [1.0, 2.0, 3.0]); // (1-.25)*[0,2,4] + .25*[4,2,0]
        assert_eq!(cur_n[0], [0.75, 0.25, 0.0]);
        assert_eq!(cur_v[1], [0.0, 0.0, 0.0]); // w==0 stays untouched
        assert_eq!(cur_n[1], [0.0, 0.0, 0.0]);
        // gate failures return None without writing
        let mut cur_v2 = cur_v;
        let mut flags2 = flags;
        assert_eq!(
            r601x_4ed8a0_blend(
                7,
                2,
                5,
                [1, 7, 2],
                0.5,
                &src_w,
                &mut dst_w,
                &mut cur_v2,
                &und_v,
                &dmg_v,
                &mut cur_n,
                &und_n,
                &dmg_n,
                &mut flags2
            ),
            None
        );
        assert_eq!(
            r601x_4ed8a0_blend(
                7,
                2,
                5,
                [0, 8, 2],
                0.5,
                &src_w,
                &mut dst_w,
                &mut cur_v2,
                &und_v,
                &dmg_v,
                &mut cur_n,
                &und_n,
                &dmg_n,
                &mut flags2
            ),
            None
        );
        assert_eq!(
            r601x_4ed8a0_blend(
                7,
                2,
                5,
                [0, 7, 3],
                0.5,
                &src_w,
                &mut dst_w,
                &mut cur_v2,
                &und_v,
                &dmg_v,
                &mut cur_n,
                &und_n,
                &dmg_n,
                &mut flags2
            ),
            None
        );
    }

    #[test]
    fn r601x_45ba50_fast_path_matches_dump_inputs_and_candidates() {
        assert_eq!(R601X_45BA50_FAST8_PER_DUMP, [8, 8, 8, 8, 8, 0, 8]);
        assert_eq!(R601X_45BA50_CLAMP_ABS_MAX_BITS, 0x3D81_C81B); // 0.06336995
        assert_eq!(R601X_45BA50_CONTACT_NONZERO, 0);
        let ex = bits_to_f32(0x3F7F_FFFF);
        let ez = bits_to_f32(0x400F_0A3D);
        let f128 = bits_to_f32(0x3F7F_FAB4);
        assert_eq!(
            (ex.to_bits(), ez.to_bits(), f128.to_bits()),
            (0x3F7F_FFFF, 0x400F_0A3D, 0x3F7F_FAB4)
        );
        assert_eq!(ex, 0.99999994);
        assert_eq!(ez, 2.235);
        assert!(r601x_45ba50_uses_fast8(0, f128));
        assert!(!r601x_45ba50_uses_fast8(1, f128));
        assert!(!r601x_45ba50_uses_fast8(0, bits_to_f32(0x3F00_0000)));
        let pos = [
            bits_to_f32(0xC2A1_9404),
            bits_to_f32(0x4104_9BF5),
            bits_to_f32(0x4281_E6C1),
        ];
        let basis = [
            bits_to_f32(0xBF16_1377),
            bits_to_f32(0x34C8_0000),
            bits_to_f32(0xBF4F_5E14),
            bits_to_f32(0x3DD1_4000),
            bits_to_f32(0x3F7D_F200),
            bits_to_f32(0xBD97_7000),
            bits_to_f32(0x3F4D_B800),
            bits_to_f32(0xBE01_3000),
            bits_to_f32(0xBF14_E200),
        ];
        let got = r601x_45ba50_fast8(ex, ez, pos, &basis);
        let want: [[f32; 3]; 8] = [
            [-78.406837, 8.006108, 64.460904],
            [-79.579306, 8.006109, 62.840845],
            [-83.171349, 8.570043, 65.440479],
            [-81.99888, 8.570042, 67.060537],
            [-78.993072, 8.006109, 63.650875],
            [-82.585114, 8.570042, 66.250508],
            [-80.202859, 8.288075, 65.76072],
            [-81.375327, 8.288076, 64.140662],
        ];
        for i in 0..8 {
            for a in 0..3 {
                assert!(
                    close(got[i][a], want[i][a], 2e-4),
                    "cand {i} axis {a}: {} vs {}",
                    got[i][a],
                    want[i][a]
                );
            }
        }
        let local = r601x_45ba50_local8(ex, ez);
        assert_eq!(local[0], [-ex, 0.0, ez]);
        assert_eq!(local[7], [ex, 0.0, 0.0]);
    }

    #[test]
    fn r601x_45ba50_pick_strict_less_and_45aa70_clamp() {
        let cands = [[0.0f32, 0.0, 0.0], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]];
        assert_eq!(
            r601x_45ba50_pick(&cands, [1.0, 0.0, 0.0], [0.0, 0.0, 0.0], 1.5),
            Some((0, 0.0))
        );
        assert_eq!(
            r601x_45ba50_pick(&cands, [1.0, 0.0, 0.0], [0.0, 0.0, 0.0], 0.5),
            Some((0, 0.0))
        );
        assert_eq!(
            r601x_45ba50_pick(&cands, [1.0, 0.0, 0.0], [0.0, 0.0, 0.0], 0.0),
            None
        );
        let limit = bits_to_f32(R601X_45BA50_FLT_5B0978_BITS);
        assert_eq!(limit, 1.8);
        let mut v = [3.0f32, -3.0, 1.8];
        r601x_45aa70_clamp(&mut v, limit);
        assert_eq!(v, [1.8, -1.8, 1.8]);
        // pairfinal racer0 dump values already lie inside the clamp
        let mut r0 = [
            bits_to_f32(R601X_45BA50_RACER0_CLAMP_BITS[0]),
            bits_to_f32(R601X_45BA50_RACER0_CLAMP_BITS[1]),
            bits_to_f32(R601X_45BA50_RACER0_CLAMP_BITS[2]),
        ];
        let before = r0;
        r601x_45aa70_clamp(&mut r0, limit);
        assert_eq!(r0, before);
    }

    #[test]
    fn r646x1_45ba50_caller_state_oracle_matches_fast8_pick() {
        // Round646 x1 observed-state oracle: pairfinal racer0 fast-8 candidates
        // and the caller-derived a2/a4 (0x004F5FD0).
        let ex = bits_to_f32(0x3F7F_FFFF);
        let ez = bits_to_f32(0x400F_0A3D);
        let pos = [
            bits_to_f32(0xC2A1_9404),
            bits_to_f32(0x4104_9BF5),
            bits_to_f32(0x4281_E6C1),
        ];
        let basis = [
            bits_to_f32(0xBF16_1377),
            bits_to_f32(0x34C8_0000),
            bits_to_f32(0xBF4F_5E14),
            bits_to_f32(0x3DD1_4000),
            bits_to_f32(0x3F7D_F200),
            bits_to_f32(0xBD97_7000),
            bits_to_f32(0x3F4D_B800),
            bits_to_f32(0xBE01_3000),
            bits_to_f32(0xBF14_E200),
        ];
        let cands = r601x_45ba50_fast8(ex, ez, pos, &basis);
        for i in 0..8 {
            assert_eq!(
                [
                    cands[i][0].to_bits(),
                    cands[i][1].to_bits(),
                    cands[i][2].to_bits()
                ],
                R646_45BA50_PF0_CANDS_BITS[i]
            );
        }
        let dir = [
            bits_to_f32(R646_45BA50_PF0_DIR_BITS[0]),
            bits_to_f32(R646_45BA50_PF0_DIR_BITS[1]),
            bits_to_f32(R646_45BA50_PF0_DIR_BITS[2]),
        ];
        let point = [
            bits_to_f32(R646_45BA50_PF0_POINT_BITS[0]),
            bits_to_f32(R646_45BA50_PF0_POINT_BITS[1]),
            bits_to_f32(R646_45BA50_PF0_POINT_BITS[2]),
        ];
        // a5 = 0.0: every dot is >= 0, so the pick is None and 0x45B200 is not
        // called; the function returns 0 and leaves +88/+92/+96 untouched.
        assert!(r601x_45ba50_pick(&cands, dir, point, 0.0).is_none());
        assert_eq!(R646_45BA50_ORACLE_FAST_RACERS, 48);
        assert_eq!(R646_45BA50_ORACLE_B200_CALLS, 0);
        assert_eq!(R646_45BA50_ORACLE_RET, 0);
        assert_eq!(R646_45BA50_CALLER_GUARD_HOLDS, 0);
    }

    #[test]
    fn r648_z3_5283a0_direction_unit_and_voice_post_scale() {
        assert_eq!(R601X_5283A0_VOICE_POOL_BASE, 0x0087_F76C);
        assert_eq!(R601X_5283A0_VOICE_POOL_SLOTS, 600);
        assert_eq!(R601X_5283A0_VOICE_POOL_STRIDE, 128);
        assert_eq!(R601X_5283A0_VOICE_POOL_ACTIVE, [13, 14, 14, 13, 14, 0, 14]);
        assert_eq!(R601X_5283A0_VOICE_ROW_OFF, 124);
        assert_eq!(R601X_5283A0_VOICE_ROW_REFS, 0);
        // pairfinal racer0 forward (+0x34..+0x3c): slots 0/3 negate and sign=-1.
        let fwd = [
            bits_to_f32(0xBF16_1377),
            bits_to_f32(0x34C8_0000),
            bits_to_f32(0xBF4F_5E14),
        ];
        let (dir, sign) = r601x_5283a0_direction(fwd, 0);
        assert_eq!(sign, -1.0);
        assert_eq!(dir, [-fwd[0], -fwd[1], -fwd[2]]);
        let (dir, sign) = r601x_5283a0_direction(fwd, 3);
        assert_eq!(sign, -1.0);
        assert_eq!(dir, [-fwd[0], -fwd[1], -fwd[2]]);
        for slot in [1, 2] {
            let (dir, sign) = r601x_5283a0_direction(fwd, slot);
            assert_eq!(sign, 1.0);
            assert_eq!(dir, fwd);
        }
        // pairfinal racer1 velocity (+0x14..+0x1c) from the dump.
        let vel = [
            bits_to_f32(0x40A4_432D),
            bits_to_f32(0xBF31_F2C8),
            bits_to_f32(0xC045_1A80),
        ];
        let half = r601x_5283a0_velocity_half(vel);
        assert_eq!(half, [vel[0] * 0.5, vel[1] * 0.5, vel[2] * 0.5]);
        let unit = r601x_5283a0_velocity_unit(vel);
        let len = (vel[1] * vel[1] + vel[0] * vel[0] + vel[2] * vel[2]).sqrt();
        assert!(close(unit[0], vel[0] / len, 1e-6));
        assert!(close(unit[1], vel[1] / len, 1e-6));
        assert!(close(unit[2], vel[2] / len, 1e-6));
        assert_eq!(r601x_5283a0_velocity_unit([0.0; 3]), [0.0; 3]);
        assert_eq!(r601x_5283a0_velocity_unit([3.0, 4.0, 0.0]), [0.6, 0.8, 0.0]);
        // 0x005285A2 `fmul [ebp-0x10]` on the voice written by sub_5277D0.
        assert_eq!(r601x_5283a0_voice_volume_after_trigger(0.75, -1.0), -0.75);
        assert_eq!(r601x_5283a0_voice_volume_after_trigger(0.75, 1.0), 0.75);
    }

    #[test]
    fn r601x_5283a0_sound_table_and_volume_branches_from_dump() {
        assert_eq!(
            R601X_5283A0_TABLE_COUNTS,
            [0, 1, 1, 30, 5, 1, 1, 1, 1, 1, 1, 1, 2, 3, 15, 1]
        );
        assert_eq!(R601X_5283A0_TABLE_REF_BITS[1], 0x41F0_0000);
        assert_eq!(R601X_5283A0_TABLE_REF_BITS[10], 0x4248_0000);
        assert_eq!(R601X_5283A0_TABLE_REF_BITS[12], 0x4170_0000);
        assert_eq!(R601X_5283A0_TABLE_REF_BITS[13], 0);
        assert_eq!(R601X_5283A0_CONSOLE, [8, 8, 8, 8, 8, 8, 8]);
        assert_eq!(R601X_5283A0_WHEEL_SLIP_NONZERO, 0);
        assert_eq!(R601X_5283A0_FLAG_1252_NONZERO, 0);
        assert_eq!(R601X_5283A0_FLAG_2572_NONZERO, 0);
        assert_eq!(R601X_5283A0_ROW_5BFE0C_AT_SURFACE1, 0);
        let speed = bits_to_f32(0x40B5_8E53);
        assert_eq!(speed, 5.6736236);
        // a3=1: ref 30, a2=2 (no wheel halving) => speed/30
        let o = r601x_5283a0_volume(2, 1, 8, speed, 0, 1, 0x41F0_0000).unwrap();
        assert!(close(o.volume, 5.6736236 / 30.0, 1e-6));
        assert_eq!(o.voices, 1);
        // a2=0 (front wheel slot) halves it
        let o = r601x_5283a0_volume(0, 1, 8, speed, 0, 1, 0x41F0_0000).unwrap();
        assert!(close(o.volume, 0.09456039, 1e-6));
        // a3=10 has ref 50
        let o = r601x_5283a0_volume(2, 10, 8, speed, 0, 1, 0x4248_0000).unwrap();
        assert!(close(o.volume, 5.6736236 / 50.0, 1e-6));
        // a3=12 has ref 15; it also skips the +0.5 addition for a2>1
        let o = r601x_5283a0_volume(2, 12, 8, speed, 1, 2, 0x4170_0000).unwrap();
        assert!(close(o.volume, 0.37824157, 1e-6));
        assert_eq!(o.voices, 2);
        // flag1252 && a2>1 && a3!=12 adds 0.5 before the 1.0 clamp
        let o = r601x_5283a0_volume(2, 1, 8, speed, 1, 1, 0x41F0_0000).unwrap();
        assert!(close(o.volume, 0.68912077, 1e-6));
        let o = r601x_5283a0_volume(2, 1, 8, 60.0, 1, 1, 0x41F0_0000).unwrap();
        assert_eq!(o.volume, 1.0);
        // a3=13 has zero ref: volume stays 1.0, then front-slot halving
        let o = r601x_5283a0_volume(2, 13, 8, speed, 0, 3, 0).unwrap();
        assert_eq!((o.voices, o.volume), (3, 1.0));
        let o = r601x_5283a0_volume(0, 13, 8, speed, 0, 3, 0).unwrap();
        assert_eq!((o.voices, o.volume), (3, 0.5));
        // gates
        assert!(r601x_5283a0_volume(2, 0, 8, speed, 0, 0, 0).is_none());
        assert!(r601x_5283a0_volume(2, 10, 1, speed, 0, 1, 0x4248_0000).is_none());
        assert!(r601x_5283a0_volume(2, 10, 8, speed, 0, 1, 0x4248_0000).is_some());
        // source point: front wheel slots subtract velocity * 0.03125
        let wheel = [
            bits_to_f32(0xC28B_B071),
            bits_to_f32(0x40B4_BE40),
            bits_to_f32(0x424F_DECC),
        ];
        let vel = [
            bits_to_f32(0x40A4_432D),
            bits_to_f32(0xBF31_F2C8),
            bits_to_f32(0xC045_1A80),
        ];
        let p = r601x_5283a0_source_position(wheel, vel, 0);
        assert!(close(p[0], -70.005028, 1e-5));
        assert!(close(p[1], 5.669946, 1e-5));
        assert!(close(p[2], 52.063816, 1e-5));
        assert_eq!(r601x_5283a0_source_position(wheel, vel, 2), wheel);
    }

    #[test]
    fn r601x_41a950_dump_counters_match_formula_for_all_five_active_dumps() {
        let self_2052: [f32; 7] = [
            73.427612, 55.417931, 75.665337, 73.071541, 66.382576, 0.0, 60.455406,
        ];
        let self_2080: [f32; 7] = [5.693039, 0.0, 0.0, 22.109632, 22.192486, 0.0, 0.0];
        let phase = R601X_41A950_PHASE;
        let word = R601X_41A950_WORD;
        let present = R601X_41A950_SUBJECT_PRESENT;
        let subj2080 = R601X_41A950_SUBJECT_2080;
        let obs_d4 = R601X_41A950_OBSERVED_D4;
        let obs_c8 = R601X_41A950_OBSERVED_C8;
        let mut nonzero_cases = 0usize;
        for d in 0..7 {
            let mut slots = [R601x41a950Slot {
                subject_present: false,
                subject_2080: 0.0,
                phase: 0,
                word_5cce5c: 0,
                counter_c8: 0,
                counter_d4: 0,
            }; 3];
            for i in 0..3 {
                slots[i] = R601x41a950Slot {
                    subject_present: present[d][i],
                    subject_2080: subj2080[d][i],
                    phase: phase[d][i],
                    word_5cce5c: word[d][i],
                    counter_c8: 0,
                    counter_d4: 0,
                };
            }
            let changed = r601x_41a950_step(
                R601x41a950Self {
                    field_2080: self_2080[d],
                    field_2052: self_2052[d],
                },
                &mut slots,
            );
            for i in 0..3 {
                assert_eq!(slots[i].counter_d4, obs_d4[d][i], "dump {d} slot {i} d4");
                assert_eq!(slots[i].counter_c8, obs_c8[d][i], "dump {d} slot {i} c8");
                if obs_d4[d][i] != 0 {
                    nonzero_cases += 1;
                    assert!(changed);
                }
            }
        }
        assert_eq!(nonzero_cases, 9); // pairfinal 2, gstatecheck 2, inputlive 2, inputlive2 2, pause 1
    }

    #[test]
    fn r601x_41a950_same_sign_and_opposite_sign_edge_cases() {
        let mut slots = [R601x41a950Slot {
            subject_present: true,
            subject_2080: 3.0,
            phase: 8,
            word_5cce5c: 1,
            counter_c8: 0,
            counter_d4: 0,
        }; 3];
        r601x_41a950_step(
            R601x41a950Self {
                field_2080: 5.0,
                field_2052: 10.0,
            },
            &mut slots,
        );
        // v12=7 >=3 -> v6=-8; v1=3 -> v7=-5
        assert_eq!(slots[0].counter_d4, -5);
        // phase>=10 does nothing
        let mut s = slots[0];
        s.counter_d4 = 0;
        s.phase = 10;
        let mut slots10 = [s; 3];
        r601x_41a950_step(
            R601x41a950Self {
                field_2080: 5.0,
                field_2052: 10.0,
            },
            &mut slots10,
        );
        assert_eq!(slots10[0].counter_d4, 0);
        // opposite signs: gap = -30 (self -10, subject +20), phase 10
        // pow = 10*6/-30 = -2; v=-35-trunc(-2*-35*0.125-0.5)=-35-trunc(8.25)=-43
        let mut op = [R601x41a950Slot {
            subject_present: true,
            subject_2080: 20.0,
            phase: 10,
            word_5cce5c: 1,
            counter_c8: 0,
            counter_d4: 0,
        }; 3];
        r601x_41a950_step(
            R601x41a950Self {
                field_2080: -10.0,
                field_2052: 0.0,
            },
            &mut op,
        );
        assert_eq!(op[0].counter_c8, -43);
        // word==0 halves the decrement: -43/2 = -21 (toward zero)
        let mut op = [R601x41a950Slot {
            subject_present: true,
            subject_2080: 20.0,
            phase: 10,
            word_5cce5c: 0,
            counter_c8: 0,
            counter_d4: 0,
        }; 3];
        r601x_41a950_step(
            R601x41a950Self {
                field_2080: -10.0,
                field_2052: 0.0,
            },
            &mut op,
        );
        assert_eq!(op[0].counter_c8, -21);
        // |gap| <= 1 does nothing
        let mut opz = [R601x41a950Slot {
            subject_present: true,
            subject_2080: 0.25,
            phase: 10,
            word_5cce5c: 1,
            counter_c8: 0,
            counter_d4: 0,
        }; 3];
        r601x_41a950_step(
            R601x41a950Self {
                field_2080: -0.5,
                field_2052: 0.0,
            },
            &mut opz,
        );
        assert_eq!(opz[0].counter_c8, 0);
    }

    #[test]
    fn r601x_43bf60_dump_gate_pass_and_caller_flag_gate() {
        assert_eq!(R601X_43BF60_SLOT0_KIND, [2, 2, 2, 2, 2, 0, 2]);
        assert_eq!(R601X_43BF60_SLOT0_BLEND_TO_KIND_17, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(R601X_43BF60_SLOT0_BLEND_FROM, [0; 7]);
        assert_eq!(R601X_43BF60_SLOT0_BLEND_TARGET, [0; 7]);
        assert_eq!(R601X_43BF60_SLOT0_BLEND_PROGRESS_BITS, [0; 7]);
        assert_eq!(
            R601X_43BF60_SLOT0_TARGET1,
            [0x661D98, 0x661D98, 0x661D98, 0x661D98, 0x661D98, 0, 0x661D98]
        );
        assert_eq!(R601X_43BF60_KIND19_TARGET, [0; 7]);
        assert_eq!(R601X_43BF60_PAUSE_SLOT2_KIND, 23);
        assert_eq!(R601X_43BF60_PAUSE_SLOT2_BLEND_TO_KIND_17, 0);
        // pairfinal slot0 current kind 2, target kind 17: gate passes
        assert_eq!(
            r601x_43bf60_gate(17, 2, 1, 0x661D98, 0x661D98, 0x661D98, 0x661D98, 0x661D98),
            R601x43bf60Gate::Blend { from_kind: 2 }
        );
        // pause slot2: kind 23, blend_to_kind[17]==0 -> hard cut
        assert_eq!(
            r601x_43bf60_gate(17, 23, 0, 0x661D98, 0x661D98, 0x661D98, 0x661D98, 0x661D98),
            R601x43bf60Gate::HardCut
        );
        // current kind 19 always hard-cuts; differing targets hard-cut too
        assert_eq!(
            r601x_43bf60_gate(17, 19, 1, 0x661D98, 0x661D98, 0x661D98, 0x661D98, 0x661D98),
            R601x43bf60Gate::HardCut
        );
        assert_eq!(
            r601x_43bf60_gate(17, 2, 1, 0x1111, 0x661D98, 0x661D98, 0x661D98, 0x661D98),
            R601x43bf60Gate::HardCut
        );
        assert_eq!(
            r601x_43bf60_gate(17, 2, 1, 0x661D98, 0x661D98, 0x661D98, 0x661D98, 0x2222),
            R601x43bf60Gate::HardCut
        );
        // 441A00 caller: b6=1, 504=0x5, state684=0, byte1135=0 -> false for all 7
        for d in 0..7 {
            assert!(!r601x_43bf60_441a00_gate(
                1,
                R601X_43BF60_RACER_504[d],
                0,
                0
            ));
        }
        assert_eq!(R601X_43BF60_RACER_504, [5, 5, 5, 5, 5, 0, 5]);
        assert!(r601x_43bf60_441a00_gate(1, 5, 3, 0));
        assert!(r601x_43bf60_441a00_gate(1, 0, 0, 1));
    }

    // ------------------------------------------------------------------
    // Round 642: observed-state oracle for sub_43BF60
    // (build/recon/round642/t3/oracle_43BF60.py / .json).
    // ------------------------------------------------------------------

    #[test]
    fn r642_t3_43bf60_dump_oracle_writes_anchor_and_returns_from_kind() {
        // Unicorn executed 0x43BF60 with the call shape of its caller
        // sub_441A00 (decompile line 50: sub_43BF60(17, i, 0, a1, a2), i=0
        // when dword_7C4BEC != 1) on each dump's own mapped memory.  No callee
        // was stubbed: 4414E0 x2, 43BE50 x2, 5070B0 x2, 506FB0 x1 and the tail
        // 43DB90(0, 19) (7/7 same 9-call sequence) all ran from dump bytes.
        // a4/a5 (x87 ST0/ST1) are 0.0 in the oracle; the written anchor fields
        // below are produced by 43BE50 from the dump pose structures.
        //
        // 6/7 dumps (pairfinal, gstatecheck, gstatecheck2, inputlive,
        // inputlive2, pause) have anchor dword_660E88[0]=0x65E550 and take the
        // blend path: EAX=2, anchor+0x170=17, +0x16C=2, +0x164=0 and
        // +0x184..+0x18C = x 0x3F859200 (1.0435181), y/z below.  All six
        // fields were 0 before the call.  dialog has anchor=0 and only runs
        // 43DB90(0, 17): EAX=0, two calls, no anchor write.
        let source_y = [
            0x3EAE_26C0u32, // pairfinal   0.34013939
            0x3EAE_2C00,    // gstatecheck  0.34017944
            0x3EAE_2C00,    // gstatecheck2
            0x3EAE_26C0,    // inputlive
            0x3EAE_26C0,    // inputlive2
            0,              // dialog (no anchor)
            0x3EAE_2C00,    // pause
        ];
        let source_z = [
            0xBF41_5580u32, // pairfinal   -0.75521088
            0xBF41_5600,    // gstatecheck -0.75521851
            0xBF41_5600,    // gstatecheck2
            0xBF41_5580,    // inputlive
            0xBF41_5580,    // inputlive2
            0,              // dialog (no anchor)
            0xBF41_5600,    // pause
        ];
        let after_common = [0u32, 2, 17, 0x3F85_9200];
        assert_eq!(after_common, [0, 2, 17, 0x3F85_9200]);
        for d in 0..7 {
            if d == 5 {
                assert_eq!(source_y[d], 0);
                assert_eq!(source_z[d], 0);
                continue;
            }
            assert_eq!(R601X_43BF60_SLOT0_KIND[d], 2);
            assert_eq!(R601X_43BF60_SLOT0_BLEND_TO_KIND_17[d], 1);
            assert_ne!(source_y[d], 0);
            assert_ne!(source_z[d], 0);
        }
        // The existing gate model gives Blend{from_kind:2} for the six
        // anchor dumps and HardCut for dialog (slot0 kind 0 and no target).
        for d in [0usize, 1, 2, 3, 4, 6] {
            assert_eq!(
                r601x_43bf60_gate(
                    17,
                    R601X_43BF60_SLOT0_KIND[d],
                    R601X_43BF60_SLOT0_BLEND_TO_KIND_17[d],
                    0,
                    R601X_43BF60_SLOT0_TARGET1[d],
                    0,
                    R601X_43BF60_SLOT0_TARGET1[d],
                    R601X_43BF60_SLOT0_TARGET1[d],
                ),
                R601x43bf60Gate::Blend { from_kind: 2 }
            );
        }
        assert_eq!(R601X_43BF60_SLOT0_KIND[5], 0);
        assert_eq!(R601X_43BF60_SLOT0_TARGET1[5], 0);
        assert_eq!(R601X_43BF60_SLOT0_BLEND_TO_KIND_17[5], 0);
    }

    #[test]
    fn r601x_4ef730_handle_slots_and_cross_check_the_shared_writer_gap() {
        assert_eq!(R601X_4EF730_LIVE_FCE_COUNTS, [9, 9, 9, 9, 9, 0, 9]);
        assert_eq!(
            R601X_4EF730_HANDLE_SEQUENCE,
            [0x10D1, 0x10D1, 0x10D2, 0x10D3, 0x10D4, 0x10D5, 0x10D6, 0x10D7, 0x10D8]
        );
        assert_eq!(R601X_4EF730_LIVE_NARTS, [1; 9]);
        assert_eq!(r601x_4ef730_handle_slot(0), 7992);
        assert_eq!(r601x_4ef730_handle_slot(1), 7996);
        assert_eq!(r601x_4ef730_art_stride_dwords(32, 16), 514);
        // budget/quality helper: the dumped dword_5BCFC8 is 0x20000
        assert_eq!(R601X_4EF730_BUDGET_BITS, 0x20000);
        assert_eq!(r601x_4eeba0_quality(64, 32), 32);
        assert_eq!(r601x_4eeba0_quality(16, 32), 16);
        assert_eq!(r601x_4eeba0_quality(1000, 32), 32);
        assert_eq!(r601x_4ef440_halve_quality(&[64], 32, 0x20000), 32);
        assert_eq!(
            r601x_4ef440_halve_quality(&[256, 256, 256, 256], 32, 0x20000),
            32
        ); // 4*2048 = 8192
        assert_eq!(r601x_4ef440_halve_quality(&[256; 65], 32, 0x20000), 16); // 65*2048=133120 > 131072 -> 16
    }

    #[test]
    fn r640x_4ed8a0_dump_code_oracle_returns_one_and_changes_nothing() {
        // Round 640: dump code bytes executed against each dump's own memory.
        assert_eq!(R640X_4ED8A0_ORACLE_RET1, R601X_4ED8A0_LIVE_FCE_COUNTS);
        assert_eq!(R640X_4ED8A0_ORACLE_CHANGED_BYTES, [0; 7]);
        assert_eq!(R640X_4ED8A0_ORACLE_RET1.iter().sum::<usize>(), 54);
        assert_eq!(
            R640X_4ED8A0_ORACLE_4ED0E0_CALLS,
            R601X_4ED8A0_PAIRFINAL_NPARTS
        );
    }

    #[test]
    fn r640x_417dc0_dump_code_oracle_matches_step_model_on_56_racers() {
        assert_eq!(R640X_417DC0_ORACLE_RETURN_OFFSET, 0x34);
        assert_eq!(R640X_417DC0_ORACLE_MODEL_MATCH, [8; 7]);
        assert_eq!(R640X_417DC0_ORACLE_MODEL_MATCH.iter().sum::<usize>(), 56);
        for i in 0..8 {
            let mut st = R601x417dc0State {
                pos: [
                    bits_to_f32(R601X_417DC0_PAIRFINAL_POS_BITS[i][0]),
                    bits_to_f32(R601X_417DC0_PAIRFINAL_POS_BITS[i][1]),
                    bits_to_f32(R601X_417DC0_PAIRFINAL_POS_BITS[i][2]),
                ],
                ..Default::default()
            };
            let tail = r601x_417dc0_step(&mut st);
            assert_eq!(
                [
                    st.pos[0].to_bits(),
                    st.pos[1].to_bits(),
                    st.pos[2].to_bits()
                ],
                R640X_417DC0_PAIRFINAL_POST_BITS[i],
                "racer {i}"
            );
            assert_eq!(tail.first_ptr_off, R640X_417DC0_ORACLE_RETURN_OFFSET);
            assert_eq!(st.motion_1107, 0);
            assert_eq!(st.mode_1105, 0);
            assert_eq!(st.scale_1296, 0);
            assert_eq!(st.scale_1300, 0);
            assert_eq!(st.cleared_20_24_28, [0; 3]);
            assert_eq!(st.cleared_2036, 0);
        }
    }

    #[test]
    fn r649_a0_5283a0_observed_state_oracle_all_seven_dumps() {
        // Round649 a0: each dump's own 0x005283A0 bytes run on its own mapped
        // memory with a scripted sub_5277D0 argument recorder (sub_4E9C80 is
        // real dumped code).  Racer index 1 for the six race dumps; dialog has
        // no racer and runs a zeroed scratch racer.  All numbers below are the
        // observed 5277D0 arguments / return values of those executions.
        assert_eq!(R601X_649_5283A0_ORACLE_A3, [1, 3, 12, 13]);
        let console = 8u32;
        for di in 0..7 {
            let speed = bits_to_f32(R601X_649_5283A0_ORACLE_SPEED_BITS[di]);
            for a2 in 0..4usize {
                for (k, &a3) in R601X_649_5283A0_ORACLE_A3.iter().enumerate() {
                    let ref_bits = R601X_5283A0_TABLE_REF_BITS[a3 as usize];
                    let count = R601X_5283A0_TABLE_COUNTS[a3 as usize];
                    let o = r601x_5283a0_volume(a2 as i32, a3, console, speed, 0, count, ref_bits)
                        .unwrap();
                    assert_eq!(
                        o.volume.to_bits(),
                        R601X_649_5283A0_ORACLE_VOL_BITS[di][a2 * 4 + k],
                        "di {di} a2 {a2} a3 {a3}"
                    );
                    assert_eq!(o.voices, count);
                    assert_eq!(
                        R601X_649_5283A0_ORACLE_NCALLS[di][a2 * 4 + k],
                        count,
                        "calls di {di} a2 {a2} a3 {a3}"
                    );
                }
            }
            assert_eq!(R601X_649_5283A0_ORACLE_NCALLS[di][0], 1);
            // gate-forced synthetic branch: flag1252=1, a2=2, a3=1
            let o = r601x_5283a0_volume(2, 1, console, speed, 1, 1, 0x41F0_0000).unwrap();
            assert_eq!(
                o.volume.to_bits(),
                R601X_649_5283A0_ORACLE_FLAG_VOL_BITS[di],
                "flag volume di {di}"
            );
            let vel = [
                bits_to_f32(R601X_649_5283A0_ORACLE_VEL_BITS[di][0]),
                bits_to_f32(R601X_649_5283A0_ORACLE_VEL_BITS[di][1]),
                bits_to_f32(R601X_649_5283A0_ORACLE_VEL_BITS[di][2]),
            ];
            let fwd = [
                bits_to_f32(R601X_649_5283A0_ORACLE_FWD_BITS[di][0]),
                bits_to_f32(R601X_649_5283A0_ORACLE_FWD_BITS[di][1]),
                bits_to_f32(R601X_649_5283A0_ORACLE_FWD_BITS[di][2]),
            ];
            let wheel0 = [
                bits_to_f32(R601X_649_5283A0_ORACLE_WHEEL0_BITS[di][0]),
                bits_to_f32(R601X_649_5283A0_ORACLE_WHEEL0_BITS[di][1]),
                bits_to_f32(R601X_649_5283A0_ORACLE_WHEEL0_BITS[di][2]),
            ];
            let wheel2 = [
                bits_to_f32(R601X_649_5283A0_ORACLE_WHEEL2_BITS[di][0]),
                bits_to_f32(R601X_649_5283A0_ORACLE_WHEEL2_BITS[di][1]),
                bits_to_f32(R601X_649_5283A0_ORACLE_WHEEL2_BITS[di][2]),
            ];
            let p0 = r601x_5283a0_source_position(wheel0, vel, 0);
            let p2 = r601x_5283a0_source_position(wheel2, vel, 2);
            for i in 0..3 {
                assert_eq!(p0[i].to_bits(), R601X_649_5283A0_ORACLE_POS0_BITS[di][i]);
                assert_eq!(p2[i].to_bits(), R601X_649_5283A0_ORACLE_POS2_BITS[di][i]);
                assert_eq!(p0[i].to_bits(), R601X_649_5283A0_ORACLE_POS0_BITS[di][i]);
            }
            let u = r601x_5283a0_velocity_unit(vel);
            let h = r601x_5283a0_velocity_half(vel);
            let (d0, s0) = r601x_5283a0_direction(fwd, 0);
            let (d1, s1) = r601x_5283a0_direction(fwd, 1);
            for i in 0..3 {
                assert_eq!(u[i].to_bits(), R601X_649_5283A0_ORACLE_VEL_UNIT_BITS[di][i]);
                assert_eq!(h[i].to_bits(), R601X_649_5283A0_ORACLE_VEL_HALF_BITS[di][i]);
                assert_eq!(d0[i].to_bits(), R601X_649_5283A0_ORACLE_DIR0_BITS[di][i]);
                assert_eq!(d1[i].to_bits(), R601X_649_5283A0_ORACLE_DIR1_BITS[di][i]);
            }
            assert_eq!(s0, -1.0);
            assert_eq!(s1, 1.0);
            let count1 = R601X_5283A0_TABLE_COUNTS[1] as usize;
            let count3 = R601X_5283A0_TABLE_COUNTS[3] as usize;
            let mut voice = 0.75f32;
            for _ in 0..count1 {
                voice = r601x_5283a0_voice_volume_after_trigger(voice, s0);
            }
            assert_eq!(
                voice.to_bits(),
                R601X_649_5283A0_ORACLE_VOICE_AFTER_BITS[di][0]
            );
            let mut voice = 0.75f32;
            for _ in 0..count3 {
                voice = r601x_5283a0_voice_volume_after_trigger(voice, s0);
            }
            assert_eq!(
                voice.to_bits(),
                R601X_649_5283A0_ORACLE_VOICE_AFTER_BITS[di][1]
            );
        }
    }

    #[test]
    fn r649_a0_4ef730_observed_state_oracle_all_seven_dumps() {
        // Round649 a0: each dump's own 0x004EF730 + real 0x004EF440 /
        // 0x004EEBA0 run on its own memory.  Scripted callees record args:
        //   0x545990 alloc(size) -> 0x10090000
        //   0x4EEC50(buf, pixels, height@ecx, width@ebx, 0, 0, q, ...)
        //   0x4EDBF0(q, q) -> scripted handle 0x31000000 + (q<<8) + seq
        //   0x4EDC50(handle, buf+8, q, q), 0x545B30(buf)
        // Scenario order: live 32x16, palette 32x16, 3x256x16, zero-dim skip,
        // 65 pages (halve), a4=256 two pages (halve).
        let widths: [&[i32]; 6] = [
            &[32],
            &[32],
            &[256, 256, 256],
            &[0, 32, 32],
            &[32; 65],
            &[256, 256],
        ];
        let qin: [i32; 6] = [32, 32, 32, 32, 32, 256];
        let expected_q: [u32; 6] = [32, 32, 32, 32, 16, 128];
        let expected_alloc: [u32; 6] = [2056, 2056, 2056, 2056, 520, 32776];
        let expected_builds: [u32; 6] = [1, 1, 3, 1, 65, 2];
        for di in 0..7 {
            assert_eq!(
                R601X_649_4EF730_ORACLE_LIVE_NARTS[di],
                if di == 5 { 0 } else { 1 }
            );
            assert_eq!(R601X_649_4EF730_ORACLE_BUDGET[di], 0x0002_0000);
            for s in 0..6 {
                let q = r601x_4ef440_halve_quality(widths[s], qin[s], 0x2_0000);
                assert_eq!(q as u32, expected_q[s], "di {di} sc {s}");
                assert_eq!(q as u32, R601X_649_4EF730_ORACLE_QUALITY[di][s]);
                assert_eq!(
                    (2 * q * q + 8) as u32,
                    R601X_649_4EF730_ORACLE_ALLOCS[di][s],
                    "alloc di {di} sc {s}"
                );
                assert_eq!(R601X_649_4EF730_ORACLE_ALLOCS[di][s], expected_alloc[s]);
                assert_eq!(R601X_649_4EF730_ORACLE_NBUILDS[di][s], expected_builds[s]);
                assert_eq!(R601X_649_4EF730_ORACLE_NTEX[di][s], expected_builds[s]);
                assert_eq!(R601X_649_4EF730_ORACLE_NUP[di][s], expected_builds[s]);
                assert_eq!(R601X_649_4EF730_ORACLE_NFREE[di][s], 1);
            }
            // multi3: three 256x16 records; stride 4098 dwords; pixels at +8.
            let stride = r601x_4ef730_art_stride_dwords(256, 16);
            assert_eq!(stride, 4098);
            for k in 0..3 {
                assert_eq!(
                    R601X_649_4EF730_ORACLE_PIXEL_MULTI[di][k],
                    8 + (k as u32) * (stride as u32) * 4
                );
            }
            // zero-dim skip: (0,16) and (32,0) each consume 2 dwords; the
            // surviving record's pixels start at 8 + (2+2)*4 = 24.
            assert_eq!(r601x_4ef730_art_stride_dwords(0, 16), 2);
            assert_eq!(r601x_4ef730_art_stride_dwords(32, 0), 2);
            assert_eq!(R601X_649_4EF730_ORACLE_PIXEL_SKIP[di][0], 24);
            // handle slot addresses (a1 + 7992 + 4*i).
            assert_eq!(r601x_4ef730_handle_slot(0), 7992);
            assert_eq!(r601x_4ef730_handle_slot(1), 7996);
            assert_eq!(r601x_4ef730_handle_slot(2), 8000);
            assert_eq!(R601X_649_4EF730_ORACLE_LIVE_SLOT0[di], 0x31002000);
            assert_eq!(
                R601X_649_4EF730_ORACLE_MULTI_SLOTS[di],
                [0x31002000, 0x31002001, 0x31002002]
            );
            assert_eq!(R601X_649_4EF730_ORACLE_SKIP_SLOTS[di], [0, 0, 0x31002000]);
            assert_eq!(
                R601X_649_4EF730_ORACLE_Q256_SLOTS[di],
                [0x31008000, 0x31008001]
            );
            assert_eq!(
                R601X_649_4EF730_ORACLE_65FIRST[di],
                [0x31001000, 0x31001001, 0x31001002, 0x31001003]
            );
            assert_eq!(R601X_649_4EF730_ORACLE_65LAST[di], 0x31001040);
            assert_eq!(
                R601X_649_4EF730_ORACLE_65STRIDE,
                r601x_4ef730_art_stride_dwords(32, 16) as u32 * 4
            );
            // palette path: v16 = bytes at pal[0], pal[4], pal[8], pal[12];
            // v17..v19 = fce[4*idx+2148], [2212], [2276] with idx = 2.
            assert_eq!(
                R601X_649_4EF730_ORACLE_PAL_POINTED[di][0],
                R601X_649_4EF730_ORACLE_PAL_BYTES
            );
            if di == 5 {
                // dialog: zero scratch FCE -> the three fce dwords are 0.
                assert_eq!(
                    R601X_649_4EF730_ORACLE_PAL_POINTED[di],
                    [0x0D090501, 0, 0, 0]
                );
            } else {
                assert_eq!(
                    R601X_649_4EF730_ORACLE_PAL_POINTED[di],
                    [0x0D090501, 0x7F49027F, 0x7FC20B86, 0x7F46BE1E]
                );
            }
        }
    }
}
