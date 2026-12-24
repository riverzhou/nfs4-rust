//! Round 617 Batch FI -- dump-numeric alignment of 14 functions (182-198 B).
//!
//! Evidence: every code byte, direct `call rel32` target and immediate below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! The dump globals/tables quoted in the tests were read through the same kit.
//! No image or perceptual metric is used.

#![allow(dead_code)]

pub const R617FI_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R617FI_NAMES: [&str; 14] = [
    "sub_47C720",
    "sub_4BC880",
    "sub_452FD0",
    "sub_47F4A0",
    "sub_410450",
    "sub_53D900",
    "sub_56DC70",
    "sub_473A00",
    "sub_404680",
    "sub_492020",
    "sub_54F1C0",
    "sub_450800",
    "sub_465FC0",
    "sub_491BE0",
];

pub const R617FI_EAS: [u32; 14] = [
    0x47c720, 0x4bc880, 0x452fd0, 0x47f4a0, 0x410450, 0x53d900, 0x56dc70, 0x473a00, 0x404680,
    0x492020, 0x54f1c0, 0x450800, 0x465fc0, 0x491be0,
];

pub const R617FI_SIZES: [u16; 14] = [
    182, 182, 184, 184, 185, 187, 187, 188, 192, 196, 197, 198, 198, 198,
];

pub const R617FI_CODE_SHA256: [&str; 14] = [
    "360752a09faab7307dc87daf724f9aa07e936eaed27c5cefee141e6396d780d8",
    "2dcec3d82ff1c35c7cdad6d51dfe3f9585fa0b11302a785b86e54b6e40fa9890",
    "eabe2824aaed1a40c1139331fea7a318738f3f62731e45f9ad09152f3b80276d",
    "d3635f68ccb43629aecfd2588ba81093d21e6d671e3477ca0cc106d0cba0acfe",
    "2049ea2f45392681c758207b697984f0872b2d54fef8ee532b0c6f9460cbbc8d",
    "6402c52e41cd8103fec7b7d2d8f597724998fc92a86992e48f983ee63ba61dd8",
    "4aeaa6b4457eee652d42f5180cb675bd9b1c1d8ea436809c0ff1608d1006808f",
    "3c67ddaa6c1ad09fd2779d1ccbc8e853497b2448e1760ed9c7a5eb1b6b57ad57",
    "0abf6c9c5e929392087c6e2401aa59294b1a69ed7b97b605f25c47861fc20068",
    "a4093fbb3b9aa99a32910ed761ef60fe2d734308fcf1acce96d45672dc1d4dc9",
    "a0b27bd9d204385e37c80bdc7a20de83344763700faaaabac22aec132397c8d8",
    "cc52ad968091cee97f9fbeffc0f10f1b200141940302b77e73ec1a98ab8df86d",
    "6d9c105042dbccb55a4ddddfea4185ef164973de8053edd07a6267fe6239f5a1",
    "d8b83df23f54e9e030a7cce1e3aaa9ef1f22259d430456d8d5d929960536f250",
];

pub const R617FI_CODE_FNV64: [u64; 14] = [
    0x6F40AD6B53CD9697,
    0x27676C3D7B6AE3CD,
    0xCF90FA4F8693D6B2,
    0x4AACD0425F005328,
    0xE4A16846F2392A54,
    0x667D37DCAC4913C8,
    0xED5B0B08061CD2B5,
    0x1D5721875B4E77CF,
    0xBD45AF30943EDF17,
    0xEED7ED05BDBADDEA,
    0x1A4A81399FCE07D3,
    0xA02B61EE97FB57B2,
    0xE98D45D418FB71C9,
    0xB58977B4117E5F0B,
];

