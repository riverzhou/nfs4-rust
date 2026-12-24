//! Round 603 batch AH: dump-numeric alignment of eight analysis_only functions.
//!
//! Evidence = decompilation (`re/decompiled/all/<EA>_*.c`) plus instruction
//! bytes and globals read from seven sparse full-process dumps through each
//! dump's `*.full.bin.ranges.json` sidecar (never `mmap[VA]`):
//! pairfinal (tick 559), gstatecheck, gstatecheck2, inputlive, inputlive2,
//! R594-A dialog_snapshot (tick 0) and R595-C pause_snapshot (tick 470).
//!
//! | function | status | dump observation |
//! |---|---|---|
//! | 564868 | verified | 1-byte `xchg edx,eax` entry into 8-byte memcpy body |
//! | 5649F0 | verified | 1-byte `xchg edx,eax` entry into 4-byte memcpy body |
//! | 4E3610 | verified | R644 oracle: 12 ring vertices + 11 arena nodes; x87 PC=24 f32 + atan2 fade fix |
//! | 48F190 | partial | menu table 9/106 in 6 dumps, 47/1085 in dialog |
//! | 50C580 | verified (observed-state) | all 48 dumped racers fail every light gate; list2=0 -> returns a2 for any a1 |
//! | 53B610 | verified (observed-state) | all seven dumps return early with 8AF544=0 (8AF548=0) |
//! | 556A60 | verified (observed-state) | Round646 oracle: header modes incl. Negative v17=0x3FF, all six block paths, 16 tail calls |
//! | 52A5A0 | verified (observed-state) | Round646 oracle: slot flow, centers, 36 tile calls, 529FD0 center args |
//!
//! None of these pure functions is wired into engine behaviour.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]

include!("retail_dump_align603_ah_consts.rs");

pub const R603AH_DUMP_COUNT: usize = 7;

/// 64-bit FNV-1a, pinning the instruction bytes embedded below.
pub fn r603ah_fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

/// Pairfinal instruction bytes for target `i` (0..8, see `R603AH_TARGET_EAS`).
pub fn r603ah_target_code(i: usize) -> &'static [u8] {
    match i {
        0 => &R603AH_CODE_564868,
        1 => &R603AH_CODE_5649F0,
        2 => &R603AH_CODE_4E3610,
        3 => &R603AH_CODE_48F190,
        4 => &R603AH_CODE_50C580,
        5 => &R603AH_CODE_53B610,
        6 => &R603AH_CODE_556A60,
        7 => &R603AH_CODE_52A5A0,
        _ => &[],
    }
}

// ===========================================================================
// sub_564868 / sub_5649F0: one-byte register-swapped memcpy entry points.
//
// 0x00564868: `92` = xchg edx,eax; falls through into sub_564869
//             (8-byte aligned MMX memcpy: `push ecx; test eax,7; ...`).
// 0x005649F0: `92` = xchg edx,eax; falls through into sub_5649F1
//             (4-byte aligned memcpy: `push ecx; test eax,3; ...`).
// Entry ABI: src in eax, dst in edx, count in ebx; after the swap
// dst is in eax (the `result` of the decompiled body) and src in edx.
// ===========================================================================

/// The only instruction of 0x00564868 / 0x005649F0: `xchg edx,eax`.
/// Returns (new_eax, new_edx) = (old_edx, old_eax).
pub fn r603ah_swap_eax_edx(eax: u32, edx: u32) -> (u32, u32) {
    (edx, eax)
}

/// Semantics of the body entered at 0x00564869: copy `count` bytes
/// src -> dst (count in ebx, dst in eax, src in edx) and return the number
/// of bytes copied (the real routine returns the advanced dst pointer).
pub fn r603ah_564868_copy(dst: &mut [u8], src: &[u8], count: usize) -> usize {
    let n = count.min(dst.len()).min(src.len());
    dst[..n].copy_from_slice(&src[..n]);
    n
}

/// Semantics of the body entered at 0x005649F1 (4-byte-aligned variant).
pub fn r603ah_5649f0_copy(dst: &mut [u8], src: &[u8], count: usize) -> usize {
    let n = count.min(dst.len()).min(src.len());
    dst[..n].copy_from_slice(&src[..n]);
    n
}

/// 0x00564869 tests `eax & 7` (8-byte alignment) before its MMX loop.
pub fn r603ah_564868_uses_eight_byte_alignment(dst_addr: usize) -> bool {
    dst_addr & 7 == 0
}

/// 0x005649F1 tests `eax & 3` (4-byte alignment) before its dword loop.
pub fn r603ah_5649f0_uses_four_byte_alignment(dst_addr: usize) -> bool {
    dst_addr & 3 == 0
}

// Count-scaling thunks reaching the two entries (all 8 bytes-identical in the
// seven dumps):
//   551AB0 sar ebx,1  -> jmp 564868     5519C0 sar ebx,1  -> jmp 5649F0
//   551AC0 add ebx,ebx-> jmp 564868     5519D0 add ebx,ebx-> jmp 5649F0
//   551AD0 lea ebx*4; sub ebx -> 3*count -> call 564868
//                                      5519E0 same 3*count -> call 5649F0
//   551AF0 shl ebx,2  -> jmp 564868     551A00 shl ebx,2  -> jmp 5649F0

pub fn r603ah_551ab0_count(n: i32) -> i32 {
    n >> 1
}
pub fn r603ah_551ac0_count(n: i32) -> i32 {
    n.wrapping_add(n)
}
pub fn r603ah_551ad0_count(n: i32) -> i32 {
    n.wrapping_mul(3)
}
pub fn r603ah_551af0_count(n: i32) -> i32 {
    n.wrapping_shl(2)
}
pub fn r603ah_5519c0_count(n: i32) -> i32 {
    n >> 1
}
pub fn r603ah_5519d0_count(n: i32) -> i32 {
    n.wrapping_add(n)
}
pub fn r603ah_5519e0_count(n: i32) -> i32 {
    n.wrapping_mul(3)
}
pub fn r603ah_551a00_count(n: i32) -> i32 {
    n.wrapping_shl(2)
}

// ===========================================================================
// sub_4E3610: sample ring for a light halo / glow quad fan.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R603ahViewport {
    pub xmin: f32,
    pub xmax: f32,
    pub ymin: f32,
    pub ymax: f32,
    pub inv_w_limit: f32,
    pub center_x: f32,
    pub center_y: f32,
}

pub fn r603ah_viewport(i: usize) -> R603ahViewport {
    let v = R603AH_4E3610_VIEWPORT[i];
    R603ahViewport {
        xmin: v[0],
        xmax: v[1],
        ymin: v[2],
        ymax: v[3],
        inv_w_limit: v[4],
        center_x: v[5],
        center_y: v[6],
    }
}

/// The game runs its x87 code with the control word `word_821560 = 0x007F`
/// (all 7 dumps, `0x821564 = 0x037F` is the saved extended-precision word).
/// Code at `0x4F8151..0x4F816C` clears the precision bits, so every x87
/// operation below rounds to **f32**; Round644 re-ran the dump body in
/// Unicorn and 2/12 projected vertices differ by 1 ULP from the old f64 model.
pub const R603AH_4E3610_X87_CW_ACTIVE: [u16; 7] = [0x007F; 7];
pub const R603AH_4E3610_X87_CW_SAVED: [u16; 7] = [0x037F; 7];
/// dbl_5A9E78 = 1/(2*pi) = 0.159154958 (the atan2 result is in turns).
pub const R603AH_4E3610_ATAN2_SCALE_BITS: u64 = 0x3FC4_5F30_8DCD_99B8;

/// 0x4E3610: after the distance gate `0 < dist <= 100` (dist is the length of
/// a1[2..4]-a2..a4), sample segments = clamp(trunc((1 - dist*0.01)*12), 3, 12).
/// flt_599FFF = 0.01 (bits 0x3C23D70A), flt_59A003 = 12.0 (bits 0x41400000).
/// Round644: the products/adds are x87 f32 (PC=24) not f64.
pub fn r603ah_4e3610_sample_count(distance: f32) -> i32 {
    let falloff = f32::from_bits(R603AH_4E3610_CONST_BITS[2]);
    let count = f32::from_bits(R603AH_4E3610_CONST_BITS[3]);
    let value = (1.0_f32 - distance * falloff) * count;
    (value as i32).clamp(3, 12)
}

/// 0x4E3610 Round644 correction: the value clamped into `[0.05, 1.0]` is
/// **not** `a9 * 5.0`.  The code calls `sub_547250(a9, a7)` whose x87 FPATAN
/// returns `atan2(a9, a7) * dbl_5A9E78` (turns), then `fmul flt_59A007`
/// (5.0) and stores the f32.  Decompiled C lost the call result.
pub fn r603ah_4e3610_fade(a7: f32, a9: f32) -> f32 {
    let scale = f64::from_bits(R603AH_4E3610_ATAN2_SCALE_BITS);
    let raw = (f64::from(a9).atan2(f64::from(a7)) * scale * 5.0) as f32;
    raw.clamp(f32::from_bits(R603AH_4E3610_CONST_BITS[5]), 1.0)
}

/// 0x4E3610: when `1 - v85 < v63`, v69 = 1 - (v63 - (1 - v85)) / v85;
/// otherwise the colour is not faded (1.0). Round644: every x87 op rounds
/// to f32 (word_821560 = 0x7F), stored in [ebp-0x16] as a float.
pub fn r603ah_4e3610_alpha_scale(v85: f32, v63: f32) -> f32 {
    if 1.0_f32 - v85 < v63 {
        1.0_f32 - (v63 - (1.0_f32 - v85)) * (1.0_f32 / v85)
    } else {
        1.0
    }
}

/// 0x4E3610: colour fade; each ARGB channel byte is `(int)(byte * v69)` in x87
/// (f32 product, `_CHP` round-to-zero) and truncated to 8 bits
/// (a6 stays ARGB: alpha=byte3, r=byte2, g=byte1, b=byte0).
pub fn r603ah_4e3610_scale_argb(a6: u32, v69: f32) -> u32 {
    let ch = |shift: u32| -> u32 {
        let b = ((a6 >> shift) & 0xFF) as f32;
        ((b * v69) as i32 as u8) as u32
    };
    ch(0) | (ch(8) << 8) | (ch(16) << 16) | (ch(24) << 24)
}

/// 0x4E3610: vertex clip byte. The original compares the *integer bit
/// patterns* of the f32 screen x/y and 1/z: negative values compare < 0 and
/// positive values compare as unsigned-ordered ints, so this is equivalent to
/// the numeric comparisons below (equality at a bound is NOT clipped).
pub fn r603ah_4e3610_clip_mask(x: f32, y: f32, inv_w: f32, vp: &R603ahViewport) -> u8 {
    let w = inv_w.to_bits() as i32;
    if w < 0 || w >= vp.inv_w_limit.to_bits() as i32 {
        return 16;
    }
    let mut flags = 0u8;
    let yi = y.to_bits() as i32;
    if yi < 0 || yi < vp.ymin.to_bits() as i32 {
        flags = 8;
    } else if yi > vp.ymax.to_bits() as i32 {
        flags = 4;
    }
    let xi = x.to_bits() as i32;
    if xi < 0 || xi < vp.xmin.to_bits() as i32 {
        flags |= 1;
    } else if xi > vp.xmax.to_bits() as i32 {
        flags |= 2;
    }
    flags
}

/// 0x4E3610 projection write:
///   v26 = sx*inv_w; v27 = sy*inv_w*y;
///   out.x = v26*x + center_x; out.y = v27 + center_y.
/// (sx=flt_5B0950, sy=flt_5B0954 from the dump, then *1/z).
/// Round644: x87 PC=24 (`word_821560=0x007F` in 7/7 dumps) so this is the
/// f32 operation sequence, not f64-then-round.  The difference is 1 ULP on
/// 2 of the 12 oracle vertices below.
pub fn r603ah_4e3610_project(
    x: f32,
    y: f32,
    inv_w: f32,
    vp: &R603ahViewport,
    sx: f32,
    sy: f32,
) -> (f32, f32) {
    let v26 = sx * inv_w;
    let v27 = (sy * inv_w) * y;
    (v26 * x + vp.center_x, v27 + vp.center_y)
}

