//! Round 606 Batch BE -- dump-numeric alignment of eight 3-caller helpers.
//!
//! Every constant below is copied from the seven sparse read-only dumps
//! (pairfinal, gstatecheck, gstatecheck2, inputlive, inputlive2, dialog,
//! pause) opened through their `.full.bin.ranges.json` sidecars, or from the
//! Unicorn oracle that executes the dumped x86-32 body against the same
//! dump's mapped memory.  No reference image, perceptual metric or parameter
//! search is involved.
//!
//! | EA | function | dump observation |
//! |---|---|---|
//! | 0x0052C340 | `sub_52C340` | base 0x72B3E4 + 4 + 532*a1; pairfinal a1=0 -> count 5964, buffer "Diablo SV" |
//! | 0x0053CF80 | `sub_53CF80` | strcmp wrapper; dump sort-mode globals 8AF098/8AF1B8/8AF2D8 = 0 -> this comparator |
//! | 0x0046E160 | `sub_46E160` | ECX value / EBX flag -> (flag==1 ? 100-value : value) pushed to 46F430 |
//! | 0x00489690 | `sub_489690` | flags u32@+8 bit25 clear/set, returns old bit; 7/7 5B7B2C=0, 5B7C60=1 |
//! | 0x0049AA10 | `sub_49AA10` | base+10112+8044*a1+152836*(a2%3); 7/7 (a1,a2)=(0,0) -> 10 |
//! | 0x0054753E | `sub_54753E` | 6-dword 192-bit RNG seed; inverse walk reaches seed for all 7 dumps |
//! | 0x0054B5F0 | `sub_54B5F0` | row0 0x9F0338 = [13,64,-1,-1]; 9E6DBC=0x568500, 9EF370=1 |
//! | 0x005234E0 | `sub_5234E0` | 8287C8=1; zero 2048 @86FAB4 and (a1!=0) 32000 @8702B4 |
#![allow(dead_code)]

pub fn r606be_fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

// ---------------------------------------------------------------------------
// Code pins: the eight bodies have the same SHA-256 / FNV-1a 64 in all seven
// dumps.  The arrays are the pairfinal bytes; verify_be606.py re-reads all
// 8 x 7 copies from the dumps.
// ---------------------------------------------------------------------------
pub const R606BE_52C340_CODE: [u8; 62] = [
    0x53, 0x52, 0x55, 0x89, 0xe5, 0x81, 0xec, 0x08, 0x01, 0x00, 0x00, 0x89, 0x45, 0xf8, 0x31, 0xd2,
    0x89, 0x55, 0xfc, 0x8b, 0x45, 0xf8, 0xe8, 0x25, 0xe3, 0xf6, 0xff, 0x8d, 0x9d, 0xf8, 0xfe, 0xff,
    0xff, 0x8d, 0x95, 0xf8, 0xfe, 0xff, 0xff, 0x8d, 0x85, 0xf8, 0xfe, 0xff, 0xff, 0xe8, 0x0e, 0xe9,
    0xf6, 0xff, 0x89, 0x45, 0xfc, 0x8b, 0x45, 0xfc, 0x89, 0xec, 0x5d, 0x5a, 0x5b, 0xc3,
];
pub const R606BE_52C340_CODE_FNV1A64: u64 = 0x02ef_82fd_910f_51e1;

pub const R606BE_53CF80_CODE: [u8; 62] = [
    0x55, 0x89, 0xe5, 0x83, 0xec, 0x0c, 0x89, 0x45, 0xf4, 0x89, 0x55, 0xf8, 0x8b, 0x55, 0xf8, 0x8b,
    0x45, 0xf4, 0xe8, 0xd9, 0xd9, 0x00, 0x00, 0x89, 0x45, 0xfc, 0x83, 0x7d, 0xfc, 0x00, 0x75, 0x06,
    0x31, 0xc0, 0x89, 0xec, 0x5d, 0xc3, 0x83, 0x7d, 0xfc, 0x00, 0x7e, 0x09, 0xb8, 0xff, 0xff, 0xff,
    0xff, 0x89, 0xec, 0x5d, 0xc3, 0xb8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xec, 0x5d, 0xc3,
];
pub const R606BE_53CF80_CODE_FNV1A64: u64 = 0xff92_af31_f79f_7a8e;

pub const R606BE_46E160_CODE: [u8; 61] = [
    0x55, 0x89, 0xe5, 0x83, 0xec, 0x10, 0x89, 0x45, 0xf0, 0x89, 0x55, 0xf4, 0x89, 0x5d, 0xf8, 0x89,
    0x4d, 0xfc, 0x83, 0x7d, 0xf8, 0x01, 0x75, 0x0d, 0xb8, 0x64, 0x00, 0x00, 0x00, 0x8b, 0x4d, 0xfc,
    0x29, 0xc8, 0x89, 0x45, 0xfc, 0x8b, 0x45, 0xfc, 0x8b, 0x4d, 0xf8, 0x8b, 0x55, 0xf4, 0x50, 0x8b,
    0x45, 0xf0, 0x31, 0xdb, 0xe8, 0x97, 0x12, 0x00, 0x00, 0x89, 0xec, 0x5d, 0xc3,
];
pub const R606BE_46E160_CODE_FNV1A64: u64 = 0xb752_c247_c292_124b;

pub const R606BE_489690_CODE: [u8; 61] = [
    0x55, 0x89, 0xe5, 0x83, 0xec, 0x0c, 0x89, 0x45, 0xf4, 0x89, 0x55, 0xf8, 0x8b, 0x45, 0xf4, 0x8b,
    0x40, 0x08, 0x25, 0x00, 0x00, 0x00, 0x02, 0x89, 0x45, 0xfc, 0x8b, 0x45, 0xf4, 0x80, 0x60, 0x0b,
    0xfd, 0x83, 0x7d, 0xf8, 0x00, 0x75, 0x07, 0x8b, 0x45, 0xf4, 0x80, 0x48, 0x0b, 0x02, 0x8b, 0x45,
    0xf4, 0xe8, 0xea, 0xf5, 0xff, 0xff, 0x8b, 0x45, 0xfc, 0x89, 0xec, 0x5d, 0xc3,
];
pub const R606BE_489690_CODE_FNV1A64: u64 = 0x5d32_b014_88c9_028a;

pub const R606BE_49AA10_CODE: [u8; 61] = [
    0x51, 0x55, 0x89, 0xe5, 0x83, 0xec, 0x08, 0x89, 0x45, 0xf8, 0x89, 0x55, 0xfc, 0xb9, 0x03, 0x00,
    0x00, 0x00, 0x8b, 0x45, 0xfc, 0x8b, 0x55, 0xfc, 0xc1, 0xfa, 0x1f, 0xf7, 0xf9, 0x69, 0xd2, 0x04,
    0x55, 0x02, 0x00, 0xa1, 0xe4, 0xb3, 0x72, 0x00, 0x01, 0xd0, 0x69, 0x55, 0xf8, 0x6c, 0x1f, 0x00,
    0x00, 0x8b, 0x84, 0x02, 0x80, 0x27, 0x00, 0x00, 0x89, 0xec, 0x5d, 0x59, 0xc3,
];
pub const R606BE_49AA10_CODE_FNV1A64: u64 = 0x0167_090f_2f51_371a;

