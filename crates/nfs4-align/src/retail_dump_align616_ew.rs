//! Round 616 Batch EW -- dump-numeric alignment of 14 functions (85-92 B).
//!
//! Evidence: every code byte, direct `call rel32` target and immediate below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! The dump globals/tables quoted in the tests were read through the same kit.
//! No image or perceptual metric is used.

#![allow(dead_code)]

pub const R616EW_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R616EW_NAMES: [&str; 14] = [
    "sub_58B42E",
    "sub_58BD6F",
    "sub_462830",
    "sub_4F6850",
    "sub_5532E0",
    "sub_4DC200",
    "sub_40D080",
    "sub_5191E0",
    "sub_432F80",
    "sub_431D40",
    "sub_401B90",
    "sub_403290",
    "sub_444820",
    "sub_451AD0",
];

pub const R616EW_EAS: [u32; 14] = [
    0x0058_B42E,
    0x0058_BD6F,
    0x0046_2830,
    0x004F_6850,
    0x0055_32E0,
    0x004D_C200,
    0x0040_D080,
    0x0051_91E0,
    0x0043_2F80,
    0x0043_1D40,
    0x0040_1B90,
    0x0040_3290,
    0x0044_4820,
    0x0045_1AD0,
];

pub const R616EW_SIZES: [u16; 14] = [85, 85, 86, 86, 86, 87, 88, 88, 90, 91, 92, 92, 92, 92];

pub const R616EW_CODE_SHA256: [&str; 14] = [
    "4b323523daa08b393ff7640444b12208d9334152360c5322f16c54ed7f04152f",
    "303795960b93932a6af2271cf16107a4d0e0145e5d039b6d03ba69fe89e3f1aa",
    "95542f6cca58bed8d55dbb4cf13b90825057776c982547e7ba81c4f77b5d3b8c",
    "1e711b1712e8a960e5f8bff6b8b7a1f9b6bdc6c5ee548c0f62fccf7594a25877",
    "4ee04fe7be92601345d6b21351c7ed7d7d3ba32d8b4bb83e55473eae40a3ce04",
    "bcecb0c52ae31e573fe5f50577669d19eb32fcf7a9f32c19402a87e38fe13500",
    "590e740f1a8418ffb6ed2fc12c03b23b23cc3d9c65085a122990791a112b8d8d",
    "5ffba98689f0c5776d49912323385b32f0a3c178e34a08be379d5b9735d81fee",
    "d360c304df7d9ea37430f6015612fdfda3da067146557dc6f8fb0b58cdaa9426",
    "128e766bb3f030bf9e90bb54144d0a3ff681635049414478408ddbffbd34e127",
    "746b22eb75cd3cca3169a8f4caf7609cc9a2279ff91ed5a418380a7c8348b592",
    "212ebd630011fff72745832bf27421485fd2d47bc806dfdb2b9ae5dbba69404a",
    "a19c53f01ecb68727f7acc7daa266af3699a7ceee233b303d5c660c1fad68078",
    "925ae865b3aad385880e66421a52ef8561b89139ef8728536f9ca6e48699ebe0",
];

pub const R616EW_CODE_FNV64: [u64; 14] = [
    0x69F6C12C1F621EDF,
    0xCFE6F6CDF3BD0D3C,
    0xC2C132A074C60640,
    0x67AF3EE1FF73F3E4,
    0x0543E57814017AC3,
    0x78713D9E4B081E5A,
    0xDBCEBADFFE3EB72C,
    0x30DE9FCB391EABB9,
    0xFCF0E7F919C43723,
    0x955812E2041D3999,
    0x6B9D1702699D0BE7,
    0x1A1811119C371038,
    0x46DB4E1F73B063D6,
    0x7E176281E0606A81,
];

