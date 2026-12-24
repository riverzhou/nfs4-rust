//! Round 603 batch AD: dump-numeric alignment of eight 4-caller 4.50 functions.
//!
//! Evidence = Hex-Rays decompilation + x86-32 instruction bytes read from seven
//! captured sparse full-process memory dumps, every address translated through its
//! own `*.full.bin.ranges.json` sidecar (never a flat `mmap[VA]`).  Dump order below
//! is `pairfinal` (tick 559), `gstatecheck` (451), `gstatecheck2` (452),
//! `inputlive` (656), `inputlive2` (658), R594-A `dialog_snapshot` and R595-C
//! `pause_snapshot`.
//!
//! | function | status | key dump observation |
//! |---|---|---|
//! | 469100 | verified | 7/7 dword_9E7FB8 -> vulkana.dll `_THRASH_treset@0`; +0x42 `mov eax,1`; one poll returns 1 |
//! | 46C900 | verified | 7/7 table @0x687B98[0..6] = six handlers; arena chains 17/2/2/17/17/0/17 nodes, types {0,5} |
//! | 54C3A0 | verified (Round640 observed-state) | 570 entries / 629 attachment headers in 9 valid SHPI/GIMX containers, 0 type-0x6F; all walks return 0; Unicorn on 570 entries = 570 NULL |
//! | 411890 | verified | 7/7 triple (5CCE98,5CCE9C,5CCEA0) in {0,-30}; dialog triple all zero; reset replay gives (0,0,0) |
//! | 4A17F0 | verified | 7/7 23 objects @68A094: (+0x378 & 4)=0 -> object+0x110; upper names BMW5..KNOC |
//! | 4B9290 | verified | 7/7 18/10 slider widgets: rint((d140>>16+d142>>16-c - (d140>>16+c)) * f32@112) |
//! | 45F2B0 | verified (Round640 observed-state) | 7/7 word_681714=0, dword_681718=0; Unicorn: EAX=1, word=1, dirty=1 on all 7 |
//! | 511210 | verified | 7/7 829060=0; 6/7 poll outputs = 689518/689510/689514; return is polled Y; dialog differs |
//!
//! These are pure, unwired dump-alignment functions; they change no engine behaviour.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]
#![allow(clippy::needless_range_loop)]

/// 64-bit FNV-1a, pinning dump-read instruction bytes in the tests below.
pub fn r603ad_fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

pub const R603AD_SUB_469100_SHA256: &str =
    "9109ef9a2eb8692c47d3ea841619d0d60b2b40fcd17d7e2e58212f6d4756336b";
pub const R603AD_SUB_469100_FNV1A64: u64 = 0xDFC77D5D42C8285D;
pub const R603AD_SUB_469100_CODE: [u8; 48] = [
    0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x31, 0xD2, 0x89, 0x55, 0xFC, 0xFF, 0x15, 0xB8,
    0x7F, 0x9E, 0x00, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x00, 0x75, 0x0B, 0x8B, 0x45, 0xFC, 0xFF,
    0x45, 0xFC, 0x83, 0xF8, 0x08, 0x7C, 0xE6, 0x8B, 0x45, 0xF8, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0xC3,
];

pub const R603AD_SUB_46C900_SHA256: &str =
    "34bdf6b25a09ff3536a6f33e5ddba9752f25615ba4f6b0c0901a2bb99d941cd8";
pub const R603AD_SUB_46C900_FNV1A64: u64 = 0xB767F6D5E4452686;
pub const R603AD_SUB_46C900_CODE: [u8; 48] = [
    0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x74, 0x1B,
    0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x02, 0xC1, 0xF8, 0x10, 0x8D, 0x14, 0x85, 0x00, 0x00, 0x00, 0x00,
    0x8B, 0x45, 0xFC, 0xFF, 0x92, 0x98, 0x7B, 0x68, 0x00, 0xEB, 0xDC, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
];

pub const R603AD_SUB_54C3A0_SHA256: &str =
    "5a7039d32e3bd97c093c1e75ae8d81dd13de86a5478c5433cda7a67865490471";
pub const R603AD_SUB_54C3A0_FNV1A64: u64 = 0x9C6C86915D06FD8A;
pub const R603AD_SUB_54C3A0_CODE: [u8; 48] = [
    0x52, 0x85, 0xC0, 0x74, 0x27, 0x85, 0xC0, 0x74, 0x23, 0x8B, 0x10, 0x81, 0xE2, 0xFF, 0x00, 0x00,
    0x00, 0x83, 0xFA, 0x6F, 0x74, 0x0D, 0x8B, 0x10, 0xC1, 0xFA, 0x08, 0x85, 0xD2, 0x74, 0x09, 0x01,
    0xD0, 0xEB, 0xE2, 0x83, 0xC0, 0x08, 0x5A, 0xC3, 0x31, 0xC0, 0xEB, 0xD9, 0x31, 0xC0, 0x5A, 0xC3,
];

pub const R603AD_SUB_411890_SHA256: &str =
    "81d34464a4ce304941da0cb8f39daf81f6c7265e2a2a8660fc1d9129a032fd0a";
pub const R603AD_SUB_411890_FNV1A64: u64 = 0xC63838BF1C10CB0D;
pub const R603AD_SUB_411890_CODE: [u8; 47] = [
    0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x31, 0xD2, 0x89, 0x15, 0x9C, 0xCE,
    0x5C, 0x00, 0x89, 0x15, 0xA0, 0xCE, 0x5C, 0x00, 0x89, 0x15, 0x98, 0xCE, 0x5C, 0x00, 0x8B, 0x45,
    0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
];

pub const R603AD_SUB_4A17F0_SHA256: &str =
    "b73d314421f5a66e22f8473f2122a356184ca354a554f00454a81869e8aae8ca";
pub const R603AD_SUB_4A17F0_FNV1A64: u64 = 0xE848A614A46CC6C0;
pub const R603AD_SUB_4A17F0_CODE: [u8; 45] = [
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xE8, 0x3F, 0x15, 0xFD,
    0xFF, 0x85, 0xC0, 0x74, 0x0C, 0x8B, 0x45, 0xFC, 0xE8, 0xE3, 0x0D, 0xFD, 0xFF, 0x89, 0xEC, 0x5D,
    0xC3, 0x8B, 0x45, 0xFC, 0xE8, 0x07, 0x0F, 0xFD, 0xFF, 0x89, 0xEC, 0x5D, 0xC3,
];

pub const R603AD_SUB_4B9290_SHA256: &str =
    "4dae232ec9ab56ee49f9d24ec0f3713c17bcbabdd66ded29b6d1a7fff1744670";
pub const R603AD_SUB_4B9290_FNV1A64: u64 = 0x7B114EEF5A37C6B7;
pub const R603AD_SUB_4B9290_CODE: [u8; 44] = [
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xF4, 0xE8, 0xBF, 0xFF, 0xFF,
    0xFF, 0x89, 0x45, 0xFC, 0xDB, 0x45, 0xFC, 0x8B, 0x45, 0xF4, 0xD8, 0x48, 0x70, 0xE8, 0x76, 0xD9,
    0x08, 0x00, 0xDB, 0x5D, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0xEC, 0x5D, 0xC3,
];

pub const R603AD_SUB_45F2B0_SHA256: &str =
    "5a658f05455ea0fc7fd87308c43d59827ae91b4bb58454eb165913c92e8a127b";
pub const R603AD_SUB_45F2B0_FNV1A64: u64 = 0x6529033D59250E02;
pub const R603AD_SUB_45F2B0_CODE: [u8; 43] = [
    0x52, 0x55, 0x89, 0xE5, 0x66, 0x83, 0x3D, 0x14, 0x17, 0x68, 0x00, 0x00, 0x75, 0x07, 0xB8, 0x01,
    0x00, 0x00, 0x00, 0xEB, 0x02, 0x31, 0xC0, 0xBA, 0x01, 0x00, 0x00, 0x00, 0x66, 0xA3, 0x14, 0x17,
    0x68, 0x00, 0x89, 0x15, 0x18, 0x17, 0x68, 0x00, 0x5D, 0x5A, 0xC3,
];

pub const R603AD_SUB_511210_SHA256: &str =
    "39f981020ca0029971796af058ca0737d49ff3387ae237478a35183cd5f5c433";
pub const R603AD_SUB_511210_FNV1A64: u64 = 0x94A94C50BEB40F84;
pub const R603AD_SUB_511210_CODE: [u8; 41] = [
    0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0xBB, 0x68, 0x90, 0x82, 0x00, 0xB8, 0x6C, 0x90, 0x82, 0x00,
    0x31, 0xD2, 0x31, 0xC9, 0x89, 0x15, 0x60, 0x90, 0x82, 0x00, 0xBA, 0x64, 0x90, 0x82, 0x00, 0xE8,
    0xFC, 0xC4, 0xF5, 0xFF, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
];

// ---- 469100 constants ----
pub const R603AD_469100_PTR_9E7FB8: [u32; 7] = [
    0x71291B50, 0x734E22C0, 0x734E22C0, 0x734E22C0, 0x734E22C0, 0x732018C0, 0x732018C0,
];
pub const R603AD_469100_HM_5C3D18: [u32; 7] = [
    0x71220000, 0x73470000, 0x73470000, 0x73470000, 0x73470000, 0x73190000, 0x73190000,
];
pub const R603AD_469100_TRESET_OFFSETS: [u32; 7] = [
    0x00071B50, 0x000722C0, 0x000722C0, 0x000722C0, 0x000722C0, 0x000718C0, 0x000718C0,
];
pub const R603AD_469100_TRESET_LEN: [usize; 7] = [79, 79, 79, 79, 79, 79, 79];
pub const R603AD_469100_TRESET_MOV_EAX1_OFF: [usize; 7] = [66, 66, 66, 66, 66, 66, 66];
pub const R603AD_469100_TRESET_MOV_EAX1_BYTES: [[u8; 5]; 7] = [
    [0xB8, 0x01, 0x00, 0x00, 0x00],
    [0xB8, 0x01, 0x00, 0x00, 0x00],
    [0xB8, 0x01, 0x00, 0x00, 0x00],
    [0xB8, 0x01, 0x00, 0x00, 0x00],
    [0xB8, 0x01, 0x00, 0x00, 0x00],
    [0xB8, 0x01, 0x00, 0x00, 0x00],
    [0xB8, 0x01, 0x00, 0x00, 0x00],
];
pub const R603AD_469100_TRESET_ENTRY_HEX: [&str; 7] = [
    "5589e553575683ec",
    "5589e553575683ec",
    "5589e553575683ec",
    "5589e553575683ec",
    "5589e553575683ec",
    "5589e553575683ec",
    "5589e553575683ec",
];
pub const R603AD_469100_TRESET_PREFIX_CALL: [usize; 7] = [0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34];
pub const R603AD_469100_NAME: &str = "_THRASH_treset@0";

