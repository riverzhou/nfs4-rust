//! Round 615 Batch EQ -- dump-numeric alignment of 23 tiny functions (58..63 B).
//!
//! Evidence: code bytes, direct `call rel32` targets, immediates and data
//! globals come from the seven sparse read-only dumps (`pairfinal`,
//! `gstatecheck`, `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`,
//! `pause`) read through `tools/research/dump_align_kit.py` (ranges sidecars;
//! never indexed by VA).  All 23 bodies are byte-identical in 7/7 dumps
//! (`kit.code_pin(ea,size)`).  No image or perceptual metric is used.
//!
//! | # | EA | size | dumped shape |
//! |---|---|---|---|
//! | 1 | 0x00497240 | 58 | saves EAX/EDX/EBX, three dead `inc [ebp-x]`, `xor eax,eax`, return 0 |
//! | 2 | 0x004A8E40 | 58 | word[a1+0x5C]=0; if dword[a1+0x64]!=0: release_545B30(eax=field); field=0; return a1 |
//! | 3 | 0x0052E420 | 58 | 52C700(eax=a1,edx=&v2,ebx=&v3); ok -> dword[v2+0x3C], fail -> log(0x59F6AB), 0 |
//! | 4 | 0x00577770 | 58 | p=[a1+0x14]; 56E170(p+0x38)==0 -> 0; else r=((*[p+4])+0xC)(a1), r >= [p+0xC]+6 |
//! | 5 | 0x00463530 | 59 | if a2==9 && dword[a1+0x5C]!=0: dword[a1+0x114]=0; 442290(a1,0); return 1 |
//! | 6 | 0x004663D0 | 59 | same body as 463530 (different call rel32) |
//! | 7 | 0x00492450 | 59 | g=[0x72939C]; g? dword[0x68DB4C + 280*((i32[g+0x18]>>16)+(i32[g+0x16]>>16))] : 0 |
//! | 8 | 0x00496080 | 59 | 49DD00(0.6f); p=47EE80(a1, "AudioB"); if [7C3C18]!=0 byte[p+8]\|=1; return 0 |
//! | 9 | 0x00560DE0 | 59 | free [9EED34] then [9EED38] via 545D40, zero each; return last EAX |
//! | 10 | 0x00580510 | 59 | stdcall: a1!=0 -> EnterCS([5C3A24]); [5C5970]=a1 else LeaveCS; slot=0; return a1 |
//! | 11 | 0x00584984 | 59 | EDX=obj: init +4,+6,+0x10,+0x14,+0x18,+0x1C; *a6=5847F4,*a7=5847F0; ret 84 |
//! | 12 | 0x00442E10 | 60 | [72B830]=[72B84C]=[72B848]=[7C4D04]-5; return 0 |
//! | 13 | 0x0046FCF0 | 60 | [7C3D10]=[689DC4]; [7C3D18]=[689DC8]; [7C3D14]=[689DCC]; return 3 |
//! | 14 | 0x004702D0 | 60 | if [729284]==0: 4BC770(eax=a1, f32(i32[7C3CF0]*f64[5942B4]), 0); return 0 |
//! | 15 | 0x0055F2C0 | 60 | [9EEB88]!=9 -> 55F0E0(), return [a1+0x38]; hook/5C5ED4 and 55F2B0 gate |
//! | 16 | 0x00497D90 | 62 | edx=[72AF24]; word[5B8256+2*edx]?edx+1:0 -> [72AF24]; return 2 |
//! | 17 | 0x00518CD0 | 62 | pair-copy NUL string [ebp+0x20] -> 0x8535F4; [8535F0]=[ebp+0x1C]; [853638]=1; return it |
//! | 18 | 0x00542AB0 | 62 | if byte[853B5C]&1: dword[8B1BE4]=trunc(200*54CE80([853B5C]<<2)/65536) |
//! | 19 | 0x0057A8AC | 62 | init obj +0/+4/+0x10..0x12, args at +0x14/+0x18/+0x1C; *a2=57A808; return 0 |
//! | 20 | 0x0057B064 | 62 | same at +0x14..0x16, args +0x18/+0x1C/+0x20; *a2=57AFC0; return 0 |
//! | 21 | 0x0057BCC0 | 62 | same at +0x1C..0x1E, args +0x20/+0x24/+0x28; *a2=57BC1C; return 0 |
//! | 22 | 0x00583368 | 62 | EDX=obj: init +4,+8,+0x14,+0x18,+0x1C,+0x20; *a6=5831D4,*a7=5831D0; ret 144 |
//! | 23 | 0x00442650 | 63 | [72B848]=[7C4B40]; [72B84C]=[7C4D04]>=5?[7C4D04]-5:[7C4B40]; return 0 |

#![allow(dead_code)]

/// Dump order used by every `R615EQ_*` per-dump array.
pub const R615EQ_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

/// Entry EA, body size, SHA-256 and FNV-1a of the dumped code bytes (identical 7/7).
pub const R615EQ_EAS: [u32; 23] = [
    0x00497240, 0x004A8E40, 0x0052E420, 0x00577770, 0x00463530, 0x004663D0, 0x00492450, 0x00496080,
    0x00560DE0, 0x00580510, 0x00584984, 0x00442E10, 0x0046FCF0, 0x004702D0, 0x0055F2C0, 0x00497D90,
    0x00518CD0, 0x00542AB0, 0x0057A8AC, 0x0057B064, 0x0057BCC0, 0x00583368, 0x00442650,
];

pub const R615EQ_SIZES: [u16; 23] = [
    58, 58, 58, 58, 59, 59, 59, 59, 59, 59, 59, 60, 60, 60, 60, 62, 62, 62, 62, 62, 62, 62, 63,
];

pub const R615EQ_CODE_SHA256: [&str; 23] = [
    "4325b158794dc2b0b293bbefda7aa57755dd0a441e296085c97ca104a1df24f0",
    "32b9e65eed59e6234942174927091c04130054771f4e5f8a110054817eebe07c",
    "c6ecfdc5c6c80ebc85843631db702551771b3e92179b4aae447fc9361ef82f83",
    "8c8a6849ed11fcf5da5656f83a06fe5a5b245041de8176a4f5e0486bb06408d7",
    "28988fb8e1043f1504bb96a2db138aefab60e135287b971eee20b639d7a41edd",
    "92c454610a9135ec19d4d78491f5dc6d6cbdf9695df1aa1dbdac31d157ade183",
    "9fd396f9733c66cfa49a668b4d675b6a3bdffde7d42eb9a339ddc59376e911f4",
    "70d488ba71f71e2c1520e9e80fed1da278b4f4cdeed431608ce43898bb83709e",
    "2a0153b6c15327040a3a487c092ad581f958cc54040426efb2c921fd765c1915",
    "03c67ac3199680b401adc8d4f6439da2fe99dc8d80a06bef66d84feb17326924",
    "1ae28efa015d04e40728b3c896472231eb025e08d4c8d806f090263643a62db0",
    "45409eaedf984024b0266d0ea18ff2491df21c7432683920ee373df716f9ac7f",
    "b4e38ce025b909ab185fb0d0300cb9ea1baddbf465a202887d635900e9c4abc0",
    "939fbc479815c95c3cc04fa94e8b1cbc420e1aeb8997b98d12a76fc9c890d169",
    "923b4a9cb0497ac08cadc492c86c520eb583bf7532857e16138df964dcc3fb55",
    "77c2347103c95afbb15a5541a23a7e3b1cf260ad4cc339621a4ec18e48e83848",
    "8903a9a173d4d24228d771e8702c70cc9ff71a123f2e224b2a34d8556584a90c",
    "7fb2bd1c8429db7affa56ed42acc7b57f1bfe344d1020f39f23727fb8ab299a7",
    "b105da93ff781ad82b8322607b19002cbef47cee4ebbfd0ffc4948d7e6170909",
    "6de6207670755b67b4cb2dfc0104d99f7b57fb2ad0da819ea021a1c57777158e",
    "fbfa23b0f33629cba9814d2edcae3e9970a7426b9999cda8901a4254c082a87c",
    "e7ddcec3077e0c43e46bf23c8025bd314dd8a5f5c6259383b85a629f8867d271",
    "a3d4246b6e2c36834a008114cebc3d589da886dbc014fc2defd2140dbf3eb613",
];

pub const R615EQ_CODE_FNV64: [u64; 23] = [
    0xFD528D124F09E29A,
    0x408495C98F0FC80E,
    0xBE4F5B7CF3AD0748,
    0xA7FA23B1FEA80415,
    0xC5A143384C980FA1,
    0x15B2F4D37BBB5AC6,
    0x0D59BE336C2D1F95,
    0xCDE5E85BF112EC7D,
    0xC6C44FD2AB1700D7,
    0x637C3C9BAC24196C,
    0x46CEAB77C8BA563F,
    0x1E2064E041786424,
    0x001D6991BC49D71F,
    0x42A83A94566A9355,
    0x27052049934BAA3A,
    0x713AB998A92A87A7,
    0x920556F6E6522D0C,
    0xE95670C6E448F400,
    0x71DBA9961917A9D2,
    0xFD7BC81392953DE1,
    0x0C2915C856C4FC8E,
    0xD1E82EA06FFD8C99,
    0x911137349A758D6F,
];

