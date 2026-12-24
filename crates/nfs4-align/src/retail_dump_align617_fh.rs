//! Round 617 Batch FH -- dump-numeric alignment of 14 functions (165-182 B).
//!
//! Evidence: every code byte, direct `call rel32` target and immediate below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! The dump globals/tables quoted in the tests were read through the same kit.
//! No image or perceptual metric is used.

#![allow(dead_code)]

/// Dump order used by every `R617FH_*` per-dump array.
pub const R617FH_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R617FH_NAMES: [&str; 14] = [
    "sub_579CF0",
    "sub_421C10",
    "sub_46D630",
    "sub_54AB80",
    "sub_5131B0",
    "sub_53D690",
    "sub_55ED20",
    "sub_490570",
    "sub_42E360",
    "sub_4522C0",
    "sub_49CD70",
    "sub_5468E0",
    "sub_568C00",
    "sub_4337D0",
];

pub const R617FH_EAS: [u32; 14] = [
    0x00579CF0, 0x00421C10, 0x0046D630, 0x0054AB80, 0x005131B0, 0x0053D690, 0x0055ED20, 0x00490570,
    0x0042E360, 0x004522C0, 0x0049CD70, 0x005468E0, 0x00568C00, 0x004337D0,
];

pub const R617FH_SIZES: [u16; 14] = [
    165, 166, 169, 170, 171, 172, 173, 176, 180, 180, 180, 181, 181, 182,
];

pub const R617FH_CODE_SHA256: [&str; 14] = [
    "a0e96c498abc8d16890a0bfd3fd0c627e16601e417d9b76d4551d6b22a9d1add",
    "8fcd4e32225d296c6da8ac9d14e4aad17de3a9793d85130107cb0ed94269fd51",
    "53049c6d7279a82831587c0d51d6508dfd941b646e8eddab74f7a7414472f096",
    "0d47b3906a03929c65e80995ee500767b978e9343b7abdef79a990f2157dc452",
    "167fbc6f645ef8c27868d7b300a2d39a9b6a87f0e719c62b1c12db095536d16c",
    "cbe696537cac267ace6003143a2bb51f8c0c112fa795255fa56a0269ffeaeee9",
    "7482eb14a6b15f7619f3f81b90c1a27325f33c8d413a5f8e1422b79c81c42cc4",
    "74d352553f9904ba412e51663f433fcc38012188c5200b5c0072f4e3f5b81155",
    "4924417f2071a9e95c949165cd8e0f69ab88e29619e4ff801d0286d429b69f3f",
    "ac86970753511a5a7ea9560c26400b72027b4ef48bdde2fe79982526dc7faaaf",
    "d538e505fd4953824f5d0503c7c22759f51e68a8f1930ae164dd45ac39b0b2a1",
    "0e12266cceecf626360c763d3e7192819d5cf582935fe5a3a02098e4736f2ed4",
    "312c4ce88738de1c4463e12fc7181e615c305329bd9da43cb4dd2bc9d4b9fcad",
    "daf68c62db8dd36a950dea63879a4b38cdafa0c2e50129a2ab30771a5b5a57f6",
];

pub const R617FH_CODE_FNV64: [u64; 14] = [
    0x9AD026CE71E0FD31,
    0x553D6302EFDBF6ED,
    0x2A6A0DC73FFD9E59,
    0x2563C6E00D92E75E,
    0xE6269B4DDF4CF483,
    0xCE1836B14A9B4056,
    0x32536AD40009AF96,
    0x48A54C2D08F5BF0E,
    0xEE15EFAE80237500,
    0xA19EC8C27B06C285,
    0x16403212676B3811,
    0x9B7C0D497F6CC97C,
    0x575EDBDD7ABED6D8,
    0xFF3D09705BA8359C,
];

