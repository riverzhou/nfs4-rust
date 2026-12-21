//! Round 620 Batch GJ -- dump-numeric alignment of 14 functions (110-111 B).
//!
//! Evidence: every code byte, direct `call rel32` target and immediate below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! The dump globals/tables quoted in the tests were read through the same kit.

#![allow(dead_code)]

pub const R620GJ_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R620GJ_NAMES: [&str; 14] = [
    "sub_48E490",
    "sub_4C1F70",
    "sub_4C2740",
    "sub_4C62F0",
    "sub_522300",
    "sub_559500",
    "sub_55FFA0",
    "sub_560A7C",
    "sub_41B0A0",
    "sub_4411E0",
    "sub_446960",
    "sub_504DD0",
    "sub_517F70",
    "sub_530240",
];

pub const R620GJ_EAS: [u32; 14] = [
    0x0048E490, 0x004C1F70, 0x004C2740, 0x004C62F0, 0x00522300, 0x00559500, 0x0055FFA0, 0x00560A7C,
    0x0041B0A0, 0x004411E0, 0x00446960, 0x00504DD0, 0x00517F70, 0x00530240,
];

pub const R620GJ_SIZES: [u16; 14] = [
    110, 110, 110, 110, 110, 110, 110, 110, 111, 111, 111, 111, 111, 111,
];

pub const R620GJ_CODE_SHA256: [&str; 14] = [
    "5f0b233aea7adc3b19579f3b36f95b6f32fee522bcd5b2b7e26863735b6065f7",
    "f1f79f655924579b8ffc9b2e2b9aaa28d9623a154c3a94edc888043e2f7b565f",
    "a77b9859d7c6a5f41e660f013c2263f60cd6dbedf7998985228ff34384bc1d56",
    "c71ca9920f4bca6cb4d4b3c1d08eb9744a9c20f3be55bfdd80bc80e8080f92e6",
    "fc5cbf1a914fb2a38abe33fca7d6520645c2a0f7cd92d154c42b44b03ad565ef",
    "2fe490461853fd95674eb0a44a4cdfbe712bab828e2864c1ae78bdbc2a22c077",
    "741ea5d390ab3c570e0d1e254eae9020cd1b38cef875fee9d5af9bcb430d1df0",
    "28cb700a03f2d7cbb08867aa147c1a989d6b73532bcbea85253adc6a92c9f876",
    "1bd82c54d9a809e340474f91775b5765b7db1ac6c7fc65d6b4c57b39b0eb08cb",
    "96a5eeafd171365badffbeb2d8d008c4791318fad5b9b5a8bd978b03f15669fc",
    "c090baabc45e924b1c307e6f96d6466db4540f2260f060cc54793d3d9425890f",
    "6e96e48fbcfb1ad0992c3eefa1c1641cc8f655dda3094e11d82f6e3a5dd53b11",
    "d60766ed37ed7cf7438c93a6a6706a120000ab1f787f1c75888572f4ebb7a65d",
    "58f530189638798bfbbf30cf126a36224bbce3195c500e50f62276d6b4dc0717",
];

pub const R620GJ_CODE_FNV64: [u64; 14] = [
    0x9D8A34816EC8C690,
    0x36D29FBA939ECCF5,
    0xCEECADF335534207,
    0xE75F53210B042403,
    0x57CE9B6781A649B0,
    0x6173F94C318FD7A1,
    0xCB7795D805F61B12,
    0x918A14F77BB2FF18,
    0x11E647A07BE7DC89,
    0x6260585CCF648ECF,
    0x47BEE994FE9FEB49,
    0x7A03983AC43D0A40,
    0xA79E12A273D681B8,
    0x9B662179955BF693,
];

