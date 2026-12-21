//! Round 618 Batch FQ -- dump-numeric alignment of 14 functions (72-74 B).
//!
//! Evidence: every code byte, direct `call rel32` target and immediate below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! The dump globals/tables quoted in the tests were read through the same kit.
//! No image or perceptual metric is used.
//!
//! Caller contexts (from `re/decompiled/all`):
//! | EA | size | caller | meaning |
//! |---|---|---|---|
//! | 0x0055E120 | 72 | 0x00560290 | registry find -> 55CFE0(10, cs, a1, a3); obj[0x2c]=node; 55D0D0 |
//! | 0x005679C0 | 72 | 0x005544A0 | EnterCriticalSection for slot ~a1 in 5C6244 table |
//! | 0x00567A10 | 72 | 0x005544A0 | LeaveCriticalSection for the same slot |
//! | 0x00453D30 | 73 | 0x004F7A60 | SEH frame + SetErrorMode(2) + probe [0x190] |
//! | 0x005047F8 | 73 | main_ | SingleProcAffinity -> SetProcessAffinityMask; 825D54=NoMovies |
//! | 0x005054E0 | 73 | 0x00505530 | 28-byte record list walk, add/remove dispatch |
//! | 0x00522370 | 73 | 0x005115C0 | clear +0xC/+0x10 of 655B9C+1 entries (stride 0x3614) |
//! | 0x00539E10 | 73 | 0x00539F80 | 90/75/+15 -> 105 in all 7 dumps |
//! | 0x0054A860 | 73 | 0x0054A8B8 | fill 768 dwords with -1, call 566850 a2 times |
//! | 0x00576ED0 | 73 | 0x00576F60 | lookup in a1+0x54 context, clamp result[2] |
//! | 0x0058832C | 73 | 0x00588CE0 | 54-centre symmetric 6-tap f32 filter |
//! | 0x00452030 | 74 | 0x004739E0 | case-insensitive manufacturer name lookup |
//! | 0x00472200 | 74 | 0x00472400 | linked-list head/tail snapshot pair |
//! | 0x00474790 | 74 | 0x004C2FF0 | table 68A5C0[50*a2+a1] -> 473450(ptr+0x31C) |

#![allow(dead_code)]

pub const R618FQ_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

// ---- generated from the seven sparse dumps by build/recon/agent_round618/batch_fq/gen_consts_fq.py

pub const R618FQ_NAMES: [&str; 14] = [
    "sub_55E120",
    "sub_5679C0",
    "sub_567A10",
    "sub_453D30",
    "sub_5047F8",
    "sub_5054E0",
    "sub_522370",
    "sub_539E10",
    "sub_54A860",
    "sub_576ED0",
    "sub_58832C",
    "sub_452030",
    "sub_472200",
    "sub_474790",
];

pub const R618FQ_EAS: [u32; 14] = [
    0x0055E120, 0x005679C0, 0x00567A10, 0x00453D30, 0x005047F8, 0x005054E0, 0x00522370, 0x00539E10,
    0x0054A860, 0x00576ED0, 0x0058832C, 0x00452030, 0x00472200, 0x00474790,
];

pub const R618FQ_SIZES: [u16; 14] = [72, 72, 72, 73, 73, 73, 73, 73, 73, 73, 73, 74, 74, 74];

pub const R618FQ_CODE_SHA256: [&str; 14] = [
    "54d10147ff767f6d9a9999ee37469ef28dfb22f190216f42c167ef7e3e3fca0b",
    "b4c7a36679e0e9f116602240fae8e4200465b5f81bb0356a37d2da6344b58467",
    "0f917e04f30c092c880f2522f78c617fa83b5cdc83cf60f1d0c4866cc559060b",
    "beeeda76167f00a8a1df4ced75c05fd811155cf7cd152664ac4260e4b18f6a19",
    "798f63392ec95fa0519712a2fdafa4f72f56bb38dbc61c7a9e8c00d7552d7a4b",
    "34cce6e5af4aed830b9fe41313f7a89ed7e5fb921bfab6580722201c3e5103e9",
    "2fe44a4f10ad14e7fe8ae63cdd801b0f49ec757dfa26bd2b23a0e536b4dc16bb",
    "062dc87e5a89bcdd3ad1a8fcb6f4c0d974006abcce9dbdbf0892dc62f657825e",
    "aa240c6cdc0faa133fec265b2b8499bca57f89aa84e959caab8bd603343add5e",
    "3be77fd1aefffe22414d17e425b996d4e0886eaa7ece23e6fded1fd1744efcb9",
    "83b6d73363d9b54de98eb2311075ceb26682ef1468a1d742d582531a58df0ad5",
    "27c6a8d3ec11ad76fa56187445982e6183969e974e1cf9d1e25a48ef809dc64c",
    "d683a62597f30857050b5de60292c4436d7a5dd107605eef14a09332e6ce46f6",
    "aeda629278201a193f11b0ee0cabbab1e9eab331743b24eea8611772958e7367",
];

pub const R618FQ_CODE_FNV64: [u64; 14] = [
    0x00DE1A2D622A2648,
    0x7745FEE567E9F0A0,
    0xF275AD559F3F4ADD,
    0xEAD6CDD729334283,
    0x24C3DB4FB6624BAF,
    0x93E68F83DD3209B0,
    0x2748916C7197AC7F,
    0x06C499967F8770EE,
    0x075BB29B592D25CB,
    0x84E679491AF83589,
    0xA5F7E37A4790F838,
    0x75401CC5F3611796,
    0xB146CDD3C2FC53A5,
    0x94E172430F09DA4E,
];