/// Dumped body per EA (7/7 identical; `pairfinal` hex shown in facts_eq.json).
pub const R615EQ_CODE: [&[u8]; 23] = [
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x18, 0x89, 0x45, 0xE8, 0x89, 0x55, 0xEC, 0x89, 0x5D, 0xFC,
        0x8B, 0x45, 0xE8, 0x89, 0x45, 0xF0, 0x8B, 0x45, 0xF0, 0xFF, 0x45, 0xF0, 0x8B, 0x45, 0xEC,
        0x89, 0x45, 0xF4, 0x8B, 0x45, 0xF4, 0xFF, 0x45, 0xF4, 0x0F, 0xBF, 0x45, 0xFC, 0x89, 0x45,
        0xF8, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0x66, 0xC7, 0x40, 0x5C, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0x83, 0x78, 0x64,
        0x00, 0x74, 0x15, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x64, 0xE8, 0xC4, 0xCC, 0x09, 0x00, 0x8B,
        0x45, 0xFC, 0xC7, 0x40, 0x64, 0x00, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xF4, 0x8D,
        0x5D, 0xFC, 0x8D, 0x55, 0xF8, 0xE8, 0xC7, 0xE2, 0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x11, 0x68,
        0xAB, 0xF6, 0x59, 0x00, 0xE8, 0x99, 0x2C, 0xED, 0xFF, 0x83, 0xC4, 0x04, 0x31, 0xC0, 0xEB,
        0x06, 0x8B, 0x45, 0xF8, 0x8B, 0x40, 0x3C, 0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x52, 0x89, 0xC2, 0x8B, 0x48, 0x14, 0x8D, 0x41, 0x38, 0xE8, 0xF1, 0x69, 0xFF, 0xFF,
        0x85, 0xC0, 0x77, 0x05, 0x31, 0xC0, 0x5A, 0x59, 0xC3, 0x53, 0x8B, 0x59, 0x04, 0x89, 0xD0,
        0xFF, 0x53, 0x0C, 0x8B, 0x51, 0x0C, 0x83, 0xC2, 0x06, 0x39, 0xD0, 0x72, 0x09, 0xB8, 0x01,
        0x00, 0x00, 0x00, 0x5B, 0x5A, 0x59, 0xC3, 0x31, 0xC0, 0x5B, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x83, 0x7D, 0xFC,
        0x09, 0x75, 0x20, 0x8B, 0x45, 0xF8, 0x83, 0x78, 0x5C, 0x00, 0x74, 0x17, 0x8B, 0x45, 0xF8,
        0xC7, 0x80, 0x14, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0x31, 0xD2,
        0xE8, 0x2E, 0xED, 0xFD, 0xFF, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x83, 0x7D, 0xFC,
        0x09, 0x75, 0x20, 0x8B, 0x45, 0xF8, 0x83, 0x78, 0x5C, 0x00, 0x74, 0x17, 0x8B, 0x45, 0xF8,
        0xC7, 0x80, 0x14, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0x31, 0xD2,
        0xE8, 0x8E, 0xBE, 0xFD, 0xFF, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x8B, 0x15, 0x9C, 0x93, 0x72, 0x00, 0x85, 0xD2, 0x75, 0x05, 0x31,
        0xC0, 0x5D, 0x5A, 0xC3, 0x89, 0xD0, 0x8B, 0x52, 0x16, 0x8B, 0x40, 0x18, 0xC1, 0xFA, 0x10,
        0xC1, 0xF8, 0x10, 0x01, 0xC2, 0x8D, 0x04, 0xD5, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xC1,
        0xE0, 0x02, 0x29, 0xD0, 0x8B, 0x04, 0xC5, 0x4C, 0xDB, 0x68, 0x00, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x68, 0x9A, 0x99, 0x19, 0x3F,
        0xE8, 0x6C, 0x7C, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0xBA, 0x0C, 0x75, 0x59, 0x00, 0xE8, 0xDF,
        0x8D, 0xFE, 0xFF, 0x89, 0x45, 0xFC, 0x83, 0x3D, 0x18, 0x3C, 0x7C, 0x00, 0x00, 0x74, 0x07,
        0x8B, 0x45, 0xFC, 0x80, 0x48, 0x08, 0x01, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x8B, 0x15, 0x34, 0xED, 0x9E, 0x00, 0x85, 0xD2, 0x74, 0x0F, 0x89,
        0xD0, 0x31, 0xDB, 0xE8, 0x49, 0x4F, 0xFE, 0xFF, 0x89, 0x1D, 0x34, 0xED, 0x9E, 0x00, 0x8B,
        0x0D, 0x38, 0xED, 0x9E, 0x00, 0x85, 0xC9, 0x74, 0x0F, 0x89, 0xC8, 0x31, 0xF6, 0xE8, 0x30,
        0x4F, 0xFE, 0xFF, 0x89, 0x35, 0x38, 0xED, 0x9E, 0x00, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x83, 0x7C, 0x24, 0x04, 0x00, 0x74, 0x1B, 0x53, 0x8B, 0x1D, 0x24, 0x3A, 0x5C, 0x00, 0x53,
        0xFF, 0x15, 0xF0, 0xF4, 0x58, 0x00, 0x5B, 0x8B, 0x44, 0x24, 0x04, 0xA3, 0x70, 0x59, 0x5C,
        0x00, 0xC2, 0x04, 0x00, 0x8B, 0x0D, 0x24, 0x3A, 0x5C, 0x00, 0x51, 0xFF, 0x15, 0xD0, 0xF5,
        0x58, 0x00, 0x8B, 0x44, 0x24, 0x04, 0xA3, 0x70, 0x59, 0x5C, 0x00, 0xC2, 0x04, 0x00,
    ],
    &[
        0xC7, 0x42, 0x18, 0x00, 0x00, 0x00, 0x00, 0x66, 0xC7, 0x42, 0x1C, 0x00, 0x00, 0x66, 0xC7,
        0x42, 0x06, 0x00, 0x00, 0x66, 0xC7, 0x42, 0x04, 0x00, 0x00, 0x89, 0x5A, 0x10, 0x89, 0x4A,
        0x14, 0x8B, 0x54, 0x24, 0x0C, 0xC7, 0x02, 0xF4, 0x47, 0x58, 0x00, 0x8B, 0x54, 0x24, 0x10,
        0xB8, 0x54, 0x00, 0x00, 0x00, 0xC7, 0x02, 0xF0, 0x47, 0x58, 0x00, 0xC2, 0x10, 0x00,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x15, 0x04, 0x4D,
        0x7C, 0x00, 0x83, 0xEA, 0x05, 0x89, 0xD1, 0x89, 0x15, 0x30, 0xB8, 0x72, 0x00, 0x8B, 0x45,
        0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x31, 0xC0, 0x89, 0x15, 0x4C,
        0xB8, 0x72, 0x00, 0x89, 0x15, 0x48, 0xB8, 0x72, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xA1, 0xC4, 0x9D, 0x68, 0x00, 0xA3,
        0x10, 0x3D, 0x7C, 0x00, 0xA1, 0xC8, 0x9D, 0x68, 0x00, 0xA3, 0x18, 0x3D, 0x7C, 0x00, 0xA1,
        0xCC, 0x9D, 0x68, 0x00, 0xA3, 0x14, 0x3D, 0x7C, 0x00, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0xB8, 0x03, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xFC, 0x8B, 0x15, 0x84, 0x92, 0x72,
        0x00, 0x85, 0xD2, 0x75, 0x21, 0xDB, 0x05, 0xF0, 0x3C, 0x7C, 0x00, 0xDC, 0x0D, 0xB4, 0x42,
        0x59, 0x00, 0x52, 0xD9, 0x5D, 0xF8, 0xD9, 0x45, 0xF8, 0x83, 0xEC, 0x04, 0xD9, 0x1C, 0x24,
        0x8B, 0x45, 0xFC, 0xE8, 0x6B, 0xC4, 0x04, 0x00, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x51, 0x52, 0x89, 0xC2, 0x89, 0xC1, 0x83, 0x3D, 0x88, 0xEB, 0x9E, 0x00, 0x09, 0x75, 0x0F,
        0x83, 0x3D, 0xD4, 0x5E, 0x5C, 0x00, 0x00, 0x75, 0x0D, 0x8B, 0x41, 0x38, 0x5A, 0x59, 0xC3,
        0xE8, 0xFD, 0xFD, 0xFF, 0xFF, 0xEB, 0xF3, 0xE8, 0xC6, 0xFF, 0xFF, 0xFF, 0x85, 0xC0, 0x74,
        0xEA, 0x89, 0xD0, 0xFF, 0x15, 0xD4, 0x5E, 0x5C, 0x00, 0x8B, 0x41, 0x38, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x8B, 0x15, 0x24, 0xAF, 0x72, 0x00, 0x89,
        0x45, 0xF8, 0x66, 0x8B, 0x1C, 0x55, 0x56, 0x82, 0x5B, 0x00, 0x42, 0x66, 0x85, 0xDB, 0x75,
        0x02, 0x31, 0xD2, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC,
        0xB8, 0x02, 0x00, 0x00, 0x00, 0x89, 0x15, 0x24, 0xAF, 0x72, 0x00, 0x89, 0xEC, 0x5D, 0x5A,
        0x5B, 0xC3,
    ],
    &[
        0x56, 0x57, 0x55, 0x89, 0xE5, 0x8D, 0x75, 0x20, 0xBF, 0xF4, 0x35, 0x85, 0x00, 0x57, 0x8A,
        0x06, 0x88, 0x07, 0x3C, 0x00, 0x74, 0x10, 0x8A, 0x46, 0x01, 0x83, 0xC6, 0x02, 0x88, 0x47,
        0x01, 0x83, 0xC7, 0x02, 0x3C, 0x00, 0x75, 0xE8, 0x5F, 0x8B, 0x45, 0x1C, 0xBA, 0x01, 0x00,
        0x00, 0x00, 0xA3, 0xF0, 0x35, 0x85, 0x00, 0x89, 0x15, 0x38, 0x36, 0x85, 0x00, 0x5D, 0x5F,
        0x5E, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0xF6, 0x05, 0x5C, 0x3B, 0x85, 0x00, 0x01, 0x74, 0x2E, 0xA1, 0x5C,
        0x3B, 0x85, 0x00, 0xC1, 0xE0, 0x02, 0xE8, 0xB6, 0xA3, 0x00, 0x00, 0x89, 0xC2, 0xC1, 0xE0,
        0x02, 0x29, 0xD0, 0xC1, 0xE0, 0x03, 0x01, 0xC2, 0xC1, 0xE2, 0x03, 0x89, 0xD0, 0xC1, 0xFA,
        0x1F, 0xC1, 0xE2, 0x10, 0x1B, 0xC2, 0xC1, 0xF8, 0x10, 0xA3, 0xE4, 0x1B, 0x8B, 0x00, 0x5D,
        0x5A, 0xC3,
    ],
    &[
        0x8B, 0x44, 0x24, 0x04, 0xC7, 0x00, 0x00, 0x00, 0x00, 0x00, 0xC7, 0x40, 0x04, 0x00, 0x00,
        0x00, 0x00, 0xC6, 0x40, 0x10, 0x00, 0xC6, 0x40, 0x11, 0x00, 0x8B, 0x54, 0x24, 0x08, 0xC6,
        0x40, 0x12, 0x00, 0x89, 0x50, 0x14, 0x8B, 0x54, 0x24, 0x0C, 0x89, 0x50, 0x18, 0x8B, 0x54,
        0x24, 0x10, 0x89, 0x50, 0x1C, 0x8B, 0x40, 0x14, 0xC7, 0x00, 0x08, 0xA8, 0x57, 0x00, 0x31,
        0xC0, 0xC3,
    ],
    &[
        0x8B, 0x44, 0x24, 0x04, 0xC7, 0x00, 0x00, 0x00, 0x00, 0x00, 0xC7, 0x40, 0x04, 0x00, 0x00,
        0x00, 0x00, 0xC6, 0x40, 0x14, 0x00, 0xC6, 0x40, 0x15, 0x00, 0x8B, 0x54, 0x24, 0x08, 0xC6,
        0x40, 0x16, 0x00, 0x89, 0x50, 0x18, 0x8B, 0x54, 0x24, 0x0C, 0x89, 0x50, 0x1C, 0x8B, 0x54,
        0x24, 0x10, 0x89, 0x50, 0x20, 0x8B, 0x40, 0x18, 0xC7, 0x00, 0xC0, 0xAF, 0x57, 0x00, 0x31,
        0xC0, 0xC3,
    ],
    &[
        0x8B, 0x44, 0x24, 0x04, 0xC7, 0x00, 0x00, 0x00, 0x00, 0x00, 0xC7, 0x40, 0x04, 0x00, 0x00,
        0x00, 0x00, 0xC6, 0x40, 0x1C, 0x00, 0xC6, 0x40, 0x1D, 0x00, 0x8B, 0x54, 0x24, 0x08, 0xC6,
        0x40, 0x1E, 0x00, 0x89, 0x50, 0x20, 0x8B, 0x54, 0x24, 0x0C, 0x89, 0x50, 0x24, 0x8B, 0x54,
        0x24, 0x10, 0x89, 0x50, 0x28, 0x8B, 0x40, 0x20, 0xC7, 0x00, 0x1C, 0xBC, 0x57, 0x00, 0x31,
        0xC0, 0xC3,
    ],
    &[
        0xC7, 0x42, 0x1C, 0x00, 0x00, 0x00, 0x00, 0xC7, 0x42, 0x20, 0x00, 0x00, 0x00, 0x00, 0xC7,
        0x42, 0x04, 0x00, 0x00, 0x00, 0x00, 0xC7, 0x42, 0x08, 0x00, 0x00, 0x00, 0x00, 0x89, 0x5A,
        0x14, 0x89, 0x4A, 0x18, 0x8B, 0x54, 0x24, 0x0C, 0xC7, 0x02, 0xD4, 0x31, 0x58, 0x00, 0x8B,
        0x54, 0x24, 0x10, 0xB8, 0x90, 0x00, 0x00, 0x00, 0xC7, 0x02, 0xD0, 0x31, 0x58, 0x00, 0xC2,
        0x10, 0x00,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xA1, 0x40, 0x4B, 0x7C, 0x00,
        0x8B, 0x15, 0x04, 0x4D, 0x7C, 0x00, 0xA3, 0x48, 0xB8, 0x72, 0x00, 0x83, 0xFA, 0x05, 0x7D,
        0x04, 0x89, 0xC2, 0xEB, 0x03, 0x83, 0xEA, 0x05, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B,
        0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x31, 0xC0, 0x89, 0x15, 0x4C, 0xB8, 0x72, 0x00, 0x89, 0xEC,
        0x5D, 0x5A, 0xC3,
    ],
];

