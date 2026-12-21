//! Round 616 Batch EY -- dump-numeric alignment of 14 functions (97-105 B).
//!
//! Evidence: every code byte, direct `call rel32` target, immediate and dump
//! global quoted below comes from the seven sparse read-only dumps
//! (`pairfinal`, `gstatecheck`, `gstatecheck2`, `inputlive`, `inputlive2`,
//! `dialog`, `pause`) read through `tools/research/dump_align_kit.py`
//! (ranges sidecars; never indexed by VA).  All 14 bodies are byte-identical in
//! 7/7 dumps (`kit.code_pin(ea, size)`).

#![allow(dead_code)]

/// Dump order used by every `R616EY_*` per-dump array.
pub const R616EY_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R616EY_NAMES: [&str; 14] = [
    "sub_45D610",
    "sub_47DC20",
    "sub_52F4F0",
    "sub_497AC0",
    "sub_52A260",
    "sub_5617A4",
    "sub_42E4A0",
    "sub_4896D0",
    "sub_56B8C0",
    "sub_41E6F0",
    "sub_46E960",
    "sub_489740",
    "sub_4F3D60",
    "sub_4514A0",
];

pub const R616EY_EAS: [u32; 14] = [
    0x0045_D610,
    0x0047_DC20,
    0x0052_F4F0,
    0x0049_7AC0,
    0x0052_A260,
    0x0056_17A4,
    0x0042_E4A0,
    0x0048_96D0,
    0x0056_B8C0,
    0x0041_E6F0,
    0x0046_E960,
    0x0048_9740,
    0x004F_3D60,
    0x0045_14A0,
];

pub const R616EY_SIZES: [u16; 14] = [
    97, 97, 97, 98, 98, 98, 100, 100, 100, 101, 101, 103, 103, 105,
];

pub const R616EY_SHA256: [&str; 14] = [
    "9860297558e8d5c843e02328219e9ddd3eae9fa822ffd494280fae30d0344a66",
    "6e53a7d08cfe2d2dfb1520877d9482cb31ebaea6bb649541f8f0eca051199117",
    "a9cf1909f0a6ffc3a75c66ccde8c9e6ba2c370b0d32b105174260889b7ba69e2",
    "c1c2fb89bb1ae0abaf5e2cf35dab07cf855cb95b5dcbea76ff955d896fab194f",
    "3bceb042241b0c52919edbe7170f924f9610db7db4692e468921daece79c9091",
    "9816728ac5fa672c914c150c1d5edfd840cc6555310ca31b1abe2ed24ebecb35",
    "9c3f45b5d64f57b40a5570469f2f6ed72b741f89cbe516896d23ed9b124e892a",
    "af5ef60b88c0234e15b5debab2abd50d24c44d963ebbd3a8fb2582828eeb25cc",
    "e9019d06baf2aa922ba8dbc5d1743655aa00a75ded2dc553bccb016666f5b374",
    "ac4fbb74ea2f284d83bfd4de0d4fdd0434998eb20a0894caa5143c1830e2ff05",
    "4308811560f42fc4d50766c450b0777207b3ec0e44883c71ca8322030e393b5b",
    "2537fa2f07247c83c52db5f7e8661aca7251c77516e3fbbc8e0edcda91e554fb",
    "32716d80bf3713af51e30c7fa637e4e4887b39ca9cc561f0b76a0ab5a0699f71",
    "949f9a882ad53e5e17082ddad855a4277ccf1c569ddfc1c1c599f3002659a754",
];

pub const R616EY_FNV64: [u64; 14] = [
    0x20F0_227F_752E_AEEF,
    0xEF4C_9C16_6DA0_BD0D,
    0x6F81_7917_72B4_6FC6,
    0x8EFD_D0F8_79F7_1C11,
    0x150D_FB07_FA71_C24F,
    0xF160_553D_3B39_F554,
    0xF5AD_B0F9_B08F_5434,
    0x63F8_DFDD_E459_F904,
    0x6F15_CE7D_A280_CA17,
    0x6164_A77E_DEC2_A4FA,
    0xE703_EBD9_CA87_6C4B,
    0x65E6_52B8_AB86_64D1,
    0xCBCD_78CD_6637_3AAE,
    0x5A73_FF5C_5818_ADC2,
];

/// Direct `call rel32` sites: (offset inside the dumped body, target EA).
pub const R616EY_DIRECT_CALLS: [&[(u8, u32)]; 14] = [
    &[(34, 0x0045_C960), (87, 0x0045_B4C0)],
    &[],
    &[(44, 0x0055_24E0), (69, 0x0054_5B30)],
    &[
        (15, 0x0053_0080),
        (30, 0x0053_0080),
        (45, 0x0053_0080),
        (86, 0x0048_1A00),
    ],
    &[(13, 0x0052_E0F0), (74, 0x0052_E200), (82, 0x0052_E380)],
    &[(19, 0x0057_893C)],
    &[
        (9, 0x0054_A5F0),
        (14, 0x0042_0470),
        (21, 0x0054_AFF0),
        (49, 0x0054_A5F0),
        (65, 0x0042_E750),
        (90, 0x0041_F4C0),
    ],
    &[(24, 0x0048_84E0), (68, 0x0054_5B30)],
    &[],
    &[],
    &[],
    &[(21, 0x0048_84E0), (65, 0x0054_5B30), (73, 0x0053_0080)],
    &[(53, 0x0043_95F0), (82, 0x004F_3C90)],
    &[(41, 0x0045_1060), (69, 0x0045_23D0), (88, 0x0045_1380)],
];

// ===========================================================================
// 0x0045D610 -- 97 B: up to 33 probes, then commit with flt_681460.
// ===========================================================================

pub const R616EY_45D610_THRESHOLD: u32 = 0x0068_1460;
/// Dump f32 at 0x681460 is +0.0 in all seven dumps.
pub const R616EY_45D610_THRESHOLD_BITS: u32 = 0x0000_0000;

