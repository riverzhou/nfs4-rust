//! Round 606 Batch BH -- dump-numeric alignment of eight 3-caller helpers.
//!
//! Every constant is copied from the seven sparse read-only dumps opened
//! through their `.full.bin.ranges.json` sidecars (pairfinal, gstatecheck,
//! gstatecheck2, inputlive, inputlive2, dialog, pause), or from the Unicorn
//! oracle in `build/recon/agent_round606/batch_bh/oracle_bh606.py` executing
//! the dumped x86-32 body against the same dump's mapped memory.
//!
//! | EA | function | dump observation |
//! |---|---|---|
//! | 0x00471F90 | `sub_471F90` | 7/7 0x68A4B4=0; pairfinal 0x68A224 23-node chain 0x52EF880..0x52F48B0; pop returns next node, tail -> 0 |
//! | 0x00466090 | `sub_466090` | a1=0x7C4B40=10, v4=0x52F5120, 0x5944BB=0.05, byte 18 -> f32 bits 0x3F666666 |
//! | 0x004FBAB0 | `sub_4FBAB0` | 7/7 0x82650C=1, 0x826518=0, 0x5C3AD1=0 -> sub_4FB960=0 -> ret 0 |
//! | 0x00401770 | `sub_401770` | pairfinal [a1+0x5B4]=V, [V]=2 -> 1; [V]=0 -> 0 |
//! | 0x004725F0 | `sub_4725F0` | pairfinal 23 racer cache entries +0x315 (0x52EF880 -> 0x52EFB95) |
//! | 0x0056E5E0 | `sub_56E5E0` | dump CS 0xB40FE0 LockCount=-1; enter,enter,leave,enter,leave,leave; empty list -> -1 |
//! | 0x0041F3C0 | `sub_41F3C0` | 7/7 isndDirectCaps cache 0x3E0F -> sub_54909C 0x13E0F -> bit 0x20000 clear -> 0 |
//! | 0x0046EAF0 | `sub_46EAF0` | 0x741CD4[0]>>16=0xFFFF -> -1; vtable+0x2C fixture -> 0x13572468 |
//!
//! No reference image, perceptual metric or parameter search is involved.
#![allow(dead_code)]

// ---------------------------------------------------------------------------
// Retail code pins: all eight bodies have the same SHA-256 / FNV-1a 64 in
// all seven dumps.  The SHA-256 pins are re-checked by verify_bh606.py.
// ---------------------------------------------------------------------------

pub fn r606bh_fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

pub const R606BH_471F90_CODE: [u8; 46] = [
    0x52, 0x55, 0x89, 0xE5, 0x8B, 0x15, 0xB4, 0xA4, 0x68, 0x00, 0x85, 0xD2, 0x75, 0x04, 0x31, 0xC0,
    0xEB, 0x13, 0x8B, 0x12, 0x85, 0xD2, 0x75, 0x0B, 0x31, 0xC0, 0x89, 0x15, 0xB4, 0xA4, 0x68, 0x00,
    0x5D, 0x5A, 0xC3, 0x89, 0xD0, 0x89, 0x15, 0xB4, 0xA4, 0x68, 0x00, 0x5D, 0x5A, 0xC3,
];

pub const R606BH_471F90_CODE_FNV1A64: u64 = 0x23fefbfbe87741f7;

pub const R606BH_466090_CODE: [u8; 45] = [
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x89, 0x45, 0xEC, 0x89, 0x55, 0xF0, 0x89, 0x5D, 0xF4, 0x8B,
    0x5D, 0xF0, 0x8B, 0x55, 0xF4, 0x8B, 0x45, 0xEC, 0xE8, 0x13, 0xC4, 0x00, 0x00, 0xD9, 0x5D, 0xF8,
    0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0xD9, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
];

pub const R606BH_466090_CODE_FNV1A64: u64 = 0x00553e9cf6e2d4eb;

pub const R606BH_4FBAB0_CODE: [u8; 45] = [
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x31, 0xC0, 0xE8, 0xD3, 0xEC, 0x04, 0x00, 0x31, 0xC0, 0xE8,
    0x9C, 0xFE, 0xFF, 0xFF, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x74, 0x09, 0x80, 0x3D, 0xD1,
    0x3A, 0x5C, 0x00, 0x00, 0x75, 0xF7, 0x8B, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
];

pub const R606BH_4FBAB0_CODE_FNV1A64: u64 = 0xffdb067f6775df34;

pub const R606BH_401770_CODE: [u8; 44] = [
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x8B, 0x80, 0xB4, 0x05,
    0x00, 0x00, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x83, 0x38, 0x02, 0x75, 0x09, 0xB8, 0x01, 0x00,
    0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
];

pub const R606BH_401770_CODE_FNV1A64: u64 = 0x9af0b39589d7cac8;

pub const R606BH_4725F0_CODE: [u8; 44] = [
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0xE8, 0xEF, 0x0E, 0x00,
    0x00, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x74, 0x0C, 0x8B, 0x45, 0xFC, 0x05, 0x15, 0x03,
    0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
];

pub const R606BH_4725F0_CODE_FNV1A64: u64 = 0xfd8ae4ddf10f8a72;

