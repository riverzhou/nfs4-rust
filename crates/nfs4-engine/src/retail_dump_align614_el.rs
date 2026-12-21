//! Round 614 Batch EL -- dump-numeric alignment of 28 tiny functions (41..43 B).
//!
//! Evidence: code bytes, direct call/branch targets, immediates and data globals
//! come from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 28 bodies are byte-identical in 7/7 dumps.  No image or perceptual metric
//! is used.  IAT name `LeaveCriticalSection` (0x58F5D0) matches
//! `re/ida/out/imports.json` at the same EA.
//!
//! | EA | size | dump-disassembly semantics |
//! |---|---|---|
//! | 0x0055E020 | 41 | `p=plib_malloc_567C40(a1); v=55CFE0(5,a4,p,a3); [v+0x18]=a1; [v+0x28]=a2; return 55D0D0(v)` |
//! | 0x005601F0 | 41 | `v=55E000(a1,a2,a3,0); if v==0 return 0; 55DC50(v); return 55DB00(eax=v,esi=a4)` |
//! | 0x00560290 | 41 | `v=55E120(edx=a1,ecx=a2,ebx=0); if v==0 return 0; 55DC50(v); return 55DB00(eax=v,esi=a3)` |
//! | 0x005602C0 | 41 | `v=55DEB0(eax=a1,ebx=0); if v==0 return 0; 55DC50(v); return 55DB00(eax=v,esi=a2)` |
//! | 0x005602F0 | 41 | `v=55DEE0(eax=a1,ebx=0); if v==0 return 0; 55DC50(v); return 55DB00(eax=v,esi=a2)` |
//! | 0x0056B110 | 41 | `buf[0x1900]; [0xA11338](ecx=a1,edx=&buf); return [0xA11334](eax=&buf,edx=a2,ebx=a1)` |
//! | 0x0042E470 | 42 | `54A5F0(eax=0x7F); 41F4C0(eax=0,edx=0); return 41F4C0(eax=100,edx=[0x7C3CF0])` |
//! | 0x00463720 | 42 | `if a1!=0: byte[a2]=1; dword[[0x682108]+0x58]=4; return 0` |
//! | 0x00463B80 | 42 | `return 0; dead stack copies/post-inc of eax,edx (shared 42B body)` |
//! | 0x00465C80 | 42 | `return 0; same shared 42B body as sub_463B80` |
//! | 0x00476390 | 42 | `return 0; same shared 42B body as sub_463B80` |
//! | 0x004870E0 | 42 | `46E4D0(eax=0,edx=[0x7C3ECC],ecx=this); return 0` |
//! | 0x0048B1C0 | 42 | `byte[[0x5B7B2C]+0xB] ^= 0x40; return 0` |
//! | 0x0048B1F0 | 42 | `byte[[0x5B7B2C]+0xB] ^= 0x01; return 0` |
//! | 0x004945B0 | 42 | `test byte[a1+8]&1; both paths return 0 (dead stack incs only in bit0==0 path)` |
//! | 0x00494E50 | 42 | `return 547C8C(eax=0x72945C,edx=0x880) (memset-like zero fill of 2176 B)` |
//! | 0x00494EA0 | 42 | `same as sub_494E50; only the rel32 displacement at +33/+34 differs` |
//! | 0x004A3150 | 42 | `v=f32(4BC7E0(a1,0)); 4B1980(v) -> f32[0x5B9304]=v+1.0; return v bits in eax` |
//! | 0x004AABF0 | 42 | `return 0; dead stack copies take a1->[ebp-8], a2->[ebp-4] (unique 42B body)` |
//! | 0x0054C0F0 | 42 | `r=54C0B0(eax=a1,edx=0,ecx=&v4,ebx=a2,stack=0x9E7F98); if r!=0 return a1+v4[0]; return r` |
//! | 0x005510B0 | 42 | `v3=0; v4=[2,edx_in,a2]; (*[a1])[0x30](a1,&v4,&v3); return v3` |
//! | 0x005510E0 | 42 | `same as sub_5510B0 with v4[0]=0x20000` |
//! | 0x005596D0 | 42 | `return memcmp(a1,a2,16)==0 via repe cmpsb (1 equal, 0 otherwise)` |
//! | 0x005661A8 | 42 | `if byte[0x9EF370]==0 return -10; 54B904(); r=566198(a1); 54B91C(); return r` |
//! | 0x005877A8 | 42 | `fill 0x14B descriptor (+0,+4,+8,+C,+10); *a6=0x587730; return 20; ret 8` |
//! | 0x004420D0 | 43 | `dword_661A08=1; return 5` |
//! | 0x00547220 | 43 | `out=547200(&a1); return 547190(out[0],out[1]) (sin/cos ratio, ST0)` |
//! | 0x00548DAC | 43 | `while (i8[0x9EF374]>0) { --i8[0x9EF374]; LeaveCriticalSection([0x9EF380]); }` |

#![allow(dead_code)]

/// Dump order used by every `R614EL_*` per-dump array.
pub const R614EL_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

/// Entry EA, body size, SHA-256 and FNV-1a of the dumped code (identical 7/7).
pub const R614EL_EAS: [u32; 28] = [
    0x0055E020, 0x005601F0, 0x00560290, 0x005602C0, 0x005602F0, 0x0056B110, 0x0042E470, 0x00463720,
    0x00463B80, 0x00465C80, 0x00476390, 0x004870E0, 0x0048B1C0, 0x0048B1F0, 0x004945B0, 0x00494E50,
    0x00494EA0, 0x004A3150, 0x004AABF0, 0x0054C0F0, 0x005510B0, 0x005510E0, 0x005596D0, 0x005661A8,
    0x005877A8, 0x004420D0, 0x00547220, 0x00548DAC,
];

pub const R614EL_SIZES: [u16; 28] = [
    41, 41, 41, 41, 41, 41, 42, 42, 42, 42, 42, 42, 42, 42, 42, 42, 42, 42, 42, 42, 42, 42, 42, 42,
    42, 43, 43, 43,
];

pub const R614EL_CODE_SHA256: [&str; 28] = [
    "d122d09b9fe00f5e569c2eb85c66d1a52b10f71e55b3fc43318bc5413398d396",
    "8bed7e6e48451bdd7c739f3ecb17486931cda34e3575e2cd046b7ab4e6bac024",
    "4187c183f6eca882a7f2ed7a17c4c10f68a7134758699f607f636109e790fdf4",
    "17693c3db886986a5a0142f6daa1870437ae270d5ee91e75ce5b739f33986179",
    "a8e1fd068eab7af27942f545fd2dd520ab4994c638c32b4ee09925b647e30234",
    "e360c8a9827960ff0609401d268feb5dc2ab251b6cac7dfc13b63e806a6367c0",
    "90c0c7219d0b518e8522ccda58d4e36211cb41d619143b2c89639d93fcea7d6b",
    "4b829518267bb470c61241c0252302cb8e1c98699bcb1972681926b6243e7ecc",
    "6ddbcee7c30b61565b4b2fe6558b3785ee9cc20b8fab3fb165b81520d4f7c9ae",
    "6ddbcee7c30b61565b4b2fe6558b3785ee9cc20b8fab3fb165b81520d4f7c9ae",
    "6ddbcee7c30b61565b4b2fe6558b3785ee9cc20b8fab3fb165b81520d4f7c9ae",
    "19972e7a824a431920189986401e37d7bdbfbdc9b249a4bf04ba19c205dc2617",
    "5542b77237272e804ec7fd9ab04c7719dcbbe93cc83578d56f5ae02dd4a35302",
    "289e2b2d252af887b46cb602b55f41d95801243f8ab09bc07f638d0ec9f1e786",
    "2408c598d5afb5e529fb0f5f338d39d0cf9dfa2cc462e657a0c36c2fdb6b6dc2",
    "115f534f3091cb68e7ebe11de0dcd4af7c0ae76cfb81533a69541d669a73fcc5",
    "f7efcfd57e7485e55e2261218d4d75ee03bcc4b369202043b2bffb23ae7da8a9",
    "53fa715c173711576729da21df6d3619f7060534d302b3859aafdddc667c170b",
    "f96cefb55203566e5902f1a16fa6597e7ace6bdc0068a4281ff6c1831c79b957",
    "5d1f69f1e7c1069d6ed772ed73d7f369c23895fdedf0057715778d093ae14781",
    "8c383583afb633cb4fca77f86da38370b2f9af985da6040318ccb59d74f6b386",
    "1e6d80cf36ffba32dabf3a9302b7a649a00c981f55fef513fa5bf20400a22fe0",
    "bb671abf971f08f556bcc25da00c0fc99ef991af851772bfe8b320a89a801693",
    "d9eb2abb424140d140923e077c965d1bb0b16e6a68a7ad392bd9a7e591becf39",
    "a0cdfe3167b77163e3034489f4c263bb18d42ae2c3af1f23c339d459dfadaba3",
    "7af5fec0f8eb45a43317d49a8f2aeaa84c975b1f83b3f2c393c60151d9c49c4d",
    "00e3632aa1eeb4e08b4ddb0bc99348890106e447e131d9623bafbb9b214e058d",
    "e97e5eee33d6d2a9f6378174d2824a46477fcc881d044861caa6c8b5d408270e",
];

