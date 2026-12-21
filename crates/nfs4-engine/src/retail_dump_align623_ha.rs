//! Round 623 Batch HA -- dump-numeric alignment of 14 functions (165-167 B).
//!
//! Evidence: every code byte, direct `call rel32` target and immediate below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! 13 of the 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! `sub_544A40` is identical in 7/7 except bytes +0x7A..+0x7B, which are the
//! high two bytes of the rel32 of a runtime-patched call at +0x77 (the target
//! moves: pairfinal 0x02A70000, gstatecheck 0x06D90000, ...). Zeroing those two
//! bytes yields one hash over all 7 dumps (see R623HA_544A40_MASKED_SHA256).
//! The dump globals/tables quoted in the tests were read through the same kit.

#![allow(dead_code)]

pub const R623HA_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R623HA_NAMES: [&str; 14] = [
    "main_",
    "sub_544A40",
    "sub_414590",
    "sub_4410C0",
    "sub_453E60",
    "sub_49BD90",
    "sub_5226D0",
    "sub_5336C0",
    "sub_534BA0",
    "sub_57CA4C",
    "sub_489C70",
    "sub_4E6E00",
    "sub_4EB050",
    "sub_4EB100",
];

pub const R623HA_EAS: [u32; 14] = [
    0x004F7DE0, 0x00544A40, 0x00414590, 0x004410C0, 0x00453E60, 0x0049BD90, 0x005226D0, 0x005336C0,
    0x00534BA0, 0x0057CA4C, 0x00489C70, 0x004E6E00, 0x004EB050, 0x004EB100,
];

pub const R623HA_SIZES: [u16; 14] = [
    165, 165, 166, 166, 166, 166, 166, 166, 166, 166, 167, 167, 167, 167,
];

pub const R623HA_CODE_SHA256: [&str; 14] = [
    "b0bb4e6ebef672606b9ccd45ae7d8bc6371ce48d617037bb821799f3ea641544",
    "6b4da8680797050f7b3dddeea8e51bd42f349c3bbaae248d2174a5265ce2d03a",
    "09f89330de39d3d45a7822cb90d24119bafd189333ad0c11bd4ebaf3f703a01d",
    "56d61d28a4ebc96c7b40ff6d34925241df059b3061d964952a9a357c87e49b4c",
    "087a478f8f0a3d99f87d31d608997bbaa03102293676c8663fc881e2e8215d6e",
    "52e7610c6403f069ff8e97dec2b5bf552883618aa921818013cf1429f09f6d36",
    "cb4ef7512e58d895393e9d823b094786f74d73ee815a6a569079ab052b472c74",
    "3f9266ead58dfefd2f4c8b14c90242c2f9e5cd67945c4e25a0c2eb07681ac355",
    "16b25cc7c6f9812c18dc3b054992b2255686d237d18a32c09f8b4eeafcdca278",
    "0060e62ba602c9a3e8d7c41f50fba69ae742c30ed1a5fa2375dda42949e387be",
    "4da9419ff8c4c92f6d208be504229672cb66c5c1c1b3ac23853134b50e139435",
    "6079db976935a8718968d618ae5ee73a9ef1dce92b38f7768d56f441d89552ea",
    "23389becdd090f80c0fb0aa6848d5cc05a8080194989da0ba080557e400f00c4",
    "7ce96cc7481fcaaf1f2cd2bc13b1fc2a0e37aa0b3c4a131d039856b245a54996",
];

pub const R623HA_CODE_FNV64: [u64; 14] = [
    0x5C42A267B381E946,
    0xD3645A269C4D5721,
    0xF1C9BC366015EBB0,
    0x0A95888AD1E1AA0E,
    0x176E19BBAA84A6D2,
    0x84F879CED91654C0,
    0x6B11B601129A4F23,
    0xA814DC06563FF510,
    0xDEFC9D9FE4BF8882,
    0xD8664DE94EE0FFFB,
    0xE47CA98BF886E7DC,
    0x550B2213E204766D,
    0xEB290127CDF82EE8,
    0xB3DB64B6C62C639F,
];

