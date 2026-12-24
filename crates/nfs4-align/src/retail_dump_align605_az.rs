//! Round 605 Batch AZ -- dump-numeric alignment of eight 3-caller helpers.
//!
//! The module is deliberately self-contained: every constant below is copied
//! from the seven sparse read-only dumps opened through their
//! `.full.bin.ranges.json` sidecars, or from the Unicorn oracle in
//! `build/recon/agent_round605/batch_az/oracle_az605.py` that executes the
//! dumped x86-32 body against the same dump's mapped memory.
//!
//! | EA | function | dump observation |
//! |---|---|---|
//! | 0x0054CDF0 | `sub_54CDF0` | display state 0x5C448C=16, region zeros -> TGA header size 18; call order 54CBF0, 545C20, 54CC50, 568FF0, 54CA30, 551720, 569020, 545C40 |
//! | 0x0056B800 | `sub_56B800` | 7/7 palette 0xA1133C[8]=0xFF000000 -> 1; pairfinal 256-word RGB565 output FNV 0x45E9B4D9EF6A5915 |
//! | 0x00539950 | `sub_539950` | pairfinal 0x8AE3EC / 0x8AE420 have +48=1; masked a1 (0xF2) returns 0x8AE558 |
//! | 0x004720B0 | `sub_4720B0` | dword_68A224 chain of 23 nodes, pairfinal head 0x52EF880; head/second/last/absent outcomes match |
//! | 0x0055C450 | `sub_55C450` | 7/7 0x9ED658=0, 0x5C3908=1, 0x9ED664=640, 0x9ED668=480; accept index 3 clamps to -1, msg 0x465 |
//! | 0x005880D0 | `sub_5880D0` | 7/7 masks 0x5C8F90=[0,1,3,7,15,31,63,127,255]; 440-bit oracle on 0x5C44A8 dump bytes |
//! | 0x004EDB40 | `sub_4EDB40` | pairfinal racer FCE tables (8 tables x 15/16 names), stride 64, ":LICENSE" -> 12 on racer 0 |
//! | 0x00488A90 | `sub_488A90` | dialog list 0x6D70CC row0 child chain 0x67E4EC0 -> 0x67E4EA0 -> 0x67E4E80 -> 0x67E4E60 |
//!
//! No reference image, perceptual metric or parameter search is involved.
#![allow(dead_code)]

// ---------------------------------------------------------------------------
// Retail code pins: the eight bodies have the same SHA-256 / FNV-1a 64 in
// all seven dumps (pairfinal, gstatecheck, gstatecheck2, inputlive,
// inputlive2, dialog, pause).  SHA-256 constants are in
// R605AZ_CODE_SHA256 and re-checked by verify_az605.py.
// ---------------------------------------------------------------------------

pub fn r605az_fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

pub const R605AZ_54CDF0_CODE: [u8; 94] = [
    0x53, 0x51, 0x52, 0x56, 0x57, 0x83, 0xec, 0x70, 0x89, 0xc7, 0xe8, 0xf1, 0xfd, 0xff, 0xff, 0x50,
    0x89, 0xc3, 0xe8, 0x19, 0x8e, 0xff, 0xff, 0x31, 0xf6, 0x89, 0xc1, 0x85, 0xc0, 0x75, 0x0b, 0x89,
    0xf0, 0x83, 0xc4, 0x70, 0x5f, 0x5e, 0x5a, 0x59, 0x5b, 0xc3, 0xe8, 0x31, 0xfe, 0xff, 0xff, 0x89,
    0xe0, 0xe8, 0xca, 0xc1, 0x01, 0x00, 0xe8, 0x05, 0xfc, 0xff, 0xff, 0x89, 0xca, 0x89, 0xf8, 0xe8,
    0xec, 0x48, 0x00, 0x00, 0x89, 0xc6, 0x89, 0xe0, 0xe8, 0xe3, 0xc1, 0x01, 0x00, 0x51, 0xe8, 0xfd,
    0x8d, 0xff, 0xff, 0x89, 0xf0, 0x83, 0xc4, 0x70, 0x5f, 0x5e, 0x5a, 0x59, 0x5b, 0xc3,
];

pub const R605AZ_54CDF0_CODE_FNV1A64: u64 = 0x9dd804aaa7b8dec9;

pub const R605AZ_56B800_CODE: [u8; 94] = [
    0x51, 0x56, 0x57, 0x55, 0x89, 0xc6, 0x89, 0xd1, 0x89, 0xdd, 0x31, 0xff, 0x85, 0xdb, 0x7e, 0x1b,
    0x8b, 0x1e, 0x31, 0xc0, 0x81, 0xfb, 0x00, 0x00, 0x00, 0x40, 0x73, 0x14, 0x83, 0xc1, 0x02, 0x83,
    0xc6, 0x04, 0x47, 0x66, 0x89, 0x41, 0xfe, 0x39, 0xef, 0x7c, 0xe5, 0x5d, 0x5f, 0x5e, 0x59, 0xc3,
    0x89, 0xd8, 0x81, 0xe3, 0x00, 0x00, 0xf8, 0x00, 0xc1, 0xeb, 0x08, 0x89, 0xc2, 0xc1, 0xe8, 0x03,
    0x81, 0xe2, 0x00, 0xfc, 0x00, 0x00, 0xc1, 0xea, 0x05, 0x83, 0xe0, 0x1f, 0x01, 0xc3, 0x01, 0xd3,
    0x89, 0xd8, 0x66, 0x85, 0xdb, 0x75, 0xc5, 0xb8, 0x01, 0x00, 0x00, 0x00, 0xeb, 0xbe,
];

pub const R605AZ_56B800_CODE_FNV1A64: u64 = 0xfbb842724867bdfc;

pub const R605AZ_539950_CODE: [u8; 93] = [
    0x51, 0x55, 0x89, 0xe5, 0x83, 0xec, 0x0c, 0x89, 0x45, 0xf4, 0x89, 0x55, 0xf8, 0x8b, 0x55, 0xf4,
    0x83, 0xe2, 0x0f, 0x8d, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xd0, 0xc1, 0xe0, 0x02, 0x01,
    0xd0, 0xb9, 0x84, 0xe3, 0x8a, 0x00, 0xc1, 0xe0, 0x04, 0x01, 0xc1, 0x8b, 0x55, 0xf8, 0x8d, 0x04,
    0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xd0, 0xc1, 0xe0, 0x02, 0x01, 0xd0, 0xc1, 0xe0, 0x02, 0x01,
    0xc1, 0x89, 0x4d, 0xfc, 0x8b, 0x45, 0xfc, 0xc7, 0x40, 0x2c, 0x00, 0x00, 0x00, 0x00, 0x8b, 0x45,
    0xfc, 0xc7, 0x40, 0x30, 0x00, 0x00, 0x00, 0x00, 0x89, 0xec, 0x5d, 0x59, 0xc3,
];

pub const R605AZ_539950_CODE_FNV1A64: u64 = 0x8870561e575f90ca;

pub const R605AZ_4720B0_CODE: [u8; 92] = [
    0x51, 0x52, 0x55, 0x89, 0xe5, 0x83, 0xec, 0x08, 0x8b, 0x0d, 0x24, 0xa2, 0x68, 0x00, 0x89, 0x45,
    0xf8, 0x89, 0x4d, 0xfc, 0x3b, 0x4d, 0xf8, 0x75, 0x07, 0x8b, 0x4d, 0xf8, 0x8b, 0x09, 0xeb, 0x30,
    0x83, 0x7d, 0xfc, 0x00, 0x74, 0x2a, 0x8b, 0x45, 0xfc, 0x8b, 0x00, 0x3b, 0x45, 0xf8, 0x75, 0x16,
    0x8b, 0x45, 0xf8, 0x8b, 0x10, 0x8b, 0x45, 0xfc, 0x89, 0x10, 0x89, 0x0d, 0x24, 0xa2, 0x68, 0x00,
    0x89, 0xec, 0x5d, 0x5a, 0x59, 0xc3, 0x8b, 0x45, 0xfc, 0x8b, 0x00, 0x89, 0x45, 0xfc, 0xeb, 0xd0,
    0x89, 0x0d, 0x24, 0xa2, 0x68, 0x00, 0x89, 0xec, 0x5d, 0x5a, 0x59, 0xc3,
];

pub const R605AZ_4720B0_CODE_FNV1A64: u64 = 0x658161d2e27484e9;

pub const R605AZ_55C450_CODE: [u8; 91] = [
    0x52, 0x89, 0xc2, 0xe8, 0x98, 0xf8, 0xff, 0xff, 0xe8, 0x73, 0xfa, 0xff, 0xff, 0x85, 0xc0, 0x74,
    0x41, 0x85, 0xd2, 0x7c, 0x08, 0x3b, 0x15, 0x58, 0xd6, 0x9e, 0x00, 0x7c, 0x05, 0xba, 0xff, 0xff,
    0xff, 0xff, 0xb8, 0x65, 0x04, 0x00, 0x00, 0xe8, 0xf4, 0xf5, 0xff, 0xff, 0x85, 0xc0, 0x75, 0x1e,
    0xba, 0x01, 0x00, 0x00, 0x00, 0xe8, 0xa6, 0xf9, 0xff, 0xff, 0x83, 0x3d, 0x08, 0x39, 0x5c, 0x00,
    0x07, 0x75, 0x14, 0x85, 0xd2, 0x74, 0x10, 0xb8, 0x01, 0x00, 0x00, 0x00, 0x5a, 0xc3, 0x31, 0xd2,
    0xeb, 0xe3, 0xa3, 0x08, 0x39, 0x5c, 0x00, 0x31, 0xc0, 0x5a, 0xc3,
];

pub const R605AZ_55C450_CODE_FNV1A64: u64 = 0x7324ff99dae17d92;

pub const R605AZ_5880D0_CODE: [u8; 90] = [
    0x53, 0x51, 0x56, 0x57, 0x8b, 0x48, 0x04, 0x8b, 0x1c, 0x95, 0x90, 0x8f, 0x5c, 0x00, 0x8b, 0x70,
    0x04, 0x8b, 0x78, 0x08, 0x21, 0xcb, 0x29, 0xd7, 0x88, 0xd1, 0x89, 0x78, 0x08, 0xd3, 0xee, 0x89,
    0x70, 0x04, 0x83, 0xff, 0x08, 0x7c, 0x07, 0x89, 0xd8, 0x5f, 0x5e, 0x59, 0x5b, 0xc3, 0x8b, 0x10,
    0x8a, 0x12, 0x81, 0xe2, 0xff, 0x00, 0x00, 0x00, 0x8a, 0x48, 0x08, 0x8b, 0x30, 0x8b, 0x78, 0x08,
    0x46, 0x83, 0xc7, 0x08, 0x89, 0x30, 0xd3, 0xe2, 0x8b, 0x48, 0x04, 0x89, 0x78, 0x08, 0x09, 0xd1,
    0x89, 0x48, 0x04, 0x89, 0xd8, 0x5f, 0x5e, 0x59, 0x5b, 0xc3,
];

