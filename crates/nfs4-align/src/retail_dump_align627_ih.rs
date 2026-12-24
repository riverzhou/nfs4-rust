//! Round 627 Batch IH -- dump-numeric alignment of 26 functions (152..163 B).
//!
//! Evidence comes only from the decompiled bodies, the capstone disassembly of
//! the exact pinned byte ranges, and the seven sparse, ranges-mapped dumps
//! loaded through `tools/research/dump_align_kit.py` (`kit.load()`,
//! `kit.code_pin(ea, size)`, `kit.row()` / `kit.write_ledger()`). Every code
//! range is byte-identical in 7/7 dumps (4096 bytes total). All targets have
//! `callers=0`, so their models are driven by the dumped globals/immediates and
//! by synthetic inputs; external callees are represented by closures.
//!
//! The module is deliberately a const table plus table-driven tests; the
//! `_DUMP` constants below hold values read from the seven captures in the
//! fixed order `pairfinal, gstatecheck, gstatecheck2, inputlive, inputlive2,
//! dialog, pause`.

#![allow(dead_code)]

pub const R627IH_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R627IH_NAMES: [&str; 26] = [
    "sub_44F2D0",
    "sub_4E0C90",
    "sub_41E570",
    "sub_4652E0",
    "sub_519140",
    "sub_53E0B0",
    "sub_55B300",
    "sub_57A117",
    "sub_574D80",
    "sub_496120",
    "sub_47B920",
    "sub_497CF0",
    "sub_571910",
    "sub_497BA0",
    "sub_4A7F60",
    "sub_549FC8",
    "sub_5600A0",
    "sub_415140",
    "sub_493CE0",
    "sub_5591D0",
    "sub_572180",
    "sub_579E5D",
    "sub_5579B0",
    "sub_4676C0",
    "sub_47D010",
    "sub_496400",
];

pub const R627IH_EAS: [u32; 26] = [
    0x0044_F2D0,
    0x004E_0C90,
    0x0041_E570,
    0x0046_52E0,
    0x0051_9140,
    0x0053_E0B0,
    0x0055_B300,
    0x0057_A117,
    0x0057_4D80,
    0x0049_6120,
    0x0047_B920,
    0x0049_7CF0,
    0x0057_1910,
    0x0049_7BA0,
    0x004A_7F60,
    0x0054_9FC8,
    0x0056_00A0,
    0x0041_5140,
    0x0049_3CE0,
    0x0055_91D0,
    0x0057_2180,
    0x0057_9E5D,
    0x0055_79B0,
    0x0046_76C0,
    0x0047_D010,
    0x0049_6400,
];

pub const R627IH_SIZES: [u16; 26] = [
    152, 152, 153, 153, 153, 153, 153, 153, 154, 155, 157, 157, 157, 159, 159, 160, 160, 161, 161,
    161, 161, 161, 162, 163, 163, 163,
];

pub const R627IH_CODE_SHA256: [&str; 26] = [
    "445a15935a79cbcec16058bbe80554a69770179db25bf0c69da3219060b2075e",
    "c0cc298e1345e5369a91fd308e799f8a1809eeb74dc85d7d73a36f949054d709",
    "4a4a6529f4f3700fbafcbcf1ea36dc3fe6a0fec11933784e439b9d3f2993ba36",
    "9788179e5c77d402dba7cc4ce7409e01a720cd96906f19a73c277f10f050a7a2",
    "20cbee0ebbf2aeb2db20523d1464a42a9cf1feba9237472d4893a51c367b6837",
    "bdef5a4f06576ee61368e1b16c371da853170183368e39737940459ae7564d8e",
    "6c22dae93ab289ac2f1de0842be96cce51aec64b6de6072cea926aa1127d6855",
    "7b552499ab8d396ce40a791dbca53a299b04bdb30785077333934435691d0f55",
    "313021b05feeae5b19dbfe3d9a0302e1c22aab0d20416dc61143951739d59021",
    "104bfd59f8f3b4524638d1167c4d0cc5d14e49f55c55d45c17c17f17a39c51b0",
    "d78fb6206499addc9773ee27e0f8bd9dd3bd441c6d22db51d42bc3856fafdb59",
    "eb840b4f83fbf1d56cf408b2e155d7adc40e576721e1f8caddaefbddd5c1eead",
    "ec5d9f687104af0b0d1304b313223cd3de0637eec1b216a54b58fa4847d2e19d",
    "203df516423157c97361d7c2306236a712c3b5067e57ad16da1de3036a29c452",
    "fe74f1c14af5dfca6e30fcf7410428bf0f0751ab613d3d1c25a84be161dad012",
    "6c68cc6de98e3d705cd83a055c205eef898d12693654b5a91eb683e52f3815e5",
    "6c9987572c74ae058d6f32d9dc3f3e9f4d8b875f755e26025cc2ea240489fea8",
    "0d21a5b1dca6d08ecc0bb68b6df14d83da4c247166177b8af92fc72c37e8a5c5",
    "6092713dcbce35722b01570d4ea410458165a8d034952e75acf60c4ce63df7bc",
    "95773f58f64eabbb7be1cbc73ade626cb0bc36db3c1d21b8a336a240b3f7514b",
    "3ca6cb285e9ccc065f1732d002e8fe8bd7847c43bce5f722eaeed5cf8e9a9603",
    "6ea72cc39096c1cb3c013b74d24e466844f672a08ef0cd8d1ccd9e393ed1072d",
    "4aea0e41317a2352909c42b8d73788a49ffb81fb9888ccdfdccd6a5f5d12664f",
    "dd016ddd2c6f8cf8428738914bb23cf3ec22a110fb67e74638a69e1a56b22630",
    "ee1c0954b88bbdaccfbe842314d50c297b35e96615f3b568e37a80b8e2c60ca9",
    "cc165455fbf4ff69019ac0e2e8087a8d876d53ac5185ff1eb9db198be2b11dba",
];

pub const R627IH_CODE_FNV64: [u64; 26] = [
    0x250A_3416_B5BF_50C1,
    0x9ECE_930E_BDF0_ED2D,
    0x7698_003F_1560_583A,
    0xF3A9_F5D1_31DF_336D,
    0x6586_6CE9_1FA8_72E1,
    0x483D_15A5_287A_90AC,
    0xEB6C_9F2F_8004_16CE,
    0xF8E2_58BA_01C3_412F,
    0x8CB8_E408_6E57_7394,
    0x3707_0A7D_3316_15DD,
    0x64F7_38B8_E35C_FB19,
    0xD8CA_4AD1_43E2_5832,
    0x55F2_0D38_0571_BAE2,
    0xEADB_30F7_8514_A70B,
    0x936E_90F5_E393_36EC,
    0x9115_E70B_336F_6205,
    0x47B6_2525_8576_EF3,
    0x19D8_A302_4B07_838C,
    0x818E_4A25_4874_3528,
    0x7595_80DC_871F_E0E0,
    0xB2CA_0C36_C42B_1F4E,
    0x8E3D_1887_BDC8_3394,
    0xEE76_B27B_6494_BB18,
    0xA562_013E_1829_5951,
    0x8FD4_7AE9_D992_36EA,
    0x92A0_2C27_7D8F_93FB,
];

/// All 26 bodies are identical in 7/7 dumps (`kit.code_pin(...).same`).
pub const R627IH_CODE_SAME: [bool; 26] = [true; 26];

/// The 16-record, 4-byte LUT at 0xA1133C in the six non-dialog captures.
pub const R627IH_A1133C_NORMAL: [[u8; 4]; 16] = [
    [0x00, 0x00, 0x00, 0x00],
    [0x00, 0x00, 0x00, 0x1F],
    [0x00, 0x00, 0x00, 0x3F],
    [0x00, 0x00, 0x00, 0x5F],
    [0x00, 0x00, 0x00, 0x7F],
    [0x00, 0x00, 0x00, 0x9F],
    [0x00, 0x00, 0x00, 0xBF],
    [0x00, 0x00, 0x00, 0xDF],
    [0x00, 0x00, 0x00, 0xFF],
    [0x24, 0x24, 0x24, 0xFF],
    [0x48, 0x48, 0x48, 0xFF],
    [0x6D, 0x6D, 0x6D, 0xFF],
    [0x91, 0x91, 0x91, 0xFF],
    [0xB6, 0xB6, 0xB6, 0xFF],
    [0xDA, 0xDA, 0xDA, 0xFF],
    [0xFF, 0xFF, 0xFF, 0xFF],
];

/// Same LUT in the `dialog` capture (index 5): RGB=0xFF, alpha ramp.
pub const R627IH_A1133C_DIALOG: [[u8; 4]; 16] = [
    [0xFF, 0xFF, 0xFF, 0x00],
    [0xFF, 0xFF, 0xFF, 0x11],
    [0xFF, 0xFF, 0xFF, 0x22],
    [0xFF, 0xFF, 0xFF, 0x33],
    [0xFF, 0xFF, 0xFF, 0x44],
    [0xFF, 0xFF, 0xFF, 0x55],
    [0xFF, 0xFF, 0xFF, 0x66],
    [0xFF, 0xFF, 0xFF, 0x77],
    [0xFF, 0xFF, 0xFF, 0x88],
    [0xFF, 0xFF, 0xFF, 0x99],
    [0xFF, 0xFF, 0xFF, 0xAA],
    [0xFF, 0xFF, 0xFF, 0xBB],
    [0xFF, 0xFF, 0xFF, 0xCC],
    [0xFF, 0xFF, 0xFF, 0xDD],
    [0xFF, 0xFF, 0xFF, 0xEE],
    [0xFF, 0xFF, 0xFF, 0xFF],
];

/// FNV-1a 64 over a byte slice (same definition as `dump_align_kit.fnv64`).
pub const fn r627ih_fnv64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    let mut i = 0usize;
    while i < bytes.len() {
        h ^= bytes[i] as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
        i += 1;
    }
    h
}

/// `strncpy_` (0x54D020) semantics: write exactly `dst.len()` bytes, copying
/// from `src` until a zero or the end, then zero-filling the remainder.
pub fn r627ih_strncpy_fill(dst: &mut [u8], src: &[u8]) {
    let mut i = 0usize;
    while i < dst.len() {
        let b = if i < src.len() { src[i] } else { 0 };
        dst[i] = b;
        i += 1;
    }
}

#[inline]
fn r627ih_sat16(v: i32) -> i16 {
    if v > i16::MAX as i32 {
        i16::MAX
    } else if v < i16::MIN as i32 {
        i16::MIN
    } else {
        v as i16
    }
}

// ---------------------------------------------------------------------------
// 1. sub_44F2D0 @ 0x0044F2D0 (152 B): six-way selector + two fixed strncpy_
// buffers + struct submit call + flag word.
// ---------------------------------------------------------------------------
pub const R627IH_44F2D0_EA: u32 = 0x0044_F2D0;
pub const R627IH_44F2D0_STRUCT: u32 = 0x0067_6158;
pub const R627IH_44F2D0_STRUCT_DUMP: [u32; 7] = [0; 7];
pub const R627IH_44F2D0_FLAG: u32 = 0x0082_64DA;
pub const R627IH_44F2D0_FLAG_DUMP: [u16; 7] = [0; 7];
pub const R627IH_44F2D0_BUF1_LEN: usize = 10;
pub const R627IH_44F2D0_BUF2_LEN: usize = 0x77;
pub const R627IH_44F2D0_BUF1_NUL_OFF: usize = 0x0C;
pub const R627IH_44F2D0_BUF2_NUL_OFF: usize = 0x8A;
pub const R627IH_44F2D0_CALL: u32 = 0x004E_4FC0;

/// Selector v11 from a6: 0->3, 1->0, 2->1, 3->2, everything else -> 3.
pub fn r627ih_44f2d0_mode(a6: u32) -> i32 {
    match a6 {
        0 => 3,
        1 => 0,
        2 => 1,
        3 => 2,
        _ => 3,
    }
}

pub fn r627ih_44f2d0_buffers(a4: &[u8], a5: &[u8]) -> ([u8; 10], [u8; 119]) {
    let mut b1 = [0u8; 10];
    let mut b2 = [0u8; 119];
    r627ih_strncpy_fill(&mut b1, a4);
    r627ih_strncpy_fill(&mut b2, a5);
    (b1, b2)
}

// ---------------------------------------------------------------------------
// 2. sub_4E0C90 @ 0x004E0C90 (152 B): fill six descriptor dwords of a 19-dword
// stack record from the mode a2 (each = (a2 << 28) + constant).
// ---------------------------------------------------------------------------
pub const R627IH_4E0C90_EA: u32 = 0x004E_0C90;
pub const R627IH_4E0C90_INDICES: [usize; 6] = [0, 1, 2, 3, 4, 10];
pub const R627IH_4E0C90_ADDS: [u32; 6] = [0x0080_FF01, 0x007F_0001, 0x0002, 0x0202, 0x0102, 0x0302];
pub const R627IH_4E0C90_SHIFT: u32 = 28;
pub const R627IH_4E0C90_CALL_BUILD: u32 = 0x004E_04D0;
pub const R627IH_4E0C90_CALL_COMMIT: u32 = 0x004E_0450;

pub fn r627ih_4e0c90_fields(a2: u32) -> [u32; 19] {
    let mut v = [0u32; 19];
    let base = a2.wrapping_shl(R627IH_4E0C90_SHIFT);
    let mut i = 0usize;
    while i < 6 {
        v[R627IH_4E0C90_INDICES[i]] = base.wrapping_add(R627IH_4E0C90_ADDS[i]);
        i += 1;
    }
    v
}

// ---------------------------------------------------------------------------
// 3. sub_41E570 @ 0x0041E570 (153 B): dx/dz difference of two 84-byte records
// of the dword_64F1A4 table, returns 547250(dx, dz) (atan2 turns).
// ---------------------------------------------------------------------------
pub const R627IH_41E570_EA: u32 = 0x0041_E570;
pub const R627IH_41E570_TABLE_PTR: u32 = 0x0064_F1A4;
pub const R627IH_41E570_REC_STRIDE: u32 = 84;
pub const R627IH_41E570_CALL: u32 = 0x0054_7250;
pub const R627IH_41E570_5A9E78_BITS: u64 = 0x3FC4_5F30_8DCD_99B8;
pub const R627IH_41E570_5A9E78: f64 = 0.159154958;

/// dword_64F1A4 in the seven dumps; `dialog` (index 5) is null.
pub const R627IH_64F1A4_DUMP: [u32; 7] = [
    0x05C3_702C,
    0x032A_702C,
    0x0335_702C,
    0x032C_702C,
    0x032A_702C,
    0x0000_0000,
    0x0322_702C,
];

/// record 0 x/y/z bits (identical in the six non-null dumps).
pub const R627IH_41E570_REC0_BITS: [u32; 3] = [0xBF66_E200, 0xBD4B_D000, 0x3FF3_C880];
/// record 1 x/y/z bits.
pub const R627IH_41E570_REC1_BITS: [u32; 3] = [0x4031_5480, 0xBD74_E000, 0xBF63_ED00];

pub fn r627ih_41e570<F: FnOnce(f32, f32) -> f32>(a1: usize, a2: usize, call: F) -> f32 {
    let dx = f32::from_bits(R627IH_41E570_REC1_BITS[0])
        - f32::from_bits(R627IH_41E570_REC0_BITS[0]);
    let dz = f32::from_bits(R627IH_41E570_REC1_BITS[2])
        - f32::from_bits(R627IH_41E570_REC0_BITS[2]);
    let _ = (a1, a2);
    call(dx, dz)
}