pub const R618FQ_CODE: [&[u8]; 14] = [
    // sub_55E120 72 B
    &[
        0x56, 0x57, 0x55, 0x89, 0xD7, 0x89, 0xDD, 0xBA, 0xE0, 0xCE, 0x55, 0x00, 0x89, 0xC3, 0xB8,
        0xF8, 0xDA, 0x9E, 0x00, 0xE8, 0x68, 0x01, 0x01, 0x00, 0x89, 0xC6, 0x85, 0xC0, 0x75, 0x04,
        0x5D, 0x5F, 0x5E, 0xC3, 0x51, 0x8B, 0x40, 0x0C, 0xE8, 0xF5, 0x9A, 0x00, 0x00, 0x89, 0xEB,
        0x89, 0xFA, 0x89, 0xC1, 0xB8, 0x0A, 0x00, 0x00, 0x00, 0xE8, 0x85, 0xEE, 0xFF, 0xFF, 0x89,
        0x70, 0x2C, 0xE8, 0x6D, 0xEF, 0xFF, 0xFF, 0x59, 0x5D, 0x5F, 0x5E, 0xC3,
    ],
    // sub_5679C0 72 B
    &[
        0x52, 0x8B, 0x15, 0x44, 0x62, 0x5C, 0x00, 0xF7, 0xD0, 0x85, 0xD2, 0x74, 0x16, 0x85, 0xC0,
        0x7C, 0x12, 0x3B, 0x05, 0x40, 0x62, 0x5C, 0x00, 0x7D, 0x0A, 0xC1, 0xE0, 0x05, 0x01, 0xD0,
        0x80, 0x38, 0x00, 0x75, 0x04, 0x31, 0xC0, 0x5A, 0xC3, 0x51, 0x53, 0x8A, 0x40, 0x01, 0x25,
        0xFF, 0x00, 0x00, 0x00, 0x8B, 0x1C, 0x85, 0xB0, 0x12, 0xA1, 0x00, 0x53, 0xFF, 0x15, 0xF0,
        0xF4, 0x58, 0x00, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x5B, 0x59, 0x5A, 0xC3,
    ],
    // sub_567A10 72 B
    &[
        0x52, 0x8B, 0x15, 0x44, 0x62, 0x5C, 0x00, 0xF7, 0xD0, 0x85, 0xD2, 0x74, 0x16, 0x85, 0xC0,
        0x7C, 0x12, 0x3B, 0x05, 0x40, 0x62, 0x5C, 0x00, 0x7D, 0x0A, 0xC1, 0xE0, 0x05, 0x01, 0xD0,
        0x80, 0x38, 0x00, 0x75, 0x04, 0x31, 0xC0, 0x5A, 0xC3, 0x51, 0x53, 0x8A, 0x40, 0x01, 0x25,
        0xFF, 0x00, 0x00, 0x00, 0x8B, 0x1C, 0x85, 0xB0, 0x12, 0xA1, 0x00, 0x53, 0xFF, 0x15, 0xD0,
        0xF5, 0x58, 0x00, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x5B, 0x59, 0x5A, 0xC3,
    ],
    // sub_453D30 73 B
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x20, 0x8D, 0x45, 0xE0, 0xBA, 0x06, 0x08, 0x5B,
        0x00, 0xE8, 0xF3, 0x96, 0x0F, 0x00, 0x6A, 0x02, 0x89, 0x55, 0xEC, 0x2E, 0xFF, 0x15, 0x30,
        0xF6, 0x58, 0x00, 0x30, 0xE4, 0x88, 0x65, 0xF0, 0xB8, 0x90, 0x01, 0x00, 0x00, 0x8A, 0x00,
        0x88, 0x45, 0xFC, 0x8A, 0x45, 0xFC, 0xFE, 0x45, 0xFC, 0xC6, 0x45, 0xF0, 0xFF, 0x8B, 0x45,
        0xE0, 0x64, 0xA3, 0x00, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0xC3,
    ],
    // sub_5047F8 73 B
    &[
        0x60, 0xBD, 0x10, 0xA7, 0x59, 0x00, 0xBB, 0x30, 0xA7, 0x59, 0x00, 0x31, 0xD2, 0xE8, 0xE6,
        0x21, 0x06, 0x00, 0x85, 0xC0, 0x74, 0x20, 0xB8, 0xF8, 0xA7, 0x59, 0x00, 0xBA, 0x08, 0xA8,
        0x59, 0x00, 0xE8, 0xDF, 0x20, 0x06, 0x00, 0x85, 0xC0, 0x74, 0x0D, 0x89, 0xC3, 0xFF, 0x15,
        0x3C, 0xF5, 0x58, 0x00, 0x6A, 0x01, 0x50, 0xFF, 0xD3, 0xBB, 0x24, 0xA7, 0x59, 0x00, 0x31,
        0xD2, 0xE8, 0xB6, 0x21, 0x06, 0x00, 0xA3, 0x54, 0x5D, 0x82, 0x00, 0x61, 0xC3,
    ],
    // sub_5054E0 73 B
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x89, 0x5D, 0xFC,
        0x8B, 0x45, 0xF8, 0x83, 0x78, 0x04, 0x00, 0x74, 0x2D, 0x83, 0x7D, 0xFC, 0x00, 0x74, 0x10,
        0x8B, 0x55, 0xF8, 0x8B, 0x52, 0x04, 0x8B, 0x45, 0xF4, 0xE8, 0xA4, 0xFF, 0xFF, 0xFF, 0xEB,
        0x0E, 0x8B, 0x55, 0xF8, 0x8B, 0x52, 0x04, 0x8B, 0x45, 0xF4, 0xE8, 0x64, 0xFF, 0xFF, 0xFF,
        0x8B, 0x45, 0xF8, 0x83, 0x45, 0xF8, 0x1C, 0xEB, 0xCA, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    // sub_522370 73 B
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x31, 0xD2, 0x89, 0x55, 0xFC, 0xEB, 0x06, 0x8B,
        0x45, 0xFC, 0xFF, 0x45, 0xFC, 0xA1, 0x9C, 0x5B, 0x65, 0x00, 0x40, 0x3B, 0x45, 0xFC, 0x7E,
        0x25, 0x69, 0x55, 0xFC, 0x14, 0x36, 0x00, 0x00, 0xA1, 0x04, 0x75, 0x86, 0x00, 0xC7, 0x44,
        0x02, 0x0C, 0x00, 0x00, 0x00, 0x00, 0x69, 0x55, 0xFC, 0x14, 0x36, 0x00, 0x00, 0xC7, 0x44,
        0x02, 0x10, 0x00, 0x00, 0x00, 0x00, 0xEB, 0xCA, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    // sub_539E10 73 B
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0xBA, 0x5A, 0x00, 0x00, 0x00, 0x89, 0x55, 0xFC,
        0xA1, 0x50, 0x3D, 0x7C, 0x00, 0x85, 0xC0, 0x76, 0x07, 0x83, 0xF8, 0x01, 0x74, 0x07, 0xEB,
        0x0E, 0x89, 0x55, 0xFC, 0xEB, 0x10, 0xC7, 0x45, 0xFC, 0x4B, 0x00, 0x00, 0x00, 0xEB, 0x07,
        0xC7, 0x45, 0xFC, 0x5A, 0x00, 0x00, 0x00, 0x83, 0x3D, 0x5C, 0x3D, 0x7C, 0x00, 0x00, 0x74,
        0x04, 0x83, 0x45, 0xFC, 0x0F, 0x8B, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    // sub_54A860 73 B
    &[
        0x53, 0x51, 0x56, 0x57, 0x81, 0xEC, 0x00, 0x0C, 0x00, 0x00, 0x89, 0xC6, 0x89, 0xD7, 0xBA,
        0xFF, 0xFF, 0xFF, 0xFF, 0x31, 0xC9, 0x83, 0xC1, 0x0C, 0x89, 0x54, 0x0C, 0xF4, 0x81, 0xF9,
        0x00, 0x0C, 0x00, 0x00, 0x75, 0xF1, 0x31, 0xC9, 0x85, 0xFF, 0x7E, 0x12, 0x89, 0xE3, 0x89,
        0xCA, 0x89, 0xF0, 0x41, 0xE8, 0xBA, 0xBF, 0x01, 0x00, 0x39, 0xF9, 0x7C, 0xF0, 0x8B, 0xC0,
        0x31, 0xC0, 0x81, 0xC4, 0x00, 0x0C, 0x00, 0x00, 0x5F, 0x5E, 0x59, 0x5B, 0xC3,
    ],
    // sub_576ED0 73 B
    &[
        0x53, 0x51, 0x89, 0xC3, 0x8D, 0x48, 0x54, 0x89, 0xC8, 0xE8, 0x22, 0x73, 0xFF, 0xFF, 0x81,
        0xE2, 0xFF, 0x00, 0x00, 0x00, 0xE8, 0x17, 0xFD, 0xFF, 0xFF, 0x89, 0xC2, 0x89, 0xC8, 0xE8,
        0x4E, 0x74, 0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x16, 0x8B, 0x13, 0x66, 0x8B, 0x52, 0x32, 0x81,
        0xE2, 0xFF, 0xFF, 0x00, 0x00, 0xD1, 0xFA, 0x8B, 0x48, 0x08, 0x42, 0x39, 0xCA, 0x7F, 0x03,
        0x59, 0x5B, 0xC3, 0xC7, 0x40, 0x08, 0x00, 0x00, 0x00, 0x00, 0x59, 0x5B, 0xC3,
    ],
    // sub_58832C 73 B
    &[
        0x52, 0x89, 0xC2, 0x8D, 0x90, 0xB0, 0x01, 0x00, 0x00, 0xDD, 0x05, 0xFC, 0xB5, 0x5A, 0x00,
        0xDD, 0x05, 0xF4, 0xB5, 0x5A, 0x00, 0xDD, 0x05, 0xEC, 0xB5, 0x5A, 0x00, 0xD9, 0x40, 0xFC,
        0xD8, 0x40, 0x04, 0xD8, 0xC9, 0xD9, 0x40, 0xF4, 0xD8, 0x40, 0x0C, 0xD8, 0xCB, 0xDE, 0xC1,
        0xD9, 0x40, 0xEC, 0xD8, 0x40, 0x14, 0xD8, 0xCC, 0xDE, 0xC1, 0x83, 0xC0, 0x08, 0xD9, 0x58,
        0xF8, 0x39, 0xD0, 0x75, 0xDA, 0xDD, 0xD8, 0xDD, 0xD8, 0xDD, 0xD8, 0x5A, 0xC3,
    ],
    // sub_452030 74 B
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x31, 0xD2, 0x89, 0x55, 0xFC,
        0xEB, 0x06, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x3B, 0x05, 0x10, 0xEC,
        0x67, 0x00, 0x7D, 0x1E, 0x8B, 0x45, 0xFC, 0x8B, 0x14, 0x85, 0x44, 0xEB, 0x67, 0x00, 0x8B,
        0x45, 0xF8, 0xE8, 0x1C, 0x55, 0x0F, 0x00, 0x85, 0xC0, 0x75, 0xD9, 0x8B, 0x45, 0xFC, 0x89,
        0xEC, 0x5D, 0x5A, 0xC3, 0xB8, 0xFF, 0xFF, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    // sub_472200 74 B
    &[
        0x52, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x89, 0xF2, 0x89, 0x45, 0xFC, 0x8B, 0x45,
        0xFC, 0x89, 0x45, 0xEC, 0x83, 0x7D, 0xFC, 0x00, 0x74, 0x1A, 0x8B, 0x45, 0xFC, 0x83, 0x38,
        0x00, 0x75, 0x08, 0x8B, 0x45, 0xFC, 0x89, 0x45, 0xF0, 0xEB, 0x0A, 0x8B, 0x45, 0xFC, 0x8B,
        0x00, 0x89, 0x45, 0xFC, 0xEB, 0xE0, 0x8D, 0x7D, 0xF4, 0x8D, 0x75, 0xEC, 0xA5, 0xA5, 0x8D,
        0x75, 0xF4, 0x89, 0xD7, 0xA5, 0xA5, 0x89, 0xD0, 0x89, 0xEC, 0x5D, 0x5F, 0x5A, 0xC3,
    ],
    // sub_474790 74 B
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x8B, 0x55, 0xF8,
        0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0xC1, 0xE0, 0x03, 0x01, 0xD0, 0x8B,
        0x55, 0xF4, 0xC1, 0xE2, 0x02, 0x8B, 0x84, 0xC2, 0xC0, 0xA5, 0x68, 0x00, 0x89, 0x45, 0xFC,
        0x83, 0x7D, 0xFC, 0x00, 0x75, 0x06, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3, 0x8B, 0x45, 0xFC,
        0x05, 0x1C, 0x03, 0x00, 0x00, 0xE8, 0x7A, 0xEC, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0xC3,
    ],
];