pub const R620GJ_CODE: [&[u8]; 14] = [
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x31, 0xD2, 0x89, 0x55, 0xFC,
        0xEB, 0x06, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x8B, 0x55, 0xFC, 0x8D, 0x04, 0x95, 0x00,
        0x00, 0x00, 0x00, 0x29, 0xD0, 0x83, 0x3C, 0x85, 0xB4, 0x64, 0x5B, 0x00, 0x00, 0x74, 0x37,
        0x8B, 0x55, 0xFC, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0x8B, 0x14, 0x85,
        0xB8, 0x64, 0x5B, 0x00, 0x8B, 0x45, 0xF8, 0xE8, 0xA8, 0x90, 0x0B, 0x00, 0x85, 0xC0, 0x75,
        0xC5, 0x8B, 0x55, 0xFC, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0x8B, 0x04,
        0x85, 0xB4, 0x64, 0x5B, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3, 0xB8, 0xFF, 0xFF, 0xFF, 0xFF,
        0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x18, 0x89, 0xF3, 0x89, 0x45, 0xFC,
        0x8D, 0x7D, 0xF0, 0xBE, 0x80, 0x1D, 0x74, 0x00, 0xA5, 0xA5, 0x6A, 0x00, 0x8B, 0x45, 0xFC,
        0x50, 0x2E, 0xFF, 0x15, 0xA0, 0xF6, 0x58, 0x00, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x00,
        0x75, 0x08, 0x8D, 0x7D, 0xE8, 0x8D, 0x75, 0xF0, 0xEB, 0x24, 0x8D, 0x45, 0xF0, 0x50, 0x6A,
        0x00, 0x6A, 0x00, 0x8B, 0x45, 0xF8, 0x50, 0x2E, 0xFF, 0x15, 0x64, 0xF5, 0x58, 0x00, 0x8B,
        0x45, 0xF8, 0x50, 0x8D, 0x7D, 0xE8, 0x8D, 0x75, 0xF0, 0x2E, 0xFF, 0x15, 0x9C, 0xF6, 0x58,
        0x00, 0xA5, 0xA5, 0x8D, 0x75, 0xE8, 0x89, 0xDF, 0xA5, 0xA5, 0x89, 0xD8, 0x89, 0xEC, 0x5D,
        0x5F, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x31, 0xD2, 0x89, 0x55, 0xFC, 0xD9,
        0x05, 0x60, 0x3D, 0x7C, 0x00, 0x8B, 0x0D, 0x18, 0x3C, 0x7C, 0x00, 0xD9, 0x1D, 0xF4, 0x74,
        0x72, 0x00, 0x85, 0xC9, 0x75, 0x05, 0xE8, 0x07, 0xFF, 0xFF, 0xFF, 0x31, 0xDB, 0x89, 0x5D,
        0xFC, 0xE8, 0xDD, 0xF9, 0x08, 0x00, 0x31, 0xC0, 0xE8, 0x86, 0xC2, 0xFD, 0xFF, 0xB8, 0x01,
        0x00, 0x00, 0x00, 0xE8, 0xBC, 0xC2, 0xFD, 0xFF, 0x85, 0xC0, 0x75, 0x1F, 0x81, 0x7D, 0xFC,
        0x80, 0x01, 0x00, 0x00, 0x7D, 0x16, 0xE8, 0xCA, 0x3C, 0x06, 0x00, 0xE8, 0xB5, 0xF9, 0x08,
        0x00, 0x01, 0x45, 0xFC, 0x81, 0x7D, 0xFC, 0x80, 0x01, 0x00, 0x00, 0x7E, 0xD3, 0x89, 0xEC,
        0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x00,
        0x74, 0x55, 0x83, 0x3D, 0xEC, 0x4B, 0x7C, 0x00, 0x00, 0x75, 0x4C, 0xA1, 0x54, 0x3A, 0x74,
        0x00, 0x89, 0x45, 0xFC, 0x8B, 0x1D, 0xF4, 0x4B, 0x7C, 0x00, 0x83, 0xFB, 0x01, 0x74, 0x39,
        0x83, 0xFB, 0x04, 0x74, 0x34, 0x83, 0xFB, 0x02, 0x74, 0x2F, 0xB8, 0xB0, 0x21, 0x74, 0x00,
        0xE8, 0x8F, 0x09, 0x00, 0x00, 0x85, 0xC0, 0x74, 0x21, 0x8B, 0x55, 0xFC, 0x8D, 0x04, 0xD5,
        0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0x01, 0xC0, 0x8D, 0x98, 0xA8, 0x18, 0x00, 0x00, 0x8B,
        0x45, 0xF8, 0xBA, 0xB0, 0x21, 0x74, 0x00, 0xE8, 0xCA, 0xB3, 0x08, 0x00, 0x31, 0xC0, 0x89,
        0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0xA1, 0x9C, 0x5B, 0x65, 0x00, 0x40, 0x69,
        0xC0, 0x14, 0x36, 0x00, 0x00, 0x89, 0x45, 0xFC, 0x8B, 0x55, 0xFC, 0xB8, 0x3D, 0xED, 0x59,
        0x00, 0x31, 0xDB, 0xE8, 0x6A, 0x36, 0x02, 0x00, 0xA3, 0x04, 0x75, 0x86, 0x00, 0x31, 0xD2,
        0x89, 0x55, 0xF8, 0xEB, 0x06, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0xA1, 0x9C, 0x5B, 0x65,
        0x00, 0x40, 0x3B, 0x45, 0xF8, 0x7E, 0x25, 0x69, 0x55, 0xF8, 0x14, 0x36, 0x00, 0x00, 0xA1,
        0x04, 0x75, 0x86, 0x00, 0xC7, 0x44, 0x02, 0x0C, 0x00, 0x00, 0x00, 0x00, 0x69, 0x55, 0xF8,
        0x14, 0x36, 0x00, 0x00, 0xC7, 0x44, 0x02, 0x10, 0x00, 0x00, 0x00, 0x00, 0xEB, 0xCA, 0x89,
        0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x52, 0x89, 0xC3, 0x80, 0x78, 0x4B, 0x00, 0x75, 0x17, 0x8B, 0x53, 0x18, 0x83, 0xFA,
        0xFF, 0x75, 0x45, 0x89, 0xD8, 0xE8, 0x17, 0xC6, 0xFE, 0xFF, 0xB8, 0x01, 0x00, 0x00, 0x00,
        0x5A, 0x5B, 0xC3, 0x8A, 0x53, 0x4B, 0xC6, 0x43, 0x4A, 0x01, 0x84, 0xD2, 0x74, 0xDE, 0x31,
        0xC0, 0xE8, 0xAD, 0xD2, 0xFE, 0xFF, 0x85, 0xC0, 0x74, 0x19, 0x31, 0xC0, 0xE8, 0x52, 0x12,
        0xFF, 0xFF, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xE8, 0x48, 0xD2, 0xFE, 0xFF, 0x80, 0x7B, 0x4B,
        0x00, 0x75, 0xDE, 0xEB, 0xBA, 0xE8, 0x3B, 0xD2, 0xFE, 0xFF, 0xEB, 0xE7, 0x51, 0x52, 0xE8,
        0x8C, 0x53, 0x03, 0x00, 0x59, 0x89, 0xD8, 0xE8, 0xCA, 0xC5, 0xFE, 0xFF, 0xB8, 0x01, 0x00,
        0x00, 0x00, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x89, 0xC1, 0x80, 0x3D, 0x70, 0xF3, 0x9E, 0x00, 0x00, 0x75, 0x08, 0xB8, 0xF6,
        0xFF, 0xFF, 0xFF, 0x59, 0x5B, 0xC3, 0x89, 0xC8, 0xE8, 0x14, 0x3C, 0x00, 0x00, 0x85, 0xC0,
        0x75, 0x33, 0x89, 0xC8, 0xC1, 0xE0, 0x02, 0x29, 0xC8, 0x8B, 0x04, 0x85, 0x38, 0x00, 0x9F,
        0x00, 0x31, 0xC9, 0x66, 0x8B, 0x48, 0x06, 0x39, 0xCA, 0x7D, 0x23, 0xC1, 0xE2, 0x02, 0x8A,
        0x58, 0x04, 0x01, 0xC2, 0x80, 0xFB, 0x04, 0x75, 0x1B, 0x83, 0x7A, 0x14, 0x00, 0x74, 0x10,
        0xB8, 0x01, 0x00, 0x00, 0x00, 0x59, 0x5B, 0xC3, 0xB8, 0xF8, 0xFF, 0xFF, 0xFF, 0x59, 0x5B,
        0xC3, 0x31, 0xC0, 0x59, 0x5B, 0xC3, 0x83, 0x7A, 0x0C, 0x00, 0x74, 0xF5, 0xB8, 0x01, 0x00,
        0x00, 0x00, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x56, 0x57, 0x89, 0xC6, 0x89, 0xD7, 0x8B, 0x06, 0x89, 0xC1, 0x01, 0xC0, 0xC1, 0xE9,
        0x02, 0x81, 0xE1, 0x1F, 0x1F, 0x1F, 0x1F, 0x29, 0xC8, 0x05, 0x10, 0x10, 0x10, 0x10, 0x83,
        0xC6, 0x08, 0x89, 0xC1, 0x89, 0xC2, 0xC1, 0xE9, 0x18, 0x25, 0x00, 0xFF, 0xFF, 0x00, 0xC1,
        0xE2, 0x18, 0x09, 0xC8, 0x09, 0xD0, 0x89, 0x07, 0x8B, 0x46, 0xFC, 0x89, 0xC1, 0x01, 0xC0,
        0xC1, 0xE9, 0x02, 0x81, 0xE1, 0x1F, 0x1F, 0x1F, 0x1F, 0x29, 0xC8, 0x05, 0x10, 0x10, 0x10,
        0x10, 0x83, 0xC7, 0x08, 0x89, 0xC1, 0x89, 0xC2, 0xC1, 0xE9, 0x18, 0x25, 0x00, 0xFF, 0xFF,
        0x00, 0xC1, 0xE2, 0x18, 0x09, 0xC8, 0x09, 0xD0, 0x83, 0xEB, 0x02, 0x89, 0x47, 0xFC, 0x7F,
        0x9D, 0x5F, 0x5E, 0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x1C, 0x89, 0xF2, 0x89, 0x45, 0xFC,
        0x8B, 0x5D, 0xFC, 0x83, 0xC3, 0x08, 0x8B, 0x45, 0xFC, 0x8B, 0x80, 0xB0, 0x05, 0x00, 0x00,
        0x8D, 0x4D, 0xF0, 0x83, 0xC0, 0x08, 0xD9, 0x00, 0xD8, 0x23, 0xD9, 0x40, 0x04, 0xD8, 0x63,
        0x04, 0xD9, 0x40, 0x08, 0xD8, 0x63, 0x08, 0xD9, 0x59, 0x08, 0xD9, 0x59, 0x04, 0xD9, 0x19,
        0x8B, 0x45, 0xFC, 0x8B, 0x80, 0xB0, 0x05, 0x00, 0x00, 0xD9, 0x80, 0x18, 0x08, 0x00, 0x00,
        0x8B, 0x45, 0xFC, 0x8D, 0x7D, 0xE4, 0x8D, 0x75, 0xF0, 0xD9, 0x98, 0x28, 0x08, 0x00, 0x00,
        0xA5, 0xA5, 0xA5, 0x8D, 0x75, 0xE4, 0x89, 0xD7, 0xA5, 0xA5, 0xA5, 0x89, 0xD0, 0x89, 0xEC,
        0x5D, 0x5F, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x8B, 0x45,
        0xF8, 0x83, 0x78, 0x04, 0x00, 0x74, 0x54, 0x8B, 0x45, 0xF8, 0x8B, 0x40, 0x04, 0x8D, 0x98,
        0xF8, 0x00, 0x00, 0x00, 0x8B, 0x90, 0xF8, 0x00, 0x00, 0x00, 0x83, 0xC0, 0x08, 0xE8, 0xA0,
        0x88, 0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x2A, 0x8B, 0x5D, 0xF8, 0x83, 0xC3, 0x78, 0x8B, 0x55,
        0xF8, 0x8B, 0x52, 0x78, 0x8B, 0x45, 0xF8, 0x83, 0xC0, 0x14, 0xE8, 0x85, 0x88, 0xFF, 0xFF,
        0x85, 0xC0, 0x74, 0x0F, 0x8B, 0x45, 0xFC, 0xFF, 0x04, 0xC5, 0xD8, 0xA9, 0x65, 0x00, 0x89,
        0xEC, 0x5D, 0x5B, 0xC3, 0x8B, 0x45, 0xFC, 0x31, 0xDB, 0x89, 0x1C, 0xC5, 0xD8, 0xA9, 0x65,
        0x00, 0x89, 0xEC, 0x5D, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0xA1, 0x54, 0x6D, 0x9E, 0x00, 0x89, 0x45, 0xFC,
        0x8B, 0x15, 0xF8, 0x60, 0x67, 0x00, 0xA1, 0xF0, 0x60, 0x67, 0x00, 0xC1, 0xE2, 0x03, 0x01,
        0xC2, 0xA1, 0xF4, 0x60, 0x67, 0x00, 0x03, 0x42, 0x04, 0x3B, 0x45, 0xFC, 0x7D, 0x3E, 0x8B,
        0x45, 0xFC, 0xA3, 0xF4, 0x60, 0x67, 0x00, 0x31, 0xC0, 0xFF, 0x12, 0x85, 0xC0, 0x75, 0x2E,
        0x8B, 0x15, 0xF0, 0x60, 0x67, 0x00, 0xA1, 0xF8, 0x60, 0x67, 0x00, 0x83, 0x7C, 0xC2, 0x08,
        0x00, 0x74, 0x03, 0x40, 0xEB, 0x02, 0x31, 0xC0, 0x8B, 0x15, 0xF0, 0x60, 0x67, 0x00, 0xA3,
        0xF8, 0x60, 0x67, 0x00, 0xC1, 0xE0, 0x03, 0x01, 0xC2, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xFF,
        0x12, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0xBA, 0x04, 0x01, 0x00, 0x00, 0x89,
        0x55, 0xF8, 0xB8, 0x90, 0x86, 0x82, 0x00, 0x89, 0xD3, 0x31, 0xD2, 0xE8, 0x21, 0x1E, 0x04,
        0x00, 0x8D, 0x45, 0xFC, 0x50, 0x68, 0x3F, 0x00, 0x0F, 0x00, 0x6A, 0x00, 0x68, 0x46, 0xC8,
        0x59, 0x00, 0x68, 0x01, 0x00, 0x00, 0x80, 0x2E, 0xFF, 0x15, 0x98, 0xF4, 0x58, 0x00, 0x89,
        0x45, 0xF4, 0x8B, 0x4D, 0xF4, 0x85, 0xC9, 0x75, 0x1E, 0x8D, 0x45, 0xF8, 0x50, 0x68, 0x90,
        0x86, 0x82, 0x00, 0x51, 0x51, 0x68, 0x87, 0xC8, 0x59, 0x00, 0x8B, 0x45, 0xFC, 0x50, 0x2E,
        0xFF, 0x15, 0x9C, 0xF4, 0x58, 0x00, 0x89, 0x45, 0xF4, 0xB8, 0x90, 0x86, 0x82, 0x00, 0x89,
        0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x31, 0xD2,
        0x89, 0x55, 0xFC, 0x83, 0x3D, 0x88, 0x36, 0x85, 0x00, 0x00, 0x74, 0x11, 0xFF, 0x15, 0x78,
        0x5F, 0x82, 0x00, 0x89, 0x45, 0xFC, 0x31, 0xDB, 0x89, 0x1D, 0x88, 0x36, 0x85, 0x00, 0x83,
        0x3D, 0xE8, 0x35, 0x85, 0x00, 0x00, 0x74, 0x17, 0x6A, 0x00, 0x6A, 0x00, 0x8B, 0x3D, 0xE8,
        0x35, 0x85, 0x00, 0x57, 0xFF, 0x15, 0x9C, 0x5E, 0x82, 0x00, 0x83, 0xC4, 0x0C, 0x89, 0x45,
        0xFC, 0x31, 0xC0, 0xA3, 0x84, 0x36, 0x85, 0x00, 0x8B, 0x45, 0xF8, 0x83, 0x78, 0x54, 0x00,
        0x74, 0x0B, 0x8B, 0x45, 0xFC, 0x31, 0xD2, 0x8B, 0x4D, 0xF8, 0xFF, 0x51, 0x54, 0x89, 0xEC,
        0x5D, 0x5F, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x89, 0x45, 0xEC, 0x89, 0x55, 0xF0, 0x89, 0x5D,
        0xF4, 0x31, 0xD2, 0x89, 0x55, 0xFC, 0xEB, 0x06, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x8B,
        0x45, 0xFC, 0x3B, 0x45, 0xF4, 0x7D, 0x43, 0x31, 0xF6, 0x89, 0x75, 0xF8, 0xEB, 0x0A, 0x83,
        0x45, 0xF8, 0x02, 0x8B, 0x45, 0xEC, 0xFF, 0x45, 0xEC, 0x8B, 0x45, 0xF0, 0x83, 0xE0, 0x01,
        0x3B, 0x45, 0xF8, 0x7E, 0x06, 0x8B, 0x45, 0xF0, 0x40, 0xEB, 0x03, 0x8B, 0x45, 0xF0, 0x85,
        0xC0, 0x74, 0xC9, 0x8B, 0x45, 0xEC, 0xF6, 0x00, 0x0F, 0x74, 0x08, 0x8B, 0x45, 0xEC, 0xF6,
        0x00, 0xF0, 0x75, 0xCE, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5E, 0xC3, 0x31,
        0xC0, 0x89, 0xEC, 0x5D, 0x5E, 0xC3,
    ],
];

