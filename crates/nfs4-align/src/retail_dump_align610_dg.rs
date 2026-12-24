//! Round 610 Batch DG -- dump-numeric alignment of 28 tiny (3..10 byte) helpers.
//!
//! Bytes, hashes and globals were read with `tools/research/dump_align_kit.py`
//! from the seven ranges-mapped dumps (pairfinal, gstatecheck, gstatecheck2,
//! inputlive, inputlive2, dialog, pause). `kit.code_pin` reported identical
//! bytes in all seven dumps for every target below.
//!
//! Groups:
//! * 0x00553C30, 0x005590E0, 0x005611A0, 0x00564700, 0x00568570, 0x00570780,
//!   0x00589904: seven identical `xor eax,eax; ret` stubs (3 B).
//! * 0x00581310: `fnclex; ret` (3 B).
//! * 0x0054C344: `mov eax,[eax+8]; ret`.
//! * 0x0054CB20: return static table pointer 0x005C44A8.
//! * 0x00552000: store eax into global 0x005C4454, return eax.
//! * 0x00553A70: read dword 0x005C70C4.
//! * 0x00552980: store edx at +0x4C, ebx at +0x50, return the object.
//! * 0x00561904 / 0x00589810: indirect call through 0x005C7A84 (0x00578D7C,
//!   `_EFG_Format_`) / 0x005C61F3 (0x00563790, `nullsub_4`).
//! * 0x005499B0: store AL at 0x009EF372, return 0.
//! * 0x005490E4: store AX at 0x009E6D72 (high word), return 0.
//! * 0x005495FF: `mov eax,0; je +1; inc eax; ret` -> !ZF.
//! * 0x0055F2B0 / 0x0055F520: load [eax+0x3C], then tail-jump 0x00576180.
//! * 0x00557160 / 0x00557170 / 0x00557190 / 0x005571C0: virtual calls via
//!   the table at [a1+8], slots 0x10 / 0x14 / 0x1C / 0x28.
//! * 0x0040A2C0 / 0x0040CD10 / 0x004168C0 / 0x00438BC0: shared 10-byte
//!   `55 89 E5 E8 rel32 5D C3` wrappers calling 0x0040A1A0 / 0x0040CD20 /
//!   0x004168D0 / 0x00438BD0.
//!
//! No reference image, perceptual metric or parameter search is involved.
#![allow(dead_code)]

/// Dump order used by every per-dump constant in this module.
pub const R610DG_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R610DG_CODE_EA: [u32; 28] = [
    0x00553C30, 0x005590E0, 0x005611A0, 0x00564700, 0x00568570, 0x00570780, 0x00581310, 0x00589904,
    0x0054C344, 0x0054CB20, 0x00552000, 0x00553A70, 0x00552980, 0x00561904, 0x00589810, 0x005499B0,
    0x0055F2B0, 0x0055F520, 0x005490E4, 0x005495FF, 0x00557160, 0x00557170, 0x00557190, 0x005571C0,
    0x0040A2C0, 0x0040CD10, 0x004168C0, 0x00438BC0,
];

pub const R610DG_CODE_LEN: [u32; 28] = [
    3, 3, 3, 3, 3, 3, 3, 3, 4, 6, 6, 6, 7, 7, 7, 8, 8, 8, 9, 9, 9, 9, 9, 9, 10, 10, 10, 10,
];

