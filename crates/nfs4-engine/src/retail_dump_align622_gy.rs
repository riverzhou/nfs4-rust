//! Round 622 Batch GY -- dump-numeric alignment of 14 T1 functions (154-159 B).
//!
//! Evidence: every code byte, direct `call rel32` target and immediate below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! 13 of the 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! `sub_43A650` differs in 7/7 only in the rel32 of its `call` at +0x0E, which
//! points into a per-process replay trampoline; each trampoline in turn calls
//! the original target 0x00539F80 (dump bytes at trampoline+0x11).
//! The dump globals/tables/strings quoted in the tests were read through the same kit.

#![allow(dead_code)]

pub const R622GY_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R622GY_NAMES: [&str; 14] = [
    "sub_4A4D10",
    "sub_414F00",
    "sub_481D80",
    "sub_48AA60",
    "sub_554FF0",
    "sub_55F360",
    "sub_453270",
    "sub_401300",
    "sub_4C0170",
    "sub_43A650",
    "sub_47F400",
    "sub_5609DE",
    "sub_4158D0",
    "sub_472360",
];

pub const R622GY_EAS: [u32; 14] = [
    0x004A4D10, 0x00414F00, 0x00481D80, 0x0048AA60, 0x00554FF0, 0x0055F360, 0x00453270, 0x00401300,
    0x004C0170, 0x0043A650, 0x0047F400, 0x005609DE, 0x004158D0, 0x00472360,
];

pub const R622GY_SIZES: [u16; 14] = [
    154, 155, 155, 155, 155, 155, 156, 157, 157, 158, 158, 158, 159, 159,
];

pub const R622GY_PIN_SAME: [bool; 14] = [
    true, true, true, true, true, true, true, true, true, false, true, true, true, true,
];

pub const R622GY_CODE_SHA256: [&str; 14] = [
    "05cd528b7fb3d1a7beef7674f6a2f82893c3e3b982c156bf75bc59cf81de52ff",
    "fc8631ad90c1e70513850f46c36389c8d2bbd70f0e08ed0935eadc620aa70084",
    "101474bc2d3ce35080de2c83442f9304d5b58f29c555f642eae73a47c3b79439",
    "5a6e35a165edbf2726968f4546d00223231230b4e93fa305080b1dc62d72d0aa",
    "8c20f41ac136250366f374552445f8f59e4cee0e4c6cd4b55bddac5edd1a7e90",
    "c5e8b4a27433ff294e3b572ec09ea8e14c61fe71bcd9e1fc7c65912936fc3d75",
    "d122847394952210d3ebe581b89ca4a00112bacb3961def5dddac07f9c7650bf",
    "7e61979e6f20296bc95531a9884b9ccf63b2988ff0816b69428d9fd237288b1a",
    "ed32345b284fc2a6582ad1cfcc384cd3d1a8f6fa6ed39c00eb5fb1459875214b",
    "a975826d6a466da673f124c6277a2acab6232ce05c4358059b646b4617e0dce9",
    "046c454f40de1762ec85bda1c332d8e455d8b50a2c1bdfa96a217837a8bbab97",
    "69a1938c2aa0b37b827ac32505686143c76b0ede4be40e93e2b7a96f9f1de24e",
    "cf4b75459dc292e8dfadf2d52a5fa8fac0d7f6e0c1e9c01208654747ce02f125",
    "a98d49391ab040f2099f117968a89346ff333562e0f682ded248b199ea5dcafc",
];

pub const R622GY_CODE_FNV64: [u64; 14] = [
    0xC9B4FBC20C138AB1,
    0xF7AD367CE97A0C8B,
    0xA791B91992E0A69A,
    0x643BCAE431A16735,
    0xE656A27DE6614207,
    0xBA3B3DFAA2460D1D,
    0x113D225DB2520951,
    0x43B7C68D557DC1BD,
    0xCDED3F13D86D9418,
    0x0327A4122F8BF166,
    0x7BEFD21D933A2CF1,
    0x052622ED7224F03C,
    0x70A0195F5FC9BFA4,
    0x0D14D93E0109891F,
];

