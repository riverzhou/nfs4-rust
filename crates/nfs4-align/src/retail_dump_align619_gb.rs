//! Round 619 Batch GB -- dump-numeric alignment of 14 functions (92-93 B).
//!
//! Evidence: every code byte, direct `call rel32` target and immediate below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! The dump globals/tables quoted in the tests were read through the same kit.

#![allow(dead_code)]

pub const R619GB_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R619GB_NAMES: [&str; 14] = [
    "sub_460EE0",
    "sub_4BA960",
    "sub_4CA6D0",
    "sub_4FE7A0",
    "sub_523B00",
    "sub_542EF0",
    "sub_560982",
    "sub_564520",
    "sub_568740",
    "sub_57C560",
    "sub_473120",
    "sub_4A44D0",
    "sub_511F40",
    "sub_582910",
];

pub const R619GB_EAS: [u32; 14] = [
    0x00460EE0, 0x004BA960, 0x004CA6D0, 0x004FE7A0, 0x00523B00, 0x00542EF0, 0x00560982, 0x00564520,
    0x00568740, 0x0057C560, 0x00473120, 0x004A44D0, 0x00511F40, 0x00582910,
];

pub const R619GB_SIZES: [u16; 14] = [92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 93, 93, 93, 93];

pub const R619GB_CODE_SHA256: [&str; 14] = [
    "a296607191383c806031875accf05419f40ad6a41af9ae16357b34bdaed92e5f",
    "39f33ecfe472677367642e56fd5fcb01611f2804db54f7f0560d77e5dd95c170",
    "fa742fc6f10761c1a0e0bd5a2bfb00006dbac13078ca6427e7ae1d2d852289c2",
    "1e0476b8d0c115aa399ef6e64a9629c7e5115cf32d641a22bb9140a56f14112d",
    "dd77f458b3e9501dfebb6880067de6d4db20a3588567abe8b5e757aee34fba05",
    "666eb49853867f3d65cec802b21b63834bd0fc3c7dfbef75a68ec97a69321d3d",
    "75d31f1b9d6f7ac5351ec4ed01b154bd95fbc592dbf2cb755bcc846f0707869e",
    "e801263b97bd828c5abfb69455fce722080a9775c1e0c1def36f0c8b80fee2b0",
    "04f6d3f4685c14745f554c813928907deabf23fa18b3f49e3a1e090050cad7da",
    "716af136bf9722203be8e1cad17d0b4fff4882b4ceb69c384a12bb9f02c0eea2",
    "92885fa2e211829f349dda46520c6566129c8f78dd48b57607668d3fae330cf3",
    "cab50f31de37dc5afb0d52a2bc421802fe71eb4200d657041aaad36766c48bef",
    "e6566c9ff1cdd92a0c468c1f2a3fc6582bf62f54293f42f5ee035c54eff38d6c",
    "67b5dc2f0702b63c572f968c7a7cb385fab70331a546bbd3cc8abd0027af401e",
];

pub const R619GB_CODE_FNV64: [u64; 14] = [
    0x9886A1CB87338BF7,
    0x483A560C41B2802E,
    0x8A7C82AFC3A8035E,
    0x2F9448A21040E65E,
    0xAC35DC8AB8F7A03C,
    0x62554B463A4A7388,
    0x4EA80578525516AC,
    0xA1A512BF7A8F2E1C,
    0xD3019FA445966776,
    0xB1C77E502A4EEBD7,
    0xBF05BC59B6195FBC,
    0x3BCEC336D616EC1E,
    0x46A5EC3640A7E02A,
    0x368B28CC4AC6913D,
];

