//! Round 614 Batch EH -- dump-numeric alignment of 28 tiny functions (27..30 B).
//!
//! Code bytes, relative branch targets and observed globals come from the seven
//! sparse read-only dumps (`pairfinal`, `gstatecheck`, `gstatecheck2`,
//! `inputlive`, `inputlive2`, `dialog`, `pause`) via
//! `tools/research/dump_align_kit.py`, which maps VAs through each
//! `*.full.bin.ranges.json` sidecar.  No image-derived signal is used.
//! All 28 bodies are byte-identical in 7/7 dumps.  Each function has callers=0
//! in `docs/data/function_inventory.json` (indirect/dead entries), so every
//! translation is anchored on the dumped bytes, the relative branch targets,
//! and the observed dump slots.
//!
//! | EA | size | function | dump-disassembly semantics |
//! |---|---|---|---|
//! | 0x004A31E0 | 27 | `sub_4A31E0` | stack frame + dead local inc; `xor eax,eax; ret` -> 0 |
//! | 0x004AF780 | 27 | `sub_4AF780` | identical body -> 0 |
//! | 0x00505460 | 27 | `sub_505460` | identical body -> 0 |
//! | 0x00506380 | 27 | `sub_506380` | identical body -> 0 |
//! | 0x00506450 | 27 | `sub_506450` | identical body -> 0 |
//! | 0x00557950 | 27 | `sub_557950` | `[a1+0x4c]!=0 && [[a1+0x50]+0xa4]!=0` -> 1 else 0 |
//! | 0x00557970 | 27 | `sub_557970` | virtual slot +0x48; nonzero -> zero-extended `word_5C57C0`, else 0 |
//! | 0x00557990 | 27 | `sub_557990` | virtual slot +0x4c result * `(u16)word_5C57C0` |
//! | 0x0055CEC0 | 27 | `sub_55CEC0` | `(byte[a1+0x11]<<24) | (([a1+4]>>5) & 0xFFFFFF)` |
//! | 0x00451340 | 28 | `sub_451340` | `sub_450D70(5, a1, a2)` |
//! | 0x00451360 | 28 | `sub_451360` | `sub_450D70(6, a1, a2)` |
//! | 0x00549D64 | 28 | `sub_549D64` | `sub_52E200([dword_9E6FC4[*(u8*)(a1-12)]+4], a1-12)` |
//! | 0x00551B90 | 28 | `sub_551B90` | unpack `[a1+0xc]` into ebx/edx two sign-extended 12-bit fields; call `sub_551B00` |
//! | 0x00551DC0 | 28 | `sub_551DC0` | same unpack; call `sub_551D10` |
//! | 0x00551E00 | 28 | `sub_551E00` | same unpack; call `sub_551D10` |
//! | 0x00557C30 | 28 | `sub_557C30` | `strncpy_(a1+0x3c, a2, 0x30)`; `sub_557E40(eax=[a1+0x1c], ecx=a1)` |
//! | 0x005592D0 | 28 | `sub_5592D0` | if a2!=0 `word[a2+0x2c]=1`; call `sub_557390(eax=a2, edx=&unk_5C582C, ebx=0, stack=a1)` |
//! | 0x004676A0 | 29 | `sub_4676A0` | if `dword_68603C!=0` call it with eax=0x684A28 else 0 |
//! | 0x00551110 | 29 | `sub_551110` | loop: slot +0x34(a1,2)&0xFFFF; retry while ==0x021C; else return |
//! | 0x00459DD0 | 30 | `sub_459DD0` | noreturn: `dword_6813C0=sub_5469B0(); loop{sub_546A20(slot); sub_4DF090();}` |
//! | 0x00497C40 | 30 | `sub_497C40` | stack frame + dead local inc; `mov eax,10; ret` -> 10 |
//! | 0x004A8000 | 30 | `sub_4A8000` | same; `mov eax,-3; ret` -> -3 |
//! | 0x00517220 | 30 | `sub_517220` | noreturn: `dword_8535BC=sub_5469B0(); loop{sub_546A20(slot); sub_517400();}` |
//! | 0x00541D30 | 30 | `sub_541D30` | `sub_52AD90(); return a1` |
//! | 0x00553C00 | 30 | `sub_553C00` | save/zero `dword_5C39B0`; `sub_553B30(a1,a2)`; restore |
//! | 0x00555380 | 30 | `sub_555380` | save/zero `dword_5C39B0`; `sub_555300(a1,a2)`; restore |
//! | 0x0056983C | 30 | `sub_56983C` | if `dword_5C6CE0!=0` { r=`nfree_(slot)`; `slot=0`; } return r / unchanged eax |
//! | 0x0057B2C0 | 30 | `sub_57B2C0` | `[a1+8]=a2`; `[a1+0xC]=a3`; `*a3=0x57B2DE`; return saved entry eax |
//!
//! Total direct flow sites in the 28 bodies: 19 `call rel32`, 2 `jmp rel8` (`EB EF`),
//! 7 `jcc rel8` (6 `je` and 1 `jne`).  `R614EH_CALLS` / `R614EH_TAILS` /
//! `R614EH_BRANCHES` hold only direct flow; the two indirect calls
//! (`sub_4676A0` `[0x68603C]`, `sub_551110` `[eax+0x34]`) are exercised in
//! their dedicated tests and appear in `R614EH_CODE`.

#![allow(dead_code)]

pub const R614EH_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

/// Entry EA of each of the 28 bodies, in ledger order.
pub const R614EH_EAS: [u32; 28] = [
    0x004A31E0, 0x004AF780, 0x00505460, 0x00506380, 0x00506450, 0x00557950, 0x00557970, 0x00557990,
    0x0055CEC0, 0x00451340, 0x00451360, 0x00549D64, 0x00551B90, 0x00551DC0, 0x00551E00, 0x00557C30,
    0x005592D0, 0x004676A0, 0x00551110, 0x00459DD0, 0x00497C40, 0x004A8000, 0x00517220, 0x00541D30,
    0x00553C00, 0x00555380, 0x0056983C, 0x0057B2C0,
];

/// Body size in bytes (27..30).
pub const R614EH_SIZES: [u16; 28] = [
    27, 27, 27, 27, 27, 27, 27, 27, 27, 28, 28, 28, 28, 28, 28, 28, 28, 29, 29, 30, 30, 30, 30, 30,
    30, 30, 30, 30,
];

/// SHA-256 of the dumped code bytes (identical in 7/7 dumps).
pub const R614EH_CODE_SHA256: [&str; 28] = [
    "773d50cc09ce478f042a492c7ba1647bb75acaa0b45f12f18c1c98e1e45ddfbb",
    "773d50cc09ce478f042a492c7ba1647bb75acaa0b45f12f18c1c98e1e45ddfbb",
    "773d50cc09ce478f042a492c7ba1647bb75acaa0b45f12f18c1c98e1e45ddfbb",
    "773d50cc09ce478f042a492c7ba1647bb75acaa0b45f12f18c1c98e1e45ddfbb",
    "773d50cc09ce478f042a492c7ba1647bb75acaa0b45f12f18c1c98e1e45ddfbb",
    "a42f689b28d95b35e9b2390f3eefe11f8a1a3e82ea28cb090e8164f1b31bd427",
    "033199200c761d98a00a228790b8198b475c77217009d402bc9402f12cd15069",
    "e727bdddbad1339c554f2215f8dc7b971f3e28be1e11a5e0f48de17b5c6afb00",
    "c32f72c8a56ef878969765d78230b894682237a58495712e929bf5e7e94a57a9",
    "69cde7d5867f0f331e44aa07097a924d9bbc70356a491151c0ae15384b2130be",
    "deaf08ff0db8590be5fbe5e06a10b8c2ce87f67f0c2758d1afd79738ea7e8de6",
    "327b4cd6266e2d4fd595c75f1dfecfd9aa6db4a48cba0cd5097cbbc4d63bb5d5",
    "258afdf01099aa702b662f5c58df4c13955746e0542eb11d15185bb4327ab962",
    "72f29e6ca64346f463d00e10532d850f57a39e13d398f4b77104a591b24acc70",
    "1dd125be900a2dae08756f3e177df9d74b4e44a7f8a57e02aa51ac6ad8601525",
    "071f56c4228196bcbc2cf13c6b2b6a3194bda1489e90f1d51994fd956f16e673",
    "5e72ca9f92202b66e5e609c1d4f8b1a4d606f9b92103d40851e73440abf88159",
    "8341c0c53edcc4a0b3fb7811bcbc3df41905e3ce3d6f8d2c4f10678ee4e2ab40",
    "8fd8f55c840fd15a3d5a3acc755fbcd1cb31a2672b7f5f8d8522135ab84668c5",
    "2aa7f6ea53120777e826665577a8f53c0934787c439dcab3a6ae4da3fd589d28",
    "8cd256cf0e84a844cbd67df6a84dccf4202b3629c99c907ab3e390571a9d37de",
    "548c5c907b488adad19d5bf6e856e0f1c75396caeeb41e493afb2855c6149961",
    "2cf2a28ffe960df6296951b30b1a8f672409c5d0a6baa4e99672721961207785",
    "96980c6cea7aa210aab79760d9f48aa76c7ecb5874cda02ad18957117435534b",
    "849af95b41e46f03ec2e0e3f833014af9ae1fd853a0cabc216bb34b923cc6128",
    "41b2ced2afd8d892a0ae2740e6a4559d7043a83a3b93d3575c19578bb6c543d5",
    "55ff4f5a862a8efca8206c7e16b73038f2e4718e899482b99eba2bac13a52de7",
    "404d259f7a1079ad1d8f2b08660b29c3e31248d337eda67415a43b095c845d62",
];

/// FNV-1a 64 of the dumped code bytes (identical in 7/7 dumps).
pub const R614EH_CODE_FNV64: [u64; 28] = [
    0xC914DDC5944C9AE9,
    0xC914DDC5944C9AE9,
    0xC914DDC5944C9AE9,
    0xC914DDC5944C9AE9,
    0xC914DDC5944C9AE9,
    0x1492A6D8375AC300,
    0xCAA54A50D7F2BE3C,
    0x49C07DBAC726C102,
    0x9EC3413F628DB3D9,
    0xF496FEFF5AEFCF56,
    0xA1372D09CBFA30D6,
    0x14FFA1AE5E0991D9,
    0xA719206E682FAF4E,
    0x47C1810961F2062E,
    0x9E052FF079A48F9B,
    0x2CF0D7C24225FDB8,
    0x642A2490F966468E,
    0x98619FECB0907D78,
    0x78DEE9B5E989FECE,
    0x1FC2086EDBC74A52,
    0xDF1E1AE3A45C92C8,
    0x6C199B8437F1FEBC,
    0x98556CE6509084AA,
    0xC1217ADD413D34D3,
    0x4933669DC1B84B51,
    0x2A1E502488D03FE1,
    0x08F6A5F0AA1496B4,
    0xE86D5E5E8BB1719D,
];

