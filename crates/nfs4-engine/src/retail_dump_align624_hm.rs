//! Round 624 Batch HM -- dump-numeric alignment of 14 functions (206-211 B).
//!
//! Every code hash, immediate, table and global value below was read from the
//! seven sparse read-only dumps through `tools/research/dump_align_kit.py`
//! (ranges sidecars; never indexed by VA). All 14 bodies are byte-identical in
//! 7/7 dumps (`kit.code_pin(ea, size)`); SHA-256/FNV-64 pins live in the tables
//! below. The tests model the decompiled arithmetic and assert the dumped
//! constants/bit patterns plus concrete integer/float results.

#![allow(dead_code)]

pub const R624HM_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R624HM_NAMES: [&str; 14] = [
    "sub_485DF0",
    "sub_530720",
    "sub_42DEC0",
    "sub_576770",
    "sub_57C320",
    "sub_42EFB0",
    "sub_506CA0",
    "sub_5766A0",
    "sub_42CA90",
    "sub_4FC260",
    "sub_5347D0",
    "sub_48B0E0",
    "sub_42A260",
    "sub_47A0F0",
];

pub const R624HM_EAS: [u32; 14] = [
    0x0048_5DF0,
    0x0053_0720,
    0x0042_DEC0,
    0x0057_6770,
    0x0057_C320,
    0x0042_EFB0,
    0x0050_6CA0,
    0x0057_66A0,
    0x0042_CA90,
    0x004F_C260,
    0x0053_47D0,
    0x0048_B0E0,
    0x0042_A260,
    0x0047_A0F0,
];

pub const R624HM_SIZES: [u16; 14] = [
    206, 206, 207, 207, 207, 208, 208, 208, 209, 209, 209, 210, 211, 211,
];

pub const R624HM_CODE_SHA256: [&str; 14] = [
    "619992ebcd65b6fe71c65c43b8f7a595556881c24ffef97ba9e8990595b8be1e",
    "bbbe7a4aa527d29ef2040756befa8c50cb319dd95c11fb324369250546d52a8a",
    "c3e0e1cb47ce88178f48ac7a013c42de4111ba4ae6a5d7989ae1abf44622d48f",
    "ae6cdb57a22bc1f2fd765f7e1f3d0f9175cd280f53a192fe25b0d15d65f372e8",
    "afeb65456546838c585f260caae79bab88dccb898d24064877a04b803fc08c03",
    "84a326647f85c81662711ac758d37db847f79c48bec628d2f89853fb4fa035c7",
    "7eefe0c5305059cfd5102eb58575640067f563ff659aef2766f80efddacee7b4",
    "fbca3e818e985067a945f4d7cada93e56dbb17298031da6d6c203def4554310c",
    "ebe1cb9a21f049ad95a999a3b82e701b6b6778423b8e5a489840ebbecb811ad0",
    "1115ecf97b1bf2777eaf4847b9321061e7fdb502328b7867bda058ada4b2f7e0",
    "56df2b1e67635f29a1c0fddbd4634adbc718ac37bf00aaf81e58e222d0459697",
    "2349b9f06037dee55be61407f4bc7a2138f93e63df6ecc69e9f56e25c6747afe",
    "8f6af9dcd56e42af0ab30780993ea84deb2315bc231e46a001f35502f5c77b74",
    "2cb2345f980de017b29edd436594b4b5262479cc64cc6cdbfaec5d097c28a95d",
];

pub const R624HM_CODE_FNV64: [u64; 14] = [
    0xC89D_0E32_BC48_D5BA,
    0x5119_0A9F_8DDD_5548,
    0x9D8C_9AD9_D1B0_568E,
    0xE1F7_8BA4_24E5_AE90,
    0xDFA9_96C9_B645_771F,
    0x09C9_FA66_4AEB_CC62,
    0x1CCF_D093_40C2_1C09,
    0x5DFC_A1A8_6C57_1C36,
    0x61A7_F7EF_94EA_B1E9,
    0x6604_B15D_1F83_771C,
    0x9E89_748C_806A_4E88,
    0x36A3_52EE_2E4B_5D76,
    0xE500_713C_9850_71D5,
    0x8FE0_B250_2991_BB07,
];

// ---------------------------------------------------------------------------
// sub_485DF0: save-name format, append extension slot selected by 0x7273A0.
// ---------------------------------------------------------------------------
pub const R624HM_485DF0_FMT_VA: u32 = 0x0059_62DD;
pub const R624HM_485DF0_FMT: &str = "%sSaves\\%s.";
pub const R624HM_485DF0_PREFIX_PTR_VA: u32 = 0x005B_D2DC;
pub const R624HM_485DF0_PREFIX_STR_VA: u32 = 0x0059_BAA6;
pub const R624HM_485DF0_PREFIX: &str = "SaveData\\";
pub const R624HM_485DF0_INDEX_VA: u32 = 0x0072_73A0;
pub const R624HM_485DF0_INDEX_DUMP: [u32; 7] = [0; 7];
pub const R624HM_485DF0_BUF_VA: u32 = 0x0072_73B0;
pub const R624HM_485DF0_BUF_DUMP: [u32; 7] = [0; 7];
pub const R624HM_485DF0_OBJ_PTR_VA: u32 = 0x0072_73A8;
pub const R624HM_485DF0_OBJ_PTR_DUMP: [u32; 7] = [0; 7];
pub const R624HM_485DF0_EXT_TABLE_VA: u32 = 0x005B_7620;
pub const R624HM_485DF0_EXT_PTRS: [u32; 4] = [0x0059_6368, 0x0059_636C, 0x0059_6370, 0x0059_6374];
pub const R624HM_485DF0_EXT_STRS: [&str; 4] = ["rp4", "gst", "kot", "trn"];

// ---------------------------------------------------------------------------
// sub_530720: nearest-neighbour u16 resample with truncating f32 ratios.
// ---------------------------------------------------------------------------
pub const R624HM_530720_OUT_COUNT_OFF: usize = 0x18;
pub const R624HM_530720_OUT_COUNT_ZERO: i32 = 0;

// ---------------------------------------------------------------------------
// sub_42DEC0: falloff gate for sub_42CB70 / table fallback sub_42CDF0.
// ---------------------------------------------------------------------------
pub const R624HM_42DEC0_ENABLE_VA: u32 = 0x005A_EBF4;
pub const R624HM_42DEC0_ENABLE_DUMP: [u32; 7] = [1; 7];
pub const R624HM_42DEC0_ALT_VA: u32 = 0x007C_4BE4;
pub const R624HM_42DEC0_ALT_DUMP: [u32; 7] = [0; 7];
pub const R624HM_42DEC0_TABLE_VA: u32 = 0x005C_F1F4;
pub const R624HM_42DEC0_LIMIT_BASE: i32 = 5625;
pub const R624HM_42DEC0_LIMIT_ALT: i32 = 10000;
pub const R624HM_42DEC0_FALLOFF_NUM: i32 = 127;
pub const R624HM_42DEC0_PAIRFINAL_INDICES: [usize; 5] = [4, 5, 6, 7, 12];
pub const R624HM_42DEC0_PAIRFINAL_VALUES: [i32; 5] = [0x41F, 0x421, 0x443, 0x464, 0x3FE];
pub const R624HM_42DEC0_INDEX4_DUMP: [i32; 7] = [0x41F, 0x41F, 0x41F, 0x41F, 0x41F, 0, -1];

// ---------------------------------------------------------------------------
// sub_576770: stream pump: fill callback, parse loop, backward compaction.
// ---------------------------------------------------------------------------
pub const R624HM_576770_CFG_OFF: usize = 4;
pub const R624HM_576770_BUF_OFF: usize = 0x14;
pub const R624HM_576770_CAP_OFF: usize = 0x18;
pub const R624HM_576770_USED_OFF: usize = 0x1C;
pub const R624HM_576770_CFG_STOP_OFF: usize = 0x1F;
pub const R624HM_576770_FILL_OFF: usize = 0x14;
pub const R624HM_576770_STATE_STOP_OFF: usize = 0x28;
pub const R624HM_576770_STOP_SET_OFF: usize = 0x0D;
pub const R624HM_576770_TIMEOUT_VA: u32 = 0x005C_5790;
pub const R624HM_576770_TIMEOUT_DUMP: [u32; 7] = [400; 7];

// ---------------------------------------------------------------------------
// sub_57C320: select one of two 8-entry function pointer tables.
// ---------------------------------------------------------------------------
pub const R624HM_57C320_FLAG_VA: u32 = 0x005C_3958;
pub const R624HM_57C320_FLAG_DUMP: [u32; 7] = [1; 7];
pub const R624HM_57C320_TABLE_VA: u32 = 0x009F_0384;
pub const R624HM_57C320_TABLE_A: [u32; 8] = [
    0x0058_2F70,
    0x0058_2F90,
    0x0058_2FC0,
    0x0058_2FE0,
    0x0058_3000,
    0x0058_3020,
    0x0058_3050,
    0x0058_3070,
];
pub const R624HM_57C320_TABLE_B: [u32; 8] = [
    0x0058_3090,
    0x0058_30C0,
    0x0058_30F0,
    0x0058_3110,
    0x0058_3130,
    0x0058_3160,
    0x0058_3190,
    0x0058_31B0,
];
pub const R624HM_57C320_TABLE_DUMP: [u32; 8] = R624HM_57C320_TABLE_A;