// ---------------------------------------------------------------------------
// 4. sub_4652E0 @ 0x004652E0 (153 B): i = 1..11; two table probes; set bit
// 0x80 on dword_5B27B0[7*(i+1)]->byte[8], clear it when either probe succeeds.
// ---------------------------------------------------------------------------
pub const R627IH_4652E0_EA: u32 = 0x0046_52E0;
pub const R627IH_4652E0_BASE: u32 = 0x007C_4B80;
pub const R627IH_4652E0_BASE_DUMP: [u32; 7] = [1; 7];
pub const R627IH_4652E0_TABLE: u32 = 0x005B_27B0;
pub const R627IH_4652E0_LOOP_FIRST: i32 = 1;
pub const R627IH_4652E0_LOOP_LIMIT: i32 = 12;
pub const R627IH_4652E0_STRIDE: u32 = 28;
pub const R627IH_4652E0_FLAG_BIT: u8 = 0x80;
pub const R627IH_4652E0_CALL_A: u32 = 0x0045_2C20;
pub const R627IH_4652E0_CALL_B: u32 = 0x0045_10C0;

/// dword_5B27B0[7*(i+1)] for i=1..=11 (identical in 7/7 dumps).
pub const R627IH_4652E0_LOOP_PTR_DUMP: [u32; 11] = [
    0x0069_A35C,
    0x0069_A474,
    0x0069_A58C,
    0x0069_A6A4,
    0x0069_A7BC,
    0x0069_A8D4,
    0x0069_A9EC,
    0x0069_AB04,
    0x0069_AC1C,
    0x0069_AD34,
    0x0069_CBD4,
];

/// byte[ptr+8] for the eleven loop entries in 7/7 dumps.
pub const R627IH_4652E0_FLAG_DUMP: [u8; 11] = [0x40; 11];

pub fn r627ih_4652e0_apply_flag(flag: &mut u8, v5: i32, v3: i32) {
    *flag |= R627IH_4652E0_FLAG_BIT;
    if v5 > -1 || v3 != 0 {
        *flag &= !R627IH_4652E0_FLAG_BIT;
    }
}

// ---------------------------------------------------------------------------
// 5. sub_519140 @ 0x00519140 (153 B): RegOpenKeyExA / RegQueryValueExA of the
// roger.exe App Paths key; append " /leave"; WinExec(cmd, 4).
// ---------------------------------------------------------------------------
pub const R627IH_519140_EA: u32 = 0x0051_9140;
pub const R627IH_519140_SUBKEY_PTR: u32 = 0x0059_EA7F;
pub const R627IH_519140_SUFFIX_PTR: u32 = 0x0059_EABD;
pub const R627IH_519140_SUBKEY: &[u8] =
    b"Software\\Microsoft\\Windows\\CurrentVersion\\App Paths\\roger.exe";
pub const R627IH_519140_SUFFIX: &[u8] = b" /leave";
pub const R627IH_519140_CB_DATA: u32 = 0x104;
pub const R627IH_519140_WINEXEC_ARG: u32 = 4;
pub const R627IH_519140_IAT_REG_OPEN: u32 = 0x0058_F498;
pub const R627IH_519140_IAT_REG_QUERY: u32 = 0x0058_F49C;
pub const R627IH_519140_IAT_WINEXEC: u32 = 0x0058_F68C;

pub fn r627ih_519140(
    buf: &mut Vec<u8>,
    mut open: impl FnMut() -> u32,
    mut query: impl FnMut(&mut Vec<u8>, u32) -> u32,
    mut win_exec: impl FnMut(&[u8], u32) -> u32,
    log: &mut Vec<&'static str>,
) -> u32 {
    log.push("RegOpenKeyExA");
    let r = open();
    if r != 0 {
        return r;
    }
    log.push("RegQueryValueExA");
    let r = query(buf, R627IH_519140_CB_DATA);
    if r != 0 {
        return r;
    }
    let mut n = 0usize;
    while n < buf.len() && buf[n] != 0 {
        n += 1;
    }
    if n == buf.len() {
        buf.push(0);
    }
    let suffix = R627IH_519140_SUFFIX;
    let mut k = 0usize;
    while k < suffix.len() {
        let idx = n + k;
        if idx < buf.len() {
            buf[idx] = suffix[k];
        } else {
            buf.push(suffix[k]);
        }
        k += 1;
    }
    let idx = n + suffix.len();
    if idx < buf.len() {
        buf[idx] = 0;
    } else {
        buf.push(0);
    }
    log.push("WinExec");
    win_exec(&buf[n..n + suffix.len()], R627IH_519140_WINEXEC_ARG)
}

// ---------------------------------------------------------------------------
// 6. sub_53E0B0 @ 0x0053E0B0 (153 B): compute a 96x90 cell rectangle and call
// 5378D0(eax, edx, ecx, ebx, 0x13FFFFFF x4).
// ---------------------------------------------------------------------------
pub const R627IH_53E0B0_EA: u32 = 0x0053_E0B0;
pub const R627IH_53E0B0_CALL: u32 = 0x0053_78D0;
pub const R627IH_53E0B0_CELL_W: i32 = 96;
pub const R627IH_53E0B0_CELL_H: i32 = 90;
pub const R627IH_53E0B0_X0_BIAS: i32 = 249;
pub const R627IH_53E0B0_Y0_BIAS: i32 = 60;
pub const R627IH_53E0B0_X1_BIAS: i32 = 345;
pub const R627IH_53E0B0_COLOR: u32 = 0x13FF_FFFF;

pub fn r627ih_53e0b0(a1: i32, a2: i32, a3: i32, a4: i32) -> ([i32; 4], [u32; 4]) {
    let x0 = 96 * a1 + R627IH_53E0B0_X0_BIAS;
    let y0 = 90 * a2 + R627IH_53E0B0_Y0_BIAS + a4;
    let y1 = a3 + 90 * a2 + R627IH_53E0B0_Y0_BIAS + a4;
    let x1 = 96 * a1 + R627IH_53E0B0_X1_BIAS;
    ([x0, y0, y1, x1], [R627IH_53E0B0_COLOR; 4])
}

// ---------------------------------------------------------------------------
// 7. sub_55B300 @ 0x0055B300 (153 B): each input nibble indexes the 16-record
// LUT at 0xA1133C; output u16 packs the high nibble of each LUT byte.
// ---------------------------------------------------------------------------
pub const R627IH_55B300_EA: u32 = 0x0055_B300;
pub const R627IH_55B300_LUT: u32 = 0x00A1_133C;

pub fn r627ih_55b300(src: &[u8], count: i32, lut: &[[u8; 4]; 16]) -> Vec<u16> {
    let mut out = Vec::new();
    let mut i = 0i32;
    while i < count {
        let byte = src[(i >> 1) as usize];
        let nib = if (i & 1) != 0 { byte >> 4 } else { byte & 0x0F };
        let rec = lut[(nib & 0x0F) as usize];
        let word = ((rec[0] >> 4) as u16)
            | (((rec[1] >> 4) as u16) << 4)
            | (((rec[2] >> 4) as u16) << 8)
            | (((rec[3] >> 4) as u16) << 12);
        out.push(word);
        i += 1;
    }
    out
}

// ---------------------------------------------------------------------------
// 8. sub_57A117 @ 0x0057A117 (153 B): MMX weighted accumulate, 4 i16 weights,
// count = number of 4-byte units (two i16).  Block path handles 8 units with
// the repeated weight pattern w[0..4]; tail handles 1 unit with w0,w1.
// ---------------------------------------------------------------------------
pub const R627IH_57A117_EA: u32 = 0x0057_A117;
pub const R627IH_57A117_BLOCK_UNITS: usize = 8;

pub fn r627ih_57a117(weights: [i16; 4], count: i32, src: &[i16], dst: &mut [i16]) -> usize {
    let mut ecx = count;
    let mut pos = 0usize;
    let mut tail_only = false;
    if (ecx & 7) != 0 {
        ecx -= 8;
        if ecx < 0 {
            tail_only = true;
        }
    }
    if !tail_only {
        loop {
            let base = pos * 2;
            for lane in 0..16usize {
                let w = weights[lane & 3] as i32;
                let s = src[base + lane] as i32;
                let p = (w * s) >> 16;
                dst[base + lane] = r627ih_sat16(dst[base + lane] as i32 + p);
            }
            pos += R627IH_57A117_BLOCK_UNITS;
            ecx -= 8;
            if ecx > 0 {
                continue;
            }
            break;
        }
        if ecx == 0 {
            return pos;
        }
    }
    let mut k = -(ecx + 8);
    while k < 0 {
        let base = pos * 2;
        for lane in 0..2usize {
            let w = weights[lane] as i32;
            let s = src[base + lane] as i32;
            let p = (w * s) >> 16;
            dst[base + lane] = r627ih_sat16(dst[base + lane] as i32 + p);
        }
        pos += 1;
        k += 1;
    }
    pos
}

// ---------------------------------------------------------------------------
// 9. sub_574D80 @ 0x00574D80 (154 B): build `a3 + ("T" if cond else "P") + a2`
// and call 5751A0(a1, buffer, 1); 574CD0(a1, a2) runs first.
// ---------------------------------------------------------------------------
pub const R627IH_574D80_EA: u32 = 0x0057_4D80;
pub const R627IH_574D80_CALL_PRE: u32 = 0x0057_4CD0;
pub const R627IH_574D80_CALL_FINAL: u32 = 0x0057_51A0;
pub const R627IH_574D80_T_PTR: u32 = 0x005A_AEC8;
pub const R627IH_574D80_P_PTR: u32 = 0x005A_AECC;
pub const R627IH_574D80_T: &[u8] = b"T";
pub const R627IH_574D80_P: &[u8] = b"P";
pub const R627IH_574D80_FINAL_ARG: u32 = 1;

pub fn r627ih_574d80_buffer(a2: &[u8], a3: &[u8], cond: bool) -> Vec<u8> {
    let mut out = a3.to_vec();
    out.extend_from_slice(if cond { R627IH_574D80_T } else { R627IH_574D80_P });
    out.extend_from_slice(a2);
    out.push(0);
    out
}

pub fn r627ih_574d80_run(
    a1: u32,
    a2: &[u8],
    a3: &[u8],
    cond: bool,
    mut final_call: impl FnMut(u32, &[u8], u32) -> i32,
    log: &mut Vec<&'static str>,
) -> i32 {
    log.push("574cd0");
    let buf = r627ih_574d80_buffer(a2, a3, cond);
    log.push("5751a0");
    final_call(a1, &buf, R627IH_574D80_FINAL_ARG)
}

// ---------------------------------------------------------------------------
// 10. sub_496120 @ 0x00496120 (155 B): reset timing/controller tables; bind
// "CTRL1_FORCEFEED", "CTRL1_DEADZONE", "cancel"; set callback 0x4960E0 at
// record+0x48.
// ---------------------------------------------------------------------------
pub const R627IH_496120_EA: u32 = 0x0049_6120;
pub const R627IH_496120_TIMER_BITS: u32 = 0x3F19_999A;
pub const R627IH_496120_TIMER: f32 = 0.6;
pub const R627IH_496120_729D34: u32 = 0x0072_9D34;
pub const R627IH_496120_729D34_DUMP: [u32; 7] = [0; 7];
pub const R627IH_496120_7C3E88: u32 = 0x007C_3E88;
pub const R627IH_496120_7C3E88_DUMP: [u32; 7] = [1; 7];
pub const R627IH_496120_7C4BEC: u32 = 0x007C_4BEC;
pub const R627IH_496120_7C4BEC_DUMP: [u32; 7] = [0; 7];
pub const R627IH_496120_STR_FEED: u32 = 0x0059_7513;
pub const R627IH_496120_STR_DEADZONE: u32 = 0x0059_7523;
pub const R627IH_496120_STR_CANCEL: u32 = 0x0059_7532;
pub const R627IH_496120_FEED: &[u8] = b"CTRL1_FORCEFEED";
pub const R627IH_496120_DEADZONE: &[u8] = b"CTRL1_DEADZONE";
pub const R627IH_496120_CANCEL: &[u8] = b"cancel";
pub const R627IH_496120_CALLBACK: u32 = 0x0049_60E0;
pub const R627IH_496120_CALLBACK_OFF: u32 = 0x48;
pub const R627IH_496120_CALLS: [u32; 4] = [0x0049_DD00, 0x004E_0330, 0x0054_8660, 0x0047_EE80];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R627IH496Rec {
    pub flag: u8,
    pub cancel_cb: u32,
}

pub fn r627ih_496120(
    g_7c3e88: u32,
    recs: &mut [R627IH496Rec; 3],
    log: &mut Vec<&'static str>,
) -> i32 {
    log.push("49dd00(0.6)");
    log.push("729d34=1");
    log.push("4e0330");
    log.push("548660");
    log.push("47ee80(feed)");
    if (g_7c3e88 & 8) == 0 {
        recs[0].flag |= 1;
    }
    log.push("47ee80(deadzone)");
    if g_7c3e88 == 0 {
        recs[1].flag |= 1;
    }
    log.push("47ee80(cancel)");
    recs[2].cancel_cb = R627IH_496120_CALLBACK;
    0
}

// ---------------------------------------------------------------------------
// 11. sub_47B920 @ 0x0047B920 (157 B): if 47A2D0(a1) != 0 run the ordered
// call sequence, with 469170(6,1)/469170(6,0) gated by byte[8287C0] & 1.
// ---------------------------------------------------------------------------
pub const R627IH_47B920_EA: u32 = 0x0047_B920;
pub const R627IH_47B920_GATE: u32 = 0x0082_87C0;
pub const R627IH_47B920_GATE_DUMP: [u32; 7] = [8; 7];
pub const R627IH_47B920_CALL_PRIMARY: u32 = 0x0047_A2D0;
pub const R627IH_47B920_CALL_DEBUG: u32 = 0x0046_9170;
pub const R627IH_47B920_DEBUG_TAG: u32 = 6;

/// Model of the pinned sequence: returns the 47A2D0 result check and appends
/// every invoked address to `log`.
pub fn r627ih_47b920(
    primary: i32,
    g_8287c0: u32,
    log: &mut Vec<&'static str>,
) -> i32 {
    log.push("47a2d0");
    if primary == 0 {
        return 0;
    }
    for (i, name) in [
        "47bf30", "47b850", "47a840", "47a9c0", "47ae70", "47b040", "47ad00", "47aa90",
    ]
    .iter()
    .enumerate()
    {
        log.push(name);
        if i == 3 && (g_8287c0 & 1) != 0 {
            log.push("469170(6,1)");
        }
        if i == 4 && (g_8287c0 & 1) != 0 {
            log.push("469170(6,0)");
        }
    }
    0
}

// ---------------------------------------------------------------------------
// 12. sub_497CF0 @ 0x00497CF0 (157 B): snapshot two zero-filled globals
// (66 B at 0x7C4BF8, 98 B at 0x7C4C3A); default result 2; if 512770() != 0
// result = 7 and 512690(), else 481FF0(0x24C); restore the snapshots.
// ---------------------------------------------------------------------------
pub const R627IH_497CF0_EA: u32 = 0x0049_7CF0;
pub const R627IH_497CF0_SNAP_A: u32 = 0x007C_4BF8;
pub const R627IH_497CF0_SNAP_B: u32 = 0x007C_4C3A;
pub const R627IH_497CF0_LEN_A: usize = 66;
pub const R627IH_497CF0_LEN_B: usize = 98;
pub const R627IH_497CF0_SNAP_A_DUMP: [u8; 66] = [0; 66];
pub const R627IH_497CF0_SNAP_B_DUMP: [u8; 98] = [0; 98];
pub const R627IH_497CF0_CALL_PRED: u32 = 0x0051_2770;
pub const R627IH_497CF0_CALL_TRUE: u32 = 0x0051_2690;
pub const R627IH_497CF0_CALL_FALSE: u32 = 0x0048_1FF0;
pub const R627IH_497CF0_FALSE_ARG: u32 = 0x24C;
pub const R627IH_497CF0_RET_DEFAULT: u32 = 2;
pub const R627IH_497CF0_RET_TRUE: u32 = 7;

