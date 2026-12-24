//! Round 621 Batch GO -- dump-numeric alignment of 14 functions (123-125 B).
//!
//! Evidence: every code byte, direct `call rel32` target and immediate below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! The dump globals/tables quoted in the tests were read through the same kit.

#![allow(dead_code)]

pub const R621GO_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R621GO_NAMES: [&str; 14] = [
    "sub_53B040",
    "sub_553880",
    "sub_568CB8",
    "sub_568D33",
    "sub_5701E0",
    "sub_409F60",
    "sub_460D30",
    "sub_488F30",
    "sub_4D1BC0",
    "sub_518330",
    "sub_522EF0",
    "sub_525100",
    "sub_44F750",
    "sub_47A070",
];

pub const R621GO_EAS: [u32; 14] = [
    0x0053B040, 0x00553880, 0x00568CB8, 0x00568D33, 0x005701E0, 0x00409F60, 0x00460D30, 0x00488F30,
    0x004D1BC0, 0x00518330, 0x00522EF0, 0x00525100, 0x0044F750, 0x0047A070,
];

pub const R621GO_SIZES: [u16; 14] = [
    123, 123, 123, 123, 123, 124, 124, 124, 124, 124, 124, 124, 125, 125,
];

pub const R621GO_CODE_SHA256: [&str; 14] = [
    "942ea5262de92d0439bd645e107e0bfc7dd767801494bcacd6fbc102bc2a6846",
    "f819e96162291422b600cf5044dc73c1b89082449de7431330989f98a94e9edd",
    "892bc6ccbd952416df0c01228576213c5a5389c85153744a9c8ecdf5116d27ad",
    "7d6cf91f5560b74ab64176707b87e9a555f58d429a608c340bd83d8eda8ea096",
    "c317ac651a97c3f9ca52e53053cbfce99ab4dc527e89497b6306bbbbede611c9",
    "8d6e107c38ce854f1ca7de100aea74151c47b880cd3738d233db82cec9134e2b",
    "cb08fdd1ad528baca67b2583acee01b30446281532e767f936003ea8dda08ec2",
    "1164e07da08068839aa07e79de888dc050e618c922937e7384c3cdfac9625e5e",
    "6fe20f2457712f5b15238d1ed2490aee3d90f4e9b4412730999b6c050e619066",
    "4241462ee089a16316e732c0f5475a0b54fd57cabb53aefe6ca9c4cf43cfeb9e",
    "5ddbd30d326db1ddb983604f5b613ce44c19e0701f9877eaad13c4f36667d07f",
    "6b63cd4a9d9d493e57981d659d2936f1f167a40fb37f31d79227768238aba316",
    "150acea2b2ec9a36fdce43257dd7bf9d7e3914f46d85b5a0cfada8c1f275def3",
    "a23ab93bbb43daa57ba6a05f0bb76d8914ed124c33b4581ea9e4d263c1e97801",
];

pub const R621GO_CODE_FNV64: [u64; 14] = [
    0x9D84013CFE56409A,
    0xCAB1EF16F928782C,
    0xB825BA6C21521146,
    0x528DA034BAF27116,
    0x6950203E5DFB11E8,
    0x408D9E72F6494CD0,
    0x60E3664DF151CE27,
    0xA96D185F27917EB5,
    0xD7B7FD6E61181D5F,
    0x1D066BA0ED6978B6,
    0xD548878939248DBF,
    0x1BE7C746636F359E,
    0x2DD960BF18F5A5FB,
    0x167D23CC20DF9B4F,
];