pub const R623HA_CODE: [&[u8]; 14] = [
    &[
        0x53, 0x51, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x38, 0x89, 0x45, 0xF4, 0x89, 0x55,
        0xF0, 0x8D, 0x45, 0xE0, 0xBA, 0x24, 0x98, 0x55, 0x00, 0xB9, 0x00, 0xB7, 0x5A, 0x00, 0x64,
        0xFF, 0x35, 0x00, 0x00, 0x00, 0x00, 0x8F, 0x00, 0x64, 0xA3, 0x00, 0x00, 0x00, 0x00, 0x31,
        0xDB, 0x89, 0x55, 0xE4, 0x89, 0x4D, 0xE8, 0x89, 0x5D, 0xEC, 0xE8, 0x1C, 0xFC, 0xFF, 0xFF,
        0x85, 0xC0, 0x74, 0x0C, 0xB8, 0xBC, 0xA5, 0x59, 0x00, 0xE8, 0xD6, 0x01, 0x00, 0x00, 0xEB,
        0x46, 0xE8, 0xEF, 0xFB, 0xFF, 0xFF, 0xB8, 0xA0, 0x82, 0x4F, 0x00, 0xBA, 0x1F, 0x00, 0x00,
        0x00, 0xE8, 0xF0, 0x19, 0x06, 0x00, 0xE8, 0x53, 0xEB, 0x06, 0x00, 0xE8, 0xAE, 0xC9, 0x00,
        0x00, 0x8B, 0x55, 0xF0, 0x8B, 0x45, 0xF4, 0xE8, 0xC3, 0x04, 0x00, 0x00, 0x85, 0xC0, 0x74,
        0x19, 0xE8, 0x02, 0xFC, 0xFF, 0xFF, 0xB8, 0x40, 0x80, 0x4F, 0x00, 0xE8, 0xE8, 0xBA, 0xF5,
        0xFF, 0xB8, 0x56, 0x45, 0x5C, 0x00, 0xE8, 0xEE, 0x56, 0x05, 0x00, 0x8B, 0x45, 0xE0, 0x64,
        0xA3, 0x00, 0x00, 0x00, 0x00, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x24, 0x89, 0xF2, 0x89, 0x45, 0xFC, 0xE8, 0xAE,
        0xC0, 0xFC, 0xFF, 0x8B, 0x45, 0xFC, 0x83, 0x38, 0x00, 0x75, 0x09, 0x83, 0x3D, 0xCC, 0x1B,
        0x8B, 0x00, 0x00, 0x75, 0x10, 0x8D, 0x75, 0xDC, 0x8D, 0x7D, 0xF4, 0xE8, 0x92, 0xC1, 0xFC,
        0xFF, 0x8D, 0x75, 0xDC, 0xEB, 0x57, 0x83, 0x3D, 0x44, 0x3D, 0x7C, 0x00, 0x02, 0x75, 0x1F,
        0x8D, 0x75, 0xEC, 0x8D, 0x7D, 0xF4, 0xE8, 0x79, 0xC1, 0xFC, 0xFF, 0x8D, 0x75, 0xEC, 0xA5,
        0xA5, 0x8D, 0x75, 0xF4, 0x89, 0xD7, 0xA5, 0xA5, 0x89, 0xD0, 0x89, 0xEC, 0x5D, 0x5F, 0x5A,
        0xC3, 0x8B, 0x45, 0xFC, 0xE8, 0x8D, 0x54, 0xFF, 0xFF, 0xA1, 0xCC, 0x1B, 0x8B, 0x00, 0x83,
        0xF8, 0x01, 0x72, 0x07, 0x76, 0x2C, 0x83, 0xF8, 0x02, 0x74, 0x27, 0x8B, 0x45, 0xFC, 0xE8,
        0x44, 0xB5, 0x52, 0x02, 0x8D, 0x75, 0xE4, 0x8D, 0x7D, 0xF4, 0xE8, 0x39, 0xC1, 0xFC, 0xFF,
        0x8D, 0x75, 0xE4, 0xA5, 0xA5, 0x8D, 0x75, 0xF4, 0x89, 0xD7, 0xA5, 0xA5, 0x89, 0xD0, 0x89,
        0xEC, 0x5D, 0x5F, 0x5A, 0xC3, 0x8B, 0x45, 0xFC, 0xE8, 0x5D, 0xEB, 0xFF, 0xFF, 0xEB, 0xCF,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x31, 0xD2, 0x89, 0x55,
        0xF8, 0xEB, 0x06, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x08, 0x7D, 0x0F,
        0x8B, 0x45, 0xF8, 0x66, 0xC7, 0x04, 0x85, 0x00, 0xCE, 0x5C, 0x00, 0xFF, 0xFF, 0xEB, 0xE5,
        0xBE, 0x01, 0x00, 0x00, 0x00, 0x31, 0xFF, 0x89, 0x35, 0x20, 0xCE, 0x5A, 0x00, 0xE8, 0xE1,
        0x0B, 0x11, 0x00, 0x89, 0x7D, 0xF8, 0xEB, 0x06, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x8B,
        0x45, 0xF8, 0x3B, 0x05, 0x7C, 0x1A, 0x66, 0x00, 0x7D, 0x48, 0x8B, 0x45, 0xF8, 0x8B, 0x04,
        0x85, 0x48, 0x1C, 0x66, 0x00, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xF6, 0x80, 0xF8, 0x01,
        0x00, 0x00, 0x04, 0x75, 0xD6, 0x8B, 0x45, 0xF8, 0x8B, 0x0C, 0x85, 0xD8, 0xCD, 0x5C, 0x00,
        0x51, 0xB8, 0x39, 0x07, 0x00, 0x00, 0xE8, 0x6D, 0xBA, 0x11, 0x00, 0x50, 0x8B, 0x45, 0xFC,
        0x68, 0xA0, 0x1D, 0x59, 0x00, 0x8B, 0x98, 0x18, 0x02, 0x00, 0x00, 0x53, 0xE8, 0x58, 0x18,
        0x13, 0x00, 0x83, 0xC4, 0x10, 0xEB, 0xA7, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0x5B,
        0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x89, 0x45,
        0xF8, 0x8B, 0x45, 0xF8, 0x83, 0xB8, 0x6C, 0x01, 0x00, 0x00, 0x00, 0x0F, 0x84, 0x81, 0x00,
        0x00, 0x00, 0x8B, 0x45, 0xF8, 0x83, 0xB8, 0x70, 0x01, 0x00, 0x00, 0x00, 0x74, 0x75, 0x8B,
        0x45, 0xF8, 0x81, 0xB8, 0x64, 0x01, 0x00, 0x00, 0x00, 0x00, 0x80, 0x3F, 0x7E, 0x3A, 0x8B,
        0x45, 0xF8, 0x8B, 0x90, 0x70, 0x01, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x0C, 0xE8,
        0x81, 0xCA, 0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0x8B, 0x50, 0x0C, 0x8B, 0x45, 0xF8, 0x8B, 0x80,
        0x70, 0x01, 0x00, 0x00, 0xE8, 0xBD, 0x03, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0xC7, 0x80, 0x64,
        0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3, 0x8B, 0x45, 0xFC,
        0x8B, 0x50, 0x0C, 0x8B, 0x45, 0xF8, 0x8B, 0x80, 0x70, 0x01, 0x00, 0x00, 0xE8, 0x97, 0x03,
        0x00, 0x00, 0x8B, 0x45, 0xF8, 0xD9, 0x80, 0x68, 0x01, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0xD8,
        0x80, 0x64, 0x01, 0x00, 0x00, 0xD9, 0x98, 0x64, 0x01, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A,
        0xC3,
    ],
    &[
        0x51, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0xC7, 0x45, 0xFC, 0x00, 0x00, 0x80, 0x3F,
        0x8B, 0x45, 0x10, 0xA3, 0x68, 0x0F, 0x68, 0x00, 0x8B, 0x45, 0x18, 0xA3, 0x6C, 0x0F, 0x68,
        0x00, 0x8B, 0x45, 0x14, 0xA3, 0x70, 0x0F, 0x68, 0x00, 0x8B, 0x45, 0x1C, 0xA3, 0x74, 0x0F,
        0x68, 0x00, 0x8B, 0x45, 0x24, 0xA3, 0x88, 0x0F, 0x68, 0x00, 0x8B, 0x45, 0x20, 0xA3, 0x8C,
        0x0F, 0x68, 0x00, 0x8B, 0x45, 0x10, 0xA3, 0x78, 0x0F, 0x68, 0x00, 0x8B, 0x45, 0x18, 0xA3,
        0x7C, 0x0F, 0x68, 0x00, 0x8B, 0x45, 0x14, 0xA3, 0x80, 0x0F, 0x68, 0x00, 0x8B, 0x45, 0x1C,
        0xA3, 0x84, 0x0F, 0x68, 0x00, 0x8B, 0x45, 0xFC, 0xA3, 0xA0, 0x0F, 0x68, 0x00, 0xA1, 0x88,
        0x0F, 0x68, 0x00, 0xA3, 0x90, 0x0F, 0x68, 0x00, 0xA1, 0x8C, 0x0F, 0x68, 0x00, 0x31, 0xC9,
        0xA3, 0x94, 0x0F, 0x68, 0x00, 0x89, 0x4D, 0xF8, 0xEB, 0x06, 0x8B, 0x45, 0xF8, 0xFF, 0x45,
        0xF8, 0x83, 0x7D, 0xF8, 0x46, 0x7D, 0x10, 0x8B, 0x45, 0xF8, 0xC1, 0xE0, 0x05, 0x31, 0xFF,
        0x89, 0xB8, 0xB4, 0xFD, 0x67, 0x00, 0xEB, 0xE4, 0x89, 0xEC, 0x5D, 0x5F, 0x59, 0xC2, 0x18,
        0x00,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x89, 0x45, 0xEC, 0xA1, 0xE4,
        0x4C, 0x7C, 0x00, 0xA3, 0x0C, 0xB4, 0x72, 0x00, 0xA1, 0xEC, 0x4C, 0x7C, 0x00, 0xE8, 0xCF,
        0x08, 0x09, 0x00, 0x98, 0xA3, 0x10, 0xB4, 0x72, 0x00, 0x89, 0xC2, 0xA1, 0x0C, 0xB4, 0x72,
        0x00, 0xE8, 0x4D, 0xEC, 0xFF, 0xFF, 0x89, 0x45, 0xF8, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xE8,
        0x70, 0xEB, 0xFF, 0xFF, 0x31, 0xDB, 0x31, 0xD2, 0xB8, 0x02, 0x00, 0x00, 0x00, 0x8B, 0x4D,
        0xEC, 0xFF, 0x51, 0x74, 0x89, 0x45, 0xF4, 0x31, 0xD2, 0x89, 0x55, 0xF0, 0xEB, 0x06, 0x8B,
        0x45, 0xF0, 0xFF, 0x45, 0xF0, 0x8B, 0x45, 0xF0, 0x3B, 0x45, 0xF8, 0x7D, 0x37, 0x8B, 0x45,
        0xF0, 0xE8, 0x51, 0xEC, 0xFF, 0xFF, 0x89, 0x45, 0xFC, 0x8B, 0x75, 0xFC, 0x85, 0xF6, 0x74,
        0x25, 0x8B, 0x45, 0xFC, 0xF6, 0x80, 0x20, 0x03, 0x00, 0x00, 0x01, 0x74, 0xD4, 0x8B, 0x45,
        0xF0, 0x3B, 0x45, 0xF4, 0x7C, 0xCC, 0x8B, 0x45, 0xF0, 0x2B, 0x45, 0xF4, 0x8B, 0x55, 0xEC,
        0x40, 0x66, 0x89, 0x82, 0xE8, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5E, 0x5A, 0x59, 0x5B,
        0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x14, 0x01, 0x00, 0x00, 0x89, 0x45, 0xF0, 0x31, 0xD2,
        0x89, 0x55, 0xFC, 0xEB, 0x06, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x3B,
        0x05, 0x88, 0xFA, 0x86, 0x00, 0x7D, 0x34, 0x8B, 0x45, 0xFC, 0x8B, 0x04, 0x85, 0x60, 0xFA,
        0x86, 0x00, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x83, 0xB8, 0x00, 0x03, 0x00, 0x00, 0x00,
        0x74, 0xD6, 0x8B, 0x45, 0xF8, 0x8B, 0x80, 0xE0, 0x01, 0x00, 0x00, 0x3B, 0x45, 0xF0, 0x74,
        0x02, 0xEB, 0xC6, 0x8B, 0x45, 0xF8, 0x8B, 0x80, 0xE8, 0x01, 0x00, 0x00, 0xEB, 0x42, 0x8B,
        0x45, 0xF0, 0xC1, 0xE0, 0x02, 0x89, 0xC2, 0xC1, 0xE0, 0x03, 0x29, 0xD0, 0x05, 0x74, 0xF2,
        0x5B, 0x00, 0x50, 0xB8, 0x03, 0x00, 0x00, 0x00, 0xE8, 0x8A, 0xA2, 0xFD, 0xFF, 0x50, 0x68,
        0x4F, 0xED, 0x59, 0x00, 0x8D, 0x85, 0xEC, 0xFE, 0xFF, 0xFF, 0x50, 0xE8, 0x28, 0x37, 0x02,
        0x00, 0x83, 0xC4, 0x10, 0xBA, 0x10, 0x00, 0x00, 0x00, 0x8D, 0x85, 0xEC, 0xFE, 0xFF, 0xFF,
        0xE8, 0xD5, 0x5D, 0x02, 0x00, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xF4, 0x89, 0xEC, 0x5D, 0x5A,
        0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x8B, 0x45, 0xF4,
        0x3B, 0x45, 0xF8, 0x7E, 0x05, 0x8B, 0x45, 0xF8, 0xEB, 0x03, 0x8B, 0x45, 0xF4, 0x89, 0x45,
        0xFC, 0x81, 0x7D, 0xFC, 0x00, 0x01, 0x00, 0x00, 0x7C, 0x09, 0xB8, 0x00, 0x01, 0x00, 0x00,
        0x89, 0xEC, 0x5D, 0xC3, 0x81, 0x7D, 0xFC, 0x80, 0x00, 0x00, 0x00, 0x7C, 0x09, 0xB8, 0x80,
        0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3, 0x83, 0x7D, 0xFC, 0x40, 0x7C, 0x09, 0xB8, 0x40,
        0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3, 0x83, 0x7D, 0xFC, 0x20, 0x7C, 0x09, 0xB8, 0x20,
        0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3, 0x83, 0x7D, 0xFC, 0x10, 0x7C, 0x09, 0xB8, 0x10,
        0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3, 0x83, 0x7D, 0xFC, 0x08, 0x7C, 0x09, 0xB8, 0x08,
        0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3, 0x83, 0x7D, 0xFC, 0x04, 0x7C, 0x09, 0xB8, 0x04,
        0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3, 0x83, 0x7D, 0xFC, 0x02, 0x7C, 0x09, 0xB8, 0x02,
        0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D,
        0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x24, 0x89, 0x45, 0xDC, 0x89, 0x55, 0xE0, 0x89, 0x5D, 0xE4,
        0x89, 0x4D, 0xE8, 0x8B, 0x45, 0xDC, 0x83, 0xC0, 0x10, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xDC,
        0x8B, 0x40, 0x04, 0xC1, 0xF8, 0x10, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xDC, 0x8B, 0x40, 0x02,
        0xC1, 0xF8, 0x10, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0x08, 0x89, 0x45, 0xF0, 0xEB, 0x06, 0x8B,
        0x45, 0xF0, 0xFF, 0x45, 0xF0, 0x8B, 0x45, 0x08, 0x03, 0x45, 0xE4, 0x3B, 0x45, 0xF0, 0x7E,
        0x54, 0x8B, 0x45, 0xE8, 0x89, 0x45, 0xEC, 0xEB, 0x2F, 0x8B, 0x45, 0xF0, 0x0F, 0xAF, 0x45,
        0xFC, 0x03, 0x45, 0xEC, 0x01, 0xC0, 0x03, 0x45, 0xF4, 0x66, 0x8B, 0x10, 0x8B, 0x45, 0xE0,
        0x66, 0x89, 0x10, 0xEB, 0x08, 0x8B, 0x45, 0xE0, 0x66, 0xC7, 0x00, 0x00, 0x00, 0x8B, 0x45,
        0xE0, 0x83, 0x45, 0xE0, 0x02, 0x8B, 0x45, 0xEC, 0xFF, 0x45, 0xEC, 0x8B, 0x45, 0xE8, 0x03,
        0x45, 0xE4, 0x3B, 0x45, 0xEC, 0x7E, 0xAD, 0x8B, 0x45, 0xEC, 0x3B, 0x45, 0xFC, 0x7D, 0xD8,
        0x8B, 0x45, 0xF0, 0x3B, 0x45, 0xF8, 0x7C, 0xB6, 0xEB, 0xCE, 0x89, 0xEC, 0x5D, 0xC2, 0x04,
        0x00,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x83, 0xEC, 0x0C, 0x89, 0xC6, 0xC7, 0x44, 0x24, 0x08, 0xCD, 0xCC,
        0xCC, 0x3D, 0x31, 0xD2, 0x83, 0xC2, 0x04, 0x31, 0xC9, 0x89, 0x8A, 0xBC, 0x33, 0xA1, 0x00,
        0x81, 0xFA, 0x00, 0xAF, 0x00, 0x00, 0x75, 0xED, 0xB9, 0xC0, 0x33, 0xA1, 0x00, 0x31, 0xD2,
        0x83, 0xC2, 0x04, 0xFF, 0x74, 0x24, 0x08, 0x89, 0xF0, 0x89, 0x8A, 0xDC, 0xE2, 0xA1, 0x00,
        0xE8, 0x63, 0xFF, 0xFF, 0xFF, 0xD9, 0x82, 0x7C, 0x7B, 0x5C, 0x00, 0xD9, 0xE8, 0xDE, 0xE1,
        0x8D, 0x1C, 0x85, 0x00, 0x00, 0x00, 0x00, 0xD9, 0x9A, 0x8C, 0x7B, 0x5C, 0x00, 0xD9, 0x44,
        0x24, 0x08, 0xD9, 0xC0, 0xDC, 0x0D, 0x74, 0xB4, 0x5A, 0x00, 0x8B, 0x82, 0xDC, 0xE2, 0xA1,
        0x00, 0x01, 0xD9, 0x83, 0xEB, 0x04, 0x89, 0x82, 0xBC, 0xE2, 0xA1, 0x00, 0x01, 0xC3, 0x89,
        0x82, 0xCC, 0xE2, 0xA1, 0x00, 0x89, 0x9A, 0xFC, 0xE2, 0xA1, 0x00, 0x89, 0x9A, 0xAC, 0x33,
        0xA1, 0x00, 0x31, 0xDB, 0xDD, 0xD9, 0x89, 0x9A, 0xEC, 0xE2, 0xA1, 0x00, 0xD9, 0x5C, 0x24,
        0x08, 0x83, 0xFA, 0x10, 0x75, 0x91, 0x31, 0xC0, 0x83, 0xC4, 0x0C, 0x5E, 0x5A, 0x59, 0x5B,
        0xC3,
    ],
    &[
        0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x18, 0x89, 0x45, 0xE8, 0x89, 0x55, 0xEC, 0x8B, 0x45,
        0xE8, 0x8B, 0x40, 0x0C, 0xC1, 0xF8, 0x10, 0x3B, 0x45, 0xEC, 0x7E, 0x0A, 0xB8, 0xFF, 0xFF,
        0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x59, 0xC3, 0x8B, 0x55, 0xE8, 0x8B, 0x52, 0x58, 0xC1, 0xFA,
        0x10, 0x01, 0xD0, 0x3B, 0x45, 0xEC, 0x7D, 0x0A, 0xB8, 0xFF, 0xFF, 0xFF, 0xFF, 0x89, 0xEC,
        0x5D, 0x59, 0xC3, 0x8B, 0x45, 0xE8, 0x8B, 0x80, 0xD8, 0x00, 0x00, 0x00, 0x89, 0x45, 0xF0,
        0x8B, 0x45, 0xE8, 0x8B, 0x80, 0xDC, 0x00, 0x00, 0x00, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xF4,
        0x8B, 0x00, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xE8, 0x8B, 0x40, 0x0C, 0xC1, 0xF8, 0x10, 0x89,
        0x45, 0xFC, 0x8B, 0x45, 0xE8, 0xF6, 0x40, 0x0B, 0x02, 0x75, 0x09, 0x8B, 0x45, 0xF4, 0x8B,
        0x40, 0x10, 0x01, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x29, 0x45, 0xEC, 0x83, 0x7D, 0xEC, 0x00,
        0x7D, 0x0A, 0xB8, 0xFF, 0xFF, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x59, 0xC3, 0x8B, 0x45, 0xEC,
        0x8B, 0x55, 0xEC, 0xC1, 0xFA, 0x1F, 0x8B, 0x4D, 0xF8, 0xF7, 0x79, 0x10, 0x89, 0xEC, 0x5D,
        0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0xE8, 0xC0, 0xFD, 0xFF,
        0xFF, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x00, 0x0F, 0x84, 0x7F, 0x00, 0x00, 0x00, 0x8B,
        0x15, 0xE8, 0xCE, 0x5B, 0x00, 0x8B, 0x45, 0xF8, 0x89, 0x10, 0x8B, 0x45, 0xF8, 0xC7, 0x40,
        0x04, 0x01, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0x8D, 0x75, 0x1C, 0x8D, 0x78, 0x10, 0xA5,
        0xA5, 0xA5, 0x8B, 0x45, 0x28, 0x8B, 0x55, 0xF8, 0x89, 0x42, 0x0C, 0x8B, 0x45, 0xF8, 0xC7,
        0x40, 0x08, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0xDB, 0x05, 0xF0, 0xCE, 0x5B, 0x00,
        0xDC, 0x0D, 0x52, 0xA0, 0x59, 0x00, 0x8B, 0x1D, 0xF0, 0xCE, 0x5B, 0x00, 0xC7, 0x40, 0x1C,
        0x00, 0x00, 0x00, 0x00, 0xE8, 0xB6, 0xFD, 0x05, 0x00, 0xDB, 0x5D, 0xFC, 0x8B, 0x55, 0xF8,
        0x83, 0xC2, 0x20, 0x8B, 0x45, 0xF8, 0x8B, 0x4D, 0xFC, 0xFF, 0x35, 0xF8, 0xCE, 0x5B, 0x00,
        0xE8, 0xA4, 0xFD, 0xFF, 0xFF, 0x89, 0xC2, 0x8B, 0x45, 0xF8, 0x01, 0x50, 0x1C, 0x8B, 0x45,
        0xF8, 0xA3, 0x0C, 0xDD, 0x81, 0x00, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0x5B, 0xC2,
        0x10, 0x00,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x89, 0x45, 0xEC, 0x89, 0x55, 0xF0, 0x89, 0x5D, 0xF4,
        0x8B, 0x45, 0xF0, 0x89, 0x45, 0xFC, 0x31, 0xD2, 0x89, 0x15, 0xB0, 0xCF, 0x5B, 0x00, 0x66,
        0x83, 0x3D, 0x0C, 0x65, 0x82, 0x00, 0x00, 0x75, 0x0E, 0xC7, 0x05, 0xB0, 0xCF, 0x5B, 0x00,
        0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3, 0x8B, 0x45, 0xFC, 0x8A, 0x40, 0x01, 0x25,
        0xFF, 0x00, 0x00, 0x00, 0xA3, 0xE4, 0x19, 0x82, 0x00, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x04,
        0xA3, 0x14, 0x1B, 0x82, 0x00, 0x8B, 0x45, 0xFC, 0x8A, 0x40, 0x02, 0x25, 0xFF, 0x00, 0x00,
        0x00, 0xA3, 0x18, 0x1B, 0x82, 0x00, 0x8B, 0x45, 0xFC, 0x8A, 0x40, 0x03, 0x25, 0xFF, 0x00,
        0x00, 0x00, 0xA3, 0x1C, 0x1B, 0x82, 0x00, 0xA1, 0xE4, 0x19, 0x82, 0x00, 0xE8, 0x46, 0x83,
        0xF8, 0xFF, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0xFF, 0x74, 0x0E, 0xC7, 0x05, 0xB0, 0xCF,
        0x5B, 0x00, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3, 0x8B, 0x5D, 0xFC, 0xB8, 0xB0,
        0xCF, 0x5B, 0x00, 0x8B, 0x5B, 0x08, 0x31, 0xD2, 0xE8, 0x1D, 0x01, 0x00, 0x00, 0x89, 0xEC,
        0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x89, 0x45, 0xEC, 0x89, 0x55, 0xF0, 0x89, 0x5D, 0xF4,
        0x8B, 0x45, 0xF0, 0x89, 0x45, 0xFC, 0x31, 0xD2, 0x89, 0x15, 0xB0, 0xCF, 0x5B, 0x00, 0x66,
        0x83, 0x3D, 0x0C, 0x65, 0x82, 0x00, 0x00, 0x74, 0x0E, 0xC7, 0x05, 0xB0, 0xCF, 0x5B, 0x00,
        0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3, 0x8B, 0x45, 0xFC, 0x8A, 0x40, 0x01, 0x25,
        0xFF, 0x00, 0x00, 0x00, 0xA3, 0xE4, 0x19, 0x82, 0x00, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x04,
        0xA3, 0x14, 0x1B, 0x82, 0x00, 0x8B, 0x45, 0xFC, 0x8A, 0x40, 0x02, 0x25, 0xFF, 0x00, 0x00,
        0x00, 0xA3, 0x18, 0x1B, 0x82, 0x00, 0x8B, 0x45, 0xFC, 0x8A, 0x40, 0x03, 0x25, 0xFF, 0x00,
        0x00, 0x00, 0xA3, 0x1C, 0x1B, 0x82, 0x00, 0xA1, 0xE4, 0x19, 0x82, 0x00, 0xE8, 0x96, 0x82,
        0xF8, 0xFF, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0xFF, 0x74, 0x0E, 0xC7, 0x05, 0xB0, 0xCF,
        0x5B, 0x00, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3, 0x8B, 0x5D, 0xFC, 0xB8, 0xB0,
        0xCF, 0x5B, 0x00, 0x8B, 0x5B, 0x08, 0x31, 0xD2, 0xE8, 0x6D, 0x00, 0x00, 0x00, 0x89, 0xEC,
        0x5D, 0xC3,
    ],
];

