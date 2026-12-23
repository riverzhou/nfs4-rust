//! Round 628 Batch JB -- dump-numeric alignment of 13 functions (256..287 B).
//!
//! Evidence is limited to the decompiled bodies, the capstone disassembly of the exact
//! pinned byte ranges, and the seven sparse, ranges-mapped dumps loaded through
//! `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea, size)`, never raw
//! VA indexing). Every one of the 13 code ranges is byte-identical in 7/7 dumps (total
//! 3594 bytes). The models below are driven by the dumped globals, strings and
//! immediates in the const tables; external callees are represented by scripted booleans
//! or closures so the branch order can be checked without the retail binary.
//!
//! This batch closes the last T1 target (`sub_514E50`, callers=0) together with the
//! 271..287 B T2 targets (callers=2).

#![allow(dead_code)]

pub const R628JB_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R628JB_TOTAL_BYTES: u32 = 3594;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R628JbFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R628JB_FUNCS: [R628JbFn; 13] = [
    R628JbFn {
        name: "sub_4F6EF0",
        ea: 0x004F_6EF0,
        size: 271,
        sha256: "95e980e6e6772c26e991653cfab91c045d3712aaf7df662b00649afb1e82c5c4",
        fnv64: 0x8B50_E9BD_03EC_409F,
        semantic: "orientation step: if byte[+4]!=0 && 853B64<=853B5C: scale angular (+0x58,+0x5C,+0x60) by 1/64 (a2=64) or 1/32 (a2=32) else 1/prev; 4F6DD0 adds |scaled| sum; on nonzero: apply rotation, if +0x8C>0.03125 or (--byte[+0x88])==0 -> 5076B0, byte[+0x88]=a2, +0x8C=0; always 4F3640",
        test: "r628jb_4f6ef0_orientation_rescale",
    },
    R628JbFn {
        name: "sub_56E8EC",
        ea: 0x0056_E8EC,
        size: 271,
        sha256: "5044914295d730d68943b7061b37e3012fe3afa52517a1c4692773ec132dc784",
        fnv64: 0x64F5_AA4B_1B27_4E90,
        semantic: "nibble LUT 2bpp unpack: a6 rows; a5>=1 width; each pair of nibble bytes -> 4 LUT[((nibble<<8)|dst_byte)] bytes into dst dword; odd width tail -> 2 bytes; row advance a7+(a5&1), a8+2*(a5&1)",
        test: "r628jb_56e8ec_nibble_lut",
    },
    R628JbFn {
        name: "sub_4F51A0",
        ea: 0x004F_51A0,
        size: 273,
        sha256: "7ef7461afb9e39a6687286e66450e41e5341b29c69c41c5dd22daf9f5f1fbad0",
        fnv64: 0xF312_977C_AED1_EE7A,
        semantic: "copy 0x50 B from a1+0xF8 (20 dwords); 45DC20 + 54BB90 build 5 query points; if [v8+16]!=0 && [v8+19]==0: for i<5 out[i]=dot(point_i - *(f32x3*)v8[5], &v8[9..11]); else zero 5 dwords at a2",
        test: "r628jb_4f51a0_query_dots",
    },
    R628JbFn {
        name: "sub_4F6DD0",
        ea: 0x004F_6DD0,
        size: 275,
        sha256: "b453805dcbc62f169b3d7bb5e5732c2d27d3b0883bb0fb26d54b4b5ebaf36054",
        fnv64: 0x1CB3_CD50_1DA2_F539,
        semantic: "|a2|+|a3|+|a4| < 3e-5 -> 0; else *a5 += sum; always rot_y(a3); if |a2|>eps rot_x+compose; if |a4|>eps rot_z+compose; write 36 B matrix to a1, return 1",
        test: "r628jb_4f6dd0_rotation_accumulator",
    },
    R628JbFn {
        name: "sub_564E04",
        ea: 0x0056_4E04,
        size: 275,
        sha256: "03a99b090e8c98aa31b090841e1ddeba527fe5d007bffeecfe53e8b1f213a1c4",
        fnv64: 0xBFC7_A52E_F07C_2BC6,
        semantic: "32 x 100 B slots at 9EF3B8; if id(+55)==0 -> active(+12)=0, stamp(+16)=9EF378; else scan same-id active slots: count==1 -> clear+stamp; else last flag(+54) slot: active==2 && a1!=v3 && count==2 -> clear both+stamp both; active==1 && a1==v3 -> active=2; else clear+stamp a1",
        test: "r628jb_564e04_slot_state_machine",
    },
    R628JbFn {
        name: "sub_525EB0",
        ea: 0x0052_5EB0,
        size: 276,
        sha256: "608c3e54ece077fcce8a1ec93def2dcf4c8d7b84b133f685f1779e541cf1a91e",
        fnv64: 0x49FF_C272_F7CE_E75F,
        semantic: "if 5AEBF4==0 return 0; path=name+'.bnk'; if 547DE0(path)==0 || 87F340!=0 return 0; handle=548540(); code=548230(&out); if code==7: 548280+545990(empty name,id,0)+5482b0+545b30; code<0 -> 0; 87F34C=out, 87F354=handle, 87F340=1, return 1",
        test: "r628jb_525eb0_bnk_open_state_machine",
    },
    R628JbFn {
        name: "sub_40A1A0",
        ea: 0x0040_A1A0,
        size: 278,
        sha256: "eb53a1e443bad9ed9c6447b38285c163d04c0f0d4ca44553628988a3af2f71d2",
        fnv64: 0x7419_2CD2_A2C3_E744,
        semantic: "init two 32-entry lists (3 dwords each): table A 5CC70C with head 5CC88C, table B 5CC890 with head 5CCA10; each entry [0]=0,[1]=0,[2]=next (base+12*(i+1) for i<31 else 0); heads point at bases",
        test: "r628jb_40a1a0_two_list_init",
    },
    R628JbFn {
        name: "sub_445440",
        ea: 0x0044_5440,
        size: 279,
        sha256: "c8015241064a67ed289d19f8a36a97378680bdefc7474503e63a2fd07907a1a1",
        fnv64: 0x9E17_EF13_3FBC_1EEE,
        semantic: "zero 10 dwords 661A60..661A84; 14 x 547C8C(addr,len): ten 64 B buffers 661A88..661CC8, then 8 B at 661D08, 8 B at 661D10, 64 B at 661D18, 64 B at 661D58",
        test: "r628jb_445440_reset_and_alloc14",
    },
    R628JbFn {
        name: "sub_491F00",
        ea: 0x0049_1F00,
        size: 284,
        sha256: "b6777ef612ea41bf86125fa0d90743347afa833f61fe1d7774e3507fdc6e989c",
        fnv64: 0x0818_6A1A_9A4B_6DE1,
        semantic: "729284!=0 -> optional [a1+12] callback, 491E60; else if a2!=9: 42E0F0(21,127,a3), if 5060C0||460940: optional 5060D0/45F2B0, 4911E0, while 8288C0||460950: 526460,4911E0,538150,491390,538170; 4A9FE0; if !(8287C0&1) while 4AA150: same 5; 4A9FF0, 4A9FD0; 7419EC=0; optional cb; 491E60",
        test: "r628jb_491f00_frame_phase_gate",
    },
    R628JbFn {
        name: "sub_53D7E0",
        ea: 0x0053_D7E0,
        size: 284,
        sha256: "b254d3c8a06c7e6b1603ad03a625637c09b61c207dcfe2d0ea6c0bd6f0ad8f85",
        fnv64: 0x0DB7_8400_44A6_0F17,
        semantic: "for i<50: if present(i) && handle!=0 && 473450(handle)==-1 -> 53D690(i,0,0), 53D4B0(i,0), changed=1; for j while 4734F0(j)!=0: h=472920(j); if 53D570(h)==-1 && (v5=53D5D0)>=0 -> 53D690(v5,&flt_5BA268,h), 53D4B0(v5,1), changed=1; return changed",
        test: "r628jb_53d7e0_reconcile",
    },
    R628JbFn {
        name: "sub_4AB490",
        ea: 0x004A_B490,
        size: 285,
        sha256: "90ad51b1d84399baeededdab8428b241ac04e28ff2357a7b582ff3385a4ad99a",
        fnv64: 0x7EE9_E4EC_F3D8_708B,
        semantic: "word[+96]=0; name(+24) has 'nfslogo' -> 487110(); name has 'screen' -> sprintf('%s%s', pool(11), ptr92) else clear word[+98], if dword[+88]==0 return a1, if ptr92==0 -> word96=534620(dword88)+ret, else byte0==1 -> '.\\fedata\\'+ptr92+1 else '%s%s'+pool(11)+ptr92; 729290=4922C0(path); word96=534620(dword88); restore 729290",
        test: "r628jb_4ab490_screen_path",
    },
    R628JbFn {
        name: "sub_4438E0",
        ea: 0x0044_38E0,
        size: 287,
        sha256: "79eeef182ce42a0caa3b4f3f6746fc38281b140932206079621f6b4e2c381d4f",
        fnv64: 0xEBFE_0E5F_3357_0CC8,
        semantic: "seven CE_* keys looked up with 47EE80(a1,key); each hit calls 4BC840(node,handler) with handlers 442F80,443010,4430A0,443130,4431C0,443250,4432E0 in key order; then 443370(a1), 4435C0(a1); return 0",
        test: "r628jb_4438e0_tuning_keys",
    },
    R628JbFn {
        name: "sub_514E50",
        ea: 0x0051_4E50,
        size: 256,
        sha256: "1369c829d1e2fb8eff08662f5b0b339c9405dc1020638c762458cedb09d4db43",
        fnv64: 0xF73F_9D52_E525_B467,
        semantic: "47EE80 nodes: 'escape'->[+0x84]=5150F0; 'join'->[+0x84]=515140; 'shiftme'->[+0x58]=530080(31); 'lobbylist'->[+0xAC]=8526B8,[+0xA4]=515390,[+0xA8]=515140; 8526BC=545990(empty name,4500,0x10); 4E55E0(8526B8); 7C4BEC=4; 826518=3; 53B000(1); return 0",
        test: "r628jb_514e50_lobby_bindings",
    },
];

// ---------------------------------------------------------------------------
// Dump observations (values read through kit.load() from all seven dumps).
// ---------------------------------------------------------------------------

pub const R628JB_U32_OBS: [(&str, u32, [u32; 7]); 27] = [
    (
        "4F6EF0.853B64",
        0x0085_3B64,
        [512, 512, 512, 512, 512, 0, 512],
    ),
    (
        "4F6EF0.853B5C",
        0x0085_3B5C,
        [559, 466, 468, 669, 674, 0, 470],
    ),
    (
        "564E04.9EF378",
        0x009E_F378,
        [3060, 2978, 2982, 3421, 3423, 1684, 4228],
    ),
    ("525EB0.5AEBF4", 0x005A_EBF4, [1; 7]),
    ("525EB0.87F340", 0x0087_F340, [0; 7]),
    ("525EB0.87F34C", 0x0087_F34C, [0; 7]),
    ("525EB0.87F354", 0x0087_F354, [0; 7]),
    (
        "40A1A0.5CC88C",
        0x005C_C88C,
        [
            0x005C_C70C,
            0x005C_C70C,
            0x005C_C70C,
            0x005C_C70C,
            0x005C_C70C,
            0,
            0x005C_C70C,
        ],
    ),
    (
        "40A1A0.5CCA10",
        0x005C_CA10,
        [
            0x005C_C890,
            0x005C_C890,
            0x005C_C890,
            0x005C_C890,
            0x005C_C890,
            0,
            0x005C_C890,
        ],
    ),
    ("491F00.729284", 0x0072_9284, [1, 1, 1, 1, 1, 0, 1]),
    ("491F00.7419EC", 0x0074_19EC, [0; 7]),
    ("491F00.8288C0", 0x0082_88C0, [0; 7]),
    ("491F00.8287C0", 0x0082_87C0, [8; 7]),
    ("4AB490.729290", 0x0072_9290, [0, 0, 0, 0, 0, 52549440, 0]),
    ("514E50.8526BC", 0x0085_26BC, [0; 7]),
    ("514E50.7C4BEC", 0x007C_4BEC, [0; 7]),
    ("514E50.826518", 0x0082_6518, [0; 7]),
    ("445440.661A60", 0x0066_1A60, [8, 8, 8, 8, 8, 0, 8]),
    ("445440.661A64", 0x0066_1A64, [8, 8, 8, 8, 8, 0, 8]),
    ("445440.661A68", 0x0066_1A68, [7, 7, 7, 7, 7, 0, 7]),
    ("445440.661A6C", 0x0066_1A6C, [0; 7]),
    ("445440.661A70", 0x0066_1A70, [1, 1, 1, 1, 1, 0, 1]),
    ("445440.661A74", 0x0066_1A74, [7, 7, 7, 7, 7, 0, 7]),
    ("445440.661A78", 0x0066_1A78, [0; 7]),
    ("445440.661A7C", 0x0066_1A7C, [0; 7]),
    ("445440.661A80", 0x0066_1A80, [1, 1, 1, 1, 1, 0, 1]),
    ("445440.661A84", 0x0066_1A84, [0; 7]),
];