pub const R616EW_CODE: [&[u8]; 14] = [
    &[
        0x83, 0x3D, 0x78, 0xAC, 0x5C, 0x00, 0x00, 0x55, 0x8B, 0xEC, 0x75, 0x1F, 0x68, 0x78, 0xAC,
        0x5C, 0x00, 0x68, 0xE4, 0x9C, 0x5C, 0x00, 0xE8, 0xAF, 0xE8, 0xFF, 0xFF, 0x85, 0xC0, 0x74,
        0x0C, 0xC7, 0x05, 0x78, 0xAC, 0x5C, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xEB, 0x26, 0x83, 0x3D,
        0x78, 0xAC, 0x5C, 0x00, 0xFF, 0xB8, 0x49, 0x00, 0x00, 0x80, 0x74, 0x18, 0xFF, 0x75, 0x1C,
        0xFF, 0x75, 0x18, 0xFF, 0x75, 0x14, 0xFF, 0x75, 0x10, 0xFF, 0x75, 0x0C, 0xFF, 0x75, 0x08,
        0xFF, 0x15, 0x78, 0xAC, 0x5C, 0x00, 0x5D, 0xC2, 0x18, 0x00,
    ],
    &[
        0x83, 0x3D, 0xF4, 0xAC, 0x5C, 0x00, 0x00, 0x55, 0x8B, 0xEC, 0x75, 0x1F, 0x68, 0xF4, 0xAC,
        0x5C, 0x00, 0x68, 0x20, 0x9F, 0x5C, 0x00, 0xE8, 0x6E, 0xDF, 0xFF, 0xFF, 0x85, 0xC0, 0x74,
        0x0C, 0xC7, 0x05, 0xF4, 0xAC, 0x5C, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xEB, 0x26, 0x83, 0x3D,
        0xF4, 0xAC, 0x5C, 0x00, 0xFF, 0xB8, 0x49, 0x00, 0x00, 0x80, 0x74, 0x18, 0xFF, 0x75, 0x1C,
        0xFF, 0x75, 0x18, 0xFF, 0x75, 0x14, 0xFF, 0x75, 0x10, 0xFF, 0x75, 0x0C, 0xFF, 0x75, 0x08,
        0xFF, 0x15, 0xF4, 0xAC, 0x5C, 0x00, 0x5D, 0xC2, 0x18, 0x00,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0xB8, 0x22, 0x00, 0x00, 0x89, 0x45, 0xF8,
        0x8D, 0x8D, 0x48, 0xDD, 0xFF, 0xFF, 0xBA, 0xE0, 0x4C, 0x7C, 0x00, 0xB8, 0x80, 0x4B, 0x7C,
        0x00, 0x31, 0xDB, 0xE8, 0x0A, 0xE8, 0xFE, 0xFF, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xF8, 0x80,
        0x60, 0x08, 0xFE, 0x83, 0x7D, 0xFC, 0x00, 0x74, 0x17, 0x83, 0xBD, 0x50, 0xDD, 0xFF, 0xFF,
        0xFF, 0x74, 0x0E, 0x8B, 0x45, 0xF8, 0x80, 0x48, 0x08, 0x01, 0xB8, 0x01, 0x00, 0x00, 0x00,
        0xEB, 0x02, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x80, 0x78, 0x04,
        0x00, 0x74, 0x40, 0x8B, 0x45, 0xFC, 0xDD, 0x05, 0x65, 0xA5, 0x59, 0x00, 0xD9, 0x40, 0x14,
        0xD8, 0xC9, 0x8B, 0x45, 0xFC, 0xD8, 0x40, 0x08, 0x8B, 0x45, 0xFC, 0xD9, 0x58, 0x08, 0x8B,
        0x45, 0xFC, 0xD9, 0x40, 0x18, 0xD8, 0xC9, 0x8B, 0x45, 0xFC, 0xD8, 0x40, 0x0C, 0x8B, 0x45,
        0xFC, 0xD9, 0x58, 0x0C, 0x8B, 0x45, 0xFC, 0xD8, 0x48, 0x1C, 0x8B, 0x45, 0xFC, 0xD8, 0x40,
        0x10, 0x8B, 0x45, 0xFC, 0xD9, 0x58, 0x10, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x53, 0x51, 0x56, 0x57, 0x89, 0xC3, 0x89, 0xD6, 0x83, 0xEA, 0x20, 0x8B, 0x78, 0x30, 0x8D,
        0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0xC1, 0xE0, 0x02, 0x29, 0xD0, 0x8D, 0x14,
        0x07, 0xB9, 0x02, 0x00, 0x00, 0x00, 0x89, 0xD0, 0x8B, 0x44, 0x01, 0xFC, 0xF7, 0xD9, 0x8D,
        0x0C, 0xCD, 0x20, 0x00, 0x00, 0x00, 0xD3, 0xE8, 0x39, 0xF0, 0x75, 0x07, 0x89, 0xD0, 0x5F,
        0x5E, 0x59, 0x5B, 0xC3, 0xB9, 0x0B, 0x00, 0x00, 0x00, 0x89, 0xFA, 0x89, 0xF0, 0x8B, 0x5B,
        0x20, 0xE8, 0x0F, 0xFF, 0xFF, 0xFF, 0x5F, 0x5E, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xF4, 0xE8, 0x6E,
        0x2C, 0xFF, 0xFF, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x8B, 0x40, 0x48, 0x89, 0x45, 0xFC,
        0x81, 0x7D, 0xFC, 0x00, 0x00, 0x80, 0x3F, 0x75, 0x1D, 0x8B, 0x45, 0xF4, 0xE8, 0xC1, 0x26,
        0x00, 0x00, 0x85, 0xC0, 0x74, 0x11, 0x8B, 0x45, 0xF4, 0x31, 0xC9, 0x89, 0x0C, 0x85, 0xD0,
        0xA5, 0x81, 0x00, 0x89, 0xEC, 0x5D, 0x59, 0xC3, 0x8B, 0x45, 0xF4, 0xC7, 0x04, 0x85, 0xD0,
        0xA5, 0x81, 0x00, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x59, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x83,
        0xB8, 0x34, 0x08, 0x00, 0x00, 0x01, 0x75, 0x3B, 0x8B, 0x45, 0xFC, 0xF6, 0x80, 0xA8, 0x05,
        0x00, 0x00, 0x40, 0x74, 0x22, 0x8B, 0x15, 0x5C, 0x3B, 0x85, 0x00, 0x8B, 0x45, 0xFC, 0x3B,
        0x90, 0x30, 0x08, 0x00, 0x00, 0x7E, 0x11, 0x8B, 0x45, 0xFC, 0xBA, 0x01, 0x00, 0x00, 0x00,
        0x31, 0xDB, 0xE8, 0x9D, 0xFE, 0xFF, 0xFF, 0xEB, 0x0D, 0x8B, 0x45, 0xFC, 0xC7, 0x80, 0x28,
        0x08, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0xA1, 0x5C,
        0x3B, 0x85, 0x00, 0x89, 0xC2, 0xC1, 0xFA, 0x1F, 0x2B, 0xC2, 0xD1, 0xF8, 0x89, 0x45, 0xF8,
        0x8B, 0x45, 0xF4, 0x01, 0x45, 0xF8, 0xB8, 0x20, 0x00, 0x00, 0x00, 0x89, 0xC2, 0xC1, 0xFA,
        0x1F, 0x8B, 0x4D, 0xF0, 0xF7, 0xF9, 0x89, 0xC1, 0x8B, 0x45, 0xF8, 0x8B, 0x55, 0xF8, 0xC1,
        0xFA, 0x1F, 0xF7, 0xF9, 0x85, 0xD2, 0x75, 0x05, 0x89, 0x55, 0xFC, 0xEB, 0x07, 0xC7, 0x45,
        0xFC, 0x01, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x59, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x81, 0xEC, 0x08, 0x01, 0x00, 0x00, 0x89, 0x45, 0xFC, 0x83, 0x3D, 0xF8,
        0x4C, 0x7C, 0x00, 0x00, 0x74, 0x39, 0x8B, 0x45, 0xFC, 0x50, 0x68, 0x61, 0x28, 0x59, 0x00,
        0x8D, 0x85, 0xF8, 0xFE, 0xFF, 0xFF, 0x50, 0xE8, 0xD6, 0x2E, 0x11, 0x00, 0x83, 0xC4, 0x0C,
        0x8D, 0x85, 0xF8, 0xFE, 0xFF, 0xFF, 0xE8, 0xD8, 0x55, 0x00, 0x00, 0x89, 0x45, 0xF8, 0x8B,
        0x45, 0xF8, 0xE8, 0x1D, 0x4E, 0x11, 0x00, 0x85, 0xC0, 0x74, 0x07, 0x8B, 0x45, 0xF8, 0x89,
        0xEC, 0x5D, 0xC3, 0x8B, 0x45, 0xFC, 0xE8, 0xBA, 0x55, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x51, 0x52, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x31, 0xD2, 0x89,
        0x55, 0xFC, 0x8B, 0x45, 0xF4, 0x81, 0x38, 0x46, 0x47, 0x49, 0x42, 0x74, 0x04, 0x31, 0xC0,
        0xEB, 0x34, 0xC7, 0x45, 0xFC, 0x10, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF4, 0x8B, 0x40, 0x04,
        0x8B, 0x40, 0x28, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x00, 0x74, 0x18, 0x8B, 0x7D, 0xF8,
        0x29, 0xC9, 0x49, 0x31, 0xC0, 0xF2, 0xAE, 0xF7, 0xD1, 0x49, 0x8D, 0x41, 0x09, 0x01, 0x45,
        0xFC, 0x8B, 0x45, 0xF8, 0xEB, 0xDC, 0x8B, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x5F, 0x5A, 0x59,
        0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xC7, 0x80, 0xB4,
        0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xC7, 0x80, 0xB0, 0x05, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0x66, 0x81, 0xA0, 0xC4, 0x06, 0x00, 0x00,
        0x1F, 0xF3, 0x8B, 0x45, 0xFC, 0x80, 0xA0, 0xA9, 0x05, 0x00, 0x00, 0xC3, 0x8B, 0x45, 0xFC,
        0x80, 0xA0, 0xC4, 0x06, 0x00, 0x00, 0xEF, 0x8B, 0x45, 0xFC, 0xC7, 0x80, 0xEC, 0x06, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xE8, 0x48, 0xFF, 0xFF, 0xFF, 0x89, 0xEC,
        0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x8B, 0x45, 0xF4,
        0x8B, 0x80, 0x74, 0x07, 0x00, 0x00, 0x89, 0x45, 0xFC, 0x8B, 0x55, 0xFC, 0x8B, 0x12, 0xC1,
        0xFA, 0x10, 0x8B, 0x45, 0xF4, 0xE8, 0x68, 0xFF, 0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x2C, 0x8B,
        0x45, 0xF4, 0x8B, 0x80, 0xF8, 0x00, 0x00, 0x00, 0xE8, 0xE6, 0xB3, 0x01, 0x00, 0x85, 0xC0,
        0x74, 0x1A, 0x83, 0x7D, 0xF8, 0x00, 0x74, 0x0C, 0x8B, 0x45, 0xF4, 0xE8, 0xD4, 0xFE, 0xFF,
        0xFF, 0x89, 0xEC, 0x5D, 0xC3, 0x8B, 0x45, 0xF4, 0xE8, 0x08, 0xFF, 0xFF, 0xFF, 0x89, 0xEC,
        0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xF4, 0x89, 0x5D, 0xFC,
        0x8B, 0x55, 0xF8, 0x8B, 0x14, 0xD5, 0x18, 0x11, 0x67, 0x00, 0x8B, 0x45, 0xF4, 0x89, 0x10,
        0x8B, 0x45, 0xF8, 0xD9, 0x04, 0xC5, 0x1C, 0x11, 0x67, 0x00, 0x8B, 0x45, 0xFC, 0xD9, 0x18,
        0x8B, 0x45, 0xFC, 0xC7, 0x40, 0x08, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0x8B, 0x15,
        0x00, 0x3C, 0x7C, 0x00, 0xC7, 0x40, 0x04, 0x00, 0x00, 0x00, 0x3F, 0x83, 0xFA, 0x01, 0x75,
        0x0C, 0x8B, 0x45, 0xFC, 0x8A, 0x50, 0x03, 0x80, 0xF2, 0x80, 0x88, 0x50, 0x03, 0x89, 0xEC,
        0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0xE8, 0xAF, 0x15,
        0x00, 0x00, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x83, 0xF8, 0x01, 0x72, 0x33, 0x76, 0x15,
        0x83, 0xF8, 0x02, 0x74, 0x1E, 0xEB, 0x2E, 0xB8, 0x0D, 0x03, 0x00, 0x00, 0xE8, 0x81, 0xE5,
        0x0D, 0x00, 0x89, 0xEC, 0x5D, 0xC3, 0xB8, 0x0E, 0x03, 0x00, 0x00, 0xE8, 0x73, 0xE5, 0x0D,
        0x00, 0x89, 0xEC, 0x5D, 0xC3, 0xB8, 0xA5, 0x01, 0x00, 0x00, 0xE8, 0x65, 0xE5, 0x0D, 0x00,
        0x89, 0xEC, 0x5D, 0xC3, 0x85, 0xC0, 0x74, 0xD2, 0xB8, 0xCE, 0x34, 0x59, 0x00, 0x89, 0xEC,
        0x5D, 0xC3,
    ],
];

pub const R616EW_DIRECT_CALLS: [&[(u8, u32)]; 14] = [
    &[(22, 0x0058_9CF8)],
    &[(22, 0x0058_9CF8)],
    &[(33, 0x0045_1060)],
    &[],
    &[(76, 0x0055_3240)],
    &[(13, 0x004C_EE80), (42, 0x004D_E8F0)],
    &[(62, 0x0040_CF60)],
    &[],
    &[
        (37, 0x0054_5E80),
        (51, 0x0043_8590),
        (62, 0x0054_7DE0),
        (81, 0x0043_8590),
    ],
    &[],
    &[(83, 0x0040_1B30)],
    &[
        (35, 0x0040_3220),
        (53, 0x0041_E6B0),
        (71, 0x0040_31B0),
        (83, 0x0040_31F0),
    ],
    &[],
    &[
        (12, 0x0045_3090),
        (42, 0x0053_0080),
        (56, 0x0053_0080),
        (70, 0x0053_0080),
    ],
];