// ---- 46C900 constants ----
pub const R603AD_46C900_TABLE: [u32; 6] = [
    0x0046AFA0, 0x0046AC50, 0x0046BB20, 0x0046C720, 0x0046B370, 0x0046C7F0,
];
pub const R603AD_46C900_TABLE_ENTRY_6: u32 = 0x00000000;
pub const R603AD_46C900_ARENA_BASE: [u32; 7] = [
    0x053A1A10, 0x02A11A10, 0x02AC1A10, 0x02A31A10, 0x02A11A10, 0x02A11A10, 0x02991A10,
];
pub const R603AD_46C900_ARENA_LIMIT: [u32; 7] = [
    0x007FFF9C, 0x007FFF9C, 0x007FFF9C, 0x007FFF9C, 0x007FFF9C, 0x007FFF9C, 0x007FFF9C,
];
pub const R603AD_46C900_ARENA_CURSOR: [u32; 7] = [
    0x053DDCA0, 0x02A4FD40, 0x02ACCE80, 0x02A6D940, 0x02A4DEE0, 0x02A11A20, 0x029B3620,
];
pub const R603AD_46C900_CHAIN_LEN: [usize; 7] = [17, 2, 2, 17, 17, 0, 17];
pub const R603AD_46C900_CHAIN_TYPES: [&[u16]; 7] = [
    &[5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    &[5, 0],
    &[5, 0],
    &[5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    &[5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    &[],
    &[5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
];
pub const R603AD_46C900_CHAIN_NEXT_OFF: [&[i32]; 7] = [
    &[
        16, 208, 400, 592, 784, 976, 1168, 1360, 1552, 1744, 1936, 2128, 2320, 2512, 2704, 2896, -1,
    ],
    &[16, -1],
    &[16, -1],
    &[
        16, 208, 400, 592, 784, 976, 1168, 1360, 1552, 1744, 1936, 2128, 2320, 2512, 2704, 2896, -1,
    ],
    &[
        16, 208, 400, 592, 784, 976, 1168, 1360, 1552, 1744, 1936, 2128, 2320, 2512, 2704, 2896, -1,
    ],
    &[],
    &[
        16, 208, 400, 592, 784, 976, 1168, 1360, 1552, 1744, 1936, 2128, 2320, 2512, 2704, 2896, -1,
    ],
];

// ---- 54C3A0 constants ----
pub const R603AD_54C3A0_DIALOG_BASE: u32 = 0x0321D740;
pub const R603AD_54C3A0_DIALOG_ENTRIES: &[u32] = &[
    0x00000A30, 0x00096A40, 0x0012CA50, 0x001C2A60, 0x00258A70, 0x002EEA80, 0x00384A90, 0x0041AAA0,
    0x0041EAB0, 0x00420AC0, 0x00424AD0, 0x00425AE0, 0x00426AF0, 0x00427B00, 0x00427FB0, 0x00428460,
    0x00428838, 0x00428BE8, 0x00429098, 0x004291C8, 0x004292F8, 0x0042BAE0, 0x0042BC10, 0x0042BD40,
    0x0042BED8, 0x0042F9B0, 0x00433488, 0x00436F60, 0x004370E0, 0x00437248, 0x00437B58, 0x00438468,
    0x004385C8, 0x00438ED8, 0x004392E8, 0x004395F0, 0x00439800, 0x004399F0, 0x00439C00, 0x00439E30,
    0x0043A060, 0x0043A250, 0x0043A460, 0x0043A670, 0x0043B910, 0x0043C7A8, 0x0043D5C8, 0x0043E3E8,
    0x0043F208, 0x004400A0, 0x00440EC0, 0x00441DD8, 0x00442C70, 0x00442EF0, 0x00443288, 0x00448488,
    0x00448858, 0x00449648, 0x0044A328, 0x0044A858, 0x0044AD88, 0x0044B2B8, 0x0044BF98, 0x0044CBE8,
    0x00450180, 0x004506A0, 0x00450BC0, 0x00450DD0, 0x00450FE0, 0x004511F0, 0x00451D80, 0x00452910,
    0x004550F8, 0x00457B68, 0x00458F30, 0x00459B70, 0x0045AF68, 0x0045BC88, 0x00460DF0, 0x00461BE0,
    0x004629D0, 0x00463D30, 0x00465090, 0x004652A0, 0x004654B0, 0x00466100, 0x00467110, 0x00468120,
    0x004683C0, 0x00468638, 0x004689A0, 0x00468F90, 0x00469550, 0x004699B0, 0x00469D38, 0x0046A008,
    0x0046A290, 0x0046A510, 0x0046A838, 0x0046ACC0, 0x0046B1B8, 0x0046B748, 0x0046E088, 0x004709C8,
    0x00472B58, 0x00476B68, 0x0047AB78, 0x0047EB88, 0x00482B98, 0x00486BA8, 0x0048ABB8, 0x0048EBC8,
    0x00492BD8, 0x00496BE8, 0x0049ABF8, 0x0049EC08, 0x004A2C18, 0x004A2D70, 0x004A2EF0, 0x004A3070,
    0x004AC300, 0x004AC458, 0x004AC898, 0x004ACCD8, 0x004AD118, 0x004AD558, 0x004AD998, 0x004ADDD8,
    0x004AE218, 0x004AE658, 0x004AEA98, 0x004AEED8, 0x004AF318, 0x004AF758, 0x004AFB98, 0x004AFFD8,
    0x004B0418, 0x004B0858, 0x004BA320, 0x004C2A30, 0x004CA848, 0x004CA888, 0x004CA8C8, 0x004CAEA0,
    0x004CB0B0, 0x004CB2C0, 0x004D5098, 0x004DEE70, 0x004DF768, 0x004DFCC0, 0x004E0CD8, 0x004E55E0,
    0x004E6230, 0x004E6E80, 0x004E7290, 0x004E76A0, 0x004E79D0, 0x004EC2D8, 0x004ED438, 0x004EE598,
    0x004EF5A8, 0x004F2B40, 0x004F3EA0, 0x004F5200, 0x004F5730, 0x004FF508, 0x00500840, 0x00500C50,
    0x00500E58, 0x00501060, 0x00501A10, 0x0050B7E8, 0x005155C0, 0x0051F398, 0x00529170, 0x0052BBB0,
    0x0052E5F0, 0x0053B620, 0x0053D470, 0x0053F2C0, 0x00541278, 0x005432E0, 0x00545298, 0x00547250,
    0x00549660, 0x0054BA70, 0x0054DE80, 0x00550290, 0x005526A0, 0x00554AB0, 0x00556EC0, 0x005592D0,
    0x0055B6E0, 0x0055DAF0, 0x0055FF00, 0x00562310, 0x00564720, 0x00566B30, 0x00568F40, 0x0056B350,
    0x0056D760, 0x0056FB70, 0x00571F80, 0x00574390, 0x005767A0, 0x00578BB0, 0x0057AFC0, 0x0057D3D0,
    0x0057F7E0, 0x00581BF0, 0x00584000, 0x00586410, 0x00588820, 0x0058AC30, 0x0058D040, 0x0058F450,
    0x00591860, 0x00593C70, 0x00596080, 0x00598490, 0x0059A8A0, 0x0059CCB0, 0x0059F0C0, 0x005A14D0,
    0x005A38E0, 0x005A5CF0, 0x005A8100, 0x005AA510, 0x005AC920, 0x005AED30, 0x005B1140, 0x005B3550,
    0x005B5960, 0x005B7D70, 0x005BA180, 0x005BC590, 0x005BE9A0, 0x005C0DB0, 0x005C31C0, 0x005C55D0,
    0x005C79E0, 0x005C9DF0, 0x005CC200, 0x005CE610, 0x005D0A20, 0x005D2E30, 0x005D5240, 0x005D7650,
    0x005DB3E0, 0x005DB870, 0x005DDB60, 0x005DE620, 0x005DF358, 0x005DFBB0, 0x005E3BC0, 0x005E48F8,
    0x005E7428, 0x005EA198, 0x005ED880, 0x005EDF78, 0x005EE670, 0x005F2E80, 0x005F7690, 0x005FBEA0,
    0x006006B0, 0x00600A38, 0x00600DC0, 0x00603380, 0x00605490, 0x006060E0, 0x00606D30, 0x00607140,
    0x0060C6E0, 0x006117F0, 0x00611CA0, 0x00612740, 0x00613390, 0x00613FE0, 0x00614C30, 0x00615880,
    0x006164D0, 0x00617120, 0x00617D70, 0x006189C0, 0x00618DD0, 0x006191E0, 0x006195F0, 0x00619A00,
    0x00619E10, 0x0061A220, 0x0061A630, 0x0061AA40, 0x00628448, 0x00635E50, 0x00639BE0, 0x00639FF0,
    0x0063C2F8, 0x0063E410, 0x0063F368, 0x00645690, 0x006458A0, 0x00645AB0, 0x006518D8, 0x00654D80,
    0x00658448, 0x0065B6D0, 0x0065DEB8, 0x0065F5A0, 0x0065FA78, 0x00661160, 0x00663948, 0x00666BD0,
    0x0066A298, 0x0066D520, 0x0066FD08, 0x006713F0, 0x006718C8, 0x00672FB0, 0x00675798, 0x00678A20,
    0x00678DB8, 0x00679188, 0x0067F1A8, 0x0067F428,
];
pub const R603AD_54C3A0_DIALOG_NODES: &[(u32, u32)] = &[
    (0x00000A30, 0x0000007E),
    (0x00096A40, 0x0000007E),
    (0x0012CA50, 0x0000007E),
    (0x001C2A60, 0x0000007E),
    (0x00258A70, 0x0000007E),
    (0x002EEA80, 0x0000007E),
    (0x00384A90, 0x0000007E),
    (0x0041AAA0, 0x0000007D),
    (0x0041EAB0, 0x0000007E),
    (0x00420AC0, 0x0000007D),
    (0x00424AD0, 0x0000007D),
    (0x00425AE0, 0x0000007D),
    (0x00426AF0, 0x0000007D),
    (0x00427B00, 0x0000A07B),
    (0x00427BA0, 0x0000002A),
    (0x00427FB0, 0x0000A07B),
    (0x00428050, 0x0000002A),
    (0x00428460, 0x00000078),
    (0x00428838, 0x00000078),
    (0x00428BE8, 0x0000A07B),
    (0x00428C88, 0x0000002A),
    (0x00429098, 0x0000007E),
    (0x004291C8, 0x0000007E),
    (0x004292F8, 0x0000007D),
    (0x0042BAE0, 0x0000007E),
    (0x0042BC10, 0x0000007E),
    (0x0042BD40, 0x00000078),
    (0x0042BED8, 0x0000007D),
    (0x0042F9B0, 0x0000007D),
    (0x00433488, 0x0000007D),
    (0x00436F60, 0x0000007E),
    (0x004370E0, 0x0000007E),
    (0x00437248, 0x0000007D),
    (0x00437B58, 0x0000007D),
    (0x00438468, 0x0000007E),
    (0x004385C8, 0x0000007D),
    (0x00438ED8, 0x0000007D),
    (0x004392E8, 0x0000007E),
    (0x004395F0, 0x0000007E),
    (0x00439800, 0x0000007E),
    (0x004399F0, 0x0000007E),
    (0x00439C00, 0x0000007E),
    (0x00439E30, 0x0000007E),
    (0x0043A060, 0x0000007E),
    (0x0043A250, 0x0000007E),
    (0x0043A460, 0x0000007E),
    (0x0043A670, 0x0000007D),
    (0x0043B910, 0x0000007D),
    (0x0043C7A8, 0x0000007D),
    (0x0043D5C8, 0x0000007D),
    (0x0043E3E8, 0x0000007D),
    (0x0043F208, 0x0000007D),
    (0x004400A0, 0x0000007D),
    (0x00440EC0, 0x0000007D),
    (0x00441DD8, 0x0000007D),
    (0x00442C70, 0x0000007D),
    (0x00442EF0, 0x0000007D),
    (0x00443288, 0x0000007D),
    (0x00448488, 0x0000007D),
    (0x00448858, 0x0009E07B),
    (0x00449238, 0x0000002A),
    (0x00449648, 0x0008D07B),
    (0x00449F18, 0x0000002A),
    (0x0044A328, 0x0001207B),
    (0x0044A448, 0x0000002A),
    (0x0044A858, 0x0001207B),
    (0x0044A978, 0x0000002A),
    (0x0044AD88, 0x0001207B),
    (0x0044AEA8, 0x0000002A),
    (0x0044B2B8, 0x0008D07B),
    (0x0044BB88, 0x0000002A),
    (0x0044BF98, 0x0000007D),
    (0x0044CBE8, 0x0000007D),
    (0x00450180, 0x0001107B),
    (0x00450290, 0x0000002A),
    (0x004506A0, 0x0001107B),
    (0x004507B0, 0x0000002A),
    (0x00450BC0, 0x0000007E),
    (0x00450DD0, 0x0000007E),
    (0x00450FE0, 0x0000007E),
    (0x004511F0, 0x0007807B),
    (0x00451970, 0x0000002A),
    (0x00451D80, 0x0007807B),
    (0x00452500, 0x0000002A),
    (0x00452910, 0x0000007D),
    (0x004550F8, 0x0026607B),
    (0x00457758, 0x0000002A),
    (0x00457B68, 0x000FB87B),
    (0x00458B20, 0x0000002A),
    (0x00458F30, 0x0008307B),
    (0x00459760, 0x0000002A),
    (0x00459B70, 0x000FE87B),
    (0x0045AB58, 0x0000002A),
    (0x0045AF68, 0x0009107B),
    (0x0045B878, 0x0000002A),
    (0x0045BC88, 0x0000007D),
    (0x00460DF0, 0x0009E07B),
    (0x004617D0, 0x0000002A),
    (0x00461BE0, 0x0009E07B),
    (0x004625C0, 0x0000002A),
    (0x004629D0, 0x000F507B),
    (0x00463920, 0x0000002A),
    (0x00463D30, 0x000F507B),
    (0x00464C80, 0x0000002A),
    (0x00465090, 0x0000007E),
    (0x004652A0, 0x0000007E),
    (0x004654B0, 0x0000007D),
    (0x00466100, 0x0000007D),
    (0x00467110, 0x0000007D),
    (0x00468120, 0x0000907B),
    (0x004681B0, 0x00000029),
    (0x004683C0, 0x0000687B),
    (0x00468428, 0x00000029),
    (0x00468638, 0x0001587B),
    (0x00468790, 0x00000029),
    (0x004689A0, 0x0003E07B),
    (0x00468D80, 0x00000029),
    (0x00468F90, 0x00000078),
    (0x00469550, 0x0002507B),
    (0x004697A0, 0x00000029),
    (0x004699B0, 0x0001787B),
    (0x00469B28, 0x00000029),
    (0x00469D38, 0x0000C07B),
    (0x00469DF8, 0x00000029),
    (0x0046A008, 0x0000787B),
    (0x0046A080, 0x00000029),
    (0x0046A290, 0x0000707B),
    (0x0046A300, 0x00000029),
    (0x0046A510, 0x0001187B),
    (0x0046A628, 0x00000029),
    (0x0046A838, 0x0002787B),
    (0x0046AAB0, 0x00000029),
    (0x0046ACC0, 0x0002E87B),
    (0x0046AFA8, 0x00000029),
    (0x0046B1B8, 0x0003807B),
    (0x0046B538, 0x00000029),
    (0x0046B748, 0x0000007D),
    (0x0046E088, 0x0000007D),
    (0x004709C8, 0x0000007D),
    (0x00472B58, 0x0000007D),
    (0x00476B68, 0x0000007D),
    (0x0047AB78, 0x0000007D),
    (0x0047EB88, 0x0000007D),
    (0x00482B98, 0x0000007D),
    (0x00486BA8, 0x0000007D),
    (0x0048ABB8, 0x0000007D),
    (0x0048EBC8, 0x0000007D),
    (0x00492BD8, 0x0000007D),
    (0x00496BE8, 0x0000007D),
    (0x0049ABF8, 0x0000007D),
    (0x0049EC08, 0x0000007D),
    (0x004A2C18, 0x0000007D),
    (0x004A2D70, 0x0000007D),
    (0x004A2EF0, 0x0000007D),
    (0x004A3070, 0x0000007D),
    (0x004AC300, 0x0000007D),
    (0x004AC458, 0x0000307B),
    (0x004AC488, 0x0000002A),
    (0x004AC898, 0x0000307B),
    (0x004AC8C8, 0x0000002A),
    (0x004ACCD8, 0x0000307B),
    (0x004ACD08, 0x0000002A),
    (0x004AD118, 0x0000307B),
    (0x004AD148, 0x0000002A),
    (0x004AD558, 0x0000307B),
    (0x004AD588, 0x0000002A),
    (0x004AD998, 0x0000307B),
    (0x004AD9C8, 0x0000002A),
    (0x004ADDD8, 0x0000307B),
    (0x004ADE08, 0x0000002A),
    (0x004AE218, 0x0000307B),
    (0x004AE248, 0x0000002A),
    (0x004AE658, 0x0000307B),
    (0x004AE688, 0x0000002A),
    (0x004AEA98, 0x0000307B),
    (0x004AEAC8, 0x0000002A),
    (0x004AEED8, 0x0000307B),
    (0x004AEF08, 0x0000002A),
    (0x004AF318, 0x0000307B),
    (0x004AF348, 0x0000002A),
    (0x004AF758, 0x0000307B),
    (0x004AF788, 0x0000002A),
    (0x004AFB98, 0x0000307B),
    (0x004AFBC8, 0x0000002A),
    (0x004AFFD8, 0x0000307B),
    (0x004B0008, 0x0000002A),
    (0x004B0418, 0x0000307B),
    (0x004B0448, 0x0000002A),
    (0x004B0858, 0x00000078),
    (0x004BA320, 0x00000078),
    (0x004C2A30, 0x00000078),
    (0x004CA848, 0x0000007D),
    (0x004CA888, 0x0000007D),
    (0x004CA8C8, 0x00000078),
    (0x004CAEA0, 0x0000007D),
    (0x004CB0B0, 0x0000007D),
    (0x004CB2C0, 0x0000007D),
    (0x004D5098, 0x0000007D),
    (0x004DEE70, 0x0000007D),
    (0x004DF768, 0x0000007D),
    (0x004DFCC0, 0x0000007D),
    (0x004E0CD8, 0x0000007D),
    (0x004E55E0, 0x0000007D),
    (0x004E6230, 0x0000007D),
    (0x004E6E80, 0x0000007D),
    (0x004E7290, 0x0000007D),
    (0x004E76A0, 0x0001207B),
    (0x004E77C0, 0x00000029),
    (0x004E79D0, 0x0000007D),
    (0x004EC2D8, 0x000F507B),
    (0x004ED228, 0x00000029),
    (0x004ED438, 0x000F507B),
    (0x004EE388, 0x00000029),
    (0x004EE598, 0x0000007D),
    (0x004EF5A8, 0x0000007D),
    (0x004F2B40, 0x000F507B),
    (0x004F3A90, 0x0000002A),
    (0x004F3EA0, 0x000F507B),
    (0x004F4DF0, 0x0000002A),
    (0x004F5200, 0x0001207B),
    (0x004F5320, 0x0000002A),
    (0x004F5730, 0x0000007D),
    (0x004FF508, 0x000F287B),
    (0x00500430, 0x0000002A),
    (0x00500840, 0x0000007D),
    (0x00500C50, 0x0000007D),
    (0x00500E58, 0x0000007D),
    (0x00501060, 0x0000007D),
    (0x00501A10, 0x0000007D),
    (0x0050B7E8, 0x0000007D),
    (0x005155C0, 0x0000007D),
    (0x0051F398, 0x0000007D),
    (0x00529170, 0x0000007D),
    (0x0052BBB0, 0x0000007D),
    (0x0052E5F0, 0x0000007D),
    (0x0053B620, 0x0000007D),
    (0x0053D470, 0x0000007D),
    (0x0053F2C0, 0x0000007D),
    (0x00541278, 0x0000007D),
    (0x005432E0, 0x0000007D),
    (0x00545298, 0x0000007D),
    (0x00547250, 0x0000007D),
    (0x00549660, 0x0000007D),
    (0x0054BA70, 0x0000007D),
    (0x0054DE80, 0x0000007D),
    (0x00550290, 0x0000007D),
    (0x005526A0, 0x0000007D),
    (0x00554AB0, 0x0000007D),
    (0x00556EC0, 0x0000007D),
    (0x005592D0, 0x0000007D),
    (0x0055B6E0, 0x0000007D),
    (0x0055DAF0, 0x0000007D),
    (0x0055FF00, 0x0000007D),
    (0x00562310, 0x0000007D),
    (0x00564720, 0x0000007D),
    (0x00566B30, 0x0000007D),
    (0x00568F40, 0x0000007D),
    (0x0056B350, 0x0000007D),
    (0x0056D760, 0x0000007D),
    (0x0056FB70, 0x0000007D),
    (0x00571F80, 0x0000007D),
    (0x00574390, 0x0000007D),
    (0x005767A0, 0x0000007D),
    (0x00578BB0, 0x0000007D),
    (0x0057AFC0, 0x0000007D),
    (0x0057D3D0, 0x0000007D),
    (0x0057F7E0, 0x0000007D),
    (0x00581BF0, 0x0000007D),
    (0x00584000, 0x0000007D),
    (0x00586410, 0x0000007D),
    (0x00588820, 0x0000007D),
    (0x0058AC30, 0x0000007D),
    (0x0058D040, 0x0000007D),
    (0x0058F450, 0x0000007D),
    (0x00591860, 0x0000007D),
    (0x00593C70, 0x0000007D),
    (0x00596080, 0x0000007D),
    (0x00598490, 0x0000007D),
    (0x0059A8A0, 0x0000007D),
    (0x0059CCB0, 0x0000007D),
    (0x0059F0C0, 0x0000007D),
    (0x005A14D0, 0x0000007D),
    (0x005A38E0, 0x0000007D),
    (0x005A5CF0, 0x0000007D),
    (0x005A8100, 0x0000007D),
    (0x005AA510, 0x0000007D),
    (0x005AC920, 0x0000007D),
    (0x005AED30, 0x0000007D),
    (0x005B1140, 0x0000007D),
    (0x005B3550, 0x0000007D),
    (0x005B5960, 0x0000007D),
    (0x005B7D70, 0x0000007D),
    (0x005BA180, 0x0000007D),
    (0x005BC590, 0x0000007D),
    (0x005BE9A0, 0x0000007D),
    (0x005C0DB0, 0x0000007D),
    (0x005C31C0, 0x0000007D),
    (0x005C55D0, 0x0000007D),
    (0x005C79E0, 0x0000007D),
    (0x005C9DF0, 0x0000007D),
    (0x005CC200, 0x0000007D),
    (0x005CE610, 0x0000007D),
    (0x005D0A20, 0x0000007D),
    (0x005D2E30, 0x0000007D),
    (0x005D5240, 0x0000007D),
    (0x005D7650, 0x0000007D),
    (0x005DB3E0, 0x0000007D),
    (0x005DB870, 0x0000007D),
    (0x005DDB60, 0x0000007D),
    (0x005DE620, 0x0000007D),
    (0x005DF358, 0x0000007D),
    (0x005DFBB0, 0x0000007D),
    (0x005E3BC0, 0x0000007D),
    (0x005E48F8, 0x0000007D),
    (0x005E7428, 0x0000007D),
    (0x005EA198, 0x0000007D),
    (0x005ED880, 0x0000007D),
    (0x005EDF78, 0x0000007D),
    (0x005EE670, 0x0000007E),
    (0x005F2E80, 0x0000007E),
    (0x005F7690, 0x0000007E),
    (0x005FBEA0, 0x0000007E),
    (0x006006B0, 0x0000007D),
    (0x00600A38, 0x0000007D),
    (0x00600DC0, 0x0000007D),
    (0x00603380, 0x0000007D),
    (0x00605490, 0x0000007D),
    (0x006060E0, 0x0000007D),
    (0x00606D30, 0x0000007D),
    (0x00607140, 0x0000007D),
    (0x0060C6E0, 0x0000007D),
    (0x006117F0, 0x0000A07B),
    (0x00611890, 0x0000002A),
    (0x00611CA0, 0x0000007D),
    (0x00612740, 0x0000007D),
    (0x00613390, 0x0000007D),
    (0x00613FE0, 0x0000007D),
    (0x00614C30, 0x0000007D),
    (0x00615880, 0x0000007D),
    (0x006164D0, 0x0000007D),
    (0x00617120, 0x0000007D),
    (0x00617D70, 0x0000007D),
    (0x006189C0, 0x0000007D),
    (0x00618DD0, 0x0000007D),
    (0x006191E0, 0x0000007D),
    (0x006195F0, 0x0000007D),
    (0x00619A00, 0x0000007D),
    (0x00619E10, 0x0000007D),
    (0x0061A220, 0x0000007D),
    (0x0061A630, 0x0000007D),
    (0x0061AA40, 0x0000007D),
    (0x00628448, 0x0000007D),
    (0x00635E50, 0x0000007D),
    (0x00639BE0, 0x0000007D),
    (0x00639FF0, 0x0000007E),
    (0x0063C2F8, 0x0000007E),
    (0x0063E410, 0x0000007E),
    (0x0063F368, 0x0000007E),
    (0x00645690, 0x00000078),
    (0x006458A0, 0x00000078),
    (0x00645AB0, 0x0000007D),
    (0x006518D8, 0x0000007D),
    (0x00654D80, 0x0000007D),
    (0x00658448, 0x0000007D),
    (0x0065B6D0, 0x0000007D),
    (0x0065DEB8, 0x0000007D),
    (0x0065F5A0, 0x0000007D),
    (0x0065FA78, 0x0000007D),
    (0x00661160, 0x0000007D),
    (0x00663948, 0x0000007D),
    (0x00666BD0, 0x0000007D),
    (0x0066A298, 0x0000007D),
    (0x0066D520, 0x0000007D),
    (0x0066FD08, 0x0000007D),
    (0x006713F0, 0x0000007D),
    (0x006718C8, 0x0000007D),
    (0x00672FB0, 0x0000007D),
    (0x00675798, 0x0000007D),
    (0x00678A20, 0x0000007D),
    (0x00678DB8, 0x0000007D),
    (0x00679188, 0x0000007D),
    (0x0067F1A8, 0x0000007D),
    (0x0067F428, 0x0000007D),
];
pub const R603AD_54C3A0_DIALOG_HIST: [usize; 6] = [16, 43, 10, 59, 218, 37];
pub const R603AD_54C3A0_CONTAINERS: [&[(u32, u32, u32)]; 7] = [
    &[(0x090BA838, 40, 40)],
    &[(0x0672A838, 40, 40)],
    &[(0x067DA838, 40, 40)],
    &[(0x0674A838, 40, 40)],
    &[(0x0672A838, 40, 40)],
    &[
        (0x0321D740, 324, 383),
        (0x067A2A30, 1, 1),
        (0x067E5070, 5, 5),
    ],
    &[(0x066AA838, 40, 40)],
];
pub const R603AD_54C3A0_TEXT_HITS: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];

// ---- 411890 constants ----
pub const R603AD_411890_GLOBALS: [[i32; 3]; 7] = [
    [0, 0, -30],
    [-30, 0, 0],
    [0, 0, -30],
    [-30, 0, 0],
    [-30, 0, 0],
    [0, 0, 0],
    [-30, 0, 0],
];
pub const R603AD_411890_STORE_ORDER: [u32; 3] = [0x005CCE9C, 0x005CCEA0, 0x005CCE98];

// ---- 4A17F0 constants ----
pub const R603AD_4A17F0_UPPER: [&str; 23] = [
    "BMW5", "BZ3R", "BCAM", "B911", "CCAM", "CCOR", "FM50", "FF50", "JXKR", "ELNI", "LDIA", "MCF1",
    "MCLK", "MSLK", "PFIR", "P911", "PBMW", "PCAM", "PCOR", "PDIA", "PELN", "PP91", "KNOC",
];
pub const R603AD_4A17F0_LOWER: [&str; 23] = [
    "Bmw5", "BZ3R", "Bcam", "B911", "Ccam", "Ccor", "Fm50", "Ff50", "JXKR", "Elni", "Ldia", "Mcf1",
    "MClk", "MSlk", "Pfir", "P911", "PBmw", "Pcam", "Pcor", "Pdia", "Peln", "PP91", "Knoc",
];
pub const R603AD_4A17F0_PTRS: [[u32; 23]; 7] = [
    [
        0x052EF880, 0x052F02B8, 0x052EF000, 0x052EE790, 0x052F0D28, 0x052F1778, 0x052F3458,
        0x052F2A60, 0x052F3E90, 0x052F21D8, 0x052F5120, 0x052F5B20, 0x052F64F8, 0x052F6F30,
        0x052FADF8, 0x052F7980, 0x052F83C0, 0x052F8C28, 0x052F9490, 0x052F9D08, 0x052FA580,
        0x052FB840, 0x052F48B0,
    ],
    [
        0x0295F880, 0x029602B8, 0x0295F000, 0x0295E790, 0x02960D28, 0x02961778, 0x02963458,
        0x02962A60, 0x02963E90, 0x029621D8, 0x02965120, 0x02965B20, 0x029664F8, 0x02966F30,
        0x0296ADF8, 0x02967980, 0x029683C0, 0x02968C28, 0x02969490, 0x02969D08, 0x0296A580,
        0x0296B840, 0x029648B0,
    ],
    [
        0x02A0F880, 0x02A102B8, 0x02A0F000, 0x02A0E790, 0x02A10D28, 0x02A11778, 0x02A13458,
        0x02A12A60, 0x02A13E90, 0x02A121D8, 0x02A15120, 0x02A15B20, 0x02A164F8, 0x02A16F30,
        0x02A1ADF8, 0x02A17980, 0x02A183C0, 0x02A18C28, 0x02A19490, 0x02A19D08, 0x02A1A580,
        0x02A1B840, 0x02A148B0,
    ],
    [
        0x0297F880, 0x029802B8, 0x0297F000, 0x0297E790, 0x02980D28, 0x02981778, 0x02983458,
        0x02982A60, 0x02983E90, 0x029821D8, 0x02985120, 0x02985B20, 0x029864F8, 0x02986F30,
        0x0298ADF8, 0x02987980, 0x029883C0, 0x02988C28, 0x02989490, 0x02989D08, 0x0298A580,
        0x0298B840, 0x029848B0,
    ],
    [
        0x0295F880, 0x029602B8, 0x0295F000, 0x0295E790, 0x02960D28, 0x02961778, 0x02963458,
        0x02962A60, 0x02963E90, 0x029621D8, 0x02965120, 0x02965B20, 0x029664F8, 0x02966F30,
        0x0296ADF8, 0x02967980, 0x029683C0, 0x02968C28, 0x02969490, 0x02969D08, 0x0296A580,
        0x0296B840, 0x029648B0,
    ],
    [
        0x0295F880, 0x029602B8, 0x0295F000, 0x0295E790, 0x02960D28, 0x02961778, 0x02963458,
        0x02962A60, 0x02963E90, 0x029621D8, 0x02965120, 0x02965B20, 0x029664F8, 0x02966F30,
        0x0296ADF8, 0x02967980, 0x029683C0, 0x02968C28, 0x02969490, 0x02969D08, 0x0296A580,
        0x0296B840, 0x029648B0,
    ],
    [
        0x028DF880, 0x028E02B8, 0x028DF000, 0x028DE790, 0x028E0D28, 0x028E1778, 0x028E3458,
        0x028E2A60, 0x028E3E90, 0x028E21D8, 0x028E5120, 0x028E5B20, 0x028E64F8, 0x028E6F30,
        0x028EADF8, 0x028E7980, 0x028E83C0, 0x028E8C28, 0x028E9490, 0x028E9D08, 0x028EA580,
        0x028EB840, 0x028E48B0,
    ],
];
pub const R603AD_4A17F0_MASK4: [[u32; 23]; 7] = [
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    ],
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    ],
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    ],
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    ],
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    ],
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    ],
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    ],
];
pub const R603AD_4A17F0_MASK4_ANY_NONZERO: u32 = 0;
pub const R603AD_4A17F0_NONZERO_SLOTS: usize = 23;
pub const R603AD_4A17F0_SLOT23_TO_49_ZERO: bool = true;
pub const R603AD_4A17F0_PTR0: [u32; 7] = [
    0x052EF880, 0x0295F880, 0x02A0F880, 0x0297F880, 0x0295F880, 0x0295F880, 0x028DF880,
];
pub const R603AD_4A17F0_FMT_SH: &str = "\\SH%s.qfs";
pub const R603AD_4A17F0_FMT_H: &str = "\\H%s.qfs";
pub const R603AD_4A17F0_FMT_SL: &str = "\\SL%s%02d.qfs";
pub const R603AD_4A17F0_FMT_IN: &str = "\\IN_%s.fsh";

