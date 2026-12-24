//! Round 628 Batch JE -- dump-numeric alignment of 12 functions (265..272 B).
//!
//! Evidence is limited to the decompiled bodies, capstone over the exact pinned
//! byte ranges, and the seven sparse, ranges-mapped dumps loaded through
//! `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea, size)`,
//! never raw VA indexing). Every one of the 12 code ranges is byte-identical
//! in 7/7 dumps (total 3224 bytes).
//!
//! Shape: one `FnMeta` table for the 12 pinned ranges, one `U32Obs` table for
//! the dumped globals that select their branches, and table-driven models.

#![allow(dead_code)]

pub const R628JE_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy)]
pub struct FnMeta {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
}

pub const R628JE_FUNCS: [FnMeta; 12] = [
    FnMeta {
        name: "sub_518FF0",
        ea: 0x0051_8FF0,
        size: 265,
        sha256: "a3f15378ded18f78b4c5b7681cea5d10b7c046c4bf1f75e7a63571c355eda0d8",
        fnv64: 0xa81b_9fe7_a504_b969,
    },
    FnMeta {
        name: "sub_4154E0",
        ea: 0x0041_54E0,
        size: 267,
        sha256: "6130f50af555151c5c91462cdf23bb881540f6b2d4d3342895901850be7bbf8c",
        fnv64: 0x8dd7_2d3f_9ffd_c1b4,
    },
    FnMeta {
        name: "sub_4469D0",
        ea: 0x0044_69D0,
        size: 267,
        sha256: "539d4a7839643033b873a7497cbca508f83076e9198e495c7dd2ed0ca94694b9",
        fnv64: 0x9c7d_a406_7d1b_aa74,
    },
    FnMeta {
        name: "sub_4156D0",
        ea: 0x0041_56D0,
        size: 268,
        sha256: "82de34c6d97e2cc3e83ca5a3fd0579f8f59ac131da725d52f389e0b3c3cff732",
        fnv64: 0x38d4_3662_730d_a21d,
    },
    FnMeta {
        name: "sub_4606F0",
        ea: 0x0046_06F0,
        size: 268,
        sha256: "caf0342e5c3f86a41b31a779c4d634a7022d98613be650fae359fc3a0ec09de1",
        fnv64: 0x2730_115e_be3a_d8cc,
    },
    FnMeta {
        name: "sub_52F560",
        ea: 0x0052_F560,
        size: 268,
        sha256: "fbc5d0db1e4267f80957a99e9cc1bb2da644e92abc0ce4ddb507c5226775937e",
        fnv64: 0x938e_0294_9541_aae7,
    },
    FnMeta {
        name: "sub_49C330",
        ea: 0x0049_C330,
        size: 269,
        sha256: "129bb18362da6aed4aaed7770c5f9c5492325a6e210d03106886ed7295125b4a",
        fnv64: 0x1f4b_870e_0d31_e8e2,
    },
    FnMeta {
        name: "sub_519D50",
        ea: 0x0051_9D50,
        size: 269,
        sha256: "a263167367a918d284b0180dd83467a77a067f666a9675e155b57948d8e03c14",
        fnv64: 0x603c_f380_a643_5b00,
    },
    FnMeta {
        name: "sub_5108F0",
        ea: 0x0051_08F0,
        size: 270,
        sha256: "5dcab2d340e19bd9dac0569b0b995f447c0707a84df1cc4a47bfac6ff25da458",
        fnv64: 0x6361_87bd_67a4_c75b,
    },
    FnMeta {
        name: "sub_5193E0",
        ea: 0x0051_93E0,
        size: 270,
        sha256: "d35117b5e928a91d09605d0d2ef6f43ca7d05b6de337901d2bfa9cdacee19150",
        fnv64: 0xff25_b7c9_2e42_9d99,
    },
    FnMeta {
        name: "sub_520F20",
        ea: 0x0052_0F20,
        size: 271,
        sha256: "48a05f7f4006c95f0b9b1598351d7a775d2d6dc6486c19413800d2cc3943ce6d",
        fnv64: 0xdfb4_444a_b0f9_ff90,
    },
    FnMeta {
        name: "sub_4FE020",
        ea: 0x004F_E020,
        size: 272,
        sha256: "4b37a1a50900cf3d369b9c5d62b6318136cdd30a98d5edc02c121507722de67c",
        fnv64: 0xf93a_6021_01bd_421d,
    },
];

pub const R628JE_TOTAL_BYTES: u32 = 3224;

// ---------------------------------------------------------------------------
// Dump observations: value of the same global in the seven dumps, in
// `R628JE_DUMPS` order.
// ---------------------------------------------------------------------------

pub struct U32Obs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u32; 7],
}

pub const R628JE_U32_OBS: &[U32Obs] = &[
    U32Obs {
        label: "4154E0.87EE74",
        ea: 0x0087_EE74,
        vals: [0; 7],
    },
    U32Obs {
        label: "4156D0.87EE74",
        ea: 0x0087_EE74,
        vals: [0; 7],
    },
    U32Obs {
        label: "4606F0.72B5B8",
        ea: 0x0072_B5B8,
        vals: [0; 7],
    },
    U32Obs {
        label: "4606F0.729284",
        ea: 0x0072_9284,
        vals: [1, 1, 1, 1, 1, 0, 1],
    },
    U32Obs {
        label: "4606F0.681720",
        ea: 0x0068_1720,
        vals: [0; 7],
    },
    U32Obs {
        label: "52F560.5C3998",
        ea: 0x005C_3998,
        vals: [0; 7],
    },
    U32Obs {
        label: "52F560.853A98",
        ea: 0x0085_3A98,
        vals: [3840, 3840, 3840, 3840, 3840, 640, 3840],
    },
    U32Obs {
        label: "52F560.853A9C",
        ea: 0x0085_3A9C,
        vals: [2160, 2160, 2160, 2160, 2160, 480, 2160],
    },
    U32Obs {
        label: "52F560.898B2C",
        ea: 0x0089_8B2C,
        vals: [0; 7],
    },
    U32Obs {
        label: "52F560.5B2BB0",
        ea: 0x005B_2BB0,
        vals: [
            1835008, 1835008, 1835008, 1835008, 1835008, 2097152, 1835008,
        ],
    },
    U32Obs {
        label: "4156D0.5CCE00",
        ea: 0x005C_CE00,
        vals: [65535, 65535, 65535, 65535, 65535, 0, 65535],
    },
    U32Obs {
        label: "49C330.7C4CEC",
        ea: 0x007C_4CEC,
        vals: [2; 7],
    },
    U32Obs {
        label: "49C330.7C4CE4",
        ea: 0x007C_4CE4,
        vals: [0; 7],
    },
    U32Obs {
        label: "49C330.7C4D24",
        ea: 0x007C_4D24,
        vals: [0; 7],
    },
    U32Obs {
        label: "49C330.7C4BEC",
        ea: 0x007C_4BEC,
        vals: [0; 7],
    },
    U32Obs {
        label: "519D50.8539F8",
        ea: 0x0085_39F8,
        vals: [3840, 3840, 3840, 3840, 3840, 640, 3840],
    },
    U32Obs {
        label: "520F20.7C4BE4",
        ea: 0x007C_4BE4,
        vals: [0; 7],
    },
    U32Obs {
        label: "520F20.7C4BEC",
        ea: 0x007C_4BEC,
        vals: [0; 7],
    },
    U32Obs {
        label: "520F20.82581C",
        ea: 0x0082_581C,
        vals: [0; 7],
    },
    U32Obs {
        label: "4FE020.7C4CD4",
        ea: 0x007C_4CD4,
        vals: [0; 7],
    },
    U32Obs {
        label: "4FE020.853B64",
        ea: 0x0085_3B64,
        vals: [512, 512, 512, 512, 512, 0, 512],
    },
    U32Obs {
        label: "4FE020.853B5C",
        ea: 0x0085_3B5C,
        vals: [559, 466, 468, 669, 674, 0, 470],
    },
    U32Obs {
        label: "4FE020.59BBD8",
        ea: 0x0059_BBD8,
        vals: [0x3D00_0000; 7],
    },
];

pub struct U16Obs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u16; 7],
}

pub const R628JE_U16_OBS: [U16Obs; 1] = [U16Obs {
    label: "520F20.82650E",
    ea: 0x0082_650E,
    vals: [0; 7],
}];

