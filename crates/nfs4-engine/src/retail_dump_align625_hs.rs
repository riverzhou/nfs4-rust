//! Round 625 Batch HS -- dump-numeric alignment of 26 functions (249-256 B + one 65 B).
//!
//! Evidence: every code pin and global value below was read through
//! `tools/research/dump_align_kit.py` (ranges-mapped sparse dumps; never raw VA
//! indexing). All 26 bodies are byte-identical in 7/7 dumps. Dump globals quoted
//! by the tests were read through the same kit. Where the Hex-Rays output loses
//! detail (unevaluated `_CHP`, missing stores, argument order) the raw bytes were
//! disassembled from the same ranges-mapped dump.

#![allow(dead_code)]

pub const R625HS_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R625HS_NAMES: [&str; 26] = [
    "sub_435080",
    "sub_44ADA0",
    "sub_4B19A0",
    "sub_561808",
    "sub_460DE0",
    "sub_55C4B0",
    "sub_4062D0",
    "sub_54AC30",
    "sub_56D8C0",
    "sub_512E40",
    "sub_523FA0",
    "sub_49D8F0",
    "sub_530530",
    "sub_5308F0",
    "fptc",
    "sub_40C1B0",
    "sub_4496D0",
    "sub_44EFE0",
    "sub_50F4F0",
    "sub_427710",
    "sub_435180",
    "sub_44F3E0",
    "sub_467B40",
    "sub_4B1AA0",
    "sub_4FAAF0",
    "sub_47A020",
];

pub const R625HS_EAS: [u32; 26] = [
    0x0043_5080,
    0x0044_ADA0,
    0x004B_19A0,
    0x0056_1808,
    0x0046_0DE0,
    0x0055_C4B0,
    0x0040_62D0,
    0x0054_AC30,
    0x0056_D8C0,
    0x0051_2E40,
    0x0052_3FA0,
    0x0049_D8F0,
    0x0053_0530,
    0x0053_08F0,
    0x0054_8850,
    0x0040_C1B0,
    0x0044_96D0,
    0x0044_EFE0,
    0x0050_F4F0,
    0x0042_7710,
    0x0043_5180,
    0x0044_F3E0,
    0x0046_7B40,
    0x004B_1AA0,
    0x004F_AAF0,
    0x0047_A020,
];

pub const R625HS_SIZES: [u16; 26] = [
    249, 249, 249, 249, 250, 250, 251, 251, 251, 252, 252, 253, 253, 253, 253, 254, 254, 254, 254,
    255, 255, 255, 255, 255, 256, 65,
];

pub const R625HS_CODE_SHA256: [&str; 26] = [
    "92948380aa9553ff28c54a5ed24861de6e070d81ac8823c6502a2dae5c9d9c0c",
    "95d886db6eb3535fb8913273aac3e138e915d91bb0cbe9ee4cf63afbf1a746d5",
    "1c9a0d0341ba6fe4a632504e5b38b586a17104076cde053d7b7e47ac56e8987e",
    "2d1fe4fe430da1395dfd519be9bb070fbdbd8ce569869f087e4bcbb362a1f16d",
    "07b0d6e59e33799ecbc67c3f81749002fb6500d2db62cbc4ce65b9de92a68e5d",
    "d149ca582db115c98d9f1c6dcebc3e2f039d5d1657b0c32b1f6916a64852d823",
    "d2002db806da81637b42c466f8e65ceaffdd74009c29f9ef25e5330ef89c3bfe",
    "65a26e9ec221786447d83914bb94d4e92c745df2bbdeed34899d0a768ec20f18",
    "fcbfda11eb6f689414c173b7f4bbfa1995d3a5eb03b6a257b0dc21844f349420",
    "92a7062eeee1ad9c9bc6a821d890d5c3c8c06eec59b87567cb87f0545a082bce",
    "65d5482a38c2dc10a8ec3f49f96c1e18c03c64a57c8f233c624591fed7904411",
    "47c51ab4e7258921edfa967ec1fee348fabb676124be84f4addfff7231a3db05",
    "808b7acdae5980d98bd8b4605ee0df9eaf5c6ec3a95b5231e16d9f3af17335ae",
    "caad7a5f5138ec6d0278da11ca425c88f76cfe938feb93406a2544cee6cbe7a1",
    "c023946219cd07d20ec5b5c62ca96466366dfb5e8aa7f17d685bcb2d8d1c915e",
    "8d29d666053dc5d21369fe01aad8c1191b24730bbe110f70c0d09c82975f314b",
    "b08914b56caee9b4a15e5c9b3874933b47b131919ec6065eb9aee6a09259abc4",
    "72c9894f08da1186efeb47d6b4ab6155a5b2c76abc0ecbf2451d86eb0072b18a",
    "5dd4737d541cd6de90de315a63959eb1950dadda3daf803190295aaea5ee38e3",
    "af7bed81250f04f1436ffe988355ca532f0fd257d2fefba27b1debbef74f1431",
    "a57b0320b9a48cdf6f645586fb2bc0a363f8353bb71071e74b296898e24c317e",
    "fafdc92f76c5dea2323936d2f5d831006d094a8cded8b15c20eec697b7ba7d07",
    "e751f9b38d6768c06a3ce834894d3274e77410d70fed48b706dca1bf8a3b2cb9",
    "b02eed4179ab0448488d263b8c2a8c778b122742043a18e76d9b1cf1bb0b24a5",
    "ad22cad3307ca0e0762b59a34983d45c2f4a726a6b962069a6dda25148dde899",
    "a3989d849f347f72ba0940ee294acaed6bd3dc42b6e8b0fd78b989723b1e7bb7",
];

pub const R625HS_CODE_FNV64: [u64; 26] = [
    0xAD93_D450_9476_034C,
    0xB903_1778_328A_5D06,
    0xF572_C8D6_B72F_9617,
    0x3400_CC57_AD37_E143,
    0xE146_53AF_F187_1E42,
    0x12AD_C7DF_3083_62E0,
    0x9C0F_DEEA_0FF0_8D98,
    0xB496_A39D_94CE_19D3,
    0x40D6_ADB6_99E7_03E7,
    0xC5B8_8CDC_F545_02FB,
    0x1DFF_229B_80A2_7913,
    0x658E_AE8E_9F66_E739,
    0x892B_C1C9_4A4C_C9C4,
    0x9115_D607_936A_CB00,
    0x9B53_2BEE_B80F_8411,
    0x6F4D_2AF8_556D_51FE,
    0xAE74_299D_DA9A_59BE,
    0x4D49_A7B5_957A_4369,
    0x8BDD_BCEB_229F_6F46,
    0xE4C8_5AF9_B07A_1744,
    0x6F8F_A3AD_6D61_7EE6,
    0xE23C_BB9F_F592_E9FC,
    0xA8B0_C775_A2CF_0713,
    0xAB01_267B_35D3_60D0,
    0x0366_22A5_213C_D453,
    0xD172_249A_AA5C_0A54,
];

// ---------------------------------------------------------------------------
// Shared dump constants (7 captures; `dialog` captured only partial globals).
// ---------------------------------------------------------------------------
/// `dword_661A88[0..8]` / `dword_661AC8[0..8]` racer pointer table (pairfinal).
pub const R625HS_RACER_PTRS: [u32; 8] = [
    6_692_248, 6_695_020, 6_697_792, 6_700_564, 6_703_336, 6_706_108, 6_708_880, 6_711_652,
];
pub const R625HS_RACER_STRIDE: u32 = 2772;
/// `dword_661A64` / `dword_661A60` racer count across the 7 dumps (dialog=0).
pub const R625HS_RACER_COUNT: [u32; 7] = [8, 8, 8, 8, 8, 0, 8];

// ---------------------------------------------------------------------------
// sub_435080: 300-slot track table projection / four scale calls.
// ---------------------------------------------------------------------------
pub const R625HS_435080_OBJ_PTR: [u32; 7] = [
    6_642_260, 6_642_260, 6_642_340, 6_642_260, 6_642_260, 0, 6_642_260,
];
pub const R625HS_435080_TRACK_INDEX: u16 = 133;
pub const R625HS_435080_WORD_SHA256: &str =
    "2dde1f051382c4967216e7fa402aa3ac7d8c709b71f95880f4c8dbfd1d8e177e";
pub const R625HS_435080_WORD_VALUES: [u16; 16] = [
    0, 1, 2, 3, 4, 5, 6, 128, 129, 130, 131, 132, 133, 134, 135, 7,
];
pub const R625HS_435080_FAA0: f32 = 0.0;
pub const R625HS_435080_FAA8: f32 = 10.0;
pub const R625HS_435080_FAAC: f32 = 6.0;
pub const R625HS_435080_FAA4: f32 = 0.0;
pub const R625HS_435080_FA8C: f32 = 4.0;
pub const R625HS_435080_FA94: f32 = 0.0;

// ---------------------------------------------------------------------------
// sub_44ADA0: per-racer delay flag clear, 0.18 f32 payload.
// ---------------------------------------------------------------------------
pub const R625HS_44ADA0_EPS: f32 = f32::from_bits(0x3E38_51EC);
pub const R625HS_44ADA0_808_DUMP: [u32; 7] = [
    98_210_072, 54_628_632, 55_349_528, 54_759_704, 54_628_632, 0, 54_104_344,
];
pub const R625HS_44ADA0_748_DUMP: [u32; 7] = [133, 133, 133, 133, 133, 0, 133];
/// `byte[base_i + i + 2508]` is 0 for all 8 racers in all 7 dumps.
pub const R625HS_44ADA0_GUARD_DUMP: [[u8; 8]; 7] = [[0; 8]; 7];

// ---------------------------------------------------------------------------
// sub_4B19A0 / sub_4B1AA0: replace extension with qfs/fsh, then 5 probes.
// ---------------------------------------------------------------------------
pub const R625HS_EXT_QFS: [u8; 4] = *b"qfs\0";
pub const R625HS_EXT_FSH: [u8; 4] = *b"fsh\0";
pub const R625HS_EXT_FMT: [u8; 5] = *b"%04d\0";

// ---------------------------------------------------------------------------
// sub_561808: Q16.16 fixed point -> decimal string with rounding.
// ---------------------------------------------------------------------------
pub const R625HS_561808_DEFAULT_PREC: i32 = 4;

// ---------------------------------------------------------------------------
// sub_460DE0: 3x3 matrix product -> two angles (turns).
// ---------------------------------------------------------------------------
pub const R625HS_460DE0_TWO_PI: f64 = f64::from_bits(0x4019_21FB_2C75_6DAF);
pub const R625HS_460DE0_INV_TWO_PI: f64 = f64::from_bits(0x3FC4_5F30_8DCD_99B8);

// ---------------------------------------------------------------------------
// sub_55C4B0: display mode selection.
// ---------------------------------------------------------------------------
pub const R625HS_55C4B0_HOOK: [u32; 7] = [5_717_472; 7];
pub const R625HS_55C4B0_MODE: [u32; 7] = [1, 1, 1, 1, 1, 5, 1];
pub const R625HS_55C4B0_9ED664: [u32; 7] = [640; 7];
pub const R625HS_55C4B0_9ED668: [u32; 7] = [480; 7];
pub const R625HS_55C4B0_9ED66C: [u32; 7] = [0; 7];
pub const R625HS_55C4B0_9EDAB0: [u8; 7] = [0; 7];
pub const R625HS_55C4B0_5C3908: [u32; 7] = [1; 7];
pub const R625HS_55C4B0_9ED650: [u32; 7] = [0; 7];

// ---------------------------------------------------------------------------
// sub_4062D0: racer "visible/active" flag 0x02 pass.
// ---------------------------------------------------------------------------
pub const R625HS_4062D0_190_BITS: u32 = 0x433E_0000;
pub const R625HS_4062D0_D07: f64 = f64::from_bits(0x3FE6_6666_6666_6666);
pub const R625HS_4062D0_D05: f64 = f64::from_bits(0x3FE0_0000_0000_0000);
pub const R625HS_4062D0_CFC: [u32; 7] = [0; 7];
pub const R625HS_4062D0_CF8: [u32; 7] = [0; 7];
pub const R625HS_4062D0_FLAGS_DUMP: [[u8; 8]; 7] = [[0; 8]; 7];
pub const R625HS_4062D0_1524_DUMP: [[u32; 8]; 7] = [[0; 8]; 7];
pub const R625HS_4062D0_504_DUMP: [[u8; 8]; 7] = [
    [5, 11, 11, 11, 11, 11, 11, 11],
    [5, 11, 11, 11, 11, 11, 11, 11],
    [5, 11, 11, 11, 11, 11, 11, 11],
    [5, 11, 11, 11, 11, 11, 11, 11],
    [5, 11, 11, 11, 11, 11, 11, 11],
    [0; 8],
    [5, 11, 11, 11, 11, 11, 11, 11],
];
pub const R625HS_4062D0_684_DUMP: [[u32; 8]; 7] = [[0; 8]; 7];
pub const R625HS_4062D0_TABLE_PTR: [u32; 7] = [
    153_958_008,
    110_376_568,
    111_097_464,
    110_507_640,
    110_376_568,
    0,
    109_852_280,
];
/// First racer `+248` (pairfinal); the byte at `ptr+4*idx+1` is 0 in 5 captures.
pub const R625HS_4062D0_IDX0: [u32; 7] = [1065, 1065, 1065, 1065, 1065, 0, 1065];

// ---------------------------------------------------------------------------
// sub_54AC30: path prefix + FindFirstFileA name, directory skip via NextFile.
// ---------------------------------------------------------------------------
pub const R625HS_54AC30_HANDLE: [u32; 7] = [u32::MAX; 7];

