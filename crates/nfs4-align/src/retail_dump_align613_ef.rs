//! Round 613 Batch EF -- dump-numeric alignment of 28 tiny functions (25..27 B).
//!
//! Evidence: code bytes, direct `call rel32` targets, IAT pointer slots and data
//! globals come from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! Every body is byte-identical in 7/7 dumps.  No image or perceptual metric is
//! used.  IAT names (SetEvent, CloseHandle, SetLastError, SetCurrentDirectoryA)
//! come from `re/ida/out/imports.json` at the same EAs.
//!
//! | EA | size | shape |
//! |---|---|---|
//! | 0x004AF190 .. 0x00541D10 (15 EAs) | 25 | shared identity body: returns a1; dead `inc [ebp-4]` |
//! | 0x00546B30 | 25 | SetEvent(a1); return CloseHandle(a1) |
//! | 0x0055F4C0 | 25 | sub_575B80([a1+0x3C], a1); [a1+0x38]=0; return 1 |
//! | 0x00571590 | 25 | return sub_56E540(0x9EC33C, 0x571430) |
//! | 0x0046F940 | 26 | byte[a1+8] |= 1; return a1 |
//! | 0x0051A9A0 | 26 | dword[a1+0xAC]=0; return a1 |
//! | 0x00552170 | 26 | dword_9E6D54=0; dword_5C445C=0; dword_5C4458=0; return 0 |
//! | 0x00566D40 | 26 | SetLastError(0); return SetCurrentDirectoryA(a1) |
//! | 0x00448520 | 27 | return (*(fn *)(a1+0x588))(a1) |
//! | 0x00462810 .. 0x0046FDB0 (5 EAs) | 27 | shared zero body: `xor eax,eax`; returns 0 |

#![allow(dead_code)]

/// Dump order used by every `R613EF_*` per-dump array.
pub const R613EF_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

/// Entry EA, body size, SHA-256 and FNV-1a of the dumped code bytes (identical 7/7).
pub const R613EF_EAS: [u32; 28] = [
    0x004AF190, 0x004AF2F0, 0x004AF3D0, 0x004B2670, 0x004B3000, 0x004B3020, 0x004B68E0, 0x004B6CF0,
    0x004BCB30, 0x004BE200, 0x004BF2E0, 0x004BF400, 0x0052EC20, 0x00541900, 0x00541D10, 0x00546B30,
    0x0055F4C0, 0x00571590, 0x0046F940, 0x0051A9A0, 0x00552170, 0x00566D40, 0x00448520, 0x00462810,
    0x004652A0, 0x004652C0, 0x0046FAA0, 0x0046FDB0,
];

pub const R613EF_SIZES: [u16; 28] = [
    25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 26, 26, 26, 26, 27, 27,
    27, 27, 27, 27,
];

pub const R613EF_CODE_SHA256: [&str; 28] = [
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
    "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd",
    "46fecf8156fffc24e37c88f79e9c35f493fd1b683d38f6943dce2902d6723a09",
    "7698e92550da7659f685f9fb6ae9a4692cfdf96e79c94532de3456df4ad690a7",
    "9c68407b638915d977f621e95e7e5ae48c3e5bc44e3b9ace3bc4e91fc9a03374",
    "2814a9850c615170cd6c980e22f85533053dcb280484399f93111a96ff403c23",
    "3685ac094378aa4655a7eaea9e44bc63083fba14c0f7b1311fc51e42906aff41",
    "94829b8723278a5e01801d96eb00abb30b36b38616e182fc6cf8286ac2a73e7f",
    "41abb2c9356294b10f1a5f29d2fb49e5b705a0fe99077c4067912711f03d6cfb",
    "c3c82bb4fb9b51c48f7c4be985e594b7213fc195a0e4cc33d27af991fb9da277",
    "773d50cc09ce478f042a492c7ba1647bb75acaa0b45f12f18c1c98e1e45ddfbb",
    "773d50cc09ce478f042a492c7ba1647bb75acaa0b45f12f18c1c98e1e45ddfbb",
    "773d50cc09ce478f042a492c7ba1647bb75acaa0b45f12f18c1c98e1e45ddfbb",
    "773d50cc09ce478f042a492c7ba1647bb75acaa0b45f12f18c1c98e1e45ddfbb",
    "773d50cc09ce478f042a492c7ba1647bb75acaa0b45f12f18c1c98e1e45ddfbb",
];

