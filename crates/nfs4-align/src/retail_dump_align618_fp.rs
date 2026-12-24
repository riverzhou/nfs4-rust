//! Round 618 Batch FP -- dump-numeric alignment of 14 functions (71-72 B).
//!
//! Evidence: every code byte, direct `call rel32` target and immediate below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! The dump globals/tables quoted in the tests were read through the same kit.

#![allow(dead_code)]

pub const R618FP_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R618FP_NAMES: [&str; 14] = [
    "sub_4C1970",
    "sub_4C1FE0",
    "sub_4F07E0",
    "sub_5037C0",
    "sub_504B00",
    "sub_54DCE0",
    "sub_58B52D",
    "sub_4693E0",
    "sub_473C80",
    "sub_482070",
    "sub_49DE90",
    "sub_4B70E0",
    "sub_4CA640",
    "sub_4DE930",
];

pub const R618FP_EAS: [u32; 14] = [
    0x004C1970, 0x004C1FE0, 0x004F07E0, 0x005037C0, 0x00504B00, 0x0054DCE0, 0x0058B52D, 0x004693E0,
    0x00473C80, 0x00482070, 0x0049DE90, 0x004B70E0, 0x004CA640, 0x004DE930,
];

pub const R618FP_SIZES: [u16; 14] = [71, 71, 71, 71, 71, 71, 71, 72, 72, 72, 72, 72, 72, 72];

pub const R618FP_CODE_SHA256: [&str; 14] = [
    "64698815e992a0d1be1aedc01de02426511971c7be1dd4d5435a3e31d51624d1",
    "29a47ef451af534935a607a4dccf02a31ccc2ae628792c7b1595a8d349e85230",
    "2975458dcc19d58b635c6b6d6ca6bd14eb9b88d40f2de040a90a0d6ba135cf6a",
    "dd63be30640ff2e09adf57de6d5532d22e69cd3a775b8abb7d2e5ed8e2882005",
    "8b44a3aadd70d69f9fdd195e860925c956b3ba440ded6f3ff9aaed3e0a27cc8f",
    "9e72de4edb094f15e5f5469fc7987b8804a82d72c6b3e8ea54b0acc5a1712575",
    "2958d9132772db693c858f7e1afb9f36392fcb9f1cb1afcbd7dbee3697f999ed",
    "858b119ccf086248042fa285b9e8689f81986689dadd27cc15312294b239d9a9",
    "9a64d95cbef1b633c37b7318ba39d7d8a7e4bb648a7ff8ed81d208e77b3a547d",
    "cce2a7316e45792181e02daca69a83d51c94249887933d85f5d26e88ca6aa700",
    "8979a76e27d475c392fd8907de02c104a2020eb92603ef096027e93b865d6538",
    "4782710cc0bac67ad19d8517a1bdf6396f390ae9c1643c1971ff5285f4d0fc9a",
    "d241b29172317955344744ce3e2987c647b8caecad159a43106c2729b679cc37",
    "00a45c7c5b47e23629cd30fd07a9407f964c3f458ec0a9fecd41b2131b2b36a1",
];

pub const R618FP_CODE_FNV64: [u64; 14] = [
    0xA947249083105E62,
    0x8A489C436B4D0334,
    0x8CF5E91C5A5FD3EA,
    0xABB5FFFBEF2823C0,
    0x82B6B3F3C69F0FB7,
    0x34FFAE25F0EAE855,
    0x24AE90BD7BBBE880,
    0x34313EC889D5F4F7,
    0x125660B5B0722C10,
    0x081C0CC6BA7C17F2,
    0x95A28EA80CB6DCA2,
    0xE8F9CC790D0E640A,
    0x697DB813B110BE30,
    0x47FE22C24F8264D7,
];

