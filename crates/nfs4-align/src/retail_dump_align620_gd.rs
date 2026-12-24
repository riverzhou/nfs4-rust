//! Round 620 Batch GD -- dump-numeric alignment of 14 functions (95-97 B).
//!
//! Evidence: every code byte, direct `call rel32` target and immediate below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! The dump globals/tables quoted in the tests were read through the same kit.

#![allow(dead_code)]

pub const R620GD_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R620GD_NAMES: [&str; 14] = [
    "sub_468620",
    "sub_479B20",
    "sub_4C03B0",
    "sub_5697B0",
    "sub_56E340",
    "sub_575810",
    "sub_4609B0",
    "sub_488700",
    "sub_4B7640",
    "sub_544FC0",
    "sub_552BD0",
    "sub_56FAD0",
    "sub_4CD120",
    "sub_4CEAC0",
];

pub const R620GD_EAS: [u32; 14] = [
    0x0046_8620,
    0x0047_9B20,
    0x004C_03B0,
    0x0056_97B0,
    0x0056_E340,
    0x0057_5810,
    0x0046_09B0,
    0x0048_8700,
    0x004B_7640,
    0x0054_4FC0,
    0x0055_2BD0,
    0x0056_FAD0,
    0x004C_D120,
    0x004C_EAC0,
];

pub const R620GD_SIZES: [u16; 14] = [95, 95, 95, 95, 95, 95, 96, 96, 96, 96, 96, 96, 97, 97];

pub const R620GD_CODE_SHA256: [&str; 14] = [
    "714941f26f3822494a89815a7c22268f49e82ca480ddb7d74d3099aa9bea9fda",
    "9bb0cbe7018a3bf772b536909138581ddda09659941b7dcb15fe34e2d6bb8562",
    "cc30736fc435fde677ad88837b0c1a77535ee89cbe839c931e9796caf5f9d346",
    "7ed468567527f74efce1f275e676ceb7053fec18cb019a3458981513b9e71516",
    "2cc8704f2bf7ca28ba8d5e5b9b4e2c490dd67623f51fd200ca794b0a2b814a68",
    "0725a5f173a6b44d22a86920c0b4754a6c269130bfc97a9415550c07e32d8b01",
    "1c8687871811eb86c672e40e9745b2da97d353fbd8455faff8a51c8a40108e6a",
    "a7abdeae4e895963cc98e1c910421b522c6681876332c0049b6d0e8b02458dc0",
    "84e8ed34c9ad72ec2ed870a7bdf409bc12ee4a6ab1a5021c1651de94f8d194ca",
    "b1a9da81ff49307a442485d09a22e4bcd3912cb04da848048b88d9681ed76550",
    "390a87ec4b6d205593c953f45a56ecf58e963e3716d2a2df4b50c9301ef8f41c",
    "eecfdf24e6572432715fd438f9163aba676b4c753faf32260b18fe6be465aaaa",
    "3fc29ea30ba4719d0ba90522552cf1befbceb68f258cde68952636ae0ffe257f",
    "31bedff9e84d999b7708914df79e6ed52e787eb12112b8471bc6144694af1026",
];

pub const R620GD_CODE_FNV64: [u64; 14] = [
    0x9D5754BC6A94E6AB,
    0x9ADC6AEEC1992092,
    0xD0BB201C71EBD50D,
    0x002DADB589C9C29E,
    0x8A3C107C06CC9EB0,
    0xCC93F07A9438EBBE,
    0x8EC5E50B315514F3,
    0x557877909C11A755,
    0xD82009CAA5D31C0B,
    0x981CBC36FAFDFE71,
    0xA228DEDE7C5B9DB2,
    0xEDF2F6FF786C8CD0,
    0xEA24089DE0E0BB59,
    0xE86FA284C3E3A200,
];

