//! Round 617 Batch FJ -- dump-numeric alignment of 14 functions (199-217 B).
//!
//! Evidence: every code byte, direct `call rel32` target and immediate below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! The dump globals/tables quoted in the tests were read through the same kit.
//! No image or perceptual metric is used.

#![allow(dead_code)]

/// Dump order used by every `R617FJ_*` per-dump array.
pub const R617FJ_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R617FJ_NAMES: [&str; 14] = [
    "sub_43F790",
    "sub_52FD80",
    "sub_553700",
    "sub_44FAA0",
    "sub_53DB90",
    "sub_4A7C40",
    "sub_4BA9C0",
    "sub_450000",
    "sub_471E10",
    "sub_4660E0",
    "sub_56F680",
    "sub_4BCC10",
    "sub_4E9B50",
    "sub_4B9450",
];

pub const R617FJ_EAS: [u32; 14] = [
    0x43f790, 0x52fd80, 0x553700, 0x44faa0, 0x53db90, 0x4a7c40, 0x4ba9c0, 0x450000, 0x471e10,
    0x4660e0, 0x56f680, 0x4bcc10, 0x4e9b50, 0x4b9450,
];

pub const R617FJ_SIZES: [u16; 14] = [
    199, 199, 199, 200, 200, 204, 204, 208, 208, 211, 213, 214, 214, 217,
];

pub const R617FJ_CODE_SHA256: [&str; 14] = [
    "9c775631a64db4d06507dd7f76ccfb5e8d75811b7067f66d334b43f33e4eaab3",
    "ef4fd1cbb81f4d431ac30d9ad6047ba98d24c82737933780b4eb0a4b5c7167be",
    "c21a92f11437324dd1ca71a16d17ade0ecff8bb8ca165d90ee0bae293acb5810",
    "0a8cfb326d21035a2b2d6e6ea4f82155a66a07d300dfd4544631cf17daffbfd9",
    "1397c157b4ff035e7c3c8348a291cdb753683f3b3de0d585c84716c9257fa620",
    "416d6ee80e9a4af92b5f6b399c924cf63bfc9ff6b28e79c0d22f026c76c60583",
    "0c6043d69230e598c0d72cbf2a3a675fdb0292cdeab0558f9d37eba6c8e6f96e",
    "05bd33b0e04a2e07a33f3b644981582feef6ed1f0361dcee1518ea8ffbf83c66",
    "287ba604b72c3a2209840b9c51aa39bb7c71dbf4e52391b10bd1445cdc3affe9",
    "add0f0667c4b70adda087a124071db1fd5514d66af627fa099771492734a582b",
    "272545c3e0b7f6ca48975bf10a1439b83ec6dd0eed718aa60a8d5f839258d4ec",
    "1c2c67e15e6fb072321d15ab128df70b0a21991cb636244f5cb19143bc80e8bd",
    "496bbdffbcac63881a65cca98d077711f993c9ea92761205b44fdd0f43062795",
    "3b591c4b68cb6428c9cc7a3caf964aa745a0423de4508e632d94ddb340b53440",
];

pub const R617FJ_CODE_FNV64: [u64; 14] = [
    0x98A67221BBACAE59,
    0xA16C65AB118C3C05,
    0x2D9F95368244E8F1,
    0x932BADDF731D06B8,
    0x20BBE8588B438714,
    0xC100C60EAA5BBC03,
    0xFC290A3BED7DF0A5,
    0x35756620F72AA4E6,
    0x252BFD94AA1914F2,
    0x79584DBC5A91EBE0,
    0xE8A5DE03D20848FB,
    0xC4F923101189213C,
    0xC037CECA14D2C043,
    0xA45BE70FA6E77606,
];