pub const R610DG_CODE: [&[u8]; 28] = [
    &[0x31, 0xC0, 0xC3],
    &[0x31, 0xC0, 0xC3],
    &[0x31, 0xC0, 0xC3],
    &[0x31, 0xC0, 0xC3],
    &[0x31, 0xC0, 0xC3],
    &[0x31, 0xC0, 0xC3],
    &[0xDB, 0xE2, 0xC3],
    &[0x31, 0xC0, 0xC3],
    &[0x8B, 0x40, 0x08, 0xC3],
    &[0xB8, 0xA8, 0x44, 0x5C, 0x00, 0xC3],
    &[0xA3, 0x54, 0x44, 0x5C, 0x00, 0xC3],
    &[0xA1, 0xC4, 0x70, 0x5C, 0x00, 0xC3],
    &[0x89, 0x58, 0x50, 0x89, 0x50, 0x4C, 0xC3],
    &[0xFF, 0x15, 0x84, 0x7A, 0x5C, 0x00, 0xC3],
    &[0xFF, 0x15, 0xF3, 0x61, 0x5C, 0x00, 0xC3],
    &[0xA2, 0x72, 0xF3, 0x9E, 0x00, 0x31, 0xC0, 0xC3],
    &[0x8B, 0x40, 0x3C, 0xE9, 0xC8, 0x6E, 0x01, 0x00],
    &[0x8B, 0x40, 0x3C, 0xE9, 0x58, 0x6C, 0x01, 0x00],
    &[0x66, 0xA3, 0x72, 0x6D, 0x9E, 0x00, 0x31, 0xC0, 0xC3],
    &[0xB8, 0x00, 0x00, 0x00, 0x00, 0x74, 0x01, 0x40, 0xC3],
    &[0x56, 0x8B, 0x70, 0x08, 0xFF, 0x56, 0x10, 0x5E, 0xC3],
    &[0x51, 0x8B, 0x48, 0x08, 0xFF, 0x51, 0x14, 0x59, 0xC3],
    &[0x56, 0x8B, 0x70, 0x08, 0xFF, 0x56, 0x1C, 0x5E, 0xC3],
    &[0x52, 0x8B, 0x50, 0x08, 0xFF, 0x52, 0x28, 0x5A, 0xC3],
    &[0x55, 0x89, 0xE5, 0xE8, 0xD8, 0xFE, 0xFF, 0xFF, 0x5D, 0xC3],
    &[0x55, 0x89, 0xE5, 0xE8, 0x08, 0x00, 0x00, 0x00, 0x5D, 0xC3],
    &[0x55, 0x89, 0xE5, 0xE8, 0x08, 0x00, 0x00, 0x00, 0x5D, 0xC3],
    &[0x55, 0x89, 0xE5, 0xE8, 0x08, 0x00, 0x00, 0x00, 0x5D, 0xC3],
];

pub const R610DG_CODE_FNV64: [u64; 28] = [
    0x437EAA18167BA675,
    0x437EAA18167BA675,
    0x437EAA18167BA675,
    0x437EAA18167BA675,
    0x437EAA18167BA675,
    0x437EAA18167BA675,
    0x30820C1C9452A211,
    0x437EAA18167BA675,
    0x148E55F6FA774713,
    0xDE269133AC1C75F4,
    0x49D1B9F2E12391F7,
    0x282813719D9D3AA5,
    0x56D704F764626560,
    0x5E4F38646A8B4A08,
    0x2C224E88466226F6,
    0x57CEF6D9CB1CCD12,
    0xD26CFDA9C8859C42,
    0x9201AEF6E01C3288,
    0x6194561C696CC2CD,
    0x77CBDE7BD387E3E1,
    0x86F3BE3ED203A68E,
    0x2D8498C0A0CF0827,
    0x20D1AA3E98AEF0D2,
    0x74D0BCC4C2C765EA,
    0x7213DB23CCCC903A,
    0x00B08505595D62CE,
    0x00B08505595D62CE,
    0x00B08505595D62CE,
];

