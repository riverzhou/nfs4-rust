//! Round 611 Batch DL -- dump-numeric alignment of 28 tiny functions (24-27 bytes).
//!
//! Every byte and word below was read from the seven sparse read-only dumps
//! (`pairfinal`, `gstatecheck`, `gstatecheck2`, `inputlive`, `inputlive2`,
//! `dialog`, `pause`) through `tools/research/dump_align_kit.py`, which maps
//! virtual addresses through each `*.full.bin.ranges.json` sidecar.  Sparse
//! VAs are never indexed as `mmap[VA]`.
//!
//! All 28 entry bodies are byte-identical in 7/7 dumps; SHA-256 values in
//! `R611DL_CODE_SHA256` come from `kit.code_pin(ea, size)`.
//!
//! | # | EA | function | bytes | dump-observed shape |
//! |---|---|---|---|---|
//! | 0 | 0x00518830 | `sub_518830` | 24 | `mov eax,[eax+4]; call rel32` -> 0x510400 (ECX = 2nd arg) |
//! | 1 | 0x00549F58 | `sub_549F58` | 24 | `mov ecx,eax; mov eax,[eax+4]; call rel32` -> 0x52E200; `inc byte [ecx+0x17]`; return 1 |
//! | 2 | 0x00563C10 | `sub_563C10` | 24 | `[eax]=1; [eax+0x90]=0; [eax+0x6C]=15`; return EAX |
//! | 3 | 0x00566940 | `sub_566940` | 24 | `call 0x566934`; attrs != -1 && (attrs & 0x10) != 0 |
//! | 4 | 0x00566958 | `sub_566958` | 24 | `call 0x566934`; attrs != -1 && (attrs & 0x10) == 0 |
//! | 5 | 0x00568558 | `sub_568558` | 24 | `[0x9E6DBC]=0x568500`; gate `byte_9EF370`; full body 35 B calls 0x568500 |
//! | 6 | 0x00415390 | `sub_415390` | 25 | identity on EAX (stack copy + `inc [ebp-4]` only) |
//! | 7 | 0x004153B0 | `sub_4153B0` | 25 | identity on EAX |
//! | 8 | 0x00415E00 | `sub_415E00` | 25 | identity on EAX |
//! | 9 | 0x00415E20 | `sub_415E20` | 25 | identity on EAX |
//! | 10 | 0x004410A0 | `sub_4410A0` | 25 | identity on EAX |
//! | 11 | 0x00475E70 | `sub_475E70` | 25 | `xor edx,edx; call 0x475E20` (a1 in EAX, 0 in EDX) |
//! | 12 | 0x00490320 | `sub_490320` | 25 | returns `dword_729434 == 1` |
//! | 13 | 0x004A19B0 | `sub_4A19B0` | 25 | identity on EAX |
//! | 14 | 0x004F7320 | `sub_4F7320` | 25 | calls 0x5129B0, 0x51BA30, 0x438BA0, 0x43CBA0 in order |
//! | 15 | 0x00510A50 | `sub_510A50` | 25 | loads `dword_828FD0`; calls 0x503F30(old,0); stores EDX back |
//! | 16 | 0x0053C8F0 | `sub_53C8F0` | 25 | calls 0x4E4F10 with EAX=0x8AF2D0 then 0x8AF090 |
//! | 17 | 0x0054B934 | `sub_54B934` | 25 | slots[(i32)word>>24]=EAX; `inc byte [0x9EF375]`; return EAX |
//! | 18 | 0x00578CB0 | `sub_578CB0` | 25 | `call cs:[0x58F5DC]` (MoveFileA); fail -> `call 0x5690D4` |
//! | 19 | 0x00487160 | `sub_487160` | 26 | returns `dword_7274E0 >= 0x320` (800) |
//! | 20 | 0x00566F70 | `sub_566F70` | 26 | `call cs:[0x58F640]`(0) (SetLastError); `call cs:[0x58F4E8]`(a1) |
//! | 21 | 0x00466D30 | `sub_466D30` | 27 | returns 0 (`xor eax,eax`) |
//! | 22 | 0x0046CF00 | `sub_46CF00` | 27 | zeroes `dword_687BC4`, `dword_687BBC`, `dword_687BC0` |
//! | 23 | 0x0046CF20 | `sub_46CF20` | 27 | identical to `sub_46CF00` (same 27 bytes) |
//! | 24 | 0x0049ADD0 | `sub_49ADD0` | 27 | `*dword_72B3E8=0; *dword_72B3EC=0; return dword_72B3EC` |
//! | 25 | 0x004B7B20 | `sub_4B7B20` | 27 | returns 0 (`xor eax,eax`) |
//! | 26 | 0x00539CA0 | `sub_539CA0` | 27 | EAX=0x8AE384, EDX=0xD00 -> call 0x547C8C; return 0x4F7340() |
//! | 27 | 0x00551600 | `sub_551600` | 27 | `call cs:[0x58F600]` (RemoveDirectoryA); fail -> `call 0x5690D4` |

#![allow(dead_code)]

/// Dump order used by every `R611DL_*` per-dump array.
pub const R611DL_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

/// Entry EA of each of the 28 bodies, in table order.
pub const R611DL_EAS: [u32; 28] = [
    0x00518830, 0x00549F58, 0x00563C10, 0x00566940, 0x00566958, 0x00568558, 0x00415390, 0x004153B0,
    0x00415E00, 0x00415E20, 0x004410A0, 0x00475E70, 0x00490320, 0x004A19B0, 0x004F7320, 0x00510A50,
    0x0053C8F0, 0x0054B934, 0x00578CB0, 0x00487160, 0x00566F70, 0x00466D30, 0x0046CF00, 0x0046CF20,
    0x0049ADD0, 0x004B7B20, 0x00539CA0, 0x00551600,
];

/// Target body sizes (from the analysis_only ledger entries).
pub const R611DL_SIZES: [u32; 28] = [
    24, 24, 24, 24, 24, 24, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 26, 26, 27, 27, 27,
    27, 27, 27, 27,
];