/// Direct `call rel32` instructions as `(offset-in-body, target)`.
pub const R615EQ_DIRECT_CALLS: [&[(u8, u32)]; 23] = [
    &[],
    &[(39, 0x0054_5B30)],
    &[(20, 0x0052_C700), (34, 0x0040_10E0)],
    &[(10, 0x0056_E170)],
    &[(45, 0x0044_2290)],
    &[(45, 0x0044_2290)],
    &[],
    &[(15, 0x0049_DD00), (28, 0x0047_EE80)],
    &[(18, 0x0054_5D40), (43, 0x0054_5D40)],
    &[],
    &[],
    &[],
    &[],
    &[(48, 0x004B_C770)],
    &[(30, 0x0055_F0E0), (37, 0x0055_F2B0)],
    &[],
    &[],
    &[(21, 0x0054_CE80)],
    &[],
    &[],
    &[],
    &[],
    &[],
];

// ---------------------------------------------------------------------------
// Dump-observed constants, globals and strings (7 values in R615EQ_DUMPS
// order: pairfinal, gstatecheck, gstatecheck2, inputlive, inputlive2, dialog,
// pause).
// ---------------------------------------------------------------------------

/// f64 at 0x005942B4: bits 0x3F80204081020408 = 1/127 in 7/7 dumps.
pub const R615EQ_F64_5942B4_BITS: [u64; 7] = [0x3F80_2040_8102_0408; 7];
/// Immediate pushed to sub_49DD00 by sub_496080: bits 0x3F19999A = 0.60000002f.
pub const R615EQ_F32_49DD00_BITS: u32 = 0x3F19_999A;
/// f32 produced by sub_4702D0 in the one dump where 729284==0 (inputlive):
/// 97 * (1/127) -> bits 0x3F43870E.
pub const R615EQ_F32_4702D0_INPUTLIVE_BITS: u32 = 0x3F43_870E;

/// NUL-terminated string at 0x0059F6AB, identical in 7/7 dumps.
pub const R615EQ_STR_59F6AB: &[u8] = b"STREAM_bufferusage - invalid stream handle\n";
/// NUL-terminated string at 0x0059750C, identical in 7/7 dumps.
pub const R615EQ_STR_59750C: &[u8] = b"AudioB";

/// dword_72939C: 5x 6867056, then 6867152 (inputlive), then 6867056.
pub const R615EQ_DWORD_72939C: [u32; 7] = [
    6_867_056, 6_867_056, 6_867_056, 6_867_056, 6_867_056, 6_867_152, 6_867_056,
];
/// dword_68DB4C (first table entry): 7431864 in 7/7 dumps.
pub const R615EQ_DWORD_68DB4C: [u32; 7] = [7_431_864; 7];
/// dword_7C3C18: 0 in 7/7 dumps.
pub const R615EQ_DWORD_7C3C18: [u32; 7] = [0; 7];
/// dword_9EED34: nonzero in 7/7 dumps (pre-call heap pointer).
pub const R615EQ_DWORD_9EED34: [u32; 7] = [
    1_835_072, 1_966_144, 1_966_144, 2_031_680, 1_966_144, 2_031_680, 1_966_144,
];
/// dword_9EED38: nonzero in 7/7 dumps (pre-call heap pointer).
pub const R615EQ_DWORD_9EED38: [u32; 7] = [
    1_835_120, 1_966_192, 1_966_192, 2_031_728, 1_966_192, 2_031_736, 1_966_200,
];
/// dword_5C3A24: critical-section pointer passed to [0x58F4F0]/[0x58F5D0].
pub const R615EQ_DWORD_5C3A24: [u32; 7] = [
    11_800_544, 2_035_680, 2_035_680, 42_930_144, 2_035_680, 11_014_112, 2_035_680,
];
/// dword_58F4F0 (EnterCriticalSection import pointer): nonzero code address.
pub const R615EQ_DWORD_58F4F0: [u32; 7] = [
    2_005_795_008,
    2_005_795_008,
    2_005_795_008,
    2_005_795_008,
    2_005_795_008,
    2_008_547_520,
    2_008_547_520,
];
/// dword_58F5D0 (LeaveCriticalSection import pointer): nonzero code address.
pub const R615EQ_DWORD_58F5D0: [u32; 7] = [
    2_005_788_864,
    2_005_788_864,
    2_005_788_864,
    2_005_788_864,
    2_005_788_864,
    2_008_541_376,
    2_008_541_376,
];
/// dword_5C5970: 0 in 7/7 dumps.
pub const R615EQ_DWORD_5C5970: [u32; 7] = [0; 7];
/// dword_7C4D04: 2 in 7/7 dumps.
pub const R615EQ_DWORD_7C4D04: [u32; 7] = [2; 7];
/// dword_72B830: 0 in 7/7 dumps.
pub const R615EQ_DWORD_72B830: [u32; 7] = [0; 7];
/// dword_72B84C: 0 in 7/7 dumps.
pub const R615EQ_DWORD_72B84C: [u32; 7] = [0; 7];
/// dword_72B848: 0 in 7/7 dumps.
pub const R615EQ_DWORD_72B848: [u32; 7] = [0; 7];
/// dword_689DC4: 0 in 7/7 dumps.
pub const R615EQ_DWORD_689DC4: [u32; 7] = [0; 7];
/// dword_689DC8: 0 in 7/7 dumps.
pub const R615EQ_DWORD_689DC8: [u32; 7] = [0; 7];
/// dword_689DCC: 0 in 7/7 dumps.
pub const R615EQ_DWORD_689DCC: [u32; 7] = [0; 7];
/// dword_7C3D10: 1 in 7/7 dumps (pre-call value overwritten by sub_46FCF0).
pub const R615EQ_DWORD_7C3D10: [u32; 7] = [1; 7];
/// dword_7C3D18: 3 in 7/7 dumps (pre-call value overwritten by sub_46FCF0).
pub const R615EQ_DWORD_7C3D18: [u32; 7] = [3; 7];
/// dword_7C3D14: 2 in 7/7 dumps (pre-call value overwritten by sub_46FCF0).
pub const R615EQ_DWORD_7C3D14: [u32; 7] = [2; 7];
/// dword_729284: 1 in 6 dumps, 0 in inputlive (the only branch-taking dump).
pub const R615EQ_DWORD_729284: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];
/// dword_7C3CF0: 5x100, then 2x97 in dumps.
pub const R615EQ_DWORD_7C3CF0: [i32; 7] = [100, 100, 100, 100, 100, 97, 97];
/// dword_9EEB88: 0 in 7/7 dumps.
pub const R615EQ_DWORD_9EEB88: [u32; 7] = [0; 7];
/// dword_5C5ED4 (optional hook): 0 in 7/7 dumps.
pub const R615EQ_DWORD_5C5ED4: [u32; 7] = [0; 7];
/// dword_72AF24: 0 in 7/7 dumps.
pub const R615EQ_DWORD_72AF24: [u32; 7] = [0; 7];
/// First 8 u16 of word_5B8256: 627, 960, 627, 0, ... in 7/7 dumps.
pub const R615EQ_WORD_5B8256_8: [[u16; 8]; 7] = [[627, 960, 627, 0, 0, 0, 0, 0]; 7];
/// dword_8535F0: 0 in 7/7 dumps.
pub const R615EQ_DWORD_8535F0: [u32; 7] = [0; 7];
/// dword_853638: 0 in 7/7 dumps.
pub const R615EQ_DWORD_853638: [u32; 7] = [0; 7];
/// First 16 bytes at 0x008535F4: all zero in 7/7 dumps.
pub const R615EQ_BYTES_8535F4_16: [[u8; 16]; 7] = [[0; 16]; 7];
/// Low byte of dword_853B5C: 47, 210, 212, 157, 162, 0, 214.
pub const R615EQ_BYTE_853B5C: [u8; 7] = [47, 210, 212, 157, 162, 0, 214];
/// dword_853B5C: 559, 466, 468, 669, 674, 0, 470.
pub const R615EQ_DWORD_853B5C: [u32; 7] = [559, 466, 468, 669, 674, 0, 470];
/// dword_8B1BE4: 0 in 7/7 dumps.
pub const R615EQ_DWORD_8B1BE4: [u32; 7] = [0; 7];
/// dword_7C4B40: 10 in 7/7 dumps.
pub const R615EQ_DWORD_7C4B40: [u32; 7] = [10; 7];

/// Decode the `call rel32` target at `off` in a dumped body.
pub fn r615eq_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let end = off.checked_add(5)?;
    if code.get(off..end)?.first() != Some(&0xE8) {
        return None;
    }
    let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
    Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
}

fn r615eq_put_u16(buf: &mut [u8], off: usize, value: u16) {
    buf[off..off + 2].copy_from_slice(&value.to_le_bytes());
}

fn r615eq_put_u32(buf: &mut [u8], off: usize, value: u32) {
    buf[off..off + 4].copy_from_slice(&value.to_le_bytes());
}

// ===========================================================================
// Function bodies (EA order).
// ===========================================================================

/// `sub_497240` @ 0x00497240: saves EAX/EDX/EBX to the stack, runs three
/// dead `inc dword [ebp-x]` sequences, then `xor eax,eax; ret` at +52.
pub fn r615eq_497240() -> i32 {
    0
}

/// `sub_4A8E40` @ 0x004A8E40: EAX=a1.  Clears word[a1+0x5C]; if
/// dword[a1+0x64] != 0 it loads the field into EAX and calls 0x00545B30
/// (the raw bytes pass the field in EAX, not in ECX), then zeroes the field.
/// Always returns the saved a1.  The 0x5C clear is unconditional; the 0x64
/// zero store is only inside the branch.
pub fn r615eq_4a8e40(
    a1: u32,
    field_5c: &mut u16,
    field_64: &mut u32,
    release_545b30: impl FnOnce(u32),
) -> u32 {
    *field_5c = 0;
    if *field_64 != 0 {
        release_545b30(*field_64);
        *field_64 = 0;
    }
    a1
}

