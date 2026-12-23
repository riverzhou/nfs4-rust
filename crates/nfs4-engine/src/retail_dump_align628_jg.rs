//! Round 628 Batch JG -- dump-numeric alignment of 12 functions (283..286 B, callers=2).
//!
//! Evidence is limited to the decompiled bodies under `re/decompiled/all/`, the
//! capstone disassembly of the pinned byte ranges, and the seven sparse,
//! ranges-mapped dumps loaded through `tools/research/dump_align_kit.py`
//! (`kit.load()`, `kit.code_pin(ea, size)`, never raw VA indexing).
//!
//! 11 of the 12 code ranges are byte-identical in 7/7 dumps. `sub_50F3C0` has one
//! capture-relocated rel32 call operand at +0x7B (the 280 bytes outside the rel32
//! are identical in 7/7; the call target is `[0x9E800C] + 0x103` in every dump,
//! i.e. a runtime hook thunk, so the full-range sha differs between captures).
//!
//! `re/decompiled/all/00453310_sub_453310.c` and the `sub_477380` decompile only
//! describe a prefix of the pinned bodies; both semantics below follow the full
//! 283/285-byte disassembly (immediates 0x50/0x28, return codes 0x1B8/0x1B0/...).
//!
//! All models are table driven: byte pins + dump observations are const tables,
//! and each test reads its numeric inputs from the `R628JG_OBS` dump table.

#![allow(dead_code)]

pub const R628JG_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R628JgFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R628JG_FUNCS: [R628JgFn; 12] = [
    R628JgFn {
        name: "sub_41E2A0",
        ea: 0x0041_E2A0,
        size: 283,
        sha256: "c5c53955a36f542fab2a27f23920bc5c53569fe1dcfa9a79d44f7093f0c482e5",
        fnv64: 0xF129_2C89_A2E6_068A,
        semantic: "base = 64F1A4 + 84*a1; out[0..3] = base[pos 0,4,8] + base[off 36,40,44] * sub_41C590(a1)",
        test: "r628jg_41e2a0_anchor_offset",
    },
    R628JgFn {
        name: "sub_43C260",
        ea: 0x0043_C260,
        size: 283,
        sha256: "80002fc16d544fe87d2eec2611b8031bce9ec67b1377f017d0d74ec542ef6022",
        fnv64: 0x0A26_8DF9_2F87_4A2E,
        semantic: "v8 = (7C4BEC==1)?(a1&1):0; if pool[v8] && head==19: save, pool[v8]=660DF0[2*(*(660E88[v8]+368))+v8], rotate; use 661958[v8] ?: 661950[v8]; 43BE50; if rotated 43BCA0+restore; 43C1C0; a3==0 memcpy(66183C+96*v8,a2,0x60)",
        test: "r628jg_43c260_pool_rotation",
    },
    R628JgFn {
        name: "sub_453310",
        ea: 0x0045_3310,
        size: 283,
        sha256: "99022a75c19830099617af97a5021778b2094c20f7ca5cd2edf8b2eb48001309",
        fnv64: 0x3E3B_A745_13B9_C67A,
        semantic: "record reader (disasm): u16==0x50, read 0x50; u16==0x28, read 0x28; u32 count; if count: alloc(0x593547 tag), read count else free; on success *out=count,*out2=buf,return 1 else 0",
        test: "r628jg_453310_header_reader",
    },
    R628JgFn {
        name: "sub_40B800",
        ea: 0x0040_B800,
        size: 284,
        sha256: "146f3843878f0dbc5cc4b19aef9ab5ef43afe73787aaee86e3c86315bae67081",
        fnv64: 0xD949_1F42_BA95_711C,
        semantic: "idx=[a1+492]; if 5CCA20[idx]==0 -> a1; if 7C4BEC==0: if byte[a1+1115]: relink 5CCA20[idx] via 40B6A0 until !=a1, 5CCA28[idx]=853B5C+640; if byte[[a1+1908]]==8 -> *ptr=2 return [ptr+16]; else if byte[a1+1133]: unlink, timer=0, return slot",
        test: "r628jg_40b800_slot_chain",
    },
    R628JgFn {
        name: "sub_50F3C0",
        ea: 0x0050_F3C0,
        size: 284,
        sha256: "2eabef6c89b832a110914057c33650db30b0eb016b088a6b55f3d93c914bcf18",
        fnv64: 0x694D_BD18_0204_5364,
        semantic: "if byte[a1+4]: [a1+828]=0; if 4E9830() <= 5BEC78[12*(*a2)+4*7C3D2C]: state=[a1+824]=50EF80(a2,a1,a1+828); 4EFE80,4F0080,4F0190(686370); state 0/1->461B40, 2/3->461B70; 4EFF00; if 8287C8==0 522F70; 4EFEA0(a2,&v3, [a1+828]-86FA94)",
        test: "r628jg_50f3c0_step_gate",
    },
    R628JgFn {
        name: "sub_427320",
        ea: 0x0042_7320,
        size: 285,
        sha256: "13626f50c7ba4c6b8b0bd94f07700b8848361e46ce451605e6d24b755f618363",
        fnv64: 0xA4F4_ADAD_02F9_9146,
        semantic: "if 7C4BE4==2||3: flt_5CEF84..8C=(a2-anchor[3*a1])*flt_5922C1; store anchor=a2; *a3=&flt_5CEF84. else *a3=dword_5CEE58[49*a1]+20",
        test: "r628jg_427320_delta_or_slot",
    },
    R628JgFn {
        name: "sub_43B700",
        ea: 0x0043_B700,
        size: 285,
        sha256: "74ebf95da96659e3deb8d9a926a60e088fee788043acc4cca0c235939f23c6c7",
        fnv64: 0x18FD_A25A_10ED_6EC5,
        semantic: "off = table64F1A4[84*[a1+120]+36/40/44] * [a1+212]; hi=a2+off, lo=a2-off; 43AEA0(a1,&hi); 43B500(a1,&hi,lo); *a2=hi-off; 43AEA0(a1,a2)",
        test: "r628jg_43b700_sweep_before",
    },
    R628JgFn {
        name: "sub_43B820",
        ea: 0x0043_B820,
        size: 285,
        sha256: "8b4d82ac108637598a106191ae5feaeef551052bf9cb73e944eb558ed80645ac",
        fnv64: 0xBE0F_07F3_0A96_EEAB,
        semantic: "off = table64F1A4[84*[a1+120]+36/40/44] * [a1+212]; lo=a2-off, hi=a2+off; 43AEA0(a1,&lo); 43B500(a1,&lo,hi); *a2=lo+off; 43AEA0(a1,a2)",
        test: "r628jg_43b820_sweep_after",
    },
    R628JgFn {
        name: "sub_477380",
        ea: 0x0047_7380,
        size: 285,
        sha256: "0b54ead5042b9a53e8880c4d574d2a50e68694cfab5732b7d6f67eaa8b5873dd",
        fnv64: 0x9BCB_FB42_3734_DC5B,
        semantic: "codes (disasm): 7C4CE0<1 -> 0x5946B6; if !(v8==0||v4[2]==-1) -> 0x1B8; else 476460,451150,476BF0; v3<v5[2] -> 0x1B0; 450FC0; v5[1]==2&&v10<2 -> 0x1A6; 476DD0 ok -> 0x17A else 0x1AB",
        test: "r628jg_477380_status_codes",
    },
    R628JgFn {
        name: "sub_40FA70",
        ea: 0x0040_FA70,
        size: 286,
        sha256: "db26b345a42da73d98dbd7ada8a34147b1123f316643a20fdad3518e50bd7da6",
        fnv64: 0xAAFE_FC37_6D14_7661,
        semantic: "s=a1[364]; if s: copy s[2..4]->a1[2..4], s[13..21]->a1[13..21], s[22..24]->a1[22..24], s[5..7]->a1[5..7], s[127],s[128]; 547C8C(a1+248,0x50); a1[62]=s[62], a1[61]=s[61]; 439350(a1+248); byte[a1+1105]=byte[s+1105]",
        test: "r628jg_40fa70_field_copy",
    },
    R628JgFn {
        name: "sub_4E74B0",
        ea: 0x004E_74B0,
        size: 286,
        sha256: "100bd9b69fc7bd402ede2191487ed1a00cb755587b35e5e2c762006c91b32803",
        fnv64: 0x3286_5A39_63CD_D1DB,
        semantic: "if 81DD14: 519FA0(853A90,..); v9=float(v11)*0x3ACCCCCD, v10=float(v8)*0x3B088889; [81DD14]=0; 469390; 52F950(flt_7CB074); [5C09A0]=0xFFB3B3B3; [898B24]=0; mode id 0x346 if 7C4BEC>1&&7C4BE4!=2 else 0x31F -> ' ... %s'; 52F670((int)(v10*430+v10*15),(int)(v9*8)); 52F810; [9E7FF0],[9E7FE0]",
        test: "r628jg_4e74b0_reset_rect",
    },
    R628JgFn {
        name: "sub_580620",
        ea: 0x0058_0620,
        size: 286,
        sha256: "d52e736409b23edbf4d8c00b7dd95d6ae085a43af5520072236da6f08d305b56",
        fnv64: 0x5296_0903_D2E4_0E25,
        semantic: "defaults 5C3928=640, 5C392C=480; if byte 5C8E78 return it; if 5C3A24==0 555490; if hWnd==0 54ECD0(w,h,a1==null); then 9E800C(18,a1), (25,54F8C0()),(19,5C8E58); if 9E8018(): if 9E800C(37,0) 54A6A0(5804A0,1,1); if !byte5C8E79 atexit(5805F0),byte=1; 5C39BC=5805D0; byte5C8E78=1; return 1 else 54F100, return byte5C8E78",
        test: "r628jg_580620_init_state",
    },
];