/// `sub_45D610` @ 0x0045D610 (eax=a1, edx=a2).
///
/// Calls `sub_45C960(a1, a2)` at most 33 times (`i = 32..=-1`); any nonzero
/// result sets the flag and continues, zero breaks.  If the flag was ever set,
/// calls `sub_45B4C0(a1, a2, &flt_681460)`.  No return value.
pub fn r616ey_45d610(
    a1: u32,
    a2: u32,
    mut step_45c960: impl FnMut(u32, u32) -> i32,
    mut commit_45b4c0: impl FnMut(u32, u32, u32),
) {
    let mut flag = false;
    for _ in 0..33 {
        if step_45c960(a1, a2) == 0 {
            break;
        }
        flag = true;
    }
    if flag {
        commit_45b4c0(a1, a2, R616EY_45D610_THRESHOLD);
    }
}

// ===========================================================================
// 0x0047DC20 -- 97 B: reset the 0x68C8xx state block, return 5.
// ===========================================================================

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R616ey47dc20State {
    pub g_68c840: i32,
    pub g_68c83c: i32,
    pub g_68c84c: i32,
    pub g_68c854: i32,
    pub g_68c82c: i32,
    pub g_68c838: i32,
    pub g_68c848: i32,
    pub g_68c850: i32,
    pub g_68c860: i32,
}

/// `sub_47DC20` @ 0x0047DC20 (eax=a1).
///
/// When `a1 != 0` clears `dword_68C840` and `dword_68C83C`.  Always writes
/// `68C84C=0`, `68C854=0`, `68C82C=0`, `68C838=1`, `68C848=5`, `68C850=1`,
/// `68C860=-1`, then returns 5.
pub fn r616ey_47dc20(a1: i32, state: &mut R616ey47dc20State) -> i32 {
    if a1 != 0 {
        state.g_68c840 = 0;
        state.g_68c83c = 0;
    }
    state.g_68c84c = 0;
    state.g_68c854 = 0;
    state.g_68c82c = 0;
    state.g_68c838 = 1;
    state.g_68c848 = 5;
    state.g_68c850 = 1;
    state.g_68c860 = -1;
    5
}

// ===========================================================================
// 0x0052F4F0 -- 97 B: temporary 0x5C3998=16, free two globals, restore.
// ===========================================================================

/// `sub_52F4F0` @ 0x0052F4F0 (no arguments).
///
/// Saves `dword_5C3998` and sets it to 16.  If `dword_89A33C != 0`, calls
/// `sub_5524E0(that value)` and clears it.  If `dword_89A340 != 0`, calls
/// `sub_545B30(that value)` and clears it.  Restores `dword_5C3998` and returns
/// the old value.
pub fn r616ey_52f4f0(
    g_5c3998: &mut u32,
    g_89a33c: &mut u32,
    g_89a340: &mut u32,
    mut call_5524e0: impl FnMut(u32),
    mut call_545b30: impl FnMut(u32),
) -> u32 {
    let old = *g_5c3998;
    *g_5c3998 = 16;
    if *g_89a33c != 0 {
        call_5524e0(*g_89a33c);
        *g_89a33c = 0;
    }
    if *g_89a340 != 0 {
        call_545b30(*g_89a340);
        *g_89a340 = 0;
    }
    *g_5c3998 = old;
    old
}

// ===========================================================================
// 0x00497AC0 -- 98 B: allocate three ids and register a callback record.
// ===========================================================================

pub const R616EY_497AC0_IDS: [u32; 2] = [0x32E, 0x2FD];
pub const R616EY_497AC0_CALLBACK: u32 = 0x0049_7A60;

/// `sub_497AC0` @ 0x00497AC0 (eax=a1).
///
/// `dword_72AE0C = sub_530080(a1)`, `dword_72AE04 = sub_530080(0x32E)`,
/// `dword_72AE08 = sub_530080(0x2FD)`, then returns
/// `sub_481A00(1, &72AE0C, &72AE04, 2, 0, 1, 0, sub_497A60)`.
pub fn r616ey_497ac0(
    a1: u32,
    mut alloc_530080: impl FnMut(u32) -> u32,
    mut register_481a00: impl FnMut([u32; 8]) -> i32,
) -> i32 {
    let _g_72ae0c = alloc_530080(a1);
    let _g_72ae04 = alloc_530080(R616EY_497AC0_IDS[0]);
    let _g_72ae08 = alloc_530080(R616EY_497AC0_IDS[1]);
    register_481a00([
        1,
        0x0072_AE0C,
        0x0072_AE04,
        2,
        0,
        1,
        0,
        R616EY_497AC0_CALLBACK,
    ])
}

// ===========================================================================
// 0x0052A260 -- 98 B: scan stream records for one of three magic values.
// ===========================================================================

pub const R616EY_52A260_MAGICS: [u32; 3] = [0x6D44_414D, 0x6544_414D, 0x6B44_414D];

/// `sub_52A260` @ 0x0052A260 (eax=a1).
///
/// Loops: `p = sub_52E0F0(a1)`; if `p != 0` and `*p` is one of
/// `0x6D44414D` ("MADm"), `0x6544414D` ("MADe"), `0x6B44414D` ("MADk"),
/// returns `p`; otherwise `sub_52E200(a1, p)` releases it.  Continues while
/// `sub_52E380(a1) == 0`, otherwise returns null.
pub fn r616ey_52a260<N, R, E, M>(
    mut next_52e0f0: N,
    mut release_52e200: R,
    mut eof_52e380: E,
    mut magic_of: M,
) -> Option<u32>
where
    N: FnMut() -> Option<u32>,
    R: FnMut(u32),
    E: FnMut() -> bool,
    M: FnMut(u32) -> u32,
{
    loop {
        if let Some(p) = next_52e0f0() {
            if R616EY_52A260_MAGICS.contains(&magic_of(p)) {
                return Some(p);
            }
            release_52e200(p);
        }
        if !eof_52e380() {
            continue;
        }
        return None;
    }
}