pub const R614EL_CODE_FNV64: [u64; 28] = [
    0xD34FE33DA5A8BD94,
    0x094896A2E14CDF34,
    0x0DC50A4271362B41,
    0x8C5F9F0424EFDF4E,
    0x62420B9D7C2EA1A9,
    0x3CA3891489528734,
    0xB8F9EC36C40A394D,
    0x1E81FA8B6A732419,
    0x6911F4D775AB6DF7,
    0x6911F4D775AB6DF7,
    0x6911F4D775AB6DF7,
    0xF3074DA7240F8C1B,
    0x0192622364C0E49F,
    0xE60C7DDFFA5567E0,
    0x9342B28356F87C31,
    0x564E627C8A755A74,
    0x08FBC6078E2B60D7,
    0x242FEFB515CF5E57,
    0x316812A1E6444517,
    0x32CF1F1A2F544EF7,
    0x1722C98C0B41A98E,
    0xA2662FE050CADD5E,
    0x384CBED7E36C297E,
    0xAB2B0C45141CFF9E,
    0xEF887FA318B8CBC1,
    0x3B05EB8F71FE7A40,
    0x4A22D74E7C1E7243,
    0xBCE29C94DE3E1E64,
];

/// Shared 42-byte zero-return body of sub_463B80/sub_465C80/sub_476390.
pub const R614EL_ZERO42_A: &[u8] = &[
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x8B, 0x45, 0xF4, 0x89,
    0x45, 0xF8, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x8B, 0x45, 0xF0, 0x89, 0x45, 0xFC, 0x8B, 0x45,
    0xFC, 0xFF, 0x45, 0xFC, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
];

/// Unique 42-byte zero-return body of sub_4AABF0 (dead-copy order swapped).
pub const R614EL_ZERO42_B: &[u8] = &[
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x8B, 0x45, 0xF0, 0x89,
    0x45, 0xF8, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x8B, 0x45, 0xF4, 0x89, 0x45, 0xFC, 0x8B, 0x45,
    0xFC, 0xFF, 0x45, 0xFC, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
];