/// `sub_52E420` @ 0x0052E420: EAX=a1.  Calls `sub_52C700(eax=a1, edx=&v2,
/// ebx=&v3)`; on success (0) returns `dword[v2+0x3C]`; on failure pushes
/// 0x0059F6AB ("STREAM_bufferusage - invalid stream handle\n") to
/// `sub_4010E0` and returns 0.  Closure args for 0x52C700 are
/// `(eax, &v2, &v3)` matching its EDX/EBX output pointers.
pub fn r615eq_52e420(
    a1: u32,
    call_52c700: impl FnOnce(u32, &mut u32, &mut u32) -> i32,
    read_dword: impl FnOnce(u32) -> u32,
    log_4010e0: impl FnOnce(u32),
) -> u32 {
    let mut v2 = 0u32;
    let mut v3 = 0u32;
    if call_52c700(a1, &mut v2, &mut v3) == 0 {
        read_dword(v2.wrapping_add(0x3C))
    } else {
        log_4010e0(0x0059_F6AB);
        0
    }
}

/// `sub_577770` @ 0x00577770: EAX=a1, EBX=a2.  p=dword[a1+0x14]; probe
/// `sub_56E170(eax=p+0x38)`.  If the probe returns 0 (unsigned `ja` not
/// taken) return 0.  Otherwise vtable=dword[p+4], call `[vtable+0xC]` with
/// EAX=a1; limit=dword[p+0xC]+6; return `result >= limit` unsigned.
/// `call_vtable_0c` receives `(a1, vtable)`.
pub fn r615eq_577770(
    a1: u32,
    p: u32,
    vtable: u32,
    limit: u32,
    probe_56e170: impl FnOnce(u32) -> u32,
    call_vtable_0c: impl FnOnce(u32, u32) -> u32,
) -> i32 {
    if probe_56e170(p.wrapping_add(0x38)) == 0 {
        return 0;
    }
    let result = call_vtable_0c(a1, vtable);
    if result >= limit.wrapping_add(6) {
        1
    } else {
        0
    }
}

/// `sub_463530` @ 0x00463530: EAX=a1, EDX=a2.  If a2==9 and dword[a1+0x5C]
/// != 0, zero dword[a1+0x114] and call `sub_442290(eax=a1, edx=0)`.
/// Always returns 1.
pub fn r615eq_463530(
    a1: u32,
    a2: u32,
    field_5c: u32,
    field_114: &mut u32,
    call_442290: impl FnOnce(u32, u32),
) -> i32 {
    if a2 == 9 && field_5c != 0 {
        *field_114 = 0;
        call_442290(a1, 0);
    }
    1
}

/// `sub_4663D0` @ 0x004663D0: byte-identical body to sub_463530 except for
/// the call displacement; same guard on a2==9 and dword[a1+0x5C], same
/// dword[a1+0x114]=0, same `sub_442290(a1, 0)`, always returns 1.
pub fn r615eq_4663d0(
    a1: u32,
    a2: u32,
    field_5c: u32,
    field_114: &mut u32,
    call_442290: impl FnOnce(u32, u32),
) -> i32 {
    if a2 == 9 && field_5c != 0 {
        *field_114 = 0;
        call_442290(a1, 0);
    }
    1
}

/// `sub_492450` @ 0x00492450: g=dword[0x72939C]; if 0 return 0.  Else
/// `sum = (i32[dword[g+0x18]] >> 16) + (i32[dword[g+0x16]] >> 16)` and return
/// `dword[0x68DB4C + 280*sum]` (raw: `lea/shl/sub` -> 35*sum, then scale 8).
/// `read_u32` is called for g+0x16, g+0x18 and the final table address.
pub fn r615eq_492450(global_72939c: u32, mut read_u32: impl FnMut(u32) -> u32) -> u32 {
    if global_72939c == 0 {
        return 0;
    }
    let at_16 = (read_u32(global_72939c.wrapping_add(0x16)) as i32) >> 16;
    let at_18 = (read_u32(global_72939c.wrapping_add(0x18)) as i32) >> 16;
    let sum = at_16.wrapping_add(at_18) as u32;
    let table = 0x0068_DB4Cu32.wrapping_add(sum.wrapping_mul(280));
    read_u32(table)
}

/// `sub_496080` @ 0x00496080: EAX=a1.  Pushes 0x3F19999A (0.60000002f) and
/// calls 0x0049DD00; then calls `0x0047EE80(eax=a1, edx=0x0059750C)`
/// ("AudioB") and saves the returned pointer.  If dword_7C3C18 != 0, ORs 1
/// into byte[ptr+8].  Returns 0.
pub fn r615eq_496080(
    a1: u32,
    global_7c3c18: u32,
    call_49dd00: impl FnOnce(f32),
    call_47ee80: impl FnOnce(u32, u32) -> u32,
    or_byte: impl FnOnce(u32, u8),
) -> i32 {
    call_49dd00(f32::from_bits(R615EQ_F32_49DD00_BITS));
    let p = call_47ee80(a1, 0x0059_750C);
    if global_7c3c18 != 0 {
        or_byte(p.wrapping_add(8), 1);
    }
    0
}

/// `sub_560DE0` @ 0x00560DE0: for each of dword_9EED34 and dword_9EED38, if
/// nonzero call `0x00545D40(eax=ptr)` and zero the global.  No `xor eax,eax`
/// exists in the body: the function returns EAX as left by the last call
/// (or the incoming EAX when both globals are already zero).
pub fn r615eq_560de0(
    incoming_eax: u32,
    g_9eed34: &mut u32,
    g_9eed38: &mut u32,
    mut free_545d40: impl FnMut(u32) -> u32,
) -> u32 {
    let mut eax = incoming_eax;
    let first = *g_9eed34;
    if first != 0 {
        eax = free_545d40(first);
        *g_9eed34 = 0;
    }
    let second = *g_9eed38;
    if second != 0 {
        eax = free_545d40(second);
        *g_9eed38 = 0;
    }
    eax
}

/// `sub_580510` @ 0x00580510: stdcall one argument.  If a1 != 0, calls
/// `[0x58F4F0]` (EnterCriticalSection) with dword_5C3A24 and stores a1 into
/// dword_5C5970.  Else calls `[0x58F5D0]` (LeaveCriticalSection) with the
/// same lock and stores 0 into dword_5C5970.  Returns a1 and ends `ret 4`.
pub fn r615eq_580510(
    a1: u32,
    lock_5c3a24: u32,
    slot_5c5970: &mut u32,
    enter_critical_section_58f4f0: impl FnOnce(u32),
    leave_critical_section_58f5d0: impl FnOnce(u32),
) -> u32 {
    if a1 != 0 {
        enter_critical_section_58f4f0(lock_5c3a24);
        *slot_5c5970 = a1;
    } else {
        leave_critical_section_58f5d0(lock_5c3a24);
        *slot_5c5970 = 0;
    }
    a1
}

/// `sub_584984` @ 0x00584984: usercall EDX=obj, ECX=a2, EBX=a3, stack args
/// a4..a7 (a6 at [esp+0xC], a7 at [esp+0x10]), `ret 0x10`.  Zeroes
/// dword[obj+0x18], word[obj+0x1C], word[obj+6], word[obj+4]; stores a3 at
/// dword[obj+0x10] and a2 at dword[obj+0x14]; writes *a6=0x005847F4 and
/// *a7=0x005847F0; returns 84.
pub fn r615eq_584984(obj: &mut [u8; 36], a2: u32, a3: u32, a6: &mut u32, a7: &mut u32) -> u32 {
    r615eq_put_u32(obj, 0x18, 0);
    r615eq_put_u16(obj, 0x1C, 0);
    r615eq_put_u16(obj, 6, 0);
    r615eq_put_u16(obj, 4, 0);
    r615eq_put_u32(obj, 0x10, a3);
    r615eq_put_u32(obj, 0x14, a2);
    *a6 = 0x0058_47F4;
    *a7 = 0x0058_47F0;
    84
}

/// `sub_442E10` @ 0x00442E10: dword_72B830 = dword_72B84C = dword_72B848 =
/// dword_7C4D04 - 5; returns 0.  (Dead local copies of EAX are ignored.)
pub fn r615eq_442e10(
    src_7c4d04: i32,
    dst_72b830: &mut i32,
    dst_72b84c: &mut i32,
    dst_72b848: &mut i32,
) -> i32 {
    let v = src_7c4d04.wrapping_sub(5);
    *dst_72b830 = v;
    *dst_72b84c = v;
    *dst_72b848 = v;
    0
}

/// `sub_46FCF0` @ 0x0046FCF0: dword_7C3D10 = dword_689DC4; dword_7C3D18 =
/// dword_689DC8; dword_7C3D14 = dword_689DCC; returns 3.
pub fn r615eq_46fcf0(
    src_689dc4: u32,
    src_689dc8: u32,
    src_689dcc: u32,
    dst_7c3d10: &mut u32,
    dst_7c3d18: &mut u32,
    dst_7c3d14: &mut u32,
) -> i32 {
    *dst_7c3d10 = src_689dc4;
    *dst_7c3d18 = src_689dc8;
    *dst_7c3d14 = src_689dcc;
    3
}

/// `sub_4702D0` @ 0x004702D0: EAX=a1.  If dword_729284 == 0, computes
/// `f32((f64)i32[0x7C3CF0] * f64[0x5942B4])`, pushes it with a 0 stack arg,
/// and calls `sub_4BC770(eax=a1, f32, 0)`.  Returns 0 in both paths.
pub fn r615eq_4702d0(
    a1: u32,
    gate_729284: u32,
    i32_7c3cf0: i32,
    call_4bc770: impl FnOnce(u32, f32, u32),
) -> i32 {
    if gate_729284 == 0 {
        let scale = f64::from_bits(R615EQ_F64_5942B4_BITS[0]);
        let value = (i32_7c3cf0 as f64 * scale) as f32;
        call_4bc770(a1, value, 0);
    }
    0
}

/// `sub_55F2C0` @ 0x0055F2C0: EAX=a1, ECX=a1.  If dword_9EEB88 != 9:
/// `sub_55F0E0()` then return dword[a1+0x38].  Otherwise, if the optional
/// hook dword_5C5ED4 is null or `sub_55F2B0() == 0`, return the field;
/// otherwise call the hook with EAX=a1 and return the field.  Every path
/// reloads dword[ecx+0x38] at the end.
pub fn r615eq_55f2c0<H: FnOnce(u32)>(
    a1: u32,
    global_9eeb88: u32,
    hook_5c5ed4: Option<H>,
    field_38: u32,
    call_55f0e0: impl FnOnce(),
    probe_55f2b0: impl FnOnce() -> i32,
) -> u32 {
    if global_9eeb88 != 9 {
        call_55f0e0();
        return field_38;
    }
    if let Some(hook) = hook_5c5ed4 {
        if probe_55f2b0() != 0 {
            hook(a1);
        }
    }
    field_38
}

/// `sub_497D90` @ 0x00497D90: edx=dword_72AF24; bx=word[0x5B8256 + 2*edx];
/// edx+=1; if bx==0 then edx=0; dword_72AF24=edx; returns 2.
/// `table_word` is the lookup for the pre-increment index.
pub fn r615eq_497d90(slot_72af24: &mut u32, table_word: impl FnOnce(u32) -> u16) -> i32 {
    let idx = *slot_72af24;
    let w = table_word(idx);
    let mut next = idx.wrapping_add(1);
    if w == 0 {
        next = 0;
    }
    *slot_72af24 = next;
    2
}

