//! Round 611 Batch DJ -- dump-numeric alignment of 28 tiny functions (15-22 B).
//!
//! Every byte, pointer and scalar below was read from the seven sparse
//! read-only dumps (`pairfinal`, `gstatecheck`, `gstatecheck2`, `inputlive`,
//! `inputlive2`, `dialog`, `pause`) through `tools/research/dump_align_kit.py`,
//! which maps virtual addresses through each `*.full.bin.ranges.json`
//! sidecar.  Sparse VAs are never indexed as `mmap[VA]`.  No reference image
//! or perceptual metric is involved.
//!
//! | EA | function | bytes | dump observation |
//! |---|---|---|---|
//! | 0x005113B0 | `sub_5113B0` | 15 | `call 0x46C930` then `call 0x46CE60` |
//! | 0x005113D0 | `sub_5113D0` | 15 | `call 0x493420` then `call 0x511210` |
//! | 0x00511710 | `sub_511710` | 15 | `call 0x46CF40` then `call 0x510A10(ecx)` |
//! | 0x00511720 | `sub_511720` | 15 | `call 0x510A50` then no-op `_wcpp_1_unwind_leave__30` @0x46CF50 |
//! | 0x00551FF0 | `sub_551FF0` | 15 | `call 0x54DDC0; and eax,0xFFFF; jmp 0x56C890` |
//! | 0x004C6830 | `sub_4C6830` | 17 | `[0x7C3C00]=0; eax=0` |
//! | 0x00552030 | `sub_552030` | 17 | do { 0x54A790(); r=0x552010(); } while (r==0) |
//! | 0x0053DE20 | `sub_53DE20` | 19 | EAX identity (`[ebp-8]=eax; eax=[ebp-8]`) |
//! | 0x0053DE40 | `sub_53DE40` | 19 | EAX identity; byte-identical to `sub_53DE20` |
//! | 0x0054A434 | `sub_54A434` | 19 | forward `(a1,a2,a3,a4,0,0)` to `0x54A150`, `ret 4` |
//! | 0x004B1980 | `sub_4B1980` | 20 | `flt_5B9304 = a1 + 1.0f` (dump: 1234.0 / 0x449A4000) |
//! | 0x004F72D0 | `sub_4F72D0` | 20 | `0x504898(); 0x511710(); return 0x4F7160()` |
//! | 0x00546AC0 | `sub_546AC0` | 20 | `CreateEventA(NULL, TRUE, FALSE, NULL)` via IAT 0x58F4C8 |
//! | 0x00566AC0 | `sub_566AC0` | 20 | in-place ASCII uppercase via `toupper_` @0x551620 |
//! | 0x005732D0 | `sub_5732D0` | 20 | `sub_560530(a1, 0, a2) == 0` (0/1) |
//! | 0x004038A0 | `sub_4038A0` | 21 | forward EAX argument to `0x403430` |
//! | 0x00438230 | `sub_438230` | 21 | `[0x7C3D3C]=eax; return eax` |
//! | 0x00472980 | `sub_472980` | 21 | local copy of arg; `return 0x472940(&local)` |
//! | 0x004739E0 | `sub_4739E0` | 21 | forward EAX argument to `0x452030` |
//! | 0x00492520 | `sub_492520` | 21 | `[0x729438]=eax; return eax` |
//! | 0x004ECFD0 | `sub_4ECFD0` | 21 | `[0x823C8C]=eax; return eax` (dump: 0x004690D0) |
//! | 0x004ED0C0 | `sub_4ED0C0` | 21 | `[0x823C90]=eax; return eax` |
//! | 0x004F7A20 | `sub_4F7A20` | 21 | `CreateMutexA(NULL,FALSE,"NFS4_RUNNING_MUTEX")`; `[0x825814]=h` |
//! | 0x0055BFE0 | `sub_55BFE0` | 21 | `edx=[0x9ED65C]; 0x54F100(); return 0x55C450(edx)` |
//! | 0x00410270 | `sub_410270` | 22 | `edx=76; eax=0x5CCB48; call 0x547C8C` -> zero 76 bytes @0x5CCB48 |
//! | 0x00438BA0 | `sub_438BA0` | 22 | `0x438B30(); 0x437E80(0); return 0x41E6F0()` |
//! | 0x00452260 | `sub_452260` | 22 | `return *(u32*)(a1+0x18) & 2` |
//! | 0x004C2CA0 | `sub_4C2CA0` | 22 | `edx=1024; eax=0x741D88; call 0x547C8C` -> zero 1024 bytes @0x741D88 |
//!
//! `0x547C8C` is the memset wrapper: it sets `ebx=0` before calling the
//! `0x547CA1` core (`eax`=destination, `edx`=length, `bl`=fill byte), so both
//! thunks are zero-fills despite the decompiler's `(this, len)` rendering.

#![allow(dead_code)]

/// Dump order used by every `R611DJ_*` per-dump array.
pub const R611DJ_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

/// Entry EA of each of the 28 bodies, in table order.
pub const R611DJ_EAS: [u32; 28] = [
    0x0051_13B0,
    0x0051_13D0,
    0x0051_1710,
    0x0051_1720,
    0x0055_1FF0,
    0x004C_6830,
    0x0055_2030,
    0x0053_DE20,
    0x0053_DE40,
    0x0054_A434,
    0x004B_1980,
    0x004F_72D0,
    0x0054_6AC0,
    0x0056_6AC0,
    0x0057_32D0,
    0x0040_38A0,
    0x0043_8230,
    0x0047_2980,
    0x0047_39E0,
    0x0049_2520,
    0x004E_CFD0,
    0x004E_D0C0,
    0x004F_7A20,
    0x0055_BFE0,
    0x0041_0270,
    0x0043_8BA0,
    0x0045_2260,
    0x004C_2CA0,
];

/// Byte length of each dumped body.
pub const R611DJ_SIZES: [usize; 28] = [
    15, 15, 15, 15, 15, 17, 17, 19, 19, 19, 20, 20, 20, 20, 20, 21, 21, 21, 21, 21, 21, 21, 21, 21,
    22, 22, 22, 22,
];

