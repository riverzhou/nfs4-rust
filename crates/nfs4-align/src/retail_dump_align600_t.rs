//! Round 600 batch T: dump-numeric alignment of eight high-caller functions.
//!
//! Evidence = decompilation + disassembly of the bytes in seven sparse
//! full-process memory dumps, each addressed through its
//! `*.full.bin.ranges.json` sidecar (never a flat `mmap[VA]`):
//! `pairfinal` (tick 559), `gstatecheck` (466), `gstatecheck2` (468),
//! `inputlive` (669), `inputlive2` (674), R594-A `dialog_snapshot` (tick 0)
//! and R595-C `pause_snapshot` (470).
//!
//! | function | status | key dump observation |
//! |---|---|---|
//! | 404360 | partial | 7/7 x 8 racers `+0x774` node = 0; wrap `65A9D0` = 1087 (6/7); `+0xF8` progress 1065..1086 |
//! | 5687A0 | verified | 7/7 reciprocal table `9E802C[2..=1024]` = floor(2^32/(4k))+1, 1023 entries |
//! | 563BD0 | verified | 6/7 active slots 0..7, dialog slot 0 only, all 64 flags 0 |
//! | 5464B0 | verified | 7/7 handle `9E6D10` non-zero, wait counters `9E6D54` 2328..5712 |
//! | 4EBB00 | verified | 7/7 class descriptor tables; pairfinal class1 6 keys; dialog class0 zero-key entry at 6 |
//! | 4ECA60 | verified | cursor (365,460) 5 dumps; dialog (359,202) hits rect 8AF3F0 + row 5; pause (56,103) |
//! | 5344E0 | verified | 7/7 `8287C8`=1, `9E8010`=base+0x11D0, `9E800C`=base+0x1360, cache `5B2BA0`=1/0 |
//! | 54B19C | verified | 7/7 `9EF370`=1; refcount `9EF374` 0 (dialog 1); 9EF3B8 ids/states |
//!
//! None of these pure models is wired into engine behaviour.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]

/// 64-bit FNV-1a, pinning the instruction bytes embedded below.
pub fn r600t_fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

/// Dump order used by every array below (the same order as observations_t.json).
pub const R600T_DUMP_NAMES: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

// ===========================================================================
// Code bytes: byte-identical in all seven dumps (SHA-256 in observations_t.json)
// ===========================================================================

pub const R600T_404360_EA: u32 = 0x00404360;
pub const R600T_404360_SIZE: usize = 60;
pub const R600T_404360_SHA256: &str =
    "7dc9dda7b90427d57565948d9516a2e828567304e86c4872222add163c570caa";
pub const R600T_404360_FNV1A64: u64 = 0x45611066E27499BC;
pub const R600T_404360_CODE: [u8; 60] = [
    0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x8B, 0x80,
    0x74, 0x07, 0x00, 0x00, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x58, 0x02, 0xC1, 0xFB, 0x10,
    0x8B, 0x45, 0xFC, 0x8B, 0x10, 0xC1, 0xFA, 0x10, 0x8B, 0x45, 0xF8, 0x8B, 0x80, 0xF8, 0x00, 0x00,
    0x00, 0xE8, 0xCA, 0x95, 0x01, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
];

pub const R600T_5687A0_EA: u32 = 0x005687A0;
pub const R600T_5687A0_SIZE: usize = 59;
pub const R600T_5687A0_SHA256: &str =
    "4690dd4206abb9d34f52e9cb77f26af3267123e5869cdbd6dffd74d8786b84e4";
pub const R600T_5687A0_FNV1A64: u64 = 0x048ADAB6CBCDFECD;
pub const R600T_5687A0_CODE: [u8; 59] = [
    0x53, 0x51, 0x52, 0x56, 0x57, 0x8B, 0x7C, 0x24, 0x20, 0x8B, 0x44, 0x24, 0x1C, 0xBB, 0x20, 0x00,
    0x00, 0x00, 0x8B, 0x4C, 0x24, 0x18, 0x31, 0xD2, 0x89, 0xCE, 0x4B, 0x01, 0xC0, 0xC1, 0xEE, 0x1F,
    0x01, 0xD2, 0x01, 0xF0, 0x01, 0xC9, 0x39, 0xF8, 0x72, 0x03, 0x42, 0x29, 0xF8, 0x85, 0xDB, 0x75,
    0xE7, 0x89, 0xD0, 0x5F, 0x5E, 0x5A, 0x59, 0x5B, 0xC2, 0x0C, 0x00,
];

pub const R600T_563BD0_EA: u32 = 0x00563BD0;
pub const R600T_563BD0_SIZE: usize = 56;
pub const R600T_563BD0_SHA256: &str =
    "6ed2024ee47c675440af7b1b76da21d394f246e4bf1c720d80785eb76f3445a6";
pub const R600T_563BD0_FNV1A64: u64 = 0xCFB240F94B1D4D18;
pub const R600T_563BD0_CODE: [u8; 56] = [
    0x52, 0x85, 0xC0, 0x7C, 0x28, 0x83, 0xF8, 0x40, 0x7D, 0x23, 0x89, 0xC2, 0xC1, 0xE0, 0x02, 0x29,
    0xD0, 0xC1, 0xE0, 0x02, 0x83, 0xB8, 0x38, 0x00, 0x9F, 0x00, 0x00, 0x74, 0x10, 0x80, 0xB8, 0x40,
    0x00, 0x9F, 0x00, 0x00, 0x74, 0x0E, 0xB8, 0xEE, 0xFF, 0xFF, 0xFF, 0x5A, 0xC3, 0xB8, 0xF8, 0xFF,
    0xFF, 0xFF, 0x5A, 0xC3, 0x31, 0xC0, 0x5A, 0xC3,
];

pub const R600T_5464B0_EA: u32 = 0x005464B0;
pub const R600T_5464B0_SIZE: usize = 50;
pub const R600T_5464B0_SHA256: &str =
    "631f13ce7ff0d57698dcb36938d5847708536f59220e8a9c8d1c5ed983c7149e";
pub const R600T_5464B0_FNV1A64: u64 = 0xC1D013D45A972D6A;
pub const R600T_5464B0_CODE: [u8; 50] = [
    0x51, 0x56, 0x57, 0x89, 0xC7, 0x89, 0xD6, 0x6A, 0x00, 0x53, 0x6A, 0x00, 0x52, 0x50, 0x2E, 0xFF,
    0x15, 0x80, 0xF6, 0x58, 0x00, 0x89, 0xC3, 0x85, 0xC0, 0x7C, 0x04, 0x39, 0xF8, 0x7C, 0x0C, 0x81,
    0xFB, 0x02, 0x01, 0x00, 0x00, 0x31, 0xC0, 0x5F, 0x5E, 0x59, 0xC3, 0x8B, 0x04, 0x86, 0x5F, 0x5E,
    0x59, 0xC3,
];

pub const R600T_4EBB00_EA: u32 = 0x004EBB00;
pub const R600T_4EBB00_SIZE: usize = 49;
pub const R600T_4EBB00_SHA256: &str =
    "7fb61430d6c29af88dbb99420d2c144995fca6cdf5bb47d17ead279920a76363";
pub const R600T_4EBB00_FNV1A64: u64 = 0x9148E3DECC4E50A0;
pub const R600T_4EBB00_CODE: [u8; 49] = [
    0x53, 0x51, 0x55, 0x89, 0xE5, 0x89, 0xD3, 0x89, 0xC2, 0x31, 0xC9, 0x6B, 0xC1, 0x1C, 0x01, 0xD8,
    0x83, 0x78, 0x04, 0x00, 0x74, 0x0E, 0x6B, 0xC1, 0x1C, 0x01, 0xD8, 0x8B, 0x00, 0x39, 0xD0, 0x74,
    0x08, 0x41, 0xEB, 0xE7, 0xB9, 0xFF, 0xFF, 0xFF, 0xFF, 0x89, 0xC8, 0x89, 0xEC, 0x5D, 0x59, 0x5B,
    0xC3,
];

pub const R600T_4ECA60_EA: u32 = 0x004ECA60;
pub const R600T_4ECA60_SIZE: usize = 48;
pub const R600T_4ECA60_SHA256: &str =
    "cea7881936a9f0b7f3fe4a6d87d15175371e39af8609f0780d78e6fef71fa98b";
pub const R600T_4ECA60_FNV1A64: u64 = 0xC69DEC04D75AA24E;
pub const R600T_4ECA60_CODE: [u8; 48] = [
    0x55, 0x89, 0xE5, 0xA1, 0x34, 0x1B, 0x82, 0x00, 0x3B, 0x45, 0x0C, 0x7E, 0x1D, 0x3B, 0x45, 0x14,
    0x7D, 0x18, 0xA1, 0x30, 0x1B, 0x82, 0x00, 0x3B, 0x45, 0x08, 0x7E, 0x0E, 0x3B, 0x45, 0x10, 0x7D,
    0x09, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x5D, 0xC2, 0x18, 0x00, 0x31, 0xC0, 0x5D, 0xC2, 0x18, 0x00,
];

pub const R600T_5344E0_EA: u32 = 0x005344E0;
pub const R600T_5344E0_SIZE: usize = 43;
pub const R600T_5344E0_SHA256: &str =
    "d169888ee3de461c75548daca8bcd5cec6a37cf7b848bb3653cefe6bb6b76ddb";
pub const R600T_5344E0_FNV1A64: u64 = 0x512CF99AB30B9A30;
pub const R600T_5344E0_CODE: [u8; 43] = [
    0x51, 0x52, 0x55, 0x89, 0xE5, 0xB8, 0x04, 0x00, 0x00, 0x00, 0x8B, 0x15, 0xC8, 0x87, 0x82, 0x00,
    0xE8, 0x7B, 0x4C, 0xF3, 0xFF, 0xFF, 0x15, 0x10, 0x80, 0x9E, 0x00, 0xB8, 0x04, 0x00, 0x00, 0x00,
    0x31, 0xD2, 0xE8, 0x69, 0x4C, 0xF3, 0xFF, 0x5D, 0x5A, 0x59, 0xC3,
];

pub const R600T_54B19C_EA: u32 = 0x0054B19C;
pub const R600T_54B19C_SIZE: usize = 42;
pub const R600T_54B19C_SHA256: &str =
    "eaf9ed16efbf74e3ca4729c9e52a365543004edd11421808823ab769ad03c54f";
pub const R600T_54B19C_FNV1A64: u64 = 0x62B18C66206E3D91;
pub const R600T_54B19C_CODE: [u8; 42] = [
    0x51, 0x89, 0xC1, 0x80, 0x3D, 0x70, 0xF3, 0x9E, 0x00, 0x00, 0x75, 0x07, 0xB8, 0xF6, 0xFF, 0xFF,
    0xFF, 0x59, 0xC3, 0xE8, 0x50, 0x07, 0x00, 0x00, 0x89, 0xC8, 0xE8, 0xF5, 0xFE, 0xFF, 0xFF, 0x89,
    0xC2, 0xE8, 0x5A, 0x07, 0x00, 0x00, 0x89, 0xD0, 0x59, 0xC3,
];

// ===========================================================================
// sub_404360 / sub_41D960: racer route-range predicate
// ===========================================================================

/// `dword_65A9D0`: modulo used by sub_41D960 (1087 in six dumps; 0 at tick 0).
pub const R600T_WRAP_65A9D0: [u32; 7] = [0x43F, 0x43F, 0x43F, 0x43F, 0x43F, 0x0, 0x43F];

/// Racer objects 0..7 (the eight pointers in `dword_661A88` for six dumps).
pub const R600T_RACER_BASES: [u32; 8] = [
    0x661D98, 0x66286C, 0x663340, 0x663E14, 0x6648E8, 0x6653BC, 0x665E90, 0x666964,
];

/// `dword_661A88[0..8]` per dump: the racer pointer table; dialog is all zero.
pub const R600T_RACER_TABLE_661A88: [[u32; 8]; 7] = [
    [
        0x00661D98, 0x0066286C, 0x00663340, 0x00663E14, 0x006648E8, 0x006653BC, 0x00665E90,
        0x00666964,
    ],
    [
        0x00661D98, 0x0066286C, 0x00663340, 0x00663E14, 0x006648E8, 0x006653BC, 0x00665E90,
        0x00666964,
    ],
    [
        0x00661D98, 0x0066286C, 0x00663340, 0x00663E14, 0x006648E8, 0x006653BC, 0x00665E90,
        0x00666964,
    ],
    [
        0x00661D98, 0x0066286C, 0x00663340, 0x00663E14, 0x006648E8, 0x006653BC, 0x00665E90,
        0x00666964,
    ],
    [
        0x00661D98, 0x0066286C, 0x00663340, 0x00663E14, 0x006648E8, 0x006653BC, 0x00665E90,
        0x00666964,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00661D98, 0x0066286C, 0x00663340, 0x00663E14, 0x006648E8, 0x006653BC, 0x00665E90,
        0x00666964,
    ],
];

