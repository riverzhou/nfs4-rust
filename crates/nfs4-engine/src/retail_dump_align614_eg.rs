//! Round 614 Batch EG -- dump-numeric alignment of 28 tiny functions (all 27 B).
//!
//! Evidence: every code byte and the one `call rel32` target come from the seven
//! sparse read-only dumps (`pairfinal`, `gstatecheck`, `gstatecheck2`, `inputlive`,
//! `inputlive2`, `dialog`, `pause`) read through `tools/research/dump_align_kit.py`
//! (ranges sidecars; never indexed by VA).  All 28 bodies are byte-identical in
//! 7/7 dumps.  No image or perceptual metric is used.
//!
//! | EA | size | shape |
//! |---|---|---|
//! | 0x0046FFE0 .. 0x004A31C0 (27 EAs, not 0x0048B0C0) | 27 | shared zero body: dead `inc [ebp-4]`; `xor eax,eax` at +21 returns 0 |
//! | 0x0048B0C0 | 27 | wrapper: `return sub_487D70(a1@eax, a2@ecx)` (call at +18) |

#![allow(dead_code)]

/// Dump order used by every `R614EG_*` per-dump array.
pub const R614EG_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

/// Entry EA, body size, SHA-256 and FNV-1a of the dumped code bytes (identical 7/7).
pub const R614EG_EAS: [u32; 28] = [
    0x0046_FFE0,
    0x0047_0000,
    0x0047_15B0,
    0x0047_62B0,
    0x0047_62D0,
    0x0047_6370,
    0x0047_6400,
    0x0047_D5B0,
    0x0047_D6B0,
    0x0047_D6E0,
    0x0047_DA00,
    0x0047_DB60,
    0x0048_64E0,
    0x0048_79C0,
    0x0048_7C30,
    0x0048_B0C0,
    0x0048_B630,
    0x0048_B680,
    0x0048_B700,
    0x0048_FDF0,
    0x0049_00E0,
    0x0049_6060,
    0x0049_60C0,
    0x0049_64B0,
    0x0049_64D0,
    0x004A_2650,
    0x004A_28D0,
    0x004A_31C0,
];

pub const R614EG_SIZES: [u16; 28] = [27; 28];

pub const R614EG_CODE_SHA256: [&str; 28] = [
    "773d50cc09ce478f042a492c7ba1647bb75acaa0b45f12f18c1c98e1e45ddfbb",
    "773d50cc09ce478f042a492c7ba1647bb75acaa0b45f12f18c1c98e1e45ddfbb",
    "773d50cc09ce478f042a492c7ba1647bb75acaa0b45f12f18c1c98e1e45ddfbb",
    "773d50cc09ce478f042a492c7ba1647bb75acaa0b45f12f18c1c98e1e45ddfbb",
    "773d50cc09ce478f042a492c7ba1647bb75acaa0b45f12f18c1c98e1e45ddfbb",
    "773d50cc09ce478f042a492c7ba1647bb75acaa0b45f12f18c1c98e1e45ddfbb",
    "773d50cc09ce478f042a492c7ba1647bb75acaa0b45f12f18c1c98e1e45ddfbb",
    "773d50cc09ce478f042a492c7ba1647bb75acaa0b45f12f18c1c98e1e45ddfbb",
    "773d50cc09ce478f042a492c7ba1647bb75acaa0b45f12f18c1c98e1e45ddfbb",
    "773d50cc09ce478f042a492c7ba1647bb75acaa0b45f12f18c1c98e1e45ddfbb",
    "773d50cc09ce478f042a492c7ba1647bb75acaa0b45f12f18c1c98e1e45ddfbb",
    "773d50cc09ce478f042a492c7ba1647bb75acaa0b45f12f18c1c98e1e45ddfbb",
    "773d50cc09ce478f042a492c7ba1647bb75acaa0b45f12f18c1c98e1e45ddfbb",
    "773d50cc09ce478f042a492c7ba1647bb75acaa0b45f12f18c1c98e1e45ddfbb",
    "773d50cc09ce478f042a492c7ba1647bb75acaa0b45f12f18c1c98e1e45ddfbb",
    "a1a19bd95420d2288574c45430aae04f199c48c275aabc522faf4d8f98177c8e",
    "773d50cc09ce478f042a492c7ba1647bb75acaa0b45f12f18c1c98e1e45ddfbb",
    "773d50cc09ce478f042a492c7ba1647bb75acaa0b45f12f18c1c98e1e45ddfbb",
    "773d50cc09ce478f042a492c7ba1647bb75acaa0b45f12f18c1c98e1e45ddfbb",
    "773d50cc09ce478f042a492c7ba1647bb75acaa0b45f12f18c1c98e1e45ddfbb",
    "773d50cc09ce478f042a492c7ba1647bb75acaa0b45f12f18c1c98e1e45ddfbb",
    "773d50cc09ce478f042a492c7ba1647bb75acaa0b45f12f18c1c98e1e45ddfbb",
    "773d50cc09ce478f042a492c7ba1647bb75acaa0b45f12f18c1c98e1e45ddfbb",
    "773d50cc09ce478f042a492c7ba1647bb75acaa0b45f12f18c1c98e1e45ddfbb",
    "773d50cc09ce478f042a492c7ba1647bb75acaa0b45f12f18c1c98e1e45ddfbb",
    "773d50cc09ce478f042a492c7ba1647bb75acaa0b45f12f18c1c98e1e45ddfbb",
    "773d50cc09ce478f042a492c7ba1647bb75acaa0b45f12f18c1c98e1e45ddfbb",
    "773d50cc09ce478f042a492c7ba1647bb75acaa0b45f12f18c1c98e1e45ddfbb",
];

