//! Round 627 Batch IJ -- dump-numeric alignment of 26 functions (172..184 B).
//!
//! Evidence is limited to the decompiled bodies, the disassembly of the exact
//! pinned byte ranges, and the seven sparse, ranges-mapped dumps loaded through
//! `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea, size)`,
//! never raw VA indexing). Every one of the 26 code ranges is byte-identical in
//! 7/7 dumps (total 4608 bytes). All targets have `callers=0`, so the models
//! below are driven by the dumped globals/immediates and by synthetic inputs;
//! external callees are represented by closures.
//!
//! Groups:
//! * `5063A0` presentation-3D-car setup (six f32 copies, 526230 with 0x32).
//! * `485F20` allocator-backed list registration (`0x377/0x2FB/0x2FC`).
//! * `514B40` dated sort comparator (difftime vs strcmp).
//! * `5159C0` persona-copy + `4820F0` registration (len min(0x1F,0xC)=12).
//! * `54E780` WM paint handler (BeginPaint/EndPaint + lazy callback).
//! * `568F35` nibble-to-RGB565 table expansion (table `0xA1173C` all zero).
//! * `442130`/`4421E0` two player car-select state machines.
//! * `4A6A50` showcase track package name (`flag`, `Data\FeArt\Track\home.qfs`).
//! * `57B71B` 16.16 fixed-point dword-table interpolator.
//! * `485640`/`4858B0` ghost/replay file openers (`gst` / `rp4`).
//! * `4DF910` four-slot `%04d` record loader (`0x81ACC0` zeroed).
//! * `505610` background-selector cycle over `0x5BE958/0x5BE9C8/0x5BEA70/0x5BEAE0`.
//! * `57B0F0` MMX i16->u8 double/saturate/shift/xor80 block converter.
//! * `48E3E0` B00 / LOCATION_TRACKS_LIST callback wiring.
//! * `514280` persona prompt registration (`Please enter a new persona name.`).
//! * `46E210` recursive table dispatch (`0x689448`, stride 136, flag byte&8).
//! * `450910` signed-i16 conversion compare (-1/0/1).
//! * `4A88A0`/`4A9E90` text-box value measurement (`%d` / `%.6f`).
//! * `555150` per-32-float record forwarder to 554A80.
//! * `4AF310` race/menu object initialiser (`bup1/bdn1/yup1/ydn1`).
//! * `514870` top-level state callback (4819F0 0/1/other).
//! * `4A1F50` showcase stats wiring (`SHOWCASE_3DCAR`, `statschoice[b]`).
//! * `513B30` two text-measure calls (0x14 / 0x15 allocations, 205, 0xFF00A99E).

#![allow(dead_code)]

pub const R627IJ_DUMPS: [&str; 7] = crate::common::DUMPS;

pub const R627IJ_NAMES: [&str; 26] = [
    "sub_5063A0",
    "sub_485F20",
    "sub_514B40",
    "sub_5159C0",
    "sub_54E780",
    "sub_568F35",
    "sub_442130",
    "sub_4421E0",
    "sub_4A6A50",
    "sub_57B71B",
    "sub_485640",
    "sub_4DF910",
    "sub_505610",
    "sub_57B0F0",
    "sub_48E3E0",
    "sub_514280",
    "sub_46E210",
    "sub_450910",
    "sub_4A88A0",
    "sub_555150",
    "sub_4858B0",
    "sub_4AF310",
    "sub_514870",
    "sub_4A1F50",
    "sub_4A9E90",
    "sub_513B30",
];

pub const R627IJ_EAS: [u32; 26] = [
    0x0050_63A0,
    0x0048_5F20,
    0x0051_4B40,
    0x0051_59C0,
    0x0054_E780,
    0x0056_8F35,
    0x0044_2130,
    0x0044_21E0,
    0x004A_6A50,
    0x0057_B71B,
    0x0048_5640,
    0x004D_F910,
    0x0050_5610,
    0x0057_B0F0,
    0x0048_E3E0,
    0x0051_4280,
    0x0046_E210,
    0x0045_0910,
    0x004A_88A0,
    0x0055_5150,
    0x0048_58B0,
    0x004A_F310,
    0x0051_4870,
    0x004A_1F50,
    0x004A_9E90,
    0x0051_3B30,
];

pub const R627IJ_SIZES: [u16; 26] = [
    172, 173, 173, 173, 173, 173, 174, 174, 174, 174, 175, 175, 175, 175, 176, 177, 178, 179, 182,
    182, 183, 183, 183, 184, 184, 184,
];

pub const R627IJ_CODE_SHA256: [&str; 26] = [
    "ddd2ba0604f2cf54a456af4bc8005581b05313b391736190e001a7b79453762c",
    "0a95ad84512c7501a71de3ef14b3178e4b278a5fac8e85aee4c27679f8609694",
    "f49dff008536ff0f134a0ea5964e33bf451dac04bb6b095941cc91c90d3dc93d",
    "e5e391f8d1347d7ee70fd1a83b0d3f91d4d5ded693fa9e55aa2c800218bbc446",
    "fab48a66e2f76899381ec2f579857606ac0955621a9f01e5eee71428c6249241",
    "9f91e8c6af36030291d16a8c58e48531daf13c840f7e4d79994f0039c0175c66",
    "57efc73597b6a06a22c5669b11d3c161171f2ae4991e03a6879069e061e10d97",
    "a53cb22c43b2990e48a3f1a638486ad22790f5b8bcb9a6dca1b345f99d6bb454",
    "76e1d82d904280d321f45fc452a6c60d4cd34c9535d5b6db3814c5bc8250841a",
    "0781a57eee9f14a6d95e515660a5d37944350a9471344185a25e5e5a38c5583c",
    "85dec3042ccf85f2e7f649515954ecabc915458127234fca799aaf435bec4523",
    "f5b588b0fc57d74fd4bcd4be748e60bd7c8e161eeb5caf2a0eeeff3ee0a65628",
    "1dbe79fb09c487cc2873910ae8b63b9dfa129f7c410616aeac1f34c77074df65",
    "8534ed9ad61a38f88dbd890265308be69c12f01946738726578e4a681317e737",
    "b3fc5eb6aff6867756071896620b314fb056a702f76042afce49168da4957424",
    "f8e936accd915c6b6652800d6730528c36593736df012852aa17f7a73103f481",
    "27d4c0c745c806db1df2f8681488ef766f6cc76d337463e3131ab941694de3d5",
    "eb1e7608dada7866f481b19f70310f93455016a9134f5ff7816994b2441311e6",
    "2eaf24f68aac383863ef795461268250be4b94d71baa7bd5587f362ea815dd69",
    "c8083f074e61acab0c3cbcac55bf820e0f2fa20a38b10ab372569c2c35996f7e",
    "7d8ed247c7baa95324c4ddef8348589d6ed88de51f4a8911c29bc757b77b6bb5",
    "96832ec95b07717b47c10b00da2d0eee3cd54206efd3cd2dce6be6a54cac6860",
    "652f4394cad8b9149c09d3ce7a1f3f8e5aaa2bb5375b8c29da0c715be50cb7f7",
    "4050aa4a0515727d4eb192ac726f910282491314baf01803557aeb3c4b1df0f8",
    "5da781be08daab3a5e2ce2cec67bbcb68959ac82785bcc388fa0067d2646f5c4",
    "d7201f456d5016b1dec20f5b80835bb3599222cd544acbb091452c26f2ca5eca",
];

pub const R627IJ_CODE_FNV64: [u64; 26] = [
    0xF10D_AB90_AA6A_B95A,
    0x8F43_58F3_58FF_7288,
    0x2779_35EC_8E86_5E04,
    0x9BE6_B09B_2DB6_BAC8,
    0x5FF2_B5D3_2C0B_0D12,
    0x7136_F779_3AC9_9077,
    0xAEA4_E67C_C42D_CB8A,
    0x1390_74E8_1CD1_67FE,
    0x212D_8271_0FE6_6F0C,
    0x9C80_4574_CEE2_6438,
    0x94BD_6F12_E830_273A,
    0xFA5B_43B3_F4E2_A4BD,
    0x9BC8_3266_A4AB_B44E,
    0x5AC5_0A0D_7E6D_0C57,
    0x36ED_3BA8_5B89_D768,
    0x1693_D53C_C257_B295,
    0xA811_3511_3848_AEBE,
    0x206B_9C2D_BCCD_1ABF,
    0x7EA5_ED59_4751_6ACA,
    0x08A4_4DF3_F787_DFFB,
    0x2D79_ED46_36C4_3458,
    0xDBAE_24B5_1FBA_C7F2,
    0x8674_C100_4ECD_AE3C,
    0x1461_BD39_E7C5_D045,
    0x47A4_C301_6B6F_3C2D,
    0x8309_D2E1_6CF2_419A,
];

// ---------------------------------------------------------------------------
// Dump constants (all read through `kit.load()` ranges-mapped scalars)
// ---------------------------------------------------------------------------

/// 0x5BEB64..0x5BEB78 in 7/7 dumps: 1.25, -1.0, 7.5, -1/36, 5/6, 0.0.
pub const R627IJ_F32_5BEB64_BEFORE: [u32; 6] = [
    0x3FA0_0000,
    0xBF80_0000,
    0x40F0_0000,
    0xBCE3_8E39,
    0x3F55_5555,
    0x0000_0000,
];
/// 0x741B84..0x741B98 in 7/7 dumps: all zero (the copy source).
pub const R627IJ_F32_741B84: [u32; 6] = [0; 6];
/// 0xA1173C .. +0x20: 16 RGB565 words, all zero in 7/7 dumps.
pub const R627IJ_LUT_A1173C: [u16; 16] = [0; 16];
/// 0x5B89B4[0..4] -> strings "home", "redr", "atla", "rock" in 7/7 dumps.
pub const R627IJ_TRACK_NAMES: [&str; 4] = ["home", "redr", "atla", "rock"];
/// 0x5C7AF0 qword in 7/7 dumps (MMX `pxor` mask: 8x 0x80).
pub const R627IJ_5C7AF0_MASK: u64 = 0x8080_8080_8080_8080;
/// 0x5BEB50[0..5] pointers: 0x5BE958, 0x5BE9C8, 0x5BEA70, 0x5BEAE0, 0.
pub const R627IJ_5BEB50: [u32; 5] = [0x005B_E958, 0x005B_E9C8, 0x005B_EA70, 0x005B_EAE0, 0];
/// low 16 bits of dword 0x5BE930 in 7/7 dumps: 0xFF51 == (6 - 181) & 0xFFFF.
pub const R627IJ_5BE930_WORD: u16 = 0xFF51;
/// 0x689448[0..16]: only slot 0 is non-zero in every dump (`[1..15]` all 0).
pub const R627IJ_689448_NONZERO: [bool; 16] = [
    true, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false,
];
/// 0x68952C + 136*i byte & 8 in 7/7 dumps: all zero for i in 0..16.
pub const R627IJ_68952C_BIT8: [u8; 16] = [0; 16];
/// 0x4FC9D0(1) -> "SaveData\\" in 7/7 dumps.
pub const R627IJ_SAVEDATA: &str = "SaveData\\";
/// 0x4FC9D0(0xD) -> "Data\\FeArt\\Track\\" in 7/7 dumps.
pub const R627IJ_FEART_TRACK: &str = "Data\\FeArt\\Track\\";
/// 0x4FC9D0(0xB) -> "Data\\FeArt\\" in 7/7 dumps.
pub const R627IJ_FEART: &str = "Data\\FeArt\\";

mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    // ------------------------------------------------------------------
    // sub_5063A0
    // ------------------------------------------------------------------

    fn model_5063a0(a1: u32, src: [u32; 6], log: &mut Vec<String>) -> (i32, [u32; 6]) {
        log.push("41fe00 _wcpp_1_unwind_leave__19".to_string());
        let obj = 0x002A_0000u32;
        log.push(format!("47ee80(eax={a1:#x},edx=0x59e0ec)= {obj:#x}"));
        log.push(format!("4481b0(eax={obj:#x},edx=1)"));
        log.push("obj+0x64=0x5beb64; obj+0x68=0".to_string());
        log.push("copy 6xf32 [0x741b84..0x741b98] -> [0x5beb64..0x5beb78]".to_string());
        log.push("526230(eax=[0x72b830]=0,edx=0x32,ebx=[0x7c3c10]=0)".to_string());
        (0, src)
    }

    #[test]
    fn r627ij_5063a0_presentation3d_car_fields() {
        assert_eq!(R627IJ_F32_741B84, [0u32; 6]);
        assert_eq!(
            R627IJ_F32_5BEB64_BEFORE,
            [
                0x3FA0_0000,
                0xBF80_0000,
                0x40F0_0000,
                0xBCE3_8E39,
                0x3F55_5555,
                0
            ]
        );
        assert_eq!(f32::from_bits(0x3FA0_0000), 1.25);
        assert_eq!(f32::from_bits(0xBF80_0000), -1.0);
        assert_eq!(f32::from_bits(0x40F0_0000), 7.5);
        assert!((f32::from_bits(0xBCE3_8E39) + 1.0 / 36.0).abs() < 1e-7);
        assert!((f32::from_bits(0x3F55_5555) - 5.0 / 6.0).abs() < 1e-6);

        let mut log = Vec::new();
        let (r, copied) = model_5063a0(0x101, R627IJ_F32_741B84, &mut log);
        assert_eq!(r, 0);
        assert_eq!(copied, [0u32; 6]);
        assert_ne!(copied, R627IJ_F32_5BEB64_BEFORE);
        assert_eq!(
            log,
            vec![
                "41fe00 _wcpp_1_unwind_leave__19",
                "47ee80(eax=0x101,edx=0x59e0ec)= 0x2a0000",
                "4481b0(eax=0x2a0000,edx=1)",
                "obj+0x64=0x5beb64; obj+0x68=0",
                "copy 6xf32 [0x741b84..0x741b98] -> [0x5beb64..0x5beb78]",
                "526230(eax=[0x72b830]=0,edx=0x32,ebx=[0x7c3c10]=0)",
            ]
        );
    }

    // ------------------------------------------------------------------
    // sub_485F20
    // ------------------------------------------------------------------

    fn model_485f20(
        g7273a8: u32,
        log: &mut Vec<String>,
        f489520: &mut dyn FnMut(u32) -> i32,
        f488ff0: &mut dyn FnMut(u32, i32, u32, i32) -> i32,
        f530080: &mut dyn FnMut(u32, u32) -> (u32, u32),
    ) -> (i32, [u32; 4], Vec<u32>) {
        let mut g = [0u32; 4]; // 726EB8 .. 726EC4
        let mut reg = Vec::new();
        let v3 = f489520(g7273a8);
        log.push(format!("489520({g7273a8:#x})={v3}"));
        if v3 >= 0 {
            let r = f488ff0(g7273a8, v3, 0x0072_73B0, 0);
            log.push(format!(
                "488ff0(eax={g7273a8:#x},edx={v3},ecx=0x7273b0,ebx=0)={r}"
            ));
            if r == 1 {
                let (p1, e1) = f530080(0x377, 0x0072_73B0);
                g[0] = p1;
                g[1] = e1; // ecx leftover of the first 530080 = &dword_89A34C[0x377]
                let (p2, e2) = f530080(0x2FB, e1);
                g[2] = p2;
                let (p3, _e3) = f530080(0x2FC, e2);
                g[3] = p3;
                log.push(format!(
                    "530080 x3 sizes 0x377,0x2fb,0x2fc; 0x726ebc={e1:#x}"
                ));
                reg = vec![2, 0x0072_6EB8, 0x0072_6EC0, 2, 0, 1, 0, 0x0048_5EC0];
                log.push(
                    "481a00(eax=2,edx=0x726eb8,ecx=0x726ec0,ebx=2,stack=[0,1,0,0x485ec0])"
                        .to_string(),
                );
            }
        }
        (2, g, reg)
    }

    #[test]
    fn r627ij_485f20_lookup_alloc_register() {
        let mut log = Vec::new();
        let mut f1 = |g: u32| {
            assert_eq!(g, 0);
            5
        };
        let mut f2 = |g: u32, v: i32, ecx: u32, ebx: i32| {
            assert_eq!((g, v, ecx, ebx), (0, 5, 0x0072_73B0, 0));
            1
        };
        let mut calls = 0;
        let mut f3 = |sz: u32, ecx: u32| -> (u32, u32) {
            calls += 1;
            match calls {
                1 => {
                    assert_eq!((sz, ecx), (0x377, 0x0072_73B0));
                    // pairfinal 0x89A34C=0x5BA1A20 -> slot 0x5BA1A20 + 4*0x377
                    (0x1000_0000, 0x5BA1_A20 + 4 * 0x377)
                }
                2 => {
                    assert_eq!((sz, ecx), (0x2FB, 0x5BA1_A20 + 4 * 0x377));
                    (0x1000_1000, 0x005B_A300)
                }
                3 => {
                    assert_eq!((sz, ecx), (0x2FC, 0x005B_A300));
                    (0x1000_2000, 0x005B_A304)
                }
                _ => panic!("too many allocations"),
            }
        };
        let (r, g, reg) = model_485f20(0, &mut log, &mut f1, &mut f2, &mut f3);
        assert_eq!(r, 2);
        assert_eq!(calls, 3);
        assert_eq!(
            g,
            [
                0x1000_0000,
                0x5BA1_A20 + 4 * 0x377,
                0x1000_1000,
                0x1000_2000
            ]
        );
        assert_eq!(g[1], 0x5BA2_7FC); // pairfinal 0x89A34C + 0x377*4
        assert_eq!(reg, vec![2, 0x726EB8, 0x726EC0, 2, 0, 1, 0, 0x0048_5EC0]);
        assert_eq!(
            log.last().unwrap(),
            "481a00(eax=2,edx=0x726eb8,ecx=0x726ec0,ebx=2,stack=[0,1,0,0x485ec0])"
        );

        // Guard fails: 489520 < 0, or 488FF0 != 1 -> no allocation, no 481A00.
        for (v3, res) in [(-1i32, 1i32), (3, 0)] {
            let mut zero_calls = 0;
            let mut a = |_g: u32| v3;
            let mut b = |_g: u32, _v: i32, _c: u32, _e: i32| res;
            let mut c = |_s: u32, _e: u32| -> (u32, u32) {
                zero_calls += 1;
                (0, 0)
            };
            let mut log2 = Vec::new();
            let (r2, g2, reg2) = model_485f20(0, &mut log2, &mut a, &mut b, &mut c);
            assert_eq!(r2, 2);
            assert_eq!(zero_calls, 0);
            assert_eq!(g2, [0; 4]);
            assert!(reg2.is_empty());
        }
    }

    // ------------------------------------------------------------------
    // sub_514B40
    // ------------------------------------------------------------------

    fn model_514b40(
        a4_nonnull: bool,
        word_9c: u16,
        time_diff: f64,
        strcmp_result: i32,
        log: &mut Vec<String>,
    ) -> i32 {
        if a4_nonnull && word_9c == 1 {
            log.push(format!("55e3f5 difftime / 2c comparison -> {time_diff}"));
            if time_diff == 0.0 {
                return 0;
            }
            if time_diff > 0.0 {
                return -1;
            }
        } else {
            log.push(format!("54a970 strcmp -> {strcmp_result}"));
            if strcmp_result == 0 {
                return 0;
            }
            if strcmp_result > 0 {
                return -1;
            }
        }
        1
    }

    #[test]
    fn r627ij_514b40_dated_sort_comparator() {
        let mut log = Vec::new();
        // a4 != 0 && *(u16*)(a4+0x9c) == 1: difftime branch.
        assert_eq!(model_514b40(true, 1, 0.0, 0, &mut log), 0);
        assert_eq!(model_514b40(true, 1, -0.0, 0, &mut log), 0);
        assert_eq!(model_514b40(true, 1, 0.25, 0, &mut log), -1);
        assert_eq!(model_514b40(true, 1, -0.25, 0, &mut log), 1);
        assert_eq!(model_514b40(true, 1, f64::NAN, 0, &mut log), 1);
        assert!(log[0].contains("difftime"));

        // a4 null / word != 1: strcmp(a3, a2+4) branch.
        let mut log2 = Vec::new();
        assert_eq!(model_514b40(false, 1, 0.0, 0, &mut log2), 0);
        assert_eq!(model_514b40(true, 0, 0.0, 7, &mut log2), -1);
        assert_eq!(model_514b40(true, 2, 0.0, -7, &mut log2), 1);
        assert!(log2.iter().all(|s| s.contains("strcmp")));
        // +0x9C is a 16-bit compare against 1; +0x2C is the difftime time_t.
        assert_eq!(0x9C, 156);
        assert_eq!(0x2C, 44);
    }

    // ------------------------------------------------------------------
    // sub_5159C0
    // ------------------------------------------------------------------

    fn model_5159c0(
        src: &str,
        alloc: &mut dyn FnMut(u32) -> u32,
        log: &mut Vec<String>,
    ) -> (i32, String, [u32; 3], Vec<u32>) {
        let copied = src.to_string();
        log.push(format!("strcpy 0x7c4b30 -> 0x853228 = {copied:?}"));
        let a = alloc(0x1B);
        let b = alloc(0x32E);
        let c = alloc(0x2FD);
        // cmp ecx(0x1f), 0xc ; jge -> eax = 0xc  (min(0x1f, 0xc) is always 0xc)
        let len = 0x1Fu32.min(0x0C);
        log.push(format!("4820f0 len={len}"));
        let reg = vec![
            1,
            0x0085_26D0,
            0x0085_26D4,
            2,
            0,
            0x0085_3228,
            len,
            3,
            0x0051_5B20,
            0xFFFF_FFFF,
        ];
        (0, copied, [a, b, c], reg)
    }

    #[test]
    fn r627ij_5159c0_persona_copy_and_register() {
        let mut sizes = Vec::new();
        let mut alloc = |sz: u32| -> u32 {
            sizes.push(sz);
            0x4000_0000 + sz
        };
        let mut log = Vec::new();
        let (r, copied, ptrs, reg) = model_5159c0("River", &mut alloc, &mut log);
        assert_eq!(r, 0);
        assert_eq!(copied, "River");
        assert_eq!(sizes, vec![0x1B, 0x32E, 0x2FD]);
        assert_eq!(ptrs, [0x4000_001B, 0x4000_032E, 0x4000_02FD]);
        assert_eq!(reg.len(), 10);
        assert_eq!(reg[0], 1);
        assert_eq!(reg[1], 0x8526D0);
        assert_eq!(reg[2], 0x8526D4);
        assert_eq!(reg[3], 2);
        assert_eq!(reg[4], 0);
        assert_eq!(reg[6], 12); // min(0x1F, 0xC) = 0xC, not 0x1F
        assert_eq!(reg[7], 3);
        assert_eq!(reg[8], 0x515B20);
        assert_eq!(reg[9], 0xFFFF_FFFF);
        assert_eq!(log.len(), 2);
    }

    // ------------------------------------------------------------------
    // sub_54E780
    // ------------------------------------------------------------------

    fn model_54e780(
        a1: u32,
        hwnd: u32,
        hwnd_global: u32,
        cs: u32,
        callback: u32,
        flag_461: bool,
        out_a6: &mut u32,
        log: &mut Vec<String>,
    ) -> i32 {
        if a1 != 0 && hwnd == hwnd_global && hwnd_global != 0 {
            if flag_461 {
                log.push(format!("58f7f0 SetForegroundWindow({hwnd:#x})"));
            }
            log.push(format!("58f4f0 EnterCriticalSection([0x5c3a24]={cs:#x})"));
            log.push("58f754 BeginPaint(*(a1+0x458), Paint)".to_string());
            log.push("58f794 EndPaint(*(a1+0x458), Paint)".to_string());
            log.push("58f5d0 LeaveCriticalSection".to_string());
            if callback != 0 && !flag_461 {
                log.push(format!("call [0x5c5974]={callback:#x}"));
            }
            *out_a6 = 1;
        }
        1
    }

    #[test]
    fn r627ij_54e780_paint_handler_branching() {
        // pairfinal: 0x9EDAA8=0x260594, 0x5C5974=0x55AF80; cs ptr differs per dump.
        let hwnd_global = 0x0026_0594u32;
        let cs = 0x00B4_0FE0u32; // pairfinal 0x5C3A24 value
        let cb = 0x0055_AF80u32;
        let mut log = Vec::new();
        let mut a6 = 0u32;
        let r = model_54e780(
            0x2000_0000,
            hwnd_global,
            hwnd_global,
            cs,
            cb,
            false,
            &mut a6,
            &mut log,
        );
        assert_eq!(r, 1);
        assert_eq!(a6, 1);
        assert_eq!(
            log,
            vec![
                "58f4f0 EnterCriticalSection([0x5c3a24]=0xb40fe0)",
                "58f754 BeginPaint(*(a1+0x458), Paint)",
                "58f794 EndPaint(*(a1+0x458), Paint)",
                "58f5d0 LeaveCriticalSection",
                "call [0x5c5974]=0x55af80",
            ]
        );

        // flag +0x461 != 0: SetForegroundWindow first, callback skipped, still BeginPaint.
        let mut log2 = Vec::new();
        let mut a6b = 0u32;
        let r2 = model_54e780(
            0x2000_0000,
            hwnd_global,
            hwnd_global,
            cs,
            cb,
            true,
            &mut a6b,
            &mut log2,
        );
        assert_eq!(r2, 1);
        assert_eq!(a6b, 1);
        assert_eq!(log2[0], "58f7f0 SetForegroundWindow(0x260594)");
        assert!(!log2.iter().any(|s| s.contains("call [0x5c5974]")));
        assert!(log2.iter().any(|s| s.contains("BeginPaint")));

        // Failed guards: a1==0, hwnd!=global, global==0 -> returns 1, *a6 untouched, no calls.
        for (a1, hwnd, g) in [
            (0u32, hwnd_global, hwnd_global),
            (1, 0x1234, hwnd_global),
            (1, 0, 0),
        ] {
            let mut l3 = Vec::new();
            let mut a6c = 0u32;
            let rr = model_54e780(a1, hwnd, g, cs, cb, false, &mut a6c, &mut l3);
            assert_eq!(rr, 1);
            assert_eq!(a6c, 0);
            assert!(l3.is_empty());
        }
    }

    // ------------------------------------------------------------------
    // sub_568F35
    // ------------------------------------------------------------------

    fn model_568f35(src: &[u8], misaligned: bool, a3: i32, lut: &[u16; 16]) -> (usize, Vec<u16>) {
        let rd = |p: usize| src.get(p).copied().unwrap_or(0);
        let mut out = Vec::new();
        let mut eax: u8 = 0;
        let mut ebx: u8 = 0;
        let mut p = 0usize;
        let mut v8 = a3 - 4;
        if !misaligned && v8 >= 0 {
            eax = rd(p);
            ebx = rd(p + 1);
            p += 2;
            loop {
                out.push(lut[(eax >> 4) as usize]);
                out.push(lut[(eax & 0xF) as usize]);
                out.push(lut[(ebx >> 4) as usize]);
                out.push(lut[(ebx & 0xF) as usize]);
                eax = rd(p);
                ebx = rd(p + 1);
                p += 2;
                v8 -= 4;
                if v8 < 0 {
                    break;
                }
            }
        }
        v8 += 2;
        while v8 >= 0 {
            out.push(lut[(eax >> 4) as usize]);
            out.push(lut[(eax & 0xF) as usize]);
            eax = rd(p);
            p += 1;
            v8 -= 2;
        }
        v8 += 1;
        if v8 >= 0 {
            out.push(lut[(eax & 0xF) as usize]);
        }
        (p, out)
    }

    #[test]
    fn r627ij_568f35_nibble_rgb565_table_expand() {
        assert_eq!(R627IJ_LUT_A1173C, [0u16; 16]);
        // Dumped LUT is all zero in 7/7 dumps -> any aligned input expands to zeros.
        let src = [0x12u8, 0x34, 0x56, 0x78, 0x9A, 0xBC, 0xDE, 0xF0];
        let (_, out) = model_568f35(&src, false, 8, &R627IJ_LUT_A1173C);
        assert_eq!(out, vec![0u16; 8]);

        // Synthetic LUT: high nibble/lownibble both index the same 16-word table.
        let mut lut = [0u16; 16];
        for (i, w) in lut.iter_mut().enumerate() {
            *w = 0x1000 + i as u16;
        }
        let (_, out) = model_568f35(&src, false, 4, &lut);
        assert_eq!(out, vec![0x1001, 0x1002, 0x1003, 0x1004]);
        // 6 words: dword loop (4) + 2-word pair loop.
        let (_, out6) = model_568f35(&src, false, 6, &lut);
        assert_eq!(out6, vec![0x1001, 0x1002, 0x1003, 0x1004, 0x1005, 0x1006]);
        // Misaligned a2 (bit 1 set): loop 1 is skipped, eax starts 0 -> lut[0] pair.
        let (_, outm) = model_568f35(&src, true, 4, &lut);
        assert_eq!(outm, vec![0x1000, 0x1000, 0x1001, 0x1002]);
        // a3=1 takes only the final 16-bit store (eax=0 in that path).
        let (_, out1) = model_568f35(&src, false, 1, &lut);
        assert_eq!(out1, vec![0x1000]);
    }

    // ------------------------------------------------------------------
    // sub_442130 / sub_4421E0
    // ------------------------------------------------------------------

    #[allow(clippy::too_many_arguments)]
    fn model_442130(
        g7c4b40: u32,
        f473180: &mut dyn FnMut(u32, u32) -> i32,
        f473090: &mut dyn FnMut(u32) -> i32,
        f4731f0: &mut dyn FnMut(u32, u32, u32) -> (),
        f492550: &mut dyn FnMut() -> u32,
        f47ee80: &mut dyn FnMut(u32, u32) -> u32,
        f4a6bc0: &mut dyn FnMut(u32),
        log: &mut Vec<String>,
    ) -> i32 {
        let v10 = f473180(g7c4b40, 0);
        let v11 = f473090(g7c4b40);
        log.push(format!("473180({g7c4b40:#x},0)={v10} 473090={v11}"));
        if v10 >= 0 && v11 > 0 {
            let seed = ((v10 + 1) as i64 % v11 as i64) as u32;
            f4731f0(g7c4b40, 0, seed);
            log.push(format!("4731f0(eax={g7c4b40:#x},edx=0,ebx={seed})"));
            let ctx = f492550();
            let obj = f47ee80(ctx, 0x0059_2B56);
            if obj != 0 {
                log.push(format!("byte[{obj:#x}+0x106]=1"));
            }
            let ctx2 = f492550();
            let obj2 = f47ee80(ctx2, 0x0059_2B69);
            f4a6bc0(obj2);
        }
        2
    }

    #[allow(clippy::too_many_arguments)]
    fn model_4421e0(
        g7c4b94: u32,
        f473180: &mut dyn FnMut(u32, u32) -> i32,
        f473090: &mut dyn FnMut(u32) -> i32,
        f4731f0: &mut dyn FnMut(u32, u32, u32) -> (),
        f492550: &mut dyn FnMut() -> u32,
        f47ee80: &mut dyn FnMut(u32, u32) -> u32,
        f4a6bc0: &mut dyn FnMut(u32),
        log: &mut Vec<String>,
    ) -> i32 {
        let v9 = f473180(g7c4b94, 1);
        let v10 = f473090(g7c4b94);
        log.push(format!("473180({g7c4b94:#x},1)={v9} 473090={v10}"));
        if v9 >= 0 && v10 > 0 {
            let seed = ((v9 + 1) as i64 % v10 as i64) as u32;
            f4731f0(g7c4b94, 1, seed);
            log.push(format!("4731f0(eax={g7c4b94:#x},edx=1,ebx={seed})"));
            let ctx = f492550();
            let obj = f47ee80(ctx, 0x0059_2B7D);
            log.push(format!("byte[{obj:#x}+0x106]=1 (no null check)"));
            let ctx2 = f492550();
            let obj2 = f47ee80(ctx2, 0x0059_2B90);
            f4a6bc0(obj2);
        }
        2
    }

    #[test]
    fn r627ij_442130_car_select_p1() {
        // dump 0x7C4B40=0xA (7/7); strings "CAR_SELECT_OBJ3DP1"/"CAR_COLOR_SELECT_P1".
        assert_eq!(0x0059_2B56u32, 0x0059_2B56);
        let mut q180 = |g: u32, idx: u32| {
            assert_eq!((g, idx), (0xA, 0));
            20
        };
        let mut q090 = |g: u32| {
            assert_eq!(g, 0xA);
            7
        };
        let mut init = |g: u32, idx: u32, seed: u32| {
            assert_eq!((g, idx), (0xA, 0));
            assert_eq!(seed, 21 % 7);
        };
        let mut ctx = || 0x0068_C870u32;
        let mut lookups = 0;
        let mut f47 = |c: u32, name: u32| -> u32 {
            assert_eq!(c, 0x0068_C870);
            lookups += 1;
            match lookups {
                1 => {
                    assert_eq!(name, 0x0059_2B56);
                    0x900
                }
                2 => {
                    assert_eq!(name, 0x0059_2B69);
                    0xA00
                }
                _ => panic!("extra lookup"),
            }
        };
        let mut done = Vec::new();
        let mut f4a = |o: u32| done.push(o);
        let mut log = Vec::new();
        let r = model_442130(
            0xA, &mut q180, &mut q090, &mut init, &mut ctx, &mut f47, &mut f4a, &mut log,
        );
        assert_eq!(r, 2);
        assert_eq!(done, vec![0xA00]);
        assert_eq!(log[0], "473180(0xa,0)=20 473090=7");
        assert_eq!(log[1], "4731f0(eax=0xa,edx=0,ebx=0)");
        assert_eq!(log[2], "byte[0x900+0x106]=1");

        // Guard fails when v10 < 0 or v11 <= 0: only the two queries happen.
        for (a, b) in [(-1i32, 5i32), (3, 0), (3, -2)] {
            let mut f = |_g: u32, _i: u32| a;
            let mut g = |_g: u32| b;
            let mut never = |_: u32, _: u32, _: u32| panic!("no init when guarded off");
            let mut c = || -> u32 { panic!("no ctx") };
            let mut l = |_: u32, _: u32| -> u32 { panic!("no lookup") };
            let mut m = |_: u32| panic!("no 4a6bc0");
            let mut lg = Vec::new();
            assert_eq!(
                model_442130(0xA, &mut f, &mut g, &mut never, &mut c, &mut l, &mut m, &mut lg),
                2
            );
            assert_eq!(lg.len(), 1);
        }
    }

    #[test]
    fn r627ij_4421e0_car_select_p2() {
        // dump 0x7C4B94=0 x7; strings "CAR_SELECT_OBJ3DP2"/"CAR_COLOR_SELECT_P2".
        let mut q180 = |g: u32, idx: u32| {
            assert_eq!((g, idx), (0, 1));
            14
        };
        let mut q090 = |g: u32| {
            assert_eq!(g, 0);
            5
        };
        let mut init = |g: u32, idx: u32, seed: u32| {
            assert_eq!((g, idx), (0, 1));
            assert_eq!(seed, 15 % 5);
        };
        let mut ctx = || 0x0068_C8D0u32; // dialog dump 0x72939C value
        let mut names = Vec::new();
        let mut f47 = |_c: u32, name: u32| -> u32 {
            names.push(name);
            if names.len() == 1 {
                0xB00
            } else {
                0xB80
            }
        };
        let mut done = Vec::new();
        let mut f4a = |o: u32| done.push(o);
        let mut log = Vec::new();
        let r = model_4421e0(
            0, &mut q180, &mut q090, &mut init, &mut ctx, &mut f47, &mut f4a, &mut log,
        );
        assert_eq!(r, 2);
        assert_eq!(names, vec![0x0059_2B7D, 0x0059_2B90]);
        assert_eq!(done, vec![0xB80]);
        assert_eq!(log[1], "4731f0(eax=0x0,edx=1,ebx=0)");
        assert_eq!(log[2], "byte[0xb00+0x106]=1 (no null check)");
    }

    // ------------------------------------------------------------------
    // sub_4A6A50
    // ------------------------------------------------------------------

    #[derive(Debug, PartialEq, Eq)]
    struct Out4a6a50 {
        d741470: u32,
        d741478: u32,
        d741464: u32,
        d741474: u32,
        d74147c: u32,
        w74145a: u16,
        d74146c: u32,
        w741458: u16,
    }

    fn model_4a6a50(
        f534620: &mut dyn FnMut(&str) -> u16,
        f4922c0: &mut dyn FnMut(&str) -> u32,
        f4a6950: &mut dyn FnMut() -> u16,
        f4a62c0: &mut dyn FnMut(),
        log: &mut Vec<String>,
    ) -> (i32, Out4a6a50) {
        let g7c4ce4 = 0u32; // dump 0x7C4CE4 = 0 in 7/7
        log.push("741470=0; 741478=0; 741464=0".to_string());
        log.push(format!("741474={g7c4ce4}; 74147c=1"));
        let w74145a = f534620("flag");
        log.push(format!("74145a=534620(\"flag\")={w74145a:#x}"));
        let track = R627IJ_FEART_TRACK;
        let name = R627IJ_TRACK_NAMES[g7c4ce4 as usize];
        let path = format!("{track}{name}.qfs");
        log.push(format!(
            "4fc9d0(0xd)={track:?}; off_5b89b4[0]={name:?}; path={path:?}"
        ));
        let d74146c = f4922c0(&path);
        log.push(format!("74146c=4922c0({path:?})={d74146c:#x}"));
        let w741458 = f4a6950();
        log.push(format!("741458=4a6950()={w741458:#x}"));
        f4a62c0();
        log.push("4a62c0()".to_string());
        (
            0,
            Out4a6a50 {
                d741470: 0,
                d741478: 0,
                d741464: 0,
                d741474: g7c4ce4,
                d74147c: 1,
                w74145a,
                d74146c,
                w741458,
            },
        )
    }

    #[test]
    fn r627ij_4a6a50_showcase_track_package() {
        assert_eq!(R627IJ_TRACK_NAMES, ["home", "redr", "atla", "rock"]);
        let mut q620 = |s: &str| {
            assert_eq!(s, "flag");
            0x1234
        };
        let mut q2c0 = |s: &str| {
            assert_eq!(s, "Data\\FeArt\\Track\\home.qfs");
            assert_eq!(s, format!("{}{}.qfs", R627IJ_FEART_TRACK, "home"));
            0x7777
        };
        let mut q6950 = || 0x55u16;
        let mut q62c0 = || {};
        let mut log = Vec::new();
        let (r, o) = model_4a6a50(&mut q620, &mut q2c0, &mut q6950, &mut q62c0, &mut log);
        assert_eq!(r, 0);
        assert_eq!(
            o,
            Out4a6a50 {
                d741470: 0,
                d741478: 0,
                d741464: 0,
                d741474: 0,
                d74147c: 1,
                w74145a: 0x1234,
                d74146c: 0x7777,
                w741458: 0x55,
            }
        );
        assert_eq!(log.len(), 7);
        assert!(log[2].contains("\"flag\""));
    }

    // ------------------------------------------------------------------
    // sub_57B71B
    // ------------------------------------------------------------------

    fn model_57b71b(
        st: &mut [u32; 4],
        a2: u32,
        table: &[u32],
        dest: &mut Vec<u32>,
        a4_slot: &mut u32,
        a3_base: u32,
        log: &mut Vec<String>,
    ) {
        if st[1] == 0x10000 {
            *a4_slot = a3_base;
            log.push(format!("st[1]=0x10000 -> *a4=a3={a3_base:#x}"));
            return;
        }
        let v4 = st[1];
        let mut v5 = st[0].wrapping_shl(16);
        let start = *a4_slot as usize;
        let mut idx = start;
        let end = start + a2 as usize;
        let v10 = v4 >> 16;
        let v11 = v4.wrapping_shl(16);
        if st[3] == 1 {
            let mut hi = 0u32;
            let mut lo = v5;
            loop {
                dest[idx] = st[2];
                idx += 1;
                let (nl, c) = lo.overflowing_add(v11);
                lo = nl;
                hi = hi.wrapping_add(v10).wrapping_add(c as u32);
                if hi != 0 {
                    break;
                }
            }
            v5 = lo;
            log.push(format!("prefill wrote {} x st[2]", idx - start));
        }
        let mut phase = 0u32;
        loop {
            dest[idx] = table[phase as usize];
            let (nl, c) = v5.overflowing_add(v11);
            v5 = nl;
            phase = phase.wrapping_add(v10).wrapping_add(c as u32);
            idx += 1;
            if idx >= end {
                break;
            }
        }
        st[0] = v5 >> 16;
        if (v10 as i32) < (st[1] as i32) {
            st[3] = 0;
        } else {
            st[3] = 1;
            st[2] = dest[idx - 1];
        }
    }

    #[test]
    fn r627ij_57b71b_fixed_point_table_interpolator() {
        let table = [10u32, 11, 12, 13, 14, 15, 16, 17];

        // st[1] == 0x10000: store a3 into *a4 and return without touching the table.
        let mut st = [0u32, 0x10000, 0xAB, 0];
        let mut dest = vec![0u32; 8];
        let mut slot = 0u32;
        let mut log = Vec::new();
        model_57b71b(
            &mut st,
            3,
            &table,
            &mut dest,
            &mut slot,
            0x1000_0000,
            &mut log,
        );
        assert_eq!(slot, 0x1000_0000);
        assert_eq!(dest, vec![0u32; 8]);
        assert_eq!(st, [0, 0x10000, 0xAB, 0]);

        // st[1]==0x10000 is the magic early exit (also step 1.0).  Step 2.0 skips a word.
        let mut st = [0u32, 0x0002_0000, 0xAB, 0];
        let mut dest = vec![0u32; 8];
        let mut slot = 0u32;
        model_57b71b(&mut st, 4, &table, &mut dest, &mut slot, 0, &mut log);
        assert_eq!(&dest[..4], &[10, 12, 14, 16]);
        assert_eq!(st, [0, 0x0002_0000, 0xAB, 0]);

        // Fractional step 0.5 with phase 0x8000: alternating table words.
        let mut st = [0x8000, 0x0000_8000, 0xBB, 0];
        let mut dest = vec![0u32; 8];
        let mut slot = 0u32;
        model_57b71b(&mut st, 6, &table, &mut dest, &mut slot, 0, &mut log);
        assert_eq!(&dest[..6], &[10, 11, 11, 12, 12, 13]);
        assert_eq!(st[0], 0x8000);
        assert_eq!(st[2], 0xBB);
        assert_eq!(st[3], 0);

        // st[3]==1 prefill: writes st[2] until the 32-bit accumulator carries
        // (step 0.25 -> 4 writes to dest[0..4]).  The main loop is a do-while
        // bounded by the original end pointer dest+3, so it still writes once
        // at dest[4] (table[0]) before exiting.
        let mut st = [0u32, 0x0000_4000, 0xCC, 1];
        let mut dest = vec![0u32; 8];
        let mut slot = 0u32;
        model_57b71b(&mut st, 3, &table, &mut dest, &mut slot, 0, &mut log);
        assert_eq!(&dest[..5], &[0xCC, 0xCC, 0xCC, 0xCC, 10]);
        assert_eq!(st[0], 0x4000); // carry left lo at 0, main loop added 0x40000000
        assert_eq!(st[2], 0xCC); // 4 < 0x4000, so st[2] is not refreshed
        assert_eq!(st[3], 0);

        // Step 0 -> v10==st[1]==0 -> st[3]=1 and st[2]=last written (table[0]).
        let mut st = [0u32, 0, 0xCC, 0];
        let mut dest = vec![0u32; 8];
        let mut slot = 0u32;
        model_57b71b(&mut st, 2, &table, &mut dest, &mut slot, 0, &mut log);
        assert_eq!(&dest[..2], &[10, 10]);
        assert_eq!(st, [0, 0, 10, 1]);
    }

    // ------------------------------------------------------------------
    // sub_485640 / sub_4858B0
    // ------------------------------------------------------------------

    #[allow(clippy::too_many_arguments)]
    fn model_485640(
        a1: &str,
        log: &mut Vec<String>,
        f547de0: &mut dyn FnMut(&str) -> i32,
        f548540: &mut dyn FnMut(&str, u32) -> u32,
        f545940: &mut dyn FnMut(u32) -> u32,
        f551720: &mut dyn FnMut(&str) -> u32,
        f545b30: &mut dyn FnMut(u32),
    ) -> i32 {
        let base = R627IJ_SAVEDATA;
        let ghost = format!("{base}ghost.gst");
        let save = format!("{base}Saves\\{a1}.gst");
        log.push(format!("paths {ghost:?} / {save:?} (aGst=\"gst\")"));
        let r = f547de0(&ghost);
        if r != 0 {
            let h = f548540(&ghost, 0x10);
            if h != 0 {
                let _ = f545940(h);
                let _ = f551720(&save);
                f545b30(h);
                return 1;
            }
            return 0;
        }
        r
    }

    #[allow(clippy::too_many_arguments)]
    fn model_4858b0(
        a1: &str,
        log: &mut Vec<String>,
        f547de0: &mut dyn FnMut(&str) -> i32,
        f548540: &mut dyn FnMut(&str, u32) -> u32,
        f545940: &mut dyn FnMut(u32) -> u32,
        f551720: &mut dyn FnMut(&str) -> u32,
        f545b30: &mut dyn FnMut(u32),
        f485970: &mut dyn FnMut(&str),
    ) -> i32 {
        let base = R627IJ_SAVEDATA;
        let replay = format!("{base}replay.rp4");
        let save = format!("{base}Saves\\{a1}.rp4");
        log.push(format!("paths {replay:?} / {save:?} (aRp4=\"rp4\")"));
        let r = f547de0(&replay);
        if r != 0 {
            let h = f548540(&replay, 0x10);
            if h != 0 {
                let _ = f545940(h);
                let _ = f551720(&save);
                f545b30(h);
                f485970(a1);
                return 1;
            }
            return 0;
        }
        r
    }

    #[test]
    fn r627ij_485640_4858b0_ghost_and_replay_openers() {
        // Ghost opener: 547DE0 + 548540 see "SaveData\\ghost.gst" (disasm proves
        // the [ebp-0x10c] buffer, not the "Saves\\" path, is passed to both).
        let seen = RefCell::new(Vec::new());
        let mut q7de0 = |p: &str| {
            seen.borrow_mut().push(format!("547de0 {p}"));
            1
        };
        let mut q8540 = |p: &str, edx: u32| {
            seen.borrow_mut().push(format!("548540 {p} edx={edx}"));
            0x55u32
        };
        let mut q5940 = |h: u32| {
            seen.borrow_mut().push(format!("545940 {h:#x}"));
            0x100u32
        };
        let mut q1720 = |p: &str| {
            seen.borrow_mut().push(format!("551720 {p}"));
            0x66u32
        };
        let mut q5b30 = |h: u32| seen.borrow_mut().push(format!("545b30 {h:#x}"));
        let mut log = Vec::new();
        let r = model_485640(
            "Player", &mut log, &mut q7de0, &mut q8540, &mut q5940, &mut q1720, &mut q5b30,
        );
        assert_eq!(r, 1);
        assert_eq!(
            *seen.borrow(),
            vec![
                "547de0 SaveData\\ghost.gst",
                "548540 SaveData\\ghost.gst edx=16",
                "545940 0x55",
                "551720 SaveData\\Saves\\Player.gst",
                "545b30 0x55",
            ]
        );
        assert!(log[0].contains("SaveData\\\\ghost.gst") || log[0].contains("SaveData\\ghost.gst"));
        assert!(log[0].contains("Saves\\\\Player.gst") || log[0].contains("Saves\\Player.gst"));

        // 547DE0==0 returns it without opening. 548540==0 returns 0 without release.
        let mut z7de0 = |_: &str| 0;
        let mut z8540 = |_: &str, _: u32| -> u32 { panic!("must not open") };
        let mut z5940 = |_: u32| -> u32 { panic!("must not read size") };
        let mut z1720 = |_: &str| -> u32 { panic!("must not consume saves path") };
        let mut z5b30 = |_: u32| panic!("must not release");
        let mut l2 = Vec::new();
        assert_eq!(
            model_485640("P", &mut l2, &mut z7de0, &mut z8540, &mut z5940, &mut z1720, &mut z5b30),
            0
        );
        let mut o7de0 = |_: &str| 1;
        let mut o8540 = |_: &str, _: u32| 0u32;
        let mut o5940 = |_: u32| -> u32 { panic!("no size read when 548540==0") };
        let mut o1720 = |_: &str| -> u32 { panic!("no 551720 when 548540==0") };
        let mut o5b30 = |_: u32| panic!("no release when 548540==0");
        let mut l3 = Vec::new();
        assert_eq!(
            model_485640("P", &mut l3, &mut o7de0, &mut o8540, &mut o5940, &mut o1720, &mut o5b30),
            0
        );

        // Replay opener: same flow on "SaveData\\replay.rp4" plus 485970(a1).
        let seen4 = RefCell::new(Vec::new());
        let mut r7de0 = |p: &str| {
            seen4.borrow_mut().push(format!("547de0 {p}"));
            1
        };
        let mut r8540 = |p: &str, edx: u32| {
            seen4.borrow_mut().push(format!("548540 {p} edx={edx}"));
            0x77u32
        };
        let mut r5940 = |h: u32| {
            seen4.borrow_mut().push(format!("545940 {h:#x}"));
            0u32
        };
        let mut r1720 = |p: &str| {
            seen4.borrow_mut().push(format!("551720 {p}"));
            0u32
        };
        let mut r5b30 = |h: u32| seen4.borrow_mut().push(format!("545b30 {h:#x}"));
        let mut r5970 = |p: &str| seen4.borrow_mut().push(format!("485970 {p}"));
        let mut l4 = Vec::new();
        let r4 = model_4858b0(
            "Player", &mut l4, &mut r7de0, &mut r8540, &mut r5940, &mut r1720, &mut r5b30,
            &mut r5970,
        );
        assert_eq!(r4, 1);
        assert_eq!(
            *seen4.borrow(),
            vec![
                "547de0 SaveData\\replay.rp4",
                "548540 SaveData\\replay.rp4 edx=16",
                "545940 0x77",
                "551720 SaveData\\Saves\\Player.rp4",
                "545b30 0x77",
                "485970 Player",
            ]
        );
    }

    // ------------------------------------------------------------------
    // sub_4DF910
    // ------------------------------------------------------------------

    fn model_4df910(
        a1: &str,
        log: &mut Vec<String>,
        f548540: &mut dyn FnMut(&str, u32) -> u32,
        f5334f0: &mut dyn FnMut(u32, &str, u32, u32, u32) -> i32,
        f545b30: &mut dyn FnMut(u32) -> i32,
    ) -> i32 {
        let path = format!("{}{}", R627IJ_FEART, a1);
        let handle = f548540(&path, 0x10);
        log.push(format!("548540({path:?},0x10)={handle:#x}"));
        for i in 0..4u32 {
            let s = format!("{i:04}");
            let slot = 0x0081_ACC0 + 12 * i;
            let r = f5334f0(handle, &s, slot, 0x100, 3);
            log.push(format!(
                "5334f0(h={handle:#x},\"{s}\",slot={slot:#x},0x100,3)={r}"
            ));
        }
        let rr = f545b30(handle);
        log.push(format!("545b30({handle:#x})={rr}"));
        rr
    }

    #[test]
    fn r627ij_4df910_four_slot_record_loader() {
        // dump 0x81ACC0..0x81ACF0 = 48 zero bytes in 7/7 dumps (12 bytes / slot).
        let mut calls = Vec::new();
        let mut f8540 = |p: &str, edx: u32| {
            assert_eq!(p, "Data\\FeArt\\showcase.bin");
            assert_eq!(edx, 0x10);
            0x120u32
        };
        let mut f34f0 = |h: u32, s: &str, slot: u32, ebx: u32, a5: u32| -> i32 {
            assert_eq!((h, ebx, a5), (0x120, 0x100, 3));
            calls.push((s.to_string(), slot));
            7
        };
        let mut f5b30 = |h: u32| {
            assert_eq!(h, 0x120);
            1
        };
        let mut log = Vec::new();
        let r = model_4df910("showcase.bin", &mut log, &mut f8540, &mut f34f0, &mut f5b30);
        assert_eq!(r, 1);
        assert_eq!(
            calls,
            vec![
                ("0000".to_string(), 0x0081_ACC0),
                ("0001".to_string(), 0x0081_ACCC),
                ("0002".to_string(), 0x0081_ACD8),
                ("0003".to_string(), 0x0081_ACE4),
            ]
        );
        assert_eq!(0x0081_ACE4 + 12, 0x0081_ACF0);
        assert_eq!(log.len(), 6);
    }

    // ------------------------------------------------------------------
    // sub_505610
    // ------------------------------------------------------------------

    #[derive(Debug, PartialEq, Eq)]
    struct Out505610 {
        word_5be930: u16,
        negatives: [u32; 3],
        visited: Vec<u32>,
        final_2c: u32,
        call_505530: (u32, u32),
    }

    fn model_505610(
        a1: u32,
        a1_2c: u32,
        covered: &[u32],
        g8288c8: u32,
        f4aa4c0: &mut dyn FnMut(i32) -> i32,
        log: &mut Vec<String>,
    ) -> Out505610 {
        let v4 = a1_2c;
        let base = f4aa4c0(130);
        let word = (base - 181) as u16;
        let mut visited = Vec::new();
        for &c in covered {
            if c == 0 {
                break;
            }
            if v4 != c {
                visited.push(c);
                log.push(format!("4ebb60(a1) with [a1+0x2c]={c:#x}"));
            }
        }
        log.push(format!("505530(eax={a1:#x},edx={g8288c8})"));
        Out505610 {
            word_5be930: word,
            negatives: [0xFFFF_FFFF; 3],
            visited,
            final_2c: v4,
            call_505530: (a1, g8288c8),
        }
    }

    #[test]
    fn r627ij_505610_selector_cycle() {
        assert_eq!(R627IJ_5BEB50, [0x5BE958, 0x5BE9C8, 0x5BEA70, 0x5BEAE0, 0]);
        let mut q4a = |x: i32| {
            assert_eq!(x, 130);
            6
        };
        let mut log = Vec::new();
        // a1+0x2c == entry #1: the other three entries are visited and restored.
        let o = model_505610(
            0x0040_0000,
            0x005B_E9C8,
            &R627IJ_5BEB50,
            0,
            &mut q4a,
            &mut log,
        );
        assert_eq!(o.word_5be930, 0xFF51);
        assert_eq!(o.word_5be930, R627IJ_5BE930_WORD);
        assert_eq!(((6i32 - 181) & 0xFFFF) as u16, R627IJ_5BE930_WORD);
        assert_eq!(o.negatives, [0xFFFF_FFFF; 3]);
        assert_eq!(o.visited, vec![0x5BE958, 0x5BEA70, 0x5BEAE0]);
        assert_eq!(o.final_2c, 0x005B_E9C8);
        assert_eq!(o.call_505530, (0x0040_0000, 0));
        assert_eq!(log.len(), 4);

        // Current value not in the table -> all four entries visited.
        let mut q4b = |_: i32| 181; // word == 0
        let mut log2 = Vec::new();
        let o2 = model_505610(1, 0xDEAD_BEEF, &R627IJ_5BEB50, 2, &mut q4b, &mut log2);
        assert_eq!(o2.word_5be930, 0);
        assert_eq!(o2.visited, vec![0x5BE958, 0x5BE9C8, 0x5BEA70, 0x5BEAE0]);
        assert_eq!(o2.final_2c, 0xDEAD_BEEF);
        assert_eq!(o2.call_505530, (1, 2));
    }

    // ------------------------------------------------------------------
    // sub_57B0F0
    // ------------------------------------------------------------------

    fn mmx_doubled_shifted(x: i16) -> u8 {
        let doubled = (x as i32 * 2).clamp(i16::MIN as i32, i16::MAX as i32) as i16;
        ((doubled as u16) >> 8) as u8
    }

    fn mmx_u8(x: i16) -> u8 {
        mmx_doubled_shifted(x) ^ 0x80
    }

    fn model_57b0f0(a1_dwords: usize, src: &[i16], dst: &mut [u8], mask: u64) -> usize {
        let mb = mask.to_le_bytes();
        let mut v3: isize = 2 * a1_dwords as isize;
        loop {
            let end = v3 as usize;
            for j in end - 32..end {
                dst[j] = mmx_doubled_shifted(src[j]) ^ mb[j % 8];
            }
            v3 -= 32;
            if v3 <= 0 {
                break;
            }
        }
        2 * a1_dwords
    }

    #[test]
    fn r627ij_57b0f0_mmx_double_saturate_shift_xor80() {
        assert_eq!(R627IJ_5C7AF0_MASK.to_le_bytes(), [0x80u8; 8]);
        assert_eq!(mmx_u8(0), 0x80);
        assert_eq!(mmx_u8(1), 0x80);
        assert_eq!(mmx_u8(127), 0x80);
        assert_eq!(mmx_u8(128), 0x81);
        assert_eq!(mmx_u8(255), 0x81);
        assert_eq!(mmx_u8(256), 0x82);
        assert_eq!(mmx_u8(-1), 0x7F);
        assert_eq!(mmx_u8(-128), 0x7F);
        assert_eq!(mmx_u8(-32768), 0x00);
        assert_eq!(mmx_u8(32767), 0xFF);

        // a1=16 -> 32 words in one block; a1=32 -> 64 words in two blocks.
        let mut src = [0i16; 64];
        for (i, s) in src.iter_mut().enumerate() {
            *s = (i as i16 - 16) * 37;
        }
        let mut dst = vec![0u8; 64];
        let n = model_57b0f0(16, &src[..32], &mut dst[..32], R627IJ_5C7AF0_MASK);
        assert_eq!(n, 32);
        for j in 0..32 {
            assert_eq!(dst[j], mmx_u8(src[j]));
        }
        // The weird `^ mask` double xor in the model cancels: explicit check.
        assert_eq!(dst[16], mmx_u8(src[16]));

        let n2 = model_57b0f0(32, &src, &mut dst, R627IJ_5C7AF0_MASK);
        assert_eq!(n2, 64);
        for j in 0..64 {
            assert_eq!(dst[j], mmx_u8(src[j]));
        }
    }

    // ------------------------------------------------------------------
    // sub_48E3E0
    // ------------------------------------------------------------------

    fn model_48e3e0(
        a1: u32,
        log: &mut Vec<String>,
        f47ee80: &mut dyn FnMut(u32, u32) -> u32,
        f530080: &mut dyn FnMut(u32) -> u32,
        f526160: &mut dyn FnMut(u32, u32),
    ) -> (i32, [u32; 4]) {
        let zeros = [0u32; 4]; // 728CE0,728CD8,728CDC,728CD4
        log.push("728ce0=728cd8=728cdc=728cd4=0".to_string());
        let o1 = f47ee80(a1, 0x0059_6EA1);
        if o1 != 0 {
            let h = f530080(0x144);
            log.push(format!("[ {o1:#x}+0x5c ]={h:#x} (530080(0x144))"));
        }
        f526160(0, 0);
        let o2 = f47ee80(a1, 0x0059_6EA5);
        if o2 != 0 {
            log.push(format!("[{o2:#x}+0x84]=0x48e350"));
        }
        let o3 = f47ee80(a1, 0x0059_6EA9);
        if o3 != 0 {
            log.push(format!("[{o3:#x}+0x58]=0x48e300"));
        }
        (0, zeros)
    }

    #[test]
    fn r627ij_48e3e0_b00_track_list_wiring() {
        let mut names = Vec::new();
        let mut handles = [0x100u32, 0x200, 0x300];
        let mut i = 0;
        let mut f47 = |a1: u32, name: u32| -> u32 {
            assert_eq!(a1, 0x40);
            names.push(name);
            let h = handles[i];
            i += 1;
            h
        };
        let mut f530 = |sz: u32| {
            assert_eq!(sz, 0x144);
            0x900u32
        };
        let mut f6160 = |eax: u32, edx: u32| assert_eq!((eax, edx), (0, 0));
        let mut log = Vec::new();
        let (r, z) = model_48e3e0(0x40, &mut log, &mut f47, &mut f530, &mut f6160);
        assert_eq!(r, 0);
        assert_eq!(z, [0u32; 4]);
        assert_eq!(names, vec![0x0059_6EA1, 0x0059_6EA5, 0x0059_6EA9]);
        assert_eq!(
            log,
            vec![
                "728ce0=728cd8=728cdc=728cd4=0",
                "[ 0x100+0x5c ]=0x900 (530080(0x144))",
                "[0x200+0x84]=0x48e350",
                "[0x300+0x58]=0x48e300",
            ]
        );

        // All three lookups returning null -> no field writes at all.
        let mut f0 = |_: u32, _: u32| 0u32;
        let mut p0 = |_: u32| -> u32 { panic!("no alloc when B00 missing") };
        let mut c0 = |_: u32, _: u32| {};
        let mut l2 = Vec::new();
        assert_eq!(model_48e3e0(0x40, &mut l2, &mut f0, &mut p0, &mut c0).0, 0);
        assert_eq!(l2.len(), 1);
    }

    // ------------------------------------------------------------------
    // sub_514280
    // ------------------------------------------------------------------

    #[allow(clippy::type_complexity)]
    fn model_514280(
        g480190: u8,
        existing: &str,
        f530080: &mut dyn FnMut(u32) -> u32,
        log: &mut Vec<String>,
    ) -> (i32, String, [u32; 3], Vec<u32>, bool) {
        let mut buf = existing.to_string();
        if g480190 == 0 {
            if buf.is_empty() {
                buf = "River".to_string();
                log.push("strlen==0 -> copy \"River\" (0x7c4b30) to 0x85292c".to_string());
            } else {
                log.push("strlen!=0 -> keep buffer".to_string());
            }
            let a = f530080(0x32E);
            let b = f530080(0x2FD);
            log.push(format!("852640=0x5beee0; 852644={a:#x}; 852648={b:#x}"));
            let reg = vec![
                1,
                0x0085_2640,
                0x0085_2644,
                2,
                0,
                0x0085_292C,
                0xA,
                3,
                0x0051_4760,
                0xFFFF_FFFF,
            ];
            log.push("4820f0(len=0xa)".to_string());
            return (0, buf, [0x005B_EEE0, a, b], reg, true);
        }
        (0, buf, [0; 3], Vec::new(), false)
    }

    #[test]
    fn r627ij_514280_persona_prompt_registration() {
        let mut sizes = Vec::new();
        let mut alloc = |sz: u32| {
            sizes.push(sz);
            0x6000_0000 + sz
        };
        let mut log = Vec::new();
        let (r, buf, d, reg, regd) = model_514280(0, "", &mut alloc, &mut log);
        assert_eq!(r, 0);
        assert_eq!(buf, "River");
        assert_eq!(sizes, vec![0x32E, 0x2FD]);
        assert_eq!(d, [0x005B_EEE0, 0x6000_032E, 0x6000_02FD]);
        assert!(regd);
        assert_eq!(reg.len(), 10);
        assert_eq!(reg[6], 0xA);
        assert_eq!(reg[7], 3);
        assert_eq!(reg[8], 0x514760);
        assert_eq!(reg[9], 0xFFFF_FFFF);

        let mut sizes2 = Vec::new();
        let mut alloc2 = |sz: u32| {
            sizes2.push(sz);
            1
        };
        let mut log2 = Vec::new();
        let (_, buf2, _, _, _) = model_514280(0, "Bob", &mut alloc2, &mut log2);
        assert_eq!(buf2, "Bob"); // existing non-empty persona name is kept

        let mut never = |_: u32| -> u32 { panic!("g480190!=0 must not allocate") };
        let mut log3 = Vec::new();
        let (_, b3, d3, reg3, regd3) = model_514280(1, "", &mut never, &mut log3);
        assert_eq!(b3, "");
        assert_eq!(d3, [0; 3]);
        assert!(reg3.is_empty());
        assert!(!regd3);
    }

    // ------------------------------------------------------------------
    // sub_46E210
    // ------------------------------------------------------------------

    fn model_46e210(
        v: i32,
        a2: i32,
        table: &[u32; 16],
        flags: &[u8; 16],
        dispatch: &mut dyn FnMut(u32, i32, [i32; 5]) -> i32,
        log: &mut Vec<String>,
    ) -> i32 {
        if v == 16 || v == 19 {
            let mut last = v;
            for i in 0..16 {
                last = model_46e210(i, a2, table, flags, dispatch, log);
            }
            return last;
        }
        if !(0..16).contains(&v) {
            return v;
        }
        if table[v as usize] == 0 {
            return v;
        }
        if flags[v as usize] & 8 != 0 {
            let args = [20, 16, 0, 0, if a2 != 0 { 1 } else { 0 }];
            log.push(format!(
                "vtbl obj={:#x} call(eax=9,args={args:?})",
                table[v as usize]
            ));
            return dispatch(table[v as usize], 9, args);
        }
        17 * v
    }

    #[test]
    fn r627ij_46e210_recursive_dispatch_table() {
        // Dumped state: only 0x689448[0] != 0; flags 0x68952C+136*i & 8 == 0.
        let mut table = [0u32; 16];
        table[0] = 0x0DB9_7664; // pairfinal 0x689448[0] (differs per dump)
        let flags = R627IJ_68952C_BIT8;
        assert_eq!(flags, [0u8; 16]);
        let mut never = |_: u32, _: i32, _: [i32; 5]| -> i32 {
            panic!("flags are 0 in dump state -> no vtable call")
        };
        let mut log = Vec::new();
        // 16/19 recurse over i in 0..16; leaf 0 gives 17*0=0, leaves 1..15 give i,
        // so the last recursive call (i=15) leaves 15 in eax.
        assert_eq!(
            model_46e210(16, 0, &table, &flags, &mut never, &mut log),
            15
        );
        assert_eq!(
            model_46e210(19, 1, &table, &flags, &mut never, &mut log),
            15
        );
        assert_eq!(model_46e210(0, 0, &table, &flags, &mut never, &mut log), 0);
        for i in 1..16 {
            assert_eq!(model_46e210(i, 0, &table, &flags, &mut never, &mut log), i);
        }
        assert_eq!(
            model_46e210(17, 0, &table, &flags, &mut never, &mut log),
            17
        );
        assert_eq!(
            model_46e210(-1, 0, &table, &flags, &mut never, &mut log),
            -1
        );
        for i in 1..16 {
            assert!(!R627IJ_689448_NONZERO[i]);
        }
        assert!(R627IJ_689448_NONZERO[0]);
        assert!(log.is_empty());

        // Synthetic flags bit 8 -> vtable call with struct {20,16,0,0,a2!=0}.
        let mut t2 = [0u32; 16];
        t2[3] = 0xABC;
        t2[5] = 0xDEF;
        let mut fl2 = [0u8; 16];
        fl2[3] = 8;
        fl2[5] = 0x11; // bit 8 not set
        let calls = RefCell::new(Vec::new());
        let mut d = |obj: u32, tag: i32, args: [i32; 5]| -> i32 {
            calls.borrow_mut().push((obj, tag, args));
            42
        };
        let mut l2 = Vec::new();
        assert_eq!(model_46e210(3, 0, &t2, &fl2, &mut d, &mut l2), 42);
        assert_eq!(model_46e210(3, 7, &t2, &fl2, &mut d, &mut l2), 42);
        assert_eq!(model_46e210(5, 0, &t2, &fl2, &mut d, &mut l2), 85);
        assert_eq!(
            *calls.borrow(),
            vec![(0xABC, 9, [20, 16, 0, 0, 0]), (0xABC, 9, [20, 16, 0, 0, 1])]
        );
        let mut l3 = Vec::new();
        assert_eq!(model_46e210(16, 0, &t2, &fl2, &mut d, &mut l3), 15);
        assert_eq!(calls.borrow().len(), 3); // one extra dispatch during the recursive sweep
    }

    // ------------------------------------------------------------------
    // sub_450910
    // ------------------------------------------------------------------

    fn model_450910(
        a1: i16,
        a2: i16,
        conv: &mut dyn FnMut(i32) -> u32,
        f473450: &mut dyn FnMut(u32) -> i32,
        f473030: &mut dyn FnMut(i32) -> i32,
        log: &mut Vec<String>,
    ) -> i32 {
        let v8 = a1 as i32;
        let v9 = a2 as i32;
        let c1 = conv(v8);
        let c2 = conv(v9);
        let id1 = f473450(c1);
        let id2 = f473450(c2);
        let v10 = f473030(id1);
        let v11 = f473030(id2);
        log.push(format!(
            "4510f0({v8})/4510f0({v9}) ids={id1},{id2} v10={v10} v11={v11}"
        ));
        if v10 == v11 {
            return v10 ^ v11;
        }
        if v10 < v11 {
            return -1;
        }
        1
    }

    #[test]
    fn r627ij_450910_signed16_compare_via_converters() {
        let mut seen = Vec::new();
        let mut conv = |x: i32| {
            seen.push(x);
            (x as u32).wrapping_add(100)
        };
        let mut q450 = |c: u32| (c as i32) + 1;
        let mut q030 = |id: i32| id;
        let mut log = Vec::new();
        assert_eq!(
            model_450910(5, 5, &mut conv, &mut q450, &mut q030, &mut log),
            0
        );
        assert_eq!(
            model_450910(5, 7, &mut conv, &mut q450, &mut q030, &mut log),
            -1
        );
        assert_eq!(
            model_450910(9, 7, &mut conv, &mut q450, &mut q030, &mut log),
            1
        );
        // movsx word ptr -> 0x8000 becomes -32768, 0xFFFF becomes -1.
        assert_eq!(
            model_450910(-32768, -1, &mut conv, &mut q450, &mut q030, &mut log),
            -1
        );
        assert_eq!(
            seen,
            vec![5, 5, 5, 7, 9, 7, -32768, -1, 5, 5, 5, 7, 9, 7, -32768, -1][..seen.len()]
        );
        assert!(seen.contains(&-32768));
        assert!(seen.contains(&-1));
        // equal -> v10 ^ v11 == 0; log records the compare inputs.
        assert_eq!(log[0], "4510f0(5)/4510f0(5) ids=106,106 v10=106 v11=106");
    }

    // ------------------------------------------------------------------
    // sub_4A88A0 / sub_4A9E90
    // ------------------------------------------------------------------

    #[derive(Clone)]
    struct TextObj {
        w0c: u16,
        w0e: u16,
        w28: u16,
        w26: u16,
        w2c: u16,
        w2a: u16,
        s58: Option<&'static str>,
        w5c: u16,
        ptr74: Option<i32>,
        text7c: &'static str,
        text80: &'static str,
    }

    impl TextObj {
        fn new() -> Self {
            TextObj {
                w0c: 0,
                w0e: 0,
                w28: 0,
                w26: 0,
                w2c: 0,
                w2a: 0,
                s58: None,
                w5c: 0,
                ptr74: None,
                text7c: "",
                text80: "",
            }
        }
    }

    fn model_4a88a0(
        o: &mut TextObj,
        a2: i32,
        f49f240: &mut dyn FnMut(&str, i32) -> i32,
        log: &mut Vec<String>,
    ) -> i32 {
        o.w28 = o.w0c;
        o.w26 = o.w0e;
        o.w2c = 20;
        let mut v6 = 0i32;
        if let Some(s) = o.s58 {
            v6 = (f49f240(s, a2) as i16) as i32;
            log.push(format!("49f240({s:?},{a2}) -> i16 {v6}"));
        }
        let mut v7 = 0i32;
        if let Some(val) = o.ptr74 {
            let text = if o.w5c != 0 {
                o.text7c.to_string()
            } else {
                format!("{val}")
            };
            v7 = (f49f240(&text, a2) as i16) as i32;
            log.push(format!("49f240({text:?},{a2}) -> i16 {v7}"));
        }
        o.w2a = (v6 + v7) as u16;
        0
    }

    fn model_4a9e90(
        o: &mut TextObj,
        a2: i32,
        f49f240: &mut dyn FnMut(&str, i32) -> i32,
        log: &mut Vec<String>,
    ) -> i32 {
        o.w28 = o.w0c;
        o.w26 = o.w0e;
        o.w2c = 20;
        let mut v6 = 0i32;
        if let Some(s) = o.s58 {
            v6 = (f49f240(s, a2) as i16) as i32;
            log.push(format!("49f240({s:?},{a2}) -> i16 {v6}"));
        }
        let mut v7 = 0i32;
        if let Some(val) = o.ptr74 {
            let text = if o.w5c != 0 {
                o.text80.to_string()
            } else {
                // sprintf(buf, "%.6f", *(u32*)(ptr74)): the asm pushes one dword.
                format!("%.6f bits=0x{:08x}", val as u32)
            };
            v7 = (f49f240(&text, a2) as i16) as i32;
            log.push(format!("49f240({text:?},{a2}) -> i16 {v7}"));
        }
        o.w2a = (v6 + v7) as u16;
        0
    }

    #[test]
    fn r627ij_4a88a0_4a9e90_text_measurement() {
        // 4A88A0: +0x0C/+0x0E copy to +0x28/+0x26, +0x2C=20, signed i16 sum -> +0x2A.
        let mut o = TextObj::new();
        o.w0c = 0x1111;
        o.w0e = 0x2222;
        o.s58 = Some("label");
        o.ptr74 = Some(-123);
        o.w5c = 0;
        let mut got = Vec::new();
        let mut f = |s: &str, a2: i32| -> i32 {
            got.push((s.to_string(), a2));
            match s {
                "label" => 30,
                "-123" => 0x1_0000 + 40, // low 16 bits -> 40 after (i16) cast
                _ => panic!("unexpected text {s:?}"),
            }
        };
        let mut log = Vec::new();
        assert_eq!(model_4a88a0(&mut o, 0x77, &mut f, &mut log), 0);
        assert_eq!(o.w28, 0x1111);
        assert_eq!(o.w26, 0x2222);
        assert_eq!(o.w2c, 20);
        assert_eq!(o.w2a, 70);
        assert_eq!(
            got,
            vec![("label".to_string(), 0x77), ("-123".to_string(), 0x77)]
        );

        // cached +0x5C != 0: the +0x7C buffer is measured instead of sprintf.
        let mut o2 = TextObj::new();
        o2.ptr74 = Some(5);
        o2.w5c = 1;
        o2.text7c = "cached-d";
        let mut f2 = |s: &str, _a2: i32| -> i32 {
            assert_eq!(s, "cached-d");
            100
        };
        let mut l2 = Vec::new();
        assert_eq!(model_4a88a0(&mut o2, 0, &mut f2, &mut l2), 0);
        assert_eq!(o2.w2a, 100);
        assert!(o2.s58.is_none());

        // 4A9E90: same shape, cached text at +0x80, sprintf "%.6f" path.
        let mut o3 = TextObj::new();
        o3.w0c = 0xAAAA;
        o3.w0e = 0xBBBB;
        o3.s58 = Some("hf");
        o3.ptr74 = Some(0x3F80_0000); // raw dword passed as printf %f argument
        o3.w5c = 0;
        let mut got3 = Vec::new();
        let mut f3 = |s: &str, _a2: i32| -> i32 {
            got3.push(s.to_string());
            match s {
                "hf" => 11,
                x if x.contains("bits=0x3f800000") => 22,
                other => panic!("unexpected {other:?}"),
            }
        };
        let mut l3 = Vec::new();
        assert_eq!(model_4a9e90(&mut o3, 3, &mut f3, &mut l3), 0);
        assert_eq!(o3.w28, 0xAAAA);
        assert_eq!(o3.w26, 0xBBBB);
        assert_eq!(o3.w2c, 20);
        assert_eq!(o3.w2a, 33);
        assert!(got3[1].contains("bits=0x3f800000"));

        let mut o4 = TextObj::new();
        o4.ptr74 = Some(0x4000_0000);
        o4.w5c = 1;
        o4.text80 = "cached-f";
        let mut f4 = |s: &str, _a2: i32| -> i32 {
            assert_eq!(s, "cached-f");
            -5 // (i16)-5 sign-extends to -5
        };
        let mut l4 = Vec::new();
        assert_eq!(model_4a9e90(&mut o4, 0, &mut f4, &mut l4), 0);
        assert_eq!(o4.w2a, 0xFFFB);
    }

    // ------------------------------------------------------------------
    // sub_555150
    // ------------------------------------------------------------------

    fn fistp_i32(x: f32) -> i32 {
        // x87 `fistp` with the default control word rounds to nearest-even.
        x.round_ties_even() as i32
    }

    fn model_555150(a1: i32, recs: &[[f32; 32]]) -> (i32, Vec<[i32; 6]>) {
        let v2 = 4 * a1;
        let mut v4 = 0i32;
        let mut out = Vec::new();
        let mut i = 0usize;
        while v4 < v2 {
            let r = &recs[i];
            let f0i = fistp_i32(r[0]);
            let f1i = fistp_i32(r[1]);
            let f6i = fistp_i32(r[6]);
            let f7i = fistp_i32(r[7]);
            let a5 = fistp_i32(r[14] - f6i as f32);
            let a6 = fistp_i32(r[23] - f7i as f32);
            out.push([f0i, f1i, f7i, f6i, a5, a6]);
            v4 += 4;
            i += 1;
        }
        (1, out)
    }

    #[test]
    fn r627ij_555150_forward_32_float_records() {
        let mut recs = vec![[0f32; 32]; 2];
        recs[0][0] = 1.6;
        recs[0][1] = -2.4;
        recs[0][6] = 3.0;
        recs[0][7] = 4.0;
        recs[0][14] = 10.2;
        recs[0][23] = -5.5;
        recs[1][0] = 100.0;
        recs[1][1] = 200.0;
        recs[1][6] = 7.0;
        recs[1][7] = 8.0;
        recs[1][14] = 20.0;
        recs[1][23] = 9.5;
        let (r, args) = model_555150(2, &recs);
        assert_eq!(r, 1);
        assert_eq!(args.len(), 2);
        // a1=int(f0), a2=int(f1), a3=int(f7), a4=int(f6),
        // a5=int(f14 - a4), a6=int(f23 - a3).  -9.5 rounds-ties-even to -10.
        assert_eq!(args[0], [2, -2, 4, 3, 7, -10]);
        assert_eq!(args[1], [100, 200, 8, 7, 13, 2]);
        // Default rounding is round-to-nearest-even: -9.5 -> -10, 9.5 -> 10, 2.5 -> 2.
        assert_eq!(fistp_i32(-9.5), -10);
        assert_eq!(fistp_i32(9.5), 10);
        assert_eq!(fistp_i32(2.5), 2);

        let (r0, none) = model_555150(0, &recs);
        assert_eq!(r0, 1);
        assert!(none.is_empty());
        let (rn, none2) = model_555150(-3, &recs);
        assert_eq!(rn, 1);
        assert!(none2.is_empty());
    }

    // ------------------------------------------------------------------
    // sub_4AF310
    // ------------------------------------------------------------------

    #[derive(Default, Clone, Debug, PartialEq)]
    struct AF310 {
        d60: u32,
        d64: u32,
        d68: u32,
        w6c: u16,
        w70: u16,
        w72: u16,
        w74: u16,
        w76: u16,
        w78: u16,
        w7a: u16,
        d8c: u32,
    }

    fn model_4af310(o: &mut AF310, f534620: &mut dyn FnMut(&str) -> u16, log: &mut Vec<String>) {
        o.d60 = 0;
        o.d68 = 0;
        if o.w6c == 0 {
            o.w6c = 10;
        }
        o.w70 = 0;
        o.w72 = o.w6c - 1;
        o.d64 = 0;
        o.w74 = f534620("bup1");
        o.w76 = f534620("bdn1");
        o.w78 = f534620("yup1");
        o.w7a = f534620("ydn1");
        o.d8c = 0;
        log.push("68c620=obj".to_string());
    }

    #[test]
    fn r627ij_4af310_menu_object_init() {
        // dump 0x68C620=0 x7; strings at 0x598421/26/2B/30.
        let mut names = Vec::new();
        let mut f = |s: &str| -> u16 {
            names.push(s.to_string());
            match s {
                "bup1" => 0x11,
                "bdn1" => 0x22,
                "yup1" => 0x33,
                "ydn1" => 0x44,
                _ => panic!("unexpected selector {s}"),
            }
        };
        let mut o = AF310::default();
        let mut log = Vec::new();
        model_4af310(&mut o, &mut f, &mut log);
        assert_eq!(names, vec!["bup1", "bdn1", "yup1", "ydn1"]);
        assert_eq!(o.w6c, 10); // default when zero
        assert_eq!(o.w72, 9);
        assert_eq!((o.w74, o.w76, o.w78, o.w7a), (0x11, 0x22, 0x33, 0x44));
        assert_eq!((o.d60, o.d64, o.d68, o.w70, o.d8c), (0, 0, 0, 0, 0));
        assert_eq!(log, vec!["68c620=obj"]);

        // Existing non-zero w6c is kept and w72 = w6c - 1; dwords are reset.
        let mut o2 = AF310 {
            d60: 1,
            d64: 2,
            d68: 3,
            w6c: 7,
            w70: 9,
            w72: 0,
            w74: 0,
            w76: 0,
            w78: 0,
            w7a: 0,
            d8c: 4,
        };
        let mut f2 = |_: &str| 0x55u16;
        let mut l2 = Vec::new();
        model_4af310(&mut o2, &mut f2, &mut l2);
        assert_eq!(o2.w6c, 7);
        assert_eq!(o2.w72, 6);
        assert_eq!((o2.w70, o2.d60, o2.d64, o2.d68, o2.d8c), (0, 0, 0, 0, 0));
        assert_eq!((o2.w74, o2.w76, o2.w78, o2.w7a), (0x55, 0x55, 0x55, 0x55));
    }

    // ------------------------------------------------------------------
    // sub_514870
    // ------------------------------------------------------------------

    #[derive(Debug, PartialEq, Eq)]
    struct Out514870 {
        ret: i32,
        out_a2: Option<u8>,
        path: Vec<&'static str>,
    }

    fn model_514870(
        a1: u32,
        a2_present: bool,
        f4819f0: &mut dyn FnMut() -> i32,
        log: &mut Vec<String>,
    ) -> Out514870 {
        let mut out = Out514870 {
            ret: 0,
            out_a2: None,
            path: Vec::new(),
        };
        if a1 == 0 {
            return out;
        }
        if a1 <= 1 {
            let v6 = f4819f0();
            log.push(format!("4819f0()={v6}"));
            if v6 == 0 {
                log.push("4e52a0(0x8526b0,0x852960)".to_string());
                log.push("85356c=852960=0".to_string());
                log.push("517360(6,0x85356c)".to_string());
                out.path = vec!["4e52a0", "517360"];
                return out;
            }
            let b = if v6 == 1 { 1 } else { 0 };
            out.ret = 2;
            if a2_present {
                out.out_a2 = Some(b);
            }
            return out;
        }
        if a1 != 3 {
            return out;
        }
        out.ret = 2;
        if a2_present {
            out.out_a2 = Some(1);
        }
        out
    }

    #[test]
    fn r627ij_514870_state_callback_mapping() {
        let mut f0 = || 0;
        let mut l = Vec::new();
        let o = model_514870(1, true, &mut f0, &mut l);
        assert_eq!(o.ret, 0);
        assert_eq!(o.out_a2, None);
        assert_eq!(o.path, vec!["4e52a0", "517360"]);
        // 517360 first arg is the immediate 6 in asm (eax=6, edx=&85356c).
        assert!(l[3].starts_with("517360(6,"));

        let mut f1 = || 1;
        let mut l1 = Vec::new();
        let o1 = model_514870(1, true, &mut f1, &mut l1);
        assert_eq!(o1.ret, 2);
        assert_eq!(o1.out_a2, Some(1));
        let mut f2 = || 2;
        let mut l2 = Vec::new();
        let o2 = model_514870(1, true, &mut f2, &mut l2);
        assert_eq!(o2.ret, 2);
        assert_eq!(o2.out_a2, Some(0));
        // a2 == null: still returns 2, no byte store.
        let o3 = model_514870(1, false, &mut f1, &mut l2);
        assert_eq!(o3.ret, 2);
        assert_eq!(o3.out_a2, None);

        let mut never = || -> i32 { panic!("4819f0 not called for a1!=1") };
        let mut l3 = Vec::new();
        let oz = model_514870(0, true, &mut never, &mut l3);
        assert_eq!((oz.ret, oz.out_a2, oz.path.len()), (0, None, 0));
        let ot = model_514870(2, true, &mut never, &mut l3);
        assert_eq!((ot.ret, ot.out_a2), (0, None));
        let oth = model_514870(3, true, &mut never, &mut l3);
        assert_eq!((oth.ret, oth.out_a2), (2, Some(1)));
        let oth0 = model_514870(3, false, &mut never, &mut l3);
        assert_eq!((oth0.ret, oth0.out_a2), (2, None));
        assert_eq!(model_514870(7, true, &mut never, &mut l3).ret, 0);
    }

    // ------------------------------------------------------------------
    // sub_4A1F50
    // ------------------------------------------------------------------

    #[derive(Debug, PartialEq, Eq)]
    struct Out4a1f50 {
        d5b8754: u32,
        d72b830: u32,
        d72b82c: u32,
        d5b874c: u32,
        d72b83c: u32,
    }

    fn model_4a1f50(
        a1: u32,
        log: &mut Vec<String>,
        f526130: &mut dyn FnMut(),
        f4a1a10: &mut dyn FnMut() -> i32,
        f47ee80: &mut dyn FnMut(u32, u32) -> u32,
    ) -> Out4a1f50 {
        f526130();
        log.push("edx=1 -> 5b8754=1".to_string());
        log.push("41fdf0 _wcpp_1_unwind_leave__18".to_string());
        let x = f4a1a10();
        log.push(format!("4a1a10()={x}"));
        let mut d72b830 = 0u32; // dump 0x72B830 = 0
        if x != -1 {
            let y = f4a1a10();
            d72b830 = y as u32;
            log.push(format!("4a1a10()={y} -> 72b830={y:#x}"));
        }
        log.push("72b82c=72b830; 5b874c=1; 72b83c=72b834(=0)".to_string());
        let o1 = f47ee80(a1, 0x0059_7BA3);
        log.push(format!("[{o1:#x}+0x10c]=0x541110"));
        let o2 = f47ee80(a1, 0x0059_7BB2);
        log.push(format!("[{o2:#x}+0x58]=0x540fc0"));
        let o3 = f47ee80(a1, 0x0059_7BBE);
        log.push(format!("[{o3:#x}+0x58]=0x540fc0"));
        log.push("[0x5b876c+0x44]=0x4a1ee0 (5b876c=0x6be2ac)".to_string());
        Out4a1f50 {
            d5b8754: 1,
            d72b830,
            d72b82c: d72b830,
            d5b874c: 1,
            d72b83c: 0,
        }
    }

    #[test]
    fn r627ij_4a1f50_showcase_stats_wiring() {
        let n130 = Cell::new(0);
        let mut f130 = || n130.set(n130.get() + 1);
        let n10 = Cell::new(0);
        let mut f10 = || -> i32 {
            n10.set(n10.get() + 1);
            if n10.get() == 1 {
                0x222
            } else {
                0x444
            }
        };
        let mut objs = [0x1000u32, 0x2000, 0x3000];
        let mut k = 0;
        let mut f47 = |a1: u32, name: u32| -> u32 {
            assert_eq!(a1, 0x40);
            let expect = [0x0059_7BA3, 0x0059_7BB2, 0x0059_7BBE][k];
            assert_eq!(name, expect);
            let o = objs[k];
            k += 1;
            o
        };
        let mut log = Vec::new();
        let o = model_4a1f50(0x40, &mut log, &mut f130, &mut f10, &mut f47);
        assert_eq!(n130.get(), 1);
        assert_eq!(n10.get(), 2);
        assert_eq!(
            o,
            Out4a1f50 {
                d5b8754: 1,
                d72b830: 0x444,
                d72b82c: 0x444,
                d5b874c: 1,
                d72b83c: 0,
            }
        );
        assert!(log.contains(&"[0x1000+0x10c]=0x541110".to_string()));
        assert!(log.contains(&"[0x2000+0x58]=0x540fc0".to_string()));
        assert!(log.contains(&"[0x3000+0x58]=0x540fc0".to_string()));
        assert_eq!(
            log.last().unwrap(),
            "[0x5b876c+0x44]=0x4a1ee0 (5b876c=0x6be2ac)"
        );

        // 4A1A10()==-1: second call is skipped and 0x72B830 keeps its dumped 0.
        let once = Cell::new(0);
        let mut g10 = || -> i32 {
            once.set(once.get() + 1);
            -1
        };
        let mut g47 = |_a: u32, _n: u32| 0x2000u32;
        let mut l2 = Vec::new();
        let o2 = model_4a1f50(0x40, &mut l2, &mut f130, &mut g10, &mut g47);
        assert_eq!(once.get(), 1);
        assert_eq!(o2.d72b830, 0);
        assert_eq!(o2.d72b82c, 0);
    }

    // ------------------------------------------------------------------
    // sub_513B30
    // ------------------------------------------------------------------

    fn model_513b30<F>(
        a1: &[u8; 16],
        g480190: u8,
        g4aa050: bool,
        f530080: &mut dyn FnMut(u32, u32) -> u32,
        f49f1a0: &mut F,
        log: &mut Vec<String>,
    ) -> i32
    where
        F: FnMut(u32, i32, i32, &mut i32, &mut i32, &mut Vec<String>),
    {
        if g480190 == 0 && g4aa050 {
            let v12 = i32::from_le_bytes(a1[10..14].try_into().unwrap()) >> 16;
            let mut v13 = i32::from_le_bytes(a1[12..16].try_into().unwrap()) >> 16;
            let mut v10 = 205i32;
            let mut v11 = 0i32;
            let p1 = f530080(0x14, v12 as u32);
            log.push(format!(
                "49f1a0(eax=530080(0x14,ecx={v12})={p1:#x},edx=0,ecx={v12},ebx=0xff00a99e,a5={v13},a6={v10},a7=&v10,a8=&v11,a9=0,a10=0)"
            ));
            f49f1a0(p1, v13, v10, &mut v10, &mut v11, log);
            v13 = v13.wrapping_add(v11).wrapping_add(10);
            let p2 = f530080(0x15, v12 as u32);
            log.push(format!(
                "49f1a0(eax=530080(0x15,ecx={v12})={p2:#x},edx=0,ecx={v12},ebx=0xff00a99e,a5={v13},a6={v10},a7=&v10,a8=&v11,a9=0,a10=0)"
            ));
            f49f1a0(p2, v13, v10, &mut v10, &mut v11, log);
        }
        0
    }

    #[test]
    fn r627ij_513b30_two_text_measure_calls() {
        let mut a1 = [0u8; 16];
        a1[10] = 0x34;
        a1[11] = 0x00;
        a1[12] = 0x12;
        a1[13] = 0x00;
        a1[14] = 0x19;
        a1[15] = 0x00;
        // v12 = i32@10 >> 16 = 0x12 = 18; v13 = i32@12 >> 16 = 0x19 = 25.
        assert_eq!(i32::from_le_bytes([0x34, 0, 0x12, 0]) >> 16, 18);
        assert_eq!(i32::from_le_bytes([0x12, 0, 0x19, 0]) >> 16, 25);

        let sizes = RefCell::new(Vec::new());
        let mut alloc = |sz: u32, ecx: u32| -> u32 {
            sizes.borrow_mut().push((sz, ecx));
            if sz == 0x14 {
                0x5100
            } else {
                0x5200
            }
        };
        let calls = RefCell::new(Vec::new());
        let mut f =
            |ptr: u32, a5: i32, a6: i32, v10: &mut i32, v11: &mut i32, _log: &mut Vec<String>| {
                calls.borrow_mut().push((ptr, a5, a6));
                if calls.borrow().len() == 1 {
                    *v11 = 40; // measured width for the first line
                    *v10 = 205;
                } else {
                    *v11 = 17;
                }
            };
        let mut log = Vec::new();
        let r = model_513b30(&a1, 0, true, &mut alloc, &mut f, &mut log);
        assert_eq!(r, 0);
        assert_eq!(*sizes.borrow(), vec![(0x14, 18), (0x15, 18)]);
        assert_eq!(
            *calls.borrow(),
            vec![(0x5100, 25, 205), (0x5200, 25 + 40 + 10, 205)]
        );
        assert_eq!(calls.borrow()[1].1, 75);
        assert!(log[0].contains("ebx=0xff00a99e"));
        assert!(log[0].contains("a6=205"));
        assert!(log[1].contains("a5=75"));

        // If the first call rewrites *a7 (v10), the second call sees it as a6.
        let calls2 = RefCell::new(Vec::new());
        let mut f2 =
            |_ptr: u32, a5: i32, a6: i32, v10: &mut i32, v11: &mut i32, _log: &mut Vec<String>| {
                calls2.borrow_mut().push((a5, a6));
                *v11 = 5;
                *v10 = 207;
            };
        let mut log2 = Vec::new();
        let _ = model_513b30(&a1, 0, true, &mut alloc, &mut f2, &mut log2);
        assert_eq!(*calls2.borrow(), vec![(25, 205), (40, 207)]);

        // Guard: 480190()!=0 or 4AA050()==false -> nothing happens.
        let mut never = |_: u32, _: u32| -> u32 { panic!("guarded off") };
        let mut nf = |_: u32, _: i32, _: i32, _: &mut i32, _: &mut i32, _: &mut Vec<String>| {
            panic!("guarded off")
        };
        let mut l3 = Vec::new();
        assert_eq!(model_513b30(&a1, 1, true, &mut never, &mut nf, &mut l3), 0);
        assert_eq!(model_513b30(&a1, 0, false, &mut never, &mut nf, &mut l3), 0);
        assert!(l3.is_empty());
    }

    // R627IJ_END
}