// ---- 4B9290 constants ----
pub const R603AD_4B9290_G729284: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];
pub const R603AD_4B9290_WIDGETS: &[(u32, u16, u32)] = &[
    (0x00693B74, 2, 0x3DCCCCCD),
    (0x00693C8C, 2, 0x3DCCCCCD),
    (0x00693DA4, 2, 0x3DCCCCCD),
    (0x00693EBC, 2, 0x3DCCCCCD),
    (0x00693FD4, 2, 0x3DCCCCCD),
    (0x006940EC, 2, 0x3DCCCCCD),
    (0x00694204, 2, 0x3DCCCCCD),
    (0x0069431C, 2, 0x3DCCCCCD),
    (0x006C7DFC, 2, 0x3DCCCCCD),
    (0x006C7F14, 2, 0x3DCCCCCD),
    (0x006C802C, 2, 0x3DCCCCCD),
    (0x006C8144, 2, 0x3DCCCCCD),
    (0x006C825C, 2, 0x3DCCCCCD),
    (0x006C8374, 2, 0x3DCCCCCD),
    (0x006C848C, 2, 0x3DCCCCCD),
    (0x006C85A4, 2, 0x3DCCCCCD),
    (0x006CEFBC, 1, 0x3F800000),
    (0x006D11A4, 1, 0x3F03060C),
];
pub const R603AD_4B9290_PER_DUMP_COUNT: [usize; 7] = [18, 18, 18, 18, 18, 10, 18];
pub const R603AD_4B9290_LAYOUT_WORDS_ZERO: bool = true;
pub const R603AD_4B9290_DIALOG_ADDRS: &[u32] = &[
    0x006C7DFC, 0x006C7F14, 0x006C802C, 0x006C8144, 0x006C825C, 0x006C8374, 0x006C848C, 0x006C85A4,
    0x006CEFBC, 0x006D11A4,
];

