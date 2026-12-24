//! Round 611 Batch DM -- dump-numeric alignment of 28 tiny (27-31 byte) bodies.
//!
//! Every byte and word below was read from the seven sparse read-only dumps
//! (`pairfinal`, `gstatecheck`, `gstatecheck2`, `inputlive`, `inputlive2`,
//! `dialog`, `pause`) through `tools/research/dump_align_kit.py`, which maps
//! virtual addresses through each `*.full.bin.ranges.json` sidecar.  Sparse
//! VAs are never indexed as `mmap[VA]`.  No reference image or perceptual
//! metric is involved.
//!
//! | EA | function | size | dumped body observation |
//! |---|---|---|---|
//! | 0x005668E0 | `sub_5668E0` | 27 | call [0x58F588] (GetModuleHandleA); if 0 call [0x58F5D4] (LoadLibraryA) |
//! | 0x004520B0 | `sub_4520B0` | 28 | fld dword [eax+0xA4] (float getter; racer0+0xA4=0xBF161377) |
//! | 0x00452280 | `sub_452280` | 28 | or byte [eax+0x18],1; call 0x4512A0 (rel32) |
//! | 0x00488190 | `sub_488190` | 28 | mov [edx+0xB0],eax; returns eax (= edx arg) |
//! | 0x004C7060 | `sub_4C7060` | 28 | call 0x4C7040; mov eax,[eax*4+0x5BA2BC] |
//! | 0x004F7000 | `sub_4F7000` | 28 | mov edx,0x20; call 0x4F6EF0 |
//! | 0x004F7020 | `sub_4F7020` | 28 | mov edx,0x40; call 0x4F6EF0 |
//! | 0x005014C0 | `sub_5014C0` | 28 | mov edx,0x30; call 0x547C8C (zero-fill) |
//! | 0x0051CC50 | `sub_51CC50` | 28 | call 0x555490; [0x855450]=eax; [0x855464]=1 |
//! | 0x0054D4E7 | `sub_54D4E7` | 28 | push 0,0,0x54D4FC,ebp; call 0x58E8A2 (RtlUnwind) |
//! | 0x004668C0 | `sub_4668C0` | 29 | edx=0x840,eax=0x682B84,call 0x547C8C; byte[0x6833C8]=0xFF |
//! | 0x004E8E00 | `sub_4E8E00` | 29 | eax=1; call 0x49EA40; if eax!=0 [0x821554]=1 |
//! | 0x00505800 | `sub_505800` | 29 | ebx=8,edx=1,eax=0x5BE938; call 0x546C10 (memset_) |
//! | 0x00565D80 | `sub_565D80` | 29 | pushfd; xor eax,0x200000; popfd; pushfd; xor -> EFLAGS.ID probe |
//! | 0x0041FDD0 | `sub_41FDD0` | 30 | call 0x41FD40 (ecx=a2); return saved a1 |
//! | 0x00496780 | `sub_496780` | 30 | mov [edx+0x74],eax; mov eax,1 |
//! | 0x004C6360 | `sub_4C6360` | 30 | lea edx,[a1+0xA]; mov eax,a2; call 0x5069C0 (ecx=a3) |
//! | 0x004E6B50 | `sub_4E6B50` | 30 | edx=0x2D00,eax=0x81B00C,call 0x547C8C; [0x81DD0C]=0 |
//! | 0x00504B70 | `sub_504B70` | 30 | 0x59A7D8,0x59A7E4 -> call 0x5668FC; if non-null call eax(12,0) |
//! | 0x00556E70 | `sub_556E70` | 30 | register shuffle; push 1,a1,a5; call 0x54A150; ret 8 |
//! | 0x00568140 | `sub_568140` | 30 | cdecl: [a1+8]=a2; [a1+0xC]=a3; *a3=0x56815E; return EAX |
//! | 0x00580600 | `sub_580600` | 30 | byte[0x5C8E78]!=0 -> cold path at 0x58073E; return 0 |
//! | 0x00586458 | `sub_586458` | 30 | loop: fld [ecx]; add edx,4; add ecx,4; fstp [edx-4]; return eax |
//! | 0x00452940 | `sub_452940` | 31 | [0x676170]=1; [0x67618C]=eax; return eax |
//! | 0x00452960 | `sub_452960` | 31 | [0x676170]=1; [0x676188]=eax; return eax |
//! | 0x00453580 | `sub_453580` | 31 | mov eax,[eax*2+0x5B0786]; sar eax,16; call 0x530080 |
//! | 0x0045E560 | `sub_45E560` | 31 | eax=a1; edx=0; call 0x54D940; [0x6816E8]=edx |
//! | 0x00463CC0 | `sub_463CC0` | 31 | call 0x526630; ebx=0x78,eax=0x68210C,edx=0; call 0x546C10 |

#![allow(dead_code)]

/// Dump order used by every `R611DM_*` per-dump array.
pub const R611DM_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

/// Entry EA of each of the 28 bodies, in table order.
pub const R611DM_EAS: [u32; 28] = [
    0x005668E0, 0x004520B0, 0x00452280, 0x00488190, 0x004C7060, 0x004F7000, 0x004F7020, 0x005014C0,
    0x0051CC50, 0x0054D4E7, 0x004668C0, 0x004E8E00, 0x00505800, 0x00565D80, 0x0041FDD0, 0x00496780,
    0x004C6360, 0x004E6B50, 0x00504B70, 0x00556E70, 0x00568140, 0x00580600, 0x00586458, 0x00452940,
    0x00452960, 0x00453580, 0x0045E560, 0x00463CC0,
];

/// Body length in bytes at each EA (the sizes that define this batch).
pub const R611DM_SIZES: [u8; 28] = [
    27, 28, 28, 28, 28, 28, 28, 28, 28, 28, 29, 29, 29, 29, 30, 30, 30, 30, 30, 30, 30, 30, 30, 31,
    31, 31, 31, 31,
];