/// The `R611DL_SIZES[i]` dumped bytes at `R611DL_EAS[i]` (pairfinal; identical 7/7).
pub const R611DL_CODE: [&[u8]; 28] = [
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x04,
        0xE8, 0xBC, 0x7B, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x51, 0x89, 0xC1, 0x8B, 0x40, 0x04, 0xE8, 0x9D, 0x42, 0xFE, 0xFF, 0x8A, 0x41, 0x17, 0xFE,
        0x41, 0x17, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x59, 0xC3,
    ],
    &[
        0xC7, 0x00, 0x01, 0x00, 0x00, 0x00, 0xC7, 0x80, 0x90, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0xC7, 0x40, 0x6C, 0x0F, 0x00, 0x00, 0x00, 0xC3,
    ],
    &[
        0xE8, 0xEF, 0xFF, 0xFF, 0xFF, 0x83, 0xF8, 0xFF, 0x74, 0x0B, 0xA9, 0x10, 0x00, 0x00, 0x00,
        0x74, 0x04, 0x31, 0xC0, 0x40, 0xC3, 0x31, 0xC0, 0xC3,
    ],
    &[
        0xE8, 0xD7, 0xFF, 0xFF, 0xFF, 0x83, 0xF8, 0xFF, 0x74, 0x0B, 0xA9, 0x10, 0x00, 0x00, 0x00,
        0x75, 0x04, 0x31, 0xC0, 0x40, 0xC3, 0x31, 0xC0, 0xC3,
    ],
    &[
        0x89, 0xD0, 0xC7, 0x05, 0xBC, 0x6D, 0x9E, 0x00, 0x00, 0x85, 0x56, 0x00, 0x80, 0x3D, 0x70,
        0xF3, 0x9E, 0x00, 0x00, 0x75, 0x06, 0x8D, 0x40, 0x00,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x31, 0xD2,
        0xE8, 0x9C, 0xFF, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x8B, 0x15, 0x34, 0x94, 0x72, 0x00, 0x83, 0xFA, 0x01, 0x75, 0x05,
        0x89, 0xD0, 0x5D, 0x5A, 0xC3, 0x31, 0xC0, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0xE8, 0x88, 0xB6, 0x01, 0x00, 0xE8, 0x03, 0x47, 0x02, 0x00, 0xE8, 0x6E,
        0x18, 0xF4, 0xFF, 0xE8, 0x69, 0x58, 0xF4, 0xFF, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0xA1, 0xD0, 0x8F, 0x82, 0x00, 0x31, 0xD2, 0xE8, 0xD0, 0x34, 0xFF,
        0xFF, 0x89, 0x15, 0xD0, 0x8F, 0x82, 0x00, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0xB8, 0xD0, 0xF2, 0x8A, 0x00, 0xE8, 0x13, 0x86, 0xFA, 0xFF, 0xB8, 0x90,
        0xF0, 0x8A, 0x00, 0xE8, 0x09, 0x86, 0xFA, 0xFF, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x8B, 0x15, 0x72, 0xF3, 0x9E, 0x00, 0xC1, 0xFA, 0x18, 0x89, 0x04, 0x95, 0x88, 0xF3,
        0x9E, 0x00, 0xFE, 0x05, 0x75, 0xF3, 0x9E, 0x00, 0x5A, 0xC3,
    ],
    &[
        0x51, 0x52, 0x50, 0x2E, 0xFF, 0x15, 0xDC, 0xF5, 0x58, 0x00, 0x85, 0xC0, 0x75, 0x07, 0xE8,
        0x11, 0x04, 0xFF, 0xFF, 0x59, 0xC3, 0x31, 0xC0, 0x59, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x81, 0x3D, 0xE0, 0x74, 0x72, 0x00, 0x20, 0x03, 0x00, 0x00, 0x7C, 0x07,
        0xB8, 0x01, 0x00, 0x00, 0x00, 0x5D, 0xC3, 0x31, 0xC0, 0x5D, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x89, 0xC3, 0x6A, 0x00, 0x2E, 0xFF, 0x15, 0x40, 0xF6, 0x58, 0x00, 0x53,
        0x2E, 0xFF, 0x15, 0xE8, 0xF4, 0x58, 0x00, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x31, 0xD2, 0x89, 0x15, 0xC4, 0x7B, 0x68, 0x00, 0x89, 0x15, 0xBC,
        0x7B, 0x68, 0x00, 0x89, 0x15, 0xC0, 0x7B, 0x68, 0x00, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x31, 0xD2, 0x89, 0x15, 0xC4, 0x7B, 0x68, 0x00, 0x89, 0x15, 0xBC,
        0x7B, 0x68, 0x00, 0x89, 0x15, 0xC0, 0x7B, 0x68, 0x00, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0xA1, 0xE8, 0xB3, 0x72, 0x00, 0xC7, 0x00, 0x00, 0x00, 0x00, 0x00, 0xA1,
        0xEC, 0xB3, 0x72, 0x00, 0xC7, 0x00, 0x00, 0x00, 0x00, 0x00, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0xBA, 0x00, 0x0D, 0x00, 0x00, 0xB8, 0x84, 0xE3, 0x8A, 0x00, 0xE8,
        0xD9, 0xDF, 0x00, 0x00, 0xE8, 0x88, 0xD6, 0xFB, 0xFF, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x51, 0x52, 0x50, 0x2E, 0xFF, 0x15, 0x00, 0xF6, 0x58, 0x00, 0x85, 0xC0, 0x75, 0x08, 0xE8,
        0xC1, 0x7A, 0x01, 0x00, 0x5A, 0x59, 0xC3, 0x31, 0xC0, 0x5A, 0x59, 0xC3,
    ],
];

