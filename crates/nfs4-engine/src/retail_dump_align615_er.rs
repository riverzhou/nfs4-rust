//! Round 615 Batch ER -- dump-numeric alignment of the last 22 tiny T0
//! functions (63/64 B).
//!
//! Evidence: code bytes, direct `call rel32` targets, immediates and data
//! globals come from the seven sparse read-only dumps (`pairfinal`,
//! `gstatecheck`, `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`,
//! `pause`) read through `tools/research/dump_align_kit.py` (ranges sidecars;
//! never indexed by VA).  All 22 bodies are byte-identical in 7/7 dumps
//! (`kit.code_pin(ea,size)`).  No image or perceptual metric is used.
//!
//! The bodies are small orchestrators around the direct calls / globals shown
//! below; external callees are injected as closures so the dump-derived
//! register and stack argument contracts are asserted without executing any
//! game data.  Where Hex-Rays loses a register or constant the dumped
//! instruction bytes are the authority (e.g. sub_487690 copies from 0x7C3D60
//! to 0x7274F4, not from 0x728AFC; sub_486BE0 calls sub_548660 with the
//! constant this 0x7274C4, not the incoming EAX).
//!
//! | # | EA | size | dumped shape |
//! |---|---|---|---|
//! | 1 | 0x00442920 | 63 | [72B848]=[7C4B94]; [72B84C]=([7C4D04]>=5 ? [7C4D04]-5 : [7C4B94]); return 0 |
//! | 2 | 0x00465CF0 | 63 | word[a1+0x26]=50, +0x28=0, +0x2a=1, +0x2c=1; return 0 |
//! | 3 | 0x00486EF0 | 63 | sub_486E90(a1); u32[7C470C]*f32[5963F8] -> sub_4BC770(a1, f32, 0) |
//! | 4 | 0x00486F30 | 63 | sub_486E90(a1); u32[7C4708]*f32[5963FC] -> sub_4BC770(a1, f32, 0) |
//! | 5 | 0x00486F70 | 63 | sub_486E90(a1); u32[7C4710]*f32[596400] -> sub_4BC770(a1, f32, 0) |
//! | 6 | 0x00486FB0 | 63 | sub_486E90(a1); u32[7C4714]*f32[596404] -> sub_4BC770(a1, f32, 0) |
//! | 7 | 0x00486FF0 | 63 | sub_486E90(a1); u32[7C4718]*f32[596408] -> sub_4BC770(a1, f32, 0) |
//! | 8 | 0x00487690 | 63 | rep movsd 19 dwords 0x728AB8 -> 0x7C3D1C; [7274F4]=[7C3D60]; return 3 |
//! | 9 | 0x0048B510 | 63 | n=sub_487C70([5B7B2C]); if n>1 sub_4894F0([5B7B2C],1); return 0 |
//! | 10 | 0x0055FF60 | 63 | sub_55FE60; sub_55C850(0,0x100,buf); r=sub_55FE80(buf,0); [5C4754]=r; r?1:ECX |
//! | 11 | 0x005605D0 | 63 | loop count: load dword[edx-1], store word[edx]=d>>8, byte[edx+2]=d>>24; return d>>24 |
//! | 12 | 0x00584FF8 | 63 | init 32-byte a2 (ECX->+0x14, +0x10=1); *a5=0x584E10; *a6=0; return 0x54 |
//! | 13 | 0x00486BE0 | 64 | sub_548660(0x7274C4,0x7C4708,0x14); [7C3ECC]=[7274D8]; return 1 |
//! | 14 | 0x00487B20 | 64 | v=f32(sub_4BC7E0(a1)+0.75); if v!=f32[7C3D60]: [7C3D60]=[7274F4]=v |
//! | 15 | 0x004A1380 | 64 | [7C4BEC]=0; [7C3CE4]!=1 ? sub_4A0E30(eax=0,ecx) : sub_421440(); return 0 |
//! | 16 | 0x004B25C0 | 64 | [741A40]?6 : [741A4C]?5 : -3 |
//! | 17 | 0x00551220 | 64 | vtable[0](a1,&5C96E0,&local); local[0]? vtable[0x94](o,0), vtable[8](o) : ret |
//! | 18 | 0x00551260 | 64 | same as 0x551220 with vtable slot +0x98 instead of +0x94 |
//! | 19 | 0x0057B680 | 64 | cdecl a1..a4: *a1=0,a1[3]=0; *a2..a4=0x57B6C0/6D5/71B; a1[4..6]=a2..a4; return 0 |
//! | 20 | 0x0057B7D0 | 64 | cdecl a1..a4: *a1=0,a1[4]=0; *a2..a4=0x57B810/825/86B; a1[5..7]=a2..a4; return 0 |
//! | 21 | 0x00587B34 | 64 | EAX=a1,EDX,ECX,EBX,stack a5,a6,a7: fields 0..6, *a6=0x587A54,*a7=0x587A50; return 28 |
//! | 22 | 0x00587C10 | 64 | EAX=a1,EDX,ECX,EBX,stack a5,a6,a7: fields 0..7, *a7=0x587B80; return 32 |
//!
//! Callers are zero for all 22 (indirect references / dead code); alignment is
//! still recorded against the same dumped-code and dumped-global standard.

#![allow(dead_code)]

/// Dump order used by every `R615ER_*` per-dump array.
pub const R615ER_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

