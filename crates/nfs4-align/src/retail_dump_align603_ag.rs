//! Round 603 batch AG: dump-numeric alignment of eight 4-caller 4.50 functions.
//!
//! Evidence = Hex-Rays decompilation + capstone disassembly of code bytes read
//! from seven sparse full-process memory dumps, each addressed through its own
//! `*.full.bin.ranges.json` sidecar (never `mmap[VA]`).
//! Dump order: `pairfinal` (tick 559), `gstatecheck`, `gstatecheck2`,
//! `inputlive`, `inputlive2`, R594-A `dialog_snapshot` and R595-C
//! `pause_snapshot` (tick 470).
//!
//! | function | status | key dump observation |
//! |---|---|---|
//! | 52F9B0 | verified (observed-state) | 7/7 898B2C=0 and 898B28==898B34; applying restore to the five race states yields pause's saved==current==derived=0x402CCCCD; mode!=0 product only synthetic |
//! | 4E95F0 | verified | 7/7 821558<9E6D54, diff<5120; pairfinal 9E6D54=4066==state.json input.menu.tick_ms |
//! | 52F9A0 | verified | pause 898B30==898B34=0x402CCCCD; 15B code 7/7; pairfinal 898B34 bits==hud.scale_x 4.5 |
//! | 547C96 | verified | 11B broadcast+fallthrough into 547CA1; call sites (len,val)=(4,0xFF),(4,0),(6,0xFF) |
//! | 517490 | verified | 7/7 853638=0; 518CD0 writes 1, 518750 writes 0 |
//! | 5542E0 | verified (observed-state, R641) | dump-code wrapper+callee run on 7/7 pools: return 1, next_id 1->2, free 40->39, active 0->1, node=[0,1,a2,a1,a3,0,0,0,3,0] (a4=0) |
//! | 54CA10 | partial | eax=0x5C44A8 then jmp 54CA40; 7/7 5C4470 equals null-finalize copy of 5C44A8; 5C3994=0 |
//! | 564704 | verified | byte 0x92 xchg edx,eax then 564705 qword copy; 56B dump structs round-trip bit-exact |
//!
//! These are pure, unwired dump-alignment functions; they do not change engine behaviour.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]
#![allow(clippy::needless_range_loop)]

/// 64-bit FNV-1a, pinning dump-read code bodies in the tests below.
pub fn r603ag_fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}
pub const R603AG_SUB_52F9B0_EA: u32 = 0x0052F9B0;
pub const R603AG_SUB_52F9B0_SIZE: usize = 18;
pub const R603AG_SUB_52F9B0_SHA256: &str =
    "e8ed2dae31ece7826b10ff0aad1279f095ecbbcc307d310c4ba6425ab4a4f0ef";
pub const R603AG_SUB_52F9B0_FNV1A64: u64 = 0xD4601CA42527307A;
pub const R603AG_SUB_52F9B0_CODE: [u8; 18] = [
    0x55, 0x89, 0xE5, 0xFF, 0x35, 0x30, 0x8B, 0x89, 0x00, 0xE8, 0x92, 0xFF, 0xFF, 0xFF, 0xDD, 0xD8,
    0x5D, 0xC3,
];

pub const R603AG_SUB_4E95F0_EA: u32 = 0x004E95F0;
pub const R603AG_SUB_4E95F0_SIZE: usize = 15;
pub const R603AG_SUB_4E95F0_SHA256: &str =
    "633a83c32762ab3fa87668edc288e3a9fa3baed9ac0a67146a3088db8782b4f0";
pub const R603AG_SUB_4E95F0_FNV1A64: u64 = 0x87A92562EB43AFA4;
pub const R603AG_SUB_4E95F0_CODE: [u8; 15] = [
    0x55, 0x89, 0xE5, 0xA1, 0x54, 0x6D, 0x9E, 0x00, 0xA3, 0x58, 0x15, 0x82, 0x00, 0x5D, 0xC3,
];

pub const R603AG_SUB_52F9A0_EA: u32 = 0x0052F9A0;
pub const R603AG_SUB_52F9A0_SIZE: usize = 15;
pub const R603AG_SUB_52F9A0_SHA256: &str =
    "c41e7ea7f21aacb48b57672d3e7c56ee48f1705762584ae2c0df20b7c7fd9532";
pub const R603AG_SUB_52F9A0_FNV1A64: u64 = 0x45472FB30F947A26;
pub const R603AG_SUB_52F9A0_CODE: [u8; 15] = [
    0x55, 0x89, 0xE5, 0xA1, 0x34, 0x8B, 0x89, 0x00, 0xA3, 0x30, 0x8B, 0x89, 0x00, 0x5D, 0xC3,
];

pub const R603AG_SUB_547C96_EA: u32 = 0x00547C96;
pub const R603AG_SUB_547C96_SIZE: usize = 11;
pub const R603AG_SUB_547C96_SHA256: &str =
    "b5f8a437db88a4271a019d9ed79201b97232c63f8c6cfdcdff2a8b53d6b3b49c";
pub const R603AG_SUB_547C96_FNV1A64: u64 = 0xB7277266DEB9B0F0;
pub const R603AG_SUB_547C96_CODE: [u8; 11] = [
    0x88, 0xDF, 0x50, 0x89, 0xD8, 0xC1, 0xE0, 0x10, 0x09, 0xC3, 0x58,
];

pub const R603AG_SUB_517490_EA: u32 = 0x00517490;
pub const R603AG_SUB_517490_SIZE: usize = 10;
pub const R603AG_SUB_517490_SHA256: &str =
    "ce4c3fefa1e96462ea0760699a84420baa95895e3c7e4dd414a4c4e7c6429b81";
pub const R603AG_SUB_517490_FNV1A64: u64 = 0x6CF3D52796BD068A;
pub const R603AG_SUB_517490_CODE: [u8; 10] =
    [0x55, 0x89, 0xE5, 0xA1, 0x38, 0x36, 0x85, 0x00, 0x5D, 0xC3];

pub const R603AG_SUB_5542E0_EA: u32 = 0x005542E0;
pub const R603AG_SUB_5542E0_SIZE: usize = 10;
pub const R603AG_SUB_5542E0_SHA256: &str =
    "af861d758f320595bb8c096954a72ac64a9efd2c851375420bb349cffd10535c";
pub const R603AG_SUB_5542E0_FNV1A64: u64 = 0xFF82C777946E21DD;
pub const R603AG_SUB_5542E0_CODE: [u8; 10] =
    [0x51, 0x31, 0xC9, 0xE8, 0x58, 0xFF, 0xFF, 0xFF, 0x59, 0xC3];

pub const R603AG_SUB_54CA10_EA: u32 = 0x0054CA10;
pub const R603AG_SUB_54CA10_SIZE: usize = 7;
pub const R603AG_SUB_54CA10_SHA256: &str =
    "5c34d6fcf35d3558407ce00e7243d25dc7c6a9a8f201fa3b9d7f1cd4ad6ef678";
pub const R603AG_SUB_54CA10_FNV1A64: u64 = 0x977697CD73E8ACEF;
pub const R603AG_SUB_54CA10_CODE: [u8; 7] = [0xB8, 0xA8, 0x44, 0x5C, 0x00, 0xEB, 0x29];

pub const R603AG_SUB_564704_EA: u32 = 0x00564704;
pub const R603AG_SUB_564704_SIZE: usize = 1;
pub const R603AG_SUB_564704_SHA256: &str =
    "956062137518b270d730d4753000896de17c100a42f9e24f5acee2faa75d5fdd";
pub const R603AG_SUB_564704_FNV1A64: u64 = 0xAF644F4C8602AFF5;
pub const R603AG_SUB_564704_CODE: [u8; 1] = [0x92];

pub const R603AG_SUB_52F950_EA: u32 = 0x0052F950;
pub const R603AG_SUB_52F950_SIZE: usize = 80;
pub const R603AG_SUB_52F950_SHA256: &str =
    "1780e6e8ab71c1bd5e6f6a11bc002cefd66a24ffc8619ef31d767d48111bcbd4";
pub const R603AG_SUB_52F950_FNV1A64: u64 = 0x1C53597A4CB92DE7;
pub const R603AG_SUB_52F950_CODE: [u8; 80] = [
    0x50, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0xA1, 0x34, 0x8B, 0x89, 0x00, 0x89, 0x45, 0xF8,
    0x8B, 0x45, 0x10, 0x8B, 0x15, 0x2C, 0x8B, 0x89, 0x00, 0xA3, 0x34, 0x8B, 0x89, 0x00, 0x85, 0xD2,
    0x74, 0x14, 0xDB, 0x05, 0x98, 0x3A, 0x85, 0x00, 0xD8, 0x0D, 0xD6, 0xF8, 0x59, 0x00, 0xD9, 0x1D,
    0x28, 0x8B, 0x89, 0x00, 0xEB, 0x08, 0x8B, 0x45, 0x10, 0xA3, 0x28, 0x8B, 0x89, 0x00, 0x8B, 0x45,
    0xF8, 0x89, 0x45, 0xFC, 0xD9, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x5A, 0x58, 0xC2, 0x04, 0x00, 0x90,
];

pub const R603AG_SUB_547CA1_EA: u32 = 0x00547CA1;
pub const R603AG_SUB_547CA1_SIZE: usize = 244;
pub const R603AG_SUB_547CA1_SHA256: &str =
    "d4da61e6c64a44029f335a692d188d9a92348f91a814cce2f41df466ac0c35e5";