// ---------------------------------------------------------------------------
// sub_56D8C0: 16-entry RGBA ramp from 3 bytes.
// ---------------------------------------------------------------------------
pub const R625HS_56D8C0_5C448C: [u8; 7] = [16; 7];
pub const R625HS_56D8C0_5C712C: [u32; 7] = [0; 7];

// ---------------------------------------------------------------------------
// sub_512E40: free per-racer buffers; optional 2584/2584 rebind.
// ---------------------------------------------------------------------------
pub const R625HS_512E40_COUNT: [u32; 7] = [8; 7];
pub const R625HS_512E40_2584: [[u32; 8]; 7] = [
    [
        96_136_032,
        98_588_464,
        99_114_856,
        99_614_008,
        100_131_232,
        100_681_128,
        101_231_936,
        101_749_160,
    ],
    [
        52_554_592, 55_007_024, 55_557_832, 56_084_224, 56_634_120, 57_133_272, 57_650_496,
        58_149_648,
    ],
    [
        53_275_488, 55_727_920, 56_245_144, 56_771_536, 57_321_432, 57_872_240, 58_371_392,
        58_870_544,
    ],
    [
        52_685_664, 55_138_096, 55_664_488, 56_163_640, 56_680_864, 57_230_760, 57_781_568,
        58_298_792,
    ],
    [
        52_554_592, 55_007_024, 55_533_416, 56_084_224, 56_634_120, 57_133_272, 57_650_496,
        58_176_888,
    ],
    [0; 8],
    [
        52_030_304, 54_482_736, 55_009_128, 55_526_352, 56_076_248, 56_627_056, 57_126_208,
        57_676_104,
    ],
];
pub const R625HS_512E40_2676_IS_ZERO: [bool; 7] = [true; 7];
pub const R625HS_512E40_1368_IS_ZERO: [bool; 7] = [true; 7];

// ---------------------------------------------------------------------------
// sub_523FA0: pause dialog gate.
// ---------------------------------------------------------------------------
pub const R625HS_523FA0_7C4D40: [u32; 7] = [0; 7];
pub const R625HS_523FA0_7C4BEC: [u32; 7] = [0; 7];
pub const R625HS_523FA0_7C4D24: [u32; 7] = [0; 7];
pub const R625HS_523FA0_82650C: [u16; 7] = [1; 7];
pub const R625HS_523FA0_7C4D48: [u32; 7] = [1; 7];
pub const R625HS_523FA0_7C4D44: [u32; 7] = [8; 7];

// ---------------------------------------------------------------------------
// sub_49D8F0: two font files loaded while 0x5C3998 temporarily 16.
// ---------------------------------------------------------------------------
pub const R625HS_49D8F0_5C3998: [u32; 7] = [0; 7];
pub const R625HS_49D8F0_FONTS: [&str; 2] = ["arial10b.ffn", "galext18.ffn"];

// ---------------------------------------------------------------------------
// fptc: timer callback accumulator + delay chain.
// ---------------------------------------------------------------------------
pub const R625HS_FPTC_ACC: [u16; 7] = [28672, 20480, 61440, 0, 0, 20480, 40960];
pub const R625HS_FPTC_PERIOD: u32 = 512_000;
pub const R625HS_FPTC_TIME: [u32; 7] = [
    81_780_757,
    83_996_335,
    84_068_835,
    112_347_718,
    112_408_250,
    177_677_241,
    179_572_765,
];
pub const R625HS_FPTC_ACTIVE: [u32; 7] = [128; 7];
pub const R625HS_FPTC_MISSED: [u32; 7] = [0; 7];
pub const R625HS_FPTC_397C: [u32; 7] = [128; 7];
pub const R625HS_FPTC_D10: [u32; 7] = [2932, 2776, 2776, 2776, 2776, 2720, 2728];
pub const R625HS_FPTC_5C3A8C: [u32; 7] = [0; 7];
pub const R625HS_FPTC_D30: [u32; 7] = [3496, 3340, 3340, 3340, 3340, 3296, 3376];
pub const R625HS_FPTC_UPERIOD: [u32; 7] = [1; 7];
pub const R625HS_FPTC_UTIMER: [u32; 7] = [65_104, 63_408, 63_440, 6961, 6961, 37_328, 26_193];

// ---------------------------------------------------------------------------
// sub_40C1B0: near-racer flag + per-racer gap high-water mark.
// ---------------------------------------------------------------------------
pub const R625HS_40C1B0_COUNT: [u32; 7] = [8, 8, 8, 8, 8, 0, 8];
pub const R625HS_40C1B0_504: [u8; 8] = [5, 11, 11, 11, 11, 11, 11, 11];
pub const R625HS_40C1B0_684: [u32; 8] = [0; 8];
pub const R625HS_40C1B0_2084: [f32; 8] = [
    0.158062, 5.693039, 4.741405, 4.927805, 5.465659, 4.148335, 4.381535, 3.628667,
];
pub const R625HS_40C1B0_1460: [u32; 8] = [
    6_075_784, 6_075_888, 6_075_992, 6_076_096, 6_076_200, 6_076_304, 6_076_408, 6_076_512,
];

// ---------------------------------------------------------------------------
// sub_4496D0: tire/scale field clamp when "scale" > 0.9.
// ---------------------------------------------------------------------------
pub const R625HS_4496D0_F80: [f32; 8] = [0.999919, 1.0, 1.0, 0.999919, 0.999919, 0.0, 1.0, 1.0];
pub const R625HS_4496D0_THRESHOLD_DBL: u64 = 0x3FEC_CCCC_CCCC_CCCD; // 0.9
pub const R625HS_4496D0_CLAMP_BITS: u32 = 0x3F4C_CCCD; // 0.8 f32
pub const R625HS_4496D0_661A7C: [u32; 7] = [0; 7];
pub const R625HS_4496D0_7C4CD4: [u32; 7] = [0; 7];
pub const R625HS_4496D0_420: [[u16; 8]; 7] = [[0; 8]; 7];

// ---------------------------------------------------------------------------
// sub_44EFE0: select active racer and reset per-frame racer arrays.
// ---------------------------------------------------------------------------
pub const R625HS_44EFE0_7C4BEC: [u32; 7] = [0; 7];
pub const R625HS_44EFE0_7C4D24: [u32; 7] = [0; 7];
pub const R625HS_44EFE0_7C4BF4: [u32; 7] = [0; 7];
pub const R625HS_44EFE0_7C4BE4: [u32; 7] = [0; 7];
pub const R625HS_44EFE0_661D08: [u32; 7] = [
    6_692_248, 6_692_248, 6_692_248, 6_692_248, 6_692_248, 0, 6_692_248,
];
pub const R625HS_44EFE0_661D10: [u32; 7] = [
    6_692_248, 6_692_248, 6_692_248, 6_692_248, 6_692_248, 0, 6_692_248,
];
pub const R625HS_44EFE0_RACER0_492: [u32; 7] = [0; 7];

// ---------------------------------------------------------------------------
// sub_50F4F0: 12-float table threshold check (0x5BEC78, 96 floats embedded).
// ---------------------------------------------------------------------------
pub const R625HS_50F4F0_TABLE: [f32; 40] = [
    300.0, 0.0, 25.0, 85.0, 200.0, 0.0, 20.0, 75.0, 150.0, 0.0, 25.0, 50.0, 150.0, 0.0, 0.0, 40.0,
    100.0, 0.0, 0.0, 35.0, 75.0, 80.0, 30.0, 60.0, 25.0, 40.0, 20.0, 20.0, 10.0, 0.0, 10.0, 0.0,
    10.0, 0.0, 0.0, 0.18, 0.19, 0.19, 0.0, 0.0,
];
pub const R625HS_50F4F0_7C3D2C: [u32; 7] = [0; 7];
pub const R625HS_50F4F0_686370: [u32; 7] = [0, 0, 1, 0, 0, 0, 0];
pub const R625HS_50F4F0_8287C8: [u32; 7] = [1; 7];
pub const R625HS_50F4F0_86FA94: [f32; 7] = [0.0; 7];

// ---------------------------------------------------------------------------
// sub_427710: heading validity counter (reset / increment / 32-step trigger).
// ---------------------------------------------------------------------------
pub const R625HS_427710_TABLE_BITS: [u32; 8] = [
    0x0000_0000,
    0x0000_0000,
    0x0000_0000,
    0x0000_0000,
    0x3E02_870F,
    0xB800_AC8A,
    0xBD03_E000,
    0x0000_0000,
];
pub const R625HS_427710_7C4CF0: [u32; 7] = [0; 7];
pub const R625HS_427710_7C4BF4: [u32; 7] = [0; 7];
pub const R625HS_427710_7C4CA0: [u32; 7] = [0; 7];

// ---------------------------------------------------------------------------
// sub_435180: 300-slot scan, 0x5E0B6C[378*v] lookup.
// ---------------------------------------------------------------------------
pub const R625HS_435180_5E0B6C_NONZERO: [bool; 16] = [false; 16];

// ---------------------------------------------------------------------------
// sub_44F3E0: two startup/AMF log sites, then 67616C=1/676168=0.
// ---------------------------------------------------------------------------
pub const R625HS_44F3E0_FILE: &str = "\\nfs4\\frontend\\chat.c";
pub const R625HS_44F3E0_FMT: &str = "AMF=%d %s(%d) ";
pub const R625HS_44F3E0_67616C: [u32; 7] = [0; 7];
pub const R625HS_44F3E0_676168: [u32; 7] = [0; 7];

// ---------------------------------------------------------------------------
// sub_467B40: pending sound slot and 16-slot ring advance.
// ---------------------------------------------------------------------------
pub const R625HS_467B40_9E6D54: [u32; 7] = [4066, 3960, 3962, 4527, 4527, 2328, 5712];
pub const R625HS_467B40_684A2C: [u32; 7] = [0; 7];
pub const R625HS_467B40_68361C: [u32; 7] = [0; 7];
pub const R625HS_467B40_686064: [u32; 7] = [0; 7];
pub const R625HS_467B40_686054: [u32; 7] = [0; 7];
pub const R625HS_467B40_686060: [u32; 7] = [0; 7];
pub const R625HS_467B40_683448_ZERO: bool = true;

// ---------------------------------------------------------------------------
// sub_4FAAF0: HKLM "DEVELOP_MODE" registry string set.
// ---------------------------------------------------------------------------
pub const R625HS_4FAAF0_SUBKEY: &str = "SOFTWARE\\Electronic Arts\\Network Play System\\DLL";
pub const R625HS_4FAAF0_VALUE: &str = "DEVELOP_MODE";
pub const R625HS_4FAAF0_ACCEPT: [&str; 5] = ["ON", "1", "on", "yes", "YES"];