/// SHA-256 of the `R611DL_SIZES[i]` dumped bytes (identical 7/7, `kit.code_pin`).
pub const R611DL_CODE_SHA256: [&str; 28] = [
    "89d1b19568b7b658cf2bd0c6dd22e9249ee42b487ba4403d26f84cc8f9aee1d8",
    "a3d6c52caa178c1030a88d7f12f209540949772a67c2fbc7d8c3cbdc561f7c29",
    "51f9c6fa1acf1fb6c134df2fa87ee3fd6b8adc9b832e6fd51c510148c86126e2",
    "616c4387b9bd57ae6c8a9df07a452f04f675f6576780555ee375d5f0769dd66d",
    "2fecfe2cf9e361d773695c49d87085c952efbc66e4a1e5136f28928f93fb96c7",
    "dc415076da022a0c471a975c27f9e44ea763cf4a2760c1c9ab45043b76b615ce",
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
    "84abf03f94fa98f0614d4aada4473481fc7f40f15d852aef25ce92eb16e0f3b1",
    "4378adb4fef86b61ca0471034070d19baef79afdcdd41e7bf600d7b665f6f757",
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
    "6471f6c76591b23acff31941af242a3134999276c4942be36bd3e62185899832",
    "f55b15605ba209ccbc7259549461a6fb3d45f6272cc5a7b05de53ae83afe5a2e",
    "08e336ce2d51205868d825bcbf5f60f5f0d948a757034d9b08cb56ac115c2f91",
    "18bb4ef57196f3a0089481edf9dccfca96e81b5b946e7effd82916ce2b9908ed",
    "368a5cc4805c7bda499e5649cd5c9f06c849fc857002c74dca0a99d773b107a0",
    "57aa0cca2ce540802ea9afbbc3df8d64665b94767daec8f24329b7ede61ef470",
    "2b03349fb5d78177c4fce31bd4be79aab0606fddb808b38a76324ef4ade7941a",
    "773d50cc09ce478f042a492c7ba1647bb75acaa0b45f12f18c1c98e1e45ddfbb",
    "5efdc9ca292f7551f263294ca47cc1c6c1c379b59eb8fb25488a5fae0d91df27",
    "5efdc9ca292f7551f263294ca47cc1c6c1c379b59eb8fb25488a5fae0d91df27",
    "bf7bcb905ad50eb6fa1e061e505b3a5f5867eac219bc39a54c1a065a8fd506cb",
    "773d50cc09ce478f042a492c7ba1647bb75acaa0b45f12f18c1c98e1e45ddfbb",
    "b86a9ab98cce1e0a4231659ea1fc070d0d502ba2dca607add5d74b5d72eec08c",
    "79e1890abe175f12cb7bd60729c7091fa6613ca84401408e5a90e49055cc6d35",
];

/// Direct `call rel32` sites: `(offset from EA, target)` (pairfinal; 7/7).
pub const R611DL_CALLS: [&[(u32, u32)]; 28] = [
    &[(15, 0x00510400)],
    &[(6, 0x0052E200)],
    &[],
    &[(0, 0x00566934)],
    &[(0, 0x00566934)],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[(15, 0x00475E20)],
    &[],
    &[],
    &[
        (3, 0x005129B0),
        (8, 0x0051BA30),
        (13, 0x00438BA0),
        (18, 0x0043CBA0),
    ],
    &[(11, 0x00503F30)],
    &[(8, 0x004E4F10), (18, 0x004E4F10)],
    &[],
    &[(14, 0x005690D4)],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[(14, 0x00547C8C), (19, 0x004F7340)],
    &[(14, 0x005690D4)],
];

/// Indirect `call cs:[slot]` sites: `(offset from EA, IAT slot)` (7/7).
pub const R611DL_IAT_CALLS: [&[(u32, u32)]; 28] = [
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[(3, 0x0058F5DC)],
    &[],
    &[(7, 0x0058F640), (15, 0x0058F4E8)],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[(3, 0x0058F600)],
];

/// The remaining 11 bytes of `sub_568558` after its 24-byte ledger prefix
/// (`0x00568570..0x0056857B`, identical 7/7): `xor eax,eax; ret; call 0x568500;
/// xor eax,eax; ret`.  `sub_568570` is the 3-byte zero-return branch target.
pub const R611DL_568558_TAIL: [u8; 11] = [
    0x31, 0xC0, 0xC3, 0xE8, 0x88, 0xFF, 0xFF, 0xFF, 0x31, 0xC0, 0xC3,
];

// ---------------------------------------------------------------------------
// Dump-observed globals, seven values in R611DL_DUMPS order.
// ---------------------------------------------------------------------------

pub const R611DL_00729434: [u32; 7] = [0; 7];
pub const R611DL_00828FD0: [u32; 7] = [
    0x053A1A10, 0x02A11A10, 0x02AC1A10, 0x02A31A10, 0x02A11A10, 0x02A11A10, 0x02991A10,
];
pub const R611DL_008AF2D0: [u32; 7] = [
    0x091FB108, 0x0686B108, 0x0691B108, 0x0688B108, 0x0686B108, 0x0686B108, 0x067EB108,
];
pub const R611DL_008AF090: [u32; 7] = [
    0x091FB188, 0x0686B188, 0x0691B188, 0x0688B188, 0x0686B188, 0x0686B188, 0x067EB188,
];
pub const R611DL_009EF372: [u32; 7] = [
    0x01000020, 0x01000020, 0x01000020, 0x01000020, 0x01000020, 0x00010020, 0x01000020,
];
pub const R611DL_009EF388: [u32; 7] = [
    0x0042F350, 0x0042F350, 0x0042F350, 0x0042F350, 0x0042F350, 0x00000000, 0x0042F350,
];
pub const R611DL_009EF38C: [u32; 7] = [0; 7];
pub const R611DL_007274E0: [u32; 7] = [
    0x00000320, 0x00000320, 0x00000320, 0x00000320, 0x00000320, 0x00000060, 0x00000320,
];
pub const R611DL_00687BC4: [u32; 7] = [0; 7];
pub const R611DL_00687BBC: [u32; 7] = [0; 7];
pub const R611DL_00687BC0: [u32; 7] = [0; 7];
pub const R611DL_0072B3E8: [u32; 7] = [
    0x052FE840, 0x0296E840, 0x02A1E840, 0x0298E840, 0x0296E840, 0x0296E840, 0x028EE840,
];
pub const R611DL_0072B3EC: [u32; 7] = [
    0x052FC0C4, 0x0296C0C4, 0x02A1C0C4, 0x0298C0C4, 0x0296C0C4, 0x0296C0C4, 0x028EC0C4,
];
pub const R611DL_008AE384: [u32; 7] = [0; 7];
pub const R611DL_0058F5DC: [u32; 7] = [
    0x7619F680, 0x7619F680, 0x7619F680, 0x7619F680, 0x7619F680, 0x7672F680, 0x7672F680,
];
pub const R611DL_0058F600: [u32; 7] = [
    0x761A3760, 0x761A3760, 0x761A3760, 0x761A3760, 0x761A3760, 0x76733760, 0x76733760,
];
pub const R611DL_0058F640: [u32; 7] = [
    0x7619E240, 0x7619E240, 0x7619E240, 0x7619E240, 0x7619E240, 0x7672E240, 0x7672E240,
];
pub const R611DL_0058F4E8: [u32; 7] = [
    0x761A33D0, 0x761A33D0, 0x761A33D0, 0x761A33D0, 0x761A33D0, 0x767333D0, 0x767333D0,
];
pub const R611DL_009E6DBC: [u32; 7] = [
    0x00568500, 0x00568500, 0x00568500, 0x00568500, 0x00568500, 0x00568500, 0x00568500,
];
pub const R611DL_009EF375: [u8; 7] = [1, 1, 1, 1, 1, 0, 1];
pub const R611DL_009EF370: [u8; 7] = [1, 1, 1, 1, 1, 1, 1];