pub const R605AZ_5880D0_CODE_FNV1A64: u64 = 0x25abffd99db612a5;

pub const R605AZ_4EDB40_CODE: [u8; 89] = [
    0x51, 0x55, 0x89, 0xe5, 0x83, 0xec, 0x0c, 0x89, 0x45, 0xf4, 0x89, 0x55, 0xf8, 0x83, 0x7d, 0xf8,
    0x00, 0x74, 0x3c, 0x31, 0xc9, 0x89, 0x4d, 0xfc, 0xeb, 0x06, 0x8b, 0x45, 0xfc, 0xff, 0x45, 0xfc,
    0x8b, 0x45, 0xfc, 0x8b, 0x55, 0xf4, 0x3b, 0x42, 0x58, 0x7d, 0x24, 0x8b, 0x55, 0xf8, 0x8b, 0x4d,
    0xfc, 0xc1, 0xe1, 0x06, 0x8b, 0x45, 0xf4, 0x05, 0x28, 0x0a, 0x00, 0x00, 0x01, 0xc8, 0xe8, 0x4d,
    0xe8, 0x05, 0x00, 0x85, 0xc0, 0x74, 0xd3, 0x8b, 0x45, 0xfc, 0x89, 0xec, 0x5d, 0x59, 0xc3, 0xb8,
    0xff, 0xff, 0xff, 0xff, 0x89, 0xec, 0x5d, 0x59, 0xc3,
];

pub const R605AZ_4EDB40_CODE_FNV1A64: u64 = 0xce0e426e9a91801b;

pub const R605AZ_488A90_CODE: [u8; 88] = [
    0x51, 0x55, 0x89, 0xe5, 0x83, 0xec, 0x10, 0x89, 0x45, 0xf0, 0x89, 0x55, 0xf4, 0x8b, 0x45, 0xf0,
    0x8b, 0x40, 0x04, 0x89, 0x45, 0xf8, 0x83, 0x7d, 0xf8, 0x00, 0x74, 0x35, 0x31, 0xc9, 0x89, 0x4d,
    0xfc, 0x8b, 0x45, 0xfc, 0x3b, 0x45, 0xf4, 0x74, 0x18, 0x8b, 0x45, 0xf8, 0x83, 0x38, 0x00, 0x74,
    0x10, 0x8b, 0x45, 0xf8, 0x8b, 0x00, 0x89, 0x45, 0xf8, 0x8b, 0x45, 0xfc, 0xff, 0x45, 0xfc, 0xeb,
    0xe0, 0x8b, 0x45, 0xfc, 0x3b, 0x45, 0xf4, 0x75, 0x08, 0x8b, 0x45, 0xf8, 0x89, 0xec, 0x5d, 0x59,
    0xc3, 0x31, 0xc0, 0x89, 0xec, 0x5d, 0x59, 0xc3,
];

pub const R605AZ_488A90_CODE_FNV1A64: u64 = 0x435e9000583c1cb3;

pub const R605AZ_CODE_SHA256: [&str; 8] = [
    "28ce7f8460c0b350eed6cbb2f2f4c881a4194f1d30c2355532f7b0c768ecd872",
    "57e81ef21e89716a28d5812a0e1a9ea44f9b91a334735be9b0f1377a095749e1",
    "8b62eb1cbda2bc2c7a24d67a6ece67b1d6499da2926517e48664e32d4ff56b9e",
    "c2637397610e12136657e2e062fe0fd267640d9ecb3c6a7bb099faec094223f5",
    "fe75c9f13c74adc936149e42eada2f6d9106db26c301b4dbaf75ef5204eb362d",
    "756699c2bfddf2bfcadf1ffa3b2923892bb197ec039720d1eea2054536d1743a",
    "d20a3e1e80b45d9914e5c90959ede33678b1b909adc1bf22388e3b5983d8fb7f",
    "6a42d4c31e6f1d5f7da7d9e1a2d7855fd5a8156e635c6285c8579f1f6c455a03",
];

// ===========================================================================
// 1. sub_54CDF0 @ 0x0054CDF0 -- TGA frame-file writer orchestration
// ===========================================================================
//
// asm 0x54CDF0..0x54CE4E (94 bytes), EAX = file path argument:
//   v0 = sub_54CBF0()             (TGA size from 0x5C447C..0x5C448C)
//   v1 = sub_545C20(v0)           (allocate size; NULL -> return 0)
//   sub_54CC50(v1)                (fill 18-byte header + optional palette)
//   sub_568FF0(esp)               (copy 56+56 bytes from 0x5C4470/0x5C44A8)
//   sub_54CA30()                  (region setup)
//   v6 = sub_551720(EAX=path, ...) (frame capture/file writer)
//   sub_569020(esp)               (restore the 112-byte state block)
//   sub_545C40(pushed arg)        (release object)
//   return v6
//
// sub_54CBF0 (asm 0x54CBF0..0x54CC41) computes
//   v0 = (byte_5C448C + 7) & ~7
//   prod = v0 * (5C4484 - 5C447C) * (5C4488 - 5C4480)
//   size = prod / 8 + 18, plus 768 when v0 == 8 (TGA colour map).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R605AzDisplayRect {
    /// dword_5C4478 in the retail image.
    pub d_5c4478: i32,
    /// dword_5C447C.
    pub d_5c447c: i32,
    /// dword_5C4480.
    pub d_5c4480: i32,
    /// dword_5C4484.
    pub d_5c4484: i32,
    /// dword_5C4488.
    pub d_5c4488: i32,
    /// byte_5C448C.
    pub bpp_byte: u8,
}

impl R605AzDisplayRect {
    /// The display region observed in all seven dumps: the five dwords are
    /// zero, byte_5C448C=16, so sub_54CBF0 returns 18.
    pub fn dump_state() -> Self {
        Self {
            d_5c4478: 0,
            d_5c447c: 0,
            d_5c4480: 0,
            d_5c4484: 0,
            d_5c4488: 0,
            bpp_byte: R605AZ_54CDF0_BPP_BYTE,
        }
    }

    pub fn padded_bpp(&self) -> i32 {
        (i32::from(self.bpp_byte) + 7) & !7
    }
}

/// `sub_54CBF0` size computation (signed divide by 8 truncates toward zero in
/// the retail `sar`/`sbb` idiom).
pub fn r605az_54cbf0_size(rect: &R605AzDisplayRect) -> i32 {
    let v0 = rect.padded_bpp();
    let prod = v0
        .wrapping_mul(rect.d_5c4484.wrapping_sub(rect.d_5c447c))
        .wrapping_mul(rect.d_5c4488.wrapping_sub(rect.d_5c4480));
    let mut result = prod / 8 + 18;
    if v0 == 8 {
        result += 768;
    }
    result
}

/// `sub_54CC50`: writes the TGA header at object+0..18.  Fields observed in
/// the dump state: colour-map-free type 2, 16 bpp, descriptor 0x20.
pub fn r605az_54cc50_header(rect: &R605AzDisplayRect) -> [u8; 18] {
    let v0 = rect.padded_bpp();
    let mut h = [0u8; 18];
    let is_8 = v0 == 8;
    h[1] = u8::from(is_8);
    h[2] = if is_8 { 1 } else { 2 };
    if is_8 {
        let cmap = 256u16.to_le_bytes();
        h[5] = cmap[0];
        h[6] = cmap[1];
        h[7] = 24;
    }
    h[8..10].copy_from_slice(&(rect.d_5c447c as u16).to_le_bytes());
    h[10..12].copy_from_slice(&((rect.d_5c4478 - rect.d_5c4488) as u16).to_le_bytes());
    h[12..14].copy_from_slice(&((rect.d_5c4488 - rect.d_5c4480) as u16).to_le_bytes());
    h[14..16].copy_from_slice(&((rect.d_5c4484 - rect.d_5c447c) as u16).to_le_bytes());
    h[16] = v0 as u8;
    h[17] = 32;
    h
}

/// The calls `sub_54CDF0` makes, in order.  The trait gives the pure flow a
/// small deterministic host so tests can reproduce the dump-observed order.
pub trait R605Az54cdf0Host {
    fn allocate(&mut self, size: i32) -> u32;
    fn write_header(&mut self, object: u32);
    fn save_state(&mut self, buffer: &mut [u8; 112]);
    fn prepare_capture(&mut self);
    fn capture(&mut self, argument: u32) -> u32;
    fn restore_state(&mut self, buffer: &[u8; 112]);
    fn release(&mut self, object: u32);
}

pub fn r605az_54cdf0_flow<H: R605Az54cdf0Host>(
    host: &mut H,
    argument: u32,
    header_size: i32,
) -> u32 {
    let object = host.allocate(header_size);
    if object == 0 {
        return 0;
    }
    host.write_header(object);
    let mut saved = [0u8; 112];
    host.save_state(&mut saved);
    host.prepare_capture();
    let result = host.capture(argument);
    host.restore_state(&saved);
    host.release(object);
    result
}

pub const R605AZ_54CDF0_BPP_BYTE: u8 = 16;

pub const R605AZ_54CDF0_5C44C4: u32 = 0x00017810;

pub const R605AZ_54CDF0_DISPLAY_FIELDS: [u32; 5] = [0, 0, 0, 0, 0];

pub const R605AZ_54CDF0_BLOCK_5C4470: [u8; 56] = [
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10, 0x78, 0x01, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x30, 0x08, 0x2e, 0x05, 0x00, 0x00, 0x00, 0x00,
];

pub const R605AZ_54CDF0_BLOCK_5C44A8: [u8; 56] = [
    0x44, 0x4e, 0x49, 0x57, 0x80, 0x02, 0x00, 0x00, 0xe0, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x80, 0x02, 0x00, 0x00, 0xe0, 0x01, 0x00, 0x00, 0x10, 0x78, 0x01, 0x00,
    0x20, 0x60, 0x3c, 0x0e, 0x00, 0x00, 0x00, 0x00, 0x00, 0x05, 0x00, 0x00, 0xa8, 0x00, 0x2e, 0x05,
    0x30, 0x08, 0x2e, 0x05, 0x00, 0x00, 0x00, 0x00,
];