pub const R603AG_SUB_547CA1_FNV1A64: u64 = 0x727956D2816ED524;
pub const R603AG_SUB_547CA1_CODE: [u8; 244] = [
    0xA9, 0x07, 0x00, 0x00, 0x00, 0x0F, 0x85, 0xA7, 0x00, 0x00, 0x00, 0x83, 0xFA, 0x00, 0x7C, 0x3F,
    0x80, 0xFB, 0xFF, 0x74, 0x3B, 0x38, 0xFB, 0x75, 0x37, 0x53, 0x53, 0xDD, 0x04, 0x24, 0x83, 0xEA,
    0x20, 0x78, 0x13, 0xDD, 0x10, 0xDD, 0x50, 0x08, 0xDD, 0x50, 0x10, 0xDD, 0x50, 0x18, 0x8D, 0x40,
    0x20, 0x83, 0xEA, 0x20, 0x79, 0xED, 0x83, 0xC2, 0x18, 0x78, 0x0A, 0xDD, 0x10, 0x8D, 0x40, 0x08,
    0x83, 0xEA, 0x08, 0x79, 0xF6, 0xDD, 0xD8, 0x83, 0xC4, 0x08, 0x83, 0xC2, 0x08, 0x75, 0x3D, 0xC3,
    0x83, 0xEA, 0x20, 0x78, 0x1F, 0x89, 0x18, 0x89, 0x58, 0x04, 0x89, 0x58, 0x08, 0x89, 0x58, 0x0C,
    0x89, 0x58, 0x10, 0x89, 0x58, 0x14, 0x89, 0x58, 0x18, 0x89, 0x58, 0x1C, 0x8D, 0x40, 0x20, 0x83,
    0xEA, 0x20, 0x79, 0xE1, 0x83, 0xC2, 0x18, 0x78, 0x0D, 0x89, 0x18, 0x89, 0x58, 0x04, 0x8D, 0x40,
    0x08, 0x83, 0xEA, 0x08, 0x79, 0xF3, 0x83, 0xC2, 0x08, 0x75, 0x01, 0xC3, 0xF7, 0xC2, 0x04, 0x00,
    0x00, 0x00, 0x74, 0x05, 0x89, 0x18, 0x8D, 0x40, 0x04, 0xF7, 0xC2, 0x02, 0x00, 0x00, 0x00, 0x74,
    0x06, 0x66, 0x89, 0x18, 0x8D, 0x40, 0x02, 0xF7, 0xC2, 0x01, 0x00, 0x00, 0x00, 0x74, 0x02, 0x88,
    0x18, 0xC3, 0xA9, 0x01, 0x00, 0x00, 0x00, 0x74, 0x0D, 0x83, 0xFA, 0x01, 0x7C, 0x08, 0x88, 0x18,
    0x8D, 0x40, 0x01, 0x83, 0xEA, 0x01, 0xA9, 0x02, 0x00, 0x00, 0x00, 0x74, 0x0E, 0x83, 0xFA, 0x02,
    0x7C, 0x09, 0x66, 0x89, 0x18, 0x8D, 0x40, 0x02, 0x83, 0xEA, 0x02, 0xA9, 0x04, 0x00, 0x00, 0x00,
    0x74, 0x0D, 0x83, 0xFA, 0x04, 0x7C, 0x08, 0x89, 0x18, 0x8D, 0x40, 0x04, 0x83, 0xEA, 0x04, 0xE9,
    0x17, 0xFF, 0xFF, 0xFF,
];

pub const R603AG_SUB_554240_EA: u32 = 0x00554240;
pub const R603AG_SUB_554240_SIZE: usize = 160;
pub const R603AG_SUB_554240_SHA256: &str =
    "cfb6c73e8b4ec09f9b9a8f7bc48eef3b3ca250a46cf46adab23aee97c2fb0304";
pub const R603AG_SUB_554240_FNV1A64: u64 = 0x951B688D5A038305;
pub const R603AG_SUB_554240_CODE: [u8; 160] = [
    0x56, 0x57, 0x83, 0xEC, 0x04, 0x89, 0xC6, 0x89, 0x14, 0x24, 0x89, 0xDF, 0x89, 0xCA, 0xA1, 0x10,
    0x95, 0x9E, 0x00, 0x83, 0xC0, 0x1C, 0xE8, 0x75, 0x9D, 0x01, 0x00, 0x89, 0xC1, 0x85, 0xC0, 0x75,
    0x06, 0x83, 0xC4, 0x04, 0x5F, 0x5E, 0xC3, 0xA1, 0x18, 0x45, 0x5C, 0x00, 0x89, 0x41, 0x04, 0x40,
    0x8B, 0x1D, 0x10, 0x95, 0x9E, 0x00, 0xA3, 0x18, 0x45, 0x5C, 0x00, 0x8B, 0x43, 0x0C, 0xC7, 0x41,
    0x20, 0x03, 0x00, 0x00, 0x00, 0xC7, 0x41, 0x18, 0x00, 0x00, 0x00, 0x00, 0xC7, 0x41, 0x1C, 0x00,
    0x00, 0x00, 0x00, 0x01, 0xF0, 0x89, 0x51, 0x24, 0x89, 0x41, 0x0C, 0x8B, 0x04, 0x24, 0x89, 0x41,
    0x08, 0xA1, 0x98, 0x39, 0x5C, 0x00, 0x89, 0xCA, 0x89, 0x41, 0x14, 0x8D, 0x43, 0x70, 0x89, 0x79,
    0x10, 0xE8, 0x7A, 0x9C, 0x01, 0x00, 0x8B, 0x15, 0x10, 0x95, 0x9E, 0x00, 0x8B, 0x12, 0xB8, 0x14,
    0x95, 0x9E, 0x00, 0xE8, 0x08, 0x27, 0xFF, 0xFF, 0x8B, 0x41, 0x04, 0x83, 0xC4, 0x04, 0x5F, 0x5E,
    0xC3, 0x8D, 0x80, 0x00, 0x00, 0x00, 0x00, 0x8D, 0x92, 0x00, 0x00, 0x00, 0x00, 0x8D, 0x40, 0x00,
];

pub const R603AG_SUB_54CA40_EA: u32 = 0x0054CA40;
pub const R603AG_SUB_54CA40_SIZE: usize = 160;
pub const R603AG_SUB_54CA40_SHA256: &str =
    "01bf854ef0041fd620ca32e0348f6c6679f717a0664bf2a0dc50b15fae7125bd";
pub const R603AG_SUB_54CA40_FNV1A64: u64 = 0x83A9AB59B1E04089;
pub const R603AG_SUB_54CA40_CODE: [u8; 160] = [
    0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xC6, 0x8B, 0x15, 0x64, 0x68, 0x5C, 0x00, 0xBD, 0x01,
    0x00, 0x00, 0x00, 0x85, 0xD2, 0x75, 0x41, 0x85, 0xC0, 0x74, 0x45, 0x89, 0xC3, 0x8B, 0x50, 0x34,
    0xB8, 0x50, 0xD6, 0x9E, 0x00, 0xE8, 0x16, 0x40, 0x00, 0x00, 0x89, 0xC5, 0x85, 0xF6, 0x74, 0x67,
    0x85, 0xED, 0x75, 0x38, 0x83, 0x3D, 0x94, 0x39, 0x5C, 0x00, 0x00, 0x74, 0x3B, 0xB9, 0x0E, 0x00,
    0x00, 0x00, 0xBF, 0x70, 0x44, 0x5C, 0x00, 0x8B, 0x35, 0x94, 0x39, 0x5C, 0x00, 0xF3, 0xA5, 0x89,
    0xE8, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0x5B, 0xC3, 0xFF, 0x15, 0x64, 0x68, 0x5C, 0x00, 0xEB, 0xCA,
    0xB8, 0x50, 0xD6, 0x9E, 0x00, 0xE8, 0x86, 0x41, 0x00, 0x00, 0xEB, 0xC0, 0xB9, 0x0E, 0x00, 0x00,
    0x00, 0xBF, 0x70, 0x44, 0x5C, 0x00, 0xEB, 0xD5, 0xBA, 0x08, 0x00, 0x00, 0x00, 0x8B, 0x0D, 0x98,
    0x39, 0x5C, 0x00, 0x8B, 0x1D, 0x30, 0x39, 0x5C, 0x00, 0x89, 0xD0, 0xE8, 0xA0, 0x4E, 0x00, 0x00,
    0xA3, 0x94, 0x39, 0x5C, 0x00, 0xEB, 0xA6, 0xBA, 0x38, 0x00, 0x00, 0x00, 0xB8, 0x70, 0x44, 0x5C,
];

pub const R603AG_SUB_564705_EA: u32 = 0x00564705;
pub const R603AG_SUB_564705_SIZE: usize = 355;
pub const R603AG_SUB_564705_SHA256: &str =
    "5514d4bd472a4e77e42c87ae98cccfca8e7693607ed04c4fcdbfa4588cbc3c3c";
pub const R603AG_SUB_564705_FNV1A64: u64 = 0xC45D9E0BFD140630;
pub const R603AG_SUB_564705_CODE: [u8; 355] = [
    0x51, 0xA9, 0x07, 0x00, 0x00, 0x00, 0x0F, 0x85, 0x04, 0x01, 0x00, 0x00, 0x81, 0xEB, 0x80, 0x00,
    0x00, 0x00, 0x78, 0x7D, 0xDF, 0x2A, 0xDF, 0x6A, 0x20, 0xDF, 0x6A, 0x40, 0xDF, 0x6A, 0x60, 0xD9,
    0xCB, 0xDF, 0x6A, 0x10, 0xDF, 0x6A, 0x08, 0xDF, 0x6A, 0x18, 0xD9, 0xCB, 0xDF, 0x38, 0xDF, 0x78,
    0x08, 0xDF, 0x78, 0x10, 0xDF, 0x78, 0x18, 0xD9, 0xC9, 0xDF, 0x6A, 0x30, 0xDF, 0x6A, 0x28, 0xDF,
    0x6A, 0x38, 0xD9, 0xCB, 0xDF, 0x78, 0x20, 0xDF, 0x78, 0x28, 0xDF, 0x78, 0x30, 0xDF, 0x78, 0x38,
    0xDF, 0x6A, 0x50, 0xDF, 0x6A, 0x48, 0xDF, 0x6A, 0x58, 0xD9, 0xCB, 0xDF, 0x78, 0x40, 0xDF, 0x78,
    0x48, 0xDF, 0x78, 0x50, 0xDF, 0x78, 0x58, 0xDF, 0x6A, 0x70, 0xDF, 0x6A, 0x68, 0xDF, 0x6A, 0x78,
    0xD9, 0xCB, 0xDF, 0x78, 0x60, 0xDF, 0x78, 0x68, 0xDF, 0x78, 0x70, 0xDF, 0x78, 0x78, 0x81, 0xC2,
    0x80, 0x00, 0x00, 0x00, 0x05, 0x80, 0x00, 0x00, 0x00, 0x81, 0xEB, 0x80, 0x00, 0x00, 0x00, 0x79,
    0x83, 0x83, 0xC3, 0x60, 0x78, 0x25, 0xDF, 0x2A, 0xDF, 0x6A, 0x08, 0xD9, 0xC9, 0xDF, 0x38, 0xDF,
    0x78, 0x08, 0xDF, 0x6A, 0x10, 0xDF, 0x6A, 0x18, 0xD9, 0xC9, 0xDF, 0x78, 0x10, 0xDF, 0x78, 0x18,
    0x83, 0xC2, 0x20, 0x83, 0xC0, 0x20, 0x83, 0xEB, 0x20, 0x79, 0xDB, 0x83, 0xC3, 0x18, 0x78, 0x0F,
    0xDF, 0x2A, 0xDF, 0x38, 0x83, 0xC2, 0x08, 0x83, 0xC0, 0x08, 0x83, 0xEB, 0x08, 0x79, 0xF1, 0x83,
    0xC3, 0x08, 0x75, 0x02, 0x59, 0xC3, 0x83, 0xFB, 0x04, 0x72, 0x0D, 0x8B, 0x0A, 0x83, 0xC2, 0x04,
    0x89, 0x08, 0x83, 0xC0, 0x04, 0x83, 0xEB, 0x04, 0x83, 0xFB, 0x02, 0x72, 0x0F, 0x66, 0x8B, 0x0A,
    0x83, 0xC2, 0x02, 0x66, 0x89, 0x08, 0x83, 0xC0, 0x02, 0x83, 0xEB, 0x02, 0x83, 0xFB, 0x01, 0x72,
    0x0D, 0x8A, 0x0A, 0x83, 0xC2, 0x01, 0x88, 0x08, 0x83, 0xC0, 0x01, 0x83, 0xEB, 0x01, 0x59, 0xC3,
    0xA9, 0x01, 0x00, 0x00, 0x00, 0x74, 0x12, 0x83, 0xFB, 0x01, 0x7C, 0x0D, 0x8A, 0x0A, 0x83, 0xC2,
    0x01, 0x88, 0x08, 0x83, 0xC0, 0x01, 0x83, 0xEB, 0x01, 0xA9, 0x02, 0x00, 0x00, 0x00, 0x74, 0x14,
    0x83, 0xFB, 0x02, 0x7C, 0x0F, 0x66, 0x8B, 0x0A, 0x83, 0xC2, 0x02, 0x66, 0x89, 0x08, 0x83, 0xC0,
    0x02, 0x83, 0xEB, 0x02, 0xA9, 0x04, 0x00, 0x00, 0x00, 0x74, 0x12, 0x83, 0xFB, 0x04, 0x7C, 0x0D,
    0x8B, 0x0A, 0x83, 0xC2, 0x04, 0x89, 0x08, 0x83, 0xC0, 0x04, 0x83, 0xEB, 0x04, 0xE9, 0xAA, 0xFE,
    0xFF, 0xFF, 0x00,
];

