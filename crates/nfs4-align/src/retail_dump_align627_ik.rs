//! Round 627 Batch IK -- dump-numeric alignment of 26 functions (184..199 B).
//!
//! Evidence is restricted to the decompiled bodies, the disassembly of the exact
//! pinned byte ranges, and the seven sparse, ranges-mapped dumps loaded through
//! `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea, size)`,
//! never raw VA indexing). All 26 ranges are byte-identical in 7/7 dumps (4951 B
//! total). Every target has `callers=0`; the models are therefore driven by the
//! dumped globals and immediates plus synthetic inputs, with external callees
//! represented by closures.
//!
//! Corrections against the Hex-Rays output (verified against the pinned bytes):
//! * 515140 looks up the literal "lobbylist" and clears 0x340 bytes at 0x852EE8.
//! * 47CB90 compares the 4819F0 result with `a1`, and 47C7E0 takes `(a1+old)/4`.
//! * 4653E0 computes `q=a3/15`, `r=a3-19*q`, then two 49F990 calls at
//!   `(20*r+0x4C, 260*q+0x1A)` and `(20*r+0x4C, 260*q+0x62)`.
//! * 486C20 stores `trunc(v*100)` then pushes `trunc(v*128+127)` as one byte to
//!   five objects (5B7670/5B768C/5B76A8/5B76C4/5B76E0).
//! * 53AC90 clears 0x404 bytes at 0x8AF558 and indexes 0x8AF090+288*idx.
//! * 4A9890 uses the FPU truncate helper 0x546C28 before `fistp`, not a round.
//! * 4EC460 walks 16-byte records with `i += 4` against a dword count and
//!   memmoves `4*(count-i)-16` bytes, then subtracts 4 from the count.

#![allow(dead_code)]

pub const R627IK_DUMPS: [&str; 7] = crate::common::DUMPS;

pub const R627IK_NAMES: [&str; 26] = [
    "sub_515140",
    "sub_571B90",
    "sub_56C7D0",
    "sub_5715B0",
    "sub_5776B0",
    "sub_47CB90",
    "sub_4EBF10",
    "sub_515390",
    "sub_54537B",
    "sub_514930",
    "sub_443C10",
    "sub_571670",
    "sub_486C20",
    "sub_4EC460",
    "sub_5577B0",
    "sub_4653E0",
    "sub_495140",
    "sub_53AC90",
    "sub_443B40",
    "sub_5149F0",
    "sub_554320",
    "sub_47CF40",
    "sub_4A9890",
    "sub_53C370",
    "sub_442C40",
    "sub_4A2010",
];

pub const R627IK_EAS: [u32; 26] = [
    0x0051_5140,
    0x0057_1B90,
    0x0056_C7D0,
    0x0057_15B0,
    0x0057_76B0,
    0x0047_CB90,
    0x004E_BF10,
    0x0051_5390,
    0x0054_537B,
    0x0051_4930,
    0x0044_3C10,
    0x0057_1670,
    0x0048_6C20,
    0x004E_C460,
    0x0055_77B0,
    0x0046_53E0,
    0x0049_5140,
    0x0053_AC90,
    0x0044_3B40,
    0x0051_49F0,
    0x0055_4320,
    0x0047_CF40,
    0x004A_9890,
    0x0053_C370,
    0x0044_2C40,
    0x004A_2010,
];

pub const R627IK_SIZES: [u16; 26] = [
    184, 184, 185, 185, 185, 186, 187, 187, 187, 188, 189, 189, 191, 191, 191, 193, 193, 193, 194,
    194, 194, 195, 195, 195, 197, 199,
];

pub const R627IK_TOTAL_BYTES: usize = 4951;

pub const R627IK_CODE_SHA256: [&str; 26] = [
    "8ebf2e03397a6a5f7f4052eff927141e9c023200e785f685aaa343b31ac0ed35",
    "ff23ae19840be86ccd318d3c838d970f498c0dbf4090fd126867b09d643dcc32",
    "93ed75926142536792826714d876b88eeb1bbd957f8a9866174246886ecbfc6c",
    "f93e10f4dd7c77dbcc0581193959c763eb08471d30ed060a28239276961e019a",
    "d44a4bc9f0fe279b6119843859b866a09d47fac68323b529183ad483ee83c2cf",
    "a94a372b976b96d4268d1d883f171059e9af75f1d68f88064b4ec923747fb7ab",
    "6ca784c78d1c6ca95c52f83d718e0a59d792c9e3ac7c0774173c44ee95238ad1",
    "c98d6e3b237424f7099e84e2ecf25a460780d6ab5a62bee332514551af5fa319",
    "cf57fc2d1c76b7f14a7c7b898811a18c6e0207d22326fefeeb37c70f7eb30e26",
    "3bebcbc669f980454e443ed4b9252226f4050807e5228fe0beecaf6da2ad5af1",
    "4e989d942da323a74f0237d816d7f577a1c5268d4f949c12b691d730014a2538",
    "8a467d5e242bf7a1707c22a2a6d6ac5da9109b2a0b2b27b75f9f9bf32119af20",
    "7542b68b110a7dd2cfea3d56ad121cf1782e224b36961cc174f8a1feec6ed01f",
    "5ffce5f171deb5cf7691b6efb3b0f922dbcae386bc77c1d9c929a9bcfd0822dc",
    "e0e4f61a163d15cc6c10e8257bccd1d6a0a7a192e0618601b6961e3a553829ea",
    "5cc9f1b3fd4df680bb04331cb18667660c506e16d9193a8bd40f0c6ed1271372",
    "1541b53188030d3c1d214618ae31d91a5038c525495072ecd8912f32cb7058b1",
    "b1f64c06e56c9b13301744282941cfea21d0500872ac4b1323f2ab0a3c20564d",
    "5096c68c7920b1955816c5e92e48fee6a969ce364f6eb0d6ba781cc78339a066",
    "2548e6093784aab12b8b2c8a314f3da60cf72410313e55a513cde8e19c694106",
    "9616925b7f21087b4202312dd017d0af108a26af1842a41ef892fc9e965aa013",
    "bc9dd87a1a267877f419e47fcba90906a5179258b7bd555d1dc011b039e40627",
    "ade71a5669a4210427474f609840f281f71e32efd9629805a367639c80c86520",
    "4dd4a1b1535447b18c2c15fbbd224bf11cf263475903103d5d32665a2c1b8f3d",
    "27d75bff10e0c026447564e8e9879f932b411a364285a3562c0736c28845ef99",
    "246e452c754176f37de1ab51c6a9e2053b2540942b602360c9d724a4599220e6",
];

pub const R627IK_CODE_FNV64: [u64; 26] = [
    0x1DA1_EEB7_D969_9362,
    0xB07F_8DB7_64FF_544A,
    0xCFD5_5C01_3340_3CFF,
    0x338F_9136_F67A_6B48,
    0x76C0_EC86_B519_6627,
    0x1761_B411_EF14_C031,
    0x8B5F_9994_C7F2_41D0,
    0x2C7A_2F0D_901B_32A4,
    0xA5FD_775A_B2EC_7BB7,
    0x7A5D_8251_8C28_063A,
    0xEF63_A3E9_60D5_59F8,
    0x72EF_1EF8_DE45_A69A,
    0x7600_9012_18ED_340F,
    0x653B_EB93_1403_9361,
    0x7AA1_314B_B898_069E,
    0xB5DA_A948_FD05_90F6,
    0xBB58_A256_3A8A_01E0,
    0x41FE_889F_26D3_7045,
    0x9E46_9AC3_08E0_7223,
    0xD745_344D_8394_17DE,
    0x7E25_4910_A81D_BCAF,
    0xD99A_07E1_96C6_E3BA,
    0xEBC1_96C6_C9E5_3B50,
    0x918A_915D_09AC_D36F,
    0x5CDA_86F9_8201_9F57,
    0x8DE0_D351_865A_B859,
];

/// All 26 bodies are identical in 7/7 dumps (`kit.code_pin(ea, size).same`).
pub const R627IK_CODE_SAME: [bool; 26] = [true; 26];

// ---------------------------------------------------------------------------
// Shared dumped globals (index order = R627IK_DUMPS).
// ---------------------------------------------------------------------------

/// `dword_8526C0` and `byte_852EE8` are both zero in all seven captures.
pub const R627IK_8526C0_DUMP: [u32; 7] = [0; 7];
pub const R627IK_852EE8_DUMP: [u8; 7] = [0; 7];

/// `dword_5C5774` = 450 (0x1C2) in all seven captures.
pub const R627IK_5C5774_DUMP: [u32; 7] = [0x1C2; 7];

/// `dword_5C7640` (worker-facing refcount) is zero in all captures.
pub const R627IK_5C7640_DUMP: [u32; 7] = [0; 7];

/// `dword_5C3A24` (critical-section pointer) differs per capture.
pub const R627IK_5C3A24_DUMP: [u32; 7] = [
    0x00B4_0FE0,
    0x001F_0FE0,
    0x001F_0FE0,
    0x028F_0FE0,
    0x001F_0FE0,
    0x00A8_0FE0,
    0x001F_0FE0,
];

/// `dword_7C4BEC`, `dword_7C3C48` (47CB90 state): zero in all captures.
pub const R627IK_7C4BEC_DUMP: [u32; 7] = [0; 7];
pub const R627IK_7C3C48_DUMP: [u32; 7] = [0; 7];

/// `dword_5C38B4` = 0 (log gate), `dword_5C38B8` = -1 in all captures.
pub const R627IK_5C38B4_DUMP: [u32; 7] = [0; 7];
pub const R627IK_5C38B8_DUMP: [u32; 7] = [0xFFFF_FFFF; 7];

/// QPC/TSC snapshot at 0x9E6B18 (high) / 0x9E6B1C (low): both zero.
pub const R627IK_9E6B18_DUMP: [u32; 7] = [0; 7];
pub const R627IK_9E6B1C_DUMP: [u32; 7] = [0; 7];

/// State block 0x8526B0 / 0x85356C / 0x853568: zero in all captures.
pub const R627IK_8526B0_DUMP: [u32; 7] = [0; 7];
pub const R627IK_85356C_DUMP: [u32; 7] = [0; 7];
pub const R627IK_853568_DUMP: [u32; 7] = [0; 7];

/// The event-handler current object pointer 0x661A0C is null in all captures;
/// 0x7C4B40's linked-list head holds 10 and 0x7C4B94's head holds 0.
pub const R627IK_661A0C_DUMP: [u32; 7] = [0; 7];
pub const R627IK_7C4B40_DUMP: [u32; 7] = [0x000A; 7];
pub const R627IK_7C4B94_DUMP: [u32; 7] = [0; 7];

/// `dword_7C3ECC` = 0x4B (75) in all captures; 0x5963D4/8/C are float bits.
pub const R627IK_7C3ECC_DUMP: [u32; 7] = [0x4B; 7];
pub const R627IK_5963D4_BITS: [u32; 7] = [0x42C8_0000; 7]; // 100.0f
pub const R627IK_5963D8_BITS: [u32; 7] = [0x4300_0000; 7]; // 128.0f
pub const R627IK_5963DC_BITS: [u32; 7] = [0x42FE_0000; 7]; // 127.0f

/// `dword_5B7670/8C/A8/C4/E0` object pointers (6 captures same, `dialog` +0x34800).
pub const R627IK_5B7670_DUMP: [u32; 7] = [
    0x0069_49AC,
    0x0069_49AC,
    0x0069_49AC,
    0x0069_49AC,
    0x0069_49AC,
    0x006C_91AC,
    0x0069_49AC,
];
pub const R627IK_5B768C_DUMP: [u32; 7] = [
    0x0069_4AC4,
    0x0069_4AC4,
    0x0069_4AC4,
    0x0069_4AC4,
    0x0069_4AC4,
    0x006C_92C4,
    0x0069_4AC4,
];
pub const R627IK_5B76A8_DUMP: [u32; 7] = [
    0x0069_4BDC,
    0x0069_4BDC,
    0x0069_4BDC,
    0x0069_4BDC,
    0x0069_4BDC,
    0x006C_93DC,
    0x0069_4BDC,
];
pub const R627IK_5B76C4_DUMP: [u32; 7] = [
    0x0069_4CF4,
    0x0069_4CF4,
    0x0069_4CF4,
    0x0069_4CF4,
    0x0069_4CF4,
    0x006C_94F4,
    0x0069_4CF4,
];
pub const R627IK_5B76E0_DUMP: [u32; 7] = [
    0x0069_4E0C,
    0x0069_4E0C,
    0x0069_4E0C,
    0x0069_4E0C,
    0x0069_4E0C,
    0x006C_960C,
    0x0069_4E0C,
];

/// 0x5C579C (CS pointer) and 0x5C57A0 (32-byte slot counter) are zero.
pub const R627IK_5C579C_DUMP: [u32; 7] = [0; 7];
pub const R627IK_5C57A0_DUMP: [u32; 7] = [0; 7];
pub const R627IK_9EC390_DUMP: [u32; 7] = [0; 7];
pub const R627IK_9EC398_DUMP: [u32; 7] = [0; 7];

/// 8-entry request tables at 0x729D58 (generation) and 0x729D38 (payload).
pub const R627IK_729D58_DUMP: [[u32; 8]; 7] = [[0; 8]; 7];
pub const R627IK_729D38_DUMP: [[u32; 8]; 7] = [[0; 8]; 7];

/// 0x8AF08C -> 0x8AF088, whose first dword is 0 (table index).
pub const R627IK_8AF08C_DUMP: [u32; 7] = [0x008A_F088; 7];
pub const R627IK_8AF090_DUMP: [u32; 7] = [
    0x091F_B188,
    0x0686_B188,
    0x0691_B188,
    0x0688_B188,
    0x0686_B188,
    0x0686_B188,
    0x067E_B188,
];
pub const R627IK_8AF094_DUMP: [u32; 7] = [6; 7];
pub const R627IK_82651C_DUMP: [u32; 7] = [0; 7];
pub const R627IK_8AF55C_DUMP: [[u32; 16]; 7] = [[0; 16]; 7];

/// 0x9E9510 object pointers (vary per capture); +0x14 points back at itself.
pub const R627IK_9E9510_DUMP: [u32; 7] = [
    0x052E_E0B0,
    0x0295_E0B0,
    0x02A0_E0B0,
    0x0297_E0B0,
    0x0295_E0B0,
    0x0295_E0B0,
    0x028D_E0B0,
];

