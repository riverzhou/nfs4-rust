//! Round 619 Batch FU -- dump-numeric alignment of 14 functions (79-81 B).
//!
//! Every code byte, direct `call rel32` target and immediate quoted below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! Global/table values quoted in the tests were read through the same kit.
//! No image or perceptual metric is involved.
//!
//! Several decompiled listings are incomplete and the disassembly is the
//! authority here: `sub_4E9DB0` ignores its argument and zero-fills the constant
//! block 0x82159C (480 B); `sub_416100` returns its second argument; `sub_46F190`
//! has dead HRESULT branches that still return 0; `sub_4C66B0` passes the
//! buffer 0x782ED8, the stream in EAX and count=1 to `fwrite_`.

#![allow(dead_code)]

/// Dump order used by every `R619FU_*` per-dump array.
pub const R619FU_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R619FU_NAMES: [&str; 14] = [
    "sub_4E9DB0",
    "sub_5017B0",
    "sub_50FF10",
    "sub_5561E0",
    "sub_416100",
    "sub_453DB0",
    "sub_4C66B0",
    "sub_4F2110",
    "sub_52F7B0",
    "sub_56AB20",
    "sub_574040",
    "sub_46F190",
    "sub_473710",
    "sub_49FDC0",
];

pub const R619FU_EAS: [u32; 14] = [
    0x004E_9DB0,
    0x0050_17B0,
    0x0050_FF10,
    0x0055_61E0,
    0x0041_6100,
    0x0045_3DB0,
    0x004C_66B0,
    0x004F_2110,
    0x0052_F7B0,
    0x0056_AB20,
    0x0057_4040,
    0x0046_F190,
    0x0047_3710,
    0x0049_FDC0,
];

pub const R619FU_SIZES: [u16; 14] = [79, 79, 79, 79, 80, 80, 80, 80, 80, 80, 80, 81, 81, 81];

pub const R619FU_CODE_SHA256: [&str; 14] = [
    "55a5901a49b8ff351c14da641d4e260b92d504c1560281582a85ee28839d72fc",
    "8b3e119b5dce09155f75dd4f97a2282ca633f273e7f38fc475415c6b4fb2ed67",
    "0c384d4e684a6e9cd489321dd5fc11c350aced927283602ceb517f8e2cadd837",
    "03365a10071b47db17f535a45710200028b3fee8c6490a99b1e112be5514ec97",
    "85284672408343ca86f5eff9059a42b1b4bf00a6aded626ddaf191eb8f3abdf0",
    "40d25d39ab8613b4d05ad246fd996ccee490e0aeafa4271a93f6c9a4e6439165",
    "8a8bceb1e30e14bed22496d305c65e60dc142dc1a0919829554b40717cfbd5d7",
    "5e024b19fcedad7b3b6afea85b8cbdf0ddc0cf96431132919eb960285d876069",
    "c936f965719d763203942a6042786ea8352bcdeeb7fa76073acc4783eba72121",
    "09774448fc76bf16774ef5b6e4efddd77cd4d95b76f3608d2cc7a6b0c2c9f209",
    "dad233aa67e7145db6cbf069963857b58405536656a3167ebcb451508c6a7ccf",
    "e4144b0ef7a6ee4226992f89c7114bf51f23d1ca787c8d3d9a3ebb5ab4d2b7db",
    "17ee45211aaf1a7d133028067b7f3188988673e54efd8c997ae6adb5458347a5",
    "d02c1343391a70360c523363ca9ab87f7990e3149401db2f5cfa6b3e0b141cfc",
];

pub const R619FU_CODE_FNV64: [u64; 14] = [
    0x0E67_1E72_C108_7284,
    0xCF51_322E_DD5D_35E6,
    0x0E5D_69B0_D8AE_1F5F,
    0xCD18_2A86_6E0D_C3AC,
    0x38D9_CB5E_298F_488B,
    0x7DC4_637E_CC42_A666,
    0x9F2D_5327_38B7_EE25,
    0x2A22_BD83_12D5_1662,
    0xF4D0_F470_B1E0_C3F1,
    0xC4C0_6773_D1E1_7033,
    0x8CAD_3DE8_082E_C7D9,
    0x95A0_8BA4_052F_60F4,
    0x1094_EA2A_B441_B514,
    0x2145_EDC7_EC82_E70B,
];

pub const R619FU_CODE: [&[u8]; 14] = [
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0x3D, 0x70, 0x15, 0x82, 0x00, 0x00, 0x75, 0x0A, 0xE8, 0xCE,
        0xB6, 0x06, 0x00, 0xA3, 0x70, 0x15, 0x82, 0x00, 0x83, 0x3D, 0x80, 0x65, 0x82, 0x00, 0x00,
        0x75, 0x0A, 0xE8, 0xBB, 0xB6, 0x06, 0x00, 0xA3, 0x80, 0x65, 0x82, 0x00, 0x83, 0x3D, 0x84,
        0x65, 0x82, 0x00, 0x00, 0x75, 0x0A, 0xE8, 0xA8, 0xB6, 0x06, 0x00, 0xA3, 0x84, 0x65, 0x82,
        0x00, 0xBA, 0xE0, 0x01, 0x00, 0x00, 0xB8, 0x9C, 0x15, 0x82, 0x00, 0xE8, 0x90, 0xDE, 0x05,
        0x00, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xD9, 0x80, 0x3C,
        0x04, 0x00, 0x00, 0xD9, 0xE1, 0xD8, 0x1D, 0x68, 0xBD, 0x59, 0x00, 0xDF, 0xE0, 0x9E, 0x76,
        0x1D, 0x8B, 0x45, 0xFC, 0xD9, 0x80, 0x34, 0x04, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xD8, 0xB0,
        0x3C, 0x04, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xD9, 0x98, 0x00, 0x05, 0x00, 0x00, 0xEB, 0x0D,
        0x8B, 0x45, 0xFC, 0xC7, 0x80, 0x00, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x89, 0xD0,
        0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x31, 0xD2, 0x52,
        0x52, 0x89, 0x55, 0xFC, 0x8D, 0x45, 0xFC, 0x50, 0x6A, 0x01, 0x6A, 0x0A, 0x68, 0xEB, 0xE4,
        0x59, 0x00, 0x8B, 0x45, 0xF4, 0x50, 0xFF, 0x15, 0x0C, 0x5F, 0x82, 0x00, 0x83, 0xC4, 0x1C,
        0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x00, 0x75, 0x0A, 0x8B, 0x45, 0xFC, 0xA3, 0x70, 0x2E,
        0x85, 0x00, 0xEB, 0x08, 0x31, 0xDB, 0x89, 0x1D, 0x70, 0x2E, 0x85, 0x00, 0x89, 0xEC, 0x5D,
        0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x83, 0x3D, 0xE4, 0xA9, 0x9E, 0x00, 0x00, 0x75, 0x02, 0x59, 0xC3, 0xB9, 0x01, 0x00,
        0x00, 0x00, 0xA1, 0x80, 0x48, 0x5C, 0x00, 0x89, 0x0D, 0x7C, 0x48, 0x5C, 0x00, 0xE8, 0xDF,
        0x07, 0xFF, 0xFF, 0xB8, 0xD0, 0xA9, 0x9E, 0x00, 0xE8, 0xD5, 0x05, 0xFF, 0xFF, 0x85, 0xC0,
        0x75, 0x0A, 0xA1, 0xD0, 0xA9, 0x9E, 0x00, 0xE8, 0x07, 0x08, 0xFF, 0xFF, 0x53, 0xA1, 0xE4,
        0xA9, 0x9E, 0x00, 0x31, 0xDB, 0xE8, 0xEA, 0xF2, 0xFF, 0xFF, 0x89, 0x1D, 0xE4, 0xA9, 0x9E,
        0x00, 0x5B, 0x59, 0xC3,
    ],
    &[
        0x53, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0xA1, 0x74,
        0xEE, 0x87, 0x00, 0x40, 0x83, 0xF8, 0x0E, 0x7D, 0x1B, 0x8B, 0x55, 0xF0, 0xB8, 0x58, 0x00,
        0x00, 0x00, 0xE8, 0xFB, 0xD2, 0xFF, 0xFF, 0x31, 0xDB, 0xBA, 0x02, 0x00, 0x00, 0x00, 0x31,
        0xC0, 0xE8, 0xFD, 0xD1, 0xFF, 0xFF, 0x8B, 0x45, 0xF0, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8,
        0xFF, 0x45, 0xF8, 0x8B, 0x45, 0xF4, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC,
        0x89, 0xEC, 0x5D, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x31, 0xD2, 0x89, 0x55, 0xF8, 0xEB, 0x03, 0xFF,
        0x45, 0xF8, 0x81, 0x7D, 0xF8, 0x00, 0x01, 0x00, 0x00, 0x7D, 0x31, 0x8B, 0x45, 0xF8, 0xC1,
        0xE0, 0x0F, 0x0D, 0x00, 0x40, 0x80, 0x3F, 0x89, 0x45, 0xFC, 0xD9, 0x45, 0xFC, 0xD9, 0xE8,
        0xDE, 0xF1, 0xD9, 0x5D, 0xFC, 0x8B, 0x45, 0xFC, 0x25, 0xFF, 0xFF, 0x7F, 0x00, 0x0D, 0x00,
        0x00, 0x80, 0x7E, 0x8B, 0x55, 0xF8, 0x89, 0x04, 0x95, 0xA4, 0x0F, 0x68, 0x00, 0xEB, 0xC3,
        0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x83,
        0x7D, 0xF8, 0x00, 0x74, 0x36, 0x8B, 0x55, 0xFC, 0x8B, 0x45, 0xF8, 0x31, 0xDB, 0xE8, 0xC7,
        0x17, 0x08, 0x00, 0x8B, 0x4D, 0xF8, 0x8B, 0x15, 0x7C, 0x47, 0x78, 0x00, 0x8D, 0x04, 0xD5,
        0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0x01, 0xC0, 0x8D, 0x90, 0xA8, 0x18, 0x00, 0x00, 0xBB,
        0x01, 0x00, 0x00, 0x00, 0xB8, 0xD8, 0x2E, 0x78, 0x00, 0xE8, 0x26, 0x6B, 0x08, 0x00, 0x89,
        0xEC, 0x5D, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0xC7, 0x45, 0xFC, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x06,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x3B, 0x05, 0x48, 0x4D, 0x7C, 0x00,
        0x7D, 0x2C, 0x8B, 0x45, 0xFC, 0x66, 0x83, 0x3C, 0x45, 0xFC, 0x64, 0x82, 0x00, 0x02, 0x75,
        0xE1, 0x8B, 0x45, 0xFC, 0x8B, 0x04, 0x85, 0x24, 0x65, 0x82, 0x00, 0xE8, 0xF3, 0x03, 0x00,
        0x00, 0x8B, 0x45, 0xFC, 0x66, 0xC7, 0x04, 0x45, 0xFC, 0x64, 0x82, 0x00, 0x01, 0x00, 0xEB,
        0xC3, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x89, 0x45, 0xEC, 0x89, 0x55, 0xF0, 0x89, 0x5D, 0xF4,
        0x31, 0xD2, 0x89, 0x55, 0xF8, 0x83, 0x3D, 0x24, 0x8B, 0x89, 0x00, 0x00, 0x75, 0x2F, 0x8B,
        0x45, 0xEC, 0xE8, 0xAB, 0x02, 0x00, 0x00, 0xD9, 0x5D, 0xF8, 0x8B, 0x5D, 0xF4, 0x8B, 0x45,
        0xF0, 0x89, 0x45, 0xFC, 0xDB, 0x45, 0xFC, 0xD8, 0x65, 0xF8, 0xE8, 0x3C, 0x74, 0x01, 0x00,
        0xDB, 0x5D, 0xFC, 0x8B, 0x45, 0xEC, 0x8B, 0x55, 0xFC, 0xE8, 0x76, 0xFE, 0xFF, 0xFF, 0xDD,
        0xD8, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x89, 0xC2, 0x8B, 0x48, 0x2C, 0x85, 0xC9, 0x75, 0x29, 0x8B, 0x5A, 0x30,
        0x85, 0xDB, 0x74, 0x0E, 0x89, 0xD8, 0xE8, 0xB6, 0x03, 0x00, 0x00, 0xC7, 0x42, 0x30, 0x00,
        0x00, 0x00, 0x00, 0x81, 0xFA, 0xA8, 0x44, 0x5C, 0x00, 0x74, 0x08, 0x81, 0xFA, 0xE0, 0x44,
        0x5C, 0x00, 0x75, 0x14, 0x5A, 0x59, 0x5B, 0xC3, 0x89, 0xC8, 0xE8, 0x94, 0x03, 0x00, 0x00,
        0xC7, 0x42, 0x2C, 0x00, 0x00, 0x00, 0x00, 0xEB, 0xC7, 0x89, 0xD0, 0xE8, 0xC4, 0xAF, 0xFD,
        0xFF, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x52, 0x83, 0x3D, 0x7C, 0x8E, 0x5C, 0x00, 0x00, 0x75, 0x14, 0x83, 0x3D, 0x50, 0xE3,
        0xA1, 0x00, 0x00, 0x75, 0x2C, 0x6A, 0x00, 0xFF, 0x15, 0xDC, 0x7F, 0x9E, 0x00, 0x5A, 0x59,
        0xC3, 0x56, 0x53, 0x8B, 0x1D, 0x50, 0xE3, 0xA1, 0x00, 0x53, 0x31, 0xF6, 0xFF, 0x15, 0xFC,
        0x7F, 0x9E, 0x00, 0x89, 0x35, 0x50, 0xE3, 0xA1, 0x00, 0x89, 0x35, 0x7C, 0x8E, 0x5C, 0x00,
        0x5B, 0x5E, 0xEB, 0xD4, 0xE8, 0x2B, 0xC8, 0x00, 0x00, 0x6A, 0x00, 0xFF, 0x15, 0xDC, 0x7F,
        0x9E, 0x00, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x83, 0x7D,
        0xF4, 0x00, 0x75, 0x0A, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x59, 0xC3, 0x8B,
        0x4D, 0xF4, 0x83, 0xF9, 0x01, 0x75, 0x07, 0x89, 0xC8, 0x89, 0xEC, 0x5D, 0x59, 0xC3, 0x81,
        0x7D, 0xF4, 0x57, 0x00, 0x07, 0x80, 0x74, 0x15, 0x81, 0x7D, 0xF4, 0x05, 0x00, 0x07, 0x80,
        0x74, 0x0C, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x31,
        0xC0, 0x89, 0xEC, 0x5D, 0x59, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x31, 0xD2, 0x89,
        0x55, 0xFC, 0x8B, 0x45, 0xF4, 0x83, 0xC0, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xF8, 0x8B,
        0x55, 0xFC, 0x89, 0x42, 0x04, 0x8B, 0x45, 0xFC, 0x8B, 0x50, 0x04, 0x66, 0x8B, 0x92, 0xBE,
        0x03, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0x66, 0x89, 0x10, 0x8B, 0x45, 0xFC, 0x8B, 0x50, 0x04,
        0x8B, 0x45, 0xFC, 0x81, 0xC2, 0xC0, 0x03, 0x00, 0x00, 0x89, 0x50, 0x08, 0xB8, 0x01, 0x00,
        0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0xB0, 0x00, 0x00, 0x00, 0x81, 0xED, 0x82,
        0x00, 0x00, 0x00, 0x89, 0x45, 0x7A, 0x8D, 0x4D, 0xD2, 0xBA, 0xDC, 0x4C, 0x7C, 0x00, 0x31,
        0xDB, 0x31, 0xC0, 0xE8, 0x0A, 0x13, 0xFB, 0xFF, 0x89, 0x45, 0x7E, 0x8B, 0x45, 0x7A, 0x89,
        0x45, 0xDE, 0x8D, 0x45, 0xD2, 0xBA, 0x7F, 0x00, 0x00, 0x00, 0xE8, 0x24, 0x15, 0xFB, 0xFF,
        0xB8, 0x15, 0x00, 0x00, 0x00, 0xE8, 0xEA, 0xE2, 0xF8, 0xFF, 0x8D, 0xA5, 0x82, 0x00, 0x00,
        0x00, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
];