// ===========================================================================
// 0x005617A4 -- 98 B: zero-padded lower-case hexadecimal formatter.
// ===========================================================================

pub const R616EY_5617A4_BASE: u32 = 16;
/// Dump bytes at 0x5C7A5C: `0123456789abcdef...`.
pub const R616EY_5617A4_ALPHABET: &[u8; 16] = b"0123456789abcdef";

/// `sub_5617A4` @ 0x005617A4 (eax=value, edx=buffer, ebx=width).
///
/// `itoa_(value, buffer, 16)` writes the lower-case hex digits (no leading
/// zeros).  The string is then right-aligned into `buffer[width-1]` and padded
/// on the left with `'0'` to exactly `width` characters; `buffer[width] = 0`.
/// Returns the `eax` left by the pad loop: `-1` for every valid caller width
/// (4 for a `u16`, 8 for a `u32`).
pub fn r616ey_5617a4(value: u32, buffer: &mut [u8], width: usize) -> i32 {
    assert!(buffer.len() > width);
    let mut digits = [0u8; 8];
    let mut n = value;
    let mut len = 0usize;
    loop {
        digits[len] = R616EY_5617A4_ALPHABET[(n % 16) as usize];
        len += 1;
        n /= 16;
        if n == 0 {
            break;
        }
    }
    for i in 0..len {
        buffer[i] = digits[len - 1 - i];
    }
    if width < len {
        buffer[width] = 0;
        return width as i32 - 1 - len as i32;
    }
    for i in 0..len {
        buffer[width - 1 - i] = buffer[len - 1 - i];
    }
    let mut pos = width as i32 - 1 - len as i32;
    while pos >= 0 {
        buffer[pos as usize] = b'0';
        pos -= 1;
    }
    buffer[width] = 0;
    pos
}

// ===========================================================================
// 0x0042E4A0 -- 100 B: initialise 128 slots, then two mode branches.
// ===========================================================================

/// `sub_42E4A0` @ 0x0042E4A0 (no arguments).
///
/// Calls `sub_54A5F0(0)`, `sub_420470()`, `sub_54AFF0()`, then
/// `sub_54A5F0(i)` for `i = 0..128` (eax at loop exit is 127).  If
/// `byte_5CF094 != 0`, `result = sub_42E750()`.  If `dword_5CEA70 == 3`,
/// `result = sub_41F4C0(100, dword_7C3CF0)`.  Returns `result`.
pub fn r616ey_42e4a0(
    byte_5cf094: u8,
    dword_5cea70: u32,
    dword_7c3cf0: u32,
    mut call_54a5f0: impl FnMut(u32),
    mut call_420470: impl FnMut(),
    mut call_54aff0: impl FnMut(),
    mut call_42e750: impl FnMut() -> i32,
    mut call_41f4c0: impl FnMut(u32, u32) -> i32,
) -> i32 {
    call_54a5f0(0);
    call_420470();
    call_54aff0();
    let mut result = 127;
    for i in 0..128 {
        call_54a5f0(i);
    }
    if byte_5cf094 != 0 {
        result = call_42e750();
    }
    if dword_5cea70 == 3 {
        result = call_41f4c0(100, dword_7c3cf0);
    }
    result
}

// ===========================================================================
// 0x004896D0 / 0x00489740 -- 100/103 B: linked-list node replace helpers.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R616ey4896Node {
    pub next: Option<usize>,
    pub field1: u32,
    pub field2: u32,
}

/// `sub_4884E0` @ 0x004884E0: walk `a2` links from `head` (null-safe).
pub fn r616ey_4884e0(head: Option<usize>, nodes: &[R616ey4896Node], a2: u32) -> Option<usize> {
    let mut cur = head?;
    let mut steps = 0u32;
    while steps != a2 {
        cur = nodes[cur].next?;
        steps += 1;
    }
    Some(cur)
}

/// `sub_4896D0` @ 0x004896D0 (eax=a1, edx=a2, ecx=a3, ebx=a4).
///
/// `node = sub_4884E0(a1, a2)`; null -> 0.  If `node[1] != 0 && node[2] != 0`
/// calls `sub_545B30(node[1])`.  Stores `node[1] = a4`, `node[2] = a3`,
/// returns 1.
pub fn r616ey_4896d0(
    head: Option<usize>,
    nodes: &mut [R616ey4896Node],
    a2: u32,
    a4: u32,
    a3: u32,
    mut free_545b30: impl FnMut(u32),
) -> u8 {
    let Some(idx) = r616ey_4884e0(head, nodes, a2) else {
        return 0;
    };
    if nodes[idx].field1 != 0 && nodes[idx].field2 != 0 {
        free_545b30(nodes[idx].field1);
    }
    nodes[idx].field1 = a4;
    nodes[idx].field2 = a3;
    1
}

/// `sub_489740` @ 0x00489740 (eax=a1, edx=a2, ebx=a3).
///
/// `node = sub_4884E0(a1, a2)`; null -> 0.  If `node[1] != 0 && node[2] != 0`
/// calls `sub_545B30(node[1])`.  Stores `node[1] = sub_530080(a3)`,
/// `node[2] = 0`, returns 1.
pub fn r616ey_489740(
    head: Option<usize>,
    nodes: &mut [R616ey4896Node],
    a2: u32,
    a3: u32,
    mut free_545b30: impl FnMut(u32),
    mut alloc_530080: impl FnMut(u32) -> u32,
) -> u8 {
    let Some(idx) = r616ey_4884e0(head, nodes, a2) else {
        return 0;
    };
    if nodes[idx].field1 != 0 && nodes[idx].field2 != 0 {
        free_545b30(nodes[idx].field1);
    }
    nodes[idx].field1 = alloc_530080(a3);
    nodes[idx].field2 = 0;
    1
}

// ===========================================================================
// 0x0056B8C0 -- 100 B: four high nibbles -> one u16 (in place of a 4B reader).
// ===========================================================================

