//! Round 617 Batch FK -- dump-numeric alignment of 14 T1 functions (220-235 B).
//!
//! Evidence source: the seven ranges-mapped sparse dumps loaded by
//! `tools/research/dump_align_kit.py` (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`). Every code
//! byte, direct `call rel32` target, immediate, table word and global quoted
//! below was read through that toolkit; VA never indexes the sparse file.
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! No image or perceptual metric is used.

#![allow(dead_code)]

pub const R617FK_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R617FK_NAMES: [&str; 14] = [
    "sub_534F80",
    "sub_516730",
    "sub_53E290",
    "sub_44F9B0",
    "sub_4F33A0",
    "sub_551130",
    "sub_48A740",
    "sub_56BEE0",
    "sub_4A3200",
    "sub_4F23A0",
    "sub_4BC660",
    "sub_530630",
    "sub_544ED0",
    "sub_55CEF0",
];

pub const R617FK_EAS: [u32; 14] = [
    0x0053_4F80,
    0x0051_6730,
    0x0053_E290,
    0x0044_F9B0,
    0x004F_33A0,
    0x0055_1130,
    0x0048_A740,
    0x0056_BEE0,
    0x004A_3200,
    0x004F_23A0,
    0x004B_C660,
    0x0053_0630,
    0x0054_4ED0,
    0x0055_CEF0,
];

pub const R617FK_SIZES: [u16; 14] = [
    220, 223, 224, 228, 228, 228, 231, 231, 232, 232, 234, 234, 235, 235,
];

pub const R617FK_CODE_SHA256: [&str; 14] = [
    "b402d0cb0de49e4e312515d1f0f126c1af433f6fc73f8ee3589819ae164c6b04",
    "96a073c0208a98faf77436afcdb2a510a757ebaac3f2307201ac4c93fbc334d3",
    "d72b876eb9d9a782b142af2e34edcf85e870bb92562dba7837cfed968f5198ec",
    "2555e4066b3cc7d1e86e42ba3d789edc747078547a14280ac499a6675f1d7998",
    "77db8f0a9fb87ac2232dc22fda01704ad1eca92e6a5204c5370f121a9ac46600",
    "9283f043984dba1a8f1e745bfc187584b4bb45440048f66dcf6aee401fef9521",
    "2ea300034a692188d4d5977c92eb510c277253f0b83d391edcd31a39038894d9",
    "4d1347c91646037e135b97569590dda907d677ab4fbbdee60c8e212d088ff848",
    "3f2625f68aa97f6e737b0d849e271a68afa40d7a568f025f835812634f5a3d62",
    "f1fc217913850b645524fe3924fc7f89684208f6a75ea190fae3dbfcd70ee00a",
    "99ed0414fc17837c14857c15bdc04760c084337ec70169ddecd36414f020c51f",
    "85a02d3df44a5325f4b24621db79f13ffe5b3998edf37f5b0b16bb9687b8869c",
    "82ef9991f84ad42616814f13b762d2ed9dd6f5df2c08958b7078272a1e506490",
    "aaeec54db3974babeb5c9acbd78bd68c90a34254bcff06c4d68360ab06c01970",
];

pub const R617FK_CODE_FNV64: [u64; 14] = [
    0xcde50f19d43bfdf6,
    0x6a0dd56c3c58fac3,
    0x134adba9aeb1e3f9,
    0x2456d41943242b1b,
    0xfcdf70986e71e8b0,
    0x71d8402c2d53deb4,
    0x2525e66453971f03,
    0x8ef5fc6e879d61aa,
    0xf9d279f09a456f1c,
    0x922e086ea2814558,
    0xb4fad7eee690a26d,
    0xab10a90333d27599,
    0xffa31812b5c1eedf,
    0x81cafe4603bf8b59,
];

