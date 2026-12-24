//! Round 622 Batch GV -- dump-numeric alignment of 14 T1 functions (143-146 B).
//!
//! Evidence: every code byte, direct `call rel32` target and immediate below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! 13/14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`);
//! `sub_51C550` is identical in 6/7 and the `pause` dump carries a 6-byte
//! `E9 rel32` detour at its entry (`R622GV_51C550_PAUSE_HOOK`).
//! The dump globals/tables/strings quoted in the tests were read through the same kit.

#![allow(dead_code)]

pub const R622GV_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R622GV_NAMES: [&str; 14] = [
    "sub_518480",
    "sub_55B0A0",
    "sub_56CD40",
    "sub_57CCA0",
    "sub_503160",
    "sub_517C50",
    "sub_52C410",
    "sub_466D50",
    "sub_475590",
    "sub_49D9F0",
    "sub_436980",
    "sub_4C6250",
    "sub_51C550",
    "sub_548980",
];

pub const R622GV_EAS: [u32; 14] = [
    0x00518480, 0x0055B0A0, 0x0056CD40, 0x0057CCA0, 0x00503160, 0x00517C50, 0x0052C410, 0x00466D50,
    0x00475590, 0x0049D9F0, 0x00436980, 0x004C6250, 0x0051C550, 0x00548980,
];

pub const R622GV_SIZES: [u16; 14] = [
    143, 143, 143, 143, 144, 144, 144, 145, 145, 145, 146, 146, 146, 146,
];

pub const R622GV_CODE_SHA256: [&str; 14] = [
    "42141333c9d78fab198defee7a07a3db2964738af6c3018ef35cf47310edca43",
    "2cb503cb94e0a86471642020dcf45cf372e3a2726b95d08176e9700419b5b438",
    "e501195a23e1f607ab802fac2e46d68791bf6f4bed92adf83a5815e68b21565c",
    "53757c8326d911ce52aadda27ed0a0216ce879bf73f5235469e42a9327a0b5b0",
    "40b8086a92d4233900be99e95fc47f4411311f2603e0edc729856085cac6f45e",
    "a7ae4d83a1cede7feb798ce62dbae34a23ad84f7a3b158cab2d9e0929562f4cc",
    "9fd194a5369453ab8d6b8938c1b6b3f1dae1e9042929427261194167c2257d92",
    "5321beef1482aa0bd61335927f9efe474ecb16ccd1a8752a60752127f27aef91",
    "336b070d946572b40603cc97e7fc6087ffefdcab57d0418c41746c3e254e905e",
    "a5e8ad80366d9169f7afb4bc79876c1a4ee18961bf6d82ad1b75a42d16b61f8d",
    "cec4813389b2f4ee530f62253b8afccc393241a04d96f287a9ca339629a41922",
    "2b63645b020ea097adaabb1999f310d183bdd062bad46a7b0b2d85fcb992195e",
    "233e62298eb4f795325152761cafb9cc2b98874379174c0c42c62638e62e0f7b",
    "4e32d17072d7a688aa6b2bb98709527f5cc719e55fcc2ee91506ca31aff304db",
];

pub const R622GV_CODE_FNV64: [u64; 14] = [
    0xDA1A1C8D95FCBE83,
    0xE8AC0AF4C5674FCC,
    0x415AF6AC47210700,
    0xAF072FAC207D60C1,
    0x54BB3C154EDADE54,
    0xE1377D3B87F853A0,
    0x571126C4484F8687,
    0xCFF58E74112105FD,
    0xCC0F230BA1F616A5,
    0xCA46FA04B1199CC7,
    0x345704941BEE6330,
    0x458D0425FB90D2BD,
    0x45FB7D569F87FB0A,
    0x2C8F798DBBD43344,
];

