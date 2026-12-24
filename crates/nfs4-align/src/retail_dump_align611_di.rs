//! Round 611 Batch DI -- dump-numeric alignment of 28 tiny functions (11-15 B).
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
//! | 0x0054B5E4 | `sub_54B5E4` | `mov [0x9E7F94],0`; dump before: 1 in 7/7 |
//! | 0x004BFCA0 | `sub_4BFCA0` | `xor eax,eax; call 0x552BD0` (result arg = 0) |
//! | 0x004C27B0 | `sub_4C27B0` | `cmp dword [0x7C3C18],0`; dump value 0 in 7/7 |
//! | 0x00545C40 | `sub_545C40` | stdcall wrapper -> `sub_545B30(a1)` |
//! | 0x00546BA0 | `sub_546BA0` | `call [0x58F570]` = `GetLastError` |
//! | 0x00460940 | `sub_460940` | `mov eax,[0x681712]; sar eax,16`; dump 0 in 7/7 |
//! | 0x004917A0 | `sub_4917A0` | `xor ah,ah; mov [0x729454],ah`; dump byte 0 in 7/7 |
//! | 0x0049AD20 | `sub_49AD20` | `[0x72B3EC] -> +4`; dump chain field 0 in 7/7 |
//! | 0x005060C0 | `sub_5060C0` | `mov eax,[0x8288C2]; sar eax,16`; dump 0 in 7/7 |
//! | 0x00518B30 | `sub_518B30` | spills EAX to its stack frame; EAX preserved |
//! | 0x00518B40 | `sub_518B40` | byte-identical to `sub_518B30` |
//! | 0x00566A7C | `sub_566A7C` | `rep`-free `lodsb/stosb` NUL-terminated copy |
//! | 0x0056F8B0 | `sub_56F8B0` | register shuffle then `call 0x56F7C0` |
//! | 0x005455F0 | `sub_5455F0` | `[0x9E6C4C + (eax&15)*4] + 0x30`; table dump below |
//! | 0x00556E90 | `sub_556E90` | `call 0x54A2E0(a1, dx, ebx, 0, 2)` |
//! | 0x00566970 | `sub_566970` | `CreateDirectoryA(a1, 0)` via IAT 0x58F4C4 |
//! | 0x004194E0 | `sub_4194E0` | `mov [0x5CCA3C],0`; dump before: 0 in 7/7 |
//! | 0x00439D50 | `sub_439D50` | unwind-leave 0x43DB80, then `call 0x439D20` |
//! | 0x00460D20 | `sub_460D20` | unwind-leave 0x4056D0, then `call 0x460CA0` |
//! | 0x0046C930 | `sub_46C930` | `mov eax,0x853A90; call 0x51A360` |
//! | 0x0046CF40 | `sub_46CF40` | `call 0x54DA50`, then `call 0x46C820` |
//! | 0x00483200 | `sub_483200` | `mov [0x726EA8],0xFF`; dump before: 255 in 7/7 |
//! | 0x0049EA20 | `sub_49EA20` | `mov [0x72B5D4],0`; dump before: 0 in 7/7 |
//! | 0x0049EA30 | `sub_49EA30` | `mov [0x72B5D4],1`; dump before: 0 in 7/7 |
//! | 0x004A9FE0 | `sub_4A9FE0` | `mov [0x7419E4],1`; dump before: 2 in 7/7 |
//! | 0x004AA000 | `sub_4AA000` | `mov [0x7419E4],3`; dump before: 2 in 7/7 |
//! | 0x00508B80 | `sub_508B80` | `[0x828F58]=[0x853B5C]`, return it; 7-dump values below |
//! | 0x00508C20 | `sub_508C20` | `call 0x4D1910(this)`, then `call 0x4F0080` |

#![allow(dead_code)]

/// Dump order used by every `R611DI_*` per-dump array.
pub const R611DI_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

/// Entry EA of each of the 28 tiny bodies, in table order.
pub const R611DI_EAS: [u32; 28] = [
    0x0054B5E4, 0x004BFCA0, 0x004C27B0, 0x00545C40, 0x00546BA0, 0x00460940, 0x004917A0, 0x0049AD20,
    0x005060C0, 0x00518B30, 0x00518B40, 0x00566A7C, 0x0056F8B0, 0x005455F0, 0x00556E90, 0x00566970,
    0x004194E0, 0x00439D50, 0x00460D20, 0x0046C930, 0x0046CF40, 0x00483200, 0x0049EA20, 0x0049EA30,
    0x004A9FE0, 0x004AA000, 0x00508B80, 0x00508C20,
];

/// Byte length of each body (from the ledger target list).
pub const R611DI_SIZES: [usize; 28] = [
    11, 12, 12, 12, 12, 13, 13, 13, 13, 13, 13, 13, 13, 14, 14, 14, 15, 15, 15, 15, 15, 15, 15, 15,
    15, 15, 15, 15,
];