pub const R622GY_CODE: [&[u8]; 14] = [
    &[
        0x53, 0x51, 0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x89, 0x45, 0xEC, 0x89, 0x55, 0xF0,
        0x31, 0xD2, 0x89, 0x55, 0xF8, 0x83, 0x7D, 0xEC, 0x00, 0x0F, 0x84, 0x75, 0x00, 0x00, 0x00,
        0x8B, 0x1D, 0x9C, 0x4C, 0x7C, 0x00, 0x83, 0xFB, 0x02, 0x74, 0x05, 0x83, 0xFB, 0x01, 0x75,
        0x03, 0x89, 0x5D, 0xF8, 0x8B, 0x45, 0xF0, 0xBB, 0x01, 0x00, 0x00, 0x00, 0xBA, 0x04, 0x00,
        0x00, 0x00, 0xC7, 0x00, 0x00, 0x00, 0x00, 0x00, 0x31, 0xC0, 0xE8, 0xA5, 0x09, 0x00, 0x00,
        0x31, 0xD2, 0x89, 0x55, 0xF4, 0xEB, 0x06, 0x8B, 0x45, 0xF4, 0xFF, 0x45, 0xF4, 0x8B, 0x45,
        0xF4, 0x3B, 0x05, 0x04, 0x14, 0x74, 0x00, 0x7D, 0x30, 0x8B, 0x55, 0xF4, 0x31, 0xC9, 0x31,
        0xDB, 0x31, 0xC0, 0xE8, 0xCF, 0x0A, 0x00, 0x00, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B,
        0x75, 0xEC, 0x39, 0xF0, 0x75, 0xD4, 0x8B, 0x45, 0xF8, 0xC1, 0xE0, 0x05, 0x8B, 0x55, 0xF4,
        0x8B, 0x94, 0x90, 0xC8, 0x88, 0x5B, 0x00, 0x8B, 0x45, 0xF0, 0x89, 0x10, 0x89, 0xEC, 0x5D,
        0x5E, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0xA1, 0x74, 0xEE,
        0x87, 0x00, 0x83, 0xC0, 0x03, 0x83, 0xF8, 0x0E, 0x0F, 0x8D, 0x77, 0x00, 0x00, 0x00, 0x8B,
        0x45, 0xFC, 0xE8, 0x5B, 0xEF, 0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x0A, 0x8B, 0x45, 0xFC, 0x31,
        0xD2, 0xE8, 0x6D, 0xEE, 0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0x8B, 0x80, 0xB0, 0x05, 0x00, 0x00,
        0xF6, 0x80, 0xF8, 0x01, 0x00, 0x00, 0x01, 0x74, 0x13, 0x83, 0xB8, 0xAC, 0x02, 0x00, 0x00,
        0x04, 0x75, 0x0A, 0x8B, 0x4D, 0xFC, 0xBB, 0x2E, 0x00, 0x00, 0x00, 0xEB, 0x08, 0x8B, 0x4D,
        0xFC, 0xBB, 0x2D, 0x00, 0x00, 0x00, 0xBA, 0x01, 0x00, 0x00, 0x00, 0x31, 0xC0, 0xE8, 0xE4,
        0xE5, 0xFF, 0xFF, 0x8B, 0x5D, 0xFC, 0xBA, 0x01, 0x00, 0x00, 0x00, 0x31, 0xC0, 0xE8, 0xB5,
        0xE3, 0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0xBA, 0x01, 0x00, 0x00, 0x00, 0xE8, 0x18, 0xEE, 0xFF,
        0xFF, 0x8B, 0x5D, 0xFC, 0x31, 0xD2, 0x31, 0xC0, 0xE8, 0x9C, 0xE3, 0xFF, 0xFF, 0x89, 0xEC,
        0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0xBA, 0xFF, 0xFF, 0xFF, 0xFF, 0x89,
        0x55, 0xF8, 0x31, 0xC9, 0x89, 0x4D, 0xFC, 0x89, 0x15, 0x1C, 0x76, 0x5B, 0x00, 0xE8, 0xDF,
        0xFA, 0xFF, 0xFF, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x00, 0x7C, 0x2E, 0x8B, 0x45, 0xF8,
        0x3B, 0x05, 0xF0, 0x6C, 0x72, 0x00, 0x7D, 0x23, 0xA1, 0x14, 0x76, 0x5B, 0x00, 0x3B, 0x45,
        0xF8, 0x74, 0x0F, 0xBA, 0x7F, 0x00, 0x00, 0x00, 0xB8, 0x24, 0x00, 0x00, 0x00, 0xE8, 0x22,
        0xC3, 0xFA, 0xFF, 0x8B, 0x45, 0xF8, 0xA3, 0x14, 0x76, 0x5B, 0x00, 0xEB, 0x0A, 0xC7, 0x05,
        0x14, 0x76, 0x5B, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xB8, 0x50, 0x6C, 0x72, 0x00, 0xBB, 0x50,
        0x6C, 0x72, 0x00, 0xE8, 0xDF, 0xE3, 0xFF, 0xFF, 0x8B, 0x15, 0x24, 0x6C, 0x72, 0x00, 0xA1,
        0x20, 0x6C, 0x72, 0x00, 0xE8, 0xAF, 0xED, 0xFF, 0xFF, 0xB8, 0x50, 0x6C, 0x72, 0x00, 0x8B,
        0x15, 0x14, 0x76, 0x5B, 0x00, 0xE8, 0x5F, 0xEE, 0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0x89, 0xEC,
        0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x89, 0x5D, 0xF8,
        0x8B, 0x45, 0xF0, 0xE8, 0xF9, 0xD8, 0xFF, 0xFF, 0x85, 0xC0, 0x75, 0x27, 0x8B, 0x45, 0xF0,
        0x66, 0xFF, 0x48, 0x62, 0x8B, 0x45, 0xF0, 0x8B, 0x40, 0x60, 0xC1, 0xF8, 0x10, 0x85, 0xC0,
        0x7D, 0x09, 0x8B, 0x45, 0xF0, 0x66, 0xC7, 0x40, 0x62, 0x00, 0x00, 0x8B, 0x45, 0xF0, 0xE8,
        0x00, 0xFE, 0xFF, 0xFF, 0xEB, 0x3B, 0x8B, 0x45, 0xF0, 0x66, 0xFF, 0x48, 0x64, 0x8B, 0x45,
        0xF0, 0x8B, 0x40, 0x62, 0xC1, 0xF8, 0x10, 0x85, 0xC0, 0x7D, 0x09, 0x8B, 0x45, 0xF0, 0x66,
        0xC7, 0x40, 0x64, 0x00, 0x00, 0x8B, 0x45, 0xF0, 0x66, 0x8B, 0x50, 0x64, 0x8B, 0x45, 0xF0,
        0x66, 0x3B, 0x50, 0x62, 0x7D, 0x0E, 0x8B, 0x45, 0xF0, 0x66, 0x8B, 0x40, 0x64, 0x8B, 0x55,
        0xF0, 0x66, 0x89, 0x42, 0x62, 0x83, 0x7D, 0xF8, 0x00, 0x75, 0x08, 0x8B, 0x45, 0xF0, 0xE8,
        0x55, 0xFC, 0xFF, 0xFF, 0x8B, 0x45, 0xF4, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45,
        0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x51, 0x56, 0x55, 0x83, 0xEC, 0x04, 0x89, 0xD1, 0x89, 0xDD, 0x31, 0xF6, 0x85, 0xDB, 0x0F,
        0x8E, 0x80, 0x00, 0x00, 0x00, 0x57, 0x89, 0xC1, 0x89, 0xD3, 0x8B, 0x01, 0xC1, 0xE8, 0x10,
        0x25, 0xFF, 0x00, 0x00, 0x00, 0x6B, 0xC0, 0x1F, 0xBF, 0xFF, 0x00, 0x00, 0x00, 0x31, 0xD2,
        0x05, 0x80, 0x00, 0x00, 0x00, 0xF7, 0xF7, 0x8B, 0x39, 0xC1, 0xE0, 0x0B, 0x81, 0xE7, 0x00,
        0x00, 0x00, 0xFF, 0x09, 0xC7, 0x8B, 0x01, 0xC1, 0xE8, 0x08, 0x25, 0xFF, 0x00, 0x00, 0x00,
        0x6B, 0xC0, 0x3F, 0xC7, 0x44, 0x24, 0x04, 0xFF, 0x00, 0x00, 0x00, 0x31, 0xD2, 0x05, 0x80,
        0x00, 0x00, 0x00, 0xF7, 0x74, 0x24, 0x04, 0xC1, 0xE0, 0x05, 0x09, 0xC7, 0x8B, 0x01, 0x25,
        0xFF, 0x00, 0x00, 0x00, 0x6B, 0xC0, 0x1F, 0xC7, 0x44, 0x24, 0x04, 0xFF, 0x00, 0x00, 0x00,
        0x31, 0xD2, 0x05, 0x80, 0x00, 0x00, 0x00, 0xF7, 0x74, 0x24, 0x04, 0x83, 0xC3, 0x04, 0x83,
        0xC1, 0x04, 0x09, 0xF8, 0x46, 0x89, 0x43, 0xFC, 0x39, 0xEE, 0x7C, 0x86, 0x5F, 0x83, 0xC4,
        0x04, 0x5D, 0x5E, 0x59, 0xC3,
    ],
    &[
        0x51, 0x56, 0x57, 0x55, 0x8B, 0x3D, 0x7C, 0x39, 0x5C, 0x00, 0x89, 0xC6, 0x89, 0xD1, 0xF6,
        0xC3, 0xFF, 0x0F, 0x85, 0x7D, 0x00, 0x00, 0x00, 0xBD, 0xF8, 0x79, 0x5C, 0x00, 0x85, 0xF6,
        0x74, 0x54, 0x66, 0x83, 0x7E, 0x2E, 0x00, 0x75, 0x13, 0x89, 0xFA, 0x89, 0xF8, 0xC1, 0xFA,
        0x1F, 0xC1, 0xE2, 0x04, 0x1B, 0xC2, 0xC1, 0xF8, 0x04, 0x66, 0x89, 0x46, 0x2E, 0x66, 0x83,
        0x7E, 0x30, 0x00, 0x75, 0x13, 0x89, 0xFA, 0x89, 0xF8, 0xC1, 0xFA, 0x1F, 0xC1, 0xE2, 0x02,
        0x1B, 0xC2, 0xC1, 0xF8, 0x02, 0x66, 0x89, 0x46, 0x30, 0x66, 0x83, 0x7E, 0x32, 0x00, 0x75,
        0x13, 0x89, 0xFA, 0x89, 0xF8, 0xC1, 0xFA, 0x1F, 0xC1, 0xE2, 0x02, 0x1B, 0xC2, 0xC1, 0xF8,
        0x02, 0x66, 0x89, 0x46, 0x32, 0x66, 0xC7, 0x46, 0x2C, 0x06, 0x00, 0x53, 0x89, 0xEA, 0x89,
        0xF0, 0xBB, 0xD8, 0x5E, 0x5C, 0x00, 0x89, 0x3D, 0x7C, 0x39, 0x5C, 0x00, 0xE8, 0xA7, 0x7F,
        0xFF, 0xFF, 0x8B, 0x3D, 0x7C, 0x39, 0x5C, 0x00, 0x5D, 0x5F, 0x5E, 0x59, 0xC3, 0xBD, 0x14,
        0x7A, 0x5C, 0x00, 0xEB, 0x81,
    ],
    &[
        0x51, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x44, 0x01, 0x00, 0x00, 0x89, 0x45, 0xE8, 0x89, 0x55,
        0xF4, 0x89, 0x5D, 0xEC, 0x8D, 0x95, 0xBC, 0xFE, 0xFF, 0xFF, 0x31, 0xC0, 0xE8, 0x90, 0xCE,
        0xFF, 0xFF, 0xBA, 0x5C, 0x00, 0x00, 0x00, 0x8D, 0x85, 0xBC, 0xFE, 0xFF, 0xFF, 0xE8, 0x80,
        0x52, 0x0F, 0x00, 0x40, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xE8, 0x50, 0x68, 0x3D, 0x35, 0x59,
        0x00, 0x8B, 0x45, 0xF8, 0x50, 0xE8, 0xCA, 0x2B, 0x0F, 0x00, 0x83, 0xC4, 0x0C, 0xBA, 0x44,
        0x35, 0x59, 0x00, 0x8D, 0x85, 0xBC, 0xFE, 0xFF, 0xFF, 0xE8, 0x4F, 0x2E, 0x0F, 0x00, 0x89,
        0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x75, 0x07, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x59, 0xC3,
        0x8B, 0x4D, 0xEC, 0x8B, 0x5D, 0xF4, 0x8B, 0x55, 0xE8, 0x8B, 0x45, 0xFC, 0xE8, 0x86, 0xFE,
        0xFF, 0xFF, 0x89, 0x45, 0xF0, 0x8B, 0x45, 0xFC, 0xE8, 0xDB, 0x2F, 0x0F, 0x00, 0x83, 0x7D,
        0xF0, 0x00, 0x75, 0x07, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x59, 0xC3, 0xB8, 0x01, 0x00, 0x00,
        0x00, 0x89, 0xEC, 0x5D, 0x59, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x8B, 0x80,
        0xB8, 0x05, 0x00, 0x00, 0x83, 0xF8, 0x01, 0x0F, 0x82, 0x7D, 0x00, 0x00, 0x00, 0x76, 0x12,
        0x83, 0xF8, 0x02, 0x74, 0x4C, 0x8B, 0x45, 0xF8, 0xC7, 0x80, 0xB8, 0x05, 0x00, 0x00, 0x01,
        0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0xF6, 0x80, 0xA8, 0x05, 0x00, 0x00, 0x01, 0x74, 0x14,
        0x8B, 0x45, 0xF8, 0xC7, 0x80, 0xB8, 0x05, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x31, 0xC0,
        0x89, 0xEC, 0x5D, 0x5A, 0xC3, 0xC7, 0x45, 0xFC, 0x08, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8,
        0x8B, 0x10, 0x8B, 0x45, 0xFC, 0xE8, 0x7C, 0x7E, 0x11, 0x00, 0x85, 0xC0, 0x74, 0x27, 0x31,
        0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0xC3, 0x8B, 0x45, 0xF8, 0xF6, 0x80, 0xA8, 0x05, 0x00, 0x00,
        0x01, 0x74, 0x07, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0xC3, 0x8B, 0x45, 0xF8, 0xC7, 0x80,
        0xB8, 0x05, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC,
        0x5D, 0x5A, 0xC3, 0x85, 0xC0, 0xEB, 0x86,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0x3D, 0xC4, 0x1C, 0x74, 0x00, 0xFF, 0x0F, 0x84,
        0x85, 0x00, 0x00, 0x00, 0xE8, 0x08, 0x01, 0x00, 0x00, 0xB9, 0x01, 0x00, 0x00, 0x00, 0xA3,
        0xC8, 0x1C, 0x74, 0x00, 0x31, 0xDB, 0x89, 0x0D, 0x68, 0x1D, 0x74, 0x00, 0x89, 0x1D, 0xCC,
        0x1C, 0x74, 0x00, 0x89, 0x1D, 0xD0, 0x1C, 0x74, 0x00, 0xE8, 0x65, 0x02, 0x00, 0x00, 0x8B,
        0x15, 0xC4, 0x1C, 0x74, 0x00, 0x89, 0xD0, 0xC1, 0xE0, 0x04, 0x01, 0xD0, 0xC1, 0xE0, 0x03,
        0x05, 0x88, 0x3E, 0x7C, 0x00, 0xBA, 0xE4, 0x8B, 0x59, 0x00, 0x83, 0xC0, 0x04, 0xE8, 0x03,
        0xC2, 0x08, 0x00, 0x85, 0xC0, 0x75, 0x2D, 0xA1, 0xC4, 0x1C, 0x74, 0x00, 0x8B, 0x04, 0xC5,
        0xD6, 0x1C, 0x74, 0x00, 0xC1, 0xF8, 0x10, 0xE8, 0xEB, 0xE7, 0xFA, 0xFF, 0xA1, 0xC4, 0x1C,
        0x74, 0x00, 0x8B, 0x04, 0xC5, 0xD2, 0x1C, 0x74, 0x00, 0xC1, 0xF8, 0x10, 0xE8, 0xD7, 0xE7,
        0xFA, 0xFF, 0x5D, 0x5A, 0x59, 0x5B, 0xC3, 0xB8, 0x10, 0x00, 0x00, 0x00, 0xE8, 0xC8, 0xE1,
        0xFA, 0xFF, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xE8,
        0x9D, 0x59, 0x63, 0x02, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x04, 0xC1, 0xE0, 0x02, 0x8B, 0x90,
        0x50, 0x19, 0x66, 0x00, 0x85, 0xD2, 0x74, 0x63, 0x8B, 0x02, 0x83, 0xF8, 0x08, 0x75, 0x5C,
        0xD9, 0x05, 0xA8, 0x0F, 0x66, 0x00, 0xD9, 0x05, 0xAC, 0x0F, 0x66, 0x00, 0xD9, 0x05, 0xB0,
        0x0F, 0x66, 0x00, 0xD9, 0x05, 0xB4, 0x0F, 0x66, 0x00, 0xA1, 0x98, 0x0F, 0x66, 0x00, 0xD9,
        0xCB, 0xD9, 0x1D, 0x50, 0x09, 0x5B, 0x00, 0xA3, 0xE0, 0x39, 0x5C, 0x00, 0xA1, 0x9C, 0x0F,
        0x66, 0x00, 0xD9, 0xC9, 0xD9, 0x1D, 0x54, 0x09, 0x5B, 0x00, 0xA3, 0xE4, 0x39, 0x5C, 0x00,
        0xA1, 0xA0, 0x0F, 0x66, 0x00, 0xD9, 0x1D, 0x98, 0x0F, 0x68, 0x00, 0xA3, 0xD8, 0x39, 0x5C,
        0x00, 0xA1, 0xA4, 0x0F, 0x66, 0x00, 0xD9, 0x1D, 0x9C, 0x0F, 0x68, 0x00, 0xA3, 0xDC, 0x39,
        0x5C, 0x00, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x04, 0x31, 0xC9, 0x89, 0x0C, 0x85, 0x70, 0x0F,
        0x66, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x8B, 0x55, 0x1C, 0x89, 0xD0, 0xC1,
        0xE0, 0x04, 0x01, 0xD0, 0xC1, 0xE0, 0x03, 0x05, 0x88, 0x3E, 0x7C, 0x00, 0x8B, 0x55, 0x20,
        0xC1, 0xE2, 0x03, 0x83, 0xC0, 0x48, 0x01, 0xD0, 0x89, 0x45, 0xF4, 0xD9, 0x05, 0x92, 0x5F,
        0x59, 0x00, 0xD9, 0x45, 0x14, 0xD8, 0xC9, 0xE8, 0xEF, 0x77, 0x0C, 0x00, 0xDB, 0x5D, 0xF8,
        0xD8, 0x4D, 0x18, 0xE8, 0xE4, 0x77, 0x0C, 0x00, 0xDB, 0x5D, 0xFC, 0x8B, 0x45, 0xF4, 0x8B,
        0x40, 0x04, 0x3B, 0x45, 0xF8, 0x74, 0x1F, 0x8B, 0x45, 0xF8, 0x8B, 0x55, 0xF4, 0x89, 0x42,
        0x04, 0x8B, 0x45, 0xF4, 0x8B, 0x48, 0x04, 0x8B, 0x55, 0x20, 0x8B, 0x45, 0x1C, 0xBB, 0x01,
        0x00, 0x00, 0x00, 0xE8, 0xEF, 0xEC, 0xFE, 0xFF, 0x8B, 0x45, 0xF4, 0x8B, 0x00, 0x3B, 0x45,
        0xFC, 0x74, 0x1A, 0x8B, 0x45, 0xFC, 0x8B, 0x55, 0xF4, 0x89, 0x02, 0x8B, 0x45, 0xF4, 0x8B,
        0x08, 0x8B, 0x55, 0x20, 0x8B, 0x45, 0x1C, 0x31, 0xDB, 0xE8, 0xCB, 0xEC, 0xFE, 0xFF, 0x89,
        0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC2, 0x10, 0x00,
    ],
    &[
        0x56, 0x57, 0x55, 0x89, 0x0D, 0x40, 0x5F, 0x5C, 0x00, 0x8B, 0x30, 0x8B, 0x3A, 0x01, 0xF7,
        0x83, 0xC0, 0x04, 0xD1, 0xEF, 0x83, 0xC2, 0x04, 0x81, 0xE7, 0x7F, 0x7F, 0x7F, 0x7F, 0x89,
        0x3D, 0x44, 0x5F, 0x5C, 0x00, 0x8B, 0x30, 0x8B, 0x3A, 0x01, 0xF7, 0x8B, 0x35, 0x44, 0x5F,
        0x5C, 0x00, 0xD1, 0xEF, 0x83, 0xC3, 0x08, 0x81, 0xE7, 0x7F, 0x7F, 0x7F, 0x7F, 0x89, 0xF1,
        0x89, 0x3D, 0x44, 0x5F, 0x5C, 0x00, 0x89, 0xFD, 0xC1, 0xE1, 0x08, 0x81, 0xE7, 0x7F, 0x7F,
        0x00, 0x00, 0xC1, 0xED, 0x08, 0x81, 0xE1, 0x00, 0x00, 0x00, 0x7F, 0x81, 0xE5, 0x00, 0x00,
        0x7F, 0x00, 0x09, 0xCF, 0x09, 0xEF, 0x83, 0xC0, 0x04, 0x01, 0xF7, 0x83, 0xC2, 0x04, 0xD1,
        0xEF, 0x81, 0xE6, 0x7F, 0x7F, 0x00, 0x7F, 0x89, 0xFD, 0x81, 0xE7, 0x7F, 0x7F, 0x7F, 0x00,
        0xC1, 0xED, 0x08, 0x09, 0xCF, 0x81, 0xE5, 0x00, 0x00, 0x7F, 0x00, 0x89, 0x7B, 0xFC, 0x09,
        0xEE, 0x8B, 0x0D, 0x40, 0x5F, 0x5C, 0x00, 0x89, 0x73, 0xF8, 0x49, 0x89, 0x0D, 0x40, 0x5F,
        0x5C, 0x00, 0x75, 0x89, 0x5D, 0x5F, 0x5E, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xA1, 0x74, 0xEE,
        0x87, 0x00, 0x83, 0xC0, 0x04, 0x83, 0xF8, 0x0E, 0x0F, 0x8D, 0x7B, 0x00, 0x00, 0x00, 0x8B,
        0x45, 0xF8, 0xE8, 0x8B, 0xE5, 0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x0A, 0x8B, 0x45, 0xF8, 0x31,
        0xD2, 0xE8, 0x9D, 0xE4, 0xFF, 0xFF, 0x8B, 0x4D, 0xF8, 0xBB, 0x31, 0x00, 0x00, 0x00, 0xBA,
        0x01, 0x00, 0x00, 0x00, 0x31, 0xC0, 0xE8, 0x39, 0xDC, 0xFF, 0xFF, 0xB9, 0x64, 0x00, 0x00,
        0x00, 0x31, 0xD2, 0xE8, 0xB5, 0x1B, 0x13, 0x00, 0xF7, 0xF1, 0x83, 0xFA, 0x32, 0x76, 0x3E,
        0x8B, 0x4D, 0xF8, 0xBB, 0x30, 0x00, 0x00, 0x00, 0xBA, 0x01, 0x00, 0x00, 0x00, 0x31, 0xC0,
        0xE8, 0x12, 0xDC, 0xFF, 0xFF, 0x8B, 0x45, 0xF8, 0xE8, 0x1A, 0x77, 0x00, 0x00, 0x89, 0x45,
        0xFC, 0x8B, 0x5D, 0xF8, 0x8D, 0x55, 0xFC, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xE8, 0x37, 0xE6,
        0xFF, 0xFF, 0x8B, 0x5D, 0xF8, 0xBA, 0x01, 0x00, 0x00, 0x00, 0x31, 0xC0, 0xE8, 0xC8, 0xD9,
        0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x52, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x20, 0x89, 0xF2, 0xA1, 0x24, 0xA2, 0x68,
        0x00, 0x89, 0x45, 0xFC, 0x31, 0xC9, 0x89, 0x4D, 0xF0, 0x89, 0x4D, 0xF4, 0x83, 0x7D, 0xFC,
        0x00, 0x0F, 0x84, 0x62, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0x8B, 0x00, 0x89, 0x45, 0xF8,
        0x8B, 0x45, 0xFC, 0x81, 0xB8, 0x80, 0x03, 0x00, 0x00, 0xFF, 0x00, 0x00, 0x00, 0x74, 0x43,
        0x8B, 0x45, 0xFC, 0xF6, 0x80, 0x78, 0x03, 0x00, 0x00, 0x10, 0x75, 0x37, 0x8B, 0x45, 0xFC,
        0xF6, 0x80, 0x78, 0x03, 0x00, 0x00, 0x08, 0x75, 0x2B, 0x8B, 0x45, 0xFC, 0xE8, 0xF4, 0xFC,
        0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0x8D, 0x7D, 0xE8, 0x8D, 0x75, 0xF0, 0xA5, 0xA5, 0x50, 0x8B,
        0x45, 0xEC, 0x50, 0x8B, 0x4D, 0xE8, 0x51, 0x8D, 0x75, 0xF0, 0xE8, 0x38, 0xFD, 0xFF, 0xFF,
        0xA1, 0x24, 0xA2, 0x68, 0x00, 0xEB, 0x03, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0xEB, 0x94,
        0x8D, 0x7D, 0xE0, 0x8D, 0x75, 0xF0, 0xA5, 0xA5, 0x8D, 0x75, 0xE0, 0x89, 0xD7, 0xA5, 0xA5,
        0x89, 0xD0, 0x89, 0xEC, 0x5D, 0x5F, 0x5A, 0x59, 0xC3,
    ],
];