pub const R622GV_CODE: [&[u8]; 14] = [
    &[
        0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x48, 0x89, 0x45, 0xFC, 0x31,
        0xD2, 0x89, 0x55, 0xF8, 0x83, 0x3D, 0x90, 0x36, 0x85, 0x00, 0x00, 0x75, 0x09, 0x83, 0x3D,
        0x8C, 0x36, 0x85, 0x00, 0x00, 0x74, 0x61, 0xBB, 0x40, 0x00, 0x00, 0x00, 0x8D, 0x45, 0xB8,
        0x31, 0xD2, 0xE8, 0x5C, 0xE7, 0x02, 0x00, 0x8B, 0x75, 0xFC, 0xB9, 0x40, 0x00, 0x00, 0x00,
        0x8D, 0x7D, 0xB8, 0x83, 0xC6, 0x04, 0x57, 0x89, 0xC8, 0xC1, 0xE9, 0x02, 0xF2, 0xA5, 0x8A,
        0xC8, 0x80, 0xE1, 0x03, 0xF2, 0xA4, 0x5F, 0x8D, 0x45, 0xB8, 0x50, 0xFF, 0x15, 0x7C, 0x5F,
        0x82, 0x00, 0x83, 0xC4, 0x04, 0x89, 0x45, 0xF8, 0x8D, 0x45, 0xB8, 0x50, 0xFF, 0x15, 0x84,
        0x5F, 0x82, 0x00, 0x83, 0xC4, 0x04, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xFC, 0x83, 0x78, 0x54,
        0x00, 0x74, 0x0B, 0x8B, 0x45, 0xF8, 0x31, 0xD2, 0x8B, 0x75, 0xFC, 0xFF, 0x56, 0x54, 0x89,
        0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x83, 0x3D, 0x60, 0x43, 0x5C, 0x00, 0x00, 0x75, 0x0C, 0x85, 0xC0, 0x74,
        0x6C, 0x89, 0xC3, 0x89, 0x1D, 0x60, 0x43, 0x5C, 0x00, 0x85, 0xC0, 0x75, 0x05, 0xA1, 0x60,
        0x43, 0x5C, 0x00, 0x50, 0x6A, 0x01, 0x6A, 0x00, 0x2E, 0xFF, 0x15, 0xD4, 0xF4, 0x58, 0x00,
        0xA3, 0x40, 0xD6, 0x9E, 0x00, 0x2E, 0xFF, 0x15, 0x70, 0xF5, 0x58, 0x00, 0x3D, 0xB7, 0x00,
        0x00, 0x00, 0x75, 0x36, 0x8B, 0x0D, 0x60, 0x43, 0x5C, 0x00, 0x51, 0x6A, 0x00, 0x2E, 0xFF,
        0x15, 0x98, 0xF7, 0x58, 0x00, 0x89, 0xC3, 0x85, 0xC0, 0x74, 0x12, 0x6A, 0x09, 0x50, 0x2E,
        0xFF, 0x15, 0x00, 0xF8, 0x58, 0x00, 0x53, 0x2E, 0xFF, 0x15, 0xF0, 0xF7, 0x58, 0x00, 0x83,
        0x3D, 0x78, 0x59, 0x5C, 0x00, 0x00, 0x74, 0x15, 0xE8, 0x87, 0xE7, 0xFF, 0xFF, 0x31, 0xC0,
        0x5A, 0x59, 0x5B, 0xC3, 0x8B, 0x1D, 0x3C, 0xD6, 0x9E, 0x00, 0x8B, 0x1B, 0xEB, 0x8C, 0xB8,
        0x01, 0x00, 0x00, 0x00, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x56, 0x57, 0x55, 0x83, 0xEC, 0x14, 0x89, 0x04, 0x24, 0x89, 0x54, 0x24, 0x04, 0x89, 0xCF,
        0xF7, 0xC3, 0x00, 0x00, 0x00, 0xFF, 0x74, 0x6E, 0x8B, 0x04, 0x24, 0xBD, 0x08, 0x00, 0x00,
        0x00, 0x89, 0x5C, 0x24, 0x08, 0x31, 0xF6, 0x89, 0x44, 0x24, 0x0C, 0x8B, 0x44, 0x24, 0x08,
        0x89, 0xF1, 0x89, 0xFB, 0x89, 0xEA, 0xE8, 0xD8, 0xFC, 0xFF, 0xFF, 0x8B, 0x5C, 0x24, 0x0C,
        0x4D, 0x46, 0x8D, 0x53, 0x04, 0x89, 0x03, 0x89, 0x54, 0x24, 0x0C, 0x83, 0xFE, 0x07, 0x7E,
        0xDD, 0x8B, 0x04, 0x24, 0xBD, 0x07, 0x00, 0x00, 0x00, 0x31, 0xF6, 0x89, 0x44, 0x24, 0x10,
        0x8B, 0x5C, 0x24, 0x04, 0x89, 0xF1, 0x89, 0xEA, 0x89, 0xF8, 0xE8, 0xA7, 0xFC, 0xFF, 0xFF,
        0x8B, 0x5C, 0x24, 0x10, 0x4D, 0x46, 0x8D, 0x4B, 0x04, 0x89, 0x43, 0x20, 0x89, 0x4C, 0x24,
        0x10, 0x83, 0xFE, 0x07, 0x7E, 0xDC, 0x83, 0xC4, 0x14, 0x5D, 0x5F, 0x5E, 0xC3, 0x89, 0xCB,
        0x81, 0xE3, 0xFF, 0xFF, 0xFF, 0x00, 0xEB, 0x88,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xC6, 0x89, 0xC5, 0x8B, 0x00, 0x25, 0xFF, 0x00,
        0x00, 0x00, 0xA8, 0x80, 0x75, 0x09, 0x89, 0xE8, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
        0x8D, 0x7E, 0x10, 0x89, 0xF8, 0xE8, 0x68, 0x10, 0xFF, 0xFF, 0x8D, 0x50, 0x10, 0x31, 0xDB,
        0xB8, 0x7C, 0xB4, 0x5A, 0x00, 0xE8, 0xB9, 0x8C, 0xFC, 0xFF, 0xBB, 0x10, 0x00, 0x00, 0x00,
        0x89, 0xC1, 0x89, 0xC5, 0x89, 0xC2, 0x89, 0xF0, 0xE8, 0x77, 0xB9, 0xFC, 0xFF, 0x8D, 0x51,
        0x10, 0x89, 0xF8, 0xE8, 0x7D, 0x0F, 0xFF, 0xFF, 0x8B, 0x01, 0xC6, 0x01, 0x00, 0x83, 0xE0,
        0x7F, 0x8B, 0x11, 0x09, 0xC2, 0x89, 0x11, 0x8B, 0x06, 0xC1, 0xF8, 0x08, 0x85, 0xC0, 0x74,
        0xAB, 0x29, 0xCE, 0x89, 0xD3, 0x01, 0xF0, 0x81, 0xE3, 0xFF, 0x00, 0x00, 0x00, 0x25, 0xFF,
        0xFF, 0xFF, 0x00, 0x89, 0xDE, 0xC1, 0xE0, 0x08, 0x89, 0x19, 0x09, 0xC6, 0x89, 0x31, 0x89,
        0xE8, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x70, 0x89, 0x45, 0xFC, 0x89, 0x55, 0xF4,
        0xB9, 0x19, 0x00, 0x00, 0x00, 0x8D, 0x7D, 0x90, 0xBE, 0x28, 0x86, 0x82, 0x00, 0xF3, 0xA5,
        0x31, 0xD2, 0x89, 0x55, 0xF8, 0xEB, 0x06, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x8B, 0x55,
        0xF8, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0x83, 0x3C, 0x85, 0x14, 0xD4,
        0x5B, 0x00, 0x00, 0x74, 0x46, 0x8B, 0x55, 0xF8, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00,
        0x01, 0xD0, 0x8B, 0x04, 0x85, 0x16, 0xD4, 0x5B, 0x00, 0xC1, 0xF8, 0x10, 0x50, 0x68, 0x86,
        0xBE, 0x59, 0x00, 0x8D, 0x45, 0x90, 0x50, 0xE8, 0xBA, 0x2C, 0x04, 0x00, 0x83, 0xC4, 0x0C,
        0x8B, 0x45, 0xFC, 0x8D, 0x55, 0x90, 0xE8, 0xFC, 0x91, 0x04, 0x00, 0x85, 0xC0, 0x74, 0xAD,
        0x8B, 0x45, 0xF8, 0x8B, 0x55, 0xF4, 0x89, 0x02, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x02,
        0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x14, 0x05, 0x00, 0x00, 0x89,
        0x45, 0xFC, 0x31, 0xD2, 0x89, 0x55, 0xF8, 0xBB, 0x0C, 0x05, 0x00, 0x00, 0x8D, 0x85, 0xEC,
        0xFA, 0xFF, 0xFF, 0xE8, 0x9A, 0xEF, 0x02, 0x00, 0x8B, 0x75, 0xFC, 0x8D, 0xBD, 0xF0, 0xFA,
        0xFF, 0xFF, 0x83, 0xC6, 0x08, 0x57, 0x8A, 0x06, 0x88, 0x07, 0x3C, 0x00, 0x74, 0x10, 0x8A,
        0x46, 0x01, 0x83, 0xC6, 0x02, 0x88, 0x47, 0x01, 0x83, 0xC7, 0x02, 0x3C, 0x00, 0x75, 0xE8,
        0x5F, 0x6A, 0x00, 0x6A, 0x00, 0x8D, 0x85, 0xEC, 0xFA, 0xFF, 0xFF, 0x50, 0x68, 0xF5, 0xE9,
        0x59, 0x00, 0x8B, 0x0D, 0xE4, 0x35, 0x85, 0x00, 0x51, 0xFF, 0x15, 0xB4, 0x5E, 0x82, 0x00,
        0x83, 0xC4, 0x14, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xFC, 0x83, 0x78, 0x54, 0x00, 0x74, 0x0F,
        0x8B, 0x45, 0xF8, 0x8D, 0x95, 0xEC, 0xFA, 0xFF, 0xFF, 0x8B, 0x75, 0xFC, 0xFF, 0x56, 0x54,
        0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x31, 0xD2, 0x89, 0x55, 0xF4,
        0x89, 0x55, 0xF4, 0xEB, 0x06, 0x8B, 0x45, 0xF4, 0xFF, 0x45, 0xF4, 0x8B, 0x45, 0xF4, 0x3B,
        0x05, 0x04, 0x14, 0x74, 0x00, 0x7D, 0x61, 0x6A, 0x02, 0x8B, 0x55, 0xF4, 0x6A, 0x28, 0x31,
        0xC9, 0x31, 0xDB, 0x31, 0xC0, 0xE8, 0xE9, 0x95, 0xF7, 0xFF, 0x89, 0x45, 0xFC, 0x8B, 0x7D,
        0xFC, 0x85, 0xFF, 0x74, 0xD3, 0x83, 0x3D, 0xEC, 0x4B, 0x7C, 0x00, 0x01, 0x7F, 0x07, 0xB8,
        0x01, 0x00, 0x00, 0x00, 0xEB, 0x37, 0x31, 0xD2, 0x89, 0x55, 0xF8, 0xEB, 0x06, 0x8B, 0x45,
        0xF8, 0xFF, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x08, 0x7D, 0xB0, 0x8B, 0x45, 0xFC, 0x8B, 0x80,
        0x18, 0x02, 0x00, 0x00, 0x8B, 0x40, 0x68, 0x8B, 0x04, 0x45, 0x6A, 0x65, 0x82, 0x00, 0xC1,
        0xF8, 0x10, 0x3B, 0x45, 0xF8, 0x75, 0xD9, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x02, 0x31,
        0xC0, 0x89, 0xEC, 0x5D, 0x5F, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x00, 0x01, 0x00, 0x00, 0x31, 0xC0,
        0x8D, 0xBD, 0x00, 0xFF, 0xFF, 0xFF, 0xE8, 0x66, 0x5C, 0x09, 0x00, 0x89, 0xC6, 0x57, 0x8A,
        0x06, 0x88, 0x07, 0x3C, 0x00, 0x74, 0x10, 0x8A, 0x46, 0x01, 0x83, 0xC6, 0x02, 0x88, 0x47,
        0x01, 0x83, 0xC7, 0x02, 0x3C, 0x00, 0x75, 0xE8, 0x5F, 0x8D, 0xBD, 0x00, 0xFF, 0xFF, 0xFF,
        0x29, 0xC9, 0x49, 0x31, 0xC0, 0xF2, 0xAE, 0xF7, 0xD1, 0x49, 0x68, 0x00, 0x01, 0x00, 0x00,
        0x30, 0xE4, 0x68, 0x68, 0x60, 0x68, 0x00, 0x88, 0xA4, 0x29, 0xFF, 0xFE, 0xFF, 0xFF, 0xFF,
        0x15, 0x84, 0x60, 0x82, 0x00, 0x83, 0xC4, 0x08, 0x31, 0xC0, 0xE8, 0x17, 0x5C, 0x09, 0x00,
        0x50, 0x8D, 0x85, 0x00, 0xFF, 0xFF, 0xFF, 0x50, 0xE8, 0x7A, 0x6C, 0x0E, 0x00, 0x50, 0x68,
        0x20, 0x40, 0x59, 0x00, 0x68, 0x68, 0x61, 0x68, 0x00, 0xE8, 0xAA, 0xF0, 0x0D, 0x00, 0x83,
        0xC4, 0x14, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x8B,
        0x45, 0xF4, 0x31, 0xDB, 0x31, 0xD2, 0xE8, 0xEE, 0x28, 0x0D, 0x00, 0x8B, 0x4D, 0xF4, 0xBB,
        0x01, 0x00, 0x00, 0x00, 0xBA, 0x04, 0x00, 0x00, 0x00, 0x8D, 0x45, 0xFC, 0xE8, 0x51, 0x2A,
        0x0D, 0x00, 0x83, 0xF8, 0x01, 0x74, 0x07, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x50, 0x8B,
        0x4D, 0xF4, 0x8B, 0x45, 0xF8, 0xBB, 0x01, 0x00, 0x00, 0x00, 0xBA, 0x04, 0x00, 0x00, 0x00,
        0x05, 0x28, 0x03, 0x00, 0x00, 0xE8, 0x2B, 0x2A, 0x0D, 0x00, 0x8B, 0x4D, 0xF4, 0x8B, 0x45,
        0xF8, 0xBB, 0x01, 0x00, 0x00, 0x00, 0xBA, 0x08, 0x00, 0x00, 0x00, 0x05, 0x70, 0x03, 0x00,
        0x00, 0xE8, 0x11, 0x2A, 0x0D, 0x00, 0x8B, 0x4D, 0xF4, 0x8B, 0x45, 0xF8, 0xBB, 0x01, 0x00,
        0x00, 0x00, 0xBA, 0x04, 0x00, 0x00, 0x00, 0x05, 0x24, 0x03, 0x00, 0x00, 0xE8, 0xF7, 0x29,
        0x0D, 0x00, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x31, 0xD2, 0x89, 0x55, 0xF4, 0x89, 0x55, 0xF8,
        0xA1, 0x98, 0x39, 0x5C, 0x00, 0x89, 0x45, 0xFC, 0xC7, 0x05, 0x98, 0x39, 0x5C, 0x00, 0x10,
        0x00, 0x00, 0x00, 0x89, 0x55, 0xF4, 0xEB, 0x28, 0x8B, 0x45, 0xF4, 0xC1, 0xE0, 0x04, 0x8B,
        0x80, 0x90, 0x84, 0x5B, 0x00, 0xE8, 0x69, 0x51, 0x0B, 0x00, 0x8B, 0x45, 0xF4, 0xC1, 0xE0,
        0x04, 0x8B, 0x80, 0x90, 0x84, 0x5B, 0x00, 0xE8, 0xE8, 0x50, 0x0B, 0x00, 0x8B, 0x45, 0xF4,
        0xFF, 0x45, 0xF4, 0x83, 0x7D, 0xF4, 0x02, 0x7D, 0x25, 0x8B, 0x45, 0xF4, 0xC1, 0xE0, 0x04,
        0x83, 0xB8, 0x90, 0x84, 0x5B, 0x00, 0x00, 0x74, 0x0F, 0x8B, 0x45, 0xF4, 0xC1, 0xE0, 0x04,
        0x83, 0xB8, 0x88, 0x84, 0x5B, 0x00, 0x00, 0x75, 0xB4, 0xC7, 0x45, 0xF8, 0x01, 0x00, 0x00,
        0x00, 0x83, 0x7D, 0xF8, 0x00, 0x74, 0x05, 0xE8, 0x7C, 0xFE, 0xFF, 0xFF, 0x8B, 0x45, 0xFC,
        0xA3, 0x98, 0x39, 0x5C, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x89, 0x45, 0xEC, 0x89, 0x55, 0xF0,
        0x8B, 0x55, 0xF0, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0xC1, 0xE0, 0x03,
        0x89, 0xC2, 0xC1, 0xE0, 0x06, 0x29, 0xD0, 0x8B, 0x80, 0x74, 0x0B, 0x5E, 0x00, 0x89, 0x45,
        0xF8, 0x8B, 0x55, 0xF0, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0xC1, 0xE0,
        0x03, 0x89, 0xC2, 0xC1, 0xE0, 0x06, 0x29, 0xD0, 0x8B, 0x80, 0x78, 0x0B, 0x5E, 0x00, 0x89,
        0x45, 0xF4, 0xFF, 0x4D, 0xF8, 0x83, 0x7D, 0xF8, 0xFF, 0x74, 0x35, 0x8B, 0x45, 0xF4, 0x89,
        0x45, 0xFC, 0x8B, 0x45, 0xF4, 0x66, 0x8B, 0x40, 0x0C, 0x25, 0xFF, 0xFF, 0x00, 0x00, 0x50,
        0x8B, 0x45, 0xFC, 0x8B, 0x58, 0x08, 0x8B, 0x45, 0xFC, 0x8B, 0x70, 0x04, 0x53, 0x8B, 0x45,
        0xFC, 0x56, 0x8B, 0x38, 0x57, 0x8B, 0x45, 0xEC, 0xE8, 0x0B, 0xB5, 0x0A, 0x00, 0x83, 0x45,
        0xF4, 0x10, 0xEB, 0xC2, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0xBA, 0x0D, 0x00, 0x00, 0x00, 0xB8, 0x3C, 0x00, 0x00, 0x00,
        0x31, 0xDB, 0xE8, 0x2A, 0x5D, 0x03, 0x00, 0xE8, 0xD5, 0xE3, 0xFA, 0xFF, 0xE8, 0x30, 0xCA,
        0xFF, 0xFF, 0xA1, 0xF0, 0x4B, 0x7C, 0x00, 0xE8, 0xC4, 0x12, 0x08, 0x00, 0x31, 0xC0, 0x31,
        0xD2, 0xE8, 0xED, 0xEF, 0x08, 0x00, 0xE8, 0x88, 0x6D, 0x08, 0x00, 0xA1, 0xF4, 0x4B, 0x7C,
        0x00, 0x89, 0x15, 0xE8, 0x4B, 0x7C, 0x00, 0x83, 0xF8, 0x04, 0x77, 0x28, 0xFF, 0x24, 0x85,
        0x30, 0x62, 0x4C, 0x00, 0xE8, 0x0C, 0xDF, 0xFF, 0xFF, 0xEB, 0x1A, 0xE8, 0x85, 0xE8, 0xFF,
        0xFF, 0xEB, 0x13, 0xE8, 0x0E, 0xE3, 0xFF, 0xFF, 0xEB, 0x0C, 0xE8, 0x77, 0xF7, 0xFF, 0xFF,
        0xEB, 0x05, 0xE8, 0x80, 0xEC, 0xFF, 0xFF, 0xA1, 0xE4, 0x4C, 0x7C, 0x00, 0xE8, 0x76, 0x60,
        0x06, 0x00, 0xA3, 0x28, 0x4B, 0x7C, 0x00, 0xA3, 0x14, 0x3C, 0x7C, 0x00, 0xB8, 0x04, 0x3C,
        0x7C, 0x00, 0xE8, 0x62, 0x0C, 0x00, 0x00, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x52, 0x56, 0x55, 0x89, 0xE5, 0x83, 0x3D, 0x70, 0x5D, 0x82, 0x00, 0x00, 0x75, 0x09,
        0x83, 0x3D, 0x20, 0x3B, 0x85, 0x00, 0x00, 0x74, 0x75, 0x83, 0x3D, 0xEC, 0x4B, 0x7C, 0x00,
        0x01, 0x7E, 0x13, 0x31, 0xF6, 0x89, 0x35, 0x40, 0x3B, 0x85, 0x00, 0x89, 0x35, 0x20, 0x3B,
        0x85, 0x00, 0x5D, 0x5E, 0x5A, 0x59, 0xC3, 0x83, 0x3D, 0xE4, 0x4B, 0x7C, 0x00, 0x00, 0x74,
        0x05, 0x5D, 0x5E, 0x5A, 0x59, 0xC3, 0xE8, 0xB9, 0x85, 0xF8, 0xFF, 0xE8, 0xC4, 0xA0, 0xFA,
        0xFF, 0xBA, 0x01, 0x00, 0x00, 0x00, 0x31, 0xC9, 0x89, 0x15, 0x74, 0x3B, 0x85, 0x00, 0xE8,
        0x62, 0x1F, 0xF1, 0xFF, 0x89, 0x0D, 0x24, 0x3B, 0x85, 0x00, 0x89, 0x15, 0x1C, 0x3B, 0x85,
        0x00, 0x89, 0x15, 0x18, 0x3B, 0x85, 0x00, 0xE8, 0x6B, 0x3B, 0xFA, 0xFF, 0x31, 0xC0, 0x89,
        0x15, 0x40, 0x3B, 0x85, 0x00, 0xE8, 0x9E, 0x61, 0xFF, 0xFF, 0xE8, 0xB9, 0x60, 0xFF, 0xFF,
        0x89, 0x0D, 0x20, 0x3B, 0x85, 0x00, 0x5D, 0x5E, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x55, 0x83, 0x3D, 0x34, 0x6D, 0x9E, 0x00, 0x00, 0x74, 0x41, 0x31,
        0xC9, 0x8B, 0x35, 0x28, 0x6D, 0x9E, 0x00, 0x89, 0x0D, 0x34, 0x6D, 0x9E, 0x00, 0x89, 0x0D,
        0x7C, 0x39, 0x5C, 0x00, 0x85, 0xF6, 0x75, 0x4F, 0x8B, 0x2D, 0x04, 0x6D, 0x9E, 0x00, 0x55,
        0x2E, 0xFF, 0x15, 0xC4, 0xF6, 0x58, 0x00, 0xA1, 0x10, 0x6D, 0x9E, 0x00, 0x85, 0xC0, 0x75,
        0x42, 0x83, 0x3D, 0x28, 0x6D, 0x9E, 0x00, 0x00, 0x74, 0x09, 0x83, 0x3D, 0x10, 0x6D, 0x9E,
        0x00, 0x00, 0x75, 0x37, 0x31, 0xDB, 0x89, 0x1D, 0x8C, 0x3A, 0x5C, 0x00, 0x89, 0x1D, 0x04,
        0x6D, 0x9E, 0x00, 0x89, 0x1D, 0x28, 0x6D, 0x9E, 0x00, 0x89, 0x1D, 0xC0, 0x39, 0x5C, 0x00,
        0x89, 0x1D, 0x2C, 0x6D, 0x9E, 0x00, 0x5D, 0x5E, 0x5A, 0x59, 0x5B, 0xC3, 0x56, 0x2E, 0xFF,
        0x15, 0xCC, 0xF6, 0x58, 0x00, 0xEB, 0xA7, 0xE8, 0xDC, 0xDF, 0xFF, 0xFF, 0xEB, 0xB7, 0xB8,
        0x01, 0x00, 0x00, 0x00, 0xE8, 0x80, 0xDD, 0xFF, 0xFF, 0xEB, 0xAB,
    ],
];