// ===========================================================================
// sub_48F190: menu (.mnu) loader / bookkeeping.
// ===========================================================================

/// 0x48F190: search existing menu names with stricmp; hit -> return 1.
pub fn r603ah_48f190_find_existing(names: &[&str], needle: &str) -> Option<usize> {
    names.iter().position(|n| n.eq_ignore_ascii_case(needle))
}

/// 0x48F190: the descriptor at 0x68C870+48*i stores item start index
/// (word, from dword_7166B4+1) at +0x18 and the name pointer at +0x14.
pub fn r603ah_48f190_menu_start(previous_item_count: u16) -> u16 {
    previous_item_count.wrapping_add(1)
}

/// 0x48F190: a header line `[...]` bumps item count and stores the menu index i
/// into the low word of the new item's type dword at 0x68DB34+280*i+4.
pub fn r603ah_48f190_header_type_eq_menu_index(type_word: u16, menu_index: usize) -> bool {
    type_word as usize == menu_index
}

// ===========================================================================
// sub_50C580: showroom-car light colour accumulation.
// ===========================================================================

#[derive(Clone, Copy, Debug)]
pub struct R603ahRacerLightGate {
    pub enabled_byte4: u8,
    pub flags504: u8,
    pub is_self: bool,
    pub u1772: u32,
    pub u1892: u32,
    pub u1524: u32,
    pub u1644: u32,
}

/// 0x50C580 first block: skip if byte[+4]==0, self, bit 0x20 of byte[+504]
/// clear, or either [ +1772 ] / [ +1892 ] is zero.
pub fn r603ah_50c580_primary_gate(g: &R603ahRacerLightGate) -> bool {
    g.enabled_byte4 != 0 && !g.is_self && (g.flags504 & 0x20) != 0 && g.u1772 != 0 && g.u1892 != 0
}

/// 0x50C580 LABEL_17 fallback block: requires both +1524 and +1644 nonzero.
pub fn r603ah_50c580_secondary_gate(g: &R603ahRacerLightGate) -> bool {
    g.u1524 != 0 && g.u1644 != 0
}

/// 0x50C580: weight = 1.0 - distance / upper (v26; upper=v25+1880).
pub fn r603ah_50c580_weight(distance: f32, upper: f32) -> f64 {
    1.0 - f64::from(distance) / f64::from(upper)
}

/// 0x50C580 tail: if hits==0 return a2 unchanged. Else per-channel average
/// (truncating integer division), add to the base byte and clamp to 0..=255,
/// alpha forced to 0xFF. `sums` order is [R, G, B].
pub fn r603ah_50c580_blend(base_argb: u32, sums: [i32; 3], hits: u32) -> u32 {
    if hits == 0 {
        return base_argb;
    }
    let avg = [
        sums[0] / hits as i32,
        sums[1] / hits as i32,
        sums[2] / hits as i32,
    ];
    let add = |base: u32, a: i32| -> u32 {
        let v = base as i32 + a;
        v.clamp(0, 255) as u32
    };
    let r = add((base_argb >> 16) & 0xFF, avg[0]);
    let g = add((base_argb >> 8) & 0xFF, avg[1]);
    let b = add(base_argb & 0xFF, avg[2]);
    0xFF00_0000 | (r << 16) | (g << 8) | b
}

// ===========================================================================
// sub_53B610: online player info panel.
// ===========================================================================

/// 0x53B610: first gate `dword_8AF548 == 0` -> return dword_8AF544 directly
/// (result = a1 = dword_8AF544). `Some` means the early return was taken.
pub fn r603ah_53b610_early_return(v548: u32, v544: u32) -> Option<u32> {
    if v548 == 0 {
        Some(v544)
    } else {
        None
    }
}

/// 0x53B610 seconds -> (days, hours, minutes) using the four f32 constants and
/// the f64 1/60 constant at 0x5A98F0. Gate: seconds >= flt_5A98E0 (0.01).
pub fn r603ah_53b610_duration(seconds: f64) -> (i32, i32, i32) {
    let th = f32::from_bits(R603AH_53B610_CONST32_BITS[0]) as f64;
    if seconds < th {
        return (0, 0, 0);
    }
    let days = (seconds * f32::from_bits(R603AH_53B610_CONST32_BITS[1]) as f64) as i32;
    let hours = (seconds * f32::from_bits(R603AH_53B610_CONST32_BITS[2]) as f64) as i32;
    let minutes = ((seconds - hours as f64 * f32::from_bits(R603AH_53B610_CONST32_BITS[3]) as f64)
        * f64::from_bits(R603AH_53B610_CONST64_5A98F0)) as i32;
    (days, hours, minutes)
}

/// 0x53B610: both created-days and online-days accumulators become 99 when
/// the count exceeds 3560.
pub fn r603ah_53b610_cap_days(days: i32) -> i32 {
    if days > 3560 {
        99
    } else {
        days
    }
}

// ===========================================================================
// sub_556A60: MP3 intensity-stereo block offset update.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R603ah556a60Mode {
    /// dword_9EC2F0 == 0: v17 = 0, no sub_5567B0 call.
    ZeroHeader,
    /// (dword_9EC2EC & 0xC0000000) == 0: sub_5567B0(2), v17 = 0.
    ClearBits,
    /// dword_9EC2EC >= 0: v17 = HIBYTE(dword_9EC2EC), sub_5567B0(8).
    HighByte,
    /// dword_9EC2EC < 0 with high bits set: sub_5567B0(1); the code sets
    /// ECX=0x3FF before the call and 5567B0 preserves ECX, so v17=0x3FF
    /// (all six block flags set) at 0x556cd6.
    Negative,
}

/// 0x556A60 header dispatch. Returns the mode and, for HighByte, the flag
/// byte (v17).  ZeroHeader/ClearBits yield v17=0; Negative yields v17=0x3FF.
pub fn r603ah_556a60_mode(ec2f0: u32, ec2ec: u32) -> (R603ah556a60Mode, Option<u32>) {
    if ec2f0 == 0 {
        (R603ah556a60Mode::ZeroHeader, None)
    } else if ec2ec & 0xC000_0000 == 0 {
        (R603ah556a60Mode::ClearBits, None)
    } else if (ec2ec as i32) >= 0 {
        (R603ah556a60Mode::HighByte, Some((ec2ec >> 24) as u32))
    } else {
        (R603ah556a60Mode::Negative, Some(0x3FF))
    }
}

/// 0x556A60: argument passed to sub_5567B0 in each mode (0 = not called).
pub fn r603ah_556a60_sub_5567b0_arg(mode: R603ah556a60Mode) -> u32 {
    match mode {
        R603ah556a60Mode::ZeroHeader => 0,
        R603ah556a60Mode::ClearBits => 2,
        R603ah556a60Mode::HighByte => 8,
        R603ah556a60Mode::Negative => 1,
    }
}

/// 0x556A60: flag-bit -> plane buffer byte offset. Bits 1/2/4/8 choose the
/// four 16-byte colour blocks; bits 0x10/0x20 go to sub_556950 instead.
pub fn r603ah_556a60_block_offset(flag_bit: u32, half_width: i32) -> Option<i32> {
    match flag_bit {
        1 => Some(0),
        2 => Some(16),
        4 => Some(32 * half_width),
        8 => Some(32 * half_width + 16),
        _ => None,
    }
}

/// 0x556A60: base advance after the two sub_556810 reads:
/// `a1 + 4*half_width*v7 + 4*(v8>>1)`.
pub fn r603ah_556a60_base_shift(half_width: i32, v7: i32, v8: u32) -> i32 {
    4i32.wrapping_mul(half_width)
        .wrapping_mul(v7)
        .wrapping_add(4i32.wrapping_mul((v8 >> 1) as i32))
}

// ===========================================================================
// sub_52A5A0: showroom slide / animation loop.
// ===========================================================================

/// 0x52A5A0: 58-dword slot record at dword_8981C4 + 58*4*a1.
pub fn r603ah_52a5a0_slot_base(slot: usize) -> usize {
    0x0089_81C4 + 232 * slot
}

/// 0x52A5A0: if *slot != 0 -> sub_52ACF0() is called first.
pub fn r603ah_52a5a0_needs_cleanup(field0: u32) -> bool {
    field0 != 0
}

/// 0x52A5A0: body gate byte[+4] != 0 && dword_825D44 == 0.
pub fn r603ah_52a5a0_body_runs(byte4: u8, dword_825d44: u32) -> bool {
    byte4 != 0 && dword_825d44 == 0
}

/// 0x52A5A0: centre offset for the 96x96 slide. `half` is field5 != 0:
///   half: (screen.x/2 - w, screen.y/2 - h)
///   else: ((screen.x - w)/2, (screen.y - h)/2)
pub fn r603ah_52a5a0_center(screen: (i32, i32), size: (i32, i32), half: bool) -> (i32, i32) {
    if half {
        (screen.0 / 2 - size.0, screen.1 / 2 - size.1)
    } else {
        ((screen.0 - size.0) / 2, (screen.1 - size.1) / 2)
    }
}

/// 0x52A5A0 16.16 clock step: `frac += step; pos += frac >> 16;
/// *((u16*)&frac + 1) = 0` (the 0x52a942 store clears the high word, so frac
/// is the low 16 bits after the carry). Returns the new (pos, frac).
pub fn r603ah_52a5a0_step(pos: i32, frac: i32, step: i32) -> (i32, i32) {
    let full = frac.wrapping_add(step);
    let pos2 = pos.wrapping_add(full >> 16);
    (pos2, full & 0xFFFF)
}

/// 0x52A5A0: inner tile index `v25 = (j + width*i)/2`.
pub fn r603ah_52a5a0_tile_offset(j: i32, i: i32, width: i32) -> i32 {
    (j + width * i) / 2
}

/// 0x52A5A0: tile loop bounds `i < height; i += 16`, `j < width; j += 16`.
pub fn r603ah_52a5a0_tile_count(width: i32, height: i32) -> usize {
    if width <= 0 || height <= 0 {
        return 0;
    }
    let cols = (width + 15) / 16;
    let rows = (height + 15) / 16;
    (cols * rows) as usize
}