pub const R605AZ_54CDF0_TGA_HEADER: [u8; 18] = [
    0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x10, 0x20,
];

pub const R605AZ_54CDF0_FMT_STRINGS: [&str; 2] = ["c:\\%02d\\%04d.tga", "c:\\T%02d\\%04d.tga"];

// ===========================================================================
// 2. sub_56B800 @ 0x0056B800 -- ARGB8888 -> RGB565 conversion loop
// ===========================================================================
//
// EAX=src u32 pointer, EDX=dst u16 pointer, EBX=count.  For each input word:
//   word < 0x40000000            -> output 0
//   else r5=(word&0xF80000)>>8, g6=((word&0xFC00)>>5)+((word&0xFF)>>3),
//        b5=(word&0xFF)>>3; out=r5+g6+b5 (0xFC00 term already occupies
//        bits 5..10, low byte >>3 bits 0..4); zero result is replaced by 1.
// The return is the last computed output (the input pointer when count<=0).

pub fn r605az_56b800_word(word: u32) -> u16 {
    if word < 0x4000_0000 {
        return 0;
    }
    let sum = ((word & 0xFC00) >> 5) + ((word & 0xFF) >> 3) + ((word & 0xF8_0000) >> 8);
    let rgb565 = (sum & 0xFFFF) as u16;
    if rgb565 == 0 {
        1
    } else {
        rgb565
    }
}

/// Mirrors the loop and return-value convention.  `src_ptr` is the initial
/// EAX value returned unchanged for count <= 0.
pub fn r605az_56b800_run(src: &[u32], dst: &mut [u16], count: i32, src_ptr: u32) -> u32 {
    if count <= 0 {
        return src_ptr;
    }
    let mut result = 0u32;
    for i in 0..count as usize {
        result = u32::from(r605az_56b800_word(src[i]));
        dst[i] = result as u16;
    }
    result
}

pub const R605AZ_56B800_PALETTE_PAIRFINAL: [u32; 256] = [
    0x00000000, 0x1f000000, 0x3f000000, 0x5f000000, 0x7f000000, 0x9f000000, 0xbf000000, 0xdf000000,
    0xff000000, 0xff242424, 0xff484848, 0xff6d6d6d, 0xff919191, 0xffb6b6b6, 0xffdadada, 0xffffffff,
    0xfffcfcfc, 0xffdcdcdc, 0xffcccccc, 0xffc0c0c0, 0xffb0b0b0, 0xffa4a4a4, 0xff989898, 0xff888888,
    0xff7c7c7c, 0xff707070, 0xff606060, 0xff545454, 0xff484848, 0xff383838, 0xff2c2c2c, 0xff202020,
    0xfffcd8d8, 0xfffcb8b8, 0xfffc9c9c, 0xfffc7c7c, 0xfffc5c5c, 0xfffc4040, 0xfffc2020, 0xfffc0000,
    0xffe40000, 0xffcc0000, 0xffb40000, 0xff9c0000, 0xff840000, 0xff700000, 0xff580000, 0xff400000,
    0xfffce8d8, 0xfffcdcc0, 0xfffcd4ac, 0xfffcc894, 0xfffcc080, 0xfffcb868, 0xfffcac54, 0xfffca43c,
    0xfffc9c28, 0xffe08820, 0xffc4781c, 0xffa86414, 0xff905410, 0xff744008, 0xff583004, 0xff402000,
    0xfffcfcd8, 0xfffcfcb8, 0xfffcfc9c, 0xfffcfc7c, 0xfffcf85c, 0xfffcf440, 0xfffcf420, 0xfffcf400,
    0xffe4d800, 0xffccc000, 0xffb4a400, 0xff9c8c00, 0xff847400, 0xff6c5800, 0xff544000, 0xff402800,
    0xfff8fcd8, 0xfff4fcb8, 0xffe8fc9c, 0xffe0fc7c, 0xffd0fc5c, 0xffc4fc40, 0xffb4fc20, 0xffa0fc00,
    0xff90e400, 0xff80cc00, 0xff74b400, 0xff609c00, 0xff508400, 0xff447000, 0xff345800, 0xff284000,
    0xffd8fcd8, 0xff9cfc9c, 0xff90ec90, 0xff84e084, 0xff78d078, 0xff70c46c, 0xff64b864, 0xff58a858,
    0xff509c4c, 0xff449040, 0xff388034, 0xff2c742c, 0xff246820, 0xff185814, 0xff0c4c08, 0xff044000,
    0xffd8fcfc, 0xffb8fcfc, 0xff9cfcfc, 0xff7cfcf8, 0xff5cfcfc, 0xff40fcfc, 0xff20fcfc, 0xff00fcfc,
    0xff00e4e4, 0xff00cccc, 0xff00b4b4, 0xff009c9c, 0xff008484, 0xff007070, 0xff005858, 0xff004040,
    0xffd8ecfc, 0xffb8e0fc, 0xff9cd4fc, 0xff7cc8fc, 0xff5cbcfc, 0xff40b0fc, 0xff009cfc, 0xff008ce4,
    0xff0080d0, 0xff0074bc, 0xff0064a8, 0xff005890, 0xff004c7c, 0xff003c68, 0xff003054, 0xff002440,
    0xffd8d8fc, 0xffb8bcfc, 0xff9c9cfc, 0xff7c80fc, 0xff5c60fc, 0xff4040fc, 0xff0004fc, 0xff0000e4,
    0xff0000d0, 0xff0000bc, 0xff0000a8, 0xff000090, 0xff00007c, 0xff000068, 0xff000054, 0xff000040,
    0xfff0d8fc, 0xffe4b8fc, 0xffd89cfc, 0xffd07cfc, 0xffc85cfc, 0xffbc40fc, 0xffb420fc, 0xffa800fc,
    0xff9800e4, 0xff8000cc, 0xff7400b4, 0xff60009c, 0xff500084, 0xff440070, 0xff340058, 0xff280040,
    0xfffcd8fc, 0xfffcb8fc, 0xfffc9cfc, 0xfffc7cfc, 0xfffc5cfc, 0xfffc40fc, 0xfffc20fc, 0xffe000e4,
    0xffcc00cc, 0xffb800b8, 0xffa400a4, 0xff900090, 0xff7c007c, 0xff680068, 0xff540054, 0xff400040,
    0xfffce8dc, 0xfff0d4c4, 0xffe4c4ac, 0xffd8b498, 0xffcca080, 0xffc0906c, 0xffb48054, 0xffac7040,
    0xff9c6438, 0xff8c5c34, 0xff80542c, 0xff704c28, 0xff604020, 0xff54381c, 0xff443014, 0xff382810,
    0xfffcd8cc, 0xfff8ccb8, 0xfff4c0a8, 0xfff0b494, 0xffeca884, 0xffe89c74, 0xffe49464, 0xffe08c58,
    0xffd8804c, 0xffd47840, 0xffc86c34, 0xffc0602c, 0xffb45424, 0xffa8481c, 0xff9c3c14, 0xff94300c,
    0xff000000, 0xff080808, 0xff101010, 0xff181818, 0xff202020, 0xff282828, 0xff303030, 0xff383838,
    0xff404040, 0xff484848, 0xff505050, 0xff585858, 0xff606060, 0xff686868, 0xff707070, 0xff787878,
    0xff808080, 0xff888888, 0xff909090, 0xff989898, 0xffa0a0a0, 0xffa8a8a8, 0xffb0b0b0, 0xffb8b8b8,
    0xffc0c0c0, 0xffc8c8c8, 0xffd0d0d0, 0xffd8d8d8, 0xffe0e0e0, 0xffe8e8e8, 0xfff0f0f0, 0xffffffff,
];