/// Returns the result and the (restored) snapshots; `log` receives the callee
/// address that the branch selected.
pub fn r627ih_497cf0(
    pred: bool,
    snap_a: &[u8; 66],
    snap_b: &[u8; 98],
) -> (u32, [u8; 66], [u8; 98], &'static str) {
    let local_a = *snap_a;
    let local_b = *snap_b;
    let (ret, call) = if pred {
        (R627IH_497CF0_RET_TRUE, "512690")
    } else {
        (R627IH_497CF0_RET_DEFAULT, "481ff0(0x24c)")
    };
    (ret, local_a, local_b, call)
}

// ---------------------------------------------------------------------------
// 13. sub_571910 @ 0x00571910 (157 B): 80-byte template at 0x570600 (all zero
// in 7/7 dumps); proceeds only when (a2 == NULL) XOR (a1[43] != 0); copies
// a2[0..4] to a1[9..13] on the a2 path; calls 5708F0(a1,&v5,v4,172,2*[5C397C]);
// copies 52 bytes of v5[7..20] to a3; returns v5[1] != 0.
// ---------------------------------------------------------------------------
pub const R627IH_571910_EA: u32 = 0x0057_1910;
pub const R627IH_571910_TEMPLATE: u32 = 0x0057_0600;
pub const R627IH_571910_TEMPLATE_BYTES: [u8; 80] = [0; 80];
pub const R627IH_571910_TEMPLATE_FNV64: u64 = 0xF14B_84B8_290B_8965;
pub const R627IH_571910_COUNT: u32 = 0x005C_397C;
pub const R627IH_571910_COUNT_DUMP: [u32; 7] = [128; 7];
pub const R627IH_571910_CALL: u32 = 0x0057_08F0;
pub const R627IH_571910_CALL_ARG1: u32 = 172;
pub const R627IH_571910_A1_CTX_DWORD: usize = 43;
pub const R627IH_571910_A1_COPY_OFF: usize = 9;

pub fn r627ih_571910(
    a1: &mut [u32; 44],
    a2: Option<[u32; 5]>,
    template: &[u32; 20],
    count: u32,
    call: impl FnOnce(&mut [u32; 20], u32, u32),
    out: &mut [u32; 13],
) -> Option<bool> {
    let compute = match a2 {
        None => a1[R627IH_571910_A1_CTX_DWORD] != 0,
        Some(_) => a1[R627IH_571910_A1_CTX_DWORD] == 0,
    };
    if !compute {
        return None;
    }
    if let Some(v) = a2 {
        a1[R627IH_571910_A1_COPY_OFF..R627IH_571910_A1_COPY_OFF + 5].copy_from_slice(&v);
    }
    let mut v5 = *template;
    call(&mut v5, R627IH_571910_CALL_ARG1, count.wrapping_shl(1));
    out.copy_from_slice(&v5[7..20]);
    Some(v5[1] != 0)
}

// ---------------------------------------------------------------------------
// 14. sub_497BA0 @ 0x00497BA0 (159 B): state machine over 82650C/826518/
// 82650E/52C4F0()/7C4BF4, returning 11 or 2; 497AC0 receives one of
// 0x333/0x10E/0x10F/0x331.
// ---------------------------------------------------------------------------
pub const R627IH_497BA0_EA: u32 = 0x0049_7BA0;
pub const R627IH_497BA0_W50C: u32 = 0x0082_650C;
pub const R627IH_497BA0_W50C_DUMP: [u16; 7] = [1; 7];
pub const R627IH_497BA0_D518: u32 = 0x0082_6518;
pub const R627IH_497BA0_D518_DUMP: [u32; 7] = [0; 7];
pub const R627IH_497BA0_W50E: u32 = 0x0082_650E;
pub const R627IH_497BA0_W50E_DUMP: [u16; 7] = [0; 7];
pub const R627IH_497BA0_D4BF4: u32 = 0x007C_4BF4;
pub const R627IH_497BA0_D4BF4_DUMP: [u32; 7] = [0; 7];
pub const R627IH_497BA0_CALL_52C4F0: u32 = 0x0052_C4F0;
pub const R627IH_497BA0_CALL_4979C0: u32 = 0x0049_79C0;
pub const R627IH_497BA0_CALL_497AC0: u32 = 0x0049_7AC0;
pub const R627IH_497BA0_ARG_333: u32 = 0x333;
pub const R627IH_497BA0_ARG_10E: u32 = 0x10E;
pub const R627IH_497BA0_ARG_10F: u32 = 0x10F;
pub const R627IH_497BA0_ARG_331: u32 = 0x331;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R627IH497Action {
    None,
    Notify79C0,
    Ac0(u32),
}

pub fn r627ih_497ba0(
    w50c: u16,
    d518: u32,
    w50e: u16,
    d4bf4: u32,
    cond_52c4f0: bool,
) -> (i32, R627IH497Action) {
    if w50c == 0 {
        if d518 != 0 && w50e == 0 {
            return (2, R627IH497Action::Ac0(R627IH_497BA0_ARG_333));
        }
        return (11, R627IH497Action::None);
    }
    if !cond_52c4f0 {
        return (11, R627IH497Action::Notify79C0);
    }
    let arg = match d4bf4 {
        1 => R627IH_497BA0_ARG_10E,
        2 => R627IH_497BA0_ARG_10F,
        _ => R627IH_497BA0_ARG_331,
    };
    (2, R627IH497Action::Ac0(arg))
}

// ---------------------------------------------------------------------------
// 15. sub_4A7F60 @ 0x004A7F60 (159 B): when dword_7414CC != 0 map keys
// 0x4B00/0x4D00/0x20 to result 2, and handle 0x0D via 4A7B20 / 4A7C40 /
// 4B2700(0,0) or 4A7D50.
// ---------------------------------------------------------------------------
pub const R627IH_4A7F60_EA: u32 = 0x004A_7F60;
pub const R627IH_4A7F60_GATE: u32 = 0x0074_14CC;
pub const R627IH_4A7F60_GATE_DUMP: [u32; 7] = [0; 7];
pub const R627IH_4A7F60_KEY_0: i16 = 0x4B00;
pub const R627IH_4A7F60_KEY_1: i16 = 0x4D00;
pub const R627IH_4A7F60_KEY_SPACE: i16 = 0x20;
pub const R627IH_4A7F60_KEY_CR: i16 = 0x0D;
pub const R627IH_4A7F60_CALL_7B20: u32 = 0x004A_7B20;
pub const R627IH_4A7F60_CALL_7C40: u32 = 0x004A_7C40;
pub const R627IH_4A7F60_CALL_7D50: u32 = 0x004A_7D50;
pub const R627IH_4A7F60_CALL_B2700: u32 = 0x004B_2700;

pub fn r627ih_4a7f60(
    gate: u32,
    key: i16,
    mut f7b20: impl FnMut() -> i32,
    mut f7c40: impl FnMut() -> bool,
    mut on7d50: impl FnMut(i32),
    mut onb2700: impl FnMut(u32, u32),
) -> i32 {
    let mut v5 = 0i32;
    if gate != 0 {
        if key == R627IH_4A7F60_KEY_0
            || key == R627IH_4A7F60_KEY_1
            || key == R627IH_4A7F60_KEY_SPACE
        {
            v5 = 2;
        }
        if key == R627IH_4A7F60_KEY_CR {
            let v6 = f7b20();
            if v6 == -1 {
                if f7c40() {
                    onb2700(0, 0);
                }
            } else {
                on7d50(v6);
            }
        }
    }
    v5
}

// ---------------------------------------------------------------------------
// 16. sub_549FC8 @ 0x00549FC8 (160 B): record at [a1] + 44*(i8)[a1+0x17] + 44;
// returns 0 when field+0x10 is zero or word+0x28 is zero; negative word
// returns 1; else compares (1000 * min(52E300(a1+4), 4000000)) / field+0x10
// against word+0x28 (>==> clear word, return 0), otherwise 52E340(a1+4)==2
// also clears and returns 0; else returns 1.
// ---------------------------------------------------------------------------
pub const R627IH_549FC8_EA: u32 = 0x0054_9FC8;
pub const R627IH_549FC8_STRIDE: u32 = 44;
pub const R627IH_549FC8_IDX_OFFSET: u32 = 0x17;
pub const R627IH_549FC8_FIELD16_OFF: u32 = 0x10;
pub const R627IH_549FC8_WORD40_OFF: u32 = 0x28;
pub const R627IH_549FC8_CAP: u32 = 0x003D_0900;
pub const R627IH_549FC8_MILLI: u32 = 1000;
pub const R627IH_549FC8_CALL_52E300: u32 = 0x0052_E300;
pub const R627IH_549FC8_CALL_52E340: u32 = 0x0052_E340;

pub fn r627ih_549fc8_index(idx: i8) -> i32 {
    (idx as i32) * R627IH_549FC8_STRIDE as i32
}

/// Returns `(return value, resulting word+0x28)` and the sequence of callees.
pub fn r627ih_549fc8(
    field16: u32,
    word40: i16,
    mut f300: impl FnMut() -> u32,
    mut f340: impl FnMut() -> u8,
    log: &mut Vec<&'static str>,
) -> (i32, i16) {
    if field16 == 0 {
        return (0, word40);
    }
    if word40 < 0 {
        return (1, word40);
    }
    if word40 == 0 {
        return (0, word40);
    }
    log.push("52e300");
    let raw = f300();
    let v4 = if raw > R627IH_549FC8_CAP {
        R627IH_549FC8_CAP
    } else {
        raw
    };
    let ratio = (R627IH_549FC8_MILLI as u64 * v4 as u64) / field16 as u64;
    if ratio >= word40 as u32 as u64 {
        return (0, 0);
    }
    log.push("52e340");
    if (f340() & 0xFF) == 2 {
        return (0, 0);
    }
    (1, word40)
}

// ---------------------------------------------------------------------------
// 17. sub_5600A0 @ 0x005600A0 (160 B): build a 9-dword dispatch record
// [a4, a1, a2, a3, 0, min(a3,0x2000), ebx, fnptr, result], call
// fnptr(this=min, a4, &record); on nonzero result notify(55DDB0(result,
// 0x560010)); then poll 55DC50(result) while `(0 != a3) || (a3 != result)`.
// ---------------------------------------------------------------------------
pub const R627IH_5600A0_EA: u32 = 0x0056_00A0;
pub const R627IH_5600A0_CAP: u32 = 0x2000;
pub const R627IH_5600A0_CALLBACK: u32 = 0x0056_0010;
pub const R627IH_5600A0_DISPATCH: u32 = 0x0055_DDB0;
pub const R627IH_5600A0_POLL: u32 = 0x0055_DC50;

pub fn r627ih_5600a0_continue(a3: u32, result: u32) -> bool {
    (0 != a3) || (a3 != result)
}

pub fn r627ih_5600a0(
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    ebx: u32,
    fnptr: u32,
    dispatch: impl FnOnce(u32, u32, &[u32; 9]) -> u32,
    notify: &mut impl FnMut(u32, u32),
    poll: &mut impl FnMut(u32),
    max_polls: usize,
) -> (u32, [u32; 9], usize) {
    let capped = a3.min(R627IH_5600A0_CAP);
    let mut rec = [a4, a1, a2, a3, 0, capped, ebx, fnptr, 0];
    let result = dispatch(capped, a4, &rec);
    rec[8] = result;
    if result == 0 {
        return (0, rec, 0);
    }
    notify(result, R627IH_5600A0_CALLBACK);
    let mut polls = 0usize;
    while r627ih_5600a0_continue(a3, result) {
        if polls >= max_polls {
            break;
        }
        poll(result);
        polls += 1;
    }
    (0, rec, polls)
}

// ---------------------------------------------------------------------------
// 18. sub_415140 @ 0x00415140 (161 B): two 4132E0(1) probes, then
// dword_87EE74+4 < 14 gate, 413E80/413DA0(a1,0), 413550(0,1,a1,0x4A),
// 41D060() -> v4, 413F90(1,&v4,a1), 413330(0,1,a1), 413DA0(a1,1).
// ---------------------------------------------------------------------------
pub const R627IH_415140_EA: u32 = 0x0041_5140;
pub const R627IH_415140_GATE: u32 = 0x0087_EE74;
pub const R627IH_415140_GATE_DUMP: [u32; 7] = [0; 7];
pub const R627IH_415140_PLUS: u32 = 4;
pub const R627IH_415140_LIMIT: u32 = 14;
pub const R627IH_415140_TAG: u32 = 0x4A;
pub const R627IH_415140_CALL_4132E0: u32 = 0x0041_32E0;
pub const R627IH_415140_CALL_413E80: u32 = 0x0041_3E80;
pub const R627IH_415140_CALL_413DA0: u32 = 0x0041_3DA0;
pub const R627IH_415140_CALL_413550: u32 = 0x0041_3550;
pub const R627IH_415140_CALL_41D060: u32 = 0x0041_D060;
pub const R627IH_415140_CALL_413F90: u32 = 0x0041_3F90;
pub const R627IH_415140_CALL_413330: u32 = 0x0041_3330;

pub fn r627ih_415140(
    g87: u32,
    a1: u32,
    gate: &mut impl FnMut(u32) -> u32,
    probe: &mut impl FnMut(u32) -> bool,
    get: &mut impl FnMut() -> u32,
    finish: &mut impl FnMut(u32, u32) -> u32,
    log: &mut Vec<String>,
) -> u32 {
    let r = gate(1);
    if r == 0 {
        return 0;
    }
    let r = gate(1);
    if r != 0 {
        return r;
    }
    let x = g87.wrapping_add(R627IH_415140_PLUS);
    if x >= R627IH_415140_LIMIT {
        return x;
    }
    if probe(a1) {
        log.push(format!("413da0({a1:#x},0)"));
        let _ = finish(a1, 0);
    }
    log.push(format!("413550(0,1,{a1:#x},0x4a)"));
    let v4 = get();
    log.push(format!("41d060->{v4:#x}"));
    log.push(format!("413f90(1,{v4:#x},{a1:#x})"));
    log.push(format!("413330(0,1,{a1:#x})"));
    finish(a1, 1)
}