/// SHA-256 of the dumped bytes at each EA; identical in all 7 dumps.
pub const R611DJ_CODE_SHA256: [&str; 28] = [
    "1c9ec7053ceb982c176b667dc107588f7566a2ae99decc258e75a4681e7b9186",
    "10ed308e97231f837b1c881eac6af6b5f7daca3059e20cc351e10968ee934529",
    "a5991ca42f709f5870d1af69c02e45458e620a880dc8066405df8d06c1c1ac89",
    "8581f44726386d75c5667014b7290df87315b7f37e8e3e71b0dda70477fcc579",
    "5cc59a1b28a9de2c220e5d8a4e69bc2add54d3e4492cba24ca1fc5504368cae7",
    "6b5e23dd2391e981e2259dc95567021c769dcfa4fe5159ae92ab78c2b5c2b3e6",
    "eccb9cfc5186deb8e9f27e26df30767f894dc196dfd5989157213d6806b1a1df",
    "ba23bc0e48356d465ae19fb903cb14afd6ed2194bc2b2de27279dd435c34a647",
    "ba23bc0e48356d465ae19fb903cb14afd6ed2194bc2b2de27279dd435c34a647",
    "d9b558ef680fbb46edfe98b1d27a42d33320ee8313637107ccf1ccd04ce93e7a",
    "3b2123b7af9bde6c60468a9412df655ccb1c2240d7e8bf7c03e4687477689928",
    "499afbe971769a4afd4ab46556b6c0dd174eb4507a198e69ebe3a8dc72157131",
    "0be73803af0a30244da13f0c37f35831e283bdc7a42222d435df9cb5dadfa420",
    "35d619840c91a4357912a7d75582f35f032327b1bb00848c0ce932b9945582ab",
    "e538ccecac525bf60d690f1f405f19f7839a30acfeb00eabe75b0558fd08e67b",
    "db20c74231ef1dfd90369e44fa69db6be3f80a47bc0d5ca07f1e6e7e18531dd1",
    "a6b51a30412cacd236d9e7ead8a28fa69bf3feb6da2cb38f48c8058c72a2166a",
    "ecdc34bc67abb46ca25d6f8a6b2f6ca4a50f64604b90ef187c3a92963f54ee34",
    "82617335dfd3fd26ead43aa5ca380b278f53f2d427fd131739acd1f2f4f3880a",
    "a27a2e7180fd8daf32443d423bd9363da0a939b3c29c4561c7fbe79554ad2674",
    "1cc5568d71dacd9edde9eb9253a3780a77356998f49e330417df762ff3fcb53d",
    "3de4385af354101460467e269f505b4c245e1ac21884202edcff22981540c1a7",
    "d454abc8557c0cd6ce253062b8cbd408dd73371d92a0a24f94d14236abbd67f5",
    "ef6da2daafb65cf9db83676addde07a5b6d02af1bed5cc4454e831cea7ce54fc",
    "3279bf1e9e9640b801c3389d0e3ffbb3accacf39968d3eb7dbf3828766dafa10",
    "07a72ff9a0c798bbfa4110ca49977149973e16759ac4c7af4e7492b0ecd150c4",
    "42eb76d93e0531f4f8652cf6eae93d5a90d5cf9a50558ea92b2542fb243a2536",
    "7315c2092f5b8f37bfa292fc3474a061bea42b5bffeecf163e532d9ed5ecefb2",
];

/// The dumped code bytes at each EA (pairfinal; identical 7/7).
pub const R611DJ_CODE: [&[u8]; 28] = [
    &[
        0x55, 0x89, 0xE5, 0xE8, 0x78, 0xB5, 0xF5, 0xFF, 0xE8, 0xA3, 0xBA, 0xF5, 0xFF, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0xE8, 0x48, 0x20, 0xF8, 0xFF, 0xE8, 0x33, 0xFE, 0xFF, 0xFF, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0xE8, 0x28, 0xB8, 0xF5, 0xFF, 0xE8, 0xF3, 0xF2, 0xFF, 0xFF, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0xE8, 0x28, 0xF3, 0xFF, 0xFF, 0xE8, 0x23, 0xB8, 0xF5, 0xFF, 0x5D, 0xC3,
    ],
    &[
        0xE8, 0xCB, 0xBD, 0xFF, 0xFF, 0x25, 0xFF, 0xFF, 0x00, 0x00, 0xE9, 0x91, 0xA8, 0x01, 0x00,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x31, 0xD2, 0x89, 0x15, 0x00, 0x3C, 0x7C, 0x00, 0x31, 0xC0, 0x5D,
        0x5A, 0xC3,
    ],
    &[
        0x31, 0xC0, 0xE8, 0x59, 0x87, 0xFF, 0xFF, 0xE8, 0xD4, 0xFF, 0xFF, 0xFF, 0x85, 0xC0, 0x74,
        0xF0, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x56, 0x6A, 0x00, 0x6A, 0x00, 0x8B, 0x74, 0x24, 0x10, 0x56, 0xE8, 0x0D, 0xFD, 0xFF, 0xFF,
        0x5E, 0xC2, 0x04, 0x00,
    ],
    &[
        0x55, 0x89, 0xE5, 0xD9, 0x45, 0x08, 0xD9, 0xE8, 0xDE, 0xC1, 0xD9, 0x1D, 0x04, 0x93, 0x5B,
        0x00, 0x5D, 0xC2, 0x04, 0x00,
    ],
    &[
        0x55, 0x89, 0xE5, 0xE8, 0xC0, 0xD5, 0x00, 0x00, 0xE8, 0x33, 0xA4, 0x01, 0x00, 0xE8, 0x7E,
        0xFE, 0xFF, 0xFF, 0x5D, 0xC3,
    ],
    &[
        0x51, 0x52, 0x6A, 0x00, 0x6A, 0x00, 0x6A, 0x01, 0x6A, 0x00, 0x2E, 0xFF, 0x15, 0xC8, 0xF4,
        0x58, 0x00, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x56, 0x57, 0x89, 0xFE, 0x31, 0xC0, 0xAC, 0xE8, 0x54, 0xAB, 0xFE, 0xFF, 0xAA, 0x84, 0xC0,
        0x75, 0xF5, 0x5F, 0x5E, 0xC3,
    ],
    &[
        0x52, 0x31, 0xD2, 0xE8, 0x58, 0xD2, 0xFE, 0xFF, 0x85, 0xC0, 0x0F, 0x94, 0xC0, 0x25, 0xFF,
        0x00, 0x00, 0x00, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xE8, 0x7F, 0xFB,
        0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xA3, 0x3C, 0x3D,
        0x7C, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8D, 0x45, 0xFC, 0xE8, 0xAF, 0xFF,
        0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xE8, 0x3F, 0xE6,
        0xFD, 0xFF, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xA3, 0x38, 0x94,
        0x72, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xA3, 0x8C, 0x3C,
        0x82, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xA3, 0x90, 0x3C,
        0x82, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x68, 0xA8, 0xA5, 0x59, 0x00, 0x6A, 0x00, 0x6A, 0x00, 0xFF, 0x15, 0xD4, 0xF4, 0x58, 0x00,
        0xA3, 0x14, 0x58, 0x82, 0x00, 0xC3,
    ],
    &[
        0x52, 0x8B, 0x15, 0x5C, 0xD6, 0x9E, 0x00, 0xE8, 0x14, 0x31, 0xFF, 0xFF, 0x89, 0xD0, 0xE8,
        0x5D, 0x04, 0x00, 0x00, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0xBA, 0x4C, 0x00, 0x00, 0x00, 0xB8, 0x48, 0xCB, 0x5C, 0x00, 0xE8,
        0x09, 0x7A, 0x13, 0x00, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0xE8, 0x88, 0xFF, 0xFF, 0xFF, 0x31, 0xC0, 0xE8, 0xD1, 0xF2, 0xFF, 0xFF,
        0xE8, 0x3C, 0x5B, 0xFE, 0xFF, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x18,
        0x83, 0xE0, 0x02, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0xBA, 0x00, 0x04, 0x00, 0x00, 0xB8, 0x88, 0x1D, 0x74, 0x00, 0xE8,
        0xD9, 0x4F, 0x08, 0x00, 0x5D, 0x5A, 0xC3,
    ],
];