/// Entry EA, body size, SHA-256 and FNV-1a of the dumped code bytes (identical 7/7).
pub const R615ER_EAS: [u32; 22] = [
    0x00442920, 0x00465CF0, 0x00486EF0, 0x00486F30, 0x00486F70, 0x00486FB0, 0x00486FF0, 0x00487690,
    0x0048B510, 0x0055FF60, 0x005605D0, 0x00584FF8, 0x00486BE0, 0x00487B20, 0x004A1380, 0x004B25C0,
    0x00551220, 0x00551260, 0x0057B680, 0x0057B7D0, 0x00587B34, 0x00587C10,
];
pub const R615ER_SIZES: [u16; 22] = [
    63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64,
];
pub const R615ER_CODE_SHA256: [&str; 22] = [
    "b0947f7b3bd206b56efa9f5888f28e7c9be1c3d531a541429a681b15201c1384",
    "932ed8fae396d8975d1af05e3b8ad4d485455bf9fabc2b42ab7051833d4d6718",
    "16787df6fd167c4421674ccc334a40114a74f5f8360c419d7e495a1b55985de1",
    "80203eb1ab3835c1664174f9d49029ec102ec4c3d89b65ffb55de8ac19a013ed",
    "687dbd42213019273c7d8332689e006146399e2b56fd7d9b88d62fe37c5c016f",
    "2d004f765b85b5fcefd51f5f079ab19aa231b2197c1f026c4b9f6d3963c1ced7",
    "1d60dcb2e94847619ad20b1a1575819bd258b436eb820168b610d231834f6125",
    "60d0755ba42bef0ecc91c1339506d7ece3f7a9daff93241c3ec00a818ab10f4b",
    "f9e24779e59d0a4c01e1501a6c8c8ff91747aa346ac84c2039b23fd75690503f",
    "89b90ff816eab7ff51aee28826865b21612d1b6306ea8ab6300a940149b8a4a0",
    "80ee0437ee2ffad85198af1b2d412ce532c0d8dbdd84fc8a0017a7efcf915bb3",
    "b55b57809109aaa5c3494d384b2209cd492442cf5fdc0b26747f9f5b9b961902",
    "cefc34d06c53a7e46a96ec0d390a1ed83156acbccd58a3d6aa7dc6a3c527f8fa",
    "e6f27b07771365897ab02650a20d4f9d96ff36c563b0c532a39d327e16128f22",
    "ef2d02371d3ab5ccd1cc8fb57efb8c38dd9a3e5960fb65d4c0481146fc24d1f0",
    "cb6d67e2f7a341f28c94a372f1e2010235105b4393bcf7c8209a339dc72d74b9",
    "7e09ebd1960d6e84469e00ef8ad5a13c86acad5c3fe7d67ad393f94cae383ae8",
    "8fbd00b0df091298bca1d622736f186964c7a88f165de01d3c400d47220b3e98",
    "d3f9ecf7a057045b9fd318c26fe8a3f62f69355c7766d61a666ef970ae4c3174",
    "232cfdffaa1cf63d8bf2287e21366fd877e6b1e514616b0725a15b30f10a7534",
    "fd5898c8cf3d53119b7285c621d3d90cfd94b661da29d561f785208cdf1c57a1",
    "763b0cc387471fc5fa213d07cf952f35f6aa5cea59da8f04ad590ccc596989e8",
];
pub const R615ER_CODE_FNV64: [u64; 22] = [
    0x01B6963CCEB1A09B,
    0x6603AB750BA3BC8D,
    0x5C1E23995B1EBE2F,
    0x56B150389C87C2EF,
    0x6922BCD35868D72B,
    0xC348A5A7DDDCCE96,
    0x29788108C23EA276,
    0xCD803021B2AA99CA,
    0xABB621BCCE6B9B40,
    0x3F3FD94CFA7BFBD1,
    0x70A197DA9824F85F,
    0x26EAC9C6F1CDF302,
    0x20D4C8D356F42B3C,
    0x856F7337793DEA1C,
    0x15F7C9D85CBDC635,
    0x942F1ED8EB71D4D4,
    0x9A3EE60576A13375,
    0x145FB6C990471B81,
    0x40D83AF25D03F54D,
    0xC454933CB6F2CB0E,
    0x0657B5C644F4431A,
    0xB803154EF3C3B4BB,
];
pub const R615ER_CODE: [&[u8]; 22] = [
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xA1, 0x94, 0x4B, 0x7C, 0x00,
        0x8B, 0x15, 0x04, 0x4D, 0x7C, 0x00, 0xA3, 0x48, 0xB8, 0x72, 0x00, 0x83, 0xFA, 0x05, 0x7D,
        0x04, 0x89, 0xC2, 0xEB, 0x03, 0x83, 0xEA, 0x05, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B,
        0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x31, 0xC0, 0x89, 0x15, 0x4C, 0xB8, 0x72, 0x00, 0x89, 0xEC,
        0x5D, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x66, 0xC7, 0x40,
        0x26, 0x32, 0x00, 0x8B, 0x45, 0xF8, 0x66, 0xC7, 0x40, 0x28, 0x00, 0x00, 0x8B, 0x45, 0xF8,
        0x66, 0xC7, 0x40, 0x2A, 0x01, 0x00, 0x8B, 0x45, 0xF8, 0x66, 0xC7, 0x40, 0x2C, 0x01, 0x00,
        0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x31, 0xC0, 0x89,
        0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xE8, 0x8E,
        0xFF, 0xFF, 0xFF, 0x31, 0xD2, 0xA1, 0x0C, 0x47, 0x7C, 0x00, 0x89, 0x55, 0xF8, 0x89, 0x45,
        0xF4, 0x6A, 0x00, 0xDF, 0x6D, 0xF4, 0xD8, 0x0D, 0xF8, 0x63, 0x59, 0x00, 0x83, 0xEC, 0x04,
        0xD9, 0x1C, 0x24, 0x8B, 0x45, 0xFC, 0xE8, 0x48, 0x58, 0x03, 0x00, 0x31, 0xC0, 0x89, 0xEC,
        0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xE8, 0x4E,
        0xFF, 0xFF, 0xFF, 0x31, 0xD2, 0xA1, 0x08, 0x47, 0x7C, 0x00, 0x89, 0x55, 0xF8, 0x89, 0x45,
        0xF4, 0x6A, 0x00, 0xDF, 0x6D, 0xF4, 0xD8, 0x0D, 0xFC, 0x63, 0x59, 0x00, 0x83, 0xEC, 0x04,
        0xD9, 0x1C, 0x24, 0x8B, 0x45, 0xFC, 0xE8, 0x08, 0x58, 0x03, 0x00, 0x31, 0xC0, 0x89, 0xEC,
        0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xE8, 0x0E,
        0xFF, 0xFF, 0xFF, 0x31, 0xD2, 0xA1, 0x10, 0x47, 0x7C, 0x00, 0x89, 0x55, 0xF8, 0x89, 0x45,
        0xF4, 0x6A, 0x00, 0xDF, 0x6D, 0xF4, 0xD8, 0x0D, 0x00, 0x64, 0x59, 0x00, 0x83, 0xEC, 0x04,
        0xD9, 0x1C, 0x24, 0x8B, 0x45, 0xFC, 0xE8, 0xC8, 0x57, 0x03, 0x00, 0x31, 0xC0, 0x89, 0xEC,
        0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xE8, 0xCE,
        0xFE, 0xFF, 0xFF, 0x31, 0xD2, 0xA1, 0x14, 0x47, 0x7C, 0x00, 0x89, 0x55, 0xF8, 0x89, 0x45,
        0xF4, 0x6A, 0x00, 0xDF, 0x6D, 0xF4, 0xD8, 0x0D, 0x04, 0x64, 0x59, 0x00, 0x83, 0xEC, 0x04,
        0xD9, 0x1C, 0x24, 0x8B, 0x45, 0xFC, 0xE8, 0x88, 0x57, 0x03, 0x00, 0x31, 0xC0, 0x89, 0xEC,
        0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xE8, 0x8E,
        0xFE, 0xFF, 0xFF, 0x31, 0xD2, 0xA1, 0x18, 0x47, 0x7C, 0x00, 0x89, 0x55, 0xF8, 0x89, 0x45,
        0xF4, 0x6A, 0x00, 0xDF, 0x6D, 0xF4, 0xD8, 0x0D, 0x08, 0x64, 0x59, 0x00, 0x83, 0xEC, 0x04,
        0xD9, 0x1C, 0x24, 0x8B, 0x45, 0xFC, 0xE8, 0x48, 0x57, 0x03, 0x00, 0x31, 0xC0, 0x89, 0xEC,
        0x5D, 0x5A, 0xC3,
    ],
    &[
        0x51, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xFC, 0xB9, 0x13, 0x00,
        0x00, 0x00, 0xBF, 0x1C, 0x3D, 0x7C, 0x00, 0xBE, 0xB8, 0x8A, 0x72, 0x00, 0xF3, 0xA5, 0xA1,
        0x60, 0x3D, 0x7C, 0x00, 0xA3, 0xF4, 0x74, 0x72, 0x00, 0x8B, 0x45, 0xFC, 0x89, 0x45, 0xF8,
        0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0xB8, 0x03, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5F,
        0x5E, 0x59, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0xA1, 0x2C, 0x7B, 0x5B, 0x00,
        0xE8, 0x4C, 0xC7, 0xFF, 0xFF, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x01, 0x7E, 0x0F, 0xBA,
        0x01, 0x00, 0x00, 0x00, 0xA1, 0x2C, 0x7B, 0x5B, 0x00, 0xE8, 0xB4, 0xDF, 0xFF, 0xFF, 0x8B,
        0x45, 0xF4, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x31, 0xC0, 0x89, 0xEC,
        0x5D, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x81, 0xEC, 0x00, 0x04, 0x00, 0x00, 0xE8, 0xF2, 0xFE, 0xFF, 0xFF, 0x89,
        0xE3, 0xBA, 0x00, 0x01, 0x00, 0x00, 0x31, 0xC0, 0xE8, 0xD4, 0xC8, 0xFF, 0xFF, 0x89, 0xE0,
        0x31, 0xC9, 0xE8, 0xFB, 0xFE, 0xFF, 0xFF, 0xA3, 0x54, 0x47, 0x5C, 0x00, 0x85, 0xC0, 0x74,
        0x05, 0xB9, 0x01, 0x00, 0x00, 0x00, 0x89, 0xC8, 0x81, 0xC4, 0x00, 0x04, 0x00, 0x00, 0x5A,
        0x59, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x56, 0xBE, 0x03, 0x00, 0x00, 0x00, 0x89, 0xF1, 0x89, 0xD0, 0x8B, 0x44, 0x01, 0xFC,
        0xF7, 0xD9, 0x8D, 0x0C, 0xCD, 0x20, 0x00, 0x00, 0x00, 0xD3, 0xE8, 0x89, 0xF1, 0x66, 0x89,
        0x02, 0x89, 0xD0, 0x8B, 0x44, 0x01, 0xFC, 0xF7, 0xD9, 0x8D, 0x0C, 0xCD, 0x20, 0x00, 0x00,
        0x00, 0xD3, 0xE8, 0x83, 0xC2, 0x03, 0xC1, 0xE8, 0x10, 0x88, 0x42, 0xFF, 0x4B, 0x75, 0xCB,
        0x5E, 0x59, 0xC3,
    ],
    &[
        0xC7, 0x42, 0x10, 0x01, 0x00, 0x00, 0x00, 0xC7, 0x42, 0x18, 0x00, 0x00, 0x00, 0x00, 0x66,
        0xC7, 0x42, 0x1C, 0x00, 0x00, 0x66, 0xC7, 0x42, 0x06, 0x00, 0x00, 0x66, 0xC7, 0x42, 0x04,
        0x00, 0x00, 0x89, 0x4A, 0x14, 0x8B, 0x54, 0x24, 0x0C, 0xC7, 0x02, 0x10, 0x4E, 0x58, 0x00,
        0x8B, 0x54, 0x24, 0x10, 0xB8, 0x54, 0x00, 0x00, 0x00, 0xC7, 0x02, 0x00, 0x00, 0x00, 0x00,
        0xC2, 0x10, 0x00,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xBB, 0x14, 0x00, 0x00,
        0x00, 0xBA, 0x08, 0x47, 0x7C, 0x00, 0xB8, 0xC4, 0x74, 0x72, 0x00, 0xE8, 0x61, 0x1A, 0x0C,
        0x00, 0xA1, 0xD8, 0x74, 0x72, 0x00, 0xA3, 0xCC, 0x3E, 0x7C, 0x00, 0x8B, 0x45, 0xF8, 0x89,
        0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC,
        0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x31, 0xD2,
        0xE8, 0xAC, 0x4C, 0x03, 0x00, 0xDC, 0x05, 0xFA, 0x64, 0x59, 0x00, 0xD9, 0x5D, 0xFC, 0xD9,
        0x45, 0xFC, 0xD8, 0x1D, 0x60, 0x3D, 0x7C, 0x00, 0xDF, 0xE0, 0x9E, 0x74, 0x10, 0x8B, 0x45,
        0xFC, 0xA3, 0x60, 0x3D, 0x7C, 0x00, 0x8B, 0x45, 0xFC, 0xA3, 0xF4, 0x74, 0x72, 0x00, 0x89,
        0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x31, 0xD2, 0x89, 0x15,
        0xEC, 0x4B, 0x7C, 0x00, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45,
        0xFC, 0x8B, 0x1D, 0xE4, 0x3C, 0x7C, 0x00, 0x83, 0xFB, 0x01, 0x75, 0x09, 0xE8, 0x91, 0x00,
        0xF8, 0xFF, 0x31, 0xC0, 0xEB, 0x07, 0x31, 0xC0, 0xE8, 0x76, 0xFA, 0xFF, 0xFF, 0x89, 0xEC,
        0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x83, 0x3D, 0x40, 0x1A, 0x74, 0x00,
        0x00, 0x74, 0x09, 0xB8, 0x06, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3, 0x83, 0x3D, 0x4C,
        0x1A, 0x74, 0x00, 0x00, 0x74, 0x09, 0xB8, 0x05, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
        0x8B, 0x45, 0xFC, 0x81, 0x45, 0xFC, 0x18, 0x01, 0x00, 0x00, 0xB8, 0xFD, 0xFF, 0xFF, 0xFF,
        0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x51, 0x52, 0x83, 0xEC, 0x04, 0x89, 0xE2, 0x52, 0x68, 0xE0, 0x96, 0x5C, 0x00, 0x8B, 0x08,
        0x50, 0xFF, 0x11, 0x8B, 0x14, 0x24, 0x85, 0xD2, 0x75, 0x06, 0x83, 0xC4, 0x04, 0x5A, 0x59,
        0xC3, 0x53, 0x6A, 0x00, 0x8B, 0x02, 0x52, 0xFF, 0x90, 0x94, 0x00, 0x00, 0x00, 0x8B, 0x5C,
        0x24, 0x04, 0x8B, 0x44, 0x24, 0x04, 0x53, 0x8B, 0x00, 0xFF, 0x50, 0x08, 0x5B, 0x83, 0xC4,
        0x04, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x51, 0x52, 0x83, 0xEC, 0x04, 0x89, 0xE2, 0x52, 0x68, 0xE0, 0x96, 0x5C, 0x00, 0x8B, 0x08,
        0x50, 0xFF, 0x11, 0x8B, 0x14, 0x24, 0x85, 0xD2, 0x75, 0x06, 0x83, 0xC4, 0x04, 0x5A, 0x59,
        0xC3, 0x53, 0x6A, 0x00, 0x8B, 0x02, 0x52, 0xFF, 0x90, 0x98, 0x00, 0x00, 0x00, 0x8B, 0x5C,
        0x24, 0x04, 0x8B, 0x44, 0x24, 0x04, 0x53, 0x8B, 0x00, 0xFF, 0x50, 0x08, 0x5B, 0x83, 0xC4,
        0x04, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x55, 0x8B, 0xEC, 0x56, 0x8B, 0x75, 0x08, 0xC7, 0x06, 0x00, 0x00, 0x00, 0x00, 0xC7, 0x46,
        0x0C, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0x0C, 0xC7, 0x00, 0xC0, 0xB6, 0x57, 0x00, 0x89,
        0x46, 0x10, 0x8B, 0x45, 0x10, 0xC7, 0x00, 0xD5, 0xB6, 0x57, 0x00, 0x89, 0x46, 0x14, 0x8B,
        0x45, 0x14, 0xC7, 0x00, 0x1B, 0xB7, 0x57, 0x00, 0x89, 0x46, 0x18, 0x5E, 0xB8, 0x00, 0x00,
        0x00, 0x00, 0xC9, 0xC3,
    ],
    &[
        0x55, 0x8B, 0xEC, 0x56, 0x8B, 0x75, 0x08, 0xC7, 0x06, 0x00, 0x00, 0x00, 0x00, 0xC7, 0x46,
        0x10, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0x0C, 0xC7, 0x00, 0x10, 0xB8, 0x57, 0x00, 0x89,
        0x46, 0x14, 0x8B, 0x45, 0x10, 0xC7, 0x00, 0x25, 0xB8, 0x57, 0x00, 0x89, 0x46, 0x18, 0x8B,
        0x45, 0x14, 0xC7, 0x00, 0x6B, 0xB8, 0x57, 0x00, 0x89, 0x46, 0x1C, 0x5E, 0xB8, 0x00, 0x00,
        0x00, 0x00, 0xC9, 0xC3,
    ],
    &[
        0x56, 0x8B, 0x74, 0x24, 0x08, 0xC7, 0x40, 0x04, 0x00, 0x00, 0x00, 0x00, 0x89, 0x10, 0x89,
        0x58, 0x08, 0x8D, 0x14, 0x31, 0x89, 0x50, 0x0C, 0x89, 0x48, 0x14, 0x8D, 0x56, 0x02, 0x89,
        0x50, 0x10, 0x89, 0x70, 0x18, 0x8B, 0x44, 0x24, 0x0C, 0xC7, 0x00, 0x54, 0x7A, 0x58, 0x00,
        0x8B, 0x44, 0x24, 0x10, 0xC7, 0x00, 0x50, 0x7A, 0x58, 0x00, 0xB8, 0x1C, 0x00, 0x00, 0x00,
        0x5E, 0xC2, 0x0C, 0x00,
    ],
    &[
        0x56, 0x8B, 0x74, 0x24, 0x0C, 0xC7, 0x40, 0x04, 0x00, 0x00, 0x00, 0x00, 0x89, 0x10, 0x89,
        0x58, 0x08, 0x8B, 0x54, 0x24, 0x08, 0x89, 0x48, 0x0C, 0x01, 0xF2, 0x89, 0x50, 0x10, 0x8D,
        0x56, 0x02, 0x89, 0x50, 0x14, 0x89, 0x70, 0x1C, 0x8B, 0x54, 0x24, 0x08, 0x89, 0x50, 0x18,
        0x8B, 0x44, 0x24, 0x10, 0xC7, 0x00, 0x80, 0x7B, 0x58, 0x00, 0xB8, 0x20, 0x00, 0x00, 0x00,
        0x5E, 0xC2, 0x0C, 0x00,
    ],
];
pub const R615ER_DIRECT_CALLS: [&[(u8, u32)]; 22] = [
    &[],
    &[],
    &[(13, 0x00486E90), (51, 0x004BC770)],
    &[(13, 0x00486E90), (51, 0x004BC770)],
    &[(13, 0x00486E90), (51, 0x004BC770)],
    &[(13, 0x00486E90), (51, 0x004BC770)],
    &[(13, 0x00486E90), (51, 0x004BC770)],
    &[],
    &[(15, 0x00487C70), (39, 0x004894F0)],
    &[(9, 0x0055FE60), (23, 0x0055C850), (32, 0x0055FE80)],
    &[],
    &[],
    &[(26, 0x00548660)],
    &[(15, 0x004BC7E0)],
    &[(42, 0x00421440), (53, 0x004A0E30)],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
];