pub const R622GV_DIRECT_CALLS: [&[(u8, u32)]; 14] = [
    &[(0x2F, 0x00546C10)],
    &[(0x71, 0x0055989D)],
    &[(0x33, 0x0056CA50), (0x64, 0x0056CA50)],
    &[
        (0x23, 0x0056DD30),
        (0x32, 0x00545990),
        (0x44, 0x00548660),
        (0x4E, 0x0056DC70),
    ],
    &[(0x61, 0x00545E80), (0x6F, 0x0054C3D0)],
    &[(0x21, 0x00546C10)],
    &[(0x32, 0x004A5A30)],
    &[
        (0x15, 0x004FC9D0),
        (0x64, 0x004FC9D0),
        (0x71, 0x0054DA40),
        (0x81, 0x00545E80),
    ],
    &[
        (0x15, 0x00547E98),
        (0x2A, 0x00548010),
        (0x50, 0x00548010),
        (0x6A, 0x00548010),
        (0x84, 0x00548010),
    ],
    &[(0x32, 0x00552B90), (0x43, 0x00552B20), (0x7F, 0x0049D8F0)],
    &[(0x80, 0x004E1F10)],
    &[
        (0x11, 0x004FBF90),
        (0x16, 0x00474640),
        (0x1B, 0x004C2CA0),
        (0x25, 0x0054753E),
        (0x2E, 0x00555270),
        (0x33, 0x0054D010),
        (0x4F, 0x004C41B0),
        (0x56, 0x004C4B30),
        (0x5D, 0x004C45C0),
        (0x64, 0x004C5A30),
        (0x6B, 0x004C4F40),
        (0x75, 0x0052C340),
        (0x89, 0x004C6F40),
    ],
    &[
        (0x42, 0x004A4B50),
        (0x47, 0x004C6660),
        (0x59, 0x0042E510),
        (0x70, 0x004C0130),
        (0x7D, 0x00512770),
        (0x82, 0x00512690),
    ],
    &[(0x7F, 0x005469E0), (0x8B, 0x00546790)],
];

pub const R622GV_PIN_SAME: [bool; 14] = [
    true, true, true, true, true, true, true, true, true, true, true, true, false, true,
];

// `pause` dump entry of sub_51C550 is hot-patched: E9 AF 52 D1 0B (jmp 0x0C231804), 90.
pub const R622GV_51C550_PAUSE_HOOK: [u8; 6] = [0xE9, 0xAF, 0x52, 0xD1, 0x0B, 0x90];
pub const R622GV_51C550_PAUSE_TARGET: u32 = 0x0C231804;
pub const R622GV_51C550_PAUSE_SHA256: &str =
    "04d15330c8b188dc4934ad7b5fff68d16ccbdc7e84449a79d926d241438d659b";

// ---- sub_518480: gate[853690|85368C] -> memset(out,0,0x40), copy 64 B from obj+4,
//      two indirect gates 825F7C/825F84, optional callback obj+0x54(eax=gate2,edx=0) ----
pub const R622GV_518480_GATE_A_VA: u32 = 0x0085_3690;
pub const R622GV_518480_GATE_B_VA: u32 = 0x0085_368C;
pub const R622GV_518480_GATE_A: [u32; 7] = [0; 7];
pub const R622GV_518480_GATE_B: [u32; 7] = [0; 7];
pub const R622GV_518480_GATE_A_PTR_VA: u32 = 0x0082_5F7C;
pub const R622GV_518480_GATE_B_PTR_VA: u32 = 0x0082_5F84;
pub const R622GV_518480_GATE_A_PTR: [u32; 7] = [0; 7];
pub const R622GV_518480_GATE_B_PTR: [u32; 7] = [0; 7];
pub const R622GV_518480_COPY_OFF: u32 = 4;
pub const R622GV_518480_COPY_BYTES: u32 = 0x40;
pub const R622GV_518480_CLEAR_BYTES: u32 = 0x40;
pub const R622GV_518480_CALLBACK_OFF: u32 = 0x54;

// ---- sub_55B0A0: window name/mutex; GetLastError()==183 -> show/foreground;
//      if 0x5C5978!=0 call 0x55989D and return 0, else return 1 ----
pub const R622GV_55B0A0_NAME_VA: u32 = 0x005C_4360;
pub const R622GV_55B0A0_NAME_PTR: [u32; 7] = [0x005B_D084; 7];
pub const R622GV_55B0A0_NAME: &str = "Need For Speed 4: High Stakes";
pub const R622GV_55B0A0_EXE_ARG_PTR_VA: u32 = 0x009E_D63C;
pub const R622GV_55B0A0_EXE_ARG_PTR: [u32; 7] = [
    0x001C_00CC,
    0x001E_00CC,
    0x001E_00CC,
    0x001F_00CC,
    0x001E_00CC,
    0x001F_00E4,
    0x001E_00E4,
];
pub const R622GV_55B0A0_EXE_ARG_STR_PTR: [u32; 7] = [0x009E_ED40; 7];
pub const R622GV_55B0A0_MUTEX_HANDLE_VA: u32 = 0x009E_D640;
pub const R622GV_55B0A0_MUTEX_HANDLE: [u32; 7] = [0x3E4, 0x1BC, 0x1B4, 0x1BC, 0x1D0, 0x1A4, 0x1A0];
pub const R622GV_55B0A0_AFTER_FOREGROUND_VA: u32 = 0x005C_5978;
pub const R622GV_55B0A0_AFTER_FOREGROUND: [u32; 7] = [1; 7];
pub const R622GV_55B0A0_IAT_CREATEMUTEX: u32 = 0x0058_F4D4;
pub const R622GV_55B0A0_IAT_GETLASTERROR: u32 = 0x0058_F570;
pub const R622GV_55B0A0_IAT_FINDWINDOW: u32 = 0x0058_F798;
pub const R622GV_55B0A0_IAT_SHOWWINDOW: u32 = 0x0058_F800;
pub const R622GV_55B0A0_IAT_SETFOREGROUND: u32 = 0x0058_F7F0;
pub const R622GV_55B0A0_ALREADY_EXISTS: u32 = 0xB7;
pub const R622GV_55B0A0_SW_RESTORE: u32 = 9;
pub const R622GV_55B0A0_HELPER_EA: u32 = 0x0055_989D;

// ---- sub_56CD40: 16-entry ARGB ramp a4->a3 (weights 8-i,i) then a3->a2 (7-i,i);
//      a4 with high byte 0 becomes a3 & 0x00FFFFFF; blend helper 56CA50 ----
pub const R622GV_56CD40_SECOND_HALF_OFF: u32 = 0x20;
pub const R622GV_56CD40_BLEND_EA: u32 = 0x0056_CA50;
pub const R622GV_56CD40_ALPHA_MASK: u32 = 0xFF00_0000;
pub const R622GV_56CD40_RGB_MASK: u32 = 0x00FF_FFFF;
pub const R622GV_56CD40_FIRST_WEIGHTS: [(u8, u8); 8] = [
    (8, 0),
    (7, 1),
    (6, 2),
    (5, 3),
    (4, 4),
    (3, 5),
    (2, 6),
    (1, 7),
];
pub const R622GV_56CD40_SECOND_WEIGHTS: [(u8, u8); 8] = [
    (7, 0),
    (6, 1),
    (5, 2),
    (4, 3),
    (3, 4),
    (2, 5),
    (1, 6),
    (0, 7),
];

// ---- sub_57CCA0: if low byte & 0x80: new=alloc(0x5AB47C "unshp", 56DD30(payload)+16);
//      copy 16 B header + payload (56DC70); clear 0x80; if old>>8!=0 rewrite
//      upper 24 bits as (old>>8 + (old-new)) & 0xFFFFFF ----
pub const R622GV_57CCA0_FLAG_BYTE: u32 = 0x80;
pub const R622GV_57CCA0_HEADER_BYTES: u32 = 0x10;
pub const R622GV_57CCA0_TAG_VA: u32 = 0x005A_B47C;
pub const R622GV_57CCA0_TAG: &str = "unshp";
pub const R622GV_57CCA0_SIZE_EA: u32 = 0x0056_DD30;
pub const R622GV_57CCA0_ALLOC_EA: u32 = 0x0054_5990;
pub const R622GV_57CCA0_COPY16_EA: u32 = 0x0054_8660;
pub const R622GV_57CCA0_COPY_PAYLOAD_EA: u32 = 0x0056_DC70;
pub const R622GV_57CCA0_LOW_MASK: u32 = 0x7F;
pub const R622GV_57CCA0_REL_SHIFT: u32 = 8;
pub const R622GV_57CCA0_REL_MASK: u32 = 0x00FF_FFFF;

// ---- sub_503160: 100-byte template at 0x828628; walk 81 x 20-byte table entries at
//      0x5BD414 until dword 0 (0x5BDA68); sprintf "(%d)" with (entry[+2]>>16); strstr ----
pub const R622GV_503160_TEMPLATE_VA: u32 = 0x0082_8628;
pub const R622GV_503160_TEMPLATE: [u8; 100] = [0; 100];
pub const R622GV_503160_TABLE_VA: u32 = 0x005B_D414;
pub const R622GV_503160_TABLE_STRIDE: u32 = 20;
pub const R622GV_503160_TABLE_LEN: usize = 81;
pub const R622GV_503160_TABLE_END_VA: u32 = 0x005B_DA68;
pub const R622GV_503160_FORMAT_VA: u32 = 0x0059_BE86;
pub const R622GV_503160_FORMAT: &str = "(%d)";
pub const R622GV_503160_COPY_DWORDS: u32 = 0x19;
pub const R622GV_503160_SPRINTF_EA: u32 = 0x0054_5E80;
pub const R622GV_503160_STRSTR_EA: u32 = 0x0054_C3D0;
pub const R622GV_503160_FIRST_NAME: &str = "Serial Number";
pub const R622GV_503160_LAST_NAME: &str = "AI ACC7 acceleration table section";
pub const R622GV_503160_IDS: [u16; 81] = [
    0, 1, 2, 3, 75, 4, 5, 6, 7, 76, 8, 77, 9, 78, 10, 11, 79, 12, 13, 14, 15, 16, 17, 18, 19, 20,
    21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 80, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43,
    44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67,
    68, 69, 70, 71, 72, 73, 74,
];

// ---- sub_517C50: memset(stack,0,0x50C); copy obj+8 NUL string at +4; gate
//      0x825EB4(0x8535E4, "NFS High Stakes", buf, 0, 0); optional cb obj+0x54(eax=r,edx=buf) ----
pub const R622GV_517C50_HANDLE_VA: u32 = 0x0085_35E4;
pub const R622GV_517C50_HANDLE: [u32; 7] = [0; 7];
pub const R622GV_517C50_GATE_VA: u32 = 0x0082_5EB4;
pub const R622GV_517C50_GATE: [u32; 7] = [0; 7];
pub const R622GV_517C50_TAG_VA: u32 = 0x0059_E9F5;
pub const R622GV_517C50_TAG: &str = "NFS High Stakes";
pub const R622GV_517C50_CLEAR_BYTES: u32 = 0x50C;
pub const R622GV_517C50_STRING_OFF: u32 = 8;
pub const R622GV_517C50_CALLBACK_OFF: u32 = 0x54;

// ---- sub_52C410: for i<dword_741404: slot=4A5A30(0,i,0,0,0x28,2); null skip;
//      level 0x7C4BEC<=1 -> 1; j<8: dword[0x82656A+2*[[slot+0x218]+0x68]]>>16 == j -> 1 ----
pub const R622GV_52C410_COUNT_VA: u32 = 0x0074_1404;
pub const R622GV_52C410_COUNT: [u32; 7] = [0; 7];
pub const R622GV_52C410_LEVEL_VA: u32 = 0x007C_4BEC;
pub const R622GV_52C410_LEVEL: [u32; 7] = [0; 7];
pub const R622GV_52C410_TABLE_VA: u32 = 0x0082_656A;
pub const R622GV_52C410_TABLE: [u32; 16] = [0; 16];
pub const R622GV_52C410_SLOT_FN: u32 = 0x004A_5A30;
pub const R622GV_52C410_SLOT_ARG5: u32 = 0x28;
pub const R622GV_52C410_SLOT_ARG6: u32 = 2;
pub const R622GV_52C410_SLOT_FIELD_1: u32 = 0x218;
pub const R622GV_52C410_SLOT_FIELD_2: u32 = 0x68;
pub const R622GV_52C410_J_LIMIT: u32 = 8;
pub const R622GV_52C410_TABLE_STEP: u32 = 2;

// ---- sub_466D50: 4FC9D0(0) -> path table slot 0 (0x59BAA5 ""); copy, strip last byte;
//      0x826084(buf=0x686068,0x100); pid=54DA40(); sprintf(0x686168, fmt 0x594020, pid, buf, path) ----
pub const R622GV_466D50_PATH_TABLE_VA: u32 = 0x005B_D2DC;
pub const R622GV_466D50_PATH_TABLE: [u32; 8] = [
    0x0059_BAA5,
    0x0059_BAA6,
    0x0059_BAB0,
    0x0059_BABD,
    0x0059_BACB,
    0x0059_BAD6,
    0x0059_BAE8,
    0x0059_BAF8,
];
pub const R622GV_466D50_PATH_NAMES: [&str; 8] = [
    "",
    "SaveData\\",
    "Data\\Tracks\\",
    "Data\\GameArt\\",
    "Data\\Cars\\",
    "Data\\Audio\\Music\\",
    "Data\\Audio\\SFX\\",
    "Data\\Audio\\Speech\\",
];
pub const R622GV_466D50_OUTPUT_BUF_VA: u32 = 0x0068_6068;
pub const R622GV_466D50_OUTPUT_BUF_BYTES: u32 = 0x100;
pub const R622GV_466D50_CMD_BUF_VA: u32 = 0x0068_6168;
pub const R622GV_466D50_IAT_FN_VA: u32 = 0x0082_6084;
pub const R622GV_466D50_IAT_FN: [u32; 7] = [0; 7];
pub const R622GV_466D50_OUTPUT_HEAD: [u32; 7] = [0; 7];
pub const R622GV_466D50_CMD_HEAD: [u32; 7] = [0; 7];
pub const R622GV_466D50_FORMAT_VA: u32 = 0x0059_4020;
pub const R622GV_466D50_FORMAT: &str = " -PID=%u -PKG=\"%s\" -ONEXIT=\"%snfshs.exe /PatchRestart\"";
pub const R622GV_466D50_SRC_STR_EA: u32 = 0x004F_C9D0;
pub const R622GV_466D50_PID_EA: u32 = 0x0054_DA40;
pub const R622GV_466D50_SPRINTF_EA: u32 = 0x0054_5E80;

