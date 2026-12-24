//! Round 625 Batch HT -- dump-numeric alignment of 26 functions (65-70 B).
//!
//! Evidence: every code pin and global value below was read through
//! `tools/research/dump_align_kit.py` (ranges-mapped sparse dumps; never raw VA
//! indexing). All 26 bodies are byte-identical in 7/7 dumps. The table-driven
//! tests restate the decompiled bodies with the dump-derived immediates,
//! offsets and observed globals; no visual metric is involved.

#![allow(dead_code)]

pub const R625HT_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R625HT_NAMES: [&str; 26] = [
    "sub_48E2B0",
    "sub_514230",
    "sub_518FA0",
    "sub_4F2EC0",
    "sub_549D80",
    "sub_5543F0",
    "sub_5839BC",
    "sub_467340",
    "sub_493F60",
    "StartAddress",
    "sub_56FE70",
    "sub_495880",
    "sub_49D550",
    "sub_52C3C0",
    "sub_53C440",
    "sub_559280",
    "sub_5861F0",
    "sub_5867B0",
    "sub_46F240",
    "sub_479950",
    "sub_48B270",
    "sub_4AB420",
    "sub_548770",
    "sub_55DFB0",
    "sub_566CE0",
    "sub_464180",
];

pub const R625HT_EAS: [u32; 26] = [
    0x0048_E2B0,
    0x0051_4230,
    0x0051_8FA0,
    0x004F_2EC0,
    0x0054_9D80,
    0x0055_43F0,
    0x0058_39BC,
    0x0046_7340,
    0x0049_3F60,
    0x0054_64F0,
    0x0056_FE70,
    0x0049_5880,
    0x0049_D550,
    0x0052_C3C0,
    0x0053_C440,
    0x0055_9280,
    0x0058_61F0,
    0x0058_67B0,
    0x0046_F240,
    0x0047_9950,
    0x0048_B270,
    0x004A_B420,
    0x0054_8770,
    0x0055_DFB0,
    0x0056_6CE0,
    0x0046_4180,
];

pub const R625HT_SIZES: [u16; 26] = [
    65, 65, 65, 66, 66, 66, 66, 67, 67, 67, 67, 68, 68, 68, 68, 68, 68, 68, 69, 69, 69, 69, 69, 69,
    69, 70,
];

pub const R625HT_CODE_SHA256: [&str; 26] = [
    "7c818212f407a437437c16044f419d4a785743dc28b929d8204f9e67144a9fbd",
    "325892c265854a615a04d17b8e11ddf4068f40d69765bb52182a54082cfee49e",
    "d14db95a0b80af4c2eb90fcac3b0c61cb2657ae1be2eb734961963cfd0612d92",
    "f6bef696fb80005febf0c25de5bdd7774aeddfa2e4cbce5356f0d5c2d308b2a8",
    "0282849802fcd74e1b7eeb1e97a2ca29c407b169a663f96c25438e6ee8c27cbf",
    "ed83d5eb35e18db1db070fb892a46eb2df022abfb5d2a1f116bc779ae2173c5d",
    "7509a290ae7ff3b8aee7106932a09f2687ccca25358ccc2a8a77186c5ef7ef18",
    "442f84e40d510a4657fe3beef4c95a868a97e63c4b4c0a678a4f597260e8127b",
    "a53929bc5060b157d0ddd80d03b6fa9785af60bf5c6b4c27ef3274efd6b8b5cc",
    "12c913d04d92fe55120cded7121db30e9e6913000c561c07f4b8bf2ffbc3ae48",
    "d79afe0e100db7c63c1627b79c335bd80edcf2f4c8ff0f9a8d63f23239c16b36",
    "a8cc822bde4ac9ffa79a17825534cea2b7d8f5102d706954dff345991ae56ff0",
    "bb14011a7a073934456e6aa39603261fdf071b8dea5ebdd6eee84566664d81c0",
    "7793b7d16d52dc9e1ec036894d2eb471e3ce8c5fe6b5538c95309cdfbb491bc3",
    "4f7db4ef47f234c812de77b2630ebf9b2f8cd7c474ffd79612f59fe157f0f928",
    "42cfba82132f8b2f5d7d44f4ae44b408f25335507a3bfd4fb117375f9c0e09ac",
    "85386f6e5f04d7f92689efee36a8bd4c554965ef36dc1d0675b9be3cbb049408",
    "e30aa201fe29802875f87c01ccdf539ab9e36d4fea7706087c03a96af3ae9836",
    "a21a5c2cfdbd8b2b8e4d05dce96a3d4955491913754b6fad36b13014cd1a3e12",
    "b752ff66ca050fc43803e28bf613f27969d98cf9974930f03992a33d6bd27e77",
    "65fdaa5b988e5e6d5a831469c457eca7bf63aef49cc7e930c762e22ef6cc631c",
    "3b7448fc200bdecf9400c315e2d919d35e6f23d61b7cbc5121124b7bdc587849",
    "370545882130db0c0bcc07b14338093adf6c937e4e9e746cbc76d2885789223d",
    "cd19d4b8f52a1de714d913ed2ba4c21bab946e4625d6e8cabb2052557b85d00a",
    "3ad81e9ca77cc9e0acb6ea2dc4a1427d50c60add16df0b7a5fc8218cd38a55bd",
    "c522ce45a7598afac70d761d60110f93ae5619cda834e3da578291d5537bb1bf",
];

pub const R625HT_CODE_FNV64: [u64; 26] = [
    0x525B_AD02_AD39_473E,
    0xEFE3_6359_5F3A_5D09,
    0x1A8E_E9EF_1271_BA50,
    0x1DEC_90D7_B0A4_CA64,
    0x4983_70A9_47B3_7FEC,
    0xA520_2A35_4CAB_42D5,
    0x498F_E0CA_50F2_F01E,
    0x0013_7511_DEBF_5E5A,
    0x511B_E73B_956B_4E55,
    0xF6FE_80A3_9C99_751E,
    0x94B8_C0A8_A18D_2F66,
    0x25FA_F15C_3AD1_7C11,
    0x89C7_B06E_6793_F345,
    0x0B32_FA51_9631_C425,
    0x0611_EA39_15B6_DEFB,
    0x1B6A_5321_F469_5278,
    0x5A87_A356_2A95_6375,
    0x373B_F289_6571_C5FE,
    0x04E2_686A_3CAC_1A6E,
    0xB989_0BD5_770E_4CB1,
    0xA0A1_E6D4_76D3_284E,
    0x226D_8599_8FA4_5C4B,
    0x9A33_E989_F122_7919,
    0x4E25_121A_58C4_D9BF,
    0xE93F_0AD0_C176_E455,
    0xC6DD_758A_D4F0_91B8,
];

// ---------------------------------------------------------------------------
// 0 sub_48E2B0: two helper calls, then store edx (0) into four globals.
// ---------------------------------------------------------------------------
pub const R625HT_48E2B0_GLOBALS: [u32; 4] = [0x0072_8CE0, 0x0072_8CD4, 0x0072_8CD8, 0x0072_8CDC];
pub const R625HT_48E2B0_GLOBAL_VALUES: [[u32; 4]; 7] = [[0; 4]; 7];
pub const R625HT_48E2B0_HELPERS: [u32; 2] = [0x0052_61D0, 0x0052_AD90];

// ---------------------------------------------------------------------------
// 1 sub_514230: probe(1) -> send(7,0,0); call 4E4E70/4FBAE0(&8526B0); return 3.
// ---------------------------------------------------------------------------
pub const R625HT_514230_GLOBAL: u32 = 0x0085_26B0;
pub const R625HT_514230_GLOBAL_DUMP: [u32; 7] = [0; 7];
pub const R625HT_514230_PROBE_ARG: u32 = 1;
pub const R625HT_514230_SEND_CODE: u32 = 7;
pub const R625HT_514230_HELPERS: [u32; 2] = [0x004E_4E70, 0x004F_BAE0];
pub const R625HT_514230_RETURN: u32 = 3;

// ---------------------------------------------------------------------------
// 2 sub_518FA0: clear one/two of three globals selected by a3 in {0,1,2}.
// ---------------------------------------------------------------------------
pub const R625HT_518FA0_G688: u32 = 0x0085_3688;
pub const R625HT_518FA0_G68C: u32 = 0x0085_368C;
pub const R625HT_518FA0_G690: u32 = 0x0085_3690;
/// Order: 0x853688, 0x85368C, 0x853690.
pub const R625HT_518FA0_GLOBAL_DUMP: [[u32; 3]; 7] = [[0; 3]; 7];

// ---------------------------------------------------------------------------
// 3 sub_4F2EC0: memcmp(a1, a2 + 11, 20) == 0.
// ---------------------------------------------------------------------------
pub const R625HT_4F2EC0_LEN: usize = 20;
pub const R625HT_4F2EC0_OFFSET: usize = 11;