// ---------------------------------------------------------------------------
// Dump-observed constants, globals and helper addresses (7 values in
// R615ER_DUMPS order: pairfinal, gstatecheck, gstatecheck2, inputlive,
// inputlive2, dialog, pause).
// ---------------------------------------------------------------------------

/// f32 at 0x005963F8: bits 0x3C23D70A = 0.01f in 7/7 dumps.
pub const R615ER_F32_5963F8_BITS: [u32; 7] = [0x3C23_D70A; 7];
/// f32 at 0x005963FC: bits 0x3C23D70A = 0.01f in 7/7 dumps.
pub const R615ER_F32_5963FC_BITS: [u32; 7] = [0x3C23_D70A; 7];
/// f32 at 0x00596400: bits 0x3C23D70A = 0.01f in 7/7 dumps.
pub const R615ER_F32_596400_BITS: [u32; 7] = [0x3C23_D70A; 7];
/// f32 at 0x00596404: bits 0x3C23D70A = 0.01f in 7/7 dumps.
pub const R615ER_F32_596404_BITS: [u32; 7] = [0x3C23_D70A; 7];
/// f32 at 0x00596408: bits 0x3C23D70A = 0.01f in 7/7 dumps.
pub const R615ER_F32_596408_BITS: [u32; 7] = [0x3C23_D70A; 7];

/// dword_7C4708: 100 in 7/7 dumps (scaled by 0.01 in sub_486F30).
pub const R615ER_U32_7C4708: [u32; 7] = [100; 7];
/// dword_7C470C: 100 in 7/7 dumps (scaled by 0.01 in sub_486EF0).
pub const R615ER_U32_7C470C: [u32; 7] = [100; 7];
/// dword_7C4710: 50 in 7/7 dumps (scaled by 0.01 in sub_486F70).
pub const R615ER_U32_7C4710: [u32; 7] = [50; 7];
/// dword_7C4714: 0 in 7/7 dumps (scaled by 0.01 in sub_486FB0).
pub const R615ER_U32_7C4714: [u32; 7] = [0; 7];
/// dword_7C4718: 100 in 7/7 dumps (scaled by 0.01 in sub_486FF0).
pub const R615ER_U32_7C4718: [u32; 7] = [100; 7];

/// dword_7C4B94: 0 in 7/7 dumps (copied to 0x72B848 by sub_442920).
pub const R615ER_U32_7C4B94: [u32; 7] = [0; 7];
/// dword_7C4D04: 2 in 7/7 dumps (< 5, so sub_442920 takes the 7C4B94 arm).
pub const R615ER_U32_7C4D04: [u32; 7] = [2; 7];
/// dword_72B848: 0 in 7/7 dumps.
pub const R615ER_U32_72B848: [u32; 7] = [0; 7];
/// dword_72B84C: 0 in 7/7 dumps.
pub const R615ER_U32_72B84C: [u32; 7] = [0; 7];

/// f64 at 0x005964FA: bits 0x3FE8000000000000 = 0.75 in 7/7 dumps.
pub const R615ER_F64_5964FA_BITS: [u64; 7] = [0x3FE8_0000_0000_0000; 7];
/// f32 at 0x007C3D60: bits 0x3F7B9DCF = 0.9828767f in 7/7 dumps.
pub const R615ER_F32_7C3D60_BITS: [u32; 7] = [0x3F7B_9DCF; 7];
/// dword_7274F4: 0 in 7/7 dumps (sub_487B20 only writes it on change).
pub const R615ER_U32_7274F4: [u32; 7] = [0; 7];