pub const R603AG_SUB_574090_EA: u32 = 0x00574090;
pub const R603AG_SUB_574090_SIZE: usize = 103;
pub const R603AG_SUB_574090_SHA256: &str =
    "2ce90837b36fb8232b9e67de5f0b52df21f42cd44589e0fa41e0162b8cdfaec2";
pub const R603AG_SUB_574090_FNV1A64: u64 = 0xF2C8FAB130AC9AD7;
pub const R603AG_SUB_574090_CODE: [u8; 103] = [
    0x53, 0x52, 0x56, 0x89, 0xC3, 0x83, 0x3D, 0x50, 0xE3, 0xA1, 0x00, 0x00, 0x75, 0x33, 0x83, 0x3D,
    0x8C, 0xDA, 0x9E, 0x00, 0x00, 0x74, 0x0A, 0xB8, 0x50, 0xD6, 0x9E, 0x00, 0xE8, 0x7F, 0xCB, 0xFD,
    0xFF, 0x85, 0xDB, 0x74, 0x13, 0x8A, 0x63, 0x1E, 0x84, 0xE4, 0x74, 0x05, 0x80, 0xFC, 0xFF, 0x75,
    0x17, 0x8B, 0x73, 0x34, 0x85, 0xF6, 0x75, 0x1F, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x5E, 0x5A, 0x5B,
    0xC3, 0xE8, 0x6A, 0xFF, 0xFF, 0xFF, 0xEB, 0xC6, 0x31, 0xD2, 0x88, 0xE2, 0x89, 0xD8, 0xE8, 0x1D,
    0xFF, 0xFF, 0xFF, 0x5E, 0x5A, 0x5B, 0xC3, 0xB8, 0x50, 0xD6, 0x9E, 0x00, 0x89, 0xF2, 0xE8, 0x8D,
    0xC9, 0xFD, 0xFF, 0x5E, 0x5A, 0x5B, 0xC3,
];

pub const R603AG_SUB_551A60_EA: u32 = 0x00551A60;
pub const R603AG_SUB_551A60_SIZE: usize = 7;
pub const R603AG_SUB_551A60_SHA256: &str =
    "19ff1b64086e84ac444806b119e950e0bf715ba419502bec098c551399f12d61";
pub const R603AG_SUB_551A60_FNV1A64: u64 = 0xB0F6AA922D0DEC74;
pub const R603AG_SUB_551A60_CODE: [u8; 7] = [0xD1, 0xFB, 0xE9, 0x9D, 0x2C, 0x01, 0x00];

pub const R603AG_SUB_551A70_EA: u32 = 0x00551A70;
pub const R603AG_SUB_551A70_SIZE: usize = 7;
pub const R603AG_SUB_551A70_SHA256: &str =
    "d1f60784714eca6192d8eaff28e674b788635888e704bb8964c6bf159f58a8f1";
pub const R603AG_SUB_551A70_FNV1A64: u64 = 0x1A0FC77B9C180EB4;
pub const R603AG_SUB_551A70_CODE: [u8; 7] = [0x01, 0xDB, 0xE9, 0x8D, 0x2C, 0x01, 0x00];

pub const R603AG_SUB_551A80_EA: u32 = 0x00551A80;
pub const R603AG_SUB_551A80_SIZE: usize = 23;
pub const R603AG_SUB_551A80_SHA256: &str =
    "095b26fa047eba4e548e36107b417936f3071ee529567c938c04a4661f6a1720";
pub const R603AG_SUB_551A80_FNV1A64: u64 = 0x19AB569FBEF69A30;
pub const R603AG_SUB_551A80_CODE: [u8; 23] = [
    0x51, 0x89, 0xC1, 0x8D, 0x04, 0x9D, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD8, 0x89, 0xC3, 0x89, 0xC8,
    0xE8, 0x6F, 0x2C, 0x01, 0x00, 0x59, 0xC3,
];

pub const R603AG_SUB_551AA0_EA: u32 = 0x00551AA0;
pub const R603AG_SUB_551AA0_SIZE: usize = 8;
pub const R603AG_SUB_551AA0_SHA256: &str =
    "ae8cba7d37cdd5388493eb50bc61a79f541cb4849cd760967f51e5100f2b5bef";
pub const R603AG_SUB_551AA0_FNV1A64: u64 = 0xC47F93E8B0A1CF7D;
pub const R603AG_SUB_551AA0_CODE: [u8; 8] = [0xC1, 0xE3, 0x02, 0xE9, 0x5C, 0x2C, 0x01, 0x00];

pub const R603AG_898B30_SAVED: [u32; 7] = [
    0x402CCCCD, 0x402CCCCD, 0x402CCCCD, 0x402CCCCD, 0x402CCCCD, 0x00000000, 0x402CCCCD,
];

pub const R603AG_898B34_CURRENT: [u32; 7] = [
    0x40900000, 0x40900000, 0x40900000, 0x40900000, 0x40900000, 0x00000000, 0x402CCCCD,
];

pub const R603AG_898B2C_MODE: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

pub const R603AG_898B28_DERIVED: [u32; 7] = [
    0x40900000, 0x40900000, 0x40900000, 0x40900000, 0x40900000, 0x00000000, 0x402CCCCD,
];

pub const R603AG_853A98_WIDTH: [u32; 7] = [
    0x00000F00, 0x00000F00, 0x00000F00, 0x00000F00, 0x00000F00, 0x00000280, 0x00000F00,
];

pub const R603AG_59F8D6_SCALE_BITS: [u32; 7] = [
    0x3B19999A, 0x3B19999A, 0x3B19999A, 0x3B19999A, 0x3B19999A, 0x3B4CCCCD, 0x3B19999A,
];

pub const R603AG_853A9C_HEIGHT: [u32; 7] = [
    0x00000870, 0x00000870, 0x00000870, 0x00000870, 0x00000870, 0x000001E0, 0x00000870,
];

pub const R603AG_59F8BA_LINE_BITS: [u32; 7] = [
    0x47800000, 0x47800000, 0x47800000, 0x47800000, 0x47800000, 0x47800000, 0x47800000,
];

pub const R603AG_DERIVED_MODE1_BITS: [u32; 7] = [
    0x41100000, 0x41100000, 0x41100000, 0x41100000, 0x41100000, 0x40000000, 0x41100000,
];

pub const R603AG_9E6D54_TICK: [u32; 7] = [
    0x00000FE2, 0x00000F78, 0x00000F7A, 0x000011AF, 0x000011AF, 0x00000918, 0x00001650,
];

pub const R603AG_821558_SAVED_TICK: [u32; 7] = [
    0x0000074D, 0x00000737, 0x0000073B, 0x0000073B, 0x0000073B, 0x000008A5, 0x00000D4A,
];

pub const R603AG_9E6D54_DIFF: [u32; 7] = [
    0x00000895, 0x00000841, 0x0000083F, 0x00000A74, 0x00000A74, 0x00000073, 0x00000906,
];

pub const R603AG_853638_FLAG: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

pub const R603AG_PAIRFINAL_TICK_MS: u32 = 4066; // docs/data/pairfinal_state.json scalars.input.menu.tick_ms
pub const R603AG_PAIRFINAL_HUD_SCALE_X: f32 = 4.5; // docs/data/pairfinal_state.json scalars.hud.scale_x

pub const R603AG_547C96_SITE_COUNT: usize = 6;
pub const R603AG_547C96_SITE_VA: [u32; 6] = [
    0x00557E70, 0x00557E83, 0x005581D1, 0x005581E7, 0x0056FB8C, 0x0056FB9E,
];

pub const R603AG_547C96_SITE_VALUE: [u8; 6] = [0xFF, 0xFF, 0x00, 0xFF, 0x00, 0xFF];

pub const R603AG_547C96_SITE_LEN: [i32; 6] = [4, 6, 4, 6, 4, 6];

pub const R603AG_547C96_SITE_CALL_BYTES: [[u8; 5]; 6] = [
    [0xE8, 0x21, 0xFE, 0xFE, 0xFF],
    [0xE8, 0x0E, 0xFE, 0xFE, 0xFF],
    [0xE8, 0xC0, 0xFA, 0xFE, 0xFF],
    [0xE8, 0xAA, 0xFA, 0xFE, 0xFF],
    [0xE8, 0x05, 0x81, 0xFD, 0xFF],
    [0xE8, 0xF3, 0x80, 0xFD, 0xFF],
];

pub const R603AG_547C96_SITE_TARGETS: [u32; 6] = [
    0x00547C96, 0x00547C96, 0x00547C96, 0x00547C96, 0x00547C96, 0x00547C96,
];

pub const R603AG_POOL_9E9510: [u32; 7] = [
    0x052EE0B0, 0x0295E0B0, 0x02A0E0B0, 0x0297E0B0, 0x0295E0B0, 0x0295E0B0, 0x028DE0B0,
];

pub const R603AG_POOL_OFFSET_C: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

pub const R603AG_POOL_FREE_COUNT: [u32; 7] = [
    0x00000028, 0x00000028, 0x00000028, 0x00000028, 0x00000028, 0x00000028, 0x00000028,
];

pub const R603AG_POOL_FREE_HEAD: [u32; 7] = [
    0x052EE754, 0x0295E754, 0x02A0E754, 0x0297E754, 0x0295E754, 0x0295E754, 0x028DE754,
];