/// SHA-256 of the dumped body bytes at each EA; identical in all 7 dumps.
pub const R611DM_CODE_SHA256: [&str; 28] = [
    "602a4697498c2e4eeb5aa767eaf56987b73b7e8640dc24624e336f0045585051",
    "d05035d308ae607ed022514ac51d00786381bebb4ffc1e21128c956a35e9eae7",
    "e2ba59f8bf1f1ea74f0c338357700a78cb23a68e15e1e12a282e3671b6fa8d16",
    "93cc10f76debef6597075733872bc9cd2fa4020f84067e0565bd7cb7fe5e9bba",
    "4a8ccb874866f1f691bba0a2be66d36d790dc5476883b8e11467a4077ca70e40",
    "9edb9d82bd8bbcd333b61b9527f12b6a591b759a4f8062bb2148d64080e1c8b7",
    "52c9bc2cd2acf602f6f73a0b2d79a87cc1b9c80d09d337746d2acd10dacf3075",
    "51eaaf4e70b47461c880eb796f16989b4ef7f2e5e05612a7ab3edb09a02aedf5",
    "e41da34d6ec48bdadeb621322777016f5bf263d53e889a3ad13de30934fa8e5b",
    "5ca98476f79fab33bef440f2f018ed0189cf4e730e646c9c56625ae095b8d0fe",
    "76e6e8fb6bc87be91b117036d309c2da4ca64289c0b9009e42660897a8f0e0eb",
    "a0ced66e3c43e03d308ad8415098d7c62d92d390049fef1f2e1aa5f1e27cdac2",
    "23cfda71c237ac0c8dd3f41cc4ade20201b1017c84b81853e529b7b050604a6d",
    "a64eab41709e017bfd3f707e34fee73ec8acc700f52223bad2a078f8244e036f",
    "ee09424efe506c3701880b281455e800cf516721ea65202d9f75de1180720352",
    "cc6ad27a062bb7aae691c107006c290c82f83f82faf45ab7e9f14790d8c6a0fd",
    "22065b2c1f7c18edf377ba9efb999664478068c9a1248b68a6d3eeb89f790cfe",
    "e250b47fb19509ccb91deb9279fd91266cbbb846165a9c3d3df6c4ab6bb5d30a",
    "3a2bd949c5792084dadf7c1a01cf3677e76ea20e920152fadd7b8ebd424fbe2d",
    "7d0d8fc1369f98b3fe8afe3f8b428eb0f085a6c16e8630095a0abff7002d4750",
    "ed1e259328577279a25745372e500deb7e76bbca8adcc261b241408843070042",
    "16f5c259bb6eaeef59688aa06c3acd8636c49f885df434699a9d024d22f28209",
    "4b3416eaf822734502be19e6179798593edb0cc87a1ae38a696262692bcb93c1",
    "750a0cda56447cbdba393bc1d687956ff6ab5b938088e0101d29ca0836e63bf0",
    "78b05bd1c66fc419318486b21167c86a5db4c9c372c593305bf0ce3152cf3c9a",
    "ce3ecc76dce0311cd80b84aa4df6e871a5541c7422dd3d78621d0185b5ca94c4",
    "b04014b2520ec7ad7cf17af16b3b45d6bec33fda5b7fabc88e7eeefdf8f7ee73",
    "0188b7582ff6d7f18afd9df11426b95095922870c817e047a7f9d027746ac0f3",
];

/// The dumped body bytes at each EA (pairfinal; identical 7/7).
pub const R611DM_CODE: [&[u8]; 28] = [
    &[
        0x53, 0x51, 0x52, 0x89, 0xC3, 0x53, 0xFF, 0x15, 0x88, 0xF5, 0x58, 0x00, 0x85, 0xC0, 0x75,
        0x07, 0x53, 0xFF, 0x15, 0xD4, 0xF5, 0x58, 0x00, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x8B, 0x80, 0xA4,
        0x00, 0x00, 0x00, 0x89, 0x45, 0xFC, 0xD9, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x80, 0x48, 0x18,
        0x01, 0x8B, 0x45, 0xFC, 0xE8, 0x08, 0xF0, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x8B, 0x45, 0xFC,
        0x8B, 0x55, 0xF8, 0x89, 0x82, 0xB0, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0xE8, 0xD5, 0xFF, 0xFF, 0xFF, 0x89, 0x45, 0xFC, 0x8B,
        0x45, 0xFC, 0x8B, 0x04, 0x85, 0xBC, 0xA2, 0x5B, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xBA, 0x20,
        0x00, 0x00, 0x00, 0xE8, 0xD9, 0xFE, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xBA, 0x40,
        0x00, 0x00, 0x00, 0xE8, 0xB9, 0xFE, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xBA, 0x30,
        0x00, 0x00, 0x00, 0xE8, 0xB5, 0x67, 0x04, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0xE8, 0x37, 0x88, 0x03, 0x00, 0xBA, 0x01, 0x00, 0x00, 0x00, 0xA3,
        0x50, 0x54, 0x85, 0x00, 0x89, 0x15, 0x64, 0x54, 0x85, 0x00, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x57, 0x56, 0x52, 0x51, 0x53, 0x6A, 0x00, 0x6A, 0x00, 0x68, 0xFC, 0xD4, 0x54, 0x00,
        0x55, 0xE8, 0xA6, 0x13, 0x04, 0x00, 0x5B, 0x59, 0x5A, 0x5E, 0x5F, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0xBA, 0x40, 0x08, 0x00, 0x00, 0xB8, 0x84, 0x2B, 0x68, 0x00, 0xE8,
        0xB9, 0x13, 0x0E, 0x00, 0xC6, 0x05, 0xC8, 0x33, 0x68, 0x00, 0xFF, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xE8, 0x33, 0x5C, 0xFB, 0xFF, 0x85, 0xC0,
        0x74, 0x0A, 0xC7, 0x05, 0x54, 0x15, 0x82, 0x00, 0x01, 0x00, 0x00, 0x00, 0x5D, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0xBB, 0x08, 0x00, 0x00, 0x00, 0xBA, 0x01, 0x00, 0x00, 0x00,
        0xB8, 0x38, 0xE9, 0x5B, 0x00, 0xE8, 0xF7, 0x13, 0x04, 0x00, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x9C, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x20, 0x9C, 0x58, 0x89, 0xC1, 0x35, 0x00, 0x00,
        0x20, 0x00, 0x50, 0x9D, 0x9C, 0x58, 0x31, 0xC8, 0x89, 0xEC, 0x5D, 0x9D, 0x59, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xE8, 0x62, 0xFF, 0xFF, 0xFF, 0x8B,
        0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x8B, 0x45, 0xFC,
        0x8B, 0x55, 0xF8, 0x89, 0x42, 0x74, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x8B, 0x55, 0xF8,
        0x83, 0xC2, 0x0A, 0x8B, 0x45, 0xFC, 0xE8, 0x46, 0x06, 0x04, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0xBA, 0x00, 0x2D, 0x00, 0x00, 0xB8, 0x0C, 0xB0, 0x81, 0x00, 0xE8,
        0x29, 0x11, 0x06, 0x00, 0x31, 0xD2, 0x89, 0x15, 0x0C, 0xDD, 0x81, 0x00, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x51, 0x52, 0xB8, 0xD8, 0xA7, 0x59, 0x00, 0xBA, 0xE4, 0xA7, 0x59, 0x00, 0xE8, 0x7B, 0x1D,
        0x06, 0x00, 0x85, 0xC0, 0x74, 0x06, 0x6A, 0x00, 0x6A, 0x0C, 0xFF, 0xD0, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x56, 0x89, 0xC6, 0x89, 0xD0, 0x89, 0xDA, 0x89, 0xCB, 0x8B, 0x4C, 0x24, 0x08, 0x6A, 0x01,
        0x56, 0x8B, 0x74, 0x24, 0x14, 0x56, 0xE8, 0xC6, 0x32, 0xFF, 0xFF, 0x5E, 0xC2, 0x08, 0x00,
    ],
    &[
        0x55, 0x8B, 0xEC, 0x50, 0x56, 0x8B, 0x75, 0x08, 0x8B, 0x45, 0x0C, 0x89, 0x46, 0x08, 0x8B,
        0x45, 0x10, 0x89, 0x46, 0x0C, 0xC7, 0x00, 0x5E, 0x81, 0x56, 0x00, 0x5E, 0x58, 0xC9, 0xC3,
    ],
    &[
        0x53, 0x89, 0xC3, 0x8A, 0x25, 0x78, 0x8E, 0x5C, 0x00, 0x84, 0xE4, 0x0F, 0x85, 0x2D, 0x01,
        0x00, 0x00, 0x0F, 0x84, 0x5A, 0x01, 0x00, 0x00, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x89, 0xC1, 0x31, 0xC0, 0x85, 0xDB, 0x7E, 0x13, 0xD9, 0x01, 0x83, 0xC2, 0x04, 0x83,
        0xC1, 0x04, 0x40, 0xD9, 0x5A, 0xFC, 0x39, 0xD8, 0x7C, 0xF0, 0x8D, 0x40, 0x00, 0x59, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0xC7, 0x05, 0x70, 0x61, 0x67, 0x00,
        0x01, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xA3, 0x8C, 0x61, 0x67, 0x00, 0x89, 0xEC, 0x5D,
        0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0xC7, 0x05, 0x70, 0x61, 0x67, 0x00,
        0x01, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xA3, 0x88, 0x61, 0x67, 0x00, 0x89, 0xEC, 0x5D,
        0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x04, 0x45,
        0x86, 0x07, 0x5B, 0x00, 0xC1, 0xF8, 0x10, 0xE8, 0xE5, 0xCA, 0x0D, 0x00, 0x89, 0xEC, 0x5D,
        0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x31, 0xD2,
        0xE8, 0xCC, 0xF3, 0x0E, 0x00, 0x89, 0x15, 0xE8, 0x16, 0x68, 0x00, 0x89, 0xEC, 0x5D, 0x5A,
        0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0xE8, 0x66, 0x29, 0x0C, 0x00, 0xBB, 0x78, 0x00, 0x00, 0x00,
        0xB8, 0x0C, 0x21, 0x68, 0x00, 0x31, 0xD2, 0xE8, 0x35, 0x2F, 0x0E, 0x00, 0x5D, 0x5A, 0x5B,
        0xC3,
    ],
];