pub const R610DG_CODE_SHA256: [&str; 28] = [
    "251447ee91a9067dcd6ab96703133f617565974cd6c4819021760c4688c91abf",
    "251447ee91a9067dcd6ab96703133f617565974cd6c4819021760c4688c91abf",
    "251447ee91a9067dcd6ab96703133f617565974cd6c4819021760c4688c91abf",
    "251447ee91a9067dcd6ab96703133f617565974cd6c4819021760c4688c91abf",
    "251447ee91a9067dcd6ab96703133f617565974cd6c4819021760c4688c91abf",
    "251447ee91a9067dcd6ab96703133f617565974cd6c4819021760c4688c91abf",
    "10d8fca61d6289f475a76d91ea7ab1e2ae8efe2191d02970f44be06a2760822e",
    "251447ee91a9067dcd6ab96703133f617565974cd6c4819021760c4688c91abf",
    "c1bca4cbaa5b78bd8c93bb60d3901c5213d9dc5d83cd2092f96edcc69a7ab36d",
    "fe950611c9a96ac61fdb40a314e79565e973de4378b9aa1237e8126ef0cf6ed3",
    "b12848a14d17b1d56c6e8f783c343f124788931a00fa6cc067a9d596424def16",
    "2fa8b4fb88cf7ace8217d8a6bcb412f48e07b0349cf6cd46a9e370eb1ff8dbc9",
    "7603844a536f7f3aa43953efbfc5debf29dea85a218cf8172ea785ccc887397b",
    "0f1de63994fa6848afe3bc84c7d3617358e1f50e92e2f4b6a49b45b8bbb0fb01",
    "8ac4530563ace50c4991c51f4bad3053766eb76429b86c62fce3f6082493f093",
    "5d01effd138f0805f6688912c73e51cb863ef605a287470aa9d3b0114d126e93",
    "69921b5a7c604ba5a54e319431df6e3df7a8a62de48260095704d3d37b93c38b",
    "11660c7fef9ffe0c8d531a30b7e5eaa08bccdac32d114f189bfcea06137b5acb",
    "43ef01a526663b7cc003ccee5c2ee74b24e35965de485fd1f9c4de9310c29d02",
    "a6c373be11676d8d67babbb9723fb8bb2dc9e7e3155a4c97e3d93136584b8fbd",
    "bec81b8530ec4162beec72a3915f605dd2afb6d7063d51b82090cc3f97382166",
    "1e250a8a5ec4ad0246dce2ff695208d38ae44df29f8974cfb23755a7ba1153f3",
    "787b13ac4c88cae3e08579e99386a893f3bea9921a8d8bfbf6595e9a53c50a85",
    "45057a6d0d713add37cfc5e9423f645896509a879828e6541373e1f2e2fe988a",
    "6bd993ada1d674dc19904ea69d61ec696e0bf5c9ad919b6c2365d0f8c1030f85",
    "320fe9a7b86b6e543063328ed97c33b36100d30e8e3e65bbd177b8d2de1660e8",
    "320fe9a7b86b6e543063328ed97c33b36100d30e8e3e65bbd177b8d2de1660e8",
    "320fe9a7b86b6e543063328ed97c33b36100d30e8e3e65bbd177b8d2de1660e8",
];

pub fn r610dg_fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

#[inline]
pub fn r610dg_code_index(ea: u32) -> usize {
    R610DG_CODE_EA
        .iter()
        .position(|&candidate| candidate == ea)
        .expect("R610DG_CODE_EA contains the EA")
}

// ===========================================================================
// Seven constant-zero stubs (`31 C0 C3`)
// ===========================================================================

pub const R610DG_ZERO_EAS: [u32; 7] = [
    0x0055_3C30,
    0x0055_90E0,
    0x0056_11A0,
    0x0056_4700,
    0x0056_8570,
    0x0057_0780,
    0x0058_9904,
];

/// `xor eax,eax; ret`: eax = 0.
pub fn r610dg_ret_zero() -> i32 {
    0
}

// ===========================================================================
// 0x00581310: fnclex; ret
// ===========================================================================

/// `DB E2 C3` = `fnclex; ret`. FCLEX clears the x87 exception flags
/// (PE/UE/OE/ZE/DE/IE, bits 0..=5), SF (6), ES (7) and B (15); condition
/// codes and TOP (bits 8..=14) survive, i.e. `status_word & 0x7F00`.
pub fn r610dg_581310_fnclex(status_word: u16) -> u16 {
    status_word & 0x7F00
}

// ===========================================================================
// Field/global accessors: 0x0054C344, 0x0054CB20, 0x00552000, 0x00553A70,
// 0x00552980
// ===========================================================================

/// `8B 40 08 C3` = `mov eax,[eax+8]; ret`.
pub fn r610dg_54c344_field8(a1: &[u32]) -> u32 {
    a1[2]
}

/// `B8 A8 44 5C 00 C3` = `mov eax,0x005C44A8; ret`.
pub const R610DG_54CB20_PTR: u32 = 0x005C_44A8;

/// First 32 bytes at 0x005C44A8, identical in all seven dumps:
/// `0x57494E44, 0x280, 0x1E0, 0, 0, 0x280, 0x1E0, 0x17810`.
pub const R610DG_5C44A8_HEAD: [u32; 8] = [
    0x5749_4E44,
    0x0000_0280,
    0x0000_01E0,
    0,
    0,
    0x0000_0280,
    0x0000_01E0,
    0x0001_7810,
];

pub fn r610dg_54cb20_ptr() -> u32 {
    R610DG_54CB20_PTR
}

/// `A3 54 44 5C 00 C3` = `mov [0x005C4454],eax; ret`.
pub const R610DG_5C4454_INITIAL: [u32; 7] = [0x0055_1FF0; 7];

pub fn r610dg_552000_set_callback(slot: &mut u32, callback: u32) -> u32 {
    *slot = callback;
    callback
}

/// `A1 C4 70 5C 00 C3` = `mov eax,[0x005C70C4]; ret`.
pub const R610DG_5C70C4_INITIAL: [u32; 7] = [0; 7];

