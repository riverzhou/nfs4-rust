//! Round 600 batch S: dump-numeric alignment of eight high-caller functions.
//!
//! Evidence = Hex-Rays decompilation + capstone disassembly of the dump code
//! bytes + seven sparse full-process dumps, every VA read through its
//! `*.full.bin.ranges.json` sidecar (never a flat `mmap[VA]`):
//! `pairfinal` (tick 559), `gstatecheck` (466), `gstatecheck2` (468),
//! `inputlive` (669), `inputlive2` (674), R594-A `dialog_snapshot` (tick 0)
//! and R595-C `pause_snapshot` (470).
//!
//! | function | status | key dump observation |
//! |---|---|---|
//! | `sub_4731F0` | verified | 23 cached records: dword@806=0, dword@810=0 or 0x10000..0x90000; word write@808+2*a2 round-trips through sibling reader 473180 |
//! | `sub_4AB5B0` | verified | 9E6D54/7419D4/7419F4 in 7/7: now 4066/3960/3962/4527/4527/2328/5712 >= next; next -> 4070/3965/3965/4530/4530/2330/5715, phase +8 mod 512 |
//! | `sub_4AB620` | verified | same phase values 319/319/311/319/311/471/503 -> v2 192/192/200/192/200/40/8 -> 255 => 0xC0/C8/C0/C8/0x28/0x08 FF FF FF |
//! | `sub_439830` | verified | 6 dumps x 8 racers x 4 wheels = 192 wheel_query contexts: 4E9A50 plane height reproduces dumped point.y (max |err| 1.19e-7) |
//! | `sub_4C1920` | verified | 7/7 dump strings: aPlayer1/2 "player1"/"player2" (len 7), career name 7C4B30 "River" (5), unk_72B700/7C4B84 empty (0) |
//! | `sub_54A740` | verified | 0x9E7064 16x16B registry in 7/7: slots [0x5804A0, 0x553C90, 0x54A068], +4 [1,4,0], +8 ticks; search/clear returns 0/16/32, 0 -> 48, absent -> 256 |
//! | `sub_488AF0` | partial | 7/7 code only: bit2 at +0xB, count=*(+132) > (dword@+0x5E>>16); no live list-control object in any dump |
//! | `sub_510C00` | verified | 828FE0/828FE4 in 7/7: (0x53A48A0,0x53A48A0) / (0x2A148A0,0x2A148A0) / 0 / (0x2A348A0,0x2A348A0) / (0x2A148A0,0x2A148A0) / 0 / 0; gstatecheck *tail=0x44E721F7 gets zeroed |
//!
//! None of these pure functions is wired into engine behaviour.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]

/// 64-bit FNV-1a, pinning the instruction bytes embedded below.
pub fn r600s_fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

// ===========================================================================
// Code bodies: identical in all seven dumps (SHA-256 in the collector log).
// ===========================================================================
pub const R600S_4731F0_EA: u32 = 0x004731F0;
pub const R600S_4731F0_SIZE: usize = 93;
pub const R600S_4731F0_SHA256: &str =
    "1e3768c0f8642de925ed3837448ce4dadc49d112103536ea9483bfd330fd57c2";
pub const R600S_4731F0_FNV1A64: u64 = 0x7DDC020B1AE5A4A8;
pub const R600S_4731F0_CODE: [u8; 93] = [
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x89, 0x45, 0xEC, 0x89, 0x55, 0xF0, 0x89, 0x5D, 0xF4, 0x8B,
    0x45, 0xEC, 0xE8, 0xE9, 0x02, 0x00, 0x00, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xF0, 0x00, 0x74, 0x06,
    0x83, 0x7D, 0xF0, 0x01, 0x75, 0x2E, 0x8B, 0x55, 0xF0, 0x01, 0xD2, 0x03, 0x55, 0xFC, 0x8B, 0x45,
    0xF4, 0x66, 0x89, 0x82, 0x28, 0x03, 0x00, 0x00, 0x8B, 0x45, 0xEC, 0xE8, 0x80, 0x25, 0x00, 0x00,
    0x89, 0x45, 0xF8, 0xE8, 0x18, 0xE8, 0x04, 0x00, 0x83, 0x7D, 0xF8, 0x00, 0x75, 0x06, 0x31, 0xC0,
    0x89, 0xEC, 0x5D, 0xC3, 0xB8, 0xFF, 0xFF, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0xC3,
];
pub const R600S_4AB5B0_EA: u32 = 0x004AB5B0;
pub const R600S_4AB5B0_SIZE: usize = 93;
pub const R600S_4AB5B0_SHA256: &str =
    "0e2ed251bad9c5a21309a24359d5ec725f5002d27141c4bf1b38a2d7fa6daa41";
pub const R600S_4AB5B0_FNV1A64: u64 = 0x0458FC40AD22D19C;
pub const R600S_4AB5B0_CODE: [u8; 93] = [
    0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0xA1, 0x54, 0x6D, 0x9E, 0x00, 0x89, 0x45, 0xFC,
    0x8B, 0x45, 0xFC, 0x3B, 0x05, 0xD4, 0x19, 0x74, 0x00, 0x7C, 0x3C, 0x8B, 0x15, 0xF4, 0x19, 0x74,
    0x00, 0x83, 0xC2, 0x08, 0xB9, 0x00, 0x02, 0x00, 0x00, 0x89, 0xD0, 0xC1, 0xFA, 0x1F, 0xF7, 0xF9,
    0x89, 0x15, 0xF4, 0x19, 0x74, 0x00, 0x8B, 0x55, 0xFC, 0x2B, 0x15, 0xD4, 0x19, 0x74, 0x00, 0xB9,
    0x05, 0x00, 0x00, 0x00, 0x89, 0xD0, 0xC1, 0xFA, 0x1F, 0xF7, 0xF9, 0x8B, 0x45, 0xFC, 0x01, 0xC8,
    0x29, 0xD0, 0xA3, 0xD4, 0x19, 0x74, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0xC3,
];
pub const R600S_4AB620_EA: u32 = 0x004AB620;
pub const R600S_4AB620_SIZE: usize = 87;
pub const R600S_4AB620_SHA256: &str =
    "6e04c560b96ab780f211c637e7b6fa21f7fc465df0a5d5e71ce67ad6b3f3275e";
pub const R600S_4AB620_FNV1A64: u64 = 0xAC8C205ED0E331AB;
pub const R600S_4AB620_CODE: [u8; 87] = [
    0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x8B, 0x1D, 0xF4, 0x19, 0x74, 0x00, 0x89,
    0x45, 0xF8, 0x81, 0xFB, 0x00, 0x01, 0x00, 0x00, 0x7C, 0x0C, 0xB8, 0xFF, 0x01, 0x00, 0x00, 0x29,
    0xD8, 0x89, 0x45, 0xFC, 0xEB, 0x03, 0x89, 0x5D, 0xFC, 0x8B, 0x55, 0xFC, 0x0F, 0xAF, 0x55, 0xF8,
    0xB9, 0xFF, 0x00, 0x00, 0x00, 0x89, 0xD0, 0xC1, 0xFA, 0x1F, 0xF7, 0xF9, 0x89, 0x45, 0xFC, 0x8B,
    0x45, 0xFC, 0xC1, 0xE0, 0x18, 0x05, 0xFF, 0xFF, 0xFF, 0x00, 0x89, 0x1D, 0xF4, 0x19, 0x74, 0x00,
    0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
];
pub const R600S_439830_EA: u32 = 0x00439830;
pub const R600S_439830_SIZE: usize = 77;
pub const R600S_439830_SHA256: &str =
    "c6d800a909f44cdc1d6a1b74ffbc8524386543f6f63e7b76820cbce665d657e9";
pub const R600S_439830_FNV1A64: u64 = 0xC524D8B9DF2297B9;
pub const R600S_439830_CODE: [u8; 77] = [
    0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x3C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x89, 0x5D, 0xFC,
    0x8B, 0x55, 0xF4, 0x8B, 0x45, 0xFC, 0xE8, 0x05, 0xFB, 0xFF, 0xFF, 0x8B, 0x55, 0xF4, 0x8B, 0x45,
    0xF8, 0xE8, 0x8A, 0x07, 0x00, 0x00, 0x8B, 0x45, 0xF4, 0x8D, 0x55, 0xC4, 0x8D, 0x75, 0xE8, 0xE8,
    0x8C, 0xFD, 0xFF, 0xFF, 0x8B, 0x5D, 0xF8, 0x8D, 0x55, 0xE8, 0x8D, 0x45, 0xC4, 0xE8, 0xDE, 0x01,
    0x0B, 0x00, 0x8B, 0x45, 0xF8, 0xD9, 0x58, 0x04, 0x89, 0xEC, 0x5D, 0x5E, 0xC3,
];
pub const R600S_4C1920_EA: u32 = 0x004C1920;
pub const R600S_4C1920_SIZE: usize = 76;
pub const R600S_4C1920_SHA256: &str =
    "a3a2b5e57ec6b937a7da436a3e890dae735af22bee6bf0e0afa9d3441ede0cf9";
pub const R600S_4C1920_FNV1A64: u64 = 0xB8B557CEA5F14368;
pub const R600S_4C1920_CODE: [u8; 76] = [
    0x51, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x75,
    0x04, 0x31, 0xC0, 0xEB, 0x31, 0x8B, 0x7D, 0xFC, 0x29, 0xC9, 0x49, 0x31, 0xC0, 0xF2, 0xAE, 0xF7,
    0xD1, 0x49, 0x83, 0xF9, 0x01, 0x72, 0x12, 0x8B, 0x7D, 0xFC, 0x29, 0xC9, 0x49, 0x31, 0xC0, 0xF2,
    0xAE, 0xF7, 0xD1, 0x49, 0x83, 0xF9, 0x0A, 0x76, 0x08, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5F, 0x59,
    0xC3, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5F, 0x59, 0xC3,
];
pub const R600S_54A740_EA: u32 = 0x0054A740;
pub const R600S_54A740_SIZE: usize = 73;
pub const R600S_54A740_SHA256: &str =
    "6bf7cf6f653f9e02dfe6906d0856c676af189f1d9914934aebefe855e886982f";
pub const R600S_54A740_FNV1A64: u64 = 0xD07EA7480F7E02DF;
pub const R600S_54A740_CODE: [u8; 73] = [
    0x53, 0x51, 0x52, 0x55, 0x89, 0xC1, 0x8B, 0x1D, 0x64, 0x70, 0x9E, 0x00, 0x31, 0xC0, 0x31, 0xD2,
    0x39, 0xD9, 0x74, 0x13, 0x83, 0xC0, 0x10, 0x42, 0x3D, 0x00, 0x01, 0x00, 0x00, 0x7D, 0x08, 0x3B,
    0x88, 0x64, 0x70, 0x9E, 0x00, 0x75, 0xED, 0x83, 0xFA, 0x10, 0x7D, 0x0B, 0xC1, 0xE2, 0x04, 0x3B,
    0x8A, 0x64, 0x70, 0x9E, 0x00, 0x74, 0x05, 0x5D, 0x5A, 0x59, 0x5B, 0xC3, 0x31, 0xED, 0x89, 0xAA,
    0x64, 0x70, 0x9E, 0x00, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
];
pub const R600S_488AF0_EA: u32 = 0x00488AF0;
pub const R600S_488AF0_SIZE: usize = 67;
pub const R600S_488AF0_SHA256: &str =
    "e8e605d96fefc5452a6ee2297b555ed8b5116d5ddb3c6062f25f1542187a1bde";
pub const R600S_488AF0_FNV1A64: u64 = 0x39D9189D8EF33F3D;
pub const R600S_488AF0_CODE: [u8; 67] = [
    0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xF6, 0x40, 0x0B,
    0x04, 0x75, 0x0A, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3, 0x8B, 0x45, 0xFC,
    0x8B, 0x50, 0x5E, 0xC1, 0xFA, 0x10, 0x8B, 0x45, 0xFC, 0xE8, 0x32, 0xF1, 0xFF, 0xFF, 0x39, 0xD0,
    0x7E, 0x0A, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3, 0x31, 0xC0, 0x89, 0xEC,
    0x5D, 0x5A, 0xC3,
];
pub const R600S_510C00_EA: u32 = 0x00510C00;
pub const R600S_510C00_SIZE: usize = 65;
pub const R600S_510C00_SHA256: &str =
    "96818729b32a92dfc3ef147b9bfe664bde4bb34d96897732c7d76b357625cd85";
pub const R600S_510C00_FNV1A64: u64 = 0xAF13D7114E390A32;
pub const R600S_510C00_CODE: [u8; 65] = [
    0x52, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x8B, 0x15, 0xE4, 0x8F, 0x82, 0x00, 0x89, 0xF0,
    0x8B, 0x35, 0xE0, 0x8F, 0x82, 0x00, 0x89, 0x75, 0xF0, 0x89, 0x55, 0xF4, 0x85, 0xD2, 0x74, 0x06,
    0xC7, 0x02, 0x00, 0x00, 0x00, 0x00, 0x8D, 0x7D, 0xF8, 0x8D, 0x75, 0xF0, 0xA5, 0xA5, 0x8D, 0x75,
    0xF8, 0x89, 0xC7, 0xA5, 0xA5, 0x89, 0x15, 0xE4, 0x8F, 0x82, 0x00, 0x89, 0xEC, 0x5D, 0x5F, 0x5A,
    0xC3,
];

pub const R600S_DUMP_NAMES: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R600sFade {
    pub now: i32,
    pub next: i32,
    pub phase: i32,
}

/// `dword_9E6D54`, `dword_7419D4`, `dword_7419F4` per dump (pairfinal ... pause).
pub const R600S_FADE: [R600sFade; 7] = [
    R600sFade {
        now: 4066,
        next: 1875,
        phase: 319,
    }, // pairfinal
    R600sFade {
        now: 3960,
        next: 1855,
        phase: 319,
    }, // gstatecheck
    R600sFade {
        now: 3962,
        next: 1855,
        phase: 311,
    }, // gstatecheck2
    R600sFade {
        now: 4527,
        next: 1855,
        phase: 319,
    }, // inputlive
    R600sFade {
        now: 4527,
        next: 1855,
        phase: 311,
    }, // inputlive2
    R600sFade {
        now: 2328,
        next: 2170,
        phase: 471,
    }, // dialog
    R600sFade {
        now: 5712,
        next: 3405,
        phase: 503,
    }, // pause
];

/// Expected `(return, new_next, new_phase)` from `r600s_4ab5b0` for `R600S_FADE`.
pub const R600S_4AB5B0_EXPECTED: [(i32, i32, i32); 7] = [
    (4070, 4070, 327),
    (3965, 3965, 327),
    (3965, 3965, 319),
    (4530, 4530, 327),
    (4530, 4530, 319),
    (2330, 2330, 479),
    (5715, 5715, 511),
];

/// `dword_68A094[0..50]` in pairfinal: 23 non-null cached car records, slots 23..49 zero.
pub const R600S_68A094_PAIRFINAL: [u32; 50] = [
    0x052EF880, 0x052F02B8, 0x052EF000, 0x052EE790, 0x052F0D28, 0x052F1778, 0x052F3458, 0x052F2A60,
    0x052F3E90, 0x052F21D8, 0x052F5120, 0x052F5B20, 0x052F64F8, 0x052F6F30, 0x052FADF8, 0x052F7980,
    0x052F83C0, 0x052F8C28, 0x052F9490, 0x052F9D08, 0x052FA580, 0x052FB840, 0x052F48B0, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000,
];
pub const R600S_68A094_CACHE_SLOTS: usize = 50;
/// `(dword@record+806, dword@record+810)` for the 23 cached records (identical in 7/7 dumps).
pub const R600S_RECORD_DWORDS: [(u32, u32); 23] = [
    (0x00000000, 0x00080000), // BMW5
    (0x00000000, 0x00070000), // BZ3R
    (0x00000000, 0x00010000), // BCAM
    (0x00000000, 0x00010000), // B911
    (0x00000000, 0x00090000), // CCAM
    (0x00000000, 0x00080000), // CCOR
    (0x00000000, 0x00060000), // FM50
    (0x00000000, 0x00050000), // FF50
    (0x00000000, 0x00080000), // JXKR
    (0x00000000, 0x00050000), // ELNI
    (0x00000000, 0x00040000), // LDIA
    (0x00000000, 0x00070000), // MCF1
    (0x00000000, 0x00070000), // MCLK
    (0x00000000, 0x00070000), // MSLK
    (0x00000000, 0x00080000), // PFIR
    (0x00000000, 0x00080000), // P911
    (0x00000000, 0x00010000), // PBMW
    (0x00000000, 0x00010000), // PCAM
    (0x00000000, 0x00000000), // PCOR
    (0x00000000, 0x00000000), // PDIA
    (0x00000000, 0x00000000), // PELN
    (0x00000000, 0x00010000), // PP91
    (0x00000000, 0x00020000), // KNOC
];
pub const R600S_CAR_DIRS: [&str; 23] = [
    "BMW5", "BZ3R", "BCAM", "B911", "CCAM", "CCOR", "FM50", "FF50", "JXKR", "ELNI", "LDIA", "MCF1",
    "MCLK", "MSLK", "PFIR", "P911", "PBMW", "PCAM", "PCOR", "PDIA", "PELN", "PP91", "KNOC",
];
/// `sub_4C1A50` one-time guard and its two palette/table globals, identical in 7/7 dumps.
pub const R600S_C1A50_7C4BE4: u32 = 0;
pub const R600S_C1A50_7C4B40: u32 = 10;
pub const R600S_C1A50_7C4B94: u32 = 0;
pub const R600S_C1A50_BYTES_51_53: [u8; 3] = [207, 210, 128];
pub const R600S_C1A50_BYTES_A5_A7: [u8; 3] = [131, 0, 127];

/// Strings read from 7/7 dumps: aPlayer1/aPlayer2, career buffer 7C4B30, unk_72B700, 7C4B84.
pub const R600S_PLAYER1: &str = "player1";
pub const R600S_PLAYER2: &str = "player2";
pub const R600S_CAREER_NAME_7C4B30: &str = "River";
pub const R600S_EMPTY_72B700: &str = "";
pub const R600S_EMPTY_7C4B84: &str = "";
pub const R600S_72B800: u32 = 1;
pub const R600S_72B5B8: u32 = 0;
pub const R600S_7C4BEC: u32 = 0;

/// 0x9E7064: 16 slots of 16 bytes; slot pointers identical in 7/7 dumps.
pub const R600S_CALLBACK_SLOTS: usize = 16;
pub const R600S_CALLBACK_PTRS: [u32; 3] = [0x005804A0, 0x00553C90, 0x0054A068];
pub const R600S_CALLBACK_D4: [u32; 3] = [1, 4, 0];
/// Slot tick words at +8 (slots 0..2), per dump; slots 3..15 are all zero in 7/7.
pub const R600S_CALLBACK_TICKS: [[u32; 3]; 7] = [
    [0xFE1, 0xFE4, 0xFE0],    // pairfinal
    [0xF77, 0xF7A, 0xF76],    // gstatecheck
    [0xF7B, 0xF7E, 0xF7A],    // gstatecheck2
    [0x11AE, 0x11AF, 0x11AD], // inputlive
    [0x11B0, 0x11B0, 0x11AF], // inputlive2
    [0x91C, 0x91E, 0x91B],    // dialog
    [0x164E, 0x1651, 0x164D], // pause
];

/// `dword_828FE0` / `dword_828FE4` and the dword at `*fe4` (None when fe4==0).
pub const R600S_QUEUE_FE0: [u32; 7] = [
    0x053A48A0, 0x02A148A0, 0x00000000, 0x02A348A0, 0x02A148A0, 0x00000000, 0x00000000,
];
pub const R600S_QUEUE_FE4: [u32; 7] = [
    0x053A48A0, 0x02A148A0, 0x00000000, 0x02A348A0, 0x02A148A0, 0x00000000, 0x00000000,
];
pub const R600S_QUEUE_FE4_DWORD: [Option<u32>; 7] = [
    Some(0x00000000),
    Some(0x44E721F7),
    None,
    Some(0x00000000),
    Some(0x00000000),
    None,
    None,
];

#[derive(Clone, Copy, Debug)]
pub struct R600sWheel {
    /// Post-call `wheel_query_i_point` (state+8..16).
    pub point: [f32; 3],
    /// Racer float[617+i] = point.y - y_pre (the y overwritten by 439830).
    pub delta: f32,
    /// Vertex 0 float[3] pointed to by state+0x14.
    pub v0: [f32; 3],
    /// state+0x24..0x30 (hit normal).
    pub normal: [f32; 3],
    /// state+0x30..0x3c (hit forward).
    pub forward: [f32; 3],
}

