//! Round 619 Batch GA -- dump-numeric alignment of 14 functions (90-92 B).
//!
//! Every code byte, direct `call rel32` target and immediate quoted below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! Global/table values quoted in the tests were read through the same kit.
//! No image or perceptual metric is involved.
//!
//! Disassembly corrections to the Hex-Rays listing (dump bytes are authoritative):
//! * `sub_5240A0`: the first argument of `sub_548660` is `eax=a2+2` (not `a1`);
//!   the incoming eax is only spilled at [ebp-0x10] and never reloaded.
//! * `sub_57C9F0`: `_CHP` @ 0x546C28 sets the x87 control-word high byte to 0x1F
//!   (RC=11, truncate) before `frndint`, so the product is truncated toward zero.
//! * `sub_421BB0`: `ecx = (127 * dword_7C3D00) >> 7` (arithmetic), not the plain
//!   dword the decompiler prints.

#![allow(dead_code)]

// ===========================================================================
// Dump code pins (7/7 identical bodies, 90-92 B each)
// ===========================================================================

/// Dump order used by every `R619GA_*` per-dump array.
pub const R619GA_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R619GA_NAMES: [&str; 14] = [
    "sub_501800",
    "sub_522670",
    "sub_5240A0",
    "sub_563D2C",
    "sub_56F760",
    "sub_57C9F0",
    "sub_47A5A0",
    "sub_4E6B70",
    "sub_4E8920",
    "sub_513580",
    "sub_530360",
    "sub_53D000",
    "sub_5704F0",
    "sub_421BB0",
];

pub const R619GA_EAS: [u32; 14] = [
    0x00501800, 0x00522670, 0x005240A0, 0x00563D2C, 0x0056F760, 0x0057C9F0, 0x0047A5A0, 0x004E6B70,
    0x004E8920, 0x00513580, 0x00530360, 0x0053D000, 0x005704F0, 0x00421BB0,
];

pub const R619GA_SIZES: [u16; 14] = [90, 90, 90, 90, 90, 90, 91, 91, 91, 91, 91, 91, 91, 92];

pub const R619GA_CODE_SHA256: [&str; 14] = [
    "60c0cf2fc3fc037388854d91b919d9be1bca0739f0e55a4509331871bdb61cbe",
    "99dc83e316616371c5f6733ae262758123565f5da52807202f1948f24f4eea9e",
    "6816e861fcf834e636297d13834d5e936ea8d38b3d25fdb5a3d34f0a505dca4b",
    "46450904a357ffacd928d15f17a2a5769c412ec79efe73a8af5d686db091e406",
    "7d17b332531de47ad213ee6c9ce38342aab8acf3422d6a77b4fff48ce5c4ca45",
    "faf72c6a3668518aa08789c1408c22d952bd77490638793759b0971294cb582b",
    "ae8a96fe975c6d4fc98f78bb5511c32c0a6e867fb5d89d9a60f17aeaf8e75b7d",
    "5b54719654be2943f3b3dd64a942a89d5e83fc7418dceeff4692cf02c9b7865a",
    "2cca4604c15345c31ad205ba3243bfbd1324a3493f41f89dee38a65a9924ebe7",
    "91526ee14df13cbc189700bed973b41ea1f9338bc533d3ae96e1a999e756113d",
    "b6ace5d0b5e4f494b82bc3f34557863ac00e11f26c45f3eadbed34c701743623",
    "68aa2e65fe2c52db40a9e6c3535f2c7dd38ead327d567693fc275305d99d048d",
    "a961838c4bd2dc9d323a4e09957bb03a593fdc694935c770046f17220792de46",
    "54d050fcb84c2d83fe57d4a006d868311ac337f271a3434977f64507f81e26d9",
];

pub const R619GA_CODE_FNV64: [u64; 14] = [
    0xBA3840B5CEB8A321,
    0x32EA267D284DDF8B,
    0xBE43DA93A446E177,
    0xB63E1CA8A5D91C30,
    0x7598ACC7591D996D,
    0xDF0A1484343BBF90,
    0x0CA07344B524376E,
    0xDCC53034D1B3339B,
    0x444929FC16422822,
    0x959A7F410E85BE47,
    0xF04AD18E67118B37,
    0x1A8BFD961ED19448,
    0x694B02AE4E5E246A,
    0xEB909BCD56780BFC,
];

