//! Round 612 Batch DX -- dump-numeric alignment of 28 tiny functions (1..64 B).
//!
//! Code bytes, direct call targets and observed globals come from the seven sparse
//! read-only dumps (`pairfinal`, `gstatecheck`, `gstatecheck2`, `inputlive`,
//! `inputlive2`, `dialog`, `pause`) via `tools/research/dump_align_kit.py`,
//! which maps VAs through each `*.full.bin.ranges.json` sidecar.  No reference
//! image or perceptual metric is used.  Indirect call slots observed in the
//! dumps: 0x825EBC, 0x825FF0, 0x9E6DB8, 0x58F7AC, 0x58F7B4.
//!
//! | EA | size | function | dump-disassembly semantics |
//! |---|---|---|---|
//! | 0x0048E7C0 | 61 | `sub_48E7C0` | sscanf_(a1, " %f", &v): n==1 -> v else 0.0 |
//! | 0x00505FB0 | 61 | `sub_505FB0` | if dword_8288B0!=0: dword_8288B8=1; dword_828E50=sub_42E1F0([5CF098],0x10,[7C3D00],0,0x40) |
//! | 0x00537890 | 61 | `sub_537890` | forwards a1..a9 (eax,edx,ecx,ebx,5 stack) to sub_537530; returns AX |
//! | 0x00563D88 | 61 | `sub_563D88` | bumps byte_5C6204 (skip 0) until not equal to byte[+0x37] of active (+0x0C!=0) stride-0x64 records |
//! | 0x00404740 | 62 | `sub_404740` | p=dword[a1+0x774]; p!=0 && byte[p]==0 && sub_404360(a1,a2)!=0 |
//! | 0x00429CE0 | 62 | `sub_429CE0` | sub_427D90(); flag 7C4BEC==1 ? sub_429AC0(0,2),(1,2) : sub_429AC0(0,4); return sub_427DD0() |
//! | 0x00569D68 | 62 | `sub_569D68` | idx=(u8)(sub_5699A0(a1)+1); while IsTable[idx]&2 count++; if byte[a1+0x10]&2==0 sub_5699A8(idx,a1) |
//! | 0x0056EEA0 | 62 | `sub_56EEA0` | a1<0 -> 0; v4=sub_549CC4(a1&0xFF); scan i8[v4+0x16] stride-0x2C entries for dword[entry+4]==a1 |
//! | 0x0040CCC0 | 63 | `sub_40CCC0` | byte[a1+0x1F8]&0x10 -> sub_4185C0(a1); else &0x20 -> sub_4038C0(a1); else 0 |
//! | 0x00430410 | 63 | `sub_430410` | if dword_5CF3A8!=0: sub_4EFE50(p), slot=0; if dword_5CF3AC!=0: sub_545B30(p), slot=0 |
//! | 0x00432F40 | 63 | `sub_432F40` | if dword_64F1B0!=0: sub_545B30(p), slot=0; if dword_64F1A8!=0: sub_545B30(p), slot=0 |
//! | 0x004D0040 | 63 | `sub_4D0040` | ptr=sub_4CEE80(a1); if a1==0 || 7C4BEC==1: *ptr=(*ptr==0), return *ptr; else return ptr |
//! | 0x004F2270 | 63 | `sub_4F2270` | copies 16 bytes from a2+2 to 0x8264FC; returns 16 |
//! | 0x00510C50 | 63 | `sub_510C50` | sub_523810(a1) writes 8-byte pair; sub_5234E0(a1); copy first pair to ESI output, return it |
//! | 0x00517D70 | 63 | `sub_517D70` | [0x825EBC](dword[a1+4],0,0); if dword[a1+0x54]!=0 callback(a1,0); else first result |
//! | 0x0052A0A0 | 63 | `sub_52A0A0` | for i<dword[a1+0xE0]: sub_545B30(dword[a1+0x48+8*i]); return sub_545020() |
//! | 0x005493C0 | 63 | `sub_5493C0` | kind=byte[0x9E6DC0+16*a1+5]; <=2 -> sub_5656D4(); ==3 -> [0x9E6DB8](a1); else -7 |
//! | 0x0055CDE0 | 63 | `sub_55CDE0` | GetKeyboardType(0)==7 && 0xD01<=GetKeyboardType(1)<=0xD04 -> dword_5C4358=0x5C5D2C, return 1 |
//! | 0x00567C00 | 63 | `sub_567C00` | idx=!a1; base 5C6244, count 5C6240=0x40, stride 32; byte[0]!=0 -> return byte[2] and clear it |
//! | 0x00427DD0 | 64 | `sub_427DD0` | for i<39: if byte_5CEF98[i]==2: sub_42CDF0(); byte[i]=0; returns 38 |
//! | 0x00432F00 | 64 | `sub_432F00` | fixed calls 4F7340,4327B0,4F7340,4CA100,4323F0,4F7340,[432560 if 8287C0&1],432BC0,432E40,4F7340 |
//! | 0x00513C50 | 64 | `sub_513C50` | zero 0x1640-byte block; a1 at +0x1640; 1 at +0; 0x513BF0 at +0x1618; call sub_466E10; return 0 |
//! | 0x00518510 | 64 | `sub_518510` | if dword_853694==0: r=[0x825FF0](0); if dword[a1+0x54]!=0 callback(a1,0); else r; else a1 |
//! | 0x0052E3E0 | 64 | `sub_52E3E0` | status=sub_52C700(a1,&v2,&v3); status==0 -> dword[v2+0x24]-dword[v2+0x20]; else sub_4010E0(0x59F680), 0 |
//! | 0x0054F290 | 64 | `sub_54F290` | y=(GetSystemMetrics(1)-a2)/2; x=(GetSystemMetrics(0)-a1)/2; return sub_54F1C0(x,y,a2,a1) |
//! | 0x0056F8C0 | 64 | `sub_56F8C0` | p=sub_545990(0x5AAAD8 "LAYER",0x20,[5C3998],a1); dword[a1+0x34]=p; p==0->0 else sub_56DE80(p,0),1 |
//! | 0x004F8018 | 1 | `nullsub_11` | ret (0xC3), 1 byte |
//! | 0x00547172 | 1 | `nullsub_12` | ret (0xC3), 1 byte |

#![allow(dead_code)]

/// Dump order used by every `R612DX_*` per-dump array.
pub const R612DX_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

/// Entry EA, body size, and SHA-256/FNV-1a of the dumped code bytes (identical 7/7).
pub const R612DX_EAS: [u32; 28] = [
    0x0048E7C0, 0x00505FB0, 0x00537890, 0x00563D88, 0x00404740, 0x00429CE0, 0x00569D68, 0x0056EEA0,
    0x0040CCC0, 0x00430410, 0x00432F40, 0x004D0040, 0x004F2270, 0x00510C50, 0x00517D70, 0x0052A0A0,
    0x005493C0, 0x0055CDE0, 0x00567C00, 0x00427DD0, 0x00432F00, 0x00513C50, 0x00518510, 0x0052E3E0,
    0x0054F290, 0x0056F8C0, 0x004F8018, 0x00547172,
];

pub const R612DX_SIZES: [u16; 28] = [
    61, 61, 61, 61, 62, 62, 62, 62, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 64, 64, 64, 64, 64,
    64, 64, 1, 1,
];

pub const R612DX_CODE_SHA256: [&str; 28] = [
    "51a77fe000b94a08cdb5557f54dcca0c8bb565d7df9ef9e61abad100ec035eef",
    "aed76371964e9f735ddc63854836629a3962df6930e12633c3114dd21b613c20",
    "0a4d584e1cb9cc21bb9111944ef037c3501e7ebe6256c799c497991a21f06f64",
    "cd4817a363ddc94e662bcd40bee11df16f4bfbb999304d5ab78622db26ec5afd",
    "a1fdb8a8e5a9060473f5427ec81c305dea10669928184eb285fcf74ed256e5ce",
    "6e20591ac00c2270d5ab3859179d5e5b12c29450ab093aedba10d549709e232a",
    "499139e538d7a31c75e84e75e1e83f4b2f33fe6b288252051c1f97387d977868",
    "41b816a149c65d4117e332ea87218b751f549cebc5e59b95f60b4d37dbc0a751",
    "501ec0b3ab977732f9d8c2846800d113ed746e1b0a8d0e6593bb7f5e2da08e75",
    "294c3029a1f71647a54c0d4a774394456d571efdff0694a18980c9589d66e591",
    "a87eca6eec0dfbc38368924e4687cb708e2fdbbc01f57be3c030719dc51c811b",
    "74fe405a02995c5b597cf50c14b606f61313b3779d46861ad7c1cb1cabf491fa",
    "d45fb60f1d42cdb166fc8b56c2069208232c0301816d5f79beac06cb55ec3730",
    "f018d534ca173b7492d52c475d549c9e94e82d518b7e1f29614657f809b50e1c",
    "cc76c8d2326bbaead5f922c53ece13069f7ca2a17ca0bb2bb87f501e12b0070a",
    "917fdbab9cce9feb84fa6ed426741154bb0afbcc1c38f4bc7c922acf3b47b3c1",
    "20849251135b599c96f13e00aa9eaf3f6ef07a4e49dc18f4a8260e56bd8489de",
    "8411f832d9a30b1369181a4dad5928b1f170612226894a91433abe657c4e44ea",
    "29c16084d1258e984e73b48117e30f3f6eacaa6e12349896842f9fab98507174",
    "b7c3e5340202889bb705c4fa24fb31d241921a5bdc21a3a96f8f0b213dcc5c98",
    "ac76886907cac83b6de18b0b50e22ca698bd6d6fd2c4d952c731dd95cda9a282",
    "4d40d7ffc3445bd5a1d1cdd7eb00aa0ae7e1be8d98a9ca0cc2ff434b5dcbd3bd",
    "3d5fd4b4009a864ef216c0c19e005b3f2e919897f2b656ef927987ea85214b89",
    "bb5fd07fb37b1e41857fe99f2a115bfc26ba52e88315efa37bed0636f9e3d061",
    "3e3ce3baf49c3dee836671ee83772ae300c456f1a9980c18325d1104f28b6db3",
    "1cf3680ecd3e11e656adcb0537ea5be5344d57cd218921ced46a7f6782fb09fa",
    "ae3f4619b0413d70d3004b9131c3752153074e45725be13b9a148978895e359e",
    "ae3f4619b0413d70d3004b9131c3752153074e45725be13b9a148978895e359e",
];

pub const R612DX_CODE_FNV64: [u64; 28] = [
    0x2A04EFE38E9ACC2A,
    0xDDF8B65F2207D456,
    0x69F1FB712202A99C,
    0x9507B98088006BA3,
    0x8CEF6F88F7921C46,
    0x2EC8D5D24A72E44C,
    0x0A5FFE5213BBBCF1,
    0xC7839BEE4F8F464A,
    0x566B82A75D98F268,
    0x8C672A33D73A5825,
    0x933D006CDFD097F5,
    0xC158A6AE8A59E087,
    0x2F149610819B8965,
    0x781845D4E33D2A22,
    0x64F1A9C76C5D9C31,
    0x5CC150E7643E28E6,
    0x59DB6F080332B927,
    0xDC44587D724F55A7,
    0x47BBDEAC6346195F,
    0xE3BB7965F729EE47,
    0xAD713EB80BA6ECD8,
    0xE2FBC126E849968F,
    0xFF1BA35AE623FBCF,
    0x7B0C56C57764AD37,
    0xB79D523981D89E9A,
    0xAE51A3FD34092F58,
    0xAF647E4C8602FFD2,
    0xAF647E4C8602FFD2,
];