pub const R605AZ_56B800_PALETTE_DIALOG: [u32; 256] = [
    0x00ffffff, 0x11ffffff, 0x22ffffff, 0x33ffffff, 0x44ffffff, 0x55ffffff, 0x66ffffff, 0x77ffffff,
    0x88ffffff, 0x99ffffff, 0xaaffffff, 0xbbffffff, 0xccffffff, 0xddffffff, 0xeeffffff, 0xffffffff,
    0xfffcfcfc, 0xffdcdcdc, 0xffcccccc, 0xffc0c0c0, 0xffb0b0b0, 0xffa4a4a4, 0xff989898, 0xff888888,
    0xff7c7c7c, 0xff707070, 0xff606060, 0xff545454, 0xff484848, 0xff383838, 0xff2c2c2c, 0xff202020,
    0xfffcd8d8, 0xfffcb8b8, 0xfffc9c9c, 0xfffc7c7c, 0xfffc5c5c, 0xfffc4040, 0xfffc2020, 0xfffc0000,
    0xffe40000, 0xffcc0000, 0xffb40000, 0xff9c0000, 0xff840000, 0xff700000, 0xff580000, 0xff400000,
    0xfffce8d8, 0xfffcdcc0, 0xfffcd4ac, 0xfffcc894, 0xfffcc080, 0xfffcb868, 0xfffcac54, 0xfffca43c,
    0xfffc9c28, 0xffe08820, 0xffc4781c, 0xffa86414, 0xff905410, 0xff744008, 0xff583004, 0xff402000,
    0xfffcfcd8, 0xfffcfcb8, 0xfffcfc9c, 0xfffcfc7c, 0xfffcf85c, 0xfffcf440, 0xfffcf420, 0xfffcf400,
    0xffe4d800, 0xffccc000, 0xffb4a400, 0xff9c8c00, 0xff847400, 0xff6c5800, 0xff544000, 0xff402800,
    0xfff8fcd8, 0xfff4fcb8, 0xffe8fc9c, 0xffe0fc7c, 0xffd0fc5c, 0xffc4fc40, 0xffb4fc20, 0xffa0fc00,
    0xff90e400, 0xff80cc00, 0xff74b400, 0xff609c00, 0xff508400, 0xff447000, 0xff345800, 0xff284000,
    0xffd8fcd8, 0xff9cfc9c, 0xff90ec90, 0xff84e084, 0xff78d078, 0xff70c46c, 0xff64b864, 0xff58a858,
    0xff509c4c, 0xff449040, 0xff388034, 0xff2c742c, 0xff246820, 0xff185814, 0xff0c4c08, 0xff044000,
    0xffd8fcfc, 0xffb8fcfc, 0xff9cfcfc, 0xff7cfcf8, 0xff5cfcfc, 0xff40fcfc, 0xff20fcfc, 0xff00fcfc,
    0xff00e4e4, 0xff00cccc, 0xff00b4b4, 0xff009c9c, 0xff008484, 0xff007070, 0xff005858, 0xff004040,
    0xffd8ecfc, 0xffb8e0fc, 0xff9cd4fc, 0xff7cc8fc, 0xff5cbcfc, 0xff40b0fc, 0xff009cfc, 0xff008ce4,
    0xff0080d0, 0xff0074bc, 0xff0064a8, 0xff005890, 0xff004c7c, 0xff003c68, 0xff003054, 0xff002440,
    0xffd8d8fc, 0xffb8bcfc, 0xff9c9cfc, 0xff7c80fc, 0xff5c60fc, 0xff4040fc, 0xff0004fc, 0xff0000e4,
    0xff0000d0, 0xff0000bc, 0xff0000a8, 0xff000090, 0xff00007c, 0xff000068, 0xff000054, 0xff000040,
    0xfff0d8fc, 0xffe4b8fc, 0xffd89cfc, 0xffd07cfc, 0xffc85cfc, 0xffbc40fc, 0xffb420fc, 0xffa800fc,
    0xff9800e4, 0xff8000cc, 0xff7400b4, 0xff60009c, 0xff500084, 0xff440070, 0xff340058, 0xff280040,
    0xfffcd8fc, 0xfffcb8fc, 0xfffc9cfc, 0xfffc7cfc, 0xfffc5cfc, 0xfffc40fc, 0xfffc20fc, 0xffe000e4,
    0xffcc00cc, 0xffb800b8, 0xffa400a4, 0xff900090, 0xff7c007c, 0xff680068, 0xff540054, 0xff400040,
    0xfffce8dc, 0xfff0d4c4, 0xffe4c4ac, 0xffd8b498, 0xffcca080, 0xffc0906c, 0xffb48054, 0xffac7040,
    0xff9c6438, 0xff8c5c34, 0xff80542c, 0xff704c28, 0xff604020, 0xff54381c, 0xff443014, 0xff382810,
    0xfffcd8cc, 0xfff8ccb8, 0xfff4c0a8, 0xfff0b494, 0xffeca884, 0xffe89c74, 0xffe49464, 0xffe08c58,
    0xffd8804c, 0xffd47840, 0xffc86c34, 0xffc0602c, 0xffb45424, 0xffa8481c, 0xff9c3c14, 0xff94300c,
    0xff000000, 0xff080808, 0xff101010, 0xff181818, 0xff202020, 0xff282828, 0xff303030, 0xff383838,
    0xff404040, 0xff484848, 0xff505050, 0xff585858, 0xff606060, 0xff686868, 0xff707070, 0xff787878,
    0xff808080, 0xff888888, 0xff909090, 0xff989898, 0xffa0a0a0, 0xffa8a8a8, 0xffb0b0b0, 0xffb8b8b8,
    0xffc0c0c0, 0xffc8c8c8, 0xffd0d0d0, 0xffd8d8d8, 0xffe0e0e0, 0xffe8e8e8, 0xfff0f0f0, 0xffffffff,
];

pub const R605AZ_56B800_FIRST24_PAIRFINAL: [u16; 24] = [
    0, 0, 0, 1, 1, 1, 1, 1, 1, 8484, 19017, 27501, 38034, 46518, 57051, 65535, 65535, 57083, 52857,
    50712, 46486, 42292, 40147, 35921,
];

pub const R605AZ_56B800_FIRST24_DIALOG: [u16; 24] = [
    0, 0, 0, 0, 65535, 65535, 65535, 65535, 65535, 65535, 65535, 65535, 65535, 65535, 65535, 65535,
    65535, 57083, 52857, 50712, 46486, 42292, 40147, 35921,
];

pub const R605AZ_56B800_OUT_FNV64_PAIRFINAL: u64 = 0x45e9b4d9ef6a5915;

pub const R605AZ_56B800_ONES_PAIRFINAL: usize = 7;

pub const R605AZ_56B800_ZEROS_PAIRFINAL: usize = 3;

pub const R605AZ_56B800_OUT_FNV64_DIALOG: u64 = 0x6cd136ee662f41fd;

pub const R605AZ_56B800_ONES_DIALOG: usize = 1;

pub const R605AZ_56B800_ZEROS_DIALOG: usize = 4;

// ===========================================================================
// 3. sub_539950 @ 0x00539950 -- reset bank/selection record timers
// ===========================================================================
//
// EAX = owner selector (masked with 0xF), EDX = slot (0..3).
// address = 0x8AE384 + 208 * (EAX & 0xF) + 52 * EDX; writes the two dwords
// at +44 and +48 (0x2C/0x30) to zero and returns the record address.

pub const R605AZ_539950_BASE: u32 = 0x8AE384;
pub const R605AZ_539950_GROUP_STRIDE: u32 = 208;
pub const R605AZ_539950_RECORD_STRIDE: u32 = 52;

pub fn r605az_539950_record(a1: u32, a2: u32) -> u32 {
    R605AZ_539950_BASE
        .wrapping_add(R605AZ_539950_GROUP_STRIDE.wrapping_mul(a1 & 0xF))
        .wrapping_add(R605AZ_539950_RECORD_STRIDE.wrapping_mul(a2))
}

pub fn r605az_539950_apply<W: FnMut(u32, u32)>(a1: u32, a2: u32, mut write: W) -> u32 {
    let record = r605az_539950_record(a1, a2);
    write(record.wrapping_add(0x2C), 0);
    write(record.wrapping_add(0x30), 0);
    record
}

pub const R605AZ_539950_REC_0_2: [u32; 13] = [
    0x0000020e, 0xc2a48a29, 0x40fa26fc, 0x4282317a, 0xc2a48a29, 0x40fa26fc, 0x4282317a, 0xc2a48a29,
    0x40fa26fc, 0x4282317a, 0x00000000, 0x00000000, 0x00000001,
];

pub const R605AZ_539950_REC_0_3: [u32; 13] = [
    0x0000020e, 0xc2a2c7ef, 0x40fa26fb, 0x42849f94, 0xc2a2c7ef, 0x40fa26fb, 0x42849f94, 0xc2a2c7ef,
    0x40fa26fb, 0x42849f94, 0x00000000, 0x00000000, 0x00000001,
];

pub const R605AZ_539950_NONZERO_ADDRS: [u32; 2] = [0x8ae3ec, 0x8ae420];

// ===========================================================================
// 4. sub_4720B0 @ 0x004720B0 -- unlink a node from global singly linked list
// ===========================================================================
//
// head = dword_68A224, each node's first dword is `next`.
//   head == node          -> head = next[node], return node
//   predecessor found     -> next[pred] = next[node], return pred (head intact)
//   not found             -> return 0, head unchanged
// pairfinal list: 23 nodes, head 0x52EF880, last 0x52F48B0 -> 0; all seven
// dumps have 23-node lists (same offsets, different heap base).

pub fn r605az_4720b0_remove<N: FnMut(u32) -> u32, W: FnMut(u32, u32)>(
    head: &mut u32,
    node: u32,
    mut next: N,
    mut set_next: W,
) -> u32 {
    if *head == node {
        let new_head = next(node);
        *head = new_head;
        return node;
    }
    let mut pred = *head;
    while pred != 0 {
        if next(pred) == node {
            let new_next = next(node);
            set_next(pred, new_next);
            return pred;
        }
        pred = next(pred);
    }
    0
}

pub const R605AZ_4720B0_CHAIN_PAIRFINAL: [(u32, u32); 23] = [
    (0x052ef880, 0x052f02b8),
    (0x052f02b8, 0x052ef000),
    (0x052ef000, 0x052ee790),
    (0x052ee790, 0x052f0d28),
    (0x052f0d28, 0x052f1778),
    (0x052f1778, 0x052f3458),
    (0x052f3458, 0x052f2a60),
    (0x052f2a60, 0x052f3e90),
    (0x052f3e90, 0x052f21d8),
    (0x052f21d8, 0x052f5120),
    (0x052f5120, 0x052f5b20),
    (0x052f5b20, 0x052f64f8),
    (0x052f64f8, 0x052f6f30),
    (0x052f6f30, 0x052fadf8),
    (0x052fadf8, 0x052f7980),
    (0x052f7980, 0x052f83c0),
    (0x052f83c0, 0x052f8c28),
    (0x052f8c28, 0x052f9490),
    (0x052f9490, 0x052f9d08),
    (0x052f9d08, 0x052fa580),
    (0x052fa580, 0x052fb840),
    (0x052fb840, 0x052f48b0),
    (0x052f48b0, 0x00000000),
];

pub const R605AZ_4720B0_HEADS: [u32; 7] = [
    0x052ef880, 0x0295f880, 0x02a0f880, 0x0297f880, 0x0295f880, 0x0295f880, 0x028df880,
];

pub const R605AZ_4720B0_CHAIN_LEN: usize = 23;

// ===========================================================================
// 5. sub_55C450 @ 0x0055C450 -- display-mode apply step
// ===========================================================================
//
// EAX = index argument, then sub_55BCF0() normalises display flags and sets
// dword_5C3908=7 (verified by oracle on all seven dumps: state 1 -> 7).
// If sub_55BED0(...) is false: dword_5C3908=0 and return 0.
// Else clamp index to -1 when index<0 or index>=dword_9ED658 (unsigned
// compare in asm; both signed here), call sub_55BA70(EAX=0x465, EDX=index),
// pass (msg_result == 0) as EDX to sub_55BE30, and return 1 only when
// dword_5C3908==7 and that flag is 1.

pub const R605AZ_55C450_MSG_CODE: u32 = 0x465;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R605Az55c450Outcome {
    pub ret: i32,
    pub clamped: i32,
    pub message: Option<u32>,
    pub sync_flag: Option<i32>,
    pub state_after: u32,
}

/// `state_after_bcf0` is dword_5C3908 after the normalising sub_55BCF0 call
/// (7 on the dump route).  `message_return` is the EAX returned by
/// sub_55BA70 (the retail code only tests whether it is zero).
pub fn r605az_55c450_step(
    accepted: bool,
    index: i32,
    mode_count: i32,
    message_return: i32,
    state_after_bcf0: u32,
) -> R605Az55c450Outcome {
    if !accepted {
        return R605Az55c450Outcome {
            ret: 0,
            clamped: index,
            message: None,
            sync_flag: None,
            state_after: 0,
        };
    }
    let mut clamped = index;
    if clamped < 0 || clamped >= mode_count {
        clamped = -1;
    }
    let sync = i32::from(message_return == 0);
    let ret = i32::from(state_after_bcf0 == 7 && sync != 0);
    R605Az55c450Outcome {
        ret,
        clamped,
        message: Some(R605AZ_55C450_MSG_CODE),
        sync_flag: Some(sync),
        state_after: state_after_bcf0,
    }
}

