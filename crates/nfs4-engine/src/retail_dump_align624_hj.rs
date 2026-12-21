//! Round 624 Batch HJ -- dump-numeric alignment of 14 functions (194-198 B).
//!
//! All code pins, immediates, globals and table snapshots below come from the
//! seven sparse read-only process dumps loaded through
//! `tools/research/dump_align_kit.py` (ranges sidecars, never indexed by VA).
//! `kit.code_pin(ea, size)` says all 14 bodies are byte-identical in 7/7 dumps;
//! the SHA-256/FNV-64 pins are in the tables. Dump snapshots whose values are
//! state-dependent are named `*_DUMP` with the seven-dump order
//! pairfinal,gstatecheck,gstatecheck2,inputlive,inputlive2,dialog,pause.
//!
//! The tests are table-driven models of the disassembled control flow. They
//! pin observed global/table values where the captures contain them and use
//! synthetic inputs for paths the captures never enter (observed states are
//! called out in each test).

#![allow(dead_code)]

pub const R624_HJ_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R624_HJ_NAMES: [&str; 14] = [
    "sub_53FFC0",
    "sub_420900",
    "sub_429F20",
    "sub_47B850",
    "sub_5175A0",
    "sub_53A6E0",
    "sub_414640",
    "sub_4CF3C0",
    "sub_4175F0",
    "sub_4C2670",
    "sub_4EA920",
    "sub_502600",
    "sub_42C5E0",
    "sub_4F44C0",
];

pub const R624_HJ_EAS: [u32; 14] = [
    0x0053_FFC0,
    0x0042_0900,
    0x0042_9F20,
    0x0047_B850,
    0x0051_75A0,
    0x0053_A6E0,
    0x0041_4640,
    0x004C_F3C0,
    0x0041_75F0,
    0x004C_2670,
    0x004E_A920,
    0x0050_2600,
    0x0042_C5E0,
    0x004F_44C0,
];

pub const R624_HJ_SIZES: [u16; 14] = [
    194, 195, 195, 195, 195, 195, 196, 196, 197, 197, 197, 197, 198, 198,
];

pub const R624_HJ_CODE_SHA256: [&str; 14] = [
    "823c077cb7df64cc36c55857395351c38e106dcf13c4d878070b61cc4a562f12",
    "f68e584b16f7c75694da7667302e332d35c9bf1d266f5285b3bfe147fc4f7f91",
    "12c986a3f74985615b0b633ba455fef362ce8245da8d2f5b5b5efc314c1a4ac1",
    "549b1034a790ddbb85a1b19dad03b8f8545d438fe69156fd1ad7ae07fb4c7b04",
    "ff334d9181a18b074dcb89f9722b14d70b3723628771b2513dee76973fda9828",
    "859ca89a53b7698016f87b8dc8216da96b96ebac9ab0561e0a3f3b5f98b96774",
    "1e0438de03e2527eeb7aa96dff5b3d6e263308c1df5d2d95d0fe39654f8b0714",
    "87d3ddf65178302b1dd8f154f50acea16673da0f7d52a59362d545205e701216",
    "8ae591bac42930ff8bad8b61c3be0cdf797f982c1deedbbe2aca8e230112d9dd",
    "66e68bc5df660f547419a3b692b8e3224c178bde25c248da01955374de3f4eb8",
    "f377b8fcb71fc87c287dcb7c5ce6a849c08166295e7601d31c3c9f93cfa4f64e",
    "d16b1ecf498d46b026ab387bd42dd0d121d434e52645f5a8fb491584b8f04dbd",
    "7ccd337ce2cb981fcddd85927301c6c732deaccc2f245893b7e8632c99ff1fef",
    "cb4b31fdabb53104d544d0752ed97f5e3281783bf69d6d88f01a0b7595b1a50b",
];

pub const R624_HJ_CODE_FNV64: [u64; 14] = [
    0xD9C4_24D2_7862_86F8,
    0x0DD5_B244_B73A_9832,
    0x7D8B_06DC_2E1F_B87F,
    0xC02C_6A8A_CB5C_796D,
    0xEB13_0675_206D_433A,
    0xF3C0_C6F2_4A00_225D,
    0xD434_D3A9_E8C8_FED3,
    0x11F1_07EB_0B46_4459,
    0xCD95_53A5_4C31_E692,
    0x374F_3BFF_E968_5C22,
    0x8540_D751_0B6D_405E,
    0x5EA1_1C07_40C3_5245,
    0x2D29_30EC_9D48_81CB,
    0xE0D2_EE7A_C120_64C8,
];

// ---------------------------------------------------------------------------
// sub_53FFC0: "%shud.qfs" lookup; mode==1 selects "splb" else "scrb";
// two 0x53E520 submissions (second only when arg==0); restores old handle.
// ---------------------------------------------------------------------------
pub const R624_HJ_53FFC0_HUD_FMT: &str = "%shud.qfs";
pub const R624_HJ_53FFC0_SPLB: &str = "splb";
pub const R624_HJ_53FFC0_SRCB: &str = "scrb";
pub const R624_HJ_53FFC0_FMT_VA: u32 = 0x005A_9B60;
pub const R624_HJ_53FFC0_SPLB_VA: u32 = 0x005A_9B6A;
pub const R624_HJ_53FFC0_SRCB_VA: u32 = 0x005A_9B6F;
pub const R624_HJ_53FFC0_HANDLE_VA: u32 = 0x0072_9290;
pub const R624_HJ_53FFC0_MODE_VA: u32 = 0x007C_4BEC;
pub const R624_HJ_53FFC0_WIDTH_VA: u32 = 0x008B_0FA4;
pub const R624_HJ_53FFC0_HANDLE_DUMP: [u32; 7] = [0, 0, 0, 0, 0, 0x0321_D740, 0];
pub const R624_HJ_53FFC0_MODE_DUMP: [u32; 7] = [0; 7];
pub const R624_HJ_53FFC0_WIDTH_DUMP: [u32; 7] = [4, 4, 4, 4, 4, 0, 0];
pub const R624_HJ_53FFC0_PREFIX_INDEX: u32 = 11;
pub const R624_HJ_53FFC0_HANDLE_ARG: u32 = 16;

// ---------------------------------------------------------------------------
// sub_420900: random draw from the 99-entry CD-track pool; lazily rebuilds
// [1..=total] and moves the drawn entry to the removed tail.
// ---------------------------------------------------------------------------
pub const R624_HJ_420900_COUNT_VA: u32 = 0x005C_EA4C;
pub const R624_HJ_420900_CACHED_VA: u32 = 0x005C_EA50;
pub const R624_HJ_420900_POOL_VA: u32 = 0x005C_E8C0;
pub const R624_HJ_420900_POOL_DWORDS: usize = 99;
pub const R624_HJ_420900_COUNT_DUMP: [u32; 7] = [0; 7];
pub const R624_HJ_420900_CACHED_DUMP: [u32; 7] = [0; 7];
pub const R624_HJ_420900_POOL_SHA256: &str =
    "58553b15fb3888e443e29fff5663675b8f70e37f0ea6c54076489d6ff04c1032";

