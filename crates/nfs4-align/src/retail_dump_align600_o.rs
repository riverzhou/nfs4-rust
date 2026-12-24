//! Round 600 batch O: dump-numeric alignment of eight 5-caller functions.
//!
//! Evidence = decompilation + seven sparse full-process memory dumps, each
//! addressed through its `*.full.bin.ranges.json` sidecar (never mmap[VA]).
//! Dump order: `pairfinal` (tick 559), `gstatecheck`, `gstatecheck2`,
//! `inputlive`, `inputlive2`, R594-A `dialog_snapshot` (tick 0) and R595-C
//! `pause_snapshot` (tick 470).
//!
//! | function | status | key dump observation |
//! |---|---|---|
//! | 477220 | verified | 7/7 7C4B40=10, 7C4CDC=0, 68AB00=0; 68A15C[16]=10 unique |
//! | 54B1D0 | verified | 7/7 gate=1; 32x100B rows: active 10/9/9/8/8/2/2, groups all 0 |
//! | 547CA1 | verified | 7/7 code bytes; 547C8C/560570..610 wrappers; 9EED20=0 |
//! | 469840 | partial | 7/7 gate 5B2B94=0 -> early return; 5C3930=16, pointers 0 |
//! | 554150 | verified | R641 oracle on dump pool state: 7/7 pop head (40->39), push pool2 (0->1), job [0,1,0,0,0,0,0,0,2,0], EAX=1 |
//! | 480BB0 | verified | 7/7 rect (127.5,225,352.5,415), count 1, "Select race type:" |
//! | 54F100 | partial | 7/7 hWnd!=0, uiParam=0, refcount=1, class name ptr valid |
//! | 470590 | partial | 7/7 latches=0; 729284=1x6/0x1; DD0=DF8=0; colour 100x5/97x2 |
//!
//! None of these pure functions is wired into engine behaviour.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]

/// 64-bit FNV-1a, pinning the instruction bytes embedded below.
pub fn r600o_fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

// ===========================================================================
// Code bytes and dump-derived constants (collect_observations_o.py).
// ===========================================================================

pub const R600O_477220_EA: u32 = 0x00477220;
pub const R600O_477220_SIZE: usize = 251;
pub const R600O_477220_SHA256: &str =
    "2fd2ff44944b4bbd39362f0b4f26fe23c648d780df9d34f8207986039a24be4d";
pub const R600O_477220_FNV1A64: u64 = 0x68188A96D6BD8A14;
pub const R600O_477220_CODE: [u8; 251] = [
    0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0xB8, 0x00, 0x00, 0x00, 0x81, 0xED,
    0x82, 0x00, 0x00, 0x00, 0x89, 0x45, 0x76, 0x8D, 0x4D, 0x7E, 0xBA, 0x80, 0x4B, 0x7C, 0x00, 0xB8,
    0x01, 0x00, 0x00, 0x00, 0x31, 0xDB, 0xE8, 0x75, 0x9D, 0xFD, 0xFF, 0x89, 0x45, 0x72, 0x8B, 0x55,
    0x7E, 0x85, 0xD2, 0x75, 0x16, 0xB9, 0xFF, 0xFF, 0xFF, 0xFF, 0x89, 0x15, 0x40, 0x4B, 0x7C, 0x00,
    0x89, 0x0D, 0xDC, 0x4C, 0x7C, 0x00, 0xE9, 0xA3, 0x00, 0x00, 0x00, 0x31, 0xFF, 0xBE, 0xFF, 0xFF,
    0xFF, 0xFF, 0x89, 0x3D, 0x40, 0x4B, 0x7C, 0x00, 0x89, 0x35, 0xDC, 0x4C, 0x7C, 0x00, 0x89, 0x7D,
    0x7A, 0xEB, 0x06, 0x8B, 0x45, 0x7A, 0xFF, 0x45, 0x7A, 0x8B, 0x45, 0x7A, 0x3B, 0x45, 0x7E, 0x7D,
    0x22, 0x8B, 0x45, 0x7A, 0x8B, 0x04, 0x45, 0x22, 0x95, 0x67, 0x00, 0xC1, 0xF8, 0x10, 0x3B, 0x45,
    0x76, 0x75, 0xE0, 0x8B, 0x45, 0x76, 0xA3, 0xDC, 0x4C, 0x7C, 0x00, 0x8B, 0x45, 0x7A, 0xA3, 0x00,
    0xAB, 0x68, 0x00, 0x83, 0x3D, 0xDC, 0x4C, 0x7C, 0x00, 0xFF, 0x75, 0x1A, 0xA1, 0x22, 0x95, 0x67,
    0x00, 0xC1, 0xF8, 0x10, 0xA3, 0xDC, 0x4C, 0x7C, 0x00, 0x8D, 0xA5, 0x82, 0x00, 0x00, 0x00, 0x5D,
    0x5F, 0x5E, 0x5A, 0x59, 0x5B, 0xC3, 0x8D, 0x4D, 0xCA, 0xBA, 0xDC, 0x4C, 0x7C, 0x00, 0x31, 0xDB,
    0x31, 0xC0, 0xE8, 0x09, 0x9E, 0xFD, 0xFF, 0x89, 0x45, 0x72, 0x83, 0x7D, 0x72, 0x00, 0x74, 0x0D,
    0x8D, 0x45, 0xD2, 0xE8, 0x58, 0xC1, 0xFF, 0xFF, 0xA3, 0x40, 0x4B, 0x7C, 0x00, 0x83, 0x3D, 0x40,
    0x4B, 0x7C, 0x00, 0xFF, 0x75, 0x08, 0x31, 0xD2, 0x89, 0x15, 0x40, 0x4B, 0x7C, 0x00, 0x8D, 0xA5,
    0x82, 0x00, 0x00, 0x00, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
];

pub const R600O_54B1D0_EA: u32 = 0x0054B1D0;
pub const R600O_54B1D0_SIZE: usize = 250;
pub const R600O_54B1D0_SHA256: &str =
    "b0c4dd81f1e243fefece97eebaa934fa6bbfcec5a6e816268da778e7346e6181";
pub const R600O_54B1D0_FNV1A64: u64 = 0x82261128DCA72278;
pub const R600O_54B1D0_CODE: [u8; 250] = [
    0x51, 0x57, 0x55, 0x83, 0xEC, 0x04, 0x89, 0xC1, 0x89, 0xD5, 0x89, 0xDF, 0x80, 0x3D, 0x70, 0xF3,
    0x9E, 0x00, 0x00, 0x0F, 0x84, 0x94, 0x00, 0x00, 0x00, 0x81, 0xE5, 0xFF, 0xFF, 0x00, 0x00, 0x81,
    0xFB, 0xFF, 0x3F, 0x00, 0x00, 0x0F, 0x8E, 0x8E, 0x00, 0x00, 0x00, 0xBF, 0xFF, 0x3F, 0x00, 0x00,
    0xE8, 0xFF, 0x06, 0x00, 0x00, 0x89, 0xC8, 0xE8, 0x0C, 0x9D, 0x01, 0x00, 0x89, 0xC1, 0x85, 0xC0,
    0x0F, 0x8C, 0x89, 0x00, 0x00, 0x00, 0x56, 0xC1, 0xE0, 0x02, 0x29, 0xC8, 0xC1, 0xE0, 0x03, 0x01,
    0xC8, 0xC1, 0xE0, 0x02, 0x05, 0xB8, 0xF3, 0x9E, 0x00, 0x8A, 0x40, 0x37, 0x25, 0xFF, 0x00, 0x00,
    0x00, 0x89, 0x44, 0x24, 0x04, 0x0F, 0x84, 0x75, 0x00, 0x00, 0x00, 0xBE, 0xB8, 0xF3, 0x9E, 0x00,
    0x31, 0xC9, 0x31, 0xC0, 0x8B, 0x5C, 0x24, 0x04, 0x8A, 0x46, 0x37, 0x39, 0xD8, 0x75, 0x16, 0x80,
    0x7E, 0x0C, 0x01, 0x75, 0x10, 0x83, 0x3E, 0x00, 0x7C, 0x0B, 0x89, 0xFB, 0x89, 0xEA, 0x89, 0xC8,
    0xE8, 0xFB, 0xCB, 0x01, 0x00, 0x41, 0x83, 0xC6, 0x64, 0x83, 0xF9, 0x20, 0x7C, 0xD4, 0xE8, 0xA9,
    0x06, 0x00, 0x00, 0x31, 0xC0, 0x5E, 0x83, 0xC4, 0x04, 0x5D, 0x5F, 0x59, 0xC3, 0xB8, 0xF6, 0xFF,
    0xFF, 0xFF, 0x83, 0xC4, 0x04, 0x5D, 0x5F, 0x59, 0xC3, 0x81, 0xFB, 0x00, 0xC0, 0xFF, 0xFF, 0x0F,
    0x8D, 0x6B, 0xFF, 0xFF, 0xFF, 0xBF, 0x00, 0xC0, 0xFF, 0xFF, 0xE9, 0x61, 0xFF, 0xFF, 0xFF, 0xE8,
    0x78, 0x06, 0x00, 0x00, 0xB8, 0xF8, 0xFF, 0xFF, 0xFF, 0x83, 0xC4, 0x04, 0x5D, 0x5F, 0x59, 0xC3,
    0x89, 0xFB, 0x89, 0xEA, 0x89, 0xC8, 0xE8, 0xA5, 0xCB, 0x01, 0x00, 0xE8, 0x5C, 0x06, 0x00, 0x00,
    0x31, 0xC0, 0x5E, 0x83, 0xC4, 0x04, 0x5D, 0x5F, 0x59, 0xC3,
];

pub const R600O_547CA1_EA: u32 = 0x00547CA1;
pub const R600O_547CA1_SIZE: usize = 244;
pub const R600O_547CA1_SHA256: &str =
    "d4da61e6c64a44029f335a692d188d9a92348f91a814cce2f41df466ac0c35e5";