/// First dword of the object each `dword_72B3E8` / `dword_72B3EC` pointer names
/// (7/7 mapped; values differ from the zero the function is about to store).
pub const R611DL_72B3E8_TARGET: [u32; 7] = [0xA, 0xA, 0xA, 0xA, 0xA, 0xA, 0xA];
pub const R611DL_72B3EC_TARGET: [u32; 7] = [0x174C, 0x174C, 0x174C, 0x174C, 0x174C, 0x1776, 0x1776];

/// First four dwords of the two list heads passed to `sub_4E4F10`
/// (identical in all 7 dumps).
pub const R611DL_8AF2D0_HEAD: [u32; 4] = [5_491_376, 5_488_160, 5_491_712, 0];
pub const R611DL_8AF090_HEAD: [u32; 4] = [5_488_288, 5_488_160, 5_488_544, 0];

// ===========================================================================
// Function bodies
// ===========================================================================

/// `sub_518830` @ 0x00518830: `return sub_510400(*(a1+4), a2)` (EAX=a1, ECX=a2).
pub fn r611dl_518830(field4: u32, ecx: u32, callee: impl FnOnce(u32, u32) -> i32) -> i32 {
    callee(field4, ecx)
}

/// `sub_549F58` @ 0x00549F58: sub_52E200(*(a1+4), a2); ++a1->u8[0x17]; return 1.
pub fn r611dl_549f58(
    field4: u32,
    edx: u32,
    counter: &mut u8,
    callee: impl FnOnce(u32, u32),
) -> i32 {
    callee(field4, edx);
    *counter = counter.wrapping_add(1);
    1
}

/// `sub_563C10` @ 0x00563C10: result[0]=1; result[36]=0; result[27]=15; return result.
pub fn r611dl_563c10(result: &mut [u32; 37]) {
    result[0] = 1;
    result[36] = 0;
    result[27] = 15;
}

/// `sub_566940` @ 0x00566940: GetFileAttributesA(a1) is valid and has bit 0x10.
pub fn r611dl_566940(attrs: u32) -> bool {
    attrs != u32::MAX && (attrs & 0x10) != 0
}

/// `sub_566958` @ 0x00566958: GetFileAttributesA(a1) is valid and lacks bit 0x10.
pub fn r611dl_566958(attrs: u32) -> bool {
    attrs != u32::MAX && (attrs & 0x10) == 0
}

/// `sub_568558` @ 0x00568558: `[0x9E6DBC]=0x568500`; if gate != 0 call 0x568500(a2); return 0.
pub fn r611dl_568558(a2: u32, gate: u8, state: &mut u32, callee: impl FnOnce(u32)) -> u32 {
    *state = 0x0056_8500;
    if gate != 0 {
        callee(a2);
    }
    0
}

/// `sub_415390` @ 0x00415390: EAX passthrough; the stack slot at [ebp-4] is only
/// incremented as a dead store, IDA's `void` signature loses the return value.
pub fn r611dl_415390(eax: u32) -> u32 {
    eax
}

/// `sub_4153B0` @ 0x004153B0: EAX passthrough (same 25-byte body as sub_415390).
pub fn r611dl_4153b0(eax: u32) -> u32 {
    eax
}

/// `sub_415E00` @ 0x00415E00: EAX passthrough (same 25-byte body as sub_415390).
pub fn r611dl_415e00(eax: u32) -> u32 {
    eax
}

/// `sub_415E20` @ 0x00415E20: EAX passthrough (same 25-byte body as sub_415390).
pub fn r611dl_415e20(eax: u32) -> u32 {
    eax
}

/// `sub_4410A0` @ 0x004410A0: EAX passthrough (same 25-byte body as sub_415390).
pub fn r611dl_4410a0(eax: u32) -> u32 {
    eax
}

/// `sub_475E70` @ 0x00475E70: `return sub_475E20(a1, 0)` (EDX zeroed).
pub fn r611dl_475e70(a1: u32, callee: impl FnOnce(u32, u32) -> i32) -> i32 {
    callee(a1, 0)
}

/// `sub_490320` @ 0x00490320: returns `dword_729434 == 1`.
pub fn r611dl_490320(dword_729434: u32) -> bool {
    dword_729434 == 1
}

/// `sub_4A19B0` @ 0x004A19B0: EAX passthrough (same 25-byte body as sub_415390).
pub fn r611dl_4a19b0(eax: u32) -> u32 {
    eax
}

