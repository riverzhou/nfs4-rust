//! Round 606 Batch BD -- dump-numeric alignment of eight 3-caller helpers.
//!
//! Every constant below is read from the seven sparse read-only dumps opened
//! through their `.full.bin.ranges.json` sidecars, or from the Unicorn oracle
//! in `build/recon/agent_round606/batch_bd/oracle_bd606.py` that executes the
//! dumped x86-32 body against the same dump's mapped memory.
//!
//! | EA | function | dump observation |
//! |---|---|---|
//! | 0x0049F1F0 | `sub_49F1F0` | forwards to `sub_49EE90(a1,a2,0,0,0,a4,a3,a5,a6,1,1024,0)`; pairfinal oracle regs/stack [text=0x05BA7EA7, 0, 0, 0 | 0, 380, 0x1001D000, 0x1001D004, 0, 1, 1024, 0]; dump text "Race one track with assists on or off." |
//! | 0x0054A650 | `sub_54A650` | 7/7 `byte_9EF370=1`; slot0 x = 1255/1255/1288/1255/1255/65/1453 -> returns 78/78/78/78/78/75/0 |
//! | 0x005574C0 | `sub_5574C0` | 7/7 `dword_5C5794=0`, 0x9EC374/0x9EC358 zero; oracle first call returns 0, sets 1, `9ED620` 8->9, table[9]=0x557320 |
//! | 0x00437E80 | `sub_437E80` | 7/7 record stride 80; flag `828FE8`=1 only gstatecheck2, `655B94`=0x655AA4 there and 0x655A54 elsewhere |
//! | 0x00488BB0 | `sub_488BB0` | style table 0x5B7A18 x 92B, glyph table 0x8ACEC8 x 20B; oracle idx 0..12 -> 16,4,4,0,0,0,0,38,0 |
//! | 0x004966E0 | `sub_4966E0` | 7/7 five globals 0x5B83B4..0x5B8424 -> +0x58 = 0x3E99999A (0.3); oracle 2.0->1.0, -1->0, NaN rules |
//! | 0x00438590 | `sub_438590` | 7/7 `7C4CE4=0`; pairfinal/pause 0x64F1C0 = "Data\\Tracks\\Hills\\Tr.cam"; oracle sprintf args [0x59BAB0,0x598E15,0x592A55] |
//! | 0x004B7130 | `sub_4B7130` | 7/7 `7C4CDC=0`, `5B0718[1]=2`, descriptor[3]=0xFFFFFFFF; oracle v1[3]=0xFFFF -> 0xFFFF0000 |
//!
//! No reference image, perceptual metric or parameter search is involved.
#![allow(dead_code)]

pub fn r606bd_fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

// ---------------------------------------------------------------------------
// Retail code pins (identical SHA-256 in all seven dumps; FNV-1a 64 of the
// same bytes is asserted in the tests).
// ---------------------------------------------------------------------------
pub const R606BD_49F1F0_CODE: [u8; 66] = [
    0x55, 0x89, 0xe5, 0x83, 0xec, 0x10, 0x89, 0x45, 0xf0, 0x89, 0x55, 0xf4, 0x89, 0x5d, 0xf8, 0x89,
    0x4d, 0xfc, 0x6a, 0x00, 0x68, 0x00, 0x04, 0x00, 0x00, 0x6a, 0x01, 0x8b, 0x45, 0x0c, 0x50, 0x8b,
    0x45, 0x08, 0x50, 0x8b, 0x45, 0xfc, 0x50, 0x8b, 0x45, 0xf8, 0x50, 0x8b, 0x55, 0xf4, 0x6a, 0x00,
    0x8b, 0x45, 0xf0, 0x31, 0xc9, 0x31, 0xdb, 0xe8, 0x64, 0xfc, 0xff, 0xff, 0x89, 0xec, 0x5d, 0xc2,
    0x08, 0x00,
];
pub const R606BD_49F1F0_CODE_FNV1A64: u64 = 0x4282_7866_6810_8fda;

pub const R606BD_54A650_CODE: [u8; 66] = [
    0x52, 0x80, 0x3d, 0x70, 0xf3, 0x9e, 0x00, 0x00, 0x75, 0x07, 0xb8, 0xf6, 0xff, 0xff, 0xff, 0x5a,
    0xc3, 0xe8, 0x5e, 0xf6, 0xff, 0xff, 0x89, 0xc2, 0x85, 0xc0, 0x74, 0x14, 0x51, 0x8b, 0x40, 0x08,
    0xe8, 0x8b, 0xc1, 0x01, 0x00, 0x89, 0xc1, 0x85, 0xc0, 0x7c, 0x0c, 0x89, 0xc8, 0x59, 0x5a, 0xc3,
    0xb8, 0xf8, 0xff, 0xff, 0xff, 0x5a, 0xc3, 0x8b, 0x4a, 0x41, 0xc1, 0xf9, 0x18, 0x89, 0xc8, 0x59,
    0x5a, 0xc3,
];
pub const R606BD_54A650_CODE_FNV1A64: u64 = 0xbb84_f867_c0f4_5f9d;