pub const R617FH_CODE: [&[u8]; 14] = [
    &[
        0x51, 0x55, 0x89, 0xC1, 0xC1, 0xF9, 0x08, 0x83, 0xE1, 0x03, 0x25, 0xFF, 0x00, 0x00, 0x00,
        0x83, 0xF9, 0x03, 0x77, 0x20, 0xFF, 0x24, 0x8D, 0xE0, 0x9C, 0x57, 0x00, 0x8B, 0x0C, 0x85,
        0x84, 0x68, 0x5C, 0x00, 0x89, 0x0A, 0xBA, 0x00, 0x01, 0x00, 0x00, 0x29, 0xC2, 0x8B, 0x04,
        0x95, 0x84, 0x68, 0x5C, 0x00, 0x89, 0x03, 0x5D, 0x59, 0xC3, 0xB9, 0x00, 0x01, 0x00, 0x00,
        0x29, 0xC1, 0x8B, 0x0C, 0x8D, 0x84, 0x68, 0x5C, 0x00, 0x89, 0x0A, 0x8B, 0x04, 0x85, 0x84,
        0x68, 0x5C, 0x00, 0x89, 0xC5, 0x89, 0x03, 0xF7, 0xDD, 0x89, 0x2B, 0x5D, 0x59, 0xC3, 0x57,
        0x56, 0x8B, 0x0C, 0x85, 0x84, 0x68, 0x5C, 0x00, 0x89, 0xCE, 0x89, 0x0A, 0xF7, 0xDE, 0x89,
        0x32, 0xBA, 0x00, 0x01, 0x00, 0x00, 0x29, 0xC2, 0x8B, 0x04, 0x95, 0x84, 0x68, 0x5C, 0x00,
        0x89, 0xC7, 0x89, 0x03, 0xF7, 0xDF, 0x89, 0x3B, 0x5E, 0x5F, 0x5D, 0x59, 0xC3, 0xB9, 0x00,
        0x01, 0x00, 0x00, 0x29, 0xC1, 0x8B, 0x0C, 0x8D, 0x84, 0x68, 0x5C, 0x00, 0x89, 0x0A, 0xF7,
        0xD9, 0x89, 0x0A, 0x8B, 0x04, 0x85, 0x84, 0x68, 0x5C, 0x00, 0x89, 0x03, 0x5D, 0x59, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x18, 0x89, 0x45, 0xE8, 0x89, 0x55, 0xEC, 0x89, 0x5D, 0xF0,
        0x89, 0x4D, 0xF4, 0x83, 0x3D, 0xDC, 0xEF, 0x5C, 0x00, 0x00, 0x0F, 0x85, 0x81, 0x00, 0x00,
        0x00, 0x83, 0x3D, 0xEC, 0x4B, 0x7C, 0x00, 0x01, 0x75, 0x22, 0x83, 0x7D, 0x10, 0x00, 0x74,
        0x09, 0xC7, 0x45, 0xF8, 0x00, 0xC0, 0x00, 0x00, 0xEB, 0x07, 0xC7, 0x45, 0xF8, 0xFF, 0x3F,
        0x00, 0x00, 0x83, 0x7D, 0x10, 0x00, 0x74, 0x0C, 0x83, 0x45, 0xE8, 0x0E, 0xEB, 0x06, 0x8B,
        0x45, 0x0C, 0x89, 0x45, 0xF8, 0x8B, 0x55, 0xF0, 0x8B, 0x4D, 0xF4, 0x0F, 0xAF, 0xD1, 0x89,
        0xD0, 0xC1, 0xFA, 0x1F, 0xC1, 0xE2, 0x10, 0x1B, 0xC2, 0xC1, 0xF8, 0x10, 0x89, 0x45, 0xFC,
        0x83, 0x3D, 0xE4, 0x4C, 0x7C, 0x00, 0x0A, 0x75, 0x19, 0x83, 0x7D, 0xEC, 0x04, 0x75, 0x13,
        0xB9, 0x64, 0x00, 0x00, 0x00, 0x31, 0xD2, 0xE8, 0x44, 0x58, 0x12, 0x00, 0xF7, 0xF1, 0x83,
        0xFA, 0x32, 0x77, 0x15, 0x8B, 0x45, 0xF8, 0x8B, 0x4D, 0x08, 0x8B, 0x5D, 0xFC, 0x8B, 0x55,
        0xEC, 0x50, 0x8B, 0x45, 0xE8, 0xE8, 0xE0, 0xB1, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC2, 0x0C,
        0x00,
    ],
    &[
        0x53, 0x51, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55,
        0xF8, 0xC7, 0x45, 0xFC, 0xFF, 0xFF, 0xFF, 0xFF, 0x8B, 0x0D, 0x40, 0x94, 0x68, 0x00, 0x85,
        0xC9, 0x0F, 0x84, 0x7C, 0x00, 0x00, 0x00, 0x6A, 0x00, 0x8D, 0x55, 0xFC, 0x52, 0x6A, 0x00,
        0x6A, 0x10, 0x89, 0xC8, 0x8B, 0x09, 0x50, 0xFF, 0x51, 0x28, 0x8B, 0x45, 0xF4, 0x8B, 0x1D,
        0x00, 0x95, 0x68, 0x00, 0x39, 0xD8, 0x7D, 0x08, 0x89, 0x1D, 0x10, 0x95, 0x68, 0x00, 0xEB,
        0x1D, 0x8B, 0x45, 0xF4, 0x8B, 0x35, 0x08, 0x95, 0x68, 0x00, 0x39, 0xF0, 0x7E, 0x08, 0x89,
        0x35, 0x10, 0x95, 0x68, 0x00, 0xEB, 0x08, 0x8B, 0x45, 0xF4, 0xA3, 0x10, 0x95, 0x68, 0x00,
        0x8B, 0x45, 0xF8, 0x8B, 0x3D, 0x04, 0x95, 0x68, 0x00, 0x39, 0xF8, 0x7D, 0x08, 0x89, 0x3D,
        0x14, 0x95, 0x68, 0x00, 0xEB, 0x23, 0x8B, 0x45, 0xF8, 0x8B, 0x15, 0x0C, 0x95, 0x68, 0x00,
        0x39, 0xD0, 0x7E, 0x0E, 0x89, 0x15, 0x14, 0x95, 0x68, 0x00, 0x89, 0xEC, 0x5D, 0x5F, 0x5E,
        0x59, 0x5B, 0xC3, 0x8B, 0x45, 0xF8, 0xA3, 0x14, 0x95, 0x68, 0x00, 0x89, 0xEC, 0x5D, 0x5F,
        0x5E, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x57, 0x81, 0xEC, 0x40, 0x01, 0x00, 0x00, 0x8B, 0x15, 0xC0, 0x3A,
        0x5C, 0x00, 0x31, 0xF6, 0x83, 0xFA, 0xFF, 0x74, 0x09, 0xBF, 0x89, 0x72, 0x9E, 0x00, 0x85,
        0xF6, 0x74, 0x0E, 0x89, 0xF0, 0x81, 0xC4, 0x40, 0x01, 0x00, 0x00, 0x5F, 0x5E, 0x5A, 0x59,
        0x5B, 0xC3, 0x89, 0xE0, 0x50, 0x8B, 0x0D, 0xC0, 0x3A, 0x5C, 0x00, 0x51, 0x2E, 0xFF, 0x15,
        0x08, 0xF5, 0x58, 0x00, 0x85, 0xC0, 0x74, 0x3F, 0x8B, 0x1D, 0x80, 0x71, 0x9E, 0x00, 0x30,
        0xE4, 0xBA, 0x84, 0x71, 0x9E, 0x00, 0x88, 0xA3, 0x89, 0x72, 0x9E, 0x00, 0x89, 0xF8, 0xE8,
        0x42, 0x24, 0x00, 0x00, 0xBB, 0x04, 0x01, 0x00, 0x00, 0x8D, 0x54, 0x24, 0x2C, 0x89, 0xF8,
        0xE8, 0x42, 0x6A, 0x00, 0x00, 0x57, 0x2E, 0xFF, 0x15, 0x5C, 0xF5, 0x58, 0x00, 0x83, 0xF8,
        0xFF, 0x74, 0xA2, 0xA8, 0x10, 0x75, 0x9E, 0x89, 0xFE, 0xEB, 0x9A, 0x8B, 0x1D, 0xC0, 0x3A,
        0x5C, 0x00, 0x53, 0xBE, 0xFF, 0xFF, 0xFF, 0xFF, 0x2E, 0xFF, 0x15, 0x00, 0xF5, 0x58, 0x00,
        0x89, 0x35, 0xC0, 0x3A, 0x5C, 0x00, 0x31, 0xC0, 0x81, 0xC4, 0x40, 0x01, 0x00, 0x00, 0x5F,
        0x5E, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x8B,
        0x55, 0xFC, 0x8B, 0x45, 0xF8, 0xE8, 0x27, 0xEC, 0xFF, 0xFF, 0x8B, 0x4D, 0xF8, 0x8B, 0x55,
        0xF8, 0xC1, 0xE2, 0x02, 0x8B, 0x45, 0xF8, 0x8B, 0x1C, 0x8D, 0x58, 0x19, 0x66, 0x00, 0xC1,
        0xE0, 0x02, 0x85, 0xDB, 0x74, 0x17, 0x83, 0xBA, 0x58, 0x19, 0x66, 0x00, 0x00, 0x74, 0x0A,
        0x8B, 0x80, 0x58, 0x19, 0x66, 0x00, 0x8B, 0x00, 0xEB, 0x1E, 0x31, 0xC0, 0xEB, 0x1A, 0x83,
        0xBA, 0x50, 0x19, 0x66, 0x00, 0x00, 0x74, 0x0F, 0x8B, 0x80, 0x50, 0x19, 0x66, 0x00, 0x8B,
        0x00, 0x3B, 0x45, 0xFC, 0x75, 0x09, 0xEB, 0x43, 0x31, 0xC0, 0x3B, 0x45, 0xFC, 0x74, 0x3C,
        0x83, 0x7D, 0xFC, 0x1F, 0x75, 0x08, 0x8B, 0x55, 0xFC, 0x8B, 0x45, 0xF8, 0xEB, 0x10, 0x8B,
        0x55, 0xFC, 0x8B, 0x45, 0xF8, 0xE8, 0x5E, 0xA9, 0xF2, 0xFF, 0x8B, 0x45, 0xF8, 0x31, 0xD2,
        0xE8, 0x44, 0xAA, 0xF2, 0xFF, 0x8B, 0x55, 0xF8, 0x8B, 0x45, 0xFC, 0xE8, 0x99, 0xE2, 0xF2,
        0xFF, 0x83, 0x7D, 0xFC, 0x09, 0x75, 0x08, 0x8B, 0x45, 0xF8, 0xE8, 0xEB, 0x74, 0xF2, 0xFF,
        0x89, 0xEC, 0x5D, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x89, 0x45, 0xEC, 0x89, 0x55, 0xF0, 0x89,
        0x5D, 0xF4, 0x89, 0x4D, 0xF8, 0xC7, 0x45, 0xFC, 0x68, 0x00, 0x8B, 0x00, 0x83, 0x7D, 0xEC,
        0x01, 0x75, 0x07, 0xC7, 0x45, 0xFC, 0x70, 0x07, 0x8B, 0x00, 0x8B, 0x55, 0xF0, 0x8D, 0x04,
        0xD5, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xC1, 0xE0, 0x02, 0x03, 0x45, 0xFC, 0x8B, 0x7D,
        0xF4, 0x85, 0xFF, 0x74, 0x0A, 0x8B, 0x55, 0xF4, 0x8B, 0x12, 0x89, 0x50, 0x04, 0xEB, 0x03,
        0x89, 0x78, 0x04, 0x83, 0x7D, 0xF8, 0x00, 0x74, 0x2F, 0x8B, 0x75, 0xF8, 0x8B, 0x55, 0xF0,
        0x8D, 0x04, 0xD5, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xC1, 0xE0, 0x02, 0x03, 0x45, 0xFC,
        0xB9, 0x1C, 0x00, 0x00, 0x00, 0x8D, 0x78, 0x08, 0x57, 0x89, 0xC8, 0xC1, 0xE9, 0x02, 0xF2,
        0xA5, 0x8A, 0xC8, 0x80, 0xE1, 0x03, 0xF2, 0xA4, 0x5F, 0xEB, 0x23, 0x8B, 0x55, 0xF0, 0x8D,
        0x04, 0xD5, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xC1, 0xE0, 0x02, 0x8B, 0x4D, 0xFC, 0xBB,
        0x1C, 0x00, 0x00, 0x00, 0x01, 0xC8, 0x31, 0xD2, 0x83, 0xC0, 0x08, 0xE8, 0xDA, 0x94, 0x00,
        0x00, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xC6, 0x8B, 0x15, 0x6C, 0xEB, 0x9E, 0x00, 0x85,
        0xD2, 0x75, 0x6F, 0xBA, 0xF0, 0x00, 0x00, 0x00, 0xB8, 0x64, 0xA9, 0x5A, 0x00, 0x8B, 0x1D,
        0x98, 0x39, 0x5C, 0x00, 0xE8, 0x49, 0x6C, 0xFE, 0xFF, 0xA3, 0x6C, 0xEB, 0x9E, 0x00, 0xC7,
        0x00, 0xF0, 0x00, 0x00, 0x00, 0x8B, 0x1D, 0x6C, 0xEB, 0x9E, 0x00, 0x53, 0x6A, 0x00, 0x8B,
        0x3D, 0x70, 0xEB, 0x9E, 0x00, 0x57, 0x56, 0x8B, 0x2D, 0x54, 0xEB, 0x9E, 0x00, 0x55, 0xE8,
        0xB8, 0xC3, 0x02, 0x00, 0x89, 0xC2, 0x85, 0xC0, 0x75, 0x3D, 0xA1, 0x6C, 0xEB, 0x9E, 0x00,
        0x8B, 0x48, 0x04, 0x3B, 0x08, 0x76, 0x43, 0xE8, 0xAA, 0x6D, 0xFE, 0xFF, 0xB8, 0x64, 0xA9,
        0x5A, 0x00, 0x8B, 0x1D, 0x98, 0x39, 0x5C, 0x00, 0x89, 0xCA, 0xE8, 0xF8, 0x6B, 0xFE, 0xFF,
        0xA3, 0x6C, 0xEB, 0x9E, 0x00, 0x89, 0x08, 0xEB, 0xB1, 0x89, 0xD0, 0x31, 0xC9, 0xE8, 0x86,
        0x6D, 0xFE, 0xFF, 0x89, 0x0D, 0x6C, 0xEB, 0x9E, 0x00, 0xEB, 0x80, 0xA1, 0x6C, 0xEB, 0x9E,
        0x00, 0x31, 0xF6, 0xE8, 0x72, 0x6D, 0xFE, 0xFF, 0x89, 0x35, 0x6C, 0xEB, 0x9E, 0x00, 0x89,
        0xD0, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x66,
        0x83, 0x78, 0x1A, 0x64, 0x0F, 0x84, 0x91, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0x8B, 0x40,
        0x16, 0xC1, 0xF8, 0x10, 0x8B, 0x55, 0xF8, 0x8B, 0x52, 0x18, 0xC1, 0xFA, 0x10, 0x01, 0xC2,
        0x8D, 0x04, 0xD5, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xC1, 0xE0, 0x02, 0x29, 0xD0, 0xBA,
        0x34, 0xDB, 0x68, 0x00, 0xC1, 0xE0, 0x03, 0x01, 0xC2, 0x89, 0x55, 0xFC, 0x8B, 0x45, 0xFC,
        0x8B, 0x50, 0x28, 0xC1, 0xFA, 0x10, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0,
        0x89, 0xC2, 0xC1, 0xFA, 0x1F, 0xC1, 0xE2, 0x02, 0x1B, 0xC2, 0xC1, 0xF8, 0x02, 0x8B, 0x55,
        0xFC, 0x8B, 0x52, 0x26, 0xC1, 0xFA, 0x10, 0x01, 0xC2, 0x89, 0x15, 0x30, 0x1B, 0x82, 0x00,
        0x8B, 0x45, 0xFC, 0x8B, 0x50, 0x2A, 0xC1, 0xFA, 0x10, 0x89, 0xD0, 0xC1, 0xFA, 0x1F, 0x2B,
        0xC2, 0xD1, 0xF8, 0x8B, 0x55, 0xFC, 0x8B, 0x52, 0x24, 0xC1, 0xFA, 0x10, 0x01, 0xC2, 0x89,
        0x15, 0x34, 0x1B, 0x82, 0x00, 0x89, 0xD3, 0x31, 0xC0, 0x8B, 0x15, 0x30, 0x1B, 0x82, 0x00,
        0xE8, 0xF6, 0xC0, 0x05, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0xC7, 0x05, 0xDC, 0xEF, 0x5C, 0x00, 0x01, 0x00, 0x00,
        0x00, 0xE8, 0x1B, 0x04, 0x00, 0x00, 0xB8, 0x04, 0x00, 0x00, 0x00, 0xE8, 0x21, 0x05, 0x00,
        0x00, 0x85, 0xC0, 0x74, 0x0A, 0xB8, 0x04, 0x00, 0x00, 0x00, 0xE8, 0xB3, 0x09, 0x00, 0x00,
        0xB8, 0x05, 0x00, 0x00, 0x00, 0xE8, 0x09, 0x05, 0x00, 0x00, 0x85, 0xC0, 0x74, 0x0A, 0xB8,
        0x05, 0x00, 0x00, 0x00, 0xE8, 0x9B, 0x09, 0x00, 0x00, 0xE8, 0x46, 0x34, 0xFF, 0xFF, 0x6A,
        0x00, 0x6A, 0x00, 0x6A, 0x00, 0x31, 0xC9, 0x31, 0xDB, 0x6A, 0x00, 0x31, 0xD2, 0x31, 0xC0,
        0xE8, 0xD1, 0x0D, 0x00, 0x00, 0xA1, 0x54, 0xF2, 0x5C, 0x00, 0x31, 0xD2, 0xE8, 0x25, 0xCA,
        0x11, 0x00, 0x8B, 0x0D, 0xEC, 0x4B, 0x7C, 0x00, 0x83, 0xF9, 0x01, 0x75, 0x20, 0x51, 0x6A,
        0x00, 0x6A, 0x00, 0x31, 0xDB, 0x31, 0xD2, 0x6A, 0x00, 0x31, 0xC0, 0x31, 0xC9, 0xE8, 0xA6,
        0x0D, 0x00, 0x00, 0xA1, 0x5C, 0xF2, 0x5C, 0x00, 0x31, 0xD2, 0xE8, 0xFA, 0xC9, 0x11, 0x00,
        0x80, 0x3D, 0xF1, 0xEB, 0x5A, 0x00, 0x00, 0x74, 0x09, 0x31, 0xD2, 0x31, 0xC0, 0xE8, 0xB8,
        0x10, 0xFF, 0xFF, 0x31, 0xC0, 0xE8, 0xE1, 0xC1, 0x11, 0x00, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0xA0, 0x00, 0x00, 0x00, 0x81, 0xED, 0x82, 0x00,
        0x00, 0x00, 0x89, 0x45, 0x76, 0x8D, 0x5D, 0x4E, 0x31, 0xD2, 0x31, 0xC0, 0xE8, 0x10, 0x14,
        0x00, 0x00, 0x89, 0x45, 0x7A, 0x83, 0x7D, 0x7A, 0x00, 0x75, 0x07, 0x31, 0xC0, 0xE9, 0x7A,
        0x00, 0x00, 0x00, 0x8B, 0x45, 0x52, 0x8B, 0x55, 0x76, 0x89, 0x02, 0x8B, 0x45, 0x52, 0xFF,
        0x45, 0x52, 0x8D, 0x5D, 0x4E, 0x31, 0xD2, 0x31, 0xC0, 0xE8, 0x56, 0x13, 0x00, 0x00, 0x89,
        0x45, 0x7A, 0x83, 0x7D, 0x7A, 0x00, 0x75, 0x0C, 0x31, 0xC0, 0x8D, 0xA5, 0x82, 0x00, 0x00,
        0x00, 0x5D, 0x5A, 0x5B, 0xC3, 0x8B, 0x45, 0x76, 0xE8, 0x79, 0xEF, 0xFF, 0xFF, 0x89, 0x45,
        0x7A, 0x8D, 0x55, 0xE2, 0x8D, 0x45, 0x7E, 0xE8, 0x8B, 0xF2, 0xFF, 0xFF, 0x89, 0x45, 0x7A,
        0x83, 0x7D, 0x7A, 0x00, 0x74, 0x27, 0x83, 0x7D, 0x0E, 0x00, 0x74, 0x14, 0x8B, 0x55, 0xE2,
        0x8B, 0x45, 0x76, 0x8B, 0x00, 0xE8, 0x2F, 0x00, 0x00, 0x00, 0x89, 0x45, 0x7A, 0x83, 0x7D,
        0x7A, 0x00, 0x8D, 0x55, 0xE2, 0x8D, 0x45, 0x7E, 0xE8, 0x0D, 0xF4, 0xFF, 0xFF, 0xEB, 0xD0,
        0xB8, 0x01, 0x00, 0x00, 0x00, 0x8D, 0xA5, 0x82, 0x00, 0x00, 0x00, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x83,
        0x7D, 0xF0, 0x00, 0x74, 0x09, 0xC7, 0x45, 0xFC, 0x84, 0x4B, 0x7C, 0x00, 0xEB, 0x07, 0xC7,
        0x45, 0xFC, 0x30, 0x4B, 0x7C, 0x00, 0xBA, 0x48, 0x01, 0x00, 0x00, 0xB8, 0x48, 0xB4, 0x72,
        0x00, 0xE8, 0xE9, 0xAE, 0x0A, 0x00, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x10, 0xE8, 0x72, 0x5B,
        0xFD, 0xFF, 0x8B, 0x00, 0x89, 0x45, 0xF4, 0x8B, 0x15, 0xDC, 0x4C, 0x7C, 0x00, 0x68, 0x4C,
        0xB4, 0x72, 0x00, 0x8B, 0x45, 0xFC, 0xB9, 0x48, 0xB4, 0x72, 0x00, 0xBB, 0x50, 0xB4, 0x72,
        0x00, 0x8B, 0x40, 0x50, 0xE8, 0x7D, 0x3D, 0xFB, 0xFF, 0x89, 0x45, 0xF8, 0xB9, 0x14, 0x00,
        0x00, 0x00, 0xBF, 0xF8, 0xB4, 0x72, 0x00, 0xBE, 0x64, 0xB4, 0x72, 0x00, 0x68, 0x7C, 0xB5,
        0x72, 0x00, 0xF3, 0xA5, 0x68, 0x78, 0xB5, 0x72, 0x00, 0xB9, 0x0A, 0x00, 0x00, 0x00, 0xBF,
        0x48, 0xB5, 0x72, 0x00, 0xBE, 0xB4, 0xB4, 0x72, 0x00, 0xBB, 0x70, 0xB5, 0x72, 0x00, 0xBA,
        0xB4, 0xB4, 0x72, 0x00, 0xF3, 0xA5, 0xA1, 0x40, 0x4B, 0x7C, 0x00, 0xB9, 0x74, 0xB5, 0x72,
        0x00, 0xE8, 0x55, 0xF8, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x89, 0xC1, 0x89, 0xD3, 0x83, 0x3D, 0xA8, 0x6C, 0x9E, 0x00, 0x00, 0x74, 0x2A,
        0x85, 0xC9, 0x75, 0x2F, 0x8B, 0x0D, 0xA0, 0x6C, 0x9E, 0x00, 0x8D, 0x43, 0x03, 0x83, 0xF8,
        0x06, 0x77, 0x64, 0xFF, 0x24, 0x85, 0xC0, 0x68, 0x54, 0x00, 0xB8, 0xF1, 0xFF, 0xFF, 0xFF,
        0x50, 0x51, 0x2E, 0xFF, 0x15, 0x48, 0xF6, 0x58, 0x00, 0x59, 0x5B, 0xC3, 0x31, 0xC0, 0xE8,
        0x20, 0xFC, 0xFF, 0xFF, 0xEB, 0xCD, 0x83, 0xF9, 0xFF, 0x74, 0x11, 0x8B, 0x09, 0x8D, 0x43,
        0x03, 0x83, 0xF8, 0x06, 0x77, 0x34, 0xFF, 0x24, 0x85, 0xC0, 0x68, 0x54, 0x00, 0x2E, 0xFF,
        0x15, 0x48, 0xF5, 0x58, 0x00, 0x89, 0xC1, 0x8D, 0x43, 0x03, 0x83, 0xF8, 0x06, 0x77, 0x1C,
        0xFF, 0x24, 0x85, 0xC0, 0x68, 0x54, 0x00, 0xB8, 0x0F, 0x00, 0x00, 0x00, 0xEB, 0xB6, 0xB8,
        0x02, 0x00, 0x00, 0x00, 0xEB, 0xAF, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xEB, 0xA8, 0x31, 0xC0,
        0x50, 0x51, 0x2E, 0xFF, 0x15, 0x48, 0xF6, 0x58, 0x00, 0x59, 0x5B, 0xC3, 0xB8, 0xFF, 0xFF,
        0xFF, 0xFF, 0x50, 0x51, 0x2E, 0xFF, 0x15, 0x48, 0xF6, 0x58, 0x00, 0x59, 0x5B, 0xC3, 0xB8,
        0xFE, 0xFF, 0xFF, 0xFF, 0x50, 0x51, 0x2E, 0xFF, 0x15, 0x48, 0xF6, 0x58, 0x00, 0x59, 0x5B,
        0xC3,
    ],
    &[
        0x53, 0x51, 0x56, 0x57, 0x89, 0xC3, 0x8B, 0x35, 0x7C, 0x44, 0x5C, 0x00, 0x31, 0xC9, 0x39,
        0xF0, 0x7C, 0x4E, 0x3B, 0x05, 0x84, 0x44, 0x5C, 0x00, 0x7D, 0x46, 0x3B, 0x15, 0x80, 0x44,
        0x5C, 0x00, 0x7C, 0x3E, 0x3B, 0x15, 0x88, 0x44, 0x5C, 0x00, 0x7D, 0x36, 0xA1, 0x9C, 0x44,
        0x5C, 0x00, 0x8B, 0x35, 0xA0, 0x44, 0x5C, 0x00, 0x8B, 0x14, 0x90, 0x8B, 0x3C, 0x9E, 0xA1,
        0x90, 0x44, 0x5C, 0x00, 0x01, 0xFA, 0x01, 0xC2, 0xA0, 0x8C, 0x44, 0x5C, 0x00, 0x3C, 0x0F,
        0x73, 0x1A, 0x3C, 0x04, 0x72, 0x0F, 0x77, 0x2F, 0xF6, 0xC3, 0x01, 0x74, 0x32, 0x8A, 0x0A,
        0xC1, 0xF9, 0x04, 0x83, 0xE1, 0x0F, 0x89, 0xC8, 0x5F, 0x5E, 0x59, 0x5B, 0xC3, 0x76, 0x08,
        0x3C, 0x18, 0x73, 0x0B, 0x3C, 0x10, 0x75, 0xEF, 0x31, 0xC9, 0x66, 0x8B, 0x0A, 0xEB, 0xE8,
        0x76, 0x1C, 0x3C, 0x20, 0x75, 0xE2, 0x8B, 0x0A, 0xEB, 0xDE, 0x3C, 0x08, 0x75, 0xDA, 0x8A,
        0x0A, 0xEB, 0xD6, 0x8A, 0x0A, 0x83, 0xE1, 0x0F, 0x89, 0xC8, 0x5F, 0x5E, 0x59, 0x5B, 0xC3,
        0xB9, 0x03, 0x00, 0x00, 0x00, 0x89, 0xD0, 0x8B, 0x44, 0x01, 0xFC, 0xF7, 0xD9, 0x8D, 0x0C,
        0xCD, 0x20, 0x00, 0x00, 0x00, 0xD3, 0xE8, 0x89, 0xC1, 0x89, 0xC8, 0x5F, 0x5E, 0x59, 0x5B,
        0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x50,
        0x64, 0x89, 0x15, 0x38, 0xEF, 0x5A, 0x00, 0x8B, 0x45, 0xFC, 0xD9, 0x40, 0x68, 0xD8, 0x4D,
        0x0C, 0xD9, 0x1D, 0x30, 0xEF, 0x5A, 0x00, 0x8B, 0x45, 0xFC, 0xD9, 0x40, 0x6C, 0xD8, 0x4D,
        0x0C, 0xD9, 0xE8, 0xD9, 0xC9, 0xD9, 0x1D, 0x34, 0xEF, 0x5A, 0x00, 0xD8, 0x05, 0x30, 0xEF,
        0x5A, 0x00, 0xD9, 0x05, 0x34, 0xEF, 0x5A, 0x00, 0xD9, 0xC9, 0xD9, 0x5D, 0xF4, 0xD8, 0x5D,
        0xF4, 0xDF, 0xE0, 0x9E, 0x76, 0x07, 0xA1, 0x34, 0xEF, 0x5A, 0x00, 0xEB, 0x03, 0x8B, 0x45,
        0xF4, 0x89, 0x45, 0xF8, 0xD9, 0x45, 0xF8, 0xD8, 0x25, 0x30, 0xEF, 0x5A, 0x00, 0xD9, 0xE8,
        0xDE, 0xF1, 0x8B, 0x45, 0xF8, 0xA3, 0x34, 0xEF, 0x5A, 0x00, 0xD9, 0x1D, 0x3C, 0xEF, 0x5A,
        0x00, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x78, 0xA3, 0xB4, 0xF1, 0x64, 0x00, 0x8B, 0x45, 0xFC,
        0x83, 0x78, 0x7C, 0x00, 0x74, 0x0C, 0xC7, 0x05, 0x40, 0xEF, 0x5A, 0x00, 0x00, 0x00, 0x80,
        0xBF, 0xEB, 0x0A, 0xC7, 0x05, 0x40, 0xEF, 0x5A, 0x00, 0x00, 0x00, 0x80, 0x3F, 0x8B, 0x45,
        0x10, 0x89, 0x45, 0xF0, 0x8B, 0x45, 0xF0, 0xFF, 0x45, 0xF0, 0x89, 0xEC, 0x5D, 0x5A, 0xC2,
        0x08, 0x00,
    ],
];