/// 0x68C638 / 0x68C620 (47CF40 config gates) are zero in all captures.
pub const R627IK_68C638_DUMP: [u32; 7] = [0; 7];
pub const R627IK_68C620_DUMP: [u32; 7] = [0; 7];

/// 4A2010 state: 72B834, 72B83C, 72B838, 72B830, 72B82C and 826518 all zero.
pub const R627IK_72B834_DUMP: [u32; 7] = [0; 7];
pub const R627IK_72B83C_DUMP: [u32; 7] = [0; 7];
pub const R627IK_72B838_DUMP: [u32; 7] = [0; 7];
pub const R627IK_72B830_DUMP: [u32; 7] = [0; 7];
pub const R627IK_72B82C_DUMP: [u32; 7] = [0; 7];
pub const R627IK_826518_DUMP: [u32; 7] = [0; 7];

/// 442C40's `dword_7C4BF4` mode selector is zero in all captures.
pub const R627IK_7C4BF4_DUMP: [u32; 7] = [0; 7];

/// 0x8AF1B0 block: pointer + fields 2, 0, 1, 0x113, 0x66, 0x129, 0x74.
pub const R627IK_8AF1B0_DUMP: [u32; 7] = [
    0x091F_B148,
    0x0686_B148,
    0x0691_B148,
    0x0688_B148,
    0x0686_B148,
    0x0686_B148,
    0x067E_B148,
];
pub const R627IK_8AF1B4_DUMP: [u32; 7] = [2; 7];
pub const R627IK_8AF1B8_DUMP: [u32; 7] = [0; 7];
pub const R627IK_8AF1BC_DUMP: [u32; 7] = [1; 7];
pub const R627IK_8AF1C0_DUMP: [u32; 7] = [0x113; 7];
pub const R627IK_8AF1C4_DUMP: [u32; 7] = [0x66; 7];

/// `dword_9E9500` palette-table pointer (dialog capture uses +0x14).
pub const R627IK_9E9500_DUMP: [u32; 7] = [
    0x0019_F6B4,
    0x0019_F6B4,
    0x0019_F6B4,
    0x0019_F6B4,
    0x0019_F6B4,
    0x0019_F6C8,
    0x0019_F6B4,
];