/// `*(u32*)(racer+0x774)` per dump: the 20-byte route node; all zero in 7/7.
pub const R600T_RACER_PLUS774: [[u32; 8]; 7] = [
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

/// `*(u32*)(racer+0xF8)` per dump: the progress value tested by sub_404360.
pub const R600T_RACER_PLUSF8: [[u32; 8]; 7] = [
    [
        0x00000429, 0x0000042C, 0x0000042F, 0x00000432, 0x00000435, 0x00000438, 0x0000043B,
        0x0000043E,
    ],
    [
        0x00000429, 0x0000042C, 0x0000042F, 0x00000432, 0x00000435, 0x00000438, 0x0000043B,
        0x0000043E,
    ],
    [
        0x00000429, 0x0000042C, 0x0000042F, 0x00000432, 0x00000435, 0x00000438, 0x0000043B,
        0x0000043E,
    ],
    [
        0x00000429, 0x00000432, 0x00000434, 0x00000437, 0x0000043A, 0x0000043C, 0x00000000,
        0x00000003,
    ],
    [
        0x00000429, 0x00000432, 0x00000434, 0x00000438, 0x0000043A, 0x0000043C, 0x00000001,
        0x00000004,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000429, 0x0000042C, 0x0000042F, 0x00000432, 0x00000435, 0x00000438, 0x0000043B,
        0x0000043E,
    ],
];

// ===========================================================================
// sub_5687A0: 32-step restoring 64/32 division -> quotient
// ===========================================================================

/// `dword_5C4314`: one-shot guard for the reciprocal table (1 in 7/7 dumps).
pub const R600T_5C4314: [u32; 7] = [1, 1, 1, 1, 1, 1, 1];

/// `dword_9E802C[0..=1024]` as read from pairfinal; identical in all seven
/// dumps. `[0]` is untouched, `[1]` is the explicit `dword_9E8030 = 0`, and
/// `[k+1] = sub_5687A0(0, 1, 4k) + 1` for k = 1..=1023.
pub const R600T_RECIP_9E802C: [u32; 1025] = [
    0x00000000, 0x00000000, 0x40000001, 0x20000001, 0x15555556, 0x10000001, 0x0CCCCCCD, 0x0AAAAAAB,
    0x0924924A, 0x08000001, 0x071C71C8, 0x06666667, 0x05D1745E, 0x05555556, 0x04EC4EC5, 0x04924925,
    0x04444445, 0x04000001, 0x03C3C3C4, 0x038E38E4, 0x035E50D8, 0x03333334, 0x030C30C4, 0x02E8BA2F,
    0x02C8590C, 0x02AAAAAB, 0x028F5C29, 0x02762763, 0x025ED098, 0x02492493, 0x0234F72D, 0x02222223,
    0x02108422, 0x02000001, 0x01F07C20, 0x01E1E1E2, 0x01D41D42, 0x01C71C72, 0x01BACF92, 0x01AF286C,
    0x01A41A42, 0x0199999A, 0x018F9C19, 0x01861862, 0x017D05F5, 0x01745D18, 0x016C16C2, 0x01642C86,
    0x015C9883, 0x01555556, 0x014E5E0B, 0x0147AE15, 0x01414142, 0x013B13B2, 0x013521D0, 0x012F684C,
    0x0129E413, 0x0124924A, 0x011F7048, 0x011A7B97, 0x0115B1E6, 0x01111112, 0x010C9715, 0x01084211,
    0x01041042, 0x01000001, 0x00FC0FC1, 0x00F83E10, 0x00F4898E, 0x00F0F0F1, 0x00ED7304, 0x00EA0EA1,
    0x00E6C2B5, 0x00E38E39, 0x00E07039, 0x00DD67C9, 0x00DA740E, 0x00D79436, 0x00D4C77C, 0x00D20D21,
    0x00CF6475, 0x00CCCCCD, 0x00CA4588, 0x00C7CE0D, 0x00C565C9, 0x00C30C31, 0x00C0C0C1, 0x00BE82FB,
    0x00BC5265, 0x00BA2E8C, 0x00B81703, 0x00B60B61, 0x00B40B41, 0x00B21643, 0x00B02C0C, 0x00AE4C42,
    0x00AC7692, 0x00AAAAAB, 0x00A8E840, 0x00A72F06, 0x00A57EB6, 0x00A3D70B, 0x00A237C4, 0x00A0A0A1,
    0x009F1166, 0x009D89D9, 0x009C09C1, 0x009A90E8, 0x00991F1B, 0x0097B426, 0x00964FDB, 0x0094F20A,
    0x00939A86, 0x00924925, 0x0090FDBD, 0x008FB824, 0x008E7836, 0x008D3DCC, 0x008C08C1, 0x008AD8F3,
    0x0089AE41, 0x00888889, 0x008767AC, 0x00864B8B, 0x00853409, 0x00842109, 0x0083126F, 0x00820821,
    0x00810205, 0x00800001, 0x007F01FD, 0x007E07E1, 0x007D1197, 0x007C1F08, 0x007B301F, 0x007A44C7,
    0x00795CEC, 0x00787879, 0x0077975C, 0x0076B982, 0x0075DEDA, 0x00750751, 0x007432D7, 0x0073615B,
    0x007292CD, 0x0071C71D, 0x0070FE3D, 0x0070381D, 0x006F74AF, 0x006EB3E5, 0x006DF5B1, 0x006D3A07,
    0x006C80DA, 0x006BCA1B, 0x006B15C1, 0x006A63BE, 0x0069B407, 0x00690691, 0x00685B50, 0x0067B23B,
    0x00670B46, 0x00666667, 0x0065C394, 0x006522C4, 0x006483EE, 0x0063E707, 0x00634C07, 0x0062B2E5,
    0x00621B98, 0x00618619, 0x0060F25E, 0x00606061, 0x005FD018, 0x005F417E, 0x005EB489, 0x005E2933,
    0x005D9F74, 0x005D1746, 0x005C90A2, 0x005C0B82, 0x005B87DE, 0x005B05B1, 0x005A84F4, 0x005A05A1,
    0x005987B2, 0x00590B22, 0x00588FEA, 0x00581606, 0x00579D6F, 0x00572621, 0x0056B016, 0x00563B49,
    0x0055C7B5, 0x00555556, 0x0054E426, 0x00547420, 0x00540541, 0x00539783, 0x00532AE3, 0x0052BF5B,
    0x005254E8, 0x0051EB86, 0x00518330, 0x00511BE2, 0x0050B599, 0x00505051, 0x004FEC05, 0x004F88B3,
    0x004F2657, 0x004EC4ED, 0x004E6471, 0x004E04E1, 0x004DA638, 0x004D4874, 0x004CEB92, 0x004C8F8E,
    0x004C3465, 0x004BDA13, 0x004B8098, 0x004B27EE, 0x004AD013, 0x004A7905, 0x004A22C1, 0x0049CD43,
    0x0049788A, 0x00492493, 0x0048D15A, 0x00487EDF, 0x00482D1D, 0x0047DC12, 0x00478BBD, 0x00473C1B,
    0x0046ED2A, 0x00469EE6, 0x0046514F, 0x00460461, 0x0045B81B, 0x00456C7A, 0x0045217D, 0x0044D721,
    0x00448D64, 0x00444445, 0x0043FBC1, 0x0043B3D6, 0x00436C83, 0x004325C6, 0x0042DF9C, 0x00429A05,
    0x004254FD, 0x00421085, 0x0041CC99, 0x00418938, 0x00414660, 0x00410411, 0x0040C247, 0x00408103,
    0x00404041, 0x00400001, 0x003FC040, 0x003F80FF, 0x003F423A, 0x003F03F1, 0x003EC622, 0x003E88CC,
    0x003E4BED, 0x003E0F84, 0x003DD390, 0x003D9810, 0x003D5D01, 0x003D2264, 0x003CE836, 0x003CAE76,
    0x003C7523, 0x003C3C3D, 0x003C03C1, 0x003BCBAE, 0x003B9404, 0x003B5CC1, 0x003B25E5, 0x003AEF6D,
    0x003AB95A, 0x003A83A9, 0x003A4E5A, 0x003A196C, 0x0039E4DD, 0x0039B0AE, 0x00397CDC, 0x00394967,
    0x0039164D, 0x0038E38F, 0x0038B12A, 0x00387F1F, 0x00384D6B, 0x00381C0F, 0x0037EB08, 0x0037BA58,
    0x003789FB, 0x003759F3, 0x00372A3D, 0x0036FAD9, 0x0036CBC6, 0x00369D04, 0x00366E91, 0x0036406D,
    0x00361297, 0x0035E50E, 0x0035B7D1, 0x00358AE1, 0x00355E3B, 0x003531DF, 0x003505CD, 0x0034DA04,
    0x0034AE83, 0x00348349, 0x00345856, 0x00342DA8, 0x00340341, 0x0033D91E, 0x0033AF3F, 0x003385A3,
    0x00335C4A, 0x00333334, 0x00330A5F, 0x0032E1CA, 0x0032B977, 0x00329162, 0x0032698D, 0x003241F7,
    0x00321A9F, 0x0031F384, 0x0031CCA5, 0x0031A604, 0x00317F9E, 0x00315973, 0x00313382, 0x00310DCC,
    0x0030E850, 0x0030C30D, 0x00309E02, 0x0030792F, 0x00305495, 0x00303031, 0x00300C04, 0x002FE80C,
    0x002FC44B, 0x002FA0BF, 0x002F7D68, 0x002F5A45, 0x002F3755, 0x002F149A, 0x002EF211, 0x002ECFBA,
    0x002EAD96, 0x002E8BA3, 0x002E69E2, 0x002E4851, 0x002E26F1, 0x002E05C1, 0x002DE4C1, 0x002DC3EF,
    0x002DA34D, 0x002D82D9, 0x002D6293, 0x002D427A, 0x002D228F, 0x002D02D1, 0x002CE33F, 0x002CC3D9,
    0x002CA4A0, 0x002C8591, 0x002C66AE, 0x002C47F5, 0x002C2967, 0x002C0B03, 0x002BECC9, 0x002BCEB8,
    0x002BB0D0, 0x002B9311, 0x002B757A, 0x002B580B, 0x002B3AC4, 0x002B1DA5, 0x002B00AD, 0x002AE3DB,
    0x002AC730, 0x002AAAAB, 0x002A8E4C, 0x002A7213, 0x002A55FF, 0x002A3A10, 0x002A1E46, 0x002A02A1,
    0x0029E71F, 0x0029CBC2, 0x0029B088, 0x00299572, 0x00297A7E, 0x00295FAE, 0x00294500, 0x00292A74,
    0x0029100B, 0x0028F5C3, 0x0028DB9D, 0x0028C198, 0x0028A7B4, 0x00288DF1, 0x0028744F, 0x00285ACD,
    0x0028416B, 0x00282829, 0x00280F06, 0x0027F603, 0x0027DD1F, 0x0027C45A, 0x0027ABB4, 0x0027932C,
    0x00277AC2, 0x00276277, 0x00274A49, 0x00273239, 0x00271A46, 0x00270271, 0x0026EAB8, 0x0026D31C,
    0x0026BB9D, 0x0026A43A, 0x00268CF4, 0x002675C9, 0x00265EBA, 0x002647C7, 0x002630EF, 0x00261A33,
    0x00260391, 0x0025ED0A, 0x0025D69E, 0x0025C04C, 0x0025AA15, 0x002593F7, 0x00257DF4, 0x0025680A,
    0x0025523A, 0x00253C83, 0x002526E5, 0x00251161, 0x0024FBF5, 0x0024E6A2, 0x0024D167, 0x0024BC45,
    0x0024A73B, 0x0024924A, 0x00247D70, 0x002468AD, 0x00245403, 0x00243F70, 0x00242AF4, 0x0024168F,
    0x00240241, 0x0023EE09, 0x0023D9E9, 0x0023C5DF, 0x0023B1EB, 0x00239E0E, 0x00238A46, 0x00237695,
    0x002362F9, 0x00234F73, 0x00233C03, 0x002328A8, 0x00231562, 0x00230231, 0x0022EF15, 0x0022DC0E,
    0x0022C91B, 0x0022B63D, 0x0022A374, 0x002290BF, 0x00227E1E, 0x00226B91, 0x00225918, 0x002246B2,
    0x00223461, 0x00222223, 0x00220FF8, 0x0021FDE1, 0x0021EBDC, 0x0021D9EB, 0x0021C80D, 0x0021B642,
    0x0021A489, 0x002192E3, 0x00218150, 0x00216FCE, 0x00215E5F, 0x00214D03, 0x00213BB8, 0x00212A7F,
    0x00211958, 0x00210843, 0x0020F73F, 0x0020E64D, 0x0020D56C, 0x0020C49C, 0x0020B3DE, 0x0020A330,
    0x00209294, 0x00208209, 0x0020718E, 0x00206124, 0x002050CA, 0x00204082, 0x00203049, 0x00202021,
    0x00201009, 0x00200001, 0x001FF008, 0x001FE020, 0x001FD048, 0x001FC080, 0x001FB0C7, 0x001FA11D,
    0x001F9183, 0x001F81F9, 0x001F727D, 0x001F6311, 0x001F53B4, 0x001F4466, 0x001F3527, 0x001F25F7,
    0x001F16D5, 0x001F07C2, 0x001EF8BE, 0x001EE9C8, 0x001EDAE1, 0x001ECC08, 0x001EBD3D, 0x001EAE81,
    0x001E9FD3, 0x001E9132, 0x001E82A0, 0x001E741B, 0x001E65A4, 0x001E573B, 0x001E48E0, 0x001E3A92,
    0x001E2C52, 0x001E1E1F, 0x001E0FF9, 0x001E01E1, 0x001DF3D5, 0x001DE5D7, 0x001DD7E6, 0x001DCA02,
    0x001DBC2B, 0x001DAE61, 0x001DA0A3, 0x001D92F3, 0x001D854E, 0x001D77B7, 0x001D6A2C, 0x001D5CAD,
    0x001D4F3B, 0x001D41D5, 0x001D347B, 0x001D272D, 0x001D19EC, 0x001D0CB6, 0x001CFF8D, 0x001CF26F,
    0x001CE55D, 0x001CD857, 0x001CCB5D, 0x001CBE6E, 0x001CB18B, 0x001CA4B4, 0x001C97E7, 0x001C8B27,
    0x001C7E72, 0x001C71C8, 0x001C6529, 0x001C5895, 0x001C4C0D, 0x001C3F90, 0x001C331D, 0x001C26B6,
    0x001C1A59, 0x001C0E08, 0x001C01C1, 0x001BF584, 0x001BE953, 0x001BDD2C, 0x001BD110, 0x001BC4FE,
    0x001BB8F7, 0x001BACFA, 0x001BA107, 0x001B951F, 0x001B8941, 0x001B7D6D, 0x001B71A3, 0x001B65E3,
    0x001B5A2E, 0x001B4E82, 0x001B42E1, 0x001B3749, 0x001B2BBB, 0x001B2037, 0x001B14BC, 0x001B094C,
    0x001AFDE5, 0x001AF287, 0x001AE733, 0x001ADBE9, 0x001AD0A8, 0x001AC571, 0x001ABA42, 0x001AAF1E,
    0x001AA402, 0x001A98F0, 0x001A8DE7, 0x001A82E7, 0x001A77F0, 0x001A6D02, 0x001A621D, 0x001A5742,
    0x001A4C6F, 0x001A41A5, 0x001A36E3, 0x001A2C2B, 0x001A217B, 0x001A16D4, 0x001A0C36, 0x001A01A1,
    0x0019F714, 0x0019EC8F, 0x0019E213, 0x0019D7A0, 0x0019CD35, 0x0019C2D2, 0x0019B877, 0x0019AE25,
    0x0019A3DC, 0x0019999A, 0x00198F61, 0x00198530, 0x00197B06, 0x001970E5, 0x001966CD, 0x00195CBC,
    0x001952B3, 0x001948B1, 0x00193EB8, 0x001934C7, 0x00192ADE, 0x001920FC, 0x00191722, 0x00190D50,
    0x00190385, 0x0018F9C2, 0x0018F007, 0x0018E653, 0x0018DCA7, 0x0018D302, 0x0018C965, 0x0018BFCF,
    0x0018B641, 0x0018ACBA, 0x0018A33A, 0x001899C1, 0x00189050, 0x001886E6, 0x00187D84, 0x00187428,
    0x00186AD4, 0x00186187, 0x00185840, 0x00184F01, 0x001845C9, 0x00183C98, 0x0018336E, 0x00182A4B,
    0x0018212E, 0x00181819, 0x00180F0A, 0x00180602, 0x0017FD01, 0x0017F406, 0x0017EB13, 0x0017E226,
    0x0017D93F, 0x0017D060, 0x0017C787, 0x0017BEB4, 0x0017B5E8, 0x0017AD23, 0x0017A464, 0x00179BAB,
    0x001792F9, 0x00178A4D, 0x001781A8, 0x00177909, 0x00177070, 0x001767DD, 0x00175F51, 0x001756CB,
    0x00174E4C, 0x001745D2, 0x00173D5F, 0x001734F1, 0x00172C8A, 0x00172429, 0x00171BCE, 0x00171379,
    0x00170B2A, 0x001702E1, 0x0016FA9E, 0x0016F261, 0x0016EA29, 0x0016E1F8, 0x0016D9CC, 0x0016D1A7,
    0x0016C987, 0x0016C16D, 0x0016B958, 0x0016B14A, 0x0016A941, 0x0016A13D, 0x00169940, 0x00169148,
    0x00168955, 0x00168169, 0x00167981, 0x001671A0, 0x001669C4, 0x001661ED, 0x00165A1C, 0x00165250,
    0x00164A8A, 0x001642C9, 0x00163B0D, 0x00163357, 0x00162BA6, 0x001623FB, 0x00161C55, 0x001614B4,
    0x00160D18, 0x00160582, 0x0015FDF1, 0x0015F665, 0x0015EEDE, 0x0015E75C, 0x0015DFE0, 0x0015D868,
    0x0015D0F6, 0x0015C989, 0x0015C220, 0x0015BABD, 0x0015B35F, 0x0015AC06, 0x0015A4B2, 0x00159D62,
    0x00159618, 0x00158ED3, 0x00158792, 0x00158057, 0x00157920, 0x001571EE, 0x00156AC1, 0x00156398,
    0x00155C75, 0x00155556, 0x00154E3C, 0x00154726, 0x00154016, 0x0015390A, 0x00153202, 0x00152B00,
    0x00152402, 0x00151D08, 0x00151614, 0x00150F23, 0x00150838, 0x00150151, 0x0014FA6E, 0x0014F390,
    0x0014ECB6, 0x0014E5E1, 0x0014DF10, 0x0014D844, 0x0014D17C, 0x0014CAB9, 0x0014C3FA, 0x0014BD3F,
    0x0014B689, 0x0014AFD7, 0x0014A929, 0x0014A280, 0x00149BDB, 0x0014953A, 0x00148E9E, 0x00148806,
    0x00148172, 0x00147AE2, 0x00147456, 0x00146DCF, 0x0014674B, 0x001460CC, 0x00145A51, 0x001453DA,
    0x00144D68, 0x001446F9, 0x0014408E, 0x00143A28, 0x001433C5, 0x00142D67, 0x0014270C, 0x001420B6,
    0x00141A63, 0x00141415, 0x00140DCA, 0x00140783, 0x00140141, 0x0013FB02, 0x0013F4C7, 0x0013EE90,
    0x0013E85D, 0x0013E22D, 0x0013DC02, 0x0013D5DA, 0x0013CFB6, 0x0013C996, 0x0013C37A, 0x0013BD61,
    0x0013B74D, 0x0013B13C, 0x0013AB2E, 0x0013A525, 0x00139F1F, 0x0013991D, 0x0013931E, 0x00138D23,
    0x0013872C, 0x00138139, 0x00137B49, 0x0013755C, 0x00136F74, 0x0013698E, 0x001363AD, 0x00135DCF,
    0x001357F4, 0x0013521D, 0x00134C4A, 0x0013467A, 0x001340AE, 0x00133AE5, 0x0013351F, 0x00132F5D,
    0x0013299F, 0x001323E4, 0x00131E2C, 0x00131878, 0x001312C7, 0x00130D1A, 0x0013076F, 0x001301C9,
    0x0012FC25, 0x0012F685, 0x0012F0E9, 0x0012EB4F, 0x0012E5B9, 0x0012E026, 0x0012DA97, 0x0012D50B,
    0x0012CF82, 0x0012C9FC, 0x0012C479, 0x0012BEFA, 0x0012B97E, 0x0012B405, 0x0012AE90, 0x0012A91D,
    0x0012A3AE, 0x00129E42, 0x001298D9, 0x00129373, 0x00128E10, 0x001288B1, 0x00128354, 0x00127DFB,
    0x001278A4, 0x00127351, 0x00126E01, 0x001268B4, 0x0012636A, 0x00125E23, 0x001258DF, 0x0012539E,
    0x00124E60, 0x00124925, 0x001243ED, 0x00123EB8, 0x00123986, 0x00123457, 0x00122F2B, 0x00122A02,
    0x001224DB, 0x00121FB8, 0x00121A98, 0x0012157A, 0x0012105F, 0x00120B48, 0x00120633, 0x00120121,
    0x0011FC11, 0x0011F705, 0x0011F1FB, 0x0011ECF5, 0x0011E7F1, 0x0011E2F0, 0x0011DDF1, 0x0011D8F6,
    0x0011D3FD, 0x0011CF07, 0x0011CA14, 0x0011C523, 0x0011C036, 0x0011BB4B, 0x0011B662, 0x0011B17D,
    0x0011AC9A, 0x0011A7BA, 0x0011A2DC, 0x00119E02, 0x00119929, 0x00119454, 0x00118F81, 0x00118AB1,
    0x001185E3, 0x00118119, 0x00117C50, 0x0011778B, 0x001172C8, 0x00116E07, 0x00116949, 0x0011648E,
    0x00115FD5, 0x00115B1F, 0x0011566B, 0x001151BA, 0x00114D0C, 0x00114860, 0x001143B6, 0x00113F0F,
    0x00113A6B, 0x001135C9, 0x00113129, 0x00112C8C, 0x001127F1, 0x00112359, 0x00111EC4, 0x00111A31,
    0x001115A0, 0x00111112, 0x00110C86, 0x001107FC, 0x00110375, 0x0010FEF1, 0x0010FA6E, 0x0010F5EE,
    0x0010F171, 0x0010ECF6, 0x0010E87D, 0x0010E407, 0x0010DF93, 0x0010DB21, 0x0010D6B2, 0x0010D245,
    0x0010CDDA, 0x0010C972, 0x0010C50C, 0x0010C0A8, 0x0010BC47, 0x0010B7E7, 0x0010B38B, 0x0010AF30,
    0x0010AAD8, 0x0010A682, 0x0010A22E, 0x00109DDC, 0x0010998D, 0x00109540, 0x001090F5, 0x00108CAC,
    0x00108866, 0x00108422, 0x00107FE0, 0x00107BA0, 0x00107762, 0x00107327, 0x00106EED, 0x00106AB6,
    0x00106681, 0x0010624E, 0x00105E1E, 0x001059EF, 0x001055C3, 0x00105198, 0x00104D70, 0x0010494A,
    0x00104526, 0x00104105, 0x00103CE5, 0x001038C7, 0x001034AC, 0x00103092, 0x00102C7B, 0x00102865,
    0x00102452, 0x00102041, 0x00101C32, 0x00101825, 0x0010141A, 0x00101011, 0x00100C0A, 0x00100805,
    0x00100402,
];

// ===========================================================================
// sub_563BD0: table slot gate (12-byte stride, active dword then byte flag)
// ===========================================================================

/// Bit i = `dword_9F0038[3*i] != 0` for each dump.
pub const R600T_9F0038_ACTIVE_MASK: [u64; 7] = [0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x1, 0xFF];

/// Bit i = `byte_9F0040[12*i] != 0` for each dump (all zero in 7/7).
pub const R600T_9F0040_FLAG_MASK: [u64; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];

/// `dword_9F0038[3*i]` for i=0: first slot pointer per dump.
pub const R600T_9F0038_PTR0: [u32; 7] = [
    0x0634EA28, 0x039C69C8, 0x03A76D58, 0x039DEA28, 0x039C5490, 0x068714C8, 0x039469C8,
];

/// `dword_9F0038[3*i+1]` for i=0 (equals PTR0 in 7/7).
pub const R600T_9F0038_PAIR0: [u32; 7] = [
    0x0634EA28, 0x039C69C8, 0x03A76D58, 0x039DEA28, 0x039C5490, 0x068714C8, 0x039469C8,
];

/// `dword_9F0038[3*i+2]` for i=0 (zero in 7/7).
pub const R600T_9F0038_THIRD0: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

// ===========================================================================
// sub_5464B0: WaitForMultipleObjectsEx wrapper -> HANDLE or NULL
// ===========================================================================

/// `dword_9E6D10`: single-event handle waited on by sub_546A20/546B10.
pub const R600T_WAIT_HANDLE_9E6D10: [u32; 7] = [
    0x00000B74, 0x00000AD8, 0x00000AD8, 0x00000AD8, 0x00000AD8, 0x00000AA0, 0x00000AA8,
];
/// `dword_9E6D34`: gate word (0x80 in 7/7).
pub const R600T_WAIT_GATE_9E6D34: [u32; 7] = [
    0x00000080, 0x00000080, 0x00000080, 0x00000080, 0x00000080, 0x00000080, 0x00000080,
];
/// `dword_9E6D50`: successful-wait counter (+1 vs 9E6D54 except dialog +3).
pub const R600T_WAIT_COUNT_9E6D50: [u32; 7] = [
    0x00000FE3, 0x00000F79, 0x00000F7B, 0x000011B0, 0x000011B0, 0x0000091B, 0x00001651,
];
/// `dword_9E6D54`: successful-wait counter, thousands of returns.
pub const R600T_WAIT_COUNT_9E6D54: [u32; 7] = [4066, 3960, 3962, 4527, 4527, 2328, 5712];
/// `dword_6813C0`: the other live event handle in these dumps.
pub const R600T_WAIT_HANDLE_6813C0: [u32; 7] = [
    0x00000DB8, 0x00000D1C, 0x00000D1C, 0x00000D1C, 0x00000D1C, 0x00000CF0, 0x00000D40,
];
/// IAT slot 0x58F680 (KERNEL32!WaitForMultipleObjectsEx from imports.json).
pub const R600T_WAIT_IAT_58F680: [u32; 7] = [
    0x761A3330, 0x761A3330, 0x761A3330, 0x761A3330, 0x761A3330, 0x76733330, 0x76733330,
];

// ===========================================================================
// sub_4EBB00: stride-28 dispatch-table key scan
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R600tDispatchEntry {
    /// Entry dword +0, compared with the key argument.
    pub key: u32,
    /// Entry dword +4; zero terminates the scan (real entries are non-zero).
    pub live: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct R600tDispatchTable {
    pub dump: &'static str,
    pub class: u8,
    /// Table pointer stored at `unk_68C870 + 48*class + 44`.
    pub ptr: u32,
    pub entries: &'static [R600tDispatchEntry],
}

pub const R600T_PF_C1: &[R600tDispatchEntry] = &[
    R600tDispatchEntry {
        key: 0x0068ECB4,
        live: 0x005943D6,
    },
    R600tDispatchEntry {
        key: 0x0068EDCC,
        live: 0x005943E5,
    },
    R600tDispatchEntry {
        key: 0x0068EEE4,
        live: 0x005943F4,
    },
    R600tDispatchEntry {
        key: 0x0068EFFC,
        live: 0x00594401,
    },
    R600tDispatchEntry {
        key: 0x0068F114,
        live: 0x00594413,
    },
    R600tDispatchEntry {
        key: 0x0068EB9C,
        live: 0x00594425,
    },
    R600tDispatchEntry {
        key: 0x00000000,
        live: 0x00000000,
    },
];

pub const R600T_PF_C8: &[R600tDispatchEntry] = &[
    R600tDispatchEntry {
        key: 0x00694894,
        live: 0x0059640C,
    },
    R600tDispatchEntry {
        key: 0x006949AC,
        live: 0x0059641E,
    },
    R600tDispatchEntry {
        key: 0x00694AC4,
        live: 0x00596430,
    },
    R600tDispatchEntry {
        key: 0x00694BDC,
        live: 0x00596440,
    },
    R600tDispatchEntry {
        key: 0x00694CF4,
        live: 0x0059644D,
    },
    R600tDispatchEntry {
        key: 0x00694E0C,
        live: 0x0059645C,
    },
    R600tDispatchEntry {
        key: 0x00694664,
        live: 0x0059646B,
    },
    R600tDispatchEntry {
        key: 0x00000000,
        live: 0x00000000,
    },
];

pub const R600T_PF_C9: &[R600tDispatchEntry] = &[
    R600tDispatchEntry {
        key: 0x0069A244,
        live: 0x00593F45,
    },
    R600tDispatchEntry {
        key: 0x0069CCEC,
        live: 0x00593F48,
    },
    R600tDispatchEntry {
        key: 0x0069A35C,
        live: 0x00593F4D,
    },
    R600tDispatchEntry {
        key: 0x0069A474,
        live: 0x00593F52,
    },
    R600tDispatchEntry {
        key: 0x0069A58C,
        live: 0x00593F57,
    },
    R600tDispatchEntry {
        key: 0x0069A6A4,
        live: 0x00593F5C,
    },
    R600tDispatchEntry {
        key: 0x0069A7BC,
        live: 0x00593F61,
    },
    R600tDispatchEntry {
        key: 0x0069A8D4,
        live: 0x00593F66,
    },
    R600tDispatchEntry {
        key: 0x0069A9EC,
        live: 0x00593F6B,
    },
    R600tDispatchEntry {
        key: 0x0069AB04,
        live: 0x00593F70,
    },
    R600tDispatchEntry {
        key: 0x0069AC1C,
        live: 0x00593F75,
    },
    R600tDispatchEntry {
        key: 0x0069AD34,
        live: 0x00593F7A,
    },
    R600tDispatchEntry {
        key: 0x0069CBD4,
        live: 0x00593F7F,
    },
    R600tDispatchEntry {
        key: 0x00000000,
        live: 0x00000000,
    },
];

pub const R600T_PF_C10: &[R600tDispatchEntry] = &[
    R600tDispatchEntry {
        key: 0x0069D37C,
        live: 0x00593E5F,
    },
    R600tDispatchEntry {
        key: 0x0069D264,
        live: 0x00593E65,
    },
    R600tDispatchEntry {
        key: 0x0069E4FC,
        live: 0x00593E6B,
    },
    R600tDispatchEntry {
        key: 0x0069E614,
        live: 0x00593E6F,
    },
    R600tDispatchEntry {
        key: 0x0069DC3C,
        live: 0x00593E73,
    },
    R600tDispatchEntry {
        key: 0x00000000,
        live: 0x00593E77,
    },
    R600tDispatchEntry {
        key: 0x0069DA0C,
        live: 0x00593E7B,
    },
    R600tDispatchEntry {
        key: 0x0069E09C,
        live: 0x00593E7F,
    },
    R600tDispatchEntry {
        key: 0x0069DF84,
        live: 0x00593E83,
    },
    R600tDispatchEntry {
        key: 0x0069EB8C,
        live: 0x00593E8A,
    },
    R600tDispatchEntry {
        key: 0x00000000,
        live: 0x00000000,
    },
];

pub const R600T_PF_C11: &[R600tDispatchEntry] = &[
    R600tDispatchEntry {
        key: 0x0069F564,
        live: 0x00593C61,
    },
    R600tDispatchEntry {
        key: 0x0069F67C,
        live: 0x00593C67,
    },
    R600tDispatchEntry {
        key: 0x0069F334,
        live: 0x00593C6D,
    },
    R600tDispatchEntry {
        key: 0x0069F44C,
        live: 0x00593C71,
    },
    R600tDispatchEntry {
        key: 0x0069F794,
        live: 0x00593C75,
    },
    R600tDispatchEntry {
        key: 0x0069F8AC,
        live: 0x00593C79,
    },
    R600tDispatchEntry {
        key: 0x0069F9C4,
        live: 0x00593C7D,
    },
    R600tDispatchEntry {
        key: 0x0069FBF4,
        live: 0x00593C81,
    },
    R600tDispatchEntry {
        key: 0x0069F21C,
        live: 0x00593C85,
    },
    R600tDispatchEntry {
        key: 0x006A0C5C,
        live: 0x00593C89,
    },
    R600tDispatchEntry {
        key: 0x006A0D74,
        live: 0x00593C8D,
    },
    R600tDispatchEntry {
        key: 0x006A0E8C,
        live: 0x00593C91,
    },
    R600tDispatchEntry {
        key: 0x006A10BC,
        live: 0x00593C95,
    },
    R600tDispatchEntry {
        key: 0x006A0FA4,
        live: 0x00593C99,
    },
    R600tDispatchEntry {
        key: 0x006A197C,
        live: 0x00593C9D,
    },
    R600tDispatchEntry {
        key: 0x006A1A94,
        live: 0x00593CA1,
    },
    R600tDispatchEntry {
        key: 0x006A1BAC,
        live: 0x00593CA5,
    },
    R600tDispatchEntry {
        key: 0x006A05CC,
        live: 0x00593CA9,
    },
    R600tDispatchEntry {
        key: 0x006A06E4,
        live: 0x00593CAD,
    },
    R600tDispatchEntry {
        key: 0x006A0A2C,
        live: 0x00593CB1,
    },
    R600tDispatchEntry {
        key: 0x006A0B44,
        live: 0x00593CB5,
    },
    R600tDispatchEntry {
        key: 0x006A07FC,
        live: 0x00593CB9,
    },
    R600tDispatchEntry {
        key: 0x006A0914,
        live: 0x00593CBD,
    },
    R600tDispatchEntry {
        key: 0x0069EFEC,
        live: 0x00593CC1,
    },
    R600tDispatchEntry {
        key: 0x006A0284,
        live: 0x00593CC4,
    },
    R600tDispatchEntry {
        key: 0x006A0054,
        live: 0x00593CC8,
    },
    R600tDispatchEntry {
        key: 0x00000000,
        live: 0x00000000,
    },
];

pub const R600T_PF_C13: &[R600tDispatchEntry] = &[
    R600tDispatchEntry {
        key: 0x006A5374,
        live: 0x00596EBE,
    },
    R600tDispatchEntry {
        key: 0x006A548C,
        live: 0x00596EC2,
    },
    R600tDispatchEntry {
        key: 0x006A4BCC,
        live: 0x00596ED7,
    },
    R600tDispatchEntry {
        key: 0x006A3FC4,
        live: 0x00596EDB,
    },
    R600tDispatchEntry {
        key: 0x006A40DC,
        live: 0x00596EF0,
    },
    R600tDispatchEntry {
        key: 0x006A41F4,
        live: 0x00596F06,
    },
    R600tDispatchEntry {
        key: 0x006A430C,
        live: 0x00596F1A,
    },
    R600tDispatchEntry {
        key: 0x006A4424,
        live: 0x00596F2F,
    },
    R600tDispatchEntry {
        key: 0x006A453C,
        live: 0x00596F43,
    },
    R600tDispatchEntry {
        key: 0x006A4654,
        live: 0x00596F58,
    },
    R600tDispatchEntry {
        key: 0x006A476C,
        live: 0x00596F6E,
    },
    R600tDispatchEntry {
        key: 0x006A4884,
        live: 0x00596F85,
    },
    R600tDispatchEntry {
        key: 0x006A499C,
        live: 0x00596F9D,
    },
    R600tDispatchEntry {
        key: 0x00000000,
        live: 0x00000000,
    },
];

pub const R600T_PF_C20: &[R600tDispatchEntry] = &[
    R600tDispatchEntry {
        key: 0x0068ECB4,
        live: 0x005943D6,
    },
    R600tDispatchEntry {
        key: 0x0068EDCC,
        live: 0x005943E5,
    },
    R600tDispatchEntry {
        key: 0x0068EEE4,
        live: 0x005943F4,
    },
    R600tDispatchEntry {
        key: 0x0068EFFC,
        live: 0x00594401,
    },
    R600tDispatchEntry {
        key: 0x0068F114,
        live: 0x00594413,
    },
    R600tDispatchEntry {
        key: 0x0068EB9C,
        live: 0x00594425,
    },
    R600tDispatchEntry {
        key: 0x00000000,
        live: 0x00000000,
    },
];

pub const R600T_PF_C23: &[R600tDispatchEntry] = &[
    R600tDispatchEntry {
        key: 0x006B3924,
        live: 0x00596536,
    },
    R600tDispatchEntry {
        key: 0x006B3A3C,
        live: 0x0059653F,
    },
    R600tDispatchEntry {
        key: 0x006B475C,
        live: 0x0059654D,
    },
    R600tDispatchEntry {
        key: 0x00000000,
        live: 0x00000000,
    },
];

pub const R600T_PF_C25: &[R600tDispatchEntry] = &[
    R600tDispatchEntry {
        key: 0x006BA454,
        live: 0x005978F4,
    },
    R600tDispatchEntry {
        key: 0x006BA33C,
        live: 0x005978FA,
    },
    R600tDispatchEntry {
        key: 0x006BB05C,
        live: 0x00597900,
    },
    R600tDispatchEntry {
        key: 0x006BB174,
        live: 0x00597904,
    },
    R600tDispatchEntry {
        key: 0x006BA9CC,
        live: 0x00597908,
    },
    R600tDispatchEntry {
        key: 0x006BB28C,
        live: 0x0059790C,
    },
    R600tDispatchEntry {
        key: 0x006BB3A4,
        live: 0x00597911,
    },
    R600tDispatchEntry {
        key: 0x006BB4BC,
        live: 0x00597916,
    },
    R600tDispatchEntry {
        key: 0x006BB5D4,
        live: 0x0059791B,
    },
    R600tDispatchEntry {
        key: 0x006BB6EC,
        live: 0x00597920,
    },
    R600tDispatchEntry {
        key: 0x00000000,
        live: 0x00000000,
    },
];

pub const R600T_PF_C26: &[R600tDispatchEntry] = &[
    R600tDispatchEntry {
        key: 0x006BC754,
        live: 0x00593FC8,
    },
    R600tDispatchEntry {
        key: 0x006BC63C,
        live: 0x00593FCE,
    },
    R600tDispatchEntry {
        key: 0x006BC40C,
        live: 0x00593FD4,
    },
    R600tDispatchEntry {
        key: 0x006BC524,
        live: 0x00593FD8,
    },
    R600tDispatchEntry {
        key: 0x006BCCCC,
        live: 0x00593FDC,
    },
    R600tDispatchEntry {
        key: 0x006BC984,
        live: 0x00593FE0,
    },
    R600tDispatchEntry {
        key: 0x006BC86C,
        live: 0x00593FE4,
    },
    R600tDispatchEntry {
        key: 0x006BCA9C,
        live: 0x00593FE8,
    },
    R600tDispatchEntry {
        key: 0x006BCBB4,
        live: 0x00593FEC,
    },
    R600tDispatchEntry {
        key: 0x006BCDE4,
        live: 0x00593FF0,
    },
    R600tDispatchEntry {
        key: 0x006BCEFC,
        live: 0x00593FF5,
    },
    R600tDispatchEntry {
        key: 0x006BD014,
        live: 0x00593FFA,
    },
    R600tDispatchEntry {
        key: 0x006BD12C,
        live: 0x00593FFF,
    },
    R600tDispatchEntry {
        key: 0x006BD244,
        live: 0x00594004,
    },
    R600tDispatchEntry {
        key: 0x006BD58C,
        live: 0x00594009,
    },
    R600tDispatchEntry {
        key: 0x006BD474,
        live: 0x00594015,
    },
    R600tDispatchEntry {
        key: 0x006BD35C,
        live: 0x00594019,
    },
    R600tDispatchEntry {
        key: 0x00000000,
        live: 0x00000000,
    },
];

pub const R600T_PF_C27: &[R600tDispatchEntry] = &[
    R600tDispatchEntry {
        key: 0x006BE2AC,
        live: 0x00597D67,
    },
    R600tDispatchEntry {
        key: 0x00000000,
        live: 0x00000000,
    },
];

pub const R600T_PF_C29: &[R600tDispatchEntry] = &[
    R600tDispatchEntry {
        key: 0x006C0D54,
        live: 0x00593EA7,
    },
    R600tDispatchEntry {
        key: 0x006C0E6C,
        live: 0x00593EAD,
    },
    R600tDispatchEntry {
        key: 0x006C11B4,
        live: 0x00593EB3,
    },
    R600tDispatchEntry {
        key: 0x006C12CC,
        live: 0x00593EB7,
    },
    R600tDispatchEntry {
        key: 0x006C109C,
        live: 0x00593EBB,
    },
    R600tDispatchEntry {
        key: 0x00000000,
        live: 0x00000000,
    },
];

pub const R600T_DLG_C0: &[R600tDispatchEntry] = &[
    R600tDispatchEntry {
        key: 0x0068DC4C,
        live: 0x00597AC6,
    },
    R600tDispatchEntry {
        key: 0x0068DD64,
        live: 0x00597ACA,
    },
    R600tDispatchEntry {
        key: 0x0068DB34,
        live: 0x00597ACE,
    },
    R600tDispatchEntry {
        key: 0x0068DF94,
        live: 0x00597AE2,
    },
    R600tDispatchEntry {
        key: 0x0068E0AC,
        live: 0x00597AF7,
    },
    R600tDispatchEntry {
        key: 0x0068E1C4,
        live: 0x00597B08,
    },
    R600tDispatchEntry {
        key: 0x00000000,
        live: 0x00597B0C,
    },
    R600tDispatchEntry {
        key: 0x00000000,
        live: 0x00000000,
    },
];

pub const R600T_DLG_C1: &[R600tDispatchEntry] = &[
    R600tDispatchEntry {
        key: 0x006904C4,
        live: 0x005946B7,
    },
    R600tDispatchEntry {
        key: 0x0068EFFC,
        live: 0x005946BF,
    },
    R600tDispatchEntry {
        key: 0x0068EEE4,
        live: 0x005946C5,
    },
    R600tDispatchEntry {
        key: 0x0068EDCC,
        live: 0x005946CB,
    },
    R600tDispatchEntry {
        key: 0x0068F9D4,
        live: 0x005946CF,
    },
    R600tDispatchEntry {
        key: 0x0068FAEC,
        live: 0x005946D8,
    },
    R600tDispatchEntry {
        key: 0x0068FC04,
        live: 0x005946E1,
    },
    R600tDispatchEntry {
        key: 0x0068FD1C,
        live: 0x005946EA,
    },
    R600tDispatchEntry {
        key: 0x0068FE34,
        live: 0x005946F3,
    },
    R600tDispatchEntry {
        key: 0x0068FF4C,
        live: 0x005946FC,
    },
    R600tDispatchEntry {
        key: 0x0068FF4C,
        live: 0x00594700,
    },
    R600tDispatchEntry {
        key: 0x0068FF4C,
        live: 0x00594704,
    },
    R600tDispatchEntry {
        key: 0x0068FF4C,
        live: 0x00594708,
    },
    R600tDispatchEntry {
        key: 0x00000000,
        live: 0x00000000,
    },
];

pub const R600T_DLG_C2: &[R600tDispatchEntry] = &[
    R600tDispatchEntry {
        key: 0x00691414,
        live: 0x00597253,
    },
    R600tDispatchEntry {
        key: 0x0069152C,
        live: 0x00597263,
    },
    R600tDispatchEntry {
        key: 0x00690D84,
        live: 0x00597274,
    },
    R600tDispatchEntry {
        key: 0x00690E9C,
        live: 0x00597289,
    },
    R600tDispatchEntry {
        key: 0x00690FB4,
        live: 0x0059729F,
    },
    R600tDispatchEntry {
        key: 0x00000000,
        live: 0x00000000,
    },
];

pub const R600T_DLG_C3: &[R600tDispatchEntry] = &[
    R600tDispatchEntry {
        key: 0x006933CC,
        live: 0x005972B4,
    },
    R600tDispatchEntry {
        key: 0x006934E4,
        live: 0x005972C4,
    },
    R600tDispatchEntry {
        key: 0x00692D3C,
        live: 0x005972D5,
    },
    R600tDispatchEntry {
        key: 0x00692E54,
        live: 0x005972EA,
    },
    R600tDispatchEntry {
        key: 0x00692F6C,
        live: 0x00597300,
    },
    R600tDispatchEntry {
        key: 0x006935FC,
        live: 0x00597315,
    },
    R600tDispatchEntry {
        key: 0x00693714,
        live: 0x00597325,
    },
    R600tDispatchEntry {
        key: 0x00000000,
        live: 0x00000000,
    },
];

pub const R600T_DLG_C8: &[R600tDispatchEntry] = &[
    R600tDispatchEntry {
        key: 0x0069828C,
        live: 0x00593D94,
    },
    R600tDispatchEntry {
        key: 0x00698174,
        live: 0x00593D9A,
    },
    R600tDispatchEntry {
        key: 0x00699524,
        live: 0x00593DA0,
    },
    R600tDispatchEntry {
        key: 0x0069963C,
        live: 0x00593DA4,
    },
    R600tDispatchEntry {
        key: 0x006986EC,
        live: 0x00593DA8,
    },
    R600tDispatchEntry {
        key: 0x0069891C,
        live: 0x00593DAC,
    },
    R600tDispatchEntry {
        key: 0x00698FAC,
        live: 0x00593DB0,
    },
    R600tDispatchEntry {
        key: 0x00698E94,
        live: 0x00593DB4,
    },
    R600tDispatchEntry {
        key: 0x00698804,
        live: 0x00593DB8,
    },
    R600tDispatchEntry {
        key: 0x00000000,
        live: 0x00000000,
    },
];

pub const R600T_DLG_C9: &[R600tDispatchEntry] = &[
    R600tDispatchEntry {
        key: 0x0069A244,
        live: 0x00593F45,
    },
    R600tDispatchEntry {
        key: 0x0069CCEC,
        live: 0x00593F48,
    },
    R600tDispatchEntry {
        key: 0x0069A35C,
        live: 0x00593F4D,
    },
    R600tDispatchEntry {
        key: 0x0069A474,
        live: 0x00593F52,
    },
    R600tDispatchEntry {
        key: 0x0069A58C,
        live: 0x00593F57,
    },
    R600tDispatchEntry {
        key: 0x0069A6A4,
        live: 0x00593F5C,
    },
    R600tDispatchEntry {
        key: 0x0069A7BC,
        live: 0x00593F61,
    },
    R600tDispatchEntry {
        key: 0x0069A8D4,
        live: 0x00593F66,
    },
    R600tDispatchEntry {
        key: 0x0069A9EC,
        live: 0x00593F6B,
    },
    R600tDispatchEntry {
        key: 0x0069AB04,
        live: 0x00593F70,
    },
    R600tDispatchEntry {
        key: 0x0069AC1C,
        live: 0x00593F75,
    },
    R600tDispatchEntry {
        key: 0x0069AD34,
        live: 0x00593F7A,
    },
    R600tDispatchEntry {
        key: 0x0069CBD4,
        live: 0x00593F7F,
    },
    R600tDispatchEntry {
        key: 0x00000000,
        live: 0x00000000,
    },
];

pub const R600T_DLG_C10: &[R600tDispatchEntry] = &[
    R600tDispatchEntry {
        key: 0x0069D37C,
        live: 0x00593E5F,
    },
    R600tDispatchEntry {
        key: 0x0069D264,
        live: 0x00593E65,
    },
    R600tDispatchEntry {
        key: 0x0069E4FC,
        live: 0x00593E6B,
    },
    R600tDispatchEntry {
        key: 0x0069E614,
        live: 0x00593E6F,
    },
    R600tDispatchEntry {
        key: 0x0069DC3C,
        live: 0x00593E73,
    },
    R600tDispatchEntry {
        key: 0x00000000,
        live: 0x00593E77,
    },
    R600tDispatchEntry {
        key: 0x0069DA0C,
        live: 0x00593E7B,
    },
    R600tDispatchEntry {
        key: 0x0069E09C,
        live: 0x00593E7F,
    },
    R600tDispatchEntry {
        key: 0x0069DF84,
        live: 0x00593E83,
    },
    R600tDispatchEntry {
        key: 0x0069EB8C,
        live: 0x00593E8A,
    },
    R600tDispatchEntry {
        key: 0x00000000,
        live: 0x00000000,
    },
];

pub const R600T_DLG_C11: &[R600tDispatchEntry] = &[
    R600tDispatchEntry {
        key: 0x0069F564,
        live: 0x00593C61,
    },
    R600tDispatchEntry {
        key: 0x0069F67C,
        live: 0x00593C67,
    },
    R600tDispatchEntry {
        key: 0x0069F334,
        live: 0x00593C6D,
    },
    R600tDispatchEntry {
        key: 0x0069F44C,
        live: 0x00593C71,
    },
    R600tDispatchEntry {
        key: 0x0069F794,
        live: 0x00593C75,
    },
    R600tDispatchEntry {
        key: 0x0069F8AC,
        live: 0x00593C79,
    },
    R600tDispatchEntry {
        key: 0x0069F9C4,
        live: 0x00593C7D,
    },
    R600tDispatchEntry {
        key: 0x0069FBF4,
        live: 0x00593C81,
    },
    R600tDispatchEntry {
        key: 0x0069F21C,
        live: 0x00593C85,
    },
    R600tDispatchEntry {
        key: 0x006A0C5C,
        live: 0x00593C89,
    },
    R600tDispatchEntry {
        key: 0x006A0D74,
        live: 0x00593C8D,
    },
    R600tDispatchEntry {
        key: 0x006A0E8C,
        live: 0x00593C91,
    },
    R600tDispatchEntry {
        key: 0x006A10BC,
        live: 0x00593C95,
    },
    R600tDispatchEntry {
        key: 0x006A0FA4,
        live: 0x00593C99,
    },
    R600tDispatchEntry {
        key: 0x006A197C,
        live: 0x00593C9D,
    },
    R600tDispatchEntry {
        key: 0x006A1A94,
        live: 0x00593CA1,
    },
    R600tDispatchEntry {
        key: 0x006A1BAC,
        live: 0x00593CA5,
    },
    R600tDispatchEntry {
        key: 0x006A05CC,
        live: 0x00593CA9,
    },
    R600tDispatchEntry {
        key: 0x006A06E4,
        live: 0x00593CAD,
    },
    R600tDispatchEntry {
        key: 0x006A0A2C,
        live: 0x00593CB1,
    },
    R600tDispatchEntry {
        key: 0x006A0B44,
        live: 0x00593CB5,
    },
    R600tDispatchEntry {
        key: 0x006A07FC,
        live: 0x00593CB9,
    },
    R600tDispatchEntry {
        key: 0x006A0914,
        live: 0x00593CBD,
    },
    R600tDispatchEntry {
        key: 0x0069EFEC,
        live: 0x00593CC1,
    },
    R600tDispatchEntry {
        key: 0x006A0284,
        live: 0x00593CC4,
    },
    R600tDispatchEntry {
        key: 0x006A0054,
        live: 0x00593CC8,
    },
    R600tDispatchEntry {
        key: 0x00000000,
        live: 0x00000000,
    },
];

pub const R600T_DLG_C13: &[R600tDispatchEntry] = &[
    R600tDispatchEntry {
        key: 0x006A5374,
        live: 0x00596EBE,
    },
    R600tDispatchEntry {
        key: 0x006A548C,
        live: 0x00596EC2,
    },
    R600tDispatchEntry {
        key: 0x006A4BCC,
        live: 0x00596ED7,
    },
    R600tDispatchEntry {
        key: 0x006A3FC4,
        live: 0x00596EDB,
    },
    R600tDispatchEntry {
        key: 0x006A40DC,
        live: 0x00596EF0,
    },
    R600tDispatchEntry {
        key: 0x006A41F4,
        live: 0x00596F06,
    },
    R600tDispatchEntry {
        key: 0x006A430C,
        live: 0x00596F1A,
    },
    R600tDispatchEntry {
        key: 0x006A4424,
        live: 0x00596F2F,
    },
    R600tDispatchEntry {
        key: 0x006A453C,
        live: 0x00596F43,
    },
    R600tDispatchEntry {
        key: 0x006A4654,
        live: 0x00596F58,
    },
    R600tDispatchEntry {
        key: 0x006A476C,
        live: 0x00596F6E,
    },
    R600tDispatchEntry {
        key: 0x006A4884,
        live: 0x00596F85,
    },
    R600tDispatchEntry {
        key: 0x006A499C,
        live: 0x00596F9D,
    },
    R600tDispatchEntry {
        key: 0x00000000,
        live: 0x00000000,
    },
];

pub const R600T_DLG_C20: &[R600tDispatchEntry] = &[
    R600tDispatchEntry {
        key: 0x006AEFDC,
        live: 0x005943D6,
    },
    R600tDispatchEntry {
        key: 0x006AF0F4,
        live: 0x005943E5,
    },
    R600tDispatchEntry {
        key: 0x006AF20C,
        live: 0x005943F4,
    },
    R600tDispatchEntry {
        key: 0x006AF324,
        live: 0x00594401,
    },
    R600tDispatchEntry {
        key: 0x006AF43C,
        live: 0x00594413,
    },
    R600tDispatchEntry {
        key: 0x006B015C,
        live: 0x00594425,
    },
    R600tDispatchEntry {
        key: 0x00000000,
        live: 0x00000000,
    },
];

pub const R600T_DLG_C23: &[R600tDispatchEntry] = &[
    R600tDispatchEntry {
        key: 0x006B3924,
        live: 0x00596536,
    },
    R600tDispatchEntry {
        key: 0x006B3A3C,
        live: 0x0059653F,
    },
    R600tDispatchEntry {
        key: 0x006B475C,
        live: 0x0059654D,
    },
    R600tDispatchEntry {
        key: 0x00000000,
        live: 0x00000000,
    },
];

pub const R600T_DLG_C25: &[R600tDispatchEntry] = &[
    R600tDispatchEntry {
        key: 0x006BA454,
        live: 0x005978F4,
    },
    R600tDispatchEntry {
        key: 0x006BA33C,
        live: 0x005978FA,
    },
    R600tDispatchEntry {
        key: 0x006BB05C,
        live: 0x00597900,
    },
    R600tDispatchEntry {
        key: 0x006BB174,
        live: 0x00597904,
    },
    R600tDispatchEntry {
        key: 0x006BA9CC,
        live: 0x00597908,
    },
    R600tDispatchEntry {
        key: 0x006BB28C,
        live: 0x0059790C,
    },
    R600tDispatchEntry {
        key: 0x006BB3A4,
        live: 0x00597911,
    },
    R600tDispatchEntry {
        key: 0x006BB4BC,
        live: 0x00597916,
    },
    R600tDispatchEntry {
        key: 0x006BB5D4,
        live: 0x0059791B,
    },
    R600tDispatchEntry {
        key: 0x006BB6EC,
        live: 0x00597920,
    },
    R600tDispatchEntry {
        key: 0x00000000,
        live: 0x00000000,
    },
];

pub const R600T_DLG_C26: &[R600tDispatchEntry] = &[
    R600tDispatchEntry {
        key: 0x006BC754,
        live: 0x00593FC8,
    },
    R600tDispatchEntry {
        key: 0x006BC63C,
        live: 0x00593FCE,
    },
    R600tDispatchEntry {
        key: 0x006BC40C,
        live: 0x00593FD4,
    },
    R600tDispatchEntry {
        key: 0x006BC524,
        live: 0x00593FD8,
    },
    R600tDispatchEntry {
        key: 0x006BCCCC,
        live: 0x00593FDC,
    },
    R600tDispatchEntry {
        key: 0x006BC984,
        live: 0x00593FE0,
    },
    R600tDispatchEntry {
        key: 0x006BC86C,
        live: 0x00593FE4,
    },
    R600tDispatchEntry {
        key: 0x006BCA9C,
        live: 0x00593FE8,
    },
    R600tDispatchEntry {
        key: 0x006BCBB4,
        live: 0x00593FEC,
    },
    R600tDispatchEntry {
        key: 0x006BCDE4,
        live: 0x00593FF0,
    },
    R600tDispatchEntry {
        key: 0x006BCEFC,
        live: 0x00593FF5,
    },
    R600tDispatchEntry {
        key: 0x006BD014,
        live: 0x00593FFA,
    },
    R600tDispatchEntry {
        key: 0x006BD12C,
        live: 0x00593FFF,
    },
    R600tDispatchEntry {
        key: 0x006BD244,
        live: 0x00594004,
    },
    R600tDispatchEntry {
        key: 0x006BD58C,
        live: 0x00594009,
    },
    R600tDispatchEntry {
        key: 0x006BD474,
        live: 0x00594015,
    },
    R600tDispatchEntry {
        key: 0x006BD35C,
        live: 0x00594019,
    },
    R600tDispatchEntry {
        key: 0x00000000,
        live: 0x00000000,
    },
];

pub const R600T_DLG_C27: &[R600tDispatchEntry] = &[
    R600tDispatchEntry {
        key: 0x006BE2AC,
        live: 0x00597D67,
    },
    R600tDispatchEntry {
        key: 0x00000000,
        live: 0x00000000,
    },
];

pub const R600T_DLG_C29: &[R600tDispatchEntry] = &[
    R600tDispatchEntry {
        key: 0x006C0D54,
        live: 0x00593EA7,
    },
    R600tDispatchEntry {
        key: 0x006C0E6C,
        live: 0x00593EAD,
    },
    R600tDispatchEntry {
        key: 0x006C11B4,
        live: 0x00593EB3,
    },
    R600tDispatchEntry {
        key: 0x006C12CC,
        live: 0x00593EB7,
    },
    R600tDispatchEntry {
        key: 0x006C109C,
        live: 0x00593EBB,
    },
    R600tDispatchEntry {
        key: 0x00000000,
        live: 0x00000000,
    },
];

pub const R600T_DISPATCH_PAIRFINAL: &[R600tDispatchTable] = &[
    R600tDispatchTable {
        dump: "pairfinal",
        class: 1,
        ptr: 0x005B2D2C,
        entries: R600T_PF_C1,
    },
    R600tDispatchTable {
        dump: "pairfinal",
        class: 8,
        ptr: 0x005B7654,
        entries: R600T_PF_C8,
    },
    R600tDispatchTable {
        dump: "pairfinal",
        class: 9,
        ptr: 0x005B27B0,
        entries: R600T_PF_C9,
    },
    R600tDispatchTable {
        dump: "pairfinal",
        class: 10,
        ptr: 0x005B25A8,
        entries: R600T_PF_C10,
    },
    R600tDispatchTable {
        dump: "pairfinal",
        class: 11,
        ptr: 0x005B2190,
        entries: R600T_PF_C11,
    },
    R600tDispatchTable {
        dump: "pairfinal",
        class: 13,
        ptr: 0x005B7E74,
        entries: R600T_PF_C13,
    },
    R600tDispatchTable {
        dump: "pairfinal",
        class: 20,
        ptr: 0x005B2D2C,
        entries: R600T_PF_C20,
    },
    R600tDispatchTable {
        dump: "pairfinal",
        class: 23,
        ptr: 0x005B781C,
        entries: R600T_PF_C23,
    },
    R600tDispatchTable {
        dump: "pairfinal",
        class: 25,
        ptr: 0x005B8328,
        entries: R600T_PF_C25,
    },
    R600tDispatchTable {
        dump: "pairfinal",
        class: 26,
        ptr: 0x005B2974,
        entries: R600T_PF_C26,
    },
    R600tDispatchTable {
        dump: "pairfinal",
        class: 27,
        ptr: 0x005B876C,
        entries: R600T_PF_C27,
    },
    R600tDispatchTable {
        dump: "pairfinal",
        class: 29,
        ptr: 0x005B2708,
        entries: R600T_PF_C29,
    },
];

pub const R600T_DISPATCH_DIALOG: &[R600tDispatchTable] = &[
    R600tDispatchTable {
        dump: "dialog",
        class: 0,
        ptr: 0x005B866C,
        entries: R600T_DLG_C0,
    },
    R600tDispatchTable {
        dump: "dialog",
        class: 1,
        ptr: 0x005B3640,
        entries: R600T_DLG_C1,
    },
    R600tDispatchTable {
        dump: "dialog",
        class: 2,
        ptr: 0x005B8008,
        entries: R600T_DLG_C2,
    },
    R600tDispatchTable {
        dump: "dialog",
        class: 3,
        ptr: 0x005B80B0,
        entries: R600T_DLG_C3,
    },
    R600tDispatchTable {
        dump: "dialog",
        class: 8,
        ptr: 0x005B2490,
        entries: R600T_DLG_C8,
    },
    R600tDispatchTable {
        dump: "dialog",
        class: 9,
        ptr: 0x005B27B0,
        entries: R600T_DLG_C9,
    },
    R600tDispatchTable {
        dump: "dialog",
        class: 10,
        ptr: 0x005B25A8,
        entries: R600T_DLG_C10,
    },
    R600tDispatchTable {
        dump: "dialog",
        class: 11,
        ptr: 0x005B2190,
        entries: R600T_DLG_C11,
    },
    R600tDispatchTable {
        dump: "dialog",
        class: 13,
        ptr: 0x005B7E74,
        entries: R600T_DLG_C13,
    },
    R600tDispatchTable {
        dump: "dialog",
        class: 20,
        ptr: 0x005B2D2C,
        entries: R600T_DLG_C20,
    },
    R600tDispatchTable {
        dump: "dialog",
        class: 23,
        ptr: 0x005B781C,
        entries: R600T_DLG_C23,
    },
    R600tDispatchTable {
        dump: "dialog",
        class: 25,
        ptr: 0x005B8328,
        entries: R600T_DLG_C25,
    },
    R600tDispatchTable {
        dump: "dialog",
        class: 26,
        ptr: 0x005B2974,
        entries: R600T_DLG_C26,
    },
    R600tDispatchTable {
        dump: "dialog",
        class: 27,
        ptr: 0x005B876C,
        entries: R600T_DLG_C27,
    },
    R600tDispatchTable {
        dump: "dialog",
        class: 29,
        ptr: 0x005B2708,
        entries: R600T_DLG_C29,
    },
];

// ===========================================================================
// sub_4ECA60: strict cursor-in-rectangle hit test
// ===========================================================================

/// `(dword_821B30, dword_821B34)` per dump: live cursor position.
pub const R600T_CURSOR: [[i32; 2]; 7] = [
    [365, 460],
    [365, 460],
    [365, 460],
    [365, 460],
    [365, 460],
    [359, 202],
    [56, 103],
];

/// `dword_8AF3F0..8AF3FC`: main hit rectangle (identical in 7/7).
pub const R600T_RECT_MAIN: [i32; 4] = [275, 119, 614, 239];
/// `dword_8AF408..8AF414`: second rectangle (identical in 7/7).
pub const R600T_RECT_SECOND: [i32; 4] = [275, 102, 614, 116];
/// `dword_8AF420 + 24*i` rows 0..7, six dwords each; first four are the rect.
pub const R600T_RECT_ROWS: [[i32; 4]; 8] = [
    [275, 123, 614, 137],
    [275, 137, 614, 151],
    [275, 151, 614, 165],
    [275, 165, 614, 179],
    [275, 179, 614, 193],
    [275, 193, 614, 207],
    [275, 207, 614, 221],
    [275, 221, 614, 235],
];

// ===========================================================================
// sub_5344E0: setstate(4, saved); _THRASH_clearwindow(); setstate(4, 0)
// ===========================================================================

pub const R600T_8287C8: [u32; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R600T_8287C0: [u32; 7] = [8, 8, 8, 8, 8, 8, 8];
/// `dword_9E8010` = _THRASH_clearwindow@0 pointer (vulkana base + 0x11D0).
pub const R600T_9E8010: [u32; 7] = [
    0x712211D0, 0x734711D0, 0x734711D0, 0x734711D0, 0x734711D0, 0x731911D0, 0x731911D0,
];
/// `dword_9E800C` = _THRASH_setstate@8 pointer (vulkana base + 0x1360).
pub const R600T_9E800C: [u32; 7] = [
    0x71221360, 0x73471360, 0x73471360, 0x73471360, 0x73471360, 0x73191360, 0x73191360,
];
/// `dword_9E7FDC` = _THRASH_window@4 pointer.
pub const R600T_9E7FDC: [u32; 7] = [
    0x71291CB0, 0x734E2420, 0x734E2420, 0x734E2420, 0x734E2420, 0x73201A20, 0x73201A20,
];
/// vulkana module base from each dump's module map.
pub const R600T_THRASH_BASE: [u32; 7] = [
    0x71220000, 0x73470000, 0x73470000, 0x73470000, 0x73470000, 0x73190000, 0x73190000,
];
/// `dword_5B2BA0`: last setstate value cached for id 4 (1 in five dumps, 0 in dialog/pause).
pub const R600T_5B2BA0: [u32; 7] = [1, 1, 1, 1, 1, 0, 0];

// ===========================================================================
// sub_54B19C: audio slot-state critical-section wrapper
// ===========================================================================

/// `byte_9EF370`: audio state initialised (1 in 7/7).
pub const R600T_9EF370: [u8; 7] = [1, 1, 1, 1, 1, 1, 1];
/// `byte_9EF374`: critical-section recursion count (0 in six dumps, 1 in dialog).
pub const R600T_9EF374: [u8; 7] = [0, 0, 0, 0, 0, 1, 0];
/// `dword_9EF372`: surrounding bytes; byte 2 at 0x9EF374 is the refcount.
pub const R600T_9EF372: [u32; 7] = [
    0x1000020, 0x1000020, 0x1000020, 0x1000020, 0x1000020, 0x10020, 0x1000020,
];
/// `dword_9EF380`: CRITICAL_SECTION pointer passed to Enter/LeaveCriticalSection.
pub const R600T_9EF380: [u32; 7] = [
    0x00B40E40, 0x001F0E40, 0x001F0E40, 0x028F0E40, 0x001F0E40, 0x00A80E40, 0x001F0E40,
];
/// `dword_9EF3B8` 32 slots, stride 100: dword +0 = slot id.
pub const R600T_9EF3B8_IDS: [[u32; 32]; 7] = [
    [
        0x000004A0, 0x00000421, 0x00000062, 0x00000443, 0x00000464, 0x00000485, 0x000004C6,
        0x000004E7, 0x00000508, 0x00000529, 0x0000054A, 0x0000056B, 0x0000058C, 0x000005AD,
        0x000005CE, 0x000005EF, 0x00000610, 0x00000631, 0x00000272, 0x00000293, 0x000002B4,
        0x000002D5, 0x000002F6, 0x00000317, 0x00000338, 0x00000359, 0x0000037A, 0x0000039B,
        0x000003BC, 0x000003DD, 0x000003FE, 0x0000041F,
    ],
    [
        0x000004A0, 0x00000041, 0x00000422, 0x00000443, 0x00000464, 0x00000485, 0x000004C6,
        0x000004E7, 0x00000508, 0x00000529, 0x0000054A, 0x0000056B, 0x0000058C, 0x000005AD,
        0x000005CE, 0x0000020F, 0x00000230, 0x00000251, 0x00000272, 0x00000293, 0x000002B4,
        0x000002D5, 0x000002F6, 0x00000317, 0x00000338, 0x00000359, 0x0000037A, 0x0000039B,
        0x000003BC, 0x000003DD, 0x000003FE, 0x0000041F,
    ],
    [
        0x000004A0, 0x00000041, 0x00000422, 0x00000443, 0x00000464, 0x00000485, 0x000004C6,
        0x000004E7, 0x00000508, 0x00000529, 0x0000054A, 0x0000056B, 0x0000058C, 0x000005AD,
        0x000005CE, 0x0000020F, 0x00000230, 0x00000251, 0x00000272, 0x00000293, 0x000002B4,
        0x000002D5, 0x000002F6, 0x00000317, 0x00000338, 0x00000359, 0x0000037A, 0x0000039B,
        0x000003BC, 0x000003DD, 0x000003FE, 0x0000041F,
    ],
    [
        0x000004A0, 0x00000421, 0x00000062, 0x00000443, 0x00000464, 0x00000485, 0x000004C6,
        0x000004E7, 0x00000508, 0x00000529, 0x0000054A, 0x0000056B, 0x0000058C, 0x000005AD,
        0x000005CE, 0x000005EF, 0x00000610, 0x00000631, 0x00000272, 0x00000293, 0x000002B4,
        0x000002D5, 0x000002F6, 0x00000317, 0x00000338, 0x00000359, 0x0000037A, 0x0000039B,
        0x000003BC, 0x000003DD, 0x000003FE, 0x0000041F,
    ],
    [
        0x000004A0, 0x00000421, 0x00000062, 0x00000443, 0x00000464, 0x00000485, 0x000004C6,
        0x000004E7, 0x00000508, 0x00000529, 0x0000054A, 0x0000056B, 0x0000058C, 0x000005AD,
        0x000005CE, 0x000005EF, 0x00000610, 0x00000251, 0x00000272, 0x00000293, 0x000002B4,
        0x000002D5, 0x000002F6, 0x00000317, 0x00000338, 0x00000359, 0x0000037A, 0x0000039B,
        0x000003BC, 0x000003DD, 0x000003FE, 0x0000041F,
    ],
    [
        0x00000020, 0x00000041, 0x00000062, 0x00000083, 0x000000A4, 0x000000C5, 0x000000E6,
        0x00000107, 0x00000128, 0x00000149, 0x0000016A, 0x0000018B, 0x000001AC, 0x000001CD,
        0x000001EE, 0x0000020F, 0x00000230, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x000004A0, 0x00000421, 0x00000442, 0x00000083, 0x00000464, 0x00000485, 0x000004C6,
        0x000004E7, 0x00000508, 0x00000529, 0x0000054A, 0x0000056B, 0x0000058C, 0x000005AD,
        0x000005CE, 0x000005EF, 0x00000610, 0x00000631, 0x00000272, 0x00000293, 0x000002B4,
        0x000002D5, 0x000002F6, 0x00000317, 0x00000338, 0x00000359, 0x0000037A, 0x0000039B,
        0x000003BC, 0x000003DD, 0x000003FE, 0x0000041F,
    ],
];
/// `byte_9EF3B8 + 100*i + 12` = slot state (sub_564F18 requires != 0).
pub const R600T_9EF3B8_STATE: [[u8; 32]; 7] = [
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
/// Bit i = `byte[9EF3B8+100*i+55] != 0`; all zero in 7/7.
pub const R600T_9EF3B8_B55_MASK: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];

// ===========================================================================
// Pure models
// ===========================================================================

/// `sub_41D960`: circular interval containment (both endpoints inclusive).
/// `sub_404360` calls it with `start = sar(dword[node],16)`,
/// `length = sar(dword[node+2],16)` and `wrap = dword_65A9D0`.
pub fn r600t_41d960(value: i32, start: i32, length: i32, wrap: i32) -> bool {
    let mut end = start.wrapping_add(length);
    if length < 0 {
        if end < 0 {
            end = end.wrapping_add(wrap);
        }
    } else if end >= wrap {
        end = end.wrapping_sub(wrap);
    }
    if end >= start {
        value >= start && value <= end
    } else {
        value >= start || value <= end
    }
}

/// Fields read by `sub_404360` from the 20-byte node written by `sub_407B10`:
/// `+2` is i16 `a6` (start) and `+4` is i16 `a7` (length).
pub fn r600t_404360_node_fields(node: &[u8; 20]) -> (i16, i16) {
    (
        i16::from_le_bytes([node[2], node[3]]),
        i16::from_le_bytes([node[4], node[5]]),
    )
}

/// `sub_404360` (a1 in EAX, ECX ignored). `node = *(u32*)(a1+0x774)`,
/// `progress = *(u32*)(a1+0xF8)`. The disassembly at 0x404380..0x404391 shows
/// the `sub_41D960` value argument is `*(u32*)(a1+0xF8)`; the Hex-Rays print
/// of `a1` there is wrong. `None` models the observed NULL node pointer.
pub fn r600t_404360(progress: u32, node: Option<&[u8; 20]>, wrap: i32) -> Option<bool> {
    let node = node?;
    let (start, length) = r600t_404360_node_fields(node);
    Some(r600t_41d960(
        progress as i32,
        i32::from(start),
        i32::from(length),
        wrap,
    ))
}

/// `sub_5687A0(a1, a2, a3)`: 32-step restoring division of the 64-bit
/// `(a2:a1)` by `a3`, returning the 32-bit quotient accumulator. The loop is
/// the literal disassembly at 0x5687B8..0x5687CF (unsigned compare, 32-bit
/// `a2` wrap). For `a2 < a3` and `a3 < 2^31` it equals `(a2:a1) / a3`.
pub fn r600t_5687a0(a1: u32, a2: u32, a3: u32) -> u32 {
    let mut hi = a2;
    let mut lo = a1;
    let mut q = 0u32;
    for _ in 0..32 {
        q = q.wrapping_mul(2);
        hi = (lo >> 31).wrapping_add(hi.wrapping_mul(2));
        lo = lo.wrapping_mul(2);
        if hi >= a3 {
            q = q.wrapping_add(1);
            hi = hi.wrapping_sub(a3);
        }
    }
    q
}

/// `sub_563BD0`: signed index guard (disasm `test eax,eax; jl` is lost in the
/// unsigned decompiled prototype), active dword at `9F0038+12*i`, flag byte at
/// `9F0040+12*i`: -8 / -8 / -18 / 0.
pub fn r600t_563bd0(index: i32, active: &[bool; 64], flag: &[u8; 64]) -> i32 {
    if index < 0 || index >= 0x40 {
        return -8;
    }
    let i = index as usize;
    if !active[i] {
        return -8;
    }
    if flag[i] != 0 {
        return -18;
    }
    0
}

/// `sub_5464B0`: return `handles[wait_result]` when `0 <= wait_result < count`,
/// otherwise NULL. (The `cmp ebx,0x102` at 0x5464CF is dead: `xor eax,eax`
/// follows it and both branches return 0.)
pub fn r600t_5464b0(count: i32, handles: &[u32], wait_result: i32) -> Option<u32> {
    if count <= 0 {
        return None;
    }
    if wait_result >= 0 && wait_result < count {
        handles.get(wait_result as usize).copied()
    } else {
        None
    }
}

/// `sub_4EBB00`: linear scan of stride-28 entries; dword +4 == 0 terminates
/// (return -1), dword +0 == key returns the index.
pub fn r600t_4ebb00(key: u32, table: &[R600tDispatchEntry]) -> i32 {
    for (i, e) in table.iter().enumerate() {
        if e.live == 0 {
            return -1;
        }
        if e.key == key {
            return i as i32;
        }
    }
    -1
}

/// `sub_4ECA60`: strict signed rectangle hit test against the live cursor
/// globals `(dword_821B30, dword_821B34)`. a5/a6 are never read by the body
/// (only [ebp+8]..[ebp+0x14] are used).
pub fn r600t_4eca60(
    gx: i32,
    gy: i32,
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    _a5: i32,
    _a6: i32,
) -> bool {
    a1 < gx && gx < a3 && a2 < gy && gy < a4
}

/// The a1 == 4 arm of `sub_469170`: if `*cache != value`, store it and return
/// `setstate(4, value)`; otherwise return 1 without calling setstate.
pub fn r600t_469170_id4<F: FnMut(u32, u32) -> u32>(
    cache: &mut u32,
    value: u32,
    setstate: &mut F,
) -> u32 {
    if *cache != value {
        *cache = value;
        setstate(4, value)
    } else {
        1
    }
}

/// `sub_5344E0`: setstate(4, saved); clearwindow(); return setstate(4, 0).
pub fn r600t_5344e0<F: FnMut(u32, u32) -> u32, G: FnMut()>(
    cache: &mut u32,
    saved: u32,
    setstate: &mut F,
    clearwindow: &mut G,
) -> u32 {
    let _ = r600t_469170_id4(cache, saved, setstate);
    clearwindow();
    r600t_469170_id4(cache, 0, setstate)
}

/// `sub_564F18`: slot = id & 0x1F; valid when state[slot] != 0 and ids[slot]
/// == id; negative id or any mismatch returns -8.
pub fn r600t_564f18(id: i32, ids: &[u32; 32], state: &[u8; 32]) -> i32 {
    if id < 0 {
        return -8;
    }
    let slot = (id as u32 & 0x1F) as usize;
    if state[slot] != 0 && ids[slot] == id as u32 {
        slot as i32
    } else {
        -8
    }
}

/// `sub_54B0B0` return value: -8 when the slot lookup fails, otherwise 0
/// (both post-lookup branches end in `xor edx,edx; mov eax,edx; ret`).
pub fn r600t_54b0b0_result(id: i32, ids: &[u32; 32], state: &[u8; 32]) -> i32 {
    if r600t_564f18(id, ids, state) < 0 {
        -8
    } else {
        0
    }
}

/// `sub_54B19C`: byte_9EF370 gate (-10), EnterCriticalSection + refcount
/// increment (`sub_54B904`), `sub_54B0B0(a1@eax, a2@edx)`, refcount decrement
/// + LeaveCriticalSection (`sub_54B91C`), return the work result. Returns
/// `(result, refcount_after)`.
pub fn r600t_54b19c(
    enabled: bool,
    id: i32,
    ids: &[u32; 32],
    state: &[u8; 32],
    refcount_before: i32,
) -> (i32, i32) {
    if !enabled {
        return (-10, refcount_before);
    }
    let locked = refcount_before.wrapping_add(1);
    let result = r600t_54b0b0_result(id, ids, state);
    let unlocked = locked.wrapping_sub(1);
    (result, unlocked)
}

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r600t_code_hashes_pin_the_same_eight_bodies_in_all_seven_dumps() {
        assert_eq!(R600T_404360_CODE.len(), 60);
        assert_eq!(R600T_5687A0_CODE.len(), 59);
        assert_eq!(R600T_563BD0_CODE.len(), 56);
        assert_eq!(R600T_5464B0_CODE.len(), 50);
        assert_eq!(R600T_4EBB00_CODE.len(), 49);
        assert_eq!(R600T_4ECA60_CODE.len(), 48);
        assert_eq!(R600T_5344E0_CODE.len(), 43);
        assert_eq!(R600T_54B19C_CODE.len(), 42);
        assert_eq!(r600t_fnv1a64(&R600T_404360_CODE), R600T_404360_FNV1A64);
        assert_eq!(r600t_fnv1a64(&R600T_5687A0_CODE), R600T_5687A0_FNV1A64);
        assert_eq!(r600t_fnv1a64(&R600T_563BD0_CODE), R600T_563BD0_FNV1A64);
        assert_eq!(r600t_fnv1a64(&R600T_5464B0_CODE), R600T_5464B0_FNV1A64);
        assert_eq!(r600t_fnv1a64(&R600T_4EBB00_CODE), R600T_4EBB00_FNV1A64);
        assert_eq!(r600t_fnv1a64(&R600T_4ECA60_CODE), R600T_4ECA60_FNV1A64);
        assert_eq!(r600t_fnv1a64(&R600T_5344E0_CODE), R600T_5344E0_FNV1A64);
        assert_eq!(r600t_fnv1a64(&R600T_54B19C_CODE), R600T_54B19C_FNV1A64);
        // A few instruction anchors from the disassembly.
        assert_eq!(&R600T_404360_CODE[0x31..0x34], &[0xE8, 0xCA, 0x95]);
        assert_eq!(&R600T_5464B0_CODE[0x0E..0x12], &[0x2E, 0xFF, 0x15, 0x80]);
        assert_eq!(&R600T_4ECA60_CODE[0x1F..0x23], &[0x7D, 0x09, 0xB8, 0x01]);
        assert_eq!(&R600T_5344E0_CODE[0x15..0x18], &[0xFF, 0x15, 0x10]);
        assert_eq!(
            &R600T_54B19C_CODE[0x03..0x0A],
            &[0x80, 0x3D, 0x70, 0xF3, 0x9E, 0x00, 0x00]
        );
    }

    #[test]
    fn r600t_404360_range_model_and_absent_nodes_match_dump() {
        assert_eq!(
            R600T_RACER_BASES,
            [0x661D98, 0x66286C, 0x663340, 0x663E14, 0x6648E8, 0x6653BC, 0x665E90, 0x666964]
        );
        assert_eq!(R600T_RACER_TABLE_661A88[0], R600T_RACER_BASES);
        assert_eq!(R600T_RACER_TABLE_661A88[5], [0u32; 8]); // dialog
        assert_eq!(R600T_RACER_PLUS774, [[0u32; 8]; 7]);
        assert_eq!(
            R600T_WRAP_65A9D0,
            [0x43F, 0x43F, 0x43F, 0x43F, 0x43F, 0, 0x43F]
        );
        assert_eq!(
            R600T_RACER_PLUSF8[0],
            [1065, 1068, 1071, 1074, 1077, 1080, 1083, 1086]
        );
        assert_eq!(
            R600T_RACER_PLUSF8[3],
            [1065, 1074, 1076, 1079, 1082, 1084, 0, 3]
        );
        // Observed +0xF8 values live in 0..1087 wherever the wrap global exists.
        for d in 0..7 {
            if R600T_WRAP_65A9D0[d] != 0 {
                for &v in &R600T_RACER_PLUSF8[d] {
                    assert!(v < R600T_WRAP_65A9D0[d]);
                }
            } else {
                // dialog tick 0: wrap and all eight +0xF8 values are still 0
                assert_eq!(R600T_RACER_PLUSF8[d], [0u32; 8]);
            }
            // Every racer+0x774 is NULL in every dump -> sub_404360 cannot run.
            for &node in &R600T_RACER_PLUS774[d] {
                assert_eq!(node, 0);
                assert_eq!(r600t_404360(0, None, R600T_WRAP_65A9D0[d] as i32), None);
            }
        }

        // Synthetic node with the sub_407B10 layout (only +2 and +4 are read).
        let mut node = [0u8; 20];
        node[2..4].copy_from_slice(&1060i16.to_le_bytes());
        node[4..6].copy_from_slice(&20i16.to_le_bytes());
        assert_eq!(r600t_404360_node_fields(&node), (1060, 20));
        assert_eq!(r600t_404360(1065, Some(&node), 1087), Some(true));
        assert_eq!(r600t_404360(1060, Some(&node), 1087), Some(true));
        assert_eq!(r600t_404360(1080, Some(&node), 1087), Some(true));
        assert_eq!(r600t_404360(1059, Some(&node), 1087), Some(false));
        assert_eq!(r600t_404360(1081, Some(&node), 1087), Some(false));

        // Wrap-around: start 1080 length 20 -> end 1087-1087 = 13.
        let mut wrap_node = [0u8; 20];
        wrap_node[2..4].copy_from_slice(&1080i16.to_le_bytes());
        wrap_node[4..6].copy_from_slice(&20i16.to_le_bytes());
        assert_eq!(r600t_404360(1086, Some(&wrap_node), 1087), Some(true));
        assert_eq!(r600t_404360(13, Some(&wrap_node), 1087), Some(true));
        assert_eq!(r600t_404360(14, Some(&wrap_node), 1087), Some(false));
        assert_eq!(r600t_404360(500, Some(&wrap_node), 1087), Some(false));

        // Exact wrap to 0 (start 1080, length 7) and a negative length.
        assert!(r600t_41d960(0, 1080, 7, 1087));
        assert!(!r600t_41d960(1, 1080, 7, 1087));
        assert!(r600t_41d960(500, 10, -20, 1087));
        assert!(!r600t_41d960(5, 10, -20, 1087));
    }

    #[test]
    fn r600t_5687a0_reciprocal_table_entries_match_dump() {
        assert_eq!(R600T_5C4314, [1; 7]);
        assert_eq!(R600T_RECIP_9E802C[0], 0);
        assert_eq!(R600T_RECIP_9E802C[1], 0);
        assert_eq!(R600T_RECIP_9E802C[2], 0x4000_0001);
        assert_eq!(R600T_RECIP_9E802C[3], 0x2000_0001);
        assert_eq!(R600T_RECIP_9E802C[4], 0x1555_5556);
        assert_eq!(R600T_RECIP_9E802C[5], 0x1000_0001);
        assert_eq!(R600T_RECIP_9E802C[1024], 0x0010_0402);
        for k in 1..=1023u32 {
            let q = r600t_5687a0(0, 1, 4 * k);
            let expected = ((1u128 << 32) / u128::from(4 * k)) as u32;
            assert_eq!(q, expected, "k={k}");
            assert_eq!(
                q.wrapping_add(1),
                R600T_RECIP_9E802C[(k + 1) as usize],
                "dump table entry for k={k}"
            );
        }
        assert_eq!(r600t_5687a0(100, 0, 7), 14);
        assert_eq!(r600t_5687a0(50, 0, 100), 0);
        assert_eq!(r600t_5687a0(0xFFFF_FFFF, 1, 2), 0xFFFF_FFFF);
        // 32-bit accumulator wrap quirk for a divisor >= 2^31.
        assert_eq!(r600t_5687a0(0, 1, 0x8000_0000), 2);
        // Standard division for a2 < a3 and a3 < 2^31.
        let d: u128 = (0x0123_4567u128 << 32) | 0x9ABC_DEF0;
        assert_eq!(
            r600t_5687a0(0x9ABC_DEF0, 0x0123_4567, 0x0BAD_F00D),
            (d / 0x0BAD_F00Du128) as u32
        );
    }

    #[test]
    fn r600t_563bd0_slot_gate_results_match_dump() {
        assert_eq!(
            R600T_9F0038_ACTIVE_MASK,
            [0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x01, 0xFF]
        );
        assert_eq!(R600T_9F0040_FLAG_MASK, [0; 7]);
        assert_eq!(
            R600T_9F0038_PTR0,
            [0x634E_A28, 0x39C6_9C8, 0x3A76_D58, 0x39DE_A28, 0x39C5_490, 0x6871_4C8, 0x3946_9C8]
        );
        assert_eq!(R600T_9F0038_PAIR0, R600T_9F0038_PTR0);
        assert_eq!(R600T_9F0038_THIRD0, [0; 7]);
        for d in 0..7 {
            let mut active = [false; 64];
            let mut flag = [0u8; 64];
            for i in 0..64 {
                active[i] = (R600T_9F0038_ACTIVE_MASK[d] >> i) & 1 != 0;
                flag[i] = ((R600T_9F0040_FLAG_MASK[d] >> i) & 1) as u8;
            }
            for i in -1i32..64 {
                let expected = if i < 0 || i >= 64 || !active[i as usize] {
                    -8
                } else if flag[i as usize] != 0 {
                    -18
                } else {
                    0
                };
                assert_eq!(
                    r600t_563bd0(i, &active, &flag),
                    expected,
                    "dump {d} idx {i}"
                );
            }
            if d == 5 {
                assert_eq!(r600t_563bd0(0, &active, &flag), 0);
                assert_eq!(r600t_563bd0(1, &active, &flag), -8);
            } else {
                for i in 0..8 {
                    assert_eq!(r600t_563bd0(i, &active, &flag), 0);
                }
                assert_eq!(r600t_563bd0(8, &active, &flag), -8);
                assert_eq!(r600t_563bd0(63, &active, &flag), -8);
            }
        }
        // The -18 flag arm is never set in the dumps; exercise it synthetically.
        let active = [true; 64];
        let mut flag = [0u8; 64];
        flag[0] = 1;
        assert_eq!(r600t_563bd0(0, &active, &flag), -18);
        assert_eq!(r600t_563bd0(1, &active, &flag), 0);
        assert_eq!(r600t_563bd0(-1, &active, &flag), -8);
        assert_eq!(r600t_563bd0(64, &active, &flag), -8);
    }

    #[test]
    fn r600t_5464b0_wait_mapping_matches_dump_handles_and_counters() {
        assert_eq!(
            R600T_WAIT_HANDLE_9E6D10,
            [0xB74, 0xAD8, 0xAD8, 0xAD8, 0xAD8, 0xAA0, 0xAA8]
        );
        assert_eq!(R600T_WAIT_GATE_9E6D34, [0x80; 7]);
        assert_eq!(
            R600T_WAIT_COUNT_9E6D54,
            [4066, 3960, 3962, 4527, 4527, 2328, 5712]
        );
        assert_eq!(
            R600T_WAIT_HANDLE_6813C0,
            [0xDB8, 0xD1C, 0xD1C, 0xD1C, 0xD1C, 0xCF0, 0xD40]
        );
        for d in 0..7 {
            let h = R600T_WAIT_HANDLE_9E6D10[d];
            assert_ne!(h, 0);
            assert!(R600T_WAIT_COUNT_9E6D54[d] > 2000);
            // 9E6D50 advances right after each 9E6D54 completion; dialog's
            // snapshot caught three extra increments (2331 vs 2328).
            assert!(R600T_WAIT_COUNT_9E6D50[d] >= R600T_WAIT_COUNT_9E6D54[d] + 1);
            if d == 5 {
                assert_eq!(R600T_WAIT_COUNT_9E6D50[d] - R600T_WAIT_COUNT_9E6D54[d], 3);
            } else {
                assert_eq!(R600T_WAIT_COUNT_9E6D50[d], R600T_WAIT_COUNT_9E6D54[d] + 1);
            }
            // sub_546A20 calls sub_5464B0(1, &h, INFINITE); a successful wait
            // returns WAIT_OBJECT_0 == 0 and the wrapper returns h itself.
            assert_eq!(r600t_5464b0(1, &[h], 0), Some(h));
            for bad in [-1i32, 1, 0x102] {
                assert_eq!(r600t_5464b0(1, &[h], bad), None);
            }
            let h2 = R600T_WAIT_HANDLE_6813C0[d];
            assert_eq!(r600t_5464b0(3, &[h, h2, 0x1234], 1), Some(h2));
            assert_eq!(r600t_5464b0(0, &[h], 0), None);
        }
        assert_eq!(r600t_5464b0(2, &[0x11, 0x22], 0), Some(0x11));
        assert_eq!(r600t_5464b0(2, &[0x11, 0x22], 1), Some(0x22));
        assert_eq!(r600t_5464b0(2, &[0x11, 0x22], 2), None);
    }

    #[test]
    fn r600t_4ebb00_dispatch_table_lookup_matches_dump() {
        assert_eq!(R600T_PF_C1.len(), 7); // 6 entries + terminator
        assert_eq!(R600T_PF_C1[0].key, 0x68ECB4);
        assert_eq!(R600T_PF_C1[0].live, 0x5943D6);
        assert_eq!(R600T_PF_C1[5].key, 0x68EB9C);
        assert_eq!(R600T_PF_C1[6].live, 0);
        assert_eq!(r600t_4ebb00(0x68ECB4, R600T_PF_C1), 0);
        assert_eq!(r600t_4ebb00(0x68EB9C, R600T_PF_C1), 5);
        assert_eq!(r600t_4ebb00(0xDEAD_BEEF, R600T_PF_C1), -1);

        // Zero key with non-zero +4 is a real entry, not a terminator.
        assert_eq!(R600T_PF_C10[5].key, 0);
        assert_eq!(R600T_PF_C10[5].live, 0x593E77);
        assert_eq!(r600t_4ebb00(0, R600T_PF_C10), 5);
        assert_eq!(R600T_DLG_C0[6].key, 0);
        assert_eq!(R600T_DLG_C0[6].live, 0x597B0C);
        assert_eq!(r600t_4ebb00(0, R600T_DLG_C0), 6);
        assert_eq!(r600t_4ebb00(0x68E1C4, R600T_DLG_C0), 5);

        assert_eq!(R600T_DISPATCH_PAIRFINAL.len(), 12);
        assert_eq!(R600T_DISPATCH_DIALOG.len(), 15);
        let pf_c1 = R600T_DISPATCH_PAIRFINAL
            .iter()
            .find(|t| t.class == 1)
            .unwrap();
        assert_eq!(pf_c1.ptr, 0x5B2D2C);
        assert_eq!(pf_c1.dump, "pairfinal");
        for t in R600T_DISPATCH_PAIRFINAL
            .iter()
            .chain(R600T_DISPATCH_DIALOG.iter())
        {
            assert_eq!(t.entries.last().unwrap().live, 0);
            for (i, e) in t.entries.iter().enumerate() {
                if e.live != 0 {
                    // duplicate keys resolve to the first matching index
                    let first = t.entries.iter().position(|x| x.key == e.key).unwrap();
                    assert_eq!(
                        r600t_4ebb00(e.key, t.entries),
                        first as i32,
                        "{} class {} idx {}",
                        t.dump,
                        t.class,
                        i
                    );
                }
            }
            assert_eq!(r600t_4ebb00(0xDEAD_BEEF, t.entries), -1);
        }
        // dialog class 1 has three entries with the same key 0x68FF4C (9,10,11):
        // sub_4EBB00 returns the first match, index 9.
        assert_eq!(R600T_DLG_C1[9].key, 0x68FF4C);
        assert_eq!(R600T_DLG_C1[10].key, 0x68FF4C);
        assert_eq!(R600T_DLG_C1[11].key, 0x68FF4C);
        assert_eq!(r600t_4ebb00(0x68FF4C, R600T_DLG_C1), 9);

        // Terminator stops the scan even if a matching key follows.
        let table = [
            R600tDispatchEntry { key: 7, live: 1 },
            R600tDispatchEntry { key: 0, live: 0 },
            R600tDispatchEntry { key: 9, live: 1 },
        ];
        assert_eq!(r600t_4ebb00(9, &table), -1);
    }

    #[test]
    fn r600t_4eca60_cursor_hit_test_matches_dump_rectangles() {
        assert_eq!(
            R600T_CURSOR,
            [
                [365, 460],
                [365, 460],
                [365, 460],
                [365, 460],
                [365, 460],
                [359, 202],
                [56, 103]
            ]
        );
        assert_eq!(R600T_RECT_MAIN, [275, 119, 614, 239]);
        assert_eq!(R600T_RECT_SECOND, [275, 102, 614, 116]);
        assert_eq!(R600T_RECT_ROWS[0], [275, 123, 614, 137]);
        assert_eq!(R600T_RECT_ROWS[7], [275, 221, 614, 235]);

        for d in 0..7 {
            let gx = R600T_CURSOR[d][0];
            let gy = R600T_CURSOR[d][1];
            let main = R600T_RECT_MAIN;
            let second = R600T_RECT_SECOND;
            let hit_main = r600t_4eca60(gx, gy, main[0], main[1], main[2], main[3], 0, 0);
            assert_eq!(hit_main, d == 5, "dump {d} main rect");
            assert!(!r600t_4eca60(
                gx, gy, second[0], second[1], second[2], second[3], 0, 0
            ));
            let mut hits = [false; 8];
            for (i, r) in R600T_RECT_ROWS.iter().enumerate() {
                hits[i] = r600t_4eca60(gx, gy, r[0], r[1], r[2], r[3], 0, 0);
            }
            let mut expected = [false; 8];
            if d == 5 {
                expected[5] = true;
            }
            assert_eq!(hits, expected, "dump {d} row hits");
            // a5/a6 are ignored.
            let r = R600T_RECT_ROWS[5];
            assert_eq!(r600t_4eca60(gx, gy, r[0], r[1], r[2], r[3], 7, 9), hits[5]);
        }

        // Strict inequalities: every edge itself is outside.
        assert!(!r600t_4eca60(365, 460, 365, 400, 400, 500, 0, 0));
        assert!(r600t_4eca60(365, 460, 364, 400, 400, 500, 0, 0));
        assert!(!r600t_4eca60(365, 460, 300, 460, 400, 500, 0, 0));
        assert!(r600t_4eca60(365, 460, 300, 459, 400, 500, 0, 0));
        assert!(!r600t_4eca60(365, 460, 300, 400, 365, 500, 0, 0));
        assert!(r600t_4eca60(365, 460, 300, 400, 366, 500, 0, 0));
        assert!(!r600t_4eca60(365, 460, 300, 400, 400, 460, 0, 0));
        assert!(r600t_4eca60(365, 460, 300, 400, 400, 461, 0, 0));
        // Dialog cursor hits row 5 only -> sub_53BD70 returns 5.
        let gx = R600T_CURSOR[5][0];
        let gy = R600T_CURSOR[5][1];
        let first_hit = R600T_RECT_ROWS
            .iter()
            .position(|r| r600t_4eca60(gx, gy, r[0], r[1], r[2], r[3], 0, 0));
        assert_eq!(first_hit, Some(5));
    }

    #[test]
    fn r600t_5344e0_cached_setstate_and_clearwindow_sequence_matches_dump() {
        assert_eq!(R600T_8287C8, [1; 7]);
        assert_eq!(R600T_8287C0, [8; 7]);
        assert_eq!(
            R600T_9E8010,
            [
                0x7122_11D0,
                0x7347_11D0,
                0x7347_11D0,
                0x7347_11D0,
                0x7347_11D0,
                0x7319_11D0,
                0x7319_11D0
            ]
        );
        assert_eq!(
            R600T_9E800C,
            [
                0x7122_1360,
                0x7347_1360,
                0x7347_1360,
                0x7347_1360,
                0x7347_1360,
                0x7319_1360,
                0x7319_1360
            ]
        );
        assert_eq!(R600T_5B2BA0, [1, 1, 1, 1, 1, 0, 0]);
        for d in 0..7 {
            assert_eq!(R600T_9E8010[d] - R600T_THRASH_BASE[d], 0x11D0);
            assert_eq!(R600T_9E800C[d] - R600T_THRASH_BASE[d], 0x1360);
        }

        // Five dumps have cache 5B2BA0 == 1 == 8287C8: first setstate(4,1) is
        // skipped (returns 1), clearwindow runs, then setstate(4,0) is issued.
        let mut cache = R600T_5B2BA0[0];
        let mut calls: Vec<(u32, u32)> = Vec::new();
        let mut clears = 0u32;
        let mut setstate = |a: u32, b: u32| {
            calls.push((a, b));
            0x9000 + b
        };
        let mut clear = || clears += 1;
        let ret = r600t_5344e0(&mut cache, R600T_8287C8[0], &mut setstate, &mut clear);
        assert_eq!(calls, vec![(4, 0)]);
        assert_eq!(clears, 1);
        assert_eq!(cache, 0);
        assert_eq!(ret, 0x9000);

        // Dialog and pause have cache 0: both setstate(4,1) and setstate(4,0).
        for d in [5usize, 6] {
            let mut cache = R600T_5B2BA0[d];
            assert_eq!(cache, 0);
            let mut calls: Vec<(u32, u32)> = Vec::new();
            let mut clears = 0u32;
            let mut setstate = |a: u32, b: u32| {
                calls.push((a, b));
                0x9000 + b
            };
            let mut clear = || clears += 1;
            let ret = r600t_5344e0(&mut cache, R600T_8287C8[d], &mut setstate, &mut clear);
            assert_eq!(calls, vec![(4, 1), (4, 0)], "dump {d}");
            assert_eq!(clears, 1);
            assert_eq!(cache, 0);
            assert_eq!(ret, 0x9000);
        }

        // The cached arm returns 1 without calling setstate.
        let mut cache = 1u32;
        let mut called = 0u32;
        let r = r600t_469170_id4(&mut cache, 1, &mut |_, _| {
            called += 1;
            0x7777
        });
        assert_eq!((r, cache, called), (1, 1, 0));
        let r = r600t_469170_id4(&mut cache, 0, &mut |_, _| {
            called += 1;
            0x7777
        });
        assert_eq!((r, cache, called), (0x7777, 0, 1));
    }

    #[test]
    fn r600t_54b19c_lock_wrapper_and_slot_lookup_match_dump() {
        assert_eq!(R600T_9EF370, [1; 7]);
        assert_eq!(R600T_9EF374, [0, 0, 0, 0, 0, 1, 0]);
        assert_eq!(
            R600T_9EF372,
            [
                0x0100_0020,
                0x0100_0020,
                0x0100_0020,
                0x0100_0020,
                0x0100_0020,
                0x0001_0020,
                0x0100_0020
            ]
        );
        assert_eq!(
            R600T_9EF380,
            [0xB40E40, 0x1F0E40, 0x1F0E40, 0x28F0E40, 0x1F0E40, 0xA80E40, 0x1F0E40]
        );
        assert_eq!(R600T_9EF3B8_B55_MASK, [0; 7]);
        assert_eq!(R600T_9EF3B8_IDS[0][0], 0x4A0);
        assert_eq!(R600T_9EF3B8_IDS[5][1], 0x41);
        assert_eq!(R600T_9EF3B8_IDS[5][16], 0x230);

        for d in 0..7 {
            let ids = R600T_9EF3B8_IDS[d];
            let state = R600T_9EF3B8_STATE[d];
            let before = i32::from(R600T_9EF374[d]);
            for i in 0..32 {
                if state[i] != 0 {
                    let id = ids[i] as i32;
                    assert_eq!(
                        r600t_564f18(id, &ids, &state),
                        i as i32,
                        "dump {d} slot {i}"
                    );
                    assert_eq!(r600t_54b0b0_result(id, &ids, &state), 0);
                    let (res, after) = r600t_54b19c(true, id, &ids, &state, before);
                    assert_eq!(res, 0);
                    assert_eq!(after, before);
                    // Same low 5 bits but a different id is rejected.
                    let (bad, after_bad) = r600t_54b19c(true, id + 32, &ids, &state, before);
                    assert_eq!(bad, -8, "dump {d} slot {i} id+32");
                    assert_eq!(after_bad, before);
                }
            }
            // Negative id and the guard-off return -8 / -10.
            assert_eq!(r600t_54b0b0_result(-1, &ids, &state), -8);
            let (off, after_off) = r600t_54b19c(false, 0, &ids, &state, before);
            assert_eq!((off, after_off), (-10, before));
        }
        // pairfinal valid slot 0 id 0x4a0 -> 0; invalid 0x4a1 -> -8.
        let (r, rc) = r600t_54b19c(true, 0x4A0, &R600T_9EF3B8_IDS[0], &R600T_9EF3B8_STATE[0], 0);
        assert_eq!((r, rc), (0, 0));
        let (r, rc) = r600t_54b19c(true, 0x4A1, &R600T_9EF3B8_IDS[0], &R600T_9EF3B8_STATE[0], 0);
        assert_eq!((r, rc), (-8, 0));
        // Dialog snapshot holds the lock (refcount 1): wrapper restores it.
        let (r, rc) = r600t_54b19c(true, 0x41, &R600T_9EF3B8_IDS[5], &R600T_9EF3B8_STATE[5], 1);
        assert_eq!((r, rc), (0, 1));
    }

    /// Round 643 group 0 — `sub_404360` dump-code observed-state oracle.
    ///
    /// Unicorn executed the dump's own `0x00404360` bytes on each dump's own
    /// memory with a scratch racer whose `+0x774` points at a 20-byte node
    /// (`+2` start, `+4` length) and `+0xF8` progress. `sub_41D960` was not
    /// stubbed; it ran from the same dump. The 7 dumps' `dword_65A9D0` is
    /// 1087 in six of them and 0 in the dialog snapshot; all 15 probe states
    /// return exactly what `r600t_404360` returns for that dump's wrap.
    #[test]
    fn r643_u0_404360_dump_code_oracle_range_states() {
        fn node(start: i16, len: i16) -> [u8; 20] {
            let mut n = [0u8; 20];
            n[2..4].copy_from_slice(&start.to_le_bytes());
            n[4..6].copy_from_slice(&len.to_le_bytes());
            n
        }
        let n1060 = node(1060, 20);
        let n1080 = node(1080, 20);
        let n7 = node(1080, 7);
        let nm = node(10, -20);
        for d in 0..7 {
            let wrap = R600T_WRAP_65A9D0[d] as i32;
            for p in 1060..1068 {
                assert_eq!(r600t_404360(p, Some(&n1060), wrap), Some(true));
            }
            assert_eq!(r600t_404360(1086, Some(&n1080), wrap), Some(true));
            assert_eq!(r600t_404360(14, Some(&n1080), wrap), Some(false));
            assert_eq!(r600t_404360(1070, Some(&nm), wrap), Some(true));
            if wrap == 1087 {
                assert_eq!(r600t_404360(13, Some(&n1080), wrap), Some(true));
                assert_eq!(r600t_404360(0, Some(&n7), wrap), Some(true));
                assert_eq!(r600t_404360(1, Some(&n7), wrap), Some(false));
                assert_eq!(r600t_404360(1077, Some(&nm), wrap), Some(true));
                assert_eq!(r600t_404360(1078, Some(&nm), wrap), Some(false));
            } else {
                // dialog dump: wrap=0 -> end=start+len (start 1080, len 20/7)
                assert_eq!(r600t_404360(13, Some(&n1080), wrap), Some(false));
                assert_eq!(r600t_404360(0, Some(&n7), wrap), Some(false));
                assert_eq!(r600t_404360(1, Some(&n7), wrap), Some(false));
                assert_eq!(r600t_404360(1078, Some(&nm), wrap), Some(true));
            }
        }
    }
}