pub const R621GO_CODE: [&[u8]; 14] = [
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x8B, 0x0D, 0x8C, 0xF0, 0x8A, 0x00,
        0x8B, 0x11, 0x8D, 0x04, 0xD5, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xBA, 0x90, 0xF0, 0x8A,
        0x00, 0xC1, 0xE0, 0x05, 0x01, 0xC2, 0x89, 0x55, 0xF8, 0x8B, 0x11, 0x85, 0xD2, 0x75, 0x04,
        0x31, 0xDB, 0xEB, 0x3C, 0x8B, 0x45, 0xF8, 0xE8, 0xB7, 0xA4, 0xFA, 0xFF, 0x83, 0xE8, 0x08,
        0x89, 0x45, 0xFC, 0x8B, 0x45, 0xF8, 0x8B, 0x80, 0x10, 0x01, 0x00, 0x00, 0x3B, 0x45, 0xFC,
        0x7D, 0x07, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x02, 0x31, 0xC0, 0x8B, 0x55, 0xF8, 0x83,
        0xBA, 0x10, 0x01, 0x00, 0x00, 0x00, 0x7E, 0x07, 0xBA, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x02,
        0x31, 0xD2, 0x89, 0xC3, 0x31, 0xC0, 0xE8, 0x6C, 0x4D, 0xF2, 0xFF, 0x89, 0xEC, 0x5D, 0x5A,
        0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x55, 0x89, 0xE5, 0x89, 0xC1, 0x85, 0xC0, 0x75, 0x08, 0x89, 0xEC,
        0x5D, 0x5E, 0x5A, 0x59, 0x5B, 0xC3, 0x8B, 0x40, 0x04, 0xC1, 0xE0, 0x05, 0x83, 0xC0, 0x03,
        0x24, 0xFC, 0x89, 0xC2, 0xE8, 0x89, 0x95, 0x01, 0x00, 0x39, 0xC2, 0x73, 0x4C, 0x8B, 0x41,
        0x04, 0xC1, 0xE0, 0x05, 0x83, 0xC0, 0x03, 0x24, 0xFC, 0x50, 0xE8, 0xC4, 0x95, 0x01, 0x00,
        0x8B, 0x41, 0x04, 0xC1, 0xE0, 0x05, 0x83, 0xC0, 0x03, 0x24, 0xFC, 0x29, 0xC4, 0x89, 0xE6,
        0x89, 0xF2, 0x8B, 0x59, 0x04, 0x8B, 0x41, 0x08, 0xC1, 0xE3, 0x05, 0xE8, 0x85, 0x4D, 0xFF,
        0xFF, 0x8B, 0x1D, 0x64, 0x44, 0x5C, 0x00, 0x8B, 0x51, 0x04, 0x8B, 0x01, 0x89, 0xD9, 0x89,
        0xF3, 0xE8, 0xA1, 0xF6, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x5E, 0x5A, 0x59, 0x5B, 0xC3, 0x31,
        0xF6, 0xEB, 0xD0,
    ],
    &[
        0x51, 0x56, 0xF7, 0xC2, 0x02, 0x00, 0x00, 0x00, 0x74, 0x23, 0x83, 0xFB, 0x01, 0x7C, 0x1E,
        0x66, 0x8B, 0x08, 0x8D, 0x40, 0x02, 0x89, 0xCE, 0x81, 0xE1, 0xC0, 0xFF, 0x00, 0x00, 0xD1,
        0xE9, 0x83, 0xE6, 0x1F, 0x09, 0xF1, 0x83, 0xEB, 0x01, 0x66, 0x89, 0x0A, 0x8D, 0x52, 0x02,
        0x83, 0xEB, 0x02, 0x78, 0x21, 0x8B, 0x08, 0x8D, 0x40, 0x04, 0x89, 0xCE, 0x81, 0xE1, 0xC0,
        0xFF, 0xC0, 0xFF, 0xD1, 0xE9, 0x81, 0xE6, 0x1F, 0x00, 0x1F, 0x00, 0x09, 0xF1, 0x83, 0xEB,
        0x02, 0x89, 0x0A, 0x8D, 0x52, 0x04, 0x79, 0xDF, 0x83, 0xC3, 0x01, 0x78, 0x20, 0x66, 0x8B,
        0x08, 0x8D, 0x40, 0x02, 0x89, 0xCE, 0x81, 0xE1, 0xC0, 0xFF, 0x00, 0x00, 0xD1, 0xE9, 0x83,
        0xE6, 0x1F, 0x09, 0xF1, 0x83, 0xEB, 0x01, 0x66, 0x89, 0x0A, 0x8D, 0x52, 0x02, 0x79, 0xE0,
        0x5E, 0x59, 0xC3,
    ],
    &[
        0x51, 0x56, 0xF7, 0xC2, 0x02, 0x00, 0x00, 0x00, 0x74, 0x23, 0x83, 0xFB, 0x01, 0x7C, 0x1E,
        0x66, 0x8B, 0x08, 0x8D, 0x40, 0x02, 0x89, 0xCE, 0x81, 0xE1, 0xE0, 0x7F, 0x00, 0x00, 0x01,
        0xC9, 0x83, 0xE6, 0x1F, 0x09, 0xF1, 0x83, 0xEB, 0x01, 0x66, 0x89, 0x0A, 0x8D, 0x52, 0x02,
        0x83, 0xEB, 0x02, 0x78, 0x21, 0x8B, 0x08, 0x8D, 0x40, 0x04, 0x89, 0xCE, 0x81, 0xE1, 0xE0,
        0x7F, 0xE0, 0x7F, 0x01, 0xC9, 0x81, 0xE6, 0x1F, 0x00, 0x1F, 0x00, 0x09, 0xF1, 0x83, 0xEB,
        0x02, 0x89, 0x0A, 0x8D, 0x52, 0x04, 0x79, 0xDF, 0x83, 0xC3, 0x01, 0x78, 0x20, 0x66, 0x8B,
        0x08, 0x8D, 0x40, 0x02, 0x89, 0xCE, 0x81, 0xE1, 0xE0, 0x7F, 0x00, 0x00, 0x01, 0xC9, 0x83,
        0xE6, 0x1F, 0x09, 0xF1, 0x83, 0xEB, 0x01, 0x66, 0x89, 0x0A, 0x8D, 0x52, 0x02, 0x79, 0xE0,
        0x5E, 0x59, 0xC3,
    ],
    &[
        0x56, 0x57, 0x55, 0x89, 0xC5, 0x89, 0xD6, 0x89, 0xCF, 0x05, 0x8C, 0x00, 0x00, 0x00, 0xE8,
        0xDD, 0xDD, 0xFF, 0xFF, 0x31, 0xD2, 0x89, 0xC1, 0x85, 0xC0, 0x75, 0x08, 0x89, 0xD0, 0x5D,
        0x5F, 0x5E, 0xC2, 0x04, 0x00, 0x8B, 0x54, 0x24, 0x10, 0x42, 0x89, 0x50, 0x24, 0x8B, 0x50,
        0x1C, 0x88, 0x1A, 0x8B, 0x5C, 0x24, 0x10, 0x8B, 0x50, 0x20, 0x89, 0xF8, 0xE8, 0x42, 0x84,
        0xFD, 0xFF, 0x85, 0xF6, 0x75, 0x35, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0x41, 0x18, 0x85,
        0xC0, 0x75, 0x08, 0x8D, 0x79, 0x04, 0xA5, 0xA5, 0xA5, 0xA5, 0xA5, 0x8D, 0x85, 0xC4, 0x00,
        0x00, 0x00, 0x89, 0xCA, 0xE8, 0xED, 0xDC, 0xFF, 0xFF, 0x8B, 0x45, 0x2C, 0x8B, 0x54, 0x24,
        0x10, 0xE8, 0x91, 0x67, 0xFD, 0xFF, 0x89, 0xD0, 0x5D, 0x5F, 0x5E, 0xC2, 0x04, 0x00, 0x31,
        0xC0, 0xEB, 0xCC,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x89, 0x45, 0xEC, 0x89, 0x55, 0xF0, 0x89, 0x5D, 0xF4,
        0x31, 0xD2, 0x89, 0x55, 0xF8, 0xC7, 0x45, 0xFC, 0x0F, 0x00, 0x00, 0x00, 0xEB, 0x17, 0x8B,
        0x45, 0xFC, 0xC1, 0xE0, 0x05, 0x8B, 0x80, 0x88, 0xBC, 0x5A, 0x00, 0x3B, 0x45, 0xF0, 0x74,
        0x17, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xC1, 0xE0, 0x05, 0x83, 0xB8,
        0x84, 0xBC, 0x5A, 0x00, 0x00, 0x74, 0xDA, 0xEB, 0x30, 0x8B, 0x55, 0xF4, 0x8B, 0x45, 0xFC,
        0xC1, 0xE0, 0x05, 0x8B, 0x80, 0x80, 0xBC, 0x5A, 0x00, 0xE8, 0xC7, 0xD5, 0x13, 0x00, 0x85,
        0xC0, 0x75, 0x02, 0xEB, 0xCF, 0x8B, 0x55, 0xF8, 0xC1, 0xE2, 0x02, 0x03, 0x55, 0xEC, 0x8B,
        0x45, 0xFC, 0x89, 0x02, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0xEB, 0xB9, 0x8B, 0x45, 0xF8,
        0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x31, 0xD2, 0x89, 0x55, 0xFC, 0xEB, 0x06,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x3B, 0x05, 0xD8, 0x1D, 0x68, 0x00,
        0x7D, 0x3E, 0x8B, 0x45, 0xFC, 0x8B, 0x04, 0x85, 0xD4, 0x1D, 0x68, 0x00, 0x83, 0xB8, 0x4C,
        0x04, 0x00, 0x00, 0x00, 0x74, 0xDC, 0x8B, 0x45, 0xFC, 0x8B, 0x04, 0x85, 0xD4, 0x1D, 0x68,
        0x00, 0x8B, 0x80, 0x4C, 0x04, 0x00, 0x00, 0xE8, 0xD8, 0xF0, 0x08, 0x00, 0x8B, 0x45, 0xFC,
        0x8B, 0x04, 0x85, 0xD4, 0x1D, 0x68, 0x00, 0xC7, 0x80, 0x4C, 0x04, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0xEB, 0xB1, 0x8B, 0x3D, 0xDC, 0x1D, 0x68, 0x00, 0x85, 0xFF, 0x74, 0x0E, 0x89,
        0xF8, 0xE8, 0x91, 0x4D, 0x0E, 0x00, 0x31, 0xC0, 0xA3, 0xDC, 0x1D, 0x68, 0x00, 0x89, 0xEC,
        0x5D, 0x5F, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x18, 0x89, 0x45, 0xE8, 0x89, 0x55, 0xEC, 0x89, 0x5D, 0xF0,
        0x8B, 0x45, 0xEC, 0xC7, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0x31, 0xD2, 0x89, 0x55, 0xFC, 0xEB,
        0x06, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x8B, 0x45, 0xE8, 0xE8, 0xF3, 0xEC, 0xFF, 0xFF,
        0x3B, 0x45, 0xFC, 0x7E, 0x44, 0x8B, 0x55, 0xFC, 0x8B, 0x45, 0xE8, 0xE8, 0xE3, 0xF4, 0xFF,
        0xFF, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x00, 0x7C, 0x30, 0x8B, 0x55, 0xF8, 0x8B, 0x45,
        0xE8, 0xE8, 0x0F, 0xF5, 0xFF, 0xFF, 0x89, 0x45, 0xF4, 0x83, 0x7D, 0xF4, 0x00, 0x74, 0x1C,
        0x8B, 0x45, 0xF0, 0x8B, 0x55, 0xF4, 0x3B, 0x42, 0x08, 0x75, 0xBA, 0x8B, 0x45, 0xFC, 0x8B,
        0x55, 0xEC, 0x89, 0x02, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3, 0x31, 0xC0,
        0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x55, 0x89, 0xE5, 0xF6, 0x05, 0xC0, 0x87, 0x82, 0x00, 0x01, 0x74,
        0x0C, 0xC7, 0x05, 0xD4, 0xBA, 0x7C, 0x00, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x5A, 0xE8, 0x8F,
        0xFF, 0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x2E, 0x8B, 0x0D, 0xD4, 0xBA, 0x7C, 0x00, 0x85, 0xC9,
        0x75, 0x47, 0x51, 0x68, 0xDC, 0xBA, 0x7E, 0x00, 0x8B, 0x1D, 0xD8, 0xBA, 0x7C, 0x00, 0x53,
        0xBE, 0x01, 0x00, 0x00, 0x00, 0xFF, 0x15, 0x04, 0x80, 0x9E, 0x00, 0x89, 0x35, 0xD4, 0xBA,
        0x7C, 0x00, 0x5D, 0x5E, 0x5A, 0x59, 0x5B, 0xC3, 0x83, 0x3D, 0xD4, 0xBA, 0x7C, 0x00, 0x00,
        0x74, 0x1A, 0x50, 0x68, 0xDC, 0xBA, 0x7C, 0x00, 0xA1, 0xD8, 0xBA, 0x7C, 0x00, 0x50, 0xFF,
        0x15, 0x04, 0x80, 0x9E, 0x00, 0x31, 0xD2, 0x89, 0x15, 0xD4, 0xBA, 0x7C, 0x00, 0x5D, 0x5E,
        0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x08, 0x01, 0x00, 0x00, 0x89,
        0x45, 0xFC, 0x31, 0xD2, 0x89, 0x55, 0xF8, 0xBB, 0x00, 0x01, 0x00, 0x00, 0x8D, 0x85, 0xF8,
        0xFE, 0xFF, 0xFF, 0xE8, 0xBA, 0xE8, 0x02, 0x00, 0x8B, 0x75, 0xFC, 0xB9, 0x28, 0x00, 0x00,
        0x00, 0x8D, 0xBD, 0xF8, 0xFE, 0xFF, 0xFF, 0x83, 0xC6, 0x2C, 0x57, 0x89, 0xC8, 0xC1, 0xE9,
        0x02, 0xF2, 0xA5, 0x8A, 0xC8, 0x80, 0xE1, 0x03, 0xF2, 0xA4, 0x5F, 0x8D, 0x85, 0xF8, 0xFE,
        0xFF, 0xFF, 0x50, 0x68, 0x5D, 0x36, 0x85, 0x00, 0xFF, 0x15, 0xB8, 0x5F, 0x82, 0x00, 0x83,
        0xC4, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xFC, 0x83, 0x78, 0x54, 0x00, 0x74, 0x0B, 0x8B,
        0x45, 0xF8, 0x31, 0xD2, 0x8B, 0x75, 0xFC, 0xFF, 0x56, 0x54, 0x89, 0xEC, 0x5D, 0x5F, 0x5E,
        0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x52, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x18, 0x89, 0xF2, 0x8D, 0x7D, 0xE8, 0xBE,
        0x58, 0x90, 0x82, 0x00, 0xA5, 0xA5, 0x31, 0xC9, 0x89, 0x4D, 0xFC, 0xC7, 0x45, 0xF8, 0xAC,
        0xE3, 0x87, 0x00, 0xEB, 0x20, 0x8B, 0x45, 0xF8, 0x8B, 0x30, 0x8B, 0x45, 0xEC, 0x89, 0x30,
        0x8B, 0x45, 0xF8, 0x8B, 0x40, 0x04, 0x89, 0x45, 0xEC, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC,
        0x8B, 0x45, 0xF8, 0x83, 0x6D, 0xF8, 0x08, 0x81, 0x7D, 0xFC, 0x40, 0x06, 0x00, 0x00, 0x7D,
        0x18, 0x8B, 0x45, 0xF8, 0x83, 0x38, 0x00, 0x74, 0xE2, 0x83, 0x7D, 0xE8, 0x00, 0x75, 0xC9,
        0x8B, 0x45, 0xF8, 0x8B, 0x00, 0x89, 0x45, 0xE8, 0xEB, 0xC9, 0x8D, 0x7D, 0xF0, 0x8D, 0x75,
        0xE8, 0xA5, 0xA5, 0x8D, 0x75, 0xF0, 0x89, 0xD7, 0xA5, 0xA5, 0x89, 0xD0, 0x89, 0xEC, 0x5D,
        0x5F, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x31, 0xD2, 0x89, 0x55, 0xFC,
        0xEB, 0x06, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x02, 0x7D, 0x2C, 0x8B,
        0x45, 0xFC, 0x31, 0xF6, 0x89, 0x34, 0x85, 0x5C, 0xEE, 0x87, 0x00, 0x8B, 0x45, 0xFC, 0x89,
        0x34, 0xC5, 0x18, 0xF3, 0x87, 0x00, 0x8B, 0x45, 0xFC, 0x89, 0x34, 0x85, 0x74, 0xEE, 0x87,
        0x00, 0x8B, 0x45, 0xFC, 0x89, 0x34, 0x85, 0x84, 0xEE, 0x87, 0x00, 0xEB, 0xC8, 0x31, 0xDB,
        0xB9, 0xA0, 0x86, 0x01, 0x00, 0x89, 0x1D, 0x68, 0xEE, 0x87, 0x00, 0x89, 0x1D, 0x80, 0xEE,
        0x87, 0x00, 0x89, 0x1D, 0x40, 0xF3, 0x87, 0x00, 0x89, 0x1D, 0x38, 0xF3, 0x87, 0x00, 0x89,
        0x0D, 0xB4, 0xF2, 0x5B, 0x00, 0x89, 0x1D, 0x7C, 0xEE, 0x87, 0x00, 0x89, 0xEC, 0x5D, 0x5E,
        0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x90, 0x00, 0x00, 0x00, 0x81, 0xED,
        0x82, 0x00, 0x00, 0x00, 0x89, 0x45, 0x7E, 0xC6, 0x45, 0xF2, 0x0D, 0x83, 0x7D, 0x7E, 0x00,
        0x74, 0x51, 0xC7, 0x45, 0xF6, 0x03, 0x00, 0x00, 0x00, 0x8B, 0x55, 0x7E, 0xBB, 0x78, 0x00,
        0x00, 0x00, 0x8D, 0x45, 0x05, 0xE8, 0x99, 0xD8, 0x0F, 0x00, 0x30, 0xD2, 0x88, 0x55, 0x7D,
        0xBE, 0x86, 0x34, 0x59, 0x00, 0x8D, 0x7D, 0xFA, 0x57, 0x8A, 0x06, 0x88, 0x07, 0x3C, 0x00,
        0x74, 0x10, 0x8A, 0x46, 0x01, 0x83, 0xC6, 0x02, 0x88, 0x47, 0x01, 0x83, 0xC7, 0x02, 0x3C,
        0x00, 0x75, 0xE8, 0x5F, 0x8D, 0x45, 0xF2, 0xBB, 0x01, 0x00, 0x00, 0x00, 0xE8, 0xC5, 0x04,
        0x00, 0x00, 0x89, 0x1D, 0x6C, 0x61, 0x67, 0x00, 0x8D, 0xA5, 0x82, 0x00, 0x00, 0x00, 0x5D,
        0x5F, 0x5E, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x89, 0x5D, 0xF8,
        0x8B, 0x45, 0xF4, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x31, 0xD2, 0x8A, 0x50, 0x01, 0xC1,
        0xE2, 0x04, 0x8D, 0x04, 0xD5, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0x8B, 0x55, 0xFC, 0x8B,
        0x52, 0x04, 0x89, 0x90, 0x90, 0x4D, 0x7C, 0x00, 0x8B, 0x45, 0xFC, 0x31, 0xD2, 0x8A, 0x50,
        0x01, 0xC1, 0xE2, 0x04, 0x8D, 0x04, 0xD5, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0x89, 0xC2,
        0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x08, 0x89, 0x82, 0x94, 0x4D, 0x7C, 0x00, 0x8B, 0x45, 0xFC,
        0x31, 0xD2, 0x8A, 0x50, 0x01, 0xC1, 0xE2, 0x04, 0x8D, 0x04, 0xD5, 0x00, 0x00, 0x00, 0x00,
        0x29, 0xD0, 0x89, 0xC2, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x0C, 0x89, 0x82, 0x98, 0x4D, 0x7C,
        0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
];

