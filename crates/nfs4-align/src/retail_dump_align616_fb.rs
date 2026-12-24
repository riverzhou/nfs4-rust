//! Round 616 Batch FB -- dump-numeric alignment of 14 functions (118-121 B).
//!
//! Evidence: every code byte, direct `call rel32` target and immediate below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! The dump globals/tables quoted in the tests were read through the same kit.
//! No image or perceptual metric is used.

#![allow(dead_code)]

pub const R616FB_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R616FB_NAMES: [&str; 14] = [
    "sub_49DC10",
    "sub_4F2F80",
    "sub_5584D0",
    "sub_49A490",
    "sub_56BBC0",
    "sub_56BCD0",
    "sub_42E8C0",
    "sub_460CA0",
    "sub_46E450",
    "sub_4C69F0",
    "sub_555300",
    "sub_466FA0",
    "sub_514AC0",
    "sub_53BD70",
];

pub const R616FB_EAS: [u32; 14] = [
    0x0049DC10, 0x004F2F80, 0x005584D0, 0x0049A490, 0x0056BBC0, 0x0056BCD0, 0x0042E8C0, 0x00460CA0,
    0x0046E450, 0x004C69F0, 0x00555300, 0x00466FA0, 0x00514AC0, 0x0053BD70,
];

pub const R616FB_SIZES: [u16; 14] = [
    118, 118, 118, 119, 119, 119, 120, 120, 120, 120, 120, 121, 121, 121,
];

pub const R616FB_CODE_SHA256: [&str; 14] = [
    "30f9971fb1a5c6a13cb206ebf9cb88607d1baea657fe7d71bc0d607bfaf0579a",
    "0576e1b075a063a3499bfc48b33b9ea8ef51faa9600be4451ce8e1e46f993869",
    "9102e01944dc2846724274a9c3b831788b3a717554f27b04cda421d9c0b1d062",
    "222395af7f0063b0bdba9c18dcf9c1fb4a9c0555c0ad1e1ef08d120c79af3ab9",
    "d32fe659dd1c2f88c21a924f78603e38ce33a0359b3d19c1c97a95772006f2ba",
    "aab11f2d0ffd26646461fe9c45abc24c60044cefcbb80e17955be9628d663053",
    "87e487a6a7fd757d4c0662924793076a3645de209159129bbaa70903c6db0373",
    "5f2152addac442f183f49f51362496e50b2d0a554bb493c478ca3e4da8b664eb",
    "398ef4652f2a1b139987e787dff087950a8cdebf56419c68426e25565304d1f9",
    "b095a98c34c22e8dda903e434c6254470113258bc08cc1107e52ff4b5ecdd9b3",
    "e8b7f99666973f9d696111be44bfe742b49cb85ad04890bee80f6ff28209cf4a",
    "c2fc6aa3c63c4d1781724706dcb1e05bf35bede25165716da4a1729b7e115809",
    "a592ccbbdc471ac49f49a47b951947f47d5c84ad0828e3f2e81bfa32942b81ae",
    "513fc4208708f812c19156325082e7646dc2044b97ca2dfa13b6c74a0cc3fac0",
];

pub const R616FB_CODE_FNV64: [u64; 14] = [
    0x0927DA327580AD22,
    0x818D8DDF374F9939,
    0x57972E1F16EDFC6C,
    0x3C09B7D5FE595D52,
    0x1069AE5CC849DD24,
    0x938A3F90FD849946,
    0xB35F12C42C9C9674,
    0x3F80DEFED07C8BBC,
    0xB38999F1FA79527B,
    0xC4BFF93B77498176,
    0xC70EABED9A02165C,
    0xBAEF76FA8FF67E25,
    0xDA8284386D6DDF0A,
    0xE4573A2EDFFCED7C,
];