pub const R617FH_DIRECT_CALLS: [&[(u8, u32)]; 14] = [
    &[],
    &[(127, 0x005474D8), (155, 0x0042CE90)],
    &[],
    &[(89, 0x0054D020), (105, 0x00551630)],
    &[
        (20, 0x00511DF0),
        (125, 0x0043DB90),
        (135, 0x0043DC80),
        (146, 0x004414E0),
        (160, 0x0043A740),
    ],
    &[(161, 0x00546C10)],
    &[
        (34, 0x00545990),
        (74, 0x0058B127),
        (97, 0x00545B30),
        (115, 0x00545990),
        (133, 0x00545B30),
        (153, 0x00545B30),
    ],
    &[(165, 0x004EC710)],
    &[
        (16, 0x0042E790),
        (26, 0x0042E8A0),
        (40, 0x0042ED40),
        (50, 0x0042E8A0),
        (64, 0x0042ED40),
        (69, 0x004217F0),
        (90, 0x0042F190),
        (102, 0x0054ADF0),
        (133, 0x0042F190),
        (145, 0x0054ADF0),
        (163, 0x0041F4C0),
        (170, 0x0054A5F0),
    ],
    &[
        (27, 0x004536F0),
        (69, 0x00453660),
        (98, 0x004512A0),
        (112, 0x004515C0),
        (140, 0x00452380),
        (158, 0x00451770),
    ],
    &[
        (46, 0x00547C8C),
        (57, 0x00472920),
        (94, 0x00450B50),
        (166, 0x0049C670),
    ],
    &[(59, 0x00546540)],
    &[],
    &[],
];

// ===========================================================================
// Dump-derived tables / globals quoted by the tests below.
// Every value here was read through `tools/research/dump_align_kit.py`; the
// seven-dump order is `R617FH_DUMPS`.
// ===========================================================================

// --- 0x00579CF0: 257-dword sine table at 0x005C6884 (identical in 7/7 dumps).
pub const R617FH_TRIG_TABLE_LEN: usize = 257;
pub const R617FH_TRIG_TABLE_5C6884: u32 = 0x005C_6884;
pub const R617FH_TRIG_TABLE_HEAD: [u32; 8] = [
    0x0000, 0x0192, 0x0324, 0x04B6, 0x0648, 0x07DA, 0x096C, 0x0AFE,
];
pub const R617FH_TRIG_64: u32 = 0x61F7;
pub const R617FH_TRIG_128: u32 = 0xB504;
pub const R617FH_TRIG_192: u32 = 0xEC83;
pub const R617FH_TRIG_255: u32 = 0xFFFE;
pub const R617FH_TRIG_256: u32 = 0x10000;

// --- 0x00421C10: gate globals.
pub const R617FH_421C10_5CEFDC: [u32; 7] = [0, 0, 0, 0, 0, 0, 1];
pub const R617FH_421C10_7C4BEC: [u32; 7] = [0; 7];
pub const R617FH_421C10_7C4CE4: [u32; 7] = [0; 7];

// --- 0x0046D630: fSwap object and the clamped cursor globals.
pub const R617FH_46D630_FSWAP: [u32; 7] = [
    0x0DD8_A6BC,
    0x181B_4834,
    0x1819_BADC,
    0x181A_9154,
    0x1818_EE74,
    0x181A_A0F4,
    0x17FB_53D4,
];
pub const R617FH_46D630_MIN_X: [u32; 7] = [0; 7];
pub const R617FH_46D630_MIN_Y: [u32; 7] = [0; 7];
pub const R617FH_46D630_MAX_X: [u32; 7] = [3840, 3840, 3840, 3840, 3840, 640, 3840];
pub const R617FH_46D630_MAX_Y: [u32; 7] = [2160, 2160, 2160, 2160, 2160, 480, 2160];
pub const R617FH_46D630_CUR_X: [u32; 7] = [365, 365, 365, 365, 365, 359, 339];
pub const R617FH_46D630_CUR_Y: [u32; 7] = [460, 460, 460, 460, 460, 202, 464];

// --- 0x0054AB80: find-handle / wildcard index / path buffers.
pub const R617FH_54AB80_FIND_HANDLE: [u32; 7] = [0xFFFF_FFFF; 7];
pub const R617FH_54AB80_INDEX: [u32; 7] = [0; 7];
pub const R617FH_54AB80_PATTERN_FIRST: [u8; 7] = [0; 7];
pub const R617FH_54AB80_BUF_FIRST: [u8; 7] = [0; 7];

// --- 0x005131B0: per-slot pointer tables at 0x00661950 / 0x00661958.
pub const R617FH_5131B0_661950_0: [u32; 7] = [
    0x0065_B030,
    0x0065_B030,
    0x0065_B030,
    0x0065_B030,
    0x0065_B030,
    0,
    0x0065_B030,
];
pub const R617FH_5131B0_661958_0: [u32; 7] = [0, 0, 0, 0, 0, 0, 0x0065_F1D0];
pub const R617FH_5131B0_950_2_PAUSE: u32 = 0x0065_F1D0;
pub const R617FH_5131B0_VAL_950: u32 = 2;
pub const R617FH_5131B0_VAL_958_PAUSE: u32 = 0x17;

// --- 0x0053D690: two 50-entry x 36-byte tables at 0x008B0068 / 0x008B0770.
pub const R617FH_53D690_BASE_0: u32 = 0x008B_0068;
pub const R617FH_53D690_BASE_1: u32 = 0x008B_0770;
pub const R617FH_53D690_ENTRY_SIZE: u32 = 36;
pub const R617FH_53D690_ENTRY_COUNT: usize = 50;
pub const R617FH_53D690_PAYLOAD: usize = 28;
pub const R617FH_53D690_ENTRY0: [u32; 9] = [
    1,
    6,
    0x3F80_0000,
    0,
    0x3F80_0000,
    0x3F80_0000,
    0x3F80_0000,
    0x3F80_0000,
    0x3F80_0000,
];
pub const R617FH_53D690_ENTRY1_ID: u32 = 3;

// --- 0x0055ED20: tapiLineDevCaps buffer retry loop.
pub const R617FH_55ED20_TAG_PTR: u32 = 0x005A_A964;
pub const R617FH_55ED20_TAG: &[u8] = b"tapiLineDevCaps\0";
pub const R617FH_55ED20_SIZE: u32 = 240;
pub const R617FH_55ED20_9EEB6C: [u32; 7] = [0; 7];
pub const R617FH_55ED20_9EEB54: [u32; 7] = [0; 7];
pub const R617FH_55ED20_9EEB70: [u32; 7] = [0; 7];
pub const R617FH_55ED20_5C3998: [u32; 7] = [0; 7];

// --- 0x00490570: grid cell 70 dwords each at 0x0068DB34, global outputs.
pub const R617FH_490570_GRID_BASE: u32 = 0x0068_DB34;
pub const R617FH_490570_CELL_DWORDS: usize = 70;
pub const R617FH_490570_821B30: [u32; 7] = [365, 365, 365, 365, 365, 359, 56];
pub const R617FH_490570_821B34: [u32; 7] = [460, 460, 460, 460, 460, 202, 103];
// pairfinal grid cells 0/1 (dwords 0..12); identical in 6/7 dumps (dialog differs).
pub const R617FH_490570_CELL0: [u32; 12] = [
    0x4, 0, 0x48, 0x0A0140, 0, 0, 0x7166B8, 0, 0, 0x0A0001, 0x640140, 0x1D,
];
pub const R617FH_490570_CELL1: [u32; 12] = [
    0x6, 0, 0x40, 0x1B80040, 0, 0, 0x7166C9, 0, 0, 0x1B50001, 0x650030, 0x17,
];

// --- 0x0042E360: init routine globals.
pub const R617FH_42E360_5CF254: [u32; 7] = [1022, 1022, 1022, 1022, 1022, 0, 1184];
pub const R617FH_42E360_5CF25C: [u32; 7] = [
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0,
    0xFFFF_FFFF,
];
pub const R617FH_42E360_5AEBF1: [u8; 7] = [1; 7];
pub const R617FH_42E360_7C4BEC: [u32; 7] = [0; 7];
pub const R617FH_42E360_5CEFDC: [u32; 7] = [0, 0, 0, 0, 0, 0, 1];

// --- 0x0049CD70: the two 0x54-byte blocks, the 0x148-byte zeroed globals region.
pub const R617FH_49CD70_BLOCK_A: [u32; 24] = [
    0x65766952, 0x00310072, 0, 0x10, 0xA, 0, 1, 0, 0x80D2CFC6, 0, 0, 0, 0, 0x3F800000, 0,
    0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 1, 0, 0, 0,
];
pub const R617FH_49CD70_BLOCK_B: [u32; 24] = [
    0, 0, 0, 6, 0, 0, 1, 0, 0x7F0083A0, 0, 0, 0, 1, 0x3F800000, 0, 0x3F800000, 0x3F800000,
    0x3F800000, 0x3F800000, 0x3F800000, 0, 0, 0, 0,
];
pub const R617FH_49CD70_7C4CDC: [u32; 7] = [0; 7];
pub const R617FH_49CD70_7C4B40: [u32; 7] = [10; 7];
pub const R617FH_49CD70_GLOBAL_BASE: u32 = 0x0072_B448;
pub const R617FH_49CD70_GLOBAL_LEN: usize = 0x148;
// Offsets inside the 0x148-byte zeroed region (0x72B448 + off).
pub const R617FH_49CD70_OFF_B4: usize = 0x6C; // 0x72B4B4
pub const R617FH_49CD70_OFF_F8: usize = 0xB0; // 0x72B4F8
pub const R617FH_49CD70_OFF_548: usize = 0x100; // 0x72B548
pub const R617FH_49CD70_OFF_570: usize = 0x128; // 0x72B570
pub const R617FH_49CD70_OFF_574: usize = 0x12C; // 0x72B574
pub const R617FH_49CD70_OFF_578: usize = 0x130; // 0x72B578
pub const R617FH_49CD70_OFF_57C: usize = 0x134; // 0x72B57C

// --- 0x005468E0: thread priority switch.
pub const R617FH_5468E0_9E6CA8: [u32; 7] = [1; 7];
pub const R617FH_5468E0_9E6CA0: [u32; 7] = [1000, 448, 440, 448, 468, 424, 420];
pub const R617FH_5468E0_JUMP: [u32; 7] = [
    0x0054_6908,
    0x0054_6984,
    0x0054_6973,
    0x0054_6965,
    0x0054_695E,
    0x0054_6957,
    0x0054_6950,
];
pub const R617FH_5468E0_IAT_SET_PRIORITY: [u32; 7] = [
    0x761A_0960,
    0x761A_0960,
    0x761A_0960,
    0x761A_0960,
    0x761A_0960,
    0x7673_0960,
    0x7673_0960,
];
pub const R617FH_5468E0_IAT_GET_CURRENT: [u32; 7] = [
    0x7619_EA50,
    0x7619_EA50,
    0x7619_EA50,
    0x7619_EA50,
    0x7619_EA50,
    0x7672_EA50,
    0x7672_EA50,
];

// --- 0x00568C00: 16-bit pixel surface view (bounds are all zero in the 7 dumps).
pub const R617FH_568C00_MIN_X: [u32; 7] = [0; 7];
pub const R617FH_568C00_MIN_Y: [u32; 7] = [0; 7];
pub const R617FH_568C00_MAX_X: [u32; 7] = [0; 7];
pub const R617FH_568C00_MAX_Y: [u32; 7] = [0; 7];
pub const R617FH_568C00_BASE: [u32; 7] = [0; 7];
pub const R617FH_568C00_COL_PTR: [u32; 7] = [0; 7];
pub const R617FH_568C00_ROW_PTR: [u32; 7] = [
    0x052E_0830,
    0x0295_0830,
    0x02A0_0830,
    0x0297_0830,
    0x0295_0830,
    0x0295_0830,
    0x028D_0830,
];
pub const R617FH_568C00_FORMAT: [u8; 7] = [16; 7];
pub const R617FH_568C00_ROW_HEAD: [u32; 8] = [0, 2, 4, 6, 8, 10, 12, 14];

// --- 0x004337D0: projection range setup globals (bit patterns of f32).
pub const R617FH_4337D0_5AEF30: [u32; 7] = [0x4120_0000; 7];
pub const R617FH_4337D0_5AEF34: [u32; 7] = [0x41A0_0000; 7];
pub const R617FH_4337D0_5AEF38: [u32; 7] = [0x3F80_0000; 7];
pub const R617FH_4337D0_5AEF3C: [u32; 7] = [0x3DCC_CCCD; 7];
pub const R617FH_4337D0_5AEF40: [u32; 7] = [0x3F80_0000; 7];
pub const R617FH_4337D0_64F1B4: [u32; 7] = [0; 7];

// ===========================================================================
// Shared helper: decode the `call rel32` target at `off` in a dumped body.
// ===========================================================================

pub fn r617fh_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let end = off.checked_add(5)?;
    if code.get(off..end)?.first() != Some(&0xE8) {
        return None;
    }
    let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
    Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
}

// ===========================================================================
// 0x00579CF0 -- 165 B: quadrant sine/cosine table lookup.
// ===========================================================================

/// `sub_579CF0` @ 0x00579CF0 (a1 in eax, a2 in edx, a3 in ebx).
///
/// `quad = (a1 >> 8) & 3`, `low = a1 & 0xFF`; the table is the 257-dword sine
/// table at 0x005C6884 (0 .. 0x10000).  Each quadrant writes `*a2`, `*a3` and
/// returns the negated/un-negated complement:
///   q0: (+T[low], +T[256-low], ret T[256-low])
///   q1: (+T[256-low], -T[low], ret T[low])
///   q2: (-T[low], -T[256-low], ret T[256-low])
///   q3: (-T[256-low], +T[low], ret T[low])
pub fn r617fh_579cf0(
    a1: i32,
    mut table: impl FnMut(u32) -> i32,
    a2: &mut i32,
    a3: &mut i32,
) -> i32 {
    let quad = ((a1 >> 8) & 3) as u32;
    let low = (a1 & 0xff) as u32;
    let t_low = table(low);
    let t_comp = table(256 - low);
    let (v2, v3, result) = match quad {
        0 => (t_low, t_comp, t_comp),
        1 => (t_comp, t_low.wrapping_neg(), t_low),
        2 => (t_low.wrapping_neg(), t_comp.wrapping_neg(), t_comp),
        _ => (t_comp.wrapping_neg(), t_low, t_low),
    };
    *a2 = v2;
    *a3 = v3;
    result
}

// ===========================================================================
// 0x00421C10 -- 166 B: sound dispatch gate with 7C4BEC / 7C4CE4 switches.
// ===========================================================================

