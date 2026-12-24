//! Round 618 Batch FR -- dump-numeric alignment of 14 functions (74-75 B).
//!
//! Evidence: every code byte, direct `call rel32` target and immediate below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! The dump globals/tables quoted in the tests were read through the same kit.
//! No image or perceptual metric is used.
//!
//! Caller contexts (single caller each, from the decompiled export):
//! * 475870 <- 4758C0 (stores the big-endian dword via fwrite_)
//! * 49DE40 <- 49DEE0 (only when dword_729284 != 0; scales a count by 640/screen height)
//! * 4E9C30 <- 500F20 (rotates a steering vector by a3*2pi)
//! * 5150F0 <- 514F50 (resource teardown when 517470(a1)==0; returns 3)
//! * 53C910 <- 53D300 (drops a 0x28-byte slot object, clears it, optional 8AF090 queue)
//! * 57C3F0 <- 57C480 (builds the 13x16 signed Q12 sine-ish lookup table)
//! * 58812C <- 588188 (refills the MSB-first bit reader; shifts at 5C92B8 triples)
//! * 414710 <- 407BA0 (display gate: 4132E0(1), fallback 413EF0/413A80/413330)
//! * 41E940 <- 438750 (frees the seven 5CD0A0 slots)
//! * 42E310 <- 437D00 (maps a 0..127 heading + sign into a 16-bit angle)
//! * 466AB0 <- 466C40 (opcode-4 path, table lookup at 682BF8)
//! * 487110 <- 4AB490 (logo path: seeds 7274E0/E8 and builds the 7274EC resource)
//! * 5105D0 <- 50FF60 (lap-time average from the 852E34 stats object)
//! * 524620 <- 524F80 (dot product of a 3-vector with a2[6..9], stored at +0x74)

#![allow(dead_code)]

pub const R618FR_NAMES: [&str; 14] = [
    "sub_475870",
    "sub_49DE40",
    "sub_4E9C30",
    "sub_5150F0",
    "sub_53C910",
    "sub_57C3F0",
    "sub_58812C",
    "sub_414710",
    "sub_41E940",
    "sub_42E310",
    "sub_466AB0",
    "sub_487110",
    "sub_5105D0",
    "sub_524620",
];

pub const R618FR_EAS: [u32; 14] = [
    0x00475870, 0x0049DE40, 0x004E9C30, 0x005150F0, 0x0053C910, 0x0057C3F0, 0x0058812C, 0x00414710,
    0x0041E940, 0x0042E310, 0x00466AB0, 0x00487110, 0x005105D0, 0x00524620,
];

pub const R618FR_SIZES: [u16; 14] = [74, 74, 74, 74, 74, 74, 74, 75, 75, 75, 75, 75, 75, 75];

pub const R618FR_CODE_SHA256: [&str; 14] = [
    "9b66c98551fc2ea516c0e189322adfe219be067f9df9577c790c0d63a2ee4ad0",
    "6e2374b11ae7991e19c68b20d60bfccd48c89bb7f1e452f7bea2673d03c46acf",
    "a2a0ee0846f9b06021f2ba1a73d8e7a718b760ba0279c91dbf817ea4c35350cb",
    "ef24f8e0d91ee1face79720cac32e2f2f2c0c6c9288483f7788e8a28d9a9dcd6",
    "281736acd950263cdb57d2e4ed33f1ebc657720dee22f1693fa9f430891abb85",
    "3c9ec2a402dd3e92d2fc724e05c253def49068a210451905d4f7565ee28ccf95",
    "e16ea400bc783ce402baf001d32f5b7733e70c86f7931ce885aa9a42ad034208",
    "43f8ef53251d046d9486c1aa0e2ed772ae192122eee28de15a62d4cf22ea5b20",
    "bf15ffcc18b83976ce515407969ac90b0eeae2b3e82b00f3c9d4b56ab0923de6",
    "d1306b19d6f12aefefc318b6c2a3e08eb01eee1eccdbf9c6aa774fadc23b8c91",
    "11b7c7a1b3386653ea2b4cb5c99939db4ce9c6dcd658b572e30d79dbaacb921e",
    "6dff5e74948b98fb2adb68914bc5b30fd8725cd36e99b1ee628b534190d4088e",
    "64def1d2a6f316b7e08696bff3295964c66b4ca30479d3c59f32630f8e1b35c5",
    "0d071d68820eb33780fe5661e4f90711eb1033256180b808a09003cda9ee57ca",
];

pub const R618FR_CODE_FNV64: [u64; 14] = [
    0x45ECFC29DA2858DD,
    0xC32CFB2CFE75E907,
    0x0CD92FD6D3CD0B2B,
    0xE85A83F95BD8676C,
    0xBE8E1123EDF8E5E1,
    0xA10FA884C2552D57,
    0x6E3719F08B60EDA8,
    0x430E24C42E40CB12,
    0xE28D60C2E546D08C,
    0x4ABF7F9320A93FE4,
    0x1FE3621A590AD384,
    0x0514E9DC5C7E75CC,
    0xBEEBC7E69ABCED14,
    0x273431977C1730DF,
];