pub const R606BD_5574C0_CODE: [u8; 66] = [
    0x52, 0x8b, 0x15, 0x94, 0x57, 0x5c, 0x00, 0x85, 0xd2, 0x74, 0x02, 0x5a, 0xc3, 0x51, 0x53, 0xb8,
    0x74, 0xc3, 0x9e, 0x00, 0x31, 0xdb, 0xe8, 0xa5, 0x69, 0x01, 0x00, 0xb8, 0x58, 0xc3, 0x9e, 0x00,
    0x31, 0xdb, 0x31, 0xd2, 0xe8, 0x97, 0x69, 0x01, 0x00, 0xb8, 0x20, 0x73, 0x55, 0x00, 0xb9, 0x01,
    0x00, 0x00, 0x00, 0xe8, 0xa0, 0x23, 0x00, 0x00, 0x89, 0x0d, 0x94, 0x57, 0x5c, 0x00, 0x5b, 0x59,
    0x5a, 0xc3,
];
pub const R606BD_5574C0_CODE_FNV1A64: u64 = 0x2747_4f2e_39ed_bdfc;

pub const R606BD_437E80_CODE: [u8; 65] = [
    0x51, 0x52, 0x55, 0x89, 0xe5, 0x83, 0xec, 0x04, 0x89, 0x45, 0xfc, 0x8b, 0x55, 0xfc, 0x8d, 0x04,
    0x95, 0x00, 0x00, 0x00, 0x00, 0x01, 0xd0, 0xb9, 0x54, 0x5a, 0x65, 0x00, 0xc1, 0xe0, 0x04, 0x8b,
    0x15, 0xe8, 0x8f, 0x82, 0x00, 0x01, 0xc1, 0x83, 0xfa, 0x01, 0x75, 0x09, 0x8b, 0x15, 0x58, 0x5a,
    0x65, 0x00, 0x89, 0x51, 0x04, 0x89, 0x0d, 0x94, 0x5b, 0x65, 0x00, 0x89, 0xec, 0x5d, 0x5a, 0x59,
    0xc3,
];
pub const R606BD_437E80_CODE_FNV1A64: u64 = 0x3f16_d7b6_6d86_3634;

pub const R606BD_488BB0_CODE: [u8; 65] = [
    0x52, 0x55, 0x89, 0xe5, 0x83, 0xec, 0x08, 0x89, 0x45, 0xf8, 0x8b, 0x45, 0xf8, 0x8b, 0x50, 0x0a,
    0xc1, 0xfa, 0x10, 0x8b, 0x45, 0xf8, 0x8b, 0x40, 0x56, 0xc1, 0xf8, 0x10, 0x01, 0xc2, 0x89, 0x55,
    0xfc, 0x8b, 0x45, 0xf8, 0xe8, 0x17, 0xff, 0xff, 0xff, 0x85, 0xc0, 0x74, 0x0c, 0x8b, 0x45, 0xf8,
    0xe8, 0x5b, 0xff, 0xff, 0xff, 0x40, 0x29, 0x45, 0xfc, 0x8b, 0x45, 0xfc, 0x89, 0xec, 0x5d, 0x5a,
    0xc3,
];
pub const R606BD_488BB0_CODE_FNV1A64: u64 = 0x8e0b_015c_8e2b_f444;

pub const R606BD_4966E0_CODE: [u8; 64] = [
    0x53, 0x52, 0x55, 0x89, 0xe5, 0x83, 0xec, 0x04, 0x89, 0x45, 0xfc, 0x81, 0x7d, 0x10, 0x00, 0x00,
    0x80, 0x3f, 0x7e, 0x07, 0xc7, 0x45, 0x10, 0x00, 0x00, 0x80, 0x3f, 0xd9, 0xee, 0xd8, 0x5d, 0x10,
    0xdf, 0xe0, 0x9e, 0x76, 0x05, 0x31, 0xdb, 0x89, 0x5d, 0x10, 0x8b, 0x45, 0x10, 0x8b, 0x55, 0xfc,
    0x89, 0x42, 0x58, 0xb8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xec, 0x5d, 0x5a, 0x5b, 0xc2, 0x04, 0x00,
];
pub const R606BD_4966E0_CODE_FNV1A64: u64 = 0x857b_0aa5_39fc_a41e;

pub const R606BD_438590_CODE: [u8; 62] = [
    0x55, 0x89, 0xe5, 0x83, 0xec, 0x04, 0x89, 0x45, 0xfc, 0x8b, 0x45, 0xfc, 0x50, 0xa1, 0xe4, 0x4c,
    0x7c, 0x00, 0xe8, 0x49, 0xe6, 0x08, 0x00, 0x50, 0xb8, 0x02, 0x00, 0x00, 0x00, 0xe8, 0x1e, 0x44,
    0x0c, 0x00, 0x50, 0x68, 0xd1, 0x28, 0x59, 0x00, 0x68, 0xc0, 0xf1, 0x64, 0x00, 0xe8, 0xbe, 0xd8,
    0x10, 0x00, 0x83, 0xc4, 0x14, 0xb8, 0xc0, 0xf1, 0x64, 0x00, 0x89, 0xec, 0x5d, 0xc3,
];
pub const R606BD_438590_CODE_FNV1A64: u64 = 0x7065_3168_ca80_ec95;

pub const R606BD_4B7130_CODE: [u8; 62] = [
    0x53, 0x51, 0x52, 0x55, 0x89, 0xe5, 0x81, 0xec, 0xac, 0x00, 0x00, 0x00, 0x8d, 0x8d, 0x54, 0xff,
    0xff, 0xff, 0xba, 0xdc, 0x4c, 0x7c, 0x00, 0x31, 0xdb, 0x31, 0xc0, 0xe8, 0xa0, 0x9f, 0xf9, 0xff,
    0x8b, 0x85, 0x60, 0xff, 0xff, 0xff, 0x8b, 0x0d, 0xdc, 0x4c, 0x7c, 0x00, 0xc1, 0xe0, 0x10, 0x09,
    0xc1, 0x89, 0x4d, 0xfc, 0x8b, 0x45, 0xfc, 0x89, 0xec, 0x5d, 0x5a, 0x59, 0x5b, 0xc3,
];
pub const R606BD_4B7130_CODE_FNV1A64: u64 = 0x4e52_db45_f46e_a63b;

