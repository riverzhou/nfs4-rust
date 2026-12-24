//! Round 611 Batch DK -- dump-numeric alignment of 28 tiny functions (22-24 B).
//!
//! Every byte and word below was read from the seven sparse read-only dumps
//! (`pairfinal`, `gstatecheck`, `gstatecheck2`, `inputlive`, `inputlive2`,
//! `dialog`, `pause`) through `tools/research/dump_align_kit.py`, which maps
//! virtual addresses through each `*.full.bin.ranges.json` sidecar.  Sparse
//! VAs are never indexed as `mmap[VA]`.  No reference image or perceptual
//! metric is involved.
//!
//! | EA | function | body / dump observation |
//! |---|---|---|
//! | 0x004C6760 | `sub_4C6760` | stack copy of EAX into [ebp-8]/[ebp-4] and back: identity |
//! | 0x00526AB0 | `sub_526AB0` | `memset` thunk: zero-fill 640 B at 0x0087F364 |
//! | 0x00526AD0 | `sub_526AD0` | `memset` thunk: zero-fill 640 B at 0x0087F364 |
//! | 0x00526AF0 | `sub_526AF0` | `memset` thunk: zero-fill 640 B at 0x0087F364 |
//! | 0x00528D20 | `sub_528D20` | `memset` thunk: zero-fill 76800 B at 0x0087F76C |
//! | 0x0052B0A0 | `sub_52B0A0` | returns dword [this+0x2A4] |
//! | 0x00539CC0 | `sub_539CC0` | `memset` thunk: zero-fill 3328 B at 0x008AE384 |
//! | 0x00545C20 | `sub_545C20` | `sub_545990(NULL, arg, [0x5C3998])` (stdcall, ret 4) |
//! | 0x005563D0 | `sub_5563D0` | if [0x5C4880]!=0 `SetEvent(handle)`; else returns EAX seed |
//! | 0x005572B0 | `sub_5572B0` | `[this+0xC]->+0x38` callback with `[this+0x10]`, or 0 |
//! | 0x004298F0 | `sub_4298F0` | `cmp dword [this+0x5B0],0`; EAX=this, ZF kept |
//! | 0x004801B0 | `sub_4801B0` | `dword_726C9C = (u8)EAX`, returns zero-extended byte |
//! | 0x004AA010 | `sub_4AA010` | `dword_7419E4 == 2` |
//! | 0x004AA070 | `sub_4AA070` | `dword_7419E4 == 3` |
//! | 0x004C7080 | `sub_4C7080` | `off_5BA2BC[a1]` (32-bit table lookup) |
//! | 0x00505360 | `sub_505360` | `dword_828798 == 2` |
//! | 0x005053A0 | `sub_5053A0` | `dword_828798 == 5` |
//! | 0x005053C0 | `sub_5053C0` | `dword_828798 == 6` |
//! | 0x005053E0 | `sub_5053E0` | `dword_828798 == 7` |
//! | 0x005060A0 | `sub_5060A0` | `dword_8288B8 == 0` |
//! | 0x00518B10 | `sub_518B10` | indirect `call dword [0x82608C]` with EAX=a1 |
//! | 0x0054C120 | `sub_54C120` | helper(a1,a2)!=0 ? a1+helper : 0 |
//! | 0x00555210 | `sub_555210` | `sub_545990("SOFTFONT", arg, [0x5C3998])` |
//! | 0x00576570 | `sub_576570` | writes `FE <a2>` header then `sub_548660(a3, a1+4, a2, a2)` |
//! | 0x00469030 | `sub_469030` | `0x00683628 + (a1 << 8)` |
//! | 0x004C1740 | `sub_4C1740` | if [0x741CC4]!=-1 `sub_46E450(0x10)`; else EAX seed |
//! | 0x005187C0 | `sub_5187C0` | `sub_50FE20(a1+4, a2)` |
//! | 0x005187E0 | `sub_5187E0` | `sub_50FF10([a1+4])` |

#![allow(dead_code)]

/// Dump order used by every `R611DK_*` per-dump array.
pub const R611DK_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R611DK_EAS: [u32; 28] = [
    0x004C6760, 0x00526AB0, 0x00526AD0, 0x00526AF0, 0x00528D20, 0x0052B0A0, 0x00539CC0, 0x00545C20,
    0x005563D0, 0x005572B0, 0x004298F0, 0x004801B0, 0x004AA010, 0x004AA070, 0x004C7080, 0x00505360,
    0x005053A0, 0x005053C0, 0x005053E0, 0x005060A0, 0x00518B10, 0x0054C120, 0x00555210, 0x00576570,
    0x00469030, 0x004C1740, 0x005187C0, 0x005187E0,
];

pub const R611DK_SIZES: [u8; 28] = [
    22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23,
    24, 24, 24, 24,
];