pub const R600O_547CA1_FNV1A64: u64 = 0x727956D2816ED524;
pub const R600O_547CA1_CODE: [u8; 244] = [
    0xA9, 0x07, 0x00, 0x00, 0x00, 0x0F, 0x85, 0xA7, 0x00, 0x00, 0x00, 0x83, 0xFA, 0x00, 0x7C, 0x3F,
    0x80, 0xFB, 0xFF, 0x74, 0x3B, 0x38, 0xFB, 0x75, 0x37, 0x53, 0x53, 0xDD, 0x04, 0x24, 0x83, 0xEA,
    0x20, 0x78, 0x13, 0xDD, 0x10, 0xDD, 0x50, 0x08, 0xDD, 0x50, 0x10, 0xDD, 0x50, 0x18, 0x8D, 0x40,
    0x20, 0x83, 0xEA, 0x20, 0x79, 0xED, 0x83, 0xC2, 0x18, 0x78, 0x0A, 0xDD, 0x10, 0x8D, 0x40, 0x08,
    0x83, 0xEA, 0x08, 0x79, 0xF6, 0xDD, 0xD8, 0x83, 0xC4, 0x08, 0x83, 0xC2, 0x08, 0x75, 0x3D, 0xC3,
    0x83, 0xEA, 0x20, 0x78, 0x1F, 0x89, 0x18, 0x89, 0x58, 0x04, 0x89, 0x58, 0x08, 0x89, 0x58, 0x0C,
    0x89, 0x58, 0x10, 0x89, 0x58, 0x14, 0x89, 0x58, 0x18, 0x89, 0x58, 0x1C, 0x8D, 0x40, 0x20, 0x83,
    0xEA, 0x20, 0x79, 0xE1, 0x83, 0xC2, 0x18, 0x78, 0x0D, 0x89, 0x18, 0x89, 0x58, 0x04, 0x8D, 0x40,
    0x08, 0x83, 0xEA, 0x08, 0x79, 0xF3, 0x83, 0xC2, 0x08, 0x75, 0x01, 0xC3, 0xF7, 0xC2, 0x04, 0x00,
    0x00, 0x00, 0x74, 0x05, 0x89, 0x18, 0x8D, 0x40, 0x04, 0xF7, 0xC2, 0x02, 0x00, 0x00, 0x00, 0x74,
    0x06, 0x66, 0x89, 0x18, 0x8D, 0x40, 0x02, 0xF7, 0xC2, 0x01, 0x00, 0x00, 0x00, 0x74, 0x02, 0x88,
    0x18, 0xC3, 0xA9, 0x01, 0x00, 0x00, 0x00, 0x74, 0x0D, 0x83, 0xFA, 0x01, 0x7C, 0x08, 0x88, 0x18,
    0x8D, 0x40, 0x01, 0x83, 0xEA, 0x01, 0xA9, 0x02, 0x00, 0x00, 0x00, 0x74, 0x0E, 0x83, 0xFA, 0x02,
    0x7C, 0x09, 0x66, 0x89, 0x18, 0x8D, 0x40, 0x02, 0x83, 0xEA, 0x02, 0xA9, 0x04, 0x00, 0x00, 0x00,
    0x74, 0x0D, 0x83, 0xFA, 0x04, 0x7C, 0x08, 0x89, 0x18, 0x8D, 0x40, 0x04, 0x83, 0xEA, 0x04, 0xE9,
    0x17, 0xFF, 0xFF, 0xFF,
];

pub const R600O_469840_EA: u32 = 0x00469840;
pub const R600O_469840_SIZE: usize = 242;
pub const R600O_469840_SHA256: &str =
    "3e648c3e739b1056aa2d44d1c313d2e2fcccf6ef79d00b3538b78bffdce5b4ab";
pub const R600O_469840_FNV1A64: u64 = 0x6D71EA7C7EF90CB4;
pub const R600O_469840_CODE: [u8; 242] = [
    0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x83, 0x3D, 0x94, 0x2B, 0x5B,
    0x00, 0x01, 0x0F, 0x85, 0xD4, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0xC1, 0xF8, 0x18, 0x25, 0xFF,
    0x00, 0x00, 0x00, 0x8B, 0x55, 0xF8, 0x81, 0xE2, 0xFF, 0x00, 0x00, 0x00, 0x0F, 0xAF, 0xD0, 0x89,
    0x55, 0xFC, 0x8B, 0x45, 0xFC, 0xC1, 0xF8, 0x0B, 0xC1, 0xE0, 0x05, 0x89, 0x45, 0xFC, 0x8B, 0x45,
    0xFC, 0xBA, 0x8C, 0x63, 0x68, 0x00, 0x01, 0xC0, 0x01, 0xC2, 0x89, 0x15, 0x8C, 0x7B, 0x68, 0x00,
    0x8B, 0x55, 0xF8, 0xC1, 0xFA, 0x10, 0x81, 0xE2, 0xFF, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0xC1,
    0xF8, 0x18, 0x25, 0xFF, 0x00, 0x00, 0x00, 0x0F, 0xAF, 0xD0, 0x89, 0x55, 0xFC, 0x8B, 0x45, 0xFC,
    0xC1, 0xF8, 0x0B, 0xC1, 0xE0, 0x05, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xBA, 0x8C, 0x63, 0x68,
    0x00, 0x01, 0xC0, 0x01, 0xC2, 0x89, 0x15, 0x94, 0x7B, 0x68, 0x00, 0x8B, 0x55, 0xF8, 0xC1, 0xFA,
    0x08, 0x81, 0xE2, 0xFF, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0xC1, 0xF8, 0x18, 0x25, 0xFF, 0x00,
    0x00, 0x00, 0x0F, 0xAF, 0xD0, 0x89, 0x55, 0xFC, 0x8B, 0x45, 0xFC, 0xC1, 0xF8, 0x0B, 0xC1, 0xE0,
    0x05, 0x89, 0x45, 0xFC, 0x83, 0x3D, 0x30, 0x39, 0x5C, 0x00, 0x0F, 0x75, 0x0C, 0x8B, 0x45, 0xFC,
    0xBA, 0x8C, 0x63, 0x68, 0x00, 0x01, 0xC0, 0xEB, 0x0B, 0x8B, 0x45, 0xFC, 0xBA, 0x8C, 0x6B, 0x68,
    0x00, 0xC1, 0xE0, 0x02, 0x01, 0xC2, 0x89, 0x15, 0x90, 0x7B, 0x68, 0x00, 0x68, 0xD0, 0x96, 0x46,
    0x00, 0x68, 0xBD, 0x02, 0x00, 0x00, 0xFF, 0x15, 0x0C, 0x80, 0x9E, 0x00, 0x89, 0xEC, 0x5D, 0x5A,
    0x59, 0xC3,
];

pub const R600O_554150_EA: u32 = 0x00554150;
pub const R600O_554150_SIZE: usize = 212;
pub const R600O_554150_SHA256: &str =
    "0c11913fdc77b301ec1c7542c83199bb70d0e2643c7fda9257d8e501d712256c";
pub const R600O_554150_FNV1A64: u64 = 0xE6E4E7374AFA335E;
pub const R600O_554150_CODE: [u8; 212] = [
    0x56, 0x55, 0x83, 0xEC, 0x04, 0x89, 0xC5, 0xA1, 0x10, 0x95, 0x9E, 0x00, 0x83, 0xC0, 0x1C, 0xE8,
    0x6C, 0x9E, 0x01, 0x00, 0x89, 0xC6, 0x89, 0x04, 0x24, 0x85, 0xC0, 0x74, 0x6D, 0x52, 0xC7, 0x46,
    0x08, 0x00, 0x00, 0x00, 0x00, 0xC7, 0x46, 0x0C, 0x00, 0x00, 0x00, 0x00, 0xC7, 0x46, 0x10, 0x00,
    0x00, 0x00, 0x00, 0xC7, 0x46, 0x20, 0x02, 0x00, 0x00, 0x00, 0xC7, 0x46, 0x24, 0x00, 0x00, 0x00,
    0x00, 0xA1, 0x18, 0x45, 0x5C, 0x00, 0xC7, 0x46, 0x18, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x15, 0x98,
    0x39, 0x5C, 0x00, 0x89, 0x46, 0x04, 0x40, 0x89, 0x56, 0x14, 0xA3, 0x18, 0x45, 0x5C, 0x00, 0x85,
    0xED, 0x75, 0x2D, 0x89, 0x6E, 0x1C, 0xA1, 0x10, 0x95, 0x9E, 0x00, 0x8B, 0x54, 0x24, 0x04, 0x83,
    0xC0, 0x70, 0xE8, 0x69, 0x9D, 0x01, 0x00, 0x8B, 0x15, 0x10, 0x95, 0x9E, 0x00, 0x8B, 0x12, 0xB8,
    0x14, 0x95, 0x9E, 0x00, 0xE8, 0xF7, 0x27, 0xFF, 0xFF, 0x5A, 0x83, 0xC4, 0x04, 0x5D, 0x5E, 0xC3,
    0x57, 0x51, 0x53, 0x89, 0xEF, 0x89, 0xD3, 0x29, 0xC9, 0x49, 0x31, 0xC0, 0xF2, 0xAE, 0xF7, 0xD1,
    0x49, 0xB8, 0x5C, 0xA2, 0x5A, 0x00, 0x8D, 0x51, 0x01, 0xE8, 0x92, 0x17, 0xFF, 0xFF, 0x89, 0xC7,
    0x89, 0x46, 0x1C, 0x89, 0xEE, 0x57, 0x8A, 0x06, 0x88, 0x07, 0x3C, 0x00, 0x74, 0x10, 0x8A, 0x46,
    0x01, 0x83, 0xC6, 0x02, 0x88, 0x47, 0x01, 0x83, 0xC7, 0x02, 0x3C, 0x00, 0x75, 0xE8, 0x5F, 0x5B,
    0x59, 0x5F, 0xEB, 0x92,
];

pub const R600O_480BB0_EA: u32 = 0x00480BB0;
pub const R600O_480BB0_SIZE: usize = 192;
pub const R600O_480BB0_SHA256: &str =
    "b0d11db9df6012427791f24ef535d9d65a60afb24598f1eef442095c7e862867";
pub const R600O_480BB0_FNV1A64: u64 = 0xA71D6145811A286F;
pub const R600O_480BB0_CODE: [u8; 192] = [
    0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x28, 0x89, 0x45, 0xEC, 0x89, 0x55, 0xF0, 0x89, 0x5D, 0xF4,
    0x8B, 0x45, 0xF4, 0xD9, 0x40, 0x0C, 0x8B, 0x45, 0xF4, 0xD8, 0x60, 0x04, 0xDC, 0x0D, 0x3B, 0x60,
    0x59, 0x00, 0x8B, 0x45, 0xF4, 0xD8, 0x40, 0x04, 0xE8, 0x4B, 0x60, 0x0C, 0x00, 0xDB, 0x5D, 0xFC,
    0x8B, 0x45, 0xF4, 0xD9, 0x00, 0xE8, 0x3E, 0x60, 0x0C, 0x00, 0xDB, 0x5D, 0xF8, 0x8B, 0x45, 0xF8,
    0x83, 0xC0, 0x13, 0x89, 0x45, 0xE0, 0x31, 0xC0, 0xE8, 0xB3, 0xE8, 0x01, 0x00, 0xE8, 0x8E, 0xFF,
    0xFF, 0xFF, 0x89, 0x45, 0xE4, 0x31, 0xD2, 0x89, 0x55, 0xD8, 0xEB, 0x41, 0x83, 0x3D, 0x84, 0x92,
    0x72, 0x00, 0x00, 0x74, 0x05, 0x8B, 0x45, 0xFC, 0xEB, 0x06, 0x8B, 0x45, 0xFC, 0x83, 0xC0, 0x0A,
    0x89, 0x45, 0xE8, 0x8B, 0x45, 0xE4, 0x50, 0x8B, 0x45, 0xD8, 0x01, 0xC0, 0x89, 0xC2, 0xC1, 0xE0,
    0x04, 0x29, 0xD0, 0x8B, 0x5D, 0xE0, 0x01, 0xC3, 0x8B, 0x55, 0xE8, 0x6A, 0x02, 0x8B, 0x45, 0xDC,
    0x31, 0xC9, 0xE8, 0x49, 0xED, 0x01, 0x00, 0x8B, 0x45, 0xD8, 0xFF, 0x45, 0xD8, 0x8B, 0x45, 0xD8,
    0x3B, 0x45, 0xEC, 0x7D, 0x16, 0x8B, 0x45, 0xD8, 0xC1, 0xE0, 0x02, 0x03, 0x45, 0xF0, 0x8B, 0x00,
    0x89, 0x45, 0xDC, 0x83, 0x7D, 0xDC, 0x00, 0x75, 0xA3, 0xEB, 0xDC, 0x89, 0xEC, 0x5D, 0x59, 0xC3,
];