/// Direct `call rel32` sites `(offset_in_body, target)` decoded from the bytes.
pub const R611DJ_CALLS: [&[(usize, u32)]; 28] = [
    &[(3, 0x0046_C930), (8, 0x0046_CE60)],
    &[(3, 0x0049_3420), (8, 0x0051_1210)],
    &[(3, 0x0046_CF40), (8, 0x0051_0A10)],
    &[(3, 0x0051_0A50), (8, 0x0046_CF50)],
    &[(0, 0x0054_DDC0)],
    &[],
    &[(2, 0x0054_A790), (7, 0x0055_2010)],
    &[],
    &[],
    &[(10, 0x0054_A150)],
    &[],
    &[(3, 0x0050_4898), (8, 0x0051_1710), (13, 0x004F_7160)],
    &[],
    &[(7, 0x0055_1620)],
    &[(3, 0x0056_0530)],
    &[(12, 0x0040_3430)],
    &[],
    &[(12, 0x0047_2940)],
    &[(12, 0x0045_2030)],
    &[],
    &[],
    &[],
    &[],
    &[(7, 0x0054_F100), (14, 0x0055_C450)],
    &[(14, 0x0054_7C8C)],
    &[(3, 0x0043_8B30), (10, 0x0043_7E80), (15, 0x0041_E6F0)],
    &[],
    &[(14, 0x0054_7C8C)],
];

/// `sub_551FF0` ends with `jmp rel32` at body offset 10 to the dispatch helper.
pub const R611DJ_551FF0_JMP_OFF: usize = 10;
pub const R611DJ_551FF0_DISPATCH: u32 = 0x0056_C890;
/// First 16 dumped bytes of the helper at 0x56C890 (`push edx; cmp eax,0x100; jge ...`).
pub const R611DJ_56C890_HEAD: [u8; 16] = [
    0x52, 0x3D, 0x00, 0x01, 0x00, 0x00, 0x7D, 0x1D, 0x31, 0xD2, 0x8A, 0x90, 0x3C, 0x1D, 0xA1, 0x00,
];

// ---------------------------------------------------------------------------
// Dump-observed globals, seven values in R611DJ_DUMPS order.
// ---------------------------------------------------------------------------

/// `dword_7C3C00`, written to 0 by sub_4C6830.
pub const R611DJ_7C3C00: [u32; 7] = [0; 7];
/// `dword_7C3D3C`, written by sub_438230.
pub const R611DJ_7C3D3C: [u32; 7] = [0; 7];
/// `dword_729438`, written by sub_492520.
pub const R611DJ_729438: [u32; 7] = [0; 7];
/// `dword_823C8C`, written by sub_4ECFD0; all 7 dumps hold 0x004690D0.
pub const R611DJ_823C8C: [u32; 7] = [0x0046_90D0; 7];
/// `dword_823C90`, written by sub_4ED0C0.
pub const R611DJ_823C90: [u32; 7] = [0; 7];
/// `dword_9ED65C`, read by sub_55BFE0 before calling sub_54F100.
pub const R611DJ_9ED65C: [u32; 7] = [0; 7];

/// `flt_5B9304`: 1234.0 in all 7 dumps -> raw bits 0x449A4000.
pub const R611DJ_5B9304_BITS: [u32; 7] = [0x449A_4000; 7];
pub const R611DJ_5B9304_F32: f32 = 1234.0;

/// IAT slot 0x58F4C8 (CreateEventA) pointer values: 0x761A31A0 (5/7),
/// 0x767331A0 (dialog, pause).
pub const R611DJ_58F4C8: [u32; 7] = [
    0x761A_31A0,
    0x761A_31A0,
    0x761A_31A0,
    0x761A_31A0,
    0x761A_31A0,
    0x7673_31A0,
    0x7673_31A0,
];
/// IAT slot 0x58F4D4 (CreateMutexA) pointer values: 0x761A31E0 (5/7),
/// 0x767331E0 (dialog, pause).
pub const R611DJ_58F4D4: [u32; 7] = [
    0x761A_31E0,
    0x761A_31E0,
    0x761A_31E0,
    0x761A_31E0,
    0x761A_31E0,
    0x7673_31E0,
    0x7673_31E0,
];
/// `hObject` at 0x825814, written by sub_4F7A20 (varies per capture).
pub const R611DJ_825814: [u32; 7] = [964, 408, 392, 396, 424, 380, 380];
/// Name string at 0x59A5A8, read from all 7 dumps.
pub const R611DJ_59A5A8_NAME: &[u8] = b"NFS4_RUNNING_MUTEX\0";

/// Non-zero byte counts in the 76-byte buffer at 0x5CCB48 (sub_410270 clears it).
pub const R611DJ_5CCB48_NONZERO: [u32; 7] = [2, 2, 2, 2, 2, 0, 2];
/// Non-zero byte counts in the 1024-byte buffer at 0x741D88 (sub_4C2CA0 clears it).
pub const R611DJ_741D88_NONZERO: [u32; 7] = [12, 12, 12, 12, 12, 0, 12];

/// Non-zero byte counts of the three dispatch tables read by 0x56C890.
pub const R611DJ_A11B3C_NONZERO: [u32; 7] = [0; 7];
pub const R611DJ_A11C38_NONZERO: [u32; 7] = [0; 7];
pub const R611DJ_A11D3C_NONZERO: [u32; 7] = [0; 7];

/// `_wcpp_1_unwind_leave__30` @ 0x46CF50: push ebp; mov ebp,esp; pop ebp; ret.
pub const R611DJ_46CF50_BYTES: [u8; 5] = [0x55, 0x89, 0xE5, 0x5D, 0xC3];
/// `toupper_` @ 0x551620: if (c >= 'a' && c <= 'z') c -= 32; ret.
pub const R611DJ_551620_BYTES: [u8; 16] = [
    0x83, 0xF8, 0x61, 0x7C, 0x08, 0x83, 0xF8, 0x7A, 0x7F, 0x03, 0x83, 0xE8, 0x20, 0xC3, 0x00, 0x00,
];

/// Decode a rel32 branch (`0xE8` call or `0xE9` jmp) at `off` in a dumped body.
pub fn r611dj_branch_target(code: &[u8], ea: u32, off: usize, opcode: u8) -> Option<u32> {
    if code.get(off).copied()? != opcode {
        return None;
    }
    let rel = i32::from_le_bytes(code.get(off + 1..off + 5)?.try_into().ok()?);
    Some(
        ea.wrapping_add(off as u32)
            .wrapping_add(5)
            .wrapping_add(rel as u32),
    )
}

// ===========================================================================
// 0x005113B0 -- two sequential calls (0x46C930, 0x46CE60)
// ===========================================================================

/// `sub_5113B0`: `sub_46C930(); sub_46CE60();` (both void in the decompile).
pub fn r611dj_5113b0(mut first: impl FnMut(), mut second: impl FnMut()) {
    first();
    second();
}

// ===========================================================================
// 0x005113D0 -- call 0x493420 then return 0x511210()
// ===========================================================================