/// The dumped code bytes at each EA (`pairfinal`; identical in all 7 dumps).
pub const R612DX_CODE: [&[u8]; 28] = [
    &[
        0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x8D, 0x45, 0xF4, 0x50, 0x68,
        0xC2, 0x6F, 0x59, 0x00, 0x8B, 0x45, 0xF0, 0x50, 0xE8, 0x3C, 0xF2, 0x0B, 0x00, 0x83, 0xC4,
        0x0C, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x01, 0x75, 0x08, 0x8B, 0x45, 0xF4, 0x89, 0x45,
        0xFC, 0xEB, 0x05, 0x31, 0xC9, 0x89, 0x4D, 0xFC, 0xD9, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x59,
        0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0x3D, 0xB0, 0x88, 0x82, 0x00, 0x00, 0x74, 0x29,
        0xB9, 0x01, 0x00, 0x00, 0x00, 0x6A, 0x40, 0xBA, 0x10, 0x00, 0x00, 0x00, 0xA1, 0x98, 0xF0,
        0x5C, 0x00, 0x31, 0xDB, 0x89, 0x0D, 0xB8, 0x88, 0x82, 0x00, 0x8B, 0x0D, 0x00, 0x3D, 0x7C,
        0x00, 0xE8, 0x0D, 0x82, 0xF2, 0xFF, 0xA3, 0x50, 0x8E, 0x82, 0x00, 0x5D, 0x5A, 0x59, 0x5B,
        0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x89, 0x5D, 0xF8,
        0x89, 0x4D, 0xFC, 0x8B, 0x45, 0x18, 0x50, 0x8B, 0x45, 0x14, 0x50, 0x8B, 0x45, 0x10, 0x50,
        0x8B, 0x45, 0x0C, 0x50, 0x8B, 0x45, 0x08, 0x8B, 0x4D, 0xFC, 0x8B, 0x5D, 0xF8, 0x8B, 0x55,
        0xF4, 0x50, 0x8B, 0x45, 0xF0, 0xE8, 0x69, 0xFC, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0xC2, 0x14,
        0x00,
    ],
    &[
        0x53, 0x51, 0x52, 0x8A, 0x3D, 0x04, 0x62, 0x5C, 0x00, 0x31, 0xC9, 0xFE, 0xC7, 0x74, 0x2A,
        0xB8, 0xB8, 0xF3, 0x9E, 0x00, 0x89, 0xCA, 0x3A, 0x48, 0x0C, 0x74, 0x07, 0x8A, 0x58, 0x37,
        0x38, 0xFB, 0x74, 0xE9, 0x42, 0x83, 0xC0, 0x64, 0x83, 0xFA, 0x20, 0x7C, 0xEB, 0x31, 0xC0,
        0x88, 0xF8, 0x88, 0x3D, 0x04, 0x62, 0x5C, 0x00, 0x5A, 0x59, 0x5B, 0xC3, 0xFE, 0xC7, 0xEB,
        0xD2,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x8B, 0x80, 0x74,
        0x07, 0x00, 0x00, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x74, 0x1D, 0x8B, 0x45, 0xFC,
        0x80, 0x38, 0x00, 0x75, 0x15, 0x8B, 0x45, 0xF8, 0xE8, 0xF5, 0xFB, 0xFF, 0xFF, 0x85, 0xC0,
        0x74, 0x09, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3, 0x31, 0xC0, 0x89, 0xEC,
        0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0xE8, 0xA7, 0xE0, 0xFF, 0xFF, 0x83, 0x3D, 0xEC, 0x4B, 0x7C, 0x00,
        0x01, 0x75, 0x18, 0xBA, 0x02, 0x00, 0x00, 0x00, 0x31, 0xC0, 0xE8, 0xC2, 0xFD, 0xFF, 0xFF,
        0xBA, 0x02, 0x00, 0x00, 0x00, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x07, 0xBA, 0x04, 0x00,
        0x00, 0x00, 0x31, 0xC0, 0xE8, 0xAA, 0xFD, 0xFF, 0xFF, 0xE8, 0xB5, 0xE0, 0xFF, 0xFF, 0x5D,
        0x5A, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x83, 0xEC, 0x04, 0x89, 0xC2, 0x31, 0xDB, 0x89, 0xD0, 0xE8, 0x26,
        0xFC, 0xFF, 0xFF, 0x89, 0x04, 0x24, 0x8A, 0x0C, 0x24, 0xFE, 0xC1, 0x0F, 0xB6, 0xF1, 0xF6,
        0x86, 0x80, 0x41, 0x5C, 0x00, 0x02, 0x74, 0x03, 0x43, 0xEB, 0xE2, 0xF6, 0x42, 0x10, 0x02,
        0x75, 0x05, 0xE8, 0x0C, 0xFC, 0xFF, 0xFF, 0x89, 0xD8, 0x83, 0xC4, 0x04, 0x5E, 0x5A, 0x59,
        0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x89, 0xC6, 0x85, 0xC0, 0x7D, 0x09, 0x31, 0xDB, 0x89, 0xD8, 0x5E,
        0x5A, 0x59, 0x5B, 0xC3, 0x25, 0xFF, 0x00, 0x00, 0x00, 0xE8, 0x07, 0xAE, 0xFD, 0xFF, 0x89,
        0xC1, 0x85, 0xC0, 0x74, 0xE7, 0x31, 0xC0, 0x31, 0xD2, 0x0F, 0xBE, 0x59, 0x16, 0x39, 0xD8,
        0x7D, 0xDB, 0x8B, 0x19, 0x01, 0xD3, 0x3B, 0x73, 0x04, 0x74, 0xD4, 0x83, 0xC2, 0x2C, 0x40,
        0xEB, 0xE9,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xF6, 0x80, 0xF8,
        0x01, 0x00, 0x00, 0x10, 0x74, 0x0C, 0x8B, 0x45, 0xFC, 0xE8, 0xE3, 0xB8, 0x00, 0x00, 0x89,
        0xEC, 0x5D, 0xC3, 0x8B, 0x45, 0xFC, 0xF6, 0x80, 0xF8, 0x01, 0x00, 0x00, 0x20, 0x74, 0x0C,
        0x8B, 0x45, 0xFC, 0xE8, 0xCB, 0x6B, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0xC3, 0x31, 0xC0, 0x89,
        0xEC, 0x5D, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x55, 0x89, 0xE5, 0x8B, 0x15, 0xA8, 0xF3, 0x5C, 0x00, 0x85, 0xD2,
        0x74, 0x0F, 0x89, 0xD0, 0x31, 0xC9, 0xE8, 0x26, 0xFA, 0x0B, 0x00, 0x89, 0x0D, 0xA8, 0xF3,
        0x5C, 0x00, 0x8B, 0x1D, 0xAC, 0xF3, 0x5C, 0x00, 0x85, 0xDB, 0x74, 0x0F, 0x89, 0xD8, 0x31,
        0xF6, 0xE8, 0xED, 0x56, 0x11, 0x00, 0x89, 0x35, 0xAC, 0xF3, 0x5C, 0x00, 0x5D, 0x5E, 0x5A,
        0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x55, 0x89, 0xE5, 0x8B, 0x15, 0xB0, 0xF1, 0x64, 0x00, 0x85, 0xD2,
        0x74, 0x0F, 0x89, 0xD0, 0x31, 0xC9, 0xE8, 0xD6, 0x2B, 0x11, 0x00, 0x89, 0x0D, 0xB0, 0xF1,
        0x64, 0x00, 0x8B, 0x1D, 0xA8, 0xF1, 0x64, 0x00, 0x85, 0xDB, 0x74, 0x0F, 0x89, 0xD8, 0x31,
        0xF6, 0xE8, 0xBD, 0x2B, 0x11, 0x00, 0x89, 0x35, 0xA8, 0xF1, 0x64, 0x00, 0x5D, 0x5E, 0x5A,
        0x59, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0xE8, 0x2E,
        0xEE, 0xFF, 0xFF, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xF8, 0x00, 0x74, 0x09, 0x83, 0x3D, 0xEC,
        0x4B, 0x7C, 0x00, 0x01, 0x75, 0x16, 0x8B, 0x45, 0xFC, 0x83, 0x38, 0x00, 0x75, 0x07, 0xB8,
        0x01, 0x00, 0x00, 0x00, 0xEB, 0x02, 0x31, 0xC0, 0x8B, 0x55, 0xFC, 0x89, 0x02, 0x89, 0xEC,
        0x5D, 0x5A, 0xC3,
    ],
    &[
        0x51, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4,
        0x89, 0x5D, 0xF8, 0x8B, 0x45, 0xF4, 0x89, 0x45, 0xFC, 0x8B, 0x75, 0xFC, 0xB9, 0x10, 0x00,
        0x00, 0x00, 0xBF, 0xFC, 0x64, 0x82, 0x00, 0x83, 0xC6, 0x02, 0x57, 0x89, 0xC8, 0xC1, 0xE9,
        0x02, 0xF2, 0xA5, 0x8A, 0xC8, 0x80, 0xE1, 0x03, 0xF2, 0xA4, 0x5F, 0x89, 0xEC, 0x5D, 0x5F,
        0x5E, 0x59, 0xC3,
    ],
    &[
        0x52, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x1C, 0x89, 0xF2, 0x89, 0x45, 0xFC, 0x8B, 0x45,
        0xFC, 0x8D, 0x75, 0xF4, 0x8D, 0x7D, 0xEC, 0xE8, 0xA5, 0x2B, 0x01, 0x00, 0x8D, 0x75, 0xF4,
        0xA5, 0xA5, 0x8B, 0x45, 0xFC, 0x8D, 0x7D, 0xE4, 0x8D, 0x75, 0xEC, 0xE8, 0x62, 0x28, 0x01,
        0x00, 0xA5, 0xA5, 0x8D, 0x75, 0xE4, 0x89, 0xD7, 0xA5, 0xA5, 0x89, 0xD0, 0x89, 0xEC, 0x5D,
        0x5F, 0x5A, 0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x31, 0xD2, 0x89, 0x55,
        0xFC, 0x52, 0x8B, 0x45, 0xF8, 0x52, 0x8B, 0x48, 0x04, 0x51, 0xFF, 0x15, 0xBC, 0x5E, 0x82,
        0x00, 0x83, 0xC4, 0x0C, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xF8, 0x83, 0x78, 0x54, 0x00, 0x74,
        0x0B, 0x8B, 0x45, 0xFC, 0x31, 0xD2, 0x8B, 0x4D, 0xF8, 0xFF, 0x51, 0x54, 0x89, 0xEC, 0x5D,
        0x5A, 0x59, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x31, 0xD2, 0x89, 0x55, 0xFC,
        0xEB, 0x03, 0xFF, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x55, 0xF8, 0x3B, 0x82, 0xE0, 0x00,
        0x00, 0x00, 0x7D, 0x13, 0x8B, 0x45, 0xFC, 0xC1, 0xE0, 0x03, 0x03, 0x45, 0xF8, 0x8B, 0x40,
        0x48, 0xE8, 0x5D, 0xBA, 0x01, 0x00, 0xEB, 0xDC, 0xE8, 0x46, 0xAF, 0x01, 0x00, 0x89, 0xEC,
        0x5D, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x52, 0x89, 0xC2, 0xC1, 0xE2, 0x04, 0x81, 0xC2, 0xC0, 0x6D, 0x9E, 0x00, 0x8A, 0x5A,
        0x05, 0x84, 0xDB, 0x74, 0x17, 0x80, 0xFB, 0x01, 0x74, 0x12, 0x80, 0xFB, 0x02, 0x74, 0x0D,
        0x80, 0xFB, 0x03, 0x74, 0x10, 0xB8, 0xF9, 0xFF, 0xFF, 0xFF, 0x5A, 0x5B, 0xC3, 0xE8, 0xE4,
        0xC2, 0x01, 0x00, 0x5A, 0x5B, 0xC3, 0x51, 0x50, 0xFF, 0x15, 0xB8, 0x6D, 0x9E, 0x00, 0x59,
        0x5A, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x52, 0x6A, 0x00, 0x2E, 0xFF, 0x15, 0xAC, 0xF7, 0x58, 0x00, 0x83, 0xF8, 0x07, 0x74,
        0x05, 0x31, 0xC0, 0x5A, 0x59, 0xC3, 0x6A, 0x01, 0x2E, 0xFF, 0x15, 0xAC, 0xF7, 0x58, 0x00,
        0x3D, 0x01, 0x0D, 0x00, 0x00, 0x7C, 0xEB, 0x3D, 0x04, 0x0D, 0x00, 0x00, 0x7F, 0xE4, 0xBA,
        0x2C, 0x5D, 0x5C, 0x00, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0x15, 0x58, 0x43, 0x5C, 0x00,
        0x5A, 0x59, 0xC3,
    ],
    &[
        0x52, 0x8B, 0x15, 0x44, 0x62, 0x5C, 0x00, 0xF7, 0xD0, 0x85, 0xD2, 0x74, 0x2E, 0x85, 0xC0,
        0x7C, 0x2A, 0x3B, 0x05, 0x40, 0x62, 0x5C, 0x00, 0x7D, 0x22, 0x89, 0xC2, 0xA1, 0x44, 0x62,
        0x5C, 0x00, 0xC1, 0xE2, 0x05, 0x01, 0xD0, 0x80, 0x38, 0x00, 0x74, 0x11, 0x31, 0xD2, 0x8A,
        0x50, 0x02, 0x85, 0xD2, 0x74, 0x04, 0xC6, 0x40, 0x02, 0x00, 0x89, 0xD0, 0x5A, 0xC3, 0x31,
        0xC0, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x31, 0xD2, 0x89, 0x55, 0xFC, 0xEB, 0x06, 0x8B,
        0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x27, 0x7D, 0x21, 0x8B, 0x45, 0xFC, 0x80,
        0xB8, 0x98, 0xEF, 0x5C, 0x00, 0x02, 0x75, 0xE8, 0x8B, 0x45, 0xFC, 0xE8, 0xF2, 0x4F, 0x00,
        0x00, 0x8B, 0x45, 0xFC, 0x30, 0xF6, 0x88, 0xB0, 0x98, 0xEF, 0x5C, 0x00, 0xEB, 0xD3, 0x89,
        0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0xE8, 0x38, 0x44, 0x0C, 0x00, 0xE8, 0xA3, 0xF8, 0xFF, 0xFF, 0xE8, 0x2E,
        0x44, 0x0C, 0x00, 0xE8, 0xE9, 0x71, 0x09, 0x00, 0xE8, 0xD4, 0xF4, 0xFF, 0xFF, 0xE8, 0x1F,
        0x44, 0x0C, 0x00, 0xF6, 0x05, 0xC0, 0x87, 0x82, 0x00, 0x01, 0x74, 0x05, 0xE8, 0x31, 0xF6,
        0xFF, 0xFF, 0xE8, 0x8C, 0xFC, 0xFF, 0xFF, 0xE8, 0x07, 0xFF, 0xFF, 0xFF, 0xE8, 0x02, 0x44,
        0x0C, 0x00, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x44, 0x16, 0x00, 0x00, 0x89, 0x45, 0xFC, 0xBA, 0x40,
        0x16, 0x00, 0x00, 0x8D, 0x85, 0xBC, 0xE9, 0xFF, 0xFF, 0xE8, 0x1F, 0x40, 0x03, 0x00, 0xC7,
        0x85, 0xBC, 0xE9, 0xFF, 0xFF, 0x01, 0x00, 0x00, 0x00, 0xC7, 0x45, 0xD4, 0xF0, 0x3B, 0x51,
        0x00, 0x8D, 0x85, 0xBC, 0xE9, 0xFF, 0xFF, 0xE8, 0x87, 0x31, 0xF5, 0xFF, 0x31, 0xC0, 0x89,
        0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x31, 0xD2, 0x89, 0x55,
        0xFC, 0x83, 0x3D, 0x94, 0x36, 0x85, 0x00, 0x00, 0x75, 0x21, 0x52, 0xFF, 0x15, 0xF0, 0x5F,
        0x82, 0x00, 0x83, 0xC4, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xF8, 0x83, 0x78, 0x54, 0x00,
        0x74, 0x0B, 0x8B, 0x45, 0xFC, 0x31, 0xD2, 0x8B, 0x4D, 0xF8, 0xFF, 0x51, 0x54, 0x89, 0xEC,
        0x5D, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xF4, 0x8D,
        0x5D, 0xFC, 0x8D, 0x55, 0xF8, 0xE8, 0x07, 0xE3, 0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x11, 0x68,
        0x80, 0xF6, 0x59, 0x00, 0xE8, 0xD9, 0x2C, 0xED, 0xFF, 0x83, 0xC4, 0x04, 0x31, 0xC0, 0xEB,
        0x0C, 0x8B, 0x45, 0xF8, 0x8B, 0x40, 0x24, 0x8B, 0x55, 0xF8, 0x2B, 0x42, 0x20, 0x89, 0xEC,
        0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x56, 0x57, 0x89, 0xC3, 0x89, 0xD6, 0x6A, 0x01, 0x2E, 0xFF, 0x15, 0xB4, 0xF7,
        0x58, 0x00, 0x29, 0xF0, 0x89, 0xC2, 0xC1, 0xFA, 0x1F, 0x2B, 0xC2, 0xD1, 0xF8, 0x6A, 0x00,
        0x89, 0xC7, 0x2E, 0xFF, 0x15, 0xB4, 0xF7, 0x58, 0x00, 0x29, 0xD8, 0x89, 0xC2, 0xC1, 0xFA,
        0x1F, 0x2B, 0xC2, 0xD1, 0xF8, 0x89, 0xF1, 0x89, 0xFA, 0xE8, 0xF5, 0xFE, 0xFF, 0xFF, 0x5F,
        0x5E, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x89, 0xC1, 0xBA, 0x20, 0x00, 0x00, 0x00, 0xB8, 0xD8, 0xAA, 0x5A,
        0x00, 0x8B, 0x1D, 0x98, 0x39, 0x5C, 0x00, 0xBE, 0x01, 0x00, 0x00, 0x00, 0xE8, 0xB0, 0x60,
        0xFD, 0xFF, 0x89, 0x41, 0x34, 0x85, 0xC0, 0x75, 0x09, 0x31, 0xF6, 0x89, 0xF0, 0x5E, 0x5A,
        0x59, 0x5B, 0xC3, 0x31, 0xDB, 0x31, 0xD2, 0xE8, 0x87, 0xE5, 0xFF, 0xFF, 0x89, 0xF0, 0x5E,
        0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[0xC3],
    &[0xC3],
];

/// Direct `call rel32` instructions as `(offset-in-body, target)`.
pub const R612DX_CALLS: [&[(u8, u32)]; 28] = [
    &[(23, 0x54DA18)],
    &[(46, 0x42E1F0)],
    &[(50, 0x537530)],
    &[],
    &[(38, 0x404360)],
    &[
        (4, 0x427D90),
        (25, 0x429AC0),
        (49, 0x429AC0),
        (54, 0x427DD0),
    ],
    &[(13, 0x5699A0), (47, 0x5699A8)],
    &[(24, 0x549CC4)],
    &[(24, 0x4185C0), (48, 0x4038C0)],
    &[(21, 0x4EFE50), (46, 0x545B30)],
    &[(21, 0x545B30), (46, 0x545B30)],
    &[(13, 0x4CEE80)],
    &[],
    &[(22, 0x523810), (41, 0x5234E0)],
    &[],
    &[(46, 0x545B30), (53, 0x545020)],
    &[(43, 0x5656D4)],
    &[],
    &[],
    &[(41, 0x42CDF0)],
    &[
        (3, 0x4F7340),
        (8, 0x4327B0),
        (13, 0x4F7340),
        (18, 0x4CA100),
        (23, 0x4323F0),
        (28, 0x4F7340),
        (42, 0x432560),
        (47, 0x432BC0),
        (52, 0x432E40),
        (57, 0x4F7340),
    ],
    &[(24, 0x547C8C), (52, 0x466E10)],
    &[],
    &[(20, 0x52C700), (34, 0x4010E0)],
    &[(54, 0x54F1C0)],
    &[(27, 0x545990), (52, 0x56DE80)],
    &[],
    &[],
];

// ---------------------------------------------------------------------------
// Dump-observed globals (7 values in R612DX_DUMPS order).
// ---------------------------------------------------------------------------

/// `R612DX_FMT_596FC2` = 0x00596FC2 (NUL-terminated C string).
pub const R612DX_FMT_596FC2: [&str; 7] = [" %f", " %f", " %f", " %f", " %f", " %f", " %f"];

/// `R612DX_DWORD_8288B0` = 0x008288B0.
pub const R612DX_DWORD_8288B0: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

/// `R612DX_DWORD_8288B8` = 0x008288B8.
pub const R612DX_DWORD_8288B8: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

/// `R612DX_DWORD_828E50` = 0x00828E50.
pub const R612DX_DWORD_828E50: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

/// `R612DX_DWORD_5CF098` = 0x005CF098.
pub const R612DX_DWORD_5CF098: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

/// `R612DX_DWORD_7C3D00` = 0x007C3D00.
pub const R612DX_DWORD_7C3D00: [u32; 7] = [
    0x00000064, 0x00000064, 0x00000064, 0x00000064, 0x00000064, 0x00000061, 0x00000061,
];

/// `R612DX_BYTE_5C6204` = 0x005C6204.
pub const R612DX_BYTE_5C6204: [u8; 7] = [0x2F, 0x2C, 0x2C, 0x2F, 0x2E, 0x10, 0x2F];

/// `R612DX_PTR_9EF3B8` = 0x009EF3B8.
pub const R612DX_PTR_9EF3B8: [u32; 7] = [
    0x000004A0, 0x000004A0, 0x000004A0, 0x000004A0, 0x000004A0, 0x00000020, 0x000004A0,
];

/// `R612DX_DWORD_7C4BEC` = 0x007C4BEC.
pub const R612DX_DWORD_7C4BEC: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

/// `R612DX_BYTES_5C4180` = 0x005C4180 (16 bytes).
pub const R612DX_BYTES_5C4180: [[u8; 16]; 7] = [
    [
        0x00, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x03, 0x03, 0x03, 0x03, 0x03,
        0x01,
    ],
    [
        0x00, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x03, 0x03, 0x03, 0x03, 0x03,
        0x01,
    ],
    [
        0x00, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x03, 0x03, 0x03, 0x03, 0x03,
        0x01,
    ],
    [
        0x00, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x03, 0x03, 0x03, 0x03, 0x03,
        0x01,
    ],
    [
        0x00, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x03, 0x03, 0x03, 0x03, 0x03,
        0x01,
    ],
    [
        0x00, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x03, 0x03, 0x03, 0x03, 0x03,
        0x01,
    ],
    [
        0x00, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x03, 0x03, 0x03, 0x03, 0x03,
        0x01,
    ],
];

/// `R612DX_PTR_5C6244` = 0x005C6244.
pub const R612DX_PTR_5C6244: [u32; 7] = [
    0x1BC20000, 0x1BB50000, 0x1BB50000, 0x1BB60000, 0x1BB40000, 0x1BCA0000, 0x18F90000,
];

/// `R612DX_DWORD_5C6240` = 0x005C6240.
pub const R612DX_DWORD_5C6240: [u32; 7] = [
    0x00000040, 0x00000040, 0x00000040, 0x00000040, 0x00000040, 0x00000040, 0x00000040,
];

/// `R612DX_BYTES_5CEF98` = 0x005CEF98 (39 bytes).
pub const R612DX_BYTES_5CEF98: [[u8; 39]; 7] = [
    [
        0x00, 0x00, 0x00, 0x00, 0x01, 0x01, 0x01, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x01, 0x01, 0x01, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x01, 0x01, 0x01, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x01, 0x01, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x01, 0x01, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x01, 0x01, 0x01, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    ],
];

/// `R612DX_DWORD_8287C0` = 0x008287C0.
pub const R612DX_DWORD_8287C0: [u32; 7] = [
    0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008,
];

/// `R612DX_DWORD_853694` = 0x00853694.
pub const R612DX_DWORD_853694: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

/// `R612DX_PTR_58F7AC` = 0x0058F7AC.
pub const R612DX_PTR_58F7AC: [u32; 7] = [
    0x76480E60, 0x76480E60, 0x76480E60, 0x76480E60, 0x76480E60, 0x776C0E60, 0x776C0E60,
];

/// `R612DX_PTR_58F7B4` = 0x0058F7B4.
pub const R612DX_PTR_58F7B4: [u32; 7] = [
    0x76425710, 0x76425710, 0x76425710, 0x76425710, 0x76425710, 0x77665710, 0x77665710,
];

/// `R612DX_PTR_9E6DB8` = 0x009E6DB8.
pub const R612DX_PTR_9E6DB8: [u32; 7] = [
    0x1BEF3284, 0x1BE23284, 0x1BE23284, 0x1BE33284, 0x1BE13284, 0x1C0B3284, 0x19263284,
];

/// `R612DX_BYTE_9E6DC5` = 0x009E6DC5.
pub const R612DX_BYTE_9E6DC5: [u8; 7] = [0x02, 0x02, 0x02, 0x02, 0x02, 0x00, 0x00];

/// `R612DX_BYTE_9E6DD5` = 0x009E6DD5.
pub const R612DX_BYTE_9E6DD5: [u8; 7] = [0x02, 0x00, 0x00, 0x02, 0x02, 0x00, 0x00];

/// `R612DX_BYTE_9E6DE5` = 0x009E6DE5.
pub const R612DX_BYTE_9E6DE5: [u8; 7] = [0x00, 0x02, 0x02, 0x00, 0x00, 0x00, 0x00];

/// `R612DX_BYTE_9E6DF5` = 0x009E6DF5.
pub const R612DX_BYTE_9E6DF5: [u8; 7] = [0x02, 0x02, 0x02, 0x02, 0x02, 0x00, 0x00];

/// `R612DX_DWORD_825EBC` = 0x00825EBC.
pub const R612DX_DWORD_825EBC: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

/// `R612DX_DWORD_825FF0` = 0x00825FF0.
pub const R612DX_DWORD_825FF0: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

/// `R612DX_DWORD_64F1B0` = 0x0064F1B0.
pub const R612DX_DWORD_64F1B0: [u32; 7] = [
    0x05C37008, 0x032A7008, 0x03357008, 0x032C7008, 0x032A7008, 0x00000000, 0x03227008,
];

/// `R612DX_DWORD_64F1A8` = 0x0064F1A8.
pub const R612DX_DWORD_64F1A8: [u32; 7] = [
    0x05BAD740, 0x0321D740, 0x032CD740, 0x0323D740, 0x0321D740, 0x00000000, 0x0319D740,
];

/// `R612DX_DWORD_5CF3A8` = 0x005CF3A8.
pub const R612DX_DWORD_5CF3A8: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

/// `R612DX_DWORD_5CF3AC` = 0x005CF3AC.
pub const R612DX_DWORD_5CF3AC: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

/// `R612DX_BYTES_8264FC` = 0x008264FC (16 bytes).
pub const R612DX_BYTES_8264FC: [[u8; 16]; 7] = [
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

/// `R612DX_CSTR_5AAAD8` = 0x005AAAD8 (NUL-terminated C string).
pub const R612DX_CSTR_5AAAD8: [&str; 7] = [
    "LAYER", "LAYER", "LAYER", "LAYER", "LAYER", "LAYER", "LAYER",
];

/// `R612DX_DWORD_5C3998` = 0x005C3998.
pub const R612DX_DWORD_5C3998: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

/// `R612DX_CSTR_59F680` = 0x0059F680 (NUL-terminated C string).
pub const R612DX_CSTR_59F680: [&str; 7] = [
    "STREAM_buffersize - invalid stream handle\n",
    "STREAM_buffersize - invalid stream handle\n",
    "STREAM_buffersize - invalid stream handle\n",
    "STREAM_buffersize - invalid stream handle\n",
    "STREAM_buffersize - invalid stream handle\n",
    "STREAM_buffersize - invalid stream handle\n",
    "STREAM_buffersize - invalid stream handle\n",
];

/// `R612DX_DWORD_5C4358` = 0x005C4358.
pub const R612DX_DWORD_5C4358: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

/// `R612DX_BYTES_5C5D2C` = 0x005C5D2C (8 bytes).
pub const R612DX_BYTES_5C5D2C: [[u8; 8]; 7] = [
    [0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08],
    [0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08],
    [0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08],
    [0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08],
    [0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08],
    [0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08],
    [0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08],
];

// Decode the `call rel32` target stored at `off` in a dumped body.
pub fn r612dx_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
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

/// `sub_48E7C0` @ 0x0048E7C0: `n = sscanf_(a1, " %f", &v)`; returns the parsed
/// f32 when `n == 1`, otherwise 0.0 (x87 `fld dword` of the stack slot).
pub const R612DX_48E7C0_FMT: u32 = 0x0059_6FC2;

pub fn r612dx_48e7c0(a1: u32, parse: impl FnOnce(u32, &[u8], &mut f32) -> i32) -> f32 {
    let mut v = 0.0f32;
    let n = parse(a1, R612DX_FMT_596FC2[0].as_bytes(), &mut v);
    if n == 1 {
        v
    } else {
        0.0
    }
}

/// `sub_505FB0` @ 0x00505FB0: when `dword_8288B0 != 0`, stores 1 to
/// `dword_8288B8` and `dword_828E50 = sub_42E1F0(eax=[0x5CF098], edx=0x10,
/// ecx=[0x7C3D00], ebx=0, stack 0x40)`.  Returns `(8288B8, 828E50)`.
pub const R612DX_505FB0_EDX: u32 = 0x10;
pub const R612DX_505FB0_STACK: u32 = 0x40;

pub fn r612dx_505fb0(
    guard_8288b0: u32,
    arg_eax_5cf098: u32,
    arg_ecx_7c3d00: u32,
    alloc: impl FnOnce(u32, u32, u32, u32, u32) -> u32,
) -> Option<(u32, u32)> {
    if guard_8288b0 == 0 {
        return None;
    }
    let r = alloc(
        arg_eax_5cf098,
        R612DX_505FB0_EDX,
        arg_ecx_7c3d00,
        0,
        R612DX_505FB0_STACK,
    );
    Some((1, r))
}

/// `sub_537890` @ 0x00537890: forwards `a1..a9` (eax, edx, ecx, ebx, five
/// stack words) unchanged to `sub_537530` and returns its AX (`ret 0x14`).
pub fn r612dx_537890(args: [u32; 9], callee: impl FnOnce([u32; 9]) -> i32) -> i16 {
    callee(args) as i16
}

/// `sub_563D88` @ 0x00563D88: bumps `byte_5C6204` (skipping 0) until the value
/// is not equal to byte[+0x37] of any of the 32 records (stride 0x64) at
/// `dword_9EF3B8` whose byte[+0x0C] is non-zero; stores and returns the byte.
pub fn r612dx_563d88(current: u8, taken: impl Fn(u8) -> bool) -> u8 {
    let mut v = current;
    loop {
        v = v.wrapping_add(1);
        if v == 0 {
            v = 1;
        }
        if !taken(v) {
            return v;
        }
    }
}

/// `sub_404740` @ 0x00404740: `p = dword[a1+0x774]`; returns 1 iff `p != 0`,
/// `byte[p] == 0`, and `sub_404360(a1, a2) != 0`.
pub const R612DX_404740_FIELD: u32 = 0x774;

pub fn r612dx_404740(
    a1: u32,
    a2: u32,
    field_774: u32,
    read_byte: impl FnOnce(u32) -> u8,
    check: impl FnOnce(u32, u32) -> u32,
) -> u32 {
    if field_774 == 0 || read_byte(field_774) != 0 {
        return 0;
    }
    u32::from(check(a1, a2) != 0)
}

/// `sub_429CE0` @ 0x00429CE0: calls `sub_427D90()`; when `dword_7C4BEC == 1`
/// calls `sub_429AC0(0,2)` then `sub_429AC0(1,2)`, else `sub_429AC0(0,4)`;
/// returns `sub_427DD0()`.
pub fn r612dx_429ce0(
    flag_7c4bec: u32,
    first: impl FnOnce(),
    mut step: impl FnMut(u32, u32),
    last: impl FnOnce() -> i32,
) -> i32 {
    first();
    if flag_7c4bec == 1 {
        step(0, 2);
        step(1, 2);
    } else {
        step(0, 4);
    }
    last()
}

/// `sub_569D68` @ 0x00569D68: `idx = (u8)(sub_5699A0(a1) + 1)`; loops while
/// `IsTable[0x5C4180][idx] & 2 != 0`, counting iterations; on exit, when
/// `byte[a1+0x10] & 2 == 0`, calls `sub_5699A8(idx, a1)`; returns the count.
pub fn r612dx_569d68(
    a1: u32,
    mut probe: impl FnMut(u32) -> u32,
    is_table: &[u8; 256],
    flag_10: u8,
    mut on_accept: impl FnMut(u32, u32),
) -> u32 {
    let mut count = 0u32;
    loop {
        let r = probe(a1);
        let idx = (r as u8).wrapping_add(1);
        if is_table[idx as usize] & 2 == 0 {
            if flag_10 & 2 == 0 {
                on_accept(idx as u32, a1);
            }
            return count;
        }
        count += 1;
    }
}

/// `sub_56EEA0` @ 0x0056EEA0: negative `a1` -> 0.  Looks up the record set
/// `sub_549CC4(a1 & 0xFF)`: `base = dword[v4]`, `count = (i8)byte[v4+0x16]`;
/// scans `count` 0x2C-byte entries for `dword[entry+4] == a1` and returns
/// `base + 0x2C*i`, else 0.
pub fn r612dx_56eea0<'a>(a1: i32, lookup: impl FnOnce(u8) -> Option<(u32, i32, &'a [u32])>) -> u32 {
    if a1 < 0 {
        return 0;
    }
    let Some((base, count, keys)) = lookup((a1 & 0xFF) as u8) else {
        return 0;
    };
    let mut i = 0i32;
    while i < count {
        if keys.get(i as usize).copied().unwrap_or(0) == a1 as u32 {
            return base.wrapping_add((i as u32).wrapping_mul(0x2C));
        }
        i += 1;
    }
    0
}

