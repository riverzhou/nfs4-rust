//! Round 613 Batch EC -- dump-numeric alignment of 28 tiny functions (17..22 B).
//!
//! Code bytes, direct call/jmp targets, indirect call slots and observed globals
//! come from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) via
//! `tools/research/dump_align_kit.py`, which maps VAs through each
//! `*.full.bin.ranges.json` sidecar.  No reference image or perceptual metric is
//! used.  All 28 bodies are byte-identical in 7/7 dumps.
//!
//! | EA | size | function | dump-disassembly semantics |
//! |---|---|---|---|
//! | 0x0056C9B0 | 17 | `sub_56C9B0` | return *(u8 *)(*a1)++; post-increment the pointer stored in dword[a1] |
//! | 0x00554300 | 18 | `sub_554300` | return sub_554240(0, a1, a2): eax=0, edx=a1, ebx=a2 |
//! | 0x00560610 | 18 | `sub_560610` | tail jmp sub_547CA1(eax=a1, edx=a2*4, ebx=dword_9EED20) |
//! | 0x00401080 | 19 | `sub_401080` | return sub_401060(0x1000000, 0): eax=0x1000000, edx=0 |
//! | 0x004BCB50 | 19 | `sub_4BCB50` | EAX identity via two stack slots; no side effects |
//! | 0x0054DCC0 | 20 | `sub_54DCC0` | sub_54CA30(a1,a2); sub_54A740(0x54DCC0); sub_55989D() (noreturn) |
//! | 0x0055B760 | 20 | `sub_55B760` | dword_5C597C=a1; return [0x9E7FD8](dword[a1+0x10]) |
//! | 0x00570190 | 20 | `sub_570190` | copy five dwords a1+8..a1+0x18 to a2; return 1 |
//! | 0x00574E70 | 20 | `sub_574E70` | sub_575F00(eax=a1, edx=4, ecx=this, ebx=0x5AAED8) |
//! | 0x00497280 | 21 | `sub_497280` | xor eax,eax; ret -> return 0 for every input |
//! | 0x004F85C0 | 21 | `sub_4F85C0` | OutputDebugStringA(0x59A9E3) via indirect slot [0x58F5E8] |
//! | 0x004F85E0 | 21 | `sub_4F85E0` | OutputDebugStringA(0x59AA2F) via indirect slot [0x58F5E8] |
//! | 0x0055F340 | 21 | `sub_55F340` | sub_575E40(eax=field[a1+0x3C], edx=a3, ecx=field, ebx=a2) |
//! | 0x0055F560 | 21 | `sub_55F560` | sub_575E40(eax=field[a1+0x3C], edx=a3, ecx=field, ebx=a2) |
//! | 0x00566980 | 21 | `sub_566980` | r=sub_566940(a1); r!=0 ? r : sub_566970(a1) |
//! | 0x0057B6C0 | 21 | `sub_57B6C0` | cdecl: dword[a1+4]=a2; return 0 |
//! | 0x0057B810 | 21 | `sub_57B810` | cdecl: dword[a1+4]=a2; return 0 (byte-identical to sub_57B6C0) |
//! | 0x0048F850 | 22 | `sub_48F850` | byte[a1+8] &= 0x7E; return 0 |
//! | 0x004A8960 | 22 | `sub_4A8960` | word[a1+0x5C]=0; return a1 |
//! | 0x004A8980 | 22 | `sub_4A8980` | word[a1+0x5C]=0; return a1 |
//! | 0x004A93D0 | 22 | `sub_4A93D0` | word[a1+0x5C]=0; return a1 |
//! | 0x004A93F0 | 22 | `sub_4A93F0` | word[a1+0x5C]=0; return a1 |
//! | 0x004A9960 | 22 | `sub_4A9960` | word[a1+0x5C]=0; return a1 |
//! | 0x004A9980 | 22 | `sub_4A9980` | word[a1+0x5C]=0; return a1 |
//! | 0x004A9F50 | 22 | `sub_4A9F50` | word[a1+0x5C]=0; return a1 |
//! | 0x004A9F70 | 22 | `sub_4A9F70` | word[a1+0x5C]=0; return a1 (all eight bodies byte-identical) |
//! | 0x004EC6F0 | 22 | `sub_4EC6F0` | dword_821B38 |= a1; return a1 |
//! | 0x00548BEC | 22 | `sub_548BEC` | sub_564F70(eax=a2, edx=a3, ebx=a4); incoming ECX overwritten by callee |

#![allow(dead_code)]

/// Dump order used by every `R613EC_*` per-dump array.
pub const R613EC_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

/// Entry EA, body size, and SHA-256/FNV-1a of the dumped code bytes (identical 7/7).
pub const R613EC_EAS: [u32; 28] = [
    0x0056C9B0, 0x00554300, 0x00560610, 0x00401080, 0x004BCB50, 0x0054DCC0, 0x0055B760, 0x00570190,
    0x00574E70, 0x00497280, 0x004F85C0, 0x004F85E0, 0x0055F340, 0x0055F560, 0x00566980, 0x0057B6C0,
    0x0057B810, 0x0048F850, 0x004A8960, 0x004A8980, 0x004A93D0, 0x004A93F0, 0x004A9960, 0x004A9980,
    0x004A9F50, 0x004A9F70, 0x004EC6F0, 0x00548BEC,
];

pub const R613EC_SIZES: [u16; 28] = [
    17, 18, 18, 19, 19, 20, 20, 20, 20, 21, 21, 21, 21, 21, 21, 21, 21, 22, 22, 22, 22, 22, 22, 22,
    22, 22, 22, 22,
];