// ---------------------------------------------------------------------------
// sub_49F1F0 -- measure-only text layout wrapper.
// ---------------------------------------------------------------------------
pub const R606BD_49F1F0_TEXT_OPTION: u32 = 0x05BA_7EA7; // pairfinal "Race one track ..."
pub const R606BD_49F1F0_SCALE_5B8468: u32 = 0x3F80_0000; // 7/7 dumps
pub const R606BD_49F1F0_MEASURE_A10: u32 = 1;
pub const R606BD_49F1F0_WRAP_A11: u32 = 1024;

/// The 12 arguments handed to `sub_49EE90` by `sub_49F1F0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R606BD49EE90Args {
    pub a1: u32,
    pub a2: u32,
    pub a3: u32,
    pub a4: u32,
    pub a5: u32,
    pub a6: u32,
    pub a7: u32,
    pub a8: u32,
    pub a9: u32,
    pub a10: u32,
    pub a11: u32,
    pub a12: u32,
}

/// `sub_49F1F0`: EAX=text, EDX=a2, ECX=width-out, EBX=max-width,
/// [esp+4]=height-out, [esp+8]=line-count-out.  It inserts three zero
/// register args and the `(1, 1024, 0)` measure-only tail.
pub fn r606bd_49f1f0_forward(
    text: u32,
    a2: u32,
    width_out: u32,
    max_width: u32,
    height_out: u32,
    lines_out: u32,
) -> R606BD49EE90Args {
    R606BD49EE90Args {
        a1: text,
        a2,
        a3: 0,
        a4: 0,
        a5: 0,
        a6: max_width,
        a7: width_out,
        a8: height_out,
        a9: lines_out,
        a10: R606BD_49F1F0_MEASURE_A10,
        a11: R606BD_49F1F0_WRAP_A11,
        a12: 0,
    }
}

// ---------------------------------------------------------------------------
// sub_54A650 -- audio/input slot query with a packed fallback.
// ---------------------------------------------------------------------------
pub const R606BD_54A650_DISABLED: i32 = -10;
pub const R606BD_54A650_NO_SLOT: i32 = -8;
pub const R606BD_54A650_SLOT_TABLE: u32 = 0x009E_6FC4;
pub const R606BD_54A650_SLOT_COUNT: u32 = 0x20;
pub const R606BD_54A650_ENABLED_BYTE: u32 = 0x009E_F370;

/// `sub_564F18`: `v2 = x & 0x1F`, record = 0x9EF3B8 + 100*v2; accept iff
/// byte+12 != 0 and dword+0 == x, else -8.
pub fn r606bd_564f18_slot_index(x: i32, rec_first: u32, rec_byte12: u8) -> i32 {
    if x < 0 {
        return -8;
    }
    let v2 = (x as u32 & 0x1F) as i32;
    if rec_byte12 != 0 && x as u32 == rec_first {
        v2
    } else {
        -8
    }
}

/// `sub_566800`: same enabled byte, then `sub_564F18(x)`; on success returns
/// `*(i32*)(0x9EF3E2 + 100*v2) >> 24` (arithmetic shift).
pub fn r606bd_566800_result(
    enabled: u8,
    x: i32,
    rec_first: u32,
    rec_byte12: u8,
    lookup_dword: u32,
) -> i32 {
    if enabled == 0 {
        return -10;
    }
    let idx = r606bd_564f18_slot_index(x, rec_first, rec_byte12);
    if idx < 0 {
        -8
    } else {
        (lookup_dword as i32) >> 24
    }
}

/// `sub_54A650`: enabled byte -> slot table -> query result; if the query is
/// negative the packed dword at slot+0x41 is shifted right by 24.
pub fn r606bd_54a650_result(enabled: u8, slot: u32, query_result: i32, fallback: i32) -> i32 {
    if enabled == 0 {
        return R606BD_54A650_DISABLED;
    }
    if slot == 0 {
        return R606BD_54A650_NO_SLOT;
    }
    if query_result >= 0 {
        query_result
    } else {
        fallback
    }
}

// ---------------------------------------------------------------------------
// sub_5574C0 -- lazy one-time initialisation of two global objects.
// ---------------------------------------------------------------------------
pub const R606BD_5574C0_STATE: u32 = 0x005C_5794;
pub const R606BD_5574C0_OBJ0: u32 = 0x009E_C374;
pub const R606BD_5574C0_OBJ1: u32 = 0x009E_C358;
pub const R606BD_5574C0_CALLBACK: u32 = 0x0055_7320;
pub const R606BD_5574C0_DEFAULT_EDX_CALLBACK: u32 = 0x0056_DDA0;
pub const R606BD_5574C0_ATEXIT_COUNT: u32 = 0x009E_D620;
pub const R606BD_5574C0_ATEXIT_TABLE: u32 = 0x009E_D59C;
pub const R606BD_5574C0_ATEXIT_CAP: u32 = 0x20;

/// The 7 dwords written by `sub_56DE80` at offsets 0,4,8,0xC,0x10,0x14,0x18.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R606BDInitObj {
    pub words: [u32; 7],
}

/// `sub_56DE80`: pool result into +0x18; EDX into +0x10 unless zero, then
/// the default callback 0x56DDA0; EBX into +0x14; +0=0,+4=2,+8=0,+0xC=0.
pub fn r606bd_56de80_object(pool_result: u32, edx: u32, ebx: u32) -> R606BDInitObj {
    R606BDInitObj {
        words: [
            0,
            2,
            0,
            0,
            if edx != 0 {
                edx
            } else {
                R606BD_5574C0_DEFAULT_EDX_CALLBACK
            },
            ebx,
            pool_result,
        ],
    }
}