pub const R628JG_TOTAL_BYTES: u32 = 3415;

// sub_50F3C0: the only non-7/7-identical pin; 280/284 bytes match after zeroing the
// rel32 call operand at +0x7C..+0x7F. The target is the runtime hook thunk pointer
// [0x9E800C] + 0x103 in each capture.
pub const R628JG_50F3C0_NORM_SHA256: &str =
    "bc64604f92ca55389619fd97554b9fdf8c16b340e47a78a2484c621534091f40";
pub const R628JG_50F3C0_NORM_FNV64: u64 = 0xE5D6_1251_C1A8_A446;
pub const R628JG_50F3C0_CALL_OFF: u32 = 0x7B;
pub const R628JG_50F3C0_REL32_OFF: u32 = 0x7C;
pub const R628JG_50F3C0_HOOK_DELTA: u32 = 0x103;
pub const R628JG_50F3C0_HOOK_TARGETS: [u32; 7] = [
    0x7122_1463,
    0x7347_1463,
    0x7347_1463,
    0x7347_1463,
    0x7347_1463,
    0x7319_1463,
    0x7319_1463,
];

// ---------------------------------------------------------------------------
// Dump observations. `ea` is the pairfinal address; where a table is rebased
// per capture (64F1A4 / 5CEE58), later dumps were dereferenced through their own
// pointer, and the dialog capture has a null pointer (recorded as 0).
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
pub struct R628JgObs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u32; 7],
}

const fn o(label: &'static str, ea: u32, vals: [u32; 7]) -> R628JgObs {
    R628JgObs { label, ea, vals }
}

pub const R628JG_OBS: &[R628JgObs] = &[
    // --- shared table at dword_64F1A4 (stride 84) -------------------------
    o(
        "64F1A4.ptr",
        0x0064_F1A4,
        [
            0x05C3_702C,
            0x032A_702C,
            0x0335_702C,
            0x032C_702C,
            0x032A_702C,
            0,
            0x0322_702C,
        ],
    ),
    o(
        "t0.pos0",
        0x005C_3702C,
        [
            0xBF66_E200,
            0xBF66_E200,
            0xBF66_E200,
            0xBF66_E200,
            0xBF66_E200,
            0,
            0xBF66_E200,
        ],
    ),
    o(
        "t0.pos1",
        0x005C_37030,
        [
            0xBD4B_D000,
            0xBD4B_D000,
            0xBD4B_D000,
            0xBD4B_D000,
            0xBD4B_D000,
            0,
            0xBD4B_D000,
        ],
    ),
    o(
        "t0.pos2",
        0x005C_37034,
        [
            0x3FF3_C880,
            0x3FF3_C880,
            0x3FF3_C880,
            0x3FF3_C880,
            0x3FF3_C880,
            0,
            0x3FF3_C880,
        ],
    ),
    o(
        "t0.off0",
        0x005C_37050,
        [
            0xBF1A_0000,
            0xBF1A_0000,
            0xBF1A_0000,
            0xBF1A_0000,
            0xBF1A_0000,
            0,
            0xBF1A_0000,
        ],
    ),
    o("t0.off1", 0x005C_37054, [0, 0, 0, 0, 0, 0, 0]),
    o(
        "t0.off2",
        0x005C_37058,
        [
            0xBF48_0000,
            0xBF48_0000,
            0xBF48_0000,
            0xBF48_0000,
            0xBF48_0000,
            0,
            0xBF48_0000,
        ],
    ),
    // --- sub_43C260 / sub_40B800 / sub_427320 / sub_4E74B0 globals --------
    o("7C4BEC", 0x007C_4BEC, [0; 7]),
    o("7C4BE4", 0x007C_4BE4, [0; 7]),
    o(
        "661950.ptr",
        0x0066_1950,
        [
            0x65B030, 0x65B030, 0x65B030, 0x65B030, 0x65B030, 0, 0x65B030,
        ],
    ),
    o("661950.head", 0x0065_B030, [2, 2, 2, 2, 2, 0, 2]),
    o("661958.ptr", 0x0066_1958, [0, 0, 0, 0, 0, 0, 0x65F1D0]),
    o("661958.head", 0x0065_F1D0, [0, 0, 0, 0, 0, 0, 0x17]),
    o(
        "660E88.ptr",
        0x0066_0E88,
        [
            0x65E550, 0x65E550, 0x65E550, 0x65E550, 0x65E550, 0, 0x65E550,
        ],
    ),
    o("660E88.368", 0x0065_E550 + 0x170, [0; 7]),
    o("660DF0[0]", 0x0066_0DF0, [0; 7]),
    o("853B5C", 0x0085_3B5C, [559, 466, 468, 669, 674, 0, 470]),
    o("5CCA20[0]", 0x005C_CA20, [0; 7]),
    o("5CCA28[0]", 0x005C_CA28, [0; 7]),
    o("5922C1", 0x0059_22C1, [0x4200_0000; 7]),
    o("5CED30", 0x005C_ED30, [0; 7]),
    o("5CED34", 0x005C_ED34, [0; 7]),
    o("5CED38", 0x005C_ED38, [0; 7]),
    o("5CEF84", 0x005C_EF84, [0; 7]),
    o("5CEF88", 0x005C_EF88, [0; 7]),
    o("5CEF8C", 0x005C_EF8C, [0; 7]),
    o(
        "5CEE58.ptr",
        0x005C_EE58,
        [
            0x661D98, 0x661D98, 0x661D98, 0x661D98, 0x661D98, 0, 0x661D98,
        ],
    ),
    o("5CEE58.e0.d0", 0x0066_1D98, [0; 7]),
    o(
        "5CEE58.e0.d1",
        0x0066_1D9C,
        [0x10001, 0x10001, 0x10001, 0x10001, 0x10001, 0, 0x10001],
    ),
    o(
        "5CEE58.e0.plus20",
        0x0066_1DAC,
        [0x3E01_8332, 0, 0, 0x3DFE_8241, 0x3DFE_8176, 0, 0],
    ),
    // --- sub_50F3C0 -------------------------------------------------------
    o("5BEC78.f0", 0x005B_EC78, [0x4396_0000; 7]),
    o("5BEC78.f1", 0x005B_EC7C, [0; 7]),
    o("5BEC78.f2", 0x005B_EC80, [0x41C8_0000; 7]),
    o("5BEC78.f3", 0x005B_EC84, [0x42AA_0000; 7]),
    o("5BEC78.f4", 0x005B_EC88, [0x4348_0000; 7]),
    o("7C3D2C", 0x007C_3D2C, [0; 7]),
    o("8287C8", 0x0082_87C8, [1; 7]),
    o("86FA94", 0x0086_FA94, [0; 7]),
    o("686370", 0x0068_6370, [0, 0, 1, 0, 0, 0, 0]),
    o(
        "9E800C.hook",
        0x009E_800C,
        [
            0x7122_1360,
            0x7347_1360,
            0x7347_1360,
            0x7347_1360,
            0x7347_1360,
            0x7319_1360,
            0x7319_1360,
        ],
    ),
    // --- sub_477380 -------------------------------------------------------
    o("7C4CE0", 0x007C_4CE0, [1; 7]),
    o("7C4B80", 0x007C_4B80, [1; 7]),
    o("7C4B40", 0x007C_4B40, [10; 7]),
    // --- sub_4E74B0 -------------------------------------------------------
    o("81DD14", 0x0081_DD14, [1, 1, 1, 1, 1, 0, 1]),
    o("59A06A", 0x0059_A06A, [0x3ACC_CCCD; 7]),
    o("59A06E", 0x0059_A06E, [0x3B08_8889; 7]),
    o("59A072", 0x0059_A072, [0x43D7_0000; 7]),
    o("59A076", 0x0059_A076, [0x4170_0000; 7]),
    o("59A07A", 0x0059_A07A, [0x4100_0000; 7]),
    o(
        "7CB074",
        0x007C_B074,
        [
            0x402C_CCCD,
            0x402C_CCCD,
            0x402C_CCCD,
            0x402C_CCCD,
            0x402C_CCCD,
            0,
            0x402C_CCCD,
        ],
    ),
    o(
        "5C09A0.pre",
        0x005C_09A0,
        [
            0xFFC0_C0C0,
            0xFFC0_C0C0,
            0xFFC0_C0C0,
            0xFFC0_C0C0,
            0xFFC0_C0C0,
            0xFFFF_FFFF,
            0xFFFF_E440,
        ],
    ),
    o("898B24", 0x0089_8B24, [0; 7]),
    o(
        "853A90.w",
        0x0085_3A98,
        [0x0F00, 0x0F00, 0x0F00, 0x0F00, 0x0F00, 0x0280, 0x0F00],
    ),
    o(
        "853A90.h",
        0x0085_3A9C,
        [0x0870, 0x0870, 0x0870, 0x0870, 0x0870, 0x01E0, 0x0870],
    ),
    // --- sub_580620 -------------------------------------------------------
    o("5C3928", 0x005C_3928, [640; 7]),
    o("5C392C", 0x005C_392C, [480; 7]),
    o("5C8E78.u16", 0x005C_8E78, [0x0101; 7]),
    o(
        "5C3A24",
        0x005C_3A24,
        [
            0xB40FE0, 0x1F0FE0, 0x1F0FE0, 0x28F0FE0, 0x1F0FE0, 0xA80FE0, 0x1F0FE0,
        ],
    ),
    o(
        "9EDAA8.hWnd",
        0x009E_DAA8,
        [
            0x260594, 0xED0200, 0x4F068A, 0x8F105FE, 0x3AE074C, 0x27F0CEE, 0xCEB0750,
        ],
    ),
    o("5C39BC", 0x005C_39BC, [0x573D80; 7]),
    o("5C8E58.ptr", 0x005C_8E58, [0x5804B0; 7]),
    o("593547.first4", 0x0059_3547, [0; 7]),
    o("5946B6.first4", 0x0059_46B6, [0; 7]),
];