// ---------------------------------------------------------------------------
// sub_42EFB0: countdown dispatch with gate arg (0x3FFF / 0xC000), ids 66/67.
// ---------------------------------------------------------------------------
pub const R624HM_42EFB0_GATE_VA: u32 = 0x007C_4BEC;
pub const R624HM_42EFB0_GATE_DUMP: [u32; 7] = [0; 7];
pub const R624HM_42EFB0_SPEED_VA: u32 = 0x007C_3D00;
pub const R624HM_42EFB0_SPEED_DUMP: [u32; 7] = [100, 100, 100, 100, 100, 97, 97];
pub const R624HM_42EFB0_COUNTS_VA: u32 = 0x005C_F334;
pub const R624HM_42EFB0_LIMITS_VA: u32 = 0x005C_F33C;
pub const R624HM_42EFB0_OUT_VA: u32 = 0x005C_F32C;
pub const R624HM_42EFB0_ARRAYS_DUMP: [u32; 16] = [0; 16];
pub const R624HM_42EFB0_BASE_ARG_VA: u32 = 0x005C_F0D4;
pub const R624HM_42EFB0_BASE_ARG_DUMP: [u32; 7] = [0xFFFF_FFFF; 7];
pub const R624HM_42EFB0_GATE_ARG_0: u32 = 0x3FFF;
pub const R624HM_42EFB0_GATE_ARG_N: u32 = 0xC000;
pub const R624HM_42EFB0_ID_LE: u32 = 66;
pub const R624HM_42EFB0_ID_GT: u32 = 67;
pub const R624HM_42EFB0_ARG_64: u32 = 64;
pub const R624HM_42EFB0_RATE_MUL: u32 = 127;
pub const R624HM_42EFB0_RATE_SHIFT: u32 = 7;

// ---------------------------------------------------------------------------
// sub_506CA0: f32 lerp of 4-vectors (a1->a2) and 3-vectors (a4->a3).
// ---------------------------------------------------------------------------
pub const R624HM_506CA0_ONE_BITS: u32 = 0x3F80_0000;

// ---------------------------------------------------------------------------
// sub_5766A0: 0xFE record parser: skip, bounds, validate, reset/packet.
// ---------------------------------------------------------------------------
pub const R624HM_5766A0_ESC: u8 = 0xFE;
pub const R624HM_5766A0_HEADER: usize = 4;
pub const R624HM_5766A0_MAX_LEN_OFF: usize = 8;
pub const R624HM_5766A0_STOP_SET_OFF: usize = 0x0D;
pub const R624HM_5766A0_CFG_STOP_OFF: usize = 0x1F;
pub const R624HM_5766A0_OBJ_FLAG_OFF: usize = 0x28;
pub const R624HM_5766A0_TIMEOUT_VA: u32 = 0x005C_5790;
pub const R624HM_5766A0_TIMEOUT_DUMP: [u32; 7] = [400; 7];

// ---------------------------------------------------------------------------
// sub_42CA90: (a1,a2) -> 40..47 selector, default 44.
// ---------------------------------------------------------------------------
pub const R624HM_42CA90_DEFAULT: i32 = 44;
pub const R624HM_42CA90_CASES: [(i32, i32, i32); 11] = [
    (6, 1, 42),
    (6, 2, 47),
    (6, 3, 45),
    (6, 4, 46),
    (6, 16, 43),
    (6, 17, 44),
    (6, 7, 41),
    (5, 1, 40),
    (5, 7, 40),
    (5, 16, 40),
    (5, 17, 44),
];

// ---------------------------------------------------------------------------
// sub_4FC260: word_82650C-gated slot update / 12-seen latch / last word.
// ---------------------------------------------------------------------------
pub const R624HM_4FC260_GATE_VA: u32 = 0x0082_650C;
pub const R624HM_4FC260_GATE_DUMP: [u16; 7] = [1; 7];
pub const R624HM_4FC260_FLAG0E_VA: u32 = 0x0082_650E;
pub const R624HM_4FC260_FLAG0E_DUMP: [u16; 7] = [0; 7];
pub const R624HM_4FC260_FLAG12_VA: u32 = 0x0082_6512;
pub const R624HM_4FC260_FLAG12_DUMP: [u16; 7] = [0; 7];
pub const R624HM_4FC260_LAST_VA: u32 = 0x0082_64CE;
pub const R624HM_4FC260_LAST_DUMP: [u16; 7] = [0; 7];
pub const R624HM_4FC260_TABLE_VA: u32 = 0x0082_64EC;
pub const R624HM_4FC260_TABLE16_DUMP: [u16; 7] = [1; 7];
pub const R624HM_4FC260_LOCK_PTR_VA: u32 = 0x0082_6584;
pub const R624HM_4FC260_LOCK_PTR_DUMP: [u32; 7] = [0; 7];

// ---------------------------------------------------------------------------
// sub_5347D0: 43-entry 4-byte name lookup, fallback add via 0x535060.
// ---------------------------------------------------------------------------
pub const R624HM_5347D0_COUNT_VA: u32 = 0x008A_DA80;
pub const R624HM_5347D0_COUNT_DUMP: [u32; 7] = [43; 7];
pub const R624HM_5347D0_TABLE_VA: u32 = 0x008A_CEC8;
pub const R624HM_5347D0_NAME_OFF: usize = 0x10;
pub const R624HM_5347D0_STRIDE: usize = 20;
pub const R624HM_5347D0_NAME_LEN: usize = 4;
pub const R624HM_5347D0_LOOKUP_PTR_VA: u32 = 0x0072_9290;
pub const R624HM_5347D0_LOOKUP_PTR_DUMP: [u32; 7] = [0, 0, 0, 0, 0, 0x0321_D740, 0];
pub const R624HM_5347D0_NAMES: [&str; 43] = [
    "", "nfsk", "but1", "but6", "cgl2", "teal", "whit", "rdon", "rdof", "but4", "32bi", "but5",
    "uda1", "dda1", "dda3", "uda2", "dda2", "yel1", "weel", "badg", "ndn1", "ndh1", "bk02", "bk01",
    "bk03", "rb04", "rb02", "rbgl", "rb05", "rb03", "mmbg", "bup1", "bdn1", "uda3", "uda4", "mb01",
    "mb02", "B_pu", "bpuh", "B___", "B__h", "B__g", "",
];

// ---------------------------------------------------------------------------
// sub_48B0E0: track/position pair check, pack u16 fields, invoke +0x80 callback.
// ---------------------------------------------------------------------------
pub const R624HM_48B0E0_HIGH_OFF: usize = 0x60;
pub const R624HM_48B0E0_W64_OFF: usize = 0x64;
pub const R624HM_48B0E0_W66_OFF: usize = 0x66;
pub const R624HM_48B0E0_CALLBACK_OFF: usize = 0x80;

// ---------------------------------------------------------------------------
// sub_42A260: racer window gate, 0x31 limit, 10-unit slow flag, racer scan.
// ---------------------------------------------------------------------------
pub const R624HM_42A260_SPEED_OFF: usize = 0xF8;
pub const R624HM_42A260_RESULT_PTR_OFF: usize = 0x218;
pub const R624HM_42A260_LIMIT_OFF: usize = 0x14;
pub const R624HM_42A260_LIMIT_MAX: i32 = 0x31;
pub const R624HM_42A260_FLAG_VA: u32 = 0x007C_4CF0;
pub const R624HM_42A260_FLAG_DUMP: [u32; 7] = [0; 7];
pub const R624HM_42A260_COUNT_VA: u32 = 0x0066_1A60;
pub const R624HM_42A260_COUNT_DUMP: [u32; 7] = [8, 8, 8, 8, 8, 0, 8];
pub const R624HM_42A260_RACERS_VA: u32 = 0x0066_1D58;
pub const R624HM_42A260_RACERS_DUMP: [u32; 8] = [
    0x0066_1D98,
    0x0066_286C,
    0x0066_3340,
    0x0066_3E14,
    0x0066_48E8,
    0x0066_53BC,
    0x0066_5E90,
    0x0066_6964,
];
pub const R624HM_42A260_SPEEDS_DUMP: [i32; 8] = [1065, 1068, 1071, 1074, 1077, 1080, 1083, 1086];
pub const R624HM_42A260_MAIN_PTR_VA: u32 = 0x0066_1A8C;
pub const R624HM_42A260_MAIN_PTR_DUMP: [u32; 7] = [
    0x0066_286C,
    0x0066_286C,
    0x0066_286C,
    0x0066_286C,
    0x0066_286C,
    0,
    0x0066_286C,
];
pub const R624HM_42A260_LIMIT_DUMP_PAIRFINAL: i32 = 7;
pub const R624HM_42A260_RACER_FLAG_OFF: usize = 0x1F8;
pub const R624HM_42A260_SLOW_SUB: i32 = 10;

