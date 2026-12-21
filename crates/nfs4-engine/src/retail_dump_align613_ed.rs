//! Round 613 Batch ED -- dump-numeric alignment of 28 tiny functions (22..25 B).
//!
//! Every code byte below is read from the seven sparse read-only dumps
//! (`pairfinal`, `gstatecheck`, `gstatecheck2`, `inputlive`, `inputlive2`,
//! `dialog`, `pause`) through `tools/research/dump_align_kit.py`, which maps VAs
//! via each `*.full.bin.ranges.json` sidecar.  No reference image or perceptual
//! metric is used.  All 28 bodies are byte-identical in 7/7 dumps.
//!
//! | EA | size | function | dump-disassembly semantics |
//! |---|---|---|---|
//! | 0x00557370 | 22 | `sub_557370` | call sub_56E540(eax=0x9EC374 global, edx=0x557350 callback, ebx=0) |
//! | 0x004B2650 | 23 | `sub_4B2650` | return EAX unchanged; stack-local += 0x118 discarded |
//! | 0x004BEB00 | 23 | `sub_4BEB00` | return 0 |
//! | 0x004BFAA0 | 23 | `sub_4BFAA0` | return 0 (same bytes as 4BEB00) |
//! | 0x005450C7 | 23 | `sub_5450C7` | stack-frame no-op, EAX untouched |
//! | 0x005519E0 | 23 | `sub_5519E0` | ecx=eax; ebx=3*ebx; call 0x5649F0; return EAX |
//! | 0x00551A30 | 23 | `sub_551A30` | ecx=eax; ebx=3*ebx; call 0x56AFAC; return EAX |
//! | 0x00551A80 | 23 | `sub_551A80` | ecx=eax; ebx=3*ebx; call 0x564704; return EAX |
//! | 0x00551AD0 | 23 | `sub_551AD0` | ecx=eax; ebx=3*ebx; call 0x564868; return EAX |
//! | 0x00551C40 | 23 | `sub_551C40` | RLE-ish: 0xFF skips a destination byte, else copy |
//! | 0x0056BAD0 | 23 | `sub_56BAD0` | ecx=eax; ebx=3*ebx; call 0x548660; return EAX |
//! | 0x005701B0 | 23 | `sub_5701B0` | return (dword[a1+0xC4] == 0) |
//! | 0x004654B0 | 24 | `sub_4654B0` | if a1!=0 call 0x484B80; else return 0 |
//! | 0x00517A70 | 24 | `sub_517A70` | dword_853568 = a1; return a1 |
//! | 0x00553930 | 24 | `sub_553930` | dword_5C4468 = 1; dword_5C446C = 0 |
//! | 0x0056C9D0 | 24 | `sub_56C9D0` | 32..127 -> (u16)word_5C6F8C[x], else x |
//! | 0x0056FEC0 | 24 | `sub_56FEC0` | return WSACleanup() == 0 |
//! | 0x00572230 | 24 | `sub_572230` | call [[a1+0xC]+0x50](eax=[a1+0x10], ecx=a2, edx=0, ebx=0x3C, stack=a3) |
//! | 0x004217A0 | 25 | `sub_4217A0` | return EAX unchanged; stack-local inc discarded |
//! | 0x00465180 | 25 | `sub_465180` | *(u32*)(a1+0x2C) = 0x5B2708; return 0 |
//! | 0x0046FA60 | 25 | `sub_46FA60` | return EAX unchanged; stack-local inc discarded |
//! | 0x0046FA80 | 25 | `sub_46FA80` | return EAX unchanged; stack-local inc discarded |
//! | 0x0046FD30 | 25 | `sub_46FD30` | *(u32*)(a1+0x2C) = 0x5B2C4C; return 0 |
//! | 0x004702B0 | 25 | `sub_4702B0` | *(u32*)(a1+0x2C) = 0x5B2D2C; return 0 |
//! | 0x004762F0 | 25 | `sub_4762F0` | return EAX unchanged; stack-local inc discarded |
//! | 0x00476310 | 25 | `sub_476310` | return EAX unchanged; stack-local inc discarded |
//! | 0x00476330 | 25 | `sub_476330` | return EAX unchanged; stack-local inc discarded |
//! | 0x00476350 | 25 | `sub_476350` | return EAX unchanged; stack-local inc discarded |

#![allow(dead_code)]

/// Dump order used by every `R613ED_*` per-dump array.
pub const R613ED_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

/// Entry EA, body size, and SHA-256/FNV-1a of the dumped code bytes (identical 7/7).
pub const R613ED_EAS: [u32; 28] = [
    0x00557370, 0x004B2650, 0x004BEB00, 0x004BFAA0, 0x005450C7, 0x005519E0, 0x00551A30, 0x00551A80,
    0x00551AD0, 0x00551C40, 0x0056BAD0, 0x005701B0, 0x004654B0, 0x00517A70, 0x00553930, 0x0056C9D0,
    0x0056FEC0, 0x00572230, 0x004217A0, 0x00465180, 0x0046FA60, 0x0046FA80, 0x0046FD30, 0x004702B0,
    0x004762F0, 0x00476310, 0x00476330, 0x00476350,
];

pub const R613ED_SIZES: [u16; 28] = [
    22, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 23, 24, 24, 24, 24, 24, 24, 25, 25, 25, 25, 25, 25,
    25, 25, 25, 25,
];