/// The dumped code bytes at each EA (`pairfinal`; identical in all 7 dumps).
pub const R614EH_CODE: [&[u8]; 28] = [
    // sub_4A31E0
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    // sub_4AF780
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    // sub_505460
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    // sub_506380
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    // sub_506450
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    // sub_557950
    &[
        0x83, 0x78, 0x4C, 0x00, 0x74, 0x12, 0x8B, 0x40, 0x50, 0x83, 0xB8, 0xA4, 0x00, 0x00, 0x00,
        0x00, 0x74, 0x06, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xC3, 0x31, 0xC0, 0xC3,
    ],
    // sub_557970
    &[
        0x52, 0x8B, 0x40, 0x50, 0x8B, 0x50, 0x0C, 0x8B, 0x40, 0x10, 0xFF, 0x52, 0x48, 0x85, 0xC0,
        0x74, 0x08, 0x31, 0xC0, 0x66, 0xA1, 0xC0, 0x57, 0x5C, 0x00, 0x5A, 0xC3,
    ],
    // sub_557990
    &[
        0x52, 0x8B, 0x40, 0x50, 0x8B, 0x50, 0x0C, 0x8B, 0x40, 0x10, 0xFF, 0x52, 0x4C, 0x31, 0xD2,
        0x66, 0x8B, 0x15, 0xC0, 0x57, 0x5C, 0x00, 0x0F, 0xAF, 0xC2, 0x5A, 0xC3,
    ],
    // sub_55CEC0
    &[
        0x51, 0x89, 0xC1, 0x31, 0xC0, 0x8A, 0x41, 0x11, 0x8B, 0x49, 0x04, 0xC1, 0xF9, 0x05, 0xC1,
        0xE0, 0x18, 0x81, 0xE1, 0xFF, 0xFF, 0xFF, 0x00, 0x09, 0xC8, 0x59, 0xC3,
    ],
    // sub_451340
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x55, 0xFC, 0xB8, 0x05,
        0x00, 0x00, 0x00, 0xE8, 0x19, 0xFA, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    // sub_451360
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x55, 0xFC, 0xB8, 0x06,
        0x00, 0x00, 0x00, 0xE8, 0xF9, 0xF9, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    // sub_549D64
    &[
        0x52, 0x8D, 0x50, 0xF4, 0x8B, 0x02, 0x25, 0xFF, 0x00, 0x00, 0x00, 0x8B, 0x04, 0x85, 0xC4,
        0x6F, 0x9E, 0x00, 0x8B, 0x40, 0x04, 0xE8, 0x82, 0x44, 0xFE, 0xFF, 0x5A, 0xC3,
    ],
    // sub_551B90
    &[
        0x53, 0x52, 0x8B, 0x58, 0x0C, 0x8B, 0x50, 0x0C, 0xC1, 0xE3, 0x04, 0xC1, 0xE2, 0x14, 0xC1,
        0xFB, 0x14, 0xC1, 0xFA, 0x14, 0xE8, 0x57, 0xFF, 0xFF, 0xFF, 0x5A, 0x5B, 0xC3,
    ],
    // sub_551DC0
    &[
        0x53, 0x52, 0x8B, 0x58, 0x0C, 0x8B, 0x50, 0x0C, 0xC1, 0xE3, 0x04, 0xC1, 0xE2, 0x14, 0xC1,
        0xFB, 0x14, 0xC1, 0xFA, 0x14, 0xE8, 0x37, 0xFF, 0xFF, 0xFF, 0x5A, 0x5B, 0xC3,
    ],
    // sub_551E00
    &[
        0x53, 0x52, 0x8B, 0x58, 0x0C, 0x8B, 0x50, 0x0C, 0xC1, 0xE3, 0x04, 0xC1, 0xE2, 0x14, 0xC1,
        0xFB, 0x14, 0xC1, 0xFA, 0x14, 0xE8, 0xF7, 0xFE, 0xFF, 0xFF, 0x5A, 0x5B, 0xC3,
    ],
    // sub_557C30
    &[
        0x53, 0x51, 0x89, 0xC1, 0xBB, 0x30, 0x00, 0x00, 0x00, 0x83, 0xC0, 0x3C, 0xE8, 0xDF, 0x53,
        0xFF, 0xFF, 0x8B, 0x41, 0x1C, 0xE8, 0xF7, 0x01, 0x00, 0x00, 0x59, 0x5B, 0xC3,
    ],
    // sub_5592D0
    &[
        0x89, 0xD0, 0x85, 0xD2, 0x74, 0x06, 0x66, 0xC7, 0x42, 0x2C, 0x01, 0x00, 0xBA, 0x2C, 0x58,
        0x5C, 0x00, 0x51, 0x89, 0xD9, 0x31, 0xDB, 0xE8, 0xA5, 0xE0, 0xFF, 0xFF, 0xC3,
    ],
    // sub_4676A0
    &[
        0x55, 0x89, 0xE5, 0x83, 0x3D, 0x3C, 0x60, 0x68, 0x00, 0x00, 0x75, 0x04, 0x31, 0xC0, 0x5D,
        0xC3, 0xB8, 0x28, 0x4A, 0x68, 0x00, 0xFF, 0x15, 0x3C, 0x60, 0x68, 0x00, 0x5D, 0xC3,
    ],
    // sub_551110
    &[
        0x53, 0x51, 0x52, 0x89, 0xC3, 0x6A, 0x02, 0x8B, 0x03, 0x53, 0xFF, 0x50, 0x34, 0x25, 0xFF,
        0xFF, 0x00, 0x00, 0x3D, 0x1C, 0x02, 0x76, 0x88, 0x74, 0xEC, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    // sub_459DD0
    &[
        0x55, 0x89, 0xE5, 0xE8, 0xD8, 0xCB, 0x0E, 0x00, 0xA3, 0xC0, 0x13, 0x68, 0x00, 0xA1, 0xC0,
        0x13, 0x68, 0x00, 0xE8, 0x39, 0xCC, 0x0E, 0x00, 0xE8, 0xA4, 0x52, 0x08, 0x00, 0xEB, 0xEF,
    ],
    // sub_497C40
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0xB8, 0x0A, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    // sub_4A8000
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0xB8, 0xFD, 0xFF, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    // sub_517220
    &[
        0x55, 0x89, 0xE5, 0xE8, 0x88, 0xF7, 0x02, 0x00, 0xA3, 0xBC, 0x35, 0x85, 0x00, 0xA1, 0xBC,
        0x35, 0x85, 0x00, 0xE8, 0xE9, 0xF7, 0x02, 0x00, 0xE8, 0xC4, 0x01, 0x00, 0x00, 0xEB, 0xEF,
    ],
    // sub_541D30
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xE8, 0x52, 0x90, 0xFE, 0xFF, 0x8B,
        0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    // sub_553C00
    &[
        0x53, 0x51, 0x31, 0xDB, 0x8B, 0x0D, 0xB0, 0x39, 0x5C, 0x00, 0x89, 0x1D, 0xB0, 0x39, 0x5C,
        0x00, 0xE8, 0x1B, 0xFF, 0xFF, 0xFF, 0x89, 0x0D, 0xB0, 0x39, 0x5C, 0x00, 0x59, 0x5B, 0xC3,
    ],
    // sub_555380
    &[
        0x53, 0x51, 0x31, 0xDB, 0x8B, 0x0D, 0xB0, 0x39, 0x5C, 0x00, 0x89, 0x1D, 0xB0, 0x39, 0x5C,
        0x00, 0xE8, 0x6B, 0xFF, 0xFF, 0xFF, 0x89, 0x0D, 0xB0, 0x39, 0x5C, 0x00, 0x59, 0x5B, 0xC3,
    ],
    // sub_56983C
    &[
        0x53, 0x52, 0x8B, 0x15, 0xE0, 0x6C, 0x5C, 0x00, 0x85, 0xD2, 0x74, 0x0F, 0x89, 0xD0, 0x31,
        0xDB, 0xE8, 0xEF, 0xC4, 0xFD, 0xFF, 0x89, 0x1D, 0xE0, 0x6C, 0x5C, 0x00, 0x5A, 0x5B, 0xC3,
    ],
    // sub_57B2C0
    &[
        0x55, 0x8B, 0xEC, 0x50, 0x56, 0x8B, 0x75, 0x08, 0x8B, 0x45, 0x0C, 0x89, 0x46, 0x08, 0x8B,
        0x45, 0x10, 0x89, 0x46, 0x0C, 0xC7, 0x00, 0xDE, 0xB2, 0x57, 0x00, 0x5E, 0x58, 0xC9, 0xC3,
    ],
];

/// Direct `call rel32` instructions as `(offset-in-body, target)`.
pub const R614EH_CALLS: [&[(u8, u32)]; 28] = [
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[(18, 0x00450D70)],
    &[(18, 0x00450D70)],
    &[(21, 0x0052E200)],
    &[(20, 0x00551B00)],
    &[(20, 0x00551D10)],
    &[(20, 0x00551D10)],
    &[(12, 0x0054D020), (20, 0x00557E40)],
    &[(22, 0x00557390)],
    &[],
    &[],
    &[(3, 0x005469B0), (18, 0x00546A20), (23, 0x004DF090)],
    &[],
    &[],
    &[(3, 0x005469B0), (18, 0x00546A20), (23, 0x00517400)],
    &[(9, 0x0052AD90)],
    &[(16, 0x00553B30)],
    &[(16, 0x00555300)],
    &[(16, 0x00545D40)],
    &[],
];

/// Unconditional `jmp` instructions as `(offset-in-body, target)` (EB rel8 here).
pub const R614EH_TAILS: [&[(u8, u32)]; 28] = [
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
    &[],
    &[(28, 0x00459DDD)],
    &[],
    &[],
    &[(28, 0x0051722D)],
    &[],
    &[],
    &[],
    &[],
    &[],
];

/// Conditional `jcc rel8` targets as `(offset-in-body, target)`.
pub const R614EH_BRANCHES: [&[(u8, u32)]; 28] = [
    &[],
    &[],
    &[],
    &[],
    &[],
    &[(4, 0x00557968), (16, 0x00557968)],
    &[(15, 0x00557989)],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[(4, 0x005592DC)],
    &[(10, 0x004676B0)],
    &[(23, 0x00551115)],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[(10, 0x00569857)],
    &[],
];

// ---------------------------------------------------------------------------
// Dump-observed globals and byte windows (7 values in R614EH_DUMPS order).
// ---------------------------------------------------------------------------

/// `word_5C57C0` at 0x005C57C0 (u16): 7/7 dumps = 258 (0x0102).
pub const R614EH_WORD_5C57C0: [u16; 7] = [0x0102, 0x0102, 0x0102, 0x0102, 0x0102, 0x0102, 0x0102];

/// `dword_5C39B0` at 0x005C39B0 (u32): 7/7 dumps = 1.
pub const R614EH_DWORD_5C39B0: [u32; 7] = [
    0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
];

/// `dword_5C6CE0` at 0x005C6CE0 (u32): live heap-block pointers, one per dump.
pub const R614EH_DWORD_5C6CE0: [u32; 7] = [
    0x001C7AA0, 0x001E7848, 0x001E7848, 0x001F7830, 0x001E7830, 0x001F7760, 0x001E7770,
];

/// `dword_6813C0` at 0x006813C0 (u32): 7 dump values.
pub const R614EH_DWORD_6813C0: [u32; 7] = [
    0x00000DB8, 0x00000D1C, 0x00000D1C, 0x00000D1C, 0x00000D1C, 0x00000CF0, 0x00000D40,
];

/// `dword_8535BC` at 0x008535BC (u32): 7/7 dumps = 0.
pub const R614EH_DWORD_8535BC: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

/// `dword_68603C` at 0x0068603C (u32): 7/7 dumps = 0.
pub const R614EH_DWORD_68603C: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

/// 16 bytes at 0x00684A28 (argument area of `sub_4676A0`).
pub const R614EH_BYTES_684A28_16: [[u8; 16]; 7] = [
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00,
    ],
];