/// Direct `call rel32` sites: (offset from function EA, absolute target).
pub const R618FQ_DIRECT_CALLS: [&[(u8, u32)]; 14] = [
    &[
        (0x13, 0x0056E2A0),
        (0x26, 0x00567C40),
        (0x36, 0x0055CFE0),
        (0x3E, 0x0055D0D0),
    ],
    &[],
    &[],
    &[(0x10, 0x0054D438)],
    &[(0x0D, 0x005669F0), (0x20, 0x005668FC), (0x3D, 0x005669F0)],
    &[(0x27, 0x005054B0), (0x37, 0x00505480)],
    &[],
    &[],
    &[(0x31, 0x00566850)],
    &[(0x09, 0x0056E200), (0x14, 0x00576C00), (0x1D, 0x0056E340)],
    &[],
    &[(0x2F, 0x00547580)],
    &[],
    &[(0x41, 0x00473450)],
];

/// `dword_5C6240` (table count) in the seven dumps: 64.
pub const R618FQ_5C6240: [u32; 7] = [0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40];
pub const R618FQ_5C6244: [u32; 7] = [
    0x1bc20000, 0x1bb50000, 0x1bb50000, 0x1bb60000, 0x1bb40000, 0x1bca0000, 0x18f90000,
];
/// The only active 32-byte slot in all seven dumps: ([+0]=flag, [+1]=cs index).
pub const R618FQ_5C6244_ACTIVE: (u8, u8) = (1, 4);
pub const R618FQ_A112B0_CS4: [u32; 7] = [
    0xb40e60, 0x1f0e60, 0x1f0e60, 0x28f0e60, 0x1f0e60, 0xa80e60, 0x1f0e60,
];

// sub_55E120 registry object 0x009EDAF8: +8 linked-list head, +4 field, +0x10 callback ptr.
pub const R618FQ_55E120_9EDAF8_HEAD: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R618FQ_55E120_9EDAF8_FIELD1: [u32; 7] = [0x2, 0x2, 0x2, 0x2, 0x2, 0x2, 0x2];
pub const R618FQ_55E120_9EDAF8_FIELD4: [u32; 7] = [
    0x56dda0, 0x56dda0, 0x56dda0, 0x56dda0, 0x56dda0, 0x56dda0, 0x56dda0,
];
pub const R618FQ_55E120_9EDAF8: u32 = 0x009EDAF8;
pub const R618FQ_55E120_PREDICATE: u32 = 0x0055CEE0;

// sub_453D30: page 0x190 is unmapped in all seven dumps; SetErrorMode IAT slot values.
pub const R618FQ_453D30_190_MAPPED: [bool; 7] = [false; 7];
pub const R618FQ_453D30_SETMODE_IAT: [u32; 7] = [
    0x761a08b0, 0x761a08b0, 0x761a08b0, 0x761a08b0, 0x761a08b0, 0x767308b0, 0x767308b0,
];
pub const R618FQ_453D30_SCOPE_TABLE: u32 = 0x005B0806;
pub const R618FQ_453D30_HANDLER: u32 = 0x0054D46A;

// sub_5047F8 strings at 0x59A710.. and the written global dword_825D54.
pub const R618FQ_5047F8_NFS4: &[u8] = b"NFS4";
pub const R618FQ_5047F8_KEY_AFFINITY: &[u8] = b"SingleProcAffinity";
pub const R618FQ_5047F8_DLL: &[u8] = b"KERNEL32.DLL";
pub const R618FQ_5047F8_EXPORT: &[u8] = b"SetProcessAffinityMask";
pub const R618FQ_5047F8_KEY_NOMOVIES: &[u8] = b"NoMovies";
pub const R618FQ_825D54: [u32; 7] = [0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x1];
pub const R618FQ_5047F8_GETCURRENTPROCESS_IAT: [u32; 7] = [
    0x761a30f0, 0x761a30f0, 0x761a30f0, 0x761a30f0, 0x761a30f0, 0x767330f0, 0x767330f0,
];

// sub_5054E0: off_5BEB50 points at four 28-byte-record tables identical in 7/7 dumps.
pub const R618FQ_5054E0_PTRS: [u32; 4] = [0x005BE958, 0x005BE9C8, 0x005BEA70, 0x005BEAE0];
pub const R618FQ_5054E0_TABLES: [&[(u32, u32)]; 4] = [
    &[
        (0x006D6FB4, 0x0059E0A0),
        (0x006D70CC, 0x0059E0A5),
        (0x006D7644, 0x0059E0AA),
    ],
    &[
        (0x006D71E4, 0x0059E0B0),
        (0x006D72FC, 0x0059E0B4),
        (0x006D7414, 0x0059E0B8),
        (0x006D752C, 0x0059E0BD),
        (0x006D7644, 0x0059E0C2),
    ],
    &[
        (0x006D6D84, 0x0059E0C8),
        (0x006D6E9C, 0x0059E0CE),
        (0x006D7644, 0x0059E0D4),
    ],
    &[
        (0x006D6B54, 0x0059E0DA),
        (0x006D6C6C, 0x0059E0E0),
        (0x006D7644, 0x0059E0E6),
    ],
];

// sub_522370: count 655B9C, base 867504, stride 0x3614; fields +0xC/+0x10 were all zero.
pub const R618FQ_655B9C: [u32; 7] = [0x87, 0x87, 0x87, 0x87, 0x87, 0x0, 0x87];
pub const R618FQ_867504: [u32; 7] = [
    0x6182f78, 0x37faf18, 0x38ab2a8, 0x3812f78, 0x37f99e0, 0x0, 0x377af18,
];
pub const R618FQ_522370_STRIDE: u32 = 0x3614;
pub const R618FQ_522370_ZERO_OFFSETS: [u32; 2] = [0x0C, 0x10];

// sub_539E10 branch globals (7/7 dumps: 7C3D50=0, 7C3D5C=1 -> 105).
pub const R618FQ_7C3D50: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R618FQ_7C3D5C: [u32; 7] = [0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x1];

// sub_54A860: 0xC00-byte local table (768 dwords) filled with -1; callers pass
// *(u16*)(dword_9F0038[3*slot] + 6) -- the 4 counts below, in all seven dumps.
pub const R618FQ_9F0038_COUNTS: [[u16; 4]; 7] = [
    [84, 4, 128, 4],
    [84, 4, 128, 4],
    [84, 4, 128, 4],
    [84, 4, 128, 4],
    [84, 4, 128, 4],
    [38, 0, 0, 0],
    [84, 4, 128, 4],
];

// sub_576ED0: struct offsets from the dumped bytes.
pub const R618FQ_576ED0_CTX_OFF: u32 = 0x54;
pub const R618FQ_576ED0_WORD_OFF: u32 = 0x32;
pub const R618FQ_576ED0_SLOT2_OFF: u32 = 0x08;

// sub_58832C 6-neighbour filter doubles (bits measured in 7/7 dumps).
pub const R618FQ_58832C_W1_BITS: u64 = 0x3FE31DC92E87A7D5; // +-1 float
pub const R618FQ_58832C_W3_BITS: u64 = 0xBFBD55DF5A98FDBD; // +-3 floats
pub const R618FQ_58832C_W5_BITS: u64 = 0x3F927728AB6FDAD9; // +-5 floats
pub const R618FQ_58832C_END_OFF: u32 = 0x1B0;
pub const R618FQ_58832C_STEP: u32 = 0x08;

// sub_452030: manufacturer-name table 67EB44 (count 67EC10=12 in 7/7 dumps).
pub const R618FQ_67EC10: [u32; 7] = [12; 7];
pub const R618FQ_67EB44_NAMES: [&[u8]; 12] = [
    b"Ferrari",
    b"Lamborghini",
    b"Ford",
    b"Mercedes",
    b"ItalDesign",
    b"McLaren",
    b"Jaguar",
    b"BMW",
    b"Porsche",
    b"Chevrolet",
    b"Pontiac",
    b"Nissan",
];

// sub_472200: dword_68A224 23-node chain (same length in 7/7 dumps), offsets from head.
pub const R618FQ_68A224: [u32; 7] = [
    0x52ef880, 0x295f880, 0x2a0f880, 0x297f880, 0x295f880, 0x295f880, 0x28df880,
];
pub const R618FQ_472200_CHAIN_OFFSETS: [i32; 23] = [
    0, 2616, -2176, -4336, 5288, 7928, 15320, 12768, 17936, 10584, 22688, 25248, 27768, 30384,
    46456, 33024, 35648, 37800, 39952, 42120, 44288, 49088, 20528,
];
pub const R618FQ_472200_TAIL_OFFSET: u32 = 0x5030;