pub const R613ED_CODE_SHA256: [&str; 28] = [
    "94b8ee54a2958571bd8dfa64644fd4fc7842c3bc833e1dda721fe89609f5d804",
    "7ad922beb916848eea5929981d7051992731f90b8c1e028b9795c539b7c406c6",
    "bc60618b35a1462ef90888349c96e374e12324fb4a14bc7c181b3bbc06389af8",
    "bc60618b35a1462ef90888349c96e374e12324fb4a14bc7c181b3bbc06389af8",
    "e10fcc5e47428817dde32b5294e62073ea650bebde6cb632a0ba961eee12a8de",
    "3736c9178120fa1d4242aeb51e43f435291c3251f619e4bfb167068f28218ae3",
    "d2c67c16b0790728d2f06d925923fe6de46fddb31f2750baacc6dc211e1ff37e",
    "095b26fa047eba4e548e36107b417936f3071ee529567c938c04a4661f6a1720",
    "395c85e439664429d494a496e1b99f69d216090ab0a8291e1bdd4581bb7ee706",
    "95a9c316e0c2c095f23ebd4864b48997c3d65fa43fda854a24163761da2991ee",
    "197cbf743ad1655259ee17340a5f9245f2f2fb7c5661860875923cccb8610b81",
    "18caee26f6a6d8fd590d5a0a3cebb15230d114ef17b991ca684a8f203c3fd267",
    "181830318af5809ec48081970c262f31fd53b09dbaf0a9ef9ae2c2ae637528c7",
    "f756fe3b3ba63269d2ac5ace3b2fe7bbcc8e9c1f392693a7d01f5eaa02b63965",
    "4954cb9f45043f02ae2b1ee3452ee58672c817ee8cd1ebfc38c94490f20d8022",
    "3ff6bb903a5ab4c94188e400a2ebf9f6956a7e6b48e340904f75462b7e1673ac",
    "688c6a49cef5f9ec98187e9cac6682ba75c2a1d9a9e8999c5f34502941d8361b",
    "2dcaf4c5f828ae69c365eed2e7fa5efaafe592ee3ba516489b6a8e97c3cbc645",
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
    "82a0eb8782952e74c4b04e0a44de279364dafe417b37043d06c219940c52fa9c",
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
    "b24ce8092ab6a83668fa96b9008827ed486bd8e5e3b328f437152ec08aa8bedf",
    "87b24998fd9a4fa76e5f9b3f404b52579d0f5cc84a2c984bc4fbccb255b37ca6",
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
];

pub const R613ED_CODE_FNV64: [u64; 28] = [
    0x9E3CA81C0EB59ED8,
    0xE0C15613D1777C3F,
    0xC3B08E8B4A5D2AA5,
    0xC3B08E8B4A5D2AA5,
    0x86F578B6EEFAF37C,
    0x7365D0A914E1645D,
    0x7522B48ACBC7D1D3,
    0x19AB569FBEF69A30,
    0xD54F80DAF220BB5F,
    0x3DADB2A32273390F,
    0xA651FDC7CE0938D8,
    0xABBE0D2F876266ED,
    0x818095D2E88D6D96,
    0xA36DBDD3436FB8D5,
    0x4DBF9623DEC0CE7F,
    0x3EEDC37ED6E176F3,
    0x29D46BE96773426A,
    0x7FA738CA646A94A8,
    0xA6088D6EC65EB098,
    0x02B5FC4A7FC43FA8,
    0xA6088D6EC65EB098,
    0xA6088D6EC65EB098,
    0x426691C16810E761,
    0x581A63BB09DE319A,
    0xA6088D6EC65EB098,
    0xA6088D6EC65EB098,
    0xA6088D6EC65EB098,
    0xA6088D6EC65EB098,
];