pub fn r610dg_553a70_get(slot: &u32) -> u32 {
    *slot
}

/// `89 58 50 89 50 4C C3` = `mov [eax+0x50],ebx; mov [eax+0x4C],edx; ret`.
pub fn r610dg_552980_store<'a>(object: &'a mut [u32; 21], edx: u32, ebx: u32) -> &'a mut [u32; 21] {
    object[0x4C / 4] = edx;
    object[0x50 / 4] = ebx;
    object
}

// ===========================================================================
// Indirect-call thunks: 0x00561904, 0x00589810
// ===========================================================================

/// 7/7 dumps: dword 0x005C7A84 = 0x00578D7C (`_EFG_Format_`).
pub const R610DG_5C7A84_TARGET: [u32; 7] = [0x0057_8D7C; 7];

/// 7/7 dumps: dword 0x005C61F3 = 0x00563790 (`nullsub_4`, an empty `ret`).
pub const R610DG_5C61F3_TARGET: [u32; 7] = [0x0056_3790; 7];

/// `FF 15 84 7A 5C 00 C3`: call the function pointer held in 0x005C7A84 and
/// return its eax. The callee is the eax/edx/ebx usercall `_EFG_Format_`.
pub fn r610dg_561904<F: FnOnce(u32) -> i32>(callee: F) -> i32 {
    callee(R610DG_5C7A84_TARGET[0])
}

/// `FF 15 F3 61 5C 00 C3`: call the function pointer held in 0x005C61F3 and
/// return its eax. The callee is `nullsub_4` (empty thiscall).
pub fn r610dg_589810<F: FnOnce(u32) -> i32>(callee: F) -> i32 {
    callee(R610DG_5C61F3_TARGET[0])
}

// ===========================================================================
// Global byte/word setters and !ZF: 0x005499B0, 0x005490E4, 0x005495FF
// ===========================================================================

/// Full dword 0x009EF372 in dump order; the low byte is 0x20 in all 7 dumps
/// (dialog carries 0x00010020, the other six 0x01000020).
pub const R610DG_9EF372_INITIAL: [u32; 7] = [
    0x0100_0020,
    0x0100_0020,
    0x0100_0020,
    0x0100_0020,
    0x0100_0020,
    0x0001_0020,
    0x0100_0020,
];
pub const R610DG_9EF372_LOW_BYTE: [u8; 7] = [0x20; 7];

/// `A2 72 F3 9E 00 31 C0 C3` = `mov [0x009EF372],al; xor eax,eax; ret`.
pub fn r610dg_5499b0_set_low_byte(slot: &mut u32, a1: u8) -> i32 {
    *slot = (*slot & 0xFFFF_FF00) | u32::from(a1);
    0
}

/// 7/7 dumps: dword 0x009E6D70 = 0x00005622 (low word 0x5622, high word 0).
pub const R610DG_9E6D70_INITIAL: [u32; 7] = [0x0000_5622; 7];

/// `66 A3 72 6D 9E 00 31 C0 C3` = `mov [0x009E6D72],ax; xor eax,eax; ret`.
pub fn r610dg_5490e4_set_high_word(slot: &mut u32, a1: u16) -> i32 {
    *slot = (*slot & 0x0000_FFFF) | (u32::from(a1) << 16);
    0
}

/// `B8 00 00 00 00 74 01 40 C3`: mov eax,0; je +1; inc eax; ret -> !ZF.
/// (ZF=1 returns 0, ZF=0 returns 1.)
pub fn r610dg_5495ff(zf: bool) -> u32 {
    u32::from(!zf)
}

// ===========================================================================
// Field-0x3C tail calls: 0x0055F2B0, 0x0055F520
// ===========================================================================

/// Both bodies are `8B 40 3C E9 <rel32>`: eax = [a1+0x3C], then jmp 0x576180.
pub const R610DG_55F2B0_CALLEE: u32 = 0x0057_6180;
pub const R610DG_55F520_CALLEE: u32 = 0x0057_6180;

/// Decompiled 0x00576180: with eax = index, enters critical section 0x5C79B0
/// (created on demand by 0x555490), and if sub_5759B0(index) != 0 returns
/// `*(dword_A11EB0[index] + 16)`, else 0.
pub fn r610dg_55f2b0_field3c(a1: &[u32]) -> u32 {
    a1[0x3C / 4]
}

pub fn r610dg_55f520_field3c(a1: &[u32]) -> u32 {
    a1[0x3C / 4]
}