pub const R617FK_CODE: [&[u8]; 14] = [
    &[
        0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x89, 0x45, 0xEC, 0x89, 0x55, 0xF0, 0x89, 0x5D,
        0xF4, 0xA1, 0xB0, 0x2E, 0x5C, 0x00, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xF4, 0x83, 0x38, 0x00,
        0x0F, 0x85, 0x7A, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF0, 0x8B, 0x00, 0x25, 0xFF, 0x00, 0x00,
        0x00, 0x83, 0xE8, 0x78, 0x83, 0xF8, 0x06, 0x77, 0x5E, 0xFF, 0x24, 0x85, 0x60, 0x4F, 0x53,
        0x00, 0x8B, 0x45, 0xF4, 0xC7, 0x00, 0x07, 0x00, 0x00, 0x00, 0xEB, 0x56, 0x8B, 0x45, 0xF0,
        0xE8, 0xD0, 0x03, 0x02, 0x00, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x00, 0x75, 0x0D, 0x68,
        0x74, 0x96, 0x5A, 0x00, 0xE8, 0xFD, 0xC0, 0xEC, 0xFF, 0x83, 0xC4, 0x04, 0x8B, 0x45, 0xF8,
        0x83, 0xC0, 0x10, 0xA3, 0xB0, 0x2E, 0x5C, 0x00, 0x8B, 0x45, 0xF4, 0xC7, 0x00, 0x03, 0x00,
        0x00, 0x00, 0xEB, 0x22, 0x8B, 0x45, 0xF0, 0xBA, 0x01, 0x00, 0x00, 0x00, 0xE8, 0x47, 0xFC,
        0xFF, 0xFF, 0x8B, 0x45, 0xF4, 0xC7, 0x00, 0x03, 0x00, 0x00, 0x00, 0xEB, 0x0A, 0xB8, 0xFF,
        0xFF, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x59, 0xC3, 0x8B, 0x45, 0xF4, 0x8B, 0x55, 0xF0, 0x50,
        0x8B, 0x45, 0xEC, 0x31, 0xC9, 0x31, 0xDB, 0xE8, 0xEF, 0xD8, 0xFF, 0xFF, 0x8B, 0x45, 0xF0,
        0x66, 0x8B, 0x50, 0x06, 0x8B, 0x45, 0xEC, 0x66, 0x89, 0x50, 0x06, 0x8B, 0x45, 0xF0, 0x66,
        0x8B, 0x50, 0x04, 0x8B, 0x45, 0xEC, 0x66, 0x89, 0x50, 0x04, 0x8B, 0x45, 0xFC, 0xA3, 0xB0,
        0x2E, 0x5C, 0x00, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x59, 0xC3,
    ],
    &[
        0x53, 0x52, 0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x83, 0x3D, 0x88,
        0x92, 0x72, 0x00, 0x00, 0x74, 0x26, 0x83, 0x3D, 0xE0, 0x2E, 0x85, 0x00, 0x00, 0x75, 0x07,
        0xB8, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x02, 0x31, 0xC0, 0xA3, 0xE0, 0x2E, 0x85, 0x00, 0xA1,
        0xE0, 0x2E, 0x85, 0x00, 0xA3, 0x3C, 0x4D, 0x7C, 0x00, 0xE9, 0x9B, 0x00, 0x00, 0x00, 0x66,
        0x83, 0x3D, 0x0C, 0x65, 0x82, 0x00, 0x00, 0x74, 0x40, 0x8B, 0x1D, 0xE0, 0x2E, 0x85, 0x00,
        0x85, 0xDB, 0x75, 0x23, 0xBE, 0x01, 0x00, 0x00, 0x00, 0xBA, 0x6C, 0x35, 0x85, 0x00, 0xB8,
        0x13, 0x00, 0x00, 0x00, 0x89, 0x35, 0xAC, 0x35, 0x85, 0x00, 0xE8, 0xC7, 0x0B, 0x00, 0x00,
        0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5E, 0x5A, 0x5B, 0xC3, 0xC7, 0x05, 0x3C, 0x4D, 0x7C, 0x00,
        0x01, 0x00, 0x00, 0x00, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5E, 0x5A, 0x5B, 0xC3, 0x83, 0x3D,
        0xE0, 0x2E, 0x85, 0x00, 0x00, 0x75, 0x07, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x02, 0x31,
        0xC0, 0xBA, 0x6C, 0x35, 0x85, 0x00, 0xA3, 0xAC, 0x35, 0x85, 0x00, 0x31, 0xDB, 0xB8, 0x13,
        0x00, 0x00, 0x00, 0xE8, 0x83, 0x0B, 0x00, 0x00, 0x8B, 0x15, 0xAC, 0x35, 0x85, 0x00, 0x85,
        0xD2, 0x75, 0x1F, 0xB8, 0x05, 0x00, 0x00, 0x00, 0xE8, 0x7F, 0x0C, 0x00, 0x00, 0x85, 0xC0,
        0x74, 0x11, 0xB8, 0x17, 0x00, 0x00, 0x00, 0x31, 0xDB, 0xE8, 0x5F, 0x0B, 0x00, 0x00, 0xE8,
        0xBA, 0x51, 0xFE, 0xFF, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5E, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x24, 0x89, 0x45, 0xDC, 0x89, 0x55, 0xE0, 0x89, 0x5D, 0xE4,
        0x89, 0x4D, 0xE8, 0x8B, 0x45, 0xDC, 0x83, 0xC0, 0x10, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xDC,
        0x8B, 0x40, 0x04, 0xC1, 0xF8, 0x10, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xDC, 0x8B, 0x40, 0x02,
        0xC1, 0xF8, 0x10, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0x0C, 0x89, 0x45, 0xF0, 0xEB, 0x06, 0x8B,
        0x45, 0xF0, 0xFF, 0x45, 0xF0, 0x8B, 0x45, 0x0C, 0x03, 0x45, 0xE8, 0x3B, 0x45, 0xF0, 0x7E,
        0x53, 0x8B, 0x45, 0x08, 0x89, 0x45, 0xEC, 0xEB, 0x2E, 0x8B, 0x45, 0xF0, 0x0F, 0xAF, 0x45,
        0xFC, 0x03, 0x45, 0xEC, 0x8B, 0x55, 0xF4, 0x66, 0x8B, 0x14, 0x42, 0x8B, 0x45, 0xE0, 0x66,
        0x89, 0x10, 0xEB, 0x08, 0x8B, 0x45, 0xE0, 0x66, 0xC7, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xE0,
        0x83, 0x45, 0xE0, 0x02, 0x8B, 0x45, 0xEC, 0xFF, 0x45, 0xEC, 0x8B, 0x45, 0x08, 0x03, 0x45,
        0xE4, 0x3B, 0x45, 0xEC, 0x7E, 0xAE, 0x8B, 0x45, 0xEC, 0x3B, 0x45, 0xFC, 0x7D, 0xD8, 0x8B,
        0x45, 0xF0, 0x3B, 0x45, 0xF8, 0x7C, 0xB7, 0xEB, 0xCE, 0x8B, 0x45, 0xE8, 0x89, 0x45, 0xF0,
        0xEB, 0x06, 0x8B, 0x45, 0xF0, 0xFF, 0x45, 0xF0, 0x83, 0x7D, 0xF0, 0x20, 0x7D, 0x27, 0x8B,
        0x45, 0x08, 0x89, 0x45, 0xEC, 0xEB, 0x06, 0x8B, 0x45, 0xEC, 0xFF, 0x45, 0xEC, 0x8B, 0x45,
        0x08, 0x03, 0x45, 0xE4, 0x3B, 0x45, 0xEC, 0x7E, 0xDB, 0x8B, 0x45, 0xE0, 0x83, 0x45, 0xE0,
        0x02, 0x66, 0xC7, 0x00, 0x00, 0x00, 0xEB, 0xE1, 0x89, 0xEC, 0x5D, 0xC2, 0x08, 0x00,
    ],
    &[
        0x51, 0x56, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x9C, 0x00, 0x00, 0x00, 0x81, 0xED, 0x82, 0x00,
        0x00, 0x00, 0x89, 0x45, 0x72, 0x89, 0x55, 0x7A, 0x89, 0x5D, 0x76, 0x8D, 0x5D, 0xE6, 0xB8,
        0x58, 0x61, 0x67, 0x00, 0x31, 0xD2, 0xE8, 0x47, 0x5A, 0x09, 0x00, 0x85, 0xC0, 0x74, 0x0A,
        0x8D, 0x45, 0xE6, 0xE8, 0x9B, 0x02, 0x00, 0x00, 0xEB, 0xE3, 0x8B, 0x45, 0x72, 0xA3, 0x60,
        0x61, 0x67, 0x00, 0x8B, 0x45, 0x7A, 0xA3, 0x64, 0x61, 0x67, 0x00, 0xB8, 0x5C, 0x61, 0x67,
        0x00, 0xE8, 0x2F, 0x5B, 0x09, 0x00, 0x83, 0xE8, 0x09, 0x89, 0x45, 0x7E, 0x83, 0x7D, 0x7E,
        0x00, 0x7D, 0x0A, 0x31, 0xC9, 0x89, 0x0D, 0x68, 0x61, 0x67, 0x00, 0xEB, 0x29, 0x8B, 0x1D,
        0x6C, 0x61, 0x67, 0x00, 0x85, 0xDB, 0x75, 0x17, 0x8B, 0x35, 0x68, 0x61, 0x67, 0x00, 0x85,
        0xF6, 0x7D, 0x08, 0x89, 0x1D, 0x68, 0x61, 0x67, 0x00, 0xEB, 0x0D, 0x3B, 0x75, 0x7E, 0x7E,
        0x08, 0x8B, 0x45, 0x7E, 0xA3, 0x68, 0x61, 0x67, 0x00, 0x83, 0x3D, 0x84, 0x92, 0x72, 0x00,
        0x00, 0x75, 0x31, 0xA1, 0x68, 0x61, 0x67, 0x00, 0x3B, 0x45, 0x7E, 0x7D, 0x07, 0xB8, 0x01,
        0x00, 0x00, 0x00, 0xEB, 0x02, 0x31, 0xC0, 0x83, 0x3D, 0x68, 0x61, 0x67, 0x00, 0x00, 0x7E,
        0x07, 0xBA, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x02, 0x31, 0xD2, 0x89, 0xC3, 0xB8, 0x01, 0x00,
        0x00, 0x00, 0xE8, 0xA6, 0x03, 0x01, 0x00, 0xB8, 0x5C, 0x61, 0x67, 0x00, 0x31, 0xC9, 0x31,
        0xDB, 0x31, 0xD2, 0xE8, 0xA6, 0x5B, 0x09, 0x00, 0x8D, 0xA5, 0x82, 0x00, 0x00, 0x00, 0x5D,
        0x5E, 0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0xE8, 0xA3, 0xFF, 0xFF, 0xFF, 0x85, 0xC0,
        0x74, 0x0A, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xE9, 0xC2, 0x00, 0x00, 0x00, 0x68, 0xE9, 0xA3,
        0x59, 0x00, 0x2E, 0xFF, 0x15, 0xD4, 0xF5, 0x58, 0x00, 0xA3, 0x50, 0x46, 0x82, 0x00, 0x85,
        0xC0, 0x75, 0x07, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0x5B, 0xC3, 0x68, 0xF2, 0xA3, 0x59, 0x00,
        0x50, 0x2E, 0xFF, 0x15, 0x98, 0xF5, 0x58, 0x00, 0x68, 0xFB, 0xA3, 0x59, 0x00, 0x8B, 0x15,
        0x50, 0x46, 0x82, 0x00, 0x52, 0xA3, 0x58, 0x46, 0x82, 0x00, 0x2E, 0xFF, 0x15, 0x98, 0xF5,
        0x58, 0x00, 0x68, 0x0F, 0xA4, 0x59, 0x00, 0x8B, 0x0D, 0x50, 0x46, 0x82, 0x00, 0x51, 0xA3,
        0x5C, 0x46, 0x82, 0x00, 0x2E, 0xFF, 0x15, 0x98, 0xF5, 0x58, 0x00, 0x68, 0x1F, 0xA4, 0x59,
        0x00, 0x8B, 0x1D, 0x50, 0x46, 0x82, 0x00, 0x53, 0xA3, 0x60, 0x46, 0x82, 0x00, 0x2E, 0xFF,
        0x15, 0x98, 0xF5, 0x58, 0x00, 0x68, 0x34, 0xA4, 0x59, 0x00, 0x8B, 0x35, 0x50, 0x46, 0x82,
        0x00, 0x56, 0xA3, 0x64, 0x46, 0x82, 0x00, 0x2E, 0xFF, 0x15, 0x98, 0xF5, 0x58, 0x00, 0x68,
        0x3F, 0xA4, 0x59, 0x00, 0x8B, 0x3D, 0x50, 0x46, 0x82, 0x00, 0x57, 0xA3, 0x68, 0x46, 0x82,
        0x00, 0x2E, 0xFF, 0x15, 0x98, 0xF5, 0x58, 0x00, 0xA3, 0x6C, 0x46, 0x82, 0x00, 0xE8, 0xEA,
        0xFE, 0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x0C, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x5D, 0x5F, 0x5E,
        0x5A, 0x59, 0x5B, 0xC3, 0xE8, 0x15, 0x00, 0x00, 0x00, 0x31, 0xC0, 0x5D, 0x5F, 0x5E, 0x5A,
        0x59, 0x5B, 0xC3,
    ],
    &[
        0x56, 0x57, 0x55, 0x83, 0xEC, 0x6C, 0x8B, 0xAC, 0x24, 0x80, 0x00, 0x00, 0x00, 0x89, 0xD6,
        0x89, 0xDF, 0x89, 0xCB, 0x89, 0xE1, 0xBA, 0x6C, 0x00, 0x00, 0x00, 0x51, 0x89, 0x54, 0x24,
        0x04, 0x50, 0x8B, 0x10, 0xFF, 0x52, 0x58, 0x66, 0xA9, 0xFF, 0xFF, 0x0F, 0x85, 0x75, 0x00,
        0x00, 0x00, 0x85, 0xF6, 0x74, 0x06, 0x8B, 0x44, 0x24, 0x0C, 0x89, 0x06, 0x85, 0xFF, 0x74,
        0x06, 0x8B, 0x44, 0x24, 0x08, 0x89, 0x07, 0x8B, 0x74, 0x24, 0x7C, 0x85, 0xF6, 0x74, 0x06,
        0x8B, 0x44, 0x24, 0x10, 0x89, 0x06, 0x85, 0xED, 0x74, 0x07, 0x8B, 0x44, 0x24, 0x24, 0x89,
        0x45, 0x00, 0x85, 0xDB, 0x74, 0x0F, 0x83, 0x7C, 0x24, 0x54, 0x10, 0x74, 0x11, 0x31, 0xC0,
        0x8A, 0x44, 0x24, 0x54, 0x89, 0x03, 0x83, 0xC4, 0x6C, 0x5D, 0x5F, 0x5E, 0xC2, 0x08, 0x00,
        0x8B, 0x44, 0x24, 0x58, 0xE8, 0x1F, 0xE5, 0xFF, 0xFF, 0x89, 0xC6, 0x8B, 0x44, 0x24, 0x5C,
        0xE8, 0x14, 0xE5, 0xFF, 0xFF, 0x01, 0xC6, 0x8B, 0x44, 0x24, 0x60, 0xE8, 0x09, 0xE5, 0xFF,
        0xFF, 0x01, 0xC6, 0x89, 0x33, 0x83, 0xC4, 0x6C, 0x5D, 0x5F, 0x5E, 0xC2, 0x08, 0x00, 0x85,
        0xF6, 0x74, 0x06, 0xC7, 0x06, 0x00, 0x00, 0x00, 0x00, 0x85, 0xFF, 0x74, 0x06, 0xC7, 0x07,
        0x00, 0x00, 0x00, 0x00, 0x85, 0xDB, 0x74, 0x06, 0xC7, 0x03, 0x00, 0x00, 0x00, 0x00, 0x8B,
        0x4C, 0x24, 0x7C, 0x85, 0xC9, 0x74, 0x06, 0xC7, 0x01, 0x00, 0x00, 0x00, 0x00, 0x85, 0xED,
        0x74, 0x9B, 0xC7, 0x45, 0x00, 0x00, 0x00, 0x00, 0x00, 0x83, 0xC4, 0x6C, 0x5D, 0x5F, 0x5E,
        0xC2, 0x08, 0x00,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xF4,
        0x8B, 0x48, 0x0C, 0xC1, 0xF9, 0x10, 0x8B, 0x45, 0xF4, 0x8B, 0x80, 0xDC, 0x00, 0x00, 0x00,
        0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF4, 0xF6, 0x40, 0x0B, 0x02, 0x75, 0x08, 0x8B, 0x45, 0xF8,
        0x8B, 0x40, 0x10, 0x01, 0xC1, 0x8B, 0x45, 0xF8, 0x8B, 0x00, 0x89, 0x45, 0xF8, 0x8B, 0x45,
        0xF4, 0x8B, 0x50, 0x62, 0xC1, 0xFA, 0x10, 0x8B, 0x45, 0xF4, 0x8B, 0x40, 0x60, 0xC1, 0xF8,
        0x10, 0x29, 0xC2, 0x89, 0x55, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x74, 0x10, 0x8B, 0x45, 0xF8,
        0x8B, 0x40, 0x10, 0x01, 0xC1, 0x8B, 0x45, 0xFC, 0xFF, 0x4D, 0xFC, 0xEB, 0xEA, 0x8B, 0x45,
        0xF8, 0x8B, 0x40, 0x10, 0x8B, 0x55, 0xF8, 0x8B, 0x52, 0x10, 0xC1, 0xFA, 0x1F, 0x2B, 0xC2,
        0xD1, 0xF8, 0x01, 0xC1, 0x89, 0x0D, 0x34, 0x1B, 0x82, 0x00, 0x8B, 0x45, 0xF4, 0x8B, 0x50,
        0x0A, 0xC1, 0xFA, 0x10, 0x8B, 0x45, 0xF4, 0x8B, 0x40, 0x56, 0xC1, 0xF8, 0x10, 0x01, 0xD0,
        0x83, 0xE8, 0x05, 0xA3, 0x30, 0x1B, 0x82, 0x00, 0x8B, 0x45, 0xF4, 0x8B, 0x40, 0x5E, 0xC1,
        0xF8, 0x10, 0x83, 0xF8, 0x01, 0x7E, 0x1A, 0x8B, 0x45, 0xF4, 0xE8, 0xFC, 0xE2, 0xFF, 0xFF,
        0x85, 0xC0, 0x74, 0x08, 0x8B, 0x45, 0xF4, 0xE8, 0x40, 0xE3, 0xFF, 0xFF, 0x29, 0x05, 0x30,
        0x1B, 0x82, 0x00, 0x8B, 0x1D, 0x34, 0x1B, 0x82, 0x00, 0x8B, 0x15, 0x30, 0x1B, 0x82, 0x00,
        0x8B, 0x45, 0xF4, 0xE8, 0xF6, 0x1E, 0x06, 0x00, 0x8B, 0x0D, 0x34, 0x1B, 0x82, 0x00, 0x89,
        0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x56, 0x57, 0x81, 0xEC, 0x00, 0x02, 0x00, 0x00, 0x89, 0xD1, 0xE8, 0xAF, 0x94,
        0xFE, 0xFF, 0xBF, 0x3C, 0x13, 0xA1, 0x00, 0x89, 0xC2, 0x85, 0xC0, 0x74, 0x4D, 0x8B, 0x30,
        0x81, 0xE6, 0xFF, 0x00, 0x00, 0x00, 0x83, 0xC0, 0x10, 0x83, 0xFE, 0x2A, 0x74, 0x4A, 0x8B,
        0x72, 0x02, 0xC7, 0x81, 0xFC, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x12, 0x89,
        0xCF, 0x81, 0xE2, 0xFF, 0x00, 0x00, 0x00, 0xC1, 0xFE, 0x10, 0x83, 0xFA, 0x24, 0x74, 0x2F,
        0x83, 0xFA, 0x29, 0x74, 0x37, 0x83, 0xFA, 0x2D, 0x74, 0x3D, 0x83, 0xFA, 0x2C, 0x74, 0x43,
        0x83, 0xFA, 0x2E, 0x74, 0x49, 0x83, 0xFA, 0x22, 0x74, 0x4F, 0x83, 0xFA, 0x23, 0x74, 0x57,
        0x89, 0xF8, 0x81, 0xC4, 0x00, 0x02, 0x00, 0x00, 0x5F, 0x5E, 0x59, 0x5B, 0xC3, 0x89, 0xC7,
        0xEB, 0xEF, 0x89, 0xCB, 0x89, 0xC2, 0x89, 0xF0, 0xE8, 0x7B, 0xBB, 0x00, 0x00, 0xEB, 0xE2,
        0x89, 0xF3, 0x89, 0xCA, 0xE8, 0x50, 0xFC, 0xFF, 0xFF, 0xEB, 0xD7, 0x89, 0xF3, 0x89, 0xCA,
        0xE8, 0xD5, 0xFB, 0xFF, 0xFF, 0xEB, 0xCC, 0x89, 0xF3, 0x89, 0xCA, 0xE8, 0xCA, 0xFD, 0xFF,
        0xFF, 0xEB, 0xC1, 0x89, 0xF3, 0x89, 0xCA, 0xE8, 0x3F, 0xFD, 0xFF, 0xFF, 0xEB, 0xB6, 0x89,
        0xCB, 0x89, 0xC2, 0x89, 0xF0, 0xE8, 0x42, 0xBA, 0x00, 0x00, 0xEB, 0xA9, 0xBB, 0x00, 0x01,
        0x00, 0x00, 0x89, 0xE2, 0xE8, 0x18, 0xCF, 0xFF, 0xFF, 0xBB, 0x00, 0x01, 0x00, 0x00, 0x89,
        0xE0, 0x89, 0xCA, 0xE8, 0x96, 0xFB, 0xFF, 0xFF, 0x89, 0xF8, 0x81, 0xC4, 0x00, 0x02, 0x00,
        0x00, 0x5F, 0x5E, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xBA, 0x42,
        0x7D, 0x59, 0x00, 0xE8, 0x39, 0xF3, 0xFE, 0xFF, 0xE8, 0x64, 0xBC, 0xFD, 0xFF, 0x89, 0x45,
        0xFC, 0xA1, 0x30, 0xB8, 0x72, 0x00, 0x8B, 0x04, 0x45, 0x0E, 0x48, 0x5B, 0x00, 0xC1, 0xF8,
        0x10, 0xE8, 0x4D, 0xCE, 0x08, 0x00, 0x50, 0x68, 0x4A, 0x7D, 0x59, 0x00, 0x68, 0x00, 0xB9,
        0x72, 0x00, 0xE8, 0x3D, 0x2C, 0x0A, 0x00, 0x83, 0xC4, 0x0C, 0x8B, 0x45, 0xFC, 0x8B, 0x15,
        0x10, 0x3C, 0x7C, 0x00, 0xC7, 0x40, 0x58, 0x00, 0xB9, 0x72, 0x00, 0x83, 0xFA, 0x01, 0x75,
        0x45, 0xA1, 0x30, 0xB8, 0x72, 0x00, 0x01, 0xC2, 0xB9, 0x04, 0x00, 0x00, 0x00, 0x89, 0xD0,
        0xC1, 0xFA, 0x1F, 0xF7, 0xF9, 0x8B, 0x04, 0x55, 0x0E, 0x48, 0x5B, 0x00, 0xC1, 0xF8, 0x10,
        0xBF, 0x80, 0xB8, 0x72, 0x00, 0xE8, 0xFE, 0xCD, 0x08, 0x00, 0x89, 0xC6, 0x57, 0x8A, 0x06,
        0x88, 0x07, 0x3C, 0x00, 0x74, 0x10, 0x8A, 0x46, 0x01, 0x83, 0xC6, 0x02, 0x88, 0x47, 0x01,
        0x83, 0xC7, 0x02, 0x3C, 0x00, 0x75, 0xE8, 0x5F, 0xEB, 0x36, 0xA1, 0x30, 0xB8, 0x72, 0x00,
        0x8D, 0x50, 0x01, 0xB9, 0x04, 0x00, 0x00, 0x00, 0x89, 0xD0, 0xC1, 0xFA, 0x1F, 0xF7, 0xF9,
        0x8B, 0x04, 0x55, 0x0E, 0x48, 0x5B, 0x00, 0xC1, 0xF8, 0x10, 0xE8, 0xBD, 0xCD, 0x08, 0x00,
        0x50, 0x68, 0x4D, 0x7D, 0x59, 0x00, 0x68, 0x80, 0xB8, 0x72, 0x00, 0xE8, 0xAD, 0x2B, 0x0A,
        0x00, 0x83, 0xC4, 0x0C, 0x8B, 0x45, 0xF8, 0xC7, 0x40, 0x5C, 0x80, 0xB8, 0x72, 0x00, 0x89,
        0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x53, 0x52, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x83, 0x3D, 0x18, 0x65, 0x82, 0x00,
        0x03, 0x0F, 0x85, 0xCB, 0x00, 0x00, 0x00, 0x83, 0x3D, 0x1C, 0x65, 0x82, 0x00, 0x02, 0x0F,
        0x84, 0xB6, 0x00, 0x00, 0x00, 0x66, 0x83, 0x3D, 0x0C, 0x65, 0x82, 0x00, 0x00, 0x0F, 0x84,
        0x7C, 0x00, 0x00, 0x00, 0x31, 0xDB, 0x89, 0x5D, 0xFC, 0xEB, 0x06, 0x8B, 0x45, 0xFC, 0xFF,
        0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x07, 0x7D, 0x2F, 0x8B, 0x45, 0xFC, 0xC1, 0xE0, 0x04, 0x89,
        0xC2, 0xC1, 0xE0, 0x03, 0x29, 0xD0, 0x83, 0xB8, 0x54, 0x61, 0x82, 0x00, 0x00, 0x74, 0xDE,
        0x8B, 0x45, 0xFC, 0xC1, 0xE0, 0x04, 0x89, 0xC2, 0xC1, 0xE0, 0x03, 0x29, 0xD0, 0x05, 0x40,
        0x61, 0x82, 0x00, 0xE8, 0x2F, 0x01, 0x00, 0x00, 0xEB, 0xC5, 0x83, 0x3D, 0xD4, 0x44, 0x82,
        0x00, 0x00, 0x74, 0x31, 0xA1, 0x00, 0x3E, 0x82, 0x00, 0xE8, 0x0A, 0x04, 0x00, 0x00, 0x89,
        0xC2, 0xC1, 0xE0, 0x02, 0x29, 0xD0, 0xC1, 0xE0, 0x02, 0x29, 0xD0, 0x83, 0x3C, 0x85, 0x1C,
        0x3E, 0x82, 0x00, 0x00, 0x74, 0x11, 0xBA, 0x01, 0x00, 0x00, 0x00, 0xB8, 0x48, 0x3D, 0x82,
        0x00, 0xE8, 0x65, 0x4D, 0x06, 0x00, 0x85, 0xC0, 0xA1, 0x00, 0x3E, 0x82, 0x00, 0xE8, 0xD9,
        0x03, 0x00, 0x00, 0x89, 0xC2, 0xC1, 0xE0, 0x02, 0x29, 0xD0, 0xC1, 0xE0, 0x02, 0x29, 0xD0,
        0x83, 0x3C, 0x85, 0x1C, 0x3E, 0x82, 0x00, 0x00, 0x74, 0x0C, 0xB8, 0x48, 0x3D, 0x82, 0x00,
        0xE8, 0x59, 0x4D, 0x06, 0x00, 0x85, 0xC0, 0x31, 0xFF, 0x89, 0x3D, 0xD4, 0x44, 0x82, 0x00,
        0x89, 0xEC, 0x5D, 0x5F, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x31, 0xD2, 0x89, 0x55, 0xFC,
        0x8B, 0x45, 0xF4, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x66, 0x8B, 0x50, 0x0C, 0x8B, 0x45,
        0xF8, 0x66, 0x89, 0x50, 0x28, 0x8B, 0x45, 0xF8, 0x66, 0x8B, 0x50, 0x0E, 0x8B, 0x45, 0xF8,
        0x66, 0x89, 0x50, 0x26, 0x8B, 0x45, 0xF8, 0x66, 0x8B, 0x90, 0x90, 0x00, 0x00, 0x00, 0x8B,
        0x45, 0xF8, 0x66, 0x89, 0x50, 0x2A, 0x8B, 0x45, 0xF8, 0x66, 0x8B, 0x80, 0xAA, 0x00, 0x00,
        0x00, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x55, 0xF8, 0x66, 0x3B, 0x82, 0xBA, 0x00,
        0x00, 0x00, 0x7D, 0x0D, 0x8B, 0x45, 0xF8, 0x66, 0x8B, 0x80, 0xBA, 0x00, 0x00, 0x00, 0x89,
        0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x55, 0xF8, 0x66, 0x3B, 0x82, 0xB2, 0x00, 0x00, 0x00,
        0x7D, 0x0D, 0x8B, 0x45, 0xF8, 0x66, 0x8B, 0x80, 0xB2, 0x00, 0x00, 0x00, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0x8B, 0x55, 0xF8, 0x66, 0x3B, 0x82, 0xC2, 0x00, 0x00, 0x00, 0x7D, 0x0D,
        0x8B, 0x45, 0xF8, 0x66, 0x8B, 0x80, 0xC2, 0x00, 0x00, 0x00, 0x89, 0x45, 0xFC, 0x8B, 0x45,
        0xFC, 0x8B, 0x55, 0xF8, 0x66, 0x3B, 0x82, 0xA2, 0x00, 0x00, 0x00, 0x7D, 0x0D, 0x8B, 0x45,
        0xF8, 0x66, 0x8B, 0x80, 0xA2, 0x00, 0x00, 0x00, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B,
        0x55, 0xF8, 0x66, 0x3B, 0x82, 0x92, 0x00, 0x00, 0x00, 0x7D, 0x0D, 0x8B, 0x45, 0xF8, 0x66,
        0x8B, 0x80, 0x92, 0x00, 0x00, 0x00, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x55, 0xF8,
        0x66, 0x89, 0x42, 0x2C, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x2C, 0x89, 0x45, 0xD4, 0x89, 0x55, 0xD8, 0x89, 0x5D,
        0xDC, 0x89, 0x4D, 0xE0, 0x8B, 0x45, 0x14, 0xC7, 0x00, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45,
        0xDC, 0x89, 0x45, 0xFC, 0xDB, 0x45, 0xFC, 0x8B, 0x45, 0x0C, 0x89, 0x45, 0xFC, 0xDB, 0x45,
        0xFC, 0xDE, 0xF9, 0xD9, 0x5D, 0xE4, 0x8B, 0x45, 0xE0, 0x89, 0x45, 0xFC, 0xDB, 0x45, 0xFC,
        0x8B, 0x45, 0x10, 0x89, 0x45, 0xFC, 0xDB, 0x45, 0xFC, 0xDE, 0xF9, 0xD9, 0x5D, 0xE8, 0x31,
        0xD2, 0x89, 0x55, 0xF4, 0xEB, 0x06, 0x8B, 0x45, 0xF4, 0xFF, 0x45, 0xF4, 0x8B, 0x45, 0xF4,
        0x3B, 0x45, 0x10, 0x0F, 0x8D, 0x80, 0x00, 0x00, 0x00, 0x31, 0xF6, 0x89, 0x75, 0xEC, 0x8B,
        0x45, 0xF4, 0x89, 0x45, 0xFC, 0xDB, 0x45, 0xFC, 0xD8, 0x4D, 0xE8, 0xE8, 0x7F, 0x65, 0x01,
        0x00, 0xDB, 0x5D, 0xFC, 0x8B, 0x45, 0xFC, 0x0F, 0xAF, 0x45, 0xDC, 0x8B, 0x55, 0xD8, 0x01,
        0xC2, 0x89, 0x55, 0xF8, 0x89, 0x75, 0xF0, 0xEB, 0x06, 0x8B, 0x45, 0xF0, 0xFF, 0x45, 0xF0,
        0x8B, 0x45, 0xF0, 0x3B, 0x45, 0x0C, 0x7D, 0xB3, 0xD9, 0x45, 0xEC, 0xE8, 0x52, 0x65, 0x01,
        0x00, 0xDB, 0x5D, 0xFC, 0x8B, 0x45, 0xF8, 0x03, 0x45, 0xFC, 0x80, 0x38, 0xFF, 0x75, 0x09,
        0x8B, 0x45, 0x14, 0xC7, 0x00, 0x01, 0x00, 0x00, 0x00, 0xD9, 0x45, 0xEC, 0xE8, 0x33, 0x65,
        0x01, 0x00, 0xDB, 0x5D, 0xFC, 0x8B, 0x45, 0xF8, 0x03, 0x45, 0xFC, 0x8B, 0x55, 0xD4, 0xFF,
        0x45, 0xD4, 0x8A, 0x00, 0x88, 0x02, 0xD9, 0x45, 0xEC, 0xD8, 0x45, 0xE4, 0xD9, 0x5D, 0xEC,
        0xEB, 0xAD, 0x89, 0xEC, 0x5D, 0x5E, 0xC2, 0x0C, 0x00,
    ],
    &[
        0x57, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0xF0, 0x02, 0x00, 0x00, 0x89, 0x45, 0xF8, 0x89, 0x55,
        0xE8, 0x89, 0x5D, 0xF4, 0x89, 0x4D, 0xEC, 0x31, 0xD2, 0xE8, 0x33, 0x01, 0x00, 0x00, 0x89,
        0x15, 0x68, 0x19, 0x8C, 0x00, 0x89, 0x15, 0x6C, 0x19, 0x8C, 0x00, 0x8B, 0x45, 0xF8, 0xA3,
        0x70, 0x19, 0x8C, 0x00, 0x8B, 0x45, 0xE8, 0xA3, 0x74, 0x19, 0x8C, 0x00, 0x8B, 0x45, 0xF4,
        0xA3, 0x78, 0x19, 0x8C, 0x00, 0x8B, 0x45, 0xEC, 0xA3, 0x7C, 0x19, 0x8C, 0x00, 0x8B, 0x45,
        0x0C, 0xBB, 0x02, 0x00, 0x00, 0x00, 0xA3, 0x80, 0x19, 0x8C, 0x00, 0x89, 0x1D, 0x84, 0x19,
        0x8C, 0x00, 0x83, 0x7D, 0x10, 0x00, 0x0F, 0x85, 0x7E, 0x00, 0x00, 0x00, 0xE8, 0xA5, 0xA9,
        0x00, 0x00, 0x89, 0x45, 0xF0, 0xBF, 0x6C, 0x01, 0x00, 0x00, 0x89, 0xBD, 0x7C, 0xFE, 0xFF,
        0xFF, 0x89, 0xBD, 0x10, 0xFD, 0xFF, 0xFF, 0x8B, 0x45, 0xF0, 0x8B, 0x10, 0x8D, 0x85, 0x10,
        0xFD, 0xFF, 0xFF, 0x50, 0x8D, 0x85, 0x7C, 0xFE, 0xFF, 0xFF, 0x50, 0x8B, 0x45, 0xF0, 0x50,
        0xFF, 0x52, 0x2C, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x75, 0x42, 0x8B, 0x8D, 0x80,
        0xFE, 0xFF, 0xFF, 0xF6, 0xC5, 0x20, 0x74, 0x17, 0x8B, 0x9D, 0x80, 0xFE, 0xFF, 0xFF, 0xF6,
        0xC7, 0x40, 0x74, 0x0C, 0xC7, 0x05, 0x84, 0x19, 0x8C, 0x00, 0x01, 0x00, 0x00, 0x00, 0xEB,
        0x20, 0x8B, 0xBD, 0x80, 0xFE, 0xFF, 0xFF, 0x66, 0xF7, 0xC7, 0x00, 0x01, 0x74, 0x13, 0x8B,
        0x85, 0x80, 0xFE, 0xFF, 0xFF, 0xF6, 0xC4, 0x02, 0x74, 0x08, 0x31, 0xD2, 0x89, 0x15, 0x84,
        0x19, 0x8C, 0x00, 0x89, 0xEC, 0x5D, 0x5F, 0xC2, 0x08, 0x00,
    ],
    &[
        0x52, 0x56, 0x57, 0x55, 0x89, 0xC7, 0xC1, 0xE0, 0x02, 0x29, 0xF8, 0xC1, 0xE0, 0x02, 0x8D,
        0x34, 0x07, 0xA1, 0xF0, 0xDA, 0x9E, 0x00, 0xC1, 0xE6, 0x03, 0x8B, 0x14, 0x06, 0x85, 0xD2,
        0x74, 0x05, 0x5D, 0x5F, 0x5E, 0x5A, 0xC3, 0x51, 0x53, 0xB8, 0x1C, 0xDB, 0x9E, 0x00, 0xE8,
        0xEF, 0x16, 0x01, 0x00, 0x89, 0xC5, 0xA1, 0xF0, 0xDA, 0x9E, 0x00, 0x01, 0xF0, 0x31, 0xDB,
        0x89, 0x50, 0x18, 0x83, 0xC0, 0x1C, 0xBA, 0xC0, 0xCE, 0x55, 0x00, 0xE8, 0x44, 0x0F, 0x01,
        0x00, 0xA1, 0xF0, 0xDA, 0x9E, 0x00, 0x01, 0xF0, 0x31, 0xDB, 0x8D, 0x48, 0x1C, 0x31, 0xD2,
        0x83, 0xC0, 0x38, 0xE8, 0x6E, 0x0F, 0x01, 0x00, 0xE8, 0x59, 0x9A, 0xFE, 0xFF, 0x8B, 0x0D,
        0xF0, 0xDA, 0x9E, 0x00, 0x89, 0x44, 0x31, 0x54, 0xE8, 0x5A, 0x9B, 0xFE, 0xFF, 0x8B, 0x0D,
        0xF0, 0xDA, 0x9E, 0x00, 0x89, 0x44, 0x31, 0x5C, 0xE8, 0x1B, 0x85, 0xFF, 0xFF, 0x89, 0xC1,
        0xA1, 0xF0, 0xDA, 0x9E, 0x00, 0x01, 0xF0, 0x83, 0xC0, 0x04, 0xC7, 0x40, 0x5C, 0x01, 0x00,
        0x00, 0x00, 0x89, 0xFA, 0xC7, 0x40, 0x60, 0xFF, 0x00, 0x00, 0x00, 0x50, 0x31, 0xDB, 0x89,
        0x48, 0x54, 0x6A, 0xFF, 0xB9, 0x01, 0x00, 0x00, 0x00, 0xB8, 0xD0, 0xD2, 0x55, 0x00, 0xE8,
        0xD8, 0x96, 0xFE, 0xFF, 0x85, 0xC0, 0x74, 0x1C, 0xA1, 0xF0, 0xDA, 0x9E, 0x00, 0x8B, 0x44,
        0x06, 0x5C, 0xE8, 0x56, 0x9B, 0xFE, 0xFF, 0xA1, 0xF0, 0xDA, 0x9E, 0x00, 0x8B, 0x44, 0x06,
        0x5C, 0xE8, 0x28, 0x9B, 0xFE, 0xFF, 0xB8, 0x1C, 0xDB, 0x9E, 0x00, 0x89, 0xEA, 0xE8, 0x5C,
        0x16, 0x01, 0x00, 0x5B, 0x59, 0x5D, 0x5F, 0x5E, 0x5A, 0xC3,
    ],
];