pub const R603AG_POOL_FREE_HEAD_NEXT: [u32; 7] = [
    0x052EE72C, 0x0295E72C, 0x02A0E72C, 0x0297E72C, 0x0295E72C, 0x0295E72C, 0x028DE72C,
];

pub const R603AG_POOL_FREE_TAIL: [u32; 7] = [
    0x052EE13C, 0x0295E13C, 0x02A0E13C, 0x0297E13C, 0x0295E13C, 0x0295E13C, 0x028DE13C,
];

pub const R603AG_POOL_FREE_COMPARE: [u32; 7] = [
    0x0056DDA0, 0x0056DDA0, 0x0056DDA0, 0x0056DDA0, 0x0056DDA0, 0x0056DDA0, 0x0056DDA0,
];

pub const R603AG_POOL_FREE_LOCK: [u32; 7] = [
    0x00B40EE0, 0x001F0EE0, 0x001F0EE0, 0x028F0EE0, 0x001F0EE0, 0x00A80EE0, 0x001F0EE0,
];

pub const R603AG_POOL_FREE_CHAIN_LEN: [u32; 7] = [
    0x00000028, 0x00000028, 0x00000028, 0x00000028, 0x00000028, 0x00000028, 0x00000028,
];

pub const R603AG_POOL_FREE_TAIL_NEXT: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

pub const R603AG_POOL_ACTIVE_COUNT: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

pub const R603AG_POOL_ACTIVE_HEAD: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

pub const R603AG_POOL_ACTIVE_TAIL: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

pub const R603AG_POOL_ACTIVE_COMPARE: [u32; 7] = [
    0x0056DDA0, 0x0056DDA0, 0x0056DDA0, 0x0056DDA0, 0x0056DDA0, 0x0056DDA0, 0x0056DDA0,
];

pub const R603AG_POOL_ACTIVE_LOCK: [u32; 7] = [
    0x00B40E80, 0x001F0E80, 0x001F0E80, 0x028F0E80, 0x001F0E80, 0x00A80E80, 0x001F0E80,
];

pub const R603AG_5C4518_NEXT_ID: [u32; 7] = [
    0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
];

pub const R603AG_5C3998: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

pub const R603AG_5C3930: [u32; 7] = [
    0x00000010, 0x00000010, 0x00000010, 0x00000010, 0x00000010, 0x00000010, 0x00000010,
];

pub const R603AG_5C6864_CALLBACK: [u32; 7] = [
    0x00574090, 0x00574090, 0x00574090, 0x00574090, 0x00574090, 0x00574090, 0x00574090,
];

pub const R603AG_5C3994_SLOT: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

pub const R603AG_FINAL_5C3998: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

pub const R603AG_FINAL_5C3930: [u32; 7] = [
    0x00000010, 0x00000010, 0x00000010, 0x00000010, 0x00000010, 0x00000010, 0x00000010,
];

pub const R603AG_5C44A8_U8_1E: [u8; 7] = [
    0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
];

pub const R603AG_5C44A8_U32_34: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

pub const R603AG_A1E350: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

pub const R603AG_9EDA8C: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

pub const R603AG_9E7FDC: [u32; 7] = [
    0x71291CB0, 0x734E2420, 0x734E2420, 0x734E2420, 0x734E2420, 0x73201A20, 0x73201A20,
];

pub const R603AG_9E7FF4: [u32; 7] = [
    0x712916E0, 0x734E1E40, 0x734E1E40, 0x734E1E40, 0x734E1E40, 0x73201450, 0x73201450,
];

pub const R603AG_661984: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

pub const R603AG_5C4470_BUF: [[u8; 56]; 7] = [
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10, 0x78,
        0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x30, 0x08, 0x2E, 0x05, 0x00, 0x00, 0x00, 0x00,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10, 0x78,
        0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x30, 0x08, 0x95, 0x02, 0x00, 0x00, 0x00, 0x00,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10, 0x78,
        0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x30, 0x08, 0xA0, 0x02, 0x00, 0x00, 0x00, 0x00,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10, 0x78,
        0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x30, 0x08, 0x97, 0x02, 0x00, 0x00, 0x00, 0x00,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10, 0x78,
        0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x30, 0x08, 0x95, 0x02, 0x00, 0x00, 0x00, 0x00,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10, 0x78,
        0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x30, 0x08, 0x95, 0x02, 0x00, 0x00, 0x00, 0x00,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10, 0x78,
        0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x30, 0x08, 0x8D, 0x02, 0x00, 0x00, 0x00, 0x00,
    ],
];

pub const R603AG_5C44A8_SRC: [[u8; 56]; 7] = [
    [
        0x44, 0x4E, 0x49, 0x57, 0x80, 0x02, 0x00, 0x00, 0xE0, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x80, 0x02, 0x00, 0x00, 0xE0, 0x01, 0x00, 0x00, 0x10, 0x78,
        0x01, 0x00, 0x20, 0x60, 0x3C, 0x0E, 0x00, 0x00, 0x00, 0x00, 0x00, 0x05, 0x00, 0x00, 0xA8,
        0x00, 0x2E, 0x05, 0x30, 0x08, 0x2E, 0x05, 0x00, 0x00, 0x00, 0x00,
    ],
    [
        0x44, 0x4E, 0x49, 0x57, 0x80, 0x02, 0x00, 0x00, 0xE0, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x80, 0x02, 0x00, 0x00, 0xE0, 0x01, 0x00, 0x00, 0x10, 0x78,
        0x01, 0x00, 0x20, 0x00, 0xE3, 0x0B, 0x00, 0x00, 0x00, 0x00, 0x00, 0x05, 0x00, 0x00, 0xA8,
        0x00, 0x95, 0x02, 0x30, 0x08, 0x95, 0x02, 0x00, 0x00, 0x00, 0x00,
    ],
    [
        0x44, 0x4E, 0x49, 0x57, 0x80, 0x02, 0x00, 0x00, 0xE0, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x80, 0x02, 0x00, 0x00, 0xE0, 0x01, 0x00, 0x00, 0x10, 0x78,
        0x01, 0x00, 0x20, 0x80, 0xDF, 0x0B, 0x00, 0x00, 0x00, 0x00, 0x00, 0x05, 0x00, 0x00, 0xA8,
        0x00, 0xA0, 0x02, 0x30, 0x08, 0xA0, 0x02, 0x00, 0x00, 0x00, 0x00,
    ],
    [
        0x44, 0x4E, 0x49, 0x57, 0x80, 0x02, 0x00, 0x00, 0xE0, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x80, 0x02, 0x00, 0x00, 0xE0, 0x01, 0x00, 0x00, 0x10, 0x78,
        0x01, 0x00, 0x20, 0xA0, 0xE6, 0x0B, 0x00, 0x00, 0x00, 0x00, 0x00, 0x05, 0x00, 0x00, 0xA8,
        0x00, 0x97, 0x02, 0x30, 0x08, 0x97, 0x02, 0x00, 0x00, 0x00, 0x00,
    ],
    [
        0x44, 0x4E, 0x49, 0x57, 0x80, 0x02, 0x00, 0x00, 0xE0, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x80, 0x02, 0x00, 0x00, 0xE0, 0x01, 0x00, 0x00, 0x10, 0x78,
        0x01, 0x00, 0x20, 0x10, 0xDE, 0x0B, 0x00, 0x00, 0x00, 0x00, 0x00, 0x05, 0x00, 0x00, 0xA8,
        0x00, 0x95, 0x02, 0x30, 0x08, 0x95, 0x02, 0x00, 0x00, 0x00, 0x00,
    ],
    [
        0x44, 0x4E, 0x49, 0x57, 0x80, 0x02, 0x00, 0x00, 0xE0, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x80, 0x02, 0x00, 0x00, 0xE0, 0x01, 0x00, 0x00, 0x10, 0x78,
        0x01, 0x00, 0x20, 0xE0, 0x54, 0x07, 0x00, 0x00, 0x00, 0x00, 0x00, 0x05, 0x00, 0x00, 0xA8,
        0x00, 0x95, 0x02, 0x30, 0x08, 0x95, 0x02, 0x00, 0x00, 0x00, 0x00,
    ],
    [
        0x44, 0x4E, 0x49, 0x57, 0x80, 0x02, 0x00, 0x00, 0xE0, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x80, 0x02, 0x00, 0x00, 0xE0, 0x01, 0x00, 0x00, 0x10, 0x78,
        0x01, 0x00, 0x20, 0x00, 0xBA, 0x0B, 0x00, 0x00, 0x00, 0x00, 0x00, 0x05, 0x00, 0x00, 0xA8,
        0x00, 0x8D, 0x02, 0x30, 0x08, 0x8D, 0x02, 0x00, 0x00, 0x00, 0x00,
    ],
];

pub const R603AG_564704_BYTE: u8 = 0x92;

pub const R603AG_DUMP_COUNT: usize = 7;

// ---------------------------------------------------------------------------
// 52F9A0 / 52F9B0 / 52F950: text-scale save / restore state machine
// ---------------------------------------------------------------------------

/// The four globals touched by `sub_52F9A0` / `sub_52F9B0` -> `sub_52F950`.
/// `saved_898b30` is the pushed argument of 52F9B0, `current_898b34` is the
/// running value, `mode_898b2c` selects the width-derived scale and
/// `derived_898b28` is the scale used by the glyph-quad emitter at 52F420.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R603agTextScale {
    pub saved_898b30: u32,
    pub current_898b34: u32,
    pub mode_898b2c: u32,
    pub derived_898b28: u32,
}

/// `sub_52F9A0` @ 0x0052F9A0: `dword_898B30 = dword_898B34; return dword_898B34;`.
pub fn r603ag_52f9a0(st: &mut R603agTextScale) -> u32 {
    st.saved_898b30 = st.current_898b34;
    st.current_898b34
}

/// `sub_52F950` @ 0x0052F950 (the callee of 52F9B0).  It returns the old
/// current value as an x87 float (52F9B0 immediately `fstp st(0)` discards it),
/// stores `a1` into `dword_898B34`, then computes `flt_898B28`:
/// - `dword_898B2C != 0`: `(f32)((f64)(i32)dword_853A98 * (f64)f32(59F8D6))`
///   (`fild dword` / `fmul dword` / `fstp dword`, exact f32 rounding);
/// - otherwise the bit pattern of `a1` is stored verbatim.
pub fn r603ag_52f950(st: &mut R603agTextScale, width_853a98: i32, scale_59f8d6_bits: u32) -> f32 {
    let old = f32::from_bits(st.current_898b34);
    let a1 = st.saved_898b30;
    st.current_898b34 = a1;
    if st.mode_898b2c != 0 {
        let v = ((width_853a98 as f64) * f64::from(f32::from_bits(scale_59f8d6_bits))) as f32;
        st.derived_898b28 = v.to_bits();
    } else {
        st.derived_898b28 = a1;
    }
    old
}