pub const R618FR_CODE: [&[u8]; 14] = [
    &[
        0x52, 0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x8B, 0x45, 0xF0, 0x89,
        0x45, 0xF8, 0x31, 0xD2, 0x89, 0x55, 0xFC, 0xEB, 0x06, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC,
        0x83, 0x7D, 0xFC, 0x04, 0x7D, 0x18, 0x8B, 0x45, 0xF8, 0x8B, 0x75, 0xFC, 0xBA, 0x03, 0x00,
        0x00, 0x00, 0x01, 0xF0, 0x2B, 0x55, 0xFC, 0x8A, 0x00, 0x88, 0x44, 0x2A, 0xF4, 0xEB, 0xDC,
        0x8B, 0x45, 0xF4, 0x8B, 0x55, 0xF0, 0x89, 0x02, 0x89, 0xEC, 0x5D, 0x5E, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x89, 0x45, 0xEC, 0x8D, 0x4D, 0xF4,
        0x8D, 0x5D, 0xF0, 0x8D, 0x55, 0xFC, 0x8D, 0x45, 0xF8, 0xE8, 0x23, 0xC2, 0x07, 0x00, 0x8B,
        0x4D, 0xEC, 0x8D, 0x04, 0x8D, 0x00, 0x00, 0x00, 0x00, 0x01, 0xC8, 0xC1, 0xE0, 0x07, 0x89,
        0x45, 0xEC, 0x8B, 0x45, 0xEC, 0x8B, 0x55, 0xEC, 0xC1, 0xFA, 0x1F, 0x8B, 0x4D, 0xF0, 0xF7,
        0xF9, 0x89, 0x45, 0xEC, 0x8B, 0x45, 0xEC, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0xDD, 0x05, 0x5B, 0xA1, 0x59, 0x00, 0xD9, 0x45, 0x10,
        0xD8, 0xC9, 0xD9, 0xFE, 0xD9, 0x5D, 0xF8, 0xD8, 0x4D, 0x10, 0xD9, 0xFF, 0xD9, 0x5D, 0xFC,
        0xD9, 0x45, 0xFC, 0xD8, 0x4D, 0x08, 0xD9, 0x45, 0xF8, 0xD8, 0x4D, 0x0C, 0x8B, 0x45, 0x14,
        0xDE, 0xE9, 0xD9, 0x18, 0xD9, 0x45, 0xF8, 0xD8, 0x4D, 0x08, 0xD9, 0x45, 0xFC, 0xD8, 0x4D,
        0x0C, 0x8B, 0x45, 0x18, 0xDE, 0xC1, 0xD9, 0x18, 0x89, 0xEC, 0x5D, 0xC2, 0x14, 0x00,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0xB8, 0xB8, 0x26, 0x85,
        0x00, 0xE8, 0x6B, 0xFD, 0xFC, 0xFF, 0xB8, 0x02, 0x00, 0x00, 0x00, 0xE8, 0x61, 0x23, 0x00,
        0x00, 0x85, 0xC0, 0x74, 0x0E, 0xB8, 0x09, 0x00, 0x00, 0x00, 0x31, 0xDB, 0x31, 0xD2, 0xE8,
        0x3F, 0x22, 0x00, 0x00, 0x31, 0xD2, 0x89, 0x15, 0xEC, 0x4B, 0x7C, 0x00, 0x89, 0x15, 0x1C,
        0x65, 0x82, 0x00, 0xB8, 0x03, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x83, 0xC0,
        0x28, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xF8, 0x00, 0x74, 0x2C, 0x8B, 0x45, 0xF8, 0xC7, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x8B, 0x55, 0xF8, 0xB8, 0xD0, 0xF2, 0x8A, 0x00, 0xE8, 0x81, 0x86,
        0xFA, 0xFF, 0x8B, 0x45, 0xFC, 0xF6, 0x40, 0x23, 0x01, 0x74, 0x0D, 0x8B, 0x55, 0xF8, 0xB8,
        0x90, 0xF0, 0x8A, 0x00, 0xE8, 0x6B, 0x86, 0xFA, 0xFF, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x56, 0x57, 0x55, 0x83, 0xEC, 0x04, 0xBD, 0x40, 0x00, 0x00, 0x00, 0x31, 0xDB, 0x89,
        0xD8, 0x89, 0xEF, 0x88, 0xD9, 0x31, 0xD2, 0xC1, 0xE0, 0x06, 0x89, 0xD6, 0xC1, 0xFE, 0x10,
        0xD3, 0xFE, 0x83, 0xC0, 0x04, 0x89, 0x34, 0x24, 0x81, 0xC2, 0x00, 0x00, 0x00, 0x10, 0xDB,
        0x04, 0x24, 0xD9, 0x98, 0xAC, 0x27, 0xA1, 0x00, 0x39, 0xF8, 0x75, 0xE0, 0x43, 0x83, 0xC5,
        0x40, 0x83, 0xFB, 0x0D, 0x7C, 0xCC, 0x83, 0xC4, 0x04, 0x5D, 0x5F, 0x5E, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x56, 0x55, 0x88, 0xD1, 0x8B, 0x58, 0x04, 0x8B, 0x70, 0x08, 0xD3, 0xEB, 0x29,
        0xD6, 0x89, 0x58, 0x04, 0x89, 0x70, 0x08, 0x83, 0xFE, 0x08, 0x7C, 0x05, 0x5D, 0x5E, 0x59,
        0x5B, 0xC3, 0x8B, 0x10, 0x8A, 0x12, 0x81, 0xE2, 0xFF, 0x00, 0x00, 0x00, 0x8A, 0x48, 0x08,
        0x8B, 0x68, 0x04, 0xD3, 0xE2, 0x8B, 0x48, 0x08, 0x09, 0xD5, 0x83, 0xC1, 0x08, 0x8B, 0x10,
        0x89, 0x68, 0x04, 0x42, 0x89, 0x48, 0x08, 0x89, 0x10, 0x5D, 0x5E, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0xB8, 0x01, 0x00,
        0x00, 0x00, 0xE8, 0xBA, 0xEB, 0xFF, 0xFF, 0x85, 0xC0, 0x75, 0x2A, 0xE8, 0xC1, 0xF7, 0xFF,
        0xFF, 0x8B, 0x45, 0xFC, 0xBB, 0x76, 0x00, 0x00, 0x00, 0x8B, 0x90, 0xE8, 0x01, 0x00, 0x00,
        0x31, 0xC9, 0x52, 0x31, 0xC0, 0x31, 0xD2, 0xE8, 0x37, 0xF3, 0xFF, 0xFF, 0x31, 0xDB, 0x31,
        0xD2, 0x31, 0xC0, 0xE8, 0xDC, 0xEB, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x31, 0xD2, 0x89, 0x55, 0xFC, 0xEB, 0x06,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x07, 0x7D, 0x2A, 0x8B, 0x45, 0xFC,
        0x83, 0x3C, 0x85, 0xA0, 0xD0, 0x5C, 0x00, 0x00, 0x74, 0xE7, 0x8B, 0x45, 0xFC, 0x8B, 0x04,
        0x85, 0xA0, 0xD0, 0x5C, 0x00, 0xE8, 0xB9, 0x71, 0x12, 0x00, 0x8B, 0x45, 0xFC, 0x31, 0xFF,
        0x89, 0x3C, 0x85, 0xA0, 0xD0, 0x5C, 0x00, 0xEB, 0xCA, 0x89, 0xEC, 0x5D, 0x5F, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x83, 0x7D, 0xF4,
        0x00, 0x7E, 0x05, 0x8B, 0x45, 0xF0, 0xEB, 0x0D, 0xB8, 0x7F, 0x00, 0x00, 0x00, 0x2B, 0x45,
        0xF0, 0x05, 0x80, 0x00, 0x00, 0x00, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xC1, 0xE0, 0x08,
        0x89, 0x45, 0xF8, 0x81, 0x6D, 0xF8, 0xFE, 0x3F, 0x00, 0x00, 0x83, 0x7D, 0xF8, 0x00, 0x7D,
        0x07, 0x81, 0x45, 0xF8, 0x00, 0x00, 0x01, 0x00, 0x8B, 0x45, 0xF8, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x55, 0xFC, 0xC1,
        0xEA, 0x1C, 0x89, 0xD0, 0xC1, 0xE0, 0x05, 0x01, 0xC2, 0xC1, 0xE2, 0x02, 0x8B, 0x45, 0xFC,
        0xC1, 0xE0, 0x04, 0xC1, 0xE8, 0x18, 0xC1, 0xE0, 0x02, 0x01, 0xC2, 0x8B, 0x45, 0xFC, 0xC1,
        0xE0, 0x0C, 0x8B, 0x8A, 0xF8, 0x2B, 0x68, 0x00, 0xC1, 0xE8, 0x14, 0x39, 0xC8, 0x75, 0x07,
        0xB8, 0xFF, 0x00, 0x00, 0x00, 0xEB, 0x02, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x31, 0xD2, 0x89, 0x15, 0xE0, 0x74,
        0x72, 0x00, 0xA1, 0x54, 0x6D, 0x9E, 0x00, 0xBA, 0x78, 0x64, 0x59, 0x00, 0xA3, 0xE8, 0x74,
        0x72, 0x00, 0xA1, 0x90, 0x92, 0x72, 0x00, 0xE8, 0x26, 0x5E, 0x0C, 0x00, 0x89, 0x45, 0xFC,
        0x8B, 0x55, 0xFC, 0xB9, 0x07, 0x00, 0x00, 0x00, 0xBB, 0x40, 0x00, 0x00, 0x00, 0xB8, 0xEC,
        0x74, 0x72, 0x00, 0xE8, 0x7C, 0xD9, 0x0A, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xF4,
        0x8B, 0x40, 0x0C, 0x8B, 0x55, 0xF4, 0x8B, 0x4A, 0x24, 0x01, 0xC8, 0x89, 0x45, 0xF8, 0x8B,
        0x45, 0xF4, 0x8B, 0x40, 0x08, 0x8B, 0x55, 0xF4, 0x8B, 0x5A, 0x20, 0x01, 0xD8, 0x89, 0x45,
        0xFC, 0x83, 0x7D, 0xF8, 0x01, 0x7D, 0x04, 0x31, 0xC0, 0xEB, 0x0C, 0x8B, 0x45, 0xFC, 0x8B,
        0x55, 0xFC, 0xC1, 0xFA, 0x1F, 0xF7, 0x7D, 0xF8, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xFC, 0x89, 0x55, 0xF0, 0x8B, 0x45, 0xFC,
        0xD9, 0x00, 0x8B, 0x45, 0xF0, 0xD8, 0x48, 0x18, 0xD9, 0x5D, 0xF8, 0x8B, 0x45, 0xFC, 0xD9,
        0x40, 0x04, 0x8B, 0x45, 0xF0, 0xD8, 0x48, 0x1C, 0xD8, 0x45, 0xF8, 0xD9, 0x5D, 0xF8, 0x8B,
        0x45, 0xFC, 0xD9, 0x40, 0x08, 0x8B, 0x45, 0xF0, 0xD8, 0x48, 0x20, 0xD8, 0x45, 0xF8, 0xD9,
        0x5D, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xF4, 0xD9, 0x45, 0xF4, 0x89, 0xEC, 0x5D, 0xC3,
    ],
];

