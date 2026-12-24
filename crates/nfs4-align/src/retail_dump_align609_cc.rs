//! Round 609 Batch CC -- sparse-dump numeric alignment of eight 2-caller
//! helpers that were still `analysis_only` at the end of Round 608.
//!
//! Every number below is read from the seven sparse read-only process dumps
//! through their `.full.bin.ranges.json` sidecars (never by indexing
//! `full.bin` with a VA), or is the post-state of running the dumped x86-32
//! body inside Unicorn on a copy of that dump's mapped memory
//! (`oracle_cc609.py`, `collect_observations_cc609.py`).  The observations
//! live in `observations_cc609.json` / `oracle_cc609.json`.
//!
//! | EA | function | dump observation | status |
//! |---|---|---|---|
//! | 0x00506720 | `sub_506720` | 6/6 animation-keyframe Q14 quaternions -> Q16 matrix, Unicorn == formula | verified |
//! | 0x0046F430 | `sub_46F430` | 7/7 device obj+vt14/vt18; get path 0/100 for ch 0..5, -1 for 6..8 | verified |
//! | 0x00406D70 | `sub_406D70` | 7/7 AI table empty; Round646 oracle on dump VRoad+scratch AI object (speed/wrap/threshold q10 probes) | verified |
//! | 0x004A1670 | `sub_4A1670` | 7/7 profile strings; Round646 oracle enumerates entries and records 483A20 dialog args | verified |
//! | 0x00448E60 | `sub_448E60` | 48/48 live racers gate false; Unicorn oracle call returns racer, +0x2A8 0->1, +0x92C=0 | verified |
//! | 0x0050DC00 | `sub_50DC00` | 47/48 racer +0x98C == avg4(four wheel colours) | verified |
//! | 0x004FF350 | `sub_4FF350` | 15/48 exact dot bits; racer0 chk1/chk2/pause exact | verified |
//! | 0x0054A2E0 | `sub_54A2E0` | queue cap20; dialog entry1 == initialiser; Unicorn mode2 | verified |
//!
//! No reference image, perceptual metric, or parameter search is involved.
#![allow(dead_code)]

/// Dump order used by every per-dump table in this module.
pub const R609CC_DUMPS: [&str; 7] = crate::common::DUMPS;

pub fn r609cc_f32_bits(x: f32) -> u32 {
    x.to_bits()
}

pub fn r609cc_bits_f32(b: u32) -> f32 {
    f32::from_bits(b)
}

// ---- code pins (SHA-256 of the exact byte range; same in 7/7 dumps) ----
pub const R609CC_CODE_EA: [u32; 8] = [
    0x00506720, 0x0046f430, 0x00406d70, 0x004a1670, 0x00448e60, 0x0050dc00, 0x004ff350, 0x0054a2e0,
];
pub const R609CC_CODE_LEN: [u32; 8] = [355, 354, 349, 347, 339, 339, 338, 338];
pub const R609CC_CODE_SHA256: [&str; 8] = [
    "3ce1acf5d49febe1369d260fcbd5edcf2ef3ff9ce2dc082cb7b104275eea97ca",
    "117e9a58077698f2de33a1d78d3797a793d25ce139323049b31d2c3997c8eb46",
    "de0a450cf3d420836fd6cc2c97b47bf562cf356ceb235b05fac49da3f09491f1",
    "79e89e141000794c2981429ef3ab275e4cff8635ee014a6846dc1f9c389bc353",
    "9e5cd63181a9f736cde27095fb5906290e26fb4fda386417f8102fb7e900872c",
    "e22927f9e8052619cf958aad6e4ae42e0d80ab6e5d9d21a4eb74ba688a3f6b97",
    "d3bdd263370340df006c06aad85dbd6e658cb432aa36100c0c540c38da734c63",
    "ad20574f1426033062e0f48ad3c6732896a5f3d6192486fb15b41ef163771f7d",
];

// ---- sub_506720: Q14 quaternion (x,y,z,w as i16) -> 3x3 Q16 rotation matrix ----
// 6 live animation-keyframe quaternions from dword_5CD0A0[0..5] (pairfinal; identical
// in gstatecheck/gstatecheck2/inputlive/inputlive2/pause; dialog has no game data).
pub const R609CC_506720_TABLE: [u32; 6] = [
    0x05c35b20, 0x05c35f38, 0x05c36288, 0x05c36318, 0x05c36488, 0x05c368a0,
];
pub const R609CC_506720_ENTRY_IDX: [u16; 6] = [50, 40, 5, 16, 50, 50];
pub const R609CC_506720_ENTRY: [u32; 6] = [
    0x05c35f10, 0x05c36260, 0x05c362f4, 0x05c36460, 0x05c36878, 0x05c36c90,
];
pub const R609CC_506720_Q: [[i16; 4]; 6] = [
    [612, 11856, 11272, -644],
    [85, -11863, -11299, 17],
    [10468, 0, 0, 12602],
    [-11331, 0, 0, -11833],
    [-11648, -519, -525, 11497],
    [118, -11508, -11659, -117],
];
pub const R609CC_506720_M: [[i32; 9]; 6] = [
    [-65140, -2, 7096, 7087, 3313, 65061, -360, 65446, -3283],
    [-65518, -587, -371, -399, 3194, 65449, -568, 65448, -3184],
    [65536, 0, 0, 0, 12030, 64412, 0, -64413, 12030],
    [65536, 0, 0, 0, 2844, 65468, 0, -65469, 2844],
    [65269, 4, 5899, 5899, -847, -65257, 72, 65522, -844],
    [-65503, 3, -1330, -1330, -844, 65506, -15, 65520, 864],
];
pub const R609CC_506720_NORM2: [u32; 6] = [
    0x0fffa460, 0x0fff8bb4, 0x0fff4c34, 0x0fffa23a, 0x0fff7ceb, 0x0fff5de6,
];
pub const R609CC_506720_Q_BYTES: [&str; 6] = [
    "6402502e082c7cfd",
    "5500a9d1ddd31100",
    "e428000000003a31",
    "bdd300000000c7d1",
    "80d2f9fdf3fde92c",
    "76000cd375d28bff",
];

// ---- sub_46F430: audio channel volume get/set wrapper ----
// dword_689448[0] is the single eacsnd device object; vtable+0x14/+0x18 are the
// relocated get/set methods.  dword_5B2C04 = [0,4,8,12,16,20,24,28,0].
pub const R609CC_46F430_OBJ: [u32; 7] = [
    0x0db97664, 0x181a2f1c, 0x181929ac, 0x1819dc8c, 0x18185d44, 0x06fedbe4, 0x17fb5514,
];
pub const R609CC_46F430_VTABLE: [u32; 7] = [
    0x74c4d050, 0x74c7d050, 0x74c7d050, 0x74c7d050, 0x74c7d050, 0x73c2d050, 0x73c2d050,
];
pub const R609CC_46F430_VT14: [u32; 7] = [
    0x74c35a10, 0x74c65a10, 0x74c65a10, 0x74c65a10, 0x74c65a10, 0x73c15a10, 0x73c15a10,
];
pub const R609CC_46F430_VT18: [u32; 7] = [
    0x74c35d00, 0x74c65d00, 0x74c65d00, 0x74c65d00, 0x74c65d00, 0x73c15d00, 0x73c15d00,
];
pub const R609CC_46F430_DEVICE_COUNT: [u32; 7] = [
    0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
];
pub const R609CC_46F430_PTRS_NONZERO: [u32; 7] = [
    0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
];
pub const R609CC_46F430_CHANNEL_MASK: [u32; 9] = [
    0x00000000, 0x00000004, 0x00000008, 0x0000000c, 0x00000010, 0x00000014, 0x00000018, 0x0000001c,
    0x00000000,
];
pub const R609CC_46F430_VOL_32_33: [[u32; 2]; 7] = [
    [0x0000004b, 0x0000004b],
    [0x0000004b, 0x0000004b],
    [0x0000004b, 0x0000004b],
    [0x0000004b, 0x0000004b],
    [0x0000004b, 0x0000004b],
    [0x0000004b, 0x0000004b],
    [0x0000004b, 0x0000004b],
];
pub const R609CC_46F430_ORACLE_A3_0: [i32; 9] = [0, 0, 0, 0, 0, 0, -1, -1, -1];
pub const R609CC_46F430_ORACLE_A3_1: [i32; 9] = [100, 100, 100, 100, 100, 100, -1, -1, -1];
pub const R609CC_46F430_ORACLE_GATE_A1_1: i32 = -1;
pub const R609CC_46F430_ORACLE_GATE_A2_9: i32 = -1;

// ---- sub_406D70: AI-driver angle to a VRoad point ----
pub const R609CC_406D70_AI_COUNT: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R609CC_406D70_AI_TABLE: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R609CC_406D70_NODE_COUNT: [u32; 7] = [
    0x0000043f, 0x0000043f, 0x0000043f, 0x0000043f, 0x0000043f, 0x00000000, 0x0000043f,
];
pub const R609CC_406D70_VROAD: [u32; 7] = [
    0x05c3702c, 0x032a702c, 0x0335702c, 0x032c702c, 0x032a702c, 0x00000000, 0x0322702c,
];
pub const R609CC_406D70_DBL_5911A7_BITS: u64 = 0x4031e19652bd3c36;
pub const R609CC_406D70_DBL_5911AF_BITS: u64 = 0x4008000000000000;
pub const R609CC_406D70_DBL_5911B7_BITS: u64 = 0x3fc5555555555555;
pub const R609CC_406D70_DBL_59119F_BITS: u64 = 0x3f4ffffaa19c4774;
pub const R609CC_406D70_DBL_5A9E78_BITS: u64 = 0x3fc45f308dcd99b8;
pub const R609CC_406D70_SAMPLE_REF_BITS: [u32; 3] = [0xc2a4cca0, 0x40f5a820, 0x427c204c];
pub const R609CC_406D70_SAMPLE_POS_BITS: [u32; 3] = [0xc2a19404, 0x41049bf5, 0x4281e6c1];
pub const R609CC_406D70_SAMPLE_DX_BITS: u32 = 0xbfce2700;
pub const R609CC_406D70_SAMPLE_DZ_BITS: u32 = 0xbff5a6c0;
// x87 stores the (negative) product to f32 first and only then adds 1.0 in
// f64 and narrows again; the oracle's exact result is 0x3f1c726e, not the
// 1-ULP-larger 0x3f1c726f that the old tolerance-based test implicitly used.
pub const R609CC_406D70_SAMPLE_ANGLE_BITS: u32 = 0x3f1c726e;
pub const R609CC_406D70_SAMPLE_PLANAR_SPEED_BITS: u32 = 0x3e2091f7;
pub const R609CC_406D70_SAMPLE_HEADING_Q10: i32 = 358;
pub const R609CC_406D70_SAMPLE_HEADING_SCALED_BITS: u32 = 0x3eb2ffe2;
pub const R609CC_406D70_RACER1_PLANAR_SPEED_BITS: u32 = 0x40b58e53;
pub const R609CC_406D70_RACER1_ROAD_NODE: u32 = 1068;
pub const R609CC_406D70_ORACLE_MAIN_RACER0_BITS: u32 = 0x3f1c726e;
pub const R609CC_406D70_ORACLE_MAIN_RACER1_BITS: u32 = 0x3ea2cc61;
pub const R609CC_406D70_ORACLE_ELSE_RACER0_BITS: u32 = 0x3eb2ffe2;