// ---------------------------------------------------------------------------
// sub_515140 @ 0x00515140: look up "lobbylist", clear 0x852EE8 for 0x340 bytes,
// dispatch the +0xAC object with mode 2/3 from byte +0x9E, then optional 5156D0.
// ---------------------------------------------------------------------------
pub const R627IK_515140_LOOKUP: u32 = 0x0059_E6D3;
pub const R627IK_515140_LOOKUP_TEXT: &[u8] = b"lobbylist\0";
pub const R627IK_515140_CLEAR_BASE: u32 = 0x0085_2EE8;
pub const R627IK_515140_CLEAR_LEN: u32 = 0x340;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r627ik_code_pins_and_total() {
        assert_eq!(R627IK_NAMES.len(), 26);
        assert_eq!(R627IK_SIZES.len(), 26);
        assert_eq!(R627IK_EAS.len(), 26);
        assert_eq!(R627IK_CODE_SHA256.len(), 26);
        assert_eq!(R627IK_CODE_FNV64.len(), 26);
        assert_eq!(R627IK_CODE_SAME, [true; 26]);
        assert_eq!(
            R627IK_SIZES.iter().map(|&s| s as usize).sum::<usize>(),
            R627IK_TOTAL_BYTES
        );
        assert_eq!(R627IK_TOTAL_BYTES, 4951);
        for (i, name) in R627IK_NAMES.iter().enumerate() {
            assert_eq!(*name, format!("sub_{:X}", R627IK_EAS[i]).as_str());
            assert_eq!(R627IK_CODE_SHA256[i].len(), 64);
        }
    }

    fn model_515140(
        v7: Option<u32>,
        field_ac: u32,
        byte_9e: u8,
        setup_sets_flag: bool,
        check_result: u32,
        log: &mut Vec<String>,
    ) -> i32 {
        let Some(v7) = v7 else { return 0 };
        if field_ac == 0 {
            return 0;
        }
        log.push(format!("8526c0={v7:#x}"));
        log.push("547c8c(eax=0x852ee8,edx=0x340,ebx=0)".to_string());
        let mode = if byte_9e != 0 { 2 } else { 3 };
        log.push(format!(
            "4e5630(eax={field_ac:#x},edx={mode},ecx={v7:#x},ebx=0)"
        ));
        log.push("8526c0=0".to_string());
        if !setup_sets_flag {
            return 0;
        }
        if check_result != 0 {
            return 5;
        }
        log.push("517680".to_string());
        0
    }

    #[test]
    fn r627ik_515140_lobby_list_setup() {
        assert_eq!(R627IK_515140_LOOKUP, 0x59_E6D3);
        assert_eq!(R627IK_515140_LOOKUP_TEXT, b"lobbylist\0");
        assert_eq!(R627IK_8526C0_DUMP, [0; 7]);
        assert_eq!(R627IK_852EE8_DUMP, [0; 7]);
        assert_eq!(R627IK_515140_CLEAR_BASE, 0x852_EE8);
        assert_eq!(R627IK_515140_CLEAR_LEN, 0x340);
        assert_eq!(R627IK_515140_CLEAR_LEN, 832);
        assert_eq!(0x9E, 158);
        assert_eq!(0xAC, 172);

        let mut log = Vec::new();
        let r = model_515140(Some(0x0070_0000), 0x1234, 1, true, 0, &mut log);
        assert_eq!(r, 0);
        assert_eq!(
            log,
            vec![
                "8526c0=0x700000",
                "547c8c(eax=0x852ee8,edx=0x340,ebx=0)",
                "4e5630(eax=0x1234,edx=2,ecx=0x700000,ebx=0)",
                "8526c0=0",
                "517680",
            ]
        );

        // byte +0x9E == 0 selects mode 3.
        let mut log = Vec::new();
        assert_eq!(model_515140(Some(7), 8, 0, false, 99, &mut log), 0);
        assert!(log
            .iter()
            .any(|s| s == "4e5630(eax=0x8,edx=3,ecx=0x7,ebx=0)"));
        // The follow-up is skipped while 0x852EE8 stays cleared by 547C8C.
        assert!(!log.iter().any(|s| s.contains("517680")));
        // No object or a null +0xAC object returns 0 without any side effect.
        let mut log = Vec::new();
        assert_eq!(model_515140(None, 0x1234, 1, true, 0, &mut log), 0);
        assert!(log.is_empty());
        let mut log = Vec::new();
        assert_eq!(model_515140(Some(7), 0, 1, true, 0, &mut log), 0);
        assert!(log.is_empty());
        // If the dispatch callback re-arms 0x852EE8 and 5156D0 says non-zero -> 5.
        let mut log = Vec::new();
        assert_eq!(model_515140(Some(7), 8, 1, true, 1, &mut log), 5);
        assert!(!log.iter().any(|s| s.contains("517680")));
    }

    fn model_571b90(
        poll_ok: bool,
        slot_count: u32,
        state8: &mut u32,
        slots: &mut std::collections::BTreeMap<u32, u32>,
        flag42: &mut u32,
        log: &mut Vec<String>,
    ) -> i32 {
        if *state8 == 0 {
            return 0;
        }
        *state8 = 0;
        log.push("5706f0(a1+0x94, ptr+0xc)".to_string());
        if !poll_ok {
            *state8 = 0;
            return 0;
        }
        *flag42 = 1;
        let n = slot_count.wrapping_sub(1);
        let mut idx: u32 = 0;
        let value = R627IK_5C5774_DUMP[0];
        while idx < n {
            idx += 1;
            slots.insert(0x80 + 100 * idx, value);
        }
        log.push(format!("write_count={}", n));
        1
    }

    #[test]
    fn r627ik_571b90_worker_poll_fills_slots() {
        assert_eq!(R627IK_5C5774_DUMP, [450; 7]);
        assert_eq!(0x1C2, 450);
        assert_eq!(0x1C, 28); // a1[7]
        assert_eq!(0xA8, 168); // a1[42]
        assert_eq!(0x84, 132); // [v7+132]
        assert_eq!(0x80, 128);

        // No slot pointer or [ptr+8]==0: return 0, never read 5C5774 into a slot.
        let mut log = Vec::new();
        let mut state8 = 0;
        let mut slots = std::collections::BTreeMap::new();
        let mut flag42 = 0;
        assert_eq!(
            model_571b90(true, 5, &mut state8, &mut slots, &mut flag42, &mut log),
            0
        );
        assert!(slots.is_empty());

        // Poll failure: [ptr+8] stays 0, flag42 stays 0, return 0.
        let mut log = Vec::new();
        let mut state8 = 7;
        let mut slots = std::collections::BTreeMap::new();
        let mut flag42 = 0;
        assert_eq!(
            model_571b90(false, 5, &mut state8, &mut slots, &mut flag42, &mut log),
            0
        );
        assert_eq!(state8, 0);
        assert_eq!(flag42, 0);
        assert!(slots.is_empty());

        // Poll success with [ptr+132]==1: zero writes, a1[42]=1, return 1.
        let mut log = Vec::new();
        let mut state8 = 7;
        let mut slots = std::collections::BTreeMap::new();
        let mut flag42 = 0;
        assert_eq!(
            model_571b90(true, 1, &mut state8, &mut slots, &mut flag42, &mut log),
            1
        );
        assert_eq!(flag42, 1);
        assert!(slots.is_empty());

        // [ptr+132]==2: exactly one write at 0x80+100=0xE4. 0x80 itself is untouched.
        let mut state8 = 7;
        let mut slots = std::collections::BTreeMap::new();
        let mut flag42 = 0;
        let mut log = Vec::new();
        assert_eq!(
            model_571b90(true, 2, &mut state8, &mut slots, &mut flag42, &mut log),
            1
        );
        assert_eq!(slots.get(&0xE4), Some(&450));
        assert!(!slots.contains_key(&0x80));
        assert_eq!(slots.len(), 1);

        // [ptr+132]==5: writes at 0xE4, 0x148, 0x1AC, 0x210 with 450.
        let mut state8 = 7;
        let mut slots = std::collections::BTreeMap::new();
        let mut flag42 = 0;
        let mut log = Vec::new();
        assert_eq!(
            model_571b90(true, 5, &mut state8, &mut slots, &mut flag42, &mut log),
            1
        );
        let want: Vec<u32> = (1..=4).map(|k| 0x80 + 100 * k).collect();
        assert_eq!(want, vec![0xE4, 0x148, 0x1AC, 0x210]);
        for off in want {
            assert_eq!(slots.get(&off), Some(&450));
        }
        assert_eq!(slots.len(), 4);
    }

    fn model_56c7d0(
        lut: &[u32; 256],
        src: &[u8],
        dst: &mut [u16],
        count: u32,
        misaligned: bool,
    ) -> usize {
        let mut ip: usize = 0;
        let mut op: usize = 0;
        let mut rem: i32 = count as i32;
        if misaligned {
            rem -= 1;
            while rem >= 0 {
                let c = src[ip] as usize;
                if c == 0xFF {
                    break;
                }
                dst[op] = lut[c] as u16;
                ip += 1;
                op += 1;
                rem -= 1;
            }
            rem += 1;
        }
        rem -= 2;
        while rem >= 0 {
            let c = src[ip] as usize;
            if c == 0xFF {
                let c2 = src[ip + 1] as usize;
                if c2 != 0xFF {
                    dst[op + 1] = lut[c2] as u16;
                }
            } else {
                let a = lut[c] as u16;
                let c2 = src[ip + 1] as usize;
                if c2 == 0xFF {
                    dst[op] = a;
                } else {
                    dst[op] = a;
                    dst[op + 1] = lut[c2] as u16;
                }
            }
            ip += 2;
            op += 2;
            rem -= 2;
        }
        rem += 2;
        rem -= 1;
        while rem >= 0 {
            let c = src[ip] as usize;
            if c == 0xFF {
                break;
            }
            dst[op] = lut[c] as u16;
            ip += 1;
            op += 1;
            rem -= 1;
        }
        ip
    }

    #[test]
    fn r627ik_56c7d0_palette_rle_decode() {
        assert_eq!(R627IK_9E9500_DUMP[..5], [0x0019_F6B4; 5]);
        assert_eq!(R627IK_9E9500_DUMP[5], 0x0019_F6C8);
        assert_eq!(R627IK_9E9500_DUMP[6], 0x0019_F6B4);
        assert_eq!(R627IK_9E9500_DUMP[5] - R627IK_9E9500_DUMP[0], 0x14);

        let mut lut = [0u32; 256];
        for (i, v) in lut.iter_mut().enumerate() {
            *v = 0xA000 | i as u32;
        }
        let dead = 0xDEADu16;

        // Aligned, count=4, pairs [1,2] then [3,0xFF]: slots 0,1,2 written; slot 3 kept.
        let mut dst = [dead; 8];
        assert_eq!(model_56c7d0(&lut, &[1, 2, 3, 0xFF], &mut dst, 4, false), 4);
        assert_eq!(dst[..4], [0xA001, 0xA002, 0xA003, dead]);

        // [x,0xFF] emits only x and consumes both bytes; [4,5] fills the next pair.
        let mut dst = [dead; 8];
        assert_eq!(model_56c7d0(&lut, &[1, 0xFF, 4, 5], &mut dst, 4, false), 4);
        assert_eq!(dst[..4], [0xA001, dead, 0xA004, 0xA005]);

        // [0xFF,b] writes b into the second slot of the pair; [0xFF,0xFF] skips both.
        let mut dst = [dead; 8];
        assert_eq!(
            model_56c7d0(&lut, &[0xFF, 7, 0xFF, 0xFF], &mut dst, 4, false),
            4
        );
        assert_eq!(dst[..4], [dead, 0xA007, dead, dead]);

        // Odd count: main loop consumes two slots, tail emits one slot from byte 2.
        let mut dst = [dead; 8];
        assert_eq!(model_56c7d0(&lut, &[9, 10, 11], &mut dst, 3, false), 3);
        assert_eq!(dst[..4], [0xA009, 0xA00A, 0xA00B, dead]);

        // Misaligned start: preamble consumes single bytes until 0xFF (or count),
        // then the pair loop has a negative remainder and the tail stops at 0xFF.
        let mut dst = [dead; 8];
        assert_eq!(model_56c7d0(&lut, &[9, 10, 0xFF], &mut dst, 3, true), 2);
        assert_eq!(dst[..4], [0xA009, 0xA00A, dead, dead]);

        // Misaligned + even count: preamble consumes all 4 bytes, no pair/tail call.
        let mut dst = [dead; 8];
        assert_eq!(model_56c7d0(&lut, &[9, 10, 11, 12], &mut dst, 4, true), 4);
        assert_eq!(dst[..4], [0xA009, 0xA00A, 0xA00B, 0xA00C]);

        // count=0 consumes nothing in every phase.
        let mut dst = [dead; 4];
        assert_eq!(model_56c7d0(&lut, &[], &mut dst, 0, false), 0);
        assert_eq!(dst, [dead; 4]);
    }

    fn model_5715b0(
        refcnt: &mut u32,
        init_ok: bool,
        open_result: u32,
        log: &mut Vec<String>,
    ) -> i32 {
        *refcnt = refcnt.wrapping_add(1);
        if *refcnt == 1 {
            log.push("vtable+0x14".to_string());
            if !init_ok {
                return 0;
            }
            log.push("EnterCriticalSection(5c3a24)".to_string());
            log.push("5562a0(571590)".to_string());
            log.push("LeaveCriticalSection(5c3a24)".to_string());
        }
        log.push("vtable+0x1c(eax=a3,edx=a1,ebx=5576b0)".to_string());
        if open_result == 0 {
            return 0;
        }
        log.push("vtable+0x44".to_string());
        log.push("548660(a1+0x94, a2, 0x10)".to_string());
        log.push("54d020(a1+0x4c, a3, 0x33)".to_string());
        log.push("54d020(a1+0x80, a4, 0x13)".to_string());
        250
    }

    #[test]
    fn r627ik_5715b0_worker_acquire() {
        assert_eq!(R627IK_5C7640_DUMP, [0; 7]);
        assert_eq!(R627IK_5C3A24_DUMP[0], 0x00B4_0FE0);
        assert_eq!(R627IK_5C3A24_DUMP[5], 0x00A8_0FE0);
        assert_eq!(0x1C, 28);
        assert_eq!(0x44, 68);
        assert_eq!(0x33, 51);
        assert_eq!(0x13, 19);
        assert_eq!(0x94, 148);
        assert_eq!(0x4C, 76);
        assert_eq!(0x80, 128);

        let mut refcnt = 0u32;
        let mut log = Vec::new();
        assert_eq!(model_5715b0(&mut refcnt, true, 0x111, &mut log), 250);
        assert_eq!(refcnt, 1);
        assert_eq!(
            log,
            vec![
                "vtable+0x14",
                "EnterCriticalSection(5c3a24)",
                "5562a0(571590)",
                "LeaveCriticalSection(5c3a24)",
                "vtable+0x1c(eax=a3,edx=a1,ebx=5576b0)",
                "vtable+0x44",
                "548660(a1+0x94, a2, 0x10)",
                "54d020(a1+0x4c, a3, 0x33)",
                "54d020(a1+0x80, a4, 0x13)",
            ]
        );

        // Second reference: skips the init/CS block entirely.
        let mut log = Vec::new();
        assert_eq!(model_5715b0(&mut refcnt, false, 0x222, &mut log), 250);
        assert_eq!(refcnt, 2);
        assert_eq!(log[0], "vtable+0x1c(eax=a3,edx=a1,ebx=5576b0)");
        assert_eq!(log.len(), 5);

        // First ref and init fails: refcount already incremented, return 0.
        let mut refcnt = 0u32;
        let mut log = Vec::new();
        assert_eq!(model_5715b0(&mut refcnt, false, 0x111, &mut log), 0);
        assert_eq!(refcnt, 1);
        assert_eq!(log, vec!["vtable+0x14"]);

        // First ref, init succeeds but open returns 0: no +0x44, no copies.
        let mut refcnt = 0u32;
        let mut log = Vec::new();
        assert_eq!(model_5715b0(&mut refcnt, true, 0, &mut log), 0);
        assert_eq!(refcnt, 1);
        assert_eq!(log.len(), 5);
        assert_eq!(log[4], "vtable+0x1c(eax=a3,edx=a1,ebx=5576b0)");
    }

    fn scratch_size(low24: u32) -> u32 {
        low24.wrapping_add(0x15) & !3
    }

    fn model_5776b0(
        valid_a1: bool,
        a2: i32,
        pool: Option<u32>,
        stack_avail: u32,
        validate: bool,
        log: &mut Vec<String>,
    ) -> bool {
        if !valid_a1 {
            return false;
        }
        let flag = a2 >= 0;
        let low = (a2 as u32) & 0x00FF_FFFF;
        let buf = if flag {
            log.push("56dfd0(v6+0x38)".to_string());
            pool
        } else {
            let size = scratch_size(low);
            log.push(format!("size={size:#x}"));
            if size >= stack_avail {
                None
            } else {
                log.push(format!("56ce80({size:#x})"));
                Some(0xC000_0000)
            }
        };
        let Some(buf) = buf else { return false };
        log.push(format!("576cb0(buf={buf:#x},v6,flag={flag})"));
        log.push(format!("576d20(buf={buf:#x},v6)->{validate}"));
        if flag {
            log.push(format!("56e0a0(v6+0x54,buf={buf:#x})"));
        }
        validate || flag
    }

    #[test]
    fn r627ik_5776b0_scratch_object() {
        assert_eq!(0x28, 40);
        assert_eq!(0x14, 20);
        assert_eq!(0x38, 56);
        assert_eq!(0x54, 84);
        assert_eq!(0x15, 21);
        assert_eq!(0x8000_0000, i32::MIN as u32);

        // size = (a2 & 0xFFFFFF + 21) & ~3, checked at several boundaries.
        assert_eq!(scratch_size(0), 20);
        assert_eq!(scratch_size(1), 20);
        assert_eq!(scratch_size(3), 24);
        assert_eq!(scratch_size(4), 24);
        assert_eq!(scratch_size(0x100), 0x114);
        assert_eq!(scratch_size(0xFF_FFFF), 0x100_0014);

        // Positive a2: pool path at v6+0x38; success is (validate || flag) = true.
        let mut log = Vec::new();
        assert!(model_5776b0(true, 5, Some(0x7700), 0, false, &mut log));
        assert_eq!(
            log,
            vec![
                "56dfd0(v6+0x38)",
                "576cb0(buf=0x7700,v6,flag=true)",
                "576d20(buf=0x7700,v6)->false",
                "56e0a0(v6+0x54,buf=0x7700)",
            ]
        );
        // Pool returns null: return false, no further calls.
        let mut log = Vec::new();
        assert!(!model_5776b0(true, 5, None, 0, true, &mut log));
        assert_eq!(log, vec!["56dfd0(v6+0x38)"]);

        // Negative a2: low 24 bits give the stack size; failure if size >= stackavail.
        let mut log = Vec::new();
        assert!(!model_5776b0(true, -1, Some(1), 0x100_0014, true, &mut log));
        assert_eq!(log, vec!["size=0x1000014"]);
        let mut log = Vec::new();
        assert!(!model_5776b0(
            true,
            -1,
            Some(1),
            0x100_0018,
            false,
            &mut log
        ));
        assert!(log
            .iter()
            .any(|s| s == "576cb0(buf=0xc0000000,v6,flag=false)"));
        assert!(!log.iter().any(|s| s.contains("56e0a0")));
        // validate==true on the stack path returns true without the +0x54 push.
        let mut log = Vec::new();
        assert!(model_5776b0(true, -2, Some(1), 0x1000_0020, true, &mut log));
        assert!(log.iter().any(|s| s == "576d20(buf=0xc0000000,v6)->true"));
        assert!(!log.iter().any(|s| s.contains("56e0a0")));

        // i32::MIN is negative -> stack path, low24=0, size=0x14.
        let mut log = Vec::new();
        assert!(model_5776b0(true, i32::MIN, Some(1), 0x100, true, &mut log));
        assert_eq!(log[0], "size=0x14");
        // Invalid a1 (or [a1+0x28]==0) returns false before anything else.
        let mut log = Vec::new();
        assert!(!model_5776b0(false, 5, Some(0x7700), 0, true, &mut log));
        assert!(log.is_empty());
    }

    fn model_47cb90(
        a1: u32,
        v2: u32,
        sub_51b210: bool,
        a2_flag: &mut bool,
        g_7c4bec: &mut u32,
        g_7c3c48: &mut i32,
        log: &mut Vec<String>,
    ) -> i32 {
        *a2_flag = false;
        let mut ret = 0;
        if a1 == 1 {
            if v2 < a1 {
                if v2 == 0 {
                    *g_7c4bec = 3;
                    if sub_51b210 {
                        log.push("481e20(1)".to_string());
                        log.push("492760".to_string());
                        *a2_flag = true;
                        ret = 5;
                    }
                }
            } else if v2 == a1 {
                let sum = *g_7c3c48 + a1 as i32;
                *g_7c3c48 = sum % 4;
                log.push(format!("47c7e0(eax={})", sum / 4));
            } else if v2 == 2 {
                *a2_flag = true;
            }
            log.push("49ea00".to_string());
        }
        if a1 == 3 {
            *a2_flag = true;
            log.push("49ea00".to_string());
        }
        ret
    }

    #[test]
    fn r627ik_47cb90_menu_action_dispatch() {
        assert_eq!(R627IK_7C4BEC_DUMP, [0; 7]);
        assert_eq!(R627IK_7C3C48_DUMP, [0; 7]);
        assert_eq!(0x7C4BEC, 8145900);
        assert_eq!(0x7C3C48, 8141896);

        // a1==1, v2==0, 51B210 non-zero: set 7C4BEC=3, arm byte, return 5.
        let (mut flag, mut be, mut mod4) = (false, 0u32, 0i32);
        let mut log = Vec::new();
        assert_eq!(
            model_47cb90(1, 0, true, &mut flag, &mut be, &mut mod4, &mut log),
            5
        );
        assert!(flag);
        assert_eq!(be, 3);
        assert_eq!(log, vec!["481e20(1)", "492760", "49ea00"]);

        // Same branch with 51B210 == 0: no byte flip, no 5, 7C4BEC still 3.
        let (mut flag, mut be, mut mod4) = (false, 0u32, 0i32);
        let mut log = Vec::new();
        assert_eq!(
            model_47cb90(1, 0, false, &mut flag, &mut be, &mut mod4, &mut log),
            0
        );
        assert!(!flag);
        assert_eq!(be, 3);
        assert_eq!(log, vec!["49ea00"]);

        // v2 == a1: 7C3C48=(old+a1)%4 and 47C7E0 receives the quotient.
        for (old, want_rem, want_arg) in [(0, 1, 0), (1, 2, 0), (2, 3, 0), (3, 0, 1)] {
            let (mut flag, mut be, mut mod4) = (false, 99u32, old);
            let mut log = Vec::new();
            assert_eq!(
                model_47cb90(1, 1, false, &mut flag, &mut be, &mut mod4, &mut log),
                0
            );
            assert!(!flag);
            assert_eq!(be, 99);
            assert_eq!(mod4, want_rem);
            let mut want_log = vec![format!("47c7e0(eax={want_arg})")];
            want_log.push("49ea00".to_string());
            assert_eq!(log, want_log);
        }

        // v2 == 2 (and > a1): arm byte; v2 == 3 (> a1) does nothing.
        let (mut flag, mut be, mut mod4) = (false, 0u32, 0i32);
        let mut log = Vec::new();
        assert_eq!(
            model_47cb90(1, 2, false, &mut flag, &mut be, &mut mod4, &mut log),
            0
        );
        assert!(flag);
        assert_eq!(log, vec!["49ea00"]);
        let (mut flag, mut be, mut mod4) = (false, 0u32, 0i32);
        let mut log = Vec::new();
        assert_eq!(
            model_47cb90(1, 3, true, &mut flag, &mut be, &mut mod4, &mut log),
            0
        );
        assert!(!flag);
        assert_eq!(be, 0);
        assert_eq!(log, vec!["49ea00"]);
        // u32 compare: 0xFFFFFFFF is not < 1 and not == 2.
        let (mut flag, mut be, mut mod4) = (false, 0u32, 0i32);
        let mut log = Vec::new();
        assert_eq!(
            model_47cb90(
                1,
                0xFFFF_FFFF,
                true,
                &mut flag,
                &mut be,
                &mut mod4,
                &mut log
            ),
            0
        );
        assert!(!flag);
        assert_eq!(log, vec!["49ea00"]);

        // a1==3 always arms the byte and calls 49EA00; returns 0.
        let (mut flag, mut be, mut mod4) = (false, 0u32, 0i32);
        let mut log = Vec::new();
        assert_eq!(
            model_47cb90(3, 0, false, &mut flag, &mut be, &mut mod4, &mut log),
            0
        );
        assert!(flag);
        assert_eq!(log, vec!["49ea00"]);

        // a1==2: no branch at all.
        let (mut flag, mut be, mut mod4) = (false, 0u32, 0i32);
        let mut log = Vec::new();
        assert_eq!(
            model_47cb90(2, 0, true, &mut flag, &mut be, &mut mod4, &mut log),
            0
        );
        assert!(!flag);
        assert!(log.is_empty());
    }

    pub const R627IK_4EBF10_EXITPROGRAM: u32 = 0x0059_A235;
    pub const R627IK_4EBF10_EXITPROGRAM_TEXT: &[u8] = b"exitprogram\0";
    pub const R627IK_4EBF10_ESCAPE: u32 = 0x0059_A241;
    pub const R627IK_4EBF10_ESCAPE_TEXT: &[u8] = b"escape\0";

    fn model_4ebf10(
        found: i32,
        cb_result: Option<i32>,
        flag60: u32,
        check_exit: u32,
        check_escape: u32,
        log: &mut Vec<String>,
    ) -> i32 {
        if found == -1 {
            return 0;
        }
        log.push(format!("table[{found}]"));
        if let Some(r) = cb_result {
            log.push(format!("cb(eax=a1)->{r}"));
            return r;
        }
        if flag60 != 0 {
            return 5;
        }
        log.push("47ed80(a1+0x18, 0x59a235)".to_string());
        if check_exit != 0 {
            return 10;
        }
        log.push("47ed80(a1+0x18, 0x59a241)".to_string());
        if check_escape != 0 {
            return 3;
        }
        0
    }

    #[test]
    fn r627ik_4ebf10_mode_callback() {
        assert_eq!(R627IK_4EBF10_EXITPROGRAM, 0x59_A235);
        assert_eq!(R627IK_4EBF10_EXITPROGRAM_TEXT, b"exitprogram\0");
        assert_eq!(R627IK_4EBF10_ESCAPE, 0x59_A241);
        assert_eq!(R627IK_4EBF10_ESCAPE_TEXT, b"escape\0");
        assert_eq!(R627IK_4EBF10_ESCAPE - R627IK_4EBF10_EXITPROGRAM, 12);
        assert_eq!(0x2C, 44);
        assert_eq!(28, 0x1C);
        assert_eq!(0x60, 96);
        assert_eq!(0x18, 24);
        assert_eq!(0xC, 12);

        // sub_4EBB00 return -1 -> 0, no table/callback access.
        let mut log = Vec::new();
        assert_eq!(model_4ebf10(-1, Some(9), 9, 9, 9, &mut log), 0);
        assert!(log.is_empty());
        // Callback at +0x0C receives eax=a1 and its return is returned.
        let mut log = Vec::new();
        assert_eq!(model_4ebf10(2, Some(77), 1, 1, 1, &mut log), 77);
        assert_eq!(log, vec!["table[2]", "cb(eax=a1)->77"]);
        // No callback, [a1+0x60] != 0 -> 5.
        let mut log = Vec::new();
        assert_eq!(model_4ebf10(2, None, 1, 0, 0, &mut log), 5);
        assert_eq!(log, vec!["table[2]"]);
        let mut log = Vec::new();
        assert_eq!(model_4ebf10(2, None, 0, 1, 0, &mut log), 10);
        assert_eq!(log, vec!["table[2]", "47ed80(a1+0x18, 0x59a235)"]);
        let mut log = Vec::new();
        assert_eq!(model_4ebf10(2, None, 0, 0, 1, &mut log), 3);
        assert_eq!(
            log,
            vec![
                "table[2]",
                "47ed80(a1+0x18, 0x59a235)",
                "47ed80(a1+0x18, 0x59a241)"
            ]
        );
        let mut log = Vec::new();
        assert_eq!(model_4ebf10(0, None, 0, 0, 0, &mut log), 0);
        assert_eq!(log.len(), 3);
    }

    type TextCall = (String, i32, i32, i32, [i32; 3]);

    fn model_515390(
        src: &str,
        text_field: i32,
        selector: i32,
        a4: i32,
        a5: i32,
        a6: i32,
        a7_150: i32,
        v14: u8,
        log: &mut Vec<TextCall>,
    ) -> i32 {
        let color = if (a7_150 >> 16) == a4 {
            -1
        } else {
            -13_305_387
        };
        match selector {
            0 => log.push((
                src.to_string(),
                a5 + ((v14 as i32) >> 1),
                0,
                a6,
                [5, color, v14 as i32],
            )),
            1 => log.push((
                format!("{}", text_field >> 16),
                a5 + ((v14 as i32) >> 1),
                0,
                a6,
                [5, color, v14 as i32],
            )),
            _ => {}
        }
        1
    }

    #[test]
    fn r627ik_515390_text_metrics() {
        assert_eq!(0xFF34_F9D5u32 as i32, -13_305_387);
        assert_eq!(-13_305_387i32, -0x00CB_062B);
        assert_eq!(0x59_E6DD, 5_891_805);
        assert_eq!(R627IK_515390_NUM_FMT, b"%d\0");
        assert_eq!(0x96, 150);
        assert_eq!(0x84, 132);
        assert_eq!(0x30, 48);
        assert_eq!(5, 5);

        let mut log = Vec::new();
        assert_eq!(
            model_515390("abc", 0, 0, 7, 32, 13, 0x0007_0000, 0x20, &mut log),
            1
        );
        assert_eq!(log, vec![("abc".to_string(), 48, 0, 13, [5, -1, 32])]);

        // No match: colour 0xFF34F9D5; v14>>1 added to a5; a6 is the 4th reg arg.
        let mut log = Vec::new();
        assert_eq!(
            model_515390("xyz", 0, 0, 7, 100, 13, 0x0006_0000, 0x21, &mut log),
            1
        );
        assert_eq!(
            log,
            vec![("xyz".to_string(), 116, 0, 13, [5, -13_305_387, 33])]
        );

        // selector==1: sprintf("%d", text_field>>16) is the source string.
        let mut log = Vec::new();
        assert_eq!(
            model_515390(
                "ignored",
                0x0007_0005,
                1,
                7,
                0,
                3,
                0x0007_0000,
                0x10,
                &mut log
            ),
            1
        );
        assert_eq!(log, vec![("7".to_string(), 8, 0, 3, [5, -1, 16])]);
        // selector other than 0/1: no 49F4F0 call, still returns 1.
        let mut log = Vec::new();
        assert_eq!(model_515390("abc", 0, 2, 0, 0, 0, 0, 0, &mut log), 1);
        assert!(log.is_empty());
    }

    pub const R627IK_54537B_FORMAT: u32 = 0x005A_9E29;
    pub const R627IK_54537B_FORMAT_TEXT: &[u8] = b"root  %lX%lX\n";
    pub const R627IK_54537B_MODE: u32 = 0x005A_9E0C;
    pub const R627IK_54537B_MODE_TEXT: &[u8] = b"at\0";

    fn model_54537b(
        gate: u32,
        counter: &mut i32,
        saved: u64,
        now: u64,
        open_ok: bool,
        log: &mut Vec<String>,
    ) -> Option<String> {
        if gate == 0 {
            return None;
        }
        let delta = now.wrapping_sub(saved);
        let line = format!("root  {:X}{:X}\n", delta >> 32, delta as u32);
        log.push("fopen(eax=0x9e6a14, edx=\"at\")".to_string());
        if open_ok {
            log.push(format!("fprintf({line:?})"));
            log.push("fclose".to_string());
        }
        *counter = counter.wrapping_sub(1);
        Some(line)
    }

    #[test]
    fn r627ik_54537b_rdtsc_delta_log_tick() {
        assert_eq!(R627IK_54537B_FORMAT, 0x5A_9E29);
        assert_eq!(R627IK_54537B_FORMAT_TEXT, b"root  %lX%lX\n");
        assert_eq!(R627IK_54537B_MODE, 0x5A_9E0C);
        assert_eq!(R627IK_54537B_MODE_TEXT, b"at\0");
        assert_eq!(R627IK_5C38B4_DUMP, [0; 7]);
        assert_eq!(R627IK_5C38B8_DUMP, [u32::MAX; 7]);
        assert_eq!(R627IK_9E6B18_DUMP, [0; 7]);
        assert_eq!(R627IK_9E6B1C_DUMP, [0; 7]);
        assert_eq!(0x9E6B18 - 0x9E6B14, 4);
        assert_eq!(0x9E6B1C - 0x9E6B14, 8);

        // Gate zero: nothing is logged and the counter stays untouched.
        let mut counter = -1i32;
        let mut log = Vec::new();
        assert_eq!(
            model_54537b(0, &mut counter, 0, 0x1234, true, &mut log),
            None
        );
        assert_eq!(counter, -1);
        assert!(log.is_empty());

        // 64-bit delta: high=1, low=0x10 formats as two uppercase %lX fields.
        let mut counter = 3i32;
        let mut log = Vec::new();
        assert_eq!(
            model_54537b(1, &mut counter, 0x10, 0x1_0000_0020, true, &mut log),
            Some("root  110\n".to_string())
        );
        assert_eq!(counter, 2);
        assert_eq!(
            log,
            vec![
                "fopen(eax=0x9e6a14, edx=\"at\")",
                "fprintf(\"root  110\\n\")",
                "fclose",
            ]
        );

        // fopen failure: no fprintf/fclose, but the tick counter still decrements.
        let mut counter = -1i32;
        let mut log = Vec::new();
        assert_eq!(
            model_54537b(1, &mut counter, 0x10, 0x1_0000_0020, false, &mut log),
            Some("root  110\n".to_string())
        );
        assert_eq!(counter, -2);
        assert_eq!(log, vec!["fopen(eax=0x9e6a14, edx=\"at\")"]);

        // Wrapped delta: both halves are 0xFFFFFFFF.
        let mut counter = 0;
        let mut log = Vec::new();
        assert_eq!(
            model_54537b(7, &mut counter, 1, 0, false, &mut log),
            Some("root  FFFFFFFFFFFFFFFF\n".to_string())
        );
        assert_eq!(counter, -1);
    }

    pub const R627IK_515390_NUM_FMT: &[u8] = b"%d\0";

    fn model_load_state(
        slot1: bool,
        a1: i32,
        has_a2: bool,
        tail_len: usize,
        field38: u32,
        log: &mut Vec<String>,
    ) -> (i32, Option<u8>, Option<u32>, Option<u32>) {
        log.push("memset(a3,0,0x54c)".to_string());
        let mut v6 = a1;
        let mut slot_flag = None;
        let mut cmd = None;
        let mut value = None;
        if v6 == 0 {
            if !has_a2 {
                v6 = if slot1 { -1 } else { -17 };
            } else if tail_len < 0xB {
                slot_flag = Some(if slot1 { 1 } else { 0 });
                log.push("memcpy(local, a2, 0x50c)".to_string());
                log.push("4e4fc0(0x8526b0, local)".to_string());
                value = Some(field38);
                let c = if slot1 { 0x1B } else { 0x18 };
                cmd = Some(c);
                log.push(format!("517360(eax={c:#x}, edx=0x85356c)"));
                if slot1 {
                    v6 = -17;
                }
            } else {
                v6 = if slot1 { -1 } else { 0 };
            }
        }
        log.push(format!("853568={v6}"));
        (v6, slot_flag, cmd, value)
    }

    #[test]
    fn r627ik_514930_load_state_slot0() {
        assert_eq!(R627IK_85356C_DUMP, [0; 7]);
        assert_eq!(R627IK_853568_DUMP, [0; 7]);
        assert_eq!(R627IK_8526B0_DUMP, [0; 7]);
        assert_eq!(0x54C, 1356);
        assert_eq!(0x50C, 1292);
        assert_eq!(0xB, 11);
        assert_eq!(-17i32 as u32, 0xFFFF_FFEF);
        assert_eq!(0x18, 24);

        // a1==0, strlen(a2+4)==10: copy 0x50C bytes, slot flag 0, cmd 0, a2+0x38.
        let mut log = Vec::new();
        let r = model_load_state(false, 0, true, 10, 0x1234_5678, &mut log);
        assert_eq!(r, (0, Some(0), Some(0x18), Some(0x1234_5678)));
        assert_eq!(
            log,
            vec![
                "memset(a3,0,0x54c)",
                "memcpy(local, a2, 0x50c)",
                "4e4fc0(0x8526b0, local)",
                "517360(eax=0x18, edx=0x85356c)",
                "853568=0",
            ]
        );
        // strlen >= 11: nothing copied, v6 stays 0, global 853568=0.
        let mut log = Vec::new();
        let r = model_load_state(false, 0, true, 11, 0x1234_5678, &mut log);
        assert_eq!(r, (0, None, None, None));
        assert_eq!(log, vec!["memset(a3,0,0x54c)", "853568=0"]);
        // a2==nullptr -> -17; a1!=0 -> pass through unchanged with only memset.
        let mut log = Vec::new();
        let r = model_load_state(false, 0, false, 0, 0, &mut log);
        assert_eq!(r, (-17, None, None, None));
        let mut log = Vec::new();
        let r = model_load_state(false, 9, true, 1, 0x55, &mut log);
        assert_eq!(r, (9, None, None, None));
        assert_eq!(log, vec!["memset(a3,0,0x54c)", "853568=9"]);
    }

    fn model_443c10(
        a1: u32,
        a2: u32,
        a3: i16,
        pred: bool,
        menu: u32,
        menu_head: u32,
        check: bool,
        ret4aca: i32,
        log: &mut Vec<String>,
    ) -> i32 {
        if a3 == 13 {
            if pred {
                log.push(format!("442ef0(eax={menu_head:#x})"));
            }
            if menu == 0x7C4B40 {
                log.push("53dc60(eax=0x8b0068,edx=0x8af960)".to_string());
                if check {
                    log.push("53dcd0(eax=0x8b0068,edx=0x8af960)".to_string());
                }
            } else if menu == 0x7C4B94 {
                log.push("53dc60(eax=0x8b0770,edx=0x8af960)".to_string());
                if check {
                    log.push("53dcd0(eax=0x8b0770,edx=0x8af960)".to_string());
                }
            }
        }
        log.push(format!("4aca70(eax={a1:#x},edx={a2:#x},ebx={a3})"));
        ret4aca
    }

    #[test]
    fn r627ik_443c10_event_dispatch() {
        assert_eq!(R627IK_661A0C_DUMP, [0; 7]);
        assert_eq!(R627IK_7C4B40_DUMP, [10; 7]);
        assert_eq!(R627IK_7C4B94_DUMP, [0; 7]);
        assert_eq!(13, 0xD);
        assert_eq!(0x8AF960, 9_107_808);
        assert_eq!(0x7C4B40, 8_145_728);
        assert_eq!(0x7C4B94, 8_145_812);
        assert_eq!(0x7C4B94 - 0x7C4B40, 0x54);

        // Default dump state: 661A0C is null, so no menu branch is taken.
        let mut log = Vec::new();
        assert_eq!(
            model_443c10(0x11, 0x22, 13, false, 0, 0, true, 99, &mut log),
            99
        );
        assert_eq!(log, vec!["4aca70(eax=0x11,edx=0x22,ebx=13)"]);

        // 443720(a2) true: 442EF0 receives *[661A0C].
        let mut log = Vec::new();
        assert_eq!(
            model_443c10(0xA, 0xB, 13, true, 0x7C4B40, 0x55AA, false, 7, &mut log),
            7
        );
        assert_eq!(
            log,
            vec![
                "442ef0(eax=0x55aa)",
                "53dc60(eax=0x8b0068,edx=0x8af960)",
                "4aca70(eax=0xa,edx=0xb,ebx=13)",
            ]
        );
        // Matching 7C4B40 and 53DC60 non-zero: 53DCD0 with object 0x8B0068.
        let mut log = Vec::new();
        model_443c10(1, 2, 13, false, 0x7C4B40, 0, true, 0, &mut log);
        assert_eq!(log.len(), 3);
        assert_eq!(log[1], "53dcd0(eax=0x8b0068,edx=0x8af960)");
        // Matching 7C4B94: object 0x8B0770. 53DC60 false: no 53DCD0.
        let mut log = Vec::new();
        model_443c10(1, 2, 13, false, 0x7C4B94, 0, false, 0, &mut log);
        assert_eq!(log[0], "53dc60(eax=0x8b0770,edx=0x8af960)");
        assert_eq!(log.len(), 2);
        let mut log = Vec::new();
        model_443c10(1, 2, 13, false, 0x7C4B94, 0, true, 0, &mut log);
        assert_eq!(log[1], "53dcd0(eax=0x8b0770,edx=0x8af960)");
        // a3 != 13: predicate/menu block skipped, 4ACA70 still called with ebx=a3.
        let mut log = Vec::new();
        model_443c10(1, 2, 12, true, 0x7C4B40, 0x77, true, 3, &mut log);
        assert_eq!(log, vec!["4aca70(eax=0x1,edx=0x2,ebx=12)"]);
    }

    #[derive(Debug, PartialEq)]
    struct WorkerState {
        f4: u32,
        f7: u32,
        f42: u32,
        f44: u32,
        f41: u32,
        refcnt: u32,
        ret24: i32,
    }

    fn model_571670(
        s: &mut WorkerState,
        call_5571d0: Option<i32>,
        drain_5467e0: &mut dyn FnMut(&mut WorkerState) -> bool,
        log: &mut Vec<String>,
    ) -> i32 {
        let mut edx: i32 = 1;
        if s.f4 == 0 {
            return edx;
        }
        if s.f7 != 0 || s.f42 != 0 {
            let r = call_5571d0.unwrap_or(0);
            log.push(format!("5571d0->{r}"));
            edx = r;
        }
        let v3 = s.f44;
        s.f41 = 0;
        if v3 != 0 {
            loop {
                if drain_5467e0(s) {
                    log.push("54a790".to_string());
                } else {
                    log.push("546790(0)".to_string());
                }
                if s.f44 == 0 {
                    break;
                }
            }
        }
        log.push(format!("vtable+0x20(eax={})", s.f4));
        let v4 = s.refcnt;
        s.f4 = 0;
        s.refcnt = v4.wrapping_sub(1);
        if v4 != 1 {
            return edx;
        }
        log.push("EnterCriticalSection(5c3a24)".to_string());
        log.push("556320(571590)".to_string());
        log.push("LeaveCriticalSection(5c3a24)".to_string());
        log.push("vtable+0x18".to_string());
        s.ret24
    }

    #[test]
    fn r627ik_571670_worker_release() {
        assert_eq!(R627IK_5C7640_DUMP, [0; 7]);
        assert_eq!(R627IK_5C3A24_DUMP[6], 0x001F_0FE0);
        assert_eq!(0x10, 16);
        assert_eq!(0x1C, 28);
        assert_eq!(0xA8, 168);
        assert_eq!(0xB0, 176);
        assert_eq!(0xA4, 164);
        assert_eq!(0x20, 32);
        assert_eq!(0x18, 24);

        // a1[4]==0: immediate 1, no calls, counter untouched.
        let mut s = WorkerState {
            f4: 0,
            f7: 1,
            f42: 1,
            f44: 2,
            f41: 1,
            refcnt: 5,
            ret24: 9,
        };
        let mut log = Vec::new();
        assert_eq!(model_571670(&mut s, Some(-8), &mut |_| true, &mut log), 1);
        assert!(log.is_empty());
        assert_eq!(s.refcnt, 5);

        // Normal path, old refcount 2: drain queue once (5467E0 true -> 54A790),
        // clear +0xA4, call vtable+0x20 with the old handle, decrement, return 1.
        let mut s = WorkerState {
            f4: 0x55,
            f7: 0,
            f42: 0,
            f44: 1,
            f41: 1,
            refcnt: 2,
            ret24: 9,
        };
        let mut log = Vec::new();
        assert_eq!(
            model_571670(
                &mut s,
                None,
                &mut |w| {
                    w.f44 = 0;
                    true
                },
                &mut log
            ),
            1
        );
        assert_eq!(s.f4, 0);
        assert_eq!(s.f41, 0);
        assert_eq!(s.refcnt, 1);
        assert_eq!(log, vec!["54a790", "vtable+0x20(eax=85)"]);

        // 5571D0 is called when f7 or f42 is non-zero; its result is returned if
        // the old refcount is not 1. Drain alternates 5467E0 true/false.
        let mut s = WorkerState {
            f4: 0x55,
            f7: 1,
            f42: 0,
            f44: 2,
            f41: 1,
            refcnt: 3,
            ret24: 9,
        };
        let mut log = Vec::new();
        let mut calls = 0;
        assert_eq!(
            model_571670(
                &mut s,
                Some(-8),
                &mut |w| {
                    calls += 1;
                    w.f44 -= 1;
                    calls % 2 == 1
                },
                &mut log
            ),
            -8
        );
        assert_eq!(
            log,
            vec!["5571d0->-8", "54a790", "546790(0)", "vtable+0x20(eax=85)",]
        );
        assert_eq!(s.refcnt, 2);

        // f42 triggers 5571D0 too. Old refcount 1: run the CS block and return
        // vtable+0x18's result.
        let mut s = WorkerState {
            f4: 0x55,
            f7: 0,
            f42: 1,
            f44: 0,
            f41: 1,
            refcnt: 1,
            ret24: -7,
        };
        let mut log = Vec::new();
        assert_eq!(model_571670(&mut s, Some(0), &mut |_| true, &mut log), -7);
        assert_eq!(s.refcnt, 0);
        assert_eq!(
            log,
            vec![
                "5571d0->0",
                "vtable+0x20(eax=85)",
                "EnterCriticalSection(5c3a24)",
                "556320(571590)",
                "LeaveCriticalSection(5c3a24)",
                "vtable+0x18",
            ]
        );
        // Without f7/f42, when old refcount is 1, return vtable+0x18 result.
        let mut s = WorkerState {
            f4: 0x55,
            f7: 0,
            f42: 0,
            f44: 0,
            f41: 0,
            refcnt: 1,
            ret24: 42,
        };
        let mut log = Vec::new();
        assert_eq!(model_571670(&mut s, None, &mut |_| true, &mut log), 42);
        assert_eq!(log.last().unwrap(), "vtable+0x18");
    }

    fn model_486c20(v: f32, targets: &[u32; 5], log: &mut Vec<String>) -> (i32, u8) {
        let q = (v * 100.0_f32).trunc() as i32;
        log.push(format!("7c3ecc={q}"));
        let b = (v * 128.0_f32 + 127.0_f32).trunc() as u8;
        for t in targets {
            log.push(format!("4bcbe0(eax={t:#x},edx={b:#x},ebx=1)"));
        }
        (q, b)
    }

    #[test]
    fn r627ik_486c20_scale_and_push() {
        assert_eq!(R627IK_7C3ECC_DUMP, [0x4B; 7]);
        assert_eq!(R627IK_5963D4_BITS, [0x42C8_0000; 7]);
        assert_eq!(R627IK_5963D8_BITS, [0x4300_0000; 7]);
        assert_eq!(R627IK_5963DC_BITS, [0x42FE_0000; 7]);
        assert_eq!(f32::from_bits(R627IK_5963D4_BITS[0]), 100.0);
        assert_eq!(f32::from_bits(R627IK_5963D8_BITS[0]), 128.0);
        assert_eq!(f32::from_bits(R627IK_5963DC_BITS[0]), 127.0);
        assert_eq!(R627IK_5963D8_BITS[0] - R627IK_5963D4_BITS[0], 0x380000);

        let targets: [[u32; 5]; 7] = std::array::from_fn(|i| {
            [
                R627IK_5B7670_DUMP[i],
                R627IK_5B768C_DUMP[i],
                R627IK_5B76A8_DUMP[i],
                R627IK_5B76C4_DUMP[i],
                R627IK_5B76E0_DUMP[i],
            ]
        });
        assert_eq!(
            targets[0],
            [0x6949AC, 0x694AC4, 0x694BDC, 0x694CF4, 0x694E0C]
        );
        for i in [0usize, 1, 2, 3, 4, 6] {
            assert_eq!(targets[i], targets[0]);
        }
        for (i, t) in targets[5].iter().enumerate() {
            assert_eq!(*t - targets[0][i], 0x34800);
        }
        assert_eq!(targets[5][0], 0x6C91AC);
        assert_ne!(targets[5], targets[0]);

        // v=0.75: first store is 75, the dumped 7C3ECC value (0x4B); second is 223.
        let mut log = Vec::new();
        assert_eq!(model_486c20(0.75, &targets[0], &mut log), (75, 223));
        assert_eq!(75, R627IK_7C3ECC_DUMP[0] as i32);
        assert_eq!(log[0], "7c3ecc=75");
        assert_eq!(log.len(), 6);
        assert_eq!(log[1], "4bcbe0(eax=0x6949ac,edx=0xdf,ebx=1)");
        assert_eq!(log[5], "4bcbe0(eax=0x694e0c,edx=0xdf,ebx=1)");

        // The 0x546C28 helper is trunc, not round: 0.999 -> 99 and 254, not 100/255.
        let mut log = Vec::new();
        assert_eq!(model_486c20(0.999, &targets[0], &mut log), (99, 254));
        assert_eq!(log[0], "7c3ecc=99");
        assert_eq!(log[1], "4bcbe0(eax=0x6949ac,edx=0xfe,ebx=1)");
        // Negative: trunc toward zero for both stores.
        let mut log = Vec::new();
        assert_eq!(model_486c20(-0.75, &targets[5], &mut log), (-75, 31));
        assert_eq!(log[1], "4bcbe0(eax=0x6c91ac,edx=0x1f,ebx=1)");
        assert_eq!(log[5], "4bcbe0(eax=0x6c960c,edx=0x1f,ebx=1)");
    }

    fn model_4ec460(
        records: &mut Vec<[u32; 4]>,
        count_dwords: &mut i32,
        key: (u32, u32, u32, u32),
        log: &mut Vec<String>,
    ) -> i64 {
        let mut i: i32 = 0;
        while i < *count_dwords {
            let idx = (i / 4) as usize;
            let r = records[idx];
            if r == [key.0, key.1, key.2, key.3] {
                let len = (*count_dwords - i) * 4 - 16;
                log.push(format!(
                    "548660(dst=base+{},src=base+{},len={len})",
                    4 * i,
                    4 * i + 16
                ));
                records.remove(idx);
                *count_dwords -= 4;
                return 0x0100_0000; // stand-in for the a1 pointer return
            }
            i += 4;
        }
        i as i64
    }

    #[test]
    fn r627ik_4ec460_find_remove_record() {
        assert_eq!(131088, 0x20010);
        assert_eq!(131092, 0x20014);
        assert_eq!(131096, 0x20018);
        assert_eq!(131100, 0x2001C);
        assert_eq!(131100 - 131088, 12);
        assert_eq!(13, 0xD);

        let base: Vec<[u32; 4]> = vec![
            [1, 2, 3, 4],
            [5, 6, 7, 8],
            [9, 10, 11, 12],
            [13, 14, 15, 16],
        ];

        // Compare order is (a2=slot0, a4=slot1, a3=slot2, a5=slot3).
        let mut records = base.clone();
        let mut count = 16i32;
        let mut log = Vec::new();
        assert_eq!(
            model_4ec460(&mut records, &mut count, (5, 6, 7, 8), &mut log),
            0x0100_0000
        );
        assert_eq!(count, 12);
        assert_eq!(log, vec!["548660(dst=base+16,src=base+32,len=32)"]);
        assert_eq!(records[1], [9, 10, 11, 12]);
        assert_eq!(records.len(), 3);

        // No match: return the loop index (which equals count when count%4==0).
        let mut records = base.clone();
        let mut count = 16i32;
        let mut log = Vec::new();
        assert_eq!(
            model_4ec460(&mut records, &mut count, (5, 6, 8, 7), &mut log),
            16
        );
        assert_eq!(count, 16);
        assert!(log.is_empty());

        // First record: remaining bytes = 4*(16-0)-16 = 48.
        let mut records = base.clone();
        let mut count = 16i32;
        let mut log = Vec::new();
        assert_eq!(
            model_4ec460(&mut records, &mut count, (1, 2, 3, 4), &mut log),
            0x0100_0000
        );
        assert_eq!(log, vec!["548660(dst=base+0,src=base+16,len=48)"]);
        assert_eq!(records[0], [5, 6, 7, 8]);
        assert_eq!(count, 12);

        // Last record: zero bytes remain to move; count still drops by 4.
        let mut records = base.clone();
        let mut count = 16i32;
        let mut log = Vec::new();
        assert_eq!(
            model_4ec460(&mut records, &mut count, (13, 14, 15, 16), &mut log),
            0x0100_0000
        );
        assert_eq!(log, vec!["548660(dst=base+48,src=base+64,len=0)"]);
        assert_eq!(count, 12);

        // count<=0: returns 0 without touching anything.
        let mut records: Vec<[u32; 4]> = vec![];
        let mut count = 0i32;
        let mut log = Vec::new();
        assert_eq!(
            model_4ec460(&mut records, &mut count, (0, 0, 0, 0), &mut log),
            0
        );
        // Count not divisible by 4: loop exits with i=4 (> count=3).
        let mut records = vec![[1, 1, 1, 1]];
        let mut count = 3i32;
        let mut log = Vec::new();
        assert_eq!(
            model_4ec460(&mut records, &mut count, (2, 2, 2, 2), &mut log),
            4
        );
    }

    #[derive(Debug, PartialEq)]
    struct StreamState {
        a1_3: u32,
        a1_4c: i32,
        a1_id: u32,
        v2_ptr: u32,
        v2_4: u32,
        v2_b0: u32,
        count: u32,
        cs: u32,
        a1_14_18: [u32; 5],
        table: Vec<[u32; 8]>,
    }

    fn model_5577b0(s: &mut StreamState, a2: u32, log: &mut Vec<String>) -> i32 {
        s.a1_3 = a2;
        if s.v2_4 == 0 {
            s.a1_4c = 0;
            return 0;
        }
        log.push(format!(
            "vtable+0x58(eax={:#x},edx=a1+0x38,ecx=0,ebx=0x3d)",
            s.v2_4
        ));
        if s.cs == 0 {
            log.push("555490".to_string());
            s.cs = 0x00C5_0000;
        }
        log.push("EnterCriticalSection(5c579c)".to_string());
        let idx = s.count;
        log.push(format!("slot_offset={:#x}", 32 * idx));
        let mut rec = [0u32; 8];
        rec[0] = s.a1_id;
        rec[1] = s.v2_ptr;
        rec[2..7].copy_from_slice(&s.a1_14_18);
        s.table.push(rec);
        s.count += 1;
        s.v2_b0 += 1;
        s.a1_4c = -1;
        log.push("LeaveCriticalSection(5c579c)".to_string());
        s.a1_4c
    }

    #[test]
    fn r627ik_5577b0_register_stream_slot() {
        assert_eq!(R627IK_5C579C_DUMP, [0; 7]);
        assert_eq!(R627IK_5C57A0_DUMP, [0; 7]);
        assert_eq!(R627IK_9EC390_DUMP, [0; 7]);
        assert_eq!(R627IK_9EC398_DUMP, [0; 7]);
        assert_eq!(32, 0x20);
        assert_eq!(0x3D, 61);
        assert_eq!(0x58, 88);
        assert_eq!(0x4C, 76);
        assert_eq!(0x50, 80);
        assert_eq!(0xB0, 176);

        let base = || StreamState {
            a1_3: 0,
            a1_4c: 77,
            a1_id: 0xA100_0000,
            v2_ptr: 0xB200_0000,
            v2_4: 0x1234,
            v2_b0: 0,
            count: 0,
            cs: 0,
            a1_14_18: [0x11, 0x22, 0x33, 0x44, 0x55],
            table: Vec::new(),
        };

        // First registration at index 0: allocate CS, fill record, return -1.
        let mut s = base();
        let mut log = Vec::new();
        assert_eq!(model_5577b0(&mut s, 0xCAFE, &mut log), -1);
        assert_eq!(s.a1_3, 0xCAFE);
        assert_eq!(s.a1_4c, -1);
        assert_eq!(s.v2_b0, 1);
        assert_eq!(s.count, 1);
        assert_eq!(s.table.len(), 1);
        assert_eq!(
            s.table[0],
            [0xA100_0000, 0xB200_0000, 0x11, 0x22, 0x33, 0x44, 0x55, 0]
        );
        assert_eq!(
            log,
            vec![
                "vtable+0x58(eax=0x1234,edx=a1+0x38,ecx=0,ebx=0x3d)",
                "555490",
                "EnterCriticalSection(5c579c)",
                "slot_offset=0x0",
                "LeaveCriticalSection(5c579c)",
            ]
        );

        // Existing CS and count=3: no 555490 call, slot offset 32*3=96.
        let mut s = base();
        s.count = 3;
        s.cs = 0x00C5_0000;
        s.table = vec![[0u32; 8]; 3];
        let mut log = Vec::new();
        assert_eq!(model_5577b0(&mut s, 9, &mut log), -1);
        assert_eq!(s.count, 4);
        assert_eq!(s.table.len(), 4);
        assert_eq!(s.table[3][0], 0xA100_0000);
        assert_eq!(s.v2_b0, 1);
        assert!(!log.iter().any(|s| s == "555490"));
        assert!(log.iter().any(|s| s == "slot_offset=0x60"));

        // v2[4]==0: return 0, no vtable call, no table write, CS untouched.
        let mut s = base();
        s.v2_4 = 0;
        s.cs = 0x99;
        s.count = 2;
        let mut log = Vec::new();
        assert_eq!(model_5577b0(&mut s, 0xEE, &mut log), 0);
        assert_eq!(s.a1_4c, 0);
        assert_eq!(s.a1_3, 0xEE);
        assert!(log.is_empty());
        assert_eq!(s.count, 2);
        assert!(s.table.is_empty());
    }

    #[derive(Debug, PartialEq)]
    struct CellCall {
        eax_kind: &'static str,
        edx: i32,
        ebx: i32,
        color: u32,
    }

    fn model_4653e0(
        a1: u32,
        a2: i32,
        a3: i32,
        second_ret: i32,
        calls: &mut Vec<CellCall>,
        log: &mut Vec<String>,
    ) -> i32 {
        let q = a3 / 15;
        let r = a3 - 19 * q;
        let x = 20 * r + 0x4C;
        let y0 = 260 * q + 0x1A;
        let y1 = 260 * q + 0x62;
        calls.push(CellCall {
            eax_kind: "a1",
            edx: y0,
            ebx: x,
            color: 0xFF5A_BEFF,
        });
        let eax_kind = if a2 != 0 {
            log.push(format!("530080({a2:#x})->buf"));
            "buf"
        } else {
            "0x593ecb"
        };
        calls.push(CellCall {
            eax_kind,
            edx: y1,
            ebx: x,
            color: 0xFF34_F9D5,
        });
        let _ = a1;
        second_ret
    }

    #[test]
    fn r627ik_4653e0_text_grid_cells() {
        assert_eq!(0xFF5A_BEFFu32 as i32, -10_830_081);
        assert_eq!(0xFF34_F9D5u32 as i32, -13_305_387);
        assert_eq!(0x593ECB, 5_848_779);
        assert_eq!(0x4C, 76);
        assert_eq!(0x1A, 26);
        assert_eq!(0x62, 98);
        assert_eq!(0x62 - 0x1A, 72);
        assert_eq!(19 * 15, 285);
        assert_eq!(260, 65 * 4);

        // a3=0 -> q=0,r=0: x=76, y=26 and y=98; default literal buffer.
        let mut calls = Vec::new();
        let mut log = Vec::new();
        assert_eq!(model_4653e0(0xAA, 0, 0, 321, &mut calls, &mut log), 321);
        assert_eq!(
            calls,
            vec![
                CellCall {
                    eax_kind: "a1",
                    edx: 26,
                    ebx: 76,
                    color: 0xFF5A_BEFF
                },
                CellCall {
                    eax_kind: "0x593ecb",
                    edx: 98,
                    ebx: 76,
                    color: 0xFF34_F9D5
                },
            ]
        );
        assert!(log.is_empty());

        // a3=15 -> q=1, r=15-19*1=-4: x=20*-4+76=-4, y=260+26=286 and 358.
        let mut calls = Vec::new();
        let mut log = Vec::new();
        model_4653e0(0xAA, 0x1234, 15, 5, &mut calls, &mut log);
        assert_eq!(
            calls[0],
            CellCall {
                eax_kind: "a1",
                edx: 286,
                ebx: -4,
                color: 0xFF5A_BEFF
            }
        );
        assert_eq!(
            calls[1],
            CellCall {
                eax_kind: "buf",
                edx: 358,
                ebx: -4,
                color: 0xFF34_F9D5
            }
        );
        assert_eq!(log, vec!["530080(0x1234)->buf"]);

        // a3=-1: trunc(-1/15)=0, r=-1 -> x=56.
        let mut calls = Vec::new();
        let mut log = Vec::new();
        model_4653e0(1, 0, -1, 0, &mut calls, &mut log);
        assert_eq!((calls[0].edx, calls[0].ebx), (26, 56));
        // a3=30 -> q=2, r=30-38=-8 -> x=-84, y=546 and 618.
        let mut calls = Vec::new();
        let mut log = Vec::new();
        model_4653e0(1, 0, 30, 0, &mut calls, &mut log);
        assert_eq!((calls[0].edx, calls[0].ebx), (546, -84));
        assert_eq!((calls[1].edx, calls[1].ebx), (618, -84));
    }

    fn model_495140(
        a1: u32,
        slot: i32,
        arr58: &[u32; 8],
        arr38: &[u32; 8],
        out: &mut Option<u8>,
        log: &mut Vec<String>,
    ) -> u32 {
        if a1 == 1 {
            if slot < 0 {
                *out = Some(0);
                2
            } else if arr58[slot as usize] == 0 {
                *out = Some(1);
                arr38[slot as usize]
            } else {
                log.push(format!(
                    "4950d0(eax={:#x},edx={:#x})",
                    arr58[slot as usize], arr38[slot as usize]
                ));
                *out = Some(0);
                2
            }
        } else if a1 == 3 {
            *out = Some(1);
            2
        } else {
            0
        }
    }

    #[test]
    fn r627ik_495140_request_slot_resolve() {
        assert!(R627IK_729D58_DUMP.iter().all(|r| *r == [0u32; 8]));
        assert!(R627IK_729D38_DUMP.iter().all(|r| *r == [0u32; 8]));
        assert_eq!(0x729D38, 7_511_352);
        assert_eq!(0x729D58 - 0x729D38, 0x20);

        let arr58 = [0u32; 8];
        let mut arr38 = [0u32; 8];
        arr38[2] = 0xCAFE;
        // Present generation (arr58[2]==0): out=1, return payload arr38[2].
        let mut out = None;
        let mut log = Vec::new();
        assert_eq!(
            model_495140(1, 2, &arr58, &arr38, &mut out, &mut log),
            0xCAFE
        );
        assert_eq!(out, Some(1));
        assert!(log.is_empty());
        // Another empty slot also works (table is zero-initialised in all dumps).
        let mut out = None;
        assert_eq!(model_495140(1, 7, &arr58, &arr38, &mut out, &mut log), 0);
        assert_eq!(out, Some(1));

        // Busy generation: call 4950D0(busy, payload), out=0, return 2.
        let mut arr58 = arr58;
        arr58[2] = 0x99;
        let mut out = None;
        assert_eq!(model_495140(1, 2, &arr58, &arr38, &mut out, &mut log), 2);
        assert_eq!(out, Some(0));
        assert_eq!(log, vec!["4950d0(eax=0x99,edx=0xcafe)"]);

        // Negative index: out=0, return 2, no array access/log.
        let mut out = None;
        let mut log = Vec::new();
        assert_eq!(model_495140(1, -1, &arr58, &arr38, &mut out, &mut log), 2);
        assert_eq!(out, Some(0));
        assert!(log.is_empty());
        // a1==3: out=1 return 2. a1==0/2/4: return 0, out untouched.
        let mut out = None;
        assert_eq!(model_495140(3, 0, &arr58, &arr38, &mut out, &mut log), 2);
        assert_eq!(out, Some(1));
        for a1 in [0u32, 2, 4] {
            let mut out = Some(5u8);
            assert_eq!(model_495140(a1, 0, &arr58, &arr38, &mut out, &mut log), 0);
            assert_eq!(out, Some(5));
        }
    }

    fn model_53ac90(mode: u32, events: &[u32], log: &mut Vec<String>) -> usize {
        log.push("547c8c(eax=0x8af558,edx=0x404,ebx=0)".to_string());
        log.push("4e5630(eax=0x8af090,edx=0,ecx=0,ebx=0x53c2f0)".to_string());
        let mut n = 0usize;
        if mode == 2 {
            for i in 0..256 {
                let v = events.get(i).copied().unwrap_or(0);
                if v == 0 {
                    break;
                }
                log.push(format!("[0x825fbc]({v:#x})"));
                n += 1;
            }
        } else {
            for j in 0..8 {
                let v = events.get(j).copied().unwrap_or(0);
                if v == 0 {
                    break;
                }
                log.push(format!("4f2160(eax={v:#x})"));
                n += 1;
            }
        }
        n
    }

    #[test]
    fn r627ik_53ac90_reset_and_fanout() {
        assert_eq!(R627IK_8AF08C_DUMP, [0x008A_F088; 7]);
        assert_eq!(R627IK_8AF090_DUMP[0], 0x091F_B188);
        assert_eq!(R627IK_8AF090_DUMP[5], 0x0686_B188);
        assert_eq!(R627IK_8AF094_DUMP, [6; 7]);
        assert_eq!(R627IK_82651C_DUMP, [0; 7]);
        assert!(R627IK_8AF55C_DUMP.iter().all(|r| *r == [0u32; 16]));
        assert_eq!(0x404, 1028);
        assert_eq!(0x8AF55C - 0x8AF558, 4);
        assert_eq!(72 * 4, 288);

        let events = [0x10u32, 0x20, 0x30, 0, 0x40];
        // mode==2: 256-slot list, indirect pointer at 0x825FBC.
        let mut log = Vec::new();
        assert_eq!(model_53ac90(2, &events, &mut log), 3);
        assert_eq!(log[2], "[0x825fbc](0x10)");
        assert_eq!(log[4], "[0x825fbc](0x30)");
        assert_eq!(log.len(), 2 + 3);
        // Any other mode: 8-slot list through 0x4F2160(value in eax).
        let mut log = Vec::new();
        assert_eq!(model_53ac90(0, &events, &mut log), 3);
        assert_eq!(log[2], "4f2160(eax=0x10)");
        assert_eq!(log[4], "4f2160(eax=0x30)");
        // An empty list (as dumped after memset: all 8AF55C dwords zero) calls nothing.
        let mut log = Vec::new();
        assert_eq!(model_53ac90(2, &[], &mut log), 0);
        assert_eq!(model_53ac90(1, &[0, 0x10], &mut log), 0);
        // Caps: 256 for mode 2, 8 otherwise.
        let full = [7u32; 256];
        let mut log = Vec::new();
        assert_eq!(model_53ac90(2, &full, &mut log), 256);
        assert_eq!(model_53ac90(1, &full, &mut log), 8);
    }

    fn model_443b40(
        a1: u32,
        a2: u32,
        a3: i16,
        pred: bool,
        menu: u32,
        menu_head: u32,
        check: bool,
        ret4aca: i32,
        ret443a: i32,
        log: &mut Vec<String>,
    ) -> i32 {
        if a3 == 13 {
            if pred {
                log.push(format!("442ef0(eax={menu_head:#x})"));
            }
            if menu == 0x7C4B40 {
                log.push("53dc60(eax=0x8b0068,edx=0x8af960)".to_string());
                if check {
                    log.push("443a00".to_string());
                    let _ = ret443a;
                }
            } else if menu == 0x7C4B94 {
                log.push("53dc60(eax=0x8b0770,edx=0x8af960)".to_string());
                if check {
                    log.push("443a00".to_string());
                }
            }
        }
        log.push(format!("4aca70(eax={a1:#x},edx={a2:#x},ebx={a3})"));
        ret4aca
    }

    #[test]
    fn r627ik_443b40_event_dispatch_menu() {
        assert_eq!(R627IK_661A0C_DUMP, [0; 7]);
        assert_eq!(R627IK_7C4B40_DUMP, [10; 7]);
        assert_eq!(R627IK_7C4B94_DUMP, [0; 7]);

        let mut log = Vec::new();
        assert_eq!(
            model_443b40(0x10, 0x20, 13, false, 0x7C4B40, 0x99, false, 11, 777, &mut log),
            11
        );
        assert_eq!(
            log,
            vec![
                "53dc60(eax=0x8b0068,edx=0x8af960)",
                "4aca70(eax=0x10,edx=0x20,ebx=13)",
            ]
        );
        // 443A00 is invoked only when 53DC60 is non-zero; its result is stored
        // but not returned. The return is always 4ACA70's result.
        let mut log = Vec::new();
        assert_eq!(
            model_443b40(0x10, 0x20, 13, true, 0x7C4B40, 0x99, true, 12, 777, &mut log),
            12
        );
        assert_eq!(
            log,
            vec![
                "442ef0(eax=0x99)",
                "53dc60(eax=0x8b0068,edx=0x8af960)",
                "443a00",
                "4aca70(eax=0x10,edx=0x20,ebx=13)",
            ]
        );
        let mut log = Vec::new();
        model_443b40(1, 2, 13, false, 0x7C4B94, 0, true, 1, 0, &mut log);
        assert_eq!(log[0], "53dc60(eax=0x8b0770,edx=0x8af960)");
        assert_eq!(log[1], "443a00");
        // Non-matching menu pointer: only 4ACA70. a3 != 13: only 4ACA70.
        let mut log = Vec::new();
        model_443b40(1, 2, 13, true, 0, 0x99, true, 1, 0, &mut log);
        assert_eq!(
            log,
            vec!["442ef0(eax=0x99)", "4aca70(eax=0x1,edx=0x2,ebx=13)",]
        );
        let mut log = Vec::new();
        model_443b40(1, 2, 12, true, 0x7C4B40, 0x99, true, 1, 0, &mut log);
        assert_eq!(log, vec!["4aca70(eax=0x1,edx=0x2,ebx=12)"]);
    }

    #[test]
    fn r627ik_5149f0_load_state_slot1() {
        assert_eq!(R627IK_85356C_DUMP, [0; 7]);
        assert_eq!(R627IK_853568_DUMP, [0; 7]);
        assert_eq!(0x1B, 27);
        assert_eq!(0x1B - 0x18, 3);
        assert_eq!(-17i32 as u32, 0xFFFF_FFEF);
        assert_eq!(-1i32 as u32, 0xFFFF_FFFF);

        // Short record (strlen(a2+4)=10): local[0x50C]=1, cmd 27, final v6=-17.
        let mut log = Vec::new();
        let r = model_load_state(true, 0, true, 10, 0x1234_5678, &mut log);
        assert_eq!(r, (-17, Some(1), Some(0x1B), Some(0x1234_5678)));
        assert_eq!(
            log,
            vec![
                "memset(a3,0,0x54c)",
                "memcpy(local, a2, 0x50c)",
                "4e4fc0(0x8526b0, local)",
                "517360(eax=0x1b, edx=0x85356c)",
                "853568=-17",
            ]
        );
        // a2==nullptr or strlen>=11: v6=-1, nothing copied.
        let mut log = Vec::new();
        let r = model_load_state(true, 0, false, 0, 0, &mut log);
        assert_eq!(r, (-1, None, None, None));
        assert_eq!(log, vec!["memset(a3,0,0x54c)", "853568=-1"]);
        let mut log = Vec::new();
        let r = model_load_state(true, 0, true, 11, 1, &mut log);
        assert_eq!(r, (-1, None, None, None));
        assert_eq!(log, vec!["memset(a3,0,0x54c)", "853568=-1"]);
        // a1!=0: pass-through, only memset + global store.
        let mut log = Vec::new();
        let r = model_load_state(true, 5, true, 1, 7, &mut log);
        assert_eq!(r, (5, None, None, None));
        assert_eq!(log, vec!["memset(a3,0,0x54c)", "853568=5"]);
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    struct PoolItem {
        state10: u32,
        child1c: u32,
        child18: u32,
    }

    struct PoolState {
        q70: Vec<PoolItem>,
        q38: Vec<PoolItem>,
        q54: Vec<PoolItem>,
        q1c: Vec<u32>,
        self14: u32,
        freed: Vec<u32>,
    }

    fn model_554320(st: &mut PoolState, push_ret: i32, log: &mut Vec<String>) -> i32 {
        if let Some(mut item) = st.q70.pop() {
            if (item.state10 == 1 || item.state10 == 2) && item.child1c != 0 {
                log.push(format!("545b30({:#x})", item.child1c));
                st.freed.push(item.child1c);
                item.child1c = 0;
            }
            log.push("56df30(queue_9e9510+0x1c, item)".to_string());
            st.q1c.push(1);
            return push_ret;
        }
        log.push("553c40()".to_string());
        let mut popped = st.q38.pop();
        if popped.is_none() {
            popped = st.q54.pop();
        }
        let Some(mut item) = popped else {
            return 0;
        };
        let f = item.child18;
        if f != 0 && f != st.self14 {
            log.push(format!("545b30({f:#x})"));
            st.freed.push(f);
        }
        item.child18 = 0;
        log.push("56df30(queue_9e9510+0x1c, item)".to_string());
        st.q1c.push(1);
        push_ret
    }

    #[test]
    fn r627ik_554320_pool_pop_release() {
        assert_eq!(R627IK_9E9510_DUMP[0], 0x052E_E0B0);
        assert_eq!(R627IK_9E9510_DUMP[6], 0x028D_E0B0);
        assert_eq!(0x14, 20);
        assert_eq!(0x1C, 28);
        assert_eq!(0x70, 112);
        assert_eq!(0x38, 56);
        assert_eq!(0x54, 84);
        assert_eq!(0x553C20, 5_585_952);

        let mk = || PoolState {
            q70: Vec::new(),
            q38: Vec::new(),
            q54: Vec::new(),
            q1c: Vec::new(),
            self14: 0x55,
            freed: Vec::new(),
        };

        // First queue hit with state 1 and non-zero child: free child, zero +0x1C,
        // push to queue+0x1C, return 56DF30's value. Queue +0x38 is not consulted.
        for state in [1u32, 2u32] {
            let mut st = mk();
            st.q70.push(PoolItem {
                state10: state,
                child1c: 0xABC,
                child18: 0,
            });
            st.q38.push(PoolItem {
                state10: 0,
                child1c: 0,
                child18: 0x999,
            });
            let mut log = Vec::new();
            assert_eq!(model_554320(&mut st, 0x77, &mut log), 0x77);
            assert_eq!(st.freed, vec![0xABC]);
            assert_eq!(st.q70.len(), 0);
            assert_eq!(st.q38.len(), 1);
            assert_eq!(st.q1c.len(), 1);
            assert_eq!(
                log,
                vec!["545b30(0xabc)", "56df30(queue_9e9510+0x1c, item)"]
            );
        }

        // State outside {1,2}: no free, child stays; still popped and pushed.
        let mut st = mk();
        st.q70.push(PoolItem {
            state10: 3,
            child1c: 0xABC,
            child18: 0,
        });
        let mut log = Vec::new();
        assert_eq!(model_554320(&mut st, 0x77, &mut log), 0x77);
        assert!(st.freed.is_empty());
        assert_eq!(st.q1c.len(), 1);
        assert_eq!(log, vec!["56df30(queue_9e9510+0x1c, item)"]);
        // State 1 but child 0: no free call.
        let mut st = mk();
        st.q70.push(PoolItem {
            state10: 1,
            child1c: 0,
            child18: 0,
        });
        let mut log = Vec::new();
        assert_eq!(model_554320(&mut st, 0x77, &mut log), 0x77);
        assert!(st.freed.is_empty());

        // First queue empty: call 553C40, pop queue+0x38; free +0x18 when non-zero
        // and different from [[9E9510]+0x14]; always clear +0x18.
        let mut st = mk();
        st.q38.push(PoolItem {
            state10: 0,
            child1c: 0,
            child18: 0xDEF,
        });
        st.q54.push(PoolItem {
            state10: 0,
            child1c: 0,
            child18: 0x111,
        });
        let mut log = Vec::new();
        assert_eq!(model_554320(&mut st, 0x88, &mut log), 0x88);
        assert_eq!(st.freed, vec![0xDEF]);
        assert_eq!(st.q54.len(), 1);
        assert_eq!(
            log,
            vec![
                "553c40()",
                "545b30(0xdef)",
                "56df30(queue_9e9510+0x1c, item)"
            ]
        );
        // child18 == self14: not freed. child18 == 0: not freed.
        for child in [0x55u32, 0] {
            let mut st = mk();
            st.q38.push(PoolItem {
                state10: 0,
                child1c: 0,
                child18: child,
            });
            let mut log = Vec::new();
            assert_eq!(model_554320(&mut st, 0x88, &mut log), 0x88);
            assert!(st.freed.is_empty());
            assert_eq!(log.len(), 2);
        }

        // Queue +0x38 empty: fall back to +0x54.
        let mut st = mk();
        st.q54.push(PoolItem {
            state10: 0,
            child1c: 0,
            child18: 0x111,
        });
        let mut log = Vec::new();
        assert_eq!(model_554320(&mut st, 0x88, &mut log), 0x88);
        assert_eq!(st.freed, vec![0x111]);
        assert_eq!(st.q54.len(), 0);
        // All queues empty: only 553C40, return 0, no push.
        let mut st = mk();
        let mut log = Vec::new();
        assert_eq!(model_554320(&mut st, 0x88, &mut log), 0);
        assert_eq!(log, vec!["553c40()"]);
        assert!(st.q1c.is_empty());
    }

    fn model_47cf40(
        gate: bool,
        idx: u32,
        probe_ok: bool,
        check_ok: bool,
        log: &mut Vec<String>,
    ) -> i32 {
        if !gate {
            return 0;
        }
        log.push("530080(0x2f3)".to_string());
        log.push(format!("54a970(alloc, entry_off={})", 12 * idx));
        if !probe_ok {
            return 0;
        }
        log.push(format!("copy(off={},len=20)", 0x30 + 64 * idx));
        log.push("481ff0(0x216,0)".to_string());
        for _ in 0..15 {
            log.push("492760".to_string());
        }
        if check_ok {
            log.push("481e20(return_of_4f1c50)".to_string());
            log.push("492760".to_string());
            return 5;
        }
        0
    }

    #[test]
    fn r627ik_47cf40_config_commit() {
        assert_eq!(R627IK_68C638_DUMP, [0; 7]);
        assert_eq!(R627IK_68C620_DUMP, [0; 7]);
        assert_eq!(0x2F3, 755);
        assert_eq!(0x216, 534);
        assert_eq!(0x30, 48);
        assert_eq!(0x40, 64);
        assert_eq!(0x8C, 140);
        assert_eq!(0x68, 104);
        assert_eq!(15, 0xF);

        // Dump state: word at [68C638]==0 -> immediate return 0, no calls.
        let mut log = Vec::new();
        assert_eq!(model_47cf40(false, 0, true, true, &mut log), 0);
        assert!(log.is_empty());

        // Gate non-zero, 54A970 returns 0 -> return 0 after alloc/probe only.
        let mut log = Vec::new();
        assert_eq!(model_47cf40(true, 2, false, true, &mut log), 0);
        assert_eq!(log, vec!["530080(0x2f3)", "54a970(alloc, entry_off=24)"]);

        // idx=2: entry offset 12*2=24; struct copy offset 64*2+0x30=176 (0xB0).
        let mut log = Vec::new();
        assert_eq!(model_47cf40(true, 2, true, false, &mut log), 0);
        assert_eq!(log[0], "530080(0x2f3)");
        assert_eq!(log[1], "54a970(alloc, entry_off=24)");
        assert_eq!(log[2], "copy(off=176,len=20)");
        assert_eq!(log[3], "481ff0(0x216,0)");
        assert_eq!(log.iter().filter(|s| *s == "492760").count(), 15);
        assert_eq!(log.len(), 19);

        // 4F1C50 non-zero: return 5 after one extra 492760 (16 tuning calls total).
        let mut log = Vec::new();
        assert_eq!(model_47cf40(true, 0, true, true, &mut log), 5);
        assert_eq!(log[2], "copy(off=48,len=20)");
        assert_eq!(log.iter().filter(|s| *s == "492760").count(), 16);
        assert_eq!(log.last().unwrap(), "492760");
        assert_eq!(log[log.len() - 2], "481e20(return_of_4f1c50)");
        assert_eq!(log.len(), 21);
    }

    #[derive(Debug, PartialEq, Clone, Copy)]
    struct Metrics {
        w12: u16,
        w14: u16,
        w28: u16,
        w26: u16,
        w2c: u16,
        w2a: u16,
        has58: bool,
        has74: bool,
        w5c: u16,
        f74: f32,
    }

    fn model_4a9890(m: &mut Metrics, v7_raw: i32, v8_raw: i32, log: &mut Vec<String>) -> i32 {
        m.w28 = m.w12;
        m.w26 = m.w14;
        m.w2c = 20;
        let v7 = if m.has58 {
            log.push("49f240(a1+0x58)->v7".to_string());
            (v7_raw as i16) as i32
        } else {
            0 // the real stack slot is uninitialised when [a1+0x58]==0
        };
        let mut v8 = 0i32;
        if m.has74 {
            if m.w5c != 0 {
                log.push("49f240(a1+0x80)->v8".to_string());
                v8 = (v8_raw as i16) as i32;
            } else {
                let t = m.f74.trunc() as i32;
                log.push(format!("sprintf(0x5980ee,{t},eax=fmtbuf)"));
                log.push("49f240(fmtbuf)->v8".to_string());
                v8 = (v8_raw as i16) as i32;
            }
        }
        m.w2a = v7.wrapping_add(v8) as u16;
        0
    }

    #[test]
    fn r627ik_4a9890_layout_text_metrics() {
        assert_eq!(0x28, 40);
        assert_eq!(0x26, 38);
        assert_eq!(0x2C, 44);
        assert_eq!(0x2A, 42);
        assert_eq!(0x58, 88);
        assert_eq!(0x74, 116);
        assert_eq!(0x5C, 92);
        assert_eq!(0x80, 128);
        assert_eq!(0x5980EE, 5_865_710);
        assert_eq!(R627IK_4A9890_FMT, b"%.6f\0");
        assert_eq!(20, 0x14);

        let base = Metrics {
            w12: 0x1111,
            w14: 0x2222,
            w28: 0,
            w26: 0,
            w2c: 0,
            w2a: 0,
            has58: true,
            has74: true,
            w5c: 1,
            f74: 0.0,
        };

        // Inline string branch: two 49F240 parses; sum of sign-extended 16-bit results.
        let mut m = base;
        let mut log = Vec::new();
        assert_eq!(model_4a9890(&mut m, 100, 23, &mut log), 0);
        assert_eq!((m.w28, m.w26, m.w2c), (0x1111, 0x2222, 20));
        assert_eq!(m.w2a, 123);
        assert_eq!(log, vec!["49f240(a1+0x58)->v7", "49f240(a1+0x80)->v8"]);

        // No +0x74 object: only the +0x58 parse contributes.
        let mut m = base;
        m.has74 = false;
        let mut log = Vec::new();
        assert_eq!(model_4a9890(&mut m, 100, 23, &mut log), 0);
        assert_eq!(m.w2a, 100);
        assert_eq!(log, vec!["49f240(a1+0x58)->v7"]);

        // Float branch (word +0x5C==0): truncates to int (12.75 -> 12, -12.75 -> -12)
        // then sprintf with the literal "%.6f" before the second 49F240.
        let mut m = base;
        m.w5c = 0;
        m.f74 = 12.75;
        let mut log = Vec::new();
        assert_eq!(model_4a9890(&mut m, 5, 7, &mut log), 0);
        assert_eq!(
            log,
            vec![
                "49f240(a1+0x58)->v7",
                "sprintf(0x5980ee,12,eax=fmtbuf)",
                "49f240(fmtbuf)->v8",
            ]
        );
        assert_eq!(m.w2a, 12);
        let mut m = base;
        m.w5c = 0;
        m.f74 = -12.75;
        let mut log = Vec::new();
        model_4a9890(&mut m, 2, 3, &mut log);
        assert_eq!(log[1], "sprintf(0x5980ee,-12,eax=fmtbuf)");
        assert_eq!(m.w2a, 5);

        // 16-bit truncation of 49F240's result (cwde): 0x10001 -> 1; -1 + 1 = 0.
        let mut m = base;
        let mut log = Vec::new();
        model_4a9890(&mut m, 0x1_0001, 2, &mut log);
        assert_eq!(m.w2a, 3);
        let mut m = base;
        let mut log = Vec::new();
        model_4a9890(&mut m, -1, 1, &mut log);
        assert_eq!(m.w2a, 0);
    }

    pub const R627IK_4A9890_FMT: &[u8] = b"%.6f\0";

    fn model_53c370(
        a1_first: u32,
        add_ok: bool,
        field4: u32,
        tail: &[u8],
        log: &mut Vec<String>,
    ) -> (i32, Option<Vec<u8>>) {
        if a1_first == 0 || !add_ok {
            return (1, None);
        }
        log.push(format!("85356c={field4:#x}"));
        log.push("517360(eax=0x1d,edx=0x85356c,ebx=0)".to_string());
        log.push("547c8c(local,0x78)".to_string());
        let mut rec = vec![0u8; 0x2C];
        rec[0..4].copy_from_slice(&1u32.to_le_bytes());
        rec[4..8].copy_from_slice(&field4.to_le_bytes());
        rec[0x2A..0x2C].copy_from_slice(&1u16.to_le_bytes());
        let mut dp = 8usize;
        let mut sp = 0usize;
        loop {
            let b = tail[sp];
            rec[dp] = b;
            if b == 0 {
                break;
            }
            let b1 = tail[sp + 1];
            sp += 2;
            rec[dp + 1] = b1;
            dp += 2;
            if b1 == 0 {
                break;
            }
        }
        log.push("4e4fc0(eax=0x8af1b0)".to_string());
        (1, Some(rec))
    }

    #[test]
    fn r627ik_53c370_apply_config_record() {
        assert_eq!(R627IK_8AF1B0_DUMP[0], 0x091F_B148);
        assert_eq!(R627IK_8AF1B0_DUMP[5], 0x0686_B148);
        assert_eq!(R627IK_8AF1B4_DUMP, [2; 7]);
        assert_eq!(R627IK_8AF1B8_DUMP, [0; 7]);
        assert_eq!(R627IK_8AF1BC_DUMP, [1; 7]);
        assert_eq!(R627IK_8AF1C0_DUMP, [0x113; 7]);
        assert_eq!(R627IK_8AF1C4_DUMP, [0x66; 7]);
        assert_eq!(R627IK_85356C_DUMP, [0; 7]);
        assert_eq!(0x78, 120);
        assert_eq!(0x1D, 29);
        assert_eq!(0x1D - 29, 0);

        // First dword 0 or sub_4E5350 non-zero: skip everything, return 1.
        let mut log = Vec::new();
        assert_eq!(model_53c370(0, false, 7, b"X\0", &mut log), (1, None));
        assert!(log.is_empty());
        let mut log = Vec::new();
        // Dword non-zero but sub_4E5350 returns non-zero: skip everything.
        assert_eq!(model_53c370(1, false, 7, b"X\0", &mut log), (1, None));
        assert!(log.is_empty());

        // Success: field4 stored to 85356C, local zeroed for 0x78, dword -2 = 1,
        // dword +2 = field4, word +0x28 = 1, text copied at +6 in byte pairs.
        let mut log = Vec::new();
        let (ret, rec) = model_53c370(1, true, 0x1234_5678, b"Hello\0", &mut log);
        assert_eq!(ret, 1);
        let rec = rec.unwrap();
        assert_eq!(&rec[0..4], &1u32.to_le_bytes());
        assert_eq!(&rec[4..8], &0x1234_5678u32.to_le_bytes());
        assert_eq!(&rec[0x2A..0x2C], &1u16.to_le_bytes());
        assert_eq!(&rec[8..14], b"Hello\0");
        assert_eq!(
            log,
            vec![
                "85356c=0x12345678",
                "517360(eax=0x1d,edx=0x85356c,ebx=0)",
                "547c8c(local,0x78)",
                "4e4fc0(eax=0x8af1b0)",
            ]
        );

        // Pair-copy edge cases: the terminator is always written; a lone leading NUL
        // stops after one byte; a NUL in the second byte still completes the pair.
        for (src, want) in [
            (&b"\0"[..], &b"\0"[..]),
            (&b"A\0"[..], &b"A\0"[..]),
            (&b"AB\0"[..], &b"AB\0"[..]),
            (&b"ABC\0"[..], &b"ABC\0"[..]),
        ] {
            let mut log = Vec::new();
            let (_, rec) = model_53c370(1, true, 1, src, &mut log);
            assert_eq!(&rec.unwrap()[8..8 + want.len()], want);
        }
        assert_eq!(b"AB\0", &b"AB\0"[..]);
    }

    #[test]
    fn r627ik_442c40_traffic_toggles() {
        let names: [(u32, &[u8]); 5] = [
            (0x592D80, b"TRAFFIC_BUTTON\0"),
            (0x592D8F, b"TRAFFIC_CASCADE\0"),
            (0x592D9F, b"OPPNUM\0"),
            (0x592DA6, b"OPPNUM_CASCADE\0"),
            (0x592DB5, b"OPPONENT_3DOBJ\0"),
        ];
        assert_eq!(names[1].0 - names[0].0, 0xF);
        assert_eq!(names[2].0 - names[1].0, 0x10);
        assert_eq!(names[3].0 - names[2].0, 0x7);
        assert_eq!(names[4].0 - names[3].0, 0xF);
        assert_eq!(R627IK_7C4BF4_DUMP, [0; 7]);
        assert_eq!(0xEC, 236);

        fn model_442c40(
            mode: u32,
            opp: &mut u8,
            casc: &mut u8,
            ec: u32,
            log: &mut Vec<String>,
        ) -> i32 {
            log.push("lookup(TRAFFIC_BUTTON,TRAFFIC_CASCADE); 4429f0".to_string());
            *opp &= 0xFE;
            if mode == 3 {
                *opp |= 1;
            }
            *casc &= 0x7E;
            if mode == 3 {
                *casc |= 0x81;
            }
            log.push("442960(a1)".to_string());
            log.push(format!("442ab0(a1,edx={:#x})", ec.wrapping_sub(5)));
            log.push("lookup(OPPONENT_3DOBJ)".to_string());
            0
        }

        let mut opp = 0xFFu8;
        let mut casc = 0xFFu8;
        let mut log = Vec::new();
        assert_eq!(model_442c40(3, &mut opp, &mut casc, 0x100, &mut log), 0);
        assert_eq!(opp, 0xFF); // &0xFE then |1
        assert_eq!(casc, 0xFF); // &0x7E then |0x81
        assert_eq!(log.len(), 4);
        assert_eq!(log[1], "442960(a1)");
        assert_eq!(log[2], "442ab0(a1,edx=0xfb)"); // 256-5=251=0xFB
        assert_eq!(log[3], "lookup(OPPONENT_3DOBJ)");

        // Mode != 3: clear bit0 of OPPNUM and bits 0+7 of CASCADE.
        let mut opp = 0xFFu8;
        let mut casc = 0xFFu8;
        let mut log = Vec::new();
        assert_eq!(model_442c40(0, &mut opp, &mut casc, 9, &mut log), 0);
        assert_eq!(opp, 0xFE);
        assert_eq!(casc, 0x7E);
        assert_eq!(log[2], "442ab0(a1,edx=0x4)"); // 9-5=4

        // Partial initial bytes: only the masked bits change.
        let mut opp = 0x02u8;
        let mut casc = 0x01u8;
        let mut log = Vec::new();
        model_442c40(3, &mut opp, &mut casc, 5, &mut log);
        assert_eq!(opp, 0x03);
        assert_eq!(casc, 0x81);
        assert_eq!(log[2], "442ab0(a1,edx=0x0)");

        let mut opp = 0x02u8;
        let mut casc = 0x81u8;
        let mut log = Vec::new();
        model_442c40(4, &mut opp, &mut casc, 3, &mut log);
        assert_eq!(opp, 0x02);
        assert_eq!(casc, 0x00);
        assert_eq!(log[2], "442ab0(a1,edx=0xfffffffe)");
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    struct VisState {
        g834: u32,
        g83c: u32,
        g838: u32,
        g830: u32,
        g82c: u32,
        g826518: u32,
        interior: u8,
        slides: u8,
    }

    fn model_4a2010(s: &mut VisState, r_472aa0: u32, r_472b40: u32, log: &mut Vec<String>) -> i32 {
        if s.g834 != s.g83c {
            s.g83c = s.g834;
            s.g838 = 1;
        }
        if s.g830 != s.g82c {
            s.g82c = s.g830;
            s.g838 = 0;
            log.push(format!("4a19b0(eax=a1,state={:#x})", s.g82c));
        } else if s.g838 != 0 {
            s.g838 = 0;
            log.push(format!("4a19b0(eax=a1,state={:#x})", s.g82c));
        }
        s.interior |= 1;
        log.push("lookup(a1,\"interior\")".to_string());
        if r_472aa0 != 0 && s.g826518 == 0 {
            s.interior &= !1;
        }
        s.slides |= 1;
        log.push("lookup(a1,\"slides\")".to_string());
        if r_472b40 != 0 {
            s.slides &= !1;
        }
        0
    }

    #[test]
    fn r627ik_4a2010_interior_slides_sync() {
        assert_eq!(R627IK_72B834_DUMP, [0; 7]);
        assert_eq!(R627IK_72B83C_DUMP, [0; 7]);
        assert_eq!(R627IK_72B838_DUMP, [0; 7]);
        assert_eq!(R627IK_72B830_DUMP, [0; 7]);
        assert_eq!(R627IK_72B82C_DUMP, [0; 7]);
        assert_eq!(R627IK_826518_DUMP, [0; 7]);
        assert_eq!(0x597BCB, 5_864_395);
        assert_eq!(0x597BD4 - 0x597BCB, 9);
        assert_eq!(b"interior\0".len(), 9);
        assert_eq!(b"slides\0".len(), 7);

        let base = VisState {
            g834: 0,
            g83c: 0,
            g838: 0,
            g830: 0,
            g82c: 0,
            g826518: 0,
            interior: 0,
            slides: 0,
        };

        // Dump state: no state-change call, both controls get bit0.
        let mut s = base;
        let mut log = Vec::new();
        assert_eq!(model_4a2010(&mut s, 0, 0, &mut log), 0);
        assert_eq!((s.interior, s.slides), (1, 1));
        assert_eq!(s.g83c, 0);
        assert_eq!(s.g838, 0);
        assert_eq!(
            log,
            vec!["lookup(a1,\"interior\")", "lookup(a1,\"slides\")"]
        );

        // 72B834 changes: copy to 72B83C and set 72B838=1. 72B830 changes:
        // copy to 72B82C, clear 72B838, call 4A19B0 with a1 and the new state.
        let mut s = base;
        s.g834 = 1;
        s.g830 = 2;
        let mut log = Vec::new();
        assert_eq!(model_4a2010(&mut s, 0, 0, &mut log), 0);
        assert_eq!((s.g83c, s.g838, s.g82c), (1, 0, 2));
        assert_eq!(log[0], "4a19b0(eax=a1,state=0x2)");
        assert_eq!(log.len(), 3);

        // 72B830 unchanged but latched 72B838==1: still call 4A19B0 and clear latch.
        let mut s = base;
        s.g834 = 1;
        s.g83c = 1;
        s.g830 = 2;
        s.g82c = 2;
        s.g838 = 1;
        let mut log = Vec::new();
        model_4a2010(&mut s, 0, 0, &mut log);
        assert_eq!(s.g838, 0);
        assert_eq!(log.len(), 3);
        assert_eq!(log[0], "4a19b0(eax=a1,state=0x2)");
        // Same but latch already 0: no 4A19B0 call.
        s.g838 = 0;
        let mut log = Vec::new();
        model_4a2010(&mut s, 0, 0, &mut log);
        assert_eq!(log.len(), 2);
        assert_eq!(log[0], "lookup(a1,\"interior\")");

        // Interior clears bit0 only when 472AA0(state)!=0 AND 826518==0.
        let mut s = base;
        let mut log = Vec::new();
        model_4a2010(&mut s, 1, 0, &mut log);
        assert_eq!((s.interior, s.slides), (0, 1));
        let mut s = base;
        s.g826518 = 1;
        let mut log = Vec::new();
        model_4a2010(&mut s, 1, 0, &mut log);
        assert_eq!((s.interior, s.slides), (1, 1));
        let mut s = base;
        let mut log = Vec::new();
        model_4a2010(&mut s, 0, 1, &mut log);
        assert_eq!((s.interior, s.slides), (1, 0));
        // Existing high bits survive; only bit0 is touched.
        let mut s = base;
        s.interior = 0x80;
        s.slides = 0x40;
        let mut log = Vec::new();
        model_4a2010(&mut s, 1, 1, &mut log);
        assert_eq!((s.interior, s.slides), (0x80, 0x40));
    }
}