/// `sub_40CCC0` @ 0x0040CCC0: bit 0x10 of `byte[a1+0x1F8]` -> `sub_4185C0(a1)`;
/// else bit 0x20 -> `sub_4038C0(a1)`; else 0.
pub fn r612dx_40ccc0(
    a1: u32,
    flags_1f8: u8,
    call_4185c0: impl FnOnce(u32) -> i32,
    call_4038c0: impl FnOnce(u32) -> i32,
) -> i32 {
    if flags_1f8 & 0x10 != 0 {
        call_4185c0(a1)
    } else if flags_1f8 & 0x20 != 0 {
        call_4038c0(a1)
    } else {
        0
    }
}

/// `sub_430410` @ 0x00430410: if `dword_5CF3A8 != 0`, `sub_4EFE50(ptr)` and
/// store 0; if `dword_5CF3AC != 0`, `sub_545B30(ptr)` and store 0.  Returns
/// the last callee EAX, or `None` when neither slot was non-zero.
pub fn r612dx_430410(
    slot_5cf3a8: &mut u32,
    slot_5cf3ac: &mut u32,
    free_a: impl FnOnce(u32) -> i32,
    free_b: impl FnOnce(u32) -> i32,
) -> Option<i32> {
    let mut result = None;
    if *slot_5cf3a8 != 0 {
        let p = *slot_5cf3a8;
        result = Some(free_a(p));
        *slot_5cf3a8 = 0;
    }
    if *slot_5cf3ac != 0 {
        let p = *slot_5cf3ac;
        result = Some(free_b(p));
        *slot_5cf3ac = 0;
    }
    result
}