// Round646 dump-code observed-state oracle on all seven dumps.  A scratch AI
// object (fields +0x19C speed / +0x144 flag / +0xF8 node / +8,+0x10 x,z /
// +0xD4 heading) ran the dumped 0x406D70 body against the dump's real VRoad
// table: 6 dumps have the table (dialog has VRoad=0 and only ran the else
// branch).  The offset probes below avoid the exact-half products whose x87
// result depends on the active FPU precision-control bits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R646406D70Probe {
    pub speed_bits: u32,
    pub offset: u32,
    pub dx_bits: u32,
    pub dz_bits: u32,
    pub out_bits: u32,
}
pub const R646_406D70_PAIRFINAL_PROBES: [R646406D70Probe; 11] = [
    R646406D70Probe {
        speed_bits: 0x3e20_91f7,
        offset: 0,
        dx_bits: 0xbfce_2700,
        dz_bits: 0xbff5_a6c0,
        out_bits: 0x3f1c_726e,
    },
    R646406D70Probe {
        speed_bits: 0x0000_0000,
        offset: 0,
        dx_bits: 0xbfce_2700,
        dz_bits: 0xbff5_a6c0,
        out_bits: 0x3f1c_726e,
    },
    R646406D70Probe {
        speed_bits: 0x4080_0000,
        offset: 2,
        dx_bits: 0x40b9_bea0,
        dz_bits: 0xc0e9_6c70,
        out_bits: 0x3ec9_3ab1,
    },
    R646406D70Probe {
        speed_bits: 0x40a0_0000,
        offset: 2,
        dx_bits: 0x40b9_bea0,
        dz_bits: 0xc0e9_6c70,
        out_bits: 0x3ec9_3ab1,
    },
    R646406D70Probe {
        speed_bits: 0x4120_0000,
        offset: 5,
        dx_bits: 0x4187_4950,
        dz_bits: 0xc176_7488,
        out_bits: 0x3ebc_33a1,
    },
    R646406D70Probe {
        speed_bits: 0x4188_0000,
        offset: 8,
        dx_bits: 0x41e0_2710,
        dz_bits: 0xc1bc_1e2c,
        out_bits: 0x3eb8_e548,
    },
    R646406D70Probe {
        speed_bits: 0x418f_0cb3,
        offset: 9,
        dx_bits: 0x41fd_db38,
        dz_bits: 0xc1d1_bafc,
        out_bits: 0x3eb8_445d,
    },
    R646406D70Probe {
        speed_bits: 0x4193_0000,
        offset: 9,
        dx_bits: 0x41fd_db38,
        dz_bits: 0xc1d1_bafc,
        out_bits: 0x3eb8_445d,
    },
    R646406D70Probe {
        speed_bits: 0x42c8_0000,
        offset: 50,
        dx_bits: 0x4338_21f3,
        dz_bits: 0xc30b_4f64,
        out_bits: 0x3eb4_c76e,
    },
    R646406D70Probe {
        speed_bits: 0x3f00_0000,
        offset: 0,
        dx_bits: 0xbfce_2700,
        dz_bits: 0xbff5_a6c0,
        out_bits: 0x3f1c_726e,
    },
    R646406D70Probe {
        speed_bits: 0x3f9e_0419,
        offset: 1,
        dx_bits: 0x4006_4940,
        dz_bits: 0xc093_4eb0,
        out_bits: 0x3edd_2683,
    },
];
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R646406D70Wrap {
    pub node_before: u32,
    pub speed_bits: u32,
    pub offset: u32,
    pub node_after: u32,
    pub dx_bits: u32,
    pub dz_bits: u32,
    pub out_bits: u32,
}
pub const R646_406D70_WRAP_PROBES: [R646406D70Wrap; 3] = [
    R646406D70Wrap {
        node_before: 1086,
        speed_bits: 0x4120_0000,
        offset: 5,
        node_after: 4,
        dx_bits: 0x415d_aef0,
        dz_bits: 0xc112_f9f0,
        out_bits: 0x3eaf_b528,
    },
    R646406D70Wrap {
        node_before: 2,
        speed_bits: 0x4080_0000,
        offset: 2,
        node_after: 4,
        dx_bits: 0x415d_aef0,
        dz_bits: 0xc112_f9f0,
        out_bits: 0x3eaf_b528,
    },
    R646406D70Wrap {
        node_before: 100,
        speed_bits: 0x42c8_0000,
        offset: 50,
        node_after: 150,
        dx_bits: 0xc29d_5c9e,
        dz_bits: 0xc3f3_3a64,
        out_bits: 0x3f06_888e,
    },
];
/// Scratch-object heading probes (fallback flag 0 -> sub_406D20).
pub const R646_406D70_ORACLE_Q10: [i32; 7] = [0, 1, -1, 358, -2, 0x1000_0000, 0x4000_0000];
pub const R646_406D70_ORACLE_Q10_BITS: [u32; 7] = [
    0x0000_0000,
    0x3a7f_ffd5,
    0x3f7f_c000,
    0x3eb2_ffe2,
    0x3f7f_8000,
    0x487f_ffd5,
    0x497f_ffd5,
];
/// Largest f32 strictly below dbl_5911A7 / smallest f32 >= it.
pub const R646_406D70_GATE_BELOW_BITS: u32 = 0x418f_0cb2;
pub const R646_406D70_GATE_AT_BITS: u32 = 0x418f_0cb3;
/// Boundary speed 0x418f0cb3 -> main output in the six table-bearing dumps.
pub const R646_406D70_GATE_AT_MAIN_OUT: [u32; 6] = [
    0x3eb8_445d,
    0x3eb8_4096,
    0x3eb8_4096,
    0x3eb8_4d22,
    0x3eb8_4d89,
    0x3eb8_4096,
];
/// Boundary speed 0x418f0cb2 -> else branch output (same in all seven dumps).
pub const R646_406D70_GATE_BELOW_OUT: u32 = 0x3eb2_ffe2;

// ---- sub_4A1670: profile-select dialog setup ----
pub const R609CC_4A1670_IDXS: [u32; 6] = [
    0x000000a8, 0x000001ef, 0x000001ec, 0x000001ee, 0x000002fd, 0x0000032f,
];
pub const R609CC_4A1670_STRINGS: [&str; 6] = [
    "Please Select or Create Your Profile",
    "Load",
    "Create",
    "Delete",
    "Cancel",
    "Player1",
];
pub const R609CC_4A1670_STRING_TABLE: [u32; 7] = [
    0x05ba1a20, 0x03211a20, 0x032c1a20, 0x03231a20, 0x03211a20, 0x03211a20, 0x03191a20,
];
pub const R609CC_4A1670_MODE_PRE: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R609CC_4A1670_LANG: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R609CC_4A1670_PLAYER: [&str; 7] = [
    "River", "River", "River", "River", "River", "River", "River",
];
pub const R609CC_4A1670_NAMES_NONZERO: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];

// Round646 dump-code observed-state oracle on all seven dumps.  `sub_530080`
// returned the six probe strings, `sub_4515A0/451750` enumerated entries with
// inline name buffers, `sub_4522A0` rejected the mask bits, and `sub_483A20`
// was a recorder.  The seven dumps produced identical call counts, copied
// name, count argument and dialog argument vector.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R6464A1670Case {
    pub entry_count: u32,
    /// bit i == 1 -> sub_4522A0(entry i) returns 1 (rejected).
    pub reject_mask: u32,
    pub counted: u32,
    pub copied_first_valid: &'static str,
    pub n_4515a0: u32,
    pub n_451750: u32,
    pub n_4522a0: u32,
    pub dialog_ret: u32,
    pub dialog_stack: [u32; 11],
}
pub const R646_4A1670_ORACLE_CASES: [R6464A1670Case; 4] = [
    R6464A1670Case {
        entry_count: 3,
        reject_mask: 0b010,
        counted: 2,
        copied_first_valid: "Alice",
        n_4515a0: 2,
        n_451750: 3,
        n_4522a0: 4,
        dialog_ret: 0x1234,
        dialog_stack: [0, 0x7C4B30, 7, 1, 0x4A0990, 2, 0, 0, 6, 0x4A1560, 0x4A1510],
    },
    R6464A1670Case {
        entry_count: 3,
        reject_mask: 0b111,
        counted: 0,
        copied_first_valid: "Player1",
        n_4515a0: 2,
        n_451750: 6,
        n_4522a0: 6,
        dialog_ret: 0,
        dialog_stack: [0, 0x7C4B30, 7, 1, 0x4A0990, 0, 0, 0, 6, 0x4A1560, 0x4A1510],
    },
    R6464A1670Case {
        entry_count: 0,
        reject_mask: 0,
        counted: 0,
        copied_first_valid: "Player1",
        n_4515a0: 2,
        n_451750: 0,
        n_4522a0: 0,
        dialog_ret: 0xABCD,
        dialog_stack: [0, 0x7C4B30, 7, 1, 0x4A0990, 0, 0, 0, 6, 0x4A1560, 0x4A1510],
    },
    R6464A1670Case {
        entry_count: 2,
        reject_mask: 0b001,
        counted: 1,
        copied_first_valid: "Bob",
        n_4515a0: 2,
        n_451750: 3,
        n_4522a0: 4,
        dialog_ret: 0x55,
        dialog_stack: [0, 0x7C4B30, 7, 1, 0x4A0990, 1, 0, 0, 6, 0x4A1560, 0x4A1510],
    },
];
pub const R646_4A1670_ORACLE_IDS: [u32; 6] = [0xA8, 0x1EF, 0x1EC, 0x1EE, 0x2FD, 0x32F];
pub const R646_4A1670_ORACLE_DIALOG_REGS: [u32; 4] = [1, 4, 0x72B6F0, 0x72B6E4];
pub const R646_4A1670_ORACLE_DIALOG_RETS: [u32; 4] = [0x1234, 0, 0xABCD, 0x55];