/// Six dumps that have a live racer table (`0x661AC8`), 8 racers x 4 wheels each.
/// The R594-A dialog snapshot has `0x661AC8[0..8] == 0` (no racers).
pub const R600S_WHEEL_DUMPS: [(&str, [[R600sWheel; 4]; 8]); 6] = [
    (
        "pairfinal",
        [
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0xC29F35AC),
                        f32::from_bits(0x40F12F4F),
                        f32::from_bits(0x428209E6),
                    ],
                    delta: f32::from_bits(0xB7880000),
                    v0: [
                        f32::from_bits(0xC2A1172E),
                        f32::from_bits(0x40EC572E),
                        f32::from_bits(0x4276C1FF),
                    ],
                    normal: [
                        f32::from_bits(0x3DD14000),
                        f32::from_bits(0x3F7DF200),
                        f32::from_bits(0xBD977000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4DB800),
                        f32::from_bits(0xBE013000),
                        f32::from_bits(0xBF14E200),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC2A0F7E6),
                        f32::from_bits(0x40F12F50),
                        f32::from_bits(0x427F3798),
                    ],
                    delta: f32::from_bits(0xB7880000),
                    v0: [
                        f32::from_bits(0xC2A1172E),
                        f32::from_bits(0x40EC572E),
                        f32::from_bits(0x4276C1FF),
                    ],
                    normal: [
                        f32::from_bits(0x3DD14000),
                        f32::from_bits(0x3F7DF200),
                        f32::from_bits(0xBD977000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4DB800),
                        f32::from_bits(0xBE013000),
                        f32::from_bits(0xBF14E200),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC2A4617C),
                        f32::from_bits(0x40F9C179),
                        f32::from_bits(0x42821407),
                    ],
                    delta: f32::from_bits(0xB8340000),
                    v0: [
                        f32::from_bits(0xC2A1172E),
                        f32::from_bits(0x40EC572E),
                        f32::from_bits(0x4276C1FF),
                    ],
                    normal: [
                        f32::from_bits(0x3DD14000),
                        f32::from_bits(0x3F7DF200),
                        f32::from_bits(0xBD977000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4DB800),
                        f32::from_bits(0xBE013000),
                        f32::from_bits(0xBF14E200),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC2A29F42),
                        f32::from_bits(0x40F9C178),
                        f32::from_bits(0x42848221),
                    ],
                    delta: f32::from_bits(0xB8340000),
                    v0: [
                        f32::from_bits(0xC2A1172E),
                        f32::from_bits(0x40EC572E),
                        f32::from_bits(0x4276C1FF),
                    ],
                    normal: [
                        f32::from_bits(0x3DD14000),
                        f32::from_bits(0x3F7DF200),
                        f32::from_bits(0xBD977000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4DB800),
                        f32::from_bits(0xBE013000),
                        f32::from_bits(0xBF14E200),
                    ],
                },
            ],
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0xC28BB071),
                        f32::from_bits(0x40B4BE40),
                        f32::from_bits(0x424FDECC),
                    ],
                    delta: f32::from_bits(0xBBC45400),
                    v0: [
                        f32::from_bits(0xC288E726),
                        f32::from_bits(0x40A604DE),
                        f32::from_bits(0x423CB08D),
                    ],
                    normal: [
                        f32::from_bits(0x3DBF3000),
                        f32::from_bits(0x3F7E4600),
                        f32::from_bits(0xBD8BA000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4D5400),
                        f32::from_bits(0xBDECC000),
                        f32::from_bits(0xBF15FC00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC28CFEC4),
                        f32::from_bits(0x40B3EFB8),
                        f32::from_bits(0x424ACDFE),
                    ],
                    delta: f32::from_bits(0xBCFF9000),
                    v0: [
                        f32::from_bits(0xC288E726),
                        f32::from_bits(0x40A604DE),
                        f32::from_bits(0x423CB08D),
                    ],
                    normal: [
                        f32::from_bits(0x3DBF3000),
                        f32::from_bits(0x3F7E4600),
                        f32::from_bits(0xBD8BA000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4D5400),
                        f32::from_bits(0xBDECC000),
                        f32::from_bits(0xBF15FC00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC290ED29),
                        f32::from_bits(0x40BC14C7),
                        f32::from_bits(0x424EDBD0),
                    ],
                    delta: f32::from_bits(0xBD0C1880),
                    v0: [
                        f32::from_bits(0xC2904E71),
                        f32::from_bits(0x40B717E9),
                        f32::from_bits(0x4247816A),
                    ],
                    normal: [
                        f32::from_bits(0x3DBF5000),
                        f32::from_bits(0x3F7E4400),
                        f32::from_bits(0xBD8BC000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4D5400),
                        f32::from_bits(0xBDECE000),
                        f32::from_bits(0xBF15FA00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC28F9ED6),
                        f32::from_bits(0x40BCE391),
                        f32::from_bits(0x4253EC9E),
                    ],
                    delta: f32::from_bits(0xBC12E600),
                    v0: [
                        f32::from_bits(0xC2904E71),
                        f32::from_bits(0x40B717E9),
                        f32::from_bits(0x4247816A),
                    ],
                    normal: [
                        f32::from_bits(0x3DBF5000),
                        f32::from_bits(0x3F7E4400),
                        f32::from_bits(0xBD8BC000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4D5400),
                        f32::from_bits(0xBDECE000),
                        f32::from_bits(0xBF15FA00),
                    ],
                },
            ],
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0xC260B334),
                        f32::from_bits(0x4082A5C5),
                        f32::from_bits(0x423F86F7),
                    ],
                    delta: f32::from_bits(0xBBAB0000),
                    v0: [
                        f32::from_bits(0xC25A7EEF),
                        f32::from_bits(0x40659776),
                        f32::from_bits(0x422B2632),
                    ],
                    normal: [
                        f32::from_bits(0x3DBF4000),
                        f32::from_bits(0x3F7E4600),
                        f32::from_bits(0xBD8B9000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4D5400),
                        f32::from_bits(0xBDECC000),
                        f32::from_bits(0xBF15FC00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC2645C47),
                        f32::from_bits(0x4082C931),
                        f32::from_bits(0x423AC441),
                    ],
                    delta: f32::from_bits(0xBA6F2000),
                    v0: [
                        f32::from_bits(0xC25A7EEF),
                        f32::from_bits(0x40659776),
                        f32::from_bits(0x422B2632),
                    ],
                    normal: [
                        f32::from_bits(0x3DBF4000),
                        f32::from_bits(0x3F7E4600),
                        f32::from_bits(0xBD8B9000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4D5400),
                        f32::from_bits(0xBDECC000),
                        f32::from_bits(0xBF15FC00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC26B2A2B),
                        f32::from_bits(0x408AC796),
                        f32::from_bits(0x423FFF9D),
                    ],
                    delta: f32::from_bits(0xBA5E0000),
                    v0: [
                        f32::from_bits(0xC2694D85),
                        f32::from_bits(0x4083DEC8),
                        f32::from_bits(0x4235F712),
                    ],
                    normal: [
                        f32::from_bits(0x3DBF3000),
                        f32::from_bits(0x3F7E4600),
                        f32::from_bits(0xBD8BA000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4D5400),
                        f32::from_bits(0xBDECC000),
                        f32::from_bits(0xBF15FC00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC2678118),
                        f32::from_bits(0x408AA4B0),
                        f32::from_bits(0x4244C252),
                    ],
                    delta: f32::from_bits(0xBBA6C400),
                    v0: [
                        f32::from_bits(0xC2694D85),
                        f32::from_bits(0x4083DEC8),
                        f32::from_bits(0x4235F712),
                    ],
                    normal: [
                        f32::from_bits(0x3DBF3000),
                        f32::from_bits(0x3F7E4600),
                        f32::from_bits(0xBD8BA000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4D5400),
                        f32::from_bits(0xBDECC000),
                        f32::from_bits(0xBF15FC00),
                    ],
                },
            ],
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0xC23F588B),
                        f32::from_bits(0x4028C772),
                        f32::from_bits(0x420FAE7B),
                    ],
                    delta: f32::from_bits(0xBAFF8000),
                    v0: [
                        f32::from_bits(0xC238E4F6),
                        f32::from_bits(0x40107892),
                        f32::from_bits(0x41F7AC25),
                    ],
                    normal: [
                        f32::from_bits(0x3D930000),
                        f32::from_bits(0x3F7EF800),
                        f32::from_bits(0xBD58C000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4DF200),
                        f32::from_bits(0xBDB6A000),
                        f32::from_bits(0xBF165200),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC242251A),
                        f32::from_bits(0x4027817B),
                        f32::from_bits(0x420A6001),
                    ],
                    delta: f32::from_bits(0xBCB1B680),
                    v0: [
                        f32::from_bits(0xC238E4F6),
                        f32::from_bits(0x40107892),
                        f32::from_bits(0x41F7AC25),
                    ],
                    normal: [
                        f32::from_bits(0x3D930000),
                        f32::from_bits(0x3F7EF800),
                        f32::from_bits(0xBD58C000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4DF200),
                        f32::from_bits(0xBDB6A000),
                        f32::from_bits(0xBF165200),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC2499FDC),
                        f32::from_bits(0x4033C9CD),
                        f32::from_bits(0x420E51F6),
                    ],
                    delta: f32::from_bits(0xBCD78180),
                    v0: [
                        f32::from_bits(0xC247A894),
                        f32::from_bits(0x402AA9CB),
                        f32::from_bits(0x42069CD9),
                    ],
                    normal: [
                        f32::from_bits(0x3D994000),
                        f32::from_bits(0x3F7EE400),
                        f32::from_bits(0xBD5F2000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4E3C00),
                        f32::from_bits(0xBDBD9000),
                        f32::from_bits(0xBF15CA00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC246D34D),
                        f32::from_bits(0x40350E89),
                        f32::from_bits(0x4213A071),
                    ],
                    delta: f32::from_bits(0xBBD98200),
                    v0: [
                        f32::from_bits(0xC247A894),
                        f32::from_bits(0x402AA9CB),
                        f32::from_bits(0x42069CD9),
                    ],
                    normal: [
                        f32::from_bits(0x3D994000),
                        f32::from_bits(0x3F7EE400),
                        f32::from_bits(0xBD5F2000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4E3C00),
                        f32::from_bits(0xBDBD9000),
                        f32::from_bits(0xBF15CA00),
                    ],
                },
            ],
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0xC206F858),
                        f32::from_bits(0x3FC6B489),
                        f32::from_bits(0x41FAA4B5),
                    ],
                    delta: f32::from_bits(0x3BE9D000),
                    v0: [
                        f32::from_bits(0xC201C0C4),
                        f32::from_bits(0x3FAB3943),
                        f32::from_bits(0x41D30ACB),
                    ],
                    normal: [
                        f32::from_bits(0x3D2CC000),
                        f32::from_bits(0x3F7FA000),
                        f32::from_bits(0xBD03E000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4B3000),
                        f32::from_bits(0xBD596000),
                        f32::from_bits(0xBF1B1E00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC20A881C),
                        f32::from_bits(0x3FC6ED5C),
                        f32::from_bits(0x41F1BE88),
                    ],
                    delta: f32::from_bits(0x3C1BBD00),
                    v0: [
                        f32::from_bits(0xC201C0C4),
                        f32::from_bits(0x3FAB3943),
                        f32::from_bits(0x41D30ACB),
                    ],
                    normal: [
                        f32::from_bits(0x3D2CC000),
                        f32::from_bits(0x3F7FA000),
                        f32::from_bits(0xBD03E000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4B3000),
                        f32::from_bits(0xBD596000),
                        f32::from_bits(0xBF1B1E00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC2114B83),
                        f32::from_bits(0x3FD9BF27),
                        f32::from_bits(0x41FC9219),
                    ],
                    delta: f32::from_bits(0xBAF36C00),
                    v0: [
                        f32::from_bits(0xC21067CE),
                        f32::from_bits(0x3FCA9642),
                        f32::from_bits(0x41E96A10),
                    ],
                    normal: [
                        f32::from_bits(0x3D6E8000),
                        f32::from_bits(0x3F7F4E00),
                        f32::from_bits(0xBD33E000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4CC600),
                        f32::from_bits(0xBD956000),
                        f32::from_bits(0xBF187A00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC20DBBBF),
                        f32::from_bits(0x3FD95D5F),
                        f32::from_bits(0x4202BC23),
                    ],
                    delta: f32::from_bits(0xBBB37A00),
                    v0: [
                        f32::from_bits(0xC21067CE),
                        f32::from_bits(0x3FCA9642),
                        f32::from_bits(0x41E96A10),
                    ],
                    normal: [
                        f32::from_bits(0x3D6E8000),
                        f32::from_bits(0x3F7F4E00),
                        f32::from_bits(0xBD33E000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4CC600),
                        f32::from_bits(0xBD956000),
                        f32::from_bits(0xBF187A00),
                    ],
                },
            ],
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0xC1D0721F),
                        f32::from_bits(0x3F580DB2),
                        f32::from_bits(0x419B47E7),
                    ],
                    delta: f32::from_bits(0xBA884400),
                    v0: [
                        f32::from_bits(0xC1C22EA6),
                        f32::from_bits(0x3F1A446F),
                        f32::from_bits(0x416571CF),
                    ],
                    normal: [
                        f32::from_bits(0x3D2D0000),
                        f32::from_bits(0x3F7FA000),
                        f32::from_bits(0xBD05E000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4B3000),
                        f32::from_bits(0xBD5AC000),
                        f32::from_bits(0xBF1B1C00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC1D5EDEA),
                        f32::from_bits(0x3F55BCF4),
                        f32::from_bits(0x4191FA4C),
                    ],
                    delta: f32::from_bits(0xBC253E00),
                    v0: [
                        f32::from_bits(0xC1C22EA6),
                        f32::from_bits(0x3F1A446F),
                        f32::from_bits(0x416571CF),
                    ],
                    normal: [
                        f32::from_bits(0x3D2D0000),
                        f32::from_bits(0x3F7FA000),
                        f32::from_bits(0xBD05E000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4B3000),
                        f32::from_bits(0xBD5AC000),
                        f32::from_bits(0xBF1B1C00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC1E58E01),
                        f32::from_bits(0x3F744669),
                        f32::from_bits(0x419B3012),
                    ],
                    delta: f32::from_bits(0xBC391400),
                    v0: [
                        f32::from_bits(0xC1DF4CDF),
                        f32::from_bits(0x3F58FE7A),
                        f32::from_bits(0x4188F365),
                    ],
                    normal: [
                        f32::from_bits(0x3D2CC000),
                        f32::from_bits(0x3F7FA000),
                        f32::from_bits(0xBD03E000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4B3000),
                        f32::from_bits(0xBD596000),
                        f32::from_bits(0xBF1B1E00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC1E01236),
                        f32::from_bits(0x3F7674D9),
                        f32::from_bits(0x41A47DAE),
                    ],
                    delta: f32::from_bits(0xBB35C800),
                    v0: [
                        f32::from_bits(0xC1DF4CDF),
                        f32::from_bits(0x3F58FE7A),
                        f32::from_bits(0x4188F365),
                    ],
                    normal: [
                        f32::from_bits(0x3D2CC000),
                        f32::from_bits(0x3F7FA000),
                        f32::from_bits(0xBD03E000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4B3000),
                        f32::from_bits(0xBD596000),
                        f32::from_bits(0xBF1B1E00),
                    ],
                },
            ],
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0xC13FF646),
                        f32::from_bits(0x3E9AEB5C),
                        f32::from_bits(0x416A5F7B),
                    ],
                    delta: f32::from_bits(0xBAB86600),
                    v0: [
                        f32::from_bits(0xC128F3D1),
                        f32::from_bits(0x3E2AF160),
                        f32::from_bits(0x41173849),
                    ],
                    normal: [
                        f32::from_bits(0x3CC98000),
                        f32::from_bits(0x3F7FDC00),
                        f32::from_bits(0xBC9E0000),
                    ],
                    forward: [
                        f32::from_bits(0x3F495200),
                        f32::from_bits(0xBD000000),
                        f32::from_bits(0xBF1DEA00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC14F3495),
                        f32::from_bits(0x3E9B7A5D),
                        f32::from_bits(0x4157D6AE),
                    ],
                    delta: f32::from_bits(0xB9A9B400),
                    v0: [
                        f32::from_bits(0xC128F3D1),
                        f32::from_bits(0x3E2AF160),
                        f32::from_bits(0x41173849),
                    ],
                    normal: [
                        f32::from_bits(0x3CC98000),
                        f32::from_bits(0x3F7FDC00),
                        f32::from_bits(0xBC9E0000),
                    ],
                    forward: [
                        f32::from_bits(0x3F495200),
                        f32::from_bits(0xBD000000),
                        f32::from_bits(0xBF1DEA00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC1696DF8),
                        f32::from_bits(0x3EBD8318),
                        f32::from_bits(0x416D680A),
                    ],
                    delta: f32::from_bits(0xB9544000),
                    v0: [
                        f32::from_bits(0xC163063C),
                        f32::from_bits(0x3E9F624B),
                        f32::from_bits(0x4144C549),
                    ],
                    normal: [
                        f32::from_bits(0x3CC98000),
                        f32::from_bits(0x3F7FDC00),
                        f32::from_bits(0xBC9E0000),
                    ],
                    forward: [
                        f32::from_bits(0x3F495200),
                        f32::from_bits(0xBD000000),
                        f32::from_bits(0xBF1DEA00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC15A2FA9),
                        f32::from_bits(0x3EBCF417),
                        f32::from_bits(0x417FF0D6),
                    ],
                    delta: f32::from_bits(0xBAA88100),
                    v0: [
                        f32::from_bits(0xC163063C),
                        f32::from_bits(0x3E9F624B),
                        f32::from_bits(0x4144C549),
                    ],
                    normal: [
                        f32::from_bits(0x3CC98000),
                        f32::from_bits(0x3F7FDC00),
                        f32::from_bits(0xBC9E0000),
                    ],
                    forward: [
                        f32::from_bits(0x3F495200),
                        f32::from_bits(0xBD000000),
                        f32::from_bits(0xBF1DEA00),
                    ],
                },
            ],
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0xC07E0528),
                        f32::from_bits(0xBD2F1F06),
                        f32::from_bits(0x40007404),
                    ],
                    delta: f32::from_bits(0x3BAE78D0),
                    v0: [
                        f32::from_bits(0xC0B20F8A),
                        f32::from_bits(0xBD374AB5),
                        f32::from_bits(0xBEB17D1E),
                    ],
                    normal: [
                        f32::from_bits(0x3C118000),
                        f32::from_bits(0x3F7FF800),
                        f32::from_bits(0xBBE10000),
                    ],
                    forward: [
                        f32::from_bits(0x3F490600),
                        f32::from_bits(0xBC380000),
                        f32::from_bits(0xBF1E7600),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC098160D),
                        f32::from_bits(0xBD36A226),
                        f32::from_bits(0x3F3A0234),
                    ],
                    delta: f32::from_bits(0x3B5A67A0),
                    v0: [
                        f32::from_bits(0xC0B20F8A),
                        f32::from_bits(0xBD374AB5),
                        f32::from_bits(0xBEB17D1E),
                    ],
                    normal: [
                        f32::from_bits(0x3C118000),
                        f32::from_bits(0x3F7FF800),
                        f32::from_bits(0xBBE10000),
                    ],
                    forward: [
                        f32::from_bits(0x3F490600),
                        f32::from_bits(0xBC380000),
                        f32::from_bits(0xBF1E7600),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC0D30B7D),
                        f32::from_bits(0xBCA7B510),
                        f32::from_bits(0x3FED548A),
                    ],
                    delta: f32::from_bits(0x3B50DB80),
                    v0: [
                        f32::from_bits(0xC0B20F8A),
                        f32::from_bits(0xBD374AB5),
                        f32::from_bits(0xBEB17D1E),
                    ],
                    normal: [
                        f32::from_bits(0x3C118000),
                        f32::from_bits(0x3F7FF800),
                        f32::from_bits(0xBBE10000),
                    ],
                    forward: [
                        f32::from_bits(0x3F490600),
                        f32::from_bits(0xBC380000),
                        f32::from_bits(0xBF1E7600),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC0B9F804),
                        f32::from_bits(0xBC98AED1),
                        f32::from_bits(0x40489DBC),
                    ],
                    delta: f32::from_bits(0x3BA9B2BC),
                    v0: [
                        f32::from_bits(0xC0B20F8A),
                        f32::from_bits(0xBD374AB5),
                        f32::from_bits(0xBEB17D1E),
                    ],
                    normal: [
                        f32::from_bits(0x3C118000),
                        f32::from_bits(0x3F7FF800),
                        f32::from_bits(0xBBE10000),
                    ],
                    forward: [
                        f32::from_bits(0x3F490600),
                        f32::from_bits(0xBC380000),
                        f32::from_bits(0xBF1E7600),
                    ],
                },
            ],
        ],
    ),
    (
        "gstatecheck",
        [
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0xC29F6691),
                        f32::from_bits(0x40F1A9FF),
                        f32::from_bits(0x42822D4C),
                    ],
                    delta: f32::from_bits(0x3A84A000),
                    v0: [
                        f32::from_bits(0xC2A1172E),
                        f32::from_bits(0x40EC572E),
                        f32::from_bits(0x4276C1FF),
                    ],
                    normal: [
                        f32::from_bits(0x3DD14000),
                        f32::from_bits(0x3F7DF200),
                        f32::from_bits(0xBD977000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4DB800),
                        f32::from_bits(0xBE013000),
                        f32::from_bits(0xBF14E200),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC2A128CB),
                        f32::from_bits(0x40F1A9FF),
                        f32::from_bits(0x427F7E64),
                    ],
                    delta: f32::from_bits(0x3A849000),
                    v0: [
                        f32::from_bits(0xC2A1172E),
                        f32::from_bits(0x40EC572E),
                        f32::from_bits(0x4276C1FF),
                    ],
                    normal: [
                        f32::from_bits(0x3DD14000),
                        f32::from_bits(0x3F7DF200),
                        f32::from_bits(0xBD977000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4DB800),
                        f32::from_bits(0xBE013000),
                        f32::from_bits(0xBF14E200),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC2A49261),
                        f32::from_bits(0x40FA3C28),
                        f32::from_bits(0x4282376D),
                    ],
                    delta: f32::from_bits(0x3A811000),
                    v0: [
                        f32::from_bits(0xC2A1172E),
                        f32::from_bits(0x40EC572E),
                        f32::from_bits(0x4276C1FF),
                    ],
                    normal: [
                        f32::from_bits(0x3DD14000),
                        f32::from_bits(0x3F7DF200),
                        f32::from_bits(0xBD977000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4DB800),
                        f32::from_bits(0xBE013000),
                        f32::from_bits(0xBF14E200),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC2A2D027),
                        f32::from_bits(0x40FA3C27),
                        f32::from_bits(0x4284A587),
                    ],
                    delta: f32::from_bits(0x3A811000),
                    v0: [
                        f32::from_bits(0xC2A1172E),
                        f32::from_bits(0x40EC572E),
                        f32::from_bits(0x4276C1FF),
                    ],
                    normal: [
                        f32::from_bits(0x3DD14000),
                        f32::from_bits(0x3F7DF200),
                        f32::from_bits(0xBD977000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4DB800),
                        f32::from_bits(0xBE013000),
                        f32::from_bits(0xBF14E200),
                    ],
                },
            ],
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0xC28F060F),
                        f32::from_bits(0x40BBBA55),
                        f32::from_bits(0x42537405),
                    ],
                    delta: f32::from_bits(0x3AA6B000),
                    v0: [
                        f32::from_bits(0xC2904E71),
                        f32::from_bits(0x40B717E9),
                        f32::from_bits(0x4247816A),
                    ],
                    normal: [
                        f32::from_bits(0x3DBF5000),
                        f32::from_bits(0x3F7E4400),
                        f32::from_bits(0xBD8BC000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4D5400),
                        f32::from_bits(0xBDECE000),
                        f32::from_bits(0xBF15FA00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC2909DB5),
                        f32::from_bits(0x40BBBA49),
                        f32::from_bits(0x424F17D3),
                    ],
                    delta: f32::from_bits(0x3AA6B000),
                    v0: [
                        f32::from_bits(0xC2904E71),
                        f32::from_bits(0x40B717E9),
                        f32::from_bits(0x4247816A),
                    ],
                    normal: [
                        f32::from_bits(0x3DBF5000),
                        f32::from_bits(0x3F7E4400),
                        f32::from_bits(0xBD8BC000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4D5400),
                        f32::from_bits(0xBDECE000),
                        f32::from_bits(0xBF15FA00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC294421A),
                        f32::from_bits(0x40C4215D),
                        f32::from_bits(0x425469E9),
                    ],
                    delta: f32::from_bits(0x3AA33000),
                    v0: [
                        f32::from_bits(0xC2904E71),
                        f32::from_bits(0x40B717E9),
                        f32::from_bits(0x4247816A),
                    ],
                    normal: [
                        f32::from_bits(0x3DBF5000),
                        f32::from_bits(0x3F7E4400),
                        f32::from_bits(0xBD8BC000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4D5400),
                        f32::from_bits(0xBDECE000),
                        f32::from_bits(0xBF15FA00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC292AA74),
                        f32::from_bits(0x40C42169),
                        f32::from_bits(0x4258C61B),
                    ],
                    delta: f32::from_bits(0x3AA33000),
                    v0: [
                        f32::from_bits(0xC2904E71),
                        f32::from_bits(0x40B717E9),
                        f32::from_bits(0x4247816A),
                    ],
                    normal: [
                        f32::from_bits(0x3DBF5000),
                        f32::from_bits(0x3F7E4400),
                        f32::from_bits(0xBD8BC000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4D5400),
                        f32::from_bits(0xBDECE000),
                        f32::from_bits(0xBF15FA00),
                    ],
                },
            ],
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0xC265CD13),
                        f32::from_bits(0x4088920E),
                        f32::from_bits(0x4243520F),
                    ],
                    delta: f32::from_bits(0x39AC8000),
                    v0: [
                        f32::from_bits(0xC2694D85),
                        f32::from_bits(0x4083DEC8),
                        f32::from_bits(0x4235F712),
                    ],
                    normal: [
                        f32::from_bits(0x3DBF3000),
                        f32::from_bits(0x3F7E4600),
                        f32::from_bits(0xBD8BA000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4D5400),
                        f32::from_bits(0xBDECC000),
                        f32::from_bits(0xBF15FC00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC26929B8),
                        f32::from_bits(0x40889231),
                        f32::from_bits(0x423EB7D6),
                    ],
                    delta: f32::from_bits(0x39AC8000),
                    v0: [
                        f32::from_bits(0xC2694D85),
                        f32::from_bits(0x4083DEC8),
                        f32::from_bits(0x4235F712),
                    ],
                    normal: [
                        f32::from_bits(0x3DBF3000),
                        f32::from_bits(0x3F7E4600),
                        f32::from_bits(0xBD8BA000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4D5400),
                        f32::from_bits(0xBDECC000),
                        f32::from_bits(0xBF15FC00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC2704E70),
                        f32::from_bits(0x4090CE98),
                        f32::from_bits(0x4243EFA5),
                    ],
                    delta: f32::from_bits(0x39A1C000),
                    v0: [
                        f32::from_bits(0xC2694D85),
                        f32::from_bits(0x4083DEC8),
                        f32::from_bits(0x4235F712),
                    ],
                    normal: [
                        f32::from_bits(0x3DBF3000),
                        f32::from_bits(0x3F7E4600),
                        f32::from_bits(0xBD8BA000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4D5400),
                        f32::from_bits(0xBDECC000),
                        f32::from_bits(0xBF15FC00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC26CF1CB),
                        f32::from_bits(0x4090CE75),
                        f32::from_bits(0x424889DE),
                    ],
                    delta: f32::from_bits(0x39A1C000),
                    v0: [
                        f32::from_bits(0xC2694D85),
                        f32::from_bits(0x4083DEC8),
                        f32::from_bits(0x4235F712),
                    ],
                    normal: [
                        f32::from_bits(0x3DBF3000),
                        f32::from_bits(0x3F7E4600),
                        f32::from_bits(0xBD8BA000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4D5400),
                        f32::from_bits(0xBDECC000),
                        f32::from_bits(0xBF15FC00),
                    ],
                },
            ],
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0xC24529CB),
                        f32::from_bits(0x403251FF),
                        f32::from_bits(0x4212C9D0),
                    ],
                    delta: f32::from_bits(0x3A26B000),
                    v0: [
                        f32::from_bits(0xC247A894),
                        f32::from_bits(0x402AA9CB),
                        f32::from_bits(0x42069CD9),
                    ],
                    normal: [
                        f32::from_bits(0x3D994000),
                        f32::from_bits(0x3F7EE400),
                        f32::from_bits(0xBD5F2000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4E3C00),
                        f32::from_bits(0xBDBD9000),
                        f32::from_bits(0xBF15CA00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC2488340),
                        f32::from_bits(0x40324FA5),
                        f32::from_bits(0x420E2D44),
                    ],
                    delta: f32::from_bits(0x3A26C000),
                    v0: [
                        f32::from_bits(0xC247A894),
                        f32::from_bits(0x402AA9CB),
                        f32::from_bits(0x42069CD9),
                    ],
                    normal: [
                        f32::from_bits(0x3D994000),
                        f32::from_bits(0x3F7EE400),
                        f32::from_bits(0xBD5F2000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4E3C00),
                        f32::from_bits(0xBDBD9000),
                        f32::from_bits(0xBF15CA00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC24F82AF),
                        f32::from_bits(0x403F2C9E),
                        f32::from_bits(0x42134265),
                    ],
                    delta: f32::from_bits(0x3A22A000),
                    v0: [
                        f32::from_bits(0xC247A894),
                        f32::from_bits(0x402AA9CB),
                        f32::from_bits(0x42069CD9),
                    ],
                    normal: [
                        f32::from_bits(0x3D994000),
                        f32::from_bits(0x3F7EE400),
                        f32::from_bits(0xBD5F2000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4E3C00),
                        f32::from_bits(0xBDBD9000),
                        f32::from_bits(0xBF15CA00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC24C293A),
                        f32::from_bits(0x403F2EF8),
                        f32::from_bits(0x4217DEF1),
                    ],
                    delta: f32::from_bits(0x3A229000),
                    v0: [
                        f32::from_bits(0xC247A894),
                        f32::from_bits(0x402AA9CB),
                        f32::from_bits(0x42069CD9),
                    ],
                    normal: [
                        f32::from_bits(0x3D994000),
                        f32::from_bits(0x3F7EE400),
                        f32::from_bits(0xBD5F2000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4E3C00),
                        f32::from_bits(0xBDBD9000),
                        f32::from_bits(0xBF15CA00),
                    ],
                },
            ],
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0xC20CCBF1),
                        f32::from_bits(0x3FD6E860),
                        f32::from_bits(0x42023C72),
                    ],
                    delta: f32::from_bits(0x39BD0000),
                    v0: [
                        f32::from_bits(0xC21067CE),
                        f32::from_bits(0x3FCA9642),
                        f32::from_bits(0x41E96A10),
                    ],
                    normal: [
                        f32::from_bits(0x3D6E8000),
                        f32::from_bits(0x3F7F4E00),
                        f32::from_bits(0xBD33E000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4CC600),
                        f32::from_bits(0xBD956000),
                        f32::from_bits(0xBF187A00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC2106219),
                        f32::from_bits(0x3FD6D26D),
                        f32::from_bits(0x41FAD6EC),
                    ],
                    delta: f32::from_bits(0x39BD2000),
                    v0: [
                        f32::from_bits(0xC21067CE),
                        f32::from_bits(0x3FCA9642),
                        f32::from_bits(0x41E96A10),
                    ],
                    normal: [
                        f32::from_bits(0x3D6E8000),
                        f32::from_bits(0x3F7F4E00),
                        f32::from_bits(0xBD33E000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4CC600),
                        f32::from_bits(0xBD956000),
                        f32::from_bits(0xBF187A00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC2174BA2),
                        f32::from_bits(0x3FEAFD32),
                        f32::from_bits(0x42029113),
                    ],
                    delta: f32::from_bits(0x39B56000),
                    v0: [
                        f32::from_bits(0xC21067CE),
                        f32::from_bits(0x3FCA9642),
                        f32::from_bits(0x41E96A10),
                    ],
                    normal: [
                        f32::from_bits(0x3D6E8000),
                        f32::from_bits(0x3F7F4E00),
                        f32::from_bits(0xBD33E000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4CC600),
                        f32::from_bits(0xBD956000),
                        f32::from_bits(0xBF187A00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC213B57A),
                        f32::from_bits(0x3FEB1327),
                        f32::from_bits(0x42076210),
                    ],
                    delta: f32::from_bits(0x39B56000),
                    v0: [
                        f32::from_bits(0xC21067CE),
                        f32::from_bits(0x3FCA9642),
                        f32::from_bits(0x41E96A10),
                    ],
                    normal: [
                        f32::from_bits(0x3D6E8000),
                        f32::from_bits(0x3F7F4E00),
                        f32::from_bits(0xBD33E000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4CC600),
                        f32::from_bits(0xBD956000),
                        f32::from_bits(0xBF187A00),
                    ],
                },
            ],
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0xC1D9C708),
                        f32::from_bits(0x3F6AEDBD),
                        f32::from_bits(0x41A190DE),
                    ],
                    delta: f32::from_bits(0x39421000),
                    v0: [
                        f32::from_bits(0xC1DF4CDF),
                        f32::from_bits(0x3F58FE7A),
                        f32::from_bits(0x4188F365),
                    ],
                    normal: [
                        f32::from_bits(0x3D2CC000),
                        f32::from_bits(0x3F7FA000),
                        f32::from_bits(0xBD03E000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4B3000),
                        f32::from_bits(0xBD596000),
                        f32::from_bits(0xBF1B1E00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC1E10EF6),
                        f32::from_bits(0x3F6AEDD8),
                        f32::from_bits(0x41980750),
                    ],
                    delta: f32::from_bits(0x39420000),
                    v0: [
                        f32::from_bits(0xC1DF4CDF),
                        f32::from_bits(0x3F58FE7A),
                        f32::from_bits(0x4188F365),
                    ],
                    normal: [
                        f32::from_bits(0x3D2CC000),
                        f32::from_bits(0x3F7FA000),
                        f32::from_bits(0xBD03E000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4B3000),
                        f32::from_bits(0xBD596000),
                        f32::from_bits(0xBF1B1E00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC1EE8A4D),
                        f32::from_bits(0x3F83E2FA),
                        f32::from_bits(0x41A25223),
                    ],
                    delta: f32::from_bits(0x39392000),
                    v0: [
                        f32::from_bits(0xC1DF4CDF),
                        f32::from_bits(0x3F58FE7A),
                        f32::from_bits(0x4188F365),
                    ],
                    normal: [
                        f32::from_bits(0x3D2CC000),
                        f32::from_bits(0x3F7FA000),
                        f32::from_bits(0xBD03E000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4B3000),
                        f32::from_bits(0xBD596000),
                        f32::from_bits(0xBF1B1E00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC1E74260),
                        f32::from_bits(0x3F83E2EC),
                        f32::from_bits(0x41ABDBB0),
                    ],
                    delta: f32::from_bits(0x39392000),
                    v0: [
                        f32::from_bits(0xC1DF4CDF),
                        f32::from_bits(0x3F58FE7A),
                        f32::from_bits(0x4188F365),
                    ],
                    normal: [
                        f32::from_bits(0x3D2CC000),
                        f32::from_bits(0x3F7FA000),
                        f32::from_bits(0xBD03E000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4B3000),
                        f32::from_bits(0xBD596000),
                        f32::from_bits(0xBF1B1E00),
                    ],
                },
            ],
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0xC1531388),
                        f32::from_bits(0x3EB3ECE5),
                        f32::from_bits(0x417A6272),
                    ],
                    delta: f32::from_bits(0x3811E000),
                    v0: [
                        f32::from_bits(0xC163063C),
                        f32::from_bits(0x3E9F624B),
                        f32::from_bits(0x4144C549),
                    ],
                    normal: [
                        f32::from_bits(0x3CC98000),
                        f32::from_bits(0x3F7FDC00),
                        f32::from_bits(0xBC9E0000),
                    ],
                    forward: [
                        f32::from_bits(0x3F495200),
                        f32::from_bits(0xBD000000),
                        f32::from_bits(0xBF1DEA00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC161E6A8),
                        f32::from_bits(0x3EB3EDEF),
                        f32::from_bits(0x41677C24),
                    ],
                    delta: f32::from_bits(0x3811A000),
                    v0: [
                        f32::from_bits(0xC163063C),
                        f32::from_bits(0x3E9F624B),
                        f32::from_bits(0x4144C549),
                    ],
                    normal: [
                        f32::from_bits(0x3CC98000),
                        f32::from_bits(0x3F7FDC00),
                        f32::from_bits(0xBC9E0000),
                    ],
                    forward: [
                        f32::from_bits(0x3F495200),
                        f32::from_bits(0xBD000000),
                        f32::from_bits(0xBF1DEA00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC17D1570),
                        f32::from_bits(0x3ED67E0B),
                        f32::from_bits(0x417CCE8E),
                    ],
                    delta: f32::from_bits(0x37F5C000),
                    v0: [
                        f32::from_bits(0xC163063C),
                        f32::from_bits(0x3E9F624B),
                        f32::from_bits(0x4144C549),
                    ],
                    normal: [
                        f32::from_bits(0x3CC98000),
                        f32::from_bits(0x3F7FDC00),
                        f32::from_bits(0xBC9E0000),
                    ],
                    forward: [
                        f32::from_bits(0x3F495200),
                        f32::from_bits(0xBD000000),
                        f32::from_bits(0xBF1DEA00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC16E4250),
                        f32::from_bits(0x3ED67D02),
                        f32::from_bits(0x4187DA6E),
                    ],
                    delta: f32::from_bits(0x37F68000),
                    v0: [
                        f32::from_bits(0xC163063C),
                        f32::from_bits(0x3E9F624B),
                        f32::from_bits(0x4144C549),
                    ],
                    normal: [
                        f32::from_bits(0x3CC98000),
                        f32::from_bits(0x3F7FDC00),
                        f32::from_bits(0xBC9E0000),
                    ],
                    forward: [
                        f32::from_bits(0x3F495200),
                        f32::from_bits(0xBD000000),
                        f32::from_bits(0xBF1DEA00),
                    ],
                },
            ],
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0xC0A024FF),
                        f32::from_bits(0xBCF74B37),
                        f32::from_bits(0x401FD0A4),
                    ],
                    delta: f32::from_bits(0x378EA400),
                    v0: [
                        f32::from_bits(0xC0B20F8A),
                        f32::from_bits(0xBD374AB5),
                        f32::from_bits(0xBEB17D1E),
                    ],
                    normal: [
                        f32::from_bits(0x3C118000),
                        f32::from_bits(0x3F7FF800),
                        f32::from_bits(0xBBE10000),
                    ],
                    forward: [
                        f32::from_bits(0x3F490600),
                        f32::from_bits(0xBC380000),
                        f32::from_bits(0xBF1E7600),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC0BC5ED5),
                        f32::from_bits(0xBCF61121),
                        f32::from_bits(0x3FB0666C),
                    ],
                    delta: f32::from_bits(0x378DFC00),
                    v0: [
                        f32::from_bits(0xC0B20F8A),
                        f32::from_bits(0xBD374AB5),
                        f32::from_bits(0xBEB17D1E),
                    ],
                    normal: [
                        f32::from_bits(0x3C118000),
                        f32::from_bits(0x3F7FF800),
                        f32::from_bits(0xBBE10000),
                    ],
                    forward: [
                        f32::from_bits(0x3F490600),
                        f32::from_bits(0xBC380000),
                        f32::from_bits(0xBF1E7600),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC0F2F033),
                        f32::from_bits(0xBBB93588),
                        f32::from_bits(0x402E3A81),
                    ],
                    delta: f32::from_bits(0x376CF000),
                    v0: [
                        f32::from_bits(0xC0B20F8A),
                        f32::from_bits(0xBD374AB5),
                        f32::from_bits(0xBEB17D1E),
                    ],
                    normal: [
                        f32::from_bits(0x3C118000),
                        f32::from_bits(0x3F7FF800),
                        f32::from_bits(0xBBE10000),
                    ],
                    forward: [
                        f32::from_bits(0x3F490600),
                        f32::from_bits(0xBC380000),
                        f32::from_bits(0xBF1E7600),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC0D6B65D),
                        f32::from_bits(0xBBBE1DE8),
                        f32::from_bits(0x4075D7EE),
                    ],
                    delta: f32::from_bits(0x376E3000),
                    v0: [
                        f32::from_bits(0xC0B20F8A),
                        f32::from_bits(0xBD374AB5),
                        f32::from_bits(0xBEB17D1E),
                    ],
                    normal: [
                        f32::from_bits(0x3C118000),
                        f32::from_bits(0x3F7FF800),
                        f32::from_bits(0xBBE10000),
                    ],
                    forward: [
                        f32::from_bits(0x3F490600),
                        f32::from_bits(0xBC380000),
                        f32::from_bits(0xBF1E7600),
                    ],
                },
            ],
        ],
    ),
    (
        "gstatecheck2",
        [
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0xC29F6691),
                        f32::from_bits(0x40F1A9FF),
                        f32::from_bits(0x42822D4C),
                    ],
                    delta: f32::from_bits(0x3A84A000),
                    v0: [
                        f32::from_bits(0xC2A1172E),
                        f32::from_bits(0x40EC572E),
                        f32::from_bits(0x4276C1FF),
                    ],
                    normal: [
                        f32::from_bits(0x3DD14000),
                        f32::from_bits(0x3F7DF200),
                        f32::from_bits(0xBD977000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4DB800),
                        f32::from_bits(0xBE013000),
                        f32::from_bits(0xBF14E200),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC2A128CB),
                        f32::from_bits(0x40F1A9FF),
                        f32::from_bits(0x427F7E64),
                    ],
                    delta: f32::from_bits(0x3A849000),
                    v0: [
                        f32::from_bits(0xC2A1172E),
                        f32::from_bits(0x40EC572E),
                        f32::from_bits(0x4276C1FF),
                    ],
                    normal: [
                        f32::from_bits(0x3DD14000),
                        f32::from_bits(0x3F7DF200),
                        f32::from_bits(0xBD977000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4DB800),
                        f32::from_bits(0xBE013000),
                        f32::from_bits(0xBF14E200),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC2A49261),
                        f32::from_bits(0x40FA3C28),
                        f32::from_bits(0x4282376D),
                    ],
                    delta: f32::from_bits(0x3A811000),
                    v0: [
                        f32::from_bits(0xC2A1172E),
                        f32::from_bits(0x40EC572E),
                        f32::from_bits(0x4276C1FF),
                    ],
                    normal: [
                        f32::from_bits(0x3DD14000),
                        f32::from_bits(0x3F7DF200),
                        f32::from_bits(0xBD977000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4DB800),
                        f32::from_bits(0xBE013000),
                        f32::from_bits(0xBF14E200),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC2A2D027),
                        f32::from_bits(0x40FA3C27),
                        f32::from_bits(0x4284A587),
                    ],
                    delta: f32::from_bits(0x3A811000),
                    v0: [
                        f32::from_bits(0xC2A1172E),
                        f32::from_bits(0x40EC572E),
                        f32::from_bits(0x4276C1FF),
                    ],
                    normal: [
                        f32::from_bits(0x3DD14000),
                        f32::from_bits(0x3F7DF200),
                        f32::from_bits(0xBD977000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4DB800),
                        f32::from_bits(0xBE013000),
                        f32::from_bits(0xBF14E200),
                    ],
                },
            ],
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0xC28F084B),
                        f32::from_bits(0x40BBF3CC),
                        f32::from_bits(0x4253D661),
                    ],
                    delta: f32::from_bits(0x3A438000),
                    v0: [
                        f32::from_bits(0xC2904E71),
                        f32::from_bits(0x40B717E9),
                        f32::from_bits(0x4247816A),
                    ],
                    normal: [
                        f32::from_bits(0x3DBF5000),
                        f32::from_bits(0x3F7E4400),
                        f32::from_bits(0xBD8BC000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4D5400),
                        f32::from_bits(0xBDECE000),
                        f32::from_bits(0xBF15FA00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC290CD3D),
                        f32::from_bits(0x40BBF3BF),
                        f32::from_bits(0x424EFE29),
                    ],
                    delta: f32::from_bits(0x3A438000),
                    v0: [
                        f32::from_bits(0xC2904E71),
                        f32::from_bits(0x40B717E9),
                        f32::from_bits(0x4247816A),
                    ],
                    normal: [
                        f32::from_bits(0x3DBF5000),
                        f32::from_bits(0x3F7E4400),
                        f32::from_bits(0xBD8BC000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4D5400),
                        f32::from_bits(0xBDECE000),
                        f32::from_bits(0xBF15FA00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC294352A),
                        f32::from_bits(0x40C3CF52),
                        f32::from_bits(0x4253F7EA),
                    ],
                    delta: f32::from_bits(0x3A3D0000),
                    v0: [
                        f32::from_bits(0xC2904E71),
                        f32::from_bits(0x40B717E9),
                        f32::from_bits(0x4247816A),
                    ],
                    normal: [
                        f32::from_bits(0x3DBF5000),
                        f32::from_bits(0x3F7E4400),
                        f32::from_bits(0xBD8BC000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4D5400),
                        f32::from_bits(0xBDECE000),
                        f32::from_bits(0xBF15FA00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC2927038),
                        f32::from_bits(0x40C3CF5E),
                        f32::from_bits(0x4258D021),
                    ],
                    delta: f32::from_bits(0x3A3CE000),
                    v0: [
                        f32::from_bits(0xC2904E71),
                        f32::from_bits(0x40B717E9),
                        f32::from_bits(0x4247816A),
                    ],
                    normal: [
                        f32::from_bits(0x3DBF5000),
                        f32::from_bits(0x3F7E4400),
                        f32::from_bits(0xBD8BC000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4D5400),
                        f32::from_bits(0xBDECE000),
                        f32::from_bits(0xBF15FA00),
                    ],
                },
            ],
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0xC265CD13),
                        f32::from_bits(0x4088920E),
                        f32::from_bits(0x4243520F),
                    ],
                    delta: f32::from_bits(0x39AC8000),
                    v0: [
                        f32::from_bits(0xC2694D85),
                        f32::from_bits(0x4083DEC8),
                        f32::from_bits(0x4235F712),
                    ],
                    normal: [
                        f32::from_bits(0x3DBF3000),
                        f32::from_bits(0x3F7E4600),
                        f32::from_bits(0xBD8BA000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4D5400),
                        f32::from_bits(0xBDECC000),
                        f32::from_bits(0xBF15FC00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC26929B8),
                        f32::from_bits(0x40889231),
                        f32::from_bits(0x423EB7D6),
                    ],
                    delta: f32::from_bits(0x39AC8000),
                    v0: [
                        f32::from_bits(0xC2694D85),
                        f32::from_bits(0x4083DEC8),
                        f32::from_bits(0x4235F712),
                    ],
                    normal: [
                        f32::from_bits(0x3DBF3000),
                        f32::from_bits(0x3F7E4600),
                        f32::from_bits(0xBD8BA000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4D5400),
                        f32::from_bits(0xBDECC000),
                        f32::from_bits(0xBF15FC00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC2704E70),
                        f32::from_bits(0x4090CE98),
                        f32::from_bits(0x4243EFA5),
                    ],
                    delta: f32::from_bits(0x39A1C000),
                    v0: [
                        f32::from_bits(0xC2694D85),
                        f32::from_bits(0x4083DEC8),
                        f32::from_bits(0x4235F712),
                    ],
                    normal: [
                        f32::from_bits(0x3DBF3000),
                        f32::from_bits(0x3F7E4600),
                        f32::from_bits(0xBD8BA000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4D5400),
                        f32::from_bits(0xBDECC000),
                        f32::from_bits(0xBF15FC00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC26CF1CB),
                        f32::from_bits(0x4090CE75),
                        f32::from_bits(0x424889DE),
                    ],
                    delta: f32::from_bits(0x39A1C000),
                    v0: [
                        f32::from_bits(0xC2694D85),
                        f32::from_bits(0x4083DEC8),
                        f32::from_bits(0x4235F712),
                    ],
                    normal: [
                        f32::from_bits(0x3DBF3000),
                        f32::from_bits(0x3F7E4600),
                        f32::from_bits(0xBD8BA000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4D5400),
                        f32::from_bits(0xBDECC000),
                        f32::from_bits(0xBF15FC00),
                    ],
                },
            ],
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0xC24529CB),
                        f32::from_bits(0x403251FF),
                        f32::from_bits(0x4212C9D0),
                    ],
                    delta: f32::from_bits(0x3A26B000),
                    v0: [
                        f32::from_bits(0xC247A894),
                        f32::from_bits(0x402AA9CB),
                        f32::from_bits(0x42069CD9),
                    ],
                    normal: [
                        f32::from_bits(0x3D994000),
                        f32::from_bits(0x3F7EE400),
                        f32::from_bits(0xBD5F2000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4E3C00),
                        f32::from_bits(0xBDBD9000),
                        f32::from_bits(0xBF15CA00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC2488340),
                        f32::from_bits(0x40324FA5),
                        f32::from_bits(0x420E2D44),
                    ],
                    delta: f32::from_bits(0x3A26C000),
                    v0: [
                        f32::from_bits(0xC247A894),
                        f32::from_bits(0x402AA9CB),
                        f32::from_bits(0x42069CD9),
                    ],
                    normal: [
                        f32::from_bits(0x3D994000),
                        f32::from_bits(0x3F7EE400),
                        f32::from_bits(0xBD5F2000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4E3C00),
                        f32::from_bits(0xBDBD9000),
                        f32::from_bits(0xBF15CA00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC24F82AF),
                        f32::from_bits(0x403F2C9E),
                        f32::from_bits(0x42134265),
                    ],
                    delta: f32::from_bits(0x3A22A000),
                    v0: [
                        f32::from_bits(0xC247A894),
                        f32::from_bits(0x402AA9CB),
                        f32::from_bits(0x42069CD9),
                    ],
                    normal: [
                        f32::from_bits(0x3D994000),
                        f32::from_bits(0x3F7EE400),
                        f32::from_bits(0xBD5F2000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4E3C00),
                        f32::from_bits(0xBDBD9000),
                        f32::from_bits(0xBF15CA00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC24C293A),
                        f32::from_bits(0x403F2EF8),
                        f32::from_bits(0x4217DEF1),
                    ],
                    delta: f32::from_bits(0x3A229000),
                    v0: [
                        f32::from_bits(0xC247A894),
                        f32::from_bits(0x402AA9CB),
                        f32::from_bits(0x42069CD9),
                    ],
                    normal: [
                        f32::from_bits(0x3D994000),
                        f32::from_bits(0x3F7EE400),
                        f32::from_bits(0xBD5F2000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4E3C00),
                        f32::from_bits(0xBDBD9000),
                        f32::from_bits(0xBF15CA00),
                    ],
                },
            ],
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0xC20CD3D7),
                        f32::from_bits(0x3FD67743),
                        f32::from_bits(0x4201E1B9),
                    ],
                    delta: f32::from_bits(0x3A120000),
                    v0: [
                        f32::from_bits(0xC21067CE),
                        f32::from_bits(0x3FCA9642),
                        f32::from_bits(0x41E96A10),
                    ],
                    normal: [
                        f32::from_bits(0x3D6E8000),
                        f32::from_bits(0x3F7F4E00),
                        f32::from_bits(0xBD33E000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4CC600),
                        f32::from_bits(0xBD956000),
                        f32::from_bits(0xBF187A00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC2100D68),
                        f32::from_bits(0x3FD66388),
                        f32::from_bits(0x41FB1A29),
                    ],
                    delta: f32::from_bits(0x3A121800),
                    v0: [
                        f32::from_bits(0xC21067CE),
                        f32::from_bits(0x3FCA9642),
                        f32::from_bits(0x41E96A10),
                    ],
                    normal: [
                        f32::from_bits(0x3D6E8000),
                        f32::from_bits(0x3F7F4E00),
                        f32::from_bits(0xBD33E000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4CC600),
                        f32::from_bits(0xBD956000),
                        f32::from_bits(0xBF187A00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC2175128),
                        f32::from_bits(0x3FEB9583),
                        f32::from_bits(0x4202F5DF),
                    ],
                    delta: f32::from_bits(0x3A0DF800),
                    v0: [
                        f32::from_bits(0xC21067CE),
                        f32::from_bits(0x3FCA9642),
                        f32::from_bits(0x41E96A10),
                    ],
                    normal: [
                        f32::from_bits(0x3D6E8000),
                        f32::from_bits(0x3F7F4E00),
                        f32::from_bits(0xBD33E000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4CC600),
                        f32::from_bits(0xBD956000),
                        f32::from_bits(0xBF187A00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC2141798),
                        f32::from_bits(0x3FEBA942),
                        f32::from_bits(0x42074A84),
                    ],
                    delta: f32::from_bits(0x3A0E0000),
                    v0: [
                        f32::from_bits(0xC21067CE),
                        f32::from_bits(0x3FCA9642),
                        f32::from_bits(0x41E96A10),
                    ],
                    normal: [
                        f32::from_bits(0x3D6E8000),
                        f32::from_bits(0x3F7F4E00),
                        f32::from_bits(0xBD33E000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4CC600),
                        f32::from_bits(0xBD956000),
                        f32::from_bits(0xBF187A00),
                    ],
                },
            ],
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0xC1D9AA18),
                        f32::from_bits(0x3F6AB1B3),
                        f32::from_bits(0x41A17C98),
                    ],
                    delta: f32::from_bits(0x394AD000),
                    v0: [
                        f32::from_bits(0xC1DF4CDF),
                        f32::from_bits(0x3F58FE7A),
                        f32::from_bits(0x4188F365),
                    ],
                    normal: [
                        f32::from_bits(0x3D2CC000),
                        f32::from_bits(0x3F7FA000),
                        f32::from_bits(0xBD03E000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4B3000),
                        f32::from_bits(0xBD596000),
                        f32::from_bits(0xBF1B1E00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC1E0F3C6),
                        f32::from_bits(0x3F6AB1CE),
                        f32::from_bits(0x4197F0BE),
                    ],
                    delta: f32::from_bits(0x394AC000),
                    v0: [
                        f32::from_bits(0xC1DF4CDF),
                        f32::from_bits(0x3F58FE7A),
                        f32::from_bits(0x4188F365),
                    ],
                    normal: [
                        f32::from_bits(0x3D2CC000),
                        f32::from_bits(0x3F7FA000),
                        f32::from_bits(0xBD03E000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4B3000),
                        f32::from_bits(0xBD596000),
                        f32::from_bits(0xBF1B1E00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC1EEAB6F),
                        f32::from_bits(0x3F84057B),
                        f32::from_bits(0x41A2699C),
                    ],
                    delta: f32::from_bits(0x3941A000),
                    v0: [
                        f32::from_bits(0xC1DF4CDF),
                        f32::from_bits(0x3F58FE7A),
                        f32::from_bits(0x4188F365),
                    ],
                    normal: [
                        f32::from_bits(0x3D2CC000),
                        f32::from_bits(0x3F7FA000),
                        f32::from_bits(0xBD03E000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4B3000),
                        f32::from_bits(0xBD596000),
                        f32::from_bits(0xBF1B1E00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC1E761C1),
                        f32::from_bits(0x3F84056E),
                        f32::from_bits(0x41ABF576),
                    ],
                    delta: f32::from_bits(0x3941C000),
                    v0: [
                        f32::from_bits(0xC1DF4CDF),
                        f32::from_bits(0x3F58FE7A),
                        f32::from_bits(0x4188F365),
                    ],
                    normal: [
                        f32::from_bits(0x3D2CC000),
                        f32::from_bits(0x3F7FA000),
                        f32::from_bits(0xBD03E000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4B3000),
                        f32::from_bits(0xBD596000),
                        f32::from_bits(0xBF1B1E00),
                    ],
                },
            ],
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0xC1531388),
                        f32::from_bits(0x3EB3ECE5),
                        f32::from_bits(0x417A6272),
                    ],
                    delta: f32::from_bits(0x3811E000),
                    v0: [
                        f32::from_bits(0xC163063C),
                        f32::from_bits(0x3E9F624B),
                        f32::from_bits(0x4144C549),
                    ],
                    normal: [
                        f32::from_bits(0x3CC98000),
                        f32::from_bits(0x3F7FDC00),
                        f32::from_bits(0xBC9E0000),
                    ],
                    forward: [
                        f32::from_bits(0x3F495200),
                        f32::from_bits(0xBD000000),
                        f32::from_bits(0xBF1DEA00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC161E6A8),
                        f32::from_bits(0x3EB3EDEF),
                        f32::from_bits(0x41677C24),
                    ],
                    delta: f32::from_bits(0x3811A000),
                    v0: [
                        f32::from_bits(0xC163063C),
                        f32::from_bits(0x3E9F624B),
                        f32::from_bits(0x4144C549),
                    ],
                    normal: [
                        f32::from_bits(0x3CC98000),
                        f32::from_bits(0x3F7FDC00),
                        f32::from_bits(0xBC9E0000),
                    ],
                    forward: [
                        f32::from_bits(0x3F495200),
                        f32::from_bits(0xBD000000),
                        f32::from_bits(0xBF1DEA00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC17D1570),
                        f32::from_bits(0x3ED67E0B),
                        f32::from_bits(0x417CCE8E),
                    ],
                    delta: f32::from_bits(0x37F5C000),
                    v0: [
                        f32::from_bits(0xC163063C),
                        f32::from_bits(0x3E9F624B),
                        f32::from_bits(0x4144C549),
                    ],
                    normal: [
                        f32::from_bits(0x3CC98000),
                        f32::from_bits(0x3F7FDC00),
                        f32::from_bits(0xBC9E0000),
                    ],
                    forward: [
                        f32::from_bits(0x3F495200),
                        f32::from_bits(0xBD000000),
                        f32::from_bits(0xBF1DEA00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC16E4250),
                        f32::from_bits(0x3ED67D02),
                        f32::from_bits(0x4187DA6E),
                    ],
                    delta: f32::from_bits(0x37F68000),
                    v0: [
                        f32::from_bits(0xC163063C),
                        f32::from_bits(0x3E9F624B),
                        f32::from_bits(0x4144C549),
                    ],
                    normal: [
                        f32::from_bits(0x3CC98000),
                        f32::from_bits(0x3F7FDC00),
                        f32::from_bits(0xBC9E0000),
                    ],
                    forward: [
                        f32::from_bits(0x3F495200),
                        f32::from_bits(0xBD000000),
                        f32::from_bits(0xBF1DEA00),
                    ],
                },
            ],
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0xC09FB9FE),
                        f32::from_bits(0xBCFB82E8),
                        f32::from_bits(0x401C1994),
                    ],
                    delta: f32::from_bits(0x37C5E000),
                    v0: [
                        f32::from_bits(0xC0B20F8A),
                        f32::from_bits(0xBD374AB5),
                        f32::from_bits(0xBEB17D1E),
                    ],
                    normal: [
                        f32::from_bits(0x3C118000),
                        f32::from_bits(0x3F7FF800),
                        f32::from_bits(0xBBE10000),
                    ],
                    forward: [
                        f32::from_bits(0x3F490600),
                        f32::from_bits(0xBC380000),
                        f32::from_bits(0xBF1E7600),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC0BA7786),
                        f32::from_bits(0xBCFA5958),
                        f32::from_bits(0x3FB08222),
                    ],
                    delta: f32::from_bits(0x37C52000),
                    v0: [
                        f32::from_bits(0xC0B20F8A),
                        f32::from_bits(0xBD374AB5),
                        f32::from_bits(0xBEB17D1E),
                    ],
                    normal: [
                        f32::from_bits(0x3C118000),
                        f32::from_bits(0x3F7FF800),
                        f32::from_bits(0xBBE10000),
                    ],
                    forward: [
                        f32::from_bits(0x3F490600),
                        f32::from_bits(0xBC380000),
                        f32::from_bits(0xBF1E7600),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC0F38516),
                        f32::from_bits(0xBBA5F260),
                        f32::from_bits(0x40323358),
                    ],
                    delta: f32::from_bits(0x37AD2000),
                    v0: [
                        f32::from_bits(0xC0B20F8A),
                        f32::from_bits(0xBD374AB5),
                        f32::from_bits(0xBEB17D1E),
                    ],
                    normal: [
                        f32::from_bits(0x3C118000),
                        f32::from_bits(0x3F7FF800),
                        f32::from_bits(0xBBE10000),
                    ],
                    forward: [
                        f32::from_bits(0x3F490600),
                        f32::from_bits(0xBC380000),
                        f32::from_bits(0xBF1E7600),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC0D8C78E),
                        f32::from_bits(0xBBAA98A0),
                        f32::from_bits(0x40760BDA),
                    ],
                    delta: f32::from_bits(0x37ADE000),
                    v0: [
                        f32::from_bits(0xC0B20F8A),
                        f32::from_bits(0xBD374AB5),
                        f32::from_bits(0xBEB17D1E),
                    ],
                    normal: [
                        f32::from_bits(0x3C118000),
                        f32::from_bits(0x3F7FF800),
                        f32::from_bits(0xBBE10000),
                    ],
                    forward: [
                        f32::from_bits(0x3F490600),
                        f32::from_bits(0xBC380000),
                        f32::from_bits(0xBF1E7600),
                    ],
                },
            ],
        ],
    ),
    (
        "inputlive",
        [
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0xC29EC802),
                        f32::from_bits(0x40F01C15),
                        f32::from_bits(0x4281BAB6),
                    ],
                    delta: f32::from_bits(0xB7C00000),
                    v0: [
                        f32::from_bits(0xC2A1172E),
                        f32::from_bits(0x40EC572E),
                        f32::from_bits(0x4276C1FF),
                    ],
                    normal: [
                        f32::from_bits(0x3DD14000),
                        f32::from_bits(0x3F7DF200),
                        f32::from_bits(0xBD977000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4DB800),
                        f32::from_bits(0xBE013000),
                        f32::from_bits(0xBF14E200),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC2A08A3C),
                        f32::from_bits(0x40F01C16),
                        f32::from_bits(0x427E9938),
                    ],
                    delta: f32::from_bits(0xB7C00000),
                    v0: [
                        f32::from_bits(0xC2A1172E),
                        f32::from_bits(0x40EC572E),
                        f32::from_bits(0x4276C1FF),
                    ],
                    normal: [
                        f32::from_bits(0x3DD14000),
                        f32::from_bits(0x3F7DF200),
                        f32::from_bits(0xBD977000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4DB800),
                        f32::from_bits(0xBE013000),
                        f32::from_bits(0xBF14E200),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC2A3F3D2),
                        f32::from_bits(0x40F8AE3F),
                        f32::from_bits(0x4281C4D7),
                    ],
                    delta: f32::from_bits(0xB8500000),
                    v0: [
                        f32::from_bits(0xC2A1172E),
                        f32::from_bits(0x40EC572E),
                        f32::from_bits(0x4276C1FF),
                    ],
                    normal: [
                        f32::from_bits(0x3DD14000),
                        f32::from_bits(0x3F7DF200),
                        f32::from_bits(0xBD977000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4DB800),
                        f32::from_bits(0xBE013000),
                        f32::from_bits(0xBF14E200),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC2A23198),
                        f32::from_bits(0x40F8AE3E),
                        f32::from_bits(0x428432F1),
                    ],
                    delta: f32::from_bits(0xB8500000),
                    v0: [
                        f32::from_bits(0xC2A1172E),
                        f32::from_bits(0x40EC572E),
                        f32::from_bits(0x4276C1FF),
                    ],
                    normal: [
                        f32::from_bits(0x3DD14000),
                        f32::from_bits(0x3F7DF200),
                        f32::from_bits(0xBD977000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4DB800),
                        f32::from_bits(0xBE013000),
                        f32::from_bits(0xBF14E200),
                    ],
                },
            ],
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0xC240B55C),
                        f32::from_bits(0x403768A3),
                        f32::from_bits(0x421EB374),
                    ],
                    delta: f32::from_bits(0xBD007900),
                    v0: [
                        f32::from_bits(0xC23CCAC8),
                        f32::from_bits(0x402AA9CB),
                        f32::from_bits(0x4215895E),
                    ],
                    normal: [
                        f32::from_bits(0x3D993000),
                        f32::from_bits(0x3F7EE400),
                        f32::from_bits(0xBD5F2000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4E3C00),
                        f32::from_bits(0xBDBD8000),
                        f32::from_bits(0xBF15CA00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC243E7C6),
                        f32::from_bits(0x40371F11),
                        f32::from_bits(0x4219FB64),
                    ],
                    delta: f32::from_bits(0xBCF28380),
                    v0: [
                        f32::from_bits(0xC247A894),
                        f32::from_bits(0x402AA9CB),
                        f32::from_bits(0x42069CD9),
                    ],
                    normal: [
                        f32::from_bits(0x3D994000),
                        f32::from_bits(0x3F7EE400),
                        f32::from_bits(0xBD5F2000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4E3C00),
                        f32::from_bits(0xBDBD9000),
                        f32::from_bits(0xBF15CA00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC24B3B7D),
                        f32::from_bits(0x40444CB3),
                        f32::from_bits(0x421EF0B6),
                    ],
                    delta: f32::from_bits(0xBDA43F40),
                    v0: [
                        f32::from_bits(0xC247A894),
                        f32::from_bits(0x402AA9CB),
                        f32::from_bits(0x42069CD9),
                    ],
                    normal: [
                        f32::from_bits(0x3D994000),
                        f32::from_bits(0x3F7EE400),
                        f32::from_bits(0xBD5F2000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4E3C00),
                        f32::from_bits(0xBDBD9000),
                        f32::from_bits(0xBF15CA00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC2480913),
                        f32::from_bits(0x40449520),
                        f32::from_bits(0x4223A8C7),
                    ],
                    delta: f32::from_bits(0xBDA7FF80),
                    v0: [
                        f32::from_bits(0xC23CCAC8),
                        f32::from_bits(0x402AA9CB),
                        f32::from_bits(0x4215895E),
                    ],
                    normal: [
                        f32::from_bits(0x3D993000),
                        f32::from_bits(0x3F7EE400),
                        f32::from_bits(0xBD5F2000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4E3C00),
                        f32::from_bits(0xBDBD8000),
                        f32::from_bits(0xBF15CA00),
                    ],
                },
            ],
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0xC21A4277),
                        f32::from_bits(0x3FF817C7),
                        f32::from_bits(0x42080296),
                    ],
                    delta: f32::from_bits(0xBCD7C2C0),
                    v0: [
                        f32::from_bits(0xC21F2C1D),
                        f32::from_bits(0x3FF5AE73),
                        f32::from_bits(0x41FF67F4),
                    ],
                    normal: [
                        f32::from_bits(0x3D708000),
                        f32::from_bits(0x3F7F4E00),
                        f32::from_bits(0xBD330000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4CCA00),
                        f32::from_bits(0xBD95F000),
                        f32::from_bits(0xBF187000),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC21DE7BC),
                        f32::from_bits(0x3FF844F1),
                        f32::from_bits(0x42033CF6),
                    ],
                    delta: f32::from_bits(0xBCD1E9C0),
                    v0: [
                        f32::from_bits(0xC21F2C1D),
                        f32::from_bits(0x3FF5AE73),
                        f32::from_bits(0x41FF67F4),
                    ],
                    normal: [
                        f32::from_bits(0x3D708000),
                        f32::from_bits(0x3F7F4E00),
                        f32::from_bits(0xBD330000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4CCA00),
                        f32::from_bits(0xBD95F000),
                        f32::from_bits(0xBF187000),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC224BDD2),
                        f32::from_bits(0x400640CB),
                        f32::from_bits(0x42087610),
                    ],
                    delta: f32::from_bits(0xBD8E83A0),
                    v0: [
                        f32::from_bits(0xC21F2C1D),
                        f32::from_bits(0x3FF5AE73),
                        f32::from_bits(0x41FF67F4),
                    ],
                    normal: [
                        f32::from_bits(0x3D708000),
                        f32::from_bits(0x3F7F4E00),
                        f32::from_bits(0xBD330000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4CCA00),
                        f32::from_bits(0xBD95F000),
                        f32::from_bits(0xBF187000),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC221188D),
                        f32::from_bits(0x40062A36),
                        f32::from_bits(0x420D3BB0),
                    ],
                    delta: f32::from_bits(0xBD8FF9E0),
                    v0: [
                        f32::from_bits(0xC21F2C1D),
                        f32::from_bits(0x3FF5AE73),
                        f32::from_bits(0x41FF67F4),
                    ],
                    normal: [
                        f32::from_bits(0x3D708000),
                        f32::from_bits(0x3F7F4E00),
                        f32::from_bits(0xBD330000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4CCA00),
                        f32::from_bits(0xBD95F000),
                        f32::from_bits(0xBF187000),
                    ],
                },
            ],
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0xC1E865D4),
                        f32::from_bits(0x3F96C623),
                        f32::from_bits(0x41CEED66),
                    ],
                    delta: f32::from_bits(0xBCCFB900),
                    v0: [
                        f32::from_bits(0xC1E63372),
                        f32::from_bits(0x3F8BDC3D),
                        f32::from_bits(0x41BCAB86),
                    ],
                    normal: [
                        f32::from_bits(0x3D2CC000),
                        f32::from_bits(0x3F7FA000),
                        f32::from_bits(0xBD03E000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4B3000),
                        f32::from_bits(0xBD596000),
                        f32::from_bits(0xBF1B1E00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC1EEB89A),
                        f32::from_bits(0x3F95C8EB),
                        f32::from_bits(0x41C4BA99),
                    ],
                    delta: f32::from_bits(0xBCB8C740),
                    v0: [
                        f32::from_bits(0xC1E63372),
                        f32::from_bits(0x3F8BDC3D),
                        f32::from_bits(0x41BCAB86),
                    ],
                    normal: [
                        f32::from_bits(0x3D2CC000),
                        f32::from_bits(0x3F7FA000),
                        f32::from_bits(0xBD03E000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4B3000),
                        f32::from_bits(0xBD596000),
                        f32::from_bits(0xBF1B1E00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC1FD2027),
                        f32::from_bits(0x3FA422E0),
                        f32::from_bits(0x41CDA672),
                    ],
                    delta: f32::from_bits(0xBD78B980),
                    v0: [
                        f32::from_bits(0xC1FC9AF2),
                        f32::from_bits(0x3F8BDC3D),
                        f32::from_bits(0x419F52AA),
                    ],
                    normal: [
                        f32::from_bits(0x3D2CC000),
                        f32::from_bits(0x3F7FA000),
                        f32::from_bits(0xBD03E000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4B3000),
                        f32::from_bits(0xBD596000),
                        f32::from_bits(0xBF1B1E00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC1F6CD61),
                        f32::from_bits(0x3FA52049),
                        f32::from_bits(0x41D7D93F),
                    ],
                    delta: f32::from_bits(0xBD821620),
                    v0: [
                        f32::from_bits(0xC1E63372),
                        f32::from_bits(0x3F8BDC3D),
                        f32::from_bits(0x41BCAB86),
                    ],
                    normal: [
                        f32::from_bits(0x3D2CC000),
                        f32::from_bits(0x3F7FA000),
                        f32::from_bits(0xBD03E000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4B3000),
                        f32::from_bits(0xBD596000),
                        f32::from_bits(0xBF1B1E00),
                    ],
                },
            ],
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0xC177E0BF),
                        f32::from_bits(0x3ED9476C),
                        f32::from_bits(0x4183F7E8),
                    ],
                    delta: f32::from_bits(0xBCEA8CC0),
                    v0: [
                        f32::from_bits(0xC163063C),
                        f32::from_bits(0x3E9F624B),
                        f32::from_bits(0x4144C549),
                    ],
                    normal: [
                        f32::from_bits(0x3CC98000),
                        f32::from_bits(0x3F7FDC00),
                        f32::from_bits(0xBC9E0000),
                    ],
                    forward: [
                        f32::from_bits(0x3F495200),
                        f32::from_bits(0xBD000000),
                        f32::from_bits(0xBF1DEA00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC182FD81),
                        f32::from_bits(0x3ED952E6),
                        f32::from_bits(0x4176063F),
                    ],
                    delta: f32::from_bits(0xBCE7D460),
                    v0: [
                        f32::from_bits(0xC163063C),
                        f32::from_bits(0x3E9F624B),
                        f32::from_bits(0x4144C549),
                    ],
                    normal: [
                        f32::from_bits(0x3CC98000),
                        f32::from_bits(0x3F7FDC00),
                        f32::from_bits(0xBC9E0000),
                    ],
                    forward: [
                        f32::from_bits(0x3F495200),
                        f32::from_bits(0xBD000000),
                        f32::from_bits(0xBF1DEA00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC1909E8E),
                        f32::from_bits(0x3EFC78AD),
                        f32::from_bits(0x4185BE08),
                    ],
                    delta: f32::from_bits(0xBD9FF23C),
                    v0: [
                        f32::from_bits(0xC18E8C50),
                        f32::from_bits(0x3EE94BFE),
                        f32::from_bits(0x41725246),
                    ],
                    normal: [
                        f32::from_bits(0x3CCD4000),
                        f32::from_bits(0x3F7FDC00),
                        f32::from_bits(0xBCA0C000),
                    ],
                    forward: [
                        f32::from_bits(0x3F495E00),
                        f32::from_bits(0xBD026000),
                        f32::from_bits(0xBF1DD800),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC189916D),
                        f32::from_bits(0x3EFC6994),
                        f32::from_bits(0x418EB2D1),
                    ],
                    delta: f32::from_bits(0xBDA0AED0),
                    v0: [
                        f32::from_bits(0xC18E8C50),
                        f32::from_bits(0x3EE94BFE),
                        f32::from_bits(0x41725246),
                    ],
                    normal: [
                        f32::from_bits(0x3CCD4000),
                        f32::from_bits(0x3F7FDC00),
                        f32::from_bits(0xBCA0C000),
                    ],
                    forward: [
                        f32::from_bits(0x3F495E00),
                        f32::from_bits(0xBD026000),
                        f32::from_bits(0xBF1DD800),
                    ],
                },
            ],
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0xC115225A),
                        f32::from_bits(0x3E1622B7),
                        f32::from_bits(0x411EE357),
                    ],
                    delta: f32::from_bits(0xBC8516A8),
                    v0: [
                        f32::from_bits(0xC0CB8D18),
                        f32::from_bits(0x3BF694FA),
                        f32::from_bits(0x40C50DFD),
                    ],
                    normal: [
                        f32::from_bits(0x3CC04000),
                        f32::from_bits(0x3F7FE000),
                        f32::from_bits(0xBC970000),
                    ],
                    forward: [
                        f32::from_bits(0x3F495400),
                        f32::from_bits(0xBCF48000),
                        f32::from_bits(0xBF1DEA00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC121DB3C),
                        f32::from_bits(0x3E14C577),
                        f32::from_bits(0x410D6EA8),
                    ],
                    delta: f32::from_bits(0xBC8189E8),
                    v0: [
                        f32::from_bits(0xC11365A0),
                        f32::from_bits(0x3BF694FA),
                        f32::from_bits(0x4021D9C5),
                    ],
                    normal: [
                        f32::from_bits(0x3CC04000),
                        f32::from_bits(0x3F7FE000),
                        f32::from_bits(0xBC970000),
                    ],
                    forward: [
                        f32::from_bits(0x3F495400),
                        f32::from_bits(0xBCF4C000),
                        f32::from_bits(0xBF1DEA00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC13F2E4D),
                        f32::from_bits(0x3E5C4661),
                        f32::from_bits(0x4122CD40),
                    ],
                    delta: f32::from_bits(0xBD688C0C),
                    v0: [
                        f32::from_bits(0xC15686CD),
                        f32::from_bits(0x3E2AF160),
                        f32::from_bits(0x40BA3C79),
                    ],
                    normal: [
                        f32::from_bits(0x3CC98000),
                        f32::from_bits(0x3F7FDC00),
                        f32::from_bits(0xBC9E0000),
                    ],
                    forward: [
                        f32::from_bits(0x3F495200),
                        f32::from_bits(0xBD000000),
                        f32::from_bits(0xBF1DEA00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC132756B),
                        f32::from_bits(0x3E5DD1C1),
                        f32::from_bits(0x413441F0),
                    ],
                    delta: f32::from_bits(0xBD6999EC),
                    v0: [
                        f32::from_bits(0xC128F3D1),
                        f32::from_bits(0x3E2AF160),
                        f32::from_bits(0x41173849),
                    ],
                    normal: [
                        f32::from_bits(0x3CC98000),
                        f32::from_bits(0x3F7FDC00),
                        f32::from_bits(0xBC9E0000),
                    ],
                    forward: [
                        f32::from_bits(0x3F495200),
                        f32::from_bits(0xBD000000),
                        f32::from_bits(0xBF1DEA00),
                    ],
                },
            ],
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0x404C8380),
                        f32::from_bits(0xBD67347A),
                        f32::from_bits(0x400D95DE),
                    ],
                    delta: f32::from_bits(0xBCEBC334),
                    v0: [
                        f32::from_bits(0x40936D83),
                        f32::from_bits(0xBD84BB5C),
                        f32::from_bits(0xC0126B1A),
                    ],
                    normal: [
                        f32::from_bits(0x3AE00000),
                        f32::from_bits(0x3F7FFC00),
                        f32::from_bits(0xBAAC0000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4BB600),
                        f32::from_bits(0xBB0E0000),
                        f32::from_bits(0xBF1B0600),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0x40115894),
                        f32::from_bits(0xBD6714A1),
                        f32::from_bits(0x3F83FF6E),
                    ],
                    delta: f32::from_bits(0xBCEBC342),
                    v0: [
                        f32::from_bits(0x40936D83),
                        f32::from_bits(0xBD84BB5C),
                        f32::from_bits(0xC0126B1A),
                    ],
                    normal: [
                        f32::from_bits(0x3AE00000),
                        f32::from_bits(0x3F7FFC00),
                        f32::from_bits(0xBAAC0000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4BB600),
                        f32::from_bits(0xBB0E0000),
                        f32::from_bits(0xBF1B0600),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0x3F1986E0),
                        f32::from_bits(0xBD541E30),
                        f32::from_bits(0x4015BA83),
                    ],
                    delta: f32::from_bits(0xBDA07FF8),
                    v0: [
                        f32::from_bits(0x3F6F3808),
                        f32::from_bits(0xBD60611E),
                        f32::from_bits(0x3F01D232),
                    ],
                    normal: [
                        f32::from_bits(0x3AE00000),
                        f32::from_bits(0x3F7FFC00),
                        f32::from_bits(0xBAAC0000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4BB600),
                        f32::from_bits(0xBB0E0000),
                        f32::from_bits(0xBF1B0600),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0x3FC31948),
                        f32::from_bits(0xBD543E08),
                        f32::from_bits(0x406150AA),
                    ],
                    delta: f32::from_bits(0xBDA07FF4),
                    v0: [
                        f32::from_bits(0x3F6F3808),
                        f32::from_bits(0xBD60611E),
                        f32::from_bits(0x3F01D232),
                    ],
                    normal: [
                        f32::from_bits(0x3AE00000),
                        f32::from_bits(0x3F7FFC00),
                        f32::from_bits(0xBAAC0000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4BB600),
                        f32::from_bits(0xBB0E0000),
                        f32::from_bits(0xBF1B0600),
                    ],
                },
            ],
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0x41501117),
                        f32::from_bits(0xBD590B10),
                        f32::from_bits(0xC0D3E036),
                    ],
                    delta: f32::from_bits(0xBCA7CE40),
                    v0: [
                        f32::from_bits(0x417B72CA),
                        f32::from_bits(0xBCE81ED8),
                        f32::from_bits(0xC128D256),
                    ],
                    normal: [
                        f32::from_bits(0xBB900000),
                        f32::from_bits(0x3F7FFC00),
                        f32::from_bits(0x3B540000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4E5E00),
                        f32::from_bits(0x3BB30000),
                        f32::from_bits(0xBF177600),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0x4144267C),
                        f32::from_bits(0xBD552BF8),
                        f32::from_bits(0xC0FD97D4),
                    ],
                    delta: f32::from_bits(0xBCA15B10),
                    v0: [
                        f32::from_bits(0x417B72CA),
                        f32::from_bits(0xBCE81ED8),
                        f32::from_bits(0xC128D256),
                    ],
                    normal: [
                        f32::from_bits(0xBB900000),
                        f32::from_bits(0x3F7FFC00),
                        f32::from_bits(0x3B540000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4E5E00),
                        f32::from_bits(0x3BB30000),
                        f32::from_bits(0xBF177600),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0x4126239B),
                        f32::from_bits(0xBD7E5257),
                        f32::from_bits(0xC0DB4D6E),
                    ],
                    delta: f32::from_bits(0xBD5D2FA7),
                    v0: [
                        f32::from_bits(0x41142B13),
                        f32::from_bits(0xBD5B9723),
                        f32::from_bits(0xC1389E51),
                    ],
                    normal: [
                        f32::from_bits(0xBB700000),
                        f32::from_bits(0x3F7FFC00),
                        f32::from_bits(0x3B300000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4E1000),
                        f32::from_bits(0x3B950000),
                        f32::from_bits(0xBF17E000),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0x41320E36),
                        f32::from_bits(0xBD80F39A),
                        f32::from_bits(0xC0B195CF),
                    ],
                    delta: f32::from_bits(0xBD601F04),
                    v0: [
                        f32::from_bits(0x413FEB26),
                        f32::from_bits(0xBD5B9723),
                        f32::from_bits(0xC0FA432C),
                    ],
                    normal: [
                        f32::from_bits(0xBB720000),
                        f32::from_bits(0x3F7FFC00),
                        f32::from_bits(0x3B320000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4E1200),
                        f32::from_bits(0x3B960000),
                        f32::from_bits(0xBF17DE00),
                    ],
                },
            ],
        ],
    ),
    (
        "inputlive2",
        [
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0xC29EC406),
                        f32::from_bits(0x40F01216),
                        f32::from_bits(0x4281B7D6),
                    ],
                    delta: f32::from_bits(0xB7C40000),
                    v0: [
                        f32::from_bits(0xC2A1172E),
                        f32::from_bits(0x40EC572E),
                        f32::from_bits(0x4276C1FF),
                    ],
                    normal: [
                        f32::from_bits(0x3DD14000),
                        f32::from_bits(0x3F7DF200),
                        f32::from_bits(0xBD977000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4DB800),
                        f32::from_bits(0xBE013000),
                        f32::from_bits(0xBF14E200),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC2A08640),
                        f32::from_bits(0x40F01217),
                        f32::from_bits(0x427E9378),
                    ],
                    delta: f32::from_bits(0xB7C40000),
                    v0: [
                        f32::from_bits(0xC2A1172E),
                        f32::from_bits(0x40EC572E),
                        f32::from_bits(0x4276C1FF),
                    ],
                    normal: [
                        f32::from_bits(0x3DD14000),
                        f32::from_bits(0x3F7DF200),
                        f32::from_bits(0xBD977000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4DB800),
                        f32::from_bits(0xBE013000),
                        f32::from_bits(0xBF14E200),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC2A3EFD6),
                        f32::from_bits(0x40F8A440),
                        f32::from_bits(0x4281C1F7),
                    ],
                    delta: f32::from_bits(0xB8520000),
                    v0: [
                        f32::from_bits(0xC2A1172E),
                        f32::from_bits(0x40EC572E),
                        f32::from_bits(0x4276C1FF),
                    ],
                    normal: [
                        f32::from_bits(0x3DD14000),
                        f32::from_bits(0x3F7DF200),
                        f32::from_bits(0xBD977000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4DB800),
                        f32::from_bits(0xBE013000),
                        f32::from_bits(0xBF14E200),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC2A22D9C),
                        f32::from_bits(0x40F8A43F),
                        f32::from_bits(0x42843011),
                    ],
                    delta: f32::from_bits(0xB8520000),
                    v0: [
                        f32::from_bits(0xC2A1172E),
                        f32::from_bits(0x40EC572E),
                        f32::from_bits(0x4276C1FF),
                    ],
                    normal: [
                        f32::from_bits(0x3DD14000),
                        f32::from_bits(0x3F7DF200),
                        f32::from_bits(0xBD977000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4DB800),
                        f32::from_bits(0xBE013000),
                        f32::from_bits(0xBF14E200),
                    ],
                },
            ],
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0xC23E6CE8),
                        f32::from_bits(0x4032A7D2),
                        f32::from_bits(0x421C6747),
                    ],
                    delta: f32::from_bits(0xBD0C8E80),
                    v0: [
                        f32::from_bits(0xC23CCAC8),
                        f32::from_bits(0x402AA9CB),
                        f32::from_bits(0x4215895E),
                    ],
                    normal: [
                        f32::from_bits(0x3D993000),
                        f32::from_bits(0x3F7EE400),
                        f32::from_bits(0xBD5F2000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4E3C00),
                        f32::from_bits(0xBDBD8000),
                        f32::from_bits(0xBF15CA00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC241B043),
                        f32::from_bits(0x40327C32),
                        f32::from_bits(0x4217BADE),
                    ],
                    delta: f32::from_bits(0xBCFC0100),
                    v0: [
                        f32::from_bits(0xC247A894),
                        f32::from_bits(0x402AA9CB),
                        f32::from_bits(0x42069CD9),
                    ],
                    normal: [
                        f32::from_bits(0x3D994000),
                        f32::from_bits(0x3F7EE400),
                        f32::from_bits(0xBD5F2000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4E3C00),
                        f32::from_bits(0xBDBD9000),
                        f32::from_bits(0xBF15CA00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC248F1E6),
                        f32::from_bits(0x403FAB1D),
                        f32::from_bits(0x421CCA80),
                    ],
                    delta: f32::from_bits(0xBDA67820),
                    v0: [
                        f32::from_bits(0xC247A894),
                        f32::from_bits(0x402AA9CB),
                        f32::from_bits(0x42069CD9),
                    ],
                    normal: [
                        f32::from_bits(0x3D994000),
                        f32::from_bits(0x3F7EE400),
                        f32::from_bits(0xBD5F2000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4E3C00),
                        f32::from_bits(0xBDBD9000),
                        f32::from_bits(0xBF15CA00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC245AE8B),
                        f32::from_bits(0x403FD59A),
                        f32::from_bits(0x422176EA),
                    ],
                    delta: f32::from_bits(0xBDADE380),
                    v0: [
                        f32::from_bits(0xC23CCAC8),
                        f32::from_bits(0x402AA9CB),
                        f32::from_bits(0x4215895E),
                    ],
                    normal: [
                        f32::from_bits(0x3D993000),
                        f32::from_bits(0x3F7EE400),
                        f32::from_bits(0xBD5F2000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4E3C00),
                        f32::from_bits(0xBDBD8000),
                        f32::from_bits(0xBF15CA00),
                    ],
                },
            ],
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0xC21C9F40),
                        f32::from_bits(0x3FFC03A8),
                        f32::from_bits(0x4207A092),
                    ],
                    delta: f32::from_bits(0xBD147BC0),
                    v0: [
                        f32::from_bits(0xC21F2C1D),
                        f32::from_bits(0x3FF5AE73),
                        f32::from_bits(0x41FF67F4),
                    ],
                    normal: [
                        f32::from_bits(0x3D708000),
                        f32::from_bits(0x3F7F4E00),
                        f32::from_bits(0xBD330000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4CCA00),
                        f32::from_bits(0xBD95F000),
                        f32::from_bits(0xBF187000),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC21FFE03),
                        f32::from_bits(0x3FFC724B),
                        f32::from_bits(0x42036896),
                    ],
                    delta: f32::from_bits(0xBD0A4920),
                    v0: [
                        f32::from_bits(0xC21F2C1D),
                        f32::from_bits(0x3FF5AE73),
                        f32::from_bits(0x41FF67F4),
                    ],
                    normal: [
                        f32::from_bits(0x3D708000),
                        f32::from_bits(0x3F7F4E00),
                        f32::from_bits(0xBD330000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4CCA00),
                        f32::from_bits(0xBD95F000),
                        f32::from_bits(0xBF187000),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC2270D88),
                        f32::from_bits(0x4008D9DA),
                        f32::from_bits(0x42090CC0),
                    ],
                    delta: f32::from_bits(0xBDBAF340),
                    v0: [
                        f32::from_bits(0xC21F2C1D),
                        f32::from_bits(0x3FF5AE73),
                        f32::from_bits(0x41FF67F4),
                    ],
                    normal: [
                        f32::from_bits(0x3D708000),
                        f32::from_bits(0x3F7F4E00),
                        f32::from_bits(0xBD330000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4CCA00),
                        f32::from_bits(0xBD95F000),
                        f32::from_bits(0xBF187000),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC223AEC5),
                        f32::from_bits(0x4008A288),
                        f32::from_bits(0x420D44BB),
                    ],
                    delta: f32::from_bits(0xBDC00C80),
                    v0: [
                        f32::from_bits(0xC21F2C1D),
                        f32::from_bits(0x3FF5AE73),
                        f32::from_bits(0x41FF67F4),
                    ],
                    normal: [
                        f32::from_bits(0x3D708000),
                        f32::from_bits(0x3F7F4E00),
                        f32::from_bits(0xBD330000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4CCA00),
                        f32::from_bits(0xBD95F000),
                        f32::from_bits(0xBF187000),
                    ],
                },
            ],
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0xC1D30C60),
                        f32::from_bits(0x3F78919A),
                        f32::from_bits(0x41B791F8),
                    ],
                    delta: f32::from_bits(0xBD20C8E0),
                    v0: [
                        f32::from_bits(0xC1C8E55F),
                        f32::from_bits(0x3F58FE7A),
                        f32::from_bits(0x41A64C40),
                    ],
                    normal: [
                        f32::from_bits(0x3D2CC000),
                        f32::from_bits(0x3F7FA000),
                        f32::from_bits(0xBD03E000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4B3000),
                        f32::from_bits(0xBD596000),
                        f32::from_bits(0xBF1B1E00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC1DA0012),
                        f32::from_bits(0x3F78A276),
                        f32::from_bits(0x41AE8919),
                    ],
                    delta: f32::from_bits(0xBCF298C0),
                    v0: [
                        f32::from_bits(0xC1DF4CDF),
                        f32::from_bits(0x3F58FE7A),
                        f32::from_bits(0x4188F365),
                    ],
                    normal: [
                        f32::from_bits(0x3D2CC000),
                        f32::from_bits(0x3F7FA000),
                        f32::from_bits(0xBD03E000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4B3000),
                        f32::from_bits(0xBD596000),
                        f32::from_bits(0xBF1B1E00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC1E7BC21),
                        f32::from_bits(0x3F8B108A),
                        f32::from_bits(0x41B917D5),
                    ],
                    delta: f32::from_bits(0xBD9FBB80),
                    v0: [
                        f32::from_bits(0xC1DF4CDF),
                        f32::from_bits(0x3F58FE7A),
                        f32::from_bits(0x4188F365),
                    ],
                    normal: [
                        f32::from_bits(0x3D2CC000),
                        f32::from_bits(0x3F7FA000),
                        f32::from_bits(0xBD03E000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4B3000),
                        f32::from_bits(0xBD596000),
                        f32::from_bits(0xBF1B1E00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC1E0C86F),
                        f32::from_bits(0x3F8B081C),
                        f32::from_bits(0x41C220B4),
                    ],
                    delta: f32::from_bits(0xBDB379C0),
                    v0: [
                        f32::from_bits(0xC1C8E55F),
                        f32::from_bits(0x3F58FE7A),
                        f32::from_bits(0x41A64C40),
                    ],
                    normal: [
                        f32::from_bits(0x3D2CC000),
                        f32::from_bits(0x3F7FA000),
                        f32::from_bits(0xBD03E000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4B3000),
                        f32::from_bits(0xBD596000),
                        f32::from_bits(0xBF1B1E00),
                    ],
                },
            ],
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0xC1882B6E),
                        f32::from_bits(0x3EF41C18),
                        f32::from_bits(0x4189E66E),
                    ],
                    delta: f32::from_bits(0xBCB90160),
                    v0: [
                        f32::from_bits(0xC18E8C50),
                        f32::from_bits(0x3EE94BFE),
                        f32::from_bits(0x41725246),
                    ],
                    normal: [
                        f32::from_bits(0x3CCD4000),
                        f32::from_bits(0x3F7FDC00),
                        f32::from_bits(0xBCA0C000),
                    ],
                    forward: [
                        f32::from_bits(0x3F495E00),
                        f32::from_bits(0xBD026000),
                        f32::from_bits(0xBF1DD800),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC18FC746),
                        f32::from_bits(0x3EF4A3ED),
                        f32::from_bits(0x41809B92),
                    ],
                    delta: f32::from_bits(0xBCB09E50),
                    v0: [
                        f32::from_bits(0xC18E8C50),
                        f32::from_bits(0x3EE94BFE),
                        f32::from_bits(0x41725246),
                    ],
                    normal: [
                        f32::from_bits(0x3CCD4000),
                        f32::from_bits(0x3F7FDC00),
                        f32::from_bits(0xBCA0C000),
                    ],
                    forward: [
                        f32::from_bits(0x3F495E00),
                        f32::from_bits(0xBD026000),
                        f32::from_bits(0xBF1DD800),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC19D2142),
                        f32::from_bits(0x3F0BE9D1),
                        f32::from_bits(0x418B8A44),
                    ],
                    delta: f32::from_bits(0xBD90C398),
                    v0: [
                        f32::from_bits(0xC18E8C50),
                        f32::from_bits(0x3EE94BFE),
                        f32::from_bits(0x41725246),
                    ],
                    normal: [
                        f32::from_bits(0x3CCD4000),
                        f32::from_bits(0x3F7FDC00),
                        f32::from_bits(0xBCA0C000),
                    ],
                    forward: [
                        f32::from_bits(0x3F495E00),
                        f32::from_bits(0xBD026000),
                        f32::from_bits(0xBF1DD800),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC195856A),
                        f32::from_bits(0x3F0BA5E7),
                        f32::from_bits(0x4194D520),
                    ],
                    delta: f32::from_bits(0xBD92DC58),
                    v0: [
                        f32::from_bits(0xC18E8C50),
                        f32::from_bits(0x3EE94BFE),
                        f32::from_bits(0x41725246),
                    ],
                    normal: [
                        f32::from_bits(0x3CCD4000),
                        f32::from_bits(0x3F7FDC00),
                        f32::from_bits(0xBCA0C000),
                    ],
                    forward: [
                        f32::from_bits(0x3F495E00),
                        f32::from_bits(0xBD026000),
                        f32::from_bits(0xBF1DD800),
                    ],
                },
            ],
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0xC0E3CB7B),
                        f32::from_bits(0x3D97B899),
                        f32::from_bits(0x410CD2B8),
                    ],
                    delta: f32::from_bits(0xBC896FBC),
                    v0: [
                        f32::from_bits(0xC0CB8D18),
                        f32::from_bits(0x3BF694FA),
                        f32::from_bits(0x40C50DFD),
                    ],
                    normal: [
                        f32::from_bits(0x3CC04000),
                        f32::from_bits(0x3F7FE000),
                        f32::from_bits(0xBC970000),
                    ],
                    forward: [
                        f32::from_bits(0x3F495400),
                        f32::from_bits(0xBCF48000),
                        f32::from_bits(0xBF1DEA00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC0FDFF3C),
                        f32::from_bits(0x3D8FA178),
                        f32::from_bits(0x40F16DC6),
                    ],
                    delta: f32::from_bits(0xBC99E640),
                    v0: [
                        f32::from_bits(0xC0CB8D18),
                        f32::from_bits(0x3BF694FA),
                        f32::from_bits(0x40C50DFD),
                    ],
                    normal: [
                        f32::from_bits(0x3CC04000),
                        f32::from_bits(0x3F7FE000),
                        f32::from_bits(0xBC970000),
                    ],
                    forward: [
                        f32::from_bits(0x3F495400),
                        f32::from_bits(0xBCF48000),
                        f32::from_bits(0xBF1DEA00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC11B6E00),
                        f32::from_bits(0x3E088C19),
                        f32::from_bits(0x410B3C31),
                    ],
                    delta: f32::from_bits(0xBD72691C),
                    v0: [
                        f32::from_bits(0xC11365A0),
                        f32::from_bits(0x3BF694FA),
                        f32::from_bits(0x4021D9C5),
                    ],
                    normal: [
                        f32::from_bits(0x3CC04000),
                        f32::from_bits(0x3F7FE000),
                        f32::from_bits(0xBC970000),
                    ],
                    forward: [
                        f32::from_bits(0x3F495400),
                        f32::from_bits(0xBCF4C000),
                        f32::from_bits(0xBF1DEA00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC10E541F),
                        f32::from_bits(0x3E0C7BDA),
                        f32::from_bits(0x411F5806),
                    ],
                    delta: f32::from_bits(0xBD6A9D18),
                    v0: [
                        f32::from_bits(0xC0CB8D18),
                        f32::from_bits(0x3BF694FA),
                        f32::from_bits(0x40C50DFD),
                    ],
                    normal: [
                        f32::from_bits(0x3CC04000),
                        f32::from_bits(0x3F7FE000),
                        f32::from_bits(0xBC970000),
                    ],
                    forward: [
                        f32::from_bits(0x3F495400),
                        f32::from_bits(0xBCF48000),
                        f32::from_bits(0xBF1DEA00),
                    ],
                },
            ],
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0x40D684B9),
                        f32::from_bits(0xBD87F26D),
                        f32::from_bits(0xBF23B4D7),
                    ],
                    delta: f32::from_bits(0xBCF823D4),
                    v0: [
                        f32::from_bits(0x41047A03),
                        f32::from_bits(0xBD994690),
                        f32::from_bits(0xC0A2A562),
                    ],
                    normal: [
                        f32::from_bits(0x3AE40000),
                        f32::from_bits(0x3F7FFC00),
                        f32::from_bits(0xBAA80000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4BB600),
                        f32::from_bits(0xBB0E0000),
                        f32::from_bits(0xBF1B0600),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0x40BABA46),
                        f32::from_bits(0xBD87D174),
                        f32::from_bits(0xBFE270F5),
                    ],
                    delta: f32::from_bits(0xBCF7C530),
                    v0: [
                        f32::from_bits(0x41047A03),
                        f32::from_bits(0xBD994690),
                        f32::from_bits(0xC0A2A562),
                    ],
                    normal: [
                        f32::from_bits(0x3AE40000),
                        f32::from_bits(0x3F7FFC00),
                        f32::from_bits(0xBAA80000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4BB600),
                        f32::from_bits(0xBB0E0000),
                        f32::from_bits(0xBF1B0600),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0x40824334),
                        f32::from_bits(0xBD7B8CEC),
                        f32::from_bits(0xBED32C4E),
                    ],
                    delta: f32::from_bits(0xBDA8580E),
                    v0: [
                        f32::from_bits(0x40936D83),
                        f32::from_bits(0xBD84BB5C),
                        f32::from_bits(0xC0126B1A),
                    ],
                    normal: [
                        f32::from_bits(0x3AE00000),
                        f32::from_bits(0x3F7FFC00),
                        f32::from_bits(0xBAAC0000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4BB600),
                        f32::from_bits(0xBB0E0000),
                        f32::from_bits(0xBF1B0600),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0x409E0DA7),
                        f32::from_bits(0xBD7B8EFA),
                        f32::from_bits(0x3F3796EE),
                    ],
                    delta: f32::from_bits(0xBDA84FC5),
                    v0: [
                        f32::from_bits(0x40936D83),
                        f32::from_bits(0xBD84BB5C),
                        f32::from_bits(0xC0126B1A),
                    ],
                    normal: [
                        f32::from_bits(0x3AE00000),
                        f32::from_bits(0x3F7FFC00),
                        f32::from_bits(0xBAAC0000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4BB600),
                        f32::from_bits(0xBB0E0000),
                        f32::from_bits(0xBF1B0600),
                    ],
                },
            ],
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0x4164FCF1),
                        f32::from_bits(0xBD37A2C0),
                        f32::from_bits(0xC0EBA170),
                    ],
                    delta: f32::from_bits(0xBCAE7360),
                    v0: [
                        f32::from_bits(0x417B72CA),
                        f32::from_bits(0xBCE81ED8),
                        f32::from_bits(0xC128D256),
                    ],
                    normal: [
                        f32::from_bits(0xBB900000),
                        f32::from_bits(0x3F7FFC00),
                        f32::from_bits(0x3B540000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4E5E00),
                        f32::from_bits(0x3BB30000),
                        f32::from_bits(0xBF177600),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0x4158D5D3),
                        f32::from_bits(0xBD342A63),
                        f32::from_bits(0xC10A82CE),
                    ],
                    delta: f32::from_bits(0xBCA8CD66),
                    v0: [
                        f32::from_bits(0x417B72CA),
                        f32::from_bits(0xBCE81ED8),
                        f32::from_bits(0xC128D256),
                    ],
                    normal: [
                        f32::from_bits(0xBB900000),
                        f32::from_bits(0x3F7FFC00),
                        f32::from_bits(0x3B540000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4E5E00),
                        f32::from_bits(0x3BB30000),
                        f32::from_bits(0xBF177600),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0x413B8ADE),
                        f32::from_bits(0xBD625EB3),
                        f32::from_bits(0xC0F29E93),
                    ],
                    delta: f32::from_bits(0xBD6441E3),
                    v0: [
                        f32::from_bits(0x413FEB26),
                        f32::from_bits(0xBD5B9723),
                        f32::from_bits(0xC0FA432C),
                    ],
                    normal: [
                        f32::from_bits(0xBB720000),
                        f32::from_bits(0x3F7FFC00),
                        f32::from_bits(0x3B320000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4E1200),
                        f32::from_bits(0x3B960000),
                        f32::from_bits(0xBF17DE00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0x4147B1FC),
                        f32::from_bits(0xBD65447A),
                        f32::from_bits(0xC0C93A68),
                    ],
                    delta: f32::from_bits(0xBD66824A),
                    v0: [
                        f32::from_bits(0x413FEB26),
                        f32::from_bits(0xBD5B9723),
                        f32::from_bits(0xC0FA432C),
                    ],
                    normal: [
                        f32::from_bits(0xBB720000),
                        f32::from_bits(0x3F7FFC00),
                        f32::from_bits(0x3B320000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4E1200),
                        f32::from_bits(0x3B960000),
                        f32::from_bits(0xBF17DE00),
                    ],
                },
            ],
        ],
    ),
    (
        "pause",
        [
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0xC29F6691),
                        f32::from_bits(0x40F1A9FF),
                        f32::from_bits(0x42822D4C),
                    ],
                    delta: f32::from_bits(0x3A84A000),
                    v0: [
                        f32::from_bits(0xC2A1172E),
                        f32::from_bits(0x40EC572E),
                        f32::from_bits(0x4276C1FF),
                    ],
                    normal: [
                        f32::from_bits(0x3DD14000),
                        f32::from_bits(0x3F7DF200),
                        f32::from_bits(0xBD977000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4DB800),
                        f32::from_bits(0xBE013000),
                        f32::from_bits(0xBF14E200),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC2A128CB),
                        f32::from_bits(0x40F1A9FF),
                        f32::from_bits(0x427F7E64),
                    ],
                    delta: f32::from_bits(0x3A849000),
                    v0: [
                        f32::from_bits(0xC2A1172E),
                        f32::from_bits(0x40EC572E),
                        f32::from_bits(0x4276C1FF),
                    ],
                    normal: [
                        f32::from_bits(0x3DD14000),
                        f32::from_bits(0x3F7DF200),
                        f32::from_bits(0xBD977000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4DB800),
                        f32::from_bits(0xBE013000),
                        f32::from_bits(0xBF14E200),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC2A49261),
                        f32::from_bits(0x40FA3C28),
                        f32::from_bits(0x4282376D),
                    ],
                    delta: f32::from_bits(0x3A811000),
                    v0: [
                        f32::from_bits(0xC2A1172E),
                        f32::from_bits(0x40EC572E),
                        f32::from_bits(0x4276C1FF),
                    ],
                    normal: [
                        f32::from_bits(0x3DD14000),
                        f32::from_bits(0x3F7DF200),
                        f32::from_bits(0xBD977000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4DB800),
                        f32::from_bits(0xBE013000),
                        f32::from_bits(0xBF14E200),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC2A2D027),
                        f32::from_bits(0x40FA3C27),
                        f32::from_bits(0x4284A587),
                    ],
                    delta: f32::from_bits(0x3A811000),
                    v0: [
                        f32::from_bits(0xC2A1172E),
                        f32::from_bits(0x40EC572E),
                        f32::from_bits(0x4276C1FF),
                    ],
                    normal: [
                        f32::from_bits(0x3DD14000),
                        f32::from_bits(0x3F7DF200),
                        f32::from_bits(0xBD977000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4DB800),
                        f32::from_bits(0xBE013000),
                        f32::from_bits(0xBF14E200),
                    ],
                },
            ],
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0xC28EFBBC),
                        f32::from_bits(0x40BBBCC1),
                        f32::from_bits(0x4253947C),
                    ],
                    delta: f32::from_bits(0x395E0000),
                    v0: [
                        f32::from_bits(0xC2904E71),
                        f32::from_bits(0x40B717E9),
                        f32::from_bits(0x4247816A),
                    ],
                    normal: [
                        f32::from_bits(0x3DBF5000),
                        f32::from_bits(0x3F7E4400),
                        f32::from_bits(0xBD8BC000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4D5400),
                        f32::from_bits(0xBDECE000),
                        f32::from_bits(0xBF15FA00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC290AA08),
                        f32::from_bits(0x40BBBCB5),
                        f32::from_bits(0x424EFA47),
                    ],
                    delta: f32::from_bits(0x395E8000),
                    v0: [
                        f32::from_bits(0xC2904E71),
                        f32::from_bits(0x40B717E9),
                        f32::from_bits(0x4247816A),
                    ],
                    normal: [
                        f32::from_bits(0x3DBF5000),
                        f32::from_bits(0x3F7E4400),
                        f32::from_bits(0xBD8BC000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4D5400),
                        f32::from_bits(0xBDECE000),
                        f32::from_bits(0xBF15FA00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC2943C64),
                        f32::from_bits(0x40C3FA2D),
                        f32::from_bits(0x42543204),
                    ],
                    delta: f32::from_bits(0x39428000),
                    v0: [
                        f32::from_bits(0xC2904E71),
                        f32::from_bits(0x40B717E9),
                        f32::from_bits(0x4247816A),
                    ],
                    normal: [
                        f32::from_bits(0x3DBF5000),
                        f32::from_bits(0x3F7E4400),
                        f32::from_bits(0xBD8BC000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4D5400),
                        f32::from_bits(0xBDECE000),
                        f32::from_bits(0xBF15FA00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC2928E18),
                        f32::from_bits(0x40C3FA3A),
                        f32::from_bits(0x4258CC39),
                    ],
                    delta: f32::from_bits(0x39430000),
                    v0: [
                        f32::from_bits(0xC2904E71),
                        f32::from_bits(0x40B717E9),
                        f32::from_bits(0x4247816A),
                    ],
                    normal: [
                        f32::from_bits(0x3DBF5000),
                        f32::from_bits(0x3F7E4400),
                        f32::from_bits(0xBD8BC000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4D5400),
                        f32::from_bits(0xBDECE000),
                        f32::from_bits(0xBF15FA00),
                    ],
                },
            ],
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0xC265E630),
                        f32::from_bits(0x4088C90F),
                        f32::from_bits(0x424393F3),
                    ],
                    delta: f32::from_bits(0x3A614000),
                    v0: [
                        f32::from_bits(0xC2694D85),
                        f32::from_bits(0x4083DEC8),
                        f32::from_bits(0x4235F712),
                    ],
                    normal: [
                        f32::from_bits(0x3DBF3000),
                        f32::from_bits(0x3F7E4600),
                        f32::from_bits(0xBD8BA000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4D5400),
                        f32::from_bits(0xBDECC000),
                        f32::from_bits(0xBF15FC00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC2697021),
                        f32::from_bits(0x4088C934),
                        f32::from_bits(0x423EBBB7),
                    ],
                    delta: f32::from_bits(0x3A614000),
                    v0: [
                        f32::from_bits(0xC2694D85),
                        f32::from_bits(0x4083DEC8),
                        f32::from_bits(0x4235F712),
                    ],
                    normal: [
                        f32::from_bits(0x3DBF3000),
                        f32::from_bits(0x3F7E4600),
                        f32::from_bits(0xBD8BA000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4D5400),
                        f32::from_bits(0xBDECC000),
                        f32::from_bits(0xBF15FC00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC2703FFB),
                        f32::from_bits(0x4090A3C2),
                        f32::from_bits(0x4243B588),
                    ],
                    delta: f32::from_bits(0x3A5C0000),
                    v0: [
                        f32::from_bits(0xC2694D85),
                        f32::from_bits(0x4083DEC8),
                        f32::from_bits(0x4235F712),
                    ],
                    normal: [
                        f32::from_bits(0x3DBF3000),
                        f32::from_bits(0x3F7E4600),
                        f32::from_bits(0xBD8BA000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4D5400),
                        f32::from_bits(0xBDECC000),
                        f32::from_bits(0xBF15FC00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC26CB60A),
                        f32::from_bits(0x4090A39D),
                        f32::from_bits(0x42488DC4),
                    ],
                    delta: f32::from_bits(0x3A5C0000),
                    v0: [
                        f32::from_bits(0xC2694D85),
                        f32::from_bits(0x4083DEC8),
                        f32::from_bits(0x4235F712),
                    ],
                    normal: [
                        f32::from_bits(0x3DBF3000),
                        f32::from_bits(0x3F7E4600),
                        f32::from_bits(0xBD8BA000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4D5400),
                        f32::from_bits(0xBDECC000),
                        f32::from_bits(0xBF15FC00),
                    ],
                },
            ],
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0xC24529CB),
                        f32::from_bits(0x403251FF),
                        f32::from_bits(0x4212C9D0),
                    ],
                    delta: f32::from_bits(0x3A26B000),
                    v0: [
                        f32::from_bits(0xC247A894),
                        f32::from_bits(0x402AA9CB),
                        f32::from_bits(0x42069CD9),
                    ],
                    normal: [
                        f32::from_bits(0x3D994000),
                        f32::from_bits(0x3F7EE400),
                        f32::from_bits(0xBD5F2000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4E3C00),
                        f32::from_bits(0xBDBD9000),
                        f32::from_bits(0xBF15CA00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC2488340),
                        f32::from_bits(0x40324FA5),
                        f32::from_bits(0x420E2D44),
                    ],
                    delta: f32::from_bits(0x3A26C000),
                    v0: [
                        f32::from_bits(0xC247A894),
                        f32::from_bits(0x402AA9CB),
                        f32::from_bits(0x42069CD9),
                    ],
                    normal: [
                        f32::from_bits(0x3D994000),
                        f32::from_bits(0x3F7EE400),
                        f32::from_bits(0xBD5F2000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4E3C00),
                        f32::from_bits(0xBDBD9000),
                        f32::from_bits(0xBF15CA00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC24F82AF),
                        f32::from_bits(0x403F2C9E),
                        f32::from_bits(0x42134265),
                    ],
                    delta: f32::from_bits(0x3A22A000),
                    v0: [
                        f32::from_bits(0xC247A894),
                        f32::from_bits(0x402AA9CB),
                        f32::from_bits(0x42069CD9),
                    ],
                    normal: [
                        f32::from_bits(0x3D994000),
                        f32::from_bits(0x3F7EE400),
                        f32::from_bits(0xBD5F2000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4E3C00),
                        f32::from_bits(0xBDBD9000),
                        f32::from_bits(0xBF15CA00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC24C293A),
                        f32::from_bits(0x403F2EF8),
                        f32::from_bits(0x4217DEF1),
                    ],
                    delta: f32::from_bits(0x3A229000),
                    v0: [
                        f32::from_bits(0xC247A894),
                        f32::from_bits(0x402AA9CB),
                        f32::from_bits(0x42069CD9),
                    ],
                    normal: [
                        f32::from_bits(0x3D994000),
                        f32::from_bits(0x3F7EE400),
                        f32::from_bits(0xBD5F2000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4E3C00),
                        f32::from_bits(0xBDBD9000),
                        f32::from_bits(0xBF15CA00),
                    ],
                },
            ],
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0xC20CD3D7),
                        f32::from_bits(0x3FD67743),
                        f32::from_bits(0x4201E1B9),
                    ],
                    delta: f32::from_bits(0x3A120000),
                    v0: [
                        f32::from_bits(0xC21067CE),
                        f32::from_bits(0x3FCA9642),
                        f32::from_bits(0x41E96A10),
                    ],
                    normal: [
                        f32::from_bits(0x3D6E8000),
                        f32::from_bits(0x3F7F4E00),
                        f32::from_bits(0xBD33E000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4CC600),
                        f32::from_bits(0xBD956000),
                        f32::from_bits(0xBF187A00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC2100D68),
                        f32::from_bits(0x3FD66388),
                        f32::from_bits(0x41FB1A29),
                    ],
                    delta: f32::from_bits(0x3A121800),
                    v0: [
                        f32::from_bits(0xC21067CE),
                        f32::from_bits(0x3FCA9642),
                        f32::from_bits(0x41E96A10),
                    ],
                    normal: [
                        f32::from_bits(0x3D6E8000),
                        f32::from_bits(0x3F7F4E00),
                        f32::from_bits(0xBD33E000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4CC600),
                        f32::from_bits(0xBD956000),
                        f32::from_bits(0xBF187A00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC2175128),
                        f32::from_bits(0x3FEB9583),
                        f32::from_bits(0x4202F5DF),
                    ],
                    delta: f32::from_bits(0x3A0DF800),
                    v0: [
                        f32::from_bits(0xC21067CE),
                        f32::from_bits(0x3FCA9642),
                        f32::from_bits(0x41E96A10),
                    ],
                    normal: [
                        f32::from_bits(0x3D6E8000),
                        f32::from_bits(0x3F7F4E00),
                        f32::from_bits(0xBD33E000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4CC600),
                        f32::from_bits(0xBD956000),
                        f32::from_bits(0xBF187A00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC2141798),
                        f32::from_bits(0x3FEBA942),
                        f32::from_bits(0x42074A84),
                    ],
                    delta: f32::from_bits(0x3A0E0000),
                    v0: [
                        f32::from_bits(0xC21067CE),
                        f32::from_bits(0x3FCA9642),
                        f32::from_bits(0x41E96A10),
                    ],
                    normal: [
                        f32::from_bits(0x3D6E8000),
                        f32::from_bits(0x3F7F4E00),
                        f32::from_bits(0xBD33E000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4CC600),
                        f32::from_bits(0xBD956000),
                        f32::from_bits(0xBF187A00),
                    ],
                },
            ],
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0xC1D9AA18),
                        f32::from_bits(0x3F6AB1B3),
                        f32::from_bits(0x41A17C98),
                    ],
                    delta: f32::from_bits(0x394AD000),
                    v0: [
                        f32::from_bits(0xC1DF4CDF),
                        f32::from_bits(0x3F58FE7A),
                        f32::from_bits(0x4188F365),
                    ],
                    normal: [
                        f32::from_bits(0x3D2CC000),
                        f32::from_bits(0x3F7FA000),
                        f32::from_bits(0xBD03E000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4B3000),
                        f32::from_bits(0xBD596000),
                        f32::from_bits(0xBF1B1E00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC1E0F3C6),
                        f32::from_bits(0x3F6AB1CE),
                        f32::from_bits(0x4197F0BE),
                    ],
                    delta: f32::from_bits(0x394AC000),
                    v0: [
                        f32::from_bits(0xC1DF4CDF),
                        f32::from_bits(0x3F58FE7A),
                        f32::from_bits(0x4188F365),
                    ],
                    normal: [
                        f32::from_bits(0x3D2CC000),
                        f32::from_bits(0x3F7FA000),
                        f32::from_bits(0xBD03E000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4B3000),
                        f32::from_bits(0xBD596000),
                        f32::from_bits(0xBF1B1E00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC1EEAB6F),
                        f32::from_bits(0x3F84057B),
                        f32::from_bits(0x41A2699C),
                    ],
                    delta: f32::from_bits(0x3941A000),
                    v0: [
                        f32::from_bits(0xC1DF4CDF),
                        f32::from_bits(0x3F58FE7A),
                        f32::from_bits(0x4188F365),
                    ],
                    normal: [
                        f32::from_bits(0x3D2CC000),
                        f32::from_bits(0x3F7FA000),
                        f32::from_bits(0xBD03E000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4B3000),
                        f32::from_bits(0xBD596000),
                        f32::from_bits(0xBF1B1E00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC1E761C1),
                        f32::from_bits(0x3F84056E),
                        f32::from_bits(0x41ABF576),
                    ],
                    delta: f32::from_bits(0x3941C000),
                    v0: [
                        f32::from_bits(0xC1DF4CDF),
                        f32::from_bits(0x3F58FE7A),
                        f32::from_bits(0x4188F365),
                    ],
                    normal: [
                        f32::from_bits(0x3D2CC000),
                        f32::from_bits(0x3F7FA000),
                        f32::from_bits(0xBD03E000),
                    ],
                    forward: [
                        f32::from_bits(0x3F4B3000),
                        f32::from_bits(0xBD596000),
                        f32::from_bits(0xBF1B1E00),
                    ],
                },
            ],
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0xC1536476),
                        f32::from_bits(0x3EB3D907),
                        f32::from_bits(0x4179DB0E),
                    ],
                    delta: f32::from_bits(0x38346000),
                    v0: [
                        f32::from_bits(0xC163063C),
                        f32::from_bits(0x3E9F624B),
                        f32::from_bits(0x4144C549),
                    ],
                    normal: [
                        f32::from_bits(0x3CC98000),
                        f32::from_bits(0x3F7FDC00),
                        f32::from_bits(0xBC9E0000),
                    ],
                    forward: [
                        f32::from_bits(0x3F495200),
                        f32::from_bits(0xBD000000),
                        f32::from_bits(0xBF1DEA00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC1617671),
                        f32::from_bits(0x3EB3DA04),
                        f32::from_bits(0x4167EAFD),
                    ],
                    delta: f32::from_bits(0x38348000),
                    v0: [
                        f32::from_bits(0xC163063C),
                        f32::from_bits(0x3E9F624B),
                        f32::from_bits(0x4144C549),
                    ],
                    normal: [
                        f32::from_bits(0x3CC98000),
                        f32::from_bits(0x3F7FDC00),
                        f32::from_bits(0xBC9E0000),
                    ],
                    forward: [
                        f32::from_bits(0x3F495200),
                        f32::from_bits(0xBD000000),
                        f32::from_bits(0xBF1DEA00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC17CC970),
                        f32::from_bits(0x3ED6982C),
                        f32::from_bits(0x417D59CF),
                    ],
                    delta: f32::from_bits(0x381D4000),
                    v0: [
                        f32::from_bits(0xC163063C),
                        f32::from_bits(0x3E9F624B),
                        f32::from_bits(0x4144C549),
                    ],
                    normal: [
                        f32::from_bits(0x3CC98000),
                        f32::from_bits(0x3F7FDC00),
                        f32::from_bits(0xBC9E0000),
                    ],
                    forward: [
                        f32::from_bits(0x3F495200),
                        f32::from_bits(0xBD000000),
                        f32::from_bits(0xBF1DEA00),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC16EB775),
                        f32::from_bits(0x3ED69730),
                        f32::from_bits(0x4187A4F0),
                    ],
                    delta: f32::from_bits(0x381D4000),
                    v0: [
                        f32::from_bits(0xC163063C),
                        f32::from_bits(0x3E9F624B),
                        f32::from_bits(0x4144C549),
                    ],
                    normal: [
                        f32::from_bits(0x3CC98000),
                        f32::from_bits(0x3F7FDC00),
                        f32::from_bits(0xBC9E0000),
                    ],
                    forward: [
                        f32::from_bits(0x3F495200),
                        f32::from_bits(0xBD000000),
                        f32::from_bits(0xBF1DEA00),
                    ],
                },
            ],
            [
                R600sWheel {
                    point: [
                        f32::from_bits(0xC09F8470),
                        f32::from_bits(0xBCF6DA2A),
                        f32::from_bits(0x4021F082),
                    ],
                    delta: f32::from_bits(0x377FB000),
                    v0: [
                        f32::from_bits(0xC0B20F8A),
                        f32::from_bits(0xBD374AB5),
                        f32::from_bits(0xBEB17D1E),
                    ],
                    normal: [
                        f32::from_bits(0x3C118000),
                        f32::from_bits(0x3F7FF800),
                        f32::from_bits(0xBBE10000),
                    ],
                    forward: [
                        f32::from_bits(0x3F490600),
                        f32::from_bits(0xBC380000),
                        f32::from_bits(0xBF1E7600),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC0BD41BC),
                        f32::from_bits(0xBCF58F3E),
                        f32::from_bits(0x3FACF802),
                    ],
                    delta: f32::from_bits(0x377F1000),
                    v0: [
                        f32::from_bits(0xC0B20F8A),
                        f32::from_bits(0xBD374AB5),
                        f32::from_bits(0xBEB17D1E),
                    ],
                    normal: [
                        f32::from_bits(0x3C118000),
                        f32::from_bits(0x3F7FF800),
                        f32::from_bits(0xBBE10000),
                    ],
                    forward: [
                        f32::from_bits(0x3F490600),
                        f32::from_bits(0xBC380000),
                        f32::from_bits(0xBF1E7600),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC0F38AC5),
                        f32::from_bits(0xBBBB5138),
                        f32::from_bits(0x402C1143),
                    ],
                    delta: f32::from_bits(0x37509000),
                    v0: [
                        f32::from_bits(0xC0B20F8A),
                        f32::from_bits(0xBD374AB5),
                        f32::from_bits(0xBEB17D1E),
                    ],
                    normal: [
                        f32::from_bits(0x3C118000),
                        f32::from_bits(0x3F7FF800),
                        f32::from_bits(0xBBE10000),
                    ],
                    forward: [
                        f32::from_bits(0x3F490600),
                        f32::from_bits(0xBC380000),
                        f32::from_bits(0xBF1E7600),
                    ],
                },
                R600sWheel {
                    point: [
                        f32::from_bits(0xC0D5CD78),
                        f32::from_bits(0xBBC07CF0),
                        f32::from_bits(0x407785C4),
                    ],
                    delta: f32::from_bits(0x37512000),
                    v0: [
                        f32::from_bits(0xC0B20F8A),
                        f32::from_bits(0xBD374AB5),
                        f32::from_bits(0xBEB17D1E),
                    ],
                    normal: [
                        f32::from_bits(0x3C118000),
                        f32::from_bits(0x3F7FF800),
                        f32::from_bits(0xBBE10000),
                    ],
                    forward: [
                        f32::from_bits(0x3F490600),
                        f32::from_bits(0xBC380000),
                        f32::from_bits(0xBF1E7600),
                    ],
                },
            ],
        ],
    ),
];