pub const R621GO_DIRECT_CALLS: [&[(u8, u32)]; 14] = [
    &[(0x34, 0x004E5530), (0x6F, 0x0045FE20)],
    &[
        (0x22, 0x0056CE30),
        (0x37, 0x0056CE80),
        (0x56, 0x00548660),
        (0x6A, 0x00552F90),
    ],
    &[],
    &[],
    &[
        (0x0E, 0x0056DFD0),
        (0x39, 0x00548660),
        (0x5E, 0x0056DF30),
        (0x6A, 0x005469E0),
    ],
    &[(0x54, 0x00547580)],
    &[(0x43, 0x004EFE50), (0x6A, 0x00545B30)],
    &[(0x28, 0x00487C50), (0x38, 0x00488450), (0x4C, 0x00488490)],
    &[(0x1C, 0x004D1B70)],
    &[(0x21, 0x00546C10)],
    &[],
    &[],
    &[(0x32, 0x0054D020), (0x66, 0x0044FC80)],
    &[],
];

// ---- sub_53B040: state pointer -> 288-byte slot, +0x110 field vs span-8, tail UI call ----
pub const R621GO_53B040_STATE_PTR_VA: u32 = 0x008A_F08C;
pub const R621GO_53B040_STATE_PTR: [u32; 7] = [0x008A_F088; 7];
pub const R621GO_53B040_INDEX_VA: u32 = 0x008A_F088;
pub const R621GO_53B040_INDEX: [u32; 7] = [0; 7];
pub const R621GO_53B040_TABLE_VA: u32 = 0x008A_F090;
pub const R621GO_53B040_ENTRY_STRIDE: u32 = 288;
pub const R621GO_53B040_FIELD_110: [u32; 7] = [0; 7];
pub const R621GO_53B040_ENTRY0_HEAD: [u32; 7] = [
    0x091F_B188,
    0x0686_B188,
    0x0691_B188,
    0x0688_B188,
    0x0686_B188,
    0x0686_B188,
    0x067E_B188,
];
pub const R621GO_53B040_UI_CALL: u32 = 0x0045_FE20;

// ---- sub_553880: stack probe, dynamic 32*count block, memcpy and submit ----
pub const R621GO_553880_COUNT_OFF: u32 = 0x04;
pub const R621GO_553880_SRC_OFF: u32 = 0x08;
pub const R621GO_553880_DWORD_5C4464: [u32; 7] = [
    0x092D_F9D0,
    0x0694_F9D0,
    0x069F_F9D0,
    0x0696_F9D0,
    0x0694_F9D0,
    0x0694_F9D0,
    0x068C_F9D0,
];
pub const R621GO_553880_ARRAY_3C: [u32; 7] =
    [0x2B333, 0x2B333, 0x2B333, 0x2B333, 0x2B333, 0, 0x2B333];
pub const R621GO_553880_ARRAY_40: [u32; 7] = [0; 7];
pub const R621GO_553880_COUNT_89A338: [u32; 7] = [0; 7];
pub const R621GO_553880_TARGET_HEAD: [u32; 8] = [0, 1, 2, 3, 4, 5, 6, 7];

// ---- sub_568CB8: per-16-bit-lane pack: (w & 0x1F) | ((w & 0xFFC0) >> 1) ----
pub const R621GO_568CB8_LO_MASK16: u16 = 0x001F;
pub const R621GO_568CB8_HI_MASK16: u16 = 0xFFC0;
pub const R621GO_568CB8_LO_MASK32: u32 = 0x001F_001F;
pub const R621GO_568CB8_HI_MASK32: u32 = 0xFFC0_FFC0;
pub const R621GO_568CB8_SAMPLE_WORDS: [u16; 4] = [0x6544, 0x2D2D, 0x6952, 0x12B7];
pub const R621GO_568CB8_SAMPLE_WORD_OUT: [u16; 4] = [0x32A4, 0x168D, 0x34B2, 0x0957];
pub const R621GO_568CB8_SAMPLE_DWORDS: [u32; 4] =
    [0x4264_6544, 0x2D2D_2D2D, 0x6576_6952, 0x0059_12B7];
pub const R621GO_568CB8_SAMPLE_DWORD_OUT: [u32; 4] =
    [0x2124_32A4, 0x168D_168D, 0x32B6_34B2, 0x0039_0957];

// ---- sub_568D33: per-16-bit-lane pack: (w & 0x1F) | ((w & 0x7FE0) << 1) ----
pub const R621GO_568D33_LO_MASK16: u16 = 0x001F;
pub const R621GO_568D33_HI_MASK16: u16 = 0x7FE0;
pub const R621GO_568D33_LO_MASK32: u32 = 0x001F_001F;
pub const R621GO_568D33_HI_MASK32: u32 = 0x7FE0_7FE0;
pub const R621GO_568D33_SAMPLE_WORDS: [u16; 4] = [0x6544, 0x2D2D, 0x6952, 0x12B7];
pub const R621GO_568D33_SAMPLE_WORD_OUT: [u16; 4] = [0xCA84, 0x5A4D, 0xD292, 0x2557];
pub const R621GO_568D33_SAMPLE_DWORDS: [u32; 4] =
    [0x4264_6544, 0x2D2D_2D2D, 0x6576_6952, 0x0059_12B7];
pub const R621GO_568D33_SAMPLE_DWORD_OUT: [u32; 4] =
    [0x84C4_CA84, 0x5A4D_5A4D, 0xCAD6_D292, 0x0099_2557];

// ---- sub_5701E0: dequeue node from a1+0x8C, fill 0x24-byte record, queue at a1+0xC4 ----
pub const R621GO_5701E0_POOL_OFF: u32 = 0x8C;
pub const R621GO_5701E0_LIST_OFF: u32 = 0xC4;
pub const R621GO_5701E0_DELAY_HANDLE_OFF: u32 = 0x2C;
pub const R621GO_5701E0_LEN_OFF: u32 = 0x24;
pub const R621GO_5701E0_DATA_PTR_OFF: u32 = 0x20;
pub const R621GO_5701E0_TAG_PTR_OFF: u32 = 0x1C;
pub const R621GO_5701E0_IS_NULL_OFF: u32 = 0x18;
pub const R621GO_5701E0_PAYLOAD_OFF: u32 = 0x04;
pub const R621GO_5701E0_PAYLOAD_DWORDS: usize = 5;
pub const R621GO_5701E0_DELAY_CODE: [u8; 12] = [
    0x51, 0x52, 0x2E, 0xFF, 0x15, 0x34, 0xF6, 0x58, 0x00, 0x5A, 0x59, 0xC3,
];

// ---- sub_409F60: filter stride-32 table 0x5ABC80 from 15 while +4==0; +8==cat, name!=a4 ----
pub const R621GO_409F60_TABLE_VA: u32 = 0x005A_BC80;
pub const R621GO_409F60_STRIDE: u32 = 32;
pub const R621GO_409F60_FIRST_INDEX: usize = 15;
pub const R621GO_409F60_TERM_INDEX: usize = 71;
pub const R621GO_409F60_TERM_VA: u32 = 0x005A_C560;
pub const R621GO_409F60_TERM_FIELD4: u32 = 1;
pub const R621GO_409F60_NAME_OFF: u32 = 0;
pub const R621GO_409F60_CAT_OFF: u32 = 8;
pub const R621GO_409F60_EXCLUDE_VA: u32 = 0x007C_4B30;
pub const R621GO_409F60_EXCLUDE: &str = "River";
pub const R621GO_409F60_NAMES: [&str; 56] = [
    "DedBeat", "Ram Rod", "Gotcha", "Wild 1", "Ace", "LedFoot", "Muligan", "CUL8TR", "GO4GOLD",
    "BigJim", "TunaBoy", "MAC", "GaarMan", "MadMan", "Scorch", "Cheetah", "I-R8", "DiamndX",
    "Tornado", "Bulls I", "Beefy", "Pico", "Dante", "McGoo", "DKM1966", "Crusty", "Woosh",
    "1-2Beat", "Grussed", "Crusher", "Bomple", "Troll", "Ferris", "Scream", "Rasta", "Tortus",
    "Rapido", "Fat Cat", "Jammin", "RbbrNck", "Deep6", "Anile8", "McGee", "Mr Game", "J  A  M",
    "Hombre", "Bundles", "Wrecker", "Naasty", "Sleepy", "Bogey", "Bully", "Jynx", "Hare", "REV",
    "See Ya!",
];
pub const R621GO_409F60_CATS: [u32; 56] = [
    2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];
pub const R621GO_409F60_COUNTS: [usize; 3] = [19, 21, 16];

// ---- sub_460D30: clear +0x44C fields of slot objects, then final 0x681DDC object ----
pub const R621GO_460D30_COUNT_VA: u32 = 0x0068_1DD8;
pub const R621GO_460D30_ARRAY_VA: u32 = 0x0068_1DD4;
pub const R621GO_460D30_FINAL_VA: u32 = 0x0068_1DDC;
pub const R621GO_460D30_COUNT: [u32; 7] = [0; 7];
pub const R621GO_460D30_ARRAY: [u32; 7] = [0; 7];
pub const R621GO_460D30_FINAL: [u32; 7] = [0; 7];
pub const R621GO_460D30_FIELD_OFF: u32 = 0x44C;

// ---- sub_488F30: linear search; id table at a1+0xE0, linked list at a1+0xD4, key at node+8 ----
pub const R621GO_488F30_OUT_INIT: i32 = -1;
pub const R621GO_488F30_COUNT_OFF: u32 = 0x84;
pub const R621GO_488F30_ID_TABLE_OFF: u32 = 0xE0;
pub const R621GO_488F30_LIST_OFF: u32 = 0xD4;
pub const R621GO_488F30_KEY_OFF: u32 = 0x08;

// ---- sub_4D1BC0: gate flag byte 0x8287C0 bit0, toggle state 0x7CBAD4 via indirect call ----
pub const R621GO_4D1BC0_FLAG_VA: u32 = 0x0082_87C0;
pub const R621GO_4D1BC0_FLAG_BYTE: [u8; 7] = [8; 7];
pub const R621GO_4D1BC0_STATE_VA: u32 = 0x007C_BAD4;
pub const R621GO_4D1BC0_STATE: [u32; 7] = [0; 7];
pub const R621GO_4D1BC0_HANDLE_VA: u32 = 0x007C_BAD8;
pub const R621GO_4D1BC0_HANDLE: [u32; 7] = [0x10D1, 0x10D1, 0x10D1, 0x10D1, 0x10D1, 0, 0x10D1];
pub const R621GO_4D1BC0_IAT_VA: u32 = 0x009E_8004;
pub const R621GO_4D1BC0_IAT: [u32; 7] = [
    0x7129_1BB0,
    0x734E_2320,
    0x734E_2320,
    0x734E_2320,
    0x734E_2320,
    0x7320_1920,
    0x7320_1920,
];
pub const R621GO_4D1BC0_ENABLE_VA: u32 = 0x007E_BADC;
pub const R621GO_4D1BC0_DISABLE_VA: u32 = 0x007C_BADC;
pub const R621GO_4D1BC0_ENABLE_BYTES: [[u8; 16]; 7] = [[0; 16]; 7];
pub const R621GO_4D1BC0_DISABLE_WORD: [u16; 7] =
    [0xC632, 0xC632, 0xC632, 0xC632, 0xC632, 0, 0xC632];

// ---- sub_518330: zero 256-byte buffer, copy 40 bytes from a1+0x2C, call 0x825FB8, cb +0x54 ----
pub const R621GO_518330_RECORD_OFF: u32 = 0x2C;
pub const R621GO_518330_RECORD_LEN: usize = 0x28;
pub const R621GO_518330_BUFFER_LEN: u32 = 0x100;
pub const R621GO_518330_CALLBACK_OFF: u32 = 0x54;
pub const R621GO_518330_GLOBAL_FN_VA: u32 = 0x0082_5FB8;
pub const R621GO_518330_GLOBAL_FN: [u32; 7] = [0; 7];
pub const R621GO_518330_FORMAT_STRING_VA: u32 = 0x0085_365D;
pub const R621GO_518330_FORMAT_STRING: [u8; 40] = [0; 40];
pub const R621GO_518330_SAMPLE_RECORD: [u8; 40] = [
    0x52, 0x69, 0x76, 0x65, 0x72, 0x00, 0x31, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10, 0x00, 0x00, 0x00,
    0x0A, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0xC6, 0xCF, 0xD2, 0x80, 0x00, 0x00, 0x00, 0x00,
];