// ===========================================================================
// Virtual-call wrappers: 0x00557160, 0x00557170, 0x00557190, 0x005571C0
// ===========================================================================

pub const R610DG_557160_SLOT: u32 = 0x10;
pub const R610DG_557170_SLOT: u32 = 0x14;
pub const R610DG_557190_SLOT: u32 = 0x1C;
pub const R610DG_5571C0_SLOT: u32 = 0x28;

/// Select the function pointer at `vtable + byte_offset` (the table pointer
/// is `[a1+8]`; `vtable` is the dword contents at that address).
pub fn r610dg_vtable_slot(vtable: &[u32], byte_offset: u32) -> u32 {
    vtable[(byte_offset / 4) as usize]
}

/// `push esi; mov esi,[eax+8]; call [esi+0x10]; pop esi; ret`
pub fn r610dg_557160(vtable: &[u32]) -> u32 {
    r610dg_vtable_slot(vtable, R610DG_557160_SLOT)
}

/// `push ecx; mov ecx,[eax+8]; call [ecx+0x14]; pop ecx; ret`
/// (stack argument a2 is forwarded unchanged by the real thunk).
pub fn r610dg_557170(vtable: &[u32]) -> u32 {
    r610dg_vtable_slot(vtable, R610DG_557170_SLOT)
}

/// `push esi; mov esi,[eax+8]; call [esi+0x1C]; pop esi; ret`
pub fn r610dg_557190(vtable: &[u32]) -> u32 {
    r610dg_vtable_slot(vtable, R610DG_557190_SLOT)
}

/// `push edx; mov edx,[eax+8]; call [edx+0x28]; pop edx; ret`
pub fn r610dg_5571c0(vtable: &[u32]) -> u32 {
    r610dg_vtable_slot(vtable, R610DG_5571C0_SLOT)
}

// ===========================================================================
// Shared 10-byte call wrappers: 0x0040A2C0, 0x0040CD10, 0x004168C0,
// 0x00438BC0
// ===========================================================================

/// `(wrapper EA, callee EA)` pairs; every body is `55 89 E5 E8 rel32 5D C3`.
pub const R610DG_CALL_WRAPPERS: [(u32, u32); 4] = [
    (0x0040_A2C0, 0x0040_A1A0),
    (0x0040_CD10, 0x0040_CD20),
    (0x0041_68C0, 0x0041_68D0),
    (0x0043_8BC0, 0x0043_8BD0),
];

/// Decode the shared wrapper body; the rel32 is relative to `ea + 8`.
pub fn r610dg_call_wrapper_target(ea: u32) -> Option<u32> {
    let code = R610DG_CODE[r610dg_code_index(ea)];
    if code.len() != 10
        || !code.starts_with(&[0x55, 0x89, 0xE5, 0xE8])
        || !code.ends_with(&[0x5D, 0xC3])
    {
        return None;
    }
    let rel = u32::from_le_bytes([code[4], code[5], code[6], code[7]]);
    Some(ea.wrapping_add(8).wrapping_add(rel))
}

/// Callee-side dump facts for the 0x0040A1A0 initialiser: both 32-entry list
/// heads (0x5CC70C, 0x5CC890) are zero; 0x5CC88C=0x5CC70C, 0x5CCA10=0x5CC890,
/// next links 0x5CC714=0x5CC718 and 0x5CC898=0x5CC89C. The dialog dump is the
/// all-zero outlier (index 5).
pub const R610DG_40A1A0_HEADS: [[u32; 2]; 7] = [[0, 0]; 7];
pub const R610DG_40A1A0_HEAD_PTRS: [[u32; 2]; 7] = [
    [0x005C_C70C, 0x005C_C890],
    [0x005C_C70C, 0x005C_C890],
    [0x005C_C70C, 0x005C_C890],
    [0x005C_C70C, 0x005C_C890],
    [0x005C_C70C, 0x005C_C890],
    [0, 0],
    [0x005C_C70C, 0x005C_C890],
];
pub const R610DG_40A1A0_NEXT: [[u32; 2]; 7] = [
    [0x005C_C718, 0x005C_C89C],
    [0x005C_C718, 0x005C_C89C],
    [0x005C_C718, 0x005C_C89C],
    [0x005C_C718, 0x005C_C89C],
    [0x005C_C718, 0x005C_C89C],
    [0, 0],
    [0x005C_C718, 0x005C_C89C],
];

