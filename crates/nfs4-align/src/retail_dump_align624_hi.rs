//! Round 624 Batch HI -- dump-numeric alignment of 14 functions (192-194 B).
//!
//! Evidence: every code hash, immediate and global below was read from the seven
//! sparse read-only dumps through `tools/research/dump_align_kit.py` (ranges
//! sidecars; never indexed by VA). All 14 bodies are byte-identical in 7/7 dumps
//! (`kit.code_pin(ea, size)`); the SHA-256/FNV-64 pins live in the tables below.
//! Dump globals quoted by the tests were read through the same kit.
//!
//! Coverage notes:
//! * `dword_7C4BEC` is zero in 7/7 captures, so the `== 1` branches of
//!   `sub_421CC0` / `sub_424A70` are modelled with synthetic flag values.
//! * `dword_72B4D8` and the `72B4xx/72B5xx` floats are zero in 7/7 captures;
//!   `sub_49CA60` therefore only exercises its tail path in these dumps.
//! * `sub_588378` prologue copies c[0..10] into u[1..11] (the loop at
//!   0x58838e runs one extra iteration at eax=-1) and sets u[0]=1.0, so u[1]
//!   is c[0] and no uninitialised stack slot is read (Round 644 correction
//!   from the dump-code oracle).  x87 keeps wider intermediates and rounds
//!   to f32 on memory stores; the model uses f64 arithmetic + f32 casts and
//!   reproduces the oracle bits for the 0.25 and mixed 12-tap inputs.

#![allow(dead_code)]

pub const R624HI_DUMPS: [&str; 7] = crate::common::DUMPS;

pub const R624HI_NAMES: [&str; 14] = [
    "sub_404120",
    "sub_421CC0",
    "sub_49A510",
    "sub_502DB0",
    "sub_521520",
    "sub_588378",
    "sub_417A10",
    "sub_4756E0",
    "sub_49CA60",
    "sub_4F43F0",
    "sub_414FA0",
    "sub_424A70",
    "sub_4C0630",
    "sub_527BC0",
];

pub const R624HI_EAS: [u32; 14] = [
    0x0040_4120,
    0x0042_1CC0,
    0x0049_A510,
    0x0050_2DB0,
    0x0052_1520,
    0x0058_8378,
    0x0041_7A10,
    0x0047_56E0,
    0x0049_CA60,
    0x004F_43F0,
    0x0041_4FA0,
    0x0042_4A70,
    0x004C_0630,
    0x0052_7BC0,
];

pub const R624HI_SIZES: [u16; 14] = [
    192, 192, 192, 192, 192, 192, 193, 193, 193, 193, 194, 194, 194, 194,
];

pub const R624HI_CODE_SHA256: [&str; 14] = [
    "ffd0f860705d5faa8305fe05dff948ad914a758accd901106d0b2ab374b68539",
    "668a9e4d445df5668790aac5e3602d90e1ba4ddd5d097fced84348b850f3cfe0",
    "a53ede8c74a7187b7dedb1d6c4259c18bb78715a69b05497eecbca3ac6e8f9bc",
    "23fc3467584a4fdcc63844e54303d8b4005a1773fa2e05c572448aa89b644cf8",
    "1e527d8f52789cc78e2b3c574175e880b90360db26e79c6654d918ffaa1209ce",
    "ec7800eba22345efe55b0f422afa713e694f47fff432342efd7c9d1c14af6d4a",
    "7c6becde24a2fb7ac7a5f8006aa3cd9129f100d078862a88f41152b7d99ff33f",
    "a34862ae659593e6c9887a136c95d8ac9755d5404f094d629da033aedb3ac034",
    "bf3d7222c8bfe060469684a376e1e01a809b6241c0f60cb8afd807fd613537ab",
    "4800bc628f915cb25cb1235cb8e76b7a9cb8f8dca60887d618a73ea1b233e7fb",
    "668f8bffcfcb901c674457df4c9c96c9ea9b17fe3760640f6aa9388fb678be2c",
    "0f48b9d681e8b9e358914ba374b77c3b6cf096d7f1c340859f49bb876cef9291",
    "5e00808ce849d013ee411aa07af471df71bd57ff32f993ed7f64f47668fa8913",
    "eb5a807a02ffd21618176ec56f561a09a63d5ab3166dac2ebe3e7d23c9169d93",
];

pub const R624HI_CODE_FNV64: [u64; 14] = [
    0x74C1_64A2_44A2_2AE1,
    0x30D9_3E4D_9DAB_64B3,
    0xE584_8C36_303B_04DB,
    0x3E44_EFB6_7ADF_2DBB,
    0xB11D_48D1_067E_FA96,
    0x1107_B38A_F00D_864D,
    0x20D5_807B_A2EE_40E8,
    0x69FF_70ED_6E28_32C5,
    0xDCF0_ADBD_3CC8_13FF,
    0xA104_98BB_6F1C_D4B5,
    0xA421_6820_9005_E359,
    0x5F97_85A3_9B49_D9C6,
    0x11F6_AF8C_1DF6_18B1,
    0xE132_FE2E_5915_B31E,
];

// ---------------------------------------------------------------------------
// sub_404120: per-car table gate (68+72 <= 3) and a 0 < probe < 104 window.
// ---------------------------------------------------------------------------
pub const R624HI_404120_TABLE_PTR: [u32; 7] = [
    0x05C3702C, 0x032A702C, 0x0335702C, 0x032C702C, 0x032A702C, 0, 0x0322702C,
];
pub const R624HI_404120_ROW0_A: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];
pub const R624HI_404120_ROW0_B: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];
pub const R624HI_404120_ROW123_A: [u32; 7] = [2, 2, 2, 2, 2, 0, 2];
pub const R624HI_404120_ROW123_B: [u32; 7] = [2, 2, 2, 2, 2, 0, 2];
pub const R624HI_404120_STRIDE: u32 = 84;
pub const R624HI_404120_ROW_A_OFF: u32 = 0x44; // 68
pub const R624HI_404120_ROW_B_OFF: u32 = 0x48; // 72
pub const R624HI_404120_ROW_SUM_MAX: u32 = 3;
pub const R624HI_404120_TIMEOUT_BITS: u32 = 0x41F0_0000; // 30.0f32
pub const R624HI_404120_PROBE_LIMIT: u32 = 400;
pub const R624HI_404120_HIT_MIN: i32 = 0;
pub const R624HI_404120_HIT_MAX: i32 = 104;
pub const R624HI_404120_INDEX_OFF: u32 = 0xF8; // 248
pub const R624HI_404120_PTR_OFF: u32 = 0x774; // 1908
pub const R624HI_404120_PTR12_OFF: u32 = 0xC;
pub const R624HI_404120_PTR16_OFF: u32 = 0x10;

// ---------------------------------------------------------------------------
// sub_421CC0: RNG span and the 42E1F0 sink (flag dword_7C4BEC == 1 branch).
// ---------------------------------------------------------------------------
pub const R624HI_421CC0_7C4BEC: [u32; 7] = [0; 7];
pub const R624HI_421CC0_7C3D00: [u32; 7] = [0x64, 0x64, 0x64, 0x64, 0x64, 0x61, 0x61];
pub const R624HI_421CC0_5CF0C8: [u32; 7] = [6, 6, 6, 6, 6, 0xFFFF_FFFF, 6];
pub const R624HI_421CC0_FLAG_VA: u32 = 0x007C_4BEC;
pub const R624HI_421CC0_DENSITY_VA: u32 = 0x007C_3D00;
pub const R624HI_421CC0_SINK_BASE_VA: u32 = 0x005C_F0C8;
pub const R624HI_421CC0_FACTOR_MUL: u32 = 55;
pub const R624HI_421CC0_FACTOR_SHIFT: u32 = 14;
pub const R624HI_421CC0_LOW: u32 = 0xC000;
pub const R624HI_421CC0_HIGH: u32 = 0x3FFF;
pub const R624HI_421CC0_SPAN_MIN: u32 = 90; // 0x5A
pub const R624HI_421CC0_SPAN_MOD: u32 = 30; // 0x1E
pub const R624HI_421CC0_SPAN_DEFAULT: u32 = 0x77;
pub const R624HI_421CC0_RAND16_MOD: u32 = 0xFFFF;
pub const R624HI_421CC0_STACK_ARG: u32 = 0x40;