/// Decode the `call rel32` target at `off` in a dumped body.
pub fn r616ew_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let end = off.checked_add(5)?;
    if code.get(off..end)?.first() != Some(&0xE8) {
        return None;
    }
    let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
    Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
}

// ===========================================================================
// Dump globals read through the toolkit (7 dumps unless an array is shown).
// ===========================================================================

/// `dword_5CAC78` (lineGetID cache): 0 in 7/7 dumps.
pub const R616EW_5CAC78: [u32; 7] = [0; 7];
/// `dword_5CACF4` (lineNegotiateAPIVersion cache): 0 in 7/7 dumps.
pub const R616EW_5CACF4: [u32; 7] = [0; 7];
/// `dword_7C4CF8`: 0 in 7/7 dumps (sub_432F80 takes the direct-lookup path).
pub const R616EW_7C4CF8: [u32; 7] = [0; 7];
/// `dword_7C3C00`: 0 in 7/7 dumps (sub_444820 does not flip the sign bit).
pub const R616EW_7C3C00: [u32; 7] = [0; 7];
/// `dword_7C4BEC`: 0 in 7/7 dumps (sub_4CEE80 uses slot a1, not a1+1).
pub const R616EW_7C4BEC: [u32; 7] = [0; 7];
/// `dword_853B5C` per dump (pairfinal state JSON `race.sim_tick` = 559).
pub const R616EW_853B5C: [u32; 7] = [559, 466, 468, 669, 674, 0, 470];
/// First dwords of the two `sub_451060` config objects: 1 in 7/7 dumps.
pub const R616EW_7C4B80_0: u32 = 1;
pub const R616EW_7C4CE0_0: u32 = 1;

pub const R616EW_STR_5C9CE4: &[u8] = b"lineGetID";
pub const R616EW_STR_5C9F20: &[u8] = b"lineNegotiateAPIVersion";
pub const R616EW_STR_592861: &[u8] = b"n%s";
pub const R616EW_STR_5934CE: &[u8] = b"Huh?!";

// ===========================================================================
// 0x0058B42E / 0x0058BD6F -- 85 B each: lazy TAPI import dispatch.
// ===========================================================================

pub const R616EW_TAPI_ERR: u32 = 0x8000_0049;
pub const R616EW_TAPI_FAILED: u32 = 0xFFFF_FFFF;

/// Shared body of the two TAPI wrappers.
///
/// `cache` is 0 = unresolved, -1 = failed, anything else = function pointer.
/// On 0 the resolver `sub_589CF8(name, &cache)` is called; a nonzero resolver
/// result stores -1 and returns `0x80000049`. A zero resolver result falls
/// through to the cache check (the resolver is expected to have stored the
/// pointer). Cache -1 returns `0x80000049` without calling; otherwise the
/// cached pointer is invoked with the six stack arguments.
fn r616ew_tapi_dispatch(
    cache: &mut u32,
    args: [u32; 6],
    mut resolve: impl FnMut(&mut u32) -> u32,
    mut invoke: impl FnMut(u32, [u32; 6]) -> u32,
) -> u32 {
    if *cache == 0 {
        let err = resolve(cache);
        if err != 0 {
            *cache = R616EW_TAPI_FAILED;
            return R616EW_TAPI_ERR;
        }
    }
    if *cache == R616EW_TAPI_FAILED {
        return R616EW_TAPI_ERR;
    }
    invoke(*cache, args)
}

/// `sub_58B42E` @ 0x0058B42E: lazy `lineGetID` wrapper, ret 0x18.
pub fn r616ew_58b42e(
    cache: &mut u32,
    args: [u32; 6],
    resolve: impl FnMut(&mut u32) -> u32,
    invoke: impl FnMut(u32, [u32; 6]) -> u32,
) -> u32 {
    r616ew_tapi_dispatch(cache, args, resolve, invoke)
}

/// `sub_58BD6F` @ 0x0058BD6F: lazy `lineNegotiateAPIVersion` wrapper.
pub fn r616ew_58bd6f(
    cache: &mut u32,
    args: [u32; 6],
    resolve: impl FnMut(&mut u32) -> u32,
    invoke: impl FnMut(u32, [u32; 6]) -> u32,
) -> u32 {
    r616ew_tapi_dispatch(cache, args, resolve, invoke)
}

// ===========================================================================
// 0x00462830 -- 86 B: query game config into a 2220-dword stack buffer and
// toggle bit 0 of the state byte at +8.
// ===========================================================================

pub const R616EW_462830_STACK_DWORDS: usize = 2220;

/// `sub_462830` @ 0x00462830 (eax = state byte pointer).
///
/// Calls `sub_451060(&dword_7C4B80, &dword_7C4CE0, buf, 0)`; clears bit 0 of
/// `*flags`; returns 1 and sets bit 0 iff the return value is nonzero and
/// `buf[2] != -1`. `flags` is the byte at `a1+8`.
pub fn r616ew_462830(
    flags: &mut u8,
    mut call_451060: impl FnMut(&mut [i32; R616EW_462830_STACK_DWORDS]) -> i32,
) -> i32 {
    let mut buf = [0i32; R616EW_462830_STACK_DWORDS];
    let v4 = call_451060(&mut buf);
    *flags &= !1;
    if v4 == 0 || buf[2] == -1 {
        return 0;
    }
    *flags |= 1;
    1
}

// ===========================================================================
// 0x004F6850 -- 86 B: position += velocity * 0.015625 when enabled.
// ===========================================================================

/// `dbl_59A565`: 0.015625 = 1/64, bits 0x3F90_0000_0000_0000 in 7/7 dumps.
pub const R616EW_59A565: f64 = 0.015625;
pub const R616EW_59A565_BITS: u64 = 0x3F90_0000_0000_0000;
/// `dword_5E05B0` = 12 objects, stride 548, flag byte at +4 = 0 in 7/7 dumps.
pub const R616EW_5E05B0: u32 = 12;
pub const R616EW_5CF3B0_STRIDE: usize = 548;
/// pairfinal object 0 at 0x5CF3B0: pos bits [0xC40ECE0C, 0x42147254, 0xC42028B6].
pub const R616EW_4F6850_POS_BITS: [u32; 3] = [0xC40E_CE0C, 0x4214_7254, 0xC420_28B6];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R616ew4f6850State {
    /// byte at +4
    pub enabled: u8,
    /// f32 trits at +8/+12/+16
    pub pos: [f32; 3],
    /// f32 trits at +20/+24/+28
    pub vel: [f32; 3],
}

/// `sub_4F6850` @ 0x004F6850 (eax = object).
///
/// If `*(u8*)(obj+4) != 0`, each position component becomes
/// `(double)pos + (double)vel * *(double*)0x59A565`, stored back as f32.
pub fn r616ew_4f6850(state: &mut R616ew4f6850State) {
    if state.enabled != 0 {
        for i in 0..3 {
            state.pos[i] = (state.pos[i] as f64 + state.vel[i] as f64 * R616EW_59A565) as f32;
        }
    }
}

// ===========================================================================
// 0x005532E0 -- 86 B: node lookup in an 11-byte-record table by node index.
// ===========================================================================

pub const R616EW_5532E0_BASE_INDEX: u32 = 32;
pub const R616EW_5532E0_STRIDE: u32 = 11;

/// pairfinal font style object 0x92D5F20: +0x30 = 0x92D6030 table, +0x20 = 224.
pub const R616EW_5532E0_TABLE: u32 = 0x92D6_030;
pub const R616EW_5532E0_COUNT: u32 = 224;
/// High-word keys at table-2 + 11*i for i in 0..224: 32, 33, ..., 255.
pub const R616EW_5532E0_KEYS: [u16; 224] = [
    32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55,
    56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79,
    80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 100, 101, 102,
    103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121,
    122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140,
    141, 142, 143, 144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159,
    160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178,
    179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 197,
    198, 199, 200, 201, 202, 203, 204, 205, 206, 207, 208, 209, 210, 211, 212, 213, 214, 215, 216,
    217, 218, 219, 220, 221, 222, 223, 224, 225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 235,
    236, 237, 238, 239, 240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251, 252, 253, 254,
    255,
];
/// First record (node 32) as dumped; the key dword at table-2 is 0x00200000.
pub const R616EW_5532E0_REC32: [u8; 11] = [
    0x20, 0x00, 0x01, 0x01, 0x00, 0x00, 0x00, 0x00, 0x06, 0xFC, 0xF8,
];