// ---- sub_475590: eax=FILE*, edx=record struct; fseek(file,0,SEEK_SET); fread 4 B temp
//      (must return 1 else return 1); then fread struct+0x328(4), +0x370(8), +0x324(4); return 0 ----
pub const R622GV_475590_TMP_READ_BYTES: u32 = 4;
pub const R622GV_475590_FIELD_328_OFF: u32 = 0x328;
pub const R622GV_475590_FIELD_370_OFF: u32 = 0x370;
pub const R622GV_475590_FIELD_324_OFF: u32 = 0x324;
pub const R622GV_475590_FIELD_328_BYTES: u32 = 4;
pub const R622GV_475590_FIELD_370_BYTES: u32 = 8;
pub const R622GV_475590_FIELD_324_BYTES: u32 = 4;
pub const R622GV_475590_FSEEK_EA: u32 = 0x0054_7E98;
pub const R622GV_475590_FREAD_EA: u32 = 0x0054_8010;
pub const R622GV_475590_FIELDS: [(u32, u32); 3] = [(0x328, 4), (0x370, 8), (0x324, 4)];

// ---- sub_49D9F0: save/set 0x5C3998=16; 2 slots: require both 0x5B8490[16i] and
//      0x5B8488[16i] nonnull else failure; call 552B90(a) then 552B20(a); failure -> 49D8F0;
//      restore 0x5C3998 and return old ----
pub const R622GV_49D9F0_MODE_VA: u32 = 0x005C_3998;
pub const R622GV_49D9F0_MODE: [u32; 7] = [0; 7];
pub const R622GV_49D9F0_TEMP_MODE: u32 = 0x10;
pub const R622GV_49D9F0_SLOTS: u32 = 2;
pub const R622GV_49D9F0_SLOT_STRIDE: u32 = 0x10;
pub const R622GV_49D9F0_A_VA: u32 = 0x005B_8490;
pub const R622GV_49D9F0_B_VA: u32 = 0x005B_8488;
pub const R622GV_49D9F0_A0: [u32; 7] = [0, 0, 0, 0, 0, 0x0686_E4B8, 0];
pub const R622GV_49D9F0_B0: [u32; 7] = [0, 0, 0, 0, 0, 0x0686_E5A8, 0];
pub const R622GV_49D9F0_A1: [u32; 7] = [0, 0, 0, 0, 0, 0x0686_BBB0, 0];
pub const R622GV_49D9F0_B1: [u32; 7] = [0, 0, 0, 0, 0, 0x0686_BCA0, 0];
pub const R622GV_49D9F0_STEP1_EA: u32 = 0x0055_2B90;
pub const R622GV_49D9F0_STEP2_EA: u32 = 0x0055_2B20;
pub const R622GV_49D9F0_REPAIR_EA: u32 = 0x0049_D8F0;

// ---- sub_436980: table 0x5E0B74 + 1512*idx: [count][ptr]; walk count 16-byte records,
//      call 4E1F10(a1, e[0], e[1], e[2], u16(e+0xC)), return last call result ----
pub const R622GV_436980_TABLE_VA: u32 = 0x005E_0B74;
pub const R622GV_436980_STRIDE: u32 = 1512;
pub const R622GV_436980_RECORD_BYTES: u32 = 0x10;
pub const R622GV_436980_COUNT_OFF: u32 = 0;
pub const R622GV_436980_PTR_OFF: u32 = 4;
pub const R622GV_436980_KIND_OFF: u32 = 0xC;
pub const R622GV_436980_FORWARD_EA: u32 = 0x004E_1F10;
pub const R622GV_436980_COUNTS: [[u32; 6]; 7] = [
    [0, 1, 0, 2, 1, 2],
    [0, 1, 0, 2, 1, 2],
    [0, 1, 0, 2, 1, 2],
    [0, 1, 0, 2, 1, 2],
    [0, 1, 0, 2, 1, 2],
    [0, 0, 0, 0, 0, 0],
    [0, 1, 0, 2, 1, 2],
];
pub const R622GV_436980_PTRS: [[u32; 6]; 7] = [
    [
        0x05C8_1720,
        0x05C8_3FD8,
        0x05C8_6BF3,
        0x05C8_90BE,
        0x05C8_B8C4,
        0x05C8_DB47,
    ],
    [
        0x032F_1720,
        0x032F_3FD8,
        0x032F_6BF3,
        0x032F_90BE,
        0x032F_B8C4,
        0x032F_DB47,
    ],
    [
        0x033A_1720,
        0x033A_3FD8,
        0x033A_6BF3,
        0x033A_90BE,
        0x033A_B8C4,
        0x033A_DB47,
    ],
    [
        0x0331_1720,
        0x0331_3FD8,
        0x0331_6BF3,
        0x0331_90BE,
        0x0331_B8C4,
        0x0331_DB47,
    ],
    [
        0x032F_1720,
        0x032F_3FD8,
        0x032F_6BF3,
        0x032F_90BE,
        0x032F_B8C4,
        0x032F_DB47,
    ],
    [0, 0, 0, 0, 0, 0],
    [
        0x0327_1720,
        0x0327_3FD8,
        0x0327_6BF3,
        0x0327_90BE,
        0x0327_B8C4,
        0x0327_DB47,
    ],
];
pub const R622GV_436980_IDX1_ENTRY: [u32; 4] = [0x003F_B5D2, 0x0007_9054, 0xFFEA_58D8, 0x0000_000D];
pub const R622GV_436980_IDX3_ENTRIES: [[u32; 4]; 2] = [
    [0x0069_B50F, 0x0009_C234, 0xFFA6_A57C, 0x0000_000D],
    [0x0076_E262, 0x0009_D49C, 0xFFB4_F612, 0x0000_000D],
];
pub const R622GV_436980_IDX4_ENTRY: [u32; 4] = [0x009F_958E, 0x0019_3D89, 0xFFBA_AA88, 0x005A_0064];
pub const R622GV_436980_IDX5_ENTRIES: [[u32; 4]; 2] = [
    [0x00A4_FF64, 0x000C_6810, 0xFF77_8EE0, 0x0000_000D],
    [0x0093_34A5, 0x000C_6C24, 0xFF6F_8589, 0x0000_000D],
];

// ---- sub_4C6250: init(0x3C,0xD,0); 474640; 4C2CA0; 54753E([7C4BF0]); time; srand;
//      7C4BE8=edx; switch(7C4BF4 0..4 -> 4C41B0/4C4B30/4C45C0/4C5A30/4C4F40);
//      52C340([7C4CE4]) -> 7C4B28=7C3C14; 4C6F40(&7C3C04, magic 6308) ----
pub const R622GV_4C6250_MODE_VA: u32 = 0x007C_4BF4;
pub const R622GV_4C6250_MODE: [u32; 7] = [0; 7];
pub const R622GV_4C6250_VALUE_VA: u32 = 0x007C_4CE4;
pub const R622GV_4C6250_VALUE: [u32; 7] = [0; 7];
pub const R622GV_4C6250_JT_VA: u32 = 0x004C_6230;
pub const R622GV_4C6250_JT: [u32; 5] = [
    0x004C_629F,
    0x004C_62A6,
    0x004C_62AD,
    0x004C_62B4,
    0x004C_62BB,
];
pub const R622GV_4C6250_CASES: [u32; 5] = [
    0x004C_41B0,
    0x004C_4B30,
    0x004C_45C0,
    0x004C_5A30,
    0x004C_4F40,
];
pub const R622GV_4C6250_TICK_VA: u32 = 0x007C_4BF0;
pub const R622GV_4C6250_TICK: [u32; 7] = [
    0x04DF_7492,
    0x0501_4659,
    0x0502_616D,
    0x06B1_D092,
    0x06B2_BD05,
    0x0A96_E476,
    0x0AB3_6AD5,
];
pub const R622GV_4C6250_DELTA_VA: u32 = 0x007C_4BE8;
pub const R622GV_4C6250_DELTA: [u32; 7] = [0x22E, 0, 0, 0x29C, 0x2A1, 0, 0];
pub const R622GV_4C6250_SCORE_VA: u32 = 0x007C_4B28;
pub const R622GV_4C6250_SCORE: [u32; 7] = [0x174C, 0x174C, 0x174C, 0x174C, 0x174C, 0x1776, 0x1776];
pub const R622GV_4C6250_SCORE2_VA: u32 = 0x007C_3C14;
pub const R622GV_4C6250_SCORE2: [u32; 7] = [0x174C, 0x174C, 0x174C, 0x174C, 0x174C, 0x1776, 0x1776];
pub const R622GV_4C6250_BLOCK_VA: u32 = 0x007C_3C04;
pub const R622GV_4C6250_BLOCK: [u32; 7] = [0x18A4; 7];
pub const R622GV_4C6250_GETSCORE_EA: u32 = 0x0052_C340;
pub const R622GV_4C6250_BLOCK_FN_EA: u32 = 0x004C_6F40;
pub const R622GV_4C6250_INIT_A: u32 = 0x3C;
pub const R622GV_4C6250_INIT_B: u32 = 0x0D;

// ---- sub_51C550: gate (825D70!=0 || 853B20!=0); level 7C4BEC>1 -> clear 853B40/853B20;
//      else if 7C4BE4==0 -> init sequence (4A4B50, 4C6660, 853B74=1, 42E510, 4C0130,
//      512770(0), 512690, 853B20=ecx) ----
pub const R622GV_51C550_GATE_A_VA: u32 = 0x0082_5D70;
pub const R622GV_51C550_GATE_A: [u32; 7] = [0; 7];
pub const R622GV_51C550_GATE_B_VA: u32 = 0x0085_3B20;
pub const R622GV_51C550_GATE_B: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];
pub const R622GV_51C550_LEVEL_VA: u32 = 0x007C_4BEC;
pub const R622GV_51C550_LEVEL: [u32; 7] = [0; 7];
pub const R622GV_51C550_FLAG_VA: u32 = 0x007C_4BE4;
pub const R622GV_51C550_FLAG: [u32; 7] = [0; 7];
pub const R622GV_51C550_READY_VA: u32 = 0x0085_3B74;
pub const R622GV_51C550_READY: [u32; 7] = [0; 7];
pub const R622GV_51C550_OUT_A_VA: u32 = 0x0085_3B24;
pub const R622GV_51C550_OUT_A: [u32; 7] = [0, 0, 0, 0, 0, 0, 1];
pub const R622GV_51C550_OUT_B_VA: u32 = 0x0085_3B1C;
pub const R622GV_51C550_OUT_B: [u32; 7] = [0; 7];
pub const R622GV_51C550_OUT_C_VA: u32 = 0x0085_3B18;
pub const R622GV_51C550_OUT_C: [u32; 7] = [0; 7];
pub const R622GV_51C550_OUT_D_VA: u32 = 0x0085_3B40;
pub const R622GV_51C550_OUT_D: [u32; 7] = [0; 7];

// ---- sub_548980: if 9E6D34!=0: clear it and 5C397C; kill timer (9E6D28) via IAT 58F6CC,
//      timeEndPeriod(9E6D04) via 58F6C4, if 9E6D10!=0 call 5469E0; while timer && 9E6D10
//      call 546790(1); then clear 5C3A8C,9E6D04,9E6D28,5C39C0,9E6D2C ----
pub const R622GV_548980_ACTIVE_VA: u32 = 0x009E_6D34;
pub const R622GV_548980_ACTIVE: [u32; 7] = [128; 7];
pub const R622GV_548980_TIMER_VA: u32 = 0x009E_6D28;
pub const R622GV_548980_TIMER: [u32; 7] = [65104, 63408, 63440, 6961, 6961, 37328, 26193];
pub const R622GV_548980_PERIOD_VA: u32 = 0x009E_6D04;
pub const R622GV_548980_PERIOD: [u32; 7] = [1; 7];
pub const R622GV_548980_DELAY_VA: u32 = 0x009E_6D10;
pub const R622GV_548980_DELAY: [u32; 7] = [2932, 2776, 2776, 2776, 2776, 2720, 2728];
pub const R622GV_548980_PRECISION_VA: u32 = 0x005C_397C;
pub const R622GV_548980_PRECISION: [u32; 7] = [128; 7];
pub const R622GV_548980_BUSY_VA: u32 = 0x005C_3A8C;
pub const R622GV_548980_BUSY: [u32; 7] = [0; 7];
pub const R622GV_548980_CALLBACK_VA: u32 = 0x005C_39C0;
pub const R622GV_548980_CALLBACK: [u32; 7] = [0x0054_D5F0; 7];
pub const R622GV_548980_PHASE_VA: u32 = 0x009E_6D2C;
pub const R622GV_548980_PHASE: [u32; 7] = [28672, 20480, 61440, 0, 0, 20480, 40960];
pub const R622GV_548980_KILL_SLOT: u32 = 0x0058_F6CC;
pub const R622GV_548980_PERIOD_SLOT: u32 = 0x0058_F6C4;
pub const R622GV_548980_DELAY_FREE_EA: u32 = 0x0054_69E0;
pub const R622GV_548980_PUMP_EA: u32 = 0x0054_6790;

#[cfg(test)]
mod tests {
    use super::*;