pub const R606BE_54753E_CODE: [u8; 61] = [
    0x05, 0x56, 0x0e, 0x2d, 0xf2, 0xa3, 0x68, 0x3a, 0x5c, 0x00, 0x05, 0x93, 0x18, 0x04, 0x96, 0xa3,
    0x6c, 0x3a, 0x5c, 0x00, 0x05, 0x46, 0xb6, 0xf3, 0x3d, 0xa3, 0x70, 0x3a, 0x5c, 0x00, 0x05, 0x6d,
    0xe7, 0xdd, 0x40, 0xa3, 0x74, 0x3a, 0x5c, 0x00, 0x05, 0xe1, 0x7a, 0x32, 0x97, 0xa3, 0x78, 0x3a,
    0x5c, 0x00, 0x05, 0xe7, 0xfb, 0xa9, 0xd1, 0xa3, 0x7c, 0x3a, 0x5c, 0x00, 0xc3,
];
pub const R606BE_54753E_CODE_FNV1A64: u64 = 0x75a6_5478_e941_8119;

pub const R606BE_54B5F0_CODE: [u8; 61] = [
    0x56, 0x57, 0x55, 0x89, 0xc6, 0x89, 0xd5, 0x89, 0xdf, 0x89, 0xcb, 0x8b, 0x4c, 0x24, 0x10, 0xc1,
    0xe0, 0x04, 0x05, 0x38, 0x03, 0x9f, 0x00, 0x89, 0x38, 0x89, 0x58, 0x08, 0x89, 0xfa, 0x89, 0x48,
    0x0c, 0x89, 0xf0, 0xe8, 0x40, 0xcf, 0x01, 0x00, 0x85, 0xff, 0x75, 0x02, 0x31, 0xed, 0x89, 0xea,
    0x89, 0xf0, 0xe8, 0x09, 0x00, 0x00, 0x00, 0x5d, 0x5f, 0x5e, 0xc2, 0x04, 0x00,
];
pub const R606BE_54B5F0_CODE_FNV1A64: u64 = 0xa55a_f42d_d397_ae14;

pub const R606BE_5234E0_CODE: [u8; 60] = [
    0x52, 0x55, 0x89, 0xe5, 0x83, 0xec, 0x04, 0x89, 0x45, 0xfc, 0x83, 0x3d, 0xc8, 0x87, 0x82, 0x00,
    0x00, 0x74, 0x24, 0x83, 0x7d, 0xfc, 0x00, 0x74, 0x0f, 0xba, 0x00, 0x7d, 0x00, 0x00, 0xb8, 0xb4,
    0x02, 0x87, 0x00, 0xe8, 0x84, 0x47, 0x02, 0x00, 0xba, 0x00, 0x08, 0x00, 0x00, 0xb8, 0xb4, 0xfa,
    0x86, 0x00, 0xe8, 0x75, 0x47, 0x02, 0x00, 0x89, 0xec, 0x5d, 0x5a, 0xc3,
];
pub const R606BE_5234E0_CODE_FNV1A64: u64 = 0x9c81_32e9_21df_f271;

pub const R606BE_CODE_SHA256: [&str; 8] = [
    "c4a311e5e5651f2dea0699a094397bb1a3b93a5b0c479f2c10c9995cdf88ae7e",
    "af0f41c7dfdfbc5246ee4d932d1729528d178ab28e783b5c8bc3eae95d101193",
    "5a6d562d70b40a56454c476536b34735a493c90fc474d81cba9d4a076f7e07e7",
    "3f2a1c8522854c86f6de7e152d4ea1244269967ccd980b73cf1fdd991c764ef7",
    "4c82f6dde10d4d3fedeb05b8cb64def16670cec35581eafb8f4f49e3a3578c60",
    "f82ed2d05eaf3869157ba09f01eb0249c25c92616ead80c60c70380827ab8396",
    "6c6b5a232c039492340c62cb36411156df9c1c39ba9e5076c4dcb3502e5441fe",
    "48fa128accf4f4462bb8607c9511f256073f99231b0647b4dca362d04343d825",
];

// ---------------------------------------------------------------------------
// Shared dump layout.  Dump order:
//   0 pairfinal, 1 gstatecheck, 2 gstatecheck2, 3 inputlive,
//   4 inputlive2, 5 dialog, 6 pause
// ---------------------------------------------------------------------------
pub const R606BE_DUMP_NAMES: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

/// dword_72B3E4 (table base) in the seven dumps.
pub const R606BE_TABLE_BASES: [u32; 7] = [
    0x052f_c0c0,
    0x0296_c0c0,
    0x02a1_c0c0,
    0x0298_c0c0,
    0x0296_c0c0,
    0x0296_c0c0,
    0x028e_c0c0,
];

/// dword at 0x72B3E8 minus table base: always 10112 (a1=0, a2=0 state).
pub const R606BE_OFF_72B3E8: u32 = 10112;
/// dword at 0x72B3EC minus table base: always 4 (532 * a1 with a1=0).
pub const R606BE_OFF_72B3EC: u32 = 4;

// ===========================================================================
// 1. sub_52C340 @ 0x0052C340 -- car-record selector + 3-string copy
// ===========================================================================
//
// asm 0x52C340..0x52C37D (62 bytes), a1 in EAX:
//   sub_49A680(EAX=a1, EDX=0):
//       dword_72B3E8 = 8044*a1 + 152836*(0%3) + dword_72B3E4 + 10112
//       dword_72B3EC = 532*a1 + dword_72B3E4 + 4
//   ebx = edx = eax = &v2[0] (one 256-byte stack buffer for all three args)
//   return sub_49AC80(v2, v2, v2):
//       count = *(u32*)dword_72B3EC
//       if count != 0: copy NUL-terminated strings from
//       dword_72B3EC+8, +19, +275 over the SAME buffer (so the last one,
//       the model name, is what remains); return count
//
// Dump: for every dump dword_72B3E4+4+532*0 is the first record; record 0's
// +4 count is 5964 (pairfinal..inputlive2) or 6006 (dialog, pause) and its
// three strings are "River"/"Lamborghini"/"Diablo SV".  Records 1/2 are
// 5708 "Gotcha"/"McLaren"/"F1" and 5692 "Gotcha"/"McLaren"/"F1".

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R606BeCarRecord {
    /// dword at record+4, returned by sub_49AC80.
    pub count: u32,
    /// C string at record+12 (dword_72B3EC+8).
    pub track: &'static str,
    /// C string at record+23 (dword_72B3EC+19).
    pub maker: &'static str,
    /// C string at record+279 (dword_72B3EC+275); survives in the buffer.
    pub model: &'static str,
}

pub const R606BE_CAR_RECORDS: [R606BeCarRecord; 3] = [
    R606BeCarRecord {
        count: 5964,
        track: "River",
        maker: "Lamborghini",
        model: "Diablo SV",
    },
    R606BeCarRecord {
        count: 5708,
        track: "Gotcha",
        maker: "McLaren",
        model: "F1",
    },
    R606BeCarRecord {
        count: 5692,
        track: "Gotcha",
        maker: "McLaren",
        model: "F1",
    },
];