// Round646 dump-code observed-state oracle on all seven dumps: the dump's
// 0x556A60 body ran with a scratch buffer, ec2f0/ec2ec probe headers and
// recorders for 5567B0/556810/56F2D0/556840/56F147/556880/556950/56F480.
// 556880 and 556950 are stdcall (ret 4); the others have no stack args.
// Per-call 556810 returns were (0x15, 5, 0x40, 0x41, ...), half_width=96.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R646556a60HeaderProbe {
    pub name: &'static str,
    pub ec2f0: u32,
    pub ec2ec: u32,
    pub arg_5567b0: u32,
    pub flags: u32,
    pub n810: u32,
    pub nf2d0: u32,
    pub n840: u32,
    pub nf147: u32,
    pub n880: u32,
    pub n950: u32,
}
pub const R646_556A60_ORACLE_HEADERS: [R646556a60HeaderProbe; 13] = [
    R646556a60HeaderProbe {
        name: "zero_header",
        ec2f0: 0,
        ec2ec: 0x00000000,
        arg_5567b0: 0,
        flags: 0x0,
        n810: 0,
        nf2d0: 6,
        n840: 6,
        nf147: 0,
        n880: 0,
        n950: 0,
    },
    R646556a60HeaderProbe {
        name: "clear_bits",
        ec2f0: 1,
        ec2ec: 0x00000000,
        arg_5567b0: 2,
        flags: 0x0,
        n810: 0,
        nf2d0: 6,
        n840: 6,
        nf147: 0,
        n880: 0,
        n950: 0,
    },
    R646556a60HeaderProbe {
        name: "high_byte_bit0",
        ec2f0: 1,
        ec2ec: 0x41000000,
        arg_5567b0: 8,
        flags: 0x41,
        n810: 3,
        nf2d0: 5,
        n840: 5,
        nf147: 0,
        n880: 1,
        n950: 0,
    },
    R646556a60HeaderProbe {
        name: "high_byte_bit1",
        ec2f0: 1,
        ec2ec: 0x42000000,
        arg_5567b0: 8,
        flags: 0x42,
        n810: 3,
        nf2d0: 5,
        n840: 5,
        nf147: 0,
        n880: 1,
        n950: 0,
    },
    R646556a60HeaderProbe {
        name: "high_byte_bit2",
        ec2f0: 1,
        ec2ec: 0x44000000,
        arg_5567b0: 8,
        flags: 0x44,
        n810: 3,
        nf2d0: 5,
        n840: 5,
        nf147: 0,
        n880: 1,
        n950: 0,
    },
    R646556a60HeaderProbe {
        name: "high_byte_bit3",
        ec2f0: 1,
        ec2ec: 0x48000000,
        arg_5567b0: 8,
        flags: 0x48,
        n810: 3,
        nf2d0: 5,
        n840: 5,
        nf147: 0,
        n880: 1,
        n950: 0,
    },
    R646556a60HeaderProbe {
        name: "high_byte_bit4",
        ec2f0: 1,
        ec2ec: 0x50000000,
        arg_5567b0: 8,
        flags: 0x50,
        n810: 3,
        nf2d0: 5,
        n840: 5,
        nf147: 0,
        n880: 0,
        n950: 1,
    },
    R646556a60HeaderProbe {
        name: "high_byte_bit5",
        ec2f0: 1,
        ec2ec: 0x60000000,
        arg_5567b0: 8,
        flags: 0x60,
        n810: 3,
        nf2d0: 5,
        n840: 5,
        nf147: 0,
        n880: 0,
        n950: 1,
    },
    R646556a60HeaderProbe {
        name: "high_byte_all6",
        ec2f0: 1,
        ec2ec: 0x7f000000,
        arg_5567b0: 8,
        flags: 0x7f,
        n810: 8,
        nf2d0: 0,
        n840: 0,
        nf147: 0,
        n880: 4,
        n950: 2,
    },
    R646556a60HeaderProbe {
        name: "high_byte_0x40",
        ec2f0: 1,
        ec2ec: 0x40000000,
        arg_5567b0: 8,
        flags: 0x40,
        n810: 2,
        nf2d0: 6,
        n840: 6,
        nf147: 0,
        n880: 0,
        n950: 0,
    },
    R646556a60HeaderProbe {
        name: "negative_80000000",
        ec2f0: 1,
        ec2ec: 0x80000000,
        arg_5567b0: 1,
        flags: 0x3ff,
        n810: 8,
        nf2d0: 0,
        n840: 0,
        nf147: 0,
        n880: 4,
        n950: 2,
    },
    R646556a60HeaderProbe {
        name: "negative_80000001",
        ec2f0: 1,
        ec2ec: 0x80000001,
        arg_5567b0: 1,
        flags: 0x3ff,
        n810: 8,
        nf2d0: 0,
        n840: 0,
        nf147: 0,
        n880: 4,
        n950: 2,
    },
    R646556a60HeaderProbe {
        name: "negative_ffffffff",
        ec2f0: 1,
        ec2ec: 0xffffffff,
        arg_5567b0: 1,
        flags: 0x3ff,
        n810: 8,
        nf2d0: 0,
        n840: 0,
        nf147: 0,
        n880: 4,
        n950: 2,
    },
];
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R646556a60BlockCall {
    pub which: &'static str,
    pub base_off: u32,
    pub edx: u32,
    pub ecx: u32,
    pub ebx: u32,
    pub stack_arg: u32,
}
pub const R646_556A60_ORACLE_BLOCKS: [R646556a60BlockCall; 6] = [
    R646556a60BlockCall {
        which: "556880",
        base_off: 0x7a8,
        edx: 1,
        ecx: 0x9ebee8,
        ebx: 96,
        stack_arg: 0,
    },
    R646556a60BlockCall {
        which: "556880",
        base_off: 0x7b8,
        edx: 1,
        ecx: 0x9ebf08,
        ebx: 96,
        stack_arg: 1,
    },
    R646556a60BlockCall {
        which: "556880",
        base_off: 0x13a8,
        edx: 1,
        ecx: 0x9ec0e8,
        ebx: 96,
        stack_arg: 2,
    },
    R646556a60BlockCall {
        which: "556880",
        base_off: 0x13b8,
        edx: 1,
        ecx: 0x9ec108,
        ebx: 96,
        stack_arg: 3,
    },
    R646556a60BlockCall {
        which: "556950",
        base_off: 0x7a8,
        edx: 1,
        ecx: 0x9eabe8,
        ebx: 96,
        stack_arg: 4,
    },
    R646556a60BlockCall {
        which: "556950",
        base_off: 0x7a8,
        edx: 0,
        ecx: 0x9eace8,
        ebx: 96,
        stack_arg: 5,
    },
];
pub const R646_556A60_ORACLE_TAIL_EBX: [u32; 16] = [
    0x33445566, 0x334456e6, 0x33445866, 0x334459e6, 0x33445b66, 0x33445ce6, 0x33445e66, 0x33445fe6,
    0x33446166, 0x334462e6, 0x33446466, 0x334465e6, 0x33446766, 0x334468e6, 0x33446a66, 0x33446be6,
];
pub const R646_556A60_ORACLE_TAIL_EAX: [u32; 16] = [
    0x9ebee8, 0x9ebf28, 0x9ebf68, 0x9ebfa8, 0x9ebfe8, 0x9ec028, 0x9ec068, 0x9ec0a8, 0x9ec0e8,
    0x9ec128, 0x9ec168, 0x9ec1a8, 0x9ec1e8, 0x9ec228, 0x9ec268, 0x9ec2a8,
];
pub const R646_556A60_ORACLE_TAIL_EDX: [u32; 16] = [
    0x9eabe8, 0x9eabe8, 0x9eac08, 0x9eac08, 0x9eac28, 0x9eac28, 0x9eac48, 0x9eac48, 0x9eac68,
    0x9eac68, 0x9eac88, 0x9eac88, 0x9eaca8, 0x9eaca8, 0x9eacc8, 0x9eacc8,
];
pub const R646_556A60_ORACLE_TAIL_STRIDE: u32 = 384;
pub const R646_556A60_ORACLE_HALF_WIDTH: u32 = 96;
pub const R646_556A60_ORACLE_BASE_SHIFT: u32 = 1960;
pub const R646_556A60_ORACLE_V16: u32 = 1;
pub const R646_556A60_ORACLE_A2: u32 = 0x3344_5566;
pub const R646_556A60_ORACLE_A3: u32 = 192;
pub const R646_556A60_ORACLE_CLEAR_N810: u32 = 0;

// Round646 dump-code observed-state oracle on all seven dumps: 0x52A5A0 ran
// with the real slot-0 record at 0x8981C4 rewritten as synthetic state, a
// scratch sprite at 0x10039000 and stubs for every callee (52ACF0, 4FC9D0,
// 545990, 52D470 pop4, 52DAA0, 52D7B0 pop4, 52DB50, 52A260, 52A0E0, 4010E0,
// 529FD0 pop 0x14, 5569C0, 556A60, 52E200, 52A120, 52A1C0).  One loop
// iteration per case; the sprite is returned by the first 52A260 call and 0
// by the next, so the loop ends after one frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R64652a5a0Case {
    pub name: &'static str,
    pub slot0: u32,
    pub byte4: u8,
    pub gate_825d44: u32,
    pub half: u8,
    pub step: u32,
    pub width: u32,
    pub height: u32,
    pub magic: u32,
    pub ret: u32,
    pub n_cleanup: u32,
    pub n_556a60: u32,
    pub center_x: i32,
    pub center_y: i32,
    pub slot6_after: u32,
    pub slot7_after: u32,
    pub slot12_after: u32,
    pub edx_5569c0: u32,
}
pub const R646_52A5A0_ORACLE_CASES: [R64652a5a0Case; 9] = [
    R64652a5a0Case {
        name: "magic_6544_one_loop",
        slot0: 0,
        byte4: 1,
        gate_825d44: 0,
        half: 0,
        step: 0x10000,
        width: 96,
        height: 96,
        magic: 0x6544414d,
        ret: 1,
        n_cleanup: 0,
        n_556a60: 36,
        center_x: 272,
        center_y: 192,
        slot6_after: 1,
        slot7_after: 0,
        slot12_after: 26214,
        edx_5569c0: 1,
    },
    R64652a5a0Case {
        name: "magic_6b44_one_loop",
        slot0: 0,
        byte4: 1,
        gate_825d44: 0,
        half: 0,
        step: 0x10000,
        width: 96,
        height: 96,
        magic: 0x6b44414d,
        ret: 1,
        n_cleanup: 0,
        n_556a60: 36,
        center_x: 272,
        center_y: 192,
        slot6_after: 1,
        slot7_after: 0,
        slot12_after: 21845,
        edx_5569c0: 0,
    },
    R64652a5a0Case {
        name: "other_magic_one_loop",
        slot0: 0,
        byte4: 1,
        gate_825d44: 0,
        half: 0,
        step: 0x10000,
        width: 96,
        height: 96,
        magic: 0x12345678,
        ret: 1,
        n_cleanup: 0,
        n_556a60: 36,
        center_x: 272,
        center_y: 192,
        slot6_after: 1,
        slot7_after: 0,
        slot12_after: 21845,
        edx_5569c0: 1,
    },
    R64652a5a0Case {
        name: "cleanup_slot0",
        slot0: 1,
        byte4: 1,
        gate_825d44: 0,
        half: 0,
        step: 0x10000,
        width: 96,
        height: 96,
        magic: 0x6544414d,
        ret: 1,
        n_cleanup: 1,
        n_556a60: 36,
        center_x: 272,
        center_y: 192,
        slot6_after: 1,
        slot7_after: 0,
        slot12_after: 26214,
        edx_5569c0: 1,
    },
    R64652a5a0Case {
        name: "gate_825d44",
        slot0: 0,
        byte4: 1,
        gate_825d44: 1,
        half: 0,
        step: 0x10000,
        width: 96,
        height: 96,
        magic: 0x6544414d,
        ret: 1,
        n_cleanup: 0,
        n_556a60: 0,
        center_x: 0,
        center_y: 0,
        slot6_after: 305419896,
        slot7_after: 2271560481,
        slot12_after: 26214,
        edx_5569c0: 0,
    },
    R64652a5a0Case {
        name: "byte4_zero",
        slot0: 0,
        byte4: 0,
        gate_825d44: 0,
        half: 0,
        step: 0x10000,
        width: 96,
        height: 96,
        magic: 0x6544414d,
        ret: 1,
        n_cleanup: 0,
        n_556a60: 0,
        center_x: 0,
        center_y: 0,
        slot6_after: 305419896,
        slot7_after: 2271560481,
        slot12_after: 26214,
        edx_5569c0: 0,
    },
    R64652a5a0Case {
        name: "half_center",
        slot0: 0,
        byte4: 1,
        gate_825d44: 0,
        half: 1,
        step: 0x10000,
        width: 96,
        height: 96,
        magic: 0x6544414d,
        ret: 1,
        n_cleanup: 0,
        n_556a60: 36,
        center_x: 224,
        center_y: 144,
        slot6_after: 1,
        slot7_after: 0,
        slot12_after: 26214,
        edx_5569c0: 1,
    },
    R64652a5a0Case {
        name: "odd_step",
        slot0: 0,
        byte4: 1,
        gate_825d44: 0,
        half: 0,
        step: 0x18000,
        width: 96,
        height: 96,
        magic: 0x6544414d,
        ret: 1,
        n_cleanup: 0,
        n_556a60: 36,
        center_x: 272,
        center_y: 192,
        slot6_after: 1,
        slot7_after: 32768,
        slot12_after: 26214,
        edx_5569c0: 1,
    },
    R64652a5a0Case {
        name: "small_sprite",
        slot0: 0,
        byte4: 1,
        gate_825d44: 0,
        half: 0,
        step: 0x10000,
        width: 20,
        height: 20,
        magic: 0x6544414d,
        ret: 1,
        n_cleanup: 0,
        n_556a60: 4,
        center_x: 310,
        center_y: 230,
        slot6_after: 1,
        slot7_after: 0,
        slot12_after: 26214,
        edx_5569c0: 1,
    },
];
pub const R646_52A5A0_ORACLE_SLOT12: u32 = 0x6666;
pub const R646_52A5A0_ORACLE_V22: u32 = 0x5555;
pub const R646_52A5A0_ORACLE_LAST_V25: u32 = 3880;
pub const R646_52A5A0_ORACLE_LAST_EAX: u32 = 0x6666 + 4 * 3880;
pub const R646_52A5A0_ORACLE_LAST_EDX: u32 = 0x5555 + 4 * 3880;
pub const R646_52A5A0_ORACLE_SPRITE_EAX_OFF: u32 = 0x18;
pub const R646_52A5A0_ORACLE_SPRITE_EBX: u32 = 7;
pub const R646_52A5A0_ORACLE_MAGIC_SKIP: u32 = 0x6544_414D;
pub const R646_52A5A0_ORACLE_MAGIC_ZERO_EDX: u32 = 0x6B44_414D;
/// 529FD0 stack args [height,6,0,half,1] for the 96x96 probe, half=0 / 1.
pub const R646_52A5A0_ORACLE_529FD0_TAIL: [u32; 5] = [96, 6, 0, 0, 1];
pub const R646_52A5A0_ORACLE_529FD0_HALF_TAIL: [u32; 5] = [96, 6, 0, 1, 1];
pub const R646_52A5A0_ORACLE_529FD0_ECX_WIDTH: u32 = 96;
pub const R646_52A5A0_ORACLE_529FD0_EDX_CENTER: u32 = 272;
pub const R646_52A5A0_ORACLE_529FD0_EBX_CENTER: u32 = 192;