/// Direct `call rel32` sites as (offset in body, target VA).
pub const R619FU_DIRECT_CALLS: [&[(u16, u32)]; 14] = [
    &[
        (0x0D, 0x00555490),
        (0x20, 0x00555490),
        (0x33, 0x00555490),
        (0x47, 0x00547C8C),
    ],
    &[],
    &[],
    &[
        (0x1C, 0x005469E0),
        (0x26, 0x005467E0),
        (0x34, 0x00546A20),
        (0x41, 0x00555510),
    ],
    &[(0x20, 0x00413420), (0x2E, 0x00413330)],
    &[],
    &[(0x1C, 0x00547E98), (0x45, 0x0054D220)],
    &[(0x38, 0x004F2540)],
    &[(0x20, 0x0052FA80), (0x37, 0x00546C28), (0x45, 0x0052F670)],
    &[(0x15, 0x0056AEF0), (0x37, 0x0056AEF0), (0x47, 0x00545B30)],
    &[(0x40, 0x005808B0)],
    &[],
    &[],
    &[(0x21, 0x004510F0), (0x37, 0x00451320), (0x41, 0x0042E0F0)],
];

// ===========================================================================
// Shared helpers
// ===========================================================================

pub fn r619fu_fnv64(data: &[u8]) -> u64 {
    let mut h = 0xCBF2_9CE4_8422_2325u64;
    for &b in data {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

/// Decode the `call rel32` target at `off` in a dumped body.
pub fn r619fu_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let end = off.checked_add(5)?;
    if code.get(off..end)?.first() != Some(&0xE8) {
        return None;
    }
    let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
    Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
}

// ===========================================================================
// 0x004E9DB0 -- 79 B: allocate three critical sections, zero-fill 0x82159C.
// ===========================================================================

/// `dword_821570`, `dword_826580`, `dword_826584` per dump: all zero in 7/7
/// captures (this initialiser had not run in any snapshot).
pub const R619FU_4E9DB0_DUMP_CS_SLOTS: [[u32; 3]; 7] = [[0; 3]; 7];

/// First four dwords of the 0x1E0-byte block at 0x82159C: all zero in 7/7 dumps.
pub const R619FU_4E9DB0_DUMP_ZERO_BLOCK: [[u32; 4]; 7] = [[0; 4]; 7];

pub const R619FU_4E9DB0_ZERO_BLOCK: u32 = 0x0082_159C;
pub const R619FU_4E9DB0_ZERO_LEN: u32 = 0x1E0; // 480

/// `sub_4E9DB0` @ 0x004E9DB0 (`eax=this`).
///
/// The argument is never read.  If any of the three critical-section globals
/// is null it is replaced by `sub_555490()`.  Then
/// `sub_547C8C(0x82159C, 0x1E0)` (zero-fill wrapper, EBX=0) is called and its
/// result returned.
pub fn r619fu_4e9db0(
    arg: u32,
    cs_821570: &mut u32,
    cs_826580: &mut u32,
    cs_826584: &mut u32,
    mut alloc_cs: impl FnMut() -> u32,
    mut zero_block: impl FnMut(u32, u32) -> i32,
) -> i32 {
    let _ = arg;
    for slot in [cs_821570, cs_826580, cs_826584] {
        if *slot == 0 {
            *slot = alloc_cs();
        }
    }
    zero_block(R619FU_4E9DB0_ZERO_BLOCK, R619FU_4E9DB0_ZERO_LEN)
}

// ===========================================================================
// 0x005017B0 -- 79 B: ratio of two f32 fields, gated on |den| > 5.0.
// ===========================================================================

/// `flt_59BD68` bits in all 7 dumps: 0x40A00000 = 5.0f.
pub const R619FU_5017B0_THRESHOLD_BITS: [u32; 7] = [0x40A0_0000; 7];
pub const R619FU_5017B0_THRESHOLD: f32 = 5.0;

/// `sub_5017B0` @ 0x005017B0 (`eax=a1, edx=a2`).
///
/// If `|*(f32*)(a1+0x43C)| <= flt_59BD68` (unordered also takes this branch:
/// `fcomp` + `jbe`) store integer 0 at `a1+0x500`; otherwise store
/// `*(f32*)(a1+0x434) / *(f32*)(a1+0x43C)` there.  Returns `a2` unchanged.
pub fn r619fu_5017b0(a1: &mut [u8; 0x504], a2: i32, threshold: f32) -> i32 {
    let num = f32::from_le_bytes(a1[0x434..0x438].try_into().unwrap());
    let den = f32::from_le_bytes(a1[0x43C..0x440].try_into().unwrap());
    let out = r619fu_5017b0_value(num, den, threshold);
    a1[0x500..0x504].copy_from_slice(&out.to_le_bytes());
    a2
}

/// Scalar core of `sub_5017B0`: `!(|den| > threshold)` -> +0.0f, else `num/den`.
pub fn r619fu_5017b0_value(num: f32, den: f32, threshold: f32) -> f32 {
    if !(den.abs() > threshold) {
        0.0
    } else {
        num / den
    }
}

// ===========================================================================
// 0x0050FF10 -- 79 B: query the NPS generic field ranking entry.
// ===========================================================================

/// `dword_825F0C` (NPSGetGenericFieldRanking proc slot) in dump order: 0 in
/// 7/7 dumps (the GetProcAddress slot is installed later by `sub_4F8610`).
pub const R619FU_50FF10_DUMP_PROC_SLOT: [u32; 7] = [0; 7];

/// `dword_852E70` (last successful query value) in dump order: 0 in 7/7 dumps.
pub const R619FU_50FF10_DUMP_RESULT: [u32; 7] = [0; 7];

pub const R619FU_50FF10_PROC_SLOT: u32 = 0x0082_5F0C;
pub const R619FU_50FF10_RESULT: u32 = 0x0085_2E70;
pub const R619FU_50FF10_STRING_ADDR: u32 = 0x0059_E4EB;
/// NUL-terminated C string read from 0x59E4EB in 7/7 dumps.
pub const R619FU_50FF10_STRING: &[u8] = b"NFS High Stakes\0";
pub const R619FU_50FF10_DEFAULT: i32 = 10; // 0x0A
pub const R619FU_50FF10_ONE: i32 = 1;

/// `sub_50FF10` @ 0x0050FF10 (`eax=a1`).
///
/// `result = dword_825F0C(a1, "NFS High Stakes", 10, 1, &v2, 0, 0)`; if
/// `result != 0` `dword_852E70 = 0` and `result` is returned, otherwise
/// `dword_852E70 = v2` and `v2` is returned.
pub fn r619fu_50ff10(
    a1: i32,
    dword_852e70: &mut u32,
    mut query: impl FnMut(i32, &[u8], i32, i32, &mut i32, i32, i32) -> i32,
) -> i32 {
    let mut v2 = 0i32;
    let result = query(
        a1,
        R619FU_50FF10_STRING,
        R619FU_50FF10_DEFAULT,
        R619FU_50FF10_ONE,
        &mut v2,
        0,
        0,
    );
    if result != 0 {
        *dword_852e70 = 0;
        result
    } else {
        *dword_852e70 = v2 as u32;
        v2
    }
}

// ===========================================================================
// 0x005561E0 -- 79 B: tear down the 8-slot list critical section object.
// ===========================================================================

/// `dword_9EA9E4` (crit), `dword_9EA9D0` (list), `dword_5C487C` (flag),
/// `dword_5C4880` (wake) per dump: all zero in 7/7 dumps, so the early
/// `crit == 0` return is the observed path.
pub const R619FU_5561E0_DUMP_STATE: [[u32; 4]; 7] = [[0; 4]; 7];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R619fu5561e0State {
    pub crit: u32, // dword_9EA9E4
    pub list: u32, // dword_9EA9D0
    pub flag: u32, // dword_5C487C
    pub wake: u32, // dword_5C4880
}

/// `sub_5561E0` @ 0x005561E0.
///
/// If `crit == 0` returns immediately.  Otherwise: `flag = 1`;
/// `delay_(wake)`; `if sub_5467E0(&list) == 0 { sub_546A20(list); }`;
/// `sub_555510(crit)`; `crit = 0`.
pub fn r619fu_5561e0(
    state: &mut R619fu5561e0State,
    mut delay: impl FnMut(u32),
    mut check: impl FnMut(u32) -> i32,
    mut destroy: impl FnMut(u32),
    mut release: impl FnMut(u32),
) -> bool {
    if state.crit == 0 {
        return false;
    }
    state.flag = 1;
    delay(state.wake);
    if check(state.list) == 0 {
        destroy(state.list);
    }
    release(state.crit);
    state.crit = 0;
    true
}

// ===========================================================================
// 0x00416100 -- 80 B: one-shot effect when the event counter is below 14.
// ===========================================================================

/// `dword_87EE74` in dump order: 0 in 7/7 dumps.
pub const R619FU_416100_DUMP_COUNTER: [u32; 7] = [0; 7];

/// `sub_416100` @ 0x00416100 (`eax=a1, edx=a2`).
///
/// `if ((dword_87EE74.wrapping_add(1) as i32) < 14) { sub_413420(0x58);
/// sub_413330(0, 2, ecx_leftover, 0); } return a2;`
pub fn r619fu_416100(
    a1: i32,
    a2: i32,
    counter: u32,
    mut call_413420: impl FnMut(i32),
    mut call_413330: impl FnMut(i32, i32, i32),
) -> i32 {
    let _ = a1;
    if (counter.wrapping_add(1) as i32) < 14 {
        call_413420(0x58);
        call_413330(0, 2, 0);
    }
    a2
}

// ===========================================================================
// 0x00453DB0 -- 80 B: build the 256-entry reciprocal table at 0x680FA4.
// ===========================================================================

pub const R619FU_453DB0_COUNT: usize = 256;
pub const R619FU_453DB0_BASE_BITS: u32 = 0x3F80_4000;
pub const R619FU_453DB0_OUT_OR: u32 = 0x7E80_0000;
pub const R619FU_453DB0_MANT_MASK: u32 = 0x007F_FFFF;

/// `dword_680FA4[0..256]` in pairfinal (identical in all 7 dumps): the table
/// produced by `sub_453DB0`.
pub const R619FU_453DB0_DUMP: [u32; 256] = [
    0x7EFF8040, 0x7EFE823D, 0x7EFD8631, 0x7EFC8C16, 0x7EFB93E6, 0x7EFA9D9D, 0x7EF9A934, 0x7EF8B6A6,
    0x7EF7C5EE, 0x7EF6D705, 0x7EF5E9E8, 0x7EF4FE91, 0x7EF414FA, 0x7EF32D1F, 0x7EF246FB, 0x7EF16289,
    0x7EF07FC4, 0x7EEF9EA8, 0x7EEEBF2F, 0x7EEDE156, 0x7EED0518, 0x7EEC2A70, 0x7EEB515A, 0x7EEA79D1,
    0x7EE9A3D2, 0x7EE8CF59, 0x7EE7FC60, 0x7EE72AE4, 0x7EE65AE2, 0x7EE58C54, 0x7EE4BF38, 0x7EE3F389,
    0x7EE32943, 0x7EE26063, 0x7EE198E5, 0x7EE0D2C6, 0x7EE00E01, 0x7EDF4A93, 0x7EDE887A, 0x7EDDC7B0,
    0x7EDD0834, 0x7EDC4A01, 0x7EDB8D14, 0x7EDAD16A, 0x7EDA1700, 0x7ED95DD3, 0x7ED8A5DF, 0x7ED7EF21,
    0x7ED73997, 0x7ED6853D, 0x7ED5D210, 0x7ED5200D, 0x7ED46F32, 0x7ED3BF7C, 0x7ED310E7, 0x7ED26371,
    0x7ED1B717, 0x7ED10BD7, 0x7ED061AE, 0x7ECFB899, 0x7ECF1095, 0x7ECE69A0, 0x7ECDC3B8, 0x7ECD1ED9,
    0x7ECC7B02, 0x7ECBD830, 0x7ECB3660, 0x7ECA9590, 0x7EC9F5BF, 0x7EC956E8, 0x7EC8B90B, 0x7EC81C24,
    0x7EC78032, 0x7EC6E532, 0x7EC64B22, 0x7EC5B201, 0x7EC519CB, 0x7EC4827F, 0x7EC3EC1A, 0x7EC3569B,
    0x7EC2C1FF, 0x7EC22E45, 0x7EC19B6A, 0x7EC1096D, 0x7EC0784B, 0x7EBFE803, 0x7EBF5892, 0x7EBEC9F8,
    0x7EBE3C31, 0x7EBDAF3C, 0x7EBD2318, 0x7EBC97C2, 0x7EBC0D39, 0x7EBB837B, 0x7EBAFA86, 0x7EBA7258,
    0x7EB9EAF0, 0x7EB9644D, 0x7EB8DE6C, 0x7EB8594B, 0x7EB7D4EA, 0x7EB75147, 0x7EB6CE5F, 0x7EB64C32,
    0x7EB5CABE, 0x7EB54A01, 0x7EB4C9FA, 0x7EB44AA7, 0x7EB3CC07, 0x7EB34E19, 0x7EB2D0DA, 0x7EB2544A,
    0x7EB1D867, 0x7EB15D2F, 0x7EB0E2A2, 0x7EB068BE, 0x7EAFEF82, 0x7EAF76EB, 0x7EAEFEFA, 0x7EAE87AB,
    0x7EAE1100, 0x7EAD9AF5, 0x7EAD258A, 0x7EACB0BD, 0x7EAC3C8D, 0x7EABC8FA, 0x7EAB5601, 0x7EAAE3A1,
    0x7EAA71DA, 0x7EAA00AA, 0x7EA99010, 0x7EA9200B, 0x7EA8B099, 0x7EA841BA, 0x7EA7D36C, 0x7EA765AE,
    0x7EA6F880, 0x7EA68BDF, 0x7EA61FCC, 0x7EA5B445, 0x7EA54948, 0x7EA4DED5, 0x7EA474EB, 0x7EA40B89,
    0x7EA3A2AD, 0x7EA33A57, 0x7EA2D286, 0x7EA26B39, 0x7EA2046E, 0x7EA19E25, 0x7EA1385D, 0x7EA0D315,
    0x7EA06E4C, 0x7EA00A01, 0x7E9FA633, 0x7E9F42E1, 0x7E9EE00A, 0x7E9E7DAE, 0x7E9E1BCB, 0x7E9DBA61,
    0x7E9D596E, 0x7E9CF8F3, 0x7E9C98ED, 0x7E9C395D, 0x7E9BDA41, 0x7E9B7B99, 0x7E9B1D63, 0x7E9ABF9F,
    0x7E9A624D, 0x7E9A056A, 0x7E99A8F7, 0x7E994CF3, 0x7E98F15D, 0x7E989634, 0x7E983B77, 0x7E97E126,
    0x7E978740, 0x7E972DC4, 0x7E96D4B2, 0x7E967C08, 0x7E9623C7, 0x7E95CBEC, 0x7E957478, 0x7E951D6A,
    0x7E94C6C2, 0x7E94707D, 0x7E941A9D, 0x7E93C51F, 0x7E937005, 0x7E931B4C, 0x7E92C6F4, 0x7E9272FC,
    0x7E921F65, 0x7E91CC2C, 0x7E917953, 0x7E9126D7, 0x7E90D4B8, 0x7E9082F7, 0x7E903191, 0x7E8FE087,
    0x7E8F8FD8, 0x7E8F3F83, 0x7E8EEF87, 0x7E8E9FE5, 0x7E8E509C, 0x7E8E01AA, 0x7E8DB310, 0x7E8D64CC,
    0x7E8D16DF, 0x7E8CC948, 0x7E8C7C05, 0x7E8C2F18, 0x7E8BE27E, 0x7E8B9638, 0x7E8B4A45, 0x7E8AFEA5,
    0x7E8AB356, 0x7E8A6859, 0x7E8A1DAC, 0x7E89D350, 0x7E898944, 0x7E893F88, 0x7E88F61A, 0x7E88ACFB,
    0x7E88642A, 0x7E881BA6, 0x7E87D36F, 0x7E878B84, 0x7E8743E6, 0x7E86FC93, 0x7E86B58B, 0x7E866ECD,
    0x7E86285A, 0x7E85E231, 0x7E859C50, 0x7E8556B9, 0x7E85116A, 0x7E84CC63, 0x7E8487A3, 0x7E84432A,
    0x7E83FEF8, 0x7E83BB0C, 0x7E837766, 0x7E833405, 0x7E82F0E9, 0x7E82AE12, 0x7E826B7F, 0x7E82292F,
    0x7E81E723, 0x7E81A559, 0x7E8163D3, 0x7E81228E, 0x7E80E18B, 0x7E80A0C9, 0x7E806048, 0x7E802008,
];

/// `sub_453DB0` @ 0x00453DB0.
///
/// For `i in 0..256`: `x = f32::from_bits((i << 15) | 0x3F804000)`;
/// `result = (bits(1.0f32 / x) & 0x7FFFFF) | 0x7E800000`; `out[i] = result`.
/// Returns the last `result`.
pub fn r619fu_453db0(out: &mut [u32; R619FU_453DB0_COUNT]) -> u32 {
    let mut result = 0u32;
    for (i, slot) in out.iter_mut().enumerate() {
        let x = f32::from_bits(((i as u32) << 15) | R619FU_453DB0_BASE_BITS);
        let v = 1.0f32 / x;
        result = (v.to_bits() & R619FU_453DB0_MANT_MASK) | R619FU_453DB0_OUT_OR;
        *slot = result;
    }
    result
}

// ===========================================================================
// 0x004C66B0 -- 80 B: seek + fwrite the replay header from 0x782ED8.
// ===========================================================================

/// `dword_78477C` in dump order: 0 in 7/7 dumps, so the written size is 6312.
pub const R619FU_4C66B0_DUMP_MULT: [u32; 7] = [0; 7];

/// First four dwords of the source buffer 0x782ED8 per dump: zero in 7/7 dumps.
pub const R619FU_4C66B0_DUMP_BUF_HEAD: [[u32; 4]; 7] = [[0; 4]; 7];

pub const R619FU_4C66B0_BUF: u32 = 0x0078_2ED8;
pub const R619FU_4C66B0_BASE_SIZE: i32 = 0x18A8; // 6312
pub const R619FU_4C66B0_STRIDE: i32 = 18;

/// `sub_4C66B0` @ 0x004C66B0 (`eax=stream, edx=offset, ecx=stream2`).
///
/// If `a1 == 0` return `a1`.  Otherwise `fseek_(offset=a2, origin=0,
/// stream=a3)` then `fwrite_(buf=0x782ED8, size=18*dword_78477C + 6312,
/// stream=a1, count=1)` and return its result.
pub fn r619fu_4c66b0(
    a1: u32,
    a2: i32,
    a3: u32,
    mult: i32,
    mut seek: impl FnMut(u32, i32, u32),
    mut write: impl FnMut(u32, i32, u32, u32) -> i32,
) -> i32 {
    if a1 == 0 {
        return a1 as i32;
    }
    seek(a3, a2, 0);
    let size = 18i32
        .wrapping_mul(mult)
        .wrapping_add(R619FU_4C66B0_BASE_SIZE);
    write(R619FU_4C66B0_BUF, size, a1, 1)
}

// ===========================================================================
// 0x004F2110 -- 80 B: mark every slot whose state word is 2 as state 1.
// ===========================================================================

/// `dword_7C4D48` in dump order: 1 in 7/7 dumps (loop `i=1; i<1` never runs).
pub const R619FU_4F2110_DUMP_COUNT: [u32; 7] = [1; 7];

/// First 16 u16 of `word_8264FC` in 7/7 dumps (word 8 = 1, all others 0).
pub const R619FU_4F2110_DUMP_WORDS: [u16; 16] = [0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0];

/// `dword_826524[0..8]` in 7/7 dumps: all zero.
pub const R619FU_4F2110_DUMP_PTRS: [u32; 8] = [0; 8];

/// `sub_4F2110` @ 0x004F2110.
///
/// `i = 1`; while `i < count`: if `words[i] == 2` then
/// `sub_4F2540(ptrs[i])` and `words[i] = 1`; `i += 1`.  Returns the final `i`
/// (1 when the loop body never executes).
pub fn r619fu_4f2110(
    count: i32,
    words: &mut [u16],
    ptrs: &[u32],
    mut on_two: impl FnMut(u32),
) -> i32 {
    let mut i = 1i32;
    loop {
        let result = i;
        if i >= count {
            return result;
        }
        let idx = i as usize;
        if words[idx] == 2 {
            on_two(ptrs[idx]);
            words[idx] = 1;
        }
        i += 1;
    }
}

// ===========================================================================
// 0x0052F7B0 -- 80 B: gate + trunc(a2 - sub_52FA80(a1)) -> sub_52F670.
// ===========================================================================

/// `dword_898B24` in dump order: 0 in 7/7 dumps, so the call path is active.
pub const R619FU_52F7B0_DUMP_GATE: [u32; 7] = [0; 7];

/// `sub_52F7B0` @ 0x0052F7B0 (`eax=a1, edx=a2, ebx=a3`).
///
/// Only when `dword_898B24 == 0`: `v = sub_52FA80(a1)` (f32);
/// `d = trunc_toward_zero((f64)a2 - (f64)v)` (x87 `fild`/`fsub` + `_CHP`
/// 0x546C28 = CW RC=trunc + `frndint`, then `fistp`);
/// `sub_52F670(a1, d, a3)`.  Returns `Some(d)` if dispatched.
pub fn r619fu_52f7b0(
    gate: u32,
    a1: u32,
    a2: i32,
    a3: i32,
    mut probe: impl FnMut(u32) -> f32,
    mut dispatch: impl FnMut(u32, i32, i32) -> f32,
) -> Option<i32> {
    if gate != 0 {
        return None;
    }
    let v = probe(a1) as f64;
    let d = (a2 as f64 - v) as i32; // Rust `as i32` truncates toward zero
    dispatch(a1, d, a3);
    Some(d)
}

// ===========================================================================
// 0x0056AB20 -- 80 B: release the two owned fields, then the object itself.
// ===========================================================================

/// Dump values of `+0x2C` and `+0x30` for the two static objects 0x5C44A8 and
/// 0x5C44E0, in the order [A8.f2c, A8.f30, E0.f2c, E0.f30].  Both static
/// objects hold the same two non-zero pointers in each dump.
pub const R619FU_56AB20_DUMP_STATIC_FIELDS: [[u32; 4]; 7] = [
    [0x052E_00A8, 0x052E_0830, 0x052E_00A8, 0x052E_0830],
    [0x0295_00A8, 0x0295_0830, 0x0295_00A8, 0x0295_0830],
    [0x02A0_00A8, 0x02A0_0830, 0x02A0_00A8, 0x02A0_0830],
    [0x0297_00A8, 0x0297_0830, 0x0297_00A8, 0x0297_0830],
    [0x0295_00A8, 0x0295_0830, 0x0295_00A8, 0x0295_0830],
    [0x0295_00A8, 0x0295_0830, 0x0295_00A8, 0x0295_0830],
    [0x028D_00A8, 0x028D_0830, 0x028D_00A8, 0x028D_0830],
];

/// First dword of both static objects in 7/7 dumps (0x57494E44 = "DNIW" LE).
pub const R619FU_56AB20_DUMP_STATIC_FIRST: [u32; 7] = [0x5749_4E44; 7];

pub const R619FU_56AB20_STATIC_A: u32 = 0x005C_44A8;
pub const R619FU_56AB20_STATIC_B: u32 = 0x005C_44E0;

/// `sub_56AB20` @ 0x0056AB20 (`eax=object`).
///
/// If `object[0x2C] != 0`: `sub_56AEF0(object[0x2C]); object[0x2C] = 0`.
/// If `object[0x30] != 0`: `sub_56AEF0(object[0x30]); object[0x30] = 0`.
/// For any object other than the two statics 0x5C44A8 / 0x5C44E0 it then
/// returns `sub_545B30(object)`.  Returns the last callee's EAX otherwise.
pub fn r619fu_56ab20(
    object: u32,
    f2c: &mut u32,
    f30: &mut u32,
    mut free: impl FnMut(u32) -> u32,
    mut release: impl FnMut(u32) -> u32,
) -> u32 {
    let mut eax = object;
    if *f2c != 0 {
        eax = free(*f2c);
        *f2c = 0;
    }
    if *f30 != 0 {
        eax = free(*f30);
        *f30 = 0;
    }
    if object != R619FU_56AB20_STATIC_A && object != R619FU_56AB20_STATIC_B {
        return release(object);
    }
    eax
}

// ===========================================================================
// 0x00574040 -- 80 B: release the THRASH window when the flags say so.
// ===========================================================================

/// `dword_5C8E7C` in dump order: 0 in 7/7 dumps.
pub const R619FU_574040_DUMP_GATE: [u32; 7] = [0; 7];
/// `dword_A1E350` in dump order: 0 in 7/7 dumps.
pub const R619FU_574040_DUMP_HANDLE: [u32; 7] = [0; 7];

/// Proc slots per dump, in order [0x9E7FDC (_THRASH_window@4),
/// 0x9E7FFC (_THRASH_unlockwindow@4)].
pub const R619FU_574040_DUMP_PROCS: [[u32; 2]; 7] = [
    [0x7129_1CB0, 0x7129_1C40],
    [0x734E_2420, 0x734E_23B0],
    [0x734E_2420, 0x734E_23B0],
    [0x734E_2420, 0x734E_23B0],
    [0x734E_2420, 0x734E_23B0],
    [0x7320_1A20, 0x7320_19B0],
    [0x7320_1A20, 0x7320_19B0],
];

/// Names at 0x5AA75C / 0x5AA744 in the dump string table.
pub const R619FU_574040_PROC_NAMES: [&[u8]; 2] = [b"_THRASH_window@4", b"_THRASH_unlockwindow@4"];
pub const R619FU_574040_PROC_NAME_EAS: [u32; 2] = [0x005A_A75C, 0x005A_A744];

/// `sub_574040` @ 0x00574040.
///
/// If `gate != 0`: `_THRASH_unlockwindow@4(handle)`; `handle = 0`; `gate = 0`.
/// Else if `handle != 0`: `sub_5808B0()`.  Always then returns
/// `_THRASH_window@4(0)`.
pub fn r619fu_574040(
    gate: &mut u32,
    handle: &mut u32,
    mut unlock_window: impl FnMut(u32),
    mut window: impl FnMut(i32) -> i32,
    mut sub_5808b0: impl FnMut(),
) -> i32 {
    if *gate != 0 {
        unlock_window(*handle);
        *handle = 0;
        *gate = 0;
    } else if *handle != 0 {
        sub_5808b0();
    }
    window(0)
}

// ===========================================================================
// 0x0046F190 -- 81 B: HRESULT / status predicate (0 or 1 only).
// ===========================================================================

/// `sub_46F190` @ 0x0046F190 (`eax=a1, edx=a2`).
///
/// Returns 1 iff `a1 == 0 || a1 == 1`.  The disassembly also compares a1
/// against 0x80070057 / 0x80070005, but both paths still fall through to
/// `xor eax, eax`; the dead `inc [ebp-4]` on a2 copy is not observable.
pub fn r619fu_46f190(a1: i32) -> i32 {
    if a1 == 0 || a1 == 1 {
        1
    } else {
        0
    }
}

// ===========================================================================
// 0x00473710 -- 81 B: copy a source header word + pointer into a record.
// ===========================================================================

/// `sub_473710` @ 0x00473710 (`eax=a1, edx=a2`).
///
/// `*(u32*)(a1+8) = a2`; `*(u16*)(a1+4) = *(u16*)(a2+0x3BE)`;
/// `*(u32*)(a1+12) = a2 + 0x3C0`; returns 1.  `src_word_958` is the value
/// read from `*(u16*)(a2+0x3BE)` (958 = 0x3BE, 960 = 0x3C0).
pub fn r619fu_473710(a1: &mut [u8; 16], a2: u32, src_word_958: u16) -> i32 {
    a1[4..6].copy_from_slice(&src_word_958.to_le_bytes());
    a1[8..12].copy_from_slice(&a2.to_le_bytes());
    a1[12..16].copy_from_slice(&a2.wrapping_add(0x3C0).to_le_bytes());
    1
}

// ===========================================================================
// 0x0049FDC0 -- 81 B: look up key 0x7C4CDC, set descriptor word 3, apply 0x7F.
// ===========================================================================

/// `dword_7C4CDC[0..8]` in 7/7 dumps: [0, 1, 0, 0, 2, 0, 0, 0].
pub const R619FU_49FDC0_DUMP_KEY: [[u32; 8]; 7] = [[0, 1, 0, 0, 2, 0, 0, 0]; 7];

pub const R619FU_49FDC0_KEY: u32 = 0x007C_4CDC;
pub const R619FU_49FDC0_DWORDS: usize = 42; // 168-byte stack descriptor
pub const R619FU_49FDC0_ARG_SLOT: usize = 3; // v5[3] at ebp-0x22
pub const R619FU_49FDC0_APPLY_ID: i32 = 0x7F; // edx before sub_451320
pub const R619FU_49FDC0_EVENT: i32 = 21; // eax before sub_42E0F0

/// `sub_49FDC0` @ 0x0049FDC0 (`eax=a1`).
///
/// `v7 = sub_4510F0(nullptr, &dword_7C4CDC, v5, 0)` (fills 42-dword buffer);
/// `v5[3] = a1`; `sub_451320(v5, 0x7F)`; `return sub_42E0F0(21, 0x7F, ...)`.
pub fn r619fu_49fdc0(
    a1: u32,
    mut collect: impl FnMut(&mut [u32; R619FU_49FDC0_DWORDS]) -> i32,
    mut apply: impl FnMut(&mut [u32; R619FU_49FDC0_DWORDS], i32) -> i32,
    mut emit: impl FnMut(i32, i32) -> i32,
) -> i32 {
    let mut v5 = [0u32; R619FU_49FDC0_DWORDS];
    let _v7 = collect(&mut v5);
    v5[R619FU_49FDC0_ARG_SLOT] = a1;
    let _ = apply(&mut v5, R619FU_49FDC0_APPLY_ID);
    emit(R619FU_49FDC0_EVENT, R619FU_49FDC0_APPLY_ID)
}

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;

    fn r619fu_anchor(code: &[u8], off: usize, pat: &[u8]) {
        assert_eq!(&code[off..off + pat.len()], pat, "anchor at {:#x}", off);
    }

    #[test]
    fn r619fu_dump_code_table_matches_7_of_7_shapes() {
        assert_eq!(R619FU_NAMES.len(), 14);
        assert_eq!(R619FU_EAS.len(), 14);
        assert_eq!(R619FU_SIZES.len(), 14);
        assert_eq!(R619FU_CODE_SHA256.len(), 14);
        assert_eq!(R619FU_CODE_FNV64.len(), 14);
        assert_eq!(R619FU_CODE.len(), 14);
        assert_eq!(R619FU_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R619FU_CODE[i].len(),
                R619FU_SIZES[i] as usize,
                "{}",
                R619FU_NAMES[i]
            );
            assert_eq!(
                r619fu_fnv64(R619FU_CODE[i]),
                R619FU_CODE_FNV64[i],
                "{}",
                R619FU_NAMES[i]
            );
            assert_eq!(R619FU_CODE_SHA256[i].len(), 64);
            for &(off, target) in R619FU_DIRECT_CALLS[i] {
                assert_eq!(
                    r619fu_call_target(R619FU_CODE[i], R619FU_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R619FU_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 23);
        assert_eq!(R619FU_SIZES.iter().map(|&s| s as u32).sum::<u32>(), 1119);
        assert_eq!(R619FU_EAS[0], 0x004E_9DB0);
        assert_eq!(R619FU_SIZES[0], 79);
        assert_eq!(R619FU_EAS[13], 0x0049_FDC0);
        assert_eq!(R619FU_SIZES[13], 81);
        assert_eq!(R619FU_DUMPS.len(), 7);
    }

    #[test]
    fn r619fu_4e9db0_dump_null_cs_slots_and_zero_block() {
        r619fu_anchor(
            R619FU_CODE[0],
            0x04,
            &[0x83, 0x3D, 0x70, 0x15, 0x82, 0x00, 0x00],
        );
        r619fu_anchor(
            R619FU_CODE[0],
            0x17,
            &[0x83, 0x3D, 0x80, 0x65, 0x82, 0x00, 0x00],
        );
        r619fu_anchor(
            R619FU_CODE[0],
            0x2A,
            &[0x83, 0x3D, 0x84, 0x65, 0x82, 0x00, 0x00],
        );
        r619fu_anchor(R619FU_CODE[0], 0x3D, &[0xBA, 0xE0, 0x01, 0x00, 0x00]);
        r619fu_anchor(R619FU_CODE[0], 0x42, &[0xB8, 0x9C, 0x15, 0x82, 0x00]);
        assert_eq!(R619FU_4E9DB0_DUMP_CS_SLOTS, [[0u32; 3]; 7]);
        assert_eq!(R619FU_4E9DB0_DUMP_ZERO_BLOCK, [[0u32; 4]; 7]);
        assert_eq!(R619FU_4E9DB0_ZERO_BLOCK, 0x0082_159C);
        assert_eq!(R619FU_4E9DB0_ZERO_LEN, 480);

        let mut a = 0u32;
        let mut b = 0u32;
        let mut c = 0u32;
        let mut allocs = 0u32;
        let mut zero_arg = None;
        let ret = r619fu_4e9db0(
            0xDEAD_BEEF,
            &mut a,
            &mut b,
            &mut c,
            || {
                allocs += 1;
                0x1000 + allocs * 0x10
            },
            |addr, len| {
                zero_arg = Some((addr, len));
                0x77
            },
        );
        assert_eq!((a, b, c), (0x1010, 0x1020, 0x1030));
        assert_eq!(allocs, 3);
        assert_eq!(zero_arg, Some((0x0082_159C, 0x1E0)));
        assert_eq!(ret, 0x77);

        // already initialised: no allocation, still zero-fills the same block
        let mut allocs2 = 0u32;
        let mut zero_arg2 = None;
        let ret2 = r619fu_4e9db0(
            0,
            &mut a,
            &mut b,
            &mut c,
            || {
                allocs2 += 1;
                0
            },
            |addr, len| {
                zero_arg2 = Some((addr, len));
                5
            },
        );
        assert_eq!(allocs2, 0);
        assert_eq!((a, b, c), (0x1010, 0x1020, 0x1030));
        assert_eq!(zero_arg2, Some((0x0082_159C, 0x1E0)));
        assert_eq!(ret2, 5);

        // eax is ignored: a different argument still targets 0x82159C / 0x1E0
        let mut d = 0u32;
        let mut e = 0u32;
        let mut f = 0u32;
        let mut seen = Vec::new();
        let _ = r619fu_4e9db0(
            0,
            &mut d,
            &mut e,
            &mut f,
            || 9,
            |addr, len| {
                seen.push((addr, len));
                0
            },
        );
        assert_eq!((d, e, f), (9, 9, 9));
        assert_eq!(seen, vec![(0x0082_159C, 0x1E0)]);
    }

    #[test]
    fn r619fu_5017b0_dump_threshold_5_and_field_ratio() {
        r619fu_anchor(R619FU_CODE[1], 0x0C, &[0xD9, 0x80, 0x3C, 0x04, 0x00, 0x00]);
        r619fu_anchor(R619FU_CODE[1], 0x12, &[0xD9, 0xE1]);
        r619fu_anchor(R619FU_CODE[1], 0x14, &[0xD8, 0x1D, 0x68, 0xBD, 0x59, 0x00]);
        r619fu_anchor(R619FU_CODE[1], 0x22, &[0xD9, 0x80, 0x34, 0x04, 0x00, 0x00]);
        r619fu_anchor(R619FU_CODE[1], 0x2B, &[0xD8, 0xB0, 0x3C, 0x04, 0x00, 0x00]);
        r619fu_anchor(R619FU_CODE[1], 0x34, &[0xD9, 0x98, 0x00, 0x05, 0x00, 0x00]);
        r619fu_anchor(
            R619FU_CODE[1],
            0x3F,
            &[0xC7, 0x80, 0x00, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        );
        assert_eq!(R619FU_5017B0_THRESHOLD_BITS, [0x40A0_0000; 7]);
        assert_eq!(f32::from_bits(0x40A0_0000), 5.0);
        assert_eq!(R619FU_5017B0_THRESHOLD, 5.0);

        let mut rec = [0u8; 0x504];
        rec[0x434..0x438].copy_from_slice(&12.0f32.to_le_bytes());
        rec[0x43C..0x440].copy_from_slice(&6.0f32.to_le_bytes());
        let ret = r619fu_5017b0(&mut rec, 0x1234_5678, R619FU_5017B0_THRESHOLD);
        assert_eq!(ret, 0x1234_5678);
        assert_eq!(
            f32::from_le_bytes(rec[0x500..0x504].try_into().unwrap()),
            2.0
        );

        // |den| == threshold (and NaN) take the zero branch, not the ratio
        assert_eq!(r619fu_5017b0_value(12.0, 5.0, 5.0).to_bits(), 0);
        assert_eq!(r619fu_5017b0_value(12.0, -5.0, 5.0).to_bits(), 0);
        assert_eq!(r619fu_5017b0_value(12.0, 4.999, 5.0).to_bits(), 0);
        assert_eq!(r619fu_5017b0_value(12.0, f32::NAN, 5.0).to_bits(), 0);
        assert_eq!(
            r619fu_5017b0_value(12.0, -6.0, 5.0).to_bits(),
            (-2.0f32).to_bits()
        );
        assert_eq!(r619fu_5017b0_value(1.0, 3.0, 2.0).to_bits(), 0x3EAA_AAAB);
        // num/den path stores f32 and returns a2 unchanged
        let mut rec2 = [0u8; 0x504];
        rec2[0x434..0x438].copy_from_slice(&1.0f32.to_le_bytes());
        rec2[0x43C..0x440].copy_from_slice(&3.0f32.to_le_bytes());
        assert_eq!(r619fu_5017b0(&mut rec2, -7, 2.0), -7);
        assert_eq!(&rec2[0x500..0x504], &0x3EAA_AAABu32.to_le_bytes());
    }

    #[test]
    fn r619fu_50ff10_dump_generic_ranking_call_and_result_slot() {
        r619fu_anchor(R619FU_CODE[2], 0x24, &[0xFF, 0x15, 0x0C, 0x5F, 0x82, 0x00]);
        r619fu_anchor(R619FU_CODE[2], 0x16, &[0x50]);
        r619fu_anchor(R619FU_CODE[2], 0x17, &[0x6A, 0x01]);
        r619fu_anchor(R619FU_CODE[2], 0x19, &[0x6A, 0x0A]);
        r619fu_anchor(R619FU_CODE[2], 0x1B, &[0x68, 0xEB, 0xE4, 0x59, 0x00]);
        r619fu_anchor(R619FU_CODE[2], 0x36, &[0x8B, 0x45, 0xFC]);
        r619fu_anchor(R619FU_CODE[2], 0x39, &[0xA3, 0x70, 0x2E, 0x85, 0x00]);
        r619fu_anchor(R619FU_CODE[2], 0x42, &[0x89, 0x1D, 0x70, 0x2E, 0x85, 0x00]);
        assert_eq!(R619FU_50FF10_STRING, b"NFS High Stakes\0");
        assert_eq!(R619FU_50FF10_STRING.len(), 16);
        assert_eq!(R619FU_50FF10_STRING_ADDR, 0x0059_E4EB);
        assert_eq!(R619FU_50FF10_PROC_SLOT, 0x0082_5F0C);
        assert_eq!(R619FU_50FF10_RESULT, 0x0085_2E70);
        assert_eq!(R619FU_50FF10_DEFAULT, 10);
        assert_eq!(R619FU_50FF10_DUMP_PROC_SLOT, [0u32; 7]);
        assert_eq!(R619FU_50FF10_DUMP_RESULT, [0u32; 7]);

        let mut got = Vec::new();
        let mut out = 0u32;
        let ret = r619fu_50ff10(0x1234, &mut out, |a1, name, a3, a4, v2, a6, a7| {
            got.push((a1, name.to_vec(), a3, a4, a6, a7));
            *v2 = 0x77;
            0
        });
        assert_eq!(ret, 0x77);
        assert_eq!(out, 0x77);
        assert_eq!(
            got,
            vec![(0x1234, b"NFS High Stakes\0".to_vec(), 10, 1, 0, 0)]
        );

        let mut out2 = 0x99u32;
        let ret2 = r619fu_50ff10(7, &mut out2, |_, _, _, _, v2, _, _| {
            *v2 = 0x55;
            -3
        });
        assert_eq!(ret2, -3);
        assert_eq!(out2, 0);
    }

    #[test]
    fn r619fu_5561e0_dump_inactive_state_and_teardown_sequence() {
        r619fu_anchor(
            R619FU_CODE[3],
            0x01,
            &[0x83, 0x3D, 0xE4, 0xA9, 0x9E, 0x00, 0x00],
        );
        r619fu_anchor(R619FU_CODE[3], 0x0C, &[0xB9, 0x01, 0x00, 0x00, 0x00]);
        r619fu_anchor(R619FU_CODE[3], 0x11, &[0xA1, 0x80, 0x48, 0x5C, 0x00]);
        r619fu_anchor(R619FU_CODE[3], 0x16, &[0x89, 0x0D, 0x7C, 0x48, 0x5C, 0x00]);
        r619fu_anchor(R619FU_CODE[3], 0x21, &[0xB8, 0xD0, 0xA9, 0x9E, 0x00]);
        r619fu_anchor(R619FU_CODE[3], 0x3A, &[0xA1, 0xE4, 0xA9, 0x9E, 0x00]);
        r619fu_anchor(R619FU_CODE[3], 0x46, &[0x89, 0x1D, 0xE4, 0xA9, 0x9E, 0x00]);
        assert_eq!(R619FU_5561E0_DUMP_STATE, [[0u32; 4]; 7]);

        // dump state: crit == 0 -> immediate return, nothing touched
        let mut st = R619fu5561e0State::default();
        let events = std::cell::RefCell::new(Vec::<(&'static str, u32)>::new());
        let ran = r619fu_5561e0(
            &mut st,
            |w| events.borrow_mut().push(("delay", w)),
            |l| {
                events.borrow_mut().push(("check", l));
                1
            },
            |l| events.borrow_mut().push(("destroy", l)),
            |c| events.borrow_mut().push(("release", c)),
        );
        assert!(!ran);
        assert!(events.borrow().is_empty());
        assert_eq!(st, R619fu5561e0State::default());

        // active, check != 0: no destroy
        let mut st = R619fu5561e0State {
            crit: 0x1111,
            list: 0x2222,
            flag: 0,
            wake: 0x3333,
        };
        let events = std::cell::RefCell::new(Vec::<(&'static str, u32)>::new());
        let ran = r619fu_5561e0(
            &mut st,
            |w| events.borrow_mut().push(("delay", w)),
            |l| {
                events.borrow_mut().push(("check", l));
                1
            },
            |l| events.borrow_mut().push(("destroy", l)),
            |c| events.borrow_mut().push(("release", c)),
        );
        assert!(ran);
        assert_eq!(st.flag, 1);
        assert_eq!(st.crit, 0);
        assert_eq!(
            *events.borrow(),
            vec![("delay", 0x3333), ("check", 0x2222), ("release", 0x1111)]
        );

        // active, check == 0: destroy(list) before release(crit)
        let mut st = R619fu5561e0State {
            crit: 0x4444,
            list: 0x5555,
            flag: 0,
            wake: 0x6666,
        };
        let events = std::cell::RefCell::new(Vec::<(&'static str, u32)>::new());
        let ran = r619fu_5561e0(
            &mut st,
            |w| events.borrow_mut().push(("delay", w)),
            |l| {
                events.borrow_mut().push(("check", l));
                0
            },
            |l| events.borrow_mut().push(("destroy", l)),
            |c| events.borrow_mut().push(("release", c)),
        );
        assert!(ran);
        assert_eq!(
            *events.borrow(),
            vec![
                ("delay", 0x6666),
                ("check", 0x5555),
                ("destroy", 0x5555),
                ("release", 0x4444)
            ]
        );
        assert_eq!(st.crit, 0);
    }

    #[test]
    fn r619fu_416100_dump_counter_zero_triggers_two_calls_and_returns_a2() {
        r619fu_anchor(R619FU_CODE[4], 0x0D, &[0xA1, 0x74, 0xEE, 0x87, 0x00]);
        r619fu_anchor(R619FU_CODE[4], 0x12, &[0x40]);
        r619fu_anchor(R619FU_CODE[4], 0x13, &[0x83, 0xF8, 0x0E]);
        r619fu_anchor(R619FU_CODE[4], 0x16, &[0x7D, 0x1B]);
        r619fu_anchor(R619FU_CODE[4], 0x1B, &[0xB8, 0x58, 0x00, 0x00, 0x00]);
        r619fu_anchor(R619FU_CODE[4], 0x25, &[0x31, 0xDB]);
        r619fu_anchor(R619FU_CODE[4], 0x27, &[0xBA, 0x02, 0x00, 0x00, 0x00]);
        r619fu_anchor(R619FU_CODE[4], 0x2C, &[0x31, 0xC0]);
        r619fu_anchor(R619FU_CODE[4], 0x3F, &[0x8B, 0x45, 0xF4]);
        assert_eq!(R619FU_416100_DUMP_COUNTER, [0u32; 7]);

        let mut c420 = Vec::new();
        let mut c330 = Vec::new();
        let ret = r619fu_416100(
            0x1111,
            0x2222,
            0,
            |x| c420.push(x),
            |a, b, c| c330.push((a, b, c)),
        );
        assert_eq!(ret, 0x2222);
        assert_eq!(c420, vec![0x58]);
        assert_eq!(c330, vec![(0, 2, 0)]);

        // signed boundary: counter+1 < 14
        for &(counter, fires) in &[
            (0u32, true),
            (12u32, true),
            (13u32, false),
            (14u32, false),
            (0xFFFF_FFFFu32, true), // wraps to 0
            (0x7FFF_FFFFu32, true), // 0x80000000 < 14 as i32
            (0x8000_0000u32, true), // 0x80000001 is negative as i32
        ] {
            let mut fired = false;
            let r = r619fu_416100(-1, 0x55AA, counter, |_| fired = true, |_, _, _| {});
            assert_eq!(r, 0x55AA);
            assert_eq!(fired, fires, "counter {counter:#x}");
        }
    }

    #[test]
    fn r619fu_453db0_dump_256_entry_reciprocal_mantissa_table() {
        r619fu_anchor(R619FU_CODE[5], 0x1A, &[0x8B, 0x45, 0xF8]);
        r619fu_anchor(R619FU_CODE[5], 0x1D, &[0xC1, 0xE0, 0x0F]);
        r619fu_anchor(R619FU_CODE[5], 0x20, &[0x0D, 0x00, 0x40, 0x80, 0x3F]);
        r619fu_anchor(R619FU_CODE[5], 0x35, &[0x25, 0xFF, 0xFF, 0x7F, 0x00]);
        r619fu_anchor(R619FU_CODE[5], 0x3A, &[0x0D, 0x00, 0x00, 0x80, 0x7E]);
        r619fu_anchor(
            R619FU_CODE[5],
            0x42,
            &[0x89, 0x04, 0x95, 0xA4, 0x0F, 0x68, 0x00],
        );
        assert_eq!(R619FU_453DB0_COUNT, 256);
        assert_eq!(R619FU_453DB0_BASE_BITS, 0x3F80_4000);
        assert_eq!(R619FU_453DB0_OUT_OR, 0x7E80_0000);
        assert_eq!(R619FU_453DB0_MANT_MASK, 0x007F_FFFF);

        let mut out = [0u32; R619FU_453DB0_COUNT];
        let ret = r619fu_453db0(&mut out);
        assert_eq!(out, R619FU_453DB0_DUMP);
        assert_eq!(ret, out[255]);
        assert_eq!(out[0], 0x7EFF_8040);
        assert_eq!(out[1], 0x7EFE_823D);
        assert_eq!(out[7], 0x7EF8_B6A6);
        assert_eq!(out[128], 0x7EAA_71DA);
        assert_eq!(out[254], 0x7E80_6048);
        assert_eq!(out[255], 0x7E80_2008);
        // every entry has exponent 0x7E (bits 30..23 == 0xFD? no: 0x7E800000 -> exp 0xFD)
        assert!(out.iter().all(|&v| v & 0xFF80_0000 == 0x7E80_0000));
    }

    #[test]
    fn r619fu_4c66b0_dump_multiplier_zero_size_6312_and_zero_source() {
        r619fu_anchor(R619FU_CODE[6], 0x0E, &[0x83, 0x7D, 0xF8, 0x00]);
        r619fu_anchor(R619FU_CODE[6], 0x24, &[0x8B, 0x15, 0x7C, 0x47, 0x78, 0x00]);
        r619fu_anchor(R619FU_CODE[6], 0x35, &[0x8D, 0x90, 0xA8, 0x18, 0x00, 0x00]);
        r619fu_anchor(R619FU_CODE[6], 0x3B, &[0xBB, 0x01, 0x00, 0x00, 0x00]);
        r619fu_anchor(R619FU_CODE[6], 0x40, &[0xB8, 0xD8, 0x2E, 0x78, 0x00]);
        assert_eq!(R619FU_4C66B0_DUMP_MULT, [0u32; 7]);
        assert_eq!(R619FU_4C66B0_DUMP_BUF_HEAD, [[0u32; 4]; 7]);
        assert_eq!(R619FU_4C66B0_BUF, 0x0078_2ED8);
        assert_eq!(R619FU_4C66B0_BASE_SIZE, 6312);
        assert_eq!(R619FU_4C66B0_STRIDE, 18);

        let mut seeks = Vec::new();
        let mut writes = Vec::new();
        let ret = r619fu_4c66b0(
            0x1234,
            167596,
            0x7777,
            0,
            |stream, off, origin| seeks.push((stream, off, origin)),
            |buf, size, stream, count| {
                writes.push((buf, size, stream, count));
                1
            },
        );
        assert_eq!(ret, 1);
        assert_eq!(seeks, vec![(0x7777, 167596, 0)]);
        assert_eq!(writes, vec![(0x0078_2ED8, 6312, 0x1234, 1)]);

        for &(mult, size) in &[(0i32, 6312i32), (1, 6330), (100, 8112), (255, 10902)] {
            let mut got = Vec::new();
            let r = r619fu_4c66b0(
                1,
                -5,
                2,
                mult,
                |_, _, _| {},
                |buf, s, stream, count| {
                    got.push((buf, s, stream, count));
                    7
                },
            );
            assert_eq!(r, 7);
            assert_eq!(got, vec![(0x0078_2ED8, size, 1, 1)]);
        }

        // a1 == 0: no seek, no write, returns 0
        let hit = std::cell::Cell::new(false);
        let r = r619fu_4c66b0(
            0,
            1,
            2,
            0,
            |_, _, _| hit.set(true),
            |_, _, _, _| {
                hit.set(true);
                9
            },
        );
        assert_eq!(r, 0);
        assert!(!hit.get());
    }

    #[test]
    fn r619fu_4f2110_dump_count_1_skips_loop_and_marks_state_two() {
        r619fu_anchor(
            R619FU_CODE[7],
            0x06,
            &[0xC7, 0x45, 0xFC, 0x01, 0x00, 0x00, 0x00],
        );
        r619fu_anchor(R619FU_CODE[7], 0x18, &[0x3B, 0x05, 0x48, 0x4D, 0x7C, 0x00]);
        r619fu_anchor(
            R619FU_CODE[7],
            0x23,
            &[0x66, 0x83, 0x3C, 0x45, 0xFC, 0x64, 0x82, 0x00, 0x02],
        );
        r619fu_anchor(
            R619FU_CODE[7],
            0x31,
            &[0x8B, 0x04, 0x85, 0x24, 0x65, 0x82, 0x00],
        );
        r619fu_anchor(
            R619FU_CODE[7],
            0x40,
            &[0x66, 0xC7, 0x04, 0x45, 0xFC, 0x64, 0x82, 0x00, 0x01, 0x00],
        );
        assert_eq!(R619FU_4F2110_DUMP_COUNT, [1u32; 7]);
        assert_eq!(
            R619FU_4F2110_DUMP_WORDS,
            [0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0]
        );
        assert_eq!(R619FU_4F2110_DUMP_PTRS, [0u32; 8]);

        // dump state: count 1 -> loop never runs, returns 1, words untouched
        let mut words = R619FU_4F2110_DUMP_WORDS;
        let ptrs = R619FU_4F2110_DUMP_PTRS;
        let mut calls = Vec::new();
        let ret = r619fu_4f2110(1, &mut words, &ptrs, |p| calls.push(p));
        assert_eq!(ret, 1);
        assert!(calls.is_empty());
        assert_eq!(words, R619FU_4F2110_DUMP_WORDS);

        // synthetic: slots 1 and 3 are state 2 -> callback + state 1, returns 4
        let mut w2 = [0u16; 8];
        w2[1] = 2;
        w2[3] = 2;
        let p2 = [0xAAu32, 0xBB, 0xCC, 0xDD, 0, 0, 0, 0];
        let mut calls2 = Vec::new();
        let ret2 = r619fu_4f2110(4, &mut w2, &p2, |p| calls2.push(p));
        assert_eq!(ret2, 4);
        assert_eq!(calls2, vec![0xBB, 0xDD]);
        assert_eq!(w2, [0, 1, 0, 1, 0, 0, 0, 0]);

        // slot 0 is never inspected (i starts at 1)
        let mut w3 = [0u16; 4];
        w3[0] = 2;
        let mut calls3 = Vec::new();
        let ret3 = r619fu_4f2110(4, &mut w3, &[7, 8, 9, 10], |p| calls3.push(p));
        assert_eq!(ret3, 4);
        assert!(calls3.is_empty());
        assert_eq!(w3[0], 2);

        // count 0: still returns 1 without touching ptrs
        let mut w4 = [0u16; 2];
        assert_eq!(r619fu_4f2110(0, &mut w4, &[], |_| panic!("no callback")), 1);
    }

    #[test]
    fn r619fu_52f7b0_dump_gate_zero_truncates_difference() {
        r619fu_anchor(
            R619FU_CODE[8],
            0x14,
            &[0x83, 0x3D, 0x24, 0x8B, 0x89, 0x00, 0x00],
        );
        r619fu_anchor(R619FU_CODE[8], 0x34, &[0xD8, 0x65, 0xF8]);
        r619fu_anchor(R619FU_CODE[8], 0x45, &[0xE8, 0x76, 0xFE, 0xFF, 0xFF]);
        assert_eq!(R619FU_52F7B0_DUMP_GATE, [0u32; 7]);

        let mut probed = 0u32;
        let mut dispatched = Vec::new();
        let out = r619fu_52f7b0(
            0,
            0x1000,
            10,
            0x55,
            |a1| {
                probed += 1;
                assert_eq!(a1, 0x1000);
                2.75
            },
            |a1, v, a3| {
                dispatched.push((a1, v, a3));
                0.0
            },
        );
        assert_eq!(out, Some(7));
        assert_eq!(probed, 1);
        assert_eq!(dispatched, vec![(0x1000, 7, 0x55)]);

        // negative difference truncates toward zero: -3 - 0.5 = -3.5 -> -3
        let out2 = r619fu_52f7b0(
            0,
            1,
            -3,
            0x56,
            |_| 0.5,
            |_, v, _| {
                assert_eq!(v, -3);
                0.0
            },
        );
        assert_eq!(out2, Some(-3));

        // exact f32: 100 - 0.25 = 99.75 -> 99
        let out3 = r619fu_52f7b0(0, 1, 100, 0, |_| 0.25, |_, _, _| 0.0);
        assert_eq!(out3, Some(99));

        // gate non-zero: neither probe nor dispatch is called
        let hit = std::cell::Cell::new(false);
        let out4 = r619fu_52f7b0(
            1,
            1,
            5,
            7,
            |_| {
                hit.set(true);
                0.0
            },
            |_, _, _| {
                hit.set(true);
                0.0
            },
        );
        assert_eq!(out4, None);
        assert!(!hit.get());
    }

    #[test]
    fn r619fu_56ab20_dump_static_objects_free_both_fields_and_skip_release() {
        r619fu_anchor(R619FU_CODE[9], 0x05, &[0x8B, 0x48, 0x2C]);
        r619fu_anchor(R619FU_CODE[9], 0x0C, &[0x8B, 0x5A, 0x30]);
        r619fu_anchor(
            R619FU_CODE[9],
            0x1A,
            &[0xC7, 0x42, 0x30, 0x00, 0x00, 0x00, 0x00],
        );
        r619fu_anchor(R619FU_CODE[9], 0x21, &[0x81, 0xFA, 0xA8, 0x44, 0x5C, 0x00]);
        r619fu_anchor(R619FU_CODE[9], 0x29, &[0x81, 0xFA, 0xE0, 0x44, 0x5C, 0x00]);
        r619fu_anchor(
            R619FU_CODE[9],
            0x3C,
            &[0xC7, 0x42, 0x2C, 0x00, 0x00, 0x00, 0x00],
        );
        assert_eq!(R619FU_56AB20_DUMP_STATIC_FIRST, [0x5749_4E44; 7]);
        assert_eq!(R619FU_56AB20_STATIC_A, 0x005C_44A8);
        assert_eq!(R619FU_56AB20_STATIC_B, 0x005C_44E0);
        for row in &R619FU_56AB20_DUMP_STATIC_FIELDS {
            assert_ne!(row[0], 0);
            assert_ne!(row[1], 0);
            assert_eq!(row[0], row[2]);
            assert_eq!(row[1], row[3]);
        }

        // static object: free both fields in order, never call the object release
        let row = R619FU_56AB20_DUMP_STATIC_FIELDS[0];
        let mut f2c = row[0];
        let mut f30 = row[1];
        let mut frees = Vec::new();
        let mut released = Vec::new();
        let ret = r619fu_56ab20(
            0x005C_44A8,
            &mut f2c,
            &mut f30,
            |p| {
                frees.push(p);
                0xABC
            },
            |p| {
                released.push(p);
                0xDEF
            },
        );
        assert_eq!(frees, vec![row[0], row[1]]);
        assert!(released.is_empty());
        assert_eq!((f2c, f30), (0, 0));
        assert_eq!(ret, 0xABC);

        // other object: fields then release(object)
        let mut g2c = 0x10u32;
        let mut g30 = 0u32;
        let mut frees2 = Vec::new();
        let mut rel2 = Vec::new();
        let ret2 = r619fu_56ab20(
            0x4000_0000,
            &mut g2c,
            &mut g30,
            |p| {
                frees2.push(p);
                7
            },
            |p| {
                rel2.push(p);
                9
            },
        );
        assert_eq!(frees2, vec![0x10]);
        assert_eq!(rel2, vec![0x4000_0000]);
        assert_eq!(ret2, 9);
        assert_eq!((g2c, g30), (0, 0));

        // special object with zero fields: no calls, returns its own address
        let mut z = 0u32;
        let mut z2 = 0u32;
        let ret3 = r619fu_56ab20(
            0x005C_44E0,
            &mut z,
            &mut z2,
            |_| panic!("no field free"),
            |_| panic!("no object release"),
        );
        assert_eq!(ret3, 0x005C_44E0);
    }

    #[test]
    fn r619fu_574040_dump_idle_state_calls_window_zero() {
        r619fu_anchor(
            R619FU_CODE[10],
            0x02,
            &[0x83, 0x3D, 0x7C, 0x8E, 0x5C, 0x00, 0x00],
        );
        r619fu_anchor(
            R619FU_CODE[10],
            0x0B,
            &[0x83, 0x3D, 0x50, 0xE3, 0xA1, 0x00, 0x00],
        );
        r619fu_anchor(R619FU_CODE[10], 0x16, &[0xFF, 0x15, 0xDC, 0x7F, 0x9E, 0x00]);
        r619fu_anchor(R619FU_CODE[10], 0x21, &[0x8B, 0x1D, 0x50, 0xE3, 0xA1, 0x00]);
        r619fu_anchor(R619FU_CODE[10], 0x2A, &[0xFF, 0x15, 0xFC, 0x7F, 0x9E, 0x00]);
        r619fu_anchor(R619FU_CODE[10], 0x30, &[0x89, 0x35, 0x50, 0xE3, 0xA1, 0x00]);
        r619fu_anchor(R619FU_CODE[10], 0x40, &[0xE8, 0x2B, 0xC8, 0x00, 0x00]);
        assert_eq!(R619FU_574040_DUMP_GATE, [0u32; 7]);
        assert_eq!(R619FU_574040_DUMP_HANDLE, [0u32; 7]);
        assert_eq!(R619FU_574040_PROC_NAMES[0], b"_THRASH_window@4");
        assert_eq!(R619FU_574040_PROC_NAMES[1], b"_THRASH_unlockwindow@4");
        assert_eq!(R619FU_574040_PROC_NAME_EAS, [0x005A_A75C, 0x005A_A744]);
        for (i, row) in R619FU_574040_DUMP_PROCS.iter().enumerate() {
            assert_ne!(row[0], 0, "dump {i}");
            assert_ne!(row[1], 0, "dump {i}");
            assert_ne!(row[0], row[1], "dump {i}");
        }

        // dump state: gate 0, handle 0 -> just _THRASH_window(0)
        let mut gate = 0u32;
        let mut handle = 0u32;
        let mut windows = Vec::new();
        let mut unlocks = Vec::new();
        let mut resets = 0u32;
        let ret = r619fu_574040(
            &mut gate,
            &mut handle,
            |h| unlocks.push(h),
            |x| {
                windows.push(x);
                0x77
            },
            || resets += 1,
        );
        assert_eq!(ret, 0x77);
        assert_eq!(windows, vec![0]);
        assert!(unlocks.is_empty());
        assert_eq!(resets, 0);
        assert_eq!((gate, handle), (0, 0));

        // gate != 0: unlock(handle), clear both, then window(0)
        let mut gate = 1u32;
        let mut handle = 0xABCDu32;
        let mut windows = Vec::new();
        let mut unlocks = Vec::new();
        let mut resets = 0u32;
        let ret = r619fu_574040(
            &mut gate,
            &mut handle,
            |h| unlocks.push(h),
            |x| {
                windows.push(x);
                3
            },
            || resets += 1,
        );
        assert_eq!(ret, 3);
        assert_eq!(unlocks, vec![0xABCD]);
        assert_eq!(windows, vec![0]);
        assert_eq!((gate, handle), (0, 0));
        assert_eq!(resets, 0);

        // gate == 0, handle != 0: sub_5808B0() then window(0)
        let mut gate = 0u32;
        let mut handle = 0x5u32;
        let mut windows = Vec::new();
        let mut resets = 0u32;
        let ret = r619fu_574040(
            &mut gate,
            &mut handle,
            |_| panic!("no unlock"),
            |x| {
                windows.push(x);
                4
            },
            || resets += 1,
        );
        assert_eq!(ret, 4);
        assert_eq!(resets, 1);
        assert_eq!(windows, vec![0]);
        assert_eq!((gate, handle), (0, 5));
    }

    #[test]
    fn r619fu_46f190_only_zero_and_one_are_true() {
        r619fu_anchor(R619FU_CODE[11], 0x0D, &[0x83, 0x7D, 0xF4, 0x00]);
        r619fu_anchor(R619FU_CODE[11], 0x20, &[0x83, 0xF9, 0x01]);
        r619fu_anchor(
            R619FU_CODE[11],
            0x2C,
            &[0x81, 0x7D, 0xF4, 0x57, 0x00, 0x07, 0x80],
        );
        r619fu_anchor(
            R619FU_CODE[11],
            0x35,
            &[0x81, 0x7D, 0xF4, 0x05, 0x00, 0x07, 0x80],
        );
        r619fu_anchor(R619FU_CODE[11], 0x4A, &[0x31, 0xC0]);
        assert_eq!(r619fu_46f190(0), 1);
        assert_eq!(r619fu_46f190(1), 1);
        for &v in &[
            2i32,
            -1,
            0x7FFF_FFFF,
            0x8007_0057u32 as i32,
            0x8007_0005u32 as i32,
            0x1234_5678,
        ] {
            assert_eq!(r619fu_46f190(v), 0, "value {v:#x}");
        }
    }

    #[test]
    fn r619fu_473710_copies_pointer_word_and_derived_pointer() {
        r619fu_anchor(R619FU_CODE[12], 0x14, &[0x83, 0xC0, 0x04]);
        r619fu_anchor(R619FU_CODE[12], 0x20, &[0x89, 0x42, 0x04]);
        r619fu_anchor(
            R619FU_CODE[12],
            0x29,
            &[0x66, 0x8B, 0x92, 0xBE, 0x03, 0x00, 0x00],
        );
        r619fu_anchor(R619FU_CODE[12], 0x33, &[0x66, 0x89, 0x10]);
        r619fu_anchor(R619FU_CODE[12], 0x3F, &[0x81, 0xC2, 0xC0, 0x03, 0x00, 0x00]);
        r619fu_anchor(R619FU_CODE[12], 0x45, &[0x89, 0x50, 0x08]);
        r619fu_anchor(R619FU_CODE[12], 0x48, &[0xB8, 0x01, 0x00, 0x00, 0x00]);

        let mut a1 = [0xAAu8; 16];
        let ret = r619fu_473710(&mut a1, 0x1000_0000, 0xBEEF);
        assert_eq!(ret, 1);
        assert_eq!(&a1[4..6], &[0xEF, 0xBE]);
        assert_eq!(&a1[8..12], &0x1000_0000u32.to_le_bytes());
        assert_eq!(&a1[12..16], &0x1000_03C0u32.to_le_bytes());
        assert_eq!(&a1[..4], &[0xAA; 4]);
        assert_eq!(&a1[6..8], &[0xAA; 2]);

        let ret2 = r619fu_473710(&mut a1, 0xFFFF_FFFF, 0x0102);
        assert_eq!(ret2, 1);
        assert_eq!(&a1[4..6], &[0x02, 0x01]);
        assert_eq!(&a1[8..12], &0xFFFF_FFFFu32.to_le_bytes());
        assert_eq!(&a1[12..16], &0x0000_03BFu32.to_le_bytes());
    }

    #[test]
    fn r619fu_49fdc0_dump_key_and_descriptor_slot_three() {
        r619fu_anchor(R619FU_CODE[13], 0x15, &[0x8D, 0x4D, 0xD2]);
        r619fu_anchor(R619FU_CODE[13], 0x18, &[0xBA, 0xDC, 0x4C, 0x7C, 0x00]);
        r619fu_anchor(R619FU_CODE[13], 0x2C, &[0x89, 0x45, 0xDE]);
        r619fu_anchor(R619FU_CODE[13], 0x32, &[0xBA, 0x7F, 0x00, 0x00, 0x00]);
        r619fu_anchor(R619FU_CODE[13], 0x3C, &[0xB8, 0x15, 0x00, 0x00, 0x00]);
        assert_eq!(R619FU_49FDC0_DUMP_KEY, [[0, 1, 0, 0, 2, 0, 0, 0]; 7]);
        assert_eq!(R619FU_49FDC0_KEY, 0x007C_4CDC);
        assert_eq!(R619FU_49FDC0_DWORDS, 42);
        assert_eq!(R619FU_49FDC0_ARG_SLOT, 3);
        assert_eq!(R619FU_49FDC0_APPLY_ID, 0x7F);
        assert_eq!(R619FU_49FDC0_EVENT, 21);

        let mut captured = [0u32; 42];
        let mut collect_seen = None;
        let mut apply_args = None;
        let mut emit_args = None;
        let ret = r619fu_49fdc0(
            2,
            |b| {
                b[0] = 0x1111;
                b[3] = 0xFFFF;
                b[41] = 0x2222;
                collect_seen = Some((b.len(), b[3]));
                1
            },
            |b, id| {
                apply_args = Some((id, b[0], b[3], b[41]));
                b[7] = 0x7777;
                captured = *b;
                1
            },
            |ev, id| {
                emit_args = Some((ev, id));
                0x55
            },
        );
        assert_eq!(ret, 0x55);
        assert_eq!(collect_seen, Some((42, 0xFFFF)));
        assert_eq!(apply_args, Some((0x7F, 0x1111, 2, 0x2222)));
        assert_eq!(emit_args, Some((21, 0x7F)));
        assert_eq!(captured[0], 0x1111);
        assert_eq!(captured[3], 2);
        assert_eq!(captured[7], 0x7777);
        assert_eq!(captured[41], 0x2222);
        assert_eq!(captured[42 - 1], 0x2222);

        // emit's return value is the function result, whatever it is
        let ret2 = r619fu_49fdc0(
            0,
            |_| 0,
            |_, _| 0,
            |ev, id| {
                assert_eq!((ev, id), (21, 0x7F));
                -1
            },
        );
        assert_eq!(ret2, -1);
    }
}