pub const R617FK_DIRECT_CALLS: [&[(u8, u32)]; 14] = [
    &[
        (75, 0x005553A0),
        (94, 0x004010E0),
        (132, 0x00534C50),
        (172, 0x00532920),
    ],
    &[
        (100, 0x00517360),
        (168, 0x00517360),
        (188, 0x00517470),
        (204, 0x00517360),
        (209, 0x004FB9C0),
    ],
    &[],
    &[
        (36, 0x004E5420),
        (48, 0x0044FC80),
        (76, 0x004E5530),
        (197, 0x0045FE20),
        (213, 0x004E5630),
    ],
    &[(8, 0x004F3350), (193, 0x004F3350), (214, 0x004F3490)],
    &[(124, 0x0054F6D0), (135, 0x0054F6D0), (146, 0x0054F6D0)],
    &[(175, 0x00488AF0), (187, 0x00488B40), (213, 0x004EC710)],
    &[
        (12, 0x005553A0),
        (128, 0x00577AE0),
        (139, 0x0056BBC0),
        (150, 0x0056BB50),
        (161, 0x0056BD50),
        (172, 0x0056BCD0),
        (185, 0x005779E0),
        (199, 0x00568EC4),
        (213, 0x0056BB50),
    ],
    &[
        (18, 0x00492550),
        (23, 0x0047EE80),
        (46, 0x00530080),
        (62, 0x00545E80),
        (125, 0x00530080),
        (190, 0x00530080),
        (206, 0x00545E80),
    ],
    &[
        (108, 0x004F2540),
        (129, 0x004F2830),
        (166, 0x005571B0),
        (178, 0x004F2830),
        (210, 0x005571D0),
    ],
    &[],
    &[(116, 0x00546C28), (161, 0x00546C28), (192, 0x00546C28)],
    &[(24, 0x00545020), (102, 0x0054F8E0)],
    &[
        (44, 0x0056E610),
        (71, 0x0056DE80),
        (93, 0x0056DEC0),
        (98, 0x005469B0),
        (113, 0x00546AC0),
        (128, 0x00555490),
        (179, 0x00546680),
        (197, 0x00546B10),
        (211, 0x00546AF0),
        (223, 0x0056E630),
    ],
];

pub const R617FK_534F80_JT_534F60: [u32; 7] = [
    0x0053_4FFC,
    0x0053_5014,
    0x0053_5014,
    0x0053_4FC8,
    0x0053_5014,
    0x0053_4FBD,
    0x0053_4FF1,
];
pub const R617FK_534F80_GLOBAL_5C2EB0: [u32; 7] = [
    0x0089_A350,
    0x0089_A350,
    0x0089_A350,
    0x0089_A350,
    0x0089_A350,
    0x0089_A350,
    0x0089_A350,
];
pub const R617FK_534F80_BAD_CLUT: &[u8] = b"BAD CLUT";

pub const R617FK_516730_G729288: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R617FK_516730_G852EE0: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R617FK_516730_G7C4D3C: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R617FK_516730_W82650C: [u16; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R617FK_516730_G8535AC: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];

pub const R617FK_44F9B0_G676160: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R617FK_44F9B0_G676164: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R617FK_44F9B0_G676168: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R617FK_44F9B0_G67616C: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R617FK_44F9B0_G729284: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];

pub const R617FK_4F33A0_G824650: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R617FK_4F33A0_G824658: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R617FK_4F33A0_G82465C: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R617FK_4F33A0_G824660: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R617FK_4F33A0_G824664: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R617FK_4F33A0_G824668: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R617FK_4F33A0_G82466C: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R617FK_4F33A0_IAT_LOADLIBRARY: [u32; 7] = [
    0x675B_EB90,
    0x761A_0E70,
    0x761A_0E70,
    0x761A_0E70,
    0x761A_0E70,
    0x7673_0E70,
    0x7673_0E70,
];
pub const R617FK_4F33A0_IAT_GETPROCADDR: [u32; 7] = [
    0x675B_EBD0,
    0x7619_F7F0,
    0x7619_F7F0,
    0x7619_F7F0,
    0x7619_F7F0,
    0x7672_F7F0,
    0x7672_F7F0,
];
pub const R617FK_4F33A0_LIB_NAME: &str = "RASAPI32";
pub const R617FK_4F33A0_PROC_NAMES: [&str; 6] = [
    "RasDialA",
    "RasEnumConnectionsA",
    "RasEnumEntriesA",
    "RasGetConnectStatusA",
    "RasHangUpA",
    "RasGetProjectionInfoA",
];

pub const R617FK_48A740_X_821B34: [u32; 7] = [460, 460, 460, 460, 460, 202, 103];
pub const R617FK_48A740_Y_821B30: [u32; 7] = [365, 365, 365, 365, 365, 359, 56];

pub const R617FK_56BEE0_DEFAULT_A1133C: [u32; 7] = [0, 0, 0, 0, 0, 0x00FF_FFFF, 0];

pub const R617FK_4A3200_TABLE_IDS: [u16; 4] = [1028, 1029, 1032, 1032];
pub const R617FK_4A3200_LABELS: [&str; 4] = ["Programmers", "Artists", "Others", "Others"];
pub const R617FK_4A3200_G72B830: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R617FK_4A3200_G7C3C10: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R617FK_4A3200_FMT_MAIN: &[u8] = b"%s";
pub const R617FK_4A3200_FMT_ELLIPSIS: &[u8] = b"%s...";

pub const R617FK_4F23A0_G826518: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R617FK_4F23A0_G82651C: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R617FK_4F23A0_W82650C: [u16; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R617FK_4F23A0_G8244D4: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R617FK_4F23A0_G823E00: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R617FK_4F23A0_G823DFC: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R617FK_4F23A0_G826154: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R617FK_4F23A0_G823E1C: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];