/// SHA-256 of the dumped bytes at each EA; identical in all 7 dumps.
pub const R611DI_CODE_SHA256: [&str; 28] = [
    "b096282c3bcfbbc9c52aff1a123b74fdbe9059f0491ba7d4703d1f1e195e283c",
    "4f396605bc23a35d1ff6f36fa326fcd764b0188ac987cb9f5bdde1ba19db6716",
    "e1989d5e5c4fa8ee78c1f53c8737c648278e6bea34b12f263262e82db06f00d7",
    "67387f3adae1f3653b76171ae62fed4862eb6bb4014d0501ee65fe46f68c5739",
    "4d53e2ab97107d7546a72dec2e5979291a054fb1159257a086e8d2af58596fda",
    "dc47f165c937f5cf45538a65a4843498bf97eae72485f143f1443f3d24aef97e",
    "4070324f5e848f7bc0c4d089ab4793978cc08bbb39fce3291c1f87bc655d8ea3",
    "fe343d6e3ef4431bb4400bbfc04d7c41efbcf2b22306b7f641135feac59a7cf0",
    "ced98640063f2dbd2a9a83da20d06e04bacfda8a9acf516bee01984a0ab30041",
    "5d3cacb72e531e932857736ebdf8800b1a8a3a1782c40e2f742f1c4b7a8369c4",
    "5d3cacb72e531e932857736ebdf8800b1a8a3a1782c40e2f742f1c4b7a8369c4",
    "ea84a3ce61d7d782a7352258ee7021d37f05fd767b05a41524b80ecfd18894fe",
    "1dfb066e1469b96f27053efbb2d0f35ba9cdfb14e7c0e76d5a9463a652dee581",
    "f25e0beea6247a6f0eac18acaea2389902843aff4b729428e6ce54eaed78a135",
    "dd52dc6f3811d77181c20d7bf569c5cddb318bddae2840c134066084fb9ca454",
    "9a5850037844baf12c60050dd72d02f6b796168253f3225c71d9d0694942a414",
    "d9dd0e9c05901a67719867f799210e48384a9b63d1ae136a2406fd71aa393bb2",
    "e0ff12a2581e0687b0f961d1ad4d3f82b8eed03cf86367a4ce6b858b4d0b3eed",
    "721b8a3d40d266b6c8933c5aeaae0a4efc738c3541876b9b4453244dc8b8465a",
    "1967673d994f3d3640cf6ce1300cb518ac968a5e80b375a55ac82283115945e2",
    "48b872d88d776ac80338ed91ca6fe32895aa4e70c4ce7079299a59eb6837b83d",
    "e062c7cbead6e8dbc761db3255af64eeb4ef088a8a64c0101f7a85b74ae5de7b",
    "b2029a8a0302776fd71aff97dd5011051d6772d50cc5ba2b32c849119f5eaae3",
    "bed06e666fd87704611223c9a066cff87b16fd96c682fdf5222ef5068ccb04f4",
    "95f376d7c474905e4e367e287b66672f71640c0deaf0b8e0fd16b5d4ea10def5",
    "f76c5755ee338b00baac6568b0b431013931343b38eeebbe98f6d6fe92bfa996",
    "9b570195e5edb30783ad7b86c4739e505283cf5041dd2ab5b830499b934be680",
    "fd74ae5f46669cc0464dcd101fe38373d6bb3654b812a8b01727637725bdbff7",
];

/// The dumped code bytes at each EA (pairfinal; identical 7/7).
pub const R611DI_CODE: [&[u8]; 28] = [
    &[
        0x52, 0x31, 0xD2, 0x89, 0x15, 0x94, 0x7F, 0x9E, 0x00, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x31, 0xC0, 0xE8, 0x26, 0x2F, 0x09, 0x00, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0x3D, 0x18, 0x3C, 0x7C, 0x00, 0x00, 0x5D, 0xC3,
    ],
    &[
        0x8B, 0x44, 0x24, 0x04, 0xE8, 0xE7, 0xFE, 0xFF, 0xFF, 0xC2, 0x04, 0x00,
    ],
    &[
        0x51, 0x52, 0x2E, 0xFF, 0x15, 0x70, 0xF5, 0x58, 0x00, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0xA1, 0x12, 0x17, 0x68, 0x00, 0xC1, 0xF8, 0x10, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x30, 0xE4, 0x88, 0x25, 0x54, 0x94, 0x72, 0x00, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0xA1, 0xEC, 0xB3, 0x72, 0x00, 0x8B, 0x40, 0x04, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0xA1, 0xC2, 0x88, 0x82, 0x00, 0xC1, 0xF8, 0x10, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x50, 0x31, 0xC0, 0xAC, 0xAA, 0x84, 0xC0, 0x75, 0xFA, 0x4E, 0x4F, 0x58, 0xC3,
    ],
    &[
        0x51, 0x89, 0xD9, 0x89, 0xD3, 0x31, 0xD2, 0xE8, 0x04, 0xFF, 0xFF, 0xFF, 0xC3,
    ],
    &[
        0x83, 0xE0, 0x0F, 0x8B, 0x04, 0x85, 0x4C, 0x6C, 0x9E, 0x00, 0x8B, 0x40, 0x30, 0xC3,
    ],
    &[
        0x51, 0x89, 0xD9, 0x6A, 0x02, 0x31, 0xDB, 0xE8, 0x44, 0x34, 0xFF, 0xFF, 0x59, 0xC3,
    ],
    &[
        0x51, 0x52, 0x6A, 0x00, 0x50, 0xFF, 0x15, 0xC4, 0xF4, 0x58, 0x00, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x31, 0xD2, 0x89, 0x15, 0x3C, 0xCA, 0x5C, 0x00, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0xE8, 0x28, 0x3E, 0x00, 0x00, 0xE8, 0xC3, 0xFF, 0xFF, 0xFF, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0xE8, 0xA8, 0x49, 0xFA, 0xFF, 0xE8, 0x73, 0xFF, 0xFF, 0xFF, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0xB8, 0x90, 0x3A, 0x85, 0x00, 0xE8, 0x23, 0xDA, 0x0A, 0x00, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0xE8, 0x08, 0x0B, 0x0E, 0x00, 0xE8, 0xD3, 0xF8, 0xFF, 0xFF, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0xC7, 0x05, 0xA8, 0x6E, 0x72, 0x00, 0xFF, 0x00, 0x00, 0x00, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x31, 0xD2, 0x89, 0x15, 0xD4, 0xB5, 0x72, 0x00, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0xC7, 0x05, 0xD4, 0xB5, 0x72, 0x00, 0x01, 0x00, 0x00, 0x00, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0xC7, 0x05, 0xE4, 0x19, 0x74, 0x00, 0x01, 0x00, 0x00, 0x00, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0xC7, 0x05, 0xE4, 0x19, 0x74, 0x00, 0x03, 0x00, 0x00, 0x00, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0xA1, 0x5C, 0x3B, 0x85, 0x00, 0xA3, 0x58, 0x8F, 0x82, 0x00, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0xE8, 0xE8, 0x8C, 0xFC, 0xFF, 0xE8, 0x53, 0x74, 0xFE, 0xFF, 0x5D, 0xC3,
    ],
];