/// 76 bytes at 0x00728AB8 (source of the rep movsd in sub_487690): all zero 7/7.
pub const R615ER_SRC_728AB8_19: [[u32; 19]; 7] = [[0; 19]; 7];
/// 76 bytes at 0x007C3D1C (destination of sub_487690): 7/7 identical; the
/// dword at +0x44 (index 17) equals the f32 at 0x007C3D60 (0x3F7B9DCF).
pub const R615ER_DST_7C3D1C_19: [[u32; 19]; 7] = [
    [
        8,
        17,
        3840,
        32,
        0,
        1,
        1,
        1,
        0,
        0,
        0,
        1,
        0,
        0,
        1,
        1,
        1,
        0x3F7B_9DCF,
        1,
    ],
    [
        8,
        17,
        3840,
        32,
        0,
        1,
        1,
        1,
        0,
        0,
        0,
        1,
        0,
        0,
        1,
        1,
        1,
        0x3F7B_9DCF,
        1,
    ],
    [
        8,
        17,
        3840,
        32,
        0,
        1,
        1,
        1,
        0,
        0,
        0,
        1,
        0,
        0,
        1,
        1,
        1,
        0x3F7B_9DCF,
        1,
    ],
    [
        8,
        17,
        3840,
        32,
        0,
        1,
        1,
        1,
        0,
        0,
        0,
        1,
        0,
        0,
        1,
        1,
        1,
        0x3F7B_9DCF,
        1,
    ],
    [
        8,
        17,
        3840,
        32,
        0,
        1,
        1,
        1,
        0,
        0,
        0,
        1,
        0,
        0,
        1,
        1,
        1,
        0x3F7B_9DCF,
        1,
    ],
    [
        8,
        17,
        3840,
        32,
        0,
        1,
        1,
        1,
        0,
        0,
        0,
        1,
        0,
        0,
        1,
        1,
        1,
        0x3F7B_9DCF,
        1,
    ],
    [
        8,
        17,
        3840,
        32,
        0,
        1,
        1,
        1,
        0,
        0,
        0,
        1,
        0,
        0,
        1,
        1,
        1,
        0x3F7B_9DCF,
        1,
    ],
];

/// dword_5B7B2C: 0 in 7/7 dumps (passed to sub_487C70 / sub_4894F0).
pub const R615ER_U32_5B7B2C: [u32; 7] = [0; 7];
/// dword_5C4754: 0 in 7/7 dumps (result slot of sub_55FF60).
pub const R615ER_U32_5C4754: [u32; 7] = [0; 7];
/// dword_7274D8: 0 in 7/7 dumps (copied to 0x7C3ECC by sub_486BE0).
pub const R615ER_U32_7274D8: [u32; 7] = [0; 7];
/// dword_7C3ECC: 75 in 7/7 dumps (state before sub_486BE0 runs).
pub const R615ER_U32_7C3ECC: [u32; 7] = [75; 7];
/// dword_7C3CE4: 0 in 7/7 dumps (sub_4A1380 takes the non-1 branch).
pub const R615ER_U32_7C3CE4: [u32; 7] = [0; 7];
/// dword_7C4BEC: 0 in 7/7 dumps (cleared by sub_4A1380).
pub const R615ER_U32_7C4BEC: [u32; 7] = [0; 7];
/// dword_741A40: 0 in 7/7 dumps (sub_4B25C0 then tests 0x741A4C).
pub const R615ER_U32_741A40: [u32; 7] = [0; 7];
/// dword_741A4C: 0 in 7/7 dumps (sub_4B25C0 returns -3 with dumped state).
pub const R615ER_U32_741A4C: [u32; 7] = [0; 7];

/// First 16 bytes at 0x005C96E0 (interface pointer passed by 551220/551260):
/// 7/7 identical.
pub const R615ER_BYTES_5C96E0_16: [[u8; 16]; 7] = [
    [
        0x85, 0x58, 0x80, 0x57, 0xEC, 0x6E, 0xCF, 0x11, 0x94, 0x41, 0xA8, 0x23, 0x03, 0xC1, 0x0E,
        0x27,
    ],
    [
        0x85, 0x58, 0x80, 0x57, 0xEC, 0x6E, 0xCF, 0x11, 0x94, 0x41, 0xA8, 0x23, 0x03, 0xC1, 0x0E,
        0x27,
    ],
    [
        0x85, 0x58, 0x80, 0x57, 0xEC, 0x6E, 0xCF, 0x11, 0x94, 0x41, 0xA8, 0x23, 0x03, 0xC1, 0x0E,
        0x27,
    ],
    [
        0x85, 0x58, 0x80, 0x57, 0xEC, 0x6E, 0xCF, 0x11, 0x94, 0x41, 0xA8, 0x23, 0x03, 0xC1, 0x0E,
        0x27,
    ],
    [
        0x85, 0x58, 0x80, 0x57, 0xEC, 0x6E, 0xCF, 0x11, 0x94, 0x41, 0xA8, 0x23, 0x03, 0xC1, 0x0E,
        0x27,
    ],
    [
        0x85, 0x58, 0x80, 0x57, 0xEC, 0x6E, 0xCF, 0x11, 0x94, 0x41, 0xA8, 0x23, 0x03, 0xC1, 0x0E,
        0x27,
    ],
    [
        0x85, 0x58, 0x80, 0x57, 0xEC, 0x6E, 0xCF, 0x11, 0x94, 0x41, 0xA8, 0x23, 0x03, 0xC1, 0x0E,
        0x27,
    ],
];

pub const R615ER_ADDR_5C96E0: u32 = 0x005C_96E0;
pub const R615ER_ADDR_7274C4: u32 = 0x0072_74C4;
pub const R615ER_ADDR_7C4708: u32 = 0x007C_4708;
pub const R615ER_CALLBACK_584E10: u32 = 0x0058_4E10;
pub const R615ER_CALLBACK_57B6C0: u32 = 0x0057_B6C0;
pub const R615ER_CALLBACK_57B6D5: u32 = 0x0057_B6D5;
pub const R615ER_CALLBACK_57B71B: u32 = 0x0057_B71B;
pub const R615ER_CALLBACK_57B810: u32 = 0x0057_B810;
pub const R615ER_CALLBACK_57B825: u32 = 0x0057_B825;
pub const R615ER_CALLBACK_57B86B: u32 = 0x0057_B86B;
pub const R615ER_CALLBACK_587A54: u32 = 0x0058_7A54;
pub const R615ER_CALLBACK_587A50: u32 = 0x0058_7A50;
pub const R615ER_CALLBACK_587B80: u32 = 0x0058_7B80;

/// Decode the `call rel32` target at `off` in a dumped body.
pub fn r615er_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let end = off.checked_add(5)?;
    if code.get(off..end)?.first() != Some(&0xE8) {
        return None;
    }
    let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
    Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
}

// ===========================================================================
// Function bodies (EA order).
// ===========================================================================

/// `sub_442920` @ 0x00442920: copies dword_7C4B94 to dword_72B848, then sets
/// dword_72B84C to dword_7C4D04-5 when dword_7C4D04 >= 5 (signed) else to
/// dword_7C4B94.  Returns 0.  Dumped state: 7C4B94=0, 7C4D04=2.
pub fn r615er_442920(
    dword_7c4b94: u32,
    dword_7c4d04: u32,
    out_72b848: &mut u32,
    out_72b84c: &mut u32,
) -> i32 {
    *out_72b848 = dword_7c4b94;
    let v = if (dword_7c4d04 as i32) >= 5 {
        dword_7c4d04.wrapping_sub(5)
    } else {
        dword_7c4b94
    };
    *out_72b84c = v;
    0
}

/// `sub_465CF0` @ 0x00465CF0: EAX=a1.  Writes four words: `[a1+0x26]=50`,
/// `[a1+0x28]=0`, `[a1+0x2a]=1`, `[a1+0x2c]=1`; returns 0.
pub fn r615er_465cf0(a1: &mut [u16]) -> i32 {
    assert!(a1.len() >= 23);
    a1[19] = 50;
    a1[20] = 0;
    a1[21] = 1;
    a1[22] = 1;
    0
}

/// Shared shape of sub_486EF0/486F30/486F70/486FB0/486FF0: call sub_486E90(eax=a1),
/// then fild u32 global (zero-extended via EDX=0) * f32 scale, store f32 stack
/// argument and call sub_4BC770(eax=a1, f32, 0); returns 0.
fn r615er_scale_sequence(
    a1: u32,
    global: u32,
    scale_bits: u32,
    call_486e90: impl FnOnce(u32),
    call_4bc770: impl FnOnce(u32, f32, u32),
) -> i32 {
    call_486e90(a1);
    let scale = f32::from_bits(scale_bits) as f64;
    let value = (global as f64 * scale) as f32;
    call_4bc770(a1, value, 0);
    0
}

/// `sub_486EF0` @ 0x00486EF0: sub_486E90(a1); value = u32[0x7C470C] (100) *
/// f32[0x5963F8] (0.01) = 1.0f; sub_4BC770(eax=a1, 1.0f, 0); return 0.
pub fn r615er_486ef0(
    a1: u32,
    dword_7c470c: u32,
    call_486e90: impl FnOnce(u32),
    call_4bc770: impl FnOnce(u32, f32, u32),
) -> i32 {
    r615er_scale_sequence(
        a1,
        dword_7c470c,
        R615ER_F32_5963F8_BITS[0],
        call_486e90,
        call_4bc770,
    )
}

/// `sub_486F30` @ 0x00486F30: same sequence with u32[0x7C4708] (100) *
/// f32[0x5963FC] (0.01) = 1.0f.
pub fn r615er_486f30(
    a1: u32,
    dword_7c4708: u32,
    call_486e90: impl FnOnce(u32),
    call_4bc770: impl FnOnce(u32, f32, u32),
) -> i32 {
    r615er_scale_sequence(
        a1,
        dword_7c4708,
        R615ER_F32_5963FC_BITS[0],
        call_486e90,
        call_4bc770,
    )
}