/// `dword_5BA268` read as f32 in all seven dumps.
pub const R628JB_5BA268_F32: [f32; 7] = [1.0; 7];

/// Bitmask of slots whose active byte (+12) is non-zero in each dump
/// (`sub_564E04`'s slot array at 0x9EF3B8, 32 x 100 B).
pub const R628JB_564E04_ACTIVE_MASK: [u32; 7] = [
    0xC001_00FB,
    0xC000_00FD,
    0xC000_01DD,
    0xC000_00EB,
    0xC000_00EB,
    0x0001_0002,
    0x0000_2001,
];

/// Number of entries whose `next` equals base+12*(i+1) for the two 32-entry
/// lists at 5CC70C / 5CC890 (31 each in six dumps; dialog dump is zeroed).
pub const R628JB_40A1A0_NEXT_OK: [[u32; 2]; 7] = [
    [31, 31],
    [31, 31],
    [31, 31],
    [31, 31],
    [31, 31],
    [0, 0],
    [31, 31],
];

pub const R628JB_40A1A0_BASE_A: u32 = 0x005C_C70C;
pub const R628JB_40A1A0_BASE_B: u32 = 0x005C_C890;

/// First six dwords at 0x8B0068 / 0x8B0770 (identical in 7/7 dumps); the two
/// selector constants written to [ebp-0x10] by sub_53D7E0.
pub const R628JB_53D7E0_TABLE_A: [u32; 6] = [1, 6, 0x3F80_0000, 0, 0x3F80_0000, 0x3F80_0000];
pub const R628JB_53D7E0_TABLE_B: [u32; 6] = [1, 6, 0x3F80_0000, 0, 0x3F80_0000, 0x3F80_0000];
pub const R628JB_53D7E0_TABLE_EAS: [u32; 2] = [0x008B_0068, 0x008B_0770];

/// Pairfinal road-query plane used by sub_4F51A0's dot-product path:
/// vertex 0..3 (from the pointers in pairfinal_state.json) and the hit normal.
pub const R628JB_PF_VERTEX_BITS: [[u32; 3]; 4] = [
    [0xC2A1_172E, 0x40EC_572E, 0x4276_C1FF],
    [0xC29B_ADC3, 0x40EC_572E, 0x4282_DB3D],
    [0xC2A3_19FD, 0x40FE_F91E, 0x4288_3A83],
    [0xC2A8_8213, 0x40FE_F91E, 0x4280_BF50],
];
pub const R628JB_PF_NORMAL_BITS: [u32; 3] = [0x3DD1_4000, 0x3F7D_F200, 0xBD97_7000];

// ---------------------------------------------------------------------------
// 4F6EF0 / 4F6DD0 orientation step
// ---------------------------------------------------------------------------

pub const R628JB_4F6EF0_ACC_LIMIT: f32 = 0.03125;
pub const R628JB_4F6EF0_SCALE64_BITS: u32 = 0x3C80_0000; // 1/64
pub const R628JB_4F6EF0_SCALE32_BITS: u32 = 0x3D00_0000; // 1/32
pub const R628JB_4F6DD0_EPS_BITS: u32 = 0x37FB_A882; // 3.0e-5
pub const R628JB_4F6DD0_EPS: f32 = 3.0e-5;
pub const R628JB_4F6DD0_COPY_BYTES: usize = 36;