/// `sub_518CD0` @ 0x00518CD0: cdecl.  The raw body reads the NUL-terminated
/// string from [ebp+0x20] and the return value from [ebp+0x1C] (two unnamed
/// stack slots between Hex-Rays' a4/a5), copies the string in 2-byte pairs to
/// 0x008535F4 (breaking on either byte being 0), stores the value into
/// dword_8535F0, sets dword_853638=1, and returns the value.
pub fn r615eq_518cd0(
    text: &[u8],
    value: u32,
    dst: &mut [u8],
    global_8535f0: &mut u32,
    global_853638: &mut u32,
) -> u32 {
    let mut i = 0usize;
    loop {
        let b0 = text[i];
        dst[i] = b0;
        if b0 == 0 {
            break;
        }
        let b1 = text[i + 1];
        dst[i + 1] = b1;
        i += 2;
        if b1 == 0 {
            break;
        }
    }
    *global_8535f0 = value;
    *global_853638 = 1;
    value
}

/// `sub_542AB0` @ 0x00542AB0: if (byte[0x853B5C] & 1) != 0, call
/// `sub_54CE80(eax=dword[0x853B5C] << 2)`, then store
/// `trunc(200 * result / 65536)` into dword_8B1BE4 (the raw `sar/shl/sbb`
/// sequence is signed division by 65536 rounded toward zero).  Returns void.
pub fn r615eq_542ab0(
    dword_853b5c: u32,
    call_54ce80: impl FnOnce(u32) -> i32,
    dst_8b1be4: &mut i32,
) {
    if (dword_853b5c as u8 & 1) != 0 {
        let r = call_54ce80(dword_853b5c.wrapping_shl(2));
        let product = r.wrapping_mul(200);
        *dst_8b1be4 = (product as i64 / 65536) as i32;
    }
}

/// `sub_57A8AC` @ 0x0057A8AC: cdecl `(obj, a2, a3, a4)`.  Zeroes dword
/// [obj], dword [obj+4], bytes [obj+0x10..0x13]; stores a2 at +0x14, a3 at
/// +0x18, a4 at +0x1C; writes `*a2 = 0x0057A808`; returns 0.
pub fn r615eq_57a8ac(
    obj: &mut [u8; 32],
    a2: u32,
    a3: u32,
    a4: u32,
    store_at_a2: impl FnOnce(u32, u32),
) -> i32 {
    r615eq_put_u32(obj, 0, 0);
    r615eq_put_u32(obj, 4, 0);
    obj[0x10] = 0;
    obj[0x11] = 0;
    obj[0x12] = 0;
    r615eq_put_u32(obj, 0x14, a2);
    r615eq_put_u32(obj, 0x18, a3);
    r615eq_put_u32(obj, 0x1C, a4);
    store_at_a2(a2, 0x0057_A808);
    0
}

/// `sub_57B064` @ 0x0057B064: cdecl `(obj, a2, a3, a4)`.  Zeroes dword
/// [obj], dword [obj+4], bytes [obj+0x14..0x17]; stores a2 at +0x18, a3 at
/// +0x1C, a4 at +0x20; writes `*a2 = 0x0057AFC0`; returns 0.
pub fn r615eq_57b064(
    obj: &mut [u8; 36],
    a2: u32,
    a3: u32,
    a4: u32,
    store_at_a2: impl FnOnce(u32, u32),
) -> i32 {
    r615eq_put_u32(obj, 0, 0);
    r615eq_put_u32(obj, 4, 0);
    obj[0x14] = 0;
    obj[0x15] = 0;
    obj[0x16] = 0;
    r615eq_put_u32(obj, 0x18, a2);
    r615eq_put_u32(obj, 0x1C, a3);
    r615eq_put_u32(obj, 0x20, a4);
    store_at_a2(a2, 0x0057_AFC0);
    0
}

/// `sub_57BCC0` @ 0x0057BCC0: cdecl `(obj, a2, a3, a4)`.  Zeroes dword
/// [obj], dword [obj+4], bytes [obj+0x1C..0x1F]; stores a2 at +0x20, a3 at
/// +0x24, a4 at +0x28; writes `*a2 = 0x0057BC1C`; returns 0.
pub fn r615eq_57bcc0(
    obj: &mut [u8; 44],
    a2: u32,
    a3: u32,
    a4: u32,
    store_at_a2: impl FnOnce(u32, u32),
) -> i32 {
    r615eq_put_u32(obj, 0, 0);
    r615eq_put_u32(obj, 4, 0);
    obj[0x1C] = 0;
    obj[0x1D] = 0;
    obj[0x1E] = 0;
    r615eq_put_u32(obj, 0x20, a2);
    r615eq_put_u32(obj, 0x24, a3);
    r615eq_put_u32(obj, 0x28, a4);
    store_at_a2(a2, 0x0057_BC1C);
    0
}

/// `sub_583368` @ 0x00583368: usercall EDX=obj, ECX=a2, EBX=a3, stack args
/// a4..a7 (a6 at [esp+0xC], a7 at [esp+0x10]), `ret 0x10`.  Zeroes dword
/// [obj+0x1C], [obj+0x20], [obj+4], [obj+8]; stores a3 at +0x14 and a2 at
/// +0x18; writes *a6=0x005831D4, *a7=0x005831D0; returns 144.
pub fn r615eq_583368(obj: &mut [u8; 36], a2: u32, a3: u32, a6: &mut u32, a7: &mut u32) -> u32 {
    r615eq_put_u32(obj, 0x1C, 0);
    r615eq_put_u32(obj, 0x20, 0);
    r615eq_put_u32(obj, 4, 0);
    r615eq_put_u32(obj, 8, 0);
    r615eq_put_u32(obj, 0x14, a3);
    r615eq_put_u32(obj, 0x18, a2);
    *a6 = 0x0058_31D4;
    *a7 = 0x0058_31D0;
    144
}