/// `sub_432F40` @ 0x00432F40: same two-slot free pattern as `sub_430410`
/// with `dword_64F1B0` and `dword_64F1A8`, both freed via `sub_545B30`.
pub fn r612dx_432f40(
    slot_64f1b0: &mut u32,
    slot_64f1a8: &mut u32,
    free_a: impl FnOnce(u32) -> i32,
    free_b: impl FnOnce(u32) -> i32,
) -> Option<i32> {
    let mut result = None;
    if *slot_64f1b0 != 0 {
        let p = *slot_64f1b0;
        result = Some(free_a(p));
        *slot_64f1b0 = 0;
    }
    if *slot_64f1a8 != 0 {
        let p = *slot_64f1a8;
        result = Some(free_b(p));
        *slot_64f1a8 = 0;
    }
    result
}

/// `sub_4D0040` @ 0x004D0040: `ptr = sub_4CEE80(a1)`; when `a1 == 0` or
/// `dword_7C4BEC == 1`, writes `(*ptr == 0) as u32` to `*ptr` and returns it;
/// otherwise returns `ptr` unchanged.
pub fn r612dx_4d0040(a1: u32, flag_7c4bec: u32, ptr: u32, slot: &mut u32) -> u32 {
    if a1 == 0 || flag_7c4bec == 1 {
        *slot = u32::from(*slot == 0);
        *slot
    } else {
        ptr
    }
}