/// (offset from function EA, absolute target) for all non-trampoline `call rel32`.
pub const R622GY_DIRECT_CALLS: [&[(u16, u32)]; 14] = [
    &[(0x46, 0x004A5700), (0x6C, 0x004A5850)],
    &[
        (0x20, 0x00413E80),
        (0x2E, 0x00413DA0),
        (0x67, 0x00413550),
        (0x76, 0x00413330),
        (0x83, 0x00413DA0),
        (0x8F, 0x00413330),
    ],
    &[
        (0x1C, 0x00481880),
        (0x49, 0x0042E0F0),
        (0x6C, 0x004801D0),
        (0x7C, 0x00480BB0),
        (0x8C, 0x00480C70),
    ],
    &[(0x12, 0x00488370), (0x3B, 0x0048A8A0), (0x86, 0x0048A740)],
    &[],
    &[(0x84, 0x00557390)],
    &[
        (0x1B, 0x00450120),
        (0x2B, 0x00548520),
        (0x41, 0x00545E80),
        (0x54, 0x00546118),
        (0x75, 0x00453170),
        (0x80, 0x005462D0),
    ],
    &[(0x5F, 0x005191E0)],
    &[
        (0x13, 0x004C0290),
        (0x36, 0x004C0410),
        (0x58, 0x0054C3D0),
        (0x70, 0x0046E9D0),
        (0x84, 0x0046E9D0),
        (0x93, 0x0046E3D0),
    ],
    &[],
    &[
        (0x34, 0x00546C28),
        (0x3F, 0x00546C28),
        (0x6C, 0x0046E160),
        (0x90, 0x0046E160),
    ],
    &[],
    &[
        (0x20, 0x00413E80),
        (0x2E, 0x00413DA0),
        (0x42, 0x00413550),
        (0x4E, 0x005474D8),
        (0x69, 0x00413550),
        (0x71, 0x0041D060),
        (0x84, 0x00413F90),
        (0x93, 0x00413330),
    ],
    &[(0x57, 0x004720B0), (0x73, 0x00472110)],
];

/// `sub_43A650` code is 7/7 identical after masking the rel32 at +0x0F..+0x12.
pub const R622GY_43A650_PIN_SHA256: [&str; 7] = [
    "a975826d6a466da673f124c6277a2acab6232ce05c4358059b646b4617e0dce9",
    "61cbc3599eac7ac8cb217acc6c1a74890aca9c97db1a7cd810b37147ee57e746",
    "6cf91c7ae42c0ace256c668584a2012ff8129b2b8bcafd01d490de0f664a61d0",
    "b47367a2df6b70f2234c3e895ccea532b931f839fc13150dc7fb8d8f6649f2aa",
    "ecd7327d7b18715ee55444ccf9058aad770c1d63b524f1e890edcf31d2f6e451",
    "10d068529c055f62ba5b5b7a932efd051fa639155df45e3fa9e29806090835b4",
    "4b565ab57795a7facaaa3bb9cfaa682ad72b54091f1588abf3158e717de5349d",
];
pub const R622GY_43A650_CALL_OFF: u16 = 0x0E;
pub const R622GY_43A650_CALL_REL32: [[u8; 4]; 7] = [
    [0x9D, 0x59, 0x63, 0x02],
    [0x9D, 0x59, 0x95, 0x06],
    [0x9D, 0x59, 0x78, 0x0B],
    [0x9D, 0x59, 0x52, 0x07],
    [0x9D, 0x59, 0x77, 0x0B],
    [0x9D, 0x59, 0xC5, 0x06],
    [0x9D, 0x59, 0x9F, 0x06],
];
pub const R622GY_43A650_TRAMPOLINE: [u32; 7] = [
    0x02A70000, 0x06D90000, 0x0BBC0000, 0x07960000, 0x0BBB0000, 0x07090000, 0x06E30000,
];
pub const R622GY_43A650_TRAMPOLINE_CALL_OFF: u16 = 0x11;
pub const R622GY_43A650_TRAMPOLINE_REL32: [[u8; 4]; 7] = [
    [0x6A, 0x9F, 0xAC, 0xFD],
    [0x6A, 0x9F, 0x7A, 0xF9],
    [0x6A, 0x9F, 0x97, 0xF4],
    [0x6A, 0x9F, 0xBD, 0xF8],
    [0x6A, 0x9F, 0x98, 0xF4],
    [0x6A, 0x9F, 0x4A, 0xF9],
    [0x6A, 0x9F, 0x70, 0xF9],
];
pub const R622GY_43A650_ORIGINAL_TARGET: u32 = 0x00539F80;
pub const R622GY_43A650_TRAMPOLINE_HEAD: [u8; 7] = [0x9C, 0x60, 0xFF, 0x74, 0x24, 0x1C, 0xE8];
pub const R622GY_43A650_TRAMPOLINE_TAIL: [u8; 5] = [0x9D, 0x83, 0xC4, 0x04, 0xC3];
pub const R622GY_43A650_MASKED_SHA256: [&str; 7] = [
    "349ba61d8803332ac4323affc7bcd7bd1087a0da4e1ea82a3c16d5118fd7f5f8",
    "349ba61d8803332ac4323affc7bcd7bd1087a0da4e1ea82a3c16d5118fd7f5f8",
    "349ba61d8803332ac4323affc7bcd7bd1087a0da4e1ea82a3c16d5118fd7f5f8",
    "349ba61d8803332ac4323affc7bcd7bd1087a0da4e1ea82a3c16d5118fd7f5f8",
    "349ba61d8803332ac4323affc7bcd7bd1087a0da4e1ea82a3c16d5118fd7f5f8",
    "349ba61d8803332ac4323affc7bcd7bd1087a0da4e1ea82a3c16d5118fd7f5f8",
    "349ba61d8803332ac4323affc7bcd7bd1087a0da4e1ea82a3c16d5118fd7f5f8",
];

pub const R622GY_4A4D10_MODE_VA: u32 = 0x007C4C9C;
pub const R622GY_4A4D10_MODE: [u32; 7] = [0; 7];
pub const R622GY_4A4D10_COUNT_VA: u32 = 0x00741404;
pub const R622GY_4A4D10_COUNT: [u32; 7] = [0; 7];
pub const R622GY_4A4D10_COUNT_TAIL: [u32; 3] = [0; 3];
pub const R622GY_4A4D10_TABLE: [u32; 24] = [
    12, 6, 4, 0, 0, 0, 0, 0, 14, 8, 6, 0, 0, 0, 0, 0, 16, 12, 9, 0, 0, 0, 0, 0,
];

pub const R622GY_87EE74: [u32; 7] = [0; 7];