// ---------------------------------------------------------------------------
// sub_49A510: lazy records.dat (magic 37, 468620 bytes) and two interior ptrs.
// ---------------------------------------------------------------------------
pub const R624HI_49A510_PTR: [u32; 7] = [
    0x052FC0C0, 0x0296C0C0, 0x02A1C0C0, 0x0298C0C0, 0x0296C0C0, 0x0296C0C0, 0x028EC0C0,
];
pub const R624HI_49A510_TAIL_PTR: [u32; 7] = [
    0x052FE840, 0x0296E840, 0x02A1E840, 0x0298E840, 0x0296E840, 0x0296E840, 0x028EE840,
];
pub const R624HI_49A510_BODY_PTR: [u32; 7] = [
    0x052FC0C4, 0x0296C0C4, 0x02A1C0C4, 0x0298C0C4, 0x0296C0C4, 0x0296C0C4, 0x028EC0C4,
];
pub const R624HI_49A510_MAGICS_DUMP: [u32; 7] = [0x25; 7];
pub const R624HI_49A510_STATE_VA: u32 = 0x0072_B3E4;
pub const R624HI_49A510_TAIL_VA: u32 = 0x0072_B3E8;
pub const R624HI_49A510_BODY_VA: u32 = 0x0072_B3EC;
pub const R624HI_49A510_RECORD_BYTES: u32 = 468_620; // 0x7268C
pub const R624HI_49A510_TAIL_OFF: u32 = 10_112; // 0x2780
pub const R624HI_49A510_MAGIC_OFF: u32 = 4;
pub const R624HI_49A510_MAGIC: u32 = 37; // 0x25
pub const R624HI_49A510_FMT: &str = "%srecords.dat";
pub const R624HI_49A510_SUFFIX: &str = "records.dat";

// ---------------------------------------------------------------------------
// sub_502DB0: small-angle scale (0.99/0.998) on two 3-float vectors.
// ---------------------------------------------------------------------------
pub const R624HI_502DB0_G82861C_BITS: [u32; 7] = [
    0x3F9E_6068,
    0x3F9E_6A8B,
    0x3F9E_6A8B,
    0x3F9E_6068,
    0x3F9E_6068,
    0,
    0x3F9E_6A8B,
];
pub const R624HI_502DB0_G_VA: u32 = 0x0082_861C;
pub const R624HI_502DB0_FLAG_OFF: u32 = 0x453;
pub const R624HI_502DB0_X_OFF: u32 = 0x43C;
pub const R624HI_502DB0_INT_OFF: u32 = 0x464;
pub const R624HI_502DB0_VEC_A: u32 = 0x14;
pub const R624HI_502DB0_VEC_B: u32 = 0x58;
pub const R624HI_502DB0_VEC_LEN: u32 = 3;
pub const R624HI_502DB0_T_GATE_BITS: u32 = 0x3F00_0000; // 0.5
pub const R624HI_502DB0_T_X_BITS: u32 = 0x41A0_0000; // 20.0
pub const R624HI_502DB0_T_I_BITS: u32 = 0x4200_0000; // 32.0
pub const R624HI_502DB0_FACTOR_LO: u32 = 0x3F7D_70A4; // 0.99f32
pub const R624HI_502DB0_FACTOR_HI: u32 = 0x3F7F_7CEE; // 0.998f32

// ---------------------------------------------------------------------------
// sub_521520: copy one palette column into 8554B0 and clear its 8564D0 column.
// ---------------------------------------------------------------------------
pub const R624HI_521520_7C4BE4: [u32; 7] = [0; 7];
pub const R624HI_521520_7C4D48: [u32; 7] = [1; 7];
pub const R624HI_521520_7C4D40: [u32; 7] = [0; 7];
pub const R624HI_521520_7C4D24: [u32; 7] = [0; 7];
pub const R624HI_521520_8554B0: [u32; 7] = [0, 0, 0, 0, 0x0700_0000, 0, 0];
pub const R624HI_521520_8554D0_SLOT9: [u32; 7] = [0, 0, 0, 0, 0x0700_0000, 0, 0];
pub const R624HI_521520_8574D0: [u32; 7] = [0x118, 0xE9, 0xEA, 0x14F, 0x151, 0, 0xEB];
pub const R624HI_521520_SRC9_INPUTLIVE2: u32 = 0x0700_0000;
pub const R624HI_521520_SRC_VA: u32 = 0x0085_54D0;
pub const R624HI_521520_DST_VA: u32 = 0x0085_54B0;
pub const R624HI_521520_CLR_VA: u32 = 0x0085_64D0;
pub const R624HI_521520_CNT_VA: u32 = 0x0085_74D0;
pub const R624HI_521520_K_MASK: u32 = 0x7F;
pub const R624HI_521520_ROW_BYTES: u32 = 512;
pub const R624HI_521520_CLR_STRIDE: u32 = 128; // dwords per row

// ---------------------------------------------------------------------------
// sub_588378: 12-tap all-pole coefficient recursion (see coverage note).
// ---------------------------------------------------------------------------
pub const R624HI_588378_COEFF_OFF: u32 = 0x04;
pub const R624HI_588378_LAST_OFF: u32 = 0x2C;
pub const R624HI_588378_OUT_N: usize = 12;
pub const R624HI_588378_ONE_BITS: u32 = 0x3F80_0000;
pub const R624HI_588378_INPUT0_OFF: u32 = 0x00;

// ---------------------------------------------------------------------------
// sub_417A10: refresh gate + abs(field>>16) > 60 watchdog + fixed call chain.
// ---------------------------------------------------------------------------
pub const R624HI_417A10_CACHE_OFF: u32 = 0x7C8;
pub const R624HI_417A10_CUR_OFF: u32 = 0x778;
pub const R624HI_417A10_FLAGS_OFF: u32 = 0x77F;
pub const R624HI_417A10_ZERO_OFF: u32 = 0x470;
pub const R624HI_417A10_WORD_OFF: u32 = 0x7FA;
pub const R624HI_417A10_WORD_SHIFT: u32 = 16;
pub const R624HI_417A10_LIMIT: i32 = 60;
pub const R624HI_417A10_FLAG_BIT: u8 = 8;
pub const R624HI_417A10_REFRESH_EA: u32 = 0x0041_7100;
pub const R624HI_417A10_CALLS: [u32; 10] = [
    0x0041_7100,
    0x0041_AFD0,
    0x0041_68E0,
    0x0041_1FE0,
    0x0041_1E20,
    0x0041_1B30,
    0x0041_B020,
    0x0041_1890,
    0x0041_2150,
    0x0041_BB10,
];

// ---------------------------------------------------------------------------
// sub_4756E0: open path ("rb"), read 4-byte header, compare with 2, fallback.
// ---------------------------------------------------------------------------
pub const R624HI_4756E0_MODE: &str = "rb";
pub const R624HI_4756E0_HEADER_WORD: u32 = 4;
pub const R624HI_4756E0_HEADER_V2: i32 = 2;
pub const R624HI_4756E0_BUF_BYTES: u32 = 300; // 0x12C
pub const R624HI_4756E0_PATH_EA: u32 = 0x0059_453A;
pub const R624HI_4756E0_CALLS: [u32; 7] = [
    0x0047_34F0,
    0x0047_56A0,
    0x0054_6118,
    0x0047_5630,
    0x0054_62D0,
    0x0047_54E0,
    0x0048_0010, // fread helper (call 548010)
];

// ---------------------------------------------------------------------------
// sub_49CA60: armed threshold to refill one timer, then two unconditional calls.
// ---------------------------------------------------------------------------
pub const R624HI_49CA60_72B4D8: [u32; 7] = [0; 7];
pub const R624HI_49CA60_72B584: [u32; 7] = [0; 7];
pub const R624HI_49CA60_72B4F4_BITS: [u32; 7] = [0; 7];
pub const R624HI_49CA60_72B574_BITS: [u32; 7] = [0; 7];
pub const R624HI_49CA60_72B570_BITS: [u32; 7] = [0; 7];
pub const R624HI_49CA60_72B578_BITS: [u32; 7] = [0; 7];
pub const R624HI_49CA60_72B57C_BITS: [u32; 7] = [0; 7];
pub const R624HI_49CA60_7C4B80: [u32; 7] = [1; 7];
pub const R624HI_49CA60_7C4B40: [u32; 7] = [10; 7];
pub const R624HI_49CA60_MASK: u32 = 0x7FFF_FFFF;
pub const R624HI_49CA60_RET: i32 = 2;
pub const R624HI_49CA60_CALLS: [u32; 6] = [
    0x0045_1320,
    0x0047_6B80,
    0x0050_57A0,
    0x0049_C440,
    0x0049_C670,
    0x0049_C730,
];