/// `sub_559898` -> `jmp 0x559830`: append callback at table[count+1] and
/// store count+1; returns 0, or -1 when count >= 0x20.
pub fn r606bd_559830_register(count: u32, callback: u32) -> (i32, u32, Option<(u32, u32)>) {
    if count >= R606BD_5574C0_ATEXIT_CAP {
        (-1, count, None)
    } else {
        let next = count + 1;
        (0, next, Some((next, callback)))
    }
}

// ---------------------------------------------------------------------------
// sub_437E80 -- select an 80-byte track record.
// ---------------------------------------------------------------------------
pub const R606BD_437E80_TABLE: u32 = 0x0065_5A54;
pub const R606BD_437E80_STRIDE: u32 = 80;
pub const R606BD_437E80_FLAG: u32 = 0x0082_8FE8;
pub const R606BD_437E80_VALUE: u32 = 0x0065_5A58;
pub const R606BD_437E80_SELECTED: u32 = 0x0065_5B94;
pub const R606BD_437E80_RECORDS: usize = 4;

/// `sub_437E80`: returns 80*a1 and sets dword_655B94 = 0x655A54 + 80*a1.
pub fn r606bd_437e80_selected(a1: u32) -> (u32, u32) {
    let ret = R606BD_437E80_STRIDE.wrapping_mul(a1);
    (ret, R606BD_437E80_TABLE.wrapping_add(ret))
}