/// `sub_4F7320` @ 0x004F7320: calls 0x5129B0, 0x51BA30, 0x438BA0, 0x43CBA0 in order
/// and returns the last result.
pub fn r611dl_4f7320(
    f0: impl FnOnce() -> i32,
    f1: impl FnOnce() -> i32,
    f2: impl FnOnce() -> i32,
    f3: impl FnOnce() -> i32,
) -> i32 {
    f0();
    f1();
    f2();
    f3()
}

/// `sub_510A50` @ 0x00510A50: loads `dword_828FD0`, calls 0x503F30(old, 0), stores
/// the EDX result back to `dword_828FD0`, returns the EAX result.
pub fn r611dl_510a50(state: u32, callee: impl FnOnce(u32, u32) -> (i32, u32)) -> (i32, u32) {
    let (eax, edx) = callee(state, 0);
    (eax, edx)
}

/// `sub_53C8F0` @ 0x0053C8F0: calls 0x4E4F10 with EAX=0x8AF2D0 then EAX=0x8AF090.
/// ECX is not reloaded between the calls, so the second call sees whatever the
/// first call leaves in ECX.
pub fn r611dl_53c8f0(this_ecx: u32, mut callee: impl FnMut(u32, u32) -> (i32, u32)) -> i32 {
    let (_, ecx_after_first) = callee(0x008A_F2D0, this_ecx);
    let (result, _) = callee(0x008A_F090, ecx_after_first);
    result
}

/// `sub_54B934` @ 0x0054B934: `slots[(i32)word >> 24] = value; ++byte[0x9EF375]`
/// (the high byte of `word` at 0x9EF372); returns value unchanged.
pub fn r611dl_54b934(value: u32, counter_word: &mut u32, slots: &mut [u32]) -> u32 {
    let index = ((*counter_word as i32) >> 24) as usize;
    slots[index] = value;
    *counter_word = (*counter_word).wrapping_add(0x0100_0000);
    value
}

/// `sub_578CB0` @ 0x00578CB0: MoveFileA(a1, a2) success -> 0, failure -> _set_errno_nt_.
pub fn r611dl_578cb0(
    a1: u32,
    a2: u32,
    move_file: impl FnOnce(u32, u32) -> u32,
    set_errno: impl FnOnce() -> i32,
) -> i32 {
    if move_file(a1, a2) != 0 {
        0
    } else {
        set_errno()
    }
}

/// `sub_487160` @ 0x00487160: returns `dword_7274E0 >= 800` (0x320).
pub fn r611dl_487160(dword_7274e0: u32) -> bool {
    dword_7274e0 >= 800
}

/// `sub_566F70` @ 0x00566F70: SetLastError(0); return DeleteFileA(a1).
pub fn r611dl_566f70(
    a1: u32,
    set_last_error: impl FnOnce(u32),
    delete_file: impl FnOnce(u32) -> u32,
) -> u32 {
    set_last_error(0);
    delete_file(a1)
}

/// `sub_466D30` @ 0x00466D30: returns 0.
pub fn r611dl_466d30(_eax: u32) -> u32 {
    0
}

/// `sub_46CF00` @ 0x0046CF00: zeroes dword_687BC4, dword_687BBC, dword_687BC0.
pub fn r611dl_46cf00(c4: &mut u32, bc: &mut u32, c0: &mut u32) {
    *c4 = 0;
    *bc = 0;
    *c0 = 0;
}

/// `sub_46CF20` @ 0x0046CF20: identical to `sub_46CF00`.
pub fn r611dl_46cf20(c4: &mut u32, bc: &mut u32, c0: &mut u32) {
    *c4 = 0;
    *bc = 0;
    *c0 = 0;
}

/// `sub_49ADD0` @ 0x0049ADD0: zeroes *dword_72B3E8 then *dword_72B3EC, returns
/// dword_72B3EC.
pub fn r611dl_49add0(ptr1: u32, ptr2: u32, mut write_zero: impl FnMut(u32)) -> u32 {
    write_zero(ptr1);
    write_zero(ptr2);
    ptr2
}

/// `sub_4B7B20` @ 0x004B7B20: returns 0.
pub fn r611dl_4b7b20(_eax: u32) -> u32 {
    0
}

/// `sub_539CA0` @ 0x00539CA0: EAX=0x8AE384, EDX=0xD00 -> call 0x547C8C
/// (zero-fill 3328 bytes); then return 0x4F7340().
pub fn r611dl_539ca0(fill: impl FnOnce(u32, u32), finish: impl FnOnce() -> i32) -> i32 {
    fill(0x008A_E384, 0x0D00);
    finish()
}