pub const R617FK_544ED0_G8C1970: [u32; 7] = [272, 272, 272, 272, 272, 272, 272];
pub const R617FK_544ED0_G8C1974: [u32; 7] = [192, 192, 192, 192, 192, 192, 192];
pub const R617FK_544ED0_G8C1978: [u32; 7] = [96, 96, 96, 96, 96, 96, 96];
pub const R617FK_544ED0_G8C197C: [u32; 7] = [96, 96, 96, 96, 96, 96, 96];
pub const R617FK_544ED0_G8C1980: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R617FK_544ED0_G8C1984: [u32; 7] = [2, 2, 2, 2, 2, 2, 2];
pub const R617FK_544ED0_G8C1968: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R617FK_544ED0_G8C196C: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R617FK_544ED0_G8C1988: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];

pub const R617FK_55CEF0_G9EDAF0: [u32; 7] = [
    0x1BC3_0000,
    0x1BB6_0000,
    0x1BB6_0000,
    0x1BB7_0000,
    0x1BB5_0000,
    0x1BCB_0000,
    0x18FA_0000,
];
pub const R617FK_55CEF0_SLOT0_FIRST: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];
pub const R617FK_55CEF0_PAIRFINAL_EVENTS: [u32; 3] = [0x0000_0E2C, 0x00B4_0D60, 0x0000_0E44];

pub const R617FK_546C28_ROUND_CODE: [u8; 29] = [
    0x50, 0x9B, 0xD9, 0x3C, 0x24, 0x9B, 0xFF, 0x34, 0x24, 0xC6, 0x44, 0x24, 0x01, 0x1F, 0xD9, 0x2C,
    0x24, 0xD9, 0xFC, 0xD9, 0x6C, 0x24, 0x04, 0x9B, 0x8D, 0x64, 0x24, 0x08, 0xC3,
];

/// Decode the `call rel32` target at `off` in a dumped body.
pub fn r617fk_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let end = off.checked_add(5)?;
    if code.get(off..end)?.first() != Some(&0xE8) {
        return None;
    }
    let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
    Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
}

// ===========================================================================
// 0x00534F80 -- first-character dispatch and 0x532920 parse tail
// ===========================================================================

/// `sub_534F80` @ `0x00534F80`: `target` is the EAX object, `source` the EDX
/// object (word 0 holds the first dword, so low byte 0 is the tag), `state`
/// the EBX integer pointer and `global_5c2eb0` the saved/restored global.
///
/// If `*state == 0`, the low byte of `*source` is dispatched through the
/// seven-entry jump table at `0x534F60`:
/// `'x'` -> `on_x()` + state 3; `'{'` -> `cluth()` (0 reports `"BAD CLUT"`)
/// and `global = v + 16`, state 3; `'}'` -> state 7; `'~'` -> state 3; all
/// other tags return -1 before touching anything. Afterwards `parse` models
/// `sub_532920(target, source, 0, null, state)`, target word 6 and word 4 are
/// copied from source, the saved global is restored and 0 is returned.
pub fn r617fk_534f80(
    target: &mut [u16; 4],
    source: &[u16; 4],
    state: &mut i32,
    global_5c2eb0: &mut u32,
    mut cluth: impl FnMut() -> u32,
    mut report_bad_clut: impl FnMut(&str),
    mut on_x: impl FnMut(),
    mut parse: impl FnMut(&mut [u16; 4], &[u16; 4], i32),
) -> i32 {
    let saved_global = *global_5c2eb0;
    if *state == 0 {
        match (source[0] & 0xFF) as u8 {
            b'x' => {
                on_x();
                *state = 3;
            }
            b'{' => {
                let v = cluth();
                if v == 0 {
                    report_bad_clut("BAD CLUT");
                }
                *global_5c2eb0 = v.wrapping_add(16);
                *state = 3;
            }
            b'}' => *state = 7,
            b'~' => *state = 3,
            _ => return -1,
        }
    }
    parse(target, source, *state);
    target[3] = source[3];
    target[2] = source[2];
    *global_5c2eb0 = saved_global;
    0
}

// ===========================================================================
// 0x00516730 -- network mode toggle / host-mode state machine
// ===========================================================================

/// The three mutable global flags of `sub_516730`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R617fk516730Mode {
    pub flag_852ee0: u32,
    pub flag_7c4d3c: u32,
    pub flag_8535ac: u32,
}

/// `sub_516730` @ `0x00516730`: returns 0 on every path. The literal values
/// passed to `sub_517360` are `0x13` with `&dword_85356C` and `0x17` with 0;
/// the probe `sub_517470` receives 5. `cleanup_4fb9c0` is only called after a
/// successful probe in the `word_82650C == 0` path.
pub fn r617fk_516730(
    mode: &mut R617fk516730Mode,
    gate_729288: u32,
    word_82650c: u16,
    mut probe_517470: impl FnMut(i32) -> i32,
    mut call_517360: impl FnMut(u32, u32),
    mut cleanup_4fb9c0: impl FnMut(),
) -> i32 {
    const DF_85356C: u32 = 0x0085_356C;
    if gate_729288 != 0 {
        let v2 = u32::from(mode.flag_852ee0 == 0);
        mode.flag_852ee0 = v2;
        mode.flag_7c4d3c = v2;
        return 0;
    }
    if word_82650c == 0 {
        mode.flag_8535ac = u32::from(mode.flag_852ee0 == 0);
        call_517360(0x13, DF_85356C);
        if mode.flag_8535ac == 0 && probe_517470(5) != 0 {
            call_517360(0x17, 0);
            cleanup_4fb9c0();
        }
        return 0;
    }
    if mode.flag_852ee0 != 0 {
        mode.flag_7c4d3c = 1;
    } else {
        mode.flag_8535ac = 1;
        call_517360(0x13, DF_85356C);
    }
    0
}

// ===========================================================================
// 0x0053E290 -- crop a 16-bit tile and pad the remainder of 32 rows
// ===========================================================================

/// `sub_53E290` @ `0x0053E290` (ret 8): width/height are the sign-extended
/// 16-bit fields read from `a1+4` / `a1+6`; pixels begin at `a1+16`.
///
/// Copies `rows` x `cols` starting at `(x0, y0)` into `out`; a pixel outside
/// `0 <= x < width`, `0 <= y < height` is replaced by 0. Then emits zero rows
/// until the row counter reaches 32. The returned integer is the last `k`
/// (31 for `rows < 32`, otherwise `rows`, exactly like the compiled loop).
#[allow(clippy::too_many_arguments)]
pub fn r617fk_53e290(
    width: i32,
    height: i32,
    source: &[u16],
    rows: i32,
    cols: i32,
    x0: i32,
    y0: i32,
    out: &mut Vec<u16>,
) -> i32 {
    out.clear();
    let mut y = y0;
    let end_y = y0.wrapping_add(rows);
    while y < end_y {
        let mut x = x0;
        let end_x = x0.wrapping_add(cols);
        while x < end_x {
            let value = if x >= 0 && y >= 0 && x < width && y < height {
                let idx = x as usize + width as usize * y as usize;
                source.get(idx).copied().unwrap_or(0)
            } else {
                0
            };
            out.push(value);
            x = x.wrapping_add(1);
        }
        y = y.wrapping_add(1);
    }
    let mut result = rows;
    let mut k = rows;
    while k < 32 {
        for _ in 0..cols {
            out.push(0);
        }
        result = k;
        k += 1;
    }
    result
}

// ===========================================================================
// 0x0044F9B0 -- paged selection: drain, clamp limit-9, optional mode-0 hook
// ===========================================================================

/// State written by `sub_44F9B0`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R617fk44f9b0State {
    pub d676160: i32,
    pub d676164: i32,
    pub d676168: i32,
    pub d67616c: i32,
}

/// `sub_44F9B0` @ `0x0044F9B0`: drains `sub_4E5420(&d676158, 0)` while it
/// returns non-zero (calling `consume` each time), stores `a1`/`a2` into
/// `d676160`/`d676164`, clamps `d676168` against `limit = count(67615c) - 9`
/// using the exact `limit < 0 / 67616c != 0 / current < 0 / current > limit`
/// cascade, and when `gate_729284 == 0` calls
/// `sub_45FE20(eax=1, edx=(current>0), ebx=(current<limit))`.
/// Returns `finish(67615c)` (`sub_4E5630` is called with EAX=0x67615c and
/// EDX=ECX=EBX=0).
pub fn r617fk_44f9b0(
    state: &mut R617fk44f9b0State,
    a1: i32,
    a2: i32,
    mut drain_4e5420: impl FnMut() -> bool,
    mut consume_44fc80: impl FnMut(),
    mut count_4e5530: impl FnMut(u32) -> i32,
    gate_729284: u32,
    mut extra_45fe20: impl FnMut(i32, i32, i32),
    mut finish_4e5630: impl FnMut(u32) -> i32,
) -> i32 {
    const D67615C: u32 = 0x0067_615C;
    while drain_4e5420() {
        consume_44fc80();
    }
    state.d676160 = a1;
    state.d676164 = a2;
    let limit = count_4e5530(D67615C).wrapping_sub(9);
    if limit < 0 {
        state.d676168 = 0;
    } else if state.d67616c != 0 {
        state.d676168 = limit;
    } else if state.d676168 < 0 {
        state.d676168 = state.d67616c;
    } else if state.d676168 > limit {
        state.d676168 = limit;
    }
    if gate_729284 == 0 {
        let eax = i32::from(state.d676168 < limit);
        let edx = i32::from(state.d676168 > 0);
        extra_45fe20(1, edx, eax);
    }
    finish_4e5630(D67615C)
}

// ===========================================================================
// 0x004F33A0 -- load RASAPI32 and resolve its six exports
// ===========================================================================

/// `sub_4F3350` returns true iff the module handle and all six proc slots are
/// non-null.
pub fn r617fk_4f3350_complete(state: &[u32; 7]) -> bool {
    state.iter().all(|&x| x != 0)
}

/// `sub_4F33A0` @ `0x004F33A0`: state[0] is `hLibModule` (0x824650), state
/// 1..=6 are the GetProcAddress results at 0x824658..0x82466C. Already
/// complete -> 1. Otherwise `LoadLibraryA("RASAPI32")`; null handle returns 0.
/// Six exports are resolved in order (names below from string bytes at
/// 0x59A3F2..0x59A43F). After resolving, complete -> 1, else `cleanup()` and 0.
pub fn r617fk_4f33a0(
    state: &mut [u32; 7],
    mut load_library: impl FnMut(&str) -> u32,
    mut get_proc: impl FnMut(u32, &str) -> u32,
    mut cleanup_4f3490: impl FnMut(),
) -> u32 {
    if r617fk_4f3350_complete(state) {
        return 1;
    }
    let handle = load_library(R617FK_4F33A0_LIB_NAME);
    state[0] = handle;
    if handle == 0 {
        return 0;
    }
    for (i, name) in R617FK_4F33A0_PROC_NAMES.iter().enumerate() {
        state[i + 1] = get_proc(handle, name);
    }
    if r617fk_4f3350_complete(state) {
        return 1;
    }
    cleanup_4f3490();
    0
}

// ===========================================================================
// 0x00551130 -- 108-byte vtable query, five optional outputs
// ===========================================================================

/// Results of `sub_551130`; `None` is a null output pointer (never written).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R617fk551130Output {
    pub a2: Option<i32>,
    pub a4: Option<i32>,
    pub a3: Option<i32>,
    pub a5: Option<i32>,
    pub a6: Option<i32>,
}

/// `sub_54F6D0` @ `0x0054F6D0`: popcount by `a &= a - 1`.
pub fn r617fk_54f6d0_popcount(mut value: u32) -> i32 {
    let mut count = 0;
    while value != 0 {
        value &= value - 1;
        count += 1;
    }
    count
}

/// `sub_551130` @ `0x00551130`: query buffer (`[u32;27]` = 108 bytes) has
/// size 108 at index 0; on success index 3 -> a2, index 2 -> a4, index 4 ->
/// a5, index 9 -> a6. `a3` is:
/// - index 21 == 16 -> popcount(index 22)+popcount(index 23)+popcount(index 24);
/// - otherwise low byte of index 21.
/// A non-zero low word of the query result writes zero to each present output.
/// `present` order is `[a2, a4, a3, a5, a6]`.
pub fn r617fk_551130(
    present: [bool; 5],
    mut query: impl FnMut(&mut [u32; 27]) -> u32,
) -> R617fk551130Output {
    let mut info = [0u32; 27];
    info[0] = 108;
    let status = query(&mut info);
    if status & 0xFFFF != 0 {
        return R617fk551130Output {
            a2: present[0].then_some(0),
            a4: present[1].then_some(0),
            a3: present[2].then_some(0),
            a5: present[3].then_some(0),
            a6: present[4].then_some(0),
        };
    }
    R617fk551130Output {
        a2: present[0].then_some(info[3] as i32),
        a4: present[1].then_some(info[2] as i32),
        a5: present[3].then_some(info[4] as i32),
        a6: present[4].then_some(info[9] as i32),
        a3: present[2].then(|| {
            if info[21] == 16 {
                r617fk_54f6d0_popcount(info[22])
                    + r617fk_54f6d0_popcount(info[23])
                    + r617fk_54f6d0_popcount(info[24])
            } else {
                (info[21] & 0xFF) as i32
            }
        }),
    }
}

// ===========================================================================
// 0x0048A740 -- compute the two scroll anchor globals
// ===========================================================================

/// The byte-offset fields of the `a1` object read by `sub_48A740`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R617fk48a740Fields {
    pub field_0a: i32,
    pub flag_0b: u8,
    pub field_0c: i32,
    pub field_56: i32,
    pub field_5e: i32,
    pub field_60: i32,
    pub field_62: i32,
}

/// Outputs of `sub_48A740`; `returned` is the result of the final
/// `sub_4EC710(a1, 821B34, 821B30)`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R617fk48a740Result {
    pub x_821b34: i32,
    pub y_821b30: i32,
    pub subtracted: i32,
    pub returned: i32,
}

/// `sub_48A740` @ `0x0048A740`: `v1 = field_0c>>16`; if bit 1 of the byte at
/// `a1+11` is clear add `root_field16`; add `node_field16` once for each
/// `(field_62>>16) - (field_60>>16)` step; `x = node_field16 / 2 + v1`.
/// `y = (field_0a>>16) + (field_56>>16) - 5`. When `field_5e>>16 > 1`, a
/// `Some(v)` from `phantom(v)` (the 488AF0/488B40 sequence) is subtracted.
/// Stores both globals and returns `finish(x, y)`.
pub fn r617fk_48a740(
    fields: &R617fk48a740Fields,
    root_field16: i32,
    node_field16: i32,
    mut phantom: impl FnMut(i32) -> Option<i32>,
    mut finish: impl FnMut(i32, i32) -> i32,
) -> R617fk48a740Result {
    let mut v1 = fields.field_0c >> 16;
    if fields.flag_0b & 2 == 0 {
        v1 = v1.wrapping_add(root_field16);
    }
    let mut count = (fields.field_62 >> 16).wrapping_sub(fields.field_60 >> 16);
    while count != 0 {
        v1 = v1.wrapping_add(node_field16);
        count = count.wrapping_sub(1);
    }
    let v2 = v1.wrapping_add(node_field16 / 2);
    let mut y = (fields.field_0a >> 16)
        .wrapping_add(fields.field_56 >> 16)
        .wrapping_sub(5);
    let mut subtracted = 0;
    if fields.field_5e >> 16 > 1 {
        if let Some(v) = phantom(v2) {
            subtracted = v;
            y = y.wrapping_sub(v);
        }
    }
    let returned = finish(v2, y);
    R617fk48a740Result {
        x_821b34: v2,
        y_821b30: y,
        subtracted,
        returned,
    }
}

// ===========================================================================
// 0x0056BEE0 -- tagged pixel-descriptor converter dispatch
// ===========================================================================

/// Return value class of `sub_56BEE0`. `Default(u32)` is `dword_A1133C`,
/// `Payload` is `eax+16` for tag `'*'`, `Buffer` is the supplied EDX buffer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R617fk56bee0Result {
    Default(u32),
    Payload,
    Buffer,
}