/// Offset of each `call rel32` (opcode E8) inside the body; empty if none.
pub const R611DI_CALL_OFFSETS: [&[usize]; 28] = [
    &[],
    &[5],
    &[],
    &[4],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[7],
    &[],
    &[7],
    &[],
    &[],
    &[3, 8],
    &[3, 8],
    &[8],
    &[3, 8],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[3, 8],
];

/// Decoded direct call targets of each body, in instruction order.
pub const R611DI_CALL_TARGETS: [&[u32]; 28] = [
    &[],
    &[0x00552BD0],
    &[],
    &[0x00545B30],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[0x0056F7C0],
    &[],
    &[0x0054A2E0],
    &[],
    &[],
    &[0x0043DB80, 0x00439D20],
    &[0x004056D0, 0x00460CA0],
    &[0x0051A360],
    &[0x0054DA50, 0x0046C820],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[0x004D1910, 0x004F0080],
];

// ---------------------------------------------------------------------------
// Dump-observed globals, seven values in R611DI_DUMPS order.
// ---------------------------------------------------------------------------

/// dword_9E7F94 before `sub_54B5E4` writes 0.
pub const R611DI_9E7F94: [u32; 7] = [1, 1, 1, 1, 1, 1, 1];
/// dword_7C3C18 compared with 0 by `sub_4C27B0`.
pub const R611DI_7C3C18: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
/// dword_681712 read and arithmetically shifted right 16 by `sub_460940`.
pub const R611DI_681712: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
/// dword_681710 (the containing dword; its high word is 0 in 7/7).
pub const R611DI_681710: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
/// byte_729454 before `sub_4917A0` stores 0.
pub const R611DI_729454: [u8; 7] = [0, 0, 0, 0, 0, 0, 0];
/// dword_8288C2 read and arithmetically shifted right 16 by `sub_5060C0`.
pub const R611DI_8288C2: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
/// dword_8288C0 (the containing dword; its high word is 0 in 7/7).
pub const R611DI_8288C0: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
/// dword_5CCA3C before `sub_4194E0` writes 0.
pub const R611DI_5CCA3C: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
/// dword_726EA8 before `sub_483200` writes 0xFF.
pub const R611DI_726EA8: [u32; 7] = [255, 255, 255, 255, 255, 255, 255];
/// dword_72B5D4 before `sub_49EA20` (0) / `sub_49EA30` (1).
pub const R611DI_72B5D4: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
/// dword_7419E4 before `sub_4A9FE0` (1) / `sub_4AA000` (3).
pub const R611DI_7419E4: [u32; 7] = [2, 2, 2, 2, 2, 2, 2];
/// dword_853B5C read by `sub_508B80`.
pub const R611DI_853B5C: [u32; 7] = [0x22F, 0x1D2, 0x1D4, 0x29D, 0x2A2, 0, 0x1D6];
/// dword_828F58 before `sub_508B80` stores `R611DI_853B5C[i]`.
pub const R611DI_828F58: [u32; 7] = [0x22E, 0x1D1, 0x1D3, 0x29C, 0x2A1, 0, 0x1D6];

/// IAT slot 0x58F570 (`GetLastError` import) as a runtime pointer per dump.
pub const R611DI_IAT_58F570: [u32; 7] = [
    0x7619_E2B0,
    0x7619_E2B0,
    0x7619_E2B0,
    0x7619_E2B0,
    0x7619_E2B0,
    0x7672_E2B0,
    0x7672_E2B0,
];
/// IAT slot 0x58F4C4 (`CreateDirectoryA` import) as a runtime pointer per dump.
pub const R611DI_IAT_58F4C4: [u32; 7] = [
    0x761A_3370,
    0x761A_3370,
    0x761A_3370,
    0x761A_3370,
    0x761A_3370,
    0x7673_3370,
    0x7673_3370,
];