pub const R606BH_56E5E0_CODE: [u8; 44] = [
    0x51, 0x56, 0x57, 0x89, 0xC6, 0x89, 0xD7, 0x8B, 0x50, 0x18, 0x52, 0xFF, 0x15, 0xF0, 0xF4, 0x58,
    0x00, 0x89, 0xFA, 0x89, 0xF0, 0xE8, 0x46, 0xFF, 0xFF, 0xFF, 0x8B, 0x4E, 0x18, 0x51, 0x89, 0xC3,
    0xFF, 0x15, 0xD0, 0xF5, 0x58, 0x00, 0x89, 0xD8, 0x5F, 0x5E, 0x59, 0xC3,
];

pub const R606BH_56E5E0_CODE_FNV1A64: u64 = 0x2a70161963c640d5;

pub const R606BH_41F3C0_CODE: [u8; 43] = [
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0xB8, 0xFF, 0xFF, 0xFF, 0xFF, 0xE8, 0xCC, 0x9C, 0x12, 0x00,
    0x89, 0x45, 0xFC, 0xF7, 0x45, 0xFC, 0x00, 0x00, 0x02, 0x00, 0x74, 0x09, 0xB8, 0x01, 0x00, 0x00,
    0x00, 0x89, 0xEC, 0x5D, 0xC3, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
];

pub const R606BH_41F3C0_CODE_FNV1A64: u64 = 0x7f4e390537269942;

pub const R606BH_46EAF0_CODE: [u8; 42] = [
    0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x0F, 0xBF, 0x45, 0xFC, 0x85,
    0xC0, 0x7C, 0x11, 0x0F, 0xBF, 0x45, 0xFC, 0x8B, 0x04, 0x85, 0x88, 0x94, 0x68, 0x00, 0x50, 0x8B,
    0x10, 0xFF, 0x52, 0x2C, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0xC3,
];

pub const R606BH_46EAF0_CODE_FNV1A64: u64 = 0x4275e1fd304dac9a;

pub const R606BH_CODE_SHA256: [&str; 8] = [
    "a81124d812e6aed2ec45de34cacfb0aec17cad515d8841b38d0334134ba2596b",
    "67ff9bf20678c01a108846011980f7c14e01898e2a5348c9544f755bc5b0c4d2",
    "9e5a7e94942531a070f3343ecb7081cedff5a137b084888685adad462a2bef2f",
    "d842e3697db0100b83d521b79cb74dca53159eed8b7e9f8bbcf9244129e94d9c",
    "591cd8c149b081953def1441ba726d7ae718aa6d4461093cf8483ef56d3392ca",
    "5fbed4d7990ffec104f3bdf491d0296ce93d61fa8dabd2742682513edd0a3a59",
    "eb4762443e121ba64b47489cfa3e5f4859e82e710ba0b0bab9b58cd3c6e87c4c",
    "417bfa5f04954bfcfde810a379a4cb07c036a8924c158c5c14adc3bf46c7dd25",
];

pub const R606BH_471F90_HEAD_68A4B4_ALL7: [u32; 7] = [0; 7];

pub const R606BH_471F90_CHAIN_68A224_PAIRFINAL: [u32; 23] = [
    0x052EF880, 0x052F02B8, 0x052EF000, 0x052EE790, 0x052F0D28, 0x052F1778, 0x052F3458, 0x052F2A60,
    0x052F3E90, 0x052F21D8, 0x052F5120, 0x052F5B20, 0x052F64F8, 0x052F6F30, 0x052FADF8, 0x052F7980,
    0x052F83C0, 0x052F8C28, 0x052F9490, 0x052F9D08, 0x052FA580, 0x052FB840, 0x052F48B0,
];

pub const R606BH_471F90_TAIL_NEXT_PAIRFINAL: u32 = 0;

pub const R606BH_471F90_CHAIN_LEN_ALL7: [usize; 7] = [23, 23, 23, 23, 23, 23, 23];

pub const R606BH_5944BB_BITS: u64 = 0x3FA9_9999_9999_999A;

pub const R606BH_5944BB: f64 = 0.05;

pub const R606BH_466090_A1_ALL7: [u32; 7] = [
    0x0000000A, 0x0000000A, 0x0000000A, 0x0000000A, 0x0000000A, 0x0000000A, 0x0000000A,
];

pub const R606BH_466090_682520_ALL7: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

pub const R606BH_466090_V4_PAIRFINAL: u32 = 0x052F5120;

pub const R606BH_466090_BYTES_PAIRFINAL: [u8; 24] = [
    0x0D, 0x0D, 0x0D, 0x0F, 0x11, 0x11, 0x12, 0x13, 0x10, 0x12, 0x13, 0x13, 0x09, 0x09, 0x09, 0x0A,
    0x0F, 0x0F, 0x10, 0x11, 0x00, 0x40, 0x0D, 0x03,
];

pub const R606BH_466090_ORACLE_BITS_PAIRFINAL: [[u32; 2]; 6] = [
    [0x3F266666, 0x3F266666],
    [0x3F59999A, 0x3F59999A],
    [0x3F4CCCCD, 0x3F666666],
    [0x3EE66666, 0x3EE66666],
    [0x3F400000, 0x3F400000],
    [0x00000000, 0x00000000],
];