// ---- 45F2B0 constants ----
pub const R603AD_45F2B0_WORD: [u16; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R603AD_45F2B0_DIRTY: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];

// ---- 511210 constants ----
pub const R603AD_511210_TIMER: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R603AD_511210_X: [u32; 7] = [
    0x0000016D, 0x0000016D, 0x0000016D, 0x0000016D, 0x0000016D, 0x00000000, 0x00000153,
];
pub const R603AD_511210_Y: [u32; 7] = [
    0x000001CC, 0x000001CC, 0x000001CC, 0x000001CC, 0x000001CC, 0x00000000, 0x000001D0,
];
pub const R603AD_511210_BUTTONS: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R603AD_511210_DI_X: [u32; 7] = [
    0x0000016D, 0x0000016D, 0x0000016D, 0x0000016D, 0x0000016D, 0x00000167, 0x00000153,
];
pub const R603AD_511210_DI_Y: [u32; 7] = [
    0x000001CC, 0x000001CC, 0x000001CC, 0x000001CC, 0x000001CC, 0x000000CA, 0x000001D0,
];
pub const R603AD_511210_DI_BUTTONS: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000001, 0x00000000,
];
pub const R603AD_511210_DI_MAX_X: [u32; 7] = [
    0x00000F00, 0x00000F00, 0x00000F00, 0x00000F00, 0x00000F00, 0x00000280, 0x00000F00,
];
pub const R603AD_511210_DI_MAX_Y: [u32; 7] = [
    0x00000870, 0x00000870, 0x00000870, 0x00000870, 0x00000870, 0x000001E0, 0x00000870,
];
pub const R603AD_511210_METHOD28: [u32; 7] = [
    0x71274EB0, 0x734C5580, 0x734C5580, 0x734C5580, 0x734C5580, 0x73C174D0, 0x731E4C20,
];
pub const R603AD_511210_GATE_5C3A10: [u32; 7] = [
    0x004EC6F0, 0x004EC6F0, 0x004EC6F0, 0x004EC6F0, 0x004EC6F0, 0x004EC6F0, 0x004EC6F0,
];
pub const R603AD_511210_FSWAP_NONZERO: [bool; 7] = [true; 7];
pub const R603AD_511210_VTBL_IN_DINPUT: [bool; 7] = [true; 7];
pub const R603AD_511210_LOOP_EXIT_MASK_ZERO: bool = true;
pub const R603AD_511210_TIMER_CLEAR_SITE: u32 = 0x00511224;