/// Dumped body per EA (7/7 identical); three EAs alias R614EL_ZERO42_A.
pub const R614EL_CODE: [&[u8]; 28] = [
    &[
        0x56, 0x57, 0x89, 0xC6, 0x89, 0xD7, 0x89, 0xDA, 0x89, 0xCB, 0xE8, 0x11, 0x9C, 0x00, 0x00,
        0x89, 0xC1, 0xB8, 0x05, 0x00, 0x00, 0x00, 0xE8, 0xA5, 0xEF, 0xFF, 0xFF, 0x89, 0x70, 0x18,
        0x89, 0x78, 0x28, 0xE8, 0x8A, 0xF0, 0xFF, 0xFF, 0x5F, 0x5E, 0xC3,
    ],
    &[
        0x53, 0x51, 0x31, 0xDB, 0xE8, 0x07, 0xDE, 0xFF, 0xFF, 0x31, 0xC9, 0x89, 0xC2, 0x85, 0xC0,
        0x75, 0x05, 0x89, 0xC8, 0x59, 0x5B, 0xC3, 0xE8, 0x45, 0xDA, 0xFF, 0xFF, 0x89, 0xD0, 0xE8,
        0xEE, 0xD8, 0xFF, 0xFF, 0x89, 0xC1, 0x89, 0xC8, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x31, 0xDB, 0xE8, 0x87, 0xDE, 0xFF, 0xFF, 0x31, 0xC9, 0x89, 0xC2, 0x85, 0xC0,
        0x75, 0x05, 0x89, 0xC8, 0x59, 0x5B, 0xC3, 0xE8, 0xA5, 0xD9, 0xFF, 0xFF, 0x89, 0xD0, 0xE8,
        0x4E, 0xD8, 0xFF, 0xFF, 0x89, 0xC1, 0x89, 0xC8, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x31, 0xDB, 0xE8, 0xE7, 0xDB, 0xFF, 0xFF, 0x31, 0xC9, 0x89, 0xC2, 0x85, 0xC0,
        0x75, 0x05, 0x89, 0xC8, 0x59, 0x5B, 0xC3, 0xE8, 0x75, 0xD9, 0xFF, 0xFF, 0x89, 0xD0, 0xE8,
        0x1E, 0xD8, 0xFF, 0xFF, 0x89, 0xC1, 0x89, 0xC8, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x31, 0xDB, 0xE8, 0xE7, 0xDB, 0xFF, 0xFF, 0x31, 0xC9, 0x89, 0xC2, 0x85, 0xC0,
        0x75, 0x05, 0x89, 0xC8, 0x59, 0x5B, 0xC3, 0xE8, 0x45, 0xD9, 0xFF, 0xFF, 0x89, 0xD0, 0xE8,
        0xEE, 0xD7, 0xFF, 0xFF, 0x89, 0xC1, 0x89, 0xC8, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x56, 0x81, 0xEC, 0x00, 0x19, 0x00, 0x00, 0x89, 0xD6, 0x89, 0xD9, 0x89, 0xE2, 0xFF,
        0x15, 0x38, 0x13, 0xA1, 0x00, 0x89, 0xE0, 0x89, 0xCB, 0x89, 0xF2, 0xFF, 0x15, 0x34, 0x13,
        0xA1, 0x00, 0x81, 0xC4, 0x00, 0x19, 0x00, 0x00, 0x5E, 0x59, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0xB8, 0x7F, 0x00, 0x00, 0x00, 0xE8, 0x72, 0xC1, 0x11, 0x00, 0x31,
        0xD2, 0x31, 0xC0, 0xE8, 0x39, 0x10, 0xFF, 0xFF, 0xB8, 0x64, 0x00, 0x00, 0x00, 0x8B, 0x15,
        0xF0, 0x3C, 0x7C, 0x00, 0xE8, 0x29, 0x10, 0xFF, 0xFF, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x83, 0x7D, 0xF8,
        0x00, 0x74, 0x12, 0x8B, 0x45, 0xFC, 0xC6, 0x00, 0x01, 0xA1, 0x08, 0x21, 0x68, 0x00, 0xC7,
        0x40, 0x58, 0x04, 0x00, 0x00, 0x00, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    R614EL_ZERO42_A,
    R614EL_ZERO42_A,
    R614EL_ZERO42_A,
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x15, 0xCC, 0x3E, 0x7C,
        0x00, 0x31, 0xC0, 0xE8, 0xD9, 0x73, 0xFE, 0xFF, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B,
        0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0xA1, 0x2C, 0x7B, 0x5B, 0x00, 0x89,
        0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x80, 0x70, 0x0B, 0x40, 0x8B, 0x45, 0xF4, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0xA1, 0x2C, 0x7B, 0x5B, 0x00, 0x89,
        0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x80, 0x70, 0x0B, 0x01, 0x8B, 0x45, 0xF4, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xF4, 0x89, 0x45, 0xF8,
        0x8B, 0x45, 0xF8, 0xF6, 0x40, 0x08, 0x01, 0x75, 0x0C, 0x8B, 0x45, 0xF4, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45,
        0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0xBA, 0x80, 0x08, 0x00, 0x00, 0xB8, 0x5C, 0x94,
        0x72, 0x00, 0xE8, 0x17, 0x2E, 0x0B, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45,
        0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0xBA, 0x80, 0x08, 0x00, 0x00, 0xB8, 0x5C, 0x94,
        0x72, 0x00, 0xE8, 0xC7, 0x2D, 0x0B, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x31, 0xD2,
        0xE8, 0x7C, 0x96, 0x01, 0x00, 0xD9, 0x5D, 0xFC, 0xD9, 0x45, 0xFC, 0x83, 0xEC, 0x04, 0xD9,
        0x1C, 0x24, 0xE8, 0x0B, 0xE8, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    R614EL_ZERO42_B,
    &[
        0x53, 0x51, 0x56, 0x83, 0xEC, 0x04, 0x89, 0xC6, 0x68, 0x98, 0x7F, 0x9E, 0x00, 0x8D, 0x4C,
        0x24, 0x04, 0x89, 0xD3, 0x31, 0xD2, 0xE8, 0xA6, 0xFF, 0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x05,
        0x8B, 0x04, 0x24, 0x01, 0xF0, 0x83, 0xC4, 0x04, 0x5E, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x52, 0x83, 0xEC, 0x08, 0x31, 0xD2, 0x89, 0x14, 0x24, 0x89, 0xE2, 0xB9, 0x02, 0x00,
        0x00, 0x00, 0x52, 0x8D, 0x54, 0x24, 0x08, 0x89, 0x4C, 0x24, 0x08, 0x52, 0x8B, 0x08, 0x50,
        0xFF, 0x51, 0x30, 0x8B, 0x04, 0x24, 0x83, 0xC4, 0x08, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x51, 0x52, 0x83, 0xEC, 0x08, 0x31, 0xD2, 0x89, 0x14, 0x24, 0x89, 0xE2, 0xB9, 0x00, 0x00,
        0x02, 0x00, 0x52, 0x8D, 0x54, 0x24, 0x08, 0x89, 0x4C, 0x24, 0x08, 0x52, 0x8B, 0x08, 0x50,
        0xFF, 0x51, 0x30, 0x8B, 0x04, 0x24, 0x83, 0xC4, 0x08, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x51, 0x56, 0x57, 0xB9, 0x10, 0x00, 0x00, 0x00, 0x89, 0xDF, 0x89, 0xD6, 0x31, 0xC0, 0xF3,
        0xA6, 0x74, 0x05, 0x19, 0xC0, 0x83, 0xD8, 0xFF, 0x85, 0xC0, 0x75, 0x09, 0xB8, 0x01, 0x00,
        0x00, 0x00, 0x5F, 0x5E, 0x59, 0xC3, 0x31, 0xC0, 0x5F, 0x5E, 0x59, 0xC3,
    ],
    &[
        0x52, 0x89, 0xC2, 0x80, 0x3D, 0x70, 0xF3, 0x9E, 0x00, 0x00, 0x75, 0x07, 0xB8, 0xF6, 0xFF,
        0xFF, 0xFF, 0x5A, 0xC3, 0xE8, 0x44, 0x57, 0xFE, 0xFF, 0x89, 0xD0, 0xE8, 0xD1, 0xFF, 0xFF,
        0xFF, 0x89, 0xC2, 0xE8, 0x4E, 0x57, 0xFE, 0xFF, 0x89, 0xD0, 0x5A, 0xC3,
    ],
    &[
        0xC7, 0x40, 0x04, 0x00, 0x00, 0x00, 0x00, 0x89, 0x10, 0x89, 0x58, 0x08, 0x8B, 0x54, 0x24,
        0x04, 0x89, 0x48, 0x0C, 0xD1, 0xFA, 0x89, 0x50, 0x10, 0x8B, 0x44, 0x24, 0x08, 0xC7, 0x00,
        0x30, 0x77, 0x58, 0x00, 0xB8, 0x14, 0x00, 0x00, 0x00, 0xC2, 0x08, 0x00,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xBA, 0x01, 0x00, 0x00, 0x00,
        0x89, 0x15, 0x08, 0x1A, 0x66, 0x00, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC,
        0x01, 0x55, 0xFC, 0xB8, 0x05, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x50, 0x53, 0x52, 0x83, 0xEC, 0x08, 0x8D, 0x5C, 0x24, 0x04, 0x89, 0xE2, 0x8D, 0x44, 0x24,
        0x18, 0xE8, 0xCB, 0xFF, 0xFF, 0xFF, 0xFF, 0x74, 0x24, 0x04, 0xFF, 0x74, 0x24, 0x04, 0xE8,
        0x4E, 0xFF, 0xFF, 0xFF, 0x83, 0xC4, 0x08, 0x5A, 0x5B, 0x58, 0xC2, 0x04, 0x00,
    ],
    &[
        0x51, 0x52, 0x80, 0x3D, 0x74, 0xF3, 0x9E, 0x00, 0x00, 0x7E, 0x1D, 0xFE, 0x0D, 0x74, 0xF3,
        0x9E, 0x00, 0x8B, 0x15, 0x80, 0xF3, 0x9E, 0x00, 0x52, 0xFF, 0x15, 0xD0, 0xF5, 0x58, 0x00,
        0x80, 0x3D, 0x74, 0xF3, 0x9E, 0x00, 0x00, 0x7F, 0xE4, 0x90, 0x5A, 0x59, 0xC3,
    ],
];

/// Direct `call rel32` instructions as `(offset-in-body, target)`.
pub const R614EL_DIRECT_CALLS: [&[(u8, u32)]; 28] = [
    &[(10, 0x00567C40), (22, 0x0055CFE0), (33, 0x0055D0D0)],
    &[(4, 0x0055E000), (22, 0x0055DC50), (29, 0x0055DB00)],
    &[(4, 0x0055E120), (22, 0x0055DC50), (29, 0x0055DB00)],
    &[(4, 0x0055DEB0), (22, 0x0055DC50), (29, 0x0055DB00)],
    &[(4, 0x0055DEE0), (22, 0x0055DC50), (29, 0x0055DB00)],
    &[],
    &[(9, 0x0054A5F0), (18, 0x0041F4C0), (34, 0x0041F4C0)],
    &[],
    &[],
    &[],
    &[],
    &[(18, 0x0046E4D0)],
    &[],
    &[],
    &[],
    &[(32, 0x00547C8C)],
    &[(32, 0x00547C8C)],
    &[(15, 0x004BC7E0), (32, 0x004B1980)],
    &[],
    &[(21, 0x0054C0B0)],
    &[],
    &[],
    &[],
    &[(19, 0x0054B904), (26, 0x00566198), (33, 0x0054B91C)],
    &[],
    &[],
    &[(16, 0x00547200), (29, 0x00547190)],
    &[],
];

/// Direct jcc/jmp targets as `(offset-in-body, target)`.
pub const R614EL_DIRECT_BRANCHES: [&[(u8, u32)]; 28] = [
    &[],
    &[(15, 0x00560206)],
    &[(15, 0x005602A6)],
    &[(15, 0x005602D6)],
    &[(15, 0x00560306)],
    &[],
    &[],
    &[(16, 0x00463744)],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[(22, 0x004945D4)],
    &[],
    &[],
    &[],
    &[],
    &[(28, 0x0054C113)],
    &[],
    &[],
    &[(16, 0x005596E7), (25, 0x005596F4)],
    &[(10, 0x005661BB)],
    &[],
    &[],
    &[],
    &[(9, 0x00548DD4), (37, 0x00548DB7)],
];

// ---------------------------------------------------------------------------
// Dump-observed globals (7 values in R614EL_DUMPS order).
// ---------------------------------------------------------------------------

/// `dword_7C3CF0` (0x007C3CF0).
pub const R614EL_DWORD_7C3CF0: [u32; 7] = [100, 100, 100, 100, 100, 97, 97];
/// `dword_682108` (0x00682108) -- all zero in the dumps.
pub const R614EL_DWORD_682108: [u32; 7] = [0; 7];
/// `dword_7C3ECC` (0x007C3ECC) = 75 in 7/7 dumps.
pub const R614EL_DWORD_7C3ECC: [u32; 7] = [75; 7];
/// `dword_5B7B2C` (0x005B7B2C) -- all zero in the dumps.
pub const R614EL_DWORD_5B7B2C: [u32; 7] = [0; 7];
/// Nonzero byte counts over the 2176 bytes at 0x0072945C: zero in 7/7 dumps.
pub const R614EL_ZERO_BYTES_72945C: [u16; 7] = [0; 7];
/// SHA-256 of the 2176 zero bytes at 0x0072945C.
pub const R614EL_BYTES_72945C_SHA256: &str =
    "5626d9a8f1d7364b61839a6d47fdc7e1519abda6704ab341fe8d34575f0faa8e";
/// `dword_9E7F98` (0x009E7F98) -- all zero in the dumps.
pub const R614EL_DWORD_9E7F98: [u32; 7] = [0; 7];
/// `byte_9EF370` (0x009EF370) = 1 in 7/7 dumps (initialized/enabled path).
pub const R614EL_BYTE_9EF370: [u8; 7] = [1; 7];
/// First 11 code bytes at callback 0x00587730 (7/7 dumps).
pub const R614EL_CALLBACK_587730_11: [u8; 11] = [
    0x51, 0x56, 0x57, 0x55, 0x83, 0xEC, 0x04, 0x89, 0xD5, 0x89, 0x1C,
];
pub const R614EL_CALLBACK_587730_SHA256: &str =
    "8943a35bde070d3f2c1f222ed8e5f6379b9af073acb88ab4c514527f3dee1097";
/// `dword_661A08` (0x00661A08) -- all zero in the dumps.
pub const R614EL_DWORD_661A08: [u32; 7] = [0; 7];
/// Signed byte count at 0x009EF374 (only `pause` is 1; the other six are 0).
pub const R614EL_BYTE_9EF374: [u8; 7] = [0, 0, 0, 0, 0, 1, 0];
/// `dword_9EF380` (0x009EF380) -> critical-section pointer.
pub const R614EL_DWORD_9EF380: [u32; 7] = [
    0x00B40E40, 0x001F0E40, 0x001F0E40, 0x028F0E40, 0x001F0E40, 0x00A80E40, 0x001F0E40,
];
/// IAT 0x0058F5D0 = KERNEL32 LeaveCriticalSection (imports.json).
pub const R614EL_IAT_58F5D0: [u32; 7] = [
    0x778DE8C0, 0x778DE8C0, 0x778DE8C0, 0x778DE8C0, 0x778DE8C0, 0x77B7E8C0, 0x77B7E8C0,
];
/// Indirect-call slots 0x00A11338 / 0x00A11334 -- both zero in 7/7 dumps.
pub const R614EL_DWORD_A11338: [u32; 7] = [0; 7];
pub const R614EL_DWORD_A11334: [u32; 7] = [0; 7];
/// Current f32 bits at 0x005B9304 = 1234.0 in 7/7 dumps.
pub const R614EL_F32_5B9304_BITS: [u32; 7] = [0x449A4000; 7];
/// Angle scale f64 bits at 0x005A9E68 and 0x005A9E70 (2*pi-ish, 7/7 dumps).
pub const R614EL_F64_5A9E68_BITS: [u64; 7] = [0x401921FB2C756DAF; 7];
pub const R614EL_F64_5A9E70_BITS: [u64; 7] = [0x401921FB2C756DAF; 7];

// Field offsets / immediates decoded from the dumped bodies.
pub const R614EL_55E020_TAG: u32 = 5;
pub const R614EL_55E020_FIELD_18: u32 = 0x18;
pub const R614EL_55E020_FIELD_28: u32 = 0x28;
pub const R614EL_42E470_54A5F0_ARG: u32 = 0x7F;
pub const R614EL_42E470_LAST_EAX: u32 = 100;
pub const R614EL_463720_GLOBAL_682108: u32 = 0x00682108;
pub const R614EL_463720_FIELD_58: u32 = 0x58;
pub const R614EL_463720_VALUE: u32 = 4;
pub const R614EL_4870E0_GLOBAL_7C3ECC: u32 = 0x007C3ECC;
pub const R614EL_48B1_OFFSET: u32 = 0x0B;
pub const R614EL_48B1C0_XOR_MASK: u8 = 0x40;
pub const R614EL_48B1F0_XOR_MASK: u8 = 1;
pub const R614EL_4945B0_FLAG_OFF: u32 = 8;
pub const R614EL_4945B0_BIT: u8 = 1;
pub const R614EL_494E_DEST: u32 = 0x0072945C;
pub const R614EL_494E_SIZE: u32 = 0x880;
pub const R614EL_54C0F0_TOKEN: u32 = 0x009E7F98;
pub const R614EL_5510_VTABLE_SLOT: u32 = 0x30;
pub const R614EL_5510B0_KIND: u32 = 2;
pub const R614EL_5510E0_KIND: u32 = 0x20000;
pub const R614EL_5596D0_LEN: u32 = 16;
pub const R614EL_5661A8_GLOBAL_9EF370: u32 = 0x009EF370;
pub const R614EL_5661A8_DISABLED_RESULT: i32 = -10;
pub const R614EL_5877A8_CALLBACK: u32 = 0x00587730;
pub const R614EL_5877A8_RESULT: u32 = 20;
pub const R614EL_4420D0_GLOBAL: u32 = 0x00661A08;
pub const R614EL_4420D0_RESULT: u32 = 5;
pub const R614EL_548DAC_COUNT_ADDR: u32 = 0x009EF374;
pub const R614EL_548DAC_CS_PTR: u32 = 0x009EF380;
pub const R614EL_548DAC_LEAVE_CS_IAT: u32 = 0x0058F5D0;

/// FNV-1a 64-bit (same as `kit.fnv64`) over dumped code bytes.
pub fn r614el_fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xCBF29CE484222325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001B3);
    }
    h
}