pub const R620GD_CODE: [&[u8]; 14] = [
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x31, 0xD2, 0x89, 0x55, 0xF8, 0x89, 0x55, 0xF8,
        0xEB, 0x06, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x3B, 0x05, 0x44, 0x4A,
        0x68, 0x00, 0x7D, 0x33, 0x8B, 0x55, 0xF8, 0x8D, 0x04, 0xD5, 0x00, 0x00, 0x00, 0x00, 0x01,
        0xD0, 0xC1, 0xE0, 0x02, 0x29, 0xD0, 0xC1, 0xE0, 0x03, 0x05, 0x54, 0x4A, 0x68, 0x00, 0x83,
        0xC0, 0x26, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xE8, 0x27, 0x43, 0x08, 0x00, 0x85, 0xC0,
        0x74, 0xC4, 0x8B, 0x45, 0xF8, 0x89, 0xEC, 0x5D, 0x5A, 0xC3, 0xB8, 0xFF, 0xFF, 0xFF, 0xFF,
        0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x8C, 0x00, 0x00, 0x00, 0x81, 0xED, 0x82, 0x00, 0x00,
        0x00, 0x31, 0xD2, 0x89, 0x55, 0x7E, 0x89, 0x55, 0x7A, 0xEB, 0x0D, 0xC7, 0x45, 0x7E, 0x01,
        0x00, 0x00, 0x00, 0x8B, 0x45, 0x7A, 0xFF, 0x45, 0x7A, 0x8B, 0x45, 0x7A, 0x3B, 0x05, 0x1C,
        0x47, 0x7C, 0x00, 0x7D, 0x17, 0x8B, 0x45, 0x7E, 0x8D, 0x55, 0xF6, 0xE8, 0x43, 0x42, 0xFF,
        0xFF, 0x85, 0xC0, 0x74, 0xE0, 0x83, 0x7D, 0x66, 0x00, 0x75, 0xD3, 0xEB, 0xD8, 0x31, 0xC0,
        0xE8, 0x20, 0x0C, 0x0D, 0x00, 0x83, 0x7D, 0x7E, 0x00, 0x75, 0xBA, 0x8D, 0xA5, 0x82, 0x00,
        0x00, 0x00, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x55, 0x89, 0xE5, 0x83, 0x3D, 0xC4, 0x1C, 0x74, 0x00, 0xFF, 0x74,
        0x49, 0x8B, 0x0D, 0xE4, 0x4B, 0x7C, 0x00, 0x85, 0xC9, 0x75, 0x3F, 0xE8, 0xC1, 0xFE, 0xFF,
        0xFF, 0xBB, 0x01, 0x00, 0x00, 0x00, 0xBA, 0x70, 0x15, 0x4C, 0x00, 0x8B, 0x35, 0x94, 0x3B,
        0x85, 0x00, 0xA3, 0xC8, 0x1C, 0x74, 0x00, 0x89, 0x0D, 0xCC, 0x1C, 0x74, 0x00, 0x89, 0x0D,
        0xD0, 0x1C, 0x74, 0x00, 0xB9, 0x0A, 0x00, 0x00, 0x00, 0x89, 0x1D, 0x68, 0x1D, 0x74, 0x00,
        0x89, 0xC3, 0x89, 0xF0, 0xE8, 0xFC, 0x8E, 0x05, 0x00, 0xE8, 0x07, 0x00, 0x00, 0x00, 0x5D,
        0x5E, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x52, 0x6A, 0xF6, 0x2E, 0xFF, 0x15, 0xA0, 0xF5, 0x58, 0x00, 0x89, 0xC2, 0x85, 0xC0,
        0x74, 0x05, 0x83, 0xF8, 0xFF, 0x75, 0x05, 0xE8, 0x45, 0x00, 0x00, 0x00, 0xE8, 0x54, 0xFE,
        0xFF, 0xFF, 0x6A, 0xF5, 0x2E, 0xFF, 0x15, 0xA0, 0xF5, 0x58, 0x00, 0x89, 0xC2, 0x85, 0xC0,
        0x74, 0x05, 0x83, 0xF8, 0xFF, 0x75, 0x05, 0xE8, 0x27, 0x00, 0x00, 0x00, 0xE8, 0x36, 0xFE,
        0xFF, 0xFF, 0x6A, 0xF4, 0x2E, 0xFF, 0x15, 0xA0, 0xF5, 0x58, 0x00, 0x89, 0xC2, 0x85, 0xC0,
        0x74, 0x05, 0x83, 0xF8, 0xFF, 0x75, 0x05, 0xE8, 0x09, 0x00, 0x00, 0x00, 0xE8, 0x18, 0xFE,
        0xFF, 0xFF, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x56, 0x57, 0x89, 0xC6, 0x89, 0xD7, 0x8B, 0x50, 0x18, 0x52, 0xFF, 0x15, 0xF0,
        0xF4, 0x58, 0x00, 0x8B, 0x5E, 0x08, 0x85, 0xDB, 0x74, 0x12, 0x89, 0xD8, 0x8B, 0x56, 0x14,
        0xFF, 0x56, 0x10, 0x39, 0xF8, 0x73, 0x06, 0x8B, 0x1B, 0x85, 0xDB, 0x75, 0xEE, 0x85, 0xDB,
        0x75, 0x11, 0x8B, 0x4E, 0x18, 0x51, 0xFF, 0x15, 0xD0, 0xF5, 0x58, 0x00, 0x89, 0xD8, 0x5F,
        0x5E, 0x59, 0x5B, 0xC3, 0x89, 0xD8, 0x8B, 0x56, 0x14, 0xFF, 0x56, 0x10, 0x39, 0xF8, 0x74,
        0xE3, 0x31, 0xDB, 0x8B, 0x4E, 0x18, 0x51, 0xFF, 0x15, 0xD0, 0xF5, 0x58, 0x00, 0x89, 0xD8,
        0x5F, 0x5E, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x81, 0xEC, 0x84, 0x00, 0x00, 0x00, 0xB9, 0x01, 0x00, 0x00, 0x00, 0xA1,
        0xAC, 0x79, 0x5C, 0x00, 0x89, 0x04, 0x24, 0x31, 0xC0, 0x8B, 0x90, 0xB0, 0x1E, 0xA1, 0x00,
        0x85, 0xD2, 0x74, 0x22, 0x83, 0x7A, 0x08, 0x00, 0x74, 0x08, 0x41, 0x8B, 0x5A, 0x28, 0x89,
        0x5C, 0x8C, 0xFC, 0x83, 0xBA, 0x2C, 0x02, 0x00, 0x00, 0x00, 0x74, 0x0B, 0x41, 0x8B, 0x92,
        0x4C, 0x02, 0x00, 0x00, 0x89, 0x54, 0x8C, 0xFC, 0x83, 0xC0, 0x04, 0x83, 0xF8, 0x40, 0x75,
        0xCC, 0x89, 0xE2, 0x89, 0xC8, 0xE8, 0x3B, 0x12, 0xFD, 0xFF, 0x81, 0xC4, 0x84, 0x00, 0x00,
        0x00, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x89, 0x45, 0xEC, 0x89, 0x55, 0xF0, 0x89, 0x5D, 0xF4,
        0x89, 0x4D, 0xF8, 0x8B, 0x45, 0xEC, 0x8B, 0x04, 0x85, 0x84, 0x18, 0x68, 0x00, 0x89, 0x45,
        0xFC, 0x83, 0x7D, 0xF8, 0x00, 0x74, 0x09, 0x8B, 0x45, 0xF8, 0x8B, 0x55, 0xFC, 0x89, 0x42,
        0x5C, 0x83, 0x7D, 0xF0, 0x00, 0x74, 0x09, 0x8B, 0x45, 0xFC, 0x80, 0x60, 0x08, 0xFE, 0xEB,
        0x07, 0x8B, 0x45, 0xFC, 0x80, 0x48, 0x08, 0x01, 0x83, 0x7D, 0xF4, 0x00, 0x74, 0x0B, 0x8B,
        0x45, 0xFC, 0x80, 0x60, 0x08, 0x7F, 0x89, 0xEC, 0x5D, 0xC3, 0x8B, 0x45, 0xFC, 0x80, 0x48,
        0x08, 0x80, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x8B, 0x45, 0xF4,
        0xFF, 0x80, 0x84, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF4, 0x8B, 0x80, 0xD4, 0x00, 0x00, 0x00,
        0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x75, 0x0E, 0x8B, 0x45, 0xF8, 0x8B, 0x55, 0xF4,
        0x89, 0x82, 0xD4, 0x00, 0x00, 0x00, 0xEB, 0x1A, 0x8B, 0x45, 0xFC, 0x83, 0x38, 0x00, 0x74,
        0x0A, 0x8B, 0x45, 0xFC, 0x8B, 0x00, 0x89, 0x45, 0xFC, 0xEB, 0xEE, 0x8B, 0x45, 0xF8, 0x8B,
        0x55, 0xFC, 0x89, 0x02, 0x8B, 0x45, 0xF4, 0xE8, 0xC9, 0xFE, 0xFF, 0xFF, 0xB8, 0x01, 0x00,
        0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xBB,
        0x10, 0x00, 0x00, 0x00, 0x05, 0x74, 0x01, 0x00, 0x00, 0x31, 0xD2, 0xE8, 0xB1, 0xF5, 0x08,
        0x00, 0x8B, 0x45, 0xFC, 0xE8, 0xE9, 0xCA, 0x09, 0x00, 0x8B, 0x55, 0xFC, 0xBB, 0x10, 0x00,
        0x00, 0x00, 0x81, 0xC2, 0x74, 0x01, 0x00, 0x00, 0x31, 0xC0, 0xE8, 0x64, 0xCC, 0x09, 0x00,
        0x8B, 0x55, 0xFC, 0x89, 0x82, 0x60, 0x01, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0x83, 0xB8, 0x60,
        0x01, 0x00, 0x00, 0x00, 0x74, 0x07, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x02, 0x31, 0xC0,
        0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x83, 0x3D,
        0x84, 0x19, 0x8C, 0x00, 0x02, 0x74, 0x08, 0x8B, 0x45, 0xFC, 0xE8, 0x12, 0xFB, 0xFF, 0xFF,
        0x83, 0x3D, 0x84, 0x19, 0x8C, 0x00, 0x02, 0x75, 0x31, 0xE8, 0x24, 0x7A, 0x00, 0x00, 0x8B,
        0x1D, 0x80, 0x19, 0x8C, 0x00, 0x8B, 0x35, 0x7C, 0x19, 0x8C, 0x00, 0x8B, 0x0D, 0x78, 0x19,
        0x8C, 0x00, 0x53, 0x8B, 0x5D, 0xFC, 0x56, 0x8B, 0x15, 0x74, 0x19, 0x8C, 0x00, 0xA1, 0x70,
        0x19, 0x8C, 0x00, 0xE8, 0xFD, 0x0B, 0x01, 0x00, 0xE8, 0x18, 0x7A, 0x00, 0x00, 0x89, 0xEC,
        0x5D, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x52, 0x83, 0x3D, 0x64, 0x44, 0x5C, 0x00, 0x00, 0x75, 0x52, 0xA3, 0x60, 0x44, 0x5C,
        0x00, 0x85, 0xC0, 0x75, 0x0A, 0xC7, 0x05, 0x60, 0x44, 0x5C, 0x00, 0x90, 0x01, 0x00, 0x00,
        0xA1, 0x60, 0x44, 0x5C, 0x00, 0x8B, 0x15, 0x48, 0x9A, 0x5B, 0x00, 0xC1, 0xE0, 0x02, 0xFF,
        0x52, 0x14, 0x8B, 0x1D, 0x60, 0x44, 0x5C, 0x00, 0xA3, 0x64, 0x44, 0x5C, 0x00, 0x31, 0xC0,
        0x85, 0xDB, 0x7E, 0x1D, 0x56, 0x51, 0x31, 0xD2, 0x8B, 0x0D, 0x64, 0x44, 0x5C, 0x00, 0x8B,
        0x35, 0x60, 0x44, 0x5C, 0x00, 0x89, 0x04, 0x11, 0x40, 0x83, 0xC2, 0x04, 0x39, 0xF0, 0x7C,
        0xE9, 0x59, 0x5E, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x56, 0x89, 0xD6, 0x89, 0xD9, 0x8B, 0x50, 0x30, 0x85, 0xD2, 0x74, 0x08, 0x83, 0xFA,
        0x01, 0x74, 0x17, 0x5E, 0x59, 0xC3, 0x89, 0xCA, 0x8B, 0x58, 0x34, 0x89, 0xF0, 0xE8, 0x6F,
        0x8B, 0xFD, 0xFF, 0x66, 0xC7, 0x01, 0x02, 0x00, 0x5E, 0x59, 0xC3, 0x8D, 0x53, 0x02, 0x89,
        0xF0, 0xBB, 0x04, 0x00, 0x00, 0x00, 0xE8, 0x58, 0x8B, 0xFD, 0xFF, 0xBB, 0x06, 0x00, 0x00,
        0x00, 0x8D, 0x51, 0x06, 0x8D, 0x46, 0x04, 0xE8, 0x48, 0x8B, 0xFD, 0xFF, 0xBB, 0x02, 0x00,
        0x00, 0x00, 0x8D, 0x51, 0x0C, 0x8D, 0x46, 0x0A, 0xE8, 0x38, 0x8B, 0xFD, 0xFF, 0x66, 0xC7,
        0x01, 0x06, 0x00, 0x5E, 0x59, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x83, 0x3D, 0xA0, 0x8A, 0x7C, 0x00,
        0x00, 0x75, 0x08, 0x8B, 0x45, 0xFC, 0xE8, 0xB6, 0xFB, 0xFF, 0xFF, 0x83, 0x3D, 0x40, 0x3D,
        0x7C, 0x00, 0x01, 0x74, 0x21, 0x8B, 0x45, 0xFC, 0x83, 0x38, 0x01, 0x74, 0x19, 0x8B, 0x45,
        0xFC, 0xE8, 0x4D, 0x10, 0x00, 0x00, 0x83, 0x3D, 0xE0, 0x85, 0x7C, 0x00, 0x00, 0x74, 0x08,
        0x8B, 0x45, 0xFC, 0xE8, 0x1C, 0x9E, 0x01, 0x00, 0x83, 0x3D, 0xA0, 0x8A, 0x7C, 0x00, 0x00,
        0x74, 0x08, 0x8B, 0x45, 0xFC, 0xE8, 0x7B, 0xFB, 0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0xE8, 0x73,
        0xEB, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x89, 0x5D, 0xF8,
        0x89, 0x4D, 0xFC, 0xC1, 0x65, 0x18, 0x02, 0x8B, 0x45, 0xFC, 0x0F, 0xAF, 0x45, 0x10, 0x03,
        0x45, 0xF8, 0xC1, 0xE0, 0x02, 0x01, 0x45, 0xF0, 0x8B, 0x45, 0x0C, 0x0F, 0xAF, 0x45, 0x14,
        0x03, 0x45, 0x08, 0xC1, 0xE0, 0x02, 0x01, 0x45, 0xF4, 0xFF, 0x4D, 0x1C, 0x83, 0x7D, 0x1C,
        0xFF, 0x74, 0x1C, 0x8B, 0x5D, 0x18, 0x8B, 0x55, 0xF4, 0x8B, 0x45, 0xF0, 0xE8, 0x53, 0x9B,
        0x07, 0x00, 0x8B, 0x45, 0x10, 0xC1, 0xE0, 0x02, 0x01, 0x45, 0xF0, 0x8B, 0x45, 0x14, 0xEB,
        0xD5, 0x89, 0xEC, 0x5D, 0xC2, 0x18, 0x00,
    ],
];

pub const R620GD_DIRECT_CALLS: [&[(u8, u32)]; 14] = [
    &[(0x44, 0x004E_C990)],
    &[(0x38, 0x0046_DDA0), (0x4B, 0x0054_A790)],
    &[
        (0x1A, 0x004C_0290),
        (0x4F, 0x0051_9300),
        (0x54, 0x004C_0410),
    ],
    &[
        (0x16, 0x0056_9810),
        (0x1B, 0x0056_9624),
        (0x34, 0x0056_9810),
        (0x39, 0x0056_9624),
        (0x52, 0x0056_9810),
        (0x57, 0x0056_9624),
    ],
    &[],
    &[(0x50, 0x0054_6AA0)],
    &[],
    &[(0x52, 0x0048_8620)],
    &[
        (0x1A, 0x0054_6C10),
        (0x22, 0x0055_4150),
        (0x37, 0x0055_42E0),
    ],
    &[
        (0x19, 0x0054_4AF0),
        (0x27, 0x0054_CA10),
        (0x4E, 0x0055_5C10),
        (0x53, 0x0054_CA30),
    ],
    &[],
    &[
        (0x1C, 0x0054_8660),
        (0x33, 0x0054_8660),
        (0x43, 0x0054_8660),
        (0x53, 0x0054_8660),
    ],
    &[
        (0x15, 0x004C_CCF0),
        (0x2E, 0x004C_E1A0),
        (0x3F, 0x004E_6F80),
        (0x50, 0x004C_CCF0),
        (0x58, 0x004C_BCF0),
    ],
    &[(0x48, 0x0054_8660)],
];