/// `sub_5113D0`: `sub_493420(); return sub_511210();`.
pub fn r611dj_5113d0(mut first: impl FnMut(), second: impl FnOnce() -> i32) -> i32 {
    first();
    second()
}

// ===========================================================================
// 0x00511710 -- call 0x46CF40 then 0x510A10(ecx)
// ===========================================================================

/// `sub_511710`: `sub_46CF40(); return sub_510A10(v0)` where `v0` is whatever
/// the first call leaves in ECX (the thunk itself never loads ECX; the
/// decompiler reports `v0` as uninitialised).  `sub_510A10` returns `__int16`.
pub fn r611dj_511710(first: impl FnOnce() -> u32, second: impl FnOnce(u32) -> i16) -> i16 {
    let ecx = first();
    second(ecx)
}

// ===========================================================================
// 0x00511720 -- call 0x510A50 then no-op unwind helper 0x46CF50
// ===========================================================================

/// `sub_511720`: `sub_510A50(); _wcpp_1_unwind_leave__30();`.
pub fn r611dj_511720(mut first: impl FnMut(), unwind: impl FnOnce()) {
    first();
    unwind();
}

// ===========================================================================
// 0x00551FF0 -- 16-bit code dispatch through tables at 0xA11B3C/0xA11C38/0xA11D3C
// ===========================================================================

/// Tables consumed by the tail target 0x56C890.
pub struct R611Dj551ff0Tables {
    /// `byte_A11B3C[code >> 8]` for codes 0x100..=0xFFFF.
    pub high: [u8; 256],
    /// `byte_A11D3C[code]` for codes 0..=0xFF.
    pub low: [u8; 256],
    /// `dword_A11C38[slot]` (the 0x104 bytes up to 0xA11D3C hold 65 dwords).
    pub handlers: [u32; 65],
}

/// `sub_551FF0`: `r = sub_54DDC0() & 0xFFFF; jmp 0x56C890`.
///
/// Helper 0x56C890 (verified from its bytes):
/// `if r < 0x100 { slot = low[r] } else if r < 0x10000 { slot = high[r>>8] } else return r;`
/// `if slot != 0 { h = handlers[slot]; if h != 0 { h(); } return 0; } return r;`
/// (r is already masked to 16 bits by the thunk, so the `>=0x10000` arm is
/// unreachable from this caller.)
pub fn r611dj_551ff0(raw: u32, tables: &R611Dj551ff0Tables, mut call: impl FnMut(u32)) -> u32 {
    let code = raw & 0xFFFF;
    let slot = if code < 0x100 {
        tables.low[code as usize] as usize
    } else {
        tables.high[(code >> 8) as usize] as usize
    };
    if slot == 0 {
        return code;
    }
    let handler = tables.handlers[slot];
    if handler != 0 {
        call(handler);
    }
    0
}

// ===========================================================================
// 0x004C6830 -- clear dword_7C3C00 and return 0
// ===========================================================================

/// `sub_4C6830`: `xor edx,edx; mov [0x7C3C00],edx; xor eax,eax; ret`.
pub fn r611dj_4c6830(slot: &mut u32) -> u32 {
    *slot = 0;
    0
}

// ===========================================================================
// 0x00552030 -- pump 0x54A790 then poll 0x552010 until non-zero
// ===========================================================================

/// `sub_552030`: `do { sub_54A790(); r = sub_552010(); } while (r == 0); return r;`
/// The loop branches back to the `xor eax,eax` at 0x552030 (rel8 0xF0).
pub fn r611dj_552030(mut pump: impl FnMut(), mut poll: impl FnMut() -> i32) -> i32 {
    loop {
        pump();
        let r = poll();
        if r != 0 {
            return r;
        }
    }
}

// ===========================================================================
// 0x0053DE20 / 0x0053DE40 -- byte-identical EAX identity functions
// ===========================================================================

/// `sub_53DE20`: `[ebp-8]=eax; eax=[ebp-8]; [ebp-4]=eax; return eax`.
/// The decompiler prints an empty `void` body because it has no prototype for
/// the EAX argument, but the bytes are a plain identity on that argument.
pub fn r611dj_53de20(value: u32) -> u32 {
    value
}

/// `sub_53DE40`: byte-identical body to `sub_53DE20` (same SHA-256 7/7).
pub fn r611dj_53de40(value: u32) -> u32 {
    value
}

// ===========================================================================
// 0x0054A434 -- forward four args plus two zeroes to 0x54A150
// ===========================================================================

/// `sub_54A434`: pushes 0, 0, then the stack argument `a4` (`[esp+0x10]` after
/// the two pushes and the saved ESI), and calls `sub_54A150(a1@eax, a2@edx,
/// a3@ecx, a4, 0, 0)`, finishing with `ret 4`.
pub fn r611dj_54a434(
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    callee: impl FnOnce(u32, u32, u32, u32, u32, u32) -> i32,
) -> i32 {
    callee(a1, a2, a3, a4, 0, 0)
}

// ===========================================================================
// 0x004B1980 -- flt_5B9304 = a1 + 1.0f
// ===========================================================================

/// `sub_4B1980`: `fld [ebp+8]; fld1; faddp; fstp [0x5B9304]; ret 4`.
pub fn r611dj_4b1980(a1: f32, flt_5b9304: &mut f32) {
    *flt_5b9304 = a1 + 1.0;
}

// ===========================================================================
// 0x004F72D0 -- 0x504898, 0x511710, then return 0x4F7160
// ===========================================================================

/// `sub_4F72D0`: `sub_504898(); sub_511710(); return sub_4F7160();`.
pub fn r611dj_4f72d0(
    mut first: impl FnMut(),
    mut second: impl FnMut(),
    third: impl FnOnce() -> i32,
) -> i32 {
    first();
    second();
    third()
}

// ===========================================================================
// 0x00546AC0 -- CreateEventA(NULL, TRUE, FALSE, NULL) via IAT 0x58F4C8
// ===========================================================================

/// `sub_546AC0`: pushes `0, 1, 0, 0` (lpName, bInitialState, bManualReset,
/// lpEventAttributes) and calls `dword ptr cs:[0x58F4C8]` = CreateEventA.
/// Returns the handle in EAX.
pub fn r611dj_546ac0(create_event: impl FnOnce(u32, bool, bool, u32) -> u32) -> u32 {
    create_event(0, true, false, 0)
}

// ===========================================================================
// 0x00566AC0 -- in-place ASCII uppercase via toupper_ @0x551620
// ===========================================================================

/// `toupper_` @ 0x551620: ASCII-only a..=z -> A..=Z, all other bytes unchanged.
pub fn r611dj_toupper(c: u8) -> u8 {
    if (b'a'..=b'z').contains(&c) {
        c - 32
    } else {
        c
    }
}

/// `sub_566AC0`: `do { al = *esi++; al = toupper_(al); *edi++ = al; } while (al != 0);`
/// uppercases a NUL-terminated byte string in place and returns 0 in EAX.
pub fn r611dj_566ac0(buf: &mut [u8]) -> i32 {
    let mut i = 0usize;
    loop {
        let c = r611dj_toupper(buf[i]);
        buf[i] = c;
        i += 1;
        if c == 0 {
            return 0;
        }
    }
}

