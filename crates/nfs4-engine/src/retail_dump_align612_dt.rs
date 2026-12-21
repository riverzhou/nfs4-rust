//! Round 612 Batch DT -- dump-numeric alignment of 28 tiny functions (49..51 B).
//!
//! Code bytes, call targets and observed globals come from the seven sparse
//! read-only dumps (`pairfinal`, `gstatecheck`, `gstatecheck2`, `inputlive`,
//! `inputlive2`, `dialog`, `pause`) via `tools/research/dump_align_kit.py`,
//! which maps VAs through each `*.full.bin.ranges.json` sidecar.  No reference
//! image or perceptual metric is used.
//!
//! | EA | size | function | dump-disassembly semantics |
//! |---|---|---|---|
//! | 0x00451BB0 | 49 | `sub_451BB0` | idx=dword[a1+0x60]; (f32)(table_67EAC8[3*idx] * f64[0x5934EB]) |
//! | 0x00451BF0 | 49 | `sub_451BF0` | idx=dword[a1+0x64]; (f32)(table_67EAC0[3*idx] * f64[0x5934F3]) |
//! | 0x00451C70 | 49 | `sub_451C70` | idx=dword[a1+0x64]; (f32)(table_67EAC8[3*idx] * f64[0x593503]) |
//! | 0x00451CB0 | 49 | `sub_451CB0` | idx=dword[a1+0x68]; (f32)(table_67EAC0[3*idx] * f64[0x59350B]) |
//! | 0x00451CF0 | 49 | `sub_451CF0` | idx=dword[a1+0x68]; (f32)(table_67EAC4[3*idx] * f64[0x593513]) |
//! | 0x00451D30 | 49 | `sub_451D30` | idx=dword[a1+0x68]; (f32)(table_67EAC8[3*idx] * f64[0x59351B]) |
//! | 0x004758C0 | 49 | `sub_4758C0` | local=a2; sub_475870(&local) byte-reverses; fwrite_(&local,4,1,a1) via 0x54D220; return its EAX |
//! | 0x004B7040 | 49 | `sub_4B7040` | sprintf_(&unk_741A70, "%s", off_5B9414[a1]); return 0x741A70 |
//! | 0x004F7A60 | 49 | `sub_4F7A60` | probe=GetPrivateProfileIntA("NFS4","NoErrorReporting",..) via ebx/ebp; if !=0: sub_453D30(), SetErrorMode(2); dword_5C39A0=1; return result |
//! | 0x0052E5A0 | 49 | `sub_52E5A0` | if dword_821B30>=a1: (dword_821B30-a1-1)/a2 (signed idiv) else -1 |
//! | 0x00541800 | 49 | `sub_541800` | sub_5400A0(1,1); sub_53FBD0(1); return a1 |
//! | 0x00549068 | 49 | `sub_549068` | if hModule!=0 FreeLibrary(hModule); hModule=0; return 0 |
//! | 0x00556840 | 49 | `sub_556840` | 8 times write 8 dwords = dword_5C72AC; advance by 4*a2; return final pointer |
//! | 0x00563A90 | 49 | `sub_563A90` | scan 64 12-byte records at 0x9F0038; return first i whose first dword is 0, -9 if none (rec0==0 -> 0) |
//! | 0x0056977C | 49 | `sub_56977C` | call [0x5C5F80]; if 0<index<dword_5C6CE4 zero dword[base+4*index]; call [0x5C5F84] |
//! | 0x00487CB0 | 50 | `sub_487CB0` | if dword[a1+4]!=0 && dword[a1+8]!=0 call 0x545B30(dword[a1+4]); then 0x545B30(a1); return second |
//! | 0x00487CF0 | 50 | `sub_487CF0` | if dword[a1+4]!=0 && byte[a1+8]&1 call 0x545B30(dword[a1+4]); then 0x545B30(a1); return second |
//! | 0x004A7700 | 50 | `sub_4A7700` | dword[a1+0x68]=dword[a1+0x64]; word[a1+0x7a]=1; return 0x4A7A60(eax=a1, ecx=incoming ecx) |
//! | 0x004A7740 | 50 | `sub_4A7740` | dword[a1+0x68]=dword[a1+0x64]; word[a1+0x7a]=0; return 0x4A7A60(eax=a1, ecx=incoming ecx) |
//! | 0x004C1530 | 50 | `sub_4C1530` | dword_741CC8=a1; dword_741D68=1; dword_741CCC=0; dword_741CD0=0; return a1 |
//! | 0x004C65A0 | 50 | `sub_4C65A0` | if (i32)a1<14400 return 0x743A58+18*a1 else 0 |
//! | 0x0054F300 | 50 | `sub_54F300` | if byte_9EDAB1!=0 && dword_5C4330!=0: UnhookWindowsHookEx(dword_5C4330); zero 5C4330,5C4334; return hook result (else EAX untouched) |
//! | 0x004160C0 | 51 | `sub_4160C0` | sub_415FE0(a1,a2); return a2 (inc on dead stack copy) |
//! | 0x00475AB0 | 51 | `sub_475AB0` | r=sub_475A70(); if r!=0 return sprintf_(r+0x10, a1, 0x100) else 0 |
//! | 0x0048E9F0 | 51 | `sub_48E9F0` | i=0; while sub_48E940(a1,i,a2,&v)!=0 i++; return i |
//! | 0x0048EB30 | 51 | `sub_48EB30` | i=0; while sub_48EA30(a1,i,a2,&v)!=0 i++; return i |
//! | 0x004CA690 | 51 | `sub_4CA690` | snapshot via 0x510C00; process 0x510C90(a1,snapshot); reset 0x510B00; return process EAX |
//! | 0x004FC5E0 | 51 | `sub_4FC5E0` | if word_82650C==0: buf[0]=3; dword buf+4=dword_9E6D54; sub_4FB400(0,&buf,this,8) |

#![allow(dead_code)]

/// Dump order used by every `R612DT_*` per-dump array.
pub const R612DT_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

/// Entry EA, body size, and SHA-256/FNV-1a of the dumped code bytes (identical 7/7).
pub const R612DT_EAS: [u32; 28] = [
    0x00451BB0, 0x00451BF0, 0x00451C70, 0x00451CB0, 0x00451CF0, 0x00451D30, 0x004758C0, 0x004B7040,
    0x004F7A60, 0x0052E5A0, 0x00541800, 0x00549068, 0x00556840, 0x00563A90, 0x0056977C, 0x00487CB0,
    0x00487CF0, 0x004A7700, 0x004A7740, 0x004C1530, 0x004C65A0, 0x0054F300, 0x004160C0, 0x00475AB0,
    0x0048E9F0, 0x0048EB30, 0x004CA690, 0x004FC5E0,
];

pub const R612DT_SIZES: [u16; 28] = [
    49, 49, 49, 49, 49, 49, 49, 49, 49, 49, 49, 49, 49, 49, 49, 50, 50, 50, 50, 50, 50, 50, 51, 51,
    51, 51, 51, 51,
];

pub const R612DT_CODE_SHA256: [&str; 28] = [
    "5e1b327849484ae9c8e2fe5331cbafdcfc9e2143a8e69ad3f846b516bb23ad7a",
    "d56bf3c2015b78ba1cd44e8bf748e7fe4fcf004a055aa8382cebe96f99c66f22",
    "08067b2b86c79876701b241fa8664956e17a36f519d4b68d52ef1e712fa54dbe",
    "7c93c6af774f95a63c485e81aff1c148089a02a1e284835428afa16b62d7a432",
    "6f1579bbc7063e0a7983ab84afb2e7a7614906f58ae2c39018d654a8ef7086f1",
    "f71eb750b87d8366ed242e1b673ad1ed81a677e8b073d16523158e54f272eb0a",
    "24d57d87eda61fba304274c54158287763d4f33fe29a06f6dbc3e86bb207f728",
    "bb4173ca37e22d3c413543fcccc4ee69bf18583897d1d9d5571dec2fd059c78d",
    "fa4669541ae17fb6451b6f96e444b8655bb9f09d8d9a1838897cfafaa9344a6e",
    "9a23f2a6f1f9120398a1c1d18b8588db7bbfbba89f5b135fcd4e0023f3aac837",
    "ef2339d329e2594d19a837717a9f24789bb15c64412bd1cf4fdcc757cf19e7aa",
    "f5f44f49cae76f21f6077aa752710258a347aaf9f1213db1e8035e550e9958e4",
    "a42c7f8efd39ccfe63d66fb28d6d146062bb12a1abe255516f78da16ca76bee1",
    "66563630b213d396b46daf5f0661ffbe26a3d81f054fc42d63fe434c0d2f0dfd",
    "c282a5643dc94ce64daed21f7910d39bd9e61518b4e054d5851178370e941193",
    "63b98d557a9935a84053060e8423b95b31653464468c58ba08966daec15bee43",
    "b545ea6417342597c0a4c26d63de557093970348bba4c5644436c585ef385c4d",
    "f2711a372446cb061ccd6453a62abca758d8a1ac4a072243249fbdf56528bb15",
    "1cfd382e38273b6743302bd297f544068a2e5b2a16ca1f9cb6153c3c34d84743",
    "30a0efc349ffb77f20c03e1cb4df430ee82d196dbeddfc7b6550f3edb5c4a901",
    "626393ea7685d58b5c6b0f06312b365267aaeafbe7f1768e445da97ceb08b8dc",
    "046537db0cd783485ff9cd59224c0ab37df2a51fd1d314e525254cef8bae694f",
    "2576879edbe06ccf1db52a56f81797f5f7038925dcfa4d81111742a9936fa1eb",
    "7d12c825d6a489f7f9d63df74aec699287c54168b389526dee941a724d038c58",
    "1cd017191c80833ca80dce768c765a996c1e97ffef70cbdd287914e9a2087620",
    "7d274d88aff4afadbf38cfb7add1171281608e7c2f2ab59db813abeae8f34259",
    "798bb2741d934a80036f5886e5c2acbf6ecd503f0ac8382b97456642df3a4675",
    "1fb2285ca455334957bc268159cf8c3724f8a7885769cdf7351449d8c33d6fe1",
];