pub const R623HA_DIRECT_CALLS: [&[(u8, u32)]; 14] = [
    &[
        (0x37, 0x004F7A38),
        (0x45, 0x004F8000),
        (0x4C, 0x004F7A20),
        (0x5B, 0x00559830),
        (0x60, 0x00566998),
        (0x65, 0x005047F8),
        (0x70, 0x004F8318),
        (0x79, 0x004F7A60),
        (0x83, 0x00453950),
        (0x8D, 0x0054D560),
    ],
    &[
        (0x0D, 0x00510B00),
        (0x29, 0x00510C00),
        (0x42, 0x00510C00),
        (0x5E, 0x00539F30),
        (0x82, 0x00510C00),
        (0x9E, 0x00543640),
    ],
    &[(0x3A, 0x005251B0), (0x7E, 0x00530080), (0x93, 0x00545E80)],
    &[(0x4A, 0x0043DB90), (0x5E, 0x004414E0), (0x84, 0x004414E0)],
    &[],
    &[
        (0x1C, 0x0052C680),
        (0x2E, 0x0049AA10),
        (0x3B, 0x0049A940),
        (0x6A, 0x0049AA50),
    ],
    &[(0x71, 0x004FC9D0), (0x83, 0x00545E80), (0x96, 0x00548540)],
    &[],
    &[],
    &[(0x3C, 0x0057C9F0)],
    &[],
    &[(0x0B, 0x004E6BD0), (0x6D, 0x00546C28), (0x87, 0x004E6C30)],
    &[(0x75, 0x00473410), (0x9E, 0x004EB210)],
    &[(0x75, 0x00473410), (0x9E, 0x004EB210)],
];

// ---- sub_544A40 runtime-patched call at +0x77 (rel32 differs in 7/7 dumps) ----
pub const R623HA_544A40_DYNAMIC_CALL_OFF: usize = 0x77;
pub const R623HA_544A40_DIFF_OFFSETS: [usize; 2] = [0x7A, 0x7B];
pub const R623HA_544A40_DYNAMIC_TARGETS: [u32; 7] = [
    0x02A70000, 0x06D90000, 0x0BBC0000, 0x07960000, 0x0BBB0000, 0x07090000, 0x06E30000,
];
pub const R623HA_544A40_PER_DUMP_SHA256: [&str; 7] = [
    "6b4da8680797050f7b3dddeea8e51bd42f349c3bbaae248d2174a5265ce2d03a",
    "e0e578b18863ed63882c5c12f620539c10facc8bbdac74ef244cbd3faa2e3245",
    "4171f4a6148f80f001bd8bb36628125dbec8dc2d9e69a0a10d505a52f42cc88c",
    "86b777a107e0983c80b7de63d6e26cde72948db5e35e6b90886fc967fa39e6ee",
    "1adb4a56c837ef4274863b1d7014049398efee0fe296add5c966c0e2633f355d",
    "a1656b6adc1e7991ebdacbda93ac95548d229859446c74450a3aac7ad25a8383",
    "601edb4d4b982a25d2daf58cf7dbf5e7f4f5dc282a1f9528171cc8a58e023aae",
];
pub const R623HA_544A40_PER_DUMP_FNV64: [u64; 7] = [
    0xD3645A269C4D5721,
    0x1DDBE0D27607DA97,
    0x99D5FB19B94E88FB,
    0x3678DCDE3D9B4D41,
    0x8C726301387EBEE4,
    0xC8B5D01F21EEB2C7,
    0x26F856BCF6F3B501,
];
pub const R623HA_544A40_MASKED_SHA256: &str =
    "5ce83862c9ed55e064d5818b6dbd1432c9a4efd4f293ea3eaa0d46c36071df9e";
pub const R623HA_544A40_MASKED_FNV64: u64 = 0x3206A3B05B42AEA9;

// ---------------------------------------------------------------------------
// Dump-read constants for the 14 functions.  Every array below was read from
// the seven dumps ordered as R623HA_DUMPS (pairfinal, gstatecheck,
// gstatecheck2, inputlive, inputlive2, dialog, pause) through dump_align_kit.
// ---------------------------------------------------------------------------

// ---- main_ @ 0x004F7DE0 (165 B) -------------------------------------------
pub const R623HA_MAIN_ALREADY_RUNNING_STR_VA: u32 = 0x0059_A5BC;
pub const R623HA_MAIN_ALREADY_RUNNING_STR: &[u8] = b"The game is already running.\0";
pub const R623HA_MAIN_EH_HANDLER_VA: u32 = 0x0055_9824;
pub const R623HA_MAIN_SCOPE_TABLE_VA: u32 = 0x005A_B700;
pub const R623HA_MAIN_ATEXIT_FN: u32 = 0x004F_82A0;
pub const R623HA_MAIN_ATEXIT_INDEX: u32 = 0x1F;
pub const R623HA_MAIN_ATEXIT_LIMIT: u32 = 32;
pub const R623HA_MAIN_ATEXIT_SLOTS_DUMP: [u32; 7] = [8; 7];
pub const R623HA_MAIN_FLUSH_ARG: u32 = 0x005C_4556;
pub const R623HA_MAIN_FLUSH_ARG_DUMP: [u32; 7] = [0; 7];

// ---- sub_544A40 @ 0x00544A40 (165 B) --------------------------------------
pub const R623HA_544A40_MODE_VA: u32 = 0x008B_1BCC;
pub const R623HA_544A40_STATE_VA: u32 = 0x007C_3D44;
pub const R623HA_544A40_MODE_DUMP: [u32; 7] = [0; 7];
pub const R623HA_544A40_STATE_DUMP: [u32; 7] = [0; 7];
pub const R623HA_544A40_MODE_FAST: u32 = 2;

// ---- sub_414590 @ 0x00414590 (166 B) --------------------------------------
pub const R623HA_414590_ENTRY_WORDS: usize = 8;
pub const R623HA_414590_STRIDE: usize = 4;
pub const R623HA_414590_EMPTY_WORD: u16 = 0xFFFF;
pub const R623HA_414590_TABLE_VA: u32 = 0x005C_CE00;
/// True where the 8 u16 words at 0x5CCE00 + 4*i are all 0xFFFF (dialog is 0).
pub const R623HA_414590_TABLE_FFFF_DUMP: [bool; 7] = [true, true, true, true, true, false, true];
pub const R623HA_414590_GATE_VA: u32 = 0x005A_CE20;
pub const R623HA_414590_GATE_DUMP: [u32; 7] = [1; 7];
pub const R623HA_414590_COUNT_VA: u32 = 0x0066_1A7C;
pub const R623HA_414590_COUNT_DUMP: [u32; 7] = [0; 7];
pub const R623HA_414590_OBJ_TABLE_VA: u32 = 0x0066_1C48;
pub const R623HA_414590_ID_TABLE_VA: u32 = 0x005C_CDD8;
pub const R623HA_414590_FIRST_OBJ_DUMP: [u32; 7] = [0; 7];
pub const R623HA_414590_FIRST_ID_DUMP: [u32; 7] = [0; 7];
pub const R623HA_414590_FMT_VA: u32 = 0x0059_1DA0;
pub const R623HA_414590_FMT: &[u8] = b"%s%d\0";
pub const R623HA_414590_ID_SELECTOR: u32 = 0x739;
pub const R623HA_414590_ID_STRING: &[u8] = b"Unit\0";
pub const R623HA_414590_STR_FIELD_OFF: u32 = 0x218;
pub const R623HA_414590_SKIP_FLAG_OFF: u32 = 0x1F8;
pub const R623HA_414590_SKIP_FLAG_MASK: u8 = 4;

