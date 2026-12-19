//! Retail 4.50 function alignment batch 245.
//!
//! Every entry starts from an untouched, non-library, non-thunk,
//! `decompiled_ok` row in `docs/data/function_inventory.json` whose Hex-Rays
//! body exists as `.c` in `re/decompiled/all/`.  The helpers below port the
//! deterministic arithmetic, state transitions and dispatch rules stated by
//! those bodies.  Anything that ends in a Windows call, a file/network
//! operation, or engine callbacks that this batch does not model is reported
//! as `partial` in `build/recon/ledger_snippets/p2-r86.md`.
//!
//! Float constants were decoded from the retail image (`re/ida/bin/nfs4.exe`),
//! for example `0x59BD18`=0.5, `0x59BD20`=0.25, `0x59E2CB`=1/30,
//! `0x59EED5`=0.5d, `0x59EEDD`=-0.5d, `0x59EF1D`=6.0d, `0x59EF25`=-3.0d.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]

// ---------------------------------------------------------------------------
// 0x005008C0: per-wheel suspension contact counter and grip loss floor
// ---------------------------------------------------------------------------

/// `sub_5008C0` @ `0x005008C0`: `*(u32*)(a1+1260)` advances by 1 when the
/// wheel is airborne (`*(u32*)(a2+40) != 0`) and by 2 while grounded.
pub fn sub_5008c0_step_counter(mode: u32, counter: u32) -> u32 {
    counter.wrapping_add(if mode != 0 { 1 } else { 2 })
}

/// `sub_5008C0` grip floor: `0.95 - 0.25 * profile` clamped to at least 0.5
/// (`flt_59BCA0`=0.95, `flt_59BC9C`=0.25, `flt_59BCA4`=0.5).
pub fn sub_5008c0_grip_loss(profile: f32) -> f32 {
    let v = 0.95f32 - 0.25f32 * profile;
    if v < 0.5f32 {
        0.5f32
    } else {
        v
    }
}

// ---------------------------------------------------------------------------
// 0x00500AD0: track-frame vector magnitude and longitudinal drag reduction
// ---------------------------------------------------------------------------

/// `sub_500AD0` @ `0x00500AD0`: `sqrt((a2+0x1C)^2 + (a2+0x24)^2)` computed on
/// the x87 stack in that order.
pub fn sub_500ad0_magnitude(along: f32, lateral: f32) -> f32 {
    let a = along * along;
    let b = lateral * lateral;
    (b + a).sqrt()
}

/// `sub_500AD0` `v24 = v24 - v24 * *(float*)(a1+538h)`.
pub fn sub_500ad0_reduced_limit(limit: f32, drag: f32) -> f32 {
    let scaled = limit * drag;
    limit - scaled
}

// ---------------------------------------------------------------------------
// 0x005014E0: slip-dependent load scaling and lateral degradation
// ---------------------------------------------------------------------------

/// `sub_5014E0` @ `0x005014E0`: load is scaled by
/// `1 - ((a1+56C + a1+574) * 0.5 * 0.25)` (positive) or
/// `1 - ((a1+568 + a1+570) * 0.5 * 0.25)` (negative) — `dbl_59BD18`=0.5 and
/// `dbl_59BD20`=0.25.
pub fn sub_5014e0_load_scale(load: f32, slip_sum: f32) -> f32 {
    let k = slip_sum * 0.5f32 * 0.25f32;
    load * (1.0f32 - k)
}

/// `sub_5014E0` lateral floor:
/// `max(0.85 - abs(angle) * 0.0056, 0.55)` (`flt_59BD2C`=0.85,
/// `flt_59BD28`=0.0056, `flt_59BD30`=0.55).
pub fn sub_5014e0_lateral_scale(angle_abs: f32) -> f32 {
    let v = 0.85f32 - angle_abs * 0.0056f32;
    if v < 0.55f32 {
        0.55f32
    } else {
        v
    }
}

// ---------------------------------------------------------------------------
// 0x005029B0: motion gates and low-speed suspension damping
// ---------------------------------------------------------------------------

/// `sub_5029B0` @ `0x005029B0` gate: both `*(float*)(a1+1360) < 0.5` and
/// `*(float*)(a1+1356) < 0.85` skip the high-speed branch; the branch runs
/// only when both are at least those constants (bits 0x3F000000 / 0x3F59999A).
pub fn sub_5029b0_speed_gate(speed_ratio: f32, load_ratio: f32) -> bool {
    !(speed_ratio < 0.5f32 || load_ratio < 0.85f32)
}

/// `sub_5029B0`: while `abs(*(float*)(a1+464)) < 4.0` and byte `+1107 == 0`,
/// `*(float*)(a1+444) *= 0.95` (`flt_59BE00`=4.0, `flt_59BE04`=0.95).
pub fn sub_5029b0_damping_applies(height_abs: f32, flag_1107: u8) -> bool {
    height_abs < 4.0f32 && flag_1107 == 0
}

/// `sub_5029B0` damping multiplier.
pub fn sub_5029b0_damp(value: f32) -> f32 {
    value * 0.95f32
}

// ---------------------------------------------------------------------------
// 0x0050BFA0: camera look-angle clamps
// ---------------------------------------------------------------------------

/// `sub_50BFA0` @ `0x0050BFA0`: `*(float*)(a1+974h)` is clamped to
/// `[-0.25, 0.25]` (`flt_59E34F`=0.25, `flt_59E353`=-0.25).
pub fn sub_50bfa0_clamp_pitch(v: f32) -> f32 {
    if v > 0.25f32 {
        0.25f32
    } else if v < -0.25f32 {
        -0.25f32
    } else {
        v
    }
}

/// `sub_50BFA0`: `*(float*)(a1+978h)` is clamped to `[-0.3, 0.3]`
/// (`flt_59E357`=0.3, `flt_59E35B`=-0.3).
pub fn sub_50bfa0_clamp_yaw(v: f32) -> f32 {
    if v > 0.3f32 {
        0.3f32
    } else if v < -0.3f32 {
        -0.3f32
    } else {
        v
    }
}

// ---------------------------------------------------------------------------
// 0x0050C200: traffic-light colour sampling weight and packed blend
// ---------------------------------------------------------------------------

/// `sub_50C200` @ `0x0050C200`: a sample contributes only when its squared
/// distance is `< 16.0` (`1098907648`); the weight is
/// `0x10000 - (int)(distance * flt_59E36B * flt_59E36F)` with
/// `flt_59E36B`=0.0625 and `flt_59E36F`=65536.0.
pub fn sub_50c200_weight(sq_distance: f32) -> Option<i32> {
    if sq_distance < 16.0f32 {
        let v7 = (sq_distance * 0.0625f32 * 65_536.0f32) as i32;
        Some(0x1_0000 - v7)
    } else {
        None
    }
}

/// `sub_50C200`: one sample of the 24-bit lookup colour is scaled by the
/// 16.16 weight with `>> 16` truncation and accumulated per channel.
pub fn sub_50c200_sample(color: u32, weight: i32) -> [i32; 3] {
    let r = ((color >> 16) & 0xFF) as i32;
    let g = ((color >> 8) & 0xFF) as i32;
    let b = (color & 0xFF) as i32;
    let k = 0x1_0000 - weight;
    [(r * k) >> 16, (g * k) >> 16, (b * k) >> 16]
}