/// `sub_4F2270` @ 0x004F2270: copies 16 bytes from `a2 + 2` to `0x8264FC`
/// (`movsd`x4 + `repne movsb`) and returns 16.
pub const R612DX_4F2270_DST: u32 = 0x0082_64FC;

pub fn r612dx_4f2270(src: &[u8; 18], dst: &mut [u8; 16]) -> u32 {
    dst.copy_from_slice(&src[2..18]);
    16
}

/// `sub_510C50` @ 0x00510C50: calls `sub_523810(a1)` writing 8 bytes to
/// `[ebp-0xC]`, calls `sub_5234E0(a1)`, then copies the first call's pair to
/// the ESI output pointer and returns that pointer.  The second call does not
/// touch the pair.
pub fn r612dx_510c50(
    a1: u32,
    first: impl FnOnce(u32) -> [u32; 2],
    second: impl FnOnce(u32),
) -> [u32; 2] {
    let out = first(a1);
    second(a1);
    out
}

/// `sub_517D70` @ 0x00517D70: `r = [0x825EBC](dword[a1+4], 0, 0)`; if
/// `dword[a1+0x54] != 0`, returns `callback(a1, 0)`, else `r`.
pub const R612DX_517D70_SLOT: u32 = 0x0082_5EBC;

pub fn r612dx_517d70(
    a1: u32,
    arg4: u32,
    cb_54: u32,
    indirect: impl FnOnce(u32, u32, u32) -> i32,
    callback: impl FnOnce(u32, u32) -> i32,
) -> i32 {
    let r = indirect(arg4, 0, 0);
    if cb_54 != 0 {
        callback(a1, 0)
    } else {
        r
    }
}

/// `sub_52A0A0` @ 0x0052A0A0: for `i < dword[a1+0xE0]` calls
/// `sub_545B30(dword[a1+0x48+8*i])`, then returns `sub_545020()`.
pub fn r612dx_52a0a0(
    base: u32,
    count: i32,
    mut item: impl FnMut(u32) -> u32,
    mut free: impl FnMut(u32),
    finish: impl FnOnce() -> i32,
) -> i32 {
    let mut i = 0i32;
    while i < count {
        let addr = base
            .wrapping_add(0x48)
            .wrapping_add((i as u32).wrapping_mul(8));
        free(item(addr));
        i += 1;
    }
    finish()
}

/// `sub_5493C0` @ 0x005493C0: `kind = byte[0x9E6DC0 + 16*a1 + 5]`; kind <= 2
/// -> `sub_5656D4()`, kind == 3 -> `[0x9E6DB8](a1)`, else -7.
pub const R612DX_5493C0_TABLE: u32 = 0x009E_6DC0;
pub const R612DX_5493C0_INDIRECT: u32 = 0x009E_6DB8;

pub fn r612dx_5493c0(
    a1: u32,
    kind: u8,
    low: impl FnOnce() -> i32,
    three: impl FnOnce(u32) -> i32,
) -> i32 {
    match kind {
        0..=2 => low(),
        3 => three(a1),
        _ => -7,
    }
}

/// `sub_55CDE0` @ 0x0055CDE0: `GetKeyboardType(0) == 7` and
/// `0xD01 <= GetKeyboardType(1) <= 0xD04` -> `dword_5C4358 = 0x5C5D2C`,
/// return 1; otherwise 0.
pub const R612DX_55CDE0_SLOT: u32 = 0x005C_4358;
pub const R612DX_55CDE0_VALUE: u32 = 0x005C_5D2C;

pub fn r612dx_55cde0(mut keyboard_type: impl FnMut(u32) -> i32, slot_5c4358: &mut u32) -> u32 {
    if keyboard_type(0) != 7 {
        return 0;
    }
    let t = keyboard_type(1);
    if !(0xD01..=0xD04).contains(&t) {
        return 0;
    }
    *slot_5c4358 = R612DX_55CDE0_VALUE;
    1
}

/// `sub_567C00` @ 0x00567C00: `idx = !a1`; returns 0 when the base pointer
/// `dword_5C6244` is 0, `idx < 0`, `idx >= dword_5C6240`, or `byte[rec] == 0`;
/// else returns `byte[rec+2]`, clearing it to 0 when non-zero (`rec = base +
/// 32*idx`).
pub fn r612dx_567c00(a1: u32, base_present: bool, count: u32, records: &mut [[u8; 32]]) -> u32 {
    if !base_present {
        return 0;
    }
    let idx = !a1 as i32;
    if idx < 0 || idx as u32 >= count {
        return 0;
    }
    let rec = &mut records[idx as usize];
    if rec[0] == 0 {
        return 0;
    }
    let v = rec[2] as u32;
    if v != 0 {
        rec[2] = 0;
    }
    v
}

/// `sub_427DD0` @ 0x00427DD0: scans 39 bytes at `0x5CEF98`; for each == 2
/// calls `sub_42CDF0()` and sets it to 0; returns the final loop index (38).
pub const R612DX_427DD0_TABLE: u32 = 0x005C_EF98;

pub fn r612dx_427dd0(table: &mut [u8; 39], mut on_two: impl FnMut(u32)) -> i32 {
    for i in 0..39 {
        if table[i] == 2 {
            on_two(i as u32);
            table[i] = 0;
        }
    }
    38
}

/// `sub_432F00` @ 0x00432F00: fixed call sequence with an optional
/// `sub_432560()` when `byte[0x8287C0] & 1`; returns the last `sub_4F7340`.
pub const R612DX_432F00_SEQ: [u32; 10] = [
    0x004F_7340,
    0x0043_27B0,
    0x004F_7340,
    0x004C_A100,
    0x0043_23F0,
    0x004F_7340,
    0x0043_2560,
    0x0043_2BC0,
    0x0043_2E40,
    0x004F_7340,
];

pub fn r612dx_432f00(flag_8287c0: u32, mut call: impl FnMut(u32) -> i32) -> i32 {
    let mut last = 0;
    for (i, &target) in R612DX_432F00_SEQ.iter().enumerate() {
        if i == 6 && flag_8287c0 & 1 == 0 {
            continue;
        }
        last = call(target);
    }
    last
}

/// `sub_513C50` @ 0x00513C50: zeroes a 0x1644-byte stack block (0x1640 via
/// `sub_547C8C`), stores `a1` at +0x1640, `1` at +0, `0x513BF0` at +0x1618,
/// calls `sub_466E10(buf)` and returns 0.
pub const R612DX_513C50_BLOCK: usize = 0x1644;
pub const R612DX_513C50_FILL: usize = 0x1640;
pub const R612DX_513C50_CALLBACK: u32 = 0x0051_3BF0;

pub fn r612dx_513c50(
    a1: u32,
    buf: &mut [u8; R612DX_513C50_BLOCK],
    dispatch: impl FnOnce(&[u8; R612DX_513C50_BLOCK]) -> i32,
) -> i32 {
    buf[..R612DX_513C50_FILL].fill(0);
    buf[R612DX_513C50_FILL..].copy_from_slice(&a1.to_le_bytes());
    buf[0..4].copy_from_slice(&1u32.to_le_bytes());
    buf[0x1618..0x161C].copy_from_slice(&R612DX_513C50_CALLBACK.to_le_bytes());
    let _ = dispatch(buf);
    0
}

/// `sub_518510` @ 0x00518510: when `dword_853694 == 0`, `r = [0x825FF0](0)`
/// and, if `dword[a1+0x54] != 0`, returns `callback(a1, 0)`, else `r`;
/// when the guard is non-zero returns `a1` untouched.
pub const R612DX_518510_GUARD: u32 = 0x0085_3694;
pub const R612DX_518510_SLOT: u32 = 0x0082_5FF0;

pub fn r612dx_518510(
    a1: u32,
    guard_853694: u32,
    cb_54: u32,
    indirect: impl FnOnce(u32) -> i32,
    callback: impl FnOnce(u32, u32) -> i32,
) -> i32 {
    if guard_853694 != 0 {
        return a1 as i32;
    }
    let r = indirect(0);
    if cb_54 != 0 {
        callback(a1, 0)
    } else {
        r
    }
}

/// `sub_52E3E0` @ 0x0052E3E0: `status = sub_52C700(a1, &v2, &v3)`; status 0
/// -> `dword[v2+0x24] - dword[v2+0x20]`; otherwise calls
/// `sub_4010E0(0x59F680)` and returns 0.
pub const R612DX_52E3E0_MSG: u32 = 0x0059_F680;