/// `sub_421C10` @ 0x00421C10 (a1=eax, a2=edx, a3=ecx, a4=ebx, a5=stack).
///
/// If `dword_5CEFDC != 0` return `a1` immediately.  Otherwise:
///   * `v9 = a4`; when `dword_7C4BEC == 1`: `v9 = a5 != 0 ? 0xC000 : 0x3FFF`, and
///     when `a5 != 0` also `a1 += 14`;
///   * `v = (int64)(a4 * a3) / 65536` (signed, truncating);
///   * when `dword_7C4CE4 == 10 && a2 == 4`: `r = sub_5474D8(100,0)` (u64); if
///     `r % 100 > 50` return `(u32)(r / 100)` (no sound call);
///   * otherwise tail-call `sub_42CE90(a1, a2, a3, v, v9)`.
pub fn r617fh_421c10(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    g_5cefdc: u32,
    g_7c4bec: u32,
    g_7c4ce4: u32,
    mut prng: impl FnMut() -> u64,
    mut call_42ce90: impl FnMut(i32, i32, i32, i32, i32) -> i32,
) -> i32 {
    if g_5cefdc != 0 {
        return a1;
    }
    let mut a1 = a1;
    let mut v9 = a4;
    if g_7c4bec == 1 {
        if a5 != 0 {
            v9 = 0xc000;
            a1 = a1.wrapping_add(14);
        } else {
            v9 = 0x3fff;
        }
    }
    // `imul edx, ecx` keeps only the low 32 bits of the product; the following
    // cdq/shl 16/sbb/sar 16 sequence is a signed truncating division by 65536.
    let v = a4.wrapping_mul(a3) / 65536;
    if g_7c4ce4 == 10 && a2 == 4 {
        let r = prng();
        if (r % 100) > 50 {
            return (r / 100) as i32;
        }
    }
    call_42ce90(a1, a2, a3, v, v9)
}

// ===========================================================================
// 0x0046D630 -- 169 B: clamp the cursor to the current display rectangle.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R617fh46d630State {
    pub min_x: i32,
    pub max_x: i32,
    pub min_y: i32,
    pub max_y: i32,
    pub cur_x: i32,
    pub cur_y: i32,
}

/// `sub_46D630` @ 0x0046D630 (a1 in eax, a2 in edx).
///
/// When `fSwap` (0x689440) is null, return `a1` unchanged.  Otherwise call its
/// vtable slot `[vtable+0x28](fSwap, 16, 0, &v4, 0)` (`v4` starts at -1 and is
/// never read afterwards), clamp `a1` into `[689500, 689508]` -> `689510`, clamp
/// `a2` into `[689504, 68950C]` -> `689514`, and return `a2`.
pub fn r617fh_46d630(
    st: &mut R617fh46d630State,
    swap_obj: u32,
    a1: i32,
    a2: i32,
    mut query_mode: impl FnMut(u32, u32, u32) -> i32,
) -> i32 {
    if swap_obj == 0 {
        return a1;
    }
    let _v4 = query_mode(swap_obj, 16, 0);
    st.cur_x = if a1 < st.min_x {
        st.min_x
    } else if a1 > st.max_x {
        st.max_x
    } else {
        a1
    };
    st.cur_y = if a2 < st.min_y {
        st.min_y
    } else if a2 > st.max_y {
        st.max_y
    } else {
        a2
    };
    a2
}

// ===========================================================================
// 0x0054AB80 -- 170 B: FindNextFileA wrapper that builds a path.
// ===========================================================================

/// `sub_54AB80` @ 0x0054AB80.
///
/// `find_handle` is `dword_5C3AC0` (-1 == no search active -> false without a
/// single call).  Each successful `FindNextFileA(handle, &finddata)`:
///   * `buf[index] = 0` (`index = dword_9E7180`);
///   * `strncpy_(buf, 0x9E7184, index)` (n == index, not 0x104!);
///   * `strncat_(buf, finddata.cFileName, 0x104)`;
///   * `attrs = GetFileAttributesA(buf)`; accept iff `attrs != -1 && !(attrs & 0x10)`.
/// On `FindNextFileA == 0`: `FindClose(handle); handle = -1; return false`.
/// `find_next` fills the cFileName bytes; `get_attrs` receives the NUL-terminated
/// path slice (without the NUL).
pub fn r617fh_54ab80(
    find_handle: &mut u32,
    index: usize,
    pattern: &[u8],
    buf: &mut [u8],
    mut find_next: impl FnMut(u32, &mut Vec<u8>) -> bool,
    mut close: impl FnMut(u32),
    mut get_attrs: impl FnMut(&[u8]) -> i32,
) -> bool {
    if *find_handle == u32::MAX {
        return false;
    }
    loop {
        let mut name = Vec::new();
        if !find_next(*find_handle, &mut name) {
            close(*find_handle);
            *find_handle = u32::MAX;
            return false;
        }
        let n = index.min(buf.len());
        for (i, slot) in buf.iter_mut().enumerate().take(n) {
            *slot = if i < pattern.len() { pattern[i] } else { 0 };
        }
        // strncat_(buf, name, 0x104): append at the first NUL, then NUL-terminate.
        let mut at = buf[..n].iter().position(|&b| b == 0).unwrap_or(n);
        let mut copied = 0usize;
        for &b in name.iter() {
            if b == 0 || copied >= 0x104 || at >= buf.len() {
                break;
            }
            buf[at] = b;
            at += 1;
            copied += 1;
        }
        if at < buf.len() {
            buf[at] = 0;
        }
        let attrs = get_attrs(&buf[..at]);
        if attrs != -1 && (attrs & 0x10) == 0 {
            return true;
        }
    }
}

// ===========================================================================
// 0x005131B0 -- 171 B: per-slot pointer value read, then state transition.
// ===========================================================================

/// `sub_5131B0` @ 0x005131B0 (a1 in eax, a2 in edx, a3/a4 on the x87 stack).
///
/// `sub_511DF0(a1, a2)` runs first.  Then the slot value is read from
/// `dword_661958[a1]` if that pointer is non-null, else from
/// `dword_661950[a1]` if non-null, else 0.  If it equals `a2` the value is
/// returned.  Otherwise:
///   * `a2 == 31` -> `sub_43DC80(a1, 31)`;
///   * else       -> `sub_43DB90(a1, a2)` then `sub_43DC80(a1, 0)`;
///   * `result = sub_4414E0(a2, a1)`; if `a2 == 9` return `sub_43A740(a1)`.
pub fn r617fh_5131b0(
    a1: u32,
    a2: u32,
    p958: u32,
    p950: u32,
    mut read_u32: impl FnMut(u32) -> u32,
    mut call_511df0: impl FnMut(u32, u32),
    mut call_43db90: impl FnMut(u32, u32),
    mut call_43dc80: impl FnMut(u32, u32),
    mut call_4414e0: impl FnMut(u32, u32) -> i32,
    mut call_43a740: impl FnMut(u32) -> i32,
) -> i32 {
    call_511df0(a1, a2);
    let value = if p958 != 0 {
        read_u32(p958)
    } else if p950 != 0 {
        read_u32(p950)
    } else {
        0
    };
    if value == a2 {
        return value as i32;
    }
    if a2 == 31 {
        call_43dc80(a1, 31);
    } else {
        call_43db90(a1, a2);
        call_43dc80(a1, 0);
    }
    let result = call_4414e0(a2, a1);
    if a2 == 9 {
        return call_43a740(a1);
    }
    result
}

// ===========================================================================
// 0x0053D690 -- 172 B: 50 x 36-byte tables, store id + 28-byte payload.
// ===========================================================================

/// `sub_53D690` @ 0x0053D690 (a1=eax, a2=edx, a3=ecx, a4=ebx).
///
/// Base is `0x008B0770` iff `a1 == 1`, else `0x008B0068`; entry = base + 36*a2.
/// `entry[1] = a4 != null ? *a4 : 0`.  With `a3 == null` the 28-byte payload at
/// `entry+8` is zeroed and the return value is the destination pointer
/// (`base + 36*a2 + 8`, preserved by the memset helper); with `a3 != null` the
/// 28 bytes are copied and the return value is 28.
pub fn r617fh_53d690(
    a1: i32,
    a2: usize,
    a3: Option<&[u32; 7]>,
    a4: Option<u32>,
    table_0: &mut [[u32; 9]; 50],
    table_1: &mut [[u32; 9]; 50],
) -> u32 {
    let base = if a1 == 1 {
        R617FH_53D690_BASE_1
    } else {
        R617FH_53D690_BASE_0
    };
    let table = if a1 == 1 { table_1 } else { table_0 };
    let entry = &mut table[a2];
    entry[1] = a4.unwrap_or(0);
    match a3 {
        None => {
            entry[2..9].fill(0);
            base + 36 * a2 as u32 + 8
        }
        Some(payload) => {
            entry[2..9].copy_from_slice(payload);
            28
        }
    }
}

// ===========================================================================
// 0x0055ED20 -- 173 B: tapiLineDevCaps allocate / query / grow loop.
// ===========================================================================

/// `sub_55ED20` @ 0x0055ED20 (a1 in eax).
///
/// If `dword_9EEB6C != 0` free it and set it to 0.  Allocate
/// `sub_545990(0x5AA964 "tapiLineDevCaps", 240, dword_5C3998)`, store `240` at
/// `[buf]`, then loop: `v2 = sub_58B127(9EEB54, a1, 9EEB70, 0, buf)`.
///   * `v2 != 0` -> free buf, `9EEB6C = 0`, return `v2`;
///   * `buf[1] <= buf[0]` -> return `v2` (0) leaving buf allocated;
///   * else free buf, realloc with size `buf[1]`, store it at `[new]`, retry.
pub fn r617fh_55ed20(
    cur: &mut u32,
    hdr: &mut [u32; 2],
    g_9eeb54: u32,
    g_9eeb70: u32,
    g_5c3998: u32,
    a1: i32,
    mut alloc: impl FnMut(u32, u32, u32) -> u32,
    mut free: impl FnMut(u32),
    mut query: impl FnMut(u32, i32, u32, u32, u32, &mut [u32; 2]) -> u32,
) -> u32 {
    if *cur != 0 {
        free(*cur);
        *cur = 0;
    }
    *cur = alloc(R617FH_55ED20_TAG_PTR, 240, g_5c3998);
    hdr[0] = 240;
    loop {
        let v2 = query(g_9eeb54, a1, g_9eeb70, 0, *cur, hdr);
        if v2 != 0 {
            free(*cur);
            *cur = 0;
            return v2;
        }
        if hdr[1] <= hdr[0] {
            return v2;
        }
        let need = hdr[1];
        free(*cur);
        *cur = alloc(R617FH_55ED20_TAG_PTR, need, g_5c3998);
        hdr[0] = need;
    }
}

// ===========================================================================
// 0x00490570 -- 176 B: grid-cell progress gate + 3/4 and 1/2 weighted outputs.
// ===========================================================================

/// `sub_490570` @ 0x00490570 (a1=eax, a2=ecx is dead).
///
/// `word[a1+0x1A] == 100` -> return `a1` unchanged.  Else:
///   * `cell = &dword_68DB34[70*((i32[a1+0x16]>>16) + (i32[a1+0x18]>>16))]`;
///   * `dword_821B30 = (3 * (i32[cell+0x28]>>16)) / 4 + (i32[cell+0x26]>>16)`
///     (both truncating; +0x26 is the unaligned dword = sign-extended low word
///     of cell[10]);
///   * `dword_821B34 = (i32[cell+0x2A]>>16) / 2 + (i32[cell+0x24]>>16)`
///     (+0x2A >> 16 = sign-extended low word of cell[11]);
///   * tail-call `sub_4EC710(0, dword_821B30, dword_821B34)` and return its value.
pub fn r617fh_490570(
    a1: i32,
    w_1a: u16,
    d16: i32,
    d18: i32,
    mut cell_fields: impl FnMut(usize) -> [u32; 3],
    g_821b30: &mut u32,
    g_821b34: &mut u32,
    mut call_4ec710: impl FnMut(u32, i32, i32) -> i32,
) -> i32 {
    if w_1a == 100 {
        return a1;
    }
    let idx = ((d16 >> 16) as u32).wrapping_add((d18 >> 16) as u32) as usize;
    let c = cell_fields(idx);
    let (d9, d10, d11) = (c[0], c[1], c[2]);
    let t = (d10 as i32) >> 16;
    let low10 = (d10 & 0xffff) as u16 as i16 as i32;
    let v30 = (3i32.wrapping_mul(t) / 4).wrapping_add(low10);
    let hi9 = (d9 as i32) >> 16;
    let low11 = (d11 & 0xffff) as u16 as i16 as i32;
    let v34 = (low11 / 2).wrapping_add(hi9);
    *g_821b30 = v30 as u32;
    *g_821b34 = v34 as u32;
    call_4ec710(0, v30, v34)
}

// ===========================================================================
// 0x0042E360 -- 180 B: one-shot init sequence.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R617fh42e360State {
    pub flag_5cefdc: u32,
    pub g_7c4bec: u32,
    pub byte_5aebf1: u8,
    pub g_5cf254: u32,
    pub g_5cf25c: u32,
}

/// `sub_42E360` @ 0x0042E360.
///
/// `dword_5CEFDC = 1`; `sub_42E790()`; for i in {4,5}: if `sub_42E8A0(i) != 0`
/// call `sub_42ED40(i)`; `sub_4217F0()`; `sub_42F190(0,0,0,0, 0,0,0,0)`;
/// `sub_54ADF0(dword_5CF254, 0)`; if `dword_7C4BEC == 1` also
/// `sub_42F190(0,0,0,0, 0,0,0,1)` and `sub_54ADF0(dword_5CF25C, 0)`
/// (the `1` is the 8th arg a8, pushed first); if `byte_5AEBF1 != 0` call
/// `sub_41F4C0(0, 0, dword_7C4BEC)`; return `sub_54A5F0()`.
pub fn r617fh_42e360(
    st: &mut R617fh42e360State,
    mut call_42e790: impl FnMut(),
    mut call_42e8a0: impl FnMut(u32) -> i32,
    mut call_42ed40: impl FnMut(u32),
    mut call_4217f0: impl FnMut(),
    mut call_42f190: impl FnMut(u32, u32, u32, u32, u32, u32, u32, u32),
    mut call_54adf0: impl FnMut(u32, u32),
    mut call_41f4c0: impl FnMut(u32, u32, u32),
    mut call_54a5f0: impl FnMut() -> i32,
) -> i32 {
    st.flag_5cefdc = 1;
    call_42e790();
    if call_42e8a0(4) != 0 {
        call_42ed40(4);
    }
    if call_42e8a0(5) != 0 {
        call_42ed40(5);
    }
    call_4217f0();
    call_42f190(0, 0, 0, 0, 0, 0, 0, 0);
    call_54adf0(st.g_5cf254, 0);
    if st.g_7c4bec == 1 {
        call_42f190(0, 0, 0, 0, 0, 0, 0, 1);
        call_54adf0(st.g_5cf25c, 0);
    }
    if st.byte_5aebf1 != 0 {
        call_41f4c0(0, 0, st.g_7c4bec);
    }
    call_54a5f0()
}

// ===========================================================================
// 0x004522C0 -- 180 B: chunk iterator; assigns an id then parses until done.
// ===========================================================================

/// `sub_4522C0` @ 0x004522C0 (a1 in eax, context in ecx, kept in ecx across
/// every call by the callees' push/pop ecx prologues).
///
///   * `sub_4536F0(0, 0, &ctx)` == 0 -> return 0;
///   * `*a1 = ctx.field4; ctx.field4 += 1`;
///   * `sub_453660(0, 0, &ctx)` == 0 -> return 0;
///   * `sub_4512A0(a1, ctx)`;
///   * `i = sub_4515C0(&it, &v7, ctx)`; while `i != 0`:
///       - if `v7[11] != 0` -> `sub_452380(*a1, v7[0])`;
///       - `i = sub_451770(&it, &v7, ctx)`;
///   * return 1.
pub fn r617fh_4522c0(
    a1_first: &mut u32,
    ctx_field4: &mut u32,
    it_state: &mut u32,
    v7: &mut [u32; 27],
    mut call_4536f0: impl FnMut() -> i32,
    mut call_453660: impl FnMut() -> i32,
    mut call_4512a0: impl FnMut(&mut u32) -> i32,
    mut call_4515c0: impl FnMut(&mut u32, &mut [u32; 27]) -> i32,
    mut call_451770: impl FnMut(&mut u32, &mut [u32; 27]) -> i32,
    mut call_452380: impl FnMut(u32, u32) -> i32,
) -> i32 {
    if call_4536f0() == 0 {
        return 0;
    }
    *a1_first = *ctx_field4;
    *ctx_field4 = ctx_field4.wrapping_add(1);
    if call_453660() == 0 {
        return 0;
    }
    let _v10 = call_4512a0(a1_first);
    let mut i = call_4515c0(it_state, v7);
    loop {
        if i == 0 {
            break;
        }
        if v7[11] != 0 {
            let _ = call_452380(*a1_first, v7[0]);
        }
        i = call_451770(it_state, v7);
    }
    1
}

