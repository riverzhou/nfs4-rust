//! Round 627 Batch IG -- dump-numeric alignment of 26 functions (139..151 B).
//!
//! Evidence is limited to the decompiled bodies, the disassembly of the exact
//! pinned byte ranges, and the seven sparse, ranges-mapped dumps loaded through
//! `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea, size)`,
//! never raw VA indexing). Every one of the 26 code ranges is byte-identical in
//! 7/7 dumps (total 3753 bytes). All targets have `callers=0`, so the models
//! below are driven by the dumped globals/immediates and by synthetic inputs;
//! external callees are represented by closures.
//!
//! Groups:
//! * 2 x 139 B: `55CE20` (name filter + 54BE60/567A60 lookup), `5777B0`
//!   (refill counter + vtable probe + 56E5E0/576DA0 state machine).
//! * 2 x 140 B: `487050` (six window-slot ids + 548660 reset), `4AF1B0`
//!   (text layout fields from 49F240).
//! * 4 x 141 B: `47CEB0` (4819F0 dispatch), `54E890` (bsearch handler or
//!   DefWindowProcA), `568DD0` (word-LUT byte unpack), `587B80` (ring copy).
//! * 3 x 142 B: `432070` (size+alloc+serialize), `568A50` (64-bit arithmetic
//!   shift), `56DB90` (flag-driven RGB24 -> 8 x 3-byte slots).
//! * 2 x 144 B: `41EBC0` (frame index modulo), `5681EE` (x87 2-lane outer
//!   accumulate).
//! * 1 x 145 B: `5450DE` (alloc-trace wrapper, rdtsc stamp).
//! * 5 x 146 B: `4A80C0` (27 x 534620 ramp lookups), `4BFCC0` (table lookup +
//!   46EB20), `55B8A0` (resume/show window), `55C8A0` (RGB24 -> 4-byte table),
//!   `57B36E` (x87 even/odd lane accumulate).
//! * 2 x 147 B: `48CFA0` (mode-dependent 40-byte copy + 48B890), `4A1020`
//!   (4819F0 + 16-byte table dispatch).
//! * 1 x 148 B: `52CD80` (stream open / error message).
//! * 1 x 149 B: `515270` (word or string comparator).
//! * 1 x 150 B: `4958D0` (4819F0 dispatch variant).
//! * 2 x 150 B: `57A02D` (MMX pmulhw/paddsw accumulate).
//! * 1 x 151 B: `45E4C0` (45E560/54D640/54D950/54D990/54D940 probe).

#![allow(dead_code)]

pub const R627IG_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R627IG_NAMES: [&str; 26] = [
    "sub_55CE20",
    "sub_5777B0",
    "sub_487050",
    "sub_4AF1B0",
    "sub_47CEB0",
    "sub_54E890",
    "sub_568DD0",
    "sub_587B80",
    "sub_432070",
    "sub_568A50",
    "sub_56DB90",
    "sub_41EBC0",
    "sub_5681EE",
    "sub_5450DE",
    "sub_4A80C0",
    "sub_4BFCC0",
    "sub_55B8A0",
    "sub_55C8A0",
    "sub_57B36E",
    "sub_48CFA0",
    "sub_4A1020",
    "sub_52CD80",
    "sub_515270",
    "sub_4958D0",
    "sub_57A02D",
    "sub_45E4C0",
];

pub const R627IG_EAS: [u32; 26] = [
    0x0055_CE20,
    0x0057_77B0,
    0x0048_7050,
    0x004A_F1B0,
    0x0047_CEB0,
    0x0054_E890,
    0x0056_8DD0,
    0x0058_7B80,
    0x0043_2070,
    0x0056_8A50,
    0x0056_DB90,
    0x0041_EBC0,
    0x0056_81EE,
    0x0054_50DE,
    0x004A_80C0,
    0x004B_FCC0,
    0x0055_B8A0,
    0x0055_C8A0,
    0x0057_B36E,
    0x0048_CFA0,
    0x004A_1020,
    0x0052_CD80,
    0x0051_5270,
    0x0049_58D0,
    0x0057_A02D,
    0x0045_E4C0,
];

pub const R627IG_SIZES: [u16; 26] = [
    139, 139, 140, 140, 141, 141, 141, 141, 142, 142, 142, 144, 144, 145, 146, 146, 146, 146, 146,
    147, 147, 148, 149, 150, 150, 151,
];

pub const R627IG_CODE_SHA256: [&str; 26] = [
    "47be0cffebc5b3c3a105bcd7c21d8d2fce23fc11eebcac9284bafedfaa1b1f4c",
    "ec3add51b077bbaf458d3a4b6f9a7b1c01e43b96e27a71e40da6b8a0face7003",
    "850d1623d9d34ad90864a389988df9152b066b6e836becd1104fbf52b595f058",
    "768179ad3b9130973259f0254025749bf2fb2e84776a2f39740e032e43e5b117",
    "c19df284a2239ec9e10fb3f3e02c5320d6e9793b6b780ad2f20be99edb44c939",
    "a3c34c43c76e70d61b4c396045d944cdafde77ac9a03716e3ac83c97b2d49681",
    "0fe48f56462f5f8ca16cd5510ef36e0308a41d77ebc2f0e0c71b2815f42a3cfc",
    "ce0230d87d0bc3d2c45b6848531c2f7413740775439eb59cc079da7737369844",
    "30162f738e09426e56921ed971084eb58aa3c67d322a5590e33369abd6155713",
    "a8b21e38cfc7c52e661804ccbcaa9aa60ce132de039455df7c0aea2ee0c0de4a",
    "45b9b285c19444d03fa0edc72af17d8979dc2b8d712e8ad893f63277ab776cc9",
    "de22bacbaa4422967b25a6af394f84ae70a4e35f1cc572ee607dd9673b31a39a",
    "46d569d5ecd28c08666204475c0119be3931d505bfc7d34186b35bc4dfb398de",
    "6cec6d354fe63f2949302ef50dba3f0f408f68d8e6cc7444af411fd3bcf2fd64",
    "6c4c9e0a50406d21180895726a2a6a63dbb2697f4a51ce854bfbaea2ceac9230",
    "11a212212283e6cbc9fbfc2ac6de86a031df8fb5b7fb8d32b0e26d818b424e13",
    "fa5e306dd7d07da642df4c5dace545df81e73fb56e0f6b5e1c8cac278d996a03",
    "abcfcf5e004a179a7c1d3867ee018321d63077e008d4650d931336a459278f6d",
    "8ad176fa63900be4ba3929e308a64438764d675f37b5d224949cc53a8caf8acf",
    "0d8d71f4eee75d23398e2c8011190457e8cd3e58e2356240e013a7ab00bc5b8d",
    "36edc9adb8b6478c449569e9ec9ffef59b9e36a955ac9c67d14d3602e8bd21c4",
    "8c9530d78d302879905a675909c02f5f2c7d87ee40ddc4e7b6c0d4939af734d5",
    "cbf72f0b3e42bdf1670ca924c1d88055b981d49e6955095235ad8e81551d9241",
    "83ce9f4a86f5f7e51c504219aa6542585cc1feb2924d9180d37f2342cc056ee2",
    "4c3fd29590fc0ad103b751e2c2276cce5f8999fd15e820451e236923e266f46a",
    "8565a1837924df2e54de6a6949fcc506267053e7c8ac09817906d0a12b8176f4",
];

pub const R627IG_CODE_FNV64: [u64; 26] = [
    0xF091_3064_29BD_D628,
    0xC669_D37F_7800_6AFE,
    0x6A6F_B5EE_3760_FF97,
    0x7C01_B691_5A75_178A,
    0x8555_3887_91FC_FED1,
    0xD078_22B7_46F9_4B26,
    0xE986_265A_470B_E39B,
    0x97D0_BBDE_33AA_3E32,
    0xBF7C_69D4_11F7_68F3,
    0xF8ED_BCDD_7829_91C2,
    0xD7B2_F5CA_0793_3C06,
    0x9702_E434_D00F_54DE,
    0x5379_F527_A623_AC77,
    0x78F5_E997_972A_9ADC,
    0x1A44_B539_0340_6DCE,
    0x2EDA_9585_1B61_158F,
    0x9A25_58D2_C9C7_E4CD,
    0x150F_8B61_35CB_81E6,
    0x508F_4279_1FB5_3867,
    0x039B_86E3_EBA4_2239,
    0x5BBE_1150_6E20_BF68,
    0x0F72_CF35_4C89_0F1B,
    0xBC45_94B5_1760_22DD,
    0x2F8F_EA42_FB40_9474,
    0x50B6_2E4F_025E_E0F4,
    0xF49B_EA40_6AA8_3887,
];

/// All 26 bodies are identical in 7/7 dumps (`kit.code_pin(...).same`).
pub const R627IG_CODE_SAME: [bool; 26] = [true; 26];

pub const R627IG_TOTAL_BYTES: u32 = 3753;

// ---------------------------------------------------------------------------
// Dumped globals / tables (index order = R627IG_DUMPS).
// ---------------------------------------------------------------------------

/// `dword_729284`: 1 in six captures, 0 in `dialog` (index 5).
pub const R627IG_487050_G729284: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];

/// The six window-slot pointers `5B7654/5B7670/5B768C/5B76A8/5B76C4/5B76E0`.
/// Stride 0x118; `dialog` capture relocates the heap by +0x30000.
pub const R627IG_487050_SLOTS: [[u32; 6]; 7] = [
    [
        0x0069_4894,
        0x0069_49AC,
        0x0069_4AC4,
        0x0069_4BDC,
        0x0069_4CF4,
        0x0069_4E0C,
    ],
    [
        0x0069_4894,
        0x0069_49AC,
        0x0069_4AC4,
        0x0069_4BDC,
        0x0069_4CF4,
        0x0069_4E0C,
    ],
    [
        0x0069_4894,
        0x0069_49AC,
        0x0069_4AC4,
        0x0069_4BDC,
        0x0069_4CF4,
        0x0069_4E0C,
    ],
    [
        0x0069_4894,
        0x0069_49AC,
        0x0069_4AC4,
        0x0069_4BDC,
        0x0069_4CF4,
        0x0069_4E0C,
    ],
    [
        0x0069_4894,
        0x0069_49AC,
        0x0069_4AC4,
        0x0069_4BDC,
        0x0069_4CF4,
        0x0069_4E0C,
    ],
    [
        0x006C_9094,
        0x006C_91AC,
        0x006C_92C4,
        0x006C_93DC,
        0x006C_94F4,
        0x006C_960C,
    ],
    [
        0x0069_4894,
        0x0069_49AC,
        0x0069_4AC4,
        0x0069_4BDC,
        0x0069_4CF4,
        0x0069_4E0C,
    ],
];

/// The six `word[slot + 0x5C]` values written by `487050`.
pub const R627IG_487050_SLOT_WORDS: [u16; 6] = [0, 2, 3, 4, 6, 7];

pub const R627IG_487050_7C3ECC: u32 = 0x4B;
pub const R627IG_487050_7274D8: [u32; 7] = [0; 7];
pub const R627IG_487050_7C4708: u32 = 0x64;

/// Bytes `[0x18..0x20)` of the `7274C4` argument record; the first 24 bytes
/// are zero in 7/7 dumps.
pub const R627IG_487050_7274C4_TAIL: [[u32; 2]; 7] = [
    [0x585, 0x320],
    [0x565, 0x320],
    [0x576, 0x320],
    [0x569, 0x320],
    [0x56F, 0x320],
    [0x917, 0x60],
    [0xD44, 0x320],
];

/// `9E90B0` search-key struct: id 2 and pointer 0x54E210 in 7/7 dumps.
pub const R627IG_54E890_KEY: [u32; 2] = [2, 0x0054_E210];
pub const R627IG_54E890_5C431C: [u32; 7] = [0x1D; 7];
pub const R627IG_54E890_9ED650: [u32; 7] = [0; 7];