// ---- sub_468620: first record (stride 0x118, rect at +0x26) containing (460,365) --
// sub_4EC990 reads int16 {left, top, width, height} at +0 and compares
// top < 365 && top + height > 365 && left < 460 && left + width > 460.
pub const R620GD_468620_COUNT_VA: u32 = 0x0068_4A44;
pub const R620GD_468620_COUNT: [u32; 7] = [0; 7];
pub const R620GD_468620_TABLE_VA: u32 = 0x0068_4A54;
pub const R620GD_468620_RECT_OFF: u32 = 0x26;
pub const R620GD_468620_STRIDE: u32 = 0x118;
pub const R620GD_468620_Y_VA: u32 = 0x0082_1B30;
pub const R620GD_468620_Y: [u32; 7] = [365; 7];
pub const R620GD_468620_X_VA: u32 = 0x0082_1B34;
pub const R620GD_468620_X: [u32; 7] = [460; 7];
pub const R620GD_468620_NONE: i32 = -1;

// ---- sub_479B20: retry loop over dword_7C471C records until v1[28]==0 ------------
// sub_46DDA0(index, buf) fills a 33-dword buffer; flag is buf[28] at ebp+0x66.
// sub_54A790 scans 16 16-byte timer records at 0x9E7064: {fn, arg, due, pending}.
pub const R620GD_479B20_COUNT_VA: u32 = 0x007C_471C;
pub const R620GD_479B20_COUNT: [u32; 7] = [1; 7];
pub const R620GD_479B20_OBJ_VA: u32 = 0x0068_9448;
pub const R620GD_479B20_OBJ0: [u32; 7] = [
    0x0DB9_7664,
    0x181A_2F1C,
    0x1819_29AC,
    0x1819_DC8C,
    0x1818_5D44,
    0x06FE_DBE4,
    0x17FB_5514,
];
pub const R620GD_479B20_FLAG_INDEX: u32 = 28;
pub const R620GD_479B20_FLAG_OFF: u32 = 0x66;
pub const R620GD_479B20_MAX_INDEX: u32 = 0x10;
pub const R620GD_479B20_NOW_VA: u32 = 0x009E_6D50;
pub const R620GD_479B20_NOW: [u32; 7] = [4067, 3961, 3963, 4528, 4528, 2331, 5713];
pub const R620GD_479B20_LAST_VA: u32 = 0x005C_3AB8;
pub const R620GD_479B20_LAST: [u32; 7] = [0x0FE0, 0x0F76, 0x0F7A, 0x11AD, 0x11AF, 0x091A, 0x164D];
pub const R620GD_479B20_TIMER_VA: u32 = 0x009E_7064;
pub const R620GD_479B20_TIMER_STRIDE: u32 = 16;
pub const R620GD_479B20_TIMER_FNS: [u32; 3] = [0x0058_04A0, 0x0055_3C90, 0x0054_A068];
pub const R620GD_479B20_TIMER_ARGS: [u32; 3] = [1, 4, 0];
pub const R620GD_479B20_TIMER_DUE: [[u32; 3]; 7] = [
    [4065, 4068, 4064],
    [3959, 3962, 3958],
    [3963, 3966, 3962],
    [4526, 4527, 4525],
    [4528, 4528, 4527],
    [2332, 2334, 2331],
    [5710, 5713, 5709],
];

// ---- sub_4C03B0: guarded init; gate dword_741CC4==-1 and busy dword_7C4BE4!=0 --
pub const R620GD_4C03B0_GATE_VA: u32 = 0x0074_1CC4;
pub const R620GD_4C03B0_GATE: [i32; 7] = [-1; 7];
pub const R620GD_4C03B0_BUSY_VA: u32 = 0x007C_4BE4;
pub const R620GD_4C03B0_BUSY: [u32; 7] = [0; 7];
pub const R620GD_4C03B0_OUT_VA: [u32; 4] = [0x0074_1CC8, 0x0074_1CCC, 0x0074_1CD0, 0x0074_1D68];
pub const R620GD_4C03B0_OUT: [u32; 7] = [0; 7];
pub const R620GD_4C03B0_CTX_VA: u32 = 0x0085_3B94;
pub const R620GD_4C03B0_CTX: [u32; 7] = [
    0x05C3_0878,
    0x032A_0878,
    0x0335_0878,
    0x032C_0878,
    0x032A_0878,
    0,
    0x0322_0878,
];
pub const R620GD_4C03B0_DELAY: u32 = 10;
pub const R620GD_4C03B0_CALLBACK: u32 = 0x004C_1570;

// ---- sub_5697B0: CRT stdio init for handles -10, -11, -12 (GetStdHandle IAT) ----
pub const R620GD_5697B0_IAT_VA: u32 = 0x0058_F5A0;
pub const R620GD_5697B0_IAT: [u32; 7] = [
    0x761A_19A0,
    0x761A_19A0,
    0x761A_19A0,
    0x761A_19A0,
    0x761A_19A0,
    0x7673_19A0,
    0x7673_19A0,
];
pub const R620GD_5697B0_STD_HANDLES: [u32; 3] = [0xFFFF_FFF6, 0xFFFF_FFF5, 0xFFFF_FFF4];
pub const R620GD_5697B0_INVALID: [u32; 2] = [0, 0xFFFF_FFFF];
pub const R620GD_5697B0_CREATE_EVENT: u32 = 0x0056_9810;
pub const R620GD_5697B0_REGISTER: u32 = 0x0056_9624;
pub const R620GD_5697B0_FALLBACK_VA: u32 = 0x005C_6CE8;
pub const R620GD_5697B0_FALLBACK: [u32; 7] = [0x8000_0000; 7];

// ---- sub_56E340: sorted-list lookup by key; returns node only on exact equality --
pub const R620GD_56E340_HEAD_OFF: u32 = 8;
pub const R620GD_56E340_CMP_OFF: u32 = 0x10;
pub const R620GD_56E340_CTX_OFF: u32 = 0x14;
pub const R620GD_56E340_CS_OFF: u32 = 0x18;
pub const R620GD_56E340_ENTER_IAT_VA: u32 = 0x0058_F4F0;
pub const R620GD_56E340_ENTER_IAT: [u32; 7] = [
    0x778E_00C0,
    0x778E_00C0,
    0x778E_00C0,
    0x778E_00C0,
    0x778E_00C0,
    0x77B8_00C0,
    0x77B8_00C0,
];
pub const R620GD_56E340_LEAVE_IAT_VA: u32 = 0x0058_F5D0;
pub const R620GD_56E340_LEAVE_IAT: [u32; 7] = [
    0x778D_E8C0,
    0x778D_E8C0,
    0x778D_E8C0,
    0x778D_E8C0,
    0x778D_E8C0,
    0x77B7_E8C0,
    0x77B7_E8C0,
];

// ---- sub_575810: gather wait handles from 16 objects at dword_A11EB0 -----------
pub const R620GD_575810_OBJ_VA: u32 = 0x00A1_1EB0;
pub const R620GD_575810_SLOTS: u32 = 16;
pub const R620GD_575810_SLOT_BYTES: u32 = 4;
pub const R620GD_575810_ALL_NULL: [u32; 16] = [0; 16];
pub const R620GD_575810_FIRST_VA: u32 = 0x005C_79AC;
pub const R620GD_575810_FIRST: [u32; 7] = [0; 7];
pub const R620GD_575810_GATE_A_OFF: u32 = 8;
pub const R620GD_575810_HANDLE_A_OFF: u32 = 0x28;
pub const R620GD_575810_GATE_B_OFF: u32 = 0x22C;
pub const R620GD_575810_HANDLE_B_OFF: u32 = 0x24C;
pub const R620GD_575810_FRAME_BYTES: u32 = 0x84;
pub const R620GD_575810_MAX_COUNT: u32 = 33;

// ---- sub_4609B0: select window object dword_681884[i], set +0x5c and flags +8 ----
pub const R620GD_4609B0_TABLE_VA: u32 = 0x0068_1884;
pub const R620GD_4609B0_TABLE: [u32; 5] = [0; 5];
pub const R620GD_4609B0_AFTER_VA: u32 = 0x0068_1898;
pub const R620GD_4609B0_VERSION_WORDS: [u32; 4] = [0x7372_6556, 0x3A6E_6F69, 0x352E_3420, 0x30];
pub const R620GD_4609B0_HANDLE_OFF: u32 = 0x5C;
pub const R620GD_4609B0_FLAGS_OFF: u32 = 8;
pub const R620GD_4609B0_BIT_A: u8 = 1;
pub const R620GD_4609B0_BIT_B: u8 = 0x80;

// ---- sub_488700: append node to singly linked list at +0xD4, bump count +0x84 --
pub const R620GD_488700_COUNT_OFF: u32 = 0x84;
pub const R620GD_488700_HEAD_OFF: u32 = 0xD4;
pub const R620GD_488700_NEXT_OFF: u32 = 0;
pub const R620GD_488700_CALLBACK: u32 = 0x0048_8620;
pub const R620GD_488700_RET: i32 = 1;

// ---- sub_4B7640: zero 0x10 bytes at +0x174, init, store handle at +0x160 --------
pub const R620GD_4B7640_ZERO_OFF: u32 = 0x174;
pub const R620GD_4B7640_ZERO_LEN: u32 = 0x10;
pub const R620GD_4B7640_OUT_OFF: u32 = 0x160;
pub const R620GD_4B7640_MEMSET: u32 = 0x0054_6C10;
pub const R620GD_4B7640_INIT: u32 = 0x0055_4150;
pub const R620GD_4B7640_CREATE: u32 = 0x0055_42E0;

// ---- sub_544FC0: mode dword_8C1984==2 draws via 555C10(272,192,96,96,0,96) -----
pub const R620GD_544FC0_MODE_VA: u32 = 0x008C_1984;
pub const R620GD_544FC0_MODE: [u32; 7] = [2; 7];
pub const R620GD_544FC0_ARGS_VA: [u32; 5] = [
    0x008C_1970,
    0x008C_1974,
    0x008C_1978,
    0x008C_197C,
    0x008C_1980,
];
pub const R620GD_544FC0_ARGS: [u32; 5] = [0x110, 0xC0, 0x60, 0x60, 0];
pub const R620GD_544FC0_ARG6: u32 = 0x60;
pub const R620GD_544FC0_DRAW: u32 = 0x0055_5C10;