#[cfg(test)]
mod tests {
    use super::*;

    const RACE_DUMPS: [usize; 5] = [0, 1, 2, 3, 4];
    const DIALOG: usize = 5;
    const PAUSE: usize = 6;

    #[test]
    fn r603ah_code_hashes_pin_eight_bodies_in_all_seven_dumps() {
        for d in 0..R603AH_DUMP_COUNT {
            for i in 0..8 {
                assert_eq!(
                    r603ah_fnv1a64(r603ah_target_code(i)),
                    R603AH_CODE_FNV_PER_DUMP[d][i],
                    "dump {d} target {i}"
                );
            }
        }
        assert_eq!(R603AH_TARGET_EAS[0], 0x0056_4868);
        assert_eq!(R603AH_TARGET_EAS[1], 0x0056_49F0);
        assert_eq!(R603AH_TARGET_EAS[2], 0x004E_3610);
        assert_eq!(R603AH_TARGET_EAS[3], 0x0048_F190);
        assert_eq!(R603AH_TARGET_EAS[4], 0x0050_C580);
        assert_eq!(R603AH_TARGET_EAS[5], 0x0053_B610);
        assert_eq!(R603AH_TARGET_EAS[6], 0x0055_6A60);
        assert_eq!(R603AH_TARGET_EAS[7], 0x0052_A5A0);
        assert_eq!(R603AH_CODE_564868, [0x92]);
        assert_eq!(R603AH_CODE_5649F0, [0x92]);
        // Entry of each memcpy body right after the xchg: push ecx; test eax,7/3.
        assert_eq!(
            &R603AH_CODE_564869[..9],
            &[0x51, 0xA9, 0x07, 0, 0, 0, 0x0F, 0x85, 0x26]
        );
        assert_eq!(
            &R603AH_CODE_5649F1[..9],
            &[0x51, 0xA9, 0x03, 0, 0, 0, 0x0F, 0x85, 0x99]
        );
        assert_eq!(r603ah_fnv1a64(&R603AH_CODE_564869), R603AH_BODY_FNV[0]);
        assert_eq!(r603ah_fnv1a64(&R603AH_CODE_5649F1), R603AH_BODY_FNV[1]);
        // 8-byte- and 4-byte-aligned bodies have distinct entry spills/tests.
        assert_eq!(R603AH_CODE_4E3610[0], 0x53);
        assert_eq!(R603AH_CODE_48F190[0], 0x51);
        assert_eq!(R603AH_CODE_50C580[0], 0x53);
        assert_eq!(R603AH_CODE_53B610[0], 0x53);
        assert_eq!(R603AH_CODE_556A60[0], 0x56);
        assert_eq!(R603AH_CODE_52A5A0[0], 0x51);
    }

    #[test]
    fn r603ah_564868_5649f0_entry_bytes_and_memcpy_dump_data() {
        // The 768-byte source block is read from pairfinal @ 0x00599000; all
        // seven dumps have the same FNV.
        for d in 0..R603AH_DUMP_COUNT {
            assert_eq!(
                r603ah_fnv1a64(&R603AH_MEMCPY_SRC),
                R603AH_MEMCPY_SRC_FNV,
                "dump {d}"
            );
        }
        assert_eq!(R603AH_MEMCPY_SRC_VA, 0x0059_9000);
        let src = R603AH_MEMCPY_SRC;
        let counts = [
            0usize, 1, 2, 3, 4, 7, 8, 15, 16, 17, 31, 32, 33, 63, 64, 65, 127, 128, 129, 191, 192,
            247, 256, 388, 512, 768,
        ];
        for dst_off in 0..8usize {
            for &count in &counts {
                let mut buf = vec![0xCCu8; 768 + 8];
                let n = r603ah_564868_copy(&mut buf[dst_off..], &src, count);
                assert_eq!(n, count);
                assert_eq!(&buf[dst_off..dst_off + count], &src[..count]);
                let mut buf2 = vec![0xCCu8; 768 + 8];
                let n2 = r603ah_5649f0_copy(&mut buf2[dst_off..], &src, count);
                assert_eq!(n2, count);
                assert_eq!(&buf2[dst_off..dst_off + count], &src[..count]);
            }
        }
        assert!(r603ah_564868_uses_eight_byte_alignment(0x1000_0008));
        assert!(!r603ah_564868_uses_eight_byte_alignment(0x1000_0004));
        assert!(r603ah_5649f0_uses_four_byte_alignment(0x1000_0004));
        assert!(!r603ah_5649f0_uses_four_byte_alignment(0x1000_0002));
        // Entry swap: src in eax, dst in edx, then the body gets dst in eax.
        assert_eq!(
            r603ah_swap_eax_edx(0x1122_3344, 0x5566_7788),
            (0x5566_7788, 0x1122_3344)
        );
    }

    #[test]
    fn r603ah_564868_5649f0_size_converting_thunks() {
        // Instruction bytes are pinned by the FNV table (all dumps equal).
        let thunks: [&[u8]; 8] = [
            &R603AH_THUNK_551AB0,
            &R603AH_THUNK_551AC0,
            &R603AH_THUNK_551AD0,
            &R603AH_THUNK_551AF0,
            &R603AH_THUNK_5519C0,
            &R603AH_THUNK_5519D0,
            &R603AH_THUNK_5519E0,
            &R603AH_THUNK_551A00,
        ];
        for (i, t) in thunks.iter().enumerate() {
            assert_eq!(r603ah_fnv1a64(t), R603AH_THUNK_FNV[i]);
        }
        assert_eq!(R603AH_THUNK_551AB0[..2], [0xD1, 0xFB]); // sar ebx,1
        assert_eq!(R603AH_THUNK_551AC0[..2], [0x01, 0xDB]); // add ebx,ebx
        assert_eq!(R603AH_THUNK_551AF0[..3], [0xC1, 0xE3, 0x02]); // shl ebx,2
        assert_eq!(R603AH_THUNK_5519C0[..2], [0xD1, 0xFB]);
        assert_eq!(R603AH_THUNK_5519D0[..2], [0x01, 0xDB]);
        assert_eq!(R603AH_THUNK_551A00[..3], [0xC1, 0xE3, 0x02]);

        for n in [0i32, 1, 2, 3, 7, 8, 13, 100, -7] {
            assert_eq!(r603ah_551ab0_count(n), n >> 1);
            assert_eq!(r603ah_551ac0_count(n), n.wrapping_mul(2));
            assert_eq!(r603ah_551ad0_count(n), n.wrapping_mul(3));
            assert_eq!(r603ah_551af0_count(n), n.wrapping_mul(4));
            assert_eq!(r603ah_5519c0_count(n), n >> 1);
            assert_eq!(r603ah_5519d0_count(n), n.wrapping_mul(2));
            assert_eq!(r603ah_5519e0_count(n), n.wrapping_mul(3));
            assert_eq!(r603ah_551a00_count(n), n.wrapping_mul(4));
        }
        // Count 7 from the round591/602 thunk tests, now with dump-pinned bytes.
        let mut dst = [0xAAu8; 64];
        let cnt = r603ah_551ab0_count(7) as usize;
        r603ah_564868_copy(&mut dst, &R603AH_MEMCPY_SRC, cnt);
        assert_eq!(&dst[..3], &R603AH_MEMCPY_SRC[..3]);
        assert_eq!(dst[3], 0xAA);
        assert_eq!(r603ah_551ad0_count(7), 21);
        assert_eq!(r603ah_551af0_count(7), 28);
    }

    #[test]
    fn r603ah_4e3610_consts_viewport_clip_and_projection_from_dump() {
        // flt_599FF7, flt_599FFB, flt_599FFF, flt_59A003, flt_59A007, flt_59A00B
        assert_eq!(
            R603AH_4E3610_CONST_BITS,
            [
                0x3F00_0000,
                0xBF00_0000,
                0x3C23_D70A,
                0x4140_0000,
                0x40A0_0000,
                0x3D4C_CCCD
            ]
        );
        for d in 0..7 {
            assert_eq!(R603AH_4E3610_GATE_7C3D44[d], 0);
            assert_eq!(R603AH_4E3610_GATE_7C4CE4[d], 0);
            assert_eq!(R603AH_4E3610_GATE_7C4CF8[d], 0);
        }
        assert_eq!(
            R603AH_4E3610_VIEWPORT[0],
            [0.0, 3840.0, 120.0, 2040.0, 1.0, 1920.0, 1020.0]
        );
        assert_eq!(
            R603AH_4E3610_VIEWPORT[2],
            [0.0, 3840.0, 0.0, 2160.0, 1.0, 1812.5, 104.0]
        );
        assert_eq!(
            R603AH_4E3610_VIEWPORT[5],
            [0.0, 640.0, 0.0, 480.0, 1.0, 320.0, 240.0]
        );
        assert_eq!(
            R603AH_4E3610_VIEWPORT[6],
            [0.0, 3840.0, 0.0, 2160.0, 1.0, 1920.0, 1020.0]
        );
        assert_eq!(R603AH_4E3610_PROJ_BITS[0], [0x44B4_DA6E, 0xC4B4_DA6E]);
        assert_eq!(R603AH_4E3610_PROJ_BITS[2], [0xC3A2_F4D0, 0xC3A2_F4D0]);
        assert_eq!(R603AH_4E3610_PROJ_BITS[5], [0x440A_906F, 0xC40A_906F]);

        let vp0 = r603ah_viewport(0);
        assert_eq!(r603ah_4e3610_clip_mask(1920.0, 1020.0, 0.5, &vp0), 0);
        assert_eq!(r603ah_4e3610_clip_mask(0.0, 120.0, 0.5, &vp0), 0);
        assert_eq!(r603ah_4e3610_clip_mask(3840.0, 2040.0, 0.5, &vp0), 0);
        assert_eq!(r603ah_4e3610_clip_mask(-1.0, 1020.0, 0.5, &vp0), 1);
        assert_eq!(r603ah_4e3610_clip_mask(3841.0, 1020.0, 0.5, &vp0), 2);
        assert_eq!(r603ah_4e3610_clip_mask(1920.0, 119.0, 0.5, &vp0), 8);
        assert_eq!(r603ah_4e3610_clip_mask(1920.0, 2041.0, 0.5, &vp0), 4);
        assert_eq!(r603ah_4e3610_clip_mask(1920.0, 1020.0, 1.0, &vp0), 16);
        assert_eq!(r603ah_4e3610_clip_mask(1920.0, 1020.0, -0.5, &vp0), 16);
        assert_eq!(r603ah_4e3610_clip_mask(3841.0, 119.0, 0.5, &vp0), 10);
        assert_eq!(r603ah_4e3610_clip_mask(-1.0, 2041.0, 0.5, &vp0), 5);

        let vp5 = r603ah_viewport(5);
        assert_eq!(r603ah_4e3610_clip_mask(640.0, 480.0, 0.5, &vp5), 0);
        assert_eq!(r603ah_4e3610_clip_mask(641.0, 240.0, 0.5, &vp5), 2);
        assert_eq!(r603ah_4e3610_clip_mask(320.0, 481.0, 0.5, &vp5), 4);
        assert_eq!(r603ah_4e3610_clip_mask(320.0, 0.0, 0.5, &vp5), 0);

        let vp2 = r603ah_viewport(2);
        assert_eq!(r603ah_4e3610_clip_mask(1920.0, 1080.0, 0.5, &vp2), 0);
        assert_eq!(r603ah_4e3610_clip_mask(1920.0, 2160.0, 0.5, &vp2), 0);
        assert_eq!(r603ah_4e3610_clip_mask(1920.0, 2161.0, 0.5, &vp2), 4);

        // Projection: (0,0,*) lands exactly on the dumped centre for every dump.
        for d in 0..7 {
            let vp = r603ah_viewport(d);
            let sx = f32::from_bits(R603AH_4E3610_PROJ_BITS[d][0]);
            let sy = f32::from_bits(R603AH_4E3610_PROJ_BITS[d][1]);
            let (x, y) = r603ah_4e3610_project(0.0, 0.0, 0.5, &vp, sx, sy);
            assert_eq!((x, y), (vp.center_x, vp.center_y));
        }
        let sx0 = f32::from_bits(R603AH_4E3610_PROJ_BITS[0][0]);
        let sy0 = f32::from_bits(R603AH_4E3610_PROJ_BITS[0][1]);
        let (x, y) = r603ah_4e3610_project(1.0, 0.5, 0.5, &vp0, sx0, sy0);
        // Round644: PC=24 f32 sequence; x is 1 ULP above the old f64 result.
        assert_eq!(x.to_bits(), 0x4525_369C);
        assert_eq!(y.to_bits(), 0x4424_92C9);
        let sx2 = f32::from_bits(R603AH_4E3610_PROJ_BITS[2][0]);
        let sy2 = f32::from_bits(R603AH_4E3610_PROJ_BITS[2][1]);
        let (x2, _) = r603ah_4e3610_project(1.0, 0.5, 0.5, &vp2, sx2, sy2);
        assert_eq!(x2.to_bits(), 0x44CE_3166);

        // 7/7 dumps: the active x87 control word is single precision, and the
        // code at 0x4F8151..0x4F816C is the fnstcw/and 0xfffff0ff/fldcw path.
        assert_eq!(R603AH_4E3610_X87_CW_ACTIVE, [0x007F; 7]);
        assert_eq!(R603AH_4E3610_X87_CW_SAVED, [0x037F; 7]);
        assert_eq!(R603AH_4E3610_ATAN2_SCALE_BITS, 0x3FC4_5F30_8DCD_99B8);
    }