// sub_474790: 68A5C0 rows hold 50 pointers each; 68A9A8 counts [13,2,5,4,2].
pub const R618FQ_68A9A8: [u32; 5] = [13, 2, 5, 4, 2];
pub const R618FQ_7C4D04: [u32; 7] = [2; 7];
pub const R618FQ_474790_ROW2: [u32; 5] = [0x52ef880, 0x52f3458, 0x52f2a60, 0x52f5120, 0x52f7980];
pub const R618FQ_474790_DISPATCH_OFF: u32 = 0x31C;

/* END_GENERATED */

pub fn r618fq_fnv64(data: &[u8]) -> u64 {
    let mut h = 0xCBF2_9CE4_8422_2325u64;
    for &b in data {
        h ^= b as u64;
        h = h.wrapping_mul(0x100_0000_01B3);
    }
    h
}

/// Resolve a direct `call rel32` at `off` (5-byte form) inside a dumped body.
pub fn r618fq_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let w = code.get(off..off + 5)?;
    if w[0] != 0xE8 {
        return None;
    }
    let rel = i32::from_le_bytes([w[1], w[2], w[3], w[4]]);
    Some(
        ea.wrapping_add(off as u32)
            .wrapping_add(5)
            .wrapping_add(rel as u32),
    )
}

// ===========================================================================
// 0x0055E120 -- 72 B: registry lookup, then `sub_55CFE0(10, cs, a1, a3)`,
// store the registry node at object+0x2C and submit it via `sub_55D0D0`.
// Caller 0x00560290. Lookup head at 0x009EDAF8+8 is 0 in all 7 dumps.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R618fq55e120Node {
    pub address: u32,
    pub field_0c: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R618fq55e120Built {
    pub object: u32,
    pub field_2c: u32,
}

pub fn r618fq_55e120(
    arg_eax: u32,
    arg_edx: u32,
    arg_ebx: u32,
    mut find: impl FnMut(u32) -> Option<R618fq55e120Node>,
    mut cs_of: impl FnMut(u32) -> u32,
    mut create: impl FnMut(u32, u32, u32, u32) -> u32,
    mut register: impl FnMut(R618fq55e120Built) -> u32,
) -> u32 {
    let node = match find(arg_eax) {
        Some(n) => n,
        None => return 0,
    };
    let cs = cs_of(node.field_0c);
    let object = create(10, cs, arg_edx, arg_ebx);
    register(R618fq55e120Built {
        object,
        field_2c: node.address,
    })
}

// ===========================================================================
// 0x005679C0 / 0x00567A10 -- 72 B each: Enter/LeaveCriticalSection on the
// slot for `~a1` in the 32-byte-stride table at 0x005C6244, count 5C6240.
// Only slot 0 is active in all 7 dumps: flag=1, CS index=4.
// ===========================================================================

/// Shared guard of 0x005679C0 and 0x00567A10: `Some(cs_index)` if the slot
/// for `~a1` exists, has a non-zero flag and `count = 5C6240`.
pub fn r618fq_5c6244_slot(a1: u32, count: u32, table: &[(u8, u8)]) -> Option<u8> {
    if table.is_empty() {
        return None; // dword_5C6244 == 0
    }
    let v1 = !a1;
    if (v1 as i32) < 0 || v1 >= count {
        return None;
    }
    let slot = *table.get(v1 as usize)?;
    if slot.0 == 0 {
        return None;
    }
    Some(slot.1)
}

pub fn r618fq_5679c0(a1: u32, count: u32, table: &[(u8, u8)], mut enter: impl FnMut(u8)) -> u32 {
    match r618fq_5c6244_slot(a1, count, table) {
        Some(cs) => {
            enter(cs);
            1
        }
        None => 0,
    }
}

pub fn r618fq_567a10(a1: u32, count: u32, table: &[(u8, u8)], mut leave: impl FnMut(u8)) -> u32 {
    match r618fq_5c6244_slot(a1, count, table) {
        Some(cs) => {
            leave(cs);
            1
        }
        None => 0,
    }
}

// ===========================================================================
// 0x00453D30 -- 73 B: install SEH frame via 0x54D438, SetErrorMode(2) through
// the IAT slot 0x0058F630, probe byte [0x00000190] inside the frame, remove
// the frame.  Page 0x190 is unmapped in all 7 dumps.  At `ret` EAX holds the
// restored previous fs:[0]; the decompiler's returned byte is the probe local;
// caller 0x004F7A60 ignores the return value.
// ===========================================================================

pub fn r618fq_453d30(
    mut set_error_mode: impl FnMut(u32) -> u32,
    mut probe_190: impl FnMut() -> Option<u8>,
) -> Option<u8> {
    set_error_mode(2);
    probe_190()
}

// ===========================================================================
// 0x005047F8 -- 73 B: startup config.
//   if GetPrivateProfileInt("NFS4","SingleProcAffinity",0) != 0:
//       f = GetProcAddress(KERNEL32.DLL, "SetProcessAffinityMask")
//       if f: f(GetCurrentProcess(), 1)
//   dword_825D54 = GetPrivateProfileInt("NFS4","NoMovies",0)
// Strings observed at 0x59A710/59A730/59A724/59A7F8/59A808; 825D54=1 in 7/7.
// ===========================================================================

pub fn r618fq_5047f8(
    mut ini_int: impl FnMut(&[u8], &[u8], i32) -> i32,
    mut resolve_export: impl FnMut(&[u8], &[u8]) -> Option<u32>,
    mut current_process: impl FnMut() -> u32,
    mut call_affinity: impl FnMut(u32, u32, i32),
) -> i32 {
    if ini_int(R618FQ_5047F8_NFS4, R618FQ_5047F8_KEY_AFFINITY, 0) != 0 {
        if let Some(proc_addr) = resolve_export(R618FQ_5047F8_DLL, R618FQ_5047F8_EXPORT) {
            let handle = current_process();
            call_affinity(proc_addr, handle, 1);
        }
    }
    ini_int(R618FQ_5047F8_NFS4, R618FQ_5047F8_KEY_NOMOVIES, 0)
}

// ===========================================================================
// 0x005054E0 -- 73 B: walk 28-byte records until payload (+4)==0; call
// 5054B0(obj,payload) when a3!=0 else 505480(obj,payload).  Returns the
// terminator record pointer.  Four dumped tables at 0x5BEB50: 3,5,3,3 records.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R618fq5054e0Record {
    pub field0: u32,
    pub payload: u32,
}

pub const R618FQ_5054E0_RECORD_BYTES: usize = 28;

pub fn r618fq_5054e0(
    records: &[R618fq5054e0Record],
    flag: bool,
    mut add: impl FnMut(u32),
    mut remove: impl FnMut(u32),
) -> Option<usize> {
    let mut i = 0usize;
    loop {
        let rec = *records.get(i)?;
        if rec.payload == 0 {
            return Some(i);
        }
        if flag {
            add(rec.payload);
        } else {
            remove(rec.payload);
        }
        i += 1;
    }
}

// ===========================================================================
// 0x00522370 -- 73 B: for i in 0..=dword_655B9C clear +0xC and +0x10 of the
// 0x3614-stride entry at dword_867504; returns 655B9C+1.  6 dumps: 135 and a
// mapped base (fields already zero); dialog: 0 and null.  Caller 0x005115C0.
// ===========================================================================

pub const R618FQ_522370_STRIDE_WORDS: usize = (R618FQ_522370_STRIDE / 4) as usize;

pub fn r618fq_522370(count: u32, flat: &mut [u32]) -> u32 {
    let n = count as usize + 1;
    let stride = R618FQ_522370_STRIDE_WORDS;
    assert!(
        flat.len() >= n * stride,
        "flat buffer shorter than count+1 entries"
    );
    for i in 0..n {
        let base = i * stride;
        flat[base + (R618FQ_522370_ZERO_OFFSETS[0] / 4) as usize] = 0;
        flat[base + (R618FQ_522370_ZERO_OFFSETS[1] / 4) as usize] = 0;
    }
    count.wrapping_add(1)
}

// ===========================================================================
// 0x00539E10 -- 73 B: 90 default, 75 when 7C3D50==1, +15 when 7C3D5C!=0.
// All 7 dumps: 7C3D50=0, 7C3D5C=1 -> 105.  Caller 0x00539F80.
// ===========================================================================

pub fn r618fq_539e10(g7c3d50: u32, g7c3d5c: u32) -> i32 {
    let mut v = if g7c3d50 == 1 { 75 } else { 90 };
    if g7c3d5c != 0 {
        v += 15;
    }
    v
}