pub const R617FI_CODE: [&[u8]; 14] = [
    &[
        0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0xB8, 0x1D, 0x02, 0x00, 0x00, 0xBF, 0x90,
        0xC5, 0x68, 0x00, 0xE8, 0x49, 0x39, 0x0B, 0x00, 0x89, 0xC6, 0x57, 0x8A, 0x06, 0x88, 0x07,
        0x3C, 0x00, 0x74, 0x10, 0x8A, 0x46, 0x01, 0x83, 0xC6, 0x02, 0x88, 0x47, 0x01, 0x83, 0xC7,
        0x02, 0x3C, 0x00, 0x75, 0xE8, 0x5F, 0xBE, 0x9A, 0x48, 0x59, 0x00, 0x57, 0x2B, 0xC9, 0x49,
        0xB0, 0x00, 0xF2, 0xAE, 0x4F, 0x8A, 0x06, 0x88, 0x07, 0x3C, 0x00, 0x74, 0x10, 0x8A, 0x46,
        0x01, 0x83, 0xC6, 0x02, 0x88, 0x47, 0x01, 0x83, 0xC7, 0x02, 0x3C, 0x00, 0x75, 0xE8, 0x5F,
        0xA1, 0x4C, 0x3C, 0x7C, 0x00, 0x01, 0xC0, 0x89, 0xC2, 0xC1, 0xE0, 0x04, 0x29, 0xD0, 0x05,
        0x40, 0xC6, 0x68, 0x00, 0x74, 0x33, 0x29, 0xC9, 0x49, 0x31, 0xC0, 0xF2, 0xAE, 0xF7, 0xD1,
        0x49, 0xB8, 0x1E, 0x00, 0x00, 0x00, 0x29, 0xC8, 0x8D, 0x58, 0xFF, 0xA1, 0x4C, 0x3C, 0x7C,
        0x00, 0x01, 0xC0, 0x89, 0xC2, 0xC1, 0xE0, 0x04, 0x29, 0xD0, 0xBA, 0x40, 0xC6, 0x68, 0x00,
        0x01, 0xC2, 0xB8, 0x90, 0xC5, 0x68, 0x00, 0xE8, 0x6E, 0x4E, 0x0D, 0x00, 0x30, 0xE4, 0x88,
        0x25, 0xAD, 0xC5, 0x68, 0x00, 0xB8, 0x90, 0xC5, 0x68, 0x00, 0x5D, 0x5F, 0x5E, 0x5A, 0x59,
        0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x31, 0xD2, 0x89,
        0x55, 0xF8, 0x8B, 0x45, 0xF0, 0x89, 0x45, 0xFC, 0x83, 0x3D, 0x6C, 0x5D, 0x82, 0x00, 0x00,
        0x74, 0x10, 0x8B, 0x45, 0xFC, 0xF6, 0x40, 0x24, 0x01, 0x75, 0x07, 0x8B, 0x45, 0xFC, 0x80,
        0x48, 0x08, 0x01, 0x8B, 0x45, 0xFC, 0x66, 0x8B, 0x40, 0x5E, 0x66, 0x3D, 0x05, 0x00, 0x77,
        0x40, 0x25, 0xFF, 0xFF, 0x00, 0x00, 0xFF, 0x24, 0x85, 0x64, 0xC8, 0x4B, 0x00, 0x83, 0x7D,
        0xF4, 0x00, 0x74, 0x08, 0x8B, 0x45, 0xF0, 0xE8, 0x69, 0xF9, 0xFF, 0xFF, 0x83, 0x3D, 0x84,
        0x92, 0x72, 0x00, 0x00, 0x74, 0x0D, 0x8B, 0x55, 0xF4, 0x8B, 0x45, 0xFC, 0xE8, 0x25, 0xEB,
        0xFF, 0xFF, 0xEB, 0x0B, 0x8B, 0x55, 0xF4, 0x8B, 0x45, 0xFC, 0xE8, 0x58, 0xF3, 0xFF, 0xFF,
        0x89, 0x45, 0xF8, 0xEB, 0x32, 0x83, 0x7D, 0xF4, 0x00, 0x74, 0x08, 0x8B, 0x45, 0xF0, 0xE8,
        0xA5, 0xDB, 0xFF, 0xFF, 0x83, 0x3D, 0x84, 0x92, 0x72, 0x00, 0x00, 0x74, 0x0D, 0x8B, 0x55,
        0xF4, 0x8B, 0x45, 0xFC, 0xE8, 0x21, 0xCC, 0xFF, 0xFF, 0xEB, 0x0B, 0x8B, 0x55, 0xF4, 0x8B,
        0x45, 0xFC, 0xE8, 0xC4, 0xD4, 0xFF, 0xFF, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0xEC,
        0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x60, 0x89, 0x45, 0xEC, 0x89, 0x55, 0xE0, 0x89, 0x5D, 0xE4,
        0x89, 0x4D, 0xE8, 0xBB, 0x40, 0x00, 0x00, 0x00, 0x8D, 0x45, 0xA0, 0x31, 0xD2, 0xE8, 0x1F,
        0x3C, 0x0F, 0x00, 0x8B, 0x45, 0xE8, 0xC7, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0x8B, 0x55, 0xE0,
        0x6A, 0xFF, 0x8B, 0x45, 0xEC, 0x8D, 0x4D, 0xF8, 0x8D, 0x5D, 0xA0, 0xE8, 0x93, 0xFD, 0xFF,
        0xFF, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x0F, 0x84, 0x68, 0x00, 0x00, 0x00, 0x8B,
        0x55, 0xF8, 0xB9, 0x80, 0x2F, 0x45, 0x00, 0xBB, 0x08, 0x00, 0x00, 0x00, 0x8D, 0x45, 0xA0,
        0x42, 0xE8, 0x78, 0x46, 0x0F, 0x00, 0x31, 0xC9, 0x89, 0x4D, 0xF0, 0x89, 0x4D, 0xF4, 0xEB,
        0x06, 0x8B, 0x45, 0xF4, 0xFF, 0x45, 0xF4, 0x8B, 0x45, 0xF8, 0x40, 0x3B, 0x45, 0xF4, 0x7E,
        0x39, 0x83, 0x7D, 0xF4, 0x00, 0x74, 0x16, 0x8B, 0x55, 0xF4, 0x8B, 0x45, 0xF4, 0x8B, 0x44,
        0xC5, 0xA0, 0x3B, 0x44, 0xD5, 0x98, 0x74, 0x06, 0x8B, 0x45, 0xF4, 0x89, 0x45, 0xF0, 0x8B,
        0x45, 0xF4, 0x8B, 0x44, 0xC5, 0xA4, 0x3B, 0x45, 0xE4, 0x75, 0xC9, 0x8B, 0x45, 0xF0, 0x8B,
        0x55, 0xE8, 0x89, 0x02, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3, 0x31, 0xC0,
        0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x15,
        0xC8, 0x66, 0x72, 0x00, 0x39, 0xD0, 0x75, 0x07, 0x31, 0xD0, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
        0x8B, 0x45, 0xFC, 0x3B, 0x05, 0xCC, 0x66, 0x72, 0x00, 0x75, 0x0A, 0xB8, 0x01, 0x00, 0x00,
        0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3, 0x8B, 0x45, 0xFC, 0x3B, 0x05, 0xD0, 0x66, 0x72, 0x00,
        0x75, 0x0A, 0xB8, 0x02, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3, 0x8B, 0x45, 0xFC,
        0x3B, 0x05, 0xD4, 0x66, 0x72, 0x00, 0x75, 0x0A, 0xB8, 0x03, 0x00, 0x00, 0x00, 0x89, 0xEC,
        0x5D, 0x5A, 0xC3, 0x8B, 0x45, 0xFC, 0x3B, 0x05, 0xD8, 0x66, 0x72, 0x00, 0x75, 0x0A, 0xB8,
        0x04, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3, 0x8B, 0x45, 0xFC, 0x3B, 0x05, 0xDC,
        0x66, 0x72, 0x00, 0x75, 0x0A, 0xB8, 0x05, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
        0x8B, 0x45, 0xFC, 0x3B, 0x05, 0xE0, 0x66, 0x72, 0x00, 0x75, 0x0A, 0xB8, 0x06, 0x00, 0x00,
        0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3, 0x8B, 0x45, 0xFC, 0x3B, 0x05, 0xE4, 0x66, 0x72, 0x00,
        0x75, 0x0A, 0xB8, 0x07, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3, 0x31, 0xC0, 0x89,
        0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC,
        0x8B, 0x90, 0xF8, 0x00, 0x00, 0x00, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0,
        0xC1, 0xE0, 0x02, 0x01, 0xC2, 0xA1, 0xA4, 0xF1, 0x64, 0x00, 0xC1, 0xE2, 0x02, 0x01, 0xD0,
        0xB9, 0x06, 0x00, 0x00, 0x00, 0x2B, 0x48, 0x44, 0x8B, 0x55, 0xFC, 0x3B, 0x8A, 0xC4, 0x05,
        0x00, 0x00, 0x74, 0x1D, 0x8B, 0x50, 0x48, 0x83, 0xC2, 0x07, 0x8B, 0x45, 0xFC, 0x3B, 0x90,
        0xC4, 0x05, 0x00, 0x00, 0x74, 0x0C, 0x8B, 0x45, 0xFC, 0xF6, 0x80, 0xA9, 0x05, 0x00, 0x00,
        0x01, 0x74, 0x0F, 0x8B, 0x45, 0xFC, 0xC7, 0x80, 0x04, 0x08, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0xEB, 0x0D, 0x8B, 0x45, 0xFC, 0xC7, 0x80, 0x04, 0x08, 0x00, 0x00, 0x00, 0x00, 0x30,
        0x41, 0x83, 0x3D, 0xF0, 0x4C, 0x7C, 0x00, 0x00, 0x74, 0x12, 0x8B, 0x45, 0xFC, 0x8A, 0xB0,
        0x07, 0x08, 0x00, 0x00, 0x80, 0xF6, 0x80, 0x88, 0xB0, 0x07, 0x08, 0x00, 0x00, 0x8B, 0x45,
        0xFC, 0x83, 0xB8, 0x54, 0x05, 0x00, 0x00, 0x00, 0x74, 0x12, 0x8B, 0x45, 0xFC, 0x8A, 0x98,
        0x07, 0x08, 0x00, 0x00, 0x80, 0xF3, 0x80, 0x88, 0x98, 0x07, 0x08, 0x00, 0x00, 0x89, 0xEC,
        0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x30, 0xE4, 0x88,
        0x25, 0x78, 0x0E, 0x8B, 0x00, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xBF, 0x78, 0x0E, 0x8B, 0x00,
        0xE8, 0xAD, 0xF0, 0xFB, 0xFF, 0x89, 0xC6, 0x57, 0x8A, 0x06, 0x88, 0x07, 0x3C, 0x00, 0x74,
        0x10, 0x8A, 0x46, 0x01, 0x83, 0xC6, 0x02, 0x88, 0x47, 0x01, 0x83, 0xC7, 0x02, 0x3C, 0x00,
        0x75, 0xE8, 0x5F, 0xBE, 0x12, 0x99, 0x5A, 0x00, 0x57, 0x2B, 0xC9, 0x49, 0xB0, 0x00, 0xF2,
        0xAE, 0x4F, 0x8A, 0x06, 0x88, 0x07, 0x3C, 0x00, 0x74, 0x10, 0x8A, 0x46, 0x01, 0x83, 0xC6,
        0x02, 0x88, 0x47, 0x01, 0x83, 0xC7, 0x02, 0x3C, 0x00, 0x75, 0xE8, 0x5F, 0x8B, 0x75, 0xFC,
        0x57, 0x2B, 0xC9, 0x49, 0xB0, 0x00, 0xF2, 0xAE, 0x4F, 0x8A, 0x06, 0x88, 0x07, 0x3C, 0x00,
        0x74, 0x10, 0x8A, 0x46, 0x01, 0x83, 0xC6, 0x02, 0x88, 0x47, 0x01, 0x83, 0xC7, 0x02, 0x3C,
        0x00, 0x75, 0xE8, 0x5F, 0xBE, 0x1C, 0x99, 0x5A, 0x00, 0x57, 0x2B, 0xC9, 0x49, 0xB0, 0x00,
        0xF2, 0xAE, 0x4F, 0x8A, 0x06, 0x88, 0x07, 0x3C, 0x00, 0x74, 0x10, 0x8A, 0x46, 0x01, 0x83,
        0xC6, 0x02, 0x88, 0x47, 0x01, 0x83, 0xC7, 0x02, 0x3C, 0x00, 0x75, 0xE8, 0x5F, 0x89, 0xF8,
        0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x59, 0xC3,
    ],
    &[
        0x53, 0x56, 0x89, 0xC6, 0x8A, 0x60, 0x01, 0x31, 0xDB, 0x80, 0xFC, 0xFB, 0x75, 0x19, 0x8A,
        0x06, 0x24, 0xFE, 0x3C, 0x32, 0x73, 0x1C, 0x3C, 0x18, 0x73, 0x62, 0x3C, 0x10, 0x0F, 0x84,
        0x65, 0x00, 0x00, 0x00, 0x89, 0xD8, 0x5E, 0x5B, 0xC3, 0x80, 0x7E, 0x01, 0x32, 0x74, 0xE1,
        0x89, 0xD8, 0x5E, 0x5B, 0xC3, 0x76, 0x08, 0x3C, 0x46, 0x73, 0x17, 0x3C, 0x34, 0x75, 0xE6,
        0xBB, 0x01, 0x00, 0x00, 0x00, 0x89, 0xF0, 0xE8, 0xD8, 0xF1, 0x00, 0x00, 0x89, 0xC3, 0x89,
        0xD8, 0x5E, 0x5B, 0xC3, 0x76, 0x5C, 0x3C, 0x4A, 0x75, 0xCD, 0x51, 0xB9, 0x03, 0x00, 0x00,
        0x00, 0x8D, 0x46, 0x02, 0x8B, 0x00, 0x0F, 0xC8, 0xF7, 0xD9, 0x8D, 0x0C, 0xCD, 0x20, 0x00,
        0x00, 0x00, 0xD3, 0xE8, 0x89, 0xC3, 0x89, 0xF0, 0xE8, 0x6A, 0x05, 0x01, 0x00, 0x59, 0x89,
        0xD8, 0x5E, 0x5B, 0xC3, 0x76, 0x1C, 0x3C, 0x30, 0x74, 0xBA, 0x89, 0xD8, 0x5E, 0x5B, 0xC3,
        0xBB, 0x01, 0x00, 0x00, 0x00, 0x89, 0xF0, 0xE8, 0xE1, 0x06, 0x01, 0x00, 0x89, 0xC3, 0x89,
        0xD8, 0x5E, 0x5B, 0xC3, 0xBB, 0x01, 0x00, 0x00, 0x00, 0x89, 0xF0, 0xE8, 0x9A, 0x0B, 0x01,
        0x00, 0x89, 0xC3, 0x89, 0xD8, 0x5E, 0x5B, 0xC3, 0x89, 0xF0, 0xE8, 0x9C, 0x0C, 0x01, 0x00,
        0x89, 0xC3, 0x89, 0xD8, 0x5E, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x83, 0x7D,
        0xF8, 0x00, 0x75, 0x07, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x02, 0x31, 0xC0, 0xBA, 0xB8,
        0xA4, 0x68, 0x00, 0xA3, 0xBC, 0xA5, 0x68, 0x00, 0xE8, 0x65, 0xFF, 0xFF, 0xFF, 0xB8, 0xB8,
        0xA4, 0x68, 0x00, 0xE8, 0x0B, 0xCB, 0x02, 0x00, 0xB8, 0xB8, 0xA4, 0x68, 0x00, 0xE8, 0x71,
        0xE0, 0xFF, 0xFF, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x74, 0x19, 0x8B, 0x45, 0xFC,
        0xBA, 0xF6, 0x44, 0x59, 0x00, 0xE8, 0x2B, 0x3B, 0x0D, 0x00, 0x85, 0xC0, 0x75, 0x08, 0xE8,
        0x92, 0xE1, 0xFF, 0xFF, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x75, 0x21, 0x83, 0x3D,
        0xBC, 0xA5, 0x68, 0x00, 0x00, 0x74, 0x04, 0x31, 0xC0, 0xEB, 0x40, 0x31, 0xC0, 0xE8, 0x85,
        0xFF, 0xFF, 0xFF, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x75, 0x04, 0x31, 0xC0, 0xEB,
        0x2C, 0x8B, 0x75, 0xFC, 0xBF, 0xB8, 0xA4, 0x68, 0x00, 0x57, 0x2B, 0xC9, 0x49, 0xB0, 0x00,
        0xF2, 0xAE, 0x4F, 0x8A, 0x06, 0x88, 0x07, 0x3C, 0x00, 0x74, 0x10, 0x8A, 0x46, 0x01, 0x83,
        0xC6, 0x02, 0x88, 0x47, 0x01, 0x83, 0xC7, 0x02, 0x3C, 0x00, 0x75, 0xE8, 0x5F, 0x89, 0xF8,
        0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xF4, 0x8B,
        0x80, 0xB4, 0x05, 0x00, 0x00, 0x89, 0x45, 0xFC, 0x31, 0xD2, 0x89, 0x55, 0xF8, 0x83, 0x7D,
        0xFC, 0x00, 0x0F, 0x84, 0x78, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF4, 0x83, 0xB8, 0xB0, 0x05,
        0x00, 0x00, 0x00, 0x0F, 0x84, 0x68, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF4, 0x8B, 0x80, 0xB0,
        0x05, 0x00, 0x00, 0xD9, 0x80, 0x24, 0x08, 0x00, 0x00, 0xDC, 0x1D, 0x1F, 0x11, 0x59, 0x00,
        0xDF, 0xE0, 0x9E, 0x76, 0x4E, 0x8B, 0x45, 0xFC, 0x83, 0x78, 0x3C, 0x01, 0x7F, 0x1B, 0xA1,
        0x5C, 0x3B, 0x85, 0x00, 0x8B, 0x55, 0xFC, 0x2B, 0x42, 0x04, 0x3D, 0x80, 0x02, 0x00, 0x00,
        0x7E, 0x33, 0xC7, 0x45, 0xF8, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x2A, 0x8B, 0x1D, 0x5C, 0x3B,
        0x85, 0x00, 0x8B, 0x55, 0xFC, 0x2B, 0x5A, 0x04, 0x8B, 0x45, 0xFC, 0x8B, 0x50, 0x3C, 0x4A,
        0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xC1, 0xE0, 0x08, 0x39, 0xC3, 0x7E,
        0x07, 0xC7, 0x45, 0xF8, 0x01, 0x00, 0x00, 0x00, 0x83, 0x7D, 0xF8, 0x00, 0x74, 0x16, 0x8B,
        0x45, 0xF4, 0x8B, 0x98, 0xB0, 0x05, 0x00, 0x00, 0x8B, 0x45, 0xF4, 0xBA, 0x18, 0x00, 0x00,
        0x00, 0xE8, 0xC6, 0x4E, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x8B, 0x45, 0xF0, 0x8B,
        0x40, 0x16, 0xC1, 0xF8, 0x10, 0x89, 0x45, 0xF4, 0xEB, 0x3A, 0x8B, 0x55, 0xF8, 0x8D, 0x04,
        0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0x8B, 0x14, 0x85, 0xB4, 0x64, 0x5B, 0x00, 0x8B,
        0x45, 0xFC, 0x3B, 0x10, 0x0F, 0x85, 0x7F, 0x00, 0x00, 0x00, 0x8B, 0x55, 0xF8, 0x8D, 0x04,
        0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0x83, 0x3C, 0x85, 0xBC, 0x64, 0x5B, 0x00, 0x00,
        0x75, 0x60, 0x8B, 0x45, 0xF4, 0xFF, 0x45, 0xF4, 0x8B, 0x55, 0xF4, 0x8D, 0x04, 0xD5, 0x00,
        0x00, 0x00, 0x00, 0x01, 0xD0, 0xC1, 0xE0, 0x02, 0x29, 0xD0, 0x83, 0x3C, 0xC5, 0x34, 0xDB,
        0x68, 0x00, 0x00, 0x74, 0x50, 0x8B, 0x55, 0xF4, 0x8D, 0x04, 0xD5, 0x00, 0x00, 0x00, 0x00,
        0x01, 0xD0, 0xC1, 0xE0, 0x02, 0x29, 0xD0, 0xBA, 0x34, 0xDB, 0x68, 0x00, 0xC1, 0xE0, 0x03,
        0x01, 0xC2, 0x89, 0x55, 0xFC, 0x31, 0xDB, 0x89, 0x5D, 0xF8, 0x8B, 0x55, 0xF8, 0x8D, 0x04,
        0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0x83, 0x3C, 0x85, 0xB4, 0x64, 0x5B, 0x00, 0x00,
        0x0F, 0x85, 0x6E, 0xFF, 0xFF, 0xFF, 0xEB, 0xA0, 0x8B, 0x45, 0xFC, 0x80, 0x60, 0x08, 0xFB,
        0xEB, 0x97, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0xEB, 0xD3, 0x89, 0xEC, 0x5D, 0x5A, 0x5B,
        0xC3,
    ],
    &[
        0x56, 0x55, 0x83, 0xEC, 0x10, 0x6A, 0x00, 0x89, 0x44, 0x24, 0x04, 0x89, 0x54, 0x24, 0x08,
        0x01, 0xCA, 0x6A, 0xF0, 0x89, 0x54, 0x24, 0x14, 0x8B, 0x15, 0xA8, 0xDA, 0x9E, 0x00, 0x01,
        0xD8, 0x52, 0x89, 0x44, 0x24, 0x14, 0x2E, 0xFF, 0x15, 0xBC, 0xF7, 0x58, 0x00, 0x50, 0x8D,
        0x44, 0x24, 0x08, 0x50, 0x2E, 0xFF, 0x15, 0x50, 0xF7, 0x58, 0x00, 0x8B, 0x44, 0x24, 0x0C,
        0x8B, 0x4C, 0x24, 0x04, 0x6A, 0x14, 0x29, 0xC8, 0x8B, 0x5C, 0x24, 0x04, 0x50, 0x8B, 0x44,
        0x24, 0x10, 0x29, 0xD8, 0x50, 0x51, 0x53, 0x6A, 0x00, 0x8B, 0x2D, 0xA8, 0xDA, 0x9E, 0x00,
        0x55, 0x2E, 0xFF, 0x15, 0xF4, 0xF7, 0x58, 0x00, 0x89, 0xE0, 0x50, 0xA1, 0xA8, 0xDA, 0x9E,
        0x00, 0x50, 0x2E, 0xFF, 0x15, 0xA0, 0xF7, 0x58, 0x00, 0x89, 0xE0, 0x50, 0x8B, 0x15, 0xA8,
        0xDA, 0x9E, 0x00, 0x52, 0x2E, 0xFF, 0x15, 0x64, 0xF7, 0x58, 0x00, 0x8D, 0x44, 0x24, 0x08,
        0x50, 0x8B, 0x0D, 0xA8, 0xDA, 0x9E, 0x00, 0x51, 0x2E, 0xFF, 0x15, 0x64, 0xF7, 0x58, 0x00,
        0x8B, 0x44, 0x24, 0x08, 0x8B, 0x1C, 0x24, 0x29, 0xD8, 0x8B, 0x74, 0x24, 0x04, 0xA3, 0x64,
        0xD6, 0x9E, 0x00, 0x8B, 0x44, 0x24, 0x0C, 0x89, 0x1D, 0xB8, 0xDA, 0x9E, 0x00, 0x29, 0xF0,
        0x89, 0x35, 0xBC, 0xDA, 0x9E, 0x00, 0xA3, 0x68, 0xD6, 0x9E, 0x00, 0x83, 0xC4, 0x10, 0x5D,
        0x5E, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0xE8, 0xC3, 0xF8, 0xFF, 0xFF, 0x8B, 0x15,
        0x50, 0x96, 0x67, 0x00, 0x85, 0xD2, 0x74, 0x0F, 0x89, 0xD0, 0x31, 0xC9, 0xE8, 0xB0, 0x5A,
        0x0F, 0x00, 0x89, 0x0D, 0x50, 0x96, 0x67, 0x00, 0x8B, 0x1D, 0x54, 0x96, 0x67, 0x00, 0x85,
        0xDB, 0x74, 0x0F, 0x89, 0xD8, 0x31, 0xF6, 0xE8, 0x97, 0x5A, 0x0F, 0x00, 0x89, 0x35, 0x54,
        0x96, 0x67, 0x00, 0x8B, 0x3D, 0x58, 0x96, 0x67, 0x00, 0x85, 0xFF, 0x74, 0x0E, 0x89, 0xF8,
        0xE8, 0x80, 0x5A, 0x0F, 0x00, 0x31, 0xC0, 0xA3, 0x58, 0x96, 0x67, 0x00, 0x8B, 0x15, 0x5C,
        0x96, 0x67, 0x00, 0x85, 0xD2, 0x74, 0x0F, 0x89, 0xD0, 0x31, 0xC9, 0xE8, 0x66, 0x5A, 0x0F,
        0x00, 0x89, 0x0D, 0x5C, 0x96, 0x67, 0x00, 0x8B, 0x1D, 0x60, 0x96, 0x67, 0x00, 0x85, 0xDB,
        0x74, 0x0F, 0x89, 0xD8, 0x31, 0xF6, 0xE8, 0x4D, 0x5A, 0x0F, 0x00, 0x89, 0x35, 0x60, 0x96,
        0x67, 0x00, 0x8B, 0x3D, 0x64, 0x96, 0x67, 0x00, 0x85, 0xFF, 0x74, 0x0E, 0x89, 0xF8, 0xE8,
        0x36, 0x5A, 0x0F, 0x00, 0x31, 0xC0, 0xA3, 0x64, 0x96, 0x67, 0x00, 0x8B, 0x15, 0x68, 0x96,
        0x67, 0x00, 0x85, 0xD2, 0x74, 0x0F, 0x89, 0xD0, 0x31, 0xC9, 0xE8, 0x1C, 0x5A, 0x0F, 0x00,
        0x89, 0x0D, 0x68, 0x96, 0x67, 0x00, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x5D, 0x5F, 0x5E, 0x5A,
        0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0xB4, 0x00, 0x00, 0x00, 0x81, 0xED, 0x82,
        0x00, 0x00, 0x00, 0x89, 0x45, 0x76, 0xE8, 0x46, 0x13, 0x01, 0x00, 0x8D, 0x4D, 0xCE, 0xBA,
        0xDC, 0x4C, 0x7C, 0x00, 0x31, 0xDB, 0x31, 0xC0, 0xE8, 0x05, 0xB1, 0xFE, 0xFF, 0x89, 0x45,
        0x7A, 0xE8, 0xDD, 0xFD, 0xFF, 0xFF, 0x31, 0xC0, 0xE8, 0xC6, 0x01, 0x00, 0x00, 0x8D, 0x45,
        0xD6, 0xE8, 0x1E, 0xCB, 0x00, 0x00, 0x85, 0xC0, 0x74, 0x06, 0x83, 0x7D, 0xDA, 0x03, 0x75,
        0x2F, 0xA1, 0xE4, 0x29, 0x5B, 0x00, 0x80, 0x48, 0x08, 0x81, 0xA1, 0x00, 0x2A, 0x5B, 0x00,
        0x80, 0x48, 0x08, 0x81, 0xA1, 0x1C, 0x2A, 0x5B, 0x00, 0x80, 0x48, 0x08, 0x81, 0xA1, 0x38,
        0x2A, 0x5B, 0x00, 0x80, 0x48, 0x08, 0x81, 0xA1, 0x54, 0x2A, 0x5B, 0x00, 0x80, 0x48, 0x08,
        0x81, 0xEB, 0x2D, 0xA1, 0xE4, 0x29, 0x5B, 0x00, 0x80, 0x60, 0x08, 0x7E, 0xA1, 0x00, 0x2A,
        0x5B, 0x00, 0x80, 0x60, 0x08, 0x7E, 0xA1, 0x1C, 0x2A, 0x5B, 0x00, 0x80, 0x60, 0x08, 0x7E,
        0xA1, 0x38, 0x2A, 0x5B, 0x00, 0x80, 0x60, 0x08, 0x7E, 0xA1, 0x54, 0x2A, 0x5B, 0x00, 0x80,
        0x60, 0x08, 0x7E, 0xE8, 0x33, 0xF7, 0x09, 0x00, 0x8B, 0x45, 0x76, 0x89, 0x45, 0x7E, 0x8B,
        0x45, 0x7E, 0xFF, 0x45, 0x7E, 0x31, 0xC0, 0x8D, 0xA5, 0x82, 0x00, 0x00, 0x00, 0x5D, 0x5A,
        0x59, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x8B, 0x45,
        0xF0, 0x66, 0x8B, 0x40, 0x18, 0x89, 0x45, 0xFC, 0xEB, 0x3C, 0x8B, 0x45, 0xF8, 0x8B, 0x55,
        0xF8, 0xFF, 0x52, 0x34, 0x8B, 0x45, 0xF8, 0x66, 0x83, 0x78, 0x20, 0x00, 0x74, 0x10, 0x83,
        0x3D, 0x88, 0x92, 0x72, 0x00, 0x00, 0x75, 0x07, 0x8B, 0x45, 0xF8, 0x80, 0x48, 0x08, 0x81,
        0x8B, 0x45, 0xF8, 0x66, 0x83, 0x78, 0x22, 0x00, 0x74, 0x09, 0x83, 0x3D, 0x88, 0x92, 0x72,
        0x00, 0x00, 0x75, 0x69, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x0F, 0xBF, 0x55, 0xFC, 0x8D,
        0x04, 0xD5, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xC1, 0xE0, 0x02, 0x29, 0xD0, 0x83, 0x3C,
        0xC5, 0x34, 0xDB, 0x68, 0x00, 0x00, 0x74, 0x50, 0x0F, 0xBF, 0x55, 0xFC, 0x8D, 0x04, 0xD5,
        0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xC1, 0xE0, 0x02, 0x29, 0xD0, 0xBA, 0x34, 0xDB, 0x68,
        0x00, 0xC1, 0xE0, 0x03, 0x01, 0xC2, 0x89, 0x55, 0xF8, 0x2E, 0xFF, 0x15, 0xAC, 0xF5, 0x58,
        0x00, 0xB9, 0xE8, 0x03, 0x00, 0x00, 0xC1, 0xE0, 0x06, 0x31, 0xD2, 0xF7, 0xF1, 0x8B, 0x55,
        0xF8, 0x89, 0x42, 0x30, 0x8B, 0x45, 0xF8, 0x83, 0x78, 0x34, 0x00, 0x0F, 0x85, 0x63, 0xFF,
        0xFF, 0xFF, 0xEB, 0x97, 0x8B, 0x45, 0xF8, 0x80, 0x48, 0x08, 0x81, 0xEB, 0x8E, 0x89, 0xEC,
        0x5D, 0x59, 0xC3,
    ],
];