/// `sub_56BEE0` @ `0x0056BEE0`: `desc` is the pointer returned by
/// `sub_5553A0` (null -> `Default(default_result)`). Its byte 0 selects the
/// converter; a `'*'` tag returns `desc+16` immediately. Otherwise the length
/// is the dword at `desc+2` shifted right 16, `buf[255] = 0`, and tags
/// `$ ) - , . "` call the matching converter with the body at `desc+16`;
/// `#` first runs `on_hex` (scratch, `buf`, 256) then the dash converter with
/// length 256; any other tag returns the unchanged buffer.
pub fn r617fk_56bee0(
    desc: Option<&[u8]>,
    buf: &mut [i32; 256],
    default_result: u32,
    scratch: &mut [u8; 512],
    mut on_convert: impl FnMut(u8, &[u8], u32, &mut [i32; 256]),
    mut on_hex: impl FnMut(&[u8], &mut [u8; 512], &mut [i32; 256], usize),
) -> R617fk56bee0Result {
    let Some(d) = desc else {
        return R617fk56bee0Result::Default(default_result);
    };
    if d.is_empty() {
        return R617fk56bee0Result::Default(default_result);
    }
    let tag = d[0];
    if tag == b'*' {
        return R617fk56bee0Result::Payload;
    }
    buf[255] = 0;
    let dim = if d.len() >= 6 {
        u32::from_le_bytes([d[2], d[3], d[4], d[5]]) >> 16
    } else {
        0
    };
    let body = if d.len() > 16 { &d[16..] } else { &[][..] };
    match tag {
        b'$' | b')' | b'-' | b',' | b'.' | b'"' => {
            on_convert(tag, body, dim, buf);
        }
        b'#' => {
            on_hex(body, scratch, buf, 256);
            on_convert(b'-', &scratch[..], 256, buf);
        }
        _ => {}
    }
    R617fk56bee0Result::Buffer
}

// ===========================================================================
// 0x004A3200 -- fill the GlamSub node labels with two resolved label strings
// ===========================================================================

/// `sub_4A3200` @ `0x004A3200`: resolves the primary id from
/// `u16[base]` of the table at 0x5B4810 (`base` = dword_72B830, 0..=3) and
/// formats it into `dword_72B900` with `"%s"`. `on_node` is the
/// `node[22] = &72B900` write (node from `sub_47EE80(492550(), "GlamSub")`).
/// The secondary id is table[(base + dword_7C3C10) % 4] (the branch is
/// `dword_7C3C10 == 1`, so it is base+1): if that global is 1 the label is
/// copied verbatim, otherwise it is formatted with `"%s..."`. `on_object` is
/// the `object+0x5c = &72B880` write. Returns (main, secondary).
pub fn r617fk_4a3200(
    base: u32,
    mode_7c3c10: i32,
    mut resolve_530080: impl FnMut(u16) -> String,
    mut on_node: impl FnMut(&str),
    mut on_object: impl FnMut(&str),
) -> (String, String) {
    let main_id = R617FK_4A3200_TABLE_IDS[(base & 3) as usize];
    let main = resolve_530080(main_id);
    on_node(&main);
    let sub_slot = if mode_7c3c10 == 1 {
        base.wrapping_add(mode_7c3c10 as u32) & 3
    } else {
        base.wrapping_add(1) & 3
    };
    let sub_id = R617FK_4A3200_TABLE_IDS[sub_slot as usize];
    let sub_text = resolve_530080(sub_id);
    let sub = if mode_7c3c10 == 1 {
        sub_text
    } else {
        format!("{sub_text}...")
    };
    on_object(&sub);
    (main, sub)
}

// ===========================================================================
// 0x004F23A0 -- pause cleanup sweep driven by seven 28-dword slots
// ===========================================================================

/// The globals read, and the one word mutated, by `sub_4F23A0`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R617fk4f23a0State {
    pub d826518: i32,
    pub d82651c: i32,
    pub word_82650c: u16,
    pub d8244d4: i32,
    pub d823e00: u32,
    pub d823dfc: u32,
}

/// Observable calls made by `sub_4F23A0`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct R617fk4f23a0Events {
    pub loop_cleanups: Vec<usize>,
    pub notify_5571b0: u32,
    pub notify_5571d0: u32,
}

/// `sub_4F2830` @ `0x004F2830`: linear scan for `a1` in the dword-strided
/// table at 0x823E18 (11 dwords per entry), returning the index or -1.
pub fn r617fk_4f2830(a1: u32, count: u32, ids: &[u32]) -> i32 {
    let mut i = 0u32;
    while i < count {
        if ids.get(i as usize).copied() == Some(a1) {
            return i as i32;
        }
        i += 1;
    }
    -1
}

/// `sub_4F23A0` @ `0x004F23A0`: if d826518 != 3 nothing happens. If
/// d82651c == 2 only `d8244d4 = 0`. Otherwise, when word_82650c != 0, visit
/// the seven slots at 0x826154 + 112*i, calling `cleanup(i)` for each non-zero
/// slot; if d8244d4 != 0 and the table entry for `r617fk_4f2830(d823e00)` is
/// non-zero call `notify_a`; then (also when word_82650c == 0) call
/// `notify_b` when that table entry is non-zero, and clear d8244d4.
/// `table_entry` models the byte/word test at 0x823E1C + 44*index.
#[allow(clippy::too_many_arguments)]
pub fn r617fk_4f23a0(
    state: &mut R617fk4f23a0State,
    slots: &[bool; 7],
    ids: &[u32],
    mut table_entry: impl FnMut(i32) -> bool,
    mut cleanup_4f2540: impl FnMut(usize),
    mut notify_5571b0: impl FnMut(),
    mut notify_5571d0: impl FnMut(),
) -> R617fk4f23a0Events {
    let mut events = R617fk4f23a0Events::default();
    if state.d826518 != 3 {
        return events;
    }
    if state.d82651c != 2 {
        if state.word_82650c != 0 {
            for (i, &nonzero) in slots.iter().enumerate() {
                if nonzero {
                    cleanup_4f2540(i);
                    events.loop_cleanups.push(i);
                }
            }
            let index = r617fk_4f2830(state.d823e00, state.d823dfc, ids);
            if state.d8244d4 != 0 && table_entry(index) {
                notify_5571b0();
                events.notify_5571b0 += 1;
            }
        }
        let index = r617fk_4f2830(state.d823e00, state.d823dfc, ids);
        if table_entry(index) {
            notify_5571d0();
            events.notify_5571d0 += 1;
        }
    }
    state.d8244d4 = 0;
    events
}

// ===========================================================================
// 0x004BC660 -- signed 16-bit maximum and derived HUD fields
// ===========================================================================

/// `sub_4BC660` @ `0x004BC660`: copies word 6->20, 7->19, 72->21; computes
/// the signed maximum of word 85 then 93, 89, 97, 81, 73; stores it at word
/// 22 and returns its zero-extended 16-bit bit pattern.
pub fn r617fk_4bc660(words: &mut [u16; 100]) -> u16 {
    words[20] = words[6];
    words[19] = words[7];
    words[21] = words[72];
    let mut value = words[85] as i16;
    for idx in [93usize, 89, 97, 81, 73] {
        let candidate = words[idx] as i16;
        if value < candidate {
            value = candidate;
        }
    }
    words[22] = value as u16;
    value as u16
}

// ===========================================================================
// 0x00530630 -- 8-bit nearest resample with x87 round-to-nearest helper
// ===========================================================================

/// Round an x87-loaded value the way `0x546C28` does: control word RC=0
/// (`fnstcw; mov byte [cw+1], 0x1f; fldcw; frndint`) = round to nearest,
/// ties to even. The helper bytes are pinned in `R617FK_546C28_ROUND_CODE`.
pub fn r617fk_546c28_round(value: f32) -> i32 {
    f64::from(value).round_ties_even() as i32
}

/// `sub_530630` @ `0x00530630`: `dest` (EAX), `source` (EDX), `src_offset`
/// (EDX base integer), `src_height` (ECX, a3), `src_width` (EBX, a4),
/// `dst_width` (stack a5), `dst_height` (stack a6), `saw_ff` (stack a7).
///
/// Row base = `src_width * round(i * (src_height/dst_height)) + src_offset`;
/// column = `round(f)` where `f` starts at 0 and adds
/// `src_width/dst_width` (f32) per column. Every copied byte equal to 0xFF
/// sets `*saw_ff = 1` (initialised to 0). Returns the final outer index `i`
/// (dst_height for a non-negative count).
#[allow(clippy::too_many_arguments)]
pub fn r617fk_530630(
    dest: &mut [u8],
    source: &[u8],
    src_offset: i32,
    src_height: i32,
    src_width: i32,
    dst_width: i32,
    dst_height: i32,
    saw_ff: &mut i32,
) -> i32 {
    *saw_ff = 0;
    let v13 = (f64::from(src_width) / f64::from(dst_width)) as f32;
    let v12 = (f64::from(src_height) / f64::from(dst_height)) as f32;
    let mut out_index = 0usize;
    let mut i = 0i32;
    while i < dst_height {
        let row = ((i as f64) * f64::from(v12)).round_ties_even() as i32;
        let row_base = src_width.wrapping_mul(row).wrapping_add(src_offset);
        let mut v14 = 0.0f32;
        let mut j = 0i32;
        while j < dst_width {
            let col = r617fk_546c28_round(v14);
            let index = row_base.wrapping_add(col);
            let value = if index >= 0 {
                source.get(index as usize).copied().unwrap_or(0)
            } else {
                0
            };
            if value == 0xFF {
                *saw_ff = 1;
            }
            if let Some(slot) = dest.get_mut(out_index) {
                *slot = value;
            }
            out_index += 1;
            v14 = (f64::from(v14) + f64::from(v13)) as f32;
            j += 1;
        }
        i += 1;
    }
    i
}

// ===========================================================================
// 0x00544ED0 -- display mode probe (default 2, overrides 1 and 0)
// ===========================================================================

/// Globals written by `sub_544ED0` (0x8C1968..0x8C1988).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R617fk544ed0State {
    pub d8c1968: u32,
    pub d8c196c: u32,
    pub d8c1970: u32,
    pub d8c1974: u32,
    pub d8c1978: u32,
    pub d8c197c: u32,
    pub d8c1980: u32,
    pub d8c1984: u32,
    pub d8c1988: u32,
}

/// `sub_544ED0` @ `0x00544ED0`: calls `sub_545020()` first (modeled by
/// `pre_545020`), then stores 0 to 8C1968/8C196C, EAX->8C1970, EDX->8C1974,
/// EBX->8C1978, ECX->8C197C, stack a5->8C1980 and 2->8C1984. The return value
/// starts as a5. Only when stack a6 == 0 it obtains the display object from
/// `sub_54F8E0()`, sets both 364-byte query headers to 0x16C and calls
/// vtable+0x2C; a zero result maps query words[1] flags `0x2000 & 0x4000` ->
/// mode 1, else `0x100 & 0x200` -> mode 0. The query result is returned.
pub fn r617fk_544ed0(
    state: &mut R617fk544ed0State,
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    a5: i32,
    a6: i32,
    mut pre_545020: impl FnMut(&mut R617fk544ed0State),
    mut query: impl FnMut(&mut [u32; 91]) -> i32,
) -> i32 {
    pre_545020(state);
    state.d8c1968 = 0;
    state.d8c196c = 0;
    state.d8c1970 = a1;
    state.d8c1974 = a2;
    state.d8c1978 = a4;
    state.d8c197c = a3;
    state.d8c1980 = a5 as u32;
    state.d8c1984 = 2;
    let mut result = a5;
    if a6 == 0 {
        let mut info = [0u32; 91];
        info[0] = 0x16C;
        result = query(&mut info);
        if result == 0 {
            let flags = info[1];
            if flags & 0x2000 != 0 && flags & 0x4000 != 0 {
                state.d8c1984 = 1;
            } else if flags & 0x100 != 0 && flags & 0x200 != 0 {
                state.d8c1984 = 0;
            }
        }
    }
    result
}

// ===========================================================================
// 0x0055CEF0 -- lazy per-slot worker/timer/thread layout (104-byte slots)
// ===========================================================================