/// `sub_442650` @ 0x00442650: dword_72B848 = dword_7C4B40; then
/// dword_72B84C = dword_7C4D04 >= 5 ? dword_7C4D04 - 5 : dword_7C4B40;
/// returns 0.
pub fn r615eq_442650(
    src_7c4b40: i32,
    src_7c4d04: i32,
    dst_72b848: &mut i32,
    dst_72b84c: &mut i32,
) -> i32 {
    *dst_72b848 = src_7c4b40;
    *dst_72b84c = if src_7c4d04 >= 5 {
        src_7c4d04.wrapping_sub(5)
    } else {
        src_7c4b40
    };
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[test]
    fn r615eq_dump_code_tables_match_23_bodies_and_14_direct_calls() {
        assert_eq!(R615EQ_EAS.len(), 23);
        assert_eq!(R615EQ_SIZES.len(), 23);
        assert_eq!(R615EQ_CODE_SHA256.len(), 23);
        assert_eq!(R615EQ_CODE_FNV64.len(), 23);
        assert_eq!(R615EQ_CODE.len(), 23);
        assert_eq!(R615EQ_DIRECT_CALLS.len(), 23);
        let mut total = 0usize;
        let mut calls = 0usize;
        for i in 0..23 {
            assert_eq!(R615EQ_CODE[i].len(), R615EQ_SIZES[i] as usize);
            assert_eq!(R615EQ_CODE_SHA256[i].len(), 64);
            total += R615EQ_CODE[i].len();
            for &(off, target) in R615EQ_DIRECT_CALLS[i] {
                assert_eq!(
                    r615eq_call_target(R615EQ_CODE[i], R615EQ_EAS[i], off as usize),
                    Some(target),
                    "EA {:#x} call at +{}",
                    R615EQ_EAS[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(total, 1382);
        assert_eq!(calls, 14);
        assert_eq!(R615EQ_SIZES.iter().filter(|s| **s == 58).count(), 4);
        assert_eq!(R615EQ_SIZES.iter().filter(|s| **s == 59).count(), 7);
        assert_eq!(R615EQ_SIZES.iter().filter(|s| **s == 60).count(), 4);
        assert_eq!(R615EQ_SIZES.iter().filter(|s| **s == 62).count(), 7);
        assert_eq!(R615EQ_SIZES.iter().filter(|s| **s == 63).count(), 1);
        assert_eq!(R615EQ_EAS[0], 0x0049_7240);
        assert_eq!(R615EQ_EAS[22], 0x0044_2650);
        assert_eq!(
            R615EQ_CODE_SHA256[0],
            "4325b158794dc2b0b293bbefda7aa57755dd0a441e296085c97ca104a1df24f0"
        );
        assert_eq!(R615EQ_CODE_FNV64[0], 0xFD52_8D12_4F09_E29A);
        assert_eq!(
            R615EQ_CODE_SHA256[22],
            "a3d4246b6e2c36834a008114cebc3d589da886dbc014fc2defd2140dbf3eb613"
        );
        assert_eq!(R615EQ_CODE_FNV64[22], 0x9111_3734_9A75_8D6F);
        // Key opcodes and immediates used by the contract tests below.
        assert_eq!(
            &R615EQ_CODE[0][52..58],
            &[0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3]
        );
        assert_eq!(
            &R615EQ_CODE[1][18..24],
            &[0x66, 0xC7, 0x40, 0x5C, 0x00, 0x00]
        );
        assert_eq!(&R615EQ_CODE[2][29..34], &[0x68, 0xAB, 0xF6, 0x59, 0x00]);
        assert_eq!(&R615EQ_CODE[2][49..52], &[0x8B, 0x40, 0x3C]);
        assert_eq!(&R615EQ_CODE[3][7..10], &[0x8D, 0x41, 0x38]);
        assert_eq!(&R615EQ_CODE[3][30..33], &[0xFF, 0x53, 0x0C]);
        assert_eq!(&R615EQ_CODE[3][36..39], &[0x83, 0xC2, 0x06]);
        assert_eq!(&R615EQ_CODE[4][12..16], &[0x83, 0x7D, 0xFC, 0x09]);
        assert_eq!(&R615EQ_CODE[4][21..25], &[0x83, 0x78, 0x5C, 0x00]);
        assert_eq!(
            &R615EQ_CODE[4][30..40],
            &[0xC7, 0x80, 0x14, 0x01, 0, 0, 0, 0, 0, 0]
        );
        assert_eq!(
            &R615EQ_CODE[6][4..10],
            &[0x8B, 0x15, 0x9C, 0x93, 0x72, 0x00]
        );
        assert_eq!(
            &R615EQ_CODE[6][49..56],
            &[0x8B, 0x04, 0xC5, 0x4C, 0xDB, 0x68, 0x00]
        );
        assert_eq!(&R615EQ_CODE[7][10..15], &[0x68, 0x9A, 0x99, 0x19, 0x3F]);
        assert_eq!(&R615EQ_CODE[7][23..28], &[0xBA, 0x0C, 0x75, 0x59, 0x00]);
        assert_eq!(&R615EQ_CODE[7][48..52], &[0x80, 0x48, 0x08, 0x01]);
        assert_eq!(
            &R615EQ_CODE[8][4..10],
            &[0x8B, 0x15, 0x34, 0xED, 0x9E, 0x00]
        );
        assert_eq!(
            &R615EQ_CODE[8][29..35],
            &[0x8B, 0x0D, 0x38, 0xED, 0x9E, 0x00]
        );
        assert_eq!(
            &R615EQ_CODE[9][15..21],
            &[0xFF, 0x15, 0xF0, 0xF4, 0x58, 0x00]
        );
        assert_eq!(
            &R615EQ_CODE[9][41..47],
            &[0xFF, 0x15, 0xD0, 0xF5, 0x58, 0x00]
        );
        assert_eq!(
            &R615EQ_CODE[10][35..41],
            &[0xC7, 0x02, 0xF4, 0x47, 0x58, 0x00]
        );
        assert_eq!(&R615EQ_CODE[10][45..50], &[0xB8, 0x54, 0x00, 0x00, 0x00]);
        assert_eq!(
            &R615EQ_CODE[10][50..56],
            &[0xC7, 0x02, 0xF0, 0x47, 0x58, 0x00]
        );
        assert_eq!(&R615EQ_CODE[10][56..59], &[0xC2, 0x10, 0x00]);
        assert_eq!(&R615EQ_CODE[11][17..20], &[0x83, 0xEA, 0x05]);
        assert_eq!(
            &R615EQ_CODE[11][22..28],
            &[0x89, 0x15, 0x30, 0xB8, 0x72, 0x00]
        );
        assert_eq!(
            &R615EQ_CODE[11][42..48],
            &[0x89, 0x15, 0x4C, 0xB8, 0x72, 0x00]
        );
        assert_eq!(
            &R615EQ_CODE[11][48..54],
            &[0x89, 0x15, 0x48, 0xB8, 0x72, 0x00]
        );
        assert_eq!(&R615EQ_CODE[12][9..14], &[0xA1, 0xC4, 0x9D, 0x68, 0x00]);
        assert_eq!(&R615EQ_CODE[12][14..19], &[0xA3, 0x10, 0x3D, 0x7C, 0x00]);
        assert_eq!(
            &R615EQ_CODE[13][20..26],
            &[0xDB, 0x05, 0xF0, 0x3C, 0x7C, 0x00]
        );
        assert_eq!(
            &R615EQ_CODE[13][26..32],
            &[0xDC, 0x0D, 0xB4, 0x42, 0x59, 0x00]
        );
        assert_eq!(
            &R615EQ_CODE[14][6..13],
            &[0x83, 0x3D, 0x88, 0xEB, 0x9E, 0x00, 0x09]
        );
        assert_eq!(
            &R615EQ_CODE[14][48..54],
            &[0xFF, 0x15, 0xD4, 0x5E, 0x5C, 0x00]
        );
        assert_eq!(
            &R615EQ_CODE[15][17..25],
            &[0x66, 0x8B, 0x1C, 0x55, 0x56, 0x82, 0x5B, 0x00]
        );
        assert_eq!(&R615EQ_CODE[16][5..8], &[0x8D, 0x75, 0x20]);
        assert_eq!(&R615EQ_CODE[16][39..42], &[0x8B, 0x45, 0x1C]);
        assert_eq!(
            &R615EQ_CODE[17][4..11],
            &[0xF6, 0x05, 0x5C, 0x3B, 0x85, 0x00, 0x01]
        );
        assert_eq!(
            &R615EQ_CODE[18][50..59],
            &[0x8B, 0x40, 0x14, 0xC7, 0x00, 0x08, 0xA8, 0x57, 0x00]
        );
        assert_eq!(
            &R615EQ_CODE[19][50..59],
            &[0x8B, 0x40, 0x18, 0xC7, 0x00, 0xC0, 0xAF, 0x57, 0x00]
        );
        assert_eq!(
            &R615EQ_CODE[20][50..59],
            &[0x8B, 0x40, 0x20, 0xC7, 0x00, 0x1C, 0xBC, 0x57, 0x00]
        );
        assert_eq!(
            &R615EQ_CODE[21][38..44],
            &[0xC7, 0x02, 0xD4, 0x31, 0x58, 0x00]
        );
        assert_eq!(&R615EQ_CODE[21][48..53], &[0xB8, 0x90, 0x00, 0x00, 0x00]);
        assert_eq!(
            &R615EQ_CODE[21][53..59],
            &[0xC7, 0x02, 0xD0, 0x31, 0x58, 0x00]
        );
        assert_eq!(&R615EQ_CODE[22][26..29], &[0x83, 0xFA, 0x05]);
        assert_eq!(&R615EQ_CODE[22][29..31], &[0x7D, 0x04]);
        assert_eq!(&R615EQ_CODE[22][35..38], &[0x83, 0xEA, 0x05]);
        assert_eq!(
            R615EQ_DIRECT_CALLS[2],
            &[(20, 0x0052_C700), (34, 0x0040_10E0)]
        );
        assert_eq!(
            R615EQ_DIRECT_CALLS[8],
            &[(18, 0x0054_5D40), (43, 0x0054_5D40)]
        );
    }

    #[test]
    fn r615eq_dump_constant_bits_and_globals_are_exact_in_7_dumps() {
        assert_eq!(R615EQ_F64_5942B4_BITS, [0x3F80_2040_8102_0408; 7]);
        assert_eq!(f64::from_bits(R615EQ_F64_5942B4_BITS[0]), 1.0f64 / 127.0f64);
        assert_eq!(R615EQ_F32_49DD00_BITS, 0x3F19_999A);
        assert_eq!(f32::from_bits(R615EQ_F32_49DD00_BITS), 0.6f32);
        assert_eq!(R615EQ_F32_4702D0_INPUTLIVE_BITS, 0x3F43_870E);
        assert_eq!(
            f32::from_bits(R615EQ_F32_4702D0_INPUTLIVE_BITS),
            (97.0f64 / 127.0f64) as f32
        );
        assert_eq!(
            R615EQ_STR_59F6AB,
            &b"STREAM_bufferusage - invalid stream handle\n"[..]
        );
        assert_eq!(R615EQ_STR_59750C, &b"AudioB"[..]);
        assert_eq!(
            R615EQ_DWORD_72939C,
            [6_867_056, 6_867_056, 6_867_056, 6_867_056, 6_867_056, 6_867_152, 6_867_056]
        );
        assert_eq!(R615EQ_DWORD_68DB4C, [7_431_864; 7]);
        assert_eq!(R615EQ_DWORD_7C3C18, [0; 7]);
        assert_eq!(
            R615EQ_DWORD_9EED34,
            [1_835_072, 1_966_144, 1_966_144, 2_031_680, 1_966_144, 2_031_680, 1_966_144]
        );
        assert_eq!(
            R615EQ_DWORD_9EED38,
            [1_835_120, 1_966_192, 1_966_192, 2_031_728, 1_966_192, 2_031_736, 1_966_200]
        );
        assert_eq!(
            R615EQ_DWORD_5C3A24,
            [11_800_544, 2_035_680, 2_035_680, 42_930_144, 2_035_680, 11_014_112, 2_035_680]
        );
        assert_eq!(R615EQ_DWORD_58F4F0[0], 0x778E_00C0);
        assert_eq!(R615EQ_DWORD_58F4F0[5], 0x77B8_00C0);
        assert_eq!(R615EQ_DWORD_58F5D0[0], 0x778D_E8C0);
        assert_eq!(R615EQ_DWORD_58F5D0[6], 0x77B7_E8C0);
        assert_eq!(R615EQ_DWORD_5C5970, [0; 7]);
        assert_eq!(R615EQ_DWORD_7C4D04, [2; 7]);
        assert_eq!(R615EQ_DWORD_72B830, [0; 7]);
        assert_eq!(R615EQ_DWORD_72B84C, [0; 7]);
        assert_eq!(R615EQ_DWORD_72B848, [0; 7]);
        assert_eq!(R615EQ_DWORD_689DC4, [0; 7]);
        assert_eq!(R615EQ_DWORD_689DC8, [0; 7]);
        assert_eq!(R615EQ_DWORD_689DCC, [0; 7]);
        assert_eq!(R615EQ_DWORD_7C3D10, [1; 7]);
        assert_eq!(R615EQ_DWORD_7C3D18, [3; 7]);
        assert_eq!(R615EQ_DWORD_7C3D14, [2; 7]);
        assert_eq!(R615EQ_DWORD_729284, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(R615EQ_DWORD_7C3CF0, [100, 100, 100, 100, 100, 97, 97]);
        assert_eq!(R615EQ_DWORD_9EEB88, [0; 7]);
        assert_eq!(R615EQ_DWORD_5C5ED4, [0; 7]);
        assert_eq!(R615EQ_DWORD_72AF24, [0; 7]);
        assert_eq!(R615EQ_WORD_5B8256_8, [[627, 960, 627, 0, 0, 0, 0, 0]; 7]);
        assert_eq!(R615EQ_DWORD_8535F0, [0; 7]);
        assert_eq!(R615EQ_DWORD_853638, [0; 7]);
        assert_eq!(R615EQ_BYTES_8535F4_16, [[0u8; 16]; 7]);
        assert_eq!(R615EQ_BYTE_853B5C, [47, 210, 212, 157, 162, 0, 214]);
        assert_eq!(R615EQ_DWORD_853B5C, [559, 466, 468, 669, 674, 0, 470]);
        assert_eq!(R615EQ_DWORD_8B1BE4, [0; 7]);
        assert_eq!(R615EQ_DWORD_7C4B40, [10; 7]);
        assert_eq!(R615EQ_BYTE_853B5C[0] as u32, R615EQ_DWORD_853B5C[0] & 0xFF);
        assert_eq!(R615EQ_BYTE_853B5C[5] as u32, R615EQ_DWORD_853B5C[5] & 0xFF);
    }

    #[test]
    fn r615eq_497240_returns_zero_with_only_dead_stack_work() {
        assert_eq!(r615eq_497240(), 0);
        assert_eq!(
            &R615EQ_CODE[0][52..58],
            &[0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3]
        );
        assert_eq!(R615EQ_DIRECT_CALLS[0], &[]);
    }

    #[test]
    fn r615eq_4a8e40_clears_word5c_and_releases_field64() {
        let mut w = 0x1234u16;
        let mut f = 0u32;
        let called = Cell::new(false);
        let r = r615eq_4a8e40(0xAAAA, &mut w, &mut f, |p| {
            assert_eq!(p, 0xCAFE);
            called.set(true);
        });
        assert_eq!(r, 0xAAAA);
        assert_eq!((w, f, called.get()), (0, 0, false));

        let mut w = 0xFFFFu16;
        let mut f = 0xCAFEu32;
        let seen = Cell::new(0u32);
        let r = r615eq_4a8e40(0xBBBB, &mut w, &mut f, |p| seen.set(p));
        assert_eq!(r, 0xBBBB);
        assert_eq!((w, f, seen.get()), (0, 0, 0xCAFE));
        assert_eq!(R615EQ_DIRECT_CALLS[1], &[(39, 0x0054_5B30)]);
    }

    #[test]
    fn r615eq_52e420_reads_field3c_on_success_else_logs_59f6ab() {
        let r = r615eq_52e420(
            0x1234,
            |a, v2, v3| {
                assert_eq!(a, 0x1234);
                *v2 = 0x2000;
                *v3 = a;
                0
            },
            |p| {
                assert_eq!(p, 0x203C);
                0xABCD
            },
            |_| panic!("log must not be called on success"),
        );
        assert_eq!(r, 0xABCD);

        let log = Cell::new(0u32);
        let r = r615eq_52e420(
            0x1234,
            |_, _, _| 1,
            |_| panic!("read must not be called on failure"),
            |s| log.set(s),
        );
        assert_eq!(r, 0);
        assert_eq!(log.get(), 0x0059_F6AB);
        assert_eq!(
            R615EQ_DIRECT_CALLS[2],
            &[(20, 0x0052_C700), (34, 0x0040_10E0)]
        );
    }

    #[test]
    fn r615eq_577770_probe_then_vtable_threshold_plus_six() {
        let p = 0x5000u32;
        let vtable = 0x6000u32;
        let limit = 100u32;
        let probe_arg = Cell::new(0u32);
        let r = r615eq_577770(
            0x7777,
            p,
            vtable,
            limit,
            |x| {
                probe_arg.set(x);
                0
            },
            |_, _| panic!("vtable must not be called when probe is zero"),
        );
        assert_eq!(r, 0);
        assert_eq!(probe_arg.get(), p + 0x38);

        let seen = Cell::new((0u32, 0u32));
        let r = r615eq_577770(
            0x7777,
            p,
            vtable,
            limit,
            |x| {
                assert_eq!(x, p + 0x38);
                1
            },
            |a, v| {
                seen.set((a, v));
                106
            },
        );
        assert_eq!(r, 1);
        assert_eq!(seen.get(), (0x7777, vtable));

        let r = r615eq_577770(0x7777, p, vtable, limit, |_| 1, |_, _| 105);
        assert_eq!(r, 0);
        let r = r615eq_577770(0x7777, p, vtable, 0xFFFF_FFFF, |_| 1, |_, _| 0);
        assert_eq!(r, 0);
        assert_eq!(&R615EQ_CODE[3][30..33], &[0xFF, 0x53, 0x0C]);
    }

    #[test]
    fn r615eq_463530_4663d0_guard_on_a2_9_and_field5c() {
        for which in 0..2 {
            for &(a2, field_5c, expect_call) in
                &[(9u32, 1u32, true), (8u32, 1u32, false), (9u32, 0u32, false)]
            {
                let mut field_114 = 0xAAAAu32;
                let call = Cell::new(None::<(u32, u32)>);
                let r = if which == 0 {
                    r615eq_463530(0x100, a2, field_5c, &mut field_114, |a, b| {
                        call.set(Some((a, b)))
                    })
                } else {
                    r615eq_4663d0(0x100, a2, field_5c, &mut field_114, |a, b| {
                        call.set(Some((a, b)))
                    })
                };
                assert_eq!(r, 1);
                assert_eq!(field_114, if expect_call { 0 } else { 0xAAAA });
                assert_eq!(
                    call.get(),
                    if expect_call { Some((0x100, 0)) } else { None }
                );
            }
        }
        assert_eq!(R615EQ_DIRECT_CALLS[4], &[(45, 0x0044_2290)]);
        assert_eq!(R615EQ_DIRECT_CALLS[5], &[(45, 0x0044_2290)]);
    }

    #[test]
    fn r615eq_492450_indexes_table_by_two_sar16_fields() {
        let reads = RefCell::new(Vec::<u32>::new());
        let r = r615eq_492450(0x0068_C870, |va| {
            reads.borrow_mut().push(va);
            match va {
                0x0068_C886 => 0,
                0x0068_C888 => 100 << 16,
                0x0069_48AC => 7_434_589,
                _ => panic!("unexpected read {va:#x}"),
            }
        });
        assert_eq!(r, 7_434_589);
        assert_eq!(*reads.borrow(), vec![0x0068_C886, 0x0068_C888, 0x0069_48AC]);

        let reads2 = RefCell::new(Vec::<u32>::new());
        let r = r615eq_492450(0x0068_C8D0, |va| {
            reads2.borrow_mut().push(va);
            match va {
                0x0068_C8E6 => 41 << 16,
                0x0068_C8E8 => 100 << 16,
                0x0069_7584 => 0,
                _ => panic!("unexpected read {va:#x}"),
            }
        });
        assert_eq!(r, 0);
        assert_eq!(
            *reads2.borrow(),
            vec![0x0068_C8E6, 0x0068_C8E8, 0x0069_7584]
        );
        assert_eq!(r615eq_492450(0, |_| panic!("null global must not read")), 0);
        assert_eq!(R615EQ_DWORD_72939C[5], 6_867_152);
        assert_eq!(R615EQ_DWORD_72939C[0], 6_867_056);
    }

    #[test]
    fn r615eq_496080_calls_49dd00_with_0_6_and_conditionally_or_flags() {
        let bits = Cell::new(0u32);
        let args = Cell::new((0u32, 0u32));
        let or_called = Cell::new(false);
        let r = r615eq_496080(
            0x1000,
            0,
            |f| bits.set(f.to_bits()),
            |a, b| {
                args.set((a, b));
                0x2000
            },
            |_, _| or_called.set(true),
        );
        assert_eq!(r, 0);
        assert_eq!(bits.get(), 0x3F19_999A);
        assert_eq!(args.get(), (0x1000, 0x0059_750C));
        assert!(!or_called.get());

        let or = Cell::new((0u32, 0u8));
        let r = r615eq_496080(0x1000, 1, |_| {}, |_, _| 0x2000, |p, b| or.set((p, b)));
        assert_eq!(r, 0);
        assert_eq!(or.get(), (0x2008, 1));
        assert_eq!(R615EQ_DWORD_7C3C18, [0; 7]);
        assert_eq!(R615EQ_STR_59750C, &b"AudioB"[..]);
    }

    #[test]
    fn r615eq_560de0_frees_both_dumped_globals_and_returns_last_eax() {
        let mut g34 = R615EQ_DWORD_9EED34[0];
        let mut g38 = R615EQ_DWORD_9EED38[0];
        let freed = RefCell::new(Vec::<u32>::new());
        let r = r615eq_560de0(0xDEAD, &mut g34, &mut g38, |p| {
            freed.borrow_mut().push(p);
            0x1111
        });
        assert_eq!((g34, g38, r), (0, 0, 0x1111));
        assert_eq!(*freed.borrow(), vec![1_835_072, 1_835_120]);

        let mut a = 1u32;
        let mut b = 2u32;
        let r = r615eq_560de0(0xDEAD, &mut a, &mut b, |p| p * 10);
        assert_eq!((a, b, r), (0, 0, 20));

        let mut a = 3u32;
        let mut b = 0u32;
        let r = r615eq_560de0(0xDEAD, &mut a, &mut b, |p| p + 1);
        assert_eq!((a, b, r), (0, 0, 4));

        let mut a = 0u32;
        let mut b = 0u32;
        let r = r615eq_560de0(0xDEAD, &mut a, &mut b, |_| panic!("nothing to free"));
        assert_eq!(r, 0xDEAD);
        assert!(R615EQ_DWORD_9EED34.iter().all(|v| *v != 0));
        assert!(R615EQ_DWORD_9EED38.iter().all(|v| *v != 0));
        assert_eq!(
            R615EQ_DIRECT_CALLS[8],
            &[(18, 0x0054_5D40), (43, 0x0054_5D40)]
        );
    }

    #[test]
    fn r615eq_580510_enters_or_leaves_critical_section_and_returns_a1() {
        let lock = R615EQ_DWORD_5C3A24[0];
        let mut slot = 0xAAAAu32;
        let enter = Cell::new(0u32);
        let r = r615eq_580510(
            0x1234,
            lock,
            &mut slot,
            |l| enter.set(l),
            |_| panic!("leave must not be called"),
        );
        assert_eq!(r, 0x1234);
        assert_eq!(slot, 0x1234);
        assert_eq!(enter.get(), lock);

        let leave = Cell::new(0u32);
        let r = r615eq_580510(
            0,
            lock,
            &mut slot,
            |_| panic!("enter must not be called"),
            |l| leave.set(l),
        );
        assert_eq!(r, 0);
        assert_eq!(slot, 0);
        assert_eq!(leave.get(), lock);
        assert_eq!(R615EQ_DWORD_5C5970, [0; 7]);
        assert_eq!(lock, 11_800_544);
    }

    #[test]
    fn r615eq_584984_inits_struct_returns_84_and_two_callbacks() {
        let mut obj = [0xFFu8; 36];
        let mut cb1 = 0x1111u32;
        let mut cb2 = 0x2222u32;
        let r = r615eq_584984(&mut obj, 0xAAAA_BBBB, 0xCCCC_DDDD, &mut cb1, &mut cb2);
        assert_eq!(r, 84);
        assert_eq!(cb1, 0x0058_47F4);
        assert_eq!(cb2, 0x0058_47F0);
        assert_eq!(&obj[0x18..0x1C], &[0, 0, 0, 0]);
        assert_eq!(&obj[0x1C..0x1E], &[0, 0]);
        assert_eq!(&obj[6..8], &[0, 0]);
        assert_eq!(&obj[4..6], &[0, 0]);
        assert_eq!(&obj[0x10..0x14], &0xCCCC_DDDDu32.to_le_bytes());
        assert_eq!(&obj[0x14..0x18], &0xAAAA_BBBBu32.to_le_bytes());
        assert_eq!(&obj[0..4], &[0xFF; 4]);
        assert_eq!(&obj[0x1E..0x24], &[0xFF; 6]);
    }

    #[test]
    fn r615eq_442e10_writes_src_minus_5_to_three_slots() {
        let mut a = 0i32;
        let mut b = 0i32;
        let mut c = 0i32;
        let r = r615eq_442e10(R615EQ_DWORD_7C4D04[0] as i32, &mut a, &mut b, &mut c);
        assert_eq!(r, 0);
        assert_eq!((a, b, c), (-3, -3, -3));
        assert_eq!(R615EQ_DWORD_7C4D04, [2; 7]);
        assert_eq!(R615EQ_DWORD_72B830, [0; 7]);
        assert_eq!(R615EQ_DWORD_72B84C, [0; 7]);
        assert_eq!(R615EQ_DWORD_72B848, [0; 7]);

        let mut a = 0i32;
        let mut b = 0i32;
        let mut c = 0i32;
        r615eq_442e10(5, &mut a, &mut b, &mut c);
        assert_eq!((a, b, c), (0, 0, 0));
        let mut a = 0i32;
        let mut b = 0i32;
        let mut c = 0i32;
        r615eq_442e10(0, &mut a, &mut b, &mut c);
        assert_eq!((a, b, c), (-5, -5, -5));
    }

    #[test]
    fn r615eq_46fcf0_copies_three_dwords_in_order_and_returns_3() {
        let mut d10 = R615EQ_DWORD_7C3D10[0];
        let mut d18 = R615EQ_DWORD_7C3D18[0];
        let mut d14 = R615EQ_DWORD_7C3D14[0];
        assert_eq!((d10, d18, d14), (1, 3, 2));
        let r = r615eq_46fcf0(0, 0, 0, &mut d10, &mut d18, &mut d14);
        assert_eq!(r, 3);
        assert_eq!((d10, d18, d14), (0, 0, 0));
        let r = r615eq_46fcf0(0x11, 0x22, 0x33, &mut d10, &mut d18, &mut d14);
        assert_eq!(r, 3);
        assert_eq!((d10, d18, d14), (0x11, 0x22, 0x33));
        assert_eq!(R615EQ_DWORD_689DC4, [0; 7]);
        assert_eq!(R615EQ_DWORD_689DC8, [0; 7]);
        assert_eq!(R615EQ_DWORD_689DCC, [0; 7]);
    }

    #[test]
    fn r615eq_4702d0_gate_729284_and_float_contract() {
        let seen = Cell::new((0u32, 0u32, 0u32));
        let r = r615eq_4702d0(0x1111, 0, 97, |a, v, z| seen.set((a, v.to_bits(), z)));
        assert_eq!(r, 0);
        assert_eq!(seen.get(), (0x1111, 0x3F43_870E, 0));

        let called = Cell::new(false);
        let r = r615eq_4702d0(0x1111, 1, 97, |_, _, _| called.set(true));
        assert_eq!(r, 0);
        assert!(!called.get());
        assert_eq!(R615EQ_DWORD_729284, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(R615EQ_DWORD_7C3CF0, [100, 100, 100, 100, 100, 97, 97]);
        assert_eq!(R615EQ_F32_4702D0_INPUTLIVE_BITS, 0x3F43_870E);
        assert_eq!(R615EQ_DIRECT_CALLS[13], &[(48, 0x004B_C770)]);
    }

    #[test]
    fn r615eq_55f2c0_dispatch_9eeb88_and_hook_gate() {
        let called = Cell::new(false);
        let r = r615eq_55f2c0(
            0x1000,
            0,
            None::<fn(u32)>,
            0xABCD,
            || called.set(true),
            || panic!("probe must not run on the !=9 path"),
        );
        assert_eq!(r, 0xABCD);
        assert!(called.get());

        let r = r615eq_55f2c0(
            0x1000,
            9,
            None::<fn(u32)>,
            0xABCD,
            || panic!("55F0E0 must not run when 9EEB88==9"),
            || panic!("probe must not run when the hook is null"),
        );
        assert_eq!(r, 0xABCD);

        let hook = Cell::new(false);
        let r = r615eq_55f2c0(
            0x1000,
            9,
            Some(|a: u32| {
                assert_eq!(a, 0x1000);
                hook.set(true);
            }),
            0xABCD,
            || panic!(),
            || 0,
        );
        assert_eq!(r, 0xABCD);
        assert!(!hook.get());

        let hook = Cell::new(false);
        let r = r615eq_55f2c0(
            0x1000,
            9,
            Some(|a: u32| {
                assert_eq!(a, 0x1000);
                hook.set(true);
            }),
            0xABCD,
            || panic!(),
            || 1,
        );
        assert_eq!(r, 0xABCD);
        assert!(hook.get());
        assert_eq!(R615EQ_DWORD_9EEB88, [0; 7]);
        assert_eq!(R615EQ_DWORD_5C5ED4, [0; 7]);
    }

    #[test]
    fn r615eq_497d90_advances_or_resets_index_from_dump_table() {
        let words = R615EQ_WORD_5B8256_8[0];
        let mut idx = R615EQ_DWORD_72AF24[0];
        let reads = Cell::new(Vec::<u32>::new());
        let r = r615eq_497d90(&mut idx, |i| {
            let mut v = reads.take();
            v.push(i);
            reads.set(v);
            words[i as usize]
        });
        assert_eq!(r, 2);
        assert_eq!(idx, 1);
        assert_eq!(reads.take(), vec![0]);

        let mut idx = 0u32;
        let mut seq = Vec::new();
        for _ in 0..4 {
            r615eq_497d90(&mut idx, |i| words[i as usize]);
            seq.push(idx);
        }
        assert_eq!(seq, vec![1, 2, 3, 0]);
        assert_eq!(words, [627, 960, 627, 0, 0, 0, 0, 0]);

        let mut idx = 7u32;
        r615eq_497d90(&mut idx, |i| {
            assert_eq!(i, 7);
            0
        });
        assert_eq!(idx, 0);
    }

    #[test]
    fn r615eq_518cd0_copies_string_sets_f0_853638_and_returns_value() {
        let mut dst = [0xEEu8; 16];
        let mut f0 = 0x1111u32;
        let mut f638 = 0u32;
        let r = r615eq_518cd0(b"Hi\0", 0xCAFE_BABE, &mut dst, &mut f0, &mut f638);
        assert_eq!(r, 0xCAFE_BABE);
        assert_eq!(f0, 0xCAFE_BABE);
        assert_eq!(f638, 1);
        assert_eq!(&dst[..3], b"Hi\0");
        assert_eq!(&dst[3..], &[0xEE; 13]);

        let mut dst = [0u8; 8];
        let mut f0 = 0u32;
        let mut f638 = 0u32;
        let r = r615eq_518cd0(b"ABC\0", 7, &mut dst, &mut f0, &mut f638);
        assert_eq!((r, f0, f638), (7, 7, 1));
        assert_eq!(&dst[..4], b"ABC\0");
        assert_eq!(R615EQ_DWORD_8535F0, [0; 7]);
        assert_eq!(R615EQ_DWORD_853638, [0; 7]);
        assert_eq!(R615EQ_BYTES_8535F4_16[0], [0; 16]);
    }

    #[test]
    fn r615eq_542ab0_gated_200r_div_65536() {
        let seen = Cell::new(0u32);
        let mut dst = -1i32;
        r615eq_542ab0(
            R615EQ_DWORD_853B5C[0],
            |arg| {
                seen.set(arg);
                1000
            },
            &mut dst,
        );
        assert_eq!(seen.get(), 2236);
        assert_eq!(dst, 3); // trunc(200000 / 65536)

        let mut dst = -1i32;
        r615eq_542ab0(
            R615EQ_DWORD_853B5C[1],
            |_| panic!("even byte must skip"),
            &mut dst,
        );
        assert_eq!(dst, -1);
        let mut dst = -1i32;
        r615eq_542ab0(
            R615EQ_DWORD_853B5C[3],
            |arg| {
                assert_eq!(arg, 2676);
                1000
            },
            &mut dst,
        );
        assert_eq!(dst, 3);

        for &(r, want) in &[
            (65536i32, 200i32),
            (327, 0),
            (328, 1),
            (-328, -1),
            (-327, 0),
            (0, 0),
            (32768, 100),
            (-65536, -200),
        ] {
            let mut d = 0i32;
            r615eq_542ab0(1, |_| r, &mut d);
            assert_eq!(d, want, "r={r}");
        }
        assert_eq!(R615EQ_BYTE_853B5C, [47, 210, 212, 157, 162, 0, 214]);
        assert_eq!(R615EQ_DWORD_853B5C, [559, 466, 468, 669, 674, 0, 470]);
        assert_eq!(R615EQ_DWORD_8B1BE4, [0; 7]);
    }

    #[test]
    fn r615eq_57a8ac_57b064_57bcc0_object_initialisers() {
        let mut obj = [0xFFu8; 32];
        let store = Cell::new((0u32, 0u32));
        let r = r615eq_57a8ac(&mut obj, 0x1000, 0x2000, 0x3000, |p, v| store.set((p, v)));
        assert_eq!(r, 0);
        assert_eq!(store.get(), (0x1000, 0x0057_A808));
        assert_eq!(&obj[0..8], &[0; 8]);
        assert_eq!(&obj[0x10..0x13], &[0; 3]);
        assert_eq!(&obj[0x14..0x18], &0x1000u32.to_le_bytes());
        assert_eq!(&obj[0x18..0x1C], &0x2000u32.to_le_bytes());
        assert_eq!(&obj[0x1C..0x20], &0x3000u32.to_le_bytes());
        assert_eq!(&obj[0x13..0x14], &[0xFF]);
        assert_eq!(&obj[0x08..0x10], &[0xFF; 8]);

        let mut obj = [0xFFu8; 36];
        let store = Cell::new((0u32, 0u32));
        let r = r615eq_57b064(&mut obj, 0x1000, 0x2000, 0x3000, |p, v| store.set((p, v)));
        assert_eq!(r, 0);
        assert_eq!(store.get(), (0x1000, 0x0057_AFC0));
        assert_eq!(&obj[0..8], &[0; 8]);
        assert_eq!(&obj[0x14..0x17], &[0; 3]);
        assert_eq!(&obj[0x18..0x1C], &0x1000u32.to_le_bytes());
        assert_eq!(&obj[0x1C..0x20], &0x2000u32.to_le_bytes());
        assert_eq!(&obj[0x20..0x24], &0x3000u32.to_le_bytes());
        assert_eq!(&obj[0x17..0x18], &[0xFF]);
        assert_eq!(&obj[0x08..0x14], &[0xFF; 12]);

        let mut obj = [0xFFu8; 44];
        let store = Cell::new((0u32, 0u32));
        let r = r615eq_57bcc0(&mut obj, 0x1000, 0x2000, 0x3000, |p, v| store.set((p, v)));
        assert_eq!(r, 0);
        assert_eq!(store.get(), (0x1000, 0x0057_BC1C));
        assert_eq!(&obj[0..8], &[0; 8]);
        assert_eq!(&obj[0x1C..0x1F], &[0; 3]);
        assert_eq!(&obj[0x20..0x24], &0x1000u32.to_le_bytes());
        assert_eq!(&obj[0x24..0x28], &0x2000u32.to_le_bytes());
        assert_eq!(&obj[0x28..0x2C], &0x3000u32.to_le_bytes());
        assert_eq!(&obj[0x1F..0x20], &[0xFF]);
        assert_eq!(&obj[0x08..0x1C], &[0xFF; 20]);
    }

    #[test]
    fn r615eq_583368_inits_and_returns_144() {
        let mut obj = [0xFFu8; 36];
        let mut cb1 = 0u32;
        let mut cb2 = 0u32;
        let r = r615eq_583368(&mut obj, 0xAAAA, 0xBBBB, &mut cb1, &mut cb2);
        assert_eq!(r, 144);
        assert_eq!(cb1, 0x0058_31D4);
        assert_eq!(cb2, 0x0058_31D0);
        assert_eq!(&obj[0x1C..0x24], &[0; 8]);
        assert_eq!(&obj[4..12], &[0; 8]);
        assert_eq!(&obj[0x14..0x18], &0xBBBBu32.to_le_bytes());
        assert_eq!(&obj[0x18..0x1C], &0xAAAAu32.to_le_bytes());
        assert_eq!(&obj[0..4], &[0xFF; 4]);
        assert_eq!(&obj[12..0x14], &[0xFF; 8]);
    }

    #[test]
    fn r615eq_442650_writes_7c4b40_and_conditional_minus5() {
        let mut a = 0i32;
        let mut b = 0i32;
        let r = r615eq_442650(
            R615EQ_DWORD_7C4B40[0] as i32,
            R615EQ_DWORD_7C4D04[0] as i32,
            &mut a,
            &mut b,
        );
        assert_eq!(r, 0);
        assert_eq!((a, b), (10, 10));

        let mut a = 0i32;
        let mut b = 0i32;
        let r = r615eq_442650(10, 5, &mut a, &mut b);
        assert_eq!(r, 0);
        assert_eq!((a, b), (10, 0));

        let mut a = 0i32;
        let mut b = 0i32;
        r615eq_442650(10, 7, &mut a, &mut b);
        assert_eq!((a, b), (10, 2));

        let mut a = 0i32;
        let mut b = 0i32;
        r615eq_442650(10, 2, &mut a, &mut b);
        assert_eq!((a, b), (10, 10));
        assert_eq!(R615EQ_DWORD_7C4B40, [10; 7]);
        assert_eq!(R615EQ_DWORD_7C4D04, [2; 7]);
    }
}