    #[test]
    fn r603ah_4e3610_sample_count_fade_and_color_scale_from_dump_consts() {
        assert_eq!(r603ah_4e3610_sample_count(0.0), 12);
        assert_eq!(r603ah_4e3610_sample_count(25.0), 9);
        assert_eq!(r603ah_4e3610_sample_count(50.0), 6);
        assert_eq!(r603ah_4e3610_sample_count(75.0), 3);
        assert_eq!(r603ah_4e3610_sample_count(76.0), 3);
        assert_eq!(r603ah_4e3610_sample_count(100.0), 3);
        assert_eq!(r603ah_4e3610_sample_count(101.0), 3);

        // Round644: fade = clamp(atan2(a9,a7)/(2*pi)*5, 0.05, 1.0).
        assert_eq!(r603ah_4e3610_fade(1.0, 5.0).to_bits(), 0x3F80_0000);
        assert_eq!(r603ah_4e3610_fade(1.0, 1.0).to_bits(), 0x3F20_0001);
        assert_eq!(r603ah_4e3610_fade(0.0, 1.0).to_bits(), 0x3F80_0000);
        assert_eq!(r603ah_4e3610_fade(0.0, 0.0).to_bits(), 0x3D4C_CCCD);
        assert_eq!(r603ah_4e3610_fade(1.0, 0.0).to_bits(), 0x3D4C_CCCD);
        assert_eq!(r603ah_4e3610_fade(0.2, 1.0).to_bits(), 0x3F80_0000);

        assert_eq!(r603ah_4e3610_alpha_scale(0.5, 0.4), 1.0);
        let alpha = r603ah_4e3610_alpha_scale(0.5, 0.8);
        assert_eq!(alpha.to_bits(), 0x3ECC_CCCC);
        assert!((alpha - 0.4).abs() < 1e-6);
        assert_eq!(r603ah_4e3610_scale_argb(0xFFFF_FFFF, 0.5), 0x7F7F_7F7F);
        assert_eq!(r603ah_4e3610_scale_argb(0xFF80_4020, 0.4), 0x6633_190C);
    }

    #[test]
    fn r603ah_48f190_menu_table_counts_starts_and_names_from_dump() {
        assert_eq!(R603AH_48F190_MENU_COUNT, [9, 9, 9, 9, 9, 47, 9]);
        assert_eq!(
            R603AH_48F190_ITEM_COUNT,
            [106, 106, 106, 106, 106, 1085, 106]
        );
        assert_eq!(R603AH_48F190_HEADER_TYPE_MATCHES, [9, 9, 9, 9, 9, 47, 9]);
        assert_eq!(
            R603AH_48F190_STARTS_PAIRFINAL,
            [0, 14, 25, 32, 40, 58, 72, 84, 97]
        );
        assert_eq!(
            R603AH_48F190_NAMES_PAIRFINAL,
            [
                "pause", "psaudio", "pscntl1", "pscamera", "psgraph", "pshud1p", "pshud2p",
                "psdeadz", "psforce"
            ]
        );
        assert_eq!(R603AH_48F190_NAMES_DIALOG[0], "setup");
        assert_eq!(R603AH_48F190_NAMES_DIALOG[2], "main");
        assert_eq!(R603AH_48F190_NAMES_DIALOG[45], "PlayPan");
        assert_eq!(R603AH_48F190_NAMES_DIALOG[46], "CommPan");
        assert_eq!(
            &R603AH_48F190_STARTS_DIALOG[..10],
            &[0, 16, 41, 68, 97, 111, 125, 137, 151, 181]
        );
        assert_eq!(
            &R603AH_48F190_STARTS_DIALOG[43..],
            &[1022, 1036, 1068, 1080]
        );

        // FNV of the joined dump name table (0x0a separator).
        let joined = R603AH_48F190_NAMES_PAIRFINAL.join("\n");
        assert_eq!(
            r603ah_fnv1a64(joined.as_bytes()),
            R603AH_48F190_NAMES_FNV[0]
        );
        let joined_dlg = R603AH_48F190_NAMES_DIALOG.join("\n");
        assert_eq!(
            r603ah_fnv1a64(joined_dlg.as_bytes()),
            R603AH_48F190_NAMES_FNV[DIALOG]
        );
        for d in 0..7 {
            if d == DIALOG {
                continue;
            }
            assert_eq!(R603AH_48F190_NAMES_FNV[d], R603AH_48F190_NAMES_FNV[0]);
            assert_eq!(R603AH_48F190_STARTS_FNV[d], R603AH_48F190_STARTS_FNV[0]);
        }
        let mut sb = Vec::new();
        for s in R603AH_48F190_STARTS_PAIRFINAL {
            sb.extend_from_slice(&s.to_le_bytes());
        }
        assert_eq!(r603ah_fnv1a64(&sb), R603AH_48F190_STARTS_FNV[0]);
        let mut sd = Vec::new();
        for s in R603AH_48F190_STARTS_DIALOG {
            sd.extend_from_slice(&s.to_le_bytes());
        }
        assert_eq!(r603ah_fnv1a64(&sd), R603AH_48F190_STARTS_FNV[DIALOG]);

        // Stricmp search and header-type predicate on the dumped start rows.
        assert_eq!(
            r603ah_48f190_find_existing(&R603AH_48F190_NAMES_PAIRFINAL, "PSHUD1P"),
            Some(5)
        );
        assert_eq!(
            r603ah_48f190_find_existing(&R603AH_48F190_NAMES_PAIRFINAL, "missing"),
            None
        );
        for (i, _) in R603AH_48F190_STARTS_PAIRFINAL.iter().enumerate() {
            assert!(r603ah_48f190_header_type_eq_menu_index(i as u16, i));
        }
        assert_eq!(r603ah_48f190_menu_start(0), 1);
        assert_eq!(r603ah_48f190_menu_start(105), 106);
        assert_eq!(r603ah_48f190_menu_start(0xFFFF), 0);
    }