/// `sub_486F70` @ 0x00486F70: same sequence with u32[0x7C4710] (50) *
/// f32[0x596400] (0.01) = 0.5f.
pub fn r615er_486f70(
    a1: u32,
    dword_7c4710: u32,
    call_486e90: impl FnOnce(u32),
    call_4bc770: impl FnOnce(u32, f32, u32),
) -> i32 {
    r615er_scale_sequence(
        a1,
        dword_7c4710,
        R615ER_F32_596400_BITS[0],
        call_486e90,
        call_4bc770,
    )
}

/// `sub_486FB0` @ 0x00486FB0: same sequence with u32[0x7C4714] (0) *
/// f32[0x596404] (0.01) = 0.0f.
pub fn r615er_486fb0(
    a1: u32,
    dword_7c4714: u32,
    call_486e90: impl FnOnce(u32),
    call_4bc770: impl FnOnce(u32, f32, u32),
) -> i32 {
    r615er_scale_sequence(
        a1,
        dword_7c4714,
        R615ER_F32_596404_BITS[0],
        call_486e90,
        call_4bc770,
    )
}

/// `sub_486FF0` @ 0x00486FF0: same sequence with u32[0x7C4718] (100) *
/// f32[0x596408] (0.01) = 1.0f.
pub fn r615er_486ff0(
    a1: u32,
    dword_7c4718: u32,
    call_486e90: impl FnOnce(u32),
    call_4bc770: impl FnOnce(u32, f32, u32),
) -> i32 {
    r615er_scale_sequence(
        a1,
        dword_7c4718,
        R615ER_F32_596408_BITS[0],
        call_486e90,
        call_4bc770,
    )
}

/// `sub_487690` @ 0x00487690: `rep movsd` 0x13 dwords (76 bytes) from
/// 0x00728AB8 to 0x007C3D1C, then dword[0x7274F4] = dword[0x7C3D60] (the
/// dumped instruction loads 0x7C3D60; Hex-Rays prints 0x728AFC), return 3.
pub fn r615er_487690(
    src_728ab8: &[u32; 19],
    dst_7c3d1c: &mut [u32; 19],
    dword_7c3d60: u32,
    out_7274f4: &mut u32,
) -> i32 {
    dst_7c3d1c.copy_from_slice(src_728ab8);
    *out_7274f4 = dword_7c3d60;
    3
}

/// `sub_48B510` @ 0x0048B510: eax = dword_5B7B2C; n = sub_487C70(eax); if n > 1
/// (signed) call sub_4894F0(eax=dword_5B7B2C, edx=1); returns 0.  Dumped
/// dword_5B7B2C = 0.
pub fn r615er_48b510(
    dword_5b7b2c: u32,
    probe_487c70: impl FnOnce(u32) -> i32,
    fix_4894f0: impl FnOnce(u32, u32),
) -> i32 {
    let n = probe_487c70(dword_5b7b2c);
    if n > 1 {
        fix_4894f0(dword_5b7b2c, 1);
    }
    0
}

/// `sub_55FF60` @ 0x0055FF60: sub_55FE60(); sub_55C850(eax=0, edx=0x100,
/// ebx=stack buffer); r = sub_55FE80(eax=stack buffer, ecx=0); store r in
/// dword_5C4754; return 1 if r != 0, else EAX=ECX-on-return (callee-clobbered,
/// the decompiler's uninitialised `v1`).  Dumped dword_5C4754 = 0 in 7/7.
pub fn r615er_55ff60(
    stack_buf: u32,
    init_55fe60: impl FnOnce(),
    fill_55c850: impl FnOnce(u32, u32, u32),
    parse_55fe80: impl FnOnce(u32, u32) -> (u32, u32),
    out_5c4754: &mut u32,
) -> u32 {
    init_55fe60();
    fill_55c850(0, 0x100, stack_buf);
    let (r, ecx_after) = parse_55fe80(stack_buf, 0);
    *out_5c4754 = r;
    if r != 0 {
        1
    } else {
        ecx_after
    }
}

/// `sub_5605D0` @ 0x005605D0: do-while over EBX count.  Each iteration loads
/// dword `[edx-1]`, writes `word[edx] = (dword>>8) & 0xFFFF`, advances EDX by
/// 3 and writes `byte[edx-1] = dword>>24`; returns the last `dword>>24`.
/// `mem[0]` is the byte at `a1-1`, so `a1` is `mem[1]`.  Because the loaded
/// byte at `p-1` is the previous iteration's just-written high byte, the loop
/// copies `3*count` bytes unchanged; the model still replays the exact stores.
pub fn r615er_5605d0(mem: &mut [u8], ebx_count: u32) -> u32 {
    let n = ebx_count as usize;
    assert!(n >= 1);
    assert!(mem.len() >= 3 * n + 1);
    let mut result = 0u32;
    for k in 0..n {
        let p = 1 + 3 * k;
        let d = u32::from_le_bytes([mem[p - 1], mem[p], mem[p + 1], mem[p + 2]]);
        let v = d >> 8;
        let w = (v & 0xFFFF) as u16;
        mem[p..p + 2].copy_from_slice(&w.to_le_bytes());
        result = v >> 16;
        mem[p + 2] = result as u8;
    }
    result
}

/// `sub_584FF8` @ 0x00584FF8: fastcall, a1=ECX, a2=EDX, a5/a6 on the stack.
/// Zeroes/initialises the 32-byte object at a2: dword[+0x10]=1,
/// dword[+0x18]=0, word[+0x1c]=0, word[+6]=0, word[+4]=0, dword[+0x14]=a1;
/// *a5 = 0x00584E10, *a6 = 0; returns 0x54.  a3/a4 are not read.
pub fn r615er_584ff8(a1_ecx: u32, a2: &mut [u8; 32], out_a5: &mut u32, out_a6: &mut u32) -> u32 {
    a2[0x10..0x14].copy_from_slice(&1u32.to_le_bytes());
    a2[0x18..0x1c].copy_from_slice(&0u32.to_le_bytes());
    a2[0x1C..0x1E].copy_from_slice(&0u16.to_le_bytes());
    a2[6..8].copy_from_slice(&0u16.to_le_bytes());
    a2[4..6].copy_from_slice(&0u16.to_le_bytes());
    a2[0x14..0x18].copy_from_slice(&a1_ecx.to_le_bytes());
    *out_a5 = R615ER_CALLBACK_584E10;
    *out_a6 = 0;
    0x54
}

/// `sub_486BE0` @ 0x00486BE0: EAX incoming is saved but unused.  Calls
/// sub_548660(eax=0x007274C4, edx=0x007C4708, ebx=0x14), then copies
/// dword[0x7274D8] to dword[0x7C3ECC]; returns 1.  Dumped 7274D8=0, 7C3ECC=75.
pub fn r615er_486be0(
    call_548660: impl FnOnce(u32, u32, u32),
    dword_7274d8: u32,
    out_7c3ecc: &mut u32,
) -> i32 {
    call_548660(R615ER_ADDR_7274C4, R615ER_ADDR_7C4708, 0x14);
    *out_7c3ecc = dword_7274d8;
    1
}

/// x87 `fcomp` followed by `fnstsw/sahf/je`: unordered (either NaN) also sets
/// ZF=1 and therefore takes the equal/skip branch.
fn r615er_fcomp_equal(a: f32, b: f32) -> bool {
    a == b || a.is_nan() || b.is_nan()
}

/// `sub_487B20` @ 0x00487B20: EAX=a1; v = f32(sub_4BC7E0(a1) + f64[0x5964FA]
/// (0.75)).  If v != f32[0x7C3D60] (x87 fcomp) store v to both dword_7C3D60
/// and dword_7274F4.  Dumped 7C3D60 bits = 0x3F7B9DCF, 7274F4 = 0.
pub fn r615er_487b20(
    a1: u32,
    read_4bc7e0: impl FnOnce(u32) -> f32,
    dword_7c3d60: &mut u32,
    out_7274f4: &mut u32,
) {
    let v = ((read_4bc7e0(a1) as f64) + f64::from_bits(R615ER_F64_5964FA_BITS[0])) as f32;
    let bits = v.to_bits();
    if !r615er_fcomp_equal(v, f32::from_bits(*dword_7c3d60)) {
        *dword_7c3d60 = bits;
        *out_7274f4 = bits;
    }
}

/// `sub_4A1380` @ 0x004A1380: dword_7C4BEC = 0.  If dword_7C3CE4 != 1 return
/// `sub_4A0E30(eax=0, ecx=entry ECX)` (its EAX); else call sub_421440() and
/// return 0.  Dumped dword_7C3CE4 = 0, dword_7C4BEC = 0 in 7/7.
pub fn r615er_4a1380(
    dword_7c3ce4: u32,
    entry_ecx: u32,
    call_421440: impl FnOnce(),
    call_4a0e30: impl FnOnce(u32, u32) -> i32,
    out_7c4bec: &mut u32,
) -> i32 {
    *out_7c4bec = 0;
    if dword_7c3ce4 == 1 {
        call_421440();
        0
    } else {
        call_4a0e30(0, entry_ecx)
    }
}

/// `sub_4B25C0` @ 0x004B25C0: if dword_741A40 != 0 return 6; if dword_741A4C
/// != 0 return 5; else return -3.  Both globals are 0 in 7/7 dumps.
pub fn r615er_4b25c0(dword_741a40: u32, dword_741a4c: u32) -> i32 {
    if dword_741a40 != 0 {
        return 6;
    }
    if dword_741a4c != 0 {
        return 5;
    }
    -3
}