// ---- sub_4410C0 @ 0x004410C0 (166 B) --------------------------------------
pub const R623HA_4410C0_OWNER_OFF: u32 = 0x0C;
pub const R623HA_4410C0_TIMER_OFF: u32 = 0x164;
pub const R623HA_4410C0_STEP_OFF: u32 = 0x168;
pub const R623HA_4410C0_ACTIVE_OFF: u32 = 0x16C;
pub const R623HA_4410C0_PERIOD_OFF: u32 = 0x170;
pub const R623HA_4410C0_ONE_BITS: u32 = 0x3F80_0000;
pub const R623HA_4410C0_TABLE_VA: u32 = 0x0066_0DF0;
pub const R623HA_4410C0_TABLE_ALT1_VA: u32 = 0x0066_0E30;
pub const R623HA_4410C0_TABLE_ALT2_VA: u32 = 0x0066_0EC8;
pub const R623HA_4410C0_DISPATCH_ROW: usize = 19;
pub const R623HA_4410C0_ROW19_OBJ_DUMP: [u32; 7] = [
    0x0065_E550,
    0x0065_E550,
    0x0065_E550,
    0x0065_E550,
    0x0065_E550,
    0,
    0x0065_E550,
];
pub const R623HA_4410C0_ROW19_TIMER_DUMP: [u32; 7] = [0; 7];
pub const R623HA_4410C0_ROW19_STEP_DUMP: [u32; 7] = [
    0x3C23_D70A,
    0x3C23_D70A,
    0x3C23_D70A,
    0x3C23_D70A,
    0x3C23_D70A,
    0,
    0x3C23_D70A,
];
pub const R623HA_4410C0_ROW19_ACTIVE_DUMP: [u32; 7] = [0; 7];
pub const R623HA_4410C0_ROW19_PERIOD_DUMP: [u32; 7] = [0; 7];
pub const R623HA_4410C0_OBJECT_STRIDE: u32 = 0x320;

// ---- sub_453E60 @ 0x00453E60 (166 B) --------------------------------------
/// [a1, a3, a2, a4] stored into 0x680F68/6C/70/74 (also copied to 78/7C/80/84).
pub const R623HA_453E60_BOUNDS_DUMP: [[u32; 4]; 7] = [
    [0x0000_0000, 0x4570_0000, 0x42F0_0000, 0x44FF_0000],
    [0x0000_0000, 0x4570_0000, 0x42F0_0000, 0x44FF_0000],
    [0x0000_0000, 0x4570_0000, 0x0000_0000, 0x4507_0000],
    [0x0000_0000, 0x4570_0000, 0x42F0_0000, 0x44FF_0000],
    [0x0000_0000, 0x4570_0000, 0x42F0_0000, 0x44FF_0000],
    [0x0000_0000, 0x4420_0000, 0x0000_0000, 0x43F0_0000],
    [0x0000_0000, 0x4570_0000, 0x0000_0000, 0x4507_0000],
];
/// [a1, a3, a2, a4, a6, a5, a6, a5] stored into 0x680F78..0x680F94.
pub const R623HA_453E60_COPIES_DUMP: [[u32; 8]; 7] = [
    [
        0x0000_0000,
        0x4570_0000,
        0x42F0_0000,
        0x44FF_0000,
        0x3B03_55AD,
        0x3F80_0000,
        0x3B03_55AD,
        0x3F80_0000,
    ],
    [
        0x0000_0000,
        0x4570_0000,
        0x42F0_0000,
        0x44FF_0000,
        0x3B03_55AD,
        0x3F80_0000,
        0x3B03_55AD,
        0x3F80_0000,
    ],
    [
        0x0000_0000,
        0x4570_0000,
        0x0000_0000,
        0x4507_0000,
        0x3B03_55AD,
        0x3F80_0000,
        0x3B03_55AD,
        0x3F80_0000,
    ],
    [
        0x0000_0000,
        0x4570_0000,
        0x42F0_0000,
        0x44FF_0000,
        0x3B03_55AD,
        0x3F80_0000,
        0x3B03_55AD,
        0x3F80_0000,
    ],
    [
        0x0000_0000,
        0x4570_0000,
        0x42F0_0000,
        0x44FF_0000,
        0x3B03_55AD,
        0x3F80_0000,
        0x3B03_55AD,
        0x3F80_0000,
    ],
    [
        0x0000_0000,
        0x4420_0000,
        0x0000_0000,
        0x43F0_0000,
        0x3B03_55AD,
        0x3F80_0000,
        0x3B03_55AD,
        0x3F80_0000,
    ],
    [
        0x0000_0000,
        0x4570_0000,
        0x0000_0000,
        0x4507_0000,
        0x3B03_55AD,
        0x3F80_0000,
        0x3B03_55AD,
        0x3F80_0000,
    ],
];
pub const R623HA_453E60_ONE_DUMP: [u32; 7] = [0x3F80_0000; 7];
pub const R623HA_453E60_TABLE_VA: u32 = 0x0067_FDB4;
pub const R623HA_453E60_TABLE_SLOTS: usize = 70;
pub const R623HA_453E60_TABLE_STRIDE: usize = 32;
/// The cleared dword is the first dword of each 32-byte slot; all 70 are 0 x7.
pub const R623HA_453E60_FIRST_DWORD_ZERO_DUMP: [bool; 7] = [true; 7];

// ---- sub_49BD90 @ 0x0049BD90 (166 B) --------------------------------------
pub const R623HA_49BD90_FIXED_VA: u32 = 0x007C_4CE4;
pub const R623HA_49BD90_ARG_VA: u32 = 0x007C_4CEC;
pub const R623HA_49BD90_FIXED_DUMP: [u32; 7] = [0; 7];
pub const R623HA_49BD90_ARG_DUMP: [u32; 7] = [2; 7];
pub const R623HA_49BD90_LEVEL_VA: u32 = 0x0072_B40C;
pub const R623HA_49BD90_INDEX_VA: u32 = 0x0072_B410;
pub const R623HA_49BD90_LEVEL_DUMP: [u32; 7] = [0; 7];
pub const R623HA_49BD90_INDEX_DUMP: [u32; 7] = [0; 7];
pub const R623HA_49BD90_COUNT_PTR_VA: u32 = 0x0072_B3E4;
pub const R623HA_49BD90_COUNT_PTR_DUMP: [u32; 7] = [
    0x052F_C0C0,
    0x0296_C0C0,
    0x02A1_C0C0,
    0x0298_C0C0,
    0x0296_C0C0,
    0x0296_C0C0,
    0x028E_C0C0,
];
pub const R623HA_49BD90_COUNT_OFF: u32 = 10112;
pub const R623HA_49BD90_COUNT_DUMP: [u32; 7] = [10; 7];
pub const R623HA_49BD90_CALLBACK_OFF: u32 = 0x74;
pub const R623HA_49BD90_OUT_WORD_OFF: u32 = 0xE8;
pub const R623HA_49BD90_FLAG_OFF: u32 = 0x320;
pub const R623HA_49BD90_FLAG_MASK: u8 = 1;

// ---- sub_5226D0 @ 0x005226D0 (166 B) --------------------------------------
pub const R623HA_5226D0_COUNT_VA: u32 = 0x0086_FA88;
pub const R623HA_5226D0_TABLE_VA: u32 = 0x0086_FA60;
pub const R623HA_5226D0_COUNT_DUMP: [u32; 7] = [0; 7];
pub const R623HA_5226D0_FIRST_PTR_DUMP: [u32; 7] = [0; 7];
pub const R623HA_5226D0_ENTRY_STRIDE: u32 = 956;
pub const R623HA_5226D0_VALID_OFF: u32 = 0x300;
pub const R623HA_5226D0_KEY_OFF: u32 = 0x1E0;
pub const R623HA_5226D0_VALUE_OFF: u32 = 0x1E8;
pub const R623HA_5226D0_NAME_TABLE_VA: u32 = 0x005B_F274;
pub const R623HA_5226D0_NAME_STRIDE: u32 = 28;
pub const R623HA_5226D0_NAMES: [&[u8]; 2] = [b"HayBale\0", b"Median\0"];
pub const R623HA_5226D0_PREFIX_TABLE_VA: u32 = 0x005B_D2DC;
pub const R623HA_5226D0_PREFIX_SLOT: u32 = 3;
pub const R623HA_5226D0_PREFIX_VA: u32 = 0x0059_BABD;
pub const R623HA_5226D0_PREFIX: &[u8] = b"Data\\GameArt\\\0";
pub const R623HA_5226D0_FMT_VA: u32 = 0x0059_ED4F;
pub const R623HA_5226D0_FMT: &[u8] = b"%s%s.art\0";
pub const R623HA_5226D0_BUF_LEN: u32 = 0x114;
pub const R623HA_5226D0_LOAD_ARG: u32 = 0x10;

// ---- sub_5336C0 @ 0x005336C0 (166 B) --------------------------------------
pub const R623HA_5336C0_MAX: i32 = 256;
/// After the min(a1, a2) clamp the function returns the first of these it reaches.
pub const R623HA_5336C0_LADDER: [i32; 8] = [128, 64, 32, 16, 8, 4, 2, 1];

// ---- sub_534BA0 @ 0x00534BA0 (166 B) --------------------------------------
pub const R623HA_534BA0_PIXELS_OFF: u32 = 0x10;
/// u16 width lives at +4, u16 height at +6: the code reads dword@+2>>16 and dword@+4>>16.
pub const R623HA_534BA0_WIDTH_OFF: u32 = 4;
pub const R623HA_534BA0_HEIGHT_OFF: u32 = 6;
pub const R623HA_534BA0_CALLER_SRC_BYTES: u32 = 1_228_820;
pub const R623HA_534BA0_CALLER_DST_BYTES: u32 = 0x0004_0000;
pub const R623HA_534BA0_TILE: u32 = 32;
pub const R623HA_534BA0_OCCUPANCY_VA: u32 = 0x008A_A490;
pub const R623HA_534BA0_OCCUPANCY_LEN: usize = 300;
pub const R623HA_534BA0_OCCUPANCY_ALL_ZERO_DUMP: [bool; 7] = [true; 7];

// ---- sub_57CA4C @ 0x0057CA4C (166 B) --------------------------------------
pub const R623HA_57CA4C_SCALE_BITS: u32 = 0x3DCC_CCCD;
pub const R623HA_57CA4C_MUL_BITS: u64 = 0x3FE6_6666_6666_6666;
/// The observed four prime results narrow the caller's a1 to this inclusive range.
pub const R623HA_57CA4C_A1_LO: i32 = 22040;
pub const R623HA_57CA4C_A1_HI: i32 = 22057;
pub const R623HA_57CA4C_PRIMES: [i32; 4] = [2207, 1543, 1087, 757];
pub const R623HA_57CA4C_BLOCK_STARTS_DUMP: [u32; 4] =
    [0x00A1_33C0, 0x00A1_563C, 0x00A1_6E58, 0x00A1_7F54];
pub const R623HA_57CA4C_BLOCK_ENDS_DUMP: [u32; 4] =
    [0x00A1_5638, 0x00A1_6E54, 0x00A1_7F50, 0x00A1_8B24];
pub const R623HA_57CA4C_BLOCK_BYTES: [u32; 4] = [0x227C, 0x181C, 0x10FC, 0x0BD4];
pub const R623HA_57CA4C_CLEAR_START: u32 = 0x00A1_33C0;
pub const R623HA_57CA4C_CLEAR_BYTES: u32 = 44800;
pub const R623HA_57CA4C_CLEAR_ZERO_DUMP: [bool; 7] = [true; 7];
/// The dword just below the cleared window (0xA133BC) is non-zero in 6/7 dumps.
pub const R623HA_57CA4C_PREV_DWORD_NONZERO_DUMP: [bool; 7] =
    [true, true, true, true, true, false, true];
pub const R623HA_57CA4C_FADE_IN_BITS: [u32; 4] =
    [0x0000_0000, 0x3F40_0000, 0x0000_0000, 0x3F40_0000];