pub const R617FI_DIRECT_CALLS: [&[(u8, u32)]; 14] = [
    &[(0x12, 0x00530080), (0x9D, 0x00551630)],
    &[
        (0x52, 0x004BC240),
        (0x66, 0x004BB410),
        (0x73, 0x004BBC50),
        (0x86, 0x004BA4B0),
        (0x9A, 0x004B9540),
        (0xA7, 0x004B9DF0),
    ],
    &[(0x1C, 0x00546C10), (0x38, 0x00452DA0), (0x5B, 0x005476A8)],
    &[],
    &[],
    &[(0x1E, 0x004FC9D0)],
    &[
        (0x43, 0x0057CE90),
        (0x71, 0x0057E250),
        (0x8E, 0x0057E3E4),
        (0xA1, 0x0057E8B0),
        (0xAF, 0x0057E9C0),
    ],
    &[
        (0x26, 0x00473990),
        (0x30, 0x004A0540),
        (0x3A, 0x00471AB0),
        (0x50, 0x00547580),
        (0x59, 0x00471BF0),
        (0x76, 0x00473A00),
    ],
    &[(0xB5, 0x00409600)],
    &[],
    &[],
    &[
        (0x08, 0x004500D0),
        (0x1B, 0x005462D0),
        (0x34, 0x005462D0),
        (0x4B, 0x005462D0),
        (0x65, 0x005462D0),
        (0x7E, 0x005462D0),
        (0x95, 0x005462D0),
        (0xAF, 0x005462D0),
    ],
    &[
        (0x15, 0x00477320),
        (0x26, 0x004510F0),
        (0x2E, 0x00465DD0),
        (0x35, 0x004661C0),
        (0x3D, 0x00472B20),
        (0xA8, 0x005057A0),
    ],
    &[],
];

pub const R617FI_4BC880_JT: [u32; 6] = [0x4bc8fd, 0x4bc8fd, 0x4bc8c9, 0x4bc8fd, 0x4bc8fd, 0x4bc8fd];

pub const R617FI_825D6C: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];

pub const R617FI_729284: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];

pub const R617FI_LIVE_W5E: [u16; 4] = [48513, 0, 15561, 15645];

pub const R617FI_LIVE_B24: [u8; 4] = [99, 99, 99, 195];

pub const R617FI_LIVE_B8: [u8; 4] = [199, 98, 115, 248];

pub const R617FI_47F4A0_G: [u32; 8] = [0, 0, 0, 0, 0, 0, 0, 0];

// 0x7266C8..0x7266E4 are all zero in 7/7 dumps.

pub const R617FI_64F1A4: [u32; 7] = [
    96694316, 53112876, 53833772, 53243948, 53112876, 0, 52588588,
];

pub const R617FI_7C4CF0: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];

pub const R617FI_410450_IDX: [u32; 4] = [1086, 1083, 3, 1084];

pub const R617FI_410450_C5C4: [i32; 4] = [7, 6, 6, 6];

pub const R617FI_410450_D804: [u32; 4] = [1115342022, 1116777625, 1115924302, 1117213863];

pub const R617FI_410450_B807: [u8; 4] = [66, 66, 66, 66];

pub const R617FI_410450_D554: [u32; 4] = [0, 0, 0, 0];

pub const R617FI_410450_B5A9: [u8; 4] = [0, 0, 0, 0];

pub const R617FI_53D900_PREFIX: &[u8] = b"SaveData\\";
pub const R617FI_53D900_MID: &[u8] = b"carspecs\\";
pub const R617FI_53D900_SUFFIX: &[u8] = b".spc";
pub const R617FI_53D900_DST: &[u8] = b"SaveData\\carspecs\\player2.spc";

pub const R617FI_56DC70_BUF_A: [u8; 8] = [25, 251, 121, 16, 1, 0, 0, 0];

pub const R617FI_56DC70_BUF_C: [u8; 8] = [49, 251, 2, 32, 0, 0, 0, 0];

pub const R617FI_473A00_TRAFFIC: &[u8] = b"traffic";
pub const R617FI_473A00_DUMP_BUF: &[u8] = b"SaveData\\Cars\\";

pub const R617FI_853B5C: [u32; 7] = [559, 466, 468, 669, 674, 0, 470];

pub const R617FI_404680_5B4: [u32; 4] = [6076512, 6076408, 6076512, 6076304];

pub const R617FI_404680_5B0: [u32; 4] = [0, 0, 0, 0];

pub const R617FI_404680_Q3C: [i32; 4] = [0, 0, 0, 0];

pub const R617FI_404680_Q4: [u32; 4] = [0, 0, 0, 0];

pub const R617FI_ENTRY_PAIRFINAL_ID: [u32; 13] = [4, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6];

pub const R617FI_ENTRY_PAIRFINAL_FLAGS: [u8; 13] =
    [72, 64, 64, 64, 64, 64, 64, 64, 64, 192, 192, 65, 193];

pub const R617FI_ENTRY_PAIRFINAL_W20: [u16; 13] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];

pub const R617FI_ENTRY_PAIRFINAL_W22: [u16; 13] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];

pub const R617FI_ENTRY_PAIRFINAL_CB: [u32; 13] = [
    4895328, 4903872, 4903872, 4903872, 4903872, 4903872, 4903872, 4903872, 4903872, 4903872,
    4903872, 4903872, 4903872,
];

pub const R617FI_ENTRY_PAIRFINAL_TICK: [u32; 13] = [
    938419, 938419, 938419, 938419, 938419, 938419, 938419, 938419, 938419, 938419, 938419, 938419,
    938419,
];

pub const R617FI_ENTRY_DIALOG_ID: [u32; 15] = [6, 6, 6, 3, 6, 6, 6, 6, 6, 5, 36, 4, 5, 40, 40];