/// `568DD0`: the 256-word table at `A1173C` is zero in all seven captures;
/// the word immediately before it (`A1173A`) is 0xFFFF in all seven.
pub const R627IG_568DD0_A1173C_NONZERO: [u16; 7] = [0; 7];
pub const R627IG_568DD0_PREV_WORD: u16 = 0xFFFF;
pub const R627IG_568DD0_LUT_ZERO: [u16; 256] = [0; 256];

/// `432070` passes `eax=0x592850, ebx=0x10` to `545990`; 0x592850 is
/// 0x72662E00 in 7/7 dumps.
pub const R627IG_432070_592850: [u32; 7] = [0x7266_2E00; 7];

/// `4A80C0` copies 10-byte format buffers from `5B8BF8` / `5B8C00`, replaces
/// byte 3 with '0'+i, then calls `534620`; `59804A` is "Star".
pub const R627IG_4A80C0_FMT_H: [u8; 10] = *b"cmh0\0\0\0\0cm";
pub const R627IG_4A80C0_FMT_G: [u8; 10] = *b"cmg0\0\0\0\0<\x81";
pub const R627IG_4A80C0_STAR: [u8; 5] = *b"Star\0";

/// `741480[9]`, `7414A4[9]`, `7414C8` are all zero in 7/7 dumps (19 dwords).
pub const R627IG_4A80C0_ZEROS: [[u32; 19]; 7] = [[0; 19]; 7];

/// `4BFCC0`: `741CC4` and the `741CD4` table are -1 in 7/7 dumps, so the
/// body takes the early return; `7C3E88` first dword is 1.
pub const R627IG_4BFCC0_INDEX: [u32; 7] = [0xFFFF_FFFF; 7];
pub const R627IG_4BFCC0_TABLE: [u32; 7] = [0xFFFF_FFFF; 7];
pub const R627IG_4BFCC0_STR: [u8; 10] = *b"Microsoft\0";
pub const R627IG_4BFCC0_BASE_FIRST: [u32; 7] = [1; 7];

pub const R627IG_55B8A0_5C5A20: [u32; 7] = [0; 7];
pub const R627IG_55B8A0_5C5A24: [u32; 7] = [0; 7];
pub const R627IG_55B8A0_9ED650: [u32; 7] = [0; 7];

/// `9ED650 + 0x458` (`v6[278]`, the HWND slot): non-zero in 7/7 dumps.
pub const R627IG_55B8A0_HWND: [u32; 7] = [
    0x0026_0594,
    0x00ED_0200,
    0x004F_068A,
    0x08F1_05FE,
    0x03AE_074C,
    0x027F_0CEE,
    0x0CEB_0750,
];

/// `A1133C` 4-byte palette records. Normal captures: 0x00000000, 0x1F000000,
/// ... 0xDF000000, 0xFFFFFFFF (255 non-zero). Dialog: 0x00FFFFFF,
/// 0x11FFFFFF, ... 0x77FFFFFF (256 non-zero).
pub const R627IG_55C8A0_NORMAL_FIRST8: [u32; 8] = [
    0x0000_0000,
    0x1F00_0000,
    0x3F00_0000,
    0x5F00_0000,
    0x7F00_0000,
    0x9F00_0000,
    0xBF00_0000,
    0xDF00_0000,
];
pub const R627IG_55C8A0_DIALOG_FIRST8: [u32; 8] = [
    0x00FF_FFFF,
    0x11FF_FFFF,
    0x22FF_FFFF,
    0x33FF_FFFF,
    0x44FF_FFFF,
    0x55FF_FFFF,
    0x66FF_FFFF,
    0x77FF_FFFF,
];
pub const R627IG_55C8A0_NONZERO: [u32; 7] = [255, 255, 255, 255, 255, 256, 255];

/// `48CFA0`: mode flag `728B10` = 0, second arg `728CD0` = 0, and both
/// 40-byte buffers are zero in 7/7 dumps.
pub const R627IG_48CFA0_728B10: [u32; 7] = [0; 7];
pub const R627IG_48CFA0_728CD0: [u32; 7] = [0; 7];
pub const R627IG_48CFA0_SRC: [[u8; 40]; 7] = [[0; 40]; 7];
pub const R627IG_48CFA0_DST: [[u8; 40]; 7] = [[0; 40]; 7];

/// `5B861C + 16*i` and `5B8620 + 16*i` for i=0..3 (7/7 dumps): the pair is
/// (0,5), (3,5), (2,5), (1,5). `7C4BF4` is 0 in 7/7.
pub const R627IG_4A1020_FIELD_A: [u32; 4] = [0, 3, 2, 1];
pub const R627IG_4A1020_FIELD_B: [u32; 4] = [5, 5, 5, 5];
pub const R627IG_4A1020_7C4BF4: [u32; 7] = [0; 7];

/// `59F128` error text passed to `4010E0`.
pub const R627IG_52CD80_MSG: &[u8] = b"STREAM - unable to initiate file open\n";

/// `5450DE`: guard `5C38B4` = 0, counter `5C38B8` = 0xFFFFFFFF, the two
/// 9E690C dwords are 0 in 7/7 dumps.
pub const R627IG_5450DE_5C38B4: [u32; 7] = [0; 7];
pub const R627IG_5450DE_5C38B8: [u32; 7] = [0xFFFF_FFFF; 7];
pub const R627IG_5450DE_9E690C: [u32; 7] = [0; 7];