pub const R605AZ_55C450_5C3908: [u32; 7] = [
    0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
];

pub const R605AZ_55C450_5C3934: [u32; 7] = [
    0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000005, 0x00000001,
];

pub const R605AZ_55C450_5C3938: [u32; 7] = [
    0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002,
];

pub const R605AZ_55C450_9ED650: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

pub const R605AZ_55C450_9ED658: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

pub const R605AZ_55C450_9ED664: [u32; 7] = [
    0x00000280, 0x00000280, 0x00000280, 0x00000280, 0x00000280, 0x00000280, 0x00000280,
];

pub const R605AZ_55C450_9ED668: [u32; 7] = [
    0x000001e0, 0x000001e0, 0x000001e0, 0x000001e0, 0x000001e0, 0x000001e0, 0x000001e0,
];

pub const R605AZ_55C450_9EDAB1: [u8; 7] = [0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01];

// ===========================================================================
// 6. sub_5880D0 @ 0x005880D0 -- LSB-first bit-reader primitive
// ===========================================================================
//
// a1 = {u8* cursor, u32 bitbuf, u32 bitcount}; EDX = n bits.
// mask = dword_5C8F90[n]; result = bitbuf & mask; bitbuf >>= n;
// count -= n; if count < 8: bitbuf |= *cursor << count; cursor++;
// count += 8.  Return result.

pub const R605AZ_5880D0_MASKS: [u32; 9] = [0, 1, 3, 7, 15, 31, 63, 127, 255];

pub fn r605az_5880d0_read(
    bytes: &[u8],
    pos: &mut usize,
    buf: &mut u32,
    bits: &mut u32,
    n: u32,
) -> u32 {
    let mask = R605AZ_5880D0_MASKS[n as usize];
    let value = *buf & mask;
    *buf >>= n;
    *bits -= n;
    if *bits < 8 {
        let byte = u32::from(bytes[*pos]);
        *pos += 1;
        *buf |= byte << *bits;
        *bits += 8;
    }
    value
}

pub const R605AZ_5880D0_STREAM_PAIRFINAL: [u8; 56] = [
    0x44, 0x4e, 0x49, 0x57, 0x80, 0x02, 0x00, 0x00, 0xe0, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x80, 0x02, 0x00, 0x00, 0xe0, 0x01, 0x00, 0x00, 0x10, 0x78, 0x01, 0x00,
    0x20, 0x60, 0x3c, 0x0e, 0x00, 0x00, 0x00, 0x00, 0x00, 0x05, 0x00, 0x00, 0xa8, 0x00, 0x2e, 0x05,
    0x30, 0x08, 0x2e, 0x05, 0x00, 0x00, 0x00, 0x00,
];

pub const R605AZ_5880D0_STREAM_DIALOG: [u8; 56] = [
    0x44, 0x4e, 0x49, 0x57, 0x80, 0x02, 0x00, 0x00, 0xe0, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x80, 0x02, 0x00, 0x00, 0xe0, 0x01, 0x00, 0x00, 0x10, 0x78, 0x01, 0x00,
    0x20, 0xe0, 0x54, 0x07, 0x00, 0x00, 0x00, 0x00, 0x00, 0x05, 0x00, 0x00, 0xa8, 0x00, 0x95, 0x02,
    0x30, 0x08, 0x95, 0x02, 0x00, 0x00, 0x00, 0x00,
];

pub const R605AZ_5880D0_SEQ: [u32; 62] = [
    6, 6, 6, 6, 6, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8,
    8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 4, 5, 5,
];

pub const R605AZ_5880D0_OUT_PAIRFINAL: [u32; 62] = [
    4, 57, 20, 18, 23, 1, 16, 2, 0, 0, 0, 0, 16, 7, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 160, 0, 0,
    0, 120, 0, 0, 0, 4, 94, 0, 0, 8, 24, 143, 3, 0, 0, 0, 0, 64, 1, 0, 0, 42, 128, 75, 1, 12, 130,
    75, 1, 0, 0, 0, 0,
];

pub const R605AZ_5880D0_OUT_DIALOG: [u32; 62] = [
    4, 57, 20, 18, 23, 1, 16, 2, 0, 0, 0, 0, 16, 7, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 160, 0, 0,
    0, 120, 0, 0, 0, 4, 94, 0, 0, 8, 56, 213, 1, 0, 0, 0, 0, 64, 1, 0, 0, 42, 64, 165, 0, 12, 66,
    165, 0, 0, 0, 0, 0,
];

pub const R605AZ_5880D0_OUT_FNV64_PAIRFINAL: u64 = 0x13152929d168e1e6;

pub const R605AZ_5880D0_OUT_FNV64_DIALOG: u64 = 0x88cfdd40ab89c19e;

pub const R605AZ_5880D0_WIDTHS_OUT: [u32; 8] = [0, 2, 0, 9, 19, 18, 58, 5];

// ===========================================================================
// 7. sub_4EDB40 @ 0x004EDB40 -- substring search over 64-byte name slots
// ===========================================================================
//
// EAX = table pointer, EDX = needle C string (NULL -> -1).  count =
// *(i32*)(table+0x58); slots start at table+0xA28, stride 64, NUL-terminated
// 64-byte cells.  For i in 0..count: call strstr_(slot, needle); the first
// non-null result returns i.  No match (or count<=0, NULL needle) -> -1.

pub const R605AZ_4EDB40_COUNT_OFFSET: u32 = 0x58;
pub const R605AZ_4EDB40_NAMES_OFFSET: u32 = 0xA28;
pub const R605AZ_4EDB40_STRIDE: usize = 64;

fn r605az_slot_contains(hay: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() {
        return true;
    }
    hay.windows(needle.len()).any(|w| w == needle)
}

/// `slots` must hold the 64-byte, NUL-terminated cells at table+0xA28.
pub fn r605az_4edb40_find_slots(slots: &[[u8; 64]], count: i32, needle: Option<&[u8]>) -> i32 {
    let Some(needle) = needle else {
        return -1;
    };
    if count <= 0 {
        return -1;
    }
    let limit = (count as usize).min(slots.len());
    for (i, slot) in slots.iter().take(limit).enumerate() {
        let len = slot.iter().position(|&b| b == 0).unwrap_or(64);
        if r605az_slot_contains(&slot[..len], needle) {
            return i as i32;
        }
    }
    -1
}

pub const R605AZ_4EDB40_R0_NAMES: [&str; 15] = [
    "HWYN",
    "HWYN",
    "TRYN5",
    "TRYN5",
    "TRYN5",
    "TRYN5",
    "POYN3",
    "POYN3",
    "HWYN350",
    "HWYN350",
    "RWYN3",
    "RWYN3",
    ":LICENSE EURO",
    ":LICLOW",
    ":LICMED",
];

pub const R605AZ_4EDB40_R1_NAMES: [&str; 15] = [
    "PYYN250",
    "PWYN350",
    "PWYN350",
    "PYYN250",
    "PYYN350",
    "HWYN550",
    "HWYN550",
    "PYYN350",
    "TRYN650",
    "RWYN550",
    ":LICENSE_EURO",
    ":LICMED",
    ":LICLOW",
    "TRYN650",
    "RWYN550",
];

pub const R605AZ_4EDB40_R2_NAMES: [&str; 15] = [
    "HWYN5",
    "PYYN3",
    "HWYN5",
    "HWYN5",
    "PYYN3",
    "HWYN5",
    "TRYN5",
    "BRYN5",
    "RWYN550",
    "RWYN5",
    "BRYN5",
    "TRYN5",
    ":LICLOW",
    ":LICMED",
    ":LICENSE-_EURO",
];

pub const R605AZ_4EDB40_R3_NAMES: [&str; 15] = [
    "HWYN",
    "HWYN",
    "TRYN5",
    "TRYN5",
    "TRYN5",
    "TRYN5",
    "POYN3",
    "POYN3",
    "HWYN350",
    "HWYN350",
    "RWYN3",
    "RWYN3",
    ":LICENSE EURO",
    ":LICLOW",
    ":LICMED",
];

pub const R605AZ_4EDB40_R4_NAMES: [&str; 15] = [
    "HWYN550",
    "HWYN550",
    "HWYN350",
    "HWYN350",
    "TRYN550",
    "POYN450",
    "TRYN550",
    "POYN450",
    "BRYN550",
    "BRYN550",
    "RWYN350",
    "RWYN350",
    ":LICENSE EURO",
    ":LICMED",
    ":LICLOW",
];

pub const R605AZ_4EDB40_R5_NAMES: [&str; 16] = [
    "POYN350",
    "HWYN250",
    "HWYN450",
    "HWYN450",
    "HWYN450",
    "HWYN450",
    "POYN350",
    "HWYN250",
    "TRYN550",
    "RWYN350",
    ":LICENSE_EURO",
    ":LICMED",
    ":LICLOW",
    "RWYN350",
    "TRYN550",
    "BRYN350",
];

pub const R605AZ_4EDB40_R6_NAMES: [&str; 15] = [
    "HWYN",
    "HWYN",
    "TRYN5",
    "TRYN5",
    "TRYN5",
    "TRYN5",
    "POYN3",
    "POYN3",
    "HWYN350",
    "HWYN350",
    "RWYN3",
    "RWYN3",
    ":LICENSE EURO",
    ":LICLOW",
    ":LICMED",
];

pub const R605AZ_4EDB40_R7_NAMES: [&str; 15] = [
    "HWYN5",
    "PYYN3",
    "HWYN5",
    "HWYN5",
    "PYYN3",
    "HWYN5",
    "TRYN5",
    "BRYN5",
    "RWYN550",
    "RWYN5",
    "BRYN5",
    "TRYN5",
    ":LICLOW",
    ":LICMED",
    ":LICENSE-_EURO",
];