pub const R617FI_ENTRY_DIALOG_FLAGS: [u8; 15] =
    [64, 64, 64, 192, 64, 64, 64, 64, 64, 8, 16, 72, 8, 129, 129];

pub const R617FI_ENTRY_DIALOG_W20: [u16; 15] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];

pub const R617FI_ENTRY_DIALOG_W22: [u16; 15] = [0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0];

pub const R617FI_ENTRY_DIALOG_CB: [u32; 15] = [
    4903872, 4903872, 4903872, 0, 4903872, 4903872, 4903872, 4903872, 4903872, 4895856, 5511424,
    4895328, 4895856, 4799968, 4799968,
];

pub const R617FI_ENTRY_DIALOG_TICK: [u32; 15] = [
    2780376, 2780376, 2780376, 2780376, 2780376, 2780376, 2780376, 2780376, 2780376, 2780376,
    2780377, 2780384, 2780384, 2780384, 2780384,
];

pub const R617FI_FILTER_ID: [u32; 39] = [
    3, 4, 5, 6, 22, 30, 31, 26, 7, 12, 13, 38, 8, 9, 11, 14, 15, 16, 17, 18, 19, 20, 23, 24, 25,
    27, 28, 39, 29, 32, 33, 34, 35, 36, 40, 10, 41, 2, 42,
];

pub const R617FI_FILTER_CB: [u32; 39] = [
    0x5b5010, 0x5b506c, 0x5b50e0, 0x5b51cc, 0x5b5254, 0x5b52dc, 0x5b5360, 0x5b54a4, 0x5b53e8,
    0x5b57e4, 0x5b578c, 0x5b5734, 0x5b59e0, 0x5b5a98, 0x5b5b04, 0x5b5c40, 0x5b5bb4, 0x5b5cb0,
    0x5b5d30, 0x5b5dc4, 0x5b5e58, 0x5b5f10, 0x5b5fdc, 0x5b6064, 0x5b5448, 0x5b5eb4, 0x5b5538,
    0x5b5644, 0x5b55e4, 0x5b612c, 0x5b6194, 0x5b620c, 0x5b62d8, 0x5b6268, 0x5b6428, 0x5b58fc,
    0x5b63b0, 0x5b6334, 0x5b5148,
];

pub const R617FI_54F1C0_HWND: [u32; 7] = [
    0x260594, 0xed0200, 0x4f068a, 0x8f105fe, 0x3ae074c, 0x27f0cee, 0xceb0750,
];

pub const R617FI_54F1C0_IAT_58F7BC: [u32; 7] = [
    0x76425a60, 0x76425a60, 0x76425a60, 0x76425a60, 0x76425a60, 0x77665a60, 0x77665a60,
];

pub const R617FI_54F1C0_IAT_58F750: [u32; 7] = [
    0x7641c590, 0x7641c590, 0x7641c590, 0x7641c590, 0x7641c590, 0x7765c590, 0x7765c590,
];

pub const R617FI_54F1C0_IAT_58F7F4: [u32; 7] = [
    0x764333b0, 0x764333b0, 0x764333b0, 0x764333b0, 0x764333b0, 0x776733b0, 0x776733b0,
];

pub const R617FI_54F1C0_IAT_58F7A0: [u32; 7] = [
    0x76425ab0, 0x76425ab0, 0x76425ab0, 0x76425ab0, 0x76425ab0, 0x77665ab0, 0x77665ab0,
];

pub const R617FI_54F1C0_IAT_58F764: [u32; 7] = [
    0x76414e60, 0x76414e60, 0x76414e60, 0x76414e60, 0x76414e60, 0x77654e60, 0x77654e60,
];

pub const R617FI_54F1C0_OUT: [u32; 7] = [640, 640, 640, 640, 640, 640, 640];

pub const R617FI_54F1C0_OUT2: [u32; 7] = [480, 480, 480, 480, 480, 480, 480];

pub const R617FI_450800_SLOTS: [u32; 7] = [
    6047166, 6047192, 6047270, 6047218, 6047244, 6047140, 6047114,
];

// same 7 nonzero slots in 7/7 dumps

pub const R617FI_465FC0_OBJ: [u32; 5] = [0x6bcccc, 0x6bc984, 0x6bc86c, 0x6bca9c, 0x6bcbb4];

pub const R617FI_465FC0_FLAGS: [u8; 5] = [64, 0, 64, 72, 0];

pub const R617FI_7C4CDC: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];

// 465FC0 flags same in 7/7 dumps

pub const R617FI_729288: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];

// 47C720: dword_7C3C4C == 0 and 0x68C640 table all zero in 7/7 dumps
// 47C720: sub_530080(0x21d) -> [dword_89A34C + u32(0x89A34C+0x874)] = "Modem" 7/7
pub const R617FI_47C720_TBL: [u32; 7] = [
    0x5ba1a20, 0x3211a20, 0x32c1a20, 0x3231a20, 0x3211a20, 0x3211a20, 0x3191a20,
];

// ===========================================================================
// Shared helpers
// ===========================================================================

/// Decode the `call rel32` target at `off` in a dumped body.
pub fn r617fi_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let end = off.checked_add(5)?;
    if code.get(off..end)?.first() != Some(&0xE8) {
        return None;
    }
    let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
    Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
}

/// `strlen` over a buffer that is known to end with NUL.
fn r617fi_cstr_len(buf: &[u8]) -> usize {
    buf.iter().position(|&b| b == 0).unwrap_or(buf.len())
}

/// `strcpy(dst + strlen(dst), src)` on a NUL-terminated byte buffer.
fn r617fi_append_cstr(buf: &mut Vec<u8>, src: &[u8]) {
    let len = r617fi_cstr_len(buf);
    buf.truncate(len);
    let n = r617fi_cstr_len(src);
    buf.extend_from_slice(&src[..n]);
    buf.push(0);
}

// ===========================================================================
// 0x0047C720 -- 182 B: "Modem" + ": " + 30-byte table append into 68C590.
// ===========================================================================

/// `sub_47C720` @ 0x0047C720.
///
/// `sub_530080(0x21D)` returns a string (dump: `"Modem"` in 7/7 dumps via
/// `dword_89A34C + u32[dword_89A34C + 0x874]`, offset `0x53C0`).  That string
/// is copied to `byte_68C590`, `": "` (0x59489A) is appended, then the pointer
/// `0x68C640 + 30*dword_7C3C4C` (nonzero; dword_7C3C4C == 0 in 7/7 dumps) is
/// appended with `strncat(dst, ptr, 30 - strlen(dst) - 1)`.  Finally
/// `byte_68C590[0x1D] = 0` and the buffer pointer is returned.
///
/// Returns the resulting string length (pointer in the original).
pub fn r617fi_47c720(first: &[u8], suffix: &[u8], table: &[u8], out: &mut [u8; 512]) -> usize {
    out.fill(0);
    let n1 = (r617fi_cstr_len(first) + 1).min(first.len()).min(out.len());
    out[..n1].copy_from_slice(&first[..n1]);
    let len = r617fi_cstr_len(out);
    let n2 = (r617fi_cstr_len(suffix) + 1).min(suffix.len());
    let end2 = (len + n2).min(out.len());
    out[len..end2].copy_from_slice(&suffix[..end2 - len]);
    let len2 = r617fi_cstr_len(out);
    let cap = 30usize.saturating_sub(len2).saturating_sub(1);
    let m = r617fi_cstr_len(table).min(cap).min(out.len() - len2 - 1);
    out[len2..len2 + m].copy_from_slice(&table[..m]);
    out[len2 + m] = 0;
    out[0x1D] = 0;
    r617fi_cstr_len(out)
}

// ===========================================================================
// 0x004BC880 -- 182 B: word[+5E] jump-table dispatch + 729284 handler select.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R617fi4bc880Call {
    Pre2,     // sub_4BC240(a1)
    PreOther, // sub_4BA4B0(a1)
    Hi2,      // sub_4BB410(a1, a2)
    Lo2,      // sub_4BBC50(a1, a2)
    HiOther,  // sub_4B9540(a1, a2)
    LoOther,  // sub_4B9DF0(a1, a2)
}

/// Dump jump table 0x004BC864 (6 entries) maps word[+5E] == 2 to 0x4BC8C9,
/// every other word in 0..=5 to 0x4BC8FD; words > 5 also take 0x4BC8FD.
pub fn r617fi_4bc880_branch(w5e: u16) -> bool {
    w5e == 2
}

/// `sub_4BC880` @ 0x004BC880 (eax=a1, edx=a2).
///
/// If `dword_825D6C != 0 && (byte[a1+0x24] & 1) == 0`: `byte[a1+8] |= 1`.
/// Then `word[a1+0x5E]`: only value 2 takes the "2" path (dump jump table);
/// every other value (including > 5) takes the other path.  In each path an
/// `a2 != 0` pre-call runs (`4BC240` / `4BA4B0`), then the result handler is
/// chosen by `dword_729284 != 0` (`4BB410`/`4BBC50` or `4B9540`/`4B9DF0`).
pub fn r617fi_4bc880(
    a1: u32,
    a2: u32,
    w5e: u16,
    g_825d6c: u32,
    b24: u8,
    b8: &mut u8,
    g_729284: u32,
    mut call: impl FnMut(R617fi4bc880Call, u32, u32) -> u32,
) -> u32 {
    if g_825d6c != 0 && (b24 & 1) == 0 {
        *b8 |= 1;
    }
    if r617fi_4bc880_branch(w5e) {
        if a2 != 0 {
            call(R617fi4bc880Call::Pre2, a1, a2);
        }
        call(
            if g_729284 != 0 {
                R617fi4bc880Call::Hi2
            } else {
                R617fi4bc880Call::Lo2
            },
            a1,
            a2,
        )
    } else {
        if a2 != 0 {
            call(R617fi4bc880Call::PreOther, a1, a2);
        }
        call(
            if g_729284 != 0 {
                R617fi4bc880Call::HiOther
            } else {
                R617fi4bc880Call::LoOther
            },
            a1,
            a2,
        )
    }
}

// ===========================================================================
// 0x00452FD0 -- 184 B: sort (key,value) pairs and report the key-group start.
// ===========================================================================

/// `sub_452FD0` @ 0x00452FD0 (eax=a1, edx=a2, ecx=a3 out, ebx=a4 target).
///
/// Zeroes the 0x40-byte pair buffer, sets `*out = -1`, calls
/// `sub_452DA0(a1, a2, &count, buf, -1)`; on failure returns 0.  Otherwise
/// `qsort(buf, count+1, 8, sub_452F80)` orders by descending key
/// (`sub_452F80` returns 1 when key_a <= key_b).  The scan keeps the index of
/// the first entry of the current equal-key group (`v11 = i` when the key
/// differs from the previous entry) and returns 1 with `*out = v11` at the
/// first entry whose value == a4.  Returns 0 when no value matches.
pub fn r617fi_452fd0(
    a1: u32,
    a2: u32,
    a4: u32,
    mut fill: impl FnMut(u32, u32, &mut i32, &mut [[u32; 2]; 8]) -> u32,
    out: &mut u32,
) -> u32 {
    let mut buf = [[0u32; 2]; 8];
    *out = u32::MAX;
    let mut count = 0i32;
    if fill(a1, a2, &mut count, &mut buf) == 0 {
        return 0;
    }
    let n = ((count as i64) + 1).clamp(0, 8) as usize;
    buf[..n].sort_by(|x, y| y[0].cmp(&x[0]));
    let mut group = 0usize;
    for i in 0..n {
        if i != 0 && buf[i][0] != buf[i - 1][0] {
            group = i;
        }
        if buf[i][1] == a4 {
            *out = group as u32;
            return 1;
        }
    }
    0
}

// ===========================================================================
// 0x0047F4A0 -- 184 B: map one of eight globals to 0..7.
// ===========================================================================

/// `sub_47F4A0` @ 0x0047F4A0 (eax=a1).
///
/// `a1 == dword_7266C8` returns `dword_7266C8 ^ a1` (always 0), then each of
/// `dword_7266CC..dword_7266E4` returns 1..7; otherwise 0.  All eight dump
/// globals are 0 in 7/7 dumps, so every a1 maps to 0 there.
pub fn r617fi_47f4a0(a1: u32, g: &[u32; 8]) -> u32 {
    if a1 == g[0] {
        return g[0] ^ a1;
    }
    for i in 1..8 {
        if a1 == g[i] {
            return i as u32;
        }
    }
    0
}

// ===========================================================================
// 0x00410450 -- 185 B: 11.0f / 0.0f player flag from record and status.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R617fi410450State {
    pub idx_f8: u32,
    pub f44: i32,
    pub f48: i32,
    pub c5c4: i32,
    pub b5a9: u8,
    pub d804: u32,
    pub b807: u8,
    pub d554: u32,
}

/// `sub_410450` @ 0x00410450 (eax=a1).
///
/// `rec = dword_64F1A4 + 84*dword[a1+0xF8]`.  If
/// `6 - dword[rec+0x44] == dword[a1+0x5C4]`, or
/// `dword[rec+0x48] + 7 == dword[a1+0x5C4]`, or `byte[a1+0x5A9] & 1`, then
/// `dword[a1+0x804] = 0`; else `0x41300000` (11.0f32).  If `dword_7C4CF0 != 0`
/// then `byte[a1+0x807] ^= 0x80`; if `dword[a1+0x554] != 0` then
/// `byte[a1+0x807] ^= 0x80` again.  Returns a1.
pub fn r617fi_410450(a1: u32, st: &mut R617fi410450State, g_7c4cf0: u32) -> u32 {
    let hit = 6i32.wrapping_sub(st.f44) == st.c5c4
        || st.f48.wrapping_add(7) == st.c5c4
        || (st.b5a9 & 1) != 0;
    st.d804 = if hit { 0 } else { 0x4130_0000 };
    if g_7c4cf0 != 0 {
        st.b807 ^= 0x80;
    }
    if st.d554 != 0 {
        st.b807 ^= 0x80;
    }
    a1
}