/// `[0x72B3EC]` pointer per dump, used by `sub_49AD20` as base of the +4 read.
pub const R611DI_72B3EC: [u32; 7] = [
    0x052F_C0C4,
    0x0296_C0C4,
    0x02A1_C0C4,
    0x0298_C0C4,
    0x0296_C0C4,
    0x0296_C0C4,
    0x028E_C0C4,
];
/// Dumped dword at `[0x72B3EC] + 4` in each dump (the value returned).
pub const R611DI_72B3EC_FIELD4: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];

/// `0x9E6C4C[0]` and `0x9E6C4C[1]` are the same pointer in every dump.
pub const R611DI_9E6C4C_IDX0: [u32; 7] = [
    0x052E_0040,
    0x0295_0040,
    0x02A0_0040,
    0x0297_0040,
    0x0295_0040,
    0x0295_0040,
    0x028D_0040,
];
pub const R611DI_9E6C4C_IDX1: [u32; 7] = R611DI_9E6C4C_IDX0;
/// `[0x9E6C4C[0]] + 0x30` and `[0x9E6C4C[1]] + 0x30` in each dump.
pub const R611DI_9E6C4C_IDX0_30: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R611DI_9E6C4C_IDX1_30: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
/// `0x9E6C4C[2..16]` are zero in all seven dumps (14 entries per dump).
pub const R611DI_9E6C4C_TAIL_ZERO: [[u32; 14]; 7] = [[0; 14]; 7];

/// `0x853A90` object dwords 4,5,6,7 (the ones `sub_51A360` reads), per dump.
pub const R611DI_853A90_D4: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R611DI_853A90_D5: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R611DI_853A90_D6: [u32; 7] = [0xF00, 0xF00, 0xF00, 0xF00, 0xF00, 0x280, 0xF00];
pub const R611DI_853A90_D7: [u32; 7] = [0x870, 0x870, 0x870, 0x870, 0x870, 0x1E0, 0x870];

/// `_wcpp_1_unwind_leave__28` @ 0x0043DB80: push ebp; mov ebp,esp; pop ebp; ret.
pub const R611DI_43DB80_BYTES: [u8; 5] = [0x55, 0x89, 0xE5, 0x5D, 0xC3];
/// `_wcpp_1_unwind_leave__2` @ 0x004056D0: push ebp; mov ebp,esp; pop ebp; ret.
pub const R611DI_4056D0_BYTES: [u8; 5] = [0x55, 0x89, 0xE5, 0x5D, 0xC3];

/// Decode a direct `call rel32` at `offset` in a dumped body.
pub fn r611di_call_target(code: &[u8], ea: u32, offset: usize) -> u32 {
    assert_eq!(code[offset], 0xE8);
    let rel = i32::from_le_bytes([
        code[offset + 1],
        code[offset + 2],
        code[offset + 3],
        code[offset + 4],
    ]);
    ea.wrapping_add(offset as u32 + 5).wrapping_add(rel as u32)
}

// ===========================================================================
// Function bodies
// ===========================================================================

/// `sub_54B5E4` @ 0x0054B5E4: stores 0 into dword_9E7F94 (EDX saved/restored, EAX untouched).
pub fn r611di_54b5e4(dword_9e7f94: &mut u32) {
    *dword_9e7f94 = 0;
}

/// `sub_4BFCA0` @ 0x004BFCA0: zeroes EAX then calls sub_552BD0 with result = 0.
pub fn r611di_4bfca0(callee: impl FnOnce(u32) -> i32) -> i32 {
    callee(0)
}

/// `sub_4C27B0` @ 0x004C27B0: compares dword_7C3C18 with 0 (flags only).
pub fn r611di_4c27b0(dword_7c3c18: u32) -> bool {
    dword_7c3c18 == 0
}

/// `sub_545C40` @ 0x00545C40: stdcall wrapper calling sub_545B30(arg) with EAX=arg.
pub fn r611di_545c40(arg: u32, callee: impl FnOnce(u32) -> i32) -> i32 {
    callee(arg)
}

/// `sub_546BA0` @ 0x00546BA0: calls `GetLastError` through IAT 0x58F570.
pub fn r611di_546ba0(get_last_error: impl FnOnce() -> u32) -> u32 {
    get_last_error()
}

/// `sub_460940` @ 0x00460940: returns arithmetic `[0x681712] >> 16`.
pub fn r611di_460940(dword_681712: u32) -> i32 {
    (dword_681712 as i32) >> 16
}

/// `sub_4917A0` @ 0x004917A0: clears AH of EAX and stores 0 to byte_729454.
pub fn r611di_4917a0(eax: u32, byte_729454: &mut u8) -> u32 {
    *byte_729454 = 0;
    eax & 0xFFFF_00FF
}

/// `sub_49AD20` @ 0x0049AD20: returns dword at `[0x72B3EC] + 4`.
pub fn r611di_49ad20(ptr_72b3ec: u32, read: impl FnOnce(u32) -> u32) -> u32 {
    read(ptr_72b3ec.wrapping_add(4))
}