pub const R611DK_CODE_SHA256: [&str; 28] = [
    "7ae371134425e15eb4719cfcf5d9a6768a083f411ce1478eb1d4350a6897206d",
    "79d0d61a63e6badc74a1c58abf9ff552e0ffee72b6653b61cc62bc2d47b091c6",
    "688ef6a7a080df7b3e39031d8def916cd4a95438b3f03720df09e60b92a55b50",
    "05f4206c627004f500fa41fccf2d4daaac34352b19b8f1d8b8ca64e9b90e7810",
    "d3cb9c8ba762f992ee78dc42d8cb3437ad6701a884f907dfee1c9cd17fe4c776",
    "41db00e9b4e067afab0b8e5ba6b3b04d3af8539a6b4c3d80a9a006513795a9e1",
    "032d498f9601f06df7c31ed02bbe4b3c0d58390a924d4c206daa811e2fc19b0d",
    "63a553ec4342bd8488b114102f6da3bafa38e06fb69f923d2cce655bbe0c055b",
    "220e379d0ea64b484a36f7acbf2c2ee7cec4198ab5cb4848fb5ced0df5a2a742",
    "681b2cce6f350296f80c99f9d45586f3cc4580d175ae686307be202e0bbd3406",
    "194bf63209dc3560154664f04325c8d275de3a9cf090960894aad160607ba7c1",
    "6ef389406c76dc168d95ba8738534924f6da3177007ecb9832a153f26b4f329e",
    "a7992e9b8fb72cd778f29f37bb3f47ac0e995121d1e63b0d1d1041d15f3503f4",
    "48b1cf8cd6aaacbdcfd8c584bb4f63e7052b49d74a4c2a17c4a98673da3e6c6a",
    "a58b65f92d40b23e74cb12d8776d7fcf53afe0bb74fe5c230d234c9dbc132449",
    "16cb6d138252c70dcd8479da7caceb3fba810972327ab1e6984c8b77a312fa11",
    "098ec55bd30b4bfac5d30a7b751bd5199adf2da392040ddb835051706f12707f",
    "e6627d52d72ed4fe50f5f81bce6d280ba0511289d4807f259cffaef8f362a65f",
    "c5a98926b5130a43e268de4eb15887bfdbf80f4fcc94c771eae3b6b70ae71b10",
    "2f0d0d52a8093de8418ac80304424cdd11c7b0827ba066ae03a9eee633cf47b9",
    "741c61672f8faf401824b057718c958f9cef2dde53ff7ea8247b788194d2a656",
    "10f7ccb6c964e9335fe846cac1d843bf299328aec3e67c9a0f43ef4b0904419f",
    "2f996bfdb239e537c2ceb0cadca50ebcd1d8e5b9b9d5f377694b896e8d899696",
    "0fd0233565c4bcf99c050a84c044dbd655f108b970e3cfbf1ecc00ed7dbd3fb3",
    "70cb4657eb67b41076ac775683b4d8a34cc53ebb61858979552d8a67af1dfb94",
    "1aa53c69c735fd96457494efc1fa5cc010edc933eaaeed43ad487bafc572e817",
    "163dbb3c7fba19456035e7acfb42de0c51ad94b85dd73d79ff8c5c98147b607d",
    "49a94c08e2ed4ea0dc5405413733a178f72f8dc322aff4aa2652e309e5d3146d",
];

pub const R611DK_CODE: [&[u8]; 28] = [
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0xBA, 0x80, 0x02, 0x00, 0x00, 0xB8, 0x64, 0xF3, 0x87, 0x00, 0xE8,
        0xC9, 0x11, 0x02, 0x00, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0xBA, 0x80, 0x02, 0x00, 0x00, 0xB8, 0x64, 0xF3, 0x87, 0x00, 0xE8,
        0xA9, 0x11, 0x02, 0x00, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0xBA, 0x80, 0x02, 0x00, 0x00, 0xB8, 0x64, 0xF3, 0x87, 0x00, 0xE8,
        0x89, 0x11, 0x02, 0x00, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0xBA, 0x00, 0x2C, 0x01, 0x00, 0xB8, 0x6C, 0xF7, 0x87, 0x00, 0xE8,
        0x59, 0xEF, 0x01, 0x00, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x80, 0xA4,
        0x02, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0xBA, 0x00, 0x0D, 0x00, 0x00, 0xB8, 0x84, 0xE3, 0x8A, 0x00, 0xE8,
        0xB9, 0xDF, 0x00, 0x00, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x8B, 0x54, 0x24, 0x08, 0x8B, 0x1D, 0x98, 0x39, 0x5C, 0x00, 0x31, 0xC0, 0xE8, 0x5E,
        0xFD, 0xFF, 0xFF, 0x5B, 0xC2, 0x04, 0x00,
    ],
    &[
        0x52, 0x8B, 0x15, 0x80, 0x48, 0x5C, 0x00, 0x85, 0xD2, 0x75, 0x02, 0x5A, 0xC3, 0x89, 0xD0,
        0xE8, 0xFC, 0x05, 0xFF, 0xFF, 0x5A, 0xC3,
    ],
    &[
        0x56, 0x8B, 0x70, 0x0C, 0x83, 0x7E, 0x38, 0x00, 0x75, 0x04, 0x31, 0xC0, 0x5E, 0xC3, 0x8B,
        0x40, 0x10, 0xFF, 0x56, 0x38, 0x5E, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x83, 0xB8, 0xB0,
        0x05, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x88, 0x45, 0xFC, 0x31, 0xC0, 0x8A, 0x45, 0xFC, 0xA3,
        0x9C, 0x6C, 0x72, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0x3D, 0xE4, 0x19, 0x74, 0x00, 0x02, 0x75, 0x07, 0xB8, 0x01, 0x00,
        0x00, 0x00, 0x5D, 0xC3, 0x31, 0xC0, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0x3D, 0xE4, 0x19, 0x74, 0x00, 0x03, 0x75, 0x07, 0xB8, 0x01, 0x00,
        0x00, 0x00, 0x5D, 0xC3, 0x31, 0xC0, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x04, 0x85,
        0xBC, 0xA2, 0x5B, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0x3D, 0x98, 0x87, 0x82, 0x00, 0x02, 0x75, 0x07, 0xB8, 0x01, 0x00,
        0x00, 0x00, 0x5D, 0xC3, 0x31, 0xC0, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0x3D, 0x98, 0x87, 0x82, 0x00, 0x05, 0x75, 0x07, 0xB8, 0x01, 0x00,
        0x00, 0x00, 0x5D, 0xC3, 0x31, 0xC0, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0x3D, 0x98, 0x87, 0x82, 0x00, 0x06, 0x75, 0x07, 0xB8, 0x01, 0x00,
        0x00, 0x00, 0x5D, 0xC3, 0x31, 0xC0, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0x3D, 0x98, 0x87, 0x82, 0x00, 0x07, 0x75, 0x07, 0xB8, 0x01, 0x00,
        0x00, 0x00, 0x5D, 0xC3, 0x31, 0xC0, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0x3D, 0xB8, 0x88, 0x82, 0x00, 0x00, 0x75, 0x07, 0xB8, 0x01, 0x00,
        0x00, 0x00, 0x5D, 0xC3, 0x31, 0xC0, 0x5D, 0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0xFF, 0x15, 0x8C, 0x60,
        0x82, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x89, 0xC1, 0xE8, 0x97, 0xFF, 0xFF, 0xFF, 0x31, 0xDB, 0x85, 0xC0, 0x74, 0x03,
        0x8D, 0x1C, 0x01, 0x89, 0xD8, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x52, 0x8B, 0x1D, 0x98, 0x39, 0x5C, 0x00, 0x89, 0xC2, 0xB8, 0x70, 0xA2, 0x5A, 0x00,
        0xE8, 0x6C, 0x07, 0xFF, 0xFF, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x56, 0x89, 0xDE, 0x8D, 0x50, 0x04, 0xC6, 0x00, 0xFE, 0x89, 0xCB, 0x88, 0x48, 0x01, 0x89,
        0xF0, 0xE8, 0xDB, 0x20, 0xFD, 0xFF, 0x5E, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xC1, 0xE0, 0x08,
        0x05, 0x28, 0x36, 0x68, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0x3D, 0xC4, 0x1C, 0x74, 0x00, 0xFF, 0x74, 0x0A, 0xB8, 0x10, 0x00,
        0x00, 0x00, 0xE8, 0xFA, 0xCC, 0xFA, 0xFF, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x83, 0xC0, 0x04,
        0xE8, 0x4C, 0x76, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x04,
        0xE8, 0x1C, 0x77, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0xC3,
    ],
];