    fn r622gv_fnv64(data: &[u8]) -> u64 {
        let mut h: u64 = 0xCBF2_9CE4_8422_2325;
        for &b in data {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    fn r622gv_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
        let end = off.checked_add(5)?;
        if code.get(off..end)?.first() != Some(&0xE8) {
            return None;
        }
        let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
        Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
    }

    fn r622gv_find(code: &[u8], pat: &[u8]) -> usize {
        code.windows(pat.len())
            .position(|w| w == pat)
            .unwrap_or_else(|| panic!("pattern {:02X?} not found", pat))
    }

    #[test]
    fn r622gv_code_table_matches_dump_pins() {
        assert_eq!(R622GV_NAMES.len(), 14);
        assert_eq!(R622GV_EAS.len(), 14);
        assert_eq!(R622GV_SIZES.len(), 14);
        assert_eq!(R622GV_CODE_SHA256.len(), 14);
        assert_eq!(R622GV_CODE_FNV64.len(), 14);
        assert_eq!(R622GV_CODE.len(), 14);
        assert_eq!(R622GV_DIRECT_CALLS.len(), 14);
        assert_eq!(R622GV_PIN_SAME.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R622GV_CODE[i].len(),
                R622GV_SIZES[i] as usize,
                "{}",
                R622GV_NAMES[i]
            );
            assert_eq!(
                r622gv_fnv64(R622GV_CODE[i]),
                R622GV_CODE_FNV64[i],
                "{}",
                R622GV_NAMES[i]
            );
            assert_eq!(R622GV_CODE_SHA256[i].len(), 64);
            for &(off, target) in R622GV_DIRECT_CALLS[i] {
                assert_eq!(
                    r622gv_call_target(R622GV_CODE[i], R622GV_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R622GV_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 46);
        assert_eq!(R622GV_EAS[0], 0x0051_8480);
        assert_eq!(R622GV_SIZES[0], 143);
        assert_eq!(R622GV_EAS[13], 0x0054_8980);
        assert_eq!(R622GV_SIZES[13], 146);
        assert_eq!(R622GV_SIZES.iter().map(|&s| s as u32).sum::<u32>(), 2023);
        assert_eq!(R622GV_SIZES.iter().filter(|&&s| s == 143).count(), 4);
        assert_eq!(R622GV_SIZES.iter().filter(|&&s| s == 144).count(), 3);
        assert_eq!(R622GV_SIZES.iter().filter(|&&s| s == 145).count(), 3);
        assert_eq!(R622GV_SIZES.iter().filter(|&&s| s == 146).count(), 4);
        assert_eq!(
            R622GV_PIN_SAME,
            [true, true, true, true, true, true, true, true, true, true, true, true, false, true]
        );
        assert_eq!(
            R622GV_CODE_SHA256[0],
            "42141333c9d78fab198defee7a07a3db2964738af6c3018ef35cf47310edca43"
        );
        assert_eq!(R622GV_CODE_FNV64[0], 0xDA1A_1C8D_95FC_BE83);
        assert_eq!(
            R622GV_CODE_SHA256[13],
            "4e32d17072d7a688aa6b2bb98709527f5cc719e55fcc2ee91506ca31aff304db"
        );
        assert_eq!(R622GV_CODE_FNV64[13], 0x2C8F_798D_BBD4_3344);
        assert_eq!(
            R622GV_CODE_SHA256[12],
            "233e62298eb4f795325152761cafb9cc2b98874379174c0c42c62638e62e0f7b"
        );
        assert_eq!(
            R622GV_51C550_PAUSE_SHA256,
            "04d15330c8b188dc4934ad7b5fff68d16ccbdc7e84449a79d926d241438d659b"
        );
        assert_eq!(
            R622GV_51C550_PAUSE_HOOK,
            [0xE9, 0xAF, 0x52, 0xD1, 0x0B, 0x90]
        );
        let rel = i32::from_le_bytes([
            R622GV_51C550_PAUSE_HOOK[1],
            R622GV_51C550_PAUSE_HOOK[2],
            R622GV_51C550_PAUSE_HOOK[3],
            R622GV_51C550_PAUSE_HOOK[4],
        ]);
        assert_eq!(
            R622GV_EAS[12].wrapping_add(5).wrapping_add(rel as u32),
            R622GV_51C550_PAUSE_TARGET
        );
        assert_eq!(R622GV_51C550_PAUSE_TARGET, 0x0C23_1804);
    }

    #[test]
    fn r622gv_518480_gate_clears_output_copies_64_bytes_and_calls_two_gates() {
        assert_eq!(R622GV_518480_GATE_A_VA, 0x0085_3690);
        assert_eq!(R622GV_518480_GATE_A, [0u32; 7]);
        assert_eq!(R622GV_518480_GATE_B_VA, 0x0085_368C);
        assert_eq!(R622GV_518480_GATE_B, [0u32; 7]);
        assert_eq!(R622GV_518480_GATE_A_PTR_VA, 0x0082_5F7C);
        assert_eq!(R622GV_518480_GATE_A_PTR, [0u32; 7]);
        assert_eq!(R622GV_518480_GATE_B_PTR_VA, 0x0082_5F84);
        assert_eq!(R622GV_518480_GATE_B_PTR, [0u32; 7]);
        assert_eq!(R622GV_518480_COPY_OFF, 4);
        assert_eq!(R622GV_518480_COPY_BYTES, 64);
        assert_eq!(R622GV_518480_CLEAR_BYTES, 64);
        assert_eq!(R622GV_518480_CALLBACK_OFF, 0x54);

        fn run(
            gate: bool,
            obj: u32,
            out: &mut [u8; 64],
            g1: u32,
            g2: u32,
            cb: Option<u32>,
        ) -> (u32, u32) {
            if !gate {
                return (obj, 0);
            }
            out.fill(0);
            let _scratch = [0x5Au8; 64];
            let r1 = g1;
            let r2 = g2;
            let _ = r1;
            match cb {
                Some(c) => (c, r2),
                None => (obj, r2),
            }
        }
        let mut out = [0xAAu8; 64];
        let (ret, gv) = run(false, 0x1234, &mut out, 0x11, 0x22, Some(0x33));
        assert_eq!((ret, gv), (0x1234, 0));
        assert_eq!(out, [0xAAu8; 64]);
        let (ret, gv) = run(true, 0x1234, &mut out, 0x11, 0x22, Some(0x33));
        assert_eq!((ret, gv), (0x33, 0x22));
        assert_eq!(out, [0u8; 64]);
        let (ret, _) = run(true, 0x1234, &mut out, 0x11, 0x22, None);
        assert_eq!(ret, 0x1234);
        let mut obj = [0u8; 68];
        for (i, b) in obj.iter_mut().enumerate() {
            *b = i as u8;
        }
        let scratch: [u8; 64] = obj[4..68].try_into().unwrap();
        assert_eq!(scratch[0], 4);
        assert_eq!(scratch[63], 67);

        assert_eq!(
            r622gv_find(R622GV_CODE[0], &[0x83, 0x3D, 0x90, 0x36, 0x85, 0x00, 0x00]),
            19
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[0], &[0x83, 0x3D, 0x8C, 0x36, 0x85, 0x00, 0x00]),
            28
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[0], &[0xBB, 0x40, 0x00, 0x00, 0x00]),
            37
        );
        assert_eq!(r622gv_find(R622GV_CODE[0], &[0x83, 0x78, 0x54, 0x00]), 117);
        assert_eq!(r622gv_find(R622GV_CODE[0], &[0xFF, 0x56, 0x54]), 131);
        assert_eq!(
            r622gv_find(R622GV_CODE[0], &[0xFF, 0x15, 0x7C, 0x5F, 0x82, 0x00]),
            86
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[0], &[0xFF, 0x15, 0x84, 0x5F, 0x82, 0x00]),
            102
        );
    }