// ---------------------------------------------------------------------------
// sub_47A020: 20-byte message {12, index, three u32 globals}.
// ---------------------------------------------------------------------------
pub const R625HS_47A020_7C4D24: [u32; 7] = [0; 7];
pub const R625HS_47A020_7C4B54: [u32; 7] = [0; 7];
pub const R625HS_47A020_7C4B58: [u32; 7] = [0; 7];
pub const R625HS_47A020_7C4B5C: [u32; 7] = [0; 7];

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_pin(i: usize) {
        assert_eq!(R625HS_CODE_SHA256[i].len(), 64);
        assert_ne!(R625HS_CODE_FNV64[i], 0);
        assert!(R625HS_EAS[i] >= 0x0040_0000);
        assert!(R625HS_SIZES[i] >= 65);
    }

    // -- shared helpers ---------------------------------------------------
    fn approx(a: f32, b: f32, eps: f32) -> bool {
        (a - b).abs() <= eps
    }

    fn track_words() -> [u16; 300] {
        let mut w = [0xFFFFu16; 300];
        for (k, &v) in R625HS_435080_WORD_VALUES.iter().enumerate() {
            w[2 * k] = v;
        }
        w
    }

    #[test]
    fn r625hs_435080_track_table_projection() {
        assert_pin(0);
        assert_eq!(R625HS_EAS[0], 0x0043_5080);
        assert_eq!(R625HS_SIZES[0], 249);
        assert_eq!(R625HS_435080_OBJ_PTR[5], 0);
        assert_eq!(R625HS_435080_TRACK_INDEX, 133);
        assert_eq!(R625HS_435080_WORD_SHA256.len(), 64);
        assert_eq!(R625HS_435080_FAA8, 10.0);
        assert_eq!(R625HS_435080_FAAC, 6.0);
        assert_eq!(R625HS_435080_FA8C, 4.0);
        assert_eq!(R625HS_435080_FAA0, 0.0);
        assert_eq!(R625HS_435080_FAA4, 0.0);
        assert_eq!(R625HS_435080_FA94, 0.0);

        let mut w = track_words();
        let valid: Vec<u16> = w.iter().copied().filter(|&v| v != 0xFFFF).collect();
        let want = R625HS_435080_WORD_VALUES.to_vec();
        // Track word order starts at slot 45: [0..6, 128..135, 7].
        assert_eq!(valid, want);
        assert_eq!(w[1], 0xFFFF);
        assert_eq!(w.iter().filter(|&&v| v != 0xFFFF).count(), 16);
        w[2] = 0xFFFF;

        fn model(a1_first: u32, log: &mut Vec<String>) -> u32 {
            if a1_first <= 1 {
                log.push("4338F0".into());
            }
            log.push(format!(
                "437770(idx={},words=300)",
                R625HS_435080_TRACK_INDEX
            ));
            for v in [
                R625HS_435080_FAA0,
                R625HS_435080_FAA8,
                R625HS_435080_FAAC,
                R625HS_435080_FAA4,
            ] {
                log.push(format!("523520({v})"));
            }
            log.push(format!("5237A0(v5,v6,{})", R625HS_435080_FA8C));
            log.push(format!("5237A0(v3,v4,{})", R625HS_435080_FA8C));
            log.push("5395C0".into());
            0
        }

        for (first, has_guard) in [(0u32, true), (1, true), (2, false), (u32::MAX, false)] {
            let mut log = Vec::new();
            assert_eq!(model(first, &mut log), 0);
            assert_eq!(
                log.contains(&"4338F0".to_string()),
                has_guard,
                "first={first}"
            );
            assert_eq!(log.len(), if has_guard { 9 } else { 8 });
            assert_eq!(log[log.len() - 1], "5395C0");
        }
    }

    #[test]
    fn r625hs_44ada0_racer_delay_flag_clear() {
        assert_pin(1);
        assert_eq!(R625HS_44ADA0_EPS.to_bits(), 0x3E38_51EC);
        assert!(approx(R625HS_44ADA0_EPS, 0.18, 1e-7));
        assert_eq!(R625HS_44ADA0_GUARD_DUMP, [[0; 8]; 7]);
        assert_eq!(R625HS_44ADA0_808_DUMP[0], 98_210_072);
        assert_eq!(R625HS_44ADA0_808_DUMP[5], 0);
        assert_eq!(R625HS_44ADA0_748_DUMP[0], 133);

        #[derive(Clone, Copy)]
        struct Veh {
            guard_2508: u8,
            flag_2560: u8,
            ptr_808: u32,
            id_748: u32,
        }
        fn model(v: &mut Veh, a2: usize, a3: f64, log: &mut Vec<String>) {
            if v.guard_2508 == 0 {
                return;
            }
            let v5 = R625HS_44ADA0_EPS;
            log.push(format!("4497D0(a1,{a2},&{v5})"));
            if v.ptr_808 != 0 {
                log.push(format!("539A70(1,{a3},{v5},1,{})", v.id_748));
            }
            v.guard_2508 = 0;
            v.flag_2560 = 0;
        }

        for cap in 0..7 {
            let mut v = Veh {
                guard_2508: R625HS_44ADA0_GUARD_DUMP[cap][0],
                flag_2560: 0,
                ptr_808: R625HS_44ADA0_808_DUMP[cap],
                id_748: R625HS_44ADA0_748_DUMP[cap],
            };
            let mut log = Vec::new();
            model(&mut v, 0, 0.5, &mut log);
            assert!(log.is_empty(), "capture {cap} guard byte is 0");
            assert_eq!(v.guard_2508, 0);
        }

        let mut v = Veh {
            guard_2508: 1,
            flag_2560: 9,
            ptr_808: R625HS_44ADA0_808_DUMP[0],
            id_748: 133,
        };
        let mut log = Vec::new();
        model(&mut v, 0, 0.5, &mut log);
        assert_eq!(v.guard_2508, 0);
        assert_eq!(v.flag_2560, 0);
        assert_eq!(
            log,
            vec![
                format!("4497D0(a1,0,&{})", R625HS_44ADA0_EPS),
                format!("539A70(1,0.5,{},1,133)", R625HS_44ADA0_EPS),
            ]
        );

        let mut v = Veh {
            guard_2508: 1,
            flag_2560: 9,
            ptr_808: 0,
            id_748: 0,
        };
        let mut log = Vec::new();
        model(&mut v, 0, 0.5, &mut log);
        assert_eq!(log.len(), 1);
        assert_eq!(v.guard_2508, 0);
        assert_eq!(v.flag_2560, 0);
    }

    #[test]
    fn r625hs_4b19a0_extension_qfs_fsh_probe() {
        assert_pin(2);
        assert_eq!(R625HS_EXT_QFS, *b"qfs\0");
        assert_eq!(R625HS_EXT_FSH, *b"fsh\0");
        assert_eq!(R625HS_EXT_FMT, *b"%04d\0");

        fn model(path: &str, qfs_nonzero: bool, log: &mut Vec<String>) -> String {
            let dot = path.rfind('.').expect("path has extension");
            let mut out = path.to_string();
            let ext = if qfs_nonzero { "qfs" } else { "fsh" };
            out.replace_range(dot + 1.., ext);
            if qfs_nonzero {
                log.push("547DE0!=0:553B30(0x10)".into());
            } else {
                log.push("547DE0==0:548540(0x10)".into());
            }
            for i in 0..5 {
                log.push(format!("5334F0(3,{i:04},len=0x100)"));
            }
            log.push("545B30".into());
            out
        }

        let mut log = Vec::new();
        let out = model("DATA\\TRACKS\\UK\\TR.ini", true, &mut log);
        assert_eq!(out, "DATA\\TRACKS\\UK\\TR.qfs");
        assert_eq!(log[0], "547DE0!=0:553B30(0x10)");
        assert_eq!(log[1], "5334F0(3,0000,len=0x100)");
        assert_eq!(log[5], "5334F0(3,0004,len=0x100)");
        assert_eq!(log.last().unwrap(), "545B30");
        assert_eq!(log.len(), 7);

        let mut log = Vec::new();
        let out = model("DATA\\TRACKS\\UK\\TR.qfs", false, &mut log);
        assert_eq!(out, "DATA\\TRACKS\\UK\\TR.fsh");
        assert_eq!(log[0], "547DE0==0:548540(0x10)");
    }

    #[test]
    fn r625hs_561808_q16_16_decimal_format() {
        assert_pin(3);
        assert_eq!(R625HS_561808_DEFAULT_PREC, 4);

        // Re-implementation with explicit 32-bit arithmetic (matches mov/imul).
        fn fmt(a2: i32, prec_arg: i32) -> String {
            let prec = if prec_arg == -1 { 4 } else { prec_arg };
            let neg = a2 < 0;
            let abs = a2.wrapping_abs() as u32;
            let mut buf: Vec<u8> = Vec::new();
            if neg {
                buf.push(b'-');
            }
            let start = buf.len();
            buf.extend_from_slice((abs >> 16).to_string().as_bytes());
            let mut v15: u32 = abs & 0xFFFF;
            if prec != 0 {
                buf.push(b'.');
                for _ in 0..prec {
                    v15 = v15.wrapping_mul(10);
                    let digit = ((v15 >> 16) & 0xFF) as u8;
                    buf.push(b'0' + digit);
                    v15 &= 0xFFFF;
                }
            }
            if (v15 & 0x8000) != 0 {
                let mut i = buf.len();
                loop {
                    i -= 1;
                    if buf[i] == b'.' {
                        i -= 1;
                    }
                    if buf[i] != b'9' {
                        buf[i] += 1;
                        break;
                    }
                    buf[i] = b'0';
                    if i != start {
                        continue;
                    }
                    // Carry past the most significant digit.
                    buf[start] = b'1';
                    let mut j = start + 1;
                    while j < buf.len() && buf[j] == b'0' {
                        j += 1;
                    }
                    if j < buf.len() && buf[j] == b'.' {
                        buf[j] = b'0';
                        j += 1;
                        if j == buf.len() {
                            buf.push(b'.');
                        } else {
                            buf[j] = b'.';
                        }
                        j += 1;
                        while j < buf.len() && buf[j] == b'0' {
                            j += 1;
                        }
                        if j == buf.len() {
                            buf.push(b'0');
                        } else {
                            buf[j] = b'0';
                            buf.truncate(j + 1);
                        }
                    } else if j == buf.len() {
                        buf.push(b'0');
                    } else {
                        buf[j] = b'0';
                        buf.truncate(j + 1);
                    }
                    break;
                }
            }
            String::from_utf8(buf).unwrap()
        }

        assert_eq!(fmt(0, -1), "0.0000");
        assert_eq!(fmt(0x0001_8000, -1), "1.5000");
        assert_eq!(fmt(-0x0001_8000, -1), "-1.5000");
        assert_eq!(fmt(0x0000_8000, 2), "0.50");
        assert_eq!(fmt(0x0000_FF00, 2), "1.00");
        assert_eq!(fmt(-0x0000_8000, 2), "-0.50");
        assert_eq!(fmt(0x0009_99A0, 2), "9.60");
        assert_eq!(fmt(0x0009_FF00, 2), "10.00");
        assert_eq!(fmt(0x0000_8000, 0), "1");
        assert_eq!(fmt(0x0009_8000, 0), "10");
        assert_eq!(fmt(0x0009_0000, 0), "9");
        assert_eq!(fmt(i32::MIN, 4), "-32768.0000");
        assert_eq!(fmt(0x7FFF_FFFF, 0), "32768");
        assert_eq!(fmt(0x000A_0000, 3), "10.000");
        assert_eq!(fmt(-1, 1), "-0.0");
        assert_eq!(fmt(0x0001_0000, 1), "1.0");
    }

    #[test]
    fn r625hs_460de0_matrix_angle_extraction() {
        assert_pin(4);
        assert_eq!(R625HS_460DE0_TWO_PI.to_bits(), 0x4019_21FB_2C75_6DAF);
        assert_eq!(R625HS_460DE0_INV_TWO_PI.to_bits(), 0x3FC4_5F30_8DCD_99B8);
        assert!(approx(
            R625HS_460DE0_INV_TWO_PI as f32,
            1.0 / std::f32::consts::TAU,
            1e-7
        ));

        fn mul3(a: &[f32; 9], b: &[f32; 9]) -> [f32; 9] {
            let mut o = [0.0f32; 9];
            for r in 0..3 {
                for c in 0..3 {
                    o[r * 3 + c] =
                        (a[r * 3 + 1] * b[3 + c] + a[r * 3 + 0] * b[c]) + a[r * 3 + 2] * b[6 + c];
                }
            }
            o
        }

        fn model(a1: &[f32; 9], a2: f32) -> (f32, f32) {
            let mut v20 = -a2;
            if v20 < 0.0 {
                v20 += 1.0;
            }
            let s = (v20 * R625HS_460DE0_TWO_PI as f32).sin();
            let c = (v20 * R625HS_460DE0_TWO_PI as f32).cos();
            let m = [c, 0.0, -s, 0.0, 1.0, 0.0, s, 0.0, c];
            let p = mul3(a1, &m);
            let x = p[6];
            let sq = 1.0f32 - x * x;
            let r = sq.sqrt();
            let (v21, v24, v23, v26) = if r != 0.0 {
                let inv = 1.0f32 / r;
                (p[7] * inv, p[8] * inv, p[3] * inv, p[0] * inv)
            } else {
                (-p[5], p[4], 0.0, 1.0)
            };
            let k = R625HS_460DE0_INV_TWO_PI;
            let a3 = -((v24 as f64).atan2(v21 as f64) * k) as f32;
            let a4 = -((v26 as f64).atan2(v23 as f64) * k) as f32;
            (a3, a4)
        }

        let identity = [1.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let (a3, a4) = model(&identity, 0.0);
        assert!(approx(a3, -0.25, 1e-5), "a3={a3}");
        assert!(approx(a4, -0.25, 1e-5), "a4={a4}");
        let (a3, a4) = model(&identity, -0.25);
        assert!(approx(a3, -0.25, 1e-5), "a3={a3}");
        assert!(approx(a4, -0.25, 1e-5), "a4={a4}");

        let (sx, cx) = (0.3f32).sin_cos();
        let rx = [1.0, 0.0, 0.0, 0.0, cx, -sx, 0.0, sx, cx];
        let (a3, a4) = model(&rx, -0.25);
        assert!(approx(a3, 0.0, 1e-5), "a3={a3}");
        assert!(approx(a4, -0.5, 1e-5), "a4={a4}");

        let rz = [cx, -sx, 0.0, sx, cx, 0.0, 0.0, 0.0, 1.0];
        let (a3z, a4z) = model(&rz, -0.25);
        assert_eq!(a3z.is_finite(), true);
        assert_eq!(a4z.is_finite(), true);
    }

    #[test]
    fn r625hs_55c4b0_display_mode_normalization() {
        assert_pin(5);
        assert_eq!(R625HS_55C4B0_HOOK, [5_717_472; 7]);
        assert_eq!(R625HS_55C4B0_MODE[5], 5);
        assert_eq!(R625HS_55C4B0_9ED664, [640; 7]);
        assert_eq!(R625HS_55C4B0_9ED668, [480; 7]);
        assert_eq!(R625HS_55C4B0_9ED66C, [0; 7]);
        assert_eq!(R625HS_55C4B0_9EDAB0, [0; 7]);
        assert_eq!(R625HS_55C4B0_5C3908, [1; 7]);
        assert_eq!(R625HS_55C4B0_9ED650, [0; 7]);

        struct St {
            hook: u32,
            mode: u32,
            d664: u32,
            d668: u32,
            d66c: u32,
            dab0: u8,
            d908: u32,
            d650: u32,
        }
        fn model(
            st: &mut St,
            a1: i32,
            a2: i32,
            a3: i32,
            mut bcf0: impl FnMut() -> u32,
            mut bed0: impl FnMut(u32) -> (u32, u32),
            mut bb90: impl FnMut(u32) -> u32,
            mut be30: impl FnMut() -> (u32, u32),
            log: &mut Vec<String>,
        ) -> u32 {
            if st.hook != 0 {
                log.push(format!("hook({},{})", st.hook, a1));
                return 0x1234;
            }
            let mut v4 = a2 as u32;
            if a2 == 0 {
                v4 = 480;
            } else if a2 == -1 {
                v4 = 768;
            }
            let mut a3 = a3;
            if a3 == 0 || a3 == -1 || a3 == 15 {
                a3 = 16;
            }
            let mut v3 = st.mode;
            let mut result = 0u32;
            loop {
                st.mode = v3;
                loop {
                    let v6 = bcf0();
                    st.d664 = 640;
                    st.d668 = v4;
                    st.d66c = a3 as u32;
                    st.dab0 = a3 as u8;
                    let (r, v9) = bed0(v6);
                    result = r;
                    if result == 0 {
                        st.d908 = v9;
                        log.push("bed0=0:return".into());
                        return 0;
                    }
                    let r_bb = bb90(st.d650);
                    result = r_bb;
                    if r_bb == 0 {
                        break;
                    }
                    let (r3, v12) = be30();
                    result = r3;
                    if v12 != 0 {
                        log.push("be30-return".into());
                        return result;
                    }
                }
                if st.mode & 0x80 != 0 {
                    break;
                }
                v3 = (st.mode & 0xFFFF_0000) | ((st.mode | 0x80) & 0xFFFF);
                log.push("retry-with-0x80".into());
            }
            st.d908 = 0;
            log.push("exit".into());
            result
        }

        let mut st = St {
            hook: 5_717_472,
            mode: R625HS_55C4B0_MODE[0],
            d664: 640,
            d668: 480,
            d66c: 0,
            dab0: 0,
            d908: 1,
            d650: 0,
        };
        let mut log = Vec::new();
        let r = model(
            &mut st,
            1,
            2,
            3,
            || 0,
            |_| (0, 0),
            |_| 0,
            || (0, 0),
            &mut log,
        );
        assert_eq!(r, 0x1234);
        assert_eq!(log, vec!["hook(5717472,1)"]);
        assert_eq!(st.mode, 1);

        // a2=0 -> 480; a3=0 -> 16; bed0 returns 0 with v9=5.
        let mut st = St {
            hook: 0,
            mode: 1,
            d664: 0,
            d668: 0,
            d66c: 0,
            dab0: 0,
            d908: 1,
            d650: 0,
        };
        let mut log = Vec::new();
        let r = model(
            &mut st,
            0,
            0,
            0,
            || 1,
            |_| (0, 5),
            |_| 0,
            || (0, 0),
            &mut log,
        );
        assert_eq!(r, 0);
        assert_eq!(st.d664, 640);
        assert_eq!(st.d668, 480);
        assert_eq!(st.d66c, 16);
        assert_eq!(st.dab0, 16);
        assert_eq!(st.d908, 5);

        // bb90==0 on both outer passes: mode gains 0x80, d908 cleared.
        let mut st = St {
            hook: 0,
            mode: 1,
            d664: 0,
            d668: 0,
            d66c: 0,
            dab0: 0,
            d908: 1,
            d650: 0,
        };
        let mut log = Vec::new();
        let r = model(
            &mut st,
            -1,
            -1,
            15,
            || 1,
            |_| (9, 0),
            |_| 0,
            || (0, 0),
            &mut log,
        );
        assert_eq!(r, 0);
        assert_eq!(st.mode, 129);
        assert_eq!(st.d668, 768);
        assert_eq!(st.d66c, 16);
        assert_eq!(st.d908, 0);
        assert_eq!(log.iter().filter(|s| *s == "retry-with-0x80").count(), 1);

        // be30 returns (33, 1) -> immediate return 33.
        let mut st = St {
            hook: 0,
            mode: 1,
            d664: 0,
            d668: 0,
            d66c: 0,
            dab0: 0,
            d908: 1,
            d650: 0,
        };
        let mut log = Vec::new();
        let r = model(
            &mut st,
            0,
            1,
            1,
            || 1,
            |_| (9, 0),
            |_| 7,
            || (33, 1),
            &mut log,
        );
        assert_eq!(r, 33);
        assert_eq!(st.d668, 1);
        assert_eq!(st.d908, 1);
        assert_eq!(st.d66c, 1);
    }

    #[test]
    fn r625hs_4062d0_racer_visible_flag_pass() {
        assert_pin(6);
        assert_eq!(f32::from_bits(R625HS_4062D0_190_BITS), 190.0);
        assert_eq!(R625HS_4062D0_D07.to_bits(), 0x3FE6_6666_6666_6666);
        assert_eq!(R625HS_4062D0_D05.to_bits(), 0x3FE0_0000_0000_0000);
        assert_eq!(R625HS_4062D0_CFC, [0; 7]);
        assert_eq!(R625HS_4062D0_CF8, [0; 7]);
        assert_eq!(R625HS_4062D0_FLAGS_DUMP, [[0; 8]; 7]);
        assert_eq!(R625HS_4062D0_1524_DUMP, [[0; 8]; 7]);
        assert_eq!(R625HS_4062D0_684_DUMP, [[0; 8]; 7]);
        assert_eq!(R625HS_4062D0_504_DUMP[0][0], 5);
        assert_eq!(R625HS_4062D0_504_DUMP[0][1], 11);
        assert_eq!(R625HS_RACER_COUNT, [8, 8, 8, 8, 8, 0, 8]);
        assert_eq!(R625HS_4062D0_TABLE_PTR[0], 153_958_008);
        assert_eq!(R625HS_4062D0_TABLE_PTR[5], 0);
        assert_eq!(R625HS_4062D0_IDX0[0], 1065);

        #[derive(Clone, Copy)]
        struct R {
            b504: u8,
            d684: u32,
            d248: u32,
            f4: bool,
            flags: u8,
        }
        fn model(
            racers: &mut [R],
            a1_668: u32,
            cfc: u32,
            cf8: u32,
            mut blocked: impl FnMut(usize) -> bool,
            mut dist: impl FnMut(usize, u32) -> f32,
        ) -> usize {
            let mut v4 = 190.0f32;
            if cfc != 0 {
                v4 = (190.0f64 * R625HS_4062D0_D07) as f32;
            }
            if cf8 != 0 {
                v4 = (v4 as f64 * R625HS_4062D0_D05) as f32;
            }
            for i in 0..racers.len() {
                racers[i].flags &= !2u8;
                let mut v6 = false;
                if a1_668 == R625HS_RACER_PTRS[i] {
                    v6 = true;
                } else if !blocked(i) {
                    if racers[i].f4 {
                        v4 = 190.0;
                    }
                    if dist(i, racers[i].d248) < v4 {
                        v6 = true;
                    }
                }
                if v6 {
                    racers[i].flags |= 2;
                }
            }
            racers.len()
        }
        let mk = || -> Vec<R> {
            (0..8)
                .map(|i| R {
                    b504: R625HS_4062D0_504_DUMP[0][i],
                    d684: 0,
                    d248: 1065 + 3 * i as u32,
                    f4: false,
                    flags: 0,
                })
                .collect()
        };

        // Dump state: every flag byte is 0 before the pass and stays 0 when
        // every distance is >= 190 and a1+668 matches no racer.
        let mut r = mk();
        let n = model(&mut r, 0, 0, 0, |_| false, |_, _| 200.0);
        assert_eq!(n, 8);
        assert!(r.iter().all(|x| x.flags == 0));

        // Direct pointer match always sets bit 2.
        let mut r = mk();
        model(&mut r, R625HS_RACER_PTRS[2], 0, 0, |_| false, |_, _| 200.0);
        assert_eq!(r[2].flags, 2);
        assert!(r
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != 2)
            .all(|(_, x)| x.flags == 0));

        // Distance strictly below the 190 threshold.
        let mut r = mk();
        model(
            &mut r,
            0,
            0,
            0,
            |_| false,
            |i, _| if i == 0 { 189.9 } else { 190.0 },
        );
        assert_eq!(r[0].flags, 2);
        assert!(r.iter().skip(1).all(|x| x.flags == 0));

        // Threshold scaling: 190 * 0.7 * 0.5 = 66.5.
        let mut r = mk();
        model(&mut r, 0, 1, 1, |_| false, |_, _| 70.0);
        assert!(r.iter().all(|x| x.flags == 0));
        let mut r = mk();
        model(&mut r, 0, 1, 1, |_| false, |_, _| 66.0);
        assert!(r.iter().all(|x| x.flags == 2));

        // f4 != 0 resets the threshold to 190 for that racer, so a gap of 100
        // passes for it but not for the others (66.5 threshold).
        let mut r = mk();
        r[0].f4 = true;
        model(&mut r, 0, 1, 1, |_| false, |_, _| 100.0);
        assert_eq!(r[0].flags, 2);
        // v4 is a function-local that stays 190 for the remaining racers.
        assert_eq!(r[1].flags, 2);

        // Table bit 1 (mask 2) blocks the distance check but not the pointer match.
        let mut r = mk();
        model(&mut r, 0, 0, 0, |i| i == 3, |_, _| 1.0);
        assert_eq!(r[3].flags, 0);
        assert_eq!(r[0].flags, 2);
    }

    #[test]
    fn r625hs_54ac30_find_first_with_prefix() {
        assert_pin(7);
        assert_eq!(R625HS_54AC30_HANDLE, [u32::MAX; 7]);

        struct Fs {
            handle: u32,
            path: Vec<u8>,
            buf: Vec<u8>,
            idx: u32,
        }
        fn model(
            st: &mut Fs,
            a1: &str,
            files: &[(u32, &str)],
            log: &mut Vec<String>,
        ) -> Option<String> {
            if st.handle != u32::MAX {
                log.push(format!("FindClose({})", st.handle));
            }
            st.path = a1.as_bytes().to_vec();
            let mut i = st.path.len();
            let mut found = 0usize;
            while i > 0 {
                let ch = st.path[i - 1];
                if ch == b'\\' || ch == b':' {
                    found = i;
                    break;
                }
                i -= 1;
            }
            let idx = if found == 0 { 0 } else { found };
            st.idx = idx as u32;
            if files.is_empty() {
                st.handle = u32::MAX;
                return None;
            }
            for (k, &(attrs, name)) in files.iter().enumerate() {
                if k > 0 {
                    log.push("FindNextFile".into());
                }
                let mut b = st.path[..idx].to_vec();
                b.extend_from_slice(name.as_bytes());
                st.buf = b;
                let attrs = if attrs == 0 { 0x20 } else { attrs };
                if attrs != u32::MAX && (attrs & 0x10) == 0 {
                    st.handle = 1;
                    return Some(String::from_utf8(st.buf.clone()).unwrap());
                }
            }
            st.handle = u32::MAX;
            None
        }

        let mut st = Fs {
            handle: u32::MAX,
            path: Vec::new(),
            buf: Vec::new(),
            idx: 0,
        };
        let mut log = Vec::new();
        let got = model(
            &mut st,
            "C:\\DATA\\TRACKS\\UK\\TR.ini",
            &[(0x20, "TR.qfs")],
            &mut log,
        );
        assert_eq!(got.as_deref(), Some("C:\\DATA\\TRACKS\\UK\\TR.qfs"));
        assert_eq!(st.idx, 18);
        assert!(log.is_empty());

        let mut st = Fs {
            handle: 7,
            path: Vec::new(),
            buf: Vec::new(),
            idx: 0,
        };
        let mut log = Vec::new();
        let got = model(
            &mut st,
            "C:\\DATA\\TRACKS\\UK\\TR.ini",
            &[(0x10, "DIR"), (0x20, "TR.qfs")],
            &mut log,
        );
        assert_eq!(got.as_deref(), Some("C:\\DATA\\TRACKS\\UK\\TR.qfs"));
        assert_eq!(log, vec!["FindClose(7)", "FindNextFile"]);

        let mut st = Fs {
            handle: u32::MAX,
            path: Vec::new(),
            buf: Vec::new(),
            idx: 0,
        };
        let mut log = Vec::new();
        assert_eq!(model(&mut st, "TR.qfs", &[], &mut log), None);
        assert_eq!(st.handle, u32::MAX);
        assert_eq!(st.idx, 0);

        let mut log = Vec::new();
        let got = model(&mut st, "C:\\A\\B", &[(0x10, "D"), (0x10, "E")], &mut log);
        assert_eq!(got, None);
        assert_eq!(st.handle, u32::MAX);
        assert_eq!(log, vec!["FindNextFile"]);
    }

    #[test]
    fn r625hs_56d8c0_rgba_ramp() {
        assert_pin(8);
        assert_eq!(R625HS_56D8C0_5C448C, [16; 7]);
        assert_eq!(R625HS_56D8C0_5C712C, [0; 7]);

        fn model(base: (u8, u8, u8), byte_5c448c: u8, log: &mut Vec<String>) -> [u8; 64] {
            let (v8, v10, v9) = (base.0 as u32, base.1 as u32, base.2 as u32);
            let mut out = [0u8; 64];
            let (mut v2, mut v3, mut v4, mut v6) = (0u32, 0u32, 0u32, 0u32);
            for k in 0..16 {
                out[4 * k] = (v2 / 15) as u8;
                out[4 * k + 1] = (v3 / 15) as u8;
                out[4 * k + 2] = (v4 / 15) as u8;
                out[4 * k + 3] = (v6 / 15) as u8;
                v6 += 255;
                v2 += v8;
                v3 += v10;
                v4 += v9;
            }
            if byte_5c448c <= 8 {
                log.push("56D6E0(v1,5C712C+64)".into());
            }
            out
        }

        let mut log = Vec::new();
        let p = model((255, 128, 64), 16, &mut log);
        assert!(log.is_empty());
        for k in 0..16u32 {
            assert_eq!(p[4 * k as usize], (17 * k) as u8, "r{k}");
            assert_eq!(p[4 * k as usize + 1], (k * 128 / 15) as u8, "g{k}");
            assert_eq!(p[4 * k as usize + 2], (k * 64 / 15) as u8, "b{k}");
            assert_eq!(p[4 * k as usize + 3], (17 * k) as u8, "a{k}");
        }
        assert_eq!(p[3], 0);
        assert_eq!(p[63], 255);

        let mut log = Vec::new();
        let p = model((17, 17, 17), 8, &mut log);
        assert_eq!(log, vec!["56D6E0(v1,5C712C+64)"]);
        assert_eq!(&p[0..8], &[0, 0, 0, 0, 1, 1, 1, 17]);
    }

    #[test]
    fn r625hs_512e40_racer_buffer_release_loop() {
        assert_pin(9);
        assert_eq!(R625HS_512E40_COUNT, [8; 7]);
        assert!(R625HS_512E40_2676_IS_ZERO.iter().all(|&b| b));
        assert!(R625HS_512E40_1368_IS_ZERO.iter().all(|&b| b));
        assert_eq!(R625HS_512E40_2584[0][0], 96_136_032);
        assert_eq!(R625HS_512E40_2584[0][7], 101_749_160);
        assert_eq!(R625HS_512E40_2584[5], [0; 8]);

        fn model(
            n: usize,
            ptr2584: &[u32],
            mut v13_for: impl FnMut(usize) -> u32,
            log: &mut Vec<String>,
        ) -> usize {
            for i in 0..n {
                log.push(format!("444880({i})"));
                let v13 = v13_for(i);
                log.push(format!("plib_free(&v13={v13})"));
                log.push("plib_free(+2676=0)".into());
                log.push("plib_free(+1368=0)".into());
                if v13 != 0 {
                    let v15 = 0x1000u32 + v13;
                    log.push(format!("545990({v13})={v15}"));
                    log.push(format!("plib_free({v15})"));
                    log.push(format!("4ED8A0({},{} ,1.0)", ptr2584[i], v15));
                    log.push("545B30".into());
                }
            }
            log.push(format!("plib_malloc_(0,{n})"));
            n
        }

        let mut log = Vec::new();
        let r = model(8, &R625HS_512E40_2584[0], |_| 0, &mut log);
        assert_eq!(r, 8);
        assert_eq!(log.iter().filter(|s| *s == "plib_free(+2676=0)").count(), 8);
        assert_eq!(log.iter().filter(|s| *s == "444880(7)").count(), 1);
        assert!(log.iter().all(|s| !s.starts_with("4ED8A0")));

        let mut log = Vec::new();
        let r = model(
            8,
            &R625HS_512E40_2584[0],
            |i| if i == 2 { 0xABC } else { 0 },
            &mut log,
        );
        assert_eq!(r, 8);
        assert_eq!(
            log.iter()
                .filter(|s| *s == "4ED8A0(99114856,6844 ,1.0)")
                .count(),
            1
        );
        assert_eq!(log.iter().filter(|s| *s == "545B30").count(), 1);
        assert_eq!(log.iter().filter(|s| *s == "545990(2748)=6844").count(), 1);
    }

    #[test]
    fn r625hs_523fa0_pause_dialog_gate() {
        assert_pin(10);
        assert_eq!(R625HS_523FA0_7C4D40, [0; 7]);
        assert_eq!(R625HS_523FA0_7C4BEC, [0; 7]);
        assert_eq!(R625HS_523FA0_7C4D24, [0; 7]);
        assert_eq!(R625HS_523FA0_82650C, [1; 7]);
        assert_eq!(R625HS_523FA0_7C4D48, [1; 7]);
        assert_eq!(R625HS_523FA0_7C4D44, [8; 7]);

        fn model(
            d40: u32,
            bec: u32,
            d24: u32,
            w82650c: u16,
            d48: u32,
            d44: u32,
            racers: &[u32; 8],
            log: &mut Vec<String>,
        ) -> bool {
            if d40 == 0 || bec <= 1 {
                return false;
            }
            log.push("4FBF90(90,34,this,0)".into());
            log.push(format!("548660({d24})"));
            log.push("4FB400(0,[15,id],...,0xB2)".into());
            if w82650c != 0 {
                for i in d48..d44 {
                    if racers[i as usize] != 0 {
                        log.push(format!("548660({i})"));
                        log.push("54A790".into());
                        log.push(format!("4FB400(0,[15,{i}],...,0xB2)"));
                    }
                }
            }
            log.push("4FBF90(90,35,this,0)".into());
            true
        }

        let mut log = Vec::new();
        for cap in 0..7 {
            assert!(!model(
                R625HS_523FA0_7C4D40[cap],
                R625HS_523FA0_7C4BEC[cap],
                0,
                1,
                1,
                8,
                &R625HS_RACER_PTRS,
                &mut log
            ));
        }
        assert!(log.is_empty());

        let mut log = Vec::new();
        let r = model(1, 2, 3, 1, 1, 8, &R625HS_RACER_PTRS, &mut log);
        assert!(r);
        assert_eq!(log[0], "4FBF90(90,34,this,0)");
        assert_eq!(log[1], "548660(3)");
        assert_eq!(log.last().unwrap(), "4FBF90(90,35,this,0)");
        assert_eq!(log.iter().filter(|s| *s == "54A790").count(), 7);
        assert_eq!(
            log.iter().filter(|s| *s == "4FBF90(90,35,this,0)").count(),
            1
        );

        let mut racers = R625HS_RACER_PTRS;
        racers[4] = 0;
        let mut log = Vec::new();
        model(1, 2, 0, 1, 1, 8, &racers, &mut log);
        assert_eq!(log.iter().filter(|s| *s == "54A790").count(), 6);

        let mut log = Vec::new();
        model(1, 2, 0, 0, 1, 8, &racers, &mut log);
        assert_eq!(log.iter().filter(|s| *s == "54A790").count(), 0);
        assert_eq!(log.len(), 4);
    }

    #[test]
    fn r625hs_49d8f0_two_font_loads() {
        assert_pin(11);
        assert_eq!(R625HS_49D8F0_5C3998, [0; 7]);
        assert_eq!(R625HS_49D8F0_FONTS[0], "arial10b.ffn");
        assert_eq!(R625HS_49D8F0_FONTS[1], "galext18.ffn");

        struct St {
            d3998: u32,
            handle: [u32; 2],
            param: [u32; 2],
        }
        fn model(
            st: &mut St,
            prefix: &str,
            mut load: impl FnMut(&str) -> u32,
            mut init: impl FnMut(u32) -> u32,
            log: &mut Vec<String>,
        ) -> u32 {
            let old = st.d3998;
            st.d3998 = 16;
            log.push("49D850(this)".into());
            for i in 0..2 {
                let name = format!("{prefix}{}", R625HS_49D8F0_FONTS[i]);
                let v3 = load(&name);
                st.handle[i] = v3;
                log.push(format!("548540({name})={v3}"));
                if v3 != 0 {
                    let p = init(v3);
                    st.param[i] = p;
                    log.push(format!("5522A0({v3})={p}"));
                    log.push("552550".into());
                    log.push("552AA0(0,0,640,480)".into());
                }
            }
            st.d3998 = old;
            old
        }

        let mut st = St {
            d3998: 0,
            handle: [0; 2],
            param: [0; 2],
        };
        let mut log = Vec::new();
        let r = model(
            &mut st,
            "DATA\\",
            |n| if n.ends_with("arial10b.ffn") { 123 } else { 0 },
            |_| 456,
            &mut log,
        );
        assert_eq!(r, 0);
        assert_eq!(st.d3998, 0);
        assert_eq!(st.handle, [123, 0]);
        assert_eq!(st.param, [456, 0]);
        assert_eq!(log[1], "548540(DATA\\arial10b.ffn)=123");
        assert_eq!(
            log.iter().filter(|s| *s == "552AA0(0,0,640,480)").count(),
            1
        );
        assert_eq!(log[2], "5522A0(123)=456");
        assert_eq!(log.last().unwrap(), "548540(DATA\\galext18.ffn)=0");

        let mut st = St {
            d3998: 5,
            handle: [0; 2],
            param: [0; 2],
        };
        let mut log = Vec::new();
        let r = model(&mut st, "", |_| 1, |_| 2, &mut log);
        assert_eq!(r, 5);
        assert_eq!(st.d3998, 5);
        assert_eq!(st.handle, [1, 1]);
        assert_eq!(log.iter().filter(|s| *s == "552550").count(), 2);
    }

    #[test]
    fn r625hs_530530_argb_nearest_resample() {
        assert_pin(12);
        assert_eq!(R625HS_EAS[12], 0x0053_0530);
        assert_eq!(R625HS_SIZES[12], 253);
        // 0x5305e7 and $0xff000000 / 0x5305ec cmp $0xff: masked value can never
        // equal 0xff, so *a7 is set to 1 on every pixel. The model keeps that.
        fn model(
            src: &[u32],
            src_w: usize,
            src_h: usize,
            dst_w: usize,
            dst_h: usize,
            log: &mut Vec<String>,
        ) -> (Vec<u32>, u32) {
            let mut out = Vec::new();
            let mut flag = 0u32;
            let v13 = (src_h as f64 / dst_h as f64) as f32;
            let mut row_step = 0f32;
            for i in 0..dst_h {
                let _ = row_step;
                let row = (i as f64 * v13 as f64).trunc() as usize;
                let base = row * src_w;
                let mut v14 = 0f32;
                let v12 = (src_w as f64 / dst_w as f64) as f32;
                for _j in 0..dst_w {
                    let idx = (v14 as f64).trunc() as usize;
                    let px = src[base + idx];
                    if (px & 0xFF00_0000) != 0xFF {
                        flag = 1;
                    }
                    out.push(px);
                    v14 = v14 + v12;
                }
                row_step += 1.0;
            }
            let _ = log;
            (out, flag)
        }

        // 4x2 -> 2x3: rows 0,0,1; cols 0,2.
        let src = [0x11u32, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88];
        let (out, flag) = model(&src, 4, 2, 2, 3, &mut Vec::new());
        assert_eq!(out, vec![0x11, 0x33, 0x11, 0x33, 0x55, 0x77]);
        assert_eq!(flag, 1, "masked alpha can never equal 0xff");

        let src_full = [0xFF00_0001u32, 0xFF00_0002, 0xFF00_0003, 0xFF00_0004];
        let (out, flag) = model(&src_full, 2, 2, 2, 2, &mut Vec::new());
        assert_eq!(out, src_full);
        assert_eq!(flag, 1);

        // 3x1 -> 5x1: column multipliers 0.6 truncated -> 0,0,1,1,2.
        let src3 = [10u32, 20, 30];
        let (out, _) = model(&src3, 3, 1, 5, 1, &mut Vec::new());
        assert_eq!(out, vec![10, 10, 20, 20, 30]);

        // Identity sizes still go through the same loop.
        let (out, _) = model(&src3, 3, 1, 3, 1, &mut Vec::new());
        assert_eq!(out, src3);
    }

    #[test]
    fn r625hs_5308f0_rgb16_nearest_or_copy() {
        assert_pin(13);
        fn model(src: &[u16], src_w: usize, src_h: usize, dst_w: usize, dst_h: usize) -> Vec<u16> {
            if src_w == dst_w && src_h == dst_h {
                return src[..src_w * src_h].to_vec();
            }
            let mut out = Vec::with_capacity(dst_w * dst_h);
            let v13 = (src_w as f64 / dst_w as f64) as f32;
            let v12 = (src_h as f64 / dst_h as f64) as f32;
            for i in 0..dst_h {
                let row = (i as f64 * v12 as f64).trunc() as usize;
                let base = row * src_w;
                let mut v14 = 0f32;
                let step = (src_w as f64 / dst_w as f64) as f32;
                for _ in 0..dst_w {
                    let idx = (v14 as f64).trunc() as usize;
                    out.push(src[base + idx]);
                    v14 += step;
                }
            }
            let _ = v13;
            out
        }
        let src = [0x1001u16, 0x1002, 0x2001, 0x2002];
        // 2x2 -> 3x3.
        let out = model(&src, 2, 2, 3, 3);
        assert_eq!(
            out,
            vec![0x1001, 0x1001, 0x1002, 0x1001, 0x1001, 0x1002, 0x2001, 0x2001, 0x2002]
        );
        // same size -> memcpy of 2*w*h bytes.
        assert_eq!(model(&src, 2, 2, 2, 2), src);
        assert_eq!(model(&src, 2, 2, 2, 2).len() * 2, 2 * 2 * 2);
        // 4x1 -> 2x1: indices 0 (0.0), 2 (2.0).
        let src4 = [1u16, 2, 3, 4];
        assert_eq!(model(&src4, 4, 1, 2, 1), vec![1, 3]);
    }

    #[test]
    fn r625hs_fptc_timer_accumulator_and_delays() {
        assert_pin(14);
        assert_eq!(R625HS_EAS[14], 0x0054_8850);
        assert_eq!(R625HS_NAMES[14], "fptc");
        assert_eq!(R625HS_SIZES[14], 253);
        assert_eq!(R625HS_FPTC_PERIOD, 512_000);
        assert_eq!(R625HS_FPTC_ACC, [28672, 20480, 61440, 0, 0, 20480, 40960]);
        assert_eq!(R625HS_FPTC_ACTIVE, [128; 7]);
        assert_eq!(R625HS_FPTC_MISSED, [0; 7]);
        assert_eq!(R625HS_FPTC_397C, [128; 7]);
        assert_eq!(R625HS_FPTC_5C3A8C, [0; 7]);
        assert_eq!(R625HS_FPTC_UPERIOD, [1; 7]);
        assert_eq!(R625HS_FPTC_UTIMER[0], 65_104);
        assert_eq!(R625HS_FPTC_D10[0], 2932);
        assert_eq!(R625HS_FPTC_D30[0], 3496);

        struct S {
            acc: u32,
            period: u32,
            time: u32,
            active: u32,
            missed: u32,
            d397c: u32,
            d10: u32,
            d8c: u32,
            d30: u32,
        }
        fn step(
            s: &mut S,
            tick: u32,
            set_event: impl FnOnce(u32, u32) -> u32,
            log: &mut Vec<String>,
        ) {
            let sum = s.acc.wrapping_add(s.period);
            let v5 = sum >> 16;
            s.acc = sum & 0xFFFF;
            s.time = s.time.wrapping_add(v5);
            if s.active != 0 {
                let mut v6 = s.time.wrapping_sub(tick).wrapping_sub(1) as i32;
                if v6 < 1 {
                    if v6 < -1000 {
                        s.time = tick.wrapping_add(1);
                        s.missed = s.missed.wrapping_add(1);
                    }
                    v6 = 1;
                }
                let r = set_event(v6 as u32, s.period);
                if r == 0 {
                    s.d397c = 0;
                    s.active = 0;
                    log.push("timeEndPeriod(1)".into());
                }
            }
            if s.d10 != 0 && s.d8c == 0 {
                log.push(format!("delay({})", s.d10));
            }
            if s.d30 != 0 {
                log.push(format!("delay({})", s.d30));
            }
            log.push("5563D0".into());
        }

        let expect = [
            (8u32, 16384u32),
            (8, 8192),
            (8, 49152),
            (7, 53248),
            (7, 53248),
            (8, 8192),
            (8, 28672),
        ];
        for cap in 0..7 {
            let mut s = S {
                acc: R625HS_FPTC_ACC[cap] as u32,
                period: R625HS_FPTC_PERIOD,
                time: R625HS_FPTC_TIME[cap],
                active: R625HS_FPTC_ACTIVE[cap],
                missed: R625HS_FPTC_MISSED[cap],
                d397c: R625HS_FPTC_397C[cap],
                d10: R625HS_FPTC_D10[cap],
                d8c: R625HS_FPTC_5C3A8C[cap],
                d30: R625HS_FPTC_D30[cap],
            };
            let sum = s.acc.wrapping_add(s.period);
            assert_eq!((sum >> 16, sum & 0xFFFF), expect[cap], "capture {cap}");
            // tick == time -> v6 = -1 -> clamped to 1; timeSetEvent returns 0.
            let tick = s.time;
            let mut log = Vec::new();
            step(&mut s, tick, |_d, _p| 0, &mut log);
            assert_eq!(s.acc, expect[cap].1);
            assert_eq!(s.time, R625HS_FPTC_TIME[cap].wrapping_add(expect[cap].0));
            assert_eq!(s.active, 0);
            assert_eq!(s.d397c, 0);
            assert_eq!(s.missed, 0);
            assert_eq!(
                log,
                vec![
                    "timeEndPeriod(1)".to_string(),
                    format!("delay({})", R625HS_FPTC_D10[cap]),
                    format!("delay({})", R625HS_FPTC_D30[cap]),
                    "5563D0".to_string()
                ]
            );
        }

        let mk = || S {
            acc: 0,
            period: 65536,
            time: 1000,
            active: 5,
            missed: 0,
            d397c: 9,
            d10: 0,
            d8c: 0,
            d30: 0,
        };
        // v6 = -1001 -> stale timer: time=tick+1, missed++, v6=1.
        let mut s = mk();
        let mut got = None;
        let mut log = Vec::new();
        step(
            &mut s,
            2001,
            |d, p| {
                got = Some((d, p));
                7
            },
            &mut log,
        );
        assert_eq!(got, Some((1, 65536)));
        assert_eq!(s.time, 2002);
        assert_eq!(s.missed, 1);
        assert_eq!(s.active, 5);
        assert_eq!(s.d397c, 9);
        assert_eq!(s.acc, 0);

        // v6 = 99 >= 1: no clamp, event delay 99.
        let mut s = mk();
        let mut got = None;
        let mut log = Vec::new();
        step(
            &mut s,
            900,
            |d, p| {
                got = Some((d, p));
                7
            },
            &mut log,
        );
        assert_eq!(got, Some((100, 65536)));
        assert_eq!(s.missed, 0);
        assert_eq!(s.time, 1001);

        // v6 = 0 (time-tick-1==0) -> clamped to 1, not stale.
        let mut s = mk();
        let mut got = None;
        let mut log = Vec::new();
        step(
            &mut s,
            999,
            |d, p| {
                got = Some((d, p));
                0
            },
            &mut log,
        );
        assert_eq!(got, Some((1, 65536)));
        assert_eq!(s.missed, 0);
        assert_eq!(s.active, 0);
        assert_eq!(s.d397c, 0);

        // delays: 9E6D10 skipped when 5C3A8C != 0, 9E6D30 always.
        let mut s = mk();
        s.d10 = 123;
        s.d30 = 456;
        s.active = 0;
        let mut log = Vec::new();
        step(&mut s, 0, |_, _| 1, &mut log);
        assert_eq!(log, vec!["delay(123)", "delay(456)", "5563D0"]);
        let mut s = mk();
        s.d10 = 123;
        s.d30 = 456;
        s.active = 0;
        s.d8c = 1;
        let mut log = Vec::new();
        step(&mut s, 0, |_, _| 1, &mut log);
        assert_eq!(log, vec!["delay(456)", "5563D0"]);
    }

    #[test]
    fn r625hs_40c1b0_near_flag_and_gap_peak() {
        assert_pin(15);
        assert_eq!(R625HS_40C1B0_COUNT, [8, 8, 8, 8, 8, 0, 8]);
        assert_eq!(R625HS_40C1B0_504[0], 5);
        assert_eq!(R625HS_40C1B0_504[1], 11);
        assert_eq!(R625HS_40C1B0_684, [0; 8]);
        assert_eq!(R625HS_40C1B0_2084[0], 0.158062);
        assert_eq!(R625HS_40C1B0_2084[5], 4.148335);
        assert_eq!(R625HS_40C1B0_1460[0], 6_075_784);
        assert_eq!(R625HS_40C1B0_1460[7], 6_076_512);

        #[derive(Clone, Copy)]
        struct R {
            b504: u8,
            d684: u32,
            f2084: f32,
            gap: f32,
        }
        fn model(
            a1_b1733: &mut u8,
            a1_d248: u32,
            racers: &mut [R],
            result: f64,
            mut dist: impl FnMut(usize, u32) -> i32,
            log: &mut Vec<String>,
        ) -> f64 {
            *a1_b1733 &= !2u8;
            let v7 = a1_d248;
            for i in 0..racers.len() {
                let skip =
                    (racers[i].b504 & 1) != 0 && (racers[i].d684 == 3 || racers[i].d684 == 4);
                if skip {
                    continue;
                }
                let v8 = dist(i, v7);
                let v3 = v8.abs();
                if v3 <= 65 {
                    *a1_b1733 |= 2;
                }
                if v3 <= 50 {
                    log.push(format!("41D600({i})"));
                    let v9 = racers[i].f2084 - result as f32;
                    if racers[i].gap < v9 {
                        racers[i].gap = v9;
                    }
                }
            }
            result
        }

        let mut r: Vec<R> = (0..8)
            .map(|i| R {
                b504: R625HS_40C1B0_504[i],
                d684: R625HS_40C1B0_684[i],
                f2084: R625HS_40C1B0_2084[i],
                gap: 0.0,
            })
            .collect();
        let mut b = 0u8;
        let mut log = Vec::new();
        let ret = model(&mut b, 1065, &mut r, 0.25, |_, _| 100, &mut log);
        assert_eq!(ret, 0.25);
        assert_eq!(b, 0);
        assert!(log.is_empty());
        assert!(r.iter().all(|x| x.gap == 0.0));

        let mut b = 0xFFu8;
        let mut r2 = r.clone();
        let mut log = Vec::new();
        model(&mut b, 1065, &mut r2, 0.0, |_, _| 100, &mut log);
        assert_eq!(b, 0xFD);
        assert!(log.is_empty());

        let mut b = 0u8;
        let mut r3 = r.clone();
        let mut log = Vec::new();
        model(&mut b, 1065, &mut r3, 0.0, |_, _| 40, &mut log);
        assert_eq!(b, 2);
        assert_eq!(log.len(), 8);
        assert_eq!(r3[0].gap.to_bits(), R625HS_40C1B0_2084[0].to_bits());
        assert_eq!(r3[7].gap.to_bits(), R625HS_40C1B0_2084[7].to_bits());

        // result=0.1 subtracts from 2084 before the max update.
        let mut b = 0u8;
        let mut r4 = r.clone();
        let mut log = Vec::new();
        model(&mut b, 1065, &mut r4, 0.1, |_, _| 40, &mut log);
        assert!(approx(r4[0].gap, R625HS_40C1B0_2084[0] - 0.1, 1e-5));

        // Existing gap larger than candidate stays.
        let mut r5 = r.clone();
        r5[0].gap = 10.0;
        let mut b = 0u8;
        let mut log = Vec::new();
        model(&mut b, 1065, &mut r5, 0.0, |_, _| 40, &mut log);
        assert_eq!(r5[0].gap, 10.0);

        // 504 bit0 + d684 == 3/4 skips the entry completely.
        let mut r6 = r.clone();
        r6[0].d684 = 3;
        let mut b = 0u8;
        let mut log = Vec::new();
        model(&mut b, 1065, &mut r6, 0.0, |_, _| 40, &mut log);
        assert_eq!(log.len(), 7);
        assert!(log.iter().all(|s| s != "41D600(0)"));
        assert_eq!(b, 2, "other racers still set the flag");
    }

    #[test]
    fn r625hs_4496d0_scale_clamp() {
        assert_pin(16);
        assert_eq!(
            f64::from_bits(R625HS_4496D0_THRESHOLD_DBL).to_bits(),
            0.9f64.to_bits()
        );
        assert_eq!(f32::from_bits(R625HS_4496D0_CLAMP_BITS), 0.8);
        assert_eq!(R625HS_4496D0_661A7C, [0; 7]);
        assert_eq!(R625HS_4496D0_7C4CD4, [0; 7]);
        assert_eq!(R625HS_4496D0_420, [[0; 8]; 7]);
        assert!(R625HS_4496D0_F80[0] > 0.9);
        assert!(R625HS_4496D0_F80[4] > 0.9);

        struct R {
            f80: f32,
            w420: u16,
            f568: [f32; 4],
            b1449: u8,
            d2572: u32,
        }
        fn model(
            r: &mut R,
            flag_a7c: u32,
            ret_401530: bool,
            v7: u32,
            d7c4cd4: u32,
            log: &mut Vec<String>,
        ) {
            if flag_a7c != 0 {
                log.push("430450".into());
            }
            if !(r.f80 > f64::from_bits(R625HS_4496D0_THRESHOLD_DBL) as f32) {
                return;
            }
            if r.w420 != 0 {
                return;
            }
            log.push("401530".into());
            if !ret_401530 {
                return;
            }
            log.push("527010".into());
            if v7 == 0 {
                return;
            }
            log.push("526D90".into());
            r.b1449 |= 1;
            r.d2572 |= v7;
            log.push("4103E0".into());
            if d7c4cd4 == 0 || d7c4cd4 == 2 {
                for i in 0..4 {
                    if (v7 & (1 << i)) != 0 {
                        let clamp = f32::from_bits(R625HS_4496D0_CLAMP_BITS);
                        if r.f568[i] < clamp {
                            r.f568[i] = clamp;
                        }
                        log.push(format!("max568({i},{clamp})"));
                    }
                }
            }
        }
        let mk = || R {
            f80: R625HS_4496D0_F80[0],
            w420: 0,
            f568: [0.0; 4],
            b1449: 0,
            d2572: 0,
        };

        let mut r = mk();
        let mut log = Vec::new();
        model(&mut r, 0, true, 5, 0, &mut log);
        assert_eq!(r.b1449, 1);
        assert_eq!(r.d2572, 5);
        assert_eq!(r.f568, [0.8, 0.0, 0.8, 0.0]);
        assert_eq!(
            log,
            vec![
                "401530",
                "527010",
                "526D90",
                "4103E0",
                "max568(0,0.8)",
                "max568(2,0.8)"
            ]
        );

        // 0.9 exactly is rejected (jbe after fcompl).
        let mut r = mk();
        r.f80 = 0.9;
        let mut log = Vec::new();
        model(&mut r, 0, true, 5, 0, &mut log);
        assert!(log.is_empty());
        assert_eq!(r.b1449, 0);

        let mut r = mk();
        r.f80 = f32::from_bits(0.9f32.to_bits() + 1);
        let mut log = Vec::new();
        model(&mut r, 0, true, 5, 0, &mut log);
        assert_eq!(r.b1449, 1);

        let mut r = mk();
        r.w420 = 1;
        let mut log = Vec::new();
        model(&mut r, 0, true, 5, 0, &mut log);
        assert!(log.is_empty());

        let mut r = mk();
        let mut log = Vec::new();
        model(&mut r, 0, false, 5, 0, &mut log);
        assert_eq!(log, vec!["401530"]);
        assert_eq!(r.b1449, 0);

        let mut r = mk();
        let mut log = Vec::new();
        model(&mut r, 0, true, 0, 0, &mut log);
        assert_eq!(log, vec!["401530", "527010"]);
        assert_eq!(r.d2572, 0);

        // 7C4CD4 == 1 skips the clamp loop but still sets the flags.
        let mut r = mk();
        let mut log = Vec::new();
        model(&mut r, 1, true, 5, 1, &mut log);
        assert_eq!(r.f568, [0.0; 4]);
        assert_eq!(r.d2572, 5);
        assert!(log.contains(&"430450".to_string()));

        let mut r = mk();
        let mut log = Vec::new();
        model(&mut r, 0, true, 5, 2, &mut log);
        assert_eq!(r.f568, [0.8, 0.0, 0.8, 0.0]);

        // Existing value above 0.8 stays; disassembly has no write at +1384.
        let mut r = mk();
        r.f568 = [0.85, 0.79, 0.8, 0.0];
        let mut log = Vec::new();
        model(&mut r, 0, true, 0xF, 0, &mut log);
        assert_eq!(r.f568, [0.85, 0.8, 0.8, 0.8]);
    }

    #[test]
    fn r625hs_44efe0_racer_array_reset() {
        assert_pin(17);
        assert_eq!(R625HS_44EFE0_7C4BEC, [0; 7]);
        assert_eq!(R625HS_44EFE0_7C4D24, [0; 7]);
        assert_eq!(R625HS_44EFE0_661D08[0], 6_692_248);
        assert_eq!(R625HS_44EFE0_661D08[5], 0);
        assert_eq!(R625HS_44EFE0_661D10[0], 6_692_248);
        assert_eq!(R625HS_44EFE0_RACER0_492, [0; 7]);

        struct G {
            bec: u32,
            d24: u32,
            count: u32,
            racers: [u32; 8],
            racer0_492: u32,
            bf4: u32,
            be4: u32,
            d08: u32,
            d10: u32,
            d18: [u32; 8],
            d58: [u32; 8],
        }
        fn model(g: &mut G, log: &mut Vec<String>) -> u32 {
            let v1 = if g.bec == 1 {
                g.racers[0]
            } else {
                g.racers[g.d24 as usize]
            };
            g.d08 = v1;
            if g.racer0_492 != 0 {
                log.push(format!("40BDF0({},{},this)", g.d10, g.d08));
                log.push("445DF0".into());
            }
            for i in 0..g.count as usize {
                g.d18[i] = g.racers[i];
                g.d58[i] = g.racers[i];
            }
            let mut result = 0;
            for j in 0..g.count as usize {
                log.push(format!("4448D0({j})"));
                log.push(format!("4194F0({j})"));
                log.push(format!("4442A0({j})"));
                if g.bf4 != 4 {
                    log.push(format!("444880({j})"));
                }
                result = j as u32;
            }
            if g.bf4 == 4 && g.be4 >= 2 {
                log.push("512E40".into());
                return 0x512E40;
            }
            result
        }

        let mut g = G {
            bec: 0,
            d24: 0,
            count: 8,
            racers: R625HS_RACER_PTRS,
            racer0_492: 0,
            bf4: 0,
            be4: 0,
            d08: 0,
            d10: 6_692_248,
            d18: [0; 8],
            d58: [0; 8],
        };
        let mut log = Vec::new();
        let r = model(&mut g, &mut log);
        assert_eq!(r, 7);
        assert_eq!(g.d08, R625HS_RACER_PTRS[0]);
        assert_eq!(g.d18, R625HS_RACER_PTRS);
        assert_eq!(g.d58, R625HS_RACER_PTRS);
        assert_eq!(log.len(), 32);
        assert_eq!(log.iter().filter(|s| *s == "444880(0)").count(), 1);
        assert!(log.iter().all(|s| !s.starts_with("40BDF0")));

        let mut g = G {
            bec: 1,
            d24: 5,
            count: 8,
            racers: R625HS_RACER_PTRS,
            racer0_492: 1,
            bf4: 4,
            be4: 2,
            d08: 0,
            d10: 6_692_248,
            d18: [0; 8],
            d58: [0; 8],
        };
        let mut log = Vec::new();
        let r = model(&mut g, &mut log);
        assert_eq!(r, 0x512E40);
        assert_eq!(g.d08, R625HS_RACER_PTRS[0], "bec==1 forces index 0");
        assert_eq!(log[0], format!("40BDF0(6692248,6692248,this)"));
        assert_eq!(log[1], "445DF0");
        assert!(log.iter().all(|s| !s.starts_with("444880")));
        assert_eq!(log.last().unwrap(), "512E40");

        let mut g = G {
            bec: 0,
            d24: 5,
            count: 8,
            racers: R625HS_RACER_PTRS,
            racer0_492: 0,
            bf4: 4,
            be4: 1,
            d08: 0,
            d10: 6_692_248,
            d18: [0; 8],
            d58: [0; 8],
        };
        let mut log = Vec::new();
        let r = model(&mut g, &mut log);
        assert_eq!(r, 7);
        assert_eq!(g.d08, R625HS_RACER_PTRS[5]);
        assert!(log.iter().all(|s| *s != "512E40"));
    }

    #[test]
    fn r625hs_50f4f0_threshold_and_update_chain() {
        assert_pin(18);
        assert_eq!(R625HS_50F4F0_TABLE[0], 300.0);
        assert_eq!(R625HS_50F4F0_TABLE[12], 150.0);
        assert_eq!(R625HS_50F4F0_TABLE[24], 25.0);
        assert_eq!(R625HS_50F4F0_TABLE[35], 0.18);
        assert_eq!(R625HS_50F4F0_7C3D2C, [0; 7]);
        assert_eq!(R625HS_50F4F0_686370, [0, 0, 1, 0, 0, 0, 0]);
        assert_eq!(R625HS_50F4F0_8287C8, [1; 7]);
        assert_eq!(R625HS_50F4F0_86FA94, [0.0; 7]);

        struct S {
            b4: u8,
            d496: i32,
            d492: i32,
        }
        fn model(
            s: &mut S,
            a2_v: u32,
            v4: f32,
            d3d2c: u32,
            d8287c8: u32,
            d686370: u32,
            fa94: f32,
            log: &mut Vec<String>,
        ) {
            if s.b4 == 0 {
                return;
            }
            s.d496 = 0;
            let idx = (12 * a2_v + 4 * d3d2c) as usize;
            if v4 <= R625HS_50F4F0_TABLE[idx] {
                s.d492 = 1;
                log.push("4EFE80".into());
                log.push("4F0080".into());
                log.push(format!(
                    "4F0190({})",
                    if d686370 == 0 { 0x686370 } else { d686370 }
                ));
                match s.d492 {
                    0..=3 => log.push("522AD0".into()),
                    _ => {}
                }
                log.push("4EFF00".into());
                if d8287c8 == 0 {
                    log.push("522F70".into());
                }
                let v2 = s.d496 as f32 - fa94;
                log.push(format!("4EFEA0({a2_v},{v2})"));
            }
        }

        let mut s = S {
            b4: 1,
            d496: 99,
            d492: 0,
        };
        let mut log = Vec::new();
        model(&mut s, 0, 300.0, 0, 1, 0, 0.0, &mut log);
        assert_eq!(s.d492, 1);
        assert_eq!(s.d496, 0);
        assert_eq!(
            log,
            vec![
                "4EFE80".to_string(),
                "4F0080".to_string(),
                format!("4F0190({})", 0x686370u32),
                "522AD0".to_string(),
                "4EFF00".to_string(),
                "4EFEA0(0,0)".to_string()
            ]
        );

        let mut s = S {
            b4: 1,
            d496: 7,
            d492: 0,
        };
        let mut log = Vec::new();
        model(&mut s, 0, 300.5, 0, 1, 0, 0.0, &mut log);
        assert_eq!(s.d492, 0);
        assert_eq!(s.d496, 0);
        assert!(log.is_empty());

        let mut s = S {
            b4: 1,
            d496: 0,
            d492: 0,
        };
        let mut log = Vec::new();
        model(&mut s, 1, 150.0, 0, 0, 1, 0.5, &mut log);
        assert_eq!(s.d492, 1);
        assert!(log.contains(&"522F70".to_string()));
        assert!(log.contains(&"4EFEA0(1,-0.5)".to_string()));

        let mut s = S {
            b4: 0,
            d496: 5,
            d492: 5,
        };
        let mut log = Vec::new();
        model(&mut s, 0, 0.0, 0, 0, 0, 0.0, &mut log);
        assert!(log.is_empty());
        assert_eq!(s.d496, 5);
        assert_eq!(s.d492, 5);
    }

    #[test]
    fn r625hs_427710_heading_counter_triggers() {
        assert_pin(19);
        assert_eq!(R625HS_427710_TABLE_BITS[4], 0x3E02_870F);
        assert_eq!(R625HS_427710_TABLE_BITS[5], 0xB800_AC8A);
        assert_eq!(R625HS_427710_TABLE_BITS[6], 0xBD03_E000);
        assert_eq!(R625HS_427710_TABLE_BITS[1], 0);
        assert_eq!(f32::from_bits(R625HS_427710_TABLE_BITS[4]), 0.12746833);
        assert!(f32::from_bits(R625HS_427710_TABLE_BITS[5]) < 0.0);
        assert_eq!(R625HS_427710_7C4CF0, [0; 7]);
        assert_eq!(R625HS_427710_7C4BF4, [0; 7]);
        assert_eq!(R625HS_427710_7C4CA0, [0; 7]);

        #[derive(Clone, Copy)]
        struct R {
            b504: u8,
            d684: u32,
            d248: u32,
            d2568: i32,
            w420: u16,
            d2348: u32,
        }
        fn model(
            r: &mut R,
            g_bf4: u32,
            g_ca0: u32,
            cf0: u32,
            v4: f32,
            log: &mut Vec<String>,
        ) -> i32 {
            if ((r.b504 & 1) != 0 && r.d684 == 3) || (g_bf4 == 3 && g_ca0 == 1) {
                r.d2568 = 0;
                log.push("reset-gate".into());
                return 0;
            }
            log.push(format!("5470C0(table[{}])", r.d248));
            let v4 = if cf0 != 0 { -v4 } else { v4 };
            if v4 >= 0.0 {
                r.d2568 = 0;
                log.push("zero".into());
                return 0;
            }
            if r.w420 == 0 && r.d2348 == 0 && (r.b504 & 0x20) == 0 {
                r.d2568 += 1;
                log.push(format!("inc={}", r.d2568));
                if (64..148).contains(&r.d2568) && (r.d2568 & 0x1F) == 0 {
                    log.push(format!("42E170({})", r.d2568));
                }
            }
            1
        }
        let mk = || R {
            b504: 5,
            d684: 0,
            d248: 1065,
            d2568: 0,
            w420: 0,
            d2348: 0,
        };

        let mut r = mk();
        let mut log = Vec::new();
        assert_eq!(model(&mut r, 0, 0, 0, -0.01, &mut log), 1);
        assert_eq!(r.d2568, 1);
        assert_eq!(log, vec!["5470C0(table[1065])", "inc=1"]);

        for (start, want_counter, want_call) in [
            (63, 64, true),
            (64, 65, false),
            (95, 96, true),
            (127, 128, true),
            (128, 129, false),
            (147, 148, false),
        ] {
            let mut r = mk();
            r.d2568 = start;
            let mut log = Vec::new();
            model(&mut r, 0, 0, 0, -0.01, &mut log);
            assert_eq!(r.d2568, want_counter, "start {start}");
            assert_eq!(
                log.iter().any(|s| s.starts_with("42E170")),
                want_call,
                "start {start}"
            );
        }

        // v4 == 0 -> reset; cf0 negates sign.
        let mut r = mk();
        r.d2568 = 9;
        let mut log = Vec::new();
        model(&mut r, 0, 0, 0, 0.0, &mut log);
        assert_eq!(r.d2568, 0);
        let mut r = mk();
        let mut log = Vec::new();
        model(&mut r, 0, 0, 1, 0.01, &mut log);
        assert_eq!(r.d2568, 1, "negated positive becomes negative");

        // State gate and global 7C4BF4==3 && 7C4CA0==1 gate.
        let mut r = mk();
        r.d684 = 3;
        r.d2568 = 50;
        let mut log = Vec::new();
        assert_eq!(model(&mut r, 0, 0, 0, -1.0, &mut log), 0);
        assert_eq!(r.d2568, 0);
        assert_eq!(log, vec!["reset-gate"]);
        let mut r = mk();
        r.d2568 = 50;
        let mut log = Vec::new();
        assert_eq!(model(&mut r, 3, 1, 0, -1.0, &mut log), 0);
        assert_eq!(r.d2568, 0);

        for case in 0..3 {
            let mut r = mk();
            r.d2568 = 50;
            if case == 0 {
                r.w420 = 1;
            } else if case == 1 {
                r.d2348 = 1;
            } else {
                r.b504 = 0x25;
            }
            let mut log = Vec::new();
            assert_eq!(model(&mut r, 0, 0, 0, -1.0, &mut log), 1);
            assert_eq!(r.d2568, 50, "case {case}");
            assert_eq!(log, vec!["5470C0(table[1065])"]);
        }
    }

    #[test]
    fn r625hs_435180_track_slot_scan() {
        assert_pin(20);
        assert_eq!(R625HS_435080_TRACK_INDEX, 133);
        assert_eq!(R625HS_435180_5E0B6C_NONZERO, [false; 16]);
        let w = track_words();

        fn model(
            result_val: u32,
            a1_1: u32,
            words: &[u16; 300],
            mut table_nonzero: impl FnMut(u16) -> bool,
            log: &mut Vec<String>,
        ) -> u32 {
            if result_val != 0 {
                return result_val;
            }
            log.push("4338F0".into());
            let mut v5 = 0u32;
            for &word in words.iter() {
                if word != 0xFFFF {
                    let v4 = word as i16;
                    if v4 != -1 && table_nonzero(word) {
                        log.push(format!("437D00({})", v4));
                        v5 |= 1;
                    }
                }
            }
            if v5 == 0 {
                let v1 = if a1_1 != 0 { 32 } else { 18 };
                log.push(format!("42CDF0({v1})"));
            }
            v5
        }

        // All 300 lookups through 0x5E0B6C[378*v] are zero in all full dumps.
        let zero_table = |_w: u16| false;
        let mut log = Vec::new();
        assert_eq!(model(0, 0, &w, zero_table, &mut log), 0);
        assert_eq!(log, vec!["4338F0", "42CDF0(18)"]);
        let mut log = Vec::new();
        assert_eq!(model(0, 1, &w, zero_table, &mut log), 0);
        assert_eq!(log, vec!["4338F0", "42CDF0(32)"]);
        let mut log = Vec::new();
        assert_eq!(model(77, 0, &w, zero_table, &mut log), 77);
        assert!(log.is_empty());

        let mut log = Vec::new();
        let v = model(0, 0, &w, |_| true, &mut log);
        assert_eq!(v, 1);
        assert_eq!(log.iter().filter(|s| s.starts_with("437D00")).count(), 16);
        assert!(!log.iter().any(|s| s.starts_with("42CDF0")));
    }

    #[test]
    fn r625hs_44f3e0_amf_log_sites() {
        assert_pin(21);
        assert_eq!(R625HS_44F3E0_FILE, "\\nfs4\\frontend\\chat.c");
        assert_eq!(R625HS_44F3E0_FMT, "AMF=%d %s(%d) ");
        assert_eq!(R625HS_44F3E0_67616C, [0; 7]);
        assert_eq!(R625HS_44F3E0_676168, [0; 7]);

        fn basename(file: &str) -> &str {
            match file.rfind('\\') {
                Some(p) => &file[p + 1..],
                None => file,
            }
        }
        fn model(r1: u32, r2: u32, log: &mut Vec<String>) -> (u8, u32) {
            let mut d67616c = 0u8;
            let mut d676168 = 0u32;
            log.push("4E4DC0(676158,struct{8c,5a,1})".into());
            if r1 == 0 {
                let v1 = basename(R625HS_44F3E0_FILE);
                log.push(format!("4010E0({:?},18,{},204)", R625HS_44F3E0_FMT, v1));
            }
            log.push("4E4DC0(67615c,struct{8c,5a,0,f=44fb80})".into());
            if r2 == 0 {
                let v2 = basename(R625HS_44F3E0_FILE);
                log.push(format!("4010E0({:?},19,{},209)", R625HS_44F3E0_FMT, v2));
            }
            d67616c = 1;
            d676168 = 0;
            (d67616c, d676168)
        }

        let mut log = Vec::new();
        let (a, b) = model(0, 0, &mut log);
        assert_eq!((a, b), (1, 0));
        assert_eq!(log.len(), 4);
        assert_eq!(
            log[1],
            "4010E0(\"AMF=%d %s(%d) \",18,chat.c,204)".to_string()
        );
        assert_eq!(
            log[3],
            "4010E0(\"AMF=%d %s(%d) \",19,chat.c,209)".to_string()
        );

        let mut log = Vec::new();
        let (a, b) = model(1, 0, &mut log);
        assert_eq!((a, b), (1, 0));
        assert_eq!(log.len(), 3);
        let mut log = Vec::new();
        let (a, b) = model(1, 1, &mut log);
        assert_eq!((a, b), (1, 0));
        assert_eq!(log.len(), 2);
    }

    #[test]
    fn r625hs_467b40_pending_and_ring_advance() {
        assert_pin(22);
        assert_eq!(R625HS_467B40_9E6D54[0], 4066);
        assert_eq!(R625HS_467B40_9E6D54[6], 5712);
        assert_eq!(R625HS_467B40_686064, [0; 7]);
        assert_eq!(R625HS_467B40_686054, [0; 7]);
        assert_eq!(R625HS_467B40_686060, [0; 7]);
        assert_eq!(R625HS_467B40_684A2C, [0; 7]);
        assert_eq!(R625HS_467B40_68361C, [0; 7]);
        assert!(R625HS_467B40_683448_ZERO);

        struct G {
            counter: u32,
            pending: u32,
            last: u32,
        }
        fn model(
            g: &mut G,
            v3: u32,
            a2_684a: u32,
            unk: u32,
            table: &[u32; 112],
            mut call536: impl FnMut(i32, i32) -> i32,
            log: &mut Vec<String>,
        ) -> i32 {
            let arg1 = a2_684a as i32 - ((unk >> 1) as i32) - 7;
            let arg2 = a2_684a as i32 - ((table[(7 * g.counter + 5) as usize] >> 1) as i32) - 8;
            log.push(format!("536A10({arg1})"));
            log.push(format!("536A10({arg2})"));
            let mut result = call536(arg1, arg2);
            if g.pending == 0 && g.last + 16 < v3 {
                g.counter = (g.counter + 1) % 16;
                g.last = v3;
                if g.counter == 0 {
                    g.last = v3 + 256;
                    result = (v3 + 256) as i32;
                } else {
                    result = v3 as i32;
                }
            }
            result
        }

        let table = [0u32; 112];
        for cap in 0..7 {
            let mut g = G {
                counter: 0,
                pending: 0,
                last: 0,
            };
            let mut log = Vec::new();
            let r = model(
                &mut g,
                R625HS_467B40_9E6D54[cap],
                0,
                0,
                &table,
                |_, _| 123,
                &mut log,
            );
            assert_eq!(r, R625HS_467B40_9E6D54[cap] as i32, "capture {cap}");
            assert_eq!(g.counter, 1);
            assert_eq!(g.last, R625HS_467B40_9E6D54[cap]);
            assert_eq!(log, vec!["536A10(-7)", "536A10(-8)"]);
        }

        // Ring wrap: counter 15 -> 0, last = v3 + 256, return v3 + 256.
        let mut g = G {
            counter: 15,
            pending: 0,
            last: 0,
        };
        let mut log = Vec::new();
        let r = model(&mut g, 5000, 0, 0, &table, |_, _| 1, &mut log);
        assert_eq!(r, 5256);
        assert_eq!(g.counter, 0);
        assert_eq!(g.last, 5256);

        // Counter advances but non-zero counter returns v3.
        let mut g = G {
            counter: 2,
            pending: 0,
            last: 0,
        };
        let mut log = Vec::new();
        let r = model(&mut g, 5000, 0, 0, &table, |_, _| 1, &mut log);
        assert_eq!(r, 5000);
        assert_eq!(g.counter, 3);
        assert_eq!(g.last, 5000);

        // pending != 0 -> no ring change; last+16 < v3 is strict.
        let mut g = G {
            counter: 2,
            pending: 1,
            last: 0,
        };
        let mut log = Vec::new();
        let r = model(&mut g, 5000, 0, 0, &table, |_, _| 42, &mut log);
        assert_eq!(r, 42);
        assert_eq!(g.counter, 2);
        assert_eq!(g.last, 0);
        let mut g = G {
            counter: 2,
            pending: 0,
            last: 4984,
        };
        let mut log = Vec::new();
        let r = model(&mut g, 5000, 0, 0, &table, |_, _| 42, &mut log);
        assert_eq!(r, 42, "last+16 == v3 is not < v3");
        assert_eq!(g.counter, 2);

        // Call arguments use 684A2C - (unk>>1) - 7 and table[7*counter+5].
        let mut g = G {
            counter: 3,
            pending: 0,
            last: 0,
        };
        let mut table = [0u32; 112];
        table[7 * 3 + 5] = 100;
        let mut log = Vec::new();
        let mut args = Vec::new();
        model(
            &mut g,
            10000,
            1000,
            200,
            &table,
            |a, b| {
                args.push((a, b));
                7
            },
            &mut log,
        );
        assert_eq!(args[0], (1000 - 100 - 7, 1000 - 50 - 8));
        assert_eq!(log[0], "536A10(893)");
        assert_eq!(log[1], "536A10(942)");
    }

    #[test]
    fn r625hs_4b1aa0_extension_probe_chain2() {
        assert_pin(23);
        assert_eq!(R625HS_EAS[23], 0x004B_1AA0);
        assert_eq!(R625HS_SIZES[23], 255);
        assert_eq!(R625HS_EXT_QFS, *b"qfs\0");
        assert_eq!(R625HS_EXT_FSH, *b"fsh\0");

        fn model(path: &str, qfs_nonzero: bool, log: &mut Vec<String>) -> String {
            let dot = path.rfind('.').expect("path has extension");
            let mut out = path.to_string();
            out.replace_range(dot + 1.., if qfs_nonzero { "qfs" } else { "fsh" });
            if qfs_nonzero {
                log.push("547DE0!=0:553B30(0x10)".into());
            } else {
                log.push("547DE0==0:548540(0x10)".into());
            }
            for i in 0..5 {
                let v14 = format!("{i:04}");
                log.push(format!("54CF60(3,{v14})"));
                log.push(format!("5348B0(3,{v14})"));
            }
            log.push("545B30".into());
            out
        }

        let mut log = Vec::new();
        let out = model("TRACK\\SUMMIT.ini", false, &mut log);
        assert_eq!(out, "TRACK\\SUMMIT.fsh");
        assert_eq!(log[0], "547DE0==0:548540(0x10)");
        assert_eq!(log[1], "54CF60(3,0000)");
        assert_eq!(log[2], "5348B0(3,0000)");
        assert_eq!(log.len(), 12);
        assert_eq!(log.last().unwrap(), "545B30");
        let mut log = Vec::new();
        assert_eq!(model("a.b", true, &mut log), "a.qfs");
        assert_eq!(log[0], "547DE0!=0:553B30(0x10)");
    }

    #[test]
    fn r625hs_4faaf0_dev_mode_registry_values() {
        assert_pin(24);
        assert_eq!(
            R625HS_4FAAF0_SUBKEY,
            "SOFTWARE\\Electronic Arts\\Network Play System\\DLL"
        );
        assert_eq!(R625HS_4FAAF0_VALUE, "DEVELOP_MODE");
        assert_eq!(R625HS_4FAAF0_ACCEPT, ["ON", "1", "on", "yes", "YES"]);

        fn model(open: bool, query: Option<&str>, log: &mut Vec<String>) -> u32 {
            if !open {
                return 0;
            }
            log.push("RegOpenKeyExA(HKLM,SubKey,0,0xF003F)".into());
            let Some(v) = query else {
                log.push("RegQueryValueExA(DEVELOP_MODE)=err".into());
                log.push("RegCloseKey".into());
                return 0;
            };
            log.push("RegQueryValueExA(DEVELOP_MODE,buf,64)=0".into());
            log.push("RegCloseKey".into());
            u32::from(R625HS_4FAAF0_ACCEPT.contains(&v))
        }

        for v in R625HS_4FAAF0_ACCEPT {
            let mut log = Vec::new();
            assert_eq!(model(true, Some(v), &mut log), 1, "value {v}");
            assert_eq!(log.len(), 3);
        }
        for v in ["On", "true", "YES ", "", "off"] {
            let mut log = Vec::new();
            assert_eq!(model(true, Some(v), &mut log), 0, "value {v}");
            assert_eq!(log.last().unwrap(), "RegCloseKey");
        }
        let mut log = Vec::new();
        assert_eq!(model(false, Some("ON"), &mut log), 0);
        assert!(log.is_empty());
        let mut log = Vec::new();
        assert_eq!(model(true, None, &mut log), 0);
        assert_eq!(log.last().unwrap(), "RegCloseKey");
        assert_eq!(log.len(), 3);
    }

    #[test]
    fn r625hs_47a020_replay_message_pack() {
        assert_pin(25);
        assert_eq!(R625HS_EAS[25], 0x0047_A020);
        assert_eq!(R625HS_SIZES[25], 65);
        assert_eq!(R625HS_47A020_7C4D24, [0; 7]);
        assert_eq!(R625HS_47A020_7C4B54, [0; 7]);
        assert_eq!(R625HS_47A020_7C4B58, [0; 7]);
        assert_eq!(R625HS_47A020_7C4B5C, [0; 7]);

        fn model(index: u32, a: u32, b: u32, c: u32, log: &mut Vec<String>) -> [u8; 20] {
            let mut msg = [0u8; 20];
            msg[0] = 12;
            msg[1] = index as u8;
            msg[4..8].copy_from_slice(&a.to_le_bytes());
            msg[8..12].copy_from_slice(&b.to_le_bytes());
            msg[12..16].copy_from_slice(&c.to_le_bytes());
            log.push("4FB400(this,msg,20)".into());
            msg
        }

        let mut log = Vec::new();
        for cap in 0..7 {
            let msg = model(
                R625HS_47A020_7C4D24[cap],
                R625HS_47A020_7C4B54[cap],
                R625HS_47A020_7C4B58[cap],
                R625HS_47A020_7C4B5C[cap],
                &mut log,
            );
            assert_eq!(
                &msg[0..16],
                &[12, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
            );
        }
        assert_eq!(log.len(), 7);
        assert_eq!(log[0], "4FB400(this,msg,20)");

        let msg = model(
            0x1FF,
            0x1122_3344,
            0x5566_7788,
            0x99AA_BBCC,
            &mut Vec::new(),
        );
        assert_eq!(msg[0], 12);
        assert_eq!(msg[1], 0xFF);
        assert_eq!(&msg[2..4], &[0, 0]);
        assert_eq!(&msg[4..8], &0x1122_3344u32.to_le_bytes());
        assert_eq!(&msg[8..12], &0x5566_7788u32.to_le_bytes());
        assert_eq!(&msg[12..16], &0x99AA_BBCCu32.to_le_bytes());
    }
}