pub const R619GA_CODE: [&[u8]; 14] = [
    &[
        0x53, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xD9, 0x80,
        0x3C, 0x04, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xD9, 0x80, 0x34, 0x04, 0x00, 0x00, 0xD8, 0xC8,
        0xD9, 0xC9, 0xD8, 0xC8, 0xD8, 0xC1, 0xD9, 0xFA, 0xDD, 0xC1, 0x8B, 0x45, 0xFC, 0xD9, 0x98,
        0xF4, 0x04, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xD9, 0xEE, 0xD8, 0x98, 0x3C, 0x04, 0x00, 0x00,
        0xDF, 0xE0, 0x9E, 0x76, 0x12, 0x8B, 0x45, 0xFC, 0x8A, 0x98, 0xF7, 0x04, 0x00, 0x00, 0x80,
        0xF3, 0x80, 0x88, 0x98, 0xF7, 0x04, 0x00, 0x00, 0x89, 0xD0, 0x89, 0xEC, 0x5D, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x0C, 0x01, 0x00, 0x00, 0x89, 0x45, 0xFC, 0x8B, 0x45,
        0xFC, 0xC1, 0xE0, 0x02, 0x89, 0xC2, 0xC1, 0xE0, 0x03, 0x29, 0xD0, 0x05, 0x74, 0xF2, 0x5B,
        0x00, 0x50, 0xB8, 0x03, 0x00, 0x00, 0x00, 0xE8, 0x36, 0xA3, 0xFD, 0xFF, 0x50, 0x68, 0x46,
        0xED, 0x59, 0x00, 0x8D, 0x85, 0xF4, 0xFE, 0xFF, 0xFF, 0x50, 0xE8, 0xD4, 0x37, 0x02, 0x00,
        0x83, 0xC4, 0x10, 0xBA, 0x10, 0x00, 0x00, 0x00, 0x8D, 0x85, 0xF4, 0xFE, 0xFF, 0xFF, 0xE8,
        0x81, 0x5E, 0x02, 0x00, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x89, 0x5D, 0xF8,
        0x8B, 0x45, 0xF4, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8A, 0x40, 0x01, 0x25, 0xFF, 0x00,
        0x00, 0x00, 0x8B, 0x14, 0x85, 0x88, 0x1A, 0x66, 0x00, 0x81, 0xC2, 0x1C, 0x02, 0x00, 0x00,
        0x8B, 0x45, 0xFC, 0xBB, 0xB0, 0x00, 0x00, 0x00, 0x83, 0xC0, 0x02, 0xE8, 0x83, 0x45, 0x02,
        0x00, 0x66, 0x83, 0x3D, 0x0C, 0x65, 0x82, 0x00, 0x00, 0x74, 0x0F, 0x8B, 0x55, 0xFC, 0xBB,
        0xB2, 0x00, 0x00, 0x00, 0x31, 0xC0, 0xE8, 0x0A, 0x73, 0xFD, 0xFF, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x53, 0x51, 0x56, 0x57, 0x55, 0x8B, 0x4A, 0x48, 0x01, 0x48, 0x48, 0x8B, 0x70, 0x54, 0x8B,
        0x4A, 0x54, 0x01, 0xCE, 0x89, 0x70, 0x54, 0x8B, 0x78, 0x5C, 0x8B, 0x4A, 0x5C, 0x01, 0xCF,
        0x89, 0x78, 0x5C, 0x8B, 0x68, 0x74, 0x8B, 0x4A, 0x74, 0x01, 0xCD, 0x89, 0x68, 0x74, 0x8B,
        0x98, 0x80, 0x00, 0x00, 0x00, 0x03, 0x9A, 0x80, 0x00, 0x00, 0x00, 0x8B, 0x70, 0x64, 0x89,
        0x98, 0x80, 0x00, 0x00, 0x00, 0x85, 0xF6, 0x75, 0x06, 0x5D, 0x5F, 0x5E, 0x59, 0x5B, 0xC3,
        0x8B, 0x52, 0x64, 0x8D, 0x3C, 0x16, 0x89, 0x78, 0x64, 0x5D, 0x5F, 0x5E, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x56, 0x57, 0x55, 0x83, 0xEC, 0x04, 0x8B, 0x6C, 0x24, 0x14, 0x89, 0xC7, 0x89, 0xDE, 0x31,
        0xDB, 0x83, 0xFA, 0xFF, 0x74, 0x1C, 0x89, 0xE8, 0x89, 0x55, 0x1C, 0xE8, 0x61, 0xEB, 0xFF,
        0xFF, 0x89, 0x04, 0x24, 0x85, 0xC0, 0x75, 0x18, 0x89, 0xD8, 0x83, 0xC4, 0x04, 0x5D, 0x5F,
        0x5E, 0xC2, 0x04, 0x00, 0x89, 0xCB, 0x89, 0xF2, 0xE8, 0xE6, 0xFE, 0xFF, 0xFF, 0x89, 0xC3,
        0xEB, 0xE8, 0x55, 0x89, 0xF3, 0x8B, 0x74, 0x24, 0x04, 0x8B, 0x50, 0x0C, 0x89, 0xF8, 0xFF,
        0x56, 0x04, 0x89, 0xC3, 0x89, 0xD8, 0x83, 0xC4, 0x04, 0x5D, 0x5F, 0x5E, 0xC2, 0x04, 0x00,
    ],
    &[
        0x51, 0x52, 0x56, 0x57, 0x55, 0x83, 0xEC, 0x08, 0x89, 0x44, 0x24, 0x04, 0xDB, 0x44, 0x24,
        0x04, 0xD8, 0x4C, 0x24, 0x20, 0xE8, 0x1F, 0xA2, 0xFC, 0xFF, 0xDB, 0x1C, 0x24, 0xB9, 0x02,
        0x00, 0x00, 0x00, 0x3B, 0x0C, 0x24, 0x7F, 0x11, 0x8B, 0x34, 0x24, 0x8B, 0x04, 0x24, 0x89,
        0xC2, 0xC1, 0xFA, 0x1F, 0xF7, 0xF9, 0x85, 0xD2, 0x75, 0x0F, 0x8B, 0x3C, 0x24, 0x39, 0xF9,
        0x74, 0x0F, 0x8D, 0x6F, 0x01, 0x89, 0x2C, 0x24, 0xEB, 0xD6, 0x41, 0x39, 0xF1, 0x7E, 0xDE,
        0xEB, 0xEA, 0x89, 0xF8, 0x83, 0xC4, 0x08, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0xC2, 0x04, 0x00,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45,
        0xFC, 0x8B, 0x45, 0xFC, 0x80, 0x48, 0x08, 0x80, 0x8B, 0x45, 0xFC, 0x80, 0x60, 0x08, 0xDF,
        0x8B, 0x45, 0xFC, 0x8B, 0x50, 0x70, 0x8B, 0x45, 0xFC, 0x89, 0x50, 0x60, 0x8B, 0x45, 0xFC,
        0x8B, 0x50, 0x74, 0x8B, 0x45, 0xFC, 0x89, 0x50, 0x64, 0x8B, 0x45, 0xFC, 0x8B, 0x50, 0x78,
        0x8B, 0x45, 0xFC, 0x89, 0x50, 0x68, 0x8B, 0x45, 0xFC, 0x8B, 0x50, 0x7C, 0x8B, 0x45, 0xFC,
        0x89, 0x50, 0x6C, 0x8B, 0x45, 0xF8, 0xE8, 0xFA, 0xFD, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x5A,
        0xC3,
    ],
    &[
        0x51, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC,
        0x8B, 0x15, 0x0C, 0xDD, 0x81, 0x00, 0x85, 0xD2, 0x74, 0x39, 0x8B, 0x7D, 0xF8, 0x8D, 0x72,
        0x10, 0xA5, 0xA5, 0xA5, 0x8B, 0x02, 0x01, 0xC0, 0x89, 0xC2, 0xC1, 0xE0, 0x08, 0x29, 0xD0,
        0x89, 0xC2, 0x8B, 0x0D, 0xE8, 0xCE, 0x5B, 0x00, 0xC1, 0xFA, 0x1F, 0xF7, 0xF9, 0x3D, 0xFF,
        0x00, 0x00, 0x00, 0x7C, 0x05, 0xB8, 0xFF, 0x00, 0x00, 0x00, 0x8B, 0x55, 0xFC, 0x89, 0x02,
        0xB8, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x02, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x59,
        0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x31, 0xD2, 0x89, 0x55, 0xFC, 0xEB, 0x03,
        0xFF, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x3B, 0x05, 0x48, 0xEB, 0x81, 0x00, 0x7D, 0x11, 0x8B,
        0x45, 0xFC, 0x8B, 0x04, 0xC5, 0x60, 0xEB, 0x81, 0x00, 0xE8, 0xE4, 0xD1, 0x05, 0x00, 0xEB,
        0xE1, 0x83, 0x3D, 0x44, 0xEB, 0x81, 0x00, 0x00, 0x75, 0x07, 0xE8, 0xC4, 0xC6, 0x05, 0x00,
        0xEB, 0x17, 0xA1, 0x24, 0x15, 0x82, 0x00, 0xE8, 0xD8, 0x94, 0x06, 0x00, 0x6A, 0x00, 0xFF,
        0x15, 0xE8, 0x7F, 0x9E, 0x00, 0xE8, 0x8B, 0x07, 0xF8, 0xFF, 0x89, 0xEC, 0x5D, 0x5A, 0x59,
        0xC3,
    ],
    &[
        0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0xA1, 0xC8, 0x90, 0x82, 0x00,
        0x89, 0x45, 0xF8, 0xC7, 0x45, 0xFC, 0x05, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF4, 0x01, 0x45,
        0xF8, 0x83, 0x7D, 0xF8, 0x05, 0x7C, 0x05, 0x31, 0xF6, 0x89, 0x75, 0xF8, 0x83, 0x7D, 0xF8,
        0x00, 0x7D, 0x07, 0xC7, 0x45, 0xF8, 0x04, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0xE8, 0xE1,
        0xEB, 0xFF, 0xFF, 0x85, 0xC0, 0x75, 0x0B, 0x8B, 0x45, 0xF8, 0x3B, 0x05, 0xC8, 0x90, 0x82,
        0x00, 0x75, 0xCB, 0x8B, 0x45, 0xF8, 0xA3, 0xC8, 0x90, 0x82, 0x00, 0x89, 0xEC, 0x5D, 0x5E,
        0xC3,
    ],
    &[
        0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x89, 0x45, 0xEC, 0x89, 0x55, 0xF0, 0x89, 0x5D,
        0xF4, 0x31, 0xD2, 0x89, 0x55, 0xF8, 0xEB, 0x06, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x8B,
        0x45, 0xF8, 0x3B, 0x45, 0xF0, 0x7D, 0x2F, 0x31, 0xF6, 0x89, 0x75, 0xFC, 0xEB, 0x0D, 0x8B,
        0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x8B, 0x45, 0xEC, 0x83, 0x45, 0xEC, 0x02, 0x8B, 0x45, 0xFC,
        0x3B, 0x45, 0xF4, 0x7D, 0xD6, 0x8B, 0x45, 0xEC, 0xF6, 0x40, 0x01, 0x80, 0x75, 0xE2, 0xB8,
        0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5E, 0xC3, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5E,
        0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x31, 0xD2, 0x89,
        0x55, 0xFC, 0xEB, 0x06, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x04, 0x7D,
        0x36, 0x8B, 0x45, 0xF4, 0x03, 0x45, 0xFC, 0x8B, 0x55, 0xF8, 0x03, 0x55, 0xFC, 0x8A, 0x00,
        0x3A, 0x02, 0x76, 0x09, 0xB8, 0xFF, 0xFF, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0xC3, 0x8B, 0x55,
        0xF4, 0x03, 0x55, 0xFC, 0x8B, 0x45, 0xF8, 0x03, 0x45, 0xFC, 0x8A, 0x12, 0x3A, 0x10, 0x73,
        0xC7, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3, 0x31, 0xC0, 0x89, 0xEC, 0x5D,
        0xC3,
    ],
    &[
        0x52, 0x3C, 0x30, 0x72, 0x0E, 0x3C, 0x39, 0x77, 0x0A, 0x25, 0xFF, 0x00, 0x00, 0x00, 0x83,
        0xE8, 0x30, 0x5A, 0xC3, 0x25, 0xFF, 0x00, 0x00, 0x00, 0xE8, 0xB3, 0x26, 0xFE, 0xFF, 0x89,
        0xC2, 0x3C, 0x61, 0x72, 0x0D, 0x3C, 0x69, 0x77, 0x09, 0x31, 0xC0, 0x88, 0xD0, 0x83, 0xE8,
        0x57, 0x5A, 0xC3, 0x3C, 0x6A, 0x72, 0x0E, 0x3C, 0x72, 0x77, 0x0A, 0x25, 0xFF, 0x00, 0x00,
        0x00, 0x83, 0xE8, 0x57, 0x5A, 0xC3, 0x3C, 0x73, 0x72, 0x0E, 0x3C, 0x7A, 0x77, 0x0A, 0x25,
        0xFF, 0x00, 0x00, 0x00, 0x83, 0xE8, 0x57, 0x5A, 0xC3, 0xB8, 0x25, 0x00, 0x00, 0x00, 0x5A,
        0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x83, 0x3D, 0xEC,
        0x4B, 0x7C, 0x00, 0x01, 0x75, 0x17, 0x83, 0x7D, 0xF8, 0x00, 0x74, 0x07, 0xB8, 0x00, 0xC0,
        0x00, 0x00, 0xEB, 0x05, 0xB8, 0xFF, 0x3F, 0x00, 0x00, 0x89, 0x45, 0xFC, 0xEB, 0x05, 0x31,
        0xDB, 0x89, 0x5D, 0xFC, 0x8B, 0x15, 0x00, 0x3D, 0x7C, 0x00, 0x89, 0xD1, 0xC1, 0xE1, 0x07,
        0x29, 0xD1, 0xC1, 0xF9, 0x07, 0x6A, 0x40, 0x8B, 0x5D, 0xFC, 0xBA, 0x0F, 0x00, 0x00, 0x00,
        0xA1, 0xB0, 0xF0, 0x5C, 0x00, 0xE8, 0xEB, 0xC5, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x59,
        0x5B, 0xC3,
    ],
];

/// Direct `call rel32` sites as (offset in body, target VA).
pub const R619GA_DIRECT_CALLS: [&[(u16, u32)]; 14] = [
    &[],
    &[(0x25, 0x004FC9D0), (0x37, 0x00545E80), (0x4A, 0x00548540)],
    &[(0x38, 0x00548660), (0x51, 0x004FB400)],
    &[],
    &[(0x1A, 0x0056E2E0), (0x35, 0x0056F680)],
    &[(0x14, 0x00546C28)],
    &[(0x51, 0x0047A3F0)],
    &[],
    &[
        (0x27, 0x00545B30),
        (0x37, 0x00545020),
        (0x43, 0x00551E40),
        (0x50, 0x00469100),
    ],
    &[(0x3A, 0x005121A0)],
    &[],
    &[],
    &[(0x18, 0x00552BC0)],
    &[(0x50, 0x0042E1F0)],
];

// ===========================================================================
// Shared helpers
// ===========================================================================

pub fn r619ga_fnv64(data: &[u8]) -> u64 {
    let mut h = 0xCBF2_9CE4_8422_2325u64;
    for &b in data {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

/// Decode the `call rel32` target at `off` in a dumped body.
pub fn r619ga_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let end = off.checked_add(5)?;
    if code.get(off..end)?.first() != Some(&0xE8) {
        return None;
    }
    let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
    Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
}

fn r619ga_read_f32(buf: &[u8], off: usize) -> f32 {
    f32::from_le_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]])
}

fn r619ga_write_f32(buf: &mut [u8], off: usize, v: f32) {
    buf[off..off + 4].copy_from_slice(&v.to_le_bytes());
}

// ===========================================================================
// 0x00501800 -- 90 B: signed magnitude sqrt(x^2 + y^2), sign taken from y.
// ===========================================================================

pub const R619GA_501800_LEN: usize = 0x4F8;
pub const R619GA_501800_OFF_X: usize = 0x434; // f32, "1076"
pub const R619GA_501800_OFF_Y: usize = 0x43C; // f32, "1084"
pub const R619GA_501800_OFF_MAG: usize = 0x4F4; // f32, "1268"
pub const R619GA_501800_OFF_SIGN: usize = 0x4F7; // high byte of the f32 at +0x4F4

/// Dump identity of the racer/vehicle object this routine is a method of:
/// `+0x590` (offset 1424) holds `sub_502370` at all eight bases
/// 0x661D98, 0x66286C, 0x663340, 0x663E14, 0x6648E8, 0x6653BC, 0x665E90,
/// 0x666964 in 6/7 dumps (the dialog capture has zeros there).
pub const R619GA_501800_OBJECT_BASE: u32 = 0x0066_1D98;
pub const R619GA_501800_FUNC_PTR_OFF: u32 = 0x590;
pub const R619GA_501800_FUNC_PTR: u32 = 0x0050_2370;

/// pairfinal object 0x661D98: bits of f32 `+0x434`, `+0x43C`, `+0x4F4`.
/// The captured `+0x4F4` (0.19672784) is stale relative to the captured x/y
/// (hypot = 0.15738228), so it is quoted only as an observation.
pub const R619GA_501800_DUMP_PAIRFINAL_XY: [u32; 2] = [0x0000_0000, 0x3E21_28D2];
pub const R619GA_501800_DUMP_PAIRFINAL_MAG: u32 = 0x3E49_7306;

/// `sub_501800` @ 0x00501800 (`eax=a1`, returns `edx`).
///
/// `f32[a1+0x4F4] = sqrt(f32[a1+0x434]^2 + f32[a1+0x43C]^2)`; if
/// `f32[a1+0x43C] < 0.0`, toggle bit 7 of byte `a1+0x4F7` (the sign bit of
/// the f32 just stored). Net effect: `copysign(hypot(x, y), y)`, except that
/// `-0.0` is not toggled because the compare is a strict `< 0`.
pub fn r619ga_501800(rec: &mut [u8; R619GA_501800_LEN], edx: u32) -> u32 {
    let x = r619ga_read_f32(rec, R619GA_501800_OFF_X);
    let y = r619ga_read_f32(rec, R619GA_501800_OFF_Y);
    let mag = (x * x + y * y).sqrt();
    r619ga_write_f32(rec, R619GA_501800_OFF_MAG, mag);
    if y < 0.0 {
        rec[R619GA_501800_OFF_SIGN] ^= 0x80;
    }
    edx
}