pub const R606BH_466090_IDX0_BITS_ALL7: [u32; 7] = [
    0x3F266666, 0x3F266666, 0x3F266666, 0x3F266666, 0x3F266666, 0x3F266666, 0x3F266666,
];

pub const R606BH_4FBAB0_WORD_82650C_ALL7: [u16; 7] =
    [0x0001, 0x0001, 0x0001, 0x0001, 0x0001, 0x0001, 0x0001];

pub const R606BH_4FBAB0_DWORD_826518_ALL7: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

pub const R606BH_4FBAB0_BYTE_5C3AD1_ALL7: [u8; 7] = [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];

pub const R606BH_4FBAB0_TICKS_9E6D50_ALL7: [u32; 7] = [
    0x00000FE3, 0x00000F79, 0x00000F7B, 0x000011B0, 0x000011B0, 0x0000091B, 0x00001651,
];

pub const R606BH_4FBAB0_TICKS_9E6D54_ALL7: [u32; 7] = [
    0x00000FE2, 0x00000F78, 0x00000F7A, 0x000011AF, 0x000011AF, 0x00000918, 0x00001650,
];

pub const R606BH_4FBAB0_5C3AB8_ALL7: [u32; 7] = [
    0x00000FE0, 0x00000F76, 0x00000F7A, 0x000011AD, 0x000011AF, 0x0000091A, 0x0000164D,
];

pub const R606BH_4FBAB0_SPIN_CMP_HITS: [u32; 2] = [1, 3];

pub const R606BH_401770_POSITIVE_PAIRFINAL: (u32, u32) = (0x0009E1AC, 0x0019CFD0);

pub const R606BH_401770_NEGATIVE_PAIRFINAL: (u32, u32, u32) = (0x00010194, 0x0B33420F, 0);

pub const R606BH_401770_POSITIVE_TARGET_COUNTS: [u32; 7] = [
    0x00000546, 0x000004B4, 0x000004CA, 0x0000050C, 0x000005AC, 0x0000041D, 0x0000049B,
];

pub const R606BH_68A094_PAIRFINAL: [u32; 50] = [
    0x052EF880, 0x052F02B8, 0x052EF000, 0x052EE790, 0x052F0D28, 0x052F1778, 0x052F3458, 0x052F2A60,
    0x052F3E90, 0x052F21D8, 0x052F5120, 0x052F5B20, 0x052F64F8, 0x052F6F30, 0x052FADF8, 0x052F7980,
    0x052F83C0, 0x052F8C28, 0x052F9490, 0x052F9D08, 0x052FA580, 0x052FB840, 0x052F48B0, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000,
];

pub const R606BH_4725F0_RET_PAIRFINAL: [u32; 50] = [
    0x052EFB95, 0x052F05CD, 0x052EF315, 0x052EEAA5, 0x052F103D, 0x052F1A8D, 0x052F376D, 0x052F2D75,
    0x052F41A5, 0x052F24ED, 0x052F5435, 0x052F5E35, 0x052F680D, 0x052F7245, 0x052FB10D, 0x052F7C95,
    0x052F86D5, 0x052F8F3D, 0x052F97A5, 0x052FA01D, 0x052FA895, 0x052FBB55, 0x052F4BC5, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000,
];

pub const R606BH_4725F0_RET0_ALL7: [u32; 7] = [
    0x052EFB95, 0x0295FB95, 0x02A0FB95, 0x0297FB95, 0x0295FB95, 0x0295FB95, 0x028DFB95,
];

pub const R606BH_4725F0_CACHE_NONZERO_ALL7: [u32; 7] = [23, 23, 23, 23, 23, 23, 23];

pub const R606BH_56E5E0_CS_ALL7: [u32; 7] = [
    0x00B40FE0, 0x001F0FE0, 0x001F0FE0, 0x028F0FE0, 0x001F0FE0, 0x00A80FE0, 0x001F0FE0,
];

pub const R606BH_56E5E0_CS_BLOCK_HEX: &str = "ffffffffffffffff000000000000000000000000d0070002";

pub const R606BH_56E5E0_IAT_ENTER_ALL7: [u32; 7] = [
    0x778E00C0, 0x778E00C0, 0x778E00C0, 0x778E00C0, 0x778E00C0, 0x77B800C0, 0x77B800C0,
];

pub const R606BH_56E5E0_IAT_LEAVE_ALL7: [u32; 7] = [
    0x778DE8C0, 0x778DE8C0, 0x778DE8C0, 0x778DE8C0, 0x778DE8C0, 0x77B7E8C0, 0x77B7E8C0,
];

pub const R606BH_56E5E0_EVENTS: [&str; 6] = ["enter", "enter", "leave", "enter", "leave", "leave"];

pub const R606BH_56E5E0_RET_EMPTY: i32 = -1;
pub const R606BH_56E5E0_RET_ONE_NODE: i32 = 1;

pub const R606BH_56E5E0_CALLBACK_EAX_PAIRFINAL: u32 = 0x052EF880;
pub const R606BH_56E5E0_CALLBACK_EDX_PAIRFINAL: u32 = 4067;