/// Callee-side dump facts for 0x0040CD20: the float globals 0x5CCA48=3.0,
/// 0x5CCA4C=5.0 and 0x5CCA50=32.0 hold those exact decompiler constants in
/// six dumps (dialog is zero).
pub const R610DG_40CD20_5CCA48: [u32; 7] = [
    0x4040_0000,
    0x4040_0000,
    0x4040_0000,
    0x4040_0000,
    0x4040_0000,
    0,
    0x4040_0000,
];
pub const R610DG_40CD20_5CCA4C: [u32; 7] = [
    0x40A0_0000,
    0x40A0_0000,
    0x40A0_0000,
    0x40A0_0000,
    0x40A0_0000,
    0,
    0x40A0_0000,
];
pub const R610DG_40CD20_5CCA50: [u32; 7] = [
    0x4200_0000,
    0x4200_0000,
    0x4200_0000,
    0x4200_0000,
    0x4200_0000,
    0,
    0x4200_0000,
];

/// Callee-side dump fact for 0x00438BD0: 0x655A4C = 4660 (0x1234) in six
/// dumps (dialog zero), the exact constant the decompiled body writes.
pub const R610DG_438BD0_655A4C: [u32; 7] = [0x1234, 0x1234, 0x1234, 0x1234, 0x1234, 0, 0x1234];