pub const R613EC_CODE_SHA256: [&str; 28] = [
    "be8250cb02d2d206086cfefbed02ce5b8a66a1ff02061f4c9e11f066b09ef6c0",
    "8038f512a452061f72e9429aa1899f05a4e55f286a0d159f64cc0cdaad5da57b",
    "48a2a05e96ba5e02b289f9da49d4389ac76d8eb0c54272d9f2adaae7e595468e",
    "b7a4a4e4e65259d8440ea33e5504b0301ed08782979d30c45c4fad944d11612e",
    "ba23bc0e48356d465ae19fb903cb14afd6ed2194bc2b2de27279dd435c34a647",
    "eba74969cf46b1a047e9a739b5ca79354738431e250879ff96a6efffb1b429f9",
    "ad1dd3ae28ef4ad8653d59c1eda61227e80e89883b731ee0057874356b7484a4",
    "1b819bbcd70f1cc171613419a51a080d921fefcace50acdcdb337ed98ed279ff",
    "4f999dd9e5b4b7bd1d40186c0881329a0fb89dd773b6851aa7db0bf33dd69710",
    "e91dabca377e90608551414df93499ccaac673a6f9b0cb9c89ee2375dd822f83",
    "60fc180def7fd2cd2da39ccc2e58202954d38fd150a0b5072feb3d2315a459ba",
    "fa06e58b525b0ec5904f4d3d04cb66b21e8155953e9402eab1018dd16665ddb7",
    "8f7f35cd5ac23d1f49130d98b337c364bbc4456f244409e3e6a73eabbf630b63",
    "0c53871b63aee425cc9b868dfb158767b98c789138ebbe4403a885dbea8f054b",
    "f9b250ecf9e718614a36103b49923d16e14a756bc239ce48cfd0930680d93b37",
    "1b976b65eac8e05eabc95b050a072d83a5003200fc14420a7fa757e079fab39f",
    "1b976b65eac8e05eabc95b050a072d83a5003200fc14420a7fa757e079fab39f",
    "3fbb628012cf59a0dc9f601302fdcacf62dfffc4723f83c9130f0c9fc89a1a96",
    "88cb59b496b8c30a6ecb35df1d25edb2f8ca85cc494ecf555f5a79ca4f32ed4d",
    "88cb59b496b8c30a6ecb35df1d25edb2f8ca85cc494ecf555f5a79ca4f32ed4d",
    "88cb59b496b8c30a6ecb35df1d25edb2f8ca85cc494ecf555f5a79ca4f32ed4d",
    "88cb59b496b8c30a6ecb35df1d25edb2f8ca85cc494ecf555f5a79ca4f32ed4d",
    "88cb59b496b8c30a6ecb35df1d25edb2f8ca85cc494ecf555f5a79ca4f32ed4d",
    "88cb59b496b8c30a6ecb35df1d25edb2f8ca85cc494ecf555f5a79ca4f32ed4d",
    "88cb59b496b8c30a6ecb35df1d25edb2f8ca85cc494ecf555f5a79ca4f32ed4d",
    "88cb59b496b8c30a6ecb35df1d25edb2f8ca85cc494ecf555f5a79ca4f32ed4d",
    "c1c783400ca94139a208ddc8d5def48ee4a70a54c1c6f557edc4dc485dc28ebd",
    "314165233114c4196fae97f10f4372b895c2794d9bf5808454a0f924f7814609",
];

pub const R613EC_CODE_FNV64: [u64; 28] = [
    0x2B98E58A508325E6,
    0x0AAD7029005C5E32,
    0x2389B3BAC9F7A336,
    0x29E241C71B826503,
    0xADE55336F181E2A8,
    0x5126FC392AD5F764,
    0x14D9485C38728226,
    0xAC5CE7E37E1B5049,
    0xC4450273DD1547F0,
    0xC835F1DD39B2F919,
    0x33B338BE1D7E99F6,
    0x30D1C46359007275,
    0x97C45D138196B201,
    0x6E61B0658D3489FB,
    0xC87879566B447DAF,
    0x97E9BD3CB9D251EE,
    0x97E9BD3CB9D251EE,
    0x6C8C2F3B9379572F,
    0x03ADE927FE853433,
    0x03ADE927FE853433,
    0x03ADE927FE853433,
    0x03ADE927FE853433,
    0x03ADE927FE853433,
    0x03ADE927FE853433,
    0x03ADE927FE853433,
    0x03ADE927FE853433,
    0x3E0D0A705F9ACE15,
    0x8432510E638FD30C,
];