// ===========================================================================
// 0x00522670 -- 90 B: build "<prefix><28-byte-table name>.fce" and load it.
// ===========================================================================

pub const R619GA_522670_TABLE: u32 = 0x005B_F274;
pub const R619GA_522670_STRIDE: u32 = 28;
pub const R619GA_522670_FMT_ADDR: u32 = 0x0059_ED46;
pub const R619GA_522670_FMT: &[u8] = b"%s%s.fce";
pub const R619GA_522670_PREFIX_SLOT: u32 = 3;
pub const R619GA_522670_PREFIX_TABLE: u32 = 0x005B_D2DC;
pub const R619GA_522670_PREFIX_PTR: u32 = 0x0059_BABD;
pub const R619GA_522670_PREFIX: &[u8] = b"Data\\GameArt\\";
pub const R619GA_522670_EDX: u32 = 0x10;

/// The two 16-byte name fields at 0x5BF274 and 0x5BF290 (all 7 dumps).
pub const R619GA_522670_RECORDS: [[u8; 16]; 2] = [
    [
        0x48, 0x61, 0x79, 0x42, 0x61, 0x6C, 0x65, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00,
    ],
    [
        0x4D, 0x65, 0x64, 0x69, 0x61, 0x6E, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00,
    ],
];

/// `sub_522670` @ 0x00522670 (`eax=index`).
///
/// `index` selects the 28-byte record at 0x5BF274; the 16-byte NUL-padded name
/// is appended to `sub_4FC9D0(3)` (= off_5BD2DC[3] = "Data\\GameArt\\") and
/// ".fce", formatted with "%s%s.fce" into a 0x10C stack buffer, then passed to
/// `sub_548540(buf, 0x10)`; its result is returned.  Only records 0 ("HayBale")
/// and 1 ("Median") are names in the dumps; the stride is 28 bytes.
pub fn r619ga_522670(
    index: u32,
    records: &[[u8; 16]],
    prefix: &[u8],
    mut load: impl FnMut(&[u8], u32) -> i32,
) -> i32 {
    let raw = &records[index as usize];
    let end = raw.iter().position(|&b| b == 0).unwrap_or(raw.len());
    let mut name = Vec::with_capacity(prefix.len() + end + 4);
    name.extend_from_slice(prefix);
    name.extend_from_slice(&raw[..end]);
    name.extend_from_slice(b".fce");
    load(&name, R619GA_522670_EDX)
}

// ===========================================================================
// 0x005240A0 -- 90 B: copy 0xB0 bytes from record+2 to table[idx]+540, maybe refresh.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R619gaMemCall {
    pub eax: u32,
    pub edx: u32,
    pub ecx: u32,
    pub ebx: u32,
}

/// `dword_661A88[0..8]` in dump order (`pairfinal`, `gstatecheck`,
/// `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`).
pub const R619GA_5240A0_TABLE: [[u32; 8]; 7] = [
    [
        0x0066_1D98,
        0x0066_286C,
        0x0066_3340,
        0x0066_3E14,
        0x0066_48E8,
        0x0066_53BC,
        0x0066_5E90,
        0x0066_6964,
    ],
    [
        0x0066_1D98,
        0x0066_286C,
        0x0066_3340,
        0x0066_3E14,
        0x0066_48E8,
        0x0066_53BC,
        0x0066_5E90,
        0x0066_6964,
    ],
    [
        0x0066_1D98,
        0x0066_286C,
        0x0066_3340,
        0x0066_3E14,
        0x0066_48E8,
        0x0066_53BC,
        0x0066_5E90,
        0x0066_6964,
    ],
    [
        0x0066_1D98,
        0x0066_286C,
        0x0066_3340,
        0x0066_3E14,
        0x0066_48E8,
        0x0066_53BC,
        0x0066_5E90,
        0x0066_6964,
    ],
    [
        0x0066_1D98,
        0x0066_286C,
        0x0066_3340,
        0x0066_3E14,
        0x0066_48E8,
        0x0066_53BC,
        0x0066_5E90,
        0x0066_6964,
    ],
    [0; 8],
    [
        0x0066_1D98,
        0x0066_286C,
        0x0066_3340,
        0x0066_3E14,
        0x0066_48E8,
        0x0066_53BC,
        0x0066_5E90,
        0x0066_6964,
    ],
];

/// `word_82650C` in dump order: 1 in all seven dumps.
pub const R619GA_5240A0_WORD_82650C: [u16; 7] = [1; 7];

/// `sub_5240A0` @ 0x005240A0 (`edx=a2`; incoming `eax` is spilled at
/// [ebp-0x10] and never read; `ecx` passes through untouched).
///
/// `sub_548660(eax=a2+2, edx=dword_661A88[(u8)a2[1]]+0x21C, ecx=ecx, ebx=0xB0)`
/// (0xB0-byte copy into the selected racer record at +540); if `word_82650C`
/// is non-zero, `sub_4FB400(eax=0, edx=a2, ecx=ecx, ebx=0xB2)`.
pub fn r619ga_5240a0(
    a2: &[u8],
    table: &[u32],
    ecx: u32,
    word_82650c: u16,
    mut copy: impl FnMut(R619gaMemCall),
    mut refresh: impl FnMut(R619gaMemCall),
) {
    let idx = a2[1] as usize;
    let src = (a2.as_ptr() as usize as u32).wrapping_add(2);
    let dst = table[idx].wrapping_add(0x21C);
    copy(R619gaMemCall {
        eax: src,
        edx: dst,
        ecx,
        ebx: 0xB0,
    });
    if word_82650c != 0 {
        refresh(R619gaMemCall {
            eax: 0,
            edx: a2.as_ptr() as usize as u32,
            ecx,
            ebx: 0xB2,
        });
    }
}

// ===========================================================================
// 0x00563D2C -- 90 B: add six dword fields, the 0x64 one only if non-zero.
// ===========================================================================

/// `sub_563D2C` @ 0x00563D2C (`eax=result`, `edx=a2`).
///
/// Adds dwords at 0x48, 0x54, 0x5C, 0x74 and 0x80 unconditionally; reads
/// `result[25]` (0x64) after the first four adds and adds `a2[25]` only when
/// the old value was non-zero.  Returns `result`.
pub fn r619ga_563d2c<'a>(dst: &'a mut [u32; 33], src: &[u32; 33]) -> &'a mut [u32; 33] {
    dst[18] = dst[18].wrapping_add(src[18]); // 0x48
    dst[21] = dst[21].wrapping_add(src[21]); // 0x54
    dst[23] = dst[23].wrapping_add(src[23]); // 0x5C
    dst[29] = dst[29].wrapping_add(src[29]); // 0x74
    let v2 = dst[25]; // 0x64
    dst[32] = dst[32].wrapping_add(src[32]); // 0x80
    if v2 != 0 {
        dst[25] = dst[25].wrapping_add(src[25]);
    }
    dst
}

// ===========================================================================
// 0x0056F760 -- 90 B: keyed callback dispatch, -1 falls back to sub_56F680.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R619ga56f760Entry {
    pub words: [u32; 4],
}

/// `sub_56F760` @ 0x0056F760 (`eax=a1`, `edx=a2`, `ecx=a3`, `ebx=a4`,
/// stack argument `a5`).
///
/// If `a2 == -1`: return `sub_56F680(eax=a1, edx=a4, ecx=a3)`.
/// Else store `a2` into `dword[a5+0x1C]`, look up `v8 = sub_56E2E0(eax=a5,
/// edx=a2)`; null -> 0, otherwise call `[v8+4](eax=a1, edx=v8[3], ecx=a3,
/// stack=a5)` and return its value.
pub fn r619ga_56f760(
    a1: u32,
    a2: i32,
    a3: u32,
    a4: u32,
    ctx: &mut [u32; 8],
    mut fallback: impl FnMut(u32, u32, u32) -> i32,
    mut lookup: impl FnMut(&mut [u32; 8], i32) -> Option<R619ga56f760Entry>,
    mut invoke: impl FnMut(u32, u32, u32, u32, &mut [u32; 8]) -> i32,
) -> i32 {
    if a2 == -1 {
        return fallback(a1, a4, a3);
    }
    ctx[7] = a2 as u32; // dword at a5+0x1C
    let Some(entry) = lookup(ctx, a2) else {
        return 0;
    };
    invoke(a1, entry.words[3], a3, entry.words[1], ctx)
}

// ===========================================================================
// 0x0057C9F0 -- 90 B: next prime >= trunc(a1 * a2), via _CHP (truncating).
// ===========================================================================

pub const R619GA_57C9F0_CHP_EA: u32 = 0x0054_6C28;
/// `_CHP` @ 0x546C28 body (0x1D bytes) from the dump: it saves the x87 CW,
/// sets its high byte to 0x1F (PC=11, RC=11 = truncate), `frndint`, restores.
pub const R619GA_57C9F0_CHP_CODE: &[u8] = &[
    0x50, 0x9B, 0xD9, 0x3C, 0x24, 0x9B, 0xFF, 0x34, 0x24, 0xC6, 0x44, 0x24, 0x01, 0x1F, 0xD9, 0x2C,
    0x24, 0xD9, 0xFC, 0xD9, 0x6C, 0x24, 0x04, 0x9B, 0x8D, 0x64, 0x24, 0x08, 0xC3,
];

/// `dbl_5AB474` = 0.7 in all seven dumps; the caller (0x57CA4C) starts at
/// 0.1f and multiplies by this value after each of the 16 prime slots.
pub const R619GA_57C9F0_DBL_5AB474_BITS: u64 = 0x3FE6_6666_6666_6666;

/// `sub_57C9F0` @ 0x0057C9F0 (`eax=a1`, stack f32 `a2`).
///
/// `i = trunc(a1 * a2)` (x87 extended product; `_CHP` switches RC to truncate
/// before `frndint`, then `fistp` stores the i32).  Loops `j = 2..=i`, breaks
/// on `i % j == 0`; if `j == i` return `i`, else `i += 1`.  Result: the
/// smallest prime >= the truncated product (2 when the start is below 2).
pub fn r619ga_57c9f0(a1: i32, a2: f32) -> i32 {
    let mut i = ((a1 as f64) * (a2 as f64)).trunc() as i32;
    loop {
        let mut j = 2i32;
        while j <= i {
            if i % j == 0 {
                break;
            }
            j += 1;
        }
        if j == i {
            return i;
        }
        i = i.wrapping_add(1);
    }
}

// ===========================================================================
// 0x0047A5A0 -- 91 B: set flags, copy four dwords 0x70..0x7C -> 0x60..0x6C.
// ===========================================================================

pub const R619GA_47A5A0_LEN: usize = 0x80;

/// `sub_47A5A0` @ 0x0047A5A0 (`eax=a1`).
///
/// `byte[a1+8] |= 0x80; byte[a1+8] &= 0xDF;` copies dwords at 0x70, 0x74,
/// 0x78, 0x7C to 0x60, 0x64, 0x68, 0x6C; returns `sub_47A3F0(a1)`.
pub fn r619ga_47a5a0(
    rec: &mut [u8; R619GA_47A5A0_LEN],
    mut tail: impl FnMut(&mut [u8; R619GA_47A5A0_LEN]) -> i32,
) -> i32 {
    rec[8] |= 0x80;
    rec[8] &= 0xDF;
    for i in 0..4 {
        let src = 0x70 + 4 * i;
        let dst = 0x60 + 4 * i;
        let v = [rec[src], rec[src + 1], rec[src + 2], rec[src + 3]];
        rec[dst..dst + 4].copy_from_slice(&v);
    }
    tail(rec)
}