pub const R616FB_CODE: [&[u8]; 14] = [
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0xA1, 0x98, 0x39, 0x5C, 0x00, 0x89,
        0x45, 0xFC, 0xBA, 0x10, 0x00, 0x00, 0x00, 0x8B, 0x0D, 0x84, 0x92, 0x72, 0x00, 0x89, 0x15,
        0x98, 0x39, 0x5C, 0x00, 0x85, 0xC9, 0x75, 0x3F, 0x8B, 0x0D, 0xBC, 0xB5, 0x72, 0x00, 0xC1,
        0xE1, 0x04, 0x8B, 0x45, 0x14, 0x89, 0x81, 0x8C, 0x84, 0x5B, 0x00, 0xD9, 0x45, 0x14, 0xD8,
        0x0D, 0x39, 0x79, 0x59, 0x00, 0x83, 0xEC, 0x04, 0xDB, 0x1C, 0x24, 0x58, 0x8B, 0x0D, 0xBC,
        0xB5, 0x72, 0x00, 0xC1, 0xE1, 0x04, 0xBA, 0x03, 0x00, 0x00, 0x00, 0x8B, 0x89, 0x90, 0x84,
        0x5B, 0x00, 0x89, 0xC3, 0x89, 0xC8, 0xE8, 0xDB, 0x48, 0x0B, 0x00, 0x8B, 0x45, 0xFC, 0xA3,
        0x98, 0x39, 0x5C, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC2, 0x04, 0x00,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0xA4, 0x01, 0x00, 0x00, 0xBA, 0x9C, 0x01, 0x00,
        0x00, 0x89, 0x55, 0xF8, 0x31, 0xC9, 0x89, 0x4D, 0xFC, 0xE8, 0x63, 0x00, 0x00, 0x00, 0x85,
        0xC0, 0x74, 0x07, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x48, 0xE8, 0xF3, 0x03, 0x00, 0x00,
        0x85, 0xC0, 0x75, 0x06, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0xC3, 0x89, 0x95, 0x5C, 0xFE, 0xFF,
        0xFF, 0x8D, 0x45, 0xFC, 0x50, 0x8D, 0x45, 0xF8, 0x50, 0x8D, 0x85, 0x5C, 0xFE, 0xFF, 0xFF,
        0x50, 0xFF, 0x15, 0x5C, 0x46, 0x82, 0x00, 0x83, 0x7D, 0xF8, 0x00, 0x75, 0x06, 0x83, 0x7D,
        0xFC, 0x00, 0x74, 0x10, 0xE8, 0xAD, 0x04, 0x00, 0x00, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89,
        0xEC, 0x5D, 0x5A, 0x59, 0xC3, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x83, 0xEC, 0x10, 0x89, 0xC6, 0x6A, 0x00, 0x6A, 0x01, 0x6A, 0x02,
        0xE8, 0x0C, 0x64, 0x03, 0x00, 0x89, 0xC3, 0x83, 0xF8, 0xFF, 0x75, 0x0F, 0xBB, 0xFF, 0xFF,
        0xFF, 0xFF, 0x89, 0xD8, 0x83, 0xC4, 0x10, 0x5E, 0x5A, 0x59, 0x5B, 0xC3, 0xBA, 0x10, 0x00,
        0x00, 0x00, 0x89, 0xE0, 0xE8, 0x86, 0xF7, 0xFE, 0xFF, 0x31, 0xC0, 0x66, 0x89, 0xF0, 0xBA,
        0x02, 0x00, 0x00, 0x00, 0x50, 0x66, 0x89, 0x54, 0x24, 0x04, 0xE8, 0x6F, 0x63, 0x03, 0x00,
        0x6A, 0x10, 0x66, 0x89, 0x44, 0x24, 0x06, 0x8D, 0x44, 0x24, 0x04, 0x50, 0x53, 0xE8, 0x51,
        0x63, 0x03, 0x00, 0x85, 0xC0, 0x74, 0xBF, 0x53, 0xE8, 0xB3, 0x63, 0x03, 0x00, 0xBB, 0xFF,
        0xFF, 0xFF, 0xFF, 0x89, 0xD8, 0x83, 0xC4, 0x10, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x00, 0x01, 0x00, 0x00, 0xE8, 0x30, 0x01, 0x00,
        0x00, 0x85, 0xC0, 0x74, 0x5D, 0x83, 0x3D, 0xE4, 0xB3, 0x72, 0x00, 0x00, 0x74, 0x54, 0xB8,
        0x01, 0x00, 0x00, 0x00, 0xE8, 0x19, 0x25, 0x06, 0x00, 0x50, 0x68, 0xB4, 0x77, 0x59, 0x00,
        0x8D, 0x85, 0x00, 0xFF, 0xFF, 0xFF, 0x50, 0xE8, 0xB7, 0xB9, 0x0A, 0x00, 0x83, 0xC4, 0x0C,
        0x8D, 0x85, 0x00, 0xFF, 0xFF, 0xFF, 0xE8, 0x09, 0xD9, 0x0A, 0x00, 0x85, 0xC0, 0x74, 0x10,
        0xBA, 0x80, 0x01, 0x00, 0x00, 0x8D, 0x85, 0x00, 0xFF, 0xFF, 0xFF, 0xE8, 0xD5, 0x70, 0x0B,
        0x00, 0xBB, 0x8C, 0x26, 0x07, 0x00, 0x8D, 0x85, 0x00, 0xFF, 0xFF, 0xFF, 0x8B, 0x15, 0xE4,
        0xB3, 0x72, 0x00, 0xE8, 0x1F, 0x72, 0x0B, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x56, 0x57, 0x55, 0x83, 0xEC, 0x08, 0x89, 0xC1, 0x89, 0x5C, 0x24, 0x04, 0x8B, 0x74,
        0x24, 0x04, 0x31, 0xDB, 0x85, 0xF6, 0x7E, 0x50, 0x66, 0x8B, 0x01, 0x8B, 0x2D, 0x80, 0x6D,
        0x5C, 0x00, 0x25, 0xFF, 0xFF, 0x00, 0x00, 0x39, 0xE8, 0x74, 0x46, 0x89, 0xC6, 0x89, 0xC7,
        0x83, 0xE0, 0x1F, 0xC1, 0xFF, 0x0B, 0xC1, 0xFE, 0x05, 0xC1, 0xE0, 0x03, 0x83, 0xE7, 0x1F,
        0x89, 0x04, 0x24, 0x89, 0xF8, 0x83, 0xE6, 0x3F, 0xC1, 0xE0, 0x13, 0xC1, 0xE6, 0x0A, 0x0D,
        0x00, 0x00, 0x00, 0xFF, 0x09, 0xF0, 0x8B, 0x34, 0x24, 0x09, 0xC6, 0x89, 0x32, 0x8B, 0x7C,
        0x24, 0x04, 0x83, 0xC1, 0x02, 0x43, 0x83, 0xC2, 0x04, 0x39, 0xFB, 0x7C, 0xB0, 0x83, 0xC4,
        0x08, 0x5D, 0x5F, 0x5E, 0x59, 0xC3, 0xC7, 0x02, 0x00, 0x00, 0x00, 0x00, 0xEB, 0xE1,
    ],
    &[
        0x51, 0x83, 0xEC, 0x0C, 0x89, 0xD1, 0x89, 0x5C, 0x24, 0x08, 0x8B, 0x54, 0x24, 0x08, 0x31,
        0xDB, 0x85, 0xD2, 0x7E, 0x5E, 0x57, 0x56, 0x0F, 0xB6, 0x70, 0x03, 0x66, 0x8B, 0x10, 0x81,
        0xE2, 0xFF, 0xFF, 0x00, 0x00, 0x89, 0xD7, 0xC1, 0xFF, 0x0A, 0x83, 0xE7, 0x1F, 0x89, 0x7C,
        0x24, 0x08, 0x89, 0xD7, 0xC1, 0xFF, 0x05, 0x83, 0xE7, 0x1F, 0x83, 0xE2, 0x1F, 0x89, 0x7C,
        0x24, 0x0C, 0x8D, 0x3C, 0xD5, 0x00, 0x00, 0x00, 0x00, 0x89, 0xF2, 0x8B, 0x74, 0x24, 0x08,
        0xC1, 0xE2, 0x18, 0xC1, 0xE6, 0x13, 0x09, 0xD6, 0x8B, 0x54, 0x24, 0x0C, 0x83, 0xC0, 0x04,
        0xC1, 0xE2, 0x0B, 0x83, 0xC1, 0x04, 0x09, 0xF2, 0x43, 0x09, 0xFA, 0x8B, 0x74, 0x24, 0x10,
        0x89, 0x51, 0xFC, 0x39, 0xF3, 0x7C, 0xA6, 0x5E, 0x5F, 0x83, 0xC4, 0x0C, 0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC,
        0x31, 0xD2, 0x89, 0x14, 0x85, 0x60, 0xF3, 0x5C, 0x00, 0x83, 0x7D, 0xFC, 0x04, 0x75, 0x17,
        0x6A, 0x40, 0xA1, 0xD4, 0xF0, 0x5C, 0x00, 0x31, 0xC9, 0x31, 0xDB, 0xE8, 0x02, 0xF9, 0xFF,
        0xFF, 0xA3, 0x74, 0xF2, 0x5C, 0x00, 0xEB, 0x3C, 0x83, 0x7D, 0xFC, 0x05, 0x75, 0x1C, 0x6A,
        0x40, 0xA1, 0xD4, 0xF0, 0x5C, 0x00, 0x31, 0xC9, 0x31, 0xDB, 0xE8, 0xE5, 0xF8, 0xFF, 0xFF,
        0xA3, 0x7C, 0xF2, 0x5C, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3, 0x6A, 0x40, 0xA1,
        0xD4, 0xF0, 0x5C, 0x00, 0x31, 0xC9, 0x31, 0xDB, 0xE8, 0xC9, 0xF8, 0xFF, 0xFF, 0x8B, 0x55,
        0xFC, 0x89, 0x04, 0xD5, 0xCC, 0xF2, 0x5C, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x18, 0x31, 0xD2, 0x89, 0x55, 0xF8, 0xEB,
        0x06, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x3B, 0x05, 0xD8, 0x1D, 0x68,
        0x00, 0x7D, 0x50, 0x8B, 0x45, 0xF8, 0x8B, 0x04, 0x85, 0xD4, 0x1D, 0x68, 0x00, 0x89, 0x45,
        0xF4, 0x8B, 0x45, 0xF4, 0xE8, 0xFA, 0x3B, 0x09, 0x00, 0x8D, 0x55, 0xE8, 0x8D, 0x45, 0xFC,
        0xE8, 0xBF, 0xB9, 0xFB, 0xFF, 0x8B, 0x0D, 0xF0, 0x4C, 0x7C, 0x00, 0x8B, 0x55, 0xFC, 0x8B,
        0x45, 0xF4, 0x8D, 0x5D, 0xE8, 0xE8, 0x9B, 0x38, 0x09, 0x00, 0x8B, 0x45, 0xF4, 0x8B, 0x80,
        0xF8, 0x00, 0x00, 0x00, 0x8B, 0x55, 0xF4, 0x89, 0x82, 0xF0, 0x00, 0x00, 0x00, 0x8B, 0x45,
        0xF4, 0xE8, 0xD1, 0x49, 0xFA, 0xFF, 0xEB, 0x9F, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8,
        0x10, 0x74, 0x06, 0x83, 0x7D, 0xF8, 0x13, 0x75, 0x1A, 0x31, 0xDB, 0x89, 0x5D, 0xFC, 0xEB,
        0x03, 0xFF, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x10, 0x7D, 0x49, 0x8B, 0x45, 0xFC, 0xE8, 0xD0,
        0xFF, 0xFF, 0xFF, 0xEB, 0xED, 0x83, 0x7D, 0xF8, 0x10, 0x7D, 0x39, 0x83, 0x7D, 0xF8, 0x00,
        0x7C, 0x33, 0x8B, 0x45, 0xF8, 0x83, 0x3C, 0x85, 0x48, 0x94, 0x68, 0x00, 0x00, 0x74, 0x26,
        0x8B, 0x55, 0xF8, 0x89, 0xD0, 0xC1, 0xE0, 0x04, 0x01, 0xD0, 0xF6, 0x04, 0xC5, 0x2C, 0x95,
        0x68, 0x00, 0x08, 0x74, 0x12, 0x8B, 0x45, 0xF8, 0x6A, 0x20, 0x8B, 0x04, 0x85, 0x48, 0x94,
        0x68, 0x00, 0x50, 0x8B, 0x10, 0xFF, 0x52, 0x58, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x18, 0x89, 0x45, 0xE8, 0x89, 0x55, 0xEC, 0xA1,
        0x5C, 0x3B, 0x85, 0x00, 0x89, 0xC2, 0xC1, 0xFA, 0x1F, 0xC1, 0xE2, 0x03, 0x1B, 0xC2, 0xC1,
        0xF8, 0x03, 0x89, 0x45, 0xF8, 0x8B, 0x15, 0x00, 0x3C, 0x7C, 0x00, 0x83, 0xFA, 0x01, 0x74,
        0x04, 0x31, 0xC0, 0xEB, 0x40, 0x8B, 0x45, 0xF8, 0xE8, 0xB6, 0xFB, 0xFF, 0xFF, 0x89, 0x45,
        0xF0, 0x8B, 0x45, 0xF8, 0x01, 0xD0, 0xE8, 0xA9, 0xFB, 0xFF, 0xFF, 0x89, 0x45, 0xF4, 0xA1,
        0x5C, 0x3B, 0x85, 0x00, 0x83, 0xE0, 0x07, 0xC1, 0xE0, 0x0D, 0x89, 0x45, 0xFC, 0x8B, 0x45,
        0xEC, 0x8B, 0x4D, 0xE8, 0x8B, 0x5D, 0xFC, 0x8B, 0x55, 0xF4, 0x50, 0x8B, 0x45, 0xF0, 0xE8,
        0xE3, 0xFA, 0xFF, 0xFF, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x56, 0x57, 0x83, 0xEC, 0x0C, 0x89, 0xC7, 0x89, 0xD6, 0xB8, 0x90, 0x01, 0x00,
        0x00, 0x89, 0xE1, 0x8D, 0x5C, 0x24, 0x04, 0x8D, 0x54, 0x24, 0x08, 0xE8, 0x71, 0xF3, 0x00,
        0x00, 0x89, 0xF8, 0xE8, 0x1A, 0x83, 0xFF, 0xFF, 0x8B, 0x14, 0x24, 0x85, 0xD2, 0x75, 0x0C,
        0x31, 0xF6, 0x89, 0xF0, 0x83, 0xC4, 0x0C, 0x5F, 0x5E, 0x59, 0x5B, 0xC3, 0xB9, 0xC2, 0x01,
        0x00, 0x00, 0x89, 0xD0, 0xC1, 0xFA, 0x1F, 0xF7, 0xF9, 0x05, 0x90, 0x01, 0x00, 0x00, 0xE8,
        0x41, 0xF3, 0x00, 0x00, 0x89, 0xF2, 0x8B, 0x1C, 0x24, 0x8B, 0x44, 0x24, 0x08, 0xE8, 0xF3,
        0x85, 0xFF, 0xFF, 0x8B, 0x04, 0x24, 0xA3, 0x9C, 0x39, 0x5C, 0x00, 0x8B, 0x44, 0x24, 0x08,
        0xE8, 0xD2, 0x85, 0xFF, 0xFF, 0x89, 0xF0, 0x83, 0xC4, 0x0C, 0x5F, 0x5E, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8D, 0x55, 0xFC, 0xB8, 0x63,
        0x40, 0x59, 0x00, 0xE8, 0x29, 0xD7, 0x0C, 0x00, 0x8B, 0x55, 0xF8, 0x66, 0x89, 0x42, 0x6C,
        0x8B, 0x45, 0xFC, 0x66, 0x8B, 0x40, 0x04, 0x8B, 0x55, 0xF8, 0x66, 0x89, 0x42, 0x2A, 0x8B,
        0x45, 0xFC, 0x66, 0x8B, 0x40, 0x06, 0x8B, 0x55, 0xF8, 0x66, 0x89, 0x42, 0x2C, 0x8D, 0x55,
        0xFC, 0xB8, 0x68, 0x40, 0x59, 0x00, 0xE8, 0xF9, 0xD6, 0x0C, 0x00, 0x8B, 0x55, 0xF8, 0x66,
        0x89, 0x42, 0x6E, 0x8D, 0x55, 0xFC, 0xB8, 0x6D, 0x40, 0x59, 0x00, 0xE8, 0xE5, 0xD6, 0x0C,
        0x00, 0x8B, 0x55, 0xF8, 0x66, 0x89, 0x42, 0x70, 0x8B, 0x45, 0xF8, 0x66, 0xC7, 0x40, 0x7A,
        0x0B, 0x00, 0x8B, 0x45, 0xF8, 0x66, 0xC7, 0x40, 0x7C, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A,
        0xC3,
    ],
    &[
        0x51, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x58, 0x05, 0x00, 0x00, 0x89, 0x45, 0xF4,
        0x89, 0x55, 0xFC, 0x89, 0x5D, 0xF8, 0x8D, 0x9D, 0xA8, 0xFA, 0xFF, 0xFF, 0x8D, 0x55, 0xFC,
        0xB8, 0xB0, 0x26, 0x85, 0x00, 0x31, 0xC9, 0xE8, 0x66, 0x08, 0xFD, 0xFF, 0x85, 0xC0, 0x74,
        0x44, 0x83, 0x7D, 0xF4, 0x00, 0x75, 0x24, 0x8B, 0x75, 0xF8, 0xB9, 0x40, 0x00, 0x00, 0x00,
        0x8D, 0x7D, 0xB4, 0x57, 0x89, 0xC8, 0xC1, 0xE9, 0x02, 0xF2, 0xA5, 0x8A, 0xC8, 0x80, 0xE1,
        0x03, 0xF2, 0xA4, 0x5F, 0xC7, 0x45, 0xB4, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x05, 0x31, 0xDB,
        0x89, 0x5D, 0xB4, 0x8D, 0x9D, 0xA8, 0xFA, 0xFF, 0xFF, 0x8D, 0x55, 0xFC, 0xB8, 0xB0, 0x26,
        0x85, 0x00, 0x31, 0xC9, 0xE8, 0xDE, 0x05, 0xFD, 0xFF, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x59,
        0xC3,
    ],
    &[
        0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0xA1, 0x8C, 0xF0, 0x8A, 0x00,
        0x8B, 0x38, 0x8D, 0x04, 0xFD, 0x00, 0x00, 0x00, 0x00, 0x01, 0xF8, 0xC1, 0xE0, 0x05, 0x05,
        0x90, 0xF0, 0x8A, 0x00, 0xE8, 0x99, 0x97, 0xFA, 0xFF, 0x89, 0x45, 0xFC, 0x31, 0xD2, 0x89,
        0x55, 0xF8, 0xEB, 0x06, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x3B, 0x45,
        0xFC, 0x7D, 0x2D, 0x8B, 0x7D, 0xF8, 0x8D, 0x04, 0xBD, 0x00, 0x00, 0x00, 0x00, 0x83, 0xEC,
        0x18, 0x29, 0xF8, 0xB9, 0x06, 0x00, 0x00, 0x00, 0x89, 0xE7, 0x8D, 0x34, 0xC5, 0x20, 0xF4,
        0x8A, 0x00, 0xF3, 0xA5, 0xE8, 0x8D, 0x0C, 0xFB, 0xFF, 0x85, 0xC0, 0x74, 0xCA, 0x8B, 0x45,
        0xF8, 0xEB, 0x05, 0xB8, 0xFF, 0xFF, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0x59,
        0xC3,
    ],
];