pub const R628JE_52F560_89A340_NONZERO: [bool; 7] = [true, true, true, true, true, false, true];
pub const R628JE_52F560_89A33C_NONZERO: [bool; 7] = [true, true, true, true, true, false, true];

// ---------------------------------------------------------------------------
// Constants read off the decompiled bodies / pinned disassembly.
// ---------------------------------------------------------------------------

// sub_518FF0 (shell launch through the roger.exe App Paths value)
pub const R628JE_518FF0_REG_PATH_VA: u32 = 0x0059_EA28;
pub const R628JE_518FF0_LEAVE_VA: u32 = 0x0059_EA66;
pub const R628JE_518FF0_CREATE_VA: u32 = 0x0059_EA6E;
pub const R628JE_518FF0_JOIN_VA: u32 = 0x0059_EA77;
pub const R628JE_518FF0_REG_PATH: &str =
    "Software\\Microsoft\\Windows\\CurrentVersion\\App Paths\\roger.exe";
pub const R628JE_518FF0_LEAVE: &str = " /leave";
pub const R628JE_518FF0_CREATE: &str = " /create";
pub const R628JE_518FF0_JOIN: &str = " /join ";
pub const R628JE_518FF0_HKLM: u32 = 0x8000_0002;
pub const R628JE_518FF0_ACCESS: u32 = 0xF003F;
pub const R628JE_518FF0_CB_DATA: u32 = 260;
pub const R628JE_518FF0_WINEXEC_MODE: u32 = 4;

// sub_4154E0 (script trigger; commands 59/58/69 and random gate 50/100)
pub const R628JE_4154E0_RAND_MOD: u32 = 100;
pub const R628JE_4154E0_RAND_CUT: u32 = 0x32; // 50
pub const R628JE_4154E0_CMD_MAIN: u32 = 59; // 0x3B
pub const R628JE_4154E0_CMD_A1: u32 = 58; // 0x3A
pub const R628JE_4154E0_CMD_NULL: u32 = 69; // 0x45
pub const R628JE_4154E0_STATE_LIMIT: u32 = 14; // 0xE
pub const R628JE_4154E0_STATE_ADD: u32 = 3;

// sub_4469D0 (quad from extents/centre + four UV rows)
pub const R628JE_4469D0_ONE: u32 = 0x3F80_0000; // 1065353216 = 1.0f
pub const R628JE_4469D0_EXTENT_3_5: u32 = 0x4060_0000; // caller passes 3.5 four times
pub const R628JE_4469D0_CALL_A: u32 = 0x0045_4100;
pub const R628JE_4469D0_CALL_B: u32 = 0x0045_4E60;

// sub_4156D0 (mode command pair table)
pub const R628JE_4156D0_INDEX_FIELD: u32 = 0x6C8; // 1736
pub const R628JE_4156D0_ARRAY: u32 = 0x005C_CE00;
pub const R628JE_4156D0_WORD_FFFF: u16 = 0xFFFF;
pub const R628JE_4156D0_CODES: [[u32; 3]; 2] = [[56, 55, 57], [52, 51, 53]]; // 0x38/0x37/0x39, 0x34/0x33/0x35
pub const R628JE_4156D0_STATE_ADD: u32 = 4;
pub const R628JE_4156D0_STATE_LIMIT: u32 = 14;

// sub_4606F0 (low-word gate 13 + launch probes)
pub const R628JE_4606F0_WORD: u32 = 13; // 0xD
pub const R628JE_4606F0_PROBE_IDS: [u32; 4] = [270, 374, 119, 223]; // 0x10E, 0x176, 0x77, 0xDF
pub const R628JE_4606F0_RESULTS: [u32; 4] = [0x4800, 0x5000, 0x4800, 0x5000]; // 18432, 20480
pub const R628JE_4606F0_PROBE_TAG: u32 = 0x10; // 16
pub const R628JE_4606F0_BASE_FIELD_ADD: u32 = 0x267; // added to dword_681720

// sub_52F560 (FFN display init)
pub const R628JE_52F560_MODE_SET: u32 = 16;
pub const R628JE_52F560_WIDTH_CUTOFF: u32 = 400; // 0x190
pub const R628JE_52F560_FMT_640: &str = "%s640.ffn"; // 0x59F8BE
pub const R628JE_52F560_FMT_320: &str = "%s320.ffn"; // 0x59F8C8
pub const R628JE_52F560_SUFFIX: &str = ".ffn"; // 0x5B8460
pub const R628JE_52F560_FLAG_ADDR: u32 = 0x0089_8B2C;
pub const R628JE_52F560_HANDLE_FIELD: u32 = 0x0089_A340;
pub const R628JE_52F560_HANDLE2_FIELD: u32 = 0x0089_A33C;
pub const R628JE_52F560_MEM_FIELD: u32 = 0x005B_2BB0;
pub const R628JE_52F560_MEM_STEP: u32 = 0x20000; // 131072

// sub_49C330 (reset/bitmask scan, replays pass only when 7C4BEC == 1)
pub const R628JE_49C330_STATUS_OFFSET: u32 = 0x2AC; // 684; value 4 skips
pub const R628JE_49C330_SKIP_STATUS: u32 = 4;
pub const R628JE_49C330_REPLAY_MODE: u32 = 1;

// sub_5193E0 (16-byte slot removal)
pub const R628JE_5193E0_STRIDE: u32 = 16;
pub const R628JE_5193E0_SENTINEL: u32 = 32766; // 0x7FFE

// sub_520F20 (frame phase chain)
pub const R628JE_520F20_TICK_ARG: u32 = 100; // 0x64
pub const R628JE_520F20_STAGES: [u32; 5] = [
    0x0042_B920,
    0x0051_B890,
    0x0051_15F0,
    0x0055_FE60,
    0x0045_9E60,
];
pub const R628JE_520F20_TAIL: u32 = 0x0052_1030;
pub const R628JE_520F20_REPLAY: u32 = 0x0051_D4F0;
pub const R628JE_520F20_TICKER: u32 = 0x004F_7340;

// sub_4FE020 (time-limit scale)
pub const R628JE_4FE020_FACTOR_NUM: i32 = 95;
pub const R628JE_4FE020_FACTOR_DEN: i32 = 100;
pub const R628JE_4FE020_BOOST: u32 = 0x3D00_0000; // 0.03125f
pub const R628JE_4FE020_FLAGS_OFF: u32 = 0x1F8; // 504
pub const R628JE_4FE020_STATUS_OFF: u32 = 0x2AC; // 684
pub const R628JE_4FE020_LOCKED_OFF: u32 = 0x453; // 1107
pub const R628JE_4FE020_ACCEL_PTR_OFF: u32 = 0x474; // 1140
pub const R628JE_4FE020_ACCEL_OFF: u32 = 0x178; // 376
pub const R628JE_4FE020_LIMIT_OFF: u32 = 0x4E0; // 1248
pub const R628JE_4FE020_CUR_OFF: u32 = 0x57C; // 1404

// ---------------------------------------------------------------------------
// Minimal models (pure Rust, no retail data copied).
// ---------------------------------------------------------------------------

fn r628je_bs(label: &str) -> [u32; 7] {
    R628JE_U32_OBS
        .iter()
        .find(|o| o.label == label)
        .expect("known U32 observation")
        .vals
}

// ---- sub_518FF0 -----------------------------------------------------------

#[derive(Debug, PartialEq, Eq)]
pub struct Out518ff0 {
    pub ret: u32,
    pub command: Option<String>,
    pub exec_mode: Option<u32>,
}

pub fn r628je_518ff0_model(
    open_ret: u32,
    query_ret: u32,
    base: &str,
    join_arg: Option<&str>,
    exec_ret: u32,
) -> Out518ff0 {
    if open_ret != 0 {
        return Out518ff0 {
            ret: open_ret,
            command: None,
            exec_mode: None,
        };
    }
    if query_ret != 0 {
        return Out518ff0 {
            ret: query_ret,
            command: None,
            exec_mode: None,
        };
    }
    let mut cmd = String::from(base);
    cmd.push_str(R628JE_518FF0_LEAVE);
    match join_arg {
        Some(a) => {
            cmd.push_str(R628JE_518FF0_JOIN);
            cmd.push_str(a);
        }
        None => cmd.push_str(R628JE_518FF0_CREATE),
    }
    Out518ff0 {
        ret: exec_ret,
        command: Some(cmd),
        exec_mode: Some(R628JE_518FF0_WINEXEC_MODE),
    }
}

// ---- sub_4154E0 -----------------------------------------------------------