pub const R614EG_CODE_FNV64: [u64; 28] = [
    0xC914_DDC5_944C_9AE9,
    0xC914_DDC5_944C_9AE9,
    0xC914_DDC5_944C_9AE9,
    0xC914_DDC5_944C_9AE9,
    0xC914_DDC5_944C_9AE9,
    0xC914_DDC5_944C_9AE9,
    0xC914_DDC5_944C_9AE9,
    0xC914_DDC5_944C_9AE9,
    0xC914_DDC5_944C_9AE9,
    0xC914_DDC5_944C_9AE9,
    0xC914_DDC5_944C_9AE9,
    0xC914_DDC5_944C_9AE9,
    0xC914_DDC5_944C_9AE9,
    0xC914_DDC5_944C_9AE9,
    0xC914_DDC5_944C_9AE9,
    0xCA09_6D59_E979_EE33,
    0xC914_DDC5_944C_9AE9,
    0xC914_DDC5_944C_9AE9,
    0xC914_DDC5_944C_9AE9,
    0xC914_DDC5_944C_9AE9,
    0xC914_DDC5_944C_9AE9,
    0xC914_DDC5_944C_9AE9,
    0xC914_DDC5_944C_9AE9,
    0xC914_DDC5_944C_9AE9,
    0xC914_DDC5_944C_9AE9,
    0xC914_DDC5_944C_9AE9,
    0xC914_DDC5_944C_9AE9,
    0xC914_DDC5_944C_9AE9,
];

/// Shared 27-byte body (27 EAs): prologue; copy eax through two stack slots; dead
/// `inc dword [ebp-4]` at +18; `xor eax,eax` at +21; epilogue.  Returns 0.
pub const R614EG_ZERO27: &[u8] = &[
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B,
    0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
];

/// 27-byte wrapper (0x0048B0C0): same prefix; `call rel32` at +18 -> 0x00487D70;
/// eax = a1 and ecx = a2 pass through untouched.  Returns the callee's eax.
pub const R614EG_WRAP27: &[u8] = &[
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B,
    0x45, 0xFC, 0xE8, 0x99, 0xCC, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0xC3,
];