pub const R600O_54F100_EA: u32 = 0x0054F100;
pub const R600O_54F100_SIZE: usize = 184;
pub const R600O_54F100_SHA256: &str =
    "238679b8d3f5ee9e14a37caf436f70cec8d4f817a5abeb3c47c38a0c32681151";
pub const R600O_54F100_FNV1A64: u64 = 0x30A48C9C160DDD4D;
pub const R600O_54F100_CODE: [u8; 184] = [
    0x53, 0x51, 0x52, 0x56, 0x83, 0x3D, 0xA8, 0xDA, 0x9E, 0x00, 0x00, 0x0F, 0x84, 0x6F, 0x00, 0x00,
    0x00, 0x8B, 0x0D, 0x28, 0x43, 0x5C, 0x00, 0x85, 0xC9, 0x74, 0x0E, 0x6A, 0x02, 0x6A, 0x00, 0x51,
    0x6A, 0x11, 0x2E, 0xFF, 0x15, 0x08, 0xF8, 0x58, 0x00, 0x8B, 0x35, 0x2C, 0x43, 0x5C, 0x00, 0x85,
    0xF6, 0x74, 0x0E, 0x6A, 0x02, 0x6A, 0x00, 0x56, 0x6A, 0x56, 0x2E, 0xFF, 0x15, 0x08, 0xF8, 0x58,
    0x00, 0xB8, 0x66, 0x04, 0x00, 0x00, 0x31, 0xC9, 0x31, 0xDB, 0x31, 0xD2, 0xE8, 0xCF, 0xEA, 0xFF,
    0xFF, 0x83, 0x3D, 0xA8, 0xDA, 0x9E, 0x00, 0x00, 0x74, 0x26, 0x31, 0xD2, 0x89, 0xD0, 0xE8, 0x2D,
    0x76, 0xFF, 0xFF, 0x89, 0xD0, 0xE8, 0x26, 0xB6, 0xFF, 0xFF, 0x3B, 0x15, 0xA8, 0xDA, 0x9E, 0x00,
    0x75, 0xEA, 0x8D, 0x80, 0x00, 0x00, 0x00, 0x00, 0x8D, 0x92, 0x00, 0x00, 0x00, 0x00, 0x8B, 0xC0,
    0x8B, 0x15, 0x40, 0x43, 0x5C, 0x00, 0x85, 0xD2, 0x74, 0x0D, 0x8D, 0x4A, 0xFF, 0x89, 0x0D, 0x40,
    0x43, 0x5C, 0x00, 0x85, 0xC9, 0x74, 0x05, 0x5E, 0x5A, 0x59, 0x5B, 0xC3, 0x57, 0x8B, 0x35, 0x48,
    0xD6, 0x9E, 0x00, 0x56, 0x8B, 0x3D, 0x60, 0x43, 0x5C, 0x00, 0x57, 0x2E, 0xFF, 0x15, 0x14, 0xF8,
    0x58, 0x00, 0x5F, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
];

pub const R600O_470590_EA: u32 = 0x00470590;
pub const R600O_470590_SIZE: usize = 183;
pub const R600O_470590_SHA256: &str =
    "be7df074bf00795ef5fef28be146d281915674718d57ca077642804ec064bf3a";
pub const R600O_470590_FNV1A64: u64 = 0x70724D0F2821CAB4;
pub const R600O_470590_CODE: [u8; 183] = [
    0x53, 0x51, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x83,
    0x3D, 0xD8, 0x9D, 0x68, 0x00, 0x00, 0x0F, 0x85, 0x73, 0x00, 0x00, 0x00, 0x83, 0x3D, 0xD4, 0x9D,
    0x68, 0x00, 0x00, 0x0F, 0x85, 0x66, 0x00, 0x00, 0x00, 0x83, 0x3D, 0xDC, 0x9D, 0x68, 0x00, 0x00,
    0x75, 0x5D, 0x83, 0x3D, 0xE0, 0x9D, 0x68, 0x00, 0x00, 0x75, 0x54, 0x83, 0x3D, 0xE4, 0x9D, 0x68,
    0x00, 0x00, 0x75, 0x4B, 0x83, 0x3D, 0x84, 0x92, 0x72, 0x00, 0x00, 0x75, 0x58, 0x83, 0x3D, 0xD0,
    0x9D, 0x68, 0x00, 0x00, 0x75, 0x1B, 0xB9, 0x01, 0x00, 0x00, 0x00, 0xB8, 0x0A, 0x00, 0x00, 0x00,
    0x8B, 0x15, 0xF0, 0x3C, 0x7C, 0x00, 0x89, 0x0D, 0xD0, 0x9D, 0x68, 0x00, 0xE8, 0xBF, 0xEE, 0xFA,
    0xFF, 0xBB, 0xFF, 0xFF, 0xFF, 0xFF, 0xBA, 0x05, 0x00, 0x00, 0x00, 0xA1, 0xF8, 0x9D, 0x68, 0x00,
    0xE8, 0x0B, 0xA8, 0x0D, 0x00, 0x31, 0xDB, 0x89, 0x1D, 0xF8, 0x9D, 0x68, 0x00, 0xEB, 0x16, 0x83,
    0x3D, 0xEC, 0x9D, 0x68, 0x00, 0x00, 0x74, 0x05, 0xE8, 0x53, 0x06, 0x00, 0x00, 0x31, 0xFF, 0x89,
    0x3D, 0xD0, 0x9D, 0x68, 0x00, 0x8B, 0x55, 0xFC, 0x8B, 0x45, 0xF8, 0xE8, 0x40, 0xC2, 0x04, 0x00,
    0x89, 0xEC, 0x5D, 0x5F, 0x59, 0x5B, 0xC3,
];

// 477220
pub const R600O_477220_R40: [i32; 7] = [10, 10, 10, 10, 10, 10, 10];
pub const R600O_477220_RCDC: [i32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R600O_477220_SLOT: [i32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R600O_477220_FILTER: [u32; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R600O_477220_TABLE: [i32; 50] = [
    -1, 7, 11, 1, 13, 4, 0, -1, -1, -1, -1, -1, 21, 14, 15, -1, 10, -1, 12, 5, 17, -1, 16, -1, -1,
    -1, -1, -1, -1, -1, -1, 6, 18, 22, -1, 8, 19, -1, -1, 9, -1, 2, 3, -1, -1, -1, -1, -1, -1, 20,
];
pub const R600O_477220_IDS: [i32; 16] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];

// 54B1D0
pub const R600O_54B1D0_GATE_BYTE: [u8; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R600O_54B1D0_GATE_DWORD: [u32; 7] = [
    0x207f01, 0x207f01, 0x207f01, 0x207f01, 0x207f01, 0x207f01, 0x200001,
];
pub const R600O_54B1D0_LOCK_BYTE2: [u8; 7] = [0, 0, 0, 0, 0, 1, 0];
pub const R600O_54B1D0_LOCK_DWORD: [u32; 7] = [
    0x1000020, 0x1000020, 0x1000020, 0x1000020, 0x1000020, 0x10020, 0x1000020,
];
pub const R600O_54B1D0_CS: [u32; 7] = [
    0xb40e40, 0x1f0e40, 0x1f0e40, 0x28f0e40, 0x1f0e40, 0xa80e40, 0x1f0e40,
];
pub const R600O_54B1D0_IDS: [[i32; 32]; 7] = [
    [
        1184, 1057, 98, 1091, 1124, 1157, 1222, 1255, 1288, 1321, 1354, 1387, 1420, 1453, 1486,
        1519, 1552, 1585, 626, 659, 692, 725, 758, 791, 824, 857, 890, 923, 956, 989, 1022, 1055,
    ],
    [
        1184, 65, 1058, 1091, 1124, 1157, 1222, 1255, 1288, 1321, 1354, 1387, 1420, 1453, 1486,
        527, 560, 593, 626, 659, 692, 725, 758, 791, 824, 857, 890, 923, 956, 989, 1022, 1055,
    ],
    [
        1184, 65, 1058, 1091, 1124, 1157, 1222, 1255, 1288, 1321, 1354, 1387, 1420, 1453, 1486,
        527, 560, 593, 626, 659, 692, 725, 758, 791, 824, 857, 890, 923, 956, 989, 1022, 1055,
    ],
    [
        1184, 1057, 98, 1091, 1124, 1157, 1222, 1255, 1288, 1321, 1354, 1387, 1420, 1453, 1486,
        1519, 1552, 1585, 626, 659, 692, 725, 758, 791, 824, 857, 890, 923, 956, 989, 1022, 1055,
    ],
    [
        1184, 1057, 98, 1091, 1124, 1157, 1222, 1255, 1288, 1321, 1354, 1387, 1420, 1453, 1486,
        1519, 1552, 593, 626, 659, 692, 725, 758, 791, 824, 857, 890, 923, 956, 989, 1022, 1055,
    ],
    [
        32, 65, 98, 131, 164, 197, 230, 263, 296, 329, 362, 395, 428, 461, 494, 527, 560, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    ],
    [
        1184, 1057, 1090, 131, 1124, 1157, 1222, 1255, 1288, 1321, 1354, 1387, 1420, 1453, 1486,
        1519, 1552, 1585, 626, 659, 692, 725, 758, 791, 824, 857, 890, 923, 956, 989, 1022, 1055,
    ],
];
pub const R600O_54B1D0_ACTIVE: [[u8; 32]; 7] = [
    [
        1, 1, 0, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        1, 1,
    ],
    [
        1, 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        1, 1,
    ],
    [
        1, 0, 1, 1, 1, 0, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        1, 1,
    ],
    [
        1, 1, 0, 1, 0, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        1, 1,
    ],
    [
        1, 1, 0, 1, 0, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        1, 1,
    ],
    [
        0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0,
    ],
    [
        1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0,
    ],
];
pub const R600O_54B1D0_GROUP: [[u8; 32]; 7] = [
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0,
    ],
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0,
    ],
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0,
    ],
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0,
    ],
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0,
    ],
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0,
    ],
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0,
    ],
];
pub const R600O_54B1D0_ACTIVE_COUNTS: [usize; 7] = [10, 9, 9, 8, 8, 2, 2];

// 547CA1
pub const R600O_547CA1_WRAPPER_547C8C: [u8; 10] = [83, 49, 219, 232, 13, 0, 0, 0, 91, 195];
pub const R600O_547CA1_HEAD16: [u8; 16] =
    [169, 7, 0, 0, 0, 15, 133, 167, 0, 0, 0, 131, 250, 0, 124, 63];
pub const R600O_547CA1_9EED20: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];

// 469840
pub const R600O_469840_GATE: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R600O_469840_SELECTOR: [u32; 7] = [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x10];
pub const R600O_469840_PTR_B8C: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R600O_469840_PTR_B94: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R600O_469840_PTR_B90: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R600O_469840_CALLBACK: [u32; 7] = [
    0x71221360, 0x73471360, 0x73471360, 0x73471360, 0x73471360, 0x73191360, 0x73191360,
];

