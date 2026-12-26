//! Round 621 Batch GQ -- dump-numeric alignment of 14 functions (128-131 B).
//!
//! Evidence: every code byte, direct `call rel32` target and immediate below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! The dump globals/tables quoted in the tests were read through the same kit.

#![allow(dead_code)]

pub const R621GQ_DUMPS: [&str; 7] = crate::common::DUMPS;

pub const R621GQ_NAMES: [&str; 14] = [
    "sub_408150",
    "sub_42E940",
    "sub_46E3D0",
    "sub_472250",
    "sub_488760",
    "sub_46E0D0",
    "sub_508B90",
    "sub_5104D0",
    "sub_539090",
    "sub_567870",
    "sub_431C60",
    "sub_49A5F0",
    "sub_5301B0",
    "sub_40CAC0",
];

pub const R621GQ_EAS: [u32; 14] = [
    0x00408150, 0x0042E940, 0x0046E3D0, 0x00472250, 0x00488760, 0x0046E0D0, 0x00508B90, 0x005104D0,
    0x00539090, 0x00567870, 0x00431C60, 0x0049A5F0, 0x005301B0, 0x0040CAC0,
];

pub const R621GQ_SIZES: [u16; 14] = [
    128, 128, 128, 128, 128, 129, 129, 129, 129, 129, 130, 130, 130, 131,
];

pub const R621GQ_CODE_SHA256: [&str; 14] = [
    "a82ad8f73599077e0a38bddb4b7753f2116cd606c2854fe6673c4ae4e5db3d2f",
    "dbb9c72d01fa0b59aef304c5c0af1432573a175e9c5a9608208fb59d5d2a8121",
    "a64df5c00e6b1c4719626587d9ef73c463b333b8a7cd3e650e65c681da265b4c",
    "30f6735bec9e98ba5b182ffdfc7f56be7d59194015ba5959cc4c42279ed0acaf",
    "b145f82dd10dc4069886a95f86c1c0b2e2108c2eedbaecc9feb5a8ec3673cece",
    "8e20b3b1a09b0b507b8a9a5d97f4d4d7ac220987d25f7425e5c771fc42a3a6d3",
    "af45a5f5a6a3b09dc376c66748dfef167fd24dafffab78eba599d04420fe2f58",
    "878e896c78000d1b856d96cd5ef1a30cf08d0e90e336cadc6d41f6bbdf38e016",
    "925b18214463791cb96361b2b3171e1440ca9c84a044f2356d47d84ee96b7dd3",
    "1373831d9934cb440d9de2ed38e7f7e8a778a3f5477f0efee5afd371d849fbee",
    "49ef82f3144247e42070e43f854f59f411e453cea84d28a9094c92d4022f8cb9",
    "6cf9060eb66a2e3a682d2ade3be9d95430a7f7af82e6aa9c0062a2e6dc566277",
    "ecedaf028adad7e9327b373833327a2ea928c732a92dbb7db5bbc8f35fc72ced",
    "18ad4dac0e5887205967100188b5066a3d225c1fb83037134827c3f3448a2eb7",
];

pub const R621GQ_CODE_FNV64: [u64; 14] = [
    0x7983_CE97_1057_EAAF,
    0x7927_EBD8_C73E_7785,
    0x85FF_4F02_6118_5D9D,
    0xCA57_4B3A_BA64_2AB1,
    0x4755_EE32_0A40_D04D,
    0xA08A_E8D7_D34E_7A34,
    0x4F8C_1A43_ABCB_10FA,
    0x6D63_4FF2_463C_4B52,
    0xD54A_981A_DDC3_6074,
    0x24FF_B525_B400_40D0,
    0x5EF0_A78C_715F_5FE7,
    0x6545_6442_A13A_ACCE,
    0xE0DE_113C_BA92_F858,
    0x6A8B_20DF_285D_6F83,
];

pub const R621GQ_DIRECT_CALLS: [&[(u16, u32)]; 14] = [
    &[(0x72, 0x00407AA0)],
    &[(0x52, 0x0054AE20), (0x73, 0x0054AE20)],
    &[(0x2B, 0x0046E3D0), (0x62, 0x0046EA10)],
    &[(0x38, 0x004720B0), (0x54, 0x00472110)],
    &[(0x1A, 0x00545990), (0x36, 0x00546C10)],
    &[(0x20, 0x0046F430)],
    &[(0x6A, 0x004F0080)],
    &[
        (0x11, 0x00546C10),
        (0x22, 0x00510570),
        (0x45, 0x00514AC0),
        (0x61, 0x00517360),
        (0x77, 0x00514AC0),
    ],
    &[(0x21, 0x005471E0), (0x32, 0x005471C0), (0x72, 0x005277D0)],
    &[],
    &[(0x17, 0x00545990), (0x46, 0x00431AB0), (0x57, 0x00545B30)],
    &[
        (0x1A, 0x004FC9D0),
        (0x2C, 0x00545E80),
        (0x3A, 0x00547DE0),
        (0x4E, 0x005515C0),
        (0x64, 0x00551720),
        (0x70, 0x00545B30),
    ],
    &[],
    &[(0x53, 0x0041C9C0)],
];