// ===========================================================================
// sub_4731F0 @ 0x004731F0 -- guarded write of the record word at +808+2*a2
// ===========================================================================
//
// 0x4731F0..0x47324D (93 B), 5 callers.  Disasm:
//   v6 = sub_4734F0(a1)                    ; cache hit -> dword_68A094[a1]
//   if (a2 != 0 && a2 != 1) return -1;     ; unsigned compare, record untouched
//   *(i16 *)(v6 + 0x328 + 2*a2) = a3;      ; 0x328 == 808
//   v5 = sub_4757B0(a1); sub_4C1A50();
//   return v5 != 0 ? -1 : 0;
//
// The sibling reader sub_473180 reads *(i32 *)(record + 806 + 2*a2) >> 16,
// i.e. the high half of the unaligned dword, which is exactly the word written
// at 808 + 2*a2.  All 23 cached records in all seven dumps have dword@806 == 0
// (so word@808 == 0) and dword@810 in 0x10000..0x90000 (word@810 is its low
// half, 0).

pub const R600S_4731F0_WORD_BASE: usize = 808;
pub const R600S_4731F0_READ_DWORD_BASE: usize = 806;

/// `sub_4734F0(a1)` cache-hit path: 50-slot dword cache `dword_68A094`.
pub fn r600s_4734f0_cached(index: i32, cache: &[u32]) -> Option<u32> {
    if !(0..50).contains(&index) {
        return None;
    }
    cache.get(index as usize).copied().filter(|p| *p != 0)
}