// ---------------------------------------------------------------------------
// Dump-observed globals, seven values in R611DK_DUMPS order.
// ---------------------------------------------------------------------------

/// `dword_5C3998`: pool flags handed to `sub_545990` (0 in 7/7 dumps).
pub const R611DK_5C3998: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
/// `dword_5C4880`: event handle tested by `sub_5563D0` (0 in 7/7 dumps).
pub const R611DK_5C4880: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
/// `dword_726C9C`: byte written by `sub_4801B0`; holds 0xFF in 7/7 dumps.
pub const R611DK_726C9C: [u32; 7] = [255, 255, 255, 255, 255, 255, 255];
/// `dword_7419E4`: state compared by `sub_4AA010`/`sub_4AA070`; 2 in 7/7.
pub const R611DK_7419E4: [u32; 7] = [2, 2, 2, 2, 2, 2, 2];
/// `dword_828798`: state compared by `sub_505360/5053A0/5053C0/5053E0`; 0 in 7/7.
pub const R611DK_828798: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
/// `dword_8288B8`: state compared by `sub_5060A0`; 0 in 7/7.
pub const R611DK_8288B8: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
/// `dword_82608C`: indirect callee used by `sub_518B10`; 0 in 7/7 dumps.
pub const R611DK_82608C: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
/// `dword_741CC4`: gate tested by `sub_4C1740`; 0xFFFFFFFF (-1) in 7/7 dumps.
pub const R611DK_741CC4: [i32; 7] = [-1, -1, -1, -1, -1, -1, -1];

/// `off_5BA2BC` table: seven string pointers, identical in 7/7 dumps; slot 7 = 0.
pub const R611DK_5BA2BC: [u32; 8] = [
    0x0059_8E97,
    0x0059_8E9B,
    0x0059_8E9F,
    0x0059_8EA3,
    0x0059_8EA7,
    0x0059_8EAB,
    0x0059_8EAF,
    0,
];

/// `aSoftfont` string at 0x005AA270 ("SOFTFONT\0"), identical in 7/7 dumps.
pub const R611DK_5AA270: &[u8] = b"SOFTFONT\0";

/// Non-zero byte counts over 0x0087F364..+640 (the `sub_526AB0` fill range).
pub const R611DK_87F364_NONZERO: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
/// Non-zero byte counts over 0x0087F76C..+76800 (the `sub_528D20` fill range).
pub const R611DK_87F76C_NONZERO: [u32; 7] = [921, 924, 925, 927, 922, 0, 923];
/// First dword at 0x0087F76C (zeroed by `sub_528D20`), per dump.
pub const R611DK_87F76C_D0: [u32; 7] = [13, 59, 58, 56, 53, 0, 57];
/// Second dword at 0x0087F770, per dump.
pub const R611DK_87F770_D0: [u32; 7] = [96, 96, 96, 96, 96, 0, 96];
/// Non-zero byte counts over 0x008AE384..+3328 (the `sub_539CC0` fill range).
pub const R611DK_8AE384_NONZERO: [u32; 7] = [78, 0, 0, 78, 78, 0, 0];
/// Non-zero byte counts over 0x00683628..+2048 (the `sub_469030` record table).
pub const R611DK_683628_NONZERO: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];