/// Dumped body per EA (7/7 identical); 27 entries alias `R614EG_ZERO27`,
/// index 15 (0x0048B0C0) is `R614EG_WRAP27`.
pub const R614EG_CODE: [&[u8]; 28] = [
    R614EG_ZERO27,
    R614EG_ZERO27,
    R614EG_ZERO27,
    R614EG_ZERO27,
    R614EG_ZERO27,
    R614EG_ZERO27,
    R614EG_ZERO27,
    R614EG_ZERO27,
    R614EG_ZERO27,
    R614EG_ZERO27,
    R614EG_ZERO27,
    R614EG_ZERO27,
    R614EG_ZERO27,
    R614EG_ZERO27,
    R614EG_ZERO27,
    R614EG_WRAP27,
    R614EG_ZERO27,
    R614EG_ZERO27,
    R614EG_ZERO27,
    R614EG_ZERO27,
    R614EG_ZERO27,
    R614EG_ZERO27,
    R614EG_ZERO27,
    R614EG_ZERO27,
    R614EG_ZERO27,
    R614EG_ZERO27,
    R614EG_ZERO27,
    R614EG_ZERO27,
];

/// Direct `call rel32` instructions as `(offset-in-body, target)`.
pub const R614EG_DIRECT_CALLS: [&[(u8, u32)]; 28] = [
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[(18, 0x0048_7D70)],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
];

/// First 16 code bytes of the callee 0x00487D70 (7/7 dumps identical).
pub const R614EG_CALLEE_487D70_FIRST16: [u8; 16] = [
    0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x18, 0x89, 0x45, 0xE8, 0x8B, 0x45, 0xE8, 0x8B,
];
pub const R614EG_CALLEE_487D70_SHA256: &str =
    "811a2be98496547333d2c64a6a9a6f18338cbeda146586ace65ba90116b908d7";
pub const R614EG_CALLEE_487D70_FNV64: u64 = 0xF8B5_26B3_21AD_14A2;

/// Decode the `call rel32` target at `off` in a dumped body.
pub fn r614eg_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let end = off.checked_add(5)?;
    if code.get(off..end)?.first() != Some(&0xE8) {
        return None;
    }
    let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
    Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
}

// ===========================================================================
// Function bodies (EA order).
// ===========================================================================

/// Shared zero semantics for the 27 identical 27-byte bodies (ignores a1, returns 0).
pub fn r614eg_zero27(_a1: u32) -> u32 {
    0
}

pub fn r614eg_46ffe0(a1: u32) -> u32 {
    r614eg_zero27(a1)
}
pub fn r614eg_470000(a1: u32) -> u32 {
    r614eg_zero27(a1)
}
pub fn r614eg_4715b0(a1: u32) -> u32 {
    r614eg_zero27(a1)
}
pub fn r614eg_4762b0(a1: u32) -> u32 {
    r614eg_zero27(a1)
}
pub fn r614eg_4762d0(a1: u32) -> u32 {
    r614eg_zero27(a1)
}
pub fn r614eg_476370(a1: u32) -> u32 {
    r614eg_zero27(a1)
}
pub fn r614eg_476400(a1: u32) -> u32 {
    r614eg_zero27(a1)
}
pub fn r614eg_47d5b0(a1: u32) -> u32 {
    r614eg_zero27(a1)
}
pub fn r614eg_47d6b0(a1: u32) -> u32 {
    r614eg_zero27(a1)
}
pub fn r614eg_47d6e0(a1: u32) -> u32 {
    r614eg_zero27(a1)
}
pub fn r614eg_47da00(a1: u32) -> u32 {
    r614eg_zero27(a1)
}
pub fn r614eg_47db60(a1: u32) -> u32 {
    r614eg_zero27(a1)
}
pub fn r614eg_4864e0(a1: u32) -> u32 {
    r614eg_zero27(a1)
}
pub fn r614eg_4879c0(a1: u32) -> u32 {
    r614eg_zero27(a1)
}
pub fn r614eg_487c30(a1: u32) -> u32 {
    r614eg_zero27(a1)
}