/// `sub_52F9B0` @ 0x0052F9B0: `push dword_898B30; call sub_52F950; fstp st(0)`.
pub fn r603ag_52f9b0(st: &mut R603agTextScale, width_853a98: i32, scale_59f8d6_bits: u32) -> f32 {
    r603ag_52f950(st, width_853a98, scale_59f8d6_bits)
}

// ---------------------------------------------------------------------------
// 4E95F0: last-tick copy used by the 5120 ms splash timer at 4E9610
// ---------------------------------------------------------------------------

/// `sub_4E95F0` @ 0x004E95F0: `dword_821558 = dword_9E6D54; return dword_9E6D54;`.
pub fn r603ag_4e95f0(copy_821558: &mut u32, value_9e6d54: u32) -> u32 {
    *copy_821558 = value_9e6d54;
    value_9e6d54
}

/// The only reader of 821558, `sub_4E9610`: `dword_9E6D54 - dword_821558 >= 5120`.
pub fn r603ag_4e9610_elapsed(tick_9e6d54: u32, saved_821558: u32) -> bool {
    tick_9e6d54.wrapping_sub(saved_821558) >= 5120
}

// ---------------------------------------------------------------------------
// 517490: bool flag getter
// ---------------------------------------------------------------------------

/// `sub_517490` @ 0x00517490: `return dword_853638;`.
/// `sub_518CD0` writes 1, `sub_518750` writes 0.
pub fn r603ag_517490(flag_853638: u32) -> u32 {
    flag_853638
}

// ---------------------------------------------------------------------------
// 547C96: fill-byte broadcast wrapper, falls through into the 547CA1 memset
// ---------------------------------------------------------------------------

/// First 11 bytes of 547C96: `mov bh,bl; push eax; mov eax,ebx; shl eax,16;
/// or ebx,eax; pop eax`, which makes all four bytes of EBX equal to BL.
pub fn r603ag_547c96_broadcast(bl: u8) -> u32 {
    let mut ebx = u32::from(bl) | (u32::from(bl) << 8);
    let eax = ebx << 16;
    ebx |= eax;
    ebx
}

/// `sub_547CA1` @ 0x00547CA1: x86 memset body (EAX=dst, EDX=count, BL=fill).
/// A negative count returns immediately; otherwise exactly `count` bytes are
/// filled and the advanced pointer (count) is returned.
pub fn r603ag_547ca1_fill(dst: &mut [u8], count: i32, value: u8) -> usize {
    if count < 0 {
        return 0;
    }
    let n = (count as usize).min(dst.len());
    dst[..n].fill(value);
    n
}

/// `sub_547C96` @ 0x00547C96: broadcast BL into all of EBX, then fall through
/// to 547CA1 (EAX=dst, EDX=count, EBX=fill broadcast).
pub fn r603ag_547c96_fill(dst: &mut [u8], count: i32, value: u8) -> usize {
    let broadcast = r603ag_547c96_broadcast(value);
    debug_assert_eq!(broadcast & 0xFF, u32::from(value));
    r603ag_547ca1_fill(dst, count, value)
}

// ---------------------------------------------------------------------------
// 564704: 1-byte xchg edx,eax then fall-through into 564705 qword copy
// ---------------------------------------------------------------------------

/// `sub_564704` @ 0x00564704 is a single byte `0x92` (`xchg edx,eax`) that
/// falls through into `sub_564705`.  Callers hold src in EAX, dst in EDX and
/// byte count in EBX, so after the xchg 564705 sees EAX=dst, EDX=src.
///
/// 564705's `fild qword [edx]` / `fistp qword [eax]` pair goes through the
/// 80-bit x87 extended format, whose 64-bit significand is exact for every
/// i64, hence the round-trip is bit-exact and the routine is a memcpy.
pub fn r603ag_564704_memcpy(dst: &mut [u8], src: &[u8], count: i32) -> usize {
    if count < 0 {
        return 0;
    }
    let n = (count as usize).min(dst.len()).min(src.len());
    dst[..n].copy_from_slice(&src[..n]);
    n
}

/// Byte-count scaling of the four 4-caller wrappers that jump to 564704.
pub fn r603ag_551a60_len(count: i32) -> i32 {
    count >> 1
}
pub fn r603ag_551a70_len(count: i32) -> i32 {
    count.wrapping_add(count)
}
pub fn r603ag_551a80_len(count: i32) -> i32 {
    count.wrapping_mul(3)
}
pub fn r603ag_551aa0_len(count: i32) -> i32 {
    count.wrapping_shl(2)
}

// ---------------------------------------------------------------------------
// 5542E0 -> 554240: pool allocation, record fill, active-list insert
// ---------------------------------------------------------------------------

/// One pool root at `[9E9510]+0x1C` (free) / `[9E9510]+0x70` (active).  The
/// dump-observed fields are the count, head, tail, compare (0x56DDA0) and lock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R603agPoolRoot {
    pub count: u32,
    pub head: u32,
    pub tail: u32,
    pub compare: u32,
    pub lock: u32,
}

/// `sub_56DFD0`: pop the head of the 28-byte list root.  Returns `None` when
/// the count is zero or the head is NULL.  `node_next` is `*head` (the next
/// free node), which the caller read before the pop zeroes `*head`.
pub fn r603ag_56dfd0_pop(free_count: &mut u32, free_head: &mut u32, node_next: u32) -> Option<u32> {
    if *free_count == 0 || *free_head == 0 {
        return None;
    }
    let node = *free_head;
    *free_head = node_next;
    *free_count -= 1;
    Some(node)
}

/// The 10 dwords written by `sub_554240` into the node returned by 56DFD0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R603ag554240Node {
    pub w00_next: u32,
    pub w01_id: u32,
    pub w02_a2: u32,
    pub w03_a1_plus_pool_offset: u32,
    pub w04_a3: u32,
    pub w05_5c3998: u32,
    pub w06: u32,
    pub w07: u32,
    pub w08_kind: u32,
    pub w09_a4: u32,
}

/// `sub_554240` after 56DFD0 returned a node: `node[1]=dword_5C4518++`,
/// `node[8]=3`, `node[6]=node[7]=0`, `node[9]=a4`, `node[3]=a1+dword_9E9510[3]`,
/// `node[2]=a2`, `node[5]=dword_5C3998`, `node[4]=a3`.
pub fn r603ag_554240_fill(
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    next_id_5c4518: u32,
    pool_offset_c: u32,
    dword_5c3998: u32,
) -> (R603ag554240Node, u32) {
    let node = R603ag554240Node {
        w00_next: 0,
        w01_id: next_id_5c4518,
        w02_a2: a2,
        w03_a1_plus_pool_offset: a1.wrapping_add(pool_offset_c),
        w04_a3: a3,
        w05_5c3998: dword_5c3998,
        w06: 0,
        w07: 0,
        w08_kind: 3,
        w09_a4: a4,
    };
    (node, next_id_5c4518.wrapping_add(1))
}

/// `sub_56DF30`: insert `node` at the front of the list root.  Returns the
/// node's new `+0` next pointer (the old head); sets the tail when the list
/// was empty.
pub fn r603ag_56df30_insert_active(
    active_count: &mut u32,
    active_head: &mut u32,
    active_tail: &mut u32,
    node: u32,
    old_head: u32,
) -> u32 {
    *active_head = node;
    *active_count += 1;
    if old_head == 0 {
        *active_tail = node;
    }
    old_head
}

/// `sub_5542E0` @ 0x005542E0: `push ecx; xor ecx,ecx; call 554240; pop ecx; ret`.
/// It forwards EAX/EDX/EBX unchanged and sets the 4th argument (ECX) to zero.
pub fn r603ag_5542e0(
    a1: u32,
    a2: u32,
    a3: u32,
    mut call: impl FnMut(u32, u32, u32, u32) -> i32,
) -> i32 {
    call(a1, a2, a3, 0)
}

// ---------------------------------------------------------------------------
// 54CA10 -> 54CA40: non-null finalize of the 56-byte 5C44A8 descriptor
// ---------------------------------------------------------------------------

pub const R603AG_54CA10_A1: u32 = 0x005C_44A8;

/// `sub_54CA10` @ 0x0054CA10: `mov eax,0x5C44A8; jmp 54CA40`.  ECX is passed
/// through untouched (54CA40 only uses it in the 5C6864==0 non-null branch).
pub fn r603ag_54ca10_tail(ecx: u32) -> (u32, u32) {
    (R603AG_54CA10_A1, ecx)
}