pub const R612DT_CODE_FNV64: [u64; 28] = [
    0x3163D5D618BA60B6,
    0x6442861333FA44E2,
    0xC105BFD183362BC7,
    0xBE32C59740C04E23,
    0x8B0843D4FD3B84AF,
    0xF119930BCF36367B,
    0x9EA81B514D924C86,
    0x09695790A319924D,
    0xE4416944764B6A39,
    0x486489E593DCD243,
    0x9209265AF6D7A706,
    0xFCCA0810FAC8BD15,
    0xD4A10CF62083A97C,
    0xF242C25F67A80065,
    0xE17CF1213CBC1762,
    0xE5CB7D81100969C2,
    0x6054C1C18CB889F8,
    0x40DA0B9134C341C2,
    0xCC559F79DA57F884,
    0x713FE256F740044F,
    0x1520496D4AB54BE6,
    0x5201845582856EB6,
    0x29326D43D7450B6E,
    0x64E10CF87DE36FD8,
    0x75C256D6508FCC10,
    0x31C681210AB30C55,
    0x2F6A1DCBA4D5F1A2,
    0xA3C2B33FB94234B7,
];

/// The dumped code bytes at each EA (`pairfinal`; identical in all 7 dumps).
pub const R612DT_CODE: [&[u8]; 28] = [
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x8B, 0x50,
        0x60, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0xDB, 0x04, 0x85, 0xC8, 0xEA,
        0x67, 0x00, 0xDC, 0x0D, 0xEB, 0x34, 0x59, 0x00, 0xD9, 0x5D, 0xFC, 0xD9, 0x45, 0xFC, 0x89,
        0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x8B, 0x50,
        0x64, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0xDB, 0x04, 0x85, 0xC0, 0xEA,
        0x67, 0x00, 0xDC, 0x0D, 0xF3, 0x34, 0x59, 0x00, 0xD9, 0x5D, 0xFC, 0xD9, 0x45, 0xFC, 0x89,
        0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x8B, 0x50,
        0x64, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0xDB, 0x04, 0x85, 0xC8, 0xEA,
        0x67, 0x00, 0xDC, 0x0D, 0x03, 0x35, 0x59, 0x00, 0xD9, 0x5D, 0xFC, 0xD9, 0x45, 0xFC, 0x89,
        0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x8B, 0x50,
        0x68, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0xDB, 0x04, 0x85, 0xC0, 0xEA,
        0x67, 0x00, 0xDC, 0x0D, 0x0B, 0x35, 0x59, 0x00, 0xD9, 0x5D, 0xFC, 0xD9, 0x45, 0xFC, 0x89,
        0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x8B, 0x50,
        0x68, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0xDB, 0x04, 0x85, 0xC4, 0xEA,
        0x67, 0x00, 0xDC, 0x0D, 0x13, 0x35, 0x59, 0x00, 0xD9, 0x5D, 0xFC, 0xD9, 0x45, 0xFC, 0x89,
        0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x8B, 0x50,
        0x68, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0xDB, 0x04, 0x85, 0xC8, 0xEA,
        0x67, 0x00, 0xDC, 0x0D, 0x1B, 0x35, 0x59, 0x00, 0xD9, 0x5D, 0xFC, 0xD9, 0x45, 0xFC, 0x89,
        0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x8D,
        0x45, 0xFC, 0xE8, 0x9A, 0xFF, 0xFF, 0xFF, 0x8B, 0x4D, 0xF8, 0xBB, 0x01, 0x00, 0x00, 0x00,
        0xBA, 0x04, 0x00, 0x00, 0x00, 0x8D, 0x45, 0xFC, 0xE8, 0x35, 0x79, 0x0D, 0x00, 0x89, 0xEC,
        0x5D, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x14,
        0x85, 0x14, 0x94, 0x5B, 0x00, 0x52, 0x68, 0x8D, 0x89, 0x59, 0x00, 0x68, 0x70, 0x1A, 0x74,
        0x00, 0xE8, 0x1C, 0xEE, 0x08, 0x00, 0x83, 0xC4, 0x0C, 0xB8, 0x70, 0x1A, 0x74, 0x00, 0x89,
        0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x53, 0xBD, 0x10, 0xA7, 0x59, 0x00, 0xBB, 0x44, 0xA7, 0x59, 0x00, 0x31, 0xD2, 0xE8,
        0x7D, 0xEF, 0x06, 0x00, 0x85, 0xC0, 0x74, 0x0D, 0xE8, 0xB4, 0xC2, 0xF5, 0xFF, 0x6A, 0x02,
        0xFF, 0x15, 0x30, 0xF6, 0x58, 0x00, 0xC7, 0x05, 0xA0, 0x39, 0x5C, 0x00, 0x01, 0x00, 0x00,
        0x00, 0x5B, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0xA1, 0x30, 0x1B,
        0x82, 0x00, 0x3B, 0x45, 0xF8, 0x7D, 0x09, 0xB8, 0xFF, 0xFF, 0xFF, 0xFF, 0x89, 0xEC, 0x5D,
        0xC3, 0x89, 0xC2, 0x2B, 0x55, 0xF8, 0x4A, 0x89, 0xD0, 0xC1, 0xFA, 0x1F, 0xF7, 0x7D, 0xFC,
        0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xBA, 0x01, 0x00, 0x00, 0x00,
        0x89, 0xD0, 0xE8, 0x8A, 0xE8, 0xFF, 0xFF, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xE8, 0xB0, 0xE3,
        0xFF, 0xFF, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89,
        0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x8B, 0x15, 0xC0, 0x6F, 0x9E, 0x00, 0x85, 0xD2, 0x75, 0x0E, 0x31, 0xDB,
        0x31, 0xC0, 0x89, 0x1D, 0xC0, 0x6F, 0x9E, 0x00, 0x5A, 0x59, 0x5B, 0xC3, 0x52, 0x2E, 0xFF,
        0x15, 0x14, 0xF5, 0x58, 0x00, 0x31, 0xDB, 0x31, 0xC0, 0x89, 0x1D, 0xC0, 0x6F, 0x9E, 0x00,
        0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x89, 0xD3, 0xC1, 0xE3, 0x02, 0x31, 0xD2, 0x8B, 0x0D, 0xAC, 0x72, 0x5C, 0x00,
        0x89, 0x08, 0x89, 0x48, 0x04, 0x89, 0x48, 0x08, 0x89, 0x48, 0x0C, 0x89, 0x48, 0x10, 0x89,
        0x48, 0x14, 0x89, 0x48, 0x18, 0x42, 0x89, 0x48, 0x1C, 0x01, 0xD8, 0x83, 0xFA, 0x08, 0x7C,
        0xDB, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x52, 0x8B, 0x0D, 0x38, 0x00, 0x9F, 0x00, 0x31, 0xD2, 0x31, 0xC0, 0x85, 0xC9, 0x74,
        0x14, 0x83, 0xC0, 0x0C, 0x42, 0x3D, 0x00, 0x03, 0x00, 0x00, 0x7D, 0x0E, 0x83, 0xB8, 0x38,
        0x00, 0x9F, 0x00, 0x00, 0x75, 0xEC, 0x89, 0xD0, 0x5A, 0x59, 0xC3, 0xB8, 0xF7, 0xFF, 0xFF,
        0xFF, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x52, 0x89, 0xC2, 0xFF, 0x15, 0x80, 0x5F, 0x5C, 0x00, 0x85, 0xD2, 0x7E, 0x1C, 0x3B, 0x15,
        0xE4, 0x6C, 0x5C, 0x00, 0x7D, 0x14, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x15,
        0xE0, 0x6C, 0x5C, 0x00, 0xC7, 0x04, 0x02, 0x00, 0x00, 0x00, 0x00, 0xFF, 0x15, 0x84, 0x5F,
        0x5C, 0x00, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x83, 0x78, 0x04,
        0x00, 0x74, 0x14, 0x8B, 0x45, 0xFC, 0x83, 0x78, 0x08, 0x00, 0x74, 0x0B, 0x8B, 0x45, 0xFC,
        0x8B, 0x40, 0x04, 0xE8, 0x5A, 0xDE, 0x0B, 0x00, 0x8B, 0x45, 0xFC, 0xE8, 0x52, 0xDE, 0x0B,
        0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x83, 0x78, 0x04,
        0x00, 0x74, 0x14, 0x8B, 0x45, 0xFC, 0xF6, 0x40, 0x08, 0x01, 0x74, 0x0B, 0x8B, 0x45, 0xFC,
        0x8B, 0x40, 0x04, 0xE8, 0x1A, 0xDE, 0x0B, 0x00, 0x8B, 0x45, 0xFC, 0xE8, 0x12, 0xDE, 0x0B,
        0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45,
        0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x50, 0x64, 0x8B, 0x45, 0xFC, 0x89, 0x50, 0x68, 0x8B, 0x45,
        0xFC, 0x66, 0xC7, 0x40, 0x7A, 0x01, 0x00, 0x8B, 0x45, 0xF8, 0xE8, 0x33, 0x03, 0x00, 0x00,
        0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45,
        0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x50, 0x64, 0x8B, 0x45, 0xFC, 0x89, 0x50, 0x68, 0x8B, 0x45,
        0xFC, 0x66, 0xC7, 0x40, 0x7A, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0xE8, 0xF3, 0x02, 0x00, 0x00,
        0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xBA,
        0x01, 0x00, 0x00, 0x00, 0xA3, 0xC8, 0x1C, 0x74, 0x00, 0x31, 0xC9, 0x89, 0x15, 0x68, 0x1D,
        0x74, 0x00, 0x89, 0x0D, 0xCC, 0x1C, 0x74, 0x00, 0x89, 0x0D, 0xD0, 0x1C, 0x74, 0x00, 0x89,
        0xEC, 0x5D, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x81, 0x7D, 0xFC, 0x40, 0x38,
        0x00, 0x00, 0x7C, 0x07, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0xC3, 0x8B, 0x55, 0xFC, 0x8D,
        0x04, 0xD5, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0x01, 0xC0, 0x05, 0x58, 0x3A, 0x74, 0x00,
        0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x80, 0x3D, 0xB1, 0xDA, 0x9E, 0x00, 0x00, 0x74, 0x0A, 0x8B, 0x15, 0x30, 0x43, 0x5C,
        0x00, 0x85, 0xD2, 0x75, 0x02, 0x5A, 0xC3, 0x51, 0x53, 0x52, 0x31, 0xDB, 0x2E, 0xFF, 0x15,
        0x10, 0xF8, 0x58, 0x00, 0x89, 0x1D, 0x30, 0x43, 0x5C, 0x00, 0x89, 0x1D, 0x34, 0x43, 0x5C,
        0x00, 0x5B, 0x59, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x8B, 0x55, 0xF4,
        0x8B, 0x45, 0xF0, 0xE8, 0x09, 0xFF, 0xFF, 0xFF, 0x8B, 0x45, 0xF0, 0x89, 0x45, 0xF8, 0x8B,
        0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x8B, 0x45, 0xF4, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF,
        0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xE8, 0xB2, 0xFF, 0xFF, 0xFF, 0x89,
        0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x74, 0x18, 0x68, 0x00, 0x01, 0x00, 0x00, 0x8B, 0x45,
        0xF8, 0x50, 0x8B, 0x45, 0xFC, 0x83, 0xC0, 0x10, 0x50, 0xE8, 0xA4, 0x03, 0x0D, 0x00, 0x83,
        0xC4, 0x0C, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x31, 0xD2, 0x89, 0x55,
        0xF8, 0x8B, 0x55, 0xF8, 0x8B, 0x45, 0xF4, 0x8D, 0x5D, 0xFC, 0xE8, 0x32, 0xFF, 0xFF, 0xFF,
        0x85, 0xC0, 0x74, 0x08, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0xEB, 0xE6, 0x8B, 0x45, 0xF8,
        0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x31, 0xD2, 0x89, 0x55,
        0xF8, 0x8B, 0x55, 0xF8, 0x8B, 0x45, 0xF4, 0x8D, 0x5D, 0xFC, 0xE8, 0xE2, 0xFE, 0xFF, 0xFF,
        0x85, 0xC0, 0x74, 0x08, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0xEB, 0xE6, 0x8B, 0x45, 0xF8,
        0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x89, 0x45, 0xFC, 0x8D, 0x75, 0xEC,
        0x8D, 0x7D, 0xF4, 0xE8, 0x59, 0x65, 0x04, 0x00, 0x8D, 0x75, 0xEC, 0xA5, 0xA5, 0x8B, 0x45,
        0xFC, 0x8D, 0x55, 0xF4, 0xE8, 0xD9, 0x65, 0x04, 0x00, 0xE8, 0x44, 0x64, 0x04, 0x00, 0x89,
        0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x66, 0x83, 0x3D, 0x0C, 0x65, 0x82, 0x00,
        0x00, 0x75, 0x1B, 0xC6, 0x45, 0xF8, 0x03, 0xA1, 0x54, 0x6D, 0x9E, 0x00, 0x89, 0x45, 0xFC,
        0xBB, 0x08, 0x00, 0x00, 0x00, 0x8D, 0x55, 0xF8, 0x31, 0xC0, 0xE8, 0xF3, 0xED, 0xFF, 0xFF,
        0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
];