// ---------------------------------------------------------------------------
// 4 sub_549D80: ring accounting via 0x9E6FC4[index], index = s8 byte at 0x9E7044+a1.
// ---------------------------------------------------------------------------
pub const R625HT_549D80_TABLE: u32 = 0x009E_6FC4;
pub const R625HT_549D80_INDEX_DWORD_BASE: u32 = 0x009E_7041;
pub const R625HT_549D80_INDEX_SHIFT: u32 = 24;
pub const R625HT_549D80_PENDING_OFF: usize = 0x14;
pub const R625HT_549D80_LIMIT_OFF: usize = 0x18;
pub const R625HT_549D80_REMAIN_OFF: usize = 0x1C;
pub const R625HT_549D80_NODE1_OFF: usize = 4;
/// Bytes at 0x9E7044 + a1 for a1 in 0..32; all zero in every dump.
pub const R625HT_549D80_INDEX_BYTES: [[u8; 32]; 7] = [[0; 32]; 7];
pub const R625HT_549D80_SLOT0: [u32; 7] = [
    0x0536_E760,
    0x029D_E760,
    0x02A8_E760,
    0x029F_E760,
    0x029D_E760,
    0x029D_E760,
    0x0295_E760,
];
pub const R625HT_549D80_V4: [u32; 7] = [
    0x0536_E7B0,
    0x029D_E7B0,
    0x02A8_E7B0,
    0x029F_E7B0,
    0x029D_E7B0,
    0x029D_E7B0,
    0x0295_E7B0,
];
pub const R625HT_549D80_V4_DELTA: u32 = 0x50;
pub const R625HT_549D80_NODE1: [u32; 7] = [0x100; 7];
pub const R625HT_549D80_NODE5: [u32; 7] = [
    199_312, 184_064, 184_528, 281_328, 281_760, 353_184, 208_016,
];
pub const R625HT_549D80_NODE6: [u32; 7] = [
    2_824_914, 3_394_103, 3_975_956, 3_654_714, 4_295_399, 3_724_876, 3_394_103,
];
pub const R625HT_549D80_NODE7: [u32; 7] = [
    177_008, 177_556, 177_092, 178_796, 178_364, 174_560, 175_668,
];

// ---------------------------------------------------------------------------
// 5 sub_5543F0: object 0x9E9510, lookup key 0x553C20 at +0x38, verify at +0x1C.
// ---------------------------------------------------------------------------
pub const R625HT_5543F0_OBJECT_GLOBAL: u32 = 0x009E_9510;
pub const R625HT_5543F0_OBJECT_PTRS: [u32; 7] = [
    0x052E_E0B0,
    0x0295_E0B0,
    0x02A0_E0B0,
    0x0297_E0B0,
    0x0295_E0B0,
    0x0295_E0B0,
    0x028D_E0B0,
];
pub const R625HT_5543F0_LOOKUP_OFF: u32 = 0x38;
pub const R625HT_5543F0_VERIFY_OFF: u32 = 0x1C;
pub const R625HT_5543F0_LOOKUP_KEY: u32 = 0x0055_3C20;
pub const R625HT_5543F0_NODE18_OFF: u32 = 0x18;
pub const R625HT_5543F0_NODE20_OFF: u32 = 0x20;
pub const R625HT_5543F0_NODE38_18: [u32; 7] = [
    0x00B4_0EC0,
    0x001F_0EC0,
    0x001F_0EC0,
    0x028F_0EC0,
    0x001F_0EC0,
    0x00A8_0EC0,
    0x001F_0EC0,
];
pub const R625HT_5543F0_NODE1C_18: [u32; 7] = [
    0x00B4_0EE0,
    0x001F_0EE0,
    0x001F_0EE0,
    0x028F_0EE0,
    0x001F_0EE0,
    0x00A8_0EE0,
    0x001F_0EE0,
];
pub const R625HT_5543F0_NODE20: [u32; 7] = [2; 7];

// ---------------------------------------------------------------------------
// 6 sub_5839BC: initialize a 0x90-byte node; callback 0x583800, return 0x90.
// ---------------------------------------------------------------------------
pub const R625HT_5839BC_CONST_WRITES: [(usize, u32); 5] =
    [(0x14, 1), (0x1C, 0), (0x20, 0), (0x04, 0), (0x08, 0)];
pub const R625HT_5839BC_A1_OFF: usize = 0x18;
pub const R625HT_5839BC_CALLBACK: u32 = 0x0058_3800;
pub const R625HT_5839BC_RETURN: u32 = 0x90;

// ---------------------------------------------------------------------------
// 7 sub_467340: guard 0x686268 == 0 and a1 in {13, 27}; call 484B80 + [826074].
// ---------------------------------------------------------------------------
pub const R625HT_467340_GUARD: u32 = 0x0068_6268;
pub const R625HT_467340_GUARD_DUMP: [u32; 7] = [0; 7];
pub const R625HT_467340_FN_PTR: u32 = 0x0082_6074;
pub const R625HT_467340_FN_PTR_DUMP: [u32; 7] = [0; 7];
pub const R625HT_467340_LOW: u32 = 13;
pub const R625HT_467340_HIGH: u32 = 27;
pub const R625HT_467340_HELPER: u32 = 0x0048_4B80;

// ---------------------------------------------------------------------------
// 8 sub_493F60: word[+0x58]==1 && byte[+8]&1 -> keep; else call pair on [+0x78].
// ---------------------------------------------------------------------------
pub const R625HT_493F60_WORD_OFF: u32 = 0x58;
pub const R625HT_493F60_BYTE_OFF: u32 = 8;
pub const R625HT_493F60_DWORD_OFF: u32 = 0x78;
pub const R625HT_493F60_CALLS: [u32; 2] = [0x0048_F150, 0x0049_1DC0];
pub const R625HT_493F60_READ_729284: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];

// ---------------------------------------------------------------------------
// 9 StartAddress (0x5464F0): thread bootstrap, CloseHandle(handle), return 0.
// ---------------------------------------------------------------------------
pub const R625HT_5464F0_HANDLE_OFF: usize = 0;
pub const R625HT_5464F0_V3_OFF: usize = 8;
pub const R625HT_5464F0_V4_OFF: usize = 12;
pub const R625HT_5464F0_V4_ARG_OFF: usize = 16;
pub const R625HT_5464F0_CLOSE_HANDLE_IAT: u32 = 0x0058_F4BC;

// ---------------------------------------------------------------------------
// 10 sub_56FE70: WSAStartup(0x101, buf); return u16@buf+0x188 or 0x2000.
// ---------------------------------------------------------------------------
pub const R625HT_56FE70_WSA_VERSION: u32 = 0x101;
pub const R625HT_56FE70_WSA_BYTES: usize = 0x190;
pub const R625HT_56FE70_MAX_UDP_OFF: usize = 0x188;
pub const R625HT_56FE70_DEFAULT: u32 = 0x2000;

// ---------------------------------------------------------------------------
// 11 sub_495880: 0x7C4BF4 in {1,2} -> 486910(1|0, this); return 2.
// ---------------------------------------------------------------------------
pub const R625HT_495880_GLOBAL: u32 = 0x007C_4BF4;
pub const R625HT_495880_GLOBAL_DUMP: [u32; 7] = [0; 7];
pub const R625HT_495880_HELPER: u32 = 0x0048_6910;
pub const R625HT_495880_RETURN: u32 = 2;

// ---------------------------------------------------------------------------
// 12 sub_49D550: zero 0x72B584/0x72B580; if 0x72B448 != 0 call 545B30, store 0.
// ---------------------------------------------------------------------------
pub const R625HT_49D550_G584: u32 = 0x0072_B584;
pub const R625HT_49D550_G580: u32 = 0x0072_B580;
pub const R625HT_49D550_G448: u32 = 0x0072_B448;
/// Order: 0x72B584, 0x72B580, 0x72B448.
pub const R625HT_49D550_DUMP: [[u32; 3]; 7] = [[0; 3]; 7];
pub const R625HT_49D550_HELPER: u32 = 0x0054_5B30;

// ---------------------------------------------------------------------------
// 13 sub_52C3C0: count consecutive successful 4A5A30(0,i,0,0,32,2) probes.
// ---------------------------------------------------------------------------
pub const R625HT_52C3C0_COUNT: u32 = 0x0074_1404;
pub const R625HT_52C3C0_COUNT_DUMP: [u32; 7] = [0; 7];
pub const R625HT_52C3C0_PROBE: u32 = 0x004A_5A30;
pub const R625HT_52C3C0_STACK: [u32; 2] = [0x20, 2];