// 554150
pub const R600O_554150_NEXT_ID: [u32; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R600O_554150_SEQ: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R600O_554150_OTHER: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R600O_554150_CTX: [u32; 7] = [
    0x52ee0b0, 0x295e0b0, 0x2a0e0b0, 0x297e0b0, 0x295e0b0, 0x295e0b0, 0x28de0b0,
];
pub const R600O_554150_POOL1_COUNT: [u32; 7] = [40, 40, 40, 40, 40, 40, 40];
pub const R600O_554150_POOL2_COUNT: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R600O_554150_POOL1_LOCK: [u32; 7] = [
    0xb40ee0, 0x1f0ee0, 0x1f0ee0, 0x28f0ee0, 0x1f0ee0, 0xa80ee0, 0x1f0ee0,
];
pub const R600O_554150_POOL2_LOCK: [u32; 7] = [
    0xb40e80, 0x1f0e80, 0x1f0e80, 0x28f0e80, 0x1f0e80, 0xa80e80, 0x1f0e80,
];
pub const R600O_554150_LITERAL: &str = "nul";

/// Round 641 observed-state oracle: `sub_554150` bytes read from the seven
/// dumps, executed against each dump's own pool state (a1 = NULL and
/// a1 = the dump literal "nul" at 0x59896A).  The arrays below are the
/// memory state observed after the dumped code returned (30-byte job node
/// at the popped head; EAX=1 because the SetEvent import was stubbed to 1).
pub const R600O_554150_ORACLE_HEAD: [u32; 7] = [
    0x52ee754, 0x295e754, 0x2a0e754, 0x297e754, 0x295e754, 0x295e754, 0x28de754,
];
pub const R600O_554150_ORACLE_NEXT: [u32; 7] = [
    0x52ee72c, 0x295e72c, 0x2a0e72c, 0x297e72c, 0x295e72c, 0x295e72c, 0x28de72c,
];
pub const R600O_554150_ORACLE_TAIL: [u32; 7] = [
    0x52ee13c, 0x295e13c, 0x2a0e13c, 0x297e13c, 0x295e13c, 0x295e13c, 0x28de13c,
];
/// Job dwords [4..0x24] after the a1==NULL path: only id=1, w20=2.
pub const R600O_554150_ORACLE_JOB_NULL: [u32; 10] = [0, 1, 0, 0, 0, 0, 0, 0, 2, 0];
/// Allocator critical section (545990) entered for the "nul" path; 7/7.
pub const R600O_554150_ORACLE_ALLOC_CS: [u32; 7] = [
    0xb40fc0, 0x1f0fc0, 0x1f0fc0, 0x28f0fc0, 0x1f0fc0, 0xa80fc0, 0x1f0fc0,
];
/// Actual 545990 return (name copy buffer) observed for a1=0x59896A.
pub const R600O_554150_ORACLE_ALLOC: [u32; 7] = [
    0x5c345b8, 0x32a45b8, 0x33545b8, 0x32c45b8, 0x32a45b8, 0x389d1c8, 0x32245b8,
];
/// `SetEvent(*[0x9e9510])` argument observed by the hooked import (5469D0).
pub const R600O_554150_ORACLE_SETEVENT: [u32; 7] = [2976, 2820, 2820, 2820, 2820, 2764, 2772];
/// Pool counts/head after the oracle: pool1 count 39 head = ORACLE_NEXT,
/// pool2 count 1 head=tail = ORACLE_HEAD, 5C4518 = 2.
pub const R600O_554150_ORACLE_POOL1_AFTER: [u32; 7] = [39; 7];
pub const R600O_554150_ORACLE_POOL2_AFTER: [u32; 7] = [1; 7];
pub const R600O_554150_ORACLE_NEXT_ID_AFTER: [u32; 7] = [2; 7];
/// For the a1=0x59896A path the job's +0x1C pointer is ORACLE_ALLOC and the
/// first four bytes there are the copied "nul\0" (byte string 6e 75 6c 00; LE u32 0x006c756e).
pub const R600O_554150_ORACLE_NAME_WORD: u32 = 0x006c_756e;

// 480BB0
pub const R600O_480BB0_COUNT: [u32; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R600O_480BB0_ARRAY_PTR: [u32; 7] = [
    0x72b6a4, 0x72b6a4, 0x72b6a4, 0x72b6a4, 0x72b6a4, 0x72b6a4, 0x72b6a4,
];
pub const R600O_480BB0_RECT: [f32; 4] = [127.5, 225.0, 352.5, 415.0];
pub const R600O_480BB0_ALPHA: [u32; 7] = [255, 255, 255, 255, 255, 255, 255];
pub const R600O_480BB0_PAUSE: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];
pub const R600O_480BB0_SELECTOR: [u32; 7] = [0, 0, 0, 0, 0, 1, 0];
pub const R600O_480BB0_HALF: f64 = 0.5;
pub const R600O_480BB0_TEXT_PTRS: [u32; 7] = [
    0x5ba799e, 0x321799e, 0x32c799e, 0x323799e, 0x321799e, 0x321799e, 0x319799e,
];

// 54F100
pub const R600O_54F100_HWND: [u32; 7] = [
    0x260594, 0xed0200, 0x4f068a, 0x8f105fe, 0x3ae074c, 0x27f0cee, 0xceb0750,
];
pub const R600O_54F100_UI_PARAM: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R600O_54F100_SPI56: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R600O_54F100_REFCOUNT: [u32; 7] = [0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x1];
pub const R600O_54F100_CLASS_PTR: [u32; 7] = [
    0x5bd084, 0x5bd084, 0x5bd084, 0x5bd084, 0x5bd084, 0x5bd084, 0x5bd084,
];
pub const R600O_54F100_HINSTANCE: [u32; 7] = [
    0x400000, 0x400000, 0x400000, 0x400000, 0x400000, 0x400000, 0x400000,
];
pub const R600O_54F100_CLASS_NAME: &str = "Need For Speed 4: High Stakes";

// 470590
pub const R600O_470590_LATCH_9dd8: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R600O_470590_LATCH_9dd4: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R600O_470590_LATCH_9ddc: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R600O_470590_LATCH_9de0: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R600O_470590_LATCH_9de4: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R600O_470590_DEC: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R600O_470590_DD0: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R600O_470590_DF8: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R600O_470590_PAUSE: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];
pub const R600O_470590_COLOR: [u32; 7] = [100, 100, 100, 100, 100, 97, 97];

// ===========================================================================
// Pure models extracted from the decompilation
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R600o477220State {
    /// dword_7C4B40 after the call.
    pub dword_7c4b40: i32,
    /// dword_7C4CDC after the call.
    pub dword_7c4cdc: i32,
    /// dword_68AB00 (only written when the id scan matched).
    pub dword_68ab00: Option<usize>,
}