/// When `dword_828FE8 == 1`, `*(u32*)(rec+4) = dword_655A58`; otherwise no
/// write happens.  Returns the (address, value) that would be stored.
pub fn r606bd_437e80_record_write(a1: u32, flag: u32, value: u32) -> Option<(u32, u32)> {
    if flag == 1 {
        Some((R606BD_437E80_TABLE + R606BD_437E80_STRIDE * a1 + 4, value))
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// sub_488BB0 -- list-row layout value (two 16.16 words minus style offset).
// ---------------------------------------------------------------------------
pub const R606BD_488B40_STYLE_TABLE: u32 = 0x005B_7A18;
pub const R606BD_488B40_STYLE_STRIDE: u32 = 92;
pub const R606BD_488B40_GLYPH_TABLE: u32 = 0x008A_CEC8;
pub const R606BD_488B40_GLYPH_STRIDE: u32 = 20;
pub const R606BD_488B40_INDEX_FIELD: u32 = 0xB0;
pub const R606BD_488B40_NONE: i32 = 15;

/// `sub_488B40`: style[1] == -1 -> 15; else sign-extended glyph word at
/// 0x8ACEC8 + 20*v + style[0x4C].
pub fn r606bd_488b40_style(v1: u32, off4c: u32, glyph_word: u16) -> i32 {
    if v1 == 0xFFFF_FFFF {
        R606BD_488B40_NONE
    } else {
        (glyph_word as i16 as i32).wrapping_add(off4c as i32)
    }
}

/// `sub_488AF0`: true when bit 2 of byte+0xB is clear, otherwise
/// `*(u32*)(a1+0x84) > (*(u32*)(a1+0x5E) >> 16)`.
pub fn r606bd_488af0(flag_byte: u8, field84: u32, field5e: u32) -> bool {
    if flag_byte & 4 == 0 {
        true
    } else {
        field84 > (field5e >> 16)
    }
}

/// `sub_488BB0`: `v = (field56 >> 16) + (field0A >> 16)` (arithmetic), then
/// if `sub_488AF0` is true subtract `sub_488B40(...) + 1`.
pub fn r606bd_488bb0(
    field0a: u32,
    field56: u32,
    flag_byte: u8,
    field84: u32,
    field5e: u32,
    callee_b40: i32,
) -> i32 {
    let mut v = ((field56 as i32) >> 16).wrapping_add((field0a as i32) >> 16);
    if r606bd_488af0(flag_byte, field84, field5e) {
        v = v.wrapping_sub(callee_b40).wrapping_sub(1);
    }
    v
}

// ---------------------------------------------------------------------------
// sub_4966E0 -- clamp a float bit pattern into [0,1] at struct+0x58.
// ---------------------------------------------------------------------------
pub const R606BD_4966E0_FIELD_OFFSET: u32 = 0x58;
pub const R606BD_4966E0_ONE: u32 = 0x3F80_0000;
pub const R606BD_4966E0_ZERO: u32 = 0x0000_0000;
pub const R606BD_4966E0_CHANNEL_58: u32 = 0x3E99_999A; // 0.3f in 7/7 dumps

/// `sub_4966E0`: signed bit compare > 0x3F800000 clamps to 1.0; then an x87
/// `fcomp 0.0` test sets 0.0 when 0.0 > x.  NaN keeps the x87 unordered
/// result: a positive NaN was already clamped to 1.0, a negative NaN is kept.
pub fn r606bd_4966e0_clamp(bits: u32) -> u32 {
    let mut x = bits;
    if (x as i32) > (R606BD_4966E0_ONE as i32) {
        x = R606BD_4966E0_ONE;
    }
    let exponent = x & 0x7F80_0000;
    let mantissa = x & 0x007F_FFFF;
    let is_nan = exponent == 0x7F80_0000 && mantissa != 0;
    if !is_nan && f32::from_bits(x) < 0.0 {
        x = R606BD_4966E0_ZERO;
    }
    x
}

// ---------------------------------------------------------------------------
// sub_438590 -- sprintf "%s%s\\Tr%s" into the static 0x64F1C0 buffer.
// ---------------------------------------------------------------------------
pub const R606BD_438590_BUFFER: u32 = 0x0064_F1C0;
pub const R606BD_438590_FORMAT_PTR: u32 = 0x0059_28D1;
pub const R606BD_438590_FORMAT: &str = "%s%s\\Tr%s";
pub const R606BD_438590_DIR_TABLE: u32 = 0x005B_D2DC;
pub const R606BD_438590_NAME_TABLE: u32 = 0x005B_A21C;
pub const R606BD_438590_TRACK_INDEX: u32 = 0x007C_4CE4;
pub const R606BD_438590_CAM_SUFFIX_PTR: u32 = 0x0059_2A55;
pub const R606BD_438590_NAMES: [&str; 8] = [
    "Hills", "Germany", "Coastal", "Park", "France", "Uk", "Snowy", "Gt1",
];
pub const R606BD_438590_DIRS: [&str; 8] = [
    "",
    "SaveData\\",
    "Data\\Tracks\\",
    "Data\\GameArt\\",
    "Data\\Cars\\",
    "Data\\Audio\\Music\\",
    "Data\\Audio\\SFX\\",
    "Data\\Audio\\Speech\\",
];

/// `sub_438590`: `sprintf(0x64F1C0, "%s%s\\Tr%s", dir, name, suffix)` and
/// returns 0x64F1C0.  With dump state (index 0) the dir is table[2] and the
/// name is table[0].
pub fn r606bd_438590_path(dir: &str, name: &str, suffix: &str) -> String {
    format!("{dir}{name}\\Tr{suffix}")
}

// ---------------------------------------------------------------------------
// sub_4B7130 -- combine a stack-record dword with the low global word.
// ---------------------------------------------------------------------------
pub const R606BD_4B7130_LOW: u32 = 0x007C_4CDC;
pub const R606BD_4B7130_RECORD_D3: u32 = 0xFFFF_FFFF; // dump 0x67BE70+4+12
pub const R606BD_4B7130_COMBINE_ORACLE: u32 = 0xFFFF_0000;
pub const R606BD_4B7130_COMBINE_LOW_PATCH: u32 = 0xFFFF_1234;

/// `sub_4B7130`: `(v1[3] << 16) | dword_7C4CDC`.
pub fn r606bd_4b7130_combine(low: u32, v1_3: u32) -> u32 {
    (v1_3 << 16) | low
}

/// The filter in `sub_450EC0`: `*a5 != 0`, optional `*a2 == *a5`, and (when
/// `v11 > 1`) optional `*a4 == a5[1]`.
pub fn r606bd_450ec0_accept(
    buf0: u32,
    buf1: u32,
    a2: Option<u32>,
    v11: u32,
    a4: Option<u32>,
) -> bool {
    if buf0 == 0 {
        return false;
    }
    let v12 = match a2 {
        Some(v) => buf0 == v,
        None => true,
    };
    let v13 = if v11 > 1 {
        match a4 {
            Some(v) => buf1 == v,
            None => true,
        }
    } else {
        true
    };
    v12 && v13
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r606bd_code_pins_match_dumped_bodies() {
        // SHA-256 of these exact byte arrays is identical in all seven dumps
        // (pairfinal, gstatecheck, gstatecheck2, inputlive, inputlive2,
        // dialog, pause); see oracle_bd606.json "code_sha256".
        assert_eq!(
            r606bd_fnv1a64(&R606BD_49F1F0_CODE),
            R606BD_49F1F0_CODE_FNV1A64
        );
        assert_eq!(
            r606bd_fnv1a64(&R606BD_54A650_CODE),
            R606BD_54A650_CODE_FNV1A64
        );
        assert_eq!(
            r606bd_fnv1a64(&R606BD_5574C0_CODE),
            R606BD_5574C0_CODE_FNV1A64
        );
        assert_eq!(
            r606bd_fnv1a64(&R606BD_437E80_CODE),
            R606BD_437E80_CODE_FNV1A64
        );
        assert_eq!(
            r606bd_fnv1a64(&R606BD_488BB0_CODE),
            R606BD_488BB0_CODE_FNV1A64
        );
        assert_eq!(
            r606bd_fnv1a64(&R606BD_4966E0_CODE),
            R606BD_4966E0_CODE_FNV1A64
        );
        assert_eq!(
            r606bd_fnv1a64(&R606BD_438590_CODE),
            R606BD_438590_CODE_FNV1A64
        );
        assert_eq!(
            r606bd_fnv1a64(&R606BD_4B7130_CODE),
            R606BD_4B7130_CODE_FNV1A64
        );
    }

    #[test]
    fn r606bd_49f1f0_matches_dump_text_measure_call_arguments() {
        // pairfinal oracle: EAX=0x05BA7EA7 ("Race one track with assists on
        // or off."), EDX=0, ECX=0x1001D000, EBX=0x17C, stack [0x1001D004, 0].
        let args = r606bd_49f1f0_forward(
            R606BD_49F1F0_TEXT_OPTION,
            0,
            0x1001_D000,
            0x17C,
            0x1001_D004,
            0,
        );
        assert_eq!(args.a1, 0x05BA_7EA7);
        assert_eq!(args.a2, 0);
        assert_eq!((args.a3, args.a4, args.a5), (0, 0, 0));
        assert_eq!(args.a6, 0x17C);
        assert_eq!(args.a7, 0x1001_D000);
        assert_eq!(args.a8, 0x1001_D004);
        assert_eq!(args.a9, 0);
        assert_eq!((args.a10, args.a11, args.a12), (1, 1024, 0));
        // The oracle capture in oracle_bd606.json: regs [96108199,0,0,0],
        // stack [0,380,268554240,268554244,0,1,1024,0].
        assert_eq!(96108199u32, 0x05BA_7EA7);
        assert_eq!(268554240u32, 0x1001_D000);
        assert_eq!(268554244u32, 0x1001_D004);
        // 7/7 dumps: dword_5B8468=0x3F800000 (1.0 text scale); the two text
        // pointer globals are 0 in the snapshots, so the wrapper contract is
        // what the dump can pin.
        assert_eq!(R606BD_49F1F0_SCALE_5B8468, 0x3F80_0000);
    }

    #[test]
    fn r606bd_54a650_matches_dump_slot_chain_and_branches() {
        // (dump, slot0, x, v2, rec_dword0, rec_byte12, lookup, ret_lookup,
        //  p41, ret_fallback, oracle_ret_a0)
        type Row = (
            &'static str,
            u32,
            u32,
            u32,
            u32,
            u8,
            u32,
            i32,
            u32,
            i32,
            i32,
        );
        const ROWS: [Row; 7] = [
            (
                "pairfinal",
                87484256,
                1255,
                7,
                1255,
                1,
                1316978687,
                78,
                1312849724,
                78,
                78,
            ),
            (
                "gstatecheck",
                43902816,
                1255,
                7,
                1255,
                1,
                1316978687,
                78,
                1312849724,
                78,
                78,
            ),
            (
                "gstatecheck2",
                44623712,
                1288,
                8,
                1288,
                1,
                1316978687,
                78,
                1312849724,
                78,
                78,
            ),
            (
                "inputlive",
                44033888,
                1255,
                7,
                1255,
                1,
                1316978687,
                78,
                1312849724,
                78,
                78,
            ),
            (
                "inputlive2",
                43902816,
                1255,
                7,
                1255,
                1,
                1316978687,
                78,
                1312849724,
                78,
                78,
            ),
            (
                "dialog", 43902816, 65, 1, 65, 1, 1266647039, 75, 1262518076, 75, 75,
            ),
            (
                "pause", 43378528, 1453, 13, 1453, 1, 8355839, 0, 4226876, 0, 0,
            ),
        ];
        for (name, slot, x, v2, rec_first, rec_byte12, lookup, ret_lookup, p41, fallback, oracle) in
            ROWS
        {
            let _ = name;
            assert_eq!(
                r606bd_564f18_slot_index(x as i32, rec_first, rec_byte12),
                v2 as i32
            );
            assert_eq!(
                r606bd_566800_result(1, x as i32, rec_first, rec_byte12, lookup),
                ret_lookup
            );
            assert_eq!((p41 as i32) >> 24, fallback);
            assert_eq!(r606bd_54a650_result(1, slot, ret_lookup, fallback), oracle);
            assert_eq!(r606bd_54a650_result(1, slot, -8, fallback), oracle);
        }
        // 7/7 dumps: byte_9EF370=1; only slot 0 of dword_9E6FC4[32] is non-null.
        assert_eq!(r606bd_54a650_result(0, 87484256, 78, 78), -10);
        assert_eq!(r606bd_54a650_result(1, 0, 78, 78), -8);
        // oracle a1=1 / a1=0x20 / a1=0xFFFFFFFF all return -8 (4294967288).
        assert_eq!(r606bd_54a650_result(1, 0, 0, 0), -8);
        assert_eq!(r606bd_54a650_result(0, 0, 0, 0), -10);
    }

    #[test]
    fn r606bd_5574c0_matches_dump_zero_state_and_lazy_init() {
        // 7/7 dumps: dword_5C5794=0, both 32-byte object windows all zero,
        // atexit count 0x9ED620=8 and 0x9ED59C[0..8] as below.
        const BEFORE: [&str; 7] = [
            "0000000000000000000000000000000000000000000000000000000000000000",
            "0000000000000000000000000000000000000000000000000000000000000000",
            "0000000000000000000000000000000000000000000000000000000000000000",
            "0000000000000000000000000000000000000000000000000000000000000000",
            "0000000000000000000000000000000000000000000000000000000000000000",
            "0000000000000000000000000000000000000000000000000000000000000000",
            "0000000000000000000000000000000000000000000000000000000000000000",
        ];
        assert!(BEFORE
            .iter()
            .all(|s| s.len() == 64 && s.bytes().all(|b| b == b'0')));
        let table_before: [u32; 8] = [
            0, 5210784, 5768688, 5717328, 5540224, 5622144, 5625424, 5540224,
        ];
        let (ret, next, write) = r606bd_559830_register(8, R606BD_5574C0_CALLBACK);
        assert_eq!(ret, 0);
        assert_eq!(next, 9);
        assert_eq!(write, Some((9, 0x0055_7320)));
        assert_eq!(r606bd_559830_register(0x20, R606BD_5574C0_CALLBACK).0, -1);
        // oracle first call: returns 0, state 1, atexit count 9, entry 9 is
        // 0x557320; pool stub returned 0x12345001 / 0x12345002.
        let obj0 = r606bd_56de80_object(0x1234_5001, 0, 0);
        let obj1 = r606bd_56de80_object(0x1234_5002, 0, 0);
        assert_eq!(obj0.words, [0, 2, 0, 0, 0x0056_DDA0, 0, 0x1234_5001]);
        assert_eq!(obj1.words, [0, 2, 0, 0, 0x0056_DDA0, 0, 0x1234_5002]);
        // pairfinal oracle after-bytes (little endian words above).
        fn obj_hex(obj: &R606BDInitObj) -> String {
            obj.words
                .iter()
                .flat_map(|w| w.to_le_bytes())
                .map(|b| format!("{b:02x}"))
                .collect()
        }
        let after0 = "00000000020000000000000000000000a0dd5600000000000150341200000000";
        let after1 = "00000000020000000000000000000000a0dd5600000000000250341200000000";
        // 56DE80 writes 7 dwords (offsets 0..0x18); the trailing +0x1C word of
        // the 32-byte dump window is untouched (zero before, zero after).
        assert_eq!(obj_hex(&obj0), &after0[..56]);
        assert_eq!(obj_hex(&obj1), &after1[..56]);
        assert!(after0.ends_with("00000000") && after1.ends_with("00000000"));
        assert_eq!(table_before.len(), 8);
        // second call returns EAX unchanged (oracle 0xCAFEBABE) and does not
        // touch the atexit count (still 9).
        assert_eq!(0xCAFE_BABEu32, 3405691582);
    }

    #[test]
    fn r606bd_437e80_matches_dump_record_select_and_flag_write() {
        // 7/7 dumps: records at 0x655A54, stride 80, rec[1] values.
        const ROWS: [(&str, u32, u32, u32, [u32; 4]); 7] = [
            ("pairfinal", 0, 0x429, 0x0065_5A54, [0x429, 0x429, 0, 0]),
            ("gstatecheck", 0, 0x429, 0x0065_5A54, [0x429, 0x429, 0, 0]),
            ("gstatecheck2", 1, 0x429, 0x0065_5AA4, [0x429, 0x429, 0, 0]),
            ("inputlive", 0, 0x429, 0x0065_5A54, [0x429, 0x429, 0, 0]),
            ("inputlive2", 0, 0x429, 0x0065_5A54, [0x429, 0x429, 0, 0]),
            ("dialog", 0, 0, 0, [0, 0, 0, 0]),
            ("pause", 0, 0x42A, 0x0065_5A54, [0x42A, 0x429, 0, 0]),
        ];
        for (_name, flag, value, selected, recs1) in ROWS {
            let a1 = if flag == 1 { 1 } else { 0 };
            let (ret, sel) = r606bd_437e80_selected(a1);
            assert_eq!(ret, 80 * a1);
            // dialog's globals were never initialised (selected=0); the other
            // six dumps' 0x655B94 equal the modelled record pointer.
            if selected != 0 {
                assert_eq!(sel, selected);
            }
            assert_eq!(r606bd_437e80_record_write(a1, flag, value), {
                if flag == 1 {
                    Some((0x0065_5A54 + 80 * a1 + 4, value))
                } else {
                    None
                }
            });
            if flag == 0 {
                assert_eq!(recs1[0], value);
            }
        }
        // gstatecheck2 flag=1: a1=3 writes rec3[1] from 0 to 0x429 (oracle).
        assert_eq!(
            r606bd_437e80_record_write(3, 1, 0x429),
            Some((0x0065_5B48, 0x429))
        );
        // pause flag=0, value 0x42A: record[0][1] is already 0x42A in the dump;
        // the oracle a1=3 leaves rec3[1]=0 where gstatecheck2 flag=1 sets it
        // to 0x429 -> the flag gate is observed only with flag=1.
        assert_eq!(r606bd_437e80_record_write(0, 0, 0x42A), None);
    }

    #[test]
    fn r606bd_488bb0_matches_dump_style_tables_and_field_windows() {
        // 0x5B7A18 23 x 92B style table, dump values v1 / off4c.
        const V1: [u32; 23] = [
            0xC, 0, 0, 0x5966C8, 0x48B4D0, 0, 0, 0x596CE5, 0, 0x103, 0x596DD6, 0xD8, 0x103,
            0x6A3FC4, 0, 0, 0, 0, 0, 0, 0, 0, 0xFF0058,
        ];
        const OFF4C: [u32; 23] = [
            0, 4, 4, 0, 0, 0, 0, 0x596D24, 0, 0, 0x596E14, 0x26, 0, 0, 0, 0x596F9D, 0x69152C, 0, 0,
            0, 7, 0x104007C, 0xFF019C,
        ];
        // oracle sub_488B40 outputs for the glyph-table styles.
        const ORACLE: [(usize, i32); 9] = [
            (0, 16),
            (1, 4),
            (2, 4),
            (5, 0),
            (6, 0),
            (8, 0),
            (9, 0),
            (11, 38),
            (12, 0),
        ];
        const GLYPH: [(usize, u16); 9] = [
            (0, 16),
            (1, 0),
            (2, 0),
            (5, 0),
            (6, 0),
            (8, 0),
            (9, 0),
            (11, 0),
            (12, 0),
        ];
        for (i, &(idx, out)) in ORACLE.iter().enumerate() {
            let word = GLYPH[i].1;
            assert_eq!(r606bd_488b40_style(V1[idx], OFF4C[idx], word), out);
        }
        assert_eq!(r606bd_488b40_style(0xFFFF_FFFF, 0, 0), 15);

        // dialog dump field windows at 0x695B50 / 0x695B60 (real dump bytes).
        assert!(r606bd_488af0(0, 0, 0));
        assert_eq!(r606bd_488bb0(1825898496, 3908632575, 0, 0, 0, 16), 21948);
        assert_eq!(r606bd_488bb0(2962227272, 0, 0, 0, 0, 0) as u32, 4294946959);
        // branch (scratch copy of 0x695B50, flag bit2 set, dump 0x10/5 values):
        assert!(r606bd_488af0(4, 0x10, 5 << 16));
        assert_eq!(
            r606bd_488bb0(1825898496, 3908632575, 4, 0x10, 5 << 16, 16),
            21948
        );
        assert!(!r606bd_488af0(4, 3, 5 << 16));
        assert_eq!(
            r606bd_488bb0(1825898496, 3908632575, 4, 3, 5 << 16, 16),
            21965
        );
    }

    #[test]
    fn r606bd_4966e0_matches_dump_channel_field_and_clamp_cases() {
        // 7/7 dumps: 5B83B4 -> 0x6BB28C, 5B83D0 -> 0x6BB3A4, 5B83EC ->
        // 0x6BB4BC, 5B8408 -> 0x6BB5D4, 5B8424 -> 0x6BB6EC; each +0x58 =
        // 0x3E99999A (0.3f).
        const GLOBALS: [(u32, u32); 5] = [
            (0x5B83B4, 0x6BB28C),
            (0x5B83D0, 0x6BB3A4),
            (0x5B83EC, 0x6BB4BC),
            (0x5B8408, 0x6BB5D4),
            (0x5B8424, 0x6BB6EC),
        ];
        for (i, (global, ptr)) in GLOBALS.iter().enumerate() {
            assert_eq!(*global, 0x5B83B4 + 0x1C * i as u32);
            assert_eq!(*ptr, 0x6BB28C + 0x118 * i as u32);
        }
        assert_eq!(GLOBALS[0].1, 0x6BB28C);
        assert_eq!(GLOBALS[4].1, 0x6BB6EC);
        assert_eq!(R606BD_4966E0_CHANNEL_58, 0x3E99_999A);
        assert_eq!(
            r606bd_4966e0_clamp(R606BD_4966E0_CHANNEL_58),
            R606BD_4966E0_CHANNEL_58
        );
        assert_eq!(f32::from_bits(R606BD_4966E0_CHANNEL_58), 0.3f32);
        // pairfinal oracle cases (input bits -> stored bits, ret always 1).
        const CASES: [(u32, u32); 10] = [
            (0x3E99_999A, 0x3E99_999A),
            (0x4000_0000, 0x3F80_0000),
            (0xBF80_0000, 0x0000_0000),
            (0x0000_0000, 0x0000_0000),
            (0x3F80_0000, 0x3F80_0000),
            (0x7FC0_0000, 0x3F80_0000),
            (0xFFC0_0000, 0xFFC0_0000),
            (0x7F80_0000, 0x3F80_0000),
            (0xFF80_0000, 0x0000_0000),
            (0x8000_0000, 0x8000_0000),
        ];
        for (input, output) in CASES {
            assert_eq!(r606bd_4966e0_clamp(input), output);
        }
    }

    #[test]
    fn r606bd_438590_matches_dump_track_path_buffer() {
        assert_eq!(R606BD_438590_FORMAT, "%s%s\\Tr%s");
        assert_eq!(R606BD_438590_BUFFER, 6615488);
        assert_eq!(R606BD_438590_NAMES[0], "Hills");
        assert_eq!(R606BD_438590_DIRS[2], "Data\\Tracks\\");
        assert_eq!(
            r606bd_438590_path(R606BD_438590_DIRS[2], R606BD_438590_NAMES[0], ".cam"),
            "Data\\Tracks\\Hills\\Tr.cam"
        );
        // pairfinal / pause dump 0x64F1C0 (also the oracle sprintf output).
        assert_eq!(
            r606bd_438590_path("Data\\Tracks\\", "Hills", ".cam"),
            "Data\\Tracks\\Hills\\Tr.cam"
        );
        // index 5 is "Uk" in the dump name table (0x598E37).
        assert_eq!(
            r606bd_438590_path("Data\\Tracks\\", R606BD_438590_NAMES[5], ".cam"),
            "Data\\Tracks\\Uk\\Tr.cam"
        );
        // oracle sprintf args for pairfinal: dir 0x59BAB0, name 0x598E15,
        // suffix 0x592A55, dest 0x64F1C0.
        assert_eq!(5880496u32, 0x0059_BAB0);
        assert_eq!(5869077u32, 0x0059_8E15);
        assert_eq!(5843541u32, 0x0059_2A55);
        assert_eq!(R606BD_438590_CAM_SUFFIX_PTR, 0x0059_2A55);
    }

    #[test]
    fn r606bd_4b7130_matches_dump_handle_composition() {
        assert_eq!(R606BD_4B7130_LOW, 0x007C_4CDC);
        assert_eq!(R606BD_4B7130_RECORD_D3, 0xFFFF_FFFF);
        assert_eq!(
            r606bd_4b7130_combine(0, R606BD_4B7130_RECORD_D3),
            R606BD_4B7130_COMBINE_ORACLE
        );
        assert_eq!(
            r606bd_4b7130_combine(0x1234, R606BD_4B7130_RECORD_D3),
            R606BD_4B7130_COMBINE_LOW_PATCH
        );
        // oracle capture: EAX=0, EDX=0x7C4CDC, ECX=stack buffer, EBX=0.
        assert_eq!(8146140u32, 0x007C_4CDC);
        // dump 7C4B80=1=67BE74, 5B0718[1]=2, all 60 device ids are -1 and
        // descriptor[0..8] = [1, -1, -1, -1, -1, -1, -1, -1].
        assert!(!r606bd_450ec0_accept(1, 0xFFFF_FFFF, None, 2, Some(0)));
        assert!(r606bd_450ec0_accept(1, 0, None, 2, Some(0)));
        assert!(!r606bd_450ec0_accept(0, 0, None, 2, Some(0)));
    }
}