pub const R605AZ_4EDB40_RESULTS: [[i32; 10]; 8] = [
    [12, 14, 13, 12, -1, 2, 0, -1, 0, -1],
    [10, 11, 12, -1, 10, 5, 5, -1, 0, -1],
    [14, 13, 12, -1, -1, 0, 0, -1, 0, -1],
    [12, 14, 13, 12, -1, 2, 0, -1, 0, -1],
    [12, 13, 14, 12, -1, 0, 0, -1, 0, -1],
    [10, 11, 12, -1, 10, 8, 1, -1, 0, -1],
    [12, 14, 13, 12, -1, 2, 0, -1, 0, -1],
    [14, 13, 12, -1, -1, 0, 0, -1, 0, -1],
];

pub const R605AZ_4EDB40_NEEDLES: [&str; 10] = [
    "<LICENSE>",
    "<LICMED>",
    "<LICLOW>",
    "<LICENSE EURO>",
    "<LICENSE_EURO>",
    "YN5",
    "HWYN",
    "NOPE",
    "<empty>",
    "<null>",
];

// ===========================================================================
// 8. sub_488A90 @ 0x00488A90 -- walk a row's child list to index a2
// ===========================================================================
//
// EAX = row address, EDX = index.  node = *(u32*)(row+4); if node==0 return
// 0.  for (i=0; i!=index && *node!=0; ++i) node=*node; return (i==index) ?
// node : 0.  A short list therefore returns 0 unless the last existing index
// equals the request; negative/large indices return 0.

pub fn r605az_488a90_walk<N: Fn(u32) -> u32>(first_child: u32, index: i32, next: N) -> u32 {
    if first_child == 0 {
        return 0;
    }
    let mut i = 0i32;
    let mut node = first_child;
    while i != index && next(node) != 0 {
        node = next(node);
        i += 1;
    }
    if i == index {
        node
    } else {
        0
    }
}

pub const R605AZ_488A90_LIST: u32 = 0x006d70cc;

pub const R605AZ_488A90_ROW_COUNT: u32 = 2;

pub const R605AZ_488A90_ROW_IDS_PTR: u32 = 0x067e4d78;

pub const R605AZ_488A90_COL_HEAD: u32 = 0x0686b378;

pub const R605AZ_488A90_ROW_IDS: [u32; 2] = [0, 1];

pub const R605AZ_488A90_ROW_HEAD: u32 = 0x067e4ee0;

pub const R605AZ_488A90_ROW0: u32 = 0x067e4ee0;

pub const R605AZ_488A90_ROW1: u32 = 0x067e4e40;

pub const R605AZ_488A90_ROW0_CHILDREN: [u32; 4] = [0x067e4ec0, 0x067e4ea0, 0x067e4e80, 0x067e4e60];

pub const R605AZ_488A90_ROW1_CHILDREN: [u32; 4] = [0x067e4e20, 0x067e4e00, 0x067e4de0, 0x067e4dc0];

pub const R605AZ_488A90_ROW0_FLAGS: [u32; 4] = [0, 0, 1, 1];