/// The dumped code bytes at each EA (`pairfinal`; identical in all 7 dumps).
pub const R613ED_CODE: [&[u8]; 28] = [
    &[
        0x53, 0x52, 0xBA, 0x50, 0x73, 0x55, 0x00, 0xB8, 0x74, 0xC3, 0x9E, 0x00, 0x31, 0xDB, 0xE8,
        0xBD, 0x71, 0x01, 0x00, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x81, 0x45, 0xFC,
        0x18, 0x01, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x31, 0xD2, 0x89, 0x55, 0xFC,
        0x8B, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x31, 0xD2, 0x89, 0x55, 0xFC,
        0x8B, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x04, 0x00, 0x00, 0x00, 0x89,
        0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x89, 0xC1, 0x8D, 0x04, 0x9D, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD8, 0x89, 0xC3, 0x89,
        0xC8, 0xE8, 0xFB, 0x2F, 0x01, 0x00, 0x59, 0xC3,
    ],
    &[
        0x51, 0x89, 0xC1, 0x8D, 0x04, 0x9D, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD8, 0x89, 0xC3, 0x89,
        0xC8, 0xE8, 0x67, 0x95, 0x01, 0x00, 0x59, 0xC3,
    ],
    &[
        0x51, 0x89, 0xC1, 0x8D, 0x04, 0x9D, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD8, 0x89, 0xC3, 0x89,
        0xC8, 0xE8, 0x6F, 0x2C, 0x01, 0x00, 0x59, 0xC3,
    ],
    &[
        0x51, 0x89, 0xC1, 0x8D, 0x04, 0x9D, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD8, 0x89, 0xC3, 0x89,
        0xC8, 0xE8, 0x83, 0x2D, 0x01, 0x00, 0x59, 0xC3,
    ],
    &[
        0x51, 0x8A, 0x08, 0x40, 0x80, 0xF9, 0xFF, 0x75, 0x06, 0x42, 0x4B, 0x75, 0xF4, 0x59, 0xC3,
        0x88, 0x0A, 0x42, 0x4B, 0x75, 0xEC, 0x59, 0xC3,
    ],
    &[
        0x51, 0x89, 0xC1, 0x8D, 0x04, 0x9D, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD8, 0x89, 0xC3, 0x89,
        0xC8, 0xE8, 0x7B, 0xCB, 0xFD, 0xFF, 0x59, 0xC3,
    ],
    &[
        0x05, 0xC4, 0x00, 0x00, 0x00, 0xE8, 0xB6, 0xDF, 0xFF, 0xFF, 0x85, 0xC0, 0x75, 0x06, 0xB8,
        0x01, 0x00, 0x00, 0x00, 0xC3, 0x31, 0xC0, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x74, 0x05,
        0xE8, 0xBC, 0xF6, 0x01, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x8B, 0x45, 0xF8,
        0xA3, 0x68, 0x35, 0x85, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x51, 0x52, 0xB9, 0x01, 0x00, 0x00, 0x00, 0x31, 0xD2, 0x89, 0x0D, 0x68, 0x44, 0x5C, 0x00,
        0x89, 0x15, 0x6C, 0x44, 0x5C, 0x00, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x83, 0xF8, 0x20, 0x7C, 0x12, 0x83, 0xF8, 0x7F, 0x7F, 0x0D, 0x66, 0x8B, 0x04, 0x45, 0x8C,
        0x6F, 0x5C, 0x00, 0x25, 0xFF, 0xFF, 0x00, 0x00, 0xC3,
    ],
    &[
        0x51, 0x52, 0xE8, 0x1D, 0xEA, 0x01, 0x00, 0x85, 0xC0, 0x75, 0x08, 0xB8, 0x01, 0x00, 0x00,
        0x00, 0x5A, 0x59, 0xC3, 0x31, 0xC0, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x51, 0x56, 0x53, 0x89, 0xD1, 0x8B, 0x70, 0x0C, 0xBB, 0x3C, 0x00, 0x00, 0x00, 0x8B, 0x40,
        0x10, 0x31, 0xD2, 0xFF, 0x56, 0x50, 0x5E, 0x59, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xC7, 0x40, 0x2C,
        0x08, 0x27, 0x5B, 0x00, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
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
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xC7, 0x40, 0x2C,
        0x4C, 0x2C, 0x5B, 0x00, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xC7, 0x40, 0x2C,
        0x2C, 0x2D, 0x5B, 0x00, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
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
];

/// Direct `call rel32` instructions as `(offset-in-body, target)`.
pub const R613ED_CALLS: [&[(u8, u32)]; 28] = [
    &[(14, 0x0056E540)],
    &[],
    &[],
    &[],
    &[],
    &[(16, 0x005649F0)],
    &[(16, 0x0056AFAC)],
    &[(16, 0x00564704)],
    &[(16, 0x00564868)],
    &[],
    &[(16, 0x00548660)],
    &[(5, 0x0056E170)],
    &[(15, 0x00484B80)],
    &[],
    &[],
    &[],
    &[(2, 0x0058E8E4)],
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

/// `sub_557350` callback body (24 B) passed to `sub_56E540` by `sub_557370`.
pub const R613ED_CALLBACK_557350_CODE: [u8; 24] = [
    0x8B, 0x50, 0x08, 0x83, 0x7A, 0x10, 0x00, 0x75, 0x06, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xC3, 0xFF,
    0x52, 0x10, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xC3,
];

/// `sub_56E170` body: `mov eax, [eax]; ret` (3 B).
pub const R613ED_DEREF_56E170_CODE: [u8; 3] = [0x8B, 0x00, 0xC3];

/// `sub_58E8E4` thunk: `jmp dword ptr [0x0058F73C]` (`__imp_WSACleanup`).
pub const R613ED_THUNK_58E8E4_CODE: [u8; 6] = [0xFF, 0x25, 0x3C, 0xF7, 0x58, 0x00];

// ---------------------------------------------------------------------------
// Dump-observed globals (7 values in R613ED_DUMPS order).
// ---------------------------------------------------------------------------

/// First dword of the global object at 0x009EC374 (16 bytes zero in 7/7 dumps).
pub const R613ED_OBJ_9EC374: [u32; 7] = [0; 7];

/// `R613ED_DWORD_853568` = 0x00853568 (zero in 7/7 dumps).
pub const R613ED_DWORD_853568: [u32; 7] = [0; 7];

/// `R613ED_DWORD_5C4468` = 0x005C4468 (zero in 7/7 dumps).
pub const R613ED_DWORD_5C4468: [u32; 7] = [0; 7];

/// `R613ED_DWORD_5C446C` = 0x005C446C (seven observed values, all even).
pub const R613ED_DWORD_5C446C: [u32; 7] = [
    0x092D_5EF8,
    0x0694_5EF8,
    0x069F_5EF8,
    0x0696_5EF8,
    0x0694_5EF8,
    0x0686_E490,
    0x068C_5EF8,
];

/// `__imp_WSACleanup` IAT slot 0x0058F73C (5x 0x76116400, 2x 0x77956400).
pub const R613ED_IAT_58F73C: [u32; 7] = [
    0x7611_6400,
    0x7611_6400,
    0x7611_6400,
    0x7611_6400,
    0x7611_6400,
    0x7795_6400,
    0x7795_6400,
];

/// Dword content at 0x005B2708 in the seven dumps.
pub const R613ED_DWORD_5B2708: [u32; 7] = [0x006C_0D54; 7];

/// Dword content at 0x005B2C4C in the seven dumps.
pub const R613ED_DWORD_5B2C4C: [u32; 7] = [0x006C_9C9C; 7];

/// Dword content at 0x005B2D2C in the seven dumps (`dialog` differs).
pub const R613ED_DWORD_5B2D2C: [u32; 7] = [
    0x0068_ECB4,
    0x0068_ECB4,
    0x0068_ECB4,
    0x0068_ECB4,
    0x0068_ECB4,
    0x006A_EFDC,
    0x0068_ECB4,
];

/// `word_5C6F8C[0..128]` read from 0x005C6F8C; identical in 7/7 dumps
/// (FNV-1a 64 over the 256 little-endian bytes = 0xC48A7F4A9CE3AEA2).
pub const R613ED_WORD_5C6F8C: [u16; 128] = [
    0x7B7A, 0x787E, 0x7B7B, 0x7E7B, 0x7B7A, 0x787E, 0x7D7F, 0x7E6D, 0x7878, 0x787E, 0x7D78, 0x427D,
    0x7B7B, 0x787E, 0x7D7F, 0x7E6D, 0x7D7D, 0x7D7D, 0x7D7F, 0x7D7D, 0x7878, 0x787E, 0x7D7F, 0x7E6D,
    0x7D7D, 0x7D7D, 0x7D7D, 0x7D6D, 0x7E7E, 0x7E7E, 0x7E7E, 0x427E, 0x8140, 0x8149, 0x8167, 0x8194,
    0x8190, 0x8193, 0x8195, 0x8166, 0x8169, 0x816A, 0x8196, 0x817B, 0x8143, 0x817C, 0x8144, 0x815E,
    0x824F, 0x8250, 0x8251, 0x8252, 0x8253, 0x8254, 0x8255, 0x8256, 0x8257, 0x8258, 0x8146, 0x8147,
    0x8183, 0x8181, 0x8184, 0x8148, 0x8197, 0x8260, 0x8261, 0x8262, 0x8263, 0x8264, 0x8265, 0x8266,
    0x8267, 0x8268, 0x8269, 0x826A, 0x826B, 0x826C, 0x826D, 0x826E, 0x826F, 0x8270, 0x8271, 0x8272,
    0x8273, 0x8274, 0x8275, 0x8276, 0x8277, 0x8278, 0x8279, 0x816D, 0x815F, 0x816E, 0x81AA, 0x8151,
    0x8165, 0x8281, 0x8282, 0x8283, 0x8284, 0x8285, 0x8286, 0x8287, 0x8288, 0x8289, 0x828A, 0x828B,
    0x828C, 0x828D, 0x828E, 0x828F, 0x8290, 0x8291, 0x8292, 0x8293, 0x8294, 0x8295, 0x8296, 0x8297,
    0x8298, 0x8299, 0x829A, 0x816F, 0x8162, 0x8170, 0x8160, 0x81A6,
];

/// FNV-1a 64 helper used to pin the 256-byte table contents.
pub fn r613ed_fnv64(data: &[u8]) -> u64 {
    let mut h = 0xCBF2_9CE4_8422_2325u64;
    for &b in data {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

/// Decode a direct `call rel32` at `off` inside a dumped body.
pub fn r613ed_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let end = off.checked_add(5)?;
    if code.get(off..end)?.first() != Some(&0xE8) {
        return None;
    }
    let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
    Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
}

// ===========================================================================
// Function bodies (EA order)
// ===========================================================================

/// `sub_557370` @ 0x00557370: pushes ebx/edx, sets eax=0x9EC374 (global object),
/// edx=0x557350 (callback), ebx=0, calls 0x56E540, restores edx/ebx, returns EAX.
pub fn r613ed_557370(call: impl FnOnce(u32, u32, u32) -> i32) -> i32 {
    call(0x009E_C374, 0x0055_7350, 0)
}

/// `sub_4B2650` @ 0x004B2650: returns EAX unchanged; the stack-local copy is
/// incremented by 0x118 after EAX is loaded and is never observable.
pub fn r613ed_4b2650(a: u32) -> u32 {
    a
}

/// `sub_4BEB00` @ 0x004BEB00: xor edx,edx / local 0 -> returns 0.
pub fn r613ed_4beb00() -> i32 {
    0
}

/// `sub_4BFAA0` @ 0x004BFAA0: byte-identical body to `sub_4BEB00`, returns 0.
pub fn r613ed_4bfaa0() -> i32 {
    0
}

/// `sub_5450C7` @ 0x005450C7: saves/restores ebx,ecx,edx,esi,edi,ebp around a
/// 4-byte stack frame; no writes and EAX is untouched.
pub fn r613ed_5450c7() {}

/// Shared register image of the `sub_5519E0` family: ecx=eax, ebx=3*ebx.
fn r613ed_thunk_3x(
    eax: u32,
    edx: u32,
    ebx: u32,
    call: impl FnOnce(u32, u32, u32, u32) -> i32,
) -> i32 {
    call(eax, edx, eax, ebx.wrapping_mul(3))
}

/// `sub_5519E0` @ 0x005519E0: call 0x5649F0 with ecx=eax, ebx=3*ebx.
pub fn r613ed_5519e0(
    eax: u32,
    edx: u32,
    ebx: u32,
    call: impl FnOnce(u32, u32, u32, u32) -> i32,
) -> i32 {
    r613ed_thunk_3x(eax, edx, ebx, call)
}

/// `sub_551A30` @ 0x00551A30: call 0x56AFAC with ecx=eax, ebx=3*ebx.
pub fn r613ed_551a30(
    eax: u32,
    edx: u32,
    ebx: u32,
    call: impl FnOnce(u32, u32, u32, u32) -> i32,
) -> i32 {
    r613ed_thunk_3x(eax, edx, ebx, call)
}

/// `sub_551A80` @ 0x00551A80: call 0x564704 with ecx=eax, ebx=3*ebx.
pub fn r613ed_551a80(
    eax: u32,
    edx: u32,
    ebx: u32,
    call: impl FnOnce(u32, u32, u32, u32) -> i32,
) -> i32 {
    r613ed_thunk_3x(eax, edx, ebx, call)
}

/// `sub_551AD0` @ 0x00551AD0: call 0x564868 with ecx=eax, ebx=3*ebx.
pub fn r613ed_551ad0(
    eax: u32,
    edx: u32,
    ebx: u32,
    call: impl FnOnce(u32, u32, u32, u32) -> i32,
) -> i32 {
    r613ed_thunk_3x(eax, edx, ebx, call)
}

/// `sub_551C40` @ 0x00551C40: do-while over `n >= 1` output slots.  Reads one
/// source byte per slot; 0xFF advances dst without writing, else copies byte.
/// Returns the number of source bytes consumed (final EAX).  Retail with n==0
/// would wrap the decrement to 0xFFFFFFFF, so the model asserts n >= 1.
pub fn r613ed_551c40(src: &[u8], dst: &mut [u8], n: u32) -> usize {
    assert!(n >= 1, "retail do-while underflows count 0");
    let n = n as usize;
    assert!(src.len() >= n && dst.len() >= n, "buffers too short");
    let mut si = 0usize;
    let mut di = 0usize;
    for _ in 0..n {
        let c = src[si];
        si += 1;
        if c == 0xFF {
            di += 1;
        } else {
            dst[di] = c;
            di += 1;
        }
    }
    si
}

/// `sub_56BAD0` @ 0x0056BAD0: call 0x548660 with ecx=eax, ebx=3*ebx.
pub fn r613ed_56bad0(
    eax: u32,
    edx: u32,
    ebx: u32,
    call: impl FnOnce(u32, u32, u32, u32) -> i32,
) -> i32 {
    r613ed_thunk_3x(eax, edx, ebx, call)
}

/// `sub_5701B0` @ 0x005701B0: `add eax,0xC4; call sub_56E170` (`mov eax,[eax]`);
/// returns 1 when the loaded dword is zero, else 0.
pub fn r613ed_5701b0(dword_at_a1_plus_c4: u32) -> i32 {
    if dword_at_a1_plus_c4 == 0 {
        1
    } else {
        0
    }
}

/// `sub_4654B0` @ 0x004654B0: if a1 != 0 call 0x484B80 (ignores args) and return
/// its EAX; otherwise return 0.
pub fn r613ed_4654b0(a1: u32, cleanup: impl FnOnce() -> i32) -> i32 {
    if a1 != 0 {
        cleanup()
    } else {
        0
    }
}

/// `sub_517A70` @ 0x00517A70: `mov [0x853568], eax; return eax`.
pub fn r613ed_517a70(slot: &mut u32, a1: u32) -> u32 {
    *slot = a1;
    a1
}

/// `sub_553930` @ 0x00553930: `dword_5C4468 = 1; dword_5C446C = 0`.
pub fn r613ed_553930(slot_5c4468: &mut u32, slot_5c446c: &mut u32) {
    *slot_5c4468 = 1;
    *slot_5c446c = 0;
}

/// `sub_56C9D0` @ 0x0056C9D0: signed range check 0x20..=0x7F; in-range returns
/// zero-extended `(u16)word_5C6F8C[x]`, otherwise returns x unchanged.
pub fn r613ed_56c9d0(x: i32, table: &[u16; 128]) -> i32 {
    if (0x20..=0x7F).contains(&x) {
        table[x as usize] as i32
    } else {
        x
    }
}

/// `sub_56FEC0` @ 0x0056FEC0: call 0x58E8E4 (jmp [__imp_WSACleanup]); returns 1
/// iff the API returns 0.
pub fn r613ed_56fec0(cleanup: impl FnOnce() -> i32) -> i32 {
    if cleanup() == 0 {
        1
    } else {
        0
    }
}

/// `sub_572230` @ 0x00572230: virtual call through `[[a1+0xC]+0x50]`; at the
/// indirect call EAX=[a1+0x10], ECX=a2, EDX=0, EBX=0x3C, and the pushed
/// incoming EBX (`a3`) is the one stack argument (callee returns with `ret 4`).
/// `call` receives (eax, ecx, edx, ebx, stack_arg) and returns the callee EAX.
pub fn r613ed_572230(
    field_10: u32,
    a2: u32,
    a3: u32,
    call: impl FnOnce(u32, u32, u32, u32, u32) -> i32,
) -> i32 {
    call(field_10, a2, 0, 0x3C, a3)
}

/// `sub_4217A0` @ 0x004217A0: returns EAX unchanged; stack-local copy is
/// incremented and discarded.
pub fn r613ed_4217a0(a: u32) -> u32 {
    a
}

/// `sub_465180` @ 0x00465180: `*(u32*)(a1+0x2C) = 0x5B2708; return 0`.
pub fn r613ed_465180(slot: &mut u32) -> i32 {
    *slot = 0x005B_2708;
    0
}

/// `sub_46FA60` @ 0x0046FA60: identity (dead stack-local inc).
pub fn r613ed_46fa60(a: u32) -> u32 {
    a
}

/// `sub_46FA80` @ 0x0046FA80: identity (dead stack-local inc).
pub fn r613ed_46fa80(a: u32) -> u32 {
    a
}

/// `sub_46FD30` @ 0x0046FD30: `*(u32*)(a1+0x2C) = 0x5B2C4C; return 0`.
pub fn r613ed_46fd30(slot: &mut u32) -> i32 {
    *slot = 0x005B_2C4C;
    0
}

/// `sub_4702B0` @ 0x004702B0: `*(u32*)(a1+0x2C) = 0x5B2D2C; return 0`.
pub fn r613ed_4702b0(slot: &mut u32) -> i32 {
    *slot = 0x005B_2D2C;
    0
}

/// `sub_4762F0` @ 0x004762F0: identity (dead stack-local inc).
pub fn r613ed_4762f0(a: u32) -> u32 {
    a
}

/// `sub_476310` @ 0x00476310: identity (dead stack-local inc).
pub fn r613ed_476310(a: u32) -> u32 {
    a
}

/// `sub_476330` @ 0x00476330: identity (dead stack-local inc).
pub fn r613ed_476330(a: u32) -> u32 {
    a
}

/// `sub_476350` @ 0x00476350: identity (dead stack-local inc).
pub fn r613ed_476350(a: u32) -> u32 {
    a
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn r613ed_code_bytes_hashes_and_calls_match_dump() {
        assert_eq!(R613ED_EAS.len(), 28);
        assert_eq!(R613ED_SIZES.len(), 28);
        assert_eq!(R613ED_CODE.len(), 28);
        assert_eq!(R613ED_CALLS.len(), 28);
        assert_eq!(R613ED_EAS[0], 0x0055_7370);
        assert_eq!(R613ED_SIZES[0], 22);
        assert_eq!(R613ED_EAS[27], 0x0047_6350);
        assert_eq!(R613ED_SIZES[27], 25);
        let mut calls = 0usize;
        for i in 0..28 {
            assert_eq!(
                R613ED_CODE[i].len(),
                R613ED_SIZES[i] as usize,
                "EA {:#x}",
                R613ED_EAS[i]
            );
            for &(off, target) in R613ED_CALLS[i] {
                assert_eq!(
                    r613ed_call_target(R613ED_CODE[i], R613ED_EAS[i], off as usize),
                    Some(target),
                    "EA {:#x} call +{}",
                    R613ED_EAS[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 9);
        assert_eq!(
            R613ED_CODE_SHA256[0],
            "94b8ee54a2958571bd8dfa64644fd4fc7842c3bc833e1dda721fe89609f5d804"
        );
        assert_eq!(R613ED_CODE_FNV64[0], 0x9E3CA81C0EB59ED8);
        assert_eq!(
            R613ED_CODE_SHA256[18],
            "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd"
        );
        assert_eq!(R613ED_CODE_FNV64[18], 0xA6088D6EC65EB098);
        // Duplicate bodies: 4BEB00 == 4BFAA0 and the seven 25-byte identity bodies.
        assert_eq!(R613ED_CODE[2], R613ED_CODE[3]);
        assert_eq!(R613ED_CODE_SHA256[2], R613ED_CODE_SHA256[3]);
        for i in [18usize, 20, 21, 24, 25, 26, 27] {
            assert_eq!(R613ED_CODE[i], R613ED_CODE[18], "identity body {i}");
            assert_eq!(
                R613ED_CODE_SHA256[i], R613ED_CODE_SHA256[18],
                "identity body {i}"
            );
            assert_eq!(
                R613ED_CODE_FNV64[i], R613ED_CODE_FNV64[18],
                "identity body {i}"
            );
        }
    }

    #[test]
    fn r613ed_557370_calls_56e540_with_global_object_and_callback() {
        assert_eq!(R613ED_OBJ_9EC374, [0u32; 7]);
        assert_eq!(R613ED_CALLBACK_557350_CODE[..4], [0x8B, 0x50, 0x08, 0x83]);
        let mut seen = (0u32, 0u32, 0u32);
        let ret = r613ed_557370(|eax, edx, ebx| {
            seen = (eax, edx, ebx);
            0x1234_5678
        });
        assert_eq!(seen, (0x009E_C374, 0x0055_7350, 0));
        assert_eq!(ret, 0x1234_5678);
        assert_eq!(R613ED_CALLS[0], &[(14, 0x0056_E540)]);
    }

    #[test]
    fn r613ed_4b2650_returns_argument_with_dead_local_add_0x118() {
        assert_eq!(r613ed_4b2650(0), 0);
        assert_eq!(r613ed_4b2650(0x1234_5678), 0x1234_5678);
        assert_eq!(r613ed_4b2650(u32::MAX), u32::MAX);
        assert!(R613ED_CALLS[1].is_empty());
        assert!(R613ED_CODE[1]
            .windows(4)
            .any(|w| w == [0x81, 0x45, 0xFC, 0x18]));
        assert!(R613ED_CODE[1]
            .windows(4)
            .any(|w| w == [0x18, 0x01, 0x00, 0x00]));
    }

    #[test]
    fn r613ed_4beb00_and_4bfaa0_return_zero() {
        assert_eq!(r613ed_4beb00(), 0);
        assert_eq!(r613ed_4bfaa0(), 0);
        assert_eq!(R613ED_CODE[2], R613ED_CODE[3]);
        assert!(R613ED_CALLS[2].is_empty() && R613ED_CALLS[3].is_empty());
        assert!(R613ED_CODE[2].windows(2).any(|w| w == [0x31, 0xD2]));
    }

    #[test]
    fn r613ed_5450c7_is_stack_frame_noop() {
        r613ed_5450c7();
        assert!(R613ED_CALLS[4].is_empty());
        assert_eq!(R613ED_CODE[4].len(), 23);
        assert_eq!(
            &R613ED_CODE[4][..7],
            &[0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x89]
        );
        assert_eq!(R613ED_CODE[4][22], 0xC3);
    }

    #[test]
    fn r613ed_three_times_ebx_thunks_forward_registers_to_callee() {
        macro_rules! check {
            ($f:ident, $idx:expr, $target:expr) => {{
                let mut seen = (0u32, 0u32, 0u32, 0u32);
                let ret = $f(
                    0x1111_2222,
                    0x3333_4444,
                    0x5555_6666,
                    |eax, edx, ecx, ebx| {
                        seen = (eax, edx, ecx, ebx);
                        0x7777_8888
                    },
                );
                assert_eq!(
                    seen,
                    (
                        0x1111_2222,
                        0x3333_4444,
                        0x1111_2222,
                        0x5555_6666u32.wrapping_mul(3)
                    )
                );
                assert_eq!(ret, 0x7777_8888);
                assert_eq!(R613ED_CALLS[$idx], &[(16, $target)]);
            }};
        }
        check!(r613ed_5519e0, 5, 0x0056_49F0);
        check!(r613ed_551a30, 6, 0x0056_AFAC);
        check!(r613ed_551a80, 7, 0x0056_4704);
        check!(r613ed_551ad0, 8, 0x0056_4868);
        check!(r613ed_56bad0, 10, 0x0054_8660);
        let ret = r613ed_5519e0(1, 2, 0x6000_0000, |_, _, _, ebx| {
            assert_eq!(ebx, 0x2000_0000);
            0
        });
        assert_eq!(ret, 0);
    }

    #[test]
    fn r613ed_551c40_copies_bytes_and_skips_ff_destination_slots() {
        let src = [b'A', 0xFF, b'B', b'C', 0xFF, 0xFF, b'D', b'E', b'F'];
        let mut dst = [0xAAu8; 9];
        assert_eq!(r613ed_551c40(&src, &mut dst, 9), 9);
        assert_eq!(dst, [b'A', 0xAA, b'B', b'C', 0xAA, 0xAA, b'D', b'E', b'F']);
        let mut dst2 = [0x11u8; 5];
        assert_eq!(r613ed_551c40(&src, &mut dst2, 3), 3);
        assert_eq!(dst2, [b'A', 0x11, b'B', 0x11, 0x11]);
        let mut dst3 = [0x77u8; 1];
        assert_eq!(r613ed_551c40(&[0xFF], &mut dst3, 1), 1);
        assert_eq!(dst3, [0x77]);
        assert!(R613ED_CODE[9].windows(3).any(|w| w == [0x80, 0xF9, 0xFF]));
        assert!(R613ED_CODE[9].windows(2).any(|w| w == [0x88, 0x0A]));
    }

    #[test]
    fn r613ed_5701b0_returns_true_iff_dword_at_c4_is_zero() {
        assert_eq!(r613ed_5701b0(0), 1);
        assert_eq!(r613ed_5701b0(1), 0);
        assert_eq!(r613ed_5701b0(u32::MAX), 0);
        assert_eq!(R613ED_DEREF_56E170_CODE, [0x8B, 0x00, 0xC3]);
        assert_eq!(R613ED_CALLS[11], &[(5, 0x0056_E170)]);
        assert!(R613ED_CODE[11]
            .windows(5)
            .any(|w| w == [0x05, 0xC4, 0x00, 0x00, 0x00]));
    }

    #[test]
    fn r613ed_4654b0_calls_cleanup_only_when_argument_nonzero() {
        let called = Cell::new(0u32);
        assert_eq!(
            r613ed_4654b0(0, || {
                called.set(called.get() + 1);
                0x55
            }),
            0
        );
        assert_eq!(called.get(), 0);
        assert_eq!(
            r613ed_4654b0(0x20, || {
                called.set(called.get() + 1);
                0x55
            }),
            0x55
        );
        assert_eq!(called.get(), 1);
        assert_eq!(R613ED_CALLS[12], &[(15, 0x0048_4B80)]);
        assert!(R613ED_CODE[12]
            .windows(4)
            .any(|w| w == [0x83, 0x7D, 0xFC, 0x00]));
    }

    #[test]
    fn r613ed_517a70_stores_and_returns_argument() {
        assert_eq!(R613ED_DWORD_853568, [0u32; 7]);
        let mut slot = 0xDEAD_BEEF;
        assert_eq!(r613ed_517a70(&mut slot, 0x1234_5678), 0x1234_5678);
        assert_eq!(slot, 0x1234_5678);
        assert!(R613ED_CODE[13]
            .windows(5)
            .any(|w| w == [0xA3, 0x68, 0x35, 0x85, 0x00]));
    }

    #[test]
    fn r613ed_553930_sets_5c4468_to_one_and_5c446c_to_zero() {
        assert_eq!(R613ED_DWORD_5C4468, [0u32; 7]);
        assert_eq!(
            R613ED_DWORD_5C446C,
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
        let (mut a, mut b) = (0xFFFF_FFFFu32, 0x1234_5678u32);
        r613ed_553930(&mut a, &mut b);
        assert_eq!((a, b), (1, 0));
        assert!(R613ED_CODE[14]
            .windows(6)
            .any(|w| w == [0x89, 0x0D, 0x68, 0x44, 0x5C, 0x00]));
        assert!(R613ED_CODE[14]
            .windows(6)
            .any(|w| w == [0x89, 0x15, 0x6C, 0x44, 0x5C, 0x00]));
    }

    #[test]
    fn r613ed_56c9d0_maps_ascii_32_to_127_through_dump_table() {
        assert_eq!(R613ED_WORD_5C6F8C.len(), 128);
        assert_eq!(R613ED_WORD_5C6F8C[32], 0x8140);
        assert_eq!(R613ED_WORD_5C6F8C[65], 0x8260);
        assert_eq!(R613ED_WORD_5C6F8C[97], 0x8281);
        assert_eq!(R613ED_WORD_5C6F8C[127], 0x81A6);
        let mut bytes = [0u8; 256];
        for (i, v) in R613ED_WORD_5C6F8C.iter().enumerate() {
            bytes[2 * i..2 * i + 2].copy_from_slice(&v.to_le_bytes());
        }
        assert_eq!(r613ed_fnv64(&bytes), 0xC48A_7F4A_9CE3_AEA2);
        for (x, want) in [
            (0, 0),
            (31, 31),
            (32, 0x8140),
            (65, 0x8260),
            (97, 0x8281),
            (127, 0x81A6),
            (128, 128),
            (-1, -1),
            (i32::MIN, i32::MIN),
        ] {
            assert_eq!(r613ed_56c9d0(x, &R613ED_WORD_5C6F8C), want, "x={x}");
        }
    }

    #[test]
    fn r613ed_56fec0_returns_true_iff_wsacleanup_returns_zero() {
        assert_eq!(
            R613ED_IAT_58F73C,
            [
                0x7611_6400,
                0x7611_6400,
                0x7611_6400,
                0x7611_6400,
                0x7611_6400,
                0x7795_6400,
                0x7795_6400
            ]
        );
        assert_eq!(
            R613ED_THUNK_58E8E4_CODE,
            [0xFF, 0x25, 0x3C, 0xF7, 0x58, 0x00]
        );
        assert_eq!(r613ed_56fec0(|| 0), 1);
        assert_eq!(r613ed_56fec0(|| 1), 0);
        assert_eq!(r613ed_56fec0(|| -1), 0);
        assert_eq!(R613ED_CALLS[16], &[(2, 0x0058_E8E4)]);
    }

    #[test]
    fn r613ed_572230_calls_virtual_slot_with_eax_ecx_edx_ebx() {
        let mut seen = (0u32, 0u32, 0u32, 0u32, 0u32);
        let ret = r613ed_572230(
            0xABCD_EF01,
            0x2233_4455,
            0x6677_8899,
            |eax, ecx, edx, ebx, stack| {
                seen = (eax, ecx, edx, ebx, stack);
                0x99
            },
        );
        assert_eq!(seen, (0xABCD_EF01, 0x2233_4455, 0, 0x3C, 0x6677_8899));
        assert_eq!(ret, 0x99);
        let c = R613ED_CODE[17];
        assert!(c.windows(3).any(|w| w == [0x8B, 0x70, 0x0C]));
        assert!(c.windows(3).any(|w| w == [0x8B, 0x40, 0x10]));
        assert!(c.windows(5).any(|w| w == [0xBB, 0x3C, 0x00, 0x00, 0x00]));
        assert!(c.windows(2).any(|w| w == [0x31, 0xD2]));
        assert!(c.windows(3).any(|w| w == [0xFF, 0x56, 0x50]));
    }

    #[test]
    fn r613ed_setters_write_dump_vtable_pointers_and_return_zero() {
        assert_eq!(R613ED_DWORD_5B2708, [0x006C_0D54; 7]);
        assert_eq!(R613ED_DWORD_5B2C4C, [0x006C_9C9C; 7]);
        assert_eq!(
            R613ED_DWORD_5B2D2C,
            [
                0x0068_ECB4,
                0x0068_ECB4,
                0x0068_ECB4,
                0x0068_ECB4,
                0x0068_ECB4,
                0x006A_EFDC,
                0x0068_ECB4
            ]
        );
        let mut slot = 0xFFFF_FFFF;
        assert_eq!(r613ed_465180(&mut slot), 0);
        assert_eq!(slot, 0x005B_2708);
        assert_eq!(r613ed_46fd30(&mut slot), 0);
        assert_eq!(slot, 0x005B_2C4C);
        assert_eq!(r613ed_4702b0(&mut slot), 0);
        assert_eq!(slot, 0x005B_2D2C);
        assert!(R613ED_CODE[19]
            .windows(6)
            .any(|w| w == [0xC7, 0x40, 0x2C, 0x08, 0x27, 0x5B]));
        assert!(R613ED_CODE[22]
            .windows(6)
            .any(|w| w == [0xC7, 0x40, 0x2C, 0x4C, 0x2C, 0x5B]));
        assert!(R613ED_CODE[23]
            .windows(6)
            .any(|w| w == [0xC7, 0x40, 0x2C, 0x2C, 0x2D, 0x5B]));
    }

    #[test]
    fn r613ed_identity_family_returns_argument_unchanged() {
        let fns: [fn(u32) -> u32; 7] = [
            r613ed_4217a0,
            r613ed_46fa60,
            r613ed_46fa80,
            r613ed_4762f0,
            r613ed_476310,
            r613ed_476330,
            r613ed_476350,
        ];
        for (i, f) in fns.iter().enumerate() {
            for v in [0u32, 1, 0x1234_5678, u32::MAX] {
                assert_eq!(f(v), v, "fn {i} v {v:#x}");
            }
        }
        for i in [18usize, 20, 21, 24, 25, 26, 27] {
            assert!(R613ED_CALLS[i].is_empty());
            assert_eq!(R613ED_CODE[i].len(), 25);
            assert!(R613ED_CODE[i].windows(2).any(|w| w == [0xFF, 0x45]));
            assert_eq!(R613ED_CODE[i], R613ED_CODE[18]);
        }
    }
}