/// `sub_551600` @ 0x00551600: RemoveDirectoryA(a1) success -> 0, failure -> _set_errno_nt_.
pub fn r611dl_551600(
    a1: u32,
    remove_directory: impl FnOnce(u32) -> u32,
    set_errno: impl FnOnce() -> i32,
) -> i32 {
    if remove_directory(a1) != 0 {
        0
    } else {
        set_errno()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn call_target(code: &[u8], ea: u32, off: usize) -> u32 {
        let rel = i32::from_le_bytes(code[off + 1..off + 5].try_into().unwrap());
        ea.wrapping_add(off as u32)
            .wrapping_add(5)
            .wrapping_add(rel as u32)
    }

    #[test]
    fn r611dl_code_pins_and_call_targets_match_dump() {
        assert_eq!(R611DL_EAS.len(), 28);
        assert_eq!(R611DL_CODE.len(), 28);
        assert_eq!(R611DL_SIZES.len(), 28);
        for i in 0..28 {
            assert_eq!(
                R611DL_CODE[i].len(),
                R611DL_SIZES[i] as usize,
                "EA {:#x}",
                R611DL_EAS[i]
            );
            assert_eq!(R611DL_CODE_SHA256[i].len(), 64);
            for &(off, target) in R611DL_CALLS[i] {
                let off = off as usize;
                assert_eq!(R611DL_CODE[i][off], 0xE8, "EA {:#x}", R611DL_EAS[i]);
                assert_eq!(call_target(R611DL_CODE[i], R611DL_EAS[i], off), target);
            }
            for &(off, slot) in R611DL_IAT_CALLS[i] {
                let off = off as usize;
                let mut want = [0x2E, 0xFF, 0x15, 0, 0, 0, 0];
                want[3..].copy_from_slice(&slot.to_le_bytes());
                assert_eq!(
                    &R611DL_CODE[i][off..off + 7],
                    &want,
                    "EA {:#x}",
                    R611DL_EAS[i]
                );
            }
        }
        // The six 25-byte identity bodies and both zero-return bodies share bytes.
        assert_eq!(
            R611DL_CODE_SHA256[6],
            "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd"
        );
        for i in [7, 8, 9, 10, 13] {
            assert_eq!(R611DL_CODE_SHA256[i], R611DL_CODE_SHA256[6]);
        }
        assert_eq!(R611DL_CODE_SHA256[21], R611DL_CODE_SHA256[25]);
        assert_eq!(R611DL_CODE_SHA256[22], R611DL_CODE_SHA256[23]);
        assert_eq!(
            R611DL_CODE_SHA256[0],
            "89d1b19568b7b658cf2bd0c6dd22e9249ee42b487ba4403d26f84cc8f9aee1d8"
        );
        // sub_568558's 24-byte prefix ends on `jne`; the next 11 dumped bytes
        // complete the function and the `call 0x568500` at 0x00568573.
        assert_eq!(
            R611DL_568558_TAIL,
            [0x31, 0xC0, 0xC3, 0xE8, 0x88, 0xFF, 0xFF, 0xFF, 0x31, 0xC0, 0xC3]
        );
        let rel = i32::from_le_bytes(R611DL_568558_TAIL[4..8].try_into().unwrap());
        assert_eq!(
            0x0056_8573u32.wrapping_add(5).wrapping_add(rel as u32),
            0x0056_8500
        );
    }

    #[test]
    fn r611dl_518830_forwards_field4_and_ecx_to_510400() {
        assert_eq!(R611DL_CALLS[0], &[(15, 0x0051_0400)]);
        let mut seen = (0u32, 0u32);
        let out = r611dl_518830(0x1234_5678, 0x9ABC_DEF0, |field4, ecx| {
            seen = (field4, ecx);
            0x0BAD_F00D
        });
        assert_eq!(seen, (0x1234_5678, 0x9ABC_DEF0));
        assert_eq!(out, 0x0BAD_F00D);
    }

    #[test]
    fn r611dl_549f58_calls_52e200_then_increments_byte_at_17() {
        assert_eq!(R611DL_CALLS[1], &[(6, 0x0052_E200)]);
        let mut seen = (0u32, 0u32);
        let mut counter = 0x17u8;
        let out = r611dl_549f58(0x1122_3344, 0x5566_7788, &mut counter, |a, b| {
            seen = (a, b);
        });
        assert_eq!(seen, (0x1122_3344, 0x5566_7788));
        assert_eq!(counter, 0x18);
        assert_eq!(out, 1);
        let mut wraps = 0xFFu8;
        let _ = r611dl_549f58(0, 0, &mut wraps, |_, _| {});
        assert_eq!(wraps, 0);
    }

    #[test]
    fn r611dl_563c10_initialises_three_fields() {
        let mut result = [0xAAAA_AAAAu32; 37];
        r611dl_563c10(&mut result);
        assert_eq!(result[0], 1);
        assert_eq!(result[36], 0);
        assert_eq!(result[27], 15);
        for (i, &v) in result.iter().enumerate() {
            if i != 0 && i != 27 && i != 36 {
                assert_eq!(v, 0xAAAA_AAAA, "field {i}");
            }
        }
    }

    #[test]
    fn r611dl_566940_true_only_when_attrs_valid_and_bit10_set() {
        assert_eq!(R611DL_CALLS[3], &[(0, 0x0056_6934)]);
        assert!(r611dl_566940(0x10));
        assert!(r611dl_566940(0x50));
        assert!(!r611dl_566940(0x20));
        assert!(!r611dl_566940(0));
        assert!(!r611dl_566940(u32::MAX));
    }

    #[test]
    fn r611dl_566958_true_only_when_attrs_valid_and_bit10_clear() {
        assert_eq!(R611DL_CALLS[4], &[(0, 0x0056_6934)]);
        assert!(r611dl_566958(0x20));
        assert!(r611dl_566958(0));
        assert!(!r611dl_566958(0x10));
        assert!(!r611dl_566958(0x50));
        assert!(!r611dl_566958(u32::MAX));
    }

    #[test]
    fn r611dl_568558_installs_568500_and_gates_on_9ef370() {
        assert_eq!(R611DL_009E6DBC, [0x0056_8500; 7]);
        assert_eq!(R611DL_009EF370, [1; 7]);
        let mut state = 0u32;
        let mut called = None;
        let out = r611dl_568558(0x4242, 1, &mut state, |a2| called = Some(a2));
        assert_eq!(state, 0x0056_8500);
        assert_eq!(called, Some(0x4242));
        assert_eq!(out, 0);
        let mut state = 0xDEAD_BEEFu32;
        let mut hit = false;
        let out = r611dl_568558(0x4242, 0, &mut state, |_| hit = true);
        assert_eq!(state, 0x0056_8500);
        assert!(!hit);
        assert_eq!(out, 0);
    }

    #[test]
    fn r611dl_415390_returns_eax_unchanged() {
        for v in [0, 1, 0x1234_5678, u32::MAX] {
            assert_eq!(r611dl_415390(v), v);
        }
    }

    #[test]
    fn r611dl_4153b0_returns_eax_unchanged() {
        for v in [0, 1, 0x1234_5678, u32::MAX] {
            assert_eq!(r611dl_4153b0(v), v);
        }
    }

    #[test]
    fn r611dl_415e00_returns_eax_unchanged() {
        for v in [0, 1, 0x1234_5678, u32::MAX] {
            assert_eq!(r611dl_415e00(v), v);
        }
    }

    #[test]
    fn r611dl_415e20_returns_eax_unchanged() {
        for v in [0, 1, 0x1234_5678, u32::MAX] {
            assert_eq!(r611dl_415e20(v), v);
        }
    }

    #[test]
    fn r611dl_4410a0_returns_eax_unchanged() {
        for v in [0, 1, 0x1234_5678, u32::MAX] {
            assert_eq!(r611dl_4410a0(v), v);
        }
    }

    #[test]
    fn r611dl_475e70_forwards_a1_and_zero_edx_to_475e20() {
        assert_eq!(R611DL_CALLS[11], &[(15, 0x0047_5E20)]);
        let mut seen = (0u32, 0u32);
        let out = r611dl_475e70(0xCAFE_BABE, |a1, edx| {
            seen = (a1, edx);
            0x2222
        });
        assert_eq!(seen, (0xCAFE_BABE, 0));
        assert_eq!(out, 0x2222);
    }

    #[test]
    fn r611dl_490320_is_true_only_when_729434_is_1() {
        assert_eq!(R611DL_00729434, [0; 7]);
        for &v in &R611DL_00729434 {
            assert!(!r611dl_490320(v));
        }
        assert!(r611dl_490320(1));
        assert!(!r611dl_490320(2));
        assert!(!r611dl_490320(u32::MAX));
    }

    #[test]
    fn r611dl_4a19b0_returns_eax_unchanged() {
        for v in [0, 1, 0x1234_5678, u32::MAX] {
            assert_eq!(r611dl_4a19b0(v), v);
        }
    }

    #[test]
    fn r611dl_4f7320_calls_four_helpers_in_order() {
        assert_eq!(
            R611DL_CALLS[14],
            &[
                (3, 0x0051_29B0),
                (8, 0x0051_BA30),
                (13, 0x0043_8BA0),
                (18, 0x0043_CBA0)
            ]
        );
        let order = RefCell::new(Vec::new());
        let out = r611dl_4f7320(
            || {
                order.borrow_mut().push(0);
                0x10
            },
            || {
                order.borrow_mut().push(1);
                0x20
            },
            || {
                order.borrow_mut().push(2);
                0x30
            },
            || {
                order.borrow_mut().push(3);
                0x40
            },
        );
        assert_eq!(*order.borrow(), vec![0, 1, 2, 3]);
        assert_eq!(out, 0x40);
    }

    #[test]
    fn r611dl_510a50_calls_503f30_and_stores_returned_edx_in_828fd0() {
        assert_eq!(R611DL_CALLS[15], &[(11, 0x0050_3F30)]);
        for &state in &R611DL_00828FD0 {
            let mut seen = (0u32, 0u32);
            let out = r611dl_510a50(state, |old, zero| {
                seen = (old, zero);
                (0x1357, 0x2468)
            });
            assert_eq!(seen, (state, 0));
            assert_eq!(out, (0x1357, 0x2468));
        }
    }

    #[test]
    fn r611dl_53c8f0_resets_two_global_lists_via_4e4f10() {
        assert_eq!(R611DL_CALLS[16], &[(8, 0x004E_4F10), (18, 0x004E_4F10)]);
        for i in 0..7 {
            assert_eq!(R611DL_008AF2D0[i].wrapping_add(0x80), R611DL_008AF090[i]);
        }
        assert_eq!(R611DL_8AF2D0_HEAD, [5_491_376, 5_488_160, 5_491_712, 0]);
        assert_eq!(R611DL_8AF090_HEAD, [5_488_288, 5_488_160, 5_488_544, 0]);
        let seen = RefCell::new(Vec::new());
        let out = r611dl_53c8f0(0x0686_E4B8, |ptr, ecx| {
            seen.borrow_mut().push((ptr, ecx));
            if ptr == 0x008A_F2D0 {
                (0x11, 0x22)
            } else {
                (0x33, 0x44)
            }
        });
        assert_eq!(
            *seen.borrow(),
            vec![(0x008A_F2D0, 0x0686_E4B8), (0x008A_F090, 0x22)]
        );
        assert_eq!(out, 0x33);
    }

    #[test]
    fn r611dl_54b934_stores_at_hi_byte_index_and_bumps_counter() {
        for i in 0..7 {
            assert_eq!(R611DL_009EF375[i], (R611DL_009EF372[i] >> 24) as u8);
        }
        let mut word = R611DL_009EF372[0];
        let mut slots = [0xAAAA_AAAAu32, 0xBBBB_BBBB];
        let out = r611dl_54b934(0x1234_5678, &mut word, &mut slots);
        assert_eq!(out, 0x1234_5678);
        assert_eq!(slots, [0xAAAA_AAAA, 0x1234_5678]);
        assert_eq!(word, 0x0200_0020);
        let mut word = R611DL_009EF372[5];
        let mut slots = [0u32, 0];
        let out = r611dl_54b934(0xCAFE_BABE, &mut word, &mut slots);
        assert_eq!(out, 0xCAFE_BABE);
        assert_eq!(slots, [0xCAFE_BABE, 0]);
        assert_eq!(word, 0x0101_0020);
        assert_eq!(
            R611DL_009EF388,
            [
                0x0042_F350,
                0x0042_F350,
                0x0042_F350,
                0x0042_F350,
                0x0042_F350,
                0,
                0x0042_F350
            ]
        );
        assert_eq!(R611DL_009EF38C, [0; 7]);
    }

    #[test]
    fn r611dl_578cb0_move_file_success_zero_else_errno() {
        assert_eq!(R611DL_IAT_CALLS[18], &[(3, 0x0058_F5DC)]);
        assert_eq!(R611DL_CALLS[18], &[(14, 0x0056_90D4)]);
        assert_eq!(
            R611DL_0058F5DC,
            [
                0x7619_F680,
                0x7619_F680,
                0x7619_F680,
                0x7619_F680,
                0x7619_F680,
                0x7672_F680,
                0x7672_F680
            ]
        );
        let mut args = (0u32, 0u32);
        let out = r611dl_578cb0(
            0x1111,
            0x2222,
            |a1, a2| {
                args = (a1, a2);
                1
            },
            || panic!("errno path"),
        );
        assert_eq!(args, (0x1111, 0x2222));
        assert_eq!(out, 0);
        let mut errno_called = false;
        let out = r611dl_578cb0(
            0x1111,
            0x2222,
            |_, _| 0,
            || {
                errno_called = true;
                -1
            },
        );
        assert!(errno_called);
        assert_eq!(out, -1);
    }

    #[test]
    fn r611dl_487160_true_when_7274e0_at_least_800() {
        for (i, &v) in R611DL_007274E0.iter().enumerate() {
            assert_eq!(r611dl_487160(v), i != 5, "dump {i} value {v:#x}");
        }
        assert!(!r611dl_487160(799));
        assert!(r611dl_487160(800));
        assert!(r611dl_487160(0x1000));
    }

    #[test]
    fn r611dl_566f70_set_last_error_zero_then_delete_file() {
        assert_eq!(R611DL_IAT_CALLS[20], &[(7, 0x0058_F640), (15, 0x0058_F4E8)]);
        assert_eq!(
            R611DL_0058F640,
            [
                0x7619_E240,
                0x7619_E240,
                0x7619_E240,
                0x7619_E240,
                0x7619_E240,
                0x7672_E240,
                0x7672_E240
            ]
        );
        assert_eq!(
            R611DL_0058F4E8,
            [
                0x761A_33D0,
                0x761A_33D0,
                0x761A_33D0,
                0x761A_33D0,
                0x761A_33D0,
                0x7673_33D0,
                0x7673_33D0
            ]
        );
        let order = RefCell::new(Vec::new());
        let out = r611dl_566f70(
            0x3333,
            |err| order.borrow_mut().push((0u32, err)),
            |path| {
                order.borrow_mut().push((1, path));
                1
            },
        );
        assert_eq!(*order.borrow(), vec![(0u32, 0u32), (1, 0x3333)]);
        assert_eq!(out, 1);
    }

    #[test]
    fn r611dl_466d30_returns_zero() {
        assert_eq!(R611DL_CODE_SHA256[21], R611DL_CODE_SHA256[25]);
        for v in [0, 1, 0x1234_5678, u32::MAX] {
            assert_eq!(r611dl_466d30(v), 0);
        }
    }

    #[test]
    fn r611dl_46cf00_zeroes_three_globals() {
        assert_eq!(R611DL_00687BC4, [0; 7]);
        assert_eq!(R611DL_00687BBC, [0; 7]);
        assert_eq!(R611DL_00687BC0, [0; 7]);
        let (mut c4, mut bc, mut c0) = (0x1111_1111u32, 0x2222_2222u32, 0x3333_3333u32);
        r611dl_46cf00(&mut c4, &mut bc, &mut c0);
        assert_eq!((c4, bc, c0), (0, 0, 0));
    }

    #[test]
    fn r611dl_46cf20_zeroes_three_globals() {
        assert_eq!(R611DL_CODE[22], R611DL_CODE[23]);
        let (mut c4, mut bc, mut c0) = (0x4444_4444u32, 0x5555_5555u32, 0x6666_6666u32);
        r611dl_46cf20(&mut c4, &mut bc, &mut c0);
        assert_eq!((c4, bc, c0), (0, 0, 0));
    }

    #[test]
    fn r611dl_49add0_zeroes_two_targets_and_returns_second_pointer() {
        assert_eq!(R611DL_0072B3E8[0], 0x052F_E840);
        assert_eq!(R611DL_0072B3EC[0], 0x052F_C0C4);
        assert_eq!(R611DL_72B3E8_TARGET, [0xA; 7]);
        assert_eq!(
            R611DL_72B3EC_TARGET,
            [0x174C, 0x174C, 0x174C, 0x174C, 0x174C, 0x1776, 0x1776]
        );
        for i in 0..7 {
            let writes = RefCell::new(Vec::new());
            let out = r611dl_49add0(R611DL_0072B3E8[i], R611DL_0072B3EC[i], |p| {
                writes.borrow_mut().push(p)
            });
            assert_eq!(
                *writes.borrow(),
                vec![R611DL_0072B3E8[i], R611DL_0072B3EC[i]]
            );
            assert_eq!(out, R611DL_0072B3EC[i]);
        }
    }

    #[test]
    fn r611dl_4b7b20_returns_zero() {
        assert_eq!(R611DL_CODE_SHA256[25], R611DL_CODE_SHA256[21]);
        for v in [0, 1, 0x1234_5678, u32::MAX] {
            assert_eq!(r611dl_4b7b20(v), 0);
        }
    }

    #[test]
    fn r611dl_539ca0_fills_8ae384_and_returns_4f7340() {
        assert_eq!(R611DL_CALLS[26], &[(14, 0x0054_7C8C), (19, 0x004F_7340)]);
        assert_eq!(R611DL_008AE384, [0; 7]);
        let order = RefCell::new(Vec::new());
        let out = r611dl_539ca0(
            |dest, count| {
                order.borrow_mut().push(0);
                assert_eq!((dest, count), (0x008A_E384, 0x0D00));
            },
            || {
                order.borrow_mut().push(1);
                0x2468
            },
        );
        assert_eq!(*order.borrow(), vec![0, 1]);
        assert_eq!(out, 0x2468);
    }

    #[test]
    fn r611dl_551600_remove_directory_success_zero_else_errno() {
        assert_eq!(R611DL_IAT_CALLS[27], &[(3, 0x0058_F600)]);
        assert_eq!(R611DL_CALLS[27], &[(14, 0x0056_90D4)]);
        assert_eq!(
            R611DL_0058F600,
            [
                0x761A_3760,
                0x761A_3760,
                0x761A_3760,
                0x761A_3760,
                0x761A_3760,
                0x7673_3760,
                0x7673_3760
            ]
        );
        let mut seen = 0u32;
        let out = r611dl_551600(
            0x4444,
            |path| {
                seen = path;
                1
            },
            || panic!("errno path"),
        );
        assert_eq!(seen, 0x4444);
        assert_eq!(out, 0);
        let mut errno_called = false;
        let out = r611dl_551600(
            0x4444,
            |_| 0,
            || {
                errno_called = true;
                -1
            },
        );
        assert!(errno_called);
        assert_eq!(out, -1);
    }
}