pub const R623HA_57CA4C_FADE_OUT_BITS: [u32; 4] =
    [0x3F80_0000, 0x3E80_0000, 0x3F80_0000, 0x3E80_0000];
pub const R623HA_57CA4C_ZERO_SLOT_VA: u32 = 0x00A1_E2EC;
pub const R623HA_57CA4C_ZERO_SLOT_NONZERO_DUMP: [bool; 7] = [false; 7];
pub const R623HA_57CA4C_DIALOG_ALL_ZERO: bool = true;

// ---- sub_489C70 @ 0x00489C70 (167 B) --------------------------------------
pub const R623HA_489C70_START_OFF: u32 = 0x0C;
pub const R623HA_489C70_SPAN_OFF: u32 = 0x58;
pub const R623HA_489C70_FLAGS_OFF: u32 = 0x0B;
pub const R623HA_489C70_FLAG_BIT: u8 = 2;
pub const R623HA_489C70_PAIR_OFF: u32 = 0xDC;
pub const R623HA_489C70_PAIR_BIAS_OFF: u32 = 0x10;
pub const R623HA_489C70_DIVISOR_OFF: u32 = 0x10;
pub const R623HA_489C70_SHIFT: u32 = 16;
pub const R623HA_489C70_FAIL: i32 = -1;
/// Caller-adjacent text origin dwords (sub_48ACD0 reads them at 0x821B30/34).
pub const R623HA_489C70_TEXT_X_DUMP: [u32; 7] = [0x16D, 0x16D, 0x16D, 0x16D, 0x16D, 0x167, 0x38];
pub const R623HA_489C70_TEXT_Y_DUMP: [u32; 7] = [0x1CC, 0x1CC, 0x1CC, 0x1CC, 0x1CC, 0xCA, 0x67];

// ---- sub_4E6E00 @ 0x004E6E00 (167 B) --------------------------------------
pub const R623HA_4E6E00_SEED_VA: u32 = 0x005B_CEE8;
pub const R623HA_4E6E00_TOTAL_VA: u32 = 0x005B_CEF0;
pub const R623HA_4E6E00_STEP_VA: u32 = 0x005B_CEF8;
pub const R623HA_4E6E00_MUL_VA: u32 = 0x0059_A052;
pub const R623HA_4E6E00_SEED_DUMP: [u32; 7] = [24; 7];
pub const R623HA_4E6E00_TOTAL_DUMP: [u32; 7] = [40; 7];
pub const R623HA_4E6E00_STEP_DUMP: [u32; 7] = [0x4110_0000; 7];
pub const R623HA_4E6E00_MUL_BITS: u64 = 0x3FE8_0000_0000_0000;
pub const R623HA_4E6E00_LEVEL_I: i32 = 30;
pub const R623HA_4E6E00_SLOT_VA: u32 = 0x0081_B00C;
pub const R623HA_4E6E00_SLOT_COUNT: usize = 240;
pub const R623HA_4E6E00_SLOT_STRIDE: usize = 48;
pub const R623HA_4E6E00_SLOT_USED_DUMP: [u32; 7] = [0; 7];
pub const R623HA_4E6E00_LAST_SLOT_VA: u32 = 0x0081_DCDC;
pub const R623HA_4E6E00_CURRENT_VA: u32 = 0x0081_DD0C;
pub const R623HA_4E6E00_CURRENT_DUMP: [u32; 7] = [0; 7];

// ---- sub_4EB050 / sub_4EB100 @ 0x004EB050 / 0x004EB100 (167 B) ------------
pub const R623HA_4EB0_MODE_VA: u32 = 0x0082_650C;
pub const R623HA_4EB0_MODE_DUMP: [u16; 7] = [1; 7];
pub const R623HA_4EB0_STATUS_VA: u32 = 0x005B_CFB0;
pub const R623HA_4EB0_STATUS_DUMP: [u32; 7] = [1; 7];
pub const R623HA_4EB0_ID_VA: u32 = 0x0082_19E4;
pub const R623HA_4EB0_A_VA: u32 = 0x0082_1B14;
pub const R623HA_4EB0_B_VA: u32 = 0x0082_1B18;
pub const R623HA_4EB0_C_VA: u32 = 0x0082_1B1C;
pub const R623HA_4EB0_ID_DUMP: [u32; 7] = [0; 7];
pub const R623HA_4EB0_A_DUMP: [u32; 7] = [0; 7];
pub const R623HA_4EB0_B_DUMP: [u32; 7] = [0; 7];
pub const R623HA_4EB0_C_DUMP: [u32; 7] = [0; 7];
pub const R623HA_4EB0_OFF_ID: u32 = 1;
pub const R623HA_4EB0_OFF_A: u32 = 4;
pub const R623HA_4EB0_OFF_B: u32 = 2;
pub const R623HA_4EB0_OFF_C: u32 = 3;
pub const R623HA_4EB0_OFF_TAG: u32 = 8;
pub const R623HA_4EB0_MAP_TABLE_VA: u32 = 0x0068_A15C;
pub const R623HA_4EB0_MAP_TABLE_FIRST3_DUMP: [i32; 3] = [-1, 7, 11];
pub const R623HA_4EB0_MAP_LIMIT: i32 = 49;

#[cfg(test)]
mod tests {
    use super::*;