// ===========================================================================
// 0x0054A860 -- 73 B: zero a 0xC00-byte local (768 dwords) to -1, then for
// j in 0..a2 call 566850(a1, j, &table) (a1 in eax, j in edx, table in ebx);
// return 0.  Caller 0x0054A8B8 passes *(u16*)(9F0038[3*slot]+6): 84,4,128,4.
// ===========================================================================

pub const R618FQ_54A860_LOCAL_DWORDS: usize = 768;
pub const R618FQ_54A860_INIT: i32 = -1;

pub fn r618fq_54a860(
    a1: u32,
    a2: i32,
    mut callback: impl FnMut(u32, i32, &mut [i32; R618FQ_54A860_LOCAL_DWORDS]),
) -> i32 {
    let mut table = [R618FQ_54A860_INIT; R618FQ_54A860_LOCAL_DWORDS];
    if a2 > 0 {
        let mut j = 0i32;
        while j < a2 {
            callback(a1, j, &mut table);
            j += 1;
        }
    }
    0
}

// ===========================================================================
// 0x00576ED0 -- 73 B: ctx = a1+0x54; v2 = 56E200(ctx), v3 = dl;
// key = 576C00(v2, v3 & 0xFF); r = 56E340(ctx,key);
// if r != null && (((u16*)*(u32*)a1)[0x32>>1] >> 1)+1 > r[2] -> r[2]=0.
// ===========================================================================

pub fn r618fq_576ed0(
    a1: u32,
    mut probe: impl FnMut(u32) -> (u32, u8),
    mut derive: impl FnMut(u32, u8) -> u32,
    mut lookup: impl FnMut(u32, u32) -> Option<usize>,
    mut root_word16: impl FnMut(u32) -> u16,
    slots: &mut [u32],
) -> Option<usize> {
    let ctx = a1.wrapping_add(R618FQ_576ED0_CTX_OFF);
    let (v2, v3) = probe(ctx);
    let key = derive(v2, v3 & 0xFF);
    let idx = lookup(ctx, key)?;
    let need = ((root_word16(a1) as i32) >> 1) + 1;
    if need > slots[idx] as i32 {
        slots[idx] = 0;
    }
    Some(idx)
}

// ===========================================================================
// 0x0058832C -- 73 B: 54 centres spaced 2 floats, in-place symmetric 6-tap
// f32 filter, f64 coefficients from 5AB5EC (w1), 5AB5F4 (w3), 5AB5FC (w5):
// out[k] = (x[k-1]+x[k+1])*w1 + (x[k-3]+x[k+3])*w3 + (x[k-5]+x[k+5])*w5.
// The loop ends when the pointer reaches start+0x1B0 bytes.
// ===========================================================================

pub fn r618fq_58832c(buf: &mut [f32], start: usize) -> usize {
    let w1 = f64::from_bits(R618FQ_58832C_W1_BITS);
    let w3 = f64::from_bits(R618FQ_58832C_W3_BITS);
    let w5 = f64::from_bits(R618FQ_58832C_W5_BITS);
    let centers = (R618FQ_58832C_END_OFF / R618FQ_58832C_STEP) as usize;
    assert!(start >= 5 && start + 2 * (centers - 1) + 5 < buf.len());
    for k in 0..centers {
        let p = start + 2 * k;
        let s = ((buf[p - 1] as f64) + (buf[p + 1] as f64)) * w1
            + ((buf[p - 3] as f64) + (buf[p + 3] as f64)) * w3
            + ((buf[p - 5] as f64) + (buf[p + 5] as f64)) * w5;
        buf[p] = s as f32;
    }
    centers
}

// ===========================================================================
// 0x00452030 -- 74 B: case-insensitive lookup of `this` in dword_67EB44[0..67EC10).
// 12 manufacturer strings in all 7 dumps; hit returns index, miss -1.
// ===========================================================================

pub fn r618fq_452030(name: &[u8], names: &[&[u8]]) -> i32 {
    for (i, cand) in names.iter().enumerate() {
        if name.eq_ignore_ascii_case(cand) {
            return i as i32;
        }
    }
    -1
}

// ===========================================================================
// 0x00472200 -- 74 B: walk the next-linked list from a1 to the node whose
// next is null; write out[0]=head, out[1]=tail; return out.  Dump dword_68A224
// has 23 nodes in all 7 dumps; head..tail span 0x5030 bytes (pairfinal).
// ===========================================================================

pub fn r618fq_472200(next: &[Option<usize>], head: usize) -> (usize, usize) {
    let mut cur = head;
    loop {
        match next[cur] {
            None => return (head, cur),
            Some(n) => cur = n,
        }
    }
}

// ===========================================================================
// 0x00474790 -- 74 B: p = dword_68A5C0[50*a2+a1]; 0 -> 0 else
// 473450(p + 0x31C).  Row counts 68A9A8=[13,2,5,4,2]; 7D4D04=2 in 7/7 dumps,
// row 2 has five non-zero pointers.
// ===========================================================================