    #[test]
    fn r622gv_55b0a0_names_mutex_and_foreground_branch() {
        assert_eq!(R622GV_55B0A0_NAME_VA, 0x005C_4360);
        assert_eq!(R622GV_55B0A0_NAME_PTR, [0x005B_D084; 7]);
        assert_eq!(R622GV_55B0A0_NAME, "Need For Speed 4: High Stakes");
        assert_eq!(R622GV_55B0A0_NAME.len(), 29);
        assert_eq!(R622GV_55B0A0_EXE_ARG_PTR_VA, 0x009E_D63C);
        assert_eq!(R622GV_55B0A0_EXE_ARG_STR_PTR, [0x009E_ED40; 7]);
        assert_eq!(
            R622GV_55B0A0_MUTEX_HANDLE,
            [0x3E4, 0x1BC, 0x1B4, 0x1BC, 0x1D0, 0x1A4, 0x1A0]
        );
        assert_eq!(R622GV_55B0A0_AFTER_FOREGROUND_VA, 0x005C_5978);
        assert_eq!(R622GV_55B0A0_AFTER_FOREGROUND, [1u32; 7]);
        assert_eq!(R622GV_55B0A0_IAT_CREATEMUTEX, 0x0058_F4D4);
        assert_eq!(R622GV_55B0A0_IAT_GETLASTERROR, 0x0058_F570);
        assert_eq!(R622GV_55B0A0_IAT_FINDWINDOW, 0x0058_F798);
        assert_eq!(R622GV_55B0A0_IAT_SHOWWINDOW, 0x0058_F800);
        assert_eq!(R622GV_55B0A0_IAT_SETFOREGROUND, 0x0058_F7F0);
        assert_eq!(R622GV_55B0A0_ALREADY_EXISTS, 183);
        assert_eq!(R622GV_55B0A0_SW_RESTORE, 9);
        assert_eq!(R622GV_55B0A0_HELPER_EA, 0x0055_989D);

        fn run(last_error: u32, hwnd: u32, after_fg: u32, log: &mut Vec<&'static str>) -> u32 {
            if last_error != 183 {
                return 0;
            }
            if hwnd != 0 {
                log.push("show9");
                log.push("foreground");
            }
            if after_fg != 0 {
                log.push("55989d");
                return 0;
            }
            1
        }
        let mut log = Vec::new();
        assert_eq!(run(0, 0x77, 0, &mut log), 0);
        assert!(log.is_empty());
        let mut log = Vec::new();
        assert_eq!(run(183, 0x77, 0, &mut log), 1);
        assert_eq!(log, vec!["show9", "foreground"]);
        let mut log = Vec::new();
        assert_eq!(run(183, 0, 0, &mut log), 1);
        assert!(log.is_empty());
        let mut log = Vec::new();
        assert_eq!(run(183, 0x77, 1, &mut log), 0);
        assert_eq!(log, vec!["show9", "foreground", "55989d"]);

        assert_eq!(
            r622gv_find(R622GV_CODE[1], &[0x83, 0x3D, 0x60, 0x43, 0x5C, 0x00, 0x00]),
            3
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[1], &[0x3D, 0xB7, 0x00, 0x00, 0x00]),
            57
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[1], &[0x83, 0x3D, 0x78, 0x59, 0x5C, 0x00, 0x00]),
            104
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[1], &[0xE8, 0x87, 0xE7, 0xFF, 0xFF]),
            113
        );
        assert_eq!(r622gv_find(R622GV_CODE[1], &[0x31, 0xC0]), 118);
        assert_eq!(
            r622gv_find(R622GV_CODE[1], &[0xB8, 0x01, 0x00, 0x00, 0x00]),
            134
        );
    }

    #[test]
    fn r622gv_56cd40_blends_two_16_entry_argb_ramps() {
        assert_eq!(R622GV_56CD40_SECOND_HALF_OFF, 0x20);
        assert_eq!(R622GV_56CD40_BLEND_EA, 0x0056_CA50);
        assert_eq!(R622GV_56CD40_ALPHA_MASK, 0xFF00_0000);
        assert_eq!(R622GV_56CD40_RGB_MASK, 0x00FF_FFFF);
        assert_eq!(
            R622GV_56CD40_FIRST_WEIGHTS,
            [
                (8, 0),
                (7, 1),
                (6, 2),
                (5, 3),
                (4, 4),
                (3, 5),
                (2, 6),
                (1, 7)
            ]
        );
        assert_eq!(
            R622GV_56CD40_SECOND_WEIGHTS,
            [
                (7, 0),
                (6, 1),
                (5, 2),
                (4, 3),
                (3, 4),
                (2, 5),
                (1, 6),
                (0, 7)
            ]
        );

        fn blend(a: u32, b: u32, wa: i32, wb: i32) -> u32 {
            let d = wa + wb;
            let ch = |x: u32, y: u32| -> u32 {
                let v = (wa * x as i32 + wb * y as i32) / d;
                v.clamp(0, 255) as u32
            };
            (ch(a >> 24, b >> 24) << 24)
                | (ch((a >> 16) & 0xFF, (b >> 16) & 0xFF) << 16)
                | (ch((a >> 8) & 0xFF, (b >> 8) & 0xFF) << 8)
                | ch(a & 0xFF, b & 0xFF)
        }
        let a4 = 0xFF11_2233u32;
        let a3 = 0x8044_5566u32;
        let a2 = 0xFF77_8899u32;
        let mut out = [0u32; 16];
        for i in 0..8 {
            out[i] = blend(a4, a3, 8 - i as i32, i as i32);
            out[8 + i] = blend(a3, a2, 7 - i as i32, i as i32);
        }
        assert_eq!(out[0], a4);
        assert_eq!(out[8], a3);
        assert_eq!(out[7], blend(a4, a3, 1, 7));
        assert_eq!(out[15], a2);
        assert_eq!(out[14], blend(a3, a2, 1, 6));
        assert_eq!(out[0] >> 24, 0xFF);
        assert_eq!(out[8] >> 24, 0x80);
        let a4_no_alpha = 0x0011_2233u32;
        let fixed = if a4_no_alpha & R622GV_56CD40_ALPHA_MASK == 0 {
            a3 & R622GV_56CD40_RGB_MASK
        } else {
            a4_no_alpha
        };
        assert_eq!(fixed, 0x0044_5566);
        assert_eq!(blend(fixed, a3, 8, 0), 0x0044_5566);

        assert_eq!(
            r622gv_find(R622GV_CODE[2], &[0xF7, 0xC3, 0x00, 0x00, 0x00, 0xFF]),
            15
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[2], &[0x81, 0xE3, 0xFF, 0xFF, 0xFF, 0x00]),
            135
        );
        assert_eq!(r622gv_find(R622GV_CODE[2], &[0x89, 0x43, 0x20]), 114);
        assert_eq!(r622gv_find(R622GV_CODE[2], &[0x8D, 0x53, 0x04]), 62);
        assert_eq!(r622gv_find(R622GV_CODE[2], &[0x83, 0xFE, 0x07]), 71);
        assert_eq!(
            r622gv_find(R622GV_CODE[2], &[0xBD, 0x08, 0x00, 0x00, 0x00]),
            26
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[2], &[0xBD, 0x07, 0x00, 0x00, 0x00]),
            79
        );
    }

    #[test]
    fn r622gv_57cca0_unpacks_flag80_payload_into_new_block_and_fixes_relptr() {
        assert_eq!(R622GV_57CCA0_FLAG_BYTE, 0x80);
        assert_eq!(R622GV_57CCA0_HEADER_BYTES, 16);
        assert_eq!(R622GV_57CCA0_TAG_VA, 0x005A_B47C);
        assert_eq!(R622GV_57CCA0_TAG, "unshp");
        assert_eq!(R622GV_57CCA0_SIZE_EA, 0x0056_DD30);
        assert_eq!(R622GV_57CCA0_ALLOC_EA, 0x0054_5990);
        assert_eq!(R622GV_57CCA0_COPY16_EA, 0x0054_8660);
        assert_eq!(R622GV_57CCA0_COPY_PAYLOAD_EA, 0x0056_DC70);
        assert_eq!(R622GV_57CCA0_LOW_MASK, 0x7F);
        assert_eq!(R622GV_57CCA0_REL_SHIFT, 8);
        assert_eq!(R622GV_57CCA0_REL_MASK, 0x00FF_FFFF);

        fn run(header: u32, old_ptr: u32, new_ptr: u32) -> (bool, u32) {
            if header & R622GV_57CCA0_FLAG_BYTE == 0 {
                return (false, header);
            }
            let low = header & R622GV_57CCA0_LOW_MASK;
            let rel = (header >> R622GV_57CCA0_REL_SHIFT) as i32;
            if rel == 0 {
                return (true, low);
            }
            let delta = old_ptr.wrapping_sub(new_ptr) as i32;
            let upper = (rel.wrapping_add(delta) as u32) & R622GV_57CCA0_REL_MASK;
            (true, low | (upper << R622GV_57CCA0_REL_SHIFT))
        }
        assert_eq!(run(0x0000_0005, 0x1000, 0x2000), (false, 5));
        assert_eq!(run(0x0000_0085, 0x1000, 0x1000), (true, 5));
        assert_eq!(run(0x0000_0080, 0x1000, 0x1000), (true, 0));
        assert_eq!(run(0x0000_0000, 0x1000, 0x1000), (false, 0));
        assert_eq!(run(0x0001_0280, 0x1000, 0x0FE0), (true, 0x12200));
        assert_eq!(run(0x0001_0280, 0x1000, 0x1020), (true, 0xE200));
        assert_eq!(run(0x0001_0280, 0x1000, 0x1000), (true, 0x10200));
        assert_eq!(16 + 0x234, 0x244);

        assert_eq!(r622gv_find(R622GV_CODE[3], &[0xA8, 0x80]), 17);
        assert_eq!(r622gv_find(R622GV_CODE[3], &[0x8D, 0x7E, 0x10]), 30);
        assert_eq!(
            r622gv_find(R622GV_CODE[3], &[0xB8, 0x7C, 0xB4, 0x5A, 0x00]),
            45
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[3], &[0xBB, 0x10, 0x00, 0x00, 0x00]),
            55
        );
        assert_eq!(r622gv_find(R622GV_CODE[3], &[0x83, 0xE0, 0x7F]), 88);
        assert_eq!(r622gv_find(R622GV_CODE[3], &[0xC1, 0xF8, 0x08]), 99);
        assert_eq!(
            r622gv_find(R622GV_CODE[3], &[0x25, 0xFF, 0xFF, 0xFF, 0x00]),
            118
        );
        assert_eq!(r622gv_find(R622GV_CODE[3], &[0xC1, 0xE0, 0x08]), 125);
    }

    #[test]
    fn r622gv_503160_matches_parenthesized_id_against_81_entry_table() {
        assert_eq!(R622GV_503160_TEMPLATE_VA, 0x0082_8628);
        assert_eq!(R622GV_503160_TEMPLATE, [0u8; 100]);
        assert_eq!(R622GV_503160_TABLE_VA, 0x005B_D414);
        assert_eq!(R622GV_503160_TABLE_STRIDE, 20);
        assert_eq!(R622GV_503160_TABLE_LEN, 81);
        assert_eq!(R622GV_503160_TABLE_END_VA, 0x005B_DA68);
        assert_eq!(
            R622GV_503160_TABLE_VA + R622GV_503160_TABLE_STRIDE * R622GV_503160_TABLE_LEN as u32,
            R622GV_503160_TABLE_END_VA
        );
        assert_eq!(R622GV_503160_FORMAT_VA, 0x0059_BE86);
        assert_eq!(R622GV_503160_FORMAT, "(%d)");
        assert_eq!(R622GV_503160_COPY_DWORDS, 0x19);
        assert_eq!(R622GV_503160_SPRINTF_EA, 0x0054_5E80);
        assert_eq!(R622GV_503160_STRSTR_EA, 0x0054_C3D0);
        assert_eq!(R622GV_503160_FIRST_NAME, "Serial Number");
        assert_eq!(
            R622GV_503160_LAST_NAME,
            "AI ACC7 acceleration table section"
        );
        assert_eq!(R622GV_503160_IDS.len(), 81);
        assert_eq!(R622GV_503160_IDS[0], 0);
        assert_eq!(R622GV_503160_IDS[4], 75);
        assert_eq!(R622GV_503160_IDS[9], 76);
        assert_eq!(R622GV_503160_IDS[11], 77);
        assert_eq!(R622GV_503160_IDS[13], 78);
        assert_eq!(R622GV_503160_IDS[16], 79);
        assert_eq!(R622GV_503160_IDS[36], 80);
        assert_eq!(R622GV_503160_IDS[80], 74);
        assert_eq!(R622GV_503160_IDS.iter().filter(|&&x| x < 75).count(), 75);
        assert_eq!(R622GV_503160_IDS.iter().filter(|&&x| x >= 75).count(), 6);

        fn match_id(desc: &str) -> Option<usize> {
            for (i, &id) in R622GV_503160_IDS.iter().enumerate() {
                let text = format!("({})", id);
                if desc.contains(&text) {
                    return Some(i);
                }
            }
            None
        }
        assert_eq!(match_id("x(75)y"), Some(4));
        assert_eq!(match_id("foo(74)bar"), Some(80));
        assert_eq!(match_id("gear shift delay (ticks)"), None);
        assert_eq!(match_id("Serial Number"), None);
        assert_eq!(format!("({})", 75u16), "(75)");

        assert_eq!(
            r622gv_find(R622GV_CODE[4], &[0xB9, 0x19, 0x00, 0x00, 0x00]),
            15
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[4], &[0xBE, 0x28, 0x86, 0x82, 0x00]),
            23
        );
        assert_eq!(
            r622gv_find(
                R622GV_CODE[4],
                &[0x83, 0x3C, 0x85, 0x14, 0xD4, 0x5B, 0x00, 0x00]
            ),
            55
        );
        assert_eq!(r622gv_find(R622GV_CODE[4], &[0xC1, 0xF8, 0x10]), 84);
        assert_eq!(
            r622gv_find(R622GV_CODE[4], &[0x68, 0x86, 0xBE, 0x59, 0x00]),
            88
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[4], &[0xE8, 0xBA, 0x2C, 0x04, 0x00]),
            97
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[4], &[0xE8, 0xFC, 0x91, 0x04, 0x00]),
            111
        );
    }

    #[test]
    fn r622gv_517c50_zeroes_buffer_calls_gate_with_name() {
        assert_eq!(R622GV_517C50_HANDLE_VA, 0x0085_35E4);
        assert_eq!(R622GV_517C50_HANDLE, [0u32; 7]);
        assert_eq!(R622GV_517C50_GATE_VA, 0x0082_5EB4);
        assert_eq!(R622GV_517C50_GATE, [0u32; 7]);
        assert_eq!(R622GV_517C50_TAG_VA, 0x0059_E9F5);
        assert_eq!(R622GV_517C50_TAG, "NFS High Stakes");
        assert_eq!(R622GV_517C50_CLEAR_BYTES, 0x50C);
        assert_eq!(R622GV_517C50_STRING_OFF, 8);
        assert_eq!(R622GV_517C50_CALLBACK_OFF, 0x54);

        fn run(obj: u32, name: &str, gate_ret: u32, cb: Option<u32>) -> (u32, Vec<u8>) {
            let mut buf = [0xAAu8; 0x50C];
            buf.fill(0);
            let n = name.len();
            buf[4..4 + n].copy_from_slice(name.as_bytes());
            let _gate = gate_ret;
            let ret = match cb {
                Some(c) => c,
                None => obj,
            };
            (ret, buf.to_vec())
        }
        let (ret, buf) = run(0x1234, "Camera", 0x77, None);
        assert_eq!(ret, 0x1234);
        assert_eq!(buf.len(), 0x50C);
        assert_eq!(&buf[..4], &[0u8; 4]);
        assert_eq!(&buf[4..11], b"Camera\0");
        assert_eq!(buf[11], 0);
        let (ret, _) = run(0x1234, "Camera", 0x77, Some(0x66));
        assert_eq!(ret, 0x66);

        assert_eq!(
            r622gv_find(R622GV_CODE[5], &[0xBB, 0x0C, 0x05, 0x00, 0x00]),
            22
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[5], &[0xE8, 0x9A, 0xEF, 0x02, 0x00]),
            33
        );
        assert_eq!(r622gv_find(R622GV_CODE[5], &[0x83, 0xC6, 0x08]), 47);
        assert_eq!(
            r622gv_find(R622GV_CODE[5], &[0x68, 0xF5, 0xE9, 0x59, 0x00]),
            87
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[5], &[0xFF, 0x15, 0xB4, 0x5E, 0x82, 0x00]),
            99
        );
        assert_eq!(r622gv_find(R622GV_CODE[5], &[0x83, 0x78, 0x54, 0x00]), 114);
        assert_eq!(r622gv_find(R622GV_CODE[5], &[0xFF, 0x56, 0x54]), 132);
    }

    #[test]
    fn r622gv_52c410_scan_slots_and_match_16bit_table() {
        assert_eq!(R622GV_52C410_COUNT_VA, 0x0074_1404);
        assert_eq!(R622GV_52C410_COUNT, [0u32; 7]);
        assert_eq!(R622GV_52C410_LEVEL_VA, 0x007C_4BEC);
        assert_eq!(R622GV_52C410_LEVEL, [0u32; 7]);
        assert_eq!(R622GV_52C410_TABLE_VA, 0x0082_656A);
        assert_eq!(R622GV_52C410_TABLE, [0u32; 16]);
        assert_eq!(R622GV_52C410_SLOT_FN, 0x004A_5A30);
        assert_eq!(R622GV_52C410_SLOT_ARG5, 0x28);
        assert_eq!(R622GV_52C410_SLOT_ARG6, 2);
        assert_eq!(R622GV_52C410_SLOT_FIELD_1, 0x218);
        assert_eq!(R622GV_52C410_SLOT_FIELD_2, 0x68);
        assert_eq!(R622GV_52C410_J_LIMIT, 8);
        assert_eq!(R622GV_52C410_TABLE_STEP, 2);

        fn table_value(table: &[u8; 64], idx: usize) -> u32 {
            let off = R622GV_52C410_TABLE_STEP as usize * idx;
            let d = u32::from_le_bytes(table[off..off + 4].try_into().unwrap());
            d >> 16
        }
        fn run(count: u32, level: u32, slots: &[Option<usize>], table: &[u8; 64]) -> u32 {
            for i in 0..count as usize {
                let Some(idx) = slots.get(i).copied().flatten() else {
                    continue;
                };
                if level <= 1 {
                    return 1;
                }
                let value = table_value(table, idx);
                for j in 0..R622GV_52C410_J_LIMIT {
                    if value == j {
                        return 1;
                    }
                }
            }
            0
        }
        let mut zero_table = [0u8; 64];
        assert_eq!(run(0, 0, &[], &zero_table), 0);
        assert_eq!(run(1, 0, &[None], &zero_table), 0);
        assert_eq!(run(1, 0, &[Some(0)], &zero_table), 1);
        assert_eq!(run(1, 2, &[Some(0)], &zero_table), 1);
        assert_eq!(table_value(&zero_table, 0), 0);
        let mut t = [0u8; 64];
        t[2 * 3 + 2..2 * 3 + 4].copy_from_slice(&5u16.to_le_bytes());
        assert_eq!(table_value(&t, 3), 5);
        assert_eq!(run(1, 2, &[Some(3)], &t), 1);
        let mut t8 = [0u8; 64];
        t8[2 * 3 + 2..2 * 3 + 4].copy_from_slice(&8u16.to_le_bytes());
        assert_eq!(table_value(&t8, 3), 8);
        assert_eq!(run(1, 2, &[Some(3)], &t8), 0);

        assert_eq!(
            r622gv_find(R622GV_CODE[6], &[0x3B, 0x05, 0x04, 0x14, 0x74, 0x00]),
            29
        );
        assert_eq!(r622gv_find(R622GV_CODE[6], &[0x6A, 0x02]), 37);
        assert_eq!(r622gv_find(R622GV_CODE[6], &[0x6A, 0x28]), 42);
        assert_eq!(
            r622gv_find(R622GV_CODE[6], &[0xE8, 0xE9, 0x95, 0xF7, 0xFF]),
            50
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[6], &[0x83, 0x3D, 0xEC, 0x4B, 0x7C, 0x00, 0x01]),
            65
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[6], &[0x8B, 0x80, 0x18, 0x02, 0x00, 0x00]),
            103
        );
        assert_eq!(r622gv_find(R622GV_CODE[6], &[0x8B, 0x40, 0x68]), 109);
        assert_eq!(
            r622gv_find(R622GV_CODE[6], &[0x8B, 0x04, 0x45, 0x6A, 0x65, 0x82, 0x00]),
            112
        );
        assert_eq!(r622gv_find(R622GV_CODE[6], &[0xC1, 0xF8, 0x10]), 119);
    }

    #[test]
    fn r622gv_466d50_trims_exe_name_and_formats_patch_command() {
        assert_eq!(R622GV_466D50_PATH_TABLE_VA, 0x005B_D2DC);
        assert_eq!(
            R622GV_466D50_PATH_TABLE,
            [
                0x0059_BAA5,
                0x0059_BAA6,
                0x0059_BAB0,
                0x0059_BABD,
                0x0059_BACB,
                0x0059_BAD6,
                0x0059_BAE8,
                0x0059_BAF8
            ]
        );
        assert_eq!(R622GV_466D50_PATH_NAMES[0], "");
        assert_eq!(R622GV_466D50_PATH_NAMES[1], "SaveData\\");
        assert_eq!(R622GV_466D50_PATH_NAMES[4], "Data\\Cars\\");
        assert_eq!(R622GV_466D50_PATH_NAMES[7], "Data\\Audio\\Speech\\");
        assert_eq!(R622GV_466D50_OUTPUT_BUF_VA, 0x0068_6068);
        assert_eq!(R622GV_466D50_OUTPUT_BUF_BYTES, 0x100);
        assert_eq!(R622GV_466D50_CMD_BUF_VA, 0x0068_6168);
        assert_eq!(R622GV_466D50_IAT_FN_VA, 0x0082_6084);
        assert_eq!(R622GV_466D50_IAT_FN, [0u32; 7]);
        assert_eq!(R622GV_466D50_OUTPUT_HEAD, [0u32; 7]);
        assert_eq!(R622GV_466D50_CMD_HEAD, [0u32; 7]);
        assert_eq!(R622GV_466D50_FORMAT_VA, 0x0059_4020);
        assert_eq!(
            R622GV_466D50_FORMAT,
            " -PID=%u -PKG=\"%s\" -ONEXIT=\"%snfshs.exe /PatchRestart\""
        );
        assert_eq!(R622GV_466D50_SRC_STR_EA, 0x004F_C9D0);
        assert_eq!(R622GV_466D50_PID_EA, 0x0054_DA40);
        assert_eq!(R622GV_466D50_SPRINTF_EA, 0x0054_5E80);

        fn trimmed(src: &str) -> &str {
            if src.is_empty() {
                ""
            } else {
                &src[..src.len() - 1]
            }
        }
        fn cmd(pid: u32, src: &str) -> String {
            format!(
                " -PID={} -PKG=\"{}\" -ONEXIT=\"{}nfshs.exe /PatchRestart\"",
                pid,
                trimmed(src),
                src
            )
        }
        assert_eq!(trimmed("SaveData\\"), "SaveData");
        assert_eq!(trimmed(""), "");
        assert_eq!(
            cmd(1234, "SaveData\\"),
            " -PID=1234 -PKG=\"SaveData\" -ONEXIT=\"SaveData\\nfshs.exe /PatchRestart\""
        );
        assert_eq!(
            cmd(1234, ""),
            " -PID=1234 -PKG=\"\" -ONEXIT=\"nfshs.exe /PatchRestart\""
        );

        assert_eq!(
            r622gv_find(R622GV_CODE[7], &[0xE8, 0x66, 0x5C, 0x09, 0x00]),
            21
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[7], &[0x68, 0x00, 0x01, 0x00, 0x00]),
            70
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[7], &[0x68, 0x68, 0x60, 0x68, 0x00]),
            77
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[7], &[0xFF, 0x15, 0x84, 0x60, 0x82, 0x00]),
            89
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[7], &[0xE8, 0x17, 0x5C, 0x09, 0x00]),
            100
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[7], &[0xE8, 0x7A, 0x6C, 0x0E, 0x00]),
            113
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[7], &[0x68, 0x20, 0x40, 0x59, 0x00]),
            119
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[7], &[0x68, 0x68, 0x61, 0x68, 0x00]),
            124
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[7], &[0xE8, 0xAA, 0xF0, 0x0D, 0x00]),
            129
        );
    }

    #[test]
    fn r622gv_475590_reads_4_4_8_4_record_fields() {
        assert_eq!(R622GV_475590_TMP_READ_BYTES, 4);
        assert_eq!(R622GV_475590_FIELD_328_OFF, 0x328);
        assert_eq!(R622GV_475590_FIELD_370_OFF, 0x370);
        assert_eq!(R622GV_475590_FIELD_324_OFF, 0x324);
        assert_eq!(R622GV_475590_FIELD_328_BYTES, 4);
        assert_eq!(R622GV_475590_FIELD_370_BYTES, 8);
        assert_eq!(R622GV_475590_FIELD_324_BYTES, 4);
        assert_eq!(R622GV_475590_FSEEK_EA, 0x0054_7E98);
        assert_eq!(R622GV_475590_FREAD_EA, 0x0054_8010);
        assert_eq!(R622GV_475590_FIELDS, [(0x328, 4), (0x370, 8), (0x324, 4)]);

        fn run(stream: &[u8]) -> Result<(u32, u64, u32), u32> {
            if stream.len() < 20 {
                return Err(1);
            }
            let _header = u32::from_le_bytes(stream[0..4].try_into().unwrap());
            let f328 = u32::from_le_bytes(stream[4..8].try_into().unwrap());
            let f370 = u64::from_le_bytes(stream[8..16].try_into().unwrap());
            let f324 = u32::from_le_bytes(stream[16..20].try_into().unwrap());
            Ok((f328, f370, f324))
        }
        let mut s = [0u8; 20];
        s[0..4].copy_from_slice(&0x1122_3344u32.to_le_bytes());
        s[4..8].copy_from_slice(&0x5566_7788u32.to_le_bytes());
        s[8..16].copy_from_slice(&0x0102_0304_0506_0708u64.to_le_bytes());
        s[16..20].copy_from_slice(&0x99AA_BBCCu32.to_le_bytes());
        assert_eq!(
            run(&s),
            Ok((0x5566_7788, 0x0102_0304_0506_0708, 0x99AA_BBCC))
        );
        assert_eq!(run(&s[..3]), Err(1));
        assert_eq!(run(&s[..19]), Err(1));

        assert_eq!(
            r622gv_find(R622GV_CODE[8], &[0xE8, 0xEE, 0x28, 0x0D, 0x00]),
            21
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[8], &[0xBA, 0x04, 0x00, 0x00, 0x00]),
            34
        );
        assert_eq!(r622gv_find(R622GV_CODE[8], &[0x8D, 0x45, 0xFC]), 39);
        assert_eq!(
            r622gv_find(R622GV_CODE[8], &[0xE8, 0x51, 0x2A, 0x0D, 0x00]),
            42
        );
        assert_eq!(r622gv_find(R622GV_CODE[8], &[0x83, 0xF8, 0x01]), 47);
        assert_eq!(
            r622gv_find(R622GV_CODE[8], &[0x05, 0x28, 0x03, 0x00, 0x00]),
            75
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[8], &[0x05, 0x70, 0x03, 0x00, 0x00]),
            101
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[8], &[0x05, 0x24, 0x03, 0x00, 0x00]),
            127
        );
    }

    #[test]
    fn r622gv_49d9f0_restores_global_and_retries_both_pair_slots() {
        assert_eq!(R622GV_49D9F0_MODE_VA, 0x005C_3998);
        assert_eq!(R622GV_49D9F0_MODE, [0u32; 7]);
        assert_eq!(R622GV_49D9F0_TEMP_MODE, 0x10);
        assert_eq!(R622GV_49D9F0_SLOTS, 2);
        assert_eq!(R622GV_49D9F0_SLOT_STRIDE, 0x10);
        assert_eq!(R622GV_49D9F0_A_VA, 0x005B_8490);
        assert_eq!(R622GV_49D9F0_B_VA, 0x005B_8488);
        assert_eq!(R622GV_49D9F0_A0, [0, 0, 0, 0, 0, 0x0686_E4B8, 0]);
        assert_eq!(R622GV_49D9F0_B0, [0, 0, 0, 0, 0, 0x0686_E5A8, 0]);
        assert_eq!(R622GV_49D9F0_A1, [0, 0, 0, 0, 0, 0x0686_BBB0, 0]);
        assert_eq!(R622GV_49D9F0_B1, [0, 0, 0, 0, 0, 0x0686_BCA0, 0]);
        assert_eq!(R622GV_49D9F0_STEP1_EA, 0x0055_2B90);
        assert_eq!(R622GV_49D9F0_STEP2_EA, 0x0055_2B20);
        assert_eq!(R622GV_49D9F0_REPAIR_EA, 0x0049_D8F0);

        fn run(
            a: &[u32; 2],
            b: &[u32; 2],
            old: u32,
            mode: &mut u32,
            log: &mut Vec<&'static str>,
        ) -> u32 {
            *mode = R622GV_49D9F0_TEMP_MODE;
            let mut failure = false;
            for i in 0..2 {
                if a[i] == 0 || b[i] == 0 {
                    failure = true;
                    break;
                }
                log.push("552b90");
                log.push("552b20");
            }
            if failure {
                log.push("49d8f0");
            }
            *mode = old;
            old
        }
        let mut mode = 0;
        let mut log = Vec::new();
        assert_eq!(
            run(
                &[0x0686_E4B8, 0x0686_BBB0],
                &[0x0686_E5A8, 0x0686_BCA0],
                0,
                &mut mode,
                &mut log
            ),
            0
        );
        assert_eq!(log, vec!["552b90", "552b20", "552b90", "552b20"]);
        assert_eq!(mode, 0);
        let mut log = Vec::new();
        assert_eq!(run(&[0, 0], &[0, 0], 0, &mut mode, &mut log), 0);
        assert_eq!(log, vec!["49d8f0"]);
        let mut log = Vec::new();
        assert_eq!(
            run(
                &[0x0686_E4B8, 0x0686_BBB0],
                &[0x0686_E5A8, 0],
                7,
                &mut mode,
                &mut log
            ),
            7
        );
        assert_eq!(log, vec!["552b90", "552b20", "49d8f0"]);
        assert_eq!(mode, 7);

        assert_eq!(
            r622gv_find(R622GV_CODE[9], &[0xA1, 0x98, 0x39, 0x5C, 0x00]),
            15
        );
        assert_eq!(
            r622gv_find(
                R622GV_CODE[9],
                &[0xC7, 0x05, 0x98, 0x39, 0x5C, 0x00, 0x10, 0x00, 0x00, 0x00]
            ),
            23
        );
        assert_eq!(r622gv_find(R622GV_CODE[9], &[0x83, 0x7D, 0xF4, 0x02]), 78);
        assert_eq!(r622gv_find(R622GV_CODE[9], &[0xC1, 0xE0, 0x04]), 41);
        assert_eq!(
            r622gv_find(R622GV_CODE[9], &[0x8B, 0x80, 0x90, 0x84, 0x5B, 0x00]),
            44
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[9], &[0xE8, 0x69, 0x51, 0x0B, 0x00]),
            50
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[9], &[0xE8, 0xE8, 0x50, 0x0B, 0x00]),
            67
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[9], &[0xC7, 0x45, 0xF8, 0x01, 0x00, 0x00, 0x00]),
            114
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[9], &[0xE8, 0x7C, 0xFE, 0xFF, 0xFF]),
            127
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[9], &[0xA3, 0x98, 0x39, 0x5C, 0x00]),
            135
        );
    }

    #[test]
    fn r622gv_436980_walks_1512_stride_table_and_forwards_16_byte_records() {
        assert_eq!(R622GV_436980_TABLE_VA, 0x005E_0B74);
        assert_eq!(R622GV_436980_STRIDE, 1512);
        assert_eq!(R622GV_436980_RECORD_BYTES, 0x10);
        assert_eq!(R622GV_436980_COUNT_OFF, 0);
        assert_eq!(R622GV_436980_PTR_OFF, 4);
        assert_eq!(R622GV_436980_KIND_OFF, 0xC);
        assert_eq!(R622GV_436980_FORWARD_EA, 0x004E_1F10);
        assert_eq!(R622GV_436980_COUNTS[0], [0, 1, 0, 2, 1, 2]);
        assert_eq!(R622GV_436980_COUNTS[5], [0, 0, 0, 0, 0, 0]);
        assert_eq!(R622GV_436980_COUNTS[6], [0, 1, 0, 2, 1, 2]);
        assert_eq!(
            R622GV_436980_PTRS[0],
            [
                0x05C8_1720,
                0x05C8_3FD8,
                0x05C8_6BF3,
                0x05C8_90BE,
                0x05C8_B8C4,
                0x05C8_DB47
            ]
        );
        assert_eq!(
            R622GV_436980_PTRS[1],
            [
                0x032F_1720,
                0x032F_3FD8,
                0x032F_6BF3,
                0x032F_90BE,
                0x032F_B8C4,
                0x032F_DB47
            ]
        );
        assert_eq!(R622GV_436980_PTRS[5], [0u32; 6]);
        assert_eq!(R622GV_436980_PTRS[0][1], 0x05C8_3FD8);
        assert_eq!(R622GV_436980_PTRS[6][1], 0x0327_3FD8);
        assert_eq!(R622GV_436980_IDX1_ENTRY[3] & 0xFFFF, 0x0D);
        assert_eq!(R622GV_436980_IDX4_ENTRY[3] & 0xFFFF, 0x0064);
        assert_eq!(R622GV_436980_IDX3_ENTRIES[1][0], 0x0076_E262);

        fn run(a1: u32, count: u32, ptr: u32, entries: &[[u32; 4]]) -> (u32, u32) {
            if count == 0 {
                return (ptr, 0);
            }
            let mut last = 0;
            let mut i = ptr;
            for e in entries.iter().take(count as usize) {
                last = a1 ^ e[0] ^ e[1] ^ e[2] ^ (e[3] & 0xFFFF);
                i += R622GV_436980_RECORD_BYTES;
            }
            (last, i - ptr)
        }
        let (last, walked) = run(0x1000, 2, 0x05C8_90BE, &R622GV_436980_IDX3_ENTRIES);
        assert_eq!(walked, 0x20);
        assert_eq!(
            last,
            0x1000 ^ 0x0076_E262 ^ 0x0009_D49C ^ 0xFFB4_F612 ^ 0x0D
        );
        assert_eq!(run(0x1000, 0, 0x05C8_1720, &[]), (0x05C8_1720, 0));
        assert_eq!(
            R622GV_436980_COUNTS[0]
                .iter()
                .map(|&c| c as usize)
                .sum::<usize>(),
            6
        );

        assert_eq!(
            r622gv_find(R622GV_CODE[10], &[0x8B, 0x80, 0x74, 0x0B, 0x5E, 0x00]),
            37
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[10], &[0x8B, 0x80, 0x78, 0x0B, 0x5E, 0x00]),
            68
        );
        assert_eq!(r622gv_find(R622GV_CODE[10], &[0xFF, 0x4D, 0xF8]), 77);
        assert_eq!(r622gv_find(R622GV_CODE[10], &[0x83, 0x7D, 0xF8, 0xFF]), 80);
        assert_eq!(r622gv_find(R622GV_CODE[10], &[0x66, 0x8B, 0x40, 0x0C]), 95);
        assert_eq!(r622gv_find(R622GV_CODE[10], &[0x83, 0x45, 0xF4, 0x10]), 133);
        assert_eq!(
            r622gv_find(R622GV_CODE[10], &[0xE8, 0x0B, 0xB5, 0x0A, 0x00]),
            128
        );
    }

    #[test]
    fn r622gv_4c6250_mode_switch_table_and_post_calls() {
        assert_eq!(R622GV_4C6250_MODE_VA, 0x007C_4BF4);
        assert_eq!(R622GV_4C6250_MODE, [0u32; 7]);
        assert_eq!(R622GV_4C6250_VALUE_VA, 0x007C_4CE4);
        assert_eq!(R622GV_4C6250_VALUE, [0u32; 7]);
        assert_eq!(R622GV_4C6250_JT_VA, 0x004C_6230);
        assert_eq!(
            R622GV_4C6250_JT,
            [
                0x004C_629F,
                0x004C_62A6,
                0x004C_62AD,
                0x004C_62B4,
                0x004C_62BB
            ]
        );
        assert_eq!(
            R622GV_4C6250_CASES,
            [
                0x004C_41B0,
                0x004C_4B30,
                0x004C_45C0,
                0x004C_5A30,
                0x004C_4F40
            ]
        );
        assert_eq!(
            R622GV_4C6250_TICK,
            [
                0x04DF_7492,
                0x0501_4659,
                0x0502_616D,
                0x06B1_D092,
                0x06B2_BD05,
                0x0A96_E476,
                0x0AB3_6AD5
            ]
        );
        assert_eq!(R622GV_4C6250_DELTA, [0x22E, 0, 0, 0x29C, 0x2A1, 0, 0]);
        assert_eq!(
            R622GV_4C6250_SCORE,
            [0x174C, 0x174C, 0x174C, 0x174C, 0x174C, 0x1776, 0x1776]
        );
        assert_eq!(R622GV_4C6250_SCORE2, R622GV_4C6250_SCORE);
        assert_eq!(R622GV_4C6250_BLOCK, [0x18A4; 7]);
        assert_eq!(R622GV_4C6250_GETSCORE_EA, 0x0052_C340);
        assert_eq!(R622GV_4C6250_BLOCK_FN_EA, 0x004C_6F40);
        assert_eq!(R622GV_4C6250_INIT_A, 0x3C);
        assert_eq!(R622GV_4C6250_INIT_B, 0x0D);
        for i in 0..5 {
            assert_eq!(
                r622gv_call_target(
                    R622GV_CODE[11],
                    R622GV_EAS[11],
                    (R622GV_4C6250_JT[i] - R622GV_EAS[11]) as usize
                ),
                Some(R622GV_4C6250_CASES[i])
            );
        }
        fn run(mode: u32, log: &mut Vec<&'static str>) {
            log.push("4fbf90");
            log.push("474640");
            log.push("4c2ca0");
            log.push("54753e");
            log.push("555270");
            log.push("54d010");
            match mode {
                0 => log.push("4c41b0"),
                1 => log.push("4c4b30"),
                2 => log.push("4c45c0"),
                3 => log.push("4c5a30"),
                4 => log.push("4c4f40"),
                _ => {}
            }
            log.push("52c340");
            log.push("4c6f40");
        }
        let mut log = Vec::new();
        run(0, &mut log);
        assert!(log.contains(&"4c41b0"));
        assert!(!log.contains(&"4c4b30"));
        assert_eq!(log[log.len() - 2..], ["52c340", "4c6f40"]);
        let mut log = Vec::new();
        run(4, &mut log);
        assert!(log.contains(&"4c4f40"));
        let mut log = Vec::new();
        run(5, &mut log);
        assert_eq!(log.len(), 8);

        assert_eq!(
            r622gv_find(R622GV_CODE[11], &[0xBA, 0x0D, 0x00, 0x00, 0x00]),
            5
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[11], &[0xB8, 0x3C, 0x00, 0x00, 0x00]),
            10
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[11], &[0xE8, 0x2A, 0x5D, 0x03, 0x00]),
            17
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[11], &[0xFF, 0x24, 0x85, 0x30, 0x62, 0x4C, 0x00]),
            72
        );
        assert_eq!(r622gv_find(R622GV_CODE[11], &[0x83, 0xF8, 0x04]), 67);
        assert_eq!(r622gv_find(R622GV_CODE[11], &[0x77, 0x28]), 70);
        assert_eq!(
            r622gv_find(R622GV_CODE[11], &[0xA3, 0x28, 0x4B, 0x7C, 0x00]),
            122
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[11], &[0xA3, 0x14, 0x3C, 0x7C, 0x00]),
            127
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[11], &[0xB8, 0x04, 0x3C, 0x7C, 0x00]),
            132
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[11], &[0xE8, 0x62, 0x0C, 0x00, 0x00]),
            137
        );
    }

    #[test]
    fn r622gv_51c550_gate_and_two_branch_reset() {
        assert_eq!(R622GV_51C550_GATE_A_VA, 0x0082_5D70);
        assert_eq!(R622GV_51C550_GATE_A, [0u32; 7]);
        assert_eq!(R622GV_51C550_GATE_B_VA, 0x0085_3B20);
        assert_eq!(R622GV_51C550_GATE_B, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(R622GV_51C550_LEVEL_VA, 0x007C_4BEC);
        assert_eq!(R622GV_51C550_LEVEL, [0u32; 7]);
        assert_eq!(R622GV_51C550_FLAG_VA, 0x007C_4BE4);
        assert_eq!(R622GV_51C550_FLAG, [0u32; 7]);
        assert_eq!(R622GV_51C550_READY_VA, 0x0085_3B74);
        assert_eq!(R622GV_51C550_READY, [0u32; 7]);
        assert_eq!(R622GV_51C550_OUT_A_VA, 0x0085_3B24);
        assert_eq!(R622GV_51C550_OUT_A, [0, 0, 0, 0, 0, 0, 1]);
        assert_eq!(R622GV_51C550_OUT_B_VA, 0x0085_3B1C);
        assert_eq!(R622GV_51C550_OUT_B, [0u32; 7]);
        assert_eq!(R622GV_51C550_OUT_C_VA, 0x0085_3B18);
        assert_eq!(R622GV_51C550_OUT_C, [0u32; 7]);
        assert_eq!(R622GV_51C550_OUT_D_VA, 0x0085_3B40);
        assert_eq!(R622GV_51C550_OUT_D, [0u32; 7]);
        assert_eq!(R622GV_CODE[12][..6], [0x51, 0x52, 0x56, 0x55, 0x89, 0xE5]);
        assert!(!R622GV_PIN_SAME[12]);

        fn run(
            gate_a: u32,
            gate_b: u32,
            level: u32,
            flag: u32,
            log: &mut Vec<&'static str>,
        ) -> bool {
            if gate_a == 0 && gate_b == 0 {
                return false;
            }
            if level > 1 {
                log.push("reset");
                return false;
            }
            if flag != 0 {
                return false;
            }
            log.push("init");
            true
        }
        let mut log = Vec::new();
        assert!(!run(0, 0, 0, 0, &mut log));
        assert!(log.is_empty());
        assert!(run(0, 1, 0, 0, &mut log));
        assert_eq!(log, vec!["init"]);
        let mut log = Vec::new();
        assert!(!run(0, 1, 2, 0, &mut log));
        assert_eq!(log, vec!["reset"]);
        let mut log = Vec::new();
        assert!(!run(0, 1, 0, 1, &mut log));
        assert!(log.is_empty());

        assert_eq!(
            r622gv_find(R622GV_CODE[12], &[0x83, 0x3D, 0x70, 0x5D, 0x82, 0x00, 0x00]),
            6
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[12], &[0x83, 0x3D, 0x20, 0x3B, 0x85, 0x00, 0x00]),
            15
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[12], &[0x83, 0x3D, 0xEC, 0x4B, 0x7C, 0x00, 0x01]),
            24
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[12], &[0x83, 0x3D, 0xE4, 0x4B, 0x7C, 0x00, 0x00]),
            52
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[12], &[0x89, 0x15, 0x74, 0x3B, 0x85, 0x00]),
            83
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[12], &[0xBA, 0x01, 0x00, 0x00, 0x00]),
            76
        );
    }

    #[test]
    fn r622gv_548980_tears_down_timer_and_clears_globals() {
        assert_eq!(R622GV_548980_ACTIVE_VA, 0x009E_6D34);
        assert_eq!(R622GV_548980_ACTIVE, [128u32; 7]);
        assert_eq!(R622GV_548980_TIMER_VA, 0x009E_6D28);
        assert_eq!(
            R622GV_548980_TIMER,
            [65104, 63408, 63440, 6961, 6961, 37328, 26193]
        );
        assert_eq!(R622GV_548980_PERIOD_VA, 0x009E_6D04);
        assert_eq!(R622GV_548980_PERIOD, [1u32; 7]);
        assert_eq!(R622GV_548980_DELAY_VA, 0x009E_6D10);
        assert_eq!(
            R622GV_548980_DELAY,
            [2932, 2776, 2776, 2776, 2776, 2720, 2728]
        );
        assert_eq!(R622GV_548980_PRECISION_VA, 0x005C_397C);
        assert_eq!(R622GV_548980_PRECISION, [128u32; 7]);
        assert_eq!(R622GV_548980_BUSY_VA, 0x005C_3A8C);
        assert_eq!(R622GV_548980_BUSY, [0u32; 7]);
        assert_eq!(R622GV_548980_CALLBACK_VA, 0x005C_39C0);
        assert_eq!(R622GV_548980_CALLBACK, [0x0054_D5F0; 7]);
        assert_eq!(
            R622GV_548980_PHASE,
            [28672, 20480, 61440, 0, 0, 20480, 40960]
        );
        assert_eq!(R622GV_548980_KILL_SLOT, 0x0058_F6CC);
        assert_eq!(R622GV_548980_PERIOD_SLOT, 0x0058_F6C4);
        assert_eq!(R622GV_548980_DELAY_FREE_EA, 0x0054_69E0);
        assert_eq!(R622GV_548980_PUMP_EA, 0x0054_6790);

        struct State {
            active: u32,
            precision: u32,
            timer: u32,
            period: u32,
            delay: u32,
            busy: u32,
            callback: u32,
            phase: u32,
        }
        fn run(st: &mut State, log: &mut Vec<&'static str>) {
            if st.active == 0 {
                return;
            }
            st.active = 0;
            st.precision = 0;
            if st.timer != 0 {
                log.push("kill");
                st.timer = 0;
            }
            log.push("timeEndPeriod");
            if st.delay != 0 {
                log.push("delay_free");
                st.delay = 0;
            }
            while st.timer != 0 && st.delay != 0 {
                log.push("pump");
            }
            st.busy = 0;
            st.period = 0;
            st.timer = 0;
            st.callback = 0;
            st.phase = 0;
        }
        let mut st = State {
            active: 128,
            precision: 128,
            timer: 65104,
            period: 1,
            delay: 2932,
            busy: 0,
            callback: 0x0054_D5F0,
            phase: 28672,
        };
        let mut log = Vec::new();
        run(&mut st, &mut log);
        assert_eq!(log, vec!["kill", "timeEndPeriod", "delay_free"]);
        assert_eq!(
            (st.active, st.precision, st.timer, st.period, st.delay),
            (0, 0, 0, 0, 0)
        );
        assert_eq!((st.busy, st.callback, st.phase), (0, 0, 0));
        let mut idle = State {
            active: 0,
            precision: 128,
            timer: 65104,
            period: 1,
            delay: 2932,
            busy: 0,
            callback: 0x0054_D5F0,
            phase: 28672,
        };
        let mut log = Vec::new();
        run(&mut idle, &mut log);
        assert!(log.is_empty());
        assert_eq!(idle.precision, 128);
        assert_eq!(idle.timer, 65104);

        assert_eq!(
            r622gv_find(R622GV_CODE[13], &[0x83, 0x3D, 0x34, 0x6D, 0x9E, 0x00, 0x00]),
            5
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[13], &[0x8B, 0x35, 0x28, 0x6D, 0x9E, 0x00]),
            16
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[13], &[0x89, 0x0D, 0x34, 0x6D, 0x9E, 0x00]),
            22
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[13], &[0x89, 0x0D, 0x7C, 0x39, 0x5C, 0x00]),
            28
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[13], &[0x2E, 0xFF, 0x15, 0xCC, 0xF6, 0x58, 0x00]),
            118
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[13], &[0x2E, 0xFF, 0x15, 0xC4, 0xF6, 0x58, 0x00]),
            45
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[13], &[0xE8, 0xDC, 0xDF, 0xFF, 0xFF]),
            127
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[13], &[0xB8, 0x01, 0x00, 0x00, 0x00]),
            134
        );
        assert_eq!(
            r622gv_find(R622GV_CODE[13], &[0xE8, 0x80, 0xDD, 0xFF, 0xFF]),
            139
        );
    }
}