/// Decode the rel32/rel8 target of a `call` (E8), `jmp` (E9), `0F 8x` jcc or `7x` jcc.
pub fn r614el_flow_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let op = *code.get(off)?;
    let (end, rel) = match op {
        0xE8 | 0xE9 => {
            let end = off.checked_add(5)?;
            let rel = i32::from_le_bytes(code.get(off + 1..off + 5)?.try_into().ok()?);
            (end, rel)
        }
        0x0F => {
            let op2 = *code.get(off + 1)?;
            if op2 & 0xF0 != 0x80 {
                return None;
            }
            let end = off.checked_add(6)?;
            let rel = i32::from_le_bytes(code.get(off + 2..off + 6)?.try_into().ok()?);
            (end, rel)
        }
        _ if op & 0xF0 == 0x70 => {
            let end = off.checked_add(2)?;
            let rel = *code.get(off + 1)? as i8 as i32;
            (end, rel)
        }
        _ => return None,
    };
    Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
}

// ===========================================================================
// Reconstructed bodies (EA order, same order as the const tables).
// ===========================================================================

/// `sub_55E020` @ 0x0055E020:
/// `p = plib_malloc_567C40(eax=a1);`
/// `v = 55CFE0(eax=5, edx=a4, ecx=p, ebx=a3);`
/// `dword[v+0x18] = a1; dword[v+0x28] = a2; return 55D0D0(v)`.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct R614EL_Node18_28 {
    pub at_18: u32,
    pub at_28: u32,
}

pub fn r614el_55e020(
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    plib_malloc_567c40: impl FnOnce(u32) -> u32,
    sub_55cfe0: impl FnOnce(u32, u32, u32, u32) -> u32,
    sub_55d0d0: impl FnOnce(u32) -> u32,
    node: &mut R614EL_Node18_28,
) -> u32 {
    let p = plib_malloc_567c40(a1);
    let v = sub_55cfe0(R614EL_55E020_TAG, a4, p, a3);
    node.at_18 = a1;
    node.at_28 = a2;
    sub_55d0d0(v)
}

/// `sub_5601F0` @ 0x005601F0:
/// `v = 55E000(a1, a2, a3, 0); if v == 0 { return 0; }`
/// `55DC50(v); return 55DB00(eax=v, esi=a4)`.
pub fn r614el_5601f0(
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    sub_55e000: impl FnOnce(u32, u32, u32, u32) -> u32,
    sub_55dc50: impl FnOnce(u32),
    sub_55db00: impl FnOnce(u32, u32) -> i32,
) -> i32 {
    let v = sub_55e000(a1, a2, a3, 0);
    if v == 0 {
        return 0;
    }
    sub_55dc50(v);
    sub_55db00(v, a4)
}

/// `sub_560290` @ 0x00560290:
/// `v = 55E120(edx=a1, ecx=a2, ebx=0); if v == 0 { return 0; }`
/// `55DC50(v); return 55DB00(eax=v, esi=a3)`.
pub fn r614el_560290(
    a1: u32,
    a2: u32,
    a3: u32,
    sub_55e120: impl FnOnce(u32, u32, u32) -> u32,
    sub_55dc50: impl FnOnce(u32),
    sub_55db00: impl FnOnce(u32, u32) -> i32,
) -> i32 {
    let v = sub_55e120(a1, a2, 0);
    if v == 0 {
        return 0;
    }
    sub_55dc50(v);
    sub_55db00(v, a3)
}

/// `sub_5602C0` @ 0x005602C0:
/// `v = 55DEB0(eax=a1, ebx=0); if v == 0 { return 0; }`
/// `55DC50(v); return 55DB00(eax=v, esi=a2)`.
pub fn r614el_5602c0(
    a1: u32,
    a2: u32,
    sub_55deb0: impl FnOnce(u32, u32) -> u32,
    sub_55dc50: impl FnOnce(u32),
    sub_55db00: impl FnOnce(u32, u32) -> i32,
) -> i32 {
    let v = sub_55deb0(a1, 0);
    if v == 0 {
        return 0;
    }
    sub_55dc50(v);
    sub_55db00(v, a2)
}

/// `sub_5602F0` @ 0x005602F0:
/// `v = 55DEE0(eax=a1, ebx=0); if v == 0 { return 0; }`
/// `55DC50(v); return 55DB00(eax=v, esi=a2)`.
pub fn r614el_5602f0(
    a1: u32,
    a2: u32,
    sub_55dee0: impl FnOnce(u32, u32) -> u32,
    sub_55dc50: impl FnOnce(u32),
    sub_55db00: impl FnOnce(u32, u32) -> i32,
) -> i32 {
    let v = sub_55dee0(a1, 0);
    if v == 0 {
        return 0;
    }
    sub_55dc50(v);
    sub_55db00(v, a2)
}

/// `sub_56B110` @ 0x0056B110: allocate a 0x1900-byte stack buffer;
/// call `[0xA11338](ecx=a1, edx=&buf)`; call `[0xA11334](eax=&buf, edx=a2, ebx=a1)`;
/// return the second call's eax.  Both pointers are zero in 7/7 dumps.
pub fn r614el_56b110(
    a1: u32,
    a2: u32,
    call_a11338: impl FnOnce(u32, &mut [u8; 0x1900]),
    call_a11334: impl FnOnce(&[u8; 0x1900], u32, u32) -> i32,
) -> i32 {
    let mut buf = [0u8; 0x1900];
    call_a11338(a1, &mut buf);
    call_a11334(&buf, a2, a1)
}

/// `sub_42E470` @ 0x0042E470:
/// `54A5F0(eax=0x7F); 41F4C0(eax=0, edx=0);`
/// `return 41F4C0(eax=100, edx=[0x7C3CF0])`.
pub fn r614el_42e470(
    g_7c3cf0: u32,
    sub_54a5f0: impl FnOnce(u32),
    mut sub_41f4c0: impl FnMut(u32, u32) -> i32,
) -> i32 {
    sub_54a5f0(0x7F);
    sub_41f4c0(0, 0);
    sub_41f4c0(100, g_7c3cf0)
}

/// `sub_463720` @ 0x00463720: if `a1 != 0` then `byte[a2] = 1` and
/// `dword[[0x682108] + 0x58] = 4`; always returns 0.
pub fn r614el_463720(
    a1: u32,
    out_byte: &mut u8,
    global_682108: u32,
    write_dword_58: impl FnOnce(u32, u32),
) -> u32 {
    if a1 != 0 {
        *out_byte = 1;
        write_dword_58(global_682108, R614EL_463720_VALUE);
    }
    0
}

/// `sub_463B80` / `sub_465C80` / `sub_476390`: shared 42-byte body.
/// Copies eax/edx into dead stack locals, post-increments those locals, and
/// returns 0 (`xor eax,eax` at +36).  No caller-visible side effect.
pub fn r614el_463b80(_a1: u32, _a2: u32) -> u32 {
    0
}
pub fn r614el_465c80(_a1: u32, _a2: u32) -> u32 {
    0
}
pub fn r614el_476390(_a1: u32, _a2: u32) -> u32 {
    0
}