pub const R621GQ_CODE: [&[u8]; 14] = [
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x31, 0xD2, 0x89,
        0x55, 0xF8, 0xEB, 0x12, 0x8B, 0x45, 0xFC, 0x83, 0xB8, 0x88, 0x02, 0x00, 0x00, 0x03, 0x74,
        0x3C, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x3B, 0x05, 0xD8, 0x1D, 0x68,
        0x00, 0x7D, 0x49, 0x8B, 0x45, 0xF8, 0x8B, 0x04, 0x85, 0xD4, 0x1D, 0x68, 0x00, 0x89, 0x45,
        0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x80, 0x98, 0x02, 0x00, 0x00, 0x8B, 0x58, 0x08, 0x8B, 0x55,
        0xF4, 0x3B, 0x9A, 0xB4, 0x05, 0x00, 0x00, 0x75, 0xCB, 0x80, 0x38, 0x05, 0x74, 0xBA, 0xEB,
        0xC4, 0x8B, 0x45, 0xF4, 0x6A, 0x00, 0x8B, 0x98, 0xB4, 0x05, 0x00, 0x00, 0x6A, 0x64, 0x8B,
        0x45, 0xF8, 0xBA, 0x05, 0x00, 0x00, 0x00, 0x31, 0xC9, 0xE8, 0xD9, 0xF8, 0xFF, 0xFF, 0xEB,
        0xA6, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45,
        0xFC, 0xC7, 0x04, 0x85, 0x60, 0xF3, 0x5C, 0x00, 0x01, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC,
        0x31, 0xC9, 0x89, 0x0C, 0x85, 0x78, 0xF3, 0x5C, 0x00, 0x83, 0x7D, 0xFC, 0x04, 0x75, 0x11,
        0xBB, 0xFF, 0xFF, 0xFF, 0xFF, 0xBA, 0x05, 0x00, 0x00, 0x00, 0xA1, 0x74, 0xF2, 0x5C, 0x00,
        0xEB, 0x35, 0x8B, 0x75, 0xFC, 0x83, 0xFE, 0x05, 0x75, 0x19, 0xBB, 0xFF, 0xFF, 0xFF, 0xFF,
        0xA1, 0x7C, 0xF2, 0x5C, 0x00, 0x89, 0xF2, 0xE8, 0x89, 0xC4, 0x11, 0x00, 0x89, 0xEC, 0x5D,
        0x5E, 0x5A, 0x59, 0x5B, 0xC3, 0x8B, 0x45, 0xFC, 0xBB, 0xFF, 0xFF, 0xFF, 0xFF, 0xBA, 0x05,
        0x00, 0x00, 0x00, 0x8B, 0x04, 0xC5, 0xCC, 0xF2, 0x5C, 0x00, 0xE8, 0x68, 0xC4, 0x11, 0x00,
        0x89, 0xEC, 0x5D, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8,
        0x10, 0x74, 0x06, 0x83, 0x7D, 0xF8, 0x13, 0x75, 0x1A, 0x31, 0xDB, 0x89, 0x5D, 0xFC, 0xEB,
        0x03, 0xFF, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x10, 0x7D, 0x51, 0x8B, 0x45, 0xFC, 0xE8, 0xD0,
        0xFF, 0xFF, 0xFF, 0xEB, 0xED, 0x83, 0x7D, 0xF8, 0x10, 0x7D, 0x41, 0x83, 0x7D, 0xF8, 0x00,
        0x7C, 0x3B, 0x8B, 0x45, 0xF8, 0x83, 0x3C, 0x85, 0x48, 0x94, 0x68, 0x00, 0x00, 0x74, 0x2E,
        0x8B, 0x55, 0xF8, 0x89, 0xD0, 0xC1, 0xE0, 0x04, 0x01, 0xD0, 0xF6, 0x04, 0xC5, 0x2C, 0x95,
        0x68, 0x00, 0x08, 0x74, 0x1A, 0x8B, 0x45, 0xF8, 0xE8, 0xD9, 0x05, 0x00, 0x00, 0x8B, 0x45,
        0xF8, 0x6A, 0x10, 0x8B, 0x04, 0x85, 0x48, 0x94, 0x68, 0x00, 0x50, 0x8B, 0x10, 0xFF, 0x52,
        0x58, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x52, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x20, 0x89, 0xF2, 0xA1, 0x24, 0xA2, 0x68,
        0x00, 0x89, 0x45, 0xFC, 0x31, 0xC9, 0x89, 0x4D, 0xF0, 0x89, 0x4D, 0xF4, 0x83, 0x7D, 0xFC,
        0x00, 0x74, 0x47, 0x8B, 0x45, 0xFC, 0x8B, 0x00, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xFC, 0xF6,
        0x80, 0x78, 0x03, 0x00, 0x00, 0x10, 0x74, 0x2B, 0x8B, 0x45, 0xFC, 0xE8, 0x23, 0xFE, 0xFF,
        0xFF, 0x8B, 0x45, 0xFC, 0x8D, 0x7D, 0xE8, 0x8D, 0x75, 0xF0, 0xA5, 0xA5, 0x50, 0x8B, 0x7D,
        0xEC, 0x57, 0x8B, 0x45, 0xE8, 0x50, 0x8D, 0x75, 0xF0, 0xE8, 0x67, 0xFE, 0xFF, 0xFF, 0xA1,
        0x24, 0xA2, 0x68, 0x00, 0xEB, 0x03, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0xEB, 0xB3, 0x8D,
        0x7D, 0xE0, 0x8D, 0x75, 0xF0, 0xA5, 0xA5, 0x8D, 0x75, 0xE0, 0x89, 0xD7, 0xA5, 0xA5, 0x89,
        0xD0, 0x89, 0xEC, 0x5D, 0x5F, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0xBB, 0x10, 0x00, 0x00,
        0x00, 0xBA, 0x1C, 0x00, 0x00, 0x00, 0xB8, 0x43, 0x66, 0x59, 0x00, 0xE8, 0x11, 0xD2, 0x0B,
        0x00, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x00, 0x75, 0x04, 0x31, 0xC0, 0xEB, 0x4E, 0x8B,
        0x45, 0xF8, 0xBB, 0x1C, 0x00, 0x00, 0x00, 0x31, 0xD2, 0xE8, 0x75, 0xE4, 0x0B, 0x00, 0x8B,
        0x45, 0xF4, 0x8B, 0x80, 0xDC, 0x00, 0x00, 0x00, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00,
        0x75, 0x0E, 0x8B, 0x45, 0xF8, 0x8B, 0x55, 0xF4, 0x89, 0x82, 0xDC, 0x00, 0x00, 0x00, 0xEB,
        0x1A, 0x8B, 0x45, 0xFC, 0x83, 0x38, 0x00, 0x74, 0x0A, 0x8B, 0x45, 0xFC, 0x8B, 0x00, 0x89,
        0x45, 0xFC, 0xEB, 0xEE, 0x8B, 0x45, 0xF8, 0x8B, 0x55, 0xFC, 0x89, 0x02, 0xB8, 0x01, 0x00,
        0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x89, 0x5D,
        0xF8, 0x8B, 0x4D, 0xF8, 0x8B, 0x55, 0xF4, 0x6A, 0x00, 0x8B, 0x45, 0xF0, 0xBB, 0x01, 0x00,
        0x00, 0x00, 0xE8, 0x3B, 0x13, 0x00, 0x00, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xF8, 0x00, 0x75,
        0x20, 0x8B, 0x55, 0xF0, 0x89, 0xD0, 0xC1, 0xE0, 0x04, 0x01, 0xD0, 0xC1, 0xE0, 0x03, 0x8B,
        0x55, 0xF4, 0xC1, 0xE2, 0x03, 0x01, 0xC2, 0x8B, 0x45, 0xFC, 0x89, 0x82, 0x74, 0x95, 0x68,
        0x00, 0xEB, 0x2B, 0xB8, 0x64, 0x00, 0x00, 0x00, 0x8B, 0x4D, 0xFC, 0x29, 0xC8, 0x89, 0x45,
        0xFC, 0x8B, 0x55, 0xF0, 0x89, 0xD0, 0xC1, 0xE0, 0x04, 0x01, 0xC2, 0xC1, 0xE2, 0x03, 0x8B,
        0x45, 0xF4, 0xC1, 0xE0, 0x03, 0x01, 0xC2, 0x8B, 0x45, 0xFC, 0x89, 0x82, 0x78, 0x95, 0x68,
        0x00, 0x8B, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0xFF, 0x15, 0x1C, 0x80, 0x9E,
        0x00, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xF6, 0x40, 0x75, 0x80, 0x75, 0x26, 0x8B, 0x45,
        0xFC, 0x8B, 0x40, 0x74, 0x83, 0xE0, 0x0F, 0x83, 0xF8, 0x01, 0x75, 0x0C, 0x8B, 0x45, 0xFC,
        0x81, 0x78, 0x70, 0x00, 0x00, 0x20, 0x00, 0x7F, 0x0C, 0x8B, 0x45, 0xFC, 0x81, 0x78, 0x70,
        0x00, 0x00, 0x40, 0x00, 0x7E, 0x13, 0xBB, 0x00, 0x01, 0x00, 0x00, 0x89, 0x1D, 0x00, 0xED,
        0x5B, 0x00, 0x89, 0x1D, 0xFC, 0xEC, 0x5B, 0x00, 0xEB, 0x15, 0xB8, 0x80, 0x00, 0x00, 0x00,
        0xBF, 0x00, 0x01, 0x00, 0x00, 0xA3, 0x00, 0xED, 0x5B, 0x00, 0x89, 0x3D, 0xFC, 0xEC, 0x5B,
        0x00, 0xE8, 0x81, 0x74, 0xFE, 0xFF, 0xA1, 0x5C, 0x3B, 0x85, 0x00, 0xA3, 0x58, 0x8F, 0x82,
        0x00, 0x89, 0xEC, 0x5D, 0x5F, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x40, 0xBB, 0x40, 0x00, 0x00, 0x00, 0x8D, 0x45, 0xC0,
        0x31, 0xD2, 0xE8, 0x2A, 0x67, 0x03, 0x00, 0x83, 0x7D, 0x0C, 0x00, 0x75, 0x18, 0x8B, 0x45,
        0x10, 0x8D, 0x55, 0xC0, 0xE8, 0x79, 0x00, 0x00, 0x00, 0x8B, 0x55, 0x10, 0x8D, 0x5D, 0xC0,
        0x8B, 0x52, 0x44, 0x31, 0xC0, 0xEB, 0x43, 0x83, 0x7D, 0x0C, 0xDC, 0x75, 0x31, 0x8B, 0x55,
        0x10, 0x8D, 0x5D, 0xC0, 0x8B, 0x52, 0x44, 0x31, 0xC0, 0xE8, 0xA6, 0x45, 0x00, 0x00, 0x8B,
        0x45, 0x10, 0xBA, 0x6C, 0x35, 0x85, 0x00, 0x8B, 0x40, 0x44, 0x31, 0xDB, 0xA3, 0x6C, 0x35,
        0x85, 0x00, 0xB8, 0x1B, 0x00, 0x00, 0x00, 0xE8, 0x2A, 0x6E, 0x00, 0x00, 0x89, 0xEC, 0x5D,
        0x5B, 0xC3, 0x8B, 0x55, 0x10, 0x8B, 0x52, 0x44, 0x8B, 0x45, 0x0C, 0x8D, 0x5D, 0xC0, 0xE8,
        0x74, 0x45, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x24, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xFC, 0x8B, 0x45, 0xF4,
        0x8B, 0x40, 0x04, 0x8B, 0x40, 0x04, 0x89, 0x45, 0xF8, 0xD9, 0x45, 0x08, 0x83, 0xEC, 0x04,
        0xD9, 0x1C, 0x24, 0xE8, 0x2A, 0xE1, 0x00, 0x00, 0xD9, 0x5D, 0xDC, 0xD9, 0x45, 0x08, 0x83,
        0xEC, 0x04, 0xD9, 0x1C, 0x24, 0xE8, 0xF9, 0xE0, 0x00, 0x00, 0xD9, 0x5D, 0xE4, 0x31, 0xD2,
        0x89, 0x55, 0xE0, 0x8B, 0x45, 0xE4, 0x89, 0x45, 0xE8, 0x89, 0x55, 0xEC, 0x8B, 0x45, 0xDC,
        0x89, 0x45, 0xF0, 0xFF, 0x4D, 0xF8, 0x83, 0x7D, 0xF8, 0xFF, 0x74, 0x24, 0x68, 0x30, 0x3A,
        0x5C, 0x00, 0x8D, 0x45, 0xE8, 0x50, 0x8D, 0x45, 0xDC, 0x8B, 0x55, 0xFC, 0x50, 0x8B, 0x45,
        0xF4, 0x8B, 0x40, 0x04, 0x68, 0x00, 0x00, 0x80, 0x3F, 0xE8, 0xC9, 0xE6, 0xFE, 0xFF, 0x85,
        0xC0, 0x75, 0xD3, 0x89, 0xEC, 0x5D, 0xC2, 0x04, 0x00,
    ],
    &[
        0x53, 0x52, 0x56, 0x55, 0x89, 0xC3, 0x8B, 0x15, 0x44, 0x62, 0x5C, 0x00, 0xF7, 0xD3, 0x85,
        0xD2, 0x74, 0x19, 0x85, 0xDB, 0x7C, 0x15, 0x3B, 0x1D, 0x40, 0x62, 0x5C, 0x00, 0x7D, 0x0D,
        0x89, 0xDE, 0x89, 0xD0, 0xC1, 0xE6, 0x05, 0x80, 0x3C, 0x06, 0x00, 0x75, 0x07, 0x31, 0xC0,
        0x5D, 0x5E, 0x5A, 0x5B, 0xC3, 0x57, 0x51, 0x6A, 0x00, 0x2E, 0xFF, 0x15, 0x40, 0xF6, 0x58,
        0x00, 0xA1, 0x44, 0x62, 0x5C, 0x00, 0x01, 0xF0, 0x8B, 0x78, 0x14, 0x85, 0xFF, 0x75, 0x23,
        0x6A, 0x01, 0x57, 0x57, 0x8B, 0x68, 0x04, 0x55, 0x2E, 0xFF, 0x15, 0x3C, 0xF6, 0x58, 0x00,
        0x89, 0xC2, 0xA1, 0x44, 0x62, 0x5C, 0x00, 0x01, 0xF0, 0x89, 0x50, 0x18, 0x83, 0xFA, 0xFF,
        0x75, 0x03, 0x89, 0x78, 0x18, 0xA1, 0x44, 0x62, 0x5C, 0x00, 0xC1, 0xE3, 0x05, 0x8B, 0x44,
        0x03, 0x18, 0x59, 0x5F, 0x5D, 0x5E, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0xBB, 0x10, 0x00, 0x00, 0x00, 0xBA, 0x0C,
        0x00, 0x00, 0x00, 0xB8, 0x4F, 0x28, 0x59, 0x00, 0xE8, 0x14, 0x3D, 0x11, 0x00, 0x89, 0x45,
        0xF8, 0x83, 0x7D, 0xF8, 0x00, 0x75, 0x04, 0x31, 0xC0, 0xEB, 0x53, 0x8B, 0x45, 0xF8, 0xC7,
        0x00, 0x46, 0x47, 0x49, 0x42, 0x8B, 0x45, 0xF8, 0xC7, 0x40, 0x04, 0x00, 0x00, 0x00, 0x00,
        0x8B, 0x45, 0xF8, 0xC7, 0x40, 0x08, 0x00, 0x00, 0x00, 0x00, 0xE8, 0x05, 0xFE, 0xFF, 0xFF,
        0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x75, 0x10, 0x8B, 0x45, 0xF8, 0xE8, 0x74, 0x3E,
        0x11, 0x00, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3, 0x8B, 0x45, 0xFC, 0x8B, 0x55,
        0xF8, 0x89, 0x42, 0x04, 0x8B, 0x45, 0xF8, 0x8B, 0x50, 0x04, 0x8B, 0x45, 0xF8, 0x89, 0x50,
        0x08, 0x8B, 0x45, 0xF8, 0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x00, 0x01, 0x00, 0x00, 0x83, 0x3D, 0xE4,
        0xB3, 0x72, 0x00, 0x00, 0x74, 0x66, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xE8, 0xC1, 0x23, 0x06,
        0x00, 0x50, 0x68, 0xD1, 0x77, 0x59, 0x00, 0x8D, 0x85, 0x00, 0xFF, 0xFF, 0xFF, 0x50, 0xE8,
        0x5F, 0xB8, 0x0A, 0x00, 0x83, 0xC4, 0x0C, 0x8D, 0x85, 0x00, 0xFF, 0xFF, 0xFF, 0xE8, 0xB1,
        0xD7, 0x0A, 0x00, 0x85, 0xC0, 0x74, 0x10, 0xBA, 0x80, 0x01, 0x00, 0x00, 0x8D, 0x85, 0x00,
        0xFF, 0xFF, 0xFF, 0xE8, 0x7D, 0x6F, 0x0B, 0x00, 0xBB, 0x8C, 0x26, 0x07, 0x00, 0x8D, 0x85,
        0x00, 0xFF, 0xFF, 0xFF, 0x8B, 0x15, 0xE4, 0xB3, 0x72, 0x00, 0xE8, 0xC7, 0x70, 0x0B, 0x00,
        0xA1, 0xE4, 0xB3, 0x72, 0x00, 0x31, 0xC9, 0xE8, 0xCB, 0xB4, 0x0A, 0x00, 0x89, 0x0D, 0xE4,
        0xB3, 0x72, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x1C, 0x89, 0x45, 0xE4, 0x89, 0x55, 0xE8, 0x89, 0x5D,
        0xEC, 0x31, 0xD2, 0x89, 0x55, 0xF0, 0x89, 0x55, 0xF4, 0xEB, 0x06, 0x8B, 0x45, 0xF4, 0xFF,
        0x45, 0xF4, 0x8B, 0x45, 0xF4, 0x3B, 0x45, 0xE8, 0x7D, 0x49, 0x31, 0xFF, 0x89, 0x7D, 0xF8,
        0xEB, 0x14, 0xC7, 0x45, 0xF0, 0x01, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8,
        0x8B, 0x45, 0xE4, 0x83, 0x45, 0xE4, 0x04, 0x8B, 0x45, 0xF8, 0x3B, 0x45, 0xEC, 0x7D, 0xCF,
        0x8B, 0x45, 0xE4, 0x8B, 0x00, 0x25, 0x00, 0x00, 0x00, 0xFF, 0x89, 0x45, 0xFC, 0x81, 0x7D,
        0xFC, 0x00, 0x00, 0x00, 0xFF, 0x74, 0xD5, 0x83, 0x7D, 0xFC, 0x00, 0x74, 0xC8, 0xB8, 0x02,
        0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5F, 0xC3, 0x8B, 0x45, 0xF0, 0x85, 0xC0, 0x74, 0x05,
        0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5F, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x31, 0xD2, 0x89, 0x55, 0xF4,
        0xEB, 0x06, 0x8B, 0x45, 0xF4, 0xFF, 0x45, 0xF4, 0x8B, 0x45, 0xF4, 0x3B, 0x05, 0x60, 0x1A,
        0x66, 0x00, 0x7D, 0x5A, 0x8B, 0x45, 0xF4, 0x8B, 0x04, 0x85, 0x88, 0x1A, 0x66, 0x00, 0x89,
        0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xF6, 0x80, 0xF8, 0x01, 0x00, 0x00, 0x01, 0x75, 0x0C, 0x8B,
        0x45, 0xFC, 0xF6, 0x80, 0xF8, 0x01, 0x00, 0x00, 0x20, 0x74, 0xCA, 0x8B, 0x55, 0xF0, 0x8B,
        0x45, 0xFC, 0x8B, 0x80, 0xF8, 0x00, 0x00, 0x00, 0xE8, 0xA8, 0xFE, 0x00, 0x00, 0x89, 0x45,
        0xF8, 0x83, 0x7D, 0xF8, 0x00, 0x7E, 0x05, 0x8B, 0x45, 0xF8, 0xEB, 0x05, 0x8B, 0x45, 0xF8,
        0xF7, 0xD8, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x31, 0x7D, 0x9D, 0x8B, 0x45, 0xFC, 0x89,
        0xEC, 0x5D, 0x5A, 0xC3, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
];