/// The dumped code bytes at each EA (`pairfinal`; identical in all 7 dumps).
pub const R613EC_CODE: [&[u8]; 28] = [
    &[
        0x51, 0x52, 0x8B, 0x10, 0x42, 0x31, 0xC9, 0x8A, 0x4A, 0xFF, 0x89, 0x10, 0x89, 0xC8, 0x5A,
        0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x89, 0xD3, 0x31, 0xC9, 0x89, 0xC2, 0x31, 0xC0, 0xE8, 0x31, 0xFF, 0xFF, 0xFF,
        0x59, 0x5B, 0xC3,
    ],
    &[
        0x89, 0xD0, 0x89, 0xDA, 0x8B, 0x1D, 0x20, 0xED, 0x9E, 0x00, 0xC1, 0xE2, 0x02, 0xE9, 0x7F,
        0x76, 0xFE, 0xFF,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0xB8, 0x00, 0x00, 0x00, 0x01, 0x31, 0xD2, 0xE8, 0xD0, 0xFF, 0xFF,
        0xFF, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0xE8, 0x6B, 0xED, 0xFF, 0xFF, 0xB8, 0xC0, 0xDC, 0x54, 0x00, 0xE8, 0x71, 0xCA, 0xFF, 0xFF,
        0xE8, 0xC9, 0xBB, 0x00, 0x00,
    ],
    &[
        0x51, 0x52, 0x8B, 0x50, 0x10, 0x52, 0xA3, 0x7C, 0x59, 0x5C, 0x00, 0xFF, 0x15, 0xD8, 0x7F,
        0x9E, 0x00, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x56, 0x57, 0x89, 0xD7, 0x8D, 0x70, 0x08, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xA5, 0xA5, 0xA5,
        0xA5, 0xA5, 0x5F, 0x5E, 0xC3,
    ],
    &[
        0x53, 0x52, 0xBB, 0xD8, 0xAE, 0x5A, 0x00, 0xBA, 0x04, 0x00, 0x00, 0x00, 0xE8, 0x7F, 0x10,
        0x00, 0x00, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x68, 0xE3, 0xA9, 0x59, 0x00, 0x2E, 0xFF, 0x15, 0xE8, 0xF5,
        0x58, 0x00, 0x5D, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x68, 0x2F, 0xAA, 0x59, 0x00, 0x2E, 0xFF, 0x15, 0xE8, 0xF5,
        0x58, 0x00, 0x5D, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x51, 0x89, 0xC1, 0x89, 0xD0, 0x89, 0xDA, 0x8B, 0x49, 0x3C, 0x89, 0xC3, 0x89, 0xC8, 0xE8,
        0xED, 0x6A, 0x01, 0x00, 0x59, 0xC3,
    ],
    &[
        0x51, 0x89, 0xC1, 0x89, 0xD0, 0x89, 0xDA, 0x8B, 0x49, 0x3C, 0x89, 0xC3, 0x89, 0xC8, 0xE8,
        0xCD, 0x68, 0x01, 0x00, 0x59, 0xC3,
    ],
    &[
        0x53, 0x89, 0xC3, 0xE8, 0xB8, 0xFF, 0xFF, 0xFF, 0x85, 0xC0, 0x75, 0x07, 0x89, 0xD8, 0xE8,
        0xDD, 0xFF, 0xFF, 0xFF, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x8B, 0xEC, 0x56, 0x8B, 0x75, 0x08, 0x8B, 0x45, 0x0C, 0x89, 0x46, 0x04, 0x5E, 0xB8,
        0x00, 0x00, 0x00, 0x00, 0xC9, 0xC3,
    ],
    &[
        0x55, 0x8B, 0xEC, 0x56, 0x8B, 0x75, 0x08, 0x8B, 0x45, 0x0C, 0x89, 0x46, 0x04, 0x5E, 0xB8,
        0x00, 0x00, 0x00, 0x00, 0xC9, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x80, 0x60, 0x08,
        0x7E, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x66, 0xC7, 0x40,
        0x5C, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x66, 0xC7, 0x40,
        0x5C, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x66, 0xC7, 0x40,
        0x5C, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x66, 0xC7, 0x40,
        0x5C, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x66, 0xC7, 0x40,
        0x5C, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x66, 0xC7, 0x40,
        0x5C, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x66, 0xC7, 0x40,
        0x5C, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x66, 0xC7, 0x40,
        0x5C, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x09, 0x05, 0x38,
        0x1B, 0x82, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x53, 0x8B, 0x44, 0x24, 0x08, 0x8B, 0x54, 0x24, 0x0C, 0x8B, 0x5C, 0x24, 0x10, 0xE8, 0x72,
        0xC3, 0x01, 0x00, 0x5B, 0xC2, 0x0C, 0x00,
    ],
];

/// Direct `call rel32` instructions as `(offset-in-body, target)`.
pub const R613EC_CALLS: [&[(u8, u32)]; 28] = [
    &[],
    &[(10, 0x554240)],
    &[],
    &[(11, 0x401060)],
    &[],
    &[(0, 0x54CA30), (10, 0x54A740), (15, 0x55989D)],
    &[],
    &[],
    &[(12, 0x575F00)],
    &[],
    &[],
    &[],
    &[(14, 0x575E40)],
    &[(14, 0x575E40)],
    &[(3, 0x566940), (14, 0x566970)],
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
    &[(13, 0x564F70)],
];

/// Direct `jmp rel32` tail calls as `(offset-in-body, target)`.
pub const R613EC_JUMPS: [&[(u8, u32)]; 28] = [
    &[],
    &[],
    &[(13, 0x547CA1)],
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
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
];

/// Indirect `call dword ptr [slot]` sites as `(offset-in-body, slot VA)`.
pub const R613EC_INDIRECT: [&[(u8, u32)]; 28] = [
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[(11, 0x9E7FD8)],
    &[],
    &[],
    &[],
    &[(10, 0x58F5E8)],
    &[(10, 0x58F5E8)],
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
];

// ---------------------------------------------------------------------------
// Dump-observed globals (7 values in R613EC_DUMPS order).
// ---------------------------------------------------------------------------

/// `R613EC_DWORD_9EED20` = 0x009EED20.
pub const R613EC_DWORD_9EED20: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

/// `R613EC_DWORD_5C597C` = 0x005C597C.
pub const R613EC_DWORD_5C597C: [u32; 7] = [
    0x092D5EF8, 0x06945EF8, 0x069F5EF8, 0x06965EF8, 0x06945EF8, 0x0686E490, 0x068C5EF8,
];

/// `R613EC_SLOT_9E7FD8` = 0x009E7FD8.
pub const R613EC_SLOT_9E7FD8: [u32; 7] = [
    0x71291960, 0x734E20D0, 0x734E20D0, 0x734E20D0, 0x734E20D0, 0x732016D0, 0x732016D0,
];

/// `R613EC_STR_5AAED8` = 0x005AAED8 (NUL-terminated C string).
pub const R613EC_STR_5AAED8: [&str; 7] = [
    "ATA\r", "ATA\r", "ATA\r", "ATA\r", "ATA\r", "ATA\r", "ATA\r",
];

/// `R613EC_STR_59A9E3` = 0x0059A9E3 (NUL-terminated C string).
pub const R613EC_STR_59A9E3: [&str; 7] = [
    "You have called a function that does not exist within the DLL you loaded.\r\n",
    "You have called a function that does not exist within the DLL you loaded.\r\n",
    "You have called a function that does not exist within the DLL you loaded.\r\n",
    "You have called a function that does not exist within the DLL you loaded.\r\n",
    "You have called a function that does not exist within the DLL you loaded.\r\n",
    "You have called a function that does not exist within the DLL you loaded.\r\n",
    "You have called a function that does not exist within the DLL you loaded.\r\n",
];