/// 16 bytes at 0x005C582C (`unk_5C582C` passed by `sub_5592D0`).
pub const R614EH_BYTES_5C582C_16: [[u8; 16]; 7] = [
    [
        0x01, 0x00, 0x00, 0x00, 0x40, 0x8C, 0x55, 0x00, 0xF0, 0x8F, 0x55, 0x00, 0xC0, 0x90, 0x55,
        0x00,
    ],
    [
        0x01, 0x00, 0x00, 0x00, 0x40, 0x8C, 0x55, 0x00, 0xF0, 0x8F, 0x55, 0x00, 0xC0, 0x90, 0x55,
        0x00,
    ],
    [
        0x01, 0x00, 0x00, 0x00, 0x40, 0x8C, 0x55, 0x00, 0xF0, 0x8F, 0x55, 0x00, 0xC0, 0x90, 0x55,
        0x00,
    ],
    [
        0x01, 0x00, 0x00, 0x00, 0x40, 0x8C, 0x55, 0x00, 0xF0, 0x8F, 0x55, 0x00, 0xC0, 0x90, 0x55,
        0x00,
    ],
    [
        0x01, 0x00, 0x00, 0x00, 0x40, 0x8C, 0x55, 0x00, 0xF0, 0x8F, 0x55, 0x00, 0xC0, 0x90, 0x55,
        0x00,
    ],
    [
        0x01, 0x00, 0x00, 0x00, 0x40, 0x8C, 0x55, 0x00, 0xF0, 0x8F, 0x55, 0x00, 0xC0, 0x90, 0x55,
        0x00,
    ],
    [
        0x01, 0x00, 0x00, 0x00, 0x40, 0x8C, 0x55, 0x00, 0xF0, 0x8F, 0x55, 0x00, 0xC0, 0x90, 0x55,
        0x00,
    ],
];

/// 16 bytes at 0x0057B2DE (code pointer stored by `sub_57B2C0`).
pub const R614EH_BYTES_57B2DE_16: [[u8; 16]; 7] = [
    [
        0x55, 0x8B, 0xEC, 0x50, 0x53, 0x51, 0x56, 0x8B, 0x75, 0x08, 0x8B, 0x4E, 0x08, 0x8B, 0x45,
        0x0C,
    ],
    [
        0x55, 0x8B, 0xEC, 0x50, 0x53, 0x51, 0x56, 0x8B, 0x75, 0x08, 0x8B, 0x4E, 0x08, 0x8B, 0x45,
        0x0C,
    ],
    [
        0x55, 0x8B, 0xEC, 0x50, 0x53, 0x51, 0x56, 0x8B, 0x75, 0x08, 0x8B, 0x4E, 0x08, 0x8B, 0x45,
        0x0C,
    ],
    [
        0x55, 0x8B, 0xEC, 0x50, 0x53, 0x51, 0x56, 0x8B, 0x75, 0x08, 0x8B, 0x4E, 0x08, 0x8B, 0x45,
        0x0C,
    ],
    [
        0x55, 0x8B, 0xEC, 0x50, 0x53, 0x51, 0x56, 0x8B, 0x75, 0x08, 0x8B, 0x4E, 0x08, 0x8B, 0x45,
        0x0C,
    ],
    [
        0x55, 0x8B, 0xEC, 0x50, 0x53, 0x51, 0x56, 0x8B, 0x75, 0x08, 0x8B, 0x4E, 0x08, 0x8B, 0x45,
        0x0C,
    ],
    [
        0x55, 0x8B, 0xEC, 0x50, 0x53, 0x51, 0x56, 0x8B, 0x75, 0x08, 0x8B, 0x4E, 0x08, 0x8B, 0x45,
        0x0C,
    ],
];

/// First 16 dwords of the table at 0x009E6FC4; only entry 0 is nonzero in 7/7 dumps.
pub const R614EH_TABLE_9E6FC4_16: [[u32; 16]; 7] = [
    [
        0x0536E760, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000,
    ],
    [
        0x029DE760, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000,
    ],
    [
        0x02A8E760, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000,
    ],
    [
        0x029FE760, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000,
    ],
    [
        0x029DE760, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000,
    ],
    [
        0x029DE760, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000,
    ],
    [
        0x0295E760, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000,
    ],
];

/// `dword_9E6FC4[0]` (the pointer entry used by tag 0) in each dump.
pub const R614EH_TABLE_9E6FC4_PTR0: [u32; 7] = [
    0x0536E760, 0x029DE760, 0x02A8E760, 0x029FE760, 0x029DE760, 0x029DE760, 0x0295E760,
];

/// `dword[dword_9E6FC4[0] + 4]` (the eax value loaded by `sub_549D64` for tag 0).
pub const R614EH_TABLE_9E6FC4_PTR0_PLUS4: [u32; 7] = [
    0x05371328, 0x029E1328, 0x02A91328, 0x02A01328, 0x029E1328, 0x029E1328, 0x02961328,
];

/// First 8 bytes at `dword_9E6FC4[0]` in each dump (mapped read-only heap block).
pub const R614EH_TABLE_9E6FC4_PTR0_HEAD8: [[u8; 8]; 7] = [
    [0xB0, 0xE7, 0x36, 0x05, 0x28, 0x13, 0x37, 0x05],
    [0xB0, 0xE7, 0x9D, 0x02, 0x28, 0x13, 0x9E, 0x02],
    [0xB0, 0xE7, 0xA8, 0x02, 0x28, 0x13, 0xA9, 0x02],
    [0xB0, 0xE7, 0x9F, 0x02, 0x28, 0x13, 0xA0, 0x02],
    [0xB0, 0xE7, 0x9D, 0x02, 0x28, 0x13, 0x9E, 0x02],
    [0xB0, 0xE7, 0x9D, 0x02, 0x28, 0x13, 0x9E, 0x02],
    [0xB0, 0xE7, 0x95, 0x02, 0x28, 0x13, 0x96, 0x02],
];

/// First 8 bytes of the heap block behind `dword_5C6CE0` in each dump.
pub const R614EH_BLOCKS_5C6CE0_HEAD8: [[u8; 8]; 7] = [
    [0xB8, 0x03, 0x00, 0x00, 0xBC, 0x03, 0x00, 0x00],
    [0xF8, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00],
    [0x00, 0x01, 0x00, 0x00, 0x08, 0x01, 0x00, 0x00],
    [0x90, 0x01, 0x00, 0x00, 0x98, 0x01, 0x00, 0x00],
    [0x98, 0x01, 0x00, 0x00, 0xA0, 0x01, 0x00, 0x00],
    [0x04, 0x03, 0x00, 0x00, 0xE8, 0x02, 0x00, 0x00],
    [0x28, 0x03, 0x00, 0x00, 0x44, 0x03, 0x00, 0x00],
];

// ---------------------------------------------------------------------------
// Relative-branch decoding and FNV-1a helpers (used by the code-byte test).
// ---------------------------------------------------------------------------