pub const R617FJ_CODE: [&[u8]; 14] = [
    &[
        0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x2C, 0x89, 0x45, 0xF8, 0x8B, 0x45,
        0xF8, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xF8, 0x8D, 0x55, 0xE4, 0x83, 0xC0, 0x2C, 0xE8, 0xFF,
        0x78, 0x0C, 0x00, 0x8B, 0x45, 0xF4, 0x83, 0xB8, 0x38, 0x01, 0x00, 0x00, 0x00, 0x0F, 0x84,
        0x71, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF4, 0x8B, 0x80, 0x3C, 0x01, 0x00, 0x00, 0x89, 0x45,
        0xFC, 0x8B, 0x0D, 0xA0, 0x90, 0x82, 0x00, 0x83, 0xF9, 0x02, 0x75, 0x17, 0x3B, 0x0D, 0xB0,
        0x90, 0x82, 0x00, 0x7E, 0x0F, 0x8B, 0x45, 0xF4, 0xC7, 0x80, 0x38, 0x01, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0xEB, 0x60, 0x8D, 0x45, 0xD4, 0x50, 0xD9, 0x45, 0xFC, 0x83, 0xEC, 0x04,
        0xD9, 0x1C, 0x24, 0x8B, 0x45, 0xF4, 0x8D, 0x55, 0xE4, 0x05, 0x28, 0x01, 0x00, 0x00, 0xE8,
        0x44, 0x76, 0x0C, 0x00, 0x8B, 0x45, 0xF4, 0x8D, 0x75, 0xD4, 0x8D, 0xB8, 0x28, 0x01, 0x00,
        0x00, 0xA5, 0xA5, 0xA5, 0xA5, 0x8B, 0x55, 0xF8, 0x8D, 0x45, 0xD4, 0x83, 0xC2, 0x2C, 0xE8,
        0xA6, 0x7A, 0x0C, 0x00, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0xC3, 0x8B, 0x45, 0xF4,
        0x8D, 0x75, 0xE4, 0x8D, 0xB8, 0x28, 0x01, 0x00, 0x00, 0xA5, 0xA5, 0xA5, 0xA5, 0x8B, 0x45,
        0xF4, 0xC7, 0x80, 0x38, 0x01, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5F,
        0x5E, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x20, 0x88, 0x45, 0xFC, 0x31, 0xD2, 0x89,
        0x55, 0xE0, 0x89, 0x55, 0xE4, 0x89, 0x55, 0xE8, 0x89, 0x55, 0xEC, 0x66, 0xA1, 0x48, 0xA3,
        0x89, 0x00, 0x66, 0x89, 0x45, 0xF8, 0xA1, 0x98, 0x39, 0x5C, 0x00, 0x89, 0x45, 0xF0, 0xC7,
        0x05, 0x98, 0x39, 0x5C, 0x00, 0x10, 0x00, 0x00, 0x00, 0x8A, 0x45, 0xFC, 0x88, 0x45, 0xF8,
        0xD9, 0x05, 0x28, 0x8B, 0x89, 0x00, 0xD8, 0x0D, 0xEE, 0xF8, 0x59, 0x00, 0xBA, 0x02, 0x00,
        0x00, 0x00, 0x83, 0xEC, 0x04, 0xDB, 0x1C, 0x24, 0x58, 0x8B, 0x0D, 0x3C, 0xA3, 0x89, 0x00,
        0x89, 0xC3, 0x89, 0xC8, 0xE8, 0x6D, 0x27, 0x02, 0x00, 0xD9, 0x05, 0x28, 0x8B, 0x89, 0x00,
        0xD8, 0x0D, 0xEE, 0xF8, 0x59, 0x00, 0xBA, 0x03, 0x00, 0x00, 0x00, 0x83, 0xEC, 0x04, 0xDB,
        0x1C, 0x24, 0x58, 0x8B, 0x0D, 0x3C, 0xA3, 0x89, 0x00, 0x89, 0xC3, 0x89, 0xC8, 0xE8, 0x46,
        0x27, 0x02, 0x00, 0x8D, 0x45, 0xEC, 0x8D, 0x4D, 0xE4, 0x50, 0x8D, 0x45, 0xE8, 0x8D, 0x5D,
        0xE0, 0x50, 0x8D, 0x55, 0xF8, 0xA1, 0x3C, 0xA3, 0x89, 0x00, 0xE8, 0x1B, 0x2A, 0x02, 0x00,
        0xE8, 0x06, 0x93, 0xF3, 0xFF, 0x8B, 0x45, 0xF0, 0xA3, 0x98, 0x39, 0x5C, 0x00, 0xD9, 0x45,
        0xEC, 0xE8, 0xEE, 0x6D, 0x01, 0x00, 0xDB, 0x5D, 0xF4, 0x8B, 0x45, 0xF4, 0x89, 0xEC, 0x5D,
        0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x8B, 0x6C, 0x24, 0x28, 0x89, 0xC3, 0x89, 0xEF, 0x29,
        0xC9, 0x49, 0x31, 0xC0, 0xF2, 0xAE, 0xF7, 0xD1, 0x49, 0x8B, 0x15, 0x60, 0x44, 0x5C, 0x00,
        0x89, 0xCF, 0xC1, 0xE1, 0x02, 0x39, 0xD1, 0x7E, 0x0E, 0x8D, 0x04, 0x12, 0x39, 0xC1, 0x7E,
        0x28, 0x89, 0xC8, 0xE8, 0xFB, 0xF4, 0xFF, 0xFF, 0x8B, 0x15, 0x48, 0x9A, 0x5B, 0x00, 0xB8,
        0x1C, 0x00, 0x00, 0x00, 0xFF, 0x52, 0x14, 0x89, 0xC1, 0x89, 0xC6, 0x85, 0xC0, 0x75, 0x0F,
        0x89, 0xF0, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0x5B, 0xC2, 0x10, 0x00, 0x89, 0xC1, 0xEB, 0xD4,
        0x89, 0xF8, 0x8B, 0x15, 0x48, 0x9A, 0x5B, 0x00, 0xC1, 0xE0, 0x07, 0xFF, 0x52, 0x14, 0x89,
        0x41, 0x08, 0x85, 0xC0, 0x74, 0x40, 0x8D, 0x41, 0x18, 0x50, 0x55, 0xFF, 0x74, 0x24, 0x2C,
        0x8B, 0x51, 0x08, 0xFF, 0x74, 0x24, 0x2C, 0x89, 0xD8, 0xFF, 0x74, 0x24, 0x2C, 0x89, 0x19,
        0xE8, 0xB4, 0xFB, 0xFF, 0xFF, 0x89, 0x41, 0x04, 0x8B, 0x44, 0x24, 0x1C, 0x89, 0x41, 0x0C,
        0x8B, 0x44, 0x24, 0x20, 0x89, 0x41, 0x10, 0x8B, 0x44, 0x24, 0x24, 0x89, 0x41, 0x14, 0x89,
        0xF0, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0x5B, 0xC2, 0x10, 0x00, 0x8B, 0x15, 0x48, 0x9A, 0x5B,
        0x00, 0x89, 0xC8, 0x31, 0xCE, 0xFF, 0x52, 0x18, 0x89, 0xF0, 0x5D, 0x5F, 0x5E, 0x5A, 0x59,
        0x5B, 0xC2, 0x10, 0x00,
    ],
    &[
        0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x89, 0x45, 0xEC, 0x89, 0x55, 0xF0, 0x89, 0x5D,
        0xF4, 0x31, 0xD2, 0x89, 0x55, 0xFC, 0x83, 0x6D, 0xF4, 0x02, 0x83, 0x7D, 0xEC, 0x00, 0x0F,
        0x84, 0xA0, 0x00, 0x00, 0x00, 0xE8, 0xC8, 0x0E, 0x01, 0x00, 0x83, 0xE8, 0x0C, 0x89, 0x45,
        0xF8, 0x8B, 0x45, 0xEC, 0x80, 0x38, 0x00, 0x74, 0x1B, 0x8B, 0x45, 0xEC, 0x03, 0x45, 0xFC,
        0x31, 0xD2, 0xE8, 0x5D, 0xF7, 0x04, 0x00, 0x98, 0x3B, 0x45, 0xF8, 0x7E, 0x08, 0x8B, 0x45,
        0xFC, 0xFF, 0x45, 0xFC, 0xEB, 0xE5, 0x8B, 0x5D, 0xF4, 0x8B, 0x55, 0xF0, 0x8B, 0x45, 0xEC,
        0x6A, 0xFF, 0x8B, 0x4D, 0xFC, 0x6A, 0x00, 0x01, 0xC8, 0xB9, 0x12, 0x00, 0x00, 0x00, 0xE8,
        0x83, 0xFE, 0x04, 0x00, 0xE8, 0xEE, 0x0C, 0x01, 0x00, 0x85, 0xC0, 0x74, 0x4D, 0x8B, 0x45,
        0xEC, 0x80, 0x38, 0x00, 0x74, 0x11, 0x8B, 0x45, 0xEC, 0x03, 0x45, 0xFC, 0x31, 0xD2, 0xE8,
        0x15, 0xF7, 0x04, 0x00, 0x98, 0x01, 0x45, 0xF0, 0x8B, 0x15, 0x54, 0x61, 0x67, 0x00, 0x42,
        0xBB, 0x1E, 0x00, 0x00, 0x00, 0x89, 0xD0, 0xC1, 0xFA, 0x1F, 0xF7, 0xFB, 0x89, 0x15, 0x54,
        0x61, 0x67, 0x00, 0x83, 0xFA, 0x0F, 0x7D, 0x16, 0x6A, 0xFF, 0x8B, 0x5D, 0xF4, 0x6A, 0x00,
        0x8B, 0x55, 0xF0, 0xB8, 0x91, 0x34, 0x59, 0x00, 0x31, 0xC9, 0xE8, 0x2D, 0xFE, 0x04, 0x00,
        0x89, 0xEC, 0x5D, 0x59, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x1C, 0x89, 0x45, 0xE4, 0x31, 0xD2, 0x89, 0x55,
        0xE8, 0x89, 0x55, 0xEC, 0x89, 0x55, 0xF0, 0x89, 0x55, 0xF4, 0x89, 0x55, 0xF8, 0x89, 0x55,
        0xFC, 0x83, 0x7D, 0xE4, 0x00, 0x75, 0x10, 0xC7, 0x45, 0xEC, 0x31, 0x99, 0x5A, 0x00, 0xC7,
        0x45, 0xFC, 0x68, 0x00, 0x8B, 0x00, 0xEB, 0x14, 0x83, 0x7D, 0xE4, 0x01, 0x75, 0x0E, 0xC7,
        0x45, 0xEC, 0x39, 0x99, 0x5A, 0x00, 0xC7, 0x45, 0xFC, 0x70, 0x07, 0x8B, 0x00, 0x83, 0x7D,
        0xEC, 0x00, 0x0F, 0x84, 0x6C, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xEC, 0xE8, 0x35, 0x3D, 0xF8,
        0xFF, 0x85, 0xC0, 0x74, 0x60, 0x83, 0x7D, 0xFC, 0x00, 0x74, 0x5A, 0x8B, 0x45, 0xEC, 0xE8,
        0x03, 0xFD, 0xFF, 0xFF, 0x89, 0x45, 0xF0, 0x8B, 0x45, 0xF0, 0xE8, 0xD8, 0xA1, 0x00, 0x00,
        0x89, 0x45, 0xF4, 0x83, 0x7D, 0xF4, 0x00, 0x74, 0x23, 0x8B, 0x45, 0xF0, 0xBA, 0x02, 0x00,
        0x00, 0x00, 0xE8, 0x12, 0x29, 0x02, 0x00, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x00, 0x74,
        0x0D, 0x8B, 0x45, 0xF0, 0xBA, 0x80, 0x01, 0x00, 0x00, 0xE8, 0x8C, 0x39, 0x01, 0x00, 0x8B,
        0x45, 0xE4, 0xE8, 0xA4, 0xFB, 0xFF, 0xFF, 0x8B, 0x55, 0xFC, 0x8B, 0x45, 0xF0, 0xBB, 0x08,
        0x07, 0x00, 0x00, 0xE8, 0xD4, 0x3A, 0x01, 0x00, 0x89, 0x45, 0xE8, 0x8B, 0x45, 0xE8, 0x89,
        0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x18, 0x89, 0x45, 0xE8, 0x8D, 0x5D, 0xF4, 0x8D,
        0x55, 0xF0, 0xA1, 0xC8, 0x14, 0x74, 0x00, 0xE8, 0x25, 0xD8, 0x08, 0x00, 0x8B, 0x45, 0xE8,
        0x8B, 0x58, 0x0A, 0xC1, 0xFB, 0x10, 0x0F, 0xBF, 0x55, 0xF0, 0x89, 0xD0, 0xC1, 0xFA, 0x1F,
        0x2B, 0xC2, 0xD1, 0xF8, 0x01, 0xD8, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xE8, 0x8B, 0x58, 0x0C,
        0xC1, 0xFB, 0x10, 0x0F, 0xBF, 0x55, 0xF4, 0x89, 0xD0, 0xC1, 0xFA, 0x1F, 0x2B, 0xC2, 0xD1,
        0xF8, 0x01, 0xD8, 0x89, 0x45, 0xFC, 0x0F, 0xBF, 0x45, 0xF8, 0x8B, 0x15, 0x30, 0x1B, 0x82,
        0x00, 0x29, 0xC2, 0x85, 0xD2, 0x7E, 0x10, 0x0F, 0xBF, 0x45, 0xF8, 0x8B, 0x15, 0x30, 0x1B,
        0x82, 0x00, 0x29, 0xC2, 0x89, 0xD0, 0xEB, 0x10, 0x0F, 0xBF, 0x45, 0xF8, 0x8B, 0x15, 0x30,
        0x1B, 0x82, 0x00, 0x29, 0xC2, 0x89, 0xD0, 0xF7, 0xD8, 0x89, 0x45, 0xEC, 0x0F, 0xBF, 0x45,
        0xFC, 0x8B, 0x15, 0x34, 0x1B, 0x82, 0x00, 0x29, 0xC2, 0x85, 0xD2, 0x7E, 0x10, 0x0F, 0xBF,
        0x45, 0xFC, 0x8B, 0x15, 0x34, 0x1B, 0x82, 0x00, 0x29, 0xC2, 0x89, 0xD0, 0xEB, 0x10, 0x0F,
        0xBF, 0x45, 0xFC, 0x8B, 0x15, 0x34, 0x1B, 0x82, 0x00, 0x29, 0xC2, 0x89, 0xD0, 0xF7, 0xD8,
        0x01, 0x45, 0xEC, 0x83, 0x7D, 0xEC, 0x10, 0x7D, 0x07, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xEB,
        0x02, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x31, 0xD2, 0x89, 0x55,
        0xFC, 0x8B, 0x45, 0xF4, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x66, 0x8B, 0x50, 0x0C, 0x8B,
        0x45, 0xF8, 0x66, 0x89, 0x50, 0x28, 0x8B, 0x45, 0xF8, 0x66, 0x8B, 0x50, 0x0E, 0x8B, 0x45,
        0xF8, 0x66, 0x89, 0x50, 0x26, 0x8B, 0x45, 0xF8, 0x66, 0x8B, 0x80, 0xB0, 0x00, 0x00, 0x00,
        0x8B, 0x55, 0xF8, 0x66, 0x8B, 0x9A, 0x90, 0x00, 0x00, 0x00, 0x01, 0xC3, 0x8B, 0x45, 0xF8,
        0x66, 0x8B, 0x90, 0xB0, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0x01, 0xD3, 0x66, 0x89, 0x58,
        0x2A, 0x8B, 0x45, 0xF8, 0x66, 0x8B, 0x80, 0xA2, 0x00, 0x00, 0x00, 0x89, 0x45, 0xFC, 0x8B,
        0x45, 0xFC, 0x8B, 0x55, 0xF8, 0x66, 0x3B, 0x82, 0x92, 0x00, 0x00, 0x00, 0x7D, 0x0D, 0x8B,
        0x45, 0xF8, 0x66, 0x8B, 0x80, 0x92, 0x00, 0x00, 0x00, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC,
        0x8B, 0x55, 0xF8, 0x66, 0x3B, 0x82, 0xAA, 0x00, 0x00, 0x00, 0x7D, 0x0D, 0x8B, 0x45, 0xF8,
        0x66, 0x8B, 0x80, 0xAA, 0x00, 0x00, 0x00, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x55,
        0xF8, 0x66, 0x3B, 0x82, 0xB2, 0x00, 0x00, 0x00, 0x7D, 0x0D, 0x8B, 0x45, 0xF8, 0x66, 0x8B,
        0x80, 0xB2, 0x00, 0x00, 0x00, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x55, 0xF8, 0x66,
        0x89, 0x42, 0x2C, 0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x18, 0x89, 0x45, 0xE8, 0x89, 0x55, 0xEC,
        0x89, 0x5D, 0xF0, 0x83, 0x7D, 0xE8, 0x01, 0x0F, 0x85, 0xAB, 0x00, 0x00, 0x00, 0x8B, 0x0D,
        0x80, 0x4B, 0x7C, 0x00, 0x3B, 0x0D, 0x74, 0xBE, 0x67, 0x00, 0x0F, 0x85, 0x99, 0x00, 0x00,
        0x00, 0x8B, 0x45, 0xF0, 0x3B, 0x08, 0x0F, 0x85, 0x8E, 0x00, 0x00, 0x00, 0x31, 0xF6, 0x89,
        0x75, 0xFC, 0x89, 0x75, 0xF4, 0xEB, 0x06, 0x8B, 0x45, 0xF4, 0xFF, 0x45, 0xF4, 0x83, 0x7D,
        0xF4, 0x3C, 0x7D, 0x41, 0x69, 0x45, 0xF4, 0xAC, 0x00, 0x00, 0x00, 0x83, 0xB8, 0x70, 0xBE,
        0x67, 0x00, 0xFF, 0x75, 0x13, 0x83, 0x7D, 0xFC, 0x00, 0x75, 0x0D, 0xC7, 0x45, 0xFC, 0x01,
        0x00, 0x00, 0x00, 0x8B, 0x45, 0xF4, 0x89, 0x45, 0xF8, 0x69, 0x45, 0xF4, 0xAC, 0x00, 0x00,
        0x00, 0x8B, 0x80, 0x70, 0xBE, 0x67, 0x00, 0x3B, 0x45, 0xEC, 0x75, 0xBF, 0x8B, 0x75, 0xF0,
        0x69, 0x45, 0xF4, 0xAC, 0x00, 0x00, 0x00, 0xEB, 0x1A, 0x69, 0x55, 0xF8, 0xAC, 0x00, 0x00,
        0x00, 0x8B, 0x45, 0xEC, 0x89, 0x82, 0x70, 0xBE, 0x67, 0x00, 0x8B, 0x75, 0xF0, 0x69, 0x45,
        0xF8, 0xAC, 0x00, 0x00, 0x00, 0x05, 0x70, 0xBE, 0x67, 0x00, 0xB9, 0xA8, 0x00, 0x00, 0x00,
        0x8D, 0x78, 0x04, 0x57, 0x89, 0xC8, 0xC1, 0xE9, 0x02, 0xF2, 0xA5, 0x8A, 0xC8, 0x80, 0xE1,
        0x03, 0xF2, 0xA4, 0x5F, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x59, 0xC3,
    ],
    &[
        0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x38, 0x01, 0x00, 0x00, 0x89, 0x45,
        0xF4, 0x8B, 0x45, 0xF4, 0xE8, 0x68, 0xFE, 0xFF, 0xFF, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8,
        0x00, 0x0F, 0x84, 0x85, 0x00, 0x00, 0x00, 0x8B, 0x75, 0xF4, 0x8D, 0xBD, 0xC8, 0xFE, 0xFF,
        0xFF, 0x57, 0x8A, 0x06, 0x88, 0x07, 0x3C, 0x00, 0x74, 0x10, 0x8A, 0x46, 0x01, 0x83, 0xC6,
        0x02, 0x88, 0x47, 0x01, 0x83, 0xC7, 0x02, 0x3C, 0x00, 0x75, 0xE8, 0x5F, 0x8D, 0x85, 0xC8,
        0xFE, 0xFF, 0xFF, 0xE8, 0xDD, 0xE6, 0x02, 0x00, 0x8B, 0x75, 0xF8, 0x8D, 0xBD, 0xC8, 0xFE,
        0xFF, 0xFF, 0xBA, 0x80, 0x01, 0x00, 0x00, 0x57, 0x2B, 0xC9, 0x49, 0xB0, 0x00, 0xF2, 0xAE,
        0x4F, 0x8A, 0x06, 0x88, 0x07, 0x3C, 0x00, 0x74, 0x10, 0x8A, 0x46, 0x01, 0x83, 0xC6, 0x02,
        0x88, 0x47, 0x01, 0x83, 0xC7, 0x02, 0x3C, 0x00, 0x75, 0xE8, 0x5F, 0x8D, 0x85, 0xC8, 0xFE,
        0xFF, 0xFF, 0xE8, 0x22, 0xF7, 0x0D, 0x00, 0x8D, 0x85, 0xC8, 0xFE, 0xFF, 0xFF, 0xE8, 0x87,
        0xB5, 0x0D, 0x00, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0xE8, 0xEB, 0xFE, 0xFF, 0xFF,
        0xE9, 0x6E, 0xFF, 0xFF, 0xFF, 0x8B, 0x45, 0xF4, 0xBA, 0x80, 0x01, 0x00, 0x00, 0xE8, 0xF9,
        0xF6, 0x0D, 0x00, 0x8B, 0x45, 0xF4, 0xE8, 0x31, 0xF7, 0x0D, 0x00, 0x89, 0x45, 0xFC, 0x83,
        0x7D, 0xFC, 0x00, 0x89, 0xD8, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0xD0, 0x00, 0x00, 0x00, 0x81, 0xED, 0x82, 0x00,
        0x00, 0x00, 0x89, 0x45, 0x62, 0x89, 0x55, 0x5A, 0x8D, 0x4D, 0xB2, 0x8D, 0x55, 0x62, 0x31,
        0xDB, 0x31, 0xC0, 0xE8, 0xEA, 0xAF, 0xFE, 0xFF, 0x89, 0x45, 0x5E, 0x8D, 0x45, 0x76, 0x8D,
        0x4D, 0x72, 0x8D, 0x5D, 0x6E, 0x50, 0x8D, 0x55, 0x6A, 0x8D, 0x45, 0x16, 0xE8, 0xD2, 0x64,
        0x03, 0x00, 0x8D, 0x45, 0xBA, 0xE8, 0x2A, 0xD3, 0x00, 0x00, 0x89, 0x45, 0x7A, 0x8B, 0x5D,
        0xBE, 0x8B, 0x55, 0x5A, 0x8B, 0x45, 0x7A, 0xE8, 0x59, 0xFF, 0xFF, 0xFF, 0xD9, 0x5D, 0x66,
        0x8B, 0x45, 0x5A, 0x83, 0xF8, 0x04, 0x77, 0x5E, 0xFF, 0x24, 0x85, 0xC0, 0x60, 0x46, 0x00,
        0xD9, 0x45, 0x66, 0xD8, 0x4D, 0x6E, 0xD8, 0x6D, 0x66, 0xD9, 0x5D, 0x66, 0xEB, 0x49, 0xD9,
        0x45, 0x6E, 0xD8, 0x45, 0x6A, 0xD8, 0x0D, 0xAD, 0x3F, 0x59, 0x00, 0xD8, 0x4D, 0x66, 0xD8,
        0x6D, 0x66, 0xD9, 0x5D, 0x66, 0xEB, 0x32, 0xD9, 0x45, 0x72, 0xD8, 0x45, 0x76, 0xD8, 0x0D,
        0xAD, 0x3F, 0x59, 0x00, 0xD8, 0x4D, 0x66, 0xD8, 0x6D, 0x66, 0xD9, 0x5D, 0x66, 0xEB, 0x1B,
        0xD9, 0x45, 0x72, 0xD8, 0x45, 0x76, 0xD8, 0x45, 0x6E, 0xD8, 0x45, 0x6A, 0xD8, 0x0D, 0xB1,
        0x3F, 0x59, 0x00, 0xD8, 0x4D, 0x66, 0xD8, 0x6D, 0x66, 0xD9, 0x5D, 0x66, 0x8B, 0x45, 0x66,
        0x89, 0x45, 0x7E, 0xD9, 0x45, 0x7E, 0x8D, 0xA5, 0x82, 0x00, 0x00, 0x00, 0x5D, 0x59, 0x5B,
        0xC3,
    ],
    &[
        0x51, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF8,
        0x31, 0xD2, 0x8B, 0x75, 0xF8, 0x89, 0x55, 0xF4, 0x89, 0x55, 0xFC, 0x83, 0xFE, 0x01, 0x0F,
        0x8E, 0x9F, 0x00, 0x00, 0x00, 0x8B, 0x7D, 0xF8, 0x31, 0xF6, 0x85, 0xFF, 0x7E, 0x24, 0x89,
        0xD8, 0x8B, 0x55, 0xFC, 0x8B, 0x7D, 0xF4, 0x8B, 0x48, 0x04, 0x83, 0xC0, 0x0C, 0x46, 0x01,
        0xCA, 0x8B, 0x48, 0xF4, 0x89, 0x55, 0xFC, 0x09, 0xCF, 0x8B, 0x55, 0xF8, 0x89, 0x7D, 0xF4,
        0x39, 0xD6, 0x7C, 0xDF, 0x90, 0x8B, 0x4D, 0xFC, 0x83, 0xC1, 0x03, 0x80, 0xE1, 0xFC, 0xE8,
        0x52, 0xD7, 0xFF, 0xFF, 0x39, 0xC1, 0x73, 0x5C, 0x51, 0xE8, 0x98, 0xD7, 0xFF, 0xFF, 0x89,
        0xC8, 0x29, 0xC4, 0x89, 0xE0, 0x8B, 0x4D, 0xF8, 0x89, 0xC6, 0x89, 0x45, 0xEC, 0x31, 0xFF,
        0x85, 0xC9, 0x7E, 0x24, 0x89, 0xD9, 0x89, 0xF2, 0x8B, 0x59, 0x04, 0x8B, 0x41, 0x08, 0x83,
        0xC1, 0x0C, 0xE8, 0x52, 0x8F, 0xFD, 0xFF, 0x47, 0x8B, 0x59, 0xF8, 0x8B, 0x45, 0xF8, 0x01,
        0xDE, 0x39, 0xC7, 0x7C, 0xE3, 0x8D, 0x40, 0x00, 0x8B, 0xC9, 0x8B, 0x4D, 0xF0, 0x8B, 0x5D,
        0xFC, 0x8B, 0x55, 0xF4, 0x8B, 0x45, 0xF0, 0x8B, 0x49, 0x08, 0x09, 0xD3, 0x8B, 0x55, 0xEC,
        0xFF, 0x51, 0x08, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x59, 0xC3, 0x31, 0xC0, 0xEB, 0xAC, 0x8B,
        0x43, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x03, 0x89, 0x45, 0xF4, 0x8B, 0x43, 0x08, 0x89, 0x45,
        0xEC, 0xEB, 0xCB,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x18, 0x89, 0x45, 0xE8, 0x89, 0x55, 0xEC, 0x89, 0x5D, 0xF0,
        0x89, 0x4D, 0xF4, 0x8B, 0x55, 0xF4, 0x83, 0xEA, 0x1E, 0x89, 0xD0, 0xC1, 0xFA, 0x1F, 0x2B,
        0xC2, 0xD1, 0xF8, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x00, 0x0F, 0x8E, 0x96, 0x00, 0x00,
        0x00, 0x68, 0xC5, 0x51, 0x08, 0xFF, 0x68, 0xC5, 0x51, 0x08, 0xFF, 0x8B, 0x55, 0xEC, 0x68,
        0xC5, 0x51, 0x08, 0xFF, 0x8B, 0x45, 0xE8, 0x68, 0xC5, 0x51, 0x08, 0xFF, 0xB9, 0x0F, 0x00,
        0x00, 0x00, 0xBB, 0x10, 0x00, 0x00, 0x00, 0xE8, 0xB9, 0xAB, 0x07, 0x00, 0x68, 0x5A, 0x1A,
        0x0A, 0xFF, 0x8B, 0x4D, 0xF8, 0x68, 0x5A, 0x1A, 0x0A, 0xFF, 0x8B, 0x55, 0xEC, 0x68, 0xC5,
        0x51, 0x08, 0xFF, 0x83, 0xC2, 0x0F, 0x68, 0xC5, 0x51, 0x08, 0xFF, 0x8B, 0x45, 0xE8, 0xBB,
        0x10, 0x00, 0x00, 0x00, 0xE8, 0x8F, 0xAB, 0x07, 0x00, 0x8B, 0x4D, 0xF8, 0x8B, 0x55, 0xEC,
        0x68, 0xC5, 0x51, 0x08, 0xFF, 0x83, 0xC2, 0x0F, 0x68, 0xC5, 0x51, 0x08, 0xFF, 0x8B, 0x5D,
        0xF8, 0x68, 0x5A, 0x1A, 0x0A, 0xFF, 0x01, 0xDA, 0x68, 0x5A, 0x1A, 0x0A, 0xFF, 0x8B, 0x45,
        0xE8, 0xBB, 0x10, 0x00, 0x00, 0x00, 0xE8, 0x60, 0xAB, 0x07, 0x00, 0x8B, 0x5D, 0xEC, 0x03,
        0x5D, 0xF4, 0x83, 0xEB, 0x10, 0x8B, 0x55, 0xE8, 0x8B, 0x45, 0x08, 0xE8, 0x3C, 0x9D, 0x07,
        0x00, 0x8B, 0x45, 0xF0, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC,
        0x5D, 0xC2, 0x04, 0x00,
    ],
    &[
        0x53, 0x51, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x2C, 0x89, 0x45, 0xF8, 0x89, 0x55,
        0xFC, 0x8B, 0x5D, 0xF8, 0x83, 0xC3, 0x0C, 0x8B, 0x45, 0xF8, 0x8D, 0x4D, 0xEC, 0xD9, 0x00,
        0xD8, 0x23, 0xD9, 0x40, 0x04, 0xD8, 0x63, 0x04, 0xD9, 0x40, 0x08, 0xD8, 0x63, 0x08, 0xD9,
        0x59, 0x08, 0xD9, 0x59, 0x04, 0xD9, 0x19, 0x8B, 0x5D, 0xF8, 0x83, 0xC3, 0x0C, 0x8B, 0x45,
        0xF8, 0x8D, 0x4D, 0xD4, 0x83, 0xC0, 0x18, 0x8D, 0x55, 0xD4, 0xD9, 0x00, 0xD8, 0x23, 0xD9,
        0x40, 0x04, 0xD8, 0x63, 0x04, 0xD9, 0x40, 0x08, 0xD8, 0x63, 0x08, 0xD9, 0x59, 0x08, 0xD9,
        0x59, 0x04, 0xD9, 0x19, 0x8D, 0x5D, 0xE0, 0x8D, 0x45, 0xEC, 0xE8, 0x77, 0xD4, 0x05, 0x00,
        0x8D, 0x45, 0xEC, 0xE8, 0xBF, 0x00, 0x00, 0x00, 0xD9, 0xEE, 0xDE, 0xD9, 0xDF, 0xE0, 0x9E,
        0x74, 0x45, 0x8D, 0x45, 0xE0, 0xE8, 0xAE, 0x00, 0x00, 0x00, 0xD9, 0xEE, 0xDE, 0xD9, 0xDF,
        0xE0, 0x9E, 0x74, 0x34, 0x8D, 0x45, 0xD4, 0xE8, 0x9D, 0x00, 0x00, 0x00, 0xD9, 0xEE, 0xDE,
        0xD9, 0xDF, 0xE0, 0x9E, 0x74, 0x23, 0x8B, 0x7D, 0xFC, 0x8D, 0x75, 0xEC, 0xA5, 0xA5, 0xA5,
        0x8B, 0x45, 0xFC, 0x8D, 0x75, 0xE0, 0x8D, 0x78, 0x0C, 0xA5, 0xA5, 0xA5, 0x8B, 0x45, 0xFC,
        0x8D, 0x75, 0xD4, 0x8D, 0x78, 0x18, 0xA5, 0xA5, 0xA5, 0xEB, 0x0F, 0xB9, 0x09, 0x00, 0x00,
        0x00, 0x8B, 0x7D, 0xFC, 0xBE, 0x3C, 0x3A, 0x5C, 0x00, 0xF3, 0xA5, 0x89, 0xEC, 0x5D, 0x5F,
        0x5E, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x24, 0x89, 0x45, 0xDC, 0x89, 0x55, 0xE0, 0x89, 0x5D, 0xE4,
        0x31, 0xD2, 0x89, 0x55, 0xE8, 0x8B, 0x45, 0xE0, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xDC, 0xE8,
        0xEE, 0xFD, 0xFF, 0xFF, 0x89, 0x45, 0xEC, 0x0F, 0xBF, 0x45, 0xF8, 0x85, 0xC0, 0x7D, 0x05,
        0x89, 0x55, 0xE8, 0xEB, 0x29, 0x0F, 0xBF, 0x45, 0xF8, 0x3B, 0x45, 0xEC, 0x7E, 0x09, 0xC7,
        0x45, 0xE8, 0x00, 0x00, 0x80, 0x3F, 0xEB, 0x17, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0xDF,
        0x45, 0xFC, 0x8B, 0x45, 0xEC, 0x89, 0x45, 0xF4, 0xDB, 0x45, 0xF4, 0xDE, 0xF9, 0xD9, 0x5D,
        0xE8, 0xD9, 0x45, 0xE8, 0x83, 0xEC, 0x04, 0xD9, 0x1C, 0x24, 0x8B, 0x45, 0xDC, 0xFF, 0x70,
        0x60, 0xE8, 0x01, 0xFE, 0xFF, 0xFF, 0xD9, 0x5D, 0xE8, 0x8B, 0x45, 0xE8, 0x8B, 0x55, 0xDC,
        0x89, 0x42, 0x70, 0x8B, 0x45, 0xDC, 0xE8, 0x9D, 0xFC, 0xFF, 0xFF, 0x89, 0xC2, 0x8B, 0x45,
        0xDC, 0xE8, 0xB3, 0xFD, 0xFF, 0xFF, 0x8D, 0x1C, 0x02, 0x8B, 0x55, 0xDC, 0x8B, 0x92, 0x9E,
        0x00, 0x00, 0x00, 0xC1, 0xFA, 0x10, 0x89, 0xD0, 0xC1, 0xFA, 0x1F, 0x2B, 0xC2, 0xD1, 0xF8,
        0x29, 0xC3, 0x8B, 0x45, 0xDC, 0x66, 0x89, 0x98, 0x9E, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xDC,
        0x83, 0xB8, 0x88, 0x00, 0x00, 0x00, 0x00, 0x74, 0x0C, 0x8B, 0x45, 0xDC, 0x8B, 0x55, 0xDC,
        0xFF, 0x92, 0x88, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xE4, 0x89, 0x45, 0xF0, 0x8B, 0x45, 0xF0,
        0xFF, 0x45, 0xF0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
];

pub const R617FJ_DIRECT_CALLS: [&[(u8, u32)]; 14] = [
    &[(28, 0x005070B0), (119, 0x00506E50), (149, 0x005072D0)],
    &[
        (94, 0x00552550),
        (133, 0x00552550),
        (160, 0x00552840),
        (165, 0x00469130),
        (181, 0x00546C28),
    ],
    &[(48, 0x00552C30), (135, 0x00553340)],
    &[
        (35, 0x00460990),
        (62, 0x0049F240),
        (104, 0x0049F990),
        (109, 0x00460800),
        (134, 0x0049F240),
        (190, 0x0049F990),
    ],
    &[
        (86, 0x004C1920),
        (104, 0x0053D900),
        (115, 0x00547DE0),
        (137, 0x00560530),
        (159, 0x005515C0),
        (167, 0x0053D7E0),
        (183, 0x00551720),
    ],
    &[(22, 0x00535480)],
    &[],
    &[],
    &[
        (19, 0x00471C90),
        (78, 0x004A0540),
        (137, 0x005515C0),
        (148, 0x0054D430),
        (160, 0x00471DA0),
        (178, 0x005515C0),
        (186, 0x00551600),
    ],
    &[
        (33, 0x004510F0),
        (57, 0x0049C5F0),
        (65, 0x00473450),
        (82, 0x00466090),
    ],
    &[(89, 0x0056CE30), (99, 0x0056CE80), (137, 0x00548660)],
    &[
        (82, 0x00537820),
        (124, 0x00537820),
        (171, 0x00537820),
        (191, 0x00536A10),
    ],
    &[
        (100, 0x00547030),
        (108, 0x004E9C80),
        (125, 0x004E9C80),
        (142, 0x004E9C80),
    ],
    &[
        (29, 0x004B9260),
        (106, 0x004B92C0),
        (126, 0x004B9170),
        (136, 0x004B9290),
    ],
];

// ===========================================================================
// Dump snapshots used by the tests below (all read through dump_align_kit).
// Every array is in R617FJ_DUMPS order:
//   pairfinal, gstatecheck, gstatecheck2, inputlive, inputlive2, dialog, pause.
// ===========================================================================

/// `dword_8290A0`, 7/7 dumps = 0 (the `==2` reset gate is false in the dumps).
pub const R617FJ_43F790_G8290A0: [u32; 7] = [0; 7];
/// `dword_8290B0`, 7/7 dumps = 0.
pub const R617FJ_43F790_G8290B0: [u32; 7] = [0; 7];

/// `word_89A348`, 7/7 dumps = 0.
pub const R617FJ_52FD80_89A348: [u16; 7] = [0; 7];
/// `dword_5C3998`, 7/7 dumps = 0 (saved/restored around the helper calls).
pub const R617FJ_52FD80_5C3998: [u32; 7] = [0; 7];
/// `flt_898B28` bit patterns: 4.5 x5, 0.0 (dialog), 2.7 (pause).
pub const R617FJ_52FD80_898B28_BITS: [u32; 7] = [
    0x4090_0000,
    0x4090_0000,
    0x4090_0000,
    0x4090_0000,
    0x4090_0000,
    0x0000_0000,
    0x402C_CCCD,
];
/// `flt_59F8EE` bit pattern 65536.0 in 7/7 dumps.
pub const R617FJ_52FD80_59F8EE_BITS: [u32; 7] = [0x4780_0000; 7];
/// `dword_89A33C` (caller object pointer), 7/7 dumps.
pub const R617FJ_52FD80_89A33C: [u32; 7] = [
    153_968_416,
    110_386_976,
    111_107_872,
    110_518_048,
    110_386_976,
    0,
    109_862_688,
];

/// `dword_5C4460` (string-buffer byte capacity), 7/7 dumps = 400.
pub const R617FJ_553700_5C4460: [u32; 7] = [400; 7];
/// `off_5B9A48` (vtable pointer), 7/7 dumps = 0x005C59F4.
pub const R617FJ_553700_5B9A48: [u32; 7] = [0x005C_59F4; 7];
/// vtable slot 5 at [vtable+0x14] (alloc), 7/7 dumps.
pub const R617FJ_553700_VT_ALLOC: u32 = 0x0055_B820;
/// vtable slot 6 at [vtable+0x18] (free), 7/7 dumps.
pub const R617FJ_553700_VT_FREE: u32 = 0x0055_B750;

/// `dword_676154` (30-tick counter), 7/7 dumps = 0.
pub const R617FJ_44FAA0_676154: [u32; 7] = [0; 7];
/// `dword_6817F8` and `dword_6817F0` (460990 = F8-F0), 7/7 dumps = 0.
pub const R617FJ_44FAA0_6817F8: [u32; 7] = [0; 7];
pub const R617FJ_44FAA0_6817F0: [u32; 7] = [0; 7];
/// `dword_729284` (mode flag used by 460800), dump-specific [.., dialog=0, ..].
pub const R617FJ_44FAA0_729284: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];
/// Byte at 0x681808 (`a1` of the two callers), 24 bytes x 7 dumps all zero.
pub const R617FJ_44FAA0_681808_ZERO: bool = true;