// ===========================================================================
// 0x0049CD70 -- 180 B: select a block, zero 0x148 bytes, copy 80 + 40 bytes.
// ===========================================================================

/// `sub_49CD70` @ 0x0049CD70 (a1 in eax, a2 in ecx).
///
/// Block = `a1 != 0 ? 0x7C4B84 : 0x7C4B30`.  Zero `0x72B448..0x72B590` (0x148
/// bytes via sub_547C8C); `*sub_472920(block[4])` (dword read, discarded);
/// `sub_450B50(block[20] (dword +0x50), dword_7C4CDC, &0x72B448, &0x72B450, &0x72B44C)`;
/// copy 80 bytes `0x72B464 -> 0x72B4F8`; copy 40 bytes `0x72B4B4 -> 0x72B548`;
/// return `sub_49C670(dword_7C4B40, &0x72B4B4, &0x72B574, &0x72B570,
/// &0x72B578, &0x72B57C)`.
///
/// `g` is the 0x148-byte region starting at 0x72B448.  `call_472920` returns
/// the already-dereferenced dword; `call_450b50` receives `g` to fill it.
pub fn r617fh_49cd70(
    a1: i32,
    block_4b30: &[u32; 24],
    block_4b84: &[u32; 24],
    g: &mut [u8; 0x148],
    g_7c4cdc: u32,
    g_7c4b40: u32,
    mut call_472920: impl FnMut(u32) -> u32,
    mut call_450b50: impl FnMut(u32, u32, &mut [u8; 0x148]),
    mut call_49c670: impl FnMut(u32, &mut [u8; 0x148]) -> i32,
) -> i32 {
    let block = if a1 != 0 { block_4b84 } else { block_4b30 };
    g.fill(0);
    let _v4 = call_472920(block[4]);
    call_450b50(block[20], g_7c4cdc, g);
    g.copy_within(0x1c..0x1c + 80, 0xb0);
    g.copy_within(0x6c..0x6c + 40, 0x100);
    call_49c670(g_7c4b40, g)
}

// ===========================================================================
// 0x005468E0 -- 181 B: SetThreadPriority wrapper with a 7-way priority map.
// ===========================================================================

/// `sub_5468E0` @ 0x005468E0 (a1 in eax, a2 in edx).
///
/// If `dword_9E6CA8 == 0` call `sub_546540(a1)`.  Thread handle:
///   a1 == 0 -> `hThread` (0x9E6CA0);
///   a1 == -1 -> `GetCurrentThread()`;
///   else -> `*a1`.
/// Priority map from the jump table at 0x5468C0 (indexed by a2+3):
///   -3 -> -15, -2 -> -2, -1 -> -1, 1 -> 1, 2 -> 2, 3 -> 15, anything else -> 0.
/// Returns the `SetThreadPriority` result.
pub fn r617fh_5468e0(
    a1: u32,
    a2: i32,
    g_9e6ca8: u32,
    h_thread: u32,
    mut call_546540: impl FnMut(u32),
    mut read_handle: impl FnMut(u32) -> u32,
    mut get_current_thread: impl FnMut() -> u32,
    mut set_priority: impl FnMut(u32, i32) -> i32,
) -> i32 {
    if g_9e6ca8 == 0 {
        call_546540(a1);
    }
    let thread = if a1 == 0 {
        h_thread
    } else if a1 != u32::MAX {
        read_handle(a1)
    } else {
        get_current_thread()
    };
    let priority = match a2 {
        -3 => -15,
        -2 => -2,
        -1 => -1,
        1 => 1,
        2 => 2,
        3 => 15,
        _ => 0,
    };
    set_priority(thread, priority)
}

// ===========================================================================
// 0x00568C00 -- 181 B: bounds-checked pixel reader with a format switch.
// ===========================================================================

/// `sub_568C00` @ 0x00568C00 (a1 in eax, a2 in edx).
///
/// If `a1 < 5C447C || a1 >= 5C4484 || a2 < 5C4480 || a2 >= 5C4488` -> 0.
/// `p = 5C4490 + row_offsets[a1] + col_offsets[a2]` (row table at 5C44A0, col
/// table at 5C449C).  Then, with `f = byte_5C448C` (u8):
///   f == 0x0F || f == 0x10 -> u16(p);
///   f == 0x18 -> u32(p - 1) >> 8;
///   f == 0x20 -> u32(p);
///   f == 4 -> (a1 odd ? byte(p) >> 4 : byte(p)) & 0xF;
///   f == 8 -> byte(p);
///   anything else -> 0.
pub fn r617fh_568c00(
    a1: i32,
    a2: i32,
    min_x: i32,
    max_x: i32,
    min_y: i32,
    max_y: i32,
    format: u8,
    base: u32,
    row_offsets: &[u32],
    col_offsets: &[u32],
    mut read_u8: impl FnMut(u32) -> u8,
) -> u32 {
    if a1 < min_x || a1 >= max_x || a2 < min_y || a2 >= max_y {
        return 0;
    }
    let p = base
        .wrapping_add(row_offsets[a1 as usize])
        .wrapping_add(col_offsets[a2 as usize]);
    if format >= 0x0f {
        if format == 0x0f || format == 0x10 {
            return (read_u8(p) as u32) | ((read_u8(p.wrapping_add(1)) as u32) << 8);
        }
        if format >= 0x18 {
            if format == 0x18 {
                let v = (read_u8(p.wrapping_sub(1)) as u32)
                    | ((read_u8(p) as u32) << 8)
                    | ((read_u8(p.wrapping_add(1)) as u32) << 16)
                    | ((read_u8(p.wrapping_add(2)) as u32) << 24);
                return v >> 8;
            }
            if format == 0x20 {
                return (read_u8(p) as u32)
                    | ((read_u8(p.wrapping_add(1)) as u32) << 8)
                    | ((read_u8(p.wrapping_add(2)) as u32) << 16)
                    | ((read_u8(p.wrapping_add(3)) as u32) << 24);
            }
            return 0;
        }
        return 0;
    }
    if format < 4 {
        return 0;
    }
    if format > 4 {
        if format == 8 {
            return read_u8(p) as u32;
        }
        return 0;
    }
    let b = read_u8(p);
    if (a1 & 1) != 0 {
        ((b >> 4) & 0xf) as u32
    } else {
        (b & 0xf) as u32
    }
}

// ===========================================================================
// 0x004337D0 -- 182 B: projection range (near/far/fov/inv/aspect sign) setup.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R617fh4337d0Out {
    pub fov_5aef38: u32,
    pub near_5aef30: u32,
    pub far_5aef34: u32,
    pub inv_5aef3c: u32,
    pub dword_64f1b4: u32,
    pub sign_5aef40: u32,
}

/// `sub_4337D0` @ 0x004337D0 (a1 in eax, a2 float on stack, a3 returned).
///
/// `5AEF38 = [a1+100]`; `5AEF30 = [a1+104] * a2`; `5AEF34 = max([a1+108]*a2,
/// 5AEF30 + 1.0)`; `5AEF3C = 1.0 / (5AEF34 - 5AEF30)` (x87 extended intermediate);
/// `64F1B4 = [a1+120]`; `5AEF40 = [a1+124] != 0 ? -1.0 : 1.0`.  Returns a3.
pub fn r617fh_4337d0(
    f100: u32,
    f104: u32,
    f108: u32,
    f120: u32,
    f124: u32,
    a2: f32,
    a3: i32,
    out: &mut R617fh4337d0Out,
) -> i32 {
    out.fov_5aef38 = f100;
    let near = f32::from_bits(f104) * a2;
    let far_raw = f32::from_bits(f108) * a2;
    out.near_5aef30 = near.to_bits();
    let plus_one = near + 1.0f32;
    let v3 = if far_raw <= plus_one {
        plus_one
    } else {
        far_raw
    };
    out.far_5aef34 = v3.to_bits();
    // x87 keeps the subtraction/division in 80-bit registers; f64 is the
    // closest Rust model (values here are exact f32 operands).
    let inv = (1.0f64 / (v3 as f64 - near as f64)) as f32;
    out.inv_5aef3c = inv.to_bits();
    out.dword_64f1b4 = f120;
    out.sign_5aef40 = if f124 != 0 {
        (-1.0f32).to_bits()
    } else {
        1.0f32.to_bits()
    };
    a3
}

mod tests {
    use super::*;
    use std::cell::RefCell;