/// `sub_4870E0` @ 0x004870E0: `46E4D0(eax=0, edx=[0x7C3ECC], ecx=this); return 0`.
/// The `this` pointer is the inherited ECX argument (`__thiscall`).
pub fn r614el_4870e0(this: u32, g_7c3ecc: u32, sub_46e4d0: impl FnOnce(u32, u32, u32)) -> u32 {
    sub_46e4d0(0, g_7c3ecc, this);
    0
}

/// `sub_48B1C0` @ 0x0048B1C0: `byte[[0x5B7B2C] + 0xB] ^= 0x40; return 0`.
pub fn r614el_48b1c0(byte_at_ptr_plus_0b: &mut u8) -> u32 {
    *byte_at_ptr_plus_0b ^= R614EL_48B1C0_XOR_MASK;
    0
}

/// `sub_48B1F0` @ 0x0048B1F0: `byte[[0x5B7B2C] + 0xB] ^= 1; return 0`.
pub fn r614el_48b1f0(byte_at_ptr_plus_0b: &mut u8) -> u32 {
    *byte_at_ptr_plus_0b ^= R614EL_48B1F0_XOR_MASK;
    0
}

/// `sub_4945B0` @ 0x004945B0: tests `byte[a1 + 8] & 1`; the branch only skips
/// dead stack copies/post-increments, and both paths return 0.
pub fn r614el_4945b0(flags_at_8: u8) -> u32 {
    let _ = flags_at_8 & 1;
    0
}

/// `sub_494E50` @ 0x00494E50: `return 547C8C(eax=0x72945C, edx=0x880)`
/// (`547C8C` is the zero-fill wrapper that sets EBX=0 and falls into 547CA1).
pub fn r614el_494e50(zero_fill_547c8c: impl FnOnce(u32, u32) -> i32) -> i32 {
    zero_fill_547c8c(R614EL_494E_DEST, R614EL_494E_SIZE)
}

/// `sub_494EA0` @ 0x00494EA0: identical to `sub_494E50` except for the rel32
/// displacement at +33/+34; still `547C8C(eax=0x72945C, edx=0x880)`.
pub fn r614el_494ea0(zero_fill_547c8c: impl FnOnce(u32, u32) -> i32) -> i32 {
    zero_fill_547c8c(R614EL_494E_DEST, R614EL_494E_SIZE)
}

/// `sub_4A3150` @ 0x004A3150:
/// `v = f32(4BC7E0(eax=a1, edx=0)); 4B1980(v)` (writes
/// `f32[0x5B9304] = v + 1.0`); returns the float bits left in EAX by 4BC7E0.
pub fn r614el_4a3150(
    a1: u32,
    sub_4bc7e0: impl FnOnce(u32, u32) -> f32,
    sub_4b1980: impl FnOnce(f32),
) -> u32 {
    let v = sub_4bc7e0(a1, 0);
    sub_4b1980(v);
    v.to_bits()
}

/// `sub_4AABF0` @ 0x004AABF0: unique 42-byte zero-return body; the dead stack
/// copies take a1 for `[ebp-8]` and a2 for `[ebp-4]` (opposite of the three
/// shared bodies above), then `xor eax,eax`.
pub fn r614el_4aabf0(_a1: u32, _a2: u32) -> u32 {
    0
}

/// `sub_54C0F0` @ 0x0054C0F0:
/// `r = 54C0B0(eax=a1, edx=0, ecx=&v4, ebx=a2, stack=0x9E7F98);`
/// `if r != 0 { return a1 + v4[0]; } return r` (r is 0 on the fallthrough).
pub fn r614el_54c0f0(
    a1: u32,
    a2: u32,
    sub_54c0b0: impl FnOnce(u32, u32, &mut u32, u32, u32) -> u32,
) -> u32 {
    let mut v4 = 0u32;
    let r = sub_54c0b0(a1, 0, &mut v4, a2, R614EL_54C0F0_TOKEN);
    if r != 0 {
        a1.wrapping_add(v4)
    } else {
        r
    }
}

/// `sub_5510B0` @ 0x005510B0: `v3 = 0; v4 = [2, edx_in, a2];`
/// `(*[a1])[0x30](a1, &v4, &v3); return v3`.
pub fn r614el_5510b0(
    a1: u32,
    a2: u32,
    edx_in: u32,
    dispatch_slot_30: impl FnOnce(u32, [u32; 3], &mut u32),
) -> u32 {
    let mut v3 = 0u32;
    dispatch_slot_30(a1, [R614EL_5510B0_KIND, edx_in, a2], &mut v3);
    v3
}

/// `sub_5510E0` @ 0x005510E0: same vtable dispatch with `v4[0] = 0x20000`.
pub fn r614el_5510e0(
    a1: u32,
    a2: u32,
    edx_in: u32,
    dispatch_slot_30: impl FnOnce(u32, [u32; 3], &mut u32),
) -> u32 {
    let mut v3 = 0u32;
    dispatch_slot_30(a1, [R614EL_5510E0_KIND, edx_in, a2], &mut v3);
    v3
}

/// `sub_5596D0` @ 0x005596D0: `memcmp(a1, a2, 16) == 0` implemented with
/// `repe cmpsb` (`ecx=16`); returns 1 when equal, 0 otherwise.
pub fn r614el_5596d0(a1: &[u8; 16], a2: &[u8; 16]) -> i32 {
    if a1 == a2 {
        1
    } else {
        0
    }
}

/// `sub_5661A8` @ 0x005661A8: if `byte[0x9EF370] == 0` return -10;
/// otherwise `54B904(); r = 566198(a1); 54B91C(); return r`.
pub fn r614el_5661a8(
    a1: u32,
    byte_9ef370: u8,
    sub_54b904: impl FnOnce(),
    sub_566198: impl FnOnce(u32) -> i32,
    sub_54b91c: impl FnOnce(),
) -> i32 {
    if byte_9ef370 == 0 {
        return R614EL_5661A8_DISABLED_RESULT;
    }
    sub_54b904();
    let r = sub_566198(a1);
    sub_54b91c();
    r
}

/// `sub_5877A8` @ 0x005877A8: fills a 0x14-byte descriptor from
/// `(edx=a2, ebx=a4, ecx=a3, [esp+4]=a5, [esp+8]=a6)`:
/// `[+0]=a2, [+4]=0, [+8]=a4, [+0xC]=a3, [+0x10]=a5>>1`; `*a6=0x00587730`;
/// returns 20 and pops 8 bytes of stack arguments (`ret 8`).
#[derive(Debug, Default, PartialEq, Eq)]
pub struct R614EL_Desc5877 {
    pub at_00: u32,
    pub at_04: u32,
    pub at_08: u32,
    pub at_0c: u32,
    pub at_10: u32,
}

pub fn r614el_5877a8(
    a1: &mut R614EL_Desc5877,
    a2: u32,
    a3: u32,
    a4: u32,
    a5: i32,
    a6: &mut u32,
) -> u32 {
    a1.at_04 = 0;
    a1.at_00 = a2;
    a1.at_08 = a4;
    a1.at_0c = a3;
    a1.at_10 = (a5 >> 1) as u32;
    *a6 = R614EL_5877A8_CALLBACK;
    R614EL_5877A8_RESULT
}

/// `sub_4420D0` @ 0x004420D0: `dword_661A08 = 1; return 5;` (the stack add of
/// 1 is on a dead local copy of a1).
pub fn r614el_4420d0(global_661a08: &mut u32) -> u32 {
    *global_661a08 = 1;
    R614EL_4420D0_RESULT
}

/// `sub_547220` @ 0x00547220: `__stdcall` float argument; calls
/// `547200(&a1, out)` (writes out[0]=sin, out[1]=cos of scaled a1) then
/// returns `547190(out[0], out[1])` (float ratio, left in ST0).
pub fn r614el_547220(
    a1: f32,
    sub_547200: impl FnOnce(f32) -> (f32, f32),
    sub_547190: impl FnOnce(f32, f32) -> f64,
) -> f64 {
    let (v1, v2_0) = sub_547200(a1);
    sub_547190(v1, v2_0)
}