/// Guard at 0x0047320A..0x00473214: a2 must be 0 or 1 (unsigned), else -1.
pub fn r600s_4731f0_a2_valid(a2: u32) -> bool {
    a2 <= 1
}

/// Writes `a3` as a little-endian i16 at `record + 808 + 2*a2`.
/// Returns false (record untouched) when the guard rejects `a2` or the slice is short.
pub fn r600s_4731f0_write(record: &mut [u8], a2: u32, a3: i16) -> bool {
    if !r600s_4731f0_a2_valid(a2) {
        return false;
    }
    let off = R600S_4731F0_WORD_BASE + 2 * a2 as usize;
    let Some(slot) = record.get_mut(off..off + 2) else {
        return false;
    };
    slot.copy_from_slice(&a3.to_le_bytes());
    true
}

/// Sibling reader `sub_473180`: arithmetic shift of the unaligned dword at
/// `806 + 2*a2`; returns `Some(-1)` for the out-of-range guard and `None` for
/// a slice shorter than the read.
pub fn r600s_473180_read(record: &[u8], a2: u32) -> Option<i32> {
    if a2 > 1 {
        return Some(-1);
    }
    let off = R600S_4731F0_READ_DWORD_BASE + 2 * a2 as usize;
    let b = record.get(off..off + 4)?;
    Some(i32::from_le_bytes([b[0], b[1], b[2], b[3]]) >> 16)
}