// ===========================================================================
// 0x004E6B70 -- 91 B: publish a 3-dword snapshot and a clamped 510*x/denom ratio.
// ===========================================================================

pub const R619GA_4E6B70_PTR: u32 = 0x0081_DD0C;
pub const R619GA_4E6B70_DENOM: u32 = 0x005B_CEE8;
pub const R619GA_4E6B70_PTR_DUMP: [u32; 7] = [0; 7];
pub const R619GA_4E6B70_DENOM_DUMP: [i32; 7] = [24; 7];

/// `sub_4E6B70` @ 0x004E6B70 (`eax=a1`, `edx=a2`).
///
/// `v2 = dword_81DD0C`; if zero return 0.  Else `a1[0..3] = v2[4..7]`,
/// `v3 = (510 * (i32)v2[0]) / dword_5BCEE8` (signed idiv), `if v3 >= 255 {
/// v3 = 255 }`, `*a2 = v3`, return 1.  Only the upper clamp exists.
pub fn r619ga_4e6b70(
    a1: &mut [u32; 3],
    ptr_81dd0c: u32,
    obj: &[u32; 7],
    denom_5bcee8: i32,
    a2: &mut i32,
) -> i32 {
    if ptr_81dd0c == 0 {
        return 0;
    }
    a1[0] = obj[4];
    a1[1] = obj[5];
    a1[2] = obj[6];
    let mut v3 = 510i32.wrapping_mul(obj[0] as i32) / denom_5bcee8;
    if v3 >= 255 {
        v3 = 255;
    }
    *a2 = v3;
    1
}

// ===========================================================================
// 0x004E8920 -- 91 B: walk count rows, then one of two teardown branches.
// ===========================================================================

pub const R619GA_4E8920_COUNT: u32 = 0x0081_EB48;
pub const R619GA_4E8920_FLAG: u32 = 0x0081_EB44;
pub const R619GA_4E8920_TABLE: u32 = 0x0081_EB60;
pub const R619GA_4E8920_STRIDE: u32 = 8;
pub const R619GA_4E8920_GLOBAL_821524: u32 = 0x0082_1524;
pub const R619GA_4E8920_PTR_9E7FE8: u32 = 0x009E_7FE8;
pub const R619GA_4E8920_COUNT_DUMP: [i32; 7] = [0; 7];
pub const R619GA_4E8920_FLAG_DUMP: [u32; 7] = [0; 7];
pub const R619GA_4E8920_GLOBAL_DUMP: [u32; 7] = [0; 7];
/// Contents of `dword_9E7FE8` in dump order.
pub const R619GA_4E8920_PTR_DUMP: [u32; 7] = [
    0x7122_1380,
    0x7347_1380,
    0x7347_1380,
    0x7347_1380,
    0x7347_1380,
    0x7319_1380,
    0x7319_1380,
];

/// `sub_4E8920` @ 0x004E8920 (`ecx=this` is never read by the body).
///
/// For `i in 0..dword_81EB48`: `sub_545B30(eax=dword[0x81EB60 + i*8])`.
/// If `dword_81EB44 == 0`: return `sub_545020()`.  Else:
/// `sub_551E40(eax=dword_821524)`, `[0x9E7FE8](0)` (stack arg 0), then return
/// `sub_469100()`.
pub fn r619ga_4e8920(
    count: i32,
    table_first_words: &[u32],
    flag_81eb44: u32,
    global_821524: u32,
    mut call_545b30: impl FnMut(u32),
    mut call_545020: impl FnMut() -> i32,
    mut call_551e40: impl FnMut(u32),
    mut call_9e7fe8: impl FnMut(u32) -> i32,
    mut call_469100: impl FnMut() -> i32,
) -> i32 {
    let mut i = 0i32;
    while i < count {
        call_545b30(table_first_words[i as usize]);
        i += 1;
    }
    if flag_81eb44 == 0 {
        return call_545020();
    }
    call_551e40(global_821524);
    let _ = call_9e7fe8(0);
    call_469100()
}

// ===========================================================================
// 0x00513580 -- 91 B: advance a 0..4 cursor until the probe accepts it.
// ===========================================================================

pub const R619GA_513580_CURSOR: u32 = 0x0082_90C8;
pub const R619GA_513580_CURSOR_DUMP: [i32; 7] = [0; 7];
/// Incoming eax at the two call sites in `sub_5121D0` (0x5122B4 / 0x5122E0).
pub const R619GA_513580_CALLER_A1: [i32; 2] = [-1, 1];
/// Bytes 0x5122B0..0x5122BE and 0x5122DC..0x5122EA: `mov eax, -1` / `mov eax, 1`
/// immediately before the two `call 0x513580`.
pub const R619GA_513580_CALLSITE_A: [u8; 14] = [
    0x85, 0xC0, 0x74, 0x19, 0xB8, 0xFF, 0xFF, 0xFF, 0xFF, 0xE8, 0xC2, 0x12, 0x00, 0x00,
];
pub const R619GA_513580_CALLSITE_B: [u8; 14] = [
    0x85, 0xC0, 0x74, 0x19, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xE8, 0x96, 0x12, 0x00, 0x00,
];

/// `sub_513580` @ 0x00513580 (`eax=a1`).
///
/// `v3 = dword_8290C8; do { v3 += a1; if v3 >= 5 { v3 = 0 } if v3 < 0 {
/// v3 = 4 } } while (sub_5121A0(eax=v3) == 0 && v3 != dword_8290C8);`
/// then store `v3` into `dword_8290C8` and return it.  Note the wrap is a
/// single `if`, not a modulo.
pub fn r619ga_513580(a1: i32, cursor: &mut i32, mut probe: impl FnMut(i32) -> i32) -> i32 {
    let old = *cursor;
    let mut v3 = old;
    loop {
        v3 = v3.wrapping_add(a1);
        if v3 >= 5 {
            v3 = 0;
        }
        if v3 < 0 {
            v3 = 4;
        }
        if !(probe(v3) == 0 && v3 != old) {
            break;
        }
    }
    *cursor = v3;
    v3
}

// ===========================================================================
// 0x00530360 -- 91 B: scan a2 rows x a3 2-byte entries for a clear high bit.
// ===========================================================================

/// `sub_530360` @ 0x00530360 (`eax=entries`, `edx=a2` rows, `ebx=a3` cols).
///
/// Row-major over at most `a2 * a3` entries of 2 bytes; returns 1 at the
/// first entry whose byte[1] has bit 7 clear (`test byte [eax+1], 0x80`),
/// 0 when all are set or a2/a3 <= 0.
pub fn r619ga_530360(entries: &[[u8; 2]], a2: i32, a3: i32) -> i32 {
    let mut idx = 0usize;
    let mut v5 = 0i32;
    while v5 < a2 {
        let mut i = 0i32;
        while i < a3 {
            let e = entries[idx];
            idx += 1;
            if e[1] & 0x80 == 0 {
                return 1;
            }
            i += 1;
        }
        v5 += 1;
    }
    0
}

// ===========================================================================
// 0x0053D000 -- 91 B: 4-byte compare with reversed (a > b -> -1) sign.
// ===========================================================================

/// `sub_53D000` @ 0x0053D000 (`eax=a1`, `edx=a2`).
///
/// Unsigned byte compare over 4 positions: `a1[i] > a2[i] -> -1`,
/// `a1[i] < a2[i] -> 1`, all equal -> 0.
pub fn r619ga_53d000(a1: &[u8; 4], a2: &[u8; 4]) -> i32 {
    for i in 0..4 {
        if a1[i] > a2[i] {
            return -1;
        }
        if a1[i] < a2[i] {
            return 1;
        }
    }
    0
}

// ===========================================================================
// 0x005704F0 -- 91 B: base-36-ish hex digit value (0..35, invalid 37).
// ===========================================================================

pub const R619GA_5704F0_TOLOWER: u32 = 0x0055_2BC0;
/// `tolower_` @ 0x552BC0 body (14 bytes): only maps 0x41..=0x5A by +0x20.
pub const R619GA_5704F0_TOLOWER_CODE: &[u8] = &[
    0x83, 0xF8, 0x41, 0x7C, 0x08, 0x83, 0xF8, 0x5A, 0x7F, 0x03, 0x83, 0xC0, 0x20, 0xC3,
];

fn r619ga_tolower(c: u8) -> u8 {
    if (65..=90).contains(&c) {
        c + 32
    } else {
        c
    }
}

/// `sub_5704F0` @ 0x005704F0 (`al=a1`, zero-extended u8).
///
/// '0'..='9' -> 0..9; else lower-case the byte (`tolower_`, ASCII only) and
/// 'a'..='i' / 'j'..='r' / 's'..='z' -> c-0x57 (10..35); otherwise 0x25 (37).
pub fn r619ga_5704f0(a1: u8) -> i32 {
    if (0x30..=0x39).contains(&a1) {
        return a1 as i32 - 0x30;
    }
    let v2 = r619ga_tolower(a1);
    if (0x61..=0x69).contains(&v2) {
        return v2 as i32 - 0x57;
    }
    if (0x6A..=0x72).contains(&v2) {
        return v2 as i32 - 0x57;
    }
    if (0x73..=0x7A).contains(&v2) {
        return v2 as i32 - 0x57;
    }
    37
}

// ===========================================================================
// 0x00421BB0 -- 92 B: 0x7C4BEC threshold, 127/128 scaling, call sub_42E1F0.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R619ga421bb0Call {
    pub eax: i32,
    pub edx: i32,
    pub ecx: i32,
    pub ebx: i32,
    pub stack: i32,
}

pub const R619GA_421BB0_FLAG: u32 = 0x007C_4BEC;
pub const R619GA_421BB0_ECX_SRC: u32 = 0x007C_3D00;
pub const R619GA_421BB0_EAX_SRC: u32 = 0x005C_F0B0;
pub const R619GA_421BB0_DUMP_7C4BEC: [i32; 7] = [0; 7];
pub const R619GA_421BB0_DUMP_7C3D00: [i32; 7] = [100, 100, 100, 100, 100, 97, 97];
pub const R619GA_421BB0_DUMP_5CF0B0: [i32; 7] = [2, 2, 2, 2, 2, -1, 2];

