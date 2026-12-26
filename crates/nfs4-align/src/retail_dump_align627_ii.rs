//! Round 627 Batch II -- dump-numeric alignment of 26 functions (163..172 B).
//!
//! Evidence is limited to the decompiled bodies, the disassembly of the exact
//! pinned byte ranges, and the seven sparse, ranges-mapped dumps loaded through
//! `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea, size)`,
//! never raw VA indexing). All 26 code ranges are byte-identical in 7/7 dumps
//! (4330 bytes total). Every target has `callers=0`; the models below are
//! driven by the dumped globals/immediates and by synthetic inputs, and
//! external callees are represented by closures/logs.
//!
//! Groups:
//! * 5 x 163 B threshold dispatchers `57A414/57A808/57AB7C/57BC1C/57BFE0`:
//!   install one of three pairs of function pointers depending on a u32 window
//!   vs `0x10000` (and reset three state bytes when crossing the boundary).
//! * 2 x 163/170 B option gates `515CC0/514760`: mode 1/3 gate, copy option
//!   string into 853250/85292C, then tail-call one of two helpers.
//! * `513620` (163 B) parse signed integer after skipping `/.../` segments;
//!   `4B0D60`/`4AE6B0` (164/168 B) window status (threshold check + 3/4/0);
//!   `4FB2F0` (164 B) registry read of `PBA.EXE`.
//! * `5486C0` (165 B) tick loop (1193/ms fixed point, 8 callbacks);
//!   `47D500` (167 B) menu label selection; `4A30A0` (167 B) compare.qfs
//!   fields; `4A75F0` (167 B) ini fields; `4AF240` (167 B) draw bars;
//!   `4FAE70` (167 B) refcounted module unload.
//! * `464550` (168 B) guarded car-select action; `5136D0` (168 B) CSV count;
//!   `5537D0` (168 B) translate 32-byte records; `55E070` (169 B) node alloc;
//!   `56C8D0` (169 B) 64-slot id cache; `570260` (169 B) take queued item;
//!   `5720D0` (169 B) timer defaults + table; `587654` (171 B) cursor read;
//!   `465AD0` (172 B) SGGE flag update.

#![allow(dead_code)]

pub const R627II_DUMPS: [&str; 7] = crate::common::DUMPS;

pub const R627II_NAMES: [&str; 26] = [
    "sub_513620",
    "sub_515CC0",
    "sub_57A414",
    "sub_57A808",
    "sub_57AB7C",
    "sub_57BC1C",
    "sub_57BFE0",
    "sub_4B0D60",
    "sub_4FB2F0",
    "sub_5486C0",
    "sub_47D500",
    "sub_4A30A0",
    "sub_4A75F0",
    "sub_4AF240",
    "sub_4FAE70",
    "sub_464550",
    "sub_4AE6B0",
    "sub_5136D0",
    "sub_5537D0",
    "sub_55E070",
    "sub_56C8D0",
    "sub_570260",
    "sub_5720D0",
    "sub_514760",
    "sub_587654",
    "sub_465AD0",
];

pub const R627II_EAS: [u32; 26] = [
    0x0051_3620,
    0x0051_5CC0,
    0x0057_A414,
    0x0057_A808,
    0x0057_AB7C,
    0x0057_BC1C,
    0x0057_BFE0,
    0x004B_0D60,
    0x004F_B2F0,
    0x0054_86C0,
    0x0047_D500,
    0x004A_30A0,
    0x004A_75F0,
    0x004A_F240,
    0x004F_AE70,
    0x0046_4550,
    0x004A_E6B0,
    0x0051_36D0,
    0x0055_37D0,
    0x0055_E070,
    0x0056_C8D0,
    0x0057_0260,
    0x0057_20D0,
    0x0051_4760,
    0x0058_7654,
    0x0046_5AD0,
];

pub const R627II_SIZES: [u16; 26] = [
    163, 163, 163, 163, 163, 163, 163, 164, 164, 165, 167, 167, 167, 167, 167, 168, 168, 168, 168,
    169, 169, 169, 169, 170, 171, 172,
];

pub const R627II_CODE_SHA256: [&str; 26] = [
    "cba2292b6455f9faac5d97ca847ea570fec689e2b4a199a4d9d928cc4aeb8f0f",
    "671d803942096cbf2b99d0161d63fa8d4719ba17b60d5fe457f5f0b5430e687b",
    "a378778d45a175d3300a4ca016b007db0c80243a997f855718db3760bef187a0",
    "95a183429b5caef355bc597d8031a9b98ce2d4cab2ae107d0d9d36916d2a413a",
    "ff22f52719b4b8550a48b22aa1341a06bfebb2146b4726e82faf87ff730cf9fe",
    "a28e0fe9c4f5841d0e8fa7d2d5bbd0a4855197bbed8245a880ba232206c65bcf",
    "f52b0b6f0e3b7b1dbae4817b5d7415a1c73a25f577309de841f784e8367b7702",
    "ca3e5fc368faf5353fc976b799aab8383b171f0f51348214a489596d51202c47",
    "7f6553e5deb58192a486a6b228dc0903551d7e3cfcd7674afa37aa4e71a62dda",
    "9fd2c9d8f2c612f2c3043d79b4bae8646530547d22a39c6dae70525b1fdd8372",
    "15170ed373628ff03f912839ce9c1a93775fd68c3cd6d02a68c4989389aee63d",
    "e0cbb25e3a5dfb653198fdf4c1cf6b6159c07ec955aeed5d6f7d52f249c58356",
    "dae245dfd63a122167208671c0af80ada75681ebe1df4afc13561ea9b393d916",
    "35c50a788dd31b5fda5f87cfdd89d8630c47fb10048bb73cb89603f6ebec6d46",
    "457a78a65eee7fcc90012d46efb8f0f538a46b359ea27bdae6977f289f39b825",
    "0b97879029c169f47f02d625c348c0db6cb6ad2aa15334ba9f55cfc12683957e",
    "464986d92b765fdd664af028cdc514cdb332476b79cb6c3968e5e66a20e06f42",
    "bc6b5844765aba0bc92753f7e81f7c9014a239fb593672f691b6e22f1c020744",
    "6d764d7edb1f25519c574dd249943083862d1dc934cb827cf5dd5672bcd35ede",
    "cc9a160464a83987f028831c955a3a72debf847e28a8a1d6f5022854f63d33c4",
    "302e2652a452e497f892b118407352d6a8c083a168b1dada96c2aab7719c888f",
    "bde7f45be49a8cc031b347f1cddc924afdcdae28733acaca202913e02f8c936b",
    "1628c734976d046eef82ba70d099c25a6a229a0558671026ed67503dede80a40",
    "6ee032e6549e7de5bb72dd58115a6f32e33561596ee2509520e721aa87a73d8f",
    "2962cbfab9fd5571f8acb49ee5904919793c92d2f0ae86d14b7243a22c763e6b",
    "4801751e458ac34e1c0f24db7325eb9c333c5a4d6ecd05d785d42209d6b4b9dd",
];

pub const R627II_CODE_FNV64: [u64; 26] = [
    0xBC95_88D5_A889_C6E7,
    0x9688_F8DA_8A4A_2F96,
    0x83CD_CB45_DDFB_A34A,
    0xABBC_FDC7_077A_2D2E,
    0xF9D5_2A33_51AD_5BB5,
    0x6C39_C5C2_1427_BED2,
    0x6F1A_2B2B_F736_AB22,
    0x8807_C85C_91F2_8D34,
    0x4F49_69D7_DA5E_9F0A,
    0x82F0_F496_A48E_72E0,
    0x6740_9879_1C0F_170E,
    0x9664_D303_E482_504A,
    0x4846_DE27_8452_38B3,
    0x906A_8726_AA6E_8149,
    0x9BF6_B8F3_78A5_9188,
    0xEF53_6E24_7D71_567B,
    0x78D2_B9F7_086D_3CA1,
    0x8DDD_24BB_CAB8_DEB1,
    0xBDB7_64BE_A85C_F084,
    0xA453_C4E1_2A52_AED0,
    0xA53E_B6BB_CFCE_D0E1,
    0x8F9D_9A97_2B5B_1027,
    0xB662_C260_AA8E_44EA,
    0x72BD_2D8A_0D4C_7759,
    0x3096_E746_9211_5E66,
    0x49E9_576E_BAD5_BEE4,
];

/// All 26 bodies are identical in 7/7 dumps (`kit.code_pin(...).same`).
pub const R627II_CODE_SAME: [bool; 26] = [true; 26];

// ---------------------------------------------------------------------------
// Dumped globals (arrays indexed like R627II_DUMPS: pairfinal, gstatecheck,
// gstatecheck2, inputlive, inputlive2, dialog, pause).
// ---------------------------------------------------------------------------

pub const R627II_9E6D10_DUMP: [u32; 7] = [0xB74, 0xAD8, 0xAD8, 0xAD8, 0xAD8, 0xAA0, 0xAA8];
pub const R627II_9E6D34_DUMP: [u32; 7] = [0x80; 7];
pub const R627II_9E6D54_DUMP: [u32; 7] = [0xFE2, 0xF78, 0xF7A, 0x11AF, 0x11AF, 0x918, 0x1650];
pub const R627II_9E6D50_DUMP: [u32; 7] = [0xFE3, 0xF79, 0xF7B, 0x11B0, 0x11B0, 0x91B, 0x1651];
pub const R627II_9E6D38_DUMP: [u32; 7] = [0x242, 0x233, 0x233, 0x283, 0x283, 0x14B, 0x32E];
/// `dword_9E6CE0[0]`: 0x00459E10 in six captures, 0 in `dialog` (index 5).
pub const R627II_9E6CE0_FIRST_DUMP: [u32; 7] = [
    0x0045_9E10,
    0x0045_9E10,
    0x0045_9E10,
    0x0045_9E10,
    0x0045_9E10,
    0,
    0x0045_9E10,
];
pub const R627II_9E6CE0_NONZERO_DUMP: [u8; 7] = [1, 1, 1, 1, 1, 0, 1];
pub const R627II_5C397C_DUMP: [u32; 7] = [0x80; 7];

pub const R627II_82650C_DUMP: [u16; 7] = [1; 7];
pub const R627II_68C810_DUMP: [u32; 7] = [0; 7];
pub const R627II_68C80C_DUMP: [u32; 7] = [0; 7];
pub const R627II_7C4BF4_DUMP: [u32; 7] = [0; 7];

pub const R627II_72B858_DUMP: [u16; 7] = [0; 7];
pub const R627II_72B85C_DUMP: [u16; 7] = [0; 7];
pub const R627II_72B860_DUMP: [u16; 7] = [0; 7];
pub const R627II_72B864_DUMP: [u16; 7] = [0; 7];

pub const R627II_826090_DUMP: [[u32; 8]; 7] = [[0; 8]; 7];
pub const R627II_8260A8_DUMP: [[u32; 8]; 7] = [[0; 8]; 7];
pub const R627II_8260A4_DUMP: [u32; 7] = [0; 7];
pub const R627II_8260BC_DUMP: [u32; 7] = [0; 7];

pub const R627II_9EDB14_DUMP: [u32; 7] = [
    0x00B4_0F00,
    0x001F_0F00,
    0x001F_0F00,
    0x028F_0F00,
    0x001F_0F00,
    0x00A8_0F00,
    0x001F_0F00,
];
pub const R627II_9EDB18_DUMP: [u32; 7] = [0xFFFF_FFFF; 7];