pub const R616FB_DIRECT_CALLS: [&[(u8, u32)]; 14] = [
    &[(96, 0x00552550)],
    &[(24, 0x004F3000), (40, 0x004F33A0), (94, 0x004F3490)],
    &[
        (15, 0x0058E8F0),
        (49, 0x00547C8C),
        (70, 0x0058E88A),
        (88, 0x0058E87E),
        (98, 0x0058E8EA),
    ],
    &[
        (11, 0x0049A5D0),
        (34, 0x004FC9D0),
        (52, 0x00545E80),
        (66, 0x00547DE0),
        (86, 0x005515C0),
        (108, 0x00551720),
    ],
    &[],
    &[],
    &[(41, 0x0042E1F0), (70, 0x0042E1F0), (98, 0x0042E1F0)],
    &[
        (49, 0x004F48D0),
        (60, 0x0041C6A0),
        (80, 0x004F4590),
        (106, 0x004056E0),
    ],
    &[(43, 0x0046E450)],
    &[(53, 0x004C65E0), (66, 0x004C65E0), (104, 0x004C6540)],
    &[
        (26, 0x00564690),
        (33, 0x0054D640),
        (74, 0x00564690),
        (88, 0x0054D950),
        (105, 0x0054D940),
    ],
    &[(18, 0x005346E0), (66, 0x005346E0), (86, 0x005346E0)],
    &[(37, 0x004E5350), (109, 0x004E5110)],
    &[(34, 0x004E5530), (94, 0x004ECA60)],
];

pub const R616FB_DIRECT_CALL_TOTAL: usize = 38;

/// Decode the `call rel32` target at `off` in a dumped body.
pub fn r616fb_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let end = off.checked_add(5)?;
    if code.get(off..end)?.first() != Some(&0xE8) {
        return None;
    }
    let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
    Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
}

/// x87 `fistp dword [mem]` with the default round-to-nearest-even mode:
/// in-range values round to nearest, out-of-range/NaN produce the integer
/// indefinite `0x8000_0000` (`i32::MIN`).
pub fn r616fb_fistp_i32(x: f32) -> i32 {
    let r = x.round_ties_even();
    if !r.is_finite() || r >= 2_147_483_648.0 || r < -2_147_483_648.0 {
        i32::MIN
    } else {
        r as i32
    }
}

// ===========================================================================
// Dump observations read through dump_align_kit (order = R616FB_DUMPS).
// ===========================================================================

pub const R616FB_DUMP_729284: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];
pub const R616FB_DUMP_72B5BC: [u32; 7] = [0, 0, 0, 0, 0, 1, 0];
pub const R616FB_DUMP_5C3998: [i32; 7] = [0; 7];
pub const R616FB_DUMP_82465C: [u32; 7] = [0; 7];
pub const R616FB_DUMP_5C6D80: [u32; 7] = [0; 7];
pub const R616FB_DUMP_5CF0D4: [u32; 7] = [0xFFFF_FFFF; 7];
pub const R616FB_DUMP_5AEBF4: [u32; 7] = [1; 7];
pub const R616FB_DUMP_5CF274: [u32; 7] = [
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0,
    0xFFFF_FFFF,
];
pub const R616FB_DUMP_5CF27C: [u32; 7] = [
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0,
    0xFFFF_FFFF,
];
pub const R616FB_DUMP_5CF2CC0: [u32; 7] = [
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0,
    0xFFFF_FFFF,
];
pub const R616FB_DUMP_681DD8: [u32; 7] = [0; 7];
pub const R616FB_DUMP_689448_PTR0: [u32; 7] = [
    0x0DB9_7664,
    0x181A_2F1C,
    0x1819_29AC,
    0x1819_DC8C,
    0x1818_5D44,
    0x06FE_DBE4,
    0x17FB_5514,
];
pub const R616FB_DUMP_46E450_FLAG0: u8 = 1;
pub const R616FB_DUMP_853B5C: [i32; 7] = [559, 466, 468, 669, 674, 0, 470];
pub const R616FB_DUMP_7C3C00: [u32; 7] = [0; 7];
pub const R616FB_DUMP_78477C: [u32; 7] = [0; 7];
pub const R616FB_DUMP_5C399C: [u32; 7] = [
    0x0000_BD0C,
    0x0000_BD0C,
    0x0000_BD0C,
    0x0000_BD0C,
    0x0000_BD0C,
    0x0001_3E28,
    0x0000_BD0C,
];
pub const R616FB_DUMP_5C397C: [u32; 7] = [128; 7];
pub const R616FB_DUMP_9F0348: [u32; 7] = [0; 7];
pub const R616FB_DUMP_8526B0: [u32; 7] = [0; 7];
pub const R616FB_DUMP_72B3E4: [u32; 7] = [
    0x052F_C0C0,
    0x0296_C0C0,
    0x02A1_C0C0,
    0x0298_C0C0,
    0x0296_C0C0,
    0x0296_C0C0,
    0x028E_C0C0,
];
pub const R616FB_DUMP_821B30: [i32; 7] = [365, 365, 365, 365, 365, 359, 56];
pub const R616FB_DUMP_821B34: [i32; 7] = [460, 460, 460, 460, 460, 202, 103];
pub const R616FB_DUMP_8AF08C: [u32; 7] = [0x008A_F088; 7];
pub const R616FB_DUMP_53BD70_COUNT: i32 = 0;

// ===========================================================================
// 0x0049DC10 -- 118 B: write a scaled float into the active sound slot.
// ===========================================================================

pub const R616FB_49DC10_SPECIAL: i32 = 16;
pub const R616FB_49DC10_F32_BITS: u32 = 0x4780_0000; // 65536.0f
pub const R616FB_49DC10_F32: f32 = f32::from_bits(R616FB_49DC10_F32_BITS);

/// `sub_49DC10` @ 0x0049DC10 (stdcall, one f32 stack argument).
///
/// Saves `dword_5C3998`, sets it to 16, and when `dword_729284 == 0` writes the
/// argument bits to `dword_5B848C[4*dword_72B5BC]`, then calls
/// `sub_552550(eax=record[1], edx=3, ebx=trunc(round(arg*65536.0)))`.  Restores
/// and returns the saved `dword_5C3998`.  `records[index]` is the pair
/// `{dword_5B848C, dword_5B8490}` picked by `dword_72B5BC` (stride 16).
pub fn r616fb_49dc10(
    arg: f32,
    g_5c3998: i32,
    g_729284: u32,
    records: &mut [[u32; 2]],
    index: usize,
    mut call_552550: impl FnMut(u32, u32, u32),
) -> i32 {
    let saved = g_5c3998;
    let _temporary_special = R616FB_49DC10_SPECIAL;
    if g_729284 == 0 {
        let rec = &mut records[index];
        rec[0] = arg.to_bits();
        let scaled = r616fb_fistp_i32(arg * R616FB_49DC10_F32);
        call_552550(rec[1], 3, scaled as u32);
    }
    saved
}