/// `sub_421BB0` @ 0x00421BB0 (`eax=a1`).
///
/// `ebx = if dword_7C4BEC == 1 { if a1 != 0 { 0xC000 } else { 0x3FFF } } else
/// { 0 }`; `ecx = (127 * dword_7C3D00) >> 7` (arithmetic, i.e. not the plain
/// value); then `sub_42E1F0(eax=dword_5CF0B0, edx=0xF, ecx=ecx, ebx=ebx,
/// stack=0x40)`.  Returns its result.
pub fn r619ga_421bb0(
    a1: i32,
    flag_7c4bec: i32,
    eax_5cf0b0: i32,
    ecx_7c3d00: i32,
    mut call: impl FnMut(R619ga421bb0Call) -> i32,
) -> i32 {
    let ebx = if flag_7c4bec == 1 {
        if a1 != 0 {
            0xC000
        } else {
            0x3FFF
        }
    } else {
        0
    };
    let ecx = ecx_7c3d00.wrapping_shl(7).wrapping_sub(ecx_7c3d00) >> 7;
    call(R619ga421bb0Call {
        eax: eax_5cf0b0,
        edx: 0x0F,
        ecx,
        ebx,
        stack: 0x40,
    })
}

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn r619ga_anchor(code: &[u8], off: usize, pat: &[u8]) {
        assert_eq!(&code[off..off + pat.len()], pat, "anchor at {:#x}", off);
    }

    #[test]
    fn r619ga_dump_code_table_matches_7_of_7_shapes() {
        assert_eq!(R619GA_NAMES.len(), 14);
        assert_eq!(R619GA_EAS.len(), 14);
        assert_eq!(R619GA_SIZES.len(), 14);
        assert_eq!(R619GA_CODE_SHA256.len(), 14);
        assert_eq!(R619GA_CODE_FNV64.len(), 14);
        assert_eq!(R619GA_CODE.len(), 14);
        assert_eq!(R619GA_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R619GA_CODE[i].len(),
                R619GA_SIZES[i] as usize,
                "{}",
                R619GA_NAMES[i]
            );
            assert_eq!(
                r619ga_fnv64(R619GA_CODE[i]),
                R619GA_CODE_FNV64[i],
                "{}",
                R619GA_NAMES[i]
            );
            assert_eq!(R619GA_CODE_SHA256[i].len(), 64);
            for &(off, target) in R619GA_DIRECT_CALLS[i] {
                assert_eq!(
                    r619ga_call_target(R619GA_CODE[i], R619GA_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R619GA_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 16);
        assert_eq!(R619GA_SIZES.iter().sum::<u16>(), 1269);
        assert_eq!(R619GA_EAS[0], 0x0050_1800);
        assert_eq!(R619GA_SIZES[0], 90);
        assert_eq!(R619GA_EAS[5], 0x0057_C9F0);
        assert_eq!(R619GA_SIZES[6], 91);
        assert_eq!(R619GA_EAS[13], 0x0042_1BB0);
        assert_eq!(R619GA_SIZES[13], 92);
    }

    #[test]
    fn r619ga_501800_dump_hypot_sign_and_pairfinal_bits() {
        r619ga_anchor(R619GA_CODE[0], 0x0D, &[0xD9, 0x80, 0x3C, 0x04, 0x00, 0x00]);
        r619ga_anchor(R619GA_CODE[0], 0x16, &[0xD9, 0x80, 0x34, 0x04, 0x00, 0x00]);
        r619ga_anchor(R619GA_CODE[0], 0x24, &[0xD9, 0xFA]);
        r619ga_anchor(R619GA_CODE[0], 0x2B, &[0xD9, 0x98, 0xF4, 0x04, 0x00, 0x00]);
        r619ga_anchor(R619GA_CODE[0], 0x44, &[0x8A, 0x98, 0xF7, 0x04, 0x00, 0x00]);
        r619ga_anchor(R619GA_CODE[0], 0x4A, &[0x80, 0xF3, 0x80]);
        r619ga_anchor(R619GA_CODE[0], 0x53, &[0x89, 0xD0]);
        assert_eq!(R619GA_501800_FUNC_PTR_OFF, 0x590);
        assert_eq!(R619GA_501800_FUNC_PTR, 0x0050_2370);
        assert_eq!(R619GA_501800_DUMP_PAIRFINAL_XY, [0x0000_0000, 0x3E21_28D2]);
        assert_eq!(R619GA_501800_DUMP_PAIRFINAL_MAG, 0x3E49_7306);
        // pairfinal object 0x661D98 has x = 0.0, y = 0.15738228 (bits above).
        let mut rec = [0xAAu8; R619GA_501800_LEN];
        rec[0x434..0x438].copy_from_slice(&R619GA_501800_DUMP_PAIRFINAL_XY[0].to_le_bytes());
        rec[0x43C..0x440].copy_from_slice(&R619GA_501800_DUMP_PAIRFINAL_XY[1].to_le_bytes());
        rec[0x4F4..0x4F8].copy_from_slice(&[0, 0, 0, 0]);
        let ret = r619ga_501800(&mut rec, 0xDEAD_BEEF);
        assert_eq!(ret, 0xDEAD_BEEF);
        let got = r619ga_read_f32(&rec, 0x4F4);
        assert!((got - 0.1573822796344757f32).abs() <= 1e-7);
        assert_eq!(rec[0x4F7], 0x3E);
        for (i, &b) in rec.iter().enumerate() {
            if !(0x4F4..0x4F8).contains(&i) && !(0x434..0x440).contains(&i) {
                assert_eq!(b, 0xAA, "byte {i:#x}");
            }
        }
        // 3-4-5 exact
        let mut rec2 = [0u8; R619GA_501800_LEN];
        rec2[0x434..0x438].copy_from_slice(&3.0f32.to_le_bytes());
        rec2[0x43C..0x440].copy_from_slice(&4.0f32.to_le_bytes());
        let _ = r619ga_501800(&mut rec2, 0);
        assert_eq!(r619ga_read_f32(&rec2, 0x4F4), 5.0);
        assert_eq!(rec2[0x4F7], 0x40);
        // negative y: sqrt(1^2+2^2) with the sign bit toggled
        let mut rec3 = [0u8; R619GA_501800_LEN];
        rec3[0x434..0x438].copy_from_slice(&1.0f32.to_le_bytes());
        rec3[0x43C..0x440].copy_from_slice(&(-2.0f32).to_le_bytes());
        let _ = r619ga_501800(&mut rec3, 0);
        let got3 = r619ga_read_f32(&rec3, 0x4F4);
        assert!(got3 < 0.0);
        assert!((got3 + 5.0f32.sqrt()).abs() <= 1e-6);
        assert_eq!(rec3[0x4F7] & 0x80, 0x80);
        assert_eq!(rec3[0x4F7], 0xC0);
        // -0.0 does not satisfy the strict `< 0.0` compare -> no toggle
        let mut rec4 = [0u8; R619GA_501800_LEN];
        rec4[0x434..0x438].copy_from_slice(&3.0f32.to_le_bytes());
        rec4[0x43C..0x440].copy_from_slice(&(-0.0f32).to_le_bytes());
        let _ = r619ga_501800(&mut rec4, 0);
        assert_eq!(r619ga_read_f32(&rec4, 0x4F4), 3.0);
        assert_eq!(rec4[0x4F7], 0x40);
        // +0.0 and both signs of x do not flip the stored sign
        let mut rec5 = [0u8; R619GA_501800_LEN];
        rec5[0x434..0x438].copy_from_slice(&(-7.0f32).to_le_bytes());
        rec5[0x43C..0x440].copy_from_slice(&24.0f32.to_le_bytes());
        let _ = r619ga_501800(&mut rec5, 0);
        assert_eq!(r619ga_read_f32(&rec5, 0x4F4), 25.0);
        assert_eq!(rec5[0x4F7], 0x41);
    }

    #[test]
    fn r619ga_522670_dump_names_format_and_load() {
        r619ga_anchor(R619GA_CODE[1], 0x10, &[0xC1, 0xE0, 0x02]);
        r619ga_anchor(R619GA_CODE[1], 0x15, &[0xC1, 0xE0, 0x03]);
        r619ga_anchor(R619GA_CODE[1], 0x1A, &[0x05, 0x74, 0xF2, 0x5B, 0x00]);
        r619ga_anchor(R619GA_CODE[1], 0x2B, &[0x68, 0x46, 0xED, 0x59, 0x00]);
        r619ga_anchor(R619GA_CODE[1], 0x3F, &[0xBA, 0x10, 0x00, 0x00, 0x00]);
        assert_eq!(R619GA_522670_FMT, b"%s%s.fce");
        assert_eq!(R619GA_522670_FMT_ADDR, 0x0059_ED46);
        assert_eq!(R619GA_522670_TABLE, 0x005B_F274);
        assert_eq!(R619GA_522670_STRIDE, 28);
        assert_eq!(R619GA_522670_PREFIX_SLOT, 3);
        assert_eq!(R619GA_522670_PREFIX_PTR, 0x0059_BABD);
        assert_eq!(R619GA_522670_PREFIX, b"Data\\GameArt\\");
        assert_eq!(&R619GA_522670_RECORDS[0][..8], b"HayBale\0");
        assert_eq!(&R619GA_522670_RECORDS[1][..7], b"Median\0");
        assert_eq!(R619GA_522670_TABLE + R619GA_522670_STRIDE, 0x005B_F290);
        let seen = RefCell::new(Vec::new());
        let ret = r619ga_522670(
            0,
            &R619GA_522670_RECORDS,
            R619GA_522670_PREFIX,
            |name, edx| {
                seen.borrow_mut().push((name.to_vec(), edx));
                0x77
            },
        );
        assert_eq!(ret, 0x77);
        assert_eq!(seen.borrow()[0].0, b"Data\\GameArt\\HayBale.fce".to_vec());
        assert_eq!(seen.borrow()[0].1, 0x10);
        let seen1 = RefCell::new(Vec::new());
        let _ = r619ga_522670(
            1,
            &R619GA_522670_RECORDS,
            R619GA_522670_PREFIX,
            |name, edx| {
                seen1.borrow_mut().push((name.to_vec(), edx));
                0
            },
        );
        assert_eq!(seen1.borrow()[0].0, b"Data\\GameArt\\Median.fce".to_vec());
        assert_eq!(seen1.borrow()[0].1, 0x10);
    }

    #[test]
    fn r619ga_5240a0_dump_table_copy_and_refresh() {
        r619ga_anchor(R619GA_CODE[2], 0x18, &[0x8A, 0x40, 0x01]);
        r619ga_anchor(R619GA_CODE[2], 0x1B, &[0x25, 0xFF, 0x00, 0x00, 0x00]);
        r619ga_anchor(
            R619GA_CODE[2],
            0x20,
            &[0x8B, 0x14, 0x85, 0x88, 0x1A, 0x66, 0x00],
        );
        r619ga_anchor(R619GA_CODE[2], 0x27, &[0x81, 0xC2, 0x1C, 0x02, 0x00, 0x00]);
        r619ga_anchor(
            R619GA_CODE[2],
            0x3D,
            &[0x66, 0x83, 0x3D, 0x0C, 0x65, 0x82, 0x00, 0x00],
        );
        r619ga_anchor(R619GA_CODE[2], 0x4F, &[0x31, 0xC0]);
        assert_eq!(
            R619GA_5240A0_TABLE[0],
            [
                0x0066_1D98,
                0x0066_286C,
                0x0066_3340,
                0x0066_3E14,
                0x0066_48E8,
                0x0066_53BC,
                0x0066_5E90,
                0x0066_6964
            ]
        );
        for row in &R619GA_5240A0_TABLE[..5] {
            assert_eq!(row, &R619GA_5240A0_TABLE[0]);
        }
        assert_eq!(R619GA_5240A0_TABLE[5], [0u32; 8]);
        assert_eq!(R619GA_5240A0_TABLE[6], R619GA_5240A0_TABLE[0]);
        assert_eq!(R619GA_5240A0_WORD_82650C, [1u16; 7]);
        assert_eq!(0x0066_1D98u32 + 0x21C, 0x0066_1FB4);

        let mut a2 = vec![0xABu8; 0xC0];
        a2[1] = 3;
        let src = a2.as_ptr() as usize as u32 + 2;
        let calls = RefCell::new(Vec::new());
        r619ga_5240a0(
            &a2,
            &R619GA_5240A0_TABLE[0],
            0x1234_5678,
            1,
            |c| calls.borrow_mut().push(("copy", c)),
            |c| calls.borrow_mut().push(("refresh", c)),
        );
        assert_eq!(calls.borrow().len(), 2);
        assert_eq!(calls.borrow()[0].0, "copy");
        assert_eq!(
            calls.borrow()[0].1,
            R619gaMemCall {
                eax: src,
                edx: 0x0066_4030,
                ecx: 0x1234_5678,
                ebx: 0xB0
            }
        );
        assert_eq!(calls.borrow()[1].0, "refresh");
        assert_eq!(
            calls.borrow()[1].1,
            R619gaMemCall {
                eax: 0,
                edx: a2.as_ptr() as usize as u32,
                ecx: 0x1234_5678,
                ebx: 0xB2
            }
        );
        // dialog dump table is all zero: dest = 0 + 0x21C.
        let mut a2d = vec![0u8; 0xC0];
        a2d[1] = 0;
        let seen = RefCell::new(Vec::new());
        r619ga_5240a0(
            &a2d,
            &R619GA_5240A0_TABLE[5],
            0,
            1,
            |c| seen.borrow_mut().push(c),
            |_| {},
        );
        assert_eq!(seen.borrow()[0].edx, 0x21C);
        assert_eq!(seen.borrow()[0].ebx, 0xB0);
        // word_82650C == 0: only the copy call.
        let seen2 = RefCell::new(Vec::new());
        r619ga_5240a0(
            &a2,
            &R619GA_5240A0_TABLE[0],
            7,
            0,
            |c| seen2.borrow_mut().push(c),
            |_| panic!("no refresh when word_82650C == 0"),
        );
        assert_eq!(seen2.borrow().len(), 1);
        assert_eq!(seen2.borrow()[0].edx, 0x0066_4030);
        assert_eq!(seen2.borrow()[0].ecx, 7);
    }

    #[test]
    fn r619ga_563d2c_dump_field_adds_and_conditional_25() {
        r619ga_anchor(R619GA_CODE[3], 0x05, &[0x8B, 0x4A, 0x48]);
        r619ga_anchor(R619GA_CODE[3], 0x08, &[0x01, 0x48, 0x48]);
        r619ga_anchor(R619GA_CODE[3], 0x3B, &[0x89, 0x98, 0x80, 0x00, 0x00, 0x00]);
        r619ga_anchor(R619GA_CODE[3], 0x41, &[0x85, 0xF6]);
        r619ga_anchor(R619GA_CODE[3], 0x4B, &[0x8B, 0x52, 0x64]);
        r619ga_anchor(R619GA_CODE[3], 0x51, &[0x89, 0x78, 0x64]);
        let mut dst = [0u32; 33];
        let mut src = [0u32; 33];
        for i in 0..33 {
            dst[i] = 0x1000 + i as u32;
            src[i] = 0x10 + i as u32;
        }
        dst[25] = 0;
        let before = dst;
        {
            let ret = r619ga_563d2c(&mut dst, &src);
            assert_eq!(ret[18], before[18] + src[18]);
        }
        for &i in &[18usize, 21, 23, 29, 32] {
            assert_eq!(dst[i], before[i] + src[i], "index {i}");
        }
        assert_eq!(dst[25], 0);
        for i in 0..33 {
            if ![18usize, 21, 23, 29, 32, 25].contains(&i) {
                assert_eq!(dst[i], before[i], "index {i}");
            }
        }
        let mut dst2 = [0u32; 33];
        let src2 = [3u32; 33];
        dst2[25] = 5;
        r619ga_563d2c(&mut dst2, &src2);
        assert_eq!(dst2[25], 8);
        for &i in &[18usize, 21, 23, 29, 32] {
            assert_eq!(dst2[i], 3, "index {i}");
        }
        let mut dst3 = [0u32; 33];
        let mut src3 = [0u32; 33];
        dst3[18] = u32::MAX;
        src3[18] = 2;
        r619ga_563d2c(&mut dst3, &src3);
        assert_eq!(dst3[18], 1);
    }

    #[test]
    fn r619ga_56f760_dump_state_minus_one_and_callback() {
        r619ga_anchor(R619GA_CODE[4], 0x10, &[0x83, 0xFA, 0xFF]);
        r619ga_anchor(R619GA_CODE[4], 0x17, &[0x89, 0x55, 0x1C]);
        r619ga_anchor(R619GA_CODE[4], 0x45, &[0x8B, 0x50, 0x0C]);
        r619ga_anchor(R619GA_CODE[4], 0x4A, &[0xFF, 0x56, 0x04]);
        r619ga_anchor(R619GA_CODE[4], 0x2E, &[0xC2, 0x04, 0x00]);
        let mut ctx = [0u32; 8];
        let calls = RefCell::new(Vec::new());
        let ret = r619ga_56f760(
            0x1111,
            -1,
            0x3333,
            0x4444,
            &mut ctx,
            |eax, edx, ecx| {
                calls.borrow_mut().push((eax, edx, ecx));
                77
            },
            |_, _| panic!("lookup must not run for a2 == -1"),
            |_, _, _, _, _| panic!("invoke must not run for a2 == -1"),
        );
        assert_eq!(ret, 77);
        assert_eq!(ctx, [0u32; 8]);
        assert_eq!(*calls.borrow(), vec![(0x1111u32, 0x4444u32, 0x3333u32)]);
        let mut ctx2 = [0u32; 8];
        let ret2 = r619ga_56f760(
            0x1111,
            0x22,
            0x3333,
            0x4444,
            &mut ctx2,
            |_, _, _| panic!("fallback not on a2 != -1"),
            |ctx, a2| {
                assert_eq!(a2, 0x22);
                assert_eq!(ctx[7], 0x22);
                None
            },
            |_, _, _, _, _| panic!("no entry"),
        );
        assert_eq!(ret2, 0);
        assert_eq!(ctx2[7], 0x22);
        let mut ctx3 = [0u32; 8];
        let seen = RefCell::new(Vec::new());
        let entry = R619ga56f760Entry {
            words: [0xAAAA, 0xBBBB, 0xCCCC, 0xDDDD],
        };
        let ret3 = r619ga_56f760(
            0x1111,
            0x22,
            0x3333,
            0x4444,
            &mut ctx3,
            |_, _, _| panic!(),
            |ctx, a2| {
                assert_eq!(ctx[7], a2 as u32);
                Some(entry)
            },
            |eax, edx, ecx, func, ctx| {
                seen.borrow_mut().push((eax, edx, ecx, func, ctx[7]));
                0x55
            },
        );
        assert_eq!(ret3, 0x55);
        assert_eq!(
            *seen.borrow(),
            vec![(0x1111u32, 0xDDDDu32, 0x3333u32, 0xBBBBu32, 0x22u32)]
        );
        assert_eq!(entry.words[1], 0xBBBB);
    }

    #[test]
    fn r619ga_57c9f0_dump_rounding_trunc_and_next_prime() {
        r619ga_anchor(R619GA_CODE[5], 0x0C, &[0xDB, 0x44, 0x24, 0x04]);
        r619ga_anchor(R619GA_CODE[5], 0x10, &[0xD8, 0x4C, 0x24, 0x20]);
        r619ga_anchor(R619GA_CODE[5], 0x14, &[0xE8]);
        r619ga_anchor(R619GA_CODE[5], 0x19, &[0xDB, 0x1C, 0x24]);
        r619ga_anchor(R619GA_CODE[5], 0x1C, &[0xB9, 0x02, 0x00, 0x00, 0x00]);
        r619ga_anchor(R619GA_CODE[5], 0x31, &[0xF7, 0xF9]);
        r619ga_anchor(R619GA_CODE[5], 0x4D, &[0x89, 0xF8]);
        // _CHP body: `mov byte [esp+1], 0x1F` (RC=11 -> truncate) + frndint.
        assert_eq!(R619GA_57C9F0_CHP_CODE.len(), 0x1D);
        r619ga_anchor(
            R619GA_57C9F0_CHP_CODE,
            0x09,
            &[0xC6, 0x44, 0x24, 0x01, 0x1F],
        );
        r619ga_anchor(R619GA_57C9F0_CHP_CODE, 0x0E, &[0xD9, 0x2C, 0x24]);
        r619ga_anchor(R619GA_57C9F0_CHP_CODE, 0x11, &[0xD9, 0xFC]);
        assert_eq!(R619GA_57C9F0_DBL_5AB474_BITS, 0x3FE6_6666_6666_6666);
        assert!((f64::from_bits(R619GA_57C9F0_DBL_5AB474_BITS) - 0.7).abs() < 1e-15);
        assert_eq!(r619ga_57c9f0(2, 1.0), 2);
        assert_eq!(r619ga_57c9f0(3, 1.0), 3);
        assert_eq!(r619ga_57c9f0(4, 1.0), 5);
        assert_eq!(r619ga_57c9f0(8, 1.0), 11);
        assert_eq!(r619ga_57c9f0(14, 1.0), 17);
        assert_eq!(r619ga_57c9f0(20, 1.0), 23);
        assert_eq!(r619ga_57c9f0(24, 1.0), 29);
        assert_eq!(r619ga_57c9f0(25, 1.0), 29);
        assert_eq!(r619ga_57c9f0(48, 1.0), 53);
        assert_eq!(r619ga_57c9f0(0, 1.0), 2);
        assert_eq!(r619ga_57c9f0(-5, 1.0), 2);
        // truncation, not rounding: 2*1.9 = 3.8 -> 3; 2*2.1 = 4.2 -> 4 -> 5.
        assert_eq!(r619ga_57c9f0(2, 1.9), 3);
        assert_eq!(r619ga_57c9f0(2, 2.1), 5);
        assert_eq!(r619ga_57c9f0(100, 0.1f32), 11);
        assert_eq!(r619ga_57c9f0(100, 0.7f32), 71);
        // caller 0x57CA4C: v11 starts at 0.1f and is scaled by dbl_5AB474=0.7.
        let mut v = 0.1f32;
        let mut primes = Vec::new();
        for _ in 0..16 {
            primes.push(r619ga_57c9f0(100, v));
            v = ((v as f64) * f64::from_bits(R619GA_57C9F0_DBL_5AB474_BITS)) as f32;
        }
        assert_eq!(
            primes,
            vec![11, 7, 5, 3, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2]
        );
    }

    #[test]
    fn r619ga_47a5a0_dump_flag_and_quad_copy() {
        r619ga_anchor(R619GA_CODE[6], 0x13, &[0x80, 0x48, 0x08, 0x80]);
        r619ga_anchor(R619GA_CODE[6], 0x1A, &[0x80, 0x60, 0x08, 0xDF]);
        r619ga_anchor(R619GA_CODE[6], 0x21, &[0x8B, 0x50, 0x70]);
        r619ga_anchor(R619GA_CODE[6], 0x27, &[0x89, 0x50, 0x60]);
        r619ga_anchor(R619GA_CODE[6], 0x4B, &[0x89, 0x50, 0x6C]);
        r619ga_anchor(R619GA_CODE[6], 0x51, &[0xE8]);
        let mut rec = [0u8; R619GA_47A5A0_LEN];
        for i in 0..R619GA_47A5A0_LEN {
            rec[i] = i as u8;
        }
        rec[8] = 0x20;
        for i in 0..16 {
            rec[0x70 + i] = 0xA0 + i as u8;
        }
        let orig = rec;
        let ret = r619ga_47a5a0(&mut rec, |r| {
            assert_eq!(r[8], 0x80);
            assert_eq!(&r[0x60..0x70], &orig[0x70..0x80]);
            0x1234
        });
        assert_eq!(ret, 0x1234);
        assert_eq!(rec[8], 0x80);
        assert_eq!(&rec[0x60..0x70], &orig[0x70..0x80]);
        for i in 0..R619GA_47A5A0_LEN {
            if i != 8 && !(0x60..0x70).contains(&i) {
                assert_eq!(rec[i], orig[i], "byte {i:#x}");
            }
        }
        for (start, want) in [
            (0x00u8, 0x80u8),
            (0x20, 0x80),
            (0x40, 0xC0),
            (0x5F, 0xDF),
            (0x80, 0x80),
            (0xDF, 0xDF),
            (0xFF, 0xDF),
        ] {
            let mut r = [0u8; R619GA_47A5A0_LEN];
            r[8] = start;
            let _ = r619ga_47a5a0(&mut r, |_| 0);
            assert_eq!(r[8], want, "start {start:#x}");
        }
    }

    #[test]
    fn r619ga_4e6b70_dump_null_ptr_and_clamped_ratio() {
        r619ga_anchor(R619GA_CODE[7], 0x0F, &[0x8B, 0x15, 0x0C, 0xDD, 0x81, 0x00]);
        r619ga_anchor(R619GA_CODE[7], 0x15, &[0x85, 0xD2]);
        r619ga_anchor(R619GA_CODE[7], 0x1C, &[0x8D, 0x72, 0x10]);
        r619ga_anchor(R619GA_CODE[7], 0x28, &[0xC1, 0xE0, 0x08]);
        r619ga_anchor(R619GA_CODE[7], 0x2F, &[0x8B, 0x0D, 0xE8, 0xCE, 0x5B, 0x00]);
        r619ga_anchor(R619GA_CODE[7], 0x3A, &[0x3D, 0xFF, 0x00, 0x00, 0x00]);
        r619ga_anchor(R619GA_CODE[7], 0x41, &[0xB8, 0xFF, 0x00, 0x00, 0x00]);
        r619ga_anchor(R619GA_CODE[7], 0x52, &[0x31, 0xC0]);
        assert_eq!(R619GA_4E6B70_PTR_DUMP, [0u32; 7]);
        assert_eq!(R619GA_4E6B70_DENOM_DUMP, [24i32; 7]);
        let mut a1 = [0xDEAD_BEEFu32; 3];
        let mut out2 = 0x1234i32;
        let ret = r619ga_4e6b70(&mut a1, 0, &[0xFFFF_FFFFu32; 7], 24, &mut out2);
        assert_eq!(ret, 0);
        assert_eq!(a1, [0xDEAD_BEEF; 3]);
        assert_eq!(out2, 0x1234);
        let obj = [11u32, 0, 0, 0, 0x1111_1111, 0x2222_2222, 0x3333_3333];
        let mut a1b = [0u32; 3];
        let mut out2b = 0i32;
        let ret = r619ga_4e6b70(&mut a1b, 0x1000, &obj, 24, &mut out2b);
        assert_eq!(ret, 1);
        assert_eq!(a1b, [0x1111_1111, 0x2222_2222, 0x3333_3333]);
        assert_eq!(out2b, 233); // 510 * 11 / 24 = 233.75 -> 233
        let mut a1c = [0u32; 3];
        let mut out2c = 0i32;
        let _ = r619ga_4e6b70(&mut a1c, 0x1000, &[12, 0, 0, 0, 0, 0, 0], 24, &mut out2c);
        assert_eq!(out2c, 255); // 510 * 12 / 24 = 255 exactly
        let mut a1d = [0u32; 3];
        let mut out2d = 0i32;
        let _ = r619ga_4e6b70(&mut a1d, 0x1000, &[100, 0, 0, 0, 0, 0, 0], 24, &mut out2d);
        assert_eq!(out2d, 255); // 2125 -> clamped
        let mut a1e = [0u32; 3];
        let mut out2e = 0i32;
        let _ = r619ga_4e6b70(&mut a1e, 0x1000, &[0, 0, 0, 0, 0, 0, 0], 24, &mut out2e);
        assert_eq!(out2e, 0);
        let mut a1f = [0u32; 3];
        let mut out2f = 0i32;
        let _ = r619ga_4e6b70(
            &mut a1f,
            0x1000,
            &[(-5i32) as u32, 0, 0, 0, 0, 0, 0],
            24,
            &mut out2f,
        );
        assert_eq!(out2f, -106); // negative is not clamped
    }

    #[test]
    fn r619ga_4e8920_dump_zero_count_flag_and_branch() {
        r619ga_anchor(R619GA_CODE[8], 0x15, &[0x3B, 0x05, 0x48, 0xEB, 0x81, 0x00]);
        r619ga_anchor(
            R619GA_CODE[8],
            0x20,
            &[0x8B, 0x04, 0xC5, 0x60, 0xEB, 0x81, 0x00],
        );
        r619ga_anchor(
            R619GA_CODE[8],
            0x2E,
            &[0x83, 0x3D, 0x44, 0xEB, 0x81, 0x00, 0x00],
        );
        r619ga_anchor(R619GA_CODE[8], 0x3E, &[0xA1, 0x24, 0x15, 0x82, 0x00]);
        r619ga_anchor(R619GA_CODE[8], 0x48, &[0x6A, 0x00]);
        r619ga_anchor(R619GA_CODE[8], 0x4A, &[0xFF, 0x15, 0xE8, 0x7F, 0x9E, 0x00]);
        assert_eq!(R619GA_4E8920_COUNT_DUMP, [0i32; 7]);
        assert_eq!(R619GA_4E8920_FLAG_DUMP, [0u32; 7]);
        assert_eq!(R619GA_4E8920_GLOBAL_DUMP, [0u32; 7]);
        assert_eq!(
            R619GA_4E8920_PTR_DUMP,
            [
                0x7122_1380,
                0x7347_1380,
                0x7347_1380,
                0x7347_1380,
                0x7347_1380,
                0x7319_1380,
                0x7319_1380
            ]
        );
        let hits = RefCell::new(Vec::new());
        let ret = r619ga_4e8920(
            0,
            &[],
            0,
            0,
            |v| hits.borrow_mut().push(("loop", v)),
            || {
                hits.borrow_mut().push(("545020", 0));
                42
            },
            |g| hits.borrow_mut().push(("551e40", g)),
            |v| {
                hits.borrow_mut().push(("9e7fe8", v));
                99
            },
            || {
                hits.borrow_mut().push(("469100", 0));
                7
            },
        );
        assert_eq!(ret, 42);
        assert_eq!(*hits.borrow(), vec![("545020", 0u32)]);
        let calls = RefCell::new(Vec::new());
        let ret2 = r619ga_4e8920(
            3,
            &[10, 20, 30],
            1,
            0x5555,
            |v| calls.borrow_mut().push(("loop", v)),
            || panic!("545020 not on flag != 0"),
            |g| calls.borrow_mut().push(("551e40", g)),
            |v| {
                calls.borrow_mut().push(("9e7fe8", v));
                99
            },
            || {
                calls.borrow_mut().push(("469100", 0));
                7
            },
        );
        assert_eq!(ret2, 7);
        assert_eq!(
            *calls.borrow(),
            vec![
                ("loop", 10u32),
                ("loop", 20u32),
                ("loop", 30u32),
                ("551e40", 0x5555u32),
                ("9e7fe8", 0u32),
                ("469100", 0u32)
            ]
        );
        // count == 3 also walks in the zero-flag branch before 545020.
        let order = RefCell::new(Vec::new());
        let ret3 = r619ga_4e8920(
            3,
            &[1, 2, 3],
            0,
            0,
            |v| order.borrow_mut().push(v),
            || {
                order.borrow_mut().push(0x545020);
                9
            },
            |_| panic!(),
            |_| panic!(),
            || panic!(),
        );
        assert_eq!(ret3, 9);
        assert_eq!(*order.borrow(), vec![1u32, 2, 3, 0x545020]);
    }

    #[test]
    fn r619ga_513580_dump_cursor_and_probe_loop() {
        r619ga_anchor(R619GA_CODE[9], 0x0A, &[0xA1, 0xC8, 0x90, 0x82, 0x00]);
        r619ga_anchor(
            R619GA_CODE[9],
            0x12,
            &[0xC7, 0x45, 0xFC, 0x05, 0x00, 0x00, 0x00],
        );
        r619ga_anchor(R619GA_CODE[9], 0x1C, &[0x01, 0x45, 0xF8]);
        r619ga_anchor(R619GA_CODE[9], 0x1F, &[0x83, 0x7D, 0xF8, 0x05]);
        r619ga_anchor(R619GA_CODE[9], 0x25, &[0x31, 0xF6]);
        r619ga_anchor(
            R619GA_CODE[9],
            0x30,
            &[0xC7, 0x45, 0xF8, 0x04, 0x00, 0x00, 0x00],
        );
        r619ga_anchor(R619GA_CODE[9], 0x4C, &[0x75, 0xCB]);
        r619ga_anchor(R619GA_CODE[9], 0x51, &[0xA3, 0xC8, 0x90, 0x82, 0x00]);
        assert_eq!(R619GA_513580_CURSOR_DUMP, [0i32; 7]);
        assert_eq!(R619GA_513580_CALLER_A1, [-1, 1]);
        assert_eq!(
            &R619GA_513580_CALLSITE_A[4..9],
            &[0xB8, 0xFF, 0xFF, 0xFF, 0xFF]
        );
        assert_eq!(
            &R619GA_513580_CALLSITE_B[4..9],
            &[0xB8, 0x01, 0x00, 0x00, 0x00]
        );
        let seen = RefCell::new(Vec::new());
        let mut cursor = 0;
        let ret = r619ga_513580(1, &mut cursor, |v| {
            seen.borrow_mut().push(v);
            0
        });
        assert_eq!(ret, 0);
        assert_eq!(cursor, 0);
        assert_eq!(*seen.borrow(), vec![1, 2, 3, 4, 0]);
        let seen2 = RefCell::new(Vec::new());
        let mut cursor2 = 0;
        let ret2 = r619ga_513580(-1, &mut cursor2, |v| {
            seen2.borrow_mut().push(v);
            0
        });
        assert_eq!(ret2, 0);
        assert_eq!(cursor2, 0);
        assert_eq!(*seen2.borrow(), vec![4, 3, 2, 1, 0]);
        let seen3 = RefCell::new(Vec::new());
        let mut cursor3 = 0;
        let ret3 = r619ga_513580(1, &mut cursor3, |v| {
            seen3.borrow_mut().push(v);
            if v == 2 {
                1
            } else {
                0
            }
        });
        assert_eq!(ret3, 2);
        assert_eq!(cursor3, 2);
        assert_eq!(*seen3.borrow(), vec![1, 2]);
        let mut cursor4 = 2;
        let ret4 = r619ga_513580(1, &mut cursor4, |v| {
            assert_eq!(v, 3);
            1
        });
        assert_eq!(ret4, 3);
        assert_eq!(cursor4, 3);
        let seen5 = RefCell::new(Vec::new());
        let mut cursor5 = 0;
        let ret5 = r619ga_513580(7, &mut cursor5, |v| {
            seen5.borrow_mut().push(v);
            0
        });
        assert_eq!(ret5, 0);
        assert_eq!(cursor5, 0);
        assert_eq!(*seen5.borrow(), vec![0]); // one if-wrap, not modulo 5
        let mut cursor6 = 0;
        let ret6 = r619ga_513580(-6, &mut cursor6, |v| {
            assert_eq!(v, 4);
            1
        });
        assert_eq!(ret6, 4);
        assert_eq!(cursor6, 4);
    }

    #[test]
    fn r619ga_530360_dump_entry_scan() {
        r619ga_anchor(R619GA_CODE[10], 0x20, &[0x3B, 0x45, 0xF0]);
        r619ga_anchor(R619GA_CODE[10], 0x35, &[0x83, 0x45, 0xEC, 0x02]);
        r619ga_anchor(R619GA_CODE[10], 0x3C, &[0x3B, 0x45, 0xF4]);
        r619ga_anchor(R619GA_CODE[10], 0x44, &[0xF6, 0x40, 0x01, 0x80]);
        r619ga_anchor(R619GA_CODE[10], 0x4A, &[0xB8, 0x01, 0x00, 0x00, 0x00]);
        r619ga_anchor(R619GA_CODE[10], 0x54, &[0x31, 0xC0]);
        let rows: [[u8; 2]; 6] = [
            [0, 0x80],
            [1, 0x81],
            [2, 0x82],
            [3, 0x83],
            [4, 0x84],
            [5, 0x85],
        ];
        assert_eq!(r619ga_530360(&rows, 2, 3), 0);
        let mut rows2 = rows;
        rows2[4][1] = 0x7F;
        assert_eq!(r619ga_530360(&rows2, 2, 3), 1);
        assert_eq!(r619ga_530360(&rows2, 1, 2), 0);
        assert_eq!(r619ga_530360(&rows2, 0, 3), 0);
        assert_eq!(r619ga_530360(&rows2, 2, 0), 0);
        assert_eq!(r619ga_530360(&rows2, -1, 3), 0);
        assert_eq!(r619ga_530360(&rows2, 3, 2), 1);
        assert_eq!(r619ga_530360(&rows2, 3, 1), 0);
        let mut rows3 = rows;
        rows3[5][1] = 0xFF;
        assert_eq!(r619ga_530360(&rows3, 3, 2), 0);
        let mut rows4 = rows;
        rows4[0][1] = 0x00;
        assert_eq!(r619ga_530360(&rows4, 1, 1), 1);
        let mut rows5 = rows;
        rows5[5][1] = 0x00;
        assert_eq!(r619ga_530360(&rows5, 3, 2), 1);
    }

    #[test]
    fn r619ga_53d000_dump_4byte_compare() {
        r619ga_anchor(R619GA_CODE[11], 0x19, &[0x83, 0x7D, 0xFC, 0x04]);
        r619ga_anchor(R619GA_CODE[11], 0x2B, &[0x8A, 0x00]);
        r619ga_anchor(R619GA_CODE[11], 0x2D, &[0x3A, 0x02]);
        r619ga_anchor(R619GA_CODE[11], 0x31, &[0xB8, 0xFF, 0xFF, 0xFF, 0xFF]);
        r619ga_anchor(R619GA_CODE[11], 0x4C, &[0xB8, 0x01, 0x00, 0x00, 0x00]);
        r619ga_anchor(R619GA_CODE[11], 0x55, &[0x31, 0xC0]);
        let b = [1u8, 2, 3, 4];
        assert_eq!(r619ga_53d000(&[1, 2, 3, 4], &b), 0);
        assert_eq!(r619ga_53d000(&[2, 2, 3, 4], &b), -1);
        assert_eq!(r619ga_53d000(&[0, 2, 3, 4], &b), 1);
        assert_eq!(r619ga_53d000(&[1, 3, 0, 0], &[1, 2, 9, 9]), -1);
        assert_eq!(r619ga_53d000(&[1, 1, 9, 9], &[1, 2, 0, 0]), 1);
        assert_eq!(r619ga_53d000(&[1, 2, 3, 5], &b), -1);
        assert_eq!(r619ga_53d000(&[1, 2, 3, 3], &b), 1);
        // unsigned compare: 0xFF > 0x00 even though it would be negative as i8.
        assert_eq!(r619ga_53d000(&[0xFF, 0, 0, 0], &[0, 0, 0, 0]), -1);
        assert_eq!(r619ga_53d000(&[0, 0, 0, 0], &[0xFF, 0, 0, 0]), 1);
    }

    #[test]
    fn r619ga_5704f0_dump_hex_digit_and_tolower() {
        r619ga_anchor(R619GA_CODE[12], 0x01, &[0x3C, 0x30]);
        r619ga_anchor(R619GA_CODE[12], 0x05, &[0x3C, 0x39]);
        r619ga_anchor(R619GA_CODE[12], 0x0E, &[0x83, 0xE8, 0x30]);
        r619ga_anchor(R619GA_CODE[12], 0x1F, &[0x3C, 0x61]);
        r619ga_anchor(R619GA_CODE[12], 0x23, &[0x3C, 0x69]);
        r619ga_anchor(R619GA_CODE[12], 0x2B, &[0x83, 0xE8, 0x57]);
        r619ga_anchor(R619GA_CODE[12], 0x30, &[0x3C, 0x6A]);
        r619ga_anchor(R619GA_CODE[12], 0x34, &[0x3C, 0x72]);
        r619ga_anchor(R619GA_CODE[12], 0x42, &[0x3C, 0x73]);
        r619ga_anchor(R619GA_CODE[12], 0x46, &[0x3C, 0x7A]);
        r619ga_anchor(R619GA_CODE[12], 0x54, &[0xB8, 0x25, 0x00, 0x00, 0x00]);
        assert_eq!(
            R619GA_5704F0_TOLOWER_CODE,
            &[0x83, 0xF8, 0x41, 0x7C, 0x08, 0x83, 0xF8, 0x5A, 0x7F, 0x03, 0x83, 0xC0, 0x20, 0xC3]
        );
        r619ga_anchor(R619GA_5704F0_TOLOWER_CODE, 0, &[0x83, 0xF8, 0x41]);
        r619ga_anchor(R619GA_5704F0_TOLOWER_CODE, 5, &[0x83, 0xF8, 0x5A]);
        r619ga_anchor(R619GA_5704F0_TOLOWER_CODE, 10, &[0x83, 0xC0, 0x20]);
        for c in 0u16..=255 {
            let c = c as u8;
            let want = if c.is_ascii_digit() {
                (c - b'0') as i32
            } else {
                let l = c.to_ascii_lowercase();
                if l.is_ascii_lowercase() {
                    (l - b'a') as i32 + 10
                } else {
                    37
                }
            };
            assert_eq!(r619ga_5704f0(c), want, "byte {c:#04x}");
        }
        assert_eq!(r619ga_5704f0(b'0'), 0);
        assert_eq!(r619ga_5704f0(b'9'), 9);
        assert_eq!(r619ga_5704f0(b'A'), 10);
        assert_eq!(r619ga_5704f0(b'I'), 18);
        assert_eq!(r619ga_5704f0(b'J'), 19);
        assert_eq!(r619ga_5704f0(b'R'), 27);
        assert_eq!(r619ga_5704f0(b'S'), 28);
        assert_eq!(r619ga_5704f0(b'Z'), 35);
        assert_eq!(r619ga_5704f0(b'a'), 10);
        assert_eq!(r619ga_5704f0(b'z'), 35);
        assert_eq!(r619ga_5704f0(b'@'), 37);
        assert_eq!(r619ga_5704f0(b'['), 37);
        assert_eq!(r619ga_5704f0(b'`'), 37);
        assert_eq!(r619ga_5704f0(b'{'), 37);
        assert_eq!(r619ga_5704f0(0xFF), 37);
    }

    #[test]
    fn r619ga_421bb0_dump_args_and_threshold() {
        r619ga_anchor(
            R619GA_CODE[13],
            0x0C,
            &[0x83, 0x3D, 0xEC, 0x4B, 0x7C, 0x00, 0x01],
        );
        r619ga_anchor(R619GA_CODE[13], 0x1B, &[0xB8, 0x00, 0xC0, 0x00, 0x00]);
        r619ga_anchor(R619GA_CODE[13], 0x22, &[0xB8, 0xFF, 0x3F, 0x00, 0x00]);
        r619ga_anchor(R619GA_CODE[13], 0x31, &[0x8B, 0x15, 0x00, 0x3D, 0x7C, 0x00]);
        r619ga_anchor(R619GA_CODE[13], 0x39, &[0xC1, 0xE1, 0x07]);
        r619ga_anchor(R619GA_CODE[13], 0x3C, &[0x29, 0xD1]);
        r619ga_anchor(R619GA_CODE[13], 0x3E, &[0xC1, 0xF9, 0x07]);
        r619ga_anchor(R619GA_CODE[13], 0x41, &[0x6A, 0x40]);
        r619ga_anchor(R619GA_CODE[13], 0x46, &[0xBA, 0x0F, 0x00, 0x00, 0x00]);
        r619ga_anchor(R619GA_CODE[13], 0x4B, &[0xA1, 0xB0, 0xF0, 0x5C, 0x00]);
        assert_eq!(R619GA_421BB0_DUMP_7C4BEC, [0i32; 7]);
        assert_eq!(R619GA_421BB0_DUMP_7C3D00, [100, 100, 100, 100, 100, 97, 97]);
        assert_eq!(R619GA_421BB0_DUMP_5CF0B0, [2, 2, 2, 2, 2, -1, 2]);
        let got = RefCell::new(Vec::new());
        for i in 0..7 {
            let ret = r619ga_421bb0(
                0,
                R619GA_421BB0_DUMP_7C4BEC[i],
                R619GA_421BB0_DUMP_5CF0B0[i],
                R619GA_421BB0_DUMP_7C3D00[i],
                |a| {
                    got.borrow_mut().push(a);
                    0x4321
                },
            );
            assert_eq!(ret, 0x4321);
            let a = got.borrow()[i];
            assert_eq!(a.edx, 0x0F);
            assert_eq!(a.ebx, 0);
            assert_eq!(a.stack, 0x40);
            assert_eq!(a.eax, R619GA_421BB0_DUMP_5CF0B0[i]);
            assert_eq!(a.ecx, (R619GA_421BB0_DUMP_7C3D00[i].wrapping_mul(127)) >> 7);
        }
        assert_eq!(got.borrow()[0].ecx, 99);
        assert_eq!(got.borrow()[5].ecx, 96);
        let mut seen = Vec::new();
        r619ga_421bb0(0, 1, 2, 100, |a| {
            seen.push(a);
            0
        });
        r619ga_421bb0(1, 1, 2, 100, |a| {
            seen.push(a);
            0
        });
        assert_eq!(seen[0].ebx, 0x3FFF);
        assert_eq!(seen[1].ebx, 0xC000);
        assert_eq!(seen[0].ecx, 99);
        let mut seen2 = Vec::new();
        r619ga_421bb0(1, 2, 2, 0, |a| {
            seen2.push(a);
            0
        });
        assert_eq!(seen2[0].ebx, 0);
        assert_eq!(seen2[0].ecx, 0);
        let mut seen3 = Vec::new();
        r619ga_421bb0(0, 1, 2, 100, |a| {
            seen3.push(a);
            0
        });
        assert_eq!(
            seen3[0],
            R619ga421bb0Call {
                eax: 2,
                edx: 0x0F,
                ecx: 99,
                ebx: 0x3FFF,
                stack: 0x40
            }
        );
    }
}