// ===========================================================================
// 0x0053D900 -- 187 B: "SaveData\" + "carspecs\" + a1 + ".spc".
// ===========================================================================

/// `sub_53D900` @ 0x0053D900 (eax=a1 string).
///
/// `byte_8B0E78[0] = 0`; copies `sub_4FC9D0(1)` = `[dword_5BD2DC+4]` =
/// 0x59BAA6 (`"SaveData\\"` in 7/7 dumps), appends `"carspecs\\"` (0x5A9912),
/// then `a1`, then `".spc"` (0x5A991C).  Returns the buffer pointer.
/// Dump buffer 0x8B0E78 = `"SaveData\\carspecs\\player2.spc"` in 7/7 dumps.
pub fn r617fi_53d900(
    a1: &[u8],
    prefix: &[u8],
    mid: &[u8],
    suffix: &[u8],
    out: &mut Vec<u8>,
) -> usize {
    out.clear();
    out.push(0);
    for part in [prefix, mid, a1, suffix] {
        r617fi_append_cstr(out, part);
    }
    r617fi_cstr_len(out)
}

// ===========================================================================
// 0x0056DC70 -- 187 B: (byte0 & 0xFE) opcode dispatch after byte1 gate.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R617fi56dc70Call {
    E3E4, // sub_57E3E4
    E8B0, // sub_57E8B0
    CE90, // sub_57CE90
    E9C0, // sub_57E9C0
    E250, // sub_57E250
}

/// `sub_56DC70` @ 0x0056DC70 (eax=a1 buffer, ecx=a2 out buffer).
///
/// Gate: `byte[a1+1]` must be 0xFB or 0x32, else 0.  `al = byte[a1] & 0xFE`:
///   0x10 -> 57E3E4; 0x18 -> 57E8B0; 0x30/0x32/0x34 -> 57CE90;
///   0x46 -> 57E9C0; 0x4A -> `v5 = bswap32(dword[a1+2]) >> 8`, call 57E250,
///   return v5; anything else -> 0.
/// Handler results are returned (ebx = result); 0x4A returns the decoded v5.
pub fn r617fi_56dc70(
    first: u8,
    second: u8,
    payload: u32,
    mut call: impl FnMut(R617fi56dc70Call) -> u32,
) -> u32 {
    if second != 0xFB && second != 0x32 {
        return 0;
    }
    match first & 0xFE {
        0x10 => call(R617fi56dc70Call::E3E4),
        0x18 => call(R617fi56dc70Call::E8B0),
        0x30 | 0x32 | 0x34 => call(R617fi56dc70Call::CE90),
        0x46 => call(R617fi56dc70Call::E9C0),
        0x4A => {
            let v5 = payload.swap_bytes() >> 8;
            call(R617fi56dc70Call::E250);
            v5
        }
        _ => 0,
    }
}

// ===========================================================================
// 0x00473A00 -- 188 B: car file-name builder with recursive lookup fallback.
// ===========================================================================

pub trait R617fi473a00Env {
    fn init_473990(&mut self, flag: u32, out: &mut Vec<u8>);
    fn after_4a0540(&mut self, out: &mut Vec<u8>);
    fn lookup_471ab0(&mut self, out: &[u8]) -> Option<Vec<u8>>;
    fn traffic_471bf0(&mut self) -> Option<Vec<u8>>;
    fn stricmp_eq_547580(&mut self, a: &[u8], b: &[u8]) -> bool;
}

/// `sub_473A00` @ 0x00473A00 (eax=a1).
///
/// `dword_68A5BC = (a1 == 0)`; `sub_473990(flag, byte_68A4B8)` writes
/// `"%sCars"` when flag=1 (`"SaveData\\Cars\\"` in dumps) or `"%s"` otherwise.
/// Then `sub_4A0540(buf)`, `v10 = sub_471AB0(buf)`; when
/// `stricmp(v10, "traffic") == 0` it is replaced by `sub_471BF0()`.  If v10 is
/// null: flag != 0 -> null, else recursively call itself (the recursive result
/// is the same global buffer, so the append copies the buffer onto its own end).
/// Otherwise the string is appended at `buf + strlen(buf)` and the buffer
/// pointer is returned.
///
/// Returns true when the original returns the buffer pointer.
pub fn r617fi_473a00(
    a1: u32,
    out: &mut Vec<u8>,
    flag_68a5bc: &mut u32,
    env: &mut dyn R617fi473a00Env,
) -> bool {
    *flag_68a5bc = if a1 == 0 { 1 } else { 0 };
    env.init_473990(*flag_68a5bc, out);
    env.after_4a0540(out);
    let mut v10 = env.lookup_471ab0(out);
    if let Some(v) = v10.as_ref() {
        if env.stricmp_eq_547580(v, R617FI_473A00_TRAFFIC) {
            v10 = env.traffic_471bf0();
        }
    }
    if v10.is_none() {
        if *flag_68a5bc != 0 {
            return false;
        }
        if !r617fi_473a00(a1, out, flag_68a5bc, env) {
            return false;
        }
        let cur = out.clone();
        r617fi_append_cstr(out, &cur);
        return true;
    }
    r617fi_append_cstr(out, v10.as_ref().unwrap());
    true
}

// ===========================================================================
// 0x00404680 -- 192 B: 6.5 s cooldown gate then sub_409600(a2, 24).
// ===========================================================================

/// `sub_404680` @ 0x00404680 (eax=a1, ecx=a2).
///
/// `v3 = dword[a1+0x5B4]`; if `v3 != 0`, `dword[a1+0x5B0] != 0` and
/// `f32[dword[a1+0x5B0] + 0x824] > dbl_59111F` (dump 6.5):
///   count = dword[v3+0x3C]; if count > 1:
///     `dword_853B5C - dword[v3+4] > 1280*(count-1)`
///   else `dword_853B5C - dword[v3+4] > 640`.
/// When true: `sub_409600(a2, 24)`.
pub fn r617fi_404680(
    a2: u32,
    q_5b4: u32,
    r_5b0: u32,
    q_count_3c: i32,
    q_time_4: u32,
    r_824_bits: u32,
    g_853b5c: u32,
    g_dbl_59111f: f64,
    mut call_409600: impl FnMut(u32, u32),
) -> bool {
    let mut v2 = false;
    if q_5b4 != 0 && r_5b0 != 0 && f32::from_bits(r_824_bits) as f64 > g_dbl_59111f {
        let elapsed = (g_853b5c as i32).wrapping_sub(q_time_4 as i32);
        if q_count_3c > 1 {
            v2 = elapsed > 1280i32.wrapping_mul(q_count_3c - 1);
        } else {
            v2 = elapsed > 640;
        }
    }
    if v2 {
        call_409600(a2, 24);
    }
    v2
}

// ===========================================================================
// 0x00492020 -- 196 B: clear flag bit 2 of matching table entries.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R617fi492020Entry {
    pub id: u32,
    pub flags: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R617fi492020Filter {
    pub id: u32,
    pub callback: u32,
}

/// `sub_492020` @ 0x00492020 (eax=a1).
///
/// `i = dword[a1+0x16] >> 16` (arithmetic).  Loop: `result = 35*i`; stop when
/// `dword_68DB34[70*i] == 0` (stride 280 bytes).  For each non-empty entry,
/// scan `dword_5B64B4[3*j]` (12-byte filters) until id == 0; on id match:
/// if `dword_5B64BC[3*j] != 0` then `byte[entry+8] &= ~4`, and break.
pub fn r617fi_492020(
    start: i32,
    entries: &mut [R617fi492020Entry],
    filters: &[R617fi492020Filter],
) -> i32 {
    let mut i = start;
    loop {
        let result = i.wrapping_mul(35);
        let idx = i as usize;
        if idx >= entries.len() || entries[idx].id == 0 {
            return result;
        }
        let e = &mut entries[idx];
        for f in filters {
            if f.id == 0 {
                break;
            }
            if f.id == e.id {
                if f.callback != 0 {
                    e.flags &= !4;
                }
                break;
            }
        }
        i = i.wrapping_add(1);
    }
}

// ===========================================================================
// 0x0054F1C0 -- 197 B: window resize wrapper + cached client rect globals.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct R617fiRect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct R617fi54f1c0Globals {
    pub dword_9ed664: i32,
    pub dword_9edab8: i32,
    pub dword_9edabc: i32,
    pub dword_9ed668: i32,
}

/// `sub_54F1C0` @ 0x0054F1C0 (eax=left, edx=top, ecx=width, ebx=height).
///
/// Rect = (left, top, left+width, top+height); style = GetWindowLongA(hWnd,
/// -16); AdjustWindowRect(&Rect, style, false); SetWindowPos(hWnd, 0,
/// Rect.left, Rect.top, Rect.right-Rect.left, Rect.bottom-Rect.top, 0x14);
/// GetClientRect(hWnd, &Rect); ClientToScreen(hWnd, &Rect.left);
/// ClientToScreen(hWnd, &Rect.right); dword_9ED664 = right-left;
/// dword_9EDAB8 = left; dword_9EDABC = top; dword_9ED668 = bottom-top;
/// returns bottom-top.  Dump globals are 640x480 at (0,0) in 7/7 dumps.
pub fn r617fi_54f1c0(
    left: i32,
    top: i32,
    width: i32,
    height: i32,
    hwnd: u32,
    globals: &mut R617fi54f1c0Globals,
    mut get_window_long: impl FnMut(u32, i32) -> u32,
    mut adjust_window_rect: impl FnMut(&mut R617fiRect, u32, bool),
    mut set_window_pos: impl FnMut(u32, u32, i32, i32, i32, i32, u32),
    mut get_client_rect: impl FnMut(u32, &mut R617fiRect),
    mut client_to_screen: impl FnMut(u32, &mut [i32; 2]),
) -> i32 {
    let mut rect = R617fiRect {
        left,
        top,
        right: left.wrapping_add(width),
        bottom: top.wrapping_add(height),
    };
    let style = get_window_long(hwnd, -16);
    adjust_window_rect(&mut rect, style, false);
    set_window_pos(
        hwnd,
        0,
        rect.left,
        rect.top,
        rect.right.wrapping_sub(rect.left),
        rect.bottom.wrapping_sub(rect.top),
        0x14,
    );
    get_client_rect(hwnd, &mut rect);
    let mut p1 = [rect.left, rect.top];
    client_to_screen(hwnd, &mut p1);
    let mut p2 = [rect.right, rect.bottom];
    client_to_screen(hwnd, &mut p2);
    globals.dword_9ed664 = p2[0].wrapping_sub(p1[0]);
    globals.dword_9edab8 = p1[0];
    globals.dword_9edabc = p1[1];
    globals.dword_9ed668 = p2[1].wrapping_sub(p1[1]);
    globals.dword_9ed668
}

// ===========================================================================
// 0x00450800 -- 198 B: call 4500D0 then fclose and zero seven file handles.
// ===========================================================================

/// `sub_450800` @ 0x00450800 (thiscall `this` in ecx).
///
/// Calls `sub_4500D0(this)`, then for each of the seven globals
/// `dword_679650..dword_679668`: if nonzero call `fclose_` (0x5462D0) and
/// store 0.  Returns 1.  All seven dump slots are nonzero in 7/7 dumps.
pub fn r617fi_450800(
    this: u32,
    slots: &mut [u32; 7],
    mut call_4500d0: impl FnMut(u32),
    mut call_fclose: impl FnMut(u32),
) -> u32 {
    call_4500d0(this);
    for s in slots.iter_mut() {
        if *s != 0 {
            call_fclose(*s);
            *s = 0;
        }
    }
    1
}

// ===========================================================================
// 0x00465FC0 -- 198 B: init sequence then set/clear 0x81 on five object flags.
// ===========================================================================

/// `sub_465FC0` @ 0x00465FC0 (eax=a1).
///
/// Calls 477320; 4510F0(0, &dword_7C4CDC, &buf, 0); 465DD0; 4661C0; then
/// `r = 472B20(&buf[8])`.  If `r != 0 && dword[buf+0x0C] != 3` then for each
/// of the five objects at dword_5B29E4/5B2A00/5B2A1C/5B2A38/5B2A54:
/// `byte[obj+8] &= 0x7E`; else `byte[obj+8] |= 0x81`.  Calls 5057A0, returns 0.
pub fn r617fi_465fc0(
    a1: u32,
    flags: &mut [u8; 5],
    mut call_477320: impl FnMut(),
    mut call_4510f0: impl FnMut(u32, u32, &mut [u8; 0xB4]) -> u32,
    mut call_465dd0: impl FnMut(),
    mut call_4661c0: impl FnMut(),
    mut call_472b20: impl FnMut(&mut [u8]) -> u32,
    mut call_5057a0: impl FnMut(),
) -> u32 {
    call_477320();
    let mut buf = [0u8; 0xB4];
    call_4510f0(0, 0x7C4CDC, &mut buf);
    call_465dd0();
    call_4661c0();
    let r = call_472b20(&mut buf[8..]);
    let field = u32::from_le_bytes([buf[12], buf[13], buf[14], buf[15]]);
    if r != 0 && field != 3 {
        for f in flags.iter_mut() {
            *f &= 0x7E;
        }
    } else {
        for f in flags.iter_mut() {
            *f |= 0x81;
        }
    }
    call_5057a0();
    let _ = a1;
    0
}