// ---- sub_522EF0: walk 1600 qwords down from 0x87E3AC, stitch (val,next) chain onto qword 0x829058 ----
pub const R621GO_522EF0_SEED_VA: u32 = 0x0082_9058;
pub const R621GO_522EF0_SEED_LO: [u32; 7] = [0; 7];
pub const R621GO_522EF0_SEED_HI: [u32; 7] = [0; 7];
pub const R621GO_522EF0_TABLE_TOP_VA: u32 = 0x0087_E3AC;
pub const R621GO_522EF0_ENTRIES: usize = 1600;
pub const R621GO_522EF0_LAST_ENTRY_VA: u32 = 0x0087_B1B4;
pub const R621GO_522EF0_TABLE_NONZERO: [u32; 7] = [0; 7];

// ---- sub_525100: zero two-element counter arrays and five scalars, set limit 100000 ----
pub const R621GO_525100_LOOP_BOUND: u32 = 2;
pub const R621GO_525100_ARRAY_A: u32 = 0x0087_EE5C;
pub const R621GO_525100_ARRAY_B: u32 = 0x0087_F318;
pub const R621GO_525100_ARRAY_C: u32 = 0x0087_EE74;
pub const R621GO_525100_ARRAY_D: u32 = 0x0087_EE84;
pub const R621GO_525100_ZERO_VAS: [u32; 13] = [
    0x0087_EE5C,
    0x0087_EE60,
    0x0087_F318,
    0x0087_F320,
    0x0087_EE74,
    0x0087_EE78,
    0x0087_EE84,
    0x0087_EE88,
    0x0087_EE68,
    0x0087_EE80,
    0x0087_F340,
    0x0087_F338,
    0x0087_EE7C,
];
pub const R621GO_525100_ZERO_DUMPS: [u32; 7] = [0; 7];
pub const R621GO_525100_LIMIT_VA: u32 = 0x005B_F2B4;
pub const R621GO_525100_LIMIT: [u32; 7] = [0x0001_86A0; 7];
pub const R621GO_525100_LIMIT_IMM: u32 = 100_000;

// ---- sub_44F750: build banner layout {0:13, 4:3, 8:"----------", 19:text[120]}, render, flag=1 ----
pub const R621GO_44F750_RULE_VA: u32 = 0x0059_3486;
pub const R621GO_44F750_RULE: &str = "----------";
pub const R621GO_44F750_KIND: u8 = 13;
pub const R621GO_44F750_WIDTH: u32 = 3;
pub const R621GO_44F750_TEXT_OFF: usize = 19;
pub const R621GO_44F750_MAX_TEXT: usize = 120;
pub const R621GO_44F750_STRUCT_LEN: usize = 140;
pub const R621GO_44F750_TRAILING_ZERO_OFF: usize = 139;
pub const R621GO_44F750_FLAG_VA: u32 = 0x0067_616C;
pub const R621GO_44F750_FLAG: [u32; 7] = [0; 7];
pub const R621GO_44F750_FMT_VA: u32 = 0x0059_E776;
pub const R621GO_44F750_FMT: &str = "Leaving -> \"%s\"";
pub const R621GO_44F750_DUMP_TEXT_VA: u32 = 0x0085_27C8;
pub const R621GO_44F750_DUMP_TEXT_EMPTY: [u8; 4] = [0; 4];
pub const R621GO_44F750_SAMPLE_TEXT: &str = "Leaving -> \"\"";