/// `sub_551220` @ 0x00551220: EAX=a1 (vtable object), ECX=a2 (saved in v3[2]).
/// local[2]=a2; result = vtable[0](a1, 0x005C96E0, local).  If local[0] != 0
/// call vtable[0x94](local[0], 0) then return vtable[8](local[0]); else
/// return result.
pub fn r615er_551220(
    a1: u32,
    a2_ecx: u32,
    call_vtable0: impl FnOnce(u32, u32, &mut [u32; 3]) -> u32,
    call_slot94: impl FnOnce(u32, u32),
    call_slot8: impl FnOnce(u32) -> u32,
) -> u32 {
    let mut v3 = [0u32; 3];
    v3[2] = a2_ecx;
    let result = call_vtable0(a1, R615ER_ADDR_5C96E0, &mut v3);
    let obj = v3[0];
    if obj != 0 {
        call_slot94(obj, 0);
        call_slot8(obj)
    } else {
        result
    }
}

/// `sub_551260` @ 0x00551260: same as sub_551220 with the first cleanup slot
/// at vtable+0x98 (0x551220 uses +0x94).
pub fn r615er_551260(
    a1: u32,
    a2_ecx: u32,
    call_vtable0: impl FnOnce(u32, u32, &mut [u32; 3]) -> u32,
    call_slot98: impl FnOnce(u32, u32),
    call_slot8: impl FnOnce(u32) -> u32,
) -> u32 {
    let mut v3 = [0u32; 3];
    v3[2] = a2_ecx;
    let result = call_vtable0(a1, R615ER_ADDR_5C96E0, &mut v3);
    let obj = v3[0];
    if obj != 0 {
        call_slot98(obj, 0);
        call_slot8(obj)
    } else {
        result
    }
}

/// `sub_57B680` @ 0x0057B680: cdecl(a1,a2,a3,a4).  *a1=0, a1[3]=0;
/// *a2=0x0057B6C0, a1[4]=a2; *a3=0x0057B6D5, a1[5]=a3;
/// *a4=0x0057B71B, a1[6]=a4; return 0.
pub fn r615er_57b680(
    a1: &mut [u32; 7],
    a2_ptr: u32,
    a2: &mut u32,
    a3_ptr: u32,
    a3: &mut u32,
    a4_ptr: u32,
    a4: &mut u32,
) -> i32 {
    a1[0] = 0;
    a1[3] = 0;
    *a2 = R615ER_CALLBACK_57B6C0;
    a1[4] = a2_ptr;
    *a3 = R615ER_CALLBACK_57B6D5;
    a1[5] = a3_ptr;
    *a4 = R615ER_CALLBACK_57B71B;
    a1[6] = a4_ptr;
    0
}

/// `sub_57B7D0` @ 0x0057B7D0: cdecl(a1,a2,a3,a4).  *a1=0, a1[4]=0;
/// *a2=0x0057B810, a1[5]=a2; *a3=0x0057B825, a1[6]=a3;
/// *a4=0x0057B86B, a1[7]=a4; return 0.
pub fn r615er_57b7d0(
    a1: &mut [u32; 8],
    a2_ptr: u32,
    a2: &mut u32,
    a3_ptr: u32,
    a3: &mut u32,
    a4_ptr: u32,
    a4: &mut u32,
) -> i32 {
    a1[0] = 0;
    a1[4] = 0;
    *a2 = R615ER_CALLBACK_57B810;
    a1[5] = a2_ptr;
    *a3 = R615ER_CALLBACK_57B825;
    a1[6] = a3_ptr;
    *a4 = R615ER_CALLBACK_57B86B;
    a1[7] = a4_ptr;
    0
}

/// `sub_587B34` @ 0x00587B34: EAX=a1, EDX=a2, ECX=a3, EBX=a4, stack a5,a6,a7.
/// a1[1]=0; a1[0]=a2; a1[2]=a4; a1[3]=a3+a5; a1[5]=a3; a1[4]=a5+2;
/// a1[6]=a5; *a6=0x00587A54; *a7=0x00587A50; return 28 (`ret 0xc`).
pub fn r615er_587b34(
    a1: &mut [u32; 7],
    a2_edx: u32,
    a3_ecx: u32,
    a4_ebx: u32,
    a5_stack: u32,
    out_a6: &mut u32,
    out_a7: &mut u32,
) -> u32 {
    a1[1] = 0;
    a1[0] = a2_edx;
    a1[2] = a4_ebx;
    a1[3] = a3_ecx.wrapping_add(a5_stack);
    a1[5] = a3_ecx;
    a1[4] = a5_stack.wrapping_add(2);
    a1[6] = a5_stack;
    *out_a6 = R615ER_CALLBACK_587A54;
    *out_a7 = R615ER_CALLBACK_587A50;
    0x1C
}