pub const R606BH_41F3C0_CAPS_CACHE_ALL7: [i32; 7] =
    [15887, 15887, 15887, 15887, 15887, 15887, 15887];

pub const R606BH_41F3C0_SUB_54909C_ALL7: [i32; 7] =
    [81423, 81423, 81423, 81423, 81423, 81423, 81423];

pub const R606BH_41F3C0_RET_ALL7: [u32; 7] = [0; 7];

pub const R606BH_41F3C0_MUTATIONS: [(i32, i32, bool); 4] = [
    (0x20001, 0x30001, true),
    (0x1FFFF, 0x1FFFF, false),
    (0x30000, 0x30000, true),
    (0x0, 0x0, false),
];

pub const R606BH_46EAF0_DWORD_741CC4_ALL7: [u32; 7] = [0xFFFF_FFFF; 7];

pub const R606BH_46EAF0_DWORD_741CD4_0_ALL7: [u32; 7] = [0xFFFF_FFFF; 7];

pub const R606BH_46EAF0_DWORD_689DB0_ALL7: [u32; 7] = [0; 7];

pub const R606BH_46EAF0_TABLE_NONZERO_ALL7: [u32; 7] = [0; 7];

pub const R606BH_46EAF0_RET_HIGH16: u32 = 0xFFFF_FFFF;
pub const R606BH_46EAF0_RET_NEG2: u32 = 0xFFFF_FFFE;
pub const R606BH_46EAF0_RET_0X8000: u32 = 0xFFFF_8000;
pub const R606BH_46EAF0_FIXTURE_RET: u32 = 0x1357_2468;
pub const R606BH_46EAF0_FIXTURE_OBJ: u32 = 0x1001_D000;

// ---------------------------------------------------------------------------
// 0x00471F90: pop the singly linked list at dword_68A4B4.  The function loads
// head, reads head->next and returns the *new* head; a null head or a tail
// node (next == 0) writes dword_68A4B4 = 0 and returns 0.
// ---------------------------------------------------------------------------

/// Pure model: `(head, *head)` -> `(return value, new dword_68A4B4)`.
pub fn r606bh_471f90(head: u32, next_of_head: u32) -> (u32, u32) {
    if head == 0 || next_of_head == 0 {
        (0, 0)
    } else {
        (next_of_head, next_of_head)
    }
}

// ---------------------------------------------------------------------------
// 0x00466090: save a1(eax)/a2(edx)/a4(ebx); reload ebx=a2, edx=a4, eax=a1 and
// call 0x4724C0 (a1=eax, a2=edx, a3=ebx) with ecx unchanged.  The double
// result is stored as f32 and returned as f32 in st0.
// 0x4724C0: v4 = sub_4734F0(a1); a3 >= 5 -> 0.0; else
//   (float)((double)u8[v4 + 4*a3 + a2 + 903] * dbl_5944BB), dbl_5944BB = 0.05.
// ---------------------------------------------------------------------------

/// Byte index relative to v4+903 for (index=a2, offset=a4); `None` if index>=5.
pub fn r606bh_466090_byte_index(index: u32, offset: u32) -> Option<usize> {
    if index < 5 {
        Some(4 * index as usize + offset as usize)
    } else {
        None
    }
}

/// The f32 produced by `(float)((double)byte * 0.05)`.
pub fn r606bh_466090_value(byte: u8) -> f32 {
    (f64::from(byte) * R606BH_5944BB) as f32
}

/// Full pure model.  `v4` is `sub_4734F0(a1)`; `bytes_at_903` are the dump
/// bytes starting at `v4 + 903`.
pub fn r606bh_466090(v4: Option<u32>, index: u32, offset: u32, bytes_at_903: &[u8]) -> f32 {
    if v4.is_none() {
        return 0.0;
    }
    match r606bh_466090_byte_index(index, offset) {
        Some(i) if i < bytes_at_903.len() => r606bh_466090_value(bytes_at_903[i]),
        _ => 0.0,
    }
}

// ---------------------------------------------------------------------------
// 0x004FBAB0: call 0x54A790 (periodic timer dispatch), then
// v1 = sub_4FB960(); if v1 != 0 spin while byte_5C3AD1 != 0; return v1.
// 0x4FB960: word_82650C != 0 && dword_826518 == 3 && sub_4F2490() < 0x9E6D54
//           || byte_5C3AD1 != 0.
// ---------------------------------------------------------------------------

/// Pure model of `sub_4FB960`; `time_lt` is `sub_4F2490() < dword_9E6D54`.
pub fn r606bh_4fb960(word_82650c: u16, dword_826518: u32, time_lt: bool, byte_5c3ad1: u8) -> bool {
    (word_82650c != 0 && dword_826518 == 3 && time_lt) || byte_5c3ad1 != 0
}

/// `while (byte_5C3AD1 != 0) ;` is entered only when `sub_4FB960() != 0`.
pub fn r606bh_4fbab0_waits(v1: bool, byte_5c3ad1: u8) -> bool {
    v1 && byte_5c3ad1 != 0
}

// ---------------------------------------------------------------------------
// 0x00401770: return **(int **)(a1 + 0x5B4) == 2, i.e. v = [a1+0x5B4]; [v] == 2.
// ---------------------------------------------------------------------------