/// ASCII literals at 0x5A9931 / 0x5A9939 in 7/7 dumps (with terminator).
pub const R617FJ_53DB90_PLAYER1: &[u8] = b"player1\0";
pub const R617FJ_53DB90_PLAYER2: &[u8] = b"player2\0";
/// First 8 dwords at both 0x8B0068 (player1) and 0x8B0770 (player2), 7/7 dumps.
pub const R617FJ_53DB90_TABLE_HEAD: [u32; 8] = [
    1,
    6,
    0x3F80_0000,
    0,
    0x3F80_0000,
    0x3F80_0000,
    0x3F80_0000,
    0x3F80_0000,
];

/// `dword_7414C8` (index passed to 535480), 7/7 dumps = 0.
pub const R617FJ_4A7C40_7414C8: [u32; 7] = [0; 7];
/// `dword_821B30` (screen centre x), 7/7 dumps.
pub const R617FJ_4A7C40_821B30: [i32; 7] = [365, 365, 365, 365, 365, 359, 56];
/// `dword_821B34` (screen centre y), 7/7 dumps.
pub const R617FJ_4A7C40_821B34: [i32; 7] = [460, 460, 460, 460, 460, 202, 103];
/// `535480(index=0)` returns two words; both are 0 in 7/7 dumps.
pub const R617FJ_4A7C40_TABLE0: [i16; 7] = [0; 7];