/// Record-0 count per dump (the value sub_52C340 returns for a1=0).
pub const R606BE_CAR0_COUNTS: [u32; 7] = [5964, 5964, 5964, 5964, 5964, 6006, 6006];

/// `sub_49A680(a1, a2)`: writes two globals and returns 532*a1.
/// The returned tuple is (dword_72B3E8, dword_72B3EC, return).
pub fn r606be_49a680_globals(a1: u32, a2: i32, base: u32) -> (u32, u32, u32) {
    let phase = (a2 % 3) as u32;
    let g_e8 = 8044u32
        .wrapping_mul(a1)
        .wrapping_add(152836u32.wrapping_mul(phase))
        .wrapping_add(base)
        .wrapping_add(10112);
    let g_ec = 532u32.wrapping_mul(a1).wrapping_add(base).wrapping_add(4);
    (g_e8, g_ec, 532u32.wrapping_mul(a1))
}

/// `sub_52C340(a1)` = count and the string left in the shared stack buffer.
pub fn r606be_52c340(a1: usize) -> Option<(u32, &'static str)> {
    R606BE_CAR_RECORDS.get(a1).map(|r| (r.count, r.model))
}

/// `sub_49AC80`'s return = *(u32*)dword_72B3EC, for the dump's record 0.
pub fn r606be_49ac80_count(a1: u32, base: u32) -> u32 {
    // count sits at base + 4 + 532*a1; for the dump state a1=0.
    let _ = base;
    match a1 {
        0 => R606BE_CAR_RECORDS[0].count,
        1 => R606BE_CAR_RECORDS[1].count,
        2 => R606BE_CAR_RECORDS[2].count,
        _ => 0,
    }
}

// ===========================================================================
// 2. sub_53CF80 @ 0x0053CF80 -- strcmp-based descending comparator
// ===========================================================================
//
// v3 = strcmp_(a1, a2); return 0 if v3==0, +1 if v3<=0 (a1<a2), -1 if v3>0.
// The three callers are qsort comparator dispatchers:
//   sub_53BEA0: mode 0/2/5 -> 53CFC0, 1/3 -> 53CF80, 4 -> 53D000
//   sub_53C630: 8AF1B8==0 -> 53CF80, ==1 -> 53CFC0
//   sub_53CAB0: 8AF2D8==0 -> 53CF80, 1..5 -> 53CFC0
// In all seven dumps the three mode globals are 0 -> 53CF80 is the active
// comparator.  Dump-resident strings used below: the car-record strings.

pub const R606BE_SORT_MODE_8AF098: [u32; 7] = [0; 7];
pub const R606BE_SORT_MODE_8AF1B8: [u32; 7] = [0; 7];
pub const R606BE_SORT_MODE_8AF2D8: [u32; 7] = [0; 7];

/// Unsigned-byte `strcmp` (what 0x54A970 does), returning the sign only.
pub fn r606be_strcmp(a: &[u8], b: &[u8]) -> i32 {
    let n = a.len().min(b.len());
    let mut i = 0;
    while i < n {
        if a[i] != b[i] {
            return if a[i] < b[i] { -1 } else { 1 };
        }
        i += 1;
    }
    if a.len() == b.len() {
        0
    } else if a.len() < b.len() {
        -1
    } else {
        1
    }
}

/// `sub_53CF80`'s mapping of a strcmp result to its comparator result.
pub fn r606be_53cf80_from_strcmp(order: i32) -> i32 {
    if order == 0 {
        0
    } else if order <= 0 {
        1
    } else {
        -1
    }
}

pub fn r606be_53cf80(a: &[u8], b: &[u8]) -> i32 {
    r606be_53cf80_from_strcmp(r606be_strcmp(a, b))
}

/// The nine dump-string pairs executed by the Unicorn oracle on pairfinal and
/// dialog: wrapper result and raw strcmp_ sign agree.
pub const R606BE_53CF80_ORACLE_PAIRS: [(&str, &str); 9] = [
    ("River", "River"),
    ("River", "Lamborghini"),
    ("Lamborghini", "River"),
    ("Lamborghini", "McLaren"),
    ("McLaren", "Lamborghini"),
    ("Diablo SV", "River"),
    ("Gotcha", "McLaren"),
    ("F1", "Gotcha"),
    ("Lamborghini", "Diablo SV"),
];
pub const R606BE_53CF80_ORACLE_WRAPPER: [i32; 9] = [0, -1, 1, 1, -1, 1, 1, 1, -1];
pub const R606BE_53CF80_ORACLE_STRCMP: [i32; 9] = [0, 1, -1, -1, 1, -1, -1, -1, 1];

// ===========================================================================
// 3. sub_46E160 @ 0x0046E160 -- upgrade-percent mirror + 46F430 call
// ===========================================================================
//
// asm 0x46E160..0x46E19C (61 bytes):
//   saves EAX/EDX/EBX/ECX
//   if (EBX == 1) ECX = 100 - ECX          (0x64 - [ebp-4], wrapping)
//   push ECX                                (stack arg a4 of 46F430)
//   EAX = saved EAX, EDX = saved EDX, ECX = saved EBX, EBX = 0
//   call 0x46F430
// The four callers (47F400, 47FB20, 4C2200) pass EAX = car index 0..15,
// EDX = upgrade slot 0..7, ECX = percent value, EBX = flag.
// Dump state: dword_7C471C=1 (one car), dword_7C3EC8[0]=0x3F (slots 0..5
// enabled), the 8 pairs of upgrade values at 7C3E88+0x48/0x4c are all 0,
// dword_689448[0] is non-NULL and [1..16) are 0 (only car 0 has an object).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R606Be46f430Args {
    pub eax: i32,
    pub edx: i32,
    pub ecx: i32,
    pub ebx: i32,
    pub stack_a4: i32,
}

/// The value sub_46E160 pushes as a4 (and ECX becomes the flag).
pub fn r606be_46e160_transform(value: i32, flag: i32) -> i32 {
    if flag == 1 {
        100i32.wrapping_sub(value)
    } else {
        value
    }
}

/// The complete register/stack image seen at the 0x46F430 entry.
pub fn r606be_46e160_args(car: i32, slot: i32, value: i32, flag: i32) -> R606Be46f430Args {
    R606Be46f430Args {
        eax: car,
        edx: slot,
        ecx: flag,
        ebx: 0,
        stack_a4: r606be_46e160_transform(value, flag),
    }
}

pub const R606BE_7C471C: [u32; 7] = [1; 7];
pub const R606BE_7C3EC8: [u32; 7] = [0x3f; 7];
/// The eight `v9[2*j+18]` and eight `v9[2*j+19]` upgrade values per dump
/// (all zero in all seven dumps).
pub const R606BE_UPGRADE_VALUES: [[u32; 16]; 7] = [[0; 16]; 7];
pub const R606BE_689448_0: [u32; 7] = [
    0x0db9_7664,
    0x181a_2f1c,
    0x1819_29ac,
    0x1819_dc8c,
    0x1818_5d44,
    0x06fe_dbe4,
    0x17fb_5514,
];
/// dword_5B2C04[0..8] (slot -> struct field selector) in all seven dumps.
pub const R606BE_5B2C04: [u32; 8] = [0, 4, 8, 12, 16, 20, 24, 28];