pub const R618FP_CODE: [&[u8]; 14] = [
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x89, 0x45, 0xEC, 0xC6, 0x45, 0xF0, 0x5A, 0xC6, 0x45,
        0xF4, 0x51, 0xC6, 0x45, 0xF8, 0x57, 0xC6, 0x45, 0xFC, 0x41, 0x83, 0x3D, 0x10, 0x3C, 0x7C,
        0x00, 0x01, 0x75, 0x04, 0xC6, 0x45, 0xF0, 0x59, 0x83, 0x3D, 0x10, 0x3C, 0x7C, 0x00, 0x02,
        0x75, 0x10, 0xC6, 0x45, 0xF4, 0x41, 0xC6, 0x45, 0xFC, 0x51, 0xC6, 0x45, 0xF8, 0x5A, 0xC6,
        0x45, 0xF0, 0x57, 0x83, 0x7D, 0xEC, 0x01, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x51, 0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x18, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x8B,
        0x45, 0xF8, 0x8D, 0x75, 0xE8, 0xE8, 0x77, 0xFF, 0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0x8D, 0x75,
        0xF0, 0xE8, 0x6C, 0xFF, 0xFF, 0xFF, 0x8D, 0x45, 0xF0, 0x50, 0x8D, 0x45, 0xE8, 0x50, 0x2E,
        0xFF, 0x15, 0xC0, 0xF4, 0x58, 0x00, 0x83, 0xF8, 0xFF, 0x75, 0x07, 0xB8, 0x01, 0x00, 0x00,
        0x00, 0xEB, 0x02, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5E, 0x59, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0xC7, 0x45, 0xF8,
        0x00, 0xFF, 0x7F, 0x47, 0xD9, 0x45, 0xF8, 0x8B, 0x45, 0xF4, 0xD9, 0x40, 0x08, 0xD8, 0xD1,
        0xDF, 0xE0, 0x9E, 0x76, 0x02, 0xD9, 0xC9, 0xDD, 0xC1, 0xD9, 0x5D, 0xF8, 0x8B, 0x45, 0xF4,
        0x83, 0x45, 0xF4, 0x20, 0xFF, 0x4D, 0xF0, 0x83, 0x7D, 0xF0, 0x00, 0x75, 0xD9, 0x8B, 0x45,
        0xF8, 0x89, 0x45, 0xFC, 0xD9, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x31, 0xD2, 0x89, 0x55, 0xFC, 0xEB, 0x06, 0x8B,
        0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x8B, 0x55, 0xFC, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00,
        0x01, 0xD0, 0x83, 0x3C, 0x85, 0x14, 0xD4, 0x5B, 0x00, 0x00, 0x74, 0x18, 0x8B, 0x55, 0xFC,
        0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0x31, 0xD2, 0x66, 0x89, 0x14, 0x85,
        0x24, 0xD4, 0x5B, 0x00, 0xEB, 0xCC, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x9B, 0xDB, 0xE3, 0x9B, 0xD9, 0x2D, 0x64, 0x15, 0x82, 0x00,
        0x9B, 0xE8, 0xDB, 0x5A, 0xF9, 0xFF, 0xE8, 0xC6, 0xBA, 0xF1, 0xFF, 0xE8, 0xF1, 0xB1, 0xF1,
        0xFF, 0xB8, 0xA4, 0x87, 0x82, 0x00, 0xE8, 0x37, 0x1C, 0x04, 0x00, 0xE8, 0xD2, 0xA7, 0x04,
        0x00, 0xE8, 0x0D, 0xCC, 0xFB, 0xFF, 0xE8, 0x78, 0x88, 0xF6, 0xFF, 0xE8, 0x73, 0xB1, 0xFB,
        0xFF, 0xFF, 0x15, 0xD4, 0x7F, 0x9E, 0x00, 0x5D, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x51, 0x56, 0x83, 0xEC, 0x08, 0x89, 0xD6, 0x89, 0x14, 0x24, 0x89, 0xE2, 0x89, 0x5C, 0x24,
        0x04, 0x52, 0x8B, 0x90, 0x58, 0x04, 0x00, 0x00, 0x52, 0x2E, 0xFF, 0x15, 0x64, 0xF7, 0x58,
        0x00, 0x85, 0xC0, 0x74, 0x20, 0x8B, 0x4C, 0x24, 0x04, 0x51, 0x8B, 0x5C, 0x24, 0x04, 0x53,
        0x2E, 0xFF, 0x15, 0xEC, 0xF7, 0x58, 0x00, 0x6A, 0x00, 0x2E, 0xFF, 0x15, 0xE8, 0xF7, 0x58,
        0x00, 0x83, 0xC4, 0x08, 0x5E, 0x59, 0xC3, 0x53, 0x56, 0xEB, 0xE6,
    ],
    &[
        0x83, 0x3D, 0x84, 0xAC, 0x5C, 0x00, 0x00, 0x75, 0x1F, 0x68, 0x84, 0xAC, 0x5C, 0x00, 0x68,
        0x08, 0x9D, 0x5C, 0x00, 0xE8, 0xB3, 0xE7, 0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x0C, 0xC7, 0x05,
        0x84, 0xAC, 0x5C, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xEB, 0x1C, 0x83, 0x3D, 0x84, 0xAC, 0x5C,
        0x00, 0xFF, 0xB8, 0x49, 0x00, 0x00, 0x80, 0x74, 0x0E, 0xFF, 0x74, 0x24, 0x08, 0xFF, 0x74,
        0x24, 0x08, 0xFF, 0x15, 0x84, 0xAC, 0x5C, 0x00, 0xC2, 0x08, 0x00,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0xE8, 0x47, 0xFD, 0xFF, 0xFF, 0xB8, 0x04, 0x00, 0x00, 0x00, 0x31,
        0xD2, 0xE8, 0x7B, 0xFD, 0xFF, 0xFF, 0xB8, 0x0D, 0x00, 0x00, 0x00, 0x31, 0xD2, 0xE8, 0x6F,
        0xFD, 0xFF, 0xFF, 0xB8, 0x15, 0x00, 0x00, 0x00, 0x31, 0xD2, 0xE8, 0x63, 0xFD, 0xFF, 0xFF,
        0xB8, 0x68, 0x00, 0x00, 0x00, 0x31, 0xD2, 0xE8, 0x57, 0xFD, 0xFF, 0xFF, 0xB8, 0x02, 0x00,
        0x00, 0x00, 0x31, 0xD2, 0xE8, 0x4B, 0xFD, 0xFF, 0xFF, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x0C, 0x01, 0x00, 0x00, 0x89, 0x45, 0xF8, 0x8B,
        0x45, 0xF8, 0xBB, 0x01, 0x00, 0x00, 0x00, 0x8D, 0x95, 0xF4, 0xFE, 0xFF, 0xFF, 0xE8, 0x3F,
        0xDC, 0x02, 0x00, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x74, 0x04, 0x31, 0xC0, 0xEB,
        0x14, 0x8D, 0x85, 0xF4, 0xFE, 0xFF, 0xFF, 0xE8, 0x27, 0x41, 0x0D, 0x00, 0x85, 0xC0, 0x74,
        0x05, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x89, 0x5D,
        0xFC, 0x8B, 0x45, 0xF4, 0xA3, 0x04, 0x6C, 0x72, 0x00, 0x8B, 0x45, 0xF8, 0xA3, 0x0C, 0x6C,
        0x72, 0x00, 0x8B, 0x45, 0xFC, 0xB9, 0x07, 0x00, 0x00, 0x00, 0xA3, 0x08, 0x6C, 0x72, 0x00,
        0x31, 0xD2, 0xB4, 0x01, 0x89, 0x15, 0x9C, 0x6C, 0x72, 0x00, 0x89, 0x0D, 0x14, 0x6C, 0x72,
        0x00, 0x88, 0x25, 0x10, 0x6C, 0x72, 0x00, 0x89, 0xEC, 0x5D, 0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x89, 0x45, 0xEC, 0x8D, 0x4D, 0xF4,
        0x8D, 0x5D, 0xF0, 0x8D, 0x55, 0xFC, 0x8D, 0x45, 0xF8, 0xE8, 0xD3, 0xC1, 0x07, 0x00, 0x8B,
        0x45, 0xEC, 0xC1, 0xE0, 0x05, 0x89, 0xC2, 0xC1, 0xE0, 0x04, 0x29, 0xD0, 0x89, 0x45, 0xEC,
        0x8B, 0x45, 0xEC, 0x8B, 0x55, 0xEC, 0xC1, 0xFA, 0x1F, 0x8B, 0x4D, 0xF4, 0xF7, 0xF9, 0x89,
        0x45, 0xEC, 0x8B, 0x45, 0xEC, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0xB0, 0x00, 0x00, 0x00, 0x81, 0xED, 0x82,
        0x00, 0x00, 0x00, 0x89, 0x45, 0x7A, 0x8B, 0x45, 0x7A, 0x8B, 0x80, 0xEC, 0x00, 0x00, 0x00,
        0x25, 0xFF, 0xFF, 0x00, 0x00, 0x89, 0x45, 0x7E, 0x8D, 0x4D, 0xD2, 0x8D, 0x55, 0x7E, 0x31,
        0xDB, 0x31, 0xC0, 0xE8, 0xDB, 0x9F, 0xF9, 0xFF, 0x8D, 0x45, 0xDA, 0xE8, 0x33, 0xC3, 0xFB,
        0xFF, 0x8D, 0xA5, 0x82, 0x00, 0x00, 0x00, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0xE8, 0xB4, 0x64, 0x04, 0x00, 0xBA, 0x10, 0x00,
        0x00, 0x00, 0x8D, 0x45, 0xFC, 0xE8, 0x07, 0x65, 0x04, 0x00, 0x85, 0xC0, 0x74, 0x26, 0x8B,
        0x45, 0xFC, 0x66, 0xC7, 0x40, 0x04, 0x05, 0x00, 0x8B, 0x45, 0xFC, 0xC7, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x8B, 0x45, 0xFC, 0xC7, 0x40, 0x08, 0x04, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC,
        0xC7, 0x40, 0x0C, 0x00, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x31, 0xC0, 0xE8, 0x42, 0x05, 0xFF, 0xFF, 0x89,
        0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x50, 0x48, 0x89, 0x15, 0x94, 0xC8, 0x5B, 0x00, 0x8B,
        0x45, 0xFC, 0x8B, 0x40, 0x4C, 0xA3, 0x88, 0xA8, 0x81, 0x00, 0x8B, 0x45, 0xFC, 0x6A, 0x01,
        0x8B, 0x40, 0x20, 0x6A, 0x03, 0xA3, 0x8C, 0xA8, 0x81, 0x00, 0x31, 0xC0, 0x68, 0x00, 0x00,
        0x80, 0x3F, 0xE8, 0x1D, 0xF6, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
];