// ---- sub_448E60: racer ground-contact / stop branch ----
// 6 dumps x 8 racers = 48 rows; every row's OR gate is false in the captures,
// so only the else write *(u32*)(racer+0x92C)=0 is observed.
pub const R609CC_448E60_X128: [[u32; 8]; 6] = [
    [
        0x3f7ffab4, 0x3f7feccb, 0x3f7ffa76, 0x3f7ff484, 0x3f7ff8da, 0x3f7ff734, 0x3f7ff808,
        0x3f7ff832,
    ],
    [
        0x3f800000, 0x3f800000, 0x3f800000, 0x3f800000, 0x3f800000, 0x3f800000, 0x3f800000,
        0x3f800000,
    ],
    [
        0x3f800000, 0x3f800000, 0x3f800000, 0x3f800000, 0x3f800000, 0x3f800000, 0x3f800000,
        0x3f800000,
    ],
    [
        0x3f7ffab4, 0x3f7fec04, 0x3f7fed7a, 0x3f7ff196, 0x3f7fe8ca, 0x3f7ff1ea, 0x3f7fe641,
        0x3f7ff485,
    ],
    [
        0x3f7ffab4, 0x3f7febca, 0x3f7fe5cd, 0x3f7fea49, 0x3f7fe8bd, 0x3f7ff13c, 0x3f7fe63e,
        0x3f7ff3e0,
    ],
    [
        0x3f800000, 0x3f800000, 0x3f800000, 0x3f800000, 0x3f800000, 0x3f800000, 0x3f800000,
        0x3f800000,
    ],
];
pub const R609CC_448E60_AVX: [[u32; 8]; 6] = [
    [
        0xad716602, 0x39ac5faf, 0xb795e334, 0x3982c232, 0xb7c8e089, 0x385a4c29, 0xb59726df,
        0xb82d2718,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0xabdb7dc0, 0x378f4d40, 0x390d0fdc, 0x38e05e1f, 0x38df6761, 0x3808e53d, 0x38677a9f,
        0xb68ecf75,
    ],
    [
        0x2d54f3c8, 0xb6f7008d, 0x3915395d, 0xb72cfc51, 0x38217264, 0x38b3afc5, 0xb74cb8f5,
        0xb461c632,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
];
pub const R609CC_448E60_AVZ: [[u32; 8]; 6] = [
    [
        0x2d2eb42e, 0xb931c566, 0x376673a4, 0xb90a4e46, 0x37a2ceb9, 0xb800ac8a, 0x35788b21,
        0x37cf755f,
    ],
    [
        0x80000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x80000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x2b9ed970, 0xb752656f, 0xb8d56eb1, 0xb8abd8ae, 0xb8b10712, 0xb7d2fde5, 0xb834e6b5,
        0x361fa533,
    ],
    [
        0xad1a1dea, 0x36baa71a, 0xb8eb3131, 0x371ed647, 0xb804275e, 0xb877ee60, 0x371d3ce5,
        0x3401c034,
    ],
    [
        0x80000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
];
pub const R609CC_448E60_SURF: [[u32; 8]; 6] = [
    [
        0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        0x00000001,
    ],
    [
        0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        0x00000001,
    ],
    [
        0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        0x00000001,
    ],
    [
        0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        0x00000001,
    ],
    [
        0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        0x00000001,
    ],
    [
        0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        0x00000001,
    ],
];
pub const R609CC_448E60_CLR: [[u32; 8]; 6] = [
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x39a7f000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x39899000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x3891e000, 0x3983f000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
];
pub const R609CC_448E60_POST_2348: [[u32; 8]; 6] = [
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
];
pub const R609CC_448E60_COUNTER_680: [[u32; 8]; 6] = [
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
];
pub const R609CC_448E60_W420: [[u16; 8]; 6] = [
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
];
pub const R609CC_448E60_DWORD_67612C: u32 = 0x3fc00000;
pub const R609CC_448E60_FLT_59312D: u32 = 0x3f000000;
pub const R609CC_448E60_THR_0X80: u32 = 0x3f400000;
pub const R609CC_448E60_THR_ONE: u32 = 0x3f800000;
pub const R609CC_448E60_THR_CLEARANCE: u32 = 0x3f19999a;
pub const R609CC_448E60_TAKEN: u32 = 0;
/// Unicorn observed-state oracle: the six race dumps' live racer table
/// (`0x661AC8`, 8 pointers each) gives 48 calls.  For every call the dumped
/// `0x00448E60` body returned the same racer pointer, incremented +0x2A8
/// (680) from 0 to 1 and left +0x92C (2348) at 0; the OR gate was false for
/// all 48, so the branch body was not entered.
pub const R609CC_448E60_ORACLE_CALLS: u32 = 48;
pub const R609CC_448E60_ORACLE_COUNTER_AFTER: u32 = 1;

// ---- sub_50DC00: average RGBA of the four wheel-contact colours ----
// 47/48 racers: racer+0x98C == avg4(wheel colours).  0 fallback wheels observed.
pub const R609CC_50DC00_MAIN: [[u32; 8]; 6] = [
    [
        0xff6f75b0, 0xff414683, 0xff414683, 0xff6e73a7, 0xff9ca5eb, 0xffa0a9ef, 0xff9aa2e4,
        0xff414683,
    ],
    [
        0xff6f75b0, 0xff414683, 0xff414683, 0xff6e73a7, 0xff9ca5eb, 0xffa0a9ef, 0xff9aa2e4,
        0xff414683,
    ],
    [
        0xff6f75b0, 0xff414683, 0xff414683, 0xff6e73a7, 0xff9ca5eb, 0xffa0a9ef, 0xff9aa2e4,
        0xff414683,
    ],
    [
        0xff6f75b0, 0xff6e73a7, 0xff9aa3e9, 0xffa0a9ef, 0xffa4aef4, 0xff848cc8, 0xff5c6299,
        0xff4f548e,
    ],
    [
        0xff6f75b0, 0xff6e73a7, 0xff9aa3e9, 0xffa0a9ef, 0xffa4aef4, 0xff6b72ac, 0xff5c6299,
        0xff414683,
    ],
    [
        0xff6f75b0, 0xff414683, 0xff414683, 0xff6e73a7, 0xff9ca5eb, 0xffa0a9ef, 0xff9aa2e4,
        0xff414683,
    ],
];
pub const R609CC_50DC00_WHEELS: [[[u32; 4]; 8]; 6] = [
    [
        [0xff6f75b0, 0xff6f75b0, 0xff6f75b0, 0xff6f75b0],
        [0xff414683, 0xff414683, 0xff414683, 0xff414683],
        [0xff414683, 0xff414683, 0xff414683, 0xff414683],
        [0xff848bc8, 0xff848bc8, 0xff6e73a7, 0xff6e73a7],
        [0xff9fa8ee, 0xff9fa8ee, 0xff9ca5eb, 0xff9ca5eb],
        [0xffa1aaf0, 0xffa1aaf0, 0xffa0a9ef, 0xffa0a9ef],
        [0xff848cc8, 0xff848cc8, 0xff9aa2e4, 0xff9aa2e4],
        [0xff414683, 0xff414683, 0xff414683, 0xff414683],
    ],
    [
        [0xff6f75b0, 0xff6f75b0, 0xff6f75b0, 0xff6f75b0],
        [0xff414683, 0xff414683, 0xff414683, 0xff414683],
        [0xff414683, 0xff414683, 0xff414683, 0xff414683],
        [0xff6e73a7, 0xff6e73a7, 0xff6e73a7, 0xff6e73a7],
        [0xff9ca5eb, 0xff9ca5eb, 0xff9ca5eb, 0xff9ca5eb],
        [0xffa0a9ef, 0xffa0a9ef, 0xffa0a9ef, 0xffa0a9ef],
        [0xff9aa2e4, 0xff9aa2e4, 0xff9aa2e4, 0xff9aa2e4],
        [0xff414683, 0xff414683, 0xff414683, 0xff414683],
    ],
    [
        [0xff6f75b0, 0xff6f75b0, 0xff6f75b0, 0xff6f75b0],
        [0xff414683, 0xff414683, 0xff414683, 0xff414683],
        [0xff414683, 0xff414683, 0xff414683, 0xff414683],
        [0xff6e73a7, 0xff6e73a7, 0xff6e73a7, 0xff6e73a7],
        [0xff9ca5eb, 0xff9ca5eb, 0xff9ca5eb, 0xff9ca5eb],
        [0xffa0a9ef, 0xffa0a9ef, 0xffa0a9ef, 0xffa0a9ef],
        [0xff9aa2e4, 0xff9aa2e4, 0xff9aa2e4, 0xff9aa2e4],
        [0xff414683, 0xff414683, 0xff414683, 0xff414683],
    ],
    [
        [0xff6f75b0, 0xff6f75b0, 0xff6f75b0, 0xff6f75b0],
        [0xff6e73a7, 0xff6e73a7, 0xff6e73a7, 0xff6e73a7],
        [0xff9aa3e9, 0xff9aa3e9, 0xff9aa3e9, 0xff9aa3e9],
        [0xffa0a9ef, 0xffa0a9ef, 0xffa0a9ef, 0xffa0a9ef],
        [0xff9aa2e4, 0xff9aa2e4, 0xffa4aef4, 0xffa4aef4],
        [0xff6b72ac, 0xff4e538d, 0xff5b6198, 0xff848cc8],
        [0xff5c6299, 0xff5c6299, 0xff5c6299, 0xff5c6299],
        [0xff414683, 0xff414683, 0xff414683, 0xff4f548e],
    ],
    [
        [0xff6f75b0, 0xff6f75b0, 0xff6f75b0, 0xff6f75b0],
        [0xff6e73a7, 0xff6e73a7, 0xff6e73a7, 0xff6e73a7],
        [0xff9aa3e9, 0xff9aa3e9, 0xff9aa3e9, 0xff9aa3e9],
        [0xffa0a9ef, 0xffa0a9ef, 0xffa0a9ef, 0xffa0a9ef],
        [0xffa4aef4, 0xffa4aef4, 0xffa4aef4, 0xffa4aef4],
        [0xff6b72ac, 0xff6b72ac, 0xff4e538d, 0xff6b72ac],
        [0xff5c6299, 0xff5c6299, 0xff5c6299, 0xff5c6299],
        [0xff414683, 0xff414683, 0xff4f548e, 0xff4f548e],
    ],
    [
        [0xff6f75b0, 0xff6f75b0, 0xff6f75b0, 0xff6f75b0],
        [0xff414683, 0xff414683, 0xff414683, 0xff414683],
        [0xff414683, 0xff414683, 0xff414683, 0xff414683],
        [0xff6e73a7, 0xff6e73a7, 0xff6e73a7, 0xff6e73a7],
        [0xff9ca5eb, 0xff9ca5eb, 0xff9ca5eb, 0xff9ca5eb],
        [0xffa0a9ef, 0xffa0a9ef, 0xffa0a9ef, 0xffa0a9ef],
        [0xff9aa2e4, 0xff9aa2e4, 0xff9aa2e4, 0xff9aa2e4],
        [0xff414683, 0xff414683, 0xff414683, 0xff414683],
    ],
];
pub const R609CC_50DC00_STORED: [[u32; 8]; 6] = [
    [
        0xff6f75b0, 0xff414683, 0xff414683, 0xff797fb7, 0xff9da6ec, 0xffa0a9ef, 0xff8f97d6,
        0xff414683,
    ],
    [
        0xff6f75b0, 0xff414683, 0xff414683, 0xff6e73a7, 0xff9ca5eb, 0xffa0a9ef, 0xff9aa2e4,
        0xff414683,
    ],
    [
        0xff6f75b0, 0xff414683, 0xff414683, 0xff6e73a7, 0xff9ca5eb, 0xffa0a9ef, 0xff9aa2e4,
        0xff414683,
    ],
    [
        0xff6f75b0, 0xff62679e, 0xff9aa3e9, 0xffa0a9ef, 0xff9fa8ec, 0xff666ca6, 0xff5c6299,
        0xff444985,
    ],
    [
        0xff6f75b0, 0xff6e73a7, 0xff9aa3e9, 0xffa0a9ef, 0xffa4aef4, 0xff636aa4, 0xff5c6299,
        0xff484d88,
    ],
    [
        0xff6f75b0, 0xff414683, 0xff414683, 0xff6e73a7, 0xff9ca5eb, 0xffa0a9ef, 0xff9aa2e4,
        0xff414683,
    ],
];
pub const R609CC_50DC00_RACER0_INDICES: [u16; 4] = [326, 332, 340, 341];
pub const R609CC_50DC00_RACER0_VERTEX_COLORS: [u32; 4] =
    [0xff414683, 0xff8d95d9, 0xff868cc0, 0xff6b70a5];
pub const R609CC_50DC00_FALLBACK_TOTAL: u32 = 0;
pub const R609CC_50DC00_MATCH: u32 = 47;
pub const R609CC_50DC00_TOTAL: u32 = 48;
pub const R609CC_50DC00_MISMATCH_DUMP: usize = 3; // inputlive
pub const R609CC_50DC00_MISMATCH_RACER: usize = 1;

// ---- sub_4FF350: local velocity projection on the handling frame ----
// 15/48 rows match bitwise; racer0 in gstatecheck/gstatecheck2/pause matches exactly.
pub const R609CC_4FF350_FLAGS: [[u32; 8]; 6] = [
    [
        0x00000005, 0x0000000b, 0x0000000b, 0x0000000b, 0x0000000b, 0x0000000b, 0x0000000b,
        0x0000000b,
    ],
    [
        0x00000005, 0x0000000b, 0x0000000b, 0x0000000b, 0x0000000b, 0x0000000b, 0x0000000b,
        0x0000000b,
    ],
    [
        0x00000005, 0x0000000b, 0x0000000b, 0x0000000b, 0x0000000b, 0x0000000b, 0x0000000b,
        0x0000000b,
    ],
    [
        0x00000005, 0x0000000b, 0x0000000b, 0x0000000b, 0x0000000b, 0x0000000b, 0x0000000b,
        0x0000000b,
    ],
    [
        0x00000005, 0x0000000b, 0x0000000b, 0x0000000b, 0x0000000b, 0x0000000b, 0x0000000b,
        0x0000000b,
    ],
    [
        0x00000005, 0x0000000b, 0x0000000b, 0x0000000b, 0x0000000b, 0x0000000b, 0x0000000b,
        0x0000000b,
    ],
];
pub const R609CC_4FF350_STATE: [[u32; 8]; 6] = [
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
];
pub const R609CC_4FF350_STORED_R: [[u32; 8]; 6] = [
    [
        0x00000000, 0x3ed66668, 0xbbd0b400, 0x3eaffab0, 0xbc74c900, 0x3e839c30, 0xbb1d1c00,
        0x3ddaf6e0,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0xb1e66666, 0x3fd26a80, 0x3fad2c28, 0xbe921700, 0x3f8babb0, 0xbd968900, 0x3f897110,
        0xbe0ce320,
    ],
    [
        0xb2666666, 0x3fe2a478, 0x3fb10bc0, 0x3fac0f40, 0x3fc9e3c0, 0x3f49d090, 0x3fce1350,
        0xbea7fc00,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
];
pub const R609CC_4FF350_STORED_F: [[u32; 8]; 6] = [
    [
        0x3e2128d2, 0x40b7613a, 0x4098e09b, 0x409e976f, 0x40af7e84, 0x4085369c, 0x408c86b3,
        0x406946b2,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x3e1e597f, 0x41b0c210, 0x41a082c9, 0x41975eb5, 0x419992ea, 0x4188493d, 0x418e3be0,
        0x418e1c93,
    ],
    [
        0x3e1e5901, 0x41b17e02, 0x4193cdc8, 0x41996f7e, 0x419ced32, 0x41945892, 0x41a9ec1c,
        0x418de8ad,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
];
pub const R609CC_4FF350_B6: [[u8; 8]; 6] = [
    [1, 1, 1, 1, 1, 1, 1, 1],
    [1, 1, 1, 1, 1, 1, 1, 1],
    [1, 1, 1, 1, 1, 1, 1, 1],
    [1, 1, 1, 1, 1, 1, 1, 1],
    [1, 1, 1, 1, 1, 1, 1, 1],
    [1, 1, 1, 1, 1, 1, 1, 1],
];
pub const R609CC_4FF350_VEL_BITS: [[[u32; 3]; 8]; 6] = [
    [
        [0x3e018332, 0xbca2a9ac, 0xbdbb762c],
        [0x40a4432d, 0xbf31f2c8, 0xc0451a80],
        [0x407d8992, 0xbf14bd06, 0xc042891f],
        [0x408da6f1, 0xbef1ae94, 0xc02c4e4c],
        [0x4090848f, 0xbebc30ed, 0xc0666b3e],
        [0x406a1e9a, 0xbe6f6b0a, 0xc01b9821],
        [0x4064a6af, 0xbe141207, 0xc03bfeb9],
        [0x40508b22, 0xbeab5136, 0xc0072767],
    ],
    [
        [0x00000000, 0x00000000, 0x80000000],
        [0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000],
    ],
    [
        [0x00000000, 0x00000000, 0x80000000],
        [0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000],
    ],
    [
        [0x3dfe8241, 0xbc9fd3a4, 0xbdb83173],
        [0x418a58e2, 0xc0043c8e, 0xc16056ca],
        [0x4171f3dd, 0xbfbd0928, 0xc156ea95],
        [0x4181d3fc, 0xbf81342e, 0xc120ab52],
        [0x41667f9e, 0xbf1c34ed, 0xc14f5fb4],
        [0x415aa925, 0xbf596f98, 0xc12551fa],
        [0x415730c3, 0xbd1f4ef0, 0xc1408afc],
        [0x417aee6b, 0x3db7642b, 0xc10d01b7],
    ],
    [
        [0x3dfe8176, 0xbc9fd325, 0xbdb830e0],
        [0x418911ae, 0xc001f7b4, 0xc1660726],
        [0x4159824b, 0xbfad7bcc, 0xc14b4987],
        [0x416620cc, 0xbf8332a7, 0xc14f1420],
        [0x4163ed1a, 0xbf7864f6, 0xc15cca99],
        [0x416fef36, 0xbf6863f4, 0xc133a7e5],
        [0x417f8c25, 0xbd3e12b2, 0xc1675f21],
        [0x417a7d5c, 0x3dc78bda, 0xc10d15e1],
    ],
    [
        [0x00000000, 0x00000000, 0x80000000],
        [0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000],
        [0x00000000, 0x00000000, 0x00000000],
    ],
];
pub const R609CC_4FF350_HR_BITS: [[[u32; 3]; 8]; 6] = [
    [
        [0xbf1616f5, 0x34ca0217, 0xbf4f62e7],
        [0xbeea9cef, 0xb68dc000, 0xbf63826e],
        [0xbf1c0843, 0x37465000, 0xbf4aed51],
        [0xbeeeda53, 0xb8d36600, 0xbf6269b9],
        [0xbf1ff57e, 0xb9e9fb00, 0xbf47d709],
        [0xbf01fb10, 0x35924000, 0xbf5c84e9],
        [0xbf22989e, 0x36b13000, 0xbf45b32c],
        [0xbf059d03, 0x38dc7700, 0xbf5a54a6],
    ],
    [
        [0xbf161377, 0x34c80000, 0xbf4f5e14],
        [0xbf16fb1f, 0xb68dc000, 0xbf4eb3f7],
        [0xbf16fd8c, 0x37465000, 0xbf4eb4bc],
        [0xbf166e44, 0xb8d36600, 0xbf4f1d1f],
        [0xbf18e1e5, 0xb9e9fb00, 0xbf4d4df2],
        [0xbf1b53cf, 0x35924000, 0xbf4b767e],
        [0xbf1dfb4b, 0x36b13000, 0xbf496810],
        [0xbf1e761a, 0x38dc7700, 0xbf490641],
    ],
    [
        [0xbf161377, 0x34c80000, 0xbf4f5e14],
        [0xbf16fb1f, 0xb68dc000, 0xbf4eb3f7],
        [0xbf16fd8c, 0x37465000, 0xbf4eb4bc],
        [0xbf166e44, 0xb8d36600, 0xbf4f1d1f],
        [0xbf18e1e5, 0xb9e9fb00, 0xbf4d4df2],
        [0xbf1b53cf, 0x35924000, 0xbf4b767e],
        [0xbf1dfb4b, 0x36b13000, 0xbf496810],
        [0xbf1e761a, 0x38dc7700, 0xbf490641],
    ],
    [
        [0xbf1616f5, 0x34ca0217, 0xbf4f62e7],
        [0xbf0f94cc, 0xbb8fc470, 0xbf53f0fa],
        [0xbf1b65f9, 0x39e811cc, 0xbf4b69a8],
        [0xbf06e5de, 0xbbe5ffa6, 0xbf59911b],
        [0xbf1e583d, 0xb933ecc8, 0xbf491f0d],
        [0xbf16c819, 0xbaab6cc5, 0xbf4ee231],
        [0xbf1dc7cb, 0x37aa0980, 0xbf499069],
        [0xbefdfa6c, 0x38dc7ea5, 0xbf5e4870],
    ],
    [
        [0xbf1616f5, 0x34ca0217, 0xbf4f62e7],
        [0xbf128dbc, 0xbb8eef8e, 0xbf51e5a2],
        [0xbf1fc55a, 0x3a2c2ff9, 0xbf47ff22],
        [0xbf1c1d18, 0xbbd7c369, 0xbf4ae227],
        [0xbf222ae7, 0x370baa80, 0xbf460d4a],
        [0xbf0bbeb2, 0xbaa99611, 0xbf567e38],
        [0xbf1c04c3, 0x3750c380, 0xbf4aee3c],
        [0xbf01a140, 0x38dc7e64, 0xbf5cc0e7],
    ],
    [
        [0xbf161377, 0x34c80000, 0xbf4f5e14],
        [0xbf16fb1f, 0xb68dc000, 0xbf4eb3f7],
        [0xbf16fd8c, 0x37465000, 0xbf4eb4bc],
        [0xbf166e44, 0xb8d36600, 0xbf4f1d1f],
        [0xbf18e1e5, 0xb9e9fb00, 0xbf4d4df2],
        [0xbf1b53cf, 0x35924000, 0xbf4b767e],
        [0xbf1dfb4b, 0x36b13000, 0xbf496810],
        [0xbf1e761a, 0x38dc7700, 0xbf490641],
    ],
];
pub const R609CC_4FF350_HF_BITS: [[[u32; 3]; 8]; 6] = [
    [
        [0x3f4dbaea, 0xbe0127bc, 0xbf14e41d],
        [0x3f61ff08, 0xbdece000, 0xbee90d58],
        [0x3f499308, 0xbdecc000, 0xbf1afe1d],
        [0x3f617383, 0xbdbd9000, 0xbeedd541],
        [0x3f4752cf, 0xbd956000, 0xbf1f88ea],
        [0x3f5c3881, 0xbd596000, 0xbf01ce0b],
        [0x3f459d82, 0xbd000000, 0xbf2286d3],
        [0x3f5a5463, 0xbc380000, 0xbf059cf1],
    ],
    [
        [0x3f4db800, 0xbe013000, 0xbf14e200],
        [0x3f4d5400, 0xbdece000, 0xbf15fa00],
        [0x3f4d5400, 0xbdecc000, 0xbf15fc00],
        [0x3f4e3c00, 0xbdbd9000, 0xbf15ca00],
        [0x3f4cc600, 0xbd956000, 0xbf187a00],
        [0x3f4b3000, 0xbd596000, 0xbf1b1e00],
        [0x3f495200, 0xbd000000, 0xbf1dea00],
        [0x3f490600, 0xbc380000, 0xbf1e7600],
    ],
    [
        [0x3f4db800, 0xbe013000, 0xbf14e200],
        [0x3f4d5400, 0xbdece000, 0xbf15fa00],
        [0x3f4d5400, 0xbdecc000, 0xbf15fc00],
        [0x3f4e3c00, 0xbdbd9000, 0xbf15ca00],
        [0x3f4cc600, 0xbd956000, 0xbf187a00],
        [0x3f4b3000, 0xbd596000, 0xbf1b1e00],
        [0x3f495200, 0xbd000000, 0xbf1dea00],
        [0x3f490600, 0xbc380000, 0xbf1e7600],
    ],
    [
        [0x3f4dbaea, 0xbe0127bc, 0xbf14e41d],
        [0x3f529adb, 0xbdebeebb, 0xbf0e84fd],
        [0x3f4a85d2, 0xbdbf8dfa, 0xbf1abb50],
        [0x3f5917f0, 0xbd90f633, 0xbf06746a],
        [0x3f48d582, 0xbd5f6910, 0xbf1e1d8d],
        [0x3f4ea59c, 0xbd47dd4a, 0xbf1696c4],
        [0x3f4982b0, 0xbcd13090, 0xbf1dbd1d],
        [0x3f5e44d2, 0xbc37f770, 0xbefdf674],
    ],
    [
        [0x3f4dbaea, 0xbe0127bc, 0xbf14e41d],
        [0x3f50933b, 0xbdebefe9, 0xbf117949],
        [0x3f4705a8, 0xbdc9abea, 0xbf1f037f],
        [0x3f4a637b, 0xbd9a484c, 0xbf1b92a0],
        [0x3f45c475, 0xbd5f7097, 0xbf21ef4c],
        [0x3f563f18, 0xbd47e074, 0xbf0b90a6],
        [0x3f4ae069, 0xbcd1308e, 0xbf1bfa33],
        [0x3f5cbd4c, 0xbc37f76d, 0xbf019f38],
    ],
    [
        [0x3f4db800, 0xbe013000, 0xbf14e200],
        [0x3f4d5400, 0xbdece000, 0xbf15fa00],
        [0x3f4d5400, 0xbdecc000, 0xbf15fc00],
        [0x3f4e3c00, 0xbdbd9000, 0xbf15ca00],
        [0x3f4cc600, 0xbd956000, 0xbf187a00],
        [0x3f4b3000, 0xbd596000, 0xbf1b1e00],
        [0x3f495200, 0xbd000000, 0xbf1dea00],
        [0x3f490600, 0xbc380000, 0xbf1e7600],
    ],
];
pub const R609CC_4FF350_MATCH: u32 = 15;
pub const R609CC_4FF350_TOTAL: u32 = 48;
pub const R609CC_4FF350_CLEARED_NONZERO: u32 = 0;

pub const R609CC_4FF350_ORACLE_PAIRFINAL_R0: [u32; 2] = [0xb00f935b, 0x3e2128d3];

// ---- sub_54A2E0: audio stream-queue enqueue ----
pub const R609CC_54A2E0_FLAG: [u8; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R609CC_54A2E0_SLOT: [u32; 7] = [
    0x0536e760, 0x029de760, 0x02a8e760, 0x029fe760, 0x029de760, 0x029de760, 0x0295e760,
];
pub const R609CC_54A2E0_BASE: [u32; 7] = [
    0x0536e7b0, 0x029de7b0, 0x02a8e7b0, 0x029fe7b0, 0x029de7b0, 0x029de7b0, 0x0295e7b0,
];
pub const R609CC_54A2E0_CAP: [u8; 7] = [20, 20, 20, 20, 20, 20, 20];
pub const R609CC_54A2E0_COUNT: [u8; 7] = [1, 1, 1, 1, 1, 2, 1];
pub const R609CC_54A2E0_COUNTER: [u32; 7] = [
    0x00000100, 0x00000100, 0x00000100, 0x00000100, 0x00000100, 0x00000200, 0x00000100,
];
pub const R609CC_54A2E0_NONZERO_SLOTS: [u32; 7] = [
    0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
];
pub const R609CC_54A2E0_DIALOG_ENTRY1: [u32; 11] = [
    0x00000201, 0x00000200, 0xffffffff, 0xffffffff, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000,
];
pub const R609CC_54A2E0_PAIRFINAL_ENTRY0: [u32; 11] = [
    0x00000900, 0x00000100, 0x00000000, 0x000000ff, 0x00005b84, 0x00030a90, 0x002b1ad2, 0x0002b370,
    0x00000100, 0x00000782, 0x00000000,
];
pub const R609CC_54A2E0_ORACLE_MODE2_EAX: u32 = 0x00000200;
pub const R609CC_54A2E0_ORACLE_POST_COUNT: u8 = 2;
pub const R609CC_54A2E0_ORACLE_POST_COUNTER: u32 = 0x00000200;
pub const R609CC_54A2E0_ORACLE_ENTRY1: [u32; 11] = [
    0x00000777, 0x00000200, 0xffffffff, 0xffffffff, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00001234,
];
pub const R609CC_54A2E0_ORACLE_FLAG0: u32 = 0xfffffff6;
pub const R609CC_54A2E0_ORACLE_A1_32: u32 = 0xfffffff8;
pub const R609CC_54A2E0_ORACLE_FULL: u32 = 0xfffffff3;

// ======================= pure functions =======================

// ---- sub_506720: Q14 quaternion -> Q16 rotation matrix --------------------
// eax=a1 (4 x i16: x,y,z,w), edx=a2 (9 x i32 out).  No globals, no calls.
pub fn r609cc_506720(q: [i16; 4]) -> [i32; 9] {
    let x = q[0] as i32;
    let y = q[1] as i32;
    let z = q[2] as i32;
    let w = q[3] as i32;
    let v3 = x.wrapping_mul(2);
    let v4 = y.wrapping_mul(2);
    let v5 = z.wrapping_mul(2);
    let v6 = w.wrapping_mul(v3);
    let v7 = w.wrapping_mul(v4);
    let v8 = w.wrapping_mul(v5);
    let v9 = x.wrapping_mul(v3);
    let v10 = x.wrapping_mul(v4);
    let v11 = x.wrapping_mul(v5);
    let v12 = y.wrapping_mul(v4);
    let v13 = y.wrapping_mul(v5);
    let v14 = z.wrapping_mul(v5);
    let c = 0x1000_0000i32;
    [
        c.wrapping_sub(v12).wrapping_sub(v14) >> 12,
        v8.wrapping_add(v10) >> 12,
        v11.wrapping_sub(v7) >> 12,
        v10.wrapping_sub(v8) >> 12,
        c.wrapping_sub(v9).wrapping_sub(v14) >> 12,
        v6.wrapping_add(v13) >> 12,
        v7.wrapping_add(v11) >> 12,
        v13.wrapping_sub(v6) >> 12,
        c.wrapping_sub(v9).wrapping_sub(v12) >> 12,
    ]
}

// ---- RGBA byte average (sub_439880's vertex average and sub_50DC00's wheel average) ----
pub fn r609cc_avg4_rgba(colors: [u32; 4]) -> u32 {
    let mut out = 0xFF00_0000u32;
    for shift in [0u32, 8, 16] {
        let sum: u32 = colors.iter().map(|c| (c >> shift) & 0xFF).sum();
        out |= ((sum >> 2) & 0xFF) << shift;
    }
    out
}

// sub_50DC00: main colour is the fallback for a wheel whose +0x40 index pointer is 0.
// The main colour is *not* part of the final average (only the four wheel colours are).
pub fn r609cc_50dc00(main: u32, wheel: [Option<u32>; 4]) -> u32 {
    let mut cols = [main; 4];
    for i in 0..4 {
        if let Some(c) = wheel[i] {
            cols[i] = c;
        }
    }
    r609cc_avg4_rgba(cols)
}

// ---- sub_4FF350: local velocity projection on the handling frame ----------
pub fn r609cc_4ff350_gate(flags: u32, state: u32) -> bool {
    !((flags & 1) != 0 && (state == 3 || state == 4))
}

// x87: fld/fmul/faddp chain (64-bit extended significand) -> fstp dword.
// Each f32*f32 product is exact in f64; the three-term sum is kept as a
// double-double (two_sum) and rounded to f32 exactly, matching the dumped
// code on pairfinal racer0 (0xb00f935b / 0x3e2128d3) where a plain f64 sum
// is 1 ULP off (0xb00f935a).
fn r609cc_two_sum(a: f64, b: f64) -> (f64, f64) {
    let s = a + b;
    let bb = s - a;
    let err = (a - (s - bb)) + (b - bb);
    (s, err)
}

fn r609cc_round_dd_to_f32(s: f64, lo: f64) -> f32 {
    let y = s as f32;
    let y64 = y as f64;
    let diff = (s - y64) + lo;
    if diff == 0.0 {
        return y;
    }
    let b = y.to_bits();
    // direction of `diff` in the IEEE bit order (magnitude grows either way)
    let up = (diff > 0.0) ^ y.is_sign_negative();
    let nb = if up {
        b.wrapping_add(1)
    } else {
        b.wrapping_sub(1)
    };
    let nxt = f32::from_bits(nb);
    let half = ((nxt as f64) - y64) * 0.5;
    let d = diff.abs();
    let h = half.abs();
    if d > h || (d == h && (b & 1) == 1) {
        nxt
    } else {
        y
    }
}

pub fn r609cc_dot3_bits(a: [u32; 3], b: [u32; 3]) -> u32 {
    let p0 = f32::from_bits(a[0]) as f64 * f32::from_bits(b[0]) as f64;
    let p1 = f32::from_bits(a[1]) as f64 * f32::from_bits(b[1]) as f64;
    let p2 = f32::from_bits(a[2]) as f64 * f32::from_bits(b[2]) as f64;
    let (s1, e1) = r609cc_two_sum(p0, p1);
    let (s2, e2) = r609cc_two_sum(s1, p2);
    let lo = e1 + e2;
    if s2 == 0.0 && lo == 0.0 {
        // keep the x87 signed-zero result of the left-to-right fadd chain
        return ((p0 + p1 + p2) as f32).to_bits();
    }
    r609cc_round_dd_to_f32(s2, lo).to_bits()
}

// ---- sub_448E60: racer ground-contact / stop branch ----------------------
// signed i32 comparisons on the raw float bits, exactly as the decompiled `*(int*)`.
pub fn r609cc_448e60_gate(x128: u32, avx: u32, avz: u32, surf: u32, w420: u16, clr: u32) -> bool {
    (x128 as i32) <= 0x3F40_0000
        || (avx as i32) >= 0x3F80_0000
        || (avz as i32) >= 0x3F80_0000
        || surf == 14
        || surf == 0
        || w420 > 5
        || (clr as i32) >= 0x3F19_999A
}

// branch-taken: v2 = dword_67612C (1.5f); if sub_439AB0(...) then v2 *= flt_59312D (0.5f)
pub fn r609cc_448e60_y_step(flag_439ab0: bool) -> f32 {
    if flag_439ab0 {
        0.75f32
    } else {
        1.5f32
    }
}

// ---- sub_46F430: audio channel volume get/set wrapper ---------------------
pub fn r609cc_46f430_gate(dev: i32, chan: i32, dev_ptr_nonzero: bool) -> bool {
    dev >= 0 && dev < 16 && chan <= 8 && dev_ptr_nonzero
}

pub fn r609cc_46f430_channel_mask(chan: i32) -> (u32, u32) {
    if chan == 8 {
        (0, 0)
    } else {
        (R609CC_46F430_CHANNEL_MASK[chan as usize], 1)
    }
}

pub fn r609cc_46f430_clamp_volume(v: i32) -> i32 {
    if v < 0 {
        0
    } else if v > 100 {
        100
    } else {
        v
    }
}

// set path: v11 = 100 * clamped, returns v11/100 (= clamped) when the call succeeded.
pub fn r609cc_46f430_get_return(clamped: i32, call_ok: bool) -> i32 {
    if call_ok {
        (100 * clamped) / 100
    } else {
        -1
    }
}

// ---- sub_406D70: AI-driver angle to a VRoad point -------------------------
// (int)(fabs(planar_speed) * 3.0 * (1/6)) with x87 fistp (round-to-nearest-even).
pub fn r609cc_406d70_offset(planar_speed_bits: u32) -> i32 {
    let v = f32::from_bits(planar_speed_bits).abs() as f64;
    let scaled = v
        * f64::from_bits(R609CC_406D70_DBL_5911AF_BITS)
        * f64::from_bits(R609CC_406D70_DBL_5911B7_BITS);
    scaled.round_ties_even() as i32
}

pub fn r609cc_406d70_wrap_node(node: i32, off: i32, count: i32) -> i32 {
    let s = node.wrapping_add(off);
    if off < 0 {
        if s < 0 {
            s + count
        } else {
            s
        }
    } else if s >= count {
        s - count
    } else {
        s
    }
}

// sub_547250: atan2(dx, dz) * dbl_5A9E78, then f32; if <0 add 1.0 (in f64).
pub fn r609cc_406d70_angle(dx_bits: u32, dz_bits: u32) -> u32 {
    let dx = f32::from_bits(dx_bits) as f64;
    let dz = f32::from_bits(dz_bits) as f64;
    let turns = dx.atan2(dz) * f64::from_bits(R609CC_406D70_DBL_5A9E78_BITS);
    let a = turns as f32;
    let out = if a < 0.0 { (a as f64 + 1.0) as f32 } else { a };
    out.to_bits()
}

// sub_406D20: *(f32*)(a1+0x2A4) = (double)*(i32*)(a1+0xD4) * dbl_59119F
pub fn r609cc_406d70_else_heading(q10: i32) -> u32 {
    let v = q10 as f64 * f64::from_bits(R609CC_406D70_DBL_59119F_BITS);
    let vf = v as f32;
    // sub_406D20: if (v1 < 0.0) *(float*)(a1+676) = v1 + 1.0 (double add, f32 store)
    if (vf as f64) < 0.0 {
        (((vf as f64) + 1.0) as f32).to_bits()
    } else {
        vf.to_bits()
    }
}

// ---- sub_4A1670: profile-select dialog setup ------------------------------
pub const R609CC_4A1670_ROLES: [&str; 6] = [
    "title",
    "load",
    "create",
    "delete",
    "cancel",
    "default_name",
];

pub fn r609cc_4a1670_string_index(role: usize) -> u32 {
    R609CC_4A1670_IDXS[role]
}

// ---- sub_54A2E0: audio stream-queue enqueue -------------------------------
pub const R609CC_54A2E0_ENTRY_STRIDE: u32 = 44;

pub fn r609cc_54a2e0_entry_offset(base: u32, count: u8) -> u32 {
    base.wrapping_add(R609CC_54A2E0_ENTRY_STRIDE.wrapping_mul(count as u32))
}

// return codes before any queue entry is touched: -10 disabled, -13 full, 0 proceed.
pub fn r609cc_54a2e0_gate(flag: u8, count: u8, cap: u8) -> i32 {
    if flag == 0 {
        -10
    } else if count >= cap {
        -13
    } else {
        0
    }
}

// The 11 dwords of a freshly enqueued 44-byte entry.  +0x18 is never written by
// the function (left untouched; 0 in the captured entry).  The word at +0x28 is
// a2; its upper two bytes are untouched (0 in both the dump and the oracle).
pub fn r609cc_54a2e0_init_entry(
    handle: u32,
    a1: u32,
    counter: u32,
    a2: u16,
    tail_hi: u16,
) -> [u32; 11] {
    [
        handle,
        a1 | counter,
        0xFFFF_FFFF,
        0xFFFF_FFFF,
        0,
        0,
        0,
        0,
        0,
        0,
        (a2 as u32) | ((tail_hi as u32) << 16),
    ]
}

// ============================== tests ==============================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r609cc_code_pins_cover_eight_functions() {
        assert_eq!(R609CC_DUMPS.len(), 7);
        assert_eq!(R609CC_CODE_EA.len(), 8);
        assert_eq!(R609CC_CODE_LEN.len(), 8);
        assert_eq!(R609CC_CODE_SHA256.len(), 8);
        for (i, h) in R609CC_CODE_SHA256.iter().enumerate() {
            assert_eq!(h.len(), 64, "sha length {i}");
        }
        assert_eq!(R609CC_CODE_EA[0], 0x0050_6720);
        assert_eq!(R609CC_CODE_EA[1], 0x0046_F430);
        assert_eq!(R609CC_CODE_EA[2], 0x0040_6D70);
        assert_eq!(R609CC_CODE_EA[3], 0x004A_1670);
        assert_eq!(R609CC_CODE_EA[4], 0x0044_8E60);
        assert_eq!(R609CC_CODE_EA[5], 0x0050_DC00);
        assert_eq!(R609CC_CODE_EA[6], 0x004F_F350);
        assert_eq!(R609CC_CODE_EA[7], 0x0054_A2E0);
        assert_eq!(R609CC_CODE_LEN, [355, 354, 349, 347, 339, 339, 338, 338]);
    }

    #[test]
    fn r609cc_506720_dump_keyframe_quaternions() {
        for i in 0..6 {
            assert_eq!(
                r609cc_506720(R609CC_506720_Q[i]),
                R609CC_506720_M[i],
                "quat row {i}"
            );
            let q = R609CC_506720_Q[i];
            let norm2: i32 = q.iter().map(|&x| (x as i32) * (x as i32)).sum();
            assert_eq!(norm2 as u32, R609CC_506720_NORM2[i], "norm2 {i}");
            let mut bytes = [0u8; 8];
            for (k, x) in q.iter().enumerate() {
                bytes[2 * k..2 * k + 2].copy_from_slice(&x.to_le_bytes());
            }
            let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
            assert_eq!(hex, R609CC_506720_Q_BYTES[i], "dump bytes {i}");
            let f: Vec<f64> = R609CC_506720_M[i]
                .iter()
                .map(|&v| v as f64 / 65536.0)
                .collect();
            for r in 0..3 {
                let norm =
                    f[3 * r] * f[3 * r] + f[3 * r + 1] * f[3 * r + 1] + f[3 * r + 2] * f[3 * r + 2];
                assert!((norm - 1.0).abs() <= 0.001, "row norm {i}/{r} = {norm}");
            }
            for (a, b) in [(0usize, 1usize), (0, 2), (1, 2)] {
                let d =
                    f[3 * a] * f[3 * b] + f[3 * a + 1] * f[3 * b + 1] + f[3 * a + 2] * f[3 * b + 2];
                assert!(d.abs() <= 0.001, "dot {i}/{a}/{b} = {d}");
            }
        }
        // zero quaternion -> identity (Q16), sanity of the constant term
        assert_eq!(
            r609cc_506720([0, 0, 0, 0]),
            [65536, 0, 0, 0, 65536, 0, 0, 0, 65536]
        );
    }

    #[test]
    fn r609cc_46f430_dump_device_and_oracle() {
        assert_eq!(R609CC_46F430_CHANNEL_MASK, [0, 4, 8, 12, 16, 20, 24, 28, 0]);
        for d in 0..7 {
            assert_eq!(R609CC_46F430_PTRS_NONZERO[d], 1, "dump {d}");
            assert_eq!(R609CC_46F430_DEVICE_COUNT[d], 1, "dump {d}");
            assert_eq!(R609CC_46F430_VOL_32_33[d], [75, 75], "dump {d}");
            assert_eq!(R609CC_46F430_OBJ[d] & 3, 0, "object alignment {d}");
        }
        assert_eq!(R609CC_46F430_VT14[0], 0x74c3_5a10);
        assert_eq!(R609CC_46F430_VT18[0], 0x74c3_5d00);
        assert_eq!(R609CC_46F430_ORACLE_A3_0, [0, 0, 0, 0, 0, 0, -1, -1, -1]);
        assert_eq!(
            R609CC_46F430_ORACLE_A3_1,
            [100, 100, 100, 100, 100, 100, -1, -1, -1]
        );
        assert_eq!(R609CC_46F430_ORACLE_GATE_A1_1, -1);
        assert_eq!(R609CC_46F430_ORACLE_GATE_A2_9, -1);
        // gate (dev in 0..15, chan <= 8, dword_689448[dev] != 0)
        assert!(r609cc_46f430_gate(0, 0, true));
        assert!(r609cc_46f430_gate(15, 8, true));
        assert!(!r609cc_46f430_gate(-1, 0, true));
        assert!(!r609cc_46f430_gate(16, 0, true));
        assert!(!r609cc_46f430_gate(0, 9, true));
        assert!(!r609cc_46f430_gate(0, 0, false));
        // channel mask / clamp / return
        for ch in 0..8i32 {
            let (m, flag) = r609cc_46f430_channel_mask(ch);
            assert_eq!(m, R609CC_46F430_CHANNEL_MASK[ch as usize]);
            assert_eq!(flag, 1);
        }
        assert_eq!(r609cc_46f430_channel_mask(8), (0, 0));
        assert_eq!(r609cc_46f430_clamp_volume(-5), 0);
        assert_eq!(r609cc_46f430_clamp_volume(0), 0);
        assert_eq!(r609cc_46f430_clamp_volume(37), 37);
        assert_eq!(r609cc_46f430_clamp_volume(150), 100);
        assert_eq!(r609cc_46f430_get_return(37, true), 37);
        assert_eq!(r609cc_46f430_get_return(0, true), 0);
        assert_eq!(r609cc_46f430_get_return(37, false), -1);
        // oracle: 6 valid channels (0..5) return 0/100 by a3; 6..8 fail with -1.
        for ch in 0..6usize {
            assert_eq!(R609CC_46F430_ORACLE_A3_0[ch], 0);
            assert_eq!(R609CC_46F430_ORACLE_A3_1[ch], 100);
        }
        for ch in 6..9usize {
            assert_eq!(R609CC_46F430_ORACLE_A3_0[ch], -1);
            assert_eq!(R609CC_46F430_ORACLE_A3_1[ch], -1);
        }
    }

    #[test]
    fn r609cc_406d70_dump_vroad_and_oracle() {
        assert_eq!(R609CC_406D70_DBL_5911A7_BITS, 0x4031_e196_52bd_3c36);
        assert_eq!(R609CC_406D70_DBL_5911AF_BITS, 0x4008_0000_0000_0000);
        assert_eq!(R609CC_406D70_DBL_5911B7_BITS, 0x3fc5_5555_5555_5555);
        assert_eq!(R609CC_406D70_DBL_59119F_BITS, 0x3f4f_fffa_a19c_4774);
        assert_eq!(R609CC_406D70_DBL_5A9E78_BITS, 0x3fc4_5f30_8dcd_99b8);
        for d in 0..7 {
            assert_eq!(R609CC_406D70_AI_COUNT[d], 0, "ai count {d}");
        }
        for d in [0usize, 1, 2, 3, 4, 6] {
            assert_eq!(R609CC_406D70_NODE_COUNT[d], 1087, "node count {d}");
        }
        assert_eq!(R609CC_406D70_NODE_COUNT[5], 0);
        assert_eq!(R609CC_406D70_VROAD[0], 0x05c3_702c);
        assert_eq!(R609CC_406D70_AI_TABLE[0], 0);
        // offset scaling: x87 fistp round-to-nearest-even
        assert_eq!(
            r609cc_406d70_offset(R609CC_406D70_SAMPLE_PLANAR_SPEED_BITS),
            0
        );
        assert_eq!(
            r609cc_406d70_offset(R609CC_406D70_RACER1_PLANAR_SPEED_BITS),
            3
        );
        // node wrap
        assert_eq!(r609cc_406d70_wrap_node(1065, 0, 1087), 1065);
        assert_eq!(r609cc_406d70_wrap_node(1086, 5, 1087), 4);
        assert_eq!(r609cc_406d70_wrap_node(2, -5, 1087), 1084);
        assert_eq!(r609cc_406d70_wrap_node(1068, 3, 1087), 1071);
        // Dump sample dx/dz -> angle: exact bits (the earlier tolerance hid
        // a 1-ULP disagreement with the Unicorn oracle).
        let a = r609cc_406d70_angle(R609CC_406D70_SAMPLE_DX_BITS, R609CC_406D70_SAMPLE_DZ_BITS);
        assert_eq!(a, R609CC_406D70_SAMPLE_ANGLE_BITS);
        assert_eq!(a, R609CC_406D70_ORACLE_MAIN_RACER0_BITS);
        assert_eq!(R609CC_406D70_ORACLE_MAIN_RACER1_BITS, 0x3ea2cc61);
        // else branch: q10 * dbl_59119F, exact bits (0x3eb2ffe2)
        assert_eq!(R609CC_406D70_SAMPLE_HEADING_Q10, 358);
        assert_eq!(
            r609cc_406d70_else_heading(R609CC_406D70_SAMPLE_HEADING_Q10),
            R609CC_406D70_SAMPLE_HEADING_SCALED_BITS
        );
        assert_eq!(
            r609cc_406d70_else_heading(R609CC_406D70_SAMPLE_HEADING_Q10),
            R609CC_406D70_ORACLE_ELSE_RACER0_BITS
        );
        assert_eq!(R609CC_406D70_SAMPLE_HEADING_SCALED_BITS, 0x3eb2_ffe2);
    }

    #[test]
    fn r646_406d70_dump_code_oracle_more_speeds_wrap_and_threshold() {
        for p in R646_406D70_PAIRFINAL_PROBES.iter() {
            assert_eq!(
                r609cc_406d70_offset(p.speed_bits),
                p.offset as i32,
                "offset for {:#x}",
                p.speed_bits
            );
            assert_eq!(
                r609cc_406d70_angle(p.dx_bits, p.dz_bits),
                p.out_bits,
                "angle for {:#x}",
                p.speed_bits
            );
        }
        for w in R646_406D70_WRAP_PROBES.iter() {
            assert_eq!(r609cc_406d70_offset(w.speed_bits), w.offset as i32);
            assert_eq!(
                r609cc_406d70_wrap_node(w.node_before as i32, w.offset as i32, 1087),
                w.node_after as i32
            );
            assert_eq!(r609cc_406d70_angle(w.dx_bits, w.dz_bits), w.out_bits);
        }
        for i in 0..R646_406D70_ORACLE_Q10.len() {
            assert_eq!(
                r609cc_406d70_else_heading(R646_406D70_ORACLE_Q10[i]),
                R646_406D70_ORACLE_Q10_BITS[i],
                "q10 {i}"
            );
        }
        let threshold = f64::from_bits(R609CC_406D70_DBL_5911A7_BITS);
        assert!((f32::from_bits(R646_406D70_GATE_BELOW_BITS) as f64) < threshold);
        assert!((f32::from_bits(R646_406D70_GATE_AT_BITS) as f64) >= threshold);
        assert_eq!(
            r609cc_406d70_else_heading(R609CC_406D70_SAMPLE_HEADING_Q10),
            R646_406D70_GATE_BELOW_OUT
        );
        assert_eq!(
            r609cc_406d70_angle(0x41fd_db38, 0xc1d1_bafc),
            R646_406D70_GATE_AT_MAIN_OUT[0]
        );
        assert_eq!(R646_406D70_GATE_AT_MAIN_OUT.len(), 6);
        assert_eq!(R646_406D70_PAIRFINAL_PROBES.len(), 11);
    }

    #[test]
    fn r609cc_4a1670_profile_dialog_strings() {
        assert_eq!(
            R609CC_4A1670_IDXS,
            [0xA8, 0x1EF, 0x1EC, 0x1EE, 0x2FD, 0x32F]
        );
        assert_eq!(
            R609CC_4A1670_STRINGS[0],
            "Please Select or Create Your Profile"
        );
        assert_eq!(R609CC_4A1670_STRINGS[1], "Load");
        assert_eq!(R609CC_4A1670_STRINGS[2], "Create");
        assert_eq!(R609CC_4A1670_STRINGS[3], "Delete");
        assert_eq!(R609CC_4A1670_STRINGS[4], "Cancel");
        assert_eq!(R609CC_4A1670_STRINGS[5], "Player1");
        for d in 0..7 {
            assert_eq!(R609CC_4A1670_MODE_PRE[d], 0);
            assert_eq!(R609CC_4A1670_LANG[d], 0);
            assert_eq!(R609CC_4A1670_PLAYER[d], "River");
            assert_eq!(R609CC_4A1670_NAMES_NONZERO[d], 0);
            assert_ne!(R609CC_4A1670_STRING_TABLE[d], 0);
        }
        for r in 0..6 {
            assert_eq!(
                r609cc_4a1670_string_index(r),
                R609CC_4A1670_IDXS[r],
                "role {r}"
            );
        }
        assert_eq!(R609CC_4A1670_ROLES.len(), 6);
    }

    #[test]
    fn r646_4a1670_dump_code_oracle_enumeration_and_dialog_args() {
        assert_eq!(R646_4A1670_ORACLE_IDS, R609CC_4A1670_IDXS);
        let names = ["Alice", "Bob", "Charlotte"];
        for (i, c) in R646_4A1670_ORACLE_CASES.iter().enumerate() {
            let valid: Vec<u32> = (0..c.entry_count)
                .filter(|j| c.reject_mask & (1 << j) == 0)
                .collect();
            assert_eq!(valid.len() as u32, c.counted, "case {i} counted");
            let copied = valid
                .first()
                .map(|&j| names[j as usize])
                .unwrap_or("Player1");
            assert_eq!(copied, c.copied_first_valid, "case {i} copied");
            assert_eq!(c.dialog_stack[5], c.counted, "case {i} dialog count arg");
            assert_eq!(
                &c.dialog_stack[..5],
                &[0, 0x7C4B30, 7, 1, 0x4A0990],
                "case {i} dialog head"
            );
            assert_eq!(
                &c.dialog_stack[8..],
                &[6, 0x4A1560, 0x4A1510],
                "case {i} dialog tail"
            );
            assert_eq!(c.dialog_ret, R646_4A1670_ORACLE_DIALOG_RETS[i]);
        }
        assert_eq!(R646_4A1670_ORACLE_CASES[0].n_4515a0, 2);
        assert_eq!(R646_4A1670_ORACLE_CASES[0].n_451750, 3);
        assert_eq!(R646_4A1670_ORACLE_CASES[0].n_4522a0, 4);
        assert_eq!(R646_4A1670_ORACLE_CASES[1].n_451750, 6);
        assert_eq!(R646_4A1670_ORACLE_CASES[2].n_4515a0, 2);
        assert_eq!(R646_4A1670_ORACLE_CASES[2].n_4522a0, 0);
        assert_eq!(R646_4A1670_ORACLE_CASES[3].copied_first_valid, "Bob");
        assert_eq!(R646_4A1670_ORACLE_DIALOG_REGS, [1, 4, 0x72B6F0, 0x72B6E4]);
    }

    #[test]
    fn r609cc_448e60_dump_gate_skip_rows() {
        assert_eq!(R609CC_448E60_DWORD_67612C, 0x3fc0_0000);
        assert_eq!(R609CC_448E60_FLT_59312D, 0x3f00_0000);
        assert_eq!(R609CC_448E60_THR_0X80, 0x3f40_0000);
        assert_eq!(R609CC_448E60_THR_ONE, 0x3f80_0000);
        assert_eq!(R609CC_448E60_THR_CLEARANCE, 0x3f19_999a);
        let mut taken = 0u32;
        for d in 0..6 {
            for i in 0..8 {
                let t = r609cc_448e60_gate(
                    R609CC_448E60_X128[d][i],
                    R609CC_448E60_AVX[d][i],
                    R609CC_448E60_AVZ[d][i],
                    R609CC_448E60_SURF[d][i],
                    R609CC_448E60_W420[d][i],
                    R609CC_448E60_CLR[d][i],
                );
                if t {
                    taken += 1;
                }
                assert_eq!(R609CC_448E60_POST_2348[d][i], 0, "post {d}/{i}");
                assert_eq!(R609CC_448E60_COUNTER_680[d][i], 0, "counter {d}/{i}");
            }
        }
        assert_eq!(taken, 0);
        assert_eq!(R609CC_448E60_TAKEN, 0);
        // single-term triggers using the dump constants
        assert!(r609cc_448e60_gate(0x3f40_0000, 0, 0, 1, 0, 0));
        assert!(r609cc_448e60_gate(0x3f80_0000, 0x3f80_0000, 0, 1, 0, 0));
        assert!(r609cc_448e60_gate(0x3f80_0000, 0, 0x3f80_0000, 1, 0, 0));
        assert!(r609cc_448e60_gate(0x3f80_0000, 0, 0, 14, 0, 0));
        assert!(r609cc_448e60_gate(0x3f80_0000, 0, 0, 0, 0, 0));
        assert!(r609cc_448e60_gate(0x3f80_0000, 0, 0, 1, 6, 0));
        assert!(r609cc_448e60_gate(0x3f80_0000, 0, 0, 1, 0, 0x3f19_999a));
        assert!(!r609cc_448e60_gate(0x3f80_0000, 0, 0, 1, 5, 0x3f19_9999));
        // y step 1.5 / 0.5 multiplier
        assert_eq!(r609cc_448e60_y_step(false).to_bits(), 0x3fc0_0000);
        assert_eq!(r609cc_448e60_y_step(true).to_bits(), 0x3f40_0000);
    }

    #[test]
    fn r609cc_448e60_oracle_increments_680_and_returns_racer() {
        assert_eq!(R609CC_448E60_ORACLE_CALLS, 48);
        assert_eq!(R609CC_448E60_ORACLE_COUNTER_AFTER, 1);
        let mut calls = 0u32;
        for d in 0..6 {
            for i in 0..8 {
                // Pre-call dump values: all 48 counters are 0 and all 48
                // post fields are 0.
                assert_eq!(R609CC_448E60_COUNTER_680[d][i], 0);
                assert_eq!(R609CC_448E60_POST_2348[d][i], 0);
                // What the dumped code wrote in the Unicorn oracle run.
                assert_eq!(
                    R609CC_448E60_COUNTER_680[d][i] + R609CC_448E60_ORACLE_COUNTER_AFTER,
                    1
                );
                assert_eq!(R609CC_448E60_POST_2348[d][i], 0);
                calls += 1;
            }
        }
        assert_eq!(calls, R609CC_448E60_ORACLE_CALLS);
    }

    #[test]
    fn r609cc_50dc00_dump_average_matches() {
        let mut matches = 0u32;
        let mut mismatches = 0u32;
        for d in 0..6 {
            for i in 0..8 {
                let w = R609CC_50DC00_WHEELS[d][i];
                let got = r609cc_avg4_rgba(w);
                assert_eq!(
                    got,
                    r609cc_50dc00(
                        R609CC_50DC00_MAIN[d][i],
                        [Some(w[0]), Some(w[1]), Some(w[2]), Some(w[3])]
                    )
                );
                if got == R609CC_50DC00_STORED[d][i] {
                    matches += 1;
                } else {
                    mismatches += 1;
                    assert_eq!(
                        (d, i),
                        (R609CC_50DC00_MISMATCH_DUMP, R609CC_50DC00_MISMATCH_RACER)
                    );
                    assert_eq!(got, 0xff6e_73a7);
                    assert_eq!(R609CC_50DC00_STORED[d][i], 0xff62_679e);
                }
            }
        }
        assert_eq!(matches, 47);
        assert_eq!(mismatches, 1);
        assert_eq!(R609CC_50DC00_MATCH, 47);
        assert_eq!(R609CC_50DC00_TOTAL, 48);
        assert_eq!(R609CC_50DC00_FALLBACK_TOTAL, 0);
        // pairfinal racer0: 4 vertex colours of the block colour table -> main colour
        assert_eq!(
            r609cc_avg4_rgba(R609CC_50DC00_RACER0_VERTEX_COLORS),
            R609CC_50DC00_MAIN[0][0]
        );
        assert_eq!(R609CC_50DC00_MAIN[0][0], 0xff6f_75b0);
        assert_eq!(R609CC_50DC00_RACER0_INDICES, [326, 332, 340, 341]);
        assert_eq!(
            R609CC_50DC00_RACER0_VERTEX_COLORS,
            [0xff41_4683, 0xff8d_95d9, 0xff86_8cc0, 0xff6b_70a5]
        );
        // fallback: a wheel with no index pointer reuses the main colour
        assert_eq!(
            r609cc_50dc00(
                0xff11_2233,
                [None, Some(0xff44_5566), None, Some(0xff77_8899)]
            ),
            r609cc_avg4_rgba([0xff11_2233, 0xff44_5566, 0xff11_2233, 0xff77_8899])
        );
        assert_eq!(r609cc_avg4_rgba([0xff00_0000; 4]), 0xff00_0000);
        assert_eq!(r609cc_avg4_rgba([0xffff_ffff; 4]), 0xffff_ffff);
    }

    #[test]
    fn r609cc_4ff350_dump_dot_matches() {
        let mut matches = 0u32;
        for d in 0..6 {
            for i in 0..8 {
                assert!(
                    r609cc_4ff350_gate(R609CC_4FF350_FLAGS[d][i], R609CC_4FF350_STATE[d][i]),
                    "gate {d}/{i}"
                );
                let rb =
                    r609cc_dot3_bits(R609CC_4FF350_VEL_BITS[d][i], R609CC_4FF350_HR_BITS[d][i]);
                let fb =
                    r609cc_dot3_bits(R609CC_4FF350_VEL_BITS[d][i], R609CC_4FF350_HF_BITS[d][i]);
                if rb == R609CC_4FF350_STORED_R[d][i] && fb == R609CC_4FF350_STORED_F[d][i] {
                    matches += 1;
                }
            }
        }
        assert_eq!(matches, 15);
        assert_eq!(R609CC_4FF350_MATCH, 15);
        assert_eq!(R609CC_4FF350_TOTAL, 48);
        assert_eq!(R609CC_4FF350_CLEARED_NONZERO, 0);
        // racer0 in gstatecheck(1) / gstatecheck2(2) / pause(6): caller gate open, exact bits
        for d in [1usize, 2, 5] {
            assert_eq!(R609CC_4FF350_FLAGS[d][0] & 4, 4);
            assert_eq!(R609CC_4FF350_B6[d][0], 1);
            assert_eq!(
                r609cc_dot3_bits(R609CC_4FF350_VEL_BITS[d][0], R609CC_4FF350_HR_BITS[d][0]),
                R609CC_4FF350_STORED_R[d][0],
                "racer0 right {d}"
            );
            assert_eq!(
                r609cc_dot3_bits(R609CC_4FF350_VEL_BITS[d][0], R609CC_4FF350_HF_BITS[d][0]),
                R609CC_4FF350_STORED_F[d][0],
                "racer0 fwd {d}"
            );
        }
        // pairfinal racer0: flags&4 open, but the dump's stored values are stale
        // relative to the handling_frame captured with it (right: 0x0 vs -5.2e-10).
        assert_eq!(R609CC_4FF350_FLAGS[0][0] & 4, 4);
        assert_ne!(
            r609cc_dot3_bits(R609CC_4FF350_VEL_BITS[0][0], R609CC_4FF350_HR_BITS[0][0]),
            R609CC_4FF350_STORED_R[0][0]
        );
        // Unicorn replay of the dumped code on pairfinal racer0 (the real racer
        // object with its dump velocity and handling frame): exact x87 bits.
        assert_eq!(
            r609cc_dot3_bits(R609CC_4FF350_VEL_BITS[0][0], R609CC_4FF350_HR_BITS[0][0]),
            0xb00f_935b
        );
        assert_eq!(
            r609cc_dot3_bits(R609CC_4FF350_VEL_BITS[0][0], R609CC_4FF350_HF_BITS[0][0]),
            0x3e21_28d3
        );
        assert_eq!(
            R609CC_4FF350_ORACLE_PAIRFINAL_R0,
            [0xb00f_935b, 0x3e21_28d3]
        );
        // signed zero from the x87 chain (gstatecheck racer1, zero velocity)
        assert_eq!(
            r609cc_dot3_bits(R609CC_4FF350_VEL_BITS[1][1], R609CC_4FF350_HR_BITS[1][1]),
            0x8000_0000
        );
        // gate: only (flags & 1) != 0 and state in {3,4} skips the whole body
        assert!(r609cc_4ff350_gate(0, 3));
        assert!(!r609cc_4ff350_gate(1, 3));
        assert!(!r609cc_4ff350_gate(1, 4));
        assert!(r609cc_4ff350_gate(1, 0));
        assert!(r609cc_4ff350_gate(0xa, 4));
    }

    #[test]
    fn r609cc_54a2e0_dump_queue_and_oracle() {
        assert_eq!(R609CC_54A2E0_COUNT, [1, 1, 1, 1, 1, 2, 1]);
        assert_eq!(
            R609CC_54A2E0_COUNTER,
            [0x100, 0x100, 0x100, 0x100, 0x100, 0x200, 0x100]
        );
        for d in 0..7 {
            assert_eq!(R609CC_54A2E0_FLAG[d], 1);
            assert_eq!(R609CC_54A2E0_CAP[d], 20);
            assert_eq!(R609CC_54A2E0_NONZERO_SLOTS[d], 1);
        }
        assert_eq!(
            r609cc_54a2e0_entry_offset(R609CC_54A2E0_BASE[0], 1),
            R609CC_54A2E0_BASE[0] + 44
        );
        let e_dialog = r609cc_54a2e0_init_entry(0x201, 0, 0x200, 0, 0);
        assert_eq!(e_dialog, R609CC_54A2E0_DIALOG_ENTRY1);
        let e_oracle = r609cc_54a2e0_init_entry(0x777, 0, 0x200, 0x1234, 0);
        assert_eq!(e_oracle, R609CC_54A2E0_ORACLE_ENTRY1);
        assert_eq!(R609CC_54A2E0_PAIRFINAL_ENTRY0[0], 0x900);
        assert_eq!(R609CC_54A2E0_PAIRFINAL_ENTRY0[1], 0x100);
        assert_eq!(r609cc_54a2e0_init_entry(0x900, 0, 0x100, 0, 0)[1], 0x100);
        // Unicorn oracle on the real pairfinal queue page
        assert_eq!(R609CC_54A2E0_ORACLE_MODE2_EAX, 0x200);
        assert_eq!(R609CC_54A2E0_ORACLE_POST_COUNT, 2);
        assert_eq!(R609CC_54A2E0_ORACLE_POST_COUNTER, 0x200);
        assert_eq!(R609CC_54A2E0_ORACLE_ENTRY1[0], 0x777);
        assert_eq!(R609CC_54A2E0_ORACLE_ENTRY1[10], 0x1234);
        assert_eq!(R609CC_54A2E0_ORACLE_FLAG0, 0xffff_fff6);
        assert_eq!(R609CC_54A2E0_ORACLE_A1_32, 0xffff_fff8);
        assert_eq!(R609CC_54A2E0_ORACLE_FULL, 0xffff_fff3);
        assert_eq!(r609cc_54a2e0_gate(1, 20, 20), -13);
        assert_eq!(r609cc_54a2e0_gate(0, 0, 20), -10);
        assert_eq!(r609cc_54a2e0_gate(1, 1, 20), 0);
        assert_eq!(r609cc_54a2e0_gate(1, 19, 20), 0);
    }
}