pub fn r606bh_401770(v: u32) -> bool {
    v == 2
}

// ---------------------------------------------------------------------------
// 0x004725F0: v = sub_4734F0(a1); return v != 0 ? v + 789 : 0.
// sub_4734F0 rejects a1<0 or a1>49, otherwise returns the cached
// dword_68A094[a1] (23 non-zero entries in every dump; 23..49 walk the
// 0x68A224 chain of 23 nodes and yield 0).
// ---------------------------------------------------------------------------

pub fn r606bh_4725f0(v: Option<u32>) -> u32 {
    match v {
        Some(x) => x.wrapping_add(0x315),
        None => 0,
    }
}

// ---------------------------------------------------------------------------
// 0x0056E5E0: EnterCS([a1+24]); v4 = sub_56E540(a1, a2); LeaveCS([a1+24]);
// return v4.  sub_56E540 locks, saves+clears flag bit0, walks the list at
// [a1+8] (node next at [node]), calls a2(node, ebx) and sets bit0 when the
// callback returns 0, then returns -1 unless bit0 is set; finally it restores
// the old bit0 by OR and unlocks.  Lock events are enter, enter, leave, enter,
// leave, leave (outer wrapper + helper's two locked sections).
// ---------------------------------------------------------------------------

/// Pure model of `sub_56E540`.  `callback_zero[i]` is true when the callback
/// for the i-th node returned 0 (which sets the stop bit).  Returns
/// `(return value, [a1+4] after the call)`.
pub fn r606bh_56e540(initial_flags: u8, node_count: usize, callback_zero: &[bool]) -> (i32, u8) {
    let old_bit = initial_flags & 1;
    let mut flags = initial_flags & !1;
    let mut count: i32 = 0;
    if node_count != 0 {
        for i in 0..node_count {
            if flags & 1 != 0 {
                break;
            }
            if callback_zero.get(i).copied().unwrap_or(false) {
                flags |= 1;
            }
            count += 1;
        }
    }
    if flags & 1 == 0 {
        count = -1;
    }
    flags |= old_bit;
    (count, flags)
}

/// `sub_56E5E0` is the lock/unlock wrapper around `sub_56E540`.
pub fn r606bh_56e5e0(initial_flags: u8, node_count: usize, callback_zero: &[bool]) -> (i32, u8) {
    r606bh_56e540(initial_flags, node_count, callback_zero)
}

// ---------------------------------------------------------------------------
// 0x0041F3C0: return (sub_54909C() & 0x20000) != 0.
// sub_54909C: if dword_9EF384==0 store 0x54B760; if sub_548E2C()<0 return -1;
// v = isndDirectCaps(hWnd); if v>0 return v|0x10000 else v.
// The dumps have dword_9EF384=0x54B760, isndDirectCaps cached = 0x3E0F.
// ---------------------------------------------------------------------------

pub fn r606bh_54909c_result(caps: i32) -> i32 {
    if caps > 0 {
        caps | 0x10000
    } else {
        caps
    }
}

pub fn r606bh_41f3c0(caps: i32) -> bool {
    (r606bh_54909c_result(caps) & 0x20000) != 0
}

// ---------------------------------------------------------------------------
// 0x0046EAF0: sign-extend the low 16 bits of eax.  Negative -> return that
// i32 unchanged.  Non-negative -> obj = dword_689488[index]; tail-call
// [*(obj) + 0x2C](obj).  The seven dumps have dword_689DB0=0 and
// dword_689488[0..31]=0, so the observed index (0xFFFF from dword_741CD4[0]
// >>16) takes the negative branch; the dispatch branch is exercised with a
// scratch vtable fixture.
// ---------------------------------------------------------------------------