pub fn r628jb_4f6ef0_scale(a2: u32, previous: f32) -> f32 {
    match a2 {
        64 => f32::from_bits(R628JB_4F6EF0_SCALE64_BITS),
        32 => f32::from_bits(R628JB_4F6EF0_SCALE32_BITS),
        _ => 1.0 / previous,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R628JbOrient {
    pub enabled: bool,
    pub timer: u8,
    pub accum: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R628JbOrientOutcome {
    Blocked,
    BelowThreshold,
    Accumulated,
    Renormalized,
}

pub fn r628jb_4f6ef0_model(
    r: &mut R628JbOrient,
    a2: u32,
    previous: f32,
    guard: bool,
    angular: [f32; 3],
) -> R628JbOrientOutcome {
    if !r.enabled || !guard {
        return R628JbOrientOutcome::Blocked;
    }
    let s = r628jb_4f6ef0_scale(a2, previous);
    let x = angular[0] * s;
    let y = angular[1] * s;
    let z = angular[2] * s;
    let sum = x.abs() + y.abs() + z.abs();
    if sum < R628JB_4F6DD0_EPS {
        return R628JbOrientOutcome::BelowThreshold;
    }
    r.accum += sum;
    if r.accum > R628JB_4F6EF0_ACC_LIMIT {
        r.accum = 0.0;
        r.timer = a2 as u8;
        return R628JbOrientOutcome::Renormalized;
    }
    r.timer = r.timer.wrapping_sub(1);
    if r.timer == 0 {
        r.accum = 0.0;
        r.timer = a2 as u8;
        R628JbOrientOutcome::Renormalized
    } else {
        R628JbOrientOutcome::Accumulated
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R628JbRotTrace {
    pub applied: bool,
    pub calls: Vec<&'static str>,
}

/// 4F6DD0: abs-sum gate, accumulator update, and conditional axis composition.
/// The unconditional first rotation is around Y (`546CB0(a3)`); X (`546C50`) and
/// Z (`546D10`) are only called when their |angle| strictly exceeds eps, each
/// followed by `54B9E0` (compose) and a 36-byte output copy.
pub fn r628jb_4f6dd0_model(a2: f32, a3: f32, a4: f32, accum: &mut f32) -> R628JbRotTrace {
    let ax = a2.abs();
    let ay = a3.abs();
    let az = a4.abs();
    let sum = ax + ay + az;
    if sum < f32::from_bits(R628JB_4F6DD0_EPS_BITS) {
        return R628JbRotTrace {
            applied: false,
            calls: Vec::new(),
        };
    }
    *accum += sum;
    let mut calls = vec!["rot_y"];
    if ax > R628JB_4F6DD0_EPS {
        calls.push("rot_x");
        calls.push("compose");
    }
    if az > R628JB_4F6DD0_EPS {
        calls.push("rot_z");
        calls.push("compose");
    }
    R628JbRotTrace {
        applied: true,
        calls,
    }
}

#[derive(Clone, Copy, Debug)]
pub struct R628JbRacerOrient {
    pub timer: u8,
    pub accum_bits: u32,
    pub angular_bits: [u32; 3],
}

/// pairfinal_state.json `orientation_renorm_timer`, `orientation_accumulator`,
/// `angular_velocity` for the eight racers (all use orientation_update_function
/// 0x4F7020 -> a2=64). f32 values stored as their exact dumped bit patterns.
pub const R628JB_PF_RACERS: [R628JbRacerOrient; 8] = [
    R628JbRacerOrient {
        timer: 0,
        accum_bits: 0x0000_0000,
        angular_bits: [0xAD71_6602, 0xAEA0_CF7B, 0x2D2E_B42E],
    },
    R628JbRacerOrient {
        timer: 213,
        accum_bits: 0x3CD4_18F0,
        angular_bits: [0x39AC_5FAF, 0xBD68_8C5B, 0xB931_C566],
    },
    R628JbRacerOrient {
        timer: 218,
        accum_bits: 0x3B84_615B,
        angular_bits: [0xB795_E334, 0x3A87_7BB7, 0x3766_73A4],
    },
    R628JbRacerOrient {
        timer: 213,
        accum_bits: 0x3CC3_5937,
        angular_bits: [0x3982_C232, 0xBD5E_D39F, 0xB90A_4E46],
    },
    R628JbRacerOrient {
        timer: 213,
        accum_bits: 0x3BBA_81FB,
        angular_bits: [0xB7C8_E089, 0x3B31_EFC4, 0x37A2_CEB9],
    },
    R628JbRacerOrient {
        timer: 213,
        accum_bits: 0x3CA4_5D8B,
        angular_bits: [0x385A_4C29, 0xBD70_FADE, 0xB800_AC8A],
    },
    R628JbRacerOrient {
        timer: 220,
        accum_bits: 0x3B73_49F8,
        angular_bits: [0xB597_26DF, 0x3ACA_2C79, 0x3578_8B21],
    },
    R628JbRacerOrient {
        timer: 215,
        accum_bits: 0x3CA2_AECD,
        angular_bits: [0xB82D_2718, 0xBD81_C81B, 0x37CF_755F],
    },
];

pub fn r628jb_orient_angular(r: &R628JbRacerOrient) -> [f32; 3] {
    [
        f32::from_bits(r.angular_bits[0]),
        f32::from_bits(r.angular_bits[1]),
        f32::from_bits(r.angular_bits[2]),
    ]
}

/// Predicted timer after one more 4F6EF0 step with a2=64 from the pairfinal state.
pub const R628JB_PF_NEXT_TIMERS: [u8; 8] = [0, 212, 218, 212, 212, 212, 220, 214];
/// Whether the scaled abs-sum of each racer's angular_velocity exceeds 3e-5.
pub const R628JB_PF_STEP_PASS: [bool; 8] = [false, true, false, true, true, true, false, true];

// ---------------------------------------------------------------------------
// 56E8EC nibble LUT unpack
// ---------------------------------------------------------------------------

pub const R628JB_56E8EC_LUT_LEN: usize = 4096;
pub const R628JB_56E8EC_NIBBLE_MASK: u8 = 0x0F;

pub fn r628jb_56e8ec_pair(lut: &[u8; R628JB_56E8EC_LUT_LEN], s0: u8, s1: u8, d: [u8; 4]) -> u32 {
    let b0 = u32::from(lut[((usize::from(s0 >> 4)) << 8) | usize::from(d[0])]);
    let b1 =
        u32::from(lut[((usize::from(s0 & R628JB_56E8EC_NIBBLE_MASK)) << 8) | usize::from(d[1])]);
    let b2 = u32::from(lut[((usize::from(s1 >> 4)) << 8) | usize::from(d[2])]);
    let b3 =
        u32::from(lut[((usize::from(s1 & R628JB_56E8EC_NIBBLE_MASK)) << 8) | usize::from(d[3])]);
    b0 | (b1 << 8) | (b2 << 16) | (b3 << 24)
}

pub fn r628jb_56e8ec_tail(lut: &[u8; R628JB_56E8EC_LUT_LEN], s0: u8, d: [u8; 2]) -> u16 {
    let lo = lut[((usize::from(s0 >> 4)) << 8) | usize::from(d[0])];
    let hi = lut[((usize::from(s0 & R628JB_56E8EC_NIBBLE_MASK)) << 8) | usize::from(d[1])];
    u16::from(lo) | (u16::from(hi) << 8)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R628Jb56Plan {
    pub pairs: usize,
    pub tail: bool,
    pub src_step: usize,
    pub dst_step: usize,
}

/// Width `a5` is split into a5>>1 nibble pairs; an odd width leaves one nibble
/// pair handled by the 16-bit tail and widens both row strides by 1/2 bytes.
pub fn r628jb_56e8ec_plan(a5: usize, a7: usize, a8: usize) -> R628Jb56Plan {
    if a5 == 0 {
        return R628Jb56Plan {
            pairs: 0,
            tail: false,
            src_step: 0,
            dst_step: 0,
        };
    }
    let tail = (a5 & 1) == 1;
    R628Jb56Plan {
        pairs: a5 >> 1,
        tail,
        src_step: a7 + usize::from(tail),
        dst_step: a8 + 2 * usize::from(tail),
    }
}

/// One row of the unpack: pairs write a dword, the optional tail writes a word.
pub fn r628jb_56e8ec_row(
    lut: &[u8; R628JB_56E8EC_LUT_LEN],
    src: &[u8],
    dst: &mut [u8],
    a5: usize,
    a7: usize,
    a8: usize,
) -> (usize, usize) {
    let plan = r628jb_56e8ec_plan(a5, a7, a8);
    if a5 == 0 {
        return (0, 0);
    }
    for p in 0..plan.pairs {
        let d = [dst[4 * p], dst[4 * p + 1], dst[4 * p + 2], dst[4 * p + 3]];
        let w = r628jb_56e8ec_pair(lut, src[2 * p], src[2 * p + 1], d);
        dst[4 * p..4 * p + 4].copy_from_slice(&w.to_le_bytes());
    }
    if plan.tail {
        let p = plan.pairs;
        let w = r628jb_56e8ec_tail(lut, src[2 * p], [dst[4 * p], dst[4 * p + 1]]);
        dst[4 * p..4 * p + 2].copy_from_slice(&w.to_le_bytes());
    }
    (plan.src_step, plan.dst_step)
}

// ---------------------------------------------------------------------------
// 4F51A0 road-query plane dot products
// ---------------------------------------------------------------------------

pub const R628JB_4F51A0_COPY_BYTES: usize = 0x50;
pub const R628JB_4F51A0_COPY_DWORDS: usize = 20;
pub const R628JB_4F51A0_POINT_COUNT: usize = 5;
pub const R628JB_4F51A0_VERTEX0_DWORD: usize = 5;
pub const R628JB_4F51A0_NORMAL_DWORD: usize = 9;
pub const R628JB_4F51A0_INDICES_DWORD: usize = 16;
pub const R628JB_4F51A0_FALLBACK_DWORD: usize = 19;

pub fn r628jb_4f51a0_model(
    points: [[f32; 3]; R628JB_4F51A0_POINT_COUNT],
    origin: [f32; 3],
    normal: [f32; 3],
    indices_nonzero: bool,
    fallback: u32,
) -> [f32; R628JB_4F51A0_POINT_COUNT] {
    let mut out = [0.0f32; R628JB_4F51A0_POINT_COUNT];
    if indices_nonzero && fallback == 0 {
        for i in 0..R628JB_4F51A0_POINT_COUNT {
            let dx = points[i][0] - origin[0];
            let dy = points[i][1] - origin[1];
            let dz = points[i][2] - origin[2];
            out[i] = dx * normal[0] + dy * normal[1] + dz * normal[2];
        }
    }
    out
}

pub fn r628jb_4f51a0_vertex(i: usize) -> [f32; 3] {
    [
        f32::from_bits(R628JB_PF_VERTEX_BITS[i][0]),
        f32::from_bits(R628JB_PF_VERTEX_BITS[i][1]),
        f32::from_bits(R628JB_PF_VERTEX_BITS[i][2]),
    ]
}

pub fn r628jb_4f51a0_normal() -> [f32; 3] {
    [
        f32::from_bits(R628JB_PF_NORMAL_BITS[0]),
        f32::from_bits(R628JB_PF_NORMAL_BITS[1]),
        f32::from_bits(R628JB_PF_NORMAL_BITS[2]),
    ]
}

// ---------------------------------------------------------------------------
// 564E04 slot release state machine
// ---------------------------------------------------------------------------

pub const R628JB_564E04_SLOTS: usize = 32;
pub const R628JB_564E04_SLOT_DWORDS: usize = 25;
pub const R628JB_564E04_SLOT_BYTES: usize = 100;
pub const R628JB_564E04_ACTIVE_OFF: usize = 12;
pub const R628JB_564E04_TIMESTAMP_OFF: usize = 16;
pub const R628JB_564E04_FLAG_OFF: usize = 54;
pub const R628JB_564E04_ID_OFF: usize = 55;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct R628Jb564Slot {
    pub state: i32,
    pub active: u8,
    pub timestamp: u32,
    pub flag: u8,
    pub id: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R628Jb564Outcome {
    EmptyId,
    Cleared,
    Promoted,
    PairedRelease,
}

pub fn r628jb_564e04_model(
    slots: &mut [R628Jb564Slot; R628JB_564E04_SLOTS],
    a1: usize,
    now: u32,
) -> R628Jb564Outcome {
    let id = slots[a1].id;
    if id == 0 {
        slots[a1].active = 0;
        slots[a1].timestamp = now;
        return R628Jb564Outcome::EmptyId;
    }
    let mut count = 0u32;
    let mut last = usize::MAX;
    for i in 0..R628JB_564E04_SLOTS {
        if slots[i].id == id && slots[i].state >= 0 && slots[i].active != 0 {
            count += 1;
            if slots[i].flag != 0 {
                last = i;
            }
        }
    }
    if count == 1 {
        slots[a1].active = 0;
        slots[a1].timestamp = now;
        return R628Jb564Outcome::Cleared;
    }
    // v3 == -1 (no flagged candidate) is never reached in the seven dumps (all id
    // bytes are zero); the model conservatively takes the clear-and-stamp path.
    if last == usize::MAX {
        slots[a1].active = 0;
        slots[a1].timestamp = now;
        return R628Jb564Outcome::Cleared;
    }
    if slots[last].active == 2 && a1 != last && count == 2 {
        slots[a1].active = 0;
        slots[a1].timestamp = now;
        slots[last].active = 0;
        slots[last].timestamp = now;
        return R628Jb564Outcome::PairedRelease;
    }
    if slots[last].active == 1 && a1 == last {
        slots[last].active = 2;
        return R628Jb564Outcome::Promoted;
    }
    slots[a1].active = 0;
    slots[a1].timestamp = now;
    R628Jb564Outcome::Cleared
}

// ---------------------------------------------------------------------------
// 525EB0 .bnk open state machine
// ---------------------------------------------------------------------------

pub const R628JB_525EB0_SUFFIX: &[u8] = b".bnk";
pub const R628JB_525EB0_SUFFIX_EA: u32 = 0x0059_EDE6;
pub const R628JB_525EB0_EMPTY_NAME_EA: u32 = 0x0059_EDEB;
pub const R628JB_525EB0_PATH_BUF: usize = 260;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R628Jb525State {
    pub dword_87f34c: u32,
    pub dword_87f354: u32,
    pub dword_87f340: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct R628Jb525Env {
    pub enabled: bool,
    pub path_open: bool,
    pub already_open: bool,
    pub handle: u32,
    pub code: i32,
    pub allocated: u32,
    pub out_value: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R628Jb525Trace {
    pub result: u32,
    pub path: String,
    pub calls: Vec<u32>,
    pub state: R628Jb525State,
}

pub fn r628jb_525eb0_model(name: &str, env: R628Jb525Env) -> R628Jb525Trace {
    let mut trace = R628Jb525Trace {
        result: 0,
        path: String::new(),
        calls: Vec::new(),
        state: R628Jb525State::default(),
    };
    if !env.enabled {
        return trace;
    }
    trace.path = format!("{name}.bnk");
    trace.calls.push(0x0054_7DE0);
    if !env.path_open || env.already_open {
        return trace;
    }
    let mut handle = env.handle;
    trace.calls.push(0x0054_8540);
    let code = env.code;
    trace.calls.push(0x0054_8230);
    if code == 7 {
        trace.calls.push(0x0054_8280);
        trace.calls.push(0x0054_5990);
        handle = env.allocated;
        trace.calls.push(0x0054_82B0);
        trace.calls.push(0x0054_5B30);
    }
    if code < 0 {
        return trace;
    }
    trace.state = R628Jb525State {
        dword_87f34c: env.out_value,
        dword_87f354: handle,
        dword_87f340: 1,
    };
    trace.result = 1;
    trace
}

// ---------------------------------------------------------------------------
// 40A1A0 two linked-list table initialiser
// ---------------------------------------------------------------------------

pub const R628JB_40A1A0_ENTRIES: usize = 32;
pub const R628JB_40A1A0_ENTRY_BYTES: u32 = 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct R628Jb40Slot {
    pub aw: u32,
    pub bw: u32,
    pub next: u32,
}

pub fn r628jb_40a1a0_init(tbl: &mut [R628Jb40Slot; R628JB_40A1A0_ENTRIES], base: u32) -> u32 {
    for (i, e) in tbl.iter_mut().enumerate() {
        e.aw = 0;
        e.bw = 0;
        e.next = if i >= R628JB_40A1A0_ENTRIES - 1 {
            0
        } else {
            base + (i as u32 + 1) * R628JB_40A1A0_ENTRY_BYTES
        };
    }
    base
}

// ---------------------------------------------------------------------------
// 445440 reset + 14 sub_547C8C allocations
// ---------------------------------------------------------------------------

pub const R628JB_445440_ZERO_BASE: u32 = 0x0066_1A60;
pub const R628JB_445440_ZERO_DWORDS: usize = 10;
pub const R628JB_445440_BUFFERS: [(u32, u32); 14] = [
    (0x0066_1A88, 64),
    (0x0066_1AC8, 64),
    (0x0066_1B08, 64),
    (0x0066_1B48, 64),
    (0x0066_1B88, 64),
    (0x0066_1BC8, 64),
    (0x0066_1C08, 64),
    (0x0066_1C48, 64),
    (0x0066_1C88, 64),
    (0x0066_1CC8, 64),
    (0x0066_1D08, 8),
    (0x0066_1D10, 8),
    (0x0066_1D18, 64),
    (0x0066_1D58, 64),
];
pub const R628JB_445440_SPAN: u32 = 0x310;
/// Post-init values observed at 0x661A60..0x661A84 in the six non-dialog dumps.
pub const R628JB_445440_OBSERVED: [u32; 10] = [8, 8, 7, 0, 1, 7, 0, 0, 1, 0];

pub fn r628jb_445440_model(
    zero: &mut [u32; R628JB_445440_ZERO_DWORDS],
    allocs: &mut Vec<(u32, u32)>,
) -> u32 {
    for v in zero.iter_mut() {
        *v = 0;
    }
    let mut total = 0u32;
    for &(addr, len) in R628JB_445440_BUFFERS.iter() {
        allocs.push((addr, len));
        total += len;
    }
    total
}

// ---------------------------------------------------------------------------
// 491F00 frame-phase gate
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct R628Jb491Env {
    pub d729284: bool,
    pub a2: i32,
    pub callback: bool,
    pub q5060c0: Vec<bool>,
    pub q460940: Vec<bool>,
    pub q460950: Vec<bool>,
    pub q8288c0: Vec<bool>,
    pub q4aa150: Vec<bool>,
    pub flag8287c0: u32,
}

impl R628Jb491Env {
    fn pop(q: &mut Vec<bool>) -> bool {
        if q.is_empty() {
            false
        } else {
            q.remove(0)
        }
    }
}

pub fn r628jb_491f00_model(env: &mut R628Jb491Env) -> Vec<&'static str> {
    let mut trace: Vec<&'static str> = Vec::new();
    if env.d729284 {
        if env.callback {
            trace.push("cb");
        }
        trace.push("491e60");
        return trace;
    }
    if env.a2 != 9 {
        trace.push("42e0f0(21,127)");
        let c1 = R628Jb491Env::pop(&mut env.q5060c0);
        let c2 = c1 || R628Jb491Env::pop(&mut env.q460940);
        if c1 || c2 {
            if R628Jb491Env::pop(&mut env.q5060c0) {
                trace.push("5060d0");
            }
            if R628Jb491Env::pop(&mut env.q460940) {
                trace.push("45f2b0");
            }
            trace.push("4911e0");
            loop {
                let g = R628Jb491Env::pop(&mut env.q8288c0) || R628Jb491Env::pop(&mut env.q460950);
                if !g {
                    break;
                }
                trace.push("526460");
                trace.push("4911e0");
                trace.push("538150");
                trace.push("491390");
                trace.push("538170");
            }
        }
        trace.push("4a9fe0");
        if (env.flag8287c0 & 1) == 0 {
            loop {
                if !R628Jb491Env::pop(&mut env.q4aa150) {
                    break;
                }
                trace.push("526460");
                trace.push("4911e0");
                trace.push("538150");
                trace.push("491390");
                trace.push("538170");
            }
        }
        trace.push("4a9ff0");
        trace.push("4a9fd0");
    }
    trace.push("7419ec=0");
    if env.callback {
        trace.push("cb");
    }
    trace.push("491e60");
    trace
}

// ---------------------------------------------------------------------------
// 53D7E0 reconcile idle/expired slots
// ---------------------------------------------------------------------------

pub const R628JB_53D7E0_SLOTS: usize = 50;

pub fn r628jb_53d7e0_model(
    slots: &mut [Option<u32>; R628JB_53D7E0_SLOTS],
    live: &[u32],
    status_of: &mut dyn FnMut(u32) -> i32,
    owner_of: &mut dyn FnMut(u32) -> i32,
) -> (bool, Vec<String>) {
    let mut changed = false;
    let mut trace = Vec::new();
    for i in 0..R628JB_53D7E0_SLOTS {
        if let Some(h) = slots[i] {
            if status_of(h) == -1 {
                slots[i] = None;
                trace.push(format!("clear {i}:{h}"));
                changed = true;
            }
        }
    }
    for &h in live {
        if owner_of(h) == -1 {
            if let Some(free) = slots.iter().position(|s| s.is_none()) {
                slots[free] = Some(h);
                trace.push(format!("bind {free}:{h}"));
                changed = true;
            }
        }
    }
    (changed, trace)
}

// ---------------------------------------------------------------------------
// 4AB490 screen/menu resource open
// ---------------------------------------------------------------------------

pub const R628JB_4AB490_LOGO: &[u8] = b"nfslogo\0";
pub const R628JB_4AB490_LOGO_EA: u32 = 0x0059_828A;
pub const R628JB_4AB490_SCREEN: &[u8] = b"screen\0";
pub const R628JB_4AB490_SCREEN_EA: u32 = 0x0059_8292;
pub const R628JB_4AB490_FMT_FEDATA: &[u8] = b".\\fedata\\%s\0";
pub const R628JB_4AB490_FMT_FEDATA_EA: u32 = 0x0059_829E;
pub const R628JB_4AB490_FMT_TWO: &[u8] = b"%s%s\0";
pub const R628JB_4AB490_FMT_TWO_EA: u32 = 0x0059_8299;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R628Jb4abTarget {
    Raw(&'static str),
    Prefixed(&'static str),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R628Jb4abRet {
    A1,
    Value(u32),
    Old(u32),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R628Jb4abOutcome {
    pub word96: u16,
    pub cleared_word98: bool,
    pub ret: R628Jb4abRet,
    pub path: Option<String>,
    pub calls: Vec<&'static str>,
    pub dword_729290: u32,
}

pub fn r628jb_4ab490_model(
    name: &str,
    dword_88: u32,
    target: Option<R628Jb4abTarget>,
    pool11: &str,
    old_729290: u32,
    result_534620: u16,
) -> R628Jb4abOutcome {
    let mut out = R628Jb4abOutcome {
        word96: 0,
        cleared_word98: false,
        ret: R628Jb4abRet::A1,
        path: None,
        calls: Vec::new(),
        dword_729290: old_729290,
    };
    if name.contains("nfslogo") {
        out.calls.push("487110");
    }
    if name.contains("screen") {
        out.calls.push("4fc9d0(11)");
        let suffix = match target {
            Some(R628Jb4abTarget::Raw(s)) => s,
            Some(R628Jb4abTarget::Prefixed(s)) => s,
            None => "",
        };
        out.path = Some(format!("{pool11}{suffix}"));
        out.calls.push("4922c0");
        out.calls.push("534620");
        out.word96 = result_534620;
        out.ret = R628Jb4abRet::Old(old_729290);
        return out;
    }
    out.cleared_word98 = true;
    if dword_88 == 0 {
        return out;
    }
    match target {
        None => {
            out.calls.push("534620");
            out.word96 = result_534620;
            out.ret = R628Jb4abRet::Value(u32::from(result_534620));
            out
        }
        Some(R628Jb4abTarget::Prefixed(s)) => {
            out.path = Some(format!(".\\fedata\\{s}"));
            out.calls.push("4922c0");
            out.calls.push("534620");
            out.word96 = result_534620;
            out.ret = R628Jb4abRet::Old(old_729290);
            out
        }
        Some(R628Jb4abTarget::Raw(s)) => {
            out.calls.push("4fc9d0(11)");
            out.path = Some(format!("{pool11}{s}"));
            out.calls.push("4922c0");
            out.calls.push("534620");
            out.word96 = result_534620;
            out.ret = R628Jb4abRet::Old(old_729290);
            out
        }
    }
}

// ---------------------------------------------------------------------------
// 4438E0 seven CE_* tuning keys
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R628JbKey {
    pub key: &'static [u8],
    pub ea: u32,
    pub handler: u32,
}

pub const R628JB_4438E0_KEYS: [R628JbKey; 7] = [
    R628JbKey {
        key: b"CE_ENGINETUNE\0",
        ea: 0x0059_2F1B,
        handler: 0x0044_2F80,
    },
    R628JbKey {
        key: b"CE_BRAKEBAL\0",
        ea: 0x0059_2F29,
        handler: 0x0044_3010,
    },
    R628JbKey {
        key: b"CE_STEERINGSPD\0",
        ea: 0x0059_2F35,
        handler: 0x0044_30A0,
    },
    R628JbKey {
        key: b"CE_BGRRATS\0",
        ea: 0x0059_2F44,
        handler: 0x0044_3130,
    },
    R628JbKey {
        key: b"CE_SUSPENSION\0",
        ea: 0x0059_2F4F,
        handler: 0x0044_31C0,
    },
    R628JbKey {
        key: b"CE_AERODYN\0",
        ea: 0x0059_2F5D,
        handler: 0x0044_3250,
    },
    R628JbKey {
        key: b"CE_TIRES\0",
        ea: 0x0059_2F68,
        handler: 0x0044_32E0,
    },
];
pub const R628JB_4438E0_FINAL_HANDLERS: [u32; 2] = [0x0044_3370, 0x0044_35C0];

pub fn r628jb_4438e0_model(present: [bool; 7], trace: &mut Vec<u32>) -> i32 {
    for (i, k) in R628JB_4438E0_KEYS.iter().enumerate() {
        if present[i] {
            trace.push(k.handler);
        }
    }
    trace.extend_from_slice(&R628JB_4438E0_FINAL_HANDLERS);
    0
}

// ---------------------------------------------------------------------------
// 514E50 lobby binding (last T1 target, callers=0)
// ---------------------------------------------------------------------------

pub const R628JB_514E50_KEYS: [R628JbKey; 3] = [
    R628JbKey {
        key: b"escape\0",
        ea: 0x0059_E6AF,
        handler: 0x0051_50F0,
    },
    R628JbKey {
        key: b"join\0",
        ea: 0x0059_E6B6,
        handler: 0x0051_5140,
    },
    R628JbKey {
        key: b"shiftme\0",
        ea: 0x0059_E6BB,
        handler: 0x0053_0080,
    },
];
pub const R628JB_514E50_LOBBY_KEY: &[u8] = b"lobbylist\0";
pub const R628JB_514E50_LOBBY_KEY_EA: u32 = 0x0059_E6C3;
pub const R628JB_514E50_LOBBY_FIELDS: [u32; 3] = [0xAC, 0xA4, 0xA8];
pub const R628JB_514E50_LOBBY_VALUES: [u32; 3] = [0x0085_26B8, 0x0051_5390, 0x0051_5140];
pub const R628JB_514E50_ALLOC_SIZE: u32 = 4500;
pub const R628JB_514E50_ALLOC_FLAGS: u32 = 0x10;
pub const R628JB_514E50_ALLOC_NAME_EA: u32 = 0x0059_E6CD;
pub const R628JB_514E50_SET_7C4BEC: u32 = 4;
pub const R628JB_514E50_SET_826518: u32 = 3;
pub const R628JB_514E50_SET_FIELDS: [u32; 5] = [0x84, 0x84, 0x58, 0xA4, 0xA8];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R628Jb514Node {
    pub present: bool,
    pub f58: u32,
    pub f84: u32,
    pub fa4: u32,
    pub fa8: u32,
    pub fac: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R628Jb514Outcome {
    pub dword_8526bc: u32,
    pub dword_7c4bec: u32,
    pub dword_826518: u32,
    pub result: i32,
}

pub fn r628jb_514e50_model(nodes: &mut [R628Jb514Node; 4], alloc_handle: u32) -> R628Jb514Outcome {
    if nodes[0].present {
        nodes[0].f84 = R628JB_514E50_KEYS[0].handler;
    }
    if nodes[1].present {
        nodes[1].f84 = R628JB_514E50_KEYS[1].handler;
    }
    if nodes[2].present {
        nodes[2].f58 = R628JB_514E50_KEYS[2].handler;
    }
    if nodes[3].present {
        nodes[3].fac = R628JB_514E50_LOBBY_VALUES[0];
        nodes[3].fa4 = R628JB_514E50_LOBBY_VALUES[1];
        nodes[3].fa8 = R628JB_514E50_LOBBY_VALUES[2];
    }
    R628Jb514Outcome {
        dword_8526bc: alloc_handle,
        dword_7c4bec: R628JB_514E50_SET_7C4BEC,
        dword_826518: R628JB_514E50_SET_826518,
        result: 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn u32_obs(label: &str) -> [u32; 7] {
        R628JB_U32_OBS
            .iter()
            .find(|o| o.0 == label)
            .unwrap_or_else(|| panic!("missing observation {label}"))
            .2
    }

    fn slot(id: u8, active: u8, flag: u8, state: i32) -> R628Jb564Slot {
        R628Jb564Slot {
            state,
            active,
            timestamp: 0,
            flag,
            id,
        }
    }

    #[test]
    fn r628jb_code_pins_and_specs() {
        assert_eq!(
            R628JB_DUMPS,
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
        assert_eq!(R628JB_FUNCS.len(), 13);
        assert_eq!(R628JB_TOTAL_BYTES, 3594);
        let total: u32 = R628JB_FUNCS.iter().map(|f| u32::from(f.size)).sum();
        assert_eq!(total, R628JB_TOTAL_BYTES);
        assert_eq!(
            R628JB_FUNCS
                .iter()
                .map(|f| u32::from(f.size))
                .collect::<Vec<_>>(),
            vec![271, 271, 273, 275, 275, 276, 278, 279, 284, 284, 285, 287, 256]
        );
        assert_eq!(
            R628JB_FUNCS.iter().map(|f| f.name).collect::<Vec<_>>(),
            vec![
                "sub_4F6EF0",
                "sub_56E8EC",
                "sub_4F51A0",
                "sub_4F6DD0",
                "sub_564E04",
                "sub_525EB0",
                "sub_40A1A0",
                "sub_445440",
                "sub_491F00",
                "sub_53D7E0",
                "sub_4AB490",
                "sub_4438E0",
                "sub_514E50"
            ]
        );
        let mut names: Vec<&str> = R628JB_FUNCS.iter().map(|f| f.name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), 13);
        let mut shas: Vec<&str> = R628JB_FUNCS.iter().map(|f| f.sha256).collect();
        shas.sort_unstable();
        shas.dedup();
        assert_eq!(shas.len(), 13);
        let mut fnvs: Vec<u64> = R628JB_FUNCS.iter().map(|f| f.fnv64).collect();
        fnvs.sort_unstable();
        fnvs.dedup();
        assert_eq!(fnvs.len(), 13);
        for f in R628JB_FUNCS.iter() {
            assert_eq!(f.sha256.len(), 64);
            assert!(f
                .sha256
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));
            assert_ne!(f.fnv64, 0);
            assert_eq!(f.name, format!("sub_{:06X}", f.ea & 0x00FF_FFFF));
            assert!(f.test.starts_with("r628jb_"));
            assert!(!f.semantic.is_empty());
        }
        assert_eq!(
            R628JB_FUNCS[0].sha256,
            "95e980e6e6772c26e991653cfab91c045d3712aaf7df662b00649afb1e82c5c4"
        );
        assert_eq!(R628JB_FUNCS[0].fnv64, 0x8B50_E9BD_03EC_409F);
        assert_eq!(
            R628JB_FUNCS[12].sha256,
            "1369c829d1e2fb8eff08662f5b0b339c9405dc1020638c762458cedb09d4db43"
        );
        assert_eq!(R628JB_FUNCS[12].fnv64, 0xF73F_9D52_E525_B467);
        assert_eq!(R628JB_FUNCS[12].ea, 0x0051_4E50);
        assert_eq!(R628JB_FUNCS[12].size, 256);
    }

    #[test]
    fn r628jb_dump_observations() {
        assert_eq!(R628JB_U32_OBS.len(), 27);
        for obs in R628JB_U32_OBS.iter() {
            assert_eq!(obs.2.len(), 7, "{}", obs.0);
        }
        assert_eq!(u32_obs("4F6EF0.853B64"), [512, 512, 512, 512, 512, 0, 512]);
        assert_eq!(u32_obs("4F6EF0.853B5C"), [559, 466, 468, 669, 674, 0, 470]);
        let guard: Vec<bool> = (0..7)
            .map(|i| u32_obs("4F6EF0.853B64")[i] <= u32_obs("4F6EF0.853B5C")[i])
            .collect();
        assert_eq!(guard, vec![true, false, false, true, true, true, false]);
        assert_eq!(
            u32_obs("564E04.9EF378"),
            [3060, 2978, 2982, 3421, 3423, 1684, 4228]
        );
        assert_eq!(u32_obs("525EB0.5AEBF4"), [1; 7]);
        assert_eq!(u32_obs("525EB0.87F340"), [0; 7]);
        assert_eq!(u32_obs("40A1A0.5CC88C")[0], R628JB_40A1A0_BASE_A);
        assert_eq!(u32_obs("40A1A0.5CCA10")[0], R628JB_40A1A0_BASE_B);
        assert_eq!(u32_obs("40A1A0.5CC88C")[5], 0);
        assert_eq!(u32_obs("40A1A0.5CCA10")[5], 0);
        assert_eq!(u32_obs("491F00.729284"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(u32_obs("491F00.7419EC"), [0; 7]);
        assert_eq!(u32_obs("491F00.8288C0"), [0; 7]);
        assert_eq!(u32_obs("491F00.8287C0"), [8; 7]);
        assert_eq!(u32_obs("4AB490.729290"), [0, 0, 0, 0, 0, 52549440, 0]);
        assert_eq!(u32_obs("514E50.8526BC"), [0; 7]);
        assert_eq!(u32_obs("514E50.7C4BEC"), [0; 7]);
        assert_eq!(u32_obs("514E50.826518"), [0; 7]);
        for (i, label) in [
            "445440.661A60",
            "445440.661A64",
            "445440.661A68",
            "445440.661A6C",
            "445440.661A70",
            "445440.661A74",
            "445440.661A78",
            "445440.661A7C",
            "445440.661A80",
            "445440.661A84",
        ]
        .iter()
        .enumerate()
        {
            let v = u32_obs(label);
            assert_eq!(v[0], R628JB_445440_OBSERVED[i], "{label}");
            assert_eq!(v[5], 0, "{label}");
            assert_eq!(v[6], R628JB_445440_OBSERVED[i], "{label}");
        }
        assert_eq!(R628JB_5BA268_F32, [1.0; 7]);
        assert_eq!(R628JB_564E04_ACTIVE_MASK[0], 0xC001_00FB);
        assert_eq!(R628JB_564E04_ACTIVE_MASK[5], 0x0001_0002);
        assert_eq!(R628JB_564E04_ACTIVE_MASK[6], 0x0000_2001);
        assert_eq!(R628JB_40A1A0_NEXT_OK[0], [31, 31]);
        assert_eq!(R628JB_40A1A0_NEXT_OK[5], [0, 0]);
        assert_eq!(R628JB_53D7E0_TABLE_A, R628JB_53D7E0_TABLE_B);
        assert_eq!(R628JB_53D7E0_TABLE_EAS, [0x8B0068, 0x8B0770]);
        assert_eq!(R628JB_4AB490_LOGO_EA, 0x59828A);
        assert_eq!(R628JB_4AB490_SCREEN_EA, 0x598292);
        assert_eq!(R628JB_4AB490_FMT_FEDATA_EA, 0x59829E);
        assert_eq!(R628JB_525EB0_SUFFIX, b".bnk");
        assert_eq!(R628JB_525EB0_SUFFIX_EA, 0x59EDE6);
        assert_eq!(R628JB_525EB0_EMPTY_NAME_EA, 0x59EDEB);
        assert_eq!(R628JB_514E50_LOBBY_KEY_EA, 0x59E6C3);
        assert_eq!(R628JB_514E50_ALLOC_NAME_EA, 0x59E6CD);
        assert_eq!(R628JB_4F6DD0_EPS.to_bits(), R628JB_4F6DD0_EPS_BITS);
        assert_eq!(R628JB_4F6EF0_SCALE64_BITS, 0x3C80_0000);
        assert_eq!(R628JB_4F6EF0_SCALE32_BITS, 0x3D00_0000);
        assert_eq!(f32::from_bits(R628JB_4F6EF0_SCALE64_BITS), 0.015625);
        assert_eq!(f32::from_bits(R628JB_4F6EF0_SCALE32_BITS), 0.03125);
        assert_eq!(f64::from_bits(0x3FA0_0000_0000_0000), 0.03125);
        for k in R628JB_4438E0_KEYS.iter() {
            assert_eq!(k.key.last(), Some(&0));
            assert!(k.key.starts_with(b"CE_"));
        }
        for k in R628JB_514E50_KEYS.iter() {
            assert_eq!(k.key.last(), Some(&0));
        }
        assert_eq!(R628JB_514E50_LOBBY_KEY, b"lobbylist\0");
        assert_eq!(R628JB_514E50_LOBBY_FIELDS, [0xAC, 0xA4, 0xA8]);
        assert_eq!(R628JB_514E50_LOBBY_VALUES, [0x8526B8, 0x515390, 0x515140]);
        assert_eq!(R628JB_514E50_ALLOC_SIZE, 4500);
        assert_eq!(R628JB_514E50_ALLOC_FLAGS, 0x10);
    }

    #[test]
    fn r628jb_4f6ef0_orientation_rescale() {
        assert_eq!(r628jb_4f6ef0_scale(64, 0.0).to_bits(), 0x3C80_0000);
        assert_eq!(r628jb_4f6ef0_scale(32, 0.0).to_bits(), 0x3D00_0000);
        assert_eq!(r628jb_4f6ef0_scale(8, 2.0), 0.5);
        assert_eq!(R628JB_PF_RACERS.len(), 8);

        // Dump state: all eight racers use orientation_update_function 0x4F7020
        // (a2=64), so the next scaled increment (sum|angular|/64) stays below the
        // 0.03125 accumulator threshold and decrements the timer by one.
        for (i, src) in R628JB_PF_RACERS.iter().enumerate() {
            assert!(src.timer == 0 || src.timer > 10);
            let mut r = R628JbOrient {
                enabled: true,
                timer: src.timer,
                accum: f32::from_bits(src.accum_bits),
            };
            let before = r.accum;
            let ang = r628jb_orient_angular(src);
            let out = r628jb_4f6ef0_model(&mut r, 64, 0.0, true, ang);
            if !R628JB_PF_STEP_PASS[i] {
                // Racers 0, 2 and 6 have a scaled abs-sum below the 3e-5 gate, so
                // neither the accumulator nor the timer changes.
                assert_eq!(out, R628JbOrientOutcome::BelowThreshold, "racer {i}");
                assert_eq!(r.timer, src.timer, "racer {i}");
                assert_eq!(r.accum, before, "racer {i}");
                continue;
            }
            assert_eq!(out, R628JbOrientOutcome::Accumulated, "racer {i}");
            assert_eq!(r.timer, R628JB_PF_NEXT_TIMERS[i], "racer {i}");
            assert!(r.accum > before, "racer {i}");
            assert!(r.accum <= R628JB_4F6EF0_ACC_LIMIT, "racer {i}");
        }
        // Exact next accumulator for racer 1 (0.025890797 + 0.000894887):
        {
            let src = &R628JB_PF_RACERS[1];
            let mut r = R628JbOrient {
                enabled: true,
                timer: src.timer,
                accum: f32::from_bits(src.accum_bits),
            };
            let _ = r628jb_4f6ef0_model(&mut r, 64, 0.0, true, r628jb_orient_angular(src));
            assert!((r.accum - 0.026785685).abs() < 1e-6, "{}", r.accum);
        }
        // Guard from the dump: 853B64<=853B5C succeeds in pairfinal/gstatecheck2/
        // inputlive/inputlive2/dialog and fails in gstatecheck/pause.
        let guard = [true, false, false, true, true, true, false];
        for (i, &g) in guard.iter().enumerate() {
            let mut r = R628JbOrient {
                enabled: true,
                timer: 100,
                accum: 0.0,
            };
            let out = r628jb_4f6ef0_model(&mut r, 64, 0.0, g, [0.64, 0.0, 0.0]);
            if g {
                assert_eq!(out, R628JbOrientOutcome::Accumulated, "dump {i}");
                assert_eq!(r.timer, 99);
                assert_eq!(r.accum, 0.01);
            } else {
                assert_eq!(out, R628JbOrientOutcome::Blocked, "dump {i}");
                assert_eq!(r.timer, 100);
                assert_eq!(r.accum, 0.0);
            }
        }
        // disabled byte[+4] blocks even with the guard satisfied.
        let mut r = R628JbOrient {
            enabled: false,
            timer: 5,
            accum: 0.02,
        };
        assert_eq!(
            r628jb_4f6ef0_model(&mut r, 64, 0.0, true, [1.0, 1.0, 1.0]),
            R628JbOrientOutcome::Blocked
        );
        assert_eq!(r.timer, 5);
        assert_eq!(r.accum, 0.02);

        // Below the 3e-5 sum gate: no accumulator / timer change.
        let mut r = R628JbOrient {
            enabled: true,
            timer: 7,
            accum: 0.002,
        };
        assert_eq!(
            r628jb_4f6ef0_model(&mut r, 64, 0.0, true, [0.0, 0.0, 0.0]),
            R628JbOrientOutcome::BelowThreshold
        );
        assert_eq!(r.timer, 7);
        assert_eq!(r.accum, 0.002);

        // Accumulator reset when > 0.03125: timer=a2 (64), accum=0.
        let mut r = R628JbOrient {
            enabled: true,
            timer: 50,
            accum: 0.031,
        };
        assert_eq!(
            r628jb_4f6ef0_model(&mut r, 64, 0.0, true, [0.64, 0.0, 0.0]),
            R628JbOrientOutcome::Renormalized
        );
        assert_eq!(r.timer, 64);
        assert_eq!(r.accum, 0.0);

        // Timer reaching zero also resets: 1 -> 0 on the scaled increment.
        let mut r = R628JbOrient {
            enabled: true,
            timer: 1,
            accum: 0.0,
        };
        assert_eq!(
            r628jb_4f6ef0_model(&mut r, 64, 0.0, true, [0.64, 0.0, 0.0]),
            R628JbOrientOutcome::Renormalized
        );
        assert_eq!(r.timer, 64);
        assert_eq!(r.accum, 0.0);
        // Timer 0 wraps to 255 and is not equal to zero, so no reset.
        let mut r = R628JbOrient {
            enabled: true,
            timer: 0,
            accum: 0.0,
        };
        assert_eq!(
            r628jb_4f6ef0_model(&mut r, 64, 0.0, true, [0.64, 0.0, 0.0]),
            R628JbOrientOutcome::Accumulated
        );
        assert_eq!(r.timer, 255);
        // a2=32 doubles the increment relative to a2=64.
        let mut r64 = R628JbOrient {
            enabled: true,
            timer: 9,
            accum: 0.0,
        };
        let mut r32 = r64;
        r628jb_4f6ef0_model(&mut r64, 64, 0.0, true, [0.64, 0.0, 0.0]);
        r628jb_4f6ef0_model(&mut r32, 32, 0.0, true, [0.64, 0.0, 0.0]);
        assert!((r32.accum - 2.0 * r64.accum).abs() < 1e-7);
    }

    #[test]
    fn r628jb_4f6dd0_rotation_accumulator() {
        let eps = f32::from_bits(R628JB_4F6DD0_EPS_BITS);
        let just_below = f32::from_bits(R628JB_4F6DD0_EPS_BITS - 1);
        let just_above = f32::from_bits(R628JB_4F6DD0_EPS_BITS + 1);
        let mut acc = 0.5f32;
        // Sum below eps: return 0, accumulator untouched.
        let t = r628jb_4f6dd0_model(just_below, 0.0, 0.0, &mut acc);
        assert!(!t.applied);
        assert!(t.calls.is_empty());
        assert_eq!(acc, 0.5);
        // Sum == eps exactly passes the `cmp 0x37fba882; jge` gate.
        let mut acc = 0.0f32;
        let t = r628jb_4f6dd0_model(eps, 0.0, 0.0, &mut acc);
        assert!(t.applied);
        assert_eq!(acc, eps);
        // |x| == eps is not strictly greater: only unconditional rot_y runs.
        assert_eq!(t.calls, vec!["rot_y"]);
        // |x| > eps triggers rot_x + compose.
        let mut acc = 0.0f32;
        let t = r628jb_4f6dd0_model(just_above, 0.0, 0.0, &mut acc);
        assert_eq!(t.calls, vec!["rot_y", "rot_x", "compose"]);
        assert_eq!(acc, just_above);
        // Y is always rotated even when only Y is large; it has no separate gate.
        let mut acc = 0.0f32;
        let t = r628jb_4f6dd0_model(0.0, 0.5, 0.0, &mut acc);
        assert_eq!(t.calls, vec!["rot_y"]);
        assert_eq!(acc, 0.5);
        // Z branch.
        let mut acc = 0.0f32;
        let t = r628jb_4f6dd0_model(0.0, 0.0, 0.5, &mut acc);
        assert_eq!(t.calls, vec!["rot_y", "rot_z", "compose"]);
        assert_eq!(acc, 0.5);
        // X+Z compose, accumulator adds the full abs sum left-to-right.
        let mut acc = 1.0f32;
        let t = r628jb_4f6dd0_model(-0.25, 0.0, 0.5, &mut acc);
        assert_eq!(
            t.calls,
            vec!["rot_y", "rot_x", "compose", "rot_z", "compose"]
        );
        assert_eq!(acc, 1.75);
        // Both minimals: |x|=|z|=eps-1 with non-zero y keeps sum above eps but
        // no x/z rotation (strictly-greater test).
        let mut acc = 0.0f32;
        let t = r628jb_4f6dd0_model(just_below, 0.0, just_below, &mut acc);
        assert!(t.applied);
        assert_eq!(t.calls, vec!["rot_y"]);
        assert_eq!(R628JB_4F6DD0_COPY_BYTES, 36);
        // Dump-provided accumulator values are the same floats in all racers.
        assert_eq!(R628JB_PF_RACERS[1].accum_bits, 0x3CD4_18F0);
        assert_eq!(f32::from_bits(0x3CD4_18F0), 0.025890797);
    }

    #[test]
    fn r628jb_56e8ec_nibble_lut() {
        let mut lut = [0u8; R628JB_56E8EC_LUT_LEN];
        for (i, b) in lut.iter_mut().enumerate() {
            *b = ((i as u32 * 37 + (i as u32 >> 8) * 101) & 0xFF) as u8;
        }
        // Explicit first pair: s0=0x12, s1=0x34, dst bytes AA BB CC DD.
        let d = [0xAA, 0xBB, 0xCC, 0xDD];
        let w = r628jb_56e8ec_pair(&lut, 0x12, 0x34, d);
        let b0 = lut[(0x1 << 8) | 0xAA];
        let b1 = lut[(0x2 << 8) | 0xBB];
        let b2 = lut[(0x3 << 8) | 0xCC];
        let b3 = lut[(0x4 << 8) | 0xDD];
        assert_eq!(
            w,
            u32::from(b0) | u32::from(b1) << 8 | u32::from(b2) << 16 | u32::from(b3) << 24
        );
        assert_eq!(w.to_le_bytes(), [b0, b1, b2, b3]);
        // Tail: s0=0x9A, dst bytes 11 22 -> word.
        let t = r628jb_56e8ec_tail(&lut, 0x9A, [0x11, 0x22]);
        assert_eq!(
            t.to_le_bytes(),
            [lut[(0x9 << 8) | 0x11], lut[(0xA << 8) | 0x22]]
        );

        // Odd width 5: 2 pairs (4 source bytes) + 1 tail (1 source byte).
        let plan = r628jb_56e8ec_plan(5, 3, 7);
        assert_eq!(
            plan,
            R628Jb56Plan {
                pairs: 2,
                tail: true,
                src_step: 4,
                dst_step: 9
            }
        );
        let mut src = vec![0x12u8, 0x34, 0x56, 0x78, 0x9A, 0xFF, 0xEE];
        let mut dst = vec![
            0xAAu8, 0xBB, 0xCC, 0xDD, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77,
        ];
        let orig = dst.clone();
        let (ss, ds) = r628jb_56e8ec_row(&lut, &src, &mut dst, 5, 3, 7);
        assert_eq!((ss, ds), (4, 9));
        let want0 = r628jb_56e8ec_pair(&lut, 0x12, 0x34, [orig[0], orig[1], orig[2], orig[3]]);
        let want1 = r628jb_56e8ec_pair(&lut, 0x56, 0x78, [orig[4], orig[5], orig[6], orig[7]]);
        let want_t = r628jb_56e8ec_tail(&lut, 0x9A, [orig[8], orig[9]]);
        assert_eq!(&dst[0..4], &want0.to_le_bytes());
        assert_eq!(&dst[4..8], &want1.to_le_bytes());
        assert_eq!(&dst[8..10], &want_t.to_le_bytes());
        assert_eq!(dst[10], 0x77); // untouched

        // Even width 4: no tail, strides unchanged.
        let plan = r628jb_56e8ec_plan(4, 3, 7);
        assert_eq!(
            plan,
            R628Jb56Plan {
                pairs: 2,
                tail: false,
                src_step: 3,
                dst_step: 7
            }
        );
        let mut dst = vec![0xAAu8; 8];
        let (ss, ds) = r628jb_56e8ec_row(&lut, &src, &mut dst, 4, 3, 7);
        assert_eq!((ss, ds), (3, 7));
        assert_eq!(
            &dst[0..4],
            &r628jb_56e8ec_pair(&lut, 0x12, 0x34, [0xAA; 4]).to_le_bytes()
        );
        assert_eq!(
            &dst[4..8],
            &r628jb_56e8ec_pair(&lut, 0x56, 0x78, [0xAA; 4]).to_le_bytes()
        );

        // Width 1: pure tail.
        assert_eq!(
            r628jb_56e8ec_plan(1, 0, 0),
            R628Jb56Plan {
                pairs: 0,
                tail: true,
                src_step: 1,
                dst_step: 2
            }
        );
        let mut dst = [0x10u8, 0x20];
        let (ss, ds) = r628jb_56e8ec_row(&lut, &src, &mut dst, 1, 0, 0);
        assert_eq!((ss, ds), (1, 2));
        let want = r628jb_56e8ec_tail(&lut, 0x12, [0x10, 0x20]).to_le_bytes();
        assert_eq!(dst, want);
        assert_eq!(dst[0], lut[(0x1 << 8) | 0x10]);
        assert_eq!(dst[1], lut[(0x2 << 8) | 0x20]);
        // Width 0 (or a6<=0): no source/dest movement.
        assert_eq!(
            r628jb_56e8ec_plan(0, 4, 8),
            R628Jb56Plan {
                pairs: 0,
                tail: false,
                src_step: 0,
                dst_step: 0
            }
        );
        let mut dst = [0x77u8; 4];
        let (ss, ds) = r628jb_56e8ec_row(&lut, &src, &mut dst, 0, 4, 8);
        assert_eq!((ss, ds), (0, 0));
        assert_eq!(dst, [0x77; 4]);
    }

    #[test]
    fn r628jb_4f51a0_query_dots() {
        let v = [
            r628jb_4f51a0_vertex(0),
            r628jb_4f51a0_vertex(1),
            r628jb_4f51a0_vertex(2),
            r628jb_4f51a0_vertex(3),
        ];
        let n = r628jb_4f51a0_normal();
        assert_eq!(R628JB_4F51A0_COPY_DWORDS * 4, R628JB_4F51A0_COPY_BYTES);
        assert_eq!(R628JB_4F51A0_VERTEX0_DWORD, 5);
        assert_eq!(R628JB_4F51A0_NORMAL_DWORD, 9);
        assert_eq!(R628JB_4F51A0_INDICES_DWORD, 16);
        assert_eq!(R628JB_4F51A0_FALLBACK_DWORD, 19);
        assert_eq!(n[0], 0.1021728515625);
        assert_eq!(n[1], 0.991973876953125);
        assert_eq!(n[2], -0.073944091796875);
        assert_eq!(v[0][0], -80.54527282714844);
        let points = [v[0], v[1], v[2], v[3], v[0]];
        let out = r628jb_4f51a0_model(points, v[0], n, true, 0);
        // All four dump vertices lie in the road plane: dot(v_i-v_0, normal)=0.
        assert_eq!(out[0], 0.0);
        assert_eq!(out[4], 0.0);
        assert!((out[1] - 1.0460615e-5).abs() < 1e-7, "{}", out[1]);
        assert!((out[2] + 0.00021722913).abs() < 1e-7, "{}", out[2]);
        assert!((out[3] - 0.00017660856).abs() < 1e-7, "{}", out[3]);
        for x in out.iter() {
            assert!(x.abs() < 3e-4);
        }
        // Condition: [v8+0x40]!=0 && [v8+0x4c]==0. Pairfinal racers all have
        // polygon_indices_ptr != 0 and fallback code 0, so the nonzero path runs.
        // A non-zero fallback (or null indices) zeros all five outputs.
        let zeros = r628jb_4f51a0_model(points, v[0], n, true, 1);
        assert_eq!(zeros, [0.0; 5]);
        let zeros = r628jb_4f51a0_model(points, v[0], n, false, 0);
        assert_eq!(zeros, [0.0; 5]);
        // Simple plane at height 2 with normal +Y: distances are y-2.
        let pts = [
            [0.0, 2.0, 0.0],
            [0.0, 5.0, 0.0],
            [1.0, 1.0, 2.0],
            [0.0, 2.5, 0.0],
            [3.0, 2.0, 4.0],
        ];
        let d = r628jb_4f51a0_model(pts, [0.0, 2.0, 0.0], [0.0, 1.0, 0.0], true, 0);
        assert_eq!(d, [0.0, 3.0, -1.0, 0.5, 0.0]);
    }

    #[test]
    fn r628jb_564e04_slot_state_machine() {
        assert_eq!(R628JB_564E04_SLOTS, 32);
        assert_eq!(R628JB_564E04_SLOT_DWORDS * 4, R628JB_564E04_SLOT_BYTES);
        assert_eq!(R628JB_564E04_ACTIVE_OFF, 12);
        assert_eq!(R628JB_564E04_TIMESTAMP_OFF, 16);
        assert_eq!(R628JB_564E04_FLAG_OFF, 54);
        assert_eq!(R628JB_564E04_ID_OFF, 55);
        let now = 12345u32;

        // Dump: all 32 id bytes are zero in 7/7 dumps; the active-byte bitmasks
        // are still non-zero, and the early branch clears active+stamps now.
        for i in 0..7 {
            let mut slots = [R628Jb564Slot::default(); 32];
            for s in 0..32 {
                if (R628JB_564E04_ACTIVE_MASK[i] >> s) & 1 == 1 {
                    slots[s].active = 1;
                }
            }
            assert_eq!(
                r628jb_564e04_model(&mut slots, 0, now),
                R628Jb564Outcome::EmptyId
            );
            assert!(slots.iter().all(|s| s.id == 0));
            assert_eq!(slots[0].active, 0);
            assert_eq!(slots[0].timestamp, now);
            // Other slots keep their active bytes (the function only touches a1).
            for s in 1..32 {
                let was = u8::from((R628JB_564E04_ACTIVE_MASK[i] >> s) & 1 == 1);
                assert_eq!(slots[s].active, was);
            }
        }

        // Only one candidate for the id -> clear a1 and stamp.
        let mut slots = [R628Jb564Slot::default(); 32];
        slots[0] = slot(7, 1, 0, 0);
        assert_eq!(
            r628jb_564e04_model(&mut slots, 0, now),
            R628Jb564Outcome::Cleared
        );
        assert_eq!(slots[0].active, 0);
        assert_eq!(slots[0].timestamp, now);

        // Two candidates, flagged slot has active==1 but a1 != flagged -> clear.
        let mut slots = [R628Jb564Slot::default(); 32];
        slots[0] = slot(7, 1, 1, 0);
        slots[1] = slot(7, 1, 0, 0);
        assert_eq!(
            r628jb_564e04_model(&mut slots, 1, now),
            R628Jb564Outcome::Cleared
        );
        assert_eq!(slots[1].active, 0);
        assert_eq!(slots[1].timestamp, now);
        assert_eq!(slots[0].active, 1);
        assert_eq!(slots[0].timestamp, 0);

        // Flagged slot active==1 and a1 == flagged -> promote 1 -> 2 (no stamp).
        let mut slots = [R628Jb564Slot::default(); 32];
        slots[0] = slot(7, 1, 1, 0);
        slots[1] = slot(7, 2, 0, 0);
        assert_eq!(
            r628jb_564e04_model(&mut slots, 0, now),
            R628Jb564Outcome::Promoted
        );
        assert_eq!(slots[0].active, 2);
        assert_eq!(slots[0].timestamp, 0);

        // Flagged slot active==2, other candidate a1, count==2 -> clear both+stamp.
        let mut slots = [R628Jb564Slot::default(); 32];
        slots[0] = slot(7, 2, 1, 0);
        slots[1] = slot(7, 1, 0, 0);
        assert_eq!(
            r628jb_564e04_model(&mut slots, 1, now),
            R628Jb564Outcome::PairedRelease
        );
        assert_eq!(slots[0].active, 0);
        assert_eq!(slots[0].timestamp, now);
        assert_eq!(slots[1].active, 0);
        assert_eq!(slots[1].timestamp, now);

        // Same flagged active==2 but count==3 -> paired branch does not apply.
        let mut slots = [R628Jb564Slot::default(); 32];
        slots[0] = slot(7, 2, 1, 0);
        slots[1] = slot(7, 1, 0, 0);
        slots[2] = slot(7, 1, 0, 0);
        assert_eq!(
            r628jb_564e04_model(&mut slots, 1, now),
            R628Jb564Outcome::Cleared
        );
        assert_eq!(slots[1].active, 0);
        assert_eq!(slots[1].timestamp, now);
        assert_eq!(slots[0].active, 2);
        assert_eq!(slots[0].timestamp, 0);

        // state<0 slots are excluded from the candidate scan.
        let mut slots = [R628Jb564Slot::default(); 32];
        slots[0] = slot(7, 1, 1, -1);
        slots[1] = slot(7, 1, 0, 0);
        assert_eq!(
            r628jb_564e04_model(&mut slots, 1, now),
            R628Jb564Outcome::Cleared
        );
        assert_eq!(slots[1].active, 0);
        assert_eq!(slots[1].timestamp, now);
        assert_eq!(slots[0].timestamp, 0);
    }

    #[test]
    fn r628jb_525eb0_bnk_open_state_machine() {
        let base = R628Jb525Env {
            enabled: true,
            path_open: true,
            already_open: false,
            handle: 0x1111,
            code: 3,
            allocated: 0x3333,
            out_value: 0x2222,
        };
        assert_eq!(R628JB_525EB0_SUFFIX, b".bnk");
        assert_eq!(R628JB_525EB0_PATH_BUF, 260);
        assert_eq!(R628JB_525EB0_EMPTY_NAME_EA, 0x59EDEB);

        // Disabled gate: no path built, return 0, globals untouched.
        let t = r628jb_525eb0_model(
            "DATA\\TRACKS\\TR1",
            R628Jb525Env {
                enabled: false,
                ..base
            },
        );
        assert_eq!(t.result, 0);
        assert!(t.path.is_empty());
        assert_eq!(t.state, R628Jb525State::default());

        // Path = name + ".bnk"; open failure returns 0 before touching globals.
        let t = r628jb_525eb0_model(
            "DATA\\TRACKS\\TR1",
            R628Jb525Env {
                path_open: false,
                ..base
            },
        );
        assert_eq!(t.result, 0);
        assert_eq!(t.path, "DATA\\TRACKS\\TR1.bnk");
        assert_eq!(t.calls, vec![0x547DE0]);
        assert_eq!(t.state, R628Jb525State::default());

        // Already open: 547DE0 was called but no handle is created.
        let t = r628jb_525eb0_model(
            "x",
            R628Jb525Env {
                already_open: true,
                ..base
            },
        );
        assert_eq!(t.result, 0);
        assert_eq!(t.calls, vec![0x547DE0]);
        assert_eq!(t.state, R628Jb525State::default());

        // Plain code (not 7): store out ptr + handle, set 87F340=1, return 1.
        let t = r628jb_525eb0_model("x", base);
        assert_eq!(t.result, 1);
        assert_eq!(t.path, "x.bnk");
        assert_eq!(t.calls, vec![0x547DE0, 0x548540, 0x548230]);
        assert_eq!(
            t.state,
            R628Jb525State {
                dword_87f34c: 0x2222,
                dword_87f354: 0x1111,
                dword_87f340: 1
            }
        );

        // code==7 replaces the handle via 548280/545990 + 5482b0/545b30.
        let t = r628jb_525eb0_model(
            "x",
            R628Jb525Env {
                code: 7,
                allocated: 0x3333,
                ..base
            },
        );
        assert_eq!(t.result, 1);
        assert_eq!(
            t.calls,
            vec![0x547DE0, 0x548540, 0x548230, 0x548280, 0x545990, 0x5482B0, 0x545B30]
        );
        assert_eq!(t.state.dword_87f354, 0x3333);
        assert_eq!(t.state.dword_87f34c, 0x2222);
        assert_eq!(t.state.dword_87f340, 1);

        // Negative code returns 0 after the calls but before writing globals.
        let t = r628jb_525eb0_model("x", R628Jb525Env { code: -1, ..base });
        assert_eq!(t.result, 0);
        assert_eq!(t.calls, vec![0x547DE0, 0x548540, 0x548230]);
        assert_eq!(t.state, R628Jb525State::default());

        // All seven dumps: 5AEBF4=1, 87F340/87F34C/87F354=0 (not yet opened).
        assert_eq!(u32_obs("525EB0.5AEBF4"), [1; 7]);
        assert_eq!(u32_obs("525EB0.87F340"), [0; 7]);
        assert_eq!(u32_obs("525EB0.87F34C"), [0; 7]);
        assert_eq!(u32_obs("525EB0.87F354"), [0; 7]);
    }

    #[test]
    fn r628jb_40a1a0_two_list_init() {
        assert_eq!(R628JB_40A1A0_ENTRIES, 32);
        assert_eq!(R628JB_40A1A0_ENTRY_BYTES, 12);
        let mut a = [R628Jb40Slot::default(); 32];
        let mut b = [R628Jb40Slot::default(); 32];
        let head_a = r628jb_40a1a0_init(&mut a, R628JB_40A1A0_BASE_A);
        let head_b = r628jb_40a1a0_init(&mut b, R628JB_40A1A0_BASE_B);
        assert_eq!(head_a, 0x5CC70C);
        assert_eq!(head_b, 0x5CC890);
        for i in 0..32 {
            assert_eq!(a[i].aw, 0);
            assert_eq!(a[i].bw, 0);
            assert_eq!(b[i].aw, 0);
            assert_eq!(b[i].bw, 0);
            let want_a = if i == 31 {
                0
            } else {
                0x5CC70C + (i as u32 + 1) * 12
            };
            let want_b = if i == 31 {
                0
            } else {
                0x5CC890 + (i as u32 + 1) * 12
            };
            assert_eq!(a[i].next, want_a, "entry {i}");
            assert_eq!(b[i].next, want_b, "entry {i}");
        }
        assert_eq!(a[0].next, 0x5CC718);
        assert_eq!(b[0].next, 0x5CC89C);
        assert_eq!(a[30].next, 0x5CC70C + 31 * 12);
        assert_eq!(a[31].next, 0);
        // Dump post-state: 31 links correct per table in six dumps, dialog zero.
        let mut linked = |tbl: &[R628Jb40Slot; 32], base: u32| -> u32 {
            let mut c = 0;
            for i in 0..31 {
                if tbl[i].next == base + (i as u32 + 1) * 12 {
                    c += 1;
                }
            }
            assert_eq!(tbl[31].next, 0);
            c
        };
        assert_eq!([linked(&a, 0x5CC70C), linked(&b, 0x5CC890)], [31, 31]);
        for i in 0..7 {
            let v = u32_obs("40A1A0.5CC88C");
            let w = u32_obs("40A1A0.5CCA10");
            if i == 5 {
                assert_eq!((v[i], w[i]), (0, 0));
                assert_eq!(R628JB_40A1A0_NEXT_OK[i], [0, 0]);
            } else {
                assert_eq!(v[i], R628JB_40A1A0_BASE_A);
                assert_eq!(w[i], R628JB_40A1A0_BASE_B);
                assert_eq!(R628JB_40A1A0_NEXT_OK[i], [31, 31]);
            }
        }
    }

    #[test]
    fn r628jb_445440_reset_and_alloc14() {
        assert_eq!(R628JB_445440_ZERO_DWORDS, 10);
        assert_eq!(R628JB_445440_BUFFERS.len(), 14);
        assert_eq!(
            R628JB_445440_BUFFERS
                .iter()
                .map(|b| b.1)
                .collect::<Vec<_>>(),
            vec![64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 8, 8, 64, 64]
        );
        // Buffers are contiguous and span 0x310 bytes.
        for w in R628JB_445440_BUFFERS.windows(2) {
            assert_eq!(w[0].0 + w[0].1, w[1].0);
        }
        let first = R628JB_445440_BUFFERS[0];
        let last = R628JB_445440_BUFFERS[13];
        assert_eq!(first.0, 0x661A88);
        assert_eq!(last.0 + last.1, 0x661D98);
        assert_eq!(R628JB_445440_SPAN, 0x661D98 - 0x661A88);
        let mut zero = [0xDEADBEEFu32; 10];
        let mut allocs = Vec::new();
        let total = r628jb_445440_model(&mut zero, &mut allocs);
        assert_eq!(zero, [0u32; 10]);
        assert_eq!(allocs, R628JB_445440_BUFFERS.to_vec());
        assert_eq!(total, 0x310);
        assert_eq!(total, R628JB_445440_SPAN);
        // Dump post-state of the zeroed globals (later writers set them):
        assert_eq!(R628JB_445440_OBSERVED, [8, 8, 7, 0, 1, 7, 0, 0, 1, 0]);
        assert_eq!(R628JB_445440_OBSERVED.iter().sum::<u32>(), 32);
        assert_eq!(R628JB_U32_OBS[17].1, R628JB_445440_ZERO_BASE);
    }

    #[test]
    fn r628jb_491f00_frame_phase_gate() {
        // 729284 != 0 short-circuits: optional callback then 491E60.
        let mut env = R628Jb491Env {
            d729284: true,
            callback: true,
            a2: 4,
            ..Default::default()
        };
        assert_eq!(r628jb_491f00_model(&mut env), vec!["cb", "491e60"]);
        let mut env = R628Jb491Env {
            d729284: true,
            callback: false,
            a2: 4,
            ..Default::default()
        };
        assert_eq!(r628jb_491f00_model(&mut env), vec!["491e60"]);

        // a2 == 9 skips the whole 42E0F0..4A9FD0 block and clears 7419EC.
        let mut env = R628Jb491Env {
            d729284: false,
            callback: false,
            a2: 9,
            ..Default::default()
        };
        assert_eq!(r628jb_491f00_model(&mut env), vec!["7419ec=0", "491e60"]);
        let mut env = R628Jb491Env {
            d729284: false,
            callback: true,
            a2: 9,
            ..Default::default()
        };
        assert_eq!(
            r628jb_491f00_model(&mut env),
            vec!["7419ec=0", "cb", "491e60"]
        );

        // a2 != 9, both phase predicates false: open+close the two brackets and
        // skip the two loops.
        let mut env = R628Jb491Env {
            d729284: false,
            callback: false,
            a2: 4,
            ..Default::default()
        };
        assert_eq!(
            r628jb_491f00_model(&mut env),
            vec![
                "42e0f0(21,127)",
                "4a9fe0",
                "4a9ff0",
                "4a9fd0",
                "7419ec=0",
                "491e60"
            ]
        );

        // Full active path: both 5060C0/460940 true; main loop runs once (8288C0
        // false then 460950 true then false), bit0 of 8287C0 clear -> one alt
        // iteration (4AA150 true then false).
        let mut env = R628Jb491Env {
            d729284: false,
            callback: false,
            a2: 4,
            q5060c0: vec![true, true],
            q460940: vec![true],
            q460950: vec![true, false],
            q8288c0: vec![false, false],
            q4aa150: vec![true, false],
            flag8287c0: 0,
        };
        assert_eq!(
            r628jb_491f00_model(&mut env),
            vec![
                "42e0f0(21,127)",
                "5060d0",
                "45f2b0",
                "4911e0",
                "526460",
                "4911e0",
                "538150",
                "491390",
                "538170",
                "4a9fe0",
                "526460",
                "4911e0",
                "538150",
                "491390",
                "538170",
                "4a9ff0",
                "4a9fd0",
                "7419ec=0",
                "491e60"
            ]
        );
        assert!(env.q8288c0.is_empty());
        assert!(env.q4aa150.is_empty());

        // 8287C0 bit0 set: skip the alt loop even when 4AA150 would say yes.
        let mut env = R628Jb491Env {
            d729284: false,
            callback: false,
            a2: 4,
            q5060c0: vec![true, true],
            q460940: vec![true],
            q460950: vec![true, false],
            q8288c0: vec![false, false],
            q4aa150: vec![true],
            flag8287c0: 1,
        };
        let t = r628jb_491f00_model(&mut env);
        assert_eq!(t.iter().filter(|x| **x == "526460").count(), 1);
        assert_eq!(env.q4aa150, vec![true]);

        // 5060C0 false but 460940 true: only 45F2B0 is called in the body.
        let mut env = R628Jb491Env {
            d729284: false,
            callback: false,
            a2: 4,
            q5060c0: vec![false, false],
            q460940: vec![true, true],
            q8288c0: vec![],
            q460950: vec![],
            flag8287c0: 1,
            ..Default::default()
        };
        let t = r628jb_491f00_model(&mut env);
        assert!(t.contains(&"45f2b0"));
        assert!(!t.contains(&"5060d0"));
        assert_eq!(t.iter().filter(|x| **x == "4911e0").count(), 1);

        // 8288C0 nonzero alone also drives the main loop.
        let mut env = R628Jb491Env {
            d729284: false,
            callback: false,
            a2: 4,
            q5060c0: vec![true, true],
            q460940: vec![true],
            q8288c0: vec![true, false],
            q460950: vec![false],
            q4aa150: vec![],
            flag8287c0: 1,
            ..Default::default()
        };
        let t = r628jb_491f00_model(&mut env);
        assert_eq!(t.iter().filter(|x| **x == "526460").count(), 1);

        // Dump globals: 729284=1 in six dumps (dialog 0) so the short path is the
        // captured frame state; 7419EC=0, 8288C0=0, 8287C0=8 (bit0 clear).
        assert_eq!(u32_obs("491F00.729284"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(u32_obs("491F00.7419EC"), [0; 7]);
        assert_eq!(u32_obs("491F00.8288C0"), [0; 7]);
        assert_eq!(u32_obs("491F00.8287C0"), [8; 7]);
    }

    #[test]
    fn r628jb_53d7e0_reconcile() {
        assert_eq!(R628JB_53D7E0_SLOTS, 50);
        let mut slots: [Option<u32>; 50] = [None; 50];
        slots[0] = Some(10);
        slots[1] = Some(11);
        slots[2] = Some(100); // expired (473450 == -1) -> cleared
        slots[3] = Some(200); // live
        let mut status = |h: u32| -> i32 {
            match h {
                100 => -1,
                10 | 11 | 200 => 0,
                _ => 0,
            }
        };
        let mut owner = |h: u32| -> i32 {
            match h {
                10 => 0,
                11 => 1,
                200 => 3,
                _ => -1,
            }
        };
        let live = [300u32, 400, 10, 200];
        let (changed, trace) = r628jb_53d7e0_model(&mut slots, &live, &mut status, &mut owner);
        assert!(changed);
        assert_eq!(trace, vec!["clear 2:100", "bind 2:300", "bind 4:400"]);
        assert_eq!(slots[0], Some(10));
        assert_eq!(slots[1], Some(11));
        assert_eq!(slots[2], Some(300));
        assert_eq!(slots[3], Some(200));
        assert_eq!(slots[4], Some(400));
        assert_eq!(slots[5..], [None; 45]);

        // All live/owned: nothing changes.
        let mut slots: [Option<u32>; 50] = [None; 50];
        slots[0] = Some(10);
        let mut status = |_h: u32| 0;
        let mut owner = |h: u32| if h == 10 { 0 } else { -1 };
        let (changed, trace) = r628jb_53d7e0_model(&mut slots, &[10], &mut status, &mut owner);
        assert!(!changed);
        assert!(trace.is_empty());

        // No free slot: 53D5D0 returns -1, so an unowned live handle is not bound.
        let mut slots: [Option<u32>; 50] = [None; 50];
        for (i, s) in slots.iter_mut().enumerate() {
            *s = Some(1000 + i as u32);
        }
        let mut status = |_h: u32| 0;
        let mut owner = |_h: u32| -1;
        let (changed, trace) = r628jb_53d7e0_model(&mut slots, &[77], &mut status, &mut owner);
        assert!(!changed);
        assert!(trace.is_empty());
        assert_eq!(slots[0], Some(1000));

        // flt_5BA268 observed as 1.0 in all dumps; table selectors and the two
        // 0x8B0068/0x8B0770 candidate tables have identical first six dwords.
        assert_eq!(R628JB_5BA268_F32, [1.0; 7]);
        assert_eq!(R628JB_53D7E0_TABLE_A, R628JB_53D7E0_TABLE_B);
        assert_eq!(R628JB_53D7E0_TABLE_A[0], 1);
        assert_eq!(R628JB_53D7E0_TABLE_A[1], 6);
        assert_eq!(f32::from_bits(R628JB_53D7E0_TABLE_A[2]), 1.0);
        assert_eq!(R628JB_53D7E0_TABLE_EAS, [0x8B0068, 0x8B0770]);
    }

    #[test]
    fn r628jb_4ab490_screen_path() {
        assert_eq!(R628JB_4AB490_LOGO, b"nfslogo\0");
        assert_eq!(R628JB_4AB490_SCREEN, b"screen\0");
        assert_eq!(R628JB_4AB490_FMT_FEDATA, b".\\fedata\\%s\0");
        assert_eq!(R628JB_4AB490_FMT_TWO, b"%s%s\0");
        let old = 0xAAAA_0001u32;
        let pool = "CDFILE";
        let fname = "MENU.ART";

        // "screen": no +98 clear, path = pool(11)+ptr92, word96=534620,
        // 729290 swapped, function returns the saved old 729290.
        let o = r628jb_4ab490_model(
            "screen",
            0x88,
            Some(R628Jb4abTarget::Raw("MENU.ART")),
            pool,
            old,
            0x55,
        );
        assert_eq!(o.path.as_deref(), Some("CDFILEMENU.ART"));
        assert_eq!(o.calls, vec!["4fc9d0(11)", "4922c0", "534620"]);
        assert!(!o.cleared_word98);
        assert_eq!(o.word96, 0x55);
        assert_eq!(o.ret, R628Jb4abRet::Old(old));
        assert_eq!(o.dword_729290, old);

        // "nfslogo" check runs first, then the normal path.
        let o = r628jb_4ab490_model(
            "nfslogo",
            0x88,
            Some(R628Jb4abTarget::Prefixed("MENU.ART")),
            pool,
            old,
            0x56,
        );
        assert_eq!(o.calls[0], "487110");
        assert_eq!(o.calls[1], "4922c0");
        assert_eq!(o.path.as_deref(), Some(".\\fedata\\MENU.ART"));
        assert!(o.cleared_word98);
        assert_eq!(o.word96, 0x56);
        assert_eq!(o.ret, R628Jb4abRet::Old(old));
        assert_eq!(o.dword_729290, old);

        // name containing both: logo hook then screen format.
        let o = r628jb_4ab490_model(
            "nfslogo screen",
            0x88,
            Some(R628Jb4abTarget::Raw("X")),
            pool,
            old,
            0x57,
        );
        assert_eq!(o.calls, vec!["487110", "4fc9d0(11)", "4922c0", "534620"]);
        assert_eq!(o.path.as_deref(), Some("CDFILEX"));

        // else branch with dword[+88]==0: clears +98 and returns a1, no calls.
        let o = r628jb_4ab490_model("other", 0, Some(R628Jb4abTarget::Raw("X")), pool, old, 0x58);
        assert!(o.cleared_word98);
        assert_eq!(o.ret, R628Jb4abRet::A1);
        assert!(o.calls.is_empty());
        assert!(o.path.is_none());
        assert_eq!(o.word96, 0);

        // dword[+88]!=0 but ptr92==0: only 534620, return u16 result.
        let o = r628jb_4ab490_model("other", 0x88, None, pool, old, 0x58);
        assert!(o.cleared_word98);
        assert_eq!(o.calls, vec!["534620"]);
        assert_eq!(o.ret, R628Jb4abRet::Value(0x58));
        assert_eq!(o.word96, 0x58);
        assert!(o.path.is_none());

        // ptr92 first byte !=1: "%s%s" with pool(11)+ptr92.
        let o = r628jb_4ab490_model(
            "other",
            0x88,
            Some(R628Jb4abTarget::Raw("PROFILE.DAT")),
            pool,
            old,
            0x59,
        );
        assert_eq!(o.calls, vec!["4fc9d0(11)", "4922c0", "534620"]);
        assert_eq!(o.path.as_deref(), Some("CDFILEPROFILE.DAT"));
        assert_eq!(o.ret, R628Jb4abRet::Old(old));

        // Dump pre-state: 729290 nonzero only in the dialog dump (0x321F640?).
        let v = u32_obs("4AB490.729290");
        assert_eq!(v[0], 0);
        assert_eq!(v[5], 52549440);
        assert_eq!(v[6], 0);
    }

    #[test]
    fn r628jb_4438e0_tuning_keys() {
        assert_eq!(R628JB_4438E0_KEYS.len(), 7);
        let keys = [
            &b"CE_ENGINETUNE\0"[..],
            &b"CE_BRAKEBAL\0"[..],
            &b"CE_STEERINGSPD\0"[..],
            &b"CE_BGRRATS\0"[..],
            &b"CE_SUSPENSION\0"[..],
            &b"CE_AERODYN\0"[..],
            &b"CE_TIRES\0"[..],
        ];
        let eas = [
            0x592F1B, 0x592F29, 0x592F35, 0x592F44, 0x592F4F, 0x592F5D, 0x592F68,
        ];
        let handlers = [
            0x00442F80u32,
            0x00443010,
            0x004430A0,
            0x00443130,
            0x004431C0,
            0x00443250,
            0x004432E0,
        ];
        for (i, k) in R628JB_4438E0_KEYS.iter().enumerate() {
            assert_eq!(k.key, keys[i], "key {i}");
            assert_eq!(k.ea, eas[i], "key ea {i}");
            assert_eq!(k.handler, handlers[i], "handler {i}");
        }
        // All present: handlers in key order, then 443370 / 4435C0, return 0.
        let mut trace = Vec::new();
        let r = r628jb_4438e0_model([true; 7], &mut trace);
        assert_eq!(r, 0);
        let mut want = handlers.to_vec();
        want.extend_from_slice(&R628JB_4438E0_FINAL_HANDLERS);
        assert_eq!(trace, want);

        // Only keys 0,3,6 present: skipped keys contribute no handler call.
        let mut trace = Vec::new();
        let r = r628jb_4438e0_model([true, false, false, true, false, false, true], &mut trace);
        assert_eq!(r, 0);
        assert_eq!(
            trace,
            vec![0x00442F80, 0x00443130, 0x004432E0, 0x00443370, 0x004435C0]
        );

        // None present: still finalise with 443370 + 4435C0.
        let mut trace = Vec::new();
        let r = r628jb_4438e0_model([false; 7], &mut trace);
        assert_eq!(r, 0);
        assert_eq!(trace, vec![0x00443370, 0x004435C0]);

        // Every key string was read from all seven dumps at its EA (7/7 mapped).
        assert_eq!(R628JB_4438E0_FINAL_HANDLERS, [0x443370, 0x4435C0]);
    }

    #[test]
    fn r628jb_514e50_lobby_bindings() {
        assert_eq!(R628JB_514E50_KEYS.len(), 3);
        assert_eq!(R628JB_514E50_KEYS[0].key, b"escape\0");
        assert_eq!(R628JB_514E50_KEYS[1].key, b"join\0");
        assert_eq!(R628JB_514E50_KEYS[2].key, b"shiftme\0");
        assert_eq!(R628JB_514E50_KEYS[0].ea, 0x59E6AF);
        assert_eq!(R628JB_514E50_KEYS[1].ea, 0x59E6B6);
        assert_eq!(R628JB_514E50_KEYS[2].ea, 0x59E6BB);
        assert_eq!(R628JB_514E50_LOBBY_KEY_EA, 0x59E6C3);
        let mut nodes = [R628Jb514Node {
            present: true,
            ..Default::default()
        }; 4];
        let out = r628jb_514e50_model(&mut nodes, 0x4444);
        assert_eq!(nodes[0].f84, 0x5150F0);
        assert_eq!(nodes[1].f84, 0x515140);
        assert_eq!(nodes[2].f58, 0x530080);
        assert_eq!(nodes[3].fac, 0x8526B8);
        assert_eq!(nodes[3].fa4, 0x515390);
        assert_eq!(nodes[3].fa8, 0x515140);
        assert_eq!(nodes[3].f58, 0); // shiftme only writes node 2
        assert_eq!(
            out,
            R628Jb514Outcome {
                dword_8526bc: 0x4444,
                dword_7c4bec: 4,
                dword_826518: 3,
                result: 0
            }
        );
        // All nodes absent: no field writes, globals still set by the tail.
        let mut nodes = [R628Jb514Node::default(); 4];
        let out = r628jb_514e50_model(&mut nodes, 0x5555);
        for n in nodes.iter() {
            assert_eq!(*n, R628Jb514Node::default());
        }
        assert_eq!(out.dword_8526bc, 0x5555);
        assert_eq!(out.dword_7c4bec, 4);
        assert_eq!(out.dword_826518, 3);
        assert_eq!(out.result, 0);
        // Only lobbylist present: writes its three fields only.
        let mut nodes = [R628Jb514Node::default(); 4];
        nodes[3].present = true;
        let _ = r628jb_514e50_model(&mut nodes, 0x6666);
        assert_eq!(nodes[0].f84, 0);
        assert_eq!(nodes[3].fac, 0x8526B8);
        // Dump pre-state: the four globals are zero before this initialiser.
        assert_eq!(u32_obs("514E50.8526BC"), [0; 7]);
        assert_eq!(u32_obs("514E50.7C4BEC"), [0; 7]);
        assert_eq!(u32_obs("514E50.826518"), [0; 7]);
        assert_eq!(R628JB_514E50_ALLOC_SIZE, 4500);
        assert_eq!(R628JB_514E50_ALLOC_FLAGS, 0x10);
    }
}