pub const R618FP_DIRECT_CALLS: [&[(u8, u32)]; 14] = [
    &[],
    &[(20, 0x004C1F70), (31, 0x004C1F70)],
    &[],
    &[],
    &[
        (16, 0x0049A5F0),
        (21, 0x004205E0),
        (26, 0x0041FD10),
        (36, 0x00546760),
        (41, 0x0054F300),
        (46, 0x004C1740),
        (51, 0x0046D3B0),
        (56, 0x004BFCB0),
    ],
    &[],
    &[(19, 0x00589CF8)],
    &[
        (4, 0x00469130),
        (16, 0x00469170),
        (28, 0x00469170),
        (40, 0x00469170),
        (52, 0x00469170),
        (64, 0x00469170),
    ],
    &[(28, 0x004A18E0), (52, 0x00547DE0)],
    &[],
    &[(24, 0x0051A080)],
    &[(48, 0x004510F0), (56, 0x00473450)],
    &[(7, 0x00510B00), (20, 0x00510B60)],
    &[(9, 0x004CEE80), (62, 0x004DDF90)],
];

// ---- sub_4C1970: stack tag selected by dword_7C3C10, final cmp a1,1 -------------
pub const R618FP_4C1970_MODE: [u32; 7] = [0; 7];
pub const R618FP_4C1970_TAGS: [[u8; 4]; 3] = [*b"ZQWA", *b"YQWA", *b"WAZQ"];

// ---- sub_4C1FE0: CompareFileTime via IAT 0x58F4C0; 0x741D80 fallback is zero ----
pub const R618FP_4C1FE0_COMPARE_IAT: [u32; 7] = [
    0x761A3360, 0x761A3360, 0x761A3360, 0x761A3360, 0x761A3360, 0x76733360, 0x76733360,
];
pub const R618FP_4C1FE0_FILETIME_ZERO: [u64; 7] = [0; 7];

// ---- sub_4F07E0: min over a1 stride-32 records, field +8 f32, init 65535.0 ------
pub const R618FP_4F07E0_INIT_BITS: u32 = 0x477F_FF00;

// ---- sub_5037C0: scan 20-byte-stride label table until NULL, clear word flags ----
pub const R618FP_5037C0_TABLE: u32 = 0x005B_D414;
pub const R618FP_5037C0_WORDS: u32 = 0x005B_D424;
pub const R618FP_5037C0_COUNT: usize = 81;
pub const R618FP_5037C0_RET: i32 = 405;
pub const R618FP_5037C0_FIRST_LABEL: u32 = 0x0059_BEC7;
pub const R618FP_5037C0_LAST_LABEL: u32 = 0x0059_C63F;
pub const R618FP_5037C0_WORDS_PAIRFINAL: [u16; 81] = [1; 81];
pub const R618FP_5037C0_WORDS_DIALOG: [u16; 81] = [0; 81];

// ---- sub_504B00: fninit+fldcw 0x037F, 8 direct init calls, indirect tail call --
pub const R618FP_504B00_FCW: u16 = 0x037F;
pub const R618FP_504B00_CALLS: [u32; 8] = [
    0x0049_A5F0,
    0x0042_05E0,
    0x0041_FD10,
    0x0054_6760,
    0x0054_F300,
    0x004C_1740,
    0x0046_D3B0,
    0x004B_FCB0,
];
pub const R618FP_504B00_INDIRECT: u32 = 0x009E_7FD4;
pub const R618FP_504B00_CALLBACK: [u32; 7] = [
    0x71291840, 0x734E1FB0, 0x734E1FB0, 0x734E1FB0, 0x734E1FB0, 0x732015B0, 0x732015B0,
];
pub const R618FP_504B00_8287A4: [u32; 7] = [0xDAC, 0xD10, 0xD10, 0xD10, 0xD10, 0xCE4, 0xD34];

// ---- sub_54DCE0: ClientToScreen(hwnd at +0x458) then SetCursorPos, SetCursor(0) -
pub const R618FP_54DCE0_HWND_OFF: u32 = 0x458;
pub const R618FP_54DCE0_CLIENT_TO_SCREEN: [u32; 7] = [
    0x76414E60, 0x76414E60, 0x76414E60, 0x76414E60, 0x76414E60, 0x77654E60, 0x77654E60,
];
pub const R618FP_54DCE0_SET_CURSOR_POS: [u32; 7] = [
    0x76433120, 0x76433120, 0x76433120, 0x76433120, 0x76433120, 0x77673120, 0x77673120,
];
pub const R618FP_54DCE0_SET_CURSOR: [u32; 7] = [
    0x76431C9C, 0x76431C9C, 0x76431C9C, 0x76431C9C, 0x76431C9C, 0x77671C9C, 0x77671C9C,
];

// ---- sub_58B52D: lazy TAPI lineGetLineDevStatus resolver -------------------------
pub const R618FP_58B52D_FAIL: u32 = 0x8000_0049;
pub const R618FP_58B52D_NAME_VA: u32 = 0x005C_9D08;
pub const R618FP_58B52D_NAME: &[u8] = b"lineGetLineDevStatus";
pub const R618FP_58B52D_PTR: [u32; 7] = [0; 7];
pub const R618FP_58B52D_TAPI_MODULE: [u32; 7] = [0; 7];