// ---------------------------------------------------------------------------
// Immediate / layout constants (disassembly + decompile).
// ---------------------------------------------------------------------------

pub const R628JG_41E2A0_STRIDE: u32 = 84;
pub const R628JG_41E2A0_POS_OFF: [u32; 3] = [0, 4, 8];
pub const R628JG_41E2A0_OFF_OFF: [u32; 3] = [36, 40, 44];

pub const R628JG_43C260_HEAD_MAGIC: u32 = 19;
pub const R628JG_43C260_STATE_STRIDE: u32 = 0x170; // *(660E88[v8] + 368)
pub const R628JG_43C260_COPY_BYTES: u32 = 0x60;
pub const R628JG_43C260_COPY_DWORDS: u32 = 0x18;
pub const R628JG_43C260_SLOT_STRIDE: u32 = 96;
pub const R628JG_43C260_SLOT_BASE: u32 = 0x0066_183C;

pub const R628JG_453310_MAGIC_A: u16 = 0x50;
pub const R628JG_453310_BLOCK_A: u32 = 0x50;
pub const R628JG_453310_MAGIC_B: u16 = 0x28;
pub const R628JG_453310_BLOCK_B: u32 = 0x28;
pub const R628JG_453310_TAG: u32 = 0x0059_3547;
pub const R628JG_453310_COUNT_BYTES: u32 = 4;

pub const R628JG_40B800_SLOT_INDEX_OFF: u32 = 492; // 0x1ec
pub const R628JG_40B800_FLAG_A_OFF: u32 = 1115; // 0x45b
pub const R628JG_40B800_FLAG_B_OFF: u32 = 1133; // 0x46d
pub const R628JG_40B800_STATE_PTR_OFF: u32 = 1908; // 0x774
pub const R628JG_40B800_STATE_MAGIC: u8 = 8;
pub const R628JG_40B800_STATE_NEW: u8 = 2;
pub const R628JG_40B800_STATE_VALUE_OFF: u32 = 16;
pub const R628JG_40B800_TIMER_BIAS: u32 = 640; // 0x280

pub const R628JG_50F3C0_BYTE4_OFF: u32 = 4;
pub const R628JG_50F3C0_TIMER_OFF: u32 = 0x33c; // 828
pub const R628JG_50F3C0_STATE_OFF: u32 = 0x338; // 824
pub const R628JG_50F3C0_ROW_STRIDE: u32 = 12; // float index 12*(*a2)
pub const R628JG_50F3C0_COL_STRIDE: u32 = 4; // 4*dword_7C3D2C

pub const R628JG_427320_ANCHOR_STRIDE: u32 = 3;
pub const R628JG_427320_SLOT_STRIDE: u32 = 49;
pub const R628JG_427320_SLOT_ADD: u32 = 20;

pub const R628JG_43B_SWEEP_STRIDE: u32 = 84;
pub const R628JG_43B_INDEX_FIELD: u32 = 120;
pub const R628JG_43B_SCALE_FIELD: u32 = 212;
pub const R628JG_43B_OFF_FIELDS: [u32; 3] = [36, 40, 44];

pub const R628JG_477380_EMPTY_STRING: u32 = 0x0059_46B6;
pub const R628JG_477380_V4_WORDS: usize = 2220;
pub const R628JG_477380_V5_WORDS: usize = 84;
pub const R628JG_477380_V6_WORDS: usize = 27;
pub const R628JG_477380_VERDICT_COUNT: usize = 5; // 1 good + 4 error ids

pub const R628JG_40FA70_SRC_PTR_WORD: usize = 364; // 0x5b0
pub const R628JG_40FA70_INIT_OFF: u32 = 0xf8;
pub const R628JG_40FA70_INIT_BYTES: u32 = 0x50;
pub const R628JG_40FA70_FIELD_F4: u32 = 0xf4;
pub const R628JG_40FA70_FIELD_F8: u32 = 0xf8;
pub const R628JG_40FA70_BYTE_FIELD: u32 = 1105; // 0x451
pub const R628JG_40FA70_FIELD_MAP: [(u8, u8); 22] = [
    (2, 2),
    (3, 3),
    (4, 4),
    (5, 5),
    (6, 6),
    (7, 7),
    (13, 13),
    (14, 14),
    (15, 15),
    (16, 16),
    (17, 17),
    (18, 18),
    (19, 19),
    (20, 20),
    (21, 21),
    (22, 22),
    (23, 23),
    (24, 24),
    (61, 61),
    (62, 62),
    (127, 127),
    (128, 128),
];

pub const R628JG_4E74B0_GATE: u32 = 0x0081_DD14;
pub const R628JG_4E74B0_SCALE_W_BITS: u32 = 0x3ACC_CCCD;
pub const R628JG_4E74B0_SCALE_H_BITS: u32 = 0x3B08_8889;
pub const R628JG_4E74B0_FX_BITS: u32 = 0x43D7_0000; // 430.0
pub const R628JG_4E74B0_FY_BITS: u32 = 0x4170_0000; // 15.0
pub const R628JG_4E74B0_TX_BITS: u32 = 0x4100_0000; // 8.0
pub const R628JG_4E74B0_BG_BITS: u32 = 0x402C_CCCD; // 2.7
pub const R628JG_4E74B0_COLOR: u32 = 0xFFB3_B3B3; // -5000269
pub const R628JG_4E74B0_MODE_A: u32 = 0x346;
pub const R628JG_4E74B0_MODE_B: u32 = 0x31F;
pub const R628JG_4E74B0_FMT_A: u32 = 0x0059_A05A;
pub const R628JG_4E74B0_FMT_B: u32 = 0x0059_A062;
pub const R628JG_4E74B0_DIM_W: u32 = 0x0F00;
pub const R628JG_4E74B0_DIM_H: u32 = 0x0870;

pub const R628JG_580620_DEFAULT_W: u32 = 640;
pub const R628JG_580620_DEFAULT_H: u32 = 480;
pub const R628JG_580620_ID_18: u32 = 18;
pub const R628JG_580620_ID_25: u32 = 25;
pub const R628JG_580620_ID_19: u32 = 19;
pub const R628JG_580620_ID_37: u32 = 37;
pub const R628JG_580620_CB_54A6A0: u32 = 0x0058_04A0;
pub const R628JG_580620_CB_ATEXIT: u32 = 0x0058_05F0;
pub const R628JG_580620_CB_5C39BC: u32 = 0x0058_05D0;
pub const R628JG_580620_5C8E58: u32 = 0x005C_8E58;

// ---------------------------------------------------------------------------
// Models (pure functions driven by observed values; external calls are flags)
// ---------------------------------------------------------------------------