/// `sub_56B8C0` @ 0x0056B8C0 (eax=src, edx=dst u16*, ebx=count).
///
/// For each of `count` entries takes the high nibble of four bytes and builds
/// `(b3 >> 4) << 12 | (b2 >> 4) << 8 | (b1 >> 4) << 4 | (b0 >> 4)`.  Returns the
/// advanced source pointer (`count * 4` bytes consumed); `count <= 0` returns
/// the original pointer without touching `dst`.
pub fn r616ey_56b8c0(src: &[u8], dst: &mut [u16], count: i32) -> usize {
    if count <= 0 {
        return 0;
    }
    let n = count as usize;
    for i in 0..n {
        let b = &src[4 * i..4 * i + 4];
        dst[i] = ((b[0] >> 4) as u16)
            | (((b[1] >> 4) as u16) << 4)
            | (((b[2] >> 4) as u16) << 8)
            | (((b[3] >> 4) as u16) << 12);
    }
    n * 4
}

// ===========================================================================
// 0x0041E6F0 -- 101 B: clear 256 records of stride 24.
// ===========================================================================

/// `sub_41E6F0` @ 0x0041E6F0 (no arguments).
///
/// For `i = 0..256`: `dword[0x5CD0BC + 24*i] = 0`,
/// `dword[0x5CD0C0 + 24*i] = -1`, `dword[0x5CD0C4 + 24*i] = 0`.
/// The other four dwords of each 28-byte-span record are untouched.  Returns
/// 255 (the last loop index).
pub fn r616ey_41e6f0(table: &mut [[u32; 7]; 256]) -> i32 {
    for rec in table.iter_mut() {
        rec[0] = 0;
        rec[1] = 0xFFFF_FFFF;
        rec[2] = 0;
    }
    255
}

// ===========================================================================
// 0x0046E960 -- 101 B: sign-extended i16 index -> vtable+0x1C, state flag.
// ===========================================================================

/// `sub_46E960` @ 0x0046E960 (eax=raw index).
///
/// `idx = (i16)raw`; if `idx < 0` returns `idx`.  Otherwise
/// `obj = dword_689488[idx]`, calls virtual method `[obj.vtable + 0x1C](obj, 1, 0)`;
/// sets `dword_6884CC[34*idx]` to 1 when the call returns 0, else 0; returns
/// `17 * idx`.
pub fn r616ey_46e960(
    raw: u32,
    mut object_689488: impl FnMut(i32) -> u32,
    mut invoke_vtable_1c: impl FnMut(u32, u32, u32) -> i32,
    states: &mut [[u32; 34]; 256],
) -> i32 {
    let idx = raw as i16 as i32;
    if idx < 0 {
        return idx;
    }
    let obj = object_689488(idx);
    let ret = invoke_vtable_1c(obj, 1, 0);
    states[idx as usize][0] = if ret == 0 { 1 } else { 0 };
    idx.wrapping_mul(17)
}

// ===========================================================================
// 0x004F3D60 -- 103 B: active-only transform copy plus angle.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R616ey4f3d60State {
    /// `byte [this + 4]`
    pub active: bool,
    /// `dword [this + 0xF8]`, index passed to sub_4395F0 / sub_4F3C90.
    pub src_id: u32,
    /// `dwords [this + 0xC8..0xD0]`
    pub out: [u32; 3],
    /// `dword [this + 0xD4]`
    pub angle: u32,
}

/// Dump `dword_65A9D0` = 1087 rows at 0x64F1A4 (stride 84); row 0 x/z bits.
pub const R616EY_4F3D60_COUNT: u32 = 1087;
pub const R616EY_4F3D60_ROW0_X_BITS: u32 = 0xBF66_E200;
pub const R616EY_4F3D60_ROW0_Z_BITS: u32 = 0x3FF3_C880;
/// Dump `dbl_59A485` = 1024.0.
pub const R616EY_4F3D60_SCALE: f64 = 1024.0;

/// `sub_4F3D60` @ 0x004F3D60 (eax=this).
///
/// If `byte[this+4] == 0` returns `this` unchanged (None in this model).
/// Otherwise calls `sub_4395F0(this+0xF8, this+0xA4, &out3)`, copies the three
/// dwords to `this+0xC8..0xD0`, then `this+0xD4 = sub_4F3C90(dword[this+0xF8])`
/// and returns that value.
pub fn r616ey_4f3d60(
    state: &mut R616ey4f3d60State,
    mut transform_4395f0: impl FnMut(u32) -> [u32; 3],
    mut angle_4f3c90: impl FnMut(u32) -> i32,
) -> Option<i32> {
    if !state.active {
        return None;
    }
    let src = state.src_id;
    state.out = transform_4395f0(src);
    let angle = angle_4f3c90(src);
    state.angle = angle as u32;
    Some(angle)
}

// ===========================================================================
// 0x004514A0 -- 105 B: three-stage setup / check / finalize.
// ===========================================================================