/// `sub_553240` @ 0x00553240: binary search over `count` 11-byte records.
/// `read_u32` reads a dword relative to the table (absolute address model).
pub fn r616ew_553240(
    node: u32,
    table_base: u32,
    count: u32,
    mut read_u32: impl FnMut(u32) -> u32,
) -> Option<u32> {
    let mut count = count as i32;
    if count == 0 {
        return None;
    }
    let mut base = table_base;
    loop {
        let half = count >> 1;
        let v7 = base.wrapping_add(R616EW_5532E0_STRIDE.wrapping_mul(half as u32));
        let v8 = read_u32(v7.wrapping_sub(2)) >> 16;
        if node == v8 {
            return Some(v7);
        }
        if (node as i32) - (v8 as i32) > 0 {
            count -= 1;
            base = v7.wrapping_add(R616EW_5532E0_STRIDE);
        }
        count >>= 1;
        if count == 0 {
            return None;
        }
    }
}

/// `sub_5532E0` @ 0x005532E0 (eax = table object, edx = node index).
///
/// `v3 = *(u32*)(obj+0x30)`, `v4 = v3 + 11*(a2-32)`; returns `v4` when the
/// high word of `*(u32*)(v4-2)` equals `a2`, otherwise falls back to
/// `sub_553240(a2, v3, 11, *(u32*)(obj+0x20))`.
pub fn r616ew_5532e0(
    node: u32,
    table_base: u32,
    count: u32,
    mut read_u32: impl FnMut(u32) -> u32,
) -> Option<u32> {
    let v4 = table_base.wrapping_add(node.wrapping_sub(R616EW_5532E0_BASE_INDEX).wrapping_mul(11));
    if (read_u32(v4.wrapping_sub(2)) >> 16) == node {
        return Some(v4);
    }
    r616ew_553240(node, table_base, count, read_u32)
}

// ===========================================================================
// 0x004DC200 -- 87 B: set dword_81A5D0[a1] = 0 iff its float field is 1.0 and
// the secondary gate is open; otherwise 1. Returns a1.
// ===========================================================================

pub const R616EW_4CEE80_BASE: u32 = 0x007C_3D68;
pub const R616EW_4CEE80_STRIDE: u32 = 96;
pub const R616EW_4CEE80_ALT: u32 = 0x007C_3E28;
/// pairfinal fields of 0x7C3D68 (a1=0) and 0x7C3D68+96 (a1=1).
pub const R616EW_4CEE80_SLOT0_F48: u32 = 0x3F80_0000;
pub const R616EW_4CEE80_SLOT0_F20: u32 = 1;
pub const R616EW_4CEE80_SLOT0_F4C: u32 = 0;
pub const R616EW_4CEE80_SLOT1_F48: u32 = 0x3F80_0000;
pub const R616EW_4CEE80_SLOT1_F20: u32 = 1;
pub const R616EW_4CEE80_SLOT1_F4C: u32 = 1;
/// `dword_81A5D0[0..2]` = [0, 0] in 7/7 dumps (2-entry array; 0x81A5D8 is flt_81A5D8).
pub const R616EW_81A5D0: [u32; 2] = [0, 0];

/// `sub_4DE8F0` @ 0x004DE8F0: `dword+0x20 != 0 && dword+0x4C <= 1`.
pub fn r616ew_4de8f0(field_20: u32, field_4c: u32) -> bool {
    field_20 != 0 && field_4c <= 1
}

/// `sub_4DC200` @ 0x004DC200: compares `*(float*)(obj+0x48)` bits against
/// 1.0f (0x3F800000) and `sub_4DE8F0()`, then writes slot `a1` of the
/// two-entry `dword_81A5D0` array and returns `a1`.
pub fn r616ew_4dc200(
    a1: usize,
    field_48_bits: u32,
    field_20: u32,
    field_4c: u32,
    slots: &mut [u32; 2],
) -> usize {
    let on = field_48_bits == 0x3F80_0000 && r616ew_4de8f0(field_20, field_4c);
    slots[a1] = if on { 0 } else { 1 };
    a1
}

// ===========================================================================
// 0x0040D080 -- 88 B: per-racer display/limit timer state machine.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R616ew40d080State {
    /// u32 at +0x834
    pub mode: u32,
    /// byte at +0x5a8
    pub flags: u8,
    /// i32 at +0x830
    pub deadline: i32,
    /// u32 at +0x828
    pub counter: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R616ew40d080Outcome {
    /// mode != 1: nothing written.
    Inactive,
    /// `counter = 0`.
    Cleared,
    /// `sub_40CF60(this, 1, 0)` was called.
    Called40cf60,
}

/// `sub_40D080` @ 0x0040D080 (eax = this).
///
/// When `*(u32*)(this+0x834) == 1`: if `(*(u8*)(this+0x5a8) & 0x40) != 0` and
/// the signed `dword_853B5C > *(i32*)(this+0x830)`, call
/// `sub_40CF60(this, 1, 0)`; otherwise write `*(u32*)(this+0x828) = 0`.
pub fn r616ew_40d080(
    state: &mut R616ew40d080State,
    tick_853b5c: i32,
    mut call_40cf60: impl FnMut(u32, u32),
) -> R616ew40d080Outcome {
    if state.mode != 1 {
        return R616ew40d080Outcome::Inactive;
    }
    if (state.flags & 0x40) != 0 && tick_853b5c > state.deadline {
        call_40cf60(1, 0);
        return R616ew40d080Outcome::Called40cf60;
    }
    state.counter = 0;
    R616ew40d080Outcome::Cleared
}

// ===========================================================================
// 0x005191E0 -- 88 B: time division remainder predicate.
// ===========================================================================

/// `sub_5191E0` @ 0x005191E0 (eax = a1, edx = a2).
///
/// `(a2 + dword_853B5C / 2) % (32 / a1) != 0` with x86 `idiv` truncation.
/// Callers pass a1 in 1..=32 (`sub_40FF70` sets it from 32).
pub fn r616ew_5191e0(a1: i32, a2: i32, tick_853b5c: i32) -> bool {
    let half = tick_853b5c / 2;
    let divisor = 32 / a1;
    a2.wrapping_add(half) % divisor != 0
}

// ===========================================================================
// 0x00432F80 -- 90 B: resolve a named resource, trying the "n" prefixed name
// first when dword_7C4CF8 is set.
// ===========================================================================

/// `sub_432F80` @ 0x00432F80 (eax = name).
///
/// If `dword_7C4CF8 != 0`: `sprintf(buf, "n%s", name)`, `h = sub_438590(buf)`;
/// if `sub_547DE0()` (eax = h) is nonzero return h. In every other case
/// return `sub_438590(name)`.
pub fn r616ew_432f80(
    a1: &str,
    flag_7c4cf8: u32,
    mut lookup: impl FnMut(&str) -> i32,
    mut probe: impl FnMut(i32) -> bool,
) -> i32 {
    if flag_7c4cf8 != 0 {
        let mut buf = String::from("n");
        buf.push_str(a1);
        let h = lookup(&buf);
        if probe(h) {
            return h;
        }
    }
    lookup(a1)
}

// ===========================================================================
// 0x00431D40 -- 91 B: BIGF directory size (16 + sum(strlen(name) + 9)).
// ===========================================================================

/// Dumped byte comparison immediate: `cmp dword [eax], 0x42494746` at +0x14
/// (immediate bytes 46 47 49 42). Raw `BIGF` file bytes are 42 49 47 46 and
/// live at pairfinal 0x8D24BF8 / 0x8D7DBB8.
pub const R616EW_BIGF_MAGIC: u32 = 0x4249_4746;

/// `sub_431D40` @ 0x00431D40 (eax = header).
///
/// Returns 0 when `*header != 0x42494746`; otherwise starts at 16 and walks
/// the chain `cur = *(u32*)(cur+40)`: for every nonzero link adds
/// `strlen(link) + 9`, and the link itself is the next `cur`. The callback
/// returns `(next_cur, strlen(result_of_read_at_cur+40))`, `None` for null.
pub fn r616ew_431d40(
    magic: u32,
    head: u32,
    mut link: impl FnMut(u32) -> Option<(u32, usize)>,
) -> u32 {
    if magic != R616EW_BIGF_MAGIC {
        return 0;
    }
    let mut total: u32 = 16;
    let mut cur = head;
    while let Some((next, len)) = link(cur) {
        total = total.wrapping_add((len as u32).wrapping_add(9));
        cur = next;
    }
    total
}

// ===========================================================================
// 0x00401B90 -- 92 B: reset racer fields and tail-call sub_401B30.
// ===========================================================================