// ===========================================================================
// 0x005732D0 -- return (sub_560530(a1, 0, a2) == 0)
// ===========================================================================

/// `sub_5732D0`: `xor edx,edx; call 0x560530; test eax,eax; sete al; and eax,0xff`.
pub fn r611dj_5732d0(a1: u32, a2: u32, callee: impl FnOnce(u32, u32, u32) -> i32) -> u32 {
    u32::from(callee(a1, 0, a2) == 0)
}

// ===========================================================================
// 0x004038A0 -- forward EAX argument to 0x403430
// ===========================================================================

/// `sub_4038A0`: saves EAX, reloads it, tail-calls `sub_403430(a1)`.
pub fn r611dj_4038a0(a1: u32, callee: impl FnOnce(u32) -> i32) -> i32 {
    callee(a1)
}

// ===========================================================================
// 0x00438230 -- [0x7C3D3C] = eax; return eax
// ===========================================================================

/// `sub_438230`: `[0x7C3D3C] = result; return result`.
pub fn r611dj_438230(result: u32, slot: &mut u32) -> u32 {
    *slot = result;
    result
}

// ===========================================================================
// 0x00472980 -- local copy of EAX argument; call 0x472940(&local)
// ===========================================================================

/// `sub_472980`: `v2 = a1; return sub_472940(&v2);` — passes the address of a
/// stack copy, not the caller's storage.
pub fn r611dj_472980(a1: u32, callee: impl FnOnce(&u32) -> i32) -> i32 {
    callee(&a1)
}

// ===========================================================================
// 0x004739E0 -- forward EAX argument to 0x452030
// ===========================================================================

/// `sub_4739E0`: saves/reloads EAX and calls `sub_452030` (the callee entry
/// stores EAX; IDA labels the argument `__thiscall this`).
pub fn r611dj_4739e0(a1: u32, callee: impl FnOnce(u32) -> i32) -> i32 {
    callee(a1)
}

// ===========================================================================
// 0x00492520 -- [0x729438] = eax; return eax
// ===========================================================================

/// `sub_492520`: `[0x729438] = result; return result`.
pub fn r611dj_492520(result: u32, slot: &mut u32) -> u32 {
    *slot = result;
    result
}

// ===========================================================================
// 0x004ECFD0 -- [0x823C8C] = eax; return eax
// ===========================================================================

/// `sub_4ECFD0`: `[0x823C8C] = result; return result`.
pub fn r611dj_4ecfd0(result: u32, slot: &mut u32) -> u32 {
    *slot = result;
    result
}

// ===========================================================================
// 0x004ED0C0 -- [0x823C90] = eax; return eax
// ===========================================================================

/// `sub_4ED0C0`: `[0x823C90] = result; return result`.
pub fn r611dj_4ed0c0(result: u32, slot: &mut u32) -> u32 {
    *slot = result;
    result
}

// ===========================================================================
// 0x004F7A20 -- CreateMutexA(NULL, FALSE, "NFS4_RUNNING_MUTEX"); store handle
// ===========================================================================

/// `sub_4F7A20`: pushes Name (0x59A5A8), 0, 0, calls `[0x58F4D4]` (CreateMutexA),
/// stores EAX into `hObject` (0x825814) and returns it.
pub fn r611dj_4f7a20(
    create_mutex: impl FnOnce(u32, bool, &[u8]) -> u32,
    h_object: &mut u32,
) -> u32 {
    let h = create_mutex(0, false, R611DJ_59A5A8_NAME);
    *h_object = h;
    h
}

// ===========================================================================
// 0x0055BFE0 -- snapshot [0x9ED65C], call 0x54F100, then 0x55C450(arg)
// ===========================================================================

/// `sub_55BFE0`: `edx = [0x9ED65C]; sub_54F100(); eax = edx; return sub_55C450(eax);`
/// The global is read before the first call, so the second call receives the
/// pre-call snapshot even if `sub_54F100` rewrites it.
pub fn r611dj_55bfe0(
    arg_9ed65c: u32,
    first: impl FnOnce(),
    second: impl FnOnce(u32) -> i32,
) -> i32 {
    first();
    second(arg_9ed65c)
}

// ===========================================================================
// 0x00410270 -- zero 76 bytes at 0x5CCB48 via memset wrapper 0x547C8C
// ===========================================================================

/// `sub_410270`: `edx = 0x4C; eax = 0x5CCB48; call 0x547C8C`.
/// 0x547C8C sets `ebx = 0` and calls the 0x547CA1 memset core with
/// EAX=destination, EDX=length, BL=fill byte, so this zeroes 76 bytes at
/// 0x5CCB48.  The decompiler's `sub_547C8C(this, 76)` is a register-argument
/// artifact; ECX is never read by the memset path.
pub fn r611dj_410270(buf: &mut [u8]) {
    buf[..0x4C].fill(0);
}

// ===========================================================================
// 0x00438BA0 -- 0x438B30(), 0x437E80(0), return 0x41E6F0()
// ===========================================================================

/// `sub_438BA0`: `sub_438B30(); sub_437E80(0); return sub_41E6F0();`.
pub fn r611dj_438ba0(
    mut first: impl FnMut(),
    mut second: impl FnMut(u32),
    third: impl FnOnce() -> i32,
) -> i32 {
    first();
    second(0);
    third()
}

// ===========================================================================
// 0x00452260 -- return *(u32*)(a1 + 0x18) & 2
// ===========================================================================

/// `sub_452260`: `return *(u32*)(a1 + 0x18) & 2`.
pub fn r611dj_452260(a1: u32, read: impl Fn(u32) -> u32) -> u32 {
    read(a1.wrapping_add(0x18)) & 2
}

// ===========================================================================
// 0x004C2CA0 -- zero 1024 bytes at 0x741D88 via memset wrapper 0x547C8C
// ===========================================================================

