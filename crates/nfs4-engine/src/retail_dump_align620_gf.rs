//! Round 620 Batch GF -- dump-numeric alignment of 14 functions (99-103 B).
//!
//! Evidence: every code byte, direct `call rel32` target and immediate below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! The dump globals/tables quoted in the tests were read through the same kit.

#![allow(dead_code)]

pub const R620GF_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R620GF_NAMES: [&str; 14] = [
    "sub_4883E0",
    "sub_576E60",
    "sub_5182C0",
    "sub_4185C0",
    "sub_49FE20",
    "sub_552230",
    "sub_462900",
    "sub_465110",
    "sub_4FAA80",
    "sub_512D00",
    "sub_52A400",
    "sub_5303C0",
    "sub_558030",
    "sub_45ED90",
];

pub const R620GF_EAS: [u32; 14] = [
    0x004883E0, 0x00576E60, 0x005182C0, 0x004185C0, 0x0049FE20, 0x00552230, 0x00462900, 0x00465110,
    0x004FAA80, 0x00512D00, 0x0052A400, 0x005303C0, 0x00558030, 0x0045ED90,
];

pub const R620GF_SIZES: [u16; 14] = [
    99, 99, 100, 101, 101, 101, 102, 102, 102, 102, 102, 102, 102, 103,
];

pub const R620GF_CODE_SHA256: [&str; 14] = [
    "28675f71f9f87aef96cf4e7c7b0083e68813a04f5f70dbd87a4581a36d03caee",
    "415ad4adf6e542a09fcef1d306ca88b0958c74009898e74d66a268f03a2acfaf",
    "e38cc6cc5fccfb211467f238417a54aaf3da3488f417537369ede04d0517e615",
    "4c9f35813063efb2fe1ac21b60bed3f6bdc37eba3ce020146219c63bbe89f15d",
    "d39b3769dcfd610b73333a9e56823640c7a8db1824a2d255150f2b2937f7ce40",
    "e46a56d1c9a2d193e50d6edf7a812cb7fbe27615ae310d19478ffaddc08eaac8",
    "ad188b4d3dd058117e38e66c3dc6bd74d8ec1e45521583dfaff18b970518a843",
    "32bdfddae8aa4604468be4ff58b4212569f2f48779ba85363012448e2d56f93f",
    "c9dfe8e9e2180bd602ecd713b15e50a4c853dc010e8f86c8f33b05c0fc829627",
    "cf22e4821571aa7bc8812e9baf41a425373d289430bd9f36b57870e63141b26d",
    "69edb3176a85f8a6a40c5507817a3b0b47c3b3bb37b1b3779fdebce048a18e2c",
    "b6cbe3df914345f2c879b4b29169c7673f51e026a751ab2cffc8d1b51febcf07",
    "5575ea4eea00e6e2d73d15b3d248980a42e2108b66129ff5ae29570dc0d711db",
    "82b1b74b66c88f1a42a6200fbb8b4f2a93d67abe2052cd2ea164c6b4d027d254",
];

pub const R620GF_CODE_FNV64: [u64; 14] = [
    0x2F6D952D90AAA36B,
    0xA31A3B41DAD1FE0D,
    0x4DBF3FE5916127C8,
    0x6DFAB525CC1AA83A,
    0xC34847F964C11D0A,
    0x9D84ADEB8F6A409B,
    0x5DAD13F07E4D814F,
    0xCE92BFC288A0FD11,
    0xE5DB4BAF93A17DC8,
    0x8AF1738263F35C42,
    0x96243FF5D11245C0,
    0x5F9CE6BE7DE8D58E,
    0x279137105DD5BC63,
    0x19965279E926C967,
];