pub const R613EF_CODE_FNV64: [u64; 28] = [
    0xA6088D6EC65EB098,
    0xA6088D6EC65EB098,
    0xA6088D6EC65EB098,
    0xA6088D6EC65EB098,
    0xA6088D6EC65EB098,
    0xA6088D6EC65EB098,
    0xA6088D6EC65EB098,
    0xA6088D6EC65EB098,
    0xA6088D6EC65EB098,
    0xA6088D6EC65EB098,
    0xA6088D6EC65EB098,
    0xA6088D6EC65EB098,
    0xA6088D6EC65EB098,
    0xA6088D6EC65EB098,
    0xA6088D6EC65EB098,
    0x9512375A32A5C4B7,
    0x31E8A416C35EC150,
    0xF2F58B65C3741777,
    0x74288D8431DED1FD,
    0x9D47A53CCC66659B,
    0xB3791309E01FAB7C,
    0xFFDC128FD6888651,
    0xF362D2E7279D31E8,
    0xC914DDC5944C9AE9,
    0xC914DDC5944C9AE9,
    0xC914DDC5944C9AE9,
    0xC914DDC5944C9AE9,
    0xC914DDC5944C9AE9,
];

/// Shared 25-byte body (15 EAs): prologue; `mov eax,[ebp-8]`; `mov [ebp-4],eax`;
/// `mov eax,[ebp-4]`; dead `inc dword [ebp-4]`; epilogue.  Returns a1 (eax arg).
pub const R613EF_IDENT25: &[u8] = &[
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B,
    0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
];

/// Shared 27-byte body (5 EAs): the 25-byte prefix with `inc [ebp-4]` followed by
/// `xor eax,eax` at +21; returns 0.
pub const R613EF_ZERO27: &[u8] = &[
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B,
    0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
];