/// `sub_4C2CA0`: `edx = 0x400; eax = 0x741D88; call 0x547C8C` -> zeroes 1024
/// bytes at 0x741D88 (same memset-wrapper argument convention as sub_410270).
pub fn r611dj_4c2ca0(buf: &mut [u8]) {
    buf[..0x400].fill(0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[test]
    fn r611dj_code_bytes_and_calls_match_dump() {
        assert_eq!(R611DJ_EAS.len(), 28);
        assert_eq!(R611DJ_SIZES.len(), 28);
        assert_eq!(R611DJ_CODE.len(), 28);
        assert_eq!(R611DJ_CALLS.len(), 28);
        assert_eq!(R611DJ_CODE_SHA256.len(), 28);
        let mut total = 0usize;
        for i in 0..28 {
            total += R611DJ_SIZES[i];
            assert_eq!(
                R611DJ_CODE[i].len(),
                R611DJ_SIZES[i],
                "size mismatch at {:#x}",
                R611DJ_EAS[i]
            );
            for &(off, target) in R611DJ_CALLS[i] {
                assert_eq!(
                    R611DJ_CODE[i][off], 0xE8,
                    "not a call at {:#x}+{off}",
                    R611DJ_EAS[i]
                );
                assert_eq!(
                    r611dj_branch_target(R611DJ_CODE[i], R611DJ_EAS[i], off, 0xE8),
                    Some(target),
                    "call target at {:#x}+{off}",
                    R611DJ_EAS[i]
                );
            }
        }
        assert_eq!(total, 543);
        // Every call site listed in R611DJ_CALLS is an actual E8 byte.
        let call_count: usize = R611DJ_CALLS.iter().map(|c| c.len()).sum();
        assert_eq!(call_count, 27);
        assert_eq!(R611DJ_CODE[0].len(), 15);
        assert_eq!(R611DJ_CODE[27].len(), 22);
        // sub_551FF0: call, `and eax,0xFFFF`, jmp rel32 -> 0x56C890.
        assert_eq!(&R611DJ_CODE[4][0..5], &[0xE8, 0xCB, 0xBD, 0xFF, 0xFF]);
        assert_eq!(&R611DJ_CODE[4][5..10], &[0x25, 0xFF, 0xFF, 0x00, 0x00]);
        assert_eq!(R611DJ_CODE[4][10], 0xE9);
        assert_eq!(
            r611dj_branch_target(R611DJ_CODE[4], R611DJ_EAS[4], R611DJ_551FF0_JMP_OFF, 0xE9),
            Some(R611DJ_551FF0_DISPATCH)
        );
        assert_eq!(
            R611DJ_56C890_HEAD,
            [
                0x52, 0x3D, 0x00, 0x01, 0x00, 0x00, 0x7D, 0x1D, 0x31, 0xD2, 0x8A, 0x90, 0x3C, 0x1D,
                0xA1, 0x00
            ]
        );
        // Byte-identical pair.
        assert_eq!(R611DJ_CODE[7], R611DJ_CODE[8]);
        assert_eq!(R611DJ_CODE_SHA256[7], R611DJ_CODE_SHA256[8]);
        // Dumped SHA-256 anchors.
        assert_eq!(
            R611DJ_CODE_SHA256[0],
            "1c9ec7053ceb982c176b667dc107588f7566a2ae99decc258e75a4681e7b9186"
        );
        assert_eq!(
            R611DJ_CODE_SHA256[27],
            "7315c2092f5b8f37bfa292fc3474a061bea42b5bffeecf163e532d9ed5ecefb2"
        );
    }

    #[test]
    fn r611dj_5113b0_calls_46c930_then_46ce60() {
        let log = RefCell::new(Vec::new());
        r611dj_5113b0(
            || log.borrow_mut().push(0x46C930u32),
            || log.borrow_mut().push(0x46CE60u32),
        );
        assert_eq!(*log.borrow(), [0x46C930, 0x46CE60]);
        assert_eq!(R611DJ_CALLS[0], &[(3, 0x46C930), (8, 0x46CE60)]);
    }

    #[test]
    fn r611dj_5113d0_calls_493420_then_511210() {
        let hit = Cell::new(false);
        let got = r611dj_5113d0(
            || hit.set(true),
            || {
                assert!(hit.get());
                0x1357_2468
            },
        );
        assert_eq!(got, 0x1357_2468);
        assert_eq!(R611DJ_CALLS[1], &[(3, 0x493420), (8, 0x511210)]);
    }

    #[test]
    fn r611dj_511710_forwards_ecx_after_46cf40_to_510a10() {
        let mut seen = 0u32;
        let got = r611dj_511710(
            || 0x828F_D4,
            |ecx| {
                seen = ecx;
                0x1357u16 as i16
            },
        );
        assert_eq!(seen, 0x828F_D4);
        assert_eq!(got, 0x1357);
        assert_eq!(R611DJ_CALLS[2], &[(3, 0x46CF40), (8, 0x510A10)]);
    }

    #[test]
    fn r611dj_511720_calls_510a50_then_noop_unwind_30() {
        let log = RefCell::new(Vec::new());
        r611dj_511720(
            || log.borrow_mut().push("510A50"),
            || log.borrow_mut().push("46CF50"),
        );
        assert_eq!(*log.borrow(), ["510A50", "46CF50"]);
        assert_eq!(R611DJ_CALLS[3], &[(3, 0x510A50), (8, 0x46CF50)]);
        assert_eq!(R611DJ_46CF50_BYTES, [0x55, 0x89, 0xE5, 0x5D, 0xC3]);
    }

    #[test]
    fn r611dj_551ff0_masks_to_16_bits_and_dispatches_tables() {
        let mut t = R611Dj551ff0Tables {
            high: [0; 256],
            low: [0; 256],
            handlers: [0; 65],
        };
        t.high[0x12] = 1; // code 0x1234 -> slot 1
        t.low[0x34] = 2; // code 0x0034 -> slot 2
        t.handlers[1] = 0x1111;
        t.handlers[2] = 0x2222;

        let mut seen = Vec::new();
        assert_eq!(r611dj_551ff0(0x1234, &t, |h| seen.push(h)), 0);
        assert_eq!(seen, [0x1111]);

        seen.clear();
        assert_eq!(r611dj_551ff0(0x1234_0034, &t, |h| seen.push(h)), 0);
        assert_eq!(seen, [0x2222]);

        // slot == 0 -> the masked code is returned unchanged, no callback.
        assert_eq!(r611dj_551ff0(0x5678, &t, |_| panic!("no handler")), 0x5678);
        assert_eq!(r611dj_551ff0(0xFFFF_0000, &t, |_| panic!("no handler")), 0);

        // slot != 0 but handler == 0 -> return 0 without calling.
        t.handlers[1] = 0;
        assert_eq!(r611dj_551ff0(0x1234, &t, |_| panic!("null handler")), 0);

        // All three runtime dispatch tables are zero in 7/7 dumps.
        assert_eq!(R611DJ_A11B3C_NONZERO, [0; 7]);
        assert_eq!(R611DJ_A11C38_NONZERO, [0; 7]);
        assert_eq!(R611DJ_A11D3C_NONZERO, [0; 7]);
        assert_eq!(R611DJ_CALLS[4], &[(0, 0x54DDC0)]);
    }

    #[test]
    fn r611dj_4c6830_clears_7c3c00_and_returns_zero() {
        assert_eq!(R611DJ_7C3C00, [0; 7]);
        let mut slot = 0xDEAD_BEEF;
        assert_eq!(r611dj_4c6830(&mut slot), 0);
        assert_eq!(slot, 0);
        // mov [0x7C3C00],edx ; xor eax,eax
        assert_eq!(
            &R611DJ_CODE[5][6..14],
            &[0x89, 0x15, 0x00, 0x3C, 0x7C, 0x00, 0x31, 0xC0]
        );
    }

    #[test]
    fn r611dj_552030_pumps_until_nonzero_result() {
        let pumps = Cell::new(0u32);
        let answers = RefCell::new(vec![0, 0, 7]);
        let got = r611dj_552030(
            || pumps.set(pumps.get() + 1),
            || answers.borrow_mut().remove(0),
        );
        assert_eq!(got, 7);
        assert_eq!(pumps.get(), 3);
        // je rel8 = 0xF0 back to 0x552030.
        assert_eq!(R611DJ_CODE[6][14..16], [0x74, 0xF0]);
        assert_eq!(R611DJ_CALLS[6], &[(2, 0x54A790), (7, 0x552010)]);
    }

    #[test]
    fn r611dj_53de20_53de40_are_eax_identities() {
        assert_eq!(R611DJ_CODE[7], R611DJ_CODE[8]);
        for x in [0u32, 1, 0xDEAD_BEEF, u32::MAX] {
            assert_eq!(r611dj_53de20(x), x);
            assert_eq!(r611dj_53de40(x), x);
        }
        // mov [ebp-8],eax ; mov eax,[ebp-8] ; mov [ebp-4],eax
        assert_eq!(
            &R611DJ_CODE[7][6..15],
            &[0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC]
        );
    }

    #[test]
    fn r611dj_54a434_forwards_with_two_zero_tail_args() {
        let mut seen = (0u32, 0u32, 0u32, 0u32, 0u32, 0u32);
        let got = r611dj_54a434(0x11, 0x22, 0x33, 0x44, |a, b, c, d, e, f| {
            seen = (a, b, c, d, e, f);
            0x55
        });
        assert_eq!(seen, (0x11, 0x22, 0x33, 0x44, 0, 0));
        assert_eq!(got, 0x55);
        assert_eq!(R611DJ_CALLS[9], &[(10, 0x54A150)]);
        assert_eq!(&R611DJ_CODE[9][16..19], &[0xC2, 0x04, 0x00]);
    }

    #[test]
    fn r611dj_4b1980_adds_one_and_matches_dumped_1234() {
        assert_eq!(R611DJ_5B9304_BITS, [0x449A_4000; 7]);
        assert_eq!(f32::from_bits(R611DJ_5B9304_BITS[0]), R611DJ_5B9304_F32);
        assert_eq!(R611DJ_5B9304_F32, 1234.0);
        let mut slot = R611DJ_5B9304_F32;
        r611dj_4b1980(1233.0, &mut slot);
        assert_eq!(slot, 1234.0);
        assert_eq!(slot.to_bits(), 0x449A_4000);
        // fld [ebp+8]; fld1; faddp; fstp [0x5B9304]
        assert_eq!(
            &R611DJ_CODE[10][3..17],
            &[0xD9, 0x45, 0x08, 0xD9, 0xE8, 0xDE, 0xC1, 0xD9, 0x1D, 0x04, 0x93, 0x5B, 0x00, 0x5D]
        );
    }

    #[test]
    fn r611dj_4f72d0_calls_504898_511710_4f7160() {
        let log = RefCell::new(Vec::new());
        let got = r611dj_4f72d0(
            || log.borrow_mut().push("504898"),
            || log.borrow_mut().push("511710"),
            || {
                log.borrow_mut().push("4F7160");
                0x1357_2468
            },
        );
        assert_eq!(*log.borrow(), ["504898", "511710", "4F7160"]);
        assert_eq!(got, 0x1357_2468);
        assert_eq!(
            R611DJ_CALLS[11],
            &[(3, 0x504898), (8, 0x511710), (13, 0x4F7160)]
        );
    }

    #[test]
    fn r611dj_546ac0_creates_manual_reset_event() {
        assert_eq!(R611DJ_58F4C8[0], 0x761A_31A0);
        assert_eq!(R611DJ_58F4C8[5], 0x7673_31A0);
        let mut args = (1u32, false, false, 1u32);
        let h = r611dj_546ac0(|attrs, manual, initial, name| {
            args = (attrs, manual, initial, name);
            0x99
        });
        assert_eq!(args, (0, true, false, 0));
        assert_eq!(h, 0x99);
        // call dword ptr cs:[0x58F4C8] at offset 10.
        assert_eq!(
            &R611DJ_CODE[12][10..17],
            &[0x2E, 0xFF, 0x15, 0xC8, 0xF4, 0x58, 0x00]
        );
    }

    #[test]
    fn r611dj_566ac0_uppercases_ascii_in_place() {
        assert_eq!(R611DJ_551620_BYTES[0..4], [0x83, 0xF8, 0x61, 0x7C]);
        for c in b'a'..=b'z' {
            assert_eq!(r611dj_toupper(c), c - 32);
        }
        for c in [b'A', b'Z', b'0', b'@', b'[', b'`', b'{', 0x80, 0xFF] {
            assert_eq!(r611dj_toupper(c), c);
        }
        let mut buf = *b"aZ0~az\0tail";
        let ret = r611dj_566ac0(&mut buf);
        assert_eq!(ret, 0);
        assert_eq!(&buf[..6], b"AZ0~AZ");
        assert_eq!(buf[6], 0);
        assert_eq!(&buf[7..], b"tail");
        assert_eq!(R611DJ_CALLS[13], &[(7, 0x551620)]);
    }

    #[test]
    fn r611dj_5732d0_returns_eq_zero() {
        let mut seen = (0u32, 0u32, 0u32);
        let ret = r611dj_5732d0(0x1111, 0x2222, |a, b, c| {
            seen = (a, b, c);
            0
        });
        assert_eq!(seen, (0x1111, 0, 0x2222));
        assert_eq!(ret, 1);
        assert_eq!(r611dj_5732d0(0x1111, 0x2222, |_, _, _| -1), 0);
        assert_eq!(r611dj_5732d0(0, 0, |_, _, _| 5), 0);
        assert_eq!(R611DJ_CALLS[14], &[(3, 0x560530)]);
    }

    #[test]
    fn r611dj_4038a0_forwards_to_403430() {
        let mut seen = 0u32;
        let got = r611dj_4038a0(0x6868_1111, |a| {
            seen = a;
            0x1357_2468
        });
        assert_eq!((seen, got), (0x6868_1111, 0x1357_2468));
        assert_eq!(R611DJ_CALLS[15], &[(12, 0x403430)]);
    }

    #[test]
    fn r611dj_438230_stores_dumped_7c3d3c() {
        assert_eq!(R611DJ_7C3D3C, [0; 7]);
        let mut slot = R611DJ_7C3D3C[0];
        assert_eq!(r611dj_438230(0xDEAD_BEEF, &mut slot), 0xDEAD_BEEF);
        assert_eq!(slot, 0xDEAD_BEEF);
        // mov [0x7C3D3C],eax
        assert_eq!(&R611DJ_CODE[16][12..17], &[0xA3, 0x3C, 0x3D, 0x7C, 0x00]);
    }

    #[test]
    fn r611dj_472980_passes_address_of_local_copy() {
        let mut got_ptr = 0u32;
        let mut got_val = 0u32;
        let got = r611dj_472980(0xCAFE_BABE, |p| {
            got_ptr = p as *const u32 as u32;
            got_val = *p;
            0x77
        });
        assert_eq!(got_val, 0xCAFE_BABE);
        assert_ne!(got_ptr, 0);
        assert_eq!(got, 0x77);
        // lea eax,[ebp-4]; call 0x472940
        assert_eq!(
            &R611DJ_CODE[17][9..17],
            &[0x8D, 0x45, 0xFC, 0xE8, 0xAF, 0xFF, 0xFF, 0xFF]
        );
    }

    #[test]
    fn r611dj_4739e0_forwards_to_452030() {
        let mut seen = 0u32;
        let got = r611dj_4739e0(0x6868_1111, |a| {
            seen = a;
            3
        });
        assert_eq!((seen, got), (0x6868_1111, 3));
        assert_eq!(R611DJ_CALLS[18], &[(12, 0x452030)]);
    }

    #[test]
    fn r611dj_492520_stores_dumped_729438() {
        assert_eq!(R611DJ_729438, [0; 7]);
        let mut slot = 0xFFFF_FFFF;
        assert_eq!(r611dj_492520(0x1234_5678, &mut slot), 0x1234_5678);
        assert_eq!(slot, 0x1234_5678);
        assert_eq!(&R611DJ_CODE[19][12..17], &[0xA3, 0x38, 0x94, 0x72, 0x00]);
    }

    #[test]
    fn r611dj_4ecfd0_4ed0c0_store_dumped_globals() {
        assert_eq!(R611DJ_823C8C, [0x0046_90D0; 7]);
        assert_eq!(R611DJ_823C90, [0; 7]);
        let mut slot_a = R611DJ_823C8C[0];
        let mut slot_b = R611DJ_823C90[0];
        assert_eq!(r611dj_4ecfd0(0x1111_2222, &mut slot_a), 0x1111_2222);
        assert_eq!(slot_a, 0x1111_2222);
        assert_eq!(r611dj_4ed0c0(0x3333_4444, &mut slot_b), 0x3333_4444);
        assert_eq!(slot_b, 0x3333_4444);
        assert_eq!(&R611DJ_CODE[20][12..17], &[0xA3, 0x8C, 0x3C, 0x82, 0x00]);
        assert_eq!(&R611DJ_CODE[21][12..17], &[0xA3, 0x90, 0x3C, 0x82, 0x00]);
    }

    #[test]
    fn r611dj_4f7a20_creates_named_mutex_and_stores_handle() {
        assert_eq!(R611DJ_59A5A8_NAME, b"NFS4_RUNNING_MUTEX\0");
        assert_eq!(R611DJ_825814, [964, 408, 392, 396, 424, 380, 380]);
        assert_eq!(R611DJ_58F4D4[0], 0x761A_31E0);
        assert_eq!(R611DJ_58F4D4[5], 0x7673_31E0);
        let mut seen = (1u32, true, Vec::new());
        let mut slot = 0u32;
        let h = r611dj_4f7a20(
            |attrs, inherit, name| {
                seen = (attrs, inherit, name.to_vec());
                0x1BC
            },
            &mut slot,
        );
        assert_eq!(seen.0, 0);
        assert_eq!(seen.1, false);
        assert_eq!(seen.2, b"NFS4_RUNNING_MUTEX\0");
        assert_eq!(slot, 0x1BC);
        assert_eq!(h, 0x1BC);
        // push 0x59A5A8; push 0; push 0; call dword ptr [0x58F4D4]; mov [0x825814],eax
        assert_eq!(
            &R611DJ_CODE[22][0..15],
            &[
                0x68, 0xA8, 0xA5, 0x59, 0x00, 0x6A, 0x00, 0x6A, 0x00, 0xFF, 0x15, 0xD4, 0xF4, 0x58,
                0x00
            ]
        );
        assert_eq!(
            &R611DJ_CODE[22][15..21],
            &[0xA3, 0x14, 0x58, 0x82, 0x00, 0xC3]
        );
    }

    #[test]
    fn r611dj_55bfe0_snapshots_9ed65c_before_first_call() {
        assert_eq!(R611DJ_9ED65C, [0; 7]);
        let global = Cell::new(0x1234_5678u32);
        let got = r611dj_55bfe0(
            global.get(),
            || global.set(0x9ABC_DEF0),
            |arg| {
                assert_eq!(arg, 0x1234_5678);
                7
            },
        );
        assert_eq!(got, 7);
        assert_eq!(global.get(), 0x9ABC_DEF0);
        assert_eq!(R611DJ_CALLS[23], &[(7, 0x54F100), (14, 0x55C450)]);
        assert_eq!(
            &R611DJ_CODE[23][1..7],
            &[0x8B, 0x15, 0x5C, 0xD6, 0x9E, 0x00]
        );
    }

    #[test]
    fn r611dj_410270_4c2ca0_zero_buffers_via_memset_wrapper() {
        assert_eq!(R611DJ_5CCB48_NONZERO, [2, 2, 2, 2, 2, 0, 2]);
        assert_eq!(R611DJ_741D88_NONZERO, [12, 12, 12, 12, 12, 0, 12]);
        let mut b = [0xAAu8; 0x50];
        r611dj_410270(&mut b);
        assert!(b[..0x4C].iter().all(|&x| x == 0));
        assert!(b[0x4C..].iter().all(|&x| x == 0xAA));
        let mut c = vec![0x55u8; 0x420];
        r611dj_4c2ca0(&mut c);
        assert!(c[..0x400].iter().all(|&x| x == 0));
        assert!(c[0x400..].iter().all(|&x| x == 0x55));
        // edx=0x4C; eax=0x5CCB48; call 0x547C8C
        assert_eq!(
            &R611DJ_CODE[24][4..19],
            &[
                0xBA, 0x4C, 0x00, 0x00, 0x00, 0xB8, 0x48, 0xCB, 0x5C, 0x00, 0xE8, 0x09, 0x7A, 0x13,
                0x00
            ]
        );
        // edx=0x400; eax=0x741D88; call 0x547C8C
        assert_eq!(
            &R611DJ_CODE[27][4..19],
            &[
                0xBA, 0x00, 0x04, 0x00, 0x00, 0xB8, 0x88, 0x1D, 0x74, 0x00, 0xE8, 0xD9, 0x4F, 0x08,
                0x00
            ]
        );
        assert_eq!(R611DJ_CALLS[24], &[(14, 0x547C8C)]);
        assert_eq!(R611DJ_CALLS[27], &[(14, 0x547C8C)]);
    }

    #[test]
    fn r611dj_438ba0_calls_438b30_437e80_41e6f0() {
        let log = RefCell::new(Vec::new());
        let arg = Cell::new(1u32);
        let got = r611dj_438ba0(
            || log.borrow_mut().push("438B30"),
            |a| {
                arg.set(a);
                log.borrow_mut().push("437E80");
            },
            || {
                log.borrow_mut().push("41E6F0");
                0x321
            },
        );
        assert_eq!(*log.borrow(), ["438B30", "437E80", "41E6F0"]);
        assert_eq!(arg.get(), 0);
        assert_eq!(got, 0x321);
        assert_eq!(
            R611DJ_CALLS[25],
            &[(3, 0x438B30), (10, 0x437E80), (15, 0x41E6F0)]
        );
    }

    #[test]
    fn r611dj_452260_reads_bit1_at_offset_18() {
        assert_eq!(
            r611dj_452260(0x1000, |addr| {
                assert_eq!(addr, 0x1018);
                0xFFFF_FFFF
            }),
            2
        );
        assert_eq!(r611dj_452260(0x1000, |_| 1), 0);
        assert_eq!(r611dj_452260(0x1000, |_| 3), 2);
        assert_eq!(
            &R611DJ_CODE[26][12..18],
            &[0x8B, 0x40, 0x18, 0x83, 0xE0, 0x02]
        );
    }
}