// ===========================================================================
// sub_4AB5B0 @ 0x004AB5B0 -- fade timer advance
// ===========================================================================
//
// 0x4AB5B0..0x4AB60D (93 B), 5 callers (all call it right after sub_4AB620).
//   eax = dword_9E6D54;                       ; "now"
//   if (eax < dword_7419D4) return eax;       ; "next" threshold not reached
//   dword_7419F4 = (dword_7419F4 + 8) % 512;  ; fade phase, 0..511 triangle
//   dword_7419D4 = eax + 5 - (eax - dword_7419D4) % 5;   ; next multiple of 5
//   return dword_7419D4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R600s4ab5b0 {
    pub ret: i32,
    pub new_next: i32,
    pub new_phase: i32,
}

pub fn r600s_4ab5b0(now: i32, next: i32, phase: i32) -> R600s4ab5b0 {
    if now < next {
        return R600s4ab5b0 {
            ret: now,
            new_next: next,
            new_phase: phase,
        };
    }
    let new_phase = (phase + 8) % 512;
    let new_next = now + 5 - (now - next) % 5;
    R600s4ab5b0 {
        ret: new_next,
        new_next,
        new_phase,
    }
}

// ===========================================================================
// sub_4AB620 @ 0x004AB620 -- alpha ramp colour from phase
// ===========================================================================
//
// 0x4AB620..0x4AB677 (87 B), 5 callers.  eax = a1 (0..255 alpha scale).
//   ebx = dword_7419F4;
//   v2 = ebx < 256 ? ebx : 511 - ebx;         ; triangle 0..255..0
//   eax = ((v2 * a1) / 255) << 24;
//   eax += 0x00FFFFFF;                        ; ARGB white with alpha ramp
//   dword_7419F4 = ebx;                       ; unchanged (compiler wrote back)
//   return eax;