/// `45E4C0`: `6816E8` = 0, `6816F0` = 0, 16-byte `6816EC` = 0; `593969` is
/// "COLL".
pub const R627IG_45E4C0_6816E8: [u32; 7] = [0; 7];
pub const R627IG_45E4C0_6816F0: [u32; 7] = [0; 7];
pub const R627IG_45E4C0_6816EC: [[u8; 16]; 7] = [[0; 16]; 7];
pub const R627IG_45E4C0_STR: [u8; 5] = *b"COLL\0";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r627ig_code_pins_7_of_7_dumps() {
        assert_eq!(
            R627IG_DUMPS,
            [
                "pairfinal",
                "gstatecheck",
                "gstatecheck2",
                "inputlive",
                "inputlive2",
                "dialog",
                "pause"
            ]
        );
        assert_eq!(R627IG_NAMES.len(), 26);
        assert_eq!(R627IG_EAS.len(), 26);
        assert_eq!(R627IG_SIZES.len(), 26);
        assert_eq!(R627IG_CODE_SHA256.len(), 26);
        assert_eq!(R627IG_CODE_FNV64.len(), 26);
        assert_eq!(R627IG_CODE_SAME, [true; 26]);
        assert_eq!(R627IG_TOTAL_BYTES, 3753);
        let total: u32 = R627IG_SIZES.iter().map(|&s| s as u32).sum();
        assert_eq!(total, R627IG_TOTAL_BYTES);
        assert_eq!(R627IG_SIZES[0], 139);
        assert_eq!(R627IG_SIZES[7], 141);
        assert_eq!(R627IG_SIZES[25], 151);
        assert!(R627IG_SIZES.windows(2).all(|w| w[0] <= w[1]));
        let mut shas: Vec<&str> = R627IG_CODE_SHA256.to_vec();
        shas.sort_unstable();
        shas.dedup();
        assert_eq!(shas.len(), 26);
        let mut fnvs: Vec<u64> = R627IG_CODE_FNV64.to_vec();
        fnvs.sort_unstable();
        fnvs.dedup();
        assert_eq!(fnvs.len(), 26);
        for i in 0..26 {
            assert_eq!(R627IG_CODE_SHA256[i].len(), 64);
            assert!(R627IG_CODE_SHA256[i]
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));
            assert_ne!(R627IG_CODE_FNV64[i], 0);
            assert_eq!(R627IG_NAMES[i].len(), 10);
            assert_eq!(
                R627IG_NAMES[i],
                format!("sub_{:06X}", R627IG_EAS[i] & 0x00FF_FFFF)
            );
        }
    }

    #[test]
    fn r627ig_dump_global_tables() {
        assert_eq!(R627IG_487050_G729284, [1, 1, 1, 1, 1, 0, 1]);
        for (i, slots) in R627IG_487050_SLOTS.iter().enumerate() {
            assert_eq!(slots[0], if i == 5 { 0x006C_9094 } else { 0x0069_4894 });
            for j in 0..5 {
                assert_eq!(slots[j + 1] - slots[j], 0x118);
            }
        }
        assert_eq!(
            R627IG_487050_SLOTS[5],
            [
                0x006C_9094,
                0x006C_91AC,
                0x006C_92C4,
                0x006C_93DC,
                0x006C_94F4,
                0x006C_960C
            ]
        );
        assert_eq!(R627IG_487050_SLOT_WORDS, [0, 2, 3, 4, 6, 7]);
        assert_eq!(R627IG_487050_7C3ECC, 0x4B);
        assert_eq!(R627IG_487050_7274D8, [0; 7]);
        assert_eq!(R627IG_487050_7C4708, 0x64);
        assert_eq!(
            R627IG_487050_7274C4_TAIL,
            [
                [0x585, 0x320],
                [0x565, 0x320],
                [0x576, 0x320],
                [0x569, 0x320],
                [0x56F, 0x320],
                [0x917, 0x60],
                [0xD44, 0x320]
            ]
        );

        assert_eq!(R627IG_54E890_KEY, [2, 0x0054_E210]);
        assert_eq!(R627IG_54E890_5C431C, [0x1D; 7]);
        assert_eq!(R627IG_54E890_9ED650, [0; 7]);

        assert_eq!(R627IG_568DD0_A1173C_NONZERO, [0; 7]);
        assert_eq!(R627IG_568DD0_PREV_WORD, 0xFFFF);
        assert_eq!(R627IG_568DD0_LUT_ZERO, [0u16; 256]);

        assert_eq!(R627IG_432070_592850, [0x7266_2E00; 7]);

        assert_eq!(&R627IG_4A80C0_FMT_H[..4], b"cmh0");
        assert_eq!(&R627IG_4A80C0_FMT_G[..4], b"cmg0");
        assert_eq!(R627IG_4A80C0_FMT_H[4], 0);
        assert_eq!(R627IG_4A80C0_FMT_G[4], 0);
        assert_eq!(R627IG_4A80C0_STAR, *b"Star\0");
        assert_eq!(R627IG_4A80C0_ZEROS, [[0u32; 19]; 7]);

        assert_eq!(R627IG_4BFCC0_INDEX, [0xFFFF_FFFF; 7]);
        assert_eq!(R627IG_4BFCC0_TABLE, [0xFFFF_FFFF; 7]);
        assert_eq!(R627IG_4BFCC0_STR, *b"Microsoft\0");
        assert_eq!(R627IG_4BFCC0_BASE_FIRST, [1; 7]);

        assert_eq!(R627IG_55B8A0_5C5A20, [0; 7]);
        assert_eq!(R627IG_55B8A0_5C5A24, [0; 7]);
        assert_eq!(R627IG_55B8A0_9ED650, [0; 7]);
        assert_eq!(
            R627IG_55B8A0_HWND,
            [
                0x0026_0594,
                0x00ED_0200,
                0x004F_068A,
                0x08F1_05FE,
                0x03AE_074C,
                0x027F_0CEE,
                0x0CEB_0750
            ]
        );
        assert!(R627IG_55B8A0_HWND.iter().all(|&h| h != 0));

        assert_eq!(R627IG_55C8A0_NORMAL_FIRST8[0], 0);
        assert_eq!(R627IG_55C8A0_NORMAL_FIRST8[1], 0x1F00_0000);
        assert_eq!(R627IG_55C8A0_NORMAL_FIRST8[7], 0xDF00_0000);
        assert_eq!(R627IG_55C8A0_DIALOG_FIRST8[0], 0x00FF_FFFF);
        assert_eq!(R627IG_55C8A0_DIALOG_FIRST8[7], 0x77FF_FFFF);
        assert_eq!(R627IG_55C8A0_NONZERO, [255, 255, 255, 255, 255, 256, 255]);

        assert_eq!(R627IG_48CFA0_728B10, [0; 7]);
        assert_eq!(R627IG_48CFA0_728CD0, [0; 7]);
        assert_eq!(R627IG_48CFA0_SRC, [[0u8; 40]; 7]);
        assert_eq!(R627IG_48CFA0_DST, [[0u8; 40]; 7]);

        assert_eq!(R627IG_4A1020_FIELD_A, [0, 3, 2, 1]);
        assert_eq!(R627IG_4A1020_FIELD_B, [5, 5, 5, 5]);
        assert_eq!(R627IG_4A1020_7C4BF4, [0; 7]);

        assert_eq!(
            R627IG_52CD80_MSG,
            b"STREAM - unable to initiate file open\n".as_slice()
        );

        assert_eq!(R627IG_5450DE_5C38B4, [0; 7]);
        assert_eq!(R627IG_5450DE_5C38B8, [0xFFFF_FFFF; 7]);
        assert_eq!(R627IG_5450DE_9E690C, [0; 7]);

        assert_eq!(R627IG_45E4C0_6816E8, [0; 7]);
        assert_eq!(R627IG_45E4C0_6816F0, [0; 7]);
        assert_eq!(R627IG_45E4C0_6816EC, [[0u8; 16]; 7]);
        assert_eq!(R627IG_45E4C0_STR, *b"COLL\0");
    }

    // ---- 55CE20 ---------------------------------------------------------

    fn model_55ce20(
        empty_name: bool,
        name_equal: bool,
        resolve: impl FnOnce() -> bool,
        finalize: impl FnOnce() -> u32,
        out12: &mut u32,
        log: &mut Vec<String>,
    ) -> i32 {
        let v4 = if empty_name { 1 } else { 0 };
        if !empty_name && !name_equal {
            return 1;
        }
        log.push("54be60".to_string());
        if !resolve() {
            return v4;
        }
        *out12 = finalize();
        0
    }

    #[test]
    fn r627ig_55ce20_name_filter_and_lookup() {
        assert_eq!(R627IG_EAS[0], 0x0055_CE20);
        let mut out = 0;
        let mut log = Vec::new();
        // empty name, resolver fails -> returns v4 == 1.
        let r = model_55ce20(true, false, || false, || 0xAA, &mut out, &mut log);
        assert_eq!(r, 1);
        assert_eq!(out, 0);
        assert_eq!(log, ["54be60"]);
        // empty name, resolver succeeds -> writes +0xC via 567A60, returns 0.
        let mut log = Vec::new();
        let r = model_55ce20(true, false, || true, || 0xCAFE, &mut out, &mut log);
        assert_eq!(r, 0);
        assert_eq!(out, 0xCAFE);
        // non-empty name mismatch returns 1 without touching 54BE60.
        let mut log = Vec::new();
        let r = model_55ce20(
            false,
            false,
            || panic!("unreachable"),
            || 0,
            &mut out,
            &mut log,
        );
        assert_eq!(r, 1);
        assert!(log.is_empty());
        // non-empty equal name, resolver fails -> returns 0 (v4 == 0).
        let mut log = Vec::new();
        let r = model_55ce20(false, true, || false, || 0, &mut out, &mut log);
        assert_eq!(r, 0);
        assert_eq!(log, ["54be60"]);
        // non-empty equal name, resolver succeeds -> returns 0 and sets +0xC.
        let mut log = Vec::new();
        let r = model_55ce20(false, true, || true, || 0xBEEF, &mut out, &mut log);
        assert_eq!(r, 0);
        assert_eq!(out, 0xBEEF);
        assert_eq!(log, ["54be60"]);
        // disassembly immediates: field offsets +0x10 (base), +0x14 (name),
        // +4/+8/+0xC on the output record; calls 54A970/54BE60/567A60.
        assert_eq!(R627IG_SIZES[0], 139);
    }

    // ---- 5777B0 ---------------------------------------------------------

    #[derive(Clone)]
    struct S5777 {
        a1_count: i32,
        a1_cb: u32,
        v3: u32,
        v3_28: i32,
        v3_34: i32,
        v3_vtable_probe: bool,
    }

    fn model_5777b0(
        a1: &mut S5777,
        mut refill: impl FnMut(u32) -> i32,
        mut probe: impl FnMut(u32) -> bool,
        log: &mut Vec<String>,
    ) -> i32 {
        let v3 = a1.v3;
        a1.a1_count -= 1;
        if a1.a1_count == 0 {
            a1.a1_count = refill(a1.a1_cb);
            log.push(format!("refill({:#x})->{}", a1.a1_cb, a1.a1_count));
        }
        if a1.a1_count == 0 || !probe(v3) {
            log.push(format!("576f20({v3:#x})"));
            return 1;
        }
        a1.v3_34 += 1;
        log.push(format!("56e5e0({:#x},0x5771d0,{})", v3 + 0x54, a1.v3_34));
        let old = a1.v3_28;
        a1.v3_28 = old - 1;
        if old > 0 {
            return 1;
        }
        log.push(format!("576da0({v3:#x},0xfb)"));
        1
    }

    #[test]
    fn r627ig_5777b0_refill_probe_and_release() {
        assert_eq!(R627IG_EAS[1], 0x0057_77B0);
        let base = S5777 {
            a1_count: 2,
            a1_cb: 0x20,
            v3: 0x3000,
            v3_28: 3,
            v3_34: 0,
            v3_vtable_probe: true,
        };
        // count 2 -> 1 (no refill), probe true, counter++, 28: 3 -> 2.
        let mut s = base.clone();
        let mut log = Vec::new();
        let r = model_5777b0(&mut s, |_| panic!("no refill"), |_| true, &mut log);
        assert_eq!(r, 1);
        assert_eq!((s.a1_count, s.v3_28, s.v3_34), (1, 2, 1));
        assert_eq!(log, ["56e5e0(0x3054,0x5771d0,1)"]);
        // count 1 -> 0 triggers refill; refill returns 0 -> 576F20 early out.
        let mut s = base.clone();
        s.a1_count = 1;
        let mut log = Vec::new();
        let r = model_5777b0(&mut s, |_| 0, |_| panic!("probe skipped"), &mut log);
        assert_eq!(r, 1);
        assert_eq!(s.a1_count, 0);
        assert_eq!(log, ["refill(0x20)->0", "576f20(0x3000)"]);
        // refill succeeds but probe returns false -> 576F20, no 56E5E0.
        let mut s = base.clone();
        s.a1_count = 1;
        let mut log = Vec::new();
        let r = model_5777b0(&mut s, |_| 4, |_| false, &mut log);
        assert_eq!(r, 1);
        assert_eq!(s.v3_34, 0);
        assert_eq!(log, ["refill(0x20)->4", "576f20(0x3000)"]);
        // old 28 == 1 -> decrements to 0 and returns before 576DA0.
        let mut s = base.clone();
        s.v3_28 = 1;
        let mut log = Vec::new();
        let r = model_5777b0(&mut s, |_| 0, |_| true, &mut log);
        assert_eq!(r, 1);
        assert_eq!(s.v3_28, 0);
        assert_eq!(log, ["56e5e0(0x3054,0x5771d0,1)"]);
        // old 28 == 0 -> decrements to -1, 576DA0 fires.
        let mut s = base.clone();
        s.v3_28 = 0;
        let mut log = Vec::new();
        let r = model_5777b0(&mut s, |_| 0, |_| true, &mut log);
        assert_eq!(r, 1);
        assert_eq!(s.v3_28, -1);
        assert_eq!(log.len(), 2);
        assert_eq!(R627IG_SIZES[1], 139);
    }

    // ---- 487050 ---------------------------------------------------------

    fn model_487050(
        a1: u32,
        g729284: u32,
        slots: &mut [u16; 6],
        g7274d8: &mut u32,
        log: &mut Vec<String>,
    ) -> i32 {
        if a1 != 0 {
            if g729284 != 0 {
                log.push(format!("49dd00({:#x})", 0.6f32.to_bits()));
            }
            *slots = R627IG_487050_SLOT_WORDS;
            log.push(format!(
                "548660({:#x},{:#x},0x14)",
                0x7C47_08u32, 0x7274_C4u32
            ));
            *g7274d8 = R627IG_487050_7C3ECC;
        }
        0
    }

    #[test]
    fn r627ig_487050_six_slot_ids_and_reset_call() {
        assert_eq!(0.6f32.to_bits(), 0x3F19_999A);
        let mut slots = [0xAAAAu16; 6];
        let mut d8 = 0xFFFFu32;
        let mut log = Vec::new();
        let r = model_487050(1, R627IG_487050_G729284[0], &mut slots, &mut d8, &mut log);
        assert_eq!(r, 0);
        assert_eq!(slots, [0, 2, 3, 4, 6, 7]);
        assert_eq!(d8, 0x4B);
        assert_eq!(
            log,
            ["49dd00(0x3f19999a)", "548660(0x7c4708,0x7274c4,0x14)",]
        );
        // a1 == 0: nothing at all, returns 0.
        let mut slots = [0xAAAAu16; 6];
        let mut d8 = 0xFFFFu32;
        let mut log = Vec::new();
        let r = model_487050(0, 1, &mut slots, &mut d8, &mut log);
        assert_eq!(r, 0);
        assert_eq!(slots, [0xAAAA; 6]);
        assert_eq!(d8, 0xFFFF);
        assert!(log.is_empty());
        // g729284 == 0 (dialog capture): skip 49DD00 only.
        let mut slots = [0u16; 6];
        let mut d8 = 0;
        let mut log = Vec::new();
        let r = model_487050(1, R627IG_487050_G729284[5], &mut slots, &mut d8, &mut log);
        assert_eq!(r, 0);
        assert_eq!(slots, R627IG_487050_SLOT_WORDS);
        assert_eq!(log, ["548660(0x7c4708,0x7274c4,0x14)"]);
        assert_eq!(R627IG_487050_7274D8, [0; 7]);
        assert_eq!(R627IG_487050_7C3ECC, 0x4B);
        assert_eq!(R627IG_487050_7C4708, 0x64);
    }

    // ---- 4AF1B0 ---------------------------------------------------------

    #[derive(Clone)]
    struct S4af1 {
        w0c: u16,
        w0e: u16,
        ptr58: u32,
        byte5e: u8,
        out26: u16,
        out28: u16,
        out2a: u16,
        out2c: u16,
    }

    fn model_4af1b0(s: &S4af1, mut lookup: impl FnMut(u32) -> i32) -> S4af1 {
        let mut o = s.clone();
        let mut v4 = 0i32;
        if s.byte5e != 0 {
            v4 = lookup(s.ptr58) + 10;
        }
        o.out28 = (v4 + s.w0c as i32) as u16;
        o.out26 = s.w0e;
        o.out2c = 29;
        o.out2a = (lookup(s.ptr58) + 19) as u16;
        o
    }

    #[test]
    fn r627ig_4af1b0_text_layout_from_49f240() {
        let base = S4af1 {
            w0c: 0x100,
            w0e: 0x55,
            ptr58: 0x9000,
            byte5e: 1,
            out26: 0,
            out28: 0,
            out2a: 0,
            out2c: 0,
        };
        let mut calls = Vec::new();
        let o = model_4af1b0(&base, |p| {
            calls.push(p);
            7
        });
        assert_eq!(calls, [0x9000, 0x9000]);
        assert_eq!(o.out28, 0x100 + 17);
        assert_eq!(o.out26, 0x55);
        assert_eq!(o.out2c, 29);
        assert_eq!(o.out2a, 26);
        // flag 0: first lookup skipped, +0x28 = w0c, +0x2A still lookup+19.
        let mut b2 = base.clone();
        b2.byte5e = 0;
        let mut calls = Vec::new();
        let o = model_4af1b0(&b2, |p| {
            calls.push(p);
            0x1_0000 + 3
        });
        assert_eq!(calls, [0x9000]);
        assert_eq!(o.out28, 0x100);
        assert_eq!(o.out2a, 0x16);
        assert_eq!(o.out2c, 29);
        // negative lookup result wraps into u16 exactly like the 16-bit store.
        let mut b3 = base.clone();
        b3.byte5e = 1;
        let o = model_4af1b0(&b3, |_| -10);
        assert_eq!(o.out28, 0x100);
        assert_eq!(o.out2a, 9);
        assert_eq!(R627IG_SIZES[3], 140);
    }

    // ---- 47CEB0 ---------------------------------------------------------

    fn model_47ceb0(a1: u32, probe: i32, has_out: bool) -> (i32, Option<u8>) {
        if a1 == 0 {
            return (0, None);
        }
        if a1 <= 1 {
            if probe != 0 {
                let v = if probe == 1 { 1 } else { 0 };
                return (2, if has_out { Some(v) } else { None });
            }
            return (3, if has_out { Some(1) } else { None });
        }
        if a1 != 3 {
            return (0, None);
        }
        (2, if has_out { Some(1) } else { None })
    }

    #[test]
    fn r627ig_47ceb0_4819f0_dispatch() {
        let mut seen = 0;
        for &a1 in &[0u32, 2, 4, 0xFFFF_FFFF] {
            let (r, o) = model_47ceb0(a1, 1, true);
            assert_eq!((r, o), (0, None));
            seen += 1;
        }
        assert_eq!(seen, 4);
        assert_eq!(model_47ceb0(1, 0, true), (3, Some(1)));
        assert_eq!(model_47ceb0(1, 1, true), (2, Some(1)));
        assert_eq!(model_47ceb0(1, 2, true), (2, Some(0)));
        assert_eq!(model_47ceb0(1, -1, true), (2, Some(0)));
        assert_eq!(model_47ceb0(1, 2, false), (2, None));
        assert_eq!(model_47ceb0(1, 0, false), (3, None));
        assert_eq!(model_47ceb0(3, 0, true), (2, Some(1)));
        assert_eq!(model_47ceb0(3, 0, false), (2, None));
        assert_eq!(R627IG_EAS[4], 0x0047_CEB0);
    }

    // ---- 54E890 ---------------------------------------------------------

    fn model_54e890(
        found: bool,
        handler: impl FnOnce() -> (i32, u32),
        def_ret: u32,
        log: &mut Vec<String>,
    ) -> u32 {
        let mut v7 = 0u32;
        let mut v4 = 0i32;
        if found {
            let (ret, val) = handler();
            v4 = ret;
            v7 = val;
        }
        if v4 != 0 {
            return v7;
        }
        log.push("defwindowproc".to_string());
        def_ret
    }

    #[test]
    fn r627ig_54e890_bsearch_handler_or_defwindowproc() {
        assert_eq!(R627IG_54E890_KEY, [2, 0x0054_E210]);
        assert_eq!(R627IG_54E890_5C431C, [0x1D; 7]);
        assert_eq!(R627IG_54E890_9ED650, [0; 7]);
        let mut log = Vec::new();
        // no table hit -> DefWindowProcA, v7[0] was zeroed.
        let r = model_54e890(false, || panic!("no handler"), 0xD0, &mut log);
        assert_eq!(r, 0xD0);
        assert_eq!(log, ["defwindowproc"]);
        // handler returns 0 -> fall through to DefWindowProcA.
        let mut log = Vec::new();
        let r = model_54e890(true, || (0, 0x77), 0xD0, &mut log);
        assert_eq!(r, 0xD0);
        assert_eq!(log, ["defwindowproc"]);
        // handler returns non-zero -> returns v7[0] (its out-param).
        let mut log = Vec::new();
        let r = model_54e890(true, || (1, 0x1234), 0xD0, &mut log);
        assert_eq!(r, 0x1234);
        assert!(log.is_empty());
        // nonzero negative handler result also counts as handled.
        let mut log = Vec::new();
        let r = model_54e890(true, || (-1, 0x99), 0xD0, &mut log);
        assert_eq!(r, 0x99);
        assert!(log.is_empty());
    }

    // ---- 568DD0 ---------------------------------------------------------

    fn model_568dd0(
        src: &[u8],
        count: usize,
        aligned: bool,
        lut: &[u16; 256],
        prev: u16,
    ) -> (Vec<u16>, u8) {
        let hi = |v: u8| -> u16 {
            if v == 0 {
                prev
            } else {
                lut[(v - 1) as usize]
            }
        };
        let mut out = Vec::new();
        let mut pos = 0usize;
        let mut tail = count;
        if aligned && count >= 4 {
            let chunks = count / 4;
            for _ in 0..chunks {
                let b = &src[pos..pos + 4];
                out.push(lut[b[0] as usize]);
                out.push(hi(b[1]));
                out.push(lut[b[2] as usize]);
                out.push(hi(b[3]));
                pos += 4;
                tail -= 4;
            }
        }
        let mut last = 0u16;
        for i in 0..tail {
            let v = lut[src[pos + i] as usize];
            out.push(v);
            last = v;
        }
        let ret = if tail > 0 {
            (last & 0xFF) as u8
        } else if pos + 1 < src.len() {
            src[pos + 1]
        } else {
            0
        };
        (out, ret)
    }

    #[test]
    fn r627ig_568dd0_word_lut_unpack() {
        // Dump state: the 256-word LUT is zero and the preceding word is 0xFFFF.
        let lut = R627IG_568DD0_LUT_ZERO;
        assert_eq!(R627IG_568DD0_PREV_WORD, 0xFFFF);
        let src = [0u8, 0, 0, 0, 7, 9];
        // aligned fast path, count 4: low LUT[0]=0, high = prev 0xFFFF.
        let (out, _) = model_568dd0(&src, 4, true, &lut, 0xFFFF);
        assert_eq!(out, [0x0000, 0xFFFF, 0x0000, 0xFFFF]);
        // count 6: one fast chunk + two scalar tail words (both LUT[7]/LUT[9]=0).
        let (out, ret) = model_568dd0(&src, 6, true, &lut, 0xFFFF);
        assert_eq!(out, [0x0000, 0xFFFF, 0x0000, 0xFFFF, 0, 0]);
        assert_eq!(ret, 0);
        // misaligned destination: every byte goes through the scalar LUT.
        let (out, ret) = model_568dd0(&src, 6, false, &lut, 0xFFFF);
        assert_eq!(out, [0u16; 6]);
        assert_eq!(ret, 0);
        // count < 4 always scalar.
        let (out, _) = model_568dd0(&[0, 0], 2, true, &lut, 0xFFFF);
        assert_eq!(out, [0, 0]);

        // Synthetic LUT: hi(v) == lut[v-1] for v>=1, so consecutive byte
        // pairs (1,2) and (3,4) produce repeated words.
        let mut synth = [0u16; 256];
        for i in 0..256 {
            synth[i] = (i as u16).wrapping_mul(0x0103);
        }
        let (out, _) = model_568dd0(&[1, 2, 3, 4], 4, true, &synth, 0xABCD);
        assert_eq!(out, [synth[1], synth[1], synth[3], synth[3]]);
        assert_eq!(out[0], 0x0103);
        assert_eq!(out[2], 0x0309);
        // v == 0 uses the preceding word; v == 255 uses lut[254].
        let (out, _) = model_568dd0(&[0, 1, 255, 0], 4, true, &synth, 0xABCD);
        assert_eq!(out, [synth[0], synth[0], synth[255], 0xABCD]);
        // count 5 adds one scalar tail word from lut[src[4]].
        let (out, ret) = model_568dd0(&[1, 2, 3, 4, 5], 5, true, &synth, 0xABCD);
        assert_eq!(out.len(), 5);
        assert_eq!(out[4], synth[5]);
        assert_eq!(ret, (synth[5] & 0xFF) as u8);
        // count 0 produces no words and returns 0.
        let (out, ret) = model_568dd0(&[], 0, true, &synth, 0xABCD);
        assert!(out.is_empty());
        assert_eq!(ret, 0);
        assert_eq!(R627IG_EAS[6], 0x0056_8DD0);
    }

    // ---- 587B80 ---------------------------------------------------------

    #[derive(Clone)]
    struct Ring587 {
        base: u32,
        cur: u32,
        start: u32,
        end: u32,
        s10: u8,
        s14: u8,
        mode: u32,
        s1c: u8,
    }

    fn model_587b80(
        st: &mut Ring587,
        mut count: i32,
        mut dst_off: u32,
        log: &mut Vec<String>,
    ) -> i32 {
        while count > 0 {
            let mut v6 = st.end as i32 - st.cur as i32 + 1;
            if count < v6 {
                v6 = count;
            }
            let src = st.base.wrapping_add(st.cur << st.s10);
            let n = (v6 as u32) << st.s1c;
            if st.mode != 0 {
                log.push(format!("565a20(n={n:#x},src={src:#x},dst={dst_off:#x})"));
            } else {
                log.push(format!("5659a0(n={n:#x},src={src:#x},dst={dst_off:#x})"));
            }
            st.cur += v6 as u32;
            dst_off = dst_off.wrapping_add((v6 as u32) << st.s14);
            count -= v6;
            if st.cur > st.end {
                st.cur = st.start;
            }
        }
        1
    }

    #[test]
    fn r627ig_587b80_ring_copy_with_wrap() {
        let base = Ring587 {
            base: 0x1000,
            cur: 2,
            start: 0,
            end: 3,
            s10: 1,
            s14: 2,
            mode: 1,
            s1c: 1,
        };
        // count 5: chunk 2 (cur 2..3), wraps to start 0, chunk 3 (0..2).
        let mut st = base.clone();
        let mut log = Vec::new();
        let r = model_587b80(&mut st, 5, 0x8000, &mut log);
        assert_eq!(r, 1);
        assert_eq!(st.cur, 3);
        assert_eq!(
            log,
            [
                "565a20(n=0x4,src=0x1004,dst=0x8000)",
                "565a20(n=0x6,src=0x1000,dst=0x8008)",
            ]
        );
        // mode 0 selects 5659A0; consuming through `end` sets cur=end+1 > end
        // and the post-step wraps cur back to start.
        let mut st = base.clone();
        st.mode = 0;
        let mut log = Vec::new();
        let r = model_587b80(&mut st, 2, 0x4000, &mut log);
        assert_eq!(r, 1);
        assert_eq!(st.cur, st.start);
        assert_eq!(log, ["5659a0(n=0x4,src=0x1004,dst=0x4000)"]);
        // count 0 returns 1 immediately.
        let mut st = base.clone();
        let mut log = Vec::new();
        let r = model_587b80(&mut st, 0, 0, &mut log);
        assert_eq!(r, 1);
        assert_eq!(st.cur, 2);
        assert!(log.is_empty());
        // shift fields: s10=2, s1c=0, s14=0
        let mut st = base.clone();
        st.s10 = 2;
        st.s1c = 0;
        st.s14 = 0;
        let mut log = Vec::new();
        let _ = model_587b80(&mut st, 1, 0x2000, &mut log);
        assert_eq!(log, ["565a20(n=0x1,src=0x1008,dst=0x2000)"]);
        assert_eq!(R627IG_SIZES[7], 141);
    }

    // ---- 432070 ---------------------------------------------------------

    fn model_432070(
        a1: u32,
        len_a: u32,
        len_b: u32,
        alloc: impl FnOnce(u32) -> u32,
        fill_ok: bool,
        log: &mut Vec<String>,
    ) -> (u32, u32) {
        log.push(format!("431b20({a1:#x})"));
        let v7 = len_a;
        let v8 = len_b + v7;
        log.push(format!("431d40->{v7:#x},431da0->{len_b:#x}"));
        let p = alloc(v8);
        log.push(format!("545990(0x592850,{v8:#x},0x10)->{p:#x}"));
        if p != 0 {
            if fill_ok {
                log.push(format!("431df0({p:#x},{a1:#x},{v8:#x})"));
                return (p, v8);
            }
            log.push(format!("545b30({p:#x})"));
        }
        (0, 0)
    }

    #[test]
    fn r627ig_432070_size_alloc_and_serialize() {
        assert_eq!(R627IG_432070_592850, [0x7266_2E00; 7]);
        let mut log = Vec::new();
        let (p, sz) = model_432070(
            0x500,
            0x20,
            0x40,
            |n| {
                assert_eq!(n, 0x60);
                0x7000
            },
            true,
            &mut log,
        );
        assert_eq!((p, sz), (0x7000, 0x60));
        assert_eq!(
            log,
            [
                "431b20(0x500)",
                "431d40->0x20,431da0->0x40",
                "545990(0x592850,0x60,0x10)->0x7000",
                "431df0(0x7000,0x500,0x60)",
            ]
        );
        // alloc fails -> (null, 0), no 545B30.
        let mut log = Vec::new();
        let (p, sz) = model_432070(0x500, 0x20, 0x40, |_| 0, true, &mut log);
        assert_eq!((p, sz), (0, 0));
        assert_eq!(log.len(), 3);
        // serialize fails -> 545B30(free), null result, *a2 stays 0.
        let mut log = Vec::new();
        let (p, sz) = model_432070(0x500, 0x20, 0x40, |_| 0x7000, false, &mut log);
        assert_eq!((p, sz), (0, 0));
        assert_eq!(log.last().unwrap(), "545b30(0x7000)");
        // size is exactly len_a + len_b (not a multiple alignment).
        let mut log = Vec::new();
        let (p, sz) = model_432070(0x1, 0x3, 0x5, |n| n + 0x1000, true, &mut log);
        assert_eq!((p, sz), (0x1008, 8));
    }

    // ---- 568A50 ---------------------------------------------------------

    fn model_568a50(lo: u32, hi: i32, sh: i32) -> (u32, i32) {
        if sh >= 32 {
            let s = (sh - 32) & 31;
            ((hi >> s) as u32, hi >> 31)
        } else if sh != 0 {
            let s = sh & 31;
            (((hi as u32) << ((32 - s) & 31)) | (lo >> s), hi >> s)
        } else {
            (lo, hi)
        }
    }

    #[test]
    fn r627ig_568a50_arithmetic_shift_right_64() {
        // sh=0 copies both dwords.
        assert_eq!(
            model_568a50(0x1234_5678, 0x0ABC_DEF0, 0),
            (0x1234_5678, 0x0ABC_DEF0)
        );
        // sh=1: low = (hi<<31)|(lo>>1), high = hi>>1.
        assert_eq!(
            model_568a50(0x0000_0001, 0x4000_0000, 1),
            (0, 0x2000_0000)
        );
        // sh=4 across both dwords.
        assert_eq!(
            model_568a50(0x1234_5678, 0x0ABC_DEF0, 4),
            (0x0123_4567, 0x00AB_CDEF)
        );
        // negative hi: arithmetic shift fills with 1 bits.
        assert_eq!(model_568a50(0x0000_0000, -1, 1), (0x8000_0000, -1));
        assert_eq!(model_568a50(0, -1, 31), (0xFFFF_FFFE, -1));
        // sh=32: low=hi, high=sign.
        assert_eq!(model_568a50(0x1234_5678, -2, 32), (0xFFFF_FFFE, -1));
        assert_eq!(model_568a50(0x1234_5678, 0x7FFF_FFFF, 32), (0x7FFF_FFFF, 0));
        // sh=33..63.
        assert_eq!(model_568a50(0xFFFF_FFFF, 0x0000_0004, 33), (2, 0));
        assert_eq!(model_568a50(0xFFFF_FFFF, -1, 63), (0xFFFF_FFFF, -1));
        // x86 masks the shift count to 5 bits: sh=64 behaves like sh=32.
        assert_eq!(model_568a50(0x1234_5678, -2, 64), (0xFFFF_FFFE, -1));
        assert_eq!(model_568a50(0x1234_5678, 0x7FFF_FFFF, 40), (0x007F_FFFF, 0));
        // sh=36 -> (sh-32)=4: low=hi>>4, high=sign.
        assert_eq!(model_568a50(0, 0x7000_0000, 36), (0x0700_0000, 0));
        // sh=40 -> (sh-32)=8.
        assert_eq!(model_568a50(0, 0x0102_0304, 40), (0x0001_0203, 0));
        assert_eq!(R627IG_SIZES[9], 142);
    }

    // ---- 56DB90 ---------------------------------------------------------

    fn model_56db90(flags: u8, a2: u32, buf: &mut [u8; 24]) -> usize {
        let bytes = [(a2 >> 16) as u8, (a2 >> 8) as u8, a2 as u8];
        for k in 0..8 {
            let bit = 0x80u8 >> k;
            if flags & bit != 0 {
                let s = k * 3;
                buf[s..s + 3].copy_from_slice(&bytes);
            }
        }
        24
    }

    #[test]
    fn r627ig_56db90_flag_driven_rgb_slots() {
        // 0x80 writes slot 0 (bytes 0..3) only.
        let mut buf = [0xEEu8; 24];
        assert_eq!(model_56db90(0x80, 0x123456, &mut buf), 24);
        assert_eq!(&buf[0..3], &[0x12, 0x34, 0x56]);
        assert!(buf[3..].iter().all(|&b| b == 0xEE));
        // 0x01 writes the last slot (bytes 21..24).
        let mut buf = [0u8; 24];
        model_56db90(0x01, 0xA0B0C0, &mut buf);
        assert_eq!(&buf[21..24], &[0xA0, 0xB0, 0xC0]);
        assert!(buf[..21].iter().all(|&b| b == 0));
        // Every single bit maps to slot k*3 in order 0x80..0x01.
        for k in 0..8 {
            let mut buf = [0u8; 24];
            let flags = 0x80u8 >> k;
            model_56db90(flags, 0x010203, &mut buf);
            for j in 0..8 {
                let expect = if j == k { [1u8, 2, 3] } else { [0, 0, 0] };
                assert_eq!(&buf[j * 3..j * 3 + 3], &expect);
            }
        }
        // All flags set: all eight slots carry the same RGB triple.
        let mut buf = [0u8; 24];
        model_56db90(0xFF, 0xABCDEF, &mut buf);
        for k in 0..8 {
            assert_eq!(&buf[k * 3..k * 3 + 3], &[0xAB, 0xCD, 0xEF]);
        }
        // flags == 0 leaves the buffer untouched, still returns a3 + 24.
        let mut buf = [0x55u8; 24];
        assert_eq!(model_56db90(0, 0xFFFFFF, &mut buf), 24);
        assert_eq!(buf, [0x55u8; 24]);
        assert_eq!(R627IG_EAS[10], 0x0056_DB90);
    }

    // ---- 41EBC0 ---------------------------------------------------------

    fn model_41ebc0(field4: u16, field6: u16, a2: u32, a3: i32) -> i32 {
        let d = if field6 != 0 && field6 <= 400 {
            field6 as i32
        } else {
            6
        };
        let q = a3 / d;
        if a2 == 2 && (field4 as i32 - 1) <= q {
            return -1;
        }
        q % (field4 as i32 - 1)
    }

    #[test]
    fn r627ig_41ebc0_frame_index_modulo() {
        // field6 in 1..=400 is the divisor, otherwise fallback 6.
        assert_eq!(model_41ebc0(10, 3, 1, 11), 3 % 9);
        assert_eq!(model_41ebc0(10, 1, 1, 11), 11 % 9);
        assert_eq!(model_41ebc0(10, 400, 1, 11), (11 / 400) % 9);
        assert_eq!(model_41ebc0(10, 0, 1, 13), (13 / 6) % 9);
        assert_eq!(model_41ebc0(10, 401, 1, 13), (13 / 6) % 9);
        assert_eq!(model_41ebc0(10, 0xFFFF, 1, 20), (20 / 6) % 9);
        // a2 == 2 guard: if (field4-1) <= q return -1, else modulo.
        assert_eq!(model_41ebc0(4, 3, 2, 11), -1); // q=3, 3<=3
        assert_eq!(model_41ebc0(4, 3, 2, 8), 2); // q=2 < 3 -> 2%3
        assert_eq!(model_41ebc0(5, 3, 2, 8), 2); // q=2 < 4 -> 2%4
        assert_eq!(model_41ebc0(10, 3, 1, 11), 3); // a2 != 2 no guard
                                                   // negative dividend: C truncation toward zero, remainder sign follows.
        assert_eq!(model_41ebc0(10, 3, 1, -7), -2 % 9);
        assert_eq!(model_41ebc0(4, 3, 2, -1), 0); // q=0, 3<=0 false, 0%3
        assert_eq!(R627IG_SIZES[11], 144);
    }

    // ---- 5681EE ---------------------------------------------------------

    fn model_5681ee(c: [f32; 2], xs: &[f32], out: &mut [f32]) {
        for (i, &x) in xs.iter().enumerate() {
            out[2 * i] += x * c[0];
            out[2 * i + 1] += x * c[1];
        }
    }

    #[test]
    fn r627ig_5681ee_outer_accumulate() {
        let c = [2.0f32, -1.5f32];
        // even count (2): one unrolled pair of inputs.
        let mut out = [0.0f32; 4];
        model_5681ee(c, &[1.0, 4.0], &mut out);
        assert_eq!(out, [2.0, -1.5, 8.0, -6.0]);
        // odd count (3): main pair + scalar tail.
        let mut out = [0.0f32; 6];
        model_5681ee(c, &[1.0, 4.0, -2.0], &mut out);
        assert_eq!(out, [2.0, -1.5, 8.0, -6.0, -4.0, 3.0]);
        // count 1: tail only.
        let mut out = [0.5f32, 0.25];
        model_5681ee(c, &[8.0], &mut out);
        assert_eq!(out, [16.5, -11.75]);
        // count 0: untouched.
        let mut out = [7.0f32, 8.0];
        model_5681ee(c, &[], &mut out);
        assert_eq!(out, [7.0, 8.0]);
        // accumulation adds into existing lanes; each input feeds both lanes.
        let mut out = [1.0f32; 6];
        model_5681ee([0.5, 0.25], &[2.0, 2.0, 2.0], &mut out);
        assert_eq!(out, [2.0, 1.5, 2.0, 1.5, 2.0, 1.5]);
        assert_eq!(R627IG_EAS[12], 0x0056_81EE);
    }

    // ---- 5450DE ---------------------------------------------------------

    fn model_5450de(
        lo: u32,
        hi: u32,
        g5c38b4: u32,
        g9e690c: &mut [u32; 2],
        g5c38b8: &mut u32,
        get: impl FnOnce() -> u32,
        rdtsc_hi: u32,
        rdtsc_lo: u32,
        log: &mut Vec<String>,
    ) -> u32 {
        if g5c38b4 == 0 {
            return lo;
        }
        g9e690c[0] = lo;
        g9e690c[1] = hi;
        let r = get();
        if hi != 0 {
            log.push(format!("write[{:#x}]={r:#x}", hi.wrapping_sub(4)));
        }
        if r == 0 {
            return 0;
        }
        *g5c38b8 = g5c38b8.wrapping_add(1);
        log.push(format!("write[{r:#x}]={:#x}", lo.wrapping_sub(4)));
        log.push(format!("write[{:#x}]={:#x}", r + 4, rdtsc_hi));
        log.push(format!("write[{:#x}]={:#x}", r + 8, rdtsc_lo));
        r
    }

    #[test]
    fn r627ig_5450de_alloc_trace_stamp() {
        assert_eq!(R627IG_5450DE_5C38B4, [0; 7]);
        assert_eq!(R627IG_5450DE_5C38B8, [0xFFFF_FFFF; 7]);
        assert_eq!(R627IG_5450DE_9E690C, [0; 7]);
        // disabled guard: returns low input dword, touches nothing.
        let mut q = [0u32; 2];
        let mut cnt = 0xFFFF_FFFFu32;
        let mut log = Vec::new();
        let r = model_5450de(
            0x1111,
            0x2222,
            0,
            &mut q,
            &mut cnt,
            || panic!("no get"),
            0,
            0,
            &mut log,
        );
        assert_eq!(r, 0x1111);
        assert_eq!(q, [0, 0]);
        assert_eq!(cnt, 0xFFFF_FFFF);
        assert!(log.is_empty());
        // enabled: stores qword, writes result at hi-4, bumps counter, stamps rdtsc.
        let mut q = [0u32; 2];
        let mut cnt = 0u32;
        let mut log = Vec::new();
        let r = model_5450de(
            0x1000,
            0x5000,
            1,
            &mut q,
            &mut cnt,
            || 0x6000,
            0xAAAA,
            0xBBBB,
            &mut log,
        );
        assert_eq!(r, 0x6000);
        assert_eq!(q, [0x1000, 0x5000]);
        assert_eq!(cnt, 1);
        assert_eq!(
            log,
            [
                "write[0x4ffc]=0x6000",
                "write[0x6000]=0xffc",
                "write[0x6004]=0xaaaa",
                "write[0x6008]=0xbbbb",
            ]
        );
        // get returns 0: write at hi-4 still happens, counter not bumped.
        let mut q = [0u32; 2];
        let mut cnt = 0u32;
        let mut log = Vec::new();
        let r = model_5450de(0x1000, 0x5000, 1, &mut q, &mut cnt, || 0, 0, 0, &mut log);
        assert_eq!(r, 0);
        assert_eq!(cnt, 0);
        assert_eq!(log, ["write[0x4ffc]=0x0"]);
        // hi == 0: no write at hi-4, but counter/header still written.
        let mut q = [0u32; 2];
        let mut cnt = 0u32;
        let mut log = Vec::new();
        let r = model_5450de(1, 0, 1, &mut q, &mut cnt, || 0x7000, 1, 2, &mut log);
        assert_eq!(r, 0x7000);
        assert_eq!(log.len(), 3);
        assert_eq!(R627IG_EAS[13], 0x0054_50DE);
    }

    // ---- 4A80C0 ---------------------------------------------------------

    fn model_4a80c0(a1: u32, mut parse: impl FnMut(&str) -> i32) -> (u32, [i32; 9], [i32; 9], i32) {
        let mut h = [0i32; 9];
        let mut g = [0i32; 9];
        let mut star = 0i32;
        for i in 0..9 {
            let hs = format!("cmh{i}");
            let gs = format!("cmg{i}");
            h[i] = parse(&hs) as i16 as i32;
            g[i] = parse(&gs) as i16 as i32;
            star = parse("Star") as i16 as i32;
        }
        (a1, h, g, star)
    }

    #[test]
    fn r627ig_4a80c0_27_ramp_lookups() {
        assert_eq!(R627IG_4A80C0_ZEROS, [[0u32; 19]; 7]);
        let mut names = Vec::new();
        let (ret, h, g, star) = model_4a80c0(0x4242, |name| {
            names.push(name.to_string());
            match name {
                "Star" => -5,
                _ => {
                    let bytes = name.as_bytes();
                    (bytes[3] - b'0') as i32 * 100 + if bytes[2] == b'h' { 1 } else { 2 }
                }
            }
        });
        assert_eq!(ret, 0x4242);
        assert_eq!(names.len(), 27);
        assert_eq!(names[0], "cmh0");
        assert_eq!(names[1], "cmg0");
        assert_eq!(names[2], "Star");
        assert_eq!(names[26], "Star");
        for i in 0..9 {
            assert_eq!(names[3 * i], format!("cmh{i}"));
            assert_eq!(names[3 * i + 1], format!("cmg{i}"));
            assert_eq!(h[i], i as i32 * 100 + 1);
            assert_eq!(g[i], i as i32 * 100 + 2);
        }
        assert_eq!(star, -5);
        // 534620's low 16 bits are sign-extended (movsx/cwde) before storing.
        let (_, h, _, _) = model_4a80c0(0, |name| if name == "Star" { 0 } else { 0x8000 });
        assert_eq!(h[0], -32768);
        let (_, _, g, _) = model_4a80c0(0, |name| if name == "Star" { 0 } else { 0x7FFF });
        assert_eq!(g[8], 32767);
        // The third call is inside the loop, so the last "Star" result wins.
        let mut seq = 0i32;
        let (_, _, _, star) = model_4a80c0(0, |_| {
            seq += 1;
            seq
        });
        assert_eq!(seq, 27);
        assert_eq!(star, 27);
        assert_eq!(R627IG_EAS[14], 0x004A_80C0);
    }

    // ---- 4BFCC0 ---------------------------------------------------------

    fn model_4bfcc0(
        idx: u32,
        equal: impl FnOnce(u32) -> bool,
        entry_hi: u32,
        log: &mut Vec<String>,
    ) -> bool {
        if idx == 0xFFFF_FFFF {
            return false;
        }
        let off = 0x7C3E_88u32
            .wrapping_add(idx.wrapping_mul(136))
            .wrapping_add(4);
        let hit = equal(off);
        let v0 = if hit { 3 } else { 1 };
        log.push(format!(
            "46eb20(eax={entry_hi:#x},edx={v0},ecx=0xffffff,ebx=0,args=[5000,0,0,0x72e4])"
        ));
        true
    }

    #[test]
    fn r627ig_4bfcc0_table_lookup_and_46eb20() {
        assert_eq!(R627IG_4BFCC0_INDEX, [0xFFFF_FFFF; 7]);
        assert_eq!(R627IG_4BFCC0_TABLE, [0xFFFF_FFFF; 7]);
        // dump index is -1: early return, no calls at all.
        let mut log = Vec::new();
        let called = model_4bfcc0(
            R627IG_4BFCC0_INDEX[0],
            |_| panic!("not called"),
            0,
            &mut log,
        );
        assert!(!called);
        assert!(log.is_empty());
        // index 0 hits "Microsoft" -> v0 = 3; offset = 0x7C3E8C.
        let mut log = Vec::new();
        assert!(model_4bfcc0(
            0,
            |off| {
                assert_eq!(off, 0x7C3E_8C);
                true
            },
            0x55,
            &mut log
        ));
        assert_eq!(
            log,
            ["46eb20(eax=0x55,edx=3,ecx=0xffffff,ebx=0,args=[5000,0,0,0x72e4])"]
        );
        // miss -> v0 = 1.
        let mut log = Vec::new();
        model_4bfcc0(0, |_| false, 0x55, &mut log);
        assert_eq!(
            log,
            ["46eb20(eax=0x55,edx=1,ecx=0xffffff,ebx=0,args=[5000,0,0,0x72e4])"]
        );
        // index 2: base + 2*136 + 4 = 0x7C3E88 + 0x110 + 4 = 0x7C3F9C.
        let mut log = Vec::new();
        model_4bfcc0(
            2,
            |off| {
                assert_eq!(off, 0x7C3F_9C);
                true
            },
            0x7FFF,
            &mut log,
        );
        assert_eq!(
            log,
            ["46eb20(eax=0x7fff,edx=3,ecx=0xffffff,ebx=0,args=[5000,0,0,0x72e4])"]
        );
        assert_eq!(R627IG_SIZES[15], 146);
    }

    // ---- 55B8A0 ---------------------------------------------------------

    #[derive(Clone, Copy)]
    struct Ui55 {
        g5c5a20: u32,
        g5c5a24: u32,
    }

    #[allow(clippy::too_many_arguments)]
    fn model_55b8a0(
        a1: Option<u32>,
        head: u32,
        probe_ok: bool,
        reset1: bool,
        reset2: bool,
        hwnd: u32,
        st: &mut Ui55,
        log: &mut Vec<String>,
    ) -> (i32, u32) {
        let v6 = a1.unwrap_or(0x009E_D650);
        if probe_ok {
            if head != 0 {
                log.push(format!("550790({v6:#x})"));
            }
            if reset1 && reset2 {
                st.g5c5a24 = 0;
            }
            st.g5c5a20 = 0;
            return (1, 0);
        }
        if hwnd != 0 {
            log.push(format!("showwindow({hwnd:#x},9)"));
            log.push(format!("setforegroundwindow({hwnd:#x})"));
        }
        st.g5c5a20 = 0xFFFF_FFFF;
        (1, 0)
    }

    #[test]
    fn r627ig_55b8a0_resume_or_show_window() {
        assert_eq!(R627IG_55B8A0_5C5A20, [0; 7]);
        assert_eq!(R627IG_55B8A0_5C5A24, [0; 7]);
        assert!(R627IG_55B8A0_HWND.iter().all(|&h| h != 0));
        let mut st = Ui55 {
            g5c5a20: 7,
            g5c5a24: 9,
        };
        let mut log = Vec::new();
        // probe true, head nonzero, both resets true -> 550790, 5C5A24=0, 5C5A20=0.
        let (r, out6) = model_55b8a0(Some(0x100), 1, true, true, true, 0x200, &mut st, &mut log);
        assert_eq!((r, out6), (1, 0));
        assert_eq!((st.g5c5a20, st.g5c5a24), (0, 0));
        assert_eq!(log, ["550790(0x100)"]);
        // probe true, head 0 -> no 550790; reset short-circuits leave 5C5A24 untouched.
        let mut st = Ui55 {
            g5c5a20: 7,
            g5c5a24: 9,
        };
        let mut log = Vec::new();
        let (r, _) = model_55b8a0(None, 0, true, false, true, 0x200, &mut st, &mut log);
        assert_eq!(r, 1);
        assert_eq!((st.g5c5a20, st.g5c5a24), (0, 9));
        assert!(log.is_empty());
        // probe false: ShowWindow(hwnd, 9), SetForegroundWindow(hwnd), 5C5A20=-1.
        let mut st = Ui55 {
            g5c5a20: 7,
            g5c5a24: 9,
        };
        let mut log = Vec::new();
        let (r, out6) = model_55b8a0(
            None,
            0,
            false,
            true,
            true,
            R627IG_55B8A0_HWND[0],
            &mut st,
            &mut log,
        );
        assert_eq!((r, out6), (1, 0));
        assert_eq!(st.g5c5a20, 0xFFFF_FFFF);
        assert_eq!(
            log,
            ["showwindow(0x260594,9)", "setforegroundwindow(0x260594)"]
        );
        // probe false, hwnd 0: no window calls, still 5C5A20=-1.
        let mut st = Ui55 {
            g5c5a20: 7,
            g5c5a24: 9,
        };
        let mut log = Vec::new();
        model_55b8a0(None, 0, false, true, true, 0, &mut st, &mut log);
        assert_eq!(st.g5c5a20, 0xFFFF_FFFF);
        assert!(log.is_empty());
        assert_eq!(R627IG_EAS[16], 0x0055_B8A0);
    }

    // ---- 55C8A0 ---------------------------------------------------------

    fn model_55c8a0(
        pal: &mut [[u8; 4]; 256],
        a1: usize,
        a2: usize,
        src: &[u8],
        log: &mut Vec<String>,
    ) -> usize {
        let f = |b: u8| -> u8 { ((b << 2) | (b >> 4)) & 0xFF };
        for i in 0..a2 {
            let (b0, b1, b2) = (src[3 * i], src[3 * i + 1], src[3 * i + 2]);
            pal[a1 + i] = [f(b2), f(b1), f(b0), 0xFF];
        }
        log.push(format!("55c610(0x9ed650,{a1},{a2})"));
        a1
    }

    #[test]
    fn r627ig_55c8a0_rgb24_to_bgra_table() {
        let mut pal = [[0u8; 4]; 256];
        let mut log = Vec::new();
        let r = model_55c8a0(&mut pal, 3, 1, &[0x12, 0x34, 0x56], &mut log);
        assert_eq!(r, 3);
        assert_eq!(pal[3], [0x5D, 0xD3, 0x49, 0xFF]);
        assert_eq!(log, ["55c610(0x9ed650,3,1)"]);
        // f(0)=0, f(0xFF)=0xFF; alpha is always 0xFF.
        let mut log = Vec::new();
        model_55c8a0(&mut pal, 0, 1, &[0, 0, 0], &mut log);
        assert_eq!(pal[0], [0, 0, 0, 0xFF]);
        let mut log = Vec::new();
        model_55c8a0(&mut pal, 255, 1, &[0xFF, 0xFF, 0xFF], &mut log);
        assert_eq!(pal[255], [0xFF, 0xFF, 0xFF, 0xFF]);
        // Three records: b0->byte2, b1->byte1, b2->byte0; index advances by 4.
        let mut log = Vec::new();
        let src = [0x10, 0x20, 0x30, 0x40, 0x50, 0x60, 0x70, 0x80, 0x90];
        model_55c8a0(&mut pal, 5, 3, &src, &mut log);
        for i in 0..3 {
            assert_eq!(pal[5 + i][3], 0xFF);
            assert_eq!(
                pal[5 + i][0],
                ((src[3 * i + 2] << 2) | (src[3 * i + 2] >> 4)) & 0xFF
            );
            assert_eq!(
                pal[5 + i][1],
                ((src[3 * i + 1] << 2) | (src[3 * i + 1] >> 4)) & 0xFF
            );
            assert_eq!(
                pal[5 + i][2],
                ((src[3 * i] << 2) | (src[3 * i] >> 4)) & 0xFF
            );
        }
        // count 0: no writes, still calls 55C610(9ED650, a1, 0).
        let mut pal2 = [[0u8; 4]; 256];
        let mut log = Vec::new();
        model_55c8a0(&mut pal2, 7, 0, &[], &mut log);
        assert_eq!(pal2, [[0u8; 4]; 256]);
        assert_eq!(log, ["55c610(0x9ed650,7,0)"]);
        // dump palette snapshots (first eight records; 7/7 counts).
        let normal: Vec<u32> = R627IG_55C8A0_NORMAL_FIRST8.to_vec();
        assert_eq!(
            normal,
            vec![
                0x0000_0000,
                0x1F00_0000,
                0x3F00_0000,
                0x5F00_0000,
                0x7F00_0000,
                0x9F00_0000,
                0xBF00_0000,
                0xDF00_0000
            ]
        );
        assert_eq!(R627IG_55C8A0_DIALOG_FIRST8[0], 0x00FF_FFFF);
        assert_eq!(R627IG_55C8A0_NONZERO, [255, 255, 255, 255, 255, 256, 255]);
        assert_eq!(R627IG_EAS[17], 0x0055_C8A0);
    }

    // ---- 57B36E ---------------------------------------------------------

    fn model_57b36e(c: [f32; 2], xs: &[f32], out: &mut [f32]) {
        assert!(out.len() >= xs.len());
        for i in 0..xs.len() {
            out[i] += xs[i] * c[i % 2];
        }
    }

    #[test]
    fn r627ig_57b36e_even_odd_lane_accumulate() {
        let c = [2.0f32, -0.5f32];
        // count 3 (odd): main pair + scalar tail.
        let mut out = [0.0f32; 6];
        model_57b36e(c, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0], &mut out);
        assert_eq!(out, [2.0, -1.0, 6.0, -2.0, 10.0, -3.0]);
        // count 2 (even): main pair only.
        let mut out = [0.0f32; 4];
        model_57b36e(c, &[1.0, 2.0, 3.0, 4.0], &mut out);
        assert_eq!(out, [2.0, -1.0, 6.0, -2.0]);
        // count 1: tail reads a3[0], a3[1] -> out[0], out[1].
        let mut out = [10.0f32, 20.0];
        model_57b36e(c, &[3.0, 4.0], &mut out);
        assert_eq!(out, [16.0, 18.0]);
        // count 5 (odd, two main iterations + tail): lanes keep alternating.
        let mut out = [0.0f32; 10];
        model_57b36e(c, &[1.0; 10], &mut out);
        assert_eq!(out, [2.0, -0.5, 2.0, -0.5, 2.0, -0.5, 2.0, -0.5, 2.0, -0.5]);
        // count 0: untouched.
        let mut out = [9.0f32; 2];
        model_57b36e(c, &[], &mut out);
        assert_eq!(out, [9.0, 9.0]);
        assert_eq!(R627IG_SIZES[18], 146);
    }

    // ---- 48CFA0 ---------------------------------------------------------

    fn model_48cfa0(
        a1: u32,
        g728b10: u32,
        g728cd0: u32,
        src: &[u8; 40],
        dst: &mut [u8; 40],
        log: &mut Vec<String>,
    ) -> u32 {
        let sel = if g728b10 == 1 {
            log.push("48c020(0)".to_string());
            1u32
        } else {
            log.push("48c020(1)".to_string());
            0u32
        };
        *dst = *src;
        log.push(format!("48b890({sel},{g728cd0:#x},0)"));
        a1
    }

    #[test]
    fn r627ig_48cfa0_mode_copy_and_48b890() {
        assert_eq!(R627IG_48CFA0_728B10, [0; 7]);
        assert_eq!(R627IG_48CFA0_728CD0, [0; 7]);
        assert_eq!(R627IG_48CFA0_SRC, [[0u8; 40]; 7]);
        assert_eq!(R627IG_48CFA0_DST, [[0u8; 40]; 7]);
        let src = [0u8; 40];
        let mut dst = [0u8; 40];
        let mut log = Vec::new();
        // dump mode 0 -> 48C020(1), 40-byte copy, 48B890(0, 0, 0).
        let r = model_48cfa0(
            0x7777,
            R627IG_48CFA0_728B10[0],
            R627IG_48CFA0_728CD0[0],
            &src,
            &mut dst,
            &mut log,
        );
        assert_eq!(r, 0x7777);
        assert_eq!(log, ["48c020(1)", "48b890(0,0x0,0)"]);
        assert_eq!(dst, src);
        // mode 1 -> 48C020(0), 48B890(1, g728CD0, 0).
        let src = [0xABu8; 40];
        let mut dst = [0u8; 40];
        let mut log = Vec::new();
        let r = model_48cfa0(0x1111, 1, 0x1234, &src, &mut dst, &mut log);
        assert_eq!(r, 0x1111);
        assert_eq!(log, ["48c020(0)", "48b890(1,0x1234,0)"]);
        assert_eq!(dst, [0xABu8; 40]);
        // any mode other than 1 takes the else branch.
        let mut log = Vec::new();
        let mut dst = [0u8; 40];
        model_48cfa0(0, 2, 0, &src, &mut dst, &mut log);
        assert_eq!(log[0], "48c020(1)");
        assert_eq!(R627IG_SIZES[19], 147);
    }

    // ---- 4A1020 ---------------------------------------------------------

    #[allow(clippy::too_many_arguments)]
    fn model_4a1020(
        a1: u32,
        v6: i32,
        field_a: &[u32; 4],
        field_b: &[u32; 4],
        finish_ret: i32,
        out: &mut u8,
        log: &mut Vec<String>,
    ) -> i32 {
        if a1 == 3 {
            *out = 1;
            return 2;
        }
        *out = 0;
        if v6 < 0 {
            return 2;
        }
        if a1 != 1 {
            return 0;
        }
        *out = 1;
        let b = field_b[v6 as usize];
        if b == 5 {
            log.push(format!("7c4bf4={:#x}", field_a[v6 as usize]));
            log.push("484b80()".to_string());
            finish_ret
        } else {
            b as i32
        }
    }

    #[test]
    fn r627ig_4a1020_4819f0_table_dispatch() {
        assert_eq!(R627IG_4A1020_FIELD_A, [0, 3, 2, 1]);
        assert_eq!(R627IG_4A1020_FIELD_B, [5, 5, 5, 5]);
        assert_eq!(R627IG_4A1020_7C4BF4, [0; 7]);
        let mut out = 0xFFu8;
        let mut log = Vec::new();
        // a1 == 3: sets *a2 = 1 and returns 2 before consulting 4819F0.
        let r = model_4a1020(
            3,
            0,
            &R627IG_4A1020_FIELD_A,
            &R627IG_4A1020_FIELD_B,
            0x33,
            &mut out,
            &mut log,
        );
        assert_eq!(r, 2);
        assert_eq!(out, 1);
        assert!(log.is_empty());
        // a1 == 1, v6 == 0: field B == 5 -> 7C4BF4 = field A (0), 484B80, 4A0E30.
        let mut out = 0;
        let mut log = Vec::new();
        let r = model_4a1020(
            1,
            0,
            &R627IG_4A1020_FIELD_A,
            &R627IG_4A1020_FIELD_B,
            0x33,
            &mut out,
            &mut log,
        );
        assert_eq!(r, 0x33);
        assert_eq!(out, 1);
        assert_eq!(log, ["7c4bf4=0x0", "484b80()"]);
        // v6 == 1: field A == 3 is copied into 7C4BF4.
        let mut out = 0;
        let mut log = Vec::new();
        let _ = model_4a1020(
            1,
            1,
            &R627IG_4A1020_FIELD_A,
            &R627IG_4A1020_FIELD_B,
            0x44,
            &mut out,
            &mut log,
        );
        assert_eq!(log[0], "7c4bf4=0x3");
        // v6 < 0: *a2 = 0, returns 2.
        let mut out = 0xFF;
        let mut log = Vec::new();
        let r = model_4a1020(
            1,
            -1,
            &R627IG_4A1020_FIELD_A,
            &R627IG_4A1020_FIELD_B,
            0,
            &mut out,
            &mut log,
        );
        assert_eq!(r, 2);
        assert_eq!(out, 0);
        assert!(log.is_empty());
        // a1 == 1, v6 >= 0, field B != 5: returns field B value, no 484B80.
        let fb = [7, 5, 5, 5];
        let mut out = 0;
        let mut log = Vec::new();
        let r = model_4a1020(1, 0, &R627IG_4A1020_FIELD_A, &fb, 0x99, &mut out, &mut log);
        assert_eq!(r, 7);
        assert_eq!(out, 1);
        assert!(log.is_empty());
        // a1 == 2: returns 0 with *a2 = 0.
        let mut out = 0xFF;
        let mut log = Vec::new();
        let r = model_4a1020(
            2,
            0,
            &R627IG_4A1020_FIELD_A,
            &R627IG_4A1020_FIELD_B,
            0,
            &mut out,
            &mut log,
        );
        assert_eq!(r, 0);
        assert_eq!(out, 0);
        assert_eq!(R627IG_SIZES[20], 147);
    }

    // ---- 52CD80 ---------------------------------------------------------

    fn model_52cd80(
        old_handle: u32,
        field30: u32,
        alloc: impl FnOnce() -> u32,
        log: &mut Vec<String>,
    ) -> u32 {
        log.push(format!("55db00({old_handle:#x})"));
        let h = alloc();
        log.push(format!("55df10(ptr+0x5c,1,{field30:#x})->{h:#x}"));
        if h != 0 {
            log.push(format!("55ddb0({h:#x},0x52cd00)"));
        } else {
            log.push("4010e0(0x59f128)".to_string());
        }
        h
    }

    #[test]
    fn r627ig_52cd80_stream_open_or_error_text() {
        assert_eq!(
            R627IG_52CD80_MSG,
            b"STREAM - unable to initiate file open\n".as_slice()
        );
        // success: 55DB00(old+0x168), 55DF10(ptr+0x5C, 1) -> store +0x168,
        // then 55DDB0(handle, 0x52CD00).
        let mut log = Vec::new();
        let h = model_52cd80(0xAAAA, 0xBBBB, || 0x9000, &mut log);
        assert_eq!(h, 0x9000);
        assert_eq!(
            log,
            [
                "55db00(0xaaaa)",
                "55df10(ptr+0x5c,1,0xbbbb)->0x9000",
                "55ddb0(0x9000,0x52cd00)",
            ]
        );
        // failure: 4010E0 with the 59F128 error string, no 55DDB0.
        let mut log = Vec::new();
        let h = model_52cd80(0, 0xBBBB, || 0, &mut log);
        assert_eq!(h, 0);
        assert_eq!(log.last().unwrap(), "4010e0(0x59f128)");
        assert_eq!(log.len(), 3);
        assert_eq!(R627IG_EAS[21], 0x0052_CD80);
    }

    // ---- 515270 ---------------------------------------------------------

    fn model_515270(
        a1_w32: i16,
        a2_w32: i16,
        a3: &str,
        a2: &str,
        a4_nonnull: bool,
        a4_w9c: u16,
    ) -> i32 {
        if a4_nonnull && a4_w9c == 1 {
            if a1_w32 == a2_w32 {
                return 0;
            }
            if a1_w32 > a2_w32 {
                return -1;
            }
        } else {
            let v5 = if a3 == a2 {
                0
            } else if a3 > a2 {
                1
            } else {
                -1
            };
            if v5 == 0 {
                return 0;
            }
            if v5 > 0 {
                return -1;
            }
        }
        1
    }

    #[test]
    fn r627ig_515270_word_or_string_comparator() {
        // numeric branch: a4 != 0 and word[a4+0x9C] == 1.
        assert_eq!(model_515270(5, 5, "x", "y", true, 1), 0);
        assert_eq!(model_515270(9, 5, "x", "y", true, 1), -1);
        assert_eq!(model_515270(3, 5, "x", "y", true, 1), 1);
        // signed 16-bit compare: -1 < 1 -> returns 1.
        assert_eq!(model_515270(-1, 1, "x", "y", true, 1), 1);
        assert_eq!(model_515270(1, -1, "x", "y", true, 1), -1);
        assert_eq!(model_515270(i16::MIN, i16::MAX, "x", "y", true, 1), 1);
        // otherwise strcmp(a3, a2): equal -> 0, a3 > a2 -> -1, a3 < a2 -> 1.
        assert_eq!(model_515270(9, 5, "abc", "abc", false, 1), 0);
        assert_eq!(model_515270(9, 5, "abd", "abc", true, 0), -1);
        assert_eq!(model_515270(9, 5, "abc", "abd", false, 1), 1);
        // a4 null forces the string branch even if a4_w9c would be 1.
        assert_eq!(model_515270(9, 5, "abc", "abc", false, 1), 0);
        assert_eq!(model_515270(9, 5, "abd", "abc", false, 1), -1);
        assert_eq!(R627IG_SIZES[22], 149);
    }

    // ---- 4958D0 ---------------------------------------------------------

    fn model_4958d0(
        a1: u32,
        probe: i32,
        has_out: bool,
        log: &mut Vec<String>,
    ) -> (i32, Option<u8>) {
        if a1 == 0 {
            return (0, None);
        }
        if a1 <= 1 {
            if probe != 0 {
                return (15, if has_out { Some(1) } else { None });
            }
            if has_out {
                // *a2 = 1, then 52C1B0(a1), return 13.
            }
            log.push(format!("52c1b0({a1})"));
            return (13, if has_out { Some(1) } else { None });
        }
        if a1 != 3 {
            return (0, None);
        }
        (15, if has_out { Some(1) } else { None })
    }

    #[test]
    fn r627ig_4958d0_dispatch_variant() {
        // a1 0 / 2 / large -> (0, None).
        for &a1 in &[0u32, 2, 4, 0xFFFF_FFFF] {
            assert_eq!(model_4958d0(a1, 1, true, &mut Vec::new()), (0, None));
        }
        // a1 <= 1, probe != 0 (including 2) -> *a2 = 1, return 15.
        for &probe in &[1i32, 2, -1] {
            assert_eq!(model_4958d0(1, probe, true, &mut Vec::new()), (15, Some(1)));
            assert_eq!(model_4958d0(0, probe, true, &mut Vec::new()), (0, None));
            assert_eq!(model_4958d0(1, probe, false, &mut Vec::new()), (15, None));
        }
        // a1 == 1, probe == 0 -> *a2 = 1, 52C1B0(1), return 13.
        let mut log = Vec::new();
        assert_eq!(model_4958d0(1, 0, true, &mut log), (13, Some(1)));
        assert_eq!(log, ["52c1b0(1)"]);
        let mut log = Vec::new();
        assert_eq!(model_4958d0(1, 0, false, &mut log), (13, None));
        assert_eq!(log, ["52c1b0(1)"]);
        // a1 == 3 -> *a2 = 1, return 15 (no probe call).
        assert_eq!(model_4958d0(3, 0, true, &mut Vec::new()), (15, Some(1)));
        assert_eq!(model_4958d0(3, 0, false, &mut Vec::new()), (15, None));
        assert_eq!(R627IG_EAS[23], 0x0049_58D0);
    }

    // ---- 57A02D ---------------------------------------------------------

    fn pmulhw(a: i16, b: i16) -> i16 {
        (((a as i32) * (b as i32)) >> 16) as i16
    }

    fn paddsw(a: i16, b: i16) -> i16 {
        ((a as i32) + (b as i32)).clamp(i16::MIN as i32, i16::MAX as i32) as i16
    }

    fn model_57a02d(coeff: &[i16; 8], xs: &[i16], out: &mut [i16]) {
        let n = xs.len();
        let main = n / 4;
        assert_eq!(out.len(), main * 8 + (n % 4) * 2);
        for i in 0..main {
            for j in 0..4 {
                let x = xs[4 * i + j];
                let o = 8 * i + 2 * j;
                out[o] = paddsw(out[o], pmulhw(coeff[j], x));
                out[o + 1] = paddsw(out[o + 1], pmulhw(coeff[4 + j], x));
            }
        }
        let base = main * 8;
        for k in 0..(n % 4) {
            let x = xs[main * 4 + k];
            out[base + 2 * k] = paddsw(out[base + 2 * k], pmulhw(coeff[0], x));
            out[base + 2 * k + 1] = paddsw(out[base + 2 * k + 1], pmulhw(coeff[4], x));
        }
    }

    #[test]
    fn r627ig_57a02d_mmx_pmulhw_paddsw() {
        // PMULHW: signed high word of the 32-bit product.
        assert_eq!(pmulhw(0x4000, 0x4000), 0x1000);
        assert_eq!(pmulhw(-0x4000, 0x4000), -0x1000);
        assert_eq!(pmulhw(i16::MIN, i16::MAX), -16384);
        assert_eq!(pmulhw(i16::MAX, i16::MAX), 16383);
        // PADDSW: signed saturation.
        assert_eq!(paddsw(i16::MAX, 1), i16::MAX);
        assert_eq!(paddsw(i16::MIN, -1), i16::MIN);
        assert_eq!(paddsw(100, -50), 50);
        // main path: 4 inputs x 8 coefficients; output order interleaves
        // coefficients j and 4+j per input (punpcklwd/punpckhwd).
        let coeff: [i16; 8] = [
            0x4000, 0x2000, 0x1000, 0x0800, -0x4000, -0x2000, -0x1000, -0x0800,
        ];
        let xs = [0x4000i16; 4];
        let mut out = [0i16; 8];
        model_57a02d(&coeff, &xs, &mut out);
        assert_eq!(out, [4096, -4096, 2048, -2048, 1024, -1024, 512, -512]);
        // accumulation adds to the existing 8 words.
        let mut out = [100i16; 8];
        model_57a02d(&coeff, &xs, &mut out);
        assert_eq!(out, [4196, -3996, 2148, -1948, 1124, -924, 612, -412]);
        // tail path (n % 4 != 0): each remaining input updates out[0], out[1]
        // only with coeff[0] and coeff[4], 2 words per input.
        let xs5 = [0x4000i16, 0x4000, 0x4000, 0x4000, 0x4000];
        let mut out = [0i16; 10];
        model_57a02d(&coeff, &xs5, &mut out);
        assert_eq!(
            out,
            [4096, -4096, 2048, -2048, 1024, -1024, 512, -512, 4096, -4096]
        );
        // n == 1: tail only -> 2 words from coeff[0] and coeff[4].
        let mut out = [0i16; 2];
        model_57a02d(&coeff, &[0x4000], &mut out);
        assert_eq!(out, [4096, -4096]);
        // n == 3: tail of 3 -> 6 words, all from coeff[0]/coeff[4].
        let mut out = [0i16; 6];
        model_57a02d(&coeff, &[0x4000; 3], &mut out);
        assert_eq!(out, [4096, -4096, 4096, -4096, 4096, -4096]);
        // saturation: 0x7FFF * 0x7FFF >> 16 = 16383; 30000 + 16383 clamps.
        let mut out = [30000i16, -30000, 0, 0, 0, 0, 0, 0];
        let coeff_sat: [i16; 8] = [
            0x7FFF, 0x7FFF, 0x7FFF, 0x7FFF, 0x7FFF, 0x7FFF, 0x7FFF, 0x7FFF,
        ];
        model_57a02d(&coeff_sat, &[0x7FFF; 4], &mut out);
        assert_eq!(out[0], 32767);
        assert_eq!(out[1], -13617); // -30000 + 16383
        assert_eq!(out[2], 16383);
        let mut out = [-30000i16; 8];
        model_57a02d(&coeff_sat, &[i16::MIN; 4], &mut out);
        assert_eq!(out[0], -32768);
        assert_eq!(pmulhw(0x7FFF, i16::MIN), -16384);
        // negative saturation with 0x8000 coefficient: product 0x8000*0x7FFF >>16.
        let coeff_neg: [i16; 8] = [i16::MIN; 8];
        let mut out = [-30000i16; 8];
        model_57a02d(&coeff_neg, &[0x7FFF; 4], &mut out);
        assert_eq!(out[0], -32768);
        assert_eq!(pmulhw(i16::MIN, 0x7FFF), -16384);
        assert_eq!(R627IG_EAS[24], 0x0057_A02D);
    }

    // ---- 45E4C0 ---------------------------------------------------------

    fn model_45e4c0(
        a1: u32,
        g: &mut u32,
        g6816f0: u32,
        _buf: &[u8; 16],
        open: impl FnOnce(u32) -> u32,
        free_ok: bool,
        buf_matches: bool,
        log: &mut Vec<String>,
    ) -> u32 {
        if *g != 0 {
            log.push(format!("45e560({:#x})", *g));
        }
        log.push(format!("54d640({a1:#x},&6816e8)"));
        *g = open(a1);
        let h = *g;
        if free_ok {
            if buf_matches && g6816f0 == 11 {
                return h;
            }
        }
        log.push(format!("54d940({h:#x})"));
        *g = 0;
        0
    }

    #[test]
    fn r627ig_45e4c0_file_probe() {
        assert_eq!(R627IG_45E4C0_6816E8, [0; 7]);
        assert_eq!(R627IG_45E4C0_6816F0, [0; 7]);
        assert_eq!(R627IG_45E4C0_6816EC, [[0u8; 16]; 7]);
        assert_eq!(R627IG_45E4C0_STR, *b"COLL\0");
        let buf = [0u8; 16];
        // g was 0; open yields 0x1234; free succeeds; buffer == "COLL" and
        // 6816F0 == 11 -> returns the handle, keeps 6816E8.
        let mut g = 0u32;
        let mut log = Vec::new();
        let r = model_45e4c0(0x500, &mut g, 11, &buf, |_| 0x1234, true, true, &mut log);
        assert_eq!(r, 0x1234);
        assert_eq!(g, 0x1234);
        assert_eq!(log, ["54d640(0x500,&6816e8)"]);
        // free fails -> 54D940(handle), g = 0, return 0.
        let mut g = 0u32;
        let mut log = Vec::new();
        let r = model_45e4c0(0x500, &mut g, 11, &buf, |_| 0x1234, false, true, &mut log);
        assert_eq!(r, 0);
        assert_eq!(g, 0);
        assert_eq!(log, ["54d640(0x500,&6816e8)", "54d940(0x1234)"]);
        // free succeeds but buf differs -> fall through to 54D940.
        let mut g = 0u32;
        let mut log = Vec::new();
        let r = model_45e4c0(0x500, &mut g, 11, &buf, |_| 0x1234, true, false, &mut log);
        assert_eq!(r, 0);
        assert_eq!(g, 0);
        assert_eq!(log.last().unwrap(), "54d940(0x1234)");
        // buf matches but 6816F0 != 11 -> fall through.
        let mut g = 0u32;
        let mut log = Vec::new();
        let r = model_45e4c0(0x500, &mut g, 10, &buf, |_| 0x1234, true, true, &mut log);
        assert_eq!(r, 0);
        assert_eq!(g, 0);
        // pre-existing handle: 45E560(old) is called first.
        let mut g = 0x9999u32;
        let mut log = Vec::new();
        let r = model_45e4c0(0x500, &mut g, 11, &buf, |_| 0x4321, true, true, &mut log);
        assert_eq!(r, 0x4321);
        assert_eq!(log[0], "45e560(0x9999)");
        assert_eq!(g, 0x4321);
        assert_eq!(R627IG_SIZES[25], 151);
    }
}