pub const R619GB_CODE: [&[u8]; 14] = [
    &[
        0x52, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x00, 0x01, 0x00, 0x00, 0x81, 0xED, 0x82, 0x00, 0x00,
        0x00, 0x68, 0xDD, 0x3A, 0x59, 0x00, 0x31, 0xD2, 0x68, 0xE1, 0x3A, 0x59, 0x00, 0x89, 0x55,
        0x7E, 0xB8, 0x04, 0x00, 0x00, 0x00, 0xE8, 0xC7, 0xBA, 0x09, 0x00, 0x50, 0x68, 0xE6, 0x3A,
        0x59, 0x00, 0x8D, 0x45, 0x82, 0x50, 0xE8, 0x68, 0x4F, 0x0E, 0x00, 0x83, 0xC4, 0x14, 0xBA,
        0x10, 0x00, 0x00, 0x00, 0x8D, 0x45, 0x82, 0xE8, 0x18, 0x76, 0x0E, 0x00, 0x89, 0x45, 0x7E,
        0xE8, 0x10, 0x64, 0x09, 0x00, 0x8B, 0x45, 0x7E, 0x8D, 0xA5, 0x82, 0x00, 0x00, 0x00, 0x5D,
        0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x18, 0x89, 0x45, 0xE8, 0x31, 0xD2, 0x89, 0x55, 0xEC,
        0x89, 0x55, 0xF0, 0x89, 0x55, 0xF4, 0x89, 0x55, 0xF8, 0x8B, 0x45, 0xE8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0x80, 0x78, 0x59, 0x00, 0x74, 0x30, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x5A,
        0xC1, 0xF8, 0x10, 0x66, 0x8B, 0x14, 0x45, 0x6E, 0x92, 0x5B, 0x00, 0x8B, 0x45, 0xFC, 0x66,
        0x89, 0x50, 0x0E, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x5A, 0xC1, 0xF8, 0x10, 0x66, 0x8B, 0x14,
        0x45, 0x58, 0x92, 0x5B, 0x00, 0x8B, 0x45, 0xFC, 0x66, 0x89, 0x50, 0x0C, 0x89, 0xEC, 0x5D,
        0x5A, 0xC3,
    ],
    &[
        0x51, 0x52, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0xF1, 0xBA, 0x10, 0x00, 0x00,
        0x00, 0x8D, 0x45, 0xFC, 0xE8, 0x78, 0x64, 0x04, 0x00, 0x85, 0xC0, 0x74, 0x28, 0x8B, 0x45,
        0xFC, 0x66, 0xC7, 0x40, 0x04, 0x05, 0x00, 0x8B, 0x45, 0xFC, 0xC7, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x8B, 0x45, 0xFC, 0x8B, 0x35, 0xC8, 0x87, 0x82, 0x00, 0xC7, 0x40, 0x08, 0x04, 0x00,
        0x00, 0x00, 0x8B, 0x45, 0xFC, 0x89, 0x70, 0x0C, 0x8D, 0x75, 0xF4, 0xE8, 0xE4, 0x64, 0x04,
        0x00, 0x8D, 0x75, 0xF4, 0x89, 0xCF, 0xA5, 0xA5, 0x89, 0xC8, 0x89, 0xEC, 0x5D, 0x5F, 0x5A,
        0x59, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x80, 0x74,
        0x04, 0x00, 0x00, 0xDB, 0x80, 0x78, 0x01, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xD8, 0x88, 0xA0,
        0x04, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xD8, 0x98, 0x3C, 0x04, 0x00, 0x00, 0xDF, 0xE0, 0x9E,
        0x76, 0x27, 0x8B, 0x45, 0xFC, 0x8A, 0x80, 0x53, 0x04, 0x00, 0x00, 0x25, 0xFF, 0x00, 0x00,
        0x00, 0x83, 0xF8, 0x04, 0x7E, 0x14, 0x8B, 0x45, 0xFC, 0xC6, 0x80, 0x53, 0x04, 0x00, 0x00,
        0x04, 0x8B, 0x45, 0xFC, 0xC6, 0x80, 0x52, 0x04, 0x00, 0x00, 0x03, 0x89, 0xD0, 0x89, 0xEC,
        0x5D, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0xA1, 0xB4, 0xE3, 0x87, 0x00, 0x89,
        0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x50, 0xFF, 0x15, 0xF0, 0xF4, 0x58, 0x00, 0x31, 0xD2, 0x89,
        0x15, 0xB4, 0xE3, 0x87, 0x00, 0x8B, 0x45, 0xFC, 0x50, 0xFF, 0x15, 0xD0, 0xF5, 0x58, 0x00,
        0x8B, 0x45, 0xFC, 0xE8, 0xDB, 0x19, 0x03, 0x00, 0x83, 0x3D, 0x1C, 0x65, 0x82, 0x00, 0x02,
        0x75, 0x17, 0xBA, 0x6C, 0x35, 0x85, 0x00, 0x31, 0xDB, 0xB8, 0x22, 0x00, 0x00, 0x00, 0x89,
        0x1D, 0x6C, 0x35, 0x85, 0x00, 0xE8, 0x0B, 0x38, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x5A, 0x59,
        0x5B, 0xC3,
    ],
    &[
        0x53, 0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x83,
        0x3D, 0xD4, 0x1B, 0x8B, 0x00, 0x00, 0x74, 0x33, 0x83, 0x7D, 0xF8, 0x00, 0x74, 0x2D, 0x8B,
        0x55, 0xF8, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0xC1, 0xE0, 0x03, 0x01,
        0xC2, 0xC1, 0xE2, 0x02, 0x8B, 0x1D, 0xD4, 0x1B, 0x8B, 0x00, 0x89, 0xD0, 0xC1, 0xFA, 0x1F,
        0xF7, 0xFB, 0x8B, 0x55, 0xFC, 0x89, 0x04, 0x95, 0xA0, 0x1B, 0x8B, 0x00, 0xEB, 0x0C, 0x8B,
        0x45, 0xFC, 0x31, 0xF6, 0x89, 0x34, 0x85, 0xA0, 0x1B, 0x8B, 0x00, 0x89, 0xEC, 0x5D, 0x5E,
        0x5B, 0xC3,
    ],
    &[
        0x51, 0x56, 0x57, 0x55, 0x8B, 0x30, 0x8B, 0x78, 0x04, 0x89, 0xF1, 0x89, 0xFD, 0xC1, 0xE1,
        0x08, 0x81, 0xE7, 0x7F, 0x7F, 0x00, 0x00, 0xC1, 0xED, 0x08, 0x81, 0xE1, 0x00, 0x00, 0x00,
        0x7F, 0x81, 0xE5, 0x00, 0x00, 0x7F, 0x00, 0x09, 0xCF, 0x09, 0xEF, 0x83, 0xC0, 0x04, 0x01,
        0xF7, 0x83, 0xC2, 0x08, 0xD1, 0xEF, 0x81, 0xE6, 0x7F, 0x7F, 0x00, 0x7F, 0x89, 0xFD, 0x81,
        0xE7, 0x7F, 0x7F, 0x7F, 0x00, 0xC1, 0xED, 0x08, 0x09, 0xCF, 0x81, 0xE5, 0x00, 0x00, 0x7F,
        0x00, 0x89, 0x7A, 0xFC, 0x09, 0xEE, 0x4B, 0x89, 0x72, 0xF8, 0x75, 0xAD, 0x5D, 0x5F, 0x5E,
        0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x56, 0x57, 0x83, 0xEC, 0x10, 0x89, 0xC7, 0x89, 0xD6, 0x89, 0x04, 0x24, 0xF6,
        0x40, 0x03, 0x02, 0x75, 0x35, 0x89, 0xF8, 0x83, 0xC0, 0x04, 0x89, 0x04, 0x24, 0x8D, 0x4C,
        0x24, 0x0C, 0x8D, 0x5C, 0x24, 0x08, 0x8D, 0x54, 0x24, 0x04, 0x89, 0xE0, 0xE8, 0x81, 0x54,
        0x01, 0x00, 0x85, 0xC0, 0x74, 0x1D, 0x81, 0x7C, 0x24, 0x04, 0xFD, 0x00, 0x00, 0x00, 0x75,
        0xDF, 0x8B, 0x04, 0x24, 0x89, 0xF2, 0xE8, 0xF5, 0x56, 0x01, 0x00, 0xEB, 0xD3, 0x89, 0xF8,
        0x83, 0xC0, 0x08, 0xEB, 0xC9, 0x80, 0x67, 0x03, 0xFE, 0x83, 0xC4, 0x10, 0x5F, 0x5E, 0x59,
        0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x57, 0x83, 0xEC, 0x08, 0x89, 0xF1, 0x31, 0xDB, 0x85, 0xC0, 0x7C, 0x23, 0x85,
        0xD2, 0x7D, 0x05, 0x80, 0xF3, 0x01, 0xF7, 0xDA, 0x89, 0xE6, 0xE8, 0x52, 0xFF, 0xFF, 0xFF,
        0x85, 0xDB, 0x75, 0x18, 0x89, 0xE6, 0x89, 0xCF, 0xA5, 0xA5, 0x89, 0xC8, 0x83, 0xC4, 0x08,
        0x5F, 0x59, 0x5B, 0xC3, 0xBB, 0x01, 0x00, 0x00, 0x00, 0xF7, 0xD8, 0xEB, 0xD4, 0x8B, 0x54,
        0x24, 0x04, 0x52, 0x8B, 0x5C, 0x24, 0x04, 0x53, 0x8D, 0x74, 0x24, 0x08, 0xE8, 0x53, 0x03,
        0x00, 0x00, 0x89, 0xE6, 0x89, 0xCF, 0xA5, 0xA5, 0x89, 0xC8, 0x83, 0xC4, 0x08, 0x5F, 0x59,
        0x5B, 0xC3,
    ],
    &[
        0x57, 0x55, 0x83, 0x3D, 0x58, 0x39, 0x5C, 0x00, 0x00, 0x74, 0x25, 0xBF, 0x10, 0x60, 0x58,
        0x00, 0xBD, 0xF0, 0x61, 0x58, 0x00, 0xB8, 0xF0, 0x63, 0x58, 0x00, 0x89, 0x3D, 0xC4, 0x03,
        0x9F, 0x00, 0x89, 0x2D, 0xCC, 0x03, 0x9F, 0x00, 0xA3, 0xD0, 0x03, 0x9F, 0x00, 0x31, 0xC0,
        0x5D, 0x5F, 0xC3, 0x56, 0x51, 0x53, 0xB9, 0xA8, 0x65, 0x58, 0x00, 0xBB, 0xB0, 0x67, 0x58,
        0x00, 0xBE, 0xE0, 0x69, 0x58, 0x00, 0x89, 0x0D, 0xC4, 0x03, 0x9F, 0x00, 0x89, 0x1D, 0xCC,
        0x03, 0x9F, 0x00, 0x89, 0x35, 0xD0, 0x03, 0x9F, 0x00, 0x5B, 0x59, 0x5E, 0x31, 0xC0, 0x5D,
        0x5F, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x89, 0x45, 0xEC, 0x89, 0x55, 0xF0, 0x89, 0x5D, 0xF4,
        0x8B, 0x45, 0xEC, 0xE8, 0xB9, 0x03, 0x00, 0x00, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF0, 0x00,
        0x74, 0x06, 0x83, 0x7D, 0xF0, 0x01, 0x75, 0x2E, 0x8B, 0x55, 0xF0, 0x01, 0xD2, 0x03, 0x55,
        0xF8, 0x8B, 0x45, 0xF4, 0x66, 0x89, 0x82, 0x24, 0x03, 0x00, 0x00, 0x8B, 0x45, 0xEC, 0xE8,
        0x50, 0x26, 0x00, 0x00, 0x89, 0x45, 0xFC, 0xE8, 0xE8, 0xE8, 0x04, 0x00, 0x83, 0x7D, 0xFC,
        0x00, 0x75, 0x06, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3, 0xB8, 0xFF, 0xFF, 0xFF, 0xFF, 0x89,
        0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x31, 0xD2, 0x89, 0x55, 0xFC,
        0x8B, 0x45, 0xF8, 0x83, 0xF8, 0x02, 0x72, 0x39, 0x76, 0x17, 0x83, 0xF8, 0x03, 0x74, 0x22,
        0xEB, 0x35, 0xC7, 0x45, 0xFC, 0xF0, 0x00, 0x00, 0x00, 0x80, 0x0D, 0x0C, 0x48, 0x7C, 0x00,
        0x08, 0xEB, 0x25, 0xC7, 0x45, 0xFC, 0xF0, 0x00, 0x00, 0x00, 0x80, 0x0D, 0x0C, 0x48, 0x7C,
        0x00, 0x10, 0xEB, 0x15, 0xC7, 0x45, 0xFC, 0xF0, 0x00, 0x00, 0x00, 0x80, 0x0D, 0x0C, 0x48,
        0x7C, 0x00, 0x20, 0xEB, 0x05, 0x83, 0xF8, 0x01, 0x74, 0xCB, 0x8B, 0x45, 0xFC, 0x89, 0xEC,
        0x5D, 0x5A, 0xC3,
    ],
    &[
        0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x89, 0x45, 0xEC, 0x89, 0x55, 0xF0, 0x89, 0x5D,
        0xF4, 0x31, 0xD2, 0x89, 0x55, 0xF8, 0x81, 0x7D, 0xF0, 0x58, 0x02, 0x00, 0x00, 0x7D, 0x37,
        0x83, 0x7D, 0xF4, 0x00, 0x7E, 0x31, 0x8B, 0x45, 0xF0, 0xC1, 0xE0, 0x06, 0x8B, 0x55, 0xEC,
        0x8B, 0x84, 0x90, 0x98, 0x8E, 0x84, 0x00, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x75,
        0xF8, 0x39, 0xF0, 0x7E, 0x06, 0x8B, 0x45, 0xFC, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF0, 0xFF,
        0x45, 0xF0, 0x8B, 0x45, 0xF4, 0xFF, 0x4D, 0xF4, 0xEB, 0xC0, 0x8B, 0x45, 0xF8, 0x89, 0xEC,
        0x5D, 0x5E, 0xC3,
    ],
    &[
        0x53, 0x51, 0x56, 0x89, 0xD6, 0x31, 0xC9, 0x4A, 0x83, 0xFA, 0xFF, 0x74, 0x0C, 0x31, 0xDB,
        0xC1, 0xE1, 0x08, 0x8A, 0x18, 0x40, 0x01, 0xD9, 0xEB, 0xEE, 0x83, 0xFE, 0x01, 0x75, 0x05,
        0x83, 0xF9, 0x7F, 0x7F, 0x26, 0x83, 0xFE, 0x02, 0x75, 0x08, 0x81, 0xF9, 0xFF, 0x7F, 0x00,
        0x00, 0x7F, 0x21, 0x83, 0xFE, 0x03, 0x75, 0x0E, 0x81, 0xF9, 0xFF, 0xFF, 0x7F, 0x00, 0x7E,
        0x06, 0x81, 0xE9, 0x00, 0x00, 0x00, 0x01, 0x89, 0xC8, 0x5E, 0x59, 0x5B, 0xC3, 0x81, 0xE9,
        0x00, 0x01, 0x00, 0x00, 0xEB, 0xF2, 0x81, 0xE9, 0x00, 0x00, 0x01, 0x00, 0x89, 0xC8, 0x5E,
        0x59, 0x5B, 0xC3,
    ],
];