pub fn r600s_4ab620(a1: i32, phase: i32) -> u32 {
    let v2 = if phase < 256 { phase } else { 511 - phase };
    let q = v2.wrapping_mul(a1) / 255;
    ((q as u32) << 24).wrapping_add(0x00FF_FFFF)
}

// ===========================================================================
// sub_439830 @ 0x00439830 -- road-height overwrite of the transformed point
// ===========================================================================
//
// 0x439830..0x43987D (77 B), 5 callers.  Signature: eax=a1(state),
// edx=a2(result float[3]), ebx=a3(road_node).
//   sub_439350(a3, a1);        ; init QueryRoadResult: *a1=a3, +4=a3>>3, zero rest
//   sub_439FE0(a2, a1);        ; re-query road for point a2 -> fill a1
//   sub_4395F0(a1, &basis9, &v3);   ; basis rows [cross(n,f), n, f]; v3 = vertex0
//   result[1] = sub_4E9A50(&basis9, &v3, a2);
//   return a2;
//
// 4E9A50: diff = point - v3; local = diff * basis^T; local[1] = 0;
//         out = local * basis; return out[1] + v3[1].
// (Retail keeps x87 precision between the two multiplies and stores f32 after
// each; the model uses f32 at each store point like the dump's values.)

pub const R600S_439830_WHEEL_STRIDE: usize = 0x50;
pub const R600S_439830_WHEEL_BASE: usize = 0x2E8;
pub const R600S_439830_DELTA_FLOAT: usize = 617;