/// `sub_50C200` tail: with `v11` samples, each channel sum is divided by
/// `v11` (C truncation), added to the base colour byte, clamped to 0..255 and
/// re-packed with an opaque alpha; `v11 == 0` returns the input colour.
pub fn sub_50c200_pack_blend(base_argb: u32, sums: [i32; 3], count: i32) -> u32 {
    if count == 0 {
        return base_argb;
    }
    let a = [sums[0] / count, sums[1] / count, sums[2] / count];
    let base = [
        ((base_argb >> 16) & 0xFF) as i32,
        ((base_argb >> 8) & 0xFF) as i32,
        (base_argb & 0xFF) as i32,
    ];
    let clamp = |v: i32| -> u32 {
        if v >= 0 {
            if v <= 255 {
                v as u32
            } else {
                255
            }
        } else {
            0
        }
    };
    let r = clamp(a[0] + base[0]);
    let g = clamp(a[1] + base[1]);
    let b = clamp(a[2] + base[2]);
    0xFF00_0000 | (r << 16) | (g << 8) | b
}

// ---------------------------------------------------------------------------
// 0x0051B210: network selector to session-mode mapping
// ---------------------------------------------------------------------------

/// `sub_51B210` @ `0x0051B210`: for `dword_7C4BEC >= 2`, selector 2 sets
/// `dword_826518 = 1`; selector 3 sets `dword_7C4D40 = 0`, `dword_82651C = 0`
/// and `dword_826518 = 2`; all other selectors leave the three words alone.
pub fn sub_51b210_apply_selector(
    selector: u32,
    dword_7c4d40: &mut u32,
    dword_82651c: &mut u32,
    dword_826518: &mut u32,
) {
    if selector >= 2 {
        if selector <= 2 {
            *dword_826518 = 1;
        } else if selector == 3 {
            *dword_7c4d40 = 0;
            *dword_82651c = 0;
            *dword_826518 = 2;
        }
    }
}

// ---------------------------------------------------------------------------
// 0x0051CF00: key-repeat latch (5 tick same key, 15 tick new key)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sub51cf00Repeat {
    pub last_key: u8,
    pub deadline: i32,
}

/// `sub_51CF00` @ `0x0051CF00`: zero key clears the latch.  A repeated key
/// whose `deadline >= now` is swallowed and returns key 0; otherwise the
/// deadline is `now + 5` for the same key and `now + 15` for a new key.
pub fn sub_51cf00_key_repeat(now: i32, key: u8, state: Sub51cf00Repeat) -> (u8, Sub51cf00Repeat) {
    if key == 0 || (key == state.last_key && now <= state.deadline) {
        (
            0,
            Sub51cf00Repeat {
                last_key: 0,
                deadline: 0,
            },
        )
    } else {
        let wait = if key == state.last_key { 5 } else { 15 };
        (
            key,
            Sub51cf00Repeat {
                last_key: key,
                deadline: now.wrapping_add(wait),
            },
        )
    }
}