/// `R613EC_STR_59AA2F` = 0x0059AA2F (NUL-terminated C string).
pub const R613EC_STR_59AA2F: [&str; 7] = [
    "You have called a function that in a DLL that has been unloaded.\r\n",
    "You have called a function that in a DLL that has been unloaded.\r\n",
    "You have called a function that in a DLL that has been unloaded.\r\n",
    "You have called a function that in a DLL that has been unloaded.\r\n",
    "You have called a function that in a DLL that has been unloaded.\r\n",
    "You have called a function that in a DLL that has been unloaded.\r\n",
    "You have called a function that in a DLL that has been unloaded.\r\n",
];

/// `R613EC_SLOT_58F5E8` = 0x0058F5E8.
pub const R613EC_SLOT_58F5E8: [u32; 7] = [
    0x76199350, 0x76199350, 0x76199350, 0x76199350, 0x76199350, 0x76729350, 0x76729350,
];

/// `R613EC_DWORD_821B38` = 0x00821B38.
pub const R613EC_DWORD_821B38: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

// Decode the rel32 target of a direct call/jmp at `off` in a dumped body.
pub fn r613ec_rel32_target(code: &[u8], ea: u32, off: usize, opcode: u8) -> Option<u32> {
    let end = off.checked_add(5)?;
    if *code.get(off)? != opcode {
        return None;
    }
    let rel = i32::from_le_bytes([
        *code.get(off + 1)?,
        *code.get(off + 2)?,
        *code.get(off + 3)?,
        *code.get(off + 4)?,
    ]);
    Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
}

pub fn r613ec_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    r613ec_rel32_target(code, ea, off, 0xE8)
}

pub fn r613ec_jmp_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    r613ec_rel32_target(code, ea, off, 0xE9)
}

/// Decode the absolute slot of `call dword ptr [disp32]` / `cs:[disp32]`.
pub fn r613ec_indirect_slot(code: &[u8], off: usize) -> Option<u32> {
    let b0 = *code.get(off)?;
    let b1 = *code.get(off + 1)?;
    let d = if b0 == 0xFF && b1 == 0x15 {
        off + 2
    } else if b0 == 0x2E && b1 == 0xFF && *code.get(off + 2)? == 0x15 {
        off + 3
    } else {
        return None;
    };
    let disp = code.get(d..d + 4)?;
    Some(u32::from_le_bytes([disp[0], disp[1], disp[2], disp[3]]))
}

// ===========================================================================
// Function bodies (EA order)
// ===========================================================================

/// `sub_56C9B0` @ 0x0056C9B0: `return *(u8 *)(*a1)++`; reads the byte at the
/// pointer stored in `dword[a1]`, post-increments that pointer, returns the
/// zero-extended byte (`mov cl,[edx-1]; mov eax,ecx`).
pub fn r613ec_56c9b0(ptr_slot: &mut u32, read_byte: impl FnOnce(u32) -> u8) -> u32 {
    let old = *ptr_slot;
    *ptr_slot = old.wrapping_add(1);
    u32::from(read_byte(old))
}

/// `sub_554300` @ 0x00554300: `return sub_554240(0, a1, a2)` with the callee
/// taking (eax=0, edx=a1, ebx=a2).
pub fn r613ec_554300(a1: u32, a2: u32, callee: impl FnOnce(u32, u32, u32) -> u32) -> u32 {
    callee(0, a1, a2)
}

/// `sub_560610` @ 0x00560610: tail-jumps to `sub_547CA1(eax=a1, edx=a2*4,
/// ebx=dword_9EED20)` (`shl edx,2`).
pub fn r613ec_560610(
    a1: u32,
    a2: u32,
    fill_9eed20: u32,
    callee: impl FnOnce(u32, u32, u32) -> u32,
) -> u32 {
    callee(a1, a2.wrapping_shl(2), fill_9eed20)
}

/// `sub_401080` @ 0x00401080: `return sub_401060(0x1000000, 0)` (`xor edx,edx`).
pub fn r613ec_401080(callee: impl FnOnce(u32, u32) -> u32) -> u32 {
    callee(0x0100_0000, 0)
}

/// `sub_4BCB50` @ 0x004BCB50: stores EAX in two stack slots and reloads it;
/// no side effects, so the caller-visible EAX is unchanged.
pub fn r613ec_4bcb50(a1: u32) -> u32 {
    a1
}

/// `sub_54DCC0` @ 0x0054DCC0: `sub_54CA30(a1, a2); sub_54A740(0x54DCC0);
/// sub_55989D();` -- the last call never returns (`sub_55989D` -> sub_546BB4).
pub fn r613ec_54dcc0(
    a1: u32,
    a2: u32,
    first: impl FnOnce(u32, u32),
    register: impl FnOnce(u32),
    last: impl FnOnce(),
) {
    first(a1, a2);
    register(0x0054_DCC0);
    last();
}

/// `sub_55B760` @ 0x0055B760: `dword_5C597C = a1; return [0x9E7FD8](dword[a1+0x10])`.
pub fn r613ec_55b760(
    a1: u32,
    field_10: u32,
    slot_5c597c: &mut u32,
    callee: impl FnOnce(u32) -> u32,
) -> u32 {
    *slot_5c597c = a1;
    callee(field_10)
}

/// `sub_570190` @ 0x00570190: five `movsd` copies from `a1+8` to `a2`
/// (`dword[a1+8..a1+0x18]`), returns 1.
pub fn r613ec_570190(src: &[u32; 7], dst: &mut [u32; 5]) -> u32 {
    dst.copy_from_slice(&src[2..7]);
    1
}