pub fn r600s_cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// `sub_4395F0` branch B (`*(u32*)(state+0x40)!=0 && *(u32*)(state+0x4c)==0`):
/// basis rows = `[normal x forward, normal, forward]`, origin = vertex 0.
pub fn r600s_4395f0_branch_b(
    normal: [f32; 3],
    forward: [f32; 3],
    v0: [f32; 3],
) -> ([[f32; 3]; 3], [f32; 3]) {
    ([r600s_cross(normal, forward), normal, forward], v0)
}

/// `sub_4E9A50`: local coordinates (x,z kept, middle y zeroed), transform back,
/// return `out[1] + origin.y`.  Summation order follows the x87 multiply trace.
pub fn r600s_4e9a50(basis: &[[f32; 3]; 3], origin: [f32; 3], point: [f32; 3]) -> f32 {
    let d = [
        point[0] - origin[0],
        point[1] - origin[1],
        point[2] - origin[2],
    ];
    let lx = (d[0] * basis[0][0] + d[1] * basis[0][1]) + d[2] * basis[0][2];
    let lz = (d[0] * basis[2][0] + d[1] * basis[2][1]) + d[2] * basis[2][2];
    let y = (lx * basis[0][1] + 0.0 * basis[1][1]) + lz * basis[2][1];
    y + origin[1]
}

/// The dump-observable tail of `sub_439830`: given the post-query wheel state
/// and the pre-call point reconstructed as `(point.x, point.y - delta, point.z)`,
/// return the resulting 3-vector (x and z unchanged, y = 4E9A50 plane height).
pub fn r600s_439830_result(w: &R600sWheel) -> [f32; 3] {
    let y_pre = w.point[1] - w.delta;
    let q = [w.point[0], y_pre, w.point[2]];
    let (basis, origin) = r600s_4395f0_branch_b(w.normal, w.forward, w.v0);
    let y = r600s_4e9a50(&basis, origin, q);
    [q[0], y, q[2]]
}

// ===========================================================================
// sub_4C1920 @ 0x004C1920 -- 1..=10 byte C-string predicate
// ===========================================================================
//
// 0x4C1920..0x4C196C (76 B), 5 callers.  a1 == 0 -> 0; strlen(a1) < 1 -> 0;
// strlen(a1) <= 10 -> 1 (repne scasb twice, unsigned jbe at 0x4C1957).

pub fn r600s_4c1920_cstr(buf: &[u8]) -> bool {
    let n = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
    n != 0 && n <= 10
}

pub fn r600s_4c1920(s: Option<&[u8]>) -> bool {
    match s {
        None => false,
        Some(b) => !b.is_empty() && b.len() <= 10,
    }
}

// ===========================================================================
// sub_54A740 @ 0x0054A740 -- unregister a 16-entry callback registry slot
// ===========================================================================
//
// 0x54A740..0x54A789 (73 B), 5 callers, all pass a function address
// (sub_54DCC0, sub_553C90, sub_5804A0, ...).  eax = ptr.
//   ebx = dword_9E7064[0]; eax = 0; edx = 0;
//   while (ptr != table[eax] && (eax += 16) < 256) ++edx;
//   if (edx < 16 && ptr == table[16*edx]) table[16*edx] = 0;
//   return eax;                                ; 16*index, 256 if absent
// Observed table: 16 slots x 16 bytes; pointers at +0, flags at +4, ticks +8.

pub const R600S_CALLBACK_STRIDE: u32 = 16;

pub fn r600s_54a740_search(ptr: u32, slots: &mut [u32; 16]) -> u32 {
    let mut eax: u32 = 0;
    let mut edx: usize = 0;
    if ptr != slots[0] {
        loop {
            eax += 16;
            edx += 1;
            if eax >= 256 {
                break;
            }
            if ptr == slots[edx] {
                break;
            }
        }
    }
    if edx < 16 && ptr == slots[edx] {
        slots[edx] = 0;
    }
    eax
}