// ============================================================================
// Per-function dump constants and model tests.
// ============================================================================

// ---- sub_408150: scan 0x681DD4[0..0x681DD8), match *(v5+0x298)->+8 == a1+0x5B4,
//      state byte 5 and v5+0x288 == 3 -> sub_407AA0(i,5,0,field,100,0) ----
pub const R621GQ_408150_COUNT_VA: u32 = 0x0068_1DD8;
pub const R621GQ_408150_TABLE_VA: u32 = 0x0068_1DD4;
pub const R621GQ_408150_COUNT_DUMP: [u32; 7] = [0; 7];
pub const R621GQ_408150_ENTRY0_DUMP: [u32; 7] = [0; 7];
pub const R621GQ_408150_PTR_OFF: u32 = 0x298;
pub const R621GQ_408150_FIELD_OFF: u32 = 8;
pub const R621GQ_408150_A1_FIELD_OFF: u32 = 0x5B4;
pub const R621GQ_408150_STATUS_OFF: u32 = 0x288;
pub const R621GQ_408150_STATE: u8 = 5;
pub const R621GQ_408150_STATUS: i32 = 3;
pub const R621GQ_408150_SCORE: i32 = 100;
pub const R621GQ_408150_CALL: u32 = 0x0040_7AA0;

// ---- sub_42E940: flags[a1]=1, counters[a1]=0; callee sub_54AE20(slot,5,-1) ----
pub const R621GQ_42E940_FLAGS_VA: u32 = 0x005C_F360;
pub const R621GQ_42E940_COUNTERS_VA: u32 = 0x005C_F378;
pub const R621GQ_42E940_FLAGS_DUMP: [u32; 7] = [0; 7];
pub const R621GQ_42E940_COUNTERS_DUMP: [u32; 7] = [0; 7];
pub const R621GQ_42E940_SLOT_4_VA: u32 = 0x005C_F274;
pub const R621GQ_42E940_SLOT_5_VA: u32 = 0x005C_F27C;
pub const R621GQ_42E940_SLOTS_VA: u32 = 0x005C_F2CC;
pub const R621GQ_42E940_SLOT_4_DUMP: [u32; 7] = [
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0,
    0xFFFF_FFFF,
];
pub const R621GQ_42E940_SLOT_5_DUMP: [u32; 7] = [
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0,
    0xFFFF_FFFF,
];
pub const R621GQ_42E940_SLOTS_DUMP: [u32; 7] = [
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0,
    0xFFFF_FFFF,
];
pub const R621GQ_42E940_CALL: u32 = 0x0054_AE20;
pub const R621GQ_42E940_EDX: u32 = 5;
pub const R621GQ_42E940_EBX: i32 = -1;

// ---- sub_46E3D0: slots 0x689448, flag byte 0x68952C + 136*idx, dispatch +0x58 ----
pub const R621GQ_46E3D0_SLOTS_VA: u32 = 0x0068_9448;
pub const R621GQ_46E3D0_FLAGS_VA: u32 = 0x0068_952C;
pub const R621GQ_46E3D0_SLOT_COUNT: usize = 16;
pub const R621GQ_46E3D0_OBJECT0_DUMP: [u32; 7] = [
    0x0DB9_7664,
    0x181A_2F1C,
    0x1819_29AC,
    0x1819_DC8C,
    0x1818_5D44,
    0x06FE_DBE4,
    0x17FB_5514,
];
pub const R621GQ_46E3D0_OTHER_SLOTS_DUMP: [u32; 7] = [0; 7];
pub const R621GQ_46E3D0_FLAG0_DUMP: [u8; 7] = [1; 7];
pub const R621GQ_46E3D0_FLAG_STRIDE: u32 = 136;
pub const R621GQ_46E3D0_FLAG_BIT: u8 = 8;
pub const R621GQ_46E3D0_MULTIPLIER: i32 = 17;
pub const R621GQ_46E3D0_DISPATCH_OFFSET: u32 = 0x58;
pub const R621GQ_46E3D0_DISPATCH_ARG: u32 = 0x10;
pub const R621GQ_46E3D0_SPECIAL_A: i32 = 16;
pub const R621GQ_46E3D0_SPECIAL_B: i32 = 19;

// ---- sub_472250: rebuild linked list 0x68A224, nodes flagged by dword +0x378 & 0x10 ----
pub const R621GQ_472250_HEAD_VA: u32 = 0x0068_A224;
pub const R621GQ_472250_NEXT_OFF: u32 = 0;
pub const R621GQ_472250_FLAGS_OFF: u32 = 0x378;
pub const R621GQ_472250_FLAG_MASK: u32 = 0x10;
pub const R621GQ_472250_NODE_COUNT_DUMP: [u16; 7] = [23; 7];
pub const R621GQ_472250_FLAGGED_COUNT: usize = 6;
pub const R621GQ_472250_FLAGGED_POSITIONS: [u8; 6] = [16, 17, 18, 19, 20, 21];
pub const R621GQ_472250_HEAD_DUMP: [u32; 7] = [
    0x052E_F880,
    0x0295_F880,
    0x02A0_F880,
    0x0297_F880,
    0x0295_F880,
    0x0295_F880,
    0x028D_F880,
];
pub const R621GQ_472250_TAIL_DUMP: [u32; 7] = [
    0x052F_48B0,
    0x0296_48B0,
    0x02A1_48B0,
    0x0298_48B0,
    0x0296_48B0,
    0x0296_48B0,
    0x028E_48B0,
];

// ---- sub_488760: allocate 28-byte node (tag 0x596643), zero it, append at +0xDC ----
pub const R621GQ_488760_TAG_VA: u32 = 0x0059_6643;
pub const R621GQ_488760_TAG_BYTES: [u8; 16] = [
    0, 0, 0, 0, 0, 0x2D, 0, 0x2D, 0, 0, 0, 0x25, 0x64, 0, 0x25, 0x64,
];
pub const R621GQ_488760_SIZE: u32 = 0x1C;
pub const R621GQ_488760_ALIGN: u32 = 0x10;
pub const R621GQ_488760_ALLOCATOR: u32 = 0x0054_5990;
pub const R621GQ_488760_ZEROER: u32 = 0x0054_6C10;
pub const R621GQ_488760_LIST_OFF: u32 = 0xDC;
pub const R621GQ_488760_RET_OK: i32 = 1;

// ---- sub_46E0D0: table pairs at 0x689574 / 0x689578, stride 136, 17 pairs/row ----
pub const R621GQ_46E0D0_LO_VA: u32 = 0x0068_9574;
pub const R621GQ_46E0D0_HI_VA: u32 = 0x0068_9578;
pub const R621GQ_46E0D0_ROW_STRIDE: u32 = 136;
pub const R621GQ_46E0D0_COL_STRIDE: u32 = 8;
pub const R621GQ_46E0D0_ROWS: usize = 15;
pub const R621GQ_46E0D0_COLS: usize = 17;
pub const R621GQ_46E0D0_HI_COL: usize = 16;
pub const R621GQ_46E0D0_HI_DUMP: i32 = 75;
pub const R621GQ_46E0D0_FULL: i32 = 100;

// ---- sub_508B90: _THRASH_about@0 caps gate, 256/256 vs 128/256, copy 0x853B5C -> 0x828F58 ----
pub const R621GQ_508B90_ABOUT_PTR_VA: u32 = 0x009E_801C;
pub const R621GQ_508B90_ABOUT_PTR_DUMP: [u32; 7] = [
    0x7129_1130,
    0x734E_1890,
    0x734E_1890,
    0x734E_1890,
    0x734E_1890,
    0x7320_0EA0,
    0x7320_0EA0,
];
pub const R621GQ_508B90_ABOUT_NAME_VA: u32 = 0x005A_A4C0;
pub const R621GQ_508B90_ABOUT_NAME: &[u8] = b"_THRASH_about@0";
pub const R621GQ_508B90_A_DUMP: [u32; 7] = [256, 256, 256, 256, 256, 128, 256];
pub const R621GQ_508B90_B_DUMP: [u32; 7] = [256; 7];
pub const R621GQ_508B90_DST_DUMP: [u32; 7] = [558, 465, 467, 668, 673, 0, 470];
pub const R621GQ_508B90_SRC_DUMP: [u32; 7] = [559, 466, 468, 669, 674, 0, 470];
pub const R621GQ_508B90_2MIB: u32 = 0x0020_0000;
pub const R621GQ_508B90_4MIB: u32 = 0x0040_0000;
pub const R621GQ_508B90_MEM_OFF: u32 = 0x70;
pub const R621GQ_508B90_FLAGS_OFF: u32 = 0x74;
pub const R621GQ_508B90_SIGN_OFF: u32 = 0x75;
pub const R621GQ_508B90_LOW_NIBBLE: u32 = 0xF;
pub const R621GQ_508B90_NIBBLE_1: u32 = 1;
pub const R621GQ_508B90_SIGN_BIT: u8 = 0x80;
pub const R621GQ_508B90_OUT_256: u32 = 0x100;
pub const R621GQ_508B90_OUT_128: u32 = 0x80;
pub const R621GQ_508B90_RESET: u32 = 0x004F_0080;

// ---- sub_5104D0: zero 64-byte buffer; code 0 / -36 special; a2+0x44; global 0x85356C ----
pub const R621GQ_5104D0_BUF_BYTES: u32 = 0x40;
pub const R621GQ_5104D0_CODE_ZERO: i32 = 0;
pub const R621GQ_5104D0_CODE_SPECIAL: i32 = -36;
pub const R621GQ_5104D0_SPECIAL_BITS: u32 = 0xFFFF_FFDC;
pub const R621GQ_5104D0_A2_OFF: u32 = 0x44;
pub const R621GQ_5104D0_GLOBAL_VA: u32 = 0x0085_356C;
pub const R621GQ_5104D0_GLOBAL_DUMP: [u32; 7] = [0; 7];
pub const R621GQ_5104D0_MSG_ID: u32 = 0x1B;