// ---------------------------------------------------------------------------
// sub_429F20: 128 * 196605 busy loop, then optional audio/init teardown and
// two 0x430130 calls; snapshots 5AEBFC/5AEC00 into 7C3D00/7C3D04, sets bytes.
// ---------------------------------------------------------------------------
pub const R624_HJ_429F20_OUTER: i32 = 127; // 0x7F -> 128 iterations
pub const R624_HJ_429F20_INNER: u32 = 0x0002_FFFD; // 196605
pub const R624_HJ_429F20_5AEBF4_VA: u32 = 0x005A_EBF4;
pub const R624_HJ_429F20_5CF094_VA: u32 = 0x005C_F094;
pub const R624_HJ_429F20_5AEBF1_VA: u32 = 0x005A_EBF1;
pub const R624_HJ_429F20_5AEBF2_VA: u32 = 0x005A_EBF2;
pub const R624_HJ_429F20_5AEBFC_VA: u32 = 0x005A_EBFC;
pub const R624_HJ_429F20_5AEC00_VA: u32 = 0x005A_EC00;
pub const R624_HJ_429F20_7C3D00_VA: u32 = 0x007C_3D00;
pub const R624_HJ_429F20_7C3D04_VA: u32 = 0x007C_3D04;
pub const R624_HJ_429F20_5AEBF4_DUMP: [u8; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R624_HJ_429F20_5CF094_DUMP: [u8; 7] = [1, 1, 1, 1, 1, 0, 1];
pub const R624_HJ_429F20_5AEBFC_DUMP: [u32; 7] = [100, 100, 100, 100, 100, 97, 97];
pub const R624_HJ_429F20_5AEC00_DUMP: [u32; 7] = [100, 100, 100, 100, 100, 127, 97];
pub const R624_HJ_429F20_7C3D00_DUMP: [u32; 7] = [100, 100, 100, 100, 100, 97, 97];
pub const R624_HJ_429F20_7C3D04_DUMP: [u32; 7] = [100, 100, 100, 100, 100, 97, 97];
pub const R624_HJ_429F20_BYTES_DUMP: [u8; 7] = [1, 1, 1, 1, 1, 1, 1];

// ---------------------------------------------------------------------------
// sub_47B850: two-word hover state at +0xAC/+0xAE; state 13 activates and
// dispatches 0x47B400, other states recompute and clear +0xAE.
// ---------------------------------------------------------------------------
pub const R624_HJ_47B850_HIT_OFF: usize = 0xAC; // 172
pub const R624_HJ_47B850_ACTIVE_OFF: usize = 0xAE; // 174
pub const R624_HJ_47B850_HOVER_STATE: i32 = 13;

// ---------------------------------------------------------------------------
// sub_5175A0: length gate 250 then 7-arg indirect send with opcode 134
// (a1 object, payload from a1+0x38) or 135 (global 0x8535E8); sign bit failure.
// ---------------------------------------------------------------------------
pub const R624_HJ_5175A0_MAX_LEN: i32 = 250; // 0xFA
pub const R624_HJ_5175A0_OP_PAYLOAD: u32 = 134; // 0x86
pub const R624_HJ_5175A0_OP_GLOBAL: u32 = 135; // 0x87
pub const R624_HJ_5175A0_PAYLOAD_OFF: usize = 56; // 0x38
pub const R624_HJ_5175A0_CTX_VA: u32 = 0x0085_35EC;
pub const R624_HJ_5175A0_GLOBAL_PAYLOAD_VA: u32 = 0x0085_35E8;
pub const R624_HJ_5175A0_FAIL_VA: u32 = 0x0082_650E;
pub const R624_HJ_5175A0_FN_PTR_VA: u32 = 0x0082_5E24;
pub const R624_HJ_5175A0_ZERO_DUMP: [u32; 7] = [0; 7];

// ---------------------------------------------------------------------------
// sub_53A6E0: capability refresh from 0x517470(2/3/4) only for mode==2;
// mode 0/1 clears CC[0] and selects menu index 0.
// ---------------------------------------------------------------------------
pub const R624_HJ_53A6E0_MODE_VA: u32 = 0x0082_651C;
pub const R624_HJ_53A6E0_CC_VA: u32 = 0x005C_33CC;
pub const R624_HJ_53A6E0_CE_VA: u32 = 0x005C_33CE;
pub const R624_HJ_53A6E0_D0_VA: u32 = 0x005C_33D0;
pub const R624_HJ_53A6E0_PTR_VA: u32 = 0x008A_F08C;
pub const R624_HJ_53A6E0_PTR_VALUE: u32 = 0x008A_F088;
pub const R624_HJ_53A6E0_MODE_DUMP: [u32; 7] = [0; 7];
pub const R624_HJ_53A6E0_WORDS_DUMP: [u16; 7] = [1; 7];
pub const R624_HJ_53A6E0_TARGET_DUMP: [u32; 7] = [0; 7];

// ---------------------------------------------------------------------------
// sub_414640: 16 records x 9 dwords; fields at +1/+2,+3/+4,+5/+6,+7/+8 are
// released when the value field (+2+2j) is non-zero and record[0] != -1.
// ---------------------------------------------------------------------------
pub const R624_HJ_414640_TABLE_VA: u32 = 0x005C_CB98;
pub const R624_HJ_414640_RECORDS: usize = 16;
pub const R624_HJ_414640_STRIDE: usize = 9;
pub const R624_HJ_414640_TABLE_DWORDS: usize = 144;
pub const R624_HJ_414640_TABLE_SHA256: &str =
    "1a0295f4bf5986c5f74eca9153a6a4cb10b073a01a76ba4a457fd862c78966a4";

// ---------------------------------------------------------------------------
// sub_4CF3C0: gate on class != 16 and tick window, or class != 1 with mode 2;
// 0x4CF490 -> 0x43C660(class) flags 0x20 picks 0x4CF750 else 0x4CF560.
// ---------------------------------------------------------------------------
pub const R624_HJ_4CF3C0_FLAG_VA: u32 = 0x0082_8FDC;
pub const R624_HJ_4CF3C0_BASE_VA: u32 = 0x0082_8FE8;
pub const R624_HJ_4CF3C0_B64_VA: u32 = 0x0085_3B64;
pub const R624_HJ_4CF3C0_B5C_VA: u32 = 0x0085_3B5C;
pub const R624_HJ_4CF3C0_MODE_VA: u32 = 0x007C_4BE4;
pub const R624_HJ_4CF3C0_T958_VA: u32 = 0x0066_1958;
pub const R624_HJ_4CF3C0_T950_VA: u32 = 0x0066_1950;
pub const R624_HJ_4CF3C0_FLAG_DUMP: [u32; 7] = [0, 0, 0, 0, 0, 0, 1];
pub const R624_HJ_4CF3C0_B64_DUMP: [u32; 7] = [512, 512, 512, 512, 512, 0, 512];
pub const R624_HJ_4CF3C0_B5C_DUMP: [u32; 7] = [559, 466, 468, 669, 674, 0, 470];
pub const R624_HJ_4CF3C0_MODE_DUMP: [u32; 7] = [0; 7];
pub const R624_HJ_4CF3C0_CLASS_FIELD_DUMP: [u32; 7] = [0; 7];
pub const R624_HJ_4CF3C0_T958_PAIRFINAL: [u32; 8] = [0; 8];
pub const R624_HJ_4CF3C0_T958_PAUSE: [u32; 8] = [0x0065_F1D0, 0, 0, 0, 0, 0, 0, 0];
pub const R624_HJ_4CF3C0_T950_PAIRFINAL: [u32; 8] = [0x0065_B030, 0, 0, 0, 0, 0, 0, 0];
pub const R624_HJ_4CF3C0_T950_DIALOG: [u32; 8] = [0; 8];
pub const R624_HJ_4CF3C0_T950_PAUSE: [u32; 8] = [0x0065_B030, 0, 0x0065_F1D0, 0, 0, 0, 0, 0];
pub const R624_HJ_4CF3C0_CLASS2_PTR: u32 = 0x0065_B030;
pub const R624_HJ_4CF3C0_CLASS23_PTR: u32 = 0x0065_F1D0;
pub const R624_HJ_4CF3C0_CLASS2_VALUE: u32 = 2;
pub const R624_HJ_4CF3C0_CLASS23_VALUE: u32 = 23;

// ---------------------------------------------------------------------------
// sub_4175F0: update 0x6B4/0x6B8 when |0x6B8-0xF4|>=2, or |0x7FA>>16|<=2,
// or |0x820| >= 0.4470300078392029; then report tick > 0x6B4 + 8.
// ---------------------------------------------------------------------------
pub const R624_HJ_4175F0_MARK_OFF: usize = 0x6B4;
pub const R624_HJ_4175F0_LAST_OFF: usize = 0x6B8;
pub const R624_HJ_4175F0_SRC_OFF: usize = 0xF4;
pub const R624_HJ_4175F0_SHIFT_OFF: usize = 0x7FA;
pub const R624_HJ_4175F0_FLOAT_OFF: usize = 0x820;
pub const R624_HJ_4175F0_TICK_VA: u32 = 0x0085_3B5C;
pub const R624_HJ_4175F0_THRESHOLD_BITS: u32 = 0x3EE4_E11E;
pub const R624_HJ_4175F0_THRESHOLD_VA: u32 = 0x0059_1E1C;
pub const R624_HJ_4175F0_TICK_DUMP: [u32; 7] = [559, 466, 468, 669, 674, 0, 470];
pub const R624_HJ_4175F0_WAIT: u32 = 8;

// ---------------------------------------------------------------------------
// sub_4C2670: title picker "EGFSIWU\0" indexed by 0x8287B8; fallback '6'
// when 0x505340()!=0 and the byte is zero; handle "back" and store i16 at 0x741D7C.
// ---------------------------------------------------------------------------
pub const R624_HJ_4C2670_LITERAL_VA: u32 = 0x005B_9C60;
pub const R624_HJ_4C2670_LITERAL: [u8; 8] = *b"EGFSIWU\0";
pub const R624_HJ_4C2670_INDEX_VA: u32 = 0x0082_87B8;
pub const R624_HJ_4C2670_STORE_VA: u32 = 0x0074_1D7C;
pub const R624_HJ_4C2670_FMT_VA: u32 = 0x0059_8C89;
pub const R624_HJ_4C2670_FMT: &str = "%stitle_%c.qfs";
pub const R624_HJ_4C2670_BACK_VA: u32 = 0x0059_8C98;
pub const R624_HJ_4C2670_BACK: &str = "back";
pub const R624_HJ_4C2670_FALLBACK: u8 = b'6'; // 0x36
pub const R624_HJ_4C2670_INDEX_DUMP: [u32; 7] = [0; 7];
pub const R624_HJ_4C2670_STORE_DUMP: [u32; 7] = [1; 7];

// ---------------------------------------------------------------------------
// sub_4EA920: init gate. 0x826518==0 -> 1; word 0x82650C==0 requires
// word 0x8264CE==1; else requires 0x7C4D3C, 0x4EA890, 0x4F2EA0 and !0x8264CA;
// activates: 0x7C4D3C=1, 0x4EA5E0, 0x547C8C(&0x8264FC,16), 0x4FBF90(0x3C,1,cb).
// ---------------------------------------------------------------------------
pub const R624_HJ_4EA920_G518_VA: u32 = 0x0082_6518;
pub const R624_HJ_4EA920_W50C_VA: u32 = 0x0082_650C;
pub const R624_HJ_4EA920_W4CE_VA: u32 = 0x0082_64CE;
pub const R624_HJ_4EA920_STATE_VA: u32 = 0x007C_4D3C;
pub const R624_HJ_4EA920_W4CA_VA: u32 = 0x0082_64CA;
pub const R624_HJ_4EA920_MODE_VA: u32 = 0x0082_651C;
pub const R624_HJ_4EA920_BLOCK_VA: u32 = 0x0082_64FC;
pub const R624_HJ_4EA920_G518_DUMP: [u32; 7] = [0; 7];
pub const R624_HJ_4EA920_W50C_DUMP: [u16; 7] = [1; 7];
pub const R624_HJ_4EA920_W4CE_DUMP: [u16; 7] = [0; 7];
pub const R624_HJ_4EA920_STATE_DUMP: [u32; 7] = [0; 7];
pub const R624_HJ_4EA920_W4CA_DUMP: [u16; 7] = [0; 7];
pub const R624_HJ_4EA920_MODE_DUMP: [u32; 7] = [0; 7];
pub const R624_HJ_4EA920_BLOCK_DUMP: [u32; 4] = [0; 4];
pub const R624_HJ_4EA920_CALLBACK: u32 = 0x0051_7890;

// ---------------------------------------------------------------------------
// sub_502600: scale the float at +0x50C. Positive: 0.5 when +0x4E4==1 and
// 0.9 when +0xE0 in {1,2}; negative: 0.75 and then 1.1 when +0xE0 in {1,2}.
// ---------------------------------------------------------------------------
pub const R624_HJ_502600_FLOAT_OFF: usize = 0x50C;
pub const R624_HJ_502600_FLAG_OFF: usize = 0x4E4;
pub const R624_HJ_502600_KIND_OFF: usize = 0xE0;
pub const R624_HJ_502600_POS_HALF_BITS: u32 = 0x3F00_0000; // 0.5
pub const R624_HJ_502600_POS_KIND_BITS: u32 = 0x3F66_6666; // 0.9f32
pub const R624_HJ_502600_NEG_BASE_BITS: u32 = 0x3F40_0000; // 0.75
pub const R624_HJ_502600_NEG_KIND_BITS: u32 = 0x3F8C_CCCD; // 1.1f32

// ---------------------------------------------------------------------------
// sub_42C5E0: 127*a3/655360 clamped to 127; indices 8/9 never touch globals;
// dword_5CF1F8[2*a1]==a2 keeps byte_5CF060[a1], otherwise writes it.
// ---------------------------------------------------------------------------
pub const R624_HJ_42C5E0_SHIFT: u32 = 7;
pub const R624_HJ_42C5E0_DIVISOR: i32 = 655_360; // 0xA0000
pub const R624_HJ_42C5E0_LIMIT: i32 = 127;
pub const R624_HJ_42C5E0_TABLE_VA: u32 = 0x005C_F1F8;
pub const R624_HJ_42C5E0_BYTES_VA: u32 = 0x005C_F060;
pub const R624_HJ_42C5E0_TABLE_PAIRFINAL: [i32; 24] = [
    -1, -1, -1, -1, 0, 0, 0, 0, -1, -1, -1, -1, 0, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
];
pub const R624_HJ_42C5E0_BYTES_PAIRFINAL: [u8; 32] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x66, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0,
];