// ===========================================================================
// 0x00491BE0 -- 198 B: tick update + callback + flag set for table entries.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct R617fi491be0Entry {
    pub id: u32,
    pub flags: u8,
    pub w20: u16,
    pub w22: u16,
    pub tick: u32,
    pub callback: u32,
}

/// `sub_491BE0` @ 0x00491BE0 (eax=a1, edx=a2).
///
/// `i = word[a1+0x18]` (sign-extended).  Loop: `result = 35*i`; stop when
/// `dword_68DB34[70*i] == 0`.  For each entry: `tick(+0x30) = (GetTickCount()
/// << 6) / 1000`; if callback(+0x34) != 0: call it; if `word[+0x20] != 0 &&
/// dword_729288 == 0` or `word[+0x22] != 0 && dword_729288 != 0`:
/// `byte[+8] |= 0x81`.
pub fn r617fi_491be0(
    start_i: i16,
    a1: u32,
    a2: u32,
    entries: &mut [R617fi491be0Entry],
    g_729288: u32,
    mut get_tick: impl FnMut() -> u32,
    mut call_cb: impl FnMut(u32, u32, u32),
) -> i32 {
    let mut i = start_i;
    loop {
        let result = 35 * i as i32;
        let idx = i as usize;
        if idx >= entries.len() {
            return result;
        }
        let e = &mut entries[idx];
        if e.id == 0 {
            return result;
        }
        let t = get_tick();
        e.tick = t.wrapping_shl(6) / 1000;
        if e.callback != 0 {
            call_cb(e.callback, a1, a2);
            if e.w20 != 0 && g_729288 == 0 {
                e.flags |= 0x81;
            }
            if e.w22 != 0 && g_729288 != 0 {
                e.flags |= 0x81;
            }
        }
        i = i.wrapping_add(1);
    }
}

// ===========================================================================
// Tests
// ===========================================================================

mod tests {
    use super::*;