/// `sub_55CEF0` @ `0x0055CEF0`: `a1` is the slot index; each slot is
/// 104 bytes (`13*a1*8`). If `slot[0] != 0` return `base` (0x9EDAF0 value)
/// immediately. Otherwise take the 0x9EDB1C lock (`sub_56E610`), write 0 at
/// slot+0x18, initialise the 0x1C timer (`sub_56DE80`), the 0x38 timer
/// (`sub_56DEC0`), store the handles from `5469B0`/`546AC0`/`555490` at
/// slot+0x54/+0x5C/+0x58, store 1 at +0x60, 255 at +0x64, create the worker
/// with `546680(0x55D2D0, id, 1, 0, -1, slot+4)`; on non-zero return it
/// passes slot+0x5C to `546B10` then `546AF0`; finally unlock `56E630` and
/// return its result.
#[allow(clippy::too_many_arguments)]
pub fn r617fk_55cef0(
    base: u32,
    id: u32,
    slot: &mut [u32; 26],
    mut lock_56e610: impl FnMut(),
    mut init_timer_56de80: impl FnMut(),
    mut init_timer_56dec0: impl FnMut(),
    mut create_event_5469b0: impl FnMut() -> u32,
    mut create_event_546ac0: impl FnMut() -> u32,
    mut create_critsec_555490: impl FnMut() -> u32,
    mut create_thread_546680: impl FnMut(&mut [u32; 26], u32) -> i32,
    mut kill_thread_546b10: impl FnMut(u32),
    mut reset_event_546af0: impl FnMut(u32),
    mut unlock_56e630: impl FnMut() -> u32,
) -> u32 {
    if slot[0] != 0 {
        return base;
    }
    lock_56e610();
    slot[6] = 0; // slot+0x18 (disassembly: mov [slot+0x18], edx after 56E610)
    init_timer_56de80();
    init_timer_56dec0();
    slot[21] = create_event_5469b0(); // slot+0x54
    slot[23] = create_event_546ac0(); // slot+0x5C
    slot[22] = create_critsec_555490(); // slot+0x58
    slot[24] = 1; // slot+0x60
    slot[25] = 255; // slot+0x64
    if create_thread_546680(slot, id) != 0 {
        kill_thread_546b10(slot[23]);
        reset_event_546af0(slot[23]);
    }
    unlock_56e630()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    fn r617fk_fnv64(data: &[u8]) -> u64 {
        let mut h = 0xCBF2_9CE4_8422_2325u64;
        for &b in data {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    fn r617fk_has(code: &[u8], needle: &[u8]) -> bool {
        code.windows(needle.len()).any(|w| w == needle)
    }

    #[test]
    fn r617fk_dump_code_table_matches_7_of_7_shapes() {
        assert_eq!(R617FK_NAMES.len(), 14);
        assert_eq!(R617FK_EAS.len(), 14);
        assert_eq!(R617FK_SIZES.len(), 14);
        assert_eq!(R617FK_CODE_SHA256.len(), 14);
        assert_eq!(R617FK_CODE_FNV64.len(), 14);
        assert_eq!(R617FK_CODE.len(), 14);
        assert_eq!(R617FK_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R617FK_CODE[i].len(),
                R617FK_SIZES[i] as usize,
                "{}",
                R617FK_NAMES[i]
            );
            assert_eq!(
                r617fk_fnv64(R617FK_CODE[i]),
                R617FK_CODE_FNV64[i],
                "{}",
                R617FK_NAMES[i]
            );
            assert_eq!(R617FK_CODE_SHA256[i].len(), 64);
            for &(off, target) in R617FK_DIRECT_CALLS[i] {
                assert_eq!(
                    r617fk_call_target(R617FK_CODE[i], R617FK_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R617FK_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 59);
        assert_eq!(R617FK_EAS[0], 0x0053_4F80);
        assert_eq!(R617FK_EAS[13], 0x0055_CEF0);
        assert_eq!(R617FK_SIZES[0], 220);
        assert_eq!(R617FK_SIZES[13], 235);

        // Immediates/motifs pinned in the dumped bodies.
        assert!(r617fk_has(
            R617FK_CODE[0],
            &[0x83, 0xE8, 0x78, 0x83, 0xF8, 0x06]
        ));
        assert!(r617fk_has(
            R617FK_CODE[1],
            &[0x66, 0x83, 0x3D, 0x0C, 0x65, 0x82, 0x00, 0x00]
        ));
        assert!(r617fk_has(R617FK_CODE[2], &[0x66, 0xC7, 0x00, 0x00, 0x00]));
        assert!(r617fk_has(R617FK_CODE[2], &[0xC2, 0x08, 0x00]));
        assert!(r617fk_has(R617FK_CODE[3], &[0x83, 0xE8, 0x09]));
        assert!(r617fk_has(R617FK_CODE[4], &[0x68, 0xE9, 0xA3, 0x59, 0x00]));
        assert!(r617fk_has(R617FK_CODE[5], &[0xBA, 0x6C, 0x00, 0x00, 0x00]));
        assert!(r617fk_has(R617FK_CODE[5], &[0x83, 0x7C, 0x24, 0x54, 0x10]));
        assert!(r617fk_has(R617FK_CODE[6], &[0x83, 0xE8, 0x05]));
        assert!(r617fk_has(R617FK_CODE[7], &[0x83, 0xFE, 0x2A]));
        assert!(r617fk_has(
            R617FK_CODE[7],
            &[0xC7, 0x81, 0xFC, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]
        ));
        assert!(r617fk_has(R617FK_CODE[8], &[0x68, 0x4A, 0x7D, 0x59, 0x00]));
        assert!(r617fk_has(R617FK_CODE[8], &[0x68, 0x4D, 0x7D, 0x59, 0x00]));
        assert!(r617fk_has(
            R617FK_CODE[9],
            &[0x83, 0x3D, 0x18, 0x65, 0x82, 0x00, 0x03]
        ));
        assert!(r617fk_has(R617FK_CODE[10], &[0x66, 0x89, 0x50, 0x28]));
        assert!(r617fk_has(R617FK_CODE[11], &[0x80, 0x38, 0xFF]));
        assert!(r617fk_has(R617FK_CODE[12], &[0xBF, 0x6C, 0x01, 0x00, 0x00]));
        assert!(r617fk_has(
            R617FK_CODE[13],
            &[0xC7, 0x40, 0x5C, 0x01, 0x00, 0x00, 0x00]
        ));
        assert!(r617fk_has(
            R617FK_CODE[13],
            &[0xC7, 0x40, 0x60, 0xFF, 0x00, 0x00, 0x00]
        ));

        assert_eq!(
            R617FK_546C28_ROUND_CODE,
            [
                0x50, 0x9B, 0xD9, 0x3C, 0x24, 0x9B, 0xFF, 0x34, 0x24, 0xC6, 0x44, 0x24, 0x01, 0x1F,
                0xD9, 0x2C, 0x24, 0xD9, 0xFC, 0xD9, 0x6C, 0x24, 0x04, 0x9B, 0x8D, 0x64, 0x24, 0x08,
                0xC3,
            ]
        );
    }

    #[test]
    fn r617fk_534f80_dump_jump_table_dispatch_and_global_restore() {
        assert_eq!(
            R617FK_534F80_JT_534F60,
            [
                0x0053_4FFC,
                0x0053_5014,
                0x0053_5014,
                0x0053_4FC8,
                0x0053_5014,
                0x0053_4FBD,
                0x0053_4FF1,
            ]
        );
        assert_eq!(R617FK_534F80_GLOBAL_5C2EB0, [0x0089_A350; 7]);
        assert_eq!(R617FK_534F80_BAD_CLUT, b"BAD CLUT");

        let log = RefCell::new(Vec::<&'static str>::new());
        let make = || ([0u16; 4], [0u16; 4], 0i32, 0x0089_A350u32);
        // 'x': on_x, state 3, parse, word copies, global restored.
        let (mut target, mut source, mut state, mut global) = make();
        source[0] = b'x' as u16;
        source[2] = 0x1234;
        source[3] = 0x5678;
        let ret = r617fk_534f80(
            &mut target,
            &source,
            &mut state,
            &mut global,
            || panic!("cluth"),
            |_| panic!("bad clut"),
            || log.borrow_mut().push("x"),
            |_t, _s, st| {
                assert_eq!(st, 3);
                log.borrow_mut().push("parse");
            },
        );
        assert_eq!(ret, 0);
        assert_eq!(state, 3);
        assert_eq!((target[2], target[3]), (0x1234, 0x5678));
        assert_eq!(global, 0x0089_A350);
        assert_eq!(*log.borrow(), vec!["x", "parse"]);

        // Low byte only: 0xFF78 still selects 'x'.
        let (mut target, mut source, mut state, mut global) = make();
        source[0] = 0xFF78;
        assert_eq!(
            r617fk_534f80(
                &mut target,
                &source,
                &mut state,
                &mut global,
                || panic!(),
                |_| panic!(),
                || {},
                |_, _, _| {}
            ),
            0
        );
        assert_eq!(state, 3);

        // '{' with null cluth reports BAD CLUT and still sets global+16/state 3.
        let (mut target, mut source, mut state, mut global) = make();
        source[0] = b'{' as u16;
        let reported = Cell::new(0);
        let ret = r617fk_534f80(
            &mut target,
            &source,
            &mut state,
            &mut global,
            || 0,
            |s| {
                assert_eq!(s, "BAD CLUT");
                reported.set(reported.get() + 1);
            },
            || panic!(),
            |_, _, _| {},
        );
        assert_eq!(ret, 0);
        assert_eq!(state, 3);
        assert_eq!(reported.get(), 1);
        assert_eq!(global, 0x0089_A350);

        // '{' with a real cluth value sets state 3 and restores the saved global.
        let (mut target, mut source, mut state, mut global) = make();
        source[0] = b'{' as u16;
        let ret = r617fk_534f80(
            &mut target,
            &source,
            &mut state,
            &mut global,
            || 0x1234,
            |_| panic!(),
            || panic!(),
            |_, _, _| {},
        );
        assert_eq!(ret, 0);
        assert_eq!(state, 3);
        assert_eq!(global, 0x0089_A350);

        // '}' -> 7, '~' -> 3.
        for (tag, want) in [(b'}', 7i32), (b'~', 3i32)] {
            let (mut target, mut source, mut state, mut global) = make();
            source[0] = tag as u16;
            let ret = r617fk_534f80(
                &mut target,
                &source,
                &mut state,
                &mut global,
                || panic!(),
                |_| panic!(),
                || panic!(),
                |_, _, _| {},
            );
            assert_eq!(ret, 0);
            assert_eq!(state, want);
            assert_eq!(global, 0x0089_A350);
        }

        // Unknown tag returns -1 before parse/copies.
        let (mut target, mut source, mut state, mut global) = make();
        source[0] = b'y' as u16;
        target[2] = 0xAAAA;
        let ret = r617fk_534f80(
            &mut target,
            &source,
            &mut state,
            &mut global,
            || panic!(),
            |_| panic!(),
            || panic!(),
            |_, _, _| panic!(),
        );
        assert_eq!(ret, -1);
        assert_eq!(state, 0);
        assert_eq!(target[2], 0xAAAA);
        assert_eq!(global, 0x0089_A350);

        // Non-zero state skips the switch (even for an invalid tag) and parses.
        let (mut target, mut source, mut state, mut global) = make();
        state = 5;
        source[0] = b'y' as u16;
        source[2] = 0x2222;
        let ret = r617fk_534f80(
            &mut target,
            &source,
            &mut state,
            &mut global,
            || panic!(),
            |_| panic!(),
            || panic!(),
            |_, _, st| assert_eq!(st, 5),
        );
        assert_eq!(ret, 0);
        assert_eq!(target[2], 0x2222);
    }

    #[test]
    fn r617fk_516730_dump_host_mode_and_fallback_paths() {
        assert_eq!(R617FK_516730_G729288, [0u32; 7]);
        assert_eq!(R617FK_516730_G852EE0, [0u32; 7]);
        assert_eq!(R617FK_516730_G7C4D3C, [0u32; 7]);
        assert_eq!(R617FK_516730_W82650C, [1u16; 7]);
        assert_eq!(R617FK_516730_G8535AC, [0u32; 7]);

        // Dumped state: gate 0, host word 1, 852EE0 0 -> 8535AC=1 + 517360(0x13,...).
        let mut mode = R617fk516730Mode::default();
        let calls = RefCell::new(Vec::<(u32, u32)>::new());
        let probed = RefCell::new(Vec::new());
        let cleaned = Cell::new(0);
        let r = r617fk_516730(
            &mut mode,
            0,
            1,
            |v| {
                probed.borrow_mut().push(v);
                0
            },
            |a, b| calls.borrow_mut().push((a, b)),
            || cleaned.set(cleaned.get() + 1),
        );
        assert_eq!(r, 0);
        assert_eq!(mode.flag_8535ac, 1);
        assert_eq!(mode.flag_7c4d3c, 0);
        assert_eq!(*calls.borrow(), vec![(0x13, 0x0085_356C)]);
        assert!(probed.borrow().is_empty());

        // Host word 1 and 852EE0 != 0 -> only 7C4D3C=1.
        mode = R617fk516730Mode {
            flag_852ee0: 1,
            flag_7c4d3c: 0,
            flag_8535ac: 0,
        };
        calls.borrow_mut().clear();
        assert_eq!(
            r617fk_516730(
                &mut mode,
                0,
                1,
                |_| panic!(),
                |a, b| calls.borrow_mut().push((a, b)),
                || panic!()
            ),
            0
        );
        assert_eq!(mode.flag_7c4d3c, 1);
        assert_eq!(mode.flag_8535ac, 0);
        assert!(calls.borrow().is_empty());

        // Gate 729288 != 0: toggles 852EE0 and mirrors it into 7C4D3C.
        let mut mode = R617fk516730Mode::default();
        assert_eq!(
            r617fk_516730(&mut mode, 1, 0, |_| panic!(), |_, _| panic!(), || panic!()),
            0
        );
        assert_eq!((mode.flag_852ee0, mode.flag_7c4d3c), (1, 1));
        assert_eq!(
            r617fk_516730(&mut mode, 1, 0, |_| panic!(), |_, _| panic!(), || panic!()),
            0
        );
        assert_eq!((mode.flag_852ee0, mode.flag_7c4d3c), (0, 0));

        // Host word 0: 8535AC = !852EE0; only when it is 0 is sub_517470(5) probed.
        let mut mode = R617fk516730Mode {
            flag_852ee0: 1,
            flag_7c4d3c: 0,
            flag_8535ac: 0,
        };
        calls.borrow_mut().clear();
        probed.borrow_mut().clear();
        let r = r617fk_516730(
            &mut mode,
            0,
            0,
            |v| {
                probed.borrow_mut().push(v);
                0
            },
            |a, b| calls.borrow_mut().push((a, b)),
            || cleaned.set(cleaned.get() + 1),
        );
        assert_eq!(r, 0);
        assert_eq!(mode.flag_8535ac, 0);
        assert_eq!(*probed.borrow(), vec![5]);
        assert_eq!(*calls.borrow(), vec![(0x13, 0x0085_356C)]);
        assert_eq!(cleaned.get(), 0);

        // Probe success -> 517360(0x17,0) then sub_4FB9C0.
        let mut mode = R617fk516730Mode {
            flag_852ee0: 1,
            flag_7c4d3c: 0,
            flag_8535ac: 0,
        };
        calls.borrow_mut().clear();
        let r = r617fk_516730(
            &mut mode,
            0,
            0,
            |v| {
                assert_eq!(v, 5);
                1
            },
            |a, b| calls.borrow_mut().push((a, b)),
            || cleaned.set(cleaned.get() + 1),
        );
        assert_eq!(r, 0);
        assert_eq!(*calls.borrow(), vec![(0x13, 0x0085_356C), (0x17, 0)]);
        assert_eq!(cleaned.get(), 1);

        // Host word 0 with 852EE0 == 0: 8535AC becomes 1 and probe is skipped.
        let mut mode = R617fk516730Mode::default();
        calls.borrow_mut().clear();
        assert_eq!(
            r617fk_516730(
                &mut mode,
                0,
                0,
                |_| panic!(),
                |a, b| calls.borrow_mut().push((a, b)),
                || panic!()
            ),
            0
        );
        assert_eq!(mode.flag_8535ac, 1);
        assert_eq!(*calls.borrow(), vec![(0x13, 0x0085_356C)]);
    }

    #[test]
    fn r617fk_53e290_dump_30x32_tiles_pad_to_32_rows() {
        // Small crop: 4x3 source, rows=2, cols=5 at (2,1); y=1 -> 7,8,0,0,0;
        // y=2 -> 11,12,0,0,0, then 30 zero rows to total 32.
        let small: Vec<u16> = (1..=12).collect();
        let mut out = Vec::new();
        let ret = r617fk_53e290(4, 3, &small, 2, 5, 2, 1, &mut out);
        assert_eq!(ret, 31);
        assert_eq!(out.len(), 32 * 5);
        assert_eq!(&out[..10], &[7, 8, 0, 0, 0, 11, 12, 0, 0, 0]);
        assert!(out[10..].iter().all(|&v| v == 0));

        // Caller shape from 0x53E520: 96x90 atlas, 30 rows x 32 cols at (32,30).
        let width = 96usize;
        let height = 90usize;
        let atlas: Vec<u16> = (0..width * height).map(|i| (i % 65535) as u16).collect();
        out.clear();
        let ret = r617fk_53e290(
            width as i32,
            height as i32,
            &atlas,
            30,
            32,
            32,
            30,
            &mut out,
        );
        assert_eq!(ret, 31);
        assert_eq!(out.len(), 32 * 32);
        assert_eq!(out[0], (30 * width + 32) as u16);
        assert_eq!(out[29 * 32 + 31], (59 * width + 63) as u16);
        assert!(out[30 * 32..].iter().all(|&v| v == 0));

        // rows=32 already fills 32 rows: loop returns rows (32) and pads nothing.
        out.clear();
        let ret = r617fk_53e290(4, 3, &small, 32, 4, 0, 0, &mut out);
        assert_eq!(ret, 32);
        assert_eq!(out.len(), 32 * 4);
        assert_eq!(&out[..12], &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]);
        assert!(out[12..].iter().all(|&v| v == 0));

        // Sign-extended 16-bit dimensions: -1 width accepts nothing.
        out.clear();
        let ret = r617fk_53e290(-1, 3, &small, 1, 2, 0, 0, &mut out);
        assert_eq!(ret, 31);
        assert!(out.iter().all(|&v| v == 0));
    }

    #[test]
    fn r617fk_44f9b0_dump_gate_and_clamp_cascade() {
        assert_eq!(R617FK_44F9B0_G676160, [0u32; 7]);
        assert_eq!(R617FK_44F9B0_G676164, [0u32; 7]);
        assert_eq!(R617FK_44F9B0_G676168, [0u32; 7]);
        assert_eq!(R617FK_44F9B0_G67616C, [0u32; 7]);
        assert_eq!(R617FK_44F9B0_G729284, [1, 1, 1, 1, 1, 0, 1]);

        let mut state = R617fk44f9b0State::default();
        let drains = Cell::new(0);
        let consumed = Cell::new(0);
        let extra = RefCell::new(Vec::new());
        let ret = r617fk_44f9b0(
            &mut state,
            11,
            22,
            || {
                drains.set(drains.get() + 1);
                drains.get() <= 2
            },
            || consumed.set(consumed.get() + 1),
            |ptr| {
                assert_eq!(ptr, 0x0067_615C);
                20
            },
            1,
            |a, b, c| extra.borrow_mut().push((a, b, c)),
            |ptr| {
                assert_eq!(ptr, 0x0067_615C);
                77
            },
        );
        assert_eq!(ret, 77);
        assert_eq!(drains.get(), 3);
        assert_eq!(consumed.get(), 2);
        assert_eq!((state.d676160, state.d676164), (11, 22));
        assert_eq!(state.d676168, 0); // limit=11, current 0 stays 0
        assert!(extra.borrow().is_empty()); // gate 729284=1 skip

        // Dialog gate (729284=0): limit=15-9=6, current 0<6 -> (1, 0, 1).
        let mut state = R617fk44f9b0State::default();
        extra.borrow_mut().clear();
        let ret = r617fk_44f9b0(
            &mut state,
            1,
            2,
            || false,
            || panic!(),
            |_| 15,
            0,
            |a, b, c| extra.borrow_mut().push((a, b, c)),
            |_| 88,
        );
        assert_eq!(ret, 88);
        assert_eq!(state.d676168, 0);
        assert_eq!(*extra.borrow(), vec![(1, 0, 1)]);

        // current 9 > limit 6 -> clamp 6; then current==limit -> eax flag 0.
        let mut state = R617fk44f9b0State {
            d676160: 0,
            d676164: 0,
            d676168: 9,
            d67616c: 0,
        };
        extra.borrow_mut().clear();
        let ret = r617fk_44f9b0(
            &mut state,
            0,
            0,
            || false,
            || panic!(),
            |_| 15,
            0,
            |a, b, c| extra.borrow_mut().push((a, b, c)),
            |_| 0,
        );
        assert_eq!(ret, 0);
        assert_eq!(state.d676168, 6);
        assert_eq!(*extra.borrow(), vec![(1, 1, 0)]);

        // current -1 < 0 -> set to 67616C (0); flags (0<6)=1, (0>0)=0.
        let mut state = R617fk44f9b0State {
            d676160: 0,
            d676164: 0,
            d676168: -1,
            d67616c: 0,
        };
        extra.borrow_mut().clear();
        let _ = r617fk_44f9b0(
            &mut state,
            0,
            0,
            || false,
            || panic!(),
            |_| 15,
            0,
            |a, b, c| extra.borrow_mut().push((a, b, c)),
            |_| 0,
        );
        assert_eq!(state.d676168, 0);
        assert_eq!(*extra.borrow(), vec![(1, 0, 1)]);

        // 67616C != 0 forces current=limit.
        let mut state = R617fk44f9b0State {
            d676160: 0,
            d676164: 0,
            d676168: 0,
            d67616c: 3,
        };
        let _ = r617fk_44f9b0(
            &mut state,
            0,
            0,
            || false,
            || panic!(),
            |_| 15,
            1,
            |_, _, _| panic!(),
            |_| 0,
        );
        assert_eq!(state.d676168, 6);

        // limit negative -> current forced to 0, regardless of 67616C.
        let mut state = R617fk44f9b0State {
            d676160: 0,
            d676164: 0,
            d676168: 5,
            d67616c: 3,
        };
        extra.borrow_mut().clear();
        let _ = r617fk_44f9b0(
            &mut state,
            0,
            0,
            || false,
            || panic!(),
            |_| 5,
            0,
            |a, b, c| extra.borrow_mut().push((a, b, c)),
            |_| 0,
        );
        assert_eq!(state.d676168, 0);
        assert_eq!(*extra.borrow(), vec![(1, 0, 0)]);
    }

    #[test]
    fn r617fk_4f33a0_dump_ras_exports_and_cleanup() {
        assert_eq!(R617FK_4F33A0_G824650, [0u32; 7]);
        assert_eq!(R617FK_4F33A0_G824658, [0u32; 7]);
        assert_eq!(R617FK_4F33A0_G82466C, [0u32; 7]);
        assert_eq!(R617FK_4F33A0_IAT_LOADLIBRARY[0], 0x675B_EB90);
        assert_eq!(R617FK_4F33A0_IAT_GETPROCADDR[5], 0x7672_F7F0);
        assert_eq!(R617FK_4F33A0_LIB_NAME, "RASAPI32");
        assert_eq!(R617FK_4F33A0_PROC_NAMES[0], "RasDialA");
        assert_eq!(R617FK_4F33A0_PROC_NAMES[5], "RasGetProjectionInfoA");
        assert!(r617fk_4f3350_complete(&[1, 1, 1, 1, 1, 1, 1]));
        assert!(!r617fk_4f3350_complete(&[1, 1, 1, 1, 1, 1, 0]));

        // Already complete -> 1 without LoadLibrary.
        let mut state = [7u32; 7];
        assert_eq!(
            r617fk_4f33a0(&mut state, |_| panic!(), |_, _| panic!(), || panic!()),
            1
        );
        assert_eq!(state, [7u32; 7]);

        // Null module handle -> 0, no proc resolution or cleanup.
        let mut state = [0u32; 7];
        let loaded = RefCell::new(Vec::new());
        let procs = RefCell::new(Vec::new());
        let cleaned = Cell::new(0);
        let r = r617fk_4f33a0(
            &mut state,
            |name| {
                loaded.borrow_mut().push(name.to_string());
                0
            },
            |h, n| {
                procs.borrow_mut().push((h, n.to_string()));
                1
            },
            || cleaned.set(cleaned.get() + 1),
        );
        assert_eq!(r, 0);
        assert_eq!(*loaded.borrow(), vec!["RASAPI32".to_string()]);
        assert!(procs.borrow().is_empty());
        assert_eq!(cleaned.get(), 0);

        // Handle nonzero, all six exports resolve -> 1, names in table order.
        let mut state = [0u32; 7];
        let r = r617fk_4f33a0(
            &mut state,
            |name| {
                assert_eq!(name, R617FK_4F33A0_LIB_NAME);
                0x1000
            },
            |h, n| {
                assert_eq!(h, 0x1000);
                procs.borrow_mut().push((h, n.to_string()));
                0x2000 + procs.borrow().len() as u32
            },
            || panic!(),
        );
        assert_eq!(r, 1);
        assert_eq!(state[0], 0x1000);
        assert_eq!(
            &state[1..],
            &[0x2001, 0x2002, 0x2003, 0x2004, 0x2005, 0x2006]
        );
        let procs_borrow = procs.borrow();
        let names: Vec<&str> = procs_borrow.iter().map(|(_, n)| n.as_str()).collect();
        assert_eq!(names, R617FK_4F33A0_PROC_NAMES);
        drop(procs_borrow);

        // One export missing -> cleanup and 0, all six slots are still written.
        let mut state = [0u32; 7];
        procs.borrow_mut().clear();
        let cleaned = Cell::new(0);
        let r = r617fk_4f33a0(
            &mut state,
            |_| 0x1001,
            |_, n| {
                if n == "RasGetProjectionInfoA" {
                    0
                } else {
                    0x3000
                }
            },
            || cleaned.set(cleaned.get() + 1),
        );
        assert_eq!(r, 0);
        assert_eq!(cleaned.get(), 1);
        assert_eq!(state[6], 0);
        assert_eq!(state[1], 0x3000);
    }

    #[test]
    fn r617fk_551130_dump_108_byte_query_and_field_order() {
        // sub_54F6D0 seen through dump words 192/96/0: popcount 2/2/0.
        assert_eq!(r617fk_54f6d0_popcount(192), 2);
        assert_eq!(r617fk_54f6d0_popcount(96), 2);
        assert_eq!(r617fk_54f6d0_popcount(0), 0);
        assert_eq!(r617fk_54f6d0_popcount(0xFFFF_FFFF), 32);

        let seen_size = Cell::new(0u32);
        let out = r617fk_551130([true; 5], |info| {
            seen_size.set(info[0]);
            info[2] = 0x13; // a4
            info[3] = 0x14; // a2
            info[4] = 0x15; // a5
            info[9] = 0x16; // a6
            info[21] = 16;
            info[22] = 0x1; // popcount 1
            info[23] = 0x3; // popcount 2
            info[24] = 0; // popcount 0
            0
        });
        assert_eq!(seen_size.get(), 108);
        assert_eq!(
            out,
            R617fk551130Output {
                a2: Some(0x14),
                a4: Some(0x13),
                a3: Some(3),
                a5: Some(0x15),
                a6: Some(0x16),
            }
        );

        // Non-16 format uses low byte of info[21].
        let out = r617fk_551130([true, false, true, false, false], |info| {
            info[21] = 0x1234_5678;
            info[2] = 9;
            0x0001_0000 // low word zero -> success
        });
        assert_eq!(
            out,
            R617fk551130Output {
                a2: Some(0),
                a4: None,
                a3: Some(0x78),
                a5: None,
                a6: None,
            }
        );

        // Error (low word non-zero) clears only present outputs.
        let out = r617fk_551130([true, false, true, false, true], |info| {
            info[21] = 16;
            info[22] = 1;
            info[3] = 99;
            1
        });
        assert_eq!(
            out,
            R617fk551130Output {
                a2: Some(0),
                a4: None,
                a3: Some(0),
                a5: None,
                a6: Some(0),
            }
        );
    }

    #[test]
    fn r617fk_48a740_dump_anchor_globals_and_layout_math() {
        assert_eq!(R617FK_48A740_X_821B34, [460, 460, 460, 460, 460, 202, 103]);
        assert_eq!(R617FK_48A740_Y_821B30, [365, 365, 365, 365, 365, 359, 56]);

        let fields = R617fk48a740Fields {
            field_0a: 200 << 16,
            flag_0b: 0,
            field_0c: 50 << 16,
            field_56: 30 << 16,
            field_5e: 0,
            field_60: 2 << 16,
            field_62: 5 << 16,
        };
        let finish_args = Cell::new((0i32, 0i32));
        let res = r617fk_48a740(
            &fields,
            10,
            4,
            |_| panic!("no phantom"),
            |x, y| {
                finish_args.set((x, y));
                0x55
            },
        );
        // v1=50+10 + 3*4 = 72; x=72+2=74; y=200+30-5=225.
        assert_eq!(
            res,
            R617fk48a740Result {
                x_821b34: 74,
                y_821b30: 225,
                subtracted: 0,
                returned: 0x55
            }
        );
        assert_eq!(finish_args.get(), (74, 225));

        // flag bit 1 set -> root_field16 is not added.
        let mut fields2 = fields;
        fields2.flag_0b = 2;
        let res = r617fk_48a740(&fields2, 10, 4, |_| None, |_, _| 0);
        assert_eq!((res.x_821b34, res.y_821b30), (64, 225));

        // field_5e>>16 > 1: phantom result is subtracted from y.
        let mut fields3 = fields;
        fields3.field_5e = 2 << 16;
        let phantom_arg = Cell::new(0);
        let res = r617fk_48a740(
            &fields3,
            10,
            4,
            |x| {
                phantom_arg.set(x);
                Some(7)
            },
            |_, _| 0,
        );
        assert_eq!(phantom_arg.get(), 74);
        assert_eq!((res.x_821b34, res.y_821b30, res.subtracted), (74, 218, 7));

        // count 0 -> no node16 additions.
        let mut fields4 = fields;
        fields4.field_60 = 5 << 16;
        let res = r617fk_48a740(&fields4, 10, 4, |_| None, |_, _| 0);
        assert_eq!(res.x_821b34, 62);
    }

    #[test]
    fn r617fk_56bee0_dump_default_and_tag_dispatch() {
        assert_eq!(
            R617FK_56BEE0_DEFAULT_A1133C,
            [0, 0, 0, 0, 0, 0x00FF_FFFF, 0]
        );
        let default = R617FK_56BEE0_DEFAULT_A1133C[5];
        let mut buf = [7i32; 256];
        let mut scratch = [0u8; 512];
        let res = r617fk_56bee0(
            None,
            &mut buf,
            default,
            &mut scratch,
            |_, _, _, _| panic!(),
            |_, _, _, _| panic!(),
        );
        assert_eq!(res, R617fk56bee0Result::Default(default));
        assert!(buf.iter().all(|&v| v == 7));

        // '*' returns payload immediately and leaves buf/buffer[255] alone.
        let mut desc = [0u8; 24];
        desc[0] = b'*';
        buf = [9i32; 256];
        let res = r617fk_56bee0(
            Some(&desc),
            &mut buf,
            default,
            &mut scratch,
            |_, _, _, _| panic!(),
            |_, _, _, _| panic!(),
        );
        assert_eq!(res, R617fk56bee0Result::Payload);
        assert_eq!(buf[255], 9);

        // Every normal tag receives the body at +16 and dim = dword[2..6]>>16.
        let calls = RefCell::new(Vec::<(u8, Vec<u8>, u32)>::new());
        for tag in [b'$', b')', b'-', b',', b'.', b'"'] {
            let mut d = vec![0u8; 24];
            d[0] = tag;
            let raw = 3u32 << 16;
            d[2..6].copy_from_slice(&raw.to_le_bytes());
            let body = b"abc";
            d[16..19].copy_from_slice(body);
            buf = [0xAA; 256];
            let res = r617fk_56bee0(
                Some(&d),
                &mut buf,
                default,
                &mut scratch,
                |t, b, dim, _| {
                    calls.borrow_mut().push((t, b[..3].to_vec(), dim));
                },
                |_, _, _, _| panic!(),
            );
            assert_eq!(res, R617fk56bee0Result::Buffer);
            assert_eq!(buf[255], 0);
            assert_eq!(calls.borrow().last(), Some(&(tag, b"abc".to_vec(), 3)));
        }

        // '#' decodes into scratch (on_hex) then calls the dash converter with 256.
        let mut d = vec![0u8; 24];
        d[0] = b'#';
        d[2..6].copy_from_slice(&(9u32 << 16).to_le_bytes());
        d[16..18].copy_from_slice(&[1, 2]);
        let hex_args = RefCell::new(Vec::<(Vec<u8>, usize)>::new());
        let conv = RefCell::new(Vec::<(u8, u32, usize)>::new());
        let res = r617fk_56bee0(
            Some(&d),
            &mut buf,
            default,
            &mut scratch,
            |t, b, dim, _| conv.borrow_mut().push((t, dim, b.len())),
            |b, scratch, _, len| {
                assert_eq!(len, 256);
                hex_args.borrow_mut().push((b[..2].to_vec(), len));
                scratch[0] = 0x5A;
            },
        );
        assert_eq!(res, R617fk56bee0Result::Buffer);
        assert_eq!(*hex_args.borrow(), vec![(vec![1, 2], 256)]);
        assert_eq!(*conv.borrow(), vec![(b'-', 256, scratch.len())]);
        assert_eq!(scratch[0], 0x5A);

        // Unknown tag: buf[255]=0, no converter.
        d[0] = b'?';
        buf = [0xAA; 256];
        let res = r617fk_56bee0(
            Some(&d),
            &mut buf,
            default,
            &mut scratch,
            |_, _, _, _| panic!(),
            |_, _, _, _| panic!(),
        );
        assert_eq!(res, R617fk56bee0Result::Buffer);
        assert_eq!(buf[255], 0);
    }

    #[test]
    fn r617fk_4a3200_dump_labels_and_ellipsis_modes() {
        assert_eq!(R617FK_4A3200_TABLE_IDS, [1028, 1029, 1032, 1032]);
        assert_eq!(
            R617FK_4A3200_LABELS,
            ["Programmers", "Artists", "Others", "Others"]
        );
        assert_eq!(R617FK_4A3200_G72B830, [0u32; 7]);
        assert_eq!(R617FK_4A3200_G7C3C10, [0u32; 7]);
        assert_eq!(R617FK_4A3200_FMT_MAIN, b"%s");
        assert_eq!(R617FK_4A3200_FMT_ELLIPSIS, b"%s...");

        let ids = RefCell::new(Vec::<u16>::new());
        let node = RefCell::new(String::new());
        let obj = RefCell::new(String::new());
        let mut resolve = |id: u16| -> String {
            ids.borrow_mut().push(id);
            match id {
                1028 => R617FK_4A3200_LABELS[0].to_string(),
                1029 => R617FK_4A3200_LABELS[1].to_string(),
                1032 => R617FK_4A3200_LABELS[2].to_string(),
                _ => panic!("unknown id {id}"),
            }
        };
        let (main, sub) = r617fk_4a3200(
            0,
            0,
            &mut resolve,
            |s| *node.borrow_mut() = s.to_string(),
            |s| *obj.borrow_mut() = s.to_string(),
        );
        assert_eq!((main.as_str(), sub.as_str()), ("Programmers", "Artists..."));
        assert_eq!(*ids.borrow(), vec![1028, 1029]);
        assert_eq!(*node.borrow(), "Programmers");
        assert_eq!(*obj.borrow(), "Artists...");

        // base=2 -> table[2]=Others; (2+1)%4=3 also Others -> "Others...".
        ids.borrow_mut().clear();
        assert_eq!(
            r617fk_4a3200(2, 0, &mut resolve, |_| {}, |_| {}),
            ("Others".to_string(), "Others...".to_string())
        );
        // base=3 -> main table[3]=Others, sub table[0]=Programmers.
        assert_eq!(
            r617fk_4a3200(3, 0, &mut resolve, |_| {}, |_| {}),
            ("Others".to_string(), "Programmers...".to_string())
        );
        // dword_7C3C10 == 1 uses the verbatim branch (no ellipsis).
        ids.borrow_mut().clear();
        assert_eq!(
            r617fk_4a3200(0, 1, &mut resolve, |_| {}, |_| {}),
            ("Programmers".to_string(), "Artists".to_string())
        );
        assert_eq!(*ids.borrow(), vec![1028, 1029]);
        assert_eq!(
            r617fk_4a3200(3, 1, &mut resolve, |_| {}, |_| {}),
            ("Others".to_string(), "Programmers".to_string())
        );
    }

    #[test]
    fn r617fk_4f23a0_dump_disabled_gate_and_cleanup_plan() {
        assert_eq!(R617FK_4F23A0_G826518, [0u32; 7]);
        assert_eq!(R617FK_4F23A0_G82651C, [0u32; 7]);
        assert_eq!(R617FK_4F23A0_W82650C, [1u16; 7]);
        assert_eq!(R617FK_4F23A0_G8244D4, [0u32; 7]);
        assert_eq!(R617FK_4F23A0_G823E00, [0u32; 7]);
        assert_eq!(R617FK_4F23A0_G823DFC, [0u32; 7]);
        assert_eq!(R617FK_4F23A0_G823E1C, [0u32; 7]);

        assert_eq!(r617fk_4f2830(20, 3, &[10, 20, 30]), 1);
        assert_eq!(r617fk_4f2830(99, 3, &[10, 20, 30]), -1);
        assert_eq!(r617fk_4f2830(10, 0, &[10]), -1);

        // Dumped state: all gates 0, so absolutely nothing is called or changed.
        let mut state = R617fk4f23a0State {
            d826518: 0,
            d82651c: 0,
            word_82650c: 1,
            d8244d4: 0,
            d823e00: 0,
            d823dfc: 0,
        };
        let events = r617fk_4f23a0(
            &mut state,
            &[true; 7],
            &[],
            |_| panic!(),
            |_| panic!(),
            || panic!(),
            || panic!(),
        );
        assert_eq!(events, R617fk4f23a0Events::default());

        // 82651C == 2: clear d4 only, even for the otherwise active gates.
        let mut state = R617fk4f23a0State {
            d826518: 3,
            d82651c: 2,
            word_82650c: 1,
            d8244d4: 77,
            d823e00: 0,
            d823dfc: 0,
        };
        let events = r617fk_4f23a0(
            &mut state,
            &[true; 7],
            &[],
            |_| panic!(),
            |_| panic!(),
            || panic!(),
            || panic!(),
        );
        assert_eq!(state.d8244d4, 0);
        assert_eq!(events, R617fk4f23a0Events::default());

        // Active path: slots 0,2,6; find index 1 (id 20); entry true -> both notifies.
        let mut state = R617fk4f23a0State {
            d826518: 3,
            d82651c: 1,
            word_82650c: 1,
            d8244d4: 5,
            d823e00: 20,
            d823dfc: 3,
        };
        let slots = [true, false, true, false, false, false, true];
        let ids = [10u32, 20, 30];
        let entry_args = RefCell::new(Vec::new());
        let clean_args = RefCell::new(Vec::new());
        let events = r617fk_4f23a0(
            &mut state,
            &slots,
            &ids,
            |idx| {
                entry_args.borrow_mut().push(idx);
                idx == 1
            },
            |i| clean_args.borrow_mut().push(i),
            || {},
            || {},
        );
        assert_eq!(state.d8244d4, 0);
        assert_eq!(events.loop_cleanups, vec![0, 2, 6]);
        assert_eq!(*clean_args.borrow(), vec![0, 2, 6]);
        assert_eq!(events.notify_5571b0, 1);
        assert_eq!(events.notify_5571d0, 1);
        assert_eq!(*entry_args.borrow(), vec![1, 1]);

        // d4 == 0 -> notify_a skipped, word_82650C == 0 skips loop and notify_a
        // but notify_b still runs for the table entry.
        let mut state = R617fk4f23a0State {
            d826518: 3,
            d82651c: 1,
            word_82650c: 0,
            d8244d4: 5,
            d823e00: 20,
            d823dfc: 3,
        };
        let events = r617fk_4f23a0(
            &mut state,
            &slots,
            &ids,
            |idx| idx == 1,
            |_| panic!(),
            || panic!(),
            || {},
        );
        assert_eq!(events.loop_cleanups, Vec::<usize>::new());
        assert_eq!(events.notify_5571b0, 0);
        assert_eq!(events.notify_5571d0, 1);
        assert_eq!(state.d8244d4, 0);

        // Not-found index (-1) passed through unchanged to the table test.
        let mut state = R617fk4f23a0State {
            d826518: 3,
            d82651c: 1,
            word_82650c: 1,
            d8244d4: 0,
            d823e00: 99,
            d823dfc: 3,
        };
        let seen = Cell::new(123);
        let events = r617fk_4f23a0(
            &mut state,
            &slots,
            &ids,
            |idx| {
                seen.set(idx);
                false
            },
            |_| {},
            || panic!(),
            || panic!(),
        );
        assert_eq!(seen.get(), -1);
        assert_eq!(events.notify_5571b0, 0);
        assert_eq!(events.notify_5571d0, 0);
        assert_eq!(state.d8244d4, 0);
    }

    #[test]
    fn r617fk_4bc660_signed_word_max_and_derived_fields() {
        // Dump words at 0x5B9258: w85=0x3F80, w93=0xFFFF(-1), w89/w97/w81/w73=0.
        // Signed maximum is 0x3F80; the other words exercise sign handling.
        let mut dump_words = [0u16; 100];
        dump_words[85] = 0x3F80;
        dump_words[93] = 0xFFFF;
        assert_eq!(r617fk_4bc660(&mut dump_words), 0x3F80);
        assert_eq!(dump_words[22], 0x3F80);

        let mut words = [0u16; 100];
        words[6] = 0x1111;
        words[7] = 0x2222;
        words[72] = 0x3333;
        words[85] = 0xFFF0; // -16
        words[93] = 0xFFFE; // -2
        words[89] = 10;
        words[97] = 0;
        words[81] = 0;
        words[73] = 0;
        let ret = r617fk_4bc660(&mut words);
        assert_eq!((words[20], words[19], words[21]), (0x1111, 0x2222, 0x3333));
        assert_eq!(ret, 10);
        assert_eq!(words[22], 10);

        let mut words = [0u16; 100];
        words[85] = 0xFFF0; // -16
        words[93] = 0x8000; // -32768
        words[89] = 0xFFFE; // -2, the signed maximum
        words[97] = 0xFFFD; // -3
        words[81] = 0xFFFC; // -4
        words[73] = 0xFFFB; // -5
        let ret = r617fk_4bc660(&mut words);
        assert_eq!(ret, 0xFFFE);
        assert_eq!(words[22], 0xFFFE);

        // Every candidate wins in its turn.
        for idx in [93usize, 89, 97, 81, 73] {
            let mut words = [0u16; 100];
            words[85] = 1;
            words[idx] = 0x7FFF;
            assert_eq!(r617fk_4bc660(&mut words), 0x7FFF);
            assert_eq!(words[22], 0x7FFF);
        }
    }

    #[test]
    fn r617fk_530630_x87_round_nearest_even_resample() {
        assert_eq!(R617FK_546C28_ROUND_CODE[0], 0x50);
        assert_eq!(&R617FK_546C28_ROUND_CODE[13..15], &[0x1F, 0xD9]);
        assert_eq!(r617fk_546c28_round(0.5), 0);
        assert_eq!(r617fk_546c28_round(1.5), 2);
        assert_eq!(r617fk_546c28_round(2.5), 2);
        assert_eq!(r617fk_546c28_round(-0.5), 0);
        assert_eq!(r617fk_546c28_round(-1.5), -2);

        // 4x4 -> 2x2 (scale 2.0): samples (0,0),(2,0),(0,2),(2,2).
        let src: Vec<u8> = (0..16).collect();
        let mut dest = [0u8; 4];
        let mut saw = -1;
        let ret = r617fk_530630(&mut dest, &src, 0, 4, 4, 2, 2, &mut saw);
        assert_eq!(ret, 2);
        assert_eq!(saw, 0);
        assert_eq!(dest, [0, 2, 8, 10]);

        // 3x1 -> 2x1: col positions 0 and 1.5; round-nearest picks 2, not 1.
        let mut dest = [0u8; 2];
        let mut saw = 1;
        let ret = r617fk_530630(&mut dest, &[10, 20, 30], 0, 1, 3, 2, 1, &mut saw);
        assert_eq!(ret, 1);
        assert_eq!(saw, 0);
        assert_eq!(dest, [10, 30]);

        // 0xFF sets the flag (and is still copied). Source base offset 2.
        let src = [0u8, 1, 0xFF, 3, 4, 5, 6, 7];
        let mut dest = [0u8; 4];
        let mut saw = 0;
        let ret = r617fk_530630(&mut dest, &src, 2, 2, 2, 2, 2, &mut saw);
        assert_eq!(ret, 2);
        assert_eq!((dest, saw), ([0xFF, 3, 4, 5], 1));

        // Non-positive destination height returns the initial i (0).
        let mut dest = [0u8; 1];
        let mut saw = 99;
        let ret = r617fk_530630(&mut dest, &src, 0, 2, 2, 2, 0, &mut saw);
        assert_eq!((ret, saw), (0, 0));
    }

    #[test]
    fn r617fk_544ed0_dump_display_state_and_flag_mapping() {
        assert_eq!(R617FK_544ED0_G8C1970, [272u32; 7]);
        assert_eq!(R617FK_544ED0_G8C1974, [192u32; 7]);
        assert_eq!(R617FK_544ED0_G8C1978, [96u32; 7]);
        assert_eq!(R617FK_544ED0_G8C1984, [2u32; 7]);
        assert_eq!(R617FK_544ED0_G8C1968, [0u32; 7]);
        assert_eq!(R617FK_544ED0_G8C196C, [0u32; 7]);
        assert_eq!(R617FK_544ED0_G8C1988, [0u32; 7]);

        // Exact dumped state reproduced by the historical call arguments.
        let mut state = R617fk544ed0State::default();
        let pre = Cell::new(0);
        let ret = r617fk_544ed0(
            &mut state,
            272,
            192,
            96,
            96,
            0,
            1,
            |_| pre.set(pre.get() + 1),
            |_| panic!("a6 != 0 must not query"),
        );
        assert_eq!(ret, 0);
        assert_eq!(pre.get(), 1);
        assert_eq!(
            state,
            R617fk544ed0State {
                d8c1968: 0,
                d8c196c: 0,
                d8c1970: 272,
                d8c1974: 192,
                d8c1978: 96,
                d8c197c: 96,
                d8c1980: 0,
                d8c1984: 2,
                d8c1988: 0,
            }
        );

        for (flags, want_mode) in [
            (0x6000u32, 1u32),
            (0x0300u32, 0u32),
            (0x0100u32, 2u32),
            (0x2000u32, 2u32),
            (0x7000u32, 1u32),
        ] {
            let mut state = R617fk544ed0State::default();
            let seen_size = Cell::new(0u32);
            let ret = r617fk_544ed0(
                &mut state,
                1,
                2,
                3,
                4,
                7,
                0,
                |_| {},
                |info| {
                    seen_size.set(info[0]);
                    info[1] = flags;
                    0
                },
            );
            assert_eq!(seen_size.get(), 364);
            assert_eq!(ret, 0);
            assert_eq!(state.d8c1984, want_mode, "flags {flags:#x}");
            assert_eq!(
                (state.d8c1970, state.d8c1974, state.d8c1978, state.d8c197c),
                (1, 2, 4, 3)
            );
        }

        // Non-zero query result is returned and leaves the default mode 2.
        let mut state = R617fk544ed0State::default();
        let ret = r617fk_544ed0(
            &mut state,
            0,
            0,
            0,
            0,
            7,
            0,
            |_| {},
            |info| {
                info[1] = 0x6000;
                5
            },
        );
        assert_eq!(ret, 5);
        assert_eq!(state.d8c1984, 2);

        // pre_545020 sees the old state before the 8C1968/8C196C zeroing.
        let mut state = R617fk544ed0State {
            d8c1968: 0xAA,
            d8c196c: 0xBB,
            d8c1970: 0,
            d8c1974: 0,
            d8c1978: 0,
            d8c197c: 0,
            d8c1980: 0,
            d8c1984: 9,
            d8c1988: 0,
        };
        r617fk_544ed0(
            &mut state,
            5,
            6,
            7,
            8,
            9,
            1,
            |s| {
                assert_eq!((s.d8c1968, s.d8c196c), (0xAA, 0xBB));
                s.d8c1988 = 0;
            },
            |_| panic!(),
        );
        assert_eq!((state.d8c1968, state.d8c196c), (0, 0));
        assert_eq!(state.d8c1980, 9);
    }

    #[test]
    fn r617fk_55cef0_dump_slot_layout_and_thread_failure_path() {
        assert_eq!(R617FK_55CEF0_G9EDAF0[0], 0x1BC3_0000);
        assert_eq!(R617FK_55CEF0_G9EDAF0[5], 0x1BCB_0000);
        assert_eq!(R617FK_55CEF0_SLOT0_FIRST, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(R617FK_55CEF0_PAIRFINAL_EVENTS, [0xE2C, 0xB4_0D60, 0xE44]);

        // Occupied slot (pairfinal): return the 0x9EDAF0 base, no calls.
        let mut slot = [0u32; 26];
        slot[0] = 1;
        let log = RefCell::new(Vec::<&'static str>::new());
        let ret = r617fk_55cef0(
            0x1BC3_0000,
            0,
            &mut slot,
            || log.borrow_mut().push("lock"),
            || log.borrow_mut().push("timer80"),
            || log.borrow_mut().push("timerc0"),
            || {
                log.borrow_mut().push("event9b0");
                1
            },
            || {
                log.borrow_mut().push("eventac0");
                2
            },
            || {
                log.borrow_mut().push("crit");
                3
            },
            |_, _| {
                log.borrow_mut().push("thread");
                0
            },
            |_| log.borrow_mut().push("kill"),
            |_| log.borrow_mut().push("reset"),
            || {
                log.borrow_mut().push("unlock");
                0
            },
        );
        assert_eq!(ret, 0x1BC3_0000);
        assert!(log.borrow().is_empty());

        // Empty dialog slot: full init writes + return from unlock.
        let mut slot = [0u32; 26];
        slot[6] = 99;
        let log = RefCell::new(Vec::<&'static str>::new());
        let ret = r617fk_55cef0(
            0x1BCB_0000,
            4,
            &mut slot,
            || log.borrow_mut().push("lock"),
            || log.borrow_mut().push("timer80"),
            || log.borrow_mut().push("timerc0"),
            || {
                log.borrow_mut().push("event9b0");
                0xE2C
            },
            || {
                log.borrow_mut().push("eventac0");
                0xE44
            },
            || {
                log.borrow_mut().push("crit");
                0xB4_0D60
            },
            |slot, id| {
                log.borrow_mut().push("thread");
                assert_eq!(id, 4);
                slot[1] = 0xE40;
                slot[3] = 1;
                slot[5] = 0x2748;
                0
            },
            |_| log.borrow_mut().push("kill"),
            |_| log.borrow_mut().push("reset"),
            || {
                log.borrow_mut().push("unlock");
                0x77
            },
        );
        assert_eq!(ret, 0x77);
        assert_eq!(slot[6], 0);
        assert_eq!(slot[21], 0xE2C);
        assert_eq!(slot[22], 0xB4_0D60);
        assert_eq!(slot[23], 0xE44);
        assert_eq!(slot[24], 1);
        assert_eq!(slot[25], 255);
        assert_eq!((slot[1], slot[3], slot[5]), (0xE40, 1, 0x2748));
        assert_eq!(
            *log.borrow(),
            vec!["lock", "timer80", "timerc0", "event9b0", "eventac0", "crit", "thread", "unlock"]
        );

        // Thread creation failure: slot[23] (0x5C) goes to 546B10 then 546AF0.
        let mut slot = [0u32; 26];
        let log = RefCell::new(Vec::<String>::new());
        let ret = r617fk_55cef0(
            0x1000,
            2,
            &mut slot,
            || log.borrow_mut().push("lock".into()),
            || log.borrow_mut().push("timer80".into()),
            || log.borrow_mut().push("timerc0".into()),
            || 11,
            || 22,
            || 33,
            |_, _| 1,
            |h| log.borrow_mut().push(format!("kill:{h}")),
            |h| log.borrow_mut().push(format!("reset:{h}")),
            || {
                log.borrow_mut().push("unlock".into());
                5
            },
        );
        assert_eq!(ret, 5);
        assert_eq!((slot[21], slot[22], slot[23]), (11, 33, 22));
        assert_eq!(
            *log.borrow(),
            vec![
                "lock".to_string(),
                "timer80".to_string(),
                "timerc0".to_string(),
                "kill:22".to_string(),
                "reset:22".to_string(),
                "unlock".to_string(),
            ]
        );
    }
}