/// `sub_574E70` @ 0x00574E70: `ebx = 0x5AAED8; edx = 4; jmp/call sub_575F00`
/// with EAX and ECX passed through unchanged (a1@eax, a2@edx, a3@ecx, a4@ebx).
pub fn r613ec_574e70(
    eax_in: u32,
    ecx_in: u32,
    callee: impl FnOnce(u32, u32, u32, u32) -> u32,
) -> u32 {
    callee(eax_in, 4, ecx_in, 0x005A_AED8)
}

/// `sub_497280` @ 0x00497280: saves/restores EAX through two stack slots, then
/// `xor eax,eax`; returns 0 for every input.
pub fn r613ec_497280(_a1: u32) -> u32 {
    0
}

/// `sub_4F85C0` @ 0x004F85C0: `OutputDebugStringA(0x59A9E3)` through the
/// indirect slot `[0x58F5E8]`.
pub fn r613ec_4f85c0(debug: impl FnOnce(&[u8])) {
    debug(R613EC_STR_59A9E3[0].as_bytes());
}

/// `sub_4F85E0` @ 0x004F85E0: `OutputDebugStringA(0x59AA2F)` through the
/// indirect slot `[0x58F5E8]`.
pub fn r613ec_4f85e0(debug: impl FnOnce(&[u8])) {
    debug(R613EC_STR_59AA2F[0].as_bytes());
}

/// Field loaded by `sub_55F340` / `sub_55F560` from their first object.
pub const R613EC_55F340_FIELD: u32 = 0x3C;

/// `sub_55F340` @ 0x0055F340: loads `ecx = dword[a1+0x3C]`, then calls
/// `sub_575E40(eax=field, edx=a3, ecx=field, ebx=a2)`.
pub fn r613ec_55f340(
    a2: u32,
    a3: u32,
    field_3c: u32,
    callee: impl FnOnce(u32, u32, u32, u32) -> u32,
) -> u32 {
    callee(field_3c, a3, field_3c, a2)
}

/// `sub_55F560` @ 0x0055F560: same register transfer as `sub_55F340` with the
/// call at its own address (+14 -> 0x575E40).
pub fn r613ec_55f560(
    a2: u32,
    a3: u32,
    field_3c: u32,
    callee: impl FnOnce(u32, u32, u32, u32) -> u32,
) -> u32 {
    callee(field_3c, a3, field_3c, a2)
}

/// `sub_566980` @ 0x00566980: `r = sub_566940(a1); if r == 0 { r = sub_566970(a1) }; r`.
pub fn r613ec_566980(
    a1: u32,
    first: impl FnOnce(u32) -> u32,
    second: impl FnOnce(u32) -> u32,
) -> u32 {
    let r = first(a1);
    if r == 0 {
        second(a1)
    } else {
        r
    }
}

/// `sub_57B6C0` @ 0x0057B6C0: cdecl `dword[a1+4] = a2; return 0`.
pub fn r613ec_57b6c0(obj: &mut [u32; 2], a2: u32) -> u32 {
    obj[1] = a2;
    0
}

/// `sub_57B810` @ 0x0057B810: byte-identical to `sub_57B6C0`.
pub fn r613ec_57b810(obj: &mut [u32; 2], a2: u32) -> u32 {
    obj[1] = a2;
    0
}

/// `sub_48F850` @ 0x0048F850: `byte[a1+8] &= 0x7E; return 0`.
pub fn r613ec_48f850(obj: &mut [u8; 9]) -> u32 {
    obj[8] &= 0x7E;
    0
}

/// Offset of the zeroed u16 in the eight `sub_4A89xx..sub_4A9Fxx` functions.
pub const R613EC_ZERO_WORD_OFFSET: usize = 0x5C;

fn r613ec_zero_word_5c(obj: &mut [u8; 0x60]) {
    obj[0x5C] = 0;
    obj[0x5D] = 0;
}

/// `sub_4A8960` @ 0x004A8960: `word[a1+0x5C] = 0; return a1`.
pub fn r613ec_4a8960(a1: u32, obj: &mut [u8; 0x60]) -> u32 {
    r613ec_zero_word_5c(obj);
    a1
}

/// `sub_4A8980` @ 0x004A8980: `word[a1+0x5C] = 0; return a1`.
pub fn r613ec_4a8980(a1: u32, obj: &mut [u8; 0x60]) -> u32 {
    r613ec_zero_word_5c(obj);
    a1
}

/// `sub_4A93D0` @ 0x004A93D0: `word[a1+0x5C] = 0; return a1`.
pub fn r613ec_4a93d0(a1: u32, obj: &mut [u8; 0x60]) -> u32 {
    r613ec_zero_word_5c(obj);
    a1
}

/// `sub_4A93F0` @ 0x004A93F0: `word[a1+0x5C] = 0; return a1`.
pub fn r613ec_4a93f0(a1: u32, obj: &mut [u8; 0x60]) -> u32 {
    r613ec_zero_word_5c(obj);
    a1
}

/// `sub_4A9960` @ 0x004A9960: `word[a1+0x5C] = 0; return a1`.
pub fn r613ec_4a9960(a1: u32, obj: &mut [u8; 0x60]) -> u32 {
    r613ec_zero_word_5c(obj);
    a1
}

/// `sub_4A9980` @ 0x004A9980: `word[a1+0x5C] = 0; return a1`.
pub fn r613ec_4a9980(a1: u32, obj: &mut [u8; 0x60]) -> u32 {
    r613ec_zero_word_5c(obj);
    a1
}

/// `sub_4A9F50` @ 0x004A9F50: `word[a1+0x5C] = 0; return a1`.
pub fn r613ec_4a9f50(a1: u32, obj: &mut [u8; 0x60]) -> u32 {
    r613ec_zero_word_5c(obj);
    a1
}

/// `sub_4A9F70` @ 0x004A9F70: `word[a1+0x5C] = 0; return a1`.
pub fn r613ec_4a9f70(a1: u32, obj: &mut [u8; 0x60]) -> u32 {
    r613ec_zero_word_5c(obj);
    a1
}