// ---------------------------------------------------------------------------
// sub_4F44C0: copy 9 floats from +41 to +82; a2==0 copies all 9 unchanged and
// returns the original pointer, else negates lanes {0,1,2,6,7,8} and returns +82.
// ---------------------------------------------------------------------------
pub const R624_HJ_4F44C0_SRC_FLOAT: usize = 41; // bytes 0xA4
pub const R624_HJ_4F44C0_DST_FLOAT: usize = 82; // bytes 0x148
pub const R624_HJ_4F44C0_COUNT: usize = 9; // 0x24 bytes
pub const R624_HJ_4F44C0_SIGN_MASK: u32 = 0x8000_0000;
pub const R624_HJ_4F44C0_NEGATE: [bool; 9] =
    [true, true, true, false, false, false, true, true, true];

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_pin(i: usize) {
        assert_eq!(R624_HJ_NAMES.len(), 14);
        assert_eq!(R624_HJ_EAS.len(), 14);
        assert_eq!(R624_HJ_SIZES.len(), 14);
        assert_eq!(R624_HJ_CODE_SHA256[i].len(), 64);
        assert_ne!(R624_HJ_CODE_FNV64[i], 0);
        assert!(R624_HJ_EAS[i] >= 0x0040_0000);
    }

    #[test]
    fn r624hj_53ffc0_hud_handle_pick_and_restore() {
        assert_pin(0);
        assert_eq!(R624_HJ_EAS[0], 0x0053_FFC0);
        assert_eq!(R624_HJ_SIZES[0], 194);
        assert_eq!(R624_HJ_53FFC0_HUD_FMT, "%shud.qfs");
        assert_eq!(R624_HJ_53FFC0_HUD_FMT.len(), 9);
        assert_eq!(R624_HJ_53FFC0_SPLB, "splb");
        assert_eq!(R624_HJ_53FFC0_SRCB, "scrb");
        assert_eq!(R624_HJ_53FFC0_FMT_VA, 0x005A_9B60);
        assert_eq!(R624_HJ_53FFC0_SPLB_VA, 0x005A_9B6A);
        assert_eq!(R624_HJ_53FFC0_SRCB_VA, 0x005A_9B6F);
        assert_eq!(R624_HJ_53FFC0_HANDLE_DUMP, [0, 0, 0, 0, 0, 0x0321_D740, 0]);
        assert_eq!(R624_HJ_53FFC0_MODE_DUMP, [0u32; 7]);
        assert_eq!(R624_HJ_53FFC0_WIDTH_DUMP, [4, 4, 4, 4, 4, 0, 0]);
        assert_eq!(R624_HJ_53FFC0_PREFIX_INDEX, 11);
        assert_eq!(R624_HJ_53FFC0_HANDLE_ARG, 16);

        let run = |a1: u32,
                   mode: u32,
                   width: u32,
                   old: u32,
                   new_handle: u32,
                   log: &mut Vec<String>|
         -> (u32, u32, String, String) {
            let path = format!("{}hud.qfs", "P:");
            let tex = if mode == 1 {
                R624_HJ_53FFC0_SPLB
            } else {
                R624_HJ_53FFC0_SRCB
            };
            let mut global = old;
            global = new_handle;
            log.push(format!("global={global:08X}"));
            log.push(format!("53E520:0,4,{width},4,{a1}"));
            if a1 == 0 {
                // ebx is replaced by ecx=4 for the second submit.
                log.push("53E520:0,4,4,4,0".to_string());
            }
            if global != 0 {
                log.push(format!("545B30:{global:08X}"));
            }
            global = old;
            (old, global, path, tex.to_string())
        };

        let mut log = Vec::new();
        let (ret, global, path, tex) = run(0, 0, 4, 0x1111_2222, 0x3333_4444, &mut log);
        assert_eq!(ret, 0x1111_2222);
        assert_eq!(global, 0x1111_2222);
        assert_eq!(path, "P:hud.qfs");
        assert_eq!(tex, "scrb");
        assert_eq!(
            log,
            vec![
                "global=33334444",
                "53E520:0,4,4,4,0",
                "53E520:0,4,4,4,0",
                "545B30:33334444"
            ]
        );

        let mut log = Vec::new();
        let (ret, global, _, tex) = run(7, 1, 0, 0xAAAA_0001, 0, &mut log);
        assert_eq!(ret, 0xAAAA_0001);
        assert_eq!(global, 0xAAAA_0001);
        assert_eq!(tex, "splb");
        assert_eq!(log, vec!["global=00000000", "53E520:0,4,0,4,7"]);

        // Use the captured mode/width values for the observed frame.
        let mut log = Vec::new();
        let (_, global, _, tex) = run(
            0,
            R624_HJ_53FFC0_MODE_DUMP[0],
            R624_HJ_53FFC0_WIDTH_DUMP[0],
            0,
            0x0321_D740,
            &mut log,
        );
        assert_eq!(global, 0);
        assert_eq!(tex, "scrb");
        assert_eq!(log[3], "545B30:0321D740");
    }

    #[test]
    fn r624hj_420900_random_track_draw_and_removal() {
        assert_pin(1);
        assert_eq!(R624_HJ_EAS[1], 0x0042_0900);
        assert_eq!(R624_HJ_SIZES[1], 195);
        assert_eq!(R624_HJ_420900_POOL_DWORDS, 99);
        assert_eq!(R624_HJ_420900_COUNT_DUMP, [0u32; 7]);
        assert_eq!(R624_HJ_420900_CACHED_DUMP, [0u32; 7]);
        assert_eq!(R624_HJ_420900_COUNT_VA, 0x005C_EA4C);
        assert_eq!(R624_HJ_420900_CACHED_VA, 0x005C_EA50);
        assert_eq!(R624_HJ_420900_POOL_SHA256.len(), 64);

        let next = |count: &mut u32,
                    cached: &mut u32,
                    pool: &mut [u32; 99],
                    total: u32,
                    rng: u32|
         -> u32 {
            if *count == 0 || total != *cached {
                *cached = total;
                for i in 0..total as usize {
                    pool[i] = i as u32 + 1;
                }
                *count = total;
            }
            let idx = (rng % *count) as usize;
            let picked = pool[idx];
            let last = (*count - 1) as usize;
            for j in idx..last {
                pool[j] = pool[j + 1];
            }
            pool[last] = picked;
            *count -= 1;
            picked
        };

        let mut count = 0u32;
        let mut cached = 0u32;
        let mut pool = [0u32; 99];
        assert_eq!(next(&mut count, &mut cached, &mut pool, 5, 7), 3);
        assert_eq!((count, cached), (4, 5));
        assert_eq!(&pool[..5], &[1, 2, 4, 5, 3]);
        assert_eq!(next(&mut count, &mut cached, &mut pool, 5, 0), 1);
        assert_eq!((count, cached), (3, 5));
        assert_eq!(&pool[..5], &[2, 4, 5, 1, 3]);
        // cached==total and count!=0: the pool is not rebuilt.
        pool[0] = 99;
        assert_eq!(next(&mut count, &mut cached, &mut pool, 5, 0), 99);
        assert_eq!((count, cached), (2, 5));
        assert_eq!(&pool[..3], &[4, 5, 99]);
        // total changes: rebuild [1..=total] and draw rng % count.
        assert_eq!(next(&mut count, &mut cached, &mut pool, 4, 3), 4);
        assert_eq!((count, cached), (3, 4));
        assert_eq!(&pool[..4], &[1, 2, 3, 4]);
        assert_eq!(next(&mut count, &mut cached, &mut pool, 4, 1), 2);
        assert_eq!((count, cached), (2, 4));
        assert_eq!(&pool[..4], &[1, 3, 2, 4]);
    }

    #[test]
    fn r624hj_429f20_busy_delay_and_snapshot_globals() {
        assert_pin(2);
        assert_eq!(R624_HJ_EAS[2], 0x0042_9F20);
        assert_eq!(R624_HJ_SIZES[2], 195);
        assert_eq!(R624_HJ_429F20_OUTER, 0x7F);
        assert_eq!(R624_HJ_429F20_INNER, 196_605);
        assert_eq!(R624_HJ_429F20_OUTER as u32 + 1, 128);
        assert_eq!(128u32 * R624_HJ_429F20_INNER, 25_165_440);
        assert_eq!(R624_HJ_429F20_5AEBF4_DUMP, [1u8; 7]);
        assert_eq!(R624_HJ_429F20_5CF094_DUMP, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(
            R624_HJ_429F20_5AEBFC_DUMP,
            [100, 100, 100, 100, 100, 97, 97]
        );
        assert_eq!(
            R624_HJ_429F20_5AEC00_DUMP,
            [100, 100, 100, 100, 100, 127, 97]
        );
        assert_eq!(
            R624_HJ_429F20_7C3D00_DUMP,
            [100, 100, 100, 100, 100, 97, 97]
        );
        assert_eq!(
            R624_HJ_429F20_7C3D04_DUMP,
            [100, 100, 100, 100, 100, 97, 97]
        );
        assert_eq!(R624_HJ_429F20_BYTES_DUMP, [1u8; 7]);

        // Validate the nested-loop shape on a scaled-down input.
        let (calls, increments) = {
            let mut counter = 2i32;
            let mut calls = 0u32;
            let mut increments = 0u32;
            while counter >= 0 {
                let mut i = 0u32;
                while i < 4 {
                    i += 1;
                    increments += 1;
                }
                calls += 1;
                counter -= 1;
            }
            (calls, increments)
        };
        assert_eq!((calls, increments), (3, 12));

        let run = |g5aebf4: u8,
                   g5cf094: u8,
                   aebfc: u32,
                   aec00: u32,
                   log: &mut Vec<String>|
         -> (u32, u32, u32, u8, u8) {
            if g5aebf4 != 0 {
                log.push("54aff0".to_string());
                log.push("54a8ac:-1".to_string());
                log.push("420630".to_string());
            }
            if g5cf094 != 0 {
                log.push("42e750".to_string());
            }
            log.push("420470".to_string());
            log.push("54a5f0:7f".to_string());
            log.push("525180".to_string());
            log.push("430130:0".to_string());
            log.push("430130:1".to_string());
            log.push("414640".to_string());
            // dl=1 is preserved across the following calls.
            let byte = 1u8;
            let out7c3d00 = aebfc;
            let out7c3d04 = aec00;
            let out_byte = byte;
            (aec00, out7c3d00, out7c3d04, out_byte, byte)
        };

        let mut log = Vec::new();
        let (ret, d00, d04, b1, b2) = run(1, 1, 100, 100, &mut log);
        assert_eq!(ret, 100);
        assert_eq!((d00, d04, b1, b2), (100, 100, 1, 1));
        assert_eq!(
            log,
            vec![
                "54aff0",
                "54a8ac:-1",
                "420630",
                "42e750",
                "420470",
                "54a5f0:7f",
                "525180",
                "430130:0",
                "430130:1",
                "414640"
            ]
        );
        log.clear();
        let (ret, d00, d04, _, _) = run(1, 0, 97, 127, &mut log);
        assert_eq!(ret, 127);
        assert_eq!((d00, d04), (97, 127));
        assert!(!log.contains(&"42e750".to_string()));
        log.clear();
        let (ret, d00, d04, _, _) = run(0, 1, 97, 97, &mut log);
        assert_eq!(ret, 97);
        assert_eq!((d00, d04), (97, 97));
        assert_eq!(log[0], "42e750");
    }

    #[test]
    fn r624hj_47b850_hover_state_tick_dispatch_and_clear() {
        assert_pin(3);
        assert_eq!(R624_HJ_EAS[3], 0x0047_B850);
        assert_eq!(R624_HJ_SIZES[3], 195);
        assert_eq!(R624_HJ_47B850_HIT_OFF, 172);
        assert_eq!(R624_HJ_47B850_ACTIVE_OFF, 174);
        assert_eq!(R624_HJ_47B850_HOVER_STATE, 13);

        #[derive(Clone, Copy)]
        struct S {
            hit: u16,
            active: u16,
        }
        let run = |s: &mut S,
                   a1: u16,
                   hit_now: u16,
                   states: &[i32],
                   r400: u16,
                   log: &mut Vec<&'static str>|
         -> u16 {
            let mut si = 0usize;
            let call_state = |si: &mut usize, log: &mut Vec<&'static str>| -> i32 {
                log.push("4ec810");
                let v = states[*si];
                *si += 1;
                v
            };
            if s.active == 0 {
                log.push("47b5b0");
                s.hit = hit_now;
            }
            if s.hit != 0 && call_state(&mut si, log) == 13 {
                s.active = s.hit;
            }
            if s.active == 0 {
                return a1;
            }
            if call_state(&mut si, log) == 13 {
                log.push("47b400");
                return r400;
            }
            // Disassembly has a dead compare chain on s.active {1,2,5}; all
            // arms converge on the recompute + clear below.
            log.push("47b5b0");
            let _again = hit_now;
            s.active = 0;
            a1
        };

        let mut log = Vec::new();
        let mut s = S { hit: 0, active: 0 };
        assert_eq!(run(&mut s, 0x5678, 0, &[], 0x9999, &mut log), 0x5678);
        assert_eq!((s.hit, s.active), (0, 0));
        assert_eq!(log, vec!["47b5b0"]);

        log.clear();
        let mut s = S { hit: 0, active: 0 };
        assert_eq!(run(&mut s, 0x5678, 3, &[13, 13], 0x9999, &mut log), 0x9999);
        assert_eq!((s.hit, s.active), (3, 3));
        assert_eq!(log, vec!["47b5b0", "4ec810", "4ec810", "47b400"]);

        log.clear();
        let mut s = S { hit: 0, active: 0 };
        assert_eq!(run(&mut s, 0x5678, 3, &[5], 0x9999, &mut log), 0x5678);
        assert_eq!((s.hit, s.active), (3, 0));
        assert_eq!(log, vec!["47b5b0", "4ec810"]);

        log.clear();
        let mut s = S { hit: 3, active: 2 };
        assert_eq!(run(&mut s, 0x5678, 3, &[5, 5], 0x9999, &mut log), 0x5678);
        assert_eq!((s.hit, s.active), (3, 0));
        assert_eq!(log, vec!["4ec810", "4ec810", "47b5b0"]);

        log.clear();
        let mut s = S { hit: 0, active: 2 };
        assert_eq!(run(&mut s, 0x5678, 3, &[13], 0x7777, &mut log), 0x7777);
        assert_eq!((s.hit, s.active), (0, 2));
        assert_eq!(log, vec!["4ec810", "47b400"]);

        log.clear();
        let mut s = S { hit: 3, active: 2 };
        assert_eq!(run(&mut s, 0x5678, 4, &[13, 13], 0x7777, &mut log), 0x7777);
        assert_eq!((s.hit, s.active), (3, 3));
        assert_eq!(log, vec!["4ec810", "4ec810", "47b400"]);
    }

    #[test]
    fn r624hj_5175a0_length_gate_and_indirect_send() {
        assert_pin(4);
        assert_eq!(R624_HJ_EAS[4], 0x0051_75A0);
        assert_eq!(R624_HJ_SIZES[4], 195);
        assert_eq!(R624_HJ_5175A0_MAX_LEN, 0xFA);
        assert_eq!(R624_HJ_5175A0_OP_PAYLOAD, 0x86);
        assert_eq!(R624_HJ_5175A0_OP_GLOBAL, 0x87);
        assert_eq!(R624_HJ_5175A0_PAYLOAD_OFF, 0x38);
        assert_eq!(R624_HJ_5175A0_CTX_VA, 0x0085_35EC);
        assert_eq!(R624_HJ_5175A0_GLOBAL_PAYLOAD_VA, 0x0085_35E8);
        assert_eq!(R624_HJ_5175A0_FAIL_VA, 0x0082_650E);
        assert_eq!(R624_HJ_5175A0_FN_PTR_VA, 0x0082_5E24);
        assert_eq!(R624_HJ_5175A0_ZERO_DUMP, [0u32; 7]);

        let run = |ready: bool,
                   has_a1: bool,
                   payload: u32,
                   a2: u32,
                   a3: i32,
                   ctx: u32,
                   global_payload: u32,
                   fail: &mut u16,
                   send_ret: i32,
                   log: &mut Vec<String>|
         -> i32 {
            if !ready {
                return 0;
            }
            if a3 > R624_HJ_5175A0_MAX_LEN {
                *fail = 1;
                log.push("len>250".to_string());
                return 0;
            }
            let (op, data) = if has_a1 {
                (R624_HJ_5175A0_OP_PAYLOAD, payload)
            } else {
                (R624_HJ_5175A0_OP_GLOBAL, global_payload)
            };
            log.push(format!("send:{ctx:X}:1:{op}:{data:X}:1:{a2}:{a3}"));
            if (send_ret as u32 & 0x8000) != 0 {
                *fail = 1;
            }
            send_ret
        };

        let mut fail = 0x5A5A;
        let mut log = Vec::new();
        assert_eq!(run(false, true, 1, 2, 10, 3, 0, &mut fail, 7, &mut log), 0);
        assert_eq!(fail, 0x5A5A);
        assert!(log.is_empty());

        let mut fail = 0u16;
        let mut log = Vec::new();
        assert_eq!(
            run(
                true,
                true,
                0xDEAD_BEEF,
                0x1234,
                250,
                0x55,
                0,
                &mut fail,
                0,
                &mut log
            ),
            0
        );
        assert_eq!(fail, 0);
        assert_eq!(log, vec!["send:55:1:134:DEADBEEF:1:4660:250"]);

        log.clear();
        let mut fail = 0u16;
        assert_eq!(
            run(true, false, 0, 0x1234, 250, 0x55, 0, &mut fail, 0x7FFF, &mut log),
            0x7FFF
        );
        assert_eq!(fail, 0);
        assert_eq!(log, vec!["send:55:1:135:0:1:4660:250"]);

        log.clear();
        let mut fail = 0u16;
        assert_eq!(
            run(true, true, 1, 2, 251, 0x55, 0, &mut fail, 0, &mut log),
            0
        );
        assert_eq!(fail, 1);
        assert_eq!(log, vec!["len>250"]);

        log.clear();
        let mut fail = 0u16;
        assert_eq!(
            run(
                true,
                true,
                1,
                2,
                10,
                0x55,
                0,
                &mut fail,
                -32768i32,
                &mut log
            ),
            -32768
        );
        assert_eq!(fail, 1);
        assert_eq!(log, vec!["send:55:1:134:1:1:2:10"]);

        log.clear();
        let mut fail = 0u16;
        assert_eq!(
            run(true, false, 0, 7, 0, 1, 9, &mut fail, 0x0001_8000, &mut log),
            0x0001_8000
        );
        assert_eq!(fail, 1);
        assert_eq!(log, vec!["send:1:1:135:9:1:7:0"]);
    }

    #[test]
    fn r624hj_53a6e0_capability_words_and_menu_selection() {
        assert_pin(5);
        assert_eq!(R624_HJ_EAS[5], 0x0053_A6E0);
        assert_eq!(R624_HJ_SIZES[5], 195);
        assert_eq!(R624_HJ_53A6E0_MODE_DUMP, [0u32; 7]);
        assert_eq!(R624_HJ_53A6E0_WORDS_DUMP, [1u16; 7]);
        assert_eq!(R624_HJ_53A6E0_TARGET_DUMP, [0u32; 7]);
        assert_eq!(R624_HJ_53A6E0_PTR_VALUE, 0x008A_F088);

        #[derive(Clone, Copy)]
        struct G {
            cc: [u16; 3],
            ce: u16,
            d0: u16,
        }
        let run = |mode: u32,
                   caps: [bool; 3],
                   a1: u32,
                   sel: &mut u32,
                   g: &mut G,
                   log: &mut Vec<String>|
         -> u32 {
            g.ce = 0;
            g.d0 = 0;
            g.cc[0] = 0;
            if mode == 2 {
                log.push("517470:2".to_string());
                if caps[0] {
                    g.ce = 1;
                }
                log.push("517470:3".to_string());
                if caps[1] {
                    g.d0 = 1;
                }
                log.push("517470:4".to_string());
                if caps[2] {
                    g.cc[0] = 1;
                }
                if g.cc[*sel as usize] == 0 {
                    if g.d0 != 0 {
                        *sel = 2;
                    } else {
                        *sel = 1;
                    }
                }
            } else {
                g.cc[0] = 1;
                *sel = 0;
            }
            log.push(format!("53a9f0:{a1}"));
            0
        };

        let mut sel = 0u32;
        let mut g = G {
            cc: [1, 1, 1],
            ce: 1,
            d0: 1,
        };
        let mut log = Vec::new();
        assert_eq!(
            run(0, [true, true, true], 0xABC, &mut sel, &mut g, &mut log),
            0
        );
        assert_eq!((g.cc[0], g.ce, g.d0), (1, 0, 0));
        assert_eq!(sel, 0);
        assert_eq!(log, vec!["53a9f0:2748"]);

        let cases = [
            (
                2u32,
                [true, false, false],
                0u32,
                [1u16, 1, 1],
                1u32,
                [0u16, 1, 0],
            ),
            (2, [false, true, false], 0, [1, 1, 1], 2, [0, 0, 1]),
            (2, [false, false, true], 0, [1, 1, 1], 0, [1, 0, 0]),
            (2, [true, true, false], 1, [1, 0, 0], 2, [0, 1, 1]),
            (2, [false, false, false], 1, [0, 1, 0], 1, [0, 0, 0]),
        ];
        for (mode, caps, sel0, cc0, sel1, words1) in cases {
            let mut sel = sel0;
            let mut g = G {
                cc: cc0,
                ce: 1,
                d0: 1,
            };
            let mut log = Vec::new();
            assert_eq!(run(mode, caps, 9, &mut sel, &mut g, &mut log), 0);
            assert_eq!(sel, sel1);
            assert_eq!([g.cc[0], g.ce, g.d0], words1);
            assert_eq!(log.last().unwrap().as_str(), "53a9f0:9");
            if mode == 2 {
                assert_eq!(&log[..3], &["517470:2", "517470:3", "517470:4"]);
            } else {
                assert_eq!(log.len(), 1);
            }
        }
    }

    #[test]
    fn r624hj_414640_release_sixteen_slots() {
        assert_pin(6);
        assert_eq!(R624_HJ_EAS[6], 0x0041_4640);
        assert_eq!(R624_HJ_SIZES[6], 196);
        assert_eq!(R624_HJ_414640_RECORDS, 16);
        assert_eq!(R624_HJ_414640_STRIDE, 9);
        assert_eq!(R624_HJ_414640_TABLE_DWORDS, 144);
        assert_eq!(R624_HJ_414640_TABLE_SHA256.len(), 64);
        assert_eq!(R624_HJ_414640_RECORDS * R624_HJ_414640_STRIDE, 144);

        let run = |t: &mut [i32; 144], log: &mut Vec<i32>| -> i32 {
            for i in 0..R624_HJ_414640_RECORDS {
                let base = i * R624_HJ_414640_STRIDE;
                if t[base] != -1 {
                    for j in 0..4usize {
                        let val = base + 2 + 2 * j;
                        let pair = base + 1 + 2 * j;
                        if t[val] != 0 {
                            t[pair] = -1;
                            log.push(t[val]);
                            t[val] = 0;
                        }
                    }
                }
            }
            15
        };

        let mut t = [0i32; 144];
        let mut log = Vec::new();
        assert_eq!(run(&mut t, &mut log), 15);
        assert!(log.is_empty());

        let mut t = [0i32; 144];
        let b = 2 * 9;
        t[b] = 7;
        t[b + 1] = 5;
        t[b + 3] = 6;
        t[b + 7] = 8;
        t[b + 2] = 0x11;
        t[b + 6] = 0x33;
        let mut log = Vec::new();
        assert_eq!(run(&mut t, &mut log), 15);
        assert_eq!(log, vec![0x11, 0x33]);
        assert_eq!(&t[b..b + 9], &[7, -1, 0, 6, 0, -1, 0, 8, 0]);

        let mut t = [0i32; 144];
        for j in 0..4usize {
            t[2 + 2 * j] = 0x10 + j as i32;
            t[1 + 2 * j] = 0x40 + j as i32;
        }
        let mut log = Vec::new();
        assert_eq!(run(&mut t, &mut log), 15);
        assert_eq!(log, vec![0x10, 0x11, 0x12, 0x13]);
        assert_eq!(&t[..9], &[0, -1, 0, -1, 0, -1, 0, -1, 0]);

        let mut t = [0i32; 144];
        let b = 3 * 9;
        t[b] = -1;
        t[b + 2] = 0x44;
        let mut log = Vec::new();
        assert_eq!(run(&mut t, &mut log), 15);
        assert!(log.is_empty());
        assert_eq!(t[b + 2], 0x44);
    }

    #[test]
    fn r624hj_4cf3c0_class_gate_and_branch_selection() {
        assert_pin(7);
        assert_eq!(R624_HJ_EAS[7], 0x004C_F3C0);
        assert_eq!(R624_HJ_SIZES[7], 196);
        assert_eq!(R624_HJ_4CF3C0_FLAG_DUMP, [0, 0, 0, 0, 0, 0, 1]);
        assert_eq!(R624_HJ_4CF3C0_B64_DUMP, [512, 512, 512, 512, 512, 0, 512]);
        assert_eq!(R624_HJ_4CF3C0_B5C_DUMP, [559, 466, 468, 669, 674, 0, 470]);
        assert_eq!(R624_HJ_4CF3C0_MODE_DUMP, [0u32; 7]);
        assert_eq!(R624_HJ_4CF3C0_CLASS_FIELD_DUMP, [0u32; 7]);
        assert_eq!(R624_HJ_4CF3C0_T958_PAIRFINAL, [0u32; 8]);
        assert_eq!(R624_HJ_4CF3C0_T958_PAUSE[0], R624_HJ_4CF3C0_CLASS23_PTR);
        assert_eq!(R624_HJ_4CF3C0_T950_PAIRFINAL[0], R624_HJ_4CF3C0_CLASS2_PTR);
        assert_eq!(R624_HJ_4CF3C0_T950_DIALOG, [0u32; 8]);
        assert_eq!(R624_HJ_4CF3C0_T950_PAUSE[2], R624_HJ_4CF3C0_CLASS23_PTR);
        assert_eq!(R624_HJ_4CF3C0_CLASS2_VALUE, 2);
        assert_eq!(R624_HJ_4CF3C0_CLASS23_VALUE, 23);

        let deref = |p: u32| -> u32 {
            match p {
                0 => 0,
                R624_HJ_4CF3C0_CLASS2_PTR => R624_HJ_4CF3C0_CLASS2_VALUE,
                R624_HJ_4CF3C0_CLASS23_PTR => R624_HJ_4CF3C0_CLASS23_VALUE,
                0x1000_0010 => 16,
                _ => panic!("unknown dump pointer {p:#X}"),
            }
        };
        let run = |a1: u32,
                   flag: u32,
                   v1: u32,
                   t958: &[u32; 8],
                   t950: &[u32; 8],
                   b64: u32,
                   b5c: u32,
                   mode: u32,
                   r490: u32,
                   span_flags: u8,
                   r400: u32,
                   log: &mut Vec<String>|
         -> u32 {
            if flag != 0 {
                return a1;
            }
            let p158 = t958[v1 as usize];
            let p150 = t950[v1 as usize];
            let v3 = if p158 != 0 {
                log.push("from958".to_string());
                deref(p158)
            } else {
                log.push("from950".to_string());
                deref(p150)
            };
            let signed_le = (b64 as i32 - 192) <= b5c as i32;
            let gate_a = v3 != 16 && signed_le;
            let gate_b = v1 != 1 && mode == 2;
            if gate_a || gate_b {
                log.push("4cf490".to_string());
                if r490 == 0 {
                    return a1;
                }
                log.push("43c660".to_string());
                if span_flags & 0x20 != 0 {
                    log.push("4cf750".to_string());
                } else {
                    log.push("4cf560".to_string());
                }
                log.push("52f810".to_string());
                log.push("4d7d40".to_string());
                return r400;
            }
            a1
        };

        // Captured frames except pause: flag=0 and the sign-extended
        // 853B64-192 comparison passes even for dialog's 0-192=-192 <= 0.
        for i in 0..7 {
            let (t958, t950) = match i {
                5 => (R624_HJ_4CF3C0_T958_PAIRFINAL, R624_HJ_4CF3C0_T950_DIALOG),
                6 => (R624_HJ_4CF3C0_T958_PAUSE, R624_HJ_4CF3C0_T950_PAUSE),
                _ => (R624_HJ_4CF3C0_T958_PAIRFINAL, R624_HJ_4CF3C0_T950_PAIRFINAL),
            };
            let mut log = Vec::new();
            let ret = run(
                0x828F_E8,
                R624_HJ_4CF3C0_FLAG_DUMP[i],
                R624_HJ_4CF3C0_CLASS_FIELD_DUMP[i],
                &t958,
                &t950,
                R624_HJ_4CF3C0_B64_DUMP[i],
                R624_HJ_4CF3C0_B5C_DUMP[i],
                R624_HJ_4CF3C0_MODE_DUMP[i],
                0,
                0,
                0xCAFE,
                &mut log,
            );
            assert_eq!(ret, 0x828F_E8);
            if i == 6 {
                assert!(log.is_empty()); // 0x828FDC=1 early return in pause
            } else {
                assert_eq!(log[1], "4cf490");
                if i == 5 {
                    assert_eq!(log[0], "from950");
                } else {
                    assert_eq!(log[0], "from950");
                }
            }
        }

        // Class 16 with a failed tick window and mode!=2 returns a1 untouched.
        let mut log = Vec::new();
        let ret = run(
            0x828F_E8,
            0,
            2,
            &R624_HJ_4CF3C0_T958_PAIRFINAL,
            &R624_HJ_4CF3C0_T950_PAIRFINAL,
            1000,
            0,
            0,
            1,
            0,
            0x1234,
            &mut log,
        );
        assert_eq!(ret, 0x828F_E8);
        assert_eq!(log, vec!["from950"]);
        // Class 16 cannot satisfy gate A even with the tick window.
        let mut log = Vec::new();
        let _ = run(
            0x828F_E8,
            0,
            0,
            &[0x1000_0010; 8],
            &[0; 8],
            512,
            559,
            0,
            1,
            0,
            0x1234,
            &mut log,
        );
        assert_eq!(log, vec!["from958"]);
        // Mode 2 reopens the gate when class != 1, unless class == 1.
        let mut log = Vec::new();
        let ret = run(
            0x828F_E8,
            0,
            2,
            &[0x1000_0010; 8],
            &[0; 8],
            1000,
            0,
            2,
            1,
            0x20,
            0x55,
            &mut log,
        );
        assert_eq!(ret, 0x55);
        assert_eq!(
            log,
            vec!["from958", "4cf490", "43c660", "4cf750", "52f810", "4d7d40"]
        );
        let mut log = Vec::new();
        let ret = run(
            0x828F_E8,
            0,
            1,
            &[0x1000_0010; 8],
            &[0; 8],
            1000,
            0,
            2,
            1,
            0,
            0x55,
            &mut log,
        );
        assert_eq!(ret, 0x828F_E8);
        assert_eq!(log, vec!["from958"]);
        // r490==0 stops before the callback, span_flags bit 0x20 chooses 750.
        let mut log = Vec::new();
        let ret = run(
            0x828F_E8,
            0,
            0,
            &[0; 8],
            &[0x65B030; 8],
            512,
            559,
            0,
            0,
            0,
            0x55,
            &mut log,
        );
        assert_eq!(ret, 0x828F_E8);
        assert_eq!(log, vec!["from950", "4cf490"]);
        let mut log = Vec::new();
        let ret = run(
            0x828F_E8,
            0,
            0,
            &[0; 8],
            &[0x65B030; 8],
            512,
            559,
            0,
            1,
            0,
            0x55,
            &mut log,
        );
        assert_eq!(ret, 0x55);
        assert!(log.contains(&"4cf560".to_string()));
    }

    #[test]
    fn r624hj_4175f0_retrigger_window_and_tick_flag() {
        assert_pin(8);
        assert_eq!(R624_HJ_EAS[8], 0x0041_75F0);
        assert_eq!(R624_HJ_SIZES[8], 197);
        assert_eq!(R624_HJ_4175F0_TICK_DUMP, [559, 466, 468, 669, 674, 0, 470]);
        assert_eq!(R624_HJ_4175F0_THRESHOLD_BITS, 0x3EE4_E11E);
        let threshold = f32::from_bits(R624_HJ_4175F0_THRESHOLD_BITS);
        assert!((threshold - 0.4470300078392029f32).abs() < 1e-9);
        assert_eq!(R624_HJ_4175F0_MARK_OFF, 1716);
        assert_eq!(R624_HJ_4175F0_LAST_OFF, 1720);
        assert_eq!(R624_HJ_4175F0_SRC_OFF, 244);
        assert_eq!(R624_HJ_4175F0_SHIFT_OFF, 2042);
        assert_eq!(R624_HJ_4175F0_FLOAT_OFF, 2080);
        assert_eq!(R624_HJ_4175F0_WAIT, 8);

        #[derive(Clone, Copy)]
        struct S {
            mark: u32,
            last: u32,
            src: u32,
            shifted: i32,
            f: f32,
        }
        let run = |s: &mut S, tick: u32| -> i32 {
            let v1 = s.last.wrapping_sub(s.src) as i32;
            let update = if v1.abs() >= 2 {
                true
            } else {
                let v2 = (s.shifted >> 16).abs();
                v2 <= 2 || s.f.abs() >= threshold
            };
            if update {
                s.mark = tick;
                s.last = s.src;
            }
            if s.mark.wrapping_add(8) < tick {
                1
            } else {
                0
            }
        };

        let mut s = S {
            mark: 0,
            last: 10,
            src: 0,
            shifted: 3 << 16,
            f: 0.0,
        };
        assert_eq!(run(&mut s, 100), 0);
        assert_eq!((s.mark, s.last), (100, 0));

        let mut s = S {
            mark: 0,
            last: 1,
            src: 0,
            shifted: 3 << 16,
            f: 0.0,
        };
        assert_eq!(run(&mut s, 100), 1);
        assert_eq!((s.mark, s.last), (0, 1));

        let mut s = S {
            mark: 0,
            last: 1,
            src: 0,
            shifted: 2 << 16,
            f: 0.0,
        };
        assert_eq!(run(&mut s, 100), 0);
        assert_eq!((s.mark, s.last), (100, 0));

        let mut s = S {
            mark: 0,
            last: 1,
            src: 0,
            shifted: 3 << 16,
            f: threshold,
        };
        assert_eq!(run(&mut s, 100), 0);
        assert_eq!((s.mark, s.last), (100, 0));

        let mut s = S {
            mark: 0,
            last: 1,
            src: 0,
            shifted: 3 << 16,
            f: -threshold,
        };
        assert_eq!(run(&mut s, 100), 0);

        let mut s = S {
            mark: 0,
            last: 1,
            src: 0,
            shifted: 3 << 16,
            f: threshold * 0.99,
        };
        assert_eq!(run(&mut s, 100), 1);
        assert_eq!((s.mark, s.last), (0, 1));

        let mut s = S {
            mark: 0,
            last: 5,
            src: 7,
            shifted: 3 << 16,
            f: 0.0,
        };
        assert_eq!(run(&mut s, 100), 0);
        assert_eq!((s.mark, s.last), (100, 7));

        let mut s = S {
            mark: 100,
            last: 0,
            src: 0,
            shifted: 3 << 16,
            f: 0.0,
        };
        assert_eq!(run(&mut s, 107), 0);
        assert_eq!(run(&mut s, 109), 1);
    }

    #[test]
    fn r624hj_4c2670_title_letter_and_back_handle() {
        assert_pin(9);
        assert_eq!(R624_HJ_EAS[9], 0x004C_2670);
        assert_eq!(R624_HJ_SIZES[9], 197);
        assert_eq!(R624_HJ_4C2670_LITERAL, *b"EGFSIWU\0");
        assert_eq!(
            R624_HJ_4C2670_LITERAL,
            [0x45, 0x47, 0x46, 0x53, 0x49, 0x57, 0x55, 0x00]
        );
        assert_eq!(R624_HJ_4C2670_FMT, "%stitle_%c.qfs");
        assert_eq!(R624_HJ_4C2670_BACK, "back");
        assert_eq!(R624_HJ_4C2670_FALLBACK, b'6');
        assert_eq!(R624_HJ_4C2670_INDEX_DUMP, [0u32; 7]);
        assert_eq!(R624_HJ_4C2670_STORE_DUMP, [1u32; 7]);
        assert_eq!(R624_HJ_4C2670_LITERAL[0], b'E');

        let run = |index: usize,
                   screen: bool,
                   handle: u32,
                   title16: i16,
                   log: &mut Vec<String>|
         -> (u32, u32, String, u8, u32) {
            log.push("5388d0".to_string());
            let mut buf = [0u8; 268];
            buf[260..268].copy_from_slice(&R624_HJ_4C2670_LITERAL);
            let mut v11 = buf[260 + index];
            log.push("505340".to_string());
            if screen && v11 == 0 {
                v11 = R624_HJ_4C2670_FALLBACK;
            }
            log.push("4fc9d0:11".to_string());
            let path = format!("{}title_{}.qfs", "P:", v11 as char);
            log.push(format!("sprintf:{path}"));
            let h = handle; // sub_54C4A0(path, 16)
            if h == 0 {
                return (0, 0, path, v11, 0);
            }
            log.push("54cf60:back".to_string());
            log.push("535060".to_string());
            let stored = (title16 as i32) as u32;
            log.push("538150".to_string());
            log.push("536a10".to_string());
            log.push("538170".to_string());
            log.push("545b30".to_string());
            (stored, 0x1234, path, v11, 16)
        };

        let mut log = Vec::new();
        let (stored, _, path, v11, harg) = run(0, false, 0xAA55, -5, &mut log);
        assert_eq!(stored, 0xFFFF_FFFB);
        assert_eq!(path, "P:title_E.qfs");
        assert_eq!(v11, b'E');
        assert_eq!(harg, 16);
        assert_eq!(
            log,
            vec![
                "5388d0",
                "505340",
                "4fc9d0:11",
                "sprintf:P:title_E.qfs",
                "54cf60:back",
                "535060",
                "538150",
                "536a10",
                "538170",
                "545b30"
            ]
        );

        let mut log = Vec::new();
        let (stored, _, path, _, _) = run(0, true, 0xAA55, 0x7FFF, &mut log);
        assert_eq!(stored, 0x7FFF);
        assert_eq!(path, "P:title_E.qfs");

        // Index 7 reads the NUL terminator and triggers the '6' fallback only
        // when 0x505340() != 0.
        let mut log = Vec::new();
        let (_, _, path, v11, _) = run(7, true, 0xAA55, 1, &mut log);
        assert_eq!(v11, b'6');
        assert_eq!(path, "P:title_6.qfs");
        let mut log = Vec::new();
        let (_, _, _, v11, _) = run(7, false, 0xAA55, 1, &mut log);
        assert_eq!(v11, 0);

        let mut log = Vec::new();
        let (ret, _, path, _, _) = run(0, true, 0, 1, &mut log);
        assert_eq!(ret, 0);
        assert_eq!(path, "P:title_E.qfs");
        assert_eq!(log.len(), 4);
    }

    #[test]
    fn r624hj_4ea920_init_gate_and_callbacks() {
        assert_pin(10);
        assert_eq!(R624_HJ_EAS[10], 0x004E_A920);
        assert_eq!(R624_HJ_SIZES[10], 197);
        assert_eq!(R624_HJ_4EA920_G518_DUMP, [0u32; 7]);
        assert_eq!(R624_HJ_4EA920_W50C_DUMP, [1u16; 7]);
        assert_eq!(R624_HJ_4EA920_W4CE_DUMP, [0u16; 7]);
        assert_eq!(R624_HJ_4EA920_STATE_DUMP, [0u32; 7]);
        assert_eq!(R624_HJ_4EA920_W4CA_DUMP, [0u16; 7]);
        assert_eq!(R624_HJ_4EA920_MODE_DUMP, [0u32; 7]);
        assert_eq!(R624_HJ_4EA920_BLOCK_DUMP, [0u32; 4]);
        assert_eq!(R624_HJ_4EA920_CALLBACK, 0x0051_7890);

        let run = |g518: u32,
                   w50c: u16,
                   w4ce: u16,
                   state: &mut u32,
                   w4ca: u16,
                   mode: u32,
                   r890: u32,
                   r2ea0: u32,
                   log: &mut Vec<String>|
         -> (u32, Option<(u32, u32, u32)>) {
            if g518 == 0 {
                return (1, None);
            }
            if w50c == 0 {
                if w4ce != 1 {
                    return (0, None);
                }
            } else {
                if *state == 0 {
                    return (0, None);
                }
                log.push("4ea890".to_string());
                if r890 == 0 {
                    return (0, None);
                }
                log.push("4f2320".to_string());
                log.push("4f2ea0".to_string());
                if r2ea0 == 0 || w4ca != 0 {
                    log.push("4f22b0".to_string());
                    return (0, None);
                }
                log.push("4ea750".to_string());
            }
            *state = 1;
            log.push("4ea5e0".to_string());
            log.push("547c8c:8264fc,10".to_string());
            let cb = if mode == 2 {
                R624_HJ_4EA920_CALLBACK
            } else {
                0
            };
            log.push(format!("4fbf90:3c,1:{cb:X}"));
            (1, Some((0x3C, 1, cb)))
        };

        // All seven dumps have 0x826518=0: immediate success, no callbacks.
        let mut state = R624_HJ_4EA920_STATE_DUMP[0];
        let mut log = Vec::new();
        assert_eq!(run(0, 1, 0, &mut state, 0, 0, 0, 0, &mut log), (1, None));
        assert_eq!(state, 0);
        assert!(log.is_empty());

        // word_82650C=0 needs word_8264CE==1.
        let mut state = 0;
        let mut log = Vec::new();
        assert_eq!(run(1, 0, 0, &mut state, 0, 0, 0, 0, &mut log), (0, None));
        assert!(log.is_empty());
        let mut log = Vec::new();
        assert_eq!(
            run(1, 0, 1, &mut state, 0, 0, 0, 0, &mut log),
            (1, Some((0x3C, 1, 0)))
        );
        assert_eq!(log, vec!["4ea5e0", "547c8c:8264fc,10", "4fbf90:3c,1:0"]);

        let mut state = 0;
        let mut log = Vec::new();
        assert_eq!(run(1, 1, 0, &mut state, 0, 0, 1, 1, &mut log), (0, None));
        assert_eq!(state, 0);

        let mut state = 1;
        let mut log = Vec::new();
        assert_eq!(run(1, 1, 0, &mut state, 0, 0, 0, 1, &mut log), (0, None));
        assert_eq!(log, vec!["4ea890"]);

        let mut state = 1;
        let mut log = Vec::new();
        assert_eq!(run(1, 1, 0, &mut state, 0, 0, 1, 0, &mut log), (0, None));
        assert_eq!(log, vec!["4ea890", "4f2320", "4f2ea0", "4f22b0"]);
        assert_eq!(state, 1);

        let mut state = 1;
        let mut log = Vec::new();
        assert_eq!(run(1, 1, 0, &mut state, 1, 0, 1, 1, &mut log), (0, None));
        assert_eq!(log.last().unwrap().as_str(), "4f22b0");

        let mut state = 1;
        let mut log = Vec::new();
        assert_eq!(
            run(1, 1, 0, &mut state, 0, 2, 1, 1, &mut log),
            (1, Some((0x3C, 1, 0x0051_7890)))
        );
        assert_eq!(state, 1);
        assert_eq!(
            log,
            vec![
                "4ea890",
                "4f2320",
                "4f2ea0",
                "4ea750",
                "4ea5e0",
                "547c8c:8264fc,10",
                "4fbf90:3c,1:517890"
            ]
        );
    }

    #[test]
    fn r624hj_502600_signed_float_scaling_constants() {
        assert_pin(11);
        assert_eq!(R624_HJ_EAS[11], 0x0050_2600);
        assert_eq!(R624_HJ_SIZES[11], 197);
        assert_eq!(R624_HJ_502600_POS_HALF_BITS, 0.5f32.to_bits());
        assert_eq!(R624_HJ_502600_POS_KIND_BITS, 0.9f32.to_bits());
        assert_eq!(R624_HJ_502600_NEG_BASE_BITS, 0.75f32.to_bits());
        assert_eq!(R624_HJ_502600_NEG_KIND_BITS, 1.1f32.to_bits());
        assert_eq!(R624_HJ_502600_POS_HALF_BITS, 0x3F00_0000);
        assert_eq!(R624_HJ_502600_POS_KIND_BITS, 0x3F66_6666);
        assert_eq!(R624_HJ_502600_NEG_BASE_BITS, 0x3F40_0000);
        assert_eq!(R624_HJ_502600_NEG_KIND_BITS, 0x3F8C_CCCD);
        assert!((0.9f32 - 0.8999999761581421).abs() < 1e-9);
        assert!((1.1f32 - 1.100000023841858).abs() < 1e-9);

        let run = |mut x: f32, flag_4e4: u32, kind_e0: u32| -> f32 {
            if x >= 0.0 {
                if x > 0.0 {
                    if flag_4e4 == 1 {
                        x *= f32::from_bits(R624_HJ_502600_POS_HALF_BITS);
                    }
                    if kind_e0 == 1 || kind_e0 == 2 {
                        x *= f32::from_bits(R624_HJ_502600_POS_KIND_BITS);
                    }
                }
            } else {
                x *= f32::from_bits(R624_HJ_502600_NEG_BASE_BITS);
                if kind_e0 == 1 || kind_e0 == 2 {
                    x *= f32::from_bits(R624_HJ_502600_NEG_KIND_BITS);
                }
            }
            x
        };

        assert_eq!(run(1.0, 0, 0), 1.0);
        assert!((run(1.0, 1, 0) - 0.5).abs() < 1e-7);
        assert!((run(1.0, 0, 1) - 0.9).abs() < 1e-6);
        assert!((run(1.0, 1, 1) - 0.45).abs() < 1e-6);
        assert!((run(1.0, 1, 2) - 0.45).abs() < 1e-6);
        assert_eq!(run(1.0, 1, 3), 0.5);
        assert_eq!(run(1.0, 2, 1), 0.9f32);
        assert_eq!(run(0.0, 1, 1), 0.0);
        assert_eq!(run(-0.0, 1, 1).to_bits(), (-0.0f32).to_bits());
        assert!((run(-2.0, 0, 0) + 1.5).abs() < 1e-7);
        assert!((run(-2.0, 1, 1) + 1.650_000_1).abs() < 1e-6);
        assert!((run(-2.0, 0, 2) + 1.650_000_1).abs() < 1e-6);
        assert!((run(-2.0, 1, 3) + 1.5).abs() < 1e-7);
    }

    #[test]
    fn r624hj_42c5e0_volume_scale_and_byte_cache() {
        assert_pin(12);
        assert_eq!(R624_HJ_EAS[12], 0x0042_C5E0);
        assert_eq!(R624_HJ_SIZES[12], 198);
        assert_eq!(R624_HJ_42C5E0_DIVISOR, 655_360);
        assert_eq!(R624_HJ_42C5E0_DIVISOR, 0xA0000);
        assert_eq!(R624_HJ_42C5E0_LIMIT, 127);
        assert_eq!(R624_HJ_42C5E0_TABLE_PAIRFINAL[4], 0);
        assert_eq!(R624_HJ_42C5E0_TABLE_PAIRFINAL[10], -1);
        assert_eq!(R624_HJ_42C5E0_BYTES_PAIRFINAL[10], 0x66);
        assert_eq!(R624_HJ_42C5E0_BYTES_PAIRFINAL[10], 102);

        let scale = |a3: i32| -> i32 {
            let v = 127i32.wrapping_mul(a3) / R624_HJ_42C5E0_DIVISOR;
            if v <= R624_HJ_42C5E0_LIMIT {
                v
            } else {
                R624_HJ_42C5E0_LIMIT
            }
        };
        let run = |a1: usize, a2: i32, a3: i32, table: &[i32; 24], bytes: &mut [u8; 32]| -> i32 {
            if a1 == 8 || a1 == 9 {
                return scale(a3);
            }
            let v4 = table[a1];
            if v4 == a2 {
                let mut v3 = a2 ^ v4;
                v3 = (v3 & !0xFF) | bytes[a1] as i32;
                return v3;
            }
            let v = scale(a3);
            bytes[a1] = v as u8;
            v
        };

        assert_eq!(scale(0), 0);
        assert_eq!(scale(5160), 0);
        assert_eq!(scale(5161), 1);
        assert_eq!(scale(655_360), 127);
        assert_eq!(scale(700_000), 127);
        assert_eq!(scale(10_000_000), 127);
        assert_eq!(scale(-655_360), -127);

        let mut bytes = R624_HJ_42C5E0_BYTES_PAIRFINAL;
        let table = R624_HJ_42C5E0_TABLE_PAIRFINAL;
        assert_eq!(run(8, 99, 655_360, &table, &mut bytes), 127);
        assert_eq!(run(9, 99, 5161, &table, &mut bytes), 1);
        assert_eq!(bytes, R624_HJ_42C5E0_BYTES_PAIRFINAL);

        // equality keeps the byte and does not write it
        bytes[4] = 0x77;
        assert_eq!(run(4, 0, 655_360, &table, &mut bytes), 0x77);
        assert_eq!(bytes[4], 0x77);
        // mismatch computes, writes and returns the scaled byte
        assert_eq!(run(4, 7, 5161, &table, &mut bytes), 1);
        assert_eq!(bytes[4], 1);
        assert_eq!(run(10, 0, 655_360, &table, &mut bytes), 127);
        assert_eq!(bytes[10], 127);
        // equality with non-zero table value: xor is zero plus low byte
        bytes[2] = 0x9A;
        assert_eq!(run(2, table[2], 655_360, &table, &mut bytes), 0x9A);
        assert_eq!(bytes[2], 0x9A);
    }

    #[test]
    fn r624hj_4f44c0_nine_float_copy_and_mirror_negation() {
        assert_pin(13);
        assert_eq!(R624_HJ_EAS[13], 0x004F_44C0);
        assert_eq!(R624_HJ_SIZES[13], 198);
        assert_eq!(R624_HJ_4F44C0_SRC_FLOAT, 41);
        assert_eq!(R624_HJ_4F44C0_DST_FLOAT, 82);
        assert_eq!(R624_HJ_4F44C0_SRC_FLOAT * 4, 0xA4);
        assert_eq!(R624_HJ_4F44C0_DST_FLOAT * 4, 0x148);
        assert_eq!(R624_HJ_4F44C0_COUNT, 9);
        assert_eq!(R624_HJ_4F44C0_COUNT * 4, 0x24);
        assert_eq!(R624_HJ_4F44C0_SIGN_MASK, 0x8000_0000);
        assert_eq!(
            R624_HJ_4F44C0_NEGATE,
            [true, true, true, false, false, false, true, true, true]
        );

        let run = |buf: &mut [f32; 128], a2: u32| -> usize {
            if a2 == 0 {
                let src = buf[R624_HJ_4F44C0_SRC_FLOAT..R624_HJ_4F44C0_SRC_FLOAT + 9].to_vec();
                buf[R624_HJ_4F44C0_DST_FLOAT..R624_HJ_4F44C0_DST_FLOAT + 9].copy_from_slice(&src);
                0
            } else {
                for i in 0..9usize {
                    let bits = buf[R624_HJ_4F44C0_SRC_FLOAT + i].to_bits();
                    let out = if R624_HJ_4F44C0_NEGATE[i] {
                        bits ^ R624_HJ_4F44C0_SIGN_MASK
                    } else {
                        bits
                    };
                    buf[R624_HJ_4F44C0_DST_FLOAT + i] = f32::from_bits(out);
                }
                R624_HJ_4F44C0_DST_FLOAT
            }
        };

        let mut buf = [0.0f32; 128];
        buf[80] = 7.25;
        buf[91] = -8.5;
        let src_bits = [
            0x3FC0_0000u32,
            0xC020_0000,
            0x4049_0FDB,
            0x42F6_0000,
            0x43E4_0000,
            0x3F80_0000,
            0x8000_0000,
            0x7FC1_2345,
            0x7F80_0000,
        ];
        for (i, b) in src_bits.iter().enumerate() {
            buf[41 + i] = f32::from_bits(*b);
        }
        assert_eq!(run(&mut buf, 0), 0);
        for (i, b) in src_bits.iter().enumerate() {
            assert_eq!(buf[82 + i].to_bits(), *b);
        }
        assert_eq!(
            (buf[80].to_bits(), buf[91].to_bits()),
            (7.25f32.to_bits(), (-8.5f32).to_bits())
        );

        let mut buf = [0.0f32; 128];
        buf[80] = 7.25;
        buf[91] = -8.5;
        for (i, b) in src_bits.iter().enumerate() {
            buf[41 + i] = f32::from_bits(*b);
        }
        assert_eq!(run(&mut buf, 3), 82);
        let masks = [
            0x8000_0000u32,
            0x8000_0000,
            0x8000_0000,
            0,
            0,
            0,
            0x8000_0000,
            0x8000_0000,
            0x8000_0000,
        ];
        for (i, b) in src_bits.iter().enumerate() {
            assert_eq!(buf[82 + i].to_bits(), *b ^ masks[i]);
        }
        for (i, b) in src_bits.iter().enumerate() {
            assert_eq!(buf[41 + i].to_bits(), *b);
        }
        assert_eq!(buf[80].to_bits(), 7.25f32.to_bits());
        assert_eq!(buf[91].to_bits(), (-8.5f32).to_bits());
    }
}