// ---- sub_552BD0: one-time 400-entry identity index table via vtable[+0x14] ------
pub const R620GD_552BD0_READY_VA: u32 = 0x005C_4464;
pub const R620GD_552BD0_READY: [u32; 7] = [
    0x092D_F9D0,
    0x0694_F9D0,
    0x069F_F9D0,
    0x0696_F9D0,
    0x0694_F9D0,
    0x0694_F9D0,
    0x068C_F9D0,
];
pub const R620GD_552BD0_COUNT_VA: u32 = 0x005C_4460;
pub const R620GD_552BD0_COUNT: [u32; 7] = [400; 7];
pub const R620GD_552BD0_DEFAULT: u32 = 400;
pub const R620GD_552BD0_VTABLE_VA: u32 = 0x005B_9A48;
pub const R620GD_552BD0_VTABLE: [u32; 7] = [0x005C_59F4; 7];
pub const R620GD_552BD0_ALLOC_SLOT: u32 = 0x14;
pub const R620GD_552BD0_ALLOC_FN: u32 = 0x0055_B820;
pub const R620GD_552BD0_LAST: [u32; 7] = [399; 7];

// ---- sub_56FAD0: mode +0x30; 0 = copy len(+0x34) bytes, 1 = 4/6/2 segments ------
pub const R620GD_56FAD0_MODE_OFF: u32 = 0x30;
pub const R620GD_56FAD0_LEN_OFF: u32 = 0x34;
pub const R620GD_56FAD0_COPY: u32 = 0x0054_8660;
pub const R620GD_56FAD0_HDR_MODE0: u16 = 2;
pub const R620GD_56FAD0_HDR_MODE1: u16 = 6;
pub const R620GD_56FAD0_SEG_DST: [u32; 3] = [0, 4, 0xA];
pub const R620GD_56FAD0_SEG_SRC: [u32; 3] = [2, 6, 0xC];
pub const R620GD_56FAD0_SEG_LEN: [u32; 3] = [4, 6, 2];

// ---- sub_4CD120: three guards + 4CCCF0/4CE1A0/4E6F80/4CBCF0 sequence -----------
pub const R620GD_4CD120_A_VA: u32 = 0x007C_8AA0;
pub const R620GD_4CD120_A: [u32; 7] = [0; 7];
pub const R620GD_4CD120_B_VA: u32 = 0x007C_3D40;
pub const R620GD_4CD120_B: [u32; 7] = [0; 7];
pub const R620GD_4CD120_C_VA: u32 = 0x007C_85E0;
pub const R620GD_4CD120_C: [u32; 7] = [0; 7];

// ---- sub_4CEAC0: 2-D row blit; 4*a9 bytes per row, a10 rows, returns 4*a8 ------
pub const R620GD_4CEAC0_CALL: u32 = 0x0054_8660;
pub const R620GD_4CEAC0_ARG_DST_STRIDE: u32 = 0x10; // a7 (dwords)
pub const R620GD_4CEAC0_ARG_SRC_STRIDE: u32 = 0x14; // a8 (dwords)
pub const R620GD_4CEAC0_ARG_WIDTH: u32 = 0x18; // a9 (dwords), shifted <<2
pub const R620GD_4CEAC0_ARG_ROWS: u32 = 0x1C; // a10
pub const R620GD_4CEAC0_RET_FACTOR: u32 = 4;
pub const R620GD_4CEAC0_FLAG_VA: u32 = 0x007C_4CF8;
pub const R620GD_4CEAC0_FLAG: [u32; 7] = [0; 7];
pub const R620GD_4CEAC0_BUDGET_VA: u32 = 0x0085_3A98;
pub const R620GD_4CEAC0_BUDGET: [u32; 7] = [0xF00, 0xF00, 0xF00, 0xF00, 0xF00, 0x280, 0xF00];
pub const R620GD_4CEAC0_BUDGET_LIMIT: u32 = 320;

#[cfg(test)]
mod tests {
    use super::*;