// ---------------------------------------------------------------------------
// sub_4F43F0: 9-float copy from +0xa4 to +0x34, or sign-flipped version.
// ---------------------------------------------------------------------------
pub const R624HI_4F43F0_DST_OFF: u32 = 0x34; // float 13
pub const R624HI_4F43F0_SRC_OFF: u32 = 0xA4; // float 41
pub const R624HI_4F43F0_N: usize = 9;
pub const R624HI_4F43F0_BYTES: u32 = 0x24;
pub const R624HI_4F43F0_FLIP: [bool; 9] = [true, true, true, false, false, false, true, true, true];

// ---------------------------------------------------------------------------
// sub_414FA0: 14-counter gate, tag 43/44 pass, mode 2, second 14 check.
// ---------------------------------------------------------------------------
pub const R624HI_414FA0_87EE74: [u32; 7] = [0; 7];
pub const R624HI_414FA0_COUNTER_VA: u32 = 0x0087_EE74;
pub const R624HI_414FA0_LIMIT: i32 = 14;
pub const R624HI_414FA0_STEP: i32 = 4;
pub const R624HI_414FA0_TAG_A: u32 = 43; // 0x2B
pub const R624HI_414FA0_TAG_B: u32 = 44; // 0x2C
pub const R624HI_414FA0_MODE: u32 = 2;
pub const R624HI_414FA0_CALLS: [u32; 8] = [
    0x0041_3E80,
    0x0041_3550,
    0x0041_D060,
    0x0041_3F90,
    0x0041_3330,
    0x0041_3EF0,
    0x0041_3F20,
    0x0041_3DA0,
];

// ---------------------------------------------------------------------------
// sub_424A70: car index 652..945, rand%4000 > 3990 rare branch to 42E1F0.
// ---------------------------------------------------------------------------
pub const R624HI_424A70_7C4BEC: [u32; 7] = [0; 7];
pub const R624HI_424A70_5CF0BC: [u32; 7] = [5, 5, 5, 5, 5, 0xFFFF_FFFF, 5];
pub const R624HI_424A70_INDEX_OFF: u32 = 0xF8;
pub const R624HI_424A70_INDEX_LO: i32 = 652; // 0x28C
pub const R624HI_424A70_INDEX_HI: i32 = 945; // 0x3B1
pub const R624HI_424A70_DIV: u32 = 4000; // 0xFA0
pub const R624HI_424A70_REM_LIMIT: u32 = 0xF96; // 3990
pub const R624HI_424A70_MASK6: u32 = 0x3F;
pub const R624HI_424A70_BIAS: u32 = 0x40;
pub const R624HI_424A70_MOD16: u32 = 0xFFFF;
pub const R624HI_424A70_LOW: u32 = 0xC000;
pub const R624HI_424A70_HIGH: u32 = 0x3FFF;

// ---------------------------------------------------------------------------
// sub_4C0630: time-derived window (900-2v, 16v+7000), op + 45/315, halvings.
// ---------------------------------------------------------------------------
pub const R624HI_4C0630_BASE: i32 = 900; // 0x384
pub const R624HI_4C0630_MIN: i32 = 200; // 0xC8
pub const R624HI_4C0630_ADD: i32 = 7000; // 0x1B58
pub const R624HI_4C0630_MAX: i32 = 10000; // 0x2710
pub const R624HI_4C0630_TAG_POS: i32 = 45; // 0x2D
pub const R624HI_4C0630_TAG_NEG: i32 = 315; // 0x13B
pub const R624HI_4C0630_CALLS: [u32; 4] = [0x004C_14E0, 0x004C_18C0, 0x0054_6C28, 0x004C_1760];