/// `sub_587C10` @ 0x00587C10: EAX=a1, EDX=a2, ECX=a3, EBX=a4, stack a5,a6,a7.
/// a1[1]=0; a1[0]=a2; a1[2]=a4; a1[3]=a3; a1[4]=a5+a6; a1[5]=a6+2;
/// a1[7]=a6; a1[6]=a5; *a7=0x00587B80; return 32 (`ret 0xc`).
pub fn r615er_587c10(
    a1: &mut [u32; 8],
    a2_edx: u32,
    a3_ecx: u32,
    a4_ebx: u32,
    a5_stack: u32,
    a6_stack: u32,
    out_a7: &mut u32,
) -> u32 {
    a1[1] = 0;
    a1[0] = a2_edx;
    a1[2] = a4_ebx;
    a1[3] = a3_ecx;
    a1[4] = a5_stack.wrapping_add(a6_stack);
    a1[5] = a6_stack.wrapping_add(2);
    a1[7] = a6_stack;
    a1[6] = a5_stack;
    *out_a7 = R615ER_CALLBACK_587B80;
    0x20
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[test]
    fn r615er_dump_code_tables_22_bodies_match_digests_and_19_direct_calls() {
        assert_eq!(R615ER_EAS.len(), 22);
        assert_eq!(R615ER_SIZES.len(), 22);
        assert_eq!(R615ER_CODE_SHA256.len(), 22);
        assert_eq!(R615ER_CODE_FNV64.len(), 22);
        assert_eq!(R615ER_CODE.len(), 22);
        assert_eq!(R615ER_DIRECT_CALLS.len(), 22);
        assert_eq!(R615ER_EAS[0], 0x0044_2920);
        assert_eq!(R615ER_EAS[11], 0x0058_4FF8);
        assert_eq!(R615ER_EAS[12], 0x0048_6BE0);
        assert_eq!(R615ER_EAS[21], 0x0058_7C10);
        assert_eq!(R615ER_SIZES.iter().filter(|s| **s == 63).count(), 12);
        assert_eq!(R615ER_SIZES.iter().filter(|s| **s == 64).count(), 10);
        let mut total = 0usize;
        let mut calls = 0usize;
        for i in 0..22 {
            assert_eq!(R615ER_CODE[i].len(), R615ER_SIZES[i] as usize);
            assert_eq!(R615ER_CODE_SHA256[i].len(), 64);
            total += R615ER_CODE[i].len();
            for &(off, target) in R615ER_DIRECT_CALLS[i] {
                assert_eq!(
                    r615er_call_target(R615ER_CODE[i], R615ER_EAS[i], off as usize),
                    Some(target),
                    "EA {:#x} call at +{}",
                    R615ER_EAS[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(total, 1396);
        assert_eq!(calls, 19);
        assert_eq!(
            R615ER_CODE_SHA256[0],
            "b0947f7b3bd206b56efa9f5888f28e7c9be1c3d531a541429a681b15201c1384"
        );
        assert_eq!(R615ER_CODE_FNV64[0], 0x01B6_963C_CEB1_A09B);
        assert_eq!(
            R615ER_CODE_SHA256[21],
            "763b0cc387471fc5fa213d07cf952f35f6aa5cea59da8f04ad590ccc596989e8"
        );
        assert_eq!(R615ER_CODE_FNV64[21], 0xB803_154E_F3C3_B4BB);
        // Dumped immediates and call encodings.
        assert_eq!(&R615ER_CODE[0][10..15], &[0xA1, 0x94, 0x4B, 0x7C, 0x00]);
        assert_eq!(&R615ER_CODE[7][12..17], &[0xB9, 0x13, 0, 0, 0]);
        assert_eq!(&R615ER_CODE[12][11..18], &[0xBB, 0x14, 0, 0, 0, 0xBA, 0x08]);
        assert_eq!(&R615ER_CODE[16][8..13], &[0x68, 0xE0, 0x96, 0x5C, 0x00]);
        assert!(R615ER_CODE[16]
            .windows(6)
            .any(|w| w == [0xFF, 0x90, 0x94, 0, 0, 0]));
        assert!(R615ER_CODE[17]
            .windows(6)
            .any(|w| w == [0xFF, 0x90, 0x98, 0, 0, 0]));
        assert_eq!(&R615ER_CODE[18][25..29], &[0xC0, 0xB6, 0x57, 0x00]);
        assert_eq!(&R615ER_CODE[19][25..29], &[0x10, 0xB8, 0x57, 0x00]);
        assert_eq!(&R615ER_CODE[20][41..45], &[0x54, 0x7A, 0x58, 0x00]);
        assert_eq!(&R615ER_CODE[21][51..55], &[0x80, 0x7B, 0x58, 0x00]);
        assert_eq!(
            R615ER_DIRECT_CALLS[2],
            &[(13, 0x0048_6E90), (51, 0x004B_C770)]
        );
        assert_eq!(
            R615ER_DIRECT_CALLS[9],
            &[(9, 0x0055_FE60), (23, 0x0055_C850), (32, 0x0055_FE80)]
        );
    }

    #[test]
    fn r615er_dump_globals_and_constants_are_exact_in_7_dumps() {
        assert_eq!(R615ER_F32_5963F8_BITS, [0x3C23_D70A; 7]);
        assert_eq!(R615ER_F32_5963FC_BITS, [0x3C23_D70A; 7]);
        assert_eq!(R615ER_F32_596400_BITS, [0x3C23_D70A; 7]);
        assert_eq!(R615ER_F32_596404_BITS, [0x3C23_D70A; 7]);
        assert_eq!(R615ER_F32_596408_BITS, [0x3C23_D70A; 7]);
        assert_eq!(f32::from_bits(R615ER_F32_5963F8_BITS[0]), 0.01f32);
        assert_eq!(R615ER_U32_7C4708, [100; 7]);
        assert_eq!(R615ER_U32_7C470C, [100; 7]);
        assert_eq!(R615ER_U32_7C4710, [50; 7]);
        assert_eq!(R615ER_U32_7C4714, [0; 7]);
        assert_eq!(R615ER_U32_7C4718, [100; 7]);
        assert_eq!(R615ER_U32_7C4B94, [0; 7]);
        assert_eq!(R615ER_U32_7C4D04, [2; 7]);
        assert_eq!(R615ER_U32_72B848, [0; 7]);
        assert_eq!(R615ER_U32_72B84C, [0; 7]);
        assert_eq!(R615ER_F64_5964FA_BITS, [0x3FE8_0000_0000_0000; 7]);
        assert_eq!(f64::from_bits(R615ER_F64_5964FA_BITS[0]), 0.75f64);
        assert_eq!(R615ER_F32_7C3D60_BITS, [0x3F7B_9DCF; 7]);
        assert_eq!(R615ER_U32_7274F4, [0; 7]);
        assert_eq!(R615ER_SRC_728AB8_19, [[0u32; 19]; 7]);
        assert_eq!(R615ER_DST_7C3D1C_19[0][0], 8);
        assert_eq!(R615ER_DST_7C3D1C_19[0][2], 3840);
        assert_eq!(R615ER_DST_7C3D1C_19[0][17], 0x3F7B_9DCF);
        assert!(R615ER_DST_7C3D1C_19
            .iter()
            .all(|r| *r == R615ER_DST_7C3D1C_19[0]));
        assert_eq!(R615ER_U32_5B7B2C, [0; 7]);
        assert_eq!(R615ER_U32_5C4754, [0; 7]);
        assert_eq!(R615ER_U32_7274D8, [0; 7]);
        assert_eq!(R615ER_U32_7C3ECC, [75; 7]);
        assert_eq!(R615ER_U32_7C3CE4, [0; 7]);
        assert_eq!(R615ER_U32_7C4BEC, [0; 7]);
        assert_eq!(R615ER_U32_741A40, [0; 7]);
        assert_eq!(R615ER_U32_741A4C, [0; 7]);
        assert_eq!(
            R615ER_BYTES_5C96E0_16[0],
            [
                0x85, 0x58, 0x80, 0x57, 0xEC, 0x6E, 0xCF, 0x11, 0x94, 0x41, 0xA8, 0x23, 0x03, 0xC1,
                0x0E, 0x27
            ]
        );
        assert!(R615ER_BYTES_5C96E0_16
            .iter()
            .all(|b| *b == R615ER_BYTES_5C96E0_16[0]));
        assert_eq!(R615ER_ADDR_5C96E0, 0x005C_96E0);
        assert_eq!(R615ER_CALLBACK_584E10, 0x0058_4E10);
        assert_eq!(R615ER_CALLBACK_57B6C0, 0x0057_B6C0);
        assert_eq!(R615ER_CALLBACK_57B71B, 0x0057_B71B);
        assert_eq!(R615ER_CALLBACK_57B810, 0x0057_B810);
        assert_eq!(R615ER_CALLBACK_57B86B, 0x0057_B86B);
        assert_eq!(R615ER_CALLBACK_587A54, 0x0058_7A54);
        assert_eq!(R615ER_CALLBACK_587A50, 0x0058_7A50);
        assert_eq!(R615ER_CALLBACK_587B80, 0x0058_7B80);
    }

    #[test]
    fn r615er_442920_and_465cf0_dump_arms_and_word_stores() {
        let mut a = 0xAAAA_AAAAu32;
        let mut b = 0xBBBB_BBBBu32;
        assert_eq!(
            r615er_442920(R615ER_U32_7C4B94[0], R615ER_U32_7C4D04[0], &mut a, &mut b),
            0
        );
        assert_eq!((a, b), (0, 0));
        assert_eq!(r615er_442920(7, 9, &mut a, &mut b), 0);
        assert_eq!((a, b), (7, 4));
        // Signed `jge`: negative values take the 7C4B94 arm.
        assert_eq!(r615er_442920(0x1111, 0xFFFF_FFFE, &mut a, &mut b), 0);
        assert_eq!((a, b), (0x1111, 0x1111));
        assert_eq!(r615er_442920(0x1111, 5, &mut a, &mut b), 0);
        assert_eq!(b, 0);

        let mut words = [0xFFFFu16; 23];
        assert_eq!(r615er_465cf0(&mut words), 0);
        assert_eq!(&words[19..23], &[50, 0, 1, 1]);
        assert_eq!(words[18], 0xFFFF);
    }

    #[test]
    fn r615er_486ef0_486f30_486f70_486fb0_486ff0_scale_dumped_globals_and_call() {
        macro_rules! check_scale {
            ($f:ident, $g:expr, $expect:expr) => {{
                let seen_init = RefCell::new(Vec::<u32>::new());
                let value = Cell::new(f32::NAN);
                let r = $f(
                    0x1234_5678,
                    $g,
                    |a| seen_init.borrow_mut().push(a),
                    |a, v, z| {
                        assert_eq!(a, 0x1234_5678);
                        assert_eq!(z, 0);
                        value.set(v);
                    },
                );
                assert_eq!(r, 0);
                assert_eq!(*seen_init.borrow(), [0x1234_5678]);
                assert_eq!(value.get().to_bits(), ($expect as f32).to_bits());
            }};
        }
        check_scale!(r615er_486ef0, R615ER_U32_7C470C[0], 1.0f32);
        check_scale!(r615er_486f30, R615ER_U32_7C4708[0], 1.0f32);
        check_scale!(r615er_486f70, R615ER_U32_7C4710[0], 0.5f32);
        check_scale!(r615er_486fb0, R615ER_U32_7C4714[0], 0.0f32);
        check_scale!(r615er_486ff0, R615ER_U32_7C4718[0], 1.0f32);
        assert_eq!(
            R615ER_DIRECT_CALLS[2],
            &[(13, 0x0048_6E90), (51, 0x004B_C770)]
        );
        assert_eq!(
            R615ER_DIRECT_CALLS[6],
            &[(13, 0x0048_6E90), (51, 0x004B_C770)]
        );
    }

    #[test]
    fn r615er_486be0_calls_548660_with_constants_and_copies_7274d8() {
        let seen = Cell::new((0u32, 0u32, 0u32));
        let mut out = R615ER_U32_7C3ECC[0];
        let r = r615er_486be0(
            |eax, edx, ebx| seen.set((eax, edx, ebx)),
            R615ER_U32_7274D8[0],
            &mut out,
        );
        assert_eq!(r, 1);
        assert_eq!(seen.get(), (0x0072_74C4, 0x007C_4708, 0x14));
        assert_eq!(out, 0);
        assert_eq!(R615ER_U32_7C3ECC[0], 75);
        assert_eq!(R615ER_DIRECT_CALLS[12], &[(26, 0x0054_8660)]);
    }

    #[test]
    fn r615er_487690_copies_76_zero_bytes_and_487b20_adds_0_75() {
        let mut dst = R615ER_DST_7C3D1C_19[0];
        let mut out = 0xDEAD_BEEFu32;
        assert_eq!(
            r615er_487690(
                &R615ER_SRC_728AB8_19[0],
                &mut dst,
                R615ER_F32_7C3D60_BITS[0],
                &mut out
            ),
            3
        );
        assert_eq!(dst, [0u32; 19]);
        assert_eq!(out, 0x3F7B_9DCF);
        assert_eq!(R615ER_DST_7C3D1C_19[0][17], R615ER_F32_7C3D60_BITS[0]);

        let mut cur = R615ER_F32_7C3D60_BITS[0];
        let mut out = 0x1111_2222u32;
        r615er_487b20(
            0x99,
            |a| {
                assert_eq!(a, 0x99);
                0.25f32
            },
            &mut cur,
            &mut out,
        );
        assert_eq!(cur, 1.0f32.to_bits());
        assert_eq!(out, 1.0f32.to_bits());
        // Same value again: fcomp equal, neither destination is touched.
        let mut out = 0x3333_4444u32;
        r615er_487b20(0x99, |_| 0.25f32, &mut cur, &mut out);
        assert_eq!((cur, out), (1.0f32.to_bits(), 0x3333_4444));
        // Unordered (NaN) also takes the `je` skip branch.
        let mut cur = R615ER_F32_7C3D60_BITS[0];
        let mut out = 0x5555_6666u32;
        r615er_487b20(0x99, |_| f32::NAN, &mut cur, &mut out);
        assert_eq!((cur, out), (0x3F7B_9DCF, 0x5555_6666));
        // Dumped state differs from 0.0+0.75: stores both.
        let mut cur = R615ER_F32_7C3D60_BITS[0];
        let mut out = 0;
        r615er_487b20(0x99, |_| 0.0f32, &mut cur, &mut out);
        assert_eq!(cur, 0.75f32.to_bits());
        assert_eq!(out, cur);
    }

    #[test]
    fn r615er_48b510_and_4a1380_branch_on_dumped_zero_state() {
        let seen = RefCell::new(Vec::<u32>::new());
        let r = r615er_48b510(
            R615ER_U32_5B7B2C[0],
            |a| {
                assert_eq!(a, 0);
                2
            },
            |a, b| {
                assert_eq!(a, 0);
                assert_eq!(b, 1);
                seen.borrow_mut().push(b);
            },
        );
        assert_eq!(r, 0);
        assert_eq!(*seen.borrow(), [1]);
        let seen = Cell::new(false);
        let r = r615er_48b510(
            7,
            |a| {
                assert_eq!(a, 7);
                1
            },
            |_, _| seen.set(true),
        );
        assert_eq!((r, seen.get()), (0, false));

        let mut slot = 0xFFFF_FFFFu32;
        let called_a = Cell::new(false);
        let r = r615er_4a1380(
            R615ER_U32_7C3CE4[0],
            0xCAFE_BABE,
            || called_a.set(true),
            |eax, ecx| {
                assert_eq!(eax, 0);
                assert_eq!(ecx, 0xCAFE_BABE);
                5
            },
            &mut slot,
        );
        assert_eq!(r, 5);
        assert_eq!(slot, 0);
        assert!(!called_a.get());
        let mut slot = 0xFFFF_FFFFu32;
        let r = r615er_4a1380(1, 0xCAFE_BABE, || {}, |_, _| 9, &mut slot);
        assert_eq!(r, 0);
        assert_eq!(slot, 0);
        assert_eq!(R615ER_U32_7C3CE4, [0; 7]);
    }

    #[test]
    fn r615er_55ff60_and_5605d0_stack_buffer_contract_and_3_byte_stores() {
        let events = RefCell::new(Vec::<&'static str>::new());
        let mut slot = 0xFFFF_FFFFu32;
        let r = r615er_55ff60(
            0x005F_FF00,
            || events.borrow_mut().push("init"),
            |eax, edx, ebx| {
                assert_eq!((eax, edx, ebx), (0, 0x100, 0x005F_FF00));
                events.borrow_mut().push("fill");
            },
            |eax, ecx| {
                assert_eq!((eax, ecx), (0x005F_FF00, 0));
                events.borrow_mut().push("parse");
                (0, 0xABCD)
            },
            &mut slot,
        );
        assert_eq!(r, 0xABCD);
        assert_eq!(slot, 0);
        assert_eq!(*events.borrow(), ["init", "fill", "parse"]);
        let mut slot = 0;
        let r = r615er_55ff60(0x005F_FF00, || {}, |_, _, _| {}, |_, _| (7, 0), &mut slot);
        assert_eq!((r, slot), (1, 7));
        assert_eq!(R615ER_U32_5C4754, [0; 7]);

        let mut mem = [0xEEu8, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66];
        let orig = mem;
        assert_eq!(r615er_5605d0(&mut mem, 2), 0x66);
        assert_eq!(mem, orig);
        let mut mem = [0xAAu8, 0x10, 0x20, 0x30, 0x40];
        assert_eq!(r615er_5605d0(&mut mem, 1), 0x30);
        assert_eq!(mem, [0xAA, 0x10, 0x20, 0x30, 0x40]);
        let mut mem = [0u8, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
        let orig = mem;
        assert_eq!(r615er_5605d0(&mut mem, 3), 9);
        assert_eq!(mem, orig);
    }

    #[test]
    fn r615er_584ff8_initialises_32_byte_object_and_returns_84() {
        let mut obj = [0xFFu8; 32];
        let mut a5 = 0xAAAA_AAAAu32;
        let mut a6 = 0xBBBB_BBBBu32;
        assert_eq!(r615er_584ff8(0x1122_3344, &mut obj, &mut a5, &mut a6), 0x54);
        assert_eq!(u32::from_le_bytes(obj[0x10..0x14].try_into().unwrap()), 1);
        assert_eq!(
            u32::from_le_bytes(obj[0x14..0x18].try_into().unwrap()),
            0x1122_3344
        );
        assert_eq!(u32::from_le_bytes(obj[0x18..0x1C].try_into().unwrap()), 0);
        assert_eq!(u16::from_le_bytes(obj[0x1C..0x1E].try_into().unwrap()), 0);
        assert_eq!(u16::from_le_bytes(obj[4..6].try_into().unwrap()), 0);
        assert_eq!(u16::from_le_bytes(obj[6..8].try_into().unwrap()), 0);
        assert_eq!(&obj[0..4], &[0xFF; 4]);
        assert_eq!(a5, R615ER_CALLBACK_584E10);
        assert_eq!(a6, 0);
    }

    #[test]
    fn r615er_4b25c0_returns_6_5_or_neg3_from_dumped_zero_flags() {
        assert_eq!(
            r615er_4b25c0(R615ER_U32_741A40[0], R615ER_U32_741A4C[0]),
            -3
        );
        assert_eq!(r615er_4b25c0(1, 0), 6);
        assert_eq!(r615er_4b25c0(0, 1), 5);
        assert_eq!(r615er_4b25c0(1, 1), 6);
    }

    #[test]
    fn r615er_551220_and_551260_vtable_contracts() {
        for which in [0x94u32, 0x98u32] {
            let local_ok = Cell::new(false);
            let cleanup = RefCell::new(Vec::<(u32, u32)>::new());
            let final_obj = Cell::new(0u32);
            let ret = if which == 0x94 {
                r615er_551220(
                    0x1111,
                    0x2222,
                    |a1, iface, local| {
                        assert_eq!((a1, iface), (0x1111, R615ER_ADDR_5C96E0));
                        assert_eq!(local[2], 0x2222);
                        local_ok.set(true);
                        local[0] = 0x3333;
                        0x99
                    },
                    |o, z| cleanup.borrow_mut().push((o, z)),
                    |o| {
                        final_obj.set(o);
                        0x77
                    },
                )
            } else {
                r615er_551260(
                    0x1111,
                    0x2222,
                    |a1, iface, local| {
                        assert_eq!((a1, iface), (0x1111, R615ER_ADDR_5C96E0));
                        assert_eq!(local[2], 0x2222);
                        local_ok.set(true);
                        local[0] = 0x3333;
                        0x99
                    },
                    |o, z| cleanup.borrow_mut().push((o, z)),
                    |o| {
                        final_obj.set(o);
                        0x77
                    },
                )
            };
            assert!(local_ok.get());
            assert_eq!(ret, 0x77, "slot {which:#x}");
            assert_eq!(*cleanup.borrow(), [(0x3333, 0)]);
            assert_eq!(final_obj.get(), 0x3333);
        }
        let cleanup = Cell::new(false);
        let ret = r615er_551220(
            0x1111,
            0x2222,
            |_, _, local| {
                assert_eq!(local[2], 0x2222);
                local[0] = 0;
                0x99
            },
            |_, _| cleanup.set(true),
            |_| {
                cleanup.set(true);
                0
            },
        );
        assert_eq!((ret, cleanup.get()), (0x99, false));
    }

    #[test]
    fn r615er_57b680_and_57b7d0_fill_register_callback_tables() {
        let mut a1 = [0xFFFF_FFFFu32; 7];
        let mut a2 = 0u32;
        let mut a3 = 0u32;
        let mut a4 = 0u32;
        assert_eq!(
            r615er_57b680(&mut a1, 0x1001, &mut a2, 0x1002, &mut a3, 0x1003, &mut a4),
            0
        );
        assert_eq!((a1[0], a1[3]), (0, 0));
        assert_eq!((a1[4], a1[5], a1[6]), (0x1001, 0x1002, 0x1003));
        assert_eq!(
            (a2, a3, a4),
            (
                R615ER_CALLBACK_57B6C0,
                R615ER_CALLBACK_57B6D5,
                R615ER_CALLBACK_57B71B
            )
        );
        let mut a1 = [0xFFFF_FFFFu32; 8];
        let mut a2 = 0u32;
        let mut a3 = 0u32;
        let mut a4 = 0u32;
        assert_eq!(
            r615er_57b7d0(&mut a1, 0x2001, &mut a2, 0x2002, &mut a3, 0x2003, &mut a4),
            0
        );
        assert_eq!((a1[0], a1[4]), (0, 0));
        assert_eq!((a1[5], a1[6], a1[7]), (0x2001, 0x2002, 0x2003));
        assert_eq!(
            (a2, a3, a4),
            (
                R615ER_CALLBACK_57B810,
                R615ER_CALLBACK_57B825,
                R615ER_CALLBACK_57B86B
            )
        );
    }

    #[test]
    fn r615er_587b34_and_587c10_write_register_and_stack_fields() {
        let mut a1 = [0xFFFF_FFFFu32; 7];
        let mut a6 = 0u32;
        let mut a7 = 0u32;
        assert_eq!(
            r615er_587b34(&mut a1, 0xA2, 0xA3, 0xA4, 0x10, &mut a6, &mut a7),
            28
        );
        assert_eq!(a1[0], 0xA2);
        assert_eq!(a1[1], 0);
        assert_eq!(a1[2], 0xA4);
        assert_eq!(a1[3], 0xA3 + 0x10);
        assert_eq!(a1[4], 0x12);
        assert_eq!(a1[5], 0xA3);
        assert_eq!(a1[6], 0x10);
        assert_eq!((a6, a7), (R615ER_CALLBACK_587A54, R615ER_CALLBACK_587A50));

        let mut a1 = [0xFFFF_FFFFu32; 8];
        let mut a7 = 0u32;
        assert_eq!(
            r615er_587c10(&mut a1, 0xB2, 0xB3, 0xB4, 0x20, 0x30, &mut a7),
            32
        );
        assert_eq!(a1[0], 0xB2);
        assert_eq!(a1[1], 0);
        assert_eq!(a1[2], 0xB4);
        assert_eq!(a1[3], 0xB3);
        assert_eq!(a1[4], 0x20 + 0x30);
        assert_eq!(a1[5], 0x32);
        assert_eq!(a1[6], 0x20);
        assert_eq!(a1[7], 0x30);
        assert_eq!(a7, R615ER_CALLBACK_587B80);
    }
}