/// `dword_7C4B80` and `dword_67BE74` (the guarded generation ids), 7/7 dumps = 1.
pub const R617FJ_450000_7C4B80: [u32; 7] = [1; 7];
pub const R617FJ_450000_67BE74: [u32; 7] = [1; 7];
/// Every one of the 60 slots at 0x67BE70 + 0xAC*i starts at 0xFFFFFFFF, 7/7 dumps.
pub const R617FJ_450000_FREE_SLOTS: [u8; 7] = [60; 7];

/// Literal at 0x597A87 (separator appended by 4A0540), 7/7 dumps.
pub const R617FJ_471E10_SEP: &[u8] = b"\\\0";
/// Literal at 0x5944B1 (`*.*` appended by 471C90), 7/7 dumps.
pub const R617FJ_471E10_WILDCARD: &[u8] = b"*.*\0";

/// `flt_593FAD` = 0.5 in 7/7 dumps (bit pattern 0x3F000000).
pub const R617FJ_4660E0_C0_BITS: [u32; 7] = [0x3F00_0000; 7];
/// `flt_593FB1` = 0.25 in 7/7 dumps (bit pattern 0x3E800000).
pub const R617FJ_4660E0_C1_BITS: [u32; 7] = [0x3E80_0000; 7];
/// `dword_7C4CDC` (a1 of 4660E0 from both callers), 7/7 dumps = 0.
pub const R617FJ_4660E0_7C4CDC: [u32; 7] = [0; 7];

/// 36 bytes at 0x5C3A3C copied on the degenerate path = 3x3 identity, 7/7 dumps.
pub const R617FJ_4E9B50_IDENTITY_BITS: [u32; 9] =
    [0x3F80_0000, 0, 0, 0, 0x3F80_0000, 0, 0, 0, 0x3F80_0000];

/// `dword_729284` (game mode read by 4B9170 on the way through 4B9260), 7 dumps.
pub const R617FJ_4B9450_729284: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];

// ===========================================================================
// 0x0043F790 -- 199 B: quaternion state machine over a 4x4 rotation matrix.
// ===========================================================================

#[derive(Clone, Debug, PartialEq)]
pub struct R617fj43f790State {
    /// 3x3 rotation matrix at object+0x2C (row-major, read by 5070B0).
    pub mat_2c: [f32; 9],
    /// Quaternion at object+0x128 (written by 506E50 / 5070B0).
    pub quat_128: [f32; 4],
    /// Flag at object+0x138.
    pub flag_138: u32,
    /// Slerp weight at object+0x13C.
    pub factor_13c: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R617fj43f790Return {
    /// eax = object base (flag was 0, or the `==2 && <2` reset path).
    Object,
    /// eax = object+0x2C, the matrix pointer returned by 5072D0.
    Matrix,
}

pub fn r617fj_43f790(
    st: &mut R617fj43f790State,
    g_8290a0: u32,
    g_8290b0: u32,
    quat_from_matrix: impl FnOnce(&[f32; 9]) -> [f32; 4],
    slerp: impl FnOnce(&[f32; 4], &[f32; 4], f32) -> [f32; 4],
    quat_to_matrix: impl FnOnce(&[f32; 4]) -> [f32; 9],
) -> R617fj43f790Return {
    let target = quat_from_matrix(&st.mat_2c);
    if st.flag_138 != 0 {
        let factor = st.factor_13c;
        if g_8290a0 == 2 && g_8290b0 < 2 {
            st.flag_138 = 0;
            R617fj43f790Return::Object
        } else {
            let q = slerp(&st.quat_128, &target, factor);
            st.quat_128 = q;
            st.mat_2c = quat_to_matrix(&st.quat_128);
            R617fj43f790Return::Matrix
        }
    } else {
        st.quat_128 = target;
        st.flag_138 = 1;
        R617fj43f790Return::Object
    }
}

// ===========================================================================
// 0x0052FD80 -- 199 B: one frame of a two-pass GUI state setup.
// ===========================================================================

#[derive(Clone, Debug, PartialEq)]
pub struct R617fj52fd80Trace {
    pub calls_552550: Vec<(u32, i32, u32)>,
    pub args_552840: (u32, [u8; 8]),
}

/// 49C5F0's `fistp` converts `flt_898B28 * flt_59F8EE` with the default
/// round-to-nearest-even mode.  The two dumped products are exact.
pub fn r617fj_52fd80_k(f898b28: f32, f59f8ee: f32) -> i32 {
    (f898b28 * f59f8ee).round_ties_even() as i32
}

#[allow(clippy::too_many_arguments)]
pub fn r617fj_52fd80<F550, F840, F130, FCHP>(
    a1: u8,
    word_89a348: u16,
    dword_5c3998: &mut u32,
    f898b28: f32,
    f59f8ee: f32,
    ptr_89a33c: u32,
    mut call_552550: F550,
    call_552840: F840,
    call_469130: F130,
    chp: FCHP,
) -> i32
where
    F550: FnMut(u32, i32, u32),
    F840: FnOnce(u32, [u8; 8], &mut i32, &mut i32, &mut f32),
    F130: FnOnce(),
    FCHP: FnOnce(f32) -> f32,
{
    let mut v5: i32 = 0;
    let mut v6: i32 = 0;
    let mut v7: f32 = 0.0;
    // Only bytes 0, 1 and 4 are ever written in the original 8-byte local.
    let mut v9 = [0u8; 8];
    v9[1] = (word_89a348 >> 8) as u8;
    v9[0] = a1;
    v9[4] = a1;

    let saved = *dword_5c3998;
    *dword_5c3998 = 16;
    let k = r617fj_52fd80_k(f898b28, f59f8ee);
    call_552550(ptr_89a33c, k, 2);
    call_552550(ptr_89a33c, k, 3);
    call_552840(ptr_89a33c, v9, &mut v5, &mut v6, &mut v7);
    call_469130();
    *dword_5c3998 = saved;
    chp(v7) as i32
}

// ===========================================================================
// 0x00553700 -- 199 B: allocate a 0x1C record plus a NUL-terminated string
// buffer of len*128 bytes and fill it through 553340.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R617fj553700Record {
    pub a1: u32,
    pub field4: i32,
    pub buf: u32,
    pub f12: f32,
    pub f16: f32,
    pub a4: u32,
    pub f18: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct R617fj553700Trace {
    pub resized: Vec<u32>,
    pub allocs: Vec<u32>,
    pub freed: Vec<u32>,
    pub filled: Option<(u32, u32, f32, f32, u32, usize)>,
    pub record: Option<R617fj553700Record>,
}

#[allow(clippy::too_many_arguments)]
pub fn r617fj_553700<A, F, R, G>(
    a1: u32,
    a2: f32,
    a3: f32,
    a4: u32,
    a5: &[u8],
    cap: &mut u32,
    mut alloc: A,
    mut free: F,
    mut resize: R,
    mut fill: G,
) -> (u32, R617fj553700Trace)
where
    A: FnMut(u32) -> u32,
    F: FnMut(u32),
    R: FnMut(u32),
    G: FnMut(u32, u32, f32, f32, u32, &[u8], &mut f32) -> i32,
{
    let mut trace = R617fj553700Trace::default();
    let len = a5.iter().position(|&b| b == 0).unwrap_or(a5.len()) as u32;
    let need = len.wrapping_mul(4);
    if need > *cap {
        let newcap = if need <= cap.wrapping_mul(2) {
            cap.wrapping_mul(2)
        } else {
            need
        };
        resize(newcap);
        *cap = newcap;
        trace.resized.push(newcap);
    }
    let rec = alloc(0x1c);
    trace.allocs.push(0x1c);
    if rec == 0 {
        return (0, trace);
    }
    let bufsize = len << 7;
    let buf = alloc(bufsize);
    trace.allocs.push(bufsize);
    if buf == 0 {
        free(rec);
        trace.freed.push(rec);
        return (0, trace);
    }
    let mut f18 = 0.0f32;
    let field4 = fill(a1, buf, a2, a3, a4, a5, &mut f18);
    trace.filled = Some((a1, buf, a2, a3, a4, len as usize));
    trace.record = Some(R617fj553700Record {
        a1,
        field4,
        buf,
        f12: a2,
        f16: a3,
        a4,
        f18,
    });
    (rec, trace)
}

// ===========================================================================
// 0x0044FAA0 -- 200 B: advance a 30-tick counter, feed 49F990, sometimes draw
// the 0x593491 fallback string.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R617fj44faa0Call {
    pub eax: u32,
    pub edx: i32,
    pub ebx: i32,
    pub ecx: u32,
}

#[allow(clippy::too_many_arguments)]
pub fn r617fj_44faa0<M, D, W, K>(
    a1: u32,
    mut a2: i32,
    a3: i32,
    first_nonzero: bool,
    clock_ms: K,
    mut measure: M,
    mut draw: D,
    mut frame_wait: W,
    g_676154: &mut u32,
) -> i32
where
    M: FnMut(u32) -> i32,
    D: FnMut(R617fj44faa0Call),
    W: FnMut() -> i32,
    K: FnOnce() -> i32,
{
    if a1 == 0 {
        return 0;
    }
    let v2 = clock_ms() - 12;
    let mut v3: i32 = 0;
    if first_nonzero {
        loop {
            let value = measure(a1.wrapping_add(v3 as u32));
            if value > v2 {
                v3 = v3.wrapping_add(1);
            } else {
                break;
            }
        }
    }
    let ebx = a3.wrapping_sub(2);
    draw(R617fj44faa0Call {
        eax: a1.wrapping_add(v3 as u32),
        edx: a2,
        ebx,
        ecx: 0x12,
    });
    let mut result = 0i32;
    if frame_wait() != 0 {
        if first_nonzero {
            a2 = a2.wrapping_add(measure(a1.wrapping_add(v3 as u32)));
        }
        let n = g_676154.wrapping_add(1);
        result = (n / 30) as i32;
        *g_676154 = n % 30;
        if *g_676154 < 15 {
            draw(R617fj44faa0Call {
                eax: 0x0059_3491,
                edx: a2,
                ebx,
                ecx: 0,
            });
        }
    }
    result
}