// ===========================================================================
// 0x004F2F80 -- 118 B: RAS enumeration with a 412-byte request block.
// ===========================================================================

pub const R616FB_4F2F80_PARAM: u32 = 0x0000_019C; // 412

/// `sub_4F2F80` @ 0x004F2F80.
///
/// `sub_4F3000() != 0` -> return 1.  Otherwise `sub_4F33A0()` loading
/// rasapi32 returns 0 -> return 0.  On success it builds `{edx, 412, 0}` and
/// calls the imported RAS enumerate function `[0x82465C](block, &v3, &v4)`.
/// Any nonzero `v3`/`v4` triggers `sub_4F3490()` and returns 1; else 0.
pub fn r616fb_4f2f80(
    mut check_4f3000: impl FnMut() -> u32,
    mut load_4f33a0: impl FnMut() -> u32,
    residual_edx: u32,
    mut call_rasenum: impl FnMut([u32; 3]) -> [u32; 3],
    mut call_4f3490: impl FnMut(),
) -> u32 {
    if check_4f3000() != 0 {
        return 1;
    }
    let loaded = load_4f33a0();
    if loaded == 0 {
        return 0;
    }
    let out = call_rasenum([residual_edx, R616FB_4F2F80_PARAM, 0]);
    if out[1] != 0 || out[2] != 0 {
        call_4f3490();
        1
    } else {
        0
    }
}

// ===========================================================================
// 0x005584D0 -- 118 B: TCP socket bound to a port (bind-then-listen helper).
// ===========================================================================

pub const R616FB_5584D0_SOCKADDR_LEN: u32 = 16;

/// `sub_5584D0` @ 0x005584D0 (port in ax, a2 in ecx, dead).
///
/// `socket(2,1,0)`; -1 -> -1.  Otherwise a 16-byte sockaddr is zero-filled by
/// `sub_547C8C`, family 2 and `htons(port)` are stored, then `bind(sock, sa,
/// 16)`; success returns the socket, failure closes it and returns -1.
pub fn r616fb_5584d0(
    port: u16,
    a2: u32,
    mut socket: impl FnMut(i32, i32, i32) -> i32,
    mut memset16: impl FnMut(&mut [u8; 16]),
    mut htons: impl FnMut(u16) -> u16,
    mut bind: impl FnMut(i32, [u8; 16]) -> i32,
    mut closesocket: impl FnMut(i32),
) -> i32 {
    let _ = a2; // stored in v6, never read
    let sock = socket(2, 1, 0);
    if sock == -1 {
        return -1;
    }
    let mut sa = [0u8; 16];
    memset16(&mut sa);
    sa[0..2].copy_from_slice(&2u16.to_le_bytes());
    let h = htons(port);
    sa[2..4].copy_from_slice(&h.to_le_bytes());
    if bind(sock, sa) == 0 {
        return sock;
    }
    closesocket(sock);
    -1
}

// ===========================================================================
// 0x0049A490 -- 119 B: refresh the "<prefix>records.dat" file attributes.
// ===========================================================================

pub const R616FB_49A490_MODE: u32 = 0x180; // 384
pub const R616FB_49A490_PATH_FORMAT: &str = "%srecords.dat";

/// `sub_49A490` @ 0x0049A490.
///
/// `sub_49A5D0()` is exactly `dword_72B3E4 != 0`; a false result or a zero
/// global returns that value.  Otherwise `sub_4FC9D0(1)` yields the prefix
/// (`"SaveData\\"` at 0x0059BAA6, table 0x005BD2DC), `sprintf("%srecords.dat")`
/// builds the path, `sub_547DE0(path)` decides whether `chmod_(path, 0x180)`
/// runs, and `sub_551720(path, dword_72B3E4)` result is returned.
pub fn r616fb_49a490(
    dword_72b3e4: u32,
    mut call_49a5d0: impl FnMut() -> u32,
    mut call_4fc9d0: impl FnMut(u32) -> String,
    mut exists_547de0: impl FnMut(&str) -> u32,
    mut chmod: impl FnMut(&str, u32),
    mut call_551720: impl FnMut(&str, u32) -> u32,
) -> u32 {
    let result = call_49a5d0();
    if result == 0 || dword_72b3e4 == 0 {
        return result;
    }
    let prefix = call_4fc9d0(1);
    let path = format!(
        "{}{}",
        prefix,
        R616FB_49A490_PATH_FORMAT.trim_start_matches("%s")
    );
    if exists_547de0(&path) != 0 {
        chmod(&path, R616FB_49A490_MODE);
    }
    call_551720(&path, dword_72b3e4)
}

// ===========================================================================
// 0x0056BBC0 -- 119 B: packed 16-bit colour -> 32-bit colour (opaque).
// ===========================================================================

/// `sub_56BBC0` @ 0x0056BBC0 (eax=src u16*, edx=dst u32*, ebx=count).
///
/// For each word v: v == dword_5C6D80 -> dst=0.  Otherwise
/// `dst = 0xFF000000 | ((v >> 11) << 19) | (((v >> 5) & 0x3F) << 10) | ((v & 0x1F) << 3)`.
/// The returned eax is the last intermediate without the low `(v & 0x1F) << 3`
/// term (or the raw word on the sentinel path); with count <= 0 it is entry eax.
pub fn r616fb_56bbc0(
    src: &[u16],
    dst: &mut [u32],
    sentinel: u32,
    count: i32,
    entry_eax: u32,
) -> u32 {
    if count <= 0 {
        return entry_eax;
    }
    let mut result = entry_eax;
    for i in 0..count as usize {
        let v = src[i] as u32;
        result = v;
        if v == sentinel {
            dst[i] = 0;
        } else {
            let low = (v & 0x1F) << 3;
            result = (((v >> 5) & 0x3F) << 10) | ((v >> 11) << 19) | 0xFF00_0000;
            dst[i] = result | low;
        }
    }
    result
}

// ===========================================================================
// 0x0056BCD0 -- 119 B: 32-bit colour (alpha in byte 3) -> packed 16-bit colour.
// ===========================================================================

/// `sub_56BCD0` @ 0x0056BCD0 (eax=src u32*, edx=dst u32*, ebx=count).
///
/// v = low word, a = byte 3; dst =
/// `(a << 24) | (((v >> 10) & 0x1F) << 19) | (((v >> 5) & 0x1F) << 11) | ((v & 0x1F) << 3)`.
/// Returns eax advanced by 4 per iteration (`src_addr + 4*count` for count>0).
pub fn r616fb_56bcd0(src: &[u32], dst: &mut [u32], count: i32, src_addr: u32) -> u32 {
    if count <= 0 {
        return src_addr;
    }
    for i in 0..count as usize {
        let dword = src[i];
        let v = (dword & 0xFFFF) as u32;
        let a = (dword >> 24) & 0xFF;
        dst[i] =
            (a << 24) | (((v >> 10) & 0x1F) << 19) | (((v >> 5) & 0x1F) << 11) | ((v & 0x1F) << 3);
    }
    src_addr.wrapping_add(4u32.wrapping_mul(count as u32))
}

// ===========================================================================
// 0x0042E8C0 -- 120 B: clear one entry and allocate its sound slot.
// ===========================================================================

/// `sub_42E8C0` @ 0x0042E8C0 (eax=a1).
///
/// Clears `dword_5CF360[a1]`; calls `sub_42E1F0(eax=dword_5CF0D4, ecx=0,
/// ebx=0, stack 0x40)`; stores the result in `dword_5CF274` when a1==4,
/// `dword_5CF27C` when a1==5, else `dword_5CF2CC[2*a1]`; returns the result.
pub fn r616fb_42e8c0(
    a1: u32,
    g_5cf360: &mut [u32],
    g_5cf274: &mut u32,
    g_5cf27c: &mut u32,
    g_5cf2cc: &mut [u32],
    dword_5cf0d4: u32,
    mut call_42e1f0: impl FnMut(u32, u32, u32, u32) -> u32,
) -> u32 {
    g_5cf360[a1 as usize] = 0;
    let ret = call_42e1f0(dword_5cf0d4, 0, 0, 0x40);
    match a1 {
        4 => *g_5cf274 = ret,
        5 => *g_5cf27c = ret,
        _ => g_5cf2cc[2 * a1 as usize] = ret,
    }
    ret
}

// ===========================================================================
// 0x00460CA0 -- 120 B: loop over the 0x681DD4 list, refresh + hand off each.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R616fb460ca0Record {
    pub addr: u32,
    pub f60: u32,
    pub f62: u32,
}

/// `sub_460CA0` @ 0x00460CA0.
///
/// For i in 0..dword_681DD8 with v2 = dword_681DD4[i]: `sub_4F48D0(v2)`;
/// `sub_41C6A0(&v4, v1)`; `sub_4F4590(v2, v4, dword_7C4CF0, v1)`;
/// `v2[60] = v2[62]`; `sub_4056E0(v2)`.  Returns the final i (= count).
pub fn r616fb_460ca0(
    count: u32,
    records: &mut [R616fb460ca0Record],
    g_7c4cf0: u32,
    mut call_4f48d0: impl FnMut(u32),
    mut call_41c6a0: impl FnMut() -> (u32, [u32; 3]),
    mut call_4f4590: impl FnMut(u32, u32, u32, [u32; 3]),
    mut call_4056e0: impl FnMut(u32),
) -> u32 {
    let mut i = 0u32;
    while i < count {
        let rec = &mut records[i as usize];
        call_4f48d0(rec.addr);
        let (v4, v1) = call_41c6a0();
        call_4f4590(rec.addr, v4, g_7c4cf0, v1);
        rec.f60 = rec.f62;
        call_4056e0(rec.addr);
        i += 1;
    }
    i
}

// ===========================================================================
// 0x0046E450 -- 120 B: recursive slot shutdown through vtable+0x58.
// ===========================================================================