pub const R620GJ_DIRECT_CALLS: [&[(u8, u32)]; 14] = [
    &[(0x43, 0x00547580)],
    &[],
    &[
        (0x24, 0x004C2670),
        (0x2E, 0x00552150),
        (0x35, 0x0049EA00),
        (0x3F, 0x0049EA40),
        (0x51, 0x00526460),
        (0x56, 0x00552150),
    ],
    &[(0x3C, 0x004C6CC0), (0x61, 0x00551720)],
    &[(0x21, 0x00545990)],
    &[
        (0x14, 0x00545B30),
        (0x2E, 0x005467E0),
        (0x39, 0x0054A790),
        (0x43, 0x00546790),
        (0x50, 0x00546790),
        (0x59, 0x0058E8EA),
        (0x61, 0x00545B30),
    ],
    &[(0x17, 0x00563BD0)],
    &[],
    &[],
    &[(0x2B, 0x00439AB0), (0x46, 0x00439AB0)],
    &[],
    &[(0x1A, 0x00546C10)],
    &[],
    &[],
];
// ---- sub_48E490: stricmp_ table lookup at 0x5B64B4 (39 entries, stride 12) ----
pub const R620GJ_48E490_TABLE_VA: u32 = 0x005B_64B4;
pub const R620GJ_48E490_COUNT: usize = 39;
pub const R620GJ_48E490_TERMINATOR_VA: u32 = 0x005B_6688;
pub const R620GJ_48E490_STR_TITLE_VA: u32 = 0x0059_5724;
pub const R620GJ_48E490_STR_CALOGIC_VA: u32 = 0x0059_5851;
pub const R620GJ_48E490_VALUES: [i32; 39] = [
    3, 4, 5, 6, 22, 30, 31, 26, 7, 12, 13, 38, 8, 9, 11, 14, 15, 16, 17, 18, 19, 20, 23, 24, 25,
    27, 28, 39, 29, 32, 33, 34, 35, 36, 40, 10, 41, 2, 42,
];
pub const R620GJ_48E490_NAMES: [&str; 39] = [
    "title",
    "text",
    "image",
    "button",
    "cascade",
    "droplist",
    "tablist",
    "selectlist",
    "checkbox",
    "obj3d",
    "obj3dsupport",
    "particles",
    "ListBox",
    "List",
    "ScrollBar",
    "edstring",
    "edint",
    "edchar",
    "edfloat",
    "edfixed",
    "boxoverlay",
    "slider",
    "carclrselect",
    "colorwheel",
    "controls",
    "speech",
    "summary",
    "sheet",
    "compare",
    "TextBx",
    "Rect",
    "InteriorBx",
    "Compass",
    "vidwall",
    "menu",
    "grid",
    "perfBar",
    "anim",
    "calogic",
];

// ---- sub_4C1F70: default FILETIME + _lopen / GetFileTime / _lclose ----
pub const R620GJ_4C1F70_DEFAULT_FT_VA: u32 = 0x0074_1D80;
pub const R620GJ_4C1F70_DEFAULT_FT: [u64; 7] = [0; 7];
pub const R620GJ_4C1F70_OPEN_MODE: u32 = 0;
pub const R620GJ_4C1F70_LOPEN_IAT: [u32; 7] = [
    0x761E_1AA0,
    0x761E_1AA0,
    0x761E_1AA0,
    0x761E_1AA0,
    0x761E_1AA0,
    0x7677_1AA0,
    0x7677_1AA0,
];
pub const R620GJ_4C1F70_GETFILETIME_IAT: [u32; 7] = [
    0x761A_35F0,
    0x761A_35F0,
    0x761A_35F0,
    0x761A_35F0,
    0x761A_35F0,
    0x7673_35F0,
    0x7673_35F0,
];
pub const R620GJ_4C1F70_LCLOSE_IAT: [u32; 7] = [
    0x7619_50A0,
    0x7619_50A0,
    0x7619_50A0,
    0x7619_50A0,
    0x7619_50A0,
    0x7672_50A0,
    0x7672_50A0,
];

// ---- sub_4C2740: copy f32 0x7C3D60 -> 0x7274F4; loop until sub_49EA40(1)!=0 or 384 ----
pub const R620GJ_4C2740_SRC_F32_BITS: u32 = 0x3F7B_9DCF;
pub const R620GJ_4C2740_DST_F32_BITS: [u32; 7] = [0; 7];
pub const R620GJ_4C2740_FLAG: [u32; 7] = [0; 7];
pub const R620GJ_4C2740_BUDGET: i32 = 384;
pub const R620GJ_4C2740_BUDGET_HEX: u32 = 0x180;

// ---- sub_4C62F0: gate 0x7C4BEC==0, mode 0x7C4BF4 not 1/4/2, probe 4C6CC0; size 0x18A8+18*n ----
pub const R620GJ_4C62F0_GATE: [u32; 7] = [0; 7];
pub const R620GJ_4C62F0_MODE: [u32; 7] = [0; 7];
pub const R620GJ_4C62F0_COUNTS: [u32; 7] = [0x45, 0x3A, 0x3A, 0x53, 0x54, 0, 0x3A];
pub const R620GJ_4C62F0_SIZES: [u32; 7] = [0x1D82, 0x1CBC, 0x1CBC, 0x1E7E, 0x1E90, 0x18A8, 0x1CBC];
pub const R620GJ_4C62F0_TABLE0: [u32; 7] = [0x18A4, 0x18A4, 0x18A4, 0x18A4, 0x18A4, 0, 0x18A4];
pub const R620GJ_4C62F0_BASE: u32 = 0x18A8;
pub const R620GJ_4C62F0_PER_COUNT: u32 = 18;
pub const R620GJ_4C62F0_SKIP_MODES: [u32; 3] = [1, 4, 2];

// ---- sub_522300: dword_867504 = sub_545990(0x59ED3D, 0x3614*(count+1)); zero +0xC/+0x10 ----
pub const R620GJ_522300_COUNTS: [u32; 7] = [0x87, 0x87, 0x87, 0x87, 0x87, 0, 0x87];
pub const R620GJ_522300_PTRS: [u32; 7] = [
    0x0618_2F78,
    0x037F_AF18,
    0x038A_B2A8,
    0x0381_2F78,
    0x037F_99E0,
    0,
    0x0377_AF18,
];
pub const R620GJ_522300_TAG_BYTES: [u8; 4] = [0, 0, 0, 0];
pub const R620GJ_522300_STRIDE: u32 = 0x3614;
pub const R620GJ_522300_SIZE_136: u32 = 0x1C_BAA0;
pub const R620GJ_522300_FIELD0: u32 = 0x0C;
pub const R620GJ_522300_FIELD1: u32 = 0x10;
pub const R620GJ_522300_DUMP_NONZERO_FIELDS: [u32; 7] = [0; 7];

// ---- sub_559500: flag byte +0x4B, state +0x4A, socket +0x18 != -1 -> closesocket ----
pub const R620GJ_559500_FLAG_OFF: u32 = 0x4B;
pub const R620GJ_559500_STATE_OFF: u32 = 0x4A;
pub const R620GJ_559500_SOCKET_OFF: u32 = 0x18;
pub const R620GJ_559500_NO_SOCKET: i32 = -1;
pub const R620GJ_559500_CLOSESOCKET_THUNK: u32 = 0x0058_E8EA;
pub const R620GJ_559500_THUNK_BYTES: [u8; 6] = [0xFF, 0x25, 0x40, 0xF7, 0x58, 0x00];
pub const R620GJ_559500_CLOSESOCKET_IAT: [u32; 7] = [
    0x7611_EA60,
    0x7611_EA60,
    0x7611_EA60,
    0x7611_EA60,
    0x7611_EA60,
    0x7795_EA60,
    0x7795_EA60,
];
pub const R620GJ_559500_RET: i32 = 1;

// ---- sub_55FFA0: enabled 0x9EF370, probe 563BD0, 8 entries at 0x9F0038 stride 12 ----
pub const R620GJ_55FFA0_ENABLED: [u8; 7] = [1; 7];
pub const R620GJ_55FFA0_TABLE_VA: u32 = 0x009F_0038;
pub const R620GJ_55FFA0_TABLE_ENTRIES: usize = 8;
pub const R620GJ_55FFA0_TABLE_END_VA: u32 = 0x009F_0098;
pub const R620GJ_55FFA0_ENTRY_PTRS: [u32; 8] = [
    0x0634_EA28,
    0x063E_EEB0,
    0x0640_0028,
    0x0652_9258,
    0x0653_0738,
    0x0658_2B98,
    0x0661_7FF0,
    0x0662_9998,
];
pub const R620GJ_55FFA0_TYPES: [u8; 8] = [4, 4, 4, 2, 2, 4, 2, 2];
pub const R620GJ_55FFA0_COUNTS: [u16; 8] = [84, 4, 128, 4, 58, 70, 8, 75];
pub const R620GJ_55FFA0_ENTRY0_SLOTS: [u32; 6] = [0x0, 0x0, 0x0634_EB8C, 0x0634_EBB8, 0x0, 0x0];
pub const R620GJ_55FFA0_ENTRY1_SLOTS: [u32; 4] = [0x063E_EED4, 0x0, 0x0, 0x063E_EF08];
pub const R620GJ_55FFA0_ENTRY2_SLOTS: [u32; 6] =
    [0x0640_023C, 0x0640_0268, 0x0, 0x0, 0x0, 0x0640_0294];
pub const R620GJ_55FFA0_ENTRY3_SLOTS: [u32; 4] =
    [0x0652_9274, 0x0652_9290, 0x0652_92AC, 0x0652_92C8];
pub const R620GJ_55FFA0_ENTRY4_SLOTS: [u32; 6] = [
    0x0653_082C,
    0x0653_0848,
    0x0653_0864,
    0x0653_0880,
    0x0653_089C,
    0x0653_08BC,
];
pub const R620GJ_55FFA0_ENTRY5_SLOTS: [u32; 6] = [0x0658_2CC4, 0x0658_2CF0, 0x0, 0x0, 0x0, 0x0];
pub const R620GJ_55FFA0_ENTRY6_SLOTS: [u32; 6] = [
    0x0661_801C,
    0x0661_803C,
    0x0661_805C,
    0x0661_8080,
    0x0661_80A0,
    0x0661_80C8,
];
pub const R620GJ_55FFA0_ENTRY7_SLOTS: [u32; 6] = [
    0x0,
    0x0662_9AD0,
    0x0662_9AEC,
    0x0662_9B08,
    0x0662_9B24,
    0x0662_9B40,
];
pub const R620GJ_55FFA0_ERR_DISABLED: i32 = -10;
pub const R620GJ_55FFA0_ERR_PROBE: i32 = -8;

// ---- sub_560A7C: per-dword v=2x-((x>>2)&0x1F1F1F1F)+0x10101010; out=rol8(v) ----
pub const R620GJ_560A7C_MASK_5BIT: u32 = 0x1F1F_1F1F;
pub const R620GJ_560A7C_BIAS: u32 = 0x1010_1010;
pub const R620GJ_560A7C_ROUND_MASK: u32 = 0x00FF_FF00;
pub const R620GJ_560A7C_DUMP_IN: [u32; 4] = [0x3F7B_9DCF, 0x0072_6163, 0x0000_0000, 0xFFFF_FFFF];
pub const R620GJ_560A7C_DUMP_OUT: [u32; 4] = [0x9BE9_447F, 0xBED8_BA10, 0x1010_1010, 0xEFF0_F0F0];