/// Direct `call rel32` instructions as `(offset-in-body, target)`.
pub const R612DT_CALLS: [&[(u8, u32)]; 28] = [
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[(17, 0x475870), (38, 0x54D220)],
    &[(31, 0x545E80)],
    &[(14, 0x5669F0), (23, 0x453D30)],
    &[],
    &[(17, 0x5400A0), (27, 0x53FBD0)],
    &[],
    &[],
    &[],
    &[],
    &[(33, 0x545B30), (41, 0x545B30)],
    &[(33, 0x545B30), (41, 0x545B30)],
    &[(40, 0x4A7A60)],
    &[(40, 0x4A7A60)],
    &[],
    &[],
    &[],
    &[(18, 0x415FE0)],
    &[(9, 0x475A70), (39, 0x545E80)],
    &[(25, 0x48E940)],
    &[(25, 0x48EA30)],
    &[(18, 0x510C00), (34, 0x510C90), (39, 0x510B00)],
    &[(40, 0x4FB400)],
];

// ---------------------------------------------------------------------------
// Dump-observed globals (7 values in R612DT_DUMPS order).
// ---------------------------------------------------------------------------

pub const R612DT_58F514: [u32; 7] = [
    0x761A0D80, 0x761A0D80, 0x761A0D80, 0x761A0D80, 0x761A0D80, 0x76730D80, 0x76730D80,
];
pub const R612DT_58F630: [u32; 7] = [
    0x761A08B0, 0x761A08B0, 0x761A08B0, 0x761A08B0, 0x761A08B0, 0x767308B0, 0x767308B0,
];
pub const R612DT_58F810: [u32; 7] = [
    0x76431430, 0x76431430, 0x76431430, 0x76431430, 0x76431430, 0x77671430, 0x77671430,
];
pub const R612DT_5C39A0: [u32; 7] = [0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x1];
pub const R612DT_5C4330: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DT_5C4334: [u32; 7] = [0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x1];
pub const R612DT_5C5F80: [u32; 7] = [
    0x560B04, 0x560B04, 0x560B04, 0x560B04, 0x560B04, 0x560B04, 0x560B04,
];
pub const R612DT_5C5F84: [u32; 7] = [
    0x560B04, 0x560B04, 0x560B04, 0x560B04, 0x560B04, 0x560B04, 0x560B04,
];
pub const R612DT_5C6CE0: [u32; 7] = [
    0x1C7AA0, 0x1E7848, 0x1E7848, 0x1F7830, 0x1E7830, 0x1F7760, 0x1E7770,
];
pub const R612DT_5C6CE4: [u32; 7] = [0xB, 0xB, 0xB, 0xB, 0xB, 0xB, 0xB];
pub const R612DT_5C72AC: [u32; 7] = [
    0xFFCD0000, 0xFFF38000, 0x8000, 0xFFC90000, 0xFFC90000, 0xFFC80000, 0x10000,
];
pub const R612DT_68A228: [u32; 7] = [
    0x52FB840, 0x296B840, 0x2A1B840, 0x298B840, 0x296B840, 0x296B840, 0x28EB840,
];
pub const R612DT_741CC8: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DT_741CCC: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DT_741CD0: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DT_741D68: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DT_821B30: [u32; 7] = [0x16D, 0x16D, 0x16D, 0x16D, 0x16D, 0x167, 0x38];
pub const R612DT_828FE0: [u32; 7] = [0x53A48A0, 0x2A148A0, 0x0, 0x2A348A0, 0x2A148A0, 0x0, 0x0];
pub const R612DT_828FE4: [u32; 7] = [0x53A48A0, 0x2A148A0, 0x0, 0x2A348A0, 0x2A148A0, 0x0, 0x0];
pub const R612DT_829058: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DT_82905C: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DT_9E6D54: [u32; 7] = [0xFE2, 0xF78, 0xF7A, 0x11AF, 0x11AF, 0x918, 0x1650];
pub const R612DT_9E6FC0: [u32; 7] = [
    0x1BEF0000, 0x1BE20000, 0x1BE20000, 0x1BE30000, 0x1BE10000, 0x1C0B0000, 0x19260000,
];
pub const R612DT_82650C: [u16; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R612DT_9EDAB1: [u8; 7] = [1, 1, 1, 1, 1, 1, 1];

/// `f64` bits of the six scale constants, 7 dumps x [5934EB,5934F3,593503,59350B,593513,59351B].
pub const R612DT_SCALE_BITS: [[u64; 6]; 7] = [
    [
        0x3F847AE147AE147B,
        0x3F847AE147AE147B,
        0x3F847AE147AE147B,
        0x3F847AE147AE147B,
        0x3F847AE147AE147B,
        0x3F847AE147AE147B,
    ],
    [
        0x3F847AE147AE147B,
        0x3F847AE147AE147B,
        0x3F847AE147AE147B,
        0x3F847AE147AE147B,
        0x3F847AE147AE147B,
        0x3F847AE147AE147B,
    ],
    [
        0x3F847AE147AE147B,
        0x3F847AE147AE147B,
        0x3F847AE147AE147B,
        0x3F847AE147AE147B,
        0x3F847AE147AE147B,
        0x3F847AE147AE147B,
    ],
    [
        0x3F847AE147AE147B,
        0x3F847AE147AE147B,
        0x3F847AE147AE147B,
        0x3F847AE147AE147B,
        0x3F847AE147AE147B,
        0x3F847AE147AE147B,
    ],
    [
        0x3F847AE147AE147B,
        0x3F847AE147AE147B,
        0x3F847AE147AE147B,
        0x3F847AE147AE147B,
        0x3F847AE147AE147B,
        0x3F847AE147AE147B,
    ],
    [
        0x3F847AE147AE147B,
        0x3F847AE147AE147B,
        0x3F847AE147AE147B,
        0x3F847AE147AE147B,
        0x3F847AE147AE147B,
        0x3F847AE147AE147B,
    ],
    [
        0x3F847AE147AE147B,
        0x3F847AE147AE147B,
        0x3F847AE147AE147B,
        0x3F847AE147AE147B,
        0x3F847AE147AE147B,
        0x3F847AE147AE147B,
    ],
];

/// Motion tables 0x67EAC0/C4/C8, 10 entries of stride 12 bytes per dump.
pub const R612DT_67EAC0: [[i32; 10]; 7] = [
    [1, 1, 1, 1, 50, 34, 75, 34, 67, 67],
    [1, 1, 1, 1, 50, 34, 75, 34, 67, 67],
    [1, 1, 1, 1, 50, 34, 75, 34, 67, 67],
    [1, 1, 1, 1, 50, 34, 75, 34, 67, 67],
    [1, 1, 1, 1, 50, 34, 75, 34, 67, 67],
    [1, 1, 1, 1, 50, 34, 75, 34, 67, 67],
    [1, 1, 1, 1, 50, 34, 75, 34, 67, 67],
];
pub const R612DT_67EAC4: [[i32; 10]; 7] = [
    [26, 51, 17, 99, 75, 50, 99, 50, 83, 83],
    [26, 51, 17, 99, 75, 50, 99, 50, 83, 83],
    [26, 51, 17, 99, 75, 50, 99, 50, 83, 83],
    [26, 51, 17, 99, 75, 50, 99, 50, 83, 83],
    [26, 51, 17, 99, 75, 50, 99, 50, 83, 83],
    [26, 51, 17, 99, 75, 50, 99, 50, 83, 83],
    [26, 51, 17, 99, 75, 50, 99, 50, 83, 83],
];
pub const R612DT_67EAC8: [[i32; 10]; 7] = [
    [99, 99, 33, 99, 99, 66, 99, 66, 99, 99],
    [99, 99, 33, 99, 99, 66, 99, 66, 99, 99],
    [99, 99, 33, 99, 99, 66, 99, 66, 99, 99],
    [99, 99, 33, 99, 99, 66, 99, 66, 99, 99],
    [99, 99, 33, 99, 99, 66, 99, 66, 99, 99],
    [99, 99, 33, 99, 99, 66, 99, 66, 99, 99],
    [99, 99, 33, 99, 99, 66, 99, 66, 99, 99],
];

/// 0x5B9414 track-name pointer table (7 dumps) and the strings it points at.
pub const R612DT_TRACK_PTRS: [[u32; 8]; 7] = [
    [
        0x5989F5, 0x5989FA, 0x5989FF, 0x598A04, 0x598A09, 0x598A0E, 0x598A11, 0x598A16,
    ],
    [
        0x5989F5, 0x5989FA, 0x5989FF, 0x598A04, 0x598A09, 0x598A0E, 0x598A11, 0x598A16,
    ],
    [
        0x5989F5, 0x5989FA, 0x5989FF, 0x598A04, 0x598A09, 0x598A0E, 0x598A11, 0x598A16,
    ],
    [
        0x5989F5, 0x5989FA, 0x5989FF, 0x598A04, 0x598A09, 0x598A0E, 0x598A11, 0x598A16,
    ],
    [
        0x5989F5, 0x5989FA, 0x5989FF, 0x598A04, 0x598A09, 0x598A0E, 0x598A11, 0x598A16,
    ],
    [
        0x5989F5, 0x5989FA, 0x5989FF, 0x598A04, 0x598A09, 0x598A0E, 0x598A11, 0x598A16,
    ],
    [
        0x5989F5, 0x5989FA, 0x5989FF, 0x598A04, 0x598A09, 0x598A0E, 0x598A11, 0x598A16,
    ],
];
pub const R612DT_TRACK_NAMES: [&str; 8] =
    ["hill", "germ", "cost", "park", "fran", "uk", "snow", "gt1"];
pub const R612DT_59898D_FMT: &[u8] = b"%s\0";

/// 0x9F0038 records: first zero dword index, record 0 value, first six record pointers.
pub const R612DT_9F0038_FIRST_ZERO: [i32; 7] = [8, 8, 8, 8, 8, 1, 8];
pub const R612DT_9F0038_REC0: [u32; 7] = [
    0x634EA28, 0x39C69C8, 0x3A76D58, 0x39DEA28, 0x39C5490, 0x68714C8, 0x39469C8,
];
pub const R612DT_9F0038_HEAD0: [[u32; 6]; 7] = [
    [
        0x634EA28, 0x63EEEB0, 0x6400028, 0x6529258, 0x6530738, 0x6582B98,
    ],
    [
        0x39C69C8, 0x3A66E50, 0x3A76D60, 0x3B9FF90, 0x3BA7470, 0x3BF98D0,
    ],
    [
        0x3A76D58, 0x3B171E0, 0x3B293C0, 0x3C525F0, 0x3C59AD0, 0x3CABF30,
    ],
    [
        0x39DEA28, 0x3A7EEB0, 0x3A90028, 0x3BB9258, 0x3BC0738, 0x3C12B98,
    ],
    [
        0x39C5490, 0x3A65918, 0x3A76A90, 0x3B9FCC0, 0x3BA71A0, 0x3BF9600,
    ],
    [0x68714C8, 0x0, 0x0, 0x0, 0x0, 0x0],
    [
        0x39469C8, 0x39E6E50, 0x39F7FC8, 0x3B211F8, 0x3B286D8, 0x3B7AB38,
    ],
];

/// dword array pointed to by 0x5C6CE0 (11 entries per dump; limit 0x5C6CE4=11).
pub const R612DT_5C6CE0_ENTRIES: [[u32; 11]; 7] = [
    [
        0x3B8, 0x3BC, 0x3C0, 0x3C8, 0x3CC, 0x3D0, 0x3D4, 0x3D8, 0x3DC, 0x3E0, 0x0,
    ],
    [
        0xF8, 0x100, 0x104, 0x1A0, 0x1A4, 0x1A8, 0x1AC, 0x1B0, 0x1B4, 0x1B8, 0x0,
    ],
    [
        0x100, 0x108, 0x10C, 0x198, 0x19C, 0x1A0, 0x1A4, 0x1A8, 0x1AC, 0x1B0, 0x0,
    ],
    [
        0x190, 0x198, 0x19C, 0x1A0, 0x1A4, 0x1A8, 0x1AC, 0x1B0, 0x1B4, 0x1B8, 0x0,
    ],
    [
        0x198, 0x1A0, 0x1A4, 0x1B4, 0x1B8, 0x1BC, 0x1C0, 0x1C4, 0x1C8, 0x1CC, 0x0,
    ],
    [
        0x304, 0x2E8, 0x314, 0x188, 0x18C, 0x190, 0x194, 0x198, 0x19C, 0x1A0, 0x0,
    ],
    [
        0x328, 0x344, 0x2B8, 0x184, 0x188, 0x18C, 0x190, 0x194, 0x198, 0x19C, 0x0,
    ],
];

/// First byte at 0x560B04: both [0x5C5F80]/[0x5C5F84] point here (0xC3 = ret).
pub const R612DT_560B04_BYTE: [u8; 7] = [195, 195, 195, 195, 195, 195, 195];
/// MZ magic at the pointer stored in hModule 0x9E6FC0.
pub const R612DT_9E6FC0_MZ: [u16; 7] = [0x5A4D, 0x5A4D, 0x5A4D, 0x5A4D, 0x5A4D, 0x5A4D, 0x5A4D];
/// Strings at the two addresses 4F7A60 loads into ebp/ebx before calling 0x5669F0.
pub const R612DT_59A710_SECTION: &[u8] = b"NFS4\0";
pub const R612DT_59A744_KEY: &[u8] = b"NoErrorReporting\0";

/// Decode the `call rel32` target stored at `off` in a dumped body.
pub fn r612dt_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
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

fn r612dt_rd32(obj: &[u8], off: usize) -> u32 {
    u32::from_le_bytes(obj[off..off + 4].try_into().unwrap())
}

fn r612dt_wr32(obj: &mut [u8], off: usize, v: u32) {
    obj[off..off + 4].copy_from_slice(&v.to_le_bytes());
}

fn r612dt_wr16(obj: &mut [u8], off: usize, v: u16) {
    obj[off..off + 2].copy_from_slice(&v.to_le_bytes());
}

// --- six i32-table * f64-scale -> f32 helpers (x87 fild/fmul/fstp/fld) -----

/// `sub_451BB0` @ 0x00451BB0: `idx = dword[a1+0x60]`; `fild table_67EAC8[3*idx]`,
/// `fmul f64[0x5934EB]`, `fstp/fld dword` -> returns that `f32`.
pub fn r612dt_451bb0(obj: &[u8], table_67eac8: &[i32; 10], scale: f64) -> f32 {
    let idx = r612dt_rd32(obj, 0x60) as usize;
    (table_67eac8[idx] as f64 * scale) as f32
}

/// `sub_451BF0` @ 0x00451BF0: field +0x64, table 0x67EAC0, scale 0x5934F3.
pub fn r612dt_451bf0(obj: &[u8], table_67eac0: &[i32; 10], scale: f64) -> f32 {
    let idx = r612dt_rd32(obj, 0x64) as usize;
    (table_67eac0[idx] as f64 * scale) as f32
}

/// `sub_451C70` @ 0x00451C70: field +0x64, table 0x67EAC8, scale 0x593503.
pub fn r612dt_451c70(obj: &[u8], table_67eac8: &[i32; 10], scale: f64) -> f32 {
    let idx = r612dt_rd32(obj, 0x64) as usize;
    (table_67eac8[idx] as f64 * scale) as f32
}

/// `sub_451CB0` @ 0x00451CB0: field +0x68, table 0x67EAC0, scale 0x59350B.
pub fn r612dt_451cb0(obj: &[u8], table_67eac0: &[i32; 10], scale: f64) -> f32 {
    let idx = r612dt_rd32(obj, 0x68) as usize;
    (table_67eac0[idx] as f64 * scale) as f32
}

/// `sub_451CF0` @ 0x00451CF0: field +0x68, table 0x67EAC4, scale 0x593513.
pub fn r612dt_451cf0(obj: &[u8], table_67eac4: &[i32; 10], scale: f64) -> f32 {
    let idx = r612dt_rd32(obj, 0x68) as usize;
    (table_67eac4[idx] as f64 * scale) as f32
}

/// `sub_451D30` @ 0x00451D30: field +0x68, table 0x67EAC8, scale 0x59351B.
pub fn r612dt_451d30(obj: &[u8], table_67eac8: &[i32; 10], scale: f64) -> f32 {
    let idx = r612dt_rd32(obj, 0x68) as usize;
    (table_67eac8[idx] as f64 * scale) as f32
}

// --- sub_4758C0 ------------------------------------------------------------

/// `sub_475870` @ 0x00475870: byte-reverses the 4-byte value at `a1`
/// (`dst[3-i] = src[i]`), i.e. `bswap`.
pub fn r612dt_475870_bswap32(v: u32) -> u32 {
    v.swap_bytes()
}

/// `sub_4758C0` @ 0x004758C0: `local = a2; sub_475870(&local);
/// fwrite_(&local, 4, 1, a1)` (direct call 0x54D220 with eax=&local, edx=4,
/// ebx=1, ecx=a1); returns the callee EAX.
pub fn r612dt_4758c0(
    stream: u32,
    value: u32,
    convert: impl FnOnce(&mut u32),
    write: impl FnOnce(&u32, u32, u32, u32) -> i32,
) -> i32 {
    let mut local = value;
    convert(&mut local);
    write(&local, 4, 1, stream)
}

// --- sub_4B7040 ------------------------------------------------------------

pub const R612DT_4B7040_BUF: u32 = 0x0074_1A70;
pub const R612DT_4B7040_FMT_ADDR: u32 = 0x0059_898D;
pub const R612DT_4B7040_TABLE: u32 = 0x005B_9414;

/// `sub_4B7040` @ 0x004B7040: `sprintf_(&unk_741A70, "%s", off_5B9414[a1])`;
/// returns `&unk_741A70` (the sprintf EAX is discarded).
pub fn r612dt_4b7040(
    index: usize,
    names: &[&str; 8],
    sprintf: impl FnOnce(u32, &[u8], &str) -> i32,
) -> u32 {
    let _ = sprintf(R612DT_4B7040_BUF, R612DT_59898D_FMT, names[index]);
    R612DT_4B7040_BUF
}

// --- sub_4F7A60 ------------------------------------------------------------

pub const R612DT_4F7A60_SECTION_ADDR: u32 = 0x0059_A710;
pub const R612DT_4F7A60_KEY_ADDR: u32 = 0x0059_A744;
pub const R612DT_4F7A60_FLAG: u32 = 0x005C_39A0;

/// `sub_4F7A60` @ 0x004F7A60: sets `ebp=0x59A710 ("NFS4")`, `ebx=0x59A744
/// ("NoErrorReporting")`, `edx=0` and calls `sub_5669F0`; that callee's real
/// argument registers are `a1@ebx, a2@ebp` and it returns
/// `GetPrivateProfileIntA("NFS4", "NoErrorReporting", default, 0x825710)`.
/// If the result is non-zero: `sub_453D30()`, then `SetErrorMode(2)` via IAT
/// slot 0x58F630, and that value becomes the result.  Finally stores 1 into
/// `dword_5C39A0` and returns the result.
pub fn r612dt_4f7a60(
    probe: impl FnOnce(u32, u32) -> u32,
    cleanup: impl FnOnce(),
    set_error_mode: impl FnOnce(u32) -> u32,
    flag_5c39a0: &mut u32,
) -> u32 {
    let mut result = probe(R612DT_4F7A60_KEY_ADDR, R612DT_4F7A60_SECTION_ADDR);
    if result != 0 {
        cleanup();
        result = set_error_mode(2);
    }
    *flag_5c39a0 = 1;
    result
}

// --- sub_52E5A0 ------------------------------------------------------------

/// `sub_52E5A0` @ 0x0052E5A0: signed `cmp dword_821B30, a1; jge`; when
/// `total >= a1` returns `(total - a1 - 1) / a2` via `idiv` (signed),
/// otherwise `-1`.  `a1` is EAX, `a2` is EDX at entry.
pub fn r612dt_52e5a0(total: i32, a1: i32, a2: i32) -> i32 {
    if total >= a1 {
        total.wrapping_sub(a1).wrapping_sub(1) / a2
    } else {
        -1
    }
}

// --- sub_541800 ------------------------------------------------------------

/// `sub_541800` @ 0x00541800: `sub_5400A0(1, 1)`, `sub_53FBD0(1)`, then
/// returns the saved `a1` (the `inc` at 0x29 only touches the dead stack copy
/// at `[ebp-4]` after EAX was loaded).
pub fn r612dt_541800(a1: u32, first: impl FnOnce(u32, u32), second: impl FnOnce(u32)) -> u32 {
    first(1, 1);
    second(1);
    a1
}

// --- sub_549068 ------------------------------------------------------------

/// `sub_549068` @ 0x00549068: `h = dword_9E6FC0`; when non-null calls
/// `FreeLibrary(h)` through IAT slot 0x58F514; stores 0 into 0x9E6FC0 and
/// returns 0 in both paths.
pub fn r612dt_549068(hmodule_9e6fc0: &mut u32, free_library: impl FnOnce(u32)) -> i32 {
    let h = *hmodule_9e6fc0;
    if h != 0 {
        free_library(h);
    }
    *hmodule_9e6fc0 = 0;
    0
}

// --- sub_556840 ------------------------------------------------------------

/// `sub_556840` @ 0x00556840: `dst = eax`, `a2 = edx`.  Eight iterations:
/// writes eight dwords equal to `dword_5C72AC` at `dst..dst+0x1c`, then
/// advances `dst` by `4*a2` (`shl ebx,2`).  Returns the final `dst`.
pub fn r612dt_556840(dst: u32, a2: i32, fill_5c72ac: u32, mut write: impl FnMut(u32, u32)) -> u32 {
    let step = (a2 as u32).wrapping_mul(4);
    let mut p = dst;
    for _ in 0..8 {
        for k in 0..8u32 {
            write(p.wrapping_add(4 * k), fill_5c72ac);
        }
        p = p.wrapping_add(step);
    }
    p
}

// --- sub_563A90 ------------------------------------------------------------

/// `sub_563A90` @ 0x00563A90: scans 64 records of 12 bytes at 0x9F0038.
/// If the first dword is 0 returns 0; otherwise returns the first index
/// `i` in 1..64 whose first dword is 0.  After index 63 (offset 0x2FC) the
/// loop adds 12, sees 0x300 >= 0x300 and returns -9 (0xFFFFFFF7) without
/// reading record 64.
pub fn r612dt_563a90(table: &[[u32; 3]; 64]) -> i32 {
    if table[0][0] == 0 {
        return 0;
    }
    for i in 1..64 {
        if table[i][0] == 0 {
            return i as i32;
        }
    }
    -9
}

// --- sub_56977C ------------------------------------------------------------

/// `sub_56977C` @ 0x0056977C: `edx = eax` (index); calls `[0x5C5F80]`; when
/// `0 < index < dword_5C6CE4` clears `dword[dword_5C6CE0 + 4*index]`;
/// then calls `[0x5C5F84]`.  Both slots hold 0x00560B04 in 7/7 dumps, whose
/// first byte is 0xC3 (`ret`), so both calls are no-ops.
pub fn r612dt_56977c(
    index: i32,
    limit: i32,
    lock: impl FnOnce(),
    zero: impl FnOnce(u32),
    unlock: impl FnOnce(),
) {
    lock();
    if index > 0 && index < limit {
        zero(index as u32);
    }
    unlock();
}

// --- sub_487CB0 / sub_487CF0 ----------------------------------------------

/// `sub_487CB0` @ 0x00487CB0: when `dword[a1+4] != 0 && dword[a1+8] != 0`
/// calls `sub_545B30(eax=dword[a1+4])`; always calls `sub_545B30(eax=a1)`
/// afterwards and returns the second call's EAX.  (`sub_545B30` only takes
/// EAX; the incoming ECX=a2 is saved/ignored by it.)
pub fn r612dt_487cb0(
    a1: u32,
    _a2: u32,
    obj: &[u8],
    mut callee_545b30: impl FnMut(u32) -> i32,
) -> i32 {
    let field4 = r612dt_rd32(obj, 4);
    let field8 = r612dt_rd32(obj, 8);
    if field4 != 0 && field8 != 0 {
        callee_545b30(field4);
    }
    callee_545b30(a1)
}

/// `sub_487CF0` @ 0x00487CF0: same shape as `sub_487CB0`, but the second
/// test is `byte[a1+8] & 1 != 0` (`test byte ptr [eax+8], 1`).
pub fn r612dt_487cf0(
    a1: u32,
    _a2: u32,
    obj: &[u8],
    mut callee_545b30: impl FnMut(u32) -> i32,
) -> i32 {
    let field4 = r612dt_rd32(obj, 4);
    if field4 != 0 && (obj[8] & 1) != 0 {
        callee_545b30(field4);
    }
    callee_545b30(a1)
}

// --- sub_4A7700 / sub_4A7740 ----------------------------------------------

/// `sub_4A7700` @ 0x004A7700: `dword[a1+0x68] = dword[a1+0x64]`;
/// `word[a1+0x7a] = 1`; then calls `sub_4A7A60` with EAX=a1 and ECX
/// unchanged (Hex-Rays renders the callee's second arg as a1 because callers
/// keep ECX==a1; the body never writes ECX).  Returns the callee EAX.
pub fn r612dt_4a7700(
    a1: u32,
    ecx_in: u32,
    obj: &mut [u8],
    callee_4a7a60: impl FnOnce(u32, u32) -> i32,
) -> i32 {
    let v = r612dt_rd32(obj, 0x64);
    r612dt_wr32(obj, 0x68, v);
    r612dt_wr16(obj, 0x7a, 1);
    callee_4a7a60(a1, ecx_in)
}

/// `sub_4A7740` @ 0x004A7740: identical to `sub_4A7700` except
/// `word[a1+0x7a] = 0`.
pub fn r612dt_4a7740(
    a1: u32,
    ecx_in: u32,
    obj: &mut [u8],
    callee_4a7a60: impl FnOnce(u32, u32) -> i32,
) -> i32 {
    let v = r612dt_rd32(obj, 0x64);
    r612dt_wr32(obj, 0x68, v);
    r612dt_wr16(obj, 0x7a, 0);
    callee_4a7a60(a1, ecx_in)
}

// --- sub_4C1530 ------------------------------------------------------------

/// `sub_4C1530` @ 0x004C1530: stores a1 into 0x741CC8, 1 into 0x741D68,
/// 0 into 0x741CCC and 0 into 0x741CD0; returns a1.
pub fn r612dt_4c1530(
    a1: u32,
    dword_741cc8: &mut u32,
    dword_741d68: &mut u32,
    dword_741ccc: &mut u32,
    dword_741cd0: &mut u32,
) -> u32 {
    *dword_741cc8 = a1;
    *dword_741d68 = 1;
    *dword_741ccc = 0;
    *dword_741cd0 = 0;
    a1
}

// --- sub_4C65A0 ------------------------------------------------------------

pub const R612DT_4C65A0_BASE: u32 = 0x0074_3A58;
pub const R612DT_4C65A0_LIMIT: i32 = 14400;

/// `sub_4C65A0` @ 0x004C65A0: signed `cmp a1, 14400; jl`; below the limit
/// returns `0x743A58 + 18*a1` (`lea eax,[edx*8]; add eax,edx; add eax,eax`),
/// otherwise null.
pub fn r612dt_4c65a0(a1: i32) -> u32 {
    if a1 < R612DT_4C65A0_LIMIT {
        R612DT_4C65A0_BASE.wrapping_add((a1 as u32).wrapping_mul(18))
    } else {
        0
    }
}

// --- sub_54F300 ------------------------------------------------------------

/// `sub_54F300` @ 0x0054F300: if `byte_9EDAB1 != 0 && dword_5C4330 != 0`:
/// `UnhookWindowsHookEx(dword_5C4330)` via IAT 0x58F810, then zeroes
/// 0x5C4330 and 0x5C4334 and returns the API result.  Otherwise EAX is
/// untouched (modelled as `None`).
pub fn r612dt_54f300(
    flag_9edab1: u8,
    hook_5c4330: &mut u32,
    dword_5c4334: &mut u32,
    unhook: impl FnOnce(u32) -> u32,
) -> Option<u32> {
    if flag_9edab1 != 0 && *hook_5c4330 != 0 {
        let result = unhook(*hook_5c4330);
        *hook_5c4330 = 0;
        *dword_5c4334 = 0;
        Some(result)
    } else {
        None
    }
}

// --- sub_4160C0 ------------------------------------------------------------

/// `sub_4160C0` @ 0x004160C0: calls `sub_415FE0(a1, a2)`; returns a2 (the
/// two post-increments are on dead stack copies loaded after EAX was set).
pub fn r612dt_4160c0(a1: u32, a2: u32, callee_415fe0: impl FnOnce(u32, u32)) -> u32 {
    callee_415fe0(a1, a2);
    a2
}

// --- sub_475AB0 ------------------------------------------------------------

pub const R612DT_475AB0_CAP: u32 = 0x100;

/// `sub_475AB0` @ 0x00475AB0: `r = sub_475A70()` (returns dword_68A228);
/// when non-zero returns `sprintf_(r + 0x10, a1, 0x100)`, otherwise 0.
pub fn r612dt_475ab0(
    format_a1: u32,
    acquire: impl FnOnce() -> u32,
    sprintf: impl FnOnce(u32, u32, u32) -> i32,
) -> i32 {
    let result = acquire();
    if result != 0 {
        sprintf(result.wrapping_add(0x10), format_a1, R612DT_475AB0_CAP)
    } else {
        result as i32
    }
}

// --- sub_48E9F0 / sub_48EB30 ----------------------------------------------

/// `sub_48E9F0` @ 0x0048E9F0: `i = 0`; while `sub_48E940(a1, i, a2, &v) != 0`
/// increment i; returns i.  Args: EAX=a1, EDX=i, ECX=a2, EBX=&v.
pub fn r612dt_48e9f0(
    a1: u32,
    a2: u32,
    mut step_48e940: impl FnMut(u32, i32, u32, &mut u32) -> u32,
) -> i32 {
    let mut i = 0i32;
    loop {
        let mut out = 0u32;
        if step_48e940(a1, i, a2, &mut out) == 0 {
            return i;
        }
        i += 1;
    }
}

/// `sub_48EB30` @ 0x0048EB30: identical loop calling `sub_48EA30`.
pub fn r612dt_48eb30(
    a1: u32,
    a2: u32,
    mut step_48ea30: impl FnMut(u32, i32, u32, &mut u32) -> u32,
) -> i32 {
    let mut i = 0i32;
    loop {
        let mut out = 0u32;
        if step_48ea30(a1, i, a2, &mut out) == 0 {
            return i;
        }
        i += 1;
    }
}

// --- sub_4CA690 ------------------------------------------------------------

/// `sub_4CA690` @ 0x004CA690: `sub_510C00(&snapshot)` fills a 2-dword
/// snapshot (copied by two `movsd`); `sub_510C90(eax=a1, edx=&snapshot)`
/// produces the result; `sub_510B00()` clears the snapshot globals; the
/// result of 0x510C90 remains in EAX and is returned.
pub fn r612dt_4ca690(
    a1: u32,
    snapshot: impl FnOnce() -> (u32, u32),
    process_510c90: impl FnOnce(u32, u32, u32) -> i32,
    reset_510b00: impl FnOnce(),
) -> i32 {
    let snap = snapshot();
    let result = process_510c90(a1, snap.0, snap.1);
    reset_510b00();
    result
}

// --- sub_4FC5E0 ------------------------------------------------------------

/// `sub_4FC5E0` @ 0x004FC5E0 (`__thiscall`, this=ECX): when `word_82650C == 0`
/// builds an 8-byte stack record at `[ebp-8]`: byte 0 = 3, bytes 1..4 are
/// NOT written (uninitialised stack), dword at +4 = `dword_9E6D54`; calls
/// `sub_4FB400(eax=0, edx=&record, ecx=this, ebx=8)`.
pub fn r612dt_4fc5e0(
    this_ecx: u32,
    word_82650c: u16,
    dword_9e6d54: u32,
    stack: &mut [u8; 8],
    submit_4fb400: impl FnOnce(u32, &[u8; 8], u32, u32),
) {
    if word_82650c == 0 {
        stack[0] = 3;
        stack[4..8].copy_from_slice(&dword_9e6d54.to_le_bytes());
        submit_4fb400(0, &*stack, this_ecx, 8);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r612dt_fnv64(data: &[u8]) -> u64 {
        let mut h = 0xCBF2_9CE4_8422_2325u64;
        for &b in data {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    #[test]
    fn r612dt_code_bytes_pin_and_calls_match_dump_facts() {
        assert_eq!(R612DT_DUMPS.len(), 7);
        assert_eq!(R612DT_EAS.len(), 28);
        assert_eq!(R612DT_SIZES.len(), 28);
        assert_eq!(R612DT_CODE.len(), 28);
        assert_eq!(R612DT_CALLS.len(), 28);
        assert_eq!(R612DT_EAS[0], 0x0045_1BB0);
        assert_eq!(R612DT_SIZES[0], 49);
        assert_eq!(R612DT_EAS[27], 0x004F_C5E0);
        assert_eq!(R612DT_SIZES[27], 51);
        let mut calls = 0usize;
        for i in 0..28 {
            assert_eq!(R612DT_CODE[i].len(), R612DT_SIZES[i] as usize, "size {i}");
            assert_eq!(
                r612dt_fnv64(R612DT_CODE[i]),
                R612DT_CODE_FNV64[i],
                "fnv {i}"
            );
            assert_eq!(R612DT_CODE_SHA256[i].len(), 64);
            for &(off, target) in R612DT_CALLS[i] {
                assert_eq!(
                    r612dt_call_target(R612DT_CODE[i], R612DT_EAS[i], off as usize),
                    Some(target),
                    "EA {:#x} call at +{}",
                    R612DT_EAS[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 22);
        assert_eq!(
            R612DT_CODE_SHA256[0],
            "5e1b327849484ae9c8e2fe5331cbafdcfc9e2143a8e69ad3f846b516bb23ad7a"
        );
    }

    #[test]
    fn r612dt_451bb0_family_scales_table_entries_by_object_fields() {
        for dump in 0..7 {
            for j in 0..6 {
                assert_eq!(R612DT_SCALE_BITS[dump][j], 0x3F84_7AE1_47AE_147B);
                assert_eq!(f64::from_bits(R612DT_SCALE_BITS[dump][j]), 0.01);
            }
            let s = |j: usize| f64::from_bits(R612DT_SCALE_BITS[dump][j]);
            for idx in 0..10usize {
                let mut obj = [0u8; 0x70];
                let field = idx as u32;
                obj[0x60..0x64].copy_from_slice(&field.to_le_bytes());
                obj[0x64..0x68].copy_from_slice(&field.to_le_bytes());
                obj[0x68..0x6C].copy_from_slice(&field.to_le_bytes());
                let t0 = &R612DT_67EAC0[dump];
                let t4 = &R612DT_67EAC4[dump];
                let t8 = &R612DT_67EAC8[dump];
                assert_eq!(
                    r612dt_451bb0(&obj, t8, s(0)),
                    (t8[idx] as f64 * s(0)) as f32
                );
                assert_eq!(
                    r612dt_451bf0(&obj, t0, s(1)),
                    (t0[idx] as f64 * s(1)) as f32
                );
                assert_eq!(
                    r612dt_451c70(&obj, t8, s(2)),
                    (t8[idx] as f64 * s(2)) as f32
                );
                assert_eq!(
                    r612dt_451cb0(&obj, t0, s(3)),
                    (t0[idx] as f64 * s(3)) as f32
                );
                assert_eq!(
                    r612dt_451cf0(&obj, t4, s(4)),
                    (t4[idx] as f64 * s(4)) as f32
                );
                assert_eq!(
                    r612dt_451d30(&obj, t8, s(5)),
                    (t8[idx] as f64 * s(5)) as f32
                );
            }
        }
        for dump in 1..7 {
            assert_eq!(R612DT_67EAC0[dump], R612DT_67EAC0[0]);
            assert_eq!(R612DT_67EAC4[dump], R612DT_67EAC4[0]);
            assert_eq!(R612DT_67EAC8[dump], R612DT_67EAC8[0]);
        }
        assert_eq!(R612DT_67EAC8[0][0], 99);
        assert_eq!(R612DT_67EAC0[0][4], 50);
        assert_eq!(R612DT_67EAC4[0][0], 26);
        assert_eq!(
            r612dt_451bb0(&[0u8; 0x70], &R612DT_67EAC8[0], 0.01),
            (99i32 as f64 * 0.01) as f32
        );
    }

    #[test]
    fn r612dt_4758c0_byte_reverses_then_writes_four_bytes() {
        assert_eq!(R612DT_CALLS[6], &[(17, 0x0047_5870), (38, 0x0054_D220)]);
        assert_eq!(r612dt_475870_bswap32(0x1122_3344), 0x4433_2211);
        let mut seen = None;
        let ret = r612dt_4758c0(
            0xCAFE_0001,
            0x1122_3344,
            |v| *v = r612dt_475870_bswap32(*v),
            |buf, size, count, stream| {
                seen = Some((*buf, size, count, stream));
                4
            },
        );
        assert_eq!(ret, 4);
        assert_eq!(seen, Some((0x4433_2211, 4, 1, 0xCAFE_0001)));
    }

    #[test]
    fn r612dt_4b7040_sprintf_formats_track_name_into_741a70() {
        assert_eq!(R612DT_CALLS[7], &[(31, 0x0054_5E80)]);
        assert_eq!(
            R612DT_TRACK_NAMES,
            ["hill", "germ", "cost", "park", "fran", "uk", "snow", "gt1"]
        );
        assert_eq!(
            R612DT_TRACK_PTRS[0],
            [
                0x0059_89F5,
                0x0059_89FA,
                0x0059_89FF,
                0x0059_8A04,
                0x0059_8A09,
                0x0059_8A0E,
                0x0059_8A11,
                0x0059_8A16
            ]
        );
        for dump in 1..7 {
            assert_eq!(R612DT_TRACK_PTRS[dump], R612DT_TRACK_PTRS[0]);
        }
        assert_eq!(R612DT_59898D_FMT, b"%s\0");
        for i in 0..8 {
            let mut seen: Option<(u32, Vec<u8>, String)> = None;
            let ret = r612dt_4b7040(i, &R612DT_TRACK_NAMES, |buf, fmt, name| {
                seen = Some((buf, fmt.to_vec(), name.to_string()));
                3
            });
            assert_eq!(ret, R612DT_4B7040_BUF);
            assert_eq!(ret, 0x0074_1A70);
            assert_eq!(
                seen,
                Some((
                    R612DT_4B7040_BUF,
                    b"%s\0".to_vec(),
                    R612DT_TRACK_NAMES[i].to_string()
                ))
            );
        }
    }

    #[test]
    fn r612dt_4f7a60_probes_ini_key_then_sets_error_mode_and_flag() {
        assert_eq!(R612DT_CALLS[8], &[(14, 0x0056_69F0), (23, 0x0045_3D30)]);
        assert_eq!(R612DT_59A710_SECTION, b"NFS4\0");
        assert_eq!(R612DT_59A744_KEY, b"NoErrorReporting\0");
        assert_eq!(R612DT_5C39A0, [1; 7]);
        assert_eq!(
            R612DT_58F630,
            [
                0x761A_08B0,
                0x761A_08B0,
                0x761A_08B0,
                0x761A_08B0,
                0x761A_08B0,
                0x7673_08B0,
                0x7673_08B0
            ]
        );
        let log = std::cell::RefCell::new(Vec::<(&'static str, u32, u32)>::new());
        let mut flag = 0u32;
        let ret = r612dt_4f7a60(
            |key, section| {
                log.borrow_mut().push(("probe", key, section));
                0
            },
            || log.borrow_mut().push(("cleanup", 0, 0)),
            |mode| {
                log.borrow_mut().push(("error_mode", mode, 0));
                7
            },
            &mut flag,
        );
        assert_eq!(ret, 0);
        assert_eq!(flag, 1);
        assert_eq!(*log.borrow(), vec![("probe", 0x0059_A744, 0x0059_A710)]);
        let log = std::cell::RefCell::new(Vec::<(&'static str, u32, u32)>::new());
        let mut flag = 0u32;
        let ret = r612dt_4f7a60(
            |_, _| {
                log.borrow_mut().push(("probe", 0, 0));
                5
            },
            || log.borrow_mut().push(("cleanup", 0, 0)),
            |mode| {
                log.borrow_mut().push(("error_mode", mode, 0));
                9
            },
            &mut flag,
        );
        assert_eq!(ret, 9);
        assert_eq!(flag, 1);
        assert_eq!(
            *log.borrow(),
            vec![("probe", 0, 0), ("cleanup", 0, 0), ("error_mode", 2, 0)]
        );
    }

    #[test]
    fn r612dt_52e5a0_signed_quotient_or_minus_one() {
        assert_eq!(R612DT_821B30, [365, 365, 365, 365, 365, 359, 56]);
        for &total in &R612DT_821B30 {
            let t = total as i32;
            let expected = if t >= 100 { (t - 100 - 1) / 3 } else { -1 };
            assert_eq!(r612dt_52e5a0(t, 100, 3), expected);
        }
        assert_eq!(r612dt_52e5a0(365, 100, 3), 88);
        assert_eq!(r612dt_52e5a0(56, 100, 3), -1);
        assert_eq!(r612dt_52e5a0(100, 101, 3), -1);
        assert_eq!(r612dt_52e5a0(101, 100, 3), 0);
        assert_eq!(r612dt_52e5a0(104, 100, 3), 1);
        assert_eq!(r612dt_52e5a0(-1, -5, 2), 1);
    }

    #[test]
    fn r612dt_541800_calls_5400a0_and_53fbd0_then_returns_a1() {
        assert_eq!(R612DT_CALLS[10], &[(17, 0x0054_00A0), (27, 0x0053_FBD0)]);
        let log = std::cell::RefCell::new(Vec::<(&'static str, u32, u32)>::new());
        let ret = r612dt_541800(
            0x1234_5678,
            |a, b| log.borrow_mut().push(("first", a, b)),
            |a| log.borrow_mut().push(("second", a, 0)),
        );
        assert_eq!(ret, 0x1234_5678);
        assert_eq!(*log.borrow(), vec![("first", 1, 1), ("second", 1, 0)]);
    }

    #[test]
    fn r612dt_549068_frees_hmodule_when_nonzero_and_zeroes_slot() {
        assert_eq!(R612DT_9E6FC0_MZ, [0x5A4D; 7]);
        for &h in &R612DT_9E6FC0 {
            assert_ne!(h, 0);
            let mut slot = h;
            let mut freed = None;
            let ret = r612dt_549068(&mut slot, |p| freed = Some(p));
            assert_eq!(ret, 0);
            assert_eq!(slot, 0);
            assert_eq!(freed, Some(h));
        }
        let mut slot = 0u32;
        let mut called = 0;
        assert_eq!(r612dt_549068(&mut slot, |_| called += 1), 0);
        assert_eq!(called, 0);
        assert_eq!(slot, 0);
        assert_eq!(
            R612DT_58F514,
            [
                0x761A_0D80,
                0x761A_0D80,
                0x761A_0D80,
                0x761A_0D80,
                0x761A_0D80,
                0x7673_0D80,
                0x7673_0D80
            ]
        );
    }

    #[test]
    fn r612dt_556840_fills_eight_rows_of_eight_dwords_with_5c72ac() {
        for dump in 0..7 {
            let fill = R612DT_5C72AC[dump];
            let mut writes = Vec::new();
            let ret = r612dt_556840(0x1000, 3, fill, |addr, val| writes.push((addr, val)));
            assert_eq!(ret, 0x1000 + 8 * 12);
            assert_eq!(writes.len(), 64);
            for row in 0..8u32 {
                for k in 0..8u32 {
                    let idx = (row * 8 + k) as usize;
                    assert_eq!(writes[idx], (0x1000 + row * 12 + k * 4, fill));
                }
            }
        }
        let mut writes = Vec::new();
        let ret = r612dt_556840(0x2000, 0, 0xAA, |addr, _| writes.push(addr));
        assert_eq!(ret, 0x2000);
        assert_eq!(writes.len(), 64);
        for row in 0..8usize {
            for k in 0..8u32 {
                assert_eq!(writes[row * 8 + k as usize], 0x2000 + k * 4);
            }
        }
    }

    #[test]
    fn r612dt_563a90_scans_12_byte_records_for_first_zero_dword() {
        assert_eq!(R612DT_9F0038_FIRST_ZERO, [8, 8, 8, 8, 8, 1, 8]);
        assert!(R612DT_9F0038_REC0.iter().all(|&v| v != 0));
        assert_eq!(R612DT_9F0038_HEAD0[5][1], 0);
        assert_eq!(R612DT_9F0038_HEAD0[0][1], 0x063E_EEB0);
        for dump in 0..7 {
            let z = R612DT_9F0038_FIRST_ZERO[dump];
            let mut table = [[1u32; 3]; 64];
            if z < 64 {
                table[z as usize][0] = 0;
            }
            assert_eq!(
                r612dt_563a90(&table),
                if z < 64 { z } else { -9 },
                "dump {dump}"
            );
            assert_eq!(table[0][0], 1);
        }
        let mut table = [[1u32; 3]; 64];
        table[0][0] = 0;
        assert_eq!(r612dt_563a90(&table), 0);
        let table = [[1u32; 3]; 64];
        assert_eq!(r612dt_563a90(&table), -9);
        let mut table = [[1u32; 3]; 64];
        table[63][0] = 0;
        assert_eq!(r612dt_563a90(&table), 63);
    }

    #[test]
    fn r612dt_56977c_locks_clears_index_in_range_then_unlocks() {
        assert_eq!(R612DT_5C6CE4, [11; 7]);
        assert_eq!(R612DT_5C5F80, [0x0056_0B04; 7]);
        assert_eq!(R612DT_5C5F84, [0x0056_0B04; 7]);
        assert_eq!(R612DT_560B04_BYTE, [0xC3; 7]);
        assert_eq!(R612DT_5C6CE0_ENTRIES[0][10], 0);
        for dump in 0..7 {
            let limit = R612DT_5C6CE4[dump] as i32;
            for index in [-1i32, 0, 1, 5, 10, 11, 12] {
                let log = std::cell::RefCell::new(Vec::<&'static str>::new());
                let zeroed = std::cell::Cell::new(None::<u32>);
                r612dt_56977c(
                    index,
                    limit,
                    || log.borrow_mut().push("lock"),
                    |i| {
                        zeroed.set(Some(i));
                        log.borrow_mut().push("zero");
                    },
                    || log.borrow_mut().push("unlock"),
                );
                let expected_zero = index > 0 && index < limit;
                let expected_log: Vec<&str> = if expected_zero {
                    vec!["lock", "zero", "unlock"]
                } else {
                    vec!["lock", "unlock"]
                };
                assert_eq!(*log.borrow(), expected_log, "dump {dump} index {index}");
                assert_eq!(
                    zeroed.get(),
                    if expected_zero {
                        Some(index as u32)
                    } else {
                        None
                    }
                );
            }
        }
    }

    #[test]
    fn r612dt_487cb0_conditionally_calls_545b30_on_field4_then_always_on_a1() {
        assert_eq!(R612DT_CALLS[15], &[(33, 0x0054_5B30), (41, 0x0054_5B30)]);
        let mut obj = [0u8; 12];
        obj[4..8].copy_from_slice(&0x1111_1111u32.to_le_bytes());
        obj[8..12].copy_from_slice(&0x2222_2222u32.to_le_bytes());
        let mut seen = Vec::new();
        let ret = r612dt_487cb0(0xAAAA_0000, 0xBBBB_0000, &obj, |arg| {
            seen.push(arg);
            if arg == 0xAAAA_0000 {
                7
            } else {
                3
            }
        });
        assert_eq!(ret, 7);
        assert_eq!(seen, vec![0x1111_1111, 0xAAAA_0000]);
        obj[4..8].copy_from_slice(&0u32.to_le_bytes());
        let mut seen = Vec::new();
        let ret = r612dt_487cb0(0xAAAA_0000, 0, &obj, |arg| {
            seen.push(arg);
            7
        });
        assert_eq!(ret, 7);
        assert_eq!(seen, vec![0xAAAA_0000]);
        obj[4..8].copy_from_slice(&0x1111_1111u32.to_le_bytes());
        obj[8..12].copy_from_slice(&0u32.to_le_bytes());
        let mut seen = Vec::new();
        r612dt_487cb0(0xAAAA_0000, 0, &obj, |arg| {
            seen.push(arg);
            7
        });
        assert_eq!(seen, vec![0xAAAA_0000]);
    }

    #[test]
    fn r612dt_487cf0_conditionally_calls_545b30_on_field4_bit0_then_always_on_a1() {
        assert_eq!(R612DT_CALLS[16], &[(33, 0x0054_5B30), (41, 0x0054_5B30)]);
        let mut obj = [0u8; 12];
        obj[4..8].copy_from_slice(&0x1111_1111u32.to_le_bytes());
        obj[8] = 3;
        let mut seen = Vec::new();
        let ret = r612dt_487cf0(0xAAAA_0000, 0xBBBB_0000, &obj, |arg| {
            seen.push(arg);
            if arg == 0xAAAA_0000 {
                7
            } else {
                3
            }
        });
        assert_eq!(ret, 7);
        assert_eq!(seen, vec![0x1111_1111, 0xAAAA_0000]);
        obj[8] = 2;
        let mut seen = Vec::new();
        r612dt_487cf0(0xAAAA_0000, 0, &obj, |arg| {
            seen.push(arg);
            7
        });
        assert_eq!(seen, vec![0xAAAA_0000]);
        obj[8] = 1;
        obj[4..8].copy_from_slice(&0u32.to_le_bytes());
        let mut seen = Vec::new();
        r612dt_487cf0(0xAAAA_0000, 0, &obj, |arg| {
            seen.push(arg);
            7
        });
        assert_eq!(seen, vec![0xAAAA_0000]);
    }

    #[test]
    fn r612dt_4a7700_copies_64_to_68_sets_word_7a_to_1_and_calls_4a7a60() {
        assert_eq!(R612DT_CALLS[17], &[(40, 0x004A_7A60)]);
        let mut obj = [0u8; 0x80];
        r612dt_wr32(&mut obj, 0x64, 0x1122_3344);
        r612dt_wr32(&mut obj, 0x68, 0xDEAD_BEEF);
        r612dt_wr16(&mut obj, 0x7a, 0x5555);
        let mut seen = (0u32, 0u32);
        let ret = r612dt_4a7700(0x1000_0000, 0x2000_0000, &mut obj, |a, b| {
            seen = (a, b);
            42
        });
        assert_eq!(ret, 42);
        assert_eq!(seen, (0x1000_0000, 0x2000_0000));
        assert_eq!(r612dt_rd32(&obj, 0x68), 0x1122_3344);
        assert_eq!(u16::from_le_bytes([obj[0x7a], obj[0x7b]]), 1);
    }

    #[test]
    fn r612dt_4a7740_copies_64_to_68_sets_word_7a_to_0_and_calls_4a7a60() {
        assert_eq!(R612DT_CALLS[18], &[(40, 0x004A_7A60)]);
        let mut obj = [0u8; 0x80];
        r612dt_wr32(&mut obj, 0x64, 0x1122_3344);
        r612dt_wr32(&mut obj, 0x68, 0xDEAD_BEEF);
        r612dt_wr16(&mut obj, 0x7a, 0x5555);
        let mut seen = (0u32, 0u32);
        let ret = r612dt_4a7740(0x1000_0000, 0x2000_0000, &mut obj, |a, b| {
            seen = (a, b);
            43
        });
        assert_eq!(ret, 43);
        assert_eq!(seen, (0x1000_0000, 0x2000_0000));
        assert_eq!(r612dt_rd32(&obj, 0x68), 0x1122_3344);
        assert_eq!(u16::from_le_bytes([obj[0x7a], obj[0x7b]]), 0);
    }

    #[test]
    fn r612dt_4c1530_stores_a1_sets_741d68_one_zeroes_741ccc_and_741cd0() {
        for dump in 0..7 {
            let mut c8 = R612DT_741CC8[dump];
            let mut d68 = R612DT_741D68[dump];
            let mut ccc = R612DT_741CCC[dump];
            let mut cd0 = R612DT_741CD0[dump];
            assert_eq!((c8, d68, ccc, cd0), (0, 0, 0, 0));
            let ret = r612dt_4c1530(0x1234_5678, &mut c8, &mut d68, &mut ccc, &mut cd0);
            assert_eq!(ret, 0x1234_5678);
            assert_eq!((c8, d68, ccc, cd0), (0x1234_5678, 1, 0, 0));
        }
    }

    #[test]
    fn r612dt_4c65a0_returns_18_byte_entry_below_14400_else_null() {
        assert_eq!(R612DT_4C65A0_BASE, 0x0074_3A58);
        assert_eq!(r612dt_4c65a0(0), 0x0074_3A58);
        assert_eq!(r612dt_4c65a0(1), 0x0074_3A58 + 18);
        assert_eq!(r612dt_4c65a0(14399), 0x0074_3A58 + 18 * 14399);
        assert_eq!(r612dt_4c65a0(14400), 0);
        assert_eq!(r612dt_4c65a0(i32::MAX), 0);
        assert_eq!(r612dt_4c65a0(-1), 0x0074_3A58u32.wrapping_sub(18));
    }

    #[test]
    fn r612dt_54f300_unhooks_only_when_flag_and_handle_are_nonzero() {
        assert_eq!(R612DT_9EDAB1, [1; 7]);
        assert_eq!(R612DT_5C4330, [0; 7]);
        assert_eq!(R612DT_5C4334, [1; 7]);
        assert_eq!(
            R612DT_58F810,
            [
                0x7643_1430,
                0x7643_1430,
                0x7643_1430,
                0x7643_1430,
                0x7643_1430,
                0x7767_1430,
                0x7767_1430
            ]
        );
        for dump in 0..7 {
            let mut hook = R612DT_5C4330[dump];
            let mut other = R612DT_5C4334[dump];
            let mut called = 0;
            let ret = r612dt_54f300(R612DT_9EDAB1[dump], &mut hook, &mut other, |_| {
                called += 1;
                0
            });
            assert_eq!(ret, None);
            assert_eq!(called, 0);
            assert_eq!((hook, other), (0, 1));
        }
        let mut hook = 0x1234u32;
        let mut other = 1u32;
        let mut seen = None;
        let ret = r612dt_54f300(1, &mut hook, &mut other, |h| {
            seen = Some(h);
            7
        });
        assert_eq!(ret, Some(7));
        assert_eq!(seen, Some(0x1234));
        assert_eq!((hook, other), (0, 0));
        let mut hook = 0x1234u32;
        let mut other = 1u32;
        let mut called = 0;
        let ret = r612dt_54f300(0, &mut hook, &mut other, |_| {
            called += 1;
            7
        });
        assert_eq!(ret, None);
        assert_eq!(called, 0);
        assert_eq!((hook, other), (0x1234, 1));
    }

    #[test]
    fn r612dt_4160c0_calls_415fe0_then_returns_a2() {
        assert_eq!(R612DT_CALLS[22], &[(18, 0x0041_5FE0)]);
        let mut seen = None;
        let ret = r612dt_4160c0(0x1111, 0x2222, |a, b| seen = Some((a, b)));
        assert_eq!(ret, 0x2222);
        assert_eq!(seen, Some((0x1111, 0x2222)));
        assert_eq!(r612dt_4160c0(u32::MAX, 0, |_, _| {}), 0);
    }

    #[test]
    fn r612dt_475ab0_sprintfs_into_buffer_at_result_plus_16_when_acquired() {
        assert_eq!(R612DT_CALLS[23], &[(9, 0x0047_5A70), (39, 0x0054_5E80)]);
        assert!(R612DT_68A228.iter().all(|&p| p != 0));
        for dump in 0..7 {
            let p = R612DT_68A228[dump];
            let mut seen = None;
            let ret = r612dt_475ab0(
                0x9988_7766,
                || p,
                |dst, fmt, cap| {
                    seen = Some((dst, fmt, cap));
                    12
                },
            );
            assert_eq!(ret, 12);
            assert_eq!(seen, Some((p.wrapping_add(0x10), 0x9988_7766, 0x100)));
        }
        let mut called = 0;
        let ret = r612dt_475ab0(
            0,
            || 0,
            |_, _, _| {
                called += 1;
                1
            },
        );
        assert_eq!(ret, 0);
        assert_eq!(called, 0);
    }

    #[test]
    fn r612dt_48e9f0_counts_leading_successes_of_48e940() {
        assert_eq!(R612DT_CALLS[24], &[(25, 0x0048_E940)]);
        let seen = std::cell::RefCell::new(Vec::<(u32, i32, u32)>::new());
        let ret = r612dt_48e9f0(0xAAAA, 0xBBBB, |a1, i, a2, out| {
            seen.borrow_mut().push((a1, i, a2));
            *out = i as u32 + 10;
            u32::from(i < 3)
        });
        assert_eq!(ret, 3);
        assert_eq!(
            *seen.borrow(),
            vec![
                (0xAAAA, 0, 0xBBBB),
                (0xAAAA, 1, 0xBBBB),
                (0xAAAA, 2, 0xBBBB),
                (0xAAAA, 3, 0xBBBB)
            ]
        );
        assert_eq!(r612dt_48e9f0(0, 0, |_, _, _, _| 0), 0);
    }

    #[test]
    fn r612dt_48eb30_counts_leading_successes_of_48ea30() {
        assert_eq!(R612DT_CALLS[25], &[(25, 0x0048_EA30)]);
        let seen = std::cell::RefCell::new(Vec::<(u32, i32, u32)>::new());
        let ret = r612dt_48eb30(0xCCCC, 0xDDDD, |a1, i, a2, out| {
            seen.borrow_mut().push((a1, i, a2));
            *out = i as u32 + 20;
            u32::from(i < 2)
        });
        assert_eq!(ret, 2);
        assert_eq!(
            *seen.borrow(),
            vec![
                (0xCCCC, 0, 0xDDDD),
                (0xCCCC, 1, 0xDDDD),
                (0xCCCC, 2, 0xDDDD)
            ]
        );
        assert_eq!(r612dt_48eb30(0, 0, |_, _, _, _| 0), 0);
    }

    #[test]
    fn r612dt_4ca690_snapshots_then_processes_with_a1_then_resets() {
        assert_eq!(
            R612DT_CALLS[26],
            &[(18, 0x0051_0C00), (34, 0x0051_0C90), (39, 0x0051_0B00)]
        );
        assert_eq!(R612DT_828FE0, R612DT_828FE4);
        assert_eq!(R612DT_829058, [0; 7]);
        assert_eq!(R612DT_82905C, [0; 7]);
        for dump in 0..7 {
            let log = std::cell::RefCell::new(Vec::<&'static str>::new());
            let mut seen = (0u32, 0u32, 0u32);
            let ret = r612dt_4ca690(
                0x1234_5678,
                || {
                    log.borrow_mut().push("snapshot");
                    (R612DT_828FE0[dump], R612DT_828FE4[dump])
                },
                |a, lo, hi| {
                    log.borrow_mut().push("process");
                    seen = (a, lo, hi);
                    99
                },
                || log.borrow_mut().push("reset"),
            );
            assert_eq!(ret, 99);
            assert_eq!(
                seen,
                (0x1234_5678, R612DT_828FE0[dump], R612DT_828FE4[dump])
            );
            assert_eq!(*log.borrow(), vec!["snapshot", "process", "reset"]);
        }
    }

    #[test]
    fn r612dt_4fc5e0_submits_8_byte_message_only_when_word_82650c_is_zero() {
        assert_eq!(R612DT_CALLS[27], &[(40, 0x004F_B400)]);
        assert_eq!(R612DT_82650C, [1; 7]);
        for dump in 0..7 {
            let mut stack = [0xAAu8; 8];
            let mut called = 0;
            r612dt_4fc5e0(
                0x1111,
                R612DT_82650C[dump],
                R612DT_9E6D54[dump],
                &mut stack,
                |_, _, _, _| called += 1,
            );
            assert_eq!(called, 0);
            assert_eq!(stack, [0xAA; 8]);
        }
        for dump in 0..7 {
            let mut stack = [0xAAu8; 8];
            let mut seen: Option<(u32, [u8; 8], u32, u32)> = None;
            r612dt_4fc5e0(
                0x1111,
                0,
                R612DT_9E6D54[dump],
                &mut stack,
                |a1, buf, this, n| {
                    seen = Some((a1, *buf, this, n));
                },
            );
            let d = R612DT_9E6D54[dump].to_le_bytes();
            assert_eq!(
                seen,
                Some((0, [3, 0xAA, 0xAA, 0xAA, d[0], d[1], d[2], d[3]], 0x1111, 8))
            );
            assert_eq!(stack, [3, 0xAA, 0xAA, 0xAA, d[0], d[1], d[2], d[3]]);
        }
    }
}