/// `sub_5060C0` @ 0x005060C0: returns arithmetic `[0x8288C2] >> 16`.
pub fn r611di_5060c0(dword_8288c2: u32) -> i32 {
    (dword_8288c2 as i32) >> 16
}

/// `sub_518B30` @ 0x00518B30: spills EAX to its own stack frame; EAX unchanged.
pub fn r611di_518b30(eax: u32) -> u32 {
    eax
}

/// `sub_518B40` @ 0x00518B40: byte-identical body to sub_518B30.
pub fn r611di_518b40(eax: u32) -> u32 {
    eax
}

/// `sub_566A7C` @ 0x00566A7C: copies from ESI to EDI through the NUL byte,
/// then decrements both pointers back to that NUL.  EAX is saved/restored.
/// Returns `(original_eax, bytes_copied_including_nul)`.
pub fn r611di_566a7c(eax: u32, src: &[u8], dst: &mut [u8]) -> (u32, usize) {
    let n = src
        .iter()
        .position(|&b| b == 0)
        .expect("NUL-terminated source")
        + 1;
    assert!(dst.len() >= n, "destination too small");
    dst[..n].copy_from_slice(&src[..n]);
    (eax, n)
}

/// `sub_56F8B0` @ 0x0056F8B0: ECX<-EBX, EBX<-EDX, EDX<-0, then call sub_56F7C0
/// with EAX=a1 and stack slot=a2 (the pushed original ECX).
pub fn r611di_56f8b0(a1: u32, a2: u32, callee: impl FnOnce(u32, u32) -> i32) -> i32 {
    callee(a1, a2)
}

/// `sub_5455F0` @ 0x005455F0: returns `[0x9E6C4C[eax & 0xF]] + 0x30`.
pub fn r611di_5455f0(index: u32, read: impl Fn(u32) -> u32) -> u32 {
    let ptr = read(0x009E_6C4C + (index & 0xF) * 4);
    read(ptr.wrapping_add(0x30))
}

/// `sub_556E90` @ 0x00556E90: calls sub_54A2E0(a1=EAX, a2=DX, a3=EBX, a4=0, a5=2).
pub fn r611di_556e90(
    a1: u32,
    a2: i16,
    a3: u32,
    callee: impl FnOnce(u32, i16, u32, u32, u32) -> i32,
) -> i32 {
    callee(a1, a2, a3, 0, 2)
}

/// `sub_566970` @ 0x00566970: calls CreateDirectoryA(path, nullptr) via IAT 0x58F4C4.
pub fn r611di_566970(path: u32, create_directory: impl FnOnce(u32, u32) -> i32) -> i32 {
    create_directory(path, 0)
}

/// `sub_4194E0` @ 0x004194E0: stores 0 into dword_5CCA3C (EDX saved/restored).
pub fn r611di_4194e0(dword_5cca3c: &mut u32) {
    *dword_5cca3c = 0;
}

/// `sub_439D50` @ 0x00439D50: calls unwind-leave 0x43DB80 then sub_439D20.
pub fn r611di_439d50(unwind_leave: impl FnOnce(), callee: impl FnOnce() -> i32) -> i32 {
    unwind_leave();
    callee()
}

/// `sub_460D20` @ 0x00460D20: calls unwind-leave 0x4056D0 then sub_460CA0.
pub fn r611di_460d20(unwind_leave: impl FnOnce(), callee: impl FnOnce() -> i32) -> i32 {
    unwind_leave();
    callee()
}

/// `sub_46C930` @ 0x0046C930: sets EAX=0x853A90 then calls sub_51A360.
pub fn r611di_46c930(callee: impl FnOnce(u32) -> i32) -> i32 {
    callee(0x0085_3A90)
}

/// `sub_46CF40` @ 0x0046CF40: calls sub_54DA50, then returns sub_46C820().
pub fn r611di_46cf40(first: impl FnOnce(), second: impl FnOnce() -> u32) -> u32 {
    first();
    second()
}

/// `sub_483200` @ 0x00483200: stores 0xFF into dword_726EA8.
pub fn r611di_483200(dword_726ea8: &mut u32) {
    *dword_726ea8 = 0xFF;
}

/// `sub_49EA20` @ 0x0049EA20: stores 0 into dword_72B5D4.
pub fn r611di_49ea20(dword_72b5d4: &mut u32) {
    *dword_72b5d4 = 0;
}

/// `sub_49EA30` @ 0x0049EA30: stores 1 into dword_72B5D4.
pub fn r611di_49ea30(dword_72b5d4: &mut u32) {
    *dword_72b5d4 = 1;
}

/// `sub_4A9FE0` @ 0x004A9FE0: stores 1 into dword_7419E4.
pub fn r611di_4a9fe0(dword_7419e4: &mut u32) {
    *dword_7419e4 = 1;
}

/// `sub_4AA000` @ 0x004AA000: stores 3 into dword_7419E4.
pub fn r611di_4aa000(dword_7419e4: &mut u32) {
    *dword_7419e4 = 3;
}