// ---------------------------------------------------------------------------
// sub_47A0F0: allocate 0x40014-byte 256x256 texture, fill 256 rows of palette.
// ---------------------------------------------------------------------------
pub const R624HM_47A0F0_NAME_VA: u32 = 0x0059_47E6;
pub const R624HM_47A0F0_NAME_EMPTY: &str = "";
pub const R624HM_47A0F0_NAME_NEXT: &str = "Cr_show";
pub const R624HM_47A0F0_SIZE: u32 = 0x0004_0014;
pub const R624HM_47A0F0_FLAGS: u32 = 0x10;
pub const R624HM_47A0F0_HEADER_BYTE: u8 = 0x7D;
pub const R624HM_47A0F0_DIM: usize = 256;
pub const R624HM_47A0F0_TEXELS: usize = 256 * 256;
pub const R624HM_47A0F0_ALPHA: u32 = 0xFF00_0000;
pub const R624HM_47A0F0_TARGET_VA: u32 = 0x0068_C470;
pub const R624HM_47A0F0_TARGET_DUMP: [u32; 7] = [0; 7];
pub const R624HM_47A0F0_SUBMIT_ARG: u32 = 0x40;
pub const R624HM_47A0F0_PALETTE_ARG: u32 = 255;

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn assert_pin(i: usize) {
        assert_eq!(R624HM_CODE_SHA256[i].len(), 64);
        assert_ne!(R624HM_CODE_FNV64[i], 0);
        assert_eq!(R624HM_NAMES[i].len() > 0, true);
        assert!(R624HM_EAS[i] >= 0x0040_0000);
    }

    #[test]
    fn r624hm_485df0_save_suffix_and_format() {
        assert_pin(0);
        assert_eq!(R624HM_EAS[0], 0x0048_5DF0);
        assert_eq!(R624HM_SIZES[0], 206);
        assert_eq!(R624HM_485DF0_FMT, "%sSaves\\%s.");
        assert_eq!(R624HM_485DF0_PREFIX, "SaveData\\");
        assert_eq!(R624HM_485DF0_INDEX_DUMP, [0u32; 7]);
        assert_eq!(R624HM_485DF0_BUF_DUMP, [0u32; 7]);
        assert_eq!(R624HM_485DF0_OBJ_PTR_DUMP, [0u32; 7]);
        assert_eq!(R624HM_485DF0_EXT_STRS, ["rp4", "gst", "kot", "trn"]);

        let model = |r1: i32,
                     r2: u32,
                     r3: i32,
                     idx: usize,
                     name: &str,
                     log: &mut Vec<&'static str>|
         -> (i32, String) {
            if r1 < 0 {
                return (r1, String::new());
            }
            if r2 == 0 {
                return (0, String::new());
            }
            if r3 != 1 {
                return (r3, String::new());
            }
            log.push("sprintf");
            let mut s = format!("{}Saves\\{}.", R624HM_485DF0_PREFIX, name);
            log.push("append_ext");
            s.push_str(R624HM_485DF0_EXT_STRS[idx]);
            log.push("551790");
            log.push("486500");
            log.push("4860c0");
            (7, s)
        };
        let mut log = Vec::new();
        let (ret, s) = model(12, 1, 1, 0, "SLOT01", &mut log);
        assert_eq!(ret, 7);
        assert_eq!(s, "SaveData\\Saves\\SLOT01.rp4");
        assert_eq!(
            log,
            vec!["sprintf", "append_ext", "551790", "486500", "4860c0"]
        );
        let mut log = Vec::new();
        assert_eq!(model(-1, 1, 1, 0, "X", &mut log).0, -1);
        assert_eq!(model(1, 0, 1, 0, "X", &mut log).0, 0);
        assert_eq!(model(1, 1, 2, 0, "X", &mut log).0, 2);
        assert!(log.is_empty());
        for (i, ext) in R624HM_485DF0_EXT_STRS.iter().enumerate() {
            let mut log = Vec::new();
            let (_, s) = model(1, 1, 1, i, "N", &mut log);
            assert!(s.ends_with(&format!(".{ext}")));
        }
    }

    #[test]
    fn r624hm_530720_nearest_resample_truncating_ratios() {
        assert_pin(1);
        assert_eq!(R624HM_EAS[1], 0x0053_0720);
        assert_eq!(R624HM_SIZES[1], 206);
        assert_eq!(R624HM_530720_OUT_COUNT_OFF, 0x18);
        assert_eq!(R624HM_530720_OUT_COUNT_ZERO, 0);

        let model = |src: &[u16], src_w: i32, src_h: i32, dst_w: i32, dst_h: i32| {
            let hstep = src_w as f32 / dst_w as f32;
            let vstep = src_h as f32 / dst_h as f32;
            let mut out = Vec::with_capacity((dst_w * dst_h) as usize);
            for i in 0..dst_h {
                let row = ((i as f32 * vstep).trunc() as i32) * src_w;
                for j in 0..dst_w {
                    let col = (j as f32 * hstep).trunc() as i32;
                    out.push(src[(row + col) as usize]);
                }
            }
            (out, R624HM_530720_OUT_COUNT_ZERO)
        };
        let src: Vec<u16> = (0..20).collect();
        let (out, count) = model(&src, 4, 2, 2, 2);
        assert_eq!(count, 0);
        assert_eq!(out, vec![0, 2, 4, 6]);
        let (out, _) = model(&src, 5, 3, 2, 2);
        assert_eq!(out, vec![0, 2, 5, 7]);
        let (out, _) = model(&src, 4, 3, 2, 2);
        assert_eq!(out, vec![0, 2, 4, 6]);
        assert_eq!(out.len(), 4);
    }

    #[test]
    fn r624hm_42dec0_alpha_gate_falloff_and_table_fallback() {
        assert_pin(2);
        assert_eq!(R624HM_EAS[2], 0x0042_DEC0);
        assert_eq!(R624HM_SIZES[2], 207);
        assert_eq!(R624HM_42DEC0_ENABLE_DUMP, [1u32; 7]);
        assert_eq!(R624HM_42DEC0_ALT_DUMP, [0u32; 7]);
        assert_eq!(R624HM_42DEC0_LIMIT_BASE, 5625);
        assert_eq!(R624HM_42DEC0_LIMIT_ALT, 10000);
        assert_eq!(R624HM_42DEC0_FALLOFF_NUM, 127);
        assert_eq!(
            R624HM_42DEC0_INDEX4_DUMP,
            [0x41F, 0x41F, 0x41F, 0x41F, 0x41F, 0, -1]
        );
        assert_eq!(
            R624HM_42DEC0_PAIRFINAL_VALUES,
            [0x41F, 0x421, 0x443, 0x464, 0x3FE]
        );

        let model = |enable: bool,
                     alt: bool,
                     index: i32,
                     a2: i32,
                     a3: i32,
                     a4: i32,
                     a5: i32,
                     a6: i32,
                     table: &[i32; 32],
                     log: &mut Vec<String>|
         -> i32 {
            if !enable {
                return index;
            }
            let lim = if alt {
                R624HM_42DEC0_LIMIT_ALT
            } else {
                R624HM_42DEC0_LIMIT_BASE
            };
            let v12 = if lim <= a5 {
                0
            } else {
                R624HM_42DEC0_FALLOFF_NUM * (lim - a5) / lim
            };
            if v12 != 0 || index == -1 {
                log.push(format!("42cb70:{index}:{a2}:{}:{a4}:{a5}:{a6}", a3 >> 4));
                100
            } else if table[(2 * index) as usize] != -1 {
                log.push(format!("42cdf0:{index}"));
                200
            } else {
                index
            }
        };
        let mut table = [-1i32; 32];
        table[8] = 1055;
        table[10] = 1057;
        table[12] = 1091;
        table[14] = 1124;
        table[24] = 1022;

        let mut log = Vec::new();
        assert_eq!(model(true, false, 4, 1, 31, 3, 0, 9, &table, &mut log), 100);
        assert_eq!(log, vec!["42cb70:4:1:1:3:0:9"]);
        log.clear();
        assert_eq!(
            model(true, false, 4, 1, 31, 3, 5624, 9, &table, &mut log),
            200
        );
        assert_eq!(log, vec!["42cdf0:4"]);
        log.clear();
        assert_eq!(
            model(true, true, 4, 1, -16, 3, 5625, 9, &table, &mut log),
            100
        );
        assert_eq!(log, vec!["42cb70:4:1:-1:3:5625:9"]);
        log.clear();
        assert_eq!(
            model(true, true, 4, 1, 0, 3, 9999, 9, &table, &mut log),
            200
        );
        assert_eq!(log, vec!["42cdf0:4"]);
        log.clear();
        assert_eq!(
            model(true, false, -1, 1, 0, 3, 5625, 9, &table, &mut log),
            100
        );
        assert_eq!(log, vec!["42cb70:-1:1:0:3:5625:9"]);
        log.clear();
        assert_eq!(model(true, false, 0, 1, 0, 3, 5625, 9, &table, &mut log), 0);
        assert!(log.is_empty());
        assert_eq!(model(false, false, 4, 0, 0, 0, 0, 0, &table, &mut log), 4);
        assert!(log.is_empty());
    }

    #[test]
    fn r624hm_576770_stream_pump_loop_and_backward_compaction() {
        assert_pin(3);
        assert_eq!(R624HM_EAS[3], 0x0057_6770);
        assert_eq!(R624HM_SIZES[3], 207);
        assert_eq!(R624HM_576770_TIMEOUT_DUMP, [400u32; 7]);
        assert_eq!(R624HM_576770_BUF_OFF, 0x14);
        assert_eq!(R624HM_576770_CAP_OFF, 0x18);
        assert_eq!(R624HM_576770_USED_OFF, 0x1C);
        assert_eq!(R624HM_576770_STATE_STOP_OFF, 0x28);

        let model = |buf: &mut Vec<u8>,
                     cfg_stop: &mut u8,
                     state_stop: &mut u32,
                     cap: u32,
                     used: &mut u32,
                     fill: &mut dyn FnMut(&mut Vec<u8>, u32, u32, u32) -> u32,
                     parse: &mut dyn FnMut(&mut Vec<u8>, u32, u32, &mut u8, &mut u32) -> u32,
                     log: &mut Vec<String>|
         -> i32 {
            if *cfg_stop != 0 {
                *used = 0;
            }
            if cap > *used {
                let n = fill(buf, *used, cap - *used, *state_stop);
                *used = used.wrapping_add(n);
            }
            if *used != 0 {
                let mut v3 = *used;
                let mut v4 = 0u32;
                loop {
                    let v5 = parse(buf, v3, v4, cfg_stop, state_stop);
                    if *cfg_stop != 0 {
                        break;
                    }
                    if v5 == 0 {
                        break;
                    }
                    v3 = v3.wrapping_sub(v5);
                    v4 = v4.wrapping_add(v5);
                    if *state_stop == 0 {
                        break;
                    }
                }
                if *cfg_stop == 0 && v4 != 0 {
                    log.push(format!("compact:{v4}:{v3}"));
                    let off = v4 as usize;
                    let n = v3 as usize;
                    for k in 0..n {
                        buf[k] = buf[off + k];
                    }
                    *used = v3;
                }
            }
            0
        };

        // Fill at used=2, parse consumes 2 then needs more, compact 3 bytes.
        let mut buf = vec![0u8; 8];
        buf[..2].copy_from_slice(&[0xAA, 0xBB]);
        let mut used = 2u32;
        let mut cfg_stop = 0u8;
        let mut state_stop = 1u32;
        let mut fill_calls = Vec::new();
        let mut fill = |b: &mut Vec<u8>, off: u32, room: u32, state: u32| {
            fill_calls.push((off, room, state));
            b[off as usize..off as usize + 3].copy_from_slice(&[1, 2, 3]);
            3
        };
        let mut parse_calls = Vec::new();
        let mut call = 0;
        let mut parse = |b: &mut Vec<u8>, rem: u32, off: u32, _cfg: &mut u8, _st: &mut u32| {
            parse_calls.push((rem, off, b[off as usize]));
            call += 1;
            if call == 1 {
                2
            } else {
                0
            }
        };
        let mut log = Vec::new();
        assert_eq!(
            model(
                &mut buf,
                &mut cfg_stop,
                &mut state_stop,
                8,
                &mut used,
                &mut fill,
                &mut parse,
                &mut log
            ),
            0
        );
        assert_eq!(fill_calls, vec![(2, 6, 1)]);
        assert_eq!(parse_calls, vec![(5, 0, 0xAA), (3, 2, 1)]);
        assert_eq!(&buf[..3], &[1, 2, 3]);
        assert_eq!(used, 3);
        assert_eq!(log, vec!["compact:2:3"]);

        // cfg stop set during parse: no compaction and used is preserved.
        let mut buf = vec![0u8; 8];
        buf[..5].copy_from_slice(&[10, 20, 30, 40, 50]);
        let mut used = 5u32;
        let mut cfg_stop = 0u8;
        let mut state_stop = 0u32;
        let mut fill = |_: &mut Vec<u8>, _: u32, _: u32, _: u32| 0u32;
        let mut parse = |_: &mut Vec<u8>, _: u32, _: u32, cfg: &mut u8, _: &mut u32| {
            *cfg = 1;
            2
        };
        let mut log = Vec::new();
        assert_eq!(
            model(
                &mut buf,
                &mut cfg_stop,
                &mut state_stop,
                5,
                &mut used,
                &mut fill,
                &mut parse,
                &mut log
            ),
            0
        );
        assert_eq!(used, 5);
        assert_eq!(buf[..5], [10, 20, 30, 40, 50]);
        assert!(log.is_empty());

        // cfg stop initially set: used=0 but fill is still called because cap>0.
        let mut buf = vec![0u8; 4];
        let mut used = 9u32;
        let mut cfg_stop = 1u8;
        let mut state_stop = 0u32;
        let mut fill_calls = Vec::new();
        let mut fill = |_: &mut Vec<u8>, off: u32, room: u32, state: u32| {
            fill_calls.push((off, room, state));
            0u32
        };
        let mut parse = |_: &mut Vec<u8>, _: u32, _: u32, _: &mut u8, _: &mut u32| 0u32;
        let mut log = Vec::new();
        assert_eq!(
            model(
                &mut buf,
                &mut cfg_stop,
                &mut state_stop,
                4,
                &mut used,
                &mut fill,
                &mut parse,
                &mut log
            ),
            0
        );
        assert_eq!(fill_calls, vec![(0, 4, 0)]);
        assert_eq!(used, 0);

        // do/while continues while *(v8+0x28)!=0; exits when it becomes zero.
        let mut buf = vec![0u8; 8];
        let mut used = 4u32;
        let mut cfg_stop = 0u8;
        let mut state_stop = 1u32;
        let mut fill = |_: &mut Vec<u8>, _: u32, _: u32, _: u32| 0u32;
        let mut parse_calls = Vec::new();
        let mut parse = |_: &mut Vec<u8>, rem: u32, off: u32, _: &mut u8, st: &mut u32| {
            parse_calls.push((rem, off));
            if parse_calls.len() == 2 {
                *st = 0;
            }
            2
        };
        let mut log = Vec::new();
        assert_eq!(
            model(
                &mut buf,
                &mut cfg_stop,
                &mut state_stop,
                4,
                &mut used,
                &mut fill,
                &mut parse,
                &mut log
            ),
            0
        );
        assert_eq!(parse_calls, vec![(4, 0), (2, 2)]);
        assert_eq!(used, 0);
        assert_eq!(log, vec!["compact:4:0"]);
    }

    #[test]
    fn r624hm_57c320_function_pointer_table_selection() {
        assert_pin(4);
        assert_eq!(R624HM_EAS[4], 0x0057_C320);
        assert_eq!(R624HM_SIZES[4], 207);
        assert_eq!(R624HM_57C320_FLAG_DUMP, [1u32; 7]);
        assert_eq!(R624HM_57C320_TABLE_DUMP, R624HM_57C320_TABLE_A);
        assert_eq!(R624HM_57C320_TABLE_A[0], 0x0058_2F70);
        assert_eq!(R624HM_57C320_TABLE_A[7], 0x0058_3070);
        assert_eq!(R624HM_57C320_TABLE_B[0], 0x0058_3090);
        assert_eq!(R624HM_57C320_TABLE_B[7], 0x0058_31B0);

        let model = |flag: u32| -> [u32; 8] {
            if flag != 0 {
                R624HM_57C320_TABLE_A
            } else {
                R624HM_57C320_TABLE_B
            }
        };
        assert_eq!(model(1), R624HM_57C320_TABLE_DUMP);
        assert_eq!(model(0), R624HM_57C320_TABLE_B);
        assert_eq!(model(7), R624HM_57C320_TABLE_A);
    }

    #[test]
    fn r624hm_42efb0_countdown_gate_arg_ids_and_zero_probe_return() {
        assert_pin(5);
        assert_eq!(R624HM_EAS[5], 0x0042_EFB0);
        assert_eq!(R624HM_SIZES[5], 208);
        assert_eq!(R624HM_42EFB0_GATE_DUMP, [0u32; 7]);
        assert_eq!(R624HM_42EFB0_SPEED_DUMP, [100, 100, 100, 100, 100, 97, 97]);
        assert_eq!(R624HM_42EFB0_ARRAYS_DUMP, [0u32; 16]);
        assert_eq!(R624HM_42EFB0_BASE_ARG_DUMP, [0xFFFF_FFFF; 7]);
        assert_eq!(R624HM_42EFB0_GATE_ARG_0, 0x3FFF);
        assert_eq!(R624HM_42EFB0_GATE_ARG_N, 0xC000);

        let model = |gate: u32,
                     index: usize,
                     counts: &mut [u32; 4],
                     limits: &[u32; 4],
                     out: &mut [u32; 4],
                     speed: u32,
                     base: u32,
                     probe: &mut dyn FnMut(u32) -> u32,
                     make: &mut dyn FnMut(u32, u32, u32, u32, u32) -> u32|
         -> i32 {
            let gate_arg = if gate == 1 {
                if index == 0 {
                    R624HM_42EFB0_GATE_ARG_0
                } else {
                    R624HM_42EFB0_GATE_ARG_N
                }
            } else {
                0
            };
            if counts[index] == 0 {
                return index as i32;
            }
            if probe(out[index]) == 0 {
                return 0;
            }
            let v1 = speed.wrapping_mul(R624HM_42EFB0_RATE_MUL) >> R624HM_42EFB0_RATE_SHIFT;
            let id = if counts[index] <= limits[index] {
                R624HM_42EFB0_ID_LE
            } else {
                R624HM_42EFB0_ID_GT
            };
            out[index] = make(base, id, gate_arg, v1, R624HM_42EFB0_ARG_64);
            counts[index] -= 1;
            index as i32
        };

        let mut counts = [3u32, 6, 0, 1];
        let limits = [5u32; 4];
        let mut out = [0x1111u32, 0x2222, 0, 0x3333];
        let probe_log = RefCell::new(Vec::new());
        let make_log = RefCell::new(Vec::new());
        let mut probe = |x: u32| {
            probe_log.borrow_mut().push(x);
            1u32
        };
        let mut make = |base: u32, id: u32, gate_arg: u32, v1: u32, arg: u32| {
            make_log.borrow_mut().push((base, id, gate_arg, v1, arg));
            0xABCDu32
        };
        assert_eq!(
            model(
                1,
                0,
                &mut counts,
                &limits,
                &mut out,
                100,
                0xFFFF_FFFF,
                &mut probe,
                &mut make
            ),
            0
        );
        assert_eq!(counts, [2, 6, 0, 1]);
        assert_eq!(out[0], 0xABCD);
        assert_eq!(*probe_log.borrow(), vec![0x1111]);
        assert_eq!(*make_log.borrow(), vec![(0xFFFF_FFFF, 66, 0x3FFF, 99, 64)]);
        probe_log.borrow_mut().clear();
        make_log.borrow_mut().clear();
        assert_eq!(
            model(
                1,
                1,
                &mut counts,
                &limits,
                &mut out,
                97,
                0xFFFF_FFFF,
                &mut probe,
                &mut make
            ),
            1
        );
        assert_eq!(counts, [2, 5, 0, 1]);
        assert_eq!(out[1], 0xABCD);
        assert_eq!(*probe_log.borrow(), vec![0x2222]);
        assert_eq!(*make_log.borrow(), vec![(0xFFFF_FFFF, 67, 0xC000, 96, 64)]);
        probe_log.borrow_mut().clear();
        make_log.borrow_mut().clear();
        assert_eq!(
            model(
                1,
                2,
                &mut counts,
                &limits,
                &mut out,
                100,
                0xFFFF_FFFF,
                &mut probe,
                &mut make
            ),
            2
        );
        assert!(probe_log.borrow().is_empty());
        assert!(make_log.borrow().is_empty());
        // gate != 1 passes 0; gate==1 with index 0 passes 0x3FFF.
        let mut counts = [1u32, 0, 0, 0];
        assert_eq!(
            model(
                2,
                0,
                &mut counts,
                &limits,
                &mut out,
                100,
                0xFFFF_FFFF,
                &mut probe,
                &mut make
            ),
            0
        );
        assert_eq!(*make_log.borrow(), vec![(0xFFFF_FFFF, 66, 0, 99, 64)]);
        // sub_54AFB0 probe returning 0 makes the asm return 0, not the index.
        let mut counts = [1u32, 0, 0, 1];
        let mut zero_probe = |_: u32| 0u32;
        let mut make2 = |_: u32, _: u32, _: u32, _: u32, _: u32| -> u32 {
            panic!("no dispatch when probe is zero")
        };
        assert_eq!(
            model(
                1,
                3,
                &mut counts,
                &limits,
                &mut out,
                100,
                0xFFFF_FFFF,
                &mut zero_probe,
                &mut make2
            ),
            0
        );
        assert_eq!(counts, [1, 0, 0, 1]);
        assert_eq!(out[3], 0x3333);
    }

    #[test]
    fn r624hm_506ca0_float_lerp4_and_lerp3() {
        assert_pin(6);
        assert_eq!(R624HM_EAS[6], 0x0050_6CA0);
        assert_eq!(R624HM_SIZES[6], 208);
        assert_eq!(R624HM_506CA0_ONE_BITS, 1.0f32.to_bits());

        let model = |a1: &[f32; 4],
                     a2: &[f32; 4],
                     a4: &[f32; 3],
                     a3: &[f32; 3],
                     t: f32|
         -> ([f32; 4], [f32; 3]) {
            let s = 1.0f32 - t;
            let mut o6 = [0.0f32; 4];
            let mut o7 = [0.0f32; 3];
            for i in 0..4 {
                o6[i] = a1[i] * s + a2[i] * t;
            }
            for i in 0..3 {
                o7[i] = a4[i] * s + a3[i] * t;
            }
            (o6, o7)
        };
        let a1 = [1.0f32, 2.0, 3.0, 4.0];
        let a2 = [5.0f32, 6.0, 7.0, 8.0];
        let a4 = [10.0f32, 20.0, 30.0];
        let a3 = [14.0f32, 24.0, 34.0];
        let (o6, o7) = model(&a1, &a2, &a4, &a3, 0.0);
        assert_eq!(o6, a1);
        assert_eq!(o7, a4);
        let (o6, o7) = model(&a1, &a2, &a4, &a3, 1.0);
        assert_eq!(o6, a2);
        assert_eq!(o7, a3);
        let (o6, o7) = model(&a1, &a2, &a4, &a3, 0.25);
        for i in 0..4 {
            assert!((o6[i] - (a1[i] * 0.75 + a2[i] * 0.25)).abs() <= 1e-6);
        }
        for i in 0..3 {
            assert!((o7[i] - (a4[i] * 0.75 + a3[i] * 0.25)).abs() <= 1e-6);
        }
        assert_eq!(o6[0], 2.0);
        assert_eq!(o6[3], 5.0);
        assert_eq!(o7[0], 11.0);
        assert_eq!(o7[2], 31.0);
    }

    #[test]
    fn r624hm_5766a0_escape_marker_parser_bounds_and_actions() {
        assert_pin(7);
        assert_eq!(R624HM_EAS[7], 0x0057_66A0);
        assert_eq!(R624HM_SIZES[7], 208);
        assert_eq!(R624HM_5766A0_ESC, 0xFE);
        assert_eq!(R624HM_5766A0_HEADER, 4);
        assert_eq!(R624HM_5766A0_MAX_LEN_OFF, 8);
        assert_eq!(R624HM_5766A0_STOP_SET_OFF, 0x0D);
        assert_eq!(R624HM_5766A0_CFG_STOP_OFF, 0x1F);
        assert_eq!(R624HM_5766A0_OBJ_FLAG_OFF, 0x28);
        assert_eq!(R624HM_5766A0_TIMEOUT_DUMP, [400u32; 7]);

        let model = |max_len: u32,
                     data: &[u8],
                     len: usize,
                     stop: &mut u8,
                     flag40: &mut u32,
                     timeout: u32,
                     validate: &mut dyn FnMut(&[u8]) -> bool,
                     reset: &mut dyn FnMut(&mut u32, &mut u8),
                     packet: &mut dyn FnMut(u8, &[u8], &mut u32, &mut u8)|
         -> u32 {
            let mut v6 = 0usize;
            if *stop == 0 {
                while v6 < len && data[v6] != R624HM_5766A0_ESC {
                    v6 += 1;
                }
            }
            if data[v6] != R624HM_5766A0_ESC {
                return len as u32;
            }
            if v6 + R624HM_5766A0_HEADER > len {
                return v6 as u32;
            }
            let l = data[v6 + 1] as u32;
            if l > max_len {
                return v6 as u32 + if l == 0xFE { 1 } else { 2 };
            }
            if v6 + R624HM_5766A0_HEADER + l as usize > len {
                return v6 as u32;
            }
            let v10 = l + 4;
            if !validate(&data[v6..v6 + v10 as usize]) {
                return v6 as u32 + 2;
            }
            if *flag40 != 0 {
                *flag40 = timeout;
                *stop = 1;
            }
            let total = v6 as u32 + v10;
            if l == 0xFF {
                reset(flag40, stop);
            } else if l != 0 {
                packet(l as u8, &data[v6 + 4..v6 + 4 + l as usize], flag40, stop);
            }
            total
        };

        let mut stop = 0u8;
        let mut flag40 = 0u32;
        let mut validate = |_: &[u8]| true;
        let mut reset = |_: &mut u32, _: &mut u8| panic!("no reset expected");
        let mut packet = |_: u8, _: &[u8], _: &mut u32, _: &mut u8| panic!("no packet expected");

        let data = [0x41u8, 0x42, 0x00];
        assert_eq!(
            model(
                8,
                &data,
                2,
                &mut stop,
                &mut flag40,
                400,
                &mut validate,
                &mut reset,
                &mut packet
            ),
            2
        );
        let data = [0x41u8, 0xFE, 0x03, 0x00];
        assert_eq!(
            model(
                8,
                &data,
                3,
                &mut stop,
                &mut flag40,
                400,
                &mut validate,
                &mut reset,
                &mut packet
            ),
            1
        );
        let data = [0x41u8, 0xFE, 0x03, 0, 0, 0, 0];
        assert_eq!(
            model(
                2,
                &data,
                7,
                &mut stop,
                &mut flag40,
                400,
                &mut validate,
                &mut reset,
                &mut packet
            ),
            3
        );
        let data = [0xFEu8, 0xFE, 0, 0, 0];
        assert_eq!(
            model(
                2,
                &data,
                5,
                &mut stop,
                &mut flag40,
                400,
                &mut validate,
                &mut reset,
                &mut packet
            ),
            1
        );
        let data = [0xFEu8, 0x03, 0, 0, 0, 0];
        assert_eq!(
            model(
                5,
                &data,
                5,
                &mut stop,
                &mut flag40,
                400,
                &mut validate,
                &mut reset,
                &mut packet
            ),
            0
        );

        let mut vlog = Vec::new();
        let mut bad = |b: &[u8]| {
            vlog.push(b.len());
            false
        };
        let data = [0xFEu8, 0x01, 0, 0, 0, 0];
        assert_eq!(
            model(
                1,
                &data,
                5,
                &mut stop,
                &mut flag40,
                400,
                &mut bad,
                &mut reset,
                &mut packet
            ),
            2
        );
        assert_eq!(vlog, vec![5]);

        let data = [0xFEu8, 0x03, 0, 0, 0x11, 0x22, 0x33, 0];
        let vlog = RefCell::new(Vec::new());
        let mut good = |b: &[u8]| {
            vlog.borrow_mut().push(b.len());
            true
        };
        let packets = RefCell::new(Vec::new());
        let mut pkt = |l: u8, p: &[u8], _f: &mut u32, _s: &mut u8| {
            packets.borrow_mut().push((l, p.to_vec()));
        };
        assert_eq!(
            model(
                3,
                &data,
                7,
                &mut stop,
                &mut flag40,
                400,
                &mut good,
                &mut reset,
                &mut pkt
            ),
            7
        );
        assert_eq!(*vlog.borrow(), vec![7]);
        assert_eq!(*packets.borrow(), vec![(3, vec![0x11, 0x22, 0x33])]);
        assert_eq!(stop, 0);
        assert_eq!(flag40, 0);
        packets.borrow_mut().clear();
        let mut flag40 = 5u32;
        assert_eq!(
            model(
                3,
                &data,
                7,
                &mut stop,
                &mut flag40,
                400,
                &mut good,
                &mut reset,
                &mut pkt
            ),
            7
        );
        assert_eq!(flag40, 400);
        assert_eq!(stop, 1);
        assert_eq!(*packets.borrow(), vec![(3, vec![0x11, 0x22, 0x33])]);

        let mut stop = 0u8;
        let mut flag40 = 0u32;
        let mut resets = 0;
        let mut rst = |_: &mut u32, _: &mut u8| resets += 1;
        let mut no_pkt = |_: u8, _: &[u8], _: &mut u32, _: &mut u8| panic!("0xFF is reset only");
        let mut data = vec![0u8; 260];
        data[0] = 0xFE;
        data[1] = 0xFF;
        assert_eq!(
            model(
                255,
                &data,
                259,
                &mut stop,
                &mut flag40,
                400,
                &mut good,
                &mut rst,
                &mut no_pkt
            ),
            259
        );
        assert_eq!(resets, 1);
        let data = [0xFEu8, 0, 0, 0, 0, 0];
        let mut reset = |_: &mut u32, _: &mut u8| panic!("zero length does nothing");
        assert_eq!(
            model(
                0,
                &data,
                4,
                &mut stop,
                &mut flag40,
                400,
                &mut good,
                &mut reset,
                &mut no_pkt
            ),
            4
        );
        let mut stop = 1u8;
        let data = [0x41u8, 0xFE, 0x03, 0, 0, 0, 0, 0];
        assert_eq!(
            model(
                8,
                &data,
                7,
                &mut stop,
                &mut flag40,
                400,
                &mut good,
                &mut reset,
                &mut no_pkt
            ),
            7
        );
    }

    #[test]
    fn r624hm_42ca90_shape_selector_table_and_default() {
        assert_pin(8);
        assert_eq!(R624HM_EAS[8], 0x0042_CA90);
        assert_eq!(R624HM_SIZES[8], 209);
        assert_eq!(R624HM_42CA90_DEFAULT, 44);
        assert_eq!(R624HM_42CA90_CASES.len(), 11);
        let model = |a1: i32, a2: i32| -> i32 {
            for &(x, y, v) in &R624HM_42CA90_CASES {
                if a1 == x && a2 == y {
                    return v;
                }
            }
            R624HM_42CA90_DEFAULT
        };
        for a1 in 0..8 {
            for a2 in 0..20 {
                let mut expected = 44;
                if a1 == 6 {
                    expected = match a2 {
                        1 => 42,
                        2 => 47,
                        3 => 45,
                        4 => 46,
                        7 => 41,
                        16 => 43,
                        17 => 44,
                        _ => 44,
                    };
                } else if a1 == 5 && matches!(a2, 1 | 7 | 16) {
                    expected = 40;
                } else if a1 == 5 && a2 == 17 {
                    expected = 44;
                }
                assert_eq!(model(a1, a2), expected, "a1={a1} a2={a2}");
            }
        }
        for &(a1, a2, v) in &R624HM_42CA90_CASES {
            assert_eq!(model(a1, a2), v);
        }
    }

    #[test]
    fn r624hm_4fc260_word_update_latch_and_last_word() {
        assert_pin(9);
        assert_eq!(R624HM_EAS[9], 0x004F_C260);
        assert_eq!(R624HM_SIZES[9], 209);
        assert_eq!(R624HM_4FC260_GATE_DUMP, [1u16; 7]);
        assert_eq!(R624HM_4FC260_FLAG0E_DUMP, [0u16; 7]);
        assert_eq!(R624HM_4FC260_FLAG12_DUMP, [0u16; 7]);
        assert_eq!(R624HM_4FC260_LAST_DUMP, [0u16; 7]);
        assert_eq!(R624HM_4FC260_TABLE16_DUMP, [1u16; 7]);
        assert_eq!(R624HM_4FC260_LOCK_PTR_DUMP, [0u32; 7]);

        let model = |gate: u16,
                     flag0e: &mut u16,
                     flag12: &mut u16,
                     last: &mut u16,
                     table: &mut [u16; 32],
                     a1: u32,
                     w: u16,
                     lookup: &dyn Fn(u32) -> i16,
                     lock_ptr: u32,
                     ebx: u32,
                     log: &mut Vec<String>|
         -> u32 {
            if gate != 0 {
                log.push(format!("enter:{lock_ptr}"));
                let idx = lookup(a1);
                if idx >= 0 {
                    table[idx as usize] = w;
                }
                log.push(format!("leave:{lock_ptr}"));
            } else if w == 12 {
                if *flag0e == 0 {
                    *flag0e = 1;
                    *flag12 = 1;
                }
            } else {
                log.push(format!("enter:{lock_ptr}"));
                *last = w;
                log.push(format!("leave:{lock_ptr}"));
            }
            ebx
        };

        let mut table = [0u16; 32];
        let mut flag0e = 0u16;
        let mut flag12 = 0u16;
        let mut last = 0u16;
        let mut log = Vec::new();
        let lookup16 = |a1: u32| if a1 == 0x1234 { 16i16 } else { -1i16 };
        assert_eq!(
            model(
                1,
                &mut flag0e,
                &mut flag12,
                &mut last,
                &mut table,
                0x1234,
                200,
                &lookup16,
                0,
                0xCAFE,
                &mut log
            ),
            0xCAFE
        );
        assert_eq!(table[16], 200);
        assert_eq!(log, vec!["enter:0", "leave:0"]);
        table[16] = 1;
        log.clear();
        assert_eq!(
            model(
                1,
                &mut flag0e,
                &mut flag12,
                &mut last,
                &mut table,
                0x9999,
                77,
                &lookup16,
                0,
                7,
                &mut log
            ),
            7
        );
        assert_eq!(table[16], 1);
        assert_eq!(log, vec!["enter:0", "leave:0"]);
        log.clear();
        assert_eq!(
            model(
                0,
                &mut flag0e,
                &mut flag12,
                &mut last,
                &mut table,
                0,
                12,
                &lookup16,
                0,
                0,
                &mut log
            ),
            0
        );
        assert_eq!((flag0e, flag12), (1, 1));
        assert!(log.is_empty());
        assert_eq!(
            model(
                0,
                &mut flag0e,
                &mut flag12,
                &mut last,
                &mut table,
                0,
                12,
                &lookup16,
                0,
                0,
                &mut log
            ),
            0
        );
        assert_eq!((flag0e, flag12), (1, 1));
        assert_eq!(
            model(
                0,
                &mut flag0e,
                &mut flag12,
                &mut last,
                &mut table,
                0,
                13,
                &lookup16,
                0,
                0,
                &mut log
            ),
            0
        );
        assert_eq!(last, 13);
        assert_eq!(log, vec!["enter:0", "leave:0"]);
    }

    #[test]
    fn r624hm_5347d0_name_prefix_lookup_and_copy_fallback() {
        assert_pin(10);
        assert_eq!(R624HM_EAS[10], 0x0053_47D0);
        assert_eq!(R624HM_SIZES[10], 209);
        assert_eq!(R624HM_5347D0_COUNT_DUMP, [43u32; 7]);
        assert_eq!(R624HM_5347D0_STRIDE, 20);
        assert_eq!(R624HM_5347D0_NAME_LEN, 4);
        assert_eq!(
            R624HM_5347D0_LOOKUP_PTR_DUMP,
            [0, 0, 0, 0, 0, 0x0321_D740, 0]
        );
        assert_eq!(R624HM_5347D0_NAMES[0], "");
        assert_eq!(R624HM_5347D0_NAMES[1], "nfsk");
        assert_eq!(R624HM_5347D0_NAMES[2], "but1");
        assert_eq!(R624HM_5347D0_NAMES[3], "but6");
        assert_eq!(R624HM_5347D0_NAMES[41], "B__g");
        assert_eq!(R624HM_5347D0_NAMES[42], "");
        assert_eq!(R624HM_5347D0_NAMES.len(), 43);

        let cmp4 = |name: &str, s: &str| -> bool {
            let nb = name.as_bytes();
            let sb = s.as_bytes();
            for i in 0..4 {
                let a = if i < nb.len() { nb[i] } else { 0 };
                let b = if i < sb.len() { sb[i] } else { 0 };
                if a != b {
                    return false;
                }
                if a == 0 {
                    return true;
                }
            }
            true
        };
        let model = |a1: Option<&str>,
                     names: &[&str; 43],
                     count: usize,
                     lookup: &mut dyn FnMut(u32) -> u32,
                     alloc: &mut dyn FnMut(u32) -> i32,
                     copy: &mut dyn FnMut(usize, &str),
                     log: &mut Vec<String>|
         -> i32 {
            let Some(s) = a1 else {
                return -1;
            };
            for i in 0..count {
                if cmp4(names[i], s) {
                    log.push(format!("hit:{i}"));
                    return i as i32;
                }
            }
            let r = lookup(0x0072_9290);
            if r == 0 {
                log.push("lookup0".to_string());
                return -1;
            }
            let idx = alloc(r);
            if (idx as u16) != 0 {
                copy(idx as usize, s);
            }
            idx
        };
        let lookup_log = RefCell::new(Vec::new());
        let mut lookup = |p: u32| {
            lookup_log.borrow_mut().push(p);
            0u32
        };
        let mut alloc = |_: u32| -> i32 { panic!("no alloc when lookup is zero") };
        let mut copy = |_: usize, _: &str| panic!("no copy on failure");
        let mut log = Vec::new();
        assert_eq!(
            model(
                None,
                &R624HM_5347D0_NAMES,
                43,
                &mut lookup,
                &mut alloc,
                &mut copy,
                &mut log
            ),
            -1
        );
        assert!(lookup_log.borrow().is_empty());
        assert_eq!(
            model(
                Some("nfsk"),
                &R624HM_5347D0_NAMES,
                43,
                &mut lookup,
                &mut alloc,
                &mut copy,
                &mut log
            ),
            1
        );
        assert_eq!(
            model(
                Some("B__g"),
                &R624HM_5347D0_NAMES,
                43,
                &mut lookup,
                &mut alloc,
                &mut copy,
                &mut log
            ),
            41
        );
        assert_eq!(
            model(
                Some(""),
                &R624HM_5347D0_NAMES,
                43,
                &mut lookup,
                &mut alloc,
                &mut copy,
                &mut log
            ),
            0
        );
        log.clear();
        assert_eq!(
            model(
                Some("zzzz"),
                &R624HM_5347D0_NAMES,
                43,
                &mut lookup,
                &mut alloc,
                &mut copy,
                &mut log
            ),
            -1
        );
        assert_eq!(*lookup_log.borrow(), vec![0x0072_9290]);
        assert_eq!(log, vec!["lookup0"]);

        let mut lookup = |_: u32| 0x1234u32;
        let alloc_log = RefCell::new(Vec::new());
        let mut alloc = |r: u32| {
            alloc_log.borrow_mut().push(r);
            0i32
        };
        let copy_log = RefCell::new(Vec::new());
        let mut copy = |i: usize, s: &str| copy_log.borrow_mut().push((i, s.to_string()));
        let mut log = Vec::new();
        assert_eq!(
            model(
                Some("zzzz"),
                &R624HM_5347D0_NAMES,
                43,
                &mut lookup,
                &mut alloc,
                &mut copy,
                &mut log
            ),
            0
        );
        assert_eq!(*alloc_log.borrow(), vec![0x1234]);
        assert!(copy_log.borrow().is_empty());
        let mut alloc = |_: u32| 7i32;
        assert_eq!(
            model(
                Some("zzzz"),
                &R624HM_5347D0_NAMES,
                43,
                &mut lookup,
                &mut alloc,
                &mut copy,
                &mut log
            ),
            7
        );
        assert_eq!(*copy_log.borrow(), vec![(7, "zzzz".to_string())]);
    }

    #[test]
    fn r624hm_48b0e0_pack_words_and_invoke_callback() {
        assert_pin(11);
        assert_eq!(R624HM_EAS[11], 0x0048_B0E0);
        assert_eq!(R624HM_SIZES[11], 210);
        assert_eq!(R624HM_48B0E0_HIGH_OFF, 0x60);
        assert_eq!(R624HM_48B0E0_W64_OFF, 0x64);
        assert_eq!(R624HM_48B0E0_W66_OFF, 0x66);
        assert_eq!(R624HM_48B0E0_CALLBACK_OFF, 0x80);

        #[derive(Clone, Copy)]
        struct Track {
            high: i32,
            w64: u16,
            w66: u16,
            cb: u32,
        }
        let model = |ptr: i32,
                     tr: &mut Track,
                     a2: i32,
                     a3: i32,
                     a4: i32,
                     d20: &mut dyn FnMut(i32, i32) -> i32,
                     c70: &mut dyn FnMut(i32, i32) -> i32,
                     c50: &mut dyn FnMut(i32) -> i32,
                     cb: &mut dyn FnMut(u32, i32) -> i32,
                     log: &mut Vec<String>|
         -> i32 {
            let v10 = d20(ptr, a4);
            if v10 < 0 {
                return 0;
            }
            let v11 = c70(ptr, a3);
            if v11 < 0 {
                return 0;
            }
            let v12 = (tr.high >> 16) + v11;
            if c50(ptr) - 1 < v12 {
                return 0;
            }
            tr.w64 = v12 as u16;
            tr.w66 = v10 as u16;
            if tr.cb != 0 {
                let packed = v12.wrapping_add(v10.wrapping_shl(16)) as u32;
                log.push(format!("cb:{packed:08X}:{a2}"));
                return cb(packed, a2);
            }
            0
        };

        let mut tr = Track {
            high: 0x0005_0003,
            w64: 0,
            w66: 0,
            cb: 0x9000,
        };
        let mut d20_log = Vec::new();
        let mut d20 = |p: i32, a4: i32| {
            d20_log.push((p, a4));
            -1i32
        };
        let mut c70 = |_: i32, _: i32| panic!("must not call after d20<0");
        let mut c50 = |_: i32| panic!("must not call after d20<0");
        let mut cb = |_: u32, _: i32| panic!("must not call");
        let mut log = Vec::new();
        assert_eq!(
            model(0x1000, &mut tr, 1, 2, 3, &mut d20, &mut c70, &mut c50, &mut cb, &mut log),
            0
        );
        assert_eq!(d20_log, vec![(0x1000, 3)]);

        let mut d20 = |_: i32, _: i32| 9i32;
        let mut c70 = |_: i32, _: i32| -1i32;
        let mut c50 = |_: i32| panic!("must not call after c70<0");
        let mut cb = |_: u32, _: i32| panic!("must not call");
        assert_eq!(
            model(0x1000, &mut tr, 1, 2, 3, &mut d20, &mut c70, &mut c50, &mut cb, &mut log),
            0
        );
        assert_eq!(tr.w64, 0);

        let mut d20 = |_: i32, _: i32| 9i32;
        let mut c70 = |_: i32, _: i32| 7i32;
        let mut c50 = |_: i32| 12i32;
        let mut cb = |_: u32, _: i32| panic!("cb is zero");
        tr.cb = 0;
        assert_eq!(
            model(0x1000, &mut tr, 1, 2, 3, &mut d20, &mut c70, &mut c50, &mut cb, &mut log),
            0
        );
        assert_eq!(tr.w64, 0);
        assert_eq!(tr.w66, 0);
        let mut c50 = |_: i32| 13i32;
        assert_eq!(
            model(0x1000, &mut tr, 1, 2, 3, &mut d20, &mut c70, &mut c50, &mut cb, &mut log),
            0
        );
        assert_eq!((tr.w64, tr.w66), (12, 9));

        tr.cb = 0x9000;
        let mut cb_log = Vec::new();
        let mut cb = |packed: u32, a2: i32| {
            cb_log.push((packed, a2));
            0x77i32
        };
        assert_eq!(
            model(0x1000, &mut tr, 0x55, 2, 3, &mut d20, &mut c70, &mut c50, &mut cb, &mut log),
            0x77
        );
        assert_eq!(cb_log, vec![(0x0009_000C, 0x55)]);
        assert_eq!(log, vec!["cb:0009000C:85"]);

        let mut tr = Track {
            high: -1,
            w64: 0,
            w66: 0,
            cb: 0,
        };
        let mut c70 = |_: i32, _: i32| 3i32;
        let mut c50 = |_: i32| 3i32;
        let mut cb = |_: u32, _: i32| 0;
        assert_eq!(
            model(0x1000, &mut tr, 0, 0, 0, &mut d20, &mut c70, &mut c50, &mut cb, &mut log),
            0
        );
        assert_eq!((tr.w64, tr.w66), (2, 9));
    }

    #[test]
    fn r624hm_42a260_window_gate_slow_subtract_and_racer_scan() {
        assert_pin(12);
        assert_eq!(R624HM_EAS[12], 0x0042_A260);
        assert_eq!(R624HM_SIZES[12], 211);
        assert_eq!(R624HM_42A260_FLAG_DUMP, [0u32; 7]);
        assert_eq!(R624HM_42A260_COUNT_DUMP, [8, 8, 8, 8, 8, 0, 8]);
        assert_eq!(R624HM_42A260_RACERS_DUMP[0], 0x0066_1D98);
        assert_eq!(R624HM_42A260_RACERS_DUMP[7], 0x0066_6964);
        assert_eq!(
            R624HM_42A260_SPEEDS_DUMP,
            [1065, 1068, 1071, 1074, 1077, 1080, 1083, 1086]
        );
        assert_eq!(R624HM_42A260_MAIN_PTR_DUMP[0], 0x0066_286C);
        assert_eq!(R624HM_42A260_MAIN_PTR_DUMP[5], 0);
        assert_eq!(R624HM_42A260_LIMIT_DUMP_PAIRFINAL, 7);
        assert_eq!(R624HM_42A260_LIMIT_MAX, 0x31);
        assert_eq!(R624HM_42A260_SLOW_SUB, 10);

        struct Racer {
            speed: i32,
            flags: u8,
        }
        let model = |speed: i32,
                     limit: i32,
                     result_ptr: i32,
                     flag: u32,
                     sub: &mut dyn FnMut(i32) -> i32,
                     racers: &[Racer],
                     matches: &mut dyn FnMut(i32, i32, i32) -> bool,
                     trigger: &mut dyn FnMut(usize),
                     log: &mut Vec<String>|
         -> i32 {
            let mut v5 = speed;
            if limit < 0 || limit > R624HM_42A260_LIMIT_MAX {
                return result_ptr;
            }
            let r = sub(limit);
            if r != 0 {
                return r;
            }
            if flag != 0 && v5 > R624HM_42A260_SLOW_SUB {
                v5 -= R624HM_42A260_SLOW_SUB;
            }
            for (i, rc) in racers.iter().enumerate() {
                if matches(rc.speed, v5, R624HM_42A260_SLOW_SUB) {
                    if rc.flags & 4 == 0 {
                        log.push(format!("trigger:{i}"));
                        trigger(i);
                    }
                }
            }
            0
        };
        let sub_log = RefCell::new(Vec::new());
        let mut sub = |l: i32| {
            sub_log.borrow_mut().push(l);
            0i32
        };
        let racers = [
            Racer {
                speed: 1065,
                flags: 5,
            },
            Racer {
                speed: 1068,
                flags: 11,
            },
        ];
        let matches_log = RefCell::new(Vec::new());
        let mut matches = |s: i32, v: i32, d: i32| {
            matches_log.borrow_mut().push((s, v, d));
            s == 1068
        };
        let triggered = RefCell::new(Vec::new());
        let mut trigger = |i: usize| triggered.borrow_mut().push(i);
        let mut log = Vec::new();
        assert_eq!(
            model(
                100,
                -1,
                0x7C4DD4,
                0,
                &mut sub,
                &racers,
                &mut matches,
                &mut trigger,
                &mut log
            ),
            0x7C4DD4
        );
        assert!(sub_log.borrow().is_empty());
        assert_eq!(
            model(
                100,
                0x32,
                0x7C4DD4,
                0,
                &mut sub,
                &racers,
                &mut matches,
                &mut trigger,
                &mut log
            ),
            0x7C4DD4
        );
        assert!(sub_log.borrow().is_empty());
        let mut sub5 = |_: i32| 5i32;
        assert_eq!(
            model(
                100,
                7,
                0x7C4DD4,
                0,
                &mut sub5,
                &racers,
                &mut matches,
                &mut trigger,
                &mut log
            ),
            5
        );
        matches_log.borrow_mut().clear();
        assert_eq!(
            model(
                100,
                7,
                0x7C4DD4,
                0,
                &mut sub,
                &racers,
                &mut matches,
                &mut trigger,
                &mut log
            ),
            0
        );
        assert_eq!(
            *matches_log.borrow(),
            vec![(1065, 100, 10), (1068, 100, 10)]
        );
        assert_eq!(*triggered.borrow(), vec![1]);
        assert_eq!(log, vec!["trigger:1"]);

        // A matched racer with bit 4 set is skipped; non-matching racers never trigger.
        triggered.borrow_mut().clear();
        log.clear();
        let mut matches_first = |s: i32, _v: i32, _d: i32| s == 1065;
        assert_eq!(
            model(
                100,
                7,
                0x7C4DD4,
                0,
                &mut sub,
                &racers,
                &mut matches_first,
                &mut trigger,
                &mut log
            ),
            0
        );
        assert!(triggered.borrow().is_empty());
        assert!(log.is_empty());

        // Slow flag subtracts 10 only when speed > 10.
        matches_log.borrow_mut().clear();
        let mut matches_none = |s: i32, v: i32, d: i32| {
            matches_log.borrow_mut().push((s, v, d));
            false
        };
        assert_eq!(
            model(
                1068,
                7,
                0x7C4DD4,
                1,
                &mut sub,
                &racers,
                &mut matches_none,
                &mut trigger,
                &mut log
            ),
            0
        );
        assert_eq!(matches_log.borrow()[0], (1065, 1058, 10));
        matches_log.borrow_mut().clear();
        assert_eq!(
            model(
                10,
                7,
                0x7C4DD4,
                1,
                &mut sub,
                &racers,
                &mut matches_none,
                &mut trigger,
                &mut log
            ),
            0
        );
        assert_eq!(matches_log.borrow()[0], (1065, 10, 10));
        matches_log.borrow_mut().clear();
        assert_eq!(
            model(
                100,
                7,
                0x7C4DD4,
                0,
                &mut sub,
                &[],
                &mut matches_none,
                &mut trigger,
                &mut log
            ),
            0
        );
        assert!(matches_log.borrow().is_empty());
    }

    #[test]
    fn r624hm_47a0f0_palette_texture_header_and_rows() {
        assert_pin(13);
        assert_eq!(R624HM_EAS[13], 0x0047_A0F0);
        assert_eq!(R624HM_SIZES[13], 211);
        assert_eq!(R624HM_47A0F0_NAME_EMPTY, "");
        assert_eq!(R624HM_47A0F0_NAME_NEXT, "Cr_show");
        assert_eq!(R624HM_47A0F0_SIZE, 0x0004_0014);
        assert_eq!(R624HM_47A0F0_SIZE, 262164);
        assert_eq!(R624HM_47A0F0_FLAGS, 0x10);
        assert_eq!(R624HM_47A0F0_HEADER_BYTE, 0x7D);
        assert_eq!(R624HM_47A0F0_DIM, 256);
        assert_eq!(R624HM_47A0F0_TEXELS, 65536);
        assert_eq!(R624HM_47A0F0_ALPHA, 0xFF00_0000);
        assert_eq!(R624HM_47A0F0_TARGET_DUMP, [0u32; 7]);
        assert_eq!(R624HM_47A0F0_SUBMIT_ARG, 0x40);
        assert_eq!(R624HM_47A0F0_PALETTE_ARG, 255);

        let model = |buf: &mut Vec<u8>,
                     palette: &mut dyn FnMut(usize) -> u32,
                     alloc: &mut dyn FnMut(u32, u32, u32) -> u32,
                     submit: &mut dyn FnMut(u32, u32, u32, u32),
                     free: &mut dyn FnMut(u32) -> u32,
                     log: &mut Vec<String>|
         -> u32 {
            let v7 = alloc(
                R624HM_47A0F0_NAME_VA,
                R624HM_47A0F0_SIZE,
                R624HM_47A0F0_FLAGS,
            );
            assert_eq!(v7, 0x0020_0000);
            let base = (v7 - 0x0020_0000) as usize;
            buf[base] = 0;
            buf[base] |= R624HM_47A0F0_HEADER_BYTE;
            let dim = (R624HM_47A0F0_DIM as u16).to_le_bytes();
            buf[base + 4..base + 6].copy_from_slice(&dim);
            buf[base + 6..base + 8].copy_from_slice(&dim);
            let mut cursor = base + 16;
            for i in 0..R624HM_47A0F0_DIM {
                let c = palette(i);
                let texel = (c & 0x00FF_FFFF) | R624HM_47A0F0_ALPHA;
                let bytes = texel.to_le_bytes();
                for _ in 0..R624HM_47A0F0_DIM {
                    buf[cursor..cursor + 4].copy_from_slice(&bytes);
                    cursor += 4;
                }
                log.push(format!("row:{i}:{texel:08X}"));
            }
            assert_eq!(cursor, base + 0x0004_0010);
            submit(0x0068_C470, v7, 0, R624HM_47A0F0_SUBMIT_ARG);
            free(v7)
        };
        let mut buf = vec![0u8; R624HM_47A0F0_SIZE as usize];
        let mut palette_calls = Vec::new();
        let mut palette = |i: usize| {
            palette_calls.push(i);
            0xAA00_0000 | ((i as u32) << 16) | ((i as u32) << 8) | (i as u32)
        };
        let mut alloc_log = Vec::new();
        let mut alloc = |name: u32, size: u32, flags: u32| {
            alloc_log.push((name, size, flags));
            0x0020_0000u32
        };
        let mut submit_log = Vec::new();
        let mut submit = |target: u32, ptr: u32, a3: u32, a4: u32| {
            submit_log.push((target, ptr, a3, a4));
        };
        let mut free_log = Vec::new();
        let mut free = |ptr: u32| {
            free_log.push(ptr);
            1u32
        };
        let mut log = Vec::new();
        assert_eq!(
            model(
                &mut buf,
                &mut palette,
                &mut alloc,
                &mut submit,
                &mut free,
                &mut log
            ),
            1
        );
        assert_eq!(alloc_log, vec![(0x0059_47E6, 0x0004_0014, 0x10)]);
        assert_eq!(submit_log, vec![(0x0068_C470, 0x0020_0000, 0, 0x40)]);
        assert_eq!(free_log, vec![0x0020_0000]);
        assert_eq!(palette_calls.len(), 256);
        assert_eq!(buf[0], 0x7D);
        assert_eq!(&buf[1..4], &[0, 0, 0]);
        assert_eq!(u16::from_le_bytes([buf[4], buf[5]]), 256);
        assert_eq!(u16::from_le_bytes([buf[6], buf[7]]), 256);
        for i in 0..256usize {
            let expected = 0xFF00_0000 | ((i as u32) << 16) | ((i as u32) << 8) | (i as u32);
            let first = 16 + i * 256 * 4;
            let last = first + 255 * 4;
            assert_eq!(
                u32::from_le_bytes([buf[first], buf[first + 1], buf[first + 2], buf[first + 3]]),
                expected
            );
            assert_eq!(
                u32::from_le_bytes([buf[last], buf[last + 1], buf[last + 2], buf[last + 3]]),
                expected
            );
        }
        assert_eq!(log.len(), 256);
        assert_eq!(log[0], "row:0:FF000000");
        assert_eq!(log[255], "row:255:FFFFFFFF");
        assert_eq!(
            u32::from_le_bytes([buf[16], buf[17], buf[18], buf[19]]),
            0xFF00_0000
        );
    }
}