pub const R605AZ_488A90_ROW1_FLAGS: [u32; 4] = [0, 0, 1, 1];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn fnv16(words: &[u16]) -> u64 {
        let mut bytes = Vec::with_capacity(words.len() * 2);
        for w in words {
            bytes.extend_from_slice(&w.to_le_bytes());
        }
        r605az_fnv1a64(&bytes)
    }

    fn fnv32(words: &[u32]) -> u64 {
        let mut bytes = Vec::with_capacity(words.len() * 4);
        for w in words {
            bytes.extend_from_slice(&w.to_le_bytes());
        }
        r605az_fnv1a64(&bytes)
    }

    #[test]
    fn r605az_code_pins_match_all_seven_dump_hashes() {
        assert_eq!(
            r605az_fnv1a64(&R605AZ_54CDF0_CODE),
            R605AZ_54CDF0_CODE_FNV1A64
        );
        assert_eq!(
            r605az_fnv1a64(&R605AZ_56B800_CODE),
            R605AZ_56B800_CODE_FNV1A64
        );
        assert_eq!(
            r605az_fnv1a64(&R605AZ_539950_CODE),
            R605AZ_539950_CODE_FNV1A64
        );
        assert_eq!(
            r605az_fnv1a64(&R605AZ_4720B0_CODE),
            R605AZ_4720B0_CODE_FNV1A64
        );
        assert_eq!(
            r605az_fnv1a64(&R605AZ_55C450_CODE),
            R605AZ_55C450_CODE_FNV1A64
        );
        assert_eq!(
            r605az_fnv1a64(&R605AZ_5880D0_CODE),
            R605AZ_5880D0_CODE_FNV1A64
        );
        assert_eq!(
            r605az_fnv1a64(&R605AZ_4EDB40_CODE),
            R605AZ_4EDB40_CODE_FNV1A64
        );
        assert_eq!(
            r605az_fnv1a64(&R605AZ_488A90_CODE),
            R605AZ_488A90_CODE_FNV1A64
        );
        assert_eq!(
            [
                R605AZ_54CDF0_CODE.len(),
                R605AZ_56B800_CODE.len(),
                R605AZ_539950_CODE.len(),
                R605AZ_4720B0_CODE.len(),
                R605AZ_55C450_CODE.len(),
                R605AZ_5880D0_CODE.len(),
                R605AZ_4EDB40_CODE.len(),
                R605AZ_488A90_CODE.len(),
            ],
            [94, 94, 93, 92, 91, 90, 89, 88]
        );
        assert_eq!(&R605AZ_54CDF0_CODE[..5], &[0x53, 0x51, 0x52, 0x56, 0x57]);
        assert_eq!(&R605AZ_56B800_CODE[..5], &[0x51, 0x56, 0x57, 0x55, 0x89]);
        assert_eq!(&R605AZ_539950_CODE[..5], &[0x51, 0x55, 0x89, 0xe5, 0x83]);
        assert_eq!(&R605AZ_4720B0_CODE[..5], &[0x51, 0x52, 0x55, 0x89, 0xe5]);
        assert_eq!(&R605AZ_55C450_CODE[..4], &[0x52, 0x89, 0xc2, 0xe8]);
        assert_eq!(&R605AZ_5880D0_CODE[..4], &[0x53, 0x51, 0x56, 0x57]);
        assert_eq!(&R605AZ_4EDB40_CODE[..5], &[0x51, 0x55, 0x89, 0xe5, 0x83]);
        assert_eq!(&R605AZ_488A90_CODE[..5], &[0x51, 0x55, 0x89, 0xe5, 0x83]);
        // Every SHA-256 pin is a 64-hex-digit literal from the dump code.
        assert!(R605AZ_CODE_SHA256.iter().all(|s| s.len() == 64));
    }

    struct Az54Host {
        calls: Vec<&'static str>,
        object: u32,
        allocated: Option<i32>,
        header_arg: Option<u32>,
        capture_arg: Option<u32>,
        restored_same: bool,
    }

    impl Az54Host {
        fn new(object: u32) -> Self {
            Self {
                calls: Vec::new(),
                object,
                allocated: None,
                header_arg: None,
                capture_arg: None,
                restored_same: false,
            }
        }
    }

    fn expected_54cdf0_saved() -> [u8; 112] {
        let mut exp = [0u8; 112];
        exp[..56].copy_from_slice(&R605AZ_54CDF0_BLOCK_5C4470);
        exp[56..].copy_from_slice(&R605AZ_54CDF0_BLOCK_5C44A8);
        exp
    }

    impl R605Az54cdf0Host for Az54Host {
        fn allocate(&mut self, size: i32) -> u32 {
            self.calls.push("alloc");
            self.allocated = Some(size);
            self.object
        }
        fn write_header(&mut self, object: u32) {
            self.calls.push("header");
            self.header_arg = Some(object);
        }
        fn save_state(&mut self, buffer: &mut [u8; 112]) {
            self.calls.push("save");
            *buffer = expected_54cdf0_saved();
        }
        fn prepare_capture(&mut self) {
            self.calls.push("prepare");
        }
        fn capture(&mut self, argument: u32) -> u32 {
            self.calls.push("capture");
            self.capture_arg = Some(argument);
            0x1234
        }
        fn restore_state(&mut self, buffer: &[u8; 112]) {
            self.calls.push("restore");
            self.restored_same = *buffer == expected_54cdf0_saved();
        }
        fn release(&mut self, object: u32) {
            self.calls.push("release");
            assert_eq!(object, 0x1001E000);
        }
    }

    #[test]
    fn r605az_54cdf0_flow_matches_dump_tga_state_and_oracle_calls() {
        assert_eq!(R605AZ_54CDF0_BPP_BYTE, 16);
        assert_eq!(R605AZ_54CDF0_5C44C4, 0x00017810);
        assert_eq!(R605AZ_54CDF0_DISPLAY_FIELDS, [0; 5]);
        let rect = R605AzDisplayRect::dump_state();
        assert_eq!(rect.padded_bpp(), 16);
        assert_eq!(r605az_54cbf0_size(&rect), 18);
        assert_eq!(r605az_54cc50_header(&rect), R605AZ_54CDF0_TGA_HEADER);
        assert_eq!(R605AZ_54CDF0_TGA_HEADER[1], 0);
        assert_eq!(R605AZ_54CDF0_TGA_HEADER[2], 2);
        assert_eq!(R605AZ_54CDF0_TGA_HEADER[16], 0x10);
        assert_eq!(R605AZ_54CDF0_TGA_HEADER[17], 0x20);
        assert_eq!(R605AZ_54CDF0_FMT_STRINGS[0], "c:\\%02d\\%04d.tga");
        assert_eq!(R605AZ_54CDF0_FMT_STRINGS[1], "c:\\T%02d\\%04d.tga");
        assert_eq!(&R605AZ_54CDF0_BLOCK_5C4470[..28], &[0u8; 28]);
        assert_eq!(
            u32::from_le_bytes(R605AZ_54CDF0_BLOCK_5C4470[28..32].try_into().unwrap()),
            0x00017810
        );
        assert_eq!(&R605AZ_54CDF0_BLOCK_5C4470[32..48], &[0u8; 16]);
        assert_eq!(
            u32::from_le_bytes(R605AZ_54CDF0_BLOCK_5C4470[48..52].try_into().unwrap()),
            0x052E0830
        );
        assert_eq!(&R605AZ_54CDF0_BLOCK_5C4470[52..56], &[0u8; 4]);
        assert_eq!(
            u32::from_le_bytes(R605AZ_54CDF0_BLOCK_5C44A8[..4].try_into().unwrap()),
            0x57494E44
        );
        assert_eq!(
            u32::from_le_bytes(R605AZ_54CDF0_BLOCK_5C44A8[4..8].try_into().unwrap()),
            640
        );
        assert_eq!(
            u32::from_le_bytes(R605AZ_54CDF0_BLOCK_5C44A8[8..12].try_into().unwrap()),
            480
        );
        assert_eq!(
            u32::from_le_bytes(R605AZ_54CDF0_BLOCK_5C44A8[20..24].try_into().unwrap()),
            640
        );
        assert_eq!(
            u32::from_le_bytes(R605AZ_54CDF0_BLOCK_5C44A8[24..28].try_into().unwrap()),
            480
        );
        assert_eq!(
            u32::from_le_bytes(R605AZ_54CDF0_BLOCK_5C44A8[28..32].try_into().unwrap()),
            0x00017810
        );

        let mut host = Az54Host::new(0x1001E000);
        let ret = r605az_54cdf0_flow(&mut host, 0x1001C000, 18);
        assert_eq!(ret, 0x1234);
        assert_eq!(
            host.calls,
            ["alloc", "header", "save", "prepare", "capture", "restore", "release"]
        );
        assert_eq!(host.allocated, Some(18));
        assert_eq!(host.header_arg, Some(0x1001E000));
        assert_eq!(host.capture_arg, Some(0x1001C000));
        assert!(host.restored_same);

        let mut null_host = Az54Host::new(0);
        assert_eq!(r605az_54cdf0_flow(&mut null_host, 0x1001C000, 18), 0);
        assert_eq!(null_host.calls, ["alloc"]);
        assert_eq!(null_host.allocated, Some(18));
    }

    #[test]
    fn r605az_56b800_matches_dump_palette_oracle() {
        assert_eq!(R605AZ_56B800_PALETTE_PAIRFINAL[0], 0);
        assert_eq!(R605AZ_56B800_PALETTE_PAIRFINAL[1], 0x1f000000);
        assert_eq!(R605AZ_56B800_PALETTE_PAIRFINAL[8], 0xff000000);
        assert_eq!(R605AZ_56B800_PALETTE_PAIRFINAL[9], 0xff242424);
        assert_eq!(r605az_56b800_word(0), 0);
        assert_eq!(r605az_56b800_word(0x1f000000), 0); // below the 0x40000000 gate
        assert_eq!(r605az_56b800_word(0xff000000), 1); // gated in, zero -> 1
        assert_eq!(r605az_56b800_word(0xff242424), 8484);
        assert_eq!(r605az_56b800_word(0xffffffff), 0xffff);

        let mut dst = [0u16; 256];
        let ret = r605az_56b800_run(&R605AZ_56B800_PALETTE_PAIRFINAL, &mut dst, 256, 0xA1133C);
        assert_eq!(ret, 0xffff);
        assert_eq!(&dst[..24], &R605AZ_56B800_FIRST24_PAIRFINAL);
        assert_eq!(fnv16(&dst), R605AZ_56B800_OUT_FNV64_PAIRFINAL);
        assert_eq!(
            dst.iter().filter(|&&x| x == 1).count(),
            R605AZ_56B800_ONES_PAIRFINAL
        );
        assert_eq!(
            dst.iter().filter(|&&x| x == 0).count(),
            R605AZ_56B800_ZEROS_PAIRFINAL
        );
        assert_eq!(
            &dst[9..16],
            &[8484, 19017, 27501, 38034, 46518, 57051, 65535]
        );

        let mut dst2 = [0u16; 256];
        let ret2 = r605az_56b800_run(&R605AZ_56B800_PALETTE_DIALOG, &mut dst2, 256, 0xA1133C);
        assert_eq!(ret2, 0xffff);
        assert_eq!(&dst2[..24], &R605AZ_56B800_FIRST24_DIALOG);
        assert_eq!(fnv16(&dst2), R605AZ_56B800_OUT_FNV64_DIALOG);
        assert_eq!(
            dst2.iter().filter(|&&x| x == 1).count(),
            R605AZ_56B800_ONES_DIALOG
        );
        assert_eq!(
            dst2.iter().filter(|&&x| x == 0).count(),
            R605AZ_56B800_ZEROS_DIALOG
        );
    }

    #[test]
    fn r605az_539950_matches_dump_bank_record_clears() {
        let addr = r605az_539950_record(0, 2);
        assert_eq!(addr, 0x8AE3EC);
        assert_eq!(R605AZ_539950_NONZERO_ADDRS, [0x8AE3EC, 0x8AE420]);
        assert_eq!(r605az_539950_record(0xF2, 1), 0x8AE558);
        assert_eq!(R605AZ_539950_REC_0_2[12], 1);
        assert_eq!(R605AZ_539950_REC_0_3[12], 1);
        assert_eq!(R605AZ_539950_REC_0_2[0], 0x20E);
        assert_eq!(R605AZ_539950_REC_0_3[0], 0x20E);
        assert_ne!(R605AZ_539950_REC_0_2[1], R605AZ_539950_REC_0_3[1]);

        let mut cells: BTreeMap<u32, u32> = BTreeMap::new();
        for (i, &w) in R605AZ_539950_REC_0_2.iter().enumerate() {
            cells.insert(addr + 4 * i as u32, w);
        }
        for (i, &w) in R605AZ_539950_REC_0_3.iter().enumerate() {
            cells.insert(0x8AE420 + 4 * i as u32, w);
        }
        let ret = r605az_539950_apply(0, 2, |a, v| {
            cells.insert(a, v);
        });
        assert_eq!(ret, 0x8AE3EC);
        for i in 0..13 {
            let expected = if i >= 11 { 0 } else { R605AZ_539950_REC_0_2[i] };
            assert_eq!(cells[&(addr + 4 * i as u32)], expected, "word {i}");
        }
        // The neighbouring (a1=0, a2=3) record still holds its observed +48=1.
        assert_eq!(cells[&(0x8AE420 + 0x30)], 1);
        assert_eq!(cells[&(0x8AE420 + 0x2C)], 0);

        // Clearing the second pairfinal record leaves the first one intact.
        let ret2 = r605az_539950_apply(0, 3, |a, v| {
            cells.insert(a, v);
        });
        assert_eq!(ret2, 0x8AE420);
        assert_eq!(cells[&(0x8AE420 + 0x30)], 0);
        assert_eq!(cells[&(0x8AE3EC + 0x30)], 0);
    }

    fn next_in(chain: &[(u32, u32)], a: u32) -> u32 {
        chain.iter().find(|p| p.0 == a).map(|p| p.1).unwrap_or(0)
    }

    fn remove_scenario(chain: &[(u32, u32)], node: u32) -> (u32, u32, Vec<(u32, u32)>) {
        let mut head = chain[0].0;
        let mut changed: Vec<(u32, u32)> = Vec::new();
        let ret = r605az_4720b0_remove(
            &mut head,
            node,
            |a| next_in(chain, a),
            |a, v| changed.push((a, v)),
        );
        let mut after = chain.to_vec();
        for (a, v) in changed {
            let entry = after.iter_mut().find(|p| p.0 == a).unwrap();
            entry.1 = v;
        }
        (ret, head, after)
    }

    #[test]
    fn r605az_4720b0_matches_dump_linked_list_removals() {
        let chain = &R605AZ_4720B0_CHAIN_PAIRFINAL;
        assert_eq!(chain.len(), 23);
        assert_eq!(R605AZ_4720B0_CHAIN_LEN, chain.len());
        assert_eq!(R605AZ_4720B0_HEADS.len(), 7);
        assert_eq!(R605AZ_4720B0_HEADS[0], chain[0].0);
        assert!(R605AZ_4720B0_HEADS.iter().all(|&h| h != 0));
        assert_eq!(chain[0], (0x52EF880, 0x52F02B8));
        assert_eq!(chain[22], (0x52F48B0, 0));
        assert_eq!(next_in(chain, chain[22].0), 0);

        // Removing the head returns it and advances dword_68A224.
        let (ret, head, after) = remove_scenario(chain, chain[0].0);
        assert_eq!(ret, chain[0].0);
        assert_eq!(head, chain[1].0);
        assert_eq!(after, chain.to_vec());

        // Removing the second node returns the predecessor and rewires its next.
        let (ret, head, after) = remove_scenario(chain, chain[1].0);
        assert_eq!(ret, chain[0].0);
        assert_eq!(head, chain[0].0);
        assert_eq!(after[0].1, chain[2].0);
        for i in 1..23 {
            assert_eq!(after[i], chain[i], "node {i}");
        }

        // Removing the tail returns the previous node, whose next becomes 0.
        let (ret, head, after) = remove_scenario(chain, chain[22].0);
        assert_eq!(ret, chain[21].0);
        assert_eq!(head, chain[0].0);
        assert_eq!(after[21].1, 0);
        assert_eq!(after[22], chain[22]);
        for i in 0..21 {
            assert_eq!(after[i], chain[i], "node {i}");
        }

        // An observed non-list pointer (racer 0 at 0x661D98) is not unlinked.
        let (ret, head, after) = remove_scenario(chain, 0x661D98);
        assert_eq!(ret, 0);
        assert_eq!(head, chain[0].0);
        assert_eq!(after, chain.to_vec());
    }

    fn slots_of(names: &[&str]) -> Vec<[u8; 64]> {
        names
            .iter()
            .map(|s| {
                let mut slot = [0u8; 64];
                slot[..s.len()].copy_from_slice(s.as_bytes());
                slot
            })
            .collect()
    }

    #[test]
    fn r605az_4edb40_matches_dump_racer_fce_name_tables() {
        assert_eq!(R605AZ_4EDB40_COUNT_OFFSET, 0x58);
        assert_eq!(R605AZ_4EDB40_NAMES_OFFSET, 0xA28);
        assert_eq!(R605AZ_4EDB40_STRIDE, 64);
        assert_eq!(R605AZ_4EDB40_R0_NAMES.len(), 15);
        assert_eq!(R605AZ_4EDB40_R5_NAMES.len(), 16);
        assert_eq!(R605AZ_4EDB40_R0_NAMES[12], ":LICENSE EURO");
        assert_eq!(R605AZ_4EDB40_R1_NAMES[10], ":LICENSE_EURO");

        let tables: [&[&str]; 8] = [
            &R605AZ_4EDB40_R0_NAMES[..],
            &R605AZ_4EDB40_R1_NAMES[..],
            &R605AZ_4EDB40_R2_NAMES[..],
            &R605AZ_4EDB40_R3_NAMES[..],
            &R605AZ_4EDB40_R4_NAMES[..],
            &R605AZ_4EDB40_R5_NAMES[..],
            &R605AZ_4EDB40_R6_NAMES[..],
            &R605AZ_4EDB40_R7_NAMES[..],
        ];
        let needles: [Option<&[u8]>; 10] = [
            Some(b":LICENSE"),
            Some(b":LICMED"),
            Some(b":LICLOW"),
            Some(b":LICENSE EURO"),
            Some(b":LICENSE_EURO"),
            Some(b"YN5"),
            Some(b"HWYN"),
            Some(b"NOPE"),
            Some(b""),
            None,
        ];
        for (ri, names) in tables.iter().enumerate() {
            let slots = slots_of(names);
            let count = names.len() as i32;
            for (ni, needle) in needles.iter().enumerate() {
                let got = r605az_4edb40_find_slots(&slots, count, *needle);
                assert_eq!(got, R605AZ_4EDB40_RESULTS[ri][ni], "racer {ri} needle {ni}");
            }
            assert_eq!(r605az_4edb40_find_slots(&slots, -1, Some(b"HWYN")), -1);
            assert_eq!(r605az_4edb40_find_slots(&slots, 0, Some(b"")), -1);
        }
        // First-match semantics and the count bound on observed racer 0 names.
        let r0 = slots_of(&R605AZ_4EDB40_R0_NAMES);
        assert_eq!(r605az_4edb40_find_slots(&r0, 15, Some(b"YN5")), 2);
        assert_eq!(r605az_4edb40_find_slots(&r0, 15, Some(b":LICENSE")), 12);
        assert_eq!(r605az_4edb40_find_slots(&r0, 13, Some(b":LICENSE")), 12);
        assert_eq!(r605az_4edb40_find_slots(&r0, 12, Some(b":LICENSE")), -1);
        let r1 = slots_of(&R605AZ_4EDB40_R1_NAMES);
        assert_eq!(r605az_4edb40_find_slots(&r1, 15, Some(b":LICENSE")), 10);
        assert_eq!(
            r605az_4edb40_find_slots(&r1, 15, Some(b":LICENSE EURO")),
            -1
        );
    }

    #[test]
    fn r605az_55c450_matches_dump_globals_and_clamp_oracle() {
        assert_eq!(R605AZ_55C450_5C3908, [1u32; 7]);
        assert_eq!(R605AZ_55C450_5C3934, [1, 1, 1, 1, 1, 5, 1]);
        assert_eq!(R605AZ_55C450_5C3938, [2u32; 7]);
        assert_eq!(R605AZ_55C450_9ED650, [0u32; 7]);
        assert_eq!(R605AZ_55C450_9ED658, [0u32; 7]);
        assert_eq!(R605AZ_55C450_9ED664, [640u32; 7]);
        assert_eq!(R605AZ_55C450_9ED668, [480u32; 7]);
        assert_eq!(R605AZ_55C450_9EDAB1, [1u8; 7]);

        let accepted = r605az_55c450_step(true, 3, 0, 0, 7);
        assert_eq!(accepted.ret, 1);
        assert_eq!(accepted.clamped, -1);
        assert_eq!(accepted.message, Some(0x465));
        assert_eq!(accepted.sync_flag, Some(1));
        assert_eq!(accepted.state_after, 7);

        let negative = r605az_55c450_step(true, -5, 0, 0, 7);
        assert_eq!(
            (
                negative.ret,
                negative.clamped,
                negative.message,
                negative.sync_flag
            ),
            (1, -1, Some(0x465), Some(1))
        );
        let msg_failed = r605az_55c450_step(true, 0, 0, 1, 7);
        assert_eq!(msg_failed.ret, 0);
        assert_eq!(msg_failed.clamped, -1);
        assert_eq!(msg_failed.sync_flag, Some(0));
        let rejected = r605az_55c450_step(false, 0, 0, 0, 7);
        assert_eq!(rejected.ret, 0);
        assert_eq!(rejected.message, None);
        assert_eq!(rejected.sync_flag, None);
        assert_eq!(rejected.state_after, 0);
        let in_range = r605az_55c450_step(true, 2, 3, 0, 7);
        assert_eq!((in_range.ret, in_range.clamped), (1, 2));
        let at_limit = r605az_55c450_step(true, 3, 3, 0, 7);
        assert_eq!((at_limit.ret, at_limit.clamped), (1, -1));
        assert_eq!(r605az_55c450_step(true, 0, 3, 0, 6).ret, 0);
    }

    #[test]
    fn r605az_5880d0_matches_dump_masks_and_bitstream_oracle() {
        assert_eq!(R605AZ_5880D0_MASKS, [0, 1, 3, 7, 15, 31, 63, 127, 255]);
        assert_eq!(R605AZ_5880D0_SEQ.len(), 62);

        let mut pos = 1usize;
        let mut buf = u32::from(R605AZ_5880D0_STREAM_PAIRFINAL[0]);
        let mut bits = 8u32;
        let mut out = [0u32; 62];
        for (i, &n) in R605AZ_5880D0_SEQ.iter().enumerate() {
            out[i] = r605az_5880d0_read(
                &R605AZ_5880D0_STREAM_PAIRFINAL,
                &mut pos,
                &mut buf,
                &mut bits,
                n,
            );
        }
        assert_eq!((pos, buf, bits), (56, 0, 8));
        assert_eq!(out, R605AZ_5880D0_OUT_PAIRFINAL);
        assert_eq!(fnv32(&out), R605AZ_5880D0_OUT_FNV64_PAIRFINAL);
        assert_eq!(&out[..8], &[4, 57, 20, 18, 23, 1, 16, 2]);

        let mut pos = 1usize;
        let mut buf = u32::from(R605AZ_5880D0_STREAM_DIALOG[0]);
        let mut bits = 8u32;
        let mut out2 = [0u32; 62];
        for (i, &n) in R605AZ_5880D0_SEQ.iter().enumerate() {
            out2[i] = r605az_5880d0_read(
                &R605AZ_5880D0_STREAM_DIALOG,
                &mut pos,
                &mut buf,
                &mut bits,
                n,
            );
        }
        assert_eq!((pos, buf, bits), (56, 0, 8));
        assert_eq!(out2, R605AZ_5880D0_OUT_DIALOG);
        assert_eq!(fnv32(&out2), R605AZ_5880D0_OUT_FNV64_DIALOG);

        let mut pos = 1usize;
        let mut buf = u32::from(R605AZ_5880D0_STREAM_PAIRFINAL[0]);
        let mut bits = 8u32;
        let mut widths = [0u32; 8];
        for (i, slot) in widths.iter_mut().enumerate() {
            *slot = r605az_5880d0_read(
                &R605AZ_5880D0_STREAM_PAIRFINAL,
                &mut pos,
                &mut buf,
                &mut bits,
                (i + 1) as u32,
            );
        }
        assert_eq!(widths, R605AZ_5880D0_WIDTHS_OUT);
        assert_eq!(widths, [0, 2, 0, 9, 19, 18, 58, 5]);
    }

    #[test]
    fn r605az_488a90_matches_dump_dialog_child_chains() {
        assert_eq!(R605AZ_488A90_LIST, 0x006D70CC);
        assert_eq!(R605AZ_488A90_ROW_COUNT, 2);
        assert_eq!(R605AZ_488A90_ROW_IDS_PTR, 0x67E4D78);
        assert_eq!(R605AZ_488A90_ROW_IDS, [0, 1]);
        assert_eq!(R605AZ_488A90_ROW_HEAD, R605AZ_488A90_ROW0);
        assert_eq!(R605AZ_488A90_COL_HEAD, 0x686B378);
        assert_eq!(R605AZ_488A90_ROW0, 0x67E4EE0);
        assert_eq!(R605AZ_488A90_ROW1, 0x67E4E40);
        assert_eq!(
            R605AZ_488A90_ROW0_CHILDREN,
            [0x67E4EC0, 0x67E4EA0, 0x67E4E80, 0x67E4E60]
        );
        assert_eq!(
            R605AZ_488A90_ROW1_CHILDREN,
            [0x67E4E20, 0x67E4E00, 0x67E4DE0, 0x67E4DC0]
        );
        assert_eq!(R605AZ_488A90_ROW0_FLAGS, [0, 0, 1, 1]);
        assert_eq!(R605AZ_488A90_ROW1_FLAGS, [0, 0, 1, 1]);

        let row0_first = R605AZ_488A90_ROW0_CHILDREN[0];
        let row0_next = |a: u32| -> u32 {
            match R605AZ_488A90_ROW0_CHILDREN.iter().position(|&c| c == a) {
                Some(i) if i + 1 < R605AZ_488A90_ROW0_CHILDREN.len() => {
                    R605AZ_488A90_ROW0_CHILDREN[i + 1]
                }
                _ => 0,
            }
        };
        for (idx, expected) in [
            (0, R605AZ_488A90_ROW0_CHILDREN[0]),
            (1, R605AZ_488A90_ROW0_CHILDREN[1]),
            (2, R605AZ_488A90_ROW0_CHILDREN[2]),
            (3, R605AZ_488A90_ROW0_CHILDREN[3]),
            (4, 0),
        ] {
            assert_eq!(r605az_488a90_walk(row0_first, idx, row0_next), expected);
        }
        assert_eq!(r605az_488a90_walk(row0_first, -1, row0_next), 0);
        assert_eq!(r605az_488a90_walk(row0_first, 5, row0_next), 0);

        let row1_first = R605AZ_488A90_ROW1_CHILDREN[0];
        let row1_next = |a: u32| -> u32 {
            match R605AZ_488A90_ROW1_CHILDREN.iter().position(|&c| c == a) {
                Some(i) if i + 1 < R605AZ_488A90_ROW1_CHILDREN.len() => {
                    R605AZ_488A90_ROW1_CHILDREN[i + 1]
                }
                _ => 0,
            }
        };
        for (idx, expected) in [
            (0, R605AZ_488A90_ROW1_CHILDREN[0]),
            (1, R605AZ_488A90_ROW1_CHILDREN[1]),
            (2, R605AZ_488A90_ROW1_CHILDREN[2]),
            (3, R605AZ_488A90_ROW1_CHILDREN[3]),
            (4, 0),
        ] {
            assert_eq!(r605az_488a90_walk(row1_first, idx, row1_next), expected);
        }
        assert_eq!(r605az_488a90_walk(row1_first, -1, row1_next), 0);
        assert_eq!(
            r605az_488a90_walk(0, 0, |_| panic!("null head must not walk")),
            0
        );
    }
}