pub fn r618fq_474790(
    a1: usize,
    a2: usize,
    table: &[[u32; 50]],
    mut dispatch: impl FnMut(u32) -> i32,
) -> i32 {
    let v = table[a2][a1];
    if v == 0 {
        0
    } else {
        dispatch(v.wrapping_add(R618FQ_474790_DISPATCH_OFF))
    }
}

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn r618fq_dump_code_table_matches_7_of_7_shapes() {
        assert_eq!(R618FQ_NAMES.len(), 14);
        assert_eq!(R618FQ_EAS.len(), 14);
        assert_eq!(R618FQ_SIZES.len(), 14);
        assert_eq!(R618FQ_CODE_SHA256.len(), 14);
        assert_eq!(R618FQ_CODE_FNV64.len(), 14);
        assert_eq!(R618FQ_CODE.len(), 14);
        assert_eq!(R618FQ_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R618FQ_CODE[i].len(),
                R618FQ_SIZES[i] as usize,
                "{}",
                R618FQ_NAMES[i]
            );
            assert_eq!(
                r618fq_fnv64(R618FQ_CODE[i]),
                R618FQ_CODE_FNV64[i],
                "{}",
                R618FQ_NAMES[i]
            );
            assert_eq!(R618FQ_CODE_SHA256[i].len(), 64);
            for &(off, target) in R618FQ_DIRECT_CALLS[i] {
                assert_eq!(
                    r618fq_call_target(R618FQ_CODE[i], R618FQ_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R618FQ_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 16);
        assert_eq!(R618FQ_SIZES.iter().sum::<u16>(), 1022);
        assert_eq!(R618FQ_EAS[0], 0x0055_E120);
        assert_eq!(R618FQ_EAS[13], 0x0047_4790);
        assert_eq!(R618FQ_SIZES[0], 72);
        assert_eq!(R618FQ_SIZES[13], 74);
        assert!(R618FQ_DIRECT_CALLS[1].is_empty());
        assert!(R618FQ_DIRECT_CALLS[2].is_empty());
        // immediate/opcode anchors inside the dumped bodies
        assert_eq!(&R618FQ_CODE[0][0x07..0x0C], &[0xBA, 0xE0, 0xCE, 0x55, 0x00]);
        assert_eq!(&R618FQ_CODE[0][0x31..0x36], &[0xB8, 0x0A, 0x00, 0x00, 0x00]);
        assert_eq!(&R618FQ_CODE[0][0x3B..0x3F], &[0x89, 0x70, 0x2C, 0xE8]);
        assert_eq!(
            &R618FQ_CODE[1][0x39..0x3F],
            &[0xFF, 0x15, 0xF0, 0xF4, 0x58, 0x00]
        );
        assert_eq!(
            &R618FQ_CODE[2][0x39..0x3F],
            &[0xFF, 0x15, 0xD0, 0xF5, 0x58, 0x00]
        );
        assert_eq!(&R618FQ_CODE[3][0x15..0x17], &[0x6A, 0x02]);
        assert_eq!(
            &R618FQ_CODE[3][0x26..0x2E],
            &[0xB8, 0x90, 0x01, 0x00, 0x00, 0x8A, 0x00, 0x88]
        );
        assert_eq!(&R618FQ_CODE[3][0x0C..0x10], &[0x06, 0x08, 0x5B, 0x00]);
        assert_eq!(&R618FQ_CODE[3][0x1D..0x21], &[0x30, 0xF6, 0x58, 0x00]);
        assert_eq!(&R618FQ_CODE[3][0x3D..0x41], &[0x64, 0xA3, 0x00, 0x00]);
        assert_eq!(&R618FQ_CODE[4][0x01..0x06], &[0xBD, 0x10, 0xA7, 0x59, 0x00]);
        assert_eq!(
            &R618FQ_CODE[4][0x2B..0x31],
            &[0xFF, 0x15, 0x3C, 0xF5, 0x58, 0x00]
        );
        assert_eq!(&R618FQ_CODE[4][0x34..0x36], &[0xFF, 0xD3]);
        assert_eq!(&R618FQ_CODE[5][0x3F..0x43], &[0x83, 0x45, 0xF8, 0x1C]);
        assert_eq!(
            &R618FQ_CODE[6][0x1F..0x26],
            &[0x69, 0x55, 0xFC, 0x14, 0x36, 0x00, 0x00]
        );
        assert_eq!(
            &R618FQ_CODE[6][0x2B..0x33],
            &[0xC7, 0x44, 0x02, 0x0C, 0x00, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R618FQ_CODE[6][0x3A..0x42],
            &[0xC7, 0x44, 0x02, 0x10, 0x00, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R618FQ_CODE[7][0x24..0x2B],
            &[0xC7, 0x45, 0xFC, 0x4B, 0x00, 0x00, 0x00]
        );
        assert_eq!(&R618FQ_CODE[7][0x3D..0x41], &[0x83, 0x45, 0xFC, 0x0F]);
        assert_eq!(
            &R618FQ_CODE[8][0x04..0x0A],
            &[0x81, 0xEC, 0x00, 0x0C, 0x00, 0x00]
        );
        assert_eq!(&R618FQ_CODE[8][0x0E..0x13], &[0xBA, 0xFF, 0xFF, 0xFF, 0xFF]);
        assert_eq!(&R618FQ_CODE[8][0x31..0x36], &[0xE8, 0xBA, 0xBF, 0x01, 0x00]);
        assert_eq!(&R618FQ_CODE[9][0x04..0x07], &[0x8D, 0x48, 0x54]);
        assert_eq!(&R618FQ_CODE[9][0x28..0x2C], &[0x66, 0x8B, 0x52, 0x32]);
        assert_eq!(&R618FQ_CODE[9][0x32..0x34], &[0xD1, 0xFA]);
        assert_eq!(
            &R618FQ_CODE[9][0x3F..0x46],
            &[0xC7, 0x40, 0x08, 0x00, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R618FQ_CODE[10][0x03..0x09],
            &[0x8D, 0x90, 0xB0, 0x01, 0x00, 0x00]
        );
        assert_eq!(
            &R618FQ_CODE[10][0x09..0x0F],
            &[0xDD, 0x05, 0xFC, 0xB5, 0x5A, 0x00]
        );
        assert_eq!(
            &R618FQ_CODE[10][0x15..0x1B],
            &[0xDD, 0x05, 0xEC, 0xB5, 0x5A, 0x00]
        );
        assert_eq!(&R618FQ_CODE[10][0x37..0x3A], &[0x83, 0xC0, 0x08]);
        assert_eq!(
            &R618FQ_CODE[11][0x1A..0x20],
            &[0x3B, 0x05, 0x10, 0xEC, 0x67, 0x00]
        );
        assert_eq!(
            &R618FQ_CODE[11][0x25..0x2B],
            &[0x8B, 0x14, 0x85, 0x44, 0xEB, 0x67]
        );
        assert_eq!(&R618FQ_CODE[11][0x40..0x44], &[0xB8, 0xFF, 0xFF, 0xFF]);
        assert_eq!(&R618FQ_CODE[12][0x1C..0x1F], &[0x83, 0x38, 0x00]);
        assert_eq!(&R618FQ_CODE[12][0x2C..0x2E], &[0x8B, 0x00]);
        assert_eq!(&R618FQ_CODE[13][0x20..0x23], &[0xC1, 0xE2, 0x02]);
        assert_eq!(
            &R618FQ_CODE[13][0x23..0x2A],
            &[0x8B, 0x84, 0xC2, 0xC0, 0xA5, 0x68, 0x00]
        );
        assert_eq!(
            &R618FQ_CODE[13][0x3C..0x41],
            &[0x05, 0x1C, 0x03, 0x00, 0x00]
        );
    }

    #[test]
    fn r618fq_55e120_dump_lookup_empty_and_wrapper_calls() {
        assert_eq!(R618FQ_5C6240, [64; 7]);
        assert_eq!(R618FQ_55E120_9EDAF8_HEAD, [0; 7]);
        assert_eq!(R618FQ_55E120_9EDAF8_FIELD1, [2; 7]);
        assert_eq!(R618FQ_55E120_9EDAF8_FIELD4, [0x0056_DDA0; 7]);
        // All 7 snapshots have a null registry list head: lookup returns 0 and
        // neither 55CFE0 nor 55D0D0 is called.
        let touched = Cell::new(0u32);
        let ret = r618fq_55e120(
            0x1234_5678,
            0xAA,
            0xBB,
            |arg| {
                assert_eq!(arg, 0x1234_5678);
                assert_eq!(R618FQ_55E120_9EDAF8_HEAD[0], 0);
                None
            },
            |_| {
                touched.set(touched.get() + 1);
                0
            },
            |_, _, _, _| {
                touched.set(touched.get() + 1);
                0
            },
            |_| {
                touched.set(touched.get() + 1);
                0
            },
        );
        assert_eq!(ret, 0);
        assert_eq!(touched.get(), 0);

        let mut slot_table = [(0u8, 0u8); 64];
        slot_table[0] = R618FQ_5C6244_ACTIVE;
        assert_eq!(slot_table[0], (1, 4));
        let node = R618fq55e120Node {
            address: 0x1122_3344,
            field_0c: 0xFFFF_FFFF,
        };
        let cs_calls = Cell::new(0u32);
        let ret = r618fq_55e120(
            0x5566_7788,
            0xAA,
            0xBB,
            |probe| {
                assert_eq!(probe, 0x5566_7788);
                Some(node)
            },
            |field| {
                assert_eq!(field, node.field_0c);
                cs_calls.set(cs_calls.get() + 1);
                r618fq_5c6244_slot(field, 64, &slot_table).unwrap() as u32
            },
            |kind, cs, edx, ebx| {
                assert_eq!((kind, cs, edx, ebx), (10, 4, 0xAA, 0xBB));
                0xCAFE
            },
            |built| {
                assert_eq!(cs_calls.get(), 1);
                assert_eq!(
                    built,
                    R618fq55e120Built {
                        object: 0xCAFE,
                        field_2c: 0x1122_3344
                    }
                );
                0x77
            },
        );
        assert_eq!(ret, 0x77);
    }

    #[test]
    fn r618fq_cs_guard_5679c0_567a10_dump_table() {
        assert_eq!(R618FQ_5C6244_ACTIVE, (1, 4));
        assert!(R618FQ_A112B0_CS4.iter().all(|&p| p != 0));
        let mut table = [(0u8, 0u8); 64];
        table[0] = R618FQ_5C6244_ACTIVE;
        let cs = Cell::new(0xFFFF_FFFFu32);
        assert_eq!(
            r618fq_5679c0(0xFFFF_FFFF, 64, &table, |c| cs.set(c as u32)),
            1
        );
        assert_eq!(cs.get(), 4);
        assert_eq!(
            r618fq_567a10(0xFFFF_FFFF, 64, &table, |c| cs.set(c as u32)),
            1
        );
        assert_eq!(cs.get(), 4);
        // ~a1 == 1: slot 1 flag=0; ~a1 == 64: out of range; a1=0: ~a1<0.
        let mut called = 0u32;
        for a1 in [0xFFFF_FFFEu32, 0xFFFF_FFBFu32, 0u32] {
            assert_eq!(r618fq_5679c0(a1, 64, &table, |_| called += 1), 0);
            assert_eq!(r618fq_567a10(a1, 64, &table, |_| called += 1), 0);
        }
        assert_eq!(called, 0);
        // dword_5C6244 == 0: the slice is empty -> guard rejects before the index.
        assert_eq!(r618fq_5679c0(0xFFFF_FFFF, 64, &[], |_| called += 1), 0);
        assert_eq!(r618fq_567a10(0xFFFF_FFFF, 64, &[], |_| called += 1), 0);
        assert_eq!(called, 0);
    }

    #[test]
    fn r618fq_453d30_dump_error_mode_and_unmapped_page() {
        assert_eq!(R618FQ_453D30_190_MAPPED, [false; 7]);
        assert!(R618FQ_453D30_SETMODE_IAT.iter().all(|&p| p != 0));
        let mode = Cell::new(0xFFFF_FFFFu32);
        let ret = r618fq_453d30(
            |m| {
                mode.set(m);
                0
            },
            || Some(0x7A),
        );
        assert_eq!(mode.get(), 2);
        assert_eq!(ret, Some(0x7A));
        // In the observed address space VA 0x190 is unmapped, so the [0x190]
        // load faults inside the SEH frame installed by 54D438.
        let ret = r618fq_453d30(|_| 0, || None);
        assert_eq!(ret, None);
    }

    #[test]
    fn r618fq_5047f8_dump_ini_strings_and_affinity_hook() {
        assert_eq!(R618FQ_5047F8_NFS4, b"NFS4");
        assert_eq!(R618FQ_5047F8_KEY_AFFINITY, b"SingleProcAffinity");
        assert_eq!(R618FQ_5047F8_KEY_NOMOVIES, b"NoMovies");
        assert_eq!(R618FQ_5047F8_DLL, b"KERNEL32.DLL");
        assert_eq!(R618FQ_5047F8_EXPORT, b"SetProcessAffinityMask");
        assert_eq!(R618FQ_825D54, [1; 7]);
        assert!(R618FQ_5047F8_GETCURRENTPROCESS_IAT.iter().all(|&p| p != 0));

        let ini_calls = Cell::new(0u32);
        let resolved = Cell::new(0u32);
        let affinity = Cell::new(0u32);
        let ret = r618fq_5047f8(
            |app, key, default| {
                assert_eq!(app, b"NFS4");
                assert_eq!(default, 0);
                ini_calls.set(ini_calls.get() + 1);
                if key == b"SingleProcAffinity" {
                    1
                } else {
                    assert_eq!(key, b"NoMovies");
                    1
                }
            },
            |dll, export| {
                assert_eq!(dll, b"KERNEL32.DLL");
                assert_eq!(export, b"SetProcessAffinityMask");
                resolved.set(1);
                Some(0x7700_1234)
            },
            || 0xFFFF_FFFF,
            |f, handle, mask| {
                assert_eq!((f, handle, mask), (0x7700_1234, 0xFFFF_FFFF, 1));
                affinity.set(1);
            },
        );
        assert_eq!(ret, 1);
        assert_eq!((ini_calls.get(), resolved.get(), affinity.get()), (2, 1, 1));

        // SingleProcAffinity==0: no resolve, no call, NoMovies still read.
        let ret = r618fq_5047f8(
            |_, key, _| {
                if key == b"SingleProcAffinity" {
                    0
                } else {
                    0
                }
            },
            |_, _| panic!("resolve must not run"),
            || panic!("GetCurrentProcess must not run"),
            |_, _, _| panic!("affinity call must not run"),
        );
        assert_eq!(ret, 0);

        // Resolve failure: the LoadLibrary/GetProcAddress miss just skips the call.
        let ret = r618fq_5047f8(
            |_, key, _| if key == b"SingleProcAffinity" { 7 } else { 0 },
            |_, _| None,
            || panic!("GetCurrentProcess must not run"),
            |_, _, _| panic!("affinity call must not run"),
        );
        assert_eq!(ret, 0);
    }

    #[test]
    fn r618fq_5054e0_dump_four_28b_tables_dispatch() {
        assert_eq!(R618FQ_5054E0_PTRS[0], 0x005B_E958);
        assert_eq!(R618FQ_5054E0_PTRS[3], 0x005B_EAE0);
        assert_eq!(R618FQ_5054E0_RECORD_BYTES, 28);
        let term = R618fq5054e0Record {
            field0: 0,
            payload: 0,
        };
        let mut total_records = 0usize;
        for (ti, table) in R618FQ_5054E0_TABLES.iter().enumerate() {
            total_records += table.len();
            let mut recs: Vec<R618fq5054e0Record> = table
                .iter()
                .map(|&(field0, payload)| R618fq5054e0Record { field0, payload })
                .collect();
            recs.push(term);
            let expect: Vec<u32> = table.iter().map(|&(_, p)| p).collect();
            let mut adds = Vec::new();
            let mut removes = Vec::new();
            let flag = ti == 2; // caller 505530 selects table dword_8288C8 in dumps
            let idx = r618fq_5054e0(&recs, flag, |p| adds.push(p), |p| removes.push(p));
            assert_eq!(idx, Some(recs.len() - 1), "table {}", ti);
            if flag {
                assert_eq!(adds, expect);
                assert!(removes.is_empty());
            } else {
                assert_eq!(removes, expect);
                assert!(adds.is_empty());
            }
        }
        assert_eq!(total_records, 14);
        // A zero payload stops immediately even when later records are non-zero.
        let recs = [
            R618fq5054e0Record {
                field0: 1,
                payload: 0,
            },
            R618fq5054e0Record {
                field0: 2,
                payload: 0x55,
            },
        ];
        let calls = Cell::new(0u32);
        assert_eq!(
            r618fq_5054e0(
                &recs,
                true,
                |_| calls.set(calls.get() + 1),
                |_| calls.set(calls.get() + 1)
            ),
            Some(0)
        );
        assert_eq!(calls.get(), 0);
    }

    #[test]
    fn r618fq_522370_dump_135_entries_and_zero_fields() {
        assert_eq!(R618FQ_522370_STRIDE, 13_844);
        assert_eq!(R618FQ_522370_STRIDE_WORDS, 3_461);
        assert_eq!(R618FQ_522370_ZERO_OFFSETS, [0x0C, 0x10]);
        let sentinel = 0x5A5A_A5A5u32;
        for di in 0..7 {
            let count = R618FQ_655B9C[di];
            if R618FQ_867504[di] == 0 {
                assert_eq!(di, 5, "only dialog has a null base");
                assert_eq!(count, 0);
                continue;
            }
            assert_eq!(count, 135, "dump {}", di);
            let n = count as usize + 1;
            let mut flat = vec![sentinel; n * R618FQ_522370_STRIDE_WORDS];
            let ret = r618fq_522370(count, &mut flat);
            assert_eq!(ret, 136);
            for i in 0..n {
                let base = i * R618FQ_522370_STRIDE_WORDS;
                assert_eq!(flat[base + 3], 0);
                assert_eq!(flat[base + 4], 0);
                assert_eq!(flat[base], sentinel);
                assert_eq!(flat[base + 5], sentinel);
            }
        }
        // count=0 still runs one iteration and returns 1.
        let mut one = vec![sentinel; R618FQ_522370_STRIDE_WORDS];
        assert_eq!(r618fq_522370(0, &mut one), 1);
        assert_eq!(one[3], 0);
        assert_eq!(one[4], 0);
        assert_eq!(one[5], sentinel);
    }

    #[test]
    fn r618fq_539e10_dump_branch_table() {
        assert_eq!(R618FQ_7C3D50, [0; 7]);
        assert_eq!(R618FQ_7C3D5C, [1; 7]);
        for i in 0..7 {
            assert_eq!(r618fq_539e10(R618FQ_7C3D50[i], R618FQ_7C3D5C[i]), 105);
        }
        assert_eq!(r618fq_539e10(0, 0), 90);
        assert_eq!(r618fq_539e10(1, 0), 75);
        assert_eq!(r618fq_539e10(1, 1), 90);
        assert_eq!(r618fq_539e10(2, 0), 90);
        assert_eq!(r618fq_539e10(0xFFFF_FFFF, 1), 105);
        assert_eq!(r618fq_539e10(2, 1), 105);
    }

    #[test]
    fn r618fq_54a860_dump_stack_table_init_and_calls() {
        assert_eq!(R618FQ_54A860_LOCAL_DWORDS * 4, 0xC00);
        assert_eq!(R618FQ_54A860_INIT, -1);
        assert_eq!(R618FQ_9F0038_COUNTS[5], [38, 0, 0, 0]);
        for row in R618FQ_9F0038_COUNTS {
            for &c in &row {
                if c == 0 {
                    continue;
                }
                let count = c as i32;
                assert!(count <= 768);
                let calls = Cell::new(0i32);
                let ret = r618fq_54a860(0x009F_0038, count, |a1, j, table| {
                    assert_eq!(a1, 0x009F_0038);
                    assert_eq!(j, calls.get());
                    if calls.get() == 0 {
                        assert!(table.iter().all(|&v| v == -1));
                    }
                    assert_eq!(table[j as usize], -1);
                    table[j as usize] = j;
                    calls.set(calls.get() + 1);
                });
                assert_eq!(ret, 0);
                assert_eq!(calls.get(), count);
            }
        }
        // a2 <= 0: no callback, still returns 0.
        assert_eq!(
            r618fq_54a860(0, 0, |_, _, _| panic!("no callback for count 0")),
            0
        );
        assert_eq!(
            r618fq_54a860(0, -1, |_, _, _| panic!("no callback for count -1")),
            0
        );
    }

    #[test]
    fn r618fq_576ed0_dump_offsets_and_threshold_clamp() {
        assert_eq!(R618FQ_576ED0_CTX_OFF, 0x54);
        assert_eq!(R618FQ_576ED0_WORD_OFF, 0x32);
        assert_eq!(R618FQ_576ED0_SLOT2_OFF, 8);

        // Lookup miss: no root-word read, slots untouched, None.
        let mut slots = [123u32, 456];
        let ret = r618fq_576ed0(
            0x2000,
            |ctx| {
                assert_eq!(ctx, 0x2054);
                (0xDEAD_BEEF, 0x5A)
            },
            |v2, v3| {
                assert_eq!((v2, v3), (0xDEAD_BEEF, 0x5A));
                0x1357_9BDF
            },
            |ctx, key| {
                assert_eq!((ctx, key), (0x2054, 0x1357_9BDF));
                None
            },
            |_| panic!("root word must not be read on a lookup miss"),
            &mut slots,
        );
        assert_eq!(ret, None);
        assert_eq!(slots, [123, 456]);

        // Hit with word=0x10 -> need=(0x10>>1)+1=9. slot=9 stays; slot=8 -> 0.
        for (slot, expect) in [(9u32, 9u32), (8, 0), (10, 10)] {
            let mut slots = [777u32, slot];
            let ret = r618fq_576ed0(
                0x2000,
                |ctx| {
                    assert_eq!(ctx, 0x2054);
                    (0x11, 0x22)
                },
                |v2, v3| {
                    assert_eq!((v2, v3), (0x11, 0x22));
                    0x33
                },
                |ctx, key| {
                    assert_eq!((ctx, key), (0x2054, 0x33));
                    Some(1)
                },
                |a1| {
                    assert_eq!(a1, 0x2000);
                    0x10
                },
                &mut slots,
            );
            assert_eq!(ret, Some(1));
            assert_eq!(slots[1], expect);
            assert_eq!(slots[0], 777);
        }
        // word=0xFFFF -> need=32768; slot=40000 stays, slot=32767 resets.
        let mut slots = [40_000u32, 32_767];
        assert_eq!(
            r618fq_576ed0(
                0,
                |_| (0, 0),
                |_, _| 0,
                |_, _| Some(0),
                |_| 0xFFFF,
                &mut slots
            ),
            Some(0)
        );
        assert_eq!(slots[0], 40_000, "32768 > 40000 is false");
        let mut slots = [32_767u32, 5];
        assert_eq!(
            r618fq_576ed0(
                0,
                |_| (0, 0),
                |_, _| 0,
                |_, _| Some(0),
                |_| 0xFFFF,
                &mut slots
            ),
            Some(0)
        );
        assert_eq!(slots[0], 0, "32768 > 32767 resets");
        // word=0 -> need=1: slot=1 is preserved.
        let mut slots = [1u32, 1];
        assert_eq!(
            r618fq_576ed0(0, |_| (0, 0), |_, _| 0, |_, _| Some(0), |_| 0, &mut slots),
            Some(0)
        );
        assert_eq!(slots[0], 1, "need 1 > 1 is false");
        let mut slots = [0x8000_0000u32, 1];
        // as i32 this is negative, so need 1 > negative resets it.
        assert_eq!(
            r618fq_576ed0(0, |_| (0, 0), |_, _| 0, |_, _| Some(0), |_| 0, &mut slots),
            Some(0)
        );
        assert_eq!(slots[0], 0);
    }

    #[test]
    fn r618fq_58832c_dump_filter_weights_and_centers() {
        let w1 = f64::from_bits(R618FQ_58832C_W1_BITS);
        let w3 = f64::from_bits(R618FQ_58832C_W3_BITS);
        let w5 = f64::from_bits(R618FQ_58832C_W5_BITS);
        assert!((w1 - 0.59738597).abs() < 1e-8, "{w1}");
        assert!((w3 + 0.11459156).abs() < 1e-8, "{w3}");
        assert!((w5 - 0.01803268).abs() < 1e-8, "{w5}");
        assert_eq!(R618FQ_58832C_END_OFF, 0x1B0);
        assert_eq!(R618FQ_58832C_STEP, 8);
        assert_eq!(R618FQ_58832C_END_OFF / R618FQ_58832C_STEP, 54);

        // Constant DC gain: 2*(w1+w3+w5) = 1.00165418 -> 0x3F803634 as f32.
        let mut buf = vec![1.0f32; 140];
        assert_eq!(r618fq_58832c(&mut buf, 8), 54);
        let dc = buf[8];
        assert!((dc - 1.00165415).abs() < 1e-6, "{dc}");
        assert_eq!(dc.to_bits(), 0x3F80_3634);
        for k in 0..54 {
            assert_eq!(buf[8 + 2 * k].to_bits(), dc.to_bits());
        }
        // odd neighbours and untouched positions are not written
        assert_eq!(buf[7], 1.0);
        assert_eq!(buf[9], 1.0);
        assert_eq!(buf[3], 1.0);

        // Asymmetric sample around centre 8: out = 7*(w1+w3+w5) = 3.5057895.
        let mut buf = vec![0.0f32; 140];
        for (j, v) in [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0].iter().enumerate() {
            buf[3 + 2 * j] = *v; // offsets -5,-3,-1,+1,+3,+5 around 8
        }
        assert_eq!(r618fq_58832c(&mut buf, 8), 54);
        assert!((buf[8] - 3.505_789_5).abs() < 1e-5, "{}", buf[8]);
        assert_eq!(buf[8].to_bits(), 0x4060_5EDB);
        // centre 10 reads odd neighbours [2,3,4,5,6,0] at -5,-3,-1,+1,+3,+5:
        // 9*(w1+w3) + 2*w5 = 4.38121505 -> f32 0x408C32EA.
        assert!((buf[10] - 4.381_215_1).abs() < 1e-5, "{}", buf[10]);
        assert_eq!(buf[10].to_bits(), 0x408C_32EA);
        // inputs (odd offsets) untouched
        for (j, v) in [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0].iter().enumerate() {
            assert_eq!(buf[3 + 2 * j], *v);
        }
        // all 54 centre slots were written, and their 108-byte stride span ends at 0x1B0
        assert_eq!(8 + 2 * 53, 8 + 0x1B0 / 4 - 2);
    }

    #[test]
    fn r618fq_452030_dump_manufacturer_names() {
        assert_eq!(R618FQ_67EC10, [12; 7]);
        assert_eq!(R618FQ_67EB44_NAMES.len(), 12);
        assert_eq!(R618FQ_67EB44_NAMES[0], b"Ferrari");
        assert_eq!(R618FQ_67EB44_NAMES[4], b"ItalDesign");
        assert_eq!(R618FQ_67EB44_NAMES[11], b"Nissan");
        let names = &R618FQ_67EB44_NAMES[..];
        assert_eq!(r618fq_452030(b"Ferrari", names), 0);
        assert_eq!(r618fq_452030(b"ferrari", names), 0);
        assert_eq!(r618fq_452030(b"LAMBORGHINI", names), 1);
        assert_eq!(r618fq_452030(b"ItalDesign", names), 4);
        assert_eq!(r618fq_452030(b"NISSAN", names), 11);
        assert_eq!(r618fq_452030(b"Toyota", names), -1);
        assert_eq!(r618fq_452030(b"", names), -1);
        assert_eq!(r618fq_452030(b"Ferrari", &[]), -1);
    }

    #[test]
    fn r618fq_472200_dump_link_chain_tail() {
        let offs = &R618FQ_472200_CHAIN_OFFSETS;
        assert_eq!(offs.len(), 23);
        assert_eq!(offs[0], 0);
        assert_eq!(offs[22] as u32, R618FQ_472200_TAIL_OFFSET);
        assert_eq!(R618FQ_472200_TAIL_OFFSET, 0x5030);
        assert_eq!(R618FQ_68A224[0], 0x052E_F880);
        assert_eq!(R618FQ_68A224.len(), 7);
        let sum: i64 = offs.windows(2).map(|w| (w[1] - w[0]) as i64).sum();
        assert_eq!(sum, R618FQ_472200_TAIL_OFFSET as i64);
        let next: Vec<Option<usize>> = (0..offs.len())
            .map(|i| {
                if i + 1 < offs.len() {
                    Some(i + 1)
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(r618fq_472200(&next, 0), (0, 22));
        assert_eq!(r618fq_472200(&next, 7), (7, 22));
        assert_eq!(r618fq_472200(&[None], 0), (0, 0));
        assert_eq!(r618fq_472200(&[Some(1), Some(2), None], 0), (0, 2));
    }

    #[test]
    fn r618fq_474790_dump_car_slot_table_and_31c_call() {
        assert_eq!(R618FQ_68A9A8, [13, 2, 5, 4, 2]);
        assert_eq!(R618FQ_7C4D04, [2; 7]);
        assert_eq!(R618FQ_474790_ROW2.len(), 5);
        assert_eq!(R618FQ_68A9A8[2] as usize, R618FQ_474790_ROW2.len());
        assert_eq!(R618FQ_474790_DISPATCH_OFF, 0x31C);
        let mut table = [[0u32; 50]; 5];
        table[2][..5].copy_from_slice(&R618FQ_474790_ROW2);
        let mut calls = 0u32;
        for (a1, &ptr) in R618FQ_474790_ROW2.iter().enumerate() {
            let got = r618fq_474790(a1, 2, &table, |arg| {
                calls += 1;
                assert_eq!(arg, ptr + 0x31C);
                0x4242
            });
            assert_eq!(got, 0x4242);
        }
        assert_eq!(calls, 5);
        for a1 in 5..50 {
            let got = r618fq_474790(a1, 2, &table, |_| panic!("null slot must not call 473450"));
            assert_eq!(got, 0);
        }
        let zero = r618fq_474790(0, 0, &table, |_| panic!("null row 0 slot"));
        assert_eq!(zero, 0);
    }
}