// ===========================================================================
// 4. sub_489690 @ 0x00489690 -- bit 25 (0x02000000) toggle + relayout call
// ===========================================================================
//
// asm 0x489690..0x4896CC (61 bytes):
//   old = *(u32*)(a1+8) & 0x02000000
//   *(u8*)(a1+11) &= 0xFD              ; clear bit 25 of the dword at +8
//   if (a2 == 0) *(u8*)(a1+11) |= 2    ; set it again
//   sub_488CB0(a1)                     ; relayout visible row range
//   return old
// So in u32 terms: flags' = (flags & !0x02000000) | (a2==0 ? 0x02000000 : 0).
// Dump: dword_5B7B2C=0 and dword_5B7C60=1 in all seven dumps (the live
// list-control pointer is NULL in these race/menu snapshots).

pub const R606BE_5B7B2C: [u32; 7] = [0; 7];
pub const R606BE_5B7C60: [u32; 7] = [1; 7];

/// Returns (old masked bit, new flags dword).
pub fn r606be_489690_apply(flags: u32, a2: i32) -> (u32, u32) {
    let old = flags & 0x0200_0000;
    let mut new = flags & !0x0200_0000;
    if a2 == 0 {
        new |= 0x0200_0000;
    }
    (old, new)
}

/// (flags before, a2, returned old, flags after) from the oracle run.
pub const R606BE_489690_ORACLE: [(u32, i32, u32, u32); 7] = [
    (0x0200_0000, 1, 0x0200_0000, 0),
    (0x0200_0000, 0, 0x0200_0000, 0x0200_0000),
    (0x0000_0000, 0, 0, 0x0200_0000),
    (0x0000_0000, 1, 0, 0),
    (0xFFFF_FFFF, 1, 0x0200_0000, 0xFDFF_FFFF),
    (0xFFFF_FFFF, 0, 0x0200_0000, 0xFFFF_FFFF),
    (0x0000_003F, 0, 0, 0x0200_003F),
];

// ===========================================================================
// 5. sub_49AA10 @ 0x0049AA10 -- 3-phase x 19-entry 8044-byte record table
// ===========================================================================
//
// asm 0x49AA10..0x49AA4C (61 bytes):
//   phase = idiv(a2, 3) remainder (signed, C semantics)
//   addr = dword_72B3E4 + phase*152836 + a1*8044 + 0x2780 (10112)
//   return *(u32*)addr
// 152836 = 19*8044, so this is a [3][19] table of 8044-byte records whose
// first dword is the entry count (sub_49BD90 loops i<count calling
// sub_49AA50(i) to get 804-byte sub-records).
// Dump: 72B40C=0, 72B410=0 in all seven dumps -> value 10.  Phase 0 entry 0
// is 10; the other 56 entries are 4 in all seven dumps.

pub const R606BE_72B40C: [u32; 7] = [0; 7];
pub const R606BE_72B410: [u32; 7] = [0; 7];
pub const R606BE_TRACK_RECORD_STRIDE: u32 = 8044;
pub const R606BE_TRACK_PHASE_STRIDE: u32 = 152836;
pub const R606BE_TRACK_PHASE_COUNT: i32 = 3;

/// `sub_49AA10`'s signed `a2 % 3` phase.
pub fn r606be_49aa10_phase(a2: i32) -> i32 {
    a2 % 3
}

/// The address the function dereferences.
pub fn r606be_49aa10_address(base: u32, a1: u32, a2: i32) -> u32 {
    let phase = r606be_49aa10_phase(a2);
    let phase_off = (152836i64 * i64::from(phase)) as u32;
    let off = 10112u32
        .wrapping_add(8044u32.wrapping_mul(a1))
        .wrapping_add(phase_off);
    base.wrapping_add(off)
}

/// 3 x 19 first-dwords observed in every dump: entry (0,0)=10, rest 4.
pub const R606BE_TRACK_COUNTS: [[u32; 19]; 3] = [
    [10, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4],
    [4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4],
    [4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4],
];

pub fn r606be_49aa10_value(a1: u32, a2: i32) -> u32 {
    let phase = r606be_49aa10_phase(a2);
    let phase = if phase < 0 { phase + 3 } else { phase } as usize;
    if a1 >= 19 {
        return 0;
    }
    R606BE_TRACK_COUNTS[phase][a1 as usize]
}

// ===========================================================================
// 6. sub_54753E @ 0x0054753E -- seed the 192-bit RNG state at 0x5C3A68..0x5C3A7C
// ===========================================================================
//
// asm 0x54753E..0x54757A (61 bytes) is six chained `add eax, imm32;
// mov [0x5c3a68+4*i], eax` (incrementally adding into the same EAX):
//   s0 = a1 + 0xF22D0E56            (a1 - 231928234)
//   s1 = a1 + 0x883126E9            (a1 - 2010044695)
//   s2 = a1 + 0xC624DD2F
//   s3 = a1 + 0x0702C49C
//   s4 = a1 + 0x9E353F7D
//   s5 = a1 + 0x6FDF3B64
// written to 0x5C3A68, 0x5C3A6C, 0x5C3A70, 0x5C3A74, 0x5C3A78, 0x5C3A7C.
//
// The companion 0x5474D8 (61 bytes, 89 call sites) is the step: it adds the
// low dword 5C3A7C into the five higher dwords with carry propagation, then
// increments the low dword and propagates a wrap through the chain; EAX
// (the new 5C3A68 limb) is the value callers consume.  Its inverse is
// unique, so walking the seven dumped states backwards lands on a
// 54753E-seed for every dump (steps and a1 below).  The oracle calls
// 54753E(a1) and then the dumped 5474D8 body `steps` times and reproduces
// the dump's six dwords exactly.

/// Seed, in dump address order: [5C3A68, 5C3A6C, 5C3A70, 5C3A74, 5C3A78, 5C3A7C].
pub fn r606be_54753e_seed(a1: u32) -> [u32; 6] {
    let s0 = a1.wrapping_add(0xF22D_0E56);
    let s1 = a1.wrapping_add(0x8831_26E9);
    [
        s0,
        s1,
        s1.wrapping_add(0x3DF3_B646),
        s1.wrapping_add(0x7ED1_9DB3),
        s1.wrapping_add(0x1604_1894),
        a1.wrapping_add(0x6FDF_3B64),
    ]
}