    fn r620gd_fnv64(data: &[u8]) -> u64 {
        let mut h: u64 = 0xCBF2_9CE4_8422_2325;
        for &b in data {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    fn r620gd_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
        let end = off.checked_add(5)?;
        if code.get(off..end)?.first() != Some(&0xE8) {
            return None;
        }
        let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
        Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
    }

    #[test]
    fn r620gd_dump_code_table_matches_7_of_7_shapes() {
        assert_eq!(R620GD_NAMES.len(), 14);
        assert_eq!(R620GD_EAS.len(), 14);
        assert_eq!(R620GD_SIZES.len(), 14);
        assert_eq!(R620GD_CODE_SHA256.len(), 14);
        assert_eq!(R620GD_CODE_FNV64.len(), 14);
        assert_eq!(R620GD_CODE.len(), 14);
        assert_eq!(R620GD_DIRECT_CALLS.len(), 14);
        assert_eq!(R620GD_DUMPS.len(), 7);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R620GD_CODE[i].len(),
                R620GD_SIZES[i] as usize,
                "{}",
                R620GD_NAMES[i]
            );
            assert_eq!(
                r620gd_fnv64(R620GD_CODE[i]),
                R620GD_CODE_FNV64[i],
                "{}",
                R620GD_NAMES[i]
            );
            assert_eq!(R620GD_CODE_SHA256[i].len(), 64);
            for &(off, target) in R620GD_DIRECT_CALLS[i] {
                assert_eq!(
                    r620gd_call_target(R620GD_CODE[i], R620GD_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R620GD_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 31);
        assert_eq!(R620GD_SIZES.iter().map(|&s| s as u32).sum::<u32>(), 1340);
        assert_eq!(R620GD_SIZES.iter().filter(|&&s| s == 95).count(), 6);
        assert_eq!(R620GD_SIZES.iter().filter(|&&s| s == 96).count(), 6);
        assert_eq!(R620GD_SIZES.iter().filter(|&&s| s == 97).count(), 2);
        assert_eq!(R620GD_EAS[0], 0x0046_8620);
        assert_eq!(R620GD_EAS[13], 0x004C_EAC0);
        assert_eq!(R620GD_NAMES[0], "sub_468620");
        assert_eq!(R620GD_NAMES[13], "sub_4CEAC0");
    }

    #[test]
    fn r620gd_468620_first_record_whose_rect_contains_460_365() {
        assert_eq!(R620GD_468620_COUNT, [0; 7]);
        assert_eq!(R620GD_468620_Y, [365; 7]);
        assert_eq!(R620GD_468620_X, [460; 7]);
        assert_eq!(R620GD_468620_NONE, -1);
        assert_eq!(R620GD_468620_RECT_OFF, 0x26);
        assert_eq!(R620GD_468620_TABLE_VA + R620GD_468620_RECT_OFF, 0x0068_4A7A);
        // lea eax,[edx*8]; add eax,edx; shl eax,2; sub eax,edx; shl eax,3
        fn stride(i: u32) -> u32 {
            let a = i * 8;
            let a = a + i;
            let a = a << 2;
            let a = a - i;
            a << 3
        }
        assert_eq!(stride(1), R620GD_468620_STRIDE);
        assert_eq!(stride(3), 0x348);
        assert_eq!(stride(3), 3 * R620GD_468620_STRIDE);
        // sub_4EC990: rect {left, top, width, height} i16; strict < and >.
        fn hit(rect: (i16, i16, i16, i16), x: i32, y: i32) -> bool {
            let (left, top, w, h) = rect;
            let (left, top, w, h) = (left as i32, top as i32, w as i32, h as i32);
            top < y && top + h > y && left < x && left + w > x
        }
        assert!(hit((459, 364, 2, 2), 460, 365));
        assert!(!hit((460, 365, 10, 10), 460, 365));
        assert!(!hit((400, 300, 60, 65), 460, 365));
        assert!(hit((400, 300, 61, 66), 460, 365));
        fn find(count: u32, rects: &[(i16, i16, i16, i16)], x: i32, y: i32) -> i32 {
            for (i, &r) in rects.iter().take(count as usize).enumerate() {
                if hit(r, x, y) {
                    return i as i32;
                }
            }
            R620GD_468620_NONE
        }
        assert_eq!(find(R620GD_468620_COUNT[0], &[], 460, 365), -1);
        assert_eq!(
            find(
                3,
                &[(0, 0, 1, 1), (400, 300, 61, 66), (0, 0, 1, 1)],
                460,
                365
            ),
            1
        );
        assert_eq!(
            &R620GD_CODE[0][0x1A..0x20],
            &[0x3B, 0x05, 0x44, 0x4A, 0x68, 0x00]
        );
        assert_eq!(&R620GD_CODE[0][0x2E..0x31], &[0xC1, 0xE0, 0x02]);
        assert_eq!(&R620GD_CODE[0][0x31..0x33], &[0x29, 0xD0]);
        assert_eq!(&R620GD_CODE[0][0x33..0x36], &[0xC1, 0xE0, 0x03]);
        assert_eq!(
            &R620GD_CODE[0][0x36..0x3E],
            &[0x05, 0x54, 0x4A, 0x68, 0x00, 0x83, 0xC0, 0x26]
        );
        assert_eq!(&R620GD_CODE[0][0x55..0x5A], &[0xB8, 0xFF, 0xFF, 0xFF, 0xFF]);
    }

    #[test]
    fn r620gd_479b20_retries_while_record_flag_and_scans_timers() {
        assert_eq!(R620GD_479B20_COUNT, [1; 7]);
        assert!(R620GD_479B20_OBJ0.iter().all(|&p| p != 0));
        assert_eq!(R620GD_479B20_MAX_INDEX, 0x10);
        assert_eq!(R620GD_479B20_FLAG_INDEX * 4, 0x70);
        assert_eq!(R620GD_479B20_FLAG_INDEX * 4 - 0x0A, R620GD_479B20_FLAG_OFF);
        assert_eq!(R620GD_479B20_FLAG_OFF, 0x66);
        // sub_54A790: dword_5C3AB8 != dword_9E6D50 -> store now, run due timers.
        for d in 0..7 {
            assert!(R620GD_479B20_LAST[d] < R620GD_479B20_NOW[d]);
        }
        let ready = |d: usize| -> Vec<usize> {
            (0..3)
                .filter(|&i| {
                    R620GD_479B20_TIMER_FNS[i] != 0
                        && R620GD_479B20_NOW[d] >= R620GD_479B20_TIMER_DUE[d][i]
                })
                .collect()
        };
        assert_eq!(ready(0), vec![0, 2]);
        assert_eq!(ready(5), vec![2]);
        assert_eq!(ready(3), vec![0, 1, 2]);
        assert_eq!(ready(4), vec![0, 1, 2]);
        assert_eq!(R620GD_479B20_TIMER_STRIDE, 16);
        assert_eq!(
            R620GD_479B20_TIMER_VA + 15 * R620GD_479B20_TIMER_STRIDE + 16,
            0x009E_7164
        );
        // sub_46DDA0 guards: a1 >= 0x10 -> null; dword_689448[a1] == 0 -> null.
        fn record_ok(index: u32, table: &[u32; 16], buf_flag: u32) -> bool {
            index < R620GD_479B20_MAX_INDEX && table[index as usize] != 0 && buf_flag != 0
        }
        let mut table = [0u32; 16];
        table[0] = R620GD_479B20_OBJ0[0];
        assert!(record_ok(0, &table, 1));
        assert!(!record_ok(0, &table, 0));
        assert!(!record_ok(16, &table, 1));
        assert!(!record_ok(1, &table, 1));
        // do { v3 = 0; scan; if any -> v3 = 1; sub_54A790(); } while (v3);
        fn passes(flags: &[u32]) -> u32 {
            if flags.iter().any(|&f| f != 0) {
                2
            } else {
                1
            }
        }
        assert_eq!(passes(&[0, 0]), 1);
        assert_eq!(passes(&[1]), 2);
        assert_eq!(passes(&[1, 1]), 2);
        assert_eq!(
            &R620GD_CODE[1][0x2A..0x31],
            &[0x3B, 0x05, 0x1C, 0x47, 0x7C, 0x00, 0x7D]
        );
        assert_eq!(&R620GD_CODE[1][0x38..0x3D], &[0xE8, 0x43, 0x42, 0xFF, 0xFF]);
        assert_eq!(&R620GD_CODE[1][0x41..0x45], &[0x83, 0x7D, 0x66, 0x00]);
        assert_eq!(&R620GD_CODE[1][0x45..0x49], &[0x75, 0xD3, 0xEB, 0xD8]);
        assert_eq!(&R620GD_CODE[1][0x4B..0x50], &[0xE8, 0x20, 0x0C, 0x0D, 0x00]);
        assert_eq!(&R620GD_CODE[1][0x50..0x54], &[0x83, 0x7D, 0x7E, 0x00]);
        assert_eq!(&R620GD_CODE[1][0x54..0x56], &[0x75, 0xBA]);
    }

    #[test]
    fn r620gd_4c03b0_guarded_init_is_inert_when_gate_is_minus_one() {
        assert_eq!(R620GD_4C03B0_GATE, [-1; 7]);
        assert_eq!(R620GD_4C03B0_BUSY, [0; 7]);
        assert_eq!(R620GD_4C03B0_OUT, [0; 7]);
        assert_eq!(R620GD_4C03B0_DELAY, 10);
        assert_eq!(R620GD_4C03B0_CALLBACK, 0x004C_1570);
        assert!(R620GD_4C03B0_CTX[0..5].iter().all(|&p| p != 0));
        assert_eq!(R620GD_4C03B0_CTX[5], 0);
        let fire = |gate: i32, busy: u32| gate != -1 && busy == 0;
        assert!(!fire(R620GD_4C03B0_GATE[0], R620GD_4C03B0_BUSY[0]));
        assert!(!fire(-1, 0));
        assert!(!fire(0, 1));
        assert!(fire(0, 0));
        assert!(fire(7, 0));
        // If it fires: 741CC8 = 4C0290(), 741CCC = 741CD0 = ecx, 741D68 = 1,
        // 519300(ctx, 4C1570, 10, eax), then 4C0410().
        fn fired_effects(gate: i32, busy: u32) -> Vec<u32> {
            if !(gate != -1 && busy == 0) {
                return vec![];
            }
            vec![0x4C_0290, 0x4C_1570, 0x51_9300, 0x4C_0410]
        }
        assert!(fired_effects(-1, 0).is_empty());
        assert_eq!(
            fired_effects(1, 0),
            vec![0x4C_0290, 0x4C_1570, 0x51_9300, 0x4C_0410]
        );
        assert_eq!(
            &R620GD_CODE[2][0x07..0x0E],
            &[0x83, 0x3D, 0xC4, 0x1C, 0x74, 0x00, 0xFF]
        );
        assert_eq!(
            &R620GD_CODE[2][0x10..0x16],
            &[0x8B, 0x0D, 0xE4, 0x4B, 0x7C, 0x00]
        );
        assert_eq!(&R620GD_CODE[2][0x24..0x29], &[0xBA, 0x70, 0x15, 0x4C, 0x00]);
        assert_eq!(
            &R620GD_CODE[2][0x29..0x2F],
            &[0x8B, 0x35, 0x94, 0x3B, 0x85, 0x00]
        );
        assert_eq!(&R620GD_CODE[2][0x2F..0x34], &[0xA3, 0xC8, 0x1C, 0x74, 0x00]);
        assert_eq!(
            &R620GD_CODE[2][0x34..0x3A],
            &[0x89, 0x0D, 0xCC, 0x1C, 0x74, 0x00]
        );
        assert_eq!(&R620GD_CODE[2][0x40..0x45], &[0xB9, 0x0A, 0x00, 0x00, 0x00]);
        assert_eq!(&R620GD_CODE[2][0x4F..0x54], &[0xE8, 0xFC, 0x8E, 0x05, 0x00]);
        assert_eq!(&R620GD_CODE[2][0x54..0x59], &[0xE8, 0x07, 0x00, 0x00, 0x00]);
    }

    #[test]
    fn r620gd_5697b0_initializes_three_std_handles() {
        assert_eq!(
            R620GD_5697B0_STD_HANDLES,
            [-10i32 as u32, -11i32 as u32, -12i32 as u32]
        );
        assert_eq!(R620GD_5697B0_INVALID, [0, 0xFFFF_FFFF]);
        assert_eq!(R620GD_5697B0_FALLBACK, [0x8000_0000; 7]);
        assert_eq!(R620GD_5697B0_IAT[0], 0x761A_19A0);
        assert_eq!(R620GD_5697B0_IAT[5], 0x7673_19A0);
        assert_eq!(R620GD_5697B0_IAT[6], 0x7673_19A0);
        fn init(handles: [u32; 3]) -> (u32, u32) {
            let mut created = 0;
            let mut registered = 0;
            for h in handles {
                if R620GD_5697B0_INVALID.contains(&h) {
                    created += 1;
                }
                registered += 1;
            }
            (created, registered)
        }
        assert_eq!(init([0, 0xFFFF_FFFF, 0x1234]), (2, 3));
        assert_eq!(init([1, 2, 3]), (0, 3));
        assert_eq!(init([0, 0, 0]), (3, 3));
        let calls = R620GD_DIRECT_CALLS[3];
        assert_eq!(calls.len(), 6);
        assert_eq!(calls.iter().filter(|&&(_, t)| t == 0x0056_9810).count(), 3);
        assert_eq!(calls.iter().filter(|&&(_, t)| t == 0x0056_9624).count(), 3);
        assert_eq!(
            calls,
            &[
                (0x16, 0x0056_9810),
                (0x1B, 0x0056_9624),
                (0x34, 0x0056_9810),
                (0x39, 0x0056_9624),
                (0x52, 0x0056_9810),
                (0x57, 0x0056_9624),
            ]
        );
        assert_eq!(&R620GD_CODE[3][0x02..0x04], &[0x6A, 0xF6]);
        assert_eq!(
            &R620GD_CODE[3][0x04..0x0B],
            &[0x2E, 0xFF, 0x15, 0xA0, 0xF5, 0x58, 0x00]
        );
        assert_eq!(
            &R620GD_CODE[3][0x0D..0x14],
            &[0x85, 0xC0, 0x74, 0x05, 0x83, 0xF8, 0xFF]
        );
        assert_eq!(&R620GD_CODE[3][0x20..0x22], &[0x6A, 0xF5]);
        assert_eq!(&R620GD_CODE[3][0x3E..0x40], &[0x6A, 0xF4]);
        assert_eq!(&R620GD_CODE[3][0x5C..0x5F], &[0x5A, 0x59, 0xC3]);
    }

    #[test]
    fn r620gd_56e340_sorted_list_lookup_returns_only_exact_key() {
        assert_eq!(R620GD_56E340_HEAD_OFF, 8);
        assert_eq!(R620GD_56E340_CMP_OFF, 0x10);
        assert_eq!(R620GD_56E340_CTX_OFF, 0x14);
        assert_eq!(R620GD_56E340_CS_OFF, 0x18);
        assert_eq!(R620GD_56E340_ENTER_IAT[0], 0x778E_00C0);
        assert_eq!(R620GD_56E340_ENTER_IAT[5], 0x77B8_00C0);
        assert_eq!(R620GD_56E340_LEAVE_IAT[0], 0x778D_E8C0);
        assert_eq!(R620GD_56E340_LEAVE_IAT[6], 0x77B7_E8C0);
        #[derive(Clone, Copy)]
        struct Node {
            key: u32,
            next: usize,
        }
        // next uses 1-based node index, 0 = null (matches the dump-linked layout).
        fn lookup(nodes: &[Node], head: usize, a2: u32) -> Option<usize> {
            let mut i = head;
            while i != 0 {
                if nodes[i - 1].key >= a2 {
                    break;
                }
                i = nodes[i - 1].next;
            }
            if i == 0 {
                return None;
            }
            if nodes[i - 1].key == a2 {
                Some(i - 1)
            } else {
                None
            }
        }
        let nodes = [
            Node { key: 1, next: 2 },
            Node { key: 3, next: 3 },
            Node { key: 5, next: 0 },
        ];
        assert_eq!(lookup(&nodes, 1, 3), Some(1));
        assert_eq!(lookup(&nodes, 1, 4), None);
        assert_eq!(lookup(&nodes, 1, 0), None);
        assert_eq!(lookup(&nodes, 1, 5), Some(2));
        assert_eq!(lookup(&nodes, 1, 6), None);
        assert_eq!(lookup(&nodes, 1, 1), Some(0));
        assert_eq!(lookup(&nodes, 0, 3), None);
        assert_eq!(&R620GD_CODE[4][0x08..0x0B], &[0x8B, 0x50, 0x18]);
        assert_eq!(
            &R620GD_CODE[4][0x0C..0x12],
            &[0xFF, 0x15, 0xF0, 0xF4, 0x58, 0x00]
        );
        assert_eq!(&R620GD_CODE[4][0x12..0x15], &[0x8B, 0x5E, 0x08]);
        assert_eq!(
            &R620GD_CODE[4][0x1B..0x21],
            &[0x8B, 0x56, 0x14, 0xFF, 0x56, 0x10]
        );
        assert_eq!(&R620GD_CODE[4][0x21..0x25], &[0x39, 0xF8, 0x73, 0x06]);
        assert_eq!(
            &R620GD_CODE[4][0x25..0x2B],
            &[0x8B, 0x1B, 0x85, 0xDB, 0x75, 0xEE]
        );
        assert_eq!(&R620GD_CODE[4][0x2B..0x2F], &[0x85, 0xDB, 0x75, 0x11]);
        assert_eq!(&R620GD_CODE[4][0x2F..0x32], &[0x8B, 0x4E, 0x18]);
        assert_eq!(
            &R620GD_CODE[4][0x33..0x39],
            &[0xFF, 0x15, 0xD0, 0xF5, 0x58, 0x00]
        );
        assert_eq!(
            &R620GD_CODE[4][0x45..0x4C],
            &[0xFF, 0x56, 0x10, 0x39, 0xF8, 0x74, 0xE3]
        );
        assert_eq!(&R620GD_CODE[4][0x4C..0x4E], &[0x31, 0xDB]);
    }

    #[test]
    fn r620gd_575810_collects_wait_handles_from_16_slots() {
        assert_eq!(R620GD_575810_ALL_NULL, [0; 16]);
        assert_eq!(R620GD_575810_FIRST, [0; 7]);
        assert_eq!(R620GD_575810_SLOTS * R620GD_575810_SLOT_BYTES, 0x40);
        assert_eq!(1 + 2 * R620GD_575810_SLOTS, R620GD_575810_MAX_COUNT);
        assert_eq!(R620GD_575810_MAX_COUNT * 4, R620GD_575810_FRAME_BYTES);
        assert_eq!(R620GD_575810_GATE_A_OFF, 8);
        assert_eq!(R620GD_575810_HANDLE_A_OFF, 0x28);
        assert_eq!(R620GD_575810_GATE_B_OFF, 0x22C);
        assert_eq!(R620GD_575810_HANDLE_B_OFF, 0x24C);
        fn collect(first: u32, objs: &[Option<(bool, u32, bool, u32)>]) -> Vec<u32> {
            let mut v = vec![first];
            for o in objs {
                if let Some((ga, ha, gb, hb)) = o {
                    if *ga {
                        v.push(*ha);
                    }
                    if *gb {
                        v.push(*hb);
                    }
                }
            }
            v
        }
        let none: [Option<(bool, u32, bool, u32)>; 16] = [None; 16];
        assert_eq!(collect(R620GD_575810_FIRST[0], &none), vec![0]);
        let objs = [
            Some((true, 7, true, 8)),
            None,
            Some((false, 9, true, 10)),
            Some((true, 11, false, 12)),
        ];
        assert_eq!(collect(0, &objs), vec![0, 7, 8, 10, 11]);
        // all 16 objects with both gates set -> 1 + 32 = 33 handles.
        let full: Vec<Option<(bool, u32, bool, u32)>> = (0..16)
            .map(|i| Some((true, i * 2, true, i * 2 + 1)))
            .collect();
        assert_eq!(collect(0, &full).len(), 33);
        assert_eq!(*collect(0, &full).last().unwrap(), 31);
        assert_eq!(
            &R620GD_CODE[5][0x03..0x09],
            &[0x81, 0xEC, 0x84, 0x00, 0x00, 0x00]
        );
        assert_eq!(&R620GD_CODE[5][0x09..0x0E], &[0xB9, 0x01, 0x00, 0x00, 0x00]);
        assert_eq!(&R620GD_CODE[5][0x0E..0x13], &[0xA1, 0xAC, 0x79, 0x5C, 0x00]);
        assert_eq!(
            &R620GD_CODE[5][0x18..0x1E],
            &[0x8B, 0x90, 0xB0, 0x1E, 0xA1, 0x00]
        );
        assert_eq!(&R620GD_CODE[5][0x22..0x26], &[0x83, 0x7A, 0x08, 0x00]);
        assert_eq!(&R620GD_CODE[5][0x28..0x2C], &[0x41, 0x8B, 0x5A, 0x28]);
        assert_eq!(
            &R620GD_CODE[5][0x30..0x37],
            &[0x83, 0xBA, 0x2C, 0x02, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R620GD_CODE[5][0x3A..0x40],
            &[0x8B, 0x92, 0x4C, 0x02, 0x00, 0x00]
        );
        assert_eq!(
            &R620GD_CODE[5][0x44..0x4C],
            &[0x83, 0xC0, 0x04, 0x83, 0xF8, 0x40, 0x75, 0xCC]
        );
        assert_eq!(&R620GD_CODE[5][0x50..0x55], &[0xE8, 0x3B, 0x12, 0xFD, 0xFF]);
    }

    #[test]
    fn r620gd_4609b0_sets_window_handle_and_two_flag_bits() {
        assert_eq!(R620GD_4609B0_TABLE, [0; 5]);
        assert_eq!(
            R620GD_4609B0_VERSION_WORDS,
            [
                u32::from_le_bytes(*b"Vers"),
                u32::from_le_bytes(*b"ion:"),
                u32::from_le_bytes(*b" 4.5"),
                0x30
            ]
        );
        assert_eq!(R620GD_4609B0_HANDLE_OFF, 0x5C);
        assert_eq!(R620GD_4609B0_FLAGS_OFF, 8);
        fn apply(flags: u8, a2: bool, a3: Option<u32>, a4: bool, handle: &mut u32) -> (u8, u32) {
            if let Some(v) = a3 {
                *handle = v;
            }
            let mut f = flags;
            if a2 {
                f &= !R620GD_4609B0_BIT_A;
            } else {
                f |= R620GD_4609B0_BIT_A;
            }
            if a4 {
                f &= !R620GD_4609B0_BIT_B;
            } else {
                f |= R620GD_4609B0_BIT_B;
            }
            (f, *handle)
        }
        let mut h = 0xDEAD_BEEF;
        assert_eq!(apply(0xFF, true, None, true, &mut h), (0x7E, 0xDEAD_BEEF));
        assert_eq!(apply(0x00, false, None, false, &mut h), (0x81, 0xDEAD_BEEF));
        assert_eq!(
            apply(0xFF, true, Some(0x1234), true, &mut h),
            (0x7E, 0x1234)
        );
        assert_eq!(apply(0x7E, false, None, false, &mut h), (0xFF, 0x1234));
        assert_eq!(apply(0x81, true, None, false, &mut h), (0x80, 0x1234));
        assert_eq!(apply(0x80, false, None, true, &mut h), (0x01, 0x1234));
        assert_eq!(
            &R620GD_CODE[6][0x15..0x1C],
            &[0x8B, 0x04, 0x85, 0x84, 0x18, 0x68, 0x00]
        );
        assert_eq!(&R620GD_CODE[6][0x2B..0x2E], &[0x89, 0x42, 0x5C]);
        assert_eq!(&R620GD_CODE[6][0x37..0x3B], &[0x80, 0x60, 0x08, 0xFE]);
        assert_eq!(&R620GD_CODE[6][0x40..0x44], &[0x80, 0x48, 0x08, 0x01]);
        assert_eq!(&R620GD_CODE[6][0x4D..0x51], &[0x80, 0x60, 0x08, 0x7F]);
        assert_eq!(&R620GD_CODE[6][0x58..0x5C], &[0x80, 0x48, 0x08, 0x80]);
    }

    #[test]
    fn r620gd_488700_appends_node_at_tail_and_bumps_count() {
        assert_eq!(R620GD_488700_COUNT_OFF, 0x84);
        assert_eq!(R620GD_488700_HEAD_OFF, 0xD4);
        assert_eq!(R620GD_488700_RET, 1);
        #[derive(Default)]
        struct List {
            count: u32,
            head: Option<usize>,
            next: Vec<Option<usize>>,
        }
        impl List {
            fn append(&mut self, node: usize) -> i32 {
                self.count += 1;
                match self.head {
                    None => self.head = Some(node),
                    Some(mut cur) => {
                        while let Some(n) = self.next[cur] {
                            cur = n;
                        }
                        self.next[cur] = Some(node);
                    }
                }
                R620GD_488700_RET
            }
        }
        let mut l = List::default();
        l.next = vec![None; 3];
        assert_eq!(l.append(0), 1);
        assert_eq!((l.count, l.head), (1, Some(0)));
        assert_eq!(l.append(1), 1);
        assert_eq!((l.count, l.head), (2, Some(0)));
        assert_eq!(l.next[0], Some(1));
        assert_eq!(l.append(2), 1);
        assert_eq!(l.count, 3);
        assert_eq!(l.next[1], Some(2));
        assert_eq!(l.next[2], None);
        // walk from head
        let mut cur = l.head;
        let mut seen = vec![];
        while let Some(n) = cur {
            seen.push(n);
            cur = l.next[n];
        }
        assert_eq!(seen, vec![0, 1, 2]);
        assert_eq!(
            &R620GD_CODE[7][0x0F..0x15],
            &[0xFF, 0x80, 0x84, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R620GD_CODE[7][0x18..0x1E],
            &[0x8B, 0x80, 0xD4, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R620GD_CODE[7][0x2D..0x33],
            &[0x89, 0x82, 0xD4, 0x00, 0x00, 0x00]
        );
        assert_eq!(&R620GD_CODE[7][0x38..0x3B], &[0x83, 0x38, 0x00]);
        assert_eq!(&R620GD_CODE[7][0x4D..0x4F], &[0x89, 0x02]);
        assert_eq!(&R620GD_CODE[7][0x57..0x5C], &[0xB8, 0x01, 0x00, 0x00, 0x00]);
    }

    #[test]
    fn r620gd_4b7640_zeroes_16_bytes_then_stores_created_handle() {
        assert_eq!(R620GD_4B7640_ZERO_OFF, 0x174);
        assert_eq!(R620GD_4B7640_ZERO_LEN, 0x10);
        assert_eq!(R620GD_4B7640_OUT_OFF, 0x160);
        assert_eq!(R620GD_4B7640_ZERO_OFF + R620GD_4B7640_ZERO_LEN, 0x184);
        assert!(R620GD_4B7640_OUT_OFF < R620GD_4B7640_ZERO_OFF);
        fn init(obj: &mut [u8; 0x190], created: u32) -> bool {
            let off = R620GD_4B7640_ZERO_OFF as usize;
            obj[off..off + R620GD_4B7640_ZERO_LEN as usize].fill(0);
            let out = R620GD_4B7640_OUT_OFF as usize;
            obj[out..out + 4].copy_from_slice(&created.to_le_bytes());
            created != 0
        }
        let mut obj = [0xFFu8; 0x190];
        assert!(init(&mut obj, 0x1234_5678));
        assert_eq!(&obj[0x174..0x184], &[0u8; 16]);
        assert_eq!(&obj[0x160..0x164], &[0x78, 0x56, 0x34, 0x12]);
        assert_eq!(obj[0x164], 0xFF);
        assert!(!init(&mut obj, 0));
        assert_eq!(&obj[0x160..0x164], &[0, 0, 0, 0]);
        assert_eq!(&R620GD_CODE[8][0x0E..0x13], &[0xBB, 0x10, 0x00, 0x00, 0x00]);
        assert_eq!(&R620GD_CODE[8][0x13..0x18], &[0x05, 0x74, 0x01, 0x00, 0x00]);
        assert_eq!(&R620GD_CODE[8][0x1A..0x1F], &[0xE8, 0xB1, 0xF5, 0x08, 0x00]);
        assert_eq!(&R620GD_CODE[8][0x22..0x27], &[0xE8, 0xE9, 0xCA, 0x09, 0x00]);
        assert_eq!(
            &R620GD_CODE[8][0x2F..0x35],
            &[0x81, 0xC2, 0x74, 0x01, 0x00, 0x00]
        );
        assert_eq!(&R620GD_CODE[8][0x37..0x3C], &[0xE8, 0x64, 0xCC, 0x09, 0x00]);
        assert_eq!(
            &R620GD_CODE[8][0x3F..0x45],
            &[0x89, 0x82, 0x60, 0x01, 0x00, 0x00]
        );
        assert_eq!(
            &R620GD_CODE[8][0x48..0x4F],
            &[0x83, 0xB8, 0x60, 0x01, 0x00, 0x00, 0x00]
        );
        assert_eq!(&R620GD_CODE[8][0x51..0x56], &[0xB8, 0x01, 0x00, 0x00, 0x00]);
    }

    #[test]
    fn r620gd_544fc0_mode2_draws_with_272_192_96_96_0_96() {
        assert_eq!(R620GD_544FC0_MODE, [2; 7]);
        assert_eq!(R620GD_544FC0_ARGS, [0x110, 0xC0, 0x60, 0x60, 0]);
        assert_eq!(R620GD_544FC0_ARG6, 0x60);
        assert_eq!(R620GD_544FC0_ARGS[0], 272);
        assert_eq!(R620GD_544FC0_ARGS[1], 192);
        assert_eq!(R620GD_544FC0_ARGS[2], 96);
        assert_eq!(R620GD_544FC0_ARGS[3], 96);
        assert_eq!(R620GD_544FC0_ARGS[4], 0);
        fn sequence(mode: u32, a1: u32) -> Vec<(&'static str, u32)> {
            let mut v = vec![];
            let mut result = a1;
            if mode != 2 {
                v.push(("544AF0", a1));
                result = 0;
            }
            if mode == 2 {
                v.push(("54CA10", 0));
                v.push(("555C10", 0));
                v.push(("54CA30", 0));
            }
            let _ = result;
            v
        }
        assert_eq!(
            sequence(2, 9),
            vec![("54CA10", 0), ("555C10", 0), ("54CA30", 0)]
        );
        assert_eq!(sequence(0, 9), vec![("544AF0", 9)]);
        assert_eq!(sequence(1, 9), vec![("544AF0", 9)]);
        assert_eq!(
            R620GD_DIRECT_CALLS[9],
            &[
                (0x19u8, 0x0054_4AF0u32),
                (0x27u8, 0x0054_CA10u32),
                (0x4Eu8, 0x0055_5C10u32),
                (0x53u8, 0x0054_CA30u32),
            ]
        );
        assert_eq!(
            &R620GD_CODE[9][0x0D..0x14],
            &[0x83, 0x3D, 0x84, 0x19, 0x8C, 0x00, 0x02]
        );
        assert_eq!(
            &R620GD_CODE[9][0x2C..0x32],
            &[0x8B, 0x1D, 0x80, 0x19, 0x8C, 0x00]
        );
        assert_eq!(
            &R620GD_CODE[9][0x32..0x38],
            &[0x8B, 0x35, 0x7C, 0x19, 0x8C, 0x00]
        );
        assert_eq!(
            &R620GD_CODE[9][0x38..0x3E],
            &[0x8B, 0x0D, 0x78, 0x19, 0x8C, 0x00]
        );
        assert_eq!(
            &R620GD_CODE[9][0x43..0x49],
            &[0x8B, 0x15, 0x74, 0x19, 0x8C, 0x00]
        );
        assert_eq!(&R620GD_CODE[9][0x49..0x4E], &[0xA1, 0x70, 0x19, 0x8C, 0x00]);
        assert_eq!(&R620GD_CODE[9][0x4E..0x53], &[0xE8, 0xFD, 0x0B, 0x01, 0x00]);
        assert_eq!(&R620GD_CODE[9][0x53..0x58], &[0xE8, 0x18, 0x7A, 0x00, 0x00]);
    }

    #[test]
    fn r620gd_552bd0_builds_identity_index_once_via_vtable_slot5() {
        assert!(R620GD_552BD0_READY.iter().all(|&p| p != 0));
        assert_eq!(R620GD_552BD0_COUNT, [400; 7]);
        assert_eq!(R620GD_552BD0_DEFAULT, 400);
        assert_eq!(R620GD_552BD0_DEFAULT, 0x190);
        assert_eq!(R620GD_552BD0_VTABLE, [0x005C_59F4; 7]);
        assert_eq!(R620GD_552BD0_ALLOC_SLOT, 0x14);
        assert_eq!(R620GD_552BD0_ALLOC_FN, 0x0055_B820);
        assert_eq!(R620GD_552BD0_LAST, [399; 7]);
        assert_eq!(400 * 4, 0x640);
        fn init(arg: u32, ready: u32, count: &mut u32, table: &mut Vec<u32>) -> u32 {
            if ready != 0 {
                return arg;
            }
            *count = if arg == 0 { R620GD_552BD0_DEFAULT } else { arg };
            table.clear();
            table.extend(0..*count);
            0
        }
        let mut count = 7u32;
        let mut table = vec![99u32];
        assert_eq!(init(9, R620GD_552BD0_READY[0], &mut count, &mut table), 9);
        assert_eq!(count, 7);
        assert_eq!(table, vec![99]);
        assert_eq!(init(0, 0, &mut count, &mut table), 0);
        assert_eq!(count, 400);
        assert_eq!(table.len(), 400);
        assert_eq!(table[0], 0);
        assert_eq!(*table.last().unwrap(), 399);
        assert!(table.iter().enumerate().all(|(i, &v)| i as u32 == v));
        assert_eq!(init(25, 0, &mut count, &mut table), 0);
        assert_eq!(count, 25);
        assert_eq!(*table.last().unwrap(), 24);
        assert_eq!(
            &R620GD_CODE[10][0x02..0x09],
            &[0x83, 0x3D, 0x64, 0x44, 0x5C, 0x00, 0x00]
        );
        assert_eq!(
            &R620GD_CODE[10][0x0B..0x10],
            &[0xA3, 0x60, 0x44, 0x5C, 0x00]
        );
        assert_eq!(
            &R620GD_CODE[10][0x14..0x1E],
            &[0xC7, 0x05, 0x60, 0x44, 0x5C, 0x00, 0x90, 0x01, 0x00, 0x00]
        );
        assert_eq!(
            &R620GD_CODE[10][0x23..0x29],
            &[0x8B, 0x15, 0x48, 0x9A, 0x5B, 0x00]
        );
        assert_eq!(&R620GD_CODE[10][0x29..0x2C], &[0xC1, 0xE0, 0x02]);
        assert_eq!(&R620GD_CODE[10][0x2C..0x2F], &[0xFF, 0x52, 0x14]);
        assert_eq!(
            &R620GD_CODE[10][0x35..0x3A],
            &[0xA3, 0x64, 0x44, 0x5C, 0x00]
        );
    }

    #[test]
    fn r620gd_56fad0_copies_sockaddr_by_mode_and_writes_header_word() {
        assert_eq!(R620GD_56FAD0_MODE_OFF, 0x30);
        assert_eq!(R620GD_56FAD0_LEN_OFF, 0x34);
        assert_eq!(R620GD_56FAD0_HDR_MODE0, 2);
        assert_eq!(R620GD_56FAD0_HDR_MODE1, 6);
        assert_eq!(R620GD_56FAD0_SEG_DST, [0, 4, 10]);
        assert_eq!(R620GD_56FAD0_SEG_SRC, [2, 6, 12]);
        assert_eq!(R620GD_56FAD0_SEG_LEN, [4, 6, 2]);
        assert_eq!(R620GD_56FAD0_SEG_LEN.iter().sum::<u32>(), 12);
        fn fill(
            mode: u32,
            len: u32,
            src: &mut [u8; 16],
            dst: &mut [u8; 16],
        ) -> Vec<(u32, u32, u32)> {
            let mut calls = vec![];
            match mode {
                0 => {
                    dst[..len as usize].copy_from_slice(&src[..len as usize]);
                    src[..2].copy_from_slice(&R620GD_56FAD0_HDR_MODE0.to_le_bytes());
                    calls.push((0, 0, len));
                }
                1 => {
                    for k in 0..3 {
                        let (d, s, l) = (
                            R620GD_56FAD0_SEG_DST[k] as usize,
                            R620GD_56FAD0_SEG_SRC[k] as usize,
                            R620GD_56FAD0_SEG_LEN[k] as usize,
                        );
                        dst[d..d + l].copy_from_slice(&src[s..s + l]);
                        calls.push((d as u32, s as u32, l as u32));
                    }
                    src[..2].copy_from_slice(&R620GD_56FAD0_HDR_MODE1.to_le_bytes());
                }
                _ => {}
            }
            calls
        }
        let mut src = [0u8; 16];
        for (i, b) in src.iter_mut().enumerate() {
            *b = 0x10 + i as u8;
        }
        let mut dst = [0u8; 16];
        assert_eq!(fill(0, 5, &mut src, &mut dst), vec![(0, 0, 5)]);
        assert_eq!(&dst[..5], &[0x10, 0x11, 0x12, 0x13, 0x14]);
        assert_eq!(&src[..2], &[2, 0]);
        let mut src = [0u8; 16];
        for (i, b) in src.iter_mut().enumerate() {
            *b = 0x20 + i as u8;
        }
        let mut dst = [0u8; 16];
        assert_eq!(
            fill(1, 0, &mut src, &mut dst),
            vec![(0, 2, 4), (4, 6, 6), (10, 12, 2)]
        );
        assert_eq!(&dst[0..4], &[0x22, 0x23, 0x24, 0x25]);
        assert_eq!(&dst[4..10], &[0x26, 0x27, 0x28, 0x29, 0x2A, 0x2B]);
        assert_eq!(&dst[10..12], &[0x2C, 0x2D]);
        assert_eq!(&src[..2], &[6, 0]);
        let mut untouched = [0xEEu8; 16];
        assert!(fill(7, 5, &mut src, &mut untouched).is_empty());
        assert_eq!(untouched, [0xEEu8; 16]);
        assert_eq!(&R620GD_CODE[11][0x06..0x09], &[0x8B, 0x50, 0x30]);
        assert_eq!(&R620GD_CODE[11][0x0D..0x10], &[0x83, 0xFA, 0x01]);
        assert_eq!(&R620GD_CODE[11][0x17..0x1A], &[0x8B, 0x58, 0x34]);
        assert_eq!(
            &R620GD_CODE[11][0x21..0x26],
            &[0x66, 0xC7, 0x01, 0x02, 0x00]
        );
        assert_eq!(
            &R620GD_CODE[11][0x29..0x2E],
            &[0x8D, 0x53, 0x02, 0x89, 0xF0]
        );
        assert_eq!(
            &R620GD_CODE[11][0x2E..0x33],
            &[0xBB, 0x04, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R620GD_CODE[11][0x38..0x3D],
            &[0xBB, 0x06, 0x00, 0x00, 0x00]
        );
        assert_eq!(&R620GD_CODE[11][0x3D..0x40], &[0x8D, 0x51, 0x06]);
        assert_eq!(&R620GD_CODE[11][0x40..0x43], &[0x8D, 0x46, 0x04]);
        assert_eq!(
            &R620GD_CODE[11][0x48..0x4D],
            &[0xBB, 0x02, 0x00, 0x00, 0x00]
        );
        assert_eq!(&R620GD_CODE[11][0x4D..0x50], &[0x8D, 0x51, 0x0C]);
        assert_eq!(&R620GD_CODE[11][0x50..0x53], &[0x8D, 0x46, 0x0A]);
        assert_eq!(
            &R620GD_CODE[11][0x58..0x5D],
            &[0x66, 0xC7, 0x01, 0x06, 0x00]
        );
    }

    #[test]
    fn r620gd_4cd120_guard_sequence_with_zero_globals() {
        assert_eq!(R620GD_4CD120_A, [0; 7]);
        assert_eq!(R620GD_4CD120_B, [0; 7]);
        assert_eq!(R620GD_4CD120_C, [0; 7]);
        fn seq(a: u32, b: u32, c: u32, self_first: u32) -> Vec<&'static str> {
            let mut v = vec![];
            if a == 0 {
                v.push("4CCCF0");
            }
            if b != 1 && self_first != 1 {
                v.push("4CE1A0");
                if c != 0 {
                    v.push("4E6F80");
                }
            }
            if a != 0 {
                v.push("4CCCF0");
            }
            v.push("4CBCF0");
            v
        }
        assert_eq!(
            seq(
                R620GD_4CD120_A[0],
                R620GD_4CD120_B[0],
                R620GD_4CD120_C[0],
                0
            ),
            vec!["4CCCF0", "4CE1A0", "4CBCF0"]
        );
        assert_eq!(
            seq(
                R620GD_4CD120_A[0],
                R620GD_4CD120_B[0],
                R620GD_4CD120_C[0],
                1
            ),
            vec!["4CCCF0", "4CBCF0"]
        );
        assert_eq!(seq(1, 1, 1, 0), vec!["4CCCF0", "4CBCF0"]);
        assert_eq!(
            seq(1, 0, 1, 0),
            vec!["4CE1A0", "4E6F80", "4CCCF0", "4CBCF0"]
        );
        assert_eq!(seq(0, 1, 0, 0), vec!["4CCCF0", "4CBCF0"]);
        assert_eq!(
            R620GD_DIRECT_CALLS[12],
            &[
                (0x15u8, 0x004C_CCF0u32),
                (0x2Eu8, 0x004C_E1A0u32),
                (0x3Fu8, 0x004E_6F80u32),
                (0x50u8, 0x004C_CCF0u32),
                (0x58u8, 0x004C_BCF0u32),
            ]
        );
        assert_eq!(
            &R620GD_CODE[12][0x09..0x10],
            &[0x83, 0x3D, 0xA0, 0x8A, 0x7C, 0x00, 0x00]
        );
        assert_eq!(
            &R620GD_CODE[12][0x1A..0x21],
            &[0x83, 0x3D, 0x40, 0x3D, 0x7C, 0x00, 0x01]
        );
        assert_eq!(&R620GD_CODE[12][0x26..0x29], &[0x83, 0x38, 0x01]);
        assert_eq!(
            &R620GD_CODE[12][0x33..0x3A],
            &[0x83, 0x3D, 0xE0, 0x85, 0x7C, 0x00, 0x00]
        );
    }

    #[test]
    fn r620gd_4ceac0_2d_row_blit_matches_hud_callsites() {
        assert_eq!(R620GD_4CEAC0_ARG_DST_STRIDE, 0x10);
        assert_eq!(R620GD_4CEAC0_ARG_SRC_STRIDE, 0x14);
        assert_eq!(R620GD_4CEAC0_ARG_WIDTH, 0x18);
        assert_eq!(R620GD_4CEAC0_ARG_ROWS, 0x1C);
        assert_eq!(R620GD_4CEAC0_RET_FACTOR, 4);
        assert_eq!(R620GD_4CEAC0_FLAG, [0; 7]);
        assert!(R620GD_4CEAC0_BUDGET
            .iter()
            .all(|&b| b > R620GD_4CEAC0_BUDGET_LIMIT));
        assert_eq!(R620GD_4CEAC0_BUDGET[5], 0x280);
        assert_eq!(R620GD_4CEAC0_BUDGET[0], 0xF00);
        #[allow(clippy::too_many_arguments)]
        fn blit(
            a1: i32,
            a2: i32,
            a3: i32,
            a4: i32,
            a5: i32,
            a6: i32,
            a7: i32,
            a8: i32,
            a9: i32,
            a10: i32,
        ) -> (Vec<(i32, i32, i32)>, i32) {
            let mut dst = a1 + 4 * (a4 + a7 * a3);
            let mut src = a2 + 4 * (a5 + a8 * a6);
            let mut rows = a10;
            let mut calls = vec![];
            loop {
                let count = 4 * a9;
                rows -= 1;
                if rows == -1 {
                    break;
                }
                calls.push((dst, src, count));
                dst += 4 * a7;
                src += 4 * a8;
            }
            (calls, 4 * a8)
        }
        // callsite 1: (dst+16, src+16, 0, 0, 64, i<<6, 128, 256, 64, 64), i = 0
        let (c1, r1) = blit(0x1000, 0x2000, 0, 0, 64, 0, 128, 256, 64, 64);
        assert_eq!(c1.len(), 64);
        assert_eq!(c1[0], (0x1000, 0x2100, 256));
        assert_eq!(c1[63], (0x8E00, 0x11D00, 256));
        assert_eq!(r1, 1024);
        // callsite 1 with i = 1: src row index (64 + 1*64) = 128 dwords.
        let (c1b, _) = blit(0x1000, 0x2000, 0, 0, 64, 64, 128, 256, 64, 64);
        assert_eq!(c1b[0], (0x1000, 0x2000 + 4 * (64 + 64 * 256), 256));
        // callsite 2: (dst+16, src+16, 0, 0, 175, 0, 80, 256, 80, 72)
        let (c2, r2) = blit(0x1000, 0x2000, 0, 0, 175, 0, 80, 256, 80, 72);
        assert_eq!(c2.len(), 72);
        assert_eq!(c2[0], (0x1000, 0x2000 + 700, 320));
        assert_eq!(c2[71], (0x1000 + 71 * 320, 0x2000 + 700 + 71 * 1024, 320));
        assert_eq!(r2, 1024);
        // row/col offsets: a1 + 4*(a4 + a7*a3), a2 + 4*(a5 + a8*a6)
        assert_eq!(4 * (64 + 128 * 3), 0x700);
        assert_eq!(&R620GD_CODE[13][0x12..0x16], &[0xC1, 0x65, 0x18, 0x02]);
        assert_eq!(&R620GD_CODE[13][0x19..0x1D], &[0x0F, 0xAF, 0x45, 0x10]);
        assert_eq!(&R620GD_CODE[13][0x1D..0x20], &[0x03, 0x45, 0xF8]);
        assert_eq!(&R620GD_CODE[13][0x20..0x23], &[0xC1, 0xE0, 0x02]);
        assert_eq!(&R620GD_CODE[13][0x29..0x2D], &[0x0F, 0xAF, 0x45, 0x14]);
        assert_eq!(&R620GD_CODE[13][0x2D..0x30], &[0x03, 0x45, 0x08]);
        assert_eq!(&R620GD_CODE[13][0x36..0x39], &[0xFF, 0x4D, 0x1C]);
        assert_eq!(&R620GD_CODE[13][0x39..0x3D], &[0x83, 0x7D, 0x1C, 0xFF]);
        assert_eq!(&R620GD_CODE[13][0x3F..0x42], &[0x8B, 0x5D, 0x18]);
        assert_eq!(
            &R620GD_CODE[13][0x48..0x4D],
            &[0xE8, 0x53, 0x9B, 0x07, 0x00]
        );
        assert_eq!(&R620GD_CODE[13][0x4D..0x50], &[0x8B, 0x45, 0x10]);
        assert_eq!(&R620GD_CODE[13][0x50..0x53], &[0xC1, 0xE0, 0x02]);
        assert_eq!(&R620GD_CODE[13][0x53..0x56], &[0x01, 0x45, 0xF0]);
        assert_eq!(&R620GD_CODE[13][0x56..0x59], &[0x8B, 0x45, 0x14]);
        assert_eq!(&R620GD_CODE[13][0x5E..0x61], &[0xC2, 0x18, 0x00]);
    }
}