/// One trace step is `(callee_va, command_or_flag_immediate)`.
pub fn r628je_4154e0_model(
    a1_nonzero: bool,
    rand_rem: u32,
    f4132e0: u32,
    g87ee74: u32,
    e80_nonzero: bool,
) -> (Option<u32>, Vec<(u32, u32)>) {
    let proceed = a1_nonzero || rand_rem <= R628JE_4154E0_RAND_CUT || f4132e0 == 0;
    if !proceed {
        return (Some(f4132e0), Vec::new());
    }
    let r = g87ee74 + R628JE_4154E0_STATE_ADD;
    if r >= R628JE_4154E0_STATE_LIMIT {
        return (Some(r), Vec::new());
    }
    let mut tr = Vec::new();
    if e80_nonzero {
        tr.push((0x0041_3DA0, 0));
    }
    tr.push((0x0041_3550, R628JE_4154E0_CMD_MAIN));
    tr.push((0x0041_3330, 1));
    // g + 2 is always < 14 when g + 4 < 14, so the 413DA0(a2, 1) path is dead.
    tr.push((0x0041_3F20, 0));
    tr.push((
        0x0041_3550,
        if a1_nonzero {
            R628JE_4154E0_CMD_A1
        } else {
            R628JE_4154E0_CMD_NULL
        },
    ));
    tr.push((0x0041_3330, 0));
    (None, tr)
}

// ---- sub_4469D0 -----------------------------------------------------------

#[derive(Debug, PartialEq)]
pub struct Out4469d0 {
    pub quad: [[f32; 3]; 4],
    pub uv_color: [[u32; 3]; 4],
    pub calls: [u32; 2],
}

pub fn r628je_4469d0_model(
    a1: f32,
    a2: f32,
    a3: f32,
    a4: f32,
    a8: f32,
    a9: f32,
    a10: f32,
    a11: u32,
) -> Out4469d0 {
    let one = f32::from_bits(R628JE_4469D0_ONE);
    let x0 = a8 - a1;
    let x1 = a8 + a2;
    let z1 = a10 + a3;
    let z0 = a10 - a4;
    Out4469d0 {
        quad: [[x0, a9, z1], [x1, a9, z1], [x1, a9, z0], [x0, a9, z0]],
        uv_color: [
            [a11, 0, 0],
            [a11, one.to_bits(), 0],
            [a11, one.to_bits(), one.to_bits()],
            [a11, 0, one.to_bits()],
        ],
        calls: [R628JE_4469D0_CALL_A, R628JE_4469D0_CALL_B],
    }
}

// ---- sub_4156D0 -----------------------------------------------------------

pub fn r628je_4156d0_model(
    g87ee74: u32,
    probe_index: u32,
    a2: u32,
    e80_nonzero: bool,
    d060: u32,
) -> (u32, Vec<(u32, u32)>, Option<u32>) {
    let r = g87ee74 + R628JE_4156D0_STATE_ADD;
    if r >= R628JE_4156D0_STATE_LIMIT {
        return (r, Vec::new(), None);
    }
    let mut tr = Vec::new();
    if e80_nonzero {
        tr.push((0x0041_3DA0, 0));
    }
    let mode = a2.min(2) as usize;
    tr.push((0x0041_3550, R628JE_4156D0_CODES[0][mode]));
    tr.push((0x0041_D060, d060));
    tr.push((0x0041_3F90, 1));
    tr.push((0x0041_3330, 1));
    // Same dead-branch observation as sub_4154E0: g + 4 < 14 => g + 3 < 14.
    tr.push((0x0041_3EF0, 0));
    tr.push((0x0041_3550, R628JE_4156D0_CODES[1][mode]));
    tr.push((0x0041_3330, 0));
    (r, tr, Some(4 * probe_index))
}

// ---- sub_4606F0 -----------------------------------------------------------

pub fn r628je_4606f0_model(
    a1_low: u32,
    g72b5b8: u32,
    g729284: u32,
    probes: [bool; 4],
) -> (u32, Vec<(u32, u32)>) {
    if a1_low & 0xFFFF != R628JE_4606F0_WORD || g72b5b8 == 0 || g729284 != 0 {
        return (0, Vec::new());
    }
    if probes[0] {
        return (2, vec![(0x0044_F8C0, R628JE_4606F0_RESULTS[0])]);
    }
    if probes[1] {
        return (2, vec![(0x0044_F8C0, R628JE_4606F0_RESULTS[1])]);
    }
    if probes[2] {
        return (2, vec![(0x0053_AE60, R628JE_4606F0_RESULTS[2])]);
    }
    if probes[3] {
        return (2, vec![(0x0053_AE60, R628JE_4606F0_RESULTS[3])]);
    }
    (0, Vec::new())
}

// ---- sub_52F560 -----------------------------------------------------------

#[derive(Debug, PartialEq)]
pub struct Out52f560 {
    pub path: String,
    pub flag_898b2c: u32,
    pub handle_89a340: u32,
    pub handle2_89a33c: Option<u32>,
    pub new_5b2bb0: i32,
    pub rect: (f32, f32, f32, f32),
    pub restored_5c3998: u32,
    pub trace: Vec<u32>,
}

pub fn r628je_52f560_model(
    saved_5c3998: u32,
    width: i32,
    height: i32,
    prefix: &str,
    load_ret_548540: u32,
    ret_5522a0: u32,
    mem_5b2bb0: i32,
) -> Out52f560 {
    let mut trace = vec![0x0052_F4F0];
    let wide = width >= R628JE_52F560_WIDTH_CUTOFF as i32;
    trace.push(0x004F_C9D0);
    trace.push(0x0054_5E80);
    let path = format!("{}{}", prefix, if wide { "640.ffn" } else { "320.ffn" });
    let flag = if wide { 0 } else { 1 };
    trace.push(0x0054_8540);
    let mut handle2 = None;
    if load_ret_548540 != 0 {
        trace.push(0x0055_22A0);
        handle2 = Some(ret_5522a0);
    }
    trace.push(0x0055_2550);
    trace.push(0x0055_2AA0);
    Out52f560 {
        path,
        flag_898b2c: flag,
        handle_89a340: load_ret_548540,
        handle2_89a33c: handle2,
        new_5b2bb0: mem_5b2bb0 - R628JE_52F560_MEM_STEP as i32,
        rect: (0.0, 0.0, width as f32, height as f32),
        restored_5c3998: saved_5c3998,
        trace,
    }
}

// ---- sub_49C330 -----------------------------------------------------------

/// Trace step `(callee_va, arg)`. For `497DF0` arg = `slot | (pass << 8)`.
pub fn r628je_49c330_model(
    g7c4cec: u32,
    g7c4ce4: u32,
    g7c4d24: u32,
    g7c4bec: u32,
    first: Option<(u32, u32)>,
    second: Option<(u32, u32)>,
) -> Vec<(u32, u32)> {
    let mut tr = vec![
        (0x0052_C680, g7c4cec),
        (0x0049_A680, g7c4ce4),
        (0x004A_4C50, g7c4d24),
    ];
    let mut scan = |pass: u32, hit: Option<(u32, u32)>, tr: &mut Vec<(u32, u32)>| {
        if let Some((status, mask)) = hit {
            if status != R628JE_49C330_SKIP_STATUS {
                tr.push((0x0049_C010, 0));
                if mask & 1 != 0 {
                    tr.push((0x0049_7DF0, pass << 8));
                }
                if mask & 4 != 0 {
                    tr.push((0x0049_7DF0, (pass << 8) | 2));
                }
                if mask & 2 != 0 {
                    tr.push((0x0049_7DF0, (pass << 8) | 1));
                }
            }
        }
    };
    scan(0, first, &mut tr);
    if g7c4bec == R628JE_49C330_REPLAY_MODE {
        tr.push((0x004A_4C50, 1));
        scan(1, second, &mut tr);
    }
    tr
}

// ---- sub_519D50 -----------------------------------------------------------

pub fn r628je_519d50_model(a: &mut [i32; 8], width: i32, g8539f8: i32) -> i32 {
    let v4 = (3 * width) / 4; // trunc toward zero, as the asm sbb/sar sequence
    let v6 = width / 2;
    if width == 0 {
        return v6;
    }
    let v5 = width + a[2];
    let half = g8539f8 / 2;
    let mut result = half;
    if half <= v5 {
        result = v5;
        if v5 <= g8539f8 && v4 + a[3] >= 0 {
            a[0] -= width / 2;
            a[4] -= width / 2;
            a[1] -= v4 / 2;
            a[5] -= v6 / 2;
            a[2] += width;
            a[6] += width;
            a[3] += v4;
            a[7] += v6;
            return v6;
        }
    }
    result
}