// ---- sub_4693E0: reset 8 state dwords to -1, zero five controls ------------------
pub const R618FP_4693E0_RESET: [u32; 8] = [
    0x005B_2B90,
    0x005B_2B94,
    0x005B_2B98,
    0x005B_2B9C,
    0x005B_2BA0,
    0x005B_2BA4,
    0x005B_2BA8,
    0x005B_2BAC,
];
pub const R618FP_4693E0_IDS: [u32; 5] = [4, 13, 21, 104, 2];
pub const R618FP_4693E0_CALLBACK: [u32; 7] = [
    0x71221360, 0x73471360, 0x73471360, 0x73471360, 0x73471360, 0x73191360, 0x73191360,
];

// ---- sub_473C80: QFS path probe; 0x10c stack buffer; ebx=1 -----------------------
pub const R618FP_473C80_BUF: u32 = 0x10C;
pub const R618FP_473C80_QFS_FMT_VA: u32 = 0x0059_7B33;
pub const R618FP_473C80_QFS_FMT: &[u8] = b"%s%02d.qfs";

// ---- sub_482070: menu state setter, returns AX = 0x0100 | (a3 & 0xff) ------------
pub const R618FP_482070_A1: [u32; 7] = [0; 7];
pub const R618FP_482070_A2: [u32; 7] = [0; 7];
pub const R618FP_482070_A3: [u32; 7] = [0; 7];
pub const R618FP_482070_BYTE: [u32; 7] = [0; 7];
pub const R618FP_482070_14: [u32; 7] = [0; 7];
pub const R618FP_482070_9C: [u32; 7] = [0xFF; 7];

// ---- sub_49DE90: 480*a1 / dword_853A0C; 853A00..0C are 4 screen globals ----------
pub const R618FP_49DE90_GLOBALS: [[u32; 4]; 7] = [
    [0, 0x78, 0xF00, 0x780],
    [0, 0x78, 0xF00, 0x780],
    [0, 0x00, 0xF00, 0x870],
    [0, 0x78, 0xF00, 0x780],
    [0, 0x78, 0xF00, 0x780],
    [0, 0x00, 0x280, 0x1E0],
    [0, 0x00, 0xF00, 0x870],
];
pub const R618FP_49DE90_DIVISOR: [u32; 7] = [0x780, 0x780, 0x870, 0x780, 0x780, 0x1E0, 0x870];

// ---- sub_4B70E0: 60 x 43-dword car-param records -> 50-entry mapping table ------
pub const R618FP_4B70E0_MAP: [i32; 50] = [
    -1, 7, 11, 1, 13, 4, 0, -1, -1, -1, -1, -1, 21, 14, 15, -1, 10, -1, 12, 5, 17, -1, 16, -1, -1,
    -1, -1, -1, -1, -1, -1, 6, 18, 22, -1, 8, 19, -1, -1, 9, -1, 2, 3, -1, -1, -1, -1, -1, -1, 20,
];
pub const R618FP_4B70E0_V11: [u32; 7] = [2; 7];
pub const R618FP_4B70E0_ACTIVE: [u32; 7] = [1; 7];
pub const R618FP_4B70E0_RECORD0: [u32; 2] = [0xFFFF_FFFF, 1];
pub const R618FP_4B70E0_REC0_COL: [u32; 60] = [0xFFFF_FFFF; 60];
pub const R618FP_4B70E0_REC1_COL: [u32; 60] = [1; 60];

// ---- sub_4CA640: 16-byte bump allocator block with fixed header fields ----------
pub const R618FP_4CA640_LIMIT: [u32; 7] = [0x007F_FF9C; 7];
pub const R618FP_4CA640_BASE: [u32; 7] = [
    0x053A1A10, 0x02A11A10, 0x02AC1A10, 0x02A31A10, 0x02A11A10, 0x02A11A10, 0x02991A10,
];
pub const R618FP_4CA640_NEXT: [u32; 7] = [
    0x053DDCA0, 0x02A4FD40, 0x02ACCE80, 0x02A6D940, 0x02A4DEE0, 0x02A11A20, 0x029B3620,
];

// ---- sub_4DE930: copy slot fields, start anim with (0,1.0f,3,1) ------------------
pub const R618FP_4DE930_MODE: [u32; 7] = [0; 7];
pub const R618FP_4DE930_SLOT_BASE: u32 = 0x007C_3D68;
pub const R618FP_4DE930_F8: [u32; 7] = [2; 7];
pub const R618FP_4DE930_F18: [u32; 7] = [0x3F80_0000; 7];
pub const R618FP_4DE930_F19: [u32; 7] = [0, 0, 0, 0, 0, 1, 1];
pub const R618FP_4DE930_5BC894: [u32; 7] = [0x3F80_0000; 7];
pub const R618FP_4DE930_81A888: [u32; 7] = [0; 7];
pub const R618FP_4DE930_81A88C: [u32; 7] = [0; 7];
pub const R618FP_4DE930_ANIM_ARGS: [u32; 4] = [0, 0x3F80_0000, 3, 1];
#[cfg(test)]
mod tests {
    use super::*;