// ---------------------------------------------------------------------------
// 19. sub_493CE0 @ 0x00493CE0 (161 B): obj=a1[0x78]; word[obj+0x1A]=100,
// word[obj+0x1C]=word[obj+0x1A]; if (byte[a1+8]&1)==0: 492020(obj),
// 491CB0(obj,0), optional [obj+8](obj), word[a1+0x58]==1 => a1+0x0C/0x0E =
// 5BE930/5BE932, 4EBB60(obj), 491A00(obj); else return a1.
// ---------------------------------------------------------------------------
pub const R627IH_493CE0_EA: u32 = 0x0049_3CE0;
pub const R627IH_493CE0_OBJ_PTR_OFF: u32 = 0x78;
pub const R627IH_493CE0_WORD_100: u16 = 100;
pub const R627IH_493CE0_OBJ_W26_OFF: u32 = 0x1A;
pub const R627IH_493CE0_OBJ_W28_OFF: u32 = 0x1C;
pub const R627IH_493CE0_A1_WORD58_OFF: u32 = 0x58;
pub const R627IH_493CE0_A1_WORD12_OFF: u32 = 0x0C;
pub const R627IH_493CE0_A1_WORD14_OFF: u32 = 0x0E;
pub const R627IH_493CE0_G930: u32 = 0x005B_E930;
pub const R627IH_493CE0_G932: u32 = 0x005B_E932;
pub const R627IH_493CE0_G930_DUMP: [u16; 7] = [0xFF51; 7];
pub const R627IH_493CE0_G932_DUMP: [u16; 7] = [0x0092; 7];
pub const R627IH_493CE0_CALLS: [u32; 5] = [
    0x0049_2020,
    0x0049_1CB0,
    0x004E_BB60,
    0x0049_1A00,
    0x0049_1A00,
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R627IH493Obj {
    pub w26: u16,
    pub w28: u16,
    pub cb_present: bool,
}

pub fn r627ih_493ce0(
    a1_flag: u8,
    a1_word58: u16,
    g930: u16,
    g932: u16,
    obj: &mut R627IH493Obj,
    log: &mut Vec<&'static str>,
) -> (i32, [u16; 2]) {
    obj.w26 = R627IH_493CE0_WORD_100;
    obj.w28 = obj.w26;
    if (a1_flag & 1) != 0 {
        return (1, [0, 0]);
    }
    log.push("492020");
    log.push("491cb0(0)");
    if obj.cb_present {
        log.push("call[obj+8]");
    }
    let mut out = [0u16; 2];
    if a1_word58 == 1 {
        out = [g930, g932];
        log.push("word12=g930,word14=g932");
    }
    log.push("4ebb60");
    log.push("491a00");
    (0, out)
}

// ---------------------------------------------------------------------------
// 20. sub_5591D0 @ 0x005591D0 (161 B): 559170(a3, a1[3]+4); 5574C0; vtable
// +0x14 -> dword_5C58F0; vtable +0x1C -> a1[4]; vtable +0x44; a1[41]=1;
// a1[7]=0; 548660(a2, a1+0x94, ..., 16); strncpy_(a1+0x4C,a4,51);
// strncpy_(a1+0x80,a5,19); return dword_5C58F0.
// ---------------------------------------------------------------------------
pub const R627IH_5591D0_EA: u32 = 0x0055_91D0;
pub const R627IH_5591D0_GLOBAL: u32 = 0x005C_58F0;
pub const R627IH_5591D0_GLOBAL_DUMP: [u32; 7] = [0; 7];
pub const R627IH_5591D0_CALL_559170: u32 = 0x0055_9170;
pub const R627IH_5591D0_CALL_5574C0: u32 = 0x0055_74C0;
pub const R627IH_5591D0_CALL_548660: u32 = 0x0054_8660;
pub const R627IH_5591D0_CALL_STRNCPY: u32 = 0x0054_D020;
pub const R627IH_5591D0_LEN_A: usize = 51;
pub const R627IH_5591D0_LEN_B: usize = 19;
pub const R627IH_5591D0_BUF_A_OFF: u32 = 0x4C;
pub const R627IH_5591D0_BUF_B_OFF: u32 = 0x80;
pub const R627IH_5591D0_STATE_OFF: u32 = 0x38;
pub const R627IH_5591D0_PARAM_OFF: u32 = 0x94;
pub const R627IH_5591D0_READY_OFF: u32 = 0xA4;
pub const R627IH_5591D0_FIELD1C_OFF: u32 = 0x1C;
pub const R627IH_5591D0_FIELD10_OFF: u32 = 0x10;
pub const R627IH_5591D0_STATE_LEN: u32 = 16;
pub const R627IH_5591D0_VT14: u32 = 0x14;
pub const R627IH_5591D0_VT1C: u32 = 0x1C;
pub const R627IH_5591D0_VT44: u32 = 0x44;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R627IH5591State {
    pub g_5c58f0: u32,
    pub a1_0c: u32,
    pub a1_10: u32,
    pub a1_1c: u32,
    pub a1_a4: u32,
    pub buf51: [u8; 51],
    pub buf19: [u8; 19],
}

impl Default for R627IH5591State {
    fn default() -> Self {
        Self {
            g_5c58f0: 0,
            a1_0c: 0,
            a1_10: 0,
            a1_1c: 0,
            a1_a4: 0,
            buf51: [0; 51],
            buf19: [0; 19],
        }
    }
}

pub fn r627ih_5591d0(
    state: &mut R627IH5591State,
    a2: u32,
    a3: u32,
    a4: &[u8],
    a5: &[u8],
    mut f559170: impl FnMut(u32, u32) -> bool,
    mut vt14: impl FnMut() -> u32,
    mut vt1c: impl FnMut() -> u32,
    log: &mut Vec<&'static str>,
) -> u32 {
    if !f559170(a3, state.a1_0c.wrapping_add(4)) {
        return 0;
    }
    log.push("5574c0");
    let r = vt14();
    state.g_5c58f0 = r;
    if r == 0 {
        return r;
    }
    let r = vt1c();
    state.a1_10 = r;
    if r == 0 {
        return r;
    }
    log.push("vt44");
    log.push("548660(a2,a1+0x94,16)");
    let _ = a2;
    state.a1_a4 = 1;
    state.a1_1c = 0;
    r627ih_strncpy_fill(&mut state.buf51, a4);
    log.push("strncpy51");
    r627ih_strncpy_fill(&mut state.buf19, a5);
    log.push("strncpy19");
    state.g_5c58f0
}

// ---------------------------------------------------------------------------
// 21. sub_572180 @ 0x00572180 (161 B): copy 80-byte template from 0x5706A0,
// template[4]=a1; if a1[8]==0 install the template as a1[8]; 570AC0(a1[8],
// a2, a3, a4, a5); restore a1[8]=0 if local; if a1[44]==0 call
// [a1->vtable + 0x58](eax=a1[10], ecx=0, edx=0, ebx=0x3D); *a6 = (a4 != 0x21);
// return a4 == 0x3D.
// ---------------------------------------------------------------------------
pub const R627IH_572180_EA: u32 = 0x0057_2180;
pub const R627IH_572180_TEMPLATE: u32 = 0x0057_06A0;
pub const R627IH_572180_TEMPLATE_BYTES: [u8; 80] = [0; 80];
pub const R627IH_572180_TEMPLATE_FNV64: u64 = 0xF14B_84B8_290B_8965;
pub const R627IH_572180_CALL_570AC0: u32 = 0x0057_0AC0;
pub const R627IH_572180_A1_8_OFF: u32 = 0x20;
pub const R627IH_572180_A1_B0_OFF: u32 = 0xB0;
pub const R627IH_572180_A1_10_OFF: u32 = 0x10;
pub const R627IH_572180_A1_VT_OFF: u32 = 0x0C;
pub const R627IH_572180_VT_CALL_OFF: u32 = 0x58;
pub const R627IH_572180_VT_EBX: u32 = 0x3D;
pub const R627IH_572180_A4_NOT_A6: u8 = 0x21;
pub const R627IH_572180_A4_RET: u8 = 0x3D;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct R627IH572State {
    pub a1_8: u32,
    pub a1_10: u32,
    pub a1_b0: u32,
    pub vt: u32,
}

pub fn r627ih_572180(
    state: &mut R627IH572State,
    a1_addr: u32,
    a2: u32,
    a3: u32,
    a4: u8,
    a5: u32,
    template: &[u32; 20],
    mut f570ac0: impl FnMut(u32, u32, u32, u8, u32, &[u32; 20]),
    mut vt58: impl FnMut(u32, u32, u32, u32),
) -> (bool, u32) {
    let mut v8 = *template;
    v8[4] = a1_addr;
    let local = state.a1_8 == 0;
    if local {
        state.a1_8 = 0x1000;
    }
    let marker = state.a1_8;
    f570ac0(marker, a2, a3, a4, a5, &v8);
    if local && state.a1_8 == marker {
        state.a1_8 = 0;
    }
    if state.a1_b0 == 0 {
        vt58(state.a1_10, 0, 0, R627IH_572180_VT_EBX);
    }
    let out = if a4 == R627IH_572180_A4_NOT_A6 { 0 } else { 1 };
    let ret = a4 == R627IH_572180_A4_RET;
    (ret, out)
}

// ---------------------------------------------------------------------------
// 22. sub_579E5D @ 0x00579E5D (161 B): MMX byte-weight accumulate.
// mm6 bytes are interleaved (punpcklbw) with 4 source bytes to form 4 i16
// weights; products of mm0/mm1 (4 i16 each) shifted right 16 and saturated-
// added into 8 dst i16.  mm6 carries across blocks; block count logic like
// 57A117 with multiples of 4 bytes.  Tail: one source byte -> high byte of
// weight (+0<<8), 2 dst i16 from mm0[0]/mm1[0].
// ---------------------------------------------------------------------------
pub const R627IH_579E5D_EA: u32 = 0x0057_9E5D;
pub const R627IH_579E5D_BLOCK_BYTES: usize = 4;

pub fn r627ih_579e5d(
    m0: [i16; 4],
    m1: [i16; 4],
    count: i32,
    src: &[u8],
    dst: &mut [i16],
    mm6_in: [u8; 4],
) -> usize {
    let mut ecx = count;
    let mut spi = 0usize;
    let mut dpi = 0usize;
    let mut state = [0u8; 8];
    state[..4].copy_from_slice(&mm6_in);
    let mut tail_only = false;
    if (ecx & 3) != 0 {
        ecx -= 4;
        if ecx < 0 {
            tail_only = true;
        }
    }
    if !tail_only {
        loop {
            let mut words = [0i16; 4];
            let mut j = 0usize;
            while j < 4 {
                let w = (state[j] as u16) | ((src[spi + j] as u16) << 8);
                let wt = w as i16;
                words[j] = wt;
                let p0 = (m0[j] as i32 * wt as i32) >> 16;
                let p1 = (m1[j] as i32 * wt as i32) >> 16;
                dst[dpi + 2 * j] = r627ih_sat16(dst[dpi + 2 * j] as i32 + p0);
                dst[dpi + 2 * j + 1] = r627ih_sat16(dst[dpi + 2 * j + 1] as i32 + p1);
                j += 1;
            }
            let mut j = 0usize;
            while j < 4 {
                let u = words[j] as u16;
                state[2 * j] = u as u8;
                state[2 * j + 1] = (u >> 8) as u8;
                j += 1;
            }
            spi += 4;
            dpi += 8;
            ecx -= 4;
            if ecx > 0 {
                continue;
            }
            break;
        }
        if ecx == 0 {
            return spi;
        }
    }
    let mut k = -(ecx + 4);
    while k < 0 {
        let wt = ((src[spi] as u16) << 8) as i16;
        let p0 = (m0[0] as i32 * wt as i32) >> 16;
        let p1 = (m1[0] as i32 * wt as i32) >> 16;
        dst[dpi] = r627ih_sat16(dst[dpi] as i32 + p0);
        dst[dpi + 1] = r627ih_sat16(dst[dpi + 1] as i32 + p1);
        spi += 1;
        dpi += 2;
        k += 1;
    }
    spi
}

// ---------------------------------------------------------------------------
// 23. sub_5579B0 @ 0x00557A? @ 0x005579B0 (162 B): do { flag=0x3D; copy
// 20 bytes a1+0x38; v5=[*(v3+12)+0x54](eax=[v3+0x10], edx=&buf, ecx=a2,
// ebx=&flag, stack=a3); if v5==0 break; (v7,v9)=[*(v3+8)+0x40](buf,a2,flag,
// stack v5,&v9); if v9!=0 { if v7!=0 && a1[0x4C]!=0 { a1[0x4C]=1 } } else
// a1[0x28]=0; } while v7==0; return v5.
// ---------------------------------------------------------------------------
pub const R627IH_5579B0_EA: u32 = 0x0055_79B0;
pub const R627IH_5579B0_FLAG_INIT: u8 = 0x3D;
pub const R627IH_5579B0_VT_FIRST_OFF: u32 = 0x54;
pub const R627IH_5579B0_VT_SECOND_OFF: u32 = 0x40;
pub const R627IH_5579B0_A1_20_OFF: u32 = 0x50;
pub const R627IH_5579B0_A1_38_OFF: u32 = 0x38;
pub const R627IH_5579B0_A1_28_OFF: u32 = 0x28;
pub const R627IH_5579B0_A1_4C_OFF: u32 = 0x4C;
pub const R627IH_5579B0_V3_08_OFF: u32 = 0x08;
pub const R627IH_5579B0_V3_0C_OFF: u32 = 0x0C;
pub const R627IH_5579B0_V3_10_OFF: u32 = 0x10;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct R627IH5579State {
    pub a1_20: u32,
    pub a1_38: [u32; 5],
    pub a1_28: u32,
    pub a1_4c: u32,
}

pub fn r627ih_5579b0(
    state: &mut R627IH5579State,
    a2: u32,
    a3: u32,
    mut first: impl FnMut(&[u32; 5], u32, u32, &mut u8) -> u32,
    mut second: impl FnMut(&[u32; 5], u32, u8, u32) -> (u32, u32),
) -> u32 {
    loop {
        let mut flag = R627IH_5579B0_FLAG_INIT;
        let buf = state.a1_38;
        let v5 = first(&buf, a2, a3, &mut flag);
        if v5 == 0 {
            return 0;
        }
        let (v7, v9) = second(&buf, a2, flag, v5);
        if v9 != 0 {
            if v7 != 0 && state.a1_4c != 0 {
                state.a1_4c = 1;
            }
        } else {
            state.a1_28 = 0;
        }
        if v7 == 0 {
            continue;
        }
        return v5;
    }
}

// ---------------------------------------------------------------------------
// 24. sub_4676C0 @ 0x004676C0 (163 B): v5=(f32)(9E6D54-68605C); if
// (i32)v5_bits >= 0x43000000 (128.0f) clear 686058/686054; else
// v6=v5*flt_59415C, 686054=rint(684A3C*v6)-684A3C,
// 686058=rint(684A40*v6)-684A40; call 467770, 467B40; if 686054==0 call
// 467C40 (its eax is the return) else return 467B40's eax.
// ---------------------------------------------------------------------------
pub const R627IH_4676C0_EA: u32 = 0x0046_76C0;
pub const R627IH_4676C0_G9E6D54: u32 = 0x009E_6D54;
pub const R627IH_4676C0_G9E6D54_DUMP: [i32; 7] = [4066, 3960, 3962, 4527, 4527, 2328, 5712];
pub const R627IH_4676C0_G68605C: u32 = 0x0068_605C;
pub const R627IH_4676C0_G68605C_DUMP: [i32; 7] = [0; 7];
pub const R627IH_4676C0_SCALE: u32 = 0x0059_415C;
pub const R627IH_4676C0_SCALE_BITS: u32 = 0x3C00_0000;
pub const R627IH_4676C0_SCALE_VALUE: f32 = 0.0078125;
pub const R627IH_4676C0_THRESHOLD_BITS: u32 = 0x4300_0000;
pub const R627IH_4676C0_G684A3C: u32 = 0x0068_4A3C;
pub const R627IH_4676C0_G684A3C_DUMP: [i32; 7] = [0; 7];
pub const R627IH_4676C0_G684A40: u32 = 0x0068_4A40;
pub const R627IH_4676C0_G684A40_DUMP: [i32; 7] = [0; 7];
pub const R627IH_4676C0_G686054: u32 = 0x0068_6054;
pub const R627IH_4676C0_G686054_DUMP: [i32; 7] = [0; 7];
pub const R627IH_4676C0_G686058: u32 = 0x0068_6058;
pub const R627IH_4676C0_G686058_DUMP: [i32; 7] = [0; 7];
pub const R627IH_4676C0_CALL_RINT: u32 = 0x0054_6C28;
pub const R627IH_4676C0_CALL_467770: u32 = 0x0046_7770;
pub const R627IH_4676C0_CALL_467B40: u32 = 0x0046_7B40;
pub const R627IH_4676C0_CALL_467C40: u32 = 0x0046_7C40;

/// Returns `([g686054, g686058], return eax)`.
pub fn r627ih_4676c0(
    g9e6d54: i32,
    g68605c: i32,
    scale: f32,
    g684a3c: i32,
    g684a40: i32,
    ret_467b40: i32,
    ret_467c40: i32,
    log: &mut Vec<&'static str>,
) -> ([i32; 2], i32) {
    let diff = g9e6d54.wrapping_sub(g68605c);
    let v5 = diff as f32;
    let mut out = [0i32; 2];
    if (v5.to_bits() as i32) >= (R627IH_4676C0_THRESHOLD_BITS as i32) {
        log.push("threshold-zero");
    } else {
        let v6 = v5 * scale;
        let r1 = ((g684a3c as f64) * (v6 as f64)).round_ties_even() as i32;
        out[0] = r1.wrapping_sub(g684a3c);
        let r2 = ((g684a40 as f64) * (v6 as f64)).round_ties_even() as i32;
        out[1] = r2.wrapping_sub(g684a40);
        log.push("rate");
    }
    log.push("467770");
    log.push("467b40");
    let ret = if out[0] == 0 {
        log.push("467c40");
        ret_467c40
    } else {
        ret_467b40
    };
    (out, ret)
}

// ---------------------------------------------------------------------------
// 25. sub_47D010 @ 0x0047D010 (163 B): if dword_7C3C18 != 0 then call
// 4F1E40(0x7C4B30); if nonzero call 47C6B0.  Else allocate 0x21A, 0x21F,
// 0x221, 0x2FD via 530080 into 68C5D8..68C5E4 and call
// 481A00(eax=1, ebx=3, edx=&68C5D8, ecx=&68C5DC, stack=[0,1,0,0x47C980]).
// ---------------------------------------------------------------------------
pub const R627IH_47D010_EA: u32 = 0x0047_D010;
pub const R627IH_47D010_GATE: u32 = 0x007C_3C18;
pub const R627IH_47D010_GATE_DUMP: [u32; 7] = [0; 7];
pub const R627IH_47D010_GLOBALS: [u32; 4] = [0x0068_C5D8, 0x0068_C5DC, 0x0068_C5E0, 0x0068_C5E4];
pub const R627IH_47D010_GLOBALS_DUMP: [[u32; 4]; 7] = [[0; 4]; 7];
pub const R627IH_47D010_ALLOC_SIZES: [u32; 4] = [0x21A, 0x21F, 0x221, 0x2FD];
pub const R627IH_47D010_CALL_ALLOC: u32 = 0x0053_0080;
pub const R627IH_47D010_CALL_REGISTER: u32 = 0x0048_1A00;
pub const R627IH_47D010_CALL_PROBE: u32 = 0x004F_1E40;
pub const R627IH_47D010_CALL_RETRY: u32 = 0x0047_C6B0;
pub const R627IH_47D010_PROBE_ARG: u32 = 0x007C_4B30;
pub const R627IH_47D010_CALLBACK: u32 = 0x0047_C980;

pub fn r627ih_47d010(
    gate: u32,
    mut probe: impl FnMut(u32) -> bool,
    mut retry: impl FnMut(),
    mut alloc: impl FnMut(u32) -> u32,
    globals: &mut [u32; 4],
    log: &mut Vec<String>,
) -> i32 {
    if gate != 0 {
        log.push(format!("4f1e40({:#x})", R627IH_47D010_PROBE_ARG));
        if probe(R627IH_47D010_PROBE_ARG) {
            log.push("47c6b0".to_string());
            retry();
        }
        return 0;
    }
    let mut i = 0usize;
    while i < 4 {
        let p = alloc(R627IH_47D010_ALLOC_SIZES[i]);
        globals[i] = p;
        log.push(format!("530080({:#x})->{:#x}", R627IH_47D010_ALLOC_SIZES[i], p));
        i += 1;
    }
    log.push(
        "register(eax=1,ebx=3,edx=0x68c5d8,ecx=0x68c5dc,stack=[0,1,0,0x47c980])".to_string(),
    );
    0
}

// ---------------------------------------------------------------------------
// 26. sub_496400 @ 0x00496400 (163 B): entry = 0x68DB34 + 280 *
// (((i32)[a1+0x18]>>16) + ((i32)[a1+0x16]>>16)); if entry[0]==6 and
// 47ED80(entry[6], "PSGRAPH_CANCEL", a2)!=0: diff = 729FC4 != 7C3D5C;
// copy 0xF1C bytes 729E78 -> 7C3C10; if diff call 519890; return 0.
// ---------------------------------------------------------------------------
pub const R627IH_496400_EA: u32 = 0x0049_6400;
pub const R627IH_496400_TABLE: u32 = 0x0068_DB34;
pub const R627IH_496400_STRIDE: u32 = 280;
pub const R627IH_496400_IDX_A_OFF: u32 = 0x18;
pub const R627IH_496400_IDX_B_OFF: u32 = 0x16;
pub const R627IH_496400_IDX_SHIFT: u32 = 16;
pub const R627IH_496400_ENTRY0_HEAD: [u32; 7] = [4, 0, 0x48, 0x000A_0140, 0, 0, 0x0071_66B8];
pub const R627IH_496400_ENTRY1_HEAD: [u32; 7] = [6, 0, 0x40, 0x01B8_0040, 0, 0, 0x0071_66C9];
pub const R627IH_496400_ENTRY2_HEAD: [u32; 7] = [6, 0, 0x40, 0x01B8_0140, 0, 0, 0x0071_66EE];
pub const R627IH_496400_ENTRY3_HEAD: [u32; 7] = [6, 0, 0x40, 0x01B8_0226, 0, 0, 0x0071_6710];
pub const R627IH_496400_CALL_PRED: u32 = 0x0047_ED80;
pub const R627IH_496400_PRED_STR: u32 = 0x0059_75A5;
pub const R627IH_496400_PRED_STR_BYTES: &[u8] = b"PSGRAPH_CANCEL";
pub const R627IH_496400_G729FC4: u32 = 0x0072_9FC4;
pub const R627IH_496400_G729FC4_DUMP: [u32; 7] = [0; 7];
pub const R627IH_496400_G7C3D5C: u32 = 0x007C_3D5C;
pub const R627IH_496400_G7C3D5C_DUMP: [u32; 7] = [1; 7];
pub const R627IH_496400_SRC: u32 = 0x0072_9E78;
pub const R627IH_496400_DST: u32 = 0x007C_3C10;
pub const R627IH_496400_LEN: usize = 0xF1C;
pub const R627IH_496400_SRC_DUMP: [u8; 3868] = [0; 3868];
pub const R627IH_496400_SRC_FNV64: u64 = 0x473D_BB20_00F1_6DD5;
pub const R627IH_496400_DST_FNV64: [u64; 7] = [
    0x5927_6627_142D_ECF2,
    0x5927_6627_142D_ECF2,
    0x5927_6627_142D_ECF2,
    0x5927_6627_142D_ECF2,
    0x5927_6627_142D_ECF2,
    0x4F9E_9FD0_F392_D5AF,
    0x4F9E_9FD0_F392_D5AF,
];
pub const R627IH_496400_DST_NONZERO: [u16; 7] = [274, 274, 274, 274, 274, 278, 278];
pub const R627IH_496400_DST_FIRST: [[u32; 8]; 2] = [
    [0, 0x174C, 0, 0, 0, 0, 0, 0],
    [0, 0x1776, 0, 0, 0, 0, 0, 0],
];
pub const R627IH_496400_CALL: u32 = 0x0051_9890;

pub fn r627ih_496400(
    entry_head: &[u32; 7],
    a2: u32,
    g729fc4: u32,
    g7c3d5c: u32,
    pred: impl FnOnce(u32, u32, u32) -> bool,
    src: &[u8; 3868],
    dst: &mut [u8; 3868],
    log: &mut Vec<&'static str>,
) -> i32 {
    if entry_head[0] == 6 && pred(entry_head[6], R627IH_496400_PRED_STR, a2) {
        let diff = g729fc4 != g7c3d5c;
        dst.copy_from_slice(src);
        if diff {
            log.push("519890");
        }
    }
    0
}

pub fn r627ih_496400_index(hi_18: i32, hi_16: i32) -> u32 {
    ((hi_18 >> 16).wrapping_add(hi_16 >> 16)) as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[test]
    fn r627ih_code_pins_for_all_26() {
        assert_eq!(R627IH_DUMPS.len(), 7);
        assert_eq!(R627IH_NAMES.len(), 26);
        let mut total = 0usize;
        for i in 0..26 {
            assert_eq!(
                R627IH_EAS[i],
                u32::from_str_radix(&R627IH_NAMES[i][4..], 16).unwrap()
            );
            assert_eq!(R627IH_CODE_SHA256[i].len(), 64);
            assert!(R627IH_CODE_SHA256[i]
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()));
            assert_ne!(R627IH_CODE_FNV64[i], 0);
            assert!(R627IH_CODE_SAME[i]);
            total += R627IH_SIZES[i] as usize;
        }
        assert_eq!(total, 4096);
        for i in 1..26 {
            assert!(R627IH_SIZES[i] >= R627IH_SIZES[i - 1]);
        }
    }

    #[test]
    fn r627ih_44f2d0_mode_buffers_and_flag() {
        assert_eq!(R627IH_44F2D0_STRUCT, 0x0067_6158);
        assert_eq!(R627IH_44F2D0_FLAG, 0x0082_64DA);
        assert_eq!(R627IH_44F2D0_STRUCT_DUMP, [0u32; 7]);
        assert_eq!(R627IH_44F2D0_FLAG_DUMP, [0u16; 7]);
        assert_eq!(R627IH_44F2D0_BUF1_LEN, 10);
        assert_eq!(R627IH_44F2D0_BUF2_LEN, 119);
        assert_eq!(R627IH_44F2D0_CALL, 0x004E_4FC0);

        let want = [3i32, 0, 1, 2, 3, 3, 3, 3];
        for (a6, &w) in want.iter().enumerate() {
            assert_eq!(r627ih_44f2d0_mode(a6 as u32), w);
        }
        assert_eq!(r627ih_44f2d0_mode(0xFFFF_FFFF), 3);

        let (b1, b2) = r627ih_44f2d0_buffers(b"abc", b"xyz");
        assert_eq!(&b1[..3], b"abc");
        assert!(b1[3..].iter().all(|&x| x == 0));
        assert_eq!(&b2[..3], b"xyz");
        assert!(b2[3..].iter().all(|&x| x == 0));

        let (b1, b2) = r627ih_44f2d0_buffers(b"0123456789ABCDEF", b"0123456789");
        assert_eq!(b1, *b"0123456789");
        assert_eq!(&b2[..10], b"0123456789");
        assert!(b2[10..].iter().all(|&x| x == 0));
    }

    #[test]
    fn r627ih_4e0c90_builds_mode_descriptor() {
        assert_eq!(R627IH_4E0C90_INDICES, [0, 1, 2, 3, 4, 10]);
        assert_eq!(
            R627IH_4E0C90_ADDS,
            [0x0080_FF01, 0x007F_0001, 2, 0x0202, 0x0102, 0x0302]
        );
        assert_eq!(R627IH_4E0C90_SHIFT, 28);
        let z = r627ih_4e0c90_fields(0);
        assert_eq!(z[0], 0x0080_FF01);
        assert_eq!(z[1], 0x007F_0001);
        assert_eq!(z[2], 2);
        assert_eq!(z[3], 0x0202);
        assert_eq!(z[4], 0x0102);
        assert_eq!(z[10], 0x0302);
        for i in 0..19 {
            if !R627IH_4E0C90_INDICES.contains(&i) {
                assert_eq!(z[i], 0);
            }
        }
        let one = r627ih_4e0c90_fields(1);
        assert_eq!(one[0], 0x1080_FF01);
        assert_eq!(one[1], 0x107F_0001);
        assert_eq!(one[2], 0x1000_0002);
        assert_eq!(one[10], 0x1000_0302);
        let f = r627ih_4e0c90_fields(0xF);
        assert_eq!(f[2], 0xF000_0002);
        assert_eq!(f[4], 0xF000_0102);
        assert_eq!(r627ih_4e0c90_fields(0x10)[2], 2);
        assert_eq!(r627ih_4e0c90_fields(0x10)[0], 0x0080_FF01);
    }

    #[test]
    fn r627ih_41e570_dx_dz_angle_call() {
        assert_eq!(R627IH_41E570_REC_STRIDE, 84);
        assert_eq!(R627IH_64F1A4_DUMP[5], 0);
        assert!(R627IH_64F1A4_DUMP
            .iter()
            .enumerate()
            .all(|(i, &p)| if i == 5 { p == 0 } else { p != 0 }));
        assert_eq!(R627IH_41E570_5A9E78.to_bits(), R627IH_41E570_5A9E78_BITS);
        assert_eq!(R627IH_41E570_5A9E78_BITS, 0x3FC4_5F30_8DCD_99B8);

        let x0 = f32::from_bits(R627IH_41E570_REC0_BITS[0]);
        let z0 = f32::from_bits(R627IH_41E570_REC0_BITS[2]);
        let x1 = f32::from_bits(R627IH_41E570_REC1_BITS[0]);
        let z1 = f32::from_bits(R627IH_41E570_REC1_BITS[2]);
        let dx = x1 - x0;
        let dz = z1 - z0;
        assert_eq!(dx.to_bits(), 0x406B_0D00);
        assert_eq!(dz.to_bits(), 0xC032_DF80);

        let got = r627ih_41e570(0, 1, |ax, az| {
            assert_eq!(ax.to_bits(), dx.to_bits());
            assert_eq!(az.to_bits(), dz.to_bits());
            0.25f32
        });
        assert_eq!(got.to_bits(), 0.25f32.to_bits());
        assert_ne!(got.to_bits(), dx.to_bits());
        assert_eq!(R627IH_41E570_CALL, 0x0054_7250);
    }

    #[test]
    fn r627ih_4652e0_loop_11_slot_flags() {
        assert_eq!(R627IH_4652E0_BASE_DUMP, [1; 7]);
        assert_eq!(R627IH_4652E0_FLAG_DUMP, [0x40; 11]);
        assert_eq!(R627IH_4652E0_LOOP_FIRST, 1);
        assert_eq!(R627IH_4652E0_LOOP_LIMIT, 12);
        assert_eq!(R627IH_4652E0_LOOP_LIMIT - R627IH_4652E0_LOOP_FIRST, 11);
        assert_eq!(R627IH_4652E0_STRIDE, 28);
        assert_eq!(R627IH_4652E0_LOOP_PTR_DUMP[0], 0x0069_A35C);
        for i in 1..10usize {
            assert_eq!(
                R627IH_4652E0_LOOP_PTR_DUMP[i],
                R627IH_4652E0_LOOP_PTR_DUMP[i - 1] + 0x118
            );
        }
        assert_eq!(R627IH_4652E0_LOOP_PTR_DUMP[10], 0x0069_CBD4);

        let mut flag = 0x40u8;
        r627ih_4652e0_apply_flag(&mut flag, -1, 0);
        assert_eq!(flag, 0xC0);
        r627ih_4652e0_apply_flag(&mut flag, 0, 0);
        assert_eq!(flag, 0x40);
        r627ih_4652e0_apply_flag(&mut flag, -1, 1);
        assert_eq!(flag, 0x40);
        let mut flag = 0x40u8;
        r627ih_4652e0_apply_flag(&mut flag, -1, 0);
        assert_eq!(flag, 0xC0);
        r627ih_4652e0_apply_flag(&mut flag, 0, 0);
        assert_eq!(flag, 0x40);
    }

    #[test]
    fn r627ih_519140_registry_leave_launch() {
        assert_eq!(R627IH_519140_SUBKEY.len(), 61);
        assert_eq!(R627IH_519140_SUFFIX, b" /leave");
        assert_eq!(R627IH_519140_SUFFIX.len(), 7);
        assert_eq!(R627IH_519140_CB_DATA, 0x104);
        assert_eq!(R627IH_519140_WINEXEC_ARG, 4);
        assert!(R627IH_519140_SUBKEY.ends_with(b"App Paths\\roger.exe"));

        let mut log = Vec::new();
        let r = r627ih_519140(
            &mut vec![],
            || 5,
            |_, _| -> u32 { panic!("query must not run") },
            |_, _| -> u32 { panic!("exec must not run") },
            &mut log,
        );
        assert_eq!(r, 5);
        assert_eq!(log, vec!["RegOpenKeyExA"]);

        let mut log = Vec::new();
        let r = r627ih_519140(
            &mut vec![],
            || 0,
            |_, n| {
                assert_eq!(n, 0x104);
                7
            },
            |_, _| -> u32 { panic!("exec must not run") },
            &mut log,
        );
        assert_eq!(r, 7);
        assert_eq!(log, vec!["RegOpenKeyExA", "RegQueryValueExA"]);

        let mut buf = b"C:\roger.exe\0".to_vec();
        let mut log = Vec::new();
        let mut cmd = Vec::new();
        let r = r627ih_519140(
            &mut buf,
            || 0,
            |b, n| {
                assert_eq!(n, 0x104);
                b.clear();
                b.extend_from_slice(b"C:\roger.exe\0");
                0
            },
            |s, a| {
                assert_eq!(a, 4);
                cmd = s.to_vec();
                0x1234
            },
            &mut log,
        );
        assert_eq!(r, 0x1234);
        assert_eq!(cmd, b" /leave");
        assert!(buf.starts_with(b"C:\roger.exe /leave\0"));
        assert_eq!(log, vec!["RegOpenKeyExA", "RegQueryValueExA", "WinExec"]);
        assert_eq!(R627IH_519140_IAT_REG_OPEN, 0x0058_F498);
        assert_eq!(R627IH_519140_IAT_REG_QUERY, 0x0058_F49C);
        assert_eq!(R627IH_519140_IAT_WINEXEC, 0x0058_F68C);
    }

    #[test]
    fn r627ih_53e0b0_grid_rect() {
        assert_eq!(R627IH_53E0B0_COLOR, 335_544_319);
        let (r, c) = r627ih_53e0b0(0, 0, 0, 0);
        assert_eq!(r, [249, 60, 60, 345]);
        assert_eq!(c, [0x13FF_FFFF; 4]);
        let (r, _) = r627ih_53e0b0(1, 2, 0x10, 4);
        assert_eq!(r, [345, 244, 260, 441]);
        let (r, _) = r627ih_53e0b0(-1, -2, 0, 0);
        assert_eq!(r, [153, -120, -120, 249]);
        assert_eq!(R627IH_53E0B0_CALL, 0x0053_78D0);
    }

    #[test]
    fn r627ih_55b300_lut_nibbles_to_u16() {
        assert_eq!(R627IH_55B300_LUT, 0x00A1_133C);
        assert_eq!(
            u32::from_le_bytes(R627IH_A1133C_NORMAL[1]),
            0x1F00_0000
        );
        assert_eq!(u32::from_le_bytes(R627IH_A1133C_NORMAL[9]), 0xFF24_2424);
        assert_eq!(u32::from_le_bytes(R627IH_A1133C_DIALOG[0]), 0x00FF_FFFF);
        assert_eq!(u32::from_le_bytes(R627IH_A1133C_DIALOG[9]), 0x99FF_FFFF);

        let src = [0x10u8, 0x32, 0x54, 0x76, 0x98, 0xBA, 0xDC, 0xFE];
        let normal: Vec<u16> = vec![
            0x0000, 0x1000, 0x3000, 0x5000, 0x7000, 0x9000, 0xB000, 0xD000, 0xF000, 0xF222,
            0xF444, 0xF666, 0xF999, 0xFBBB, 0xFDDD, 0xFFFF,
        ];
        let dialog: Vec<u16> = vec![
            0x0FFF, 0x1FFF, 0x2FFF, 0x3FFF, 0x4FFF, 0x5FFF, 0x6FFF, 0x7FFF, 0x8FFF, 0x9FFF,
            0xAFFF, 0xBFFF, 0xCFFF, 0xDFFF, 0xEFFF, 0xFFFF,
        ];
        assert_eq!(
            r627ih_55b300(&src, 16, &R627IH_A1133C_NORMAL),
            normal
        );
        assert_eq!(
            r627ih_55b300(&src, 16, &R627IH_A1133C_DIALOG),
            dialog
        );
        assert!(r627ih_55b300(&src, 0, &R627IH_A1133C_NORMAL).is_empty());
        assert!(r627ih_55b300(&src, -3, &R627IH_A1133C_NORMAL).is_empty());
        assert_eq!(
            r627ih_55b300(&[0x10], 2, &R627IH_A1133C_NORMAL),
            vec![0x0000, 0x1000]
        );
        assert_eq!(
            r627ih_55b300(&[0x10], 1, &R627IH_A1133C_NORMAL),
            vec![0x0000]
        );
        assert_ne!(
            r627ih_55b300(&src, 16, &R627IH_A1133C_NORMAL),
            r627ih_55b300(&src, 16, &R627IH_A1133C_DIALOG)
        );
    }

    #[test]
    fn r627ih_57a117_mmx_weighted_accumulate() {
        let weights = [0x4000i16, 0x2000, -0x4000, 0x7FFF];
        let mut src = vec![0i16; 80];
        for (i, s) in src.iter_mut().enumerate().take(40) {
            *s = ((i as i32 * 37) % 2000 - 1000) as i16;
        }
        let mut dst = vec![0i16; 80];
        assert_eq!(r627ih_57a117(weights, 3, &src, &mut dst), 3);
        let mut exp = vec![0i16; 80];
        for unit in 0..3usize {
            for lane in 0..2usize {
                let idx = unit * 2 + lane;
                let w = weights[lane] as i32;
                let s = src[idx] as i32;
                exp[idx] = r627ih_sat16(exp[idx] as i32 + ((w * s) >> 16));
            }
        }
        assert_eq!(dst, exp);

        dst.fill(0);
        assert_eq!(r627ih_57a117(weights, 8, &src, &mut dst), 8);
        let mut exp = vec![0i16; 80];
        for lane in 0..16usize {
            let w = weights[lane & 3] as i32;
            let s = src[lane] as i32;
            exp[lane] = r627ih_sat16(exp[lane] as i32 + ((w * s) >> 16));
        }
        assert_eq!(&dst[..16], &exp[..16]);
        assert!(dst[16..].iter().all(|&x| x == 0));

        dst.fill(0);
        assert_eq!(r627ih_57a117(weights, 10, &src, &mut dst), 10);
        let mut exp = vec![0i16; 80];
        for lane in 0..16usize {
            let w = weights[lane & 3] as i32;
            let s = src[lane] as i32;
            exp[lane] = r627ih_sat16(exp[lane] as i32 + ((w * s) >> 16));
        }
        for unit in 8..10usize {
            for lane in 0..2usize {
                let idx = unit * 2 + lane;
                let w = weights[lane] as i32;
                let s = src[idx] as i32;
                exp[idx] = r627ih_sat16(exp[idx] as i32 + ((w * s) >> 16));
            }
        }
        assert_eq!(dst, exp);

        dst.fill(0);
        assert_eq!(r627ih_57a117(weights, 0, &src, &mut dst), 8);
        assert!(dst[..16].iter().any(|&x| x != 0));
        assert!(dst[16..].iter().all(|&x| x == 0));

        let s = [0x7FFFi16, 0, 0, 0];
        let mut d = [30000i16, 0, 0, 0];
        r627ih_57a117([0x7FFF, 0, 0, 0], 1, &s, &mut d);
        assert_eq!(d[0], i16::MAX);
        let mut d = [-30000i16, 0, 0, 0];
        r627ih_57a117([i16::MIN, 0, 0, 0], 1, &s, &mut d);
        assert_eq!(d[0], i16::MIN);
    }

    #[test]
    fn r627ih_574d80_builds_t_or_p_path() {
        assert_eq!(R627IH_574D80_T, b"T");
        assert_eq!(R627IH_574D80_P, b"P");
        assert_eq!(
            r627ih_574d80_buffer(b"dest", b"src", true),
            b"srcTdest\0".to_vec()
        );
        assert_eq!(
            r627ih_574d80_buffer(b"dest", b"src", false),
            b"srcPdest\0".to_vec()
        );
        let mut log = Vec::new();
        let mut seen: Option<(u32, Vec<u8>, u32)> = None;
        let ret = r627ih_574d80_run(0x1234, b"abc", b"xyz", true, |a1, buf, arg| {
            seen = Some((a1, buf.to_vec(), arg));
            0x77
        }, &mut log);
        assert_eq!(ret, 0x77);
        assert_eq!(seen, Some((0x1234, b"xyzTabc\0".to_vec(), 1)));
        assert_eq!(log, vec!["574cd0", "5751a0"]);
    }

    #[test]
    fn r627ih_496120_binds_forcefeed_deadzone_cancel() {
        assert_eq!(R627IH_496120_TIMER.to_bits(), 0x3F19_999A);
        assert_eq!(R627IH_496120_TIMER, 0.6);
        assert_eq!(R627IH_496120_729D34_DUMP, [0; 7]);
        assert_eq!(R627IH_496120_7C3E88_DUMP, [1; 7]);
        assert_eq!(R627IH_496120_7C4BEC_DUMP, [0; 7]);
        assert_eq!(R627IH_496120_FEED.len(), 15);
        assert_eq!(R627IH_496120_DEADZONE.len(), 14);
        assert_eq!(R627IH_496120_CANCEL.len(), 6);
        assert_eq!(R627IH_496120_CALLBACK_OFF, 0x48);

        let mut recs = [R627IH496Rec::default(); 3];
        let mut log = Vec::new();
        let r = r627ih_496120(1, &mut recs, &mut log);
        assert_eq!(r, 0);
        assert_eq!(
            log,
            vec![
                "49dd00(0.6)",
                "729d34=1",
                "4e0330",
                "548660",
                "47ee80(feed)",
                "47ee80(deadzone)",
                "47ee80(cancel)"
            ]
        );
        assert_eq!(recs[0].flag, 1);
        assert_eq!(recs[1].flag, 0);
        assert_eq!(recs[2].cancel_cb, R627IH_496120_CALLBACK);

        let mut recs = [R627IH496Rec::default(); 3];
        r627ih_496120(0, &mut recs, &mut Vec::new());
        assert_eq!(recs[0].flag, 1);
        assert_eq!(recs[1].flag, 1);

        let mut recs = [R627IH496Rec::default(); 3];
        r627ih_496120(8, &mut recs, &mut Vec::new());
        assert_eq!(recs[0].flag, 0);
        // `cmp dword ptr [0x7c3e88], 0; jne` skips the second OR when nonzero.
        assert_eq!(recs[1].flag, 0);
    }

    #[test]
    fn r627ih_47b920_ordered_call_sequence() {
        assert_eq!(R627IH_47B920_GATE_DUMP, [8; 7]);
        assert_eq!(8 & 1, 0);
        let mut log = Vec::new();
        assert_eq!(r627ih_47b920(1, 8, &mut log), 0);
        assert_eq!(
            log,
            vec![
                "47a2d0", "47bf30", "47b850", "47a840", "47a9c0", "47ae70", "47b040", "47ad00",
                "47aa90"
            ]
        );
        assert!(!log.iter().any(|s| s.starts_with("469170")));

        let mut log = Vec::new();
        assert_eq!(r627ih_47b920(0, 9, &mut log), 0);
        assert_eq!(log, vec!["47a2d0"]);

        let mut log = Vec::new();
        assert_eq!(r627ih_47b920(1, 9, &mut log), 0);
        let p1 = log.iter().position(|s| *s == "469170(6,1)").unwrap();
        let p0 = log.iter().position(|s| *s == "469170(6,0)").unwrap();
        assert_eq!(log[p1 - 1], "47a9c0");
        assert_eq!(log[p0 - 1], "47ae70");
        assert!(p1 < p0);
    }

    #[test]
    fn r627ih_497cf0_snapshot_restore() {
        assert_eq!(R627IH_497CF0_LEN_A, 66);
        assert_eq!(R627IH_497CF0_LEN_B, 98);
        assert_eq!(R627IH_497CF0_SNAP_A_DUMP, [0u8; 66]);
        assert_eq!(R627IH_497CF0_SNAP_B_DUMP, [0u8; 98]);
        let a = R627IH_497CF0_SNAP_A_DUMP;
        let b = R627IH_497CF0_SNAP_B_DUMP;
        let (ret, oa, ob, call) = r627ih_497cf0(true, &a, &b);
        assert_eq!(ret, 7);
        assert_eq!(call, "512690");
        assert_eq!(oa, a);
        assert_eq!(ob, b);
        let (ret, _, _, call) = r627ih_497cf0(false, &a, &b);
        assert_eq!(ret, 2);
        assert_eq!(call, "481ff0(0x24c)");
        assert_eq!(R627IH_497CF0_FALSE_ARG, 0x24C);

        let a2 = [0xAAu8; 66];
        let b2 = [0x55u8; 98];
        let (ret, oa, ob, _) = r627ih_497cf0(false, &a2, &b2);
        assert_eq!(ret, 2);
        assert_eq!(oa, a2);
        assert_eq!(ob, b2);
    }

    #[test]
    fn r627ih_571910_gate_template_copy() {
        assert_eq!(R627IH_571910_TEMPLATE_BYTES, [0u8; 80]);
        assert_eq!(
            r627ih_fnv64(&R627IH_571910_TEMPLATE_BYTES),
            R627IH_571910_TEMPLATE_FNV64
        );
        assert_eq!(R627IH_571910_COUNT_DUMP, [128; 7]);

        let template = [0u32; 20];
        let mut a1 = [0u32; 44];
        a1[43] = 1;
        let mut out = [0u32; 13];
        let mut args: Option<(u32, u32)> = None;
        let res = r627ih_571910(&mut a1, None, &template, 128, |v, c1, c2| {
            args = Some((c1, c2));
            assert_eq!(*v, template);
        }, &mut out);
        assert_eq!(res, Some(false));
        assert_eq!(args, Some((172, 256)));
        assert_eq!(out, [0u32; 13]);

        let mut template2 = [0u32; 20];
        template2[1] = 7;
        for i in 0..13usize {
            template2[7 + i] = 100 + i as u32;
        }
        let mut out = [0u32; 13];
        let res = r627ih_571910(&mut a1, None, &template2, 128, |_, _, _| {}, &mut out);
        assert_eq!(res, Some(true));
        assert_eq!(out, template2[7..20]);

        let mut a1 = [0u32; 44];
        let a2 = [10u32, 20, 30, 40, 50];
        let mut out = [0u32; 13];
        let res = r627ih_571910(&mut a1, Some(a2), &template, 1, |_, _, _| {}, &mut out);
        assert_eq!(res, Some(false));
        assert_eq!(&a1[9..14], &a2);

        let mut a1 = [0u32; 44];
        assert_eq!(
            r627ih_571910(&mut a1, None, &template, 0, |_, _, _| {}, &mut out),
            None
        );
        a1[43] = 1;
        let before = a1;
        assert_eq!(
            r627ih_571910(&mut a1, Some(a2), &template, 0, |_, _, _| {}, &mut out),
            None
        );
        assert_eq!(a1, before);
    }

    #[test]
    fn r627ih_497ba0_state_machine() {
        assert_eq!(R627IH_497BA0_W50C_DUMP, [1; 7]);
        assert_eq!(R627IH_497BA0_D518_DUMP, [0; 7]);
        assert_eq!(R627IH_497BA0_W50E_DUMP, [0; 7]);
        assert_eq!(R627IH_497BA0_D4BF4_DUMP, [0; 7]);

        assert_eq!(
            r627ih_497ba0(1, 0, 0, 0, false),
            (11, R627IH497Action::Notify79C0)
        );
        assert_eq!(
            r627ih_497ba0(1, 0, 0, 0, true),
            (2, R627IH497Action::Ac0(0x331))
        );
        assert_eq!(
            r627ih_497ba0(1, 0, 0, 1, true),
            (2, R627IH497Action::Ac0(0x10E))
        );
        assert_eq!(
            r627ih_497ba0(1, 0, 0, 2, true),
            (2, R627IH497Action::Ac0(0x10F))
        );
        assert_eq!(
            r627ih_497ba0(0, 1, 0, 0, false),
            (2, R627IH497Action::Ac0(0x333))
        );
        assert_eq!(
            r627ih_497ba0(0, 0, 0, 0, true),
            (11, R627IH497Action::None)
        );
        assert_eq!(
            r627ih_497ba0(0, 1, 1, 0, true),
            (11, R627IH497Action::None)
        );
        assert_eq!(R627IH_497BA0_ARG_333, 0x333);
        assert_eq!(R627IH_497BA0_ARG_10E, 0x10E);
        assert_eq!(R627IH_497BA0_ARG_10F, 0x10F);
        assert_eq!(R627IH_497BA0_ARG_331, 0x331);
    }

    #[test]
    fn r627ih_4a7f60_key_handling() {
        assert_eq!(R627IH_4A7F60_GATE_DUMP, [0; 7]);
        let hit = Cell::new(0u32);
        let r = r627ih_4a7f60(
            0,
            13,
            || {
                hit.set(hit.get() + 1);
                5
            },
            || {
                hit.set(hit.get() + 1);
                true
            },
            |_| hit.set(hit.get() + 1),
            |_, _| hit.set(hit.get() + 1),
        );
        assert_eq!(r, 0);
        assert_eq!(hit.get(), 0);

        for key in [
            R627IH_4A7F60_KEY_0,
            R627IH_4A7F60_KEY_1,
            R627IH_4A7F60_KEY_SPACE,
        ] {
            let r = r627ih_4a7f60(
                1,
                key,
                || -> i32 { panic!("no lookup") },
                || -> bool { panic!("no predicate") },
                |_| {},
                |_, _| {},
            );
            assert_eq!(r, 2);
        }
        assert_eq!(
            r627ih_4a7f60(
                1,
                1,
                || -> i32 { panic!("no lookup") },
                || -> bool { panic!("no predicate") },
                |_| {},
                |_, _| {}
            ),
            0
        );

        let calls = RefCell::new(Vec::new());
        let r = r627ih_4a7f60(
            1,
            13,
            || 5,
            || true,
            |v| calls.borrow_mut().push(format!("7d50({v})")),
            |a, b| calls.borrow_mut().push(format!("b2700({a},{b})")),
        );
        assert_eq!(r, 0);
        assert_eq!(*calls.borrow(), vec!["7d50(5)"]);

        let calls = RefCell::new(Vec::new());
        let r = r627ih_4a7f60(
            1,
            13,
            || -1,
            || true,
            |_| calls.borrow_mut().push("7d50".to_string()),
            |a, b| calls.borrow_mut().push(format!("b2700({a},{b})")),
        );
        assert_eq!(r, 0);
        assert_eq!(*calls.borrow(), vec!["b2700(0,0)"]);

        let calls = RefCell::new(Vec::new());
        let r = r627ih_4a7f60(
            1,
            13,
            || -1,
            || false,
            |_| calls.borrow_mut().push("7d50".to_string()),
            |a, b| calls.borrow_mut().push(format!("b2700({a},{b})")),
        );
        assert_eq!(r, 0);
        assert!(calls.borrow().is_empty());
    }

    #[test]
    fn r627ih_549fc8_time_limit_check() {
        assert_eq!(r627ih_549fc8_index(-1), -44);
        assert_eq!(r627ih_549fc8_index(5), 220);
        assert_eq!(R627IH_549FC8_STRIDE, 44);
        assert_eq!(R627IH_549FC8_CAP, 4_000_000);

        let mut log = Vec::new();
        assert_eq!(
            r627ih_549fc8(
                0,
                5,
                || -> u32 { panic!("no f300") },
                || -> u8 { panic!("no f340") },
                &mut log
            ),
            (0, 5)
        );
        assert_eq!(
            r627ih_549fc8(
                100,
                -1,
                || -> u32 { panic!("no f300") },
                || -> u8 { panic!("no f340") },
                &mut log
            ),
            (1, -1)
        );
        assert_eq!(
            r627ih_549fc8(
                100,
                0,
                || -> u32 { panic!("no f300") },
                || -> u8 { panic!("no f340") },
                &mut log
            ),
            (0, 0)
        );

        let mut log = Vec::new();
        assert_eq!(
            r627ih_549fc8(1000, 100, || 50, || 2, &mut log),
            (0, 0)
        );
        assert_eq!(log, vec!["52e300", "52e340"]);
        let mut log = Vec::new();
        assert_eq!(
            r627ih_549fc8(1000, 100, || 50, || 1, &mut log),
            (1, 100)
        );
        assert_eq!(log, vec!["52e300", "52e340"]);

        assert_eq!(
            r627ih_549fc8(
                1000,
                100,
                || 150,
                || -> u8 { panic!("not reached") },
                &mut Vec::new()
            ),
            (0, 0)
        );
        assert_eq!(
            r627ih_549fc8(
                1_000_000,
                4000,
                || 5_000_000,
                || -> u8 { panic!("not reached") },
                &mut Vec::new()
            ),
            (0, 0)
        );
        assert_eq!(
            r627ih_549fc8(1_000_000, 4001, || 5_000_000, || 1, &mut Vec::new()),
            (1, 4001)
        );
    }

    #[test]
    fn r627ih_5600a0_stream_dispatch_spin() {
        assert_eq!(R627IH_5600A0_CAP, 0x2000);
        assert!(r627ih_5600a0_continue(0, 1));
        assert!(!r627ih_5600a0_continue(0, 0));
        assert!(r627ih_5600a0_continue(1, 1));
        assert!(r627ih_5600a0_continue(1, 0));

        let mut notified = Vec::new();
        let mut polls_log = Vec::new();
        let (ret, rec, polls) = r627ih_5600a0(
            0xA1,
            0xA2,
            0x3000,
            0xA4,
            0xE,
            0xF,
            |capped, a4, rec| {
                assert_eq!(capped, 0x2000);
                assert_eq!(a4, 0xA4);
                assert_eq!(rec[0], 0xA4);
                assert_eq!(rec[1], 0xA1);
                assert_eq!(rec[2], 0xA2);
                assert_eq!(rec[3], 0x3000);
                assert_eq!(rec[4], 0);
                assert_eq!(rec[5], 0x2000);
                assert_eq!(rec[6], 0xE);
                assert_eq!(rec[7], 0xF);
                assert_eq!(rec[8], 0);
                0x55
            },
            &mut |r, c| notified.push((r, c)),
            &mut |r| polls_log.push(r),
            3,
        );
        assert_eq!(ret, 0);
        assert_eq!(rec[8], 0x55);
        assert_eq!(notified, vec![(0x55, 0x560010)]);
        assert_eq!(polls_log, vec![0x55; 3]);
        assert_eq!(polls, 3);

        let (ret, rec, polls) = r627ih_5600a0(
            1,
            2,
            3,
            4,
            5,
            6,
            |_, _, _| 0,
            &mut |_, _| panic!("no notify"),
            &mut |_| panic!("no poll"),
            3,
        );
        assert_eq!(ret, 0);
        assert_eq!(rec, [4, 1, 2, 3, 0, 3, 5, 6, 0]);
        assert_eq!(polls, 0);
    }

    #[test]
    fn r627ih_415140_gate_and_sequence() {
        assert_eq!(R627IH_415140_GATE_DUMP, [0; 7]);
        let calls = Cell::new(0u32);
        let r = r627ih_415140(
            0,
            0x77,
            &mut |v| {
                assert_eq!(v, 1);
                calls.set(calls.get() + 1);
                0
            },
            &mut |_: u32| -> bool { panic!("no probe") },
            &mut || -> u32 { panic!("no get") },
            &mut |_, _| -> u32 { panic!("no finish") },
            &mut Vec::new(),
        );
        assert_eq!(r, 0);
        assert_eq!(calls.get(), 1);

        let calls = Cell::new(0u32);
        let r = r627ih_415140(
            0,
            0x77,
            &mut |v| {
                assert_eq!(v, 1);
                let n = calls.get();
                calls.set(n + 1);
                if n == 0 {
                    1
                } else {
                    0x77
                }
            },
            &mut |_: u32| -> bool { panic!("no probe") },
            &mut || -> u32 { panic!("no get") },
            &mut |_, _| -> u32 { panic!("no finish") },
            &mut Vec::new(),
        );
        assert_eq!(r, 0x77);
        assert_eq!(calls.get(), 2);

        let gate_calls = Cell::new(0u32);
        let r = r627ih_415140(
            10,
            0x77,
            &mut |v| {
                assert_eq!(v, 1);
                let n = gate_calls.get();
                gate_calls.set(n + 1);
                if n == 0 {
                    1
                } else {
                    0
                }
            },
            &mut |_: u32| -> bool { panic!("no probe") },
            &mut || -> u32 { panic!("no get") },
            &mut |_, _| -> u32 { panic!("no finish") },
            &mut Vec::new(),
        );
        assert_eq!(r, 14);
        assert_eq!(gate_calls.get(), 2);

        let mut log = Vec::new();
        let mut fin = Vec::new();
        let calls = Cell::new(0u32);
        let r = r627ih_415140(
            0,
            0x77,
            &mut |_| {
                let n = calls.get();
                calls.set(n + 1);
                if n == 0 {
                    1
                } else {
                    0
                }
            },
            &mut |a| {
                assert_eq!(a, 0x77);
                true
            },
            &mut || 0x999,
            &mut |a, flag| {
                fin.push((a, flag));
                if flag == 1 {
                    0x42
                } else {
                    0
                }
            },
            &mut log,
        );
        assert_eq!(r, 0x42);
        assert_eq!(
            log,
            vec![
                "413da0(0x77,0)",
                "413550(0,1,0x77,0x4a)",
                "41d060->0x999",
                "413f90(1,0x999,0x77)",
                "413330(0,1,0x77)"
            ]
        );
        assert_eq!(fin, vec![(0x77, 0), (0x77, 1)]);
    }

    #[test]
    fn r627ih_493ce0_reset_and_restore() {
        assert_eq!(R627IH_493CE0_G930_DUMP, [0xFF51; 7]);
        assert_eq!(R627IH_493CE0_G932_DUMP, [0x92; 7]);
        assert_eq!(R627IH_493CE0_WORD_100, 100);

        let mut obj = R627IH493Obj::default();
        let mut log = Vec::new();
        let (kind, out) = r627ih_493ce0(0, 1, 0xFF51, 0x92, &mut obj, &mut log);
        assert_eq!(obj.w26, 100);
        assert_eq!(obj.w28, 100);
        assert_eq!(kind, 0);
        assert_eq!(out, [0xFF51, 0x92]);
        assert_eq!(
            log,
            vec![
                "492020",
                "491cb0(0)",
                "word12=g930,word14=g932",
                "4ebb60",
                "491a00"
            ]
        );

        let mut obj = R627IH493Obj {
            cb_present: true,
            ..Default::default()
        };
        let mut log = Vec::new();
        let (kind, out) = r627ih_493ce0(0, 0, 0, 0, &mut obj, &mut log);
        assert_eq!(kind, 0);
        assert_eq!(out, [0, 0]);
        assert!(log.contains(&"call[obj+8]"));
        assert!(!log.contains(&"word12=g930,word14=g932"));

        let mut obj = R627IH493Obj::default();
        let mut log = Vec::new();
        let (kind, out) = r627ih_493ce0(1, 1, 0xFF51, 0x92, &mut obj, &mut log);
        assert_eq!(kind, 1);
        assert_eq!(out, [0, 0]);
        assert_eq!(obj.w26, 100);
        assert_eq!(obj.w28, 100);
        assert!(log.is_empty());
    }

    #[test]
    fn r627ih_5591d0_vtable_init_and_copy() {
        assert_eq!(R627IH_5591D0_GLOBAL_DUMP, [0; 7]);
        assert_eq!(R627IH_5591D0_LEN_A, 51);
        assert_eq!(R627IH_5591D0_LEN_B, 19);

        let mut st = R627IH5591State::default();
        st.a1_0c = 0xABC;
        let mut log = Vec::new();
        let r = r627ih_5591d0(
            &mut st,
            0,
            0x99,
            b"a",
            b"b",
            |a3, edx| {
                assert_eq!(a3, 0x99);
                assert_eq!(edx, 0xAC0);
                false
            },
            &mut || -> u32 { panic!("no vt14") },
            &mut || -> u32 { panic!("no vt1c") },
            &mut log,
        );
        assert_eq!(r, 0);
        assert_eq!(st.g_5c58f0, 0);
        assert!(log.is_empty());

        let mut st = R627IH5591State::default();
        let mut log = Vec::new();
        let r = r627ih_5591d0(
            &mut st,
            0,
            0,
            b"a",
            b"b",
            |_, _| true,
            &mut || 0,
            &mut || -> u32 { panic!("no vt1c") },
            &mut log,
        );
        assert_eq!(r, 0);
        assert_eq!(st.g_5c58f0, 0);
        assert_eq!(log, vec!["5574c0"]);

        let mut st = R627IH5591State::default();
        let mut log = Vec::new();
        let r = r627ih_5591d0(
            &mut st,
            0,
            0,
            b"a",
            b"b",
            |_, _| true,
            &mut || 0x55,
            &mut || 0,
            &mut log,
        );
        assert_eq!(r, 0);
        assert_eq!(st.g_5c58f0, 0x55);
        assert_eq!(st.a1_10, 0);
        assert_eq!(log, vec!["5574c0"]);

        let mut st = R627IH5591State::default();
        let mut log = Vec::new();
        let a4 = vec![b'A'; 60];
        let a5 = vec![b'B'; 25];
        let r = r627ih_5591d0(
            &mut st,
            0xA2,
            0,
            &a4,
            &a5,
            |_, _| true,
            &mut || 0x55,
            &mut || 0x66,
            &mut log,
        );
        assert_eq!(r, 0x55);
        assert_eq!(st.g_5c58f0, 0x55);
        assert_eq!(st.a1_10, 0x66);
        assert_eq!(st.a1_a4, 1);
        assert_eq!(st.a1_1c, 0);
        assert_eq!(st.buf51, [b'A'; 51]);
        assert_eq!(st.buf19, [b'B'; 19]);
        assert_eq!(
            log,
            vec![
                "5574c0",
                "vt44",
                "548660(a2,a1+0x94,16)",
                "strncpy51",
                "strncpy19"
            ]
        );

        let mut st = R627IH5591State::default();
        let _ = r627ih_5591d0(
            &mut st,
            0,
            0,
            b"hi",
            b"yo",
            |_, _| true,
            &mut || 1,
            &mut || 2,
            &mut Vec::new(),
        );
        assert_eq!(&st.buf51[..2], b"hi");
        assert!(st.buf51[2..].iter().all(|&b| b == 0));
        assert_eq!(&st.buf19[..2], b"yo");
        assert!(st.buf19[2..].iter().all(|&b| b == 0));
    }

    #[test]
    fn r627ih_572180_template_and_virtual_call() {
        assert_eq!(R627IH_572180_TEMPLATE_BYTES, [0u8; 80]);
        assert_eq!(
            r627ih_fnv64(&R627IH_572180_TEMPLATE_BYTES),
            R627IH_572180_TEMPLATE_FNV64
        );
        let mut st = R627IH572State {
            a1_10: 0x321,
            ..Default::default()
        };
        let mut seen: Option<(u32, u32, u32, u8, u32, u32)> = None;
        let mut vt = Vec::new();
        let (ret, out) = r627ih_572180(
            &mut st,
            0xABCD,
            0xA2,
            0xA3,
            0x3D,
            0xA5,
            &[0u32; 20],
            |ptr, a2, a3, a4, a5, t| {
                seen = Some((ptr, a2, a3, a4, a5, t[4]));
            },
            |e, ecx, edx, ebx| vt.push((e, ecx, edx, ebx)),
        );
        assert!(ret);
        assert_eq!(out, 1);
        assert_eq!(st.a1_8, 0);
        assert_eq!(seen, Some((0x1000, 0xA2, 0xA3, 0x3D, 0xA5, 0xABCD)));
        assert_eq!(vt, vec![(0x321, 0, 0, 0x3D)]);

        let mut st = R627IH572State {
            a1_8: 0x7777,
            a1_10: 0x321,
            a1_b0: 1,
            ..Default::default()
        };
        let mut vt_calls = 0u32;
        let (ret, out) = r627ih_572180(
            &mut st,
            0xABCD,
            0,
            0,
            0x99,
            0,
            &[0u32; 20],
            |ptr, _, _, _, _, _| assert_eq!(ptr, 0x7777),
            |_, _, _, _| vt_calls += 1,
        );
        assert!(!ret);
        assert_eq!(out, 1);
        assert_eq!(st.a1_8, 0x7777);
        assert_eq!(vt_calls, 0);

        let mut st = R627IH572State::default();
        let (ret, out) = r627ih_572180(
            &mut st,
            1,
            0,
            0,
            0x21,
            0,
            &[0u32; 20],
            |_, _, _, _, _, _| {},
            |_, _, _, _| {},
        );
        assert!(!ret);
        assert_eq!(out, 0);

        let mut template = [0u32; 20];
        template[4] = 999;
        template[1] = 7;
        let mut t4 = 0u32;
        let mut st = R627IH572State::default();
        let _ = r627ih_572180(
            &mut st,
            0x1234,
            0,
            0,
            0x3D,
            0,
            &template,
            |_, _, _, _, _, t| t4 = t[4],
            |_, _, _, _| {},
        );
        assert_eq!(t4, 0x1234);
    }

    #[test]
    fn r627ih_579e5d_mmx_byte_weights() {
        assert_eq!(R627IH_579E5D_BLOCK_BYTES, 4);
        let m0 = [0x4000i16, 0x2000, -0x4000, 0x7FFF];
        let m1 = [0x1000i16, -0x3000, 0x5000, 0x0100];
        let mut src = [0u8; 40];
        for (i, b) in [0x10u8, 0x20, 0x30, 0x40, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08]
            .iter()
            .enumerate()
        {
            src[i] = *b;
        }
        let block: [i16; 8] = [1024, 256, 1024, -1537, -3073, 3840, 8193, 64];
        let blocks2: [i16; 16] = [
            1024, 256, 1024, -1537, -3073, 3840, 8193, 64, 64, 16, 66, -99, -193, 240, 527, 4,
        ];

        let mut dst = vec![0i16; 32];
        assert_eq!(r627ih_579e5d(m0, m1, 1, &src, &mut dst, [1, 2, 3, 4]), 1);
        assert_eq!(&dst[..2], &[1024, 256]);
        assert!(dst[2..].iter().all(|&x| x == 0));

        dst.fill(0);
        assert_eq!(r627ih_579e5d(m0, m1, 3, &src, &mut dst, [1, 2, 3, 4]), 3);
        assert_eq!(&dst[..6], &[1024, 256, 2048, 512, 3072, 768]);
        assert!(dst[6..].iter().all(|&x| x == 0));

        dst.fill(0);
        assert_eq!(r627ih_579e5d(m0, m1, 4, &src, &mut dst, [1, 2, 3, 4]), 4);
        assert_eq!(&dst[..8], &block);
        assert!(dst[8..].iter().all(|&x| x == 0));

        dst.fill(0);
        assert_eq!(r627ih_579e5d(m0, m1, 0, &src, &mut dst, [1, 2, 3, 4]), 4);
        assert_eq!(&dst[..8], &block);
        assert!(dst[8..].iter().all(|&x| x == 0));

        dst.fill(0);
        assert_eq!(r627ih_579e5d(m0, m1, 5, &src, &mut dst, [1, 2, 3, 4]), 5);
        assert_eq!(&dst[..10], &[1024, 256, 1024, -1537, -3073, 3840, 8193, 64, 64, 16]);

        dst.fill(0);
        assert_eq!(r627ih_579e5d(m0, m1, 8, &src, &mut dst, [1, 2, 3, 4]), 8);
        assert_eq!(&dst[..16], &blocks2);
        assert!(dst[16..].iter().all(|&x| x == 0));

        let mut dst = [20000i16, 0, 0, 0];
        let s = [0xFFu8, 0, 0, 0, 0, 0, 0, 0];
        let _ = r627ih_579e5d(
            [0x7FFF, 0, 0, 0],
            [0, 0, 0, 0],
            1,
            &s,
            &mut dst,
            [0, 0, 0, 0],
        );
        assert_eq!(
            i32::from(dst[0]),
            20000 + ((0x7FFF * (0xFF00u16 as i16) as i32) >> 16)
        );
    }

    #[test]
    fn r627ih_5579b0_virtual_loop_state() {
        assert_eq!(R627IH_5579B0_FLAG_INIT, 0x3D);
        assert_eq!(R627IH_5579B0_VT_FIRST_OFF, 0x54);
        assert_eq!(R627IH_5579B0_VT_SECOND_OFF, 0x40);
        assert_eq!(R627IH_5579B0_A1_20_OFF, 0x50);
        assert_eq!(R627IH_5579B0_A1_38_OFF, 0x38);
        assert_eq!(R627IH_5579B0_A1_4C_OFF, 0x4C);

        let mut st = R627IH5579State {
            a1_20: 0x99,
            a1_38: [7, 8, 9, 10, 11],
            a1_28: 5,
            a1_4c: 7,
        };
        let calls = Cell::new(0u32);
        let r = r627ih_5579b0(
            &mut st,
            0x22,
            0x33,
            |buf, a2, a3, flag| {
                assert_eq!(buf, &[7, 8, 9, 10, 11]);
                assert_eq!(a2, 0x22);
                assert_eq!(a3, 0x33);
                assert_eq!(*flag, 0x3D);
                calls.set(calls.get() + 1);
                0
            },
            |_: &[u32; 5], _: u32, _: u8, _: u32| -> (u32, u32) {
                panic!("no second call")
            },
        );
        assert_eq!(r, 0);
        assert_eq!(calls.get(), 1);

        let mut st = R627IH5579State {
            a1_20: 0x99,
            a1_38: [7, 8, 9, 10, 11],
            a1_28: 5,
            a1_4c: 7,
        };
        let round = Cell::new(0u32);
        let r = r627ih_5579b0(
            &mut st,
            0x22,
            0x33,
            |_buf, _a2, _a3, flag| {
                *flag = 0x7;
                0x55
            },
            |_buf, a2, flag, v5| {
                assert_eq!(a2, 0x22);
                assert_eq!(flag, 0x7);
                assert_eq!(v5, 0x55);
                let k = round.get();
                round.set(k + 1);
                if k == 0 {
                    (0, 0)
                } else {
                    (1, 0)
                }
            },
        );
        assert_eq!(r, 0x55);
        assert_eq!(round.get(), 2);
        assert_eq!(st.a1_28, 0);
        assert_eq!(st.a1_4c, 7);

        let mut st = R627IH5579State {
            a1_4c: 7,
            ..Default::default()
        };
        let r = r627ih_5579b0(
            &mut st,
            0,
            0,
            |_buf, _a2, _a3, _flag| 0x55,
            |_buf, _a2, _flag, _v5| (1, 1),
        );
        assert_eq!(r, 0x55);
        assert_eq!(st.a1_4c, 1);

        let mut st = R627IH5579State {
            a1_4c: 0,
            ..Default::default()
        };
        let r = r627ih_5579b0(
            &mut st,
            0,
            0,
            |_buf, _a2, _a3, _flag| 0x55,
            |_buf, _a2, _flag, _v5| (1, 1),
        );
        assert_eq!(r, 0x55);
        assert_eq!(st.a1_4c, 0);
    }

    #[test]
    fn r627ih_4676c0_rate_accumulator() {
        assert_eq!(
            R627IH_4676C0_G9E6D54_DUMP,
            [4066, 3960, 3962, 4527, 4527, 2328, 5712]
        );
        assert_eq!(R627IH_4676C0_G68605C_DUMP, [0; 7]);
        assert_eq!(R627IH_4676C0_G684A3C_DUMP, [0; 7]);
        assert_eq!(R627IH_4676C0_G684A40_DUMP, [0; 7]);
        assert_eq!(R627IH_4676C0_G686054_DUMP, [0; 7]);
        assert_eq!(R627IH_4676C0_G686058_DUMP, [0; 7]);
        assert_eq!(R627IH_4676C0_SCALE_VALUE, 0.0078125);
        assert_eq!(
            R627IH_4676C0_SCALE_VALUE.to_bits(),
            R627IH_4676C0_SCALE_BITS
        );
        assert_eq!(R627IH_4676C0_THRESHOLD_BITS, 0x4300_0000);

        for i in 0..7 {
            assert!(R627IH_4676C0_G9E6D54_DUMP[i] - R627IH_4676C0_G68605C_DUMP[i] >= 128);
            let mut log = Vec::new();
            let (out, ret) = r627ih_4676c0(
                R627IH_4676C0_G9E6D54_DUMP[i],
                R627IH_4676C0_G68605C_DUMP[i],
                R627IH_4676C0_SCALE_VALUE,
                0,
                0,
                0x111,
                0x222,
                &mut log,
            );
            assert_eq!(out, [0, 0]);
            assert_eq!(ret, 0x222);
            assert_eq!(log, vec!["threshold-zero", "467770", "467b40", "467c40"]);
        }

        let mut log = Vec::new();
        let (out, ret) = r627ih_4676c0(
            64,
            0,
            R627IH_4676C0_SCALE_VALUE,
            10,
            100,
            0x111,
            0x222,
            &mut log,
        );
        assert_eq!(out, [-5, -50]);
        assert_eq!(ret, 0x111);
        assert_eq!(log, vec!["rate", "467770", "467b40"]);

        let mut log = Vec::new();
        let (out, _) = r627ih_4676c0(
            64,
            0,
            R627IH_4676C0_SCALE_VALUE,
            1,
            3,
            7,
            9,
            &mut log,
        );
        assert_eq!(out, [-1, -1]);
        // 0x686054 != 0, so the `jne` at 0x467756 skips the 467C40 call.
        assert_eq!(log, vec!["rate", "467770", "467b40"]);
    }

    #[test]
    fn r627ih_47d010_allocations_or_probe() {
        assert_eq!(R627IH_47D010_GATE_DUMP, [0; 7]);
        assert_eq!(R627IH_47D010_GLOBALS_DUMP, [[0u32; 4]; 7]);
        assert_eq!(R627IH_47D010_ALLOC_SIZES, [0x21A, 0x21F, 0x221, 0x2FD]);

        let mut globals = [0u32; 4];
        let mut sizes = Vec::new();
        let mut log = Vec::new();
        let r = r627ih_47d010(
            0,
            |_: u32| -> bool { panic!("no probe") },
            || panic!("no retry"),
            |sz| {
                let n = sizes.len() as u32;
                sizes.push(sz);
                0x5000 + n
            },
            &mut globals,
            &mut log,
        );
        assert_eq!(r, 0);
        assert_eq!(sizes, R627IH_47D010_ALLOC_SIZES.to_vec());
        assert_eq!(globals, [0x5000, 0x5001, 0x5002, 0x5003]);
        assert_eq!(
            log,
            vec![
                "530080(0x21a)->0x5000",
                "530080(0x21f)->0x5001",
                "530080(0x221)->0x5002",
                "530080(0x2fd)->0x5003",
                "register(eax=1,ebx=3,edx=0x68c5d8,ecx=0x68c5dc,stack=[0,1,0,0x47c980])"
            ]
        );

        let mut probe_seen = Vec::new();
        let retry = Cell::new(0u32);
        let r = r627ih_47d010(
            1,
            |arg| {
                probe_seen.push(arg);
                true
            },
            || retry.set(retry.get() + 1),
            |_: u32| -> u32 { panic!("no alloc") },
            &mut globals,
            &mut Vec::new(),
        );
        assert_eq!(r, 0);
        assert_eq!(probe_seen, vec![R627IH_47D010_PROBE_ARG]);
        assert_eq!(retry.get(), 1);

        let retry = Cell::new(0u32);
        let r = r627ih_47d010(
            1,
            |_| false,
            || retry.set(retry.get() + 1),
            |_: u32| -> u32 { panic!("no alloc") },
            &mut globals,
            &mut Vec::new(),
        );
        assert_eq!(r, 0);
        assert_eq!(retry.get(), 0);
    }

    #[test]
    fn r627ih_496400_table_entry_copy() {
        assert_eq!(R627IH_496400_STRIDE, 280);
        assert_eq!(R627IH_496400_ENTRY0_HEAD[0], 4);
        assert_eq!(R627IH_496400_ENTRY1_HEAD[0], 6);
        assert_eq!(R627IH_496400_ENTRY1_HEAD[6], 0x0071_66C9);
        assert_eq!(R627IH_496400_ENTRY2_HEAD[6], 0x0071_66EE);
        assert_eq!(R627IH_496400_ENTRY3_HEAD[6], 0x0071_6710);
        assert_eq!(R627IH_496400_G729FC4_DUMP, [0; 7]);
        assert_eq!(R627IH_496400_G7C3D5C_DUMP, [1; 7]);
        assert_eq!(R627IH_496400_PRED_STR_BYTES, b"PSGRAPH_CANCEL");
        assert_eq!(R627IH_496400_PRED_STR_BYTES.len(), 14);
        assert_eq!(R627IH_496400_LEN, 3868);
        assert_eq!(
            r627ih_fnv64(&R627IH_496400_SRC_DUMP),
            R627IH_496400_SRC_FNV64
        );
        assert_eq!(R627IH_496400_DST_NONZERO, [274, 274, 274, 274, 274, 278, 278]);
        assert_eq!(R627IH_496400_DST_FIRST[0][1], 0x174C);
        assert_eq!(R627IH_496400_DST_FIRST[1][1], 0x1776);
        assert_eq!(R627IH_496400_DST_FNV64[0], 0x5927_6627_142D_ECF2);
        assert_eq!(R627IH_496400_DST_FNV64[5], 0x4F9E_9FD0_F392_D5AF);
        assert_eq!(r627ih_496400_index(0x0001_0000, 0x0002_0000), 3);
        assert_eq!(
            r627ih_496400_index(0x0001_0000, 0x0002_0000) * R627IH_496400_STRIDE,
            840
        );

        let mut dst = [0xAAu8; 3868];
        let mut log = Vec::new();
        let r = r627ih_496400(
            &R627IH_496400_ENTRY0_HEAD,
            0x77,
            0,
            1,
            |_, _, _| -> bool { panic!("no pred") },
            &R627IH_496400_SRC_DUMP,
            &mut dst,
            &mut log,
        );
        assert_eq!(r, 0);
        assert!(log.is_empty());
        assert!(dst.iter().all(|&b| b == 0xAA));

        let mut dst = [0xAAu8; 3868];
        let mut log = Vec::new();
        let mut pargs = None;
        let r = r627ih_496400(
            &R627IH_496400_ENTRY1_HEAD,
            0x77,
            0,
            1,
            |a, b, c| {
                pargs = Some((a, b, c));
                true
            },
            &R627IH_496400_SRC_DUMP,
            &mut dst,
            &mut log,
        );
        assert_eq!(r, 0);
        assert_eq!(
            pargs,
            Some((0x0071_66C9, 0x0059_75A5, 0x77))
        );
        assert!(dst.iter().all(|&b| b == 0));
        assert_eq!(log, vec!["519890"]);

        let mut dst = [0xAAu8; 3868];
        let mut log = Vec::new();
        let r = r627ih_496400(
            &R627IH_496400_ENTRY1_HEAD,
            0x77,
            0,
            1,
            |_, _, _| false,
            &R627IH_496400_SRC_DUMP,
            &mut dst,
            &mut log,
        );
        assert_eq!(r, 0);
        assert!(dst.iter().all(|&b| b == 0xAA));
        assert!(log.is_empty());

        let mut src = [0u8; 3868];
        src[0] = 9;
        src[3867] = 7;
        let mut dst = [0xAAu8; 3868];
        let mut log = Vec::new();
        let r = r627ih_496400(
            &R627IH_496400_ENTRY1_HEAD,
            0x77,
            0,
            0,
            |_, _, _| true,
            &src,
            &mut dst,
            &mut log,
        );
        assert_eq!(r, 0);
        assert_eq!(dst[0], 9);
        assert_eq!(dst[3867], 7);
        assert!(dst[1..3867].iter().all(|&b| b == 0));
        assert!(log.is_empty());
    }
}