/// `sub_548DAC` @ 0x00548DAC: `while ((i8)byte[0x9EF374] > 0) {`
/// `byte[0x9EF374] -= 1; LeaveCriticalSection([0x9EF380]); }`
pub fn r614el_548dac(count: &mut i8, critical_section: u32, mut leave: impl FnMut(u32)) {
    while *count > 0 {
        *count -= 1;
        leave(critical_section);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn has(code: &[u8], pat: &[u8]) -> bool {
        code.windows(pat.len()).any(|w| w == pat)
    }

    #[test]
    fn r614el_dump_code_table_matches_dump_shapes() {
        assert_eq!(R614EL_DUMPS.len(), 7);
        assert_eq!(R614EL_EAS.len(), 28);
        assert_eq!(R614EL_SIZES.len(), 28);
        assert_eq!(R614EL_CODE_SHA256.len(), 28);
        assert_eq!(R614EL_CODE_FNV64.len(), 28);
        assert_eq!(R614EL_CODE.len(), 28);
        assert_eq!(R614EL_DIRECT_CALLS.len(), 28);
        assert_eq!(R614EL_DIRECT_BRANCHES.len(), 28);
        assert_eq!(R614EL_EAS[0], 0x0055_E020);
        assert_eq!(R614EL_EAS[1], 0x0056_01F0);
        assert_eq!(R614EL_EAS[2], 0x0056_0290);
        assert_eq!(R614EL_EAS[3], 0x0056_02C0);
        assert_eq!(R614EL_EAS[4], 0x0056_02F0);
        assert_eq!(R614EL_EAS[5], 0x0056_B110);
        assert_eq!(R614EL_EAS[26], 0x0054_7220);
        assert_eq!(R614EL_EAS[27], 0x0054_8DAC);
        assert_eq!(R614EL_SIZES[0], 41);
        assert_eq!(R614EL_SIZES[5], 41);
        assert_eq!(R614EL_SIZES[6], 42);
        assert_eq!(R614EL_SIZES[25], 43);
        assert_eq!(R614EL_SIZES[27], 43);
        let mut calls = 0usize;
        let mut branches = 0usize;
        for i in 0..28 {
            assert_eq!(
                R614EL_CODE[i].len(),
                R614EL_SIZES[i] as usize,
                "EA {:#x}",
                R614EL_EAS[i]
            );
            assert_eq!(
                r614el_fnv1a64(R614EL_CODE[i]),
                R614EL_CODE_FNV64[i],
                "EA {:#x} fnv64",
                R614EL_EAS[i]
            );
            for &(off, target) in R614EL_DIRECT_CALLS[i] {
                assert_eq!(
                    r614el_flow_target(R614EL_CODE[i], R614EL_EAS[i], off as usize),
                    Some(target),
                    "EA {:#x} call at +{}",
                    R614EL_EAS[i],
                    off
                );
                assert_eq!(R614EL_CODE[i][off as usize], 0xE8);
                calls += 1;
            }
            for &(off, target) in R614EL_DIRECT_BRANCHES[i] {
                assert_eq!(
                    r614el_flow_target(R614EL_CODE[i], R614EL_EAS[i], off as usize),
                    Some(target),
                    "EA {:#x} branch at +{}",
                    R614EL_EAS[i],
                    off
                );
                branches += 1;
            }
        }
        assert_eq!(calls, 29);
        assert_eq!(branches, 12);
        // Shared 42-byte zero-return bodies.
        assert_eq!(R614EL_CODE[8], R614EL_ZERO42_A);
        assert_eq!(R614EL_CODE[9], R614EL_ZERO42_A);
        assert_eq!(R614EL_CODE[10], R614EL_ZERO42_A);
        assert_eq!(R614EL_CODE[18], R614EL_ZERO42_B);
        assert_ne!(R614EL_ZERO42_A, R614EL_ZERO42_B);
        assert_eq!(R614EL_ZERO42_A.len(), 42);
        assert_eq!(R614EL_ZERO42_B.len(), 42);
        assert_eq!(&R614EL_ZERO42_A[36..38], &[0x31, 0xC0]);
        assert_eq!(&R614EL_ZERO42_B[36..38], &[0x31, 0xC0]);
        assert_eq!(
            R614EL_CODE_SHA256[8],
            "6ddbcee7c30b61565b4b2fe6558b3785ee9cc20b8fab3fb165b81520d4f7c9ae"
        );
        assert_eq!(R614EL_CODE_FNV64[8], 0x6911_F4D7_75AB_6DF7);
        assert_eq!(
            R614EL_CODE_SHA256[18],
            "f96cefb55203566e5902f1a16fa6597e7ace6bdc0068a4281ff6c1831c79b957"
        );
        assert_eq!(R614EL_CODE_FNV64[18], 0x3168_12A1_E644_4517);
        // Key instruction bytes asserted against the dump-decoded immediates.
        assert!(has(&R614EL_CODE[0], &[0xB8, 0x05, 0x00, 0x00, 0x00]));
        assert!(has(&R614EL_CODE[0], &[0x89, 0x70, 0x18]));
        assert!(has(&R614EL_CODE[0], &[0x89, 0x78, 0x28]));
        assert!(has(&R614EL_CODE[6], &[0xB8, 0x7F, 0x00, 0x00, 0x00]));
        assert!(has(&R614EL_CODE[6], &[0x8B, 0x15, 0xF0, 0x3C, 0x7C, 0x00]));
        assert!(has(&R614EL_CODE[7], &[0xC6, 0x00, 0x01]));
        assert!(has(
            &R614EL_CODE[7],
            &[0xC7, 0x40, 0x58, 0x04, 0x00, 0x00, 0x00]
        ));
        assert!(has(&R614EL_CODE[7], &[0xA1, 0x08, 0x21, 0x68, 0x00]));
        assert!(has(&R614EL_CODE[11], &[0x8B, 0x15, 0xCC, 0x3E, 0x7C, 0x00]));
        assert!(has(&R614EL_CODE[12], &[0xA1, 0x2C, 0x7B, 0x5B, 0x00]));
        assert!(has(&R614EL_CODE[12], &[0x80, 0x70, 0x0B, 0x40]));
        assert!(has(&R614EL_CODE[13], &[0x80, 0x70, 0x0B, 0x01]));
        assert!(has(&R614EL_CODE[14], &[0xF6, 0x40, 0x08, 0x01]));
        assert!(has(&R614EL_CODE[15], &[0xBA, 0x80, 0x08, 0x00, 0x00]));
        assert!(has(&R614EL_CODE[15], &[0xB8, 0x5C, 0x94, 0x72, 0x00]));
        assert!(has(&R614EL_CODE[16], &[0xBA, 0x80, 0x08, 0x00, 0x00]));
        assert!(has(&R614EL_CODE[16], &[0xB8, 0x5C, 0x94, 0x72, 0x00]));
        assert!(has(&R614EL_CODE[17], &[0xD9, 0x5D, 0xFC]));
        assert!(has(&R614EL_CODE[17], &[0xD9, 0x1C, 0x24]));
        assert!(has(&R614EL_CODE[19], &[0x68, 0x98, 0x7F, 0x9E, 0x00]));
        assert!(has(&R614EL_CODE[20], &[0xB9, 0x02, 0x00, 0x00, 0x00]));
        assert!(has(&R614EL_CODE[20], &[0xFF, 0x51, 0x30]));
        assert!(has(&R614EL_CODE[21], &[0xB9, 0x00, 0x00, 0x02, 0x00]));
        assert!(has(&R614EL_CODE[21], &[0xFF, 0x51, 0x30]));
        assert!(has(&R614EL_CODE[22], &[0xB9, 0x10, 0x00, 0x00, 0x00]));
        assert!(has(&R614EL_CODE[22], &[0xF3, 0xA6]));
        assert!(has(
            &R614EL_CODE[23],
            &[0x80, 0x3D, 0x70, 0xF3, 0x9E, 0x00, 0x00]
        ));
        assert!(has(&R614EL_CODE[23], &[0xB8, 0xF6, 0xFF, 0xFF, 0xFF]));
        assert!(has(&R614EL_CODE[24], &[0xC7, 0x00, 0x30, 0x77, 0x58, 0x00]));
        assert!(has(&R614EL_CODE[24], &[0xC2, 0x08, 0x00]));
        assert!(has(&R614EL_CODE[25], &[0xBA, 0x01, 0x00, 0x00, 0x00]));
        assert!(has(&R614EL_CODE[25], &[0x89, 0x15, 0x08, 0x1A, 0x66, 0x00]));
        assert!(has(&R614EL_CODE[26], &[0xC2, 0x04, 0x00]));
        assert!(has(
            &R614EL_CODE[27],
            &[0x80, 0x3D, 0x74, 0xF3, 0x9E, 0x00, 0x00]
        ));
        assert!(has(&R614EL_CODE[27], &[0x8B, 0x15, 0x80, 0xF3, 0x9E, 0x00]));
        assert!(has(&R614EL_CODE[27], &[0xFF, 0x15, 0xD0, 0xF5, 0x58, 0x00]));
    }

    #[test]
    fn r614el_55e020_builds_node_then_finishes() {
        let mut node = R614EL_Node18_28::default();
        let log = RefCell::new(Vec::<u32>::new());
        let r = r614el_55e020(
            0x1111_2222,
            0x3333_4444,
            0x5555_6666,
            0x7777_8888,
            |a| {
                log.borrow_mut().push(a);
                0xAAAA_0001
            },
            |eax, edx, ecx, ebx| {
                assert_eq!(
                    (eax, edx, ecx, ebx),
                    (5, 0x7777_8888, 0xAAAA_0001, 0x5555_6666)
                );
                log.borrow_mut().push(eax);
                0xBBBB_0002
            },
            |v| {
                assert_eq!(v, 0xBBBB_0002);
                log.borrow_mut().push(v);
                0xCCCC_0003
            },
            &mut node,
        );
        assert_eq!(r, 0xCCCC_0003);
        assert_eq!(node.at_18, 0x1111_2222);
        assert_eq!(node.at_28, 0x3333_4444);
        assert_eq!(*log.borrow(), [0x1111_2222, 5, 0xBBBB_0002]);
    }

    #[test]
    fn r614el_5601f0_null_short_circuit_and_full_path() {
        let r = r614el_5601f0(
            1,
            2,
            3,
            4,
            |a, b, c, d| {
                assert_eq!((a, b, c, d), (1, 2, 3, 0));
                0
            },
            |_| panic!("release must not run when v == 0"),
            |_, _| panic!("finish must not run when v == 0"),
        );
        assert_eq!(r, 0);
        let log = RefCell::new(Vec::<&'static str>::new());
        let r = r614el_5601f0(
            0x10,
            0x20,
            0x30,
            0x40,
            |a, b, c, d| {
                assert_eq!((a, b, c, d), (0x10, 0x20, 0x30, 0));
                0x8000
            },
            |v| {
                assert_eq!(v, 0x8000);
                log.borrow_mut().push("55DC50");
            },
            |eax, esi| {
                assert_eq!((eax, esi), (0x8000, 0x40));
                log.borrow_mut().push("55DB00");
                0x99
            },
        );
        assert_eq!(r, 0x99);
        assert_eq!(*log.borrow(), ["55DC50", "55DB00"]);
        assert_eq!(&R614EL_CODE[1][15..17], &[0x75, 0x05]);
    }

    #[test]
    fn r614el_560290_uses_edx_ecx_args_and_returns_finish() {
        let r = r614el_560290(
            0x11,
            0x22,
            0x33,
            |edx, ecx, ebx| {
                assert_eq!((edx, ecx, ebx), (0x11, 0x22, 0));
                0x8001
            },
            |v| assert_eq!(v, 0x8001),
            |eax, esi| {
                assert_eq!((eax, esi), (0x8001, 0x33));
                0x1234
            },
        );
        assert_eq!(r, 0x1234);
        let r0 = r614el_560290(
            0,
            0,
            0,
            |_, _, _| 0,
            |_| panic!("release must not run when v == 0"),
            |_, _| panic!("finish must not run when v == 0"),
        );
        assert_eq!(r0, 0);
        assert_eq!(
            r614el_flow_target(R614EL_CODE[2], R614EL_EAS[2], 4),
            Some(0x0055_E120)
        );
    }

    #[test]
    fn r614el_5602c0_uses_string_init_then_finish() {
        let r = r614el_5602c0(
            0x1234_5678,
            0x77,
            |eax, ebx| {
                assert_eq!((eax, ebx), (0x1234_5678, 0));
                0x9000
            },
            |v| assert_eq!(v, 0x9000),
            |eax, esi| {
                assert_eq!((eax, esi), (0x9000, 0x77));
                0x55
            },
        );
        assert_eq!(r, 0x55);
        let r0 = r614el_5602c0(
            0,
            0,
            |_, _| 0,
            |_| panic!("release must not run"),
            |_, _| panic!("finish must not run"),
        );
        assert_eq!(r0, 0);
        assert_eq!(
            r614el_flow_target(R614EL_CODE[3], R614EL_EAS[3], 4),
            Some(0x0055_DEB0)
        );
    }

    #[test]
    fn r614el_5602f0_uses_string_init_then_finish() {
        let r = r614el_5602f0(
            0x8765_4321,
            0x88,
            |eax, ebx| {
                assert_eq!((eax, ebx), (0x8765_4321, 0));
                0x9001
            },
            |v| assert_eq!(v, 0x9001),
            |eax, esi| {
                assert_eq!((eax, esi), (0x9001, 0x88));
                0x66
            },
        );
        assert_eq!(r, 0x66);
        assert_eq!(
            r614el_flow_target(R614EL_CODE[4], R614EL_EAS[4], 4),
            Some(0x0055_DEE0)
        );
    }

    #[test]
    fn r614el_56b110_stack_buffer_two_indirect_calls() {
        let r = r614el_56b110(
            0xAA,
            0xBB,
            |a1, buf| {
                assert_eq!(a1, 0xAA);
                buf[0] = 0x5A;
                buf[0x18FF] = 0xA5;
            },
            |buf, edx, ebx| {
                assert_eq!((edx, ebx), (0xBB, 0xAA));
                assert_eq!(buf[0], 0x5A);
                assert_eq!(buf[0x18FF], 0xA5);
                0x1234
            },
        );
        assert_eq!(r, 0x1234);
        assert_eq!(R614EL_DWORD_A11338, [0u32; 7]);
        assert_eq!(R614EL_DWORD_A11334, [0u32; 7]);
        assert!(has(&R614EL_CODE[5], &[0x81, 0xC4, 0x00, 0x19, 0x00, 0x00]));
        assert!(has(&R614EL_CODE[5], &[0xFF, 0x15, 0x38, 0x13, 0xA1, 0x00]));
        assert!(has(&R614EL_CODE[5], &[0xFF, 0x15, 0x34, 0x13, 0xA1, 0x00]));
    }

    #[test]
    fn r614el_42e470_calls_setup_then_two_progress_calls() {
        assert_eq!(R614EL_DWORD_7C3CF0, [100, 100, 100, 100, 100, 97, 97]);
        let calls = RefCell::new(Vec::<(u32, u32)>::new());
        let r = r614el_42e470(
            R614EL_DWORD_7C3CF0[5],
            |eax| assert_eq!(eax, 0x7F),
            |eax, edx| {
                calls.borrow_mut().push((eax, edx));
                if eax == 0 {
                    0
                } else {
                    0x1234
                }
            },
        );
        assert_eq!(r, 0x1234);
        assert_eq!(*calls.borrow(), [(0, 0), (100, 97)]);
        assert!(has(&R614EL_CODE[6], &[0xB8, 0x64, 0x00, 0x00, 0x00]));
    }

    #[test]
    fn r614el_463720_guarded_store_sets_byte_and_field58() {
        assert_eq!(R614EL_DWORD_682108, [0u32; 7]);
        let mut flag = 0u8;
        let write = RefCell::new((0u32, 0u32));
        let r = r614el_463720(1, &mut flag, R614EL_DWORD_682108[0], |base, val| {
            *write.borrow_mut() = (base, val);
        });
        assert_eq!((r, flag), (0, 1));
        assert_eq!(*write.borrow(), (0, 4));
        let mut untouched = 7u8;
        let r = r614el_463720(0, &mut untouched, 0, |_, _| {
            panic!("must not write when a1 == 0")
        });
        assert_eq!(r, 0);
        assert_eq!(untouched, 7);
    }

    #[test]
    fn r614el_zero42_shared_body_returns_zero() {
        let fns: [fn(u32, u32) -> u32; 3] = [r614el_463b80, r614el_465c80, r614el_476390];
        for f in fns {
            for &(a, b) in &[(0u32, 0u32), (1, 0xFFFF_FFFF), (0x8000_0000, 7)] {
                assert_eq!(f(a, b), 0);
            }
        }
        assert_eq!(R614EL_CODE[8], R614EL_ZERO42_A);
        assert_eq!(R614EL_CODE[9], R614EL_ZERO42_A);
        assert_eq!(R614EL_CODE[10], R614EL_ZERO42_A);
        assert_eq!(
            R614EL_CODE_SHA256[9],
            "6ddbcee7c30b61565b4b2fe6558b3785ee9cc20b8fab3fb165b81520d4f7c9ae"
        );
        assert_eq!(R614EL_CODE_FNV64[10], 0x6911_F4D7_75AB_6DF7);
    }

    #[test]
    fn r614el_4aabf0_zero42_swapped_dead_copies() {
        for &(a, b) in &[(0u32, 0u32), (1, 0xFFFF_FFFF), (0x8000_0000, 7)] {
            assert_eq!(r614el_4aabf0(a, b), 0);
        }
        assert_eq!(R614EL_CODE[18], R614EL_ZERO42_B);
        assert_eq!(
            R614EL_CODE_SHA256[18],
            "f96cefb55203566e5902f1a16fa6597e7ace6bdc0068a4281ff6c1831c79b957"
        );
        assert_eq!(R614EL_CODE_FNV64[18], 0x3168_12A1_E644_4517);
        assert_ne!(R614EL_ZERO42_A, R614EL_ZERO42_B);
    }

    #[test]
    fn r614el_4870e0_calls_46e4d0_with_global_75() {
        assert_eq!(R614EL_DWORD_7C3ECC, [75u32; 7]);
        let seen = RefCell::new((0u32, 0u32, 0u32));
        let r = r614el_4870e0(0x7777, R614EL_DWORD_7C3ECC[0], |eax, edx, ecx| {
            *seen.borrow_mut() = (eax, edx, ecx);
        });
        assert_eq!(r, 0);
        assert_eq!(*seen.borrow(), (0, 75, 0x7777));
        assert!(has(&R614EL_CODE[11], &[0x31, 0xC0]));
    }

    #[test]
    fn r614el_48b1c0_xors_byte_b_0x40() {
        assert_eq!(R614EL_DWORD_5B7B2C, [0u32; 7]);
        let mut b = 0xF3u8;
        assert_eq!(r614el_48b1c0(&mut b), 0);
        assert_eq!(b, 0xB3);
        let mut b = 0x40u8;
        assert_eq!(r614el_48b1c0(&mut b), 0);
        assert_eq!(b, 0);
    }

    #[test]
    fn r614el_48b1f0_xors_byte_b_0x01() {
        let mut b = 0xF2u8;
        assert_eq!(r614el_48b1f0(&mut b), 0);
        assert_eq!(b, 0xF3);
        let mut b = 1u8;
        assert_eq!(r614el_48b1f0(&mut b), 0);
        assert_eq!(b, 0);
    }

    #[test]
    fn r614el_4945b0_tests_flag_bit_and_returns_zero() {
        for f in [0u8, 1, 2, 0xFF] {
            assert_eq!(r614el_4945b0(f), 0);
        }
        assert!(has(&R614EL_CODE[14], &[0xF6, 0x40, 0x08, 0x01]));
        assert_eq!(&R614EL_CODE[14][22..24], &[0x75, 0x0C]);
        assert_eq!(&R614EL_CODE[14][36..38], &[0x31, 0xC0]);
    }

    #[test]
    fn r614el_494e50_zeroes_2176_dump_bytes() {
        let r = r614el_494e50(|eax, edx| {
            assert_eq!((eax, edx), (0x0072_945C, 0x880));
            eax as i32
        });
        assert_eq!(r, 0x0072_945C);
        assert_eq!(R614EL_ZERO_BYTES_72945C, [0u16; 7]);
        assert_eq!(
            R614EL_BYTES_72945C_SHA256,
            "5626d9a8f1d7364b61839a6d47fdc7e1519abda6704ab341fe8d34575f0faa8e"
        );
    }

    #[test]
    fn r614el_494ea0_zeroes_2176_dump_bytes() {
        let r = r614el_494ea0(|eax, edx| {
            assert_eq!((eax, edx), (0x0072_945C, 0x880));
            eax as i32
        });
        assert_eq!(r, 0x0072_945C);
        assert_eq!(R614EL_ZERO_BYTES_72945C, [0u16; 7]);
        assert_eq!(&R614EL_CODE[15][32], &R614EL_CODE[16][32]);
        assert_ne!(R614EL_CODE[15], R614EL_CODE[16]);
    }

    #[test]
    fn r614el_4a3150_fetches_float_writes_plus_one_and_returns_bits() {
        assert_eq!(R614EL_F32_5B9304_BITS, [0x449A_4000u32; 7]);
        assert_eq!(f32::from_bits(R614EL_F32_5B9304_BITS[0]), 1234.0);
        let mut stored = 0.0f32;
        let r = r614el_4a3150(
            0x9000,
            |eax, edx| {
                assert_eq!((eax, edx), (0x9000, 0));
                2.5
            },
            |v| {
                assert_eq!(v, 2.5);
                stored = v + 1.0;
            },
        );
        assert_eq!(r, 2.5f32.to_bits());
        assert_eq!(stored, 3.5);
    }

    #[test]
    fn r614el_54c0f0_returns_sum_or_zero() {
        assert_eq!(R614EL_DWORD_9E7F98, [0u32; 7]);
        let r = r614el_54c0f0(0x1000, 0x2222, |eax, edx, ecx, ebx, stack| {
            assert_eq!((eax, edx, ebx, stack), (0x1000, 0, 0x2222, 0x009E_7F98));
            *ecx = 0x34;
            0x8000_0000
        });
        assert_eq!(r, 0x1034);
        let r0 = r614el_54c0f0(0x1000, 0x2222, |_, _, ecx, _, _| {
            *ecx = 0x34;
            0
        });
        assert_eq!(r0, 0);
    }

    #[test]
    fn r614el_5510b0_dispatches_request_kind_2_via_slot_30() {
        let seen = RefCell::new((0u32, [0u32; 3]));
        let r = r614el_5510b0(0x1000, 0x2000, 0x3000, |this, req, out| {
            *out = 0x99;
            *seen.borrow_mut() = (this, req);
        });
        assert_eq!(r, 0x99);
        assert_eq!(*seen.borrow(), (0x1000, [2, 0x3000, 0x2000]));
        assert_eq!(R614EL_5510_VTABLE_SLOT, 0x30);
    }

    #[test]
    fn r614el_5510e0_dispatches_request_kind_20000_via_slot_30() {
        let seen = RefCell::new((0u32, [0u32; 3]));
        let r = r614el_5510e0(0x1000, 0x2000, 0x3000, |this, req, out| {
            *out = 0x9A;
            *seen.borrow_mut() = (this, req);
        });
        assert_eq!(r, 0x9A);
        assert_eq!(*seen.borrow(), (0x1000, [0x20000, 0x3000, 0x2000]));
    }

    #[test]
    fn r614el_5596d0_memcmp16_equality() {
        let a = [0x11u8; 16];
        assert_eq!(r614el_5596d0(&a, &a), 1);
        let mut b = a;
        b[15] = 0x12;
        assert_eq!(r614el_5596d0(&a, &b), 0);
        assert_eq!(r614el_5596d0(&[0u8; 16], &[0u8; 16]), 1);
        assert_eq!(R614EL_5596D0_LEN, 16);
    }

    #[test]
    fn r614el_5661a8_disabled_and_enabled_paths() {
        assert_eq!(R614EL_BYTE_9EF370, [1u8; 7]);
        let r = r614el_5661a8(
            0x1234,
            0,
            || panic!("lock must not run when disabled"),
            |_| panic!("body must not run when disabled"),
            || panic!("unlock must not run when disabled"),
        );
        assert_eq!(r, -10);
        let log = RefCell::new(Vec::<&'static str>::new());
        let r = r614el_5661a8(
            0x1234,
            1,
            || log.borrow_mut().push("54B904"),
            |a| {
                assert_eq!(a, 0x1234);
                log.borrow_mut().push("566198");
                0x77
            },
            || log.borrow_mut().push("54B91C"),
        );
        assert_eq!(r, 0x77);
        assert_eq!(*log.borrow(), ["54B904", "566198", "54B91C"]);
    }

    #[test]
    fn r614el_5877a8_fills_descriptor_and_callback_returns_20() {
        assert_eq!(
            R614EL_CALLBACK_587730_11,
            [0x51, 0x56, 0x57, 0x55, 0x83, 0xEC, 0x04, 0x89, 0xD5, 0x89, 0x1C]
        );
        assert_eq!(
            R614EL_CALLBACK_587730_SHA256,
            "8943a35bde070d3f2c1f222ed8e5f6379b9af073acb88ab4c514527f3dee1097"
        );
        let mut d = R614EL_Desc5877::default();
        let mut cb = 0u32;
        let r = r614el_5877a8(&mut d, 0x11, 0x22, 0x33, -3, &mut cb);
        assert_eq!(r, 20);
        assert_eq!(
            d,
            R614EL_Desc5877 {
                at_00: 0x11,
                at_04: 0,
                at_08: 0x33,
                at_0c: 0x22,
                at_10: 0xFFFF_FFFE,
            }
        );
        assert_eq!(cb, 0x0058_7730);
        let mut d2 = R614EL_Desc5877::default();
        let mut cb2 = 0u32;
        assert_eq!(r614el_5877a8(&mut d2, 7, 8, 9, 0x7FFF_FFFF, &mut cb2), 20);
        assert_eq!(d2.at_10, 0x3FFF_FFFF);
    }

    #[test]
    fn r614el_4420d0_sets_global_and_returns_5() {
        assert_eq!(R614EL_DWORD_661A08, [0u32; 7]);
        let mut g = 0xDEAD_BEEF;
        assert_eq!(r614el_4420d0(&mut g), 5);
        assert_eq!(g, 1);
    }

    #[test]
    fn r614el_547220_sin_cos_then_ratio() {
        assert_eq!(R614EL_F64_5A9E68_BITS, [0x4019_21FB_2C75_6DAF; 7]);
        assert_eq!(R614EL_F64_5A9E70_BITS, [0x4019_21FB_2C75_6DAF; 7]);
        let scale = f64::from_bits(R614EL_F64_5A9E68_BITS[0]);
        assert!((scale - std::f64::consts::TAU).abs() < 1e-6);
        let r = r614el_547220(
            30.0,
            |a| {
                assert_eq!(a, 30.0);
                (0.5, 0.25)
            },
            |s, c| {
                assert_eq!((s, c), (0.5, 0.25));
                (s / c) as f64
            },
        );
        assert_eq!(r, 2.0);
    }

    #[test]
    fn r614el_548dac_drains_count_leave_cs_each_time() {
        assert_eq!(R614EL_BYTE_9EF374, [0, 0, 0, 0, 0, 1, 0]);
        assert_eq!(
            R614EL_DWORD_9EF380,
            [
                0x00B4_0E40,
                0x001F_0E40,
                0x001F_0E40,
                0x028F_0E40,
                0x001F_0E40,
                0x00A8_0E40,
                0x001F_0E40
            ]
        );
        assert_eq!(
            R614EL_IAT_58F5D0,
            [
                0x778D_E8C0,
                0x778D_E8C0,
                0x778D_E8C0,
                0x778D_E8C0,
                0x778D_E8C0,
                0x77B7_E8C0,
                0x77B7_E8C0
            ]
        );
        let mut count = 1i8;
        let seen = RefCell::new(Vec::<u32>::new());
        r614el_548dac(&mut count, R614EL_DWORD_9EF380[0], |cs| {
            seen.borrow_mut().push(cs);
        });
        assert_eq!(count, 0);
        assert_eq!(*seen.borrow(), [0x00B4_0E40]);
        let mut count = 3i8;
        let n = RefCell::new(0u32);
        r614el_548dac(&mut count, 0x1111, |cs| {
            assert_eq!(cs, 0x1111);
            *n.borrow_mut() += 1;
        });
        assert_eq!((count, *n.borrow()), (0, 3));
        let mut count = -1i8;
        r614el_548dac(&mut count, 0, |_| panic!("must not leave"));
        assert_eq!(count, -1);
        let mut count = 0i8;
        r614el_548dac(&mut count, 0, |_| panic!("must not leave"));
        assert_eq!(count, 0);
    }
}