// ---- sub_539090: rotation basis from turn angle, scale 6.283184714, count loop ----
pub const R621GQ_539090_SCALE_BITS: u64 = 0x4019_21FB_2C75_6DAF;
pub const R621GQ_539090_ZERO_BITS: u32 = 0;
pub const R621GQ_539090_ONE_BITS: u32 = 0x3F80_0000;
pub const R621GQ_539090_ZERO_VA: u32 = 0x005C_3A30;
pub const R621GQ_539090_SIN_SCALE_VA: u32 = 0x005A_9E68;
pub const R621GQ_539090_COS_SCALE_VA: u32 = 0x005A_9E70;
pub const R621GQ_539090_COS: u32 = 0x0054_71E0;
pub const R621GQ_539090_SIN: u32 = 0x0054_71C0;
pub const R621GQ_539090_EMIT: u32 = 0x0052_77D0;

// ---- sub_567870: 32-byte file table entries at [0x5C6244], count 0x5C6240=64 ----
pub const R621GQ_567870_COUNT_VA: u32 = 0x005C_6240;
pub const R621GQ_567870_TABLE_VA: u32 = 0x005C_6244;
pub const R621GQ_567870_COUNT_DUMP: [u32; 7] = [64; 7];
pub const R621GQ_567870_TABLE_DUMP: [u32; 7] = [
    0x1BC2_0000,
    0x1BB5_0000,
    0x1BB5_0000,
    0x1BB6_0000,
    0x1BB4_0000,
    0x1BCA_0000,
    0x18F9_0000,
];
pub const R621GQ_567870_USED_ENTRIES_DUMP: [u32; 7] = [1; 7];
pub const R621GQ_567870_HANDLE0_DUMP: [u32; 7] = [0xE68, 0xDC8, 0xDC8, 0xDC8, 0xDC8, 0xDC4, 0xE10];
pub const R621GQ_567870_CACHE0_DUMP: [u32; 7] = [
    0x68000, 0x64000, 0x64000, 0x7E000, 0x7E000, 0x96000, 0x6C000,
];
pub const R621GQ_567870_POS0_DUMP: [u32; 7] = [0; 7];
pub const R621GQ_567870_STRIDE: u32 = 32;
pub const R621GQ_567870_USED_OFF: u32 = 0;
pub const R621GQ_567870_HANDLE_OFF: u32 = 4;
pub const R621GQ_567870_POS_OFF: u32 = 20;
pub const R621GQ_567870_CACHE_OFF: u32 = 24;

// ---- sub_431C60: 12-byte wrapper, tag 0x42494746, child via sub_431AB0 ----
pub const R621GQ_431C60_TAG: u32 = 0x4249_4746;
pub const R621GQ_431C60_TAG_BYTES: [u8; 4] = *b"FGIB";
pub const R621GQ_431C60_SIZE: u32 = 12;
pub const R621GQ_431C60_ALIGN: u32 = 0x10;
pub const R621GQ_431C60_ALLOCATOR: u32 = 0x0054_5990;
pub const R621GQ_431C60_FREE: u32 = 0x0054_5B30;
pub const R621GQ_431C60_CHILD: u32 = 0x0043_1AB0;
pub const R621GQ_431C60_TAG_STR_VA: u32 = 0x0059_284F;
pub const R621GQ_431C60_TAG_STR_BYTES: [u8; 16] =
    [0, 0, 0x2E, 0x66, 0x72, 0x64, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];

// ---- sub_49A5F0: close/delete SaveData\records.dat, handle 0x72B3E4 -> 0 ----
pub const R621GQ_49A5F0_GLOBAL_VA: u32 = 0x0072_B3E4;
pub const R621GQ_49A5F0_GLOBAL_DUMP: [u32; 7] = [
    0x052F_C0C0,
    0x0296_C0C0,
    0x02A1_C0C0,
    0x0298_C0C0,
    0x0296_C0C0,
    0x0296_C0C0,
    0x028E_C0C0,
];
pub const R621GQ_49A5F0_FORMAT_VA: u32 = 0x0059_77D1;
pub const R621GQ_49A5F0_PREFIX_VA: u32 = 0x0059_BAA6;
pub const R621GQ_49A5F0_PREFIX: &[u8] = b"SaveData\\";
pub const R621GQ_49A5F0_FORMAT: &[u8] = b"%srecords.dat";
pub const R621GQ_49A5F0_BUF_BYTES: u32 = 0x100;
pub const R621GQ_49A5F0_CHMOD_MODE: u32 = 0x180;
pub const R621GQ_49A5F0_EBX: u32 = 0x0007_268C;
pub const R621GQ_49A5F0_EXISTS: u32 = 0x0054_7DE0;
pub const R621GQ_49A5F0_CHMOD: u32 = 0x0055_15C0;
pub const R621GQ_49A5F0_OPEN: u32 = 0x0055_1720;
pub const R621GQ_49A5F0_FREE: u32 = 0x0054_5B30;

// ---- sub_5301B0: classify top bytes of a2*a3 dwords; 0=all FF, 1=some 00, 2=other ----
pub const R621GQ_5301B0_ALPHA_MASK: u32 = 0xFF00_0000;
pub const R621GQ_5301B0_ALPHA_OPAQUE: u32 = 0xFF00_0000;
pub const R621GQ_5301B0_ALPHA_ZERO: u32 = 0;
pub const R621GQ_5301B0_RET_MIXED: i32 = 2;
pub const R621GQ_5301B0_RET_PARTIAL: i32 = 1;

// ---- sub_40CAC0: nearest flagged object by circular distance < 49 modulo 0x65A9D0 ----
pub const R621GQ_40CAC0_COUNT_VA: u32 = 0x0066_1A60;
pub const R621GQ_40CAC0_TABLE_VA: u32 = 0x0066_1A88;
pub const R621GQ_40CAC0_MODULUS_VA: u32 = 0x0065_A9D0;
pub const R621GQ_40CAC0_COUNT_DUMP: [u32; 7] = [8, 8, 8, 8, 8, 0, 8];
pub const R621GQ_40CAC0_MODULUS_DUMP: [u32; 7] = [1087, 1087, 1087, 1087, 1087, 0, 1087];
pub const R621GQ_40CAC0_TABLE_PTRS_DUMP: [u32; 8] = [
    0x0066_1D98,
    0x0066_286C,
    0x0066_3340,
    0x0066_3E14,
    0x0066_48E8,
    0x0066_53BC,
    0x0066_5E90,
    0x0066_6964,
];
pub const R621GQ_40CAC0_FLAGS_OFF: u32 = 0x1F8;
pub const R621GQ_40CAC0_FLAGS_DUMP: [u8; 8] = [0x05, 0x0B, 0x0B, 0x0B, 0x0B, 0x0B, 0x0B, 0x0B];
pub const R621GQ_40CAC0_POS_OFF: u32 = 0xF8;
pub const R621GQ_40CAC0_POS_DUMP: [u32; 8] =
    [0x429, 0x42C, 0x42F, 0x432, 0x435, 0x438, 0x43B, 0x43E];
pub const R621GQ_40CAC0_POS_INPUTLIVE_DUMP: [u32; 8] =
    [0x429, 0x432, 0x434, 0x437, 0x43A, 0x43C, 0, 3];
pub const R621GQ_40CAC0_FLAG_BIT_A: u8 = 1;
pub const R621GQ_40CAC0_FLAG_BIT_B: u8 = 0x20;
pub const R621GQ_40CAC0_THRESHOLD: i32 = 49;
pub const R621GQ_40CAC0_DISTANCE: u32 = 0x0041_C9C0;

#[cfg(test)]
mod tests {
    use super::*;