/// `sub_54CA30` (the a1=NULL sibling, verified in round 595) -> `sub_54CA40`
/// with a1=NULL: zero 0x38 bytes at 5C4470, then copy the three bytes at
/// src+0x1C..0x1F and the dword at src+0x30..0x34.
pub fn r603ag_54ca30_null_finalize(src: &[u8; 56]) -> [u8; 56] {
    let mut dst = [0u8; 56];
    dst[0x1C..0x1F].copy_from_slice(&src[0x1C..0x1F]);
    dst[0x30..0x34].copy_from_slice(&src[0x30..0x34]);
    dst
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R603ag54ca10Outcome {
    /// `5C6864` callback returned non-zero: 54CA40 returns it, but still copies
    /// the 56-byte source (v2 stays a1) into 5C4470.
    Returned(i32),
    /// Callback returned 0 and slot `5C3994` was non-zero: copy 56 bytes.
    CopiedFromSlot(u32),
    /// Callback returned 0 and `5C3994 == 0`: 54CA40 would allocate first.
    NeedsAllocation,
}

/// `sub_54CA40` non-null path after the `5C6864 != 0` callback has run.
pub fn r603ag_54ca40_nonnull(
    callback_ret: i32,
    slot_5c3994: u32,
    src: &[u8; 56],
    dst: &mut [u8; 56],
) -> R603ag54ca10Outcome {
    if callback_ret != 0 {
        // fix Round642: the callback result is returned but the 56-byte copy
        // from a1 still happens (was wrongly modelled as an early return).
        dst.copy_from_slice(src);
        return R603ag54ca10Outcome::Returned(callback_ret);
    }
    if slot_5c3994 != 0 {
        dst.copy_from_slice(src);
        return R603ag54ca10Outcome::CopiedFromSlot(slot_5c3994);
    }
    R603ag54ca10Outcome::NeedsAllocation
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sha_hex(s: &str) {
        assert_eq!(s.len(), 64);
        assert!(s.bytes().all(|b| b.is_ascii_hexdigit()));
    }

    #[test]
    fn r603ag_code_pins_match_all_seven_dumps() {
        assert_eq!(R603AG_SUB_52F9B0_CODE.len(), 18);
        assert_eq!(R603AG_SUB_4E95F0_CODE.len(), 15);
        assert_eq!(R603AG_SUB_52F9A0_CODE.len(), 15);
        assert_eq!(R603AG_SUB_547C96_CODE.len(), 11);
        assert_eq!(R603AG_SUB_517490_CODE.len(), 10);
        assert_eq!(R603AG_SUB_5542E0_CODE.len(), 10);
        assert_eq!(R603AG_SUB_54CA10_CODE.len(), 7);
        assert_eq!(R603AG_SUB_564704_CODE.len(), 1);
        assert_eq!(
            r603ag_fnv1a64(&R603AG_SUB_52F9B0_CODE),
            R603AG_SUB_52F9B0_FNV1A64
        );
        assert_eq!(
            r603ag_fnv1a64(&R603AG_SUB_4E95F0_CODE),
            R603AG_SUB_4E95F0_FNV1A64
        );
        assert_eq!(
            r603ag_fnv1a64(&R603AG_SUB_52F9A0_CODE),
            R603AG_SUB_52F9A0_FNV1A64
        );
        assert_eq!(
            r603ag_fnv1a64(&R603AG_SUB_547C96_CODE),
            R603AG_SUB_547C96_FNV1A64
        );
        assert_eq!(
            r603ag_fnv1a64(&R603AG_SUB_517490_CODE),
            R603AG_SUB_517490_FNV1A64
        );
        assert_eq!(
            r603ag_fnv1a64(&R603AG_SUB_5542E0_CODE),
            R603AG_SUB_5542E0_FNV1A64
        );
        assert_eq!(
            r603ag_fnv1a64(&R603AG_SUB_54CA10_CODE),
            R603AG_SUB_54CA10_FNV1A64
        );
        assert_eq!(
            r603ag_fnv1a64(&R603AG_SUB_564704_CODE),
            R603AG_SUB_564704_FNV1A64
        );
        assert_eq!(
            r603ag_fnv1a64(&R603AG_SUB_52F950_CODE),
            R603AG_SUB_52F950_FNV1A64
        );
        assert_eq!(
            r603ag_fnv1a64(&R603AG_SUB_547CA1_CODE),
            R603AG_SUB_547CA1_FNV1A64
        );
        assert_eq!(
            r603ag_fnv1a64(&R603AG_SUB_554240_CODE),
            R603AG_SUB_554240_FNV1A64
        );
        assert_eq!(
            r603ag_fnv1a64(&R603AG_SUB_54CA40_CODE),
            R603AG_SUB_54CA40_FNV1A64
        );
        assert_eq!(
            r603ag_fnv1a64(&R603AG_SUB_564705_CODE),
            R603AG_SUB_564705_FNV1A64
        );
        for s in [
            R603AG_SUB_52F9B0_SHA256,
            R603AG_SUB_4E95F0_SHA256,
            R603AG_SUB_52F9A0_SHA256,
            R603AG_SUB_547C96_SHA256,
            R603AG_SUB_517490_SHA256,
            R603AG_SUB_5542E0_SHA256,
            R603AG_SUB_54CA10_SHA256,
            R603AG_SUB_564704_SHA256,
            R603AG_SUB_52F950_SHA256,
            R603AG_SUB_547CA1_SHA256,
            R603AG_SUB_554240_SHA256,
            R603AG_SUB_54CA40_SHA256,
            R603AG_SUB_564705_SHA256,
        ] {
            sha_hex(s);
        }
        // operands decoded from the dump code bytes
        assert_eq!(
            &R603AG_SUB_52F9B0_CODE[3..9],
            &[0xFF, 0x35, 0x30, 0x8B, 0x89, 0x00]
        );
        assert_eq!(
            &R603AG_SUB_4E95F0_CODE[3..13],
            &[0xA1, 0x54, 0x6D, 0x9E, 0x00, 0xA3, 0x58, 0x15, 0x82, 0x00]
        );
        assert_eq!(
            &R603AG_SUB_52F9A0_CODE[3..13],
            &[0xA1, 0x34, 0x8B, 0x89, 0x00, 0xA3, 0x30, 0x8B, 0x89, 0x00]
        );
        assert_eq!(
            &R603AG_SUB_517490_CODE[3..8],
            &[0xA1, 0x38, 0x36, 0x85, 0x00]
        );
        assert_eq!(R603AG_SUB_564704_CODE, [0x92]);
    }

    #[test]
    fn r603ag_text_scale_save_restore_matches_dump_state() {
        assert_eq!(R603AG_898B2C_MODE, [0u32; R603AG_DUMP_COUNT]);
        assert_eq!(R603AG_898B28_DERIVED, R603AG_898B34_CURRENT);
        assert_eq!(
            R603AG_898B30_SAVED,
            [0x402CCCCD, 0x402CCCCD, 0x402CCCCD, 0x402CCCCD, 0x402CCCCD, 0, 0x402CCCCD]
        );
        assert_eq!(
            R603AG_898B34_CURRENT,
            [0x40900000, 0x40900000, 0x40900000, 0x40900000, 0x40900000, 0, 0x402CCCCD]
        );
        assert_eq!(
            R603AG_853A98_WIDTH,
            [3840, 3840, 3840, 3840, 3840, 640, 3840]
        );
        assert_eq!(
            R603AG_59F8D6_SCALE_BITS,
            [0x3B19999A, 0x3B19999A, 0x3B19999A, 0x3B19999A, 0x3B19999A, 0x3B4CCCCD, 0x3B19999A]
        );
        // pairfinal_state.json: scalars.hud.scale_x == 4.5 == f32 bits 0x40900000
        assert_eq!(
            f32::from_bits(R603AG_898B34_CURRENT[0]),
            R603AG_PAIRFINAL_HUD_SCALE_X
        );
        assert_eq!(R603AG_PAIRFINAL_HUD_SCALE_X.to_bits(), 0x40900000);
        for i in 0..R603AG_DUMP_COUNT {
            let mut st = R603agTextScale {
                saved_898b30: R603AG_898B30_SAVED[i],
                current_898b34: R603AG_898B34_CURRENT[i],
                mode_898b2c: R603AG_898B2C_MODE[i],
                derived_898b28: R603AG_898B28_DERIVED[i],
            };
            // observed mode==0 state has derived == current bit-exactly
            assert_eq!(st.derived_898b28, st.current_898b34);
            // 52F9B0 -> 52F950: old current returned, current := saved, derived := saved
            let old = r603ag_52f9b0(
                &mut st,
                R603AG_853A98_WIDTH[i] as i32,
                R603AG_59F8D6_SCALE_BITS[i],
            );
            assert_eq!(old.to_bits(), R603AG_898B34_CURRENT[i]);
            assert_eq!(st.current_898b34, R603AG_898B30_SAVED[i]);
            assert_eq!(st.derived_898b28, R603AG_898B30_SAVED[i]);
            // 52F9A0: saved := current, returns current
            let ret = r603ag_52f9a0(&mut st);
            assert_eq!(ret, st.current_898b34);
            assert_eq!(st.saved_898b30, st.current_898b34);
            // mode!=0 branch is not present in any dump; exercise it with the
            // dump's own width and scale constant and compare to the Python
            // f32 product computed from the same dump bytes.
            let mut st1 = R603agTextScale {
                saved_898b30: R603AG_898B30_SAVED[i],
                current_898b34: R603AG_898B34_CURRENT[i],
                mode_898b2c: 1,
                derived_898b28: 0,
            };
            let _ = r603ag_52f950(
                &mut st1,
                R603AG_853A98_WIDTH[i] as i32,
                R603AG_59F8D6_SCALE_BITS[i],
            );
            assert_eq!(st1.derived_898b28, R603AG_DERIVED_MODE1_BITS[i]);
        }
        assert_eq!(
            R603AG_DERIVED_MODE1_BITS,
            [0x41100000, 0x41100000, 0x41100000, 0x41100000, 0x41100000, 0x40000000, 0x41100000]
        );
        // pause dump is a post-restore state: saved == current == derived == 2.7
        assert_eq!(R603AG_898B30_SAVED[6], 0x402CCCCD);
        assert_eq!(R603AG_898B34_CURRENT[6], 0x402CCCCD);
        assert_eq!(R603AG_898B28_DERIVED[6], 0x402CCCCD);
        assert_eq!(f32::from_bits(0x402CCCCD), 2.7_f32);
        assert_eq!(2.7_f32.to_bits(), 0x402CCCCD);
        // dialog dump has the all-zero state
        assert_eq!(
            (
                R603AG_898B30_SAVED[5],
                R603AG_898B34_CURRENT[5],
                R603AG_898B28_DERIVED[5]
            ),
            (0, 0, 0)
        );
    }

    /// Round 639: the five race dumps are in the pre-restore state
    /// (saved 0x402CCCCD, current/derived 0x40900000) while pause is the
    /// observed post-restore fixed point (all three 0x402CCCCD).  Applying
    /// the dumped 52F9B0/52F950 model to each race state produces exactly
    /// pause's current/derived bit patterns; dialog's all-zero state is also
    /// a fixed point.  (mode!=0 remains synthetic-only.)
    #[test]
    fn r603ag_52f9b0_restores_race_states_to_pause_post_state() {
        for d in 0..5 {
            assert_eq!(R603AG_898B2C_MODE[d], 0);
            assert_eq!(R603AG_898B30_SAVED[d], 0x402C_CCCD);
            assert_eq!(R603AG_898B34_CURRENT[d], 0x4090_0000);
            let mut st = R603agTextScale {
                saved_898b30: R603AG_898B30_SAVED[d],
                current_898b34: R603AG_898B34_CURRENT[d],
                mode_898b2c: R603AG_898B2C_MODE[d],
                derived_898b28: R603AG_898B28_DERIVED[d],
            };
            let old = r603ag_52f9b0(
                &mut st,
                R603AG_853A98_WIDTH[d] as i32,
                R603AG_59F8D6_SCALE_BITS[d],
            );
            assert_eq!(old.to_bits(), 0x4090_0000);
            assert_eq!(st.current_898b34, R603AG_898B34_CURRENT[6]);
            assert_eq!(st.derived_898b28, R603AG_898B28_DERIVED[6]);
            assert_eq!(
                (st.current_898b34, st.derived_898b28),
                (0x402C_CCCD, 0x402C_CCCD)
            );
        }
        // pause is the fixed point of the same mode-0 restore
        let mut pause = R603agTextScale {
            saved_898b30: R603AG_898B30_SAVED[6],
            current_898b34: R603AG_898B34_CURRENT[6],
            mode_898b2c: R603AG_898B2C_MODE[6],
            derived_898b28: R603AG_898B28_DERIVED[6],
        };
        let _ = r603ag_52f9b0(&mut pause, 3840, R603AG_59F8D6_SCALE_BITS[6]);
        assert_eq!(
            (
                pause.saved_898b30,
                pause.current_898b34,
                pause.derived_898b28
            ),
            (0x402C_CCCD, 0x402C_CCCD, 0x402C_CCCD)
        );
        // dialog: all-zero input stays all-zero (mode 0)
        let mut dialog = R603agTextScale {
            saved_898b30: R603AG_898B30_SAVED[5],
            current_898b34: R603AG_898B34_CURRENT[5],
            mode_898b2c: R603AG_898B2C_MODE[5],
            derived_898b28: R603AG_898B28_DERIVED[5],
        };
        let _ = r603ag_52f9b0(&mut dialog, 640, R603AG_59F8D6_SCALE_BITS[5]);
        assert_eq!(
            (
                dialog.saved_898b30,
                dialog.current_898b34,
                dialog.derived_898b28
            ),
            (0, 0, 0)
        );
    }

    #[test]
    fn r603ag_4e95f0_tick_copy_and_5120_gate_match_dump() {
        assert_eq!(
            R603AG_9E6D54_TICK,
            [4066, 3960, 3962, 4527, 4527, 2328, 5712]
        );
        assert_eq!(
            R603AG_821558_SAVED_TICK,
            [1869, 1847, 1851, 1851, 1851, 2213, 3402]
        );
        assert_eq!(
            R603AG_9E6D54_DIFF,
            [2197, 2113, 2111, 2676, 2676, 115, 2310]
        );
        // pairfinal_state.json scalars.input.menu.tick_ms == 4066 == dword_9E6D54
        assert_eq!(R603AG_9E6D54_TICK[0], R603AG_PAIRFINAL_TICK_MS);
        for i in 0..R603AG_DUMP_COUNT {
            assert_eq!(
                R603AG_9E6D54_TICK[i].wrapping_sub(R603AG_821558_SAVED_TICK[i]),
                R603AG_9E6D54_DIFF[i]
            );
            assert!(R603AG_9E6D54_DIFF[i] > 0);
            assert!(R603AG_9E6D54_DIFF[i] < 5120);
            assert!(!r603ag_4e9610_elapsed(
                R603AG_9E6D54_TICK[i],
                R603AG_821558_SAVED_TICK[i]
            ));
            let mut copy = R603AG_821558_SAVED_TICK[i];
            let ret = r603ag_4e95f0(&mut copy, R603AG_9E6D54_TICK[i]);
            assert_eq!(ret, R603AG_9E6D54_TICK[i]);
            assert_eq!(copy, R603AG_9E6D54_TICK[i]);
        }
        assert!(!r603ag_4e9610_elapsed(5119, 0));
        assert!(r603ag_4e9610_elapsed(5120, 0));
    }

    #[test]
    fn r603ag_517490_flag_reads_zero_in_all_dumps() {
        assert_eq!(R603AG_853638_FLAG, [0u32; R603AG_DUMP_COUNT]);
        for i in 0..R603AG_DUMP_COUNT {
            assert_eq!(r603ag_517490(R603AG_853638_FLAG[i]), 0);
        }
        assert_eq!(r603ag_517490(1), 1);
    }

    #[test]
    fn r603ag_547c96_broadcast_and_memset_sites_match_dump() {
        assert_eq!(
            R603AG_SUB_547C96_CODE,
            [0x88, 0xDF, 0x50, 0x89, 0xD8, 0xC1, 0xE0, 0x10, 0x09, 0xC3, 0x58]
        );
        for bl in [0u8, 1, 0x11, 0x7F, 0xCC, 0xFF] {
            let b = r603ag_547c96_broadcast(bl);
            assert_eq!(b, u32::from_le_bytes([bl; 4]));
            assert_eq!((b & 0xFF) as u8, bl);
            assert_eq!(((b >> 8) & 0xFF) as u8, bl);
            assert_eq!(((b >> 16) & 0xFF) as u8, bl);
            assert_eq!((b >> 24) as u8, bl);
        }
        assert_eq!(R603AG_547C96_SITE_TARGETS, [0x00547C96; 6]);
        assert_eq!(
            R603AG_547C96_SITE_VALUE,
            [0xFF, 0xFF, 0x00, 0xFF, 0x00, 0xFF]
        );
        assert_eq!(R603AG_547C96_SITE_LEN, [4, 6, 4, 6, 4, 6]);
        for i in 0..R603AG_547C96_SITE_COUNT {
            let bytes = R603AG_547C96_SITE_CALL_BYTES[i];
            assert_eq!(bytes[0], 0xE8);
            let rel = i32::from_le_bytes([bytes[1], bytes[2], bytes[3], bytes[4]]);
            assert_eq!(
                R603AG_547C96_SITE_VA[i]
                    .wrapping_add(5)
                    .wrapping_add(rel as u32),
                R603AG_547C96_SITE_TARGETS[i]
            );
            let len = R603AG_547C96_SITE_LEN[i];
            let val = R603AG_547C96_SITE_VALUE[i];
            let mut buf = [0xA5u8; 32];
            let got = r603ag_547c96_fill(&mut buf, len, val);
            assert_eq!(got, len as usize);
            assert!(buf[..got].iter().all(|&x| x == val));
            assert!(buf[got..].iter().all(|&x| x == 0xA5));
        }
        // Fill value 0x44 comes from the first byte of the dumped 5C44A8
        // descriptor ("DINW" = 0x57494E44, low byte 0x44).
        for i in 0..R603AG_DUMP_COUNT {
            let src = R603AG_5C44A8_SRC[i];
            assert_eq!(
                u32::from_le_bytes([src[0], src[1], src[2], src[3]]),
                0x57494E44
            );
            let mut dst = [0u8; 56];
            let n = r603ag_547c96_fill(&mut dst, 56, src[0]);
            assert_eq!(n, 56);
            assert!(dst.iter().all(|&x| x == 0x44));
        }
        // negative count is a no-op in the memset body
        let mut guard = [0x5Au8; 8];
        assert_eq!(r603ag_547c96_fill(&mut guard, -3, 0x11), 0);
        assert_eq!(guard, [0x5Au8; 8]);
    }

    #[test]
    fn r603ag_564704_xchg_fallthrough_memcpy_matches_dump_bytes() {
        assert_eq!(R603AG_SUB_564704_CODE, [0x92]);
        assert_eq!(R603AG_SUB_564705_CODE[0], 0x51);
        assert_eq!(
            &R603AG_SUB_564705_CODE[..10],
            &[0x51, 0xA9, 0x07, 0x00, 0x00, 0x00, 0x0F, 0x85, 0x04, 0x01]
        );
        // wrapper -> 564704 tail targets and length scaling decoded from dump code
        let rel60 = i32::from_le_bytes([
            R603AG_SUB_551A60_CODE[3],
            R603AG_SUB_551A60_CODE[4],
            R603AG_SUB_551A60_CODE[5],
            R603AG_SUB_551A60_CODE[6],
        ]);
        assert_eq!(
            0x0055_1A60u32.wrapping_add(7).wrapping_add(rel60 as u32),
            0x0056_4704
        );
        assert_eq!(&R603AG_SUB_551A60_CODE[..3], &[0xD1, 0xFB, 0xE9]);
        let rel70 = i32::from_le_bytes([
            R603AG_SUB_551A70_CODE[3],
            R603AG_SUB_551A70_CODE[4],
            R603AG_SUB_551A70_CODE[5],
            R603AG_SUB_551A70_CODE[6],
        ]);
        assert_eq!(
            0x0055_1A70u32.wrapping_add(7).wrapping_add(rel70 as u32),
            0x0056_4704
        );
        assert_eq!(&R603AG_SUB_551A70_CODE[..3], &[0x01, 0xDB, 0xE9]);
        let rel80 = i32::from_le_bytes([
            R603AG_SUB_551A80_CODE[17],
            R603AG_SUB_551A80_CODE[18],
            R603AG_SUB_551A80_CODE[19],
            R603AG_SUB_551A80_CODE[20],
        ]);
        assert_eq!(
            0x0055_1A80u32.wrapping_add(21).wrapping_add(rel80 as u32),
            0x0056_4704
        );
        let relaa = i32::from_le_bytes([
            R603AG_SUB_551AA0_CODE[4],
            R603AG_SUB_551AA0_CODE[5],
            R603AG_SUB_551AA0_CODE[6],
            R603AG_SUB_551AA0_CODE[7],
        ]);
        assert_eq!(
            0x0055_1AA0u32.wrapping_add(8).wrapping_add(relaa as u32),
            0x0056_4704
        );
        assert_eq!(&R603AG_SUB_551AA0_CODE[..3], &[0xC1, 0xE3, 0x02]);
        assert_eq!(r603ag_551a60_len(56), 28);
        assert_eq!(r603ag_551a70_len(56), 112);
        assert_eq!(r603ag_551a80_len(56), 168);
        assert_eq!(r603ag_551aa0_len(56), 224);
        // copy real dumped 56-byte 5C44A8 descriptors bit-exactly
        for i in 0..R603AG_DUMP_COUNT {
            let src = R603AG_5C44A8_SRC[i];
            let mut dst = [0u8; 56];
            let n = r603ag_564704_memcpy(&mut dst, &src, 56);
            assert_eq!(n, 56);
            assert_eq!(dst, src);
            let mut partial = [0xAAu8; 16];
            let n = r603ag_564704_memcpy(&mut partial, &src, 9);
            assert_eq!(n, 9);
            assert_eq!(&partial[..9], &src[..9]);
            assert_eq!(&partial[9..], &[0xAAu8; 7]);
        }
    }

    #[test]
    fn r603ag_5542e0_pool_allocation_preconditions_match_dump() {
        assert_eq!(
            R603AG_SUB_5542E0_CODE,
            [0x51, 0x31, 0xC9, 0xE8, 0x58, 0xFF, 0xFF, 0xFF, 0x59, 0xC3]
        );
        let rel = i32::from_le_bytes([
            R603AG_SUB_5542E0_CODE[4],
            R603AG_SUB_5542E0_CODE[5],
            R603AG_SUB_5542E0_CODE[6],
            R603AG_SUB_5542E0_CODE[7],
        ]);
        assert_eq!(
            0x0055_42E0u32.wrapping_add(8).wrapping_add(rel as u32),
            0x0055_4240
        );
        assert_eq!(R603AG_POOL_FREE_COUNT, [40u32; R603AG_DUMP_COUNT]);
        assert_eq!(R603AG_POOL_FREE_CHAIN_LEN, [40u32; R603AG_DUMP_COUNT]);
        assert_eq!(R603AG_POOL_FREE_TAIL_NEXT, [0u32; R603AG_DUMP_COUNT]);
        assert_eq!(R603AG_POOL_ACTIVE_COUNT, [0u32; R603AG_DUMP_COUNT]);
        assert_eq!(R603AG_POOL_ACTIVE_HEAD, [0u32; R603AG_DUMP_COUNT]);
        assert_eq!(R603AG_POOL_ACTIVE_TAIL, [0u32; R603AG_DUMP_COUNT]);
        assert_eq!(R603AG_5C4518_NEXT_ID, [1u32; R603AG_DUMP_COUNT]);
        assert_eq!(R603AG_5C3998, [0u32; R603AG_DUMP_COUNT]);
        assert_eq!(R603AG_5C3930, [16u32; R603AG_DUMP_COUNT]);
        assert_eq!(R603AG_POOL_OFFSET_C, [0u32; R603AG_DUMP_COUNT]);
        assert_eq!(R603AG_POOL_FREE_COMPARE, [0x0056DDA0u32; R603AG_DUMP_COUNT]);
        for i in 0..R603AG_DUMP_COUNT {
            assert_eq!(
                R603AG_POOL_FREE_HEAD[i] - R603AG_POOL_FREE_HEAD_NEXT[i],
                0x28
            );
            assert_eq!(
                R603AG_POOL_FREE_TAIL[i],
                R603AG_POOL_FREE_HEAD[i] - 39 * 0x28
            );
            let mut count = R603AG_POOL_FREE_COUNT[i];
            let mut head = R603AG_POOL_FREE_HEAD[i];
            let node =
                r603ag_56dfd0_pop(&mut count, &mut head, R603AG_POOL_FREE_HEAD_NEXT[i]).unwrap();
            assert_eq!(node, R603AG_POOL_FREE_HEAD[i]);
            assert_eq!(count, 39);
            assert_eq!(head, R603AG_POOL_FREE_HEAD_NEXT[i]);
            let (filled, next_id) = r603ag_554240_fill(
                0x1111_2222,
                0x3333_4444,
                0x5555_6666,
                0,
                R603AG_5C4518_NEXT_ID[i],
                R603AG_POOL_OFFSET_C[i],
                R603AG_5C3998[i],
            );
            assert_eq!(next_id, 2);
            assert_eq!(filled.w01_id, 1);
            assert_eq!(filled.w02_a2, 0x3333_4444);
            assert_eq!(filled.w03_a1_plus_pool_offset, 0x1111_2222);
            assert_eq!(filled.w04_a3, 0x5555_6666);
            assert_eq!(filled.w05_5c3998, 0);
            assert_eq!((filled.w06, filled.w07), (0, 0));
            assert_eq!(filled.w08_kind, 3);
            assert_eq!(filled.w09_a4, 0);
            let mut ac = R603AG_POOL_ACTIVE_COUNT[i];
            let mut ah = R603AG_POOL_ACTIVE_HEAD[i];
            let mut at = R603AG_POOL_ACTIVE_TAIL[i];
            let old_head = ah;
            let next = r603ag_56df30_insert_active(&mut ac, &mut ah, &mut at, node, old_head);
            assert_eq!(next, 0);
            assert_eq!(ac, 1);
            assert_eq!(ah, node);
            assert_eq!(at, node);
        }
        let seen = std::cell::Cell::new(0u32);
        let ret = r603ag_5542e0(1, 2, 3, |a1, a2, a3, a4| {
            seen.set(a4);
            (a1 + a2 + a3) as i32
        });
        assert_eq!(ret, 6);
        assert_eq!(seen.get(), 0);
    }

    /// Round 641 observed-state: Unicorn ran the 10-byte wrapper 0x5542E0 and
    /// its 160-byte callee 0x554240 on every dump's own pool state with
    /// EAX=0x11112222, EDX=0x33334444, EBX=0x55556666, ECX=0x77778888.
    /// Only the Enter/LeaveCriticalSection IAT entries (0x58F4F0/0x58F5D0)
    /// and the telemetry thunk 0x5469D0 were stubbed.  7/7: return 1,
    /// dword_5C4518 1->2, free count 40->39, free head -= 0x28, active count
    /// 0->1 with active head = active tail = the popped node, whose 10 dwords
    /// are [0, 1, 0x33334444, 0x11112222, 0x55556666, 0, 0, 0, 3, 0].
    #[test]
    fn r641_5542e0_dump_code_oracle_allocates_and_fills_node() {
        for d in 0..R603AG_DUMP_COUNT {
            let mut free_count = R603AG_POOL_FREE_COUNT[d];
            let mut free_head = R603AG_POOL_FREE_HEAD[d];
            let node = r603ag_56dfd0_pop(
                &mut free_count,
                &mut free_head,
                R603AG_POOL_FREE_HEAD_NEXT[d],
            )
            .unwrap();
            assert_eq!(node, R603AG_POOL_FREE_HEAD[d]);
            assert_eq!(free_count, 39);
            assert_eq!(free_head, R603AG_POOL_FREE_HEAD[d] - 0x28);
            let (filled, next_id) = r603ag_554240_fill(
                0x1111_2222,
                0x3333_4444,
                0x5555_6666,
                0, // wrapper's xor ecx,ecx survives: observed node[9]==0
                R603AG_5C4518_NEXT_ID[d],
                R603AG_POOL_OFFSET_C[d],
                R603AG_5C3998[d],
            );
            assert_eq!(next_id, 2);
            assert_eq!(filled.w00_next, 0);
            assert_eq!(filled.w01_id, 1);
            assert_eq!(filled.w02_a2, 0x3333_4444);
            assert_eq!(filled.w03_a1_plus_pool_offset, 0x1111_2222);
            assert_eq!(filled.w04_a3, 0x5555_6666);
            assert_eq!(filled.w05_5c3998, 0);
            assert_eq!((filled.w06, filled.w07), (0, 0));
            assert_eq!(filled.w08_kind, 3);
            assert_eq!(filled.w09_a4, 0);
            let mut active_count = R603AG_POOL_ACTIVE_COUNT[d];
            let mut active_head = R603AG_POOL_ACTIVE_HEAD[d];
            let mut active_tail = R603AG_POOL_ACTIVE_TAIL[d];
            let old_head = active_head;
            let next = r603ag_56df30_insert_active(
                &mut active_count,
                &mut active_head,
                &mut active_tail,
                node,
                old_head,
            );
            assert_eq!(next, 0);
            assert_eq!((active_count, active_head, active_tail), (1, node, node));
        }
    }

    #[test]
    fn r603ag_54ca10_tail_address_and_null_finalize_buffer_match_dump() {
        assert_eq!(
            R603AG_SUB_54CA10_CODE,
            [0xB8, 0xA8, 0x44, 0x5C, 0x00, 0xEB, 0x29]
        );
        assert_eq!(
            u32::from_le_bytes([0xA8, 0x44, 0x5C, 0x00]),
            R603AG_54CA10_A1
        );
        assert_eq!(
            0x0054_CA15u32.wrapping_add(2).wrapping_add(0x29),
            0x0054_CA40
        );
        assert_eq!(R603AG_54CA10_A1, 0x005C_44A8);
        assert_eq!(R603AG_5C6864_CALLBACK, [0x00574090u32; R603AG_DUMP_COUNT]);
        assert_eq!(R603AG_5C3994_SLOT, [0u32; R603AG_DUMP_COUNT]);
        assert_eq!(R603AG_A1E350, [0u32; R603AG_DUMP_COUNT]);
        assert_eq!(R603AG_9EDA8C, [0u32; R603AG_DUMP_COUNT]);
        assert_eq!(R603AG_5C44A8_U8_1E, [1u8; R603AG_DUMP_COUNT]);
        assert_eq!(R603AG_5C44A8_U32_34, [0u32; R603AG_DUMP_COUNT]);
        assert_eq!(R603AG_661984, [0u32; R603AG_DUMP_COUNT]);
        assert_eq!(R603AG_FINAL_5C3998, [0u32; R603AG_DUMP_COUNT]);
        assert_eq!(R603AG_FINAL_5C3930, [16u32; R603AG_DUMP_COUNT]);
        for i in 0..R603AG_DUMP_COUNT {
            let src = R603AG_5C44A8_SRC[i];
            assert_eq!(
                u32::from_le_bytes([src[0], src[1], src[2], src[3]]),
                0x57494E44
            );
            assert_eq!(u32::from_le_bytes([src[4], src[5], src[6], src[7]]), 0x280);
            assert_eq!(
                u32::from_le_bytes([src[8], src[9], src[10], src[11]]),
                0x1E0
            );
            assert_eq!(
                u32::from_le_bytes([src[0x28], src[0x29], src[0x2A], src[0x2B]]),
                0x500
            );
            // 7/7 dumped 5C4470 is exactly the null-finalize (54CA30) copy of 5C44A8
            assert_eq!(r603ag_54ca30_null_finalize(&src), R603AG_5C4470_BUF[i]);
            assert_ne!(R603AG_5C4470_BUF[i], src);
            let mut dst = R603AG_5C4470_BUF[i];
            let out = r603ag_54ca40_nonnull(0, R603AG_5C3994_SLOT[i], &src, &mut dst);
            assert_eq!(out, R603ag54ca10Outcome::NeedsAllocation);
            assert_eq!(dst, R603AG_5C4470_BUF[i]);
            let mut dst2 = R603AG_5C4470_BUF[i];
            let out2 = r603ag_54ca40_nonnull(1, R603AG_5C3994_SLOT[i], &src, &mut dst2);
            assert_eq!(out2, R603ag54ca10Outcome::Returned(1));
            // Round642 oracle: callback_ret=1 still copies the 56 bytes.
            assert_eq!(dst2, src);
        }
        let mut dst = [0u8; 56];
        let out = r603ag_54ca40_nonnull(0, 0x1234, &R603AG_5C44A8_SRC[0], &mut dst);
        assert_eq!(out, R603ag54ca10Outcome::CopiedFromSlot(0x1234));
        assert_eq!(dst, R603AG_5C44A8_SRC[0]);
        let (eax, ecx) = r603ag_54ca10_tail(0xDEAD_BEEF);
        assert_eq!(eax, 0x005C_44A8);
        assert_eq!(ecx, 0xDEAD_BEEF);
    }

    #[test]
    fn r642_t5_54ca10_dump_code_oracle_nonnull_copy() {
        // Oracle: 0x54CA10 on 7 dumps' memory, 0x574000 recorder returns 1.
        // 574000 is called once with (eax=0x5C44A8, edx=1, ecx=0, ebx=0x5C44A8);
        // the 56-byte 5C4470 becomes byte-identical to 5C44A8, 5C3994 stays 0.
        for i in 0..R603AG_DUMP_COUNT {
            let src = R603AG_5C44A8_SRC[i];
            let mut dst = R603AG_5C4470_BUF[i];
            let out = r603ag_54ca40_nonnull(1, R603AG_5C3994_SLOT[i], &src, &mut dst);
            assert_eq!(out, R603ag54ca10Outcome::Returned(1));
            assert_eq!(dst, src);
        }
        assert_eq!(R603AG_5C3994_SLOT, [0u32; R603AG_DUMP_COUNT]);
        let mut dst = R603AG_5C4470_BUF[0];
        let out = r603ag_54ca40_nonnull(0, 0, &R603AG_5C44A8_SRC[0], &mut dst);
        assert_eq!(out, R603ag54ca10Outcome::NeedsAllocation);
        assert_eq!(dst, R603AG_5C4470_BUF[0]);
    }
}