/// The 8-dword table selected when `a1 == 0` (all 7 dumps equal).
pub const R627II_5C79F8_DUMP: [[u32; 8]; 7] = [
    [
        5,
        0x0057_6870,
        0x0057_6A50,
        0x0057_6AA0,
        0x0057_6AD0,
        0x0057_6B30,
        1,
        0,
    ],
    [
        5,
        0x0057_6870,
        0x0057_6A50,
        0x0057_6AA0,
        0x0057_6AD0,
        0x0057_6B30,
        1,
        0,
    ],
    [
        5,
        0x0057_6870,
        0x0057_6A50,
        0x0057_6AA0,
        0x0057_6AD0,
        0x0057_6B30,
        1,
        0,
    ],
    [
        5,
        0x0057_6870,
        0x0057_6A50,
        0x0057_6AA0,
        0x0057_6AD0,
        0x0057_6B30,
        1,
        0,
    ],
    [
        5,
        0x0057_6870,
        0x0057_6A50,
        0x0057_6AA0,
        0x0057_6AD0,
        0x0057_6B30,
        1,
        0,
    ],
    [
        5,
        0x0057_6870,
        0x0057_6A50,
        0x0057_6AA0,
        0x0057_6AD0,
        0x0057_6B30,
        1,
        0,
    ],
    [
        5,
        0x0057_6870,
        0x0057_6A50,
        0x0057_6AA0,
        0x0057_6AD0,
        0x0057_6B30,
        1,
        0,
    ],
];
/// The 8-dword table selected when `a1 != 0` (all 7 dumps equal).
pub const R627II_5C7A14_DUMP: [[u32; 8]; 7] = [
    [
        0,
        0x0057_7360,
        0x0057_76B0,
        0x0057_7770,
        0x0057_77B0,
        0x0057_7840,
        0x0057_7BE0,
        0x0057_7BE0,
    ],
    [
        0,
        0x0057_7360,
        0x0057_76B0,
        0x0057_7770,
        0x0057_77B0,
        0x0057_7840,
        0x0057_7BE0,
        0x0057_7BE0,
    ],
    [
        0,
        0x0057_7360,
        0x0057_76B0,
        0x0057_7770,
        0x0057_77B0,
        0x0057_7840,
        0x0057_7BE0,
        0x0057_7BE0,
    ],
    [
        0,
        0x0057_7360,
        0x0057_76B0,
        0x0057_7770,
        0x0057_77B0,
        0x0057_7840,
        0x0057_7BE0,
        0x0057_7BE0,
    ],
    [
        0,
        0x0057_7360,
        0x0057_76B0,
        0x0057_7770,
        0x0057_77B0,
        0x0057_7840,
        0x0057_7BE0,
        0x0057_7BE0,
    ],
    [
        0,
        0x0057_7360,
        0x0057_76B0,
        0x0057_7770,
        0x0057_77B0,
        0x0057_7840,
        0x0057_7BE0,
        0x0057_7BE0,
    ],
    [
        0,
        0x0057_7360,
        0x0057_76B0,
        0x0057_7770,
        0x0057_77B0,
        0x0057_7840,
        0x0057_7BE0,
        0x0057_7BE0,
    ],
];
pub const R627II_5C57A4_DUMP: [u32; 7] = [0x0055_77B0; 7];

pub const R627II_5B06B0_DUMP: [u32; 7] = [0xB; 7];
pub const R627II_7C4B80_DUMP: [u32; 7] = [1; 7];
pub const R627II_7C4808_DUMP: [u32; 7] = [0; 7];

pub const R627II_853258_DUMP: [u16; 7] = [0; 7];
/// 0x00853250..+16 (contains word 0x853258 at +8) is all zero in 7/7 dumps.
pub const R627II_853250_DUMP: [[u8; 16]; 7] = [[0; 16]; 7];
/// 0x0085292C..+32 is all zero in 7/7 dumps.
pub const R627II_85292C_DUMP: [[u8; 32]; 7] = [[0; 32]; 7];
/// 0x00A11C3C (64 dwords), 0x00A11D3C (256 B), 0x00A11B3C (256 B): all zero.
pub const R627II_A11C3C_DUMP: [[u32; 64]; 7] = [[0; 64]; 7];
pub const R627II_A11D3C_DUMP: [[u8; 256]; 7] = [[0; 256]; 7];
pub const R627II_A11B3C_DUMP: [[u8; 256]; 7] = [[0; 256]; 7];

// ---------------------------------------------------------------------------
// String literals referenced by the functions (all 7 dumps agree).
// ---------------------------------------------------------------------------
pub const R627II_STR_PBA_SUBKEY_VA: u32 = 0x005B_D218;
pub const R627II_STR_PBA_SUBKEY: &[u8] = b"SOFTWARE\\Electronic Arts\\Network Play System\\PBA";
pub const R627II_STR_PBA_VALUE_VA: u32 = 0x0059_B938;
pub const R627II_STR_PBA_VALUE: &[u8] = b"PBA.EXE";

pub const R627II_STR_COMPARE_FMT_VA: u32 = 0x0059_7D15;
pub const R627II_STR_COMPARE_FMT: &[u8] = b"%scompare.qfs";
pub const R627II_COMPARE_KEYS: [(&str, u32); 4] = [
    ("drc2", 0x0059_7D23),
    ("dgc2", 0x0059_7D28),
    ("brc2", 0x0059_7D2D),
    ("bgc2", 0x0059_7D32),
];
pub const R627II_INI_KEYS: [(&str, u32); 4] = [
    ("but4", 0x0059_8000),
    ("but5", 0x0059_8005),
    ("32bi", 0x0059_800A),
    ("dda3", 0x0059_800F),
];

pub const R627II_STR_SGGE_VA: u32 = 0x0059_3F40;
pub const R627II_STR_SGGE: &[u8] = b"SGGE";
pub const R627II_STR_MAIN_OPPONENT_0_VA: u32 = 0x0059_491A;
pub const R627II_STR_MAIN_OPPONENT_1_VA: u32 = 0x0059_4936;
pub const R627II_STR_OPCARS_VA: u32 = 0x0059_492F;
pub const R627II_STR_ASSISTS_BUTTON_0_VA: u32 = 0x0059_494B;
pub const R627II_STR_ASSISTS_1_VA: u32 = 0x0059_495A;
pub const R627II_STR_MAIN_OPPONENT: &[u8] = b"MAIN_OPPONENT_BUTTON";
pub const R627II_STR_OPCARS: &[u8] = b"opcars";
pub const R627II_STR_ASSISTS_BUTTON: &[u8] = b"ASSISTS_BUTTON";
pub const R627II_STR_ASSISTS: &[u8] = b"ASSISTS";
pub const R627II_STR_CAR_SELECT_VA: u32 = 0x0059_3DBC;
pub const R627II_STR_CAR_COLOR_VA: u32 = 0x0059_3DCF;
pub const R627II_STR_CAR_SELECT: &[u8] = b"CAR_SELECT_OBJ3DP1";
pub const R627II_STR_CAR_COLOR: &[u8] = b"CAR_COLOR_SELECT_P1";

// ---------------------------------------------------------------------------
// Threshold dispatchers 57A414 / 57A808 / 57AB7C / 57BC1C / 57BFE0.
// fns[0] = a2 < 0x10000, fns[1] = a2 == 0x10000, fns[2] = a2 > 0x10000.
// ---------------------------------------------------------------------------
pub struct R627IIDispatch {
    pub ea: u32,
    pub clear: u8,
    pub ptr0: u8,
    pub ptr1: u8,
    pub fns: [[u32; 2]; 3],
}

pub const R627II_DISPATCH: [R627IIDispatch; 5] = [
    R627IIDispatch {
        ea: 0x0057_A414,
        clear: 0x0E,
        ptr0: 0x18,
        ptr1: 0x1C,
        fns: [
            [0x0057_A200, 0x0057_A30C],
            [0x0057_A1F8, 0x0057_A300],
            [0x0057_A1B0, 0x0057_A22C],
        ],
    },
    R627IIDispatch {
        ea: 0x0057_A808,
        clear: 0x10,
        ptr0: 0x18,
        ptr1: 0x1C,
        fns: [
            [0x0057_A550, 0x0057_A6B0],
            [0x0057_A548, 0x0057_A6A4],
            [0x0057_A500, 0x0057_A57C],
        ],
    },
    R627IIDispatch {
        ea: 0x0057_AB7C,
        clear: 0x10,
        ptr0: 0x18,
        ptr1: 0x1C,
        fns: [
            [0x0057_A940, 0x0057_AA64],
            [0x0057_A938, 0x0057_AA58],
            [0x0057_A8F0, 0x0057_A96C],
        ],
    },
    R627IIDispatch {
        ea: 0x0057_BC1C,
        clear: 0x1C,
        ptr0: 0x24,
        ptr1: 0x28,
        fns: [
            [0x0057_B9A0, 0x0057_BAE0],
            [0x0057_B998, 0x0057_BAD4],
            [0x0057_B950, 0x0057_B9CC],
        ],
    },
    R627IIDispatch {
        ea: 0x0057_BFE0,
        clear: 0x14,
        ptr0: 0x1C,
        ptr1: 0x20,
        fns: [
            [0x0057_BDD0, 0x0057_BEDC],
            [0x0057_BDC8, 0x0057_BED0],
            [0x0057_BD80, 0x0057_BDFC],
        ],
    },
];

pub const R627II_THRESHOLD: u32 = 0x0001_0000;

// ---------------------------------------------------------------------------
// 4B0D60 / 4AE6B0: window-status thresholds.
// ---------------------------------------------------------------------------
pub const R627II_4B0D60_GATE: u32 = 0x60;
pub const R627II_4AE6B0_GATE: u32 = 0x64;
pub const R627II_4B0D60_BIAS: i32 = 0;
pub const R627II_4AE6B0_BIAS: i32 = 0x12;
pub const R627II_4B_OFF_D24: u32 = 0x24;
pub const R627II_4B_OFF_D1C: u32 = 0x1C;
pub const R627II_4B_OFF_D76: u32 = 0x76;
pub const R627II_4B_OFF_D78: u32 = 0x78;
pub const R627II_4B_OFF_D7C: u32 = 0x7C;
pub const R627II_4B_OFF_W7A: u32 = 0x7A;
pub const R627II_4B_LOOKUP: u32 = 0x004E_C950;
pub const R627II_4B_LEVEL: u32 = 0x0047_F2E0;

// ---------------------------------------------------------------------------
// 4FB2F0: registry read.
// ---------------------------------------------------------------------------
pub const R627II_HKEY_LOCAL_MACHINE: u32 = 0x8000_0002;
pub const R627II_KEY_READ: u32 = 0x000F_003F;
pub const R627II_REG_OPEN: u32 = 0x0058_F498;
pub const R627II_REG_QUERY: u32 = 0x0058_F49C;
pub const R627II_REG_CLOSE: u32 = 0x0058_F490;
pub const R627II_REG_TYPE_SZ: u32 = 1;

// ---------------------------------------------------------------------------
// 5486C0: tick loop.
// ---------------------------------------------------------------------------
pub const R627II_TICK_SCALE: i32 = 1193;
pub const R627II_TICK_CARRY: i32 = 0xFFFF;
pub const R627II_TICK_CALLBACKS: usize = 8;
pub const R627II_CALL_GET_TICK: u32 = 0x0058_F5AC;
pub const R627II_CALL_5469B0: u32 = 0x0054_69B0;
pub const R627II_CALL_546A20: u32 = 0x0054_6A20;
pub const R627II_CALL_546AB0: u32 = 0x0054_6AB0;

// ---------------------------------------------------------------------------
// 47D500: menu label selection.
// ---------------------------------------------------------------------------
pub const R627II_CALL_47D4C0: u32 = 0x0047_D4C0;
pub const R627II_CALL_47D370: u32 = 0x0047_D370;
pub const R627II_CALL_47EE80: u32 = 0x0047_EE80;
pub const R627II_CALL_48FA30: u32 = 0x0048_FA30;
pub const R627II_LABEL_OFFSET: u32 = 28;