// ===========================================================================
// Function bodies
// ===========================================================================

/// `sub_4C6760` @ 0x004C6760: EAX -> [ebp-8] -> [ebp-4] -> EAX, an identity
/// on the 32-bit value.  Its only call site at 0x0048529F stores the result
/// into [ebp-0xC] and then tests the original [ebp-0x10].
pub fn r611dk_4c6760(value: u32) -> u32 {
    value
}

/// `sub_526AB0` @ 0x00526AB0: zero-fills 0x280 (640) bytes at 0x0087F364 via
/// the `sub_547C8C` memset thunk (`push ebx; xor ebx,ebx; call sub_547CA1`).
pub fn r611dk_526ab0(zero_fill: impl FnOnce(u32, u32)) {
    zero_fill(0x0087_F364, 0x280);
}

/// `sub_526AD0` @ 0x00526AD0: same 640-byte zero-fill of 0x0087F364.
pub fn r611dk_526ad0(zero_fill: impl FnOnce(u32, u32)) {
    zero_fill(0x0087_F364, 0x280);
}

/// `sub_526AF0` @ 0x00526AF0: same 640-byte zero-fill of 0x0087F364.
pub fn r611dk_526af0(zero_fill: impl FnOnce(u32, u32)) {
    zero_fill(0x0087_F364, 0x280);
}

/// `sub_528D20` @ 0x00528D20: zero-fills 0x12C00 (76800) bytes at 0x0087F76C.
pub fn r611dk_528d20(zero_fill: impl FnOnce(u32, u32)) {
    zero_fill(0x0087_F76C, 0x0001_2C00);
}

/// `sub_52B0A0` @ 0x0052B0A0: loads and returns dword [a1+0x2A4] (676).
pub fn r611dk_52b0a0(a1: u32, read: impl FnOnce(u32) -> u32) -> u32 {
    read(a1.wrapping_add(0x2A4))
}

/// `sub_539CC0` @ 0x00539CC0: zero-fills 0xD00 (3328) bytes at 0x008AE384.
pub fn r611dk_539cc0(zero_fill: impl FnOnce(u32, u32)) {
    zero_fill(0x008A_E384, 0xD00);
}