/// `sub_4514A0` @ 0x004514A0 (eax=a1, edx=a2).
///
/// `a2 < 1` -> 0.  Calls `sub_451060(&a1, &a2, local_buf, 0)`; zero -> 0.
/// Calls `sub_4523D0(local_buf)` (its return value is ignored).  Returns
/// `sub_451380(3, &a1, &a2, ecx)`, where `ecx` is the caller register value at
/// the final call (the body does not reload it after sub_4523D0).
pub fn r616ey_4514a0(
    a1: &mut u32,
    a2: &mut i32,
    ecx_at_final: u32,
    mut call_451060: impl FnMut(&mut u32, &mut i32) -> i32,
    mut call_4523d0: impl FnMut() -> i32,
    mut call_451380: impl FnMut(u32, &mut u32, &mut i32, u32) -> i32,
) -> i32 {
    if *a2 < 1 {
        return 0;
    }
    if call_451060(a1, a2) == 0 {
        return 0;
    }
    let _ignored = call_4523d0();
    call_451380(3, a1, a2, ecx_at_final)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r616ey_code_pins_and_call_table() {
        assert_eq!(R616EY_DUMPS.len(), 7);
        assert_eq!(R616EY_NAMES.len(), 14);
        assert_eq!(R616EY_EAS.len(), 14);
        assert_eq!(R616EY_SIZES.iter().map(|&s| s as u32).sum::<u32>(), 1398);
        assert_eq!(R616EY_SHA256.len(), 14);
        assert_eq!(R616EY_FNV64.len(), 14);
        assert_eq!(R616EY_DIRECT_CALLS.len(), 14);
        assert_eq!(
            R616EY_DIRECT_CALLS[0],
            &[(34, 0x0045_C960), (87, 0x0045_B4C0)][..]
        );
        assert_eq!(R616EY_DIRECT_CALLS[1].len(), 0);
        assert_eq!(
            R616EY_DIRECT_CALLS[13],
            &[(41, 0x0045_1060), (69, 0x0045_23D0), (88, 0x0045_1380)][..]
        );
        assert_eq!(R616EY_EAS[0], 0x0045_D610);
        assert_eq!(R616EY_EAS[13], 0x0045_14A0);
    }

    #[test]
    fn r616ey_45d610_step_gate_and_commit() {
        // All seven dumps: f32 0x681460 bits = 0x00000000 (+0.0).
        assert_eq!(R616EY_45D610_THRESHOLD_BITS, 0);
        let mut step_calls = 0;
        let mut commits = 0;
        r616ey_45d610(
            0x11,
            0x22,
            |_, _| {
                step_calls += 1;
                0
            },
            |_, _, _| commits += 1,
        );
        assert_eq!((step_calls, commits), (1, 0));

        let mut step_calls = 0;
        let mut committed = None;
        let mut seen = 0;
        r616ey_45d610(
            0x11,
            0x22,
            |_, _| {
                step_calls += 1;
                seen += 1;
                if seen < 2 {
                    1
                } else {
                    0
                }
            },
            |a, b, c| committed = Some((a, b, c)),
        );
        assert_eq!(step_calls, 2);
        assert_eq!(committed, Some((0x11, 0x22, 0x0068_1460)));

        let mut step_calls = 0;
        let mut commits = 0;
        r616ey_45d610(
            1,
            2,
            |_, _| {
                step_calls += 1;
                1
            },
            |_, _, _| commits += 1,
        );
        assert_eq!((step_calls, commits), (33, 1));
    }

    #[test]
    fn r616ey_47dc20_reset_state_and_return_5() {
        // All seven dumps: the nine 0x68C8xx fields are 0 before this reset.
        let mut s = R616ey47dc20State::default();
        assert_eq!(r616ey_47dc20(1, &mut s), 5);
        assert_eq!(
            s,
            R616ey47dc20State {
                g_68c840: 0,
                g_68c83c: 0,
                g_68c84c: 0,
                g_68c854: 0,
                g_68c82c: 0,
                g_68c838: 1,
                g_68c848: 5,
                g_68c850: 1,
                g_68c860: -1,
            }
        );

        let mut s = R616ey47dc20State {
            g_68c840: 7,
            g_68c83c: 8,
            g_68c84c: 9,
            g_68c854: 10,
            g_68c82c: 11,
            g_68c838: 0,
            g_68c848: 0,
            g_68c850: 0,
            g_68c860: 0,
        };
        assert_eq!(r616ey_47dc20(0, &mut s), 5);
        assert_eq!((s.g_68c840, s.g_68c83c), (7, 8));
        assert_eq!((s.g_68c84c, s.g_68c854, s.g_68c82c), (0, 0, 0));
        assert_eq!(
            (s.g_68c838, s.g_68c848, s.g_68c850, s.g_68c860),
            (1, 5, 1, -1)
        );
    }

    #[test]
    fn r616ey_52f4f0_restores_5c3998_and_frees_two_handles() {
        // pairfinal dump: 89A33C = 0x092D5F20, 89A340 = 0x092D6010, 5C3998 = 0.
        let mut g_5c3998 = 0u32;
        let mut a = 0x092D_5F20u32;
        let mut b = 0x092D_6010u32;
        let mut freed_a = Vec::new();
        let mut freed_b = Vec::new();
        let ret = r616ey_52f4f0(
            &mut g_5c3998,
            &mut a,
            &mut b,
            |x| freed_a.push(x),
            |x| freed_b.push(x),
        );
        assert_eq!(ret, 0);
        assert_eq!(freed_a, [0x092D_5F20]);
        assert_eq!(freed_b, [0x092D_6010]);
        assert_eq!((a, b, g_5c3998), (0, 0, 0));

        // dialog dump: both handles 0; old 5C3998 is restored.
        let mut g_5c3998 = 0x1234u32;
        let mut a = 0u32;
        let mut b = 0u32;
        let mut calls_a = 0;
        let mut calls_b = 0;
        let ret = r616ey_52f4f0(
            &mut g_5c3998,
            &mut a,
            &mut b,
            |_| calls_a += 1,
            |_| calls_b += 1,
        );
        assert_eq!((ret, calls_a, calls_b, g_5c3998), (0x1234, 0, 0, 0x1234));
    }

    #[test]
    fn r616ey_497ac0_allocates_three_ids_and_registers() {
        let mut ids = Vec::new();
        let mut reg = None;
        let ret = r616ey_497ac0(
            0x10E,
            |id| {
                ids.push(id);
                0x1000 + id
            },
            |args| {
                reg = Some(args);
                7
            },
        );
        assert_eq!(ids, [0x10E, 0x32E, 0x2FD]);
        assert_eq!(
            reg,
            Some([1, 0x0072_AE0C, 0x0072_AE04, 2, 0, 1, 0, 0x0049_7A60])
        );
        assert_eq!(ret, 7);
        // Caller 0x497b53/0x497b66/0x497bc6/0x497bff pass 0x10e/0x10f/0x333/0x331.
        assert_eq!((0x32E, 0x2FD), (814, 765));
        assert_eq!((0x10E, 0x10F, 0x333, 0x331), (270, 271, 819, 817));
    }

    #[test]
    fn r616ey_52a260_accepts_three_magics_and_releases_others() {
        assert_eq!(
            R616EY_52A260_MAGICS,
            [0x6D44_414D, 0x6544_414D, 0x6B44_414D]
        );
        assert_eq!(&R616EY_52A260_MAGICS[0].to_le_bytes(), b"MADm");
        assert_eq!(&R616EY_52A260_MAGICS[1].to_le_bytes(), b"MADe");
        assert_eq!(&R616EY_52A260_MAGICS[2].to_le_bytes(), b"MADk");

        for magic in R616EY_52A260_MAGICS {
            let mut it = [(0x2000u32, magic)].into_iter();
            let mut released = Vec::new();
            let mut eof_calls = 0;
            let got = r616ey_52a260(
                || it.next().map(|x| x.0),
                |p| released.push(p),
                || {
                    eof_calls += 1;
                    false
                },
                |_| magic,
            );
            assert_eq!(got, Some(0x2000));
            assert!(released.is_empty());
            assert_eq!(eof_calls, 0);
        }

        let mut it = [(0x1000u32, 0x1111u32), (0x2000u32, 0x6D44_414D)].into_iter();
        let mut released = Vec::new();
        let mut eof_calls = 0;
        let got = r616ey_52a260(
            || it.next().map(|x| x.0),
            |p| released.push(p),
            || {
                eof_calls += 1;
                false
            },
            |p| {
                if p == 0x2000 {
                    0x6D44_414D
                } else {
                    0x1111
                }
            },
        );
        assert_eq!(got, Some(0x2000));
        assert_eq!(released, [0x1000]);
        assert_eq!(eof_calls, 1);

        let mut eof_calls = 0;
        let got = r616ey_52a260(
            || None,
            |_| {},
            || {
                eof_calls += 1;
                eof_calls >= 2
            },
            |_| 0,
        );
        assert_eq!(got, None);
        assert_eq!(eof_calls, 2);
    }

    #[test]
    fn r616ey_5617a4_zero_padded_lower_hex() {
        // Dump bytes at 0x5C7A5C = "0123456789abcdef...".
        assert_eq!(R616EY_5617A4_ALPHABET, b"0123456789abcdef");
        let mut buf = [0xAAu8; 9];
        assert_eq!(r616ey_5617a4(0x1A2B, &mut buf, 4), -1);
        assert_eq!(&buf[..5], b"1a2b\0");
        let mut buf = [0xAAu8; 9];
        assert_eq!(r616ey_5617a4(0x1A2B, &mut buf, 8), -1);
        assert_eq!(&buf[..9], b"00001a2b\0");
        let mut buf = [0u8; 9];
        assert_eq!(r616ey_5617a4(0xDEAD_BEEF, &mut buf, 8), -1);
        assert_eq!(&buf[..9], b"deadbeef\0");
        let mut buf = [0u8; 5];
        assert_eq!(r616ey_5617a4(0, &mut buf, 4), -1);
        assert_eq!(&buf[..5], b"0000\0");

        // Caller 0x561e83 formats low16 in 4 hex digits, then ':' then 8 digits.
        let mut buf = [0u8; 14];
        assert_eq!(r616ey_5617a4(0x1234, &mut buf, 4), -1);
        buf[4] = b':';
        assert_eq!(r616ey_5617a4(0xDEAD_BEEF, &mut buf[5..], 8), -1);
        assert_eq!(&buf[..14], b"1234:deadbeef\0");
    }

    #[test]
    fn r616ey_42e4a0_init_loop_and_mode_branches() {
        let mut seq = Vec::new();
        let mut n420470 = 0;
        let mut n54aff0 = 0;
        let mut n42e750 = 0;
        let mut n41f4c0 = 0;
        // Dump values (pairfinal etc): byte_5CF094=1, dword_5CEA70=2, 7C3CF0=100.
        let ret = r616ey_42e4a0(
            1,
            2,
            100,
            |i| seq.push(i),
            || n420470 += 1,
            || n54aff0 += 1,
            || {
                n42e750 += 1;
                55
            },
            |a, b| {
                n41f4c0 += 1;
                (a + b) as i32
            },
        );
        assert_eq!(ret, 55);
        assert_eq!(seq.len(), 129);
        assert_eq!(&seq[..4], &[0, 0, 1, 2]);
        assert_eq!(*seq.last().unwrap(), 127);
        assert_eq!((n420470, n54aff0, n42e750, n41f4c0), (1, 1, 1, 0));

        // dialog dump: byte_5CF094=0, dword_5CEA70=1, 7C3CF0=97 -> return 127.
        let mut seq = Vec::new();
        let mut n42e750 = 0;
        let mut n41f4c0 = 0;
        let ret = r616ey_42e4a0(
            0,
            1,
            97,
            |i| seq.push(i),
            || {},
            || {},
            || {
                n42e750 += 1;
                55
            },
            |_, _| {
                n41f4c0 += 1;
                0
            },
        );
        assert_eq!(ret, 127);
        assert_eq!(seq.len(), 129);
        assert_eq!((n42e750, n41f4c0), (0, 0));

        let mut got = None;
        let ret = r616ey_42e4a0(
            1,
            3,
            97,
            |_| {},
            || {},
            || {},
            || 55,
            |a, b| {
                got = Some((a, b));
                99
            },
        );
        assert_eq!(ret, 99);
        assert_eq!(got, Some((100, 97)));
    }

    #[test]
    fn r616ey_4896d0_lookup_free_and_replace() {
        let nodes = [
            R616ey4896Node {
                next: Some(1),
                field1: 0xAA,
                field2: 0xBB,
            },
            R616ey4896Node {
                next: None,
                field1: 0,
                field2: 0xCC,
            },
        ];
        assert_eq!(r616ey_4884e0(Some(0), &nodes, 0), Some(0));
        assert_eq!(r616ey_4884e0(Some(0), &nodes, 1), Some(1));
        assert_eq!(r616ey_4884e0(Some(0), &nodes, 2), None);
        assert_eq!(r616ey_4884e0(None, &nodes, 0), None);

        let mut nodes = nodes;
        let mut freed = Vec::new();
        assert_eq!(
            r616ey_4896d0(Some(0), &mut nodes, 0, 0x1111, 0x2222, |x| freed.push(x)),
            1
        );
        assert_eq!(freed, [0xAA]);
        assert_eq!((nodes[0].field1, nodes[0].field2), (0x1111, 0x2222));

        // field1 == 0: the free branch is skipped.
        assert_eq!(
            r616ey_4896d0(Some(0), &mut nodes, 1, 0x3333, 0x4444, |x| freed.push(x)),
            1
        );
        assert_eq!(freed, [0xAA]);
        assert_eq!((nodes[1].field1, nodes[1].field2), (0x3333, 0x4444));

        assert_eq!(
            r616ey_4896d0(Some(0), &mut nodes, 2, 9, 9, |x| freed.push(x)),
            0
        );
        assert_eq!(
            r616ey_4896d0(None, &mut nodes, 0, 9, 9, |x| freed.push(x)),
            0
        );
    }

    #[test]
    fn r616ey_489740_reallocates_and_clears_second_field() {
        let mut nodes = [
            R616ey4896Node {
                next: Some(1),
                field1: 0xAA,
                field2: 0xBB,
            },
            R616ey4896Node {
                next: None,
                field1: 0,
                field2: 0xCC,
            },
        ];
        let mut freed = Vec::new();
        let mut allocs = Vec::new();
        // Caller 0x464ccb: edx=3, ebx=0x324 or 0x38f.
        assert_eq!(
            r616ey_489740(
                Some(0),
                &mut nodes,
                0,
                0x38F,
                |x| freed.push(x),
                |a| {
                    allocs.push(a);
                    0x5000
                },
            ),
            1
        );
        assert_eq!(freed, [0xAA]);
        assert_eq!(allocs, [0x38F]);
        assert_eq!((nodes[0].field1, nodes[0].field2), (0x5000, 0));

        // field1 == 0: free skipped; second field always zeroed.
        assert_eq!(
            r616ey_489740(
                Some(0),
                &mut nodes,
                1,
                0x324,
                |x| freed.push(x),
                |a| {
                    allocs.push(a);
                    0x6000
                },
            ),
            1
        );
        assert_eq!(freed, [0xAA]);
        assert_eq!(allocs, [0x38F, 0x324]);
        assert_eq!((nodes[1].field1, nodes[1].field2), (0x6000, 0));

        // Missing nodes return 0 and call neither callback.
        assert_eq!(
            r616ey_489740(
                Some(0),
                &mut nodes,
                2,
                9,
                |x| freed.push(x),
                |a| {
                    allocs.push(a);
                    0
                },
            ),
            0
        );
        assert_eq!(
            r616ey_489740(
                None,
                &mut nodes,
                0,
                9,
                |x| freed.push(x),
                |a| {
                    allocs.push(a);
                    0
                },
            ),
            0
        );
        assert_eq!(allocs.len(), 2);
        assert_eq!(freed.len(), 1);
    }

    #[test]
    fn r616ey_56b8c0_high_nibbles_to_u16() {
        // Dump code bytes at 0x45D610 = 53 55 89 E5 -> 0xE855.
        let src = [0x53u8, 0x55, 0x89, 0xE5, 0x0F, 0x1F, 0x2F, 0x3F];
        let mut dst = [0xFFFFu16; 2];
        assert_eq!(r616ey_56b8c0(&src, &mut dst, 2), 8);
        assert_eq!(dst, [0xE855, 0x3210]);
        let mut dst0 = [0xAAAAu16; 1];
        assert_eq!(r616ey_56b8c0(&src, &mut dst0, 0), 0);
        assert_eq!(dst0, [0xAAAA]);
        assert_eq!(r616ey_56b8c0(&src, &mut dst0, -1), 0);
        // Dump string 0x5C7A5C "0123" -> 0x3333.
        let mut d = [0u16; 1];
        assert_eq!(r616ey_56b8c0(b"0123", &mut d, 1), 4);
        assert_eq!(d, [0x3333]);
    }

    #[test]
    fn r616ey_41e6f0_initializes_256_records() {
        let mut table = [[0xA5A5_A5A5u32; 7]; 256];
        assert_eq!(r616ey_41e6f0(&mut table), 255);
        for rec in table.iter() {
            assert_eq!((rec[0], rec[1], rec[2]), (0, 0xFFFF_FFFF, 0));
            assert!(rec[3..].iter().all(|&x| x == 0xA5A5_A5A5));
        }
        // 256 records * 24 bytes = 0x1800; base 0x5CD0BC ends at 0x5CE8BC.
        assert_eq!(256 * 24, 0x1800);
        assert_eq!(0x5CD0BC + 0x1800, 0x5CE8BC);
    }

    #[test]
    fn r616ey_46e960_index_sign_and_vtable_state() {
        let mut states = [[0u32; 34]; 256];
        let mut obj_calls = Vec::new();
        let mut inv_calls = Vec::new();
        let ret = r616ey_46e960(
            0,
            |idx| {
                obj_calls.push(idx);
                0x1000
            },
            |obj, a, b| {
                inv_calls.push((obj, a, b));
                0
            },
            &mut states,
        );
        assert_eq!(ret, 0);
        assert_eq!(states[0][0], 1);
        assert_eq!(obj_calls, [0]);
        assert_eq!(inv_calls, [(0x1000, 1, 0)]);
        assert!(states[0][1..].iter().all(|&x| x == 0));

        let ret = r616ey_46e960(1, |_| 0x2000, |_, _, _| 5, &mut states);
        assert_eq!(ret, 17);
        assert_eq!(states[1][0], 0);

        let mut obj_calls = 0;
        let mut inv_calls = 0;
        let ret = r616ey_46e960(
            0xFFFF,
            |_| {
                obj_calls += 1;
                0
            },
            |_, _, _| {
                inv_calls += 1;
                0
            },
            &mut states,
        );
        assert_eq!(ret, -1);
        assert_eq!((obj_calls, inv_calls), (0, 0));

        // Only the low 16 bits are the index: 0x00010002 -> idx 2 -> 34.
        let ret = r616ey_46e960(
            0x0001_0002,
            |idx| {
                assert_eq!(idx, 2);
                0x3000
            },
            |_, _, _| 0,
            &mut states,
        );
        assert_eq!(ret, 34);
        assert_eq!(states[2][0], 1);
    }

    #[test]
    fn r616ey_4f3d60_active_copy_and_angle() {
        // Dump: dword_65A9D0=1087, 64F1A4 row0 x=-0.901885986328125, z=1.9045562744140625.
        assert_eq!(R616EY_4F3D60_COUNT, 1087);
        assert_eq!(R616EY_4F3D60_ROW0_X_BITS, 0xBF66_E200);
        assert_eq!(R616EY_4F3D60_ROW0_Z_BITS, 0x3FF3_C880);
        assert_eq!(
            f32::from_bits(R616EY_4F3D60_ROW0_X_BITS),
            -0.901885986328125
        );
        assert_eq!(
            f32::from_bits(R616EY_4F3D60_ROW0_Z_BITS),
            1.9045562744140625
        );
        assert_eq!(R616EY_4F3D60_SCALE, 1024.0);
        assert_eq!(R616EY_4F3D60_SCALE.to_bits(), 0x4090_0000_0000_0000);

        let mut s = R616ey4f3d60State {
            active: false,
            src_id: 7,
            out: [1, 2, 3],
            angle: 4,
        };
        let mut transform_calls = 0;
        let mut angle_calls = 0;
        assert_eq!(
            r616ey_4f3d60(
                &mut s,
                |_| {
                    transform_calls += 1;
                    [9, 9, 9]
                },
                |_| {
                    angle_calls += 1;
                    5
                },
            ),
            None
        );
        assert_eq!((transform_calls, angle_calls), (0, 0));
        assert_eq!(
            s,
            R616ey4f3d60State {
                active: false,
                src_id: 7,
                out: [1, 2, 3],
                angle: 4,
            }
        );

        let mut s = R616ey4f3d60State {
            active: true,
            src_id: 0xABC,
            out: [0; 3],
            angle: 0,
        };
        let mut src_seen = None;
        let ret = r616ey_4f3d60(
            &mut s,
            |src| {
                src_seen = Some(src);
                [11, 22, 33]
            },
            |src| {
                assert_eq!(src, 0xABC);
                -923
            },
        );
        assert_eq!(ret, Some(-923));
        assert_eq!(src_seen, Some(0xABC));
        assert_eq!(s.out, [11, 22, 33]);
        assert_eq!(s.angle, (-923i32) as u32);
        assert_eq!(s.angle, 0xFFFF_FC65);
    }

    #[test]
    fn r616ey_4514a0_arg_gate_and_three_stage_calls() {
        // All seven dumps: dword_7C4B80=1, dword_7C4CE0=1, 5B82F4=5B82F8=-1.
        let mut a1 = 1u32;
        let mut a2 = 1i32;
        let mut setup_calls = 0;
        let mut check_calls = 0;
        let mut final_args = None;
        let ret = r616ey_4514a0(
            &mut a1,
            &mut a2,
            0xDEAD,
            |x: &mut u32, y: &mut i32| {
                setup_calls += 1;
                *x = 5;
                *y = 2;
                1
            },
            || {
                check_calls += 1;
                0
            },
            |a, b, c, d| {
                final_args = Some((a, *b, *c, d));
                77
            },
        );
        assert_eq!(ret, 77);
        assert_eq!((setup_calls, check_calls), (1, 1));
        assert_eq!(final_args, Some((3, 5, 2, 0xDEAD)));

        // a2 < 1 gate.
        let mut a1 = 1u32;
        let mut a2 = 0i32;
        let mut setup_calls = 0;
        let mut check_calls = 0;
        let mut final_calls = 0;
        assert_eq!(
            r616ey_4514a0(
                &mut a1,
                &mut a2,
                0,
                |_: &mut u32, _: &mut i32| {
                    setup_calls += 1;
                    1
                },
                || {
                    check_calls += 1;
                    1
                },
                |_, _, _, _| {
                    final_calls += 1;
                    1
                },
            ),
            0
        );
        assert_eq!((setup_calls, check_calls, final_calls), (0, 0, 0));

        // Setup returning 0 short-circuits.
        let mut a1 = 1u32;
        let mut a2 = 1i32;
        let mut setup_calls = 0;
        let mut check_calls = 0;
        let mut final_calls = 0;
        assert_eq!(
            r616ey_4514a0(
                &mut a1,
                &mut a2,
                0,
                |_: &mut u32, _: &mut i32| {
                    setup_calls += 1;
                    0
                },
                || {
                    check_calls += 1;
                    1
                },
                |_, _, _, _| {
                    final_calls += 1;
                    1
                },
            ),
            0
        );
        assert_eq!((setup_calls, check_calls, final_calls), (1, 0, 0));

        // sub_4523D0 return value is ignored: final call still runs.
        let mut a1 = 1u32;
        let mut a2 = 1i32;
        let mut final_calls = 0;
        assert_eq!(
            r616ey_4514a0(
                &mut a1,
                &mut a2,
                0,
                |_: &mut u32, _: &mut i32| 1,
                || 0,
                |_, _, _, _| {
                    final_calls += 1;
                    42
                },
            ),
            42
        );
        assert_eq!(final_calls, 1);
    }
}