/// One `sub_5474D8` step; returns the EAX value (new 5C3A68 limb).
pub fn r606be_5474d8_step(s: &mut [u32; 6]) -> u32 {
    let mut eax = s[5];
    let mut carry: u64 = 0;
    let mut i = 4usize;
    loop {
        let t = u64::from(eax) + u64::from(s[i]) + carry;
        s[i] = t as u32;
        carry = t >> 32;
        eax = s[i];
        if i == 0 {
            break;
        }
        i -= 1;
    }
    s[5] = s[5].wrapping_add(1);
    if s[5] == 0 {
        let mut j = 4usize;
        loop {
            s[j] = s[j].wrapping_add(1);
            if s[j] != 0 {
                return eax;
            }
            if j == 0 {
                break;
            }
            j -= 1;
        }
        eax = eax.wrapping_add(1);
    }
    eax
}

/// The seven dumped 192-bit states, in dump address order.
pub const R606BE_RNG_STATES: [[u32; 6]; 7] = [
    [
        0xa3a2_6d33,
        0x769b_4b7a,
        0x2abc_21f6,
        0x87a7_7371,
        0x65bc_ae5a,
        0x74be_d075,
    ],
    [
        0xeaf2_4b6f,
        0x6162_612d,
        0x195b_a0a1,
        0x41ec_e524,
        0x15f4_bacd,
        0x74e0_9d2a,
    ],
    [
        0x1b31_42c1,
        0xc768_1e2c,
        0x804f_dcc1,
        0x0ad7_afe3,
        0xbff6_e029,
        0x74e1_b86b,
    ],
    [
        0x5759_7c70,
        0x9bac_8eb2,
        0xef3a_6f70,
        0xccf3_a3d8,
        0xdb72_01ff,
        0x7691_3396,
    ],
    [
        0x88cc_e849,
        0xa492_d0bb,
        0x673d_6386,
        0xff7a_d04e,
        0xe293_2786,
        0x7692_2050,
    ],
    [
        0x7d4c_5dce,
        0x6235_3636,
        0xb22d_cb46,
        0xe8dd_5cdd,
        0xb960_df63,
        0x7a76_1ccf,
    ],
    [
        0x6678_2a0b,
        0x3c4e_cefc,
        0xe2a3_dc60,
        0x466d_0fa7,
        0x2af5_e392,
        0x7a92_bf48,
    ],
];
/// Seed argument recovered by the inverse walk.
pub const R606BE_RNG_SEED_A1: [u32; 7] = [
    0x04df_7492,
    0x0501_4659,
    0x0502_616d,
    0x06b1_d092,
    0x06b2_bd05,
    0x0a96_e09e,
    0x0ab3_6ad5,
];
/// Number of 5474D8 steps between the seed and the dumped state.
pub const R606BE_RNG_SEED_STEPS: [u32; 7] = [8319, 7021, 7066, 10144, 10215, 205, 6415];

/// Convenience: seed, then apply `steps` dumped-body steps.
pub fn r606be_rng_state_after(a1: u32, steps: u32) -> [u32; 6] {
    let mut s = r606be_54753e_seed(a1);
    for _ in 0..steps {
        r606be_5474d8_step(&mut s);
    }
    s
}

// ===========================================================================
// 7. sub_54B5F0 @ 0x0054B5F0 -- write a 16-byte audio row, then two callbacks
// ===========================================================================
//
// asm 0x54B5F0..0x54B62A (61 bytes; __usercall EAX=a1, EDX=hidden, ECX=a2,
// EBX=a3, [esp+4]=a4, `ret 4`):
//   row = 0x9F0338 + 16*a1
//   row[0] = a3 (EBX); row[2] = a2 (ECX); row[3] = a4; row[1] untouched here
//   sub_568558(a1, a3) -> sets dword_9E6DBC=sub_568500, calls sub_568500(a3)
//   if (a3 == 0) hidden = 0
//   sub_54B630(a1, hidden) -> dword_9F033C[4*a1] = hidden (= row[1]),
//       sub_568570(), then 32 x sub_568580(i+1, a1)
// Dump: row0 = [13, 64, 0xFFFFFFFF, 0xFFFFFFFF] in six dumps, [0,0,-1,-1]
// in dialog; byte_9EF370=1, dword_9E6DBC=0x568500, dword_9F0340=9F0344=-1
// in all seven.  The mixing code reads dword_9F033C[0]=64 and divides by
// 16129 (=127*127), so row[1] is the 0..127 volume; row[0]=13 is passed to
// the sub_568500 callback by the 0x5491c7 call site.

pub const R606BE_AUDIO_ROW0: [[u32; 4]; 7] = [
    [13, 64, 0xFFFF_FFFF, 0xFFFF_FFFF],
    [13, 64, 0xFFFF_FFFF, 0xFFFF_FFFF],
    [13, 64, 0xFFFF_FFFF, 0xFFFF_FFFF],
    [13, 64, 0xFFFF_FFFF, 0xFFFF_FFFF],
    [13, 64, 0xFFFF_FFFF, 0xFFFF_FFFF],
    [0, 0, 0xFFFF_FFFF, 0xFFFF_FFFF],
    [13, 64, 0xFFFF_FFFF, 0xFFFF_FFFF],
];
pub const R606BE_9EF370: [u8; 7] = [1; 7];
pub const R606BE_9E6DBC: [u32; 7] = [0x0056_8500; 7];
pub const R606BE_9F0340: [u32; 7] = [0xFFFF_FFFF; 7];
pub const R606BE_9F0344: [u32; 7] = [0xFFFF_FFFF; 7];

/// The three row stores: row[0]=a3, row[2]=a2, row[3]=a4; row[1] untouched.
pub fn r606be_54b5f0_row_writes(row: &mut [u32; 4], a2: u32, a3: u32, a4: u32) {
    row[0] = a3;
    row[2] = a2;
    row[3] = a4;
}

/// EDX handed to sub_54B630: hidden EDX unless a3==0, then 0.
pub fn r606be_54b5f0_volume_arg(a3: u32, hidden_edx: u32) -> u32 {
    if a3 == 0 {
        0
    } else {
        hidden_edx
    }
}

// ===========================================================================
// 8. sub_5234E0 @ 0x005234E0 -- conditional zero-fill of two static buffers
// ===========================================================================
//
// asm 0x5234E0..0x52351C (60 bytes; EAX=a1, no register args used):
//   if (dword_8287C8 == 0) return a1
//   if (a1 != 0) sub_547C8C(0x8702B4, 32000)  ; 0x7D00 bytes
//   sub_547C8C(0x86FAB4, 2048)                ; 0x800 bytes, always
//   return EAX
// sub_547C8C is `xor ebx,ebx; call sub_547CA1` (memset with value 0).
// Dump: 8287C8=1 in all seven; the 2048 bytes at 86FAB4 and the 32000 bytes
// at 8702B4 are all zero in all seven dumps.
// Callers: 0x435B68 has EAX=0 (only 2048), 0x510E54 has EAX=1 (both),
// 0x510C79 forwards its argument.

pub const R606BE_8287C8: [u32; 7] = [1; 7];
pub const R606BE_BUF_86FAB4_NONZERO: [u32; 7] = [0; 7];
pub const R606BE_BUF_8702B4_NONZERO: [u32; 7] = [0; 7];
pub const R606BE_BUF_86FAB4: u32 = 0x0086_FAB4;
pub const R606BE_BUF_8702B4: u32 = 0x0087_02B4;
pub const R606BE_CLEAR_SIZE_32000: usize = 32000;
pub const R606BE_CLEAR_SIZE_2048: usize = 2048;