pub const R619GB_DIRECT_CALLS: [&[(u8, u32)]; 14] = [
    &[
        (0x24, 0x004FC9D0),
        (0x33, 0x00545E80),
        (0x43, 0x00548540),
        (0x4B, 0x004F7340),
    ],
    &[],
    &[(0x13, 0x00510B60), (0x47, 0x00510C00)],
    &[],
    &[(0x30, 0x00555510), (0x50, 0x00517360)],
    &[],
    &[],
    &[(0x2A, 0x005799D0), (0x42, 0x00579C5C)],
    &[(0x19, 0x005686B0), (0x48, 0x00568AE0)],
    &[],
    &[(0x12, 0x004734F0), (0x3B, 0x004757B0), (0x43, 0x004C1A50)],
    &[],
    &[],
    &[],
];

// ---- sub_460EE0: chopper VIV path builder; sub_548540(load) + sub_4F7340 ------
pub const R619GB_460EE0_FMT_VA: u32 = 0x0059_3AE6;
pub const R619GB_460EE0_FMT: &[u8] = b"%straffic\\choppers\\%s\\%s.viv";
pub const R619GB_460EE0_ARG_CAR_VA: u32 = 0x0059_3ADD;
pub const R619GB_460EE0_ARG_CAR: &[u8] = b"car";
pub const R619GB_460EE0_ARG_ZERO_VA: u32 = 0x0059_3AE1;
pub const R619GB_460EE0_ARG_ZERO: &[u8] = b"0000";
pub const R619GB_460EE0_PREFIX_INDEX: u32 = 4;
pub const R619GB_460EE0_PREFIX_PTR: [u32; 7] = [0x0059_BACB; 7];
pub const R619GB_460EE0_PREFIX: &[u8] = b"Data\\Cars\\";
pub const R619GB_460EE0_BUF_BYTES: u32 = 0x100;
pub const R619GB_460EE0_LOAD_SIZE: u32 = 0x10;

// ---- sub_4BA960: gate byte +0x59; word tables at +0x5B9258 / +0x5B926E --------
pub const R619GB_4BA960_FLAG_OFF: u32 = 0x59;
pub const R619GB_4BA960_INDEX_OFF: u32 = 0x5A;
pub const R619GB_4BA960_OUT_A_OFF: u32 = 0x0C;
pub const R619GB_4BA960_OUT_B_OFF: u32 = 0x0E;
pub const R619GB_4BA960_TABLE_A_VA: u32 = 0x005B_9258;
pub const R619GB_4BA960_TABLE_B_VA: u32 = 0x005B_926E;
pub const R619GB_4BA960_NORMAL_A: [u16; 11] = [6; 11];
pub const R619GB_4BA960_NORMAL_B: [u16; 11] = [90; 11];
pub const R619GB_4BA960_DIALOG_A: [u16; 11] = [19, 27, 37, 47, 58, 68, 78, 88, 98, 108, 118];
pub const R619GB_4BA960_DIALOG_B: [u16; 11] =
    [335, 375, 415, 455, 495, 535, 575, 615, 655, 695, 735];

// ---- sub_4CA6D0: 16-byte bump block (0,5,4,dword_8287C8=1) + sub_510C00 ------
pub const R619GB_4CA6D0_ALLOC_SIZE: u32 = 16;
pub const R619GB_4CA6D0_WORD4: u16 = 5;
pub const R619GB_4CA6D0_DWORD8: u32 = 4;
pub const R619GB_4CA6D0_8287C8: [u32; 7] = [1; 7];
pub const R619GB_4CA6D0_LIMIT: [u32; 7] = [0x007F_FF9C; 7];
pub const R619GB_4CA6D0_NEXT: [u32; 7] = [
    0x053D_DCA0,
    0x02A4_FD40,
    0x02AC_CE80,
    0x02A6_D940,
    0x02A4_DEE0,
    0x02A1_1A20,
    0x029B_3620,
];
pub const R619GB_4CA6D0_HEAD: [u32; 7] =
    [0x053A_48A0, 0x02A1_48A0, 0, 0x02A3_48A0, 0x02A1_48A0, 0, 0];

// ---- sub_4FE7A0: fild(ptr->+0x178) * f32(+0x4A0) > f32(+0x43C); clamp to 4/3 ---
pub const R619GB_4FE7A0_OBJ_PTR_OFF: u32 = 0x474;
pub const R619GB_4FE7A0_RATE_OFF: u32 = 0x178;
pub const R619GB_4FE7A0_SCALE_OFF: u32 = 0x4A0;
pub const R619GB_4FE7A0_THRESH_OFF: u32 = 0x43C;
pub const R619GB_4FE7A0_STATE_OFF: u32 = 0x452;
pub const R619GB_4FE7A0_LIMIT_OFF: u32 = 0x453;
pub const R619GB_4FE7A0_LIMIT: u8 = 4;
pub const R619GB_4FE7A0_NEW_STATE: u8 = 3;
pub const R619GB_4FE7A0_THRESH_BITS: u32 = 0x4579_FE66; // 3999.8999 f32
pub const R619GB_4FE7A0_4000_BITS: u32 = 0x457A_0000; // 4000.0 f32