// ---------------------------------------------------------------------------
// 14 sub_53C440: if a1[0] != 0 store a1[1] to 0x85356C, send(30,..,a2,53C600).
// ---------------------------------------------------------------------------
pub const R625HT_53C440_GLOBAL: u32 = 0x0085_356C;
pub const R625HT_53C440_GLOBAL_DUMP: [u32; 7] = [0; 7];
pub const R625HT_53C440_SEND: u32 = 0x0051_7360;
pub const R625HT_53C440_CODE: u32 = 30;
pub const R625HT_53C440_CALLBACK: u32 = 0x0053_C600;

// ---------------------------------------------------------------------------
// 15 sub_559280: release at +0x10 via vt[+0x20], clear +0xA4/+0x10, vt[+0x18].
// ---------------------------------------------------------------------------
pub const R625HT_559280_F10_OFF: u32 = 0x10;
pub const R625HT_559280_FA8_OFF: u32 = 0xA8;
pub const R625HT_559280_FA4_OFF: u32 = 0xA4;
pub const R625HT_559280_VT_OFF: u32 = 0xC;
pub const R625HT_559280_VT20_OFF: u32 = 0x20;
pub const R625HT_559280_VT18_OFF: u32 = 0x18;
pub const R625HT_559280_HELPER: u32 = 0x0055_71D0;

// ---------------------------------------------------------------------------
// 16/17 sub_5861F0 / sub_5867B0: initialize a2[849..852], return 0xD54.
// ---------------------------------------------------------------------------
pub const R625HT_5861F0_WRITES: [(usize, u32); 4] = [(849, 1), (850, 0), (851, 0), (852, 0)];
pub const R625HT_5861F0_CALLBACK: u32 = 0x0058_6060;
pub const R625HT_5867B0_CALLBACK: u32 = 0x0058_65F0;
pub const R625HT_586X_BYTE_OFFS: [usize; 4] = [0xD44, 0xD48, 0xD4C, 0xD50];
pub const R625HT_586X_RETURN: u32 = 0xD54;

// ---------------------------------------------------------------------------
// 18 sub_46F240: optional 6-arg hook 0x689528, SetCursor(0), ShowCursor(0).
// ---------------------------------------------------------------------------
pub const R625HT_46F240_HOOK: u32 = 0x0068_9528;
pub const R625HT_46F240_HOOK_DUMP: [u32; 7] = [0; 7];
pub const R625HT_46F240_ARGC: usize = 6;
pub const R625HT_46F240_SETCURSOR_IAT: u32 = 0x0058_F7E8;
pub const R625HT_46F240_SHOWCURSOR_IAT: u32 = 0x0058_F7FC;

// ---------------------------------------------------------------------------
// 19 sub_479950: lookup(this, "done"); toggle bit0 of result+8 from 477590().
// ---------------------------------------------------------------------------
pub const R625HT_479950_DONE: u32 = 0x0059_4792;
pub const R625HT_479950_DONE_BYTES: [u8; 4] = *b"done";
pub const R625HT_479950_BYTE_OFF: u32 = 8;
pub const R625HT_479950_LOOKUP: u32 = 0x0047_EE80;
pub const R625HT_479950_QUERY: u32 = 0x0047_7590;

// ---------------------------------------------------------------------------
// 20 sub_48B270: toggle 0x728B04 (1 iff zero), call 4895E0([0x5B7B2C], flag).
// ---------------------------------------------------------------------------
pub const R625HT_48B270_FLAG: u32 = 0x0072_8B04;
pub const R625HT_48B270_FLAG_DUMP: [u32; 7] = [0; 7];
pub const R625HT_48B270_SAVED: u32 = 0x005B_7B2C;
pub const R625HT_48B270_SAVED_DUMP: [u32; 7] = [0; 7];
pub const R625HT_48B270_HELPER: u32 = 0x0048_95E0;

// ---------------------------------------------------------------------------
// 21 sub_4AB420: word copies +0xC->+0x28, +0xE->+0x26; +0x2C/+0x2A = 50.
// ---------------------------------------------------------------------------
pub const R625HT_4AB420_COPIES: [(usize, usize); 2] = [(0x28, 0x0C), (0x26, 0x0E)];
pub const R625HT_4AB420_CONST: [(usize, u16); 2] = [(0x2C, 50), (0x2A, 50)];

// ---------------------------------------------------------------------------
// 22 sub_548770: 0x9E6D30 = 5469B0(); while 0x9E6D0C { call; 546A20(slot) };
//                 return 546AB0(slot), then slot = 0.
// ---------------------------------------------------------------------------
pub const R625HT_548770_SLOT: u32 = 0x009E_6D30;
pub const R625HT_548770_SLOT_DUMP: [u32; 7] = [3496, 3340, 3340, 3340, 3340, 3296, 3376];
pub const R625HT_548770_HOOK: u32 = 0x009E_6D0C;
pub const R625HT_548770_HOOK_DUMP: [u32; 7] = [0x0054_90F0; 7];
pub const R625HT_548770_ACQUIRE: u32 = 0x0054_69B0;
pub const R625HT_548770_APPEND: u32 = 0x0054_6A20;
pub const R625HT_548770_RELEASE: u32 = 0x0054_6AB0;

// ---------------------------------------------------------------------------
// 23 sub_55DFB0: allocate(a3,a5), build tag-3 node, fill +0x18/+0x24/+0x28/+0x2C.
// ---------------------------------------------------------------------------
pub const R625HT_55DFB0_ALLOC: u32 = 0x0056_7C40;
pub const R625HT_55DFB0_MAKE: u32 = 0x0055_CFE0;
pub const R625HT_55DFB0_FINISH: u32 = 0x0055_D0D0;
pub const R625HT_55DFB0_MAKE_TAG: u32 = 3;
pub const R625HT_55DFB0_FIELD_OFFSETS: [usize; 4] = [0x18, 0x24, 0x28, 0x2C];

// ---------------------------------------------------------------------------
// 24 sub_566CE0: SetLastError(0); GetDiskFreeSpaceA; free*sectors*bytes or 0.
// ---------------------------------------------------------------------------
pub const R625HT_566CE0_SETLASTERROR_IAT: u32 = 0x0058_F640;
pub const R625HT_566CE0_GETDISK_IAT: u32 = 0x0058_F54C;
pub const R625HT_566CE0_LOCAL_WORDS: usize = 4;

