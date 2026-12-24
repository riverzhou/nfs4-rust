//! Round 617 Batch FF -- dump-numeric alignment of 14 functions (151-157 B).
//!
//! Evidence: every code byte, direct `call rel32` target and immediate below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! The dump globals/tables quoted in the tests were read through the same kit.
//! No image or perceptual metric is used.

#![allow(dead_code)]

// ===========================================================================
// Dump-pinned numeric data (all seven dumps agree unless a 7-element array).
// ===========================================================================

/// `sub_582B10`: the `mov ebx, 0xffff` mask at +5 and the 0x7fff lane complement.
pub const R617FF_582B10_MASK: u32 = 0xffff;
/// Eight 16-bit words of the static float table at 0x005BA268 in `pairfinal`:
/// f32 bits 0x3F800000, 0x00000000, 0x3F800000 x5 -> words 0, 0x3F80, 0, ...
pub const R617FF_582B10_DUMP_WORDS: [i16; 16] = [
    0, 0x3f80, 0, 0, 0, 0x3f80, 0, 0, 0, 0x3f80, 0, 0, 0, 0x3f80, 0, 0,
];

/// 0x005C6C88 `_nfile` = 20 in 7/7 dumps.
pub const R617FF_563830_MAX_FD: [u32; 7] = [20; 7];
/// 0x005C6CE0 `_osfile` pointer (per-dump heap address).
pub const R617FF_563830_HANDLE_TABLE: [u32; 7] = [
    1866400, 1996872, 1996872, 2062384, 1996848, 2062176, 1996656,
];
/// Hook pointer `dword_5C5FC4` = 0 and hook probe `dword_5C5F9C` = 0 in 7/7 dumps.
pub const R617FF_563830_HOOK_FLUSH: [u32; 7] = [0; 7];
pub const R617FF_563830_HOOK_CHECK: [u32; 7] = [0; 7];
/// Lock/unlock function addresses stored at 0x005C5F50 and 0x005C5F54 (same value).
pub const R617FF_563830_LOCK_FN: [u32; 7] = [5638916; 7];
/// `cs:[0x58F5FC]` ReadFile IAT pointer (two module bases in these captures).
pub const R617FF_563830_READFILE_IAT: [u32; 7] = [
    1981429552, 1981429552, 1981429552, 1981429552, 1981429552, 1987262256, 1987262256,
];
/// `dword_5C3930` = 16 in 7/7 dumps (default window width when a5 == 0).
pub const R617FF_56A940_DEFAULT_WIDTH: [u32; 7] = [16; 7];
pub const R617FF_56A940_TAG: u32 = 0x5749_4E44; // bytes 44 4E 49 57 "DNIW"
pub const R617FF_56A940_ZERO_LEN: u32 = 0x38;
/// `dword_68210C[3*i]` status table: all 30 dwords are 0 in 7/7 dumps.
pub const R617FF_463DB0_INIT_TABLE: [[u32; 3]; 10] = [[0; 3]; 10];
pub const R617FF_463DB0_SLOTS: usize = 10;
/// `pairfinal` player object at 0x5CCE30 (`0x666964`): word [a1+0x60] = 30047.
pub const R617FF_48AB00_W60: [u16; 4] = [30047, 0, 42291, 61024];
/// Record 0 of the 48-byte table at 0x0068C870 (pairfinal, 12 dwords).
pub const R617FF_48AB00_REC0: [u32; 12] = [
    0x0, 0x0, 0x4959e0, 0x496060, 0x495ff0, 0x5973c8, 0x640000, 0x20064, 0, 0, 0, 0,
];

// ===========================================================================
// Shared helpers
// ===========================================================================

/// Decode the `call rel32` target at `off` in a dumped body.
pub fn r617ff_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let end = off.checked_add(5)?;
    if code.get(off..end)?.first() != Some(&0xE8) {
        return None;
    }
    let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
    Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
}

/// Wrapping 16-bit-lane add (MMX `paddw`), four lanes in a u64.
fn r617ff_paddw(a: u64, b: u64) -> u64 {
    let mut out = 0u64;
    for lane in 0..4u32 {
        let x = ((a >> (16 * lane)) & 0xFFFF) as u16;
        let y = ((b >> (16 * lane)) & 0xFFFF) as u16;
        out |= (x.wrapping_add(y) as u64) << (16 * lane);
    }
    out
}

// ===========================================================================
// 0x00582B10 -- 151 B: MMX 16-bit-lane fixed-point blend over a dumped table.
// ===========================================================================

/// `sub_582B10` @ 0x00582B10 (stack args a2..a8, 8 bytes of table per index).
///
/// `phase = (high:low)` is a 64-bit accumulator whose high dword indexes the
/// table (every index consumes four i16 words = 8 bytes).  Weights live in a
/// packed 64-bit accumulator seeded from `low`:
///   `v = ((low >> 16) | low) ^ 0xffff; acc = v | v<<32;`
/// and stepped each iteration by `inc` built the same way from
/// `step_low - 1` / `step_low`.  Per iteration the PMADDWD weight lanes are
/// `acc_word >> 1` (logical), the two products are summed with wrapping i32
/// arithmetic, `psrad 15`, then `packssdw` saturates each to i16; the low
/// (and written) dword packs saturated(lo) as word 0 and saturated(hi) as
/// word 1.  `paddw acc, inc` and `phase += (step_high:step_low)` (64-bit add,
/// carry included) advance to the next output.  The loop runs `max(count, 1)`
/// times (`dec ecx; jg` at the bottom).  At the end `*low = phase.lo`,
/// `*high = phase.hi` (the pointer arguments, low at +0x14 / high at +0x18).
pub fn r617ff_582b10(
    count: i32,
    table: &[i16],
    out: &mut [u32],
    phase_low: &mut u32,
    phase_high: &mut u32,
    step_low: u32,
    step_high: u32,
) {
    let seed_v = (((*phase_low >> 16) | *phase_low) ^ 0xFFFF) as u64;
    let mut acc = seed_v | (seed_v << 32);
    let inc_v = (((step_low.wrapping_sub(1) >> 16) | step_low) ^ 0xFFFF) as u64;
    let inc = inc_v | (inc_v << 32);
    let mut phase = ((*phase_high as u64) << 32) | (*phase_low as u64);
    let step = ((step_high as u64) << 32) | (step_low as u64);
    let iters = if count >= 1 { count as usize } else { 1 };
    for o in out.iter_mut().take(iters) {
        let idx = (phase >> 32) as usize;
        let base = idx * 2;
        let t0 = table[base] as i32;
        let t1 = table[base + 1] as i32;
        let t2 = table[base + 2] as i32;
        let t3 = table[base + 3] as i32;
        let w0 = (((acc >> 0) & 0xFFFF) >> 1) as i32;
        let w1 = (((acc >> 16) & 0xFFFF) >> 1) as i32;
        let w2 = (((acc >> 32) & 0xFFFF) >> 1) as i32;
        let w3 = (((acc >> 48) & 0xFFFF) >> 1) as i32;
        let lo = t0.wrapping_mul(w0).wrapping_add(t1.wrapping_mul(w1));
        let hi = t2.wrapping_mul(w2).wrapping_add(t3.wrapping_mul(w3));
        let slo = (lo >> 15).clamp(i16::MIN as i32, i16::MAX as i32) as i16;
        let shi = (hi >> 15).clamp(i16::MIN as i32, i16::MAX as i32) as i16;
        *o = ((shi as u16 as u32) << 16) | (slo as u16 as u32);
        acc = r617ff_paddw(acc, inc);
        phase = phase.wrapping_add(step);
    }
    *phase_low = phase as u32;
    *phase_high = (phase >> 32) as u32;
}

// ===========================================================================
// 0x00563830 -- 152 B: CRT `_read`-style fill with hooks + ReadFile.
// ===========================================================================

/// `sub_563830` @ 0x00563830 (fd in eax, buffer in edx, count in ebx).
///
/// `if (fd < 0 || (u32)fd > dword_5C6C88) { _set_errno(4); return -1; }`
/// (signed `jl` for fd < 0, unsigned `jbe` against the _nfile limit at
/// 0x5C6C88 = 20 in 7/7 dumps, inclusive boundary).  Then lock via
/// `dword_5C5F50`; if the flush hook `dword_5C5FC4` is non-null and
/// `dword_5C5F9C(fd)` returns non-zero, call the hook (its eax is the return
/// value), unlock and return it.  Otherwise the ReadFile path reads
/// `dword_5C6CE0[fd]` (HANDLE table at 0x5C6CE0) with the supplied buffer and
/// count; on success unlock and return `NumberOfBytesRead`; on failure unlock
/// and return `errno_nt()`.  The hook pointers are 0 in 7/7 dumps, so the
/// observed path is lock -> ReadFile -> unlock.
pub fn r617ff_563830(
    fd: i32,
    size: u32,
    buf: &mut [u8],
    max_fd: u32,
    g_5c5fc4: u32,
    mut lock: impl FnMut(),
    mut unlock: impl FnMut(),
    mut hook_check: impl FnMut(i32) -> u32,
    mut hook_read: impl FnMut() -> i32,
    mut read_file: impl FnMut(i32, &mut [u8], u32) -> Option<u32>,
    mut set_errno: impl FnMut(i32),
    mut errno_nt: impl FnMut() -> i32,
) -> i32 {
    if fd < 0 || (fd as u32) > max_fd {
        set_errno(4);
        return -1;
    }
    lock();
    if g_5c5fc4 != 0 && hook_check(fd) != 0 {
        let r = hook_read();
        unlock();
        return r;
    }
    match read_file(fd, buf, size) {
        Some(n) => {
            unlock();
            n as i32
        }
        None => {
            unlock();
            errno_nt()
        }
    }
}

// ---- dumped body tables (kit.code_pin, 7/7 identical) ----
pub const R617FF_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];
pub const R617FF_NAMES: [&str; 14] = [
    "sub_582B10",
    "sub_563830",
    "sub_56A940",
    "sub_463DB0",
    "sub_48AB00",
    "sub_401BF0",
    "sub_4A6B20",
    "sub_4CE480",
    "sub_52A120",
    "sub_41AC70",
    "sub_442E50",
    "sub_465F20",
    "sub_469940",
    "sub_4979C0",
];
pub const R617FF_EAS: [u32; 14] = [
    0x00582B10, 0x00563830, 0x0056A940, 0x00463DB0, 0x0048AB00, 0x00401BF0, 0x004A6B20, 0x004CE480,
    0x0052A120, 0x0041AC70, 0x00442E50, 0x00465F20, 0x00469940, 0x004979C0,
];
pub const R617FF_SIZES: [u16; 14] = [
    151, 152, 152, 153, 153, 154, 154, 154, 154, 155, 155, 155, 157, 157,
];
pub const R617FF_CODE_SHA256: [&str; 14] = [
    "7c32c717e6506eecace886e593f3378faec2eef1766417279b64a7ba8d0cdc1a",
    "53b11b26582b08297a8e88f46950e7ae4f2ae2bce4887aa0cdb43eb355ed9cc3",
    "5241eaba0d58cfb2caba3f62e08a97b24c09f6e557b4cdbf00799745bdeb23d2",
    "49055b7748fe0cc8d488e0956ab7b0ba7833d0b789bcfd94975f01a4cdbb7fa2",
    "e6c2e53208523daddd72fa8e3a12f4f499d1ec53abdd2c1759354103b52ea4ad",
    "3ed2df4caef3fde979a8a7b4fd45fb807e574382288a29852629b6a761a2e4e1",
    "9a7a74bd8ef6b7ca3a4a379f37c7c32f399249af1a65e5b45182e199c28e00ed",
    "f0cb2713be441d668193474cbd11b83e83c22b54c48de8f9c0e01529663b301d",
    "157c442bb52c5e491c0d33f4a5f1dc99346f9c61fda168960a11db5990432cb4",
    "cb1d0281ae7102fc1f3d22ddf29240b58ed537b00dfe81034327abf2ebad8c58",
    "10f7ae98581c08714775b33a7ffc2678ba4e426f70b18efed39c079ea40b26e2",
    "33c5076c29d2f8333836cce1d7350ec19795384b3768e457975a7f27da3abd62",
    "83657309cd9d3b94d6e5409fbc93583ba9a93193350738e7337bf802e878f84c",
    "7c6a8ad0d202fae52d6858f2ba18bab6bcfcad32144398e49d2bc7a1ae2b2e4f",
];
pub const R617FF_CODE_FNV64: [u64; 14] = [
    0xACD7041CB56FEA03,
    0xAC08E96E719D6BCF,
    0xA5D7906B5908DF7B,
    0x1E20F64F6ED612EF,
    0x00A673E4930ECE5A,
    0xAFAFEDB682932FB1,
    0xC3E16D319D201FB2,
    0x5B1E6842108855D6,
    0x52025E5FA402CD00,
    0x9A175617D6680162,
    0x9C0393042E68ED38,
    0x64100D2EE74770F3,
    0xDF2FDC7498925F38,
    0xE6197449F9ED1FE2,
];