pub fn r612dx_52e3e0(
    a1: u32,
    lookup: impl FnOnce(u32) -> (i32, u32),
    field: impl Fn(u32, u32) -> i32,
    report: impl FnOnce(u32),
) -> i32 {
    let (status, ptr) = lookup(a1);
    if status == 0 {
        field(ptr, 0x24) - field(ptr, 0x20)
    } else {
        report(R612DX_52E3E0_MSG);
        0
    }
}

/// `sub_54F290` @ 0x0054F290: `y = (GetSystemMetrics(1) - a2) / 2` (signed,
/// truncating), `x = (GetSystemMetrics(0) - a1) / 2`, then
/// `sub_54F1C0(eax=x, edx=y, ecx=a2, stack a1)`.
pub const R612DX_54F290_METRICS_SLOT: u32 = 0x0058_F7B4;

pub fn r612dx_54f290(
    a1: i32,
    a2: i32,
    mut metrics: impl FnMut(i32) -> i32,
    place: impl FnOnce(i32, i32, i32, i32) -> i32,
) -> i32 {
    let y = (metrics(1) - a2) / 2;
    let x = (metrics(0) - a1) / 2;
    place(x, y, a2, a1)
}

/// `sub_56F8C0` @ 0x0056F8C0: `p = sub_545990(eax=0x5AAAD8 "LAYER", edx=0x20,
/// ebx=dword_5C3998, ecx=a1)`; stores `p` at `dword[a1+0x34]`; returns 0 when
/// `p == 0`, else calls `sub_56DE80(p, 0)` and returns 1.
pub const R612DX_56F8C0_NAME: u32 = 0x005A_AAD8;
pub const R612DX_56F8C0_SIZE: u32 = 0x20;

pub fn r612dx_56f8c0(
    a1: u32,
    layer_5c3998: u32,
    alloc: impl FnOnce(u32, u32, u32, u32) -> u32,
    init: impl FnOnce(u32, u32),
    field_34: &mut u32,
) -> u32 {
    let p = alloc(R612DX_56F8C0_NAME, R612DX_56F8C0_SIZE, layer_5c3998, a1);
    *field_34 = p;
    if p == 0 {
        return 0;
    }
    init(p, 0);
    1
}

/// `nullsub_11` @ 0x004F8018: one-byte `ret` (`0xC3`).
pub fn r612dx_nullsub_11() {}