    fn r621gq_fnv64(data: &[u8]) -> u64 {
        let mut h: u64 = 0xCBF2_9CE4_8422_2325;
        for &b in data {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    fn r621gq_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
        let end = off.checked_add(5)?;
        if code.get(off..end)?.first() != Some(&0xE8) {
            return None;
        }
        let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
        Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
    }

    #[test]
    fn r621gq_dump_code_table_matches_7_of_7_shapes() {
        assert_eq!(R621GQ_NAMES.len(), 14);
        assert_eq!(R621GQ_EAS.len(), 14);
        assert_eq!(R621GQ_SIZES.len(), 14);
        assert_eq!(R621GQ_CODE_SHA256.len(), 14);
        assert_eq!(R621GQ_CODE_FNV64.len(), 14);
        assert_eq!(R621GQ_CODE.len(), 14);
        assert_eq!(R621GQ_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R621GQ_CODE[i].len(),
                R621GQ_SIZES[i] as usize,
                "{}",
                R621GQ_NAMES[i]
            );
            assert_eq!(
                r621gq_fnv64(R621GQ_CODE[i]),
                R621GQ_CODE_FNV64[i],
                "{}",
                R621GQ_NAMES[i]
            );
            assert_eq!(R621GQ_CODE_SHA256[i].len(), 64);
            for &(off, target) in R621GQ_DIRECT_CALLS[i] {
                assert_eq!(
                    r621gq_call_target(R621GQ_CODE[i], R621GQ_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R621GQ_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 29);
        assert_eq!(R621GQ_SIZES.iter().map(|&s| s as u32).sum::<u32>(), 1806);
        assert_eq!(R621GQ_SIZES.iter().filter(|&&s| s == 128).count(), 5);
        assert_eq!(R621GQ_SIZES.iter().filter(|&&s| s == 129).count(), 5);
        assert_eq!(R621GQ_SIZES.iter().filter(|&&s| s == 130).count(), 3);
        assert_eq!(R621GQ_SIZES.iter().filter(|&&s| s == 131).count(), 1);
        assert_eq!(R621GQ_EAS[0], 0x0040_8150);
        assert_eq!(R621GQ_SIZES[0], 128);
        assert_eq!(R621GQ_EAS[13], 0x0040_CAC0);
        assert_eq!(R621GQ_SIZES[13], 131);
        assert_eq!(
            R621GQ_CODE_SHA256[0],
            "a82ad8f73599077e0a38bddb4b7753f2116cd606c2854fe6673c4ae4e5db3d2f"
        );
        assert_eq!(R621GQ_CODE_FNV64[0], 0x7983_CE97_1057_EAAF);
        assert_eq!(
            R621GQ_CODE_SHA256[13],
            "18ad4dac0e5887205967100188b5066a3d225c1fb83037134827c3f3448a2eb7"
        );
        assert_eq!(R621GQ_CODE_FNV64[13], 0x6A8B_20DF_285D_6F83);
    }

    #[test]
    fn r621gq_408150_matches_status5_objects_by_field_5b4() {
        assert_eq!(R621GQ_408150_COUNT_VA, 0x0068_1DD8);
        assert_eq!(R621GQ_408150_TABLE_VA, 0x0068_1DD4);
        assert_eq!(R621GQ_408150_COUNT_DUMP, [0u32; 7]);
        assert_eq!(R621GQ_408150_ENTRY0_DUMP, [0u32; 7]);
        assert_eq!(R621GQ_408150_PTR_OFF, 664);
        assert_eq!(R621GQ_408150_A1_FIELD_OFF, 1460);
        assert_eq!(R621GQ_408150_STATUS_OFF, 648);
        assert_eq!(R621GQ_408150_STATUS, 3);
        assert_eq!(R621GQ_408150_SCORE, 100);
        fn run(
            a1_field: u32,
            objs: &[(i32, u8, u32)],
        ) -> (i32, Vec<(usize, i32, i32, u32, i32, i32)>) {
            let mut calls = Vec::new();
            let mut i = 0i32;
            while i < objs.len() as i32 {
                let (status, state, field) = objs[i as usize];
                if field == a1_field
                    && state == R621GQ_408150_STATE
                    && status == R621GQ_408150_STATUS
                {
                    calls.push((i as usize, 5, 0, a1_field, 100, 0));
                }
                i += 1;
            }
            (i, calls)
        }
        let objs = [(3, 5, 10), (3, 5, 20), (2, 5, 10), (3, 4, 10), (3, 5, 10)];
        let (ret, calls) = run(10, &objs);
        assert_eq!(ret, 5);
        assert_eq!(calls, vec![(0, 5, 0, 10, 100, 0), (4, 5, 0, 10, 100, 0)]);
        assert_eq!(run(20, &objs).1.len(), 1);
        assert_eq!(run(99, &objs), (5, Vec::new()));
        assert_eq!(run(10, &[]), (0, Vec::new()));
        assert_eq!(
            &R621GQ_CODE[0][0x16..0x1D],
            &[0x83, 0xB8, 0x88, 0x02, 0x00, 0x00, 0x03]
        );
        assert_eq!(
            &R621GQ_CODE[0][0x28..0x2E],
            &[0x3B, 0x05, 0xD8, 0x1D, 0x68, 0x00]
        );
        assert_eq!(
            &R621GQ_CODE[0][0x33..0x3A],
            &[0x8B, 0x04, 0x85, 0xD4, 0x1D, 0x68, 0x00]
        );
        assert_eq!(
            &R621GQ_CODE[0][0x40..0x46],
            &[0x8B, 0x80, 0x98, 0x02, 0x00, 0x00]
        );
        assert_eq!(
            &R621GQ_CODE[0][0x4C..0x52],
            &[0x3B, 0x9A, 0xB4, 0x05, 0x00, 0x00]
        );
        assert_eq!(&R621GQ_CODE[0][0x54..0x57], &[0x80, 0x38, 0x05]);
        assert_eq!(&R621GQ_CODE[0][0x5E..0x60], &[0x6A, 0x00]);
        assert_eq!(&R621GQ_CODE[0][0x66..0x68], &[0x6A, 0x64]);
    }

    #[test]
    fn r621gq_42e940_sets_slot_flags_and_calls_54ae20() {
        assert_eq!(R621GQ_42E940_FLAGS_VA, 0x005C_F360);
        assert_eq!(R621GQ_42E940_COUNTERS_VA, 0x005C_F378);
        assert_eq!(R621GQ_42E940_FLAGS_DUMP, [0u32; 7]);
        assert_eq!(R621GQ_42E940_COUNTERS_DUMP, [0u32; 7]);
        assert_eq!(R621GQ_42E940_EDX, 5);
        assert_eq!(R621GQ_42E940_EBX, -1);
        assert_eq!(
            R621GQ_42E940_SLOT_4_DUMP,
            [
                u32::MAX,
                u32::MAX,
                u32::MAX,
                u32::MAX,
                u32::MAX,
                0,
                u32::MAX
            ]
        );
        assert_eq!(R621GQ_42E940_SLOT_5_DUMP, R621GQ_42E940_SLOT_4_DUMP);
        assert_eq!(R621GQ_42E940_SLOTS_DUMP, R621GQ_42E940_SLOT_4_DUMP);
        fn slot_eax(a1: u32, p4: u32, p5: u32, table: &[u32]) -> u32 {
            if a1 == 4 {
                p4
            } else if a1 == 5 {
                p5
            } else {
                table[a1 as usize]
            }
        }
        let table = [u32::MAX; 4];
        for a1 in 0..6u32 {
            let eax = slot_eax(a1, u32::MAX, u32::MAX, &table);
            assert_eq!(
                (eax, R621GQ_42E940_EDX, R621GQ_42E940_EBX),
                (u32::MAX, 5, -1)
            );
        }
        let mut flags = [0u32; 6];
        let mut counters = [0u32; 6];
        flags[5] = 1;
        counters[5] = 0;
        assert_eq!(flags[5], 1);
        assert_eq!(counters[5], 0);
        assert_eq!(flags.iter().sum::<u32>(), 1);
        assert_eq!(counters.iter().sum::<u32>(), 0);
        assert_eq!(
            &R621GQ_CODE[1][0x10..0x1B],
            &[0xC7, 0x04, 0x85, 0x60, 0xF3, 0x5C, 0x00, 0x01, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R621GQ_CODE[1][0x20..0x27],
            &[0x89, 0x0C, 0x85, 0x78, 0xF3, 0x5C, 0x00]
        );
        assert_eq!(&R621GQ_CODE[1][0x27..0x2B], &[0x83, 0x7D, 0xFC, 0x04]);
        assert_eq!(&R621GQ_CODE[1][0x37..0x3C], &[0xA1, 0x74, 0xF2, 0x5C, 0x00]);
        assert_eq!(&R621GQ_CODE[1][0x4B..0x50], &[0xA1, 0x7C, 0xF2, 0x5C, 0x00]);
        assert_eq!(
            &R621GQ_CODE[1][0x6C..0x73],
            &[0x8B, 0x04, 0xC5, 0xCC, 0xF2, 0x5C, 0x00]
        );
        assert_eq!(&R621GQ_CODE[1][0x2D..0x32], &[0xBB, 0xFF, 0xFF, 0xFF, 0xFF]);
    }

    #[test]
    fn r621gq_46e3d0_dispatches_16_19_and_table_entries() {
        assert_eq!(R621GQ_46E3D0_SLOTS_VA, 0x0068_9448);
        assert_eq!(R621GQ_46E3D0_FLAGS_VA, 0x0068_952C);
        assert_eq!(R621GQ_46E3D0_SLOT_COUNT, 16);
        assert_eq!(R621GQ_46E3D0_OTHER_SLOTS_DUMP, [0u32; 7]);
        assert_eq!(R621GQ_46E3D0_FLAG0_DUMP, [1u8; 7]);
        assert_eq!(R621GQ_46E3D0_FLAG_STRIDE, 136);
        assert_eq!(R621GQ_46E3D0_OBJECT0_DUMP[0], 0x0DB9_7664);
        fn run(x: i32, objs: &[u32; 16], flags: &[u8; 16]) -> i32 {
            if x == 16 || x == 19 {
                let mut last = 0;
                for i in 0..16 {
                    last = run(i, objs, flags);
                }
                return last;
            }
            if x >= 0 && x < 16 && objs[x as usize] != 0 {
                let y = x * 17;
                if flags[x as usize] & 8 != 0 {
                    return 1000 + x;
                }
                return y;
            }
            x
        }
        let mut objs = [0u32; 16];
        objs[0] = R621GQ_46E3D0_OBJECT0_DUMP[0];
        let mut flags = [0u8; 16];
        flags[0] = 1;
        assert_eq!(run(0, &objs, &flags), 0);
        assert_eq!(run(1, &objs, &flags), 1);
        assert_eq!(run(15, &objs, &flags), 15);
        assert_eq!(run(16, &objs, &flags), 15);
        assert_eq!(run(19, &objs, &flags), 15);
        assert_eq!(run(-1, &objs, &flags), -1);
        assert_eq!(run(20, &objs, &flags), 20);
        let mut objs2 = [0u32; 16];
        objs2[2] = 0x1234;
        objs2[3] = 0x1234;
        let mut flags2 = [0u8; 16];
        flags2[2] = 8;
        assert_eq!(run(2, &objs2, &flags2), 1002);
        assert_eq!(run(3, &objs2, &flags2), 51);
        assert_eq!(&R621GQ_CODE[2][0x0C..0x10], &[0x83, 0x7D, 0xF8, 0x10]);
        assert_eq!(&R621GQ_CODE[2][0x12..0x16], &[0x83, 0x7D, 0xF8, 0x13]);
        assert_eq!(&R621GQ_CODE[2][0x32..0x36], &[0x83, 0x7D, 0xF8, 0x10]);
        assert_eq!(&R621GQ_CODE[2][0x38..0x3C], &[0x83, 0x7D, 0xF8, 0x00]);
        assert_eq!(
            &R621GQ_CODE[2][0x41..0x49],
            &[0x83, 0x3C, 0x85, 0x48, 0x94, 0x68, 0x00, 0x00]
        );
        assert_eq!(
            &R621GQ_CODE[2][0x55..0x5D],
            &[0xF6, 0x04, 0xC5, 0x2C, 0x95, 0x68, 0x00, 0x08]
        );
        assert_eq!(&R621GQ_CODE[2][0x6A..0x6C], &[0x6A, 0x10]);
        assert_eq!(
            &R621GQ_CODE[2][0x6C..0x73],
            &[0x8B, 0x04, 0x85, 0x48, 0x94, 0x68, 0x00]
        );
        assert_eq!(&R621GQ_CODE[2][0x76..0x79], &[0xFF, 0x52, 0x58]);
    }

    #[test]
    fn r621gq_472250_rebuilds_flagged_list() {
        assert_eq!(R621GQ_472250_HEAD_VA, 0x0068_A224);
        assert_eq!(R621GQ_472250_NEXT_OFF, 0);
        assert_eq!(R621GQ_472250_FLAGS_OFF, 0x378);
        assert_eq!(R621GQ_472250_FLAG_MASK, 0x10);
        assert_eq!(R621GQ_472250_NODE_COUNT_DUMP, [23u16; 7]);
        assert_eq!(R621GQ_472250_FLAGGED_COUNT, 6);
        assert_eq!(R621GQ_472250_FLAGGED_POSITIONS, [16, 17, 18, 19, 20, 21]);
        assert_eq!(R621GQ_472250_HEAD_DUMP[0], 0x052E_F880);
        assert_eq!(R621GQ_472250_TAIL_DUMP[0], 0x052F_48B0);
        #[derive(Clone, Copy)]
        struct Node {
            id: usize,
            flag: bool,
            key: u32,
        }
        let mut list: Vec<Node> = (0..23)
            .map(|i| Node {
                id: i,
                flag: (16..=21).contains(&i),
                key: i as u32,
            })
            .collect();
        let mut out: Vec<Node> = Vec::new();
        loop {
            let pos = list.iter().position(|n| n.flag);
            let Some(pos) = pos else { break };
            let n = list.remove(pos);
            let ins = out.iter().position(|x| n.key < x.key).unwrap_or(out.len());
            out.insert(ins, n);
        }
        assert_eq!(
            out.iter().map(|n| n.id).collect::<Vec<_>>(),
            (16..=21).collect::<Vec<_>>()
        );
        assert_eq!(out.len(), R621GQ_472250_FLAGGED_COUNT);
        assert_eq!(out.first().unwrap().id, 16);
        assert_eq!(out.last().unwrap().id, 21);
        let empty: Vec<Node> = Vec::new();
        assert_eq!(empty.len(), 0);
        assert_eq!(&R621GQ_CODE[3][0x0B..0x10], &[0xA1, 0x24, 0xA2, 0x68, 0x00]);
        assert_eq!(
            &R621GQ_CODE[3][0x2C..0x33],
            &[0xF6, 0x80, 0x78, 0x03, 0x00, 0x00, 0x10]
        );
        assert_eq!(&R621GQ_CODE[3][0x59..0x5E], &[0xA1, 0x24, 0xA2, 0x68, 0x00]);
    }

    #[test]
    fn r621gq_488760_allocates_and_appends_node() {
        assert_eq!(R621GQ_488760_TAG_VA, 0x0059_6643);
        assert_eq!(R621GQ_488760_SIZE, 0x1C);
        assert_eq!(R621GQ_488760_ALIGN, 0x10);
        assert_eq!(R621GQ_488760_LIST_OFF, 0xDC);
        assert_eq!(R621GQ_488760_RET_OK, 1);
        assert_eq!(
            R621GQ_488760_TAG_BYTES,
            [0, 0, 0, 0, 0, 0x2D, 0, 0x2D, 0, 0, 0, 0x25, 0x64, 0, 0x25, 0x64]
        );
        fn append(head: &mut Option<usize>, nodes: &mut Vec<[u32; 7]>, alloc_ok: bool) -> i32 {
            if !alloc_ok {
                return 0;
            }
            let idx = nodes.len();
            nodes.push([0u32; 7]);
            match *head {
                None => *head = Some(idx),
                Some(mut cur) => {
                    while nodes[cur][0] != 0 {
                        cur = (nodes[cur][0] - 1) as usize;
                    }
                    nodes[cur][0] = (idx + 1) as u32;
                }
            }
            1
        }
        let mut nodes: Vec<[u32; 7]> = Vec::new();
        let mut head = None;
        assert_eq!(append(&mut head, &mut nodes, true), 1);
        assert_eq!(head, Some(0));
        assert_eq!(nodes[0], [0u32; 7]);
        assert_eq!(append(&mut head, &mut nodes, true), 1);
        assert_eq!(nodes.len(), 2);
        assert_eq!(nodes[0][0], 2);
        assert_eq!(nodes[1], [0u32; 7]);
        let before = nodes.len();
        assert_eq!(append(&mut head, &mut nodes, false), 0);
        assert_eq!(nodes.len(), before);
        assert_eq!(&R621GQ_CODE[4][0x0B..0x10], &[0xBB, 0x10, 0x00, 0x00, 0x00]);
        assert_eq!(&R621GQ_CODE[4][0x10..0x15], &[0xBA, 0x1C, 0x00, 0x00, 0x00]);
        assert_eq!(&R621GQ_CODE[4][0x15..0x1A], &[0xB8, 0x43, 0x66, 0x59, 0x00]);
        assert_eq!(&R621GQ_CODE[4][0x2F..0x34], &[0xBB, 0x1C, 0x00, 0x00, 0x00]);
        assert_eq!(
            &R621GQ_CODE[4][0x3E..0x44],
            &[0x8B, 0x80, 0xDC, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R621GQ_CODE[4][0x53..0x59],
            &[0x89, 0x82, 0xDC, 0x00, 0x00, 0x00]
        );
        assert_eq!(&R621GQ_CODE[4][0x5E..0x61], &[0x83, 0x38, 0x00]);
    }

    #[test]
    fn r621gq_46e0d0_writes_lo_or_complemented_hi_percent() {
        assert_eq!(R621GQ_46E0D0_LO_VA, 0x0068_9574);
        assert_eq!(R621GQ_46E0D0_HI_VA, 0x0068_9578);
        assert_eq!(R621GQ_46E0D0_ROW_STRIDE, 136);
        assert_eq!(R621GQ_46E0D0_COL_STRIDE, 8);
        assert_eq!(R621GQ_46E0D0_ROWS, 15);
        assert_eq!(R621GQ_46E0D0_COLS, 17);
        assert_eq!(R621GQ_46E0D0_HI_COL, 16);
        assert_eq!(R621GQ_46E0D0_HI_DUMP, 75);
        assert_eq!(R621GQ_46E0D0_FULL, 100);
        fn idx(a1: usize, a2: usize) -> usize {
            a1 * R621GQ_46E0D0_COLS + a2
        }
        assert_eq!(idx(0, 16), 16);
        assert_eq!(idx(14, 16), 14 * 17 + 16);
        assert_eq!(0x0068_9574u32 + 136 * 14 + 8 * 16, 0x0068_9D64);
        let mut lo = [0i32; 15 * 17];
        let mut hi = [0i32; 15 * 17];
        for a1 in 0..R621GQ_46E0D0_ROWS {
            let k = idx(a1, R621GQ_46E0D0_HI_COL);
            lo[k] = 0;
            hi[k] = R621GQ_46E0D0_HI_DUMP;
        }
        for a1 in 0..R621GQ_46E0D0_ROWS {
            for a2 in 0..R621GQ_46E0D0_COLS {
                let k = idx(a1, a2);
                if a2 == R621GQ_46E0D0_HI_COL {
                    assert_eq!(lo[k], 0);
                    assert_eq!(hi[k], 75);
                } else {
                    assert_eq!(lo[k], 0);
                    assert_eq!(hi[k], 0);
                }
            }
        }
        fn write(a3: i32, v6: i32, lo: &mut [i32], hi: &mut [i32], k: usize) -> i32 {
            if a3 != 0 {
                let v = R621GQ_46E0D0_FULL - v6;
                hi[k] = v;
                v
            } else {
                lo[k] = v6;
                v6
            }
        }
        let mut lo2 = [0i32; 15 * 17];
        let mut hi2 = [0i32; 15 * 17];
        assert_eq!(write(0, 25, &mut lo2, &mut hi2, 0), 25);
        assert_eq!(lo2[0], 25);
        assert_eq!(write(1, 25, &mut lo2, &mut hi2, 0), 75);
        assert_eq!(hi2[0], 75);
        assert_eq!(write(1, 0, &mut lo2, &mut hi2, 1), 100);
        assert_eq!(write(1, 100, &mut lo2, &mut hi2, 2), 0);
        assert_eq!(
            &R621GQ_CODE[5][0x07..0x10],
            &[0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x89, 0x5D, 0xF8]
        );
        assert_eq!(&R621GQ_CODE[5][0x28..0x2C], &[0x83, 0x7D, 0xF8, 0x00]);
        assert_eq!(&R621GQ_CODE[5][0x4E..0x53], &[0xB8, 0x64, 0x00, 0x00, 0x00]);
        assert_eq!(&R621GQ_CODE[5][0x56..0x58], &[0x29, 0xC8]);
        assert_eq!(
            &R621GQ_CODE[5][0x46..0x4C],
            &[0x89, 0x82, 0x74, 0x95, 0x68, 0x00]
        );
        assert_eq!(
            &R621GQ_CODE[5][0x73..0x79],
            &[0x89, 0x82, 0x78, 0x95, 0x68, 0x00]
        );
    }

    #[test]
    fn r621gq_508b90_selects_256_or_128_by_thrash_about_caps() {
        assert_eq!(R621GQ_508B90_ABOUT_PTR_VA, 0x009E_801C);
        assert_eq!(R621GQ_508B90_ABOUT_NAME_VA, 0x005A_A4C0);
        assert_eq!(R621GQ_508B90_ABOUT_NAME, b"_THRASH_about@0");
        assert_eq!(R621GQ_508B90_ABOUT_PTR_DUMP[0], 0x7129_1130);
        assert_eq!(R621GQ_508B90_ABOUT_PTR_DUMP[5], 0x7320_0EA0);
        assert_eq!(R621GQ_508B90_A_DUMP, [256, 256, 256, 256, 256, 128, 256]);
        assert_eq!(R621GQ_508B90_B_DUMP, [256; 7]);
        assert_eq!(R621GQ_508B90_DST_DUMP[0], 558);
        assert_eq!(R621GQ_508B90_SRC_DUMP[0], 559);
        assert_eq!(R621GQ_508B90_DST_DUMP[4], 673);
        assert_eq!(R621GQ_508B90_SRC_DUMP[4], 674);
        assert_eq!(R621GQ_508B90_2MIB, 2_097_152);
        assert_eq!(R621GQ_508B90_4MIB, 4_194_304);
        fn pick(mem: u32, flags: u32, sign_byte: u8) -> (u32, u32) {
            let cond =
                (sign_byte as i8) < 0 || ((flags & 0xF) == 1 && mem > 0x200000) || mem > 0x400000;
            if cond {
                (0x100, 0x100)
            } else {
                (0x80, 0x100)
            }
        }
        assert_eq!(pick(0x200001, 1, 0), (256, 256));
        assert_eq!(pick(0x200000, 1, 0), (128, 256));
        assert_eq!(pick(0x400001, 0, 0), (256, 256));
        assert_eq!(pick(0x400000, 0, 0), (128, 256));
        assert_eq!(pick(0, 0, 0x80), (256, 256));
        assert_eq!(pick(0, 0, 0x7F), (128, 256));
        assert_eq!(pick(0x300000, 2, 0), (128, 256));
        assert_eq!(pick(0x500000, 0xF, 0), (256, 256));
        assert_eq!(
            &R621GQ_CODE[6][0x0A..0x10],
            &[0xFF, 0x15, 0x1C, 0x80, 0x9E, 0x00]
        );
        assert_eq!(&R621GQ_CODE[6][0x16..0x1A], &[0xF6, 0x40, 0x75, 0x80]);
        assert_eq!(
            &R621GQ_CODE[6][0x1F..0x28],
            &[0x8B, 0x40, 0x74, 0x83, 0xE0, 0x0F, 0x83, 0xF8, 0x01]
        );
        assert_eq!(
            &R621GQ_CODE[6][0x2D..0x34],
            &[0x81, 0x78, 0x70, 0x00, 0x00, 0x20, 0x00]
        );
        assert_eq!(
            &R621GQ_CODE[6][0x39..0x40],
            &[0x81, 0x78, 0x70, 0x00, 0x00, 0x40, 0x00]
        );
        assert_eq!(&R621GQ_CODE[6][0x42..0x47], &[0xBB, 0x00, 0x01, 0x00, 0x00]);
        assert_eq!(&R621GQ_CODE[6][0x55..0x5A], &[0xB8, 0x80, 0x00, 0x00, 0x00]);
        assert_eq!(&R621GQ_CODE[6][0x5A..0x5F], &[0xBF, 0x00, 0x01, 0x00, 0x00]);
        assert_eq!(&R621GQ_CODE[6][0x5F..0x64], &[0xA3, 0x00, 0xED, 0x5B, 0x00]);
        assert_eq!(
            &R621GQ_CODE[6][0x64..0x6A],
            &[0x89, 0x3D, 0xFC, 0xEC, 0x5B, 0x00]
        );
        assert_eq!(&R621GQ_CODE[6][0x6F..0x74], &[0xA1, 0x5C, 0x3B, 0x85, 0x00]);
        assert_eq!(&R621GQ_CODE[6][0x74..0x79], &[0xA3, 0x58, 0x8F, 0x82, 0x00]);
    }

    #[test]
    fn r621gq_5104d0_zeroes_message_and_handles_codes_0_and_minus36() {
        assert_eq!(R621GQ_5104D0_BUF_BYTES, 64);
        assert_eq!(R621GQ_5104D0_CODE_SPECIAL, -36);
        assert_eq!(R621GQ_5104D0_SPECIAL_BITS, 0xFFFF_FFDC);
        assert_eq!(R621GQ_5104D0_A2_OFF, 68);
        assert_eq!(R621GQ_5104D0_GLOBAL_VA, 0x0085_356C);
        assert_eq!(R621GQ_5104D0_GLOBAL_DUMP, [0u32; 7]);
        assert_eq!(R621GQ_5104D0_MSG_ID, 0x1B);
        let mut buf = [0xAAu8; 64];
        buf = [0u8; 64];
        let entries = [(0u16, 0x1122_3344u32), (2, 0x5566_7788u32)];
        for &(slot, value) in &entries {
            let off = 4 + 4 * slot as usize;
            buf[off..off + 4].copy_from_slice(&value.to_le_bytes());
        }
        assert_eq!(&buf[0..4], &[0u8; 4]);
        assert_eq!(buf[4..8], 0x1122_3344u32.to_le_bytes());
        assert_eq!(buf[12..16], 0x5566_7788u32.to_le_bytes());
        assert_eq!(buf.iter().filter(|&&b| b != 0).count(), 8);
        fn dispatch(code: i32, hwnd: u32, global: &mut u32) -> Vec<(&'static str, u32)> {
            let mut log = Vec::new();
            if code == 0 {
                log.push(("510570", 0));
                log.push(("514AC0", 0));
            } else if code == -36 {
                log.push(("514AC0", 0));
                *global = hwnd;
                log.push(("517360", 0x1B));
            } else {
                log.push(("514AC0", code as u32));
            }
            log
        }
        let mut g = 0u32;
        assert_eq!(
            dispatch(0, 0x1234_5678, &mut g),
            vec![("510570", 0), ("514AC0", 0)]
        );
        assert_eq!(g, 0);
        assert_eq!(
            dispatch(-36, 0x1234_5678, &mut g),
            vec![("514AC0", 0), ("517360", 0x1B)]
        );
        assert_eq!(g, 0x1234_5678);
        assert_eq!(dispatch(7, 0x1234_5678, &mut g), vec![("514AC0", 7)]);
        assert_eq!(&R621GQ_CODE[7][0x07..0x0C], &[0xBB, 0x40, 0x00, 0x00, 0x00]);
        assert_eq!(
            &R621GQ_CODE[7][0x0C..0x16],
            &[0x8D, 0x45, 0xC0, 0x31, 0xD2, 0xE8, 0x2A, 0x67, 0x03, 0x00]
        );
        assert_eq!(&R621GQ_CODE[7][0x16..0x1A], &[0x83, 0x7D, 0x0C, 0x00]);
        assert_eq!(&R621GQ_CODE[7][0x34..0x38], &[0x83, 0x7D, 0x0C, 0xDC]);
        assert_eq!(&R621GQ_CODE[7][0x40..0x43], &[0x8B, 0x52, 0x44]);
        assert_eq!(&R621GQ_CODE[7][0x57..0x5C], &[0xA3, 0x6C, 0x35, 0x85, 0x00]);
        assert_eq!(&R621GQ_CODE[7][0x5C..0x61], &[0xB8, 0x1B, 0x00, 0x00, 0x00]);
        assert_eq!(
            &R621GQ_CODE[7][0x6B..0x77],
            &[0x8B, 0x55, 0x10, 0x8B, 0x52, 0x44, 0x8B, 0x45, 0x0C, 0x8D, 0x5D, 0xC0]
        );
    }

    #[test]
    fn r621gq_539090_rotation_basis_from_turn_angle() {
        assert_eq!(R621GQ_539090_SCALE_BITS, 0x4019_21FB_2C75_6DAF);
        let scale = f64::from_bits(R621GQ_539090_SCALE_BITS);
        assert!((scale - 6.283_184_714).abs() < 1e-9);
        assert!((std::f64::consts::TAU - scale).abs() < 1e-6);
        assert_eq!(R621GQ_539090_ZERO_BITS, 0);
        assert_eq!(R621GQ_539090_ONE_BITS, 0x3F80_0000);
        assert_eq!(R621GQ_539090_ZERO_VA, 0x005C_3A30);
        assert_eq!(R621GQ_539090_SIN_SCALE_VA, 0x005A_9E68);
        assert_eq!(R621GQ_539090_COS_SCALE_VA, 0x005A_9E70);
        fn basis(angle_turns: f32) -> ([f32; 3], [f32; 3]) {
            let a = angle_turns as f64 * f64::from_bits(R621GQ_539090_SCALE_BITS);
            let s = a.sin() as f32;
            let c = a.cos() as f32;
            ([c, 0.0, s], [s, 0.0, c])
        }
        let (v4, v5) = basis(0.0);
        assert_eq!(v4, [1.0, 0.0, 0.0]);
        assert_eq!(v5, [0.0, 0.0, 1.0]);
        let (v4, v5) = basis(0.25);
        assert!((v4[0]).abs() < 1e-6);
        assert!((v4[1]).abs() < 1e-6);
        assert!((v4[2] - 1.0).abs() < 1e-6);
        assert!((v5[0] - 1.0).abs() < 1e-6);
        assert!((v5[2]).abs() < 1e-6);
        let (v4, v5) = basis(0.5);
        assert!((v4[0] + 1.0).abs() < 1e-6);
        assert!((v4[2]).abs() < 1e-6);
        assert!((v5[0]).abs() < 1e-6);
        assert!((v5[2] + 1.0).abs() < 1e-6);
        fn loop_count(count: i32, mut ret: impl FnMut(usize) -> bool) -> (usize, i32) {
            let mut v = count;
            let mut calls = 0usize;
            loop {
                v -= 1;
                if v == -1 {
                    break;
                }
                calls += 1;
                if !ret(calls) {
                    break;
                }
            }
            (calls, v)
        }
        assert_eq!(loop_count(0, |_| true), (0, -1));
        assert_eq!(loop_count(3, |_| true), (3, -1));
        assert_eq!(loop_count(3, |c| c < 2), (2, 1));
        assert_eq!(
            &R621GQ_CODE[8][0x0F..0x17],
            &[0x8B, 0x40, 0x04, 0x8B, 0x40, 0x04, 0x89, 0x45]
        );
        assert_eq!(&R621GQ_CODE[8][0x18..0x1C], &[0xD9, 0x45, 0x08, 0x83]);
        assert_eq!(
            &R621GQ_CODE[8][0x4E..0x54],
            &[0xFF, 0x4D, 0xF8, 0x83, 0x7D, 0xF8]
        );
        assert_eq!(&R621GQ_CODE[8][0x57..0x5C], &[0x68, 0x30, 0x3A, 0x5C, 0x00]);
        assert_eq!(&R621GQ_CODE[8][0x6D..0x72], &[0x68, 0x00, 0x00, 0x80, 0x3F]);
        assert_eq!(&R621GQ_CODE[8][0x7E..0x81], &[0xC2, 0x04, 0x00]);
    }

    #[test]
    fn r621gq_567870_file_handle_cache_and_pointer_table() {
        assert_eq!(R621GQ_567870_COUNT_VA, 0x005C_6240);
        assert_eq!(R621GQ_567870_TABLE_VA, 0x005C_6244);
        assert_eq!(R621GQ_567870_COUNT_DUMP, [64u32; 7]);
        assert_eq!(R621GQ_567870_TABLE_DUMP[0], 0x1BC2_0000);
        assert_eq!(R621GQ_567870_TABLE_DUMP[5], 0x1BCA_0000);
        assert_eq!(R621GQ_567870_USED_ENTRIES_DUMP, [1u32; 7]);
        assert_eq!(R621GQ_567870_HANDLE0_DUMP[0], 0xE68);
        assert_eq!(R621GQ_567870_CACHE0_DUMP[0], 0x68000);
        assert_eq!(R621GQ_567870_CACHE0_DUMP[5], 0x96000);
        assert_eq!(R621GQ_567870_POS0_DUMP, [0u32; 7]);
        assert_eq!(R621GQ_567870_STRIDE, 32);
        assert_eq!(R621GQ_567870_USED_OFF, 0);
        assert_eq!(R621GQ_567870_HANDLE_OFF, 4);
        assert_eq!(R621GQ_567870_POS_OFF, 20);
        assert_eq!(R621GQ_567870_CACHE_OFF, 24);
        #[derive(Clone, Copy)]
        struct Entry {
            used: bool,
            handle: u32,
            pos: u32,
            cache: u32,
        }
        fn lookup(
            a1: i32,
            table: Option<&mut [Entry; 64]>,
            mut set_file_pointer: impl FnMut(u32) -> u32,
        ) -> u32 {
            let Some(table) = table else { return 0 };
            if a1 >= 0 {
                return 0;
            }
            let idx = (!a1) as u32;
            if idx >= table.len() as u32 {
                return 0;
            }
            let e = &mut table[idx as usize];
            if !e.used {
                return 0;
            }
            if e.pos == 0 {
                let v = set_file_pointer(e.handle);
                e.pos = v;
                if v == u32::MAX {
                    e.pos = 0;
                }
            }
            e.pos
        }
        let mut table = [Entry {
            used: false,
            handle: 0,
            pos: 0,
            cache: 0,
        }; 64];
        table[0] = Entry {
            used: true,
            handle: 0xE68,
            pos: 0,
            cache: 0x68000,
        };
        let mut calls = 0usize;
        let v = lookup(-1, Some(&mut table), |h| {
            calls += 1;
            assert_eq!(h, 0xE68);
            0x1234
        });
        assert_eq!(v, 0x1234);
        assert_eq!(calls, 1);
        assert_eq!(table[0].pos, 0x1234);
        let v = lookup(-1, Some(&mut table), |_| panic!("should use cached pos"));
        assert_eq!(v, 0x1234);
        assert_eq!(lookup(0, Some(&mut table), |_| panic!("a1>=0")), 0);
        assert_eq!(lookup(-2, Some(&mut table), |_| panic!("unused")), 0);
        assert_eq!(lookup(-65, Some(&mut table), |_| panic!("range")), 0);
        assert_eq!(lookup(-1, None, |_| panic!("null")), 0);
        let mut table2 = table;
        table2[0].pos = 0;
        assert_eq!(lookup(-1, Some(&mut table2), |_| u32::MAX), 0);
        assert_eq!(table2[0].pos, 0);
        assert_eq!(!(-1i32), 0);
        assert_eq!(!(-64i32), 63);
        assert_eq!(
            &R621GQ_CODE[9][0x06..0x0C],
            &[0x8B, 0x15, 0x44, 0x62, 0x5C, 0x00]
        );
        assert_eq!(&R621GQ_CODE[9][0x0C..0x0E], &[0xF7, 0xD3]);
        assert_eq!(
            &R621GQ_CODE[9][0x16..0x1C],
            &[0x3B, 0x1D, 0x40, 0x62, 0x5C, 0x00]
        );
        assert_eq!(&R621GQ_CODE[9][0x22..0x25], &[0xC1, 0xE6, 0x05]);
        assert_eq!(&R621GQ_CODE[9][0x25..0x29], &[0x80, 0x3C, 0x06, 0x00]);
        assert_eq!(
            &R621GQ_CODE[9][0x36..0x3D],
            &[0x2E, 0xFF, 0x15, 0x40, 0xF6, 0x58, 0x00]
        );
        assert_eq!(
            &R621GQ_CODE[9][0x53..0x5A],
            &[0x2E, 0xFF, 0x15, 0x3C, 0xF6, 0x58, 0x00]
        );
        assert_eq!(&R621GQ_CODE[9][0x63..0x66], &[0x89, 0x50, 0x18]);
        assert_eq!(&R621GQ_CODE[9][0x66..0x69], &[0x83, 0xFA, 0xFF]);
        assert_eq!(&R621GQ_CODE[9][0x76..0x7A], &[0x8B, 0x44, 0x03, 0x18]);
    }

    #[test]
    fn r621gq_431c60_allocates_fgib_wrapper() {
        assert_eq!(R621GQ_431C60_TAG, 0x4249_4746);
        assert_eq!(R621GQ_431C60_TAG, 1_112_098_630);
        assert_eq!(R621GQ_431C60_TAG_BYTES, *b"FGIB");
        assert_eq!(R621GQ_431C60_TAG.to_le_bytes(), R621GQ_431C60_TAG_BYTES);
        assert_eq!(R621GQ_431C60_SIZE, 12);
        assert_eq!(R621GQ_431C60_ALIGN, 0x10);
        assert_eq!(R621GQ_431C60_TAG_STR_VA, 0x0059_284F);
        assert_eq!(
            R621GQ_431C60_TAG_STR_BYTES,
            [0, 0, 0x2E, 0x66, 0x72, 0x64, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
        );
        fn make(alloc_ok: bool, child: Option<u32>) -> Result<[u32; 3], &'static str> {
            if !alloc_ok {
                return Err("alloc-null");
            }
            let mut obj = [R621GQ_431C60_TAG, 0, 0];
            match child {
                Some(p) => {
                    obj[1] = p;
                    obj[2] = p;
                    Ok(obj)
                }
                None => Err("child-freed"),
            }
        }
        assert_eq!(make(false, Some(7)), Err("alloc-null"));
        assert_eq!(make(true, None), Err("child-freed"));
        let obj = make(true, Some(0x1234)).unwrap();
        assert_eq!(obj, [0x4249_4746, 0x1234, 0x1234]);
        assert_eq!(obj[0].to_le_bytes(), *b"FGIB");
        assert_eq!(
            &R621GQ_CODE[10][0x08..0x0D],
            &[0xBB, 0x10, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R621GQ_CODE[10][0x0D..0x12],
            &[0xBA, 0x0C, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R621GQ_CODE[10][0x12..0x17],
            &[0xB8, 0x4F, 0x28, 0x59, 0x00]
        );
        assert_eq!(
            &R621GQ_CODE[10][0x2C..0x32],
            &[0xC7, 0x00, 0x46, 0x47, 0x49, 0x42]
        );
        assert_eq!(
            &R621GQ_CODE[10][0x35..0x3C],
            &[0xC7, 0x40, 0x04, 0x00, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R621GQ_CODE[10][0x3F..0x46],
            &[0xC7, 0x40, 0x08, 0x00, 0x00, 0x00, 0x00]
        );
        assert_eq!(&R621GQ_CODE[10][0x6A..0x6D], &[0x89, 0x42, 0x04]);
        assert_eq!(&R621GQ_CODE[10][0x76..0x79], &[0x89, 0x50, 0x08]);
    }

    #[test]
    fn r621gq_49a5f0_closes_records_file_handle() {
        assert_eq!(R621GQ_49A5F0_GLOBAL_VA, 0x0072_B3E4);
        assert_eq!(R621GQ_49A5F0_GLOBAL_DUMP[0], 0x052F_C0C0);
        assert_eq!(R621GQ_49A5F0_GLOBAL_DUMP[5], 0x0296_C0C0);
        assert_eq!(R621GQ_49A5F0_FORMAT_VA, 0x0059_77D1);
        assert_eq!(R621GQ_49A5F0_FORMAT, b"%srecords.dat");
        assert_eq!(R621GQ_49A5F0_PREFIX_VA, 0x0059_BAA6);
        assert_eq!(R621GQ_49A5F0_PREFIX, b"SaveData\\");
        assert_eq!(R621GQ_49A5F0_BUF_BYTES, 0x100);
        assert_eq!(R621GQ_49A5F0_CHMOD_MODE, 0x180);
        assert_eq!(R621GQ_49A5F0_EBX, 468_620);
        let mut path = Vec::new();
        path.extend_from_slice(R621GQ_49A5F0_PREFIX);
        path.extend_from_slice(b"records.dat");
        assert_eq!(path, b"SaveData\\records.dat");
        assert_eq!(path.len(), 20);
        #[derive(Debug, PartialEq)]
        enum Call {
            Exists,
            Chmod(u32),
            Open(u32),
            Free(u32),
        }
        fn run(global: u32, exists: bool) -> (u32, Vec<Call>) {
            let mut calls = Vec::new();
            if global != 0 {
                calls.push(Call::Exists);
                if exists {
                    calls.push(Call::Chmod(0x180));
                }
                calls.push(Call::Open(0x7268C));
                calls.push(Call::Free(global));
            }
            (0, calls)
        }
        let (g, calls) = run(0x052F_C0C0, true);
        assert_eq!(g, 0);
        assert_eq!(
            calls,
            vec![
                Call::Exists,
                Call::Chmod(0x180),
                Call::Open(0x7268C),
                Call::Free(0x052F_C0C0)
            ]
        );
        let (_, calls) = run(0x052F_C0C0, false);
        assert_eq!(
            calls,
            vec![Call::Exists, Call::Open(0x7268C), Call::Free(0x052F_C0C0)]
        );
        assert_eq!(run(0, true), (0, Vec::new()));
        assert_eq!(
            &R621GQ_CODE[11][0x06..0x0C],
            &[0x81, 0xEC, 0x00, 0x01, 0x00, 0x00]
        );
        assert_eq!(
            &R621GQ_CODE[11][0x0C..0x13],
            &[0x83, 0x3D, 0xE4, 0xB3, 0x72, 0x00, 0x00]
        );
        assert_eq!(
            &R621GQ_CODE[11][0x15..0x1A],
            &[0xB8, 0x01, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R621GQ_CODE[11][0x20..0x25],
            &[0x68, 0xD1, 0x77, 0x59, 0x00]
        );
        assert_eq!(
            &R621GQ_CODE[11][0x43..0x48],
            &[0xBA, 0x80, 0x01, 0x00, 0x00]
        );
        assert_eq!(
            &R621GQ_CODE[11][0x53..0x58],
            &[0xBB, 0x8C, 0x26, 0x07, 0x00]
        );
        assert_eq!(&R621GQ_CODE[11][0x6E..0x70], &[0x31, 0xC9]);
        assert_eq!(
            &R621GQ_CODE[11][0x75..0x7B],
            &[0x89, 0x0D, 0xE4, 0xB3, 0x72, 0x00]
        );
    }

    #[test]
    fn r621gq_5301b0_alpha_top_byte_classifier() {
        assert_eq!(R621GQ_5301B0_ALPHA_MASK, 0xFF00_0000);
        assert_eq!(R621GQ_5301B0_ALPHA_OPAQUE, 0xFF00_0000);
        assert_eq!(R621GQ_5301B0_ALPHA_ZERO, 0);
        assert_eq!(R621GQ_5301B0_RET_MIXED, 2);
        assert_eq!(R621GQ_5301B0_RET_PARTIAL, 1);
        fn classify(words: &[u32], rows: usize, cols: usize) -> i32 {
            let mut seen_zero = false;
            let mut idx = 0usize;
            for _ in 0..rows {
                for _ in 0..cols {
                    let a = words[idx] & 0xFF00_0000;
                    idx += 1;
                    if a != 0xFF00_0000 {
                        if a != 0 {
                            return 2;
                        }
                        seen_zero = true;
                    }
                }
            }
            if seen_zero {
                1
            } else {
                0
            }
        }
        assert_eq!(classify(&[], 0, 0), 0);
        assert_eq!(classify(&[0xFF00_0000], 1, 1), 0);
        assert_eq!(classify(&[0xFF00_0000, 0x00FF_FFFF], 1, 2), 1);
        assert_eq!(classify(&[0x00AB_CDEF, 0xFF12_3456, 0], 1, 3), 1);
        assert_eq!(classify(&[0xFF00_0000, 0x0100_0000], 1, 2), 2);
        assert_eq!(classify(&[0x00AB_CDEF, 0x0100_0000], 1, 2), 2);
        assert_eq!(classify(&[0xFF12_3456, 0x00AB_CDEF], 2, 1), 1);
        assert_eq!(classify(&[0xFF12_3456, 0x7FFF_FFFF], 2, 1), 2);
        assert_eq!(classify(&[0x0012_3456, 0x0000_0000], 2, 1), 1);
        assert_eq!(
            &R621GQ_CODE[12][0x50..0x55],
            &[0x25, 0x00, 0x00, 0x00, 0xFF]
        );
        assert_eq!(
            &R621GQ_CODE[12][0x58..0x60],
            &[0x81, 0x7D, 0xFC, 0x00, 0x00, 0x00, 0xFF, 0x74]
        );
        assert_eq!(&R621GQ_CODE[12][0x61..0x65], &[0x83, 0x7D, 0xFC, 0x00]);
        assert_eq!(
            &R621GQ_CODE[12][0x67..0x6C],
            &[0xB8, 0x02, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R621GQ_CODE[12][0x78..0x7D],
            &[0xB8, 0x01, 0x00, 0x00, 0x00]
        );
    }

    #[test]
    fn r621gq_40cac0_circular_proximity_filter() {
        assert_eq!(R621GQ_40CAC0_COUNT_VA, 0x0066_1A60);
        assert_eq!(R621GQ_40CAC0_TABLE_VA, 0x0066_1A88);
        assert_eq!(R621GQ_40CAC0_MODULUS_VA, 0x0065_A9D0);
        assert_eq!(R621GQ_40CAC0_COUNT_DUMP, [8, 8, 8, 8, 8, 0, 8]);
        assert_eq!(
            R621GQ_40CAC0_MODULUS_DUMP,
            [1087, 1087, 1087, 1087, 1087, 0, 1087]
        );
        assert_eq!(R621GQ_40CAC0_TABLE_PTRS_DUMP[0], 0x0066_1D98);
        assert_eq!(R621GQ_40CAC0_TABLE_PTRS_DUMP[7], 0x0066_6964);
        assert_eq!(R621GQ_40CAC0_FLAGS_OFF, 504);
        assert_eq!(
            R621GQ_40CAC0_FLAGS_DUMP,
            [0x05, 0x0B, 0x0B, 0x0B, 0x0B, 0x0B, 0x0B, 0x0B]
        );
        assert_eq!(R621GQ_40CAC0_POS_OFF, 0xF8);
        assert_eq!(
            R621GQ_40CAC0_POS_DUMP,
            [0x429, 0x42C, 0x42F, 0x432, 0x435, 0x438, 0x43B, 0x43E]
        );
        assert_eq!(R621GQ_40CAC0_THRESHOLD, 49);
        fn circular(a1: i32, a2: i32, modulus: i32) -> i32 {
            let mut v = a1 - a2;
            let half = modulus >> 1;
            if v <= half {
                if -half > v {
                    v += modulus;
                }
            } else {
                v -= modulus;
            }
            v
        }
        assert_eq!(circular(0, 1086, 1087), 1);
        assert_eq!(circular(1086, 0, 1087), -1);
        assert_eq!(circular(1065, 1080, 1087), -15);
        assert_eq!(circular(1065, 0, 1087), -22);
        assert_eq!(circular(100, 51, 1087), 49);
        assert!(circular(100, 52, 1087).abs() < 49);
        fn pick(a1: i32, positions: &[i32], flags: &[u8], modulus: i32) -> Option<usize> {
            for i in 0..positions.len() {
                if flags[i] & R621GQ_40CAC0_FLAG_BIT_A != 0
                    || flags[i] & R621GQ_40CAC0_FLAG_BIT_B != 0
                {
                    let d = circular(positions[i], a1, modulus).abs();
                    if d < R621GQ_40CAC0_THRESHOLD {
                        return Some(i);
                    }
                }
            }
            None
        }
        let pos: [i32; 8] = [0x429, 0x42C, 0x42F, 0x432, 0x435, 0x438, 0x43B, 0x43E];
        let flags = R621GQ_40CAC0_FLAGS_DUMP;
        assert_eq!(pick(1080, &pos, &flags, 1087), Some(0));
        assert_eq!(pick(0, &pos, &flags, 1087), Some(0));
        assert_eq!(pick(500, &pos, &flags, 1087), None);
        assert_eq!(pick(1010, &pos, &flags, 1087), None);
        assert_eq!(pick(1050, &pos, &flags, 1087), Some(0));
        assert_eq!(pick(0, &pos, &[0u8; 8], 1087), None);
        assert_eq!(pick(0, &[], &[], 1087), None);
        assert_eq!(pick(0, &pos, &flags, 0), None);
        assert_eq!(
            &R621GQ_CODE[13][0x1A..0x20],
            &[0x3B, 0x05, 0x60, 0x1A, 0x66, 0x00]
        );
        assert_eq!(
            &R621GQ_CODE[13][0x25..0x2C],
            &[0x8B, 0x04, 0x85, 0x88, 0x1A, 0x66, 0x00]
        );
        assert_eq!(
            &R621GQ_CODE[13][0x32..0x39],
            &[0xF6, 0x80, 0xF8, 0x01, 0x00, 0x00, 0x01]
        );
        assert_eq!(
            &R621GQ_CODE[13][0x3E..0x45],
            &[0xF6, 0x80, 0xF8, 0x01, 0x00, 0x00, 0x20]
        );
        assert_eq!(
            &R621GQ_CODE[13][0x4D..0x53],
            &[0x8B, 0x80, 0xF8, 0x00, 0x00, 0x00]
        );
        assert_eq!(&R621GQ_CODE[13][0x69..0x6B], &[0xF7, 0xD8]);
        assert_eq!(&R621GQ_CODE[13][0x6E..0x72], &[0x83, 0x7D, 0xF8, 0x31]);
        assert_eq!(&R621GQ_CODE[13][0x7C..0x7E], &[0x31, 0xC0]);
    }
}