/// pairfinal racer 0 at 0x661D98: +0x5B4 = 0x5CB588 (= state JSON agent_ptr),
/// +0x5B0 = 0, u16 +0x6C4 = 0, byte +0x5A9 = 0, +0x6EC = 0.
pub const R616EW_RACER0_661D98: u32 = 0x0066_1D98;
pub const R616EW_RACER0_5B4: u32 = 0x005C_B588;
pub const R616EW_RACER0_5B0: u32 = 0;
pub const R616EW_RACER0_6C4: u16 = 0;
pub const R616EW_RACER0_5A9: u8 = 0;
pub const R616EW_RACER0_6EC: u32 = 0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R616ew401b90State {
    pub dword_5b0: u32,
    pub dword_5b4: u32,
    pub word_6c4: u16,
    pub byte_5a9: u8,
    pub dword_6ec: u32,
}

/// `sub_401B90` @ 0x00401B90 (eax = racer).
///
/// Writes +0x5B4 = 0, +0x5B0 = 0, `u16 +0x6C4 &= 0xF31F`,
/// `u8 +0x5A9 &= 0xC3`, `u8 +0x6C4 &= 0xEF` (low byte of word_6c4; the
/// combined low-byte effect is `& 0x0F`), +0x6EC = 0, then tail-calls
/// `sub_401B30(racer)` and returns its result.
pub fn r616ew_401b90(state: &mut R616ew401b90State, mut call_401b30: impl FnMut() -> i32) -> i32 {
    state.dword_5b4 = 0;
    state.dword_5b0 = 0;
    state.word_6c4 &= 0xF31F;
    state.byte_5a9 &= 0xC3;
    state.word_6c4 &= !0x10u16;
    state.dword_6ec = 0;
    call_401b30()
}

// ===========================================================================
// 0x00403290 -- 92 B: three-stage gate that picks sub_4031B0 / sub_4031F0.
// ===========================================================================

/// pairfinal racer 0: +0xF8 = 0x429 = 1065 (state JSON road_node 1065);
/// +0x774 = 0 in all 8 racers of the pairfinal dump.
pub const R616EW_RACER0_F8: u32 = 0x0429;
pub const R616EW_RACER0_774: [u32; 8] = [0; 8];

/// `sub_403290` @ 0x00403290 (eax = a1, edx = a2, ecx = a3).
///
/// `hi = (*(u32*)(*(u32*)(a1+0x774)) >> 16) & 0xFFFF`; result =
/// `sub_403220(eax=a1, edx=hi, ecx=a3)`. If nonzero, result =
/// `sub_41E6B0(eax=*(u32*)(a1+0xF8))`. If that is nonzero too, result =
/// `sub_4031B0(a1)` when a2 != 0, else `sub_4031F0(a1)`. Otherwise 0.
pub fn r616ew_403290(
    a1: u32,
    a2: u32,
    a3: u32,
    node_dword: u32,
    field_f8: u32,
    mut check_403220: impl FnMut(u32, u32, u32) -> i32,
    mut gate_41e6b0: impl FnMut(u32) -> i32,
    mut branch_a2_nonzero: impl FnMut(u32) -> i32,
    mut branch_a2_zero: impl FnMut(u32) -> i32,
) -> i32 {
    let hi = node_dword >> 16;
    let result = check_403220(a1, hi, a3);
    if result == 0 {
        return result;
    }
    let result2 = gate_41e6b0(field_f8);
    if result2 == 0 {
        return result2;
    }
    if a2 != 0 {
        branch_a2_nonzero(a1)
    } else {
        branch_a2_zero(a1)
    }
}

// ===========================================================================
// 0x00444820 -- 92 B: fill (dword, f32) pair from the 8-entry table at
// 0x671118, plus 0.5f at +4 and 0 at +8; flip the f32 sign when flag == 1.
// ===========================================================================

/// `dword_671118[2*i]` and `flt_67111C[2*i]` for i = 0..8 (7/7 dumps).
pub const R616EW_444820_INDEX_DWORDS: [u32; 8] = [1065, 1068, 1071, 1074, 1077, 1080, 1083, 1086];
pub const R616EW_444820_FLOAT_BITS: [u32; 8] = [
    0xC020_0000,
    0x4020_0000,
    0xC020_0000,
    0x4020_0000,
    0xC020_0000,
    0x4020_0000,
    0xC020_0000,
    0x4030_0000,
];
pub const R616EW_444820_HALF_BITS: u32 = 0x3F00_0000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R616ew444820Out {
    /// `*a2 = dword_671118[2*a1]`
    pub dword: u32,
    /// `*(u32*)a3 = flt_67111C[2*a1]` bits
    pub f0_bits: u32,
    /// `*(u32*)(a3+4) = 0x3F000000`
    pub half_bits: u32,
    /// `*(u32*)(a3+8) = 0`
    pub zero: u32,
}

/// `sub_444820` @ 0x00444820 (eax = index, edx = dword out, ebx = 12-byte out).
pub fn r616ew_444820(index: usize, flag_7c3c00: u32) -> R616ew444820Out {
    let mut f0_bits = R616EW_444820_FLOAT_BITS[index];
    if flag_7c3c00 == 1 {
        // `xor byte [a3+3], 0x80` flips the sign bit of the f32 at a3.
        f0_bits ^= 0x8000_0000;
    }
    R616ew444820Out {
        dword: R616EW_444820_INDEX_DWORDS[index],
        f0_bits,
        half_bits: R616EW_444820_HALF_BITS,
        zero: 0,
    }
}

// ===========================================================================
// 0x00451AD0 -- 92 B: map *(u32*)(a1+4) in {0,1,2} to a string id; else "Huh?!".
// ===========================================================================

pub const R616EW_451AD0_HUH: u32 = 0x0059_34CE;
pub const R616EW_451AD0_IDS: [u32; 3] = [0x30D, 0x30E, 0x1A5];
/// Dump strings resolved through dword_89A34C for those ids.
pub const R616EW_451AD0_TEXT: [&[u8]; 3] = [b"Tournament", b"Knockout", b"High Stakes"];