/// FNV-1a 64 over the dumped body bytes (matches `R614EH_CODE_FNV64`).
pub fn r614eh_fnv64(bytes: &[u8]) -> u64 {
    let mut h = 0xCBF2_9CE4_8422_2325u64;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

/// Decode a `rel32` at `off + 1..off + 5` relative to the end of the instruction.
pub fn r614eh_rel32(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let bytes = code.get(off + 1..off + 5)?;
    let rel = i32::from_le_bytes(bytes.try_into().ok()?);
    Some(ea.wrapping_add(off as u32 + 5).wrapping_add(rel as u32))
}

/// Decode a `rel8` at `off + 1` relative to the end of the 2-byte instruction.
pub fn r614eh_rel8(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let rel = *code.get(off + 1)? as i8 as i32;
    Some(ea.wrapping_add(off as u32 + 2).wrapping_add(rel as u32))
}

// ---------------------------------------------------------------------------
// sub_4A31E0 / 4AF780 / 505460 / 506380 / 506450: five identical 27-byte bodies.
//   push ebp; mov ebp,esp; sub esp,8; mov [ebp-8],eax; mov eax,[ebp-8];
//   mov [ebp-4],eax; mov eax,[ebp-4]; inc dword [ebp-4]; xor eax,eax;
//   mov esp,ebp; pop ebp; ret
// The increment targets a dead stack local; the caller-visible result is 0.
// ---------------------------------------------------------------------------

/// Shared model of the five byte-identical 27-byte bodies: the argument is
/// copied through two stack slots and one local is incremented, then `xor
/// eax,eax` makes the return value 0 regardless of the argument.
pub fn r614eh_return_zero_after_stack_inc(a1: u32) -> u32 {
    let mut local = a1;
    let loaded = local;
    local = local.wrapping_add(1);
    let _ = (loaded, local);
    0
}

/// `sub_4A31E0` @ 0x004A31E0.
pub fn r614eh_4a31e0(a1: u32) -> u32 {
    r614eh_return_zero_after_stack_inc(a1)
}

/// `sub_4AF780` @ 0x004AF780.
pub fn r614eh_4af780(a1: u32) -> u32 {
    r614eh_return_zero_after_stack_inc(a1)
}

/// `sub_505460` @ 0x00505460.
pub fn r614eh_505460(a1: u32) -> u32 {
    r614eh_return_zero_after_stack_inc(a1)
}

/// `sub_506380` @ 0x00506380.
pub fn r614eh_506380(a1: u32) -> u32 {
    r614eh_return_zero_after_stack_inc(a1)
}

/// `sub_506450` @ 0x00506450.
pub fn r614eh_506450(a1: u32) -> u32 {
    r614eh_return_zero_after_stack_inc(a1)
}

// ---------------------------------------------------------------------------
// sub_557950: cmp dword [eax+0x4c],0; je ->0; mov eax,[eax+0x50];
//             cmp dword [eax+0xa4],0; je ->0; mov eax,1; ret; xor eax,eax; ret
// ---------------------------------------------------------------------------

/// Offset tested on the outer object by `sub_557950`.
pub const R614EH_557950_FLAG_4C: u32 = 0x4C;
/// Offset of the inner object pointer in `sub_557950`.
pub const R614EH_557950_OBJ_50: u32 = 0x50;
/// Offset tested on the inner object by `sub_557950`.
pub const R614EH_557950_INNER_A4: u32 = 0xA4;

/// `sub_557950`: returns 1 when `[a1+0x4c] != 0` and the inner object reached
/// through `[a1+0x50]` has `[obj+0xa4] != 0`; otherwise 0.
pub fn r614eh_557950(a1: u32, load32: impl Fn(u32) -> u32) -> u32 {
    if load32(a1.wrapping_add(R614EH_557950_FLAG_4C)) != 0 {
        let inner = load32(a1.wrapping_add(R614EH_557950_OBJ_50));
        if load32(inner.wrapping_add(R614EH_557950_INNER_A4)) != 0 {
            1
        } else {
            0
        }
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// sub_557970: push edx; mov eax,[eax+0x50]; mov edx,[eax+0xc];
//             mov eax,[eax+0x10]; call [edx+0x48]; test eax,eax;
//             je -> pop edx/ret; xor eax,eax; mov ax,word_5C57C0;
//             pop edx; ret
// ---------------------------------------------------------------------------

/// Virtual-method slot called by `sub_557970`.
pub const R614EH_557970_SLOT: u32 = 0x48;

/// `sub_557970`: loads `obj=[a1+0x50]`, `vtable=[obj+0xc]`, `this=[obj+0x10]`,
/// calls slot `[vtable+0x48](this)`; a zero result returns 0, a nonzero result
/// is replaced by the zero-extended `word_5C57C0` (`xor eax,eax; mov ax,...`).
pub fn r614eh_557970(
    a1: u32,
    load32: impl Fn(u32) -> u32,
    call_slot: impl FnOnce(u32, u32, u32) -> i32,
    word_5c57c0: u16,
) -> u32 {
    let obj = load32(a1.wrapping_add(0x50));
    let vtable = load32(obj.wrapping_add(0x0C));
    let this = load32(obj.wrapping_add(0x10));
    let result = call_slot(vtable, R614EH_557970_SLOT, this);
    if result != 0 {
        u32::from(word_5c57c0)
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// sub_557990: push edx; mov eax,[eax+0x50]; mov edx,[eax+0xc];
//             mov eax,[eax+0x10]; call [edx+0x4c]; xor edx,edx;
//             mov dx,word_5C57C0; imul eax,edx; pop edx; ret
// ---------------------------------------------------------------------------

/// Virtual-method slot called by `sub_557990`.
pub const R614EH_557990_SLOT: u32 = 0x4C;

/// `sub_557990`: calls slot `[vtable+0x4c](this)` through `[a1+0x50]`, then
/// multiplies the 32-bit result by the zero-extended `word_5C57C0`.
pub fn r614eh_557990(
    a1: u32,
    load32: impl Fn(u32) -> u32,
    call_slot: impl FnOnce(u32, u32, u32) -> u32,
    word_5c57c0: u16,
) -> u32 {
    let obj = load32(a1.wrapping_add(0x50));
    let vtable = load32(obj.wrapping_add(0x0C));
    let this = load32(obj.wrapping_add(0x10));
    let result = call_slot(vtable, R614EH_557990_SLOT, this);
    result.wrapping_mul(u32::from(word_5c57c0))
}

// ---------------------------------------------------------------------------
// sub_55CEC0: push ecx; mov ecx,eax; xor eax,eax; mov al,[ecx+0x11];
//             mov ecx,[ecx+4]; sar ecx,5; shl eax,0x18;
//             and ecx,0xFFFFFF; or eax,ecx; pop ecx; ret
// ---------------------------------------------------------------------------

/// High byte offset read by `sub_55CEC0`.
pub const R614EH_55CEC0_BYTE_11: u32 = 0x11;
/// Low word offset read by `sub_55CEC0`.
pub const R614EH_55CEC0_WORD_04: u32 = 0x04;
/// 24-bit mask applied after the arithmetic shift in `sub_55CEC0`.
pub const R614EH_55CEC0_MASK: u32 = 0x00FF_FFFF;

/// `sub_55CEC0`: `(byte[a1+0x11] << 24) | (([a1+4] as i32 >> 5) as u32 & 0xFFFFFF)`.
pub fn r614eh_55cec0(a1: u32, load32: impl Fn(u32) -> u32, load8: impl Fn(u32) -> u8) -> u32 {
    let high = u32::from(load8(a1.wrapping_add(R614EH_55CEC0_BYTE_11))) << 24;
    let word = load32(a1.wrapping_add(R614EH_55CEC0_WORD_04));
    let low = ((word as i32) >> 5) as u32 & R614EH_55CEC0_MASK;
    high | low
}

// ---------------------------------------------------------------------------
// sub_451340 / sub_451360: call sub_450D70 with eax=5/6, edx=a1, ecx=a2.
// ---------------------------------------------------------------------------

/// Callee shared by `sub_451340` and `sub_451360`.
pub const R614EH_450D70: u32 = 0x0045_0D70;

/// `sub_451340`: `sub_450D70(5, a1, a2)` (selector in eax, a1 in edx, a2 in ecx).
pub fn r614eh_451340(a1: u32, a2: u32, callee: impl FnOnce(u32, u32, u32) -> i32) -> i32 {
    callee(5, a1, a2)
}

/// `sub_451360`: `sub_450D70(6, a1, a2)`.
pub fn r614eh_451360(a1: u32, a2: u32, callee: impl FnOnce(u32, u32, u32) -> i32) -> i32 {
    callee(6, a1, a2)
}

// ---------------------------------------------------------------------------
// sub_549D64: push edx; lea edx,[eax-0xc]; mov eax,[edx]; and eax,0xff;
//             mov eax,[eax*4+0x9E6FC4]; mov eax,[eax+4];
//             call sub_52E200; pop edx; ret
// ---------------------------------------------------------------------------

/// Table indexed by the low byte of `[a1-0xc]` in `sub_549D64`.
pub const R614EH_9E6FC4: u32 = 0x009E_6FC4;
/// Callee of `sub_549D64`.
pub const R614EH_52E200: u32 = 0x0052_E200;

/// `sub_549D64`: `tag = [a1-0xc] & 0xff`; `entry = dword[0x9E6FC4 + tag*4]`;
/// calls `sub_52E200(eax=[entry+4], edx=a1-0xC)`.
pub fn r614eh_549d64(a1: u32, load32: impl Fn(u32) -> u32, callee: impl FnOnce(u32, u32)) {
    let edx = a1.wrapping_sub(12);
    let tag = load32(edx) & 0xFF;
    let entry = load32(R614EH_9E6FC4.wrapping_add(tag.wrapping_mul(4)));
    let eax = load32(entry.wrapping_add(4));
    callee(eax, edx);
}

// ---------------------------------------------------------------------------
// sub_551B90 / sub_551DC0 / sub_551E00:
//   mov ebx,[eax+0xc]; mov edx,[eax+0xc]; shl ebx,4; shl edx,0x14;
//   sar ebx,0x14; sar edx,0x14; call sub_551B00 / sub_551D10;
//   pop edx; pop ebx; ret
// eax (a1) is passed through; ebx = sign-extended 12 bits from [a1+0xc]>>16
// and edx = sign-extended low 12 bits of [a1+0xc].
// ---------------------------------------------------------------------------

/// Extract the `(ebx, edx)` pair from the dword field at `a1+0xc` as the
/// three `shl`/`sar` pairs do: `ebx=((v<<4) as i32)>>20`,
/// `edx=((v<<20) as i32)>>20`.
pub fn r614eh_unpack_12bit_pair(field: u32) -> (i32, i32) {
    let ebx = (field.wrapping_shl(4) as i32) >> 20;
    let edx = (field.wrapping_shl(20) as i32) >> 20;
    (ebx, edx)
}

/// Callee of `sub_551B90`.
pub const R614EH_551B00: u32 = 0x0055_1B00;
/// Callee of `sub_551DC0` / `sub_551E00`.
pub const R614EH_551D10: u32 = 0x0055_1D10;

/// `sub_551B90`: unpacks `[a1+0xc]` into ebx/edx and calls `sub_551B00`
/// with `(eax=a1, ebx, edx)`.
pub fn r614eh_551b90(a1: u32, field_0c: u32, callee: impl FnOnce(u32, i32, i32) -> i32) -> i32 {
    let (ebx, edx) = r614eh_unpack_12bit_pair(field_0c);
    callee(a1, ebx, edx)
}

/// `sub_551DC0`: same unpack, callee `sub_551D10`.
pub fn r614eh_551dc0(a1: u32, field_0c: u32, callee: impl FnOnce(u32, i32, i32) -> i32) -> i32 {
    let (ebx, edx) = r614eh_unpack_12bit_pair(field_0c);
    callee(a1, ebx, edx)
}

/// `sub_551E00`: same unpack, callee `sub_551D10`.
pub fn r614eh_551e00(a1: u32, field_0c: u32, callee: impl FnOnce(u32, i32, i32) -> i32) -> i32 {
    let (ebx, edx) = r614eh_unpack_12bit_pair(field_0c);
    callee(a1, ebx, edx)
}

// ---------------------------------------------------------------------------
// sub_557C30: push ebx; push ecx; mov ecx,eax; mov ebx,0x30; add eax,0x3c;
//             call strncpy_; mov eax,[ecx+0x1c]; call sub_557E40;
//             pop ecx; pop ebx; ret
// strncpy_ (0x54D020) preserves ecx, so the second callee receives ecx=a1 and
// eax=[a1+0x1c]; sub_557E40 is (socket@eax, int@ecx).
// ---------------------------------------------------------------------------

/// String-copy callee of `sub_557C30` (preserves ecx).
pub const R614EH_54D020: u32 = 0x0054_D020;
/// Second callee of `sub_557C30` (`sub_557E40`).
pub const R614EH_557E40: u32 = 0x0055_7E40;

/// `sub_557C30`: copies at most 48 bytes from `a2` to `a1+0x3c`, then calls
/// `sub_557E40(socket=[a1+0x1c], arg_ecx=a1)` and returns its BOOL result.
pub fn r614eh_557c30(
    a1: u32,
    a2: u32,
    strncpy_: impl FnOnce(u32, u32, u32),
    load32: impl Fn(u32) -> u32,
    send: impl FnOnce(u32, u32) -> i32,
) -> i32 {
    strncpy_(a1.wrapping_add(0x3C), a2, 0x30);
    let socket = load32(a1.wrapping_add(0x1C));
    send(socket, a1)
}

// ---------------------------------------------------------------------------
// sub_5592D0: mov eax,edx; test edx,edx; je +6; mov word [edx+0x2c],1;
//             mov edx,&unk_5C582C; push ecx; mov ecx,ebx; xor ebx,ebx;
//             call sub_557390; ret
// sub_557390 is __userpurge(eax=a2, edx=&unk_5C582C, ebx=0, stack=a1); the
// pushed ecx is its stack argument and is cleaned by the callee.
// ---------------------------------------------------------------------------

/// Array-like object passed in edx to `sub_557390` by `sub_5592D0`.
pub const R614EH_5C582C: u32 = 0x005C_582C;
/// Callee of `sub_5592D0`.
pub const R614EH_557390: u32 = 0x0055_7390;

/// `sub_5592D0`: if `a2 != 0`, stores the word 1 at `a2+0x2c`; then calls
/// `sub_557390` with eax=a2, edx=&unk_5C582C, ecx=ebx_in, ebx=0, and a1 as
/// the single stack argument.  `callee` receives `(eax, edx, ecx, ebx, stack)`.
pub fn r614eh_5592d0(
    a1: u32,
    a2: u32,
    ebx_in: u32,
    store16: impl FnOnce(u32, u16),
    callee: impl FnOnce(u32, u32, u32, u32, u32) -> i32,
) -> i32 {
    if a2 != 0 {
        store16(a2.wrapping_add(0x2C), 1);
    }
    callee(a2, R614EH_5C582C, ebx_in, 0, a1)
}

// ---------------------------------------------------------------------------
// sub_4676A0: push ebp; mov ebp,esp; cmp dword_68603C,0; jne -> call branch;
//             xor eax,eax; pop ebp; ret;
//             mov eax,0x684A28; call dword_68603C; pop ebp; ret
// ---------------------------------------------------------------------------

/// Function-pointer slot read and called by `sub_4676A0`.
pub const R614EH_68603C: u32 = 0x0068_603C;
/// Argument value loaded into eax before the indirect call in `sub_4676A0`.
pub const R614EH_684A28: u32 = 0x0068_4A28;

/// `sub_4676A0`: if `dword_68603C != 0`, calls that function pointer with
/// eax=0x684A28 and returns its result; otherwise returns 0.
pub fn r614eh_4676a0(load_fn: impl Fn(u32) -> u32, call: impl FnOnce(u32, u32) -> i32) -> i32 {
    let f = load_fn(R614EH_68603C);
    if f != 0 {
        call(f, R614EH_684A28)
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// sub_551110: push ebx; push ecx; push edx; mov ebx,eax; push 2;
//             mov eax,[ebx]; push ebx; call [eax+0x34]; and eax,0xffff;
//             cmp eax,0x8876021c; je back to push 2; pop edx/ecx/ebx; ret
// ---------------------------------------------------------------------------

/// Virtual-method slot called by `sub_551110`.
pub const R614EH_551110_SLOT: u32 = 0x34;
/// Low word that makes `sub_551110` retry the virtual call.
pub const R614EH_551110_RETRY_LOW16: u32 = 0x021C;
/// Compare immediate after `and eax,0xffff` in `sub_551110`.
pub const R614EH_551110_CMP_IMM: u32 = 0x8876_021C;

/// `sub_551110`: repeatedly reads `vtable=[a1]`, pushes selector 2, and calls
/// `[vtable+0x34](a1, 2)` (stdcall argument order: arg1=a1, arg2=2); masks the
/// result to 16 bits and retries while it equals 0x021C, otherwise returns it.
pub fn r614eh_551110(
    a1: u32,
    load32: impl Fn(u32) -> u32,
    mut call_slot: impl FnMut(u32, u32, u32, u32) -> i32,
) -> u32 {
    loop {
        let vtable = load32(a1);
        let result = (call_slot(vtable, R614EH_551110_SLOT, a1, 2) as u32) & 0xFFFF;
        if result != R614EH_551110_RETRY_LOW16 {
            return result;
        }
    }
}

// ---------------------------------------------------------------------------
// sub_459DD0 / sub_517220: noreturn event loops.
//   push ebp; mov ebp,esp; call sub_5469B0; mov dword_<slot>,eax;
//   .loop: mov eax,[slot]; call sub_546A20; call body; jmp .loop
// The model runs a caller-supplied number of iterations, because the dumped
// bodies never return (the rel32 jmp at +0x1c goes back to +0x0d).
// ---------------------------------------------------------------------------

/// First callee of both noreturn loops.
pub const R614EH_5469B0: u32 = 0x0054_69B0;
/// Second callee of both noreturn loops.
pub const R614EH_546A20: u32 = 0x0054_6A20;
/// Third callee of `sub_459DD0`.
pub const R614EH_4DF090: u32 = 0x004D_F090;
/// Third callee of `sub_517220`.
pub const R614EH_517400: u32 = 0x0051_7400;

/// Shared bounded model of the two noreturn loops: the initializer result is
/// stored in the loop slot once, then each iteration passes the slot word to
/// `tick` (`sub_546A20`) and calls `body`.  `iters` is a model bound only.
pub fn r614eh_bounded_event_loop(
    init: impl FnOnce() -> u32,
    mut tick: impl FnMut(u32),
    mut body: impl FnMut(),
    iters: u32,
) -> u32 {
    let slot = init();
    for _ in 0..iters {
        tick(slot);
        body();
    }
    slot
}

/// `sub_459DD0`: bounded model of `dword_6813C0=sub_5469B0(); loop { sub_546A20(slot);
/// sub_4DF090(); }`.
pub fn r614eh_459dd0_bounded(
    init: impl FnOnce() -> u32,
    tick: impl FnMut(u32),
    body: impl FnMut(),
    iters: u32,
) -> u32 {
    r614eh_bounded_event_loop(init, tick, body, iters)
}

/// `sub_517220`: bounded model of `dword_8535BC=sub_5469B0(); loop { sub_546A20(slot);
/// sub_517400(); }`.
pub fn r614eh_517220_bounded(
    init: impl FnOnce() -> u32,
    tick: impl FnMut(u32),
    body: impl FnMut(),
    iters: u32,
) -> u32 {
    r614eh_bounded_event_loop(init, tick, body, iters)
}

// ---------------------------------------------------------------------------
// sub_497C40: same stack-frame body as the five 27-byte functions, but
//             mov eax,0xa; ret -> returns 10.
// ---------------------------------------------------------------------------

/// `sub_497C40`: dead stack-local copy/increment, then returns 10.
pub fn r614eh_497c40(a1: u32) -> u32 {
    let mut local = a1;
    let loaded = local;
    local = local.wrapping_add(1);
    let _ = (loaded, local);
    10
}

// ---------------------------------------------------------------------------
// sub_4A8000: same stack-frame body, but mov eax,0xfffffffd; ret -> -3.
// ---------------------------------------------------------------------------

/// `sub_4A8000`: dead stack-local copy/increment, then returns -3 (`0xFFFFFFFD`).
pub fn r614eh_4a8000(a1: u32) -> i32 {
    let mut local = a1;
    let loaded = local;
    local = local.wrapping_add(1);
    let _ = (loaded, local);
    -3
}

// ---------------------------------------------------------------------------
// sub_541D30: push ebp; mov ebp,esp; sub esp,8; mov [ebp-8],eax;
//             call sub_52AD90; mov eax,[ebp-8]; mov [ebp-4],eax;
//             mov eax,[ebp-4]; inc dword [ebp-4]; mov esp,ebp; pop ebp; ret
// ---------------------------------------------------------------------------

/// Callee of `sub_541D30`.
pub const R614EH_52AD90: u32 = 0x0052_AD90;

/// `sub_541D30`: calls `sub_52AD90()` first, then returns the saved `a1`
/// (the local increment is dead).
pub fn r614eh_541d30(a1: u32, call: impl FnOnce()) -> u32 {
    call();
    a1
}

// ---------------------------------------------------------------------------
// sub_553C00 / sub_555380:
//   push ebx; push ecx; xor ebx,ebx; mov ecx,dword_5C39B0;
//   mov dword_5C39B0,ebx; call sub_553B30 / sub_555300;
//   mov dword_5C39B0,ecx; pop ecx; pop ebx; ret
// ---------------------------------------------------------------------------

/// Global slot saved/zeroed/restored around the callee by both wrappers.
pub const R614EH_5C39B0: u32 = 0x005C_39B0;
/// Callee of `sub_553C00`.
pub const R614EH_553B30: u32 = 0x0055_3B30;
/// Callee of `sub_555380`.
pub const R614EH_555300: u32 = 0x0055_5300;

/// `sub_553C00`: saves `*slot`, zeroes it, calls `sub_553B30(a1,a2)` while the
/// slot reads 0 (passed to the closure as the third value), restores the saved
/// value, and returns the callee's result.
pub fn r614eh_553c00(
    a1: u32,
    a2: u32,
    slot: &mut u32,
    callee: impl FnOnce(u32, u32, u32) -> u32,
) -> u32 {
    let saved = *slot;
    *slot = 0;
    let result = callee(a1, a2, 0);
    *slot = saved;
    result
}

/// `sub_555380`: same save/zero/call/restore wrapper around `sub_555300`.
pub fn r614eh_555380(
    a1: u32,
    a2: u32,
    slot: &mut u32,
    callee: impl FnOnce(u32, u32, u32) -> u32,
) -> u32 {
    let saved = *slot;
    *slot = 0;
    let result = callee(a1, a2, 0);
    *slot = saved;
    result
}

// ---------------------------------------------------------------------------
// sub_56983C: push ebx; push edx; mov edx,dword_5C6CE0; test edx,edx;
//             je +0x1b; mov eax,edx; xor ebx,ebx; call nfree_; mov
//             dword_5C6CE0,ebx; pop edx; pop ebx; ret
// ---------------------------------------------------------------------------

/// Callee (`nfree_`) of `sub_56983C`.
pub const R614EH_545D40: u32 = 0x0054_5D40;

/// `sub_56983C`: when the global slot is nonzero, frees the pointer through
/// `nfree_`, clears the slot, and returns the callee result; when it is zero
/// the branch is skipped and the entry `eax` value is returned unchanged.
pub fn r614eh_56983c(slot: &mut u32, eax_in: u32, free_fn: impl FnOnce(u32) -> u32) -> u32 {
    let ptr = *slot;
    if ptr != 0 {
        let result = free_fn(ptr);
        *slot = 0;
        result
    } else {
        eax_in
    }
}

// ---------------------------------------------------------------------------
// sub_57B2C0: push ebp; mov ebp,esp; push eax; push esi;
//             mov esi,[ebp+8]; mov eax,[ebp+0xc]; mov [esi+8],eax;
//             mov eax,[ebp+0x10]; mov [esi+0xc],eax;
//             mov dword [eax],0x57B2DE; pop esi; pop eax; leave; ret
// ---------------------------------------------------------------------------

/// Function pointer stored into `*a3` by `sub_57B2C0` (`sub_57B2DE`).
pub const R614EH_57B2DE: u32 = 0x0057_B2DE;

/// `sub_57B2C0`: `[a1+8]=a2`, `[a1+0xC]=a3`, `*a3=0x57B2DE`; returns the
/// entry `eax` saved and restored by `push eax`/`pop eax` (decompiler's v4).
pub fn r614eh_57b2c0(
    a1: u32,
    a2: u32,
    a3: &mut u32,
    mut store32: impl FnMut(u32, u32),
    eax_in: u32,
) -> u32 {
    store32(a1.wrapping_add(8), a2);
    store32(a1.wrapping_add(0x0C), *a3);
    *a3 = R614EH_57B2DE;
    eax_in
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[test]
    fn r614eh_4a31e0_returns_zero_after_dead_local_increment() {
        for &a1 in &[0u32, 1, 0x0DB8, 0xFFFF_FFFF] {
            assert_eq!(r614eh_4a31e0(a1), 0);
        }
        assert_eq!(&R614EH_CODE[0][0x15..0x17], &[0x31, 0xC0]);
        assert_eq!(&R614EH_CODE[0][0x12..0x15], &[0xFF, 0x45, 0xFC]);
        assert_eq!(R614EH_CODE[0].len(), 27);
        assert_eq!(R614EH_EAS[0], 0x004A_31E0);
    }

    #[test]
    fn r614eh_4af780_returns_zero_after_dead_local_increment() {
        assert_eq!(R614EH_CODE[1], R614EH_CODE[0]);
        assert_eq!(R614EH_CODE_SHA256[1], R614EH_CODE_SHA256[0]);
        assert_eq!(R614EH_CODE_FNV64[1], R614EH_CODE_FNV64[0]);
        for &a1 in &[0u32, 7, 0x1234_5678] {
            assert_eq!(r614eh_4af780(a1), 0);
        }
        assert_eq!(R614EH_EAS[1], 0x004A_F780);
        assert_eq!(R614EH_SIZES[1], 27);
    }

    #[test]
    fn r614eh_505460_returns_zero_after_dead_local_increment() {
        assert_eq!(R614EH_CODE[2], R614EH_CODE[0]);
        for &a1 in &[0u32, 0x0DB8, 0xFFFF_FFFF] {
            assert_eq!(r614eh_505460(a1), 0);
        }
        assert_eq!(R614EH_EAS[2], 0x0050_5460);
        assert_eq!(R614EH_SIZES[2], 27);
    }

    #[test]
    fn r614eh_506380_returns_zero_after_dead_local_increment() {
        assert_eq!(R614EH_CODE[3], R614EH_CODE[0]);
        for &a1 in &[0u32, 2, 0xFFFF_FFFF] {
            assert_eq!(r614eh_506380(a1), 0);
        }
        assert_eq!(R614EH_EAS[3], 0x0050_6380);
        assert_eq!(R614EH_SIZES[3], 27);
    }

    #[test]
    fn r614eh_506450_returns_zero_after_dead_local_increment() {
        assert_eq!(R614EH_CODE[4], R614EH_CODE[0]);
        for &a1 in &[0u32, 3, 0xFFFF_FFFF] {
            assert_eq!(r614eh_506450(a1), 0);
        }
        assert_eq!(R614EH_EAS[4], 0x0050_6450);
        assert_eq!(R614EH_SIZES[4], 27);
    }

    #[test]
    fn r614eh_557950_checks_4c_then_a4_through_50() {
        assert_eq!(R614EH_BRANCHES[5], &[(4, 0x0055_7968), (16, 0x0055_7968)]);
        let hit = |a: u32| match a {
            0x10_004C => 1,
            0x10_0050 => 0x0020_0000,
            0x0020_00A4 => 1,
            _ => 0,
        };
        assert_eq!(r614eh_557950(0x10_0000, hit), 1);
        let outer_zero = |a: u32| match a {
            0x10_004C => 0,
            0x10_0050 => 0x0020_0000,
            0x0020_00A4 => 1,
            _ => 0,
        };
        assert_eq!(r614eh_557950(0x10_0000, outer_zero), 0);
        let inner_zero = |a: u32| match a {
            0x10_004C => 1,
            0x10_0050 => 0x0020_0000,
            0x0020_00A4 => 0,
            _ => 0,
        };
        assert_eq!(r614eh_557950(0x10_0000, inner_zero), 0);
        assert_eq!(&R614EH_CODE[5][0x12..0x18], &[0xB8, 1, 0, 0, 0, 0xC3]);
    }

    #[test]
    fn r614eh_557970_masks_nonzero_virtual_48_result_with_word_5c57c0() {
        assert_eq!(R614EH_WORD_5C57C0, [258; 7]);
        assert_eq!(R614EH_WORD_5C57C0[0], 0x102);
        let load = |a: u32| match a {
            0x10_0050 => 0x0020_0000,
            0x0020_000C => 0x0030_0000,
            0x0020_0010 => 0x0040_0000,
            _ => 0,
        };
        let got = Cell::new((0u32, 0u32, 0u32));
        let ret = r614eh_557970(
            0x10_0000,
            load,
            |vtable, slot, arg| {
                got.set((vtable, slot, arg));
                7
            },
            R614EH_WORD_5C57C0[0],
        );
        assert_eq!(got.get(), (0x0030_0000, 0x48, 0x0040_0000));
        assert_eq!(ret, 0x102);
        let zero_ret = r614eh_557970(0x10_0000, load, |_, _, _| 0, 0xFFFF);
        assert_eq!(zero_ret, 0);
        let nonzero_ret = r614eh_557970(0x10_0000, load, |_, _, _| -5, 0xFFFF);
        assert_eq!(nonzero_ret, 0x0000_FFFF);
        assert_eq!(R614EH_BRANCHES[6], &[(15, 0x0055_7989)]);
    }

    #[test]
    fn r614eh_557990_multiplies_virtual_4c_result_by_word_5c57c0() {
        let load = |a: u32| match a {
            0x10_0050 => 0x0020_0000,
            0x0020_000C => 0x0030_0000,
            0x0020_0010 => 0x0040_0000,
            _ => 0,
        };
        let got = Cell::new((0u32, 0u32, 0u32));
        let ret = r614eh_557990(
            0x10_0000,
            load,
            |vtable, slot, arg| {
                got.set((vtable, slot, arg));
                3
            },
            R614EH_WORD_5C57C0[0],
        );
        assert_eq!(got.get(), (0x0030_0000, 0x4C, 0x0040_0000));
        assert_eq!(ret, 3 * 0x102);
        let ret_wrap = r614eh_557990(0x10_0000, load, |_, _, _| 0xFFFF_FFFF, 0x102);
        assert_eq!(ret_wrap, 0xFFFF_FFFFu32.wrapping_mul(0x102));
        assert_eq!(ret_wrap, 0xFFFF_FEFE);
        assert_eq!(R614EH_CODE[7][0x0A..0x0D], [0xFF, 0x52, 0x4C]);
    }

    #[test]
    fn r614eh_55cec0_combines_shifted_4_and_byte_11() {
        let load32 = |a: u32| if a == 0x10_0004 { 0x1234_5678 } else { 0 };
        let load8 = |a: u32| if a == 0x10_0011 { 0xAB } else { 0 };
        assert_eq!(r614eh_55cec0(0x10_0000, load32, load8), 0xAB91_A2B3);
        let neg32 = |a: u32| if a == 0x10_0004 { 0xDEAD_BEEF } else { 0 };
        let one = |a: u32| if a == 0x10_0011 { 0x01 } else { 0 };
        assert_eq!(r614eh_55cec0(0x10_0000, neg32, one), 0x01F5_6DF7);
        assert_eq!(r614eh_55cec0(0x10_0000, |_| 0, |_| 0), 0);
        assert_eq!(R614EH_CODE[8][0x0B..0x0E], [0xC1, 0xF9, 0x05]);
        assert_eq!(R614EH_CODE[8][0x11..0x14], [0x81, 0xE1, 0xFF]);
    }

    #[test]
    fn r614eh_451340_passes_selector_5_to_450d70() {
        let got = Cell::new((0u32, 0u32, 0u32));
        let ret = r614eh_451340(0x1111, 0x2222, |sel, a1, a2| {
            got.set((sel, a1, a2));
            -7
        });
        assert_eq!(got.get(), (5, 0x1111, 0x2222));
        assert_eq!(ret, -7);
        assert_eq!(R614EH_CALLS[9], &[(18, 0x0045_0D70)]);
        assert_eq!(&R614EH_CODE[9][0x0D..0x12], &[0xB8, 5, 0, 0, 0]);
    }

    #[test]
    fn r614eh_451360_passes_selector_6_to_450d70() {
        let got = Cell::new((0u32, 0u32, 0u32));
        let ret = r614eh_451360(0x3333, 0x4444, |sel, a1, a2| {
            got.set((sel, a1, a2));
            0x55
        });
        assert_eq!(got.get(), (6, 0x3333, 0x4444));
        assert_eq!(ret, 0x55);
        assert_eq!(R614EH_CALLS[10], &[(18, 0x0045_0D70)]);
        assert_eq!(&R614EH_CODE[10][0x0D..0x12], &[0xB8, 6, 0, 0, 0]);
    }

    #[test]
    fn r614eh_549d64_indexes_table_9e6fc4_and_calls_52e200() {
        assert_eq!(R614EH_TABLE_9E6FC4_PTR0[0], 0x0536_E760);
        assert_eq!(R614EH_TABLE_9E6FC4_PTR0_PLUS4[0], 0x0537_1328);
        for dump in 0..7 {
            assert_eq!(
                R614EH_TABLE_9E6FC4_16[dump][0],
                R614EH_TABLE_9E6FC4_PTR0[dump]
            );
            assert!(R614EH_TABLE_9E6FC4_16[dump][1..].iter().all(|&v| v == 0));
        }
        let t0 = R614EH_TABLE_9E6FC4_PTR0[0];
        let p4 = R614EH_TABLE_9E6FC4_PTR0_PLUS4[0];
        let load = |a: u32| match a {
            0x9E6FC4 => t0,
            a if a == 0x9E6FC4 + 12 => t0,
            a if a == 0x9E6FC4 + 4 => 0xDEAD,
            a if a == t0 + 4 => p4,
            0x8000 => 0, // tag 0
            0x9000 => 3, // tag 3 -> table entry index 3
            _ => 0,
        };
        let got = Cell::new((0u32, 0u32));
        r614eh_549d64(0x800C, load, |eax, edx| got.set((eax, edx)));
        assert_eq!(got.get(), (p4, 0x8000));
        r614eh_549d64(0x900C, load, |eax, edx| got.set((eax, edx)));
        assert_eq!(got.get(), (p4, 0x9000));
        assert_eq!(R614EH_CALLS[11], &[(21, 0x0052_E200)]);
    }

    #[test]
    fn r614eh_551b90_unpacks_fields_and_calls_551b00() {
        let got = Cell::new((0u32, 0i32, 0i32));
        let ret = r614eh_551b90(0x1234, 0x1234_5678, |a1, ebx, edx| {
            got.set((a1, ebx, edx));
            55
        });
        assert_eq!(got.get(), (0x1234, 0x234, 0x678));
        assert_eq!(ret, 55);
        let _ = r614eh_551b90(1, 0xDEAD_BEEF, |_, ebx, edx| {
            assert_eq!((ebx, edx), (-339, -273));
            0
        });
        let _ = r614eh_551b90(2, 0xFFFF_FFFF, |_, ebx, edx| {
            assert_eq!((ebx, edx), (-1, -1));
            0
        });
        assert_eq!(R614EH_CALLS[12], &[(20, 0x0055_1B00)]);
        assert_eq!(
            &R614EH_CODE[12][0x08..0x0E],
            &[0xC1, 0xE3, 4, 0xC1, 0xE2, 0x14]
        );
        assert_eq!(
            &R614EH_CODE[12][0x0E..0x14],
            &[0xC1, 0xFB, 0x14, 0xC1, 0xFA, 0x14]
        );
    }

    #[test]
    fn r614eh_551dc0_unpacks_fields_and_calls_551d10() {
        let got = Cell::new((0u32, 0i32, 0i32));
        let ret = r614eh_551dc0(0x5678, 0xABCD_EF01, |a1, ebx, edx| {
            got.set((a1, ebx, edx));
            0x77
        });
        assert_eq!(got.get(), (0x5678, -1075, -255));
        assert_eq!(ret, 0x77);
        let _ = r614eh_551dc0(1, 0x1234_5678, |_, ebx, edx| {
            assert_eq!((ebx, edx), (0x234, 0x678));
            0
        });
        assert_eq!(R614EH_CALLS[13], &[(20, 0x0055_1D10)]);
    }

    #[test]
    fn r614eh_551e00_unpacks_fields_and_calls_551d10() {
        assert_eq!(R614EH_CALLS[14], &[(20, 0x0055_1D10)]);
        assert_eq!(R614EH_CALLS[14], R614EH_CALLS[13]);
        assert_eq!(R614EH_CODE[14][..20], R614EH_CODE[13][..20]);
        assert_ne!(R614EH_CODE[14], R614EH_CODE[13]);
        let got = Cell::new((0u32, 0i32, 0i32));
        let ret = r614eh_551e00(0x9ABC, 0x0000_0000, |a1, ebx, edx| {
            got.set((a1, ebx, edx));
            9
        });
        assert_eq!(got.get(), (0x9ABC, 0, 0));
        assert_eq!(ret, 9);
        let _ = r614eh_551e00(2, 0x7FFF_FFFF, |_, ebx, edx| {
            assert_eq!((ebx, edx), (-1, -1));
            0
        });
    }

    #[test]
    fn r614eh_557c30_copies_48_bytes_and_calls_557e40() {
        let copy = Cell::new((0u32, 0u32, 0u32));
        let load_addr = Cell::new(0u32);
        let send = Cell::new((0u32, 0u32));
        let ret = r614eh_557c30(
            0x1000,
            0x2000,
            |dst, src, len| copy.set((dst, src, len)),
            |addr| {
                load_addr.set(addr);
                0x3000
            },
            |socket, arg| {
                send.set((socket, arg));
                1
            },
        );
        assert_eq!(copy.get(), (0x103C, 0x2000, 0x30));
        assert_eq!(load_addr.get(), 0x101C);
        assert_eq!(send.get(), (0x3000, 0x1000));
        assert_eq!(ret, 1);
        assert_eq!(R614EH_CALLS[15], &[(12, 0x0054_D020), (20, 0x0055_7E40)]);
        assert_eq!(&R614EH_CODE[15][0x04..0x09], &[0xBB, 0x30, 0, 0, 0]);
        assert_eq!(&R614EH_CODE[15][0x09..0x0C], &[0x83, 0xC0, 0x3C]);
        assert_eq!(&R614EH_CODE[15][0x11..0x14], &[0x8B, 0x41, 0x1C]);
    }

    #[test]
    fn r614eh_5592d0_marks_2c_then_calls_557390() {
        let store = Cell::new((0u32, 0u32));
        let call = Cell::new((0u32, 0u32, 0u32, 0u32, 0u32));
        let ret = r614eh_5592d0(
            0xA1,
            0x2222,
            0xE1,
            |addr, val| store.set((addr, u32::from(val))),
            |eax, edx, ecx, ebx, arg4| {
                call.set((eax, edx, ecx, ebx, arg4));
                42
            },
        );
        assert_eq!(store.get(), (0x224E, 1));
        assert_eq!(call.get(), (0x2222, 0x005C_582C, 0xE1, 0, 0xA1));
        assert_eq!(ret, 42);
        let call2 = Cell::new((0u32, 0u32, 0u32, 0u32, 0u32));
        let ret0 = r614eh_5592d0(
            0xA1,
            0,
            0xE1,
            |_, _| panic!("a2==0 must skip the store"),
            |eax, edx, ecx, ebx, arg4| {
                call2.set((eax, edx, ecx, ebx, arg4));
                0
            },
        );
        assert_eq!(ret0, 0);
        assert_eq!(call2.get(), (0, 0x005C_582C, 0xE1, 0, 0xA1));
        assert_eq!(R614EH_CALLS[16], &[(22, 0x0055_7390)]);
        assert_eq!(R614EH_BRANCHES[16], &[(4, 0x0055_92DC)]);
        assert!(R614EH_BYTES_5C582C_16
            .iter()
            .all(|w| *w == R614EH_BYTES_5C582C_16[0]));
        assert_eq!(&R614EH_BYTES_5C582C_16[0][..4], &[1, 0, 0, 0]);
    }

    #[test]
    fn r614eh_4676a0_calls_68603c_with_684a28_only_when_nonzero() {
        assert_eq!(R614EH_DWORD_68603C, [0; 7]);
        assert!(R614EH_BYTES_684A28_16.iter().all(|w| *w == [0u8; 16]));
        let called = Cell::new(false);
        let ret = r614eh_4676a0(
            |_| 0,
            |_, _| {
                called.set(true);
                99
            },
        );
        assert_eq!(ret, 0);
        assert!(!called.get());
        let got = Cell::new((0u32, 0u32));
        let ret = r614eh_4676a0(
            |addr| {
                assert_eq!(addr, 0x0068_603C);
                0x1234_5678
            },
            |f, arg| {
                got.set((f, arg));
                7
            },
        );
        assert_eq!(ret, 7);
        assert_eq!(got.get(), (0x1234_5678, 0x0068_4A28));
        assert_eq!(R614EH_BRANCHES[17], &[(10, 0x0046_76B0)]);
    }

    #[test]
    fn r614eh_551110_retries_while_low16_is_021c() {
        let loads = Cell::new(0u32);
        let calls = Cell::new(0u32);
        let got = Cell::new((0u32, 0u32, 0u32, 0u32));
        let ret = r614eh_551110(
            0x1000,
            |addr| {
                assert_eq!(addr, 0x1000);
                loads.set(loads.get() + 1);
                0x4000
            },
            |vtable, slot, arg, selector| {
                let n = calls.get();
                calls.set(n + 1);
                got.set((vtable, slot, arg, selector));
                if n == 0 {
                    0x1234_021Cu32 as i32
                } else {
                    0xABCD_5678u32 as i32
                }
            },
        );
        assert_eq!(ret, 0x5678);
        assert_eq!(loads.get(), 2);
        assert_eq!(calls.get(), 2);
        assert_eq!(got.get(), (0x4000, 0x34, 0x1000, 2));
        let single = r614eh_551110(0x1000, |_| 0x4000, |_, _, _, _| 0x0001_2345);
        assert_eq!(single, 0x2345);
        assert_eq!(R614EH_BRANCHES[18], &[(23, 0x0055_1115)]);
        assert_eq!(&R614EH_CODE[18][0x0D..0x12], &[0x25, 0xFF, 0xFF, 0, 0]);
        assert_eq!(
            &R614EH_CODE[18][0x12..0x17],
            &[0x3D, 0x1C, 0x02, 0x76, 0x88]
        );
    }

    #[test]
    fn r614eh_459dd0_nonreturning_loop_steps_init_then_tick_and_body() {
        assert_eq!(
            R614EH_DWORD_6813C0,
            [0x0DB8, 0x0D1C, 0x0D1C, 0x0D1C, 0x0D1C, 0x0CF0, 0x0D40]
        );
        assert_eq!(R614EH_DWORD_6813C0[0], 3512);
        let init_calls = Cell::new(0u32);
        let ticks = Cell::new(0u32);
        let bodies = Cell::new(0u32);
        let last = Cell::new(0u32);
        let slot = r614eh_459dd0_bounded(
            || {
                init_calls.set(init_calls.get() + 1);
                R614EH_DWORD_6813C0[0]
            },
            |v| {
                ticks.set(ticks.get() + 1);
                last.set(v);
            },
            || bodies.set(bodies.get() + 1),
            3,
        );
        assert_eq!(slot, 3512);
        assert_eq!(init_calls.get(), 1);
        assert_eq!(ticks.get(), 3);
        assert_eq!(bodies.get(), 3);
        assert_eq!(last.get(), 3512);
        assert_eq!(
            R614EH_CALLS[19],
            &[(3, 0x0054_69B0), (18, 0x0054_6A20), (23, 0x004D_F090)]
        );
        assert_eq!(R614EH_TAILS[19], &[(28, 0x0045_9DDD)]);
        assert_eq!(&R614EH_CODE[19][0x01..0x03], &[0x89, 0xE5]);
        assert_eq!(
            &R614EH_CODE[19][0x08..0x0D],
            &[0xA3, 0xC0, 0x13, 0x68, 0x00]
        );
        assert_eq!(&R614EH_CODE[19][0x1C..0x1E], &[0xEB, 0xEF]);
        assert_eq!(
            r614eh_rel8(R614EH_CODE[19], 0x0045_9DD0, 0x1C),
            Some(0x0045_9DDD)
        );
    }

    #[test]
    fn r614eh_497c40_returns_10_after_dead_local_increment() {
        for &a1 in &[0u32, 1, 0x0DB8, 0xFFFF_FFFF] {
            assert_eq!(r614eh_497c40(a1), 10);
        }
        assert_eq!(&R614EH_CODE[20][0x15..0x1A], &[0xB8, 0x0A, 0, 0, 0]);
        assert_eq!(&R614EH_CODE[20][0x12..0x15], &[0xFF, 0x45, 0xFC]);
        assert_eq!(R614EH_EAS[20], 0x0049_7C40);
        assert_eq!(R614EH_SIZES[20], 30);
    }

    #[test]
    fn r614eh_4a8000_returns_minus_3_after_dead_local_increment() {
        for &a1 in &[0u32, 1, 0x0DB8, 0xFFFF_FFFF] {
            assert_eq!(r614eh_4a8000(a1), -3);
        }
        assert_eq!(
            &R614EH_CODE[21][0x15..0x1A],
            &[0xB8, 0xFD, 0xFF, 0xFF, 0xFF]
        );
        assert_eq!(&R614EH_CODE[21][0x16..0x1A], &[0xFD, 0xFF, 0xFF, 0xFF]);
        assert_eq!(R614EH_EAS[21], 0x004A_8000);
        assert_eq!(R614EH_SIZES[21], 30);
    }

    #[test]
    fn r614eh_517220_nonreturning_loop_steps_init_then_tick_and_body() {
        assert_eq!(R614EH_DWORD_8535BC, [0; 7]);
        let ticks = Cell::new(0u32);
        let bodies = Cell::new(0u32);
        let slot = r614eh_517220_bounded(
            || R614EH_DWORD_8535BC[0],
            |v| {
                assert_eq!(v, 0);
                ticks.set(ticks.get() + 1);
            },
            || bodies.set(bodies.get() + 1),
            2,
        );
        assert_eq!(slot, 0);
        assert_eq!(ticks.get(), 2);
        assert_eq!(bodies.get(), 2);
        assert_eq!(
            R614EH_CALLS[22],
            &[(3, 0x0054_69B0), (18, 0x0054_6A20), (23, 0x0051_7400)]
        );
        assert_eq!(R614EH_TAILS[22], &[(28, 0x0051_722D)]);
        assert_eq!(
            &R614EH_CODE[22][0x08..0x0D],
            &[0xA3, 0xBC, 0x35, 0x85, 0x00]
        );
        assert_eq!(&R614EH_CODE[22][0x1C..0x1E], &[0xEB, 0xEF]);
        assert_eq!(
            r614eh_rel8(R614EH_CODE[22], 0x0051_7220, 0x1C),
            Some(0x0051_722D)
        );
    }

    #[test]
    fn r614eh_541d30_calls_52ad90_then_returns_a1() {
        let calls = Cell::new(0u32);
        let ret = r614eh_541d30(0x1234_5678, || calls.set(calls.get() + 1));
        assert_eq!(calls.get(), 1);
        assert_eq!(ret, 0x1234_5678);
        let ret0 = r614eh_541d30(0, || {});
        assert_eq!(ret0, 0);
        assert_eq!(R614EH_CALLS[23], &[(9, 0x0052_AD90)]);
        assert_eq!(
            &R614EH_CODE[23][0x09..0x0E],
            &[0xE8, 0x52, 0x90, 0xFE, 0xFF]
        );
    }

    #[test]
    fn r614eh_553c00_saves_clears_and_restores_5c39b0_around_553b30() {
        assert_eq!(R614EH_DWORD_5C39B0, [1; 7]);
        let mut slot = R614EH_DWORD_5C39B0[0];
        let saw = Cell::new(99u32);
        let args = Cell::new((0u32, 0u32));
        let ret = r614eh_553c00(0x1111, 0x2222, &mut slot, |a1, a2, cur| {
            saw.set(cur);
            args.set((a1, a2));
            0x55
        });
        assert_eq!(ret, 0x55);
        assert_eq!(slot, 1);
        assert_eq!(saw.get(), 0);
        assert_eq!(args.get(), (0x1111, 0x2222));
        let mut zero_slot = 0u32;
        let ret = r614eh_553c00(0x1, 0x2, &mut zero_slot, |_, _, _| 0xAA);
        assert_eq!(ret, 0xAA);
        assert_eq!(zero_slot, 0);
        assert_eq!(R614EH_CALLS[24], &[(16, 0x0055_3B30)]);
    }

    #[test]
    fn r614eh_555380_saves_clears_and_restores_5c39b0_around_555300() {
        let mut slot = R614EH_DWORD_5C39B0[0];
        let saw = Cell::new(99u32);
        let args = Cell::new((0u32, 0u32));
        let ret = r614eh_555380(0x3333, 0x4444, &mut slot, |a1, a2, cur| {
            saw.set(cur);
            args.set((a1, a2));
            0x66
        });
        assert_eq!(ret, 0x66);
        assert_eq!(slot, 1);
        assert_eq!(saw.get(), 0);
        assert_eq!(args.get(), (0x3333, 0x4444));
        assert_eq!(R614EH_CALLS[25], &[(16, 0x0055_5300)]);
        assert_eq!(R614EH_CODE[25][..16], R614EH_CODE[24][..16]);
        assert_eq!(
            &R614EH_CODE[25][0x10..0x15],
            &[0xE8, 0x6B, 0xFF, 0xFF, 0xFF]
        );
    }

    #[test]
    fn r614eh_56983c_frees_5c6ce0_and_clears_slot() {
        assert_eq!(
            R614EH_DWORD_5C6CE0,
            [1_866_400, 1_996_872, 1_996_872, 2_062_384, 1_996_848, 2_062_176, 1_996_656]
        );
        let mut slot = R614EH_DWORD_5C6CE0[0];
        let freed = Cell::new(0u32);
        let ret = r614eh_56983c(&mut slot, 0xDEAD, |p| {
            freed.set(p);
            0x77
        });
        assert_eq!(freed.get(), 1_866_400);
        assert_eq!(slot, 0);
        assert_eq!(ret, 0x77);
        let mut empty = 0u32;
        let ret = r614eh_56983c(&mut empty, 0xBEEF, |_| {
            panic!("zero slot must not call nfree_")
        });
        assert_eq!(ret, 0xBEEF);
        assert_eq!(empty, 0);
        assert_eq!(R614EH_CALLS[26], &[(16, 0x0054_5D40)]);
        assert_eq!(R614EH_BRANCHES[26], &[(10, 0x0056_9857)]);
        assert_eq!(
            R614EH_BLOCKS_5C6CE0_HEAD8[0],
            [0xB8, 0x03, 0, 0, 0xBC, 0x03, 0, 0]
        );
    }

    #[test]
    fn r614eh_57b2c0_stores_args_sets_57b2de_and_restores_eax() {
        assert_eq!(R614EH_BYTES_57B2DE_16[0].len(), 16);
        assert_eq!(
            &R614EH_BYTES_57B2DE_16[0][..8],
            &[0x55, 0x8B, 0xEC, 0x50, 0x53, 0x51, 0x56, 0x8B]
        );
        assert!(R614EH_BYTES_57B2DE_16
            .iter()
            .all(|w| *w == R614EH_BYTES_57B2DE_16[0]));
        let stores = RefCell::new(Vec::<(u32, u32)>::new());
        let mut a3 = 0x2000u32;
        let ret = r614eh_57b2c0(
            0x1000,
            0xAAAA,
            &mut a3,
            |addr, val| stores.borrow_mut().push((addr, val)),
            0xCAFE_BABE,
        );
        assert_eq!(ret, 0xCAFE_BABE);
        assert_eq!(*stores.borrow(), vec![(0x1008, 0xAAAA), (0x100C, 0x2000)]);
        assert_eq!(a3, 0x0057_B2DE);
        assert_eq!(
            &R614EH_CODE[27][0x14..0x1A],
            &[0xC7, 0, 0xDE, 0xB2, 0x57, 0]
        );
        assert_eq!(R614EH_EAS[27], 0x0057_B2C0);
        assert_eq!(R614EH_SIZES[27], 30);
    }

    #[test]
    fn r614eh_code_bytes_calls_tails_branches_match_dump() {
        assert_eq!(R614EH_DUMPS.len(), 7);
        assert_eq!(R614EH_EAS.len(), 28);
        assert_eq!(R614EH_SIZES.len(), 28);
        assert_eq!(R614EH_CODE.len(), 28);
        assert_eq!(R614EH_CALLS.len(), 28);
        assert_eq!(R614EH_TAILS.len(), 28);
        assert_eq!(R614EH_BRANCHES.len(), 28);
        assert_eq!(R614EH_EAS[0], 0x004A_31E0);
        assert_eq!(R614EH_SIZES[0], 27);
        assert_eq!(R614EH_EAS[27], 0x0057_B2C0);
        assert_eq!(R614EH_SIZES[27], 30);
        let mut calls = 0usize;
        let mut tails = 0usize;
        let mut branches = 0usize;
        for i in 0..28 {
            assert_eq!(
                R614EH_CODE[i].len(),
                R614EH_SIZES[i] as usize,
                "EA {:#x}",
                R614EH_EAS[i]
            );
            assert_eq!(
                r614eh_fnv64(R614EH_CODE[i]),
                R614EH_CODE_FNV64[i],
                "EA {:#x}",
                R614EH_EAS[i]
            );
            for &(off, target) in R614EH_CALLS[i] {
                assert_eq!(
                    R614EH_CODE[i][off as usize], 0xE8,
                    "EA {:#x}",
                    R614EH_EAS[i]
                );
                assert_eq!(
                    r614eh_rel32(R614EH_CODE[i], R614EH_EAS[i], off as usize),
                    Some(target),
                    "EA {:#x} call +{}",
                    R614EH_EAS[i],
                    off
                );
                calls += 1;
            }
            for &(off, target) in R614EH_TAILS[i] {
                let op = R614EH_CODE[i][off as usize];
                let decoded = match op {
                    0xE9 => r614eh_rel32(R614EH_CODE[i], R614EH_EAS[i], off as usize),
                    0xEB => r614eh_rel8(R614EH_CODE[i], R614EH_EAS[i], off as usize),
                    _ => None,
                };
                assert_eq!(
                    decoded,
                    Some(target),
                    "EA {:#x} jmp +{}",
                    R614EH_EAS[i],
                    off
                );
                assert!(
                    matches!(op, 0xE9 | 0xEB),
                    "EA {:#x} jmp opcode",
                    R614EH_EAS[i]
                );
                tails += 1;
            }
            for &(off, target) in R614EH_BRANCHES[i] {
                assert!(
                    matches!(R614EH_CODE[i][off as usize], 0x74 | 0x75),
                    "EA {:#x} jcc opcode",
                    R614EH_EAS[i]
                );
                assert_eq!(
                    r614eh_rel8(R614EH_CODE[i], R614EH_EAS[i], off as usize),
                    Some(target),
                    "EA {:#x} jcc +{}",
                    R614EH_EAS[i],
                    off
                );
                branches += 1;
            }
            assert_eq!(R614EH_CODE_SHA256[i].len(), 64);
            assert_ne!(R614EH_CODE_FNV64[i], 0);
        }
        assert_eq!((calls, tails, branches), (19, 2, 7));
        assert_eq!(R614EH_CALLS[9], &[(18, 0x0045_0D70)]);
        assert_eq!(R614EH_CALLS[15], &[(12, 0x0054_D020), (20, 0x0055_7E40)]);
        assert_eq!(R614EH_CALLS[19][0], (3, 0x0054_69B0));
        assert_eq!(R614EH_TAILS[19], &[(28, 0x0045_9DDD)]);
        assert_eq!(R614EH_TAILS[22], &[(28, 0x0051_722D)]);
        assert_eq!(R614EH_BRANCHES[5], &[(4, 0x0055_7968), (16, 0x0055_7968)]);
        assert_eq!(R614EH_BRANCHES[17], &[(10, 0x0046_76B0)]);
        for i in 1..=4 {
            assert_eq!(R614EH_CODE[i], R614EH_CODE[0]);
            assert_eq!(R614EH_CODE_SHA256[i], R614EH_CODE_SHA256[0]);
            assert_eq!(R614EH_CODE_FNV64[i], R614EH_CODE_FNV64[0]);
        }
    }
}