// ---- sub_47A070: row = byte[a2+1], copy dword[a2+4..+12] to 0x7C4D90+112*row, return third ----
pub const R621GO_47A070_TABLE_VA: u32 = 0x007C_4D90;
pub const R621GO_47A070_STRIDE: u32 = 112;
pub const R621GO_47A070_INDEX_OFF: u32 = 1;
pub const R621GO_47A070_SRC_OFF: u32 = 4;
pub const R621GO_47A070_NONZERO_COUNT: usize = 118;
pub const R621GO_47A070_NONZERO_INDICES: [u8; 118] = [
    126, 127, 128, 129, 130, 140, 141, 142, 143, 144, 145, 146, 147, 148, 149, 150, 151, 152, 153,
    154, 155, 156, 157, 158, 159, 160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172,
    173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191,
    192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 206, 207, 208, 209, 210,
    211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223, 224, 225, 226, 228, 229, 230,
    233, 234, 235, 236, 237, 238, 239, 240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251,
    252, 253, 254, 255,
];
pub const R621GO_47A070_ROW126: [u32; 3] = [0x451C_4000, 0x4496_0000, 0x44B5_4000];
pub const R621GO_47A070_ROW141: [u32; 3] = [0x3F80_0000, 0x3F80_0000, 0x3F80_0000];
pub const R621GO_47A070_ROW129: [u32; 3] = [0x0096_96C8, 0x0000_001E, 0x0000_005A];
pub const R621GO_47A070_ROW255: [u32; 3] = [0xC632_C632, 0xBE10_BE10, 0xBE10_BE10];
pub const R621GO_47A070_LAST_ROW_VA: u32 = 0x007C_BD20;

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn code_has(idx: usize, pat: &[u8]) {
        assert!(
            R621GO_CODE[idx].windows(pat.len()).any(|w| w == pat),
            "pattern {pat:02X?} not found in code[{idx}]"
        );
    }

    fn r621go_word_lanes<F: Fn(u16) -> u16, G: Fn(u32) -> u32>(
        src: &[u16],
        misaligned: bool,
        word: F,
        dword: G,
    ) -> (Vec<u16>, usize) {
        let mut n = src.len() as i32;
        let mut pos = 0usize;
        let mut out = Vec::new();
        if misaligned && n >= 1 {
            out.push(word(src[pos]));
            pos += 1;
            n -= 1;
        }
        let mut i = n - 2;
        while i >= 0 {
            let v = src[pos] as u32 | ((src[pos + 1] as u32) << 16);
            let w = dword(v);
            out.push((w & 0xFFFF) as u16);
            out.push((w >> 16) as u16);
            pos += 2;
            i -= 2;
        }
        let mut j = i + 1;
        while j >= 0 {
            out.push(word(src[pos]));
            pos += 1;
            j -= 1;
        }
        (out, pos)
    }

    // ---- sub_53B040 ----
    fn r621go_53b040_classify(index: u32, field_110: i32, span: i32) -> (u32, i32, u32, i32) {
        if index == 0 {
            (0, 0, R621GO_53B040_STATE_PTR[0], 0)
        } else {
            let v1 = (field_110 > 0) as i32;
            let v2 = (field_110 < span - 8) as i32;
            (0, v1, R621GO_53B040_STATE_PTR[0], v2)
        }
    }

    #[test]
    fn r621go_53b040_active_slot_threshold_and_ui_args() {
        assert_eq!(R621GO_53B040_STATE_PTR, [0x008A_F088u32; 7]);
        assert_eq!(R621GO_53B040_INDEX, [0u32; 7]);
        assert_eq!(R621GO_53B040_FIELD_110, [0u32; 7]);
        assert_eq!(R621GO_53B040_ENTRY0_HEAD[0], 0x091F_B188);
        assert_eq!(R621GO_53B040_ENTRY0_HEAD[1], 0x0686_B188);
        assert_eq!(R621GO_53B040_ENTRY0_HEAD[5], 0x0686_B188);
        assert_eq!(R621GO_53B040_ENTRY0_HEAD[6], 0x067E_B188);
        assert_eq!(R621GO_53B040_ENTRY_STRIDE, 288);
        assert_eq!(R621GO_53B040_ENTRY_STRIDE, 9 * 32);
        assert_eq!(r621go_53b040_classify(0, 0, 0), (0, 0, 0x008A_F088, 0));
        assert_eq!(r621go_53b040_classify(2, 10, 30), (0, 1, 0x008A_F088, 1));
        assert_eq!(r621go_53b040_classify(2, 22, 30), (0, 1, 0x008A_F088, 0));
        assert_eq!(r621go_53b040_classify(2, 0, 30), (0, 0, 0x008A_F088, 1));
        assert_eq!(r621go_53b040_classify(2, -1, 30), (0, 0, 0x008A_F088, 1));
        assert_eq!(r621go_53b040_classify(2, 21, 30), (0, 1, 0x008A_F088, 1));
        code_has(0, &[0x8B, 0x0D, 0x8C, 0xF0, 0x8A, 0x00]);
        code_has(0, &[0xBA, 0x90, 0xF0, 0x8A, 0x00]);
        code_has(0, &[0xC1, 0xE0, 0x05]);
        code_has(0, &[0x83, 0xE8, 0x08]);
        code_has(0, &[0x8B, 0x80, 0x10, 0x01, 0x00, 0x00]);
        code_has(0, &[0x83, 0xBA, 0x10, 0x01, 0x00, 0x00, 0x00]);
        code_has(0, &[0x31, 0xC0, 0xE8, 0x6C, 0x4D, 0xF2, 0xFF]);
        assert_eq!(
            R621GO_DIRECT_CALLS[0],
            &[(0x34u8, 0x004E_5530u32), (0x6Fu8, 0x0045_FE20u32)]
        );
        assert_eq!(R621GO_53B040_UI_CALL, 0x0045_FE20);
    }

    // ---- sub_553880 ----
    fn r621go_553880_size(count: u32) -> u32 {
        count.wrapping_mul(32).wrapping_add(3) & !3
    }

    fn r621go_553880_alloc(avail: u32, count: u32) -> Option<u32> {
        let size = r621go_553880_size(count);
        if size >= avail {
            None
        } else {
            Some(size)
        }
    }

    #[test]
    fn r621go_553880_stack_guard_and_render_block() {
        assert_eq!(
            R621GO_553880_DWORD_5C4464,
            [
                0x092D_F9D0,
                0x0694_F9D0,
                0x069F_F9D0,
                0x0696_F9D0,
                0x0694_F9D0,
                0x0694_F9D0,
                0x068C_F9D0
            ]
        );
        assert_eq!(
            R621GO_553880_ARRAY_3C,
            [0x2B333, 0x2B333, 0x2B333, 0x2B333, 0x2B333, 0, 0x2B333]
        );
        assert_eq!(R621GO_553880_ARRAY_40, [0u32; 7]);
        assert_eq!(R621GO_553880_COUNT_89A338, [0u32; 7]);
        assert_eq!(R621GO_553880_TARGET_HEAD, [0, 1, 2, 3, 4, 5, 6, 7]);
        assert_eq!(R621GO_553880_COUNT_OFF, 4);
        assert_eq!(R621GO_553880_SRC_OFF, 8);
        for c in 0..20u32 {
            assert_eq!(r621go_553880_size(c), 32 * c);
        }
        assert_eq!(r621go_553880_alloc(33, 1), Some(32));
        assert_eq!(r621go_553880_alloc(32, 1), None);
        assert_eq!(r621go_553880_alloc(0, 0), None);
        assert_eq!(r621go_553880_alloc(1, 0), Some(0));
        assert_eq!(r621go_553880_alloc(0x1000, 3), Some(96));
        let src: Vec<u8> = (0..96u8).collect();
        let size = r621go_553880_size(3) as usize;
        let mut buf = vec![0xEEu8; size];
        buf.copy_from_slice(&src[..size]);
        assert_eq!(buf[0], 0);
        assert_eq!(buf[95], 95);
        assert_eq!(buf.len(), 96);
        assert_eq!(
            (0x1111u32, R621GO_553880_DWORD_5C4464[0], buf.len()),
            (0x1111, 0x092D_F9D0, 0x60)
        );
        assert!(r621go_553880_alloc(32, 1).is_none());
        assert_eq!(r621go_553880_size(1), 32);
        code_has(1, &[0xC1, 0xE0, 0x05]);
        code_has(1, &[0x83, 0xC0, 0x03]);
        code_has(1, &[0x24, 0xFC]);
        code_has(1, &[0x39, 0xC2, 0x73, 0x4C]);
        code_has(1, &[0x29, 0xC4, 0x89, 0xE6]);
        code_has(1, &[0x8B, 0x1D, 0x64, 0x44, 0x5C, 0x00]);
        code_has(1, &[0xE8, 0xA1, 0xF6, 0xFF, 0xFF]);
        code_has(1, &[0x31, 0xF6]);
        assert_eq!(
            R621GO_DIRECT_CALLS[1],
            &[
                (0x22u8, 0x0056_CE30u32),
                (0x37u8, 0x0056_CE80u32),
                (0x56u8, 0x0054_8660u32),
                (0x6Au8, 0x0055_2F90u32),
            ]
        );
    }

    // ---- sub_568CB8 ----
    #[test]
    fn r621go_568cb8_rgb565_half_shift_word_lanes() {
        assert_eq!(R621GO_568CB8_SAMPLE_WORDS, [0x6544, 0x2D2D, 0x6952, 0x12B7]);
        assert_eq!(
            R621GO_568CB8_SAMPLE_WORD_OUT,
            [0x32A4, 0x168D, 0x34B2, 0x0957]
        );
        assert_eq!(
            R621GO_568CB8_SAMPLE_DWORDS,
            [0x4264_6544, 0x2D2D_2D2D, 0x6576_6952, 0x0059_12B7]
        );
        assert_eq!(
            R621GO_568CB8_SAMPLE_DWORD_OUT,
            [0x2124_32A4, 0x168D_168D, 0x32B6_34B2, 0x0039_0957]
        );
        let word = |v: u16| (v & R621GO_568CB8_LO_MASK16) | ((v & R621GO_568CB8_HI_MASK16) >> 1);
        let dword = |v: u32| (v & R621GO_568CB8_LO_MASK32) | ((v & R621GO_568CB8_HI_MASK32) >> 1);
        assert_eq!(word(0), 0);
        assert_eq!(word(0xFFFF), 0x7FFF);
        assert_eq!(word(0x001F), 0x001F);
        assert_eq!(word(0xFFC0), 0x7FE0);
        assert_eq!(word(0x1234), 0x0914);
        assert_eq!(dword(0xFFFF_FFFF), 0x7FFF_7FFF);
        assert_eq!(dword(0x1234_5678), 0x0914_2B38);
        for i in 0..4 {
            assert_eq!(
                word(R621GO_568CB8_SAMPLE_WORDS[i]),
                R621GO_568CB8_SAMPLE_WORD_OUT[i]
            );
            assert_eq!(
                dword(R621GO_568CB8_SAMPLE_DWORDS[i]),
                R621GO_568CB8_SAMPLE_DWORD_OUT[i]
            );
        }
        let (out, used) = r621go_word_lanes(&R621GO_568CB8_SAMPLE_WORDS, false, word, dword);
        assert_eq!(out, R621GO_568CB8_SAMPLE_WORD_OUT);
        assert_eq!(used, 4);
        let (out2, used2) = r621go_word_lanes(&R621GO_568CB8_SAMPLE_WORDS, true, word, dword);
        assert_eq!(out2, R621GO_568CB8_SAMPLE_WORD_OUT);
        assert_eq!(used2, 4);
        let odd = [0x1111u16, 0x2222, 0xF800, 0x07E0, 0x001F];
        let (o3, u3) = r621go_word_lanes(&odd, true, word, dword);
        assert_eq!(u3, 5);
        assert_eq!(o3.len(), 5);
        assert_eq!(o3[0], word(0x1111));
        let (o4, u4) = r621go_word_lanes(&[0x1234u16], false, word, dword);
        assert_eq!((o4, u4), (vec![word(0x1234)], 1));
        let (o5, u5) = r621go_word_lanes(&[], true, word, dword);
        assert!(o5.is_empty());
        assert_eq!(u5, 0);
        let (o6, u6) = r621go_word_lanes(&[0x4E20u16, 0x0000], false, word, dword);
        assert_eq!(u6, 2);
        assert_eq!(o6, vec![word(0x4E20), word(0)]);
        code_has(2, &[0x81, 0xE6, 0x1F, 0x00, 0x1F, 0x00]);
        code_has(2, &[0x81, 0xE1, 0xC0, 0xFF, 0xC0, 0xFF]);
        code_has(2, &[0xD1, 0xE9]);
        code_has(2, &[0x83, 0xEB, 0x02]);
        code_has(2, &[0x83, 0xC3, 0x01]);
        assert!(R621GO_DIRECT_CALLS[2].is_empty());
    }

    // ---- sub_568D33 ----
    #[test]
    fn r621go_568d33_rgb565_double_shift_word_lanes() {
        assert_eq!(R621GO_568D33_SAMPLE_WORDS, [0x6544, 0x2D2D, 0x6952, 0x12B7]);
        assert_eq!(
            R621GO_568D33_SAMPLE_WORD_OUT,
            [0xCA84, 0x5A4D, 0xD292, 0x2557]
        );
        assert_eq!(
            R621GO_568D33_SAMPLE_DWORDS,
            [0x4264_6544, 0x2D2D_2D2D, 0x6576_6952, 0x0059_12B7]
        );
        assert_eq!(
            R621GO_568D33_SAMPLE_DWORD_OUT,
            [0x84C4_CA84, 0x5A4D_5A4D, 0xCAD6_D292, 0x0099_2557]
        );
        let word = |v: u16| (v & R621GO_568D33_LO_MASK16) | ((v & R621GO_568D33_HI_MASK16) << 1);
        let dword = |v: u32| (v & R621GO_568D33_LO_MASK32) | ((v & R621GO_568D33_HI_MASK32) << 1);
        assert_eq!(word(0), 0);
        assert_eq!(word(0xFFFF), 0xFFDF);
        assert_eq!(word(0x001F), 0x001F);
        assert_eq!(word(0x7FE0), 0xFFC0);
        assert_eq!(word(0x1234), 0x2454);
        assert_eq!(dword(0xFFFF_FFFF), 0xFFDF_FFDF);
        for i in 0..4 {
            assert_eq!(
                word(R621GO_568D33_SAMPLE_WORDS[i]),
                R621GO_568D33_SAMPLE_WORD_OUT[i]
            );
            assert_eq!(
                dword(R621GO_568D33_SAMPLE_DWORDS[i]),
                R621GO_568D33_SAMPLE_DWORD_OUT[i]
            );
        }
        let (out, used) = r621go_word_lanes(&R621GO_568D33_SAMPLE_WORDS, false, word, dword);
        assert_eq!(out, R621GO_568D33_SAMPLE_WORD_OUT);
        assert_eq!(used, 4);
        let (out2, used2) = r621go_word_lanes(&R621GO_568D33_SAMPLE_WORDS, true, word, dword);
        assert_eq!(out2, R621GO_568D33_SAMPLE_WORD_OUT);
        assert_eq!(used2, 4);
        let (o4, u4) = r621go_word_lanes(&[0x1234u16], false, word, dword);
        assert_eq!((o4, u4), (vec![word(0x1234)], 1));
        let (o5, u5) = r621go_word_lanes(&[], true, word, dword);
        assert!(o5.is_empty());
        assert_eq!(u5, 0);
        let (o6, u6) = r621go_word_lanes(&[0x4E20u16, 0x0000], false, word, dword);
        assert_eq!(u6, 2);
        assert_eq!(o6, vec![word(0x4E20), word(0)]);
        code_has(3, &[0x81, 0xE6, 0x1F, 0x00, 0x1F, 0x00]);
        code_has(3, &[0x81, 0xE1, 0xE0, 0x7F, 0xE0, 0x7F]);
        code_has(3, &[0x01, 0xC9]);
        code_has(3, &[0x83, 0xEB, 0x02]);
        code_has(3, &[0x83, 0xC3, 0x01]);
        assert!(R621GO_DIRECT_CALLS[3].is_empty());
    }

    // ---- sub_5701E0 ----
    #[derive(Clone, Debug, PartialEq)]
    struct R621GoNode {
        payload: [u32; 5],
        is_null: u32,
        tag: u8,
        data: Vec<u8>,
        len_field: u32,
    }

    fn r621go_5701e0_build(
        alloc_ok: bool,
        a2: Option<[u32; 5]>,
        a3: &[u8],
        a4: u8,
        a5: u32,
    ) -> (Option<R621GoNode>, bool, bool) {
        if !alloc_ok {
            return (None, false, false);
        }
        let mut node = R621GoNode {
            payload: [0; 5],
            is_null: 0,
            tag: 0,
            data: vec![0; a5 as usize],
            len_field: a5.wrapping_add(1),
        };
        node.tag = a4;
        let n = (a5 as usize).min(a3.len());
        node.data[..n].copy_from_slice(&a3[..n]);
        if let Some(p) = a2 {
            node.payload = p;
            node.is_null = 0;
        } else {
            node.is_null = 1;
        }
        (Some(node), true, true)
    }

    #[test]
    fn r621go_5701e0_enqueue_packet_node_fields() {
        assert_eq!(R621GO_5701E0_POOL_OFF, 0x8C);
        assert_eq!(R621GO_5701E0_LIST_OFF, 0xC4);
        assert_eq!(R621GO_5701E0_DELAY_HANDLE_OFF, 0x2C);
        assert_eq!(R621GO_5701E0_LEN_OFF, 0x24);
        assert_eq!(R621GO_5701E0_DATA_PTR_OFF, 0x20);
        assert_eq!(R621GO_5701E0_TAG_PTR_OFF, 0x1C);
        assert_eq!(R621GO_5701E0_IS_NULL_OFF, 0x18);
        assert_eq!(R621GO_5701E0_PAYLOAD_OFF, 0x04);
        assert_eq!(R621GO_5701E0_PAYLOAD_DWORDS, 5);
        assert_eq!(
            R621GO_5701E0_DELAY_CODE,
            [0x51, 0x52, 0x2E, 0xFF, 0x15, 0x34, 0xF6, 0x58, 0x00, 0x5A, 0x59, 0xC3]
        );
        let src = [0xA1u8, 0xB2, 0xC3];
        let (mine, linked, delayed) = r621go_5701e0_build(true, None, &src, 7, 3);
        let node = mine.unwrap();
        assert_eq!(node.payload, [0u32; 5]);
        assert_eq!(node.is_null, 1);
        assert_eq!(node.tag, 7);
        assert_eq!(node.data, vec![0xA1, 0xB2, 0xC3]);
        assert_eq!(node.len_field, 4);
        assert!(linked && delayed);
        let (mine2, _, _) = r621go_5701e0_build(true, Some([11, 22, 33, 44, 55]), &[], 0xFE, 0);
        let node2 = mine2.unwrap();
        assert_eq!(node2.payload, [11, 22, 33, 44, 55]);
        assert_eq!(node2.is_null, 0);
        assert_eq!(node2.tag, 0xFE);
        assert_eq!(node2.len_field, 1);
        assert!(node2.data.is_empty());
        assert_eq!(
            r621go_5701e0_build(false, None, &src, 7, 3),
            (None, false, false)
        );
        assert_eq!(5u32.wrapping_add(1), node2.payload.len() as u32 + 1);
        code_has(4, &[0x05, 0x8C, 0x00, 0x00, 0x00]);
        code_has(4, &[0x8B, 0x50, 0x1C]);
        code_has(4, &[0x88, 0x1A]);
        code_has(4, &[0x89, 0x50, 0x24]);
        code_has(4, &[0x89, 0x41, 0x18]);
        code_has(4, &[0x8D, 0x85, 0xC4, 0x00, 0x00, 0x00]);
        code_has(4, &[0x8B, 0x45, 0x2C]);
        code_has(4, &[0x89, 0xD0]);
        code_has(4, &[0xA5, 0xA5, 0xA5, 0xA5, 0xA5]);
        assert_eq!(
            R621GO_DIRECT_CALLS[4],
            &[
                (0x0Eu8, 0x0056_DFD0u32),
                (0x39u8, 0x0054_8660u32),
                (0x5Eu8, 0x0056_DF30u32),
                (0x6Au8, 0x0054_69E0u32),
            ]
        );
    }

    // ---- sub_409F60 ----
    fn r621go_stricmp(a: &str, b: &str) -> i32 {
        let ab = a.as_bytes();
        let bb = b.as_bytes();
        let mut i = 0usize;
        loop {
            let mut x = ab.get(i).copied().unwrap_or(0);
            let mut y = bb.get(i).copied().unwrap_or(0);
            if (0x41..=0x5A).contains(&x) {
                x += 32;
            }
            if (0x41..=0x5A).contains(&y) {
                y += 32;
            }
            if x != y || y == 0 {
                return x as i32 - y as i32;
            }
            i += 1;
        }
    }

    fn r621go_409f60_filter(
        names: &[&str],
        cats: &[u32],
        term: &[u32],
        cat: u32,
        a4: &str,
    ) -> Vec<u32> {
        let mut out = Vec::new();
        let mut i = 0usize;
        while i < names.len() {
            if term[i] != 0 {
                break;
            }
            if cats[i] == cat && r621go_stricmp(names[i], a4) != 0 {
                out.push((R621GO_409F60_FIRST_INDEX + i) as u32);
            }
            i += 1;
        }
        out
    }

    #[test]
    fn r621go_409f60_driver_category_filter_excluding_name() {
        assert_eq!(R621GO_409F60_FIRST_INDEX, 15);
        assert_eq!(R621GO_409F60_TERM_INDEX, 71);
        assert_eq!(R621GO_409F60_TERM_VA, 0x005A_C560);
        assert_eq!(R621GO_409F60_TERM_FIELD4, 1);
        assert_eq!(R621GO_409F60_EXCLUDE, "River");
        assert_eq!(R621GO_409F60_NAMES.len(), 56);
        assert_eq!(R621GO_409F60_CATS.len(), 56);
        assert_eq!(R621GO_409F60_COUNTS, [19, 21, 16]);
        assert_eq!(R621GO_409F60_NAMES[0], "DedBeat");
        assert_eq!(R621GO_409F60_NAMES[15], "Cheetah");
        assert_eq!(R621GO_409F60_NAMES[16], "I-R8");
        assert_eq!(R621GO_409F60_NAMES[55], "See Ya!");
        let mut names = R621GO_409F60_NAMES.to_vec();
        names.push("STOP");
        let mut cats = R621GO_409F60_CATS.to_vec();
        cats.push(2);
        let mut term = vec![0u32; 56];
        term.push(1);
        let c2 = r621go_409f60_filter(&names, &cats, &term, 2, "River");
        assert_eq!(c2, (15..=30).collect::<Vec<u32>>());
        let c1 = r621go_409f60_filter(&names, &cats, &term, 1, "River");
        assert_eq!(c1, (31..=51).collect::<Vec<u32>>());
        let c0 = r621go_409f60_filter(&names, &cats, &term, 0, "River");
        assert_eq!(c0, (52..=70).collect::<Vec<u32>>());
        assert_eq!(c2.len(), R621GO_409F60_COUNTS[2]);
        assert_eq!(c1.len(), R621GO_409F60_COUNTS[1]);
        assert_eq!(c0.len(), R621GO_409F60_COUNTS[0]);
        assert!(r621go_409f60_filter(&names, &cats, &term, 3, "River").is_empty());
        assert_eq!(
            r621go_409f60_filter(&names, &cats, &term, 2, "dedbeat").len(),
            15
        );
        assert_eq!(
            r621go_409f60_filter(&names, &cats, &term, 2, "DEDBEAT").len(),
            15
        );
        assert_eq!(
            r621go_409f60_filter(&names, &cats, &term, 2, "cheetah").len(),
            15
        );
        assert_eq!(r621go_stricmp("DedBeat", "dedbeat"), 0);
        assert_eq!(r621go_stricmp("A", "B"), -1);
        assert_eq!(r621go_stricmp("B", "A"), 1);
        code_has(5, &[0xC7, 0x45, 0xFC, 0x0F, 0x00, 0x00, 0x00]);
        code_has(5, &[0x83, 0xB8, 0x84, 0xBC, 0x5A, 0x00, 0x00]);
        code_has(5, &[0x8B, 0x80, 0x88, 0xBC, 0x5A, 0x00]);
        code_has(5, &[0x8B, 0x80, 0x80, 0xBC, 0x5A, 0x00]);
        code_has(5, &[0xE8, 0xC7, 0xD5, 0x13, 0x00]);
        code_has(5, &[0x89, 0x02]);
        code_has(5, &[0xFF, 0x45, 0xF8]);
        assert_eq!(R621GO_DIRECT_CALLS[5], &[(0x54u8, 0x0054_7580u32)]);
    }

    // ---- sub_460D30 ----
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum R621GoCall {
        Field,
        Final,
    }

    fn r621go_460d30_sweep(fields: &mut [u32], final_obj: &mut u32) -> (i32, Vec<R621GoCall>) {
        let mut log = Vec::new();
        let mut i = 0usize;
        while i < fields.len() {
            if fields[i] != 0 {
                log.push(R621GoCall::Field);
                fields[i] = 0;
            }
            i += 1;
        }
        let result = i as i32;
        if *final_obj != 0 {
            log.push(R621GoCall::Final);
            *final_obj = 0;
            return (0, log);
        }
        (result, log)
    }

    #[test]
    fn r621go_460d30_clear_slots_and_final_object() {
        assert_eq!(R621GO_460D30_COUNT, [0u32; 7]);
        assert_eq!(R621GO_460D30_ARRAY, [0u32; 7]);
        assert_eq!(R621GO_460D30_FINAL, [0u32; 7]);
        assert_eq!(R621GO_460D30_FIELD_OFF, 0x44C);
        assert_eq!(R621GO_460D30_COUNT_VA, 0x0068_1DD8);
        assert_eq!(R621GO_460D30_ARRAY_VA, 0x0068_1DD4);
        assert_eq!(R621GO_460D30_FINAL_VA, 0x0068_1DDC);
        let mut f: Vec<u32> = vec![];
        let mut fin = 0u32;
        assert_eq!(r621go_460d30_sweep(&mut f, &mut fin), (0, vec![]));
        let mut f = vec![0u32, 7, 0, 9];
        let mut fin = 0u32;
        let (r, log) = r621go_460d30_sweep(&mut f, &mut fin);
        assert_eq!(r, 4);
        assert_eq!(f, vec![0, 0, 0, 0]);
        assert_eq!(log, vec![R621GoCall::Field, R621GoCall::Field]);
        let mut f = vec![0u32, 0];
        let mut fin = 0u32;
        assert_eq!(r621go_460d30_sweep(&mut f, &mut fin), (2, vec![]));
        let mut f = vec![3u32, 4];
        let mut fin = 0x55u32;
        let (r, log) = r621go_460d30_sweep(&mut f, &mut fin);
        assert_eq!(r, 0);
        assert_eq!(fin, 0);
        assert_eq!(f, vec![0, 0]);
        assert_eq!(
            log,
            vec![R621GoCall::Field, R621GoCall::Field, R621GoCall::Final]
        );
        let mut f: Vec<u32> = vec![];
        let mut fin = 1u32;
        assert_eq!(
            r621go_460d30_sweep(&mut f, &mut fin),
            (0, vec![R621GoCall::Final])
        );
        code_has(6, &[0x83, 0xB8, 0x4C, 0x04, 0x00, 0x00, 0x00]);
        code_has(6, &[0x8B, 0x04, 0x85, 0xD4, 0x1D, 0x68, 0x00]);
        code_has(
            6,
            &[0xC7, 0x80, 0x4C, 0x04, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        );
        code_has(6, &[0xE8, 0xD8, 0xF0, 0x08, 0x00]);
        code_has(6, &[0xE8, 0x91, 0x4D, 0x0E, 0x00]);
        code_has(6, &[0x8B, 0x3D, 0xDC, 0x1D, 0x68, 0x00]);
        code_has(6, &[0xA3, 0xDC, 0x1D, 0x68, 0x00]);
        code_has(6, &[0x31, 0xC0]);
        assert_eq!(
            R621GO_DIRECT_CALLS[6],
            &[(0x43u8, 0x004E_FE50u32), (0x6Au8, 0x0054_5B30u32)]
        );
    }

    // ---- sub_488F30 ----
    struct R621GoLookup {
        count: i32,
        ids: Vec<i32>,
        nodes: Vec<i32>,
    }

    fn r621go_488f30_id(o: &R621GoLookup, i: i32) -> i32 {
        if o.count - 1 >= i {
            o.ids[i as usize]
        } else {
            -1
        }
    }

    fn r621go_488f30_node(o: &R621GoLookup, id: i32) -> Option<i32> {
        if id < 0 {
            return None;
        }
        o.nodes.get(id as usize).copied()
    }

    fn r621go_488f30_find(o: &R621GoLookup, a3: i32, out: &mut i32) -> i32 {
        *out = -1;
        let mut i = 0i32;
        while o.count > i {
            let v8 = r621go_488f30_id(o, i);
            if v8 < 0 {
                break;
            }
            let Some(key) = r621go_488f30_node(o, v8) else {
                break;
            };
            if a3 == key {
                *out = i;
                return 1;
            }
            i += 1;
        }
        0
    }

    #[test]
    fn r621go_488f30_find_entry_index_by_key() {
        assert_eq!(R621GO_488F30_OUT_INIT, -1);
        assert_eq!(R621GO_488F30_COUNT_OFF, 0x84);
        assert_eq!(R621GO_488F30_ID_TABLE_OFF, 0xE0);
        assert_eq!(R621GO_488F30_LIST_OFF, 0xD4);
        assert_eq!(R621GO_488F30_KEY_OFF, 0x08);
        let empty = R621GoLookup {
            count: 0,
            ids: vec![],
            nodes: vec![],
        };
        let mut out = 123i32;
        assert_eq!(r621go_488f30_find(&empty, 0, &mut out), 0);
        assert_eq!(out, -1);
        let mut nodes = vec![0i32; 12];
        nodes[5] = 0x111;
        nodes[2] = 0x222;
        nodes[9] = 0x333;
        let o = R621GoLookup {
            count: 3,
            ids: vec![5, 2, 9],
            nodes,
        };
        let mut out = 0i32;
        assert_eq!(r621go_488f30_find(&o, 0x222, &mut out), 1);
        assert_eq!(out, 1);
        let mut out = 0i32;
        assert_eq!(r621go_488f30_find(&o, 0x999, &mut out), 0);
        assert_eq!(out, -1);
        let mut out = 0i32;
        assert_eq!(r621go_488f30_find(&o, 0x111, &mut out), 1);
        assert_eq!(out, 0);
        assert_eq!(r621go_488f30_id(&o, 3), -1);
        assert_eq!(r621go_488f30_id(&o, 2), 9);
        assert_eq!(r621go_488f30_node(&o, 99), None);
        assert_eq!(r621go_488f30_node(&o, -1), None);
        let bad = R621GoLookup {
            count: 2,
            ids: vec![5, -1],
            nodes: o.nodes.clone(),
        };
        let mut out = 0i32;
        assert_eq!(r621go_488f30_find(&bad, 0x222, &mut out), 0);
        assert_eq!(out, -1);
        let short = R621GoLookup {
            count: 1,
            ids: vec![5],
            nodes: vec![0; 3],
        };
        let mut out = 0i32;
        assert_eq!(r621go_488f30_find(&short, 0x111, &mut out), 0);
        assert_eq!(out, -1);
        code_has(7, &[0xC7, 0x00, 0xFF, 0xFF, 0xFF, 0xFF]);
        code_has(7, &[0xE8, 0xF3, 0xEC, 0xFF, 0xFF]);
        code_has(7, &[0xE8, 0xE3, 0xF4, 0xFF, 0xFF]);
        code_has(7, &[0xE8, 0x0F, 0xF5, 0xFF, 0xFF]);
        code_has(7, &[0x3B, 0x42, 0x08]);
        code_has(7, &[0xB8, 0x01, 0x00, 0x00, 0x00]);
        code_has(7, &[0x31, 0xC0]);
        assert_eq!(
            R621GO_DIRECT_CALLS[7],
            &[
                (0x28u8, 0x0048_7C50u32),
                (0x38u8, 0x0048_8450u32),
                (0x4Cu8, 0x0048_8490u32),
            ]
        );
    }

    // ---- sub_4D1BC0 ----
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum R621Go4DStep {
        None,
        Enable,
        Disable,
    }

    fn r621go_4d1bc0_step(flag: u32, probe: bool, state: &mut u32) -> R621Go4DStep {
        if flag & 1 != 0 {
            *state = 1;
            R621Go4DStep::None
        } else if probe {
            if *state == 0 {
                *state = 1;
                R621Go4DStep::Enable
            } else {
                R621Go4DStep::None
            }
        } else if *state != 0 {
            *state = 0;
            R621Go4DStep::Disable
        } else {
            R621Go4DStep::None
        }
    }

    #[test]
    fn r621go_4d1bc0_gate_flag_and_toggle_callback() {
        assert_eq!(R621GO_4D1BC0_FLAG_BYTE, [8u8; 7]);
        assert!(R621GO_4D1BC0_FLAG_BYTE.iter().all(|b| b & 1 == 0));
        assert_eq!(R621GO_4D1BC0_STATE, [0u32; 7]);
        assert_eq!(
            R621GO_4D1BC0_HANDLE,
            [0x10D1, 0x10D1, 0x10D1, 0x10D1, 0x10D1, 0, 0x10D1]
        );
        assert_eq!(
            R621GO_4D1BC0_IAT,
            [
                0x7129_1BB0,
                0x734E_2320,
                0x734E_2320,
                0x734E_2320,
                0x734E_2320,
                0x7320_1920,
                0x7320_1920
            ]
        );
        assert_eq!(R621GO_4D1BC0_ENABLE_BYTES, [[0u8; 16]; 7]);
        assert_eq!(
            R621GO_4D1BC0_DISABLE_WORD,
            [0xC632, 0xC632, 0xC632, 0xC632, 0xC632, 0, 0xC632]
        );
        assert_eq!(R621GO_4D1BC0_ENABLE_VA, 0x007E_BADC);
        assert_eq!(R621GO_4D1BC0_DISABLE_VA, 0x007C_BADC);
        let mut s = 0u32;
        assert_eq!(r621go_4d1bc0_step(8, false, &mut s), R621Go4DStep::None);
        assert_eq!(s, 0);
        assert_eq!(r621go_4d1bc0_step(8, true, &mut s), R621Go4DStep::Enable);
        assert_eq!(s, 1);
        assert_eq!(r621go_4d1bc0_step(8, true, &mut s), R621Go4DStep::None);
        assert_eq!(s, 1);
        assert_eq!(r621go_4d1bc0_step(8, false, &mut s), R621Go4DStep::Disable);
        assert_eq!(s, 0);
        assert_eq!(r621go_4d1bc0_step(8, false, &mut s), R621Go4DStep::None);
        assert_eq!(s, 0);
        assert_eq!(r621go_4d1bc0_step(1, false, &mut s), R621Go4DStep::None);
        assert_eq!(s, 1);
        assert_eq!(r621go_4d1bc0_step(1, true, &mut s), R621Go4DStep::None);
        assert_eq!(s, 1);
        assert_eq!(
            (R621GO_4D1BC0_HANDLE[0], R621GO_4D1BC0_ENABLE_VA, 0u32),
            (0x10D1, 0x007E_BADC, 0)
        );
        assert_eq!(
            (R621GO_4D1BC0_HANDLE[0], R621GO_4D1BC0_DISABLE_VA, 0u32),
            (0x10D1, 0x007C_BADC, 0)
        );
        code_has(8, &[0xF6, 0x05, 0xC0, 0x87, 0x82, 0x00, 0x01]);
        code_has(
            8,
            &[0xC7, 0x05, 0xD4, 0xBA, 0x7C, 0x00, 0x01, 0x00, 0x00, 0x00],
        );
        code_has(8, &[0xE8, 0x8F, 0xFF, 0xFF, 0xFF]);
        code_has(8, &[0x83, 0x3D, 0xD4, 0xBA, 0x7C, 0x00, 0x00]);
        code_has(8, &[0x68, 0xDC, 0xBA, 0x7E, 0x00]);
        code_has(8, &[0x68, 0xDC, 0xBA, 0x7C, 0x00]);
        code_has(8, &[0xFF, 0x15, 0x04, 0x80, 0x9E, 0x00]);
        code_has(8, &[0xA1, 0xD8, 0xBA, 0x7C, 0x00]);
        assert_eq!(R621GO_DIRECT_CALLS[8], &[(0x1Cu8, 0x004D_1B70u32)]);
    }

    // ---- sub_518330 ----
    fn r621go_518330_run<F: FnMut(u32, &[u8; 256]) -> u32>(
        a1: i32,
        rec: &[u8; 40],
        scan: &mut F,
    ) -> (i32, u32, [u8; 256]) {
        let mut buf = [0u8; 256];
        buf[..40].copy_from_slice(rec);
        let r = scan(R621GO_518330_FORMAT_STRING_VA, &buf);
        (a1, r, buf)
    }

    fn r621go_518330_finish(a1: i32, r: u32, cb: Option<fn(u32, u32) -> i32>) -> i32 {
        match cb {
            Some(f) => f(r, 0),
            None => a1,
        }
    }

    fn r621go_518330_cb_ok(r: u32, edx: u32) -> i32 {
        assert_eq!((r, edx), (0x77, 0));
        0x99
    }

    #[test]
    fn r621go_518330_copy_40b_record_and_optional_callback() {
        assert_eq!(R621GO_518330_GLOBAL_FN, [0u32; 7]);
        assert_eq!(R621GO_518330_FORMAT_STRING, [0u8; 40]);
        assert_eq!(R621GO_518330_RECORD_OFF, 0x2C);
        assert_eq!(R621GO_518330_RECORD_LEN, 0x28);
        assert_eq!(R621GO_518330_BUFFER_LEN, 0x100);
        assert_eq!(R621GO_518330_CALLBACK_OFF, 0x54);
        assert_eq!(&R621GO_518330_SAMPLE_RECORD[..5], b"River");
        assert_eq!(R621GO_518330_SAMPLE_RECORD.len(), 40);
        let mut seen: Vec<(u32, [u8; 256])> = Vec::new();
        let mut scan = |va: u32, buf: &[u8; 256]| {
            seen.push((va, *buf));
            0x77u32
        };
        let (a1, r, buf) = r621go_518330_run(0x1234, &R621GO_518330_SAMPLE_RECORD, &mut scan);
        assert_eq!(a1, 0x1234);
        assert_eq!(r, 0x77);
        assert_eq!(r621go_518330_finish(a1, r, None), 0x1234);
        assert_eq!(seen[0].0, 0x0085_365D);
        assert_eq!(&seen[0].1[..40], &R621GO_518330_SAMPLE_RECORD);
        assert!(seen[0].1[40..].iter().all(|&b| b == 0));
        assert_eq!(&buf[..40], &R621GO_518330_SAMPLE_RECORD);
        assert!(buf[40..].iter().all(|&b| b == 0));
        assert_eq!(r621go_518330_finish(a1, r, Some(r621go_518330_cb_ok)), 0x99);
        let mut scan3 = |_va: u32, _buf: &[u8; 256]| 0xABCdu32;
        let (a3, r3, buf3) = r621go_518330_run(0, &R621GO_518330_FORMAT_STRING, &mut scan3);
        assert_eq!(a3, 0);
        assert_eq!(r3, 0xABCD);
        assert_eq!(r621go_518330_finish(a3, r3, None), 0);
        assert!(buf3.iter().all(|&b| b == 0));
        code_has(9, &[0x81, 0xEC, 0x08, 0x01, 0x00, 0x00]);
        code_has(9, &[0xBB, 0x00, 0x01, 0x00, 0x00]);
        code_has(9, &[0xE8, 0xBA, 0xE8, 0x02, 0x00]);
        code_has(9, &[0xB9, 0x28, 0x00, 0x00, 0x00]);
        code_has(9, &[0x83, 0xC6, 0x2C]);
        code_has(9, &[0x68, 0x5D, 0x36, 0x85, 0x00]);
        code_has(9, &[0xFF, 0x15, 0xB8, 0x5F, 0x82, 0x00]);
        code_has(9, &[0x83, 0x78, 0x54, 0x00]);
        code_has(9, &[0xFF, 0x56, 0x54]);
        assert_eq!(R621GO_DIRECT_CALLS[9], &[(0x21u8, 0x0054_6C10u32)]);
    }

    // ---- sub_522EF0 ----
    fn r621go_522ef0_rebuild(
        seed: (u32, u32),
        table: &[(u32, u32)],
        mem: &mut BTreeMap<u32, u32>,
    ) -> (u32, u32) {
        let mut lo = seed.0;
        let mut hi = seed.1;
        for &(val, ptr) in table.iter().take(R621GO_522EF0_ENTRIES) {
            if val != 0 {
                if lo != 0 {
                    mem.insert(hi, val);
                } else {
                    lo = val;
                }
                hi = ptr;
            }
        }
        (lo, hi)
    }

    #[test]
    fn r621go_522ef0_rebuild_qword_chain_from_table() {
        assert_eq!(R621GO_522EF0_SEED_LO, [0u32; 7]);
        assert_eq!(R621GO_522EF0_SEED_HI, [0u32; 7]);
        assert_eq!(R621GO_522EF0_TABLE_NONZERO, [0u32; 7]);
        assert_eq!(R621GO_522EF0_ENTRIES, 1600);
        assert_eq!(R621GO_522EF0_TABLE_TOP_VA, 0x0087_E3AC);
        assert_eq!(R621GO_522EF0_LAST_ENTRY_VA, 0x0087_B1B4);
        assert_eq!(
            R621GO_522EF0_TABLE_TOP_VA - 8 * 1599,
            R621GO_522EF0_LAST_ENTRY_VA
        );
        let table = [
            (0u32, 0u32),
            (10, 0x1000),
            (0, 77),
            (20, 0x2000),
            (30, 0x3000),
        ];
        let mut mem = BTreeMap::new();
        assert_eq!(
            r621go_522ef0_rebuild((0, 0), &table, &mut mem),
            (10, 0x3000)
        );
        assert_eq!(mem.get(&0x1000), Some(&20));
        assert_eq!(mem.get(&0x2000), Some(&30));
        assert_eq!(mem.len(), 2);
        let mut mem = BTreeMap::new();
        assert_eq!(
            r621go_522ef0_rebuild((99, 0x5000), &table[1..], &mut mem),
            (99, 0x3000)
        );
        assert_eq!(mem.get(&0x5000), Some(&10));
        assert_eq!(mem.get(&0x1000), Some(&20));
        assert_eq!(mem.get(&0x2000), Some(&30));
        assert_eq!(mem.len(), 3);
        let mut mem = BTreeMap::new();
        assert_eq!(r621go_522ef0_rebuild((0, 0), &[], &mut mem), (0, 0));
        assert!(mem.is_empty());
        let mut mem = BTreeMap::new();
        assert_eq!(
            r621go_522ef0_rebuild((0, 0), &[(10, 0x1000)], &mut mem),
            (10, 0x1000)
        );
        assert!(mem.is_empty());
        let mut many = vec![(0u32, 0u32); 1601];
        many[1599] = (7, 0xAAAA);
        many[1600] = (8, 0xBBBB);
        let mut mem = BTreeMap::new();
        assert_eq!(r621go_522ef0_rebuild((0, 0), &many, &mut mem), (7, 0xAAAA));
        assert!(mem.is_empty());
        code_has(10, &[0xC7, 0x45, 0xF8, 0xAC, 0xE3, 0x87, 0x00]);
        code_has(10, &[0x81, 0x7D, 0xFC, 0x40, 0x06, 0x00, 0x00]);
        code_has(10, &[0x83, 0x6D, 0xF8, 0x08]);
        code_has(10, &[0x8B, 0x45, 0xF8, 0x8B, 0x30]);
        code_has(10, &[0x8B, 0x45, 0xF8, 0x8B, 0x40, 0x04, 0x89, 0x45, 0xEC]);
        code_has(10, &[0x83, 0x7D, 0xE8, 0x00]);
        code_has(10, &[0x89, 0x30]);
        assert!(R621GO_DIRECT_CALLS[10].is_empty());
    }

    // ---- sub_525100 ----
    fn r621go_525100_reset(
        a: &mut [u32; 2],
        b: &mut [u32; 4],
        c: &mut [u32; 2],
        d: &mut [u32; 2],
        s: &mut [u32; 5],
        limit: &mut u32,
    ) -> u32 {
        for i in 0..2 {
            a[i] = 0;
            b[2 * i] = 0;
            c[i] = 0;
            d[i] = 0;
        }
        s[0] = 0;
        s[1] = 0;
        s[2] = 0;
        s[3] = 0;
        *limit = R621GO_525100_LIMIT_IMM;
        s[4] = 0;
        1
    }

    #[test]
    fn r621go_525100_reset_two_slot_counters_and_limit() {
        assert_eq!(R621GO_525100_LOOP_BOUND, 2);
        assert_eq!(R621GO_525100_ZERO_VAS.len(), 13);
        assert_eq!(R621GO_525100_ZERO_VAS[0], 0x0087_EE5C);
        assert_eq!(R621GO_525100_ZERO_VAS[12], 0x0087_EE7C);
        assert_eq!(R621GO_525100_ZERO_DUMPS, [0u32; 7]);
        assert_eq!(R621GO_525100_LIMIT, [0x0001_86A0u32; 7]);
        assert_eq!(R621GO_525100_LIMIT_IMM, 100_000);
        assert_eq!(R621GO_525100_LIMIT_VA, 0x005B_F2B4);
        let mut a = [1u32, 2];
        let mut b = [1u32, 2, 3, 4];
        let mut c = [5u32, 6];
        let mut d = [7u32, 8];
        let mut s = [1u32, 1, 1, 1, 1];
        let mut limit = 0u32;
        assert_eq!(
            r621go_525100_reset(&mut a, &mut b, &mut c, &mut d, &mut s, &mut limit),
            1
        );
        assert_eq!(a, [0u32; 2]);
        assert_eq!(b, [0u32, 2, 0, 4]);
        assert_eq!(c, [0u32; 2]);
        assert_eq!(d, [0u32; 2]);
        assert_eq!(s, [0u32; 5]);
        assert_eq!(limit, 100_000);
        assert_eq!(limit, R621GO_525100_LIMIT[0]);
        assert_eq!(0x186A0u32, 100_000);
        assert_eq!(R621GO_525100_ARRAY_A, 0x0087_EE5C);
        assert_eq!(R621GO_525100_ARRAY_B, 0x0087_F318);
        assert_eq!(R621GO_525100_ARRAY_C, 0x0087_EE74);
        assert_eq!(R621GO_525100_ARRAY_D, 0x0087_EE84);
        code_has(11, &[0x83, 0x7D, 0xFC, 0x02]);
        code_has(11, &[0x89, 0x34, 0x85, 0x5C, 0xEE, 0x87, 0x00]);
        code_has(11, &[0x89, 0x34, 0xC5, 0x18, 0xF3, 0x87, 0x00]);
        code_has(11, &[0x89, 0x34, 0x85, 0x74, 0xEE, 0x87, 0x00]);
        code_has(11, &[0x89, 0x34, 0x85, 0x84, 0xEE, 0x87, 0x00]);
        code_has(11, &[0xB9, 0xA0, 0x86, 0x01, 0x00]);
        code_has(11, &[0x89, 0x0D, 0xB4, 0xF2, 0x5B, 0x00]);
        code_has(11, &[0x89, 0x1D, 0x7C, 0xEE, 0x87, 0x00]);
        assert!(R621GO_DIRECT_CALLS[11].is_empty());
    }

    // ---- sub_44F750 ----
    fn r621go_44f750_build(src: Option<&str>) -> Option<([u8; 140], u32)> {
        let s = src?;
        let mut b = [0u8; 140];
        b[0] = R621GO_44F750_KIND;
        b[4..8].copy_from_slice(&R621GO_44F750_WIDTH.to_le_bytes());
        b[8..19].copy_from_slice(b"----------\0");
        let bytes = s.as_bytes();
        let n = bytes.len().min(R621GO_44F750_MAX_TEXT);
        b[R621GO_44F750_TEXT_OFF..R621GO_44F750_TEXT_OFF + n].copy_from_slice(&bytes[..n]);
        b[R621GO_44F750_TRAILING_ZERO_OFF] = 0;
        Some((b, 1))
    }

    #[test]
    fn r621go_44f750_banner_struct_rule_and_format() {
        assert_eq!(R621GO_44F750_RULE, "----------");
        assert_eq!(R621GO_44F750_RULE.len(), 10);
        assert_eq!(R621GO_44F750_RULE.as_bytes(), [0x2D; 10]);
        assert_eq!(R621GO_44F750_FMT, "Leaving -> \"%s\"");
        assert_eq!(R621GO_44F750_DUMP_TEXT_EMPTY, [0u8; 4]);
        assert_eq!(R621GO_44F750_FLAG, [0u32; 7]);
        assert_eq!(R621GO_44F750_KIND, 13);
        assert_eq!(R621GO_44F750_WIDTH, 3);
        assert_eq!(R621GO_44F750_TEXT_OFF, 19);
        assert_eq!(R621GO_44F750_MAX_TEXT, 120);
        assert_eq!(R621GO_44F750_STRUCT_LEN, 140);
        assert_eq!(R621GO_44F750_TRAILING_ZERO_OFF, 139);
        let text = R621GO_44F750_SAMPLE_TEXT;
        assert_eq!(text.len(), 13);
        let (b, flag) = r621go_44f750_build(Some(text)).unwrap();
        assert_eq!(flag, 1);
        assert_eq!(b[0], 0x0D);
        assert_eq!(&b[4..8], &[3, 0, 0, 0]);
        assert_eq!(&b[8..19], b"----------\0");
        assert_eq!(&b[19..32], text.as_bytes());
        assert_eq!(b[32], 0);
        assert_eq!(b[139], 0);
        assert!(r621go_44f750_build(None).is_none());
        let long = "x".repeat(130);
        let (b2, _) = r621go_44f750_build(Some(&long)).unwrap();
        assert!(b2[19..139].iter().all(|&c| c == b'x'));
        assert_eq!(b2[139], 0);
        let (b3, _) = r621go_44f750_build(Some("")).unwrap();
        assert!(b3[19..140].iter().all(|&c| c == 0));
        assert_eq!(b3[0], 0x0D);
        code_has(12, &[0xC6, 0x45, 0xF2, 0x0D]);
        code_has(12, &[0xC7, 0x45, 0xF6, 0x03, 0x00, 0x00, 0x00]);
        code_has(12, &[0xBB, 0x78, 0x00, 0x00, 0x00]);
        code_has(12, &[0xE8, 0x99, 0xD8, 0x0F, 0x00]);
        code_has(12, &[0xBE, 0x86, 0x34, 0x59, 0x00]);
        code_has(12, &[0xE8, 0xC5, 0x04, 0x00, 0x00]);
        code_has(12, &[0x89, 0x1D, 0x6C, 0x61, 0x67, 0x00]);
        code_has(12, &[0x83, 0x7D, 0x7E, 0x00]);
        assert_eq!(
            R621GO_DIRECT_CALLS[12],
            &[(0x32u8, 0x0054_D020u32), (0x66u8, 0x0044_FC80u32)]
        );
    }

    // ---- sub_47A070 ----
    fn r621go_47a070_write(table: &mut [[u32; 3]], idx: u8, src: [u32; 3]) -> u32 {
        table[idx as usize] = src;
        src[2]
    }

    #[test]
    fn r621go_47a070_write_three_fields_to_indexed_row() {
        assert_eq!(R621GO_47A070_TABLE_VA, 0x007C_4D90);
        assert_eq!(R621GO_47A070_STRIDE, 112);
        assert_eq!(R621GO_47A070_INDEX_OFF, 1);
        assert_eq!(R621GO_47A070_SRC_OFF, 4);
        assert_eq!(R621GO_47A070_NONZERO_COUNT, 118);
        assert_eq!(R621GO_47A070_NONZERO_INDICES.len(), 118);
        assert_eq!(R621GO_47A070_NONZERO_INDICES[0], 126);
        assert_eq!(R621GO_47A070_NONZERO_INDICES[117], 255);
        assert_eq!(
            R621GO_47A070_ROW126,
            [0x451C_4000, 0x4496_0000, 0x44B5_4000]
        );
        assert_eq!(R621GO_47A070_ROW141, [0x3F80_0000; 3]);
        assert_eq!(
            R621GO_47A070_ROW129,
            [0x0096_96C8, 0x0000_001E, 0x0000_005A]
        );
        assert_eq!(
            R621GO_47A070_ROW255,
            [0xC632_C632, 0xBE10_BE10, 0xBE10_BE10]
        );
        assert_eq!(
            R621GO_47A070_TABLE_VA + 112 * 255,
            R621GO_47A070_LAST_ROW_VA
        );
        let mut t = vec![[0u32; 3]; 256];
        assert_eq!(
            r621go_47a070_write(&mut t, 141, R621GO_47A070_ROW141),
            0x3F80_0000
        );
        assert_eq!(t[141], R621GO_47A070_ROW141);
        assert_eq!(
            r621go_47a070_write(&mut t, 126, R621GO_47A070_ROW126),
            0x44B5_4000
        );
        assert_eq!(t[126], R621GO_47A070_ROW126);
        assert_eq!(r621go_47a070_write(&mut t, 129, R621GO_47A070_ROW129), 0x5A);
        assert_eq!(t[129], R621GO_47A070_ROW129);
        assert_eq!(
            r621go_47a070_write(&mut t, 255, R621GO_47A070_ROW255),
            0xBE10_BE10
        );
        assert_eq!(t[255], R621GO_47A070_ROW255);
        assert_eq!(t[0], [0u32; 3]);
        assert_eq!(t[125], [0u32; 3]);
        for idx in [126u8, 129, 141, 255] {
            assert_ne!(t[idx as usize], [0u32; 3]);
        }
        code_has(13, &[0xC1, 0xE2, 0x04]);
        code_has(13, &[0x8D, 0x04, 0xD5, 0x00, 0x00, 0x00, 0x00]);
        code_has(13, &[0x29, 0xD0]);
        code_has(13, &[0x8B, 0x52, 0x04]);
        code_has(13, &[0x8B, 0x40, 0x08]);
        code_has(13, &[0x8B, 0x40, 0x0C]);
        code_has(13, &[0x89, 0x90, 0x90, 0x4D, 0x7C, 0x00]);
        code_has(13, &[0x89, 0x82, 0x94, 0x4D, 0x7C, 0x00]);
        code_has(13, &[0x89, 0x82, 0x98, 0x4D, 0x7C, 0x00]);
        assert!(R621GO_DIRECT_CALLS[13].is_empty());
    }
}