pub const R618FR_DIRECT_CALLS: [&[(u8, u32)]; 14] = [
    &[],
    &[(0x18, 0x0051A080)],
    &[],
    &[(0x10, 0x004E4E70), (0x1A, 0x00517470), (0x2C, 0x00517360)],
    &[(0x2A, 0x004E4FC0), (0x40, 0x004E4FC0)],
    &[],
    &[],
    &[
        (0x11, 0x004132E0),
        (0x1A, 0x00413EF0),
        (0x34, 0x00413A80),
        (0x3F, 0x00413330),
    ],
    &[(0x32, 0x00545B30)],
    &[],
    &[],
    &[(0x25, 0x0054CF60), (0x3F, 0x00534AD0)],
    &[],
    &[],
];

/// FNV-1a over a dumped body (same constants as `dump_align_kit.fnv64`).
pub fn r618fr_fnv64(data: &[u8]) -> u64 {
    let mut h = 0xCBF2_9CE4_8422_2325u64;
    for &b in data {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

/// Decode the `call rel32` target at `off` in a dumped body.
pub fn r618fr_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let end = off.checked_add(5)?;
    if code.get(off..end)?.first() != Some(&0xE8) {
        return None;
    }
    let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
    Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
}

// ===========================================================================
// 0x00475870 -- 74 B: byte-swap a dword in place and return the swapped value.
// ===========================================================================

/// `sub_475870` @ 0x00475870 (`eax=a1`).
///
/// Loop i=0..3 copies `byte[a1+i]` to `((u8*)&v3)[3-i]`, then `*a1 = v3` and
/// returns `v3`.  On little-endian x86 this is exactly `bswap32`.
pub fn r618fr_475870(a1: &mut u32) -> u32 {
    let v = (*a1).swap_bytes();
    *a1 = v;
    v
}

// ===========================================================================
// 0x0049DE40 -- 74 B: 640*a1 / dword_853A08.
// ===========================================================================

/// `sub_49DE40` @ 0x0049DE40 (`eax=a1`).
///
/// `sub_51A080` copies the four globals 853A00/853A04/853A08/853A0C into the
/// caller's locals; the divisor `v3` (ebx = ebp-0x10) receives 853A08.
/// `640*a1` is emitted as `lea (a1*4+a1) << 7` = `640*a1` mod 2^32, then a
/// signed `idiv`.
pub fn r618fr_49de40(a1: i32, dword_853a08: i32) -> i32 {
    640i32.wrapping_mul(a1) / dword_853a08
}

/// `dword_853A08` observed in the dumps: 0xF00 (3840) in 6/7, 0x280 (640) in dialog.
pub const R618FR_49DE40_HEIGHT_COMMON: i32 = 0x0F00;
pub const R618FR_49DE40_HEIGHT_DIALOG: i32 = 0x0280;
/// `dword_729284` gate read by the only caller 49DEE0.
pub const R618FR_49DE40_GATE_COMMON: u32 = 1;
pub const R618FR_49DE40_GATE_DIALOG: u32 = 0;

// ===========================================================================
// 0x004E9C30 -- 74 B: rotate (a1,a2) by a3*dbl_59A15B.
// ===========================================================================

/// `dbl_59A15B` as raw bits, 7/7 dumps: 0x401921FB53C8D4F1 = 6.283185307179586...
/// (2*pi - 7.18e-9; the dump constant is not the exact IEEE tau).
pub const R618FR_4E9C30_D_BITS: u64 = 0x4019_21FB_53C8_D4F1;

/// `sub_4E9C30` @ 0x004E9C30 (stdcall: float a1, a2, a3, float* a4, float* a5).
///
/// `s = sin(a3 * D)`, `c = cos(a3 * D)`; `*a4 = c*a1 - s*a2`,
/// `*a5 = s*a1 + c*a2`; returns a5.  The x87 body evaluates `D*a3` and the
/// trig calls in 80-bit precision, so the f64 model here agrees with the dump
/// to well inside 1e-5 absolute error for the checked inputs.
pub fn r618fr_4e9c30(a1: f32, a2: f32, a3: f32) -> (f32, f32) {
    let angle = a3 as f64 * f64::from_bits(R618FR_4E9C30_D_BITS);
    let s = angle.sin() as f32;
    let c = angle.cos() as f32;
    (c * a1 - s * a2, s * a1 + c * a2)
}

// ===========================================================================
// 0x005150F0 -- 74 B: teardown path returning 3.
// ===========================================================================

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R618fr5150f0State {
    pub g_7c4bec: u32,
    pub g_82651c: u32,
}

/// `sub_5150F0` @ 0x005150F0 (`eax=a1, ecx=a2`).
///
/// `4E4E70(0x8526B8, a2)` (ecx=a2); if `517470(2) != 0` then
/// `517360(eax=9, edx=0, ecx=a2, ebx=0)`; clear 7C4BEC and 82651C; return 3.
/// 4E4E70 saves/restores ecx (`push ecx` / `pop ecx`) and 517470 only touches
/// eax, so the ecx argument of 517360 is the original a2.
pub fn r618fr_5150f0(
    a2: u32,
    st: &mut R618fr5150f0State,
    mut c_4e4e70: impl FnMut(u32, u32),
    mut c_517470: impl FnMut(u32) -> u32,
    mut c_517360: impl FnMut(u32, u32, u32, u32),
) -> u32 {
    c_4e4e70(0x0085_26B8, a2);
    if c_517470(2) != 0 {
        c_517360(9, 0, a2, 0);
    }
    st.g_7c4bec = 0;
    st.g_82651c = 0;
    3
}

// ===========================================================================
// 0x0053C910 -- 74 B: clear a 0x28-byte slot object and optionally queue it.
// ===========================================================================

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R618fr53c910Obj {
    pub first: u32,  // +0x00: zeroed by the body
    pub byte_4b: u8, // +0x4b: tested through (a1+0x28)+0x23
}

/// `sub_53C910` @ 0x0053C910 (`eax=a1, ecx=a2`).
///
/// `result = a1 + 0x28` is formed before the null test, so a null a1 returns
/// 0x28.  Otherwise: `*a1 = 0`; `4E4FC0(0x8AF2D0, a2)`; if
/// `byte[a1+0x4b] & 1 != 0` then `4E4FC0(0x8AF090, a2)`; return `a1+0x28`.
pub fn r618fr_53c910(
    a1: u32,
    obj: Option<&mut R618fr53c910Obj>,
    a2: u32,
    mut c_4e4fc0: impl FnMut(u32, u32),
) -> u32 {
    let result = a1.wrapping_add(0x28);
    if let Some(o) = obj {
        o.first = 0;
        c_4e4fc0(0x008A_F2D0, a2);
        if (o.byte_4b & 1) != 0 {
            c_4e4fc0(0x008A_F090, a2);
        }
    }
    result
}

// ===========================================================================
// 0x0057C3F0 -- 74 B: build the 13x16 f32 table at 0xA127B0.
// ===========================================================================

pub const R618FR_57C3F0_ROWS: usize = 13;
pub const R618FR_57C3F0_COLS: usize = 16;
pub const R618FR_57C3F0_LEN: usize = R618FR_57C3F0_ROWS * R618FR_57C3F0_COLS;

/// `sub_57C3F0` @ 0x0057C3F0 (no args, no return value used).
///
/// For i=0..12, k=0..15: `v2 = (k << 28) mod 2^32`, interpreted as signed i32;
/// the stored value is `(((i32)v2 >> 16) >> i) as f32`.  Writes at
/// `0xA127AC + i*64 + 4*(k+1)`, i.e. contiguous f32 slots `out[16*i+k]`
/// starting at 0xA127B0 (0xA127AC itself is never written; it is 0 in 7/7 dumps).
pub fn r618fr_57c3f0(out: &mut [f32; R618FR_57C3F0_LEN]) {
    let mut idx = 0usize;
    for i in 0..R618FR_57C3F0_ROWS {
        let mut v2: i32 = 0;
        for _ in 0..R618FR_57C3F0_COLS {
            let v4 = (v2 >> 16) >> i;
            out[idx] = v4 as f32;
            idx += 1;
            v2 = v2.wrapping_add(0x1000_0000);
        }
    }
}

// ===========================================================================
// 0x0058812C -- 74 B: MSB-first bit reader shift + refill.
// ===========================================================================

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R618fr58812cState {
    pub ptr: u32,   // +0: current input byte index
    pub bits: u32,  // +4: bit accumulator
    pub count: i32, // +8: valid bits in accumulator
}

/// `sub_58812C` @ 0x0058812C (`eax=state, edx=a2`).
///
/// `bits >>= (a2 & 31)`; `count -= a2`; if `count < 8` (signed) then
/// `bits |= (u32)input[ptr] << (count & 31); count += 8; ptr += 1`.
/// Returns the state pointer in eax (not modelled).
pub fn r618fr_58812c(st: &mut R618fr58812cState, a2: u32, input: &[u8]) {
    st.bits >>= a2 & 31;
    st.count -= a2 as i32;
    if st.count < 8 {
        let byte = input[st.ptr as usize] as u32;
        st.bits |= byte << ((st.count as u32) & 31);
        st.count += 8;
        st.ptr += 1;
    }
}

// ===========================================================================
// 0x00414710 -- 75 B: display gate fallback chain.
// ===========================================================================

/// `sub_414710` @ 0x00414710 (`eax=a1`, a1+0x1e8 read as stack arg).
///
/// `r = 4132E0(1)`; if `r != 0` return r.  Otherwise: `413EF0(0)`;
/// `413A80(eax=0, edx=0, ecx=0, ebx=0x76, stack=[a1+0x1e8])`;
/// then `413330(eax=0, edx=0, ecx=<leftover from 413A80>, ebx=0)` and return
/// its eax.  The ecx input of 413330 is caller-saved residue, so the
/// 413A80 callback returns `(eax, ecx_after)`.
pub fn r618fr_414710(
    f1e8: u32,
    mut c_4132e0: impl FnMut(u32) -> u32,
    mut c_413ef0: impl FnMut(u32),
    mut c_413a80: impl FnMut(u32, u32, u32, u32, u32) -> (u32, u32),
    mut c_413330: impl FnMut(u32, u32, u32, u32) -> u32,
) -> u32 {
    let r = c_4132e0(1);
    if r != 0 {
        return r;
    }
    c_413ef0(0);
    let (_, ecx_after) = c_413a80(0, 0, 0, 0x76, f1e8);
    c_413330(0, 0, ecx_after, 0)
}

// ===========================================================================
// 0x0041E940 -- 75 B: free the seven 5CD0A0 slots.
// ===========================================================================

pub const R618FR_41E940_SLOTS: usize = 8;

/// `sub_41E940` @ 0x0041E940.
///
/// for i=0..6 (7 iterations): if `5CD0A0[i] != 0`, call `545B30(slot)` then
/// store 0.  Returns the last i (6).  Slot 7 is not visited.
pub fn r618fr_41e940(slots: &mut [u32; R618FR_41E940_SLOTS], mut c_545b30: impl FnMut(u32)) -> i32 {
    for i in 0..7 {
        if slots[i] != 0 {
            c_545b30(slots[i]);
            slots[i] = 0;
        }
    }
    6
}

/// `5CD0A0[0..6]` from pairfinal (pointers); slot 7 is 0 in 7/7 dumps.
pub const R618FR_41E940_PAIRFINAL: [u32; 8] = [
    0x05C3_5B20,
    0x05C3_5F38,
    0x05C3_6288,
    0x05C3_6318,
    0x05C3_6488,
    0x05C3_68A0,
    0x05C3_6CB8,
    0,
];

// ===========================================================================
// 0x0042E310 -- 75 B: heading (0..127) + sign -> 16-bit angle.
// ===========================================================================

/// `sub_42E310` @ 0x0042E310 (`eax=a1, edx=a2`).
///
/// `v = if a2 > 0 { a1 } else { 0xFF - a1 }`; `r = (v << 8) - 0x3FFE`
/// (wrapping); if `(r as i32) < 0` then `r += 0x10000`; return r.
pub fn r618fr_42e310(a1: i32, a2: i32) -> i32 {
    let v = if a2 > 0 { a1 } else { 0xFFi32.wrapping_sub(a1) };
    let r = (v << 8).wrapping_sub(0x3FFE);
    if r < 0 {
        r.wrapping_add(0x10000)
    } else {
        r
    }
}

// ===========================================================================
// 0x00466AB0 -- 75 B: table lookup returning 255 or 0.
// ===========================================================================

/// `sub_466AB0` @ 0x00466AB0 (`eax=a1`).
///
/// `idx = 33*(a1 >> 28) + ((a1 << 4) >> 24)` (the second term is 8 bits:
/// `(a1 >> 20) & 0xFF`); compare `((a1 << 12) >> 20)` = `(a1 >> 8) & 0xFFF`
/// with `dword_682BF8[idx]`; equal -> 255, else 0.
pub fn r618fr_466ab0(a1: u32, table: &[u32]) -> u32 {
    let idx = 33usize * (a1 >> 28) as usize + ((a1 << 4) >> 24) as usize;
    let want = (a1 << 12) >> 20;
    if table[idx] == want {
        255
    } else {
        0
    }
}

/// The only nonzero dword in the first 1024 entries of 682BF8 (pairfinal and
/// 6/7 dumps; dialog is all zero): index 500 -> 0xFF00.
pub const R618FR_466AB0_DUMP_INDEX: usize = 500;
pub const R618FR_466AB0_DUMP_VALUE: u32 = 0xFF00;
/// Max value of the 12-bit comparison field.
pub const R618FR_466AB0_COMPARE_MAX: u32 = 0xFFF;

// ===========================================================================
// 0x00487110 -- 75 B: logo-path resource seed.
// ===========================================================================

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R618fr487110State {
    pub g_7274e0: u32,
    pub g_7274e8: u32,
}

/// `sub_487110` @ 0x00487110.
///
/// `7274E0 = 0`; `7274E8 = [9E6D54]`; `r = 54CF60([729290], 0x596478)` where
/// 0x596478 is the 7/7 string "gl14"; return `534AD0(7274EC, r, 7, 0x40)`.
pub fn r618fr_487110(
    dword_9e6d54: u32,
    dword_729290: u32,
    st: &mut R618fr487110State,
    mut c_54cf60: impl FnMut(u32, u32) -> u32,
    mut c_534ad0: impl FnMut(u32, u32, u32, u32) -> u32,
) -> u32 {
    st.g_7274e0 = 0;
    st.g_7274e8 = dword_9e6d54;
    let r = c_54cf60(dword_729290, 0x0059_6478);
    c_534ad0(0x0072_74EC, r, 7, 0x40)
}

pub const R618FR_487110_GL14: u32 = 0x3431_6C67; // "gl14" little-endian bytes 67 6C 31 34
pub const R618FR_487110_7274EC: u32 = 0x0072_74EC;

// ===========================================================================
// 0x005105D0 -- 75 B: ratio of summed stats (signed idiv).
// ===========================================================================

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R618fr5105d0Obj {
    pub f08: i32, // +0x08
    pub f0c: i32, // +0x0c
    pub f20: i32, // +0x20
    pub f24: i32, // +0x24
}

/// `sub_5105D0` @ 0x005105D0 (`eax=a1`; caller 50FF60 passes eax=0x852E34).
///
/// `den = a1[9]+a1[3]` = `[+0x24]+[+0x0c]`; if `den >= 1` return
/// `(a1[8]+a1[2])/den` = `([+0x20]+[+0x08])/den` (signed idiv), else 0.
pub fn r618fr_5105d0(a1: &R618fr5105d0Obj) -> i32 {
    let den = a1.f0c.wrapping_add(a1.f24);
    let num = a1.f08.wrapping_add(a1.f20);
    if den >= 1 {
        num / den
    } else {
        0
    }
}

// ===========================================================================
// 0x00524620 -- 75 B: staged f32 dot product of a1[0..3] with a2[6..9].
// ===========================================================================

/// `sub_524620` @ 0x00524620 (`eax=a1, edx=a2`, result returned in st0).
///
/// x87: `fld a1[0]; fmul a2[6]; fstp f32` -> `fld a1[1]; fmul a2[7];
/// fadd f32; fstp f32` -> `fld a1[2]; fmul a2[8]; fadd f32; fstp f32`.
/// Each stage keeps the product+sum in 80-bit precision and rounds to f32 on
/// the store; the f64 intermediate here models that staging (<=1 f32 ulp).
pub fn r618fr_524620(a1: &[f32; 3], a2: &[f32; 9]) -> f32 {
    let mut t = (a1[0] as f64 * a2[6] as f64) as f32;
    t = (a1[1] as f64 * a2[7] as f64 + t as f64) as f32;
    t = (a1[2] as f64 * a2[8] as f64 + t as f64) as f32;
    t
}

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r618fr_dump_code_table_matches_7_of_7_shapes() {
        assert_eq!(R618FR_NAMES.len(), 14);
        assert_eq!(R618FR_EAS.len(), 14);
        assert_eq!(R618FR_SIZES.len(), 14);
        assert_eq!(R618FR_CODE_SHA256.len(), 14);
        assert_eq!(R618FR_CODE_FNV64.len(), 14);
        assert_eq!(R618FR_CODE.len(), 14);
        assert_eq!(R618FR_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R618FR_CODE[i].len(),
                R618FR_SIZES[i] as usize,
                "{}",
                R618FR_NAMES[i]
            );
            assert_eq!(
                r618fr_fnv64(R618FR_CODE[i]),
                R618FR_CODE_FNV64[i],
                "{}",
                R618FR_NAMES[i]
            );
            assert_eq!(R618FR_CODE_SHA256[i].len(), 64);
            for &(off, target) in R618FR_DIRECT_CALLS[i] {
                assert_eq!(
                    r618fr_call_target(R618FR_CODE[i], R618FR_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R618FR_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 13);
        assert_eq!(R618FR_EAS[0], 0x0047_5870);
        assert_eq!(R618FR_EAS[13], 0x0052_4620);
        assert_eq!(R618FR_SIZES[0], 74);
        assert_eq!(R618FR_SIZES[13], 75);
        assert_eq!(R618FR_SIZES.iter().sum::<u16>(), 1043);
        // immediate pins from the dumped bodies
        assert_eq!(&R618FR_CODE[0][0x1E..0x22], &[0x83, 0x7D, 0xFC, 0x04]); // cmp [ebp-4],4
        assert_eq!(&R618FR_CODE[1][0x29..0x2C], &[0xC1, 0xE0, 0x07]); // shl eax,7
        assert_eq!(
            &R618FR_CODE[2][0x06..0x0C],
            &[0xDD, 0x05, 0x5B, 0xA1, 0x59, 0x00]
        ); // fld qword [59A15B]
        assert_eq!(&R618FR_CODE[3][0x0B..0x10], &[0xB8, 0xB8, 0x26, 0x85, 0x00]); // mov eax,8526B8
        assert_eq!(&R618FR_CODE[4][0x32..0x36], &[0xF6, 0x40, 0x23, 0x01]); // test byte [eax+23],1
        assert_eq!(&R618FR_CODE[5][0x3D..0x40], &[0x83, 0xFB, 0x0D]); // cmp ebx,13
        assert_eq!(&R618FR_CODE[6][0x16..0x19], &[0x83, 0xFE, 0x08]); // cmp esi,8
        assert_eq!(&R618FR_CODE[7][0x22..0x27], &[0xBB, 0x76, 0x00, 0x00, 0x00]); // mov ebx,118
        assert_eq!(&R618FR_CODE[8][0x15..0x19], &[0x83, 0x7D, 0xFC, 0x07]); // cmp [ebp-4],7
        assert_eq!(
            &R618FR_CODE[9][0x30..0x37],
            &[0x81, 0x6D, 0xF8, 0xFE, 0x3F, 0x00, 0x00]
        ); // sub [ebp-8],0x3FFE
        assert_eq!(
            &R618FR_CODE[10][0x2F..0x35],
            &[0x8B, 0x8A, 0xF8, 0x2B, 0x68, 0x00]
        ); // mov ecx,[edx+682BF8]
        assert_eq!(
            &R618FR_CODE[11][0x16..0x1B],
            &[0xBA, 0x78, 0x64, 0x59, 0x00]
        ); // mov edx,596478
        assert_eq!(&R618FR_CODE[12][0x41..0x44], &[0xF7, 0x7D, 0xF8]); // idiv [ebp-8]
        assert_eq!(&R618FR_CODE[13][0x35..0x38], &[0xD8, 0x48, 0x20]); // fmul [eax+20h]
    }

    #[test]
    fn r618fr_475870_bswap32_in_place() {
        // pairfinal code bytes 52 56 55 89 -> little-endian 0x89555652.
        let mut x = 0x8955_5652u32;
        assert_eq!(r618fr_475870(&mut x), 0x5256_5589);
        assert_eq!(x, 0x5256_5589);
        let mut y = 0x0102_0304u32;
        assert_eq!(r618fr_475870(&mut y), 0x0403_0201);
        assert_eq!(y, 0x0403_0201);
        let mut z = 0u32;
        assert_eq!(r618fr_475870(&mut z), 0);
        assert_eq!(z, 0);
    }

    #[test]
    fn r618fr_49de40_divides_640_by_853a08() {
        assert_eq!(R618FR_49DE40_HEIGHT_COMMON, 0xF00);
        assert_eq!(R618FR_49DE40_HEIGHT_DIALOG, 0x280);
        assert_eq!(R618FR_49DE40_GATE_COMMON, 1);
        assert_eq!(R618FR_49DE40_GATE_DIALOG, 0);
        // a1=100: 64000/0xF00 = 16; dialog height 0x280 -> 100.
        assert_eq!(r618fr_49de40(100, R618FR_49DE40_HEIGHT_COMMON), 16);
        assert_eq!(r618fr_49de40(100, R618FR_49DE40_HEIGHT_DIALOG), 100);
        assert_eq!(r618fr_49de40(3840, R618FR_49DE40_HEIGHT_COMMON), 640);
        assert_eq!(r618fr_49de40(-100, R618FR_49DE40_HEIGHT_COMMON), -16);
        assert_eq!(r618fr_49de40(0, R618FR_49DE40_HEIGHT_COMMON), 0);
    }

    #[test]
    fn r618fr_4e9c30_rotates_by_dump_2pi() {
        assert_eq!(R618FR_4E9C30_D_BITS, 0x4019_21FB_53C8_D4F1);
        // a3=0: sin=0, cos=1 -> identity, exact f32.
        let (x, y) = r618fr_4e9c30(3.0, 4.0, 0.0);
        assert_eq!((x, y), (3.0, 4.0));
        // a3=0.25: 90 degrees -> (-4,3).
        let (x, y) = r618fr_4e9c30(3.0, 4.0, 0.25);
        assert!((x - (-4.0)).abs() < 1e-5, "{}", x);
        assert!((y - 3.0).abs() < 1e-5, "{}", y);
        // a3=0.5: 180 degrees -> (-3,-4).
        let (x, y) = r618fr_4e9c30(3.0, 4.0, 0.5);
        assert!((x - (-3.0)).abs() < 1e-5, "{}", x);
        assert!((y - (-4.0)).abs() < 1e-5, "{}", y);
        // a3=0.125: 45 degrees, dump-derived reference (-0.70710677, 4.94974756).
        let (x, y) = r618fr_4e9c30(3.0, 4.0, 0.125);
        assert!((x - (-0.70710677)).abs() < 1e-5, "{}", x);
        assert!((y - 4.94974756).abs() < 1e-5, "{}", y);
    }

    #[test]
    fn r618fr_5150f0_teardown_calls_and_globals() {
        let mut st = R618fr5150f0State {
            g_7c4bec: 0x1234,
            g_82651c: 0x5678,
        };
        let mut log: Vec<(u32, u32)> = Vec::new();
        let mut c2 = Vec::new();
        let mut c3 = Vec::new();
        let ret = r618fr_5150f0(
            0xCAFE,
            &mut st,
            |a, b| log.push((a, b)),
            |a| {
                c2.push(a);
                1
            },
            |a, b, c, d| c3.push((a, b, c, d)),
        );
        assert_eq!(ret, 3);
        assert_eq!(log, vec![(0x0085_26B8, 0xCAFE)]);
        assert_eq!(c2, vec![2]);
        assert_eq!(c3, vec![(9, 0, 0xCAFE, 0)]);
        assert_eq!(st.g_7c4bec, 0);
        assert_eq!(st.g_82651c, 0);
        // 517470(2)==0 skips the 517360 call, still clears and returns 3.
        let mut st = R618fr5150f0State {
            g_7c4bec: 7,
            g_82651c: 9,
        };
        let mut c3 = Vec::new();
        let ret = r618fr_5150f0(
            1,
            &mut st,
            |_, _| {},
            |_| 0,
            |a, b, c, d| c3.push((a, b, c, d)),
        );
        assert_eq!(ret, 3);
        assert!(c3.is_empty());
        assert_eq!((st.g_7c4bec, st.g_82651c), (0, 0));
    }

    #[test]
    fn r618fr_53c910_clears_and_queues_by_byte_4b() {
        let mut obj = R618fr53c910Obj {
            first: 0xAAAA_AAAA,
            byte_4b: 0x01,
        };
        let mut calls = Vec::new();
        let ret = r618fr_53c910(0x1000, Some(&mut obj), 0xBEEF, |a, b| calls.push((a, b)));
        assert_eq!(ret, 0x1028);
        assert_eq!(obj.first, 0);
        assert_eq!(calls, vec![(0x008A_F2D0, 0xBEEF), (0x008A_F090, 0xBEEF)]);
        // bit 0 clear -> only the 8AF2D0 queue.
        let mut obj = R618fr53c910Obj {
            first: 1,
            byte_4b: 0xFE,
        };
        let mut calls = Vec::new();
        let ret = r618fr_53c910(0x2000, Some(&mut obj), 7, |a, b| calls.push((a, b)));
        assert_eq!(ret, 0x2028);
        assert_eq!(obj.first, 0);
        assert_eq!(calls, vec![(0x008A_F2D0, 7)]);
        // null a1 still returns a1+0x28 = 0x28 and calls nothing.
        let mut calls = Vec::new();
        assert_eq!(r618fr_53c910(0, None, 5, |a, b| calls.push((a, b))), 0x28);
        assert!(calls.is_empty());
    }

    #[test]
    fn r618fr_57c3f0_builds_dumped_q12_table() {
        let mut out = [0.0f32; R618FR_57C3F0_LEN];
        r618fr_57c3f0(&mut out);
        // 0xA127B0 row 0, 7/7 dumps.
        assert_eq!(
            out[0..9],
            [0.0f32, 4096.0, 8192.0, 12288.0, 16384.0, 20480.0, 24576.0, 28672.0, -32768.0][..]
        );
        assert_eq!(
            out[9..16],
            [
                -28672.0f32,
                -24576.0,
                -20480.0,
                -16384.0,
                -12288.0,
                -8192.0,
                -4096.0
            ][..]
        );
        // row 1 (0xA127B0+64).
        assert_eq!(
            out[16..25],
            [0.0f32, 2048.0, 4096.0, 6144.0, 8192.0, 10240.0, 12288.0, 14336.0, -16384.0][..]
        );
        // row 12 (0xA127B0+768), 7/7 dumps.
        assert_eq!(
            out[192..208],
            [
                0.0f32, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, -8.0, -7.0, -6.0, -5.0, -4.0, -3.0,
                -2.0, -1.0
            ][..]
        );
        assert_eq!(out[192].to_bits(), 0);
        assert_eq!(out[199].to_bits(), 0x40E0_0000); // 7.0
        assert_eq!(out[200].to_bits(), 0xC100_0000); // -8.0
    }

    #[test]
    fn r618fr_58812c_shifts_and_refills_msb_first() {
        // 5C92B8 triple-0 shift is 8 in 7/7 dumps.
        let input = [0xCDu8, 0xABu8, 0x12u8, 0x34u8];
        let mut st = R618fr58812cState {
            ptr: 0,
            bits: 0xAB,
            count: 8,
        };
        r618fr_58812c(&mut st, 4, &input);
        assert_eq!((st.ptr, st.bits, st.count), (1, 0xCDA, 12));
        // count stays >= 8 -> no refill, ptr untouched.
        let mut st = R618fr58812cState {
            ptr: 1,
            bits: 0x1234,
            count: 16,
        };
        r618fr_58812c(&mut st, 4, &input);
        assert_eq!((st.ptr, st.bits, st.count), (1, 0x123, 12));
        // shift 8 (table triple 0): count 12 -> 4, refill 0xAB << 4.
        r618fr_58812c(&mut st, 8, &input);
        assert_eq!((st.ptr, st.bits, st.count), (2, 0x1 | (0xAB << 4), 12));
        // shift 2 with count 8 -> 6 -> refill 0x12 << 6.
        let mut st = R618fr58812cState {
            ptr: 2,
            bits: 0xFF,
            count: 8,
        };
        r618fr_58812c(&mut st, 2, &input);
        assert_eq!((st.ptr, st.bits, st.count), (3, 0x3F | (0x12 << 6), 14));
    }

    #[test]
    fn r618fr_414710_display_gate_and_fallback_order() {
        // pairfinal: [0x661D98+0x1e8] = 0; 4132E0(1) != 0 short-circuits.
        let mut c1 = Vec::new();
        let ret = r618fr_414710(
            0,
            |a| {
                c1.push(a);
                1
            },
            |_| panic!("413EF0 must not run"),
            |_, _, _, _, _| panic!("413A80 must not run"),
            |_, _, _, _| panic!("413330 must not run"),
        );
        assert_eq!(ret, 1);
        assert_eq!(c1, vec![1]);
        // 4132E0(1)==0: full chain with the 0x76 / [a1+0x1e8] register image.
        let mut a1 = Vec::new();
        let mut e = Vec::new();
        let mut a80 = Vec::new();
        let mut a330 = Vec::new();
        let ret = r618fr_414710(
            0xABCD,
            |x| {
                a1.push(x);
                0
            },
            |x| e.push(x),
            |eax, edx, ecx, ebx, stack| {
                a80.push((eax, edx, ecx, ebx, stack));
                (0x1111, 0xDEAD_BEEF)
            },
            |eax, edx, ecx, ebx| {
                a330.push((eax, edx, ecx, ebx));
                0x55
            },
        );
        assert_eq!(ret, 0x55);
        assert_eq!(a1, vec![1]);
        assert_eq!(e, vec![0]);
        assert_eq!(a80, vec![(0, 0, 0, 0x76, 0xABCD)]);
        assert_eq!(a330, vec![(0, 0, 0xDEAD_BEEF, 0)]);
    }

    #[test]
    fn r618fr_41e940_frees_seven_dump_slots() {
        let mut slots = R618FR_41E940_PAIRFINAL;
        let mut calls = Vec::new();
        let ret = r618fr_41e940(&mut slots, |p| calls.push(p));
        assert_eq!(ret, 6);
        assert_eq!(calls, R618FR_41E940_PAIRFINAL[0..7].to_vec());
        assert_eq!(slots, [0u32; 8]);
        // dialog dump: all eight slots are 0 -> no calls, return 6.
        let mut slots = [0u32; 8];
        let mut calls = Vec::new();
        assert_eq!(r618fr_41e940(&mut slots, |p| calls.push(p)), 6);
        assert!(calls.is_empty());
        // slot 7 is outside the loop.
        let mut slots = [0u32; 8];
        slots[7] = 0x7777;
        assert_eq!(r618fr_41e940(&mut slots, |_| panic!()), 6);
        assert_eq!(slots[7], 0x7777);
    }

    #[test]
    fn r618fr_42e310_heading_angle_wrap() {
        assert_eq!(r618fr_42e310(64, 1), 2);
        assert_eq!(r618fr_42e310(64, 0), 32514);
        assert_eq!(r618fr_42e310(127, 1), 16130);
        assert_eq!(r618fr_42e310(0, 1), 49154);
        assert_eq!(r618fr_42e310(0, -5), 48898);
        assert_eq!(r618fr_42e310(127, 0), 16386);
        assert_eq!(r618fr_42e310(1, 1), 49410);
        assert_eq!(r618fr_42e310(64, -1), 32514); // a2 <= 0 takes the mirror branch
    }

    #[test]
    fn r618fr_466ab0_dump_table_only_nonzero_is_ff00() {
        assert_eq!(R618FR_466AB0_DUMP_INDEX, 500);
        assert_eq!(R618FR_466AB0_DUMP_VALUE, 0xFF00);
        assert!(R618FR_466AB0_COMPARE_MAX < R618FR_466AB0_DUMP_VALUE);
        // 0xF05FFF00 -> idx 500, compare 4095: the only nonzero dump entry cannot match.
        let mut table = vec![0u32; 751];
        table[R618FR_466AB0_DUMP_INDEX] = R618FR_466AB0_DUMP_VALUE;
        let a1 = 0xF05F_FF00u32;
        assert_eq!(33 * (a1 >> 28) + ((a1 << 4) >> 24), 500);
        assert_eq!((a1 << 12) >> 20, 4095);
        assert_eq!(r618fr_466ab0(a1, &table), 0);
        // table[0] == 0 and compare == 0 -> equal -> 255.
        assert_eq!(r618fr_466ab0(0, &table), 255);
        // synthetic match at idx 68 for 0x12345678: want 0x456.
        let a1 = 0x1234_5678u32;
        assert_eq!(33 * (a1 >> 28) + ((a1 << 4) >> 24), 68);
        assert_eq!((a1 << 12) >> 20, 0x456);
        table[68] = 0x456;
        assert_eq!(r618fr_466ab0(a1, &table), 255);
        table[68] = 0x455;
        assert_eq!(r618fr_466ab0(a1, &table), 0);
    }

    #[test]
    fn r618fr_487110_seeds_globals_and_calls_gl14() {
        assert_eq!(R618FR_487110_GL14, u32::from_le_bytes(*b"gl14"));
        assert_eq!(R618FR_487110_7274EC, 0x0072_74EC);
        let mut st = R618fr487110State::default();
        let mut c1 = Vec::new();
        let mut c2 = Vec::new();
        let ret = r618fr_487110(
            0x0FE2, // pairfinal dword_9E6D54
            0,      // pairfinal dword_729290
            &mut st,
            |a, b| {
                c1.push((a, b));
                0x77
            },
            |a, b, c, d| {
                c2.push((a, b, c, d));
                0x99
            },
        );
        assert_eq!(ret, 0x99);
        assert_eq!(st.g_7274e0, 0);
        assert_eq!(st.g_7274e8, 0x0FE2);
        assert_eq!(c1, vec![(0, 0x0059_6478)]);
        assert_eq!(c2, vec![(0x0072_74EC, 0x77, 7, 0x40)]);
        // dialog dump values: 9E6D54=0x918, 729290=0x321D740.
        let mut st = R618fr487110State {
            g_7274e0: 0x320,
            g_7274e8: 0x916,
        };
        let mut c1 = Vec::new();
        let ret = r618fr_487110(
            0x0918,
            0x0321_D740,
            &mut st,
            |a, b| {
                c1.push((a, b));
                0
            },
            |_, _, _, _| 0x42,
        );
        assert_eq!(ret, 0x42);
        assert_eq!(c1, vec![(0x0321_D740, 0x0059_6478)]);
        assert_eq!(st.g_7274e8, 0x0918);
    }

    #[test]
    fn r618fr_5105d0_averages_852e34_stats() {
        // all 7 dumps have 852E3C/40/54/58 = 0 -> den 0 -> 0.
        let zero = R618fr5105d0Obj::default();
        assert_eq!(r618fr_5105d0(&zero), 0);
        let o = R618fr5105d0Obj {
            f08: 100,
            f0c: 10,
            f20: 0,
            f24: 0,
        };
        assert_eq!(r618fr_5105d0(&o), 10);
        let o = R618fr5105d0Obj {
            f08: 50,
            f0c: 10,
            f20: 50,
            f24: 0,
        };
        assert_eq!(r618fr_5105d0(&o), 10);
        let o = R618fr5105d0Obj {
            f08: -7,
            f0c: 2,
            f20: 0,
            f24: 0,
        };
        assert_eq!(r618fr_5105d0(&o), -3);
        let o = R618fr5105d0Obj {
            f08: 100,
            f0c: 1,
            f20: 0,
            f24: -2,
        };
        assert_eq!(r618fr_5105d0(&o), 0);
        let o = R618fr5105d0Obj {
            f08: 1,
            f0c: 1,
            f20: 2,
            f24: 0,
        };
        assert_eq!(r618fr_5105d0(&o), 3);
    }

    #[test]
    fn r618fr_524620_stages_f32_dot_product() {
        let a1 = [1.5f32, -2.25, 0.5];
        let mut a2 = [0.0f32; 9];
        a2[6] = 2.0;
        a2[7] = 4.0;
        a2[8] = 8.0;
        let r = r618fr_524620(&a1, &a2);
        assert_eq!(r, -2.0);
        assert_eq!(r.to_bits(), 0xC000_0000);
        // x87 stores each stage to f32: 1.0 + 2^-24 rounds to even 1.0 twice.
        let a1 = [1.0f32, 1.0, 1.0];
        let mut a2 = [0.0f32; 9];
        a2[6] = 1.0;
        a2[7] = f32::from_bits(0x3380_0000); // 2^-24
        a2[8] = f32::from_bits(0x3380_0000);
        let r = r618fr_524620(&a1, &a2);
        assert_eq!(r.to_bits(), 0x3F80_0000);
        // approximate case: 0.1*0.7 + 0.2*0.8 + 0.3*0.9 ~= 0.5.
        let a1 = [0.1f32, 0.2, 0.3];
        let mut a2 = [0.0f32; 9];
        a2[6] = 0.7;
        a2[7] = 0.8;
        a2[8] = 0.9;
        let r = r618fr_524620(&a1, &a2);
        assert!((r - 0.5).abs() < 1e-6, "{}", r);
        assert_eq!(r.to_bits(), 0x3F00_0000);
    }
}