pub const R622GY_414F00_LIMIT: i32 = 14;
pub const R622GY_414F00_BIAS: i32 = 3;
pub const R622GY_414F00_CTX_OFF: u16 = 0x5B0;
pub const R622GY_414F00_FLAG_OFF: u16 = 0x1F8;
pub const R622GY_414F00_STATE_OFF: u16 = 0x2AC;
pub const R622GY_414F00_STATE4: u32 = 4;
pub const R622GY_414F00_CODE_A: u32 = 45;
pub const R622GY_414F00_CODE_B: u32 = 46;

pub const R622GY_481D80_5B761C: [i32; 7] = [-1; 7];
pub const R622GY_481D80_5B7614: [i32; 7] = [0; 7];
pub const R622GY_481D80_726CF0: [i32; 7] = [5; 7];
pub const R622GY_481D80_726C20: [u32; 7] = [1; 7];
pub const R622GY_481D80_726C24: [u32; 7] = [0x0072B6A4; 7];
pub const R622GY_481D80_726C50: [u32; 16] = [
    0x42FF0000, 0x43610000, 0x43B04000, 0x43CF8000, 0x00000001, 0x00000002, 0x00000003, 0x00000004,
    0x00000005, 0x00000006, 0x00000011, 0x00000009, 0x0000000B, 0x0000000A, 0x0000000C, 0x0000000D,
];
pub const R622GY_481D80_726C50_F32: [f32; 4] = [127.5, 225.0, 352.5, 415.0];

pub const R622GY_48AA60_OFF_60: u16 = 0x60;
pub const R622GY_48AA60_OFF_62: u16 = 0x62;
pub const R622GY_48AA60_OFF_64: u16 = 0x64;

pub const R622GY_554FF0_IN: [u32; 16] = [
    0x42FF0000, 0x43610000, 0x43B04000, 0x43CF8000, 0x00000001, 0x00000002, 0x00000003, 0x00000004,
    0x00000005, 0x00000006, 0x00000011, 0x00000009, 0x0000000B, 0x0000000A, 0x0000000C, 0x0000000D,
];
pub const R622GY_554FF0_OUT: [u32; 16] = [
    0x4200F800, 0x43006000, 0x4300AA00, 0x4300CC00, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000001, 0x00000001, 0x00000002, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000002,
];
pub const R622GY_554FF0_CALLER_COUNT: u32 = 16;
pub const R622GY_554FF0_CALLER_COUNT_BYTES: [u8; 5] = [0xBB, 0x10, 0x00, 0x00, 0x00];

pub const R622GY_55F360_5C397C: [i32; 7] = [128; 7];
pub const R622GY_55F360_TABLE0: [u32; 8] = [
    0x00000005, 0x00576870, 0x00576A50, 0x00576AA0, 0x00576AD0, 0x00576B30, 0x00000001, 0x00000000,
];
pub const R622GY_55F360_TABLE1: [u32; 8] = [
    0x00000000, 0x00577360, 0x005776B0, 0x00577770, 0x005777B0, 0x00577840, 0x00577BE0, 0x00577BE0,
];
pub const R622GY_55F360_DISPATCH: [u32; 16] = [
    0x0055F130, 0x0055F2A0, 0x0055F2C0, 0x0055F300, 0x0055F2B0, 0x0055F310, 0x0055F340, 0x00000000,
    0x0055F430, 0x0055F4C0, 0x0055F4E0, 0x0055F510, 0x0055F520, 0x0055F530, 0x0055F560, 0x00000000,
];
pub const R622GY_55F360_WORD_2C: u16 = 0x2C;
pub const R622GY_55F360_WORD_2E: u16 = 0x2E;
pub const R622GY_55F360_WORD_30: u16 = 0x30;
pub const R622GY_55F360_WORD_32: u16 = 0x32;
pub const R622GY_55F360_DIV_A: i32 = 16;
pub const R622GY_55F360_DIV_B: i32 = 4;
pub const R622GY_55F360_FIELD_2C: u16 = 6;

pub const R622GY_453270_FMT: &[u8] = b"%d.tmp\0";
pub const R622GY_453270_MODE: &[u8] = b"wb\0";
pub const R622GY_453270_BUF_LEN: u32 = 0x12C;
pub const R622GY_453270_FRAME_LEN: u32 = 0x144;
pub const R622GY_453270_DELIM: u8 = 0x5C;

pub const R622GY_401300_STATE_OFF: u16 = 0x5B8;
pub const R622GY_401300_FLAG_OFF: u16 = 0x5A8;
pub const R622GY_401300_PROBE_ARG: u32 = 8;

pub const R622GY_4C0170_INDEX: [i32; 7] = [-1; 7];
pub const R622GY_4C0170_741CC8: [i32; 7] = [0; 7];
pub const R622GY_4C0170_741D68: [i32; 7] = [0; 7];
pub const R622GY_4C0170_741CCC: [i32; 7] = [0; 7];
pub const R622GY_4C0170_741CD0: [u32; 4] = [0, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF];
pub const R622GY_4C0170_741CD2: [u32; 4] = [0xFFFF0000, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF];
pub const R622GY_4C0170_741CD6: [u32; 4] = [0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF];
pub const R622GY_4C0170_NEEDLE: &[u8] = b"Microsoft\0";
pub const R622GY_4C0170_ENTRY0_NAME: &[u8] = b"Wireless Link \0";
pub const R622GY_4C0170_ENTRY0_HEAD: u32 = 1;
pub const R622GY_4C0170_STRIDE: u32 = 136;

pub const R622GY_43A650_TABLE: [[u32; 3]; 7] = [
    [0x0065B030, 0x00000000, 0x00000000],
    [0x0065B030, 0x00000000, 0x00000000],
    [0x0065B030, 0x00000000, 0x00000000],
    [0x0065B030, 0x00000000, 0x00000000],
    [0x0065B030, 0x00000000, 0x00000000],
    [0x00000000, 0x00000000, 0x00000000],
    [0x0065B030, 0x00000000, 0x0065F1D0],
];
pub const R622GY_43A650_OBJ_HEADS_VA: [u32; 2] = [0x0065B030, 0x0065F1D0];
pub const R622GY_43A650_OBJ_HEADS: [u32; 2] = [0x00000002, 0x00000017];
pub const R622GY_43A650_SRC_DWORDS: [u32; 8] = [0; 8];
pub const R622GY_43A650_TARGET_BITS: [[u32; 8]; 7] = [
    [
        0x44B4DA6E, 0xC4B4DA6E, 0x44F00000, 0x447F0000, 0x000005B4, 0xFFFFFB76, 0x00000780,
        0x000003FC,
    ],
    [
        0x44B4DA6E, 0xC4B4DA6E, 0x44F00000, 0x447F0000, 0x000005B4, 0xFFFFFB76, 0x00000780,
        0x000003FC,
    ],
    [
        0xC3A2F4D0, 0xC3A2F4D0, 0x44E29000, 0x42D00000, 0x00000148, 0xFFFFFEDE, 0x00000714,
        0x00000068,
    ],
    [
        0x44B4DA6E, 0xC4B4DA6E, 0x44F00000, 0x447F0000, 0x000005B4, 0xFFFFFB76, 0x00000780,
        0x000003FC,
    ],
    [
        0x44B4DA6E, 0xC4B4DA6E, 0x44F00000, 0x447F0000, 0x000005B4, 0xFFFFFB76, 0x00000780,
        0x000003FC,
    ],
    [
        0x440A906F, 0xC40A906F, 0x43A00000, 0x43700000, 0x0000022C, 0xFFFFFDE3, 0x00000140,
        0x000000F0,
    ],
    [
        0x44B4DA6E, 0xC4B4DA6E, 0x44F00000, 0x447F0000, 0x000005B4, 0xFFFFFB76, 0x00000780,
        0x000003FC,
    ],
];
pub const R622GY_43A650_660F70: [u32; 16] = [0; 16];

pub const R622GY_47F400_SCALE_BITS: u32 = 0x42C80000;
pub const R622GY_47F400_SCALE: f32 = 100.0;
pub const R622GY_47F400_BASE: u32 = 0x007C3E88;
pub const R622GY_47F400_STRIDE_DWORDS: u32 = 34;
pub const R622GY_47F400_SLOT_BIAS: u32 = 18;
pub const R622GY_47F400_SLOT_STEP: u32 = 2;
pub const R622GY_47F400_72672C: [i32; 7] = [0; 7];
pub const R622GY_47F400_7C3E88: [u32; 34] = [
    0x00000001, 0x65726957, 0x7373656C, 0x6E694C20, 0x0000206B, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x0000FFFF, 0x00000000,
    0x0000003F, 0x0000004B, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000,
];

pub const R622GY_5609DE_IN_A: [u32; 4] = [0x42FF0000, 0x43610000, 0x43B04000, 0x43CF8000];
pub const R622GY_5609DE_IN_B: [u32; 4] = [0x0000000C, 0x00000006, 0x00000004, 0x00000000];
pub const R622GY_5609DE_OUT: [u32; 6] = [
    0x21500006, 0x7F500004, 0x21280003, 0x30281002, 0x213C2002, 0x583C3001,
];
pub const R622GY_5609DE_IN_A2: [u32; 4] = [0x00000001, 0x65726957, 0x7373656C, 0x6E694C20];
pub const R622GY_5609DE_IN_B2: [u32; 4] = [0x742E6425, 0x7700706D, 0x25000062, 0x6D742E64];
pub const R622GY_5609DE_OUT2: [u32; 6] = [
    0x3A283213, 0x17424F3A, 0x6E536C62, 0x39424F64, 0x4C423267, 0x39533754,
];

pub const R622GY_4158D0_LIMIT: i32 = 14;
pub const R622GY_4158D0_BIAS: i32 = 4;
pub const R622GY_4158D0_CODE_A: u32 = 49;
pub const R622GY_4158D0_CODE_B: u32 = 48;
pub const R622GY_4158D0_DIVISOR: u32 = 100;
pub const R622GY_4158D0_THRESHOLD: u32 = 50;

pub const R622GY_472360_HEADS: [u32; 7] = [
    0x052EF880, 0x0295F880, 0x02A0F880, 0x0297F880, 0x0295F880, 0x0295F880, 0x028DF880,
];
pub const R622GY_472360_NODES: [u8; 7] = [23; 7];
pub const R622GY_472360_STATUS_OFF: u16 = 0x380;
pub const R622GY_472360_FLAGS_OFF: u16 = 0x378;
pub const R622GY_472360_MARK: u8 = 255;
pub const R622GY_472360_FLAG_MASK: u8 = 0x18;
pub const R622GY_472360_NAME_OFF: u16 = 16;
pub const R622GY_472360_STATUS: [u8; 23] = [
    1, 3, 2, 1, 2, 2, 1, 1, 2, 0, 1, 0, 0, 3, 2, 1, 1, 2, 2, 1, 0, 1, 255,
];
pub const R622GY_472360_FLAGS: [u8; 23] = [
    0x02, 0x02, 0x03, 0x03, 0x02, 0x02, 0xA2, 0xA2, 0x02, 0x01, 0x02, 0x02, 0x22, 0x22, 0x02, 0x02,
    0x12, 0x13, 0x12, 0x13, 0x11, 0x12, 0x20,
];
pub const R622GY_472360_NAMES: [&str; 23] = [
    "BMW M5",
    "BMW Z3",
    "Bonus Chevrolet Camaro",
    "Bonus Porsche",
    "Chevrolet Camaro",
    "Chevrolet Corvette",
    "Ferrari 550 Maranello",
    "Ferrari F50",
    "Jaguar XKR",
    "La Niña",
    "Lamborghini Diablo SV",
    "McLaren F1 GTR",
    "Mercedes CLK-GTR",
    "Mercedes SLK 230",
    "Pontiac Firebird",
    "Porsche 911 Turbo",
    "Pursuit BMW M5",
    "Pursuit Camaro",
    "Pursuit Corvette",
    "Pursuit Diablo SV",
    "Pursuit La Niña",
    "Pursuit Porsche 911 Turbo",
    "Knockout",
];

#[cfg(test)]
mod tests {
    use super::*;