/// `sub_545C20` @ 0x00545C20: `sub_545990(NULL, a1, dword_5C3998)`; returns
/// the allocator result, then `ret 4` pops the single stack argument.
pub fn r611dk_545c20(
    a1: i32,
    pool_flags: u32,
    alloc: impl FnOnce(Option<&'static str>, i32, u32) -> u32,
) -> u32 {
    alloc(None, a1, pool_flags)
}

/// `sub_5563D0` @ 0x005563D0: if dword_5C4880 != 0, returns `SetEvent(handle)`
/// (`delay_` @ 0x005469E0); otherwise leaves EAX untouched (returns the
/// caller's entry value, e.g. the previous `SetEvent` result at 0x00548942).
pub fn r611dk_5563d0(eax_seed: u32, event_handle: u32, set_event: impl FnOnce(u32) -> u32) -> u32 {
    if event_handle != 0 {
        set_event(event_handle)
    } else {
        eax_seed
    }
}

/// `sub_5572B0` @ 0x005572B0: v1 = [this+0xC]; if [v1+0x38] != 0 call it with
/// EAX = [this+0x10], else return 0.
pub fn r611dk_5572b0(
    this: u32,
    read: impl Fn(u32) -> u32,
    call: impl FnOnce(u32, u32) -> i32,
) -> i32 {
    let v1 = read(this.wrapping_add(0xC));
    let callback = read(v1.wrapping_add(0x38));
    if callback == 0 {
        0
    } else {
        let arg = read(this.wrapping_add(0x10));
        call(callback, arg)
    }
}

/// `sub_4298F0` @ 0x004298F0: `cmp dword [eax+0x5B0], 0; ret`.  EAX still
/// holds `this`; the comparison flags are left live (`__spoils`).  Returns
/// `(eax, field_nonzero)`.  Its only call site at 0x0040C4E4 ignores both.
pub fn r611dk_4298f0(this: u32, read: impl FnOnce(u32) -> u32) -> (u32, bool) {
    let field = read(this.wrapping_add(0x5B0));
    (this, field != 0)
}

/// `sub_4801B0` @ 0x004801B0: stores the zero-extended low byte of EAX into
/// dword_726C9C and returns that zero-extended byte.
pub fn r611dk_4801b0(eax: u32, dword_726c9c: &mut u32) -> u32 {
    let byte = eax & 0xFF;
    *dword_726c9c = byte;
    byte
}

/// `sub_4AA010` @ 0x004AA010: returns 1 when dword_7419E4 == 2, else 0.
pub fn r611dk_4aa010(state: u32) -> u32 {
    u32::from(state == 2)
}

/// `sub_4AA070` @ 0x004AA070: returns 1 when dword_7419E4 == 3, else 0.
pub fn r611dk_4aa070(state: u32) -> u32 {
    u32::from(state == 3)
}

/// `sub_4C7080` @ 0x004C7080: 32-bit table lookup off_5BA2BC[a1].
pub fn r611dk_4c7080(index: u32, read: impl FnOnce(u32) -> u32) -> u32 {
    read(0x005B_A2BCu32.wrapping_add(index.wrapping_mul(4)))
}

/// `sub_505360` @ 0x00505360: returns 1 when dword_828798 == 2, else 0.
pub fn r611dk_505360(state: u32) -> u32 {
    u32::from(state == 2)
}

/// `sub_5053A0` @ 0x005053A0: returns 1 when dword_828798 == 5, else 0.
pub fn r611dk_5053a0(state: u32) -> u32 {
    u32::from(state == 5)
}

/// `sub_5053C0` @ 0x005053C0: returns 1 when dword_828798 == 6, else 0.
pub fn r611dk_5053c0(state: u32) -> u32 {
    u32::from(state == 6)
}

/// `sub_5053E0` @ 0x005053E0: returns 1 when dword_828798 == 7, else 0.
pub fn r611dk_5053e0(state: u32) -> u32 {
    u32::from(state == 7)
}

/// `sub_5060A0` @ 0x005060A0: returns 1 when dword_8288B8 == 0, else 0.
pub fn r611dk_5060a0(state: u32) -> u32 {
    u32::from(state == 0)
}

/// `sub_518B10` @ 0x00518B10: indirect `call dword [0x82608C]` with EAX=a1.
/// The pointer is 0 in all seven dumps, so no target is recorded there.
pub fn r611dk_518b10(a1: u32, fn_ptr: u32, call: impl FnOnce(u32, u32) -> u32) -> u32 {
    call(fn_ptr, a1)
}

/// `sub_54C120` @ 0x0054C120: n = sub_54C0C0(a1, a2); return n != 0 ? a1+n : 0
/// (ECX keeps a1 across the call, `lea ebx,[ecx+eax]`).
pub fn r611dk_54c120(a1: u32, a2: u32, lookup: impl FnOnce(u32, u32) -> u32) -> u32 {
    let n = lookup(a1, a2);
    if n != 0 {
        a1.wrapping_add(n)
    } else {
        0
    }
}

/// `sub_555210` @ 0x00555210: `sub_545990(aSoftfont, a1, dword_5C3998)` with
/// the literal pointer 0x005AA270 ("SOFTFONT").
pub fn r611dk_555210(
    a1: i32,
    pool_flags: u32,
    alloc: impl FnOnce(&'static str, i32, u32) -> u32,
) -> u32 {
    alloc("SOFTFONT", a1, pool_flags)
}

/// `sub_576570` @ 0x00576570: writes header byte 0xFE at a1[0] and a2's low
/// byte at a1[1], then `sub_548660(a3, a1+4, a2, a2)` (EAX=a3, EDX=a1+4,
/// ECX=a2, EBX=a2).  `buf` stands for the a1 buffer, offset 4 as the index.
pub fn r611dk_576570(
    buf: &mut [u8],
    a2: u32,
    a3: u32,
    copy: impl FnOnce(u32, usize, u32, u32) -> i32,
) -> i32 {
    buf[0] = 0xFE;
    buf[1] = a2 as u8;
    copy(a3, 4, a2, a2)
}

/// `sub_469030` @ 0x00469030: returns 0x00683628 + (a1 << 8) (256-byte rows).
pub fn r611dk_469030(a1: u32) -> u32 {
    0x0068_3628u32.wrapping_add(a1.wrapping_shl(8))
}

/// `sub_4C1740` @ 0x004C1740: if dword_741CC4 != -1 returns sub_46E450(0x10);
/// otherwise leaves EAX untouched (returns the entry EAX seed).
pub fn r611dk_4c1740(eax_seed: u32, gate: i32, call: impl FnOnce(u32) -> u32) -> u32 {
    if gate != -1 {
        call(0x10)
    } else {
        eax_seed
    }
}

/// `sub_5187C0` @ 0x005187C0: `sub_50FE20(a1+4, a2)` (EAX=this+4, ECX=a2).
pub fn r611dk_5187c0(a1: u32, a2: u32, call: impl FnOnce(u32, u32) -> u32) -> u32 {
    call(a1.wrapping_add(4), a2)
}

/// `sub_5187E0` @ 0x005187E0: `sub_50FF10(*(a1+4))`.
pub fn r611dk_5187e0(a1: u32, read: impl FnOnce(u32) -> u32, call: impl FnOnce(u32) -> u32) -> u32 {
    call(read(a1.wrapping_add(4)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn le32(code: &[u8], off: usize) -> u32 {
        u32::from_le_bytes([code[off], code[off + 1], code[off + 2], code[off + 3]])
    }

    fn call_target(code: &[u8], ea: u32) -> Option<u32> {
        let at = code.iter().position(|&b| b == 0xE8)?;
        let rel = i32::from_le_bytes([code[at + 1], code[at + 2], code[at + 3], code[at + 4]]);
        Some(ea.wrapping_add(at as u32 + 5).wrapping_add(rel as u32))
    }

    #[test]
    fn r611dk_code_bytes_and_sizes_match_dump() {
        assert_eq!(R611DK_EAS.len(), 28);
        assert_eq!(R611DK_SIZES.len(), 28);
        assert_eq!(R611DK_CODE.len(), 28);
        assert_eq!(R611DK_CODE_SHA256.len(), 28);
        for i in 0..28 {
            assert_eq!(R611DK_CODE[i].len(), R611DK_SIZES[i] as usize, "row {i}");
            assert_eq!(R611DK_CODE_SHA256[i].len(), 64, "row {i}");
        }
        // 22-byte family: stack frame + tail marker shapes.
        assert_eq!(R611DK_CODE[0].len(), 22);
        assert_eq!(&R611DK_CODE[0][0..3], &[0x55, 0x89, 0xE5]);
        assert_eq!(&R611DK_CODE[1][0..5], &[0x52, 0x55, 0x89, 0xE5, 0xBA]);
        assert_eq!(le32(R611DK_CODE[1], 5), 0x280);
        assert_eq!(le32(R611DK_CODE[1], 10), 0x0087_F364);
        assert_eq!(
            call_target(R611DK_CODE[1], R611DK_EAS[1]),
            Some(0x0054_7C8C)
        );
        assert_eq!(le32(R611DK_CODE[2], 10), 0x0087_F364);
        assert_eq!(le32(R611DK_CODE[3], 10), 0x0087_F364);
        assert_eq!(le32(R611DK_CODE[4], 5), 0x0001_2C00);
        assert_eq!(le32(R611DK_CODE[4], 10), 0x0087_F76C);
        assert_eq!(le32(R611DK_CODE[6], 5), 0xD00);
        assert_eq!(le32(R611DK_CODE[6], 10), 0x008A_E384);
        assert_eq!(R611DK_CODE[0][21], 0xC3);
        // 23-byte family.
        assert_eq!(
            &R611DK_CODE[10][13..19],
            &[0xB8, 0xB0, 0x05, 0x00, 0x00, 0x00]
        );
        assert_eq!(&R611DK_CODE[13][9..13], &[0x03, 0x75, 0x07, 0xB8]);
        assert_eq!(&R611DK_CODE[15][9..13], &[0x02, 0x75, 0x07, 0xB8]);
        assert_eq!(&R611DK_CODE[16][9..13], &[0x05, 0x75, 0x07, 0xB8]);
        assert_eq!(&R611DK_CODE[17][9..13], &[0x06, 0x75, 0x07, 0xB8]);
        assert_eq!(&R611DK_CODE[18][9..13], &[0x07, 0x75, 0x07, 0xB8]);
        assert_eq!(&R611DK_CODE[19][9..13], &[0x00, 0x75, 0x07, 0xB8]);
        assert_eq!(le32(R611DK_CODE[14], 15), 0x005B_A2BC);
        assert_eq!(le32(R611DK_CODE[20], 13), 0x0082_608C);
        assert_eq!(le32(R611DK_CODE[22], 11), 0x005A_A270);
        assert_eq!(le32(R611DK_CODE[21], 5), 0xFFFF_FF97);
        assert_eq!(
            call_target(R611DK_CODE[21], R611DK_EAS[21]),
            Some(0x0054_C0C0)
        );
        // 24-byte family.
        assert_eq!(
            &R611DK_CODE[24][12..19],
            &[0xC1, 0xE0, 0x08, 0x05, 0x28, 0x36, 0x68]
        );
        assert_eq!(
            &R611DK_CODE[24][18..24],
            &[0x68, 0x00, 0x89, 0xEC, 0x5D, 0xC3]
        );
        assert_eq!(le32(R611DK_CODE[25], 5), 0x0074_1CC4);
        assert_eq!(le32(R611DK_CODE[25], 13), 0x10);
        assert_eq!(
            call_target(R611DK_CODE[25], R611DK_EAS[25]),
            Some(0x0046_E450)
        );
        assert_eq!(
            call_target(R611DK_CODE[26], R611DK_EAS[26]),
            Some(0x0050_FE20)
        );
        assert_eq!(
            call_target(R611DK_CODE[27], R611DK_EAS[27]),
            Some(0x0050_FF10)
        );
        assert_eq!(
            R611DK_CODE_SHA256[0],
            "7ae371134425e15eb4719cfcf5d9a6768a083f411ce1478eb1d4350a6897206d"
        );
        assert_eq!(
            R611DK_CODE_SHA256[27],
            "49a94c08e2ed4ea0dc5405413733a178f72f8dc322aff4aa2652e309e5d3146d"
        );
    }

    #[test]
    fn r611dk_4c6760_is_identity() {
        assert_eq!(r611dk_4c6760(0xDEAD_BEEF), 0xDEAD_BEEF);
        assert_eq!(r611dk_4c6760(0), 0);
        assert_eq!(r611dk_4c6760(0xFFFF_FFFF), 0xFFFF_FFFF);
    }

    #[test]
    fn r611dk_526ab0_zero_fills_87f364_640() {
        assert_eq!(R611DK_87F364_NONZERO, [0; 7]);
        let mut seen = (0u32, 0u32);
        r611dk_526ab0(|dst, len| seen = (dst, len));
        assert_eq!(seen, (0x0087_F364, 640));
    }

    #[test]
    fn r611dk_526ad0_zero_fills_87f364_640() {
        let mut seen = (0u32, 0u32);
        r611dk_526ad0(|dst, len| seen = (dst, len));
        assert_eq!(seen, (0x0087_F364, 640));
    }

    #[test]
    fn r611dk_526af0_zero_fills_87f364_640() {
        let mut seen = (0u32, 0u32);
        r611dk_526af0(|dst, len| seen = (dst, len));
        assert_eq!(seen, (0x0087_F364, 640));
    }

    #[test]
    fn r611dk_528d20_zero_fills_87f76c_76800() {
        assert_eq!(R611DK_87F76C_D0, [13, 59, 58, 56, 53, 0, 57]);
        assert_eq!(R611DK_87F770_D0, [96, 96, 96, 96, 96, 0, 96]);
        assert_eq!(R611DK_87F76C_NONZERO[5], 0);
        assert_eq!(R611DK_87F76C_NONZERO[0], 921);
        let mut seen = (0u32, 0u32);
        r611dk_528d20(|dst, len| seen = (dst, len));
        assert_eq!(seen, (0x0087_F76C, 76800));
    }

    #[test]
    fn r611dk_52b0a0_reads_field_2a4() {
        let mut addr = 0u32;
        let got = r611dk_52b0a0(0x0010_0000, |a| {
            addr = a;
            0x1234_5678
        });
        assert_eq!((addr, got), (0x0010_02A4, 0x1234_5678));
        assert_eq!(r611dk_52b0a0(0, |_| 7), 7);
    }

    #[test]
    fn r611dk_539cc0_zero_fills_8ae384_3328() {
        assert_eq!(R611DK_8AE384_NONZERO, [78, 0, 0, 78, 78, 0, 0]);
        let mut seen = (0u32, 0u32);
        r611dk_539cc0(|dst, len| seen = (dst, len));
        assert_eq!(seen, (0x008A_E384, 3328));
    }

    #[test]
    fn r611dk_545c20_allocates_with_null_tag_and_dumped_pool_flags() {
        assert_eq!(R611DK_5C3998, [0; 7]);
        let mut seen = (Some("sentinel"), 0i32, 1u32);
        let got = r611dk_545c20(0x2A, R611DK_5C3998[0], |tag, size, flags| {
            seen = (tag, size, flags);
            0x0099_0000
        });
        assert_eq!(seen, (None, 0x2A, 0));
        assert_eq!(got, 0x0099_0000);
    }

    #[test]
    fn r611dk_5563d0_returns_eax_seed_when_event_handle_is_zero() {
        assert_eq!(R611DK_5C4880, [0; 7]);
        let mut called = false;
        let got = r611dk_5563d0(0xCAFE_0001, R611DK_5C4880[0], |_| {
            called = true;
            7
        });
        assert_eq!((got, called), (0xCAFE_0001, false));
        let got = r611dk_5563d0(0, 0xABC, |h| h + 1);
        assert_eq!(got, 0xABD);
    }

    #[test]
    fn r611dk_5572b0_dispatches_slot_38_or_returns_zero() {
        // Synthetic object: this=0x1000 -> [0x100C]=0x2000; slot 0 -> return 0.
        let read = |a: u32| match a {
            0x100C => 0x2000,
            0x2038 => 0,
            0x1010 => 0x7777,
            other => panic!("unexpected read {other:#x}"),
        };
        assert_eq!(r611dk_5572b0(0x1000, read, |_, _| 9), 0);
        let read = |a: u32| match a {
            0x100C => 0x2000,
            0x2038 => 0x0040_0000,
            0x1010 => 0x7777,
            other => panic!("unexpected read {other:#x}"),
        };
        let mut args = (0u32, 0u32);
        let got = r611dk_5572b0(0x1000, read, |f, arg| {
            args = (f, arg);
            123
        });
        assert_eq!(args, (0x0040_0000, 0x7777));
        assert_eq!(got, 123);
    }

    #[test]
    fn r611dk_4298f0_reads_field_5b0_and_returns_this() {
        let mut addr = 0u32;
        let (eax, nonzero) = r611dk_4298f0(0x0010_0000, |a| {
            addr = a;
            5
        });
        assert_eq!((eax, nonzero), (0x0010_0000, true));
        assert_eq!(addr, 0x0010_05B0);
        assert_eq!(r611dk_4298f0(0x44, |_| 0), (0x44, false));
    }

    #[test]
    fn r611dk_4801b0_stores_zero_extended_byte_and_returns_it() {
        assert_eq!(R611DK_726C9C, [255; 7]);
        let mut slot = R611DK_726C9C[0];
        let got = r611dk_4801b0(0x1234_5678, &mut slot);
        assert_eq!((got, slot), (0x78, 0x78));
        let mut slot = 0xFFFF_FFFF;
        let got = r611dk_4801b0(0xABCD_EF00, &mut slot);
        assert_eq!((got, slot), (0, 0));
    }

    #[test]
    fn r611dk_4aa010_is_state_2() {
        assert_eq!(R611DK_7419E4, [2; 7]);
        assert!(R611DK_7419E4.iter().all(|&v| r611dk_4aa010(v) == 1));
        assert_eq!(r611dk_4aa010(0), 0);
        assert_eq!(r611dk_4aa010(3), 0);
    }

    #[test]
    fn r611dk_4aa070_is_state_3() {
        assert!(R611DK_7419E4.iter().all(|&v| r611dk_4aa070(v) == 0));
        assert_eq!(r611dk_4aa070(3), 1);
        assert_eq!(r611dk_4aa070(2), 0);
    }

    #[test]
    fn r611dk_4c7080_looks_up_dumped_5ba2bc_table() {
        assert_eq!(
            R611DK_5BA2BC,
            [
                0x0059_8E97,
                0x0059_8E9B,
                0x0059_8E9F,
                0x0059_8EA3,
                0x0059_8EA7,
                0x0059_8EAB,
                0x0059_8EAF,
                0
            ]
        );
        for (i, &want) in R611DK_5BA2BC.iter().enumerate() {
            let mut addr = 0u32;
            let got = r611dk_4c7080(i as u32, |a| {
                addr = a;
                R611DK_5BA2BC[i]
            });
            assert_eq!((addr, got), (0x005B_A2BC + 4 * i as u32, want));
        }
        assert_eq!(r611dk_4c7080(7, |_| 0), 0);
    }

    #[test]
    fn r611dk_505360_is_state_2() {
        assert_eq!(R611DK_828798, [0; 7]);
        assert!(R611DK_828798.iter().all(|&v| r611dk_505360(v) == 0));
        assert_eq!(r611dk_505360(2), 1);
        assert_eq!(r611dk_505360(5), 0);
    }

    #[test]
    fn r611dk_5053a0_is_state_5() {
        assert!(R611DK_828798.iter().all(|&v| r611dk_5053a0(v) == 0));
        assert_eq!(r611dk_5053a0(5), 1);
        assert_eq!(r611dk_5053a0(2), 0);
    }

    #[test]
    fn r611dk_5053c0_is_state_6() {
        assert!(R611DK_828798.iter().all(|&v| r611dk_5053c0(v) == 0));
        assert_eq!(r611dk_5053c0(6), 1);
        assert_eq!(r611dk_5053c0(5), 0);
    }

    #[test]
    fn r611dk_5053e0_is_state_7() {
        assert!(R611DK_828798.iter().all(|&v| r611dk_5053e0(v) == 0));
        assert_eq!(r611dk_5053e0(7), 1);
        assert_eq!(r611dk_5053e0(6), 0);
    }

    #[test]
    fn r611dk_5060a0_is_state_zero() {
        assert_eq!(R611DK_8288B8, [0; 7]);
        assert!(R611DK_8288B8.iter().all(|&v| r611dk_5060a0(v) == 1));
        assert_eq!(r611dk_5060a0(1), 0);
    }

    #[test]
    fn r611dk_518b10_calls_indirect_82608c_pointer_with_eax() {
        assert_eq!(R611DK_82608C, [0; 7]);
        let mut args = (1u32, 0u32);
        let got = r611dk_518b10(0x1234, R611DK_82608C[0], |f, a| {
            args = (f, a);
            0x55
        });
        assert_eq!((args, got), ((0, 0x1234), 0x55));
        assert_eq!(r611dk_518b10(7, 0x4000, |_, a| a + 1), 8);
    }

    #[test]
    fn r611dk_54c120_adds_nonzero_helper_result_to_base() {
        let mut seen = (0u32, 0u32);
        let got = r611dk_54c120(0x1000, 0x2000, |a, b| {
            seen = (a, b);
            0
        });
        assert_eq!((seen, got), ((0x1000, 0x2000), 0));
        let got = r611dk_54c120(0x1000, 0x2000, |_, _| 0x24);
        assert_eq!(got, 0x1024);
        let got = r611dk_54c120(0xFFFF_FFF0, 0, |_, _| 0x20);
        assert_eq!(got, 0x10);
    }

    #[test]
    fn r611dk_555210_allocates_softfont_with_dumped_pool_flags() {
        assert_eq!(R611DK_5C3998, [0; 7]);
        assert_eq!(R611DK_5AA270, b"SOFTFONT\0");
        let mut seen = ("", 0i32, 1u32);
        let got = r611dk_555210(0x55, R611DK_5C3998[0], |tag, size, flags| {
            seen = (tag, size, flags);
            0x0088_0000
        });
        assert_eq!(seen, ("SOFTFONT", 0x55, 0));
        assert_eq!(got, 0x0088_0000);
    }

    #[test]
    fn r611dk_576570_writes_header_and_copies_payload() {
        let mut buf = [0u8; 8];
        let mut args = (0u32, 0usize, 0u32, 0u32);
        let got = r611dk_576570(&mut buf, 0x1234_AB56, 0x0008_0000, |a1, a2, a3, a4| {
            args = (a1, a2, a3, a4);
            0x20
        });
        assert_eq!((buf[0], buf[1]), (0xFE, 0x56));
        assert_eq!(args, (0x0008_0000, 4, 0x1234_AB56, 0x1234_AB56));
        assert_eq!(got, 0x20);
    }

    #[test]
    fn r611dk_469030_indexes_256_byte_records_at_683628() {
        assert_eq!(R611DK_683628_NONZERO, [0; 7]);
        assert_eq!(r611dk_469030(0), 0x0068_3628);
        assert_eq!(r611dk_469030(1), 0x0068_3728);
        assert_eq!(r611dk_469030(0xFF), 0x0069_3528);
        assert_eq!(r611dk_469030(0x100), 0x0069_3628);
    }

    #[test]
    fn r611dk_4c1740_returns_eax_seed_when_gate_is_minus_one() {
        assert_eq!(R611DK_741CC4, [-1; 7]);
        let mut called = false;
        let got = r611dk_4c1740(0xCAFE_0002, R611DK_741CC4[0], |_| {
            called = true;
            0
        });
        assert_eq!((got, called), (0xCAFE_0002, false));
        let mut arg = 0u32;
        let got = r611dk_4c1740(0, 0, |a| {
            arg = a;
            0x77
        });
        assert_eq!((arg, got), (0x10, 0x77));
    }

    #[test]
    fn r611dk_5187c0_forwards_this_plus_4_and_a2() {
        let mut seen = (0u32, 0u32);
        let got = r611dk_5187c0(0x1000, 0x2222, |a, b| {
            seen = (a, b);
            0x99
        });
        assert_eq!((seen, got), ((0x1004, 0x2222), 0x99));
    }

    #[test]
    fn r611dk_5187e0_loads_field_4_and_calls_50ff10() {
        let mut addr = 0u32;
        let mut arg = 0u32;
        let got = r611dk_5187e0(
            0x1000,
            |a| {
                addr = a;
                0x0040_0000
            },
            |p| {
                arg = p;
                0x123
            },
        );
        assert_eq!((addr, arg, got), (0x1004, 0x0040_0000, 0x123));
    }
}