    fn r617fh_fnv64(data: &[u8]) -> u64 {
        let mut h = 0xCBF2_9CE4_8422_2325u64;
        for &b in data {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    #[test]
    fn r617fh_dump_code_table_matches_7_of_7_shapes() {
        assert_eq!(R617FH_NAMES.len(), 14);
        assert_eq!(R617FH_EAS.len(), 14);
        assert_eq!(R617FH_SIZES.len(), 14);
        assert_eq!(R617FH_CODE_SHA256.len(), 14);
        assert_eq!(R617FH_CODE_FNV64.len(), 14);
        assert_eq!(R617FH_CODE.len(), 14);
        assert_eq!(R617FH_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R617FH_CODE[i].len(),
                R617FH_SIZES[i] as usize,
                "{}",
                R617FH_NAMES[i]
            );
            assert_eq!(
                r617fh_fnv64(R617FH_CODE[i]),
                R617FH_CODE_FNV64[i],
                "{}",
                R617FH_NAMES[i]
            );
            assert_eq!(R617FH_CODE_SHA256[i].len(), 64);
            for &(off, target) in R617FH_DIRECT_CALLS[i] {
                assert_eq!(
                    r617fh_call_target(R617FH_CODE[i], R617FH_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R617FH_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 40);
        assert_eq!(R617FH_EAS[0], 0x0057_9CF0);
        assert_eq!(R617FH_EAS[13], 0x0043_37D0);
        assert_eq!(R617FH_SIZES[0], 165);
        assert_eq!(R617FH_SIZES[13], 182);
        // 7/7 code pins (kit.code_pin) quoted for the first / last body.
        assert_eq!(
            R617FH_CODE_SHA256[0],
            "a0e96c498abc8d16890a0bfd3fd0c627e16601e417d9b76d4551d6b22a9d1add"
        );
        assert_eq!(R617FH_CODE_FNV64[0], 0x9AD0_26CE_71E0_FD31);
        assert_eq!(
            R617FH_CODE_SHA256[13],
            "daf68c62db8dd36a950dea63879a4b38cdafa0c2e50129a2ab30771a5b5a57f6"
        );
        assert_eq!(R617FH_CODE_FNV64[13], 0xFF3D_0970_5BA8_359C);
    }

    #[test]
    fn r617fh_579cf0_quadrant_trig_table_lookup() {
        assert_eq!(R617FH_TRIG_TABLE_LEN, 257);
        assert_eq!(R617FH_TRIG_TABLE_5C6884, 0x005C_6884);
        assert_eq!(
            R617FH_TRIG_TABLE_HEAD,
            [0, 0x192, 0x324, 0x4B6, 0x648, 0x7DA, 0x96C, 0xAFE]
        );
        assert_eq!(R617FH_TRIG_64, 0x61F7);
        assert_eq!(R617FH_TRIG_128, 0xB504);
        assert_eq!(R617FH_TRIG_192, 0xEC83);
        assert_eq!(R617FH_TRIG_255, 0xFFFE);
        assert_eq!(R617FH_TRIG_256, 0x10000);
        assert_eq!(
            &R617FH_CODE[0][4..10],
            &[0xC1, 0xF9, 0x08, 0x83, 0xE1, 0x03]
        );
        assert_eq!(&R617FH_CODE[0][10..15], &[0x25, 0xFF, 0x00, 0x00, 0x00]);

        let samples: [(u32, i32); 7] = [
            (0, 0),
            (1, 0x192),
            (64, 0x61F7),
            (128, 0xB504),
            (192, 0xEC83),
            (255, 0xFFFE),
            (256, 0x10000),
        ];
        let mut table = |i: u32| -> i32 {
            samples
                .iter()
                .find(|(k, _)| *k == i)
                .map(|(_, v)| *v)
                .unwrap_or_else(|| panic!("unexpected trig index {i}"))
        };

        // low byte 64: T[64] = 0x61F7 (25079), T[192] = 0xEC83 (60547).
        for quad in 0..4i32 {
            let a1 = (quad << 8) | 64;
            let (mut a2, mut a3) = (0i32, 0i32);
            let ret = r617fh_579cf0(a1, &mut table, &mut a2, &mut a3);
            match quad {
                0 => assert_eq!((a2, a3, ret), (0x61F7, 0xEC83, 0xEC83)),
                1 => assert_eq!((a2, a3, ret), (0xEC83, -0x61F7, 0x61F7)),
                2 => assert_eq!((a2, a3, ret), (-0x61F7, -0xEC83, 0xEC83)),
                _ => assert_eq!((a2, a3, ret), (-0xEC83, 0x61F7, 0x61F7)),
            }
        }
        // low byte 0 -> T[0]=0, T[256]=0x10000.
        let (mut a2, mut a3) = (-1i32, -1i32);
        let ret = r617fh_579cf0(0, &mut table, &mut a2, &mut a3);
        assert_eq!((a2, a3, ret), (0, 0x10000, 0x10000));
        // low byte 1 -> T[1]=0x192, T[255]=0xFFFE; quadrant 3.
        let ret = r617fh_579cf0(0x300 | 1, &mut table, &mut a2, &mut a3);
        assert_eq!((a2, a3, ret), (-0xFFFE, 0x192, 0x192));
    }

    #[test]
    fn r617fh_421c10_sound_dispatch_gates_and_scaling() {
        assert_eq!(R617FH_421C10_5CEFDC, [0, 0, 0, 0, 0, 0, 1]);
        assert_eq!(R617FH_421C10_7C4BEC, [0; 7]);
        assert_eq!(R617FH_421C10_7C4CE4, [0; 7]);
        assert_eq!(
            &R617FH_CODE[1][0x12..0x19],
            &[0x83, 0x3D, 0xDC, 0xEF, 0x5C, 0x00, 0x00]
        );
        assert_eq!(&R617FH_CODE[1][0x44..0x48], &[0x83, 0x45, 0xE8, 0x0E]);
        assert_eq!(&R617FH_CODE[1][0x3E..0x42], &[0x83, 0x7D, 0x10, 0x00]);

        // pause dump: 5CEFDC == 1 -> return a1 without any call.
        let ret = r617fh_421c10(
            19,
            0,
            64,
            64,
            0,
            1,
            0,
            0,
            || -> u64 { panic!("prng must not run") },
            |_, _, _, _, _| -> i32 { panic!("42CE90 must not run") },
        );
        assert_eq!(ret, 19);

        // dump state: 5CEFDC=0, 7C4BEC=0, 7C4CE4=0 -> v9 = a4, call 42CE90.
        let mut seen: Option<(i32, i32, i32, i32, i32)> = None;
        let ret = r617fh_421c10(
            19,
            -3,
            1000,
            20000,
            300,
            0,
            0,
            0,
            || -> u64 { panic!("prng must not run") },
            |a, b, c, d, e| {
                seen = Some((a, b, c, d, e));
                0x77
            },
        );
        assert_eq!(ret, 0x77);
        // 20000*1000/65536 = 305 (truncated).
        assert_eq!(seen, Some((19, -3, 1000, 305, 20000)));
        // `imul` is 32-bit: 0x40000000 * 4 wraps to 0, so v == 0 (not 65536).
        let mut seen: Option<(i32, i32, i32, i32, i32)> = None;
        let _ = r617fh_421c10(
            19,
            2,
            4,
            0x4000_0000,
            0,
            0,
            0,
            0,
            || -> u64 { panic!() },
            |a, b, c, d, e| {
                seen = Some((a, b, c, d, e));
                0
            },
        );
        assert_eq!(seen, Some((19, 2, 4, 0, 0x4000_0000)));
        // Signed truncation toward zero: -20000000/65536 = -305.
        let mut seen: Option<(i32, i32, i32, i32, i32)> = None;
        let _ = r617fh_421c10(
            19,
            -3,
            -1000,
            20000,
            300,
            0,
            0,
            0,
            || -> u64 { panic!() },
            |a, b, c, d, e| {
                seen = Some((a, b, c, d, e));
                0
            },
        );
        assert_eq!(seen, Some((19, -3, -1000, -305, 20000)));

        // 7C4BEC == 1: a5 == 0 -> v9 = 0x3FFF, a1 untouched.
        let mut seen: Option<(i32, i32, i32, i32, i32)> = None;
        let _ = r617fh_421c10(
            19,
            2,
            64,
            64,
            0,
            0,
            1,
            0,
            || -> u64 { panic!() },
            |a, b, c, d, e| {
                seen = Some((a, b, c, d, e));
                0
            },
        );
        assert_eq!(seen, Some((19, 2, 64, 0, 0x3FFF)));
        // 7C4BEC == 1 and a5 != 0 -> a1 += 14, v9 = 0xC000.
        let mut seen: Option<(i32, i32, i32, i32, i32)> = None;
        let _ = r617fh_421c10(
            19,
            2,
            64,
            64,
            7,
            0,
            1,
            0,
            || -> u64 { panic!() },
            |a, b, c, d, e| {
                seen = Some((a, b, c, d, e));
                0
            },
        );
        assert_eq!(seen, Some((33, 2, 64, 0, 0xC000)));

        // 7C4CE4 == 10 && a2 == 4: r % 100 > 50 -> return r / 100, no call.
        let ret = r617fh_421c10(
            19,
            4,
            64,
            64,
            0,
            0,
            0,
            10,
            || 12399u64,
            |_, _, _, _, _| -> i32 { panic!("no sound call on 99% branch") },
        );
        assert_eq!(ret, 123);
        // r % 100 == 50 is not > 50 -> still calls 42CE90.
        let mut called = false;
        let ret = r617fh_421c10(
            19,
            4,
            64,
            64,
            0,
            0,
            0,
            10,
            || 12350u64,
            |_, _, _, _, _| {
                called = true;
                5
            },
        );
        assert_eq!((ret, called), (5, true));
        // 7C4CE4 == 10 but a2 != 4 -> no prng, direct call.
        let ret = r617fh_421c10(
            19,
            3,
            64,
            64,
            0,
            0,
            0,
            10,
            || -> u64 { panic!() },
            |_, _, _, _, _| 9,
        );
        assert_eq!(ret, 9);
        // 7C4CE4 != 10 with a2 == 4 -> direct call.
        let ret = r617fh_421c10(
            19,
            4,
            64,
            64,
            0,
            0,
            0,
            9,
            || -> u64 { panic!() },
            |_, _, _, _, _| 11,
        );
        assert_eq!(ret, 11);
    }

    #[test]
    fn r617fh_46d630_clamps_cursor_to_dump_display_bounds() {
        assert_eq!(R617FH_46D630_FSWAP[0], 0x0DD8_A6BC);
        assert_eq!(
            R617FH_46D630_MAX_X,
            [3840, 3840, 3840, 3840, 3840, 640, 3840]
        );
        assert_eq!(
            R617FH_46D630_MAX_Y,
            [2160, 2160, 2160, 2160, 2160, 480, 2160]
        );
        assert_eq!(R617FH_46D630_CUR_X[5], 359);
        assert_eq!(R617FH_46D630_CUR_Y[5], 202);
        assert_eq!(
            &R617FH_CODE[2][0x17..0x1D],
            &[0x8B, 0x0D, 0x40, 0x94, 0x68, 0x00]
        );
        assert_eq!(&R617FH_CODE[2][0x34..0x37], &[0xFF, 0x51, 0x28]);

        // 7/7 dumps: fSwap non-null, cursor already inside the display rect.
        for i in 0..7 {
            let mut st = R617fh46d630State {
                min_x: R617FH_46D630_MIN_X[i] as i32,
                max_x: R617FH_46D630_MAX_X[i] as i32,
                min_y: R617FH_46D630_MIN_Y[i] as i32,
                max_y: R617FH_46D630_MAX_Y[i] as i32,
                cur_x: R617FH_46D630_CUR_X[i] as i32,
                cur_y: R617FH_46D630_CUR_Y[i] as i32,
            };
            let mut mode: Option<(u32, u32, u32)> = None;
            let ret = r617fh_46d630(
                &mut st,
                R617FH_46D630_FSWAP[i],
                R617FH_46D630_CUR_X[i] as i32,
                R617FH_46D630_CUR_Y[i] as i32,
                |o, a, b| {
                    mode = Some((o, a, b));
                    -1
                },
            );
            assert_eq!(ret, R617FH_46D630_CUR_Y[i] as i32);
            assert_eq!(st.cur_x, R617FH_46D630_CUR_X[i] as i32);
            assert_eq!(st.cur_y, R617FH_46D630_CUR_Y[i] as i32);
            assert_eq!(mode, Some((R617FH_46D630_FSWAP[i], 16, 0)));
        }

        // Out of range clamps to [min, max].
        let mut st = R617fh46d630State {
            min_x: 0,
            max_x: 3840,
            min_y: 0,
            max_y: 2160,
            cur_x: 0,
            cur_y: 0,
        };
        let mut mode = None;
        let ret = r617fh_46d630(&mut st, 0x1234, -5, 9999, |_, _, _| {
            mode = Some(());
            -1
        });
        assert_eq!(ret, 9999);
        assert_eq!((st.cur_x, st.cur_y), (0, 2160));
        assert_eq!(mode, Some(()));
        let ret = r617fh_46d630(&mut st, 0x1234, 99999, -1, |_, _, _| -1);
        assert_eq!(ret, -1);
        assert_eq!((st.cur_x, st.cur_y), (3840, 0));

        // fSwap == 0 -> returns a1, no vtable call, no writes.
        let before = st;
        let ret = r617fh_46d630(&mut st, 0, 123, 456, |_, _, _| panic!("no vtable call"));
        assert_eq!(ret, 123);
        assert_eq!(st, before);
    }

    #[test]
    fn r617fh_54ab80_enumerates_files_and_builds_path() {
        assert_eq!(R617FH_54AB80_FIND_HANDLE, [0xFFFF_FFFF; 7]);
        assert_eq!(R617FH_54AB80_INDEX, [0; 7]);
        assert_eq!(R617FH_54AB80_PATTERN_FIRST, [0; 7]);
        assert_eq!(R617FH_54AB80_BUF_FIRST, [0; 7]);
        assert_eq!(&R617FH_CODE[3][0x18..0x1D], &[0xBF, 0x89, 0x72, 0x9E, 0x00]);
        assert_eq!(
            &R617FH_CODE[3][0x0B..0x11],
            &[0x8B, 0x15, 0xC0, 0x3A, 0x5C, 0x00]
        );

        // 7/7 dumps: find handle == -1 -> false, no callbacks.
        let mut handle = 0xFFFF_FFFFu32;
        let mut buf = [0u8; 520];
        let ok = r617fh_54ab80(
            &mut handle,
            0,
            b"",
            &mut buf,
            |_, _| panic!("no FindNextFileA when handle == -1"),
            |_| panic!("no FindClose"),
            |_| panic!("no GetFileAttributesA"),
        );
        assert!(!ok);
        assert_eq!(handle, 0xFFFF_FFFF);

        // Synthetic enumeration: "Saves\\*.sav", index 6 -> prefix "Saves\\".
        let files: [&[u8]; 3] = [b"subdir", b"ghost.sav", b"slot1.sav"];
        let mut next = 0usize;
        let mut attrs_seen: Vec<Vec<u8>> = Vec::new();
        let mut close_seen: Vec<u32> = Vec::new();
        handle = 0x1000;
        buf.fill(0xAA);
        let ok = r617fh_54ab80(
            &mut handle,
            6,
            b"Saves\\*.sav\0",
            &mut buf,
            |h, out| {
                assert_eq!(h, 0x1000);
                if next < files.len() {
                    out.extend_from_slice(files[next]);
                    next += 1;
                    true
                } else {
                    false
                }
            },
            |h| close_seen.push(h),
            |p| {
                attrs_seen.push(p.to_vec());
                if p.ends_with(b"subdir") {
                    0x10
                } else if p.ends_with(b"ghost.sav") {
                    -1
                } else {
                    0x20
                }
            },
        );
        assert!(ok);
        assert_eq!(next, 3);
        assert_eq!(
            attrs_seen,
            vec![
                b"Saves\\subdir".to_vec(),
                b"Saves\\ghost.sav".to_vec(),
                b"Saves\\slot1.sav".to_vec()
            ]
        );
        assert_eq!(&buf[..16], b"Saves\\slot1.sav\0");
        assert_eq!(handle, 0x1000);
        assert!(close_seen.is_empty());

        // Exhaustion: FindNextFileA fails -> FindClose(handle), handle = -1.
        let mut handle = 0x2222u32;
        let mut buf = [0u8; 520];
        let mut close_seen: Vec<u32> = Vec::new();
        let ok = r617fh_54ab80(
            &mut handle,
            6,
            b"Saves\\*.sav\0",
            &mut buf,
            |_, _| false,
            |h| close_seen.push(h),
            |_| panic!("no attrs after failed FindNextFileA"),
        );
        assert!(!ok);
        assert_eq!(close_seen, vec![0x2222]);
        assert_eq!(handle, 0xFFFF_FFFF);
    }

    #[test]
    fn r617fh_5131b0_pointer_slots_and_state_switch() {
        assert_eq!(R617FH_5131B0_661950_0[0], 0x0065_B030);
        assert_eq!(R617FH_5131B0_661950_0[5], 0);
        assert_eq!(R617FH_5131B0_661958_0[6], 0x0065_F1D0);
        assert_eq!(R617FH_5131B0_950_2_PAUSE, 0x0065_F1D0);
        assert_eq!(R617FH_5131B0_VAL_950, 2);
        assert_eq!(R617FH_5131B0_VAL_958_PAUSE, 0x17);
        assert_eq!(&R617FH_CODE[4][0x69..0x6D], &[0x83, 0x7D, 0xFC, 0x1F]);

        // pairfinal state: p958 = 0, p950 = 0x65B030 -> *p = 2; a2 == 2.
        let log = RefCell::new(Vec::<(&'static str, u32, u32)>::new());
        let ret = r617fh_5131b0(
            0,
            2,
            0,
            0x0065_B030,
            |_| R617FH_5131B0_VAL_950,
            |a, b| log.borrow_mut().push(("511df0", a, b)),
            |a, b| log.borrow_mut().push(("43db90", a, b)),
            |a, b| log.borrow_mut().push(("43dc80", a, b)),
            |_, _| {
                log.borrow_mut().push(("4414e0", 0, 0));
                77
            },
            |_| {
                log.borrow_mut().push(("43a740", 0, 0));
                99
            },
        );
        assert_eq!(ret, 2);
        assert_eq!(*log.borrow(), vec![("511df0", 0, 2)]);

        // a2 = 3: mismatch -> 43DB90(0,3), 43DC80(0,0), 4414E0(3,0).
        let log = RefCell::new(Vec::<(&'static str, u32, u32)>::new());
        let ret = r617fh_5131b0(
            0,
            3,
            0,
            0x0065_B030,
            |_| R617FH_5131B0_VAL_950,
            |a, b| log.borrow_mut().push(("511df0", a, b)),
            |a, b| log.borrow_mut().push(("43db90", a, b)),
            |a, b| log.borrow_mut().push(("43dc80", a, b)),
            |a, b| {
                log.borrow_mut().push(("4414e0", a, b));
                77
            },
            |_| {
                log.borrow_mut().push(("43a740", 0, 0));
                99
            },
        );
        assert_eq!(ret, 77);
        assert_eq!(
            *log.borrow(),
            vec![
                ("511df0", 0, 3),
                ("43db90", 0, 3),
                ("43dc80", 0, 0),
                ("4414e0", 3, 0)
            ]
        );

        // pause state: p958 = 0x65F1D0 wins over p950, *p958 = 0x17 = 23.
        let mut read_addrs: Vec<u32> = Vec::new();
        let ret = r617fh_5131b0(
            0,
            0x17,
            0x0065_F1D0,
            0x0065_B030,
            |p| {
                read_addrs.push(p);
                R617FH_5131B0_VAL_958_PAUSE
            },
            |_, _| {},
            |_, _| panic!("mismatch path must not run"),
            |_, _| panic!(),
            |_, _| panic!(),
            |_| panic!(),
        );
        assert_eq!(ret, 0x17);
        assert_eq!(read_addrs, vec![0x0065_F1D0]);

        // a2 == 31: only 43DC80(a1, 31), then 4414E0(31, a1).
        let log = RefCell::new(Vec::<(&'static str, u32, u32)>::new());
        let ret = r617fh_5131b0(
            4,
            31,
            0,
            0,
            |_| panic!("no pointer -> value 0 != 31"),
            |a, b| log.borrow_mut().push(("511df0", a, b)),
            |a, b| log.borrow_mut().push(("43db90", a, b)),
            |a, b| log.borrow_mut().push(("43dc80", a, b)),
            |a, b| {
                log.borrow_mut().push(("4414e0", a, b));
                55
            },
            |_| {
                log.borrow_mut().push(("43a740", 0, 0));
                99
            },
        );
        assert_eq!(ret, 55);
        assert_eq!(
            *log.borrow(),
            vec![("511df0", 4, 31), ("43dc80", 4, 31), ("4414e0", 31, 4)]
        );

        // a2 == 9: 4414E0 runs first, then 43A740(a1) is returned.
        let log = RefCell::new(Vec::<(&'static str, u32, u32)>::new());
        let ret = r617fh_5131b0(
            4,
            9,
            0,
            0,
            |_| panic!(),
            |a, b| log.borrow_mut().push(("511df0", a, b)),
            |a, b| log.borrow_mut().push(("43db90", a, b)),
            |a, b| log.borrow_mut().push(("43dc80", a, b)),
            |a, b| {
                log.borrow_mut().push(("4414e0", a, b));
                55
            },
            |a| {
                log.borrow_mut().push(("43a740", a, 0));
                99
            },
        );
        assert_eq!(ret, 99);
        assert_eq!(
            *log.borrow(),
            vec![
                ("511df0", 4, 9),
                ("43db90", 4, 9),
                ("43dc80", 4, 0),
                ("4414e0", 9, 4),
                ("43a740", 4, 0)
            ]
        );

        // both pointers null and a2 == 0: value 0 == a2 -> return 0 early.
        let ret = r617fh_5131b0(
            4,
            0,
            0,
            0,
            |_| panic!("no pointer to read"),
            |_, _| {},
            |_, _| panic!(),
            |_, _| panic!(),
            |_, _| panic!(),
            |_| panic!(),
        );
        assert_eq!(ret, 0);
    }

    #[test]
    fn r617fh_53d690_zero_or_copy_payload_and_returns() {
        assert_eq!(R617FH_53D690_BASE_1 - R617FH_53D690_BASE_0, 50 * 36);
        assert_eq!(R617FH_53D690_ENTRY_SIZE, 36);
        assert_eq!(R617FH_53D690_ENTRY_COUNT, 50);
        assert_eq!(R617FH_53D690_PAYLOAD, 28);
        assert_eq!(R617FH_53D690_ENTRY0[0], 1);
        assert_eq!(R617FH_53D690_ENTRY0[1], 6);
        assert_eq!(R617FH_53D690_ENTRY1_ID, 3);
        assert_eq!(
            &R617FH_CODE[5][0x14..0x1B],
            &[0xC7, 0x45, 0xFC, 0x68, 0x00, 0x8B, 0x00]
        );
        assert_eq!(
            &R617FH_CODE[5][0x21..0x28],
            &[0xC7, 0x45, 0xFC, 0x70, 0x07, 0x8B, 0x00]
        );

        let mut t0 = [[0u32; 9]; 50];
        let mut t1 = [[0u32; 9]; 50];
        t0[0] = R617FH_53D690_ENTRY0;
        t1[0] = R617FH_53D690_ENTRY0;
        t0[1][0] = 1;
        t0[1][1] = R617FH_53D690_ENTRY1_ID;

        // a1 != 1 -> base 0x8B0068; a3 == None clears payload, returns dest ptr.
        let ret = r617fh_53d690(0, 0, None, None, &mut t0, &mut t1);
        assert_eq!(ret, 0x008B_0068 + 8);
        assert_eq!(t0[0][1], 0);
        assert_eq!(&t0[0][2..9], &[0u32; 7]);
        assert_eq!(t1[0], R617FH_53D690_ENTRY0);

        // a1 == 1 -> base 0x8B0770; a3 == Some copies 7 dwords and returns 28.
        let payload = [0x1111u32, 0x2222, 0x3333, 0x4444, 0x5555, 0x6666, 0x7777];
        let ret = r617fh_53d690(1, 1, Some(&payload), Some(9), &mut t0, &mut t1);
        assert_eq!(ret, 28);
        assert_eq!(t1[1][1], 9);
        assert_eq!(&t1[1][2..9], &payload);
        assert_eq!(&t0[1], &[1, R617FH_53D690_ENTRY1_ID, 0, 0, 0, 0, 0, 0, 0]);

        // a1 == 1 with a4 == None -> entry[1] = 0, clear payload, return base+36*2+8.
        let ret = r617fh_53d690(1, 2, None, None, &mut t0, &mut t1);
        assert_eq!(ret, 0x008B_0770 + 72 + 8);
        assert_eq!(t1[2][1], 0);
        assert_eq!(&t1[2][2..9], &[0u32; 7]);

        // a1 other than 1 also uses table 0 (only exactly 1 selects table 1).
        let ret = r617fh_53d690(2, 3, Some(&payload), Some(0xABCD), &mut t0, &mut t1);
        assert_eq!(ret, 28);
        assert_eq!(t0[3][1], 0xABCD);
        assert_eq!(&t0[3][2..9], &payload);
    }

    #[test]
    fn r617fh_55ed20_alloc_retry_loop() {
        assert_eq!(R617FH_55ED20_TAG_PTR, 0x005A_A964);
        assert_eq!(R617FH_55ED20_TAG, b"tapiLineDevCaps\0");
        assert_eq!(R617FH_55ED20_TAG.len(), 16);
        assert_eq!(R617FH_55ED20_SIZE, 240);
        assert_eq!(R617FH_55ED20_9EEB6C, [0; 7]);
        assert_eq!(R617FH_55ED20_9EEB54, [0; 7]);
        assert_eq!(R617FH_55ED20_9EEB70, [0; 7]);
        assert_eq!(R617FH_55ED20_5C3998, [0; 7]);
        assert_eq!(
            &R617FH_CODE[6][0x12..0x1C],
            &[0xBA, 0xF0, 0x00, 0x00, 0x00, 0xB8, 0x64, 0xA9, 0x5A, 0x00]
        );

        // success: query returns 1 -> free, cur = 0, return 1.
        let mut cur = 0u32;
        let mut hdr = [0u32; 2];
        let mut allocs: Vec<(u32, u32, u32)> = Vec::new();
        let mut frees: Vec<u32> = Vec::new();
        let ret = r617fh_55ed20(
            &mut cur,
            &mut hdr,
            0,
            0,
            0,
            0x1234,
            |tag, size, pool| {
                allocs.push((tag, size, pool));
                0x1100
            },
            |p| frees.push(p),
            |a, b, c, d, e, _| {
                assert_eq!((a, b, c, d, e), (0, 0x1234, 0, 0, 0x1100));
                1
            },
        );
        assert_eq!(ret, 1);
        assert_eq!(cur, 0);
        assert_eq!(allocs, vec![(0x005A_A964, 240, 0)]);
        assert_eq!(frees, vec![0x1100]);

        // grow: first query asks for 300, second fits in 300 -> return 0, keep buf.
        let mut cur = 0u32;
        let mut hdr = [0u32; 2];
        let mut allocs: Vec<u32> = Vec::new();
        let mut frees: Vec<u32> = Vec::new();
        let mut qn = 0;
        let ret = r617fh_55ed20(
            &mut cur,
            &mut hdr,
            0,
            0,
            0,
            0x1234,
            |_, size, _| {
                allocs.push(size);
                0x2000 + allocs.len() as u32
            },
            |p| frees.push(p),
            |_, _, _, _, _, h| {
                qn += 1;
                if qn == 1 {
                    h[1] = 300;
                } else {
                    h[1] = 100;
                }
                0
            },
        );
        assert_eq!(ret, 0);
        assert_eq!(allocs, vec![240, 300]);
        assert_eq!(frees, vec![0x2001]);
        assert_eq!(cur, 0x2002);
        assert_eq!(hdr, [300, 100]);

        // error from query -> free, cur = 0, return error.
        let mut cur = 0x7777u32;
        let mut hdr = [0u32; 2];
        let mut frees: Vec<u32> = Vec::new();
        let mut allocs: Vec<u32> = Vec::new();
        let ret = r617fh_55ed20(
            &mut cur,
            &mut hdr,
            0,
            0,
            0,
            0x1234,
            |_, size, _| {
                allocs.push(size);
                0x3000
            },
            |p| frees.push(p),
            |_, _, _, _, _, _| 0x8000_4005,
        );
        assert_eq!(ret, 0x8000_4005);
        assert_eq!(cur, 0);
        assert_eq!(frees, vec![0x7777, 0x3000]);
        assert_eq!(allocs, vec![240]);
    }

    #[test]
    fn r617fh_490570_grid_cell_fields_and_progress_gate() {
        assert_eq!(R617FH_490570_GRID_BASE, 0x0068_DB34);
        assert_eq!(R617FH_490570_CELL_DWORDS, 70);
        assert_eq!(R617FH_490570_821B30[0], 365);
        assert_eq!(R617FH_490570_821B34[0], 460);
        assert_eq!(R617FH_490570_CELL0[9], 0x000A_0001);
        assert_eq!(R617FH_490570_CELL0[10], 0x0064_0140);
        assert_eq!(R617FH_490570_CELL0[11], 0x1D);
        assert_eq!(&R617FH_CODE[7][0x0E..0x13], &[0x66, 0x83, 0x78, 0x1A, 0x64]);
        assert_eq!(&R617FH_CODE[7][0x3B..0x40], &[0xBA, 0x34, 0xDB, 0x68, 0x00]);

        let mut cell = |idx: usize| -> [u32; 3] {
            match idx {
                0 => [
                    R617FH_490570_CELL0[9],
                    R617FH_490570_CELL0[10],
                    R617FH_490570_CELL0[11],
                ],
                1 => [
                    R617FH_490570_CELL1[9],
                    R617FH_490570_CELL1[10],
                    R617FH_490570_CELL1[11],
                ],
                2 => [0, 0xFFFD_0000, 0x0000_FFFF],
                3 => [0, 0x0003_FFFF, 0],
                _ => panic!("unexpected cell index {idx}"),
            }
        };

        // cell 0: (3*100)/4 + 0x140 = 75 + 320 = 395; (0x1D/2) + 0x0A = 14 + 10 = 24.
        let mut g30 = 0u32;
        let mut g34 = 0u32;
        let mut seen: Vec<(u32, i32, i32)> = Vec::new();
        let ret = r617fh_490570(0x1234, 7, 0, 0, &mut cell, &mut g30, &mut g34, |a, b, c| {
            seen.push((a, b, c));
            0x55
        });
        assert_eq!(ret, 0x55);
        assert_eq!((g30, g34), (395, 24));
        assert_eq!(seen, vec![(0, 395, 24)]);

        // cell 1: (3*101)/4 + 0x30 = 75 + 48 = 123; (0x17/2) + 0x1B5 = 11 + 437 = 448.
        let mut g30 = 0u32;
        let mut g34 = 0u32;
        let ret = r617fh_490570(
            0x1234,
            7,
            0x0001_0000,
            0,
            &mut cell,
            &mut g30,
            &mut g34,
            |a, b, c| {
                assert_eq!(a, 0);
                assert_eq!((b, c), (123, 448));
                1
            },
        );
        assert_eq!(ret, 1);
        assert_eq!((g30, g34), (123, 448));

        // word[+0x1A] == 100 -> return a1, globals untouched, no call.
        let mut g30 = 0xAAAA_AAAAu32;
        let mut g34 = 0xBBBB_BBBBu32;
        let ret = r617fh_490570(
            0x4321,
            100,
            0,
            0,
            |_| panic!("no cell lookup when progress == 100"),
            &mut g30,
            &mut g34,
            |_, _, _| panic!("no 4EC710 call when progress == 100"),
        );
        assert_eq!(ret, 0x4321);
        assert_eq!((g30, g34), (0xAAAA_AAAA, 0xBBBB_BBBB));

        // signed/truncating branches: 3*(-3)/4 = -2; low16(0xFFFF) = -1; -1/2 = 0.
        let mut g30 = 0u32;
        let mut g34 = 0u32;
        let ret = r617fh_490570(
            0,
            7,
            0x0002_0000,
            0,
            &mut cell,
            &mut g30,
            &mut g34,
            |_, _, _| 8,
        );
        assert_eq!(ret, 8);
        assert_eq!(g30 as i32, -2);
        assert_eq!(g34 as i32, 0);
        // 3*3/4 = 2, low16(0xFFFF) = -1 -> 1.
        let mut g30 = 0u32;
        let mut g34 = 0u32;
        let _ = r617fh_490570(
            0,
            7,
            0x0003_0000,
            0,
            &mut cell,
            &mut g30,
            &mut g34,
            |_, _, _| 0,
        );
        assert_eq!(g30, 1);
        assert_eq!(g34, 0);
    }

    #[test]
    fn r617fh_42e360_init_call_sequence() {
        assert_eq!(
            R617FH_42E360_5CF254,
            [1022, 1022, 1022, 1022, 1022, 0, 1184]
        );
        assert_eq!(R617FH_42E360_5CF25C[0], 0xFFFF_FFFF);
        assert_eq!(R617FH_42E360_5AEBF1, [1; 7]);
        assert_eq!(R617FH_42E360_7C4BEC, [0; 7]);
        assert_eq!(R617FH_42E360_5CEFDC, [0, 0, 0, 0, 0, 0, 1]);
        assert_eq!(
            &R617FH_CODE[8][6..16],
            &[0xC7, 0x05, 0xDC, 0xEF, 0x5C, 0x00, 0x01, 0x00, 0x00, 0x00]
        );

        // pairfinal state: 7C4BEC=0, byte_5AEBF1=1, 5CF254=1022.
        let mut st = R617fh42e360State {
            flag_5cefdc: 0,
            g_7c4bec: 0,
            byte_5aebf1: 1,
            g_5cf254: 1022,
            g_5cf25c: 0xFFFF_FFFF,
        };
        let log = RefCell::new(Vec::<String>::new());
        let ret = r617fh_42e360(
            &mut st,
            || log.borrow_mut().push("42e790".to_string()),
            |x| {
                log.borrow_mut().push(format!("42e8a0({x})"));
                0
            },
            |x| log.borrow_mut().push(format!("42ed40({x})")),
            || log.borrow_mut().push("4217f0".to_string()),
            |a, b, c, d, e, f, g, h| {
                log.borrow_mut()
                    .push(format!("42f190({a},{b},{c},{d},{e},{f},{g},{h})"))
            },
            |a, b| log.borrow_mut().push(format!("54adf0({a:#x},{b})")),
            |a, b, c| log.borrow_mut().push(format!("41f4c0({a},{b},{c})")),
            || {
                log.borrow_mut().push("54a5f0".to_string());
                0x77
            },
        );
        assert_eq!(ret, 0x77);
        assert_eq!(st.flag_5cefdc, 1);
        assert_eq!(
            *log.borrow(),
            vec![
                "42e790".to_string(),
                "42e8a0(4)".to_string(),
                "42e8a0(5)".to_string(),
                "4217f0".to_string(),
                "42f190(0,0,0,0,0,0,0,0)".to_string(),
                "54adf0(0x3fe,0)".to_string(),
                "41f4c0(0,0,0)".to_string(),
                "54a5f0".to_string(),
            ]
        );

        // 7C4BEC == 1 adds the second 42F190 (a8 = 1) and 54ADF0(5CF25C);
        // byte_5AEBF1 == 0 suppresses 41F4C0; 42E8A0(4/5) != 0 triggers 42ED40.
        let mut st = R617fh42e360State {
            flag_5cefdc: 0,
            g_7c4bec: 1,
            byte_5aebf1: 0,
            g_5cf254: 0x4A0,
            g_5cf25c: 0xFFFF_FFFF,
        };
        let log = RefCell::new(Vec::<String>::new());
        let ret = r617fh_42e360(
            &mut st,
            || log.borrow_mut().push("42e790".to_string()),
            |x| {
                log.borrow_mut().push(format!("42e8a0({x})"));
                1
            },
            |x| log.borrow_mut().push(format!("42ed40({x})")),
            || log.borrow_mut().push("4217f0".to_string()),
            |a, b, c, d, e, f, g, h| {
                log.borrow_mut()
                    .push(format!("42f190({a},{b},{c},{d},{e},{f},{g},{h})"))
            },
            |a, b| log.borrow_mut().push(format!("54adf0({a:#x},{b})")),
            |_, _, _| log.borrow_mut().push("41f4c0".to_string()),
            || {
                log.borrow_mut().push("54a5f0".to_string());
                5
            },
        );
        assert_eq!(ret, 5);
        assert_eq!(
            *log.borrow(),
            vec![
                "42e790".to_string(),
                "42e8a0(4)".to_string(),
                "42ed40(4)".to_string(),
                "42e8a0(5)".to_string(),
                "42ed40(5)".to_string(),
                "4217f0".to_string(),
                "42f190(0,0,0,0,0,0,0,0)".to_string(),
                "54adf0(0x4a0,0)".to_string(),
                "42f190(0,0,0,0,0,0,0,1)".to_string(),
                "54adf0(0xffffffff,0)".to_string(),
                "54a5f0".to_string(),
            ]
        );
    }

    #[test]
    fn r617fh_4522c0_parse_loop_control_flow() {
        assert_eq!(&R617FH_CODE[9][0x11..0x14], &[0x89, 0x45, 0x76]);
        assert_eq!(&R617FH_CODE[9][0x7E..0x82], &[0x83, 0x7D, 0x0E, 0x00]);
        assert_eq!(R617FH_DIRECT_CALLS[9].len(), 6);

        // first call fails -> return 0, ctx/a1 untouched.
        let mut first = 0u32;
        let mut ctx_field4 = 41u32;
        let mut it = 0u32;
        let mut v7 = [0u32; 27];
        let ret = r617fh_4522c0(
            &mut first,
            &mut ctx_field4,
            &mut it,
            &mut v7,
            || 0,
            || panic!("453660 must not run"),
            |_| panic!("4512a0 must not run"),
            |_, _| panic!("4515c0 must not run"),
            |_, _| panic!("451770 must not run"),
            |_, _| panic!("452380 must not run"),
        );
        assert_eq!(ret, 0);
        assert_eq!((first, ctx_field4), (0, 41));

        // second call (453660) fails after *a1 = ctx.field4, ctx.field4++.
        let mut first = 0u32;
        let mut ctx_field4 = 41u32;
        let mut it = 0u32;
        let mut v7 = [0u32; 27];
        let ret = r617fh_4522c0(
            &mut first,
            &mut ctx_field4,
            &mut it,
            &mut v7,
            || 1,
            || 0,
            |_| panic!("4512a0 must not run"),
            |_, _| panic!("4515c0 must not run"),
            |_, _| panic!("451770 must not run"),
            |_, _| panic!("452380 must not run"),
        );
        assert_eq!(ret, 0);
        assert_eq!((first, ctx_field4), (41, 42));

        // full loop: 4515c0 -> 1 (v7[11]=1), 451770 -> 1 (v7[11]=0), 451770 -> 0.
        let log = RefCell::new(Vec::<(&'static str, u32, u32)>::new());
        let mut first = 0u32;
        let mut ctx_field4 = 41u32;
        let mut it = 0u32;
        let mut v7 = [0u32; 27];
        let ret = r617fh_4522c0(
            &mut first,
            &mut ctx_field4,
            &mut it,
            &mut v7,
            || 1,
            || 1,
            |a| {
                log.borrow_mut().push(("4512a0", *a, 0));
                1
            },
            |itp, v7p| {
                log.borrow_mut().push(("4515c0", *itp, v7p[0]));
                *itp = 1;
                v7p[0] = 0xAA;
                v7p[11] = 1;
                1
            },
            |_, v7p| {
                log.borrow_mut().push(("451770", v7p[0], v7p[11]));
                if v7p[11] != 0 {
                    v7p[11] = 0;
                    1
                } else {
                    0
                }
            },
            |a, b| {
                log.borrow_mut().push(("452380", a, b));
                1
            },
        );
        assert_eq!(ret, 1);
        assert_eq!((first, ctx_field4), (41, 42));
        assert_eq!(it, 1);
        assert_eq!(v7[0], 0xAA);
        assert_eq!(v7[11], 0);
        assert_eq!(
            *log.borrow(),
            vec![
                ("4512a0", 41, 0),
                ("4515c0", 0, 0),
                ("452380", 41, 0xAA),
                ("451770", 0xAA, 1),
                ("451770", 0xAA, 0),
            ]
        );

        // v7[11] == 0 on entry -> 452380 is skipped entirely.
        let mut first = 0u32;
        let mut ctx_field4 = 0u32;
        let mut it = 0u32;
        let mut v7 = [0u32; 27];
        let ret = r617fh_4522c0(
            &mut first,
            &mut ctx_field4,
            &mut it,
            &mut v7,
            || 1,
            || 1,
            |_| 0,
            |_, _| 1,
            |_, _| 0,
            |_, _| panic!("452380 skipped when v7[11] == 0"),
        );
        assert_eq!(ret, 1);
    }

    #[test]
    fn r617fh_49cd70_selects_block_zeroes_and_copies_buffers() {
        assert_eq!(R617FH_49CD70_BLOCK_A[4], 10);
        assert_eq!(R617FH_49CD70_BLOCK_A[20], 1);
        assert_eq!(R617FH_49CD70_BLOCK_B[4], 0);
        assert_eq!(R617FH_49CD70_BLOCK_B[20], 0);
        assert_eq!(R617FH_49CD70_7C4CDC, [0; 7]);
        assert_eq!(R617FH_49CD70_7C4B40, [10; 7]);
        assert_eq!(R617FH_49CD70_GLOBAL_LEN, 0x148);
        assert_eq!(R617FH_49CD70_OFF_F8 - R617FH_49CD70_OFF_B4, 0x44);
        assert_eq!(
            &R617FH_CODE[10][0x14..0x1B],
            &[0xC7, 0x45, 0xFC, 0x84, 0x4B, 0x7C, 0x00]
        );
        assert_eq!(
            &R617FH_CODE[10][0x1D..0x24],
            &[0xC7, 0x45, 0xFC, 0x30, 0x4B, 0x7C, 0x00]
        );

        // a1 == 0 -> block 0x7C4B30 (block[4]=10, block[0x50]=1).
        let mut g = [0xAAu8; 0x148];
        let mut seen_472920: Vec<u32> = Vec::new();
        let mut seen_450b50: Vec<(u32, u32)> = Vec::new();
        let mut seen_49c670: Vec<u32> = Vec::new();
        let ret = r617fh_49cd70(
            0,
            &R617FH_49CD70_BLOCK_A,
            &R617FH_49CD70_BLOCK_B,
            &mut g,
            0,
            10,
            |x| {
                seen_472920.push(x);
                0xDEAD_BEEF
            },
            |a, b, buf| {
                seen_450b50.push((a, b));
                assert_eq!(buf[0], 0);
                buf[R617FH_49CD70_OFF_B4] = 0x22;
                buf[0x1C] = 0x11;
            },
            |a, buf| {
                seen_49c670.push(a);
                assert_eq!(buf[R617FH_49CD70_OFF_B4], 0x22);
                0x1234
            },
        );
        assert_eq!(ret, 0x1234);
        assert_eq!(seen_472920, vec![10]);
        assert_eq!(seen_450b50, vec![(1, 0)]);
        assert_eq!(seen_49c670, vec![10]);
        // 80-byte copy 0x72B464 -> 0x72B4F8 (offset 0x1C -> 0xB0).
        assert_eq!(g[0xB0], 0x11);
        assert_eq!(g[0xB0 + 79], 0);
        // 40-byte copy 0x72B4B4 -> 0x72B548 (offset 0x6C -> 0x100).
        assert_eq!(g[0x100], 0x22);
        assert_eq!(g[0x100 + 39], 0);
        // The whole 0x148 region was zeroed first (0xAA gone).
        assert_eq!(g[0], 0);
        assert_eq!(g[0x147], 0);

        // a1 != 0 -> block 0x7C4B84 (block[4]=0, block[0x50]=0).
        let mut g = [0xAAu8; 0x148];
        let mut seen_472920: Vec<u32> = Vec::new();
        let mut seen_450b50: Vec<(u32, u32)> = Vec::new();
        let ret = r617fh_49cd70(
            1,
            &R617FH_49CD70_BLOCK_A,
            &R617FH_49CD70_BLOCK_B,
            &mut g,
            0,
            10,
            |x| {
                seen_472920.push(x);
                0
            },
            |a, b, _| seen_450b50.push((a, b)),
            |_, _| 7,
        );
        assert_eq!(ret, 7);
        assert_eq!(seen_472920, vec![0]);
        assert_eq!(seen_450b50, vec![(0, 0)]);
        assert_eq!(g, [0u8; 0x148]);
    }

    #[test]
    fn r617fh_5468e0_priority_map_and_thread_selection() {
        assert_eq!(R617FH_5468E0_9E6CA8, [1; 7]);
        assert_eq!(R617FH_5468E0_9E6CA0, [1000, 448, 440, 448, 468, 424, 420]);
        assert_eq!(R617FH_5468E0_JUMP[0], 0x0054_6908);
        assert_eq!(R617FH_5468E0_JUMP[6], 0x0054_6950);
        assert_eq!(R617FH_5468E0_IAT_SET_PRIORITY[5], 0x7673_0960);
        assert_eq!(R617FH_5468E0_IAT_GET_CURRENT[0], 0x7619_EA50);
        // Every jump-table target lies inside the 181-byte body.
        for &t in R617FH_5468E0_JUMP.iter() {
            assert!(t >= 0x0054_68E0 && t < 0x0054_68E0 + 181, "{t:#x}");
        }
        assert_eq!(
            &R617FH_CODE[11][6..13],
            &[0x83, 0x3D, 0xA8, 0x6C, 0x9E, 0x00, 0x00]
        );
        assert_eq!(&R617FH_CODE[11][0x19..0x1C], &[0x8D, 0x43, 0x03]);
        // jump target for a2 == 3 (index 6): mov eax, 0xf.
        let off3 = (R617FH_5468E0_JUMP[6] - R617FH_EAS[11]) as usize;
        assert_eq!(
            &R617FH_CODE[11][off3..off3 + 5],
            &[0xB8, 0x0F, 0x00, 0x00, 0x00]
        );

        let expected: [(i32, i32); 9] = [
            (-3, -15),
            (-2, -2),
            (-1, -1),
            (0, 0),
            (1, 1),
            (2, 2),
            (3, 15),
            (4, 0),
            (-4, 0),
        ];
        for (a2, priority) in expected {
            let mut got: Option<(u32, i32)> = None;
            let ret = r617fh_5468e0(
                0,
                a2,
                1,
                1000,
                |_| panic!("9E6CA8 != 0 -> no 546540"),
                |_| panic!("a1 == 0 -> hThread"),
                || panic!("a1 == 0 -> hThread"),
                |th, p| {
                    got = Some((th, p));
                    1
                },
            );
            assert_eq!(got, Some((1000, priority)), "a2={a2}");
            assert_eq!(ret, 1);
        }

        // a1 == -1 -> GetCurrentThread(); a1 == pointer -> *a1.
        let mut got: Option<(u32, i32)> = None;
        let _ = r617fh_5468e0(
            u32::MAX,
            2,
            1,
            1000,
            |_| panic!(),
            |_| panic!("a1 == -1 does not dereference"),
            || 0xABCD,
            |th, p| {
                got = Some((th, p));
                0
            },
        );
        assert_eq!(got, Some((0xABCD, 2)));
        let mut got: Option<(u32, i32)> = None;
        let _ = r617fh_5468e0(
            0x5555,
            1,
            1,
            1000,
            |_| panic!(),
            |p| {
                assert_eq!(p, 0x5555);
                0x7777
            },
            || panic!("pointer path does not call GetCurrentThread"),
            |th, p| {
                got = Some((th, p));
                0
            },
        );
        assert_eq!(got, Some((0x7777, 1)));

        // 9E6CA8 == 0 -> sub_546540(a1) is invoked first.
        let mut init_seen: Vec<u32> = Vec::new();
        let mut got: Option<(u32, i32)> = None;
        let _ = r617fh_5468e0(
            0x5555,
            0,
            0,
            1000,
            |a| init_seen.push(a),
            |_| 0x7777,
            || panic!(),
            |th, p| {
                got = Some((th, p));
                0
            },
        );
        assert_eq!(init_seen, vec![0x5555]);
        assert_eq!(got, Some((0x7777, 0)));
    }

    #[test]
    fn r617fh_568c00_bounds_format_switch_and_row_offsets() {
        assert_eq!(R617FH_568C00_FORMAT, [16; 7]);
        assert_eq!(R617FH_568C00_BASE, [0; 7]);
        assert_eq!(R617FH_568C00_COL_PTR, [0; 7]);
        assert_eq!(R617FH_568C00_ROW_PTR[0], 0x052E_0830);
        assert_eq!(R617FH_568C00_ROW_PTR[6], 0x028D_0830);
        assert_eq!(R617FH_568C00_ROW_HEAD, [0, 2, 4, 6, 8, 10, 12, 14]);
        assert_eq!(
            &R617FH_CODE[12][0x12..0x18],
            &[0x3B, 0x05, 0x84, 0x44, 0x5C, 0x00]
        );
        assert_eq!(&R617FH_CODE[12][0x49..0x4B], &[0x3C, 0x0F]);

        // 7/7 dumps: all four bounds are 0 -> the function always returns 0.
        for i in 0..7 {
            let mut hit = false;
            let v = r617fh_568c00(
                0,
                0,
                R617FH_568C00_MIN_X[i] as i32,
                R617FH_568C00_MAX_X[i] as i32,
                R617FH_568C00_MIN_Y[i] as i32,
                R617FH_568C00_MAX_Y[i] as i32,
                R617FH_568C00_FORMAT[i],
                R617FH_568C00_BASE[i],
                &[],
                &[],
                |_| {
                    hit = true;
                    0
                },
            );
            assert_eq!(v, 0);
            assert!(!hit);
        }

        // Synthetic view using the dump-derived row-offset pattern (stride 2).
        let rows: Vec<u32> = (0..64).map(|i| i * 2).collect();
        let cols: Vec<u32> = (0..64).map(|i| i * 2).collect();
        let base = 0x1000u32;
        let mut mem = vec![0u8; 0x2000];
        let p = (base + 2 * 5 + 2 * 3) as usize; // a1=5, a2=3 -> 0x1010
        mem[p] = 0xEF;
        mem[p + 1] = 0xBE;
        mem[p - 1] = 0x11;
        mem[p + 2] = 0x44;
        mem[p + 3] = 0x33;
        // even row (a1=4) has its own address base+2*4+2*3 = 0x100E.
        mem[(base + 2 * 4 + 2 * 3) as usize] = 0x7B;
        let read = |va: u32| -> u8 { mem[va as usize] };

        // format 0x10 (dump value): u16 little-endian.
        assert_eq!(
            r617fh_568c00(5, 3, 0, 64, 0, 64, 0x10, base, &rows, &cols, read),
            0xBEEF
        );
        assert_eq!(
            r617fh_568c00(5, 3, 0, 64, 0, 64, 0x0F, base, &rows, &cols, read),
            0xBEEF
        );
        // format 8: byte.
        assert_eq!(
            r617fh_568c00(5, 3, 0, 64, 0, 64, 8, base, &rows, &cols, read),
            0xEF
        );
        // format 4: a1 odd -> high nibble, a1 even -> low nibble.
        assert_eq!(
            r617fh_568c00(5, 3, 0, 64, 0, 64, 4, base, &rows, &cols, read),
            0xE
        );
        assert_eq!(
            r617fh_568c00(4, 3, 0, 64, 0, 64, 4, base, &rows, &cols, read),
            0xB
        );
        // format 0x18: u32(p - 1) >> 8.
        assert_eq!(
            r617fh_568c00(5, 3, 0, 64, 0, 64, 0x18, base, &rows, &cols, read),
            0x0044_BEEFu32
        );
        // format 0x20: u32(p).
        assert_eq!(
            r617fh_568c00(5, 3, 0, 64, 0, 64, 0x20, base, &rows, &cols, read),
            0x3344_BEEFu32
        );
        // unsupported formats -> 0.
        for f in [0u8, 3, 5, 7, 9, 0x0E, 0x11, 0x1F, 0x21] {
            assert_eq!(
                r617fh_568c00(5, 3, 0, 64, 0, 64, f, base, &rows, &cols, read),
                0,
                "format {f:#x}"
            );
        }
        // bounds: max is exclusive, min inclusive.
        for (x, y) in [(-1, 0), (64, 0), (0, -1), (0, 64)] {
            assert_eq!(
                r617fh_568c00(x, y, 0, 64, 0, 64, 0x20, base, &rows, &cols, read),
                0,
                "({x},{y})"
            );
        }
        assert_eq!(
            r617fh_568c00(0, 0, 0, 64, 0, 64, 0x20, base, &rows, &cols, read),
            0
        );
    }

    #[test]
    fn r617fh_4337d0_fov_range_and_inverse() {
        assert_eq!(R617FH_4337D0_5AEF30, [0x4120_0000; 7]);
        assert_eq!(R617FH_4337D0_5AEF34, [0x41A0_0000; 7]);
        assert_eq!(R617FH_4337D0_5AEF38, [0x3F80_0000; 7]);
        assert_eq!(R617FH_4337D0_5AEF3C, [0x3DCC_CCCD; 7]);
        assert_eq!(R617FH_4337D0_5AEF40, [0x3F80_0000; 7]);
        assert_eq!(R617FH_4337D0_64F1B4, [0; 7]);
        assert_eq!(f32::from_bits(0x4120_0000), 10.0);
        assert_eq!(f32::from_bits(0x41A0_0000), 20.0);
        assert_eq!(f32::from_bits(0x3DCC_CCCD), 0.1);
        assert_eq!(
            &R617FH_CODE[13][0x10..0x16],
            &[0x89, 0x15, 0x38, 0xEF, 0x5A, 0x00]
        );
        assert_eq!(&R617FH_CODE[13][0x87..0x8B], &[0x83, 0x78, 0x7C, 0x00]);

        let mut out = R617fh4337d0Out {
            fov_5aef38: 0,
            near_5aef30: 0,
            far_5aef34: 0,
            inv_5aef3c: 0,
            dword_64f1b4: 0,
            sign_5aef40: 0,
        };
        // Feeding the dump object fields reproduces the dump globals bit-for-bit.
        let ret = r617fh_4337d0(
            0x3F80_0000,
            0x4120_0000,
            0x41A0_0000,
            0,
            0,
            1.0,
            0x1234,
            &mut out,
        );
        assert_eq!(ret, 0x1234);
        assert_eq!(out.fov_5aef38, 0x3F80_0000);
        assert_eq!(out.near_5aef30, 0x4120_0000);
        assert_eq!(out.far_5aef34, 0x41A0_0000);
        assert_eq!(out.inv_5aef3c, 0x3DCC_CCCD);
        assert_eq!(out.dword_64f1b4, 0);
        assert_eq!(out.sign_5aef40, 0x3F80_0000);

        // far below near+1 -> v3 = near+1; a2 scales both inputs.
        let ret = r617fh_4337d0(
            1.0f32.to_bits(),
            10.0f32.to_bits(),
            5.0f32.to_bits(),
            0xDEAD_BEEF,
            1,
            1.0,
            9,
            &mut out,
        );
        assert_eq!(ret, 9);
        assert_eq!(out.near_5aef30, 10.0f32.to_bits());
        assert_eq!(out.far_5aef34, 11.0f32.to_bits());
        assert_eq!(out.inv_5aef3c, 1.0f32.to_bits());
        assert_eq!(out.dword_64f1b4, 0xDEAD_BEEF);
        assert_eq!(out.sign_5aef40, (-1.0f32).to_bits());

        // a2 = 0.5: near 5, far 10, inv = 1/5 = 0.2.
        let _ = r617fh_4337d0(
            1.0f32.to_bits(),
            10.0f32.to_bits(),
            20.0f32.to_bits(),
            7,
            0,
            0.5,
            0,
            &mut out,
        );
        assert_eq!(out.near_5aef30, 5.0f32.to_bits());
        assert_eq!(out.far_5aef34, 10.0f32.to_bits());
        assert_eq!(out.inv_5aef3c, 0.2f32.to_bits());
        assert_eq!(out.dword_64f1b4, 7);
        assert_eq!(out.sign_5aef40, 1.0f32.to_bits());

        // boundary: far == near+1 uses far (<= comparison keeps the same value).
        let _ = r617fh_4337d0(
            0,
            10.0f32.to_bits(),
            11.0f32.to_bits(),
            0,
            0,
            1.0,
            0,
            &mut out,
        );
        assert_eq!(out.far_5aef34, 11.0f32.to_bits());
        assert_eq!(out.inv_5aef3c, 1.0f32.to_bits());
    }
}