// ---- sub_523B00: Enter/Leave CS around saved ptr, 555510, mode==2 event 34 ----
pub const R619GB_523B00_CS: [u32; 7] = [
    0x00B4_0D20,
    0x001F_0D20,
    0x001F_0D20,
    0x028F_0D20,
    0x001F_0D20,
    0,
    0x001F_0D20,
];
pub const R619GB_523B00_MODE: [u32; 7] = [0; 7];
pub const R619GB_523B00_85356C: [u32; 7] = [0; 7];
pub const R619GB_523B00_ENTER_IAT: [u32; 7] = [
    0x778E_00C0,
    0x778E_00C0,
    0x778E_00C0,
    0x778E_00C0,
    0x778E_00C0,
    0x77B8_00C0,
    0x77B8_00C0,
];
pub const R619GB_523B00_LEAVE_IAT: [u32; 7] = [
    0x778D_E8C0,
    0x778D_E8C0,
    0x778D_E8C0,
    0x778D_E8C0,
    0x778D_E8C0,
    0x77B7_E8C0,
    0x77B7_E8C0,
];
pub const R619GB_523B00_EVENT: u32 = 34;

// ---- sub_542EF0: table[a2] = 100*a1 / dword_8B1BD4, else 0 and return a2 -----
pub const R619GB_542EF0_DEN_VA: u32 = 0x008B_1BD4;
pub const R619GB_542EF0_TABLE_VA: u32 = 0x008B_1BA0;
pub const R619GB_542EF0_DEN: [u32; 7] = [0; 7];
pub const R619GB_542EF0_TABLE_NORMAL: [u32; 8] = [0, 0, 0, 100, 0, 0, 0, 0];
pub const R619GB_542EF0_TABLE_DIALOG: [u32; 8] = [0; 8];
pub const R619GB_542EF0_SCALE: i32 = 100;

// ---- sub_560982: two packed 7-bit RGB dwords -> averaged pair ------------------
pub const R619GB_560982_MASK_HI: u32 = 0x7F00_0000;
pub const R619GB_560982_MASK_7F7F: u32 = 0x0000_7F7F;
pub const R619GB_560982_MASK_MID: u32 = 0x007F_0000;
pub const R619GB_560982_MASK_OUT1: u32 = 0x007F_7F7F;
pub const R619GB_560982_MASK_KEEP0: u32 = 0x7F00_7F7F;
pub const R619GB_560982_DUMP_S0: u32 = 0x0072_6163; // pairfinal 0x00593ADD bytes 63 61 72 00
pub const R619GB_560982_DUMP_S1: u32 = 0x3030_3030; // pairfinal 0x00593AE1 "0000"
pub const R619GB_560982_DUMP_D0: u32 = 0x0039_6163;
pub const R619GB_560982_DUMP_D1: u32 = 0x7251_4849;

// ---- sub_564520: drain stream (0x5799D0), 253 -> 0x579C5C, clear bit 0 --------
pub const R619GB_564520_END: u32 = 0xFF;
pub const R619GB_564520_SPECIAL: u32 = 0xFD;
pub const R619GB_564520_FLAG_BIT1: u8 = 0x02;
pub const R619GB_564520_CLEAR_BIT0: u8 = 0xFE;
pub const R619GB_564520_STREAM_OFF0: u32 = 4;
pub const R619GB_564520_STREAM_OFF1: u32 = 8;

// ---- sub_568740: signed i32*i32 -> i64 via unsigned mul 5686B0 + negate 568AE0
pub const R619GB_568740_MUL_LO: u32 = 0x0056_86B0;
pub const R619GB_568740_NEG64: u32 = 0x0056_8AE0;
pub const R619GB_568740_DUMP_A: u32 = 0x0072_6163;
pub const R619GB_568740_DUMP_B: u32 = 0x3030_3030;
pub const R619GB_568740_DUMP_PRODUCT: u64 = 0x0015_87CA_5A44_D290;

// ---- sub_57C560: select 3 function pointers from dword_5C3958 ----------------
pub const R619GB_57C560_FLAG_VA: u32 = 0x005C_3958;
pub const R619GB_57C560_FLAG: [u32; 7] = [1; 7];
pub const R619GB_57C560_TARGETS: [u32; 3] = [0x009F_03C4, 0x009F_03CC, 0x009F_03D0];
pub const R619GB_57C560_TRUE_FNS: [u32; 3] = [0x0058_6010, 0x0058_61F0, 0x0058_63F0];
pub const R619GB_57C560_FALSE_FNS: [u32; 3] = [0x0058_65A8, 0x0058_67B0, 0x0058_69E0];

// ---- sub_473120: write word at +0x324+2*a2; status from sub_4757B0 ------------
pub const R619GB_473120_HANDLE0: [u32; 7] = [10; 7];
pub const R619GB_473120_HANDLE1: [u32; 7] = [0; 7];
pub const R619GB_473120_TABLE_VA: u32 = 0x0068_A094;
pub const R619GB_473120_TABLE_NONZERO: [u8; 7] = [23; 7];
pub const R619GB_473120_TABLE10: [u32; 7] = [
    0x052F_5120,
    0x0296_5120,
    0x02A1_5120,
    0x0298_5120,
    0x0296_5120,
    0x0296_5120,
    0x028E_5120,
];
pub const R619GB_473120_WRITE_OFF: u32 = 0x324;

// ---- sub_4A44D0: 1/2/3 -> 0x08/0x10/0x20 in byte 0x7C480C, returns 240 ---------
pub const R619GB_4A44D0_FLAGS_VA: u32 = 0x007C_480C;
pub const R619GB_4A44D0_FLAGS: [u32; 7] = [0; 7];
pub const R619GB_4A44D0_RET: i32 = 0xF0;
pub const R619GB_4A44D0_BITS: [u8; 4] = [0, 0x08, 0x10, 0x20];

// ---- sub_511F40: max over dword_848E98[16*a2+a1], a2<600, a3>0 ---------------
pub const R619GB_511F40_TABLE_VA: u32 = 0x0084_8E98;
pub const R619GB_511F40_ROWS: u32 = 600;
pub const R619GB_511F40_COLS: u32 = 16;
pub const R619GB_511F40_ROW0: [u32; 16] = [12; 16];
pub const R619GB_511F40_INPUTLIVE_ROW1: [u32; 16] =
    [8, 8, 8, 8, 8, 8, 8, 8, 0, 0, 0, 0, 0, 0, 0, 0];

// ---- sub_582910: big-endian signed read of 1/2/3-byte values (4 raw) ----------
pub const R619GB_582910_LIMIT1: i32 = 0x7F;
pub const R619GB_582910_LIMIT2: i32 = 0x7FFF;
pub const R619GB_582910_LIMIT3: i32 = 0x7F_FFFF;
pub const R619GB_582910_DUMP_CAR: &[u8; 3] = b"car";
pub const R619GB_582910_DUMP_CAR_VALUE: i32 = 6_513_010;
pub const R619GB_582910_DUMP_ZERO2: &[u8; 2] = b"00";
pub const R619GB_582910_DUMP_ZERO2_VALUE: i32 = 12_336;

#[cfg(test)]
mod tests {
    use super::*;