// ---------------------------------------------------------------------------
// 4A30A0 / 4A75F0 / 4AF240.
// ---------------------------------------------------------------------------
pub const R627II_CALL_4FC9D0: u32 = 0x004F_C9D0;
pub const R627II_CALL_4922C0: u32 = 0x0049_22C0;
pub const R627II_CALL_54CF60: u32 = 0x0054_CF60;
pub const R627II_CALL_535060: u32 = 0x0053_5060;
pub const R627II_CALL_545E80: u32 = 0x0054_5E80;
pub const R627II_CALL_534620: u32 = 0x0053_4620;
pub const R627II_CALL_4A6BC0: u32 = 0x004A_6BC0;
pub const R627II_CALL_4A6B20: u32 = 0x004A_6B20;
pub const R627II_CALL_49F4B0: u32 = 0x0049_F4B0;
pub const R627II_CALL_49F240: u32 = 0x0049_F240;
pub const R627II_CALL_537B20: u32 = 0x0053_7B20;
pub const R627II_CALL_49F990: u32 = 0x0049_F990;
pub const R627II_4AF240_COLOR_OFF: u32 = 0xFF34_F9D5;
pub const R627II_4AF240_COLOR_ON: u32 = 0xFFFF_FFFF;
pub const R627II_4AF240_BAR_A: u32 = 0xA000_0060;
pub const R627II_4AF240_BAR_B: u32 = 0xA000_0050;
pub const R627II_4AF240_BAR_C: u32 = 0xD000_0020;
pub const R627II_4AF240_BAR_D: u32 = 0xD000_0010;
pub const R627II_4AF240_PUSH: u32 = 5;
pub const R627II_4AF240_X_BIAS: i32 = 100;
pub const R627II_4AF240_Y_BIAS: i32 = 2;

// ---------------------------------------------------------------------------
// 4FAE70: refcounted module unload.
// ---------------------------------------------------------------------------
pub const R627II_CALL_4F8610: u32 = 0x004F_8610;
pub const R627II_CALL_FREELIBRARY: u32 = 0x0058_F514;

// ---------------------------------------------------------------------------
// 464550: guarded car-select action.
// ---------------------------------------------------------------------------
pub const R627II_CALL_473180: u32 = 0x0047_3180;
pub const R627II_CALL_473090: u32 = 0x0047_3090;
pub const R627II_CALL_4731F0: u32 = 0x0047_31F0;
pub const R627II_CALL_492550: u32 = 0x0049_2550;
pub const R627II_GLOBAL_68BFD4: u32 = 0x0068_BFD4;

// ---------------------------------------------------------------------------
// 5136D0: CSV-like counts.
// ---------------------------------------------------------------------------
pub const R627II_CSV_COMMA: u8 = 44;
pub const R627II_CSV_LF: u8 = 10;
pub const R627II_CSV_CR: u8 = 13;

// ---------------------------------------------------------------------------
// 55E070 / 56C8D0 / 570260 / 5720D0 / 587654 / 465AD0.
// ---------------------------------------------------------------------------
pub const R627II_CALL_545990: u32 = 0x0054_5990;
pub const R627II_CALL_55E220: u32 = 0x0055_E220;
pub const R627II_CALL_55CFE0: u32 = 0x0055_CFE0;
pub const R627II_CALL_55D0D0: u32 = 0x0055_D0D0;
pub const R627II_NODE_BYTES: u32 = 0x118;
pub const R627II_NODE_ID_OFF: u32 = 4;
pub const R627II_NODE_HASH_OFF: u32 = 8;
pub const R627II_NODE_STR_OFF: u32 = 20;
pub const R627II_NODE_LINK_OFF: u32 = 44;
pub const R627II_ENTER_CS: u32 = 0x0058_F4F0;
pub const R627II_LEAVE_CS: u32 = 0x0058_F5D0;

pub const R627II_ID_SLOTS: usize = 64;
pub const R627II_ID_BYTE_LIMIT: u32 = 0x100;
pub const R627II_ID_WORD_LIMIT: u32 = 0x10000;

pub const R627II_CALL_56E3A0: u32 = 0x0056_E3A0;
pub const R627II_CALL_56FC50: u32 = 0x0056_FC50;
pub const R627II_CALL_548660: u32 = 0x0054_8660;
pub const R627II_CALL_56DF30: u32 = 0x0056_DF30;
pub const R627II_QUEUE_OFF: u32 = 168;
pub const R627II_TAKEN_OFF: u32 = 112;

pub const R627II_CALL_557390: u32 = 0x0055_7390;
pub const R627II_TABLE_OFF_5C57A4: u32 = 0x005C_57A4;
pub const R627II_TIMER_DIV_30: u32 = 30;
pub const R627II_TIMER_DIV_15: u32 = 15;

pub const R627II_CALL_546C10: u32 = 0x0054_6C10;