    fn r622gy_fnv64(data: &[u8]) -> u64 {
        let mut h: u64 = 0xCBF2_9CE4_8422_2325;
        for &b in data {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    fn r622gy_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
        let end = off.checked_add(5)?;
        if code.get(off..end)?.first() != Some(&0xE8) {
            return None;
        }
        let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
        Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
    }

    fn r622gy_find(code: &[u8], pat: &[u8]) -> usize {
        code.windows(pat.len())
            .position(|w| w == pat)
            .unwrap_or_else(|| panic!("pattern {:02X?} not found", pat))
    }

    #[test]
    fn r622gy_dump_code_table_13_of_14_and_43a650_trampoline() {
        assert_eq!(R622GY_DUMPS.len(), 7);
        assert_eq!(R622GY_NAMES.len(), 14);
        assert_eq!(R622GY_EAS.len(), 14);
        assert_eq!(R622GY_SIZES.len(), 14);
        assert_eq!(R622GY_CODE_SHA256.len(), 14);
        assert_eq!(R622GY_CODE_FNV64.len(), 14);
        assert_eq!(R622GY_CODE.len(), 14);
        assert_eq!(R622GY_DIRECT_CALLS.len(), 14);
        assert_eq!(R622GY_EAS[0], 0x004A_4D10);
        assert_eq!(R622GY_EAS[13], 0x0047_2360);
        assert_eq!(R622GY_SIZES[0], 154);
        assert_eq!(R622GY_SIZES[13], 159);
        assert_eq!(R622GY_SIZES.iter().map(|&s| s as u32).sum::<u32>(), 2191);
        assert_eq!(R622GY_SIZES.iter().filter(|&&s| s == 155).count(), 5);
        assert_eq!(R622GY_SIZES.iter().filter(|&&s| s == 158).count(), 3);
        assert_eq!(R622GY_SIZES.iter().filter(|&&s| s == 159).count(), 2);
        assert_eq!(R622GY_PIN_SAME.iter().filter(|&&b| b).count(), 13);
        assert!(!R622GY_PIN_SAME[9]);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R622GY_CODE[i].len(),
                R622GY_SIZES[i] as usize,
                "{}",
                R622GY_NAMES[i]
            );
            assert_eq!(
                r622gy_fnv64(R622GY_CODE[i]),
                R622GY_CODE_FNV64[i],
                "{}",
                R622GY_NAMES[i]
            );
            assert_eq!(R622GY_CODE_SHA256[i].len(), 64);
            for &(off, target) in R622GY_DIRECT_CALLS[i] {
                assert_eq!(
                    r622gy_call_target(R622GY_CODE[i], R622GY_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R622GY_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 44);
        assert_eq!(
            R622GY_CODE_SHA256[0],
            "05cd528b7fb3d1a7beef7674f6a2f82893c3e3b982c156bf75bc59cf81de52ff"
        );
        assert_eq!(R622GY_CODE_FNV64[0], 0xC9B4_FBC2_0C13_8AB1);
        assert_eq!(
            R622GY_CODE_SHA256[13],
            "a98d49391ab040f2099f117968a89346ff333562e0f682ded248b199ea5dcafc"
        );
        assert_eq!(R622GY_CODE_FNV64[13], 0x0D14_D93E_0109_891F);

        // sub_43A650: the only varying bytes are the call rel32 at +0x0F..+0x12.
        assert_eq!(R622GY_43A650_PIN_SHA256.len(), 7);
        assert_eq!(
            R622GY_43A650_PIN_SHA256[0],
            "a975826d6a466da673f124c6277a2acab6232ce05c4358059b646b4617e0dce9"
        );
        assert_eq!(
            R622GY_43A650_PIN_SHA256[6],
            "4b565ab57795a7facaaa3bb9cfaa682ad72b54091f1588abf3158e717de5349d"
        );
        assert_eq!(
            R622GY_43A650_MASKED_SHA256,
            ["349ba61d8803332ac4323affc7bcd7bd1087a0da4e1ea82a3c16d5118fd7f5f8"; 7]
        );
        assert_eq!(
            R622GY_43A650_TRAMPOLINE,
            [
                0x02A7_0000,
                0x06D9_0000,
                0x0BBC_0000,
                0x0796_0000,
                0x0BBB_0000,
                0x0709_0000,
                0x06E3_0000
            ]
        );
        assert_eq!(
            R622GY_43A650_TRAMPOLINE_HEAD,
            [0x9C, 0x60, 0xFF, 0x74, 0x24, 0x1C, 0xE8]
        );
        assert_eq!(
            R622GY_43A650_TRAMPOLINE_TAIL,
            [0x9D, 0x83, 0xC4, 0x04, 0xC3]
        );
        assert_eq!(R622GY_43A650_CALL_OFF, 0x0E);
        assert_eq!(R622GY_43A650_TRAMPOLINE_CALL_OFF, 0x11);
        for i in 0..7 {
            let rel = i32::from_le_bytes(R622GY_43A650_CALL_REL32[i]);
            assert_eq!(
                (0x0043_A650u32 + R622GY_43A650_CALL_OFF as u32 + 5).wrapping_add(rel as u32),
                R622GY_43A650_TRAMPOLINE[i]
            );
            let trel = i32::from_le_bytes(R622GY_43A650_TRAMPOLINE_REL32[i]);
            assert_eq!(
                R622GY_43A650_TRAMPOLINE[i]
                    .wrapping_add(R622GY_43A650_TRAMPOLINE_CALL_OFF as u32 + 5)
                    .wrapping_add(trel as u32),
                R622GY_43A650_ORIGINAL_TARGET
            );
        }
    }

    #[test]
    fn r622gy_4a4d10_lookup_writes_selected_row_and_returns_count() {
        assert_eq!(R622GY_4A4D10_MODE_VA, 0x007C_4C9C);
        assert_eq!(R622GY_4A4D10_COUNT_VA, 0x0074_1404);
        assert_eq!(R622GY_4A4D10_MODE, [0; 7]);
        assert_eq!(R622GY_4A4D10_COUNT, [0; 7]);
        assert_eq!(R622GY_4A4D10_COUNT_TAIL, [0; 3]);
        assert_eq!(
            R622GY_4A4D10_TABLE,
            [12, 6, 4, 0, 0, 0, 0, 0, 14, 8, 6, 0, 0, 0, 0, 0, 16, 12, 9, 0, 0, 0, 0, 0]
        );

        fn lookup(
            mode: u32,
            count: usize,
            target: u32,
            list: &[u32],
            table: &[u32; 24],
        ) -> Option<u32> {
            let row = if mode == 1 || mode == 2 { mode } else { 0 } as usize;
            for i in 0..count {
                if list[i] == target {
                    return Some(table[8 * row + i]);
                }
            }
            None
        }
        let list = [0x100u32, 0x200, 0x300, 0x400, 0x500];
        assert_eq!(lookup(0, 5, 0x300, &list, &R622GY_4A4D10_TABLE), Some(4));
        assert_eq!(lookup(1, 5, 0x300, &list, &R622GY_4A4D10_TABLE), Some(6));
        assert_eq!(lookup(2, 5, 0x300, &list, &R622GY_4A4D10_TABLE), Some(9));
        assert_eq!(lookup(3, 5, 0x300, &list, &R622GY_4A4D10_TABLE), Some(4));
        assert_eq!(lookup(0, 5, 0x999, &list, &R622GY_4A4D10_TABLE), None);
        // dump snapshot: count==0 so the loop body never runs and 0 is returned.
        assert_eq!(
            lookup(
                R622GY_4A4D10_MODE[0],
                R622GY_4A4D10_COUNT[0] as usize,
                0x100,
                &list,
                &R622GY_4A4D10_TABLE
            ),
            None
        );

        let c = R622GY_CODE[0];
        assert_eq!(r622gy_find(c, &[0x83, 0xFB, 0x02]), 0x24);
        assert_eq!(r622gy_find(c, &[0x83, 0xFB, 0x01]), 0x29);
        assert_eq!(r622gy_find(c, &[0x3B, 0x05, 0x04, 0x14, 0x74, 0x00]), 0x5B);
        assert_eq!(r622gy_find(c, &[0xC1, 0xE0, 0x05]), 0x81);
        assert_eq!(r622gy_find(c, &[0xC8, 0x88, 0x5B, 0x00]), 0x8A);
        assert_eq!(R622GY_DIRECT_CALLS[0][0], (0x46, 0x004A_5700));
        assert_eq!(R622GY_DIRECT_CALLS[0][1], (0x6C, 0x004A_5850));
    }

    #[test]
    fn r622gy_414f00_timer_gate_selects_45_or_46_and_toggles() {
        assert_eq!(R622GY_87EE74, [0; 7]);
        assert_eq!(R622GY_414F00_LIMIT, 14);
        assert_eq!(R622GY_414F00_BIAS, 3);
        assert_eq!(R622GY_414F00_CTX_OFF, 0x5B0);
        assert_eq!(R622GY_414F00_FLAG_OFF, 0x1F8);
        assert_eq!(R622GY_414F00_STATE_OFF, 0x2AC);
        assert_eq!(R622GY_414F00_STATE4, 4);
        assert_eq!(R622GY_414F00_CODE_A, 45);
        assert_eq!(R622GY_414F00_CODE_B, 46);

        fn run(timer: i32, flag: u8, state: u32) -> Option<u32> {
            if timer + R622GY_414F00_BIAS >= R622GY_414F00_LIMIT {
                return None;
            }
            Some(if flag & 1 != 0 && state == R622GY_414F00_STATE4 {
                R622GY_414F00_CODE_B
            } else {
                R622GY_414F00_CODE_A
            })
        }
        assert_eq!(run(0, 1, 4), Some(46));
        assert_eq!(run(0, 1, 3), Some(45));
        assert_eq!(run(0, 2, 4), Some(45));
        assert_eq!(run(10, 1, 4), Some(46)); // 13 < 14
        assert_eq!(run(11, 1, 4), None); // 14 is not < 14
        assert_eq!(run(-100, 0, 0), Some(45));
        // dump 0x87EE74==0 so the snapshot is inside the active window.
        assert_eq!(
            run(R622GY_87EE74[0] as i32, 1, 4),
            Some(R622GY_414F00_CODE_B)
        );

        let c = R622GY_CODE[1];
        assert_eq!(r622gy_find(c, &[0x83, 0xC0, 0x03]), 0x11);
        assert_eq!(r622gy_find(c, &[0x83, 0xF8, 0x0E]), 0x14);
        assert_eq!(r622gy_find(c, &[0x8B, 0x80, 0xB0, 0x05, 0x00, 0x00]), 0x36);
        assert_eq!(
            r622gy_find(c, &[0xF6, 0x80, 0xF8, 0x01, 0x00, 0x00, 0x01]),
            0x3C
        );
        assert_eq!(
            r622gy_find(c, &[0x83, 0xB8, 0xAC, 0x02, 0x00, 0x00, 0x04]),
            0x45
        );
        assert_eq!(r622gy_find(c, &[0xBB, 0x2E, 0x00, 0x00, 0x00]), 0x51);
        assert_eq!(r622gy_find(c, &[0xBB, 0x2D, 0x00, 0x00, 0x00]), 0x5B);
    }

    #[test]
    fn r622gy_481d80_index_gate_and_viewport_state() {
        assert_eq!(R622GY_481D80_5B761C, [-1; 7]);
        assert_eq!(R622GY_481D80_5B7614, [0; 7]);
        assert_eq!(R622GY_481D80_726CF0, [5; 7]);
        assert_eq!(R622GY_481D80_726C20, [1; 7]);
        assert_eq!(R622GY_481D80_726C24, [0x0072_B6A4; 7]);
        assert_eq!(
            R622GY_481D80_726C50[..4],
            [0x42FF_0000, 0x4361_0000, 0x43B0_4000, 0x43CF_8000]
        );
        for i in 0..4 {
            assert_eq!(
                R622GY_481D80_726C50[i],
                R622GY_481D80_726C50_F32[i].to_bits()
            );
        }
        assert_eq!(R622GY_481D80_726C50_F32, [127.5, 225.0, 352.5, 415.0]);
        assert_eq!(
            R622GY_481D80_726C50[4..16],
            [1, 2, 3, 4, 5, 6, 17, 9, 11, 10, 12, 13]
        );

        fn gate(v4: i32, limit: i32, old: i32) -> (i32, bool) {
            if v4 < 0 || v4 >= limit {
                (-1, false)
            } else {
                (v4, old != v4)
            }
        }
        assert_eq!(gate(-1, 5, 0), (-1, false));
        assert_eq!(gate(0, 5, 0), (0, false));
        assert_eq!(gate(4, 5, 0), (4, true));
        assert_eq!(gate(5, 5, 0), (-1, false));
        assert_eq!(gate(0, 0, 0), (-1, false));

        let c = R622GY_CODE[2];
        assert_eq!(r622gy_find(c, &[0xBA, 0xFF, 0xFF, 0xFF, 0xFF]), 0x09);
        assert_eq!(r622gy_find(c, &[0x89, 0x15, 0x1C, 0x76, 0x5B, 0x00]), 0x16);
        assert_eq!(r622gy_find(c, &[0x3B, 0x05, 0xF0, 0x6C, 0x72, 0x00]), 0x2D);
        assert_eq!(r622gy_find(c, &[0xA1, 0x14, 0x76, 0x5B, 0x00]), 0x35);
        assert_eq!(r622gy_find(c, &[0xBA, 0x7F, 0x00, 0x00, 0x00]), 0x3F);
        assert_eq!(r622gy_find(c, &[0xB8, 0x24, 0x00, 0x00, 0x00]), 0x44);
    }

    #[test]
    fn r622gy_48aa60_decrements_and_clamps_two_counters() {
        assert_eq!(R622GY_48AA60_OFF_60, 0x60);
        assert_eq!(R622GY_48AA60_OFF_62, 0x62);
        assert_eq!(R622GY_48AA60_OFF_64, 0x64);

        fn step(nonzero: bool, a3: i32, mut w62: u16, mut w64: u16) -> (u16, u16, bool) {
            if nonzero {
                w64 = w64.wrapping_sub(1);
                if (w64 as i16) < 0 {
                    w64 = 0;
                }
                if (w64 as i16) < (w62 as i16) {
                    w62 = w64;
                }
            } else {
                w62 = w62.wrapping_sub(1);
                if (w62 as i16) < 0 {
                    w62 = 0;
                }
            }
            (w62, w64, a3 == 0)
        }
        assert_eq!(step(true, 1, 10, 5), (4, 4, false));
        assert_eq!(step(true, 0, 10, 0), (0, 0, true));
        assert_eq!(step(true, 0, 10, 10), (9, 9, true));
        assert_eq!(step(true, 0, 0, 3), (0, 2, true));
        assert_eq!(step(false, 1, 0, 7), (0, 7, false));
        assert_eq!(step(false, 0, 5, 7), (4, 7, true));
        assert_eq!(step(false, 0, 0x8000, 7), (0x7FFF, 7, true));
        // a3!=0 skips sub_48A740, a3==0 calls it; a2 is always returned.
        assert!(!step(true, 1, 3, 3).2);
        assert!(step(true, 0, 3, 3).2);

        let c = R622GY_CODE[3];
        assert_eq!(r622gy_find(c, &[0x66, 0xFF, 0x48, 0x62]), 0x1E);
        assert_eq!(r622gy_find(c, &[0x66, 0xFF, 0x48, 0x64]), 0x45);
        assert_eq!(r622gy_find(c, &[0x66, 0x8B, 0x50, 0x64]), 0x62);
        assert_eq!(r622gy_find(c, &[0x66, 0x3B, 0x50, 0x62]), 0x69);
        assert_eq!(r622gy_find(c, &[0x7D, 0x0E]), 0x6D);
        assert_eq!(R622GY_DIRECT_CALLS[3][2], (0x86, 0x0048_A740));
    }

    #[test]
    fn r622gy_554ff0_argb8888_to_argb1555_rounding() {
        assert_eq!(R622GY_554FF0_CALLER_COUNT, 16);
        assert_eq!(
            R622GY_554FF0_CALLER_COUNT_BYTES,
            [0xBB, 0x10, 0x00, 0x00, 0x00]
        );
        fn convert(src: &[u32], count: i32) -> Vec<u32> {
            let mut out = Vec::new();
            if count <= 0 {
                return out;
            }
            for &v in src.iter().take(count as usize) {
                let r = (31 * (v & 0xFF) + 128) / 255;
                let g = (63 * ((v >> 8) & 0xFF) + 128) / 255;
                let b = (31 * ((v >> 16) & 0xFF) + 128) / 255;
                out.push((v & 0xFF00_0000) | r | (g << 5) | (b << 11));
            }
            out
        }
        assert_eq!(convert(&R622GY_554FF0_IN, 16), R622GY_554FF0_OUT);
        assert_eq!(convert(&R622GY_554FF0_IN, 4), R622GY_554FF0_OUT[..4]);
        assert_eq!(convert(&R622GY_554FF0_IN, 0), Vec::<u32>::new());
        assert_eq!(convert(&R622GY_554FF0_IN, -3), Vec::<u32>::new());
        assert_eq!(convert(&[0xFFFF_FFFF], 1), vec![0xFF00_FFFF]);
        assert_eq!(convert(&[0xFF00_0000], 1), vec![0xFF00_0000]);
        assert_eq!(convert(&[0x0000_0000], 1), vec![0x0000_0000]);
        assert_eq!(convert(&[0x0000_0001], 1), vec![0]);
        assert_eq!(convert(&[0x0000_0008], 1), vec![1]);
        assert_eq!(convert(&[0x0000_0100], 1), vec![0]);
        assert_eq!(convert(&[0x0000_0800], 1), vec![0x40]);
        assert_eq!(convert(&[0x0008_0000], 1), vec![0x800]);
        assert_eq!(convert(&[0x80FF_8040], 1), vec![0x8000_FC08]);

        let c = R622GY_CODE[4];
        assert_eq!(r622gy_find(c, &[0x6B, 0xC0, 0x1F]), 0x23);
        assert_eq!(r622gy_find(c, &[0x6B, 0xC0, 0x3F]), 0x4B);
        assert_eq!(r622gy_find(c, &[0x05, 0x80, 0x00, 0x00, 0x00]), 0x2D);
        assert_eq!(r622gy_find(c, &[0xF7, 0xF7]), 0x32);
        assert_eq!(r622gy_find(c, &[0xC1, 0xE0, 0x0B]), 0x36);
        assert_eq!(r622gy_find(c, &[0xC1, 0xE0, 0x05]), 0x61);
        assert_eq!(R622GY_DIRECT_CALLS[4].len(), 0);
    }

    #[test]
    fn r622gy_55f360_initializes_scale_words_and_dispatches_table() {
        assert_eq!(R622GY_55F360_5C397C, [128; 7]);
        assert_eq!(
            R622GY_55F360_TABLE0,
            [
                0x0000_0005,
                0x0057_6870,
                0x0057_6A50,
                0x0057_6AA0,
                0x0057_6AD0,
                0x0057_6B30,
                0x0000_0001,
                0x0000_0000
            ]
        );
        assert_eq!(
            R622GY_55F360_TABLE1,
            [
                0x0000_0000,
                0x0057_7360,
                0x0057_76B0,
                0x0057_7770,
                0x0057_77B0,
                0x0057_7840,
                0x0057_7BE0,
                0x0057_7BE0
            ]
        );
        assert_eq!(R622GY_55F360_DISPATCH[0], 0x0055_F130);
        assert_eq!(R622GY_55F360_DISPATCH[14], 0x0055_F560);
        assert_eq!(R622GY_55F360_DISPATCH[7], 0);
        assert_eq!(R622GY_55F360_DISPATCH[15], 0);
        assert_eq!(R622GY_55F360_WORD_2C, 0x2C);
        assert_eq!(R622GY_55F360_WORD_2E, 0x2E);
        assert_eq!(R622GY_55F360_WORD_30, 0x30);
        assert_eq!(R622GY_55F360_WORD_32, 0x32);
        assert_eq!(R622GY_55F360_DIV_A, 16);
        assert_eq!(R622GY_55F360_DIV_B, 4);
        assert_eq!(R622GY_55F360_FIELD_2C, 6);

        fn init(v: i32, w2e: u16, w30: u16, w32: u16) -> (u16, u16, u16, u16) {
            let mut a = w2e;
            let mut b = w30;
            let mut c = w32;
            if a == 0 {
                a = (v / R622GY_55F360_DIV_A) as u16;
            }
            if b == 0 {
                b = (v / R622GY_55F360_DIV_B) as u16;
            }
            if c == 0 {
                c = (v / R622GY_55F360_DIV_B) as u16;
            }
            (a, b, c, R622GY_55F360_FIELD_2C)
        }
        assert_eq!(init(128, 0, 0, 0), (8, 32, 32, 6));
        assert_eq!(init(160, 0, 0, 0), (10, 40, 40, 6));
        assert_eq!(init(128, 3, 0, 0), (3, 32, 32, 6));
        assert_eq!(init(128, 0, 7, 9), (8, 7, 9, 6));
        assert_eq!(init(-16, 0, 0, 0), (0xFFFF, 0xFFFC, 0xFFFC, 6));

        let c = R622GY_CODE[5];
        assert_eq!(r622gy_find(c, &[0x8B, 0x3D, 0x7C, 0x39, 0x5C, 0x00]), 0x04);
        assert_eq!(r622gy_find(c, &[0x66, 0x83, 0x7E, 0x2E, 0x00]), 0x20);
        assert_eq!(r622gy_find(c, &[0x66, 0x83, 0x7E, 0x30, 0x00]), 0x3A);
        assert_eq!(r622gy_find(c, &[0x66, 0x83, 0x7E, 0x32, 0x00]), 0x54);
        assert_eq!(r622gy_find(c, &[0x66, 0xC7, 0x46, 0x2C, 0x06, 0x00]), 0x6E);
        assert_eq!(r622gy_find(c, &[0x89, 0x3D, 0x7C, 0x39, 0x5C, 0x00]), 0x7E);
        assert_eq!(R622GY_DIRECT_CALLS[5][0], (0x84, 0x0055_7390));
    }

    #[test]
    fn r622gy_453270_formats_tmp_path_opens_wb_and_writes() {
        assert_eq!(R622GY_453270_FMT, b"%d.tmp\0");
        assert_eq!(R622GY_453270_MODE, b"wb\0");
        assert_eq!(R622GY_453270_BUF_LEN, 0x12C);
        assert_eq!(R622GY_453270_FRAME_LEN, 0x144);
        assert_eq!(R622GY_453270_DELIM, 0x5C);
        assert_eq!(R622GY_453270_FMT.len(), 7);
        assert_eq!(R622GY_453270_MODE.len(), 3);

        fn format(path: &str, id: i32) -> String {
            let start = path
                .as_bytes()
                .iter()
                .rposition(|&b| b == R622GY_453270_DELIM)
                .map(|p| p + 1)
                .unwrap_or(1);
            let mut s = path.to_string();
            s.truncate(start);
            s.push_str(&format!("{}.tmp", id));
            s
        }
        assert_eq!(format("C:\\NFS4\\save\\slot", 7), "C:\\NFS4\\save\\7.tmp");
        assert_eq!(format("saves\\foo", 123), "saves\\123.tmp");
        assert_eq!(format("abc", 9), "a9.tmp");

        fn run(open_ok: bool, writer_ok: bool) -> bool {
            if !open_ok {
                return false;
            }
            let v8 = writer_ok;
            // fclose is always called after sub_453170, before returning v8.
            v8
        }
        assert!(!run(false, true));
        assert!(!run(true, false));
        assert!(run(true, true));

        let c = R622GY_CODE[6];
        assert_eq!(r622gy_find(c, &[0x81, 0xEC, 0x44, 0x01, 0x00, 0x00]), 0x04);
        assert_eq!(r622gy_find(c, &[0xBA, 0x5C, 0x00, 0x00, 0x00]), 0x20);
        assert_eq!(r622gy_find(c, &[0x68, 0x3D, 0x35, 0x59, 0x00]), 0x38);
        assert_eq!(r622gy_find(c, &[0xBA, 0x44, 0x35, 0x59, 0x00]), 0x49);
        assert_eq!(R622GY_DIRECT_CALLS[6][0], (0x1B, 0x0045_0120));
        assert_eq!(R622GY_DIRECT_CALLS[6][3], (0x54, 0x0054_6118));
        assert_eq!(R622GY_DIRECT_CALLS[6][4], (0x75, 0x0045_3170));
        assert_eq!(R622GY_DIRECT_CALLS[6][5], (0x80, 0x0054_62D0));
    }

    #[test]
    fn r622gy_401300_state_machine_probe() {
        assert_eq!(R622GY_401300_STATE_OFF, 0x5B8);
        assert_eq!(R622GY_401300_FLAG_OFF, 0x5A8);
        assert_eq!(R622GY_401300_PROBE_ARG, 8);

        fn step(state: u32, flag: u8, probe_ret: i32) -> (bool, u32) {
            if state == 2 {
                if flag & 1 != 0 {
                    return (false, 2);
                }
                return (true, 1);
            }
            let st = 1u32;
            if flag & 1 != 0 {
                return (false, 2);
            }
            (probe_ret == 0, st)
        }
        assert_eq!(step(0, 0, 0), (true, 1));
        assert_eq!(step(0, 0, 1), (false, 1));
        assert_eq!(step(1, 0, 0), (true, 1));
        assert_eq!(step(3, 0, 0), (true, 1));
        assert_eq!(step(0, 1, 0), (false, 2));
        assert_eq!(step(2, 1, 0), (false, 2));
        assert_eq!(step(2, 0, 1), (true, 1));
        assert_eq!(step(2, 0, 0), (true, 1));

        let c = R622GY_CODE[7];
        assert_eq!(r622gy_find(c, &[0x8B, 0x80, 0xB8, 0x05, 0x00, 0x00]), 0x0D);
        assert_eq!(
            r622gy_find(c, &[0xF6, 0x80, 0xA8, 0x05, 0x00, 0x00, 0x01]),
            0x33
        );
        assert_eq!(
            r622gy_find(c, &[0xC7, 0x45, 0xFC, 0x08, 0x00, 0x00, 0x00]),
            0x50
        );
        assert_eq!(R622GY_DIRECT_CALLS[7][0], (0x5F, 0x0051_91E0));
    }

    #[test]
    fn r622gy_4c0170_guard_strstr_and_high_word_events() {
        assert_eq!(R622GY_4C0170_INDEX, [-1; 7]);
        assert_eq!(R622GY_4C0170_741CC8, [0; 7]);
        assert_eq!(R622GY_4C0170_741D68, [0; 7]);
        assert_eq!(R622GY_4C0170_741CCC, [0; 7]);
        assert_eq!(
            R622GY_4C0170_741CD0,
            [0, 0xFFFF_FFFF, 0xFFFF_FFFF, 0xFFFF_FFFF]
        );
        assert_eq!(
            R622GY_4C0170_741CD2,
            [0xFFFF_0000, 0xFFFF_FFFF, 0xFFFF_FFFF, 0xFFFF_FFFF]
        );
        assert_eq!(
            R622GY_4C0170_741CD6,
            [0xFFFF_FFFF, 0xFFFF_FFFF, 0xFFFF_FFFF, 0xFFFF_FFFF]
        );
        assert_eq!(R622GY_4C0170_NEEDLE, b"Microsoft\0");
        assert_eq!(R622GY_4C0170_ENTRY0_NAME, b"Wireless Link \0");
        assert_eq!(R622GY_4C0170_ENTRY0_HEAD, 1);
        assert_eq!(R622GY_4C0170_STRIDE, 136);

        fn branch(
            index: i32,
            name: &str,
            d2: &[u32; 4],
            d6: &[u32; 4],
        ) -> Option<(bool, i32, i32)> {
            if index == -1 {
                return None;
            }
            let i = index as usize;
            let matched = name.contains("Microsoft");
            let a = (d6[i] as i32) >> 16;
            let b = (d2[i] as i32) >> 16;
            Some((matched, a, b))
        }
        let name0 = std::str::from_utf8(&R622GY_4C0170_ENTRY0_NAME[..14]).unwrap();
        assert_eq!(name0, "Wireless Link ");
        assert_eq!(
            branch(-1, name0, &R622GY_4C0170_741CD2, &R622GY_4C0170_741CD6),
            None
        );
        assert_eq!(
            branch(0, name0, &R622GY_4C0170_741CD2, &R622GY_4C0170_741CD6),
            Some((false, -1, -1))
        );
        assert_eq!(
            branch(
                0,
                "Microsoft Flight",
                &R622GY_4C0170_741CD2,
                &R622GY_4C0170_741CD6
            ),
            Some((true, -1, -1))
        );
        let d2 = [0u32, 0x0005_0000, 0, 0];
        let d6 = [0u32, 0x0007_0000, 0, 0];
        assert_eq!(branch(1, "Other", &d2, &d6), Some((false, 7, 5)));

        let c = R622GY_CODE[8];
        assert_eq!(
            r622gy_find(c, &[0x83, 0x3D, 0xC4, 0x1C, 0x74, 0x00, 0xFF]),
            0x06
        );
        assert_eq!(r622gy_find(c, &[0xC1, 0xE0, 0x04]), 0x43);
        assert_eq!(r622gy_find(c, &[0xC1, 0xE0, 0x03]), 0x48);
        assert_eq!(r622gy_find(c, &[0x05, 0x88, 0x3E, 0x7C, 0x00]), 0x4B);
        assert_eq!(r622gy_find(c, &[0x83, 0xC0, 0x04]), 0x55);
        assert_eq!(r622gy_find(c, &[0xBA, 0xE4, 0x8B, 0x59, 0x00]), 0x50);
        assert_eq!(R622GY_DIRECT_CALLS[8][2], (0x58, 0x0054_C3D0));
        assert_eq!(R622GY_DIRECT_CALLS[8][3], (0x70, 0x0046_E9D0));
        assert_eq!(R622GY_DIRECT_CALLS[8][4], (0x84, 0x0046_E9D0));
        assert_eq!(R622GY_DIRECT_CALLS[8][5], (0x93, 0x0046_E3D0));
    }

    #[test]
    fn r622gy_43a650_copies_when_object_head_is_8_and_clears_flag() {
        assert_eq!(
            R622GY_43A650_TABLE,
            [
                [0x0065_B030, 0, 0],
                [0x0065_B030, 0, 0],
                [0x0065_B030, 0, 0],
                [0x0065_B030, 0, 0],
                [0x0065_B030, 0, 0],
                [0, 0, 0],
                [0x0065_B030, 0, 0x0065_F1D0]
            ]
        );
        assert_eq!(R622GY_43A650_OBJ_HEADS_VA, [0x0065_B030, 0x0065_F1D0]);
        assert_eq!(R622GY_43A650_OBJ_HEADS, [2, 0x17]);
        assert_eq!(R622GY_43A650_SRC_DWORDS, [0; 8]);
        assert_eq!(R622GY_43A650_660F70, [0; 16]);
        for (i, bits) in R622GY_43A650_TARGET_BITS.iter().enumerate() {
            if i == 2 {
                assert_eq!(bits[0], 0xC3A2_F4D0);
                assert_eq!(bits[1], 0xC3A2_F4D0);
                assert_eq!(bits[2], 0x44E2_9000);
                assert_eq!(bits[3], 0x42D0_0000);
            } else if i == 5 {
                assert_eq!(bits[0], 0x440A_906F);
                assert_eq!(bits[1], 0xC40A_906F);
                assert_eq!(bits[2], 0x43A0_0000);
                assert_eq!(bits[3], 0x4370_0000);
            } else {
                assert_eq!(bits[0], 0x44B4_DA6E);
                assert_eq!(bits[1], 0xC4B4_DA6E);
                assert_eq!(bits[2], 0x44F0_0000);
                assert_eq!(bits[3], 0x447F_0000);
            }
        }

        fn step(
            idx: usize,
            table: &[u32; 3],
            obj_heads: &[u32; 2],
            src: &[u32; 8],
            targets: &mut [u32; 8],
            flags: &mut [u32; 16],
        ) -> usize {
            let p = table[idx];
            let head = if p == R622GY_43A650_OBJ_HEADS_VA[0] {
                Some(obj_heads[0])
            } else if p == R622GY_43A650_OBJ_HEADS_VA[1] {
                Some(obj_heads[1])
            } else {
                None
            };
            if let Some(h) = head {
                if h == 8 {
                    targets.copy_from_slice(src);
                }
            }
            flags[idx] = 0;
            idx
        }
        for (i, table) in R622GY_43A650_TABLE.iter().enumerate() {
            let mut targets = R622GY_43A650_TARGET_BITS[i];
            let mut flags = R622GY_43A650_660F70;
            let idx = 0;
            assert_eq!(
                step(
                    idx,
                    table,
                    &R622GY_43A650_OBJ_HEADS,
                    &R622GY_43A650_SRC_DWORDS,
                    &mut targets,
                    &mut flags
                ),
                idx
            );
            // dump object heads are 2 and 0x17 (never 8): targets stay as observed.
            assert_eq!(targets, R622GY_43A650_TARGET_BITS[i]);
            assert_eq!(flags, [0u32; 16]);
        }
        let mut targets = [0x1111_2222u32; 8];
        let mut flags = [1u32; 16];
        let src = [1, 2, 3, 4, 5, 6, 7, 8];
        assert_eq!(
            step(
                0,
                &R622GY_43A650_TABLE[0],
                &[8, 0x17],
                &src,
                &mut targets,
                &mut flags
            ),
            0
        );
        assert_eq!(targets, src);
        assert_eq!(flags[0], 0);
        assert!(flags[1..].iter().all(|&f| f == 1));

        let c = R622GY_CODE[9];
        assert_eq!(r622gy_find(c, &[0x83, 0xF8, 0x08]), 0x28);
        assert_eq!(r622gy_find(c, &[0xD9, 0x05, 0xA8, 0x0F, 0x66, 0x00]), 0x2D);
        assert_eq!(r622gy_find(c, &[0xA1, 0x98, 0x0F, 0x66, 0x00]), 0x45);
        assert_eq!(r622gy_find(c, &[0xA3, 0xE0, 0x39, 0x5C, 0x00]), 0x52);
        assert_eq!(r622gy_find(c, &[0xA1, 0xA0, 0x0F, 0x66, 0x00]), 0x69);
        assert_eq!(r622gy_find(c, &[0xA3, 0xD8, 0x39, 0x5C, 0x00]), 0x74);
        assert_eq!(r622gy_find(c, &[0xA1, 0xA4, 0x0F, 0x66, 0x00]), 0x79);
        assert_eq!(r622gy_find(c, &[0xA3, 0xDC, 0x39, 0x5C, 0x00]), 0x84);
    }

    #[test]
    fn r622gy_47f400_truncates_scaled_pair_and_updates_slot() {
        assert_eq!(R622GY_47F400_SCALE_BITS, 0x42C8_0000);
        assert_eq!(R622GY_47F400_SCALE, 100.0);
        assert_eq!(R622GY_47F400_SCALE.to_bits(), 0x42C8_0000);
        assert_eq!(R622GY_47F400_BASE, 0x007C_3E88);
        assert_eq!(R622GY_47F400_STRIDE_DWORDS, 34);
        assert_eq!(R622GY_47F400_SLOT_BIAS, 18);
        assert_eq!(R622GY_47F400_SLOT_STEP, 2);
        assert_eq!(R622GY_47F400_72672C, [0; 7]);
        assert_eq!(R622GY_47F400_7C3E88[0], 1);
        assert_eq!(R622GY_47F400_7C3E88[18], 0);
        assert_eq!(R622GY_47F400_7C3E88[19], 0);
        assert_eq!(R622GY_47F400_7C3E88[20], 0);
        assert_eq!(R622GY_47F400_7C3E88[21], 0);
        assert_eq!(R622GY_47F400_7C3E88[32], 0);
        assert_eq!(R622GY_47F400_7C3E88[33], 0);

        fn slot_index(a4: u32, a5: u32) -> u32 {
            R622GY_47F400_STRIDE_DWORDS * a4
                + R622GY_47F400_SLOT_BIAS
                + R622GY_47F400_SLOT_STEP * a5
        }
        fn trunc_scaled(v: f32) -> i32 {
            (v * R622GY_47F400_SCALE) as i32
        }
        assert_eq!(slot_index(0, 0), 18);
        assert_eq!(slot_index(0, 1), 20);
        assert_eq!(slot_index(1, 2), 56);
        assert_eq!(R622GY_47F400_BASE + 4 * slot_index(1, 2), 0x007C_3F68);
        assert_eq!(
            [
                trunc_scaled(127.5),
                trunc_scaled(225.0),
                trunc_scaled(352.5),
                trunc_scaled(415.0)
            ],
            [12750, 22500, 35250, 41500]
        );
        assert_eq!(trunc_scaled(-325.912_597_656_25), -32591);
        assert_eq!(trunc_scaled(1446.825_927_734_375), 144682);
        assert_eq!(trunc_scaled(-1446.825_927_734_375), -144682);
        assert_eq!(trunc_scaled(0.0), 0);

        fn step(
            slot: &mut [i32; 2],
            a4: u32,
            a5: u32,
            a2: f32,
            a3: f32,
        ) -> (Option<i32>, Vec<(u32, u32, u32, i32)>) {
            let v10 = trunc_scaled(a2);
            let v11 = trunc_scaled(a3);
            let mut cbs = Vec::new();
            if slot[1] != v10 {
                slot[1] = v10;
                cbs.push((a4, a5, 1, v10));
            }
            let result = slot[0];
            if slot[0] != v11 {
                slot[0] = v11;
                cbs.push((a4, a5, 0, v11));
                (None, cbs)
            } else {
                (Some(result), cbs)
            }
        }
        let mut slot = [0i32, 0];
        let (ret, cbs) = step(&mut slot, 0, 0, 127.5, 225.0);
        assert_eq!(slot, [22500, 12750]);
        assert_eq!(cbs, vec![(0, 0, 1, 12750), (0, 0, 0, 22500)]);
        assert_eq!(ret, None);
        let (ret2, cbs2) = step(&mut slot, 0, 0, 127.5, 225.0);
        assert_eq!(cbs2, vec![]);
        assert_eq!(ret2, Some(22500));
        // negative truncation: toward zero, not floor
        let mut slot2 = [0i32, 0];
        let (ret3, cbs3) = step(&mut slot2, 0, 1, -325.912_6, -1446.825_9);
        assert_eq!(slot2, [-144682, -32591]);
        assert_eq!(cbs3.len(), 2);
        assert_eq!(ret3, None);

        let c = R622GY_CODE[10];
        assert_eq!(r622gy_find(c, &[0xD9, 0x05, 0x92, 0x5F, 0x59, 0x00]), 0x29);
        assert_eq!(r622gy_find(c, &[0xD9, 0x45, 0x14]), 0x2F);
        assert_eq!(r622gy_find(c, &[0xC1, 0xE0, 0x04]), 0x0E);
        assert_eq!(r622gy_find(c, &[0x01, 0xD0]), 0x11);
        assert_eq!(r622gy_find(c, &[0xC1, 0xE0, 0x03]), 0x13);
        assert_eq!(r622gy_find(c, &[0x05, 0x88, 0x3E, 0x7C, 0x00]), 0x16);
        assert_eq!(r622gy_find(c, &[0xC1, 0xE2, 0x03]), 0x1E);
        assert_eq!(r622gy_find(c, &[0x83, 0xC0, 0x48]), 0x21);
        assert_eq!(R622GY_DIRECT_CALLS[10][0], (0x34, 0x0054_6C28));
        assert_eq!(R622GY_DIRECT_CALLS[10][1], (0x3F, 0x0054_6C28));
        assert_eq!(R622GY_DIRECT_CALLS[10][2], (0x6C, 0x0046_E160));
        assert_eq!(R622GY_DIRECT_CALLS[10][3], (0x90, 0x0046_E160));
    }

    #[test]
    fn r622gy_5609de_packed_byte_average_pairs() {
        fn avg(x: u32, y: u32) -> u32 {
            (x.wrapping_add(y) >> 1) & 0x7F7F_7F7F
        }
        fn run(a: &[u32; 4], b: &[u32; 4], count: usize) -> Vec<u32> {
            let mut out = Vec::new();
            let mut ag = avg(a[0], b[0]);
            for i in 0..count {
                let prev = ag;
                let next = avg(a[i + 1], b[i + 1]);
                ag = next;
                let v9 = (prev << 8) & 0x7F00_0000;
                let t = prev.wrapping_add(((next >> 8) & 0x007F_0000) | v9 | (next & 0x7F7F));
                out.push(((t >> 9) & 0x007F_0000) | (prev & 0x7F00_7F7F));
                out.push(v9 | ((t >> 1) & 0x007F_7F7F));
            }
            out
        }
        assert_eq!(
            run(&R622GY_5609DE_IN_A, &R622GY_5609DE_IN_B, 3),
            R622GY_5609DE_OUT
        );
        assert_eq!(
            run(&R622GY_5609DE_IN_A2, &R622GY_5609DE_IN_B2, 3),
            R622GY_5609DE_OUT2
        );
        assert_eq!(
            run(&R622GY_5609DE_IN_A, &R622GY_5609DE_IN_B, 1),
            R622GY_5609DE_OUT[..2]
        );
        assert_eq!(avg(0xFFFF_FFFF, 0xFFFF_FFFF), 0x7F7F_7F7F);
        assert_eq!(avg(0, 0), 0);
        assert_eq!(run(&[0; 4], &[0; 4], 3), vec![0u32; 6]);

        let c = R622GY_CODE[11];
        assert_eq!(r622gy_find(c, &[0x89, 0x0D, 0x40, 0x5F, 0x5C, 0x00]), 0x03);
        assert_eq!(r622gy_find(c, &[0xD1, 0xEF]), 0x12);
        assert_eq!(r622gy_find(c, &[0x81, 0xE7, 0x7F, 0x7F, 0x7F, 0x7F]), 0x17);
        assert_eq!(r622gy_find(c, &[0xC1, 0xE1, 0x08]), 0x44);
        assert_eq!(r622gy_find(c, &[0x81, 0xE5, 0x00, 0x00, 0x7F, 0x00]), 0x56);
        assert_eq!(R622GY_DIRECT_CALLS[11].len(), 0);
    }

    #[test]
    fn r622gy_4158d0_random_remainder_gt_50_branch() {
        assert_eq!(R622GY_87EE74, [0; 7]);
        assert_eq!(R622GY_4158D0_LIMIT, 14);
        assert_eq!(R622GY_4158D0_BIAS, 4);
        assert_eq!(R622GY_4158D0_CODE_A, 49);
        assert_eq!(R622GY_4158D0_CODE_B, 48);
        assert_eq!(R622GY_4158D0_DIVISOR, 100);
        assert_eq!(R622GY_4158D0_THRESHOLD, 50);

        fn run(timer: i32, rem: u32) -> Option<(u32, bool)> {
            if timer + R622GY_4158D0_BIAS >= R622GY_4158D0_LIMIT {
                return None;
            }
            if rem > R622GY_4158D0_THRESHOLD {
                Some((R622GY_4158D0_CODE_B, true))
            } else {
                Some((R622GY_4158D0_CODE_A, false))
            }
        }
        assert_eq!(run(0, 0), Some((49, false)));
        assert_eq!(run(0, 50), Some((49, false)));
        assert_eq!(run(0, 51), Some((48, true)));
        assert_eq!(run(0, 99), Some((48, true)));
        assert_eq!(run(9, 99), Some((48, true))); // 13 < 14
        assert_eq!(run(10, 99), None); // 14 is not < 14
        assert_eq!(run(-100, 0), Some((49, false)));

        let c = R622GY_CODE[12];
        assert_eq!(r622gy_find(c, &[0x83, 0xC0, 0x04]), 0x11);
        assert_eq!(r622gy_find(c, &[0x83, 0xF8, 0x0E]), 0x14);
        assert_eq!(r622gy_find(c, &[0xBB, 0x31, 0x00, 0x00, 0x00]), 0x36);
        assert_eq!(r622gy_find(c, &[0xB9, 0x64, 0x00, 0x00, 0x00]), 0x47);
        assert_eq!(r622gy_find(c, &[0x83, 0xFA, 0x32]), 0x55);
        assert_eq!(r622gy_find(c, &[0xBB, 0x30, 0x00, 0x00, 0x00]), 0x5D);
        assert_eq!(R622GY_DIRECT_CALLS[12][3], (0x4E, 0x0054_74D8));
        assert_eq!(R622GY_DIRECT_CALLS[12][5], (0x71, 0x0041_D060));
        assert_eq!(R622GY_DIRECT_CALLS[12][6], (0x84, 0x0041_3F90));
    }

    #[test]
    fn r622gy_472360_extracts_255_and_flag_bits_sorted() {
        assert_eq!(
            R622GY_472360_HEADS,
            [
                0x052E_F880,
                0x0295_F880,
                0x02A0_F880,
                0x0297_F880,
                0x0295_F880,
                0x0295_F880,
                0x028D_F880
            ]
        );
        assert_eq!(R622GY_472360_NODES, [23; 7]);
        assert_eq!(R622GY_472360_STATUS_OFF, 0x380);
        assert_eq!(R622GY_472360_FLAGS_OFF, 0x378);
        assert_eq!(R622GY_472360_MARK, 255);
        assert_eq!(R622GY_472360_FLAG_MASK, 0x18);
        assert_eq!(R622GY_472360_NAME_OFF, 16);
        assert_eq!(
            R622GY_472360_STATUS,
            [1, 3, 2, 1, 2, 2, 1, 1, 2, 0, 1, 0, 0, 3, 2, 1, 1, 2, 2, 1, 0, 1, 255]
        );
        assert_eq!(
            R622GY_472360_FLAGS,
            [
                0x02, 0x02, 0x03, 0x03, 0x02, 0x02, 0xA2, 0xA2, 0x02, 0x01, 0x02, 0x02, 0x22, 0x22,
                0x02, 0x02, 0x12, 0x13, 0x12, 0x13, 0x11, 0x12, 0x20
            ]
        );
        assert_eq!(R622GY_472360_NAMES[0], "BMW M5");
        assert_eq!(R622GY_472360_NAMES[16], "Pursuit BMW M5");
        assert_eq!(R622GY_472360_NAMES[22], "Knockout");
        assert_eq!(
            R622GY_472360_STATUS.iter().filter(|&&s| s == 255).count(),
            1
        );
        assert_eq!(
            R622GY_472360_FLAGS
                .iter()
                .filter(|&&f| f & 0x10 != 0)
                .count(),
            6
        );
        assert_eq!(
            R622GY_472360_FLAGS
                .iter()
                .filter(|&&f| f & 0x08 != 0)
                .count(),
            0
        );
        assert_eq!(
            R622GY_472360_FLAGS
                .iter()
                .filter(|&&f| f & 0x18 != 0)
                .count(),
            6
        );

        fn run(
            status: &[u8; 23],
            flags: &[u8; 23],
            names: &[&'static str; 23],
        ) -> (Vec<&'static str>, Vec<&'static str>) {
            let mut kept = Vec::new();
            let mut extracted: Vec<&'static str> = Vec::new();
            for i in 0..23 {
                if status[i] == R622GY_472360_MARK || flags[i] & R622GY_472360_FLAG_MASK != 0 {
                    let pos = extracted
                        .iter()
                        .position(|&n| n > names[i])
                        .unwrap_or(extracted.len());
                    extracted.insert(pos, names[i]);
                } else {
                    kept.push(names[i]);
                }
            }
            (kept, extracted)
        }
        let (kept, extracted) = run(
            &R622GY_472360_STATUS,
            &R622GY_472360_FLAGS,
            &R622GY_472360_NAMES,
        );
        assert_eq!(kept.len(), 16);
        assert_eq!(extracted.len(), 7);
        assert_eq!(kept, R622GY_472360_NAMES[..16]);
        assert_eq!(
            extracted,
            [
                "Knockout",
                "Pursuit BMW M5",
                "Pursuit Camaro",
                "Pursuit Corvette",
                "Pursuit Diablo SV",
                "Pursuit La Niña",
                "Pursuit Porsche 911 Turbo"
            ]
        );

        let c = R622GY_CODE[13];
        assert_eq!(
            r622gy_find(c, &[0x81, 0xB8, 0x80, 0x03, 0x00, 0x00, 0xFF]),
            0x30
        );
        assert_eq!(
            r622gy_find(c, &[0xF6, 0x80, 0x78, 0x03, 0x00, 0x00, 0x10]),
            0x3F
        );
        assert_eq!(
            r622gy_find(c, &[0xF6, 0x80, 0x78, 0x03, 0x00, 0x00, 0x08]),
            0x4B
        );
        assert_eq!(R622GY_DIRECT_CALLS[13][0], (0x57, 0x0047_20B0));
        assert_eq!(R622GY_DIRECT_CALLS[13][1], (0x73, 0x0047_2110));
    }
}