    fn r617fi_fnv64(data: &[u8]) -> u64 {
        let mut h = 0xCBF2_9CE4_8422_2325u64;
        for &b in data {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    fn r617fi_u32_at(code: &[u8], off: usize) -> u32 {
        u32::from_le_bytes([code[off], code[off + 1], code[off + 2], code[off + 3]])
    }

    fn r617fi_pairfinal_entries() -> Vec<R617fi492020Entry> {
        (0..R617FI_ENTRY_PAIRFINAL_ID.len())
            .map(|i| R617fi492020Entry {
                id: R617FI_ENTRY_PAIRFINAL_ID[i],
                flags: R617FI_ENTRY_PAIRFINAL_FLAGS[i],
            })
            .collect()
    }

    fn r617fi_dialog_entries() -> Vec<R617fi492020Entry> {
        (0..R617FI_ENTRY_DIALOG_ID.len())
            .map(|i| R617fi492020Entry {
                id: R617FI_ENTRY_DIALOG_ID[i],
                flags: R617FI_ENTRY_DIALOG_FLAGS[i],
            })
            .collect()
    }

    fn r617fi_filters() -> Vec<R617fi492020Filter> {
        (0..R617FI_FILTER_ID.len())
            .map(|i| R617fi492020Filter {
                id: R617FI_FILTER_ID[i],
                callback: R617FI_FILTER_CB[i],
            })
            .collect()
    }

    fn r617fi_491be0_pairfinal() -> Vec<R617fi491be0Entry> {
        (0..R617FI_ENTRY_PAIRFINAL_ID.len())
            .map(|i| R617fi491be0Entry {
                id: R617FI_ENTRY_PAIRFINAL_ID[i],
                flags: R617FI_ENTRY_PAIRFINAL_FLAGS[i],
                w20: R617FI_ENTRY_PAIRFINAL_W20[i],
                w22: R617FI_ENTRY_PAIRFINAL_W22[i],
                tick: R617FI_ENTRY_PAIRFINAL_TICK[i],
                callback: R617FI_ENTRY_PAIRFINAL_CB[i],
            })
            .collect()
    }

    fn r617fi_491be0_dialog() -> Vec<R617fi491be0Entry> {
        (0..R617FI_ENTRY_DIALOG_ID.len())
            .map(|i| R617fi491be0Entry {
                id: R617FI_ENTRY_DIALOG_ID[i],
                flags: R617FI_ENTRY_DIALOG_FLAGS[i],
                w20: R617FI_ENTRY_DIALOG_W20[i],
                w22: R617FI_ENTRY_DIALOG_W22[i],
                tick: R617FI_ENTRY_DIALOG_TICK[i],
                callback: R617FI_ENTRY_DIALOG_CB[i],
            })
            .collect()
    }

    #[test]
    fn r617fi_dump_code_table_matches_7_of_7_shapes() {
        assert_eq!(R617FI_NAMES.len(), 14);
        assert_eq!(R617FI_EAS.len(), 14);
        assert_eq!(R617FI_SIZES.len(), 14);
        assert_eq!(R617FI_CODE_SHA256.len(), 14);
        assert_eq!(R617FI_CODE_FNV64.len(), 14);
        assert_eq!(R617FI_CODE.len(), 14);
        assert_eq!(R617FI_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R617FI_CODE[i].len(),
                R617FI_SIZES[i] as usize,
                "{}",
                R617FI_NAMES[i]
            );
            assert_eq!(
                r617fi_fnv64(R617FI_CODE[i]),
                R617FI_CODE_FNV64[i],
                "{}",
                R617FI_NAMES[i]
            );
            assert_eq!(R617FI_CODE_SHA256[i].len(), 64);
            for &(off, target) in R617FI_DIRECT_CALLS[i] {
                assert_eq!(
                    r617fi_call_target(R617FI_CODE[i], R617FI_EAS[i], off as usize),
                    Some(target),
                    "{} call +{:#x}",
                    R617FI_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 38);
        assert_eq!(R617FI_EAS[0], 0x0047_C720);
        assert_eq!(R617FI_EAS[13], 0x0049_1BE0);
        assert_eq!(R617FI_SIZES[0], 182);
        assert_eq!(R617FI_SIZES[13], 198);

        // Immediates pinned in the dumped bodies.
        assert_eq!(r617fi_u32_at(R617FI_CODE[0], 0x0E), 0x0068_C590);
        assert_eq!(r617fi_u32_at(R617FI_CODE[1], 0x19), 0x0082_5D6C);
        assert_eq!(r617fi_u32_at(R617FI_CODE[1], 0x45), 0x004B_C864);
        assert_eq!(r617fi_u32_at(R617FI_CODE[2], 0x4E), 0x0045_2F80);
        assert_eq!(r617fi_u32_at(R617FI_CODE[3], 0x0F), 0x0072_66C8);
        assert_eq!(r617fi_u32_at(R617FI_CODE[4], 0x24), 0x0064_F1A4);
        assert_eq!(r617fi_u32_at(R617FI_CODE[4], 0x75), 0x4130_0000);
        assert_eq!(r617fi_u32_at(R617FI_CODE[5], 0x10), 0x008B_0E78);
        assert_eq!(r617fi_u32_at(R617FI_CODE[5], 0x40), 0x005A_9912);
        assert_eq!(r617fi_u32_at(R617FI_CODE[5], 0x8C), 0x005A_991C);
        assert_eq!(R617FI_CODE[6][0x09..0x0C], [0x80, 0xFC, 0xFB]);
        assert_eq!(R617FI_CODE[6][0x51..0x53], [0x3C, 0x4A]);
        assert_eq!(r617fi_u32_at(R617FI_CODE[7], 0x1D), 0x0068_A4B8);
        assert_eq!(r617fi_u32_at(R617FI_CODE[7], 0x4C), 0x0059_44F6);
        assert_eq!(r617fi_u32_at(R617FI_CODE[8], 0x47), 0x0059_111F);
        assert_eq!(r617fi_u32_at(R617FI_CODE[8], 0x5A), 0x0085_3B5C);
        assert_eq!(r617fi_u32_at(R617FI_CODE[8], 0x65), 0x0000_0280);
        assert_eq!(r617fi_u32_at(R617FI_CODE[9], 0x67), 0x0068_DB34);
        assert_eq!(r617fi_u32_at(R617FI_CODE[9], 0x28), 0x005B_64B4);
        assert_eq!(R617FI_CODE[9][0xB0..0xB4], [0x80, 0x60, 0x08, 0xFB]);
        assert_eq!(r617fi_u32_at(R617FI_CODE[10], 0x19), 0x009E_DAA8);
        assert_eq!(r617fi_u32_at(R617FI_CODE[11], 0x0F), 0x0067_9650);
        assert_eq!(r617fi_u32_at(R617FI_CODE[11], 0xA3), 0x0067_9668);
        assert_eq!(r617fi_u32_at(R617FI_CODE[12], 0x1E), 0x007C_4CDC);
        assert_eq!(r617fi_u32_at(R617FI_CODE[12], 0x4D), 0x005B_29E4);
        assert_eq!(R617FI_CODE[12][0x51..0x55], [0x80, 0x48, 0x08, 0x81]);
        assert_eq!(r617fi_u32_at(R617FI_CODE[13], 0x6A), 0x0068_DB34);
        assert_eq!(R617FI_CODE[13][0x1F..0x22], [0xFF, 0x52, 0x34]);
        assert_eq!(R617FI_CODE[13][0x38..0x3C], [0x80, 0x48, 0x08, 0x81]);
        assert_eq!(r617fi_u32_at(R617FI_CODE[13], 0x98), 0x0000_03E8);
    }

    #[test]
    fn r617fi_47c720_builds_modem_suffix_with_30_byte_table() {
        // sub_530080(0x21d) -> "Modem" (offset 0x53C0 in the string table) 7/7.
        assert_eq!(R617FI_47C720_TBL[0], 0x05BA_1A20);
        assert_eq!(R617FI_47C720_TBL[6], 0x0319_1A20);
        let mut out = [0u8; 512];
        let n = r617fi_47c720(b"Modem\0", b": \0", &[0u8; 30], &mut out);
        assert_eq!(n, 7);
        assert_eq!(&out[..8], b"Modem: \0");
        assert_eq!(out[0x1D], 0);
        assert_eq!(out[30], 0);

        // strncat count = 30 - strlen - 1 = 25: 4 + 25 chars, NUL at index 29.
        let mut out2 = [0u8; 512];
        let table = b"abcdefghijklmnopqrstuvwxyz0123";
        let n2 = r617fi_47c720(b"AB\0", b": \0", table, &mut out2);
        assert_eq!(n2, 29);
        assert_eq!(&out2[..29], b"AB: abcdefghijklmnopqrstuvwxy");
        assert_eq!(out2[29], 0);
        assert_eq!(out2[30], 0);
    }

    #[test]
    fn r617fi_4bc880_dispatches_on_word5e_and_global_729284() {
        // Dump jump table: only entry 2 differs from 0x4BC8FD.
        assert_eq!(R617FI_4BC880_JT[2], 0x004B_C8C9);
        for (v, &t) in R617FI_4BC880_JT.iter().enumerate() {
            assert_eq!(r617fi_4bc880_branch(v as u16), t == 0x004B_C8C9, "w5e={v}");
        }
        assert!(!r617fi_4bc880_branch(6));
        assert!(!r617fi_4bc880_branch(48513));
        assert!(r617fi_4bc880_branch(2));
        assert_eq!(R617FI_825D6C, [0; 7]);

        // Live player dumps: w5e 48513/0/15561/15645 all take the other branch.
        for i in 0..4 {
            let mut b8 = R617FI_LIVE_B8[i];
            let mut calls = Vec::new();
            let ret = r617fi_4bc880(
                0x0066_6964,
                0,
                R617FI_LIVE_W5E[i],
                R617FI_825D6C[0],
                R617FI_LIVE_B24[i],
                &mut b8,
                R617FI_729284[i],
                |k, a1, a2| {
                    calls.push((k, a1, a2));
                    0x1234 + calls.len() as u32
                },
            );
            assert!(!r617fi_4bc880_branch(R617FI_LIVE_W5E[i]));
            let expect = if R617FI_729284[i] != 0 {
                R617fi4bc880Call::HiOther
            } else {
                R617fi4bc880Call::LoOther
            };
            assert_eq!(calls, vec![(expect, 0x0066_6964, 0)]);
            assert_eq!(ret, 0x1235);
            assert_eq!(b8, R617FI_LIVE_B8[i]); // 825D6C == 0 -> untouched
        }

        // a2 != 0 adds the pre-call; w5e == 2 selects the "2" handlers.
        let mut b8 = 0u8;
        let mut calls = Vec::new();
        r617fi_4bc880(0x10, 0x20, 2, 0, 0x63, &mut b8, 1, |k, a1, a2| {
            calls.push((k, a1, a2));
            7
        });
        assert_eq!(
            calls,
            vec![
                (R617fi4bc880Call::Pre2, 0x10, 0x20),
                (R617fi4bc880Call::Hi2, 0x10, 0x20)
            ]
        );
        assert_eq!(b8, 0);

        // 825D6C != 0 and byte[a1+0x24] bit0 clear -> byte[a1+8] |= 1.
        let mut b8 = 0x40u8;
        r617fi_4bc880(0x10, 0, 0, 1, 0x62, &mut b8, 0, |_, _, _| 0);
        assert_eq!(b8, 0x41);
        let mut b8 = 0x40u8;
        r617fi_4bc880(0x10, 0, 0, 1, 0x63, &mut b8, 0, |_, _, _| 0);
        assert_eq!(b8, 0x40);
    }

    #[test]
    fn r617fi_452fd0_sorts_pairs_and_finds_group() {
        // Dump filter table pairs (id, callback pointer) from 0x5B64B4.
        let pairs: [[u32; 2]; 8] = [
            [3, 0x5B50_10],
            [4, 0x5B50_6C],
            [5, 0x5B50_E0],
            [6, 0x5B51_CC],
            [0x16, 0x5B52_54],
            [0x1E, 0x5B52_DC],
            [0x1F, 0x5B53_60],
            [0x1A, 0x5B54_A4],
        ];
        assert_eq!(pairs[0], [R617FI_FILTER_ID[0], R617FI_FILTER_CB[0]]);
        let mut out = 0u32;
        let mut reversed = pairs;
        reversed.reverse();
        let ret = r617fi_452fd0(
            1,
            2,
            0x5B51_CC,
            |a1, a2, count, buf| {
                assert_eq!((a1, a2), (1, 2));
                *buf = reversed;
                *count = 7;
                1
            },
            &mut out,
        );
        assert_eq!(ret, 1);
        assert_eq!(out, 4); // descending: 1F,1E,1A,16,6,5,4,3 -> key 6 starts at 4

        // Equal-key group: sorted (5,..),(4,x),(4,y); value y is group 1.
        let mut out = 0u32;
        let ret = r617fi_452fd0(
            0,
            0,
            0x5B50_6C,
            |_, _, count, buf| {
                buf[0] = [4, 0x5B50_10];
                buf[1] = [5, 0x5B50_E0];
                buf[2] = [4, 0x5B50_6C];
                *count = 2;
                1
            },
            &mut out,
        );
        assert_eq!(ret, 1);
        assert_eq!(out, 1);

        // fill failure -> 0, out remains -1.
        let mut out = 0u32;
        let ret = r617fi_452fd0(0, 0, 1, |_, _, _, _| 0, &mut out);
        assert_eq!(ret, 0);
        assert_eq!(out, u32::MAX);

        // no value match -> 0, out remains -1.
        let mut out = 0u32;
        let ret = r617fi_452fd0(
            0,
            0,
            0xDEAD,
            |_, _, count, buf| {
                buf[0] = [1, 2];
                *count = 0;
                1
            },
            &mut out,
        );
        assert_eq!(ret, 0);
        assert_eq!(out, u32::MAX);
    }

    #[test]
    fn r617fi_47f4a0_maps_dump_globals_zero() {
        assert_eq!(R617FI_47F4A0_G, [0u32; 8]);
        assert_eq!(r617fi_47f4a0(0, &R617FI_47F4A0_G), 0);
        assert_eq!(r617fi_47f4a0(1, &R617FI_47F4A0_G), 0);
        assert_eq!(r617fi_47f4a0(0x1234_5678, &R617FI_47F4A0_G), 0);
        let g = [10u32, 20, 30, 40, 50, 60, 70, 80];
        assert_eq!(r617fi_47f4a0(10, &g), 0);
        for i in 1..8 {
            assert_eq!(r617fi_47f4a0(10 * (i as u32 + 1), &g), i as u32);
        }
        assert_eq!(r617fi_47f4a0(11, &g), 0);
        assert_eq!(r617fi_47f4a0(0, &g), 0);
    }

    #[test]
    fn r617fi_410450_dump_players_set_11f_and_flip_bits() {
        assert_eq!(f32::from_bits(0x4130_0000), 11.0f32);
        for i in 0..4 {
            let mut st = R617fi410450State {
                idx_f8: R617FI_410450_IDX[i],
                f44: 1,
                f48: 1,
                c5c4: R617FI_410450_C5C4[i],
                b5a9: R617FI_410450_B5A9[i],
                d804: R617FI_410450_D804[i],
                b807: R617FI_410450_B807[i],
                d554: R617FI_410450_D554[i],
            };
            let ret = r617fi_410450(0x0066_6964, &mut st, R617FI_7C4CF0[i]);
            assert_eq!(ret, 0x0066_6964);
            // 6-1=5 != c5c4, 1+7=8 != c5c4, b5a9&1=0 -> 11.0f32.
            assert_eq!(st.d804, 0x4130_0000);
            assert_eq!(st.b807, 0x42); // 7C4CF0=0 and d554=0 -> no xor
        }
        // c5c4 == 6-1 (5) and c5c4 == 1+7 (8) hit -> 0.0f32; b5a9 bit0 too.
        for &c5c4 in &[5i32, 8] {
            let mut st = R617fi410450State {
                idx_f8: 0,
                f44: 1,
                f48: 1,
                c5c4,
                b5a9: 0,
                d804: 0x1111_1111,
                b807: 0,
                d554: 0,
            };
            r617fi_410450(1, &mut st, 0);
            assert_eq!(st.d804, 0);
        }
        let mut st = R617fi410450State {
            idx_f8: 0,
            f44: 1,
            f48: 1,
            c5c4: 6,
            b5a9: 1,
            d804: 0,
            b807: 0x42,
            d554: 0,
        };
        r617fi_410450(1, &mut st, 1); // 7C4CF0 != 0 -> xor 0x80
        assert_eq!(st.d804, 0);
        assert_eq!(st.b807, 0xC2);
        st.d554 = 1;
        r617fi_410450(1, &mut st, 1); // both xor -> twice = unchanged
        assert_eq!(st.b807, 0xC2);
        st.d554 = 1;
        r617fi_410450(1, &mut st, 0); // only d554 -> xor 0x80
        assert_eq!(st.b807, 0x42);
    }

    #[test]
    fn r617fi_53d900_rebuilds_savedata_carspecs_player2_spc() {
        assert_eq!(R617FI_53D900_PREFIX, b"SaveData\\");
        assert_eq!(R617FI_53D900_MID, b"carspecs\\");
        assert_eq!(R617FI_53D900_SUFFIX, b".spc");
        let mut out = Vec::new();
        let n = r617fi_53d900(
            b"player2",
            R617FI_53D900_PREFIX,
            R617FI_53D900_MID,
            R617FI_53D900_SUFFIX,
            &mut out,
        );
        assert_eq!(n, R617FI_53D900_DST.len());
        assert_eq!(&out[..n], R617FI_53D900_DST);
        assert_eq!(out[n], 0);
        let mut out = Vec::new();
        r617fi_53d900(
            b"player1",
            R617FI_53D900_PREFIX,
            R617FI_53D900_MID,
            R617FI_53D900_SUFFIX,
            &mut out,
        );
        assert_eq!(&out[..], b"SaveData\\carspecs\\player1.spc\0");
    }

    #[test]
    fn r617fi_56dc70_opcode_dispatch() {
        // Dump buffer 0x5ACBC = 19 FB 79 10 01 00 00 00 (identical 7/7).
        assert_eq!(R617FI_56DC70_BUF_A, [0x19, 0xFB, 0x79, 0x10, 0x01, 0, 0, 0]);
        assert_eq!(R617FI_56DC70_BUF_C, [0x31, 0xFB, 0x02, 0x20, 0, 0, 0, 0]);
        let mut seen = Vec::new();
        let ret = r617fi_56dc70(R617FI_56DC70_BUF_A[0], R617FI_56DC70_BUF_A[1], 0, |k| {
            seen.push(k);
            77
        });
        assert_eq!(seen, vec![R617fi56dc70Call::E8B0]);
        assert_eq!(ret, 77);
        let mut seen = Vec::new();
        r617fi_56dc70(R617FI_56DC70_BUF_C[0], R617FI_56DC70_BUF_C[1], 0, |k| {
            seen.push(k);
            1
        });
        assert_eq!(seen, vec![R617fi56dc70Call::CE90]);

        for (op, expect) in [
            (0x10u8, Some(R617fi56dc70Call::E3E4)),
            (0x18, Some(R617fi56dc70Call::E8B0)),
            (0x30, Some(R617fi56dc70Call::CE90)),
            (0x32, Some(R617fi56dc70Call::CE90)),
            (0x34, Some(R617fi56dc70Call::CE90)),
            (0x46, Some(R617fi56dc70Call::E9C0)),
            (0x4A, Some(R617fi56dc70Call::E250)),
            (0x36, None),
            (0x48, None),
            (0x4C, None),
            (0x00, None),
            (0x12, None),
        ] {
            for second in [0xFBu8, 0x32] {
                let mut got = None;
                let ret = r617fi_56dc70(op, second, 0, |k| {
                    got = Some(k);
                    0x99
                });
                assert_eq!(got, expect, "op={op:#x} second={second:#x}");
                if expect.is_some() && op != 0x4A {
                    assert_eq!(ret, 0x99);
                }
            }
        }
        // byte0 is masked with 0xFE.
        for odd in [0x11u8, 0x19, 0x31, 0x33, 0x35, 0x47] {
            let mut got = None;
            r617fi_56dc70(odd, 0xFB, 0, |k| {
                got = Some(k);
                0
            });
            assert!(got.is_some(), "odd op {odd:#x}");
        }
        // Gate rejects byte1 other than 0xFB/0x32.
        for second in [0u8, 0xFA, 0x33, 0xFF] {
            let mut called = false;
            let ret = r617fi_56dc70(0x18, second, 0, |_| {
                called = true;
                5
            });
            assert!(!called);
            assert_eq!(ret, 0);
        }
        // 0x4A: v5 = bswap32(dword[a1+2]) >> 8, then 57E250 is called.
        let payload = u32::from_le_bytes([0x44, 0x33, 0x22, 0x11]);
        assert_eq!(payload, 0x1122_3344);
        let mut got = None;
        let ret = r617fi_56dc70(0x4A, 0xFB, payload, |k| {
            got = Some(k);
            0xDEAD_BEEF
        });
        assert_eq!(got, Some(R617fi56dc70Call::E250));
        assert_eq!(ret, 0x0044_3322);
    }

    struct R617fi473a00TestEnv {
        log: Vec<&'static str>,
        lookup: Vec<Option<&'static [u8]>>,
        traffic: Option<&'static [u8]>,
        dump_init: bool,
    }

    impl R617fi473a00Env for R617fi473a00TestEnv {
        fn init_473990(&mut self, flag: u32, out: &mut Vec<u8>) {
            self.log.push("473990");
            out.clear();
            if self.dump_init && flag == 1 {
                out.extend_from_slice(b"SaveData\\Cars\\\0");
            } else {
                out.extend_from_slice(b"SaveData\\\0");
            }
        }
        fn after_4a0540(&mut self, _out: &mut Vec<u8>) {
            self.log.push("4a0540");
        }
        fn lookup_471ab0(&mut self, _out: &[u8]) -> Option<Vec<u8>> {
            self.log.push("471ab0");
            self.lookup.remove(0).map(|s| s.to_vec())
        }
        fn traffic_471bf0(&mut self) -> Option<Vec<u8>> {
            self.log.push("471bf0");
            self.traffic.map(|s| s.to_vec())
        }
        fn stricmp_eq_547580(&mut self, a: &[u8], b: &[u8]) -> bool {
            self.log.push("547580");
            a == b
        }
    }

    #[test]
    fn r617fi_473a00_dump_prefix_and_recursive_append() {
        // Dump state: dword_68A5BC = 1 (a1 == 0) and 0x68A4B8 = "SaveData\\Cars\\".
        let mut out = b"SaveData\\Cars\\\0".to_vec();
        let mut flag = 0u32;
        let mut env = R617fi473a00TestEnv {
            log: Vec::new(),
            lookup: vec![None],
            traffic: None,
            dump_init: true,
        };
        let ok = r617fi_473a00(0, &mut out, &mut flag, &mut env);
        assert!(!ok);
        assert_eq!(flag, 1);
        assert_eq!(&out[..], b"SaveData\\Cars\\\0");
        assert_eq!(env.log, vec!["473990", "4a0540", "471ab0"]);

        // Non-null lookup with "traffic" -> replaced by sub_471BF0 result.
        let mut out = Vec::new();
        let mut flag = 0u32;
        let mut env = R617fi473a00TestEnv {
            log: Vec::new(),
            lookup: vec![Some(b"traffic")],
            traffic: Some(b"fedata.P91"),
            dump_init: false,
        };
        let ok = r617fi_473a00(5, &mut out, &mut flag, &mut env);
        assert!(ok);
        assert_eq!(flag, 0);
        assert_eq!(&out[..], b"SaveData\\fedata.P91\0");
        assert_eq!(
            env.log,
            vec!["473990", "4a0540", "471ab0", "547580", "471bf0"]
        );

        // Lookup null with a1 != 0: recurse; the returned global buffer is
        // copied at its own end, so the string doubles (dump code path).
        let mut out = Vec::new();
        let mut flag = 0u32;
        let mut env = R617fi473a00TestEnv {
            log: Vec::new(),
            lookup: vec![None, Some(b"P91")],
            traffic: None,
            dump_init: false,
        };
        let ok = r617fi_473a00(5, &mut out, &mut flag, &mut env);
        assert!(ok);
        assert_eq!(&out[..], b"SaveData\\P91SaveData\\P91\0");
        assert_eq!(
            env.log,
            vec!["473990", "4a0540", "471ab0", "473990", "4a0540", "471ab0", "547580"]
        );
    }

    #[test]
    fn r617fi_404680_threshold_over_dump_timers() {
        let dbl = f64::from_bits(0x401A_0000_0000_0000);
        assert_eq!(dbl, 6.5);
        // Live players all have dword[a1+0x5B0] == 0 -> short-circuit false.
        assert_eq!(R617FI_404680_5B0, [0u32; 4]);
        for i in 0..4 {
            let mut called = false;
            let hit = r617fi_404680(
                0xABCD,
                R617FI_404680_5B4[i],
                R617FI_404680_5B0[i],
                R617FI_404680_Q3C[i],
                R617FI_404680_Q4[i],
                0x40E0_0000, // 7.0f32
                R617FI_853B5C[i],
                dbl,
                |_, _| called = true,
            );
            assert!(!hit);
            assert!(!called);
        }
        assert_eq!(f32::from_bits(0x40E0_0000), 7.0f32);
        // Synthetic non-zero 5B0 pointer, r+0x824 = 7.0f32 > 6.5, count=1:
        // threshold is dword_853B5C > 640 -> only the 669 and 674 dumps pass.
        let expect = [false, false, false, true, true, false, false];
        for i in 0..7 {
            let mut args = None;
            let hit = r617fi_404680(
                0xABCD,
                R617FI_404680_5B4[0],
                0x5CB0_00,
                1,
                0,
                0x40E0_0000,
                R617FI_853B5C[i],
                dbl,
                |a2, n| args = Some((a2, n)),
            );
            assert_eq!(hit, expect[i], "dump {i}");
            assert_eq!(args.is_some(), expect[i]);
            if expect[i] {
                assert_eq!(args, Some((0xABCD, 24)));
            }
        }
        // Boundary values and count > 1 threshold 1280*(count-1).
        let mut hit = r617fi_404680(0, 1, 1, 1, 0, 0x40E0_0000, 640, dbl, |_, _| {});
        assert!(!hit);
        hit = r617fi_404680(0, 1, 1, 1, 0, 0x40E0_0000, 641, dbl, |_, _| {});
        assert!(hit);
        hit = r617fi_404680(0, 1, 1, 2, 0, 0x40E0_0000, 1280, dbl, |_, _| {});
        assert!(!hit);
        hit = r617fi_404680(0, 1, 1, 2, 0, 0x40E0_0000, 1281, dbl, |_, _| {});
        assert!(hit);
        // Strict f32 > 6.5: exactly 6.5 does not pass.
        hit = r617fi_404680(0, 1, 1, 1, 0, 6.5f32.to_bits(), 5000, dbl, |_, _| {});
        assert!(!hit);
    }

    #[test]
    fn r617fi_492020_dump_entries_clear_flag_bit() {
        let filters = r617fi_filters();
        assert_eq!(filters.len(), 39);
        assert_eq!(filters[0].id, 3);
        assert_eq!(filters[1].id, 4);
        assert_eq!(filters[1].callback, 0x5B50_6C);

        let mut e = r617fi_pairfinal_entries();
        assert_eq!(e.len(), 13);
        assert_eq!(e[0].id, 4);
        assert_eq!(e[0].flags, 0x48);
        let ret = r617fi_492020(0, &mut e, &filters);
        assert_eq!(ret, 455); // first zero entry at index 13 -> 35*13
        assert_eq!(e[0].flags, 0x48); // id 4 matches filter 4; bit 2 was clear

        let mut d = r617fi_dialog_entries();
        assert_eq!(d.len(), 15);
        assert_eq!(d[3].id, 3);
        assert_eq!(d[3].flags, 0xC0);
        let ret = r617fi_492020(0, &mut d, &filters);
        assert_eq!(ret, 525); // first zero at 15 -> 35*15
        assert_eq!(d[3].flags, 0xC0);

        // Synthesized entry with bit 2 set: filter id 4 has nonzero callback.
        let mut syn = vec![
            R617fi492020Entry { id: 4, flags: 0x44 },
            R617fi492020Entry { id: 0, flags: 0 },
        ];
        let ret = r617fi_492020(0, &mut syn, &filters);
        assert_eq!(ret, 35);
        assert_eq!(syn[0].flags, 0x40);

        // A filter with a null callback leaves the flag untouched.
        let null_cb = [
            R617fi492020Filter { id: 4, callback: 0 },
            R617fi492020Filter { id: 0, callback: 0 },
        ];
        let mut syn = vec![R617fi492020Entry { id: 4, flags: 0x44 }];
        let ret = r617fi_492020(0, &mut syn, &null_cb);
        assert_eq!(ret, 35);
        assert_eq!(syn[0].flags, 0x44);

        // start index is taken from (a1+0x16) >> 16; 13 returns immediately.
        let mut e = r617fi_pairfinal_entries();
        assert_eq!(r617fi_492020(13, &mut e, &filters), 455);
    }

    #[test]
    fn r617fi_54f1c0_window_rect_roundtrip() {
        assert_eq!(R617FI_54F1C0_OUT, [640u32; 7]);
        assert_eq!(R617FI_54F1C0_OUT2, [480u32; 7]);
        for v in R617FI_54F1C0_HWND {
            assert_ne!(v, 0);
        }
        assert_eq!(R617FI_54F1C0_IAT_58F7BC[0], 0x7642_5A60);
        assert_eq!(R617FI_54F1C0_IAT_58F7BC[5], 0x7766_5A60);
        assert_eq!(R617FI_54F1C0_IAT_58F750[0], 0x7641_C590);
        assert_eq!(R617FI_54F1C0_IAT_58F7F4[0], 0x7643_33B0);
        assert_eq!(R617FI_54F1C0_IAT_58F7A0[0], 0x7642_5AB0);
        assert_eq!(R617FI_54F1C0_IAT_58F764[0], 0x7641_4E60);

        let hwnd = R617FI_54F1C0_HWND[0];
        let mut g = R617fi54f1c0Globals::default();
        let mut set_args = None;
        let mut screen_calls = Vec::new();
        let ret = r617fi_54f1c0(
            0,
            0,
            640,
            480,
            hwnd,
            &mut g,
            |h, idx| {
                assert_eq!(h, hwnd);
                assert_eq!(idx, -16);
                0x00CF_0000
            },
            |rect, style, menu| {
                assert_eq!(style, 0x00CF_0000);
                assert!(!menu);
                rect.left -= 8;
                rect.top -= 30;
                rect.right += 8;
                rect.bottom += 30;
            },
            |h, after, x, y, cx, cy, flags| {
                set_args = Some((h, after, x, y, cx, cy, flags));
            },
            |h, rect| {
                assert_eq!(h, hwnd);
                rect.left = 0;
                rect.top = 0;
                rect.right = 640;
                rect.bottom = 480;
            },
            |h, p| {
                assert_eq!(h, hwnd);
                screen_calls.push(*p);
                p[0] += 100;
                p[1] += 200;
            },
        );
        assert_eq!(ret, 480);
        assert_eq!(g.dword_9ed664, 640);
        assert_eq!(g.dword_9ed668, 480);
        assert_eq!(g.dword_9edab8, 100);
        assert_eq!(g.dword_9edabc, 200);
        assert_eq!(set_args, Some((hwnd, 0, -8, -30, 656, 540, 0x14)));
        assert_eq!(screen_calls, vec![[0, 0], [640, 480]]);
        assert_eq!(g.dword_9ed664 as u32, R617FI_54F1C0_OUT[0]);
        assert_eq!(g.dword_9ed668 as u32, R617FI_54F1C0_OUT2[0]);
    }

    #[test]
    fn r617fi_450800_closes_all_seven_dump_handles() {
        assert_eq!(R617FI_450800_SLOTS[0], 6_047_166);
        assert_eq!(R617FI_450800_SLOTS[6], 6_047_114);
        assert!(R617FI_450800_SLOTS.iter().all(|&p| p != 0));
        let mut slots = R617FI_450800_SLOTS;
        let mut closed = Vec::new();
        let mut this = 0u32;
        let ret = r617fi_450800(0x1234_5678, &mut slots, |t| this = t, |p| closed.push(p));
        assert_eq!(ret, 1);
        assert_eq!(this, 0x1234_5678);
        assert_eq!(closed, R617FI_450800_SLOTS.to_vec());
        assert_eq!(slots, [0u32; 7]);

        // Already-zero slots are skipped.
        let mut slots = [5u32, 0, 7, 0, 0, 0, 0];
        let mut closed = Vec::new();
        r617fi_450800(0, &mut slots, |_| {}, |p| closed.push(p));
        assert_eq!(closed, vec![5, 7]);
        assert_eq!(slots, [0u32; 7]);
    }

    #[test]
    fn r617fi_465fc0_flag_branches_on_472b20() {
        assert_eq!(R617FI_465FC0_OBJ[0], 0x006B_CCCC);
        assert_eq!(R617FI_465FC0_OBJ[4], 0x006B_CBB4);
        assert_eq!(R617FI_465FC0_FLAGS, [0x40, 0x00, 0x40, 0x48, 0x00]);
        assert_eq!(R617FI_7C4CDC, [0u32; 7]);

        let log = std::cell::RefCell::new(Vec::new());
        let mut flags = R617FI_465FC0_FLAGS;
        let mut got_args = None;
        let ret = r617fi_465fc0(
            0x1234,
            &mut flags,
            || log.borrow_mut().push("477320"),
            |a, b, buf| {
                got_args = Some((a, b));
                buf[12..16].copy_from_slice(&3u32.to_le_bytes());
                log.borrow_mut().push("4510f0");
                0
            },
            || log.borrow_mut().push("465dd0"),
            || log.borrow_mut().push("4661c0"),
            |buf| {
                assert_eq!(buf.len(), 0xAC);
                log.borrow_mut().push("472b20");
                1
            },
            || log.borrow_mut().push("5057a0"),
        );
        assert_eq!(ret, 0);
        assert_eq!(got_args, Some((0, 0x7C4CDC)));
        assert_eq!(
            *log.borrow(),
            vec!["477320", "4510f0", "465dd0", "4661c0", "472b20", "5057a0"]
        );
        // r != 0 but field == 3 -> else branch sets 0x81 on every object.
        let mut expect = R617FI_465FC0_FLAGS;
        for f in expect.iter_mut() {
            *f |= 0x81;
        }
        assert_eq!(flags, expect);

        // r != 0 and field != 3 -> clear 0x81 bits (0x7E mask).
        let mut flags = R617FI_465FC0_FLAGS;
        r617fi_465fc0(
            0,
            &mut flags,
            || {},
            |_, _, buf| {
                buf[12..16].copy_from_slice(&0u32.to_le_bytes());
                0
            },
            || {},
            || {},
            |_| 1,
            || {},
        );
        assert_eq!(flags, R617FI_465FC0_FLAGS);

        // r == 0 -> else branch even when field != 3.
        let mut flags = R617FI_465FC0_FLAGS;
        r617fi_465fc0(
            0,
            &mut flags,
            || {},
            |_, _, buf| {
                buf[12..16].copy_from_slice(&0u32.to_le_bytes());
                0
            },
            || {},
            || {},
            |_| 0,
            || {},
        );
        assert_eq!(flags, expect);
    }

    #[test]
    fn r617fi_491be0_updates_ticks_and_flags() {
        assert_eq!(R617FI_729288, [0u32; 7]);
        let mut e = r617fi_491be0_pairfinal();
        assert_eq!(e.len(), 13);
        e.push(R617fi491be0Entry::default()); // zero terminator at index 13
        let mut calls = Vec::new();
        let ret = r617fi_491be0(
            0,
            0xAAAA,
            0xBBBB,
            &mut e,
            R617FI_729288[0],
            || 14_662_800,
            |cb, a1, a2| calls.push((cb, a1, a2)),
        );
        assert_eq!(ret, 455);
        for i in 0..13 {
            assert_eq!(e[i].tick, 938_419, "entry {i}"); // dump tick value
        }
        assert_eq!(e[13].tick, 0);
        assert_eq!(e[13].id, 0);
        assert_eq!(calls.len(), 13);
        assert_eq!(calls[0], (4_895_328, 0xAAAA, 0xBBBB));
        assert_eq!(calls[1], (4_903_872, 0xAAAA, 0xBBBB));
        assert_eq!(e[0].flags, 0x48);

        // Dialog dump: entry 3 has callback 0, entry 6 has w22 == 1.
        let mut d = r617fi_491be0_dialog();
        assert_eq!(d.len(), 15);
        d.push(R617fi491be0Entry::default());
        let mut calls = Vec::new();
        let ret = r617fi_491be0(0, 1, 2, &mut d, 0, || 43_443_380, |cb, _, _| calls.push(cb));
        assert_eq!(ret, 525);
        assert_eq!(calls.len(), 14); // entry 3 has callback == 0
        assert_eq!(d[6].tick, 2_780_376);
        assert_eq!(d[6].w22, 1);
        assert_eq!(d[6].flags, 0x40); // 729288 == 0 -> w22 condition false
        assert_eq!(d[3].flags, 0xC0);

        // g_729288 != 0: w22 != 0 sets 0x81; w20 condition is then false.
        let mut d = r617fi_491be0_dialog();
        d.push(R617fi491be0Entry::default());
        let ret = r617fi_491be0(0, 1, 2, &mut d, 1, || 0, |_, _, _| {});
        assert_eq!(ret, 525);
        assert_eq!(d[6].flags, 0xC1);
        assert_eq!(d[0].flags, 0x40);

        // g_729288 == 0: a w20 != 0 entry sets 0x81 after its callback.
        let mut e = r617fi_491be0_pairfinal();
        e[2].w20 = 1;
        e.push(R617fi491be0Entry::default());
        r617fi_491be0(0, 1, 2, &mut e, 0, || 0, |_, _, _| {});
        assert_eq!(e[2].flags, 0xC1);
        assert_eq!(e[0].flags, 0x48);
    }
}