// ---------------------------------------------------------------------------
// sub_527BC0: vector gate, count at +0x7a, +0x7c table, 0.75*s + 0.25 scale.
// ---------------------------------------------------------------------------
pub const R624HI_527BC0_8981AC: [u32; 7] = [0; 7];
pub const R624HI_527BC0_8981B0: [u32; 7] = [0; 7];
pub const R624HI_527BC0_8981B4: [u32; 7] = [0; 7];
pub const R624HI_527BC0_D59EF05_BITS: [u64; 7] = [0x3FE8_0000_0000_0000; 7];
pub const R624HI_527BC0_D59EF0D_BITS: [u64; 7] = [0x3FD0_0000_0000_0000; 7];
pub const R624HI_527BC0_VEC_OFF: u32 = 0x18;
pub const R624HI_527BC0_COUNT_OFF: u32 = 0x7A;
pub const R624HI_527BC0_PTR_OFF: u32 = 0x7C;
pub const R624HI_527BC0_CALLS: [u32; 3] = [0x0054_7090, 0x0054_B9B0, 0x0052_77D0];
pub const R624HI_527BC0_SHIFT: u32 = 1;

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_pin(i: usize) {
        assert_eq!(R624HI_CODE_SHA256[i].len(), 64);
        assert_ne!(R624HI_CODE_FNV64[i], 0);
        assert!(R624HI_EAS[i] >= 0x0040_0000);
        assert!(!R624HI_NAMES[i].is_empty());
    }

    #[test]
    fn r624hi_404120_gate_table_sum_and_probe_window() {
        assert_pin(0);
        assert_eq!(R624HI_EAS[0], 0x0040_4120);
        assert_eq!(R624HI_SIZES[0], 192);
        assert_eq!(R624HI_404120_STRIDE, 84);
        // The five-instruction index scale 4*idx -> 5*idx -> 21*idx -> 84*idx.
        let stride = |idx: u32| -> u32 {
            let a = idx.wrapping_mul(4);
            let a = a.wrapping_add(idx);
            let a = a << 2;
            let a = a.wrapping_add(idx);
            a << 2
        };
        assert_eq!(stride(0), 0);
        assert_eq!(stride(1), 84);
        assert_eq!(stride(123), 84 * 123);
        assert_eq!(R624HI_404120_ROW_A_OFF, 68);
        assert_eq!(R624HI_404120_ROW_B_OFF, 72);
        assert_eq!(R624HI_404120_ROW_SUM_MAX, 3);
        assert_eq!(R624HI_404120_TIMEOUT_BITS, 0x41F0_0000);
        assert_eq!(f32::from_bits(R624HI_404120_TIMEOUT_BITS), 30.0);
        assert_eq!(R624HI_404120_PROBE_LIMIT, 400);
        assert_eq!(R624HI_404120_INDEX_OFF, 248);
        assert_eq!(R624HI_404120_PTR_OFF, 1908);

        // dialog has 64F1A4 == 0 (table not dereferenceable there).
        assert_eq!(R624HI_404120_TABLE_PTR[5], 0);
        for i in 0..7 {
            if R624HI_404120_TABLE_PTR[i] != 0 {
                assert_eq!(R624HI_404120_ROW0_A[i], 1);
                assert_eq!(R624HI_404120_ROW0_B[i], 1);
                assert!(R624HI_404120_ROW0_A[i] + R624HI_404120_ROW0_B[i] <= 3);
                assert_eq!(R624HI_404120_ROW123_A[i], 2);
                assert_eq!(R624HI_404120_ROW123_B[i], 2);
                assert!(R624HI_404120_ROW123_A[i] + R624HI_404120_ROW123_B[i] > 3);
            }
        }

        let model = |v5: u32, v16: u32, a: u32, b: u32, probe: i32| -> bool {
            if v5 == 0 || v16 == 0 {
                return false;
            }
            if a.wrapping_add(b) > R624HI_404120_ROW_SUM_MAX {
                return false;
            }
            probe > R624HI_404120_HIT_MIN && probe < R624HI_404120_HIT_MAX
        };
        assert!(!model(0, 1, 1, 1, 50));
        assert!(!model(1, 0, 1, 1, 50));
        assert!(!model(1, 1, 2, 2, 50));
        assert!(!model(1, 1, 1, 1, 0));
        assert!(!model(1, 1, 1, 1, 104));
        assert!(model(1, 1, 1, 1, 1));
        assert!(model(1, 1, 1, 1, 103));
        assert!(model(1, 1, 1, 2, 104 - 1));
    }

    #[test]
    fn r624hi_421cc0_random_span_and_ui_flag_sink() {
        assert_pin(1);
        assert_eq!(R624HI_EAS[1], 0x0042_1CC0);
        assert_eq!(R624HI_SIZES[1], 192);
        assert_eq!(R624HI_421CC0_7C4BEC, [0u32; 7]);
        assert_eq!(R624HI_421CC0_7C3D00[0], 0x64);
        assert_eq!(R624HI_421CC0_7C3D00[5], 0x61);
        assert_eq!(R624HI_421CC0_5CF0C8[0], 6);
        assert_eq!(R624HI_421CC0_5CF0C8[5], 0xFFFF_FFFF);
        assert_eq!(R624HI_421CC0_FACTOR_SHIFT, 14);
        assert_eq!(R624HI_421CC0_LOW, 0xC000);
        assert_eq!(R624HI_421CC0_HIGH, 0x3FFF);
        assert_eq!(R624HI_421CC0_SPAN_MIN, 90);
        assert_eq!(R624HI_421CC0_SPAN_DEFAULT, 0x77);
        assert_eq!(R624HI_421CC0_STACK_ARG, 0x40);
        // 55*100*119 >> 14 = 39
        assert_eq!(
            (R624HI_421CC0_FACTOR_MUL
                .wrapping_mul(R624HI_421CC0_7C3D00[0])
                .wrapping_mul(R624HI_421CC0_SPAN_DEFAULT))
                >> R624HI_421CC0_FACTOR_SHIFT,
            39
        );

        type Sink = (u32, u32, u32, u32, u32); // eax, edx, ecx, ebx, stack
        let model = |flag: bool,
                     a1: u32,
                     a2_in: i32,
                     density: u32,
                     rng: &mut dyn FnMut() -> u32|
         -> (u32, u32, u32, Sink) {
            let mut a2 = a2_in;
            let span;
            if a2 < 0 {
                a2 = (rng() & 3) as i32;
                span = rng() % R624HI_421CC0_SPAN_MOD + R624HI_421CC0_SPAN_MIN;
            } else {
                span = R624HI_421CC0_SPAN_DEFAULT;
            }
            let v12 = if flag {
                if a1 != 0 {
                    R624HI_421CC0_LOW
                } else {
                    R624HI_421CC0_HIGH
                }
            } else {
                rng() % R624HI_421CC0_RAND16_MOD
            };
            let factor = R624HI_421CC0_FACTOR_MUL
                .wrapping_mul(density)
                .wrapping_mul(span)
                >> R624HI_421CC0_FACTOR_SHIFT;
            (
                a2 as u32,
                span,
                v12,
                (
                    R624HI_421CC0_5CF0C8[0],
                    a2 as u32,
                    factor,
                    v12,
                    R624HI_421CC0_STACK_ARG,
                ),
            )
        };

        let mut vals = [7u32, 41, 12345];
        let mut pos = 0usize;
        let mut rng = || {
            let v = vals[pos];
            pos += 1;
            v
        };
        let (a2, span, v12, sink) = model(false, 5, -1, 0x64, &mut rng);
        assert_eq!(a2, 7 & 3);
        assert_eq!(span, 41 % 30 + 90);
        assert_eq!(v12, 12345 % 0xFFFF);
        assert_eq!(pos, 3);
        assert_eq!(sink.0, 6);
        assert_eq!(sink.1, a2);
        assert_eq!(sink.2, (55 * 100 * span) >> 14);
        assert_eq!(sink.3, v12);
        assert_eq!(sink.4, 0x40);

        // flag == 1: no third RNG draw; 0xC000/0x3FFF depends on a1 != 0.
        let mut rng = || 9u32;
        let (_, span_a, v_a, _) = model(true, 1, 3, 0x64, &mut rng);
        assert_eq!(span_a, 0x77);
        assert_eq!(v_a, 0xC000);
        let (_, _, v_b, _) = model(true, 0, 3, 0x64, &mut rng);
        assert_eq!(v_b, 0x3FFF);
        // a2 >= 0 consumes no RNG when the flag is set.
        let mut touched = false;
        let mut rng = || {
            touched = true;
            1u32
        };
        let (a2, span, v12, _) = model(true, 2, 11, 0x61, &mut rng);
        assert_eq!((a2, span, v12), (11, 0x77, 0xC000));
        assert!(!touched);
    }

    #[test]
    fn r624hi_49a510_records_dat_init_and_magic() {
        assert_pin(2);
        assert_eq!(R624HI_EAS[2], 0x0049_A510);
        assert_eq!(R624HI_SIZES[2], 192);
        assert_eq!(R624HI_49A510_RECORD_BYTES, 468_620);
        assert_eq!(R624HI_49A510_RECORD_BYTES, 0x7268C);
        assert_eq!(R624HI_49A510_TAIL_OFF, 10_112);
        assert_eq!(R624HI_49A510_TAIL_OFF, 0x2780);
        assert_eq!(R624HI_49A510_MAGIC_OFF, 4);
        assert_eq!(R624HI_49A510_MAGIC, 37);
        assert_eq!(R624HI_49A510_MAGIC, 0x25);
        assert_eq!(R624HI_49A510_FMT, "%srecords.dat");
        assert_eq!(R624HI_49A510_SUFFIX, "records.dat");
        assert_eq!(R624HI_49A510_SUFFIX.len(), 11);
        assert_eq!(R624HI_49A510_MAGICS_DUMP, [0x25; 7]);
        for i in 0..7 {
            assert_ne!(R624HI_49A510_PTR[i], 0);
            assert_eq!(
                R624HI_49A510_TAIL_PTR[i],
                R624HI_49A510_PTR[i].wrapping_add(0x2780)
            );
            assert_eq!(
                R624HI_49A510_BODY_PTR[i],
                R624HI_49A510_PTR[i].wrapping_add(4)
            );
        }

        // Lazy path: nonzero module ptr is left untouched.
        let init =
            |mut base: u32, exists: bool, magic: Option<u32>, alloc: u32| -> (u32, u32, u32) {
                if base == 0 {
                    if exists {
                        if magic == Some(R624HI_49A510_MAGIC) {
                            base = 0x1000_0000;
                        }
                    }
                    if base == 0 {
                        base = alloc;
                    }
                }
                (
                    base,
                    base.wrapping_add(R624HI_49A510_TAIL_OFF),
                    base.wrapping_add(R624HI_49A510_MAGIC_OFF),
                )
            };
        let (b, t, m) = init(0x052FC0C0, true, Some(1), 0x7777);
        assert_eq!((b, t, m), (0x052FC0C0, 0x052FE840, 0x052FC0C4));
        let (b, _, _) = init(0, true, Some(0x25), 0x7777);
        assert_eq!(b, 0x1000_0000);
        let (b, _, _) = init(0, true, Some(0x24), 0x7777);
        assert_eq!(b, 0x7777);
        let (b, _, _) = init(0, false, None, 0x7777);
        assert_eq!(b, 0x7777);
    }

    #[test]
    fn r624hi_502db0_small_angle_scale_factors() {
        assert_pin(3);
        assert_eq!(R624HI_EAS[3], 0x0050_2DB0);
        assert_eq!(R624HI_SIZES[3], 192);
        assert_eq!(R624HI_502DB0_T_GATE_BITS, 0.5f32.to_bits());
        assert_eq!(R624HI_502DB0_T_X_BITS, 20.0f32.to_bits());
        assert_eq!(R624HI_502DB0_T_I_BITS, 32.0f32.to_bits());
        assert_eq!(R624HI_502DB0_FACTOR_LO, 0.99f32.to_bits());
        assert_eq!(R624HI_502DB0_FACTOR_HI, 0.998f32.to_bits());
        assert_eq!(R624HI_502DB0_FLAG_OFF, 1107);
        assert_eq!(R624HI_502DB0_VEC_A, 20);
        assert_eq!(R624HI_502DB0_VEC_B, 88);
        for i in 0..7 {
            let g = f32::from_bits(R624HI_502DB0_G82861C_BITS[i]);
            // 6/7 captures hold 1.2373xx (>= 0.5 -> skip); dialog holds 0
            // (only dialog can enter the scaling block from this global).
            assert_eq!(g.abs() < 0.5, i == 5);
        }
        let pick = |a453: u8, g: f32, x: f32, n: i32| -> Option<u32> {
            if a453 != 1 {
                return None;
            }
            if !(g.abs() < 0.5) {
                return None;
            }
            Some(if x.abs() < 20.0 {
                R624HI_502DB0_FACTOR_LO
            } else if (n as f32).abs() <= 32.0 {
                R624HI_502DB0_FACTOR_HI
            } else {
                R624HI_502DB0_FACTOR_LO
            })
        };
        assert_eq!(pick(1, 0.0, 19.9, 100), Some(0x3F7D_70A4));
        assert_eq!(pick(1, 0.0, 20.0, 32), Some(0x3F7F_7CEE));
        assert_eq!(pick(1, 0.0, 20.0, -32), Some(0x3F7F_7CEE));
        assert_eq!(pick(1, 0.0, 20.0, 33), Some(0x3F7D_70A4));
        assert_eq!(pick(1, 0.0, 20.0, -33), Some(0x3F7D_70A4));
        assert_eq!(pick(1, 0.4999, 20.0, 32), Some(0x3F7F_7CEE));
        assert_eq!(pick(1, 0.5, 20.0, 32), None);
        assert_eq!(pick(1, -0.5, 20.0, 32), None);
        assert_eq!(pick(0, 0.0, 1.0, 0), None);

        let apply = |v: [f32; 3], bits: u32| -> [f32; 3] {
            let f = f32::from_bits(bits);
            [v[0] * f, v[1] * f, v[2] * f]
        };
        let a = apply([1.5, -2.0, 0.25], R624HI_502DB0_FACTOR_LO);
        let b = apply([1.5, -2.0, 0.25], R624HI_502DB0_FACTOR_HI);
        assert!((a[0] - 1.485).abs() < 1e-6);
        assert!((a[1] + 1.98).abs() < 1e-6);
        assert!((b[0] - 1.497).abs() < 1e-6);
        assert_eq!(R624HI_502DB0_VEC_LEN, 3);
    }

    #[test]
    fn r624hi_521520_palette_row_copy_and_clear() {
        assert_pin(4);
        assert_eq!(R624HI_EAS[4], 0x0052_1520);
        assert_eq!(R624HI_SIZES[4], 192);
        assert_eq!(R624HI_521520_K_MASK, 0x7F);
        assert_eq!(R624HI_521520_ROW_BYTES, 512);
        assert_eq!(R624HI_521520_CLR_STRIDE, 128);
        assert_eq!(R624HI_521520_SRC9_INPUTLIVE2, 0x0700_0000);
        for i in 0..7 {
            assert_eq!(R624HI_521520_7C4BE4[i], 0);
            assert_eq!(R624HI_521520_7C4D48[i], 1);
            assert_eq!(R624HI_521520_7C4D40[i], 0);
            assert_eq!(R624HI_521520_7C4D24[i], 0);
            assert_eq!(R624HI_521520_8554B0[i], R624HI_521520_8554D0_SLOT9[i]);
        }
        assert_eq!(R624HI_521520_8554B0, [0, 0, 0, 0, 0x0700_0000, 0, 0]);
        assert_eq!(
            R624HI_521520_8574D0,
            [0x118, 0xE9, 0xEA, 0x14F, 0x151, 0, 0xEB]
        );

        let run = |arg: u32,
                   be4: u32,
                   n: usize,
                   all: u32,
                   only: u32,
                   src: &[u32],
                   dst: &mut [u32],
                   clr: &mut [u32],
                   cnt: &mut u32| {
            let k = (arg & R624HI_521520_K_MASK) as usize;
            if be4 <= 1 {
                for i in 0..n {
                    if all == 0 || i as u32 == only {
                        dst[i] = src[128 * i + k];
                    }
                }
                for j in 0..n {
                    clr[128 * j + k] = 0;
                }
                *cnt = cnt.wrapping_add(1);
            }
        };

        let mut src = vec![0u32; 256];
        src[9] = R624HI_521520_SRC9_INPUTLIVE2;
        src[128 + 9] = 0x1234_5678;
        let mut dst = vec![0xAAu32; 2];
        let mut clr = vec![7u32; 256];
        let mut cnt = 0u32;
        run(9, 0, 2, 0, 0, &src, &mut dst, &mut clr, &mut cnt);
        assert_eq!(dst, vec![0x0700_0000, 0x1234_5678]);
        assert_eq!(clr[9], 0);
        assert_eq!(clr[128 + 9], 0);
        assert_eq!(clr[8], 7);
        assert_eq!(cnt, 1);

        // all != 0 and only == i: only row i is copied; every row is cleared.
        let mut dst = vec![0u32; 2];
        let mut clr = vec![7u32; 256];
        run(0x89, 1, 2, 1, 1, &src, &mut dst, &mut clr, &mut cnt);
        assert_eq!(dst, vec![0, 0x1234_5678]);
        assert_eq!(clr[9], 0);
        assert_eq!(clr[128 + 9], 0);
        assert_eq!(clr[200], 7);
        assert_eq!(cnt, 2);

        // Gate be4 > 1: no copy, no clear, no counter bump.
        let mut dst = vec![5u32; 2];
        let mut clr = vec![7u32; 256];
        run(9, 2, 2, 0, 0, &src, &mut dst, &mut clr, &mut cnt);
        assert_eq!(dst, vec![5, 5]);
        assert_eq!(clr[9], 7);
        assert_eq!(cnt, 2);
        // &0x7F mask: 0x109 -> 9.
        assert_eq!(0x109u32 & R624HI_521520_K_MASK, 9);
    }

    /// `sub_588378` model (Round 644 correction): the prologue loop at
    /// 0x58838e stores `u[11..1] = c[10..0]` (its bottom `test eax,eax; jge`
    /// runs one more time at eax=-1, writing c[0] to [esp+0x34]); `u[0]=1.0`.
    /// No uninitialised stack slot is read.  x87 keeps wider intermediates
    /// and rounds to f32 on every memory store; f64 arithmetic + `as f32`
    /// casts reproduced the dump-code oracle bits for all tested inputs.
    fn r644_588378_allpass(c: &[f32; 12]) -> [f32; 12] {
        let mut u = [0.0f32; 12];
        u[0] = 1.0;
        for k in 1..12 {
            u[k] = c[k - 1];
        }
        let mut raw = [0.0f32; 12];
        let mut out = [0.0f32; 12];
        for m in 0..12 {
            let mut t: f64 = -(c[11] as f64) * (u[11] as f64);
            for j in (0..=10).rev() {
                t -= (c[j] as f64) * (u[j] as f64);
                u[j + 1] = ((c[j] as f64) * t + (u[j] as f64)) as f32;
            }
            u[0] = t as f32;
            raw[m] = t as f32;
            let mut v: f64 = (t as f32) as f64;
            for j in 0..m {
                v -= (out[j] as f64) * (raw[m - 1 - j] as f64);
            }
            out[m] = v as f32;
        }
        out
    }

    #[test]
    fn r624hi_588378_allpass_temp_recursion_uninit_slot() {
        assert_pin(5);
        assert_eq!(R624HI_EAS[5], 0x0058_8378);
        assert_eq!(R624HI_SIZES[5], 192);
        assert_eq!(R624HI_588378_OUT_N, 12);
        assert_eq!(R624HI_588378_COEFF_OFF, 4);
        assert_eq!(R624HI_588378_LAST_OFF, 44);
        assert_eq!(R624HI_588378_ONE_BITS, 1.0f32.to_bits());

        // Round 644 correction: u[1] is c[0], not a caller residue.  The
        // copy loop's last iteration (eax=-1) reads c[0] into [esp+0x34].
        let close = |a: f32, b: f32| (a - b).abs() < 1e-5;

        let mut c = [0.0f32; 12];
        let zero = r644_588378_allpass(&c);
        assert!(zero.iter().all(|v| v.abs() < 1e-6));

        c[0] = 1.0;
        let o = r644_588378_allpass(&c);
        assert!(close(o[0], -1.0));
        assert!(o[1..].iter().all(|v| v.abs() < 1e-6));

        c = [0.0f32; 12];
        c[1] = 1.0;
        let o = r644_588378_allpass(&c);
        assert!(close(o[1], -1.0));
        assert!(o[0].abs() < 1e-6 && o[2..].iter().all(|v| v.abs() < 1e-6));

        c = [0.0f32; 12];
        c[11] = 1.0;
        let o = r644_588378_allpass(&c);
        assert!(close(o[11], -1.0));
        assert!(o[..11].iter().all(|v| v.abs() < 1e-6));
    }

    #[test]
    fn r644_v1_588378_dump_code_oracle_x87() {
        // Unicorn executed each dump's own 0x00588378 with scratch a1/a2
        // and the dump's own x87 instructions (546c28 not involved here).
        // 7/7 dumps gave these bit-exact outputs.  c=[0.25;12]:
        let c = [0.25f32; 12];
        assert_eq!(
            r644_588378_allpass(&c).map(f32::to_bits),
            [
                0xbf70_0000,
                0xbf9a_8000,
                0xbfb7_2000,
                0xbfca_5300,
                0xbfd1_b308,
                0xbfcc_655c,
                0xbfbb_3be4,
                0xbfa0_8de0,
                0xbf7f_a000,
                0xbf3a_0000,
                0xbef0_0001,
                0xbe80_0001
            ]
        );
        // c = [0.1,-0.2,0.3,-0.4,0.5,-0.6,0.7,-0.8,0.9,-1.0,1.1,-1.2] (unstable
        // all-pole recurrence: sensitive to the x87 rounding, 12 exact bits):
        let c2 = [
            0.1f32, -0.2, 0.3, -0.4, 0.5, -0.6, 0.7, -0.8, 0.9, -1.0, 1.1, -1.2,
        ];
        assert_eq!(
            r644_588378_allpass(&c2).map(f32::to_bits),
            [
                0x40b3_d70a,
                0xc162_1ff0,
                0x41ae_58cc,
                0xc1b5_8528,
                0x416b_69fc,
                0xbf2e_3258,
                0xc15a_26d5,
                0x41b2_a7c2,
                0xc1b1_d119,
                0x416f_4d89,
                0xc0c7_7ef3,
                0x3f95_0d2c
            ]
        );
        // c[0]=1 -> out0=-1, rest 0; c[11]=1 -> out[11]=-1, rest +0/-0.
        let mut c0 = [0.0f32; 12];
        c0[0] = 1.0;
        assert_eq!(
            r644_588378_allpass(&c0).map(f32::to_bits),
            [0xbf80_0000, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
        );
        let mut c11 = [0.0f32; 12];
        c11[11] = 1.0;
        assert_eq!(
            r644_588378_allpass(&c11).map(f32::to_bits),
            [0x8000_0000, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0xbf80_0000]
        );
    }

    #[test]
    fn r624hi_417a10_refresh_gate_and_fixed_phase_chain() {
        assert_pin(6);
        assert_eq!(R624HI_EAS[6], 0x0041_7A10);
        assert_eq!(R624HI_SIZES[6], 193);
        assert_eq!(R624HI_417A10_CACHE_OFF, 0x7C8);
        assert_eq!(R624HI_417A10_CUR_OFF, 0x778);
        assert_eq!(R624HI_417A10_FLAGS_OFF, 0x77F);
        assert_eq!(R624HI_417A10_ZERO_OFF, 0x470);
        assert_eq!(R624HI_417A10_WORD_OFF, 0x7FA);
        assert_eq!(R624HI_417A10_WORD_SHIFT, 16);
        assert_eq!(R624HI_417A10_LIMIT, 60);
        assert_eq!(R624HI_417A10_FLAG_BIT, 8);
        assert_eq!(R624HI_417A10_CALLS[0], 0x0041_7100);
        assert_eq!(R624HI_417A10_CALLS[9], 0x0041_BB10);

        let run = |cache_in: u32,
                   cur: u32,
                   flags: u8,
                   zero470: u32,
                   word: i32,
                   log: &mut Vec<u32>|
         -> u32 {
            let mut cache = cache_in;
            if cache != cur {
                if (flags & 8) != 0 && zero470 == 0 {
                    log.push(R624HI_417A10_REFRESH_EA);
                    return 0x1111;
                }
                cache = cur;
            }
            let _ = cache;
            let mut v = word >> 16;
            if v <= 0 {
                v = v.wrapping_neg();
            }
            if v > 60 {
                log.push(R624HI_417A10_REFRESH_EA);
            }
            for &c in &R624HI_417A10_CALLS[1..9] {
                log.push(c);
            }
            log.push(R624HI_417A10_CALLS[9]);
            0x2222
        };

        let mut log = Vec::new();
        assert_eq!(run(5, 5, 0, 1, 0, &mut log), 0x2222);
        assert_eq!(log.len(), 9);
        assert_eq!(log[0], 0x0041_AFD0);
        assert_eq!(log[8], 0x0041_BB10);

        log.clear();
        assert_eq!(run(5, 6, 8, 0, 0, &mut log), 0x1111);
        assert_eq!(log, vec![0x0041_7100]);

        log.clear();
        assert_eq!(run(5, 6, 0, 0, 0, &mut log), 0x2222);
        assert_eq!(log.len(), 9);

        // word >> 16: 60 does not refresh, 61 does; negatives use -v.
        log.clear();
        let _ = run(0, 0, 0, 0, 60 << 16, &mut log);
        assert_eq!(log.len(), 9);
        log.clear();
        let _ = run(0, 0, 0, 0, 61 << 16, &mut log);
        assert_eq!(log.len(), 10);
        assert_eq!(log[0], 0x0041_7100);
        log.clear();
        let _ = run(0, 0, 0, 0, -61 << 16, &mut log);
        assert_eq!(log.len(), 10);
        log.clear();
        let _ = run(0, 0, 0, 0, -60 << 16, &mut log);
        assert_eq!(log.len(), 9);
    }

    #[test]
    fn r624hi_4756e0_read_header_v2_and_fallback() {
        assert_pin(7);
        assert_eq!(R624HI_EAS[7], 0x0047_56E0);
        assert_eq!(R624HI_SIZES[7], 193);
        assert_eq!(R624HI_4756E0_MODE, "rb");
        assert_eq!(R624HI_4756E0_HEADER_WORD, 4);
        assert_eq!(R624HI_4756E0_HEADER_V2, 2);
        assert_eq!(R624HI_4756E0_BUF_BYTES, 300);
        assert_eq!(R624HI_4756E0_PATH_EA, 0x0059_453A);

        let run = |open: bool,
                   header: i32,
                   primary: i32,
                   fallback: i32,
                   log: &mut Vec<&'static str>|
         -> i32 {
            if !open {
                return 0;
            }
            log.push("read4");
            let v9 = header != 2;
            log.push("475630");
            log.push("fclose");
            if primary != 0 {
                return -1;
            }
            if v9 {
                log.push("4754E0");
                if fallback != 0 {
                    return -1;
                }
            }
            0
        };

        let mut log = Vec::new();
        assert_eq!(run(false, 1, 1, 1, &mut log), 0);
        assert!(log.is_empty());

        log.clear();
        assert_eq!(run(true, 2, 0, 7, &mut log), 0);
        assert_eq!(log, vec!["read4", "475630", "fclose"]);

        log.clear();
        assert_eq!(run(true, 1, 0, 0, &mut log), 0);
        assert_eq!(log, vec!["read4", "475630", "fclose", "4754E0"]);

        log.clear();
        assert_eq!(run(true, 1, 0, 9, &mut log), -1);
        log.clear();
        assert_eq!(run(true, 2, 5, 0, &mut log), -1);
        assert_eq!(log, vec!["read4", "475630", "fclose"]);
    }

    #[test]
    fn r624hi_49ca60_armed_threshold_side_effects() {
        assert_pin(8);
        assert_eq!(R624HI_EAS[8], 0x0049_CA60);
        assert_eq!(R624HI_SIZES[8], 193);
        assert_eq!(R624HI_49CA60_72B4D8, [0u32; 7]);
        assert_eq!(R624HI_49CA60_72B584, [0u32; 7]);
        assert_eq!(R624HI_49CA60_72B4F4_BITS, [0u32; 7]);
        assert_eq!(R624HI_49CA60_72B574_BITS, [0u32; 7]);
        assert_eq!(R624HI_49CA60_72B570_BITS, [0u32; 7]);
        assert_eq!(R624HI_49CA60_72B578_BITS, [0u32; 7]);
        assert_eq!(R624HI_49CA60_72B57C_BITS, [0u32; 7]);
        assert_eq!(R624HI_49CA60_7C4B80, [1u32; 7]);
        assert_eq!(R624HI_49CA60_7C4B40, [10u32; 7]);
        assert_eq!(R624HI_49CA60_MASK, 0x7FFF_FFFF);
        assert_eq!(R624HI_49CA60_RET, 2);

        struct St {
            d28: u32,
            f574: f32,
            f4f4: f32,
            d584: u32,
        }
        let run = |s: &mut St, probe: f32, log: &mut Vec<&'static str>| -> i32 {
            if (s.d28 & R624HI_49CA60_MASK) != 0 && probe > s.f574 {
                s.d28 = 0;
                s.d584 = 1;
                s.f4f4 += s.f574;
                log.push("451320");
                log.push("476b80");
                log.push("5057a0");
                log.push("49c440");
            }
            log.push("49c670");
            log.push("49c730");
            R624HI_49CA60_RET
        };

        let mut s = St {
            d28: 0,
            f574: 0.0,
            f4f4: 0.0,
            d584: 0,
        };
        let mut log = Vec::new();
        assert_eq!(run(&mut s, 0.0, &mut log), 2);
        assert_eq!(log, vec!["49c670", "49c730"]);
        assert_eq!((s.d28, s.f4f4, s.d584), (0, 0.0, 0));

        // sign bit only: masked as zero -> not armed.
        s.d28 = 0x8000_0000;
        log.clear();
        assert_eq!(run(&mut s, 10.0, &mut log), 2);
        assert_eq!(log, vec!["49c670", "49c730"]);

        s.d28 = 1;
        s.f574 = 0.25;
        log.clear();
        assert_eq!(run(&mut s, 0.25, &mut log), 2);
        assert_eq!(log, vec!["49c670", "49c730"]);
        log.clear();
        assert_eq!(run(&mut s, 0.5, &mut log), 2);
        assert_eq!(
            log,
            vec!["451320", "476b80", "5057a0", "49c440", "49c670", "49c730"]
        );
        assert_eq!(s.d28, 0);
        assert_eq!(s.d584, 1);
        assert_eq!(s.f4f4, 0.25);
        // disarmed now even with probe above the threshold.
        log.clear();
        assert_eq!(run(&mut s, 1.0, &mut log), 2);
        assert_eq!(log, vec!["49c670", "49c730"]);
    }

    #[test]
    fn r624hi_4f43f0_nine_float_copy_or_sign_flip() {
        assert_pin(9);
        assert_eq!(R624HI_EAS[9], 0x004F_43F0);
        assert_eq!(R624HI_SIZES[9], 193);
        assert_eq!(R624HI_4F43F0_DST_OFF, 0x34);
        assert_eq!(R624HI_4F43F0_SRC_OFF, 0xA4);
        assert_eq!(R624HI_4F43F0_N, 9);
        assert_eq!(R624HI_4F43F0_BYTES, 0x24);
        assert_eq!(R624HI_4F43F0_N * 4, R624HI_4F43F0_BYTES as usize);
        assert_eq!(
            R624HI_4F43F0_FLIP,
            [true, true, true, false, false, false, true, true, true]
        );

        let run = |src: [f32; 9], mode: u32| -> ([f32; 9], usize) {
            let mut dst = src;
            if mode != 0 {
                for i in 0..9 {
                    if R624HI_4F43F0_FLIP[i] {
                        dst[i] = -dst[i];
                    }
                }
                (dst, 13)
            } else {
                (dst, 0)
            }
        };
        let src = [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0];
        let (a, off_a) = run(src, 0);
        assert_eq!(off_a, 0);
        assert_eq!(a, src);
        let (b, off_b) = run(src, 1);
        assert_eq!(off_b, 13);
        assert_eq!(b, [-1.0, -2.0, -3.0, 4.0, 5.0, 6.0, -7.0, -8.0, -9.0]);
        // -0.0 flips to +0.0 preserving the sign-bit operation.
        let (z, _) = run([-0.0f32; 9], 1);
        assert_eq!(z[0].to_bits(), 0.0f32.to_bits());
        assert_eq!(z[3].to_bits(), (-0.0f32).to_bits());
    }

    #[test]
    fn r624hi_414fa0_two_stage_tag_43_44_flow() {
        assert_pin(10);
        assert_eq!(R624HI_EAS[10], 0x0041_4FA0);
        assert_eq!(R624HI_SIZES[10], 194);
        assert_eq!(R624HI_414FA0_87EE74, [0u32; 7]);
        assert_eq!(R624HI_414FA0_COUNTER_VA, 0x0087_EE74);
        assert_eq!(R624HI_414FA0_LIMIT, 14);
        assert_eq!(R624HI_414FA0_STEP, 4);
        assert_eq!(R624HI_414FA0_TAG_A, 43);
        assert_eq!(R624HI_414FA0_TAG_B, 44);
        assert_eq!(R624HI_414FA0_MODE, 2);
        assert_eq!(R624HI_414FA0_CALLS.len(), 8);

        let run = |c0: i32, after_first: Option<i32>, log: &mut Vec<&'static str>| -> i32 {
            if c0 + 4 >= 14 {
                return c0 + 4;
            }
            log.push("413e80");
            log.push("413550:43");
            log.push("41d060");
            log.push("413f90:1");
            log.push("413330:0:1");
            if after_first.unwrap_or(c0) + 4 >= 14 {
                log.push("413da0:1");
                return 0x7777;
            }
            log.push("413ef0:2");
            log.push("413f20");
            log.push("413550:44");
            log.push("413f90:0");
            log.push("413330:0:0");
            0x8888
        };

        let mut log = Vec::new();
        assert_eq!(run(10, None, &mut log), 14);
        assert!(log.is_empty());
        log.clear();
        assert_eq!(run(9, None, &mut log), 0x8888);
        assert_eq!(
            log,
            vec![
                "413e80",
                "413550:43",
                "41d060",
                "413f90:1",
                "413330:0:1",
                "413ef0:2",
                "413f20",
                "413550:44",
                "413f90:0",
                "413330:0:0"
            ]
        );
        log.clear();
        assert_eq!(run(0, None, &mut log), 0x8888);
        log.clear();
        assert_eq!(run(0, Some(10), &mut log), 0x7777);
        assert_eq!(
            log,
            vec![
                "413e80",
                "413550:43",
                "41d060",
                "413f90:1",
                "413330:0:1",
                "413da0:1"
            ]
        );
        log.clear();
        assert_eq!(run(0, Some(9), &mut log), 0x8888);
        assert!(log.contains(&"413ef0:2"));
    }

    #[test]
    fn r624hi_424a70_index_window_rare_branch_sink() {
        assert_pin(11);
        assert_eq!(R624HI_EAS[11], 0x0042_4A70);
        assert_eq!(R624HI_SIZES[11], 194);
        assert_eq!(R624HI_424A70_7C4BEC, [0u32; 7]);
        assert_eq!(R624HI_424A70_5CF0BC, [5, 5, 5, 5, 5, 0xFFFF_FFFF, 5]);
        assert_eq!(R624HI_424A70_INDEX_OFF, 0xF8);
        assert_eq!(R624HI_424A70_INDEX_LO, 652);
        assert_eq!(R624HI_424A70_INDEX_HI, 945);
        assert_eq!(R624HI_424A70_INDEX_LO, 0x28C);
        assert_eq!(R624HI_424A70_INDEX_HI, 0x3B1);
        assert_eq!(R624HI_424A70_DIV, 4000);
        assert_eq!(R624HI_424A70_DIV, 0xFA0);
        assert_eq!(R624HI_424A70_REM_LIMIT, 3990);
        assert_eq!(R624HI_424A70_REM_LIMIT, 0xF96);
        assert_eq!(R624HI_424A70_MASK6 + 1, R624HI_424A70_BIAS);

        #[derive(Debug, PartialEq)]
        enum Out {
            Base(u32),
            Quot(u32),
            Sink([u32; 5]),
        }
        let run = |idx: i32,
                   flag: bool,
                   ebx_arg: u32,
                   rng: &mut dyn FnMut() -> u64,
                   log: &mut Vec<&'static str>|
         -> Out {
            const BASE: u32 = 0x1234_0000;
            if !(R624HI_424A70_INDEX_LO..=R624HI_424A70_INDEX_HI).contains(&idx) {
                return Out::Base(BASE);
            }
            let r = rng();
            log.push("r1");
            let q = (r / 4000) as u32;
            let rem = (r % 4000) as u32;
            if rem <= R624HI_424A70_REM_LIMIT {
                return Out::Quot(q);
            }
            let r2 = rng();
            log.push("r2");
            let first = ((r2 as u32) & 0x3F) + 0x40;
            let second = rng();
            log.push("r3");
            let second = ((second as u32) & 0x3F) + 0x40;
            let third = if flag {
                if ebx_arg != 0 {
                    R624HI_424A70_LOW
                } else {
                    R624HI_424A70_HIGH
                }
            } else {
                (rng() as u32) % 0xFFFF
            };
            Out::Sink([R624HI_424A70_5CF0BC[0], 3, second, third, first])
        };

        let mut log = Vec::new();
        let mut rng = || -> u64 {
            panic!("RNG must not run outside 652..=945");
        };
        assert_eq!(
            run(651, false, 0, &mut rng, &mut log),
            Out::Base(0x1234_0000)
        );
        assert_eq!(
            run(946, false, 0, &mut rng, &mut log),
            Out::Base(0x1234_0000)
        );
        assert!(log.is_empty());

        // rem <= 3990 -> quotient path.
        let mut rng = || 2 * 4000 + 100u64;
        assert_eq!(run(652, false, 0, &mut rng, &mut log), Out::Quot(2));
        assert_eq!(log, vec!["r1"]);

        // rem > 3990 -> rare sink with two masked 6-bit values + bias.
        log.clear();
        let mut seq = [3999u64, 0x45u64, 0x10u64, 0x1Fu64];
        let mut pos = 0usize;
        let mut rng = || {
            let v = seq[pos];
            pos += 1;
            v
        };
        let out = run(945, false, 0, &mut rng, &mut log);
        assert_eq!(log, vec!["r1", "r2", "r3"]);
        // first=0x45&0x3f+0x40=69; second=0x10&0x3f+0x40=80; third=0x1f%0xffff
        assert_eq!(out, Out::Sink([5, 3, 80, 0x1F, 69]));

        log.clear();
        let mut seq = [3999u64, 0x45u64, 0x10u64];
        let mut pos = 0usize;
        let mut rng = || {
            let v = seq[pos];
            pos += 1;
            v
        };
        let out = run(700, true, 1, &mut rng, &mut log);
        assert_eq!(log, vec!["r1", "r2", "r3"]);
        assert_eq!(out, Out::Sink([5, 3, 80, 0xC000, 69]));
        let mut seq = [3999u64, 0x45u64, 0x45u64];
        let mut pos = 0usize;
        let mut rng = || {
            let v = seq[pos];
            pos += 1;
            v
        };
        let out = run(700, true, 0, &mut rng, &mut log);
        assert_eq!(out, Out::Sink([5, 3, 69, 0x3FFF, 69]));
    }

    #[test]
    fn r624hi_4c0630_time_window_and_mode_halving() {
        assert_pin(12);
        assert_eq!(R624HI_EAS[12], 0x004C_0630);
        assert_eq!(R624HI_SIZES[12], 194);
        assert_eq!(R624HI_4C0630_BASE, 900);
        assert_eq!(R624HI_4C0630_MIN, 200);
        assert_eq!(R624HI_4C0630_ADD, 7000);
        assert_eq!(R624HI_4C0630_MAX, 10000);
        assert_eq!(R624HI_4C0630_TAG_POS, 45);
        assert_eq!(R624HI_4C0630_TAG_NEG, 315);
        assert_eq!(R624HI_4C0630_BASE, 0x384);
        assert_eq!(R624HI_4C0630_MIN, 0xC8);
        assert_eq!(R624HI_4C0630_ADD, 0x1B58);
        assert_eq!(R624HI_4C0630_MAX, 0x2710);
        assert_eq!(R624HI_4C0630_TAG_POS, 0x2D);
        assert_eq!(R624HI_4C0630_TAG_NEG, 0x13B);

        // Returns (a4 in eax on the success path, [tag, d, h]).
        let run = |gate: bool,
                   raw: f32,
                   a2: u32,
                   a3: i32,
                   a4: u32,
                   log: &mut Vec<&'static str>|
         -> (u32, [i32; 3]) {
            log.push("4C14E0");
            if !gate {
                return (a4, [0; 3]);
            }
            log.push("4C18C0");
            log.push("546C28");
            let v = raw as i32; // integer-valued probes only (fistp)
            if v == 0 {
                return (a4, [0; 3]);
            }
            let mut d = 900i32.wrapping_sub(v.wrapping_mul(2));
            if (d as u32) < 200 {
                d = 200;
            }
            let mut h = v.wrapping_mul(16).wrapping_add(7000);
            if h > 10000 {
                h = 10000;
            }
            let tag = if a3 > 0 { 45 } else { 315 };
            if a2 == 0 {
                h >>= 1;
                d = ((d as u32) >> 1) as i32;
            }
            if a2 == 2 {
                h >>= 1;
            }
            log.push("4C1760");
            (a4, [tag, d, h])
        };

        let mut log = Vec::new();
        let (r, t) = run(true, 5.0, 1, 1, 0x1234, &mut log);
        assert_eq!(r, 0x1234);
        assert_eq!(t, [45, 890, 7080]);
        assert_eq!(log, vec!["4C14E0", "4C18C0", "546C28", "4C1760"]);
        log.clear();
        assert_eq!(run(true, 5.0, 0, 1, 0, &mut log).1, [45, 445, 3540]);
        log.clear();
        assert_eq!(run(true, 5.0, 2, 1, 0, &mut log).1, [45, 890, 3540]);
        log.clear();
        assert_eq!(run(true, 5.0, 1, 0, 0, &mut log).1, [315, 890, 7080]);

        // d = 900-2v; unsigned clamp at 200; h = 16v+7000 clamped to 10000.
        log.clear();
        assert_eq!(run(true, 400.0, 1, 1, 0, &mut log).1[1], 200);
        assert_eq!(run(true, 450.0, 1, 1, 0, &mut log).1[1], 200);
        assert_eq!(run(true, 451.0, 1, 1, 0, &mut log).1[1], -2);
        assert_eq!(run(true, 451.0, 1, 1, 0, &mut log).1[2], 10000);
        assert_eq!(run(true, 200.0, 1, 1, 0, &mut log).1, [45, 500, 10000]);
        assert_eq!(run(true, 200.0, 2, 1, 0, &mut log).1, [45, 500, 5000]);

        log.clear();
        let _ = run(true, 0.0, 1, 1, 0, &mut log);
        assert_eq!(log, vec!["4C14E0", "4C18C0", "546C28"]);
        log.clear();
        let _ = run(false, 5.0, 1, 1, 0, &mut log);
        assert_eq!(log, vec!["4C14E0"]);
    }

    #[test]
    fn r624hi_527bc0_vector_gate_and_counted_reset() {
        assert_pin(13);
        assert_eq!(R624HI_EAS[13], 0x0052_7BC0);
        assert_eq!(R624HI_SIZES[13], 194);
        assert_eq!(R624HI_527BC0_8981AC, [0u32; 7]);
        assert_eq!(R624HI_527BC0_8981B0, [0u32; 7]);
        assert_eq!(R624HI_527BC0_8981B4, [0u32; 7]);
        assert_eq!(R624HI_527BC0_D59EF05_BITS, [0x3FE8_0000_0000_0000; 7]);
        assert_eq!(R624HI_527BC0_D59EF0D_BITS, [0x3FD0_0000_0000_0000; 7]);
        assert_eq!(f64::from_bits(R624HI_527BC0_D59EF05_BITS[0]), 0.75);
        assert_eq!(f64::from_bits(R624HI_527BC0_D59EF0D_BITS[0]), 0.25);
        assert_eq!(R624HI_527BC0_VEC_OFF, 0x18);
        assert_eq!(R624HI_527BC0_COUNT_OFF, 0x7A);
        assert_eq!(R624HI_527BC0_PTR_OFF, 0x7C);
        assert_eq!(R624HI_527BC0_CALLS, [0x0054_7090, 0x0054_B9B0, 0x0052_77D0]);
        assert_eq!(R624HI_527BC0_SHIFT, 1);

        let scaled = |t: f64| -> f32 {
            (t * f64::from_bits(R624HI_527BC0_D59EF05_BITS[0])
                + f64::from_bits(R624HI_527BC0_D59EF0D_BITS[0])) as f32
        };
        assert_eq!(scaled(1.0), 1.0);
        assert_eq!(scaled(0.0), 0.25);
        assert_eq!(scaled(-1.0), -0.5);

        let run = |v: [u32; 3],
                   count: u8,
                   samples: &[f64],
                   outs: &mut Vec<Option<(u8, u32)>>,
                   log: &mut Vec<u32>|
         -> u32 {
            const BASE: u32 = 0x55AA_0000;
            if v.iter().any(|x| (x & 0x7FFF_FFFF) != 0) {
                log.push(0x0054_7090);
                for i in 0..count as usize {
                    let _s = (samples[i] * 0.75 + 0.25) as f32;
                    log.push(0x0054_B9B0);
                    log.push(0x0052_77D0);
                    if let Some((_b, w)) = outs[i] {
                        outs[i] = Some((0, ((w as i32) >> 1) as u32));
                    }
                }
            }
            BASE
        };

        let mut outs = vec![Some((7u8, 9u32)), Some((3u8, 10u32))];
        let mut log = Vec::new();
        let base = run([1, 0, 0], 2, &[1.0, 0.0], &mut outs, &mut log);
        assert_eq!(base, 0x55AA_0000);
        assert_eq!(
            log,
            vec![
                0x0054_7090,
                0x0054_B9B0,
                0x0052_77D0,
                0x0054_B9B0,
                0x0052_77D0
            ]
        );
        assert_eq!(outs, vec![Some((0, 4)), Some((0, 5))]);

        // -0.0 bits (0x80000000) masked by 0x7FFFFFFF are all zero -> no work.
        let mut outs = vec![Some((7u8, 9u32)), None];
        let mut log = Vec::new();
        let _ = run(
            [0x8000_0000, 0x8000_0000, 0x8000_0000],
            2,
            &[1.0, 0.0],
            &mut outs,
            &mut log,
        );
        assert!(log.is_empty());
        assert_eq!(outs, vec![Some((7, 9)), None]);

        // Count 0 -> gate and 547090 still run, loop body does nothing.
        let mut log = Vec::new();
        let _ = run([0, 0, 1], 0, &[], &mut outs, &mut log);
        assert_eq!(log, vec![0x0054_7090]);
        // If only the third component is set, the gate also opens.
        let mut log = Vec::new();
        let _ = run([0, 0, 1], 0, &[], &mut outs, &mut log);
        assert_eq!(log.len(), 1);
    }
}