/// `nullsub_12` @ 0x00547172: one-byte `ret` (`0xC3`).
pub fn r612dx_nullsub_12() {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn r612dx_code_bytes_and_call_targets_match_dump() {
        assert_eq!(R612DX_EAS.len(), 28);
        assert_eq!(R612DX_SIZES.len(), 28);
        assert_eq!(R612DX_CODE.len(), 28);
        assert_eq!(R612DX_CALLS.len(), 28);
        assert_eq!(R612DX_EAS[0], 0x0048_E7C0);
        assert_eq!(R612DX_SIZES[0], 61);
        assert_eq!(R612DX_EAS[27], 0x0054_7172);
        assert_eq!(R612DX_SIZES[27], 1);
        let mut calls = 0usize;
        for i in 0..28 {
            assert_eq!(
                R612DX_CODE[i].len(),
                R612DX_SIZES[i] as usize,
                "EA {:#x}",
                R612DX_EAS[i]
            );
            for &(off, target) in R612DX_CALLS[i] {
                assert_eq!(
                    r612dx_call_target(R612DX_CODE[i], R612DX_EAS[i], off as usize),
                    Some(target),
                    "EA {:#x} call at +{}",
                    R612DX_EAS[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 41);
        assert_eq!(
            R612DX_CODE_SHA256[0],
            "51a77fe000b94a08cdb5557f54dcca0c8bb565d7df9ef9e61abad100ec035eef"
        );
        assert_eq!(R612DX_CODE_FNV64[0], 0x2A04_EFE3_8E9A_CC2A);
        assert_eq!(R612DX_CODE[26], &[0xC3]);
        assert_eq!(R612DX_CODE[27], &[0xC3]);
        assert_eq!(R612DX_CODE_SHA256[26], R612DX_CODE_SHA256[27]);
        assert_eq!(R612DX_CODE_FNV64[26], R612DX_CODE_FNV64[27]);
        // The two one-byte bodies are byte-identical ret instructions.
        assert_eq!(R612DX_CODE[26], R612DX_CODE[27]);
    }

    #[test]
    fn r612dx_48e7c0_parses_float_or_returns_zero() {
        assert_eq!(R612DX_FMT_596FC2, [" %f"; 7]);
        let mut seen = (0u32, 0usize);
        let ret = r612dx_48e7c0(0x1234, |p, fmt, out| {
            seen = (p, fmt.len());
            *out = -1.25;
            1
        });
        assert_eq!(seen, (0x1234, 3));
        assert_eq!(ret, -1.25);
        assert_eq!(r612dx_48e7c0(0, |_, _, _| 0), 0.0);
        assert_eq!(
            r612dx_48e7c0(0, |_, _, out| {
                *out = 9.0;
                2
            }),
            0.0
        );
        assert_eq!(R612DX_CALLS[0], &[(23, 0x0054_DA18)]);
    }

    #[test]
    fn r612dx_505fb0_allocates_16x64_when_8288b0_nonzero() {
        assert_eq!(R612DX_DWORD_8288B0, [0; 7]);
        assert_eq!(R612DX_DWORD_8288B8, [0; 7]);
        assert_eq!(R612DX_DWORD_828E50, [0; 7]);
        assert_eq!(R612DX_DWORD_5CF098, [0; 7]);
        assert_eq!(
            R612DX_DWORD_7C3D00,
            [0x64, 0x64, 0x64, 0x64, 0x64, 0x61, 0x61]
        );
        for i in 0..7 {
            let ret = r612dx_505fb0(
                R612DX_DWORD_8288B0[i],
                R612DX_DWORD_5CF098[i],
                R612DX_DWORD_7C3D00[i],
                |_, _, _, _, _| panic!("alloc must not run for dump {i}"),
            );
            assert_eq!(ret, None);
        }
        let mut args = (0u32, 0u32, 0u32, 0u32, 0u32);
        let ret = r612dx_505fb0(1, 0x11, 0x22, |a, b, c, d, e| {
            args = (a, b, c, d, e);
            0x99
        });
        assert_eq!(args, (0x11, 0x10, 0x22, 0, 0x40));
        assert_eq!(ret, Some((1, 0x99)));
        assert_eq!(R612DX_CALLS[1], &[(46, 0x0042_E1F0)]);
    }

    #[test]
    fn r612dx_537890_forwards_nine_args_and_returns_ax() {
        let args = [1u32, 2, 3, 4, 5, 6, 7, 8, 9];
        let mut seen = [0u32; 9];
        let ret = r612dx_537890(args, |a| {
            seen = a;
            0x1234_5678
        });
        assert_eq!(seen, args);
        assert_eq!(ret, 0x5678);
        assert_eq!(R612DX_CALLS[2], &[(50, 0x0053_7530)]);
    }

    #[test]
    fn r612dx_563d88_picks_next_nonzero_unused_byte() {
        assert_eq!(
            R612DX_BYTE_5C6204,
            [0x2F, 0x2C, 0x2C, 0x2F, 0x2E, 0x10, 0x2F]
        );
        assert_eq!(
            R612DX_PTR_9EF3B8,
            [0x4A0, 0x4A0, 0x4A0, 0x4A0, 0x4A0, 0x20, 0x4A0]
        );
        for i in 0..7 {
            let next = R612DX_BYTE_5C6204[i].wrapping_add(1);
            assert_eq!(
                r612dx_563d88(R612DX_BYTE_5C6204[i], |_| false),
                next,
                "dump {i}"
            );
        }
        assert_eq!(r612dx_563d88(5, |v| v == 6), 7);
        assert_eq!(r612dx_563d88(0xFF, |v| v == 1), 2);
        assert_eq!(r612dx_563d88(0, |v| v == 1), 2);
    }

    #[test]
    fn r612dx_404740_requires_field_774_nul_and_check() {
        assert_eq!(R612DX_CALLS[4], &[(38, 0x0040_4360)]);
        assert_eq!(R612DX_404740_FIELD, 0x774);
        let mut read = 0;
        let mut check = 0;
        assert_eq!(
            r612dx_404740(
                0x20,
                0x30,
                0,
                |_| {
                    read += 1;
                    0
                },
                |_, _| {
                    check += 1;
                    1
                }
            ),
            0
        );
        assert_eq!((read, check), (0, 0));
        assert_eq!(r612dx_404740(0x20, 0x30, 0x100, |_| 1, |_, _| 1), 0);
        assert_eq!(
            r612dx_404740(
                0x20,
                0x30,
                0x100,
                |_| 0,
                |a, b| {
                    assert_eq!((a, b), (0x20, 0x30));
                    0
                }
            ),
            0
        );
        assert_eq!(r612dx_404740(0x20, 0x30, 0x100, |_| 0, |_, _| 1), 1);
    }

    #[test]
    fn r612dx_429ce0_runs_427d90_steps_and_427dd0() {
        assert_eq!(R612DX_DWORD_7C4BEC, [0; 7]);
        assert_eq!(
            R612DX_CALLS[5],
            &[
                (4, 0x0042_7D90),
                (25, 0x0042_9AC0),
                (49, 0x0042_9AC0),
                (54, 0x0042_7DD0)
            ]
        );
        let log = RefCell::new(Vec::<String>::new());
        let ret = r612dx_429ce0(
            0,
            || log.borrow_mut().push("first".into()),
            |a, b| log.borrow_mut().push(format!("step {a} {b}")),
            || {
                log.borrow_mut().push("last".into());
                7
            },
        );
        assert_eq!(ret, 7);
        assert_eq!(*log.borrow(), ["first", "step 0 4", "last"]);
        let log = RefCell::new(Vec::<String>::new());
        let ret = r612dx_429ce0(
            1,
            || log.borrow_mut().push("first".into()),
            |a, b| log.borrow_mut().push(format!("step {a} {b}")),
            || {
                log.borrow_mut().push("last".into());
                9
            },
        );
        assert_eq!(ret, 9);
        assert_eq!(*log.borrow(), ["first", "step 0 2", "step 1 2", "last"]);
    }

    #[test]
    fn r612dx_569d68_counts_table_bit1_runs_and_may_call_5699a8() {
        assert_eq!(
            R612DX_BYTES_5C4180[0],
            [0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 3, 3, 3, 3, 3, 1]
        );
        for i in 1..7 {
            assert_eq!(R612DX_BYTES_5C4180[i], R612DX_BYTES_5C4180[0], "dump {i}");
        }
        assert_eq!(R612DX_CALLS[6], &[(13, 0x0056_99A0), (47, 0x0056_99A8)]);
        let mut table = [0u8; 256];
        table[..16].copy_from_slice(&R612DX_BYTES_5C4180[0]);
        let seq = [9u32, 10, 11, 12, 13, 14];
        let mut k = 0usize;
        let mut accepted = Vec::new();
        let count = r612dx_569d68(
            0x1234,
            |a1| {
                assert_eq!(a1, 0x1234);
                let v = seq[k];
                k += 1;
                v
            },
            &table,
            0,
            |idx, a1| accepted.push((idx, a1)),
        );
        assert_eq!(count, 5);
        assert_eq!(accepted, vec![(15, 0x1234)]);
        let mut k = 0usize;
        let mut accepted = 0;
        let count = r612dx_569d68(
            0x1234,
            |_| {
                let v = seq[k];
                k += 1;
                v
            },
            &table,
            2,
            |_, _| accepted += 1,
        );
        assert_eq!((count, accepted), (5, 0));
    }

    #[test]
    fn r612dx_56eea0_scans_44_byte_entries_by_id() {
        assert_eq!(R612DX_CALLS[7], &[(24, 0x0054_9CC4)]);
        assert_eq!(
            r612dx_56eea0(-1, |_| panic!("negative id must not lookup")),
            0
        );
        assert_eq!(r612dx_56eea0(5, |_| None), 0);
        let keys = [10u32, 11, 12, 13];
        assert_eq!(
            r612dx_56eea0(12, |_| Some((0x1000, 4, &keys))),
            0x1000 + 2 * 44
        );
        assert_eq!(r612dx_56eea0(99, |_| Some((0x1000, 4, &keys))), 0);
        assert_eq!(r612dx_56eea0(10, |_| Some((0x1000, 0, &keys))), 0);
        assert_eq!(r612dx_56eea0(10, |_| Some((0x1000, -1, &keys))), 0);
        let mut seen = 0u8;
        assert_eq!(
            r612dx_56eea0(0x1FF, |b| {
                seen = b;
                Some((0x2000, 1, &keys))
            }),
            0
        );
        assert_eq!(seen, 0xFF);
    }

    #[test]
    fn r612dx_40ccc0_dispatches_on_1f8_bits_10_20() {
        assert_eq!(R612DX_CALLS[8], &[(24, 0x0041_85C0), (48, 0x0040_38C0)]);
        assert_eq!(
            r612dx_40ccc0(
                0x77,
                0x10,
                |a| {
                    assert_eq!(a, 0x77);
                    11
                },
                |_| panic!()
            ),
            11
        );
        assert_eq!(
            r612dx_40ccc0(0x77, 0x30, |_| 11, |_| panic!("0x10 has priority")),
            11
        );
        assert_eq!(
            r612dx_40ccc0(
                0x77,
                0x20,
                |_| panic!(),
                |a| {
                    assert_eq!(a, 0x77);
                    22
                }
            ),
            22
        );
        assert_eq!(r612dx_40ccc0(0x77, 0xCF, |_| panic!(), |_| panic!()), 0);
    }

    #[test]
    fn r612dx_430410_frees_and_clears_two_slots() {
        assert_eq!(R612DX_DWORD_5CF3A8, [0; 7]);
        assert_eq!(R612DX_DWORD_5CF3AC, [0; 7]);
        assert_eq!(R612DX_CALLS[9], &[(21, 0x004E_FE50), (46, 0x0054_5B30)]);
        for i in 0..7 {
            let mut a = R612DX_DWORD_5CF3A8[i];
            let mut b = R612DX_DWORD_5CF3AC[i];
            let ret = r612dx_430410(
                &mut a,
                &mut b,
                |_| panic!("free_a must not run for dump {i}"),
                |_| panic!("free_b must not run for dump {i}"),
            );
            assert_eq!(ret, None);
        }
        let mut a = 0x111u32;
        let mut b = 0x222u32;
        let seen = RefCell::new(Vec::new());
        let ret = r612dx_430410(
            &mut a,
            &mut b,
            |p| {
                seen.borrow_mut().push(("a", p));
                5
            },
            |p| {
                seen.borrow_mut().push(("b", p));
                6
            },
        );
        assert_eq!(ret, Some(6));
        assert_eq!((a, b), (0, 0));
        assert_eq!(*seen.borrow(), vec![("a", 0x111), ("b", 0x222)]);
        let mut a = 0u32;
        let mut b = 0x222u32;
        let seen = RefCell::new(Vec::new());
        let ret = r612dx_430410(
            &mut a,
            &mut b,
            |_| panic!(),
            |p| {
                seen.borrow_mut().push(p);
                6
            },
        );
        assert_eq!((ret, b), (Some(6), 0));
        assert_eq!(*seen.borrow(), vec![0x222]);
        let mut a = 0x111u32;
        let mut b = 0u32;
        let ret = r612dx_430410(&mut a, &mut b, |_| 5, |_| panic!());
        assert_eq!((ret, a), (Some(5), 0));
    }

    #[test]
    fn r612dx_432f40_frees_and_clears_two_slots() {
        assert_eq!(
            R612DX_DWORD_64F1B0,
            [
                0x05C3_7008,
                0x032A_7008,
                0x0335_7008,
                0x032C_7008,
                0x032A_7008,
                0,
                0x0322_7008
            ]
        );
        assert_eq!(
            R612DX_DWORD_64F1A8,
            [
                0x05BA_D740,
                0x0321_D740,
                0x032C_D740,
                0x0323_D740,
                0x0321_D740,
                0,
                0x0319_D740
            ]
        );
        assert_eq!(R612DX_CALLS[10], &[(21, 0x0054_5B30), (46, 0x0054_5B30)]);
        for i in 0..7 {
            let orig = (R612DX_DWORD_64F1B0[i], R612DX_DWORD_64F1A8[i]);
            let mut a = orig.0;
            let mut b = orig.1;
            let seen = RefCell::new(Vec::new());
            let ret = r612dx_432f40(
                &mut a,
                &mut b,
                |p| {
                    seen.borrow_mut().push(p);
                    0x55
                },
                |p| {
                    seen.borrow_mut().push(p);
                    0x55
                },
            );
            assert_eq!((a, b), (0, 0), "dump {i}");
            let mut expect = Vec::new();
            if orig.0 != 0 {
                expect.push(orig.0);
            }
            if orig.1 != 0 {
                expect.push(orig.1);
            }
            assert_eq!(*seen.borrow(), expect, "dump {i}");
            assert_eq!(ret.is_some(), !expect.is_empty(), "dump {i}");
        }
    }

    #[test]
    fn r612dx_4d0040_inverts_slot_when_a1_zero_or_flag_one() {
        assert_eq!(R612DX_DWORD_7C4BEC, [0; 7]);
        assert_eq!(R612DX_CALLS[11], &[(13, 0x004C_EE80)]);
        let mut slot = 0u32;
        assert_eq!(r612dx_4d0040(0, 0, 0x5000, &mut slot), 1);
        assert_eq!(slot, 1);
        let mut slot = 5u32;
        assert_eq!(r612dx_4d0040(0, 0, 0x5000, &mut slot), 0);
        assert_eq!(slot, 0);
        let mut slot = 7u32;
        assert_eq!(r612dx_4d0040(0x10, 1, 0x5000, &mut slot), 0);
        assert_eq!(slot, 0);
        let mut slot = 0u32;
        assert_eq!(r612dx_4d0040(0x10, 1, 0x5000, &mut slot), 1);
        assert_eq!(slot, 1);
        let mut slot = 9u32;
        assert_eq!(r612dx_4d0040(0x10, 0, 0x5000, &mut slot), 0x5000);
        assert_eq!(slot, 9);
    }

    #[test]
    fn r612dx_4f2270_copies_16_bytes_from_a2_plus_2() {
        for i in 0..7 {
            assert_eq!(R612DX_BYTES_8264FC[i], [0u8; 16], "dump {i}");
        }
        assert_eq!(R612DX_4F2270_DST, 0x0082_64FC);
        let mut src = [0u8; 18];
        for (i, b) in src.iter_mut().enumerate() {
            *b = i as u8;
        }
        let mut dst = [0xAAu8; 16];
        assert_eq!(r612dx_4f2270(&src, &mut dst), 16);
        assert_eq!(
            dst,
            [2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17]
        );
    }

    #[test]
    fn r612dx_510c50_returns_first_8_byte_result_after_second_call() {
        assert_eq!(R612DX_CALLS[13], &[(22, 0x0052_3810), (41, 0x0052_34E0)]);
        let log = RefCell::new(Vec::<String>::new());
        let out = r612dx_510c50(
            0x77,
            |a| {
                log.borrow_mut().push(format!("first {a}"));
                [0x1111, 0x2222]
            },
            |a| log.borrow_mut().push(format!("second {a}")),
        );
        assert_eq!(out, [0x1111, 0x2222]);
        assert_eq!(*log.borrow(), ["first 119", "second 119"]);
    }

    #[test]
    fn r612dx_517d70_calls_825ebc_then_cb_54() {
        assert_eq!(R612DX_DWORD_825EBC, [0; 7]);
        let mut seen = (0u32, 0u32, 0u32);
        let ret = r612dx_517d70(
            0x100,
            0x200,
            0,
            |a, b, c| {
                seen = (a, b, c);
                9
            },
            |_, _| panic!(),
        );
        assert_eq!(seen, (0x200, 0, 0));
        assert_eq!(ret, 9);
        let ret = r612dx_517d70(
            0x100,
            0x200,
            0x54,
            |_, _, _| 9,
            |a, b| {
                assert_eq!((a, b), (0x100, 0));
                77
            },
        );
        assert_eq!(ret, 77);
    }

    #[test]
    fn r612dx_52a0a0_frees_e0_entries_at_48_stride8_then_545020() {
        assert_eq!(R612DX_CALLS[15], &[(46, 0x0054_5B30), (53, 0x0054_5020)]);
        let base = 0x1000u32;
        let items = [0x11u32, 0x22, 0x33];
        let log = RefCell::new(Vec::new());
        let ret = r612dx_52a0a0(
            base,
            3,
            |addr| {
                log.borrow_mut().push(("item", addr));
                items[((addr - base - 0x48) / 8) as usize]
            },
            |p| log.borrow_mut().push(("free", p)),
            || {
                log.borrow_mut().push(("finish", 0));
                0x55
            },
        );
        assert_eq!(ret, 0x55);
        assert_eq!(
            *log.borrow(),
            vec![
                ("item", 0x1048),
                ("free", 0x11),
                ("item", 0x1050),
                ("free", 0x22),
                ("item", 0x1058),
                ("free", 0x33),
                ("finish", 0),
            ]
        );
        assert_eq!(r612dx_52a0a0(base, -1, |_| panic!(), |_| panic!(), || 3), 3);
        assert_eq!(r612dx_52a0a0(base, 0, |_| panic!(), |_| panic!(), || 4), 4);
    }

    #[test]
    fn r612dx_5493c0_switches_on_table_byte5() {
        assert_eq!(R612DX_BYTE_9E6DC5, [2, 2, 2, 2, 2, 0, 0]);
        assert_eq!(R612DX_BYTE_9E6DD5, [2, 0, 0, 2, 2, 0, 0]);
        assert_eq!(R612DX_BYTE_9E6DE5, [0, 2, 2, 0, 0, 0, 0]);
        assert_eq!(R612DX_BYTE_9E6DF5, [2, 2, 2, 2, 2, 0, 0]);
        assert!(R612DX_PTR_9E6DB8.iter().all(|&p| p != 0));
        assert_eq!(R612DX_CALLS[16], &[(43, 0x0056_56D4)]);
        for i in 0..7 {
            assert_eq!(
                r612dx_5493c0(0, R612DX_BYTE_9E6DC5[i], || 11, |_| panic!()),
                11,
                "dump {i}"
            );
        }
        assert_eq!(
            r612dx_5493c0(
                5,
                3,
                || panic!(),
                |a| {
                    assert_eq!(a, 5);
                    33
                }
            ),
            33
        );
        assert_eq!(r612dx_5493c0(5, 4, || panic!(), |_| panic!()), -7);
        assert_eq!(r612dx_5493c0(5, 255, || panic!(), |_| panic!()), -7);
    }

    #[test]
    fn r612dx_55cde0_checks_keyboard_type_7_and_0xd01_to_0xd04() {
        assert!(R612DX_PTR_58F7AC.iter().all(|&p| p != 0));
        assert_eq!(R612DX_BYTES_5C5D2C[0], [1, 2, 3, 4, 5, 6, 7, 8]);
        for i in 1..7 {
            assert_eq!(R612DX_BYTES_5C5D2C[i], R612DX_BYTES_5C5D2C[0], "dump {i}");
        }
        assert_eq!(R612DX_DWORD_5C4358, [0; 7]);
        let mut slot = 0u32;
        let mut seen = Vec::new();
        let ret = r612dx_55cde0(
            |which| {
                seen.push(which);
                if which == 0 {
                    7
                } else {
                    0xD02
                }
            },
            &mut slot,
        );
        assert_eq!((ret, slot), (1, 0x005C_5D2C));
        assert_eq!(seen, vec![0, 1]);
        let mut slot = 0xAAu32;
        assert_eq!(r612dx_55cde0(|_| 6, &mut slot), 0);
        assert_eq!(slot, 0xAA);
        for t in [0xD00, 0xD05, 0] {
            let mut slot = 0xAAu32;
            assert_eq!(
                r612dx_55cde0(|which| if which == 0 { 7 } else { t }, &mut slot),
                0
            );
            assert_eq!(slot, 0xAA);
        }
        for t in [0xD01, 0xD04] {
            let mut slot = 0u32;
            assert_eq!(
                r612dx_55cde0(|which| if which == 0 { 7 } else { t }, &mut slot),
                1
            );
            assert_eq!(slot, 0x005C_5D2C);
        }
    }

    #[test]
    fn r612dx_567c00_returns_and_clears_record_byte2() {
        assert_eq!(R612DX_DWORD_5C6240, [0x40; 7]);
        assert!(R612DX_PTR_5C6244.iter().all(|&p| p != 0));
        let mut recs = vec![[0u8; 32]; 64];
        recs[5][0] = 1;
        recs[5][2] = 7;
        assert_eq!(r612dx_567c00(!5, true, 0x40, &mut recs), 7);
        assert_eq!(recs[5][2], 0);
        assert_eq!(recs[5][0], 1);
        recs[6][0] = 1;
        assert_eq!(r612dx_567c00(!6, true, 0x40, &mut recs), 0);
        recs[7][2] = 9;
        assert_eq!(r612dx_567c00(!7, true, 0x40, &mut recs), 0);
        assert_eq!(recs[7][2], 9);
        assert_eq!(r612dx_567c00(!0, true, 0x40, &mut recs), 0);
        assert_eq!(r612dx_567c00(!64, true, 0x40, &mut recs), 0);
        assert_eq!(r612dx_567c00(!5, false, 0x40, &mut recs), 0);
    }

    #[test]
    fn r612dx_427dd0_clears_39_entry_table_bytes_equal_2() {
        for i in 0..7 {
            assert_eq!(
                R612DX_BYTES_5CEF98[i].iter().filter(|&&b| b == 2).count(),
                0,
                "dump {i}"
            );
        }
        assert_eq!(R612DX_BYTES_5CEF98[0][4..8], [1, 1, 1, 1]);
        assert_eq!(R612DX_BYTES_5CEF98[5], [0u8; 39]);
        assert_eq!(R612DX_427DD0_TABLE, 0x005C_EF98);
        assert_eq!(R612DX_CALLS[19], &[(41, 0x0042_CDF0)]);
        for i in 0..7 {
            let mut table = R612DX_BYTES_5CEF98[i];
            let mut n = 0;
            let ret = r612dx_427dd0(&mut table, |_| n += 1);
            assert_eq!((ret, n), (38, 0), "dump {i}");
            assert_eq!(table, R612DX_BYTES_5CEF98[i], "dump {i}");
        }
        let mut table = [0u8; 39];
        table[2] = 2;
        table[10] = 2;
        table[38] = 2;
        let calls = RefCell::new(Vec::new());
        let ret = r612dx_427dd0(&mut table, |i| calls.borrow_mut().push(i));
        assert_eq!(ret, 38);
        assert_eq!(*calls.borrow(), vec![2, 10, 38]);
        assert_eq!(table[2], 0);
        assert_eq!(table[10], 0);
        assert_eq!(table[38], 0);
    }

    #[test]
    fn r612dx_432f00_calls_fixed_sequence_and_optional_432560() {
        assert_eq!(R612DX_DWORD_8287C0, [8; 7]);
        let expected = [
            0x004F_7340u32,
            0x0043_27B0,
            0x004F_7340,
            0x004C_A100,
            0x0043_23F0,
            0x004F_7340,
            0x0043_2BC0,
            0x0043_2E40,
            0x004F_7340,
        ];
        assert_eq!(R612DX_432F00_SEQ[..6], expected[..6]);
        assert_eq!(R612DX_432F00_SEQ[7..], expected[6..]);
        let mut log = Vec::new();
        let ret = r612dx_432f00(R612DX_DWORD_8287C0[0], |t| {
            log.push(t);
            0x100
        });
        assert_eq!(log, expected);
        assert_eq!(ret, 0x100);
        let mut log = Vec::new();
        let _ = r612dx_432f00(1, |t| {
            log.push(t);
            0
        });
        assert_eq!(log.len(), 10);
        assert_eq!(log[6], 0x0043_2560);
        assert_eq!(R612DX_CALLS[20].len(), 10);
    }

    #[test]
    fn r612dx_513c50_initialises_1644_byte_block_and_dispatches() {
        assert_eq!(R612DX_CALLS[21], &[(24, 0x0054_7C8C), (52, 0x0046_6E10)]);
        let mut buf = [0xEEu8; R612DX_513C50_BLOCK];
        let mut dispatched = false;
        let ret = r612dx_513c50(0x1234_5678, &mut buf, |b| {
            dispatched = true;
            assert_eq!(&b[0..4], &1u32.to_le_bytes());
            assert_eq!(&b[0x1618..0x161C], &R612DX_513C50_CALLBACK.to_le_bytes());
            assert_eq!(&b[0x1640..0x1644], &0x1234_5678u32.to_le_bytes());
            assert_eq!(b[4], 0);
            assert_eq!(b[0x161C], 0);
            7
        });
        assert_eq!(ret, 0);
        assert!(dispatched);
        assert_eq!(&buf[0..4], &1u32.to_le_bytes());
        assert_eq!(&buf[0x1618..0x161C], &0x0051_3BF0u32.to_le_bytes());
        assert_eq!(&buf[0x1640..0x1644], &0x1234_5678u32.to_le_bytes());
        assert!(buf[4..0x1618].iter().all(|&b| b == 0));
        assert!(buf[0x161C..0x1640].iter().all(|&b| b == 0));
    }

    #[test]
    fn r612dx_518510_calls_825ff0_when_853694_zero_then_cb_54() {
        assert_eq!(R612DX_DWORD_853694, [0; 7]);
        assert_eq!(R612DX_DWORD_825FF0, [0; 7]);
        let ret = r612dx_518510(
            0x1234,
            0,
            0,
            |arg| {
                assert_eq!(arg, 0);
                55
            },
            |_, _| panic!(),
        );
        assert_eq!(ret, 55);
        let ret = r612dx_518510(
            0x1234,
            0,
            1,
            |_| 55,
            |a, b| {
                assert_eq!((a, b), (0x1234, 0));
                66
            },
        );
        assert_eq!(ret, 66);
        let ret = r612dx_518510(0x1234, 1, 1, |_| panic!(), |_, _| panic!());
        assert_eq!(ret, 0x1234);
    }

    #[test]
    fn r612dx_52e3e0_subtracts_ptr_20_from_ptr_24() {
        for i in 0..7 {
            assert_eq!(
                R612DX_CSTR_59F680[i], "STREAM_buffersize - invalid stream handle\n",
                "dump {i}"
            );
        }
        assert_eq!(R612DX_CALLS[23], &[(20, 0x0052_C700), (34, 0x0040_10E0)]);
        let ret = r612dx_52e3e0(
            0x10,
            |a| {
                assert_eq!(a, 0x10);
                (0, 0x2000)
            },
            |ptr, off| {
                assert_eq!(ptr, 0x2000);
                match off {
                    0x24 => 100,
                    0x20 => 60,
                    _ => panic!("unexpected field offset {off:#x}"),
                }
            },
            |_| panic!(),
        );
        assert_eq!(ret, 40);
        let mut reported = 0;
        let ret = r612dx_52e3e0(0x10, |_| (1, 0), |_, _| panic!(), |p| reported = p);
        assert_eq!((ret, reported), (0, 0x0059_F680));
    }

    #[test]
    fn r612dx_54f290_centres_a1_a2_via_metrics() {
        assert!(R612DX_PTR_58F7B4.iter().all(|&p| p != 0));
        let mut seen = Vec::new();
        let ret = r612dx_54f290(
            800,
            600,
            |which| {
                seen.push(which);
                if which == 1 {
                    1080
                } else {
                    1920
                }
            },
            |x, y, a2, a1| {
                assert_eq!((x, y, a2, a1), (560, 240, 600, 800));
                0x99
            },
        );
        assert_eq!(ret, 0x99);
        assert_eq!(seen, vec![1, 0]);
        let ret = r612dx_54f290(
            0,
            1,
            |which| if which == 1 { 0 } else { 10 },
            |x, y, _, _| {
                assert_eq!((x, y), (5, 0));
                0
            },
        );
        assert_eq!(ret, 0);
        let ret = r612dx_54f290(
            0,
            0,
            |which| if which == 1 { 1081 } else { 1921 },
            |x, y, _, _| {
                assert_eq!((x, y), (960, 540));
                0
            },
        );
        assert_eq!(ret, 0);
        assert_eq!(R612DX_CALLS[24], &[(54, 0x0054_F1C0)]);
    }

    #[test]
    fn r612dx_56f8c0_allocates_layer_32_bytes_stores_34_and_inits() {
        assert_eq!(R612DX_CSTR_5AAAD8, ["LAYER"; 7]);
        assert_eq!(R612DX_DWORD_5C3998, [0; 7]);
        assert_eq!(R612DX_CALLS[25], &[(27, 0x0054_5990), (52, 0x0056_DE80)]);
        let mut field = 0xAAu32;
        let mut seen = (0u32, 0u32, 0u32, 0u32);
        let ret = r612dx_56f8c0(
            0x2000,
            0,
            |a, b, c, d| {
                seen = (a, b, c, d);
                0
            },
            |_, _| panic!(),
            &mut field,
        );
        assert_eq!(ret, 0);
        assert_eq!(field, 0);
        assert_eq!(seen, (0x005A_AAD8, 0x20, 0, 0x2000));
        let mut field = 0u32;
        let mut init_seen = (0u32, 0u32);
        let ret = r612dx_56f8c0(
            0x2000,
            0x33,
            |a, b, c, d| {
                assert_eq!((a, b, c, d), (0x005A_AAD8, 0x20, 0x33, 0x2000));
                0x4000
            },
            |p, v| init_seen = (p, v),
            &mut field,
        );
        assert_eq!(ret, 1);
        assert_eq!(field, 0x4000);
        assert_eq!(init_seen, (0x4000, 0));
    }

    #[test]
    fn r612dx_nullsub_11_is_a_one_byte_ret() {
        assert_eq!(R612DX_CODE[26], &[0xC3]);
        assert_eq!(R612DX_SIZES[26], 1);
        assert_eq!(R612DX_EAS[26], 0x004F_8018);
        r612dx_nullsub_11();
    }

    #[test]
    fn r612dx_nullsub_12_is_a_one_byte_ret() {
        assert_eq!(R612DX_CODE[27], &[0xC3]);
        assert_eq!(R612DX_SIZES[27], 1);
        assert_eq!(R612DX_EAS[27], 0x0054_7172);
        r612dx_nullsub_12();
    }
}