    /// Round 638: the dialog dump is the only one with dword_729284==0, and its
    /// 0x68DB34 item array holds 45 PlayPan + 45 CommPan item records - the
    /// 48F190 tail appends one pair per loaded menu. The widget constants and
    /// the aPlaypan/aCommpan name copies are asserted from the 280-byte records.
    #[test]
    fn r603ah_48f190_dialog_appended_items_match_dump() {
        assert_eq!(R603AH_48F190_APPENDED_GATE_729284, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(R603AH_48F190_APPENDED_PLAYPAN_ITEMS.len(), 45);
        assert_eq!(R603AH_48F190_APPENDED_COMMPAN_ITEMS.len(), 45);
        for i in 0..45 {
            assert_eq!(
                R603AH_48F190_APPENDED_COMMPAN_ITEMS[i],
                R603AH_48F190_APPENDED_PLAYPAN_ITEMS[i] + 1
            );
        }
        assert_eq!(R603AH_48F190_APPENDED_PLAYPAN_ITEMS[0], 13);
        assert_eq!(R603AH_48F190_APPENDED_COMMPAN_ITEMS[0], 14);
        assert_eq!(R603AH_48F190_APPENDED_PLAYPAN_ITEMS[44], 1065);
        assert_eq!(R603AH_48F190_APPENDED_COMMPAN_ITEMS[44], 1066);
        let canonical = (0..45)
            .filter(|&i| {
                R603AH_48F190_PLAYPAN_WORD_6E[i] == 0xFFF0
                    && R603AH_48F190_PLAYPAN_WORD_70[i] == 0x141
            })
            .count() as u32;
        assert_eq!(canonical, R603AH_48F190_PLAYPAN_6E70_CANONICAL);
        assert_eq!(canonical, 43);
        for i in 0..45 {
            match (
                R603AH_48F190_PLAYPAN_WORD_6E[i],
                R603AH_48F190_PLAYPAN_WORD_70[i],
            ) {
                (0xFFF0, 0x141) | (0x82, 0x92) => {}
                other => panic!("unexpected PlayPan widget pair {i}: {other:?}"),
            }
        }
        // Words at offsets 0x0C,0x0E,0x10,0x58,0x64,0x66,0x68,0x6A,0x6C,0x6E,0x70,0x72,0x74.
        // 0x64..0x74 are the 338/250/1/151/146/16/17/16 tail constants.
        assert_eq!(
            R603AH_48F190_PLAYPAN_ITEM38_WORDS,
            [65361, 146, 0, 1, 338, 250, 1, 151, 146, 65520, 321, 17, 16]
        );
        assert_eq!(
            R603AH_48F190_PLAYPAN_ITEM13_WORDS,
            [65361, 146, 0, 1, 338, 250, 1, 151, 146, 130, 146, 17, 16]
        );
        // The tail copied off_5BE934 (the "PlayPan" literal) into item 13 +0x18.
        assert_eq!(R603AH_48F190_PLAYPAN_NAME_PTR, 0x0059_E098);
        // CommPan +0x18 points at its own copied name buffer (item 14 record +0x5A).
        assert_eq!(R603AH_48F190_COMMPAN_ITEM14_NAME_PTR, 0x0068_EADE);
        assert_eq!(R603AH_48F190_COMMPAN_ITEM14_WORDS, [64, 1, 2, 1, 415, 207]);
    }

    fn racer_gate(d: usize, i: usize) -> R603ahRacerLightGate {
        R603ahRacerLightGate {
            enabled_byte4: R603AH_50C580_BYTE4[d][i],
            flags504: R603AH_50C580_BYTE504[d][i],
            is_self: false,
            u1772: R603AH_50C580_U1772[d][i],
            u1892: R603AH_50C580_U1892[d][i],
            u1524: R603AH_50C580_U1524[d][i],
            u1644: R603AH_50C580_U1644[d][i],
        }
    }

    #[test]
    fn r603ah_50c580_all_dump_light_gates_are_closed() {
        assert_eq!(R603AH_50C580_RACER_COUNT, [8, 8, 8, 8, 8, 0, 8]);
        assert_eq!(R603AH_50C580_LIST2_COUNT, [0; 7]);
        assert_eq!(R603AH_50C580_GATE_7C4CF8, [0; 7]);
        for d in 0..R603AH_DUMP_COUNT {
            assert_eq!(R603AH_50C580_GATE_7C4CF8[d], 0);
            assert_eq!(R603AH_50C580_LIST2_COUNT[d], 0);
            assert_eq!(R603AH_50C580_LIST2_PTRS[d], [0; 4]);
            let n = R603AH_50C580_RACER_COUNT[d] as usize;
            if n > 0 {
                assert_eq!(
                    R603AH_50C580_PTRS[d][..3],
                    [0x0066_1D98, 0x0066_286C, 0x0066_3340]
                );
            }
            for i in 0..n {
                let g = racer_gate(d, i);
                assert_eq!(g.enabled_byte4, 1);
                // pairfinal player=0x05, opponents=0x0b: neither has bit 0x20.
                assert_eq!(g.flags504, if i == 0 { 0x05 } else { 0x0B });
                assert_eq!(g.flags504 & 0x20, 0);
                assert!(!r603ah_50c580_primary_gate(&g));
                assert_eq!(g.u1772, 0);
                assert_eq!(g.u1892, 0);
                assert_eq!(g.u1524, 0);
                assert_eq!(g.u1644, 0);
                assert!(!r603ah_50c580_secondary_gate(&g));
            }
            // With zero accepted lights the original returns a2 untouched.
            for base in [0u32, 0xFF11_2233, 0x7F00_0001, 0xFFFF_FFFF] {
                assert_eq!(r603ah_50c580_blend(base, [0, 0, 0], 0), base);
            }
        }
        assert_eq!(R603AH_50C580_BYTE504[0], [5, 11, 11, 11, 11, 11, 11, 11]);
        assert_eq!(R603AH_50C580_BYTE504[5], [0; 8]);
    }

    #[test]
    fn r603ah_50c580_weight_and_blend_from_dump_formula() {
        assert!((r603ah_50c580_weight(40.0, 100.0) - 0.6).abs() < 1e-12);
        assert_eq!(r603ah_50c580_weight(100.0, 100.0), 0.0);
        assert!((r603ah_50c580_weight(0.0, 100.0) - 1.0).abs() < 1e-12);
        // Truncating accumulation then truncating average.
        assert_eq!(
            r603ah_50c580_blend(0xFF80_8080, [100, 200, 300], 3),
            0xFFA1_C2E4
        );
        assert_eq!(
            r603ah_50c580_blend(0xFFFF_FFFF, [300, -300, 255], 1),
            0xFFFF_00FF
        );
        assert_eq!(r603ah_50c580_blend(0xFF01_0203, [1, 1, 1], 2), 0xFF01_0203);
        // Real racer object gate from pairfinal: byte4=1, flags=5, +1772=0.
        let mut g = racer_gate(0, 1);
        assert!(!r603ah_50c580_primary_gate(&g));
        g.flags504 |= 0x20;
        assert!(!r603ah_50c580_primary_gate(&g));
        g.u1772 = 1;
        g.u1892 = 1;
        assert!(r603ah_50c580_primary_gate(&g));
        g.enabled_byte4 = 0;
        assert!(!r603ah_50c580_primary_gate(&g));
        g.u1524 = 1;
        g.u1644 = 1;
        assert!(r603ah_50c580_secondary_gate(&g));
    }

    /// Round 639: the gate is closed for every one of the 8 dumped racer
    /// objects, so *any* caller `a1` (including one that equals no racer)
    /// leaves `v28 == 0`; with the empty second list the tail returns `a2`.
    #[test]
    fn r603ah_50c580_observed_state_returns_a2_for_every_dumped_racer_as_a1() {
        for d in 0..R603AH_DUMP_COUNT {
            let n = R603AH_50C580_RACER_COUNT[d] as usize;
            for self_i in 0..8 {
                let mut accepted = 0u32;
                for i in 0..n {
                    let g = racer_gate(d, i);
                    if g.enabled_byte4 == 0 || self_i == i {
                        continue;
                    }
                    if r603ah_50c580_primary_gate(&g) {
                        accepted += 1;
                    }
                    if r603ah_50c580_secondary_gate(&g) {
                        accepted += 1;
                    }
                }
                assert_eq!(accepted, 0, "dump {d} self_i {self_i}");
                for base in [0u32, 0xFF11_2233, 0x0010_2030] {
                    assert_eq!(r603ah_50c580_blend(base, [0, 0, 0], 0), base);
                }
            }
            assert_eq!(R603AH_50C580_LIST2_COUNT[d], 0);
            assert_eq!(R603AH_50C580_LIST2_PTRS[d], [0; 4]);
        }
    }

    #[test]
    fn r603ah_53b610_online_gate_zero_in_all_dumps() {
        for d in 0..R603AH_DUMP_COUNT {
            assert_eq!(R603AH_53B610_PTRS[d], [0, 0, 0, 0, 0, 0]);
            assert_eq!(R603AH_53B610_PTR_8AF08C[d], 0x008A_F088);
            assert_eq!(R603AH_53B610_VALUE_8AF088[d], 0);
            assert_eq!(R603AH_53B610_82651C[d], 0);
            // dword_8AF548 == 0 -> early return of dword_8AF544 (=0).
            let early =
                r603ah_53b610_early_return(R603AH_53B610_PTRS[d][3], R603AH_53B610_PTRS[d][2]);
            assert_eq!(early, Some(0));
        }
        assert_eq!(
            R603AH_53B610_9E6D54,
            [4066, 3960, 3962, 4527, 4527, 2328, 5712]
        );
        assert_eq!(
            R603AH_53B610_CONST32_BITS,
            [0x3C23_D70A, 0x3742_2E45, 0x3991_A2B4, 0x4561_0000]
        );
        assert_eq!(R603AH_53B610_CONST64_5A98F0, 0x3F91_1111_1111_1111);
        // Nonzero v548 takes the full path (not observed in the dumps).
        assert_eq!(r603ah_53b610_early_return(1, 0), None);
    }

    #[test]
    fn r603ah_53b610_duration_and_cap_from_dump_constants() {
        assert_eq!(r603ah_53b610_duration(0.0), (0, 0, 0));
        assert_eq!(r603ah_53b610_duration(0.005), (0, 0, 0));
        assert_eq!(r603ah_53b610_duration(1.0), (0, 0, 0));
        assert_eq!(r603ah_53b610_duration(60.0), (0, 0, 1));
        assert_eq!(r603ah_53b610_duration(59.0), (0, 0, 0));
        assert_eq!(r603ah_53b610_duration(3600.0), (0, 1, 0));
        assert_eq!(r603ah_53b610_duration(3661.0), (0, 1, 1));
        assert_eq!(r603ah_53b610_duration(90000.0), (1, 25, 0));
        // f32 constant 1.1574074051168282e-05 rounds 86400 down below 1 day.
        assert_eq!(r603ah_53b610_duration(86400.0), (0, 24, 0));
        assert_eq!(r603ah_53b610_duration(86401.0), (1, 24, 0));
        assert_eq!(r603ah_53b610_duration(307670400.0), (3560, 85464, 0));
        assert_eq!(r603ah_53b610_cap_days(3560), 3560);
        assert_eq!(r603ah_53b610_cap_days(3561), 99);
        assert_eq!(r603ah_53b610_cap_days(0), 0);
        assert_eq!(r603ah_53b610_cap_days(90000), 99);
    }

    /// Round 639: the first gate is a true global short-circuit: `result`
    /// starts at 8AF544 and is returned unchanged when 8AF548==0, before any
    /// of v15/v14/v16 or the second gate is read.  All six pointer globals are
    /// zero in all seven dumps, so the observed path cannot depend on args.
    #[test]
    fn r603ah_53b610_observed_first_gate_ignores_all_later_state() {
        for d in 0..R603AH_DUMP_COUNT {
            let ptrs = R603AH_53B610_PTRS[d];
            assert_eq!(ptrs, [0; 6]);
            assert_eq!(ptrs[3], 0); // 8AF548: first gate
            assert_eq!(ptrs[2], 0); // 8AF544: initial `result`
            assert_eq!(
                r603ah_53b610_early_return(ptrs[3], 0xDEAD_BEEF),
                Some(0xDEAD_BEEF)
            );
            assert_eq!(r603ah_53b610_early_return(ptrs[3], ptrs[2]), Some(0));
            // Even if the first gate were passed the second one would not fire
            // in the captured state (8AF54C=0, 8AF53C=0 >= 0).
            assert!(R603AH_53B610_9E6D54[d] >= ptrs[4]);
            assert_eq!(ptrs[5], 0);
        }
        assert_eq!(R603AH_53B610_PTR_8AF08C, [0x008A_F088; 7]);
        assert_eq!(R603AH_53B610_VALUE_8AF088, [0; 7]);
        assert_eq!(R603AH_53B610_82651C, [0; 7]);
    }

    #[test]
    fn r603ah_556a60_header_mode_from_dump() {
        assert_eq!(R603AH_556A60_EC2F0, [1, 1, 1, 1, 1, 1, 0]);
        assert_eq!(R603AH_556A60_EC2EC[0], 0);
        assert_eq!(R603AH_556A60_EC2EC[1], 0x0010_5340);
        assert_eq!(R603AH_556A60_EC2EC[2], 0);
        assert_eq!(R603AH_556A60_EC2EC[3], 0x0001_0534);
        assert_eq!(R603AH_556A60_EC2EC[5], 0x1053_4000);
        assert_eq!(R603AH_556A60_EC2EC[6], 0x0414_D000);
        for d in 0..R603AH_DUMP_COUNT {
            let (mode, flags) = r603ah_556a60_mode(R603AH_556A60_EC2F0[d], R603AH_556A60_EC2EC[d]);
            if d == PAUSE {
                // dword_9EC2F0 == 0 -> v17 = 0, no sub_5567B0 call.
                assert_eq!(mode, R603ah556a60Mode::ZeroHeader);
                assert_eq!(r603ah_556a60_sub_5567b0_arg(mode), 0);
            } else {
                // (v & 0xC0000000)==0 in every non-pause dump -> sub_5567B0(2).
                assert_eq!(R603AH_556A60_EC2EC[d] & 0xC000_0000, 0);
                assert_eq!(mode, R603ah556a60Mode::ClearBits);
                assert_eq!(r603ah_556a60_sub_5567b0_arg(mode), 2);
            }
            assert_eq!(flags, None);
            // All six block pointers are non-null in every dump.
            assert!(R603AH_556A60_BLOCKS[d].iter().all(|&p| p != 0));
        }
        // Unobserved branches: high byte flags / negative header.
        assert_eq!(
            r603ah_556a60_mode(1, 0x5234_0000),
            (R603ah556a60Mode::HighByte, Some(0x52))
        );
        assert_eq!(
            r603ah_556a60_mode(1, 0x8000_0000),
            (R603ah556a60Mode::Negative, Some(0x3FF))
        );
        assert_eq!(
            r603ah_556a60_mode(1, 0x4000_0000),
            (R603ah556a60Mode::HighByte, Some(0x40))
        );
        // With v17=0 all six optional branches take the fallback sub_56F2D0 /
        // sub_556840(16) / sub_56F147 path, then sixteen sub_56F480 flushes.
        // Block offsets for the (unobserved) v17 bits, with pairfinal width 96.
        assert_eq!(r603ah_556a60_block_offset(1, 96), Some(0));
        assert_eq!(r603ah_556a60_block_offset(2, 96), Some(16));
        assert_eq!(r603ah_556a60_block_offset(4, 96), Some(3072));
        assert_eq!(r603ah_556a60_block_offset(8, 96), Some(3088));
        assert_eq!(r603ah_556a60_block_offset(0x10, 96), None);
        assert_eq!(
            r603ah_556a60_base_shift(96, 5, 0x15),
            4 * 96 * 5 + 4 * (0x15 >> 1)
        );
    }

    #[test]
    fn r646_556a60_dump_code_oracle_flags_blocks_and_tail() {
        for (i, c) in R646_556A60_ORACLE_HEADERS.iter().enumerate() {
            let (mode, flags) = r603ah_556a60_mode(c.ec2f0, c.ec2ec);
            let f = flags.unwrap_or(0);
            assert_eq!(f, c.flags, "{} flags", c.name);
            let arg = if mode == R603ah556a60Mode::ZeroHeader {
                0
            } else {
                r603ah_556a60_sub_5567b0_arg(mode)
            };
            assert_eq!(arg, c.arg_5567b0, "{} 5567b0 arg", c.name);
            let high = matches!(
                mode,
                R603ah556a60Mode::HighByte | R603ah556a60Mode::Negative
            );
            let n810 = if high { 2 + (f & 0x3F).count_ones() } else { 0 };
            assert_eq!(n810, c.n810, "{} n810", c.name);
            assert_eq!((f & 0x0F).count_ones(), c.n880, "{} n880", c.name);
            assert_eq!(((f >> 4) & 3).count_ones(), c.n950, "{} n950", c.name);
            assert_eq!(6 - (f & 0x3F).count_ones(), c.nf2d0, "{} nf2d0", c.name);
            assert_eq!(c.nf2d0, c.n840 + c.nf147, "{} fallback split", c.name);
            assert_eq!(c.n840, c.nf2d0, "{} default f2d0=1", c.name);
            assert_eq!(
                c.n950 + c.n880,
                (f & 0x3F).count_ones(),
                "{} block bits",
                c.name
            );
        }

        // Negative header: ECX=0x3FF is stored as v17, so every block bit is set.
        assert_eq!(
            r603ah_556a60_mode(1, 0x8000_0000),
            (R603ah556a60Mode::Negative, Some(0x3FF))
        );
        assert_eq!(R646_556A60_ORACLE_HEADERS[10].flags, 0x3FF);
        assert_eq!(R646_556A60_ORACLE_HEADERS[9].flags, 0x40);
        assert_eq!(R646_556A60_ORACLE_HEADERS[9].n810, 2);

        assert_eq!(R646_556A60_ORACLE_HALF_WIDTH, 96);
        assert_eq!(R646_556A60_ORACLE_A3, 192);
        assert_eq!(R646_556A60_ORACLE_A2, 0x3344_5566);
        assert_eq!(
            r603ah_556a60_base_shift(R646_556A60_ORACLE_HALF_WIDTH as i32, 5, 0x15),
            R646_556A60_ORACLE_BASE_SHIFT as i32
        );
        assert_eq!(0x15 & 1, R646_556A60_ORACLE_V16);
        for (i, b) in R646_556A60_ORACLE_BLOCKS.iter().enumerate() {
            let block_bit = 1i32 << (i.min(3));
            let want = if b.which == "556880" {
                R646_556A60_ORACLE_BASE_SHIFT
                    + r603ah_556a60_block_offset(block_bit, 96).unwrap() as u32
            } else {
                R646_556A60_ORACLE_BASE_SHIFT
            };
            assert_eq!(b.base_off, want, "block {i} offset");
            assert_eq!(b.ebx, 96, "block {i} ebx");
            assert_eq!(b.stack_arg, i as u32, "block {i} stack arg");
        }
        assert_eq!(R646_556A60_ORACLE_BLOCKS[0].ecx, 0x009E_BEE8);
        assert_eq!(R646_556A60_ORACLE_BLOCKS[1].ecx, 0x009E_BF08);
        assert_eq!(R646_556A60_ORACLE_BLOCKS[2].ecx, 0x009E_C0E8);
        assert_eq!(R646_556A60_ORACLE_BLOCKS[3].ecx, 0x009E_C108);
        assert_eq!(R646_556A60_ORACLE_BLOCKS[4].ecx, 0x009E_ABE8);
        assert_eq!(R646_556A60_ORACLE_BLOCKS[4].edx, 1);
        assert_eq!(R646_556A60_ORACLE_BLOCKS[5].ecx, 0x009E_ACE8);
        assert_eq!(R646_556A60_ORACLE_BLOCKS[5].edx, 0);

        // Sixteen sub_56F480 flushes: EBX = a2 + k*half_width*4,
        // EAX/EDX walk the fixed 16-entry global-pointer table.
        for k in 0..16u32 {
            assert_eq!(
                R646_556A60_ORACLE_TAIL_EBX[k as usize],
                R646_556A60_ORACLE_A2 + k * R646_556A60_ORACLE_TAIL_STRIDE
            );
        }
        assert_eq!(R646_556A60_ORACLE_TAIL_STRIDE, 4 * 96);
        assert_eq!(R646_556A60_ORACLE_TAIL_EAX[0], 0x009E_BEE8);
        assert_eq!(R646_556A60_ORACLE_TAIL_EAX[15], 0x009E_C2A8);
        assert_eq!(R646_556A60_ORACLE_TAIL_EDX[0], 0x009E_ABE8);
        assert_eq!(R646_556A60_ORACLE_TAIL_EDX[15], 0x009E_ACC8);
    }

    #[test]
    fn r646_52a5a0_dump_code_oracle_loop_center_and_tail() {
        for (i, c) in R646_52A5A0_ORACLE_CASES.iter().enumerate() {
            assert_eq!(c.ret, 1, "case {i} {}", c.name);
            assert_eq!(c.n_cleanup, u32::from(c.slot0 != 0), "{} cleanup", c.name);
            let body = r603ah_52a5a0_body_runs(c.byte4, c.gate_825d44);
            if !body {
                assert_eq!(c.n_556a60, 0, "{} no body", c.name);
                assert_eq!(c.slot6_after, 0x1234_5678, "{} slot6 untouched", c.name);
                assert_eq!(c.slot7_after, 0x8765_4321, "{} slot7 untouched", c.name);
                assert_eq!(c.slot12_after, R646_52A5A0_ORACLE_SLOT12);
                continue;
            }
            assert_eq!(
                c.n_556a60,
                r603ah_52a5a0_tile_count(c.width as i32, c.height as i32) as u32,
                "{} tiles",
                c.name
            );
            assert_eq!(
                r603ah_52a5a0_center((640, 480), (c.width as i32, c.height as i32), c.half != 0),
                (c.center_x, c.center_y),
                "{} center",
                c.name
            );
            let (pos, frac) = r603ah_52a5a0_step(0, 0, c.step as i32);
            assert_eq!(c.slot6_after, pos as u32, "{} slot6", c.name);
            assert_eq!(c.slot7_after, frac as u32, "{} slot7", c.name);
            assert_eq!(
                c.slot12_after,
                if c.magic == R646_52A5A0_ORACLE_MAGIC_SKIP {
                    R646_52A5A0_ORACLE_SLOT12
                } else {
                    R646_52A5A0_ORACLE_V22
                },
                "{} slot12",
                c.name
            );
            assert_eq!(
                c.edx_5569c0,
                if c.magic == R646_52A5A0_ORACLE_MAGIC_ZERO_EDX {
                    0
                } else {
                    1
                },
                "{} 5569c0 edx",
                c.name
            );
        }

        assert_eq!(R646_52A5A0_ORACLE_MAGIC_SKIP, 0x6544_414D);
        assert_eq!(R646_52A5A0_ORACLE_MAGIC_ZERO_EDX, 0x6B44_414D);
        assert_eq!(R646_52A5A0_ORACLE_SLOT12, 0x6666);
        assert_eq!(R646_52A5A0_ORACLE_V22, 0x5555);
        assert_eq!(r603ah_52a5a0_tile_count(96, 96), 36);
        assert_eq!(r603ah_52a5a0_tile_count(20, 20), 4);
        assert_eq!(r603ah_52a5a0_tile_offset(80, 80, 96), 3880);
        assert_eq!(
            R646_52A5A0_ORACLE_LAST_V25,
            r603ah_52a5a0_tile_offset(80, 80, 96) as u32
        );
        assert_eq!(
            R646_52A5A0_ORACLE_LAST_EAX,
            R646_52A5A0_ORACLE_SLOT12 + 4 * R646_52A5A0_ORACLE_LAST_V25
        );
        assert_eq!(
            R646_52A5A0_ORACLE_LAST_EDX,
            R646_52A5A0_ORACLE_V22 + 4 * R646_52A5A0_ORACLE_LAST_V25
        );
        assert_eq!(R646_52A5A0_ORACLE_SPRITE_EAX_OFF, 0x18);
        assert_eq!(R646_52A5A0_ORACLE_SPRITE_EBX, 7);
        assert_eq!(R646_52A5A0_ORACLE_529FD0_TAIL, [96, 6, 0, 0, 1]);
        assert_eq!(R646_52A5A0_ORACLE_529FD0_HALF_TAIL, [96, 6, 0, 1, 1]);
        assert_eq!(R646_52A5A0_ORACLE_529FD0_ECX_WIDTH, 96);
        // The oracle's 529FD0 call also carried the center in EDX/EBX.
        assert_eq!(
            r603ah_52a5a0_center((640, 480), (96, 96), false),
            (272, 192)
        );
        assert_eq!(
            (
                R646_52A5A0_ORACLE_529FD0_EDX_CENTER,
                R646_52A5A0_ORACLE_529FD0_EBX_CENTER
            ),
            (272, 192)
        );
        assert_eq!(r603ah_52a5a0_step(0, 0, 0x18000), (1, 0x8000));
        assert_eq!(r603ah_52a5a0_step(0, 0, 0x10000), (1, 0));
    }

    #[test]
    fn r603ah_52a5a0_slot_gates_centers_and_readback_from_dump() {
        assert_eq!(R603AH_52A5A0_SCREEN[0], [640, 480]);
        assert_eq!(R603AH_52A5A0_GATE_825D44, [0; 7]);
        for d in 0..R603AH_DUMP_COUNT {
            assert_eq!(R603AH_52A5A0_SCREEN[d], [640, 480]);
            assert_eq!(R603AH_52A5A0_SLOT_F0[d], [0, 0, 0]);
            assert_eq!(R603AH_52A5A0_SLOT_F5[d], [2, 0, 0]);
            assert_eq!(R603AH_52A5A0_SLOT_F49[d], [3_640_889; 3]);
            assert_eq!(R603AH_52A5A0_SLOT_F50[d], [96, 96, 96]);
            assert_eq!(R603AH_52A5A0_SLOT_F51[d], [96, 96, 96]);
            for s in 0..3 {
                assert!(!r603ah_52a5a0_needs_cleanup(R603AH_52A5A0_SLOT_F0[d][s]));
                let b4 = R603AH_52A5A0_SLOT_B4[d][s];
                assert_eq!(b4, if d == DIALOG || d == PAUSE { 0 } else { 84 });
                assert_eq!(
                    r603ah_52a5a0_body_runs(b4, R603AH_52A5A0_GATE_825D44[d]),
                    !(d == DIALOG || d == PAUSE)
                );
                // Gate-open slots (5 race dumps x 3) refresh the cached sprite
                // fields from *(u32*)(v19[10]+12/14/16).
                if b4 != 0 {
                    assert_eq!(
                        R603AH_52A5A0_READBACK[d][s],
                        [
                            R603AH_52A5A0_SLOT_F49[d][s],
                            R603AH_52A5A0_SLOT_F50[d][s],
                            R603AH_52A5A0_SLOT_F51[d][s]
                        ]
                    );
                }
                let half = R603AH_52A5A0_SLOT_F5[d][s] != 0;
                assert_eq!(
                    r603ah_52a5a0_center(
                        (640, 480),
                        (
                            R603AH_52A5A0_SLOT_F50[d][s] as i32,
                            R603AH_52A5A0_SLOT_F51[d][s] as i32
                        ),
                        half
                    ),
                    if half { (224, 144) } else { (272, 192) }
                );
                assert_eq!(
                    r603ah_52a5a0_tile_count(
                        R603AH_52A5A0_SLOT_F50[d][s] as i32,
                        R603AH_52A5A0_SLOT_F51[d][s] as i32
                    ),
                    36
                );
            }
        }
        // The two gate-closed slot-0 records (dialog / pause) are the only ones
        // whose cached fields disagree with the current v19[10] object.
        for d in [DIALOG, PAUSE] {
            assert_ne!(
                R603AH_52A5A0_READBACK[d][0],
                [
                    R603AH_52A5A0_SLOT_F49[d][0],
                    R603AH_52A5A0_SLOT_F50[d][0],
                    R603AH_52A5A0_SLOT_F51[d][0]
                ]
            );
        }
        assert_eq!(R603AH_52A5A0_SLOT_F6[0], [3222, 3222, 3222]);
        assert_eq!(R603AH_52A5A0_SLOT_F7[0], [14570, 14570, 14570]);
    }

    #[test]
    fn r603ah_52a5a0_16_16_step_pairfinal_to_inputlive() {
        // pairfinal tick 559 -> inputlive tick 669: the next loop iteration.
        for s in 0..3 {
            let (pos, frac) = r603ah_52a5a0_step(
                R603AH_52A5A0_SLOT_F6[0][s] as i32,
                R603AH_52A5A0_SLOT_F7[0][s] as i32,
                R603AH_52A5A0_SLOT_F49[0][s] as i32,
            );
            assert_eq!(14_570 + 3_640_889, 3_655_459);
            assert_eq!(frac & 0xFFFF, 50_979);
            assert_eq!(pos, 3_277);
            assert_eq!(
                (pos, frac),
                (
                    R603AH_52A5A0_SLOT_F6[3][s] as i32,
                    R603AH_52A5A0_SLOT_F7[3][s] as i32
                )
            );
        }
        assert_eq!(r603ah_52a5a0_tile_offset(0, 0, 96), 0);
        assert_eq!(r603ah_52a5a0_tile_offset(80, 0, 96), 40);
        assert_eq!(r603ah_52a5a0_tile_offset(0, 80, 96), 3840);
        assert_eq!(r603ah_52a5a0_tile_offset(80, 80, 96), 3880);
        assert_eq!(r603ah_52a5a0_slot_base(0), 0x0089_81C4);
        assert_eq!(r603ah_52a5a0_slot_base(1), 0x0089_82AC);
        assert_eq!(r603ah_52a5a0_slot_base(2), 0x0089_8394);
    }

    #[test]
    fn r644_v6_4e3610_dump_code_oracle_x87_single_nodes() {
        // Round644 group6 observed-state oracle (build/recon/round644/v6/):
        // pairfinal's own 0x4E3610 bytes executed in Unicorn on pairfinal's
        // memory with a scratch a1 (pos a1[2..4]=(0,0,1), translation
        // a1[14..16]=(0,0,10)), a5 matrix diag(1,1,0)+identity, a2..a4=0,
        // a6=0xFF804020, a7=0.5, a8=0.5, a9=2.0, a10=0.25, a11=-0.4.
        // v64=11 segments, v65=12 ring points; all clip=0 so 11 nodes were
        // written at 0x53ddca0..0x53de4e0 (0xC0 bytes per aligned bump).
        const RING0: [[u32; 8]; 12] = [
            [
                0x44F00000, 0x44888AEC, 0x41200000, 0x3DCCCCCD, 0xFF804020, 0x0, 0x0, 0x3F400000,
            ],
            [
                0x44F4E38B, 0x44871B70, 0x41200000, 0x3DCCCCCD, 0xFF804020, 0x0, 0x3DBA2E8C,
                0x3F400000,
            ],
            [
                0x44F839BA, 0x448341A7, 0x41200000, 0x3DCCCCCD, 0xFF804020, 0x0, 0x3E3A2E8C,
                0x3F400000,
            ],
            [
                0x44F8F35C, 0x447C6D1B, 0x41200000, 0x3DCCCCCD, 0xFF804020, 0x0, 0x3E8BA2E9,
                0x3F400000,
            ],
            [
                0x44F6D580, 0x44732819, 0x41200000, 0x3DCCCCCD, 0xFF804020, 0x0, 0x3EBA2E8C,
                0x3F400000,
            ],
            [
                0x44F28C30, 0x446DA5B3, 0x41200000, 0x3DCCCCCD, 0xFF804020, 0x0, 0x3EE8BA2F,
                0x3F400000,
            ],
            [
                0x44ED73D0, 0x446DA5B3, 0x41200000, 0x3DCCCCCD, 0xFF804020, 0x0, 0x3F0BA2E9,
                0x3F400000,
            ],
            [
                0x44E92A80, 0x44732819, 0x41200000, 0x3DCCCCCD, 0xFF804020, 0x0, 0x3F22E8BA,
                0x3F400000,
            ],
            [
                0x44E70CA4, 0x447C6D1B, 0x41200000, 0x3DCCCCCD, 0xFF804020, 0x0, 0x3F3A2E8C,
                0x3F400000,
            ],
            [
                0x44E7C646, 0x448341A7, 0x41200000, 0x3DCCCCCD, 0xFF804020, 0x0, 0x3F51745D,
                0x3F400000,
            ],
            [
                0x44EB1C76, 0x44871B70, 0x41200000, 0x3DCCCCCD, 0xFF804020, 0x0, 0x3F68BA2F,
                0x3F400000,
            ],
            [
                0x44F00000, 0x44888AEC, 0x41200000, 0x3DCCCCCD, 0xFF804020, 0x0, 0x3F800000,
                0x3F400000,
            ],
        ];
        const RING416: [[u32; 8]; 12] = [
            [
                0x44F00000, 0x44A3ABB0, 0x41200000, 0x3DCCCCCD, 0x0, 0x0, 0x0, 0xBE800000,
            ],
            [
                0x4501C715, 0x449DEDBE, 0x41200000, 0x3DCCCCCD, 0x0, 0x0, 0x3DBA2E8C, 0xBE800000,
            ],
            [
                0x45087374, 0x448E869D, 0x41200000, 0x3DCCCCCD, 0x0, 0x0, 0x3E3A2E8C, 0xBE800000,
            ],
            [
                0x4509E6B8, 0x4474B46B, 0x41200000, 0x3DCCCCCD, 0x0, 0x0, 0x3E8BA2E9, 0xBE800000,
            ],
            [
                0x4505AB01, 0x444FA064, 0x41200000, 0x3DCCCCCD, 0x0, 0x0, 0x3EBA2E8C, 0xBE800000,
            ],
            [
                0x44FA30C2, 0x443996CB, 0x41200000, 0x3DCCCCCD, 0x0, 0x0, 0x3EE8BA2F, 0xBE800000,
            ],
            [
                0x44E5CF3F, 0x443996CA, 0x41200000, 0x3DCCCCCD, 0x0, 0x0, 0x3F0BA2E9, 0xBE800000,
            ],
            [
                0x44D4A9FF, 0x444FA063, 0x41200000, 0x3DCCCCCD, 0x0, 0x0, 0x3F22E8BA, 0xBE800000,
            ],
            [
                0x44CC3290, 0x4474B46B, 0x41200000, 0x3DCCCCCD, 0x0, 0x0, 0x3F3A2E8C, 0xBE800000,
            ],
            [
                0x44CF1918, 0x448E869D, 0x41200000, 0x3DCCCCCD, 0x0, 0x0, 0x3F51745D, 0xBE800000,
            ],
            [
                0x44DC71D6, 0x449DEDBF, 0x41200000, 0x3DCCCCCD, 0x0, 0x0, 0x3F68BA2F, 0xBE800000,
            ],
            [
                0x44F00001, 0x44A3ABB0, 0x41200000, 0x3DCCCCCD, 0x0, 0x0, 0x3F800000, 0xBE800000,
            ],
        ];
        let mut ring0 = Vec::new();
        let mut ring416 = Vec::new();
        for row in RING0 {
            for w in row {
                ring0.extend_from_slice(&w.to_le_bytes());
            }
        }
        for row in RING416 {
            for w in row {
                ring416.extend_from_slice(&w.to_le_bytes());
            }
        }
        // v54 is the 832-byte local: ring0 at +0, ring416 at +416; the
        // 32-byte gaps +384 and +800 stay zero in the oracle capture.
        let mut v54 = vec![0u8; 832];
        v54[0..384].copy_from_slice(&ring0);
        v54[416..800].copy_from_slice(&ring416);
        assert_eq!(r603ah_fnv1a64(&v54), 0x4537_26CF_ACE0_C41E);
        assert_eq!(r603ah_fnv1a64(&ring0), 0x89D9_1D00_0B5F_D8F5);
        assert_eq!(r603ah_fnv1a64(&ring416), 0x1221_963A_93D9_7AEE);

        // The three corrected helpers reproduce the oracle vertices.
        assert_eq!(r603ah_4e3610_sample_count(1.0), 11);
        assert_eq!(r603ah_4e3610_fade(0.5, 2.0).to_bits(), 0x3F80_0000);
        assert_eq!(r603ah_4e3610_alpha_scale(1.0, 0.0).to_bits(), 0x3F80_0000);
        assert_eq!(r603ah_4e3610_scale_argb(0xFF80_4020, 1.0), 0xFF80_4020);
        // A separate capture-1 probe (a5=identity, a9=5, a7=1, a8=0.1) showed
        // the old f64 projection giving ring0[1].x=0x4A9C7FB6 and ring0[4].y=
        // 0xCABD75BB; the f32 dump-code oracle gives 0x4A9C7FB5 / 0xCABD75BA.
        let vp0 = r603ah_viewport(0);
        let sx0 = f32::from_bits(R603AH_4E3610_PROJ_BITS[0][0]);
        let sy0 = f32::from_bits(R603AH_4E3610_PROJ_BITS[0][1]);
        // RING0[1] is project(v55[1] = (0.27032,-0.42063,10), inv_w=0.1).
        let v55_1 = [
            f32::from_bits(0x3E8A_6771),
            f32::from_bits(0xBED7_5C63),
            f32::from_bits(0x4120_0000),
        ];
        let iw = f32::from_bits(0x3DCC_CCCD);
        let (px, py) = r603ah_4e3610_project(v55_1[0], v55_1[1], iw, &vp0, sx0, sy0);
        assert_eq!(px.to_bits(), RING0[1][0]);
        assert_eq!(py.to_bits(), RING0[1][1]);
        for i in 0..12 {
            assert_eq!(
                r603ah_4e3610_clip_mask(
                    f32::from_bits(RING0[i][0]),
                    f32::from_bits(RING0[i][1]),
                    f32::from_bits(RING0[i][3]),
                    &vp0
                ),
                0
            );
            assert_eq!(RING0[i][5], 0);
        }

        // 11 nodes were written; each node has next=v62 (previous node),
        // word+4=0/word+6=195, the 4 vertex pointers, +24=&unk_8AA3AC and
        // depth = max(vertex z) + a11 = 10 - 0.4 = 9.6 (0x4119999A).
        assert_eq!(0x53DE_420u32 - 0x53DD_CA0, 10 * 0xC0); // node 10
        assert_eq!(0x53DE_4E0u32 - 0x53DD_CA0, 11 * 0xC0); // arena cursor
        let node0 = [
            0u32,
            0x00C3_0000,
            0x53DD_CE0,
            0x53DD_D00,
            0x53DD_D20,
            0x53DD_D40,
            0x008A_A3AC,
            0x4119_999A,
        ];
        assert_eq!(node0[1] & 0xFFFF, 0);
        assert_eq!(node0[1] >> 16, 195);
        assert_eq!(node0[6], 0x008A_A3AC);
        assert_eq!(node0[7], 0x4119_999A);
        // Node vertex order: v80=ring416[i+1], v81=ring416[i], v82=ring0[i],
        // v83=ring0[i+1]; for i=0 the first copy equals RING416[1].
        assert_eq!(RING416[1][0], 0x4501_C715);
        assert_eq!(RING416[1][1], 0x449D_EDBE);
        assert_eq!(RING416[0][0], 0x44F0_0000);
    }
}