// ---------------------------------------------------------------------------
// Dump-observed globals, seven values in R611DM_DUMPS order.
// ---------------------------------------------------------------------------

pub const R611DM_IAT_58F588: [u32; 7] = [
    0x761A0D00, 0x761A0D00, 0x761A0D00, 0x761A0D00, 0x761A0D00, 0x76730D00, 0x76730D00,
];
pub const R611DM_IAT_58F5D4: [u32; 7] = [
    0x675BEB90, 0x761A0E70, 0x761A0E70, 0x761A0E70, 0x761A0E70, 0x76730E70, 0x76730E70,
];
pub const R611DM_IAT_58F598: [u32; 7] = [
    0x675BEBD0, 0x7619F7F0, 0x7619F7F0, 0x7619F7F0, 0x7619F7F0, 0x7672F7F0, 0x7672F7F0,
];
pub const R611DM_IAT_58F60C: [u32; 7] = [
    0x761A0860, 0x761A0860, 0x761A0860, 0x761A0860, 0x761A0860, 0x76730860, 0x76730860,
];
pub const R611DM_855450: [u32; 7] = [
    0x00B40D00, 0x001F0D00, 0x001F0D00, 0x028F0D00, 0x001F0D00, 0x00000000, 0x001F0D00,
];
pub const R611DM_855464: [u32; 7] = [
    0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000000, 0x00000001,
];
pub const R611DM_7C3C10: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R611DM_TABLE_5BA2BC: [u32; 7] = [
    0x00598E97, 0x00598E97, 0x00598E97, 0x00598E97, 0x00598E97, 0x00598E97, 0x00598E97,
];
pub const R611DM_TABLE_5BA2C0: [u32; 7] = [
    0x00598E9B, 0x00598E9B, 0x00598E9B, 0x00598E9B, 0x00598E9B, 0x00598E9B, 0x00598E9B,
];
pub const R611DM_TABLE_5BA2C4: [u32; 7] = [
    0x00598E9F, 0x00598E9F, 0x00598E9F, 0x00598E9F, 0x00598E9F, 0x00598E9F, 0x00598E9F,
];
pub const R611DM_821554: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R611DM_81DD0C: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R611DM_676170: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R611DM_67618C: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R611DM_676188: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R611DM_6816E8: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R611DM_7C3C18: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R611DM_5AEBF8: [u32; 7] = [
    0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
];
pub const R611DM_9E800C: [u32; 7] = [
    0x71221360, 0x73471360, 0x73471360, 0x73471360, 0x73471360, 0x73191360, 0x73191360,
];
pub const R611DM_9E7FD4: [u32; 7] = [
    0x71291840, 0x734E1FB0, 0x734E1FB0, 0x734E1FB0, 0x734E1FB0, 0x732015B0, 0x732015B0,
];
pub const R611DM_9E7064: [u32; 7] = [
    0x005804A0, 0x005804A0, 0x005804A0, 0x005804A0, 0x005804A0, 0x005804A0, 0x005804A0,
];
pub const R611DM_5C8E78: [u8; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R611DM_6833C8: [u8; 7] = [0, 0, 0, 0, 0, 0, 0];

/// racer0 base (pointer_arrays.racer_table[0] in docs/data/pairfinal_state.json).
/// The `dialog` dump has zeroes over +0xA4..+0xC4 because of an earlier capture.
pub const R611DM_RACER0: u32 = 0x0066_1D98;
pub const R611DM_RACER0_74: [u32; 7] = [
    0x39A172AD, 0x39A172AD, 0x39A172AD, 0x39A172AD, 0x39A172AD, 0x00000000, 0x39A172AD,
];
pub const R611DM_RACER0_A4: [u32; 7] = [
    0xBF161377, 0xBF161377, 0xBF161377, 0xBF161377, 0xBF161377, 0x00000000, 0xBF161377,
];
pub const R611DM_RACER0_A8: [u32; 7] = [
    0x34C80000, 0x34C80000, 0x34C80000, 0x34C80000, 0x34C80000, 0x00000000, 0x34C80000,
];
pub const R611DM_RACER0_AC: [u32; 7] = [
    0xBF4F5E14, 0xBF4F5E14, 0xBF4F5E14, 0xBF4F5E14, 0xBF4F5E14, 0x00000000, 0xBF4F5E14,
];
pub const R611DM_RACER0_B0: [u32; 7] = [
    0x3DD14000, 0x3DD14000, 0x3DD14000, 0x3DD14000, 0x3DD14000, 0x00000000, 0x3DD14000,
];
pub const R611DM_RACER0_B4: [u32; 7] = [
    0x3F7DF200, 0x3F7DF200, 0x3F7DF200, 0x3F7DF200, 0x3F7DF200, 0x00000000, 0x3F7DF200,
];
pub const R611DM_RACER0_B8: [u32; 7] = [
    0xBD977000, 0xBD977000, 0xBD977000, 0xBD977000, 0xBD977000, 0x00000000, 0xBD977000,
];
pub const R611DM_RACER0_BYTE18: [u8; 7] = [172, 0, 0, 164, 37, 0, 0];

/// Dumped `i16` word table read through `mov eax,[eax*2+0x5B0786]; sar eax,16`.
/// The effective element of index `i` is the sign-extended word at 0x5B0788+2*i
/// (the low half of the dword is discarded by the arithmetic shift).
pub const R611DM_TABLE_5B0786_WORDS: [u16; 16] = [
    0x0067, 0x0202, 0x0203, 0x0204, 0x0205, 0x0206, 0x0207, 0x0208, 0x0000, 0x0142, 0x0153, 0x014E,
    0x0000, 0x9678, 0x0067, 0x96A0,
];
pub const R611DM_TABLE_RAW_INDEX0: u32 = 0x02020067;
pub const R611DM_TABLE_RAW_INDEX12: u32 = 0x96780000;
pub const R611DM_TABLE_NEG_INDEX: u32 = 12;

/// 0x4F6EF0 (callee of sub_4F7000/sub_4F7020) scale constants, from dump bytes:
/// 0x4F6F25 = 00 00 80 3c (0.015625, the 64 branch) and
/// 0x4F6F34 = 00 00 00 3d (0.03125, the 32 branch), identical 7/7.
pub const R611DM_SCALE_64_BITS: u32 = 0x3C80_0000;
pub const R611DM_SCALE_32_BITS: u32 = 0x3D00_0000;

/// Dump strings (cstring bytes before the NUL), identical 7/7.
pub const R611DM_STR_598E97: &[u8] = b"eng";
pub const R611DM_STR_59A7D8: &[u8] = b"DDRAW.DLL";
pub const R611DM_STR_59A7E4: &[u8] = b"SetAppCompatData";

/// Import thunks (6-byte `jmp [IAT]`), identical 7/7.
pub const R611DM_58E782_THUNK: [u8; 6] = [0xFF, 0x25, 0x88, 0xF5, 0x58, 0x00];
pub const R611DM_58E704_THUNK: [u8; 6] = [0xFF, 0x25, 0xD4, 0xF5, 0x58, 0x00];
pub const R611DM_58E6FE_THUNK: [u8; 6] = [0xFF, 0x25, 0x98, 0xF5, 0x58, 0x00];
pub const R611DM_58E8A2_THUNK: [u8; 6] = [0xFF, 0x25, 0x0C, 0xF6, 0x58, 0x00];

/// Dumped callee heads (identical 7/7).
pub const R611DM_547C8C_HEAD: [u8; 16] = [
    0x53, 0x31, 0xDB, 0xE8, 0x0D, 0x00, 0x00, 0x00, 0x5B, 0xC3, 0x88, 0xDF, 0x50, 0x89, 0xD8, 0xC1,
];
pub const R611DM_546C10_HEAD: [u8; 24] = [
    0x51, 0x89, 0xD9, 0x50, 0x88, 0xD6, 0xC1, 0xE2, 0x08, 0x88, 0xF2, 0xC1, 0xE2, 0x08, 0x88, 0xF2,
    0xE8, 0x7B, 0xBE, 0x01, 0x00, 0x58, 0x59, 0xC3,
];
pub const R611DM_56815E_HEAD: [u8; 16] = [
    0x55, 0x8B, 0xEC, 0x50, 0x53, 0x51, 0x56, 0x8B, 0x75, 0x08, 0x8B, 0x4E, 0x08, 0x8B, 0x45, 0x0C,
];

/// 0x5BE938 live bytes in all seven dumps (a later state than the 0x01 fill).
pub const R611DM_5BE938_DUMP: [u8; 8] = [1, 0, 1, 0, 1, 0, 1, 0];
/// Non-zero byte count of the 0x682B84 region in pairfinal (later code reuses it).
pub const R611DM_682B84_PAIRFINAL_NONZERO: u32 = 40;

// ===========================================================================
// Function bodies
// ===========================================================================

/// `sub_5668E0` @ 0x005668E0 (27 B): EAX=name; GetModuleHandleA(name), else LoadLibraryA(name).
/// IAT thunks in the dump: 0x58E782 jmp [0x58F588], 0x58E704 jmp [0x58F5D4].
pub fn r611dm_5668e0(
    a1: u32,
    get_module_handle: impl FnOnce(u32) -> u32,
    load_library: impl FnOnce(u32) -> u32,
) -> u32 {
    let h = get_module_handle(a1);
    if h != 0 {
        h
    } else {
        load_library(a1)
    }
}

/// `sub_4520B0` @ 0x004520B0 (28 B): returns the float at `a1 + 0xA4` (EAX=a1).
/// In the racer object that dword is `road_frame_right[0]`: 0xBF161377 in 6/7 dumps.
pub fn r611dm_4520b0(a1: u32, read_f32: impl FnOnce(u32) -> f32) -> f32 {
    read_f32(a1.wrapping_add(0xA4))
}

/// `sub_452280` @ 0x00452280 (28 B): sets bit 0 at `[a1+0x18]`, then calls 0x4512A0(a1, ecx=a2).
pub fn r611dm_452280(
    a1: u32,
    a2: u32,
    flags_byte_at_18: &mut u8,
    callee: impl FnOnce(u32, u32) -> i32,
) -> i32 {
    *flags_byte_at_18 |= 1;
    callee(a1, a2)
}

/// `sub_488190` @ 0x00488190 (28 B): `*(u32*)(a1+0xB0) = a2; return a2;`.
/// Dumped racer0+0xB0 = 0x3DD14000 (road_frame_normal[0]) in 6/7 dumps.
pub fn r611dm_488190(a1: u32, a2: u32, field_at_b0: &mut u32) -> u32 {
    *field_at_b0 = a2;
    a2
}

/// `sub_4C7060` @ 0x004C7060 (28 B): `return off_5BA2BC[sub_4C7040()]`.
/// sub_4C7040 returns dword_7C3C10 (0 in 7/7 dumps); table[0] = 0x598E97 = "eng".
pub fn r611dm_4c7060(index: u32, read_dword: impl FnOnce(u32) -> u32) -> u32 {
    read_dword(0x005B_A2BCu32.wrapping_add(index.wrapping_mul(4)))
}

/// `sub_4F7000` @ 0x004F7000 (28 B): `return sub_4F6EF0(a1, 32)` (EDX=0x20).
pub fn r611dm_4f7000(a1: u32, callee: impl FnOnce(u32, u32) -> u32) -> u32 {
    callee(a1, 0x20)
}

/// `sub_4F7020` @ 0x004F7020 (28 B): `return sub_4F6EF0(a1, 64)` (EDX=0x40).
pub fn r611dm_4f7020(a1: u32, callee: impl FnOnce(u32, u32) -> u32) -> u32 {
    callee(a1, 0x40)
}

/// `sub_5014C0` @ 0x005014C0 (28 B): `__thiscall` zero-fill of 0x30 bytes at this
/// through 0x547C8C (push ebx; xor ebx,ebx; call 0x547CA1 -> qword zero fill).
pub fn r611dm_5014c0(this: u32, zero_fill: impl FnOnce(u32, u32) -> i32) -> i32 {
    zero_fill(this, 0x30)
}

/// `sub_51CC50` @ 0x0051CC50 (28 B): allocate from 0x555490, publish at 0x855450,
/// set dword 0x855464 = 1, return the pointer. 0x855464 is 1 in 6/7 dumps (dialog 0).
pub fn r611dm_51cc50(
    allocate: impl FnOnce() -> u32,
    dword_855450: &mut u32,
    dword_855464: &mut u32,
) -> u32 {
    let p = allocate();
    *dword_855450 = p;
    *dword_855464 = 1;
    p
}

/// `sub_54D4E7` @ 0x0054D4E7 (28 B): SEH stub `RtlUnwind(EBP, 0x54D4FC, 0, 0)`.
/// 0x58E8A2 is `jmp [0x58F60C]`; the dumps call that slot RtlUnwind (0x761A0860).
pub fn r611dm_54d4e7(ebp: u32, rtl_unwind: impl FnOnce(u32, u32, u32, u32)) {
    rtl_unwind(ebp, 0x0054_D4FC, 0, 0);
}

/// `sub_4668C0` @ 0x004668C0 (29 B): zero-fill 0x840 bytes at 0x682B84 (0x547C8C),
/// then store byte 0xFF at 0x6833C8.  (EAX/EDX are set explicitly; ECX is not read.)
pub fn r611dm_4668c0(zero_fill: impl FnOnce(u32, u32), byte_6833c8: &mut u8) {
    zero_fill(0x0068_2B84, 0x840);
    *byte_6833c8 = 0xFF;
}

/// `sub_4E8E00` @ 0x004E8E00 (29 B): `r = sub_49EA40(1); if r != 0 dword_821554 = 1; return r;`
pub fn r611dm_4e8e00(call_49ea40: impl FnOnce(u32) -> u32, dword_821554: &mut u32) -> u32 {
    let r = call_49ea40(1);
    if r != 0 {
        *dword_821554 = 1;
    }
    r
}

/// `sub_505800` @ 0x00505800 (29 B): `memset_(dst=0x5BE938, byte=1, count=8)`.
/// 0x546C10 broadcasts DL over EDX (0x01010101) and calls 0x562AA0 with ECX=EBX=8.
pub fn r611dm_505800(bytes_at_5be938: &mut [u8; 8]) {
    bytes_at_5be938.fill(1);
}

/// `sub_565D80` @ 0x00565D80 (29 B): reads EFLAGS, toggles bit 21 (ID), reads
/// again, restores, and returns `v1 ^ v2` (0x200000 when the ID bit toggles).
pub const R611DM_EFLAGS_ID_BIT: u32 = 0x0020_0000;
pub fn r611dm_565d80(eflags_before: u32, eflags_after_toggle: u32) -> u32 {
    eflags_before ^ eflags_after_toggle
}

/// `sub_41FDD0` @ 0x0041FDD0 (30 B): calls sub_41FD40 with ECX=a2, returns a1 untouched.
pub fn r611dm_41fdd0(a1: u32, a2: u32, callee: impl FnOnce(u32)) -> u32 {
    callee(a2);
    a1
}

/// `sub_496780` @ 0x00496780 (30 B): `*(u32*)(a1+0x74) = a2; return 1;`.
pub fn r611dm_496780(a1: u32, a2: u32, field_at_74: &mut u32) -> u32 {
    *field_at_74 = a2;
    1
}

/// `sub_4C6360` @ 0x004C6360 (30 B): call 0x5069C0 with EAX=a2, EDX=a1+0xA, ECX=a3.
pub fn r611dm_4c6360(a1: u32, a2: u32, a3: u32, callee: impl FnOnce(u32, u32, u32) -> i32) -> i32 {
    callee(a2, a1.wrapping_add(0x0A), a3)
}

/// `sub_4E6B50` @ 0x004E6B50 (30 B): zero-fill 0x2D00 bytes at 0x81B00C, then
/// dword_81DD0C = 0 (the fill already reaches 0x81DD0C; the store is explicit).
pub fn r611dm_4e6b50(zero_fill: impl FnOnce(u32, u32), dword_81dd0c: &mut u32) {
    zero_fill(0x0081_B00C, 0x2D00);
    *dword_81dd0c = 0;
}

/// `sub_504B70` @ 0x00504B70 (30 B): GetProcAddress(DDRAW.DLL, SetAppCompatData)
/// via 0x5668FC; if found call it as (12, 0) and return the result.
pub fn r611dm_504b70(resolve: impl FnOnce(u32, u32) -> Option<fn(u32, u32) -> i32>) -> Option<i32> {
    let f = resolve(0x0059_A7D8, 0x0059_A7E4)?;
    Some(f(12, 0))
}

/// `sub_556E70` @ 0x00556E70 (30 B): register shuffle for sub_54A150.
/// Entry EAX=a1, EDX=a2, EBX=a3, ECX=ecx0, [esp+4]=a4, [esp+8]=a5; it calls
/// `sub_54A150(eax=a2, edx=a3, ecx=a4, stack=a5, a1, 1)` and does `ret 8`.
pub fn r611dm_556e70(
    eax_a1: u32,
    edx_a2: u32,
    ebx_a3: u32,
    stack_a4: u32,
    stack_a5: u32,
    callee: impl FnOnce(u32, u32, u32, u32, u32, u32) -> i32,
) -> i32 {
    callee(edx_a2, ebx_a3, stack_a4, stack_a5, eax_a1, 1)
}

/// `sub_568140` @ 0x00568140 (30 B): cdecl(a1,a2,a3).
/// [a1+8]=a2; [a1+0xC]=a3; *a3=0x56815E; EAX is push/pop-preserved so it returns
/// whatever the caller left in EAX (`entry_eax` below).
pub fn r611dm_568140(
    a1: u32,
    a2: u32,
    a3: u32,
    mut store_u32: impl FnMut(u32, u32),
    entry_eax: u32,
) -> u32 {
    store_u32(a1.wrapping_add(8), a2);
    store_u32(a1.wrapping_add(12), a3);
    store_u32(a3, 0x0056_815E);
    entry_eax
}

/// `sub_580600` @ 0x00580600 (30 B entry chunk; the nonzero path jumps to the
/// cold block at 0x58073E which rejoins at 0x580771 = xor eax,eax; pop ebx; ret).
/// Dump byte_5C8E78 = 1 in all 7 dumps, so the dumped state takes the cold path.
pub fn r611dm_580600(
    a1: u32,
    a2: u32,
    a3: u32,
    byte_5c8e78: &mut u8,
    call_9e800c: impl FnOnce(u32, u32) -> u32,
    sub_54a740: impl FnOnce(u32),
    call_9e7fd4: impl FnOnce(u32, u32),
    sub_54f100: impl FnOnce(),
) -> i32 {
    if *byte_5c8e78 != 0 {
        if call_9e800c(0x25, 0) != 0 {
            sub_54a740(0x0058_04A0);
        }
        call_9e7fd4(a3, a2);
        if a1 != 0 {
            sub_54f100();
        }
        *byte_5c8e78 = 0;
    }
    0
}

/// `sub_586458` @ 0x00586458 (30 B): copy `count` (EBX) f32 values from a1 (EAX)
/// to a2 (EDX); returns the number copied (EAX) or 0 when count <= 0.
pub fn r611dm_586458(src: &[f32], dst: &mut [f32], count: i32) -> i32 {
    if count <= 0 {
        return 0;
    }
    let n = count as usize;
    for i in 0..n {
        dst[i] = src[i];
    }
    count
}

/// `sub_452940` @ 0x00452940 (31 B): dword_676170 = 1; dword_0067618C = result; return result.
pub fn r611dm_452940(result: u32, dword_676170: &mut u32, slot: &mut u32) -> u32 {
    *dword_676170 = 1;
    *slot = result;
    result
}

/// `sub_452960` @ 0x00452960 (31 B): dword_676170 = 1; dword_00676188 = result; return result.
pub fn r611dm_452960(result: u32, dword_676170: &mut u32, slot: &mut u32) -> u32 {
    *dword_676170 = 1;
    *slot = result;
    result
}

/// `sub_453580` @ 0x00453580 (31 B): index the word table with `a1*2`, take the
/// high 16 bits of the loaded dword (`sar eax,16` = sign-extended i16), then
/// call 0x530080(eax=value, ecx=this).
pub fn r611dm_453580(
    a1: u32,
    this: u32,
    read_dword: impl FnOnce(u32) -> u32,
    callee: impl FnOnce(i32, u32) -> i32,
) -> i32 {
    let raw = read_dword(0x005B_0786u32.wrapping_add(a1.wrapping_mul(2)));
    let value = (raw as i32) >> 16;
    callee(value, this)
}

/// `sub_45E560` @ 0x0045E560 (31 B): EAX=a1, EDX=0, call 0x54D940 (jmp 0x567900),
/// then dword_6816E8 = EDX (the callee's EDX result) and return EAX.
pub fn r611dm_45e560(
    a1: u32,
    malloc_54d940: impl FnOnce(u32, u32) -> (u32, u32),
    dword_6816e8: &mut u32,
) -> u32 {
    let (eax, edx) = malloc_54d940(a1, 0);
    *dword_6816e8 = edx;
    eax
}

/// `sub_463CC0` @ 0x00463CC0 (31 B): call 0x526630 first, then
/// `memset_(dst=0x68210C, byte=0, count=0x78)` through 0x546C10.
pub fn r611dm_463cc0(before_fill: impl FnOnce(), fill: impl FnOnce(u32, u8, u32)) {
    before_fill();
    fill(0x0068_210C, 0, 0x78);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r611dm_code_table_matches_dump() {
        assert_eq!(R611DM_EAS.len(), 28);
        assert_eq!(R611DM_SIZES.len(), 28);
        assert_eq!(R611DM_CODE.len(), 28);
        assert_eq!(R611DM_CODE_SHA256.len(), 28);
        let mut total = 0u32;
        for i in 0..28 {
            assert_eq!(
                R611DM_CODE[i].len(),
                R611DM_SIZES[i] as usize,
                "EA {:#x}",
                R611DM_EAS[i]
            );
            total += R611DM_SIZES[i] as u32;
        }
        assert_eq!(total, 820);
        assert_eq!(R611DM_CODE[0].len(), 27);
        assert_eq!(R611DM_CODE[13].len(), 29);
        assert_eq!(R611DM_CODE[27].len(), 31);
        assert_eq!(
            R611DM_CODE_SHA256[0],
            "602a4697498c2e4eeb5aa767eaf56987b73b7e8640dc24624e336f0045585051"
        );
        assert_eq!(
            R611DM_CODE_SHA256[27],
            "0188b7582ff6d7f18afd9df11426b95095922870c817e047a7f9d027746ac0f3"
        );
        assert_eq!(R611DM_CODE[0][26], 0xC3);
        assert_eq!(R611DM_CODE[27][30], 0xC3);
    }

    #[test]
    fn r611dm_5668e0_getmodulehandle_else_loadlibrary() {
        assert_eq!(R611DM_IAT_58F588[0], 0x761A_0D00);
        assert_eq!(R611DM_IAT_58F588[5], 0x7673_0D00);
        assert_eq!(R611DM_58E782_THUNK, [0xFF, 0x25, 0x88, 0xF5, 0x58, 0x00]);
        assert_eq!(R611DM_58E704_THUNK, [0xFF, 0x25, 0xD4, 0xF5, 0x58, 0x00]);
        let mut loaded = 0u32;
        let h = r611dm_5668e0(
            0x0059_A7D8,
            |name| {
                assert_eq!(name, 0x0059_A7D8);
                0x7600_0000
            },
            |_| {
                loaded += 1;
                0
            },
        );
        assert_eq!((h, loaded), (0x7600_0000, 0));
        let h = r611dm_5668e0(
            0x0059_A7D8,
            |_| 0,
            |name| {
                assert_eq!(name, 0x0059_A7D8);
                0x7700_0000
            },
        );
        assert_eq!(h, 0x7700_0000);
    }

    #[test]
    fn r611dm_4520b0_reads_racer0_road_frame_right() {
        assert_eq!(R611DM_RACER0, 0x0066_1D98);
        assert_eq!(R611DM_RACER0_A4[0], 0xBF16_1377);
        assert_eq!(R611DM_RACER0_A4[5], 0); // dialog capture predates the road frame
        assert_eq!(R611DM_RACER0_A4[6], 0xBF16_1377);
        let mut addr = 0u32;
        let v = r611dm_4520b0(R611DM_RACER0, |a| {
            addr = a;
            f32::from_bits(R611DM_RACER0_A4[6])
        });
        assert_eq!(addr, 0x0066_1D98 + 0xA4);
        assert_eq!(v.to_bits(), 0xBF16_1377);
    }

    #[test]
    fn r611dm_452280_sets_bit0_then_calls_4512a0() {
        assert_eq!(R611DM_RACER0_BYTE18[0], 0xAC);
        let mut flags = R611DM_RACER0_BYTE18[0];
        let mut seen = (0u32, 0u32);
        let ret = r611dm_452280(0x0066_1D98, 0x1234_5678, &mut flags, |a, b| {
            seen = (a, b);
            0x77
        });
        assert_eq!(flags, 0xAD); // 0xAC | 1
        assert_eq!(seen, (0x0066_1D98, 0x1234_5678));
        assert_eq!(ret, 0x77);
        let mut flags = 0u8;
        let ret = r611dm_452280(0, 0, &mut flags, |_, _| 5);
        assert_eq!((flags, ret), (1, 5));
    }

    #[test]
    fn r611dm_488190_stores_edx_into_field_at_b0() {
        assert_eq!(R611DM_RACER0_B0[0], 0x3DD1_4000);
        let mut field = R611DM_RACER0_B0[0];
        let ret = r611dm_488190(0x0066_1D98, 0x3F7D_F200, &mut field);
        assert_eq!((field, ret), (0x3F7D_F200, 0x3F7D_F200));
        assert_eq!(R611DM_RACER0_B0[0], 0x3DD1_4000);
    }

    #[test]
    fn r611dm_4c7060_indexes_dumped_language_table() {
        assert_eq!(R611DM_7C3C10, [0; 7]);
        assert_eq!(R611DM_TABLE_5BA2BC[0], 0x0059_8E97);
        assert_eq!(R611DM_TABLE_5BA2C0[0], 0x0059_8E9B);
        assert_eq!(R611DM_STR_598E97, b"eng");
        let mut seen = 0u32;
        let p = r611dm_4c7060(R611DM_7C3C10[0], |a| {
            seen = a;
            R611DM_TABLE_5BA2BC[0]
        });
        assert_eq!(seen, 0x005B_A2BC);
        assert_eq!(p, 0x0059_8E97);
        let p1 = r611dm_4c7060(1, |a| {
            assert_eq!(a, 0x005B_A2C0);
            R611DM_TABLE_5BA2C0[0]
        });
        assert_eq!(p1, 0x0059_8E9B);
    }

    #[test]
    fn r611dm_4f7000_passes_32() {
        assert_eq!(f32::from_bits(R611DM_SCALE_32_BITS), 0.03125);
        let mut seen = (0u32, 0u32);
        let r = r611dm_4f7000(0x0066_1D98, |a, n| {
            seen = (a, n);
            0x5566
        });
        assert_eq!(seen, (0x0066_1D98, 32));
        assert_eq!(r, 0x5566);
    }

    #[test]
    fn r611dm_4f7020_passes_64() {
        assert_eq!(f32::from_bits(R611DM_SCALE_64_BITS), 0.015625);
        let mut seen = (0u32, 0u32);
        let r = r611dm_4f7020(0x0066_1D98, |a, n| {
            seen = (a, n);
            0x7788
        });
        assert_eq!(seen, (0x0066_1D98, 64));
        assert_eq!(r, 0x7788);
    }

    #[test]
    fn r611dm_5014c0_passes_48_to_zero_fill() {
        assert_eq!(R611DM_547C8C_HEAD[..4], [0x53, 0x31, 0xDB, 0xE8]);
        let mut seen = (0u32, 0u32);
        let r = r611dm_5014c0(0x0066_1D98, |p, n| {
            seen = (p, n);
            0x10
        });
        assert_eq!(seen, (0x0066_1D98, 0x30));
        assert_eq!(r, 0x10);
    }

    #[test]
    fn r611dm_51cc50_stores_critical_section_and_sets_flag() {
        assert_eq!(R611DM_855464[0], 1);
        assert_eq!(R611DM_855464[5], 0);
        let mut slot = R611DM_855450[0];
        let mut flag = R611DM_855464[0];
        let p = r611dm_51cc50(|| 0x00B4_0D00, &mut slot, &mut flag);
        assert_eq!((p, slot, flag), (0x00B4_0D00, 0x00B4_0D00, 1));
    }

    #[test]
    fn r611dm_54d4e7_calls_rtlunwind_with_handler_ip() {
        assert_eq!(R611DM_58E8A2_THUNK, [0xFF, 0x25, 0x0C, 0xF6, 0x58, 0x00]);
        assert_eq!(R611DM_IAT_58F60C[0], 0x761A_0860);
        let mut seen = [0u32; 4];
        r611dm_54d4e7(0x0066_1D98, |a, b, c, d| seen = [a, b, c, d]);
        assert_eq!(seen, [0x0066_1D98, 0x0054_D4FC, 0, 0]);
    }

    #[test]
    fn r611dm_4668c0_zero_fills_2112_bytes_and_marks_ff() {
        let mut seen = (0u32, 0u32);
        let mut flag = R611DM_6833C8[0];
        r611dm_4668c0(|p, n| seen = (p, n), &mut flag);
        assert_eq!(seen, (0x0068_2B84, 0x840));
        assert_eq!(flag, 0xFF);
        assert_eq!(R611DM_682B84_PAIRFINAL_NONZERO, 40);
    }

    #[test]
    fn r611dm_4e8e00_sets_flag_when_49ea40_nonzero() {
        assert_eq!(R611DM_821554, [0; 7]);
        let mut flag = R611DM_821554[0];
        let mut arg = 0u32;
        let r = r611dm_4e8e00(
            |a| {
                arg = a;
                0
            },
            &mut flag,
        );
        assert_eq!((r, arg, flag), (0, 1, 0));
        let r = r611dm_4e8e00(
            |a| {
                assert_eq!(a, 1);
                7
            },
            &mut flag,
        );
        assert_eq!((r, flag), (7, 1));
    }

    #[test]
    fn r611dm_505800_fills_eight_bytes_with_one() {
        assert_eq!(R611DM_5BE938_DUMP, [1, 0, 1, 0, 1, 0, 1, 0]);
        let mut buf = R611DM_5BE938_DUMP;
        r611dm_505800(&mut buf);
        assert_eq!(buf, [1u8; 8]);
        assert_eq!(R611DM_546C10_HEAD[..4], [0x51, 0x89, 0xD9, 0x50]);
        assert_eq!(R611DM_546C10_HEAD[6..9], [0xC1, 0xE2, 0x08]);
    }

    #[test]
    fn r611dm_565d80_xor_eflags_id_toggle() {
        assert_eq!(R611DM_EFLAGS_ID_BIT, 0x0020_0000);
        let before = 0x0000_0246 & !R611DM_EFLAGS_ID_BIT;
        assert_eq!(
            r611dm_565d80(before, before ^ R611DM_EFLAGS_ID_BIT),
            0x0020_0000
        );
        assert_eq!(r611dm_565d80(before, before), 0);
    }

    #[test]
    fn r611dm_41fdd0_calls_41fd40_then_returns_a1() {
        assert_eq!(R611DM_7C3C18, [0; 7]);
        assert_eq!(R611DM_5AEBF8, [1; 7]);
        let mut seen = 0u32;
        let r = r611dm_41fdd0(0x1111_2222, 0x3333_4444, |a2| seen = a2);
        assert_eq!((seen, r), (0x3333_4444, 0x1111_2222));
    }

    #[test]
    fn r611dm_496780_stores_edx_at_74_returns_1() {
        assert_eq!(R611DM_RACER0_74[0], 0x39A1_72AD);
        let mut field = R611DM_RACER0_74[0];
        let r = r611dm_496780(0x0066_1D98, 0xCAFE_F00D, &mut field);
        assert_eq!((field, r), (0xCAFE_F00D, 1));
    }

    #[test]
    fn r611dm_4c6360_forwards_eax_edx_ecx_to_5069c0() {
        let mut seen = (0u32, 0u32, 0u32);
        let r = r611dm_4c6360(0x1000, 0x2000, 0x3000, |eax, edx, ecx| {
            seen = (eax, edx, ecx);
            0x99
        });
        assert_eq!(seen, (0x2000, 0x100A, 0x3000));
        assert_eq!(r, 0x99);
    }

    #[test]
    fn r611dm_4e6b50_zero_fills_11520_bytes_clears_flag() {
        let mut seen = (0u32, 0u32);
        let mut flag = 0xDEAD_BEEF;
        r611dm_4e6b50(|p, n| seen = (p, n), &mut flag);
        assert_eq!(seen, (0x0081_B00C, 0x2D00));
        assert_eq!(flag, 0);
        assert_eq!(R611DM_81DD0C, [0; 7]);
    }

    #[test]
    fn r611dm_504b70_resolves_setappcompatdata_and_calls_12_0() {
        assert_eq!(R611DM_STR_59A7D8, b"DDRAW.DLL");
        assert_eq!(R611DM_STR_59A7E4, b"SetAppCompatData");
        assert_eq!(R611DM_58E6FE_THUNK, [0xFF, 0x25, 0x98, 0xF5, 0x58, 0x00]);
        let mut seen = (0u32, 0u32);
        let r = r611dm_504b70(|lib, name| {
            seen = (lib, name);
            Some(
                (|a, b| {
                    assert_eq!((a, b), (12, 0));
                    0x5A
                }) as fn(u32, u32) -> i32,
            )
        });
        assert_eq!(seen, (0x0059_A7D8, 0x0059_A7E4));
        assert_eq!(r, Some(0x5A));
        assert_eq!(r611dm_504b70(|_, _| None), None);
    }

    #[test]
    fn r611dm_556e70_shuffles_registers_to_54a150() {
        let mut seen = [0u32; 6];
        let r = r611dm_556e70(0xA1, 0xA2, 0xA3, 0xA4, 0xA5, |a, b, c, d, e, f| {
            seen = [a, b, c, d, e, f];
            0x0BAD
        });
        assert_eq!(seen, [0xA2, 0xA3, 0xA4, 0xA5, 0xA1, 1]);
        assert_eq!(r, 0x0BAD);
    }

    #[test]
    fn r611dm_568140_writes_callback_and_fields() {
        assert_eq!(R611DM_56815E_HEAD[..4], [0x55, 0x8B, 0xEC, 0x50]);
        let mut log: Vec<(u32, u32)> = Vec::new();
        let r = r611dm_568140(
            0x1000,
            0xAAAA,
            0x2000,
            |addr, val| log.push((addr, val)),
            0xDEAD_BEEF,
        );
        assert_eq!(
            log,
            vec![(0x1008, 0xAAAA), (0x100C, 0x2000), (0x2000, 0x0056_815E)]
        );
        assert_eq!(r, 0xDEAD_BEEF);
    }

    #[test]
    fn r611dm_580600_runs_zero_flag_transition() {
        assert_eq!(R611DM_5C8E78, [1; 7]);
        assert_eq!(R611DM_9E7064, [0x0058_04A0; 7]);
        use std::cell::{Cell, RefCell};
        let flag_cell = Cell::new(R611DM_5C8E78[0]);
        let events = RefCell::new(Vec::<u32>::new());
        {
            let mut flag = flag_cell.get();
            let r = r611dm_580600(
                1,
                0x2222,
                0x3333,
                &mut flag,
                |id, arg| {
                    events.borrow_mut().push(0x1000_0000 | id);
                    assert_eq!(arg, 0);
                    1
                },
                |f| {
                    assert_eq!(f, 0x0058_04A0);
                    events.borrow_mut().push(0x2000_0000);
                },
                |a3, a2| events.borrow_mut().push(0x3000_0000 | (a3 ^ a2)),
                || events.borrow_mut().push(0x4000_0000),
            );
            assert_eq!(r, 0);
            assert_eq!(flag, 0);
            flag_cell.set(flag);
        }
        assert_eq!(
            *events.borrow(),
            vec![
                0x1000_0025,
                0x2000_0000,
                0x3000_0000 | (0x3333 ^ 0x2222),
                0x4000_0000
            ]
        );
        assert_eq!(flag_cell.get(), 0);

        // a1 == 0 skips sub_54F100 but still clears the flag.
        let mut flag = 1u8;
        let calls = Cell::new(0u32);
        let r = r611dm_580600(
            0,
            0,
            0,
            &mut flag,
            |_, _| 0,
            |_| calls.set(calls.get() + 100),
            |_, _| calls.set(calls.get() + 1),
            || calls.set(calls.get() + 10),
        );
        assert_eq!((r, flag, calls.get()), (0, 0, 1));

        // flag == 0: the `je 0x580771` epilogue returns 0 without calling anything.
        let mut flag = 0u8;
        let r = r611dm_580600(
            1,
            1,
            1,
            &mut flag,
            |_, _| panic!("unexpected"),
            |_| panic!("unexpected"),
            |_, _| panic!("unexpected"),
            || panic!("unexpected"),
        );
        assert_eq!((r, flag), (0, 0));
    }

    #[test]
    fn r611dm_586458_copies_dumped_floats() {
        let bits = [
            R611DM_RACER0_A4[0],
            R611DM_RACER0_A8[0],
            R611DM_RACER0_AC[0],
        ];
        assert_eq!(bits, [0xBF16_1377, 0x34C8_0000, 0xBF4F_5E14]);
        let src = bits.map(f32::from_bits);
        let mut dst = [0.0_f32; 4];
        let n = r611dm_586458(&src, &mut dst, 3);
        assert_eq!(n, 3);
        assert_eq!(&dst[..3], &src[..]);
        assert_eq!(dst[3].to_bits(), 0);
        assert_eq!(r611dm_586458(&src, &mut dst, 0), 0);
        assert_eq!(r611dm_586458(&src, &mut dst, -5), 0);
    }

    #[test]
    fn r611dm_452940_sets_flag_and_67618c() {
        assert_eq!(R611DM_676170, [0; 7]);
        assert_eq!(R611DM_67618C, [0; 7]);
        assert_eq!(R611DM_676188, [0; 7]);
        let mut flag = R611DM_676170[0];
        let mut slot = R611DM_67618C[0];
        let r = r611dm_452940(0x1234_5678, &mut flag, &mut slot);
        assert_eq!((r, flag, slot), (0x1234_5678, 1, 0x1234_5678));
    }

    #[test]
    fn r611dm_452960_sets_flag_and_676188() {
        assert_eq!(R611DM_676170, [0; 7]);
        assert_eq!(R611DM_676188, [0; 7]);
        let mut flag = R611DM_676170[0];
        let mut slot = R611DM_676188[0];
        let r = r611dm_452960(0x8765_4321, &mut flag, &mut slot);
        assert_eq!((r, flag, slot), (0x8765_4321, 1, 0x8765_4321));
    }

    #[test]
    fn r611dm_453580_sign_extends_table_word_and_calls_530080() {
        assert_eq!(R611DM_TABLE_5B0786_WORDS[0], 0x0067);
        assert_eq!(R611DM_TABLE_5B0786_WORDS[1], 0x0202);
        assert_eq!(R611DM_TABLE_RAW_INDEX0, 0x0202_0067);
        let mut seen = (0i32, 0u32);
        let r = r611dm_453580(
            0,
            0x0066_1D98,
            |addr| {
                assert_eq!(addr, 0x005B_0786);
                R611DM_TABLE_RAW_INDEX0
            },
            |v, this| {
                seen = (v, this);
                0x77
            },
        );
        assert_eq!(seen, (0x0202, 0x0066_1D98));
        assert_eq!(r, 0x77);
        assert_eq!(R611DM_TABLE_RAW_INDEX12, 0x9678_0000);
        let mut neg = 0i32;
        let r2 = r611dm_453580(
            12,
            0,
            |addr| {
                assert_eq!(addr, 0x005B_0786 + 24);
                R611DM_TABLE_RAW_INDEX12
            },
            |v, _| {
                neg = v;
                0
            },
        );
        assert_eq!((neg, r2), (-27016, 0));
    }

    #[test]
    fn r611dm_45e560_allocates_and_stores_edx() {
        assert_eq!(R611DM_6816E8, [0; 7]);
        let mut seen = (0u32, 0u32);
        let mut slot = 0x1111_1111;
        let r = r611dm_45e560(
            0x40,
            |a, b| {
                seen = (a, b);
                (0x00A5_0000, 0x24)
            },
            &mut slot,
        );
        assert_eq!(seen, (0x40, 0));
        assert_eq!((r, slot), (0x00A5_0000, 0x24));
    }

    #[test]
    fn r611dm_463cc0_pre_calls_526630_then_fills_120_zero() {
        use std::cell::RefCell;
        let events = RefCell::new(Vec::<u32>::new());
        r611dm_463cc0(
            || events.borrow_mut().push(1),
            |dst, value, count| {
                assert_eq!((dst, value, count), (0x0068_210C, 0, 0x78));
                events.borrow_mut().push(2);
            },
        );
        assert_eq!(*events.borrow(), vec![1, 2]);
    }
}