// ===========================================================================
// 0x0053DB90 -- 200 B: select the player1/player2 record by slot id and
// forward it through the validation/load path.
// ===========================================================================

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum R617fj53db90Event {
    Validate(u32),
    Get53d900(u32),
    Check547de0(u32),
    Check560530(u32, u32),
    Chmod(u32, u32),
    Reset(u32),
    Finish(u32, u32, u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R617fj53db90Inputs {
    pub valid: bool,
    pub r53d900: u32,
    pub r547de0: u32,
    pub r560530: u32,
    pub r551720: i32,
}

/// The two `(name, table)` pairs hard-coded at 0x53DBB5/0x53DBBC and
/// 0x53DBCB/0x53DBD2.
pub fn r617fj_53db90_select(a1: u32) -> (Option<u32>, Option<u32>) {
    match a1 {
        0 => (Some(0x005A_9931), Some(0x008B_0068)),
        1 => (Some(0x005A_9939), Some(0x008B_0770)),
        _ => (None, None),
    }
}

pub fn r617fj_53db90(
    a1: u32,
    v4: Option<u32>,
    v5: Option<u32>,
    inputs: R617fj53db90Inputs,
) -> (i32, Vec<R617fj53db90Event>) {
    let mut ev = Vec::new();
    let (Some(v4), Some(v5)) = (v4, v5) else {
        return (0, ev);
    };
    ev.push(R617fj53db90Event::Validate(v4));
    if !inputs.valid {
        return (0, ev);
    }
    ev.push(R617fj53db90Event::Get53d900(v4));
    let v10 = inputs.r53d900;
    ev.push(R617fj53db90Event::Check547de0(v10));
    if inputs.r547de0 != 0 {
        ev.push(R617fj53db90Event::Check560530(v10, 2));
        if inputs.r560530 != 0 {
            ev.push(R617fj53db90Event::Chmod(v10, 0x180));
        }
    }
    ev.push(R617fj53db90Event::Reset(a1));
    ev.push(R617fj53db90Event::Finish(v10, v5, 0x708));
    (inputs.r551720, ev)
}

// ===========================================================================
// 0x004A7C40 -- 204 B: centre of an object in fixed-point screen space is
// within an L1 radius of 16 of (dword_821B30, dword_821B34).
// ===========================================================================

pub fn r617fj_4a7c40(
    field_0a: u32,
    field_0c: u32,
    tbl_x: i16,
    tbl_y: i16,
    g_821b30: i32,
    g_821b34: i32,
) -> bool {
    let v8 = ((field_0a as i32) >> 16).wrapping_add((tbl_x as i32) / 2);
    let v9 = ((field_0c as i32) >> 16).wrapping_add((tbl_y as i32) / 2);
    // The stores to the stack dwords are followed by movsx word [ebp-8].
    let x = v8 as i16 as i32;
    let y = v9 as i16 as i32;
    let dx = (g_821b30 - x).abs();
    let dy = (g_821b34 - y).abs();
    dx.wrapping_add(dy) < 16
}

// ===========================================================================
// 0x004BA9C0 -- 204 B: derive three 16-bit fields on a car/weapon struct.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct R617fj4ba9c0State {
    pub w_0c: i16,
    pub w_0e: i16,
    pub w_26: i16,
    pub w_28: i16,
    pub w_2a: i16,
    pub w_2c: i16,
    pub w_90: i16,
    pub w_92: i16,
    pub w_a2: i16,
    pub w_aa: i16,
    pub w_b0: i16,
    pub w_b2: i16,
}

pub fn r617fj_4ba9c0(st: &mut R617fj4ba9c0State) -> u16 {
    st.w_28 = st.w_0c;
    st.w_26 = st.w_0e;
    st.w_2a = st.w_90.wrapping_add(st.w_b0).wrapping_add(st.w_b0);
    let mut best = st.w_a2;
    if best < st.w_92 {
        best = st.w_92;
    }
    if best < st.w_aa {
        best = st.w_aa;
    }
    if best < st.w_b2 {
        best = st.w_b2;
    }
    st.w_2c = best;
    best as u16
}

// ===========================================================================
// 0x00450000 -- 208 B: write a 42-dword record into the first matching (by
// key a2) or first free slot of the 60 x 0xAC table at 0x67BE70.
// ===========================================================================

pub fn r617fj_450000(
    a1: u32,
    a2: i32,
    a3: &[u32; 42],
    g_7c4b80: u32,
    g_67be74: u32,
    table: &mut [[u32; 43]; 60],
) -> u32 {
    if a1 == 1 && g_7c4b80 == g_67be74 && g_7c4b80 == a3[0] {
        let mut first_free: Option<usize> = None;
        let mut found: Option<usize> = None;
        for i in 0..60 {
            if table[i][0] == 0xFFFF_FFFF && first_free.is_none() {
                first_free = Some(i);
            }
            if table[i][0] as i32 == a2 {
                found = Some(i);
                break;
            }
        }
        if let Some(slot) = found.or(first_free) {
            if found.is_none() {
                table[slot][0] = a2 as u32;
            }
            table[slot][1..43].copy_from_slice(&a3[..]);
        }
    }
    0
}

// ===========================================================================
// 0x00471E10 -- 208 B: delete every file found by 471C90/471DA0 under a
// directory template, then chmod+remove the directory.  Returns a2.
// ===========================================================================

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum R617fj471e10Event {
    Chmod(Vec<u8>, u32),
    Delete(Vec<u8>),
    RemoveDir(Vec<u8>),
}

pub fn r617fj_471e10(pattern: &[u8], files: &[&[u8]], a2: i32) -> (i32, Vec<R617fj471e10Event>) {
    let mut ev = Vec::new();
    for f in files {
        let mut path = pattern.to_vec();
        if path.last() != Some(&b'\\') {
            path.push(b'\\');
        }
        path.extend_from_slice(f);
        ev.push(R617fj471e10Event::Chmod(path.clone(), 0x180));
        ev.push(R617fj471e10Event::Delete(path));
    }
    ev.push(R617fj471e10Event::Chmod(pattern.to_vec(), 0x180));
    ev.push(R617fj471e10Event::RemoveDir(pattern.to_vec()));
    (a2, ev)
}

// ===========================================================================
// 0x004660E0 -- 211 B: weight a speed/score value by the class in a2 using
// the four factors produced by 49C5F0 and the two dumped constants.
// ===========================================================================

pub fn r617fj_4660e0(
    a2: u32,
    mut v8: f32,
    v9: f32,
    v10: f32,
    v11: f32,
    v12: f32,
    c0: f32,
    c1: f32,
) -> f32 {
    match a2 {
        0 => {
            v8 = v8 - v8 * v10;
        }
        1 => {
            v8 = v8 - (v10 + v9) * c0 * v8;
        }
        2 | 3 => {
            v8 = v8 - (v11 + v12) * c0 * v8;
        }
        4 => {
            v8 = v8 - (v11 + v12 + v10 + v9) * c1 * v8;
        }
        _ => return v8,
    }
    v8
}

// ===========================================================================
// 0x0056F680 -- 213 B: gather 12-byte records either directly (count<=1) or
// by copying them onto an alloca'd stack buffer, then virtual-dispatch.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R617fj56f680Record {
    pub flags: u32,
    pub len: u32,
    pub src: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R617fj56f680Dest {
    /// count<=1: the record's src pointer (a3[2]) is passed straight through.
    Direct(u32),
    /// count>1 and the alloca succeeded.
    StackBuf,
    /// count>1 and required >= stack-available: the original passes NULL but
    /// still runs the copy loop with destination address 0.
    Null,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R617fj56f680Out {
    pub dest: R617fj56f680Dest,
    /// `sum(len) | OR(flags)` -- the value placed in ebx for the dispatch.
    pub total: u32,
    /// (src, destination offset, len, record index) for every 548660 call.
    pub copies: Vec<(u32, usize, u32, usize)>,
}

pub fn r617fj_56f680(
    records: &[R617fj56f680Record],
    stack_available: impl FnOnce(u32) -> u32,
    mut copy: impl FnMut(u32, usize, u32, usize),
) -> R617fj56f680Out {
    if records.len() <= 1 {
        let r = records[0];
        return R617fj56f680Out {
            dest: R617fj56f680Dest::Direct(r.src),
            total: r.len | r.flags,
            copies: Vec::new(),
        };
    }
    let mut total_len = 0u32;
    let mut or_bits = 0u32;
    for r in records {
        total_len = total_len.wrapping_add(r.len);
        or_bits |= r.flags;
    }
    let required = total_len.wrapping_add(3) & !3;
    let available = stack_available(required);
    let mut out = R617fj56f680Out {
        dest: if required < available {
            R617fj56f680Dest::StackBuf
        } else {
            R617fj56f680Dest::Null
        },
        total: total_len | or_bits,
        copies: Vec::new(),
    };
    let mut dst = 0usize;
    for (i, r) in records.iter().enumerate() {
        copy(r.src, dst, r.len, i);
        out.copies.push((r.src, dst, r.len, i));
        dst += r.len as usize;
    }
    out
}

// ===========================================================================
// 0x004BCC10 -- 214 B: optionally draw a 3-slice gradient bar + one text
// string, then return a3.  Every draw uses 0x10 and the two RGB values.
// ===========================================================================

pub const R617FJ_4BCC10_COLOR_A: u32 = 0xFF08_51C5; // -16231995
pub const R617FJ_4BCC10_COLOR_B: u32 = 0xFF0A_1A5A; // -16115110

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R617fj4bcc10Draw {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    /// stack argument order: the last `push` is colors[0].
    pub colors: [u32; 4],
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct R617fj4bcc10Trace {
    pub draws: Vec<R617fj4bcc10Draw>,
    /// (a5, a1, a2 + a4 - 0x10) for the final 536A10 call.
    pub text: Option<(i32, i32, i32)>,
}

pub fn r617fj_4bcc10(a1: i32, a2: i32, a3: i32, a4: i32, a5: i32) -> (i32, R617fj4bcc10Trace) {
    let mut trace = R617fj4bcc10Trace::default();
    let n = (a4 - 30) / 2;
    if n > 0 {
        trace.draws.push(R617fj4bcc10Draw {
            x: a1,
            y: a2,
            w: 15,
            h: 16,
            colors: [R617FJ_4BCC10_COLOR_A; 4],
        });
        trace.draws.push(R617fj4bcc10Draw {
            x: a1,
            y: a2 + 15,
            w: n,
            h: 16,
            colors: [
                R617FJ_4BCC10_COLOR_A,
                R617FJ_4BCC10_COLOR_A,
                R617FJ_4BCC10_COLOR_B,
                R617FJ_4BCC10_COLOR_B,
            ],
        });
        trace.draws.push(R617fj4bcc10Draw {
            x: a1,
            y: a2 + 15 + n,
            w: n,
            h: 16,
            colors: [
                R617FJ_4BCC10_COLOR_B,
                R617FJ_4BCC10_COLOR_B,
                R617FJ_4BCC10_COLOR_A,
                R617FJ_4BCC10_COLOR_A,
            ],
        });
        trace.text = Some((a5, a1, a2 + a4 - 16));
    }
    (a3, trace)
}

// ===========================================================================
// 0x004E9B50 -- 214 B: build [u, w, v] from p0-p1, p2-p1, cross; normalize
// all three, falling back to the 0x5C3A3C identity matrix if any is zero.
// ===========================================================================

pub fn r617fj_4e9b50(p: &[f32; 9]) -> [f32; 9] {
    let mut u = [p[0] - p[3], p[1] - p[4], p[2] - p[5]];
    let mut v = [p[6] - p[3], p[7] - p[4], p[8] - p[5]];
    let mut w = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    let len_u = r617fj_normalize3(&mut u);
    if len_u == 0.0 {
        return r617fj_4e9b50_identity();
    }
    let len_w = r617fj_normalize3(&mut w);
    if len_w == 0.0 {
        return r617fj_4e9b50_identity();
    }
    let len_v = r617fj_normalize3(&mut v);
    if len_v == 0.0 {
        return r617fj_4e9b50_identity();
    }
    [u[0], u[1], u[2], w[0], w[1], w[2], v[0], v[1], v[2]]
}

fn r617fj_normalize3(v: &mut [f32; 3]) -> f32 {
    let sq = v[1] * v[1] + v[0] * v[0] + v[2] * v[2];
    let len = sq.sqrt();
    if len != 0.0 {
        let inv = 1.0 / len;
        v[0] *= inv;
        v[1] *= inv;
        v[2] *= inv;
        len
    } else {
        0.0
    }
}

pub fn r617fj_4e9b50_identity() -> [f32; 9] {
    let mut out = [0.0f32; 9];
    for (i, &bits) in R617FJ_4E9B50_IDENTITY_BITS.iter().enumerate() {
        out[i] = f32::from_bits(bits);
    }
    out
}

// ===========================================================================
// 0x004B9450 -- 217 B: quantized value transition for the 4B92xx subsystem.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R617fj4b9450State {
    /// +0x60: float scale passed to 4B92C0.
    pub f60: f32,
    /// +0x70: result stored by this function.
    pub f70: f32,
    /// full dword at +0x9E (low word is the value, high word is only read).
    pub dword_9e: u32,
    /// +0x88: optional function pointer.
    pub has_callback: bool,
}

#[allow(clippy::too_many_arguments)]
pub fn r617fj_4b9450<C, S, B, P, CB>(
    st: &mut R617fj4b9450State,
    a2: i16,
    a3: i32,
    count: C,
    scale: S,
    base: B,
    pos: P,
    callback: CB,
) -> i32
where
    C: FnOnce(&R617fj4b9450State) -> i32,
    S: FnOnce(f32, f32) -> f32,
    B: FnOnce(&R617fj4b9450State) -> i32,
    P: FnOnce(&R617fj4b9450State) -> i32,
    CB: FnOnce(),
{
    let v11 = count(st);
    let v18 = if a2 >= 0 {
        if a2 as i32 <= v11 {
            let t = (a2 as i32 as f32) / (v11 as f32);
            scale(st.f60, t)
        } else {
            scale(st.f60, 1.0)
        }
    } else {
        // 4B945F xors edx to 0 and 4B9260 preserves edx, so the negative
        // a2 path always passes the f32 bits 0x00000000 (0.0).
        scale(st.f60, 0.0)
    };
    st.f70 = v18;
    let v5 = base(st);
    let v6 = pos(st);
    let old_hi = (st.dword_9e as i32) >> 16;
    let half = old_hi / 2; // C signed division, truncates toward zero
    let new_word = v5.wrapping_add(v6).wrapping_sub(half) as i16;
    st.dword_9e = (st.dword_9e & 0xFFFF_0000) | (new_word as u16 as u32);
    if st.has_callback {
        callback();
    }
    a3
}

mod tests {
    use super::*;

    fn r617fj_fnv64(data: &[u8]) -> u64 {
        let mut h = 0xCBF2_9CE4_8422_2325u64;
        for &b in data {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    fn r617fj_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
        let end = off.checked_add(5)?;
        if code.get(off..end)?.first() != Some(&0xE8) {
            return None;
        }
        let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
        Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
    }

    fn r617fj_has(code: &[u8], needle: &[u8]) -> bool {
        !needle.is_empty() && code.windows(needle.len()).any(|w| w == needle)
    }

    fn r617fj_close(got: f32, want: f32, eps: f32) {
        assert!(
            (got - want).abs() <= eps,
            "got {got} want {want} diff {}",
            (got - want).abs()
        );
    }

    #[test]
    fn r617fj_dump_code_table_matches_7_of_7_shapes() {
        assert_eq!(R617FJ_NAMES.len(), 14);
        assert_eq!(R617FJ_EAS.len(), 14);
        assert_eq!(R617FJ_SIZES.len(), 14);
        assert_eq!(R617FJ_CODE_SHA256.len(), 14);
        assert_eq!(R617FJ_CODE_FNV64.len(), 14);
        assert_eq!(R617FJ_CODE.len(), 14);
        assert_eq!(R617FJ_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R617FJ_CODE[i].len(),
                R617FJ_SIZES[i] as usize,
                "{}",
                R617FJ_NAMES[i]
            );
            assert_eq!(
                r617fj_fnv64(R617FJ_CODE[i]),
                R617FJ_CODE_FNV64[i],
                "{}",
                R617FJ_NAMES[i]
            );
            assert_eq!(R617FJ_CODE_SHA256[i].len(), 64);
            for &(off, target) in R617FJ_DIRECT_CALLS[i] {
                assert_eq!(
                    r617fj_call_target(R617FJ_CODE[i], R617FJ_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R617FJ_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 50);
        assert_eq!(R617FJ_EAS[0], 0x0043_F790);
        assert_eq!(R617FJ_EAS[13], 0x004B_9450);
        assert_eq!(
            R617FJ_SIZES,
            [199, 199, 199, 200, 200, 204, 204, 208, 208, 211, 213, 214, 214, 217]
        );
        // Immediates / branches pinned in the dumped bodies.
        assert!(r617fj_has(
            R617FJ_CODE[0],
            &[0x8B, 0x80, 0x3C, 0x01, 0x00, 0x00]
        ));
        assert!(r617fj_has(
            R617FJ_CODE[0],
            &[0x8B, 0x0D, 0xA0, 0x90, 0x82, 0x00]
        ));
        assert!(r617fj_has(
            R617FJ_CODE[1],
            &[0xC7, 0x05, 0x98, 0x39, 0x5C, 0x00, 0x10, 0x00, 0x00, 0x00]
        ));
        assert!(r617fj_has(
            R617FJ_CODE[1],
            &[0x8B, 0x0D, 0x3C, 0xA3, 0x89, 0x00]
        ));
        assert!(r617fj_has(R617FJ_CODE[2], &[0xFF, 0x52, 0x14]));
        assert!(r617fj_has(R617FJ_CODE[2], &[0xFF, 0x52, 0x18]));
        assert!(r617fj_has(R617FJ_CODE[2], &[0xC1, 0xE0, 0x07]));
        assert!(r617fj_has(R617FJ_CODE[2], &[0xB8, 0x1C, 0x00, 0x00, 0x00]));
        assert!(r617fj_has(
            R617FJ_CODE[2],
            &[0x8B, 0x15, 0x60, 0x44, 0x5C, 0x00]
        ));
        assert!(r617fj_has(R617FJ_CODE[3], &[0x83, 0xE8, 0x0C]));
        assert!(r617fj_has(
            R617FJ_CODE[3],
            &[0x89, 0x15, 0x54, 0x61, 0x67, 0x00]
        ));
        assert!(r617fj_has(R617FJ_CODE[3], &[0xBB, 0x1E, 0x00, 0x00, 0x00]));
        assert!(r617fj_has(R617FJ_CODE[3], &[0xB8, 0x91, 0x34, 0x59, 0x00]));
        assert!(r617fj_has(
            R617FJ_CODE[4],
            &[0xC7, 0x45, 0xEC, 0x31, 0x99, 0x5A, 0x00]
        ));
        assert!(r617fj_has(
            R617FJ_CODE[4],
            &[0xC7, 0x45, 0xFC, 0x68, 0x00, 0x8B, 0x00]
        ));
        assert!(r617fj_has(
            R617FJ_CODE[4],
            &[0xC7, 0x45, 0xFC, 0x70, 0x07, 0x8B, 0x00]
        ));
        assert!(r617fj_has(R617FJ_CODE[4], &[0xBA, 0x80, 0x01, 0x00, 0x00]));
        assert!(r617fj_has(R617FJ_CODE[4], &[0xBB, 0x08, 0x07, 0x00, 0x00]));
        assert!(r617fj_has(R617FJ_CODE[5], &[0xA1, 0xC8, 0x14, 0x74, 0x00]));
        assert!(r617fj_has(R617FJ_CODE[5], &[0x83, 0x7D, 0xEC, 0x10]));
        assert!(r617fj_has(R617FJ_CODE[5], &[0xC1, 0xFB, 0x10]));
        assert!(r617fj_has(R617FJ_CODE[5], &[0xC1, 0xFA, 0x1F]));
        assert!(r617fj_has(R617FJ_CODE[6], &[0x66, 0x89, 0x50, 0x28]));
        assert!(r617fj_has(R617FJ_CODE[6], &[0x66, 0x89, 0x50, 0x26]));
        assert!(r617fj_has(R617FJ_CODE[6], &[0x66, 0x89, 0x58, 0x2A]));
        assert!(r617fj_has(R617FJ_CODE[6], &[0x66, 0x89, 0x42, 0x2C]));
        assert!(r617fj_has(
            R617FJ_CODE[6],
            &[0x66, 0x8B, 0x80, 0xA2, 0x00, 0x00, 0x00]
        ));
        assert!(r617fj_has(
            R617FJ_CODE[7],
            &[0x69, 0x45, 0xF4, 0xAC, 0x00, 0x00, 0x00]
        ));
        assert!(r617fj_has(
            R617FJ_CODE[7],
            &[0x83, 0xB8, 0x70, 0xBE, 0x67, 0x00, 0xFF]
        ));
        assert!(r617fj_has(R617FJ_CODE[7], &[0xB9, 0xA8, 0x00, 0x00, 0x00]));
        assert!(r617fj_has(
            R617FJ_CODE[8],
            &[0x81, 0xEC, 0x38, 0x01, 0x00, 0x00]
        ));
        assert!(r617fj_has(R617FJ_CODE[8], &[0xBA, 0x80, 0x01, 0x00, 0x00]));
        assert!(r617fj_has(R617FJ_CODE[8], &[0xE8, 0xDD, 0xE6, 0x02, 0x00]));
        assert!(r617fj_has(
            R617FJ_CODE[9],
            &[0xD8, 0x0D, 0xAD, 0x3F, 0x59, 0x00]
        ));
        assert!(r617fj_has(
            R617FJ_CODE[9],
            &[0xD8, 0x0D, 0xB1, 0x3F, 0x59, 0x00]
        ));
        assert!(r617fj_has(R617FJ_CODE[9], &[0x83, 0xF8, 0x04]));
        assert!(r617fj_has(R617FJ_CODE[10], &[0x80, 0xE1, 0xFC]));
        assert!(r617fj_has(R617FJ_CODE[10], &[0x83, 0xC1, 0x03]));
        assert!(r617fj_has(R617FJ_CODE[10], &[0xFF, 0x51, 0x08]));
        assert!(r617fj_has(R617FJ_CODE[10], &[0x83, 0xFE, 0x01]));
        assert!(r617fj_has(R617FJ_CODE[11], &[0x68, 0xC5, 0x51, 0x08, 0xFF]));
        assert!(r617fj_has(R617FJ_CODE[11], &[0x68, 0x5A, 0x1A, 0x0A, 0xFF]));
        assert!(r617fj_has(R617FJ_CODE[11], &[0x83, 0xEA, 0x1E]));
        assert!(r617fj_has(R617FJ_CODE[11], &[0xC1, 0xFA, 0x1F]));
        assert!(r617fj_has(R617FJ_CODE[11], &[0xBB, 0x10, 0x00, 0x00, 0x00]));
        assert!(r617fj_has(R617FJ_CODE[12], &[0xBE, 0x3C, 0x3A, 0x5C, 0x00]));
        assert!(r617fj_has(R617FJ_CODE[12], &[0xB9, 0x09, 0x00, 0x00, 0x00]));
        assert!(r617fj_has(R617FJ_CODE[12], &[0xF3, 0xA5]));
        assert!(r617fj_has(
            R617FJ_CODE[13],
            &[0xC7, 0x45, 0xE8, 0x00, 0x00, 0x80, 0x3F]
        ));
        assert!(r617fj_has(R617FJ_CODE[13], &[0xFF, 0x70, 0x60]));
        assert!(r617fj_has(R617FJ_CODE[13], &[0x89, 0x42, 0x70]));
        assert!(r617fj_has(
            R617FJ_CODE[13],
            &[0x66, 0x89, 0x98, 0x9E, 0x00, 0x00, 0x00]
        ));
        assert!(r617fj_has(
            R617FJ_CODE[13],
            &[0xFF, 0x92, 0x88, 0x00, 0x00, 0x00]
        ));
    }

    #[test]
    fn r617fj_43f790_dump_gated_quaternion_state_machine() {
        assert_eq!(R617FJ_43F790_G8290A0, [0u32; 7]);
        assert_eq!(R617FJ_43F790_G8290B0, [0u32; 7]);

        let mut st = R617fj43f790State {
            mat_2c: [1.0; 9],
            quat_128: [0.0; 4],
            flag_138: 0,
            factor_13c: 0.25,
        };
        let ret = r617fj_43f790(
            &mut st,
            0,
            0,
            |_| [0.5; 4],
            |_, _, _| panic!(),
            |_| panic!(),
        );
        assert_eq!(ret, R617fj43f790Return::Object);
        assert_eq!(st.flag_138, 1);
        assert_eq!(st.quat_128, [0.5; 4]);
        assert_eq!(st.mat_2c, [1.0; 9]);

        let ret = r617fj_43f790(
            &mut st,
            0,
            0,
            |m| {
                assert_eq!(*m, [1.0; 9]);
                [0.0, 0.0, 0.0, 1.0]
            },
            |cur, target, factor| {
                assert_eq!(cur, &[0.5; 4]);
                assert_eq!(target, &[0.0, 0.0, 0.0, 1.0]);
                assert_eq!(factor, 0.25);
                [0.25; 4]
            },
            |q| {
                assert_eq!(q, &[0.25; 4]);
                [2.0; 9]
            },
        );
        assert_eq!(ret, R617fj43f790Return::Matrix);
        assert_eq!(st.quat_128, [0.25; 4]);
        assert_eq!(st.mat_2c, [2.0; 9]);

        // The `==2 && <2` gate clears the flag without slerping.
        st.flag_138 = 1;
        let ret = r617fj_43f790(
            &mut st,
            2,
            0,
            |_| [9.0; 4],
            |_, _, _| panic!(),
            |_| panic!(),
        );
        assert_eq!(ret, R617fj43f790Return::Object);
        assert_eq!(st.flag_138, 0);
        assert_eq!(st.quat_128, [0.25; 4]);

        // g0=2 but g1=2 -> `cmp 2, g1` does not take the jle reset branch.
        st.flag_138 = 1;
        let ret = r617fj_43f790(
            &mut st,
            2,
            2,
            |_| [1.0; 4],
            |_, _, _| [3.0; 4],
            |_| [4.0; 9],
        );
        assert_eq!(ret, R617fj43f790Return::Matrix);
        assert_eq!(st.flag_138, 1);
        assert_eq!(st.quat_128, [3.0; 4]);
        assert_eq!(st.mat_2c, [4.0; 9]);
    }

    #[test]
    fn r617fj_52fd80_dump_scaled_int_and_frame_setup() {
        assert_eq!(R617FJ_52FD80_89A348, [0u16; 7]);
        assert_eq!(R617FJ_52FD80_5C3998, [0u32; 7]);
        assert_eq!(R617FJ_52FD80_59F8EE_BITS, [0x4780_0000; 7]);
        assert_eq!(R617FJ_52FD80_898B28_BITS[0], 0x4090_0000);
        assert_eq!(R617FJ_52FD80_898B28_BITS[5], 0);
        assert_eq!(R617FJ_52FD80_898B28_BITS[6], 0x402C_CCCD);
        assert_eq!(R617FJ_52FD80_89A33C[0], 153_968_416);
        assert_eq!(R617FJ_52FD80_89A33C[5], 0);

        let products = [294_912i32, 294_912, 294_912, 294_912, 294_912, 0, 176_947];
        for i in 0..7 {
            let a = f32::from_bits(R617FJ_52FD80_898B28_BITS[i]);
            let b = f32::from_bits(R617FJ_52FD80_59F8EE_BITS[i]);
            assert_eq!(r617fj_52fd80_k(a, b), products[i], "dump {i}");
        }

        let mut d5 = R617FJ_52FD80_5C3998[0];
        let mut calls = Vec::new();
        let mut seen = (0u32, [0u8; 8]);
        let mut saw_chp = false;
        let ret = r617fj_52fd80(
            0x5A,
            0xBEEF,
            &mut d5,
            4.5,
            65536.0,
            153_968_416,
            |ptr, k, which| calls.push((ptr, k, which)),
            |ptr, bytes, v5, v6, v7| {
                seen = (ptr, bytes);
                assert_eq!(*v5, 0);
                assert_eq!(*v6, 0);
                assert_eq!(*v7, 0.0);
                *v5 = 11;
                *v6 = 22;
                *v7 = 123.6;
            },
            || {},
            |v| {
                saw_chp = true;
                assert_eq!(v, 123.6);
                v.round_ties_even()
            },
        );
        assert_eq!(
            calls,
            vec![(153_968_416, 294_912, 2), (153_968_416, 294_912, 3)]
        );
        assert_eq!(seen.0, 153_968_416);
        assert_eq!(seen.1, [0x5A, 0xBE, 0, 0, 0x5A, 0, 0, 0]);
        assert!(saw_chp);
        assert_eq!(d5, 0);
        assert_eq!(ret, 124);
    }

    #[test]
    fn r617fj_553700_dump_capacity_vtable_and_alloc_failures() {
        assert_eq!(R617FJ_553700_5C4460, [400u32; 7]);
        assert_eq!(R617FJ_553700_5B9A48, [0x005C_59F4u32; 7]);
        assert_eq!(R617FJ_553700_VT_ALLOC, 0x0055_B820);
        assert_eq!(R617FJ_553700_VT_FREE, 0x0055_B750);

        let mut cap = 400u32;
        let mut alloc_seen = Vec::new();
        let mut freed_seen = Vec::new();
        let mut resize_seen = Vec::new();
        let mut fill_seen: Option<(u32, u32, f32, f32, u32, usize)> = None;
        let (rec, trace) = r617fj_553700(
            1,
            0.5,
            0.25,
            7,
            b"abc",
            &mut cap,
            |sz| {
                alloc_seen.push(sz);
                if alloc_seen.len() == 1 {
                    0x1000
                } else {
                    0x2000
                }
            },
            |p| freed_seen.push(p),
            |n| resize_seen.push(n),
            |a1, buf, a2, a3, a4, s, out| {
                fill_seen = Some((a1, buf, a2, a3, a4, s.len()));
                *out = 0.75;
                9
            },
        );
        assert_eq!(rec, 0x1000);
        assert_eq!(cap, 400);
        assert_eq!(alloc_seen, vec![0x1c, 384]);
        assert!(freed_seen.is_empty());
        assert!(resize_seen.is_empty());
        assert_eq!(fill_seen, Some((1, 0x2000, 0.5, 0.25, 7, 3)));
        let r = trace.record.unwrap();
        assert_eq!(r.a1, 1);
        assert_eq!(r.field4, 9);
        assert_eq!(r.buf, 0x2000);
        assert_eq!(r.f12, 0.5);
        assert_eq!(r.f16, 0.25);
        assert_eq!(r.a4, 7);
        assert_eq!(r.f18, 0.75);

        // need = 404 > 400, 404 <= 800 -> grow to 800.
        let mut cap = 400u32;
        let mut alloc_seen = Vec::new();
        let mut resize_seen = Vec::new();
        let s101 = vec![b'a'; 101];
        let (_rec, _trace) = r617fj_553700(
            2,
            0.0,
            0.0,
            0,
            &s101,
            &mut cap,
            |sz| {
                alloc_seen.push(sz);
                0x3000
            },
            |_| {},
            |n| resize_seen.push(n),
            |_, _, _, _, _, _, out| {
                *out = 0.0;
                0
            },
        );
        assert_eq!(cap, 800);
        assert_eq!(resize_seen, vec![800]);
        assert_eq!(alloc_seen, vec![0x1c, 101 << 7]);

        // need = 804 > 2*400 -> grow to 804 exactly.
        let mut cap = 400u32;
        let mut resize_seen = Vec::new();
        let s201 = vec![b'a'; 201];
        let (_rec, _trace) = r617fj_553700(
            3,
            0.0,
            0.0,
            0,
            &s201,
            &mut cap,
            |_| 0x4000,
            |_| {},
            |n| resize_seen.push(n),
            |_, _, _, _, _, _, out| {
                *out = 0.0;
                0
            },
        );
        assert_eq!(cap, 804);
        assert_eq!(resize_seen, vec![804]);

        // Exactly at capacity: no resize.
        let mut cap = 400u32;
        let mut resize_seen = Vec::new();
        let s100 = vec![b'a'; 100];
        let (_rec, _trace) = r617fj_553700(
            4,
            0.0,
            0.0,
            0,
            &s100,
            &mut cap,
            |_| 0x5000,
            |_| {},
            |n| resize_seen.push(n),
            |_, _, _, _, _, _, out| {
                *out = 0.0;
                0
            },
        );
        assert_eq!(cap, 400);
        assert!(resize_seen.is_empty());

        // First allocation returns 0 -> no second allocation, return 0.
        let mut cap = 400u32;
        let mut alloc_seen = Vec::new();
        let (rec, trace) = r617fj_553700(
            5,
            0.0,
            0.0,
            0,
            b"abc",
            &mut cap,
            |sz| {
                alloc_seen.push(sz);
                0
            },
            |_| panic!(),
            |_| {},
            |_, _, _, _, _, _, _| panic!(),
        );
        assert_eq!(rec, 0);
        assert_eq!(alloc_seen, vec![0x1c]);
        assert!(trace.record.is_none());

        // Second allocation fails -> 0x1c record is freed via vtable slot 6.
        let mut cap = 400u32;
        let mut freed_seen = Vec::new();
        let (rec, trace) = r617fj_553700(
            6,
            0.0,
            0.0,
            0,
            b"abc",
            &mut cap,
            |sz| {
                if sz == 0x1c {
                    0x6000
                } else {
                    0
                }
            },
            |p| freed_seen.push(p),
            |_| {},
            |_, _, _, _, _, _, _| panic!(),
        );
        assert_eq!(rec, 0);
        assert_eq!(freed_seen, vec![0x6000]);
        assert!(trace.record.is_none());
    }

    #[test]
    fn r617fj_44faa0_dump_counter_and_conditional_second_draw() {
        assert_eq!(R617FJ_44FAA0_676154, [0u32; 7]);
        assert_eq!(R617FJ_44FAA0_6817F8, [0u32; 7]);
        assert_eq!(R617FJ_44FAA0_6817F0, [0u32; 7]);
        assert_eq!(R617FJ_44FAA0_729284, [1, 1, 1, 1, 1, 0, 1]);
        assert!(R617FJ_44FAA0_681808_ZERO);

        let data = b"abcd\0";
        let a1 = 0x1000u32;
        let mut g = 0u32;
        let mut calls = Vec::new();
        let ret = r617fj_44faa0(
            a1,
            100,
            5,
            true,
            || 15,
            |va| {
                let idx = (va - a1) as usize;
                data[idx..].iter().position(|&c| c == 0).unwrap() as i32
            },
            |c| calls.push(c),
            || 1,
            &mut g,
        );
        assert_eq!(ret, 0);
        assert_eq!(g, 1);
        assert_eq!(
            calls,
            vec![
                R617fj44faa0Call {
                    eax: 0x1001,
                    edx: 100,
                    ebx: 3,
                    ecx: 0x12
                },
                R617fj44faa0Call {
                    eax: 0x0059_3491,
                    edx: 103,
                    ebx: 3,
                    ecx: 0
                },
            ]
        );

        // g=29 -> n=30 -> quotient 1, remainder 0 (<15) -> second draw.
        let mut g = 29u32;
        let mut calls = Vec::new();
        let ret = r617fj_44faa0(
            a1,
            100,
            5,
            true,
            || 16,
            |_| 4,
            |c| calls.push(c),
            || 1,
            &mut g,
        );
        assert_eq!(ret, 1);
        assert_eq!(g, 0);
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[1].edx, 104);

        // g=14 -> n=15 -> remainder 15 (not <15) -> only the first draw.
        let mut g = 14u32;
        let mut calls = Vec::new();
        let ret = r617fj_44faa0(
            a1,
            100,
            5,
            true,
            || 16,
            |_| 4,
            |c| calls.push(c),
            || 1,
            &mut g,
        );
        assert_eq!(ret, 0);
        assert_eq!(g, 15);
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].edx, 100);

        // first_nonzero=false: no measure calls, a2 unchanged.
        let mut g = 15u32;
        let mut calls = Vec::new();
        let ret = r617fj_44faa0(
            a1,
            100,
            5,
            false,
            || 16,
            |_| panic!(),
            |c| calls.push(c),
            || 1,
            &mut g,
        );
        assert_eq!(ret, 0);
        assert_eq!(g, 16);
        assert_eq!(calls.len(), 1);

        // frame_wait()==0: returns 0, counter untouched.
        let mut g = 7u32;
        let mut calls = Vec::new();
        let ret = r617fj_44faa0(
            a1,
            100,
            5,
            true,
            || 16,
            |_| 4,
            |c| calls.push(c),
            || 0,
            &mut g,
        );
        assert_eq!(ret, 0);
        assert_eq!(g, 7);
        assert_eq!(calls.len(), 1);

        // a1==0 short-circuits before touching any helper.
        let mut g = 0u32;
        let ret = r617fj_44faa0(
            0,
            1,
            2,
            true,
            || panic!(),
            |_| panic!(),
            |_| panic!(),
            || panic!(),
            &mut g,
        );
        assert_eq!(ret, 0);
        assert_eq!(g, 0);
    }

    #[test]
    fn r617fj_53db90_dump_player_tables_and_gate_flow() {
        assert_eq!(R617FJ_53DB90_PLAYER1, b"player1\0");
        assert_eq!(R617FJ_53DB90_PLAYER2, b"player2\0");
        assert_eq!(R617FJ_53DB90_TABLE_HEAD[0], 1);
        assert_eq!(R617FJ_53DB90_TABLE_HEAD[1], 6);
        assert_eq!(f32::from_bits(R617FJ_53DB90_TABLE_HEAD[2]), 1.0);
        assert_eq!(R617FJ_53DB90_TABLE_HEAD[3], 0);
        assert_eq!(
            r617fj_53db90_select(0),
            (Some(0x005A_9931), Some(0x008B_0068))
        );
        assert_eq!(
            r617fj_53db90_select(1),
            (Some(0x005A_9939), Some(0x008B_0770))
        );
        assert_eq!(r617fj_53db90_select(2), (None, None));

        let inputs = R617fj53db90Inputs {
            valid: true,
            r53d900: 0xABC,
            r547de0: 1,
            r560530: 2,
            r551720: 77,
        };
        let (ret, ev) = r617fj_53db90(0, Some(0x005A_9931), Some(0x008B_0068), inputs);
        assert_eq!(ret, 77);
        assert_eq!(
            ev,
            vec![
                R617fj53db90Event::Validate(0x005A_9931),
                R617fj53db90Event::Get53d900(0x005A_9931),
                R617fj53db90Event::Check547de0(0xABC),
                R617fj53db90Event::Check560530(0xABC, 2),
                R617fj53db90Event::Chmod(0xABC, 0x180),
                R617fj53db90Event::Reset(0),
                R617fj53db90Event::Finish(0xABC, 0x008B_0068, 0x708),
            ]
        );

        // sub_4C1920(v4)==0 -> stop after validation.
        let mut bad = inputs;
        bad.valid = false;
        let (ret, ev) = r617fj_53db90(1, Some(0x005A_9939), Some(0x008B_0770), bad);
        assert_eq!(ret, 0);
        assert_eq!(ev, vec![R617fj53db90Event::Validate(0x005A_9939)]);

        // Unknown slot: neither table selected.
        let (ret, ev) = r617fj_53db90(2, None, None, inputs);
        assert_eq!(ret, 0);
        assert!(ev.is_empty());

        // v5 NULL gates everything.
        let (ret, ev) = r617fj_53db90(0, Some(0x005A_9931), None, inputs);
        assert_eq!(ret, 0);
        assert!(ev.is_empty());

        // 547DE0(v10)==0 -> skip the 560530/5515C0 checks but still finish.
        let mut no_mid = inputs;
        no_mid.r547de0 = 0;
        let (ret, ev) = r617fj_53db90(0, Some(0x005A_9931), Some(0x008B_0068), no_mid);
        assert_eq!(ret, 77);
        assert!(!ev.iter().any(|e| matches!(
            e,
            R617fj53db90Event::Check560530(..) | R617fj53db90Event::Chmod(..)
        )));
        assert_eq!(ev[2], R617fj53db90Event::Check547de0(0xABC));

        // 560530(v10,2)==0 -> Check event present, no chmod.
        let mut no_chmod = inputs;
        no_chmod.r560530 = 0;
        let (_, ev) = r617fj_53db90(1, Some(0x005A_9939), Some(0x008B_0770), no_chmod);
        assert!(ev.contains(&R617fj53db90Event::Check560530(0xABC, 2)));
        assert!(!ev.iter().any(|e| matches!(e, R617fj53db90Event::Chmod(..))));
    }

    #[test]
    fn r617fj_4a7c40_dump_centre_and_l1_threshold() {
        assert_eq!(R617FJ_4A7C40_7414C8, [0u32; 7]);
        assert_eq!(R617FJ_4A7C40_821B30[0], 365);
        assert_eq!(R617FJ_4A7C40_821B34[0], 460);
        assert_eq!(R617FJ_4A7C40_821B30[5], 359);
        assert_eq!(R617FJ_4A7C40_821B34[5], 202);
        assert_eq!(R617FJ_4A7C40_821B30[6], 56);
        assert_eq!(R617FJ_4A7C40_821B34[6], 103);
        assert_eq!(R617FJ_4A7C40_TABLE0, [0i16; 7]);

        let x = (365i32 << 16) as u32;
        let y = (460i32 << 16) as u32;
        assert!(r617fj_4a7c40(x, y, 0, 0, 365, 460));
        // dx+dy=15 is still inside; 16 is not.
        assert!(r617fj_4a7c40(((365 + 15) << 16) as u32, y, 0, 0, 365, 460));
        assert!(!r617fj_4a7c40(((365 + 16) << 16) as u32, y, 0, 0, 365, 460));
        // table halves are added to the fixed-point centre.
        assert!(r617fj_4a7c40(x, y, 10, -4, 370, 458));
        assert!(r617fj_4a7c40(x, y, 10, -4, 385, 458));
        assert!(!r617fj_4a7c40(x, y, 10, -4, 386, 458));
        // C division truncates toward zero: -3/2 = -1, so x = 365-1 = 364.
        assert!(r617fj_4a7c40(x, y, -3, 0, 379, 460));
        // Low word is sign-extended: 0x9C400000 >> 16 = -25536.
        assert!(!r617fj_4a7c40(0x9C40_0000, y, 0, 0, 365, 460));
    }

    #[test]
    fn r617fj_4ba9c0_copies_fields_and_takes_signed_max() {
        let mut st = R617fj4ba9c0State {
            w_0c: 0x1234,
            w_0e: -7,
            w_90: 10,
            w_b0: 0x7FFF,
            w_a2: -5,
            w_92: 3,
            w_aa: -100,
            w_b2: 7,
            ..Default::default()
        };
        let got = r617fj_4ba9c0(&mut st);
        assert_eq!(st.w_28, 0x1234);
        assert_eq!(st.w_26, -7);
        // 10 + 32767 + 32767 = 65544 = 8 (mod 2^16).
        assert_eq!(st.w_2a, 8);
        assert_eq!(got, 7);
        assert_eq!(st.w_2c, 7);

        // The initial a1[0xA2] can be the maximum itself.
        let mut st = R617fj4ba9c0State {
            w_a2: 100,
            w_92: 3,
            w_aa: -100,
            w_b2: 7,
            ..Default::default()
        };
        assert_eq!(r617fj_4ba9c0(&mut st), 100);
        assert_eq!(st.w_2c, 100);

        // Signed compares, not unsigned: -5 < -1 (0xFFFF > 0xFFFB unsigned).
        let mut st = R617fj4ba9c0State {
            w_a2: -5,
            w_92: -10,
            w_aa: -1,
            w_b2: -7,
            ..Default::default()
        };
        assert_eq!(r617fj_4ba9c0(&mut st), -1i16 as u16);
        assert_eq!(st.w_2c, -1);

        // Wrap: all four at 0x7FFF -> best stays 0x7FFF.
        let mut st = R617fj4ba9c0State {
            w_a2: 0x7FFF,
            w_92: 0x7FFF,
            w_aa: 0x7FFF,
            w_b2: 0x7FFF,
            w_90: -10,
            w_b0: 5,
            ..Default::default()
        };
        assert_eq!(r617fj_4ba9c0(&mut st), 0x7FFF);
        assert_eq!(st.w_2a, 0);
    }

    #[test]
    fn r617fj_450000_dump_table_is_all_free_and_copies_42_dwords() {
        assert_eq!(R617FJ_450000_7C4B80, [1u32; 7]);
        assert_eq!(R617FJ_450000_67BE74, [1u32; 7]);
        assert_eq!(R617FJ_450000_FREE_SLOTS, [60u8; 7]);

        let mut table = [[0xFFFF_FFFFu32; 43]; 60];
        let mut a3 = [0u32; 42];
        a3[0] = 1;
        a3[1] = 0xDEAD_BEEF;
        a3[41] = 41;
        assert_eq!(r617fj_450000(1, 42, &a3, 1, 1, &mut table), 0);
        assert_eq!(table[0][0], 42);
        assert_eq!(&table[0][1..43], &a3[..]);
        assert_eq!(table[1][0], 0xFFFF_FFFF);

        // Existing key: update in place, no new slot consumed.
        a3[1] = 7;
        r617fj_450000(1, 42, &a3, 1, 1, &mut table);
        assert_eq!(table[0][2], 7);
        assert_eq!(table[1][0], 0xFFFF_FFFF);

        // All three guards must hold.
        let snapshot = table;
        r617fj_450000(0, 100, &a3, 1, 1, &mut table);
        assert_eq!(table, snapshot);
        r617fj_450000(1, 100, &a3, 2, 1, &mut table);
        assert_eq!(table, snapshot);
        let mut a3_bad = a3;
        a3_bad[0] = 2;
        r617fj_450000(1, 100, &a3_bad, 1, 1, &mut table);
        assert_eq!(table, snapshot);

        // Slot 0 is now occupied (key 42) -> next new key uses slot 1.
        r617fj_450000(1, 99, &a3, 1, 1, &mut table);
        assert_eq!(table[1][0], 99);
        assert_eq!(&table[1][1..43], &a3[..]);

        // A key that exists is still found after a free slot earlier in the table.
        table[0][0] = 77;
        a3[0] = 1;
        a3[1] = 1234;
        r617fj_450000(1, 77, &a3, 1, 1, &mut table);
        assert_eq!(table[0][0], 77);
        assert_eq!(table[0][2], 1234);
        assert_eq!(table[1][0], 99);
    }

    #[test]
    fn r617fj_471e10_dump_separator_and_delete_sequence() {
        assert_eq!(R617FJ_471E10_SEP, b"\\\0");
        assert_eq!(R617FJ_471E10_WILDCARD, b"*.*\0");

        let (ret, ev) = r617fj_471e10(b"cache", &[b"A.TMP".as_slice(), b"B.TMP".as_slice()], 123);
        assert_eq!(ret, 123);
        assert_eq!(
            ev,
            vec![
                R617fj471e10Event::Chmod(b"cache\\A.TMP".to_vec(), 0x180),
                R617fj471e10Event::Delete(b"cache\\A.TMP".to_vec()),
                R617fj471e10Event::Chmod(b"cache\\B.TMP".to_vec(), 0x180),
                R617fj471e10Event::Delete(b"cache\\B.TMP".to_vec()),
                R617fj471e10Event::Chmod(b"cache".to_vec(), 0x180),
                R617fj471e10Event::RemoveDir(b"cache".to_vec()),
            ]
        );

        // Trailing backslash is not doubled.
        let (_, ev) = r617fj_471e10(b"cache\\", &[b"A.TMP".as_slice()], 0);
        assert_eq!(
            ev[0],
            R617fj471e10Event::Chmod(b"cache\\A.TMP".to_vec(), 0x180)
        );

        // No files: only the chmod + RemoveDirectory tail.
        let (ret, ev) = r617fj_471e10(b"empty", &[], 5);
        assert_eq!(ret, 5);
        assert_eq!(
            ev,
            vec![
                R617fj471e10Event::Chmod(b"empty".to_vec(), 0x180),
                R617fj471e10Event::RemoveDir(b"empty".to_vec()),
            ]
        );

        // Empty template: 4A0540 appends the separator because strlen==0.
        let (_, ev) = r617fj_471e10(b"", &[b"X".as_slice()], 0);
        assert_eq!(ev[0], R617fj471e10Event::Chmod(b"\\X".to_vec(), 0x180));
    }

    #[test]
    fn r617fj_4660e0_dump_class_weights() {
        assert_eq!(R617FJ_4660E0_C0_BITS, [0x3F00_0000u32; 7]);
        assert_eq!(R617FJ_4660E0_C1_BITS, [0x3E80_0000u32; 7]);
        assert_eq!(f32::from_bits(R617FJ_4660E0_C0_BITS[0]), 0.5);
        assert_eq!(f32::from_bits(R617FJ_4660E0_C1_BITS[0]), 0.25);
        assert_eq!(R617FJ_4660E0_7C4CDC, [0u32; 7]);

        let c0 = 0.5f32;
        let c1 = 0.25f32;
        assert_eq!(r617fj_4660e0(0, 64.0, 0.0, 0.125, 0.0, 0.0, c0, c1), 56.0);
        assert_eq!(r617fj_4660e0(1, 64.0, 0.375, 0.125, 0.0, 0.0, c0, c1), 48.0);
        assert_eq!(r617fj_4660e0(2, 64.0, 0.0, 0.0, 0.25, 0.25, c0, c1), 48.0);
        assert_eq!(r617fj_4660e0(3, 64.0, 0.0, 0.0, 0.25, 0.25, c0, c1), 48.0);
        assert_eq!(
            r617fj_4660e0(4, 64.0, 0.375, 0.125, 0.25, 0.25, c0, c1),
            48.0
        );
        assert_eq!(r617fj_4660e0(5, 64.0, 1.0, 2.0, 3.0, 4.0, c0, c1), 64.0);
        assert_eq!(
            r617fj_4660e0(0xFFFF_FFFF, 64.0, 1.0, 2.0, 3.0, 4.0, c0, c1),
            64.0
        );

        let got = r617fj_4660e0(1, 100.0, 0.1, 0.2, 0.0, 0.0, 0.5, 0.25);
        let want = 100.0f64 - (0.1f32 as f64 + 0.2f32 as f64) * 0.5 * 100.0;
        assert!((got as f64 - want).abs() <= 1e-4);
        let got = r617fj_4660e0(4, 100.0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.25);
        let want = 100.0f64
            - (0.1f32 as f64 + 0.2f32 as f64 + 0.3f32 as f64 + 0.4f32 as f64) * 0.25 * 100.0;
        assert!((got as f64 - want).abs() <= 1e-4);
    }

    #[test]
    fn r617fj_56f680_stack_threshold_and_record_copy() {
        let one = r617fj_56f680(
            &[R617fj56f680Record {
                flags: 0x10,
                len: 5,
                src: 0x1111,
            }],
            |_| panic!(),
            |_, _, _, _| panic!(),
        );
        assert_eq!(one.dest, R617fj56f680Dest::Direct(0x1111));
        assert_eq!(one.total, 0x15);
        assert!(one.copies.is_empty());

        let recs = [
            R617fj56f680Record {
                flags: 0x10,
                len: 4,
                src: 0xA0,
            },
            R617fj56f680Record {
                flags: 1,
                len: 6,
                src: 0xB0,
            },
        ];
        let mut seen = Vec::new();
        let out = r617fj_56f680(
            &recs,
            |req| {
                assert_eq!(req, 12);
                100
            },
            |src, dst, len, idx| seen.push((src, dst, len, idx)),
        );
        assert_eq!(out.dest, R617fj56f680Dest::StackBuf);
        assert_eq!(out.total, 10 | 0x11);
        assert_eq!(seen, vec![(0xA0, 0, 4, 0), (0xB0, 4, 6, 1)]);
        assert_eq!(out.copies, vec![(0xA0, 0, 4, 0), (0xB0, 4, 6, 1)]);

        // required == available -> NULL, but the copy loop still runs.
        let mut seen = Vec::new();
        let out = r617fj_56f680(
            &recs,
            |req| req,
            |src, dst, len, idx| seen.push((src, dst, len, idx)),
        );
        assert_eq!(out.dest, R617fj56f680Dest::Null);
        assert_eq!(seen.len(), 2);
        assert_eq!(seen[1], (0xB0, 4, 6, 1));

        // Round up to a dword: total_len 5 -> 8.
        let recs = [
            R617fj56f680Record {
                flags: 0,
                len: 2,
                src: 1,
            },
            R617fj56f680Record {
                flags: 0,
                len: 3,
                src: 2,
            },
        ];
        let out = r617fj_56f680(
            &recs,
            |req| {
                assert_eq!(req, 8);
                9
            },
            |_, _, _, _| {},
        );
        assert_eq!(out.dest, R617fj56f680Dest::StackBuf);
        assert_eq!(out.total, 5);
    }

    #[test]
    fn r617fj_4bcc10_threshold_colors_and_three_slices() {
        assert_eq!(R617FJ_4BCC10_COLOR_A, (-16_231_995i32) as u32);
        assert_eq!(R617FJ_4BCC10_COLOR_B, (-16_115_110i32) as u32);
        assert_eq!(R617FJ_4BCC10_COLOR_A, 0xFF08_51C5);
        assert_eq!(R617FJ_4BCC10_COLOR_B, 0xFF0A_1A5A);

        for a4 in [20, 29, 30, 31] {
            let (ret, tr) = r617fj_4bcc10(10, 20, 33, a4, 999);
            assert_eq!(ret, 33);
            assert!(tr.draws.is_empty(), "a4={a4}");
            assert_eq!(tr.text, None);
        }

        let (ret, tr) = r617fj_4bcc10(10, 20, 33, 32, 999);
        assert_eq!(ret, 33);
        assert_eq!(
            tr.draws,
            vec![
                R617fj4bcc10Draw {
                    x: 10,
                    y: 20,
                    w: 15,
                    h: 16,
                    colors: [R617FJ_4BCC10_COLOR_A; 4],
                },
                R617fj4bcc10Draw {
                    x: 10,
                    y: 35,
                    w: 1,
                    h: 16,
                    colors: [
                        R617FJ_4BCC10_COLOR_A,
                        R617FJ_4BCC10_COLOR_A,
                        R617FJ_4BCC10_COLOR_B,
                        R617FJ_4BCC10_COLOR_B,
                    ],
                },
                R617fj4bcc10Draw {
                    x: 10,
                    y: 36,
                    w: 1,
                    h: 16,
                    colors: [
                        R617FJ_4BCC10_COLOR_B,
                        R617FJ_4BCC10_COLOR_B,
                        R617FJ_4BCC10_COLOR_A,
                        R617FJ_4BCC10_COLOR_A,
                    ],
                },
            ]
        );
        assert_eq!(tr.text, Some((999, 10, 36)));

        // a4=50 -> (50-30)/2 = 10 -> two 10-wide slices at y=35 and y=45.
        let (_, tr) = r617fj_4bcc10(10, 20, 33, 50, 999);
        assert_eq!(tr.draws.len(), 3);
        assert_eq!(tr.draws[1].w, 10);
        assert_eq!(tr.draws[1].y, 35);
        assert_eq!(tr.draws[2].w, 10);
        assert_eq!(tr.draws[2].y, 45);
        assert_eq!(tr.text, Some((999, 10, 54)));

        // a4=33 -> (3)/2 = 1.
        let (_, tr) = r617fj_4bcc10(1, 2, 3, 33, 4);
        assert_eq!(tr.draws.len(), 3);
        assert_eq!(tr.draws[1].w, 1);
    }

    #[test]
    fn r617fj_4e9b50_generates_normalized_frame_and_dump_identity() {
        let ident = r617fj_4e9b50_identity();
        for i in 0..9 {
            assert_eq!(ident[i].to_bits(), R617FJ_4E9B50_IDENTITY_BITS[i]);
        }
        assert_eq!(ident[0], 1.0);
        assert_eq!(ident[1], 0.0);
        assert_eq!(ident[4], 1.0);
        assert_eq!(ident[8], 1.0);

        let p = [2.0f32, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 2.0, 1.0];
        let got = r617fj_4e9b50(&p);
        assert_eq!(got, [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 1.0, 0.0]);

        // Non-unit edges: u=(3,0,0), v=(0,4,0), w=(0,0,12) -> same frame.
        let q = [4.0f32, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 5.0, 1.0];
        let got = r617fj_4e9b50(&q);
        let want = [1.0f32, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 1.0, 0.0];
        for i in 0..9 {
            r617fj_close(got[i], want[i], 1e-6);
        }

        // Zero u -> identity fallback.
        let got = r617fj_4e9b50(&[0.0; 9]);
        assert_eq!(got, ident);
        // Collinear: w == 0 -> identity fallback.
        let got = r617fj_4e9b50(&[1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0]);
        assert_eq!(got, ident);
    }

    #[test]
    fn r617fj_4b9450_quantized_step_and_dump_mode_flag() {
        assert_eq!(R617FJ_4B9450_729284, [1, 1, 1, 1, 1, 0, 1]);

        let mut st = R617fj4b9450State {
            f60: 60.0,
            f70: 0.0,
            dword_9e: 0x0005_0000,
            has_callback: true,
        };
        let mut called = false;
        let mut seen_t = 0.0f32;
        let ret = r617fj_4b9450(
            &mut st,
            50,
            123,
            |_| 100,
            |base, t| {
                seen_t = t;
                base * t
            },
            |_| 10,
            |_| 20,
            || called = true,
        );
        assert_eq!(ret, 123);
        assert_eq!(seen_t, 0.5);
        assert_eq!(st.f70, 30.0);
        assert_eq!(st.dword_9e, 0x0005_001C);
        assert!(called);

        // a2 > count -> factor 1.0.
        st.f60 = 60.0;
        st.f70 = 0.0;
        st.dword_9e = 0;
        st.has_callback = false;
        let mut called = false;
        let mut seen_t = 0.0f32;
        let ret = r617fj_4b9450(
            &mut st,
            150,
            7,
            |_| 100,
            |base, t| {
                seen_t = t;
                base * t
            },
            |_| 0,
            |_| 10,
            || called = true,
        );
        assert_eq!(ret, 7);
        assert_eq!(seen_t, 1.0);
        assert_eq!(st.f70, 60.0);
        assert!(!called);

        // a2 < 0: 4B945F xors edx to 0 and 4B9260 restores edx, so the
        // negative path passes 0.0 as the factor.
        let mut seen_t = 1.0f32;
        let ret = r617fj_4b9450(
            &mut st,
            -1,
            9,
            |_| 100,
            |base, t| {
                seen_t = t;
                base * t
            },
            |_| 10,
            |_| 20,
            || panic!(),
        );
        assert_eq!(ret, 9);
        assert_eq!(seen_t, 0.0);
        assert_eq!(st.f70, 0.0);

        // old_hi = -1, C division -1/2 == 0 (trunc), not -1.
        st.dword_9e = 0xFFFF_0000;
        r617fj_4b9450(
            &mut st,
            50,
            0,
            |_| 100,
            |base, t| base * t,
            |_| 10,
            |_| 20,
            || {},
        );
        assert_eq!(st.dword_9e & 0xFFFF, 30);
        assert_eq!(st.dword_9e >> 16, 0xFFFF);

        // old_hi = -2 -> -2/2 = -1 -> 10+20-(-1) = 31.
        st.dword_9e = 0xFFFE_0000;
        r617fj_4b9450(
            &mut st,
            50,
            0,
            |_| 100,
            |base, t| base * t,
            |_| 10,
            |_| 20,
            || {},
        );
        assert_eq!(st.dword_9e & 0xFFFF, 31);
    }
}