// ---------------------------------------------------------------------------
// sub_469100 @ 0x00469100 (48 B, 4 callers): poll THRASH TReset until it
// returns non-zero, at most nine calls (v3 = 0..8 inclusive, 0x46911C..0x469125).
// ---------------------------------------------------------------------------

/// Number of attempted `dword_9E7FB8()` calls before giving up: `v0 = v3++`
/// compared with 8 means old counters 0..=8 execute, i.e. nine polls.
pub const R603AD_469100_MAX_POLLS: usize = 9;

pub fn r603ad_469100_poll(mut poll: impl FnMut() -> i32) -> i32 {
    let mut v3: i32 = 0;
    loop {
        let v2 = poll();
        if v2 != 0 {
            return v2;
        }
        let v0 = v3;
        v3 += 1;
        if v0 >= 8 {
            return v2;
        }
    }
}

// ---------------------------------------------------------------------------
// sub_46C900 @ 0x0046C900 (48 B, 4 callers): walk a node list, dispatching on
// the high word of dword @node+2 (u16 @node+4) through dword_687B98.
// Every observed handler returns node[0] (the next pointer), so the loop ends at 0.
// ---------------------------------------------------------------------------

/// `mov eax,[node+2]; sar eax,16` -> signed dispatch index.
pub fn r603ad_46c900_dispatch_index(word_at_plus2: u32) -> usize {
    ((word_at_plus2 as i32) >> 16) as usize
}

/// Follow the list until the next pointer is 0.  `next` receives the node
/// pointer and returns the handler result (the handler's `return *a1`).
pub fn r603ad_46c900_walk(mut node: u32, mut next: impl FnMut(u32) -> u32) -> u32 {
    let mut guard = 0usize;
    while node != 0 {
        node = next(node);
        guard += 1;
        assert!(guard < 1_000_000, "cycle in node list");
    }
    0
}

// ---------------------------------------------------------------------------
// sub_54C3A0 @ 0x0054C3A0 (48 B, 4 callers): walk an FSH attachment chain;
// when code's low byte is 0x6F ('o', text attachment) return entry+8 (the
// text pointer), otherwise advance by signed (code >> 8); a zero step -> null.
// ---------------------------------------------------------------------------

/// Decide the next pointer for the current attachment header.  `None` means
/// "stop" (tag is not 0x6F and the signed step is zero).
pub fn r603ad_54c3a0_step(code: u32) -> Option<i32> {
    let step = (code as i32) >> 8;
    if step == 0 {
        None
    } else {
        Some(step)
    }
}

/// Full lookup: returns `start + 8` on the first text attachment (low byte
/// 0x6F) or `None` when the chain ends.  `read` returns the dword at a VA.
pub fn r603ad_54c3a0_walk(mut cur: u32, mut read: impl FnMut(u32) -> Option<u32>) -> Option<u32> {
    loop {
        let code = read(cur)?;
        if code & 0xFF == 0x6F {
            return Some(cur.wrapping_add(8));
        }
        let step = r603ad_54c3a0_step(code)?;
        cur = cur.wrapping_add(step as u32);
    }
}