// ---- sub_5108F0 -----------------------------------------------------------

pub fn r628je_5108f0_model(entries: &[(u32, u32, &str)], key: &str) -> (u32, u32) {
    for &(lo, hi, name) in entries {
        if name.eq_ignore_ascii_case(key) {
            return (lo.swap_bytes(), hi.swap_bytes());
        }
    }
    (0, 0)
}

// ---- sub_5193E0 -----------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Slot5193 {
    pub f0: u32,
    pub key_a2: u32,
    pub key_a3: u32,
    pub f3: u32,
}

pub fn r628je_5193e0_model(
    entries: &mut [Slot5193],
    count: &mut u32,
    present: bool,
    a2: u32,
    a3: u32,
) -> bool {
    if !present || *count == 0 {
        return false;
    }
    let n = *count as usize;
    if let Some(i) = (0..n).find(|&i| entries[i].key_a2 == a2 && entries[i].key_a3 == a3) {
        for j in i..n - 1 {
            entries[j] = entries[j + 1];
        }
    }
    entries[n].f0 = R628JE_5193E0_SENTINEL;
    *count = (n - 1) as u32;
    true
}

// ---- sub_520F20 -----------------------------------------------------------

#[derive(Debug, PartialEq)]
pub struct Out520f20 {
    pub ret: bool,
    pub trace: Vec<u32>,
    pub flag_written: Option<u32>,
}

pub fn r628je_520f20_model(g7c4be4: u32, g7c4bec: u32, w82650e: u16, hits: [bool; 7]) -> Out520f20 {
    let short = g7c4be4 == 0 && g7c4bec > 1 && w82650e != 0;
    if short {
        return Out520f20 {
            ret: true,
            trace: Vec::new(),
            flag_written: Some(1),
        };
    }
    let mut trace = vec![
        0x0042_05E0,
        R628JE_520F20_TICKER,
        0x0041_FDD0,
        R628JE_520F20_TICKER,
    ];
    if hits[0] {
        return Out520f20 {
            ret: true,
            trace,
            flag_written: None,
        };
    }
    for (k, &stage) in R628JE_520F20_STAGES.iter().enumerate() {
        trace.push(stage);
        trace.push(R628JE_520F20_TICKER);
        if hits[k + 1] {
            return Out520f20 {
                ret: true,
                trace,
                flag_written: None,
            };
        }
    }
    if g7c4bec > 1 {
        trace.push(R628JE_520F20_REPLAY);
    }
    trace.push(R628JE_520F20_TAIL);
    trace.push(R628JE_520F20_TICKER);
    Out520f20 {
        ret: hits[6],
        trace,
        flag_written: None,
    }
}