fn r616fb_46e450_at(
    arg: u32,
    table: &[u32; 16],
    flags: &[u8; 16],
    call: &mut impl FnMut(u32, u32) -> u32,
) -> u32 {
    if arg == 0x10 || arg == 0x13 {
        let mut last = arg;
        for i in 0..16u32 {
            last = r616fb_46e450_at(i, table, flags, call);
        }
        return last;
    }
    if arg < 0x10 && table[arg as usize] != 0 && (flags[arg as usize] & 8) != 0 {
        let this = table[arg as usize];
        return call(this, 0x20);
    }
    arg
}

/// `sub_46E450` @ 0x0046E450 (eax=arg).
///
/// arg 16 or 19: recurse with 0..15 and return the last result.  arg < 16
/// with `dword_689448[arg] != 0`: if the byte at `0x68952C + 136*arg` has
/// bit 8 set, call `(*(vtable+0x58))(dword_689448[arg], 0x20)`.  Else return
/// the argument unchanged.
pub fn r616fb_46e450(
    arg: u32,
    table: &[u32; 16],
    flags: &[u8; 16],
    mut call: impl FnMut(u32, u32) -> u32,
) -> u32 {
    r616fb_46e450_at(arg, table, flags, &mut call)
}

// ===========================================================================
// 0x004C69F0 -- 120 B: ring-buffer slice + neighbour selection.
// ===========================================================================

/// `sub_4C65E0` @ 0x004C65E0: clamped 18-byte slot pointer; also leaves the
/// chosen index in edx (used by the second call in sub_4C69F0).
pub fn r616fb_4c65e0(a: i32, dword_78477c: u32, base: u32) -> (u32, i32) {
    let c = dword_78477c as i32;
    let v1 = if c.wrapping_sub(1) > a {
        a
    } else {
        c.wrapping_sub(2)
    };
    (base.wrapping_add(18u32.wrapping_mul(v1 as u32)), v1)
}

/// `sub_4C69F0` @ 0x004C69F0 (eax=a1, edx=a2).
///
/// `v8 = trunc(dword_853B5C / 8)`; `dword_7C3C00 != 1` -> 0.  Otherwise
/// `v6 = sub_4C65E0(v8)`, `v7 = sub_4C65E0(v8 + edx_after_call)`, then
/// `sub_4C6540(v6, v7, a1, (dword_853B5C & 7) << 13, a2)` and returns 1.
/// `call_4c65e0` returns `(pointer, indexed_v1)` because the callee's edx is
/// the selected index.  `call_4c6540` args are (eax, edx, ecx, ebx, stack).
pub fn r616fb_4c69f0(
    a1: u32,
    a2: u32,
    dword_853b5c: i32,
    dword_7c3c00: u32,
    _dword_78477c: u32,
    mut call_4c65e0: impl FnMut(i32) -> (u32, i32),
    mut call_4c6540: impl FnMut(u32, u32, u32, u32, u32),
) -> u32 {
    let v8 = dword_853b5c / 8; // x86 signed /8: truncation toward zero
    if dword_7c3c00 != 1 {
        return 0;
    }
    let (v6, edx_after) = call_4c65e0(v8);
    let (v7, _) = call_4c65e0(v8.wrapping_add(edx_after));
    let off = ((dword_853b5c as u32) & 7) << 13;
    call_4c6540(v6, v7, a1, off, a2);
    1
}

// ===========================================================================
// 0x00555300 -- 120 B: timing locals -> free / commit / malloc.
// ===========================================================================

pub struct R616fb555300Result {
    pub ret: u32,
    pub new_5c399c: Option<u32>,
}

/// `sub_555300` @ 0x00555300 (eax=a1, edx=a2).
///
/// Stack locals `[v10, v11, v12]`: `sub_564690(400, &v10, &v12)` (with ebx=&v11),
/// then `sub_54D640(a1, ...)`; v10==0 -> return 0.  Else
/// `sub_564690(eax=400 + v10/450, ecx=450, edx=v10%450, ebx=&v11)`,
/// `sub_54D950(eax=v12, edx=a2, ebx=v10)`, `dword_5C399C = v10`,
/// `sub_54D940(eax=v12)`, return a2.
pub fn r616fb_555300(
    a1: u32,
    a2: u32,
    mut locals: [u32; 3],
    mut call_564690_first: impl FnMut(&mut [u32; 3]),
    mut call_54d640: impl FnMut(u32, &mut [u32; 3]) -> u32,
    mut call_564690_second: impl FnMut(u32, u32, &mut [u32; 3]),
    mut call_54d950: impl FnMut(u32, u32, u32),
    mut call_54d940: impl FnMut(u32),
) -> R616fb555300Result {
    call_564690_first(&mut locals);
    let _ = call_54d640(a1, &mut locals);
    let v10 = locals[0];
    if v10 == 0 {
        return R616fb555300Result {
            ret: 0,
            new_5c399c: None,
        };
    }
    let signed = v10 as i32;
    let quotient = signed / 450;
    let remainder = signed % 450;
    call_564690_second(
        400u32.wrapping_add(quotient as u32),
        remainder as u32,
        &mut locals,
    );
    let v12 = locals[2];
    call_54d950(v12, a2, v10);
    let new_global = locals[0];
    call_54d940(v12);
    R616fb555300Result {
        ret: a2,
        new_5c399c: Some(new_global),
    }
}

// ===========================================================================
// 0x00466FA0 -- 121 B: fill the audio "bk" fields of an object.
// ===========================================================================

pub const R616FB_466FA0_KEYS: [&str; 3] = ["bk02", "bk01", "bk03"];

/// `sub_466FA0` @ 0x00466FA0 (eax=a1, ecx=a2 unused).
///
/// `a1[54] = sub_5346E0("bk02", &v6)`; `a1[21] = word[v6+4]`;
/// `a1[22] = word[v6+6]`; `a1[55] = sub_5346E0("bk01", &v6)`;
/// `a1[56] = sub_5346E0("bk03", &v6)`; `a1[61] = 11`; `a1[62] = 0`.
pub fn r616fb_466fa0(
    dst: &mut [u16],
    mut call_5346e0: impl FnMut(&str, &mut u32) -> u16,
    mut read_word: impl FnMut(u32, u32) -> u16,
) {
    let mut ptr = 0u32;
    dst[54] = call_5346e0(R616FB_466FA0_KEYS[0], &mut ptr);
    dst[21] = read_word(ptr, 4);
    dst[22] = read_word(ptr, 6);
    dst[55] = call_5346e0(R616FB_466FA0_KEYS[1], &mut ptr);
    dst[56] = call_5346e0(R616FB_466FA0_KEYS[2], &mut ptr);
    dst[61] = 11;
    dst[62] = 0;
}

// ===========================================================================
// 0x00514AC0 -- 121 B: fill the request buffer and (re)submit it.
// ===========================================================================

/// `sub_514AC0` @ 0x00514AC0 (eax=a1, edx=a2, ebx=a3).
///
/// Buffer of 339 dwords; `sub_4E5350(&dword_8526B0, &v7, 0, buf)`; 0 -> return.
/// a1 != 0 -> `buf[323] = 0`; else copy 0x40 bytes from a3 to `&buf[323]` and
/// set `buf[323] = 1`.  Returns `sub_4E5110(&dword_8526B0, &v7, 0, buf)`.
pub fn r616fb_514ac0(
    a1: u32,
    a2: u32,
    a3: Option<[u8; 64]>,
    mut call_4e5350: impl FnMut(&mut [u32; 339], u32) -> u32,
    mut call_4e5110: impl FnMut(&[u32; 339], u32) -> u32,
) -> u32 {
    let mut buf = [0u32; 339];
    if call_4e5350(&mut buf, a2) == 0 {
        return 0;
    }
    if a1 != 0 {
        buf[323] = 0;
    } else {
        let block = a3.expect("a3 is non-null on the a1==0 path");
        for i in 0..16 {
            buf[323 + i] = u32::from_le_bytes([
                block[i * 4],
                block[i * 4 + 1],
                block[i * 4 + 2],
                block[i * 4 + 3],
            ]);
        }
        buf[323] = 1;
    }
    call_4e5110(&buf, a2)
}

// ===========================================================================
// 0x0053BD70 -- 121 B: scan records for the one containing (x,y).
// ===========================================================================

/// `sub_4ECA60` @ 0x004ECA60: strict rectangle containment test.
/// `y > a2 && y < a4 && x > a1 && x < a3`.
pub fn r616fb_4eca60(rect: &[i32; 6], dword_821b30: i32, dword_821b34: i32) -> bool {
    dword_821b34 > rect[1]
        && dword_821b34 < rect[3]
        && dword_821b30 > rect[0]
        && dword_821b30 < rect[2]
}