/// 477220: replay the body after `450FC0(1, &7C4B80, &count, 0)` has filled
/// `enum_count`.  `ids[k]` is `*(int *)((char *)&unk_679522 + 2*k) >> 16`
/// (the 16-bit word array at 0x679524).  On a match the function calls
/// `4510F0(0, &7C4CDC, buf, 0)`; `lookup_ok`/`lookup_value` describe that
/// call's result and the first dword of its output struct.  `table` is the
/// 50-dword table at dword_68A15C consumed by 473450.
///
/// The no-match branch returns `table-id of the first record` and leaves
/// 7C4B40 at its just-written 0.
pub fn r600o_477220_state(
    a1: i32,
    ids: &[i32],
    enum_count: usize,
    lookup_ok: bool,
    lookup_value: Option<i32>,
    table: &[i32],
) -> R600o477220State {
    let mut st = R600o477220State {
        dword_7c4b40: 0,
        dword_7c4cdc: -1,
        dword_68ab00: None,
    };
    if enum_count == 0 {
        return st;
    }
    let mut found = None;
    for i in 0..enum_count {
        if ids.get(i).copied().unwrap_or(0) == a1 {
            found = Some(i);
            break;
        }
    }
    match found {
        Some(i) => {
            st.dword_7c4cdc = a1;
            st.dword_68ab00 = Some(i);
            if lookup_ok {
                if let Some(k) = lookup_value {
                    let v = if k >= 0 && (k as usize) < table.len() {
                        table[k as usize]
                    } else {
                        -1
                    };
                    st.dword_7c4b40 = if v == -1 { 0 } else { v };
                }
            }
            st
        }
        None => {
            st.dword_7c4cdc = ids.first().copied().unwrap_or(0);
            st
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R600o54b1d0Row {
    pub id: i32,
    /// byte at row+12 (0/1 in every dump).
    pub active: u8,
    /// byte at row+55: the group key used by the 32-row broadcast scan.
    pub group: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R600o54b1d0Call {
    /// 567E60's EAX: the slot index (not the id).
    pub slot: usize,
    /// 567E60's EDX: `a2 & 0xFFFF`.
    pub edx: u16,
    /// 567E60's EBX: a3 clamped to [-0x4000, 0x3FFF].
    pub ebx: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum R600o54b1d0Outcome {
    /// byte_9EF370 == 0 -> -10, no lock.
    GateOff,
    /// 564F18 returned -8 (negative id, active!=0/id mismatch, or no slot).
    LookupFailed,
    /// 54B904 has been entered; calls are the 567E60 invocations in order,
    /// then 54B91C leaves the lock and the function returns 0.
    Dispatch(Vec<R600o54b1d0Call>),
}

/// 54B1D0: gate `byte_9EF370`; lock; `564F18(a1@eax)` slot lookup (index is
/// `a1 & 0x1F`, needs row.active != 0 and row.id == a1); then either the
/// group broadcast (`group != 0`: call 567E60 for every row with the same
/// group, active == 1 and id >= 0) or one call for the looked-up slot.
/// `a2` is masked to 16 bits; `a3` is signed-clamped to [-0x4000, 0x3FFF].
pub fn r600o_54b1d0_run(
    a1: i32,
    a2: i32,
    a3: i32,
    gate: bool,
    rows: &[R600o54b1d0Row; 32],
) -> R600o54b1d0Outcome {
    if !gate {
        return R600o54b1d0Outcome::GateOff;
    }
    if a1 < 0 {
        return R600o54b1d0Outcome::LookupFailed;
    }
    let idx = (a1 & 0x1F) as usize;
    if rows[idx].active == 0 || rows[idx].id != a1 {
        return R600o54b1d0Outcome::LookupFailed;
    }
    let edx = (a2 as u32 & 0xFFFF) as u16;
    let ebx = a3.clamp(-0x4000, 0x3FFF);
    let group = rows[idx].group;
    if group != 0 {
        let mut calls = Vec::new();
        for (i, row) in rows.iter().enumerate() {
            if row.group == group && row.active == 1 && row.id >= 0 {
                calls.push(R600o54b1d0Call { slot: i, edx, ebx });
            }
        }
        R600o54b1d0Outcome::Dispatch(calls)
    } else {
        R600o54b1d0Outcome::Dispatch(vec![R600o54b1d0Call {
            slot: idx,
            edx,
            ebx,
        }])
    }
}

/// 547CA1's qword fast path is taken iff `bl != 0xFF && bl == bh`; the
/// replicated qword is produced by `fld qword [esp]` with EBX pushed twice.
pub fn r600o_547ca1_qword_path(bl: u8, bh: u8) -> bool {
    bl != 0xFF && bl == bh
}

/// 547CA1: x86 memset body (eax=dst, edx=count, bl=fill byte).  For
/// count >= 0 it writes exactly `count` bytes and returns the advanced
/// pointer (dst+count); a negative count returns immediately without writing
/// and returns the original pointer.  This model returns bytes written.
pub fn r600o_547ca1_fill(dst: &mut [u8], count: i32, value: u8) -> usize {
    if count < 0 {
        return 0;
    }
    let n = (count as usize).min(dst.len());
    dst[..n].fill(value);
    n
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R600o469840Offsets {
    pub b8c_bytes: u32,
    pub b94_bytes: u32,
    pub b90_bytes: u32,
    /// dword_5C3930 != 15 -> 128-byte rows at 0x686B8C.
    pub wide_row: bool,
}

/// 469840: only when dword_5B2B94 == 1.  With `b3..b0` the bytes of x, the
/// first two pointers are `68638C + 64*((b3*b0)>>11)` and
/// `68638C + 64*((b3*b2)>>11)`; the third uses
/// `68638C + 64*((b3*b1)>>11)` when dword_5C3930 == 15, else
/// `686B8C + 128*((b3*b1)>>11)`; then it calls
/// `dword_9E800C(701, 0x4696D0)` and returns that EAX.
pub fn r600o_469840_offsets(gate: u32, x: u32, selector_5c3930: u32) -> Option<R600o469840Offsets> {
    if gate != 1 {
        return None;
    }
    let b3 = (x >> 24) & 0xFF;
    let b2 = (x >> 16) & 0xFF;
    let b1 = (x >> 8) & 0xFF;
    let b0 = x & 0xFF;
    let first = (b3 * b0) >> 11;
    let second = (b3 * b2) >> 11;
    let third = (b3 * b1) >> 11;
    let wide_row = selector_5c3930 != 15;
    Some(R600o469840Offsets {
        b8c_bytes: first * 64,
        b94_bytes: second * 64,
        b90_bytes: if wide_row { third * 128 } else { third * 64 },
        wide_row,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R600o554150Job {
    /// [esi+0x04] = dword_5C4518 (the id before the increment).
    pub w04: u32,
    pub w08: u32,
    pub w0c: u32,
    pub w10: u32,
    /// [esi+0x14] = dword_5C3998.
    pub w14: u32,
    pub w18: u32,
    /// [esi+0x1C] = copied name pointer (0 when a1 == NULL).
    pub w1c: u32,
    pub w20: u32,
    pub w24: u32,
}

/// 554150: after `56DFD0([9E9510]+0x1C)` returned a node, the body writes
/// these dwords; it then stores `next_id + 1` back to dword_5C4518.  The
/// returned pair is (filled node, next dword_5C4518).
pub fn r600o_554150_init_job(next_id: u32, seq: u32, name_ptr: u32) -> (R600o554150Job, u32) {
    let job = R600o554150Job {
        w04: next_id,
        w08: 0,
        w0c: 0,
        w10: 0,
        w14: seq,
        w18: 0,
        w1c: name_ptr,
        w20: 2,
        w24: 0,
    };
    (job, next_id.wrapping_add(1))
}

/// 554150's name allocation size: `strlen(a1) + 1` bytes via 545990.
pub fn r600o_554150_name_alloc_size(name: &str) -> u32 {
    name.len() as u32 + 1
}

/// 554150's first step, 56DFD0 on the pool at [9E9510]+0x1C, succeeds iff
/// that pool's count is non-zero (all seven dumps: 40).
pub fn r600o_554150_can_allocate(pool1_count: u32) -> bool {
    pool1_count != 0
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R600o480bb0Draw {
    pub index: usize,
    pub text_ptr: u32,
    pub x: i32,
    pub y: i32,
    pub color: u32,
    pub selector: u32,
    pub align: u32,
}

/// 480BB0's x coordinate: the x87 sequence
/// `a3[3] - a3[1]`, `* 0.5`, `+ a3[1]`, then `_CHP` (0x546C28 sets the FPU
/// rounding control to truncate before frndint) -> trunc toward zero, then
/// `+10` when dword_729284 == 0.
pub fn r600o_480bb0_x(a3: &[f32; 4], mask_729284: u32) -> i32 {
    let v = ((f64::from(a3[3]) - f64::from(a3[1])) * 0.5 + f64::from(a3[1])).trunc() as i32;
    v + if mask_729284 == 0 { 10 } else { 0 }
}

/// 480BB0's first row y: trunc(a3[0]) + 19 (0x13).
pub fn r600o_480bb0_y0(a3: &[f32; 4]) -> i32 {
    (f64::from(a3[0]).trunc() as i32) + 19
}

/// 480B90: `(dword_726C9C << 24) | 0x34F9D5`.
pub fn r600o_480bb0_color(alpha_726c9c: u32) -> u32 {
    alpha_726c9c.wrapping_shl(24) | 0x34F9_D5
}

/// 480BB0: set selector 0 via 49F4B0, then for i in 0..count draw each
/// non-null entry of the pointer array at a2 (49F990 with a5=2, ecx=0):
/// x fixed, y = y0 + 30*i (the shift/sub chain 16*2i - 2i = 30i), colour
/// 480B90(), selector 0.
pub fn r600o_480bb0_draws(
    count: u32,
    entries: &[u32],
    a3: &[f32; 4],
    mask_729284: u32,
    alpha_726c9c: u32,
) -> Vec<R600o480bb0Draw> {
    let x = r600o_480bb0_x(a3, mask_729284);
    let y0 = r600o_480bb0_y0(a3);
    let color = r600o_480bb0_color(alpha_726c9c);
    let mut out = Vec::new();
    for i in 0..count as usize {
        let text_ptr = entries.get(i).copied().unwrap_or(0);
        if text_ptr != 0 {
            out.push(R600o480bb0Draw {
                index: i,
                text_ptr,
                x,
                y: y0.wrapping_add(30 * i as i32),
                color,
                selector: 0,
                align: 2,
            });
        }
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R600o54f100Action {
    SystemParametersInfo {
        action: u32,
        param: u32,
    },
    PostMessage {
        msg: u32,
    },
    /// One iteration of the pump loop: 546790(0) == SleepEx(0,true), then
    /// 54A790() timer callbacks; repeats while hWnd != 0.
    SleepEx {
        ms: u32,
    },
    PumpCallback,
    DecrementClassRefcount {
        before: u32,
        after: u32,
    },
    UnregisterClass {
        class_name: u32,
        hinstance: u32,
    },
}

/// 54F100: if hWnd != 0: optional SPI(0x11, uiParam, 0, 2), optional
/// SPI(0x56, 5C432C, 0, 2), then 54DC20(0x466,0,0,0) (PostMessageA) and the
/// SleepEx(0,true)/54A790 pump while hWnd stays non-zero.  Then, when
/// dword_5C4340 != 0, pre-decrement it and UnregisterClassA(class, hInstance)
/// exactly when it reaches zero.
///
/// Return-value correction (R641 asm 0x54F14C..0x54F1B7): EAX is the
/// PostMessageA return only when the pump loop is skipped; if the loop ran it
/// is the last `54A790()` return, and the refcount==1 path overwrites EAX with
/// the UnregisterClassA return.  It is not unconditionally the 54DC20 result.
pub fn r600o_54f100_plan(
    hwnd: u32,
    ui_param_5c4328: u32,
    spi56_5c432c: u32,
    class_refcount_5c4340: u32,
    class_name: u32,
    hinstance: u32,
) -> Vec<R600o54f100Action> {
    let mut out = Vec::new();
    if hwnd != 0 {
        if ui_param_5c4328 != 0 {
            out.push(R600o54f100Action::SystemParametersInfo {
                action: 0x11,
                param: ui_param_5c4328,
            });
        }
        if spi56_5c432c != 0 {
            out.push(R600o54f100Action::SystemParametersInfo {
                action: 0x56,
                param: spi56_5c432c,
            });
        }
        out.push(R600o54f100Action::PostMessage { msg: 0x466 });
        out.push(R600o54f100Action::SleepEx { ms: 0 });
        out.push(R600o54f100Action::PumpCallback);
    }
    if class_refcount_5c4340 != 0 {
        let after = class_refcount_5c4340 - 1;
        out.push(R600o54f100Action::DecrementClassRefcount {
            before: class_refcount_5c4340,
            after,
        });
        if after == 0 {
            out.push(R600o54f100Action::UnregisterClass {
                class_name,
                hinstance,
            });
        }
    }
    out
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R600o470590State {
    pub latch_dd8: u32,
    pub latch_dd4: u32,
    pub latch_ddc: u32,
    pub latch_de0: u32,
    pub latch_de4: u32,
    pub dec: u32,
    pub dd0: u32,
    pub df8: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R600o470590Action {
    Call470c80,
    SetDd0,
    ClearDd0,
    Call41f4c0 {
        a1: u32,
        a2: u32,
        a3: u32,
    },
    /// EAX = slot id (the old dword_689DF8), EDX = 5, EBX = -1.
    Call54ae20 {
        slot: u32,
        edx: u32,
        ebx: i32,
    },
    ClearDf8,
    Tail4bc880 {
        a1: i32,
        a2: i32,
    },
}

impl R600o470590State {
    pub fn any_latch(&self) -> bool {
        self.latch_dd8 != 0
            || self.latch_dd4 != 0
            || self.latch_ddc != 0
            || self.latch_de0 != 0
            || self.latch_de4 != 0
    }
}

/// 470590: if any of the five audio latches is non-zero -> optional 470C80
/// (when dword_689DEC != 0), then dword_689DD0 = 0.  Else when dword_729284
/// == 0 -> first call sets 689DD0=1 and calls 41F4C0(10, dword_7C3CF0, 1);
/// then 54AE20(slot=old 689DF8@eax, edx=5, ebx=-1) and 689DF8=0.  Always
/// tail-calls sub_4BC880(a1@eax, a2@edx) whose EAX becomes the result.
pub fn r600o_470590_step(
    state: &mut R600o470590State,
    a1: i32,
    a2: i32,
    pause_729284: u32,
    color_7c3cf0: u32,
) -> Vec<R600o470590Action> {
    let mut out = Vec::new();
    if state.any_latch() {
        if state.dec != 0 {
            out.push(R600o470590Action::Call470c80);
        }
        state.dd0 = 0;
        out.push(R600o470590Action::ClearDd0);
    } else if pause_729284 == 0 {
        if state.dd0 == 0 {
            state.dd0 = 1;
            out.push(R600o470590Action::SetDd0);
            out.push(R600o470590Action::Call41f4c0 {
                a1: 10,
                a2: color_7c3cf0,
                a3: 1,
            });
        }
        out.push(R600o470590Action::Call54ae20 {
            slot: state.df8,
            edx: 5,
            ebx: -1,
        });
        state.df8 = 0;
        out.push(R600o470590Action::ClearDf8);
    }
    out.push(R600o470590Action::Tail4bc880 { a1, a2 });
    out
}

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(d: usize) -> [R600o54b1d0Row; 32] {
        let mut rows = [R600o54b1d0Row {
            id: 0,
            active: 0,
            group: 0,
        }; 32];
        for (i, row) in rows.iter_mut().enumerate() {
            row.id = R600O_54B1D0_IDS[d][i];
            row.active = R600O_54B1D0_ACTIVE[d][i];
            row.group = R600O_54B1D0_GROUP[d][i];
        }
        rows
    }

    #[test]
    fn r600o_code_hashes_pin_the_same_eight_bodies_in_all_seven_dumps() {
        assert_eq!(R600O_477220_CODE.len(), 251);
        assert_eq!(R600O_54B1D0_CODE.len(), 250);
        assert_eq!(R600O_547CA1_CODE.len(), 244);
        assert_eq!(R600O_469840_CODE.len(), 242);
        assert_eq!(R600O_554150_CODE.len(), 212);
        assert_eq!(R600O_480BB0_CODE.len(), 192);
        assert_eq!(R600O_54F100_CODE.len(), 184);
        assert_eq!(R600O_470590_CODE.len(), 183);
        assert_eq!(r600o_fnv1a64(&R600O_477220_CODE), R600O_477220_FNV1A64);
        assert_eq!(r600o_fnv1a64(&R600O_54B1D0_CODE), R600O_54B1D0_FNV1A64);
        assert_eq!(r600o_fnv1a64(&R600O_547CA1_CODE), R600O_547CA1_FNV1A64);
        assert_eq!(r600o_fnv1a64(&R600O_469840_CODE), R600O_469840_FNV1A64);
        assert_eq!(r600o_fnv1a64(&R600O_554150_CODE), R600O_554150_FNV1A64);
        assert_eq!(r600o_fnv1a64(&R600O_480BB0_CODE), R600O_480BB0_FNV1A64);
        assert_eq!(r600o_fnv1a64(&R600O_54F100_CODE), R600O_54F100_FNV1A64);
        assert_eq!(r600o_fnv1a64(&R600O_470590_CODE), R600O_470590_FNV1A64);
        assert_eq!(&R600O_477220_CODE[0..4], &[0x53, 0x51, 0x52, 0x56]);
        assert_eq!(&R600O_54B1D0_CODE[0..4], &[0x51, 0x57, 0x55, 0x83]);
        assert_eq!(&R600O_547CA1_CODE[0..4], &[0xA9, 0x07, 0x00, 0x00]);
        assert_eq!(&R600O_469840_CODE[0..4], &[0x51, 0x52, 0x55, 0x89]);
        assert_eq!(&R600O_554150_CODE[0..4], &[0x56, 0x55, 0x83, 0xEC]);
        assert_eq!(&R600O_480BB0_CODE[0..4], &[0x51, 0x55, 0x89, 0xE5]);
        assert_eq!(&R600O_54F100_CODE[0..4], &[0x53, 0x51, 0x52, 0x56]);
        assert_eq!(&R600O_470590_CODE[0..4], &[0x53, 0x51, 0x57, 0x55]);
    }

    #[test]
    fn r600o_477220_dump_state_is_reproduced() {
        assert_eq!(R600O_477220_R40, [10; 7]);
        assert_eq!(R600O_477220_RCDC, [0; 7]);
        assert_eq!(R600O_477220_SLOT, [0; 7]);
        assert_eq!(R600O_477220_FILTER, [1; 7]);
        assert_eq!(R600O_477220_IDS, [0; 16]);
        assert_eq!(R600O_477220_TABLE.iter().position(|&v| v == 10), Some(16));
        assert_eq!(R600O_477220_TABLE[16], 10);
        for count in 1..=16usize {
            let st = r600o_477220_state(
                0,
                &R600O_477220_IDS,
                count,
                true,
                Some(16),
                &R600O_477220_TABLE,
            );
            assert_eq!(st.dword_7c4b40, R600O_477220_R40[0]);
            assert_eq!(st.dword_7c4cdc, R600O_477220_RCDC[0]);
            assert_eq!(st.dword_68ab00, Some(0));
        }
        // count == 0 goes through the short branch: 0 / -1, no slot write.
        let empty =
            r600o_477220_state(0, &R600O_477220_IDS, 0, true, Some(16), &R600O_477220_TABLE);
        assert_eq!(
            (empty.dword_7c4b40, empty.dword_7c4cdc, empty.dword_68ab00),
            (0, -1, None)
        );
        // no match: 7C4CDC falls back to the first record's high word and
        // 7C4B40 stays 0.
        let none = r600o_477220_state(
            5,
            &R600O_477220_IDS,
            16,
            true,
            Some(16),
            &R600O_477220_TABLE,
        );
        assert_eq!(
            (none.dword_7c4b40, none.dword_7c4cdc, none.dword_68ab00),
            (0, 0, None)
        );
        // failed 4510F0 leaves 7C4B40 = 0; -1 from 473450 is also mapped to 0.
        let fail = r600o_477220_state(0, &R600O_477220_IDS, 16, false, None, &R600O_477220_TABLE);
        assert_eq!(fail.dword_7c4b40, 0);
        let minus1 =
            r600o_477220_state(0, &R600O_477220_IDS, 16, true, Some(0), &R600O_477220_TABLE);
        assert_eq!(minus1.dword_7c4b40, 0);
        assert_eq!(R600O_477220_TABLE[0], -1);
    }

    #[test]
    fn r600o_54b1d0_rows_reproduce_lookup_and_dispatch() {
        assert_eq!(R600O_54B1D0_GATE_BYTE, [1; 7]);
        assert_eq!(R600O_54B1D0_ACTIVE_COUNTS, [10, 9, 9, 8, 8, 2, 2]);
        assert_eq!(R600O_54B1D0_LOCK_BYTE2, [0, 0, 0, 0, 0, 1, 0]);
        assert!(R600O_54B1D0_CS.iter().all(|&x| x != 0));
        for d in 0..7 {
            assert_eq!(R600O_54B1D0_GROUP[d], [0u8; 32]);
            let t = rows(d);
            let gate = R600O_54B1D0_GATE_BYTE[d] != 0;
            assert!(gate);
            for i in 0..32 {
                let id = R600O_54B1D0_IDS[d][i];
                if R600O_54B1D0_ACTIVE[d][i] != 0 {
                    let got = r600o_54b1d0_run(id, 0x1234, 100, gate, &t);
                    assert_eq!(
                        got,
                        R600o54b1d0Outcome::Dispatch(vec![R600o54b1d0Call {
                            slot: i,
                            edx: 0x1234,
                            ebx: 100
                        }]),
                        "dump {d} slot {i}"
                    );
                    // id+0x20 has the same low 5 bits but the id compare fails.
                    assert_eq!(
                        r600o_54b1d0_run(id.wrapping_add(0x20), 0, 0, gate, &t),
                        R600o54b1d0Outcome::LookupFailed
                    );
                } else if (id & 0x1F) == i as i32 {
                    assert_eq!(
                        r600o_54b1d0_run(id, 0, 0, gate, &t),
                        R600o54b1d0Outcome::LookupFailed,
                        "dump {d} inactive slot {i}"
                    );
                }
            }
            // 564F18 rejects negative ids on the gate-open path.
            assert_eq!(
                r600o_54b1d0_run(-1, 0, 0, gate, &t),
                R600o54b1d0Outcome::LookupFailed
            );
            // 54B1D0 gate check is first: byte_9EF370 == 0 -> -10.
            assert_eq!(
                r600o_54b1d0_run(0, 0, 0, false, &t),
                R600o54b1d0Outcome::GateOff
            );
        }
        let t = rows(0);
        let id0 = R600O_54B1D0_IDS[0][0];
        let clamped_hi = r600o_54b1d0_run(id0, 0x1234_5678, 0x5000, true, &t);
        let clamped_lo = r600o_54b1d0_run(id0, -1, -0x5000, true, &t);
        let call_hi = match clamped_hi {
            R600o54b1d0Outcome::Dispatch(c) => c[0],
            _ => panic!("expected dispatch"),
        };
        let call_lo = match clamped_lo {
            R600o54b1d0Outcome::Dispatch(c) => c[0],
            _ => panic!("expected dispatch"),
        };
        assert_eq!((call_hi.edx, call_hi.ebx), (0x5678, 0x3FFF));
        assert_eq!((call_lo.edx, call_lo.ebx), (0xFFFF, -0x4000));
        // Synthetic non-zero group: every active row of the same group is
        // called in ascending slot order.
        let mut g = [R600o54b1d0Row {
            id: 0,
            active: 0,
            group: 0,
        }; 32];
        g[3] = R600o54b1d0Row {
            id: 3,
            active: 1,
            group: 9,
        };
        g[7] = R600o54b1d0Row {
            id: 7,
            active: 1,
            group: 9,
        };
        g[9] = R600o54b1d0Row {
            id: 9,
            active: 1,
            group: 8,
        };
        let got = r600o_54b1d0_run(3, 1, 2, true, &g);
        assert_eq!(
            got,
            R600o54b1d0Outcome::Dispatch(vec![
                R600o54b1d0Call {
                    slot: 3,
                    edx: 1,
                    ebx: 2
                },
                R600o54b1d0Call {
                    slot: 7,
                    edx: 1,
                    ebx: 2
                },
            ])
        );
        assert_eq!(
            r600o_54b1d0_run(7, 1, 2, true, &g),
            R600o54b1d0Outcome::Dispatch(vec![
                R600o54b1d0Call {
                    slot: 3,
                    edx: 1,
                    ebx: 2
                },
                R600o54b1d0Call {
                    slot: 7,
                    edx: 1,
                    ebx: 2
                },
            ])
        );
    }

    #[test]
    fn r600o_547ca1_code_and_fill_model_match_dump() {
        assert_eq!(
            R600O_547CA1_WRAPPER_547C8C,
            [0x53, 0x31, 0xDB, 0xE8, 0x0D, 0x00, 0x00, 0x00, 0x5B, 0xC3]
        );
        let rel = i32::from_le_bytes([
            R600O_547CA1_WRAPPER_547C8C[4],
            R600O_547CA1_WRAPPER_547C8C[5],
            R600O_547CA1_WRAPPER_547C8C[6],
            R600O_547CA1_WRAPPER_547C8C[7],
        ]);
        assert_eq!(0x0054_7C8Cu32 + 8 + rel as u32, R600O_547CA1_EA);
        assert_eq!(
            R600O_547CA1_HEAD16,
            [0xA9, 0x07, 0, 0, 0, 0x0F, 0x85, 0xA7, 0, 0, 0, 0x83, 0xFA, 0, 0x7C, 0x3F]
        );
        assert_eq!(R600O_547CA1_9EED20, [0; 7]);
        assert!(r600o_547ca1_qword_path(0, 0));
        assert!(r600o_547ca1_qword_path(0x11, 0x11));
        assert!(!r600o_547ca1_qword_path(0xFF, 0xFF));
        assert!(!r600o_547ca1_qword_path(0x11, 0x22));
        for align in 0..8usize {
            for count in 0..=48i32 {
                for value in [0u8, 0x01, 0x11, 0x22, 0xFF] {
                    let mut buf = [0xA5u8; 80];
                    let dst = &mut buf[align..align + 64];
                    let got = r600o_547ca1_fill(dst, count, value);
                    assert_eq!(got, count as usize, "align {align} count {count}");
                    assert!(dst[..count as usize].iter().all(|&b| b == value));
                    assert!(dst[count as usize..].iter().all(|&b| b == 0xA5));
                }
            }
        }
        let mut guard = [0x5Au8; 8];
        assert_eq!(r600o_547ca1_fill(&mut guard, -3, 0), 0);
        assert_eq!(guard, [0x5Au8; 8]);
        assert_eq!(r600o_547ca1_fill(&mut guard, 0, 0x77), 0);
        assert_eq!(guard, [0x5Au8; 8]);
    }

    #[test]
    fn r600o_469840_gate_and_wide_offsets_match_dump() {
        assert_eq!(R600O_469840_GATE, [0; 7]);
        assert_eq!(R600O_469840_SELECTOR, [0x10; 7]);
        assert_eq!(R600O_469840_PTR_B8C, [0; 7]);
        assert_eq!(R600O_469840_PTR_B94, [0; 7]);
        assert_eq!(R600O_469840_PTR_B90, [0; 7]);
        assert!(R600O_469840_CALLBACK.iter().all(|&x| x != 0));
        for d in 0..7 {
            assert_eq!(
                r600o_469840_offsets(R600O_469840_GATE[d], 0xE122_3344, R600O_469840_SELECTOR[d]),
                None
            );
            // dword_5C3930 == 16 (not 15) selects the 128-byte row at 686B8C.
            assert_ne!(R600O_469840_SELECTOR[d], 15);
        }
        let wide = r600o_469840_offsets(1, 0xE122_3344, 16).unwrap();
        assert_eq!(
            (
                wide.b8c_bytes,
                wide.b94_bytes,
                wide.b90_bytes,
                wide.wide_row
            ),
            (448, 192, 640, true)
        );
        let narrow = r600o_469840_offsets(1, 0xE122_3344, 15).unwrap();
        assert_eq!(
            (
                narrow.b8c_bytes,
                narrow.b94_bytes,
                narrow.b90_bytes,
                narrow.wide_row
            ),
            (448, 192, 320, false)
        );
        assert_eq!(r600o_469840_offsets(0, 0xFFFF_FFFF, 16), None);
        // immediates: push 0x4696D0; push 0x2BD; call ds:[0x9E800C]
        assert_eq!(
            &R600O_469840_CODE[0xDC..0xE1],
            &[0x68, 0xD0, 0x96, 0x46, 0x00]
        );
        assert_eq!(
            &R600O_469840_CODE[0xE1..0xE6],
            &[0x68, 0xBD, 0x02, 0x00, 0x00]
        );
        assert_eq!(
            &R600O_469840_CODE[0xE6..0xEC],
            &[0xFF, 0x15, 0x0C, 0x80, 0x9E, 0x00]
        );
    }

    #[test]
    fn r600o_554150_job_preconditions_and_layout_match_dump() {
        assert_eq!(R600O_554150_NEXT_ID, [1; 7]);
        assert_eq!(R600O_554150_SEQ, [0; 7]);
        assert_eq!(R600O_554150_OTHER, [0; 7]);
        assert_eq!(R600O_554150_POOL1_COUNT, [40; 7]);
        assert_eq!(R600O_554150_POOL2_COUNT, [0; 7]);
        assert!(R600O_554150_CTX.iter().all(|&x| x != 0));
        assert!(R600O_554150_POOL1_LOCK.iter().all(|&x| x != 0));
        assert!(R600O_554150_POOL2_LOCK.iter().all(|&x| x != 0));
        assert_eq!(R600O_554150_LITERAL, "nul");
        for d in 0..7 {
            assert!(r600o_554150_can_allocate(R600O_554150_POOL1_COUNT[d]));
            assert_eq!(R600O_554150_POOL2_COUNT[d], 0);
        }
        let (job, next) = r600o_554150_init_job(R600O_554150_NEXT_ID[0], R600O_554150_SEQ[0], 0);
        assert_eq!(job.w04, 1);
        assert_eq!(job.w08, 0);
        assert_eq!(job.w0c, 0);
        assert_eq!(job.w10, 0);
        assert_eq!(job.w14, 0);
        assert_eq!(job.w18, 0);
        assert_eq!(job.w1c, 0);
        assert_eq!(job.w20, 2);
        assert_eq!(job.w24, 0);
        assert_eq!(next, 2);
        let (named, _) = r600o_554150_init_job(1, 0, 0x1234);
        assert_eq!(named.w1c, 0x1234);
        assert_eq!(r600o_554150_name_alloc_size(R600O_554150_LITERAL), 4);
    }

    #[test]
    fn r600o_480bb0_dump_rect_and_capture_event_produce_draws() {
        assert_eq!(R600O_480BB0_COUNT, [1; 7]);
        assert_eq!(R600O_480BB0_ARRAY_PTR, [0x0072_B6A4; 7]);
        assert_eq!(R600O_480BB0_RECT, [127.5, 225.0, 352.5, 415.0]);
        assert_eq!(R600O_480BB0_ALPHA, [255; 7]);
        assert_eq!(R600O_480BB0_PAUSE, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(R600O_480BB0_SELECTOR, [0, 0, 0, 0, 0, 1, 0]);
        assert_eq!(R600O_480BB0_HALF, 0.5);
        assert!(R600O_480BB0_TEXT_PTRS.iter().all(|&x| x != 0));
        assert_eq!(R600O_480BB0_RECT[0].trunc() as i32 + 19, 146);
        assert_eq!(r600o_480bb0_y0(&R600O_480BB0_RECT), 146);
        assert_eq!(r600o_480bb0_x(&R600O_480BB0_RECT, 1), 320);
        assert_eq!(r600o_480bb0_x(&R600O_480BB0_RECT, 0), 330);
        assert_eq!(r600o_480bb0_color(0xFF), 0xFF34_F9D5);
        assert_eq!(r600o_480bb0_color(0x28), 0x2834_F9D5);
        for d in 0..7 {
            let draws = r600o_480bb0_draws(
                R600O_480BB0_COUNT[d],
                &[R600O_480BB0_TEXT_PTRS[d]],
                &R600O_480BB0_RECT,
                R600O_480BB0_PAUSE[d],
                R600O_480BB0_ALPHA[d],
            );
            assert_eq!(draws.len(), 1);
            let draw = draws[0];
            assert_eq!(draw.text_ptr, R600O_480BB0_TEXT_PTRS[d]);
            assert_eq!(draw.x, if d == 5 { 330 } else { 320 });
            assert_eq!(draw.y, 146);
            assert_eq!(draw.color, 0xFF34_F9D5);
            assert_eq!(draw.selector, 0);
            assert_eq!(draw.align, 2);
        }
        // The R594-A capture event at return address 0x480c47 (the call at
        // 0x480c42 is `call 0x49F990`) with 729284 == 0 observed x=330,
        // y=146, selector=0, align=2, colour 0x2834F9D5.
        assert_eq!(0x0048_0C42u32 + 5, 0x0048_0C47);
        assert_eq!(R600O_480BB0_CODE[0x92], 0xE8);
        let rel = i32::from_le_bytes([
            R600O_480BB0_CODE[0x93],
            R600O_480BB0_CODE[0x94],
            R600O_480BB0_CODE[0x95],
            R600O_480BB0_CODE[0x96],
        ]);
        assert_eq!(0x0048_0C47u32.wrapping_add(rel as u32), 0x0049_F990);
        let ev = r600o_480bb0_draws(1, &[0x0321_799E], &R600O_480BB0_RECT, 0, 0x28);
        assert_eq!(
            (ev[0].x, ev[0].y, ev[0].color, ev[0].align),
            (330, 146, 0x2834_F9D5, 2)
        );
    }

    #[test]
    fn r600o_54f100_dump_state_plan_matches_decompiled_actions() {
        assert_eq!(
            R600O_54F100_HWND,
            [0x260594, 0xED0200, 0x4F068A, 0x8F105FE, 0x3AE074C, 0x27F0CEE, 0xCEB0750]
        );
        assert_eq!(R600O_54F100_UI_PARAM, [0; 7]);
        assert_eq!(R600O_54F100_SPI56, [0; 7]);
        assert_eq!(R600O_54F100_REFCOUNT, [1; 7]);
        assert_eq!(R600O_54F100_CLASS_PTR, [0x005B_D084; 7]);
        assert_eq!(R600O_54F100_HINSTANCE, [0x0040_0000; 7]);
        assert_eq!(R600O_54F100_CLASS_NAME, "Need For Speed 4: High Stakes");
        for d in 0..7 {
            assert_ne!(R600O_54F100_HWND[d], 0);
            let plan = r600o_54f100_plan(
                R600O_54F100_HWND[d],
                R600O_54F100_UI_PARAM[d],
                R600O_54F100_SPI56[d],
                R600O_54F100_REFCOUNT[d],
                R600O_54F100_CLASS_PTR[d],
                R600O_54F100_HINSTANCE[d],
            );
            assert_eq!(
                plan,
                vec![
                    R600o54f100Action::PostMessage { msg: 0x466 },
                    R600o54f100Action::SleepEx { ms: 0 },
                    R600o54f100Action::PumpCallback,
                    R600o54f100Action::DecrementClassRefcount {
                        before: 1,
                        after: 0
                    },
                    R600o54f100Action::UnregisterClass {
                        class_name: 0x005B_D084,
                        hinstance: 0x0040_0000
                    },
                ]
            );
        }
        // A different state exercises the two optional SPI calls and does
        // not unregister while the refcount stays non-zero.
        let plan = r600o_54f100_plan(0x1234, 7, 9, 2, 0x1111, 0x2222);
        assert_eq!(
            plan,
            vec![
                R600o54f100Action::SystemParametersInfo {
                    action: 0x11,
                    param: 7
                },
                R600o54f100Action::SystemParametersInfo {
                    action: 0x56,
                    param: 9
                },
                R600o54f100Action::PostMessage { msg: 0x466 },
                R600o54f100Action::SleepEx { ms: 0 },
                R600o54f100Action::PumpCallback,
                R600o54f100Action::DecrementClassRefcount {
                    before: 2,
                    after: 1
                },
            ]
        );
        assert!(r600o_54f100_plan(0, 0, 0, 0, 0x1111, 0x2222).is_empty());
    }

    #[test]
    fn r600o_470590_dump_states_and_plans() {
        assert_eq!(R600O_470590_LATCH_9dd8, [0; 7]);
        assert_eq!(R600O_470590_LATCH_9dd4, [0; 7]);
        assert_eq!(R600O_470590_LATCH_9ddc, [0; 7]);
        assert_eq!(R600O_470590_LATCH_9de0, [0; 7]);
        assert_eq!(R600O_470590_LATCH_9de4, [0; 7]);
        assert_eq!(R600O_470590_DEC, [0; 7]);
        assert_eq!(R600O_470590_DD0, [0; 7]);
        assert_eq!(R600O_470590_DF8, [0; 7]);
        assert_eq!(R600O_470590_PAUSE, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(R600O_470590_COLOR, [100, 100, 100, 100, 100, 97, 97]);
        for d in 0..7 {
            let mut st = R600o470590State {
                latch_dd8: R600O_470590_LATCH_9dd8[d],
                latch_dd4: R600O_470590_LATCH_9dd4[d],
                latch_ddc: R600O_470590_LATCH_9ddc[d],
                latch_de0: R600O_470590_LATCH_9de0[d],
                latch_de4: R600O_470590_LATCH_9de4[d],
                dec: R600O_470590_DEC[d],
                dd0: R600O_470590_DD0[d],
                df8: R600O_470590_DF8[d],
            };
            let before = st;
            let acts =
                r600o_470590_step(&mut st, 4, 8, R600O_470590_PAUSE[d], R600O_470590_COLOR[d]);
            if d != 5 {
                assert_eq!(acts, vec![R600o470590Action::Tail4bc880 { a1: 4, a2: 8 }]);
                assert_eq!(st, before);
            } else {
                assert_eq!(
                    acts,
                    vec![
                        R600o470590Action::SetDd0,
                        R600o470590Action::Call41f4c0 {
                            a1: 10,
                            a2: 97,
                            a3: 1
                        },
                        R600o470590Action::Call54ae20 {
                            slot: 0,
                            edx: 5,
                            ebx: -1
                        },
                        R600o470590Action::ClearDf8,
                        R600o470590Action::Tail4bc880 { a1: 4, a2: 8 },
                    ]
                );
                assert_eq!(st.dd0, 1);
                assert_eq!(st.df8, 0);
            }
        }
        let mut st = R600o470590State::default();
        st.latch_dd8 = 1;
        st.dec = 1;
        st.dd0 = 1;
        let acts = r600o_470590_step(&mut st, 1, 2, 0, 100);
        assert_eq!(
            acts,
            vec![
                R600o470590Action::Call470c80,
                R600o470590Action::ClearDd0,
                R600o470590Action::Tail4bc880 { a1: 1, a2: 2 },
            ]
        );
        assert_eq!(st.dd0, 0);
        let mut st = R600o470590State::default();
        st.latch_de4 = 1;
        st.dd0 = 1;
        let acts = r600o_470590_step(&mut st, 1, 2, 1, 100);
        assert_eq!(
            acts,
            vec![
                R600o470590Action::ClearDd0,
                R600o470590Action::Tail4bc880 { a1: 1, a2: 2 },
            ]
        );
    }

    #[test]
    fn r600o_554150_unicorn_oracle_observes_real_pool_pop_and_job_write_in_seven_dumps() {
        // Round 641: 0x554150 dump bytes executed against dump's own pool memory.
        for d in 0..7 {
            // popped head, its successor, and the (unchanged) tail relation.
            assert_eq!(
                R600O_554150_ORACLE_HEAD[d] - R600O_554150_ORACLE_NEXT[d],
                0x28
            );
            assert_eq!(
                R600O_554150_ORACLE_HEAD[d] - R600O_554150_ORACLE_TAIL[d],
                0x618
            );
            // observed post-state: both pools have count/flags 3 and share the comparator.
            assert_eq!(R600O_554150_ORACLE_POOL1_AFTER[d], 39);
            assert_eq!(R600O_554150_ORACLE_POOL2_AFTER[d], 1);
            assert_eq!(R600O_554150_ORACLE_NEXT_ID_AFTER[d], 2);
        }
        assert_eq!(R600O_554150_ORACLE_JOB_NULL, [0, 1, 0, 0, 0, 0, 0, 0, 2, 0]);
        assert_eq!(
            R600O_554150_ORACLE_SETEVENT,
            [2976, 2820, 2820, 2820, 2820, 2764, 2772]
        );
        for d in 0..7 {
            // a1="nul": allocator path runs (545990 CS) and job+0x1c = alloc.
            assert_ne!(R600O_554150_ORACLE_ALLOC[d], 0);
            assert_eq!(R600O_554150_ORACLE_ALLOC[d] & 3, 0);
            assert!(R600O_554150_ORACLE_ALLOC_CS[d] != 0);
        }
        assert_eq!(R600O_554150_ORACLE_NAME_WORD, u32::from_le_bytes(*b"nul\0"));
    }
}

// ===========================================================================
// Round 640 group 5 — observed-state (dump-code oracle) checks.
// ===========================================================================
#[cfg(test)]
mod round640_r5_oracle {
    use super::*;

    /// `sub_469840`: gate dword_5B2B94==0 in 7/7 dumps.  Dump code executed for
    /// x in {0xE1223344, 0, 0xFF00AA55} (7x3 calls): EAX == x, no write to
    /// 5B2B94/687B8C/687B90/687B94, no callback (the function returns at once).
    pub const R640_R5_469840_PROBES: [u32; 3] = [0xE122_3344, 0, 0xFF00_AA55];
    pub const R640_R5_469840_ORACLE_CHANGED: [usize; 3] = [0, 0, 0];

    /// `sub_470590`: 6 race dumps (729284==1) only tail-call 4BC880 with the
    /// original EAX/EDX; dialog (729284==0) flips 689DD0 0->1, calls
    /// 41F4C0(10, 97, 1), 54AE20(old 689DF8=0, 5, -1), then 4BC880(EAX,EDX).
    pub const R640_R5_470590_EAX: u32 = 0x1111_1111;
    pub const R640_R5_470590_EDX: u32 = 0x2222_2222;
    pub const R640_R5_470590_TAIL_RET: u32 = 0x5A5A_5A5A;
    pub const R640_R5_470590_DIALOG_COLOR: u32 = 97;

    #[test]
    fn r640_r5_469840_dump_code_oracle_gate_zero_passthrough() {
        for d in 0..7 {
            assert_eq!(R600O_469840_GATE[d], 0);
            assert_eq!(R600O_469840_SELECTOR[d], 16);
            assert_eq!(R600O_469840_PTR_B8C[d], 0);
            assert_eq!(R600O_469840_PTR_B90[d], 0);
            assert_eq!(R600O_469840_PTR_B94[d], 0);
            for &x in R640_R5_469840_PROBES.iter() {
                assert!(
                    r600o_469840_offsets(R600O_469840_GATE[d], x, R600O_469840_SELECTOR[d])
                        .is_none()
                );
            }
        }
        assert_eq!(R640_R5_469840_ORACLE_CHANGED, [0, 0, 0]);
    }

    #[test]
    fn r640_r5_470590_dump_code_oracle_branches() {
        assert_eq!(R600O_470590_PAUSE, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(R600O_470590_COLOR, [100, 100, 100, 100, 100, 97, 97]);
        for d in 0..7 {
            let mut st = R600o470590State {
                latch_dd8: R600O_470590_LATCH_9dd8[d],
                latch_dd4: R600O_470590_LATCH_9dd4[d],
                latch_ddc: R600O_470590_LATCH_9ddc[d],
                latch_de0: R600O_470590_LATCH_9de0[d],
                latch_de4: R600O_470590_LATCH_9de4[d],
                dec: R600O_470590_DEC[d],
                dd0: R600O_470590_DD0[d],
                df8: R600O_470590_DF8[d],
            };
            let acts = r600o_470590_step(
                &mut st,
                R640_R5_470590_EAX as i32,
                R640_R5_470590_EDX as i32,
                R600O_470590_PAUSE[d],
                R600O_470590_COLOR[d],
            );
            if d != 5 {
                assert_eq!(
                    acts,
                    vec![R600o470590Action::Tail4bc880 {
                        a1: R640_R5_470590_EAX as i32,
                        a2: R640_R5_470590_EDX as i32
                    }]
                );
                assert_eq!(st.dd0, 0);
            } else {
                assert_eq!(acts.len(), 5);
                assert_eq!(acts[0], R600o470590Action::SetDd0);
                assert_eq!(
                    acts[1],
                    R600o470590Action::Call41f4c0 {
                        a1: 10,
                        a2: R640_R5_470590_DIALOG_COLOR,
                        a3: 1
                    }
                );
                assert_eq!(
                    acts[2],
                    R600o470590Action::Call54ae20 {
                        slot: 0,
                        edx: 5,
                        ebx: -1
                    }
                );
                assert_eq!(acts[3], R600o470590Action::ClearDf8);
                assert_eq!(
                    acts[4],
                    R600o470590Action::Tail4bc880 {
                        a1: R640_R5_470590_EAX as i32,
                        a2: R640_R5_470590_EDX as i32
                    }
                );
                assert_eq!(st.dd0, 1);
                assert_eq!(st.df8, 0);
            }
        }
        assert_eq!(R640_R5_470590_TAIL_RET, 0x5A5A_5A5A);
    }

    #[test]
    fn r642_t5_54f100_dump_code_oracle_shutdown_loop() {
        // All 7 dumps: 5C4340 1->0, return = UnregisterClassA return 0x1234;
        // 1 PostMessage(0x466), 1 SleepEx(0,true), 1 54A790 pump call (its EDX
        // return made the loop exit), 1 UnregisterClassA(0x5BD084,0x400000).
        for d in 0..7 {
            let plan = r600o_54f100_plan(R600O_54F100_HWND[d], 0, 0, 1, 0x005B_D084, 0x0040_0000);
            assert_eq!(plan.len(), 5);
            assert_eq!(plan[0], R600o54f100Action::PostMessage { msg: 0x466 });
            assert_eq!(plan[1], R600o54f100Action::SleepEx { ms: 0 });
            assert_eq!(plan[2], R600o54f100Action::PumpCallback);
            assert_eq!(
                plan[3],
                R600o54f100Action::DecrementClassRefcount {
                    before: 1,
                    after: 0
                }
            );
            assert_eq!(
                plan[4],
                R600o54f100Action::UnregisterClass {
                    class_name: 0x005B_D084,
                    hinstance: 0x0040_0000
                }
            );
        }
        // pairfinal oracle SPI stack args: (0x11,0x123,0,2) then (0x56,0x456,0,2).
        let plan = r600o_54f100_plan(0x260594, 0x123, 0x456, 1, 0x005B_D084, 0x0040_0000);
        assert_eq!(
            plan[0],
            R600o54f100Action::SystemParametersInfo {
                action: 0x11,
                param: 0x123
            }
        );
        assert_eq!(
            plan[1],
            R600o54f100Action::SystemParametersInfo {
                action: 0x56,
                param: 0x456
            }
        );
        assert_eq!(plan.len(), 7);
        // 5C4340=2 -> 1: no UnregisterClass; EAX is the last 54A790 return (0).
        let p2 = r600o_54f100_plan(0x260594, 0, 0, 2, 0x005B_D084, 0x0040_0000);
        assert!(!p2
            .iter()
            .any(|a| matches!(a, R600o54f100Action::UnregisterClass { .. })));
        assert_eq!(
            p2[3],
            R600o54f100Action::DecrementClassRefcount {
                before: 2,
                after: 1
            }
        );
        // hWnd=0: no PostMessage/Sleep/pump, still decrement + UnregisterClass.
        let p0 = r600o_54f100_plan(0, 0, 0, 1, 0x005B_D084, 0x0040_0000);
        assert_eq!(p0.len(), 2);
        assert_eq!(
            p0[1],
            R600o54f100Action::UnregisterClass {
                class_name: 0x005B_D084,
                hinstance: 0x0040_0000
            }
        );
    }
}