// ---------------------------------------------------------------------------
// 25 sub_464180: a2 == 9 && dword[+0x5C] != 0 -> [+0x114]=0, 442290, 5413D0.
// ---------------------------------------------------------------------------
pub const R625HT_464180_COND: u32 = 9;
pub const R625HT_464180_FIELD5C: u32 = 0x5C;
pub const R625HT_464180_FIELD114: u32 = 0x114;
pub const R625HT_464180_HELPERS: [u32; 2] = [0x0044_2290, 0x0054_13D0];

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_pin(i: usize) {
        assert_eq!(R625HT_CODE_SHA256[i].len(), 64);
        assert_ne!(R625HT_CODE_FNV64[i], 0);
        assert_eq!(R625HT_NAMES[i].is_empty(), false);
        assert!(R625HT_EAS[i] >= 0x0040_0000);
        assert!(R625HT_EAS[i] < 0x0060_0000);
        assert!((65..=70).contains(&R625HT_SIZES[i]));
    }

    #[test]
    fn r625ht_pin_table_is_complete() {
        let mut total = 0u32;
        for i in 0..26 {
            assert_pin(i);
            total += R625HT_SIZES[i] as u32;
        }
        assert_eq!(total, 65 * 3 + 66 * 4 + 67 * 4 + 68 * 7 + 69 * 7 + 70);
        assert_eq!(R625HT_NAMES[9], "StartAddress");
        assert_eq!(R625HT_EAS[9], 0x0054_64F0);
        assert_eq!(R625HT_DUMPS.len(), 7);
        for i in 0..26 {
            assert_eq!(R625HT_NAMES[i].len() >= 4, true);
        }
    }

    #[test]
    fn r625ht_48e2b0_two_helpers_then_zero_four_globals() {
        assert_pin(0);
        assert_eq!(R625HT_EAS[0], 0x0048_E2B0);
        assert_eq!(R625HT_SIZES[0], 65);
        assert_eq!(R625HT_48E2B0_HELPERS, [0x0052_61D0, 0x0052_AD90]);
        assert_eq!(R625HT_48E2B0_GLOBAL_VALUES, [[0u32; 4]; 7]);
        assert_eq!(R625HT_48E2B0_GLOBALS[0], 0x0072_8CE0);
        assert_eq!(R625HT_48E2B0_GLOBALS[3], 0x0072_8CDC);

        fn model(globals: &mut [u32; 4], log: &mut Vec<&'static str>) -> i32 {
            log.push("sub_5261D0");
            log.push("sub_52AD90");
            // xor edx,edx; sub_52AD90 push/pop edx preserves it.
            let edx = 0u32;
            for g in globals.iter_mut() {
                *g = edx;
            }
            0
        }
        let mut g = [0x1111_1111, 0x2222_2222, 0x3333_3333, 0x4444_4444];
        let mut log = Vec::new();
        assert_eq!(model(&mut g, &mut log), 0);
        assert_eq!(g, [0u32; 4]);
        assert_eq!(log, vec!["sub_5261D0", "sub_52AD90"]);
    }

    #[test]
    fn r625ht_514230_probe_then_send_and_return_three() {
        assert_pin(1);
        assert_eq!(R625HT_EAS[1], 0x0051_4230);
        assert_eq!(R625HT_SIZES[1], 65);
        assert_eq!(R625HT_514230_GLOBAL, 0x0085_26B0);
        assert_eq!(R625HT_514230_GLOBAL_DUMP, [0u32; 7]);
        assert_eq!(R625HT_514230_PROBE_ARG, 1);
        assert_eq!(R625HT_514230_SEND_CODE, 7);
        assert_eq!(R625HT_514230_HELPERS, [0x004E_4E70, 0x004F_BAE0]);
        assert_eq!(R625HT_514230_RETURN, 3);

        fn model(probe: bool, log: &mut Vec<&'static str>) -> u32 {
            if probe {
                log.push("517360(7,0,0)");
            }
            log.push("4E4E70(0x8526B0)");
            log.push("4FBAE0(0x8526B0)");
            R625HT_514230_RETURN
        }
        let mut log = Vec::new();
        assert_eq!(model(true, &mut log), 3);
        assert_eq!(
            log,
            vec!["517360(7,0,0)", "4E4E70(0x8526B0)", "4FBAE0(0x8526B0)"]
        );
        let mut log = Vec::new();
        assert_eq!(model(false, &mut log), 3);
        assert_eq!(log, vec!["4E4E70(0x8526B0)", "4FBAE0(0x8526B0)"]);
    }

    #[test]
    fn r625ht_518fa0_clears_selected_global_for_a3_0_1_2() {
        assert_pin(2);
        assert_eq!(R625HT_EAS[2], 0x0051_8FA0);
        assert_eq!(R625HT_SIZES[2], 65);
        assert_eq!(R625HT_518FA0_GLOBAL_DUMP, [[0u32; 3]; 7]);
        assert_eq!(R625HT_518FA0_G688, 0x0085_3688);
        assert_eq!(R625HT_518FA0_G68C, 0x0085_368C);
        assert_eq!(R625HT_518FA0_G690, 0x0085_3690);

        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        struct S {
            g688: u32,
            g68c: u32,
            g690: u32,
        }
        fn model(mut s: S, a3: u32) -> (S, u32) {
            if a3 == 0 {
                s.g690 = 0;
            } else if a3 == 1 {
                s.g690 = 0;
                s.g68c = 0;
            } else if a3 == 2 {
                s.g688 = 0;
            }
            (s, a3)
        }
        let base = S {
            g688: 7,
            g68c: 7,
            g690: 7,
        };
        let cases = [
            (
                0u32,
                S {
                    g688: 7,
                    g68c: 7,
                    g690: 0,
                },
            ),
            (
                1,
                S {
                    g688: 7,
                    g68c: 0,
                    g690: 0,
                },
            ),
            (
                2,
                S {
                    g688: 0,
                    g68c: 7,
                    g690: 7,
                },
            ),
            (3, base),
            (0xFFFF_FFFF, base),
        ];
        for (a3, want) in cases {
            let (got, ret) = model(base, a3);
            assert_eq!(got, want, "a3={a3}");
            assert_eq!(ret, a3);
        }
    }

    #[test]
    fn r625ht_4f2ec0_memcmp_twenty_bytes_at_offset_eleven() {
        assert_pin(3);
        assert_eq!(R625HT_EAS[3], 0x004F_2EC0);
        assert_eq!(R625HT_SIZES[3], 66);
        assert_eq!(R625HT_4F2EC0_LEN, 20);
        assert_eq!(R625HT_4F2EC0_OFFSET, 11);

        fn model(a1: &[u8; 20], a2: &[u8]) -> bool {
            let mut i = 0;
            while i < 20 {
                if a1[i] != a2[11 + i] {
                    return false;
                }
                i += 1;
            }
            true
        }
        let a1: [u8; 20] = core::array::from_fn(|i| (i as u8).wrapping_mul(7).wrapping_add(3));
        let mut a2 = [0xAAu8; 40];
        a2[11..31].copy_from_slice(&a1);
        assert!(model(&a1, &a2));
        a2[11] ^= 1;
        assert!(!model(&a1, &a2));
        a2[11] ^= 1;
        a2[30] ^= 1;
        assert!(!model(&a1, &a2));
        a2[30] ^= 1;
        a2[31] ^= 1;
        assert!(model(&a1, &a2));
        a2[10] ^= 1;
        assert!(model(&a1, &a2));
    }

    #[test]
    fn r625ht_549d80_ring_accounting_and_carry_loop() {
        assert_pin(4);
        assert_eq!(R625HT_EAS[4], 0x0054_9D80);
        assert_eq!(R625HT_SIZES[4], 66);
        assert_eq!(R625HT_549D80_TABLE, 0x009E_6FC4);
        assert_eq!(R625HT_549D80_INDEX_DWORD_BASE, 0x009E_7041);
        assert_eq!(R625HT_549D80_INDEX_SHIFT, 24);
        assert_eq!(R625HT_549D80_INDEX_BYTES, [[0u8; 32]; 7]);
        assert_eq!(R625HT_549D80_V4_DELTA, 0x50);
        for i in 0..7 {
            assert_eq!(
                R625HT_549D80_SLOT0[i] + R625HT_549D80_V4_DELTA,
                R625HT_549D80_V4[i]
            );
        }
        assert_eq!(R625HT_549D80_NODE1, [0x100; 7]);
        assert_eq!(R625HT_549D80_NODE5[0], 199_312);
        assert_eq!(R625HT_549D80_NODE6[0], 2_824_914);
        assert_eq!(R625HT_549D80_NODE7[0], 177_008);

        fn model(
            mut amount: u32,
            head: &mut usize,
            nodes: &mut [[u32; 8]],
            mut on_full: impl FnMut(u32, &mut usize),
        ) {
            let mut carry = 0u32;
            loop {
                let n = &mut nodes[*head];
                if amount > n[7] {
                    carry = amount - n[7];
                    amount = n[7];
                }
                n[5] = n[5].wrapping_add(amount);
                n[7] = n[7].wrapping_sub(amount);
                if n[5] >= n[6] {
                    let arg = n[1];
                    on_full(arg, head);
                }
                if carry == 0 {
                    break;
                }
                amount = carry;
                carry = 0;
            }
        }

        // Observed pairfinal node: amount fits in the remaining window.
        let mut nodes = [[0u32; 8]];
        nodes[0][1] = R625HT_549D80_NODE1[0];
        nodes[0][5] = R625HT_549D80_NODE5[0];
        nodes[0][6] = R625HT_549D80_NODE6[0];
        nodes[0][7] = R625HT_549D80_NODE7[0];
        let mut head = 0usize;
        let mut calls = Vec::new();
        model(1000, &mut head, &mut nodes, |arg, h| calls.push((arg, *h)));
        assert_eq!(nodes[0][5], 200_312);
        assert_eq!(nodes[0][7], 176_008);
        assert!(calls.is_empty());

        // Carry spills into the next node after the full callback switches head.
        let mut nodes = [[0u32; 8], [0u32; 8]];
        nodes[0][1] = 0xAA;
        nodes[0][5] = 90;
        nodes[0][6] = 100;
        nodes[0][7] = 60;
        nodes[1][1] = 0xBB;
        nodes[1][5] = 0;
        nodes[1][6] = 1000;
        nodes[1][7] = 500;
        let mut head = 0usize;
        let mut calls = Vec::new();
        model(120, &mut head, &mut nodes, |arg, h| {
            calls.push((arg, *h));
            *h = 1;
        });
        assert_eq!(calls, vec![(0xAA, 0)]);
        assert_eq!(nodes[0][5], 150);
        assert_eq!(nodes[0][7], 0);
        assert_eq!(nodes[1][5], 60);
        assert_eq!(nodes[1][7], 440);
        assert_eq!(head, 1);

        // Exactly reaching the limit triggers the callback with zero carry.
        let mut nodes = [[0u32; 8]];
        nodes[0][1] = 0xCC;
        nodes[0][5] = 60;
        nodes[0][6] = 100;
        nodes[0][7] = 50;
        let mut head = 0usize;
        let mut calls = Vec::new();
        model(50, &mut head, &mut nodes, |arg, h| calls.push((arg, *h)));
        assert_eq!(calls, vec![(0xCC, 0)]);
        assert_eq!(nodes[0][5], 110);
        assert_eq!(nodes[0][7], 0);

        // Zero amount still checks the limit once.
        let mut nodes = [[0u32; 8]];
        nodes[0][1] = 0xDD;
        nodes[0][5] = 100;
        nodes[0][6] = 100;
        nodes[0][7] = 50;
        let mut head = 0usize;
        let mut calls = Vec::new();
        model(0, &mut head, &mut nodes, |arg, h| calls.push((arg, *h)));
        assert_eq!(calls, vec![(0xDD, 0)]);
        assert_eq!(nodes[0][5], 100);
        assert_eq!(nodes[0][7], 50);
    }

    #[test]
    fn r625ht_5543f0_lookup_key_and_node_guard() {
        assert_pin(5);
        assert_eq!(R625HT_EAS[5], 0x0055_43F0);
        assert_eq!(R625HT_SIZES[5], 66);
        assert_eq!(R625HT_5543F0_OBJECT_GLOBAL, 0x009E_9510);
        assert_eq!(R625HT_5543F0_LOOKUP_OFF, 0x38);
        assert_eq!(R625HT_5543F0_VERIFY_OFF, 0x1C);
        assert_eq!(R625HT_5543F0_LOOKUP_KEY, 0x0055_3C20);
        assert_eq!(R625HT_5543F0_NODE20, [2u32; 7]);
        assert_eq!(R625HT_5543F0_NODE38_18[0], 0x00B4_0EC0);
        assert_eq!(R625HT_5543F0_NODE1C_18[0], 0x00B4_0EE0);
        assert_eq!(R625HT_5543F0_OBJECT_PTRS[0], 0x052E_E0B0);

        fn model(found: Option<u32>, node18: u32, node20: u32, log: &mut Vec<(u32, u32)>) -> u32 {
            match found {
                None => 0,
                Some(node) => {
                    log.push((0x0056_DF30, node));
                    if node20 != 0 {
                        node18
                    } else {
                        0
                    }
                }
            }
        }
        let mut log = Vec::new();
        assert_eq!(model(None, 0x1234, 2, &mut log), 0);
        assert!(log.is_empty());
        assert_eq!(model(Some(0xDEAD), 0x1234, 2, &mut log), 0x1234);
        assert_eq!(log, vec![(0x0056_DF30, 0xDEAD)]);
        log.clear();
        assert_eq!(model(Some(0xBEEF), 0x1234, 0, &mut log), 0);
        assert_eq!(log, vec![(0x0056_DF30, 0xBEEF)]);
    }

    #[test]
    fn r625ht_5839bc_initializes_node_and_returns_0x90() {
        assert_pin(6);
        assert_eq!(R625HT_EAS[6], 0x0058_39BC);
        assert_eq!(R625HT_SIZES[6], 66);
        assert_eq!(R625HT_5839BC_A1_OFF, 0x18);
        assert_eq!(R625HT_5839BC_CALLBACK, 0x0058_3800);
        assert_eq!(R625HT_5839BC_RETURN, 0x90);

        fn model(a1: u32, a2: &mut [u32; 9], a5: &mut u32, a6: &mut u32) -> u32 {
            for (off, val) in R625HT_5839BC_CONST_WRITES {
                a2[off / 4] = val;
            }
            a2[R625HT_5839BC_A1_OFF / 4] = a1;
            *a5 = R625HT_5839BC_CALLBACK;
            *a6 = 0;
            R625HT_5839BC_RETURN
        }
        let mut a2 = [0xEEu32; 9];
        let (mut a5, mut a6) = (0xEE, 0xEE);
        assert_eq!(model(0x1122_3344, &mut a2, &mut a5, &mut a6), 0x90);
        assert_eq!(a2, [0xEE, 0, 0, 0xEE, 0xEE, 1, 0x1122_3344, 0, 0]);
        assert_eq!(a5, 0x0058_3800);
        assert_eq!(a6, 0);
    }

    #[test]
    fn r625ht_467340_guard_and_a1_domain() {
        assert_pin(7);
        assert_eq!(R625HT_EAS[7], 0x0046_7340);
        assert_eq!(R625HT_SIZES[7], 67);
        assert_eq!(R625HT_467340_GUARD_DUMP, [0u32; 7]);
        assert_eq!(R625HT_467340_FN_PTR_DUMP, [0u32; 7]);
        assert_eq!(R625HT_467340_LOW, 13);
        assert_eq!(R625HT_467340_HIGH, 27);
        assert_eq!(R625HT_467340_HELPER, 0x0048_4B80);

        fn model(a1: u32, guard: u32, log: &mut Vec<&'static str>) -> u32 {
            if guard != 0
                || a1 < R625HT_467340_LOW
                || (a1 > R625HT_467340_LOW && a1 != R625HT_467340_HIGH)
            {
                return 0;
            }
            log.push("484B80");
            log.push("call [0x826074](0)");
            0
        }
        let cases = [
            (0u32, 0usize),
            (12, 0),
            (13, 2),
            (14, 0),
            (26, 0),
            (27, 2),
            (28, 0),
        ];
        for (a1, want) in cases {
            let mut log = Vec::new();
            assert_eq!(model(a1, 0, &mut log), 0);
            assert_eq!(log.len(), want, "a1={a1}");
        }
        let mut log = Vec::new();
        assert_eq!(model(13, 1, &mut log), 0);
        assert!(log.is_empty());
    }

    #[test]
    fn r625ht_493f60_keep_path_vs_cleanup_pair() {
        assert_pin(8);
        assert_eq!(R625HT_EAS[8], 0x0049_3F60);
        assert_eq!(R625HT_SIZES[8], 67);
        assert_eq!(R625HT_493F60_WORD_OFF, 0x58);
        assert_eq!(R625HT_493F60_BYTE_OFF, 8);
        assert_eq!(R625HT_493F60_DWORD_OFF, 0x78);
        assert_eq!(R625HT_493F60_CALLS, [0x0048_F150, 0x0049_1DC0]);
        assert_eq!(R625HT_493F60_READ_729284, [1, 1, 1, 1, 1, 0, 1]);

        #[derive(Clone, Copy)]
        struct O {
            w58: u16,
            b8: u8,
            d78: u32,
        }
        fn model(o: O, log: &mut Vec<(u32, u32)>) {
            if o.w58 != 1 || (o.b8 & 1) == 0 {
                log.push((0x0048_F150, o.d78));
                log.push((0x0049_1DC0, o.d78));
            }
        }
        let keep = O {
            w58: 1,
            b8: 1,
            d78: 0x1234_5678,
        };
        let mut log = Vec::new();
        model(keep, &mut log);
        assert!(log.is_empty());
        let mut log = Vec::new();
        model(O { b8: 3, ..keep }, &mut log);
        assert!(log.is_empty());
        let mut log = Vec::new();
        model(O { b8: 0x02, ..keep }, &mut log);
        assert_eq!(
            log,
            vec![(0x0048_F150, 0x1234_5678), (0x0049_1DC0, 0x1234_5678)]
        );
        for o in [
            O {
                w58: 2,
                b8: 1,
                d78: 0x1234_5678,
            },
            O {
                w58: 0,
                b8: 1,
                d78: 0x1234_5678,
            },
            O {
                w58: 1,
                b8: 0,
                d78: 0x1234_5678,
            },
        ] {
            let mut log = Vec::new();
            model(o, &mut log);
            assert_eq!(log.len(), 2);
        }
    }

    #[test]
    fn r625ht_5464f0_startaddress_calls_v3_or_v4_then_closes() {
        assert_pin(9);
        assert_eq!(R625HT_EAS[9], 0x0054_64F0);
        assert_eq!(R625HT_SIZES[9], 67);
        assert_eq!(R625HT_NAMES[9], "StartAddress");
        assert_eq!(R625HT_5464F0_HANDLE_OFF, 0);
        assert_eq!(R625HT_5464F0_V3_OFF, 8);
        assert_eq!(R625HT_5464F0_V4_OFF, 12);
        assert_eq!(R625HT_5464F0_V4_ARG_OFF, 16);
        assert_eq!(R625HT_5464F0_CLOSE_HANDLE_IAT, 0x0058_F4BC);

        fn model(p: &mut [u32; 5], log: &mut Vec<String>) -> u32 {
            let h = p[0];
            let v3 = p[2];
            let v4 = p[3];
            p[0] = 0;
            if v3 != 0 {
                log.push("v3".to_string());
            } else {
                let _ = v4;
                log.push(format!("v4(eax={:#x})", p[4]));
            }
            log.push(format!("CloseHandle({h:#x})"));
            0
        }
        let mut p = [0x100, 0, 0x2000, 0x3000, 0x4000];
        let mut log = Vec::new();
        assert_eq!(model(&mut p, &mut log), 0);
        assert_eq!(p[0], 0);
        assert_eq!(
            log,
            vec!["v3".to_string(), "CloseHandle(0x100)".to_string()]
        );

        let mut p = [0x100, 0, 0, 0x3000, 0x4000];
        let mut log = Vec::new();
        assert_eq!(model(&mut p, &mut log), 0);
        assert_eq!(p[0], 0);
        assert_eq!(
            log,
            vec![
                "v4(eax=0x4000)".to_string(),
                "CloseHandle(0x100)".to_string()
            ]
        );
    }

    #[test]
    fn r625ht_56fe70_wsastartup_and_udp_size_fallback() {
        assert_pin(10);
        assert_eq!(R625HT_EAS[10], 0x0056_FE70);
        assert_eq!(R625HT_SIZES[10], 67);
        assert_eq!(R625HT_56FE70_WSA_VERSION, 0x101);
        assert_eq!(R625HT_56FE70_WSA_BYTES, 0x190);
        assert_eq!(R625HT_56FE70_MAX_UDP_OFF, 0x188);
        assert_eq!(R625HT_56FE70_DEFAULT, 0x2000);

        fn model(startup: u32, wsa: &[u8; 0x190]) -> u32 {
            if startup != 0 {
                return 0;
            }
            let m = u16::from_le_bytes([wsa[0x188], wsa[0x189]]) as u32;
            if m != 0 {
                m
            } else {
                0x2000
            }
        }
        let mut wsa = [0u8; 0x190];
        wsa[6] = 0xFF;
        wsa[7] = 0xFF;
        assert_eq!(model(0, &wsa), 0x2000);
        wsa[0x188] = 0xB4;
        wsa[0x189] = 0x05;
        assert_eq!(model(0, &wsa), 1460);
        assert_eq!(model(1, &wsa), 0);
        wsa[0x188] = 0;
        wsa[0x189] = 0;
        assert_eq!(model(0, &wsa), 0x2000);
    }

    #[test]
    fn r625ht_495880_global_1_or_2_selects_helper_arg() {
        assert_pin(11);
        assert_eq!(R625HT_EAS[11], 0x0049_5880);
        assert_eq!(R625HT_SIZES[11], 68);
        assert_eq!(R625HT_495880_GLOBAL, 0x007C_4BF4);
        assert_eq!(R625HT_495880_GLOBAL_DUMP, [0u32; 7]);
        assert_eq!(R625HT_495880_HELPER, 0x0048_6910);
        assert_eq!(R625HT_495880_RETURN, 2);

        fn model(state: u32, this: u32, log: &mut Vec<(u32, u32)>) -> u32 {
            match state {
                1 => log.push((1, this)),
                2 => log.push((0, this)),
                _ => {}
            }
            2
        }
        let cases = [
            (0u32, None),
            (1, Some(1u32)),
            (2, Some(0)),
            (3, None),
            (u32::MAX, None),
        ];
        for (state, want) in cases {
            let mut log = Vec::new();
            assert_eq!(model(state, 0x1234, &mut log), 2);
            match want {
                Some(a) => assert_eq!(log, vec![(a, 0x1234)], "state={state}"),
                None => assert!(log.is_empty(), "state={state}"),
            }
        }
    }

    #[test]
    fn r625ht_49d550_zero_two_globals_and_optional_helper() {
        assert_pin(12);
        assert_eq!(R625HT_EAS[12], 0x0049_D550);
        assert_eq!(R625HT_SIZES[12], 68);
        assert_eq!(R625HT_49D550_DUMP, [[0u32; 3]; 7]);
        assert_eq!(R625HT_49D550_HELPER, 0x0054_5B30);

        fn model(state: &mut [u32; 3], log: &mut Vec<u32>) -> u32 {
            state[0] = 0;
            state[1] = 0;
            let old = state[2];
            if old != 0 {
                log.push(old);
                // 545B30 push/pop edx preserves the zero edx from xor edx,edx.
                state[2] = 0;
            }
            0
        }
        let mut s = [7, 8, 9];
        let mut log = Vec::new();
        assert_eq!(model(&mut s, &mut log), 0);
        assert_eq!(s, [0, 0, 0]);
        assert_eq!(log, vec![9]);
        let mut s = [7, 8, 0];
        let mut log = Vec::new();
        assert_eq!(model(&mut s, &mut log), 0);
        assert_eq!(s, [0, 0, 0]);
        assert!(log.is_empty());
    }

    #[test]
    fn r625ht_52c3c0_counts_consecutive_probe_successes() {
        assert_pin(13);
        assert_eq!(R625HT_EAS[13], 0x0052_C3C0);
        assert_eq!(R625HT_SIZES[13], 68);
        assert_eq!(R625HT_52C3C0_COUNT, 0x0074_1404);
        assert_eq!(R625HT_52C3C0_COUNT_DUMP, [0u32; 7]);
        assert_eq!(R625HT_52C3C0_PROBE, 0x004A_5A30);
        assert_eq!(R625HT_52C3C0_STACK, [0x20, 2]);

        fn model(count: u32, limit_ok: u32, seen: &mut Vec<u32>) -> u32 {
            let mut i = 0u32;
            while i < count && i < limit_ok {
                seen.push(i);
                i += 1;
            }
            i
        }
        let mut seen = Vec::new();
        assert_eq!(model(0, 5, &mut seen), 0);
        assert!(seen.is_empty());
        let mut seen = Vec::new();
        assert_eq!(model(5, 0, &mut seen), 0);
        assert!(seen.is_empty());
        let mut seen = Vec::new();
        assert_eq!(model(5, 5, &mut seen), 5);
        assert_eq!(seen, vec![0, 1, 2, 3, 4]);
        let mut seen = Vec::new();
        assert_eq!(model(5, 3, &mut seen), 3);
        assert_eq!(seen, vec![0, 1, 2]);
    }

    #[test]
    fn r625ht_53c440_gate_and_send_arguments() {
        assert_pin(14);
        assert_eq!(R625HT_EAS[14], 0x0053_C440);
        assert_eq!(R625HT_SIZES[14], 68);
        assert_eq!(R625HT_53C440_GLOBAL, 0x0085_356C);
        assert_eq!(R625HT_53C440_GLOBAL_DUMP, [0u32; 7]);
        assert_eq!(R625HT_53C440_CODE, 30);
        assert_eq!(R625HT_53C440_CALLBACK, 0x0053_C600);

        fn model(
            a1: [u32; 2],
            a2: u32,
            global: &mut u32,
            log: &mut Vec<(u32, u32, u32, u32)>,
        ) -> u32 {
            if a1[0] != 0 {
                *global = a1[1];
                log.push((30, *global, a2, 0x0053_C600));
            }
            1
        }
        let mut g = 7;
        let mut log = Vec::new();
        assert_eq!(model([1, 0xABC], 0x55, &mut g, &mut log), 1);
        assert_eq!(g, 0xABC);
        assert_eq!(log, vec![(30, 0xABC, 0x55, 0x0053_C600)]);
        let mut g = 7;
        let mut log = Vec::new();
        assert_eq!(model([0, 0xABC], 0x55, &mut g, &mut log), 1);
        assert_eq!(g, 7);
        assert!(log.is_empty());
    }

    #[test]
    fn r625ht_559280_release_via_vtable_then_clear_fields() {
        assert_pin(15);
        assert_eq!(R625HT_EAS[15], 0x0055_9280);
        assert_eq!(R625HT_SIZES[15], 68);
        assert_eq!(R625HT_559280_F10_OFF, 0x10);
        assert_eq!(R625HT_559280_FA8_OFF, 0xA8);
        assert_eq!(R625HT_559280_FA4_OFF, 0xA4);
        assert_eq!(R625HT_559280_VT_OFF, 0xC);
        assert_eq!(R625HT_559280_VT20_OFF, 0x20);
        assert_eq!(R625HT_559280_VT18_OFF, 0x18);
        assert_eq!(R625HT_559280_HELPER, 0x0055_71D0);

        #[derive(Clone, Copy)]
        struct Obj {
            f10: u32,
            fa8: u32,
            fa4: u32,
        }
        fn model(o: &mut Obj, vt: &[u32; 9], ret18: u32, log: &mut Vec<(u32, u32)>) -> u32 {
            if o.f10 == 0 {
                return 1;
            }
            if o.fa8 != 0 {
                log.push((0x0055_71D0, o.f10));
            }
            log.push((vt[8], o.f10));
            o.fa4 = 0;
            o.f10 = 0;
            log.push((vt[6], 0));
            ret18
        }
        let mut vt = [0u32; 9];
        vt[8] = 0xBB;
        vt[6] = 0xAA;
        let mut o = Obj {
            f10: 0,
            fa8: 0x99,
            fa4: 0x77,
        };
        let mut log = Vec::new();
        assert_eq!(model(&mut o, &vt, 0x55, &mut log), 1);
        assert_eq!((o.f10, o.fa4), (0, 0x77));
        assert!(log.is_empty());
        let mut o = Obj {
            f10: 0x1234,
            fa8: 0x99,
            fa4: 0x77,
        };
        let mut log = Vec::new();
        assert_eq!(model(&mut o, &vt, 0x55, &mut log), 0x55);
        assert_eq!((o.f10, o.fa4), (0, 0));
        assert_eq!(log, vec![(0x0055_71D0, 0x1234), (0xBB, 0x1234), (0xAA, 0)]);
        let mut o = Obj {
            f10: 0x1234,
            fa8: 0,
            fa4: 0x77,
        };
        let mut log = Vec::new();
        assert_eq!(model(&mut o, &vt, 0x55, &mut log), 0x55);
        assert_eq!(log, vec![(0xBB, 0x1234), (0xAA, 0)]);
    }

    #[test]
    fn r625ht_5861f0_initializes_849_to_852_and_returns_0xd54() {
        assert_pin(16);
        assert_eq!(R625HT_EAS[16], 0x0058_61F0);
        assert_eq!(R625HT_SIZES[16], 68);
        assert_eq!(R625HT_5861F0_CALLBACK, 0x0058_6060);
        assert_eq!(R625HT_586X_RETURN, 0xD54);
        assert_eq!(R625HT_586X_BYTE_OFFS, [0xD44, 0xD48, 0xD4C, 0xD50]);

        fn model(a2: &mut [u32; 0xD54 / 4 + 1], a5: &mut u32, a6: &mut u32) -> u32 {
            for (idx, val) in R625HT_5861F0_WRITES {
                a2[idx] = val;
            }
            *a6 = 0;
            *a5 = R625HT_5861F0_CALLBACK;
            R625HT_586X_RETURN
        }
        let mut a2 = [0xEEu32; 0xD54 / 4 + 1];
        let (mut a5, mut a6) = (0xEE, 0xEE);
        assert_eq!(model(&mut a2, &mut a5, &mut a6), 0xD54);
        assert_eq!(a2[849], 1);
        assert_eq!(a2[850], 0);
        assert_eq!(a2[851], 0);
        assert_eq!(a2[852], 0);
        assert_eq!(a2[848], 0xEE);
        assert_eq!(a2[853], 0xEE);
        assert_eq!(a5, 0x0058_6060);
        assert_eq!(a6, 0);
    }

    #[test]
    fn r625ht_5867b0_initializes_849_to_852_and_returns_0xd54() {
        assert_pin(17);
        assert_eq!(R625HT_EAS[17], 0x0058_67B0);
        assert_eq!(R625HT_SIZES[17], 68);
        assert_eq!(R625HT_5867B0_CALLBACK, 0x0058_65F0);

        fn model(a2: &mut [u32; 0xD54 / 4 + 1], a5: &mut u32, a6: &mut u32) -> u32 {
            for (idx, val) in R625HT_5861F0_WRITES {
                a2[idx] = val;
            }
            *a5 = R625HT_5867B0_CALLBACK;
            *a6 = 0;
            R625HT_586X_RETURN
        }
        let mut a2 = [0xEEu32; 0xD54 / 4 + 1];
        let (mut a5, mut a6) = (0xEE, 0xEE);
        assert_eq!(model(&mut a2, &mut a5, &mut a6), 0xD54);
        assert_eq!(&a2[849..853], &[1, 0, 0, 0]);
        assert_eq!(a5, 0x0058_65F0);
        assert_eq!(a6, 0);
        assert_eq!(a2[0], 0xEE);
    }

    #[test]
    fn r625ht_46f240_optional_six_arg_hook_then_cursor_reset() {
        assert_pin(18);
        assert_eq!(R625HT_EAS[18], 0x0046_F240);
        assert_eq!(R625HT_SIZES[18], 69);
        assert_eq!(R625HT_46F240_HOOK, 0x0068_9528);
        assert_eq!(R625HT_46F240_HOOK_DUMP, [0u32; 7]);
        assert_eq!(R625HT_46F240_ARGC, 6);
        assert_eq!(R625HT_46F240_SETCURSOR_IAT, 0x0058_F7E8);
        assert_eq!(R625HT_46F240_SHOWCURSOR_IAT, 0x0058_F7FC);

        fn model(hook: u32, args: [u32; 6], log: &mut Vec<String>) -> u32 {
            if hook != 0 {
                log.push(format!("hook({args:?})"));
            }
            log.push("SetCursor(0)".to_string());
            log.push("ShowCursor(0)".to_string());
            1
        }
        let args = [10, 20, 30, 40, 50, 60];
        let mut log = Vec::new();
        assert_eq!(model(0, args, &mut log), 1);
        assert_eq!(
            log,
            vec!["SetCursor(0)".to_string(), "ShowCursor(0)".to_string()]
        );
        let mut log = Vec::new();
        assert_eq!(model(0x0068_9528, args, &mut log), 1);
        assert_eq!(log[0], format!("hook({args:?})"));
        assert_eq!(log.len(), 3);
    }

    #[test]
    fn r625ht_479950_done_lookup_and_bit0_toggle() {
        assert_pin(19);
        assert_eq!(R625HT_EAS[19], 0x0047_9950);
        assert_eq!(R625HT_SIZES[19], 69);
        assert_eq!(R625HT_479950_DONE, 0x0059_4792);
        assert_eq!(R625HT_479950_DONE_BYTES, *b"done");
        assert_eq!(R625HT_479950_BYTE_OFF, 8);
        assert_eq!(R625HT_479950_LOOKUP, 0x0047_EE80);
        assert_eq!(R625HT_479950_QUERY, 0x0047_7590);

        fn model(found: bool, b8: u8, query: bool, log: &mut Vec<&'static str>) -> (u32, u8) {
            if !found {
                return (0, b8);
            }
            log.push("47EE80");
            let mut v = b8;
            if query {
                log.push("477590!=0");
                v &= !1;
            } else {
                log.push("477590==0");
                v |= 1;
            }
            (0, v)
        }
        let mut log = Vec::new();
        assert_eq!(model(false, 0x02, true, &mut log), (0, 0x02));
        assert!(log.is_empty());
        let cases = [
            (true, 0x03, true, 0x02),
            (true, 0x02, true, 0x02),
            (true, 0x02, false, 0x03),
            (true, 0x03, false, 0x03),
        ];
        for (found, b8, query, want) in cases {
            let mut log = Vec::new();
            let (ret, got) = model(found, b8, query, &mut log);
            assert_eq!(ret, 0);
            assert_eq!(got, want);
            assert_eq!(log.len(), 2);
        }
    }

    #[test]
    fn r625ht_48b270_toggles_flag_and_forwards_saved_pointer() {
        assert_pin(20);
        assert_eq!(R625HT_EAS[20], 0x0048_B270);
        assert_eq!(R625HT_SIZES[20], 69);
        assert_eq!(R625HT_48B270_FLAG, 0x0072_8B04);
        assert_eq!(R625HT_48B270_FLAG_DUMP, [0u32; 7]);
        assert_eq!(R625HT_48B270_SAVED, 0x005B_7B2C);
        assert_eq!(R625HT_48B270_SAVED_DUMP, [0u32; 7]);
        assert_eq!(R625HT_48B270_HELPER, 0x0048_95E0);

        fn model(flag: &mut u32, saved: u32, log: &mut Vec<(u32, u32)>) -> u32 {
            let v = if *flag == 0 { 1 } else { 0 };
            *flag = v;
            log.push((saved, v));
            0
        }
        let mut flag = 0;
        let mut log = Vec::new();
        assert_eq!(model(&mut flag, 0, &mut log), 0);
        assert_eq!(flag, 1);
        assert_eq!(model(&mut flag, 0, &mut log), 0);
        assert_eq!(flag, 0);
        assert_eq!(log, vec![(0, 1), (0, 0)]);
        let mut flag = 5;
        let mut log = Vec::new();
        model(&mut flag, 0x1234, &mut log);
        assert_eq!(flag, 0);
        assert_eq!(log, vec![(0x1234, 0)]);
    }

    #[test]
    fn r625ht_4ab420_word_copies_and_two_fifty_writes() {
        assert_pin(21);
        assert_eq!(R625HT_EAS[21], 0x004A_B420);
        assert_eq!(R625HT_SIZES[21], 69);
        assert_eq!(R625HT_4AB420_COPIES, [(0x28, 0x0C), (0x26, 0x0E)]);
        assert_eq!(R625HT_4AB420_CONST, [(0x2C, 50), (0x2A, 50)]);

        fn model(w: &mut [u16; 24]) -> u32 {
            w[0x28 / 2] = w[0x0C / 2];
            w[0x26 / 2] = w[0x0E / 2];
            w[0x2C / 2] = 50;
            w[0x2A / 2] = 50;
            0
        }
        let mut w: [u16; 24] = core::array::from_fn(|i| 0x1000 + i as u16);
        w[6] = 0xAAAA;
        w[7] = 0xBBBB;
        let before = w;
        assert_eq!(model(&mut w), 0);
        assert_eq!(w[20], 0xAAAA);
        assert_eq!(w[19], 0xBBBB);
        assert_eq!(w[22], 50);
        assert_eq!(w[21], 50);
        for i in 0..24 {
            if !matches!(i, 6 | 7 | 19 | 20 | 21 | 22) {
                assert_eq!(w[i], before[i], "word {i}");
            }
        }
    }

    #[test]
    fn r625ht_548770_acquire_hook_loop_append_release() {
        assert_pin(22);
        assert_eq!(R625HT_EAS[22], 0x0054_8770);
        assert_eq!(R625HT_SIZES[22], 69);
        assert_eq!(R625HT_548770_SLOT, 0x009E_6D30);
        assert_eq!(
            R625HT_548770_SLOT_DUMP,
            [3496, 3340, 3340, 3340, 3340, 3296, 3376]
        );
        assert_eq!(R625HT_548770_HOOK, 0x009E_6D0C);
        assert_eq!(R625HT_548770_HOOK_DUMP, [0x0054_90F0; 7]);
        assert_eq!(R625HT_548770_ACQUIRE, 0x0054_69B0);
        assert_eq!(R625HT_548770_APPEND, 0x0054_6A20);
        assert_eq!(R625HT_548770_RELEASE, 0x0054_6AB0);

        fn model(
            slot: &mut u32,
            hook: &mut u32,
            acquired: u32,
            hook_after: &[u32],
            release_result: u32,
            log: &mut Vec<String>,
        ) -> u32 {
            *slot = acquired;
            let mut i = 0usize;
            while *hook != 0 {
                log.push(format!("call {:#x}", *hook));
                log.push(format!("546A20({})", *slot));
                *hook = hook_after.get(i).copied().unwrap_or(0);
                i += 1;
                if i > hook_after.len() {
                    break;
                }
            }
            log.push(format!("546AB0({})", *slot));
            *slot = 0;
            release_result
        }
        let mut slot = 0;
        let mut hook = 0x0054_90F0;
        let mut log = Vec::new();
        let r = model(&mut slot, &mut hook, 3496, &[0x0054_90F0, 0], 77, &mut log);
        assert_eq!(r, 77);
        assert_eq!(slot, 0);
        assert_eq!(hook, 0);
        assert_eq!(
            log,
            vec![
                "call 0x5490f0".to_string(),
                "546A20(3496)".to_string(),
                "call 0x5490f0".to_string(),
                "546A20(3496)".to_string(),
                "546AB0(3496)".to_string()
            ]
        );
        let mut slot = 0;
        let mut hook = 0;
        let mut log = Vec::new();
        let r = model(&mut slot, &mut hook, 3340, &[], 5, &mut log);
        assert_eq!(r, 5);
        assert_eq!(slot, 0);
        assert_eq!(log, vec!["546AB0(3340)".to_string()]);
    }

    #[test]
    fn r625ht_55dfb0_alloc_make_fill_and_finish() {
        assert_pin(23);
        assert_eq!(R625HT_EAS[23], 0x0055_DFB0);
        assert_eq!(R625HT_SIZES[23], 69);
        assert_eq!(R625HT_55DFB0_ALLOC, 0x0056_7C40);
        assert_eq!(R625HT_55DFB0_MAKE, 0x0055_CFE0);
        assert_eq!(R625HT_55DFB0_FINISH, 0x0055_D0D0);
        assert_eq!(R625HT_55DFB0_MAKE_TAG, 3);
        assert_eq!(R625HT_55DFB0_FIELD_OFFSETS, [0x18, 0x24, 0x28, 0x2C]);

        fn model(
            a: [u32; 4],
            a5: u32,
            a6: u32,
            alloc: u64,
            finish_ret: u32,
            log: &mut Vec<String>,
        ) -> (u32, [u32; 12]) {
            log.push(format!("567C40(a3={:#x},a5={a5:#x})", a[2]));
            let lo = alloc as u32;
            log.push(format!("55CFE0(eax=3,edx={a5:#x},ecx={lo:#x},ebx={a6:#x})"));
            let mut node = [0u32; 12];
            node[0x18 / 4] = a[0];
            node[0x24 / 4] = a[1];
            node[0x28 / 4] = a[2];
            node[0x2C / 4] = a[3];
            log.push("55D0D0(node)".to_string());
            (finish_ret, node)
        }
        let a = [0x1111_1111, 0x2222_2222, 0x3333_3333, 0x4444_4444];
        let mut log = Vec::new();
        let (ret, node) = model(
            a,
            0x5555_5555,
            0x6666_6666,
            0x0000_0007_ABCD_1234,
            0x99,
            &mut log,
        );
        assert_eq!(ret, 0x99);
        assert_eq!(node[6], a[0]);
        assert_eq!(node[9], a[1]);
        assert_eq!(node[10], a[2]);
        assert_eq!(node[11], a[3]);
        assert_eq!(
            log,
            vec![
                "567C40(a3=0x33333333,a5=0x55555555)".to_string(),
                "55CFE0(eax=3,edx=0x55555555,ecx=0xabcd1234,ebx=0x66666666)".to_string(),
                "55D0D0(node)".to_string()
            ]
        );
    }

    #[test]
    fn r625ht_566ce0_free_space_product_or_zero() {
        assert_pin(24);
        assert_eq!(R625HT_EAS[24], 0x0056_6CE0);
        assert_eq!(R625HT_SIZES[24], 69);
        assert_eq!(R625HT_566CE0_SETLASTERROR_IAT, 0x0058_F640);
        assert_eq!(R625HT_566CE0_GETDISK_IAT, 0x0058_F54C);
        assert_eq!(R625HT_566CE0_LOCAL_WORDS, 4);

        fn model(ok: bool, sectors: u32, bytes: u32, free: u32) -> u32 {
            if ok {
                free.wrapping_mul(sectors).wrapping_mul(bytes)
            } else {
                0
            }
        }
        let cases = [
            (true, 8u32, 512u32, 1000u32, 4_096_000u32),
            (true, 1, 1, 0, 0),
            (false, 8, 512, 1000, 0),
            (
                true,
                63,
                512,
                123_456,
                123_456u32.wrapping_mul(63).wrapping_mul(512),
            ),
        ];
        for (ok, sectors, bytes, free, want) in cases {
            assert_eq!(model(ok, sectors, bytes, free), want);
        }
    }

    #[test]
    fn r625ht_464180_condition_9_and_field_0x5c_gate() {
        assert_pin(25);
        assert_eq!(R625HT_EAS[25], 0x0046_4180);
        assert_eq!(R625HT_SIZES[25], 70);
        assert_eq!(R625HT_464180_COND, 9);
        assert_eq!(R625HT_464180_FIELD5C, 0x5C);
        assert_eq!(R625HT_464180_FIELD114, 0x114);
        assert_eq!(R625HT_464180_HELPERS, [0x0044_2290, 0x0054_13D0]);

        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        struct O {
            f5c: u32,
            f114: u32,
        }
        fn model(o: &mut O, a2: u32, log: &mut Vec<(u32, u32)>) -> u32 {
            if a2 == 9 && o.f5c != 0 {
                o.f114 = 0;
                log.push((0x0044_2290, 0));
                log.push((0x0054_13D0, a2));
            }
            1
        }
        let mut o = O { f5c: 1, f114: 0x77 };
        let mut log = Vec::new();
        assert_eq!(model(&mut o, 9, &mut log), 1);
        assert_eq!(o, O { f5c: 1, f114: 0 });
        assert_eq!(log, vec![(0x0044_2290, 0), (0x0054_13D0, 9)]);
        for (o0, a2) in [
            (O { f5c: 1, f114: 0x77 }, 8),
            (O { f5c: 0, f114: 0x77 }, 9),
            (O { f5c: 1, f114: 0x77 }, 0x100),
        ] {
            let mut o = o0;
            let mut log = Vec::new();
            assert_eq!(model(&mut o, a2, &mut log), 1);
            assert_eq!(o, o0);
            assert!(log.is_empty());
        }
    }
}