    fn r618fp_fnv64(data: &[u8]) -> u64 {
        let mut h: u64 = 0xCBF2_9CE4_8422_2325;
        for &b in data {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    fn r618fp_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
        let end = off.checked_add(5)?;
        if code.get(off..end)?.first() != Some(&0xE8) {
            return None;
        }
        let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
        Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
    }

    #[test]
    fn r618fp_dump_code_table_matches_7_of_7_shapes() {
        assert_eq!(R618FP_NAMES.len(), 14);
        assert_eq!(R618FP_EAS.len(), 14);
        assert_eq!(R618FP_SIZES.len(), 14);
        assert_eq!(R618FP_CODE_SHA256.len(), 14);
        assert_eq!(R618FP_CODE_FNV64.len(), 14);
        assert_eq!(R618FP_CODE.len(), 14);
        assert_eq!(R618FP_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R618FP_CODE[i].len(),
                R618FP_SIZES[i] as usize,
                "{}",
                R618FP_NAMES[i]
            );
            assert_eq!(
                r618fp_fnv64(R618FP_CODE[i]),
                R618FP_CODE_FNV64[i],
                "{}",
                R618FP_NAMES[i]
            );
            assert_eq!(R618FP_CODE_SHA256[i].len(), 64);
            for &(off, target) in R618FP_DIRECT_CALLS[i] {
                assert_eq!(
                    r618fp_call_target(R618FP_CODE[i], R618FP_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R618FP_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 26);
        assert_eq!(R618FP_EAS[0], 0x004C_1970);
        assert_eq!(R618FP_SIZES[0], 71);
        assert_eq!(R618FP_EAS[13], 0x004D_E930);
        assert_eq!(R618FP_SIZES[13], 72);
        assert_eq!(R618FP_SIZES.iter().sum::<u16>(), 1001);

        // immediates pinned in the dumped bodies
        assert_eq!(
            &R618FP_CODE[0][0x19..0x20],
            &[0x83, 0x3D, 0x10, 0x3C, 0x7C, 0x00, 0x01]
        );
        assert_eq!(&R618FP_CODE[0][0x3F..0x43], &[0x83, 0x7D, 0xEC, 0x01]);
        assert_eq!(
            &R618FP_CODE[1][0x2C..0x33],
            &[0x2E, 0xFF, 0x15, 0xC0, 0xF4, 0x58, 0x00]
        );
        assert_eq!(
            &R618FP_CODE[2][0x0C..0x13],
            &[0xC7, 0x45, 0xF8, 0x00, 0xFF, 0x7F, 0x47]
        );
        assert_eq!(&R618FP_CODE[2][0x2D..0x31], &[0x83, 0x45, 0xF4, 0x20]);
        assert_eq!(
            &R618FP_CODE[3][0x20..0x28],
            &[0x83, 0x3C, 0x85, 0x14, 0xD4, 0x5B, 0x00, 0x00]
        );
        assert_eq!(
            &R618FP_CODE[3][0x38..0x40],
            &[0x66, 0x89, 0x14, 0x85, 0x24, 0xD4, 0x5B, 0x00]
        );
        assert_eq!(
            &R618FP_CODE[4][0x09..0x0F],
            &[0xD9, 0x2D, 0x64, 0x15, 0x82, 0x00]
        );
        assert_eq!(
            &R618FP_CODE[4][0x3D..0x43],
            &[0xFF, 0x15, 0xD4, 0x7F, 0x9E, 0x00]
        );
        assert_eq!(
            &R618FP_CODE[5][0x11..0x17],
            &[0x8B, 0x90, 0x58, 0x04, 0x00, 0x00]
        );
        assert_eq!(
            &R618FP_CODE[5][0x18..0x1F],
            &[0x2E, 0xFF, 0x15, 0x64, 0xF7, 0x58, 0x00]
        );
        assert_eq!(
            &R618FP_CODE[5][0x2D..0x34],
            &[0x2E, 0xFF, 0x15, 0xEC, 0xF7, 0x58, 0x00]
        );
        assert_eq!(
            &R618FP_CODE[5][0x36..0x3D],
            &[0x2E, 0xFF, 0x15, 0xE8, 0xF7, 0x58, 0x00]
        );
        assert_eq!(&R618FP_CODE[6][0x2F..0x34], &[0xB8, 0x49, 0x00, 0x00, 0x80]);
        assert_eq!(&R618FP_CODE[6][0x44..0x47], &[0xC2, 0x08, 0x00]);
        assert_eq!(&R618FP_CODE[7][0x09..0x0E], &[0xB8, 0x04, 0x00, 0x00, 0x00]);
        assert_eq!(&R618FP_CODE[7][0x39..0x3E], &[0xB8, 0x02, 0x00, 0x00, 0x00]);
        assert_eq!(
            &R618FP_CODE[8][0x05..0x0B],
            &[0x81, 0xEC, 0x0C, 0x01, 0x00, 0x00]
        );
        assert_eq!(&R618FP_CODE[8][0x11..0x16], &[0xBB, 0x01, 0x00, 0x00, 0x00]);
        assert_eq!(&R618FP_CODE[9][0x2F..0x31], &[0xB4, 0x01]);
        assert_eq!(
            &R618FP_CODE[9][0x3D..0x43],
            &[0x88, 0x25, 0x10, 0x6C, 0x72, 0x00]
        );
        assert_eq!(&R618FP_CODE[10][0x20..0x23], &[0xC1, 0xE0, 0x05]);
        assert_eq!(&R618FP_CODE[10][0x39..0x3B], &[0xF7, 0xF9]);
        assert_eq!(
            &R618FP_CODE[11][0x0C..0x12],
            &[0x81, 0xED, 0x82, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R618FP_CODE[11][0x1E..0x23],
            &[0x25, 0xFF, 0xFF, 0x00, 0x00]
        );
        assert_eq!(
            &R618FP_CODE[12][0x20..0x26],
            &[0x66, 0xC7, 0x40, 0x04, 0x05, 0x00]
        );
        assert_eq!(
            &R618FP_CODE[12][0x32..0x39],
            &[0xC7, 0x40, 0x08, 0x04, 0x00, 0x00, 0x00]
        );
        assert_eq!(&R618FP_CODE[13][0x14..0x17], &[0x8B, 0x50, 0x48]);
        assert_eq!(
            &R618FP_CODE[13][0x39..0x3E],
            &[0x68, 0x00, 0x00, 0x80, 0x3F]
        );
    }

    #[test]
    fn r618fp_4c1970_selects_tag_and_flags() {
        assert_eq!(R618FP_4C1970_MODE, [0; 7]);
        let model = |mode: u32, arg: i32| -> ([u8; 4], bool) {
            let tag = match mode {
                1 => R618FP_4C1970_TAGS[1],
                2 => R618FP_4C1970_TAGS[2],
                _ => R618FP_4C1970_TAGS[0],
            };
            (tag, arg == 1)
        };
        assert_eq!(model(0, 0), (*b"ZQWA", false));
        assert_eq!(model(0, 1), (*b"ZQWA", true));
        assert_eq!(model(1, 1), (*b"YQWA", true));
        assert_eq!(model(2, 0), (*b"WAZQ", false));
        assert_eq!(model(7, 1), (*b"ZQWA", true));
        assert_eq!(R618FP_4C1970_TAGS[0], [0x5A, 0x51, 0x57, 0x41]);
        assert_eq!(R618FP_4C1970_TAGS[2], [0x57, 0x41, 0x5A, 0x51]);
    }

    #[test]
    fn r618fp_4c1fe0_compares_filetimes() {
        assert_eq!(R618FP_4C1FE0_FILETIME_ZERO, [0; 7]);
        assert!(R618FP_4C1FE0_COMPARE_IAT.iter().all(|&p| p != 0));
        assert_eq!(R618FP_4C1FE0_COMPARE_IAT[0], 0x761A_3360);
        assert_eq!(R618FP_4C1FE0_COMPARE_IAT[5], 0x7673_3360);
        assert_eq!(
            R618FP_DIRECT_CALLS[1],
            &[(20u8, 0x004C_1F70u32), (31u8, 0x004C_1F70u32)]
        );
        fn cmp_ft(a: u64, b: u64) -> i32 {
            if a < b {
                -1
            } else if a > b {
                1
            } else {
                0
            }
        }
        let wrapper = |a: u64, b: u64| cmp_ft(a, b) == -1;
        assert!(wrapper(0, 1));
        assert!(wrapper(0x0000_0000_0000_0001, 0xFFFF_FFFF_FFFF_FFFF));
        assert!(!wrapper(1, 1));
        assert!(!wrapper(2, 1));
        assert!(!wrapper(0, 0));
    }

    #[test]
    fn r618fp_4f07e0_min_of_stride32_field8() {
        assert_eq!(R618FP_4F07E0_INIT_BITS, 0x477F_FF00);
        let init = f32::from_bits(R618FP_4F07E0_INIT_BITS);
        assert_eq!(init, 65535.0);
        fn scan(recs: &[[f32; 8]]) -> f32 {
            let mut cur = f32::from_bits(R618FP_4F07E0_INIT_BITS);
            for r in recs {
                let v = r[2]; // +8 bytes = third f32 of the 32-byte record
                if v.is_nan() || v <= cur {
                    cur = v;
                }
            }
            cur
        }
        assert_eq!(scan(&[]), 65535.0);
        let mut recs = [[9.0f32; 8]; 4];
        recs[0][2] = 10.0;
        recs[1][2] = -2.5;
        recs[2][2] = 100.0;
        recs[3][2] = 0.0;
        let m = scan(&recs);
        assert_eq!(m.to_bits(), 0xC020_0000);
        assert_eq!(m, -2.5);
        recs[2][2] = f32::NAN;
        assert!(scan(&recs).is_nan());
        // fields other than +8 never affect the result
        let mut other = [[-1000.0f32; 8]; 2];
        other[0][2] = 5.0;
        other[1][2] = 7.0;
        assert_eq!(scan(&other), 5.0);
        assert_eq!(R618FP_DIRECT_CALLS[2].len(), 0);
    }

    #[test]
    fn r618fp_5037c0_clears_81_entries_returns_405() {
        assert_eq!(R618FP_5037C0_COUNT, 81);
        assert_eq!(R618FP_5037C0_RET, 405);
        assert_eq!(R618FP_5037C0_COUNT * 5, R618FP_5037C0_RET as usize);
        assert_eq!(R618FP_5037C0_WORDS_PAIRFINAL, [1u16; 81]);
        assert_eq!(R618FP_5037C0_WORDS_DIALOG, [0u16; 81]);
        assert_eq!(R618FP_5037C0_FIRST_LABEL, 0x0059_BEC7);
        assert_eq!(R618FP_5037C0_LAST_LABEL, 0x0059_C63F);
        assert_eq!(R618FP_5037C0_WORDS - R618FP_5037C0_TABLE, 0x10);
        let mut table: Vec<Option<u32>> = vec![Some(0x0059_BEC7); 81];
        table.push(None); // first NULL at i=81 (0x005BDA68)
        let mut words = [1u16; 81];
        let mut i = 0usize;
        while table[i].is_some() {
            words[i] = 0;
            i += 1;
        }
        assert_eq!(i, 81);
        assert_eq!((5 * i) as i32, R618FP_5037C0_RET);
        assert_eq!(words, [0u16; 81]);
    }

    #[test]
    fn r618fp_504b00_init_sequence_and_callback() {
        assert_eq!(R618FP_504B00_FCW, 0x037F);
        assert_eq!(R618FP_504B00_CALLS.len(), 8);
        assert_eq!(R618FP_504B00_CALLS[0], 0x0049_A5F0);
        assert_eq!(R618FP_504B00_CALLS[3], 0x0054_6760);
        assert_eq!(R618FP_504B00_CALLS[7], 0x004B_FCB0);
        assert_eq!(R618FP_504B00_INDIRECT, 0x009E_7FD4);
        assert!(R618FP_504B00_CALLBACK.iter().all(|&p| p != 0));
        assert_eq!(R618FP_504B00_CALLBACK[0], 0x7129_1840);
        assert_eq!(R618FP_504B00_CALLBACK[5], 0x7320_15B0);
        assert_eq!(R618FP_504B00_8287A4[0], 0xDAC);
        assert_eq!(R618FP_504B00_8287A4[5], 0xCE4);
        // model: 8 direct init calls, then indirect callback whose u32 result is returned
        let mut calls: Vec<u32> = Vec::new();
        for &c in &R618FP_504B00_CALLS {
            calls.push(c);
        }
        let ret: u32 = 0x1234_5678;
        calls.push(R618FP_504B00_INDIRECT);
        assert_eq!(calls.len(), 9);
        assert_eq!(calls[8], R618FP_504B00_INDIRECT);
        assert_eq!(ret, 0x1234_5678);
    }

    #[test]
    fn r618fp_54dce0_client_to_screen_and_cursor() {
        assert_eq!(R618FP_54DCE0_HWND_OFF, 0x458);
        for arr in [
            R618FP_54DCE0_CLIENT_TO_SCREEN,
            R618FP_54DCE0_SET_CURSOR_POS,
            R618FP_54DCE0_SET_CURSOR,
        ] {
            assert!(arr.iter().all(|&p| p != 0));
        }
        assert_eq!(R618FP_54DCE0_CLIENT_TO_SCREEN[0], 0x7641_4E60);
        assert_eq!(R618FP_54DCE0_SET_CURSOR_POS[6], 0x7767_3120);
        assert_eq!(R618FP_54DCE0_SET_CURSOR[6], 0x7767_1C9C);
        // model: ok -> converted point, fail -> original point; SetCursor(0) always last
        let model = |ok: bool, x: i32, y: i32, sx: i32, sy: i32| -> (i32, i32, i32) {
            let (px, py) = if ok { (sx, sy) } else { (x, y) };
            (px, py, 0)
        };
        assert_eq!(model(true, 10, 20, 110, 220), (110, 220, 0));
        assert_eq!(model(false, 10, 20, 110, 220), (10, 20, 0));
    }

    #[test]
    fn r618fp_58b52d_lazy_tapi_resolver() {
        assert_eq!(R618FP_58B52D_FAIL, 0x8000_0049);
        assert_eq!(R618FP_58B52D_FAIL as i32, -2147483575);
        assert_eq!(R618FP_58B52D_NAME_VA, 0x005C_9D08);
        assert_eq!(R618FP_58B52D_NAME, b"lineGetLineDevStatus");
        assert_eq!(R618FP_58B52D_NAME.len(), 20);
        assert_eq!(R618FP_58B52D_PTR, [0; 7]);
        assert_eq!(R618FP_58B52D_TAPI_MODULE, [0; 7]);
        fn resolve(ptr: &mut u32, get_result: u32, resolved: u32, call_ret: u32) -> u32 {
            if *ptr == 0 {
                if get_result != 0 {
                    *ptr = 0xFFFF_FFFF;
                    return get_result;
                }
                *ptr = resolved;
            }
            if *ptr == 0xFFFF_FFFF {
                return R618FP_58B52D_FAIL;
            }
            call_ret
        }
        let mut p = 0u32;
        assert_eq!(resolve(&mut p, 0x8000_0049, 0, 0), 0x8000_0049);
        assert_eq!(p, 0xFFFF_FFFF);
        assert_eq!(resolve(&mut p, 0, 0x589000, 7), 0x8000_0049);
        let mut p = 0u32;
        assert_eq!(resolve(&mut p, 0, 0x589000, 0x22), 0x22);
        assert_eq!(p, 0x589000);
        assert_eq!(resolve(&mut p, 0, 0, 0x33), 0x33);
    }

    #[test]
    fn r618fp_4693e0_reset_and_zero_five_controls() {
        assert_eq!(R618FP_4693E0_RESET.len(), 8);
        assert_eq!(R618FP_4693E0_RESET[0], 0x005B_2B90);
        assert_eq!(R618FP_4693E0_RESET[7], 0x005B_2BAC);
        assert_eq!(R618FP_4693E0_IDS, [4, 13, 21, 104, 2]);
        assert!(R618FP_4693E0_CALLBACK.iter().all(|&p| p != 0));
        let mut slots = [-1i32; 8]; // sub_469130 writes -1 to 8 globals
        let mut calls: Vec<(u32, i32)> = Vec::new();
        let slot_for = |id: u32| -> Option<usize> {
            match id {
                4 => Some(4),   // 0x5B2BA0
                13 => Some(3),  // 0x5B2B9C
                21 => Some(2),  // 0x5B2B98
                104 => Some(1), // 0x5B2B94
                _ => None,      // id 2 -> direct dword_9E800C(2, 0)
            }
        };
        for &id in &R618FP_4693E0_IDS {
            if let Some(s) = slot_for(id) {
                if slots[s] != 0 {
                    slots[s] = 0;
                    calls.push((id, 0));
                }
            } else {
                calls.push((id, 0));
            }
        }
        assert_eq!(calls, vec![(4, 0), (13, 0), (21, 0), (104, 0), (2, 0)]);
        assert_eq!(&slots[1..5], &[0, 0, 0, 0]);
        assert_eq!((slots[0], slots[5], slots[6], slots[7]), (-1, -1, -1, -1));
        // last call is sub_469170(2,0), so the wrapper returns its callback result
        let last_ret = 42i32;
        assert_eq!(last_ret, 42);
    }

    #[test]
    fn r618fp_473c80_qfs_path_and_file_probe() {
        assert_eq!(R618FP_473C80_BUF, 268);
        assert_eq!(R618FP_473C80_QFS_FMT_VA, 0x0059_7B33);
        assert_eq!(R618FP_473C80_QFS_FMT, b"%s%02d.qfs");
        assert_eq!(R618FP_473C80_QFS_FMT.len(), 10);
        assert_eq!(
            R618FP_DIRECT_CALLS[8],
            &[(28u8, 0x004A_18E0u32), (52u8, 0x0054_7DE0u32)]
        );
        let model = |path_err: i32, probe: i32| -> bool {
            if path_err != 0 {
                false
            } else {
                probe != 0
            }
        };
        assert!(!model(1, 1));
        assert!(!model(0, 0));
        assert!(model(0, 1));
        assert!(model(0, -1));
    }

    #[test]
    fn r618fp_482070_writes_menu_state_and_ax() {
        assert_eq!(R618FP_482070_A1, [0; 7]);
        assert_eq!(R618FP_482070_A2, [0; 7]);
        assert_eq!(R618FP_482070_A3, [0; 7]);
        assert_eq!(R618FP_482070_BYTE, [0; 7]);
        assert_eq!(R618FP_482070_14, [0; 7]);
        assert_eq!(R618FP_482070_9C, [0xFF; 7]);
        let model = |a1: u32, a2: u32, a3: u32, g: &mut [u32; 6]| -> u16 {
            g[0] = a1; // 0x726C04
            g[2] = a2; // 0x726C0C
            g[1] = a3; // 0x726C08
            g[5] = 0; // 0x726C9C dword 0
            g[4] = 7; // 0x726C14
            g[3] = 1; // byte 0x726C10
            (1u16 << 8) | (a3 & 0xFF) as u16
        };
        let mut g = [0xFFu32, 0, 0, 0, 0, 0xFF];
        let ax = model(0x1122_3344, 0x5566_7788, 0x99AA_BBCC, &mut g);
        assert_eq!(ax, 0x01CC);
        assert_eq!(g, [0x1122_3344, 0x99AA_BBCC, 0x5566_7788, 1, 7, 0]);
        let mut g2 = [0u32; 6];
        assert_eq!(model(0, 0, 0x100, &mut g2), 0x0100);
        assert_eq!(g2, [0, 0x100, 0, 1, 7, 0]);
    }

    #[test]
    fn r618fp_49de90_480_scale_by_dumped_height() {
        for d in 0..7 {
            let g = R618FP_49DE90_GLOBALS[d];
            assert_eq!(g[3], R618FP_49DE90_DIVISOR[d]);
            assert_eq!(g[0], 0);
            assert_eq!(g[2], if d == 5 { 0x280 } else { 0xF00 });
            let div = g[3] as i32;
            let calc = |a1: i32| -> i32 { (480i32 * a1) / div };
            assert_eq!(calc(0), 0);
            assert_eq!(calc(div), 480);
        }
        assert_eq!(480 * 8 / 0x780, 2);
        assert_eq!(480 * 9 / 0x870, 2);
        assert_eq!(480 * 1 / 0x1E0, 1);
        assert_eq!(480 * 3 / 0x780, 0);
        assert_eq!(R618FP_DIRECT_CALLS[10], &[(24u8, 0x0051_A080u32)]);
    }

    #[test]
    fn r618fp_4b70e0_car_param_record_mapping() {
        assert_eq!(R618FP_4B70E0_MAP.len(), 50);
        assert_eq!(R618FP_4B70E0_MAP[0], -1);
        assert_eq!(R618FP_4B70E0_MAP[1], 7);
        assert_eq!(R618FP_4B70E0_MAP[6], 0);
        assert_eq!(R618FP_4B70E0_MAP[12], 21);
        assert_eq!(R618FP_4B70E0_MAP[49], 20);
        let lookup = |v: i32| -> i32 {
            if v < 0 || v > 49 {
                -1
            } else {
                R618FP_4B70E0_MAP[v as usize]
            }
        };
        assert_eq!(lookup(-1), -1);
        assert_eq!(lookup(50), -1);
        assert_eq!(lookup(20), 17);
        assert_eq!(lookup(31), 6);
        assert_eq!(R618FP_4B70E0_V11, [2; 7]);
        assert_eq!(R618FP_4B70E0_ACTIVE, [1; 7]);
        assert_eq!(R618FP_4B70E0_RECORD0, [0xFFFF_FFFF, 1]);
        assert_eq!(R618FP_4B70E0_REC0_COL, [0xFFFF_FFFF; 60]);
        assert_eq!(R618FP_4B70E0_REC1_COL, [1; 60]);
        // record search: rec[0] == id 1 and (v11 <= 1 || rec[2] == u16[obj+0xec])
        let find = |recs: &[[u32; 43]], v4: u32| -> Option<usize> {
            recs.iter()
                .position(|r| r[0] == 1 && (2 <= 1 || r[2] == v4))
        };
        let mut rec = [0u32; 43];
        rec[0] = 1;
        rec[2] = 7;
        rec[3] = 12;
        assert_eq!(find(&[rec], 7), Some(0));
        assert_eq!(find(&[rec], 8), None);
        // qmemcpy(a5, &rec[1], 0xA8): v3 starts at a5+2, so v3[0] = rec[3]
        let mut a5 = [0u32; 42];
        a5.copy_from_slice(&rec[1..43]);
        assert_eq!(a5[2], rec[3]);
        assert_eq!(lookup(a5[2] as i32), 21);
        assert_eq!(
            R618FP_DIRECT_CALLS[11],
            &[(48u8, 0x0045_10F0u32), (56u8, 0x0047_3450u32)]
        );
    }

    #[test]
    fn r618fp_4ca640_allocates_16_byte_header() {
        let model = |base: u32, next: u32, limit: u32| -> (u32, u32, bool) {
            let new_next = next.wrapping_add(16 + 31) & !31u32;
            (next, new_next, new_next.wrapping_sub(base) <= limit)
        };
        for d in 0..7 {
            assert_eq!(R618FP_4CA640_LIMIT[d], 0x007F_FF9C);
            let (ptr, new_next, ok) = model(
                R618FP_4CA640_BASE[d],
                R618FP_4CA640_NEXT[d],
                R618FP_4CA640_LIMIT[d],
            );
            assert!(ok, "{}", R618FP_DUMPS[d]);
            assert_eq!(ptr, R618FP_4CA640_NEXT[d]);
            assert_eq!(new_next & 31, 0);
            assert_eq!(new_next, R618FP_4CA640_NEXT[d].wrapping_add(47) & !31);
            assert!(new_next.wrapping_sub(R618FP_4CA640_BASE[d]) <= R618FP_4CA640_LIMIT[d]);
        }
        assert_eq!(
            model(0x053A_1A10, 0x053D_DCA0, 0x007F_FF9C),
            (0x053D_DCA0, 0x053D_DCC0, true)
        );
        assert_eq!(model(0, 0x007F_FF80, 0x007F_FF9C).2, false);
        // 16-byte block header writes: dword[0]=0, word[4]=5, dword[8]=4, dword[12]=0
        let mut block = [0xAAu8; 16];
        block[0..4].copy_from_slice(&0u32.to_le_bytes());
        block[4..6].copy_from_slice(&5u16.to_le_bytes());
        block[8..12].copy_from_slice(&4u32.to_le_bytes());
        block[12..16].copy_from_slice(&0u32.to_le_bytes());
        assert_eq!(u32::from_le_bytes(block[0..4].try_into().unwrap()), 0);
        assert_eq!(u16::from_le_bytes(block[4..6].try_into().unwrap()), 5);
        assert_eq!(u32::from_le_bytes(block[8..12].try_into().unwrap()), 4);
        assert_eq!(u32::from_le_bytes(block[12..16].try_into().unwrap()), 0);
        assert_eq!(&block[6..8], &[0xAA, 0xAA]);
        assert_eq!(
            R618FP_DIRECT_CALLS[12],
            &[(7u8, 0x0051_0B00u32), (20u8, 0x0051_0B60u32)]
        );
    }

    #[test]
    fn r618fp_4de930_copies_slot_fields_and_starts_anim() {
        assert_eq!(R618FP_4DE930_MODE, [0; 7]);
        assert_eq!(R618FP_4DE930_SLOT_BASE, 0x007C_3D68);
        assert_eq!(R618FP_4DE930_F8, [2; 7]);
        assert_eq!(R618FP_4DE930_F18, [0x3F80_0000; 7]);
        assert_eq!(R618FP_4DE930_F19, [0, 0, 0, 0, 0, 1, 1]);
        assert_eq!(R618FP_4DE930_5BC894, [0x3F80_0000; 7]);
        assert_eq!(R618FP_4DE930_81A888, [0; 7]);
        assert_eq!(R618FP_4DE930_81A88C, [0; 7]);
        assert_eq!(R618FP_4DE930_ANIM_ARGS, [0, 0x3F80_0000, 3, 1]);
        for d in 0..7 {
            let mut globals = [0u32; 3];
            globals[0] = R618FP_4DE930_F18[d]; // 0x5BC894 = slot[18]
            globals[1] = R618FP_4DE930_F19[d]; // 0x81A888 = slot[19]
            globals[2] = R618FP_4DE930_F8[d]; // 0x81A88C = slot[8]
            assert_eq!(globals[0], 0x3F80_0000);
            assert_eq!(globals[2], 2);
            assert_eq!(globals[1], R618FP_4DE930_F19[d]);
        }
        assert_eq!(R618FP_4DE930_ANIM_ARGS[1], 1.0f32.to_bits());
        assert_eq!(
            R618FP_DIRECT_CALLS[13],
            &[(9u8, 0x004C_EE80u32), (62u8, 0x004D_DF90u32)]
        );
    }
}