// ---- sub_41B0A0: delta = *(a1+0x5B0)->+8 minus a1+8; copy f32 +0x818 -> +0x828 ----
pub const R620GJ_41B0A0_THIS_POS_OFF: u32 = 8;
pub const R620GJ_41B0A0_OTHER_PTR_OFF: u32 = 0x5B0;
pub const R620GJ_41B0A0_OTHER_POS_OFF: u32 = 8;
pub const R620GJ_41B0A0_SCALAR_SRC_OFF: u32 = 0x818;
pub const R620GJ_41B0A0_SCALAR_DST_OFF: u32 = 0x828;
pub const R620GJ_41B0A0_DUMP_SELF_BITS: [u32; 3] = [0x4008_0000, 0xC0A0_0000, 0x3F00_0000];
pub const R620GJ_41B0A0_DUMP_OTHER_BITS: [u32; 3] = [0x4000_0000, 0x3F86_6666, 0x3EEB_851F];
pub const R620GJ_41B0A0_DUMP_DELTA_BITS: [u32; 3] = [0xBE00_0000, 0x40C1_999A, 0xBD23_D708];
pub const R620GJ_41B0A0_DUMP_SCALAR_BITS: u32 = 0x3F7B_9DCF;

// ---- sub_4411E0: two 439AB0 checks; ++dword_65A9D8[2*a2] or zero it; return a2 ----
pub const R620GJ_4411E0_FLAG_OFF: u32 = 4;
pub const R620GJ_4411E0_CHILD_POS_OFF: u32 = 8;
pub const R620GJ_4411E0_CHILD_AUX_OFF: u32 = 0xF8;
pub const R620GJ_4411E0_SELF_POS_OFF: u32 = 0x14;
pub const R620GJ_4411E0_SELF_AUX_OFF: u32 = 0x78;
pub const R620GJ_4411E0_COUNTER_VA: u32 = 0x0065_A9D8;
pub const R620GJ_4411E0_COUNTER_HIGH_PAIR2: [u32; 7] = [
    0x0082_8FE8,
    0x0082_8FE8,
    0x0082_8FE8,
    0x0082_8FE8,
    0x0082_8FE8,
    0,
    0x0082_8FE8,
];

// ---- sub_446960: table ptr 0x6760F0 + 8*idx, +4 dt, +8 next fn; now 0x9E6D54 ----
pub const R620GJ_446960_TABLE_PTR: [u32; 7] = [0; 7];
pub const R620GJ_446960_TIME: [u32; 7] = [0; 7];
pub const R620GJ_446960_INDEX: [u32; 7] = [0; 7];
pub const R620GJ_446960_NOW: [u32; 7] = [4066, 3960, 3962, 4527, 4527, 2328, 5712];

// ---- sub_504DD0: memset 0x828690 260; RegOpenKeyExA / RegQueryValueExA "Desktop" ----
pub const R620GJ_504DD0_BUF_VA: u32 = 0x0082_8690;
pub const R620GJ_504DD0_BUF_BYTES: u32 = 0x104;
pub const R620GJ_504DD0_CB_INIT: u32 = 260;
pub const R620GJ_504DD0_BUF_ZERO_NONZERO: [u32; 7] = [0; 7];
pub const R620GJ_504DD0_SUBKEY_VA: u32 = 0x0059_C846;
pub const R620GJ_504DD0_SUBKEY: &str =
    "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Shell Folders";
pub const R620GJ_504DD0_SUBKEY_LEN: usize = 64;
pub const R620GJ_504DD0_VALUE_VA: u32 = 0x0059_C887;
pub const R620GJ_504DD0_VALUE: &str = "Desktop";
pub const R620GJ_504DD0_VALUE_LEN: usize = 7;
pub const R620GJ_504DD0_HKEY_CURRENT_USER: u32 = 0x8000_0001;
pub const R620GJ_504DD0_SAM: u32 = 0xF003F;
pub const R620GJ_504DD0_REGOPEN_IAT: [u32; 7] = [
    0x76DF_F240,
    0x76DF_F240,
    0x76DF_F240,
    0x76DF_F240,
    0x76DF_F240,
    0x76B6_F240,
    0x76B6_F240,
];
pub const R620GJ_504DD0_REGQUERY_IAT: [u32; 7] = [
    0x76DF_F080,
    0x76DF_F080,
    0x76DF_F080,
    0x76DF_F080,
    0x76DF_F080,
    0x76B6_F080,
    0x76B6_F080,
];

// ---- sub_517F70: clear 0x853688/0x8535E8/0x853684, call [0x825F78]/[0x825E9C], cb +0x54 ----
pub const R620GJ_517F70_FLAG_A: [u32; 7] = [0; 7];
pub const R620GJ_517F70_HANDLE_B: [u32; 7] = [0; 7];
pub const R620GJ_517F70_FLAG_C: [u32; 7] = [0; 7];
pub const R620GJ_517F70_FN_A: [u32; 7] = [0; 7];
pub const R620GJ_517F70_FN_B: [u32; 7] = [0; 7];
pub const R620GJ_517F70_CALLBACK_OFF: u32 = 0x54;

// ---- sub_530240: scan bytes; return 1 when low or high nibble is 0 ----
pub const R620GJ_530240_LO_MASK: u8 = 0x0F;
pub const R620GJ_530240_HI_MASK: u8 = 0xF0;

#[cfg(test)]
mod tests {
    use super::*;