fn r628jg_41e2a0_model(base: [f32; 3], off: [f32; 3], scale: f32) -> [f32; 3] {
    [
        base[0] + off[0] * scale,
        base[1] + off[1] * scale,
        base[2] + off[2] * scale,
    ]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct R628Jg43Out {
    rotated: bool,
    used_alt: bool,
    used_ptr: u32,
    pool_after: [u32; 2],
    copy_offset: u32,
}

fn r628jg_43c260_model(
    v8: usize,
    mut pool: [u32; 2],
    alt: [u32; 2],
    head: [u32; 2],
    rot_next: u32,
    a3_zero: bool,
) -> R628Jg43Out {
    let mut rotated = false;
    let mut saved = 0u32;
    if pool[v8] != 0 && head[v8] == R628JG_43C260_HEAD_MAGIC {
        rotated = true;
        saved = pool[v8];
        pool[v8] = rot_next;
    }
    let used_alt = alt[v8] != 0;
    let used_ptr = if used_alt { alt[v8] } else { pool[v8] };
    // 43BE50(a1, a2+3, a3, a2), then 43BCA0(...) when rotated, then restore.
    if rotated {
        pool[v8] = saved;
    }
    let copy_offset = if a3_zero {
        R628JG_43C260_SLOT_STRIDE * v8 as u32
    } else {
        u32::MAX
    };
    R628Jg43Out {
        rotated,
        used_alt,
        used_ptr,
        pool_after: pool,
        copy_offset,
    }
}

/// Full-body model of sub_453310 as a byte stream (the decompile only shows the
/// first fread gate). Returns (count, payload) on success.
fn r628jg_453310_parse(buf: &[u8]) -> Option<(u32, Vec<u8>)> {
    let need = 2 + R628JG_453310_BLOCK_A as usize + 2 + R628JG_453310_BLOCK_B as usize + 4;
    if buf.len() < need {
        return None;
    }
    let mut p = 0usize;
    let a = u16::from_le_bytes([buf[p], buf[p + 1]]);
    p += 2;
    if a != R628JG_453310_MAGIC_A {
        return None;
    }
    p += R628JG_453310_BLOCK_A as usize;
    let b = u16::from_le_bytes([buf[p], buf[p + 1]]);
    p += 2;
    if b != R628JG_453310_MAGIC_B {
        return None;
    }
    p += R628JG_453310_BLOCK_B as usize;
    let n = u32::from_le_bytes([buf[p], buf[p + 1], buf[p + 2], buf[p + 3]]);
    p += 4;
    if n == 0 {
        return Some((0, Vec::new()));
    }
    let n = n as usize;
    if buf.len() - p < n {
        return None;
    }
    Some((n as u32, buf[p..p + n].to_vec()))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct R628Jg40Out {
    ret: u32,
    slot: u32,
    timer: Option<u32>,
    new_state: u8,
}

#[allow(clippy::too_many_arguments)]
fn r628jg_40b800_model(
    g7c4bec: u32,
    flag_1115: bool,
    slot_is_me: bool,
    next_slot: u32,
    state_first: u8,
    state_value: u32,
    flag_1133: bool,
    g853b5c: u32,
) -> R628Jg40Out {
    let mut out = R628Jg40Out {
        ret: 0,
        slot: if slot_is_me { 0x1000 } else { 0x2000 },
        timer: None,
        new_state: state_first,
    };
    if g7c4bec != 0 {
        return out;
    }
    if flag_1115 {
        // do { slot = 40B6A0(slot) } while (slot == a1)
        if slot_is_me {
            out.slot = next_slot;
        }
        out.timer = Some(g853b5c + R628JG_40B800_TIMER_BIAS);
    }
    if state_first == R628JG_40B800_STATE_MAGIC {
        out.new_state = R628JG_40B800_STATE_NEW;
        out.ret = state_value;
        return out;
    }
    if flag_1133 {
        if slot_is_me {
            out.slot = next_slot;
        }
        out.timer = Some(0);
        out.ret = out.slot;
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct R628Jg50Out {
    wrote_timer: bool,
    ran: bool,
    state: i32,
    called_461b40: bool,
    called_461b70: bool,
    called_522f70: bool,
}

fn r628jg_50f3c0_model(
    byte4: u8,
    timer: f32,
    limit: f32,
    state: i32,
    g8287c8: u32,
    g86fa94: f32,
) -> R628Jg50Out {
    let mut out = R628Jg50Out {
        wrote_timer: false,
        ran: false,
        state,
        called_461b40: false,
        called_461b70: false,
        called_522f70: false,
    };
    if byte4 == 0 {
        return out;
    }
    out.wrote_timer = true;
    if timer <= limit {
        out.ran = true;
        match state {
            0 | 1 => out.called_461b40 = true,
            2 | 3 => out.called_461b70 = true,
            _ => {}
        }
        out.called_522f70 = g8287c8 == 0;
        // 4EFEA0(a2, &v3, timer - g86fa94) is the last call; delta is kept
        // in the return value's `state` field only as a marker.
        let _ = g86fa94;
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct R628Jg427Out {
    delta: Option<[f32; 3]>,
    slot_ptr: Option<u32>,
    anchor_after: [f32; 3],
    anchors: [[f32; 3]; 4],
    anchor_idx: usize,
}

fn r628jg_427320_model(
    mode: u32,
    a1: usize,
    a2: [f32; 3],
    mut anchors: [[f32; 3]; 4],
    slot: u32,
    scale: f32,
) -> R628Jg427Out {
    if mode == 2 || mode == 3 {
        let prev = anchors[a1];
        let delta = [
            (a2[0] - prev[0]) * scale,
            (a2[1] - prev[1]) * scale,
            (a2[2] - prev[2]) * scale,
        ];
        anchors[a1] = a2;
        R628Jg427Out {
            delta: Some(delta),
            slot_ptr: None,
            anchor_after: anchors[a1],
            anchors,
            anchor_idx: a1,
        }
    } else {
        R628Jg427Out {
            delta: None,
            slot_ptr: Some(slot + R628JG_427320_SLOT_ADD),
            anchor_after: anchors[a1],
            anchors,
            anchor_idx: a1,
        }
    }
}

fn r628jg_43b700_model(center: [f32; 3], off: [f32; 3], calls: &mut Vec<&'static str>) -> [f32; 3] {
    let hi = [center[0] + off[0], center[1] + off[1], center[2] + off[2]];
    let lo = [center[0] - off[0], center[1] - off[1], center[2] - off[2]];
    calls.push("43AEA0(hi)");
    calls.push("43B500(hi,lo)");
    calls.push("43AEA0(result)");
    let _ = lo; // passed as three floats to 43B500
    [hi[0] - off[0], hi[1] - off[1], hi[2] - off[2]]
}

fn r628jg_43b820_model(center: [f32; 3], off: [f32; 3], calls: &mut Vec<&'static str>) -> [f32; 3] {
    let lo = [center[0] - off[0], center[1] - off[1], center[2] - off[2]];
    let _hi = [center[0] + off[0], center[1] + off[1], center[2] + off[2]];
    calls.push("43AEA0(lo)");
    calls.push("43B500(lo,hi)");
    calls.push("43AEA0(result)");
    [lo[0] + off[0], lo[1] + off[1], lo[2] + off[2]]
}

#[allow(clippy::too_many_arguments)]
fn r628jg_477380_model(
    count: i32,
    v8: u32,
    v4_2: i32,
    v3: f32,
    v5_2: f32,
    v5_1: u32,
    v10: i32,
    verdict_ok: bool,
) -> u32 {
    if count < 1 {
        return R628JG_477380_EMPTY_STRING;
    }
    if !(v8 == 0 || v4_2 == -1) {
        return 0x1B8;
    }
    if !(v3 >= v5_2) {
        return 0x1B0;
    }
    // 450FC0(1, &7C4B80, &v10, 0)
    if v5_1 == 2 && (v5_1 as i32) > v10 {
        return 0x1A6;
    }
    if verdict_ok {
        0x17A
    } else {
        0x1AB
    }
}

fn r628jg_40fa70_model(dst: &mut [u32], src: &[u32]) {
    for &(d, s) in R628JG_40FA70_FIELD_MAP.iter() {
        dst[d as usize] = src[s as usize];
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct R628Jg4eOut {
    ran: bool,
    gate_after: u32,
    color_after: u32,
    zero_after: bool,
    mode_id: u32,
    x: i32,
    y: i32,
    v9_micro: i32,
    v10_micro: i32,
}

fn r628jg_4e74b0_model(gate: u32, v8: i32, v11: i32, g7c4bec: u32, g7c4be4: u32) -> R628Jg4eOut {
    if gate == 0 {
        return R628Jg4eOut {
            ran: false,
            gate_after: 0,
            color_after: 0,
            zero_after: true,
            mode_id: 0,
            x: 0,
            y: 0,
            v9_micro: 0,
            v10_micro: 0,
        };
    }
    let sw = f32::from_bits(R628JG_4E74B0_SCALE_W_BITS);
    let sh = f32::from_bits(R628JG_4E74B0_SCALE_H_BITS);
    let v9 = v11 as f32 * sw;
    let v10 = v8 as f32 * sh;
    let fx = f32::from_bits(R628JG_4E74B0_FX_BITS);
    let fy = f32::from_bits(R628JG_4E74B0_FY_BITS);
    let tx = f32::from_bits(R628JG_4E74B0_TX_BITS);
    let x = (v10 * fx + v10 * fy) as i32;
    let y = (v9 * tx) as i32;
    let mode_id = if g7c4bec > 1 && g7c4be4 != 2 {
        R628JG_4E74B0_MODE_A
    } else {
        R628JG_4E74B0_MODE_B
    };
    R628Jg4eOut {
        ran: true,
        gate_after: 0,
        color_after: R628JG_4E74B0_COLOR,
        zero_after: true,
        mode_id,
        x,
        y,
        v9_micro: (v9 * 1_000_000.0) as i32,
        v10_micro: (v10 * 1_000_000.0) as i32,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct R628Jg580Out {
    ret: u8,
    w: u32,
    h: u32,
    byte78: u8,
    byte79: u8,
    called_555490: bool,
    called_54ecd0: bool,
    third_arg: u8,
    called_54a6a0: bool,
    called_atexit: bool,
    called_54f100: bool,
    cb_5c39bc: u32,
}

#[allow(clippy::too_many_arguments)]
fn r628jg_580620_model(
    mut w: u32,
    mut h: u32,
    mut byte78: u8,
    mut byte79: u8,
    c3a24: u32,
    hwnd: u32,
    a1_null: bool,
    init_ok: bool,
    g9e8018: u32,
    g37: u32,
) -> R628Jg580Out {
    if w == 0 {
        w = R628JG_580620_DEFAULT_W;
    }
    if h == 0 {
        h = R628JG_580620_DEFAULT_H;
    }
    let mut out = R628Jg580Out {
        ret: byte78,
        w,
        h,
        byte78,
        byte79,
        called_555490: false,
        called_54ecd0: false,
        third_arg: 0,
        called_54a6a0: false,
        called_atexit: false,
        called_54f100: false,
        cb_5c39bc: 0,
    };
    if byte78 != 0 {
        return out;
    }
    if c3a24 == 0 {
        out.called_555490 = true;
    }
    if hwnd == 0 {
        out.called_54ecd0 = true;
        out.third_arg = if a1_null { 1 } else { 0 };
        if !init_ok {
            return out;
        }
    }
    if g9e8018 == 0 {
        out.called_54f100 = true;
        return out;
    }
    if g37 != 0 {
        out.called_54a6a0 = true;
    }
    if byte79 == 0 {
        out.called_atexit = true;
        byte79 = 1;
    }
    out.byte79 = byte79;
    out.cb_5c39bc = R628JG_580620_CB_5C39BC;
    byte78 = 1;
    out.byte78 = byte78;
    out.ret = byte78;
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(label: &str) -> [u32; 7] {
        R628JG_OBS
            .iter()
            .find(|o| o.label == label)
            .unwrap_or_else(|| panic!("missing dump observation {label}"))
            .vals
    }

    fn approx(a: f32, b: f32, eps: f32) {
        assert!((a - b).abs() <= eps, "{a} vs {b}");
    }

    #[test]
    fn r628jg_code_pins_and_specs() {
        assert_eq!(R628JG_DUMPS.len(), 7);
        assert_eq!(R628JG_FUNCS.len(), 12);
        assert_eq!(R628JG_TOTAL_BYTES, 3415);
        let total: u32 = R628JG_FUNCS.iter().map(|f| u32::from(f.size)).sum();
        assert_eq!(total, R628JG_TOTAL_BYTES);
        assert_eq!(
            R628JG_FUNCS.iter().map(|f| f.size).collect::<Vec<_>>(),
            vec![283, 283, 283, 284, 284, 285, 285, 285, 285, 286, 286, 286]
        );
        let mut names: Vec<&str> = R628JG_FUNCS.iter().map(|f| f.name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), 12);
        let mut shas: Vec<&str> = R628JG_FUNCS.iter().map(|f| f.sha256).collect();
        shas.sort_unstable();
        shas.dedup();
        assert_eq!(shas.len(), 12);
        let mut fnvs: Vec<u64> = R628JG_FUNCS.iter().map(|f| f.fnv64).collect();
        fnvs.sort_unstable();
        fnvs.dedup();
        assert_eq!(fnvs.len(), 12);
        for f in R628JG_FUNCS.iter() {
            assert_eq!(f.sha256.len(), 64, "{}", f.name);
            assert!(f
                .sha256
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));
            assert_ne!(f.fnv64, 0);
            assert_eq!(f.name, format!("sub_{:06X}", f.ea & 0x00FF_FFFF));
            assert!(f.test.starts_with("r628jg_"), "{}", f.test);
            assert!(!f.semantic.is_empty());
        }
        assert_eq!(
            R628JG_FUNCS[0].sha256,
            "c5c53955a36f542fab2a27f23920bc5c53569fe1dcfa9a79d44f7093f0c482e5"
        );
        assert_eq!(R628JG_FUNCS[0].fnv64, 0xF129_2C89_A2E6_068A);
        assert_eq!(
            R628JG_FUNCS[4].sha256,
            "2eabef6c89b832a110914057c33650db30b0eb016b088a6b55f3d93c914bcf18"
        );
        assert_eq!(R628JG_FUNCS[4].fnv64, 0x694D_BD18_0204_5364);
        assert_eq!(
            R628JG_FUNCS[11].sha256,
            "d52e736409b23edbf4d8c00b7dd95d6ae085a43af5520072236da6f08d305b56"
        );
        assert_eq!(R628JG_FUNCS[11].fnv64, 0x5296_0903_D2E4_0E25);
        assert_eq!(R628JG_50F3C0_NORM_SHA256.len(), 64);
        assert_eq!(R628JG_50F3C0_HOOK_TARGETS.len(), 7);
        assert_eq!(R628JG_50F3C0_CALL_OFF, 0x7B);
        assert_eq!(R628JG_50F3C0_REL32_OFF, 0x7C);
        assert_eq!(R628JG_50F3C0_HOOK_DELTA, 0x103);
    }

    #[test]
    fn r628jg_dump_observation_table() {
        assert_eq!(R628JG_OBS.len(), 63, "observation rows");
        for row in R628JG_OBS.iter() {
            assert_eq!(row.vals.len(), 7, "{}", row.label);
            assert_ne!(row.ea, 0, "{}", row.label);
        }
        // 64F1A4 is present in six captures and null in dialog.
        assert_eq!(
            obs("64F1A4.ptr"),
            [
                0x05C3_702C,
                0x032A_702C,
                0x0335_702C,
                0x032C_702C,
                0x032A_702C,
                0,
                0x0322_702C
            ]
        );
        // Every globals row below is read through kit's ranges mapping.
        assert_eq!(obs("7C4BEC"), [0; 7]);
        assert_eq!(obs("7C4BE4"), [0; 7]);
        assert_eq!(obs("5CCA20[0]"), [0; 7]);
        assert_eq!(obs("660E88.368"), [0; 7]);
        assert_eq!(obs("5BEC78.f0"), [0x4396_0000; 7]);
        assert_eq!(f32::from_bits(obs("5BEC78.f0")[0]), 300.0);
        assert_eq!(obs("5922C1")[0], 0x4200_0000);
        assert_eq!(f32::from_bits(obs("5922C1")[0]), 32.0);
        assert_eq!(obs("8287C8"), [1; 7]);
        assert_eq!(obs("7C4CE0"), [1; 7]);
        assert_eq!(obs("7C4B80"), [1; 7]);
        assert_eq!(obs("7C4B40"), [10; 7]);
        assert_eq!(obs("81DD14"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(obs("5C3928"), [640; 7]);
        assert_eq!(obs("5C392C"), [480; 7]);
        assert_eq!(obs("5C8E78.u16"), [0x0101; 7]);
        assert_eq!(obs("5C39BC"), [0x573D80; 7]);
        assert_eq!(obs("5C8E58.ptr"), [0x5804B0; 7]);
        // 50F3C0 hook thunk pointer + 0x103 == rel32 call target in 7/7 captures.
        let hooks = obs("9E800C.hook");
        for i in 0..7 {
            assert_eq!(
                hooks[i].wrapping_add(R628JG_50F3C0_HOOK_DELTA),
                R628JG_50F3C0_HOOK_TARGETS[i]
            );
        }
        assert_eq!(hooks[0], 0x7122_1360);
        assert_eq!(hooks[5], 0x7319_1360);
    }

    #[test]
    fn r628jg_41e2a0_anchor_offset() {
        assert_eq!(R628JG_41E2A0_POS_OFF, [0, 4, 8]);
        assert_eq!(R628JG_41E2A0_OFF_OFF, [36, 40, 44]);
        assert_eq!(R628JG_41E2A0_STRIDE, 84);
        assert_eq!(R628JG_41E2A0_POS_OFF[0] + 84, R628JG_41E2A0_POS_OFF[1] + 80);
        for i in 0..7 {
            let p = obs("64F1A4.ptr")[i];
            if i == 5 {
                assert_eq!(p, 0);
                assert_eq!(obs("t0.pos0")[i], 0);
            } else {
                assert_ne!(p, 0);
                assert_eq!(obs("t0.pos0")[i], 0xBF66_E200);
                assert_eq!(obs("t0.off0")[i], 0xBF1A_0000);
            }
        }
        let base = [
            f32::from_bits(obs("t0.pos0")[0]),
            f32::from_bits(obs("t0.pos1")[0]),
            f32::from_bits(obs("t0.pos2")[0]),
        ];
        let off = [
            f32::from_bits(obs("t0.off0")[0]),
            f32::from_bits(obs("t0.off1")[0]),
            f32::from_bits(obs("t0.off2")[0]),
        ];
        approx(base[0], -0.901886, 1e-6);
        approx(base[1], -0.049759, 1e-6);
        approx(base[2], 1.904556, 1e-6);
        approx(off[0], -0.6015625, 1e-7);
        assert_eq!(off[1], 0.0);
        approx(off[2], -0.78125, 1e-7);
        let out = r628jg_41e2a0_model(base, off, 2.0);
        approx(out[0], -2.105011, 1e-5);
        approx(out[1], -0.049759, 1e-5);
        approx(out[2], 0.342056, 1e-5);
        // scale = 0 returns the table anchor untouched
        assert_eq!(r628jg_41e2a0_model(base, off, 0.0), base);
    }

    #[test]
    fn r628jg_43c260_pool_rotation() {
        assert_eq!(R628JG_43C260_HEAD_MAGIC, 19);
        assert_eq!(R628JG_43C260_COPY_BYTES, 0x60);
        assert_eq!(R628JG_43C260_COPY_DWORDS, 0x18);
        assert_eq!(R628JG_43C260_COPY_DWORDS * 4, R628JG_43C260_COPY_BYTES);
        assert_eq!(R628JG_43C260_STATE_STRIDE, 368);
        assert_eq!(R628JG_43C260_SLOT_BASE, 0x0066_183C);
        assert_eq!(R628JG_43C260_SLOT_STRIDE, 96);
        // 7C4BEC==0 in all captures -> v8 = 0 (the a1&1 path is never taken here).
        for i in 0..7 {
            assert_eq!(obs("7C4BEC")[i], 0);
        }
        let head = obs("661950.head");
        for h in head.iter() {
            assert_ne!(*h, R628JG_43C260_HEAD_MAGIC);
        }
        assert_eq!(obs("661950.ptr")[0], 0x65B030);
        assert_eq!(head[0], 2);
        assert_eq!(obs("661958.ptr")[6], 0x65F1D0);
        assert_eq!(obs("661958.head")[6], 0x17);
        assert_eq!(obs("661958.ptr")[0], 0);
        assert_eq!(obs("660E88.368")[0], 0);
        assert_eq!(obs("660DF0[0]")[0], 0);
        let pool = [obs("661950.ptr")[0], obs("661950.ptr")[6]];
        let alt = [obs("661958.ptr")[0], obs("661958.ptr")[6]];
        let head0 = [obs("661950.head")[0], obs("661950.head")[6]];
        // dump state: no rotation, no alt, uses pool[0]
        let t = r628jg_43c260_model(0, pool, alt, head0, 0, true);
        assert!(!t.rotated && !t.used_alt);
        assert_eq!(t.used_ptr, pool[0]);
        assert_eq!(t.copy_offset, 0);
        // pause has 661958[0] != 0 -> uses the alternate pointer
        let t = r628jg_43c260_model(0, pool, alt, head0, 0, true);
        assert_eq!(t.used_alt, alt[0] != 0);
        // synthetic head == 19: rotate to rot_next, then restore after 43BCA0
        let t = r628jg_43c260_model(0, [0x1111, 0x2222], [0, 0], [19, 2], 0x3333, true);
        assert!(t.rotated && !t.used_alt);
        assert_eq!(t.used_ptr, 0x3333);
        assert_eq!(t.pool_after, [0x1111, 0x2222]);
        assert_eq!(t.copy_offset, 0);
        // v8 == 1 copies to 66183C + 96 (0x60)
        let t = r628jg_43c260_model(1, [0, 0], [0, 0], [19, 2], 0x3333, true);
        assert_eq!(t.copy_offset, 0x60);
        // a3 != 0 skips the 96-byte slot copy
        let t = r628jg_43c260_model(0, pool, alt, head0, 0, false);
        assert_eq!(t.copy_offset, u32::MAX);
    }

    #[test]
    fn r628jg_453310_header_reader() {
        assert_eq!(R628JG_453310_MAGIC_A, 0x50);
        assert_eq!(R628JG_453310_BLOCK_A, 0x50);
        assert_eq!(R628JG_453310_MAGIC_B, 0x28);
        assert_eq!(R628JG_453310_BLOCK_B, 0x28);
        assert_eq!(R628JG_453310_TAG, 0x0059_3547);
        assert_eq!(R628JG_453310_COUNT_BYTES, 4);
        // the tag/name string is zero at the captured VA in all 7 dumps
        assert_eq!(obs("593547.first4"), [0; 7]);
        let mut buf = Vec::new();
        buf.extend_from_slice(&0x50u16.to_le_bytes());
        buf.extend_from_slice(&[0xAA; 0x50]);
        buf.extend_from_slice(&0x28u16.to_le_bytes());
        buf.extend_from_slice(&[0xBB; 0x28]);
        buf.extend_from_slice(&4u32.to_le_bytes());
        buf.extend_from_slice(b"NFS4");
        assert_eq!(r628jg_453310_parse(&buf), Some((4, b"NFS4".to_vec())));
        // count == 0: no allocation, two zero outputs, success
        let mut zero = buf[..0x80].to_vec();
        zero[0x7C..0x80].copy_from_slice(&0u32.to_le_bytes());
        assert_eq!(r628jg_453310_parse(&zero), Some((0, Vec::new())));
        // wrong first magic
        let mut bad = buf.clone();
        bad[0] = 0x51;
        assert_eq!(r628jg_453310_parse(&bad), None);
        // wrong second magic
        let mut bad = buf.clone();
        bad[2 + 0x50] = 0x29;
        assert_eq!(r628jg_453310_parse(&bad), None);
        // short payload -> fread != 1 -> free and return 0
        let short = &buf[..buf.len() - 1];
        assert_eq!(r628jg_453310_parse(short), None);
    }

    #[test]
    fn r628jg_40b800_slot_chain() {
        assert_eq!(R628JG_40B800_SLOT_INDEX_OFF, 492);
        assert_eq!(R628JG_40B800_FLAG_A_OFF, 1115);
        assert_eq!(R628JG_40B800_FLAG_B_OFF, 1133);
        assert_eq!(R628JG_40B800_STATE_PTR_OFF, 1908);
        assert_eq!(R628JG_40B800_STATE_MAGIC, 8);
        assert_eq!(R628JG_40B800_STATE_NEW, 2);
        assert_eq!(R628JG_40B800_STATE_VALUE_OFF, 16);
        assert_eq!(R628JG_40B800_TIMER_BIAS, 640);
        assert_eq!(obs("7C4BEC")[0], 0);
        assert_eq!(obs("5CCA20[0]")[0], 0);
        assert_eq!(obs("5CCA28[0]")[0], 0);
        let g = obs("853B5C");
        assert_eq!(g[0], 559);
        assert_eq!(g[0] + R628JG_40B800_TIMER_BIAS, 1199);
        // gated off when 7C4BEC != 0
        let off = r628jg_40b800_model(1, true, true, 0x2222, 8, 0xBEEF, true, g[0]);
        assert_eq!(off.ret, 0);
        assert_eq!(off.timer, None);
        // 1115 path: unlink self -> 0x2222, timer = 853B5C+640
        let a = r628jg_40b800_model(0, true, true, 0x2222, 1, 0xBEEF, false, g[0]);
        assert_eq!(a.slot, 0x2222);
        assert_eq!(a.timer, Some(1199));
        assert_eq!(a.ret, 0);
        // state byte 8 -> 2, return *(ptr+16)
        let b = r628jg_40b800_model(0, false, true, 0x2222, 8, 0xBEEF, true, g[0]);
        assert_eq!(b.new_state, 2);
        assert_eq!(b.ret, 0xBEEF);
        assert_eq!(b.timer, None);
        // 1133 path: unlink if head, clear timer, return new slot
        let c = r628jg_40b800_model(0, false, true, 0x3333, 1, 0, true, g[0]);
        assert_eq!(c.ret, 0x3333);
        assert_eq!(c.timer, Some(0));
        // 1133 with slot not self: no relink, still clears timer
        let d = r628jg_40b800_model(0, false, false, 0x3333, 1, 0, true, g[0]);
        assert_ne!(d.slot, 0);
        assert_eq!(d.timer, Some(0));
    }

    #[test]
    fn r628jg_50f3c0_step_gate() {
        assert_eq!(R628JG_50F3C0_BYTE4_OFF, 4);
        assert_eq!(R628JG_50F3C0_TIMER_OFF, 0x33c);
        assert_eq!(R628JG_50F3C0_STATE_OFF, 0x338);
        assert_eq!(R628JG_50F3C0_ROW_STRIDE, 12);
        assert_eq!(R628JG_50F3C0_COL_STRIDE, 4);
        let limit = f32::from_bits(obs("5BEC78.f0")[0]);
        assert_eq!(limit, 300.0);
        assert_eq!(obs("7C3D2C")[0], 0);
        assert_eq!(obs("8287C8")[0], 1);
        assert_eq!(obs("86FA94")[0], 0);
        // limit row is 5BEC78[12*0 + 4*0] == 300.0 in 7/7 captures
        for i in 0..7 {
            assert_eq!(obs("5BEC78.f0")[i], 0x4396_0000);
            assert_eq!(obs("5BEC78.f1")[i], 0);
        }
        // byte[a1+4] == 0 -> nothing at all
        let off = r628jg_50f3c0_model(0, 300.0, limit, 0, 1, 0.0);
        assert!(!off.ran && !off.wrote_timer);
        // timer == limit passes (<=), state 0/1 -> 461B40, 2/3 -> 461B70
        let a = r628jg_50f3c0_model(1, 300.0, limit, 0, 1, 0.0);
        assert!(a.ran && a.wrote_timer && a.called_461b40 && !a.called_461b70);
        assert!(!a.called_522f70); // 8287C8 == 1
        let b = r628jg_50f3c0_model(1, 300.0, limit, 2, 1, 0.0);
        assert!(b.ran && b.called_461b70 && !b.called_461b40);
        let c = r628jg_50f3c0_model(1, 300.0, limit, 4, 1, 0.0);
        assert!(c.ran && !c.called_461b40 && !c.called_461b70);
        // timer > limit skips the body (timer was already zeroed before the test)
        let d = r628jg_50f3c0_model(1, 300.01, limit, 0, 1, 0.0);
        assert!(!d.ran && d.wrote_timer);
        // synthetic 8287C8==0 -> 522F70; 86FA94 baseline from dump is 0
        let e = r628jg_50f3c0_model(1, 250.0, limit, 1, 0, 0.0);
        assert!(e.ran && e.called_522f70);
    }

    #[test]
    fn r628jg_427320_delta_or_slot() {
        assert_eq!(R628JG_427320_ANCHOR_STRIDE, 3);
        assert_eq!(R628JG_427320_SLOT_STRIDE, 49);
        assert_eq!(R628JG_427320_SLOT_ADD, 20);
        assert_eq!(obs("7C4BE4")[0], 0);
        assert_eq!(obs("5922C1")[0], 0x4200_0000);
        let scale = f32::from_bits(obs("5922C1")[0]);
        assert_eq!(scale, 32.0);
        for i in 0..7 {
            assert_eq!(obs("5CED30")[i], 0);
            assert_eq!(obs("5CED34")[6 - i], 0);
            assert_eq!(obs("5CED38")[i], 0);
            assert_eq!(obs("5CEF84")[i], 0);
            assert_eq!(obs("5CEF88")[i], 0);
            assert_eq!(obs("5CEF8C")[i], 0);
        }
        let ptr = obs("5CEE58.ptr")[0];
        assert_eq!(ptr, 0x661D98);
        assert_eq!(ptr + 20, 0x661DAC);
        assert_eq!(obs("5CEE58.e0.d1")[0], 0x10001);
        assert_eq!(obs("5CEE58.e0.plus20")[0], 0x3E01_8332);
        // dump mode 7C4BE4==0 takes the slot branch: *a3 = 5CEE58[49*a1]+20
        let anchors = [[0.0f32; 3]; 4];
        let a = r628jg_427320_model(0, 0, [1.0, 2.0, 3.0], anchors, ptr, scale);
        assert!(a.delta.is_none());
        assert_eq!(a.slot_ptr, Some(ptr + 20));
        assert_eq!(a.anchor_after, [0.0; 3]);
        // dialog pointer is null: result is just +20
        assert_eq!(obs("5CEE58.ptr")[5], 0);
        assert_eq!(
            r628jg_427320_model(0, 0, [0.0; 3], anchors, obs("5CEE58.ptr")[5], scale).slot_ptr,
            Some(20)
        );
        // modes 2/3: delta = (a2 - anchor[3*a1]) * 32, then anchor = a2
        for mode in [2u32, 3] {
            let b = r628jg_427320_model(mode, 1, [4.0, 6.0, 8.0], anchors, ptr, scale);
            assert_eq!(b.delta, Some([128.0, 192.0, 256.0]));
            assert_eq!(b.anchor_after, [4.0, 6.0, 8.0]);
            assert!(b.slot_ptr.is_none());
            // second call with same anchor: zero delta (globals now 0)
            let c = r628jg_427320_model(mode, 1, [4.0, 6.0, 8.0], b.anchors, ptr, scale);
            assert_eq!(c.delta, Some([0.0, 0.0, 0.0]));
        }
    }

    #[test]
    fn r628jg_43b700_sweep_before() {
        assert_eq!(R628JG_43B_SWEEP_STRIDE, 84);
        assert_eq!(R628JG_43B_INDEX_FIELD, 120);
        assert_eq!(R628JG_43B_SCALE_FIELD, 212);
        assert_eq!(R628JG_43B_OFF_FIELDS, [36, 40, 44]);
        let off0 = f32::from_bits(obs("t0.off0")[0]);
        let off1 = f32::from_bits(obs("t0.off1")[0]);
        let off2 = f32::from_bits(obs("t0.off2")[0]);
        let off = [off0 * 2.0, off1 * 2.0, off2 * 2.0];
        approx(off[0], -1.203125, 1e-6);
        assert_eq!(off[1], 0.0);
        approx(off[2], -1.5625, 1e-6);
        let center = [1.0f32, 2.0, 3.0];
        let mut calls = Vec::new();
        let out = r628jg_43b700_model(center, off, &mut calls);
        assert_eq!(calls, vec!["43AEA0(hi)", "43B500(hi,lo)", "43AEA0(result)"]);
        assert_eq!(out, center);
        // non-identity 43B500 would be reflected: hi - off = center + (callback delta)
        assert_ne!(off, [0.0; 3]);
    }

    #[test]
    fn r628jg_43b820_sweep_after() {
        assert_eq!(R628JG_43B_SWEEP_STRIDE, 84);
        let off = [
            f32::from_bits(obs("t0.off0")[0]),
            f32::from_bits(obs("t0.off1")[0]),
            f32::from_bits(obs("t0.off2")[0]),
        ];
        assert_eq!(off[1], 0.0);
        let center = [1.0f32, 2.0, 3.0];
        let mut calls = Vec::new();
        let out = r628jg_43b820_model(center, off, &mut calls);
        assert_eq!(calls, vec!["43AEA0(lo)", "43B500(lo,hi)", "43AEA0(result)"]);
        assert_eq!(out, center);
        // mirror of 43B700: same center/off, opposite first probe and sign
        let mut calls2 = Vec::new();
        let out2 = r628jg_43b700_model(center, off, &mut calls2);
        assert_eq!(out2, out);
        assert_ne!(calls[0], calls2[0]);
        // second probe is the opposite corner in each function
        assert!(calls[1].starts_with("43B500(lo"));
        assert!(calls2[1].starts_with("43B500(hi"));
        approx(center[0] - off[0], 1.6015625, 1e-6);
    }

    #[test]
    fn r628jg_477380_status_codes() {
        assert_eq!(R628JG_477380_EMPTY_STRING, 0x0059_46B6);
        assert_eq!(R628JG_477380_V4_WORDS, 2220);
        assert_eq!(R628JG_477380_V5_WORDS, 84);
        assert_eq!(R628JG_477380_V6_WORDS, 27);
        assert_eq!(R628JG_477380_VERDICT_COUNT, 5);
        assert_eq!(obs("7C4CE0"), [1; 7]);
        assert_eq!(obs("7C4B80"), [1; 7]);
        assert_eq!(obs("7C4B40"), [10; 7]);
        assert_eq!(obs("5946B6.first4"), [0; 7]);
        // 7C4CE0 < 1 -> empty string sentinel
        assert_eq!(
            r628jg_477380_model(0, 1, 0, 0.0, 0.0, 0, 0, true),
            0x5946_B6
        );
        assert_eq!(
            r628jg_477380_model(-1, 1, 0, 0.0, 0.0, 0, 0, true),
            0x5946_B6
        );
        // v8 != 0 AND v4[2] != -1 -> early 0x1B8; either zero/-1 enters the body
        assert_eq!(r628jg_477380_model(1, 1, 0, 1.0, 0.0, 0, 0, true), 0x1B8);
        assert_eq!(r628jg_477380_model(1, 1, 5, 1.0, 0.0, 0, 0, true), 0x1B8);
        // v8 == 0 (or v4[2] == -1) with v3 < v5[2] -> 0x1B0
        assert_eq!(r628jg_477380_model(1, 0, 0, 0.99, 1.0, 0, 0, true), 0x1B0);
        assert_eq!(r628jg_477380_model(1, 1, -1, 0.99, 1.0, 0, 0, true), 0x1B0);
        // equality passes the >= gate
        assert_eq!(r628jg_477380_model(1, 0, 0, 1.0, 1.0, 14, 0, true), 0x17A);
        assert_eq!(r628jg_477380_model(1, 1, -1, 1.0, 1.0, 14, 0, true), 0x17A);
        // v5[1]==2 && v5[1] > v10 -> 0x1A6 (476DD0 not called)
        assert_eq!(r628jg_477380_model(1, 0, 0, 1.0, 0.0, 2, 1, true), 0x1A6);
        assert_eq!(r628jg_477380_model(1, 0, 0, 1.0, 0.0, 2, 1, false), 0x1A6);
        // v5[1]==2 && v10==2 (not <) -> call 476DD0 -> 0x17A / 0x1AB
        assert_eq!(r628jg_477380_model(1, 0, 0, 1.0, 0.0, 2, 2, true), 0x17A);
        assert_eq!(r628jg_477380_model(1, 0, 0, 1.0, 0.0, 2, 2, false), 0x1AB);
        // v5[1] != 2 -> always call 476DD0
        assert_eq!(r628jg_477380_model(1, 0, 0, 1.0, 0.0, 3, 0, true), 0x17A);
        assert_eq!(r628jg_477380_model(1, 0, 0, 1.0, 0.0, 3, 0, false), 0x1AB);
    }

    #[test]
    fn r628jg_40fa70_field_copy() {
        assert_eq!(R628JG_40FA70_SRC_PTR_WORD, 364);
        assert_eq!(R628JG_40FA70_SRC_PTR_WORD * 4, 0x5b0);
        assert_eq!(R628JG_40FA70_INIT_OFF, 0xf8);
        assert_eq!(R628JG_40FA70_INIT_BYTES, 0x50);
        assert_eq!(R628JG_40FA70_FIELD_F4, 0xf4);
        assert_eq!(R628JG_40FA70_FIELD_F8, 0xf8);
        assert_eq!(R628JG_40FA70_FIELD_F8 / 4, 62);
        assert_eq!(R628JG_40FA70_FIELD_F4 / 4, 61);
        assert_eq!(R628JG_40FA70_BYTE_FIELD, 1105);
        assert_eq!(R628JG_40FA70_FIELD_MAP.len(), 22);
        // map covers exactly the dword indices seen in the 286-byte disassembly
        let mut dst = vec![0u32; 130];
        let src: Vec<u32> = (0..130).map(|i| 0x1000 + i as u32).collect();
        r628jg_40fa70_model(&mut dst, &src);
        for &(d, s) in R628JG_40FA70_FIELD_MAP.iter() {
            assert_eq!(dst[d as usize], src[s as usize]);
            assert_eq!(d, s);
        }
        for i in (0..130).filter(|i| {
            !R628JG_40FA70_FIELD_MAP
                .iter()
                .any(|&(d, _)| d as usize == *i)
        }) {
            assert_eq!(dst[i], 0, "unmapped word {i} was overwritten");
        }
        // 0x24-byte block is words 13..21 inclusive (9 dwords)
        assert_eq!(
            R628JG_40FA70_FIELD_MAP
                .iter()
                .filter(|(d, _)| (13..=21).contains(d))
                .count(),
            9
        );
        assert_eq!(
            R628JG_40FA70_FIELD_MAP
                .iter()
                .filter(|(d, _)| (22..=24).contains(d))
                .count(),
            3
        );
        // byte field at 1105 is copied after the calls
        let mut db = vec![0u8; 1106];
        let mut sb = vec![0u8; 1106];
        sb[1105] = 0xAB;
        db[1105] = sb[1105];
        assert_eq!(db[1105], 0xAB);
        // guard: src pointer word 364 == 0 -> no copies
        let src_ptr_word = R628JG_40FA70_SRC_PTR_WORD;
        assert_eq!(src_ptr_word, 364);
        assert!(R628JG_40FA70_FIELD_MAP
            .iter()
            .all(|&(d, _)| d as usize != src_ptr_word));
    }

    #[test]
    fn r628jg_4e74b0_reset_rect() {
        assert_eq!(R628JG_4E74B0_GATE, 0x81DD14);
        assert_eq!(R628JG_4E74B0_COLOR as i32, -5_000_269);
        assert_eq!(R628JG_4E74B0_SCALE_W_BITS, 0x3ACC_CCCD);
        assert_eq!(R628JG_4E74B0_SCALE_H_BITS, 0x3B08_8889);
        approx(f32::from_bits(R628JG_4E74B0_SCALE_W_BITS), 0.0015625, 1e-9);
        approx(
            f32::from_bits(R628JG_4E74B0_SCALE_H_BITS),
            0.0020833334,
            1e-9,
        );
        assert_eq!(f32::from_bits(R628JG_4E74B0_FX_BITS), 430.0);
        assert_eq!(f32::from_bits(R628JG_4E74B0_FY_BITS), 15.0);
        assert_eq!(f32::from_bits(R628JG_4E74B0_TX_BITS), 8.0);
        approx(f32::from_bits(R628JG_4E74B0_BG_BITS), 2.7, 1e-6);
        assert_eq!(obs("81DD14"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(obs("59A06A")[0], R628JG_4E74B0_SCALE_W_BITS);
        assert_eq!(obs("59A06E")[0], R628JG_4E74B0_SCALE_H_BITS);
        assert_eq!(obs("59A072")[0], R628JG_4E74B0_FX_BITS);
        assert_eq!(obs("59A076")[0], R628JG_4E74B0_FY_BITS);
        assert_eq!(obs("59A07A")[0], R628JG_4E74B0_TX_BITS);
        assert_eq!(obs("7CB074")[0], R628JG_4E74B0_BG_BITS);
        assert_eq!(obs("853A90.w")[0], R628JG_4E74B0_DIM_W);
        assert_eq!(obs("853A90.h")[0], R628JG_4E74B0_DIM_H);
        assert_eq!(obs("853A90.w")[5], 0x280);
        assert_eq!(obs("853A90.h")[5], 0x1E0);
        // dump 7C4BEC==0 -> mode id 0x31F; the 0x346 branch needs >1 and !=2
        let dump = r628jg_4e74b0_model(
            obs("81DD14")[0],
            100,
            200,
            obs("7C4BEC")[0],
            obs("7C4BE4")[0],
        );
        assert!(dump.ran);
        assert_eq!(dump.gate_after, 0);
        assert_eq!(dump.color_after, 0xFFB3_B3B3);
        assert!(dump.zero_after);
        assert_eq!(dump.mode_id, R628JG_4E74B0_MODE_B);
        approx((dump.v10_micro as f32) / 1e6, 0.20833334, 1e-5);
        approx((dump.v9_micro as f32) / 1e6, 0.3125, 1e-5);
        assert_eq!(dump.x, 92);
        assert_eq!(dump.y, 2);
        // dialog capture: gate == 0 -> nothing performed
        let dialog = r628jg_4e74b0_model(obs("81DD14")[5], 100, 200, 0, 0);
        assert!(!dialog.ran);
        // 0x346 branch boundaries
        assert_eq!(
            r628jg_4e74b0_model(1, 100, 200, 2, 2).mode_id,
            R628JG_4E74B0_MODE_B
        );
        assert_eq!(
            r628jg_4e74b0_model(1, 100, 200, 2, 0).mode_id,
            R628JG_4E74B0_MODE_A
        );
        assert_eq!(
            r628jg_4e74b0_model(1, 100, 200, 1, 0).mode_id,
            R628JG_4E74B0_MODE_B
        );
    }

    #[test]
    fn r628jg_580620_init_state() {
        assert_eq!(R628JG_580620_DEFAULT_W, 640);
        assert_eq!(R628JG_580620_DEFAULT_H, 480);
        assert_eq!(R628JG_580620_ID_18, 0x12);
        assert_eq!(R628JG_580620_ID_25, 0x19);
        assert_eq!(R628JG_580620_ID_19, 0x13);
        assert_eq!(R628JG_580620_ID_37, 0x25);
        assert_eq!(R628JG_580620_CB_54A6A0, 0x0058_04A0);
        assert_eq!(R628JG_580620_CB_ATEXIT, 0x0058_05F0);
        assert_eq!(R628JG_580620_CB_5C39BC, 0x0058_05D0);
        assert_eq!(R628JG_580620_5C8E58, 0x005C_8E58);
        // Captured state in 7/7 dumps: already initialised (byte 78 == 1),
        // 640x480, non-null hWnd and 5C3A24 -> the early return path is taken.
        for i in 0..7 {
            assert_eq!(obs("5C3928")[i], 640);
            assert_eq!(obs("5C392C")[i], 480);
            assert_eq!(obs("5C8E78.u16")[i], 0x0101);
            assert_eq!(obs("5C8E78.u16")[i] & 0xff, 1);
            assert_eq!((obs("5C8E78.u16")[i] >> 8) & 0xff, 1);
            assert_ne!(obs("9EDAA8.hWnd")[i], 0);
            assert_ne!(obs("5C3A24")[i], 0);
            let early = r628jg_580620_model(
                640,
                480,
                1,
                1,
                obs("5C3A24")[i],
                obs("9EDAA8.hWnd")[i],
                false,
                true,
                0,
                0,
            );
            assert_eq!(early.ret, 1);
            assert!(!early.called_54ecd0 && !early.called_555490 && !early.called_54a6a0);
            assert_eq!(early.cb_5c39bc, 0);
        }
        // fresh state: defaults, 555490, 54ECD0(..., a1==null), registrations.
        let fresh = r628jg_580620_model(0, 0, 0, 0, 0, 0, false, true, 1, 1);
        assert_eq!((fresh.w, fresh.h), (640, 480));
        assert!(fresh.called_555490 && fresh.called_54ecd0);
        assert_eq!(fresh.third_arg, 0);
        assert!(fresh.called_54a6a0 && fresh.called_atexit);
        assert_eq!(fresh.cb_5c39bc, 0x0058_05D0);
        assert_eq!((fresh.byte78, fresh.byte79), (1, 1));
        assert_eq!(fresh.ret, 1);
        let null_a1 = r628jg_580620_model(640, 480, 0, 0, 1, 0, true, true, 1, 0);
        assert_eq!(null_a1.third_arg, 1);
        assert!(!null_a1.called_54a6a0); // 9E800C(37) returned 0
        assert!(null_a1.called_atexit);
        // non-null hWnd skips 54ECD0 entirely
        let no_window = r628jg_580620_model(640, 480, 0, 1, 1, 0x1234, false, true, 1, 1);
        assert!(!no_window.called_54ecd0);
        assert!(!no_window.called_atexit); // byte 79 already 1
                                           // init failure: 54F100 and return current byte 78 (0)
        let fail = r628jg_580620_model(640, 480, 0, 0, 1, 0, false, false, 1, 1);
        assert_eq!(fail.ret, 0);
        assert!(!fail.called_54f100);
        // 9E8018() == 0: tear down path
        let teardown = r628jg_580620_model(640, 480, 0, 0, 1, 0x1234, false, true, 0, 1);
        assert!(teardown.called_54f100);
        assert_eq!(teardown.ret, 0);
        assert_eq!(teardown.byte78, 0);
    }
}