pub fn r606bh_46eaf0(eax: u32, dispatch: impl FnOnce(u16) -> i32) -> i32 {
    let index = eax as u16 as i16;
    if index < 0 {
        i32::from(index)
    } else {
        dispatch(index as u16)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r606bh_code_pins_match_all_seven_dump_hashes() {
        assert_eq!(
            r606bh_fnv1a64(&R606BH_471F90_CODE),
            R606BH_471F90_CODE_FNV1A64
        );
        assert_eq!(
            r606bh_fnv1a64(&R606BH_466090_CODE),
            R606BH_466090_CODE_FNV1A64
        );
        assert_eq!(
            r606bh_fnv1a64(&R606BH_4FBAB0_CODE),
            R606BH_4FBAB0_CODE_FNV1A64
        );
        assert_eq!(
            r606bh_fnv1a64(&R606BH_401770_CODE),
            R606BH_401770_CODE_FNV1A64
        );
        assert_eq!(
            r606bh_fnv1a64(&R606BH_4725F0_CODE),
            R606BH_4725F0_CODE_FNV1A64
        );
        assert_eq!(
            r606bh_fnv1a64(&R606BH_56E5E0_CODE),
            R606BH_56E5E0_CODE_FNV1A64
        );
        assert_eq!(
            r606bh_fnv1a64(&R606BH_41F3C0_CODE),
            R606BH_41F3C0_CODE_FNV1A64
        );
        assert_eq!(
            r606bh_fnv1a64(&R606BH_46EAF0_CODE),
            R606BH_46EAF0_CODE_FNV1A64
        );
        assert_eq!(
            [
                R606BH_471F90_CODE.len(),
                R606BH_466090_CODE.len(),
                R606BH_4FBAB0_CODE.len(),
                R606BH_401770_CODE.len(),
                R606BH_4725F0_CODE.len(),
                R606BH_56E5E0_CODE.len(),
                R606BH_41F3C0_CODE.len(),
                R606BH_46EAF0_CODE.len(),
            ],
            [46, 45, 45, 44, 44, 44, 43, 42]
        );
        assert_eq!(&R606BH_471F90_CODE[..5], &[0x52, 0x55, 0x89, 0xE5, 0x8B]);
        assert_eq!(&R606BH_466090_CODE[..5], &[0x55, 0x89, 0xE5, 0x83, 0xEC]);
        assert_eq!(&R606BH_4FBAB0_CODE[..5], &[0x55, 0x89, 0xE5, 0x83, 0xEC]);
        assert_eq!(&R606BH_401770_CODE[..5], &[0x55, 0x89, 0xE5, 0x83, 0xEC]);
        assert_eq!(&R606BH_4725F0_CODE[..5], &[0x55, 0x89, 0xE5, 0x83, 0xEC]);
        assert_eq!(&R606BH_56E5E0_CODE[..4], &[0x51, 0x56, 0x57, 0x89]);
        assert_eq!(&R606BH_41F3C0_CODE[..5], &[0x55, 0x89, 0xE5, 0x83, 0xEC]);
        assert_eq!(&R606BH_46EAF0_CODE[..5], &[0x51, 0x52, 0x55, 0x89, 0xE5]);
        assert!(R606BH_CODE_SHA256.iter().all(|s| s.len() == 64));
    }

    #[test]
    fn r606bh_471f90_pops_pairfinal_dump_chain() {
        assert_eq!(R606BH_471F90_HEAD_68A4B4_ALL7, [0u32; 7]);
        assert_eq!(R606BH_471F90_CHAIN_LEN_ALL7, [23usize; 7]);
        for &head in &R606BH_471F90_HEAD_68A4B4_ALL7 {
            assert_eq!(r606bh_471f90(head, 0), (0, 0));
        }
        let chain = R606BH_471F90_CHAIN_68A224_PAIRFINAL;
        assert_eq!(chain.len(), 23);
        assert_eq!(chain[0], 0x52EF_880);
        assert_eq!(chain[1], 0x52F0_2B8);
        assert_eq!(chain[22], 0x52F4_8B0);
        // The retail pop returns head->next, not the removed head.
        for i in 1..chain.len() {
            assert_eq!(r606bh_471f90(chain[i - 1], chain[i]), (chain[i], chain[i]));
        }
        assert_eq!(
            r606bh_471f90(chain[22], R606BH_471F90_TAIL_NEXT_PAIRFINAL),
            (0, 0)
        );
        // Oracle sequence: 22 next-nodes returned, then 0 for the tail.
        let mut head = chain[0];
        for i in 1..chain.len() {
            let (ret, new_head) = r606bh_471f90(head, chain[i]);
            assert_eq!((ret, new_head), (chain[i], chain[i]));
            head = new_head;
        }
        assert_eq!(
            r606bh_471f90(head, R606BH_471F90_TAIL_NEXT_PAIRFINAL),
            (0, 0)
        );
    }

    #[test]
    fn r606bh_466090_matches_pairfinal_dump_float_bits() {
        assert_eq!(R606BH_466090_A1_ALL7, [10u32; 7]);
        assert_eq!(R606BH_466090_682520_ALL7, [0u32; 7]);
        assert_eq!(R606BH_5944BB.to_bits(), R606BH_5944BB_BITS);
        assert_eq!(R606BH_5944BB_BITS, 0x3FA9_9999_9999_999A);
        assert_eq!(R606BH_466090_V4_PAIRFINAL, 0x52F5_120);
        let bytes = R606BH_466090_BYTES_PAIRFINAL;
        for index in 0..6u32 {
            for offset in 0..2u32 {
                let got = r606bh_466090(Some(R606BH_466090_V4_PAIRFINAL), index, offset, &bytes);
                assert_eq!(
                    got.to_bits(),
                    R606BH_466090_ORACLE_BITS_PAIRFINAL[index as usize][offset as usize],
                    "index {index} offset {offset}"
                );
            }
        }
        // 18 * 0.05 = 0.9 -> 0x3F666666 (dump byte at 4*2+1).
        assert_eq!(bytes[9], 18);
        assert_eq!(
            r606bh_466090(Some(R606BH_466090_V4_PAIRFINAL), 2, 1, &bytes).to_bits(),
            0x3F66_6666
        );
        assert_eq!(R606BH_466090_IDX0_BITS_ALL7, [0x3F26_6666; 7]);
        assert_eq!(r606bh_466090(None, 0, 1, &bytes).to_bits(), 0);
        assert_eq!(r606bh_466090(Some(0x52F5_120), 5, 0, &bytes).to_bits(), 0);
        assert_eq!(r606bh_466090_byte_index(5, 0), None);
        assert_eq!(r606bh_466090_byte_index(4, 1), Some(17));
    }

    #[test]
    fn r606bh_4fbab0_matches_dump_timer_state_and_spin_flag() {
        assert_eq!(R606BH_4FBAB0_WORD_82650C_ALL7, [1u16; 7]);
        assert_eq!(R606BH_4FBAB0_DWORD_826518_ALL7, [0u32; 7]);
        assert_eq!(R606BH_4FBAB0_BYTE_5C3AD1_ALL7, [0u8; 7]);
        for i in 0..7 {
            let v1 = r606bh_4fb960(
                R606BH_4FBAB0_WORD_82650C_ALL7[i],
                R606BH_4FBAB0_DWORD_826518_ALL7[i],
                true,
                R606BH_4FBAB0_BYTE_5C3AD1_ALL7[i],
            );
            assert!(!v1);
            assert!(!r606bh_4fbab0_waits(v1, R606BH_4FBAB0_BYTE_5C3AD1_ALL7[i]));
            // dword_826518 != 3 short-circuits regardless of the clock.
            assert!(!r606bh_4fb960(
                R606BH_4FBAB0_WORD_82650C_ALL7[i],
                R606BH_4FBAB0_DWORD_826518_ALL7[i],
                false,
                R606BH_4FBAB0_BYTE_5C3AD1_ALL7[i],
            ));
        }
        assert_eq!(
            R606BH_4FBAB0_TICKS_9E6D50_ALL7,
            [4067, 3961, 3963, 4528, 4528, 2331, 5713]
        );
        assert_eq!(
            R606BH_4FBAB0_TICKS_9E6D54_ALL7,
            [4066, 3960, 3962, 4527, 4527, 2328, 5712]
        );
        assert_eq!(
            R606BH_4FBAB0_5C3AB8_ALL7,
            [4064, 3958, 3962, 4525, 4527, 2330, 5709]
        );
        assert!(r606bh_4fb960(1, 3, true, 0));
        assert!(!r606bh_4fb960(1, 3, false, 0));
        assert!(r606bh_4fb960(0, 3, true, 1));
        assert!(r606bh_4fbab0_waits(true, 1));
        assert!(!r606bh_4fbab0_waits(true, 0));
        assert!(!r606bh_4fbab0_waits(false, 1));
        // Oracle: flag 0 -> cmp executed once; flag 1 cleared on 3rd cmp.
        assert_eq!(R606BH_4FBAB0_SPIN_CMP_HITS, [1, 3]);
    }

    #[test]
    fn r606bh_401770_matches_dump_deref_objects() {
        let (a1, v) = R606BH_401770_POSITIVE_PAIRFINAL;
        assert_eq!(a1, 0x0009_E1AC);
        assert_eq!(v, 0x0019_CFD0);
        assert!(r606bh_401770(2));
        let (a1n, vn, value) = R606BH_401770_NEGATIVE_PAIRFINAL;
        assert_eq!(a1n, 0x0001_0194);
        assert_eq!(vn, 0x0B33_420F);
        assert_eq!(value, 0);
        assert!(!r606bh_401770(value));
        assert!(!r606bh_401770(1));
        assert!(!r606bh_401770(3));
        assert_eq!(
            R606BH_401770_POSITIVE_TARGET_COUNTS,
            [1350, 1204, 1226, 1292, 1452, 1053, 1179]
        );
    }

    #[test]
    fn r606bh_4725f0_adds_789_to_dump_racer_cache() {
        let cache = R606BH_68A094_PAIRFINAL;
        let rets = R606BH_4725F0_RET_PAIRFINAL;
        assert_eq!(cache.iter().filter(|&&v| v != 0).count(), 23);
        assert_eq!(R606BH_4725F0_CACHE_NONZERO_ALL7, [23u32; 7]);
        for i in 0..50usize {
            let v = if cache[i] != 0 { Some(cache[i]) } else { None };
            assert_eq!(r606bh_4725f0(v), rets[i], "cache index {i}");
        }
        assert_eq!(cache[0], 0x52EF_880);
        assert_eq!(rets[0], 0x52EF_B95);
        assert_eq!(rets[0], cache[0] + 0x315);
        assert_eq!(cache[22], 0x52F4_8B0);
        assert_eq!(rets[22], 0x52F4_BC5);
        assert_eq!(cache[22] + 789, 0x52F4_BC5);
        assert!(cache[23..].iter().all(|&v| v == 0));
        assert_eq!(rets[23], 0);
        assert_eq!(r606bh_4725f0(None), 0);
        assert_eq!(
            R606BH_4725F0_RET0_ALL7,
            [0x52EF_B95, 0x295F_B95, 0x2A0F_B95, 0x297F_B95, 0x295F_B95, 0x295F_B95, 0x28DF_B95]
        );
    }

    #[test]
    fn r606bh_41f3c0_matches_dump_caps_cache_and_bit_mutations() {
        assert_eq!(R606BH_41F3C0_CAPS_CACHE_ALL7, [15887i32; 7]);
        assert_eq!(R606BH_41F3C0_SUB_54909C_ALL7, [81423i32; 7]);
        assert_eq!(R606BH_41F3C0_RET_ALL7, [0u32; 7]);
        for i in 0..7 {
            assert_eq!(
                r606bh_54909c_result(R606BH_41F3C0_CAPS_CACHE_ALL7[i]),
                R606BH_41F3C0_SUB_54909C_ALL7[i]
            );
            assert!(!r606bh_41f3c0(R606BH_41F3C0_CAPS_CACHE_ALL7[i]));
        }
        assert_eq!(r606bh_54909c_result(0x3E0F), 0x13E0F);
        assert_eq!(0x13E0F & 0x20000, 0);
        assert_eq!(
            R606BH_41F3C0_MUTATIONS,
            [
                (0x20001, 0x30001, true),
                (0x1FFFF, 0x1FFFF, false),
                (0x30000, 0x30000, true),
                (0, 0, false)
            ]
        );
        for &(cache, sub, expected) in &R606BH_41F3C0_MUTATIONS {
            assert_eq!(r606bh_54909c_result(cache), sub);
            assert_eq!(r606bh_41f3c0(cache), expected);
        }
    }

    #[test]
    fn r606bh_56e5e0_locks_dump_cs_and_returns_helper_outcome() {
        assert_eq!(
            R606BH_56E5E0_EVENTS,
            ["enter", "enter", "leave", "enter", "leave", "leave"]
        );
        assert_eq!(
            R606BH_56E5E0_CS_ALL7,
            [
                0x00B4_0FE0,
                0x001F_0FE0,
                0x001F_0FE0,
                0x028F_0FE0,
                0x001F_0FE0,
                0x00A8_0FE0,
                0x001F_0FE0
            ]
        );
        assert_eq!(R606BH_56E5E0_CS_BLOCK_HEX.len(), 48);
        assert_eq!(
            R606BH_56E5E0_CS_BLOCK_HEX,
            "ffffffffffffffff000000000000000000000000d0070002"
        );
        assert_eq!(
            R606BH_56E5E0_IAT_ENTER_ALL7,
            [
                0x778E_00C0,
                0x778E_00C0,
                0x778E_00C0,
                0x778E_00C0,
                0x778E_00C0,
                0x77B8_00C0,
                0x77B8_00C0
            ]
        );
        assert_eq!(
            R606BH_56E5E0_IAT_LEAVE_ALL7,
            [
                0x778D_E8C0,
                0x778D_E8C0,
                0x778D_E8C0,
                0x778D_E8C0,
                0x778D_E8C0,
                0x77B7_E8C0,
                0x77B7_E8C0
            ]
        );
        assert_eq!(r606bh_56e5e0(0, 0, &[]), (R606BH_56E5E0_RET_EMPTY, 0));
        assert_eq!(
            r606bh_56e5e0(0, 1, &[true]),
            (R606BH_56E5E0_RET_ONE_NODE, 1)
        );
        assert_eq!(r606bh_56e5e0(0, 2, &[false, false]), (-1, 0));
        assert_eq!(r606bh_56e5e0(0, 2, &[true, false]), (1, 1));
        assert_eq!(r606bh_56e5e0(1, 0, &[]), (-1, 1));
        assert_eq!(R606BH_56E5E0_CALLBACK_EAX_PAIRFINAL, 0x52EF_880);
        assert_eq!(R606BH_56E5E0_CALLBACK_EDX_PAIRFINAL, 4067);
    }

    #[test]
    fn r606bh_46eaf0_returns_sign_extended_index_and_dispatches_vtable_plus_44() {
        assert_eq!(R606BH_46EAF0_DWORD_741CC4_ALL7, [0xFFFF_FFFF; 7]);
        assert_eq!(R606BH_46EAF0_DWORD_741CD4_0_ALL7, [0xFFFF_FFFF; 7]);
        assert_eq!(R606BH_46EAF0_DWORD_689DB0_ALL7, [0u32; 7]);
        assert_eq!(R606BH_46EAF0_TABLE_NONZERO_ALL7, [0u32; 7]);
        let high16 = (R606BH_46EAF0_DWORD_741CD4_0_ALL7[0] >> 16) & 0xFFFF;
        assert_eq!(high16, 0xFFFF);
        assert_eq!(
            r606bh_46eaf0(high16, |_| panic!("negative index must not dispatch")) as u32,
            R606BH_46EAF0_RET_HIGH16
        );
        assert_eq!(
            r606bh_46eaf0(0xFFFE, |_| panic!("negative index must not dispatch")) as u32,
            R606BH_46EAF0_RET_NEG2
        );
        assert_eq!(
            r606bh_46eaf0(0x8000, |_| panic!("negative index must not dispatch")) as u32,
            R606BH_46EAF0_RET_0X8000
        );
        let mut seen = None;
        let ret = r606bh_46eaf0(5, |index| {
            seen = Some(index);
            R606BH_46EAF0_FIXTURE_RET as i32
        });
        assert_eq!(seen, Some(5u16));
        assert_eq!(ret as u32, R606BH_46EAF0_FIXTURE_RET);
        assert_eq!(R606BH_46EAF0_FIXTURE_RET, 0x1357_2468);
        assert_eq!(R606BH_46EAF0_FIXTURE_OBJ, 0x1001_D000);
    }
}