    fn r620gj_fnv64(data: &[u8]) -> u64 {
        let mut h: u64 = 0xCBF2_9CE4_8422_2325;
        for &b in data {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    fn r620gj_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
        let end = off.checked_add(5)?;
        if code.get(off..end)?.first() != Some(&0xE8) {
            return None;
        }
        let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
        Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
    }

    #[test]
    fn r620gj_dump_code_table_matches_7_of_7_shapes() {
        assert_eq!(R620GJ_NAMES.len(), 14);
        assert_eq!(R620GJ_EAS.len(), 14);
        assert_eq!(R620GJ_SIZES.len(), 14);
        assert_eq!(R620GJ_CODE_SHA256.len(), 14);
        assert_eq!(R620GJ_CODE_FNV64.len(), 14);
        assert_eq!(R620GJ_CODE.len(), 14);
        assert_eq!(R620GJ_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R620GJ_CODE[i].len(),
                R620GJ_SIZES[i] as usize,
                "{}",
                R620GJ_NAMES[i]
            );
            assert_eq!(
                r620gj_fnv64(R620GJ_CODE[i]),
                R620GJ_CODE_FNV64[i],
                "{}",
                R620GJ_NAMES[i]
            );
            assert_eq!(R620GJ_CODE_SHA256[i].len(), 64);
            for &(off, target) in R620GJ_DIRECT_CALLS[i] {
                assert_eq!(
                    r620gj_call_target(R620GJ_CODE[i], R620GJ_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R620GJ_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 21);
        assert_eq!(R620GJ_EAS[0], 0x0048_E490);
        assert_eq!(R620GJ_SIZES[0], 110);
        assert_eq!(R620GJ_EAS[7], 0x0056_0A7C);
        assert_eq!(R620GJ_SIZES[7], 110);
        assert_eq!(R620GJ_EAS[8], 0x0041_B0A0);
        assert_eq!(R620GJ_SIZES[8], 111);
        assert_eq!(R620GJ_EAS[13], 0x0053_0240);
        assert_eq!(R620GJ_SIZES[13], 111);
        assert_eq!(R620GJ_SIZES.iter().map(|&s| s as u32).sum::<u32>(), 1546);
        assert_eq!(R620GJ_SIZES.iter().filter(|&&s| s == 110).count(), 8);
        assert_eq!(R620GJ_SIZES.iter().filter(|&&s| s == 111).count(), 6);
        assert_eq!(
            R620GJ_CODE_SHA256[0],
            "5f0b233aea7adc3b19579f3b36f95b6f32fee522bcd5b2b7e26863735b6065f7"
        );
        assert_eq!(R620GJ_CODE_FNV64[0], 0x9D8A_3481_6EC8_C690);
        assert_eq!(
            R620GJ_CODE_SHA256[13],
            "58f530189638798bfbbf30cf126a36224bbce3195c500e50f62276d6b4dc0717"
        );
        assert_eq!(R620GJ_CODE_FNV64[13], 0x9B66_2179_955B_F693);
    }

    #[test]
    fn r620gj_48e490_control_type_table_lookup() {
        assert_eq!(
            R620GJ_48E490_TABLE_VA + 12 * R620GJ_48E490_COUNT as u32,
            R620GJ_48E490_TERMINATOR_VA
        );
        assert_eq!(R620GJ_48E490_VALUES.len(), R620GJ_48E490_COUNT);
        assert_eq!(R620GJ_48E490_NAMES.len(), R620GJ_48E490_COUNT);
        assert_eq!(R620GJ_48E490_VALUES.iter().sum::<i32>(), 844);
        assert_eq!(R620GJ_48E490_VALUES[0], 3);
        assert_eq!(R620GJ_48E490_NAMES[0], "title");
        assert_eq!(R620GJ_48E490_VALUES[38], 42);
        assert_eq!(R620GJ_48E490_NAMES[38], "calogic");
        assert_eq!(R620GJ_48E490_STR_TITLE_VA, 0x0059_5724);
        assert_eq!(R620GJ_48E490_STR_CALOGIC_VA, 0x0059_5851);
        let table: Vec<(&str, i32)> = R620GJ_48E490_NAMES
            .iter()
            .copied()
            .zip(R620GJ_48E490_VALUES.iter().copied())
            .collect();
        let lookup = |name: &str| -> i32 {
            for &(n, v) in &table {
                if n.eq_ignore_ascii_case(name) {
                    return v;
                }
            }
            -1
        };
        assert_eq!(lookup("title"), 3);
        assert_eq!(lookup("TITLE"), 3);
        assert_eq!(lookup("calogic"), 42);
        assert_eq!(lookup("CaLogic"), 42);
        assert_eq!(lookup("not-a-control"), -1);
        assert_eq!(lookup(""), -1);
        assert_eq!(
            &R620GJ_CODE[0][0x23..0x2B],
            &[0x83, 0x3C, 0x85, 0xB4, 0x64, 0x5B, 0x00, 0x00]
        );
        assert_eq!(
            &R620GJ_CODE[0][0x39..0x40],
            &[0x8B, 0x14, 0x85, 0xB8, 0x64, 0x5B, 0x00]
        );
        assert_eq!(
            &R620GJ_CODE[0][0x58..0x5F],
            &[0x8B, 0x04, 0x85, 0xB4, 0x64, 0x5B, 0x00]
        );
        assert_eq!(&R620GJ_CODE[0][0x43..0x48], &[0xE8, 0xA8, 0x90, 0x0B, 0x00]);
        assert_eq!(&R620GJ_CODE[0][0x64..0x69], &[0xB8, 0xFF, 0xFF, 0xFF, 0xFF]);
    }

    #[test]
    fn r620gj_4c1f70_filetime_default_and_lopen_roundtrip() {
        assert_eq!(R620GJ_4C1F70_DEFAULT_FT_VA, 0x0074_1D80);
        assert_eq!(R620GJ_4C1F70_DEFAULT_FT, [0u64; 7]);
        assert_eq!(R620GJ_4C1F70_OPEN_MODE, 0);
        assert_eq!(R620GJ_4C1F70_LOPEN_IAT[0], 0x761E_1AA0);
        assert_eq!(R620GJ_4C1F70_LOPEN_IAT[5], 0x7677_1AA0);
        assert_eq!(R620GJ_4C1F70_GETFILETIME_IAT[0], 0x761A_35F0);
        assert_eq!(R620GJ_4C1F70_GETFILETIME_IAT[6], 0x7673_35F0);
        assert_eq!(R620GJ_4C1F70_LCLOSE_IAT[0], 0x7619_50A0);
        assert_eq!(R620GJ_4C1F70_LCLOSE_IAT[6], 0x7672_50A0);
        let model = |open_ok: bool, default_ft: u64, file_ft: u64| -> u64 {
            if open_ok {
                file_ft
            } else {
                default_ft
            }
        };
        let ft = 0x01D0_0000_0000_0001u64;
        assert_eq!(model(false, R620GJ_4C1F70_DEFAULT_FT[0], ft), 0);
        assert_eq!(model(true, R620GJ_4C1F70_DEFAULT_FT[0], ft), ft);
        assert_eq!(
            &R620GJ_CODE[1][0x12..0x19],
            &[0xBE, 0x80, 0x1D, 0x74, 0x00, 0xA5, 0xA5]
        );
        assert_eq!(
            &R620GJ_CODE[1][0x1F..0x26],
            &[0x2E, 0xFF, 0x15, 0xA0, 0xF6, 0x58, 0x00]
        );
        assert_eq!(
            &R620GJ_CODE[1][0x43..0x4A],
            &[0x2E, 0xFF, 0x15, 0x64, 0xF5, 0x58, 0x00]
        );
        assert_eq!(
            &R620GJ_CODE[1][0x54..0x5B],
            &[0x2E, 0xFF, 0x15, 0x9C, 0xF6, 0x58, 0x00]
        );
        assert_eq!(&R620GJ_CODE[1][0x19..0x1E], &[0x6A, 0x00, 0x8B, 0x45, 0xFC]);
        assert_eq!(&R620GJ_CODE[1][0x29..0x2D], &[0x83, 0x7D, 0xF8, 0x00]);
    }

    #[test]
    fn r620gj_4c2740_copies_frame_rate_and_runs_384ms_budget() {
        let src = f32::from_bits(R620GJ_4C2740_SRC_F32_BITS);
        assert_eq!(src.to_bits(), 0x3F7B_9DCF);
        assert!((src - 0.9828767f32).abs() < 1e-6);
        assert_eq!(R620GJ_4C2740_DST_F32_BITS, [0u32; 7]);
        assert_eq!(R620GJ_4C2740_FLAG, [0u32; 7]);
        assert_eq!(R620GJ_4C2740_BUDGET, 384);
        assert_eq!(R620GJ_4C2740_BUDGET as u32, R620GJ_4C2740_BUDGET_HEX);
        fn run<F: FnMut() -> i32, G: FnMut() -> i32>(
            next: &mut F,
            tick: &mut G,
        ) -> (i32, i32, usize) {
            let mut v1 = 0i32;
            let _ = tick();
            let mut iters = 0usize;
            let result;
            loop {
                iters += 1;
                let r = next();
                if r != 0 {
                    result = r;
                    break;
                }
                if v1 >= R620GJ_4C2740_BUDGET {
                    result = r;
                    break;
                }
                let _ = tick();
                let t = tick();
                v1 = v1.wrapping_add(t);
                if v1 > R620GJ_4C2740_BUDGET {
                    result = t;
                    break;
                }
            }
            (result, v1, iters)
        }
        let mut ticks = 0usize;
        let mut nexts = 0usize;
        let mut tick = || {
            ticks += 1;
            100i32
        };
        let mut next = || {
            nexts += 1;
            0i32
        };
        assert_eq!(run(&mut next, &mut tick), (100, 400, 4));
        assert_eq!(ticks, 9);
        assert_eq!(nexts, 4);
        let mut ticks2 = 0usize;
        let mut tick2 = || {
            ticks2 += 1;
            384i32
        };
        let mut next2 = || 0i32;
        assert_eq!(run(&mut next2, &mut tick2), (0, 384, 2));
        assert_eq!(ticks2, 3);
        let mut ticks3 = 0usize;
        let mut tick3 = || {
            ticks3 += 1;
            0i32
        };
        let mut seq = [0i32, 0, 1].into_iter();
        let mut next3 = || seq.next().unwrap_or(0);
        assert_eq!(run(&mut next3, &mut tick3), (1, 0, 3));
        assert_eq!(ticks3, 5);
        let mut ticks4 = 0usize;
        let mut tick4 = || {
            ticks4 += 1;
            0i32
        };
        let mut next4 = || 7i32;
        assert_eq!(run(&mut next4, &mut tick4), (7, 0, 1));
        assert_eq!(ticks4, 1);
        assert_eq!(
            &R620GJ_CODE[2][0x0E..0x14],
            &[0xD9, 0x05, 0x60, 0x3D, 0x7C, 0x00]
        );
        assert_eq!(
            &R620GJ_CODE[2][0x1A..0x20],
            &[0xD9, 0x1D, 0xF4, 0x74, 0x72, 0x00]
        );
        assert_eq!(
            &R620GJ_CODE[2][0x14..0x1A],
            &[0x8B, 0x0D, 0x18, 0x3C, 0x7C, 0x00]
        );
        assert_eq!(
            &R620GJ_CODE[2][0x48..0x4F],
            &[0x81, 0x7D, 0xFC, 0x80, 0x01, 0x00, 0x00]
        );
        assert_eq!(&R620GJ_CODE[2][0x2E..0x33], &[0xE8, 0xDD, 0xF9, 0x08, 0x00]);
        assert_eq!(&R620GJ_CODE[2][0x56..0x5B], &[0xE8, 0xB5, 0xF9, 0x08, 0x00]);
    }

    #[test]
    fn r620gj_4c62f0_gate_mode_and_buffer_size_selector() {
        assert_eq!(R620GJ_4C62F0_GATE, [0u32; 7]);
        assert_eq!(R620GJ_4C62F0_MODE, [0u32; 7]);
        assert_eq!(
            R620GJ_4C62F0_COUNTS,
            [0x45, 0x3A, 0x3A, 0x53, 0x54, 0, 0x3A]
        );
        assert_eq!(
            R620GJ_4C62F0_SIZES,
            [0x1D82, 0x1CBC, 0x1CBC, 0x1E7E, 0x1E90, 0x18A8, 0x1CBC]
        );
        for i in 0..7 {
            assert_eq!(
                R620GJ_4C62F0_BASE + R620GJ_4C62F0_PER_COUNT * R620GJ_4C62F0_COUNTS[i],
                R620GJ_4C62F0_SIZES[i],
                "dump {}",
                R620GJ_DUMPS[i]
            );
        }
        assert_eq!(R620GJ_4C62F0_TABLE0[0], 0x18A4);
        assert_eq!(R620GJ_4C62F0_TABLE0[5], 0);
        let size = |a1: u32, gate: u32, mode: u32, probe: i32, count: u32| -> Option<u32> {
            if a1 != 0 && gate == 0 && mode != 1 && mode != 4 && mode != 2 && probe != 0 {
                Some(R620GJ_4C62F0_BASE + R620GJ_4C62F0_PER_COUNT * count)
            } else {
                None
            }
        };
        assert_eq!(size(1, 0, 0, 1, 0x45), Some(0x1D82));
        assert_eq!(size(1, 0, 3, 1, 0), Some(0x18A8));
        assert_eq!(size(0, 0, 0, 1, 0x45), None);
        assert_eq!(size(1, 1, 0, 1, 0x45), None);
        for m in R620GJ_4C62F0_SKIP_MODES {
            assert_eq!(size(1, 0, m, 1, 0x45), None);
        }
        assert_eq!(size(1, 0, 0, 0, 0x45), None);
        assert_eq!(
            &R620GJ_CODE[3][0x11..0x18],
            &[0x83, 0x3D, 0xEC, 0x4B, 0x7C, 0x00, 0x00]
        );
        assert_eq!(&R620GJ_CODE[3][0x1A..0x1F], &[0xA1, 0x54, 0x3A, 0x74, 0x00]);
        assert_eq!(
            &R620GJ_CODE[3][0x22..0x28],
            &[0x8B, 0x1D, 0xF4, 0x4B, 0x7C, 0x00]
        );
        assert_eq!(&R620GJ_CODE[3][0x28..0x2B], &[0x83, 0xFB, 0x01]);
        assert_eq!(&R620GJ_CODE[3][0x2D..0x30], &[0x83, 0xFB, 0x04]);
        assert_eq!(&R620GJ_CODE[3][0x32..0x35], &[0x83, 0xFB, 0x02]);
        assert_eq!(&R620GJ_CODE[3][0x37..0x3C], &[0xB8, 0xB0, 0x21, 0x74, 0x00]);
        assert_eq!(
            &R620GJ_CODE[3][0x53..0x59],
            &[0x8D, 0x98, 0xA8, 0x18, 0x00, 0x00]
        );
        assert_eq!(&R620GJ_CODE[3][0x5C..0x61], &[0xBA, 0xB0, 0x21, 0x74, 0x00]);
    }

    #[test]
    fn r620gj_522300_allocates_and_zeroes_136_stride_records() {
        assert_eq!(R620GJ_522300_COUNTS[0], 135);
        assert_eq!(R620GJ_522300_COUNTS[5], 0);
        assert_eq!(R620GJ_522300_STRIDE, 13844);
        assert_eq!(R620GJ_522300_STRIDE * 136, R620GJ_522300_SIZE_136);
        assert_eq!(R620GJ_522300_SIZE_136, 1_882_784);
        assert_eq!(R620GJ_522300_TAG_BYTES, [0u8; 4]);
        assert_eq!(R620GJ_522300_FIELD0, 12);
        assert_eq!(R620GJ_522300_FIELD1, 16);
        assert_eq!(R620GJ_522300_PTRS[0], 0x0618_2F78);
        assert_eq!(R620GJ_522300_PTRS[5], 0);
        fn run(count: u32, buf: &mut Vec<u8>) -> u32 {
            let n = count + 1;
            buf.resize((R620GJ_522300_STRIDE * n) as usize, 0xAA);
            for i in 0..n {
                let base = (R620GJ_522300_STRIDE * i) as usize;
                buf[base + 0x0C..base + 0x10].copy_from_slice(&0u32.to_le_bytes());
                buf[base + 0x10..base + 0x14].copy_from_slice(&0u32.to_le_bytes());
            }
            n
        }
        let mut buf = Vec::new();
        assert_eq!(run(135, &mut buf), 136);
        assert_eq!(buf.len(), 1_882_784);
        assert_eq!(&buf[0..4], &[0xAA; 4]);
        assert_eq!(&buf[0x0C..0x14], &[0u8; 8]);
        let last = 135 * 13844;
        assert_eq!(&buf[last + 0x0C..last + 0x14], &[0u8; 8]);
        assert_eq!(&buf[last + 0x14..last + 0x18], &[0xAA; 4]);
        let mut one = Vec::new();
        assert_eq!(run(0, &mut one), 1);
        assert_eq!(one.len(), 13844);
        assert_eq!(R620GJ_522300_DUMP_NONZERO_FIELDS, [0u32; 7]);
        assert_eq!(&R620GJ_CODE[4][0x08..0x0D], &[0xA1, 0x9C, 0x5B, 0x65, 0x00]);
        assert_eq!(
            &R620GJ_CODE[4][0x0E..0x14],
            &[0x69, 0xC0, 0x14, 0x36, 0x00, 0x00]
        );
        assert_eq!(&R620GJ_CODE[4][0x1A..0x1F], &[0xB8, 0x3D, 0xED, 0x59, 0x00]);
        assert_eq!(&R620GJ_CODE[4][0x26..0x2B], &[0xA3, 0x04, 0x75, 0x86, 0x00]);
        assert_eq!(
            &R620GJ_CODE[4][0x4F..0x57],
            &[0xC7, 0x44, 0x02, 0x0C, 0x00, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R620GJ_CODE[4][0x5E..0x66],
            &[0xC7, 0x44, 0x02, 0x10, 0x00, 0x00, 0x00, 0x00]
        );
    }

    #[test]
    fn r620gj_559500_loops_flag_until_clear_then_closes_socket() {
        assert_eq!(R620GJ_559500_FLAG_OFF, 0x4B);
        assert_eq!(R620GJ_559500_STATE_OFF, 0x4A);
        assert_eq!(R620GJ_559500_SOCKET_OFF, 0x18);
        assert_eq!(R620GJ_559500_NO_SOCKET, -1);
        assert_eq!(R620GJ_559500_CLOSESOCKET_THUNK, 0x0058_E8EA);
        assert_eq!(
            R620GJ_559500_THUNK_BYTES,
            [0xFF, 0x25, 0x40, 0xF7, 0x58, 0x00]
        );
        assert_eq!(R620GJ_559500_CLOSESOCKET_IAT[0], 0x7611_EA60);
        assert_eq!(R620GJ_559500_CLOSESOCKET_IAT[5], 0x7795_EA60);
        assert_eq!(R620GJ_559500_CLOSESOCKET_IAT[6], 0x7795_EA60);
        assert_eq!(R620GJ_559500_RET, 1);
        fn run(flag: u8, sock: i32, probe_ok: bool) -> (u8, u32, bool) {
            let mut state = 0u8;
            let mut iters = 0u32;
            let mut f = flag;
            let mut closed = false;
            if f != 0 {
                state = 1;
                while f != 0 {
                    iters += 1;
                    let _ = if probe_ok { 0x54A790 } else { 0x546790 };
                    f = 0;
                }
            }
            if sock != R620GJ_559500_NO_SOCKET {
                closed = true;
            }
            (state, iters, closed)
        }
        assert_eq!(run(1, -1, true), (1, 1, false));
        assert_eq!(run(1, 5, false), (1, 1, true));
        assert_eq!(run(0, -1, true), (0, 0, false));
        assert_eq!(run(0, 5, true), (0, 0, true));
        assert_eq!(&R620GJ_CODE[5][0x04..0x08], &[0x80, 0x78, 0x4B, 0x00]);
        assert_eq!(&R620GJ_CODE[5][0x0A..0x0D], &[0x8B, 0x53, 0x18]);
        assert_eq!(&R620GJ_CODE[5][0x0D..0x10], &[0x83, 0xFA, 0xFF]);
        assert_eq!(&R620GJ_CODE[5][0x24..0x28], &[0xC6, 0x43, 0x4A, 0x01]);
    }

    #[test]
    fn r620gj_55ffa0_entry_type_slot_and_error_codes() {
        assert_eq!(R620GJ_55FFA0_ENABLED, [1u8; 7]);
        assert_eq!(R620GJ_55FFA0_TABLE_VA, 0x009F_0038);
        assert_eq!(R620GJ_55FFA0_TABLE_ENTRIES, 8);
        assert_eq!(
            R620GJ_55FFA0_TABLE_VA + 12 * R620GJ_55FFA0_TABLE_ENTRIES as u32,
            R620GJ_55FFA0_TABLE_END_VA
        );
        assert_eq!(R620GJ_55FFA0_ENTRY_PTRS[0], 0x0634_EA28);
        assert_eq!(R620GJ_55FFA0_ENTRY_PTRS[7], 0x0662_9998);
        assert_eq!(R620GJ_55FFA0_TYPES, [4, 4, 4, 2, 2, 4, 2, 2]);
        assert_eq!(R620GJ_55FFA0_COUNTS, [84, 4, 128, 4, 58, 70, 8, 75]);
        assert_eq!(R620GJ_55FFA0_ERR_DISABLED, -10);
        assert_eq!(R620GJ_55FFA0_ERR_PROBE, -8);
        let slots: [&[u32]; 8] = [
            &R620GJ_55FFA0_ENTRY0_SLOTS,
            &R620GJ_55FFA0_ENTRY1_SLOTS,
            &R620GJ_55FFA0_ENTRY2_SLOTS,
            &R620GJ_55FFA0_ENTRY3_SLOTS,
            &R620GJ_55FFA0_ENTRY4_SLOTS,
            &R620GJ_55FFA0_ENTRY5_SLOTS,
            &R620GJ_55FFA0_ENTRY6_SLOTS,
            &R620GJ_55FFA0_ENTRY7_SLOTS,
        ];
        fn query(
            enabled: u8,
            probe: i32,
            idx: usize,
            slot: usize,
            types: &[u8],
            counts: &[u16],
            slots: &[&[u32]],
        ) -> i32 {
            if enabled == 0 {
                return -10;
            }
            if probe != 0 {
                return -8;
            }
            if idx >= types.len() {
                return -1;
            }
            if slot >= counts[idx] as usize {
                return 0;
            }
            let _off = if types[idx] == 4 { 0x14 } else { 0x0C };
            i32::from(slots[idx][slot] != 0)
        }
        let q = |enabled: u8, probe: i32, idx: usize, slot: usize| {
            query(
                enabled,
                probe,
                idx,
                slot,
                &R620GJ_55FFA0_TYPES,
                &R620GJ_55FFA0_COUNTS,
                &slots,
            )
        };
        assert_eq!(q(0, 0, 0, 0), -10);
        assert_eq!(q(1, 1, 0, 0), -8);
        assert_eq!(q(1, 0, 0, 0), 0);
        assert_eq!(q(1, 0, 0, 1), 0);
        assert_eq!(q(1, 0, 0, 2), 1);
        assert_eq!(q(1, 0, 0, 3), 1);
        assert_eq!(q(1, 0, 0, 84), 0);
        assert_eq!(q(1, 0, 1, 0), 1);
        assert_eq!(q(1, 0, 1, 1), 0);
        assert_eq!(q(1, 0, 1, 3), 1);
        assert_eq!(q(1, 0, 1, 4), 0);
        assert_eq!(q(1, 0, 2, 0), 1);
        assert_eq!(q(1, 0, 2, 2), 0);
        assert_eq!(q(1, 0, 2, 5), 1);
        assert_eq!(q(1, 0, 3, 0), 1);
        assert_eq!(q(1, 0, 3, 3), 1);
        assert_eq!(q(1, 0, 3, 4), 0);
        assert_eq!(q(1, 0, 5, 0), 1);
        assert_eq!(q(1, 0, 5, 2), 0);
        assert_eq!(q(1, 0, 6, 5), 1);
        assert_eq!(q(1, 0, 7, 0), 0);
        assert_eq!(q(1, 0, 7, 1), 1);
        assert_eq!(
            &R620GJ_CODE[6][0x04..0x0B],
            &[0x80, 0x3D, 0x70, 0xF3, 0x9E, 0x00, 0x00]
        );
        assert_eq!(&R620GJ_CODE[6][0x0D..0x12], &[0xB8, 0xF6, 0xFF, 0xFF, 0xFF]);
        assert_eq!(&R620GJ_CODE[6][0x53..0x58], &[0xB8, 0xF8, 0xFF, 0xFF, 0xFF]);
        assert_eq!(
            &R620GJ_CODE[6][0x27..0x2E],
            &[0x8B, 0x04, 0x85, 0x38, 0x00, 0x9F, 0x00]
        );
        assert_eq!(&R620GJ_CODE[6][0x30..0x34], &[0x66, 0x8B, 0x48, 0x06]);
        assert_eq!(&R620GJ_CODE[6][0x40..0x43], &[0x80, 0xFB, 0x04]);
        assert_eq!(&R620GJ_CODE[6][0x45..0x49], &[0x83, 0x7A, 0x14, 0x00]);
        assert_eq!(&R620GJ_CODE[6][0x60..0x64], &[0x83, 0x7A, 0x0C, 0x00]);
    }

    #[test]
    fn r620gj_560a7c_expands_packed_bytes_and_rotates() {
        assert_eq!(R620GJ_560A7C_MASK_5BIT, 0x1F1F_1F1F);
        assert_eq!(R620GJ_560A7C_BIAS, 0x1010_1010);
        assert_eq!(R620GJ_560A7C_ROUND_MASK, 0x00FF_FF00);
        fn conv(x: u32) -> u32 {
            let v = (x << 1)
                .wrapping_sub((x >> 2) & R620GJ_560A7C_MASK_5BIT)
                .wrapping_add(R620GJ_560A7C_BIAS);
            (v << 24) | (v >> 24) | (v & R620GJ_560A7C_ROUND_MASK)
        }
        for i in 0..R620GJ_560A7C_DUMP_IN.len() {
            assert_eq!(
                conv(R620GJ_560A7C_DUMP_IN[i]),
                R620GJ_560A7C_DUMP_OUT[i],
                "in {}",
                i
            );
        }
        assert_eq!(conv(0x1F1F_1F1F), 0x4747_4747);
        assert_eq!(conv(0), 0x1010_1010);
        assert_eq!(conv(0xFFFF_FFFF), 0xEFF0_F0F0);
        fn pairs(a3: i32) -> usize {
            let mut left = a3;
            let mut n = 0usize;
            loop {
                n += 2;
                left -= 2;
                if left <= 0 {
                    break;
                }
            }
            n
        }
        assert_eq!(pairs(0), 2);
        assert_eq!(pairs(1), 2);
        assert_eq!(pairs(2), 2);
        assert_eq!(pairs(3), 4);
        assert_eq!(pairs(4), 4);
        assert_eq!(pairs(5), 6);
        assert_eq!(&R620GJ_CODE[7][0x0D..0x10], &[0xC1, 0xE9, 0x02]);
        assert_eq!(
            &R620GJ_CODE[7][0x10..0x16],
            &[0x81, 0xE1, 0x1F, 0x1F, 0x1F, 0x1F]
        );
        assert_eq!(&R620GJ_CODE[7][0x18..0x1D], &[0x05, 0x10, 0x10, 0x10, 0x10]);
        assert_eq!(&R620GJ_CODE[7][0x24..0x27], &[0xC1, 0xE9, 0x18]);
        assert_eq!(&R620GJ_CODE[7][0x27..0x2C], &[0x25, 0x00, 0xFF, 0xFF, 0x00]);
        assert_eq!(&R620GJ_CODE[7][0x2C..0x2F], &[0xC1, 0xE2, 0x18]);
        assert_eq!(&R620GJ_CODE[7][0x62..0x65], &[0x83, 0xEB, 0x02]);
        assert_eq!(&R620GJ_CODE[7][0x35..0x38], &[0x8B, 0x46, 0xFC]);
        assert_eq!(&R620GJ_CODE[7][0x1D..0x20], &[0x83, 0xC6, 0x08]);
    }

    #[test]
    fn r620gj_41b0a0_relative_vector_and_scalar_copy_from_dump_f32() {
        assert_eq!(R620GJ_41B0A0_THIS_POS_OFF, 8);
        assert_eq!(R620GJ_41B0A0_OTHER_PTR_OFF, 0x5B0);
        assert_eq!(R620GJ_41B0A0_OTHER_POS_OFF, 8);
        assert_eq!(R620GJ_41B0A0_SCALAR_SRC_OFF, 0x818);
        assert_eq!(R620GJ_41B0A0_SCALAR_DST_OFF, 0x828);
        let self_pos: [f32; 3] = R620GJ_41B0A0_DUMP_SELF_BITS.map(f32::from_bits);
        let other_pos: [f32; 3] = R620GJ_41B0A0_DUMP_OTHER_BITS.map(f32::from_bits);
        assert_eq!(self_pos, [2.125, -5.0, 0.5]);
        assert!((other_pos[0] - 2.0).abs() < 1e-6);
        assert!((other_pos[1] - 1.05).abs() < 1e-6);
        assert!((other_pos[2] - 0.46).abs() < 1e-6);
        let delta = [
            other_pos[0] - self_pos[0],
            other_pos[1] - self_pos[1],
            other_pos[2] - self_pos[2],
        ];
        assert_eq!(delta.map(f32::to_bits), R620GJ_41B0A0_DUMP_DELTA_BITS);
        assert!((delta[0] - (-0.125)).abs() < 1e-7);
        assert!((delta[1] - 6.05).abs() < 1e-5);
        assert!((delta[2] - (-0.04)).abs() < 1e-6);
        let scalar = f32::from_bits(R620GJ_41B0A0_DUMP_SCALAR_BITS);
        assert_eq!(scalar.to_bits(), 0x3F7B_9DCF);
        assert!((scalar - 0.9828767).abs() < 1e-6);
        assert_eq!(
            &R620GJ_CODE[8][0x18..0x1E],
            &[0x8B, 0x80, 0xB0, 0x05, 0x00, 0x00]
        );
        assert_eq!(&R620GJ_CODE[8][0x21..0x24], &[0x83, 0xC0, 0x08]);
        assert_eq!(&R620GJ_CODE[8][0x24..0x26], &[0xD9, 0x00]);
        assert_eq!(&R620GJ_CODE[8][0x26..0x28], &[0xD8, 0x23]);
        assert_eq!(
            &R620GJ_CODE[8][0x45..0x4B],
            &[0xD9, 0x80, 0x18, 0x08, 0x00, 0x00]
        );
        assert_eq!(
            &R620GJ_CODE[8][0x54..0x5A],
            &[0xD9, 0x98, 0x28, 0x08, 0x00, 0x00]
        );
        assert_eq!(&R620GJ_CODE[8][0x5D..0x60], &[0x8D, 0x75, 0xE4]);
    }

    #[test]
    fn r620gj_4411e0_two_subchecks_increment_or_zero_counter() {
        assert_eq!(R620GJ_4411E0_FLAG_OFF, 4);
        assert_eq!(R620GJ_4411E0_CHILD_POS_OFF, 8);
        assert_eq!(R620GJ_4411E0_CHILD_AUX_OFF, 0xF8);
        assert_eq!(R620GJ_4411E0_SELF_POS_OFF, 0x14);
        assert_eq!(R620GJ_4411E0_SELF_AUX_OFF, 0x78);
        assert_eq!(R620GJ_4411E0_COUNTER_VA, 0x0065_A9D8);
        assert_eq!(R620GJ_4411E0_COUNTER_HIGH_PAIR2[0], 0x0082_8FE8);
        assert_eq!(R620GJ_4411E0_COUNTER_HIGH_PAIR2[5], 0);
        let mut pairs: [[u32; 2]; 8] = [[0, 0]; 8];
        pairs[2][1] = R620GJ_4411E0_COUNTER_HIGH_PAIR2[0];
        fn step(
            has_child: bool,
            ok1: bool,
            ok2: bool,
            a2: usize,
            pairs: &mut [[u32; 2]; 8],
            eax: u32,
        ) -> u32 {
            if !has_child {
                return eax;
            }
            if ok1 && ok2 {
                pairs[a2][0] = pairs[a2][0].wrapping_add(1);
            } else {
                pairs[a2][0] = 0;
            }
            a2 as u32
        }
        assert_eq!(step(true, true, true, 2, &mut pairs, 0x1234), 2);
        assert_eq!(pairs[2], [1, 0x0082_8FE8]);
        assert_eq!(step(true, false, true, 2, &mut pairs, 0x1234), 2);
        assert_eq!(pairs[2], [0, 0x0082_8FE8]);
        assert_eq!(step(true, true, false, 2, &mut pairs, 0x1234), 2);
        assert_eq!(pairs[2][0], 0);
        assert_eq!(step(false, true, true, 3, &mut pairs, 0x1234), 0x1234);
        assert_eq!(pairs[3], [0, 0]);
        assert_eq!(&R620GJ_CODE[9][0x10..0x14], &[0x83, 0x78, 0x04, 0x00]);
        assert_eq!(&R620GJ_CODE[9][0x19..0x1C], &[0x8B, 0x40, 0x04]);
        assert_eq!(
            &R620GJ_CODE[9][0x1C..0x22],
            &[0x8D, 0x98, 0xF8, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R620GJ_CODE[9][0x22..0x28],
            &[0x8B, 0x90, 0xF8, 0x00, 0x00, 0x00]
        );
        assert_eq!(&R620GJ_CODE[9][0x37..0x3A], &[0x83, 0xC3, 0x78]);
        assert_eq!(&R620GJ_CODE[9][0x3D..0x40], &[0x8B, 0x52, 0x78]);
        assert_eq!(
            &R620GJ_CODE[9][0x52..0x59],
            &[0xFF, 0x04, 0xC5, 0xD8, 0xA9, 0x65, 0x00]
        );
        assert_eq!(
            &R620GJ_CODE[9][0x63..0x6A],
            &[0x89, 0x1C, 0xC5, 0xD8, 0xA9, 0x65, 0x00]
        );
        assert_eq!(&R620GJ_CODE[9][0x43..0x46], &[0x83, 0xC0, 0x14]);
    }

    #[test]
    fn r620gj_446960_scheduler_due_time_and_next_entry() {
        assert_eq!(R620GJ_446960_TABLE_PTR, [0u32; 7]);
        assert_eq!(R620GJ_446960_TIME, [0u32; 7]);
        assert_eq!(R620GJ_446960_INDEX, [0u32; 7]);
        assert_eq!(
            R620GJ_446960_NOW,
            [4066, 3960, 3962, 4527, 4527, 2328, 5712]
        );
        assert_eq!(R620GJ_446960_NOW.iter().max(), Some(&5712));
        assert_eq!(R620GJ_446960_NOW.iter().min(), Some(&2328));
        fn model(
            table: &[[u32; 2]],
            idx: &mut usize,
            cur: &mut u32,
            now: u32,
            call: &mut dyn FnMut(u32) -> i32,
        ) -> i32 {
            let v0 = table[*idx];
            let result = v0[1].wrapping_add(*cur);
            if (result as i32) < (now as i32) {
                *cur = now;
                let r = call(v0[0]);
                if r == 0 {
                    let next = if *idx + 1 < table.len() && table[*idx + 1][0] != 0 {
                        *idx + 1
                    } else {
                        0
                    };
                    *idx = next;
                    return call(table[next][0]);
                }
                return r;
            }
            result as i32
        }
        let table = [[10u32, 100u32], [20, 0], [0, 0]];
        let mut idx = 0usize;
        let mut cur = 0u32;
        let calls = std::cell::RefCell::new(Vec::new());
        let mut seq = [0i32, 7].into_iter();
        let mut call = |id: u32| {
            calls.borrow_mut().push(id);
            seq.next().unwrap_or(0)
        };
        assert_eq!(model(&table, &mut idx, &mut cur, 500, &mut call), 7);
        assert_eq!(idx, 1);
        assert_eq!(cur, 500);
        assert_eq!(*calls.borrow(), vec![10, 20]);
        calls.borrow_mut().clear();
        assert_eq!(model(&table, &mut idx, &mut cur, 400, &mut call), 500);
        assert!(calls.borrow().is_empty());
        idx = 0;
        cur = 0;
        calls.borrow_mut().clear();
        let mut call2 = |id: u32| {
            calls.borrow_mut().push(id);
            5i32
        };
        assert_eq!(model(&table, &mut idx, &mut cur, 500, &mut call2), 5);
        assert_eq!(idx, 0);
        assert_eq!(*calls.borrow(), vec![10]);
        let wrap = [[10u32, 100u32], [0, 0]];
        idx = 0;
        cur = 0;
        calls.borrow_mut().clear();
        let mut seq3 = [0i32, 3].into_iter();
        let mut call3 = |id: u32| {
            calls.borrow_mut().push(id);
            seq3.next().unwrap_or(0)
        };
        assert_eq!(model(&wrap, &mut idx, &mut cur, 500, &mut call3), 3);
        assert_eq!(idx, 0);
        assert_eq!(*calls.borrow(), vec![10, 10]);
        assert_eq!(
            &R620GJ_CODE[10][0x07..0x0C],
            &[0xA1, 0x54, 0x6D, 0x9E, 0x00]
        );
        assert_eq!(
            &R620GJ_CODE[10][0x0F..0x15],
            &[0x8B, 0x15, 0xF8, 0x60, 0x67, 0x00]
        );
        assert_eq!(
            &R620GJ_CODE[10][0x15..0x1A],
            &[0xA1, 0xF0, 0x60, 0x67, 0x00]
        );
        assert_eq!(
            &R620GJ_CODE[10][0x1F..0x24],
            &[0xA1, 0xF4, 0x60, 0x67, 0x00]
        );
        assert_eq!(&R620GJ_CODE[10][0x27..0x2A], &[0x3B, 0x45, 0xFC]);
        assert_eq!(
            &R620GJ_CODE[10][0x2F..0x34],
            &[0xA3, 0xF4, 0x60, 0x67, 0x00]
        );
        assert_eq!(&R620GJ_CODE[10][0x34..0x38], &[0x31, 0xC0, 0xFF, 0x12]);
        assert_eq!(
            &R620GJ_CODE[10][0x47..0x4C],
            &[0x83, 0x7C, 0xC2, 0x08, 0x00]
        );
        assert_eq!(
            &R620GJ_CODE[10][0x59..0x5E],
            &[0xA3, 0xF8, 0x60, 0x67, 0x00]
        );
        assert_eq!(
            &R620GJ_CODE[10][0x63..0x68],
            &[0xB8, 0x01, 0x00, 0x00, 0x00]
        );
    }

    #[test]
    fn r620gj_504dd0_reads_desktop_registry_value_into_260_byte_buffer() {
        assert_eq!(R620GJ_504DD0_BUF_VA, 0x0082_8690);
        assert_eq!(R620GJ_504DD0_BUF_BYTES, 0x104);
        assert_eq!(R620GJ_504DD0_CB_INIT, 260);
        assert_eq!(R620GJ_504DD0_BUF_ZERO_NONZERO, [0u32; 7]);
        assert_eq!(R620GJ_504DD0_SUBKEY.len(), 64);
        assert_eq!(R620GJ_504DD0_SUBKEY_LEN, 64);
        assert_eq!(R620GJ_504DD0_VALUE, "Desktop");
        assert_eq!(R620GJ_504DD0_VALUE_LEN, 7);
        assert_eq!(R620GJ_504DD0_SUBKEY_VA, 0x0059_C846);
        assert_eq!(R620GJ_504DD0_VALUE_VA, 0x0059_C887);
        assert_eq!(R620GJ_504DD0_HKEY_CURRENT_USER, 0x8000_0001);
        assert_eq!(R620GJ_504DD0_SAM, 0xF003F);
        assert_eq!(R620GJ_504DD0_REGOPEN_IAT[0], 0x76DF_F240);
        assert_eq!(R620GJ_504DD0_REGOPEN_IAT[5], 0x76B6_F240);
        assert_eq!(R620GJ_504DD0_REGQUERY_IAT[0], 0x76DF_F080);
        assert_eq!(R620GJ_504DD0_REGQUERY_IAT[6], 0x76B6_F080);
        fn model(open_ok: bool, query_ok: bool, desktop: &str) -> (Vec<u8>, u32) {
            let mut buf = vec![0xAAu8; 260];
            buf.fill(0);
            let mut cb = 260u32;
            if open_ok && query_ok {
                let b = desktop.as_bytes();
                let n = b.len().min(259);
                buf[..n].copy_from_slice(&b[..n]);
                cb = (n + 1) as u32;
            }
            (buf, cb)
        }
        let (b, cb) = model(true, true, "C:\\Users\\x\\Desktop");
        assert_eq!(&b[..18], b"C:\\Users\\x\\Desktop");
        assert_eq!(cb, 19);
        let (z, zcb) = model(false, false, "C:\\Users\\x\\Desktop");
        assert_eq!(z, vec![0u8; 260]);
        assert_eq!(zcb, 260);
        assert_eq!(
            &R620GJ_CODE[11][0x09..0x0E],
            &[0xBA, 0x04, 0x01, 0x00, 0x00]
        );
        assert_eq!(
            &R620GJ_CODE[11][0x11..0x16],
            &[0xB8, 0x90, 0x86, 0x82, 0x00]
        );
        assert_eq!(
            &R620GJ_CODE[11][0x1A..0x1F],
            &[0xE8, 0x21, 0x1E, 0x04, 0x00]
        );
        assert_eq!(
            &R620GJ_CODE[11][0x23..0x28],
            &[0x68, 0x3F, 0x00, 0x0F, 0x00]
        );
        assert_eq!(
            &R620GJ_CODE[11][0x2F..0x34],
            &[0x68, 0x01, 0x00, 0x00, 0x80]
        );
        assert_eq!(
            &R620GJ_CODE[11][0x2A..0x2F],
            &[0x68, 0x46, 0xC8, 0x59, 0x00]
        );
        assert_eq!(
            &R620GJ_CODE[11][0x50..0x55],
            &[0x68, 0x87, 0xC8, 0x59, 0x00]
        );
        assert_eq!(
            &R620GJ_CODE[11][0x34..0x3B],
            &[0x2E, 0xFF, 0x15, 0x98, 0xF4, 0x58, 0x00]
        );
        assert_eq!(
            &R620GJ_CODE[11][0x59..0x60],
            &[0x2E, 0xFF, 0x15, 0x9C, 0xF4, 0x58, 0x00]
        );
    }

    #[test]
    fn r620gj_517f70_teardown_clears_flags_and_calls_optional_callback() {
        assert_eq!(R620GJ_517F70_FLAG_A, [0u32; 7]);
        assert_eq!(R620GJ_517F70_HANDLE_B, [0u32; 7]);
        assert_eq!(R620GJ_517F70_FLAG_C, [0u32; 7]);
        assert_eq!(R620GJ_517F70_FN_A, [0u32; 7]);
        assert_eq!(R620GJ_517F70_FN_B, [0u32; 7]);
        assert_eq!(R620GJ_517F70_CALLBACK_OFF, 0x54);
        fn model(
            flag_a: &mut u32,
            handle_b: &mut u32,
            flag_c: &mut u32,
            obj: i32,
            cb: Option<fn(i32, u32) -> i32>,
            log: &mut Vec<&'static str>,
        ) -> i32 {
            if *flag_a != 0 {
                log.push("fnA");
                *flag_a = 0;
            }
            if *handle_b != 0 {
                log.push("fnB");
            }
            *flag_c = 0;
            if let Some(f) = cb {
                return f(obj, 0);
            }
            obj
        }
        fn cb_ok(obj: i32, arg: u32) -> i32 {
            assert_eq!(obj, 0x77);
            assert_eq!(arg, 0);
            99
        }
        let mut a = 0u32;
        let mut b = 0u32;
        let mut c = 0u32;
        let mut log = Vec::new();
        assert_eq!(model(&mut a, &mut b, &mut c, 0x55, None, &mut log), 0x55);
        assert!(log.is_empty());
        a = 1;
        b = 7;
        c = 5;
        assert_eq!(model(&mut a, &mut b, &mut c, 0x55, None, &mut log), 0x55);
        assert_eq!(a, 0);
        assert_eq!(c, 0);
        assert_eq!(b, 7);
        assert_eq!(log, vec!["fnA", "fnB"]);
        let mut a2 = 0u32;
        let mut b2 = 0u32;
        let mut c2 = 9u32;
        let mut log2 = Vec::new();
        assert_eq!(
            model(&mut a2, &mut b2, &mut c2, 0x77, Some(cb_ok), &mut log2),
            99
        );
        assert_eq!(c2, 0);
        assert_eq!(
            &R620GJ_CODE[12][0x12..0x19],
            &[0x83, 0x3D, 0x88, 0x36, 0x85, 0x00, 0x00]
        );
        assert_eq!(
            &R620GJ_CODE[12][0x1B..0x21],
            &[0xFF, 0x15, 0x78, 0x5F, 0x82, 0x00]
        );
        assert_eq!(
            &R620GJ_CODE[12][0x26..0x2C],
            &[0x89, 0x1D, 0x88, 0x36, 0x85, 0x00]
        );
        assert_eq!(
            &R620GJ_CODE[12][0x2C..0x33],
            &[0x83, 0x3D, 0xE8, 0x35, 0x85, 0x00, 0x00]
        );
        assert_eq!(
            &R620GJ_CODE[12][0x40..0x46],
            &[0xFF, 0x15, 0x9C, 0x5E, 0x82, 0x00]
        );
        assert_eq!(
            &R620GJ_CODE[12][0x4E..0x53],
            &[0xA3, 0x84, 0x36, 0x85, 0x00]
        );
        assert_eq!(&R620GJ_CODE[12][0x56..0x5A], &[0x83, 0x78, 0x54, 0x00]);
        assert_eq!(&R620GJ_CODE[12][0x64..0x67], &[0xFF, 0x51, 0x54]);
    }

    #[test]
    fn r620gj_530240_scans_nibbles_for_zero_in_dump_strings() {
        assert_eq!(R620GJ_530240_LO_MASK, 0x0F);
        assert_eq!(R620GJ_530240_HI_MASK, 0xF0);
        fn scan(bytes: &[u8], a2: i32, a3: i32, guard: usize) -> (i32, usize) {
            let mut v7 = 0i32;
            let mut pos = 0usize;
            'outer: loop {
                if v7 >= a3 {
                    return (0, pos);
                }
                let mut i = 0i32;
                loop {
                    let v3 = if (a2 & 1) <= i { a2 } else { a2 + 1 };
                    if v3 == 0 {
                        v7 += 1;
                        continue 'outer;
                    }
                    let b = bytes.get(pos).copied().unwrap_or(0);
                    if (b & R620GJ_530240_LO_MASK) == 0 || (b & R620GJ_530240_HI_MASK) == 0 {
                        return (1, pos);
                    }
                    pos += 1;
                    i += 2;
                    if pos >= guard {
                        return (-1, pos);
                    }
                }
            }
        }
        let subkey = R620GJ_504DD0_SUBKEY.as_bytes();
        assert_eq!(subkey[44], b'p');
        assert_eq!(subkey[44], 0x70);
        assert_eq!(scan(subkey, 2, 1, 200), (1, 44));
        let desktop = R620GJ_504DD0_VALUE.as_bytes();
        assert_eq!(desktop[6], b'p');
        assert_eq!(scan(desktop, 2, 1, 200), (1, 6));
        assert_eq!(scan(subkey, 0, 5, 200), (0, 0));
        assert_eq!(scan(subkey, -1, 3, 200), (0, 0));
        assert_eq!(scan(subkey, 2, 0, 200), (0, 0));
        assert_eq!(scan(&[0xAB, 0xCD, 0x0F], 1, 1, 200), (1, 2));
        assert_eq!(scan(&[0x0B], 2, 1, 200), (1, 0));
        assert_eq!(scan(&[0xB0], 2, 1, 200), (1, 0));
        assert_eq!(scan(&[0xAB, 0xCD], 2, 1, 2), (-1, 2));
        assert_eq!(&R620GJ_CODE[13][0x39..0x3C], &[0x83, 0xE0, 0x01]);
        assert_eq!(&R620GJ_CODE[13][0x51..0x54], &[0xF6, 0x00, 0x0F]);
        assert_eq!(&R620GJ_CODE[13][0x59..0x5C], &[0xF6, 0x00, 0xF0]);
        assert_eq!(&R620GJ_CODE[13][0x2C..0x30], &[0x83, 0x45, 0xF8, 0x02]);
        assert_eq!(&R620GJ_CODE[13][0x33..0x36], &[0xFF, 0x45, 0xEC]);
        assert_eq!(
            &R620GJ_CODE[13][0x5E..0x63],
            &[0xB8, 0x01, 0x00, 0x00, 0x00]
        );
    }
}