// ===========================================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r610dg_code_pins_dump_bytes() {
        assert_eq!(R610DG_DUMPS.len(), 7);
        assert_eq!(R610DG_CODE_EA.len(), 28);
        assert_eq!(R610DG_CODE_LEN.len(), 28);
        assert_eq!(R610DG_CODE.len(), 28);
        assert_eq!(R610DG_CODE_FNV64.len(), 28);
        assert_eq!(R610DG_CODE_SHA256.len(), 28);
        let mut seen = std::collections::BTreeSet::new();
        for i in 0..R610DG_CODE_EA.len() {
            let code = R610DG_CODE[i];
            assert!(seen.insert(R610DG_CODE_EA[i]), "duplicate EA at {i}");
            assert_eq!(code.len(), R610DG_CODE_LEN[i] as usize, "length at {i}");
            assert_eq!(r610dg_fnv1a64(code), R610DG_CODE_FNV64[i], "fnv at {i}");
            assert_eq!(R610DG_CODE_SHA256[i].len(), 64, "sha at {i}");
            assert!(
                R610DG_CODE_SHA256[i]
                    .bytes()
                    .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()),
                "sha charset at {i}"
            );
        }
        assert_eq!(R610DG_CODE_EA[0], 0x0055_3C30);
        assert_eq!(R610DG_CODE_EA[27], 0x0043_8BC0);
    }

    #[test]
    fn r610dg_zero_stubs_and_fnclex_match_dump() {
        let zero = [0x31u8, 0xC0, 0xC3];
        for ea in R610DG_ZERO_EAS {
            let i = r610dg_code_index(ea);
            assert_eq!(R610DG_CODE[i], &zero[..], "{ea:#010x}");
            assert_eq!(R610DG_CODE_LEN[i], 3);
            assert_eq!(
                R610DG_CODE_SHA256[i],
                "251447ee91a9067dcd6ab96703133f617565974cd6c4819021760c4688c91abf"
            );
            assert_eq!(r610dg_ret_zero(), 0);
        }
        assert_eq!(R610DG_ZERO_EAS.len(), 7);
        let i = r610dg_code_index(0x0058_1310);
        assert_eq!(R610DG_CODE[i], &[0xDBu8, 0xE2, 0xC3][..]);
        assert_eq!(r610dg_581310_fnclex(0xFFFF), 0x7F00);
        assert_eq!(r610dg_581310_fnclex(0x3800), 0x3800);
        assert_eq!(r610dg_581310_fnclex(0x00C1), 0);
    }

    #[test]
    fn r610dg_accessors_match_dump_globals() {
        let object = [0x1111_1111u32, 0x2222_2222, 0xDEAD_BEEF, 0x3333_3333];
        assert_eq!(r610dg_54c344_field8(&object), 0xDEAD_BEEF);
        assert_eq!(
            R610DG_CODE[r610dg_code_index(0x0054_C344)],
            &[0x8B, 0x40, 0x08, 0xC3][..]
        );

        assert_eq!(r610dg_54cb20_ptr(), 0x005C_44A8);
        assert_eq!(
            R610DG_5C44A8_HEAD,
            [0x5749_4E44, 0x280, 0x1E0, 0, 0, 0x280, 0x1E0, 0x17810]
        );

        assert_eq!(R610DG_5C4454_INITIAL, [0x0055_1FF0; 7]);
        let mut slot = R610DG_5C4454_INITIAL[0];
        assert_eq!(
            r610dg_552000_set_callback(&mut slot, 0x1234_5678),
            0x1234_5678
        );
        assert_eq!(slot, 0x1234_5678);

        assert_eq!(R610DG_5C70C4_INITIAL, [0; 7]);
        assert_eq!(r610dg_553a70_get(&R610DG_5C70C4_INITIAL[0]), 0);
        assert_eq!(r610dg_553a70_get(&0xCAFE_F00D), 0xCAFE_F00D);

        let mut obj = [0xAAAA_AAAAu32; 21];
        {
            let returned = r610dg_552980_store(&mut obj, 0x1111_2222, 0x3333_4444);
            assert_eq!(returned[0x4C / 4], 0x1111_2222);
            assert_eq!(returned[0x50 / 4], 0x3333_4444);
        }
        assert_eq!(obj[0x4C / 4], 0x1111_2222);
        assert_eq!(obj[0x50 / 4], 0x3333_4444);
        for (i, value) in obj.iter().enumerate() {
            if i != 0x4C / 4 && i != 0x50 / 4 {
                assert_eq!(*value, 0xAAAA_AAAA, "slot {i}");
            }
        }
    }

    #[test]
    fn r610dg_setters_match_dump_initial_values() {
        assert_eq!(
            R610DG_9EF372_INITIAL,
            [
                0x0100_0020,
                0x0100_0020,
                0x0100_0020,
                0x0100_0020,
                0x0100_0020,
                0x0001_0020,
                0x0100_0020
            ]
        );
        for i in 0..7 {
            assert_eq!(
                (R610DG_9EF372_INITIAL[i] & 0xFF) as u8,
                R610DG_9EF372_LOW_BYTE[i]
            );
            assert_eq!(R610DG_9EF372_LOW_BYTE[i], 0x20);
        }
        let mut slot = R610DG_9EF372_INITIAL[0];
        assert_eq!(r610dg_5499b0_set_low_byte(&mut slot, 0x5A), 0);
        assert_eq!(slot, 0x0100_005A);
        let mut slot = R610DG_9EF372_INITIAL[5];
        assert_eq!(r610dg_5499b0_set_low_byte(&mut slot, 0x00), 0);
        assert_eq!(slot, 0x0001_0000);

        assert_eq!(R610DG_9E6D70_INITIAL, [0x0000_5622; 7]);
        let mut slot = R610DG_9E6D70_INITIAL[0];
        assert_eq!(r610dg_5490e4_set_high_word(&mut slot, 0xBEEF), 0);
        assert_eq!(slot, 0xBEEF_5622);
        assert_eq!(r610dg_5490e4_set_high_word(&mut slot, 0), 0);
        assert_eq!(slot, 0x0000_5622);

        assert_eq!(r610dg_5495ff(true), 0);
        assert_eq!(r610dg_5495ff(false), 1);
        assert_eq!(
            R610DG_CODE[r610dg_code_index(0x0054_95FF)],
            &[0xB8, 0, 0, 0, 0, 0x74, 0x01, 0x40, 0xC3][..]
        );
    }

    #[test]
    fn r610dg_indirect_thunks_match_dump_slots() {
        assert_eq!(R610DG_5C7A84_TARGET, [0x0057_8D7C; 7]);
        assert_eq!(R610DG_5C61F3_TARGET, [0x0056_3790; 7]);
        assert_eq!(
            R610DG_CODE[r610dg_code_index(0x0056_1904)],
            &[0xFF, 0x15, 0x84, 0x7A, 0x5C, 0x00, 0xC3][..]
        );
        assert_eq!(
            R610DG_CODE[r610dg_code_index(0x0058_9810)],
            &[0xFF, 0x15, 0xF3, 0x61, 0x5C, 0x00, 0xC3][..]
        );
        let mut seen = 0u32;
        let ret = r610dg_561904(|target| {
            seen = target;
            0x1234
        });
        assert_eq!(seen, 0x0057_8D7C);
        assert_eq!(ret, 0x1234);
        let mut seen = 0u32;
        let ret = r610dg_589810(|target| {
            seen = target;
            0x5678
        });
        assert_eq!(seen, 0x0056_3790);
        assert_eq!(ret, 0x5678);
    }

    #[test]
    fn r610dg_field3c_tailcalls_match_dump() {
        let mut object = [0u32; 16];
        object[0x3C / 4] = 0xABCD_0123;
        assert_eq!(r610dg_55f2b0_field3c(&object), 0xABCD_0123);
        assert_eq!(r610dg_55f520_field3c(&object), 0xABCD_0123);
        assert_eq!(R610DG_55F2B0_CALLEE, 0x0057_6180);
        assert_eq!(R610DG_55F520_CALLEE, 0x0057_6180);
        for ea in [0x0055_F2B0u32, 0x0055_F520] {
            let code = R610DG_CODE[r610dg_code_index(ea)];
            assert_eq!(&code[..3], &[0x8B, 0x40, 0x3C]);
            assert_eq!(code[3], 0xE9);
            let rel = u32::from_le_bytes([code[4], code[5], code[6], code[7]]);
            assert_eq!(
                ea.wrapping_add(8).wrapping_add(rel),
                0x0057_6180,
                "{ea:#010x}"
            );
        }
    }

    #[test]
    fn r610dg_vtable_wrappers_select_slots() {
        let mut vtable = [0u32; 11];
        vtable[0x10 / 4] = 0xAAAA_0010;
        vtable[0x14 / 4] = 0xAAAA_0014;
        vtable[0x1C / 4] = 0xAAAA_001C;
        vtable[0x28 / 4] = 0xAAAA_0028;
        assert_eq!(r610dg_557160(&vtable), 0xAAAA_0010);
        assert_eq!(r610dg_557170(&vtable), 0xAAAA_0014);
        assert_eq!(r610dg_557190(&vtable), 0xAAAA_001C);
        assert_eq!(r610dg_5571c0(&vtable), 0xAAAA_0028);
        assert_eq!(
            [
                R610DG_557160_SLOT,
                R610DG_557170_SLOT,
                R610DG_557190_SLOT,
                R610DG_5571C0_SLOT
            ],
            [0x10, 0x14, 0x1C, 0x28]
        );
    }

    #[test]
    fn r610dg_call_wrappers_decode_callees() {
        for (ea, callee) in R610DG_CALL_WRAPPERS {
            assert_eq!(r610dg_call_wrapper_target(ea), Some(callee), "{ea:#010x}");
            let code = R610DG_CODE[r610dg_code_index(ea)];
            assert_eq!(code.len(), 10);
            assert!(code.starts_with(&[0x55, 0x89, 0xE5, 0xE8]));
            assert!(code.ends_with(&[0x5D, 0xC3]));
        }
        assert_eq!(r610dg_call_wrapper_target(0x0055_3C30), None);
        assert_eq!(r610dg_call_wrapper_target(0x0040_A2C0), Some(0x0040_A1A0));
        assert_eq!(r610dg_call_wrapper_target(0x0040_CD10), Some(0x0040_CD20));
        assert_eq!(r610dg_call_wrapper_target(0x0041_68C0), Some(0x0041_68D0));
        assert_eq!(r610dg_call_wrapper_target(0x0043_8BC0), Some(0x0043_8BD0));
    }

    #[test]
    fn r610dg_callee_init_dump_facts() {
        assert_eq!(R610DG_40A1A0_HEADS, [[0, 0]; 7]);
        for i in [0usize, 1, 2, 3, 4, 6] {
            assert_eq!(R610DG_40A1A0_HEAD_PTRS[i], [0x005C_C70C, 0x005C_C890]);
            assert_eq!(R610DG_40A1A0_NEXT[i], [0x005C_C718, 0x005C_C89C]);
        }
        assert_eq!(R610DG_40A1A0_HEAD_PTRS[5], [0, 0]);
        assert_eq!(R610DG_40A1A0_NEXT[5], [0, 0]);

        for i in [0usize, 1, 2, 3, 4, 6] {
            assert_eq!(f32::from_bits(R610DG_40CD20_5CCA48[i]), 3.0);
            assert_eq!(f32::from_bits(R610DG_40CD20_5CCA4C[i]), 5.0);
            assert_eq!(f32::from_bits(R610DG_40CD20_5CCA50[i]), 32.0);
            assert_eq!(R610DG_438BD0_655A4C[i], 4660);
        }
        for i in [5usize] {
            assert_eq!(R610DG_40CD20_5CCA48[i], 0);
            assert_eq!(R610DG_40CD20_5CCA4C[i], 0);
            assert_eq!(R610DG_40CD20_5CCA50[i], 0);
            assert_eq!(R610DG_438BD0_655A4C[i], 0);
        }
    }
}