/// Dumped body per EA (7/7 identical); 15 entries alias `R613EF_IDENT25`,
/// 5 alias `R613EF_ZERO27`.
pub const R613EF_CODE: [&[u8]; 28] = [
    R613EF_IDENT25,
    R613EF_IDENT25,
    R613EF_IDENT25,
    R613EF_IDENT25,
    R613EF_IDENT25,
    R613EF_IDENT25,
    R613EF_IDENT25,
    R613EF_IDENT25,
    R613EF_IDENT25,
    R613EF_IDENT25,
    R613EF_IDENT25,
    R613EF_IDENT25,
    R613EF_IDENT25,
    R613EF_IDENT25,
    R613EF_IDENT25,
    &[
        0x53, 0x51, 0x52, 0x89, 0xC3, 0x50, 0x2E, 0xFF, 0x15, 0x34, 0xF6, 0x58, 0x00, 0x53, 0x2E,
        0xFF, 0x15, 0xBC, 0xF4, 0x58, 0x00, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x89, 0xC2, 0x8B, 0x40, 0x3C, 0xE8, 0xB5, 0x66, 0x01, 0x00, 0xC7, 0x42, 0x38, 0x00,
        0x00, 0x00, 0x00, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x52, 0xBB, 0x01, 0x00, 0x00, 0x00, 0xBA, 0x30, 0x14, 0x57, 0x00, 0xB8, 0x3C, 0xC3,
        0x9E, 0x00, 0xE8, 0x9A, 0xCF, 0xFF, 0xFF, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0x80, 0x48, 0x08, 0x01, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xC7, 0x80, 0xAC,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x31, 0xD2, 0x89, 0x15, 0x54, 0x6D, 0x9E, 0x00, 0xA1, 0x54, 0x6D, 0x9E, 0x00, 0xA3,
        0x5C, 0x44, 0x5C, 0x00, 0xA3, 0x58, 0x44, 0x5C, 0x00, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x89, 0xC3, 0x6A, 0x00, 0x2E, 0xFF, 0x15, 0x40, 0xF6, 0x58, 0x00, 0x53,
        0x2E, 0xFF, 0x15, 0x20, 0xF6, 0x58, 0x00, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x55,
        0xFC, 0xFF, 0x92, 0x88, 0x05, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    R613EF_ZERO27,
    R613EF_ZERO27,
    R613EF_ZERO27,
    R613EF_ZERO27,
    R613EF_ZERO27,
];

/// Direct `call rel32` instructions as `(offset-in-body, target)`.
pub const R613EF_DIRECT_CALLS: [&[(u8, u32)]; 28] = [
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
    &[],
    &[(6, 0x00575B80)],
    &[(17, 0x0056E540)],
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

// ---------------------------------------------------------------------------
// Dump-observed globals (7 values in R613EF_DUMPS order).
// ---------------------------------------------------------------------------

/// IAT slot 0x0058F634 = KERNEL32 SetEvent (`imports.json`).
pub const R613EF_IAT_58F634: [u32; 7] = [
    0x761A32F0, 0x761A32F0, 0x761A32F0, 0x761A32F0, 0x761A32F0, 0x767332F0, 0x767332F0,
];
/// IAT slot 0x0058F4BC = KERNEL32 CloseHandle (`imports.json`).
pub const R613EF_IAT_58F4BC: [u32; 7] = [
    0x761A3150, 0x761A3150, 0x761A3150, 0x761A3150, 0x761A3150, 0x76733150, 0x76733150,
];
/// IAT slot 0x0058F640 = KERNEL32 SetLastError (`imports.json`).
pub const R613EF_IAT_58F640: [u32; 7] = [
    0x7619E240, 0x7619E240, 0x7619E240, 0x7619E240, 0x7619E240, 0x7672E240, 0x7672E240,
];
/// IAT slot 0x0058F620 = KERNEL32 SetCurrentDirectoryA (`imports.json`).
pub const R613EF_IAT_58F620: [u32; 7] = [
    0x761B6EC0, 0x761B6EC0, 0x761B6EC0, 0x761B6EC0, 0x761B6EC0, 0x76746EC0, 0x76746EC0,
];

/// `dword_9E6D54` (0x009E6D54).
pub const R613EF_DWORD_9E6D54: [u32; 7] = [4066, 3960, 3962, 4527, 4527, 2328, 5712];
/// `dword_5C445C` (0x005C445C).
pub const R613EF_DWORD_5C445C: [u32; 7] = [2902, 2882, 2883, 2887, 2884, 2312, 5423];
/// `dword_5C4458` (0x005C4458).
pub const R613EF_DWORD_5C4458: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];

/// 16 bytes at context 0x009EC33C (all zero in 7/7 dumps).
pub const R613EF_BYTES_9EC33C: [[u8; 16]; 7] = [[0; 16]; 7];

/// First 16 code bytes at callback 0x00571430 (7/7 dumps).
pub const R613EF_CALLBACK_571430_16: [u8; 16] = [
    0x53, 0x51, 0x56, 0x57, 0x55, 0x83, 0xEC, 0x14, 0x8B, 0x50, 0x08, 0x8B, 0x0A, 0x89, 0x44, 0x24,
];
pub const R613EF_CALLBACK_571430_SHA256: &str =
    "22845d628415b6fc160f5ff4f0e56a42acf6b67290f6b93e7ed0ab47aa1a0333";
pub const R613EF_CALLBACK_571430_FNV64: u64 = 0x51247C0229F0C851;

// Field offsets / immediates decoded from the dumped bodies.
pub const R613EF_546B30_SETEVENT_IAT: u32 = 0x0058_F634;
pub const R613EF_546B30_CLOSEHANDLE_IAT: u32 = 0x0058_F4BC;
pub const R613EF_55F4C0_FIELD_3C: u32 = 0x3C;
pub const R613EF_55F4C0_FIELD_38: u32 = 0x38;
pub const R613EF_571590_CTX: u32 = 0x009E_C33C;
pub const R613EF_571590_CALLBACK: u32 = 0x0057_1430;
pub const R613EF_46F940_FLAG_OFF: u32 = 8;
pub const R613EF_46F940_BIT: u8 = 1;
pub const R613EF_51A9A0_FIELD: u32 = 0xAC;
pub const R613EF_566D40_SETLASTERROR_IAT: u32 = 0x0058_F640;
pub const R613EF_566D40_SETCURDIR_IAT: u32 = 0x0058_F620;
pub const R613EF_448520_SLOT: u32 = 0x588;

/// Decode the `call rel32` target at `off` in a dumped body.
pub fn r613ef_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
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

/// Shared identity semantics for the 15 25-byte bodies (returns eax = a1).
pub fn r613ef_identity25(a1: u32) -> u32 {
    a1
}

pub fn r613ef_4af190(a1: u32) -> u32 {
    r613ef_identity25(a1)
}
pub fn r613ef_4af2f0(a1: u32) -> u32 {
    r613ef_identity25(a1)
}
pub fn r613ef_4af3d0(a1: u32) -> u32 {
    r613ef_identity25(a1)
}
pub fn r613ef_4b2670(a1: u32) -> u32 {
    r613ef_identity25(a1)
}
pub fn r613ef_4b3000(a1: u32) -> u32 {
    r613ef_identity25(a1)
}
pub fn r613ef_4b3020(a1: u32) -> u32 {
    r613ef_identity25(a1)
}
pub fn r613ef_4b68e0(a1: u32) -> u32 {
    r613ef_identity25(a1)
}
pub fn r613ef_4b6cf0(a1: u32) -> u32 {
    r613ef_identity25(a1)
}
pub fn r613ef_4bcb30(a1: u32) -> u32 {
    r613ef_identity25(a1)
}
pub fn r613ef_4be200(a1: u32) -> u32 {
    r613ef_identity25(a1)
}
pub fn r613ef_4bf2e0(a1: u32) -> u32 {
    r613ef_identity25(a1)
}
pub fn r613ef_4bf400(a1: u32) -> u32 {
    r613ef_identity25(a1)
}
pub fn r613ef_52ec20(a1: u32) -> u32 {
    r613ef_identity25(a1)
}
pub fn r613ef_541900(a1: u32) -> u32 {
    r613ef_identity25(a1)
}
pub fn r613ef_541d10(a1: u32) -> u32 {
    r613ef_identity25(a1)
}

/// `sub_546B30` @ 0x00546B30: `SetEvent(a1)` then return `CloseHandle(a1)`
/// (indirect calls through IAT slots 0x58F634 and 0x58F4BC).
pub fn r613ef_546b30(
    a1: u32,
    set_event: impl FnOnce(u32),
    close_handle: impl FnOnce(u32) -> i32,
) -> i32 {
    set_event(a1);
    close_handle(a1)
}

/// `sub_55F4C0` @ 0x0055F4C0: `sub_575B80(dword[a1+0x3C], a1)`;
/// `dword[a1+0x38] = 0`; return 1.
pub fn r613ef_55f4c0(
    a1: u32,
    field_3c: u32,
    call_575b80: impl FnOnce(u32, u32),
    field_38: &mut u32,
) -> u32 {
    call_575b80(field_3c, a1);
    *field_38 = 0;
    1
}

/// `sub_571590` @ 0x00571590: return `sub_56E540(eax=0x9EC33C, edx=0x571430)`.
pub fn r613ef_571590(call_56e540: impl FnOnce(u32, u32) -> i32) -> i32 {
    call_56e540(R613EF_571590_CTX, R613EF_571590_CALLBACK)
}

/// `sub_46F940` @ 0x0046F940: `byte[a1+8] |= 1`; return a1.
pub fn r613ef_46f940(a1: u32, flags_at_8: &mut u8) -> u32 {
    *flags_at_8 |= R613EF_46F940_BIT;
    a1
}

/// `sub_51A9A0` @ 0x0051A9A0: `dword[a1+0xAC] = 0`; return a1.
pub fn r613ef_51a9a0(a1: u32, field_ac: &mut u32) -> u32 {
    *field_ac = 0;
    a1
}

/// `sub_552170` @ 0x00552170: zero `dword_9E6D54`, `dword_5C445C`, `dword_5C4458`;
/// return 0.
pub fn r613ef_552170(g_9e6d54: &mut u32, g_5c445c: &mut u32, g_5c4458: &mut u32) -> u32 {
    *g_9e6d54 = 0;
    *g_5c445c = 0;
    *g_5c4458 = 0;
    0
}

/// `sub_566D40` @ 0x00566D40: `SetLastError(0)`; return `SetCurrentDirectoryA(a1)`
/// (IAT slots 0x58F640 and 0x58F620).
pub fn r613ef_566d40(
    a1: u32,
    set_last_error: impl FnOnce(u32),
    set_current_directory: impl FnOnce(u32) -> i32,
) -> i32 {
    set_last_error(0);
    set_current_directory(a1)
}

/// `sub_448520` @ 0x00448520: `return (*(fn *)(a1+0x588))(a1)`.
pub fn r613ef_448520(a1: u32, dispatch: impl FnOnce(u32) -> i32) -> i32 {
    dispatch(a1)
}

/// Shared zero semantics for the five 27-byte bodies.
pub fn r613ef_zero27(_a1: u32) -> u32 {
    0
}

pub fn r613ef_462810(a1: u32) -> u32 {
    r613ef_zero27(a1)
}
pub fn r613ef_4652a0(a1: u32) -> u32 {
    r613ef_zero27(a1)
}
pub fn r613ef_4652c0(a1: u32) -> u32 {
    r613ef_zero27(a1)
}
pub fn r613ef_46faa0(a1: u32) -> u32 {
    r613ef_zero27(a1)
}
pub fn r613ef_46fdb0(a1: u32) -> u32 {
    r613ef_zero27(a1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn r613ef_dump_code_table_matches_dump_shapes() {
        assert_eq!(R613EF_EAS.len(), 28);
        assert_eq!(R613EF_SIZES.len(), 28);
        assert_eq!(R613EF_CODE_SHA256.len(), 28);
        assert_eq!(R613EF_CODE_FNV64.len(), 28);
        assert_eq!(R613EF_CODE.len(), 28);
        assert_eq!(R613EF_DIRECT_CALLS.len(), 28);
        assert_eq!(R613EF_EAS[0], 0x004A_F190);
        assert_eq!(R613EF_SIZES[0], 25);
        assert_eq!(R613EF_EAS[27], 0x0046_FDB0);
        assert_eq!(R613EF_SIZES[27], 27);
        let mut calls = 0usize;
        for i in 0..28 {
            assert_eq!(
                R613EF_CODE[i].len(),
                R613EF_SIZES[i] as usize,
                "EA {:#x}",
                R613EF_EAS[i]
            );
            for &(off, target) in R613EF_DIRECT_CALLS[i] {
                assert_eq!(
                    r613ef_call_target(R613EF_CODE[i], R613EF_EAS[i], off as usize),
                    Some(target),
                    "EA {:#x} call at +{}",
                    R613EF_EAS[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 2);
        // 15 EAs share the exact 25-byte body; 5 EAs share the 27-byte body.
        assert!(R613EF_CODE[..15].iter().all(|c| *c == R613EF_IDENT25));
        assert!(R613EF_CODE[23..].iter().all(|c| *c == R613EF_ZERO27));
        assert_eq!(R613EF_IDENT25.len(), 25);
        assert_eq!(R613EF_ZERO27.len(), 27);
        assert_eq!(&R613EF_IDENT25[21..], &[0x89, 0xEC, 0x5D, 0xC3]);
        assert_eq!(&R613EF_ZERO27[21..23], &[0x31, 0xC0]);
        assert_eq!(
            R613EF_CODE_SHA256[0],
            "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd"
        );
        assert_eq!(R613EF_CODE_FNV64[0], 0xA608_8D6E_C65E_B098);
        assert_eq!(
            R613EF_CODE_SHA256[23],
            "773d50cc09ce478f042a492c7ba1647bb75acaa0b45f12f18c1c98e1e45ddfbb"
        );
        assert_eq!(R613EF_CODE_FNV64[23], 0xC914_DDC5_944C_9AE9);
        // Dumped immediate/offset fields used by the bodies.
        assert_eq!(
            R613EF_CODE[15]
                .windows(4)
                .filter(|w| *w == &R613EF_546B30_SETEVENT_IAT.to_le_bytes()[..])
                .count(),
            1
        );
        assert_eq!(
            R613EF_CODE[15]
                .windows(4)
                .filter(|w| *w == &R613EF_546B30_CLOSEHANDLE_IAT.to_le_bytes()[..])
                .count(),
            1
        );
        assert_eq!(
            R613EF_CODE[21]
                .windows(4)
                .filter(|w| *w == &R613EF_566D40_SETLASTERROR_IAT.to_le_bytes()[..])
                .count(),
            1
        );
        assert_eq!(
            R613EF_CODE[21]
                .windows(4)
                .filter(|w| *w == &R613EF_566D40_SETCURDIR_IAT.to_le_bytes()[..])
                .count(),
            1
        );
        assert_eq!(
            &R613EF_CODE[16][3..6],
            &[0x8B, 0x40, R613EF_55F4C0_FIELD_3C as u8]
        );
        assert_eq!(
            &R613EF_CODE[16][11..18],
            &[0xC7, 0x42, R613EF_55F4C0_FIELD_38 as u8, 0, 0, 0, 0]
        );
        assert_eq!(&R613EF_CODE[17][7..12], &[0xBA, 0x30, 0x14, 0x57, 0x00]);
        assert_eq!(&R613EF_CODE[17][12..17], &[0xB8, 0x3C, 0xC3, 0x9E, 0x00]);
        assert_eq!(
            &R613EF_CODE[18][18..22],
            &[0x80, 0x48, R613EF_46F940_FLAG_OFF as u8, R613EF_46F940_BIT]
        );
        assert_eq!(
            &R613EF_CODE[19][12..19],
            &[0xC7, 0x80, R613EF_51A9A0_FIELD as u8, 0, 0, 0, 0]
        );
        assert_eq!(
            &R613EF_CODE[20][3..9],
            &[0x89, 0x15, 0x54, 0x6D, 0x9E, 0x00]
        );
        assert_eq!(&R613EF_CODE[20][14..19], &[0xA3, 0x5C, 0x44, 0x5C, 0x00]);
        assert_eq!(&R613EF_CODE[20][19..24], &[0xA3, 0x58, 0x44, 0x5C, 0x00]);
        assert_eq!(
            &R613EF_CODE[22][16..22],
            &[
                0xFF,
                0x92,
                (R613EF_448520_SLOT & 0xFF) as u8,
                (R613EF_448520_SLOT >> 8) as u8,
                0,
                0
            ]
        );
    }

    #[test]
    fn r613ef_identity25_returns_arg_for_15_dump_bodies() {
        let fns: [fn(u32) -> u32; 15] = [
            r613ef_4af190,
            r613ef_4af2f0,
            r613ef_4af3d0,
            r613ef_4b2670,
            r613ef_4b3000,
            r613ef_4b3020,
            r613ef_4b68e0,
            r613ef_4b6cf0,
            r613ef_4bcb30,
            r613ef_4be200,
            r613ef_4bf2e0,
            r613ef_4bf400,
            r613ef_52ec20,
            r613ef_541900,
            r613ef_541d10,
        ];
        for (i, f) in fns.iter().enumerate() {
            for &a in &[0u32, 1, 0x7FFF_FFFF, 0x8000_0000, 0xFFFF_FFFF, 0xDEAD_BEEF] {
                assert_eq!(f(a), a, "fn {i} arg {a:#x}");
            }
            assert_eq!(
                R613EF_CODE_SHA256[i],
                "139e3fb0448096045518e54072931df6928704c455f131cf91157c29fd2a8fbd"
            );
            assert_eq!(R613EF_CODE_FNV64[i], 0xA608_8D6E_C65E_B098);
            assert_eq!(R613EF_SIZES[i], 25);
        }
    }

    #[test]
    fn r613ef_zero27_returns_zero_for_5_dump_bodies() {
        let fns: [fn(u32) -> u32; 5] = [
            r613ef_462810,
            r613ef_4652a0,
            r613ef_4652c0,
            r613ef_46faa0,
            r613ef_46fdb0,
        ];
        for (i, f) in fns.iter().enumerate() {
            let idx = 23 + i;
            for &a in &[0u32, 1, 0xFFFF_FFFF, 0x1234_5678] {
                assert_eq!(f(a), 0, "fn {idx} arg {a:#x}");
            }
            assert_eq!(
                R613EF_CODE_SHA256[idx],
                "773d50cc09ce478f042a492c7ba1647bb75acaa0b45f12f18c1c98e1e45ddfbb"
            );
            assert_eq!(R613EF_CODE_FNV64[idx], 0xC914_DDC5_944C_9AE9);
            assert_eq!(R613EF_SIZES[idx], 27);
        }
    }

    #[test]
    fn r613ef_546b30_set_event_then_close_handle() {
        assert_eq!(
            R613EF_IAT_58F634,
            [
                0x761A_32F0,
                0x761A_32F0,
                0x761A_32F0,
                0x761A_32F0,
                0x761A_32F0,
                0x7673_32F0,
                0x7673_32F0
            ]
        );
        assert_eq!(
            R613EF_IAT_58F4BC,
            [
                0x761A_3150,
                0x761A_3150,
                0x761A_3150,
                0x761A_3150,
                0x761A_3150,
                0x7673_3150,
                0x7673_3150
            ]
        );
        assert_eq!(R613EF_546B30_SETEVENT_IAT, 0x0058_F634);
        assert_eq!(R613EF_546B30_CLOSEHANDLE_IAT, 0x0058_F4BC);
        let log = RefCell::new(Vec::<&'static str>::new());
        let r = r613ef_546b30(
            0x1234,
            |h| {
                assert_eq!(h, 0x1234);
                log.borrow_mut().push("SetEvent");
            },
            |h| {
                assert_eq!(h, 0x1234);
                log.borrow_mut().push("CloseHandle");
                7
            },
        );
        assert_eq!(r, 7);
        assert_eq!(*log.borrow(), ["SetEvent", "CloseHandle"]);
    }

    #[test]
    fn r613ef_55f4c0_calls_575b80_with_field_3c_then_clears_38() {
        let log = RefCell::new(Vec::<(u32, u32)>::new());
        let mut field_38 = 0xFFFF_FFFFu32;
        let r = r613ef_55f4c0(
            0x1000,
            0x2222,
            |x, y| log.borrow_mut().push((x, y)),
            &mut field_38,
        );
        assert_eq!(r, 1);
        assert_eq!(*log.borrow(), [(0x2222, 0x1000)]);
        assert_eq!(field_38, 0);
        assert_eq!(R613EF_55F4C0_FIELD_3C, 0x3C);
        assert_eq!(R613EF_55F4C0_FIELD_38, 0x38);
        assert_eq!(
            r613ef_call_target(R613EF_CODE[16], R613EF_EAS[16], 6),
            Some(0x0057_5B80)
        );
    }

    #[test]
    fn r613ef_571590_calls_56e540_with_9ec33c_and_571430() {
        assert_eq!(R613EF_571590_CTX, 0x009E_C33C);
        assert_eq!(R613EF_571590_CALLBACK, 0x0057_1430);
        assert_eq!(R613EF_BYTES_9EC33C, [[0u8; 16]; 7]);
        assert_eq!(
            R613EF_CALLBACK_571430_16,
            [
                0x53, 0x51, 0x56, 0x57, 0x55, 0x83, 0xEC, 0x14, 0x8B, 0x50, 0x08, 0x8B, 0x0A, 0x89,
                0x44, 0x24
            ]
        );
        assert_eq!(
            R613EF_CALLBACK_571430_SHA256,
            "22845d628415b6fc160f5ff4f0e56a42acf6b67290f6b93e7ed0ab47aa1a0333"
        );
        assert_eq!(R613EF_CALLBACK_571430_FNV64, 0x5124_7C02_29F0_C851);
        let mut seen = (0u32, 0u32);
        let r = r613ef_571590(|ctx, cb| {
            seen = (ctx, cb);
            5
        });
        assert_eq!(seen, (0x009E_C33C, 0x0057_1430));
        assert_eq!(r, 5);
        assert_eq!(
            r613ef_call_target(R613EF_CODE[17], R613EF_EAS[17], 17),
            Some(0x0056_E540)
        );
    }

    #[test]
    fn r613ef_46f940_sets_bit0_at_offset_8_and_returns_arg() {
        let mut f = 0xF0u8;
        assert_eq!(r613ef_46f940(0xABCD, &mut f), 0xABCD);
        assert_eq!(f, 0xF1);
        let mut f = 0x01u8;
        assert_eq!(r613ef_46f940(0, &mut f), 0);
        assert_eq!(f, 0x01);
        assert_eq!(R613EF_46F940_FLAG_OFF, 8);
        assert_eq!(R613EF_46F940_BIT, 1);
    }

    #[test]
    fn r613ef_51a9a0_clears_dword_ac_and_returns_arg() {
        let mut v = 0xFFFF_FFFFu32;
        assert_eq!(r613ef_51a9a0(0x4444, &mut v), 0x4444);
        assert_eq!(v, 0);
        assert_eq!(R613EF_51A9A0_FIELD, 0xAC);
    }

    #[test]
    fn r613ef_552170_clears_three_globals_and_returns_zero() {
        assert_eq!(
            R613EF_DWORD_9E6D54,
            [4066, 3960, 3962, 4527, 4527, 2328, 5712]
        );
        assert_eq!(
            R613EF_DWORD_5C445C,
            [2902, 2882, 2883, 2887, 2884, 2312, 5423]
        );
        assert_eq!(R613EF_DWORD_5C4458, [0u32; 7]);
        let (mut a, mut b, mut c) = (1u32, 2u32, 3u32);
        assert_eq!(r613ef_552170(&mut a, &mut b, &mut c), 0);
        assert_eq!((a, b, c), (0, 0, 0));
    }

    #[test]
    fn r613ef_566d40_sets_last_error_0_then_chdir() {
        assert_eq!(
            R613EF_IAT_58F640,
            [
                0x7619_E240,
                0x7619_E240,
                0x7619_E240,
                0x7619_E240,
                0x7619_E240,
                0x7672_E240,
                0x7672_E240
            ]
        );
        assert_eq!(
            R613EF_IAT_58F620,
            [
                0x761B_6EC0,
                0x761B_6EC0,
                0x761B_6EC0,
                0x761B_6EC0,
                0x761B_6EC0,
                0x7674_6EC0,
                0x7674_6EC0
            ]
        );
        let log = RefCell::new(Vec::<u32>::new());
        let r = r613ef_566d40(
            0x2000,
            |e| {
                assert_eq!(e, 0);
                log.borrow_mut().push(e);
            },
            |p| {
                assert_eq!(p, 0x2000);
                log.borrow_mut().push(p);
                1
            },
        );
        assert_eq!(r, 1);
        assert_eq!(*log.borrow(), [0, 0x2000]);
    }

    #[test]
    fn r613ef_448520_calls_slot_588_with_self() {
        let mut seen = 0u32;
        let r = r613ef_448520(0x9000, |x| {
            seen = x;
            0x55
        });
        assert_eq!(seen, 0x9000);
        assert_eq!(r, 0x55);
        assert_eq!(R613EF_448520_SLOT, 0x588);
    }
}