/// `sub_4EC6F0` @ 0x004EC6F0: `dword_821B38 |= a1; return a1`.
pub fn r613ec_4ec6f0(a1: u32, flag_821b38: &mut u32) -> u32 {
    *flag_821b38 |= a1;
    a1
}

/// `sub_548BEC` @ 0x00548BEC: thiscall wrapper that loads `eax=a2, edx=a3,
/// ebx=a4` from the stack and calls `sub_564F70` (which overwrites ECX with
/// EBX before reading it, so `this` is not consumed).
pub fn r613ec_548bec(
    _this: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    callee: impl FnOnce(u32, u32, u32) -> u32,
) -> u32 {
    callee(a2, a3, a4)
}

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn r613ec_code_bytes_and_call_targets_match_dump() {
        assert_eq!(R613EC_EAS.len(), 28);
        assert_eq!(R613EC_SIZES.len(), 28);
        assert_eq!(R613EC_CODE.len(), 28);
        assert_eq!(R613EC_CALLS.len(), 28);
        assert_eq!(R613EC_JUMPS.len(), 28);
        assert_eq!(R613EC_INDIRECT.len(), 28);
        assert_eq!(R613EC_EAS[0], 0x0056_C9B0);
        assert_eq!(R613EC_SIZES[0], 17);
        assert_eq!(R613EC_EAS[27], 0x0054_8BEC);
        assert_eq!(R613EC_SIZES[27], 22);
        let mut calls = 0usize;
        let mut jumps = 0usize;
        let mut indirect = 0usize;
        for i in 0..28 {
            assert_eq!(
                R613EC_CODE[i].len(),
                R613EC_SIZES[i] as usize,
                "EA {:#x}",
                R613EC_EAS[i]
            );
            for &(off, target) in R613EC_CALLS[i] {
                assert_eq!(
                    r613ec_call_target(R613EC_CODE[i], R613EC_EAS[i], off as usize),
                    Some(target),
                    "EA {:#x} call at +{}",
                    R613EC_EAS[i],
                    off
                );
                calls += 1;
            }
            for &(off, target) in R613EC_JUMPS[i] {
                assert_eq!(
                    r613ec_jmp_target(R613EC_CODE[i], R613EC_EAS[i], off as usize),
                    Some(target),
                    "EA {:#x} jmp at +{}",
                    R613EC_EAS[i],
                    off
                );
                jumps += 1;
            }
            for &(off, slot) in R613EC_INDIRECT[i] {
                assert_eq!(
                    r613ec_indirect_slot(R613EC_CODE[i], off as usize),
                    Some(slot),
                    "EA {:#x} indirect call at +{}",
                    R613EC_EAS[i],
                    off
                );
                indirect += 1;
            }
        }
        assert_eq!(calls, 11);
        assert_eq!(jumps, 1);
        assert_eq!(indirect, 3);
        assert_eq!(
            R613EC_CODE_SHA256[0],
            "be8250cb02d2d206086cfefbed02ce5b8a66a1ff02061f4c9e11f066b09ef6c0"
        );
        assert_eq!(R613EC_CODE_FNV64[0], 0x2B98_E58A_5083_25E6);
        assert_eq!(R613EC_CODE[15], R613EC_CODE[16]);
        assert_eq!(R613EC_CODE_SHA256[15], R613EC_CODE_SHA256[16]);
        for i in 18..26 {
            assert_eq!(R613EC_CODE[i], R613EC_CODE[18]);
            assert_eq!(R613EC_CODE_SHA256[i], R613EC_CODE_SHA256[18]);
        }
    }

    #[test]
    fn r613ec_56c9b0_reads_byte_and_postincrements_pointer() {
        let mut slot = 0x1000u32;
        let mut seen = 0u32;
        let ret = r613ec_56c9b0(&mut slot, |p| {
            seen = p;
            0xAB
        });
        assert_eq!(seen, 0x1000);
        assert_eq!(slot, 0x1001);
        assert_eq!(ret, 0xAB);
        let mut wrap = u32::MAX;
        assert_eq!(
            r613ec_56c9b0(&mut wrap, |p| {
                assert_eq!(p, u32::MAX);
                0xFF
            }),
            0xFF
        );
        assert_eq!(wrap, 0);
        assert!(R613EC_CALLS[0].is_empty());
    }

    #[test]
    fn r613ec_554300_forwards_zero_a1_a2_to_554240() {
        let mut got = (0u32, 0u32, 0u32);
        let ret = r613ec_554300(0x1111, 0x2222, |a, b, c| {
            got = (a, b, c);
            0x3333
        });
        assert_eq!(got, (0, 0x1111, 0x2222));
        assert_eq!(ret, 0x3333);
        assert_eq!(R613EC_CALLS[1], &[(10, 0x0055_4240)]);
    }

    #[test]
    fn r613ec_560610_tailcalls_547ca1_with_a2_times_4_and_9eed20_fill() {
        assert_eq!(R613EC_DWORD_9EED20, [0; 7]);
        for i in 0..7 {
            let mut got = (0u32, 0u32, 0u32);
            let ret = r613ec_560610(0x1111, 0x20, R613EC_DWORD_9EED20[i], |a, b, c| {
                got = (a, b, c);
                0x4444
            });
            assert_eq!(got, (0x1111, 0x80, 0));
            assert_eq!(ret, 0x4444);
        }
        let mut got = (0u32, 0u32);
        let ret = r613ec_560610(1, 0x4000_0000, 7, |a, b, c| {
            got = (a, b);
            assert_eq!(c, 7);
            9
        });
        assert_eq!(ret, 9);
        assert_eq!(got, (1, 0));
        assert_eq!(R613EC_JUMPS[2], &[(13, 0x0054_7CA1)]);
    }

    #[test]
    fn r613ec_401080_calls_401060_with_0x1000000_and_zero_edx() {
        let mut got = (0u32, 0u32);
        let ret = r613ec_401080(|a, b| {
            got = (a, b);
            0x5555
        });
        assert_eq!(got, (0x0100_0000, 0));
        assert_eq!(ret, 0x5555);
        assert_eq!(R613EC_CALLS[3], &[(11, 0x0040_1060)]);
    }

    #[test]
    fn r613ec_4bcb50_preserves_eax_through_two_stack_slots() {
        assert_eq!(r613ec_4bcb50(0), 0);
        assert_eq!(r613ec_4bcb50(0xDEAD_BEEF), 0xDEAD_BEEF);
        assert!(R613EC_CALLS[4].is_empty());
    }

    #[test]
    fn r613ec_54dcc0_calls_54ca30_then_registers_self_and_calls_55989d() {
        let log = std::cell::RefCell::new(Vec::<u32>::new());
        r613ec_54dcc0(
            0x11,
            0x22,
            |a, b| {
                log.borrow_mut().push(0x1000 + a);
                log.borrow_mut().push(b);
            },
            |p| log.borrow_mut().push(p),
            || log.borrow_mut().push(0x9999),
        );
        assert_eq!(log.into_inner(), vec![0x1011, 0x22, 0x0054_DCC0, 0x9999]);
        assert_eq!(
            R613EC_CALLS[5],
            &[(0, 0x0054_CA30), (10, 0x0054_A740), (15, 0x0055_989D)]
        );
    }

    #[test]
    fn r613ec_55b760_stores_a1_in_5c597c_and_calls_slot_9e7fd8_with_field_10() {
        assert_eq!(
            R613EC_DWORD_5C597C,
            [
                0x092D_5EF8,
                0x0694_5EF8,
                0x069F_5EF8,
                0x0696_5EF8,
                0x0694_5EF8,
                0x0686_E490,
                0x068C_5EF8
            ]
        );
        assert_eq!(
            R613EC_SLOT_9E7FD8,
            [
                0x7129_1960,
                0x734E_20D0,
                0x734E_20D0,
                0x734E_20D0,
                0x734E_20D0,
                0x7320_16D0,
                0x7320_16D0
            ]
        );
        for i in 0..7 {
            let mut slot = R613EC_DWORD_5C597C[i];
            let mut got = 0u32;
            let ret = r613ec_55b760(0x1111, 0x2222, &mut slot, |f| {
                got = f;
                0x3333
            });
            assert_eq!(slot, 0x1111);
            assert_eq!(got, 0x2222);
            assert_eq!(ret, 0x3333);
        }
        assert_eq!(R613EC_INDIRECT[6], &[(11, 0x009E_7FD8)]);
    }

    #[test]
    fn r613ec_570190_copies_five_dwords_from_a1_plus_8() {
        let src = [0x10u32, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16];
        let mut dst = [0u32; 5];
        assert_eq!(r613ec_570190(&src, &mut dst), 1);
        assert_eq!(dst, [0x12, 0x13, 0x14, 0x15, 0x16]);
        assert!(R613EC_CALLS[7].is_empty());
    }

    #[test]
    fn r613ec_574e70_calls_575f00_with_eax_4_ecx_and_5aaed8() {
        assert_eq!(R613EC_STR_5AAED8, ["ATA\r"; 7]);
        let mut got = (0u32, 0u32, 0u32, 0u32);
        let ret = r613ec_574e70(0x1111, 0x2222, |a, b, c, d| {
            got = (a, b, c, d);
            0x3333
        });
        assert_eq!(got, (0x1111, 4, 0x2222, 0x005A_AED8));
        assert_eq!(ret, 0x3333);
        assert_eq!(R613EC_CALLS[8], &[(12, 0x0057_5F00)]);
    }

    #[test]
    fn r613ec_497280_returns_zero_ignoring_eax() {
        assert_eq!(r613ec_497280(0), 0);
        assert_eq!(r613ec_497280(0xFFFF_FFFF), 0);
        assert!(R613EC_CALLS[9].is_empty());
    }

    #[test]
    fn r613ec_4f85c0_reports_missing_dll_function_string() {
        assert_eq!(
            R613EC_STR_59A9E3[0],
            "You have called a function that does not exist within the DLL you loaded.\r\n"
        );
        assert_eq!(R613EC_STR_59A9E3[6], R613EC_STR_59A9E3[0]);
        let mut seen = Vec::new();
        r613ec_4f85c0(|s| seen.extend_from_slice(s));
        assert_eq!(seen, R613EC_STR_59A9E3[0].as_bytes());
        assert_eq!(R613EC_INDIRECT[10], &[(10, 0x0058_F5E8)]);
    }

    #[test]
    fn r613ec_4f85e0_reports_unloaded_dll_function_string() {
        assert_eq!(
            R613EC_STR_59AA2F[0],
            "You have called a function that in a DLL that has been unloaded.\r\n"
        );
        assert_eq!(R613EC_STR_59AA2F[6], R613EC_STR_59AA2F[0]);
        let mut seen = Vec::new();
        r613ec_4f85e0(|s| seen.extend_from_slice(s));
        assert_eq!(seen, R613EC_STR_59AA2F[0].as_bytes());
        assert_eq!(R613EC_INDIRECT[11], &[(10, 0x0058_F5E8)]);
    }

    #[test]
    fn r613ec_55f340_loads_field_3c_and_forwards_a3_a2_to_575e40() {
        assert_eq!(R613EC_55F340_FIELD, 0x3C);
        let mut got = (0u32, 0u32, 0u32, 0u32);
        let ret = r613ec_55f340(0x2222, 0x3333, 0x4444, |a, b, c, d| {
            got = (a, b, c, d);
            0x5555
        });
        assert_eq!(got, (0x4444, 0x3333, 0x4444, 0x2222));
        assert_eq!(ret, 0x5555);
        assert_eq!(R613EC_CALLS[12], &[(14, 0x0057_5E40)]);
    }

    #[test]
    fn r613ec_55f560_loads_field_3c_and_forwards_a3_a2_to_575e40() {
        assert_eq!(R613EC_55F340_FIELD, 0x3C);
        let mut got = (0u32, 0u32, 0u32, 0u32);
        let ret = r613ec_55f560(0x2222, 0x3333, 0x4444, |a, b, c, d| {
            got = (a, b, c, d);
            0x5555
        });
        assert_eq!(got, (0x4444, 0x3333, 0x4444, 0x2222));
        assert_eq!(ret, 0x5555);
        assert_eq!(R613EC_CALLS[13], &[(14, 0x0057_5E40)]);
    }

    #[test]
    fn r613ec_566980_falls_back_to_566970_when_566940_returns_zero() {
        let second_called = Cell::new(false);
        let ret = r613ec_566980(
            0x1111,
            |a| {
                assert_eq!(a, 0x1111);
                1
            },
            |_| {
                second_called.set(true);
                2
            },
        );
        assert_eq!(ret, 1);
        assert!(!second_called.get());
        let seen = Cell::new((0u32, 0u32));
        let ret = r613ec_566980(
            0x2222,
            |a| {
                seen.set((a, seen.get().1));
                0
            },
            |a| {
                seen.set((seen.get().0, a));
                0x3333
            },
        );
        assert_eq!(ret, 0x3333);
        assert_eq!(seen.get(), (0x2222, 0x2222));
        assert_eq!(R613EC_CALLS[14], &[(3, 0x0056_6940), (14, 0x0056_6970)]);
    }

    #[test]
    fn r613ec_57b6c0_stores_a2_at_dword_plus_4_returns_zero() {
        let mut obj = [0xAAAA_AAAAu32, 0xBBBB_BBBB];
        assert_eq!(r613ec_57b6c0(&mut obj, 0x1234_5678), 0);
        assert_eq!(obj, [0xAAAA_AAAA, 0x1234_5678]);
        assert!(R613EC_CALLS[15].is_empty());
    }

    #[test]
    fn r613ec_57b810_stores_a2_at_dword_plus_4_returns_zero() {
        let mut obj = [0xAAAA_AAAAu32, 0xBBBB_BBBB];
        assert_eq!(r613ec_57b810(&mut obj, 0x1234_5678), 0);
        assert_eq!(obj, [0xAAAA_AAAA, 0x1234_5678]);
        assert!(R613EC_CALLS[16].is_empty());
    }

    #[test]
    fn r613ec_48f850_and_masks_byte_plus_8_with_7e_returns_zero() {
        let mut obj = [0xAAu8; 9];
        obj[8] = 0xFF;
        assert_eq!(r613ec_48f850(&mut obj), 0);
        assert_eq!(obj[8], 0x7E);
        assert!(obj[..8].iter().all(|&b| b == 0xAA));
        let mut obj = [0u8; 9];
        obj[8] = 0x81;
        assert_eq!(r613ec_48f850(&mut obj), 0);
        assert_eq!(obj[8], 0);
        assert!(R613EC_CALLS[17].is_empty());
    }

    fn check_zero_word_5c(f: fn(u32, &mut [u8; 0x60]) -> u32) {
        let mut obj = [0xAAu8; 0x60];
        assert_eq!(f(0x1234_5678, &mut obj), 0x1234_5678);
        assert_eq!(&obj[0x5C..0x5E], &[0, 0]);
        assert!(obj[..0x5C].iter().all(|&b| b == 0xAA));
        assert!(obj[0x5E..].iter().all(|&b| b == 0xAA));
    }

    #[test]
    fn r613ec_4a8960_zeroes_word_at_5c_and_returns_a1() {
        assert_eq!(R613EC_ZERO_WORD_OFFSET, 0x5C);
        check_zero_word_5c(r613ec_4a8960);
    }

    #[test]
    fn r613ec_4a8980_zeroes_word_at_5c_and_returns_a1() {
        check_zero_word_5c(r613ec_4a8980);
    }

    #[test]
    fn r613ec_4a93d0_zeroes_word_at_5c_and_returns_a1() {
        check_zero_word_5c(r613ec_4a93d0);
    }

    #[test]
    fn r613ec_4a93f0_zeroes_word_at_5c_and_returns_a1() {
        check_zero_word_5c(r613ec_4a93f0);
    }

    #[test]
    fn r613ec_4a9960_zeroes_word_at_5c_and_returns_a1() {
        check_zero_word_5c(r613ec_4a9960);
    }

    #[test]
    fn r613ec_4a9980_zeroes_word_at_5c_and_returns_a1() {
        check_zero_word_5c(r613ec_4a9980);
    }

    #[test]
    fn r613ec_4a9f50_zeroes_word_at_5c_and_returns_a1() {
        check_zero_word_5c(r613ec_4a9f50);
    }

    #[test]
    fn r613ec_4a9f70_zeroes_word_at_5c_and_returns_a1() {
        check_zero_word_5c(r613ec_4a9f70);
    }

    #[test]
    fn r613ec_4ec6f0_ors_a1_into_821b38_and_returns_a1() {
        assert_eq!(R613EC_DWORD_821B38, [0; 7]);
        for i in 0..7 {
            let mut flag = R613EC_DWORD_821B38[i];
            assert_eq!(r613ec_4ec6f0(0x8000_0001, &mut flag), 0x8000_0001);
            assert_eq!(flag, 0x8000_0001);
        }
        let mut flag = 0x55;
        assert_eq!(r613ec_4ec6f0(0xAA, &mut flag), 0xAA);
        assert_eq!(flag, 0xFF);
    }

    #[test]
    fn r613ec_548bec_forwards_a2_a3_a4_to_564f70_as_eax_edx_ebx() {
        let mut got = (0u32, 0u32, 0u32);
        let ret = r613ec_548bec(0x1111, 0x2222, 0x3333, 0x4444, |a, b, c| {
            got = (a, b, c);
            0x5555
        });
        assert_eq!(got, (0x2222, 0x3333, 0x4444));
        assert_eq!(ret, 0x5555);
        assert_eq!(R613EC_CALLS[27], &[(13, 0x0056_4F70)]);
    }
}