/// `sub_48B0C0` @ 0x0048B0C0: forward a1 (eax) and a2 (ecx) to `sub_487D70`
/// (call at +18) and return its result.  The decompiled callee tears down the
/// four list/free slots a1[53..56]; the wrapper itself touches no memory.
pub fn r614eg_48b0c0(a1: u32, a2: u32, call_487d70: impl FnOnce(u32, u32) -> u32) -> u32 {
    call_487d70(a1, a2)
}

pub fn r614eg_48b630(a1: u32) -> u32 {
    r614eg_zero27(a1)
}
pub fn r614eg_48b680(a1: u32) -> u32 {
    r614eg_zero27(a1)
}
pub fn r614eg_48b700(a1: u32) -> u32 {
    r614eg_zero27(a1)
}
pub fn r614eg_48fdf0(a1: u32) -> u32 {
    r614eg_zero27(a1)
}
pub fn r614eg_4900e0(a1: u32) -> u32 {
    r614eg_zero27(a1)
}
pub fn r614eg_496060(a1: u32) -> u32 {
    r614eg_zero27(a1)
}
pub fn r614eg_4960c0(a1: u32) -> u32 {
    r614eg_zero27(a1)
}
pub fn r614eg_4964b0(a1: u32) -> u32 {
    r614eg_zero27(a1)
}
pub fn r614eg_4964d0(a1: u32) -> u32 {
    r614eg_zero27(a1)
}
pub fn r614eg_4a2650(a1: u32) -> u32 {
    r614eg_zero27(a1)
}
pub fn r614eg_4a28d0(a1: u32) -> u32 {
    r614eg_zero27(a1)
}
pub fn r614eg_4a31c0(a1: u32) -> u32 {
    r614eg_zero27(a1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn r614eg_fnv64(data: &[u8]) -> u64 {
        let mut h = 0xCBF2_9CE4_8422_2325u64;
        for &b in data {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    #[test]
    fn r614eg_dump_code_table_matches_dump_shapes() {
        assert_eq!(R614EG_EAS.len(), 28);
        assert_eq!(R614EG_SIZES.len(), 28);
        assert_eq!(R614EG_CODE_SHA256.len(), 28);
        assert_eq!(R614EG_CODE_FNV64.len(), 28);
        assert_eq!(R614EG_CODE.len(), 28);
        assert_eq!(R614EG_DIRECT_CALLS.len(), 28);
        assert_eq!(R614EG_EAS[0], 0x0046_FFE0);
        assert_eq!(R614EG_EAS[15], 0x0048_B0C0);
        assert_eq!(R614EG_EAS[27], 0x004A_31C0);
        let mut calls = 0usize;
        for i in 0..28 {
            assert_eq!(R614EG_SIZES[i], 27, "EA {:#x}", R614EG_EAS[i]);
            assert_eq!(
                R614EG_CODE[i].len(),
                R614EG_SIZES[i] as usize,
                "EA {:#x}",
                R614EG_EAS[i]
            );
            assert_eq!(
                r614eg_fnv64(R614EG_CODE[i]),
                R614EG_CODE_FNV64[i],
                "EA {:#x}",
                R614EG_EAS[i]
            );
            assert_eq!(R614EG_CODE_SHA256[i].len(), 64);
            for &(off, target) in R614EG_DIRECT_CALLS[i] {
                assert_eq!(
                    r614eg_call_target(R614EG_CODE[i], R614EG_EAS[i], off as usize),
                    Some(target),
                    "EA {:#x} call at +{}",
                    R614EG_EAS[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 1);
        assert_eq!(R614EG_CODE[15], R614EG_WRAP27);
        for i in (0..15).chain(16..28) {
            assert_eq!(R614EG_CODE[i], R614EG_ZERO27, "EA {:#x}", R614EG_EAS[i]);
        }
        assert_eq!(R614EG_ZERO27.len(), 27);
        assert_eq!(R614EG_WRAP27.len(), 27);
        assert_eq!(&R614EG_ZERO27[18..23], &[0xFF, 0x45, 0xFC, 0x31, 0xC0]);
        assert_eq!(&R614EG_ZERO27[23..], &[0x89, 0xEC, 0x5D, 0xC3]);
        assert_eq!(&R614EG_WRAP27[18..23], &[0xE8, 0x99, 0xCC, 0xFF, 0xFF]);
        assert_eq!(&R614EG_WRAP27[23..], &[0x89, 0xEC, 0x5D, 0xC3]);
        assert_eq!(
            R614EG_CODE_SHA256[0],
            "773d50cc09ce478f042a492c7ba1647bb75acaa0b45f12f18c1c98e1e45ddfbb"
        );
        assert_eq!(
            R614EG_CODE_SHA256[15],
            "a1a19bd95420d2288574c45430aae04f199c48c275aabc522faf4d8f98177c8e"
        );
        assert_eq!(R614EG_CODE_FNV64[0], 0xC914_DDC5_944C_9AE9);
        assert_eq!(R614EG_CODE_FNV64[15], 0xCA09_6D59_E979_EE33);
        assert_eq!(R614EG_CODE_FNV64[27], 0xC914_DDC5_944C_9AE9);
        assert_eq!(
            R614EG_CALLEE_487D70_FIRST16,
            [
                0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x18, 0x89, 0x45, 0xE8, 0x8B, 0x45,
                0xE8, 0x8B
            ]
        );
        assert_eq!(
            R614EG_CALLEE_487D70_SHA256,
            "811a2be98496547333d2c64a6a9a6f18338cbeda146586ace65ba90116b908d7"
        );
        assert_eq!(R614EG_CALLEE_487D70_FNV64, 0xF8B5_26B3_21AD_14A2);
    }

    #[test]
    fn r614eg_zero27_returns_zero_for_27_dump_bodies() {
        let fns: [fn(u32) -> u32; 27] = [
            r614eg_46ffe0,
            r614eg_470000,
            r614eg_4715b0,
            r614eg_4762b0,
            r614eg_4762d0,
            r614eg_476370,
            r614eg_476400,
            r614eg_47d5b0,
            r614eg_47d6b0,
            r614eg_47d6e0,
            r614eg_47da00,
            r614eg_47db60,
            r614eg_4864e0,
            r614eg_4879c0,
            r614eg_487c30,
            r614eg_48b630,
            r614eg_48b680,
            r614eg_48b700,
            r614eg_48fdf0,
            r614eg_4900e0,
            r614eg_496060,
            r614eg_4960c0,
            r614eg_4964b0,
            r614eg_4964d0,
            r614eg_4a2650,
            r614eg_4a28d0,
            r614eg_4a31c0,
        ];
        assert_eq!(fns.len(), 27);
        for f in fns {
            for arg in [0u32, 1, 0x1234_5678, 0xFFFF_FFFF] {
                assert_eq!(f(arg), 0);
            }
        }
    }

    #[test]
    fn r614eg_48b0c0_forwards_eax_and_ecx_to_487d70() {
        for (a1, a2) in [(0u32, 0u32), (0x1234_5678, 0x9ABC_DEF0), (0xFFFF_FFFF, 1)] {
            let seen = RefCell::new(None);
            let ret = r614eg_48b0c0(a1, a2, |x, y| {
                *seen.borrow_mut() = Some((x, y));
                0x5A5A_5A5A
            });
            assert_eq!(ret, 0x5A5A_5A5A);
            assert_eq!(*seen.borrow(), Some((a1, a2)));
        }
        assert_eq!(
            r614eg_call_target(R614EG_WRAP27, 0x0048_B0C0, 18),
            Some(0x0048_7D70)
        );
    }

    #[test]
    fn r614eg_every_target_is_one_of_two_dump_shapes() {
        let mut zero = 0usize;
        let mut wrap = 0usize;
        for i in 0..28 {
            if i == 15 {
                assert_eq!(R614EG_CODE[i], R614EG_WRAP27);
                assert_eq!(R614EG_EAS[i], 0x0048_B0C0);
                wrap += 1;
            } else {
                assert_eq!(R614EG_CODE[i], R614EG_ZERO27);
                zero += 1;
            }
        }
        assert_eq!((zero, wrap), (27, 1));
    }
}