pub const R617FF_CODE: [&[u8]; 14] = [
    &[
        0x55, 0x8B, 0xEC, 0x60, 0x55, 0xBB, 0xFF, 0xFF, 0x00, 0x00, 0x0F, 0x6E, 0xE3, 0x8B, 0x4D,
        0x08, 0x8B, 0x75, 0x0C, 0x8B, 0x7D, 0x10, 0x8B, 0x45, 0x1C, 0x8B, 0x55, 0x20, 0x8B, 0x5D,
        0x18, 0x8B, 0x1B, 0x8B, 0x6D, 0x14, 0x8B, 0x6D, 0x00, 0x0F, 0x6E, 0xD3, 0x0F, 0x6E, 0xDB,
        0x0F, 0x72, 0xD2, 0x10, 0x0F, 0xEB, 0xD3, 0x0F, 0xEF, 0xD4, 0x0F, 0x7F, 0xD5, 0x0F, 0x73,
        0xF2, 0x20, 0x0F, 0xEB, 0xD5, 0x4A, 0x0F, 0x6E, 0xEA, 0x42, 0x0F, 0x6E, 0xF2, 0x0F, 0x72,
        0xD5, 0x10, 0x0F, 0xEB, 0xEE, 0x0F, 0xEF, 0xEC, 0x0F, 0x7F, 0xEC, 0x0F, 0x73, 0xF5, 0x20,
        0x0F, 0xEB, 0xEC, 0x0F, 0x6E, 0x04, 0xAE, 0x0F, 0x61, 0x44, 0xAE, 0x04, 0x0F, 0x7F, 0xD3,
        0x0F, 0x71, 0xD3, 0x01, 0x0F, 0xF5, 0xC3, 0x0F, 0x72, 0xE0, 0x0F, 0x0F, 0xFD, 0xD5, 0x0F,
        0x6B, 0xC1, 0x03, 0xDA, 0x0F, 0x7E, 0x07, 0x13, 0xE8, 0x83, 0xC7, 0x04, 0x49, 0x7F, 0xD6,
        0x8B, 0xCD, 0x5D, 0x8B, 0x55, 0x18, 0x89, 0x1A, 0x8B, 0x55, 0x14, 0x89, 0x0A, 0x61, 0xC9,
        0xC3,
    ],
    &[
        0x51, 0x56, 0x83, 0xEC, 0x04, 0x89, 0xC6, 0x85, 0xC0, 0x7C, 0x08, 0x3B, 0x05, 0x88, 0x6C,
        0x5C, 0x00, 0x76, 0x11, 0xB8, 0x04, 0x00, 0x00, 0x00, 0xE8, 0x93, 0xE7, 0xFF, 0xFF, 0xB8,
        0xFF, 0xFF, 0xFF, 0xFF, 0xEB, 0x6E, 0xFF, 0x15, 0x50, 0x5F, 0x5C, 0x00, 0x83, 0x3D, 0xC4,
        0x5F, 0x5C, 0x00, 0x00, 0x74, 0x24, 0x89, 0xF0, 0xFF, 0x15, 0x9C, 0x5F, 0x5C, 0x00, 0x85,
        0xC0, 0x74, 0x18, 0xFF, 0x15, 0xC4, 0x5F, 0x5C, 0x00, 0x89, 0xC2, 0x89, 0xF0, 0xFF, 0x15,
        0x54, 0x5F, 0x5C, 0x00, 0x89, 0xD0, 0x83, 0xC4, 0x04, 0x5E, 0x59, 0xC3, 0x6A, 0x00, 0x8D,
        0x4C, 0x24, 0x04, 0x51, 0x53, 0xA1, 0xE0, 0x6C, 0x5C, 0x00, 0x52, 0x8B, 0x04, 0xB0, 0x50,
        0x2E, 0xFF, 0x15, 0xFC, 0xF5, 0x58, 0x00, 0x85, 0xC0, 0x75, 0x13, 0x89, 0xF0, 0xFF, 0x15,
        0x54, 0x5F, 0x5C, 0x00, 0xE8, 0x23, 0x58, 0x00, 0x00, 0x83, 0xC4, 0x04, 0x5E, 0x59, 0xC3,
        0x89, 0xF0, 0xFF, 0x15, 0x54, 0x5F, 0x5C, 0x00, 0x8B, 0x04, 0x24, 0x83, 0xC4, 0x04, 0x5E,
        0x59, 0xC3,
    ],
    &[
        0x56, 0x57, 0x55, 0x83, 0xEC, 0x04, 0x89, 0xC6, 0x89, 0xD7, 0x89, 0xCD, 0x8B, 0x4C, 0x24,
        0x14, 0x85, 0xC9, 0x75, 0x06, 0x8B, 0x0D, 0x30, 0x39, 0x5C, 0x00, 0x85, 0xC9, 0x75, 0x05,
        0xB9, 0x08, 0x00, 0x00, 0x00, 0x8D, 0x41, 0x01, 0x24, 0xFE, 0xBA, 0x38, 0x00, 0x00, 0x00,
        0x89, 0x04, 0x24, 0x89, 0xF0, 0xE8, 0x15, 0xD3, 0xFD, 0xFF, 0xC7, 0x06, 0x44, 0x4E, 0x49,
        0x57, 0xC6, 0x46, 0x1E, 0xFF, 0x89, 0x6E, 0x28, 0x89, 0x7E, 0x04, 0x89, 0x5E, 0x08, 0x89,
        0x7E, 0x14, 0x89, 0x5E, 0x18, 0x89, 0xC8, 0x88, 0x4E, 0x1C, 0xE8, 0x76, 0x03, 0x00, 0x00,
        0x89, 0xEA, 0x88, 0x46, 0x1D, 0x8B, 0x44, 0x24, 0x18, 0x89, 0xD9, 0x89, 0x46, 0x20, 0x8B,
        0x44, 0x24, 0x1C, 0x31, 0xDB, 0x89, 0x46, 0x34, 0x31, 0xC0, 0xE8, 0x58, 0x04, 0x00, 0x00,
        0xBB, 0x03, 0x00, 0x00, 0x00, 0x8B, 0x14, 0x24, 0x89, 0xF9, 0x89, 0x46, 0x2C, 0x31, 0xC0,
        0xE8, 0x44, 0x04, 0x00, 0x00, 0x89, 0x46, 0x30, 0x83, 0xC4, 0x04, 0x5D, 0x5F, 0x5E, 0xC2,
        0x0C, 0x00,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x31, 0xD2, 0x89,
        0x55, 0xFC, 0xEB, 0x06, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x0A, 0x73,
        0x16, 0x8B, 0x55, 0xFC, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0x83, 0x3C,
        0x85, 0x0C, 0x21, 0x68, 0x00, 0x00, 0x75, 0xDE, 0x83, 0x7D, 0xFC, 0x0A, 0x73, 0x55, 0x8B,
        0x55, 0xFC, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0xC7, 0x04, 0x85, 0x0C,
        0x21, 0x68, 0x00, 0x01, 0x00, 0x00, 0x00, 0x8B, 0x55, 0xFC, 0x8D, 0x04, 0x95, 0x00, 0x00,
        0x00, 0x00, 0x29, 0xD0, 0x8D, 0x14, 0x85, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF4, 0x89,
        0x82, 0x10, 0x21, 0x68, 0x00, 0x8B, 0x55, 0xFC, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00,
        0x29, 0xD0, 0x8D, 0x14, 0x85, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0x89, 0x82, 0x14,
        0x21, 0x68, 0x00, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3, 0xB8, 0xFF, 0xFF, 0xFF, 0xFF, 0x89,
        0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x89, 0x5D, 0xF8,
        0x8B, 0x45, 0xF0, 0xE8, 0xA9, 0x6C, 0x00, 0x00, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xF0, 0x66,
        0x83, 0x78, 0x60, 0x01, 0x75, 0x06, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3, 0x8B, 0x45, 0xFC,
        0x8B, 0x50, 0x20, 0xC1, 0xFA, 0x10, 0x8B, 0x45, 0xF0, 0xE8, 0x75, 0xE0, 0xFF, 0xFF, 0x01,
        0xD0, 0x3B, 0x45, 0xF4, 0x7E, 0x06, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3, 0x8B, 0x45, 0xFC,
        0x8B, 0x50, 0x22, 0xC1, 0xFA, 0x10, 0x8B, 0x45, 0xF0, 0xE8, 0xA7, 0xE0, 0xFF, 0xFF, 0x01,
        0xD0, 0x83, 0xC0, 0x0F, 0x3B, 0x45, 0xF8, 0x7E, 0x09, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89,
        0xEC, 0x5D, 0xC3, 0x8B, 0x55, 0xFC, 0x8B, 0x52, 0x22, 0xC1, 0xFA, 0x10, 0x8B, 0x45, 0xF0,
        0xE8, 0xC3, 0xE0, 0xFF, 0xFF, 0x01, 0xD0, 0x83, 0xE8, 0x0F, 0x3B, 0x45, 0xF8, 0x7E, 0x09,
        0xB8, 0x02, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3, 0xB8, 0x03, 0x00, 0x00, 0x00, 0x89,
        0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xF4, 0x8B,
        0x80, 0xB4, 0x05, 0x00, 0x00, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF4, 0x83, 0xB8, 0xB0, 0x05,
        0x00, 0x00, 0x00, 0x0F, 0x84, 0x6D, 0x00, 0x00, 0x00, 0x83, 0x7D, 0xF8, 0x00, 0x74, 0x67,
        0x8B, 0x45, 0xF4, 0xE8, 0x7B, 0xFE, 0xFF, 0xFF, 0x8B, 0x45, 0xF8, 0x83, 0x78, 0x3C, 0x00,
        0x75, 0x4E, 0x8B, 0x45, 0xF8, 0xFF, 0x40, 0x28, 0x8B, 0x45, 0xF4, 0x8B, 0x80, 0xB0, 0x05,
        0x00, 0x00, 0x8B, 0x80, 0xB4, 0x05, 0x00, 0x00, 0xD9, 0x40, 0x2C, 0xE8, 0xDD, 0x4F, 0x14,
        0x00, 0xDB, 0x5D, 0xFC, 0x8B, 0x45, 0xF8, 0x8B, 0x7D, 0xFC, 0x3B, 0x78, 0x18, 0x7D, 0x08,
        0x8B, 0x45, 0xF8, 0x8B, 0x40, 0x18, 0xEB, 0x02, 0x89, 0xF8, 0x8B, 0x55, 0xF8, 0x89, 0x42,
        0x18, 0x8B, 0x45, 0xF8, 0xC7, 0x00, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0xC7, 0x40,
        0x64, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF4, 0xE8, 0x0C, 0xFF, 0xFF, 0xFF, 0x89, 0xEC,
        0x5D, 0x5F, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x0C, 0x01, 0x00, 0x00, 0x89, 0x45, 0xF4, 0xB8, 0x35,
        0x02, 0x00, 0x00, 0xE8, 0x49, 0x95, 0x08, 0x00, 0x50, 0x68, 0xEC, 0x7F, 0x59, 0x00, 0x8D,
        0x85, 0xF4, 0xFE, 0xFF, 0xFF, 0x50, 0xE8, 0x37, 0xF3, 0x09, 0x00, 0x83, 0xC4, 0x0C, 0x31,
        0xD2, 0x8D, 0x85, 0xF4, 0xFE, 0xFF, 0xFF, 0xE8, 0xE7, 0x86, 0xFF, 0xFF, 0x8B, 0x55, 0xF4,
        0x66, 0x89, 0x42, 0x2A, 0x31, 0xD2, 0x89, 0x55, 0xFC, 0xEB, 0x06, 0x8B, 0x45, 0xFC, 0xFF,
        0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x55, 0xF4, 0x3B, 0x42, 0x6C, 0x7D, 0x35, 0x8B, 0x55,
        0xFC, 0x8B, 0x45, 0xF4, 0x8B, 0x40, 0x74, 0x8B, 0x00, 0xE8, 0x48, 0xC6, 0xFC, 0xFF, 0x31,
        0xD2, 0xE8, 0xB1, 0x86, 0xFF, 0xFF, 0x98, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF4, 0x8B, 0x40,
        0x28, 0xC1, 0xF8, 0x10, 0x3B, 0x45, 0xF8, 0x7D, 0xC6, 0x8B, 0x45, 0xF8, 0x8B, 0x55, 0xF4,
        0x66, 0x89, 0x42, 0x2A, 0xEB, 0xBA, 0x8B, 0x45, 0xF4, 0x66, 0x83, 0x40, 0x2A, 0x2D, 0x89,
        0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0xBA, 0x01, 0x00, 0x00, 0x00, 0xBE, 0x04,
        0x00, 0x00, 0x00, 0xBF, 0x02, 0x00, 0x00, 0x00, 0x31, 0xC0, 0x89, 0x15, 0xA8, 0x3C, 0x7C,
        0x00, 0x89, 0xD1, 0x89, 0x15, 0xAC, 0x3C, 0x7C, 0x00, 0xE8, 0x74, 0x00, 0x00, 0x00, 0x89,
        0xD0, 0x89, 0xD3, 0xE8, 0x6B, 0x00, 0x00, 0x00, 0x31, 0xD1, 0xB8, 0x02, 0x00, 0x00, 0x00,
        0x31, 0xD3, 0xE8, 0x5D, 0x00, 0x00, 0x00, 0x89, 0x15, 0x6C, 0x3D, 0x7C, 0x00, 0x89, 0x35,
        0xC0, 0x3D, 0x7C, 0x00, 0x89, 0x3D, 0xB8, 0x3D, 0x7C, 0x00, 0x89, 0x15, 0x78, 0x3D, 0x7C,
        0x00, 0x89, 0x15, 0x7C, 0x3D, 0x7C, 0x00, 0x89, 0x0D, 0x70, 0x3D, 0x7C, 0x00, 0x8B, 0x35,
        0x98, 0x3A, 0x85, 0x00, 0x89, 0x1D, 0x74, 0x3D, 0x7C, 0x00, 0x81, 0xFE, 0x00, 0x02, 0x00,
        0x00, 0x7C, 0x02, 0x31, 0xD2, 0x8B, 0x3D, 0xEC, 0x4B, 0x7C, 0x00, 0x83, 0xFF, 0x01, 0x75,
        0x04, 0x89, 0xF8, 0xEB, 0x02, 0x31, 0xC0, 0xE8, 0x5D, 0x03, 0x00, 0x00, 0x5D, 0x5F, 0x5E,
        0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x8B,
        0x45, 0xF0, 0x8B, 0x80, 0xE4, 0x00, 0x00, 0x00, 0xC1, 0xE0, 0x03, 0x03, 0x45, 0xF0, 0x8B,
        0x40, 0x48, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF0, 0x8B, 0x80, 0xE4, 0x00, 0x00, 0x00, 0x89,
        0x45, 0xFC, 0xEB, 0x1F, 0x8B, 0x45, 0xFC, 0xC1, 0xE0, 0x03, 0x8B, 0x55, 0xF0, 0x01, 0xC2,
        0x8B, 0x45, 0xFC, 0xC1, 0xE0, 0x03, 0x03, 0x45, 0xF0, 0x8D, 0x72, 0x3C, 0x8D, 0x78, 0x44,
        0xA5, 0xA5, 0xFF, 0x4D, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x7E, 0x13, 0x8B, 0x45, 0xFC, 0xC1,
        0xE0, 0x03, 0x8B, 0x55, 0xF0, 0x01, 0xC2, 0x8B, 0x45, 0xF4, 0x3B, 0x42, 0x3C, 0x7E, 0xC8,
        0x8B, 0x45, 0xFC, 0xC1, 0xE0, 0x03, 0x8B, 0x55, 0xF0, 0x01, 0xC2, 0x8B, 0x45, 0xF4, 0x89,
        0x42, 0x44, 0x8B, 0x45, 0xFC, 0xC1, 0xE0, 0x03, 0x8B, 0x55, 0xF0, 0x01, 0xC2, 0x8B, 0x45,
        0xF8, 0x89, 0x42, 0x48, 0x8B, 0x45, 0xF0, 0xFF, 0x80, 0xE4, 0x00, 0x00, 0x00, 0x89, 0xEC,
        0x5D, 0x5F, 0x5E, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xF4, 0xF6, 0x80,
        0xA9, 0x05, 0x00, 0x00, 0x10, 0x0F, 0x84, 0x7C, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF4, 0x8B,
        0x80, 0xA8, 0x05, 0x00, 0x00, 0x8B, 0x15, 0xF0, 0x4C, 0x7C, 0x00, 0x25, 0x00, 0x02, 0x00,
        0x00, 0x31, 0xD0, 0x74, 0x15, 0x8B, 0x45, 0xF4, 0xBA, 0x00, 0xFE, 0xFF, 0xFF, 0x8B, 0x80,
        0xD4, 0x00, 0x00, 0x00, 0xE8, 0x6B, 0xF0, 0x0C, 0x00, 0xEB, 0x09, 0x8B, 0x45, 0xF4, 0x8B,
        0x80, 0xD4, 0x00, 0x00, 0x00, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xF4, 0x8B, 0x90, 0x08, 0x02,
        0x00, 0x00, 0x8B, 0x45, 0xFC, 0xE8, 0x4C, 0xF0, 0x0C, 0x00, 0x89, 0x45, 0xF8, 0x83, 0x7D,
        0xF8, 0x00, 0x7E, 0x05, 0x8B, 0x45, 0xF8, 0xEB, 0x05, 0x8B, 0x45, 0xF8, 0xF7, 0xD8, 0x89,
        0x45, 0xF8, 0x81, 0x7D, 0xF8, 0xC8, 0x00, 0x00, 0x00, 0x7E, 0x13, 0x81, 0x7D, 0xF8, 0x2C,
        0x01, 0x00, 0x00, 0x7D, 0x0A, 0x8B, 0x45, 0xF4, 0x80, 0xA0, 0xA9, 0x05, 0x00, 0x00, 0xEF,
        0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x31, 0xD2,
        0x89, 0x55, 0xF4, 0x89, 0x55, 0xF8, 0x89, 0x55, 0xFC, 0x8B, 0x45, 0xF0, 0xE8, 0x80, 0x06,
        0x03, 0x00, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x00, 0x74, 0x0B, 0x8B, 0x45, 0xF0, 0xE8,
        0x9F, 0xFA, 0x02, 0x00, 0x89, 0x45, 0xF4, 0x83, 0x7D, 0xF4, 0x00, 0x74, 0x2A, 0xA1, 0x0C,
        0x1A, 0x66, 0x00, 0x3D, 0x40, 0x4B, 0x7C, 0x00, 0x75, 0x07, 0x8B, 0x55, 0xF4, 0x31, 0xC0,
        0xEB, 0x0F, 0x3D, 0x94, 0x4B, 0x7C, 0x00, 0x75, 0x10, 0x8B, 0x55, 0xF4, 0xB8, 0x01, 0x00,
        0x00, 0x00, 0xE8, 0x7F, 0xA7, 0x0F, 0x00, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x74,
        0x0A, 0x8B, 0x75, 0xFC, 0xB9, 0x1C, 0x00, 0x00, 0x00, 0xEB, 0x0A, 0xB9, 0x1C, 0x00, 0x00,
        0x00, 0xBE, 0x68, 0xA2, 0x5B, 0x00, 0xBF, 0x14, 0x1A, 0x66, 0x00, 0x57, 0x89, 0xC8, 0xC1,
        0xE9, 0x02, 0xF2, 0xA5, 0x8A, 0xC8, 0x80, 0xE1, 0x03, 0xF2, 0xA4, 0x5F, 0x89, 0xEC, 0x5D,
        0x5F, 0x5E, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x40, 0xE8, 0x34, 0xFE, 0xFF, 0xFF, 0x83, 0xEC, 0x04,
        0x8D, 0x45, 0xC0, 0xD9, 0x1C, 0x24, 0xE8, 0xE6, 0x98, 0x03, 0x00, 0x8D, 0x45, 0xC0, 0x50,
        0xB8, 0x4D, 0x00, 0x00, 0x00, 0xE8, 0x38, 0xA1, 0x0C, 0x00, 0x50, 0x68, 0x98, 0x3F, 0x59,
        0x00, 0x68, 0x28, 0x2B, 0x68, 0x00, 0xE8, 0x28, 0xFF, 0x0D, 0x00, 0xA1, 0x20, 0x25, 0x68,
        0x00, 0x40, 0x83, 0xC4, 0x10, 0x83, 0xF8, 0x03, 0x75, 0x2E, 0xA1, 0x40, 0x4B, 0x7C, 0x00,
        0x31, 0xD2, 0xE8, 0x0E, 0xD6, 0x00, 0x00, 0x89, 0xC2, 0xB8, 0x9F, 0x3F, 0x59, 0x00, 0xE8,
        0x02, 0x16, 0x0E, 0x00, 0x85, 0xC0, 0x75, 0x12, 0xB8, 0x2D, 0x00, 0x00, 0x00, 0xE8, 0xF4,
        0xA0, 0x0C, 0x00, 0x50, 0x68, 0xA7, 0x3F, 0x59, 0x00, 0xEB, 0x15, 0xA1, 0x20, 0x25, 0x68,
        0x00, 0x05, 0x5B, 0x01, 0x00, 0x00, 0xE8, 0xDD, 0xA0, 0x0C, 0x00, 0x50, 0x68, 0xAA, 0x3F,
        0x59, 0x00, 0x68, 0x28, 0x27, 0x68, 0x00, 0xE8, 0xCD, 0xFE, 0x0D, 0x00, 0x83, 0xC4, 0x0C,
        0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x20, 0x89, 0x45, 0xE0, 0x89, 0x55, 0xF8, 0x89, 0x5D, 0xFC,
        0x89, 0x4D, 0xE4, 0x8B, 0x45, 0xE0, 0x8B, 0x40, 0x08, 0x89, 0x45, 0xE8, 0x8B, 0x45, 0xF8,
        0x8B, 0x40, 0x08, 0x89, 0x45, 0xEC, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x08, 0x89, 0x45, 0xF0,
        0x8B, 0x45, 0xE4, 0x8B, 0x40, 0x08, 0x89, 0x45, 0xF4, 0xD9, 0x45, 0xEC, 0xD8, 0x5D, 0xE8,
        0xDF, 0xE0, 0x9E, 0x73, 0x06, 0x8B, 0x45, 0xEC, 0x89, 0x45, 0xE8, 0xD9, 0x45, 0xF0, 0xD8,
        0x5D, 0xE8, 0xDF, 0xE0, 0x9E, 0x73, 0x06, 0x8B, 0x45, 0xF0, 0x89, 0x45, 0xE8, 0xD9, 0x45,
        0xF4, 0xD8, 0x5D, 0xE8, 0xDF, 0xE0, 0x9E, 0x73, 0x06, 0x8B, 0x45, 0xF4, 0x89, 0x45, 0xE8,
        0xD9, 0x45, 0xE8, 0xDC, 0x1D, 0x87, 0x41, 0x59, 0x00, 0xDF, 0xE0, 0x9E, 0x76, 0x06, 0x31,
        0xC0, 0x89, 0xEC, 0x5D, 0xC3, 0xD9, 0x45, 0xE8, 0xDC, 0x1D, 0x8F, 0x41, 0x59, 0x00, 0xDF,
        0xE0, 0x9E, 0x76, 0x09, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3, 0xB8, 0x02,
        0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x83, 0x3D, 0xEC, 0x4B, 0x7C, 0x00, 0x01,
        0x0F, 0x8E, 0x82, 0x00, 0x00, 0x00, 0x83, 0x3D, 0x18, 0x65, 0x82, 0x00, 0x00, 0x0F, 0x84,
        0x75, 0x00, 0x00, 0x00, 0x66, 0x83, 0x3D, 0x0E, 0x65, 0x82, 0x00, 0x00, 0x75, 0x6B, 0x66,
        0x83, 0x3D, 0x0C, 0x65, 0x82, 0x00, 0x00, 0x74, 0x2A, 0xBA, 0x21, 0x00, 0x00, 0x00, 0xB8,
        0x3C, 0x00, 0x00, 0x00, 0x31, 0xDB, 0xE8, 0x89, 0x45, 0x06, 0x00, 0x83, 0x3D, 0x1C, 0x65,
        0x82, 0x00, 0x02, 0x75, 0x47, 0xB8, 0x17, 0x00, 0x00, 0x00, 0x31, 0xDB, 0x31, 0xD2, 0xE8,
        0x42, 0xF9, 0x07, 0x00, 0xEB, 0x37, 0x83, 0x3D, 0x1C, 0x65, 0x82, 0x00, 0x02, 0x75, 0x19,
        0x66, 0xC7, 0x05, 0x0E, 0x65, 0x82, 0x00, 0x01, 0x00, 0xB8, 0x17, 0x00, 0x00, 0x00, 0x31,
        0xDB, 0x31, 0xD2, 0xE8, 0x20, 0xF9, 0x07, 0x00, 0xEB, 0x15, 0xA1, 0x40, 0x4D, 0x7C, 0x00,
        0x89, 0x45, 0xFC, 0xE8, 0x91, 0x40, 0x06, 0x00, 0x8B, 0x45, 0xFC, 0xA3, 0x40, 0x4D, 0x7C,
        0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
];

pub const R617FF_DIRECT_CALLS: [&[(u8, u32)]; 14] = [
    &[],
    &[(24, 0x00561FE0), (124, 0x005690D4)],
    &[
        (50, 0x00547C8C),
        (85, 0x0056AD10),
        (115, 0x0056AE10),
        (135, 0x0056AE10),
    ],
    &[],
    &[
        (18, 0x004917C0),
        (54, 0x00488BB0),
        (84, 0x00488C00),
        (120, 0x00488C40),
    ],
    &[(48, 0x00401AA0), (86, 0x00546C28), (143, 0x00401B90)],
    &[
        (18, 0x00530080),
        (36, 0x00545E80),
        (52, 0x0049F240),
        (99, 0x004731D0),
        (106, 0x0049F240),
    ],
    &[
        (39, 0x004CE520),
        (48, 0x004CE520),
        (62, 0x004CE520),
        (142, 0x004CE870),
    ],
    &[],
    &[(64, 0x004E9D20), (95, 0x004E9D20)],
    &[(27, 0x004734F0), (44, 0x00472920), (92, 0x0053D630)],
    &[
        (7, 0x00465D60),
        (21, 0x0049F820),
        (35, 0x00530080),
        (51, 0x00545E80),
        (77, 0x00473580),
        (89, 0x00547580),
        (103, 0x00530080),
        (126, 0x00530080),
        (142, 0x00545E80),
    ],
    &[],
    &[
        (66, 0x004FBF90),
        (89, 0x00517360),
        (123, 0x00517360),
        (138, 0x004FBAE0),
    ],
];

// 0x0056A940 -- 152 B: build a 0x38-byte "DNIW" window object.
// ===========================================================================

/// Zero the 56-byte object (`sub_547C8C(obj, 0x38)`), write the tag 0x57494E44
/// at +0, byte 0xff at +0x1e; +4/=a2, +8=a4, +0x14=a2, +0x18=a4, +0x28=a3,
/// +0x20=a6, +0x34=a7.  Width selector `a5`: 0 -> dword_5C3930 (16 in 7/7
/// dumps), still 0 -> 8; stored byte at +0x1c = low byte of
/// `(v+1) & 0xfffffffe` (the disasm masks only AL with 0xfe).  `sub_56AD10(v)`
/// supplies byte +0x1d; two `sub_56AE10` calls supply +0x2c (eax=0, ecx=a4,
/// edx=a3, ebx=0) and +0x30 (eax=0, ecx=a2, edx=effective even width, ebx=3).
pub fn r617ff_56a940(
    a2: u32,
    a3: u32,
    a4: u32,
    a5: u32,
    a6: u32,
    a7: u32,
    g_5c3930: u32,
    mut zero: impl FnMut(&mut [u8; 0x38]),
    mut f_56ad10: impl FnMut(u32) -> u32,
    mut f_56ae10: impl FnMut(u32, u32, u32, u32) -> u32,
) -> [u8; 0x38] {
    let mut v10 = a5;
    if v10 == 0 {
        v10 = g_5c3930;
    }
    if v10 == 0 {
        v10 = 8;
    }
    let width = v10.wrapping_add(1) & 0xFFFF_FFFE;
    let mut obj = [0u8; 0x38];
    zero(&mut obj);
    let put32 = |obj: &mut [u8; 0x38], off: usize, v: u32| {
        obj[off..off + 4].copy_from_slice(&v.to_le_bytes());
    };
    put32(&mut obj, 0x00, R617FF_56A940_TAG);
    obj[0x1e] = 0xff;
    put32(&mut obj, 0x28, a3);
    put32(&mut obj, 0x04, a2);
    put32(&mut obj, 0x08, a4);
    put32(&mut obj, 0x14, a2);
    put32(&mut obj, 0x18, a4);
    obj[0x1c] = v10 as u8;
    let caps = f_56ad10(v10);
    obj[0x1d] = caps as u8;
    put32(&mut obj, 0x20, a6);
    put32(&mut obj, 0x34, a7);
    let f2c = f_56ae10(0, a4, a3, 0);
    put32(&mut obj, 0x2c, f2c);
    let f30 = f_56ae10(0, a2, width, 3);
    put32(&mut obj, 0x30, f30);
    obj
}

// ===========================================================================
// 0x00463DB0 -- 153 B: register (a1, a2) in a 10-entry status table.
// ===========================================================================

/// `sub_463DB0` @ 0x00463DB0 (a1 in eax, a2 in edx).
///
/// Scan `i = 0..10` for the first slot whose status dword
/// `dword_68210C[3*i]` is zero; if none, return -1 and write nothing.  On a
/// free slot write status = 1, `[+4] = a1`, `[+8] = a2` and return 0.  All 30
/// dwords at 0x68210C are zero in 7/7 dumps -> first call lands in slot 0.
pub fn r617ff_463db0(table: &mut [[u32; 3]; 10], a1: u32, a2: u32) -> i32 {
    let mut i = 0usize;
    while i < R617FF_463DB0_SLOTS && table[i][0] != 0 {
        i += 1;
    }
    if i >= R617FF_463DB0_SLOTS {
        return -1;
    }
    table[i] = [1, a1, a2];
    0
}

// ===========================================================================
// 0x0048AB00 -- 153 B: 4-way classification from sub_4917C0 record fields.
// ===========================================================================

/// `sub_48AB00` @ 0x0048AB00 (a1 in eax, a2 in edx, a3 in ebx).
///
/// Calls `sub_4917C0(a1)` first (always), returning a record whose dwords at
/// +0x20 and +0x22 are read here.  If `word[a1+0x60] == 1` -> 0.  Otherwise:
///   * `v = sub_488BB0(a1) + (rec[0x20] >> 16)`; `v > a2` -> 0
///   * `v = sub_488C00(a1) + (rec[0x22] >> 16) + 15`; `v > a3` -> 1
///   * `v = sub_488C40(a1) + (rec[0x22] >> 16) - 15`; `v > a3` -> 2 else 3.
/// Dump: the live player record at 0x5CCE30 has word[a1+0x60] = 30047/0/
/// 42291/61024 (never 1) in the four captures holding a player, and the
/// 48-byte type record 0 at 0x68C870 has +0x20 = 0x00640000 (>>16 = 100) and
/// +0x22 = 0x00020064 (>>16 = 2).
pub fn r617ff_48ab00(
    a2: i32,
    a3: i32,
    word60: u16,
    mut f_4917c0: impl FnOnce() -> (i32, i32),
    mut f_488bb0: impl FnOnce() -> i32,
    mut f_488c00: impl FnOnce() -> i32,
    mut f_488c40: impl FnOnce() -> i32,
) -> i32 {
    let (q20, q22) = f_4917c0();
    if word60 == 1 {
        return 0;
    }
    let v = f_488bb0().wrapping_add(q20 >> 16);
    if v > a2 {
        return 0;
    }
    let v = f_488c00().wrapping_add(q22 >> 16).wrapping_add(15);
    if v > a3 {
        return 1;
    }
    let v = f_488c40().wrapping_add(q22 >> 16).wrapping_sub(15);
    if v > a3 {
        2
    } else {
        3
    }
}

// ===========================================================================
// 0x00401BF0 -- 154 B: update the [a1+0x5B4] node when both pointers exist.
// ===========================================================================

/// `pairfinal`/`gstatecheck`/`inputlive`/`inputlive2`: player+0x5B0 is 0.
pub const R617FF_401BF0_F5B0: [u32; 4] = [0; 4];
/// The same four dumps: player+0x5B4 -> 0x5CB860 / 0x5CB7F8 / 0x5CB860 / 0x5CB790.
pub const R617FF_401BF0_F5B4: [u32; 4] = [0x005C_B860, 0x005C_B7F8, 0x005C_B860, 0x005C_B790];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R617ff401bf0Node {
    pub f00: u32,
    pub f18: i32,
    pub f28: u32,
    pub f3c: i32,
    pub f64: u32,
}

/// `sub_401BF0` @ 0x00401BF0 (eax = a1).
///
/// `v5 = dword[a1+0x5B4]`; if `dword[a1+0x5B0] == 0` or v5 is null -> return
/// a1 untouched.  Otherwise call `sub_401AA0(a1)`; if `v5[0x3c] == 0`:
/// increment `v5[0x28]`; load `v2` = f32 at `[[[a1+0x5B0]+0x5B4]+0x2c]`; the
/// `call 546c28` + `fistp` pair rounds it to nearest-even integer; then
/// `v5[0x18] = max(v5[0x18], converted)`; `v5[0] = 0`; `v5[0x64] = 0`.
/// Always (when the pointers exist) finish with `return sub_401B90(a1)`.
/// Dump: in all four captures with a player, [a1+0x5B0] = 0 -> the early
/// return is the observed path; [a1+0x5B4] is one of the four addresses
/// above and every node field (+0x3c, +0x28, +0x18, +0, +0x64) reads 0.
pub fn r617ff_401bf0(
    a1: u32,
    f_5b0: u32,
    node: Option<&mut R617ff401bf0Node>,
    v2: f32,
    mut call_401aa0: impl FnMut(),
    mut call_546c28_round: impl FnMut(f32) -> i32,
    mut call_401b90: impl FnMut() -> u32,
) -> u32 {
    let Some(node) = node else {
        return a1;
    };
    if f_5b0 == 0 {
        return a1;
    }
    call_401aa0();
    if node.f3c == 0 {
        node.f28 = node.f28.wrapping_add(1);
        let converted = call_546c28_round(v2);
        let v3 = if converted >= node.f18 {
            converted
        } else {
            node.f18
        };
        node.f18 = v3;
        node.f00 = 0;
        node.f64 = 0;
    }
    call_401b90()
}

// ===========================================================================
// 0x004A6B20 -- 154 B: measure a menu title and its widest entry.
// ===========================================================================

/// Dump strings: 0x00597FEC "%s...", 0x00597FF2 "Cr_show", 0x00597FFC "but4",
/// 0x00598001 "but5".  The measured width is the return of sub_49F240.
pub const R617FF_4A6B20_FMT: &str = "%s...";
pub const R617FF_4A6B20_CR_SHOW: &str = "Cr_show";
pub const R617FF_4A6B20_BUT4: &str = "but4";
pub const R617FF_4A6B20_BUT5: &str = "but5";
pub const R617FF_4A6B20_ID_235: u32 = 0x235;
pub const R617FF_4A6B20_FINAL_ADD: i16 = 45;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R617ff4a6b20Obj {
    pub f28: u32,
    pub f2a: i16,
    pub f6c: u32,
    pub f74: u32,
}

/// `sub_4A6B20` @ 0x004A6B20 (eax = a1 object pointer; incoming ecx is never read).
///
/// `name = sub_530080(eax=0x235)` (immediate at +0x2d, not the caller ecx);
/// `sprintf(buf, "%s...", name)`;
/// `word[a1+0x2a] = (i16)sub_49F240(buf)`.  For `i in 0..dword[a1+0x6c]`:
/// `s = sub_4731D0(dword[dword[a1+0x74]], i)` (the disasm dereferences the
/// list handle first), `w = (i16)sub_49F240(s)`; if
/// `(dword[a1+0x28] >> 16) < w` then `word[a1+0x2a] = w`.  Finally
/// `word[a1+0x2a] += 45` and return a1.
pub fn r617ff_4a6b20(
    a1: u32,
    obj: &mut R617ff4a6b20Obj,
    mut f_530080: impl FnMut(u32) -> String,
    mut f_49f240: impl FnMut(&str) -> i32,
    mut f_4731d0: impl FnMut(u32, i32) -> String,
) -> u32 {
    let name = f_530080(R617FF_4A6B20_ID_235);
    let formatted = format!("{}...", name);
    let v4 = f_49f240(&formatted);
    obj.f2a = v4 as i16;
    let n = obj.f6c as i32;
    for i in 0..n {
        let s = f_4731d0(obj.f74, i);
        let w = f_49f240(&s) as i16;
        if ((obj.f28 as i32) >> 16) < (w as i32) {
            obj.f2a = w;
        }
    }
    obj.f2a = obj.f2a.wrapping_add(R617FF_4A6B20_FINAL_ADD);
    a1
}

// ===========================================================================
// 0x004CE480 -- 154 B: reset renderer/demo globals, call 4CE520 x3 and 4CE870.
// ===========================================================================

/// Globals written/read by sub_4CE480, observed in 7/7 dumps after it ran.
pub const R617FF_4CE480_7C3CA8: [u32; 7] = [2; 7];
pub const R617FF_4CE480_7C3CAC: [u32; 7] = [1; 7];
pub const R617FF_4CE480_7C3D6C: [u32; 7] = [1; 7];
pub const R617FF_4CE480_7C3DC0: [u32; 7] = [4; 7];
pub const R617FF_4CE480_7C3DB8: [u32; 7] = [2; 7];
pub const R617FF_4CE480_7C3D78: [u32; 7] = [1; 7];
pub const R617FF_4CE480_7C3D7C: [u32; 7] = [1; 7];
pub const R617FF_4CE480_7C3D70: [u32; 7] = [0; 7];
pub const R617FF_4CE480_7C3D74: [u32; 7] = [0; 7];
/// `dword_853A98`: 3840 in six dumps, 640 in `dialog` (both >= 512).
pub const R617FF_4CE480_853A98: [u32; 7] = [3840, 3840, 3840, 3840, 3840, 640, 3840];
pub const R617FF_4CE480_7C4BEC: [u32; 7] = [0; 7];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R617ff4ce480Globals {
    pub g_7c3ca8: u32,
    pub g_7c3cac: u32,
    pub g_7c3d6c: u32,
    pub g_7c3dc0: u32,
    pub g_7c3db8: u32,
    pub g_7c3d78: u32,
    pub g_7c3d7c: u32,
    pub g_7c3d70: u32,
    pub g_7c3d74: u32,
    pub g_853a98: u32,
    pub g_7c4bec: u32,
}

/// `sub_4CE480` @ 0x004CE480 (no arguments; eax=0, edx=1, esi=4, edi=2 on entry).
///
/// `dword_7C3CA8 = 1; dword_7C3CAC = 1;` then three calls to `sub_4CE520`
/// (which always leaves edx = 0 in the dumped body):
///   * `r1 = 4CE520(0)`; `r2 = 4CE520(r1)`; `ecx ^= r2; ebx = r1 ^ r2`;
///     `r3 = 4CE520(2)`;
///   * `7C3D6C = 7C3D78 = 7C3D7C = r3`; `7C3DC0 = 4`; `7C3DB8 = 2`;
///     `7C3D70 = ecx`; `7C3D74 = ebx`.
/// `if (dword_853A98 >= 512) r3 = 0;` then
/// `4CE870((dword_7C4BEC == 1) ? 1 : 0, r3)`.
/// The post-state observed in 7/7 dumps is 7C3D6C/78/7C = 1, 7C3D70/74 = 0,
/// 7C3DC0 = 4, 7C3DB8 = 2 - i.e. the state after `4CE870(0, 0)` edited them.
pub fn r617ff_4ce480(
    g: &mut R617ff4ce480Globals,
    mut f_4ce520: impl FnMut(u32) -> u32,
    mut f_4ce870: impl FnMut(u32, i32),
) {
    g.g_7c3ca8 = 1;
    g.g_7c3cac = 1;
    let r1 = f_4ce520(0);
    let r2 = f_4ce520(r1);
    let ecx = 1u32 ^ r2;
    let ebx = r1 ^ r2;
    let r3 = f_4ce520(2);
    g.g_7c3d6c = r3;
    g.g_7c3dc0 = 4;
    g.g_7c3db8 = 2;
    g.g_7c3d78 = r3;
    g.g_7c3d7c = r3;
    g.g_7c3d70 = ecx;
    g.g_7c3d74 = ebx;
    let mut edx = r3;
    if g.g_853a98 >= 512 {
        edx = 0;
    }
    let eax = u32::from(g.g_7c4bec == 1);
    let _ = (ecx, ebx);
    f_4ce870(eax, edx as i32);
}

// ===========================================================================
// 0x0052A120 -- 154 B: stable-sorted insert into the [a1+0x44] pair array.
// ===========================================================================

/// `pairfinal` object 0 (base 0x8981C4) count is 5; the other six dumps count 6.
pub const R617FF_52A120_OBJ0_COUNT: [u32; 7] = [5, 6, 6, 6, 6, 6, 6];
/// `pairfinal` object 0 entries at +0x44: six `[key, value]` pairs (count=5).
pub const R617FF_52A120_PF_ENTRIES: [[u32; 2]; 6] = [
    [0xa6a, 0x62530a8],
    [0xad9, 0x62578b8],
    [0xb48, 0x625c0c8],
    [0xbb8, 0x6245878],
    [0xc27, 0x624a088],
    [0xc27, 0x624e898],
];

/// `sub_52A120` @ 0x0052A120 (eax = a1 array base, edx = a2 new key).
///
/// Entries are `[key, value]` pairs at base+0x44 with count at base+0xE4.
/// `saved = entries[count].value`.  `i = count`; while `i > 0 && a2 <=
/// entries[i-1].key`: `entries[i] = entries[i-1]; --i`.  Then
/// `entries[i].key = a2; entries[i].value = saved; ++count`.
/// (The generated disasm: cmp [base+8*i+0x3c] is entries[i-1].key because
/// entries start at base+0x44; the copy reads +0x3c/+0x40 -> +0x44/+0x48.)
pub fn r617ff_52a120(entries: &mut [[i32; 2]], count: &mut u32, a2: i32) {
    let c = *count as usize;
    let saved = entries[c][1];
    let mut i = c;
    while i > 0 && a2 <= entries[i - 1][0] {
        entries[i] = entries[i - 1];
        i -= 1;
    }
    entries[i][0] = a2;
    entries[i][1] = saved;
    *count = (*count).wrapping_add(1);
}

// ===========================================================================
// 0x0041AC70 -- 155 B: timed flag clear, abs(4E9D20) in (200, 300).
// ===========================================================================

pub const R617FF_41AC70_7C4CF0: [u32; 7] = [0; 7];
/// Live player fields in the four captures holding one (pairfinal,
/// gstatecheck, inputlive, inputlive2): +0x5A8 = 0x10000, +0x5A9 = 0.
pub const R617FF_41AC70_PLAYER_5A8: [u32; 4] = [0x10000; 4];
pub const R617FF_41AC70_PLAYER_5A9: [u8; 4] = [0; 4];
pub const R617FF_41AC70_PLAYER_D4: [u32; 4] = [363, 364, 359, 364];
pub const R617FF_41AC70_PLAYER_208: [u32; 4] = [347, 364, 340, 349];

/// `sub_41AC70` @ 0x0041AC70 (eax = a1; `this` observation).
///
/// If `byte[a1+0x5A9] & 0x10 == 0` -> return a1.  Otherwise:
///   * if `dword_7C4CF0 != (dword[a1+0x5A8] & 0x200)`:
///     `handle = sub_4E9D20(dword[a1+0xD4], -512)` else `handle = dword[a1+0xD4]`;
///   * `v3 = sub_4E9D20(handle, dword[a1+0x208])`;
///   * `r = v3 <= 0 ? -v3 : v3`; if `200 < r < 300`:
///     `byte[a1+0x5A9] &= ~0x10; return a1`; else return r.
/// Dump: the four live players have byte +0x5A9 = 0 and dword_7C4CF0 = 0
/// (7/7) -> the early return is the observed path.
pub fn r617ff_41ac70(
    a1: u32,
    flag_5a9: &mut u8,
    f_5a8: u32,
    f_d4: u32,
    f_208: u32,
    g_7c4cf0: u32,
    mut f_4e9d20: impl FnMut(u32, i32) -> i32,
) -> i32 {
    if (*flag_5a9 & 0x10) == 0 {
        return a1 as i32;
    }
    let mut handle = f_d4;
    if g_7c4cf0 != (f_5a8 & 0x200) {
        handle = f_4e9d20(handle, -512) as u32;
    }
    let v3 = f_4e9d20(handle, f_208 as i32);
    let result = if v3 <= 0 { v3.wrapping_neg() } else { v3 };
    if result > 200 && result < 300 {
        *flag_5a9 &= !0x10;
        return a1 as i32;
    }
    result
}

// ===========================================================================
// 0x00442E50 -- 155 B: copy 28 bytes into 0x661A14 from a dumped float default.
// ===========================================================================

pub const R617FF_442E50_661A0C: [u32; 7] = [0; 7];
pub const R617FF_442E50_661A14_ZERO: [u32; 7] = [0; 7];
/// f32 table at 0x005BA268 in all seven dumps: 1.0, 0.0, 1.0 x5.
pub const R617FF_442E50_5BA268: [u32; 7] = [
    0x3f800000, 0x00000000, 0x3f800000, 0x3f800000, 0x3f800000, 0x3f800000, 0x3f800000,
];
pub const R617FF_442E50_7C4B40_HEAD: [u32; 4] = [10, 0, 1, 0];
pub const R617FF_442E50_7C4B94_HEAD: [u32; 4] = [0, 0, 1, 0];
pub const R617FF_442E50_OBJ_A: u32 = 0x007C_4B40;
pub const R617FF_442E50_OBJ_B: u32 = 0x007C_4B94;

/// `sub_442E50` @ 0x00442E50 (eax = a1).
///
/// `v4 = 0; v5 = 0;` if `sub_4734F0(a1) != 0` then `v4 = sub_472920(a1)`.
/// If `v4 != 0 && (dword_661A0C == 0x7C4B40 || dword_661A0C == 0x7C4B94)`
/// then `v5 = sub_53D630(flag, v4)` where flag = 0 for 0x7C4B40 and 1 for
/// 0x7C4B94 (eax set right before the call in the dumped body).
/// `memcpy(&dword_661A14, v5 ? v5 : &flt_5BA268, 0x1c); return 28;`
/// Dump: 0x661A0C = 0 and 0x661A14 = 0 x7 dwords in 7/7 captures; the
/// fallback source 0x5BA268 holds the seven dwords above.
pub fn r617ff_442e50(
    a1: u32,
    g_661a0c: u32,
    fallback: &[u32; 7],
    mut f_4734f0: impl FnMut(u32) -> u32,
    mut f_472920: impl FnMut(u32) -> u32,
    mut f_53d630: impl FnMut(u32, u32) -> Option<[u32; 7]>,
) -> ([u32; 7], u32) {
    let mut v4 = 0u32;
    let mut v5: Option<[u32; 7]> = None;
    if f_4734f0(a1) != 0 {
        v4 = f_472920(a1);
    }
    if v4 != 0 && (g_661a0c == R617FF_442E50_OBJ_A || g_661a0c == R617FF_442E50_OBJ_B) {
        let flag = u32::from(g_661a0c == R617FF_442E50_OBJ_B);
        v5 = f_53d630(flag, v4);
    }
    let src = v5.unwrap_or(*fallback);
    (src, 28)
}

// ===========================================================================
// 0x00465F20 -- 155 B: format two diagnostic strings.
// ===========================================================================

pub const R617FF_465F20_682520: [u32; 7] = [0; 7];
pub const R617FF_465F20_FMT_MAIN: &str = "%s: %s";
pub const R617FF_465F20_FERRARI: &str = "ferrari";
pub const R617FF_465F20_FMT_STR: &str = "%s";
/// `dword_682520 + 0x15b` is the id used in the non-equal branch.
pub const R617FF_465F20_ID_15B: u32 = 0x15b;
pub const R617FF_465F20_ID_4D: u32 = 0x4d;
pub const R617FF_465F20_ID_2D: u32 = 0x2d;

/// `sub_465F20` @ 0x00465F20 (no arguments).
///
/// `f = sub_465D60()` -> `sub_49F820(f)` writes a string into the stack
/// buffer; `sub_530080(0x4d)` returns "ferrari" (dump 0x593F9F);
/// `sprintf(0x682B28, "%s: %s", v1, buf)`.  Then if `dword_682520 == 2`
/// (`inc eax; cmp eax, 3`) and `stricmp("ferrari", sub_473580(dword_7C4B40,
/// 0)) == 0`, `sub_530080(0x2d)` is formatted into 0x682728 with "%s";
/// otherwise `sub_530080(dword_682520 + 0x15b)` is formatted the same way.
/// Dump: dword_682520 = 0 in 7/7 dumps -> the observed argument is 0x15b
/// (= 347); both output buffers are all zero in 7/7 captures.
pub fn r617ff_465f20(
    g_682520: i32,
    mut f_465d60: impl FnMut() -> f32,
    mut f_49f820: impl FnMut(f32) -> String,
    mut f_530080: impl FnMut(u32) -> String,
    mut f_473580: impl FnMut(u32, i32) -> String,
    mut f_547580: impl FnMut(&str, &str) -> i32,
    buf_682b28: &mut Vec<u8>,
    buf_682728: &mut Vec<u8>,
) -> i32 {
    let v6 = f_465d60();
    let v9 = f_49f820(v6);
    let v1 = f_530080(R617FF_465F20_ID_4D);
    *buf_682b28 = format!("{}: {}", v1, v9).into_bytes();
    buf_682b28.push(0);
    if g_682520 == 2 {
        let other = f_473580(R617FF_442E50_OBJ_A, 0);
        if f_547580(R617FF_465F20_FERRARI, &other) == 0 {
            let v7 = f_530080(R617FF_465F20_ID_2D);
            *buf_682728 = v7.into_bytes();
            buf_682728.push(0);
            return (buf_682728.len() - 1) as i32;
        }
    }
    let id = (g_682520.wrapping_add(R617FF_465F20_ID_15B as i32)) as u32;
    let v8 = f_530080(id);
    *buf_682728 = v8.into_bytes();
    buf_682728.push(0);
    (buf_682728.len() - 1) as i32
}

// ===========================================================================
// 0x00469940 -- 157 B: classify the minimum of four +8 f32 fields.
// ===========================================================================

/// The two f64 thresholds at 0x00594187 (= 9.0) and 0x0059418F (= 6.0).
pub const R617FF_469940_THRESH_HI_BITS: u64 = 0x4022_0000_0000_0000;
pub const R617FF_469940_THRESH_LO_BITS: u64 = 0x4018_0000_0000_0000;

/// `sub_469940` @ 0x00469940 (eax=a1, edx=a2, ecx=a3, ebx=a4).
///
/// `v5 = f32[a1+8]`; if `!(f32[a2+8] >= v5)` then `v5 = f32[a2+8]`; then the
/// same with a4, then a3 (`fcomp` + `jae`; unordered replaces).  Then
/// `if (v5 > 9.0) return 0; if (!(v5 > 6.0)) return 2; return 1;`
/// (`fcomp qword_594187; jbe` skips the `return 0`; the NaNs also take jbe).
/// Dump: the f64 bits at both addresses are identical in 7/7 captures
/// (0x4022000000000000 = 9.0, 0x4018000000000000 = 6.0).
pub fn r617ff_469940(a1_8: f32, a2_8: f32, a3_8: f32, a4_8: f32) -> i32 {
    let mut v5 = a1_8;
    if !(a2_8 >= v5) {
        v5 = a2_8;
    }
    if !(a4_8 >= v5) {
        v5 = a4_8;
    }
    if !(a3_8 >= v5) {
        v5 = a3_8;
    }
    if v5 > 9.0 {
        return 0;
    }
    if !(v5 > 6.0) {
        return 2;
    }
    1
}

// ===========================================================================
// 0x004979C0 -- 157 B: state-gated call dispatch on counters 0x82650C/E.
// ===========================================================================

/// State observed in 7/7 dumps: 7C4BEC=0, 826518=0, 82650E=0, 82650C=1,
/// 82651C=0, 7C4D40=0 (word 0x82650C covers 0x82650C..0x82650F as 1).
pub const R617FF_4979C0_7C4BEC: [u32; 7] = [0; 7];
pub const R617FF_4979C0_826518: [u32; 7] = [0; 7];
pub const R617FF_4979C0_82650E: [u16; 7] = [0; 7];
pub const R617FF_4979C0_82650C: [u16; 7] = [1; 7];
pub const R617FF_4979C0_82651C: [u32; 7] = [0; 7];
pub const R617FF_4979C0_7C4D40: [u32; 7] = [0; 7];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R617ff4979c0Globals {
    pub g_7c4bec: i32,
    pub g_826518: u32,
    pub w_82650e: u16,
    pub w_82650c: u16,
    pub g_82651c: u32,
    pub g_7c4d40: u32,
}

/// `sub_4979C0` @ 0x004979C0 (ecx = this; the disasm never reads it).
///
/// Only if `dword_7C4BEC > 1 && dword_826518 != 0 && word_82650E == 0`:
///   * `word_82650C != 0`: `r = sub_4FBF90(eax=0x3c, edx=0x21, ebx=0)`;
///     if `dword_82651C == 2` return `sub_517360(0x17, 0, 0)`; else return r;
///   * else if `dword_82651C == 2`: `word_82650E = 1`; return
///     `sub_517360(0x17, 0, 0)`;
///   * else: `saved = dword_7C4D40; sub_4FBAE0(); dword_7C4D40 = saved;
///     return saved`.
/// Otherwise returns eax unchanged (`ret_on_skip`).
/// Dump: 7C4BEC = 0 -> the early return is the observed path; 82650C = 1.
pub fn r617ff_4979c0(
    g: &mut R617ff4979c0Globals,
    ret_on_skip: i32,
    mut f_4fbf90: impl FnMut(u32, u32, u32) -> i32,
    mut f_517360: impl FnMut(u32, u32, u32) -> i32,
    mut f_4fbae0: impl FnMut(),
) -> i32 {
    if g.g_7c4bec > 1 && g.g_826518 != 0 && g.w_82650e == 0 {
        if g.w_82650c != 0 {
            let r = f_4fbf90(0x3c, 0x21, 0);
            if g.g_82651c == 2 {
                return f_517360(0x17, 0, 0);
            }
            return r;
        } else if g.g_82651c == 2 {
            g.w_82650e = 1;
            return f_517360(0x17, 0, 0);
        } else {
            let saved = g.g_7c4d40;
            f_4fbae0();
            g.g_7c4d40 = saved;
            return saved as i32;
        }
    }
    ret_on_skip
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    fn r617ff_fnv64(data: &[u8]) -> u64 {
        let mut h = 0xCBF2_9CE4_8422_2325u64;
        for &b in data {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    #[test]
    fn r617ff_dump_code_table_matches_7_of_7_shapes() {
        assert_eq!(R617FF_NAMES.len(), 14);
        assert_eq!(R617FF_EAS.len(), 14);
        assert_eq!(R617FF_SIZES.len(), 14);
        assert_eq!(R617FF_CODE_SHA256.len(), 14);
        assert_eq!(R617FF_CODE_FNV64.len(), 14);
        assert_eq!(R617FF_CODE.len(), 14);
        assert_eq!(R617FF_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R617FF_CODE[i].len(),
                R617FF_SIZES[i] as usize,
                "{}",
                R617FF_NAMES[i]
            );
            assert_eq!(
                r617ff_fnv64(R617FF_CODE[i]),
                R617FF_CODE_FNV64[i],
                "{}",
                R617FF_NAMES[i]
            );
            for &(off, target) in R617FF_DIRECT_CALLS[i] {
                assert_eq!(
                    r617ff_call_target(R617FF_CODE[i], R617FF_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R617FF_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 40);
        assert_eq!(R617FF_EAS[0], 0x0058_2B10);
        assert_eq!(R617FF_EAS[13], 0x0049_79C0);
        assert_eq!(R617FF_SIZES[0], 151);
        assert_eq!(R617FF_SIZES[13], 157);
        // Immediates pinned in the dumped bodies (offset -> bytes).
        assert_eq!(&R617FF_CODE[0][0x05..0x0a], &[0xBB, 0xFF, 0xFF, 0x00, 0x00]);
        assert_eq!(&R617FF_CODE[1][0x18..0x1d], &[0xE8, 0x93, 0xE7, 0xFF, 0xFF]);
        assert_eq!(&R617FF_CODE[2][0x55..0x5a], &[0xE8, 0x76, 0x03, 0x00, 0x00]);
        assert_eq!(&R617FF_CODE[3][0x19..0x1e], &[0x83, 0x7D, 0xFC, 0x0A, 0x73]);
        assert_eq!(
            &R617FF_CODE[4][0x1d..0x23],
            &[0x66, 0x83, 0x78, 0x60, 0x01, 0x75]
        );
        assert_eq!(
            &R617FF_CODE[5][0x0e..0x14],
            &[0x8B, 0x80, 0xB4, 0x05, 0x00, 0x00]
        );
        assert_eq!(&R617FF_CODE[6][0x18..0x1d], &[0x68, 0xEC, 0x7F, 0x59, 0x00]);
        assert_eq!(&R617FF_CODE[7][0x12..0x17], &[0xBF, 0x02, 0x00, 0x00, 0x00]);
        assert_eq!(
            &R617FF_CODE[8][0x11..0x17],
            &[0x8B, 0x80, 0xE4, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R617FF_CODE[9][0x0d..0x14],
            &[0xF6, 0x80, 0xA9, 0x05, 0x00, 0x00, 0x10]
        );
        assert_eq!(
            &R617FF_CODE[10][0x7e..0x83],
            &[0xBF, 0x14, 0x1A, 0x66, 0x00]
        );
        assert_eq!(
            &R617FF_CODE[11][0x29..0x2e],
            &[0x68, 0x98, 0x3F, 0x59, 0x00]
        );
        assert_eq!(
            &R617FF_CODE[12][0x6c..0x73],
            &[0xDC, 0x1D, 0x87, 0x41, 0x59, 0x00, 0xDF]
        );
        assert_eq!(
            &R617FF_CODE[13][0x08..0x0f],
            &[0x83, 0x3D, 0xEC, 0x4B, 0x7C, 0x00, 0x01]
        );
    }

    #[test]
    fn r617ff_582b10_mmx_lane_blend_uses_dumped_table_and_phases() {
        assert_eq!(R617FF_582B10_MASK, 0xffff);
        // Dump words at 0x005BA268: f32 1.0/0.0 words -> 0, 0x3F80, 0, 0, ...
        let mut phase_low = 0x7fff_0000u32;
        let mut phase_high = 0u32;
        let mut out = [0u32; 2];
        r617ff_582b10(
            2,
            &R617FF_582B10_DUMP_WORDS,
            &mut out,
            &mut phase_low,
            &mut phase_high,
            0x0001_0000,
            0,
        );
        assert_eq!(out, [0x0000_1fbf, 0x0000_1fc0]);
        assert_eq!(phase_low, 0x8001_0000);
        assert_eq!(phase_high, 0);

        // count == 0 still runs one iteration (do/while dec/jg).
        let mut phase_low = 0x7fff_0000u32;
        let mut phase_high = 0u32;
        let mut out = [0xAAAA_AAAAu32; 1];
        r617ff_582b10(
            0,
            &R617FF_582B10_DUMP_WORDS,
            &mut out,
            &mut phase_low,
            &mut phase_high,
            0x0001_0000,
            0,
        );
        assert_eq!(out, [0x0000_1fbf]);
        assert_eq!(phase_low, 0x8000_0000);

        // Synthetic ramp checks the lane arithmetic incl. the 64-bit carry.
        let table: [i16; 32] = std::array::from_fn(|i| (1000 + 100 * i) as i16);
        let mut phase_low = 0x7fff_0000u32;
        let mut phase_high = 1u32;
        let mut out = [0u32; 3];
        r617ff_582b10(
            3,
            &table,
            &mut out,
            &mut phase_low,
            &mut phase_high,
            0x0001_0000,
            1,
        );
        assert_eq!(out, [0x05a9_04e1, 0x0671_05a9, 0x0739_0671]);
        assert_eq!(phase_low, 0x8002_0000);
        assert_eq!(phase_high, 4);
    }

    #[test]
    fn r617ff_563830_checks_fd_limit_and_hook_then_reads() {
        assert_eq!(R617FF_563830_MAX_FD, [20; 7]);
        assert_eq!(R617FF_563830_HOOK_FLUSH, [0; 7]);
        assert_eq!(R617FF_563830_HOOK_CHECK, [0; 7]);
        assert_eq!(R617FF_563830_LOCK_FN, [5638916; 7]);
        assert_eq!(R617FF_563830_HANDLE_TABLE[0], 1866400);
        assert_eq!(R617FF_563830_READFILE_IAT[0], 1981429552);
        assert_eq!(R617FF_563830_READFILE_IAT[5], 1987262256);

        let log = RefCell::new(Vec::<String>::new());
        let rec = |s: String| log.borrow_mut().push(s);
        let mut buf = [0u8; 8];

        // fd < 0 or fd > max (signed jl / unsigned jbe): errno 4, return -1.
        for fd in [-1i32, 21] {
            let ret = r617ff_563830(
                fd,
                8,
                &mut buf,
                20,
                0,
                || rec("lock".into()),
                || rec("unlock".into()),
                |_| panic!("no hook"),
                || panic!("no hook read"),
                |_, _, _| panic!("no read"),
                |e| rec(format!("errno {e}")),
                || panic!("no errno_nt"),
            );
            assert_eq!(ret, -1);
        }
        assert_eq!(*log.borrow(), vec!["errno 4", "errno 4"]);

        // Boundary fd == 20 is valid (jbe). Hooks absent -> lock, ReadFile, unlock.
        log.borrow_mut().clear();
        let mut seen: Option<(i32, u32)> = None;
        let ret = r617ff_563830(
            20,
            8,
            &mut buf,
            20,
            0,
            || rec("lock".into()),
            || rec("unlock".into()),
            |_| panic!("no hook"),
            || panic!("no hook read"),
            |fd, b, size| {
                seen = Some((fd, size));
                b[0] = 0x5A;
                Some(37)
            },
            |_| panic!("no errno"),
            || panic!("no errno_nt"),
        );
        assert_eq!(ret, 37);
        assert_eq!(seen, Some((20, 8)));
        assert_eq!(buf[0], 0x5A);
        assert_eq!(*log.borrow(), vec!["lock", "unlock"]);

        // Hook present and probe returns non-zero -> hook_read result, no ReadFile.
        log.borrow_mut().clear();
        let mut probe_arg = None;
        let ret = r617ff_563830(
            3,
            8,
            &mut buf,
            20,
            0x1234,
            || rec("lock".into()),
            || rec("unlock".into()),
            |fd| {
                probe_arg = Some(fd);
                7
            },
            || 99,
            |_, _, _| panic!("hook read wins"),
            |_| panic!("no errno"),
            || panic!("no errno_nt"),
        );
        assert_eq!(ret, 99);
        assert_eq!(probe_arg, Some(3));
        assert_eq!(*log.borrow(), vec!["lock", "unlock"]);

        // Probe returns zero -> falls through to ReadFile failure -> errno_nt().
        log.borrow_mut().clear();
        let ret = r617ff_563830(
            3,
            8,
            &mut buf,
            20,
            0x1234,
            || rec("lock".into()),
            || rec("unlock".into()),
            |_| 0,
            || panic!("probe false -> no hook_read"),
            |_, _, _| None,
            |_| panic!("no errno"),
            || -13,
        );
        assert_eq!(ret, -13);
        assert_eq!(*log.borrow(), vec!["lock", "unlock"]);
    }

    #[test]
    fn r617ff_56a940_writes_56_byte_dniw_object_from_dump_defaults() {
        assert_eq!(R617FF_56A940_DEFAULT_WIDTH, [16; 7]);
        assert_eq!(R617FF_56A940_TAG, 0x5749_4E44);
        let calls = RefCell::new(Vec::<(u32, u32, u32, u32)>::new());
        let zeroed = Cell::new(false);
        let obj = r617ff_56a940(
            0x11,
            0x22,
            0x33,
            0,
            0x44,
            0x55,
            16,
            |o| {
                assert_eq!(o.len(), 0x38);
                *o = [0; 0x38];
                zeroed.set(true);
            },
            |w| {
                assert_eq!(w, 16);
                0x79
            },
            |a, b, c, d| {
                calls.borrow_mut().push((a, b, c, d));
                if d == 3 {
                    0x2222
                } else {
                    0x1111
                }
            },
        );
        assert!(zeroed.get());
        assert_eq!(&obj[0..4], &[0x44, 0x4E, 0x49, 0x57]);
        let w =
            |o: &[u8; 0x38], off: usize| u32::from_le_bytes(o[off..off + 4].try_into().unwrap());
        assert_eq!(w(&obj, 0x04), 0x11);
        assert_eq!(w(&obj, 0x08), 0x33);
        assert_eq!(w(&obj, 0x14), 0x11);
        assert_eq!(w(&obj, 0x18), 0x33);
        assert_eq!(w(&obj, 0x20), 0x44);
        assert_eq!(w(&obj, 0x28), 0x22);
        assert_eq!(w(&obj, 0x2c), 0x1111);
        assert_eq!(w(&obj, 0x30), 0x2222);
        assert_eq!(w(&obj, 0x34), 0x55);
        assert_eq!(obj[0x1c], 16);
        assert_eq!(obj[0x1d], 0x79);
        assert_eq!(obj[0x1e], 0xff);
        assert_eq!(obj[0x0c], 0);
        assert_eq!(obj[0x10], 0);
        assert_eq!(w(&obj, 0x24), 0);
        assert_eq!(*calls.borrow(), vec![(0, 0x33, 0x22, 0), (0, 0x11, 16, 3)]);

        // a5 overrides g_5c3930; width byte is (v+1) & 0xfe.
        let mk = |a5: u32, g: u32| {
            r617ff_56a940(
                1,
                2,
                3,
                a5,
                4,
                5,
                g,
                |o| *o = [0; 0x38],
                |_| 0,
                |_, _, _, _| 0,
            )
        };
        // byte +0x1c is v10 itself; only the second 56AE10 call gets the even width.
        assert_eq!(mk(7, 16)[0x1c], 7);
        assert_eq!(mk(8, 16)[0x1c], 8);
        assert_eq!(mk(16, 16)[0x1c], 16);
        assert_eq!(mk(1, 16)[0x1c], 1);
        assert_eq!(mk(0, 16)[0x1c], 16);
        assert_eq!(mk(0, 0)[0x1c], 8); // both zero -> fallback 8
        let width_calls = RefCell::new(Vec::new());
        let o = r617ff_56a940(
            1,
            2,
            3,
            7,
            4,
            5,
            16,
            |o| *o = [0; 0x38],
            |_| 0,
            |a, b, c, d| {
                width_calls.borrow_mut().push((a, b, c, d));
                0
            },
        );
        assert_eq!(o[0x1c], 7);
        assert_eq!(*width_calls.borrow(), vec![(0, 3, 2, 0), (0, 1, 8, 3)]);
    }

    #[test]
    fn r617ff_463db0_fills_first_free_of_ten_dump_table_slots() {
        assert_eq!(R617FF_463DB0_INIT_TABLE, [[0u32; 3]; 10]);
        let mut table = R617FF_463DB0_INIT_TABLE;
        assert_eq!(r617ff_463db0(&mut table, 0x1111, 0x2222), 0);
        assert_eq!(table[0], [1, 0x1111, 0x2222]);
        assert_eq!(r617ff_463db0(&mut table, 0x3333, 0x4444), 0);
        assert_eq!(table[1], [1, 0x3333, 0x4444]);
        for i in 2..10 {
            assert_eq!(r617ff_463db0(&mut table, i as u32, i as u32 + 100), 0);
            assert_eq!(table[i], [1, i as u32, i as u32 + 100]);
        }
        let before = table;
        assert_eq!(r617ff_463db0(&mut table, 0xDEAD, 0xBEEF), -1);
        assert_eq!(table, before);

        // Occupied status skips the slot even when the payload dwords are 0.
        let mut sparse = [[0u32; 3]; 10];
        sparse[0] = [5, 0, 0];
        sparse[1] = [0, 0x7, 0];
        assert_eq!(r617ff_463db0(&mut sparse, 0x99, 0x88), 0);
        assert_eq!(sparse[1], [1, 0x99, 0x88]);
        assert_eq!(sparse[0], [5, 0, 0]);
    }

    #[test]
    fn r617ff_48ab00_classifies_with_4917c0_record_halves_and_15_offsets() {
        let q20 = R617FF_48AB00_REC0[6] as i32; // 0x00640000
        let q22 = R617FF_48AB00_REC0[7] as i32; // 0x00020064
        assert_eq!(q20 >> 16, 100);
        assert_eq!(q22 >> 16, 2);
        assert_eq!(R617FF_48AB00_W60, [30047, 0, 42291, 61024]);

        let call0 = |word60: u16, f0: i32, a2: i32, a3: i32, f1: i32, f2: i32, f3: i32| -> i32 {
            r617ff_48ab00(a2, a3, word60, || (q20, q22), || f1, || f2, || f3)
        };
        // 488bb0 + 100 compared with a2.
        assert_eq!(call0(30047, 0, 99, 1000, 0, 0, 0), 0);
        // 488c00 + 2 + 15 compared with a3.
        assert_eq!(call0(30047, 0, 100, 16, 0, 0, 0), 1);
        assert_eq!(call0(30047, 0, 100, 17, 0, 0, 0), 3);
        // 488c40 + 2 - 15 compared with a3; reachable when f3 > f2 + 30.
        assert_eq!(call0(30047, 0, 100, 20, 0, 0, 40), 2);
        assert_eq!(call0(30047, 0, 100, 27, 0, 0, 40), 3);
        assert_eq!(call0(30047, 0, 100, 1000, 0, 5, 0), 3);
        assert_eq!(call0(30047, 0, 100, 16, 0, 5, 0), 1);

        // word[a1+0x60] == 1 short-circuits after 4917C0.
        let first = Cell::new(false);
        let ret = r617ff_48ab00(
            0,
            0,
            1,
            || {
                first.set(true);
                (q20, q22)
            },
            || panic!("word60==1 -> no 488bb0"),
            || panic!("word60==1 -> no 488c00"),
            || panic!("word60==1 -> no 488c40"),
        );
        assert_eq!(ret, 0);
        assert!(first.get());
    }

    #[test]
    fn r617ff_401bf0_early_exit_on_dump_zero_5b0_and_node_update() {
        assert_eq!(R617FF_401BF0_F5B0, [0; 4]);
        assert_eq!(R617FF_401BF0_F5B4[0], 0x005C_B860);
        assert_eq!(R617FF_401BF0_F5B4[1], 0x005C_B7F8);
        let mut node = R617ff401bf0Node::default();
        let ret = r617ff_401bf0(
            0x1234_5678,
            0,
            Some(&mut node),
            12.6,
            || panic!("5b0==0 -> no 401aa0"),
            |_| panic!("5b0==0 -> no round"),
            || panic!("5b0==0 -> no 401b90"),
        );
        assert_eq!(ret, 0x1234_5678);
        assert_eq!(node, R617ff401bf0Node::default());
        // null node -> same early return.
        assert_eq!(
            r617ff_401bf0(7, 1, None, 0.0, || panic!(), |_| panic!(), || panic!()),
            7
        );

        let called = Cell::new(0u32);
        let mut node = R617ff401bf0Node {
            f00: 9,
            f18: 0,
            f28: 0,
            f3c: 0,
            f64: 8,
        };
        let ret = r617ff_401bf0(
            0x1111,
            0x2222,
            Some(&mut node),
            12.6,
            || called.set(called.get() + 1),
            |x| {
                assert_eq!(x, 12.6);
                x.round_ties_even() as i32
            },
            || {
                called.set(called.get() + 10);
                0xABCD
            },
        );
        assert_eq!(ret, 0xABCD);
        assert_eq!(called.get(), 11);
        assert_eq!(
            node,
            R617ff401bf0Node {
                f00: 0,
                f18: 13,
                f28: 1,
                f3c: 0,
                f64: 0
            }
        );

        // Existing larger f18 wins; rounding is ties-to-even.
        let mut node = R617ff401bf0Node {
            f00: 1,
            f18: 20,
            f28: 5,
            f3c: 0,
            f64: 2,
        };
        let ret = r617ff_401bf0(
            1,
            1,
            Some(&mut node),
            -2.5,
            || {},
            |x| x.round_ties_even() as i32,
            || 42,
        );
        assert_eq!(ret, 42);
        assert_eq!(node.f28, 6);
        assert_eq!(node.f18, 20);
        assert_eq!(node.f00, 0);
        assert_eq!(node.f64, 0);

        // v5[0x3c] != 0: only 401aa0 and 401b90 run.
        let mut node = R617ff401bf0Node {
            f00: 3,
            f18: 4,
            f28: 5,
            f3c: 1,
            f64: 6,
        };
        let ret = r617ff_401bf0(
            1,
            1,
            Some(&mut node),
            7.7,
            || {},
            |_| panic!("f3c!=0 -> no round"),
            || 77,
        );
        assert_eq!(ret, 77);
        assert_eq!(
            node,
            R617ff401bf0Node {
                f00: 3,
                f18: 4,
                f28: 5,
                f3c: 1,
                f64: 6
            }
        );
    }

    #[test]
    fn r617ff_4a6b20_measures_title_minus_ellipsis_and_widest_entry() {
        assert_eq!(R617FF_4A6B20_FMT, "%s...");
        assert_eq!(R617FF_4A6B20_CR_SHOW, "Cr_show");
        assert_eq!(R617FF_4A6B20_BUT4, "but4");
        assert_eq!(R617FF_4A6B20_BUT5, "but5");
        assert_eq!(R617FF_4A6B20_ID_235, 0x235);
        assert_eq!(R617FF_4A6B20_FINAL_ADD, 45);

        let log = RefCell::new(Vec::<String>::new());
        let mut obj = R617ff4a6b20Obj {
            f28: 0x000A_0000,
            f2a: 0,
            f6c: 2,
            f74: 0x77,
        };
        let ret = r617ff_4a6b20(
            0xDEAD_BEEF,
            &mut obj,
            |id| {
                log.borrow_mut().push(format!("name {id:#x}"));
                R617FF_4A6B20_CR_SHOW.to_string()
            },
            |s| {
                log.borrow_mut().push(format!("measure {s}"));
                s.len() as i32
            },
            |h, i| {
                log.borrow_mut().push(format!("entry {h:#x} {i}"));
                if i == 0 {
                    R617FF_4A6B20_BUT4.to_string()
                } else {
                    R617FF_4A6B20_BUT5.to_string()
                }
            },
        );
        assert_eq!(ret, 0xDEAD_BEEF);
        assert_eq!(obj.f2a, 55); // 10 + 45
        assert_eq!(
            *log.borrow(),
            vec![
                "name 0x235",
                "measure Cr_show...",
                "entry 0x77 0",
                "measure but4",
                "entry 0x77 1",
                "measure but5"
            ]
        );

        // f28 >> 16 == 0 -> widest entry (4) replaces the title width.
        let mut obj = R617ff4a6b20Obj {
            f28: 0,
            f2a: 0x1234,
            f6c: 2,
            f74: 0x44,
        };
        let ret = r617ff_4a6b20(
            9,
            &mut obj,
            |_| "Cr_show".to_string(),
            |s| s.len() as i32,
            |_, i| {
                if i == 0 {
                    "but4".to_string()
                } else {
                    "but5".to_string()
                }
            },
        );
        assert_eq!(ret, 9);
        assert_eq!(obj.f2a, 49);
        let mut obj = R617ff4a6b20Obj {
            f28: 0x0005_0000,
            f2a: 0,
            f6c: 0,
            f74: 0,
        };
        r617ff_4a6b20(
            1,
            &mut obj,
            |_| "x".to_string(),
            |s| s.len() as i32,
            |_, _| panic!("no entries"),
        );
        assert_eq!(obj.f2a, 49); // 1 + 3 + 45
    }

    #[test]
    fn r617ff_4ce480_reset_globals_and_forwards_arguments() {
        assert_eq!(R617FF_4CE480_7C3DC0, [4; 7]);
        assert_eq!(R617FF_4CE480_7C3DB8, [2; 7]);
        assert_eq!(R617FF_4CE480_7C3CAC, [1; 7]);
        assert_eq!(R617FF_4CE480_853A98[5], 640);
        assert_eq!(R617FF_4CE480_853A98[0], 3840);
        assert_eq!(R617FF_4CE480_7C4BEC, [0; 7]);
        assert_eq!(R617FF_4CE480_7C3D6C, [1; 7]);

        let mut g = R617ff4ce480Globals {
            g_7c3ca8: R617FF_4CE480_7C3CA8[0],
            g_7c3cac: R617FF_4CE480_7C3CAC[0],
            g_7c3d6c: R617FF_4CE480_7C3D6C[0],
            g_7c3dc0: R617FF_4CE480_7C3DC0[0],
            g_7c3db8: R617FF_4CE480_7C3DB8[0],
            g_7c3d78: R617FF_4CE480_7C3D78[0],
            g_7c3d7c: R617FF_4CE480_7C3D7C[0],
            g_7c3d70: R617FF_4CE480_7C3D70[0],
            g_7c3d74: R617FF_4CE480_7C3D74[0],
            g_853a98: R617FF_4CE480_853A98[0],
            g_7c4bec: R617FF_4CE480_7C4BEC[0],
        };
        let a520 = RefCell::new(Vec::new());
        let a870 = RefCell::new(Vec::new());
        r617ff_4ce480(
            &mut g,
            |x| {
                a520.borrow_mut().push(x);
                0
            },
            |a, b| a870.borrow_mut().push((a, b)),
        );
        assert_eq!(*a520.borrow(), vec![0, 0, 2]);
        assert_eq!(*a870.borrow(), vec![(0, 0)]);
        assert_eq!(g.g_7c3ca8, 1);
        assert_eq!(g.g_7c3cac, 1);
        assert_eq!(g.g_7c3dc0, 4);
        assert_eq!(g.g_7c3db8, 2);
        assert_eq!(g.g_7c3d6c, 0);
        assert_eq!(g.g_7c3d78, 0);
        assert_eq!(g.g_7c3d7c, 0);
        assert_eq!(g.g_7c3d70, 1);
        assert_eq!(g.g_7c3d74, 0);

        // rax/rdx inputs: r1=5, r2=7, r3=9 -> ecx=1^7=6, ebx=5^7=2.
        let mut g = R617ff4ce480Globals {
            g_853a98: 100, // < 512 -> r3=9 is passed through
            g_7c4bec: 1,   // -> eax=1
            ..Default::default()
        };
        let a520 = RefCell::new(Vec::new());
        let mut it = [5u32, 7, 9].into_iter();
        let a870 = RefCell::new(Vec::new());
        r617ff_4ce480(
            &mut g,
            |x| {
                a520.borrow_mut().push(x);
                it.next().unwrap()
            },
            |a, b| a870.borrow_mut().push((a, b)),
        );
        assert_eq!(*a520.borrow(), vec![0, 5, 2]);
        assert_eq!(*a870.borrow(), vec![(1, 9)]);
        assert_eq!(g.g_7c3d6c, 9);
        assert_eq!(g.g_7c3d78, 9);
        assert_eq!(g.g_7c3d7c, 9);
        assert_eq!(g.g_7c3d70, 6);
        assert_eq!(g.g_7c3d74, 2);
    }

    #[test]
    fn r617ff_52a120_inserts_pair_and_shifts_with_dump_entries() {
        assert_eq!(R617FF_52A120_OBJ0_COUNT, [5, 6, 6, 6, 6, 6, 6]);
        assert_eq!(R617FF_52A120_PF_ENTRIES[5], [0xc27, 0x624e898]);
        let mut entries = [[0i32; 2]; 8];
        for (i, e) in R617FF_52A120_PF_ENTRIES.iter().enumerate() {
            entries[i] = [e[0] as i32, e[1] as i32];
        }
        let mut count = R617FF_52A120_OBJ0_COUNT[0];
        r617ff_52a120(&mut entries, &mut count, 0xb48);
        assert_eq!(count, 6);
        assert_eq!(
            &entries[..6],
            &[
                [0xa6a, 0x62530a8],
                [0xad9, 0x62578b8],
                [0xb48, 0x624e898],
                [0xb48, 0x625c0c8],
                [0xbb8, 0x6245878],
                [0xc27, 0x624a088],
            ]
        );
        // Greater key appends and takes the value of the old first-free slot.
        r617ff_52a120(&mut entries, &mut count, 0x2000);
        assert_eq!(count, 7);
        assert_eq!(entries[6], [0x2000, 0]);
        assert_eq!(entries[5], [0xc27, 0x624a088]);

        // Smaller than all entries shifts everything right.
        let mut entries = [[10, 1], [20, 2], [30, 3], [0, 0]];
        let mut count = 3u32;
        r617ff_52a120(&mut entries, &mut count, 5);
        assert_eq!(count, 4);
        assert_eq!(entries, [[5, 0], [10, 1], [20, 2], [30, 3]]);
    }

    #[test]
    fn r617ff_41ac70_clears_flag_only_for_abs_distance_201_to_299() {
        assert_eq!(R617FF_41AC70_7C4CF0, [0; 7]);
        assert_eq!(R617FF_41AC70_PLAYER_5A9, [0; 4]);
        assert_eq!(R617FF_41AC70_PLAYER_5A8, [0x10000; 4]);
        assert_eq!(R617FF_41AC70_PLAYER_D4, [363, 364, 359, 364]);
        assert_eq!(R617FF_41AC70_PLAYER_208, [347, 364, 340, 349]);

        // Dump state: byte +0x5A9 = 0 -> early return of a1, no calls.
        let mut flag = 0u8;
        let ret = r617ff_41ac70(0x1234, &mut flag, 0x10000, 363, 347, 0, |_, _| {
            panic!("flag clear -> no 4e9d20")
        });
        assert_eq!(ret, 0x1234);
        assert_eq!(flag, 0);

        // Flag set, dword_7C4CF0 == (5A8 & 0x200) -> single call with +0x208.
        let calls = RefCell::new(Vec::new());
        for (ret_val, expect_clear, expect_ret) in [
            (-250, true, 0x1234),
            (250, true, 0x1234),
            (-201, true, 0x1234),
            (200, false, 200),
            (300, false, 300),
            (-199, false, 199),
            (0, false, 0),
        ] {
            let mut flag = 0x10u8;
            let ret = r617ff_41ac70(0x1234, &mut flag, 0x10000, 363, 347, 0, |h, d| {
                calls.borrow_mut().push((h, d));
                ret_val
            });
            assert_eq!(ret, expect_ret);
            if expect_clear {
                assert_eq!(flag, 0);
            } else {
                assert_eq!(flag, 0x10);
            }
            assert_eq!(calls.borrow_mut().pop(), Some((363, 347)));
        }

        // Mismatching 7C4CF0 -> preliminary (-512) call whose eax feeds the next.
        let mut flag = 0x10u8;
        let calls = RefCell::new(Vec::new());
        let ret = r617ff_41ac70(0x55, &mut flag, 0x10000, 363, 347, 1, |h, d| {
            calls.borrow_mut().push((h, d));
            if d == -512 {
                77
            } else {
                250
            }
        });
        assert_eq!(ret, 0x55);
        assert_eq!(flag, 0);
        assert_eq!(*calls.borrow(), vec![(363, -512), (77, 347)]);
    }

    #[test]
    fn r617ff_442e50_copies_28_bytes_from_selected_source_or_dump_default() {
        assert_eq!(R617FF_442E50_661A0C, [0; 7]);
        assert_eq!(R617FF_442E50_661A14_ZERO, [0; 7]);
        assert_eq!(R617FF_442E50_5BA268[0], 0x3f80_0000);
        assert_eq!(R617FF_442E50_5BA268[1], 0);
        assert_eq!(R617FF_442E50_7C4B40_HEAD, [10, 0, 1, 0]);
        assert_eq!(R617FF_442E50_7C4B94_HEAD, [0, 0, 1, 0]);

        let log = RefCell::new(Vec::<String>::new());
        let ret = r617ff_442e50(
            0xAA,
            0,
            &R617FF_442E50_5BA268,
            |a| {
                log.borrow_mut().push(format!("4734f0 {a:#x}"));
                0
            },
            |_| panic!("4734f0==0 -> no 472920"),
            |_, _| panic!("v4==0 -> no 53d630"),
        );
        assert_eq!(ret, (R617FF_442E50_5BA268, 28));
        assert_eq!(*log.borrow(), vec!["4734f0 0xaa"]);

        log.borrow_mut().clear();
        let ret = r617ff_442e50(
            0xBB,
            0x007C_4B94,
            &R617FF_442E50_5BA268,
            |a| {
                log.borrow_mut().push(format!("4734f0 {a:#x}"));
                1
            },
            |a| {
                log.borrow_mut().push(format!("472920 {a:#x}"));
                0x77
            },
            |flag, v4| {
                log.borrow_mut().push(format!("53d630 {flag} {v4:#x}"));
                Some([7; 7])
            },
        );
        assert_eq!(ret, ([7u32; 7], 28));
        assert_eq!(
            *log.borrow(),
            vec!["4734f0 0xbb", "472920 0xbb", "53d630 1 0x77"]
        );

        let ret = r617ff_442e50(
            0xCC,
            0x007C_4B40,
            &R617FF_442E50_5BA268,
            |_| 1,
            |_| 0x99,
            |flag, v4| {
                assert_eq!((flag, v4), (0, 0x99));
                None
            },
        );
        assert_eq!(ret, (R617FF_442E50_5BA268, 28));
    }

    #[test]
    fn r617ff_465f20_formats_buffers_and_uses_682520_dispatch() {
        assert_eq!(R617FF_465F20_682520, [0; 7]);
        assert_eq!(R617FF_465F20_FMT_MAIN, "%s: %s");
        assert_eq!(R617FF_465F20_FERRARI, "ferrari");
        let mut b1 = Vec::new();
        let mut b2 = Vec::new();
        let log = RefCell::new(Vec::<String>::new());
        let ret = r617ff_465f20(
            0,
            || 12.5,
            |f| {
                log.borrow_mut().push(format!("49f820 {f}"));
                "12.5".to_string()
            },
            |id| {
                log.borrow_mut().push(format!("530080 {id:#x}"));
                match id {
                    0x4d => "ferrari".to_string(),
                    0x15b => "Abarth".to_string(),
                    _ => "?".to_string(),
                }
            },
            |_, _| panic!("g!=2 -> no 473580"),
            |_, _| panic!("g!=2 -> no 547580"),
            &mut b1,
            &mut b2,
        );
        assert_eq!(ret, 6);
        assert_eq!(b1, b"ferrari: 12.5\0");
        assert_eq!(b2, b"Abarth\0");
        assert_eq!(
            *log.borrow(),
            vec!["49f820 12.5", "530080 0x4d", "530080 0x15b"]
        );

        // g == 2 and stricmp("ferrari", returned) == 0 -> id 0x2d.
        let mut b1 = Vec::new();
        let mut b2 = Vec::new();
        let ids = RefCell::new(Vec::new());
        let ret = r617ff_465f20(
            2,
            || 1.0,
            |_| "1.0".to_string(),
            |id| {
                ids.borrow_mut().push(id);
                match id {
                    0x4d => "ferrari".to_string(),
                    0x2d => "F50".to_string(),
                    0x15d => "Other".to_string(),
                    _ => "?".to_string(),
                }
            },
            |obj, idx| {
                assert_eq!((obj, idx), (0x007C_4B40, 0));
                "FERRARI".to_string()
            },
            |a, b| if a.eq_ignore_ascii_case(b) { 0 } else { 1 },
            &mut b1,
            &mut b2,
        );
        assert_eq!(ret, 3);
        assert_eq!(b1, b"ferrari: 1.0\0");
        assert_eq!(b2, b"F50\0");
        assert_eq!(*ids.borrow(), vec![0x4d, 0x2d]);

        // g == 2 but the string differs -> 682520 + 0x15b = 0x15d.
        let mut b1 = Vec::new();
        let mut b2 = Vec::new();
        let ids = RefCell::new(Vec::new());
        let ret = r617ff_465f20(
            2,
            || 1.0,
            |_| "1.0".to_string(),
            |id| {
                ids.borrow_mut().push(id);
                match id {
                    0x4d => "ferrari".to_string(),
                    0x2d => "F50".to_string(),
                    0x15d => "Other".to_string(),
                    _ => "?".to_string(),
                }
            },
            |_, _| "Lotus".to_string(),
            |a, b| if a.eq_ignore_ascii_case(b) { 0 } else { 1 },
            &mut b1,
            &mut b2,
        );
        assert_eq!(ret, 5);
        assert_eq!(b2, b"Other\0");
        assert_eq!(*ids.borrow(), vec![0x4d, 0x15d]);
    }

    #[test]
    fn r617ff_469940_min_of_four_plus8_floats_against_dumped_9_and_6() {
        assert_eq!(f64::from_bits(R617FF_469940_THRESH_HI_BITS), 9.0);
        assert_eq!(f64::from_bits(R617FF_469940_THRESH_LO_BITS), 6.0);
        assert_eq!(r617ff_469940(10.0, 10.0, 10.0, 10.0), 0);
        assert_eq!(r617ff_469940(9.0, 10.0, 10.0, 10.0), 1);
        assert_eq!(r617ff_469940(10.0, 10.0, 10.0, 9.0), 1);
        assert_eq!(r617ff_469940(10.0, 6.0, 10.0, 10.0), 2);
        assert_eq!(r617ff_469940(10.0, 10.0, 6.0, 10.0), 2);
        assert_eq!(r617ff_469940(10.0, 10.0, 10.0, 6.0001), 1);
        assert_eq!(r617ff_469940(6.0, 7.0, 8.0, 9.0), 2);
        assert_eq!(r617ff_469940(7.0, 6.5, 8.0, 9.0), 1);
        assert_eq!(r617ff_469940(8.0, 8.0, 9.5, 10.0), 1);
        // Unordered comparisons take the same branches as fcomp/jbe.
        assert_eq!(r617ff_469940(f32::NAN, 10.0, 10.0, 10.0), 0);
        assert_eq!(r617ff_469940(f32::NAN, f32::NAN, f32::NAN, f32::NAN), 2);
    }

    #[test]
    fn r617ff_4979c0_gates_on_dump_zeros_and_dispatches_three_branches() {
        assert_eq!(R617FF_4979C0_7C4BEC, [0; 7]);
        assert_eq!(R617FF_4979C0_826518, [0; 7]);
        assert_eq!(R617FF_4979C0_82650E, [0; 7]);
        assert_eq!(R617FF_4979C0_82650C, [1; 7]);
        assert_eq!(R617FF_4979C0_82651C, [0; 7]);
        assert_eq!(R617FF_4979C0_7C4D40, [0; 7]);

        let dump_state = || R617ff4979c0Globals {
            g_7c4bec: 0,
            g_826518: 0,
            w_82650e: 0,
            w_82650c: 1,
            g_82651c: 0,
            g_7c4d40: 0,
        };
        let mut g = dump_state();
        let ret = r617ff_4979c0(
            &mut g,
            0x1234,
            |_, _, _| panic!("gate closed"),
            |_, _, _| panic!("gate closed"),
            || panic!("gate closed"),
        );
        assert_eq!(ret, 0x1234);
        for (g_7c4bec, g_826518, w_82650e) in [(1, 1, 0), (2, 0, 0), (2, 1, 1)] {
            let mut g = dump_state();
            g.g_7c4bec = g_7c4bec;
            g.g_826518 = g_826518;
            g.w_82650e = w_82650e;
            let ret = r617ff_4979c0(
                &mut g,
                5,
                |_, _, _| panic!("gate closed"),
                |_, _, _| panic!("gate closed"),
                || panic!("gate closed"),
            );
            assert_eq!(ret, 5);
        }

        // Branch word_82650C != 0: 4FBF90(0x3c,0x21,0) then optional 517360.
        let log = RefCell::new(Vec::new());
        let mut g = dump_state();
        g.g_7c4bec = 2;
        g.g_826518 = 1;
        g.g_82651c = 2;
        let ret = r617ff_4979c0(
            &mut g,
            0,
            |a, b, c| {
                log.borrow_mut()
                    .push(format!("4fbf90 {a:#x} {b:#x} {c:#x}"));
                0x55
            },
            |a, b, c| {
                log.borrow_mut()
                    .push(format!("517360 {a:#x} {b:#x} {c:#x}"));
                0x66
            },
            || panic!("no 4fbae0"),
        );
        assert_eq!(ret, 0x66);
        assert_eq!(
            *log.borrow(),
            vec!["4fbf90 0x3c 0x21 0x0", "517360 0x17 0x0 0x0"]
        );
        let mut g = dump_state();
        g.g_7c4bec = 2;
        g.g_826518 = 1;
        let ret = r617ff_4979c0(
            &mut g,
            0,
            |_, _, _| 0x55,
            |_, _, _| panic!("82651c!=2 -> no 517360"),
            || panic!("no 4fbae0"),
        );
        assert_eq!(ret, 0x55);

        // Branch word_82650C == 0 and 82651C == 2: set 82650E = 1, call 517360.
        let mut g = dump_state();
        g.g_7c4bec = 2;
        g.g_826518 = 1;
        g.w_82650c = 0;
        g.g_82651c = 2;
        let ret = r617ff_4979c0(
            &mut g,
            0,
            |_, _, _| panic!("no 4fbf90"),
            |a, b, c| {
                assert_eq!((a, b, c), (0x17, 0, 0));
                0x66
            },
            || panic!("no 4fbae0"),
        );
        assert_eq!(ret, 0x66);
        assert_eq!(g.w_82650e, 1);

        // Branch word_82650C == 0 and 82651C != 2: save/restore 7C4D40.
        let called = Cell::new(false);
        let mut g = dump_state();
        g.g_7c4bec = 2;
        g.g_826518 = 1;
        g.w_82650c = 0;
        g.g_7c4d40 = 0x1234;
        let ret = r617ff_4979c0(
            &mut g,
            0,
            |_, _, _| panic!("no 4fbf90"),
            |_, _, _| panic!("no 517360"),
            || called.set(true),
        );
        assert_eq!(ret, 0x1234);
        assert_eq!(g.g_7c4d40, 0x1234);
        assert!(called.get());
    }
}