/// `sub_53BD70` @ 0x0053BD70.
///
/// `v3 = sub_4E5530(&dword_8AF090[72 * *dword_8AF08C])`; for i in 0..v3 copy
/// 24 bytes from `dword_8AF420[6*i]` and call `sub_4ECA60`; first hit returns
/// i, no hit or v3==0 returns -1.
pub fn r616fb_53bd70(
    count: i32,
    records: &[[i32; 6]],
    dword_821b30: i32,
    dword_821b34: i32,
) -> i32 {
    for i in 0..count {
        if r616fb_4eca60(&records[i as usize], dword_821b30, dword_821b34) {
            return i;
        }
    }
    -1
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    fn r616fb_fnv64(data: &[u8]) -> u64 {
        let mut h = 0xCBF2_9CE4_8422_2325u64;
        for &b in data {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    #[test]
    fn r616fb_dump_code_table_matches_7_of_7_shapes() {
        assert_eq!(R616FB_DUMPS.len(), 7);
        assert_eq!(R616FB_NAMES.len(), 14);
        assert_eq!(R616FB_EAS.len(), 14);
        assert_eq!(R616FB_SIZES.len(), 14);
        assert_eq!(R616FB_CODE_SHA256.len(), 14);
        assert_eq!(R616FB_CODE_FNV64.len(), 14);
        assert_eq!(R616FB_CODE.len(), 14);
        assert_eq!(R616FB_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R616FB_CODE[i].len(),
                R616FB_SIZES[i] as usize,
                "{}",
                R616FB_NAMES[i]
            );
            assert_eq!(
                r616fb_fnv64(R616FB_CODE[i]),
                R616FB_CODE_FNV64[i],
                "{}",
                R616FB_NAMES[i]
            );
            assert_eq!(R616FB_CODE_SHA256[i].len(), 64);
            for &(off, target) in R616FB_DIRECT_CALLS[i] {
                assert_eq!(
                    r616fb_call_target(R616FB_CODE[i], R616FB_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R616FB_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, R616FB_DIRECT_CALL_TOTAL);
        assert_eq!(calls, 38);
        assert_eq!(R616FB_EAS[0], 0x0049_DC10);
        assert_eq!(R616FB_EAS[13], 0x0053_BD70);
        assert_eq!(R616FB_SIZES[0], 118);
        assert_eq!(R616FB_SIZES[13], 121);
        // Immediates pinned in the dumped bodies.
        assert_eq!(&R616FB_CODE[0][0x11..0x16], &[0xBA, 0x10, 0x00, 0x00, 0x00]);
        assert_eq!(&R616FB_CODE[1][0x0B..0x10], &[0xBA, 0x9C, 0x01, 0x00, 0x00]);
        assert_eq!(&R616FB_CODE[2][0x2A..0x2D], &[0xBA, 0x10, 0x00]);
        assert_eq!(&R616FB_CODE[6][0x1E..0x23], &[0x6A, 0x40, 0xA1, 0xD4, 0xF0]);
        assert_eq!(
            &R616FB_CODE[10][0x39..0x3E],
            &[0xB9, 0xC2, 0x01, 0x00, 0x00]
        );
        assert_eq!(
            &R616FB_CODE[13][0x49..0x4E],
            &[0x83, 0xEC, 0x18, 0x29, 0xF8]
        );
    }

    #[test]
    fn r616fb_dump_facts() {
        assert_eq!(R616FB_DUMP_729284, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(R616FB_DUMP_72B5BC, [0, 0, 0, 0, 0, 1, 0]);
        assert_eq!(R616FB_DUMP_5C3998, [0; 7]);
        assert_eq!(R616FB_DUMP_82465C, [0; 7]);
        assert_eq!(R616FB_DUMP_5C6D80, [0; 7]);
        assert_eq!(R616FB_DUMP_5CF0D4, [0xFFFF_FFFF; 7]);
        assert_eq!(R616FB_DUMP_5AEBF4, [1; 7]);
        assert_eq!(R616FB_DUMP_5CF274[5], 0);
        assert_eq!(R616FB_DUMP_5CF274[0], 0xFFFF_FFFF);
        assert_eq!(R616FB_DUMP_5CF27C[5], 0);
        assert_eq!(R616FB_DUMP_5CF2CC0[5], 0);
        assert_eq!(R616FB_DUMP_681DD8, [0; 7]);
        assert_eq!(R616FB_DUMP_689448_PTR0[0], 0x0DB9_7664);
        assert_eq!(R616FB_DUMP_689448_PTR0[5], 0x06FE_DBE4);
        assert_eq!(R616FB_DUMP_46E450_FLAG0 & 8, 0);
        assert_eq!(R616FB_DUMP_853B5C, [559, 466, 468, 669, 674, 0, 470]);
        assert_eq!(R616FB_DUMP_7C3C00, [0; 7]);
        assert_eq!(R616FB_DUMP_78477C, [0; 7]);
        assert_eq!(R616FB_DUMP_5C399C[0], 48_396);
        assert_eq!(R616FB_DUMP_5C399C[5], 81_448);
        assert_eq!(R616FB_DUMP_5C397C, [128; 7]);
        assert_eq!(R616FB_DUMP_9F0348, [0; 7]);
        assert_eq!(R616FB_DUMP_8526B0, [0; 7]);
        assert!(R616FB_DUMP_72B3E4.iter().all(|&v| v != 0));
        assert_eq!(R616FB_DUMP_72B3E4[0], 0x052F_C0C0);
        assert_eq!(R616FB_DUMP_821B30[5], 359);
        assert_eq!(R616FB_DUMP_821B34[5], 202);
        assert_eq!(R616FB_DUMP_8AF08C, [0x008A_F088; 7]);
        assert_eq!(R616FB_DUMP_53BD70_COUNT, 0);
        // Derived from the dumped values.
        assert_eq!(R616FB_DUMP_5C399C[0] / 450, 107);
        assert_eq!(R616FB_DUMP_5C399C[0] % 450, 246);
        assert_eq!(R616FB_DUMP_5C399C[5] / 450, 180);
        assert_eq!(R616FB_DUMP_5C399C[5] % 450, 448);
        assert_eq!(R616FB_DUMP_853B5C[0] / 8, 69);
        assert_eq!((R616FB_DUMP_853B5C[0] & 7) << 13, 57_344);
        assert_eq!(R616FB_DUMP_853B5C[1] / 8, 58);
        assert_eq!((R616FB_DUMP_853B5C[1] & 7) << 13, 16_384);
        assert_eq!(R616FB_DUMP_853B5C[3] / 8, 83);
        assert_eq!((R616FB_DUMP_853B5C[3] & 7) << 13, 40_960);
    }

    #[test]
    fn r616fb_49dc10_dialog_slot_and_fistp() {
        assert_eq!(R616FB_49DC10_F32.to_bits(), 0x4780_0000);
        assert_eq!(R616FB_49DC10_F32, 65_536.0f32);
        // dialog dump: g_729284=0, g_72B5BC=1, record[1]={0x3f800000,0x686bbb0}.
        let mut records = [[0u32; 2], [0x3F80_0000, 0x0686_BBB0]];
        let mut seen = None;
        let ret = r616fb_49dc10(1.0, 0, 0, &mut records, 1, |a, b, c| seen = Some((a, b, c)));
        assert_eq!(ret, 0);
        assert_eq!(records[1][0], 0x3F80_0000);
        assert_eq!(seen, Some((0x0686_BBB0, 3, 0x0001_0000)));
        // The other six dumps have g_729284=1: no write, no call.
        let mut records = [[0u32; 2], [0u32; 2]];
        let ret = r616fb_49dc10(1.0, 0, 1, &mut records, 0, |_, _, _| panic!("no call"));
        assert_eq!(ret, 0);
        assert_eq!(records, [[0u32; 2], [0u32; 2]]);
        // fistp: nearest-even, signed, indefinite on overflow/NaN.
        assert_eq!(r616fb_fistp_i32(1.5 * R616FB_49DC10_F32), 98_304);
        assert_eq!(r616fb_fistp_i32(-2.0 * R616FB_49DC10_F32), -131_072);
        assert_eq!(r616fb_fistp_i32(f32::NAN), i32::MIN);
        assert_eq!(r616fb_fistp_i32(40_000.0 * R616FB_49DC10_F32), i32::MIN);
        assert_eq!(
            r616fb_call_target(R616FB_CODE[0], R616FB_EAS[0], 96),
            Some(0x0055_2550)
        );
    }

    #[test]
    fn r616fb_4f2f80_ras_gate_and_callback() {
        assert_eq!(R616FB_4F2F80_PARAM, 412);
        assert_eq!(&R616FB_CODE[1][0x0B..0x10], &[0xBA, 0x9C, 0x01, 0x00, 0x00]);
        let mut loaded = false;
        assert_eq!(
            r616fb_4f2f80(
                || 1,
                || {
                    loaded = true;
                    1
                },
                0,
                |a| a,
                || panic!("no cleanup")
            ),
            1
        );
        assert!(!loaded);
        let mut loaded2 = false;
        assert_eq!(
            r616fb_4f2f80(
                || 0,
                || {
                    loaded2 = true;
                    0
                },
                0,
                |a| a,
                || panic!("no cleanup")
            ),
            0
        );
        assert!(loaded2);
        let mut seen = [0u32; 3];
        let mut cleaned = 0;
        let ret = r616fb_4f2f80(
            || 0,
            || 0x1234,
            0xAAAA_0000,
            |a| {
                seen = a;
                [a[0], 0, 0]
            },
            || cleaned += 1,
        );
        assert_eq!(ret, 0);
        assert_eq!(seen, [0xAAAA_0000, 412, 0]);
        assert_eq!(cleaned, 0);
        let ret = r616fb_4f2f80(|| 0, || 0x1234, 0, |a| [a[0], 1, 0], || cleaned += 1);
        assert_eq!(ret, 1);
        assert_eq!(cleaned, 1);
    }

    #[test]
    fn r616fb_5584d0_socket_bind_state_machine() {
        assert_eq!(R616FB_5584D0_SOCKADDR_LEN, 16);
        let mut seen_sa = None;
        let mut sock_args = (0, 0, 0);
        let ret = r616fb_5584d0(
            0x1234,
            0xDEAD_BEEF,
            |af, ty, proto| {
                sock_args = (af, ty, proto);
                77
            },
            |sa| assert_eq!(*sa, [0u8; 16]),
            |p| {
                assert_eq!(p, 0x1234);
                0x3412
            },
            |sock, sa| {
                assert_eq!(sock, 77);
                seen_sa = Some(sa);
                0
            },
            |_| panic!("no close on bind success"),
        );
        assert_eq!(ret, 77);
        assert_eq!(sock_args, (2, 1, 0));
        let mut sa = [0u8; 16];
        sa[0] = 2;
        sa[2] = 0x12;
        sa[3] = 0x34;
        assert_eq!(seen_sa, Some(sa));

        let mut closed = 0;
        let ret = r616fb_5584d0(
            0x1234,
            0,
            |_, _, _| 77,
            |_| {},
            |_| 0x3412,
            |_, _| -1,
            |s| {
                closed = s;
            },
        );
        assert_eq!(ret, -1);
        assert_eq!(closed, 77);

        let any = Cell::new(false);
        let ret = r616fb_5584d0(
            0x1234,
            0,
            |_, _, _| -1,
            |_| any.set(true),
            |_| {
                any.set(true);
                0
            },
            |_, _| {
                any.set(true);
                0
            },
            |_| any.set(true),
        );
        assert_eq!(ret, -1);
        assert!(!any.get());
        assert_eq!(
            r616fb_call_target(R616FB_CODE[2], R616FB_EAS[2], 15),
            Some(0x0058_E8F0)
        );
        assert_eq!(
            r616fb_call_target(R616FB_CODE[2], R616FB_EAS[2], 88),
            Some(0x0058_E87E)
        );
    }

    #[test]
    fn r616fb_49a490_records_path_and_returns() {
        assert_eq!(R616FB_49A490_MODE, 0x180);
        assert_eq!(R616FB_49A490_PATH_FORMAT, "%srecords.dat");
        let mut chmod_calls = Vec::new();
        let mut path_calls = Vec::new();
        let ret = r616fb_49a490(
            0x052F_C0C0,
            || 1,
            |idx| {
                assert_eq!(idx, 1);
                "SaveData\\".to_string()
            },
            |path| {
                assert_eq!(path, "SaveData\\records.dat");
                1
            },
            |p, m| chmod_calls.push((p.to_string(), m)),
            |p, d| {
                path_calls.push((p.to_string(), d));
                0xA5
            },
        );
        assert_eq!(ret, 0xA5);
        assert_eq!(
            chmod_calls,
            vec![("SaveData\\records.dat".to_string(), 0x180)]
        );
        assert_eq!(
            path_calls,
            vec![("SaveData\\records.dat".to_string(), 0x052F_C0C0)]
        );

        // Exists=false skips chmod but still calls 551720.
        let mut chmod_called = false;
        let ret = r616fb_49a490(
            7,
            || 1,
            |_| "SaveData\\".to_string(),
            |_| 0,
            |_, _| chmod_called = true,
            |_, d| {
                assert_eq!(d, 7);
                9
            },
        );
        assert_eq!(ret, 9);
        assert!(!chmod_called);

        // sub_49A5D0 false -> return 0, or dword_72B3E4==0 -> return result.
        let ret = r616fb_49a490(
            7,
            || 0,
            |_| panic!("no prefix"),
            |_| panic!("no probe"),
            |_, _| panic!("no chmod"),
            |_, _| panic!("no tail"),
        );
        assert_eq!(ret, 0);
        let ret = r616fb_49a490(
            0,
            || 3,
            |_| panic!("no prefix"),
            |_| panic!("no probe"),
            |_, _| panic!("no chmod"),
            |_, _| panic!("no tail"),
        );
        assert_eq!(ret, 3);
        assert_eq!(
            r616fb_call_target(R616FB_CODE[3], R616FB_EAS[3], 52),
            Some(0x0054_5E80)
        );
    }

    #[test]
    fn r616fb_56bbc0_packed16_to_argb32() {
        assert_eq!(R616FB_DUMP_5C6D80, [0; 7]);
        let words: [u16; 8] = [0xB700, 0x0055, 0xB4F0, 0x0055, 0, 0x7FFF, 0x0FE3, 0x59F4];
        let mut dst = [0xDEAD_BEEFu32; 8];
        let ret = r616fb_56bbc0(&words, &mut dst, 0, 8, 0x1234_5678);
        assert_eq!(
            dst,
            [
                0xFFB0_E000,
                0xFF00_08A8,
                0xFFB0_9C80,
                0xFF00_08A8,
                0,
                0xFF78_FCF8,
                0xFF08_FC18,
                0xFF58_3CA0
            ]
        );
        assert_eq!(ret, 0xFF58_3C00);
        let mut dst2 = [0xAAAA_AAAAu32; 2];
        assert_eq!(
            r616fb_56bbc0(&words, &mut dst2, 0, 0, 0xDEAD_BEEF),
            0xDEAD_BEEF
        );
        assert_eq!(dst2, [0xAAAA_AAAA; 2]);
        // A sentinel word writes 0 and returns the raw word.
        let mut dst3 = [0u32; 1];
        assert_eq!(r616fb_56bbc0(&[0x1234], &mut dst3, 0x1234, 1, 0), 0x1234);
        assert_eq!(dst3, [0]);
    }

    #[test]
    fn r616fb_56bcd0_argb32_from_packed16() {
        let src: [u32; 6] = [
            0x0055_B700,
            0x0055_B4F0,
            0x0055_B750,
            0xFF00_B700,
            0x1234_5678,
            0x0000_0000,
        ];
        let mut dst = [0u32; 6];
        let ret = r616fb_56bcd0(&src, &mut dst, 6, 0x1000);
        assert_eq!(
            dst,
            [
                0x0068_C000,
                0x0068_3880,
                0x0068_D080,
                0xFF68_C000,
                0x12A8_98C0,
                0
            ]
        );
        assert_eq!(ret, 0x1018);
        assert_eq!(r616fb_56bcd0(&src, &mut dst, 0, 0x1000), 0x1000);
        let mut d2 = [0xFFFF_FFFFu32; 3];
        assert_eq!(r616fb_56bcd0(&src[..3], &mut d2, 3, 0x1000), 0x100C);
        assert_eq!(d2, [0x0068_C000, 0x0068_3880, 0x0068_D080]);
    }

    #[test]
    fn r616fb_42e8c0_slot_select_and_call() {
        let mut t = [1u32; 8];
        let mut g274 = 7u32;
        let mut g27c = 8u32;
        let mut g2cc = [9u32; 8];
        let mut seen = None;
        let ret = r616fb_42e8c0(
            4,
            &mut t,
            &mut g274,
            &mut g27c,
            &mut g2cc,
            0xFFFF_FFFF,
            |a, b, c, d| {
                seen = Some((a, b, c, d));
                0
            },
        );
        assert_eq!(ret, 0);
        assert_eq!(t[4], 0);
        assert_eq!(g274, 0);
        assert_eq!(g27c, 8);
        assert_eq!(seen, Some((0xFFFF_FFFF, 0, 0, 0x40)));
        let mut t = [1u32; 8];
        let ret = r616fb_42e8c0(
            5,
            &mut t,
            &mut g274,
            &mut g27c,
            &mut g2cc,
            0xFFFF_FFFF,
            |_, _, _, _| 0x77,
        );
        assert_eq!(ret, 0x77);
        assert_eq!(g27c, 0x77);
        assert_eq!(t[5], 0);
        let ret = r616fb_42e8c0(
            3,
            &mut t,
            &mut g274,
            &mut g27c,
            &mut g2cc,
            0xFFFF_FFFF,
            |_, _, _, _| 0x88,
        );
        assert_eq!(ret, 0x88);
        assert_eq!(g2cc[2 * 3], 0x88);
        assert_eq!(t[3], 0);
        assert_eq!(
            r616fb_call_target(R616FB_CODE[6], R616FB_EAS[6], 41),
            Some(0x0042_E1F0)
        );
    }

    #[test]
    fn r616fb_460ca0_loop_and_field_copy() {
        let mut records = [R616fb460ca0Record {
            addr: 0x1000,
            f60: 11,
            f62: 22,
        }];
        assert_eq!(
            r616fb_460ca0(
                0,
                &mut records,
                0,
                |_| panic!("no 4F48D0"),
                || panic!("no 41C6A0"),
                |_, _, _, _| panic!("no 4F4590"),
                |_| panic!("no 4056E0")
            ),
            0
        );
        let mut recs = [
            R616fb460ca0Record {
                addr: 0x1000,
                f60: 1,
                f62: 2,
            },
            R616fb460ca0Record {
                addr: 0x2000,
                f60: 3,
                f62: 4,
            },
        ];
        let log = RefCell::new(Vec::<(&'static str, u32)>::new());
        let n = Cell::new(0u32);
        let ret = r616fb_460ca0(
            2,
            &mut recs,
            0xCAFE_BABE,
            |a| log.borrow_mut().push(("4f48d0", a)),
            || {
                let v = n.get() + 1;
                n.set(v);
                (0x100 * v, [v, v + 1, v + 2])
            },
            |addr, v4, g, v1| {
                log.borrow_mut().push(("4f4590", addr));
                assert_eq!(g, 0xCAFE_BABE);
                let v = n.get();
                assert_eq!(v4, 0x100 * v);
                assert_eq!(v1, [v, v + 1, v + 2]);
            },
            |a| log.borrow_mut().push(("4056e0", a)),
        );
        assert_eq!(ret, 2);
        assert_eq!(recs[0].f60, 2);
        assert_eq!(recs[1].f60, 4);
        assert_eq!(recs[0].f62, 2);
        assert_eq!(
            *log.borrow(),
            vec![
                ("4f48d0", 0x1000),
                ("4f4590", 0x1000),
                ("4056e0", 0x1000),
                ("4f48d0", 0x2000),
                ("4f4590", 0x2000),
                ("4056e0", 0x2000),
            ]
        );
    }

    #[test]
    fn r616fb_46e450_flag_and_vtable_dispatch() {
        let table = [0x0DB9_7664, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        let mut flags = [0u8; 16];
        flags[0] = R616FB_DUMP_46E450_FLAG0;
        let mut calls = 0;
        assert_eq!(
            r616fb_46e450(0, &table, &flags, |_, _| {
                calls += 1;
                77
            }),
            0
        );
        assert_eq!(calls, 0);
        assert_eq!(r616fb_46e450(1, &table, &flags, |_, _| panic!()), 1);
        assert_eq!(r616fb_46e450(15, &table, &flags, |_, _| panic!()), 15);
        assert_eq!(r616fb_46e450(16, &table, &flags, |_, _| panic!()), 15);
        assert_eq!(r616fb_46e450(19, &table, &flags, |_, _| panic!()), 15);
        assert_eq!(r616fb_46e450(17, &table, &flags, |_, _| panic!()), 17);

        let mut t2 = [0u32; 16];
        t2[2] = 0xCAFE_BABE;
        let mut f2 = [0u8; 16];
        f2[2] = 8;
        let mut got = None;
        assert_eq!(
            r616fb_46e450(2, &t2, &f2, |a, b| {
                got = Some((a, b));
                0x5555_0002
            }),
            0x5555_0002
        );
        assert_eq!(got, Some((0xCAFE_BABE, 0x20)));

        // Recursion returns the last (i=15) result, so flag 15 hits.
        let mut t3 = [0u32; 16];
        t3[15] = 0x1234_5678;
        let mut f3 = [0u8; 16];
        f3[15] = 8;
        let mut calls3 = 0;
        assert_eq!(
            r616fb_46e450(16, &t3, &f3, |ptr, arg| {
                calls3 += 1;
                assert_eq!((ptr, arg), (0x1234_5678, 0x20));
                777
            }),
            777
        );
        assert_eq!(calls3, 1);
    }

    #[test]
    fn r616fb_4c69f0_ring_slots_and_clamped_second() {
        assert_eq!(R616FB_DUMP_7C3C00, [0; 7]);
        assert_eq!(R616FB_DUMP_853B5C, [559, 466, 468, 669, 674, 0, 470]);
        assert_eq!(
            r616fb_4c69f0(
                1,
                2,
                559,
                0,
                0,
                |_| -> (u32, i32) { panic!("guard must return before 4C65E0") },
                |_, _, _, _, _| panic!("guard must return before 4C6540")
            ),
            0
        );
        let mut idx_calls = Vec::new();
        let mut call = None;
        let ret = r616fb_4c69f0(
            0x1111,
            0x2222,
            559,
            1,
            10,
            |a| {
                idx_calls.push(a);
                r616fb_4c65e0(a, 10, 0x7847_80)
            },
            |v6, v7, a1, off, a2| call = Some((v6, v7, a1, off, a2)),
        );
        assert_eq!(ret, 1);
        assert_eq!(idx_calls, vec![69, 77]);
        assert_eq!(
            call,
            Some((0x0078_4810, 0x0078_4810, 0x1111, 57_344, 0x2222))
        );
        // x=466: 58/8 -> v1=58; second arg 116 clamps to count-2 = 98.
        let mut idx_calls = Vec::new();
        let mut call = None;
        let ret = r616fb_4c69f0(
            0x1111,
            0x2222,
            466,
            1,
            100,
            |a| {
                idx_calls.push(a);
                r616fb_4c65e0(a, 100, 0x7847_80)
            },
            |v6, v7, a1, off, a2| call = Some((v6, v7, a1, off, a2)),
        );
        assert_eq!(ret, 1);
        assert_eq!(idx_calls, vec![58, 116]);
        assert_eq!(
            call,
            Some((0x0078_4B94, 0x0078_4E64, 0x1111, 16_384, 0x2222))
        );
        assert_eq!((-9i32) / 8, -1);
        assert_eq!(r616fb_4c65e0(-9, 100, 0).1, -9);
    }

    #[test]
    fn r616fb_555300_timing_locals_and_global() {
        assert_eq!(R616FB_DUMP_9F0348, [0; 7]);
        assert_eq!(R616FB_DUMP_5C397C, [128; 7]);
        assert_eq!(R616FB_DUMP_5C399C[0], 48_396);
        // Early out: 54D640 leaves v10 == 0.
        let mut second = false;
        let res = r616fb_555300(
            0x1111,
            0x2222,
            [0, 0, 0],
            |l| assert_eq!(*l, [0, 0, 0]),
            |a, l| {
                assert_eq!(a, 0x1111);
                l[0] = 0;
                1
            },
            |_, _, _| second = true,
            |_, _, _| panic!("no free"),
            |_| panic!("no malloc"),
        );
        assert_eq!(res.ret, 0);
        assert_eq!(res.new_5c399c, None);
        assert!(!second);

        let mut first_called = false;
        let mut second_args = None;
        let mut free_args = None;
        let mut malloc_arg = None;
        let res = r616fb_555300(
            0x1111,
            0x2222,
            [0, 0, 0],
            |_| first_called = true,
            |a, l| {
                assert_eq!(a, 0x1111);
                l[0] = 48_396;
                l[2] = 0x55AA;
                1
            },
            |eax, rem, l| {
                second_args = Some((eax, rem));
                assert_eq!(l[2], 0x55AA);
            },
            |eax, edx, ebx| free_args = Some((eax, edx, ebx)),
            |eax| malloc_arg = Some(eax),
        );
        assert!(first_called);
        assert_eq!(second_args, Some((507, 246)));
        assert_eq!(free_args, Some((0x55AA, 0x2222, 48_396)));
        assert_eq!(malloc_arg, Some(0x55AA));
        assert_eq!(res.ret, 0x2222);
        assert_eq!(res.new_5c399c, Some(48_396));

        // dialog value 81448 -> 400 + 180 = 580, remainder 448.
        let mut second_args = None;
        let res = r616fb_555300(
            0,
            0xBEEF,
            [0, 0, 0],
            |_| {},
            |_, l| {
                l[0] = 81_448;
                1
            },
            |eax, rem, _| second_args = Some((eax, rem)),
            |_, _, _| {},
            |_| {},
        );
        assert_eq!(second_args, Some((580, 448)));
        assert_eq!(res.ret, 0xBEEF);
        assert_eq!(res.new_5c399c, Some(81_448));
        assert_eq!(
            r616fb_call_target(R616FB_CODE[10], R616FB_EAS[10], 74),
            Some(0x0056_4690)
        );
    }

    #[test]
    fn r616fb_466fa0_three_keys_and_fields() {
        assert_eq!(R616FB_466FA0_KEYS, ["bk02", "bk01", "bk03"]);
        let mut dst = [0xFFFFu16; 63];
        let mut keys = Vec::new();
        let mut assigned = vec![0u32; 3];
        r616fb_466fa0(
            &mut dst,
            |key, p| {
                keys.push(key.to_string());
                let n = keys.len();
                match n {
                    1 => {
                        *p = 0x1000;
                        assigned[0] = 0x1000;
                        7
                    }
                    2 => {
                        *p = 0x2000;
                        assigned[1] = 0x2000;
                        8
                    }
                    _ => {
                        *p = 0x3000;
                        assigned[2] = 0x3000;
                        9
                    }
                }
            },
            |ptr, off| match (ptr, off) {
                (0x1000, 4) => 0x1111,
                (0x1000, 6) => 0x2222,
                _ => panic!("unexpected read {ptr:#x}+{off}"),
            },
        );
        assert_eq!(keys, vec!["bk02", "bk01", "bk03"]);
        assert_eq!(dst[54], 7);
        assert_eq!(dst[21], 0x1111);
        assert_eq!(dst[22], 0x2222);
        assert_eq!(dst[55], 8);
        assert_eq!(dst[56], 9);
        assert_eq!(dst[61], 11);
        assert_eq!(dst[62], 0);
    }

    #[test]
    fn r616fb_514ac0_marker_copy_and_commit() {
        assert_eq!(R616FB_DUMP_8526B0, [0; 7]);
        let ret = r616fb_514ac0(
            0,
            0,
            None,
            |b, a2| {
                assert_eq!(*b, [0u32; 339]);
                assert_eq!(a2, 0);
                0
            },
            |_, _| panic!("no commit when 4E5350 returns 0"),
        );
        assert_eq!(ret, 0);

        let mut block = [0u8; 64];
        for (i, b) in block.iter_mut().enumerate() {
            *b = (i as u8).wrapping_mul(3).wrapping_add(1);
        }
        let mut observed = [0u32; 339];
        let mut seen_a2 = None;
        let ret = r616fb_514ac0(
            0,
            0x1234,
            Some(block),
            |b, a2| {
                assert_eq!(a2, 0x1234);
                b[100] = 0xDEAD_BEEF;
                b[323] = 0xAAAA_AAAA;
                1
            },
            |b, a2| {
                seen_a2 = Some(a2);
                observed = *b;
                7
            },
        );
        assert_eq!(ret, 7);
        assert_eq!(seen_a2, Some(0x1234));
        assert_eq!(observed[100], 0xDEAD_BEEF);
        assert_eq!(observed[323], 1);
        for i in 0..15 {
            let e = u32::from_le_bytes([
                block[4 + i * 4],
                block[5 + i * 4],
                block[6 + i * 4],
                block[7 + i * 4],
            ]);
            assert_eq!(observed[324 + i], e);
        }
        assert_eq!(
            observed[338].to_le_bytes(),
            [block[60], block[61], block[62], block[63]]
        );

        let mut observed2 = [0u32; 339];
        let ret = r616fb_514ac0(
            1,
            0x99,
            None,
            |b, _| {
                b[323] = 0xAAAA_AAAA;
                b[20] = 0x5555_6666;
                1
            },
            |b, _| {
                observed2 = *b;
                0x42
            },
        );
        assert_eq!(ret, 0x42);
        assert_eq!(observed2[323], 0);
        assert_eq!(observed2[20], 0x5555_6666);
    }

    #[test]
    fn r616fb_53bd70_hit_test_record_scan() {
        assert_eq!(R616FB_DUMP_821B30, [365, 365, 365, 365, 365, 359, 56]);
        assert_eq!(R616FB_DUMP_821B34, [460, 460, 460, 460, 460, 202, 103]);
        assert_eq!(R616FB_DUMP_53BD70_COUNT, 0);
        assert_eq!(r616fb_53bd70(0, &[], 365, 460), -1);
        let rec0 = [0x113, 0x7b, 0x266, 0x89, 0x153, 0x0e];
        assert!(!r616fb_4eca60(&rec0, 365, 460));
        assert!(!r616fb_4eca60(&rec0, 359, 202));
        let hit = [1, 1, 700, 700, 0, 0];
        assert!(r616fb_4eca60(&hit, 365, 460));
        let records = [rec0, hit, rec0];
        assert_eq!(r616fb_53bd70(3, &records, 365, 460), 1);
        assert_eq!(r616fb_53bd70(3, &records, 56, 103), 1);
        // Strict inequalities on all four edges.
        assert!(!r616fb_4eca60(&[365, 0, 500, 500, 0, 0], 365, 460));
        assert!(!r616fb_4eca60(&[0, 460, 500, 600, 0, 0], 365, 460));
        assert!(!r616fb_4eca60(&[0, 0, 365, 500, 0, 0], 365, 460));
        assert!(!r616fb_4eca60(&[0, 0, 500, 460, 0, 0], 365, 460));
        assert!(r616fb_4eca60(&[0, 0, 500, 500, 0, 0], 365, 460));
        assert_eq!(
            r616fb_call_target(R616FB_CODE[13], R616FB_EAS[13], 94),
            Some(0x004E_CA60)
        );
    }
}