/// `sub_451AD0` @ 0x00451AD0 (eax = object; `sub_453090` reads `*(u32*)(a1+4)`).
///
/// 0 -> `sub_530080(0x30D)`, 1 -> `sub_530080(0x30E)`, 2 -> `sub_530080(0x1A5)`,
/// any other value -> the literal at 0x5934CE ("Huh?!") without a call.
pub fn r616ew_451ad0(state: u32, mut call_530080: impl FnMut(u32) -> u32) -> u32 {
    match state {
        0 => call_530080(0x30D),
        1 => call_530080(0x30E),
        2 => call_530080(0x1A5),
        _ => R616EW_451AD0_HUH,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r616ew_fnv64(data: &[u8]) -> u64 {
        let mut h = 0xCBF2_9CE4_8422_2325u64;
        for &b in data {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    #[test]
    fn r616ew_dump_code_table_matches_7_of_7_shapes() {
        assert_eq!(R616EW_NAMES.len(), 14);
        assert_eq!(R616EW_EAS.len(), 14);
        assert_eq!(R616EW_SIZES.len(), 14);
        assert_eq!(R616EW_CODE_SHA256.len(), 14);
        assert_eq!(R616EW_CODE_FNV64.len(), 14);
        assert_eq!(R616EW_CODE.len(), 14);
        assert_eq!(R616EW_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R616EW_CODE[i].len(),
                R616EW_SIZES[i] as usize,
                "{}",
                R616EW_NAMES[i]
            );
            assert_eq!(
                r616ew_fnv64(R616EW_CODE[i]),
                R616EW_CODE_FNV64[i],
                "{}",
                R616EW_NAMES[i]
            );
            assert_eq!(R616EW_CODE_SHA256[i].len(), 64);
            for &(off, target) in R616EW_DIRECT_CALLS[i] {
                assert_eq!(
                    r616ew_call_target(R616EW_CODE[i], R616EW_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R616EW_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 20);
        assert_eq!(R616EW_EAS[0], 0x0058_B42E);
        assert_eq!(R616EW_SIZES[0], 85);
        assert_eq!(R616EW_SIZES[13], 92);

        // Immediates pinned in the dumped bodies.
        assert_eq!(&R616EW_CODE[0][0x32..0x37], &[0xB8, 0x49, 0x00, 0x00, 0x80]);
        assert_eq!(
            &R616EW_CODE[3][0x15..0x1B],
            &[0xDD, 0x05, 0x65, 0xA5, 0x59, 0x00]
        );
        assert_eq!(&R616EW_CODE[4][0x40..0x45], &[0xB9, 0x0B, 0x00, 0x00, 0x00]);
        assert_eq!(
            &R616EW_CODE[5][0x1E..0x25],
            &[0x81, 0x7D, 0xFC, 0x00, 0x00, 0x80, 0x3F]
        );
        assert_eq!(
            &R616EW_CODE[6][0x1A..0x21],
            &[0xF6, 0x80, 0xA8, 0x05, 0x00, 0x00, 0x40]
        );
        assert_eq!(&R616EW_CODE[7][0x24..0x29], &[0xB8, 0x20, 0x00, 0x00, 0x00]);
        assert_eq!(&R616EW_CODE[8][0x19..0x1E], &[0x68, 0x61, 0x28, 0x59, 0x00]);
        assert_eq!(
            &R616EW_CODE[9][0x14..0x1A],
            &[0x81, 0x38, 0x46, 0x47, 0x49, 0x42]
        );
        assert_eq!(
            &R616EW_CODE[10][0x26..0x2F],
            &[0x66, 0x81, 0xA0, 0xC4, 0x06, 0x00, 0x00, 0x1F, 0xF3]
        );
        assert_eq!(
            &R616EW_CODE[11][0x0F..0x15],
            &[0x8B, 0x80, 0x74, 0x07, 0x00, 0x00]
        );
        assert_eq!(
            &R616EW_CODE[12][0x12..0x19],
            &[0x8B, 0x14, 0xD5, 0x18, 0x11, 0x67, 0x00]
        );
        assert_eq!(
            &R616EW_CODE[13][0x25..0x2A],
            &[0xB8, 0x0D, 0x03, 0x00, 0x00]
        );
    }

    #[test]
    fn r616ew_58b42e_line_get_id_lazy_cache_states() {
        // 7/7 dump: dword_5CAC78 = 0; string 0x5C9CE4 = "lineGetID".
        assert_eq!(R616EW_5CAC78, [0u32; 7]);
        assert_eq!(R616EW_STR_5C9CE4, b"lineGetID");

        let mut cache = R616EW_5CAC78[0];
        let mut resolves = 0u32;
        let mut invoked = None;
        let ret = r616ew_58b42e(
            &mut cache,
            [1, 2, 3, 4, 5, 6],
            |c| {
                resolves += 1;
                *c = 0x0058_9CF8;
                0
            },
            |p, a| {
                invoked = Some((p, a));
                0x1234_5678
            },
        );
        assert_eq!(resolves, 1);
        assert_eq!(cache, 0x0058_9CF8);
        assert_eq!(invoked, Some((0x0058_9CF8, [1, 2, 3, 4, 5, 6])));
        assert_eq!(ret, 0x1234_5678);

        // Cached pointer: no second resolve, direct call.
        let ret = r616ew_58b42e(
            &mut cache,
            [7, 8, 9, 10, 11, 12],
            |_| panic!("resolved must not run when cached"),
            |p, a| {
                invoked = Some((p, a));
                0x99
            },
        );
        assert_eq!(ret, 0x99);
        assert_eq!(invoked, Some((0x0058_9CF8, [7, 8, 9, 10, 11, 12])));

        // Failed sentinel: returns 0x80000049, neither closure runs.
        let mut failed = R616EW_TAPI_FAILED;
        let ret = r616ew_58b42e(
            &mut failed,
            [0; 6],
            |_| panic!("resolved must not run for -1"),
            |_, _| panic!("pointer must not be called for -1"),
        );
        assert_eq!(ret, R616EW_TAPI_ERR);
        assert_eq!(failed, R616EW_TAPI_FAILED);

        // Resolver error: cache becomes -1 and the constant error is returned.
        let mut err_cache = 0u32;
        let ret = r616ew_58b42e(
            &mut err_cache,
            [0; 6],
            |c| {
                *c = 0x0058_9CF8;
                0x77
            },
            |_, _| panic!("must not call after resolver error"),
        );
        assert_eq!(ret, R616EW_TAPI_ERR);
        assert_eq!(err_cache, R616EW_TAPI_FAILED);
    }

    #[test]
    fn r616ew_58bd6f_line_negotiate_lazy_cache_states() {
        assert_eq!(R616EW_5CACF4, [0u32; 7]);
        assert_eq!(R616EW_STR_5C9F20, b"lineNegotiateAPIVersion");

        let mut cache = R616EW_5CACF4[0];
        let mut invoked = None;
        let ret = r616ew_58bd6f(
            &mut cache,
            [0, 1, 65540, 65540, 0x009E_EB70, 0],
            |c| {
                *c = 0x0058_9CF8;
                0
            },
            |p, a| {
                invoked = Some((p, a));
                0
            },
        );
        assert_eq!(ret, 0);
        assert_eq!(
            invoked,
            Some((0x0058_9CF8, [0, 1, 65540, 65540, 0x009E_EB70, 0]))
        );
        assert_eq!(cache, 0x0058_9CF8);

        let mut failed = R616EW_TAPI_FAILED;
        let ret = r616ew_58bd6f(
            &mut failed,
            [0; 6],
            |_| panic!("must not resolve -1"),
            |_, _| panic!("must not call -1"),
        );
        assert_eq!(ret, R616EW_TAPI_ERR);

        let mut err_cache = 0u32;
        let ret = r616ew_58bd6f(
            &mut err_cache,
            [0; 6],
            |_| 0x22,
            |_, _| panic!("must not call after resolver error"),
        );
        assert_eq!(ret, R616EW_TAPI_ERR);
        assert_eq!(err_cache, R616EW_TAPI_FAILED);
    }

    #[test]
    fn r616ew_462830_stack_query_toggles_bit_zero() {
        assert_eq!(R616EW_7C4B80_0, 1);
        assert_eq!(R616EW_7C4CE0_0, 1);

        let mut flags = 0xFFu8;
        let ret = r616ew_462830(&mut flags, |buf| {
            assert_eq!(buf.len(), R616EW_462830_STACK_DWORDS);
            buf[2] = 0x1234;
            1
        });
        assert_eq!(ret, 1);
        assert_eq!(flags, 0xFF);

        let mut flags = 0xFFu8;
        let ret = r616ew_462830(&mut flags, |buf| {
            buf[2] = -1;
            1
        });
        assert_eq!(ret, 0);
        assert_eq!(flags, 0xFE);

        let mut flags = 0xFFu8;
        let ret = r616ew_462830(&mut flags, |buf| {
            buf[2] = 5;
            0
        });
        assert_eq!(ret, 0);
        assert_eq!(flags, 0xFE);

        let mut flags = 0u8;
        let ret = r616ew_462830(&mut flags, |buf| {
            buf[2] = 0;
            1
        });
        assert_eq!(ret, 1);
        assert_eq!(flags, 1);
    }

    #[test]
    fn r616ew_4f6850_integrates_by_exact_1_64_dt() {
        assert_eq!(R616EW_59A565.to_bits(), R616EW_59A565_BITS);
        assert_eq!(R616EW_59A565, 0.015625);
        assert_eq!(R616EW_5E05B0, 12);
        assert_eq!(R616EW_5CF3B0_STRIDE, 548);

        // Dump state: flag byte +4 = 0 for all 12 objects -> unchanged position.
        let mut dump_obj = R616ew4f6850State {
            enabled: 0,
            pos: [
                f32::from_bits(R616EW_4F6850_POS_BITS[0]),
                f32::from_bits(R616EW_4F6850_POS_BITS[1]),
                f32::from_bits(R616EW_4F6850_POS_BITS[2]),
            ],
            vel: [0.0; 3],
        };
        let before = dump_obj;
        r616ew_4f6850(&mut dump_obj);
        assert_eq!(dump_obj.pos, before.pos);

        // Enabled with zero velocity also leaves the dumped position unchanged.
        dump_obj.enabled = 1;
        r616ew_4f6850(&mut dump_obj);
        assert_eq!(dump_obj.pos[0].to_bits(), R616EW_4F6850_POS_BITS[0]);
        assert_eq!(dump_obj.pos[1].to_bits(), R616EW_4F6850_POS_BITS[1]);
        assert_eq!(dump_obj.pos[2].to_bits(), R616EW_4F6850_POS_BITS[2]);

        // Exact-representable step: vel * 1/64 is exact in f32.
        let mut state = R616ew4f6850State {
            enabled: 1,
            pos: [1.0, 2.0, 3.0],
            vel: [64.0, -32.0, 16.0],
        };
        r616ew_4f6850(&mut state);
        assert_eq!(state.pos, [2.0, 1.5, 3.25]);

        // Non-representable values: f64 multiply/add then round to f32;
        // bound each component to one f32 ulp of the f64 reference.
        let mut state = R616ew4f6850State {
            enabled: 1,
            pos: [0.1, -0.7, 123.456],
            vel: [0.3, 1.7, -2.9],
        };
        let reference = [
            (0.1f32 as f64 + 0.3f32 as f64 * 0.015625) as f32,
            (-0.7f32 as f64 + 1.7f32 as f64 * 0.015625) as f32,
            (123.456f32 as f64 + -2.9f32 as f64 * 0.015625) as f32,
        ];
        r616ew_4f6850(&mut state);
        for i in 0..3 {
            assert!(
                (state.pos[i] - reference[i]).abs() <= f32::EPSILON * reference[i].abs().max(1.0),
                "component {i}: {} vs {}",
                state.pos[i],
                reference[i]
            );
        }
    }

    #[test]
    fn r616ew_5532e0_finds_records_in_dumped_font_table() {
        assert_eq!(R616EW_5532E0_TABLE, 0x92D6_030);
        assert_eq!(R616EW_5532E0_COUNT, 224);
        assert_eq!(R616EW_5532E0_KEYS.len() as u32, R616EW_5532E0_COUNT);
        assert_eq!(R616EW_5532E0_KEYS[0], 32);
        assert_eq!(R616EW_5532E0_KEYS[223], 255);
        assert_eq!(R616EW_5532E0_REC32.len(), 11);
        assert_eq!(R616EW_5532E0_REC32[0], 0x20);

        let base = R616EW_5532E0_TABLE;
        let keys = &R616EW_5532E0_KEYS;
        let read = |addr: u32| -> u32 {
            if let Some(d) = addr.checked_sub(base.wrapping_sub(2)) {
                if d % 11 == 0 {
                    let i = (d / 11) as usize;
                    if let Some(&k) = keys.get(i) {
                        return (k as u32) << 16;
                    }
                }
            }
            0
        };
        for &node in &[32u32, 33, 34, 40, 64, 128, 223, 254, 255] {
            let expect = base + 11 * (node - 32);
            assert_eq!(
                r616ew_5532e0(node, base, R616EW_5532E0_COUNT, read),
                Some(expect),
                "node {node}"
            );
        }
        // Nodes below/above the table miss both the direct slot and the
        // binary search.
        assert_eq!(r616ew_5532e0(31, base, 224, read), None);
        assert_eq!(r616ew_5532e0(256, base, 224, read), None);

        // Fallback path with a synthetic table whose node 20 is not at the
        // direct slot for 32 but is found by sub_553240's binary search.
        let sbase = 0x1000u32;
        let skeys: [u16; 3] = [10, 20, 30];
        let sread = |addr: u32| -> u32 {
            if let Some(d) = addr.checked_sub(sbase.wrapping_sub(2)) {
                if d % 11 == 0 {
                    let i = (d / 11) as usize;
                    if let Some(&k) = skeys.get(i) {
                        return (k as u32) << 16;
                    }
                }
            }
            0
        };
        assert_eq!(r616ew_5532e0(20, sbase, 3, sread), Some(sbase + 11));
        assert_eq!(r616ew_553240(30, sbase, 3, sread), Some(sbase + 22));
        assert_eq!(r616ew_553240(15, sbase, 3, sread), None);
        assert_eq!(r616ew_553240(10, sbase, 0, sread), None);
    }

    #[test]
    fn r616ew_4dc200_dump_fields_open_the_gate() {
        assert_eq!(R616EW_7C4BEC, [0u32; 7]);
        assert_eq!(R616EW_4CEE80_BASE, 0x007C_3D68);
        assert_eq!(R616EW_4CEE80_STRIDE, 96);
        assert_eq!(R616EW_4CEE80_SLOT0_F48, 0x3F80_0000);
        assert_eq!(R616EW_81A5D0, [0, 0]);

        // pairfinal: slot 0 field_48 bits = 1.0f, field_20=1, field_4c=0.
        let mut slots = [9u32; 2];
        let ret = r616ew_4dc200(
            0,
            R616EW_4CEE80_SLOT0_F48,
            R616EW_4CEE80_SLOT0_F20,
            R616EW_4CEE80_SLOT0_F4C,
            &mut slots,
        );
        assert_eq!(ret, 0);
        assert_eq!(slots[0], 0, "dump dword_81A5D0[0] == 0");
        assert!(r616ew_4de8f0(
            R616EW_4CEE80_SLOT0_F20,
            R616EW_4CEE80_SLOT0_F4C
        ));

        // slot 1: same 1.0f, field_20=1, field_4c=1 (<= 1) -> gate open.
        let ret = r616ew_4dc200(
            1,
            R616EW_4CEE80_SLOT1_F48,
            R616EW_4CEE80_SLOT1_F20,
            R616EW_4CEE80_SLOT1_F4C,
            &mut slots,
        );
        assert_eq!(ret, 1);
        assert_eq!(slots[1], 0, "dump dword_81A5D0[1] == 0");

        // Field not 1.0f, field_20 zero, or field_4c > 1 -> 1.
        let mut s = [0u32; 2];
        assert_eq!(r616ew_4dc200(0, 0x3F00_0000, 1, 0, &mut s), 0);
        assert_eq!(s[0], 1);
        assert_eq!(r616ew_4dc200(0, 0x3F80_0000, 0, 0, &mut s), 0);
        assert_eq!(s[0], 1);
        assert_eq!(r616ew_4dc200(0, 0x3F80_0000, 1, 2, &mut s), 0);
        assert_eq!(s[0], 1);
        assert_eq!(r616ew_4dc200(0, 0x3F80_0000, 1, 1, &mut s), 0);
        assert_eq!(s[0], 0);
    }

    #[test]
    fn r616ew_40d080_signed_tick_compare_and_dump_racers_inactive() {
        assert_eq!(R616EW_853B5C[0], 559);
        let ticks = [559i32, 466, 468, 669, 674, 0, 470];
        for &tick in &ticks {
            let mut state = R616ew40d080State {
                mode: 1,
                flags: 0x40,
                deadline: tick - 1,
                counter: 0xAAAA,
            };
            let mut calls = 0u32;
            let outcome = r616ew_40d080(&mut state, tick, |a, b| {
                assert_eq!((a, b), (1, 0));
                calls += 1;
            });
            assert_eq!(outcome, R616ew40d080Outcome::Called40cf60);
            assert_eq!(calls, 1);
            assert_eq!(state.counter, 0xAAAA, "counter not touched on branch");

            let mut state = R616ew40d080State {
                mode: 1,
                flags: 0x40,
                deadline: tick,
                counter: 0xAAAA,
            };
            let outcome = r616ew_40d080(&mut state, tick, |_, _| panic!("not above"));
            assert_eq!(outcome, R616ew40d080Outcome::Cleared);
            assert_eq!(state.counter, 0);
        }

        // Without bit 0x40 the threshold is never consulted.
        let mut state = R616ew40d080State {
            mode: 1,
            flags: 0xBF,
            deadline: 0,
            counter: 77,
        };
        let outcome = r616ew_40d080(&mut state, 559, |_, _| panic!("flag clear"));
        assert_eq!(outcome, R616ew40d080Outcome::Cleared);
        assert_eq!(state.counter, 0);

        // pairfinal: +0x834 = 0 for all 8 racers -> Inactive, fields untouched.
        for _ in 0..8 {
            let mut state = R616ew40d080State {
                mode: 0,
                flags: 0x40,
                deadline: 0,
                counter: 0xDEAD,
            };
            let outcome = r616ew_40d080(&mut state, 559, |_, _| panic!("inactive"));
            assert_eq!(outcome, R616ew40d080Outcome::Inactive);
            assert_eq!(state.counter, 0xDEAD);
            assert_eq!(state.mode, 0);
        }
    }

    #[test]
    fn r616ew_5191e0_remainder_matches_dump_ticks() {
        assert_eq!(R616EW_853B5C, [559, 466, 468, 669, 674, 0, 470]);
        // a1=4 -> divisor 8; (0 + tick/2) % 8 != 0 for all but tick 0.
        let expect = [true, true, true, true, true, false, true];
        for (i, &tick) in R616EW_853B5C.iter().enumerate() {
            assert_eq!(
                r616ew_5191e0(4, 0, tick as i32),
                expect[i],
                "dump {} tick {}",
                R616EW_DUMPS[i],
                tick
            );
        }
        // pairfinal tick 559: half=279.
        assert!(!r616ew_5191e0(4, 1, 559)); // 280 % 8 == 0
        assert!(r616ew_5191e0(8, 0, 559)); // 279 % 4 == 3
        assert!(!r616ew_5191e0(32, 123, 559)); // divisor 1 -> always 0
        assert!(r616ew_5191e0(1, 0, 559)); // 279 % 32 == 23
        assert!(!r616ew_5191e0(1, 9, 559)); // 288 % 32 == 0
        assert!(!r616ew_5191e0(4, -279, 559)); // signed remainder 0
    }

    #[test]
    fn r616ew_432f80_n_prefixed_lookup_only_when_flag_set() {
        assert_eq!(R616EW_7C4CF8, [0u32; 7]);
        assert_eq!(R616EW_STR_592861, b"n%s");

        // Dump flag 0: direct lookup only; probe is never called.
        let mut seen = Vec::new();
        let ret = r616ew_432f80(
            "track",
            0,
            |name| {
                seen.push(name.to_string());
                0x11
            },
            |_| panic!("probe must not run when 7C4CF8 == 0"),
        );
        assert_eq!(ret, 0x11);
        assert_eq!(seen, ["track"]);

        // Flag set, prefixed lookup found and probe accepts -> return it.
        let mut seen = Vec::new();
        let ret = r616ew_432f80(
            "foo",
            1,
            |name| {
                seen.push(name.to_string());
                if name == "nfoo" {
                    7
                } else {
                    3
                }
            },
            |h| h == 7,
        );
        assert_eq!(ret, 7);
        assert_eq!(seen, ["nfoo"]);

        // Flag set, probe rejects -> fall back to the unprefixed name.
        let mut seen = Vec::new();
        let ret = r616ew_432f80(
            "foo",
            1,
            |name| {
                seen.push(name.to_string());
                if name == "nfoo" {
                    7
                } else {
                    3
                }
            },
            |h| h != 7,
        );
        assert_eq!(ret, 3);
        assert_eq!(seen, ["nfoo", "foo"]);
    }

    #[test]
    fn r616ew_431d40_walks_bigf_chain_with_len_plus_9() {
        assert_eq!(R616EW_BIGF_MAGIC, 0x4249_4746);
        assert_eq!(R616EW_BIGF_MAGIC.to_le_bytes(), [0x46, 0x47, 0x49, 0x42]);

        // head 10 -> link 20 ("abc", len 3) -> link 30 ("hello", len 5) -> null.
        let mut links = std::collections::HashMap::new();
        links.insert(10u32, (20u32, 3usize));
        links.insert(20u32, (30u32, 5usize));
        let total = r616ew_431d40(R616EW_BIGF_MAGIC, 10, |cur| links.get(&cur).copied());
        assert_eq!(total, 16 + (3 + 9) + (5 + 9));
        assert_eq!(total, 42);

        // head directly null -> 16.
        assert_eq!(r616ew_431d40(R616EW_BIGF_MAGIC, 0, |_| None), 16);

        // Wrong magic -> 0 without walking.
        let bad = r616ew_431d40(0x4647_4942, 10, |_| panic!("must not walk"));
        assert_eq!(bad, 0);

        // Empty name still adds the 9-byte terminator/overhead.
        let mut one = std::collections::HashMap::new();
        one.insert(10u32, (20u32, 0usize));
        assert_eq!(
            r616ew_431d40(R616EW_BIGF_MAGIC, 10, |cur| one.get(&cur).copied()),
            25
        );
    }

    #[test]
    fn r616ew_401b90_clears_fields_then_tailcalls_401b30() {
        assert_eq!(R616EW_RACER0_661D98, 0x0066_1D98);
        assert_eq!(R616EW_RACER0_5B4, 0x005C_B588);
        assert_eq!(R616EW_RACER0_5B0, 0);
        assert_eq!(R616EW_RACER0_6C4, 0);
        assert_eq!(R616EW_RACER0_5A9, 0);
        assert_eq!(R616EW_RACER0_6EC, 0);

        // Dump racer 0 state before the reset: only +0x5B4 (agent_ptr) is nonzero.
        let mut state = R616ew401b90State {
            dword_5b0: R616EW_RACER0_5B0,
            dword_5b4: R616EW_RACER0_5B4,
            word_6c4: R616EW_RACER0_6C4,
            byte_5a9: R616EW_RACER0_5A9,
            dword_6ec: R616EW_RACER0_6EC,
        };
        let ret = r616ew_401b90(&mut state, || 0x55AA);
        assert_eq!(ret, 0x55AA);
        assert_eq!(
            state,
            R616ew401b90State {
                dword_5b0: 0,
                dword_5b4: 0,
                word_6c4: 0,
                byte_5a9: 0,
                dword_6ec: 0,
            }
        );

        // Masks on a saturated imaginary state: word 0xFFFF -> 0xF31F -> low
        // byte & 0xEF -> 0xF30F; byte 0xFF -> 0xC3.
        let mut state = R616ew401b90State {
            dword_5b0: 1,
            dword_5b4: 2,
            word_6c4: 0xFFFF,
            byte_5a9: 0xFF,
            dword_6ec: 3,
        };
        let ret = r616ew_401b90(&mut state, || -7);
        assert_eq!(ret, -7);
        assert_eq!(state.word_6c4, 0xF30F);
        assert_eq!(state.byte_5a9, 0xC3);
        assert_eq!(
            (state.dword_5b0, state.dword_5b4, state.dword_6ec),
            (0, 0, 0)
        );
    }

    #[test]
    fn r616ew_403290_three_stage_gate_and_branch() {
        assert_eq!(R616EW_RACER0_F8, 1065);
        assert_eq!(R616EW_RACER0_774, [0u32; 8]);

        let a1 = R616EW_RACER0_661D98;
        let mut seen = Vec::new();
        let ret = r616ew_403290(
            a1,
            0,
            0x1234,
            0x002A_0000,
            R616EW_RACER0_F8,
            |x, hi, a3| {
                seen.push((x, hi, a3));
                1
            },
            |f8| {
                assert_eq!(f8, 1065);
                1
            },
            |_| panic!("a2=0 must take 4031F0"),
            |x| {
                assert_eq!(x, a1);
                0xBB
            },
        );
        assert_eq!(seen, [(a1, 42, 0x1234)]);
        assert_eq!(ret, 0xBB);

        // a2 != 0 -> sub_4031B0 branch.
        let ret = r616ew_403290(
            a1,
            7,
            0x1234,
            0x002A_0000,
            R616EW_RACER0_F8,
            |_, _, _| 1,
            |_| 1,
            |x| {
                assert_eq!(x, a1);
                0xAA
            },
            |_| panic!("a2=7 must take 4031B0"),
        );
        assert_eq!(ret, 0xAA);

        // First gate 0 -> return 0; later closures must not run.
        let ret = r616ew_403290(
            a1,
            0,
            0,
            0,
            R616EW_RACER0_F8,
            |_, _, _| 0,
            |_| panic!("gate must not run"),
            |_| panic!("branch must not run"),
            |_| panic!("branch must not run"),
        );
        assert_eq!(ret, 0);

        // Second gate 0 -> return 0; branches must not run.
        let ret = r616ew_403290(
            a1,
            0,
            0,
            0,
            R616EW_RACER0_F8,
            |_, _, _| 1,
            |_| 0,
            |_| panic!("branch must not run"),
            |_| panic!("branch must not run"),
        );
        assert_eq!(ret, 0);

        // Dump racer 0 has +0x774 == 0 and +0xF8 == 0x429.
        assert_eq!(R616EW_RACER0_774[0], 0);
        assert_eq!(R616EW_RACER0_F8, 0x429);
    }

    #[test]
    fn r616ew_444820_dump_table_pairs_and_sign_flip() {
        assert_eq!(R616EW_7C3C00, [0u32; 7]);
        assert_eq!(
            R616EW_444820_INDEX_DWORDS,
            [1065, 1068, 1071, 1074, 1077, 1080, 1083, 1086]
        );
        assert_eq!(f32::from_bits(R616EW_444820_FLOAT_BITS[0]), -2.5);
        assert_eq!(f32::from_bits(R616EW_444820_FLOAT_BITS[1]), 2.5);
        assert_eq!(f32::from_bits(R616EW_444820_FLOAT_BITS[7]), 2.75);
        assert_eq!(f32::from_bits(R616EW_444820_HALF_BITS), 0.5);

        for i in 0..8 {
            let out = r616ew_444820(i, 0);
            assert_eq!(out.dword, 1065 + 3 * i as u32);
            assert_eq!(out.f0_bits, R616EW_444820_FLOAT_BITS[i]);
            assert_eq!(out.half_bits, 0x3F00_0000);
            assert_eq!(out.zero, 0);
        }

        // flag == 1 flips the sign bit of the f32 written at a3.
        let out = r616ew_444820(0, 1);
        assert_eq!(out.f0_bits, 0x4020_0000);
        assert_eq!(f32::from_bits(out.f0_bits), 2.5);
        let out = r616ew_444820(1, 1);
        assert_eq!(out.f0_bits, 0xC020_0000);
        // Any other flag value does not flip.
        assert_eq!(r616ew_444820(0, 2).f0_bits, 0xC020_0000);
    }

    #[test]
    fn r616ew_451ad0_maps_three_states_and_returns_huh_literal() {
        assert_eq!(R616EW_STR_5934CE, b"Huh?!");
        assert_eq!(
            R616EW_451AD0_TEXT,
            [&b"Tournament"[..], &b"Knockout"[..], &b"High Stakes"[..]]
        );

        for state in 0..3u32 {
            let mut got = None;
            let ret = r616ew_451ad0(state, |id| {
                got = Some(id);
                0x7000 + id
            });
            assert_eq!(got, Some(R616EW_451AD0_IDS[state as usize]));
            assert_eq!(ret, 0x7000 + R616EW_451AD0_IDS[state as usize]);
        }
        assert_eq!(R616EW_451AD0_IDS, [0x30D, 0x30E, 0x1A5]);

        for state in [3u32, 0xFFFF_FFFF] {
            let ret = r616ew_451ad0(state, |_| panic!("no callback for state > 2"));
            assert_eq!(ret, R616EW_451AD0_HUH);
            assert_eq!(ret, 0x0059_34CE);
        }
    }
}