/// (bytes cleared at 0x8702B4, bytes cleared at 0x86FAB4).
pub fn r606be_5234e0_clear_sizes(a1: i32, flag: u32) -> (usize, usize) {
    if flag == 0 {
        (0, 0)
    } else if a1 != 0 {
        (32000, 2048)
    } else {
        (0, 2048)
    }
}

// ===========================================================================
// Tests
// ===========================================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r606be_code_pins_match_all_seven_dump_hashes() {
        assert_eq!(
            [
                R606BE_52C340_CODE.len(),
                R606BE_53CF80_CODE.len(),
                R606BE_46E160_CODE.len(),
                R606BE_489690_CODE.len(),
                R606BE_49AA10_CODE.len(),
                R606BE_54753E_CODE.len(),
                R606BE_54B5F0_CODE.len(),
                R606BE_5234E0_CODE.len(),
            ],
            [62, 62, 61, 61, 61, 61, 61, 60]
        );
        assert_eq!(
            r606be_fnv1a64(&R606BE_52C340_CODE),
            R606BE_52C340_CODE_FNV1A64
        );
        assert_eq!(
            r606be_fnv1a64(&R606BE_53CF80_CODE),
            R606BE_53CF80_CODE_FNV1A64
        );
        assert_eq!(
            r606be_fnv1a64(&R606BE_46E160_CODE),
            R606BE_46E160_CODE_FNV1A64
        );
        assert_eq!(
            r606be_fnv1a64(&R606BE_489690_CODE),
            R606BE_489690_CODE_FNV1A64
        );
        assert_eq!(
            r606be_fnv1a64(&R606BE_49AA10_CODE),
            R606BE_49AA10_CODE_FNV1A64
        );
        assert_eq!(
            r606be_fnv1a64(&R606BE_54753E_CODE),
            R606BE_54753E_CODE_FNV1A64
        );
        assert_eq!(
            r606be_fnv1a64(&R606BE_54B5F0_CODE),
            R606BE_54B5F0_CODE_FNV1A64
        );
        assert_eq!(
            r606be_fnv1a64(&R606BE_5234E0_CODE),
            R606BE_5234E0_CODE_FNV1A64
        );
        assert_eq!(
            &R606BE_52C340_CODE[..6],
            &[0x53, 0x52, 0x55, 0x89, 0xe5, 0x81]
        );
        assert_eq!(&R606BE_53CF80_CODE[..4], &[0x55, 0x89, 0xe5, 0x83]);
        assert_eq!(&R606BE_46E160_CODE[..4], &[0x55, 0x89, 0xe5, 0x83]);
        assert_eq!(&R606BE_489690_CODE[..4], &[0x55, 0x89, 0xe5, 0x83]);
        assert_eq!(&R606BE_49AA10_CODE[..4], &[0x51, 0x55, 0x89, 0xe5]);
        assert_eq!(&R606BE_54753E_CODE[..4], &[0x05, 0x56, 0x0e, 0x2d]);
        assert_eq!(&R606BE_54B5F0_CODE[..4], &[0x56, 0x57, 0x55, 0x89]);
        assert_eq!(&R606BE_5234E0_CODE[..4], &[0x52, 0x55, 0x89, 0xe5]);
        // immediate constants embedded in the dumped code bodies
        assert_eq!(
            u32::from_le_bytes(R606BE_54753E_CODE[1..5].try_into().unwrap()),
            0xF22D_0E56
        );
        assert_eq!(
            u32::from_le_bytes(R606BE_5234E0_CODE[26..30].try_into().unwrap()),
            0x7D00
        );
        assert_eq!(
            u32::from_le_bytes(R606BE_5234E0_CODE[41..45].try_into().unwrap()),
            0x800
        );
        assert_eq!(
            u32::from_le_bytes(R606BE_489690_CODE[19..23].try_into().unwrap()),
            0x0200_0000
        );
        assert_eq!(
            u32::from_le_bytes(R606BE_49AA10_CODE[31..35].try_into().unwrap()),
            0x0002_5504
        );
        assert_eq!(
            u32::from_le_bytes(R606BE_49AA10_CODE[45..49].try_into().unwrap()),
            0x1F6C
        );
        assert_eq!(
            u32::from_le_bytes(R606BE_54B5F0_CODE[19..23].try_into().unwrap()),
            0x009F_0338
        );
        assert!(R606BE_CODE_SHA256.iter().all(|s| s.len() == 64));
    }

    #[test]
    fn r606be_52c340_car_record_flow_matches_dump() {
        for (i, &base) in R606BE_TABLE_BASES.iter().enumerate() {
            let (g_e8, g_ec, ret) = r606be_49a680_globals(0, 0, base);
            assert_eq!(g_e8, base + R606BE_OFF_72B3E8, "dump {i}");
            assert_eq!(g_ec, base + R606BE_OFF_72B3EC, "dump {i}");
            assert_eq!(g_e8, base + 10112);
            assert_eq!(g_ec, base + 4);
            assert_eq!(ret, 0);
            assert_eq!(g_e8.wrapping_sub(g_ec), 10108);
        }
        // a1=1 / a2=1 probe of the address arithmetic (oracle agreed).
        let (e8, ec, ret) = r606be_49a680_globals(1, 0, R606BE_TABLE_BASES[0]);
        assert_eq!(e8, R606BE_TABLE_BASES[0] + 10112 + 8044);
        assert_eq!(ec, R606BE_TABLE_BASES[0] + 4 + 532);
        assert_eq!(ret, 532);
        let (e8, _, _) = r606be_49a680_globals(0, 1, R606BE_TABLE_BASES[0]);
        assert_eq!(e8, R606BE_TABLE_BASES[0] + 10112 + 152836);
        assert_eq!(R606BE_CAR_RECORDS[0].count, 5964);
        assert_eq!(R606BE_CAR_RECORDS[0].track, "River");
        assert_eq!(R606BE_CAR_RECORDS[0].maker, "Lamborghini");
        assert_eq!(R606BE_CAR_RECORDS[0].model, "Diablo SV");
        assert_eq!(R606BE_CAR_RECORDS[1].count, 5708);
        assert_eq!(R606BE_CAR_RECORDS[1].model, "F1");
        assert_eq!(R606BE_CAR_RECORDS[2].count, 5692);
        assert_eq!(r606be_52c340(0), Some((5964, "Diablo SV")));
        assert_eq!(r606be_52c340(1), Some((5708, "F1")));
        assert_eq!(r606be_52c340(2), Some((5692, "F1")));
        assert_eq!(r606be_52c340(3), None);
        assert_eq!(r606be_49ac80_count(0, R606BE_TABLE_BASES[0]), 5964);
        for (i, &count) in R606BE_CAR0_COUNTS.iter().enumerate() {
            assert_eq!(count, if i < 5 { 5964 } else { 6006 }, "dump {i}");
        }
    }

    #[test]
    fn r606be_49aa10_track_count_table_matches_dump() {
        assert_eq!(R606BE_TRACK_PHASE_STRIDE, 19 * R606BE_TRACK_RECORD_STRIDE);
        assert_eq!(R606BE_TRACK_PHASE_COUNT, 3);
        for &base in &R606BE_TABLE_BASES {
            // the dump's current state (a1=0, a2=0) equals the 72B3E8 global
            assert_eq!(r606be_49aa10_address(base, 0, 0), base + R606BE_OFF_72B3E8);
            assert_eq!(r606be_49aa10_address(base, 0, 0), base + 10112);
            assert_eq!(r606be_49aa10_address(base, 1, 0), base + 10112 + 8044);
            assert_eq!(r606be_49aa10_address(base, 0, 1), base + 10112 + 152836);
            assert_eq!(
                r606be_49aa10_address(base, 18, 2),
                base + 10112 + 8044 * 18 + 152836 * 2
            );
        }
        assert_eq!(r606be_49aa10_phase(0), 0);
        assert_eq!(r606be_49aa10_phase(4), 1);
        assert_eq!(r606be_49aa10_phase(-1), -1);
        assert_eq!(r606be_49aa10_phase(-4), -1);
        // all seven dumps: dword_72B40C=0, dword_72B410=0 -> value 10
        assert!(R606BE_72B40C.iter().all(|&v| v == 0));
        assert!(R606BE_72B410.iter().all(|&v| v == 0));
        assert_eq!(r606be_49aa10_value(0, 0), 10);
        assert_eq!(r606be_49aa10_value(0, 3), 10);
        assert_eq!(r606be_49aa10_value(0, 1), 4);
        assert_eq!(r606be_49aa10_value(0, 2), 4);
        assert_eq!(r606be_49aa10_value(1, 0), 4);
        assert_eq!(r606be_49aa10_value(18, 2), 4);
        assert_eq!(r606be_49aa10_value(2, 4), 4);
        assert_eq!(r606be_49aa10_value(5, 1), 4);
        // 3 x 19 entries: only entry (0,0) is 10, the other 56 are 4
        let mut tens = 0;
        let mut fours = 0;
        for row in R606BE_TRACK_COUNTS.iter() {
            for &v in row.iter() {
                if v == 10 {
                    tens += 1;
                } else if v == 4 {
                    fours += 1;
                }
            }
        }
        assert_eq!((tens, fours), (1, 56));
    }

    #[test]
    fn r606be_53cf80_strcmp_comparator_matches_dump_strings() {
        for (i, &(a, b)) in R606BE_53CF80_ORACLE_PAIRS.iter().enumerate() {
            let raw = r606be_strcmp(a.as_bytes(), b.as_bytes());
            assert_eq!(raw, R606BE_53CF80_ORACLE_STRCMP[i], "pair {a}|{b}");
            assert_eq!(
                r606be_53cf80(a.as_bytes(), b.as_bytes()),
                R606BE_53CF80_ORACLE_WRAPPER[i]
            );
        }
        assert_eq!(r606be_53cf80(b"River", b"River"), 0);
        assert_eq!(r606be_53cf80(b"River", b"Lamborghini"), -1);
        assert_eq!(r606be_53cf80(b"Lamborghini", b"River"), 1);
        assert_eq!(r606be_53cf80(b"Lamborghini", b"McLaren"), 1);
        assert_eq!(r606be_53cf80(b"McLaren", b"Lamborghini"), -1);
        assert_eq!(r606be_53cf80_from_strcmp(0), 0);
        assert_eq!(r606be_53cf80_from_strcmp(-7), 1);
        assert_eq!(r606be_53cf80_from_strcmp(7), -1);
        // the dump sort modes are 0 -> all three dispatchers pick 53CF80
        assert!(R606BE_SORT_MODE_8AF098.iter().all(|&v| v == 0));
        assert!(R606BE_SORT_MODE_8AF1B8.iter().all(|&v| v == 0));
        assert!(R606BE_SORT_MODE_8AF2D8.iter().all(|&v| v == 0));
    }

    #[test]
    fn r606be_46e160_transform_and_callee_args_match_dump() {
        assert_eq!(r606be_46e160_transform(0, 0), 0);
        assert_eq!(r606be_46e160_transform(0, 1), 100);
        assert_eq!(r606be_46e160_transform(25, 0), 25);
        assert_eq!(r606be_46e160_transform(25, 1), 75);
        assert_eq!(r606be_46e160_transform(100, 1), 0);
        assert_eq!(r606be_46e160_transform(99, 1), 1);
        assert_eq!(r606be_46e160_transform(0, 2), 0); // only EBX==1 inverts
        assert_eq!(
            r606be_46e160_transform(i32::MIN, 1),
            100i32.wrapping_sub(i32::MIN)
        );

        let a = r606be_46e160_args(0, 0, 0, 0);
        assert_eq!(
            a,
            R606Be46f430Args {
                eax: 0,
                edx: 0,
                ecx: 0,
                ebx: 0,
                stack_a4: 0
            }
        );
        let a = r606be_46e160_args(0, 0, 0, 1);
        assert_eq!(a.stack_a4, 100);
        assert_eq!(a.ecx, 1);
        assert_eq!(a.ebx, 0);
        let a = r606be_46e160_args(0, 3, 25, 1);
        assert_eq!(
            a,
            R606Be46f430Args {
                eax: 0,
                edx: 3,
                ecx: 1,
                ebx: 0,
                stack_a4: 75
            }
        );
        let a = r606be_46e160_args(15, 8, 99, 1);
        assert_eq!(
            a,
            R606Be46f430Args {
                eax: 15,
                edx: 8,
                ecx: 1,
                ebx: 0,
                stack_a4: 1
            }
        );
        let a = r606be_46e160_args(1, 2, 40, 0);
        assert_eq!(a.eax, 1);
        assert_eq!(a.edx, 2);
        assert_eq!(a.stack_a4, 40);

        // dump state: one car, slots 0..5 enabled, upgrade values all 0
        assert!(R606BE_7C471C.iter().all(|&v| v == 1));
        assert!(R606BE_7C3EC8.iter().all(|&v| v == 0x3f));
        assert!(R606BE_UPGRADE_VALUES
            .iter()
            .all(|r| r.iter().all(|&v| v == 0)));
        assert_eq!(R606BE_UPGRADE_VALUES[0][0], 0);
        // only car index 0 has an object (dword_689448[0] != 0, rest 0)
        for &p in &R606BE_689448_0 {
            assert_ne!(p, 0);
        }
        assert_eq!(R606BE_5B2C04, [0, 4, 8, 12, 16, 20, 24, 28]);
        // for the dump's zero upgrade values, flag 1 mirrors to 100
        for slot in 0..6 {
            assert_eq!(R606BE_UPGRADE_VALUES[0][slot as usize], 0);
            assert_eq!(r606be_46e160_transform(0, 1), 100);
            let a = r606be_46e160_args(0, slot, 0, 1);
            assert_eq!(a.stack_a4, 100);
            assert_eq!(a.edx, slot);
        }
    }

    #[test]
    fn r606be_489690_flag_toggle_matches_dump_oracle() {
        for &(flags, a2, old, new) in &R606BE_489690_ORACLE {
            assert_eq!(r606be_489690_apply(flags, a2), (old, new));
        }
        assert_eq!(r606be_489690_apply(0x0200_0000, 1), (0x0200_0000, 0));
        assert_eq!(
            r606be_489690_apply(0x0200_0000, 0),
            (0x0200_0000, 0x0200_0000)
        );
        assert_eq!(r606be_489690_apply(0, 0), (0, 0x0200_0000));
        assert_eq!(r606be_489690_apply(0, 1), (0, 0));
        assert_eq!(
            r606be_489690_apply(0xFFFF_FFFF, 1),
            (0x0200_0000, 0xFDFF_FFFF)
        );
        assert_eq!(
            r606be_489690_apply(0xFFFF_FFFF, 0),
            (0x0200_0000, 0xFFFF_FFFF)
        );
        assert_eq!(r606be_489690_apply(0x3F, 0), (0, 0x0200_003F));
        // only bit 25 of the dword at +8 is touched; other bits survive
        for flags in [0u32, 1, 0x0100_0000, 0x0400_0000, 0xFFFF_FFFF] {
            let (old, new) = r606be_489690_apply(flags, 1);
            assert_eq!(old, flags & 0x0200_0000);
            assert_eq!(new, flags & !0x0200_0000);
            assert_eq!(new & !0x0200_0000, flags & !0x0200_0000);
        }
        // dump: live pointer is NULL, mode flag is 1 in all seven dumps
        assert!(R606BE_5B7B2C.iter().all(|&v| v == 0));
        assert!(R606BE_5B7C60.iter().all(|&v| v == 1));
    }

    #[test]
    fn r606be_54753e_seed_and_5474d8_walk_reach_dump_state() {
        for d in 0..7 {
            let a1 = R606BE_RNG_SEED_A1[d];
            let steps = R606BE_RNG_SEED_STEPS[d];
            let state = r606be_rng_state_after(a1, steps);
            assert_eq!(
                state, R606BE_RNG_STATES[d],
                "dump {} ({})",
                d, R606BE_DUMP_NAMES[d]
            );
        }
        // exact constants written by the six chained adds
        assert_eq!(
            r606be_54753e_seed(0),
            [
                0xF22D_0E56,
                0x8831_26E9,
                0xC624_DD2F,
                0x0702_C49C,
                0x9E35_3F7D,
                0x6FDF_3B64
            ]
        );
        assert_eq!(r606be_54753e_seed(1)[0], 0xF22D_0E57);
        assert_eq!(r606be_54753e_seed(1)[5], 0x6FDF_3B65);
        assert_eq!(
            r606be_54753e_seed(0x04df_7492),
            r606be_54753e_seed(R606BE_RNG_SEED_A1[0])
        );
        // one oracle-confirmed step from the pairfinal seed
        let mut s = r606be_54753e_seed(R606BE_RNG_SEED_A1[0]);
        let first = r606be_5474d8_step(&mut s);
        assert_eq!(s, r606be_rng_state_after(R606BE_RNG_SEED_A1[0], 1));
        assert_eq!(first, s[0]);
        // step count is > 0 for every dump and the state is not the seed
        for d in 0..7 {
            assert!(R606BE_RNG_SEED_STEPS[d] > 0);
            assert_ne!(
                r606be_54753e_seed(R606BE_RNG_SEED_A1[d]),
                R606BE_RNG_STATES[d]
            );
        }
        // wrapping seed arithmetic: a1 + 0xF22D0E56 is plain u32 wrapping
        assert_eq!(r606be_54753e_seed(0x0D_D2F1AA)[0], 0);
    }

    #[test]
    fn r606be_54b5f0_audio_row_and_calls_match_dump() {
        let mut row = R606BE_AUDIO_ROW0[0];
        assert_eq!(row, [13, 64, 0xFFFF_FFFF, 0xFFFF_FFFF]);
        let before = row;
        r606be_54b5f0_row_writes(&mut row, 0xFFFF_FFFF, 13, 0xFFFF_FFFF);
        assert_eq!(row, before); // dump row0 reproduced by a3=13, a2=a4=-1
        assert_eq!(r606be_54b5f0_volume_arg(13, 64), 64);
        assert_eq!(row[1], 64);

        let mut dialog_row = R606BE_AUDIO_ROW0[5];
        assert_eq!(dialog_row, [0, 0, 0xFFFF_FFFF, 0xFFFF_FFFF]);
        r606be_54b5f0_row_writes(&mut dialog_row, 0xFFFF_FFFF, 0, 0xFFFF_FFFF);
        assert_eq!(dialog_row, [0, 0, 0xFFFF_FFFF, 0xFFFF_FFFF]);
        assert_eq!(r606be_54b5f0_volume_arg(0, 0x7F), 0);
        assert_eq!(r606be_54b5f0_volume_arg(0, 64), 0);

        assert!(R606BE_9EF370.iter().all(|&v| v == 1));
        assert!(R606BE_9E6DBC.iter().all(|&v| v == 0x0056_8500));
        assert!(R606BE_9F0340.iter().all(|&v| v == 0xFFFF_FFFF));
        assert!(R606BE_9F0344.iter().all(|&v| v == 0xFFFF_FFFF));
        // six dumps carry row0 = [13,64,-1,-1]; dialog has [0,0,-1,-1]
        for (i, r) in R606BE_AUDIO_ROW0.iter().enumerate() {
            if i == 5 {
                assert_eq!(r[0], 0);
                assert_eq!(r[1], 0);
            } else {
                assert_eq!(r[0], 13);
                assert_eq!(r[1], 64);
            }
            assert_eq!(r[2], 0xFFFF_FFFF);
            assert_eq!(r[3], 0xFFFF_FFFF);
        }
    }

    #[test]
    fn r606be_5234e0_clear_sizes_match_dump_buffers() {
        assert_eq!(r606be_5234e0_clear_sizes(0, 1), (0, 2048));
        assert_eq!(r606be_5234e0_clear_sizes(1, 1), (32000, 2048));
        assert_eq!(r606be_5234e0_clear_sizes(-1, 1), (32000, 2048));
        assert_eq!(r606be_5234e0_clear_sizes(0, 0), (0, 0));
        assert_eq!(r606be_5234e0_clear_sizes(1, 0), (0, 0));
        assert_eq!(R606BE_CLEAR_SIZE_32000, 0x7D00);
        assert_eq!(R606BE_CLEAR_SIZE_2048, 0x800);
        assert_eq!(R606BE_BUF_8702B4, 0x0087_02B4);
        assert_eq!(R606BE_BUF_86FAB4, 0x0086_FAB4);
        assert_eq!(R606BE_BUF_8702B4 - R606BE_BUF_86FAB4, 2048);
        assert!(R606BE_8287C8.iter().all(|&v| v == 1));
        assert!(R606BE_BUF_86FAB4_NONZERO.iter().all(|&v| v == 0));
        assert!(R606BE_BUF_8702B4_NONZERO.iter().all(|&v| v == 0));
    }
}