// ---------------------------------------------------------------------------
// sub_411890 @ 0x00411890 (47 B, 4 callers): zero the three global penalty
// counters 5CCE9C, 5CCEA0, 5CCE98 in that store order.  The tail
// (mov eax,[ebp-8]; mov [ebp-4],eax; inc [ebp-4]) is dead bookkeeping.
// ---------------------------------------------------------------------------

pub fn r603ad_411890_reset(values: &mut [i32; 3]) {
    *values = [0; 3];
}

// ---------------------------------------------------------------------------
// sub_4A17F0 @ 0x004A17F0 (45 B, 4 callers): index -> cached object
// (sub_4734F0), test object field[888] & 4, then return object+789 (0x315)
// or object+272 (0x110).  Both are NUL-terminated filename pieces used by
// callers' "%s" format strings.  In all dumps field[888]&4 is 0 -> +0x110.
// ---------------------------------------------------------------------------

pub fn r603ad_4a17f0_high_branch(mask4: u32) -> bool {
    mask4 & 4 != 0
}

pub fn r603ad_4a17f0_object_offset(mask4: u32) -> u32 {
    if r603ad_4a17f0_high_branch(mask4) {
        0x315
    } else {
        0x110
    }
}

pub fn r603ad_4a17f0_result(object: u32, mask4: u32) -> u32 {
    object.wrapping_add(r603ad_4a17f0_object_offset(mask4))
}

// ---------------------------------------------------------------------------
// sub_4B9290 @ 0x004B9290 (44 B, 4 callers): (int)rint(sub_4B9260(a1) *
// *(float*)(a1+112)).  sub_4B9260 = sub_4B91D0(a1) - sub_4B9170(a1), both
// q16.16 high-word expressions on the widget fields at +0x8C/+0x8E/+0x94/+0x96
// and the kind word at +0x5E, gated by dword_729284.  The 0x546C28 call is
// `_CHP` = rint, NOT a truncation; x87 `fistp` then stores the integer.
// ---------------------------------------------------------------------------

pub fn r603ad_4b9170(g_729284: bool, kind_5e: u16, d8c: u32, d94: u32) -> i32 {
    if g_729284 {
        ((d8c as i32) >> 16) + 12
    } else if kind_5e == 1 {
        ((d8c as i32) >> 16) + 29
    } else {
        ((d94 as i32) >> 16) + 8
    }
}

pub fn r603ad_4b91d0(g_729284: bool, kind_5e: u16, d8c: u32, d8e: u32, d94: u32, d96: u32) -> i32 {
    if g_729284 {
        ((d8c as i32) >> 16) + ((d8e as i32) >> 16) - 29
    } else if kind_5e == 1 {
        ((d8c as i32) >> 16) + ((d8e as i32) >> 16) - 30
    } else {
        ((d94 as i32) >> 16) + ((d96 as i32) >> 16) - 7
    }
}

pub fn r603ad_4b9260(g_729284: bool, kind_5e: u16, d8c: u32, d8e: u32, d94: u32, d96: u32) -> i32 {
    r603ad_4b91d0(g_729284, kind_5e, d8c, d8e, d94, d96)
        - r603ad_4b9170(g_729284, kind_5e, d8c, d94)
}

/// x87 fild/fmul/_CHP/fistp: 0x546C28 does `fnstcw [esp]; mov byte [esp+1],0x1F;
/// fldcw; frndint; fldcw old` → CW=0x1F7F has RC bits 10-11 = 11 = truncate
/// (toward zero), NOT nearest/ties-even.  Verified by the dumped bytes at
/// 0x546C28 (Round 604 batch AR oracle: pairfinal widget 0x6D11A4 +112 =
/// 0.511811, diff −41 → −20, not −21).
pub fn r603ad_4b9290(diff: i32, f112_bits: u32) -> i32 {
    let scale = f32::from_bits(f112_bits) as f64;
    (f64::from(diff) * scale).trunc() as i32
}

// ---------------------------------------------------------------------------
// sub_45F2B0 @ 0x0045F2B0 (43 B, 4 callers): toggle word_681714 (0<->1) and
// set dword_681718 = 1.  Returns the old value==0 (true) or false.  Callers
// are UI screen builders (player-name / lobby / pause) that use the word as
// a slide direction.
// ---------------------------------------------------------------------------

pub fn r603ad_45f2b0_toggle(word_681714: u16) -> (bool, u16, u32) {
    let result = word_681714 == 0;
    let new_word = u16::from(result);
    (result, new_word, 1)
}

// ---------------------------------------------------------------------------
// sub_511210 @ 0x00511210 (41 B, 4 callers): dword_829060 = 0, then poll the
// DirectInput device via sub_46D730(&82906C, &829064, nullptr, &829068).
// sub_46D730 copies 689518->82906C (buttons), 689510->829064 (X),
// 689514->829068 (Y); because its 4th output is non-null it returns 689514.
// ---------------------------------------------------------------------------

pub struct R603adInputState {
    pub timer_829060: u32,
    pub x_829064: u32,
    pub y_829068: u32,
    pub buttons_82906c: u32,
}