// ===========================================================================
// sub_488AF0 @ 0x00488AF0 -- list "expanded" predicate (partial: no live list)
// ===========================================================================
//
// 0x488AF0..0x488B33 (67 B), 5 callers (menu list layout).  Disasm:
//   if ((*(u8*)(a1+0xB) & 4) == 0) return 1;
//   edx = *(i32*)(a1+0x5E) >> 16;        ; arithmetic shift, unaligned dword
//   return sub_487C50(a1) > edx;         ; 487C50 == *(i32*)(a1+132)

pub fn r600s_488af0(flag_byte: u8, count: i32, field_5e: u32) -> bool {
    if flag_byte & 4 == 0 {
        return true;
    }
    let threshold = (field_5e as i32) >> 16;
    count > threshold
}

// ===========================================================================
// sub_510C00 @ 0x00510C00 -- detach/terminate the queued render-command list
// ===========================================================================
//
// 0x510C00..0x510C41 (65 B), 5 callers.  esi = a1 (out pair).
//   edx = dword_828FE4 (tail); esi = dword_828FE0 (head);
//   if (tail != 0) *tail = 0;                  ; terminate the list
//   out[0] = head; out[1] = tail;              ; 8-byte copy
//   dword_828FE4 = tail;                       ; stored back unchanged
//   return a1;
// The writers 510B20/510B60 append: if head!=0 *tail = new; else head = new;
// tail = new.  510B00 clears both.  510C00 itself changes only *tail.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R600s510c00 {
    pub out: [u32; 2],
    pub zero_target: Option<u32>,
    pub new_fe4: u32,
}

pub fn r600s_510c00(fe0: u32, fe4: u32) -> R600s510c00 {
    R600s510c00 {
        out: [fe0, fe4],
        zero_target: if fe4 != 0 { Some(fe4) } else { None },
        new_fe4: fe4,
    }
}

// ===========================================================================
// Tests
// ===========================================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r600s_code_hashes_pin_eight_bodies_in_all_seven_dumps() {
        assert_eq!(R600S_4731F0_CODE.len(), R600S_4731F0_SIZE);
        assert_eq!(R600S_4AB5B0_CODE.len(), R600S_4AB5B0_SIZE);
        assert_eq!(R600S_4AB620_CODE.len(), R600S_4AB620_SIZE);
        assert_eq!(R600S_439830_CODE.len(), R600S_439830_SIZE);
        assert_eq!(R600S_4C1920_CODE.len(), R600S_4C1920_SIZE);
        assert_eq!(R600S_54A740_CODE.len(), R600S_54A740_SIZE);
        assert_eq!(R600S_488AF0_CODE.len(), R600S_488AF0_SIZE);
        assert_eq!(R600S_510C00_CODE.len(), R600S_510C00_SIZE);
        assert_eq!(r600s_fnv1a64(&R600S_4731F0_CODE), R600S_4731F0_FNV1A64);
        assert_eq!(r600s_fnv1a64(&R600S_4AB5B0_CODE), R600S_4AB5B0_FNV1A64);
        assert_eq!(r600s_fnv1a64(&R600S_4AB620_CODE), R600S_4AB620_FNV1A64);
        assert_eq!(r600s_fnv1a64(&R600S_439830_CODE), R600S_439830_FNV1A64);
        assert_eq!(r600s_fnv1a64(&R600S_4C1920_CODE), R600S_4C1920_FNV1A64);
        assert_eq!(r600s_fnv1a64(&R600S_54A740_CODE), R600S_54A740_FNV1A64);
        assert_eq!(r600s_fnv1a64(&R600S_488AF0_CODE), R600S_488AF0_FNV1A64);
        assert_eq!(r600s_fnv1a64(&R600S_510C00_CODE), R600S_510C00_FNV1A64);
        assert_eq!(R600S_4731F0_CODE[0], 0x55);
        assert_eq!(R600S_4AB5B0_CODE[0], 0x51);
        assert_eq!(R600S_4AB620_CODE[0], 0x53);
        assert_eq!(R600S_439830_CODE[0], 0x56);
        assert_eq!(R600S_4C1920_CODE[0], 0x51);
        assert_eq!(R600S_54A740_CODE[0], 0x53);
        assert_eq!(R600S_488AF0_CODE[0], 0x52);
        assert_eq!(R600S_510C00_CODE[0], 0x52);
    }

    #[test]
    fn r600s_4ab5b0_matches_all_seven_dumps() {
        for (i, (f, want)) in R600S_FADE.iter().zip(R600S_4AB5B0_EXPECTED).enumerate() {
            let got = r600s_4ab5b0(f.now, f.next, f.phase);
            assert_eq!((got.ret, got.new_next, got.new_phase), want, "dump {i}");
            assert_eq!(got.ret, got.new_next);
            assert_eq!(got.new_next % 5, 0, "next is a multiple of 5");
            assert!(
                got.new_next > f.now && got.new_next - f.now <= 5,
                "dump {i}"
            );
            assert_eq!(got.new_phase, (f.phase + 8) % 512, "dump {i}");
        }
        assert_eq!(
            r600s_4ab5b0(4066, 1875, 319),
            R600s4ab5b0 {
                ret: 4070,
                new_next: 4070,
                new_phase: 327
            }
        );
        assert_eq!(
            r600s_4ab5b0(3960, 1855, 319),
            R600s4ab5b0 {
                ret: 3965,
                new_next: 3965,
                new_phase: 327
            }
        );
        assert_eq!(
            r600s_4ab5b0(2328, 2170, 471),
            R600s4ab5b0 {
                ret: 2330,
                new_next: 2330,
                new_phase: 479
            }
        );
        assert_eq!(
            r600s_4ab5b0(5712, 3405, 503),
            R600s4ab5b0 {
                ret: 5715,
                new_next: 5715,
                new_phase: 511
            }
        );
        // not-taken branch: return `now`, globals unchanged
        assert_eq!(
            r600s_4ab5b0(100, 200, 300),
            R600s4ab5b0 {
                ret: 100,
                new_next: 200,
                new_phase: 300
            }
        );
    }

    #[test]
    fn r600s_4ab620_alpha_ramp_from_dump_phase() {
        assert_eq!(r600s_4ab620(255, 319), 0xC0FF_FFFF);
        assert_eq!(r600s_4ab620(255, 311), 0xC8FF_FFFF);
        assert_eq!(r600s_4ab620(255, 471), 0x28FF_FFFF);
        assert_eq!(r600s_4ab620(255, 503), 0x08FF_FFFF);
        assert_eq!(r600s_4ab620(255, 255), 0xFFFF_FFFF);
        assert_eq!(r600s_4ab620(255, 300), 0xD3FF_FFFF);
        for f in R600S_FADE {
            let v2 = if f.phase < 256 {
                f.phase
            } else {
                511 - f.phase
            };
            for a1 in [0i32, 1, 64, 127, 200, 255] {
                let want = (((v2 * a1) / 255) as u32) << 24 | 0x00FF_FFFF;
                assert_eq!(r600s_4ab620(a1, f.phase), want, "phase {} a1 {a1}", f.phase);
            }
            assert_eq!(r600s_4ab620(0, f.phase), 0x00FF_FFFF);
        }
        let mut v2 = [0i32; 7];
        for (i, f) in R600S_FADE.iter().enumerate() {
            v2[i] = if f.phase < 256 {
                f.phase
            } else {
                511 - f.phase
            };
        }
        assert_eq!(v2, [192, 192, 200, 192, 200, 40, 8]);
    }

    fn r600s_record(d806: u32, d810: u32) -> Vec<u8> {
        let mut rec = vec![0u8; 814];
        rec[806..810].copy_from_slice(&d806.to_le_bytes());
        rec[810..814].copy_from_slice(&d810.to_le_bytes());
        rec
    }

    #[test]
    fn r600s_4731f0_writer_roundtrips_all_23_cached_records() {
        assert_eq!(R600S_RECORD_DWORDS.len(), 23);
        for (i, &(d806, d810)) in R600S_RECORD_DWORDS.iter().enumerate() {
            assert_eq!(d806, 0, "record {i}: dword@806 observed zero");
            assert!(
                d810 == 0 || (0x1_0000..=0x9_0000).contains(&d810),
                "record {i} d810 {d810:#x}"
            );
            let rec = r600s_record(d806, d810);
            assert_eq!(u16::from_le_bytes([rec[808], rec[809]]), 0);
            assert_eq!(r600s_473180_read(&rec, 0), Some(0), "record {i}");
            assert_eq!(r600s_473180_read(&rec, 1), Some(0), "record {i}");
            for a2 in [0u32, 1] {
                for a3 in [1i16, -2, 0x1234, i16::MIN, i16::MAX] {
                    let mut r = rec.clone();
                    assert!(r600s_4731f0_write(&mut r, a2, a3));
                    assert_eq!(r600s_473180_read(&r, a2), Some(i32::from(a3)));
                    // the other index must stay untouched (offsets differ by 2)
                    assert_eq!(r600s_473180_read(&r, a2 ^ 1), Some(0));
                }
            }
            let mut r = rec.clone();
            assert!(!r600s_4731f0_write(&mut r, 2, 7));
            assert!(!r600s_4731f0_write(&mut r, u32::MAX, 7));
            assert_eq!(r, rec, "guard leaves record untouched");
            assert_eq!(r600s_473180_read(&rec, 2), Some(-1));
        }
        // cache-hit resolution through dword_68A094 (pairfinal)
        for (i, &ptr) in R600S_68A094_PAIRFINAL[..23].iter().enumerate() {
            assert_eq!(
                r600s_4734f0_cached(i as i32, &R600S_68A094_PAIRFINAL),
                Some(ptr)
            );
        }
        assert!(R600S_68A094_PAIRFINAL[23..].iter().all(|&p| p == 0));
        assert_eq!(r600s_4734f0_cached(23, &R600S_68A094_PAIRFINAL), None);
        assert_eq!(r600s_4734f0_cached(49, &R600S_68A094_PAIRFINAL), None);
        assert_eq!(r600s_4734f0_cached(-1, &R600S_68A094_PAIRFINAL), None);
        assert_eq!(r600s_4734f0_cached(50, &R600S_68A094_PAIRFINAL), None);
        assert_eq!(R600S_CAR_DIRS[0], "BMW5");
        assert_eq!(R600S_CAR_DIRS[1], "BZ3R");
        // 4C1A50 one-time guard / palette globals (7/7 identical)
        assert_eq!(R600S_C1A50_7C4BE4, 0);
        assert_eq!(R600S_C1A50_7C4B40, 10);
        assert_eq!(R600S_C1A50_7C4B94, 0);
        assert_eq!(R600S_C1A50_BYTES_51_53, [207, 210, 128]);
        assert_eq!(R600S_C1A50_BYTES_A5_A7, [131, 0, 127]);
    }

    #[test]
    fn r600s_439830_plane_projection_matches_all_192_dump_wheels() {
        let mut count = 0usize;
        let mut worst = 0.0f32;
        for (dump, racers) in R600S_WHEEL_DUMPS {
            for (ri, wheels) in racers.iter().enumerate() {
                for (wi, w) in wheels.iter().enumerate() {
                    let out = r600s_439830_result(w);
                    assert_eq!(out[0].to_bits(), w.point[0].to_bits(), "{dump} r{ri} w{wi}");
                    assert_eq!(out[2].to_bits(), w.point[2].to_bits(), "{dump} r{ri} w{wi}");
                    let err = (out[1] - w.point[1]).abs();
                    worst = worst.max(err);
                    assert!(
                        err <= 5e-7,
                        "{dump} racer {ri} wheel {wi}: got {} want {} err {}",
                        out[1],
                        w.point[1],
                        err
                    );
                    count += 1;
                }
            }
        }
        assert_eq!(count, 192);
        assert!(worst <= 5e-7, "worst residual {worst}");
        // explicit dump bits: pairfinal racer0 wheel0 point.y = 0x40F12F4F,
        // delta = 0xB7880000 (-1.6212463e-5); gstatecheck point.y = 0x40F1A9FF,
        // delta = 0x3A84A000 (+0.0010118484).
        let pf = &R600S_WHEEL_DUMPS[0].1[0][0];
        assert_eq!(pf.point[1].to_bits(), 0x40F1_2F4F);
        assert_eq!(pf.delta.to_bits(), 0xB788_0000);
        let gs = &R600S_WHEEL_DUMPS[1].1[0][0];
        assert_eq!(gs.point[1].to_bits(), 0x40F1_A9FF);
        assert_eq!(gs.delta.to_bits(), 0x3A84_A000);
        let out = r600s_439830_result(pf);
        assert_eq!(out[1].to_bits(), pf.point[1].to_bits());
        let out = r600s_439830_result(gs);
        assert!((out[1] - gs.point[1]).abs() <= 1.2e-7);
        // basis row 0 = normal x forward == dumped road_frame_right
        let (basis, origin) = r600s_4395f0_branch_b(pf.normal, pf.forward, pf.v0);
        assert!((basis[0][0] + 0.586_234_5).abs() < 1e-6);
        assert!((basis[0][2] + 0.810_029_3).abs() < 1e-6);
        assert_eq!(origin, pf.v0);
    }

    #[test]
    fn r600s_4c1920_dump_strings_and_boundaries() {
        for s in [R600S_PLAYER1, R600S_PLAYER2, R600S_CAREER_NAME_7C4B30] {
            assert!(r600s_4c1920(Some(s.as_bytes())), "{s:?}");
            assert!(r600s_4c1920_cstr(s.as_bytes()), "{s:?}");
        }
        assert_eq!(R600S_PLAYER1.len(), 7);
        assert_eq!(R600S_PLAYER2.len(), 7);
        assert_eq!(R600S_CAREER_NAME_7C4B30.len(), 5);
        assert!(!r600s_4c1920(Some(R600S_EMPTY_72B700.as_bytes())));
        assert!(!r600s_4c1920(Some(R600S_EMPTY_7C4B84.as_bytes())));
        assert!(!r600s_4c1920(None));
        assert!(!r600s_4c1920(Some(b"")));
        assert!(r600s_4c1920(Some(b"a")));
        assert!(r600s_4c1920(Some(b"0123456789")));
        assert!(!r600s_4c1920(Some(b"0123456789A")));
        assert!(!r600s_4c1920_cstr(b"0123456789A\0"));
        assert!(r600s_4c1920_cstr(b"abc\0ignored"));
        assert!(!r600s_4c1920_cstr(b"\0abc"));
    }

    #[test]
    fn r600s_54a740_registry_matches_dump() {
        assert_eq!(R600S_CALLBACK_SLOTS, 16);
        assert_eq!(R600S_CALLBACK_PTRS, [0x0058_04A0, 0x0055_3C90, 0x0054_A068]);
        assert_eq!(R600S_CALLBACK_D4, [1, 4, 0]);
        for p in R600S_CALLBACK_PTRS {
            assert!(
                (0x0040_1000..0x005C_0000).contains(&p),
                "code pointer {p:#x}"
            );
        }
        assert_eq!(R600S_CALLBACK_TICKS[0], [0xFE1, 0xFE4, 0xFE0]);
        assert_eq!(R600S_CALLBACK_TICKS[5], [0x91C, 0x91E, 0x91B]); // dialog
        assert_eq!(R600S_CALLBACK_TICKS[6], [0x164E, 0x1651, 0x164D]); // pause
        for (i, f) in R600S_FADE.iter().enumerate() {
            for k in 0..3 {
                let t = R600S_CALLBACK_TICKS[i][k];
                assert!((f.now as i64 - t as i64).abs() <= 6, "dump {i} slot {k}");
            }
        }
        let base = R600S_CALLBACK_PTRS;
        let mut t = [0u32; 16];
        t[..3].copy_from_slice(&base);
        assert_eq!(r600s_54a740_search(0x5804A0, &mut t), 0);
        assert_eq!(t[0], 0);
        assert_eq!(t[1], 0x553C90);
        assert_eq!(r600s_54a740_search(0x553C90, &mut t), 16);
        assert_eq!(t[1], 0);
        assert_eq!(r600s_54a740_search(0x54A068, &mut t), 32);
        assert_eq!(t, [0u32; 16]);
        // searching 0 stops at the first zero slot (index 3) -> 48, table unchanged
        let mut z = [0u32; 16];
        z[..3].copy_from_slice(&base);
        assert_eq!(r600s_54a740_search(0, &mut z), 48);
        assert_eq!(z[..3], base);
        assert_eq!(z[3..], [0u32; 13]);
        // absent pointer: scans all 16 slots -> 256, table untouched
        let mut a = [0u32; 16];
        a[..3].copy_from_slice(&base);
        let before = a;
        assert_eq!(r600s_54a740_search(0xDEAD_BEEF, &mut a), 256);
        assert_eq!(a, before);
        // code bytes pin the table address and the 16-byte stride
        assert_eq!(
            &R600S_54A740_CODE[6..12],
            &[0x8B, 0x1D, 0x64, 0x70, 0x9E, 0x00]
        );
        assert_eq!(&R600S_54A740_CODE[0x14..0x17], &[0x83, 0xC0, 0x10]);
    }

    #[test]
    fn r600s_488af0_threshold_encoded_in_dump_code_bytes() {
        // 7/7 identical body: test byte [eax+0xb],4 / mov edx,[eax+0x5e] /
        // sar edx,0x10 / call 487c50 / cmp eax,edx / jle.
        assert_eq!(&R600S_488AF0_CODE[0x0D..0x11], &[0xF6, 0x40, 0x0B, 0x04]);
        assert_eq!(&R600S_488AF0_CODE[0x20..0x23], &[0x8B, 0x50, 0x5E]);
        assert_eq!(&R600S_488AF0_CODE[0x23..0x26], &[0xC1, 0xFA, 0x10]);
        assert_eq!(
            &R600S_488AF0_CODE[0x26..0x2B],
            &[0x8B, 0x45, 0xFC, 0xE8, 0x32]
        );
        assert_eq!(&R600S_488AF0_CODE[0x2E..0x32], &[0x39, 0xD0, 0x7E, 0x0A]);
        // Model check on the disassembly constants; no live list object exists
        // in the seven dumps (see REPORT), so these are NOT dump-value inputs.
        assert!(r600s_488af0(0x00, 100, 0));
        assert!(r600s_488af0(0xFB, 0, 0));
        assert!(!r600s_488af0(0x04, 5, 5u32 << 16));
        assert!(r600s_488af0(0x04, 6, 5u32 << 16));
        assert!(!r600s_488af0(0x04, 0, 0));
        assert!(r600s_488af0(0x04, 1, 0));
        // arithmetic shift of the unaligned dword at +0x5E
        assert!(!r600s_488af0(0x04, 0, 0x0001_0000)); // threshold 1
        assert!(r600s_488af0(0x04, 2, 0x0001_0000));
        assert!(r600s_488af0(0x04, 0, 0xFFFF_8000)); // threshold -1
        assert!(!r600s_488af0(0x04, -1, 0));
    }

    #[test]
    fn r600s_510c00_detach_snapshots_all_seven_dumps() {
        assert_eq!(
            R600S_QUEUE_FE0,
            [0x053A_48A0, 0x02A1_48A0, 0, 0x02A3_48A0, 0x02A1_48A0, 0, 0]
        );
        assert_eq!(R600S_QUEUE_FE0, R600S_QUEUE_FE4);
        assert_eq!(R600S_QUEUE_FE4_DWORD[0], Some(0));
        assert_eq!(R600S_QUEUE_FE4_DWORD[1], Some(0x44E7_21F7));
        assert_eq!(R600S_QUEUE_FE4_DWORD[2], None);
        assert_eq!(R600S_QUEUE_FE4_DWORD[3], Some(0));
        assert_eq!(R600S_QUEUE_FE4_DWORD[4], Some(0));
        assert_eq!(R600S_QUEUE_FE4_DWORD[5], None);
        assert_eq!(R600S_QUEUE_FE4_DWORD[6], None);
        for i in 0..7 {
            let fe0 = R600S_QUEUE_FE0[i];
            let fe4 = R600S_QUEUE_FE4[i];
            let r = r600s_510c00(fe0, fe4);
            assert_eq!(r.out, [fe0, fe4], "dump {i}");
            assert_eq!(r.new_fe4, fe4, "globals unchanged");
            assert_eq!(r.zero_target, if fe4 != 0 { Some(fe4) } else { None });
        }
        assert_eq!(
            r600s_510c00(0x53A48A0, 0x53A48A0),
            R600s510c00 {
                out: [0x53A48A0, 0x53A48A0],
                zero_target: Some(0x53A48A0),
                new_fe4: 0x53A48A0
            }
        );
        assert_eq!(
            r600s_510c00(0, 0),
            R600s510c00 {
                out: [0, 0],
                zero_target: None,
                new_fe4: 0
            }
        );
        // code bytes pin the two globals and the tail-terminate store
        assert_eq!(
            &R600S_510C00_CODE[0x08..0x0E],
            &[0x8B, 0x15, 0xE4, 0x8F, 0x82, 0x00]
        );
        assert_eq!(&R600S_510C00_CODE[0x20..0x23], &[0xC7, 0x02, 0x00]);
        assert_eq!(
            &R600S_510C00_CODE[0x35..0x3B],
            &[0x89, 0x15, 0xE4, 0x8F, 0x82, 0x00]
        );
    }

    /// Round 640: the full dialog widget table (576 entries) has three live
    /// gauge widgets with byte+0xB&4 (G00/G01/G02 at 0x69F21C/0x6A0C5C/0x6A0E8C).
    /// count@+132=0 <= (dword+0x5E >> 16) = 9/2/7, so the dump-code oracle
    /// returns 0 for all three; the remaining widgets take the byte&4==0 true
    /// early-out.
    #[test]
    fn r640_r7_488af0_live_gauge_widgets() {
        let live = [
            (0x57u8, 0u32, 0x0009_00A0u32),
            (0xD7, 0, 0x0002_0026),
            (0xD7, 0, 0x0007_0073),
        ];
        for (flag, count, f5e) in live {
            assert!(flag & 4 != 0);
            assert_eq!(r600s_488af0(flag, count as i32, f5e), false);
        }
        assert!(r600s_488af0(0x40, 0, 0));
        assert!(r600s_488af0(0x57, 10, 0x0009_00A0));
        assert!(!r600s_488af0(0x57, 9, 0x0009_00A0));
    }
}