// ---- sub_4FE020 -----------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Obj4fe {
    pub flags_504: u8,
    pub status_684: u32,
    pub locked_1107: u8,
    pub accel_376: u32,
    pub limit_1248: i32,
    pub cur_1404: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ret4fe {
    Obj,
    Limit(i32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Out4fe {
    pub ret: Ret4fe,
    pub new_cur: f32,
    pub v3: Option<i32>,
}

pub fn r628je_4fe020_model(
    obj: &mut Obj4fe,
    a2: f32,
    g7c4cd4: u32,
    g853b64: u32,
    g853b5c: u32,
    boost: f32,
) -> Out4fe {
    let gate = (g7c4cd4 == 0 || g7c4cd4 == 2)
        && (a2.to_bits() & 0x7FFF_FFFF) != 0
        && (obj.flags_504 & 0x20) == 0
        && g853b64 < g853b5c
        && ((obj.flags_504 & 1) == 0 || obj.status_684 != 3)
        && ((obj.flags_504 & 1) == 0 || obj.status_684 != 4)
        && obj.locked_1107 != 1;
    if !gate {
        return Out4fe {
            ret: Ret4fe::Obj,
            new_cur: obj.cur_1404,
            v3: None,
        };
    }
    let v3 = (i64::from(R628JE_4FE020_FACTOR_NUM) * i64::from(obj.accel_376)
        / i64::from(R628JE_4FE020_FACTOR_DEN)) as i32;
    if obj.limit_1248 > v3 {
        let v4 = (f64::from(obj.limit_1248) / f64::from(v3)) as f32;
        obj.cur_1404 = a2 * v4 * boost + obj.cur_1404;
        Out4fe {
            ret: Ret4fe::Obj,
            new_cur: obj.cur_1404,
            v3: Some(v3),
        }
    } else {
        Out4fe {
            ret: Ret4fe::Limit(obj.limit_1248),
            new_cur: obj.cur_1404,
            v3: Some(v3),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meta(name: &str) -> &'static FnMeta {
        R628JE_FUNCS.iter().find(|f| f.name == name).unwrap()
    }

    fn obs(label: &str) -> &'static U32Obs {
        R628JE_U32_OBS.iter().find(|o| o.label == label).unwrap()
    }

    #[test]
    fn r628je_meta_table_pins() {
        assert_eq!(R628JE_FUNCS.len(), 12);
        assert_eq!(R628JE_DUMPS.len(), 7);
        assert_eq!(
            R628JE_FUNCS.iter().map(|f| f.size as u32).sum::<u32>(),
            R628JE_TOTAL_BYTES
        );
        assert_eq!(R628JE_TOTAL_BYTES, 3224);
        for w in R628JE_FUNCS.windows(2) {
            assert!(w[0].size <= w[1].size);
        }
        for f in R628JE_FUNCS {
            assert_eq!(f.sha256.len(), 64, "{}", f.name);
            assert!(f.sha256.bytes().all(|b| b.is_ascii_hexdigit()));
            assert_ne!(f.fnv64, 0);
            assert!((265..=272).contains(&f.size), "{}", f.name);
        }
        assert_eq!(meta("sub_518FF0").ea, 0x0051_8FF0);
        assert_eq!(meta("sub_4154E0").ea, 0x0041_54E0);
        assert_eq!(meta("sub_4469D0").ea, 0x0044_69D0);
        assert_eq!(meta("sub_4156D0").ea, 0x0041_56D0);
        assert_eq!(meta("sub_4606F0").ea, 0x0046_06F0);
        assert_eq!(meta("sub_52F560").ea, 0x0052_F560);
        assert_eq!(meta("sub_49C330").ea, 0x0049_C330);
        assert_eq!(meta("sub_519D50").ea, 0x0051_9D50);
        assert_eq!(meta("sub_5108F0").ea, 0x0051_08F0);
        assert_eq!(meta("sub_5193E0").ea, 0x0051_93E0);
        assert_eq!(meta("sub_520F20").ea, 0x0052_0F20);
        assert_eq!(meta("sub_4FE020").ea, 0x004F_E020);
    }

    #[test]
    fn r628je_dump_observations() {
        assert_eq!(R628JE_U32_OBS.len(), 23);
        assert_eq!(R628JE_U16_OBS.len(), 1);
        assert_eq!(R628JE_U16_OBS[0].vals, [0; 7]);
        assert_eq!(obs("4154E0.87EE74").vals, [0; 7]);
        assert_eq!(obs("4156D0.87EE74").vals, [0; 7]);
        assert_eq!(
            obs("4156D0.5CCE00").vals,
            [65535, 65535, 65535, 65535, 65535, 0, 65535]
        );
        assert_eq!(obs("4606F0.72B5B8").vals, [0; 7]);
        assert_eq!(obs("4606F0.729284").vals, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(obs("4606F0.681720").vals, [0; 7]);
        assert_eq!(obs("52F560.5C3998").vals, [0; 7]);
        assert_eq!(
            obs("52F560.853A98").vals,
            [3840, 3840, 3840, 3840, 3840, 640, 3840]
        );
        assert_eq!(
            obs("52F560.853A9C").vals,
            [2160, 2160, 2160, 2160, 2160, 480, 2160]
        );
        assert_eq!(obs("52F560.898B2C").vals, [0; 7]);
        assert_eq!(
            obs("52F560.5B2BB0").vals,
            [1835008, 1835008, 1835008, 1835008, 1835008, 2097152, 1835008]
        );
        assert_eq!(
            R628JE_52F560_89A340_NONZERO,
            [true, true, true, true, true, false, true]
        );
        assert_eq!(
            R628JE_52F560_89A33C_NONZERO,
            [true, true, true, true, true, false, true]
        );
        assert_eq!(obs("49C330.7C4CEC").vals, [2; 7]);
        assert_eq!(obs("49C330.7C4CE4").vals, [0; 7]);
        assert_eq!(obs("49C330.7C4D24").vals, [0; 7]);
        assert_eq!(obs("49C330.7C4BEC").vals, [0; 7]);
        assert_eq!(
            obs("519D50.8539F8").vals,
            [3840, 3840, 3840, 3840, 3840, 640, 3840]
        );
        assert_eq!(obs("520F20.7C4BE4").vals, [0; 7]);
        assert_eq!(obs("520F20.7C4BEC").vals, [0; 7]);
        assert_eq!(obs("520F20.82581C").vals, [0; 7]);
        assert_eq!(obs("4FE020.7C4CD4").vals, [0; 7]);
        assert_eq!(obs("4FE020.853B64").vals, [512, 512, 512, 512, 512, 0, 512]);
        assert_eq!(obs("4FE020.853B5C").vals, [559, 466, 468, 669, 674, 0, 470]);
        assert_eq!(obs("4FE020.59BBD8").vals, [0x3D00_0000; 7]);
        assert_eq!(f32::from_bits(R628JE_4FE020_BOOST), 0.03125);
    }

    // ---- sub_518FF0 -------------------------------------------------------

    #[test]
    fn r628je_518ff0_app_path_command() {
        assert_eq!(R628JE_518FF0_REG_PATH.len(), 61);
        assert_eq!(R628JE_518FF0_LEAVE.len(), 7);
        assert_eq!(R628JE_518FF0_CREATE.len(), 8);
        assert_eq!(R628JE_518FF0_JOIN.len(), 7);
        assert_eq!(R628JE_518FF0_CB_DATA, 0x104);
        assert_eq!(R628JE_518FF0_ACCESS, 0xF003F);
        assert_eq!(R628JE_518FF0_HKLM, 0x8000_0002);
        // RegOpenKeyExA fails: return its error, no query, no WinExec.
        let o = r628je_518ff0_model(5, 0, "BASE", None, 99);
        assert_eq!(o.ret, 5);
        assert!(o.command.is_none() && o.exec_mode.is_none());
        // RegQueryValueExA fails: return its error, no WinExec.
        let o = r628je_518ff0_model(0, 87, "BASE", None, 99);
        assert_eq!(o.ret, 87);
        assert!(o.command.is_none() && o.exec_mode.is_none());
        // a1 == null: append " /leave" then " /create" and run WinExec(cmd, 4).
        let o = r628je_518ff0_model(0, 0, "C:\\Game\\roger.exe", None, 1234);
        assert_eq!(o.ret, 1234);
        assert_eq!(
            o.command.as_deref(),
            Some("C:\\Game\\roger.exe /leave /create")
        );
        assert_eq!(o.exec_mode, Some(4));
        // a1 != null: append " /leave /join " + a1.
        let o = r628je_518ff0_model(0, 0, "BASE", Some("1.2.3.4"), 0);
        assert_eq!(o.command.as_deref(), Some("BASE /leave /join 1.2.3.4"));
        assert_eq!(o.exec_mode, Some(4));
        assert_eq!(R628JE_518FF0_REG_PATH_VA, 0x0059_EA28);
        assert_eq!(R628JE_518FF0_JOIN_VA, 0x0059_EA77);
    }

    // ---- sub_4154E0 -------------------------------------------------------

    #[test]
    fn r628je_4154e0_script_launch_gate() {
        assert_eq!(R628JE_4154E0_RAND_MOD, 100);
        assert_eq!(R628JE_4154E0_RAND_CUT, 50);
        assert_eq!(R628JE_4154E0_STATE_LIMIT, 14);
        assert_eq!(obs("4154E0.87EE74").vals, [0; 7]);
        const A: (u32, u32) = (0x0041_3550, 59);
        const A1: (u32, u32) = (0x0041_3550, 58);
        const AN: (u32, u32) = (0x0041_3550, 69);
        const C1: (u32, u32) = (0x0041_3330, 1);
        const C0: (u32, u32) = (0x0041_3330, 0);
        const F20: (u32, u32) = (0x0041_3F20, 0);
        struct Case {
            a1: bool,
            rem: u32,
            f2e0: u32,
            g: u32,
            e80: bool,
            ret: Option<u32>,
            trace: &'static [(u32, u32)],
        }
        let cases = [
            Case {
                a1: true,
                rem: 0,
                f2e0: 0,
                g: 0,
                e80: false,
                ret: None,
                trace: &[A, C1, F20, A1, C0],
            },
            Case {
                a1: true,
                rem: 0,
                f2e0: 0,
                g: 0,
                e80: true,
                ret: None,
                trace: &[(0x0041_3DA0, 0), A, C1, F20, A1, C0],
            },
            Case {
                a1: false,
                rem: 50,
                f2e0: 7,
                g: 0,
                e80: false,
                ret: None,
                trace: &[A, C1, F20, AN, C0],
            },
            Case {
                a1: false,
                rem: 51,
                f2e0: 7,
                g: 0,
                e80: false,
                ret: Some(7),
                trace: &[],
            },
            Case {
                a1: false,
                rem: 51,
                f2e0: 0,
                g: 0,
                e80: false,
                ret: None,
                trace: &[A, C1, F20, AN, C0],
            },
            Case {
                a1: true,
                rem: 99,
                f2e0: 7,
                g: 10,
                e80: false,
                ret: None,
                trace: &[A, C1, F20, A1, C0],
            },
            Case {
                a1: true,
                rem: 0,
                f2e0: 0,
                g: 11,
                e80: false,
                ret: Some(14),
                trace: &[],
            },
            Case {
                a1: false,
                rem: 99,
                f2e0: 7,
                g: 0,
                e80: true,
                ret: Some(7),
                trace: &[],
            },
            Case {
                a1: false,
                rem: 0,
                f2e0: 7,
                g: 9,
                e80: false,
                ret: None,
                trace: &[A, C1, F20, AN, C0],
            },
        ];
        for (i, c) in cases.iter().enumerate() {
            let (ret, tr) = r628je_4154e0_model(c.a1, c.rem, c.f2e0, c.g, c.e80);
            assert_eq!(ret, c.ret, "case {i}");
            assert_eq!(tr, c.trace, "case {i}");
        }
    }

    // ---- sub_4469D0 -------------------------------------------------------

    #[test]
    fn r628je_4469d0_quad_uv_table() {
        assert_eq!(f32::from_bits(R628JE_4469D0_ONE), 1.0);
        assert_eq!(f32::from_bits(R628JE_4469D0_EXTENT_3_5), 3.5);
        let o = r628je_4469d0_model(3.5, 3.5, 3.5, 3.5, 10.0, 2.0, 20.0, 0x7FFF_FFFF);
        assert_eq!(
            o.quad,
            [
                [6.5, 2.0, 23.5],
                [13.5, 2.0, 23.5],
                [13.5, 2.0, 16.5],
                [6.5, 2.0, 16.5]
            ]
        );
        assert_eq!(o.uv_color[0], [0x7FFF_FFFF, 0, 0]);
        assert_eq!(o.uv_color[1], [0x7FFF_FFFF, 0x3F80_0000, 0]);
        assert_eq!(o.uv_color[2], [0x7FFF_FFFF, 0x3F80_0000, 0x3F80_0000]);
        assert_eq!(o.uv_color[3], [0x7FFF_FFFF, 0, 0x3F80_0000]);
        assert_eq!(o.calls, [0x0045_4100, 0x0045_4E60]);
        // asymmetric extents: x = center - a1 .. center + a2, z = center - a4 .. center + a3
        let o = r628je_4469d0_model(1.0, 2.0, 3.0, 4.0, 10.0, 5.0, 20.0, 7);
        assert_eq!(o.quad[0], [9.0, 5.0, 23.0]);
        assert_eq!(o.quad[1], [12.0, 5.0, 23.0]);
        assert_eq!(o.quad[2], [12.0, 5.0, 16.0]);
        assert_eq!(o.quad[3], [9.0, 5.0, 16.0]);
        assert!(o.uv_color.iter().all(|r| r[0] == 7));
    }

    // ---- sub_4156D0 -------------------------------------------------------

    #[test]
    fn r628je_4156d0_mode_commands() {
        assert_eq!(R628JE_4156D0_INDEX_FIELD, 1736);
        assert_eq!(R628JE_4156D0_CODES, [[56, 55, 57], [52, 51, 53]]);
        assert_eq!(
            obs("4156D0.5CCE00").vals,
            [65535, 65535, 65535, 65535, 65535, 0, 65535]
        );
        let d060 = 0x1234_5678;
        let (r, tr, wr) = r628je_4156d0_model(0, 7, 0, false, d060);
        assert_eq!(r, 4);
        assert_eq!(wr, Some(28)); // word_5CCE00 + 4 * 7
        assert_eq!(
            tr,
            vec![
                (0x0041_3550, 56),
                (0x0041_D060, d060),
                (0x0041_3F90, 1),
                (0x0041_3330, 1),
                (0x0041_3EF0, 0),
                (0x0041_3550, 52),
                (0x0041_3330, 0),
            ]
        );
        for (a2, c1, c2) in [(0u32, 56u32, 52u32), (1, 55, 51), (2, 57, 53), (9, 57, 53)] {
            let (_, tr, _) = r628je_4156d0_model(0, 0, a2, false, 0);
            assert_eq!(tr[0], (0x0041_3550, c1), "a2={a2}");
            assert_eq!(tr[5], (0x0041_3550, c2), "a2={a2}");
        }
        let (_, tr, _) = r628je_4156d0_model(0, 1, 1, true, 0);
        assert_eq!(tr[0], (0x0041_3DA0, 0));
        assert_eq!(tr[1], (0x0041_3550, 55));
        assert_eq!(tr[6], (0x0041_3550, 51));
        // gate g + 4 >= 14 returns before the array write and any call
        let (r, tr, wr) = r628je_4156d0_model(10, 7, 0, true, d060);
        assert_eq!((r, tr.len(), wr), (14, 0, None));
        let (r, _, wr) = r628je_4156d0_model(11, 7, 0, false, d060);
        assert_eq!((r, wr), (15, None));
    }

    // ---- sub_4606F0 -------------------------------------------------------

    #[test]
    fn r628je_4606f0_launch_probe_ladder() {
        assert_eq!(R628JE_4606F0_WORD, 13);
        assert_eq!(R628JE_4606F0_PROBE_IDS, [270, 374, 119, 223]);
        assert_eq!(R628JE_4606F0_RESULTS, [0x4800, 0x5000, 0x4800, 0x5000]);
        assert_eq!(
            obs("4606F0.681720").vals[0] + R628JE_4606F0_BASE_FIELD_ADD,
            0x267
        );
        assert_eq!(obs("4606F0.72B5B8").vals, [0; 7]);
        assert_eq!(obs("4606F0.729284").vals, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(obs("4606F0.681720").vals, [0; 7]);
        // all seven dumps: 72B5B8 == 0, so the gate returns 0 before any probe
        for d in 0..7 {
            let (ret, tr) = r628je_4606f0_model(13, 0, obs("4606F0.729284").vals[d], [true; 4]);
            assert_eq!((ret, tr.len()), (0, 0), "dump {d}");
        }
        let no = [false; 4];
        assert_eq!(r628je_4606f0_model(12, 1, 0, [true; 4]), (0, vec![]));
        assert_eq!(r628je_4606f0_model(13 | 0x10000, 1, 0, no), (0, vec![]));
        assert_eq!(r628je_4606f0_model(13, 1, 1, [true; 4]), (0, vec![]));
        assert_eq!(
            r628je_4606f0_model(13, 1, 0, [true, false, false, false]),
            (2, vec![(0x0044_F8C0, 0x4800)])
        );
        assert_eq!(
            r628je_4606f0_model(13, 1, 0, [false, true, false, false]),
            (2, vec![(0x0044_F8C0, 0x5000)])
        );
        assert_eq!(
            r628je_4606f0_model(13, 1, 0, [false, false, true, false]),
            (2, vec![(0x0053_AE60, 0x4800)])
        );
        assert_eq!(
            r628je_4606f0_model(13, 1, 0, [false, false, false, true]),
            (2, vec![(0x0053_AE60, 0x5000)])
        );
        assert_eq!(r628je_4606f0_model(13, 1, 0, no), (0, vec![]));
        assert_eq!(0x4800, 18432);
        assert_eq!(0x5000, 20480);
    }

    // ---- sub_52F560 -------------------------------------------------------

    #[test]
    fn r628je_52f560_display_init() {
        assert_eq!(R628JE_52F560_WIDTH_CUTOFF, 400);
        assert_eq!(R628JE_52F560_MEM_STEP, 0x20000);
        assert_eq!(R628JE_52F560_FMT_640, "%s640.ffn");
        assert_eq!(R628JE_52F560_FMT_320, "%s320.ffn");
        assert_eq!(R628JE_52F560_SUFFIX, ".ffn");
        let w = obs("52F560.853A98").vals;
        let h = obs("52F560.853A9C").vals;
        let mem = obs("52F560.5B2BB0").vals;
        for d in 0..7 {
            let load = if R628JE_52F560_89A340_NONZERO[d] {
                1
            } else {
                0
            };
            let o = r628je_52f560_model(
                0,
                w[d] as i32,
                h[d] as i32,
                "P:",
                load,
                0x200,
                mem[d] as i32,
            );
            assert_eq!(o.flag_898b2c, 0, "dump {d}");
            assert_eq!(o.path, "P:640.ffn", "dump {d}");
            assert_eq!(o.handle_89a340, load, "dump {d}");
            assert_eq!(o.new_5b2bb0, mem[d] as i32 - 0x20000, "dump {d}");
            assert_eq!(o.rect, (0.0, 0.0, w[d] as f32, h[d] as f32), "dump {d}");
            assert_eq!(o.restored_5c3998, 0, "dump {d}");
            if R628JE_52F560_89A33C_NONZERO[d] {
                assert_eq!(o.handle2_89a33c, Some(0x200), "dump {d}");
                assert!(o.trace.contains(&0x0055_22A0), "dump {d}");
            } else {
                assert_eq!(o.handle2_89a33c, None, "dump {d}");
                assert!(!o.trace.contains(&0x0055_22A0), "dump {d}");
            }
            let mut expected = vec![0x0052_F4F0, 0x004F_C9D0, 0x0054_5E80, 0x0054_8540];
            if R628JE_52F560_89A340_NONZERO[d] {
                expected.push(0x0055_22A0);
            }
            expected.push(0x0055_2550);
            expected.push(0x0055_2AA0);
            assert_eq!(o.trace, expected, "dump {d}");
        }
        let ok = r628je_52f560_model(0x55, 3840, 2160, "P:", 0, 0, 1835008);
        assert_eq!(ok.restored_5c3998, 0x55);
        assert_eq!(
            ok.trace,
            vec![
                0x0052_F4F0,
                0x004F_C9D0,
                0x0054_5E80,
                0x0054_8540,
                0x0055_2550,
                0x0055_2AA0
            ]
        );
        for (width, wide, flag) in [
            (0, false, 1),
            (399, false, 1),
            (400, true, 0),
            (3840, true, 0),
        ] {
            let o = r628je_52f560_model(0, width, 100, "P:", 0, 0, 0);
            assert_eq!(o.flag_898b2c, flag, "width {width}");
            assert_eq!(
                o.path,
                format!("P:{}.ffn", if wide { "640" } else { "320" })
            );
        }
    }

    // ---- sub_49C330 -------------------------------------------------------

    #[test]
    fn r628je_49c330_reset_scan() {
        assert_eq!(R628JE_49C330_STATUS_OFFSET, 684);
        assert_eq!(obs("49C330.7C4CEC").vals, [2; 7]);
        assert_eq!(obs("49C330.7C4CE4").vals, [0; 7]);
        assert_eq!(obs("49C330.7C4D24").vals, [0; 7]);
        assert_eq!(obs("49C330.7C4BEC").vals, [0; 7]);
        let gcec = obs("49C330.7C4CEC").vals[0];
        // dump shape: gbec == 0, so only the first pass is scanned
        assert_eq!(
            r628je_49c330_model(gcec, 0, 0, 0, None, None),
            vec![(0x0052_C680, 2), (0x0049_A680, 0), (0x004A_4C50, 0)]
        );
        assert_eq!(
            r628je_49c330_model(gcec, 0, 0, 0, Some((5, 7)), None),
            vec![
                (0x0052_C680, 2),
                (0x0049_A680, 0),
                (0x004A_4C50, 0),
                (0x0049_C010, 0),
                (0x0049_7DF0, 0),
                (0x0049_7DF0, 2),
                (0x0049_7DF0, 1),
            ]
        );
        assert_eq!(
            r628je_49c330_model(gcec, 0, 0, 0, Some((7, 1)), None),
            vec![
                (0x0052_C680, 2),
                (0x0049_A680, 0),
                (0x004A_4C50, 0),
                (0x0049_C010, 0),
                (0x0049_7DF0, 0),
            ]
        );
        assert_eq!(
            r628je_49c330_model(gcec, 0, 0, 1, Some((5, 0)), Some((6, 6))),
            vec![
                (0x0052_C680, 2),
                (0x0049_A680, 0),
                (0x004A_4C50, 0),
                (0x0049_C010, 0),
                (0x004A_4C50, 1),
                (0x0049_C010, 0),
                (0x0049_7DF0, 0x102),
                (0x0049_7DF0, 0x101),
            ]
        );
        // status == 4 skips the mask handling on each pass
        assert_eq!(
            r628je_49c330_model(gcec, 0, 0, 1, Some((4, 7)), Some((4, 7))),
            vec![
                (0x0052_C680, 2),
                (0x0049_A680, 0),
                (0x004A_4C50, 0),
                (0x004A_4C50, 1),
            ]
        );
        // both passes when gbec == 1: gd24 and literal 1 are the second lookup
        assert_eq!(
            r628je_49c330_model(gcec, 0, 7, 1, Some((5, 0)), Some((6, 0))),
            vec![
                (0x0052_C680, 2),
                (0x0049_A680, 0),
                (0x004A_4C50, 7),
                (0x0049_C010, 0),
                (0x004A_4C50, 1),
                (0x0049_C010, 0),
            ]
        );
    }

    // ---- sub_519D50 -------------------------------------------------------

    #[test]
    fn r628je_519d50_rect_resize() {
        assert_eq!(
            obs("519D50.8539F8").vals,
            [3840, 3840, 3840, 3840, 3840, 640, 3840]
        );
        struct Case {
            a: [i32; 8],
            w: i32,
            g: i32,
            ret: i32,
            out: [i32; 8],
        }
        let cases = [
            Case {
                a: [0, 0, 1900, 100, 0, 0, 1900, 100],
                w: 64,
                g: 3840,
                ret: 32,
                out: [-32, -24, 1964, 148, -32, -16, 1964, 132],
            },
            Case {
                a: [0; 8],
                w: 64,
                g: 3840,
                ret: 1920,
                out: [0; 8],
            },
            Case {
                a: [0; 8],
                w: 0,
                g: 3840,
                ret: 0,
                out: [0; 8],
            },
            Case {
                a: [0, 0, 3800, 0, 0, 0, 0, 0],
                w: 64,
                g: 3840,
                ret: 3864,
                out: [0, 0, 3800, 0, 0, 0, 0, 0],
            },
            Case {
                a: [0, 0, 1900, -100, 0, 0, 0, 0],
                w: 64,
                g: 3840,
                ret: 1964,
                out: [0, 0, 1900, -100, 0, 0, 0, 0],
            },
            Case {
                a: [0, 0, 1800, 0, 0, 0, 0, 0],
                w: 64,
                g: 3840,
                ret: 1920,
                out: [0, 0, 1800, 0, 0, 0, 0, 0],
            },
            Case {
                a: [0; 8],
                w: 64,
                g: 640,
                ret: 320,
                out: [0; 8],
            },
            Case {
                a: [0, 0, 256, 0, 0, 0, 256, 0],
                w: 64,
                g: 640,
                ret: 32,
                out: [-32, -24, 320, 48, -32, -16, 320, 32],
            },
            Case {
                a: [0, 0, 1918, 100, 0, 0, 1918, 100],
                w: 5,
                g: 3840,
                ret: 2,
                out: [-2, -1, 1923, 103, -2, -1, 1923, 102],
            },
            Case {
                a: [0, 0, 1925, 100, 0, 0, 1925, 100],
                w: -5,
                g: 3840,
                ret: -2,
                out: [2, 1, 1920, 97, 2, 1, 1920, 98],
            },
        ];
        for (i, c) in cases.iter().enumerate() {
            let mut a = c.a;
            let ret = r628je_519d50_model(&mut a, c.w, c.g);
            assert_eq!(ret, c.ret, "case {i}");
            assert_eq!(a, c.out, "case {i}");
        }
    }

    // ---- sub_5108F0 -------------------------------------------------------

    #[test]
    fn r628je_5108f0_bswap_lookup() {
        let entries = [
            (0x1122_3344u32, 0xAABB_CCDDu32, "Alpha"),
            (0x0102_0304, 0x0506_0708, "Beta"),
            (0xFFFF_0000, 0x00FF_00FF, "gamma"),
        ];
        assert_eq!(
            r628je_5108f0_model(&entries, "alpha"),
            (0x4433_2211, 0xDDCC_BBAA)
        );
        assert_eq!(
            r628je_5108f0_model(&entries, "BETA"),
            (0x0403_0201, 0x0807_0605)
        );
        assert_eq!(
            r628je_5108f0_model(&entries, "Gamma"),
            (0x0000_FFFF, 0xFF00_FF00)
        );
        assert_eq!(r628je_5108f0_model(&entries, "delta"), (0, 0));
        assert_eq!(r628je_5108f0_model(&entries, "Alph"), (0, 0));
        assert_eq!(r628je_5108f0_model(&[], "alpha"), (0, 0));
        assert_eq!(0x1122_3344u32.swap_bytes(), 0x4433_2211);
        // the bswap formula in the pinned body masks all four bytes
        let v = 0x0102_0304u32;
        let rebuilt = ((v & 0xFF00_0000) >> 24)
            | ((v & 0x00FF_0000) >> 8)
            | ((v & 0x0000_FF00) << 8)
            | ((v & 0x0000_00FF) << 24);
        assert_eq!(rebuilt, v.swap_bytes());
    }

    // ---- sub_5193E0 -------------------------------------------------------

    #[test]
    fn r628je_5193e0_slot_remove() {
        assert_eq!(R628JE_5193E0_STRIDE, 16);
        assert_eq!(R628JE_5193E0_SENTINEL, 0x7FFE);
        let a = Slot5193 {
            f0: 10,
            key_a2: 1,
            key_a3: 2,
            f3: 13,
        };
        let b = Slot5193 {
            f0: 20,
            key_a2: 3,
            key_a3: 4,
            f3: 23,
        };
        let c = Slot5193 {
            f0: 30,
            key_a2: 5,
            key_a3: 6,
            f3: 33,
        };
        let d = Slot5193 {
            f0: 40,
            key_a2: 7,
            key_a3: 8,
            f3: 43,
        };
        // absent table / zero count: untouched
        let mut e = [a, b, c, d];
        let mut n = 3;
        assert!(!r628je_5193e0_model(&mut e, &mut n, false, 3, 4));
        assert_eq!((n, e), (3, [a, b, c, d]));
        let mut e = [a, b, c, d];
        let mut n = 0;
        assert!(!r628je_5193e0_model(&mut e, &mut n, true, 3, 4));
        assert_eq!((n, e), (0, [a, b, c, d]));
        // match at 1: shift entries 2 -> 1, clear slot[old_count].f0, count--
        let mut e = [a, b, c, d];
        let mut n = 3;
        assert!(r628je_5193e0_model(&mut e, &mut n, true, 3, 4));
        assert_eq!(n, 2);
        assert_eq!(e[0], a);
        assert_eq!(e[1], c);
        assert_eq!(e[2], c); // the shift loop copies only up to count-2
        assert_eq!(e[3].f0, 32766);
        assert_eq!(e[3].key_a2, 7);
        // no match: count still drops and slot[old_count].f0 becomes 32766
        let mut e = [a, b, c, d];
        let mut n = 3;
        assert!(r628je_5193e0_model(&mut e, &mut n, true, 99, 99));
        assert_eq!(n, 2);
        assert_eq!(e[0], a);
        assert_eq!(e[1], b);
        assert_eq!(e[2], c);
        assert_eq!(e[3].f0, 32766);
        // both key fields must match
        let mut e = [a, b, c, d];
        let mut n = 3;
        assert!(r628je_5193e0_model(&mut e, &mut n, true, 3, 5));
        assert_eq!(n, 2);
        assert_eq!(e[1], b);
        // count 1, match at 0
        let mut e = [a, b, c, d];
        let mut n = 1;
        assert!(r628je_5193e0_model(&mut e, &mut n, true, 1, 2));
        assert_eq!(n, 0);
        assert_eq!(e[0], a);
        assert_eq!(e[1].f0, 32766);
        assert_eq!(e[1].key_a2, 3);
    }

    // ---- sub_520F20 -------------------------------------------------------

    #[test]
    fn r628je_520f20_frame_chain() {
        assert_eq!(R628JE_520F20_TICK_ARG, 100);
        assert_eq!(R628JE_520F20_STAGES.len(), 5);
        assert_eq!(obs("520F20.7C4BE4").vals, [0; 7]);
        assert_eq!(obs("520F20.7C4BEC").vals, [0; 7]);
        assert_eq!(obs("520F20.82581C").vals, [0; 7]);
        assert_eq!(R628JE_U16_OBS[0].vals, [0; 7]);
        let none = [false; 7];
        // dumps: be4=0, bec=0, word=0 -> long path, all hits false
        let full = vec![
            0x0042_05E0,
            0x004F_7340,
            0x0041_FDD0,
            0x004F_7340,
            0x0042_B920,
            0x004F_7340,
            0x0051_B890,
            0x004F_7340,
            0x0051_15F0,
            0x004F_7340,
            0x0055_FE60,
            0x004F_7340,
            0x0045_9E60,
            0x004F_7340,
            0x0052_1030,
            0x004F_7340,
        ];
        let o = r628je_520f20_model(0, 0, 0, none);
        assert_eq!(o.ret, false);
        assert_eq!(o.trace, full);
        assert_eq!(o.flag_written, None);
        // short path iff be4 == 0 && bec > 1 && word != 0 (sets 82581C = 1)
        for (be4, bec, word) in [(0u32, 2u32, 1u16), (0, 3, 1)] {
            let o = r628je_520f20_model(be4, bec, word, none);
            assert_eq!(o.ret, true, "({be4},{bec},{word})");
            assert!(o.trace.is_empty());
            assert_eq!(o.flag_written, Some(1));
        }
        for (be4, bec, word) in [(5u32, 0u32, 0u16), (1, 0, 0), (0, 1, 1), (0, 2, 0)] {
            let o = r628je_520f20_model(be4, bec, word, none);
            assert_eq!(o.flag_written, None, "({be4},{bec},{word})");
            assert!(!o.trace.is_empty(), "({be4},{bec},{word})");
        }
        // long path can still include the replay call if bec > 1
        let mut hits = [false; 7];
        hits[6] = true;
        let o = r628je_520f20_model(1, 2, 0, hits);
        assert_eq!(o.ret, true);
        assert_eq!(o.trace.last(), Some(&0x004F_7340));
        assert_eq!(o.trace[o.trace.len() - 3], 0x0051_D4F0);
        assert_eq!(o.trace.len(), 17);
        // early exit after the 41FDD0 check
        hits = [true, false, false, false, false, false, false];
        let o = r628je_520f20_model(0, 0, 0, hits);
        assert_eq!(o.ret, true);
        assert_eq!(
            o.trace,
            vec![0x0042_05E0, 0x004F_7340, 0x0041_FDD0, 0x004F_7340]
        );
        // early exit after the 51B890 stage (hit index 2)
        hits = [false, false, true, false, false, false, false];
        let o = r628je_520f20_model(0, 0, 0, hits);
        assert_eq!(o.ret, true);
        assert_eq!(o.trace.len(), 8);
        assert_eq!(o.trace[6], 0x0051_B890);
        // final check false -> ret false
        let o = r628je_520f20_model(0, 0, 0, none);
        assert_eq!(o.ret, false);
    }

    // ---- sub_4FE020 -------------------------------------------------------

    #[test]
    fn r628je_4fe020_limit_scaling() {
        assert_eq!(R628JE_4FE020_FACTOR_NUM, 95);
        assert_eq!(R628JE_4FE020_FACTOR_DEN, 100);
        assert_eq!(f32::from_bits(R628JE_4FE020_BOOST), 0.03125);
        assert_eq!(
            (R628JE_4FE020_FLAGS_OFF, R628JE_4FE020_STATUS_OFF),
            (504, 684)
        );
        assert_eq!(
            (R628JE_4FE020_LOCKED_OFF, R628JE_4FE020_ACCEL_PTR_OFF),
            (1107, 1140)
        );
        assert_eq!(
            (
                R628JE_4FE020_ACCEL_OFF,
                R628JE_4FE020_LIMIT_OFF,
                R628JE_4FE020_CUR_OFF
            ),
            (376, 1248, 1404)
        );
        let g = obs("4FE020.853B64").vals;
        let c = obs("4FE020.853B5C").vals;
        let mut open = [false; 7];
        for d in 0..7 {
            open[d] = g[d] < c[d];
        }
        assert_eq!(open, [true, false, false, true, true, false, false]);
        assert_eq!(obs("4FE020.7C4CD4").vals, [0; 7]);
        let boost = 0.03125f32;
        let base = || Obj4fe {
            flags_504: 0,
            status_684: 0,
            locked_1107: 0,
            accel_376: 200,
            limit_1248: 380,
            cur_1404: 1.0,
        };
        let m = |obj: &mut Obj4fe, a2: f32, cd4: u32, lo: u32, hi: u32| {
            r628je_4fe020_model(obj, a2, cd4, lo, hi, boost)
        };
        // gate open, limit 380 > v3 190: cur += a2 * (380/190) * 0.03125
        let mut o = base();
        let r = m(&mut o, 10.0, 0, 512, 559);
        assert_eq!(r.v3, Some(190));
        assert_eq!(r.ret, Ret4fe::Obj);
        assert_eq!((r.new_cur, o.cur_1404), (1.625, 1.625));
        // fabs(-10) != 0 also passes the sign-masked gate
        let mut o = base();
        let r = m(&mut o, -10.0, 0, 512, 559);
        assert_eq!(r.new_cur, 0.375);
        // limit equal to v3: no write, return value is the limit
        let mut o = base();
        o.limit_1248 = 190;
        let r = m(&mut o, 10.0, 0, 512, 559);
        assert_eq!((r.ret, r.v3), (Ret4fe::Limit(190), Some(190)));
        assert_eq!(o.cur_1404, 1.0);
        // v3 = 95 * 101 / 100 = 95 (truncated)
        let mut o = base();
        o.accel_376 = 101;
        o.limit_1248 = 90;
        let r = m(&mut o, 10.0, 0, 512, 559);
        assert_eq!(r.v3, Some(95));
        assert_eq!(r.ret, Ret4fe::Limit(90));
        // closed gates
        let mut o = base();
        assert_eq!(m(&mut o, 0.0, 0, 512, 559).v3, None);
        let mut o = base();
        assert_eq!(m(&mut o, -0.0, 0, 512, 559).v3, None);
        let mut o = base();
        o.flags_504 = 0x20;
        assert_eq!(m(&mut o, 10.0, 0, 512, 559).v3, None);
        let mut o = base();
        o.flags_504 = 1;
        o.status_684 = 3;
        assert_eq!(m(&mut o, 10.0, 0, 512, 559).v3, None);
        let mut o = base();
        o.flags_504 = 1;
        o.status_684 = 4;
        assert_eq!(m(&mut o, 10.0, 0, 512, 559).v3, None);
        let mut o = base();
        o.flags_504 = 1;
        o.status_684 = 5;
        assert!(m(&mut o, 10.0, 0, 512, 559).v3.is_some());
        let mut o = base();
        o.locked_1107 = 1;
        assert_eq!(m(&mut o, 10.0, 0, 512, 559).v3, None);
        let mut o = base();
        assert_eq!(m(&mut o, 10.0, 1, 512, 559).v3, None);
        assert!(m(&mut o, 10.0, 2, 512, 559).v3.is_some());
        let mut o = base();
        assert_eq!(m(&mut o, 10.0, 0, 559, 559).v3, None);
        assert_eq!(m(&mut o, 10.0, 0, 560, 559).v3, None);
        // dialog capture: 853B64 == 853B5C == 0 -> gate closed on the dump values
        let mut o = base();
        let r = r628je_4fe020_model(
            &mut o,
            10.0,
            obs("4FE020.7C4CD4").vals[5],
            g[5],
            c[5],
            boost,
        );
        assert_eq!(r.v3, None);
        assert_eq!(r.ret, Ret4fe::Obj);
    }
}