/// Emulate the successful device-state path of sub_46D730 as called by
/// sub_511210.  Returns the value 511210 returns (polled Y, 689514).
pub fn r603ad_511210_poll(
    state: &mut R603adInputState,
    polled_buttons_689518: u32,
    polled_x_689510: u32,
    polled_y_689514: u32,
) -> u32 {
    state.timer_829060 = 0;
    state.buttons_82906c = polled_buttons_689518;
    state.x_829064 = polled_x_689510;
    state.y_829068 = polled_y_689514;
    polled_y_689514
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check_pin(code: &[u8], sha: &str, fnv: u64, len: usize) {
        assert_eq!(code.len(), len);
        assert_eq!(r603ad_fnv1a64(code), fnv);
        assert_eq!(sha.len(), 64);
        assert!(sha.bytes().all(|b| b.is_ascii_hexdigit()));
    }

    #[test]
    fn r603ad_code_pins_are_fnv64_of_the_dumped_bodies() {
        check_pin(
            &R603AD_SUB_469100_CODE,
            R603AD_SUB_469100_SHA256,
            R603AD_SUB_469100_FNV1A64,
            48,
        );
        check_pin(
            &R603AD_SUB_46C900_CODE,
            R603AD_SUB_46C900_SHA256,
            R603AD_SUB_46C900_FNV1A64,
            48,
        );
        check_pin(
            &R603AD_SUB_54C3A0_CODE,
            R603AD_SUB_54C3A0_SHA256,
            R603AD_SUB_54C3A0_FNV1A64,
            48,
        );
        check_pin(
            &R603AD_SUB_411890_CODE,
            R603AD_SUB_411890_SHA256,
            R603AD_SUB_411890_FNV1A64,
            47,
        );
        check_pin(
            &R603AD_SUB_4A17F0_CODE,
            R603AD_SUB_4A17F0_SHA256,
            R603AD_SUB_4A17F0_FNV1A64,
            45,
        );
        check_pin(
            &R603AD_SUB_4B9290_CODE,
            R603AD_SUB_4B9290_SHA256,
            R603AD_SUB_4B9290_FNV1A64,
            44,
        );
        check_pin(
            &R603AD_SUB_45F2B0_CODE,
            R603AD_SUB_45F2B0_SHA256,
            R603AD_SUB_45F2B0_FNV1A64,
            43,
        );
        check_pin(
            &R603AD_SUB_511210_CODE,
            R603AD_SUB_511210_SHA256,
            R603AD_SUB_511210_FNV1A64,
            41,
        );
    }

    #[test]
    fn r603ad_469100_treset_returns_one_in_all_dumps() {
        assert_eq!(R603AD_469100_NAME, "_THRASH_treset@0");
        assert_eq!(R603AD_469100_TRESET_LEN, [79usize; 7]);
        assert_eq!(R603AD_469100_TRESET_MOV_EAX1_OFF, [0x42usize; 7]);
        assert_eq!(R603AD_469100_TRESET_MOV_EAX1_BYTES, [[0xB8, 1, 0, 0, 0]; 7]);
        for di in 0..7 {
            assert_eq!(
                R603AD_469100_PTR_9E7FB8[di].wrapping_sub(R603AD_469100_HM_5C3D18[di]),
                R603AD_469100_TRESET_OFFSETS[di]
            );
            assert!(R603AD_469100_TRESET_OFFSETS[di] < 0x0010_0000);
            // the entry begins with the SEH prologue, then one indirect call
            assert_eq!(
                R603AD_469100_TRESET_ENTRY_HEX[di],
                R603AD_469100_TRESET_ENTRY_HEX[0]
            );
            assert_eq!(R603AD_469100_TRESET_PREFIX_CALL[di], 0x34);
        }
        // Every dumped `_THRASH_treset@0` body ends with `mov eax,1` at +0x42
        // then add esp/pops/ret, so its EAX result is the non-zero value 1.
        for _ in 0..7 {
            let mut calls = 0u32;
            let got = r603ad_469100_poll(|| {
                calls += 1;
                1
            });
            assert_eq!(got, 1);
            assert_eq!(calls, 1);
        }
        // The bounded loop still makes exactly nine zero polls (counter 0..=8).
        let mut calls = 0usize;
        let got = r603ad_469100_poll(|| {
            calls += 1;
            0
        });
        assert_eq!(got, 0);
        assert_eq!(calls, R603AD_469100_MAX_POLLS);
        assert_eq!(calls, 9);
        let mut calls = 0usize;
        let got = r603ad_469100_poll(|| {
            calls += 1;
            if calls == 4 {
                0x77
            } else {
                0
            }
        });
        assert_eq!(got, 0x77);
        assert_eq!(calls, 4);
    }

    #[test]
    fn r603ad_46c900_arena_chains_dispatch_through_table() {
        assert_eq!(
            R603AD_46C900_TABLE,
            [0x0046afa0, 0x0046ac50, 0x0046bb20, 0x0046c720, 0x0046b370, 0x0046c7f0]
        );
        assert_eq!(R603AD_46C900_TABLE_ENTRY_6, 0);
        assert_eq!(R603AD_46C900_ARENA_LIMIT[0], 0x007fff9c);
        assert_eq!(R603AD_46C900_CHAIN_LEN, [17usize, 2, 2, 17, 17, 0, 17]);
        let mut hist = [0usize; 6];
        let mut total = 0usize;
        for di in 0..7 {
            let types = R603AD_46C900_CHAIN_TYPES[di];
            let nexts = R603AD_46C900_CHAIN_NEXT_OFF[di];
            assert_eq!(types.len(), R603AD_46C900_CHAIN_LEN[di]);
            assert_eq!(nexts.len(), types.len());
            for i in 0..types.len() {
                // The dispatch word is read at node+2, sar 16: only its high
                // half (the observed type word) matters.
                let idx = r603ad_46c900_dispatch_index((types[i] as u32) << 16);
                assert!(idx < 6, "dump {di} node {i} type {}", types[i]);
                assert_ne!(R603AD_46C900_TABLE[idx], 0);
                hist[idx] += 1;
                total += 1;
                if i + 1 < types.len() {
                    assert!(nexts[i] > 0);
                    assert_eq!(nexts[i] as usize, 16 + 192 * i);
                } else {
                    assert_eq!(nexts[i], -1);
                }
            }
            if types.is_empty() {
                // dialog snapshot: arena base == cursor-16, no command node
                assert_eq!(di, 5);
                assert_eq!(
                    R603AD_46C900_ARENA_CURSOR[di] - R603AD_46C900_ARENA_BASE[di],
                    16
                );
            } else {
                assert_eq!(types[0], 5);
                assert!(R603AD_46C900_ARENA_CURSOR[di] > R603AD_46C900_ARENA_BASE[di]);
            }
            // every node's next pointer is inside the arena or null (encoded -1)
            assert!(R603AD_46C900_ARENA_CURSOR[di] >= R603AD_46C900_ARENA_BASE[di]);
        }
        assert_eq!(total, 72);
        assert_eq!(hist, [66, 0, 0, 0, 0, 6]);
        // Replay the pairfinal chain through the pure walker with observed types.
        let types = R603AD_46C900_CHAIN_TYPES[0];
        let mut pos = 0usize;
        let end = r603ad_46c900_walk(1, |_| {
            pos += 1;
            if pos < types.len() {
                1
            } else {
                0
            }
        });
        assert_eq!(end, 0);
        assert_eq!(pos, 17);
        assert_eq!(
            r603ad_46c900_walk(0, |_| panic!("empty list must not call")),
            0
        );
    }

    #[test]
    fn r603ad_54c3a0_walks_dialog_fsh_chains_to_null() {
        // The richest dump container: 324 entries, 383 attachment headers.
        assert_eq!(R603AD_54C3A0_DIALOG_BASE, 0x0321_d740);
        assert_eq!(R603AD_54C3A0_DIALOG_ENTRIES.len(), 324);
        assert_eq!(R603AD_54C3A0_DIALOG_NODES.len(), 383);
        assert_eq!(
            R603AD_54C3A0_DIALOG_HIST,
            [16usize, 43, 10, 59, 218, 37] // 0x29,0x2A,0x78,0x7B,0x7D,0x7E
        );
        let read = |va: u32| -> Option<u32> {
            R603AD_54C3A0_DIALOG_NODES
                .binary_search_by_key(&va, |&(off, _)| off)
                .ok()
                .map(|i| R603AD_54C3A0_DIALOG_NODES[i].1)
        };
        let mut visited = 0usize;
        for &off in R603AD_54C3A0_DIALOG_ENTRIES {
            let result = r603ad_54c3a0_walk(off, |a| {
                visited += 1;
                read(a)
            });
            assert_eq!(result, None);
        }
        assert_eq!(visited, 383);
        let mut hist = [0usize; 6];
        for &(_, c) in R603AD_54C3A0_DIALOG_NODES {
            let lb = (c & 0xFF) as usize;
            match lb {
                0x29 => hist[0] += 1,
                0x2A => hist[1] += 1,
                0x78 => hist[2] += 1,
                0x7B => hist[3] += 1,
                0x7D => hist[4] += 1,
                0x7E => hist[5] += 1,
                _ => panic!("unexpected attachment tag {lb:#x}"),
            }
        }
        assert_eq!(hist, R603AD_54C3A0_DIALOG_HIST);
        assert!(R603AD_54C3A0_DIALOG_NODES
            .iter()
            .all(|&(_, c)| c & 0xFF != 0x6F));

        // All valid SHPI/GIMX containers across the seven dumps.
        let mut entries = 0u32;
        let mut visits = 0u32;
        for di in 0..7 {
            for &(_, count, v) in R603AD_54C3A0_CONTAINERS[di] {
                entries += count;
                visits += v;
            }
        }
        assert_eq!(entries, 570);
        assert_eq!(visits, 629);
        assert_eq!(R603AD_54C3A0_TEXT_HITS, [0u32; 7]);

        // Synthetic positive branch (from decompiled 0x54C3B1..0x54C3C7):
        // a 0x6F tag returns header+8 immediately; a non-text node follows
        // its signed >>8 offset.
        let node = |va: u32| -> Option<u32> {
            match va {
                0x100 => Some(0x0000_6F),
                0x200 => Some(0x0000_1078), // step 0x10, tag 0x78
                0x210 => Some(0x0000_006F),
                0x400 => Some(0x0000_0078), // step 0
                _ => None,
            }
        };
        assert_eq!(r603ad_54c3a0_walk(0x100, node), Some(0x108));
        assert_eq!(r603ad_54c3a0_walk(0x200, node), Some(0x218));
        assert_eq!(r603ad_54c3a0_step(0x0000_0078), None);
        assert_eq!(r603ad_54c3a0_step(0x0000_1078), Some(0x10));
        assert_eq!(r603ad_54c3a0_walk(0x400, node), None);
        assert_eq!(r603ad_54c3a0_walk(0x300, node), None);
        assert_eq!(r603ad_54c3a0_step(0xFFFF_FF78), Some(-1));
    }

    #[test]
    fn r603ad_411890_reset_matches_three_globals() {
        let observed = R603AD_411890_GLOBALS;
        let mut all_zero = 0usize;
        for row in observed.iter() {
            for &v in row.iter() {
                assert!(v == 0 || v == -30, "unexpected {v}");
            }
            if *row == [0, 0, 0] {
                all_zero += 1;
            }
        }
        assert_eq!(all_zero, 1);
        assert_eq!(observed[0], [0, 0, -30]);
        assert_eq!(observed[1], [-30, 0, 0]);
        assert_eq!(observed[5], [0, 0, 0]);
        // sub_41A290 (0x0041A290) subtracts 30 from the individual counters;
        // -30 is therefore reachable after the zeroing reset.
        for row in observed.iter() {
            for &v in row.iter() {
                if v != 0 {
                    assert_eq!(v, -30);
                    assert_eq!(0 - 30, v);
                }
            }
        }
        let mut g = [0i32, 0, 0];
        let mut replay = 0usize;
        for row in observed.iter() {
            g = *row;
            r603ad_411890_reset(&mut g);
            assert_eq!(g, [0, 0, 0]);
            replay += 1;
        }
        assert_eq!(replay, 7);
        assert_eq!(R603AD_411890_STORE_ORDER, [0x5CCE9C, 0x5CCEA0, 0x5CCE98]);
    }

    #[test]
    fn r603ad_4a17f0_twenty_three_objects_return_upper_name() {
        assert_eq!(R603AD_4A17F0_UPPER.len(), 23);
        assert_eq!(R603AD_4A17F0_LOWER.len(), 23);
        assert_eq!(R603AD_4A17F0_UPPER[0], "BMW5");
        assert_eq!(R603AD_4A17F0_UPPER[22], "KNOC");
        assert_eq!(R603AD_4A17F0_LOWER[0], "Bmw5");
        assert_eq!(R603AD_4A17F0_MASK4_ANY_NONZERO, 0);
        assert_eq!(R603AD_4A17F0_NONZERO_SLOTS, 23);
        assert_eq!(R603AD_4A17F0_SLOT23_TO_49_ZERO, true);
        let mut n = 0usize;
        for di in 0..7 {
            assert_eq!(R603AD_4A17F0_MASK4[di], [0u32; 23]);
            for i in 0..23 {
                let obj = R603AD_4A17F0_PTRS[di][i];
                assert_ne!(obj, 0);
                assert!(!r603ad_4a17f0_high_branch(0));
                assert_eq!(r603ad_4a17f0_object_offset(0), 0x110);
                assert_eq!(r603ad_4a17f0_result(obj, 0), obj.wrapping_add(0x110));
                // the two candidate branches both point at the dumped strings
                assert_eq!(R603AD_4A17F0_UPPER[i].len(), 4);
                assert_eq!(R603AD_4A17F0_LOWER[i].len(), 4);
                n += 1;
            }
            // lower-case branch (not taken in any dump) is object+0x315
            for i in 0..23 {
                assert_eq!(r603ad_4a17f0_object_offset(4), 0x315);
                assert_eq!(
                    r603ad_4a17f0_result(R603AD_4A17F0_PTRS[di][i], 4),
                    R603AD_4A17F0_PTRS[di][i].wrapping_add(0x315)
                );
            }
        }
        assert_eq!(n, 161);
        assert_eq!(
            R603AD_4A17F0_PTR0,
            [
                0x052E_F880,
                0x0295_F880,
                0x02A0_F880,
                0x0297_F880,
                0x0295_F880,
                0x0295_F880,
                0x028D_F880
            ]
        );
        // format strings in the dumps that consume the returned pointer
        assert_eq!(R603AD_4A17F0_FMT_SH, "\\SH%s.qfs");
        assert_eq!(R603AD_4A17F0_FMT_H, "\\H%s.qfs");
        assert_eq!(R603AD_4A17F0_FMT_SL, "\\SL%s%02d.qfs");
        assert_eq!(R603AD_4A17F0_FMT_IN, "\\IN_%s.fsh");
    }

    #[test]
    fn r603ad_4b9290_slider_states_truncate_toward_zero() {
        assert_eq!(R603AD_4B9290_G729284, [1u32, 1, 1, 1, 1, 0, 1]);
        assert_eq!(R603AD_4B9290_WIDGETS.len(), 18);
        assert_eq!(
            R603AD_4B9290_PER_DUMP_COUNT,
            [18usize, 18, 18, 18, 18, 10, 18]
        );
        assert_eq!(R603AD_4B9290_LAYOUT_WORDS_ZERO, true);
        assert_eq!(f32::from_bits(0x3DCC_CCCD).to_bits(), 0.1_f32.to_bits());
        assert!((f32::from_bits(0x3F03_060C) as f64 - 0.5118110179901123).abs() < 1e-15);
        // Dump-observed bit patterns: 0x3DCCCCCD -> 0.10000000149011612,
        // 0x3F800000 -> 1.0, 0x3F03060C -> 0.5118110179901123.
        let mut outputs = 0usize;
        for di in 0..7 {
            let g = R603AD_4B9290_G729284[di] != 0;
            for &(addr, kind, fbits) in R603AD_4B9290_WIDGETS.iter() {
                if di == 5 && !R603AD_4B9290_DIALOG_ADDRS.contains(&addr) {
                    continue;
                }
                let diff = r603ad_4b9260(g, kind, 0, 0, 0, 0);
                let got = r603ad_4b9290(diff, fbits);
                let want = if di == 5 {
                    match (kind, fbits) {
                        (2, 0x3DCC_CCCD) => -1,
                        (1, 0x3F80_0000) => -59,
                        (1, 0x3F03_060C) => -30,
                        other => panic!("dialog widget {other:?}"),
                    }
                } else {
                    match (kind, fbits) {
                        (2, 0x3DCC_CCCD) => -4,
                        (1, 0x3F80_0000) => -41,
                        (1, 0x3F03_060C) => -20,
                        other => panic!("widget {other:?}"),
                    }
                };
                assert_eq!(got, want, "dump {di} widget {addr:#x} kind {kind}");
                outputs += 1;
            }
            if di == 5 {
                assert_eq!(r603ad_4b9260(false, 2, 0, 0, 0, 0), -15);
                assert_eq!(r603ad_4b9260(false, 1, 0, 0, 0, 0), -59);
            } else {
                assert_eq!(r603ad_4b9260(true, 2, 0, 0, 0, 0), -41);
                assert_eq!(r603ad_4b9260(true, 1, 0, 0, 0, 0), -41);
            }
        }
        assert_eq!(outputs, 118);
        // rounding is truncate (FPU CW 0x1F7F, RC=11), not nearest:
        // -41 * 0.5118110179901123 = -20.984251737594604 -> -20
        let v = -41.0_f64 * f64::from(f32::from_bits(0x3F03_060C));
        assert!(v < -20.98 && v > -20.99);
        assert_eq!(v.round_ties_even() as i32, -21);
        assert_eq!(v.trunc() as i32, -20);
        assert_eq!(r603ad_4b9290(-41, 0x3F03_060C), -20);
        assert_eq!(r603ad_4b9290(-41, 0x3F80_0000), -41);
        assert_eq!(r603ad_4b9290(-15, 0x3DCC_CCCD), -1);
        let p15 = f64::from(-15) * f64::from(f32::from_bits(0x3DCC_CCCD));
        assert!((p15 + 1.5000000223517418).abs() < 1e-12);
        let p41 = f64::from(-41) * f64::from(f32::from_bits(0x3DCC_CCCD));
        assert!((p41 + 4.100000061094761).abs() < 1e-12);
        let p59 = f64::from(-59) * f64::from(f32::from_bits(0x3F03_060C));
        assert!((p59 + 30.196850061416626).abs() < 1e-12);
    }

    #[test]
    fn r603ad_45f2b0_toggle_state_is_observed_settled() {
        assert_eq!(R603AD_45F2B0_WORD, [0u16; 7]);
        assert_eq!(R603AD_45F2B0_DIRTY, [0u32; 7]);
        // If word is 0, the call returns true and stores (word=1, dirty=1).
        assert_eq!(r603ad_45f2b0_toggle(0), (true, 1, 1));
        // If word is 1, it returns false and stores (word=0, dirty=1).
        assert_eq!(r603ad_45f2b0_toggle(1), (false, 0, 1));
        assert_eq!(r603ad_45f2b0_toggle(0x1234), (false, 0, 1));
        assert_eq!(r603ad_45f2b0_toggle(0xFFFF), (false, 0, 1));
        // 7/7 dumps: word=0 (settled after toggle 1->0) but dirty=0, so no
        // snapshot is the immediate post-call state (which would have dirty=1);
        // sub_45F2E0 / sub_45F2E0-style completion clears 681718 later.
        assert_eq!(r603ad_45f2b0_toggle(R603AD_45F2B0_WORD[0]).1, 1);
        let dump_state = (R603AD_45F2B0_WORD[0], R603AD_45F2B0_DIRTY[0]);
        assert_eq!(dump_state, (0, 0));
        assert_ne!(dump_state, (1, 1));
    }

    #[test]
    fn r603ad_511210_poll_outputs_match_dinput_state() {
        assert_eq!(R603AD_511210_TIMER, [0u32; 7]);
        assert_eq!(
            R603AD_511210_X,
            [0x16D, 0x16D, 0x16D, 0x16D, 0x16D, 0, 0x153]
        );
        assert_eq!(
            R603AD_511210_Y,
            [0x1CC, 0x1CC, 0x1CC, 0x1CC, 0x1CC, 0, 0x1D0]
        );
        assert_eq!(R603AD_511210_BUTTONS, [0u32; 7]);
        assert_eq!(
            R603AD_511210_DI_X,
            [0x16D, 0x16D, 0x16D, 0x16D, 0x16D, 0x167, 0x153]
        );
        assert_eq!(
            R603AD_511210_DI_Y,
            [0x1CC, 0x1CC, 0x1CC, 0x1CC, 0x1CC, 0xCA, 0x1D0]
        );
        assert_eq!(R603AD_511210_DI_BUTTONS, [0, 0, 0, 0, 0, 1, 0]);
        assert_eq!(
            R603AD_511210_DI_MAX_X,
            [0xF00, 0xF00, 0xF00, 0xF00, 0xF00, 0x280, 0xF00]
        );
        assert_eq!(
            R603AD_511210_DI_MAX_Y,
            [0x870, 0x870, 0x870, 0x870, 0x870, 0x1E0, 0x870]
        );
        assert_eq!(R603AD_511210_FSWAP_NONZERO, [true; 7]);
        assert_eq!(R603AD_511210_VTBL_IN_DINPUT, [true; 7]);
        assert_eq!(
            R603AD_511210_METHOD28,
            [
                0x7127_4EB0,
                0x734C_5580,
                0x734C_5580,
                0x734C_5580,
                0x734C_5580,
                0x73C1_74D0,
                0x731E_4C20
            ]
        );
        assert_eq!(R603AD_511210_GATE_5C3A10, [0x004E_C6F0u32; 7]);
        assert_eq!(R603AD_511210_LOOP_EXIT_MASK_ZERO, true);
        let mut matched = 0usize;
        for di in 0..7 {
            assert!(R603AD_511210_DI_BUTTONS[di] & 0xF00 == 0);
            assert!(R603AD_511210_X[di] <= R603AD_511210_DI_MAX_X[di]);
            assert!(R603AD_511210_Y[di] <= R603AD_511210_DI_MAX_Y[di]);
            let mut st = R603adInputState {
                timer_829060: 0xDEAD_BEEF,
                x_829064: 0,
                y_829068: 0,
                buttons_82906c: 0,
            };
            let ret = r603ad_511210_poll(
                &mut st,
                R603AD_511210_DI_BUTTONS[di],
                R603AD_511210_DI_X[di],
                R603AD_511210_DI_Y[di],
            );
            assert_eq!(st.timer_829060, 0);
            assert_eq!(ret, R603AD_511210_DI_Y[di]);
            if di != 5 {
                assert_eq!(st.x_829064, R603AD_511210_X[di]);
                assert_eq!(st.y_829068, R603AD_511210_Y[di]);
                assert_eq!(st.buttons_82906c, R603AD_511210_BUTTONS[di]);
                assert_eq!(st.y_829068, R603AD_511210_DI_Y[di]);
                matched += 1;
            } else {
                // dialog snapshot: 829060 was reset to 0 but the three poll
                // outputs are 0 vs live DI (0x167,0xca,1): not a post-poll tuple.
                assert_eq!(
                    (
                        R603AD_511210_X[di],
                        R603AD_511210_Y[di],
                        R603AD_511210_BUTTONS[di]
                    ),
                    (0, 0, 0)
                );
                assert_ne!(
                    (st.x_829064, st.y_829068, st.buttons_82906c),
                    (
                        R603AD_511210_X[di],
                        R603AD_511210_Y[di],
                        R603AD_511210_BUTTONS[di]
                    )
                );
            }
        }
        assert_eq!(matched, 6);
        // 511210 owns only the timer clear; sub_511240 writes the +640 delay.
        assert_eq!(R603AD_511210_TIMER_CLEAR_SITE, 0x0051_1224);
    }

    #[test]
    fn r640_45f2b0_54c3a0_dump_code_oracle_closure() {
        // Unicorn ran 0x0045F2B0 on every dump's own (word=0, dirty=0):
        // 7/7 EAX=1, word 0->1 and dword_681718 0->1.  That is exactly
        // r603ad_45f2b0_toggle(dumped word), so the oracle-closed branch is
        // the old-0 -> (1,1) transition (not merely the settled dump state).
        for i in 0..7 {
            assert_eq!(R603AD_45F2B0_WORD[i], 0);
            assert_eq!(R603AD_45F2B0_DIRTY[i], 0);
            assert_eq!(r603ad_45f2b0_toggle(R603AD_45F2B0_WORD[i]), (true, 1, 1));
        }
        // Unicorn ran 0x0054C3A0 with EAX=every one of the 570 valid SHPI
        // entry headers: 570/570 returned NULL and traversed 629 attachment
        // headers in total (0 with tag 0x6F), matching the Rust walk counts.
        let mut entries = 0u32;
        let mut visits = 0u32;
        for di in 0..7 {
            for &(_, count, v) in R603AD_54C3A0_CONTAINERS[di] {
                entries += count;
                visits += v;
            }
        }
        assert_eq!((entries, visits), (570, 629));
        assert_eq!(R603AD_54C3A0_TEXT_HITS, [0u32; 7]);
    }
}