pub const R627II_CALL_452C20: u32 = 0x0045_2C20;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r627ii_code_pins_for_all_26() {
        assert_eq!(R627II_DUMPS.len(), 7);
        assert_eq!(R627II_NAMES.len(), 26);
        let mut total = 0usize;
        for i in 0..26 {
            assert_eq!(
                R627II_EAS[i],
                u32::from_str_radix(&R627II_NAMES[i][4..], 16).unwrap()
            );
            assert_eq!(R627II_CODE_SHA256[i].len(), 64);
            assert!(R627II_CODE_SHA256[i]
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()));
            assert_ne!(R627II_CODE_FNV64[i], 0);
            assert!(R627II_CODE_SAME[i]);
            total += R627II_SIZES[i] as usize;
        }
        assert_eq!(total, 4330);
        for (size, count) in [
            (163u16, 7usize),
            (164, 2),
            (165, 1),
            (167, 5),
            (168, 4),
            (169, 4),
            (170, 1),
            (171, 1),
            (172, 1),
        ] {
            assert_eq!(R627II_SIZES.iter().filter(|&&s| s == size).count(), count);
        }
        // Shared dumped strings (all 7 captures equal).
        assert_eq!(R627II_STR_PBA_SUBKEY.len(), 48);
        assert_eq!(R627II_STR_PBA_VALUE, b"PBA.EXE");
        assert_eq!(R627II_STR_COMPARE_FMT, b"%scompare.qfs");
        assert_eq!(R627II_STR_MAIN_OPPONENT.len(), 20);
        assert_eq!(R627II_STR_CAR_SELECT, b"CAR_SELECT_OBJ3DP1");
        assert_eq!(R627II_STR_CAR_COLOR, b"CAR_COLOR_SELECT_P1");
        assert_eq!(R627II_STR_SGGE, b"SGGE");
    }

    // -----------------------------------------------------------------------
    // 5 threshold dispatchers (57A414, 57A808, 57AB7C, 57BC1C, 57BFE0).
    // -----------------------------------------------------------------------
    #[derive(Clone, Copy)]
    struct DispState {
        bytes: [u8; 32],
        f0: u32,
        f4: u32,
        window: u32,
        p0: u32,
        p1: u32,
    }

    fn dispatch_model(spec: &R627IIDispatch, st: &mut DispState, a2: u32) -> u32 {
        let old = st.window;
        if old >= R627II_THRESHOLD || a2 >= R627II_THRESHOLD {
            if a2 != old && (old <= R627II_THRESHOLD || a2 <= R627II_THRESHOLD) {
                for k in 0..3 {
                    st.bytes[spec.clear as usize + k] = 0;
                }
                st.f4 = 0;
                st.f0 = 0;
            }
        }
        st.window = a2;
        let idx = if a2 < R627II_THRESHOLD {
            0
        } else if a2 == R627II_THRESHOLD {
            1
        } else {
            2
        };
        st.p0 = spec.fns[idx][0];
        st.p1 = spec.fns[idx][1];
        0
    }

    #[test]
    fn r627ii_threshold_dispatchers_table() {
        assert_eq!(R627II_THRESHOLD, 0x10000);
        assert_eq!(R627II_DISPATCH.len(), 5);
        for spec in &R627II_DISPATCH {
            assert!(R627II_EAS.contains(&spec.ea));
            assert!(R627II_SIZES[R627II_EAS.iter().position(|e| *e == spec.ea).unwrap()] == 163);
            for pair in &spec.fns {
                assert_ne!(pair[0], 0);
                assert_ne!(pair[1], 0);
                assert_ne!(pair[0], pair[1]);
            }
            // Every one of the 15 callbacks is distinct.
        }
        let mut all = Vec::new();
        for spec in &R627II_DISPATCH {
            for pair in &spec.fns {
                all.push(pair[0]);
                all.push(pair[1]);
            }
        }
        all.sort_unstable();
        all.dedup();
        assert_eq!(all.len(), 30);

        for spec in &R627II_DISPATCH {
            let mut st = DispState {
                bytes: [0xFF; 32],
                f0: 0xAAAA_AAAA,
                f4: 0xBBBB_BBBB,
                window: 0x8000,
                p0: 0,
                p1: 0,
            };
            // Both below threshold: no reset, low callback pair.
            assert_eq!(dispatch_model(spec, &mut st, 0x8000), 0);
            assert_eq!(st.f0, 0xAAAA_AAAA);
            assert_eq!(st.f4, 0xBBBB_BBBB);
            assert_eq!((st.p0, st.p1), (spec.fns[0][0], spec.fns[0][1]));
            assert_eq!(st.bytes, [0xFF; 32]);
            // 0x8000 -> 0x20000 crosses the boundary: reset three bytes + 0/+4.
            dispatch_model(spec, &mut st, 0x20000);
            assert_eq!(st.window, 0x20000);
            assert_eq!(st.f0, 0);
            assert_eq!(st.f4, 0);
            for k in 0..32 {
                let cleared = k >= spec.clear as usize && k < spec.clear as usize + 3;
                assert_eq!(st.bytes[k], if cleared { 0 } else { 0xFF });
            }
            assert_eq!((st.p0, st.p1), (spec.fns[2][0], spec.fns[2][1]));
            // 0x20000 -> 0x30000: both > threshold, no reset.
            st.f0 = 7;
            st.f4 = 8;
            dispatch_model(spec, &mut st, 0x30000);
            assert_eq!((st.f0, st.f4), (7, 8));
            // 0x30000 -> 0x10001: both > threshold, no reset.
            dispatch_model(spec, &mut st, 0x10001);
            assert_eq!((st.f0, st.f4), (7, 8));
            // Same value: no reset.
            dispatch_model(spec, &mut st, 0x10001);
            assert_eq!((st.f0, st.f4), (7, 8));
            // 0x10001 -> 0x10000: new <= threshold, reset and equal callbacks.
            dispatch_model(spec, &mut st, 0x10000);
            assert_eq!((st.f0, st.f4), (0, 0));
            assert_eq!((st.p0, st.p1), (spec.fns[1][0], spec.fns[1][1]));
            // 0x10000 -> 0x10000: equal values, no reset.
            st.f0 = 9;
            st.f4 = 10;
            dispatch_model(spec, &mut st, 0x10000);
            assert_eq!((st.f0, st.f4), (9, 10));
            // 0x10000 -> 0x20000: old <= threshold, reset.
            dispatch_model(spec, &mut st, 0x20000);
            assert_eq!((st.f0, st.f4), (0, 0));
            // 0x20000 -> 0xFFFF: reset, low pair.
            dispatch_model(spec, &mut st, 0xFFFF);
            assert_eq!((st.p0, st.p1), (spec.fns[0][0], spec.fns[0][1]));
            assert_eq!((st.f0, st.f4), (0, 0));
            // 0xFFFF -> 0x10000: old/new <= threshold -> reset, equal pair.
            st.f0 = 1;
            st.f4 = 2;
            dispatch_model(spec, &mut st, 0x10000);
            assert_eq!((st.f0, st.f4), (0, 0));
            assert_eq!((st.p0, st.p1), (spec.fns[1][0], spec.fns[1][1]));
        }
    }

    // -----------------------------------------------------------------------
    // 513620: parse signed integer after skipping non-numeric / slash segments.
    // -----------------------------------------------------------------------
    fn is_num_char(c: u8) -> bool {
        c.is_ascii_digit() || c == b'-' || c == b'+'
    }

    fn parse_int_model(s: &[u8], ptr: &mut usize) -> i32 {
        let mut v = *ptr;
        while !is_num_char(s[v]) {
            let c = s[v];
            v += 1;
            if c == b'/' {
                loop {
                    let c2 = s[v];
                    v += 1;
                    if c2 == b'/' {
                        break;
                    }
                }
            }
        }
        let mut buf = Vec::new();
        while is_num_char(s[v]) {
            buf.push(s[v]);
            v += 1;
        }
        *ptr = v;
        let text = String::from_utf8(buf).unwrap();
        text.parse::<i32>().unwrap_or(0)
    }

    #[test]
    fn r627ii_513620_parse_int() {
        assert_eq!(R627II_SIZES[0], 163);
        assert_eq!(R627II_EAS[0], 0x0051_3620);
        let cases: [(&[u8], usize, i32); 6] = [
            (b"abc123def\0", 6, 123),
            (b"/12/34x\0", 6, 34),
            (b"path/foo/bar-56\0", 15, -56),
            (b"+7:\0", 2, 7),
            (b"12/34\0", 2, 12),
            (b"x/ab/99,y\0", 7, 99),
        ];
        for (src, end, want) in cases {
            let mut p = 0usize;
            assert_eq!(parse_int_model(src, &mut p), want, "{:?}", src);
            assert_eq!(p, end, "{:?}", src);
        }
    }

    // -----------------------------------------------------------------------
    // 515CC0 / 514760: option gates.
    // -----------------------------------------------------------------------
    fn copy_twobyte(src: &[u8], buf: &mut [u8]) {
        let mut i = 0usize;
        let mut j = 0usize;
        loop {
            let c0 = src[i];
            buf[j] = c0;
            if c0 == 0 {
                break;
            }
            let c1 = src[i + 1];
            i += 2;
            buf[j + 1] = c1;
            j += 2;
            if c1 == 0 {
                break;
            }
        }
    }

    fn gate_515cc0(
        a1: u32,
        r4819: u32,
        src: &[u8],
        out: &mut u8,
        buf: &mut [u8; 16],
        log: &mut Vec<u32>,
    ) -> u32 {
        *out = 0;
        if a1 != 1 {
            if a1 == 3 {
                *out = 1;
            }
            return 0;
        }
        if r4819 == 1 {
            *out = 1;
            return 0;
        }
        copy_twobyte(src, buf);
        let word = u16::from_le_bytes([buf[8], buf[9]]);
        if word == 1 {
            log.push(R627II_CALL_5163F0);
            return R627II_CALL_5163F0;
        }
        *out = 1;
        log.push(R627II_CALL_516570);
        R627II_CALL_516570
    }

    pub const R627II_CALL_5163F0: u32 = 0x0051_63F0;
    pub const R627II_CALL_516570: u32 = 0x0051_6570;

    #[test]
    fn r627ii_515cc0_mode_gate() {
        assert_eq!(R627II_853258_DUMP, [0u16; 7]);
        assert_eq!(R627II_853250_DUMP, [[0u8; 16]; 7]);
        let mut buf = [0u8; 16];
        let mut out = 9u8;
        let mut log = Vec::new();
        assert_eq!(gate_515cc0(0, 0, b"abc\0", &mut out, &mut buf, &mut log), 0);
        assert_eq!(out, 0);
        assert!(log.is_empty());
        assert_eq!(gate_515cc0(3, 0, b"abc\0", &mut out, &mut buf, &mut log), 0);
        assert_eq!(out, 1);
        assert_eq!(gate_515cc0(2, 0, b"abc\0", &mut out, &mut buf, &mut log), 0);
        assert_eq!(out, 0);
        assert_eq!(gate_515cc0(1, 1, b"abc\0", &mut out, &mut buf, &mut log), 0);
        assert_eq!(out, 1);
        assert!(log.is_empty());

        // Captured 853250 = all zero -> word_853258 == 0 -> else branch 516570.
        let mut buf = [0u8; 16];
        let mut out = 0u8;
        let mut log = Vec::new();
        let r = gate_515cc0(1, 0, b"abc\0", &mut out, &mut buf, &mut log);
        assert_eq!(r, R627II_CALL_516570);
        assert_eq!(out, 1);
        assert_eq!(&buf[..4], b"abc\0");
        assert_eq!(log, vec![R627II_CALL_516570]);

        // String bytes at offset 8/9 make the copied word_853258 == 1.
        let mut buf = [0u8; 16];
        let mut out = 7u8;
        let mut log = Vec::new();
        let r = gate_515cc0(1, 0, b"abcdefgh\x01\0", &mut out, &mut buf, &mut log);
        assert_eq!(r, R627II_CALL_5163F0);
        assert_eq!(out, 0);
        assert_eq!(u16::from_le_bytes([buf[8], buf[9]]), 1);
        assert_eq!(log, vec![R627II_CALL_5163F0]);
    }

    fn gate_514760(
        a1: u32,
        r4819: u32,
        src: &[u8],
        r514810: u32,
        out: &mut u8,
        buf: &mut [u8; 32],
        log: &mut Vec<u32>,
    ) -> u32 {
        *out = 0;
        if a1 != 1 {
            if a1 == 3 {
                *out = 1;
            }
            return 0;
        }
        if r4819 == 1 {
            *out = 1;
            return 0;
        }
        if src[0] == 0 {
            return 0;
        }
        if r514810 == 0 {
            return 0;
        }
        copy_twobyte(src, buf);
        log.push(R627II_CALL_514660);
        R627II_CALL_514660
    }

    pub const R627II_CALL_514660: u32 = 0x0051_4660;

    #[test]
    fn r627ii_514760_mode_gate() {
        assert_eq!(R627II_85292C_DUMP, [[0u8; 32]; 7]);
        let mut buf = [0u8; 32];
        let mut out = 9u8;
        let mut log = Vec::new();
        assert_eq!(
            gate_514760(3, 0, b"x\0", 1, &mut out, &mut buf, &mut log),
            0
        );
        assert_eq!(out, 1);
        assert_eq!(
            gate_514760(1, 1, b"x\0", 1, &mut out, &mut buf, &mut log),
            0
        );
        assert_eq!(out, 1);
        assert!(log.is_empty());
        assert_eq!(gate_514760(1, 0, b"\0", 1, &mut out, &mut buf, &mut log), 0);
        assert_eq!(out, 0);
        assert_eq!(
            gate_514760(1, 0, b"x\0", 0, &mut out, &mut buf, &mut log),
            0
        );
        assert_eq!(out, 0);
        assert!(log.is_empty());

        let mut buf = [0u8; 32];
        let mut out = 0u8;
        let mut log = Vec::new();
        let r = gate_514760(1, 0, b"abc\0", 1, &mut out, &mut buf, &mut log);
        assert_eq!(r, R627II_CALL_514660);
        assert_eq!(out, 0);
        assert_eq!(&buf[..4], b"abc\0");
        assert_eq!(log, vec![R627II_CALL_514660]);
    }

    // -----------------------------------------------------------------------
    // 4B0D60 / 4AE6B0: window status.
    // -----------------------------------------------------------------------
    #[derive(Clone)]
    struct Obj4B {
        w60: u16,
        w64: u16,
        d24: i32,
        d1c: u32,
        d76: i32,
        d78: i32,
        d7c: i32,
        w7a: u16,
        w7c: u16,
    }

    fn model_4b(
        st: &mut Obj4B,
        variant: usize,
        mut lookup: impl FnMut(i32, u32) -> i32,
        mut level: impl FnMut(u32) -> i32,
    ) -> i32 {
        let gate = if variant == 0 { st.w60 } else { st.w64 };
        if gate == 0 {
            return 0;
        }
        let bias = if variant == 0 {
            R627II_4B0D60_BIAS
        } else {
            R627II_4AE6B0_BIAS
        };
        let v6 = lookup((st.d24 >> 16) - bias, 16);
        let v5 = level(st.d1c);
        let mut v2 = st.d76 >> 16;
        if v2 > v5 {
            v2 = v5;
        }
        st.w7a = v2 as u16;
        if v6 < 0 && st.w7c != 0 {
            return 3;
        }
        let lo = st.d78 >> 16;
        let hi = st.d7c >> 16;
        let cond = if variant == 0 {
            lo <= v6
        } else {
            lo.wrapping_add(1) < v6
        };
        if cond && hi < v5 - 1 {
            4
        } else {
            0
        }
    }

    #[test]
    fn r627ii_4b0d60_4ae6b0_window_status() {
        assert_eq!(R627II_4B0D60_GATE, 0x60);
        assert_eq!(R627II_4AE6B0_GATE, 0x64);
        assert_eq!(R627II_4AE6B0_BIAS, 0x12);
        let mut st = Obj4B {
            w60: 0,
            w64: 0,
            d24: 7 << 16,
            d1c: 0x100,
            d76: 10 << 16,
            d78: 5 << 16,
            d7c: 8 << 16,
            w7a: 0xDEAD,
            w7c: 0,
        };
        let called = std::cell::Cell::new(0u32);
        assert_eq!(
            model_4b(
                &mut st,
                0,
                |_, _| {
                    called.set(called.get() + 1);
                    0
                },
                |_| {
                    called.set(called.get() + 1);
                    0
                }
            ),
            0
        );
        assert_eq!(called.get(), 0);
        assert_eq!(st.w7a, 0xDEAD);

        st.w60 = 1;
        let mut seen = Vec::new();
        let r = model_4b(
            &mut st,
            0,
            |x, width| {
                seen.push((x, width));
                5
            },
            |base| {
                assert_eq!(base, 0x100);
                20
            },
        );
        assert_eq!(seen, vec![(7, 16)]);
        assert_eq!(r, 4); // lo=5<=5, hi=8<19
        assert_eq!(st.w7a, 10);
        st.d78 = 6 << 16;
        assert_eq!(model_4b(&mut st, 0, |_, _| 5, |_| 20), 0);
        st.d78 = 5 << 16;
        st.d7c = 19 << 16;
        assert_eq!(model_4b(&mut st, 0, |_, _| 5, |_| 20), 0);
        // Clamp: 30 -> 20 in word +0x7a.
        st.d76 = 30 << 16;
        st.d7c = 8 << 16;
        assert_eq!(model_4b(&mut st, 0, |_, _| 5, |_| 20), 4);
        assert_eq!(st.w7a, 20);
        // Negative lookup with w7c != 0 -> 3; with w7c == 0 -> continue to 0.
        st.w7c = 0;
        assert_eq!(model_4b(&mut st, 0, |_, _| -1, |_| 20), 0);
        st.w7c = 1;
        assert_eq!(model_4b(&mut st, 0, |_, _| -1, |_| 20), 3);

        // 4AE6B0: gate +0x64, lookup argument biased by -0x12, lo+1 < v6.
        let mut st = Obj4B {
            w60: 0,
            w64: 0,
            d24: 0x20 << 16,
            d1c: 0x200,
            d76: 3 << 16,
            d78: 4 << 16,
            d7c: 8 << 16,
            w7a: 0xBEEF,
            w7c: 0,
        };
        assert_eq!(model_4b(&mut st, 1, |_, _| panic!(), |_| panic!()), 0);
        st.w64 = 1;
        let mut seen = Vec::new();
        let r = model_4b(
            &mut st,
            1,
            |x, width| {
                seen.push((x, width));
                5
            },
            |base| {
                assert_eq!(base, 0x200);
                20
            },
        );
        assert_eq!(seen, vec![(0x20 - 0x12, 16)]);
        assert_eq!(r, 0); // lo+1 = 5 is not < 5
        st.d78 = 3 << 16;
        assert_eq!(model_4b(&mut st, 1, |_, _| 5, |_| 20), 4); // lo+1=4<5
        st.d7c = 19 << 16;
        assert_eq!(model_4b(&mut st, 1, |_, _| 5, |_| 20), 0);
        st.w7c = 1;
        assert_eq!(model_4b(&mut st, 1, |_, _| -1, |_| 20), 3);
        assert_eq!(st.w7a, 3);
    }

    // -----------------------------------------------------------------------
    // 4FB2F0: registry read of PBA.EXE.
    // -----------------------------------------------------------------------
    fn model_4fb2f0(
        dst: bool,
        cb: u32,
        open_ok: bool,
        query_rc: u32,
        log: &mut Vec<String>,
    ) -> Option<u32> {
        if !dst || cb == 0 {
            return None;
        }
        log.push(format!(
            "RegOpenKeyExA({:#x},{},0,{:#x}) ok={}",
            R627II_HKEY_LOCAL_MACHINE,
            String::from_utf8_lossy(R627II_STR_PBA_SUBKEY),
            R627II_KEY_READ,
            open_ok
        ));
        log.push(format!(
            "RegQueryValueExA(hkey,{},null,&Type=1,dst,{:#x}) rc={}",
            String::from_utf8_lossy(R627II_STR_PBA_VALUE),
            cb,
            query_rc
        ));
        if query_rc != 0 {
            return None;
        }
        log.push("RegCloseKey(hkey)".to_string());
        Some(1)
    }

    #[test]
    fn r627ii_4fb2f0_registry_read() {
        assert_eq!(R627II_REG_OPEN, 0x0058_F498);
        assert_eq!(R627II_REG_QUERY, 0x0058_F49C);
        assert_eq!(R627II_REG_CLOSE, 0x0058_F490);
        let mut log = Vec::new();
        assert_eq!(model_4fb2f0(false, 64, true, 0, &mut log), None);
        assert_eq!(model_4fb2f0(true, 0, true, 0, &mut log), None);
        assert!(log.is_empty());

        let mut log = Vec::new();
        assert_eq!(model_4fb2f0(true, 64, true, 2, &mut log), None);
        assert_eq!(log.len(), 2);
        assert!(log[0].contains("SOFTWARE\\Electronic Arts\\Network Play System\\PBA"));
        assert!(log[0].contains("0xf003f"));
        assert!(log[1].contains("PBA.EXE"));
        assert!(log[1].contains("0x40"));

        let mut log = Vec::new();
        assert_eq!(model_4fb2f0(true, 0x1234, true, 0, &mut log), Some(1));
        assert_eq!(log.len(), 3);
        assert_eq!(log[2], "RegCloseKey(hkey)");
        assert_eq!(R627II_REG_TYPE_SZ, 1);
    }

    // -----------------------------------------------------------------------
    // 5486C0: tick loop.
    // -----------------------------------------------------------------------
    #[derive(Clone)]
    struct TickState {
        g10: u32,
        g34: u32,
        g54: u32,
        g50: u32,
        g38: u32,
        cb: [u32; 8],
        g397c: u32,
    }

    fn model_5486c0(
        st: &mut TickState,
        handle: u32,
        ticks: &[u32],
        log: &mut Vec<String>,
        mut pump: impl FnMut(&mut TickState, usize),
    ) -> u32 {
        let mut tick = ticks[0];
        let mut v1: i32 = 0;
        st.g10 = handle;
        log.push(format!("5469b0->{handle:#x}"));
        let mut ti = 1usize;
        let mut iter = 0usize;
        loop {
            log.push("546a20".to_string());
            pump(st, iter);
            iter += 1;
            if st.g34 == 0 {
                break;
            }
            st.g54 = st.g54.wrapping_add(1);
            st.g50 = st.g50.wrapping_add(1);
            let v2 = ticks[ti];
            ti += 1;
            v1 = v1.wrapping_add(R627II_TICK_SCALE.wrapping_mul((v2 - tick) as i32));
            tick = v2;
            if v1 > R627II_TICK_CARRY {
                st.g38 = st.g38.wrapping_add((v1 >> 16) as u32);
                v1 &= 0xFFFF;
            }
            for i in 0..R627II_TICK_CALLBACKS {
                if st.cb[i] != 0 {
                    log.push(format!("cb[{i}]={:#x}", st.cb[i]));
                }
            }
        }
        log.push("546ab0".to_string());
        st.g10 = 0;
        st.g397c = 0;
        0
    }

    #[test]
    fn r627ii_5486c0_tick_loop() {
        assert_eq!(R627II_9E6D10_DUMP[0], 0xB74);
        assert_eq!(R627II_9E6D10_DUMP[5], 0xAA0);
        assert_eq!(R627II_9E6D34_DUMP, [0x80; 7]);
        assert_eq!(R627II_5C397C_DUMP, [0x80; 7]);
        assert_eq!(R627II_9E6CE0_NONZERO_DUMP, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(R627II_9E6CE0_FIRST_DUMP[0], 0x0045_9E10);
        assert_eq!(R627II_9E6CE0_FIRST_DUMP[5], 0);
        assert_eq!(R627II_TICK_SCALE, 1193);

        let mut st = TickState {
            g10: 0,
            g34: R627II_9E6D34_DUMP[0],
            g54: R627II_9E6D54_DUMP[0],
            g50: R627II_9E6D50_DUMP[0],
            g38: R627II_9E6D38_DUMP[0],
            cb: [R627II_9E6CE0_FIRST_DUMP[0], 0, 0, 0, 0, 0, 0, 0],
            g397c: R627II_5C397C_DUMP[0],
        };
        let mut log = Vec::new();
        let r = model_5486c0(
            &mut st,
            R627II_9E6D10_DUMP[0],
            &[1000, 1055],
            &mut log,
            |s, iter| {
                if iter == 1 {
                    s.g34 = 0;
                }
            },
        );
        assert_eq!(r, 0);
        assert_eq!(st.g54, 0xFE3);
        assert_eq!(st.g50, 0xFE4);
        // 1193*55 = 65615 = 0x1004F -> carry 1 into 9E6D38.
        assert_eq!(st.g38, 0x243);
        assert_eq!(st.g10, 0);
        assert_eq!(st.g397c, 0);
        assert_eq!(
            log,
            vec![
                "5469b0->0xb74",
                "546a20",
                "cb[0]=0x459e10",
                "546a20",
                "546ab0"
            ]
        );

        // Callback slots 1 and 3 are invoked with their index; loop stops
        // before counters when 9E6D34 is cleared on the first pump.
        let mut st = TickState {
            g10: 0,
            g34: 1,
            g54: 0,
            g50: 0,
            g38: 0,
            cb: [0, 0x1111, 0, 0x2222, 0, 0, 0, 0],
            g397c: 5,
        };
        let mut log = Vec::new();
        model_5486c0(&mut st, 0x99, &[0, 10], &mut log, |s, _| {
            s.g34 = 0;
        });
        assert_eq!(st.g54, 0);
        assert_eq!(st.g50, 0);
        assert_eq!(st.g38, 0);
        assert_eq!(log, vec!["5469b0->0x99", "546a20", "546ab0"]);

        let mut st = TickState {
            g10: 0,
            g34: 1,
            g54: 0,
            g50: 0,
            g38: 0,
            cb: [0, 0x1111, 0, 0x2222, 0, 0, 0, 0],
            g397c: 5,
        };
        let mut log = Vec::new();
        model_5486c0(&mut st, 1, &[0, 10], &mut log, |s, iter| {
            if iter == 1 {
                s.g34 = 0;
            }
        });
        assert_eq!(st.g54, 1);
        assert_eq!(st.g50, 1);
        assert_eq!(st.g38, 0); // 1193*10 = 0x2E9A, no carry
        assert!(log.contains(&"cb[1]=0x1111".to_string()));
        assert!(log.contains(&"cb[3]=0x2222".to_string()));
        assert_eq!(log.len(), 6);
    }

    // -----------------------------------------------------------------------
    // 47D500: menu label selection.
    // -----------------------------------------------------------------------
    #[derive(Clone)]
    struct UiState {
        w82650c: u16,
        g68c810: u32,
        g68c80c: u32,
        g7c4bf4: u32,
        stored: u32,
        log: Vec<&'static str>,
    }

    fn model_47d500(st: &mut UiState) -> u32 {
        if st.w82650c == 0 {
            st.log.push("47d4c0");
        }
        if st.g68c810 != st.g68c80c {
            st.g68c80c = st.g68c810;
            st.log.push("47d370");
        }
        if st.g7c4bf4 == 1 || st.g7c4bf4 == 2 {
            st.log.push("47ee80(59491a)");
            st.stored = R627II_STR_OPCARS_VA;
        } else {
            st.log.push("47ee80(594936)");
            st.stored = 0;
        }
        st.log.push("47ee80(59494b)");
        st.log.push("47ee80(59495a)");
        st.log.push("48fa30");
        0
    }

    #[test]
    fn r627ii_47d500_menu_labels() {
        assert_eq!(R627II_82650C_DUMP, [1; 7]);
        assert_eq!(R627II_68C810_DUMP, [0; 7]);
        assert_eq!(R627II_68C80C_DUMP, [0; 7]);
        assert_eq!(R627II_7C4BF4_DUMP, [0; 7]);
        let mut st = UiState {
            w82650c: R627II_82650C_DUMP[0],
            g68c810: R627II_68C810_DUMP[0],
            g68c80c: R627II_68C80C_DUMP[0],
            g7c4bf4: R627II_7C4BF4_DUMP[0],
            stored: 0xDEAD,
            log: Vec::new(),
        };
        assert_eq!(model_47d500(&mut st), 0);
        assert_eq!(st.stored, 0);
        assert_eq!(
            st.log,
            vec![
                "47ee80(594936)",
                "47ee80(59494b)",
                "47ee80(59495a)",
                "48fa30"
            ]
        );
        for v in [1u32, 2] {
            let mut st = UiState {
                w82650c: 1,
                g68c810: 0,
                g68c80c: 0,
                g7c4bf4: v,
                stored: 0,
                log: Vec::new(),
            };
            model_47d500(&mut st);
            assert_eq!(st.stored, 0x0059_492F);
            assert_eq!(st.log[0], "47ee80(59491a)");
        }
        for v in [0u32, 3] {
            let mut st = UiState {
                w82650c: 0,
                g68c810: 5,
                g68c80c: 4,
                g7c4bf4: v,
                stored: 0,
                log: Vec::new(),
            };
            model_47d500(&mut st);
            assert_eq!(st.stored, 0);
            assert_eq!(st.g68c80c, 5);
            assert_eq!(st.log[0], "47d4c0");
            assert_eq!(st.log[1], "47d370");
        }
    }

    // -----------------------------------------------------------------------
    // 4A30A0: compare.qfs fields.
    // -----------------------------------------------------------------------
    fn model_4a30a0(
        path: &str,
        vals: [i16; 4],
        globals: &mut [i32; 4],
        log: &mut Vec<String>,
    ) -> i32 {
        log.push("4fc9d0(0xb)".to_string());
        log.push(format!("4922c0({path}compare.qfs)"));
        for i in 0..4 {
            log.push(format!("54cf60(handle,{})", R627II_COMPARE_KEYS[i].0));
            log.push("535060(handle,0)".to_string());
            globals[i] = vals[i] as i32;
        }
        vals[3] as i32
    }

    #[test]
    fn r627ii_4a30a0_compare_qfs_fields() {
        assert_eq!(R627II_72B858_DUMP, [0; 7]);
        assert_eq!(R627II_72B85C_DUMP, [0; 7]);
        assert_eq!(R627II_72B860_DUMP, [0; 7]);
        assert_eq!(R627II_72B864_DUMP, [0; 7]);
        assert_eq!(
            R627II_COMPARE_KEYS.map(|x| x.0),
            ["drc2", "dgc2", "brc2", "bgc2"]
        );
        let mut g = [0i32; 4];
        let mut log = Vec::new();
        let r = model_4a30a0("X:\\", [0x2345, -2, 0x7FFF, i16::MIN], &mut g, &mut log);
        assert_eq!(g, [0x2345, -2, 0x7FFF, -32768]);
        assert_eq!(r, -32768);
        assert_eq!(log.len(), 10);
        assert_eq!(log[0], "4fc9d0(0xb)");
        assert_eq!(log[1], "4922c0(X:\\compare.qfs)");
        assert_eq!(log[2], "54cf60(handle,drc2)");
        assert_eq!(log[8], "54cf60(handle,bgc2)");
        assert_eq!(log[9], "535060(handle,0)");
    }

    // -----------------------------------------------------------------------
    // 4A75F0: ini fields.
    // -----------------------------------------------------------------------
    fn model_4a75f0(obj: &mut [u8; 132], vals: [u16; 4], log: &mut Vec<&'static str>) -> u32 {
        let setw = |obj: &mut [u8; 132], off: usize, v: u16| {
            obj[off] = v as u8;
            obj[off + 1] = (v >> 8) as u8;
        };
        setw(obj, 124, vals[0]);
        log.push("534620(but4)");
        setw(obj, 126, vals[1]);
        log.push("534620(but5)");
        setw(obj, 122, 0);
        setw(obj, 120, vals[2]);
        log.push("534620(32bi)");
        setw(obj, 128, vals[3]);
        log.push("534620(dda3)");
        for off in [100usize, 108, 116, 112, 104] {
            for k in 0..4 {
                obj[off + k] = 0;
            }
        }
        log.push("4a6bc0");
        log.push("4a6b20");
        R627II_CALL_4A6B20
    }

    #[test]
    fn r627ii_4a75f0_ini_fields() {
        assert_eq!(
            R627II_INI_KEYS.map(|x| x.0),
            ["but4", "but5", "32bi", "dda3"]
        );
        let mut obj = [0xFFu8; 132];
        let mut log = Vec::new();
        let r = model_4a75f0(&mut obj, [0x1111, 0x2222, 0x3333, 0x4444], &mut log);
        assert_eq!(r, R627II_CALL_4A6B20);
        assert_eq!(u16::from_le_bytes([obj[124], obj[125]]), 0x1111);
        assert_eq!(u16::from_le_bytes([obj[126], obj[127]]), 0x2222);
        assert_eq!(u16::from_le_bytes([obj[120], obj[121]]), 0x3333);
        assert_eq!(u16::from_le_bytes([obj[128], obj[129]]), 0x4444);
        assert_eq!(u16::from_le_bytes([obj[122], obj[123]]), 0);
        for off in [100usize, 104, 108, 112, 116] {
            assert_eq!(&obj[off..off + 4], &[0u8; 4]);
        }
        assert_eq!(
            log,
            vec![
                "534620(but4)",
                "534620(but5)",
                "534620(32bi)",
                "534620(dda3)",
                "4a6bc0",
                "4a6b20"
            ]
        );
    }

    // -----------------------------------------------------------------------
    // 4AF240: draw bars.
    // -----------------------------------------------------------------------
    fn model_4af240(d12: u16, d14: u16, d88: u32, a2: u32, log: &mut Vec<String>) -> u32 {
        let color = if a2 != 0 {
            R627II_4AF240_COLOR_ON
        } else {
            R627II_4AF240_COLOR_OFF
        };
        let v6 = d14 as i16 as i32;
        let v7 = d12 as i16 as i32;
        log.push("49f4b0(0)".to_string());
        log.push(format!("49f240({d88:#x},0)"));
        log.push(format!(
            "537b20({:#x},{:#x},{:#x},{:#x})",
            R627II_4AF240_BAR_A, R627II_4AF240_BAR_B, R627II_4AF240_BAR_C, R627II_4AF240_BAR_D
        ));
        log.push(format!(
            "49f990({d88:#x},{},0,{},5,{color:#x})",
            v7 + R627II_4AF240_X_BIAS,
            v6 + R627II_4AF240_Y_BIAS
        ));
        0
    }

    #[test]
    fn r627ii_4af240_draw_bars() {
        assert_eq!(R627II_4AF240_COLOR_OFF, 0xFF34_F9D5);
        assert_eq!(R627II_4AF240_COLOR_OFF as i32, -13_305_387);
        assert_eq!(R627II_4AF240_COLOR_ON as i32, -1);
        assert_eq!(R627II_4AF240_BAR_A, 0xA000_0060);
        assert_eq!(R627II_4AF240_BAR_B, 0xA000_0050);
        assert_eq!(R627II_4AF240_BAR_C, 0xD000_0020);
        assert_eq!(R627II_4AF240_BAR_D, 0xD000_0010);
        let mut log = Vec::new();
        assert_eq!(model_4af240(10, 20, 0x1234, 0, &mut log), 0);
        assert_eq!(
            log,
            vec![
                "49f4b0(0)",
                "49f240(0x1234,0)",
                "537b20(0xa0000060,0xa0000050,0xd0000020,0xd0000010)",
                "49f990(0x1234,110,0,22,5,0xff34f9d5)"
            ]
        );
        let mut log = Vec::new();
        model_4af240(0xFFFE, 0x8000, 0x10, 1, &mut log);
        assert_eq!(log[3], "49f990(0x10,98,0,-32766,5,0xffffffff)");
    }

    // -----------------------------------------------------------------------
    // 4FAE70: refcounted module unload.
    // -----------------------------------------------------------------------
    #[derive(Clone)]
    struct ModState {
        rc: [u32; 8],
        h: [u32; 8],
        a4: u32,
        bc: u32,
        log: Vec<String>,
    }

    fn model_4fae70(st: &mut ModState, a1: usize) -> u32 {
        if st.rc[a1] == 0 {
            return 0;
        }
        st.rc[a1] -= 1;
        if st.rc[a1] != 0 {
            return 0;
        }
        if st.h[a1] != 0 {
            st.log.push(format!("FreeLibrary({a1})"));
            st.log.push(format!("4f8610({a1},0xffffffff)"));
            if a1 == 4 {
                let v2 = st.a4;
                if v2 != 0 {
                    st.a4 -= 1;
                    if v2 == 1 && st.bc != 0 {
                        st.log.push("FreeLibrary(5)".to_string());
                        st.log.push("4f8610(5,0xffffffff)".to_string());
                    }
                }
            }
        }
        1
    }

    #[test]
    fn r627ii_4fae70_refcount_unload() {
        assert_eq!(R627II_826090_DUMP, [[0u32; 8]; 7]);
        assert_eq!(R627II_8260A8_DUMP, [[0u32; 8]; 7]);
        assert_eq!(R627II_8260A4_DUMP, [0; 7]);
        assert_eq!(R627II_8260BC_DUMP, [0; 7]);
        let mut st = ModState {
            rc: R627II_826090_DUMP[0],
            h: R627II_8260A8_DUMP[0],
            a4: R627II_8260A4_DUMP[0],
            bc: R627II_8260BC_DUMP[0],
            log: Vec::new(),
        };
        for a1 in 0..8 {
            assert_eq!(model_4fae70(&mut st, a1), 0);
        }
        assert!(st.log.is_empty());

        let mut st = ModState {
            rc: [0; 8],
            h: [0; 8],
            a4: 0,
            bc: 0,
            log: Vec::new(),
        };
        st.rc[2] = 2;
        st.h[2] = 0x1000;
        assert_eq!(model_4fae70(&mut st, 2), 0);
        assert_eq!(st.rc[2], 1);
        assert!(st.log.is_empty());
        assert_eq!(model_4fae70(&mut st, 2), 1);
        assert_eq!(st.rc[2], 0);
        assert_eq!(st.log, vec!["FreeLibrary(2)", "4f8610(2,0xffffffff)"]);

        let mut st = ModState {
            rc: [0; 8],
            h: [0; 8],
            a4: 1,
            bc: 0x2000,
            log: Vec::new(),
        };
        st.rc[4] = 1;
        st.h[4] = 0x3000;
        assert_eq!(model_4fae70(&mut st, 4), 1);
        assert_eq!(st.a4, 0);
        assert_eq!(
            st.log,
            vec![
                "FreeLibrary(4)",
                "4f8610(4,0xffffffff)",
                "FreeLibrary(5)",
                "4f8610(5,0xffffffff)"
            ]
        );

        // a4 count > 1: only decrement, no FreeLibrary(5).
        let mut st = ModState {
            rc: [0; 8],
            h: [0; 8],
            a4: 2,
            bc: 0x2000,
            log: Vec::new(),
        };
        st.rc[4] = 1;
        st.h[4] = 0x3000;
        model_4fae70(&mut st, 4);
        assert_eq!(st.a4, 1);
        assert_eq!(st.log.len(), 2);

        // Refcount 0 but module already null: returns 0 before anything.
        let mut st = ModState {
            rc: [0; 8],
            h: [0; 8],
            a4: 0,
            bc: 0,
            log: Vec::new(),
        };
        st.rc[1] = 1;
        assert_eq!(model_4fae70(&mut st, 1), 1);
        assert!(st.log.is_empty());
        assert_eq!(st.rc[1], 0);
    }

    // -----------------------------------------------------------------------
    // 464550: guarded car-select action.
    // -----------------------------------------------------------------------
    fn model_464550(v9: i32, v10: i32, log: &mut Vec<String>) -> i32 {
        log.push(format!("473180(0x68bfd4,0)->{v9}"));
        log.push(format!("473090(0x68bfd4)->{v10}"));
        if v9 >= 0 && v10 > 0 {
            let r = v9.wrapping_add(1) % v10;
            log.push(format!("v9={r}"));
            log.push("4731f0(0x68bfd4,0)".to_string());
            log.push("492550(CAR_SELECT_OBJ3DP1)".to_string());
            log.push("47ee80(obj1)".to_string());
            log.push("byte[obj1+262]=1".to_string());
            log.push("492550(CAR_COLOR_SELECT_P1)".to_string());
            log.push("47ee80(obj2)".to_string());
            log.push("4a6bc0(obj2)".to_string());
        }
        2
    }

    #[test]
    fn r627ii_464550_guard() {
        let mut log = Vec::new();
        assert_eq!(model_464550(5, 3, &mut log), 2);
        assert_eq!(log.len(), 10);
        assert_eq!(log[2], "v9=0");
        assert_eq!(log[3], "4731f0(0x68bfd4,0)");
        assert_eq!(log[4], "492550(CAR_SELECT_OBJ3DP1)");
        assert_eq!(log[7], "492550(CAR_COLOR_SELECT_P1)");
        assert_eq!(log[9], "4a6bc0(obj2)");
        let mut log = Vec::new();
        assert_eq!(model_464550(-1, 3, &mut log), 2);
        assert_eq!(log.len(), 2);
        let mut log = Vec::new();
        assert_eq!(model_464550(0, 0, &mut log), 2);
        assert_eq!(log.len(), 2);
    }

    // -----------------------------------------------------------------------
    // 5136D0: CSV-like counts.
    // -----------------------------------------------------------------------
    fn model_5136d0(buf: &[u8], a3: &mut u32, a4: &mut u32) -> (u8, usize) {
        let n = buf.len();
        if n == 0 {
            *a3 = 0;
            *a4 = 0;
            return (0, 0); // a3 pointer
        }
        *a3 = 1;
        *a4 = 1;
        let mut v6 = 0usize;
        while v6 != n && buf[v6] != R627II_CSV_LF && buf[v6] != R627II_CSV_CR {
            if buf[v6] == R627II_CSV_COMMA {
                *a3 += 1;
            }
            v6 += 1;
        }
        let mut v5 = 0usize;
        loop {
            if buf[v5] == R627II_CSV_LF {
                *a4 += 1;
            }
            v5 += 1;
            if v5 == n {
                break;
            }
        }
        (1, n) // end pointer
    }

    #[test]
    fn r627ii_5136d0_csv_counts() {
        assert_eq!(R627II_CSV_COMMA, b',');
        let cases: [(&[u8], u32, u32, u8, usize); 6] = [
            (b"", 0, 0, 0, 0),
            (b"a,b,c\n1,2\n", 3, 3, 1, 10),
            (b"a,b\r\nc,d\n", 2, 3, 1, 9),
            (b"a,b,c", 3, 1, 1, 5),
            (b",\n,", 2, 2, 1, 3),
            (b"x,y,z\rrest,more\n", 3, 2, 1, 16),
        ];
        for (buf, wa3, wa4, wkind, wend) in cases {
            let mut a3 = 99u32;
            let mut a4 = 99u32;
            let (kind, end) = model_5136d0(buf, &mut a3, &mut a4);
            assert_eq!((a3, a4), (wa3, wa4), "{:?}", buf);
            assert_eq!((kind, end), (wkind, wend), "{:?}", buf);
        }
    }

    // -----------------------------------------------------------------------
    // 5537D0: translate 32-byte records.
    // -----------------------------------------------------------------------
    fn model_5537d0(
        pos: &mut [f32; 3],
        recs: &mut [[f32; 32]],
        count: usize,
        a2: f32,
        a3: f32,
        a4: f32,
    ) -> u32 {
        let dx = a2 - pos[0];
        let dy = a3 - pos[1];
        let dz = a4 - pos[2];
        for rec in recs.iter_mut().take(count) {
            rec[0] += dx;
            rec[1] += dy;
            rec[2] += dz;
        }
        *pos = [a2, a3, a4];
        a4.to_bits()
    }

    #[test]
    fn r627ii_5537d0_translate_records() {
        let mut pos = [10.0f32, 20.0, 30.0];
        let mut recs = [[0.0f32; 32], [0.0f32; 32]];
        recs[0][..4].copy_from_slice(&[1.0, 2.0, 3.0, 9.0]);
        recs[1][..4].copy_from_slice(&[4.0, 5.0, 6.0, 9.0]);
        recs[0][3] = 99.0;
        let r = model_5537d0(&mut pos, &mut recs, 2, 13.0, 18.0, 36.0);
        assert_eq!(r, 36.0f32.to_bits());
        assert_eq!(pos, [13.0, 18.0, 36.0]);
        assert_eq!(&recs[0][..3], &[4.0, 0.0, 9.0]);
        assert_eq!(&recs[1][..3], &[7.0, 3.0, 12.0]);
        assert_eq!(recs[0][3], 99.0);

        // count == 0: only the stored position changes, a4 bits returned.
        let mut pos = [1.0f32, 2.0, 3.0];
        let mut recs = [[5.0f32; 32]];
        let r = model_5537d0(&mut pos, &mut recs, 0, 7.0, 8.0, 9.0);
        assert_eq!(r, 9.0f32.to_bits());
        assert_eq!(pos, [7.0, 8.0, 9.0]);
        assert_eq!(recs[0][0], 5.0);

        // Only the first `count` records are touched.
        let mut pos = [0.0f32; 3];
        let mut recs = [[1.0f32; 32], [1.0f32; 32]];
        model_5537d0(&mut pos, &mut recs, 1, 2.0, 3.0, 4.0);
        assert_eq!(&recs[0][..3], &[3.0, 4.0, 5.0]);
        assert_eq!(&recs[1][..3], &[1.0, 1.0, 1.0]);
    }

    // -----------------------------------------------------------------------
    // 55E070: node alloc.
    // -----------------------------------------------------------------------
    #[derive(Clone, PartialEq, Eq, Debug)]
    struct Node55 {
        f: [u32; 5],
        s: Vec<u8>,
    }

    #[derive(Default)]
    struct Alloc55 {
        g9edb18: u32,
        alloc_ok: bool,
        log: Vec<String>,
    }

    fn model_55e070(name: &[u8], a3: u32, a4: u32, st: &mut Alloc55) -> Option<Node55> {
        if !st.alloc_ok {
            return None;
        }
        st.log.push("545990(0x118)".to_string());
        let v9 = R627II_CALL_55E220;
        let id = st.g9edb18;
        st.g9edb18 = id.wrapping_sub(1);
        st.log.push(format!("55cfe0(9,{a3:#x},{v9:#x},{a4:#x})"));
        st.log.push("55d0d0".to_string());
        Some(Node55 {
            f: [0, id, v9, 0, 0],
            s: name.to_vec(),
        })
    }

    #[test]
    fn r627ii_55e070_alloc_node() {
        assert_eq!(R627II_9EDB18_DUMP, [0xFFFF_FFFF; 7]);
        assert_eq!(R627II_9EDB14_DUMP[0], 0x00B4_0F00);
        assert_eq!(R627II_9EDB14_DUMP[5], 0x00A8_0F00);
        let mut st = Alloc55 {
            g9edb18: R627II_9EDB18_DUMP[0],
            alloc_ok: false,
            log: Vec::new(),
        };
        assert_eq!(model_55e070(b"abc", 1, 2, &mut st), None);
        assert!(st.log.is_empty());
        assert_eq!(st.g9edb18, 0xFFFF_FFFF);

        st.alloc_ok = true;
        let node = model_55e070(b"abc", 0x11, 0x22, &mut st).unwrap();
        assert_eq!(node.f, [0, 0xFFFF_FFFF, 0x0055_E220, 0, 0]);
        assert_eq!(node.s.as_slice(), b"abc".as_slice());
        assert_eq!(st.g9edb18, 0xFFFF_FFFE);
        assert_eq!(
            st.log,
            vec!["545990(0x118)", "55cfe0(9,0x11,0x55e220,0x22)", "55d0d0"]
        );
        let node2 = model_55e070(b"z", 0, 0, &mut st).unwrap();
        assert_eq!(node2.f[1], 0xFFFF_FFFE);
        assert_eq!(st.g9edb18, 0xFFFF_FFFD);
    }

    // -----------------------------------------------------------------------
    // 56C8D0: 64-slot id cache.
    // -----------------------------------------------------------------------
    fn model_56c8d0(
        a1: u32,
        a2: u32,
        tbl: &mut [u32; 64],
        b8: &mut [u8; 256],
        b16: &mut [u8; 256],
    ) -> u8 {
        let mut v4: i32 = -1;
        let mut v5: u32 = 0;
        let mut v6: usize = 0;
        let mut found = a2 == tbl[0];
        if !found {
            loop {
                if v4 == -1 && tbl[v6] == 0 {
                    v4 = v5 as i32;
                }
                v5 += 1;
                v6 += 1;
                if v5 >= 64 {
                    break;
                }
                if a2 == tbl[v6] {
                    found = true;
                    break;
                }
            }
        }
        if found {
            if a1 < 256 {
                let b = (v5 as u8).wrapping_add(1);
                b8[a1 as usize] = b;
                return b;
            }
            if a1 < 0x10000 {
                let b = (v5 as u8).wrapping_add(1);
                b16[(a1 >> 8) as usize] = b;
                return b;
            }
            return v5 as u8;
        }
        if v4 != -1 {
            tbl[v4 as usize] = a2;
            if a1 < 256 {
                b8[a1 as usize] = (v4 + 1) as u8;
                return v5 as u8;
            }
            if a1 < 0x10000 {
                let b = (v4 as u8).wrapping_add(1);
                b16[(a1 >> 8) as usize] = b;
                return b;
            }
        }
        v5 as u8
    }

    #[test]
    fn r627ii_56c8d0_id_cache() {
        assert_eq!(R627II_A11C3C_DUMP, [[0u32; 64]; 7]);
        assert_eq!(R627II_A11D3C_DUMP, [[0u8; 256]; 7]);
        assert_eq!(R627II_A11B3C_DUMP, [[0u8; 256]; 7]);
        let mut tbl = [0u32; 64];
        let mut b8 = [0u8; 256];
        let mut b16 = [0u8; 256];
        // All-zero captured tables: a2 != 0 inserts slot 0. 8-bit path stores
        // slot+1 but returns v5=64; 16-bit path returns slot+1.
        assert_eq!(model_56c8d0(5, 0x1234, &mut tbl, &mut b8, &mut b16), 64);
        assert_eq!(tbl[0], 0x1234);
        assert_eq!(b8[5], 1);
        assert_eq!(b16, [0u8; 256]);
        // Existing a2 at slot 0: found branch returns 1 for both paths.
        assert_eq!(model_56c8d0(0x1234, 0x1234, &mut tbl, &mut b8, &mut b16), 1);
        assert_eq!(b16[0x12], 1);
        assert_eq!(model_56c8d0(7, 0x1234, &mut tbl, &mut b8, &mut b16), 1);
        assert_eq!(b8[7], 1);
        // a1 >= 0x10000: found at slot 0 returns v5=0, no byte store.
        assert_eq!(
            model_56c8d0(0x12345, 0x1234, &mut tbl, &mut b8, &mut b16),
            0
        );
        // a2 == table[0] == 0 (captured all-zero state) matches slot 0.
        let mut tbl0 = [0u32; 64];
        let mut b8z = [0u8; 256];
        let mut b16z = [0u8; 256];
        assert_eq!(model_56c8d0(7, 0, &mut tbl0, &mut b8z, &mut b16z), 1);
        assert_eq!(b8z[7], 1);
        assert_eq!(tbl0, [0u32; 64]);

        // Partially filled table: found at slot 2 returns 3.
        let mut tbl = [0u32; 64];
        tbl[0] = 10;
        tbl[1] = 20;
        tbl[2] = 30;
        let mut b8 = [0u8; 256];
        let mut b16 = [0u8; 256];
        assert_eq!(model_56c8d0(0x500, 30, &mut tbl, &mut b8, &mut b16), 3);
        assert_eq!(b16[5], 3);
        assert_eq!(model_56c8d0(3, 30, &mut tbl, &mut b8, &mut b16), 3);
        assert_eq!(b8[3], 3);
        // Insert at first empty slot 3: 8-bit returns 64; 16-bit returns 4.
        assert_eq!(model_56c8d0(4, 40, &mut tbl, &mut b8, &mut b16), 64);
        assert_eq!(tbl[3], 40);
        assert_eq!(b8[4], 4);
        assert_eq!(model_56c8d0(0x500, 41, &mut tbl, &mut b8, &mut b16), 5);
        assert_eq!(tbl[4], 41);
        assert_eq!(b16[5], 5);

        // Full table with no match: v4 stays -1, returns 64, no writes.
        let mut tbl = [0u32; 64];
        for i in 0..64 {
            tbl[i] = 100 + i as u32;
        }
        let before = tbl;
        let mut b8 = [0u8; 256];
        let mut b16 = [0u8; 256];
        assert_eq!(model_56c8d0(5, 999, &mut tbl, &mut b8, &mut b16), 64);
        assert_eq!(tbl, before);
        assert_eq!(b8, [0u8; 256]);
        assert_eq!(model_56c8d0(5, 100, &mut tbl, &mut b8, &mut b16), 1);
        assert_eq!(b8[5], 1);
    }

    // -----------------------------------------------------------------------
    // 570260: take queued item.
    // -----------------------------------------------------------------------
    #[derive(Clone)]
    struct QItem {
        f: [u32; 5],
        byte7: u8,
        ptr8: u32,
        len9: u32,
    }

    fn model_570260(
        queue: &mut Vec<QItem>,
        a2: &mut [u32; 5],
        a4: &mut u8,
        a3: u32,
        a5: u32,
        log: &mut Vec<String>,
    ) -> i32 {
        let item = match queue.pop() {
            Some(x) => x,
            None => {
                *a4 = 0;
                return 0;
            }
        };
        let mut v8 = (item.len9 as i32).wrapping_sub(1);
        if v8 > a5 as i32 {
            v8 = a5 as i32;
        }
        a2.copy_from_slice(&item.f);
        *a4 = item.byte7;
        if v8 != 0 {
            log.push(format!("548660({:#x},{a3:#x},{v8},{v8})", item.ptr8));
        }
        log.push("56df30(0x70,item)".to_string());
        v8
    }

    #[test]
    fn r627ii_570260_take_item() {
        let mut q = vec![QItem {
            f: [0x11, 0x22, 0x33, 0x44, 0x55],
            byte7: 0xAB,
            ptr8: 0xCAFE,
            len9: 10,
        }];
        let mut a2 = [0u32; 5];
        let mut a4 = 0u8;
        let mut log = Vec::new();
        let r = model_570260(&mut q, &mut a2, &mut a4, 0x777, 4, &mut log);
        assert_eq!(r, 4);
        assert_eq!(a2, [0x11, 0x22, 0x33, 0x44, 0x55]);
        assert_eq!(a4, 0xAB);
        assert_eq!(log, vec!["548660(0xcafe,0x777,4,4)", "56df30(0x70,item)"]);
        assert!(q.is_empty());
        // Empty queue: a4 = 0, return 0, no remove call.
        let mut log = Vec::new();
        assert_eq!(model_570260(&mut q, &mut a2, &mut a4, 0, 4, &mut log), 0);
        assert_eq!(a4, 0);
        assert!(log.is_empty());

        // a5 larger than len9-1 clamps to len9-1; a5 == 0 suppresses 548660.
        let mut q = vec![
            QItem {
                f: [1; 5],
                byte7: 1,
                ptr8: 2,
                len9: 3,
            },
            QItem {
                f: [2; 5],
                byte7: 2,
                ptr8: 3,
                len9: 3,
            },
        ];
        let mut log = Vec::new();
        assert_eq!(model_570260(&mut q, &mut a2, &mut a4, 0, 100, &mut log), 2);
        assert_eq!(a4, 2);
        assert_eq!(log.len(), 2);
        let mut log = Vec::new();
        assert_eq!(model_570260(&mut q, &mut a2, &mut a4, 0, 0, &mut log), 0);
        assert_eq!(a4, 1);
        assert_eq!(log, vec!["56df30(0x70,item)"]);
    }

    // -----------------------------------------------------------------------
    // 5720D0: timer defaults + table selection.
    // -----------------------------------------------------------------------
    fn model_5720d0(
        a1: u8,
        a2: Option<&mut [u16; 32]>,
        g397c: &mut u32,
        log: &mut Vec<u32>,
    ) -> u32 {
        let v2 = *g397c;
        let table: &[u32; 8] = if a1 != 0 {
            &R627II_5C7A14_DUMP[0]
        } else {
            &R627II_5C79F8_DUMP[0]
        };
        if let Some(obj) = a2 {
            if obj[23] == 0 {
                obj[23] = (v2 / R627II_TIMER_DIV_30) as u16;
            }
            if obj[24] == 0 {
                obj[24] = (v2 / R627II_TIMER_DIV_15) as u16;
            }
            if obj[25] == 0 {
                obj[25] = (v2 / R627II_TIMER_DIV_15) as u16;
            }
            obj[22] = 0;
        }
        *g397c = v2;
        log.push(table[0]);
        log.push(table[7]);
        0x0055_7390
    }

    #[test]
    fn r627ii_5720d0_defaults_and_table() {
        assert_eq!(R627II_5C397C_DUMP, [128; 7]);
        assert_eq!(R627II_5C57A4_DUMP, [0x0055_77B0; 7]);
        for d in &R627II_5C79F8_DUMP {
            assert_eq!(*d, R627II_5C79F8_DUMP[0]);
        }
        for d in &R627II_5C7A14_DUMP {
            assert_eq!(*d, R627II_5C7A14_DUMP[0]);
        }
        assert_eq!(R627II_5C79F8_DUMP[0][0], 5);
        assert_eq!(R627II_5C7A14_DUMP[0][7], 0x0057_7BE0);
        let mut g = R627II_5C397C_DUMP[0];
        let mut obj = [0u16; 32];
        let mut log = Vec::new();
        assert_eq!(
            model_5720d0(0, Some(&mut obj), &mut g, &mut log),
            R627II_CALL_557390
        );
        assert_eq!(obj[23], 4); // 128 / 30
        assert_eq!(obj[24], 8); // 128 / 15
        assert_eq!(obj[25], 8);
        assert_eq!(obj[22], 0);
        assert_eq!(g, 128);
        assert_eq!(log, vec![5, 0]);

        let mut g = R627II_5C397C_DUMP[0];
        let mut obj = [0u16; 32];
        obj[23] = 7;
        obj[25] = 9;
        obj[22] = 0xAAAA;
        let mut log = Vec::new();
        model_5720d0(1, Some(&mut obj), &mut g, &mut log);
        assert_eq!(obj[23], 7);
        assert_eq!(obj[24], 8);
        assert_eq!(obj[25], 9);
        assert_eq!(obj[22], 0);
        assert_eq!(log, vec![0, 0x0057_7BE0]);

        let mut g = 90;
        let mut obj = [0u16; 32];
        let mut log = Vec::new();
        model_5720d0(0, Some(&mut obj), &mut g, &mut log);
        assert_eq!((obj[23], obj[24], obj[25]), (3, 6, 6));
        assert_eq!(g, 90);
        // Null a2: no defaults, still tail-calls.
        let mut g = 128;
        let mut log = Vec::new();
        model_5720d0(0, None, &mut g, &mut log);
        assert_eq!(g, 128);
        assert_eq!(log, vec![5, 0]);
    }

    // -----------------------------------------------------------------------
    // 587654: cursor read with zero fill.
    // -----------------------------------------------------------------------
    #[derive(Clone)]
    struct Cursor {
        base: Vec<u8>,
        pos: u32,
        limit: u32,
        shift: u8,
    }

    fn model_587654(c: &mut Cursor, a2: u32, dst: &mut [u8]) -> i32 {
        if c.pos >= c.limit {
            return -1;
        }
        let v4 = c.pos;
        let v5 = c.limit;
        c.pos = v4.wrapping_add(a2);
        let sh = c.shift as u32;
        if v4.wrapping_add(a2) < v5 {
            let n = (a2 << sh) as usize;
            let src = (v4 << sh) as usize;
            dst[..n].copy_from_slice(&c.base[src..src + n]);
        } else {
            let keep = v5 - v4;
            let n1 = (keep << sh) as usize;
            let src = (v4 << sh) as usize;
            dst[..n1].copy_from_slice(&c.base[src..src + n1]);
            let n2 = ((a2 - keep) << sh) as usize;
            for b in &mut dst[n1..n1 + n2] {
                *b = 0;
            }
        }
        1
    }

    #[test]
    fn r627ii_587654_read_cursor() {
        let base: Vec<u8> = (0u8..64).collect();
        let mut c = Cursor {
            base: base.clone(),
            pos: 2,
            limit: 16,
            shift: 2,
        };
        let mut dst = [0xEEu8; 32];
        assert_eq!(model_587654(&mut c, 3, &mut dst), 1);
        assert_eq!(c.pos, 5);
        assert_eq!(&dst[..12], &base[8..20]);
        assert_eq!(dst[12], 0xEE);

        // Crosses the limit: copy remainder, zero-fill the rest.
        let mut c = Cursor {
            base: base.clone(),
            pos: 14,
            limit: 16,
            shift: 2,
        };
        let mut dst = [0xEEu8; 32];
        assert_eq!(model_587654(&mut c, 4, &mut dst), 1);
        assert_eq!(c.pos, 18);
        assert_eq!(&dst[..8], &base[56..64]);
        assert_eq!(&dst[8..16], &[0u8; 8]);
        assert_eq!(dst[16], 0xEE);

        // pos == limit -> -1 and no mutation.
        let mut c = Cursor {
            base: base.clone(),
            pos: 16,
            limit: 16,
            shift: 2,
        };
        let mut dst = [0xEEu8; 32];
        assert_eq!(model_587654(&mut c, 4, &mut dst), -1);
        assert_eq!(c.pos, 16);
        assert_eq!(dst, [0xEEu8; 32]);

        // Exact end (v4 + a2 == limit) takes the else branch, zero fill of 0.
        let mut c = Cursor {
            base: base.clone(),
            pos: 15,
            limit: 16,
            shift: 2,
        };
        let mut dst = [0xEEu8; 32];
        assert_eq!(model_587654(&mut c, 1, &mut dst), 1);
        assert_eq!(c.pos, 16);
        assert_eq!(&dst[..4], &base[60..64]);
        assert_eq!(dst[4], 0xEE);

        // shift 0: byte units, zero fill.
        let mut c = Cursor {
            base: vec![1, 2, 3],
            pos: 1,
            limit: 3,
            shift: 0,
        };
        let mut dst = [0xEEu8; 8];
        assert_eq!(model_587654(&mut c, 5, &mut dst), 1);
        assert_eq!(c.pos, 6);
        assert_eq!(&dst[..2], &[2, 3]);
        assert_eq!(&dst[2..5], &[0, 0, 0]);
        assert_eq!(dst[5], 0xEE);

        // a2 == 0: copies nothing, returns 1, position unchanged.
        let mut c = Cursor {
            base: vec![1, 2, 3],
            pos: 1,
            limit: 3,
            shift: 0,
        };
        let mut dst = [0xEEu8; 8];
        assert_eq!(model_587654(&mut c, 0, &mut dst), 1);
        assert_eq!(c.pos, 1);
        assert_eq!(dst, [0xEEu8; 8]);
    }

    // -----------------------------------------------------------------------
    // 465AD0: SGGE flag update.
    // -----------------------------------------------------------------------
    fn model_465ad0(
        found: bool,
        byte8: &mut u8,
        g4808: &mut u32,
        g06b0: u32,
        g4b80: u32,
        mut score: impl FnMut(u32, u32) -> i32,
        log: &mut Vec<String>,
    ) -> u32 {
        if found {
            *byte8 |= 0x81;
            let mut v3 = true;
            let mut i = 1u32;
            while i < g06b0 {
                let s = score(g4b80, i);
                if s > 2 || s < 0 {
                    v3 = false;
                    break;
                }
                i += 1;
            }
            log.push(format!("i={i}"));
            if *g4808 != 0 || v3 {
                *byte8 &= 0x7E;
                *g4808 = 1;
            }
        }
        0
    }

    #[test]
    fn r627ii_465ad0_sgge_flag() {
        assert_eq!(R627II_5B06B0_DUMP, [0xB; 7]);
        assert_eq!(R627II_7C4B80_DUMP, [1; 7]);
        assert_eq!(R627II_7C4808_DUMP, [0; 7]);
        let g06b0 = R627II_5B06B0_DUMP[0];
        let g4b80 = R627II_7C4B80_DUMP[0];

        // All 10 scores (i = 1..=10) <= 2 -> v3 = true -> clear 0x81.
        let mut byte8 = 0x00u8;
        let mut g4808 = R627II_7C4808_DUMP[0];
        let mut seen = Vec::new();
        let mut log = Vec::new();
        assert_eq!(
            model_465ad0(
                true,
                &mut byte8,
                &mut g4808,
                g06b0,
                g4b80,
                |base, i| {
                    assert_eq!(base, 1);
                    seen.push(i);
                    2
                },
                &mut log
            ),
            0
        );
        assert_eq!(seen, (1..=10).collect::<Vec<u32>>());
        assert_eq!(byte8, 0x00);
        assert_eq!(g4808, 1);
        assert_eq!(log, vec!["i=11"]);

        // Byte 0xFF: |=0x81 stays 0xFF, then &=0x7E -> 0x7E.
        let mut byte8 = 0xFFu8;
        let mut g4808 = 0;
        let mut log = Vec::new();
        model_465ad0(
            true,
            &mut byte8,
            &mut g4808,
            g06b0,
            g4b80,
            |_, _| 0,
            &mut log,
        );
        assert_eq!(byte8, 0x7E);
        assert_eq!(g4808, 1);

        // Score > 2 at i=5 -> v3 false, flag was 0 -> no clear, byte stays 0x81.
        let mut byte8 = 0x00u8;
        let mut g4808 = 0;
        let mut seen = Vec::new();
        let mut log = Vec::new();
        model_465ad0(
            true,
            &mut byte8,
            &mut g4808,
            g06b0,
            g4b80,
            |_, i| {
                seen.push(i);
                if i == 5 {
                    3
                } else {
                    1
                }
            },
            &mut log,
        );
        assert_eq!(seen, vec![1, 2, 3, 4, 5]);
        assert_eq!(byte8, 0x81);
        assert_eq!(g4808, 0);
        assert_eq!(log, vec!["i=5"]);

        // Negative score also fails; g7c4808 != 0 forces the clear anyway.
        let mut byte8 = 0x00u8;
        let mut g4808 = 1;
        let mut seen = Vec::new();
        let mut log = Vec::new();
        model_465ad0(
            true,
            &mut byte8,
            &mut g4808,
            g06b0,
            g4b80,
            |_, i| {
                seen.push(i);
                if i == 2 {
                    -1
                } else {
                    0
                }
            },
            &mut log,
        );
        assert_eq!(seen, vec![1, 2]);
        assert_eq!(byte8, 0x00); // 0x81 & 0x7E
        assert_eq!(g4808, 1);

        // No SGGE object: nothing changes.
        let mut byte8 = 0x55u8;
        let mut g4808 = 0;
        let mut log = Vec::new();
        model_465ad0(
            false,
            &mut byte8,
            &mut g4808,
            g06b0,
            g4b80,
            |_, _| panic!(),
            &mut log,
        );
        assert_eq!(byte8, 0x55);
        assert_eq!(g4808, 0);
        assert!(log.is_empty());
    }
}