    fn r619gb_fnv64(data: &[u8]) -> u64 {
        let mut h: u64 = 0xCBF2_9CE4_8422_2325;
        for &b in data {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    fn r619gb_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
        let end = off.checked_add(5)?;
        if code.get(off..end)?.first() != Some(&0xE8) {
            return None;
        }
        let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
        Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
    }

    #[test]
    fn r619gb_dump_code_table_matches_7_of_7_shapes() {
        assert_eq!(R619GB_NAMES.len(), 14);
        assert_eq!(R619GB_EAS.len(), 14);
        assert_eq!(R619GB_SIZES.len(), 14);
        assert_eq!(R619GB_CODE_SHA256.len(), 14);
        assert_eq!(R619GB_CODE_FNV64.len(), 14);
        assert_eq!(R619GB_CODE.len(), 14);
        assert_eq!(R619GB_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R619GB_CODE[i].len(),
                R619GB_SIZES[i] as usize,
                "{}",
                R619GB_NAMES[i]
            );
            assert_eq!(
                r619gb_fnv64(R619GB_CODE[i]),
                R619GB_CODE_FNV64[i],
                "{}",
                R619GB_NAMES[i]
            );
            assert_eq!(R619GB_CODE_SHA256[i].len(), 64);
            for &(off, target) in R619GB_DIRECT_CALLS[i] {
                assert_eq!(
                    r619gb_call_target(R619GB_CODE[i], R619GB_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R619GB_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 15);
        assert_eq!(R619GB_EAS[0], 0x0046_0EE0);
        assert_eq!(R619GB_SIZES[0], 92);
        assert_eq!(R619GB_EAS[10], 0x0047_3120);
        assert_eq!(R619GB_SIZES[10], 93);
        assert_eq!(R619GB_EAS[13], 0x0058_2910);
        assert_eq!(R619GB_SIZES[13], 93);
        assert_eq!(R619GB_SIZES.iter().map(|&s| s as u32).sum::<u32>(), 1292);
        assert_eq!(R619GB_SIZES.iter().filter(|&&s| s == 92).count(), 10);
        assert_eq!(R619GB_SIZES.iter().filter(|&&s| s == 93).count(), 4);
    }

    #[test]
    fn r619gb_460ee0_builds_chopper_viv_path() {
        assert_eq!(R619GB_460EE0_FMT.len(), 28);
        assert_eq!(R619GB_460EE0_FMT, b"%straffic\\choppers\\%s\\%s.viv");
        assert_eq!(R619GB_460EE0_ARG_CAR, b"car");
        assert_eq!(R619GB_460EE0_ARG_ZERO, b"0000");
        assert_eq!(R619GB_460EE0_PREFIX, b"Data\\Cars\\");
        assert_eq!(R619GB_460EE0_PREFIX_PTR, [0x0059_BACB; 7]);
        assert_eq!(R619GB_460EE0_PREFIX_INDEX, 4);
        assert_eq!(R619GB_460EE0_BUF_BYTES, 0x100);
        assert_eq!(R619GB_460EE0_LOAD_SIZE, 0x10);
        let prefix = core::str::from_utf8(R619GB_460EE0_PREFIX).unwrap();
        let zero = core::str::from_utf8(R619GB_460EE0_ARG_ZERO).unwrap();
        let car = core::str::from_utf8(R619GB_460EE0_ARG_CAR).unwrap();
        let path = format!("{}traffic\\choppers\\{}\\{}.viv", prefix, zero, car);
        assert_eq!(path, "Data\\Cars\\traffic\\choppers\\0000\\car.viv");
        assert_eq!(path.len(), 39);
        assert_eq!(
            R619GB_DIRECT_CALLS[0],
            &[
                (0x24u8, 0x004F_C9D0u32),
                (0x33u8, 0x0054_5E80u32),
                (0x43u8, 0x0054_8540u32),
                (0x4Bu8, 0x004F_7340u32),
            ]
        );
        assert_eq!(
            &R619GB_CODE[0][0x04..0x0A],
            &[0x81, 0xEC, 0x00, 0x01, 0x00, 0x00]
        );
        assert_eq!(&R619GB_CODE[0][0x10..0x15], &[0x68, 0xDD, 0x3A, 0x59, 0x00]);
        assert_eq!(&R619GB_CODE[0][0x2A..0x2F], &[0x68, 0xE6, 0x3A, 0x59, 0x00]);
        assert_eq!(&R619GB_CODE[0][0x3B..0x40], &[0xBA, 0x10, 0x00, 0x00, 0x00]);
    }

    #[test]
    fn r619gb_4ba960_applies_table_word_pair_by_high_half_index() {
        assert_eq!(R619GB_4BA960_TABLE_B_VA - R619GB_4BA960_TABLE_A_VA, 22);
        assert_eq!(R619GB_4BA960_NORMAL_A, [6; 11]);
        assert_eq!(R619GB_4BA960_NORMAL_B, [90; 11]);
        assert_eq!(R619GB_4BA960_DIALOG_A[0], 19);
        assert_eq!(R619GB_4BA960_DIALOG_A[10], 118);
        assert_eq!(R619GB_4BA960_DIALOG_B[0], 335);
        assert_eq!(R619GB_4BA960_DIALOG_B[10], 735);
        assert_eq!(
            R619GB_4BA960_DIALOG_A
                .iter()
                .map(|&v| v as u32)
                .sum::<u32>(),
            746
        );
        assert_eq!(
            R619GB_4BA960_DIALOG_B
                .iter()
                .map(|&v| v as u32)
                .sum::<u32>(),
            5885
        );
        fn apply(flag: u8, idx: i32, a: &[u16; 11], b: &[u16; 11], out: &mut (u16, u16)) {
            if flag != 0 {
                let i = (idx >> 16) as usize;
                out.1 = b[i];
                out.0 = a[i];
            }
        }
        let mut out = (0u16, 0u16);
        apply(
            0,
            0,
            &R619GB_4BA960_NORMAL_A,
            &R619GB_4BA960_NORMAL_B,
            &mut out,
        );
        assert_eq!(out, (0, 0));
        apply(
            1,
            0,
            &R619GB_4BA960_NORMAL_A,
            &R619GB_4BA960_NORMAL_B,
            &mut out,
        );
        assert_eq!(out, (6, 90));
        apply(
            1,
            10 << 16,
            &R619GB_4BA960_DIALOG_A,
            &R619GB_4BA960_DIALOG_B,
            &mut out,
        );
        assert_eq!(out, (118, 735));
        assert_eq!(&R619GB_CODE[1][0x21..0x25], &[0x80, 0x78, 0x59, 0x00]);
        assert_eq!(&R619GB_CODE[1][0x2A..0x2D], &[0x8B, 0x40, 0x5A]);
        assert_eq!(
            &R619GB_CODE[1][0x30..0x38],
            &[0x66, 0x8B, 0x14, 0x45, 0x6E, 0x92, 0x5B, 0x00]
        );
        assert_eq!(
            &R619GB_CODE[1][0x48..0x50],
            &[0x66, 0x8B, 0x14, 0x45, 0x58, 0x92, 0x5B, 0x00]
        );
    }

    #[test]
    fn r619gb_4ca6d0_allocates_16_byte_header_with_8287c8() {
        assert_eq!(R619GB_4CA6D0_8287C8, [1; 7]);
        assert_eq!(R619GB_4CA6D0_LIMIT, [0x007F_FF9C; 7]);
        assert_eq!(R619GB_4CA6D0_NEXT[0], 0x053D_DCA0);
        assert_eq!(R619GB_4CA6D0_NEXT[5], 0x02A1_1A20);
        assert_eq!(R619GB_4CA6D0_NEXT[5] - 0x02A1_1A10, 0x10);
        assert_eq!(R619GB_4CA6D0_HEAD[0], 0x053A_48A0);
        assert_eq!(R619GB_4CA6D0_HEAD[2], 0);
        let mut block = [0u8; 16];
        block[0..4].copy_from_slice(&0u32.to_le_bytes());
        block[4..6].copy_from_slice(&R619GB_4CA6D0_WORD4.to_le_bytes());
        block[8..12].copy_from_slice(&R619GB_4CA6D0_DWORD8.to_le_bytes());
        block[12..16].copy_from_slice(&R619GB_4CA6D0_8287C8[0].to_le_bytes());
        assert_eq!(&block[4..6], &[0x05, 0x00]);
        assert_eq!(&block[8..12], &[0x04, 0x00, 0x00, 0x00]);
        assert_eq!(&block[12..16], &[0x01, 0x00, 0x00, 0x00]);
        assert_eq!(
            R619GB_DIRECT_CALLS[2],
            &[(0x13u8, 0x0051_0B60u32), (0x47u8, 0x0051_0C00u32)]
        );
        assert_eq!(&R619GB_CODE[2][0x0B..0x10], &[0xBA, 0x10, 0x00, 0x00, 0x00]);
        assert_eq!(
            &R619GB_CODE[2][0x1F..0x25],
            &[0x66, 0xC7, 0x40, 0x04, 0x05, 0x00]
        );
        assert_eq!(
            &R619GB_CODE[2][0x31..0x37],
            &[0x8B, 0x35, 0xC8, 0x87, 0x82, 0x00]
        );
        assert_eq!(
            &R619GB_CODE[2][0x37..0x3E],
            &[0xC7, 0x40, 0x08, 0x04, 0x00, 0x00, 0x00]
        );
    }

    #[test]
    fn r619gb_4fe7a0_clamps_state_when_over_threshold() {
        let tbits = R619GB_4FE7A0_THRESH_BITS;
        let t = f32::from_bits(tbits);
        assert_eq!(t.to_bits(), 0x4579_FE66);
        assert!((t as f64) > 3999.5 && (t as f64) < 4000.0);
        assert_eq!(f32::from_bits(R619GB_4FE7A0_4000_BITS), 4000.0);
        let step = |rpm: i32, scale_bits: u32, thresh_bits: u32, limit: u8, state: u8, a2: i32| {
            let scale = f32::from_bits(scale_bits);
            let thresh = f32::from_bits(thresh_bits);
            let prod = (rpm as f64) * (scale as f64);
            if prod > (thresh as f64) && limit > R619GB_4FE7A0_LIMIT {
                (R619GB_4FE7A0_LIMIT, R619GB_4FE7A0_NEW_STATE, a2)
            } else {
                (limit, state, a2)
            }
        };
        assert_eq!(step(8000, 0x3F00_0000, tbits, 5, 2, 7), (4, 3, 7));
        assert_eq!(step(8000, 0x3F00_0000, tbits, 4, 2, 7), (4, 2, 7));
        assert_eq!(
            step(8000, 0x3F00_0000, R619GB_4FE7A0_4000_BITS, 5, 2, 7),
            (5, 2, 7)
        );
        assert_eq!(step(0, 0x3F00_0000, tbits, 5, 2, 7), (5, 2, 7));
        assert_eq!(step(8000, 0x7FC0_0000, tbits, 5, 2, 7), (5, 2, 7));
        assert_eq!(step(8000, 0x3F00_0000, 0x7FC0_0000, 5, 2, 7), (5, 2, 7));
        assert_eq!(step(-8000, 0x3F00_0000, tbits, 5, 2, 7), (5, 2, 7));
        assert_eq!(R619GB_4FE7A0_OBJ_PTR_OFF, 0x474);
        assert_eq!(R619GB_4FE7A0_RATE_OFF, 0x178);
        assert_eq!(R619GB_4FE7A0_SCALE_OFF, 0x4A0);
        assert_eq!(R619GB_4FE7A0_THRESH_OFF, 0x43C);
        assert_eq!(R619GB_4FE7A0_STATE_OFF, 0x452);
        assert_eq!(R619GB_4FE7A0_LIMIT_OFF, 0x453);
        assert_eq!(
            &R619GB_CODE[3][0x0C..0x12],
            &[0x8B, 0x80, 0x74, 0x04, 0x00, 0x00]
        );
        assert_eq!(
            &R619GB_CODE[3][0x12..0x18],
            &[0xDB, 0x80, 0x78, 0x01, 0x00, 0x00]
        );
        assert_eq!(
            &R619GB_CODE[3][0x1B..0x21],
            &[0xD8, 0x88, 0xA0, 0x04, 0x00, 0x00]
        );
        assert_eq!(
            &R619GB_CODE[3][0x24..0x2A],
            &[0xD8, 0x98, 0x3C, 0x04, 0x00, 0x00]
        );
        assert_eq!(&R619GB_CODE[3][0x3D..0x40], &[0x83, 0xF8, 0x04]);
        assert_eq!(
            &R619GB_CODE[3][0x45..0x4C],
            &[0xC6, 0x80, 0x53, 0x04, 0x00, 0x00, 0x04]
        );
        assert_eq!(
            &R619GB_CODE[3][0x4F..0x56],
            &[0xC6, 0x80, 0x52, 0x04, 0x00, 0x00, 0x03]
        );
    }

    #[test]
    fn r619gb_523b00_clears_lock_and_dispatches_mode2_event() {
        assert_eq!(R619GB_523B00_MODE, [0; 7]);
        assert_eq!(R619GB_523B00_85356C, [0; 7]);
        assert_eq!(R619GB_523B00_CS[0], 0x00B4_0D20);
        assert_eq!(R619GB_523B00_CS[5], 0);
        assert_eq!(R619GB_523B00_CS[6], 0x001F_0D20);
        assert_eq!(R619GB_523B00_ENTER_IAT[0], 0x778E_00C0);
        assert_eq!(R619GB_523B00_ENTER_IAT[5], 0x77B8_00C0);
        assert_eq!(R619GB_523B00_LEAVE_IAT[0], 0x778D_E8C0);
        assert_eq!(R619GB_523B00_LEAVE_IAT[6], 0x77B7_E8C0);
        assert_eq!(R619GB_523B00_EVENT, 34);
        assert_eq!(R619GB_523B00_EVENT, 0x22);
        let model = |mode: u32, r555510: i32, r517360: i32| -> (u32, i32) {
            if mode == 2 {
                (0, r517360)
            } else {
                (0, r555510)
            }
        };
        assert_eq!(model(0, 7, 9), (0, 7));
        assert_eq!(model(2, 7, 9), (0, 9));
        assert_eq!(
            R619GB_DIRECT_CALLS[4],
            &[(0x30u8, 0x0055_5510u32), (0x50u8, 0x0051_7360u32)]
        );
        assert_eq!(&R619GB_CODE[4][0x09..0x0E], &[0xA1, 0xB4, 0xE3, 0x87, 0x00]);
        assert_eq!(
            &R619GB_CODE[4][0x35..0x3C],
            &[0x83, 0x3D, 0x1C, 0x65, 0x82, 0x00, 0x02]
        );
        assert_eq!(&R619GB_CODE[4][0x45..0x4A], &[0xB8, 0x22, 0x00, 0x00, 0x00]);
    }

    #[test]
    fn r619gb_542ef0_percent_table_with_zero_denominator_gap() {
        assert_eq!(R619GB_542EF0_DEN, [0; 7]);
        assert_eq!(R619GB_542EF0_TABLE_NORMAL[3], 100);
        assert_eq!(R619GB_542EF0_TABLE_DIALOG, [0; 8]);
        fn store(a1: i32, a2: usize, den: i32, table: &mut [i32; 8]) -> i32 {
            if den != 0 && a1 != 0 {
                let q = (100i32).wrapping_mul(a1) / den;
                table[a2] = q;
                q
            } else {
                table[a2] = 0;
                a2 as i32
            }
        }
        let mut t = [7i32; 8];
        assert_eq!(store(1, 2, 3, &mut t), 33);
        assert_eq!(t[2], 33);
        assert_eq!(store(-1, 2, 3, &mut t), -33);
        assert_eq!(t[2], -33);
        assert_eq!(store(50, 4, 200, &mut t), 25);
        assert_eq!(t[4], 25);
        assert_eq!(store(0, 5, 3, &mut t), 5);
        assert_eq!(t[5], 0);
        assert_eq!(store(100, 6, 0, &mut t), 6);
        assert_eq!(t[6], 0);
        assert_eq!(
            &R619GB_CODE[5][0x0E..0x15],
            &[0x83, 0x3D, 0xD4, 0x1B, 0x8B, 0x00, 0x00]
        );
        assert_eq!(&R619GB_CODE[5][0x29..0x2C], &[0xC1, 0xE0, 0x03]);
        assert_eq!(&R619GB_CODE[5][0x2E..0x31], &[0xC1, 0xE2, 0x02]);
        assert_eq!(&R619GB_CODE[5][0x3C..0x3E], &[0xF7, 0xFB]);
        assert_eq!(
            &R619GB_CODE[5][0x41..0x48],
            &[0x89, 0x04, 0x95, 0xA0, 0x1B, 0x8B, 0x00]
        );
    }

    #[test]
    fn r619gb_560982_downsamples_two_packed_7bit_colors() {
        fn pair(s0: u32, s1: u32) -> (u32, u32) {
            let v4 = (s0 << 8) & R619GB_560982_MASK_HI;
            let v5 = (s1 & R619GB_560982_MASK_7F7F) | v4 | ((s1 >> 8) & R619GB_560982_MASK_MID);
            let t = s0.wrapping_add(v5);
            let d1 = v4 | ((t >> 1) & R619GB_560982_MASK_OUT1);
            let d0 = (s0 & R619GB_560982_MASK_KEEP0) | ((t >> 9) & R619GB_560982_MASK_MID);
            (d0, d1)
        }
        assert_eq!(
            pair(R619GB_560982_DUMP_S0, R619GB_560982_DUMP_S1),
            (R619GB_560982_DUMP_D0, R619GB_560982_DUMP_D1)
        );
        assert_eq!(pair(0x7F7F_7F7F, 0x7F7F_7F7F), (0x7F7F_7F7F, 0x7F7F_7F7F));
        assert_eq!(pair(0, 0), (0, 0));
        assert_eq!(pair(0x1234_5678, 0x9ABC_DEF0), (0x1223_5678, 0x3427_5A74));
        for &(a, b) in &[(0x1234_5678u32, 0x9ABC_DEF0u32), (0x0072_6163, 0x3030_3030)] {
            let (d0, d1) = pair(a, b);
            assert_eq!((d0 | d1) & 0x8080_8080, 0);
        }
        assert_eq!(
            &R619GB_CODE[6][0x10..0x16],
            &[0x81, 0xE7, 0x7F, 0x7F, 0x00, 0x00]
        );
        assert_eq!(
            &R619GB_CODE[6][0x19..0x1F],
            &[0x81, 0xE1, 0x00, 0x00, 0x00, 0x7F]
        );
        assert_eq!(
            &R619GB_CODE[6][0x33..0x39],
            &[0x81, 0xE6, 0x7F, 0x7F, 0x00, 0x7F]
        );
        assert_eq!(&R619GB_CODE[6][0x55..0x57], &[0x75, 0xAD]);
    }

    #[test]
    fn r619gb_564520_drains_stream_calls_253_handler_and_clears_bit0() {
        assert_eq!(R619GB_564520_END, 255);
        assert_eq!(R619GB_564520_SPECIAL, 253);
        assert_eq!(R619GB_564520_SPECIAL, 0xFD);
        let mut flags = 0x03u8;
        let slot_off = if flags & R619GB_564520_FLAG_BIT1 != 0 {
            8
        } else {
            4
        };
        assert_eq!(slot_off, 8);
        let events = [253u32, 7, 253, 255, 253];
        let mut hits = 0;
        for e in events {
            if e == 0xFF {
                break;
            }
            if e == R619GB_564520_SPECIAL {
                hits += 1;
            }
        }
        assert_eq!(hits, 2);
        flags &= R619GB_564520_CLEAR_BIT0;
        assert_eq!(flags, 0x02);
        let mut flags0 = 0x01u8;
        let slot0 = if flags0 & 2 != 0 { 8 } else { 4 };
        assert_eq!(slot0, 4);
        flags0 &= 0xFE;
        assert_eq!(flags0, 0);
        assert_eq!(
            R619GB_DIRECT_CALLS[7],
            &[(0x2Au8, 0x0057_99D0u32), (0x42u8, 0x0057_9C5Cu32)]
        );
        assert_eq!(&R619GB_CODE[7][0x0E..0x12], &[0xF6, 0x40, 0x03, 0x02]);
        assert_eq!(&R619GB_CODE[7][0x16..0x19], &[0x83, 0xC0, 0x04]);
        assert_eq!(&R619GB_CODE[7][0x4B..0x4E], &[0x83, 0xC0, 0x08]);
        assert_eq!(
            &R619GB_CODE[7][0x33..0x3B],
            &[0x81, 0x7C, 0x24, 0x04, 0xFD, 0x00, 0x00, 0x00]
        );
        assert_eq!(&R619GB_CODE[7][0x50..0x54], &[0x80, 0x67, 0x03, 0xFE]);
    }

    #[test]
    fn r619gb_568740_signed_64bit_product_with_abs_negate_helpers() {
        assert_eq!(R619GB_568740_DUMP_A as i32, 7_496_035);
        assert_eq!(R619GB_568740_DUMP_B as i32, 808_464_432);
        let p = (R619GB_568740_DUMP_A as i64) * (R619GB_568740_DUMP_B as i64);
        assert_eq!(p as u64, R619GB_568740_DUMP_PRODUCT);
        assert_eq!((-2i64) * 3, -6);
        assert_eq!((i32::MIN as i64) * 1, i32::MIN as i64);
        assert_eq!((i32::MIN as i64) * (i32::MIN as i64), 1i64 << 62);
        assert_eq!(
            R619GB_DIRECT_CALLS[8],
            &[(0x19u8, 0x0056_86B0u32), (0x48u8, 0x0056_8AE0u32)]
        );
        assert_eq!(&R619GB_CODE[8][0x0A..0x0E], &[0x85, 0xC0, 0x7C, 0x23]);
        assert_eq!(&R619GB_CODE[8][0x12..0x15], &[0x80, 0xF3, 0x01]);
        assert_eq!(&R619GB_CODE[8][0x19..0x1E], &[0xE8, 0x52, 0xFF, 0xFF, 0xFF]);
        assert_eq!(&R619GB_CODE[8][0x48..0x4D], &[0xE8, 0x53, 0x03, 0x00, 0x00]);
    }

    #[test]
    fn r619gb_57c560_selects_three_handlers_by_dword_5c3958() {
        assert_eq!(R619GB_57C560_FLAG, [1; 7]);
        assert_eq!(R619GB_57C560_TARGETS[0], 0x009F_03C4);
        assert_eq!(R619GB_57C560_TARGETS[2], 0x009F_03D0);
        assert_eq!(R619GB_57C560_TARGETS[1] - R619GB_57C560_TARGETS[0], 8);
        assert_eq!(R619GB_57C560_TRUE_FNS[0], 0x0058_6010);
        assert_eq!(R619GB_57C560_TRUE_FNS[2], 0x0058_63F0);
        assert_eq!(R619GB_57C560_FALSE_FNS[0], 0x0058_65A8);
        assert_eq!(R619GB_57C560_FALSE_FNS[2], 0x0058_69E0);
        let model = |flag: u32| -> [u32; 3] {
            if flag != 0 {
                R619GB_57C560_TRUE_FNS
            } else {
                R619GB_57C560_FALSE_FNS
            }
        };
        assert_eq!(model(1), [0x0058_6010, 0x0058_61F0, 0x0058_63F0]);
        assert_eq!(model(0), [0x0058_65A8, 0x0058_67B0, 0x0058_69E0]);
        assert_eq!(
            &R619GB_CODE[9][0x02..0x09],
            &[0x83, 0x3D, 0x58, 0x39, 0x5C, 0x00, 0x00]
        );
        assert_eq!(&R619GB_CODE[9][0x0B..0x10], &[0xBF, 0x10, 0x60, 0x58, 0x00]);
        assert_eq!(&R619GB_CODE[9][0x33..0x38], &[0xB9, 0xA8, 0x65, 0x58, 0x00]);
    }

    #[test]
    fn r619gb_473120_writes_word_slot_and_propagates_4757b0_status() {
        assert_eq!(R619GB_473120_HANDLE0, [10; 7]);
        assert_eq!(R619GB_473120_HANDLE1, [0; 7]);
        assert_eq!(R619GB_473120_TABLE_NONZERO, [23; 7]);
        assert_eq!(R619GB_473120_TABLE10[0], 0x052F_5120);
        assert_eq!(R619GB_473120_TABLE10[6], 0x028E_5120);
        fn apply(a2: i32, a3: i32, v6: i32, buf: &mut [u8]) -> i32 {
            if !(0..=1).contains(&a2) {
                return -1;
            }
            let off = R619GB_473120_WRITE_OFF as usize + 2 * a2 as usize;
            buf[off..off + 2].copy_from_slice(&(a3 as u16).to_le_bytes());
            if v6 != 0 {
                -1
            } else {
                0
            }
        }
        let mut buf = vec![0u8; 0x330];
        assert_eq!(apply(0, 0x1234, 0, &mut buf), 0);
        assert_eq!(&buf[0x324..0x326], &[0x34, 0x12]);
        assert_eq!(apply(1, -2, 0, &mut buf), 0);
        assert_eq!(&buf[0x326..0x328], &[0xFE, 0xFF]);
        assert_eq!(apply(2, 1, 0, &mut buf), -1);
        assert_eq!(&buf[0x328..0x32A], &[0, 0]);
        assert_eq!(apply(0, 1, 5, &mut buf), -1);
        assert_eq!(
            R619GB_DIRECT_CALLS[10],
            &[
                (0x12u8, 0x0047_34F0u32),
                (0x3Bu8, 0x0047_57B0u32),
                (0x43u8, 0x004C_1A50u32),
            ]
        );
        assert_eq!(&R619GB_CODE[10][0x1A..0x1E], &[0x83, 0x7D, 0xF0, 0x00]);
        assert_eq!(&R619GB_CODE[10][0x20..0x24], &[0x83, 0x7D, 0xF0, 0x01]);
        assert_eq!(
            &R619GB_CODE[10][0x31..0x38],
            &[0x66, 0x89, 0x82, 0x24, 0x03, 0x00, 0x00]
        );
        assert_eq!(
            &R619GB_CODE[10][0x54..0x59],
            &[0xB8, 0xFF, 0xFF, 0xFF, 0xFF]
        );
    }

    #[test]
    fn r619gb_4a44d0_returns_240_and_sets_mode_flag_bits() {
        assert_eq!(R619GB_4A44D0_FLAGS, [0; 7]);
        assert_eq!(R619GB_4A44D0_RET, 240);
        assert_eq!(R619GB_4A44D0_BITS, [0, 8, 0x10, 0x20]);
        fn call(a1: u32, flags: &mut u8) -> i32 {
            match a1 {
                1..=3 => {
                    *flags |= R619GB_4A44D0_BITS[a1 as usize];
                    R619GB_4A44D0_RET
                }
                _ => 0,
            }
        }
        let mut f = 0u8;
        assert_eq!(call(0, &mut f), 0);
        assert_eq!(f, 0);
        assert_eq!(call(4, &mut f), 0);
        assert_eq!(f, 0);
        assert_eq!(call(1, &mut f), 240);
        assert_eq!(f, 0x08);
        assert_eq!(call(2, &mut f), 240);
        assert_eq!(f, 0x18);
        assert_eq!(call(3, &mut f), 240);
        assert_eq!(f, 0x38);
        assert_eq!(call(0xFFFF_FFFF, &mut f), 0);
        assert_eq!(f, 0x38);
        assert_eq!(&R619GB_CODE[11][0x12..0x15], &[0x83, 0xF8, 0x02]);
        assert_eq!(
            &R619GB_CODE[11][0x20..0x27],
            &[0xC7, 0x45, 0xFC, 0xF0, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R619GB_CODE[11][0x27..0x2E],
            &[0x80, 0x0D, 0x0C, 0x48, 0x7C, 0x00, 0x08]
        );
        assert_eq!(
            &R619GB_CODE[11][0x37..0x3E],
            &[0x80, 0x0D, 0x0C, 0x48, 0x7C, 0x00, 0x10]
        );
        assert_eq!(
            &R619GB_CODE[11][0x47..0x4E],
            &[0x80, 0x0D, 0x0C, 0x48, 0x7C, 0x00, 0x20]
        );
    }

    #[test]
    fn r619gb_511f40_max_over_600x16_dump_table_window() {
        assert_eq!(R619GB_511F40_ROWS * R619GB_511F40_COLS, 9600);
        assert_eq!(R619GB_511F40_ROW0, [12; 16]);
        assert_eq!(R619GB_511F40_INPUTLIVE_ROW1[7], 8);
        assert_eq!(R619GB_511F40_INPUTLIVE_ROW1[8], 0);
        fn max_window(table: &[[u32; 16]; 600], a1: usize, mut a2: i32, mut a3: i32) -> u32 {
            let mut best = 0u32;
            while a2 < 600 && a3 > 0 {
                let v = table[a2 as usize][a1];
                if v > best {
                    best = v;
                }
                a2 += 1;
                a3 -= 1;
            }
            best
        }
        let mut t = [[0u32; 16]; 600];
        t[0] = R619GB_511F40_ROW0;
        assert_eq!(max_window(&t, 0, 0, 600), 12);
        assert_eq!(max_window(&t, 15, 0, 600), 12);
        assert_eq!(max_window(&t, 0, 1, 600), 0);
        assert_eq!(max_window(&t, 0, 0, 0), 0);
        assert_eq!(max_window(&t, 0, 600, 10), 0);
        assert_eq!(max_window(&t, 0, 599, 10), 0);
        t[1] = R619GB_511F40_INPUTLIVE_ROW1;
        assert_eq!(max_window(&t, 0, 0, 600), 12);
        assert_eq!(max_window(&t, 0, 1, 1), 8);
        assert_eq!(max_window(&t, 7, 1, 1), 8);
        assert_eq!(max_window(&t, 8, 1, 1), 0);
        assert_eq!(
            &R619GB_CODE[12][0x15..0x1C],
            &[0x81, 0x7D, 0xF0, 0x58, 0x02, 0x00, 0x00]
        );
        assert_eq!(&R619GB_CODE[12][0x27..0x2A], &[0xC1, 0xE0, 0x06]);
        assert_eq!(
            &R619GB_CODE[12][0x2D..0x34],
            &[0x8B, 0x84, 0x90, 0x98, 0x8E, 0x84, 0x00]
        );
        assert_eq!(&R619GB_CODE[12][0x4A..0x4D], &[0xFF, 0x45, 0xF0]);
        assert_eq!(&R619GB_CODE[12][0x50..0x53], &[0xFF, 0x4D, 0xF4]);
    }

    #[test]
    fn r619gb_582910_big_endian_signed_read_1_2_3_bytes() {
        fn read(bytes: &[u8]) -> i32 {
            let mut i: i32 = 0;
            for &b in bytes {
                i = (i << 8).wrapping_add(b as i32);
            }
            match bytes.len() {
                1 if i > 0x7F => i - 0x100,
                2 if i > 0x7FFF => i - 0x10000,
                3 if i > 0x7F_FFFF => i - 0x100_0000,
                _ => i,
            }
        }
        assert_eq!(read(R619GB_582910_DUMP_CAR), 6_513_010);
        assert_eq!(read(R619GB_582910_DUMP_ZERO2), 12_336);
        assert_eq!(read(&[0x7F]), 127);
        assert_eq!(read(&[0x80]), -128);
        assert_eq!(read(&[0xFF]), -1);
        assert_eq!(read(&[0x7F, 0xFF]), 32767);
        assert_eq!(read(&[0x80, 0x00]), -32768);
        assert_eq!(read(&[0xFF, 0xFF]), -1);
        assert_eq!(read(&[0x7F, 0xFF, 0xFF]), 8_388_607);
        assert_eq!(read(&[0x80, 0x00, 0x00]), -8_388_608);
        assert_eq!(read(&[0xFF, 0xFF, 0xFF]), -1);
        assert_eq!(read(&[0x80, 0x00, 0x00, 0x00]), i32::MIN);
        assert_eq!(read(&[0x7F, 0xFF, 0xFF, 0xFF]), i32::MAX);
        assert_eq!(read(&[]), 0);
        assert_eq!(R619GB_582910_LIMIT1, 127);
        assert_eq!(R619GB_582910_LIMIT2, 32767);
        assert_eq!(R619GB_582910_LIMIT3, 8_388_607);
        assert_eq!(&R619GB_CODE[13][0x1E..0x21], &[0x83, 0xF9, 0x7F]);
        assert_eq!(
            &R619GB_CODE[13][0x28..0x2E],
            &[0x81, 0xF9, 0xFF, 0x7F, 0x00, 0x00]
        );
        assert_eq!(
            &R619GB_CODE[13][0x35..0x3B],
            &[0x81, 0xF9, 0xFF, 0xFF, 0x7F, 0x00]
        );
        assert_eq!(
            &R619GB_CODE[13][0x3D..0x43],
            &[0x81, 0xE9, 0x00, 0x00, 0x00, 0x01]
        );
        assert_eq!(
            &R619GB_CODE[13][0x49..0x4F],
            &[0x81, 0xE9, 0x00, 0x01, 0x00, 0x00]
        );
        assert_eq!(
            &R619GB_CODE[13][0x51..0x57],
            &[0x81, 0xE9, 0x00, 0x00, 0x01, 0x00]
        );
    }
}