/// `sub_51CF00`: `word_8264CE` switch: 9→1, 10→2, 11→3, 32→4; everything
/// else falls through without a menu-return action.
pub fn sub_51cf00_scan_action(code: u16) -> Option<u8> {
    match code {
        9 => Some(1),
        10 => Some(2),
        11 => Some(3),
        32 => Some(4),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// 0x00521B00: braille/terrain brush size clamp and flag nibble
// ---------------------------------------------------------------------------

/// `sub_521B00` @ `0x00521B00`: `a8` is clamped to `1..=15`
/// (`if a8>=1 { min(a8,15) } else { 1 }`).
pub fn sub_521b00_brush_size(a8: i32) -> u8 {
    a8.clamp(1, 15) as u8
}

/// `sub_521B00`: `a6 == 2` writes nibble 2 into the byte at
/// `+12308 + slot`; the other branch takes bit 0 of the `sub_5474D8`
/// counter result, keeping the high nibble.
pub fn sub_521b00_band_nibble(a6: i32, counter_bit: u32) -> u8 {
    if a6 == 2 {
        2
    } else {
        (counter_bit & 1) as u8
    }
}

// ---------------------------------------------------------------------------
// 0x00521E80: distant-vehicle range scale
// ---------------------------------------------------------------------------

/// `sub_521E80` @ `0x00521E80`: `dword_7C3D44 == 1` multiplies the range by
/// `dbl_59ED31`=0.75; `dword_7C3D44 == 0` with object kind `*v29 == 1`
/// multiplies by `flt_59ED2D`=0.3; selector 2 returns before the distance loop.
pub fn sub_521e80_range_scale(selector: u32, kind_is_one: bool, base: f32) -> f32 {
    match selector {
        0 => {
            if kind_is_one {
                base * 0.3f32
            } else {
                base
            }
        }
        1 => base * 0.75f32,
        _ => base,
    }
}

// ---------------------------------------------------------------------------
// 0x005273C0: particle popup quad geometry and hit test
// ---------------------------------------------------------------------------

/// `sub_5273C0` @ `0x005273C0`: `v18 = a5` when the float bits are non-zero,
/// otherwise `0.00001525902189669642` (= `1/65536`); the world size is
/// `a3 / v18` (and `a4 / v18`).
pub fn sub_5273c0_scale(a5_bits: u32, a3: f32) -> f32 {
    let denom = if a5_bits & 0x7FFF_FFFF != 0 {
        f32::from_bits(a5_bits)
    } else {
        0.000_015_259_021_896_696_42f32
    };
    a3 / denom
}

/// `sub_5273C0`: the four corners written into the particle slot:
/// `(cx-v, cy+v), (cx+v, cy+v), (cx+v, cy-v), (cx-v, cy-v)` with
/// `v = sin(...) * radius * (1 - 0.5*t)` (the caller supplies `v15`).
pub fn sub_5273c0_quad(cx: f32, cy: f32, v15: f32) -> [[f32; 2]; 4] {
    [
        [cx - v15, cy + v15],
        [cx + v15, cy + v15],
        [cx + v15, cy - v15],
        [cx - v15, cy - v15],
    ]
}

/// `sub_5273C0` collision gate: `abs(v29 - v25[11]) < v26 &&
/// abs(v22 - v25[12]) < v26` where `v26 = v25[13] * 0.5`.
pub fn sub_5273c0_hit(dx: f32, dy: f32, radius: f32) -> bool {
    dx.abs() < radius && dy.abs() < radius
}

// ---------------------------------------------------------------------------
// 0x0052EDB0: list navigation key classification
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sub52edb0Key {
    Enter,
    Escape,
    PageUp,
    Home,
    End,
    PageDown,
}

/// `sub_52EDB0` @ `0x0052EDB0`: low-word key codes handled by the switch:
/// 13 (`0x0D`), 27, 18688 (`0x4900`), 19200 (`0x4B00`), 19712 (`0x4D00`),
/// 20736 (`0x5100`).
pub fn sub_52edb0_classify(code: u16) -> Option<Sub52edb0Key> {
    match code {
        13 => Some(Sub52edb0Key::Enter),
        27 => Some(Sub52edb0Key::Escape),
        0x4900 => Some(Sub52edb0Key::PageUp),
        0x4B00 => Some(Sub52edb0Key::Home),
        0x4D00 => Some(Sub52edb0Key::End),
        0x5100 => Some(Sub52edb0Key::PageDown),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// 0x00542FF0: particle reflection helpers
// ---------------------------------------------------------------------------

/// `sub_542FF0` @ `0x00542FF0`: random spread `(counter >> 4) * flt_5A9D9B`
/// where `flt_5A9D9B` = `1.52587890625e-05` = 2^-16.
pub fn sub_542ff0_spread(counter: u32) -> f32 {
    ((counter >> 4) as f64 * (1.0f64 / 65536.0f64)) as f32
}

/// `sub_542FF0` x-axis reflection:
/// `v6 > bound` → `-bound`; `v6 < -bound` → `+bound`; inside unchanged.
/// The boolean is the written reset flag `*((_BYTE*)v15 + 9) = 0`.
pub fn sub_542ff0_clamp_x(delta: f32, bound: f32) -> (f32, bool) {
    if delta <= bound {
        if -bound <= delta {
            (delta, false)
        } else {
            (bound, true)
        }
    } else {
        (-bound, true)
    }
}

/// `sub_542FF0`: per-slot update only runs when `now - last > 1` (signed).
pub fn sub_542ff0_due(now: i32, last: i32) -> bool {
    now.wrapping_sub(last) > 1
}

// ---------------------------------------------------------------------------
// 0x00553340: multi-token text layout: origin and advance arithmetic
// ---------------------------------------------------------------------------

/// `sub_553340` @ `0x00553340`: `v29 = (double)*(int*)(a1+4) * *(float*)(a1+196) + a3`
/// (double product, then converted back to f32).
pub fn sub_553340_origin(base: i32, scale: f32, initial: f32) -> f32 {
    ((base as f64) * (scale as f64) + initial as f64) as f32
}

/// `sub_553340`: token advance `x = (double)*(char*)(v11+8) * *(float*)(a1+196) + x`.
pub fn sub_553340_advance(x: f32, delta_units: i8, scale: f32) -> f32 {
    ((delta_units as f64) * (scale as f64) + x as f64) as f32
}

/// `sub_553340`: newline branch: `x = (float)v23` and
/// `y = (double)(*(int*)(a1+20) + *(int*)(a1+16)) * *(float*)(a1+200) + y`.
pub fn sub_553340_newline(
    initial_x: f32,
    line_gap_a: i32,
    line_gap_b: i32,
    line_scale: f32,
    y: f32,
) -> (f32, f32) {
    let dy = ((line_gap_a.wrapping_add(line_gap_b) as f64) * (line_scale as f64) + y as f64) as f32;
    (initial_x, dy)
}

// ---------------------------------------------------------------------------
// 0x00553690: vsprintf wrapper that forwards to sub_553600
// ---------------------------------------------------------------------------

/// `sub_553690` @ `0x00553690`: formats into a 512-byte stack buffer through
/// `vsprintf_`, clears `v8 = nullptr`, then tail-calls
/// `sub_553600(a1, a2, a3, a4, v7)`.  The formatting and consumer are the two
/// abstracted operations; the buffer hand-off is modelled exactly.
pub fn sub_553690_format_forward<R>(
    render: impl FnOnce(&mut String),
    consume: impl FnOnce(i32, f32, f32, i32, &str) -> R,
    a1: i32,
    a2: f32,
    a3: f32,
    a4: i32,
) -> R {
    let mut buffer = String::with_capacity(512);
    render(&mut buffer);
    consume(a1, a2, a3, a4, buffer.as_str())
}

// ---------------------------------------------------------------------------
// 0x00554A80: RGBA5551 / RGB565 read-modify-write texel blend
// ---------------------------------------------------------------------------

/// `sub_554A80` @ `0x00554A80` 16bpp branch (`byte_5C448C == 16`):
/// `filter < 0x10000000` leaves the texel untouched; `filter >= 0xFC000000`
/// writes the filter low word; otherwise the decompiled multiply
/// `inv = (~filter >> 24)`, `spread = ((texel & 0x7E0) << 8) + (texel<<16 & 0xF8000000)
/// + (texel & 0x1F)`, 32-bit `v25 = inv * spread`, 64-bit high product for
/// the red channel, and the packed sum with `+ filter` is written as u16.
pub fn sub_554a80_blend565(texel: u16, filter: u32) -> u16 {
    if filter < 0x1000_0000 {
        return texel;
    }
    if filter >= 0xFC00_0000 {
        return filter as u16;
    }
    let inv = ((filter >> 24) ^ 0xFF) as u32;
    let p = texel as u32;
    let v24 = ((p << 16) & 0xFFFF_0000) | (p & 0xFF);
    let spread = ((p & 0x7E0) << 8) + (v24 & 0xF800_001F);
    let v25 = inv.wrapping_mul(spread);
    let prod64 = (inv as u64) * (spread as u64);
    let low = ((v25 >> 8) & 0x1F)
        .wrapping_add((v25 >> 16) & 0x7E0)
        .wrapping_add((((prod64 >> 32) as u32) << 8) & 0xF800)
        .wrapping_add(filter);
    low as u16
}

// ---------------------------------------------------------------------------
// 0x005588C0: 64-entry fd_set push and 25 ms select timeout
// ---------------------------------------------------------------------------

/// `sub_5588C0` @ `0x005588C0`: append only when `fd_count < 0x40`, then
/// increment the count.
pub fn sub_5588c0_fd_push(count: &mut usize, fds: &mut [u32; 64], fd: u32) -> bool {
    if *count < 0x40 {
        fds[*count] = fd;
        *count += 1;
        true
    } else {
        false
    }
}

/// `sub_5588C0`: `timeout.tv_sec = 0; timeout.tv_usec = 25000;` before the
/// non-blocking `select`.
pub const SUB_5588C0_SELECT_TIMEOUT: (i32, i32) = (0, 25_000);

/// `sub_5588C0`: an except fd marks the transport failed (`+40 = 0`), a
/// writable fd marks it connected (`+40 = 1`); the connection is then cleared.
pub fn sub_5588c0_connection_status(except_set: bool, write_set: bool) -> Option<u32> {
    if except_set {
        Some(0)
    } else if write_set {
        Some(1)
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// 0x0055D2D0: file-request flag packing for case 0 / case 6 / case 9
// ---------------------------------------------------------------------------

/// `sub_55D2D0` @ `0x0055D2D0` case 0: the 6-bit request flags become the
/// low word passed to `sub_55D160`: bit0 sets low=5 and the extra boolean;
/// otherwise low=3, bit1 upgrades it to 19 and bit2 ORs 0x20.  Bits 3..5 set
/// high-byte bits 0x8, 0x1 and 0x2 respectively (0x800/0x100/0x200).
pub fn sub_55d2d0_request_flags(flags: u8) -> (u16, bool) {
    let (mut low, special) = if flags & 1 != 0 {
        (5u16, true)
    } else {
        let mut low = 3u16;
        if flags & 2 != 0 {
            low = 19;
        }
        if flags & 4 != 0 {
            low |= 0x20;
        }
        (low, false)
    };
    if flags & 8 != 0 {
        low |= 0x800;
    }
    if flags & 0x10 != 0 {
        low |= 0x100;
    }
    if flags & 0x20 != 0 {
        low |= 0x200;
    }
    (low, special)
}

/// `sub_55D2D0`: fixed requests used by the other cases — case 6 calls
/// `sub_55D160(..., 5, 1)` and case 9 calls `sub_55D160(..., 2053, 1)`.
pub fn sub_55d2d0_fixed_request(case_id: u32) -> Option<u16> {
    match case_id {
        6 => Some(5),
        9 => Some(2053),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// 0x0056A178: decimal parser helper (digit classification and accumulator)
// ---------------------------------------------------------------------------

/// `sub_56A178` @ `0x0056A178`: the parser tests `IsTable[c+1] & 0x20` for
/// decimal digits, `-1` as EOF, `46` as '.', `101/69` as exponents.
pub fn sub_56a178_is_digit(c: i32) -> bool {
    (b'0' as i32..=b'9' as i32).contains(&c)
}

/// `sub_56A178`: `HIWORD(v30) = 10 * HIWORD(v30) + c - 48` for the integer
/// accumulator in the 0x10-flag path.
pub fn sub_56a178_accumulate(acc: i32, digit: i32) -> i32 {
    acc.wrapping_mul(10).wrapping_add(digit - 48)
}

/// `sub_56A178`: `if (v25 == 45) v30 = -v30;` after a complete parse.
pub fn sub_56a178_signed(acc: i32, negative: bool) -> i32 {
    if negative {
        acc.wrapping_neg()
    } else {
        acc
    }
}

// ---------------------------------------------------------------------------
// 0x0056F2D0: MPEG audio bit-reservoir reader
// ---------------------------------------------------------------------------

/// `sub_56F2D0` @ `0x0056F2D0`: `dword_5C72AC = dword_9EA9E8 * (dword_9EC2EC >> 24)`.
pub fn sub_56f2d0_initial_scale(parameter: u32, state: u32) -> u32 {
    parameter.wrapping_mul(state >> 24)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sub56f2d0Shift {
    /// Low byte `<= 9`: already a bit length, no extra shift/table reload.
    Direct,
    /// `0x10..0x20`: shift 6 and re-read `dword_9EB2E8[HIBYTE(v3)]`.
    SixWithTable,
    /// `0x20..0x30`: shift 6 and force the low code bits to 0x10.
    SixForced,
    /// `0x0A..0x10`: shift 9 and re-read `dword_9EAEE8[HIBYTE(v3)]`.
    NineWithTable,
    /// `>= 0x30`: loop termination.
    End,
}

/// `sub_56F2D0`: first-table code classification (low byte of the
/// `dword_9EB6E8[v3 >> 23]` entry) into the shift/reload cases.
pub fn sub_56f2d0_shift_kind(code: u8) -> Sub56f2d0Shift {
    if code <= 9 {
        Sub56f2d0Shift::Direct
    } else if code < 0x20 {
        if code >= 0x10 {
            Sub56f2d0Shift::SixWithTable
        } else {
            Sub56f2d0Shift::NineWithTable
        }
    } else if code >= 0x30 {
        Sub56f2d0Shift::End
    } else {
        Sub56f2d0Shift::SixForced
    }
}

/// `sub_56F2D0`: after a symbol is consumed, the stored value is
/// `*(int*)((char*)&dword_9EA9E8 + v13) * (v7 >> 22)` and the table index
/// is `(HIWORD(v7) & 0x3F) + v6`.
pub fn sub_56f2d0_store_value(parameter: u32, table_entry: u32) -> u32 {
    parameter.wrapping_mul(table_entry >> 22)
}

// ---------------------------------------------------------------------------
// 0x0056FEE0: UDP listener setup: non-blocking command and bind gate
// ---------------------------------------------------------------------------

/// `sub_56FEE0` @ `0x0056FEE0`: `ioctlsocket(a4, -2147195266, &argp)` —
/// the literal is `0x8004667E`, `FIONBIO`.
pub const SUB_56FEE0_FIONBIO: i32 = 0x8004_667E_u32 as i32;

/// `sub_56FEE0`: the failure branch is taken when
/// `bind()!=0 || getsockname()!=0 || namelen != updated length`.
pub fn sub_56fee0_bind_ok(
    bind_result: i32,
    getsockname_result: i32,
    requested_len: i32,
    updated_len: i32,
) -> bool {
    bind_result == 0 && getsockname_result == 0 && requested_len == updated_len
}

/// `sub_56FEE0`: `sub_545990(aSocket, 5408, dword_5C3998)` allocates the
/// listener structure of 5408 bytes.
pub const SUB_56FEE0_LISTENER_BYTES: i32 = 5408;

// ---------------------------------------------------------------------------
// 0x0050BDD0: steering-rate clamp and angle integration
// ---------------------------------------------------------------------------

/// `sub_50BDD0` @ `0x0050BDD0`: rate is
/// `float(*(float*)(a1+43C) * flt_59E307) + count * 0.1d` clamped to
/// `[-0.5, 0.5]` (`flt_59E307`=0.033333335f, `dbl_59E30F`=0.1d,
/// `flt_59E317`=0.5, `flt_59E31B`=-0.5).
pub fn sub_50bdd0_rate(rate: f32, count: i32) -> f32 {
    let scaled = (rate * 0.033_333_335f32) as f64;
    let v = (scaled + count as f64 * 0.1f64) as f32;
    v.clamp(-0.5f32, 0.5f32)
}

/// `sub_50BDD0`: when byte `+1109` is non-zero, the already clamped rate is
/// clamped again to `[-0.05, 0.05]` (`flt_59E31F`=0.05, `flt_59E323`=-0.05).
pub fn sub_50bdd0_tighten(rate: f32, tight: bool) -> f32 {
    if tight {
        rate.clamp(-0.05f32, 0.05f32)
    } else {
        rate
    }
}

/// `sub_50BDD0`: `*(float*)(a1+994h) += elapsed * 0.25d * rate`
/// (`dbl_59E327`=0.25), followed by the same +/-1 normalisation loops.
pub fn sub_50bdd0_integrate(angle: f32, rate: f32, elapsed: i32) -> f32 {
    let delta = (elapsed as f64 * 0.25f64 * rate as f64) as f32;
    let mut v = angle + delta;
    if !v.is_finite() {
        return v;
    }
    while v > 1.0f32 {
        v += -1.0f32;
    }
    while v < -1.0f32 {
        v += 1.0f32;
    }
    v
}

// ---------------------------------------------------------------------------
// 0x005203D0: side-list visibility gate (speed 500..600 hidden)
// ---------------------------------------------------------------------------

/// `sub_5203D0` @ `0x005203D0`: for the second list,
/// `v12 = *(u32*)(*(u32*)(v37+134)+20)`; `v35 = v12 < 500 || v12 > 599`.
/// Rows with `v35` draw the dimmed (`-256`) separation line as well.
pub fn sub_5203d0_should_draw_side(code_at_20: i32) -> bool {
    code_at_20 < 500 || code_at_20 > 599
}

// ---------------------------------------------------------------------------
// 0x0053B610: online time fields (days, hours, minutes) from seconds
// ---------------------------------------------------------------------------

/// `sub_53B610` @ `0x0053B610`: for `seconds >= flt_5A98E0` (0.01f),
/// `days=(int)(seconds * flt_5A98E4)`,
/// `hours=(int)(seconds * flt_5A98E8)`,
/// `minutes=(int)((seconds - hours * flt_5A98EC) * dbl_5A98F0)` with
/// `flt_5A98E4`=1.1574074051168282e-05, `flt_5A98E8`=0.00027777778450399637,
/// `flt_5A98EC`=3600.0, `dbl_5A98F0`=0.016666666666666666.
pub fn sub_53b610_duration(seconds: f64) -> (i32, i32, i32) {
    if seconds >= 0.01f32 as f64 {
        let days = (seconds * 1.157_407_405_116_828_2e-05_f32 as f64) as i32;
        let hours = (seconds * 0.000_277_777_784_503_996_37_f32 as f64) as i32;
        let minutes = ((seconds - hours as f64 * 3600.0f64) * 0.016_666_666_666_666_666_f64) as i32;
        (days, hours, minutes)
    } else {
        (0, 0, 0)
    }
}

/// `sub_53B610`: both the created-days and online-days accumulators are
/// replaced by 99 when they exceed 3560.
pub fn sub_53b610_cap_days(days: i32) -> i32 {
    if days > 3560 {
        99
    } else {
        days
    }
}

// ---------------------------------------------------------------------------
// 0x005405E0: logo QFS path mode and table offset
// ---------------------------------------------------------------------------

/// `sub_5405E0` @ `0x005405E0`: the special `"%s%s.qfs"` branch is selected
/// only when `dword_8B1B94 == 0 && HIWORD(dword_5C37DE) == 2`.
pub fn sub_5405e0_special_path(byte_8b1b94: u32, hiword_5c37de: u16) -> bool {
    byte_8b1b94 == 0 && hiword_5c37de == 2
}

/// `sub_5405E0`: the per-index suffix table is addressed by `6 * index`
/// (`v3 = 6 * dword_5C3758`, used for both `aHsv91[v3]` and `aCcor1[v3]`).
pub fn sub_5405e0_path_offset(index: i32) -> usize {
    index.wrapping_mul(6) as usize
}

// ---------------------------------------------------------------------------
// 0x0054ECD0: one-time window class registration gate
// ---------------------------------------------------------------------------

/// `sub_54ECD0` @ `0x0054ECD0`: `if (++dword_5C4340 != 1) goto LABEL_4` —
/// only the transition 0 -> 1 registers the window class.
pub fn sub_54ecd0_is_first_register(previous_count: u32) -> bool {
    previous_count.wrapping_add(1) == 1
}

/// `sub_54ECD0`: `WNDCLASSA.style = 11`, and the cursor resource id is
/// `0x7F00` (`LoadCursorA(nullptr, (LPCSTR)0x7F00)`).
pub const SUB_54ECD0_WINDOW_CLASS_STYLE: u32 = 11;
pub const SUB_54ECD0_CURSOR_ID: usize = 0x7F00;

// ---------------------------------------------------------------------------
// 0x00556A60: MP3 intensity-stereo block offsets and flag bytes
// ---------------------------------------------------------------------------

/// `sub_556A60` @ `0x00556A60`: when `dword_9EC2EC >= 0` the luma flags are
/// `HIBYTE(dword_9EC2EC)` (`(u32 >> 24)`); otherwise the `sub_5567B0(1)`
/// branch has no deterministic value in the decompiled body.
pub fn sub_556a60_luma_flags(header: i32) -> Option<u8> {
    if header >= 0 {
        Some(((header as u32) >> 24) as u8)
    } else {
        None
    }
}

/// `sub_556A60`: after the two `sub_556810` reads the block base advances by
/// `4 * half_width * v7 + 4 * (v8 >> 1)`.
pub fn sub_556a60_base_shift(half_width: usize, rows: usize, v8: u32) -> usize {
    4usize
        .wrapping_mul(half_width)
        .wrapping_mul(rows)
        .wrapping_add(4usize.wrapping_mul((v8 >> 1) as usize))
}

/// `sub_556A60`: flag bits 1/2/4/8 place the block at
/// `0`, `16`, `32*half_width`, `32*half_width+16` inside the plane buffer;
/// bits 0x10/0x20 go to `sub_556950` chroma paths instead.
pub fn sub_556a60_block_offset(flag_bit: u32, half_width: usize) -> Option<usize> {
    match flag_bit {
        1 => Some(0),
        2 => Some(16),
        4 => Some(32usize.wrapping_mul(half_width)),
        8 => Some(32usize.wrapping_mul(half_width).wrapping_add(16)),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// 0x00577360: packet buffer size from bit depth, sample rate and limits
// ---------------------------------------------------------------------------

/// `sub_577360` @ `0x00577360`: `v24 = max(a4, 6, byte30)`;
/// `v5 = (1 << a3) / 2 - 1`; `v21 = 256` when `byte31 != 0` else `512`;
/// `v6 = (v24 + 21) & 0xFC`;
/// `result = v21 + v6 * (v5 + (1 << a3) / 2) + 176`.
pub fn sub_577360_buffer_size(a4: i32, byte30: u8, byte31: u8, shift: u8) -> i32 {
    let mut v24 = a4;
    if v24 < 6 {
        v24 = 6;
    }
    if byte30 as i32 > v24 {
        v24 = byte30 as i32;
    }
    let one = 1i32 << shift;
    let v5 = one / 2 - 1;
    let v21 = if byte31 == 0 { 512i32 } else { 256i32 };
    let v6 = (v24 + 21) & 0xFC;
    v21.wrapping_add(v6.wrapping_mul(v5 + one / 2))
        .wrapping_add(176)
}

// ---------------------------------------------------------------------------
// 0x0056B140: strip blit stride and callback selection
// ---------------------------------------------------------------------------

/// `sub_56B140` @ `0x0056B140`: `stride = (byte_5C6CFC[*v4 & 0x7F] + 1) & 0xFE`;
/// the source span is `v14 = (stride * height) >> 3` where
/// `height = *(int*)(v4+2) >> 16`.
pub fn sub_56b140_stride(table_byte: u8) -> u32 {
    ((table_byte as u32).wrapping_add(1)) & 0xFE
}

/// `sub_56B140`: `(stride * height) >> 3` (arithmetic shift of the signed
/// high word).
pub fn sub_56b140_row_bytes(stride: u32, height: i32) -> i32 {
    (stride as i32).wrapping_mul(height) >> 3
}

/// `sub_56B140`: the blit callback pointer is chosen from `byte_5C448C`:
/// 4→`a1+0`, 8→`a1+4`, 15→`a1+8`, 16→`a1+12`, 24→`a1+16`, 32→`a1+20`;
/// every other depth leaves the decompiled callback selection empty.
pub fn sub_56b140_blit_callback_offset(bpp: u8) -> Option<usize> {
    match bpp {
        4 => Some(0),
        8 => Some(4),
        15 => Some(8),
        16 => Some(12),
        24 => Some(16),
        32 => Some(20),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// 0x00541920: menu backdrop index and grey level selection
// ---------------------------------------------------------------------------

/// `sub_541920` @ `0x00541920`: `next = dword_5C3758 + 1`;
/// if `sub_505380()` returns non-zero the index wraps at 33, otherwise at 29.
pub fn sub_541920_advance_index(old: u32, wrapped_at_33: bool) -> u32 {
    let next = old.wrapping_add(1);
    if wrapped_at_33 {
        if next >= 33 {
            0
        } else {
            next
        }
    } else if next >= 29 {
        0
    } else {
        next
    }
}

/// `sub_541920`: `dword_5C37F0` 5 or 8 selects levels 125/125, everything
/// else selects 255/255.
pub fn sub_541920_grey_levels(mode: u32) -> (u32, u32) {
    if mode == 5 || mode == 8 {
        (125, 125)
    } else {
        (255, 255)
    }
}

// ---------------------------------------------------------------------------
// 0x00558C40: UDP datagram data size and allocation size
// ---------------------------------------------------------------------------

/// `sub_558C40` @ `0x00558C40`: `v6 = WSAData.iMaxUdpDg != 0 ?
/// iMaxUdpDg - 2 : 1024`, stored at `+4` as the payload capacity word.
pub fn sub_558c40_datagram_capacity(max_udp_dg: u16) -> u16 {
    if max_udp_dg != 0 {
        max_udp_dg - 2
    } else {
        1024
    }
}

/// `sub_558C40`: `result = a3 + 14` (a3 is passed to `sub_545990(aTcpdata, result, ...)`).
pub fn sub_558c40_alloc_size(a3: i32) -> i32 {
    a3.wrapping_add(14)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suspension_counter_and_grip_floor_match_sub_5008c0() {
        assert_eq!(sub_5008c0_step_counter(0, 10), 12);
        assert_eq!(sub_5008c0_step_counter(1, 10), 11);
        assert_eq!(sub_5008c0_step_counter(0xFFFF_FFFF, 0), 1);
        assert_eq!(sub_5008c0_grip_loss(0.0).to_bits(), 0x3F73_3333);
        assert_eq!(sub_5008c0_grip_loss(1.0).to_bits(), 0x3F33_3333);
        assert_eq!(sub_5008c0_grip_loss(2.0).to_bits(), 0x3F00_0000);
    }

    #[test]
    fn track_frame_magnitude_and_drag_match_sub_500ad0() {
        assert_eq!(sub_500ad0_magnitude(4.0, 3.0).to_bits(), 0x40A0_0000);
        assert_eq!(sub_500ad0_magnitude(0.0, 0.0), 0.0);
        assert_eq!(sub_500ad0_magnitude(3.0, 4.0).to_bits(), 0x40A0_0000);
        assert_eq!(sub_500ad0_reduced_limit(1.5, 0.2).to_bits(), 0x3F99_999A);
    }

    #[test]
    fn slip_load_and_lateral_scale_match_sub_5014e0() {
        assert_eq!(sub_5014e0_load_scale(100.0, 4.0).to_bits(), 0x4248_0000);
        assert_eq!(sub_5014e0_load_scale(100.0, 8.0).to_bits(), 0);
        assert_eq!(sub_5014e0_lateral_scale(0.0).to_bits(), 0x3F59_999A);
        assert_eq!(sub_5014e0_lateral_scale(20.0).to_bits(), 0x3F3C_ED92);
        assert_eq!(sub_5014e0_lateral_scale(100.0).to_bits(), 0x3F0C_CCCD);
    }

    #[test]
    fn speed_gate_and_damping_match_sub_5029b0() {
        assert!(sub_5029b0_speed_gate(0.5, 0.85));
        assert!(!sub_5029b0_speed_gate(0.49, 0.85));
        assert!(!sub_5029b0_speed_gate(0.5, 0.84));
        assert!(sub_5029b0_damping_applies(3.999, 0));
        assert!(!sub_5029b0_damping_applies(4.0, 0));
        assert!(!sub_5029b0_damping_applies(1.0, 1));
        assert_eq!(sub_5029b0_damp(100.0).to_bits(), 0x42BE_0000);
    }

    #[test]
    fn angle_clamps_match_sub_50bfa0() {
        assert_eq!(sub_50bfa0_clamp_pitch(0.9), 0.25);
        assert_eq!(sub_50bfa0_clamp_pitch(-0.9), -0.25);
        assert_eq!(sub_50bfa0_clamp_pitch(0.1), 0.1);
        assert_eq!(sub_50bfa0_clamp_yaw(0.9), 0.3);
        assert_eq!(sub_50bfa0_clamp_yaw(-0.9), -0.3);
        assert_eq!(sub_50bfa0_clamp_yaw(-0.1), -0.1);
    }

    #[test]
    fn traffic_light_weight_and_pack_match_sub_50c200() {
        assert_eq!(sub_50c200_weight(0.0), Some(0x1_0000));
        assert_eq!(sub_50c200_weight(1.0), Some(61_440));
        assert_eq!(sub_50c200_weight(16.0), None);
        assert_eq!(sub_50c200_weight(20.0), None);
        assert_eq!(sub_50c200_sample(0xAA_BBCC, 0xE000), [0x15, 0x17, 0x19]);
        assert_eq!(
            sub_50c200_pack_blend(0x8010_2030, [30, 60, 90], 3),
            0xFF1A_344E
        );
        assert_eq!(
            sub_50c200_pack_blend(0x00FF_FFF0, [30, 30, 30], 1),
            0xFFFF_FFFF
        );
        assert_eq!(
            sub_50c200_pack_blend(0x1234_5678, [0, 0, 0], 0),
            0x1234_5678
        );
    }

    #[test]
    fn selector_map_matches_sub_51b210() {
        let (mut d40, mut v51c, mut v518) = (9u32, 9u32, 9u32);
        sub_51b210_apply_selector(0, &mut d40, &mut v51c, &mut v518);
        assert_eq!((d40, v51c, v518), (9, 9, 9));
        sub_51b210_apply_selector(1, &mut d40, &mut v51c, &mut v518);
        assert_eq!((d40, v51c, v518), (9, 9, 9));
        sub_51b210_apply_selector(2, &mut d40, &mut v51c, &mut v518);
        assert_eq!((d40, v51c, v518), (9, 9, 1));
        sub_51b210_apply_selector(3, &mut d40, &mut v51c, &mut v518);
        assert_eq!((d40, v51c, v518), (0, 0, 2));
        sub_51b210_apply_selector(4, &mut d40, &mut v51c, &mut v518);
        assert_eq!((d40, v51c, v518), (0, 0, 2));
    }

    #[test]
    fn key_repeat_latch_matches_sub_51cf00() {
        let init = Sub51cf00Repeat {
            last_key: 0,
            deadline: 0,
        };
        let (k, s) = sub_51cf00_key_repeat(100, 65, init);
        assert_eq!(k, 65);
        assert_eq!(s.last_key, 65);
        assert_eq!(s.deadline, 115);
        let (k, swallowed) = sub_51cf00_key_repeat(115, 65, s);
        assert_eq!(k, 0);
        assert_eq!(
            swallowed,
            Sub51cf00Repeat {
                last_key: 0,
                deadline: 0
            }
        );
        let (k, repeated_past_deadline) = sub_51cf00_key_repeat(116, 65, s);
        assert_eq!(k, 65);
        assert_eq!(repeated_past_deadline.deadline, 121);
        let (k, new_key) = sub_51cf00_key_repeat(110, 66, s);
        assert_eq!(k, 66);
        assert_eq!(
            new_key,
            Sub51cf00Repeat {
                last_key: 66,
                deadline: 125
            }
        );
        let (k, s) = sub_51cf00_key_repeat(0, 0, init);
        assert_eq!(k, 0);
        assert_eq!(s, init);
        assert_eq!(sub_51cf00_scan_action(9), Some(1));
        assert_eq!(sub_51cf00_scan_action(10), Some(2));
        assert_eq!(sub_51cf00_scan_action(11), Some(3));
        assert_eq!(sub_51cf00_scan_action(32), Some(4));
        assert_eq!(sub_51cf00_scan_action(12), None);
    }

    #[test]
    fn brush_size_and_band_nibble_match_sub_521b00() {
        assert_eq!(sub_521b00_brush_size(-5), 1);
        assert_eq!(sub_521b00_brush_size(1), 1);
        assert_eq!(sub_521b00_brush_size(15), 15);
        assert_eq!(sub_521b00_brush_size(16), 15);
        assert_eq!(sub_521b00_band_nibble(2, 0), 2);
        assert_eq!(sub_521b00_band_nibble(1, 0), 0);
        assert_eq!(sub_521b00_band_nibble(1, 3), 1);
    }

    #[test]
    fn range_scale_matches_sub_521e80() {
        assert_eq!(sub_521e80_range_scale(1, false, 4.0), 3.0);
        assert_eq!(sub_521e80_range_scale(0, true, 4.0), 1.2);
        assert_eq!(sub_521e80_range_scale(0, false, 4.0), 4.0);
        assert_eq!(sub_521e80_range_scale(2, true, 4.0), 4.0);
    }

    #[test]
    fn popup_quad_and_scale_match_sub_5273c0() {
        assert_eq!(sub_5273c0_scale(0x3F80_0000, 3.0), 3.0);
        assert_eq!(sub_5273c0_scale(0x3D00_0000, 3.0), 96.0);
        assert_eq!(sub_5273c0_scale(0, 1.0 / 65536.0).to_bits(), 0x3F7F_FF00);
        assert_eq!(
            sub_5273c0_quad(10.0, 20.0, 2.0),
            [[8.0, 22.0], [12.0, 22.0], [12.0, 18.0], [8.0, 18.0]]
        );
        assert!(sub_5273c0_hit(4.0, -4.0, 5.0));
        assert!(!sub_5273c0_hit(4.9, -5.0, 5.0));
    }

    #[test]
    fn key_classification_matches_sub_52edb0() {
        assert_eq!(sub_52edb0_classify(13), Some(Sub52edb0Key::Enter));
        assert_eq!(sub_52edb0_classify(27), Some(Sub52edb0Key::Escape));
        assert_eq!(sub_52edb0_classify(0x4900), Some(Sub52edb0Key::PageUp));
        assert_eq!(sub_52edb0_classify(0x4B00), Some(Sub52edb0Key::Home));
        assert_eq!(sub_52edb0_classify(0x4D00), Some(Sub52edb0Key::End));
        assert_eq!(sub_52edb0_classify(0x5100), Some(Sub52edb0Key::PageDown));
        assert_eq!(sub_52edb0_classify(0x4A00), None);
    }

    #[test]
    fn particle_reflection_matches_sub_542ff0() {
        assert_eq!(sub_542ff0_spread(0), 0.0);
        assert_eq!(sub_542ff0_spread(0x0010_0000), 1.0);
        assert_eq!(sub_542ff0_clamp_x(0.25, 0.5), (0.25, false));
        assert_eq!(sub_542ff0_clamp_x(0.75, 0.5), (-0.5, true));
        assert_eq!(sub_542ff0_clamp_x(-0.75, 0.5), (0.5, true));
        assert!(!sub_542ff0_due(2, 1));
        assert!(sub_542ff0_due(3, 1));
    }

    #[test]
    fn text_layout_advance_matches_sub_553340() {
        assert_eq!(sub_553340_origin(3, 4.0, 10.0), 22.0);
        assert_eq!(sub_553340_advance(22.0, 2, 4.0), 30.0);
        assert_eq!(sub_553340_advance(30.0, -3, 4.0), 18.0);
        assert_eq!(sub_553340_newline(30.0, 2, 3, 4.0, 50.0), (30.0, 70.0));
    }

    #[test]
    fn format_forward_matches_sub_553690() {
        let got = sub_553690_format_forward(
            |s| s.push_str("42"),
            |a1, a2, a3, a4, formatted| {
                assert_eq!((a1, a2, a3, a4), (7, 1.5f32, 2.5f32, 9));
                format!("{formatted}:{}", formatted.len())
            },
            7,
            1.5,
            2.5,
            9,
        );
        assert_eq!(got, "42:2");
    }

    #[test]
    fn blend565_matches_sub_554a80() {
        assert_eq!(sub_554a80_blend565(0xF81F, 0x0FFF_FFFF), 0xF81F);
        assert_eq!(sub_554a80_blend565(0xF81F, 0x0100_0000), 0xF81F);
        assert_eq!(sub_554a80_blend565(0xF81F, 0x1000_0000), 0xE01C);
        assert_eq!(sub_554a80_blend565(0xF81F, 0xFF00_0000), 0x0000);
        assert_eq!(sub_554a80_blend565(0xF81F, 0x8080_8080), 0xF88F);
        assert_eq!(sub_554a80_blend565(0x07E0, 0x8080_8080), 0x8460);
        assert_eq!(sub_554a80_blend565(0xFFFF, 0x8080_8080), 0xFC6F);
        assert_eq!(sub_554a80_blend565(0x1234, 0x4000_0000), 0x098E);
    }

    #[test]
    fn fd_set_push_matches_sub_5588c0() {
        assert_eq!(SUB_5588C0_SELECT_TIMEOUT, (0, 25_000));
        let mut fds = [0u32; 64];
        let mut count = 0usize;
        assert!(sub_5588c0_fd_push(&mut count, &mut fds, 7));
        assert_eq!((count, fds[0]), (1, 7));
        for i in 1..64 {
            assert!(sub_5588c0_fd_push(&mut count, &mut fds, i as u32));
        }
        assert_eq!(count, 64);
        assert!(!sub_5588c0_fd_push(&mut count, &mut fds, 99));
        assert_eq!(count, 64);
        assert_eq!(sub_5588c0_connection_status(true, true), Some(0));
        assert_eq!(sub_5588c0_connection_status(false, true), Some(1));
        assert_eq!(sub_5588c0_connection_status(false, false), None);
    }

    #[test]
    fn request_flags_match_sub_55d2d0() {
        assert_eq!(sub_55d2d0_request_flags(0), (3, false));
        assert_eq!(sub_55d2d0_request_flags(1), (5, true));
        assert_eq!(sub_55d2d0_request_flags(2), (19, false));
        assert_eq!(sub_55d2d0_request_flags(4), (35, false));
        assert_eq!(sub_55d2d0_request_flags(6), (51, false));
        assert_eq!(sub_55d2d0_request_flags(8), (0x803, false));
        assert_eq!(sub_55d2d0_request_flags(0x10), (0x103, false));
        assert_eq!(sub_55d2d0_request_flags(0x20), (0x203, false));
        assert_eq!(sub_55d2d0_request_flags(0x3F), (0xB05, true));
        assert_eq!(sub_55d2d0_fixed_request(6), Some(5));
        assert_eq!(sub_55d2d0_fixed_request(9), Some(2053));
        assert_eq!(sub_55d2d0_fixed_request(0), None);
    }

    #[test]
    fn decimal_parser_helpers_match_sub_56a178() {
        assert!(sub_56a178_is_digit(b'0' as i32));
        assert!(sub_56a178_is_digit(b'9' as i32));
        assert!(!sub_56a178_is_digit(b'/' as i32));
        assert!(!sub_56a178_is_digit(b':' as i32));
        assert_eq!(sub_56a178_accumulate(0, b'3' as i32), 3);
        assert_eq!(sub_56a178_accumulate(3, b'7' as i32), 37);
        assert_eq!(sub_56a178_signed(37, true), -37);
        assert_eq!(sub_56a178_signed(37, false), 37);
    }

    #[test]
    fn mp3_bit_reader_tables_match_sub_56f2d0() {
        assert_eq!(sub_56f2d0_initial_scale(0x11, 0xAB00_0000), 0x11 * 0xAB);
        assert_eq!(sub_56f2d0_shift_kind(0), Sub56f2d0Shift::Direct);
        assert_eq!(sub_56f2d0_shift_kind(9), Sub56f2d0Shift::Direct);
        assert_eq!(sub_56f2d0_shift_kind(10), Sub56f2d0Shift::NineWithTable);
        assert_eq!(sub_56f2d0_shift_kind(15), Sub56f2d0Shift::NineWithTable);
        assert_eq!(sub_56f2d0_shift_kind(16), Sub56f2d0Shift::SixWithTable);
        assert_eq!(sub_56f2d0_shift_kind(31), Sub56f2d0Shift::SixWithTable);
        assert_eq!(sub_56f2d0_shift_kind(32), Sub56f2d0Shift::SixForced);
        assert_eq!(sub_56f2d0_shift_kind(47), Sub56f2d0Shift::SixForced);
        assert_eq!(sub_56f2d0_shift_kind(48), Sub56f2d0Shift::End);
        assert_eq!(sub_56f2d0_store_value(5, 0x0040_0000), 5);
        assert_eq!(sub_56f2d0_store_value(5, 0x4000_0000), 1280);
        assert_eq!(sub_56f2d0_store_value(5, 0x00C0_0000), 15);
    }

    #[test]
    fn bind_gate_matches_sub_56fee0() {
        assert_eq!(SUB_56FEE0_FIONBIO, -2_147_195_266);
        assert!(sub_56fee0_bind_ok(0, 0, 16, 16));
        assert!(!sub_56fee0_bind_ok(1, 0, 16, 16));
        assert!(!sub_56fee0_bind_ok(0, 1, 16, 16));
        assert!(!sub_56fee0_bind_ok(0, 0, 16, 15));
        assert_eq!(SUB_56FEE0_LISTENER_BYTES, 5408);
    }

    #[test]
    fn steering_rate_clamps_match_sub_50bdd0() {
        assert_eq!(sub_50bdd0_rate(0.0, 0), 0.0);
        assert_eq!(sub_50bdd0_rate(30.0, 0).to_bits(), 0x3F00_0000);
        assert_eq!(sub_50bdd0_rate(0.0, -10).to_bits(), 0xBF00_0000);
        assert_eq!(sub_50bdd0_tighten(0.2, true).to_bits(), 0x3D4C_CCCD);
        assert_eq!(sub_50bdd0_tighten(0.2, false).to_bits(), 0.2f32.to_bits());
        assert_eq!(sub_50bdd0_integrate(0.5, 1.0, 4), 0.5);
        assert!((sub_50bdd0_integrate(0.9, 0.5, 4) - 0.4).abs() < 1e-6);
    }

    #[test]
    fn side_list_gate_matches_sub_5203d0() {
        assert!(sub_5203d0_should_draw_side(499));
        assert!(!sub_5203d0_should_draw_side(500));
        assert!(!sub_5203d0_should_draw_side(599));
        assert!(sub_5203d0_should_draw_side(600));
    }

    #[test]
    fn online_time_fields_match_sub_53b610() {
        assert_eq!(sub_53b610_duration(0.0), (0, 0, 0));
        assert_eq!(sub_53b610_duration(90.0), (0, 0, 1));
        assert_eq!(sub_53b610_duration(90000.0), (1, 25, 0));
        assert_eq!(sub_53b610_cap_days(3560), 3560);
        assert_eq!(sub_53b610_cap_days(3561), 99);
    }

    #[test]
    fn logo_and_class_gates_match_sub_5405e0_sub_54ecd0() {
        assert!(sub_5405e0_special_path(0, 2));
        assert!(!sub_5405e0_special_path(1, 2));
        assert!(!sub_5405e0_special_path(0, 3));
        assert_eq!(sub_5405e0_path_offset(3), 18);
        assert!(sub_54ecd0_is_first_register(0));
        assert!(!sub_54ecd0_is_first_register(1));
        assert_eq!(SUB_54ECD0_WINDOW_CLASS_STYLE, 11);
        assert_eq!(SUB_54ECD0_CURSOR_ID, 0x7F00);
    }

    #[test]
    fn intensity_blocks_and_packet_size_match_sub_556a60_and_sub_577360() {
        assert_eq!(sub_556a60_luma_flags(0x1200_0000), Some(0x12));
        assert_eq!(sub_556a60_luma_flags(-1), None);
        assert_eq!(sub_556a60_base_shift(8, 2, 5), 72);
        assert_eq!(sub_556a60_block_offset(1, 8), Some(0));
        assert_eq!(sub_556a60_block_offset(2, 8), Some(16));
        assert_eq!(sub_556a60_block_offset(4, 8), Some(256));
        assert_eq!(sub_556a60_block_offset(8, 8), Some(272));
        assert_eq!(sub_556a60_block_offset(0x10, 8), None);
        assert_eq!(sub_577360_buffer_size(0, 0, 0, 4), 1048);
        assert_eq!(sub_577360_buffer_size(0, 0, 1, 4), 792);
        assert_eq!(sub_577360_buffer_size(10, 0, 0, 4), 1108);
        assert_eq!(sub_577360_buffer_size(0, 12, 0, 4), 1168);
    }

    #[test]
    fn blit_stride_backdrop_and_datagram_match_sub_56b140_sub_541920_sub_558c40() {
        assert_eq!(sub_56b140_stride(3), 4);
        assert_eq!(sub_56b140_stride(7), 8);
        assert_eq!(sub_56b140_stride(0), 0);
        assert_eq!(sub_56b140_row_bytes(4, 8), 4);
        assert_eq!(sub_56b140_row_bytes(8, 3), 3);
        assert_eq!(sub_56b140_blit_callback_offset(4), Some(0));
        assert_eq!(sub_56b140_blit_callback_offset(8), Some(4));
        assert_eq!(sub_56b140_blit_callback_offset(15), Some(8));
        assert_eq!(sub_56b140_blit_callback_offset(16), Some(12));
        assert_eq!(sub_56b140_blit_callback_offset(24), Some(16));
        assert_eq!(sub_56b140_blit_callback_offset(32), Some(20));
        assert_eq!(sub_56b140_blit_callback_offset(31), None);
        assert_eq!(sub_541920_advance_index(31, true), 32);
        assert_eq!(sub_541920_advance_index(32, true), 0);
        assert_eq!(sub_541920_advance_index(27, false), 28);
        assert_eq!(sub_541920_advance_index(28, false), 0);
        assert_eq!(sub_541920_advance_index(20, true), 21);
        assert_eq!(sub_541920_grey_levels(5), (125, 125));
        assert_eq!(sub_541920_grey_levels(8), (125, 125));
        assert_eq!(sub_541920_grey_levels(0), (255, 255));
        assert_eq!(sub_558c40_datagram_capacity(0), 1024);
        assert_eq!(sub_558c40_datagram_capacity(65507), 65505);
        assert_eq!(sub_558c40_alloc_size(100), 114);
    }
}