/// `sub_508B80` @ 0x00508B80: copies dword_853B5C into dword_828F58 and returns it.
pub fn r611di_508b80(dword_853b5c: u32, dword_828f58: &mut u32) -> u32 {
    *dword_828f58 = dword_853b5c;
    dword_853b5c
}

/// `sub_508C20` @ 0x00508C20: calls sub_4D1910(this), then returns sub_4F0080().
pub fn r611di_508c20(this: u32, first: impl FnOnce(u32), second: impl FnOnce() -> i32) -> i32 {
    first(this);
    second()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r611di_code_bytes_and_call_targets_match_dump() {
        assert_eq!(R611DI_EAS.len(), 28);
        assert_eq!(R611DI_SIZES.len(), 28);
        assert_eq!(R611DI_CODE.len(), 28);
        assert_eq!(R611DI_CALL_OFFSETS.len(), 28);
        assert_eq!(R611DI_CALL_TARGETS.len(), 28);
        assert_eq!(R611DI_DUMPS.len(), 7);
        for i in 0..28 {
            assert_eq!(R611DI_CODE[i].len(), R611DI_SIZES[i], "size idx {i}");
            assert_eq!(
                R611DI_CALL_OFFSETS[i].len(),
                R611DI_CALL_TARGETS[i].len(),
                "call count idx {i}"
            );
            for (j, &off) in R611DI_CALL_OFFSETS[i].iter().enumerate() {
                assert_eq!(
                    R611DI_CALL_TARGETS[i][j],
                    r611di_call_target(R611DI_CODE[i], R611DI_EAS[i], off),
                    "EA {:#x} call at {off}",
                    R611DI_EAS[i]
                );
            }
        }
        // Two bodies are byte-identical, and their hashes agree.
        assert_eq!(R611DI_CODE[9], R611DI_CODE[10]);
        assert_eq!(R611DI_CODE_SHA256[9], R611DI_CODE_SHA256[10]);
        assert_eq!(
            R611DI_CODE_SHA256[0],
            "b096282c3bcfbbc9c52aff1a123b74fdbe9059f0491ba7d4703d1f1e195e283c"
        );
        // The register shuffle in sub_56F8B0 is fixed in the dumped bytes.
        assert_eq!(
            &R611DI_CODE[12][..7],
            &[0x51, 0x89, 0xD9, 0x89, 0xD3, 0x31, 0xD2]
        );
        // Unwind-leave targets are the five-byte no-op prologue/epilogue.
        assert_eq!(R611DI_43DB80_BYTES, [0x55, 0x89, 0xE5, 0x5D, 0xC3]);
        assert_eq!(R611DI_4056D0_BYTES, [0x55, 0x89, 0xE5, 0x5D, 0xC3]);
    }

    #[test]
    fn r611di_54b5e4_zeroes_dumped_9e7f94() {
        assert_eq!(R611DI_9E7F94, [1; 7]);
        let mut slot = R611DI_9E7F94[0];
        r611di_54b5e4(&mut slot);
        assert_eq!(slot, 0);
    }

    #[test]
    fn r611di_4bfca0_calls_552bd0_with_zero_result() {
        assert_eq!(R611DI_CALL_TARGETS[1], &[0x00552BD0]);
        let mut seen = u32::MAX;
        let got = r611di_4bfca0(|arg| {
            seen = arg;
            0x1357_2468
        });
        assert_eq!((seen, got), (0, 0x1357_2468));
    }

    #[test]
    fn r611di_4c27b0_compares_dumped_7c3c18_with_zero() {
        assert_eq!(R611DI_7C3C18, [0; 7]);
        for &v in &R611DI_7C3C18 {
            assert!(r611di_4c27b0(v));
        }
        assert!(!r611di_4c27b0(1));
    }

    #[test]
    fn r611di_545c40_forwards_stdcall_arg_to_545b30() {
        assert_eq!(R611DI_CALL_TARGETS[3], &[0x00545B30]);
        let got = r611di_545c40(0x1234_5678, |arg| {
            assert_eq!(arg, 0x1234_5678);
            0x1357_2468
        });
        assert_eq!(got, 0x1357_2468);
    }

    #[test]
    fn r611di_546ba0_calls_dumped_getlasterror_iat() {
        assert_eq!(
            R611DI_IAT_58F570,
            [
                0x7619_E2B0,
                0x7619_E2B0,
                0x7619_E2B0,
                0x7619_E2B0,
                0x7619_E2B0,
                0x7672_E2B0,
                0x7672_E2B0
            ]
        );
        assert_eq!(r611di_546ba0(|| 0x1234_5678), 0x1234_5678);
    }

    #[test]
    fn r611di_460940_arithmetic_shifts_dumped_681712() {
        assert_eq!(R611DI_681712, [0; 7]);
        assert_eq!(R611DI_681710, [0; 7]);
        for &v in &R611DI_681712 {
            assert_eq!(r611di_460940(v), 0);
        }
        assert_eq!(r611di_460940(0x8001_0000), -0x7FFF);
    }

    #[test]
    fn r611di_4917a0_clears_ah_and_stores_zero_to_dumped_byte() {
        assert_eq!(R611DI_729454, [0; 7]);
        let mut slot = 0xAAu8;
        let got = r611di_4917a0(0x1234_5678, &mut slot);
        assert_eq!((got, slot), (0x1234_0078, 0));
    }

    #[test]
    fn r611di_49ad20_reads_dumped_72b3ec_chain_field4() {
        assert_eq!(R611DI_72B3EC_FIELD4, [0; 7]);
        for i in 0..7 {
            let ptr = R611DI_72B3EC[i];
            let got = r611di_49ad20(ptr, |addr| {
                assert_eq!(addr, ptr + 4);
                R611DI_72B3EC_FIELD4[i]
            });
            assert_eq!(got, 0);
        }
    }

    #[test]
    fn r611di_5060c0_arithmetic_shifts_dumped_8288c2() {
        assert_eq!(R611DI_8288C2, [0; 7]);
        assert_eq!(R611DI_8288C0, [0; 7]);
        for &v in &R611DI_8288C2 {
            assert_eq!(r611di_5060c0(v), 0);
        }
        assert_eq!(r611di_5060c0(0x8001_0000), -0x7FFF);
    }

    #[test]
    fn r611di_518b30_preserves_eax_after_local_spill() {
        assert_eq!(R611DI_CODE[9].len(), 13);
        assert_eq!(r611di_518b30(0x1234_5678), 0x1234_5678);
        assert_eq!(r611di_518b30(0), 0);
    }

    #[test]
    fn r611di_518b40_preserves_eax_after_local_spill() {
        assert_eq!(R611DI_CODE[9], R611DI_CODE[10]);
        assert_eq!(r611di_518b40(0x1234_5678), 0x1234_5678);
        assert_eq!(r611di_518b40(0), 0);
    }

    #[test]
    fn r611di_566a7c_copies_through_nul_and_restores_eax() {
        let mut dst = [0xEEu8; 8];
        let (eax, n) = r611di_566a7c(0x1357_2468, b"abc\0tail", &mut dst);
        assert_eq!((eax, n), (0x1357_2468, 4));
        assert_eq!(&dst[..4], b"abc\0");
        assert_eq!(&dst[4..], &[0xEEu8; 4]);
    }

    #[test]
    fn r611di_56f8b0_shuffles_registers_and_calls_56f7c0() {
        assert_eq!(R611DI_CALL_TARGETS[12], &[0x0056F7C0]);
        let mut seen = (0, 0);
        let got = r611di_56f8b0(0x1111_2222, 0x3333_4444, |a1, a2| {
            seen = (a1, a2);
            0x1357_2468
        });
        assert_eq!(seen, (0x1111_2222, 0x3333_4444));
        assert_eq!(got, 0x1357_2468);
    }

    #[test]
    fn r611di_5455f0_reads_dumped_9e6c4c_table_and_field30() {
        assert_eq!(R611DI_9E6C4C_IDX0, R611DI_9E6C4C_IDX1);
        assert_eq!(R611DI_9E6C4C_IDX0_30, [0; 7]);
        assert_eq!(R611DI_9E6C4C_IDX1_30, [0; 7]);
        for row in &R611DI_9E6C4C_TAIL_ZERO {
            assert!(row.iter().all(|&v| v == 0));
        }
        for i in 0..7 {
            let ptr0 = R611DI_9E6C4C_IDX0[i];
            let ptr1 = R611DI_9E6C4C_IDX1[i];
            let got0 = r611di_5455f0(0x10, |addr| {
                if addr == 0x009E_6C4C {
                    ptr0
                } else {
                    assert_eq!(addr, ptr0 + 0x30);
                    R611DI_9E6C4C_IDX0_30[i]
                }
            });
            let got1 = r611di_5455f0(1, |addr| {
                if addr == 0x009E_6C50 {
                    ptr1
                } else {
                    assert_eq!(addr, ptr1 + 0x30);
                    R611DI_9E6C4C_IDX1_30[i]
                }
            });
            assert_eq!((got0, got1), (0, 0));
        }
    }

    #[test]
    fn r611di_556e90_forwards_args_and_two_to_54a2e0() {
        assert_eq!(R611DI_CALL_TARGETS[14], &[0x0054A2E0]);
        let got = r611di_556e90(0x1111_2222, -123, 0x3333_4444, |a1, a2, a3, a4, a5| {
            assert_eq!((a1, a2, a3, a4, a5), (0x1111_2222, -123, 0x3333_4444, 0, 2));
            0x1357_2468
        });
        assert_eq!(got, 0x1357_2468);
    }

    #[test]
    fn r611di_566970_calls_dumped_createdirectorya_iat() {
        assert_eq!(
            R611DI_IAT_58F4C4,
            [
                0x761A_3370,
                0x761A_3370,
                0x761A_3370,
                0x761A_3370,
                0x761A_3370,
                0x7673_3370,
                0x7673_3370
            ]
        );
        let got = r611di_566970(0x1234_5678, |path, attrs| {
            assert_eq!((path, attrs), (0x1234_5678, 0));
            1
        });
        assert_eq!(got, 1);
    }

    #[test]
    fn r611di_4194e0_zeroes_dumped_5cca3c() {
        assert_eq!(R611DI_5CCA3C, [0; 7]);
        let mut slot = 0xDEAD_BEEF;
        r611di_4194e0(&mut slot);
        assert_eq!(slot, 0);
    }

    #[test]
    fn r611di_439d50_calls_unwind_then_439d20() {
        assert_eq!(R611DI_CALL_TARGETS[17], &[0x0043DB80, 0x00439D20]);
        let order = std::cell::RefCell::new(Vec::new());
        let got = r611di_439d50(
            || order.borrow_mut().push(0),
            || {
                order.borrow_mut().push(1);
                0x1357_2468
            },
        );
        assert_eq!(*order.borrow(), vec![0, 1]);
        assert_eq!(got, 0x1357_2468);
    }

    #[test]
    fn r611di_460d20_calls_unwind_then_460ca0() {
        assert_eq!(R611DI_CALL_TARGETS[18], &[0x004056D0, 0x00460CA0]);
        let order = std::cell::RefCell::new(Vec::new());
        let got = r611di_460d20(
            || order.borrow_mut().push(0),
            || {
                order.borrow_mut().push(1);
                0x1357_2468
            },
        );
        assert_eq!(*order.borrow(), vec![0, 1]);
        assert_eq!(got, 0x1357_2468);
    }

    #[test]
    fn r611di_46c930_passes_dumped_853a90_object() {
        assert_eq!(R611DI_CALL_TARGETS[19], &[0x0051A360]);
        assert_eq!(R611DI_853A90_D4, [0; 7]);
        assert_eq!(R611DI_853A90_D5, [0; 7]);
        assert_eq!(
            R611DI_853A90_D6,
            [0xF00, 0xF00, 0xF00, 0xF00, 0xF00, 0x280, 0xF00]
        );
        assert_eq!(
            R611DI_853A90_D7,
            [0x870, 0x870, 0x870, 0x870, 0x870, 0x1E0, 0x870]
        );
        let mut seen = 0u32;
        let got = r611di_46c930(|ptr| {
            seen = ptr;
            0x1357_2468
        });
        assert_eq!((seen, got), (0x0085_3A90, 0x1357_2468));
    }

    #[test]
    fn r611di_46cf40_calls_54da50_then_46c820() {
        assert_eq!(R611DI_CALL_TARGETS[20], &[0x0054DA50, 0x0046C820]);
        let order = std::cell::RefCell::new(Vec::new());
        let got = r611di_46cf40(
            || order.borrow_mut().push(0),
            || {
                order.borrow_mut().push(1);
                0x1357_2468
            },
        );
        assert_eq!(*order.borrow(), vec![0, 1]);
        assert_eq!(got, 0x1357_2468);
    }

    #[test]
    fn r611di_483200_stores_255_into_dumped_726ea8() {
        assert_eq!(R611DI_726EA8, [0xFF; 7]);
        let mut slot = 0;
        r611di_483200(&mut slot);
        assert_eq!(slot, 0xFF);
    }

    #[test]
    fn r611di_49ea20_stores_zero_into_dumped_72b5d4() {
        assert_eq!(R611DI_72B5D4, [0; 7]);
        let mut slot = 1;
        r611di_49ea20(&mut slot);
        assert_eq!(slot, 0);
    }

    #[test]
    fn r611di_49ea30_stores_one_into_dumped_72b5d4() {
        assert_eq!(R611DI_72B5D4, [0; 7]);
        let mut slot = 0;
        r611di_49ea30(&mut slot);
        assert_eq!(slot, 1);
    }

    #[test]
    fn r611di_4a9fe0_stores_one_into_dumped_7419e4() {
        assert_eq!(R611DI_7419E4, [2; 7]);
        let mut slot = R611DI_7419E4[0];
        r611di_4a9fe0(&mut slot);
        assert_eq!(slot, 1);
    }

    #[test]
    fn r611di_4aa000_stores_three_into_dumped_7419e4() {
        assert_eq!(R611DI_7419E4, [2; 7]);
        let mut slot = R611DI_7419E4[0];
        r611di_4aa000(&mut slot);
        assert_eq!(slot, 3);
    }

    #[test]
    fn r611di_508b80_copies_dumped_853b5c_to_828f58() {
        assert_eq!(R611DI_853B5C, [0x22F, 0x1D2, 0x1D4, 0x29D, 0x2A2, 0, 0x1D6]);
        assert_eq!(R611DI_828F58, [0x22E, 0x1D1, 0x1D3, 0x29C, 0x2A1, 0, 0x1D6]);
        for i in 0..7 {
            let mut dst = R611DI_828F58[i];
            let got = r611di_508b80(R611DI_853B5C[i], &mut dst);
            assert_eq!((got, dst), (R611DI_853B5C[i], R611DI_853B5C[i]), "dump {i}");
        }
    }

    #[test]
    fn r611di_508c20_calls_4d1910_this_then_4f0080() {
        assert_eq!(R611DI_CALL_TARGETS[27], &[0x004D1910, 0x004F0080]);
        let order = std::cell::RefCell::new(Vec::new());
        let got = r611di_508c20(
            0x1234_5678,
            |this| order.borrow_mut().push((0, this)),
            || {
                order.borrow_mut().push((1, 0));
                0x1357_2468
            },
        );
        assert_eq!(*order.borrow(), vec![(0, 0x1234_5678), (1, 0)]);
        assert_eq!(got, 0x1357_2468);
    }
}