    fn r623ha_fnv64(data: &[u8]) -> u64 {
        let mut h: u64 = 0xCBF2_9CE4_8422_2325;
        for &b in data {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    fn r623ha_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
        let end = off.checked_add(5)?;
        if code.get(off..end)?.first() != Some(&0xE8) {
            return None;
        }
        let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
        Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
    }

    fn r623ha_imm32(code: &[u8], off: usize) -> u32 {
        u32::from_le_bytes([code[off], code[off + 1], code[off + 2], code[off + 3]])
    }

    #[test]
    fn r623ha_dump_code_table_matches_7_of_7_shapes() {
        assert_eq!(
            R623HA_DUMPS,
            [
                "pairfinal",
                "gstatecheck",
                "gstatecheck2",
                "inputlive",
                "inputlive2",
                "dialog",
                "pause"
            ]
        );
        assert_eq!(R623HA_NAMES.len(), 14);
        assert_eq!(R623HA_EAS.len(), 14);
        assert_eq!(R623HA_SIZES.len(), 14);
        assert_eq!(R623HA_CODE_SHA256.len(), 14);
        assert_eq!(R623HA_CODE_FNV64.len(), 14);
        assert_eq!(R623HA_CODE.len(), 14);
        assert_eq!(R623HA_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R623HA_CODE[i].len(),
                R623HA_SIZES[i] as usize,
                "{}",
                R623HA_NAMES[i]
            );
            assert_eq!(
                r623ha_fnv64(R623HA_CODE[i]),
                R623HA_CODE_FNV64[i],
                "{}",
                R623HA_NAMES[i]
            );
            assert_eq!(R623HA_CODE_SHA256[i].len(), 64);
            for &(off, target) in R623HA_DIRECT_CALLS[i] {
                assert_eq!(
                    r623ha_call_target(R623HA_CODE[i], R623HA_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R623HA_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 37);
        assert_eq!(R623HA_SIZES.iter().map(|&s| s as u32).sum::<u32>(), 2326);
        assert_eq!(R623HA_SIZES.iter().filter(|&&s| s == 165).count(), 2);
        assert_eq!(R623HA_SIZES.iter().filter(|&&s| s == 166).count(), 8);
        assert_eq!(R623HA_SIZES.iter().filter(|&&s| s == 167).count(), 4);
        assert_eq!(R623HA_NAMES[0], "main_");
        assert_eq!(R623HA_EAS[0], 0x004F_7DE0);
        assert_eq!(R623HA_SIZES[0], 165);
        assert_eq!(R623HA_EAS[13], 0x004E_B100);
        assert_eq!(R623HA_SIZES[13], 167);

        // sub_544A40 is the only non-7/7 identical body: only the two high bytes of
        // the +0x77 call rel32 move. Masking them makes all seven dumps agree.
        assert_eq!(R623HA_544A40_DIFF_OFFSETS, [0x7A, 0x7B]);
        let mut masked = R623HA_CODE[1].to_vec();
        for &off in &R623HA_544A40_DIFF_OFFSETS {
            masked[off] = 0;
        }
        assert_eq!(r623ha_fnv64(&masked), R623HA_544A40_MASKED_FNV64);
        assert_eq!(
            R623HA_544A40_MASKED_SHA256,
            "5ce83862c9ed55e064d5818b6dbd1432c9a4efd4f293ea3eaa0d46c36071df9e"
        );
        assert_eq!(R623HA_544A40_MASKED_FNV64, 0x3206_A3B0_5B42_AEA9);
        for i in 0..7 {
            assert_eq!(R623HA_544A40_DYNAMIC_TARGETS[i] & 0xFFFF, 0);
            assert_ne!(
                R623HA_544A40_DYNAMIC_TARGETS[i],
                if i == 0 {
                    R623HA_544A40_DYNAMIC_TARGETS[1]
                } else {
                    R623HA_544A40_DYNAMIC_TARGETS[0]
                }
            );
        }
        assert_eq!(R623HA_544A40_PER_DUMP_SHA256[0].len(), 64);
        assert_eq!(R623HA_544A40_PER_DUMP_FNV64[0], R623HA_CODE_FNV64[1]);
        assert_eq!(
            r623ha_call_target(
                R623HA_CODE[1],
                R623HA_EAS[1],
                R623HA_544A40_DYNAMIC_CALL_OFF
            ),
            Some(R623HA_544A40_DYNAMIC_TARGETS[0])
        );
    }

    #[test]
    fn r623ha_main_gate_startup_and_atexit() {
        assert_eq!(R623HA_MAIN_ALREADY_RUNNING_STR_VA, 0x0059_A5BC);
        assert_eq!(
            R623HA_MAIN_ALREADY_RUNNING_STR,
            &b"The game is already running.\0"[..]
        );
        assert_eq!(R623HA_MAIN_EH_HANDLER_VA, 0x0055_9824);
        assert_eq!(R623HA_MAIN_SCOPE_TABLE_VA, 0x005A_B700);
        assert_eq!(R623HA_MAIN_ATEXIT_FN, 0x004F_82A0);
        assert_eq!(R623HA_MAIN_ATEXIT_INDEX, 0x1F);
        assert_eq!(R623HA_MAIN_ATEXIT_LIMIT, 32);
        assert_eq!(R623HA_MAIN_ATEXIT_SLOTS_DUMP, [8u32; 7]);
        assert_eq!(R623HA_MAIN_FLUSH_ARG, 0x005C_4556);
        assert_eq!(R623HA_MAIN_FLUSH_ARG_DUMP, [0u32; 7]);
        assert_eq!(
            R623HA_DIRECT_CALLS[0],
            &[
                (0x37, 0x004F_7A38),
                (0x45, 0x004F_8000),
                (0x4C, 0x004F_7A20),
                (0x5B, 0x0055_9830),
                (0x60, 0x0056_6998),
                (0x65, 0x0050_47F8),
                (0x70, 0x004F_8318),
                (0x79, 0x004F_7A60),
                (0x83, 0x0045_3950),
                (0x8D, 0x0054_D560),
            ][..]
        );
        let c = R623HA_CODE[0];
        assert_eq!(r623ha_imm32(c, 0x14), 0x0055_9824);
        assert_eq!(r623ha_imm32(c, 0x19), 0x005A_B700);
        assert_eq!(r623ha_imm32(c, 0x41), 0x0059_A5BC);
        assert_eq!(r623ha_imm32(c, 0x52), 0x004F_82A0);
        assert_eq!(r623ha_imm32(c, 0x57), 0x1F);
        assert_eq!(r623ha_imm32(c, 0x7F), 0x004F_8040);
        assert_eq!(r623ha_imm32(c, 0x89), 0x005C_4556);

        let run = |already: bool, second_gate: bool| -> (u32, Vec<&'static str>) {
            if already {
                return (0, vec!["4F8000:59A5BC"]);
            }
            let mut log = vec![
                "4F7A20:mutex",
                "559830:atexit(4F82A0,1F)",
                "566998",
                "5047F8",
            ];
            if second_gate {
                log.extend_from_slice(&["4F7A60", "453950:4F8040", "54D560:5C4556"]);
            }
            (0, log)
        };
        assert_eq!(run(true, true).0, 0);
        assert_eq!(run(true, true).1, ["4F8000:59A5BC"]);
        assert_eq!(run(false, false).1.len(), 4);
        assert_eq!(run(false, true).1.len(), 7);
        assert_eq!(run(false, true).1[2], "566998");
        assert_eq!(run(false, true).1[6], "54D560:5C4556");
    }

    #[test]
    fn r623ha_544a40_dynamic_call_and_branch_select() {
        assert_eq!(R623HA_544A40_MODE_VA, 0x008B_1BCC);
        assert_eq!(R623HA_544A40_STATE_VA, 0x007C_3D44);
        assert_eq!(R623HA_544A40_MODE_DUMP, [0u32; 7]);
        assert_eq!(R623HA_544A40_STATE_DUMP, [0u32; 7]);
        assert_eq!(R623HA_544A40_MODE_FAST, 2);
        assert_eq!(
            R623HA_544A40_DYNAMIC_TARGETS,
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
            R623HA_DIRECT_CALLS[1],
            &[
                (0x0D, 0x0051_0B00),
                (0x29, 0x0051_0C00),
                (0x42, 0x0051_0C00),
                (0x5E, 0x0053_9F30),
                (0x82, 0x0051_0C00),
                (0x9E, 0x0054_3640),
            ][..]
        );
        let pick = |first: u32, mode: u32, state: u32| -> u8 {
            if first == 0 && mode != 0 {
                if state == R623HA_544A40_MODE_FAST {
                    2
                } else if mode == 1 || mode == 2 {
                    1
                } else {
                    3
                }
            } else {
                0
            }
        };
        // Captured state (both globals 0) takes the plain sub_510C00(out) branch.
        assert_eq!(
            pick(0, R623HA_544A40_MODE_DUMP[0], R623HA_544A40_STATE_DUMP[0]),
            0
        );
        assert_eq!(pick(0, 1, 0), 1);
        assert_eq!(pick(0, 2, 0), 1);
        assert_eq!(pick(0, 3, 0), 3);
        assert_eq!(pick(0, 1, 2), 2);
        assert_eq!(pick(1, 2, 2), 0);
        // Both bytes that differ in 7/7 dumps sit inside the +0x77 rel32.
        assert_eq!(R623HA_CODE[1][0x77], 0xE8);
        assert_eq!(R623HA_544A40_DIFF_OFFSETS, [0x7A, 0x7B]);
    }

    #[test]
    fn r623ha_414590_word_init_and_label_loop() {
        assert_eq!(R623HA_414590_ENTRY_WORDS, 8);
        assert_eq!(R623HA_414590_STRIDE, 4);
        assert_eq!(R623HA_414590_EMPTY_WORD, 0xFFFF);
        assert_eq!(
            R623HA_414590_TABLE_FFFF_DUMP,
            [true, true, true, true, true, false, true]
        );
        assert_eq!(R623HA_414590_GATE_VA, 0x005A_CE20);
        assert_eq!(R623HA_414590_GATE_DUMP, [1u32; 7]);
        assert_eq!(R623HA_414590_COUNT_VA, 0x0066_1A7C);
        assert_eq!(R623HA_414590_COUNT_DUMP, [0u32; 7]);
        assert_eq!(R623HA_414590_FIRST_OBJ_DUMP, [0u32; 7]);
        assert_eq!(R623HA_414590_FIRST_ID_DUMP, [0u32; 7]);
        assert_eq!(R623HA_414590_FMT_VA, 0x0059_1DA0);
        assert_eq!(R623HA_414590_FMT, &b"%s%d\0"[..]);
        assert_eq!(R623HA_414590_ID_SELECTOR, 0x739);
        assert_eq!(R623HA_414590_ID_STRING, &b"Unit\0"[..]);
        assert_eq!(R623HA_414590_SKIP_FLAG_OFF, 0x1F8);
        assert_eq!(R623HA_414590_SKIP_FLAG_MASK, 4);
        assert_eq!(R623HA_414590_STR_FIELD_OFF, 0x218);
        let c = R623HA_CODE[2];
        assert_eq!(u16::from_le_bytes([c[0x29], c[0x2A]]), 0xFFFF);
        assert_eq!(c[0x7A], 0x39);
        assert_eq!(c[0x7B], 0x07);
        assert_eq!(c[0x88], 0xA0);
        assert_eq!(c[0x6B], 4);
        let label_for = |flag: u8, id: u32| -> Option<String> {
            if flag & R623HA_414590_SKIP_FLAG_MASK == 0 {
                Some(format!("Unit{}", id))
            } else {
                None
            }
        };
        assert_eq!(label_for(4, 0), None);
        assert_eq!(label_for(0, 0).as_deref(), Some("Unit0"));
        assert_eq!(label_for(5, 12), None);

        // The captured object count is 0, so the post-init loop never runs.
        let visited: Vec<u32> = (0..R623HA_414590_COUNT_DUMP[0]).collect();
        assert!(visited.is_empty());
    }

    #[test]
    fn r623ha_4410c0_timer_threshold_and_row19() {
        assert_eq!(R623HA_4410C0_OWNER_OFF, 0x0C);
        assert_eq!(R623HA_4410C0_TIMER_OFF, 0x164);
        assert_eq!(R623HA_4410C0_STEP_OFF, 0x168);
        assert_eq!(R623HA_4410C0_ACTIVE_OFF, 0x16C);
        assert_eq!(R623HA_4410C0_PERIOD_OFF, 0x170);
        assert_eq!(R623HA_4410C0_ONE_BITS, 0x3F80_0000);
        assert_eq!(R623HA_4410C0_DISPATCH_ROW, 19);
        assert_eq!(R623HA_4410C0_OBJECT_STRIDE, 0x320);
        assert_eq!(
            R623HA_4410C0_ROW19_OBJ_DUMP,
            [
                0x0065_E550,
                0x0065_E550,
                0x0065_E550,
                0x0065_E550,
                0x0065_E550,
                0,
                0x0065_E550
            ]
        );
        assert_eq!(R623HA_4410C0_ROW19_TIMER_DUMP, [0u32; 7]);
        assert_eq!(R623HA_4410C0_ROW19_ACTIVE_DUMP, [0u32; 7]);
        assert_eq!(R623HA_4410C0_ROW19_PERIOD_DUMP, [0u32; 7]);
        assert_eq!(R623HA_4410C0_ROW19_STEP_DUMP[0], 0x3C23_D70A);
        assert!((f32::from_bits(R623HA_4410C0_ROW19_STEP_DUMP[0]) - 0.01).abs() < 1e-8);
        // ZF from cmp [eax+0x164], 0x3F800000: 0x2F is the operand's offset.
        assert_eq!(R623HA_CODE[3][0x2F], 0x81);

        let tick = |active: u32, period: u32, t_bits: u32, step_bits: u32| -> u32 {
            if active == 0 || period == 0 {
                return t_bits;
            }
            if (t_bits as i32) <= R623HA_4410C0_ONE_BITS as i32 {
                (f32::from_bits(t_bits) + f32::from_bits(step_bits)).to_bits()
            } else {
                0
            }
        };
        // Captured row-19 object: active=0, period=0 -> returns untouched.
        assert_eq!(
            tick(
                R623HA_4410C0_ROW19_ACTIVE_DUMP[0],
                R623HA_4410C0_ROW19_PERIOD_DUMP[0],
                R623HA_4410C0_ROW19_TIMER_DUMP[0],
                R623HA_4410C0_ROW19_STEP_DUMP[0],
            ),
            R623HA_4410C0_ROW19_TIMER_DUMP[0]
        );
        let step = R623HA_4410C0_ROW19_STEP_DUMP[0];
        assert_eq!(
            tick(1, 1, R623HA_4410C0_ONE_BITS, step),
            (1.0f32 + f32::from_bits(step)).to_bits()
        );
        assert_eq!(tick(1, 1, 0x3F80_0001, step), 0);
        assert_eq!(tick(1, 1, 0x42C8_0000, step), 0);
        assert_eq!(tick(0, 1, 0x3DCC_CCCD, step), 0x3DCC_CCCD);
    }

    #[test]
    fn r623ha_453e60_six_arg_global_store_and_slot_clear() {
        for d in 0..7 {
            // a1, a3, a2, a4 at 0x680F68..74 and a1,a3,a2,a4,a6,a5,a6,a5 at 0x680F78..94
            assert_eq!(R623HA_453E60_BOUNDS_DUMP[d][0], 0);
            assert_eq!(
                R623HA_453E60_COPIES_DUMP[d][0],
                R623HA_453E60_BOUNDS_DUMP[d][0]
            );
            assert_eq!(
                R623HA_453E60_COPIES_DUMP[d][1],
                R623HA_453E60_BOUNDS_DUMP[d][1]
            );
            assert_eq!(
                R623HA_453E60_COPIES_DUMP[d][2],
                R623HA_453E60_BOUNDS_DUMP[d][2]
            );
            assert_eq!(
                R623HA_453E60_COPIES_DUMP[d][3],
                R623HA_453E60_BOUNDS_DUMP[d][3]
            );
            assert_eq!(
                R623HA_453E60_COPIES_DUMP[d][4],
                R623HA_453E60_COPIES_DUMP[d][6]
            );
            assert_eq!(
                R623HA_453E60_COPIES_DUMP[d][5],
                R623HA_453E60_COPIES_DUMP[d][7]
            );
            assert_eq!(R623HA_453E60_COPIES_DUMP[d][4], 0x3B03_55AD);
            assert_eq!(R623HA_453E60_COPIES_DUMP[d][5], 0x3F80_0000);
            assert_eq!(R623HA_453E60_ONE_DUMP[d], 0x3F80_0000);
        }
        assert_eq!(R623HA_453E60_BOUNDS_DUMP[0][1], 0x4570_0000); // 3840.0f
        assert_eq!(f32::from_bits(R623HA_453E60_BOUNDS_DUMP[0][1]), 3840.0);
        assert_eq!(R623HA_453E60_COPIES_DUMP[0][2], 0x42F0_0000); // 120.0f
        assert_eq!(f32::from_bits(R623HA_453E60_COPIES_DUMP[0][2]), 120.0);
        assert!((f32::from_bits(0x3B03_55AD) - 0.002_f32).abs() < 5e-6);
        assert_eq!(f32::from_bits(0x3B03_55AD), 0.002004_008_f32);

        let store =
            |a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32| -> ([u32; 4], [u32; 8], u32) {
                (
                    [a1, a3, a2, a4],
                    [a1, a3, a2, a4, a6, a5, a6, a5],
                    R623HA_453E60_ONE_DUMP[0],
                )
            };
        let (b, cp, one) = store(
            0,
            0x42F0_0000,
            0x4570_0000,
            0x44FF_0000,
            0x3F80_0000,
            0x3B03_55AD,
        );
        assert_eq!(b, R623HA_453E60_BOUNDS_DUMP[0]);
        assert_eq!(cp, R623HA_453E60_COPIES_DUMP[0]);
        assert_eq!(one, R623HA_453E60_ONE_DUMP[0]);

        assert_eq!(R623HA_453E60_TABLE_SLOTS, 70);
        assert_eq!(R623HA_453E60_TABLE_STRIDE, 32);
        assert_eq!(R623HA_453E60_FIRST_DWORD_ZERO_DUMP, [true; 7]);
        assert_eq!(R623HA_CODE[4][0x8B], 0x46);
        assert_eq!(&R623HA_CODE[4][0x91..0x94], &[0xC1, 0xE0, 0x05]);
        assert_eq!(R623HA_CODE[4][0xA3], 0xC2); // ret imm16 follows
        assert_eq!(R623HA_CODE[4][0xA4], 0x18); // ret 0x18: six stdcall args
    }

    #[test]
    fn r623ha_49bd90_level_lookup_and_scan() {
        assert_eq!(R623HA_49BD90_FIXED_VA, 0x007C_4CE4);
        assert_eq!(R623HA_49BD90_ARG_VA, 0x007C_4CEC);
        assert_eq!(R623HA_49BD90_FIXED_DUMP, [0u32; 7]);
        assert_eq!(R623HA_49BD90_ARG_DUMP, [2u32; 7]);
        assert_eq!(R623HA_49BD90_LEVEL_VA, 0x0072_B40C);
        assert_eq!(R623HA_49BD90_INDEX_VA, 0x0072_B410);
        assert_eq!(R623HA_49BD90_LEVEL_DUMP, [0u32; 7]);
        assert_eq!(R623HA_49BD90_INDEX_DUMP, [0u32; 7]);
        assert_eq!(
            R623HA_49BD90_COUNT_PTR_DUMP,
            [
                0x052F_C0C0,
                0x0296_C0C0,
                0x02A1_C0C0,
                0x0298_C0C0,
                0x0296_C0C0,
                0x0296_C0C0,
                0x028E_C0C0
            ]
        );
        assert_eq!(R623HA_49BD90_COUNT_OFF, 10112);
        assert_eq!(R623HA_49BD90_COUNT_DUMP, [10u32; 7]);
        assert_eq!(R623HA_49BD90_CALLBACK_OFF, 0x74);
        assert_eq!(R623HA_49BD90_OUT_WORD_OFF, 0xE8);
        assert_eq!(R623HA_49BD90_FLAG_OFF, 0x320);
        assert_eq!(R623HA_49BD90_FLAG_MASK, 1);
        // sub_52C680(2) == 0, which is the dword_72B410 value seen in all dumps.
        assert_eq!(R623HA_49BD90_INDEX_DUMP[0], 0);
        let v5 = R623HA_49BD90_COUNT_DUMP[0];
        assert_eq!(v5, 10);
        // Scan model: 0x49AA50(i) null breaks with result=i; flag&1 && i>=v4
        // writes (u16)(i-v4+1) to [a1+0xE8] and returns that value.
        let scan = |v5: i32, v4: i32, flags: &[u8]| -> (i32, Option<u16>) {
            for i in 0..v5 {
                match flags.get(i as usize) {
                    None => return (i, None),
                    Some(&f) => {
                        if f & 1 != 0 && i >= v4 {
                            let r = (i - v4 + 1) as u16;
                            return (r as i32, Some(r));
                        }
                    }
                }
            }
            (v5, None)
        };
        assert_eq!(scan(10, 3, &[0, 0, 1, 0]), (4, None));
        assert_eq!(scan(10, 1, &[0, 1, 1]), (1, Some(1)));
        assert_eq!(scan(10, 0, &[0, 0, 0, 1]), (4, Some(4)));
        assert_eq!(scan(10, 0, &[0; 10]), (10, None));
    }

    #[test]
    fn r623ha_5226d0_cached_art_lookup_and_fallback_name() {
        assert_eq!(R623HA_5226D0_COUNT_VA, 0x0086_FA88);
        assert_eq!(R623HA_5226D0_TABLE_VA, 0x0086_FA60);
        assert_eq!(R623HA_5226D0_COUNT_DUMP, [0u32; 7]);
        assert_eq!(R623HA_5226D0_FIRST_PTR_DUMP, [0u32; 7]);
        assert_eq!(R623HA_5226D0_ENTRY_STRIDE, 956);
        assert_eq!(R623HA_5226D0_VALID_OFF, 0x300);
        assert_eq!(R623HA_5226D0_KEY_OFF, 0x1E0);
        assert_eq!(R623HA_5226D0_VALUE_OFF, 0x1E8);
        assert_eq!(R623HA_5226D0_NAME_TABLE_VA, 0x005B_F274);
        assert_eq!(R623HA_5226D0_NAME_STRIDE, 28);
        assert_eq!(R623HA_5226D0_NAMES[0], &b"HayBale\0"[..]);
        assert_eq!(R623HA_5226D0_NAMES[1], &b"Median\0"[..]);
        assert_eq!(R623HA_5226D0_PREFIX_TABLE_VA, 0x005B_D2DC);
        assert_eq!(R623HA_5226D0_PREFIX_SLOT, 3);
        assert_eq!(R623HA_5226D0_PREFIX_VA, 0x0059_BABD);
        assert_eq!(R623HA_5226D0_PREFIX, &b"Data\\GameArt\\\0"[..]);
        assert_eq!(R623HA_5226D0_FMT_VA, 0x0059_ED4F);
        assert_eq!(R623HA_5226D0_FMT, &b"%s%s.art\0"[..]);
        assert_eq!(R623HA_5226D0_BUF_LEN, 0x114);
        assert_eq!(R623HA_5226D0_LOAD_ARG, 0x10);
        let c = R623HA_CODE[6];
        assert_eq!(r623ha_imm32(c, 0x67), 0x005B_F274);
        assert_eq!(r623ha_imm32(c, 0x78), 0x0059_ED4F);
        assert_eq!(c[0x6D], 3);
        assert_eq!(c[0x8C], 0x10);

        let fallback = |index: usize| -> String {
            let name = match index {
                0 => "HayBale",
                1 => "Median",
                other => panic!("unexpected art index {other}"),
            };
            format!("{}{}.art", "Data\\GameArt\\", name)
        };
        assert_eq!(fallback(0), "Data\\GameArt\\HayBale.art");
        assert_eq!(fallback(1), "Data\\GameArt\\Median.art");
        // count==0 means the cached-entry loop is never entered in the dumps.
        assert_eq!(R623HA_5226D0_COUNT_DUMP[0], 0);
        let found = |valid: u32, key: u32, value: u32, want: u32| -> Option<u32> {
            if valid != 0 && key == want {
                Some(value)
            } else {
                None
            }
        };
        assert_eq!(found(1, 7, 0x1234, 7), Some(0x1234));
        assert_eq!(found(0, 7, 0x1234, 7), None);
        assert_eq!(found(1, 8, 0x1234, 7), None);
    }

    #[test]
    fn r623ha_5336c0_min_pow2_clamp() {
        assert_eq!(R623HA_5336C0_MAX, 256);
        assert_eq!(R623HA_5336C0_LADDER, [128, 64, 32, 16, 8, 4, 2, 1]);
        let c = R623HA_CODE[7];
        assert_eq!(r623ha_imm32(c, 0x22), 0x100);
        assert_eq!(r623ha_imm32(c, 0x34), 0x80);
        assert_eq!(c[0x46], 0x40);
        assert_eq!(c[0x55], 0x20);
        assert_eq!(c[0x64], 0x10);
        assert_eq!(c[0x73], 0x08);
        assert_eq!(c[0x82], 0x04);
        assert_eq!(c[0x91], 0x02);

        let pow2 = |x: i32| -> i32 {
            let m = x.min(256);
            if m >= 256 {
                256
            } else if m >= 128 {
                128
            } else if m >= 64 {
                64
            } else if m >= 32 {
                32
            } else if m >= 16 {
                16
            } else if m >= 8 {
                8
            } else if m >= 4 {
                4
            } else if m < 2 {
                1
            } else {
                2
            }
        };
        for a in -4..=300 {
            for b in -4..=300 {
                let got = pow2(a.min(b));
                let m = a.min(b);
                let expect = if m >= 256 {
                    256
                } else {
                    // Largest power of two <= min(a,b), floor(1); not a ceiling.
                    let mut p = 1i32;
                    while p * 2 <= m {
                        p <<= 1;
                    }
                    p
                };
                assert_eq!(got, expect, "a={a} b={b}");
            }
        }
        assert_eq!(pow2(-1), 1);
        assert_eq!(pow2(0), 1);
        assert_eq!(pow2(1), 1);
        assert_eq!(pow2(2), 2);
        assert_eq!(pow2(3), 2);
        assert_eq!(pow2(4), 4);
        assert_eq!(pow2(5), 4);
        assert_eq!(pow2(255), 128);
        assert_eq!(pow2(256), 256);
        assert_eq!(pow2(999), 256);
    }

    #[test]
    fn r623ha_534ba0_tile_copy_bounds() {
        assert_eq!(R623HA_534BA0_PIXELS_OFF, 0x10);
        assert_eq!(R623HA_534BA0_WIDTH_OFF, 4);
        assert_eq!(R623HA_534BA0_HEIGHT_OFF, 6);
        assert_eq!(R623HA_534BA0_CALLER_SRC_BYTES, 1_228_820);
        assert_eq!(R623HA_534BA0_CALLER_SRC_BYTES, 0x0012_C014);
        assert_eq!(R623HA_534BA0_CALLER_DST_BYTES, 0x0004_0000);
        assert_eq!(R623HA_534BA0_TILE, 32);
        assert_eq!(R623HA_534BA0_OCCUPANCY_VA, 0x008A_A490);
        assert_eq!(R623HA_534BA0_OCCUPANCY_LEN, 300);
        assert_eq!(R623HA_534BA0_OCCUPANCY_ALL_ZERO_DUMP, [true; 7]);
        let c = R623HA_CODE[8];
        assert_eq!(c[0x17], 0x10); // add eax, 0x10
        assert_eq!(c[0x23], 0x10); // sar eax, 0x10 (dword@+4>>16)
        assert_eq!(c[0x2F], 0x10); // sar eax, 0x10 (dword@+2>>16)
        assert_eq!(&c[0xA3..0xA5], &[0xC2, 0x04]); // ret 4 (5th arg on stack)

        // Exact port of the nested loop: 32-byte tile at (col, row), zero outside
        // width/height, source rows have width u16 entries and pixels start at +0x10.
        let copy = |w: usize,
                    h: usize,
                    src: &[u16],
                    col: i32,
                    row: i32,
                    size: i32,
                    out_w: usize,
                    out_h: usize|
         -> Vec<u16> {
            let mut dst = vec![0u16; out_w * out_h];
            let mut k = 0usize;
            for i in row..row + size {
                for j in col..col + size {
                    if j >= 0 && i >= 0 && (j as usize) < w && (i as usize) < h {
                        dst[k] = src[j as usize + w * i as usize];
                    }
                    k += 1;
                }
            }
            dst
        };
        let src: Vec<u16> = (1u16..=6).collect(); // 3 x 2, row-major
        let out = copy(3, 2, &src, 0, 0, 3, 3, 3);
        assert_eq!(&out[0..3], &[1, 2, 3]);
        assert_eq!(&out[3..6], &[4, 5, 6]);
        assert_eq!(&out[6..9], &[0, 0, 0]); // row 2 is outside height 2
                                            // Offset tile: only (x=2,y=1) lands inside 3x2; j=3,4 and i>=2 clip to zero.
        let out2 = copy(3, 2, &src, 2, 1, 3, 6, 4);
        assert_eq!(out2.len(), 24);
        assert_eq!(out2[0], 6); // first tile entry is (i=row=1,j=col=2): src[2+3]=src[5]
        let nonzero: Vec<u16> = out2.iter().copied().filter(|&v| v != 0).collect();
        assert_eq!(nonzero, vec![6]);
        assert_eq!(out2.iter().filter(|&&v| v == 6).count(), 1);
        // The occupancy grid is empty in all seven captures, so sub_534D90 would
        // return 0 and the caller would never reach sub_534BA0 there.
        assert_eq!(R623HA_534BA0_OCCUPANCY_ALL_ZERO_DUMP[0], true);
    }

    #[test]
    fn r623ha_57ca4c_prime_bands_fade_and_clear() {
        assert_eq!(R623HA_57CA4C_SCALE_BITS, 0x3DCC_CCCD);
        assert_eq!(f32::from_bits(R623HA_57CA4C_SCALE_BITS), 0.1f32);
        assert_eq!(R623HA_57CA4C_MUL_BITS, 0x3FE6_6666_6666_6666);
        assert_eq!(f64::from_bits(R623HA_57CA4C_MUL_BITS), 0.7f64);
        assert_eq!(R623HA_57CA4C_PRIMES, [2207, 1543, 1087, 757]);
        assert_eq!(
            R623HA_57CA4C_BLOCK_STARTS_DUMP[0],
            R623HA_57CA4C_CLEAR_START
        );
        for i in 0..4 {
            assert_eq!(
                R623HA_57CA4C_BLOCK_ENDS_DUMP[i] + 4 - R623HA_57CA4C_BLOCK_STARTS_DUMP[i],
                R623HA_57CA4C_BLOCK_BYTES[i]
            );
            assert_eq!(
                R623HA_57CA4C_BLOCK_BYTES[i],
                R623HA_57CA4C_PRIMES[i] as u32 * 4
            );
        }
        assert_eq!(R623HA_57CA4C_CLEAR_BYTES, 11200 * 4);
        assert_eq!(R623HA_57CA4C_CLEAR_ZERO_DUMP, [true; 7]);
        assert_eq!(
            R623HA_57CA4C_PREV_DWORD_NONZERO_DUMP,
            [true, true, true, true, true, false, true]
        );
        assert_eq!(R623HA_57CA4C_ZERO_SLOT_NONZERO_DUMP, [false; 7]);
        assert!(R623HA_57CA4C_DIALOG_ALL_ZERO);
        for i in 0..4 {
            assert_eq!(
                (1.0f32 - f32::from_bits(R623HA_57CA4C_FADE_IN_BITS[i])).to_bits(),
                R623HA_57CA4C_FADE_OUT_BITS[i]
            );
        }
        assert_eq!(R623HA_57CA4C_FADE_IN_BITS[0], 0x0000_0000);
        assert_eq!(R623HA_57CA4C_FADE_IN_BITS[1], 0x3F40_0000); // 0.75f
        assert_eq!(f32::from_bits(R623HA_57CA4C_FADE_IN_BITS[1]), 0.75f32);

        fn next_prime(mut i: i32) -> i32 {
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
                i += 1;
            }
        }
        let primes_for = |a1: i32| -> [i32; 4] {
            let mut v = f32::from_bits(R623HA_57CA4C_SCALE_BITS);
            let mut out = [0i32; 4];
            for k in 0..4 {
                out[k] = next_prime((a1 as f64 * v as f64) as i32);
                v = (v as f64 * f64::from_bits(R623HA_57CA4C_MUL_BITS)) as f32;
            }
            out
        };
        assert_eq!(primes_for(22042), R623HA_57CA4C_PRIMES);
        for a1 in R623HA_57CA4C_A1_LO..=R623HA_57CA4C_A1_HI {
            assert_eq!(primes_for(a1), R623HA_57CA4C_PRIMES, "a1={a1}");
        }
        assert_ne!(primes_for(R623HA_57CA4C_A1_LO - 1), R623HA_57CA4C_PRIMES);
        assert_ne!(primes_for(R623HA_57CA4C_A1_HI + 1), R623HA_57CA4C_PRIMES);
        assert_eq!(R623HA_57CA4C_A1_LO, 22040);
        assert_eq!(R623HA_57CA4C_A1_HI, 22057);
        // Loop's cleared window starts one dword above 0xA133BC (the decompiled
        // loop starts at 0xA133C0 because edx is pre-incremented by 4).
        assert_eq!(R623HA_CODE[9][0x21], 0xAF); // cmp edx, 0xAF00
        assert_eq!(R623HA_CODE[9][0x22], 0x00);
        assert_eq!(&R623HA_CODE[9][0x0D..0x11], &[0xCD, 0xCC, 0xCC, 0x3D]);
    }

    #[test]
    fn r623ha_489c70_line_span_and_origin_bias() {
        assert_eq!(R623HA_489C70_START_OFF, 0x0C);
        assert_eq!(R623HA_489C70_SPAN_OFF, 0x58);
        assert_eq!(R623HA_489C70_FLAGS_OFF, 0x0B);
        assert_eq!(R623HA_489C70_FLAG_BIT, 2);
        assert_eq!(R623HA_489C70_PAIR_OFF, 0xDC);
        assert_eq!(R623HA_489C70_PAIR_BIAS_OFF, 0x10);
        assert_eq!(R623HA_489C70_DIVISOR_OFF, 0x10);
        assert_eq!(R623HA_489C70_SHIFT, 16);
        assert_eq!(R623HA_489C70_FAIL, -1);
        assert_eq!(
            R623HA_489C70_TEXT_X_DUMP,
            [0x16D, 0x16D, 0x16D, 0x16D, 0x16D, 0x167, 0x38]
        );
        assert_eq!(
            R623HA_489C70_TEXT_Y_DUMP,
            [0x1CC, 0x1CC, 0x1CC, 0x1CC, 0x1CC, 0xCA, 0x67]
        );
        let index = |start: u32, span: u32, flags: u8, bias: i32, divisor: i32, a2: i32| -> i32 {
            let base = (start as i32) >> R623HA_489C70_SHIFT;
            if base > a2 {
                return -1;
            }
            if base + ((span as i32) >> R623HA_489C70_SHIFT) < a2 {
                return -1;
            }
            let mut v6 = base;
            if flags & R623HA_489C70_FLAG_BIT == 0 {
                v6 += bias;
            }
            if a2 - v6 >= 0 {
                (a2 - v6) / divisor
            } else {
                -1
            }
        };
        let start = 5 << 16;
        let span = 16 << 16; // span end = base + 16 = 21
        assert_eq!(index(start, span, 0, 1, 3, 4), -1);
        assert_eq!(index(start, span, 0, 1, 3, 5), -1); // 5 - (5+1) < 0
        assert_eq!(index(start, span, 0, 1, 3, 6), 0);
        assert_eq!(index(start, span, 0, 1, 3, 9), 1);
        assert_eq!(index(start, span, 0, 1, 3, 12), 2);
        assert_eq!(index(start, span, 0, 1, 3, 20), 4);
        assert_eq!(index(start, span, 0, 1, 3, 21), 5); // base+span is inclusive
        assert_eq!(index(start, span, 0, 1, 3, 22), -1); // beyond base+span
        assert_eq!(index(start, span, 2, 1, 3, 5), 0);
        assert_eq!(index(start, span, 2, 1, 3, 8), 1);
        assert_eq!(index(start, span, 2, 1, 3, 21), 5);
        assert_eq!(index(start, span, 2, 1, 3, 22), -1);
        assert_eq!(index(start, span, 2, 1, 3, 4), -1);
        // Flags bit 2 skips the +0x10 bias; divisor is dword[*(a1+0xDC)+0x10].
        assert_eq!(R623HA_CODE[10][0x71], 0x02);
        assert_eq!(R623HA_CODE[10][0xA1], 0x10);
    }

    #[test]
    fn r623ha_4e6e00_slot_setup_and_30px_level() {
        assert_eq!(R623HA_4E6E00_SEED_DUMP, [24u32; 7]);
        assert_eq!(R623HA_4E6E00_TOTAL_DUMP, [40u32; 7]);
        assert_eq!(R623HA_4E6E00_STEP_DUMP, [0x4110_0000; 7]);
        assert_eq!(R623HA_4E6E00_MUL_BITS, 0x3FE8_0000_0000_0000);
        assert_eq!(f64::from_bits(R623HA_4E6E00_MUL_BITS), 0.75f64);
        assert_eq!(f32::from_bits(R623HA_4E6E00_STEP_DUMP[0]), 9.0f32);
        assert_eq!(
            (R623HA_4E6E00_TOTAL_DUMP[0] as f64 * f64::from_bits(R623HA_4E6E00_MUL_BITS)) as i32,
            R623HA_4E6E00_LEVEL_I
        );
        assert_eq!(R623HA_4E6E00_LEVEL_I, 30);
        assert_eq!(R623HA_4E6E00_SLOT_VA, 0x0081_B00C);
        assert_eq!(R623HA_4E6E00_SLOT_COUNT, 240);
        assert_eq!(R623HA_4E6E00_SLOT_STRIDE, 48);
        assert_eq!(R623HA_4E6E00_SLOT_USED_DUMP, [0u32; 7]);
        assert_eq!(
            R623HA_4E6E00_SLOT_VA + R623HA_4E6E00_SLOT_STRIDE as u32 * 239,
            R623HA_4E6E00_LAST_SLOT_VA
        );
        assert_eq!(R623HA_4E6E00_LAST_SLOT_VA, 0x0081_DCDC);
        assert_eq!(R623HA_4E6E00_CURRENT_DUMP, [0u32; 7]);
        // First free slot search leaves v2 = last slot = 0x81DCDC in the dumps.
        let slot = |table: &[u32; 240]| -> Option<usize> {
            let mut v2 = None;
            for (i, &v) in table.iter().enumerate() {
                if v == 0 {
                    v2 = Some(i);
                }
            }
            v2
        };
        assert_eq!(slot(&[0u32; 240]), Some(239));
        assert_eq!(0x81B00C + slot(&[0u32; 240]).unwrap() * 48, 0x81DCDC);
        let mut one_used = [0u32; 240];
        one_used[239] = 1;
        assert_eq!(slot(&one_used), Some(238));
        // Record layout: [0]=seed, [4]=1, [8]=0, [0xC]=a4, [0x10..18]=a1..a3,
        // [0x1C]+=sub_4E6C30 return, [0x20]=next slot pointer.
        let rec = |a1: u32, a2: u32, a3: u32, a4: u32, seed: u32| -> [u32; 8] {
            [seed, 1, 0, a4, a1, a2, a3, 0]
        };
        assert_eq!(
            rec(0x100, 0x200, 0x300, 0x400, 24),
            [24, 1, 0, 0x400, 0x100, 0x200, 0x300, 0]
        );
    }

    #[test]
    fn r623ha_4eb050_mode1_parse_then_map() {
        assert_eq!(R623HA_4EB0_MODE_VA, 0x0082_650C);
        assert_eq!(R623HA_4EB0_MODE_DUMP, [1u16; 7]);
        assert_eq!(R623HA_4EB0_STATUS_VA, 0x005B_CFB0);
        assert_eq!(R623HA_4EB0_STATUS_DUMP, [1u32; 7]);
        assert_eq!(R623HA_4EB0_ID_DUMP, [0u32; 7]);
        assert_eq!(R623HA_4EB0_A_DUMP, [0u32; 7]);
        assert_eq!(R623HA_4EB0_B_DUMP, [0u32; 7]);
        assert_eq!(R623HA_4EB0_C_DUMP, [0u32; 7]);
        assert_eq!(R623HA_4EB0_OFF_ID, 1);
        assert_eq!(R623HA_4EB0_OFF_A, 4);
        assert_eq!(R623HA_4EB0_OFF_B, 2);
        assert_eq!(R623HA_4EB0_OFF_C, 3);
        assert_eq!(R623HA_4EB0_OFF_TAG, 8);
        assert_eq!(R623HA_4EB0_MAP_TABLE_VA, 0x0068_A15C);
        assert_eq!(R623HA_4EB0_MAP_TABLE_FIRST3_DUMP, [-1, 7, 11]);
        assert_eq!(R623HA_4EB0_MAP_LIMIT, 49);
        assert_eq!(
            R623HA_DIRECT_CALLS[12],
            &[(0x75, 0x0047_3410), (0x9E, 0x004E_B210)][..]
        );
        let c = R623HA_CODE[12];
        assert_eq!(&c[0x20..0x22], &[0x0C, 0x65]);

        let map = |id: i32| -> i32 {
            if id < 0 {
                -1
            } else if id <= R623HA_4EB0_MAP_LIMIT {
                match id {
                    0 => -1,
                    1 => 7,
                    2 => 11,
                    _ => 0,
                }
            } else {
                -1
            }
        };
        assert_eq!(map(0), -1);
        assert_eq!(map(1), 7);
        assert_eq!(map(2), 11);
        assert_eq!(map(50), -1);
        // Captured mode==1 goes through the field-copy path in sub_4EB050.
        let f050 = |word: u16, id: i32| -> &'static str {
            if word != 0 {
                if map(id) == -1 {
                    "copy;sub_4EB210(status,0,tag)"
                } else {
                    "copy;status=1"
                }
            } else {
                "status=1;no copy"
            }
        };
        assert_eq!(f050(0, 0), "status=1;no copy");
        assert_eq!(f050(1, 0), "copy;sub_4EB210(status,0,tag)");
        assert_eq!(f050(1, 1), "copy;status=1");
        assert_eq!(
            f050(R623HA_4EB0_MODE_DUMP[0], R623HA_4EB0_ID_DUMP[0] as i32),
            "copy;sub_4EB210(status,0,tag)"
        );
    }

    #[test]
    fn r623ha_4eb100_mode1_early_status() {
        assert_eq!(R623HA_4EB0_MODE_DUMP, [1u16; 7]);
        assert_eq!(R623HA_4EB0_STATUS_DUMP, [1u32; 7]);
        assert_eq!(
            R623HA_DIRECT_CALLS[13],
            &[(0x75, 0x0047_3410), (0x9E, 0x004E_B210)][..]
        );
        // Only the +0x25 conditional jump differs from sub_4EB050: jne vs je.
        let a = R623HA_CODE[12];
        let b = R623HA_CODE[13];
        let differing: Vec<usize> = (0..167).filter(|&i| a[i] != b[i]).collect();
        assert_eq!(differing, [0x25, 0x76, 0x77, 0x9F, 0xA0]);
        assert_eq!(b[0x25], 0x74);
        assert_eq!(b[0x26], 0x0E);
        assert_eq!(&b[0x20..0x22], &[0x0C, 0x65]);

        let f100 = |word: u16, mapped: i32| -> &'static str {
            if word != 0 {
                "status=1;early return"
            } else if mapped == -1 {
                "copy;sub_4EB210(status,0,tag)"
            } else {
                "copy;status=1"
            }
        };
        assert_eq!(f100(1, -1), "status=1;early return");
        assert_eq!(f100(0, -1), "copy;sub_4EB210(status,0,tag)");
        assert_eq!(f100(0, 7), "copy;status=1");
        assert_eq!(f100(R623HA_4EB0_MODE_DUMP[0], -1), "status=1;early return");
    }
}