pub const R620GF_CODE: [&[u8]; 14] = [
    &[
        0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x8B, 0x45,
        0xF0, 0xE8, 0x5B, 0xF8, 0xFF, 0xFF, 0x48, 0x3B, 0x45, 0xF4, 0x7C, 0x3E, 0x8B, 0x45, 0xF0,
        0x8B, 0x80, 0xE0, 0x00, 0x00, 0x00, 0x89, 0x45, 0xF8, 0x31, 0xC9, 0x89, 0x4D, 0xFC, 0xEB,
        0x06, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x8B, 0x45, 0xF0, 0xE8, 0x34, 0xF8, 0xFF, 0xFF,
        0x3B, 0x45, 0xFC, 0x7E, 0x18, 0x8B, 0x45, 0xFC, 0xC1, 0xE0, 0x02, 0x03, 0x45, 0xF8, 0x8B,
        0x00, 0x3B, 0x45, 0xF4, 0x75, 0xDD, 0x8B, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x59, 0xC3, 0xB8,
        0xFF, 0xFF, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x56, 0x57, 0x89, 0xC7, 0x81, 0xE2, 0xFF, 0x00, 0x00, 0x00, 0x8B, 0x40, 0x30,
        0xE8, 0x8C, 0xFD, 0xFF, 0xFF, 0x3B, 0x47, 0x2C, 0x73, 0x0F, 0x3B, 0x47, 0x30, 0x76, 0x0A,
        0xC7, 0x47, 0x34, 0x00, 0x00, 0x00, 0x00, 0x89, 0x47, 0x30, 0x8D, 0x4F, 0x54, 0x89, 0xC8,
        0xE8, 0x6E, 0x73, 0xFF, 0xFF, 0x3B, 0x47, 0x30, 0x77, 0x27, 0x8D, 0x5F, 0x38, 0x89, 0xCE,
        0x89, 0xC2, 0x89, 0xC8, 0xE8, 0x2B, 0x76, 0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x09, 0x89, 0xC2,
        0x89, 0xD8, 0xE8, 0x7E, 0x70, 0xFF, 0xFF, 0x89, 0xF0, 0xE8, 0x47, 0x73, 0xFF, 0xFF, 0x3B,
        0x47, 0x30, 0x76, 0xDE, 0x5F, 0x5E, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x52, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x31, 0xD2, 0x89,
        0x55, 0xFC, 0x83, 0x3D, 0x90, 0x36, 0x85, 0x00, 0x00, 0x74, 0x43, 0xFF, 0x15, 0xC0, 0x5F,
        0x82, 0x00, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x75, 0x09, 0xFF, 0x15, 0x50, 0x60,
        0x82, 0x00, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x75, 0x09, 0xFF, 0x15, 0x54, 0x60,
        0x82, 0x00, 0x89, 0x45, 0xFC, 0x31, 0xFF, 0x89, 0x3D, 0x90, 0x36, 0x85, 0x00, 0x8B, 0x45,
        0xF8, 0x83, 0x78, 0x54, 0x00, 0x74, 0x0B, 0x8B, 0x45, 0xFC, 0x31, 0xD2, 0x8B, 0x4D, 0xF8,
        0xFF, 0x51, 0x54, 0x89, 0xEC, 0x5D, 0x5F, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0xA1, 0x64, 0x3B, 0x85, 0x00,
        0x8B, 0x15, 0x5C, 0x3B, 0x85, 0x00, 0x05, 0x80, 0x05, 0x00, 0x00, 0x39, 0xD0, 0x7F, 0x40,
        0x8B, 0x45, 0xFC, 0x83, 0xB8, 0xDC, 0x05, 0x00, 0x00, 0x00, 0x7E, 0x34, 0x8B, 0x45, 0xFC,
        0xFF, 0x88, 0xDC, 0x05, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0x83, 0xB8, 0xDC, 0x05, 0x00, 0x00,
        0x00, 0x75, 0x1F, 0x8B, 0x15, 0x78, 0x1A, 0x66, 0x00, 0x2B, 0x15, 0x3C, 0xCA, 0x5C, 0x00,
        0xE8, 0x40, 0x52, 0x00, 0x00, 0x39, 0xC2, 0x7D, 0x0A, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89,
        0xEC, 0x5D, 0x5A, 0xC3, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x51, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x89,
        0x5D, 0xF8, 0x8B, 0x45, 0xF0, 0xE8, 0xE7, 0x17, 0x0B, 0x00, 0x83, 0xC0, 0x09, 0x89, 0x45,
        0xFC, 0x8B, 0x45, 0xF4, 0x8B, 0x55, 0xF8, 0x8B, 0x08, 0x8D, 0x04, 0x0A, 0x8A, 0x00, 0x25,
        0xFF, 0x00, 0x00, 0x00, 0x3B, 0x45, 0xFC, 0x74, 0x0B, 0x8B, 0x45, 0xF4, 0xC7, 0x00, 0x00,
        0x00, 0x00, 0x00, 0xEB, 0x1C, 0x8B, 0x45, 0xF4, 0xFF, 0x00, 0x8B, 0x45, 0xF4, 0x8B, 0x55,
        0xF8, 0x8B, 0x38, 0x8D, 0x04, 0x3A, 0x80, 0x38, 0x00, 0x75, 0x07, 0xB8, 0x01, 0x00, 0x00,
        0x00, 0xEB, 0x02, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5F, 0x59, 0xC3,
    ],
    &[
        0x52, 0x8B, 0x00, 0x25, 0xFF, 0x00, 0x00, 0x00, 0xBA, 0x04, 0x00, 0x00, 0x00, 0x83, 0xF8,
        0x50, 0x73, 0x13, 0x83, 0xF8, 0x03, 0x73, 0x3C, 0x83, 0xF8, 0x01, 0x75, 0x05, 0xBA, 0x01,
        0x00, 0x00, 0x00, 0x89, 0xD0, 0x5A, 0xC3, 0x76, 0x23, 0x83, 0xF8, 0x63, 0x73, 0x10, 0x83,
        0xF8, 0x56, 0x72, 0xF0, 0x76, 0xE9, 0x83, 0xF8, 0x60, 0x74, 0xE4, 0x89, 0xD0, 0x5A, 0xC3,
        0x76, 0x0C, 0x83, 0xF8, 0x79, 0x72, 0xDE, 0x76, 0xD7, 0x83, 0xF8, 0x7A, 0x75, 0xD7, 0xBA,
        0x04, 0x00, 0x00, 0x00, 0x89, 0xD0, 0x5A, 0xC3, 0x76, 0xF5, 0x83, 0xF8, 0x40, 0x72, 0xC7,
        0x76, 0xEE, 0x83, 0xF8, 0x44, 0x74, 0xBB, 0x89, 0xD0, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0xBC, 0x22, 0x00, 0x00, 0x89, 0x45, 0xF4,
        0x8D, 0x8D, 0x44, 0xDD, 0xFF, 0xFF, 0xBA, 0xE0, 0x4C, 0x7C, 0x00, 0xB8, 0x80, 0x4B, 0x7C,
        0x00, 0x31, 0xDB, 0xE8, 0x3A, 0xE7, 0xFE, 0xFF, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF4, 0x80,
        0x60, 0x08, 0xFE, 0x83, 0x7D, 0xF8, 0x00, 0x74, 0x1B, 0x83, 0xBD, 0x4C, 0xDD, 0xFF, 0xFF,
        0xFF, 0x74, 0x12, 0x8B, 0x45, 0xF4, 0x80, 0x48, 0x08, 0x01, 0x8B, 0x85, 0x28, 0xF8, 0xFF,
        0xFF, 0xE8, 0xCF, 0x48, 0x01, 0x00, 0x8B, 0x45, 0xF4, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC,
        0xFF, 0x45, 0xFC, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x8B, 0x0D, 0x78,
        0x27, 0x5B, 0x00, 0x8B, 0x41, 0x74, 0xC1, 0xF8, 0x10, 0x89, 0x45, 0xF8, 0x8B, 0x15, 0x40,
        0x27, 0x5B, 0x00, 0x80, 0x4A, 0x08, 0x80, 0xA1, 0x5C, 0x27, 0x5B, 0x00, 0x80, 0x48, 0x08,
        0x80, 0x66, 0x83, 0x79, 0x76, 0x00, 0x75, 0x06, 0x80, 0x62, 0x08, 0x7F, 0xEB, 0x18, 0x80,
        0x60, 0x08, 0x7F, 0x83, 0x7D, 0xF8, 0x00, 0x74, 0x1A, 0x8B, 0x55, 0xF8, 0xBB, 0x01, 0x00,
        0x00, 0x00, 0x4A, 0xE8, 0xDD, 0xFA, 0xFF, 0xFF, 0x8B, 0x45, 0xF4, 0x89, 0x45, 0xFC, 0x8B,
        0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x0C, 0x02, 0x00, 0x00, 0x89, 0x45, 0xF4, 0x89, 0x55,
        0xFC, 0x8B, 0x45, 0xF4, 0x50, 0x2E, 0xFF, 0x15, 0xD4, 0xF5, 0x58, 0x00, 0x89, 0x45, 0xF8,
        0x83, 0x7D, 0xF8, 0x00, 0x74, 0x10, 0x8B, 0x55, 0xF8, 0x8B, 0x45, 0xFC, 0xE8, 0x61, 0xDB,
        0xFF, 0xFF, 0x89, 0x45, 0xF8, 0xEB, 0x2A, 0x8B, 0x45, 0xF4, 0x50, 0x8B, 0x45, 0xF8, 0x50,
        0x68, 0xDE, 0xB7, 0x59, 0x00, 0x8D, 0x85, 0xF4, 0xFD, 0xFF, 0xFF, 0x50, 0xE8, 0xB3, 0xB3,
        0x04, 0x00, 0x83, 0xC4, 0x10, 0x8D, 0x85, 0xF4, 0xFD, 0xFF, 0xFF, 0x50, 0x2E, 0xFF, 0x15,
        0xE8, 0xF5, 0x58, 0x00, 0x8B, 0x45, 0xF8, 0x89, 0xEC, 0x5D, 0x59, 0xC3,
    ],
    &[
        0x52, 0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x15, 0x24, 0x4D,
        0x7C, 0x00, 0x8B, 0x45, 0xFC, 0x3B, 0x04, 0x95, 0x88, 0x1A, 0x66, 0x00, 0x75, 0x11, 0x83,
        0x3D, 0xE4, 0x4B, 0x7C, 0x00, 0x00, 0x75, 0x08, 0x8B, 0x45, 0xFC, 0xE8, 0x22, 0x3B, 0xFB,
        0xFF, 0x8B, 0x35, 0xA0, 0x90, 0x82, 0x00, 0x85, 0xF6, 0x74, 0x05, 0x83, 0xFE, 0x01, 0x75,
        0x15, 0x8B, 0x45, 0xFC, 0x8B, 0x80, 0xEC, 0x01, 0x00, 0x00, 0xE8, 0x25, 0x00, 0x00, 0x00,
        0xE8, 0x90, 0x06, 0x00, 0x00, 0xEB, 0x0E, 0x8B, 0x45, 0xFC, 0x8B, 0x80, 0xEC, 0x01, 0x00,
        0x00, 0xE8, 0x40, 0xF2, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x5E, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x31, 0xD2, 0x89, 0x55,
        0xF8, 0xEB, 0x06, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x0A, 0x7D, 0x36,
        0x8B, 0x55, 0xF8, 0x8D, 0x04, 0xD5, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0xC1, 0xE0, 0x02,
        0x01, 0xD0, 0x31, 0xF6, 0x89, 0x34, 0xC5, 0xC4, 0x81, 0x89, 0x00, 0x8B, 0x55, 0xF8, 0x8D,
        0x04, 0xD5, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0xC1, 0xE0, 0x02, 0x01, 0xD0, 0x30, 0xD2,
        0x88, 0x14, 0xC5, 0xC8, 0x81, 0x89, 0x00, 0xEB, 0xBE, 0x8B, 0x45, 0xF4, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x5E, 0x5A, 0xC3,
    ],
    &[
        0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x89, 0x45, 0xEC, 0x89, 0x55, 0xF0, 0x89, 0x5D,
        0xF4, 0x31, 0xD2, 0x89, 0x55, 0xF8, 0xEB, 0x06, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x8B,
        0x45, 0xF8, 0x3B, 0x45, 0xF0, 0x7D, 0x3A, 0x31, 0xF6, 0x89, 0x75, 0xFC, 0xEB, 0x0D, 0x8B,
        0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x8B, 0x45, 0xEC, 0x83, 0x45, 0xEC, 0x02, 0x8B, 0x45, 0xFC,
        0x3B, 0x45, 0xF4, 0x7D, 0xD6, 0x8B, 0x45, 0xEC, 0x66, 0x81, 0x38, 0xC0, 0x07, 0x74, 0x0A,
        0x8B, 0x45, 0xEC, 0x66, 0x81, 0x38, 0xE0, 0x07, 0x75, 0xD7, 0xB8, 0x01, 0x00, 0x00, 0x00,
        0x89, 0xEC, 0x5D, 0x5E, 0xC3, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5E, 0xC3,
    ],
    &[
        0x53, 0x51, 0x89, 0xC3, 0xB9, 0x02, 0x00, 0x00, 0x00, 0x8B, 0x00, 0x0F, 0xC8, 0xF7, 0xD9,
        0x8D, 0x0C, 0xCD, 0x20, 0x00, 0x00, 0x00, 0xD3, 0xE8, 0xB9, 0x02, 0x00, 0x00, 0x00, 0x89,
        0xC2, 0x8D, 0x43, 0x02, 0x8B, 0x00, 0x0F, 0xC8, 0xF7, 0xD9, 0x8D, 0x0C, 0xCD, 0x20, 0x00,
        0x00, 0x00, 0xD3, 0xE8, 0x83, 0xFA, 0x01, 0x75, 0x1C, 0x3D, 0xBE, 0x08, 0x00, 0x00, 0x75,
        0x19, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x85, 0xD2, 0x74, 0x1B, 0x85, 0xC0, 0x74, 0x17, 0xB8,
        0x01, 0x00, 0x00, 0x00, 0x59, 0x5B, 0xC3, 0x31, 0xD2, 0xEB, 0xE0, 0x3D, 0xFF, 0xFF, 0x00,
        0x00, 0x74, 0xE0, 0x31, 0xC0, 0xEB, 0xE1, 0x31, 0xC0, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x66, 0xC7, 0x40,
        0x0C, 0xC8, 0x00, 0x8B, 0x45, 0xFC, 0x66, 0xC7, 0x40, 0x0E, 0x40, 0x00, 0x8B, 0x45, 0xFC,
        0x66, 0xC7, 0x40, 0x64, 0xB8, 0x01, 0x8B, 0x45, 0xFC, 0x66, 0xC7, 0x40, 0x66, 0x7C, 0x01,
        0x8B, 0x45, 0xFC, 0x66, 0xC7, 0x40, 0x6A, 0xC8, 0x00, 0x8B, 0x45, 0xFC, 0x66, 0xC7, 0x40,
        0x6C, 0x40, 0x00, 0x8B, 0x45, 0xFC, 0x66, 0xC7, 0x40, 0x70, 0xCF, 0x00, 0x8B, 0x45, 0xFC,
        0x66, 0xC7, 0x40, 0x6E, 0x9F, 0x01, 0x8B, 0x45, 0xFC, 0x66, 0xC7, 0x40, 0x72, 0x1D, 0x00,
        0x8B, 0x45, 0xFC, 0x66, 0xC7, 0x40, 0x74, 0x1D, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
];

pub const R620GF_DIRECT_CALLS: [&[(u8, u32)]; 14] = [
    &[(0x10, 0x00487C50), (0x37, 0x00487C50)],
    &[
        (0x0F, 0x00576C00),
        (0x2D, 0x0056E200),
        (0x40, 0x0056E4D0),
        (0x4D, 0x0056DF30),
        (0x54, 0x0056E200),
    ],
    &[],
    &[(0x4B, 0x0041D850)],
    &[(0x14, 0x00551620)],
    &[],
    &[(0x21, 0x00451060), (0x4C, 0x00477220)],
    &[(0x4E, 0x00464C40)],
    &[(0x2A, 0x004F8610), (0x48, 0x00545E80)],
    &[
        (0x29, 0x004C6850),
        (0x46, 0x00512D70),
        (0x4B, 0x005133E0),
        (0x5B, 0x00511FA0),
    ],
    &[],
    &[],
    &[],
    &[],
];

// ---- sub_4883E0: dword array at +0xE0; guard (count-1) >= a2 ---------------
pub const R620GF_4883E0_ARRAY_OFF: u32 = 0xE0;
pub const R620GF_4883E0_COUNT_FN: u32 = 0x0048_7C50;
pub const R620GF_4883E0_NOT_FOUND: i32 = -1;

// ---- sub_576E60: cursor +0x30/max +0x2C/reset +0x34/list +0x38/queue +0x54 --
pub const R620GF_576E60_MAX_OFF: u32 = 0x2C;
pub const R620GF_576E60_CUR_OFF: u32 = 0x30;
pub const R620GF_576E60_RESET_OFF: u32 = 0x34;
pub const R620GF_576E60_LIST_OFF: u32 = 0x38;
pub const R620GF_576E60_QUEUE_OFF: u32 = 0x54;
pub const R620GF_576E60_SCALE_FN: u32 = 0x0057_6C00;
pub const R620GF_576E60_HEAD_FN: u32 = 0x0056_E200;
pub const R620GF_576E60_FIND_FN: u32 = 0x0056_E4D0;
pub const R620GF_576E60_ADD_FN: u32 = 0x0056_DF30;
pub const R620GF_576E60_CALLER_GLOBAL_VA: u32 = 0x005C_5790;
pub const R620GF_576E60_CALLER_GLOBAL: u32 = 0x190;

// ---- sub_5182C0: gate 0x853690; three fallback fn pointers; cb at +0x54 ----
pub const R620GF_5182C0_GATE_VA: u32 = 0x0085_3690;
pub const R620GF_5182C0_GATE_DUMP: [u32; 7] = [0; 7];
pub const R620GF_5182C0_FN0_VA: u32 = 0x0082_5FC0;
pub const R620GF_5182C0_FN1_VA: u32 = 0x0082_6050;
pub const R620GF_5182C0_FN2_VA: u32 = 0x0082_6054;
pub const R620GF_5182C0_FN_DUMP: [u32; 3] = [0; 3];
pub const R620GF_5182C0_CALLBACK_OFF: u32 = 0x54;

// ---- sub_4185C0: a+0x580 <= b; field +0x5DC countdown; signed i64 pair -----
pub const R620GF_4185C0_A_VA: u32 = 0x0085_3B64;
pub const R620GF_4185C0_B_VA: u32 = 0x0085_3B5C;
pub const R620GF_4185C0_ADD: u32 = 0x580;
pub const R620GF_4185C0_A_DUMP: [u32; 7] = [0x200, 0x200, 0x200, 0x200, 0x200, 0, 0x200];
pub const R620GF_4185C0_B_DUMP: [u32; 7] = [0x22F, 0x1D2, 0x1D4, 0x29D, 0x2A2, 0, 0x1D6];
pub const R620GF_4185C0_COUNT_OFF: u32 = 0x5DC;
pub const R620GF_4185C0_TIME_A_VA: u32 = 0x0066_1A78;
pub const R620GF_4185C0_TIME_B_VA: u32 = 0x005C_CA3C;
pub const R620GF_4185C0_TIME_DUMP: [u32; 2] = [0, 0];
pub const R620GF_4185C0_CALL_FN: u32 = 0x0041_D850;

// ---- sub_49FE20: expected = toupper(a1)+9; table at 0x5B8560 = BATHURST+9 --
pub const R620GF_49FE20_TOUPPER_FN: u32 = 0x0055_1620;
pub const R620GF_49FE20_SHIFT: u32 = 9;
pub const R620GF_49FE20_TABLE_VA: u32 = 0x005B_8560;
pub const R620GF_49FE20_TABLE: &[u8] = b"KJ]Q^[\\]\0";
pub const R620GF_49FE20_KEYS: &[u8] = b"BATHURST";

// ---- sub_552230: 1-byte classify; 1 only for 01/44/56/60/79, else 4 -------
pub const R620GF_552230_ONE_BYTES: [u8; 5] = [0x01, 0x44, 0x56, 0x60, 0x79];
pub const R620GF_552230_DEFAULT: i32 = 4;

// ---- sub_462900: stack 0x22BC; globals 0x7C4B80/0x7C4CE0; v2[2] != -1 ----
pub const R620GF_462900_STACK: u32 = 0x22BC;
pub const R620GF_462900_V2_2_OFF: u32 = 8;
pub const R620GF_462900_ARG_OFF: u32 = 0x1AE4;
pub const R620GF_462900_A_VA: u32 = 0x007C_4B80;
pub const R620GF_462900_B_VA: u32 = 0x007C_4CE0;
pub const R620GF_462900_A_DUMP: [u32; 8] = [1, 0, 0, 0, 6, 0, 0, 1];
pub const R620GF_462900_B_DUMP: [u32; 8] = [1, 0, 0, 2, 0, 0, 0, 0];
pub const R620GF_462900_CALL_FN: u32 = 0x0045_1060;
pub const R620GF_462900_APPLY_FN: u32 = 0x0047_7220;

// ---- sub_465110: three globals -> 0x6C109C/0x6C11B4/0x6C12CC; flags +8 ----
pub const R620GF_465110_P0_VA: u32 = 0x005B_2778;
pub const R620GF_465110_P1_VA: u32 = 0x005B_2740;
pub const R620GF_465110_P2_VA: u32 = 0x005B_275C;
pub const R620GF_465110_PTRS: [u32; 3] = [0x006C_109C, 0x006C_11B4, 0x006C_12CC];
pub const R620GF_465110_P0_D74: u32 = 0;
pub const R620GF_465110_P0_W76: u16 = 0;
pub const R620GF_465110_P1_D74: u32 = 0xFF38_79ED;
pub const R620GF_465110_P1_W76: u16 = 0xFF38;
pub const R620GF_465110_P2_D74: u32 = 0xFF38_79ED;
pub const R620GF_465110_P2_W76: u16 = 0xFF38;
pub const R620GF_465110_P1_B8: u8 = 0;
pub const R620GF_465110_P2_B8: u8 = 0;
pub const R620GF_465110_CALL_FN: u32 = 0x0046_4C40;

// ---- sub_4FAA80: LoadLibraryA / format string / OutputDebugStringA ---------
pub const R620GF_4FAA80_FMT_VA: u32 = 0x0059_B7DE;
pub const R620GF_4FAA80_FMT: &[u8] = b"Error %d on LoadLibrary %s\n";
pub const R620GF_4FAA80_LOADLIB_IAT: u32 = 0x0058_F5D4;
pub const R620GF_4FAA80_DEBUG_IAT: u32 = 0x0058_F5E8;
pub const R620GF_4FAA80_LOADLIB_DUMP: [u32; 7] = [
    0x675B_EB90,
    0x761A_0E70,
    0x761A_0E70,
    0x761A_0E70,
    0x761A_0E70,
    0x7673_0E70,
    0x7673_0E70,
];
pub const R620GF_4FAA80_DEBUG_DUMP: [u32; 7] = [
    0x7619_9350,
    0x7619_9350,
    0x7619_9350,
    0x7619_9350,
    0x7619_9350,
    0x7672_9350,
    0x7672_9350,
];
pub const R620GF_4FAA80_STACK: u32 = 0x20C;
pub const R620GF_4FAA80_BIND_FN: u32 = 0x004F_8610;
pub const R620GF_4FAA80_SPRINTF_FN: u32 = 0x0054_5E80;

// ---- sub_512D00: index 0x7C4D24; table 0x661A88; flag 0x7C4BE4; mode 0x8290A0
pub const R620GF_512D00_INDEX_VA: u32 = 0x007C_4D24;
pub const R620GF_512D00_INDEX: u32 = 0;
pub const R620GF_512D00_TABLE_VA: u32 = 0x0066_1A88;
pub const R620GF_512D00_TABLE_NONZERO: [u32; 8] = [
    0x0066_1D98,
    0x0066_286C,
    0x0066_3340,
    0x0066_3E14,
    0x0066_48E8,
    0x0066_53BC,
    0x0066_5E90,
    0x0066_6964,
];
pub const R620GF_512D00_TABLE_DIALOG: [u32; 8] = [0; 8];
pub const R620GF_512D00_FLAG_VA: u32 = 0x007C_4BE4;
pub const R620GF_512D00_FLAG: u32 = 0;
pub const R620GF_512D00_MODE_VA: u32 = 0x0082_90A0;
pub const R620GF_512D00_MODE: u32 = 0;
pub const R620GF_512D00_FIELD_OFF: u32 = 0x1EC;
pub const R620GF_512D00_RESET_FN: u32 = 0x004C_6850;
pub const R620GF_512D00_SLOW0_FN: u32 = 0x0051_2D70;
pub const R620GF_512D00_SLOW1_FN: u32 = 0x0051_33E0;
pub const R620GF_512D00_FAST_FN: u32 = 0x0051_1FA0;

// ---- sub_52A400: 10 records, stride 232; dword @ +0, byte @ +4 ------------
pub const R620GF_52A400_DWORD_BASE: u32 = 0x0089_81C4;
pub const R620GF_52A400_BYTE_BASE: u32 = 0x0089_81C8;
pub const R620GF_52A400_COUNT: u32 = 10;
pub const R620GF_52A400_STRIDE: u32 = 232;
pub const R620GF_52A400_DWORD_DUMP: [u32; 10] = [0; 10];
pub const R620GF_52A400_BYTE_DUMP: [u8; 10] = [84, 84, 84, 0, 0, 0, 0, 0, 0, 0];

// ---- sub_5303C0: scan rows x cols of u16 for 1984 (0x7C0) or 2016 (0x7E0) -
pub const R620GF_5303C0_WORD_A: u16 = 1984;
pub const R620GF_5303C0_WORD_B: u16 = 2016;
pub const R620GF_5303C0_CALLER_EA: u32 = 0x0053_2BA8;

// ---- sub_558030: big-endian u16 at +0 == 1 and at +2 == 2238 or 0xFFFF ----
pub const R620GF_558030_MAGIC: u16 = 1;
pub const R620GF_558030_ID_A: u16 = 0x08BE;
pub const R620GF_558030_ID_B: u16 = 0xFFFF;
pub const R620GF_558030_PATTERN: [u8; 4] = [0x00, 0x01, 0x08, 0xBE];
pub const R620GF_558030_PATTERN_TAIL: [u8; 4] = [0xC9, 0x32, 0xFD, 0x9E];
pub const R620GF_558030_HITS: [u32; 7] = [
    0x05D7_AA11,
    0x033E_AA11,
    0x0349_AA11,
    0x0340_AA11,
    0x033E_AA11,
    0,
    0x0336_AA11,
];

// ---- sub_45ED90: ten word stores into a layout object ---------------------
pub const R620GF_45ED90_WRITE_OFFSETS: [u32; 10] =
    [0x0C, 0x0E, 0x64, 0x66, 0x6A, 0x6C, 0x70, 0x6E, 0x72, 0x74];
pub const R620GF_45ED90_WRITE_VALUES: [u16; 10] = [200, 64, 440, 380, 200, 64, 207, 415, 29, 29];
pub const R620GF_45ED90_SLOT_OFFSETS: [u32; 10] =
    [0x0C, 0x0E, 0x64, 0x66, 0x6A, 0x6C, 0x6E, 0x70, 0x72, 0x74];
pub const R620GF_45ED90_SLOT_VALUES: [u16; 10] = [200, 64, 440, 380, 200, 64, 415, 207, 29, 29];

#[cfg(test)]
mod tests {
    use super::*;

    fn r620gf_fnv64(data: &[u8]) -> u64 {
        let mut h: u64 = 0xCBF2_9CE4_8422_2325;
        for &b in data {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    fn r620gf_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
        let end = off.checked_add(5)?;
        if code.get(off..end)?.first() != Some(&0xE8) {
            return None;
        }
        let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
        Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
    }

    #[test]
    fn r620gf_dump_code_table_matches_7_of_7_shapes() {
        assert_eq!(R620GF_DUMPS.len(), 7);
        assert_eq!(R620GF_NAMES.len(), 14);
        assert_eq!(R620GF_EAS.len(), 14);
        assert_eq!(R620GF_SIZES.len(), 14);
        assert_eq!(R620GF_CODE_SHA256.len(), 14);
        assert_eq!(R620GF_CODE_FNV64.len(), 14);
        assert_eq!(R620GF_CODE.len(), 14);
        assert_eq!(R620GF_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R620GF_CODE[i].len(),
                R620GF_SIZES[i] as usize,
                "{}",
                R620GF_NAMES[i]
            );
            assert_eq!(
                r620gf_fnv64(R620GF_CODE[i]),
                R620GF_CODE_FNV64[i],
                "{}",
                R620GF_NAMES[i]
            );
            assert_eq!(R620GF_CODE_SHA256[i].len(), 64);
            for &(off, target) in R620GF_DIRECT_CALLS[i] {
                assert_eq!(
                    r620gf_call_target(R620GF_CODE[i], R620GF_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R620GF_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 18);
        assert_eq!(R620GF_EAS[0], 0x0048_83E0);
        assert_eq!(R620GF_SIZES[0], 99);
        assert_eq!(R620GF_EAS[13], 0x0045_ED90);
        assert_eq!(R620GF_SIZES[13], 103);
        assert_eq!(R620GF_SIZES.iter().map(|&s| s as u32).sum::<u32>(), 1418);
        assert_eq!(R620GF_SIZES.iter().filter(|&&s| s == 99).count(), 2);
        assert_eq!(R620GF_SIZES.iter().filter(|&&s| s == 100).count(), 1);
        assert_eq!(R620GF_SIZES.iter().filter(|&&s| s == 101).count(), 3);
        assert_eq!(R620GF_SIZES.iter().filter(|&&s| s == 102).count(), 7);
        assert_eq!(R620GF_SIZES.iter().filter(|&&s| s == 103).count(), 1);
    }

    #[test]
    fn r620gf_4883e0_finds_target_in_e0_array_with_range_guard() {
        assert_eq!(R620GF_4883E0_ARRAY_OFF, 0xE0);
        assert_eq!(R620GF_4883E0_COUNT_FN, 0x0048_7C50);
        assert_eq!(R620GF_4883E0_NOT_FOUND, -1);
        fn find(count: i32, arr: &[i32], target: i32) -> i32 {
            if count - 1 >= target {
                let mut i = 0i32;
                while i < count {
                    if arr[i as usize] == target {
                        return i;
                    }
                    i += 1;
                }
            }
            -1
        }
        let arr = [4i32, 2, 0, 3, 1];
        assert_eq!(find(5, &arr, 4), 0);
        assert_eq!(find(5, &arr, 2), 1);
        assert_eq!(find(5, &arr, 1), 4);
        assert_eq!(find(5, &arr, 5), -1);
        assert_eq!(find(5, &arr, -1), -1);
        assert_eq!(find(0, &arr, -1), -1);
        assert_eq!(find(0, &arr, 0), -1);
        assert_eq!(find(3, &[2, 2, 0], 2), 0);
        assert_eq!(find(5, &[4, 2, 0, 3, 1, 5], 5), -1);
        assert_eq!(
            &R620GF_CODE[0][0x1E..0x24],
            &[0x8B, 0x80, 0xE0, 0x00, 0x00, 0x00]
        );
        assert_eq!(&R620GF_CODE[0][0x44..0x47], &[0xC1, 0xE0, 0x02]);
        assert_eq!(&R620GF_CODE[0][0x59..0x5E], &[0xB8, 0xFF, 0xFF, 0xFF, 0xFF]);
        assert_eq!(
            R620GF_DIRECT_CALLS[0],
            &[(0x10u8, 0x0048_7C50u32), (0x37u8, 0x0048_7C50u32)]
        );
    }

    #[test]
    fn r620gf_576e60_advances_cursor_and_drains_until_past_current() {
        assert_eq!(R620GF_576E60_MAX_OFF, 0x2C);
        assert_eq!(R620GF_576E60_CUR_OFF, 0x30);
        assert_eq!(R620GF_576E60_RESET_OFF, 0x34);
        assert_eq!(R620GF_576E60_LIST_OFF, 0x38);
        assert_eq!(R620GF_576E60_QUEUE_OFF, 0x54);
        assert_eq!(R620GF_576E60_CALLER_GLOBAL_VA, 0x005C_5790);
        assert_eq!(R620GF_576E60_CALLER_GLOBAL, 0x190);
        fn advance(cur: u32, max: u32, reset: &mut u32, scaled: u32) -> u32 {
            if scaled < max && scaled > cur {
                *reset = 0;
                scaled
            } else {
                cur
            }
        }
        let mut reset = 9u32;
        assert_eq!(advance(10, 20, &mut reset, 15), 15);
        assert_eq!(reset, 0);
        let mut reset = 9u32;
        assert_eq!(advance(10, 20, &mut reset, 10), 10);
        assert_eq!(reset, 9);
        assert_eq!(advance(10, 20, &mut reset, 20), 10);
        assert_eq!(reset, 9);
        assert_eq!(advance(10, 20, &mut reset, 21), 10);
        assert_eq!(reset, 9);
        assert_eq!(advance(10, 20, &mut reset, 9), 10);
        assert_eq!(reset, 9);
        assert_eq!(advance(0, 20, &mut reset, 0), 0);
        assert_eq!(reset, 9);
        fn drain(cur: u32, mut head: u32, next: &[u32], found: &[bool]) -> (u32, Vec<u32>) {
            let mut out = Vec::new();
            if head <= cur {
                loop {
                    if found[head as usize] {
                        out.push(head);
                    }
                    head = next[head as usize];
                    if head > cur {
                        break;
                    }
                }
            }
            (head, out)
        }
        let next = [1u32, 2, 3, 4, 6, 7, 8];
        let found = [false, false, true, true, true, false, false, false];
        assert_eq!(drain(5, 3, &next, &found), (6, vec![3, 4]));
        assert_eq!(drain(2, 2, &next, &found), (3, vec![2]));
        assert_eq!(drain(0, 1, &next, &found), (1, vec![]));
        assert_eq!(
            R620GF_DIRECT_CALLS[1],
            &[
                (0x0Fu8, 0x0057_6C00u32),
                (0x2Du8, 0x0056_E200u32),
                (0x40u8, 0x0056_E4D0u32),
                (0x4Du8, 0x0056_DF30u32),
                (0x54u8, 0x0056_E200u32),
            ]
        );
        assert_eq!(&R620GF_CODE[1][0x0C..0x0F], &[0x8B, 0x40, 0x30]);
        assert_eq!(&R620GF_CODE[1][0x14..0x17], &[0x3B, 0x47, 0x2C]);
        assert_eq!(&R620GF_CODE[1][0x19..0x1C], &[0x3B, 0x47, 0x30]);
        assert_eq!(
            &R620GF_CODE[1][0x1E..0x25],
            &[0xC7, 0x47, 0x34, 0x00, 0x00, 0x00, 0x00]
        );
        assert_eq!(&R620GF_CODE[1][0x28..0x2B], &[0x8D, 0x4F, 0x54]);
        assert_eq!(&R620GF_CODE[1][0x37..0x3A], &[0x8D, 0x5F, 0x38]);
    }

    #[test]
    fn r620gf_5182c0_runs_gate_and_optional_callback() {
        assert_eq!(R620GF_5182C0_GATE_VA, 0x0085_3690);
        assert_eq!(R620GF_5182C0_GATE_DUMP, [0; 7]);
        assert_eq!(R620GF_5182C0_FN_DUMP, [0; 3]);
        assert_eq!(R620GF_5182C0_CALLBACK_OFF, 0x54);
        fn resolve(r: &[u32; 3]) -> u32 {
            let mut v = r[0];
            if v == 0 {
                v = r[1];
            }
            if v == 0 {
                v = r[2];
            }
            v
        }
        assert_eq!(resolve(&[0, 0, 0]), 0);
        assert_eq!(resolve(&[0, 5, 9]), 5);
        assert_eq!(resolve(&[0, 0, 9]), 9);
        fn run(
            gate: &mut u32,
            obj: u32,
            cb: Option<&dyn Fn(u32, u32) -> u32>,
            called: &mut u32,
        ) -> u32 {
            let mut result = obj;
            if *gate != 0 {
                *gate = 0;
                if let Some(f) = cb {
                    *called += 1;
                    return f(obj, 0);
                }
            }
            result = obj;
            result
        }
        let mut gate = 0u32;
        let mut called = 0u32;
        assert_eq!(run(&mut gate, 0x1234, None, &mut called), 0x1234);
        assert_eq!(gate, 0);
        assert_eq!(called, 0);
        assert_eq!(
            run(&mut gate, 0x1234, Some(&|o, _| o + 1), &mut called),
            0x1234
        );
        assert_eq!(called, 0);
        gate = 1;
        assert_eq!(run(&mut gate, 0x1234, None, &mut called), 0x1234);
        assert_eq!(gate, 0);
        assert_eq!(called, 0);
        gate = 1;
        assert_eq!(
            run(&mut gate, 0x1234, Some(&|o, a2| o + a2 + 7), &mut called),
            0x123B
        );
        assert_eq!(called, 1);
        assert_eq!(gate, 0);
        assert_eq!(
            &R620GF_CODE[2][0x11..0x18],
            &[0x83, 0x3D, 0x90, 0x36, 0x85, 0x00, 0x00]
        );
        assert_eq!(
            &R620GF_CODE[2][0x1A..0x20],
            &[0xFF, 0x15, 0xC0, 0x5F, 0x82, 0x00]
        );
        assert_eq!(
            &R620GF_CODE[2][0x29..0x2F],
            &[0xFF, 0x15, 0x50, 0x60, 0x82, 0x00]
        );
        assert_eq!(
            &R620GF_CODE[2][0x38..0x3E],
            &[0xFF, 0x15, 0x54, 0x60, 0x82, 0x00]
        );
        assert_eq!(
            &R620GF_CODE[2][0x43..0x49],
            &[0x89, 0x3D, 0x90, 0x36, 0x85, 0x00]
        );
        assert_eq!(&R620GF_CODE[2][0x4C..0x50], &[0x83, 0x78, 0x54, 0x00]);
        assert_eq!(&R620GF_CODE[2][0x5A..0x5D], &[0xFF, 0x51, 0x54]);
    }

    #[test]
    fn r620gf_4185c0_tick_guard_and_signed_time_pair() {
        assert_eq!(R620GF_4185C0_A_VA, 0x0085_3B64);
        assert_eq!(R620GF_4185C0_B_VA, 0x0085_3B5C);
        assert_eq!(R620GF_4185C0_ADD, 1408);
        assert_eq!(R620GF_4185C0_COUNT_OFF, 1500);
        assert_eq!(R620GF_4185C0_TIME_A_VA, 0x0066_1A78);
        assert_eq!(R620GF_4185C0_TIME_B_VA, 0x005C_CA3C);
        assert_eq!(R620GF_4185C0_TIME_DUMP, [0, 0]);
        assert_eq!(R620GF_4185C0_A_DUMP[0], 0x200);
        assert_eq!(R620GF_4185C0_A_DUMP[5], 0);
        assert_eq!(R620GF_4185C0_B_DUMP[0], 0x22F);
        assert_eq!(R620GF_4185C0_B_DUMP[5], 0);
        assert_eq!(R620GF_4185C0_B_DUMP[6], 0x1D6);
        fn tick(a: i32, b: i32, remaining: &mut i32, hi: i32, lo: i32) -> bool {
            if a + 0x580 <= b && *remaining > 0 {
                *remaining -= 1;
                if *remaining == 0 && hi < lo {
                    return true;
                }
            }
            false
        }
        for i in 0..7 {
            let mut rem = 3;
            assert!((R620GF_4185C0_A_DUMP[i] as i32 + 0x580) > R620GF_4185C0_B_DUMP[i] as i32);
            assert!(!tick(
                R620GF_4185C0_A_DUMP[i] as i32,
                R620GF_4185C0_B_DUMP[i] as i32,
                &mut rem,
                5,
                10
            ));
            assert_eq!(rem, 3);
        }
        let mut rem = 2;
        assert!(!tick(0, 0x580, &mut rem, 5, 10));
        assert_eq!(rem, 1);
        assert!(tick(0, 0x580, &mut rem, 5, 10));
        assert_eq!(rem, 0);
        let mut rem = 1;
        assert!(!tick(0, 0x580, &mut rem, 10, 5));
        assert_eq!(rem, 0);
        let mut rem = 1;
        assert!(!tick(0, 0x580, &mut rem, 5, 5));
        assert_eq!(rem, 0);
        let mut rem = 0;
        assert!(!tick(0, 0x580, &mut rem, 5, 10));
        assert_eq!(rem, 0);
        let mut rem = 5;
        assert!(!tick(0, 0x57F, &mut rem, 5, 10));
        assert_eq!(rem, 5);
        assert!(!tick(1, 0x580, &mut rem, 5, 10));
        assert_eq!(rem, 5);
        assert_eq!(&R620GF_CODE[3][0x0A..0x0F], &[0xA1, 0x64, 0x3B, 0x85, 0x00]);
        assert_eq!(
            &R620GF_CODE[3][0x0F..0x15],
            &[0x8B, 0x15, 0x5C, 0x3B, 0x85, 0x00]
        );
        assert_eq!(&R620GF_CODE[3][0x15..0x1A], &[0x05, 0x80, 0x05, 0x00, 0x00]);
        assert_eq!(
            &R620GF_CODE[3][0x21..0x28],
            &[0x83, 0xB8, 0xDC, 0x05, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R620GF_CODE[3][0x2D..0x33],
            &[0xFF, 0x88, 0xDC, 0x05, 0x00, 0x00]
        );
        assert_eq!(
            &R620GF_CODE[3][0x3F..0x45],
            &[0x8B, 0x15, 0x78, 0x1A, 0x66, 0x00]
        );
        assert_eq!(
            &R620GF_CODE[3][0x45..0x4B],
            &[0x2B, 0x15, 0x3C, 0xCA, 0x5C, 0x00]
        );
        assert_eq!(&R620GF_CODE[3][0x50..0x52], &[0x39, 0xC2]);
        assert_eq!(&R620GF_CODE[3][0x54..0x59], &[0xB8, 0x01, 0x00, 0x00, 0x00]);
        assert_eq!(&R620GF_CODE[3][0x5E..0x60], &[0x31, 0xC0]);
        assert_eq!(R620GF_DIRECT_CALLS[3], &[(0x4Bu8, 0x0041_D850u32)]);
    }

    #[test]
    fn r620gf_49fe20_matches_shifted_bathurst_table() {
        assert_eq!(R620GF_49FE20_TOUPPER_FN, 0x0055_1620);
        assert_eq!(R620GF_49FE20_SHIFT, 9);
        assert_eq!(R620GF_49FE20_TABLE_VA, 0x005B_8560);
        assert_eq!(R620GF_49FE20_TABLE.len(), 9);
        assert_eq!(R620GF_49FE20_KEYS, b"BATHURST");
        assert_eq!(R620GF_49FE20_TABLE, b"KJ]Q^[\\]\0");
        for (k, t) in R620GF_49FE20_KEYS
            .iter()
            .zip(R620GF_49FE20_TABLE[..8].iter())
        {
            assert_eq!(k.to_ascii_uppercase() + 9, *t);
        }
        fn feed(ch: u8, state: &mut i32, table: &[u8]) -> i32 {
            let expected = ch.to_ascii_uppercase() as i32 + 9;
            let idx = *state as usize;
            if table[idx] as i32 == expected {
                *state += 1;
                if table[*state as usize] == 0 {
                    return 1;
                }
            } else {
                *state = 0;
            }
            0
        }
        let mut state = 0i32;
        for (i, k) in R620GF_49FE20_KEYS.iter().enumerate() {
            let r = feed(*k, &mut state, R620GF_49FE20_TABLE);
            if i < 7 {
                assert_eq!(r, 0);
                assert_eq!(state, i as i32 + 1);
            } else {
                assert_eq!(r, 1);
                assert_eq!(state, 8);
            }
        }
        let mut state = 0i32;
        for k in b"bathurst" {
            let _ = feed(*k, &mut state, R620GF_49FE20_TABLE);
        }
        assert_eq!(state, 8);
        let mut state = 2i32;
        assert_eq!(feed(b'X', &mut state, R620GF_49FE20_TABLE), 0);
        assert_eq!(state, 0);
        let mut state = 0i32;
        assert_eq!(feed(b'A', &mut state, R620GF_49FE20_TABLE), 0);
        assert_eq!(state, 0);
        assert_eq!(&R620GF_CODE[4][0x14..0x19], &[0xE8, 0xE7, 0x17, 0x0B, 0x00]);
        assert_eq!(&R620GF_CODE[4][0x19..0x1C], &[0x83, 0xC0, 0x09]);
        assert_eq!(&R620GF_CODE[4][0x31..0x34], &[0x3B, 0x45, 0xFC]);
        assert_eq!(
            &R620GF_CODE[4][0x39..0x3F],
            &[0xC7, 0x00, 0x00, 0x00, 0x00, 0x00]
        );
        assert_eq!(&R620GF_CODE[4][0x44..0x46], &[0xFF, 0x00]);
        assert_eq!(&R620GF_CODE[4][0x56..0x5B], &[0xB8, 0x01, 0x00, 0x00, 0x00]);
        assert_eq!(&R620GF_CODE[4][0x5D..0x5F], &[0x31, 0xC0]);
        assert_eq!(R620GF_DIRECT_CALLS[4], &[(0x14u8, 0x0055_1620u32)]);
    }

    #[test]
    fn r620gf_552230_classifies_only_five_bytes_as_one() {
        assert_eq!(R620GF_552230_ONE_BYTES, [1, 68, 86, 96, 121]);
        assert_eq!(R620GF_552230_DEFAULT, 4);
        fn classify_raw(v1: u8) -> i32 {
            let edx = 4i32;
            if v1 >= 0x50 {
                if v1 > 0x50 {
                    if v1 < 0x63 {
                        if v1 < 0x56 {
                            return edx;
                        }
                        if v1 <= 0x56 || v1 == 96 {
                            return 1;
                        }
                        return edx;
                    }
                    if v1 > 0x63 {
                        if v1 < 0x79 {
                            return edx;
                        }
                        if v1 <= 0x79 {
                            return 1;
                        }
                        if v1 != 122 {
                            return edx;
                        }
                    }
                }
                return edx;
            }
            if v1 < 3 {
                if v1 != 1 {
                    return edx;
                }
                return 1;
            }
            if v1 <= 3 {
                return edx;
            }
            if v1 < 0x40 {
                return edx;
            }
            if v1 <= 0x40 {
                return edx;
            }
            if v1 == 68 {
                return 1;
            }
            edx
        }
        let mut ones = 0;
        for v in 0u16..=255 {
            let expected = if R620GF_552230_ONE_BYTES.contains(&(v as u8)) {
                1
            } else {
                4
            };
            assert_eq!(classify_raw(v as u8), expected, "byte {v:#04x}");
            if expected == 1 {
                ones += 1;
            }
        }
        assert_eq!(ones, 5);
        assert_eq!(classify_raw(0x7A), 4);
        assert_eq!(classify_raw(0x80), 4);
        assert_eq!(classify_raw(0xFF), 4);
        assert_eq!(&R620GF_CODE[5][0x08..0x0D], &[0xBA, 0x04, 0x00, 0x00, 0x00]);
        assert_eq!(&R620GF_CODE[5][0x0D..0x10], &[0x83, 0xF8, 0x50]);
        assert_eq!(&R620GF_CODE[5][0x2C..0x2F], &[0x83, 0xF8, 0x56]);
        assert_eq!(&R620GF_CODE[5][0x33..0x36], &[0x83, 0xF8, 0x60]);
        assert_eq!(&R620GF_CODE[5][0x3E..0x41], &[0x83, 0xF8, 0x79]);
        assert_eq!(&R620GF_CODE[5][0x45..0x48], &[0x83, 0xF8, 0x7A]);
        assert_eq!(&R620GF_CODE[5][0x5C..0x5F], &[0x83, 0xF8, 0x44]);
    }

    #[test]
    fn r620gf_462900_sets_flag_bit_only_on_valid_result() {
        assert_eq!(R620GF_462900_STACK, 0x22BC);
        assert_eq!(R620GF_462900_V2_2_OFF, 8);
        assert_eq!(R620GF_462900_STACK - 0x7D8, R620GF_462900_ARG_OFF);
        assert_eq!(R620GF_462900_ARG_OFF, 0x1AE4);
        assert_eq!(R620GF_462900_A_VA, 0x007C_4B80);
        assert_eq!(R620GF_462900_B_VA, 0x007C_4CE0);
        assert_eq!(R620GF_462900_A_DUMP, [1, 0, 0, 0, 6, 0, 0, 1]);
        assert_eq!(R620GF_462900_B_DUMP, [1, 0, 0, 2, 0, 0, 0, 0]);
        fn step(flag: &mut u8, ret: i32, v2_2: i32, arg: u32) -> Option<u32> {
            *flag &= !1u8;
            if ret != 0 && v2_2 != -1 {
                *flag |= 1u8;
                Some(arg)
            } else {
                None
            }
        }
        let mut f = 0xFFu8;
        assert_eq!(step(&mut f, 0, 0, 0x1234), None);
        assert_eq!(f, 0xFE);
        assert_eq!(step(&mut f, 1, -1, 0x1234), None);
        assert_eq!(f, 0xFE);
        assert_eq!(step(&mut f, 1, 0, 0x1234), Some(0x1234));
        assert_eq!(f, 0xFF);
        let mut f = 0x01u8;
        assert_eq!(step(&mut f, 1, 5, 0x5678), Some(0x5678));
        assert_eq!(f, 0x01);
        let mut f = 0u8;
        assert_eq!(step(&mut f, -1, 0, 0x9ABC), Some(0x9ABC));
        assert_eq!(f, 1);
        assert_eq!(
            &R620GF_CODE[6][0x06..0x0C],
            &[0x81, 0xEC, 0xBC, 0x22, 0x00, 0x00]
        );
        assert_eq!(&R620GF_CODE[6][0x2C..0x30], &[0x80, 0x60, 0x08, 0xFE]);
        assert_eq!(
            &R620GF_CODE[6][0x36..0x3D],
            &[0x83, 0xBD, 0x4C, 0xDD, 0xFF, 0xFF, 0xFF]
        );
        assert_eq!(&R620GF_CODE[6][0x42..0x46], &[0x80, 0x48, 0x08, 0x01]);
        assert_eq!(
            &R620GF_CODE[6][0x46..0x4C],
            &[0x8B, 0x85, 0x28, 0xF8, 0xFF, 0xFF]
        );
        assert_eq!(
            R620GF_DIRECT_CALLS[6],
            &[(0x21u8, 0x0045_1060u32), (0x4Cu8, 0x0047_7220u32)]
        );
    }

    #[test]
    fn r620gf_465110_toggles_two_flags_and_calls_464c40() {
        assert_eq!(R620GF_465110_P0_VA, 0x005B_2778);
        assert_eq!(R620GF_465110_P1_VA, 0x005B_2740);
        assert_eq!(R620GF_465110_P2_VA, 0x005B_275C);
        assert_eq!(R620GF_465110_PTRS, [0x006C_109C, 0x006C_11B4, 0x006C_12CC]);
        assert_eq!(R620GF_465110_P0_D74, 0);
        assert_eq!(R620GF_465110_P0_W76, 0);
        assert_eq!(R620GF_465110_P1_D74, 0xFF38_79ED);
        assert_eq!(R620GF_465110_P1_W76, 0xFF38);
        assert_eq!(R620GF_465110_P2_D74, 0xFF38_79ED);
        assert_eq!(R620GF_465110_P2_W76, 0xFF38);
        assert_eq!(R620GF_465110_P1_B8, 0);
        assert_eq!(R620GF_465110_P2_B8, 0);
        assert_eq!((R620GF_465110_P0_D74 as i32) >> 16, 0);
        assert_eq!((R620GF_465110_P1_D74 as i32) >> 16, -200);
        assert_eq!((R620GF_465110_P2_D74 as i32) >> 16, -200);
        assert_eq!((-200i32) as u32, 0xFFFF_FF38);
        fn run(
            word76: u16,
            d74: u32,
            p1: &mut u8,
            p2: &mut u8,
            a1: u32,
            p2ptr: u32,
        ) -> (u32, Option<(u32, i32, i32)>) {
            let v5 = (d74 as i32) >> 16;
            *p1 |= 0x80u8;
            *p2 |= 0x80u8;
            let mut ret = a1;
            let mut call = None;
            if word76 != 0 {
                *p2 &= 0x7Fu8;
                if v5 == 0 {
                    ret = p2ptr;
                } else {
                    call = Some((p2ptr, v5 - 1, 1));
                }
            } else {
                *p1 &= 0x7Fu8;
            }
            (ret, call)
        }
        let mut p1 = 0u8;
        let mut p2 = 0u8;
        let r = run(0, 0, &mut p1, &mut p2, 0xDEAD_BEEF, 0x006C_12CC);
        assert_eq!(r, (0xDEAD_BEEF, None));
        assert_eq!(p1, 0);
        assert_eq!(p2, 0x80);
        let mut p1 = 0x10u8;
        let mut p2 = 0x01u8;
        let r = run(0, 0, &mut p1, &mut p2, 0x1111, 0x006C_12CC);
        assert_eq!(r, (0x1111, None));
        assert_eq!(p1, 0x10);
        assert_eq!(p2, 0x81);
        let mut p1 = 0u8;
        let mut p2 = 0u8;
        let r = run(1, 0, &mut p1, &mut p2, 0x1111, 0x006C_12CC);
        assert_eq!(r, (0x006C_12CC, None));
        assert_eq!(p1, 0x80);
        assert_eq!(p2, 0);
        let mut p1 = 0u8;
        let mut p2 = 0u8;
        let r = run(1, 0x0003_0000, &mut p1, &mut p2, 0x1111, 0x006C_12CC);
        assert_eq!(r, (0x1111, Some((0x006C_12CC, 2, 1))));
        assert_eq!(p1, 0x80);
        assert_eq!(p2, 0);
        let mut p1 = 0u8;
        let mut p2 = 0u8;
        let r = run(1, 0xFF38_79ED, &mut p1, &mut p2, 0x1111, 0x006C_12CC);
        assert_eq!(r, (0x1111, Some((0x006C_12CC, -201, 1))));
        assert_eq!(
            &R620GF_CODE[7][0x0C..0x12],
            &[0x8B, 0x0D, 0x78, 0x27, 0x5B, 0x00]
        );
        assert_eq!(&R620GF_CODE[7][0x12..0x15], &[0x8B, 0x41, 0x74]);
        assert_eq!(&R620GF_CODE[7][0x15..0x18], &[0xC1, 0xF8, 0x10]);
        assert_eq!(
            &R620GF_CODE[7][0x1B..0x21],
            &[0x8B, 0x15, 0x40, 0x27, 0x5B, 0x00]
        );
        assert_eq!(&R620GF_CODE[7][0x21..0x25], &[0x80, 0x4A, 0x08, 0x80]);
        assert_eq!(&R620GF_CODE[7][0x25..0x2A], &[0xA1, 0x5C, 0x27, 0x5B, 0x00]);
        assert_eq!(&R620GF_CODE[7][0x2A..0x2E], &[0x80, 0x48, 0x08, 0x80]);
        assert_eq!(&R620GF_CODE[7][0x2E..0x33], &[0x66, 0x83, 0x79, 0x76, 0x00]);
        assert_eq!(&R620GF_CODE[7][0x35..0x39], &[0x80, 0x62, 0x08, 0x7F]);
        assert_eq!(&R620GF_CODE[7][0x3B..0x3F], &[0x80, 0x60, 0x08, 0x7F]);
        assert_eq!(&R620GF_CODE[7][0x43..0x45], &[0x74, 0x1A]);
        assert_eq!(&R620GF_CODE[7][0x4E..0x53], &[0xE8, 0xDD, 0xFA, 0xFF, 0xFF]);
        assert_eq!(&R620GF_CODE[7][0x53..0x56], &[0x8B, 0x45, 0xF4]);
        assert_eq!(R620GF_DIRECT_CALLS[7], &[(0x4Eu8, 0x0046_4C40u32)]);
    }

    #[test]
    fn r620gf_4faa80_loads_library_or_formats_error() {
        assert_eq!(R620GF_4FAA80_FMT_VA, 0x0059_B7DE);
        assert_eq!(R620GF_4FAA80_FMT.len(), 27);
        assert_eq!(R620GF_4FAA80_FMT, b"Error %d on LoadLibrary %s\n");
        assert_eq!(R620GF_4FAA80_STACK, 0x20C);
        assert_eq!(R620GF_4FAA80_LOADLIB_IAT, 0x0058_F5D4);
        assert_eq!(R620GF_4FAA80_DEBUG_IAT, 0x0058_F5E8);
        assert!(R620GF_4FAA80_LOADLIB_DUMP.iter().all(|&v| v != 0));
        assert!(R620GF_4FAA80_DEBUG_DUMP.iter().all(|&v| v != 0));
        assert_eq!(R620GF_4FAA80_LOADLIB_DUMP[0], 0x675B_EB90);
        assert_eq!(R620GF_4FAA80_LOADLIB_DUMP[6], 0x7673_0E70);
        assert_eq!(R620GF_4FAA80_DEBUG_DUMP[0], 0x7619_9350);
        assert_eq!(R620GF_4FAA80_DEBUG_DUMP[6], 0x7672_9350);
        let msg = format!("Error {} on LoadLibrary {}\n", 0, "foo.dll");
        assert_eq!(msg, "Error 0 on LoadLibrary foo.dll\n");
        assert_eq!(msg.len(), 31);
        fn outcome(loaded: u32, a2: u32) -> (u32, Option<String>) {
            if loaded != 0 {
                (a2 + loaded, None)
            } else {
                (
                    0,
                    Some(format!("Error {} on LoadLibrary {}\n", 0, "missing.dll")),
                )
            }
        }
        assert_eq!(outcome(0x1000, 2), (0x1002, None));
        let (h, m) = outcome(0, 2);
        assert_eq!(h, 0);
        assert_eq!(m.unwrap(), "Error 0 on LoadLibrary missing.dll\n");
        assert_eq!(
            &R620GF_CODE[8][0x04..0x0A],
            &[0x81, 0xEC, 0x0C, 0x02, 0x00, 0x00]
        );
        assert_eq!(
            &R620GF_CODE[8][0x14..0x1B],
            &[0x2E, 0xFF, 0x15, 0xD4, 0xF5, 0x58, 0x00]
        );
        assert_eq!(&R620GF_CODE[8][0x2A..0x2F], &[0xE8, 0x61, 0xDB, 0xFF, 0xFF]);
        assert_eq!(&R620GF_CODE[8][0x3C..0x41], &[0x68, 0xDE, 0xB7, 0x59, 0x00]);
        assert_eq!(&R620GF_CODE[8][0x48..0x4D], &[0xE8, 0xB3, 0xB3, 0x04, 0x00]);
        assert_eq!(
            &R620GF_CODE[8][0x57..0x5E],
            &[0x2E, 0xFF, 0x15, 0xE8, 0xF5, 0x58, 0x00]
        );
        assert_eq!(
            R620GF_DIRECT_CALLS[8],
            &[(0x2Au8, 0x004F_8610u32), (0x48u8, 0x0054_5E80u32)]
        );
    }

    #[test]
    fn r620gf_512d00_resets_matching_slot_and_selects_mode_path() {
        assert_eq!(R620GF_512D00_INDEX_VA, 0x007C_4D24);
        assert_eq!(R620GF_512D00_INDEX, 0);
        assert_eq!(R620GF_512D00_TABLE_VA, 0x0066_1A88);
        assert_eq!(R620GF_512D00_FLAG_VA, 0x007C_4BE4);
        assert_eq!(R620GF_512D00_FLAG, 0);
        assert_eq!(R620GF_512D00_MODE_VA, 0x0082_90A0);
        assert_eq!(R620GF_512D00_MODE, 0);
        assert_eq!(R620GF_512D00_FIELD_OFF, 0x1EC);
        assert_eq!(R620GF_512D00_TABLE_NONZERO[0], 0x0066_1D98);
        assert_eq!(R620GF_512D00_TABLE_NONZERO[7], 0x0066_6964);
        assert_eq!(R620GF_512D00_TABLE_DIALOG, [0; 8]);
        assert_eq!(
            R620GF_512D00_TABLE_NONZERO[1] - R620GF_512D00_TABLE_NONZERO[0],
            0x0AD4
        );
        fn run(
            a1: u32,
            table: &[u32; 8],
            index: u32,
            flag: u32,
            mode: u32,
            field: u32,
        ) -> (bool, &'static str, u32) {
            let reset = a1 == table[index as usize] && flag == 0;
            let path = if mode > 1 { "fast" } else { "slow" };
            (reset, path, field)
        }
        assert_eq!(
            run(0x0066_1D98, &R620GF_512D00_TABLE_NONZERO, 0, 0, 0, 0x1234),
            (true, "slow", 0x1234)
        );
        assert_eq!(
            run(0x0066_1D98, &R620GF_512D00_TABLE_NONZERO, 0, 1, 0, 0x1234),
            (false, "slow", 0x1234)
        );
        assert_eq!(
            run(0x0066_286C, &R620GF_512D00_TABLE_NONZERO, 0, 0, 0, 0x1234),
            (false, "slow", 0x1234)
        );
        assert_eq!(
            run(0, &R620GF_512D00_TABLE_DIALOG, 0, 0, 0, 0x1234),
            (true, "slow", 0x1234)
        );
        assert_eq!(
            run(0, &R620GF_512D00_TABLE_DIALOG, 0, 1, 0, 0x1234),
            (false, "slow", 0x1234)
        );
        assert_eq!(
            run(0x0066_1D98, &R620GF_512D00_TABLE_NONZERO, 0, 0, 1, 7),
            (true, "slow", 7)
        );
        assert_eq!(
            run(0x0066_1D98, &R620GF_512D00_TABLE_NONZERO, 0, 0, 2, 7),
            (true, "fast", 7)
        );
        assert_eq!(
            run(
                0x0066_1D98,
                &R620GF_512D00_TABLE_NONZERO,
                0,
                0,
                0xFFFF_FFFF,
                7
            ),
            (true, "fast", 7)
        );
        assert_eq!(
            &R620GF_CODE[9][0x0B..0x11],
            &[0x8B, 0x15, 0x24, 0x4D, 0x7C, 0x00]
        );
        assert_eq!(
            &R620GF_CODE[9][0x14..0x1B],
            &[0x3B, 0x04, 0x95, 0x88, 0x1A, 0x66, 0x00]
        );
        assert_eq!(
            &R620GF_CODE[9][0x1D..0x24],
            &[0x83, 0x3D, 0xE4, 0x4B, 0x7C, 0x00, 0x00]
        );
        assert_eq!(
            &R620GF_CODE[9][0x2E..0x34],
            &[0x8B, 0x35, 0xA0, 0x90, 0x82, 0x00]
        );
        assert_eq!(&R620GF_CODE[9][0x38..0x3B], &[0x83, 0xFE, 0x01]);
        assert_eq!(
            &R620GF_CODE[9][0x40..0x46],
            &[0x8B, 0x80, 0xEC, 0x01, 0x00, 0x00]
        );
        assert_eq!(
            &R620GF_CODE[9][0x55..0x5B],
            &[0x8B, 0x80, 0xEC, 0x01, 0x00, 0x00]
        );
        assert_eq!(
            R620GF_DIRECT_CALLS[9],
            &[
                (0x29u8, 0x004C_6850u32),
                (0x46u8, 0x0051_2D70u32),
                (0x4Bu8, 0x0051_33E0u32),
                (0x5Bu8, 0x0051_1FA0u32),
            ]
        );
    }

    #[test]
    fn r620gf_52a400_clears_ten_stride_232_slots() {
        assert_eq!(R620GF_52A400_DWORD_BASE, 0x0089_81C4);
        assert_eq!(R620GF_52A400_BYTE_BASE, 0x0089_81C8);
        assert_eq!(R620GF_52A400_BYTE_BASE - R620GF_52A400_DWORD_BASE, 4);
        assert_eq!(R620GF_52A400_COUNT, 10);
        assert_eq!(R620GF_52A400_STRIDE, 232);
        assert_eq!(R620GF_52A400_STRIDE, 58 * 4);
        assert_eq!(R620GF_52A400_STRIDE * 9, 2088);
        assert_eq!(
            R620GF_52A400_DWORD_BASE + R620GF_52A400_STRIDE * 10,
            0x0089_8AD4
        );
        assert_eq!(R620GF_52A400_DWORD_DUMP, [0; 10]);
        assert_eq!(R620GF_52A400_BYTE_DUMP, [84, 84, 84, 0, 0, 0, 0, 0, 0, 0]);
        let mut mem = vec![0xAAu8; 232 * 10];
        for i in 0..10usize {
            mem[232 * i..232 * i + 4].copy_from_slice(&0x1122_3344u32.to_le_bytes());
            mem[232 * i + 4] = R620GF_52A400_BYTE_DUMP[i];
        }
        for i in 0..10usize {
            mem[232 * i..232 * i + 4].copy_from_slice(&0u32.to_le_bytes());
            mem[232 * i + 4] = 0;
        }
        for i in 0..10usize {
            assert_eq!(&mem[232 * i..232 * i + 4], &[0, 0, 0, 0]);
            assert_eq!(mem[232 * i + 4], 0);
            assert_eq!(mem[232 * i + 5], 0xAA);
        }
        assert_eq!(&R620GF_CODE[10][0x18..0x1C], &[0x83, 0x7D, 0xF8, 0x0A]);
        assert_eq!(
            &R620GF_CODE[10][0x21..0x28],
            &[0x8D, 0x04, 0xD5, 0x00, 0x00, 0x00, 0x00]
        );
        assert_eq!(&R620GF_CODE[10][0x2A..0x2D], &[0xC1, 0xE0, 0x02]);
        assert_eq!(
            &R620GF_CODE[10][0x31..0x38],
            &[0x89, 0x34, 0xC5, 0xC4, 0x81, 0x89, 0x00]
        );
        assert_eq!(
            &R620GF_CODE[10][0x4B..0x52],
            &[0x88, 0x14, 0xC5, 0xC8, 0x81, 0x89, 0x00]
        );
    }

    #[test]
    fn r620gf_5303c0_scans_grid_for_1984_or_2016() {
        assert_eq!(R620GF_5303C0_WORD_A, 1984);
        assert_eq!(R620GF_5303C0_WORD_A, 0x7C0);
        assert_eq!(R620GF_5303C0_WORD_B, 2016);
        assert_eq!(R620GF_5303C0_WORD_B, 0x7E0);
        assert_eq!(R620GF_5303C0_CALLER_EA, 0x0053_2BA8);
        fn scan(words: &[u16], rows: usize, cols: usize) -> bool {
            for r in 0..rows {
                for c in 0..cols {
                    let w = words[r * cols + c];
                    if w == 1984 || w == 2016 {
                        return true;
                    }
                }
            }
            false
        }
        let mut grid = [0u16; 12];
        assert!(!scan(&grid, 3, 4));
        grid[11] = 2016;
        assert!(scan(&grid, 3, 4));
        grid[11] = 0;
        grid[0] = 1984;
        assert!(scan(&grid, 3, 4));
        grid[0] = 0;
        grid[5] = 1984;
        assert!(scan(&grid, 3, 4));
        assert!(!scan(&grid, 0, 4));
        assert!(!scan(&grid, 3, 0));
        grid[5] = 0;
        grid[11] = 1984;
        assert!(!scan(&grid, 2, 4));
        assert!(!scan(&grid, 3, 3));
        assert_eq!(&R620GF_CODE[11][0x35..0x39], &[0x83, 0x45, 0xEC, 0x02]);
        assert_eq!(
            &R620GF_CODE[11][0x44..0x49],
            &[0x66, 0x81, 0x38, 0xC0, 0x07]
        );
        assert_eq!(
            &R620GF_CODE[11][0x4E..0x53],
            &[0x66, 0x81, 0x38, 0xE0, 0x07]
        );
        assert_eq!(
            &R620GF_CODE[11][0x55..0x5A],
            &[0xB8, 0x01, 0x00, 0x00, 0x00]
        );
        assert_eq!(&R620GF_CODE[11][0x5F..0x61], &[0x31, 0xC0]);
    }

    #[test]
    fn r620gf_558030_checks_big_endian_0001_and_08be_ffff() {
        assert_eq!(R620GF_558030_MAGIC, 1);
        assert_eq!(R620GF_558030_ID_A, 2238);
        assert_eq!(R620GF_558030_ID_A, 0x08BE);
        assert_eq!(R620GF_558030_ID_B, 0xFFFF);
        assert_eq!(R620GF_558030_PATTERN, [0x00, 0x01, 0x08, 0xBE]);
        assert_eq!(R620GF_558030_PATTERN_TAIL, [0xC9, 0x32, 0xFD, 0x9E]);
        assert_eq!(R620GF_558030_HITS[0], 0x05D7_AA11);
        assert_eq!(R620GF_558030_HITS[4], 0x033E_AA11);
        assert_eq!(R620GF_558030_HITS[5], 0);
        assert_eq!(R620GF_558030_HITS[6], 0x0336_AA11);
        assert_eq!(u16::from_be_bytes([0x00, 0x01]), 1);
        assert_eq!(u16::from_be_bytes([0x08, 0xBE]), 2238);
        fn check(b: &[u8; 4]) -> bool {
            let v1 = u16::from_be_bytes([b[0], b[1]]);
            let v2 = u16::from_be_bytes([b[2], b[3]]);
            let v1 = if v1 == 1 { 1u16 } else { 0 };
            let v3 = v2 == 0x08BE || v2 == 0xFFFF;
            v1 != 0 && v3
        }
        assert!(check(&R620GF_558030_PATTERN));
        assert!(check(&[0x00, 0x01, 0xFF, 0xFF]));
        assert!(!check(&[0x00, 0x00, 0x08, 0xBE]));
        assert!(!check(&[0x00, 0x02, 0x08, 0xBE]));
        assert!(!check(&[0x00, 0x01, 0x08, 0xBF]));
        assert!(!check(&[0x01, 0x00, 0x08, 0xBE]));
        assert!(!check(&[0x00, 0x01, 0x00, 0x00]));
        assert!(!check(&[0x00, 0x01, 0x0B, 0x8E]));
        assert_eq!(&R620GF_CODE[12][0x0B..0x0D], &[0x0F, 0xC8]);
        assert_eq!(&R620GF_CODE[12][0x16..0x18], &[0xD3, 0xE8]);
        assert_eq!(&R620GF_CODE[12][0x31..0x34], &[0x83, 0xFA, 0x01]);
        assert_eq!(
            &R620GF_CODE[12][0x36..0x3B],
            &[0x3D, 0xBE, 0x08, 0x00, 0x00]
        );
        assert_eq!(
            &R620GF_CODE[12][0x56..0x5B],
            &[0x3D, 0xFF, 0xFF, 0x00, 0x00]
        );
        assert_eq!(
            &R620GF_CODE[12][0x3D..0x42],
            &[0xB8, 0x01, 0x00, 0x00, 0x00]
        );
        assert_eq!(&R620GF_CODE[12][0x61..0x63], &[0x31, 0xC0]);
    }

    #[test]
    fn r620gf_45ed90_writes_ten_layout_words() {
        assert_eq!(
            R620GF_45ED90_WRITE_OFFSETS,
            [0x0C, 0x0E, 0x64, 0x66, 0x6A, 0x6C, 0x70, 0x6E, 0x72, 0x74]
        );
        assert_eq!(
            R620GF_45ED90_WRITE_VALUES,
            [200, 64, 440, 380, 200, 64, 207, 415, 29, 29]
        );
        assert_eq!(
            R620GF_45ED90_SLOT_OFFSETS,
            [0x0C, 0x0E, 0x64, 0x66, 0x6A, 0x6C, 0x6E, 0x70, 0x72, 0x74]
        );
        assert_eq!(
            R620GF_45ED90_SLOT_VALUES,
            [200, 64, 440, 380, 200, 64, 415, 207, 29, 29]
        );
        let mut obj = [0xAAAAu16; 64];
        for i in 0..10 {
            let off = (R620GF_45ED90_WRITE_OFFSETS[i] / 2) as usize;
            obj[off] = R620GF_45ED90_WRITE_VALUES[i];
        }
        for i in 0..10 {
            let off = (R620GF_45ED90_SLOT_OFFSETS[i] / 2) as usize;
            assert_eq!(obj[off], R620GF_45ED90_SLOT_VALUES[i]);
        }
        assert_eq!(obj[52], 0xAAAA);
        assert_eq!(obj[0], 0xAAAA);
        assert_eq!(obj[63], 0xAAAA);
        assert_eq!(R620GF_45ED90_SLOT_VALUES[6], 415);
        assert_eq!(R620GF_45ED90_SLOT_VALUES[7], 207);
        assert_eq!(
            &R620GF_CODE[13][0x0C..0x12],
            &[0x66, 0xC7, 0x40, 0x0C, 0xC8, 0x00]
        );
        assert_eq!(
            &R620GF_CODE[13][0x15..0x1B],
            &[0x66, 0xC7, 0x40, 0x0E, 0x40, 0x00]
        );
        assert_eq!(
            &R620GF_CODE[13][0x1E..0x24],
            &[0x66, 0xC7, 0x40, 0x64, 0xB8, 0x01]
        );
        assert_eq!(
            &R620GF_CODE[13][0x27..0x2D],
            &[0x66, 0xC7, 0x40, 0x66, 0x7C, 0x01]
        );
        assert_eq!(
            &R620GF_CODE[13][0x42..0x48],
            &[0x66, 0xC7, 0x40, 0x70, 0xCF, 0x00]
        );
        assert_eq!(
            &R620GF_CODE[13][0x4B..0x51],
            &[0x66, 0xC7, 0x40, 0x6E, 0x9F, 0x01]
        );
        assert_eq!(
            &R620GF_CODE[13][0x5D..0x63],
            &[0x66, 0xC7, 0x40, 0x74, 0x1D, 0x00]
        );
    }
}
