//! Retail 4.50 alignment batch 196 (`0x00500000..0x00590000`).
//!
//! Each entry below corresponds to a Hex-Rays output in `re/decompiled/all/`
//! for a function that was still `untouched`, non-library and non-thunk in
//! `docs/data/function_inventory.json` when this batch was written.  The
//! functions fall into two groups:
//!
//! * pixel arithmetic recovered from the decompiled instruction stream
//!   (`sub_5325E0`, `sub_57E560`), tested against hand-computed bit patterns;
//! * deterministic control-flow wrappers whose external callees are turned
//!   into closures, so the argument order, state writes and return-value
//!   selection can be asserted numerically.
//!
//! No screenshot, MAE or SSIM signal is used anywhere: every assertion is a
//! bit-level or integer formula taken from the decompiled function.

// ---------------------------------------------------------------------------
// RGB565 helpers
// ---------------------------------------------------------------------------

/// Blend the three RGB565 fields of `x` and `y` with 16-bit fixed weights.
///
/// This is the recurring expression in `sub_57E560`: each channel field is
/// multiplied in place (red `0x001F`, green `0x07E0`, blue `0xF800`) and the
/// 32-bit product is shifted right by 16 before the field mask is re-applied.
#[inline]
fn rgb565_mix(x: i32, y: i32, wx: u32, wy: u32) -> u16 {
    let x = x as u32;
    let y = y as u32;
    let red = ((wx * (x & 0x1F) + wy * (y & 0x1F)) >> 16) & 0x1F;
    let green = ((wx * (x & 0x7E0) + wy * (y & 0x7E0)) >> 16) & 0x7E0;
    let blue = ((wx * (x & 0xF800) + wy * (y & 0xF800)) >> 16) & 0xF800;
    (red | green | blue) as u16
}

/*
 * `sub_5325E0` (0x005325E0) filters an RGB565 block in place.  Byte 0 of the
 * image header is 126 (`0x7E`) for the filtered format; the 16-bit width and
 * height are at byte offsets 4 and 6.  Only pixels with bit 15 set take part.
 * Each such pixel averages the five-bit fields (pre-scaled by 32/4) over
 * itself and any participating 4-neighbours, then sets bit 15 again.  The
 * filtered words are copied back over the source block and the byte count
 * `2 * width * height` is returned.  Any other header tag is returned as-is.
 */
pub fn sub_5325e0(tag: u32, width: i32, height: i32, pixels: &mut [u16], out: &mut [u16]) -> u32 {
    if tag != 126 {
        return tag;
    }
    let w = width.max(0) as usize;
    let h = height.max(0) as usize;
    let count = w * h;
    for row in 0..h {
        for col in 0..w {
            let index = row * w + col;
            let pixel = pixels[index];
            if (pixel & 0x8000) == 0 {
                out[index] = pixel;
                continue;
            }
            let mut red = 32 * i32::from(pixel & 0x1F);
            let mut green = i32::from(pixel & 0x3E0);
            let mut blue = i32::from(pixel & 0x7C00) >> 5;
            let mut weight = 32i32;
            let mut add = |neighbour: u16| {
                if (neighbour & 0x8000) != 0 {
                    red += 4 * i32::from(neighbour & 0x1F);
                    green += i32::from((neighbour & 0x3E0) >> 3);
                    blue += i32::from((neighbour & 0x7C00) >> 8);
                    weight += 4;
                }
            };
            if row > 0 {
                add(pixels[index - w]);
            }
            if row + 1 < h {
                add(pixels[index + w]);
            }
            if col > 0 {
                add(pixels[index - 1]);
            }
            if col + 1 < w {
                add(pixels[index + 1]);
            }
            let low = (red / weight) | (32 * (green / weight));
            let high = (((blue / weight) << 10) as u32) | 0x8000;
            out[index] = (low | high as i32) as u16;
        }
    }
    pixels[..count].copy_from_slice(&out[..count]);
    (2 * count) as u32
}

/*
 * `sub_57E560` (0x0057E560) expands two RGB565 endpoint colours into a 4x4
 * block of words.  Four "selector" bytes supply four 2-bit palette indices
 * per row.  The palette is either `[c0, c1, average, 0]` when `c0 <= c1`
 * (unsigned), or `[c0, c1, 2/3*c0+1/3*c1, 1/3*c0+2/3*c1]` otherwise.  The
 * fixed-point weights are the decompiled constants 43690 (0xAAAA) and 21846
 * (0x5556); the average path uses the decompiled `<< 15 >> 16` form, which is
 * the same as weighting both endpoints by 0x8000.  The last word written is
 * returned.
 */
pub fn sub_57e560(c0: u16, c1: u16, pattern: [u8; 4], rows: &mut [[u16; 4]; 4]) -> u16 {
    let a = i32::from(c0);
    let b = i32::from(c1);
    let palette: [u16; 4] = if c0 <= c1 {
        [c0, c1, rgb565_mix(a, b, 0x8000, 0x8000), 0]
    } else {
        [
            c0,
            c1,
            rgb565_mix(a, b, 0xAAAA, 0x5556),
            rgb565_mix(a, b, 0x5556, 0xAAAA),
        ]
    };
    for (row, &selector) in pattern.iter().enumerate() {
        for (col, word) in rows[row].iter_mut().enumerate() {
            *word = palette[((selector >> (2 * col)) & 3) as usize];
        }
    }
    rows[3][3]
}

// ---------------------------------------------------------------------------
// Stateful wrappers: the original callee is represented by a closure so the
// call order, argument values and global writes stay directly testable.
// ---------------------------------------------------------------------------

/// `sub_5047A0` (0x005047A0): `probe(this, 0)` is stored in `dword_828798`
/// and returned.
pub fn sub_5047a0(
    this: u32,
    mut probe: impl FnMut(u32, u32) -> i32,
    dword_828798: &mut i32,
) -> i32 {
    let result = probe(this, 0);
    *dword_828798 = result;
    result
}

/// `sub_505530` (0x00505530): select one of four table entries.
///
/// `dword_8288C8 = a2`; the slot at `+44` becomes `table[a2]`; every other
/// entry is passed to `sub_5054E0(record, table[i], 0)`; the selected entry is
/// finally passed with flag 1 and its answer returned.
pub fn sub_505530(
    table: [u32; 4],
    selected: usize,
    slot44: &mut u32,
    dword_8288c8: &mut u32,
    mut apply: impl FnMut(u32, i32) -> i32,
) -> i32 {
    *dword_8288c8 = selected as u32;
    *slot44 = table[selected];
    for i in 0..4 {
        if i != selected {
            apply(table[i], 0);
        }
    }
    apply(table[selected], 1)
}

/// `sub_5055B0` (0x005055B0): point `+44` at the first table entry, call
/// `sub_4EBC00(record, entry)` for each following non-null entry, restore the
/// first pointer and return 0.
pub fn sub_5055b0(table: &[u32], slot44: &mut u32, mut add: impl FnMut(u32)) -> i32 {
    *slot44 = table[0];
    for &entry in &table[1..] {
        if entry == 0 {
            break;
        }
        add(entry);
    }
    *slot44 = table[0];
    0
}

/// `sub_5113B0` (0x005113B0): `sub_46C930(); sub_46CE60();`.
pub fn sub_5113b0(mut first: impl FnMut(), mut second: impl FnMut()) {
    first();
    second();
}

/// `sub_5113C0` (0x005113C0): tail call to `sub_492F30`.
pub fn sub_5113c0(call: impl FnOnce() -> i32) -> i32 {
    call()
}

/// `sub_5113D0` (0x005113D0): `sub_493420(); return sub_511210();`.
pub fn sub_5113d0(mut prepare: impl FnMut(), call: impl FnOnce() -> i32) -> i32 {
    prepare();
    call()
}

/// `sub_511690` (0x00511690): installs three callbacks with priorities 6,
/// 100 and 100 through `sub_519300`; the last registration answer is returned.
pub fn sub_511690(
    mut register: impl FnMut(i32, u32) -> i32,
    first: u32,
    second: u32,
    third: u32,
) -> i32 {
    register(6, first);
    register(100, second);
    register(100, third)
}

/// `sub_513B00` (0x00513B00): when `probe(a1)` is non-zero, call the
/// disconnect helper (the decompiler leaves its first argument in `ecx`, so
/// that argument is not modelled) and always return 3.
pub fn sub_513b00(a1: u32, mut probe: impl FnMut(u32) -> i32, mut disconnect: impl FnMut()) -> i32 {
    if probe(a1) != 0 {
        disconnect();
    }
    3
}

/// Shared body of the three "close when active" thunks.
#[inline]
fn close_when_active(gate: &mut i32, close: &mut impl FnMut(i32) -> i32) -> i32 {
    if *gate != 0 {
        *gate = close(0);
    }
    0
}

/// `sub_514150` (0x00514150): if `dword_8526B4 != 0`, close it and store the
/// result back; always returns 0.
pub fn sub_514150(gate: &mut i32, close: impl FnMut(i32) -> i32) -> i32 {
    let mut close = close;
    close_when_active(gate, &mut close)
}

/// `sub_514FC0` (0x00514FC0): same shape as `sub_514150` for `dword_8526BC`.
pub fn sub_514fc0(gate: &mut i32, close: impl FnMut(i32) -> i32) -> i32 {
    let mut close = close;
    close_when_active(gate, &mut close)
}

/// `sub_515660` (0x00515660): same shape as `sub_514150` for `dword_852754`.
pub fn sub_515660(gate: &mut i32, close: impl FnMut(i32) -> i32) -> i32 {
    let mut close = close;
    close_when_active(gate, &mut close)
}

/// `sub_515890` (0x00515890): `sub_4E5350(&dword_852758, a1, sub_515DE0, a1) != 0`.
pub fn sub_515890(a1: u32, mut call: impl FnMut(u32, u32, u32, u32) -> i32) -> bool {
    call(0x0085_2758, a1, 0x0051_5DE0, a1) != 0
}

/// `sub_516B90` (0x00516B90): `dword_85282C = dword_7C4CE4; return sub_540C10(a1);`.
pub fn sub_516b90(
    a1: u32,
    dword_7c4ce4: u32,
    dword_85282c: &mut u32,
    call: impl FnOnce(u32) -> i32,
) -> i32 {
    *dword_85282c = dword_7c4ce4;
    call(a1)
}

/// `sub_517A40` (0x00517A40): `sub_54A790(); return sub_4FADB0(4) != 0;`.
pub fn sub_517a40(mut touch: impl FnMut(), mut probe: impl FnMut(i32) -> i32) -> bool {
    touch();
    probe(4) != 0
}

/// `sub_51BB40` (0x0051BB40): tail call `sub_4C1EA0(this)`.
pub fn sub_51bb40(this: u32, call: impl FnOnce(u32) -> i32) -> i32 {
    call(this)
}

/// `sub_51CC50` (0x0051CC50): create the critical section, store the handle
/// in `dword_855450`, set `dword_855464 = 1` and return the handle.
pub fn sub_51cc50(
    mut create: impl FnMut() -> u32,
    dword_855450: &mut u32,
    dword_855464: &mut u32,
) -> u32 {
    let result = create();
    *dword_855450 = result;
    *dword_855464 = 1;
    result
}

/// `sub_5239D0` (0x005239D0): tail call to `sub_523900`.
pub fn sub_5239d0(call: impl FnOnce() -> i32) -> i32 {
    call()
}

/// `sub_52F9B0` (0x0052F9B0): `sub_52F950(dword_898B30)`.
pub fn sub_52f9b0(dword_898b30: u32, mut call: impl FnMut(u32)) {
    call(dword_898b30);
}

/// `sub_52FE50` (0x0052FE50): if `dword_89A34C != 0` close it, clear the
/// global and return the close answer; with a zero gate the decompiled
/// return value is undefined (`None` here).
pub fn sub_52fe50(
    dword_89a34c: &mut u32,
    this: u32,
    mut close: impl FnMut(u32) -> i32,
) -> Option<i32> {
    let result = if *dword_89a34c != 0 {
        Some(close(this))
    } else {
        None
    };
    *dword_89a34c = 0;
    result
}

/// `sub_533FF0` (0x00533FF0): clear `byte_8AA350`, call `sub_4F7340`, then
/// `sub_533A80`, then `sub_4F7340` again (its answer is returned).
pub fn sub_533ff0(
    byte_8aa350: &mut u8,
    mut twice: impl FnMut() -> i32,
    mut once: impl FnMut(),
) -> i32 {
    *byte_8aa350 = 0;
    twice();
    once();
    twice()
}

/// `sub_534020` (0x00534020): tail call to `sub_46CEA0`.
pub fn sub_534020(call: impl FnOnce() -> i32) -> i32 {
    call()
}

/// `sub_5344E0` (0x005344E0): select argument 4 with the saved value, run
/// the commit helper, then select 4 with zero; the last answer is returned.
pub fn sub_5344e0(
    dword_8287c8: u32,
    mut select: impl FnMut(u32, u32) -> i32,
    mut commit: impl FnMut() -> i32,
) -> i32 {
    select(4, dword_8287c8);
    commit();
    select(4, 0)
}

/// `sub_534510` (0x00534510): guarded one-shot mode chain.
///
/// On the first call (`dword_8ADA88 == 0`) it sets the flag to 1 and then,
/// optionally runs `sub_534470` (`reset`), selects mode 2, optionally runs
/// `sub_5344E0` twice around modes 1 and 0, and returns the mode-0 answer.
/// When the flag is already set the input `result` is returned untouched.
pub fn sub_534510(
    dword_8ada88: &mut u32,
    result: i32,
    a2: i32,
    mut set_mode: impl FnMut(u32) -> i32,
    mut reset: impl FnMut() -> i32,
) -> i32 {
    if *dword_8ada88 == 0 {
        *dword_8ada88 = 1;
        if result != 0 {
            reset();
        }
        set_mode(2);
        if a2 != 0 {
            reset();
        }
        set_mode(1);
        if a2 != 0 {
            reset();
        }
        return set_mode(0);
    }
    result
}

/// `sub_534590` (0x00534590): mode 2, `sub_5344E0`, `sub_5347FF0`,
/// `sub_5347FE0`, `sub_5344E0`, `sub_5347FF0`, `sub_5347FE0`, then
/// `dword_9E800C(46, dword_7C3D60)`.
pub fn sub_534590(
    dword_7c3d60: u32,
    mut set_mode: impl FnMut(u32),
    mut reset: impl FnMut(),
    mut first: impl FnMut(),
    mut second: impl FnMut(),
    tail: impl FnOnce(i32, u32) -> i32,
) -> i32 {
    set_mode(2);
    reset();
    first();
    second();
    reset();
    first();
    second();
    tail(46, dword_7c3d60)
}

/// `sub_5345E0` (0x005345E0): same seven-call sequence as `sub_534590`,
/// ending in `sub_534470` instead of `dword_9E800C(46, ...)`.
pub fn sub_5345e0(
    mut set_mode: impl FnMut(u32),
    mut reset: impl FnMut(),
    mut first: impl FnMut(),
    mut second: impl FnMut(),
    tail: impl FnOnce() -> i32,
) -> i32 {
    set_mode(2);
    reset();
    first();
    second();
    reset();
    first();
    second();
    tail()
}

/// `sub_537890` (0x00537890): forward nine integer arguments to
/// `sub_537530` and return its 16-bit answer.
pub fn sub_537890(args: [i32; 9], call: impl FnOnce([i32; 9]) -> i16) -> i16 {
    call(args)
}

/// `sub_537AF0` (0x00537AF0): forward five integer arguments to `sub_537950`.
pub fn sub_537af0(args: [i32; 5], call: impl FnOnce([i32; 5]) -> i16) -> i16 {
    call(args)
}

/// `sub_538150` (0x00538150): always select mode 2 first; if
/// `(dword_8287C0 & 1) == 0` return `sub_5344E0()`'s answer, else the first
/// selection's answer.
pub fn sub_538150(
    dword_8287c0: u32,
    mut set_mode: impl FnMut(u32) -> i32,
    mut reset: impl FnMut() -> i32,
) -> i32 {
    let result = set_mode(2);
    if (dword_8287c0 & 1) == 0 {
        reset()
    } else {
        result
    }
}

/// `sub_539F30` (0x00539F30): pick a 32-byte entry table.
///
/// When `dword_7C4BEC == 1` the address is `&unk_853A30 + 32 * *(u32*)(a1+4)`,
/// otherwise it is `&unk_853A10`; both branches call `sub_51A2C0(ptr, 120,
/// dword_7C4CF4)`.
pub fn sub_539f30(
    dword_7c4bec: u32,
    a1_field: u32,
    dword_7c4cf4: u32,
    mut call: impl FnMut(u32, u32, u32) -> i32,
) -> i32 {
    let ptr = if dword_7c4bec == 1 {
        0x0085_3A30u32.wrapping_add(32u32.wrapping_mul(a1_field))
    } else {
        0x0085_3A10
    };
    call(ptr, 120, dword_7c4cf4)
}

/// `sub_53AFD0` (0x0053AFD0): only when `dword_729284 == 0`, run
/// `sub_53B0C0()` and return `sub_53B040()`.  With a non-zero gate the
/// decompiled function returns an unspecified register (`None`).
pub fn sub_53afd0(
    dword_729284: u32,
    mut init: impl FnMut(),
    tail: impl FnOnce() -> i32,
) -> Option<i32> {
    if dword_729284 == 0 {
        init();
        Some(tail())
    } else {
        None
    }
}

/// `sub_54A4C0` (0x0054A4C0): forward `(a1, a2, a3, a4, 0)` to `sub_54A2E0`.
pub fn sub_54a4c0(
    a1: u32,
    a2: i16,
    a3: i32,
    a4: u32,
    call: impl FnOnce(u32, i16, i32, u32, i32) -> i32,
) -> i32 {
    call(a1, a2, a3, a4, 0)
}

/// `sub_54A8AC` (0x0054A8AC): `sub_54A8B8(this, 0)`.
pub fn sub_54a8ac(this: u32, call: impl FnOnce(u32, i32) -> i32) -> i32 {
    call(this, 0)
}

/// `sub_54B2D0` (0x0054B2D0): with `byte_9EF370 != 0` call
/// `sub_54B2EC(this, 0)`, otherwise return -10.
pub fn sub_54b2d0(byte_9ef370: bool, this: u32, call: impl FnOnce(u32, i32) -> i32) -> i32 {
    if byte_9ef370 {
        call(this, 0)
    } else {
        -10
    }
}

/// `sub_54CA10` (0x0054CA10): tail call to `sub_54CA40`.
pub fn sub_54ca10(call: impl FnOnce() -> i32) -> i32 {
    call()
}

/// `sub_54D970` (0x0054D970): `r = sub_5677A0(a1, a2); if r != 0 { sub_567870() } else { r }`.
pub fn sub_54d970(
    a1: u32,
    a2: u32,
    mut first: impl FnMut(u32, u32) -> i32,
    mut second: impl FnMut() -> i32,
) -> i32 {
    let result = first(a1, a2);
    if result != 0 {
        second()
    } else {
        result
    }
}

/// `sub_5452C1` (0x005452C1): probe `%04X.prf` names from index 0 upward
/// until opening one fails; the failing open answer (zero) is returned.
pub fn sub_5452c1(mut open: impl FnMut(&str) -> u32) -> u32 {
    let mut index: u32 = 0;
    loop {
        let name = format!("{index:04X}.prf");
        let result = open(&name);
        if result == 0 {
            return result;
        }
        index = index.wrapping_add(1);
    }
}

/// `sub_551B50` (0x00551B50): tail call `sub_551B00(this)`.
pub fn sub_551b50(this: u32, call: impl FnOnce(u32) -> i32) -> i32 {
    call(this)
}

/// `sub_552110` (0x00552110): poll `sub_54DDC0` until it answers zero and
/// return that zero.
pub fn sub_552110(mut poll: impl FnMut() -> i32) -> i32 {
    loop {
        let result = poll();
        if result == 0 {
            return result;
        }
    }
}

/// `sub_55BFE0` (0x0055BFE0): `sub_54F100(); return sub_55C450();`.
pub fn sub_55bfe0(mut prepare: impl FnMut(), call: impl FnOnce() -> i32) -> i32 {
    prepare();
    call()
}

/// `sub_5469B0` (0x005469B0): `CreateEventA(NULL, false, false, NULL)`.
pub fn sub_5469b0(mut create_event: impl FnMut(bool, bool) -> u32) -> u32 {
    create_event(false, false)
}

/// `sub_546AC0` (0x00546AC0): `CreateEventA(NULL, true, false, NULL)`.
pub fn sub_546ac0(mut create_event: impl FnMut(bool, bool) -> u32) -> u32 {
    create_event(true, false)
}

/// `sub_546AA0` (0x00546AA0): `sub_5464B0(a1, a2, 0xFFFFFFFF)`.
pub fn sub_546aa0(a1: i32, a2: u32, call: impl FnOnce(i32, u32, u32) -> u32) -> u32 {
    call(a1, a2, 0xFFFF_FFFF)
}

/// `sub_546B30` (0x00546B30): `SetEvent(h); return CloseHandle(h);`.
pub fn sub_546b30(
    handle: u32,
    mut set_event: impl FnMut(u32) -> i32,
    mut close_handle: impl FnMut(u32) -> i32,
) -> i32 {
    set_event(handle);
    close_handle(handle)
}

/// `sub_54DA40` (0x0054DA40): return `GetCurrentProcessId()`.
pub fn sub_54da40(mut get_current_process_id: impl FnMut() -> u32) -> u32 {
    get_current_process_id()
}

/// `sub_566934` (0x00566934): return `GetFileAttributesA(path)`.
pub fn sub_566934(path: &str, mut get_file_attributes: impl FnMut(&str) -> u32) -> u32 {
    get_file_attributes(path)
}

/// One menu-table row handled by `sub_53B480`: six matching fields plus the
/// selected index, the "same index again" toggle and two cached values
/// (`v3[68]`, `v3[69]`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SelectionTable {
    pub selected: u32,
    pub toggle: u32,
    pub fields: Vec<[u32; 6]>,
    pub cache: [u32; 2],
}

/// `sub_53B480` (0x0053B480): scan `v3[1]` six-dword entries starting at
/// `v3[6*i+4]`; for the first accepted entry set `v3[2] = i` (toggling
/// `v3[3]` when the same index was already selected), zero `v3[68]`/`v3[69]`
/// and return that index.  Returns `None` when no row matches.
pub fn sub_53b480(
    state: &mut SelectionTable,
    mut matches: impl FnMut([u32; 6]) -> bool,
) -> Option<usize> {
    for (i, &entry) in state.fields.iter().enumerate() {
        if matches(entry) {
            if state.selected == i as u32 {
                state.toggle = u32::from(state.toggle == 0);
            }
            state.selected = i as u32;
            state.cache = [0, 0];
            return Some(i);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn sub_5325e0_neighbour_filter_matches_bit_arithmetic() {
        let mut pixels = [0xFC1Fu16, 0x8000];
        let mut out = [0u16; 2];
        assert_eq!(sub_5325e0(126, 2, 1, &mut pixels, &mut out), 4);
        // Pixel 0 averages red 31 with a zero blue/red neighbour over 36:
        // 992/36 = 27 in each pre-scaled field -> 0xEC1B.
        // Pixel 1 averages the black-tagged pixel with the red neighbour:
        // 124/36 = 3 in each field, green stays 0 -> 0x8C03.
        assert_eq!(out, [0xEC1B, 0x8C03]);
        assert_eq!(pixels, out);

        // A 1x1 block is idempotent; non-126 tags pass through unchanged.
        let mut single = [0xFC1Fu16];
        let mut single_out = [0u16; 1];
        assert_eq!(sub_5325e0(126, 1, 1, &mut single, &mut single_out), 2);
        assert_eq!(single_out, [0xFC1F]);
        let mut untouched = [0x1234u16];
        let mut untouched_out = [0u16; 1];
        assert_eq!(sub_5325e0(5, 1, 1, &mut untouched, &mut untouched_out), 5);
        assert_eq!(untouched_out, [0]);
    }

    #[test]
    fn sub_57e560_uses_average_or_two_thirds_palette() {
        let mut rows = [[0u16; 4]; 4];
        let pattern = [0xE4, 0x00, 0x1B, 0xFF];
        let last = sub_57e560(0x001F, 0xF800, pattern, &mut rows);
        let palette = [0x001F, 0xF800, 0x780F, 0];
        let order = [[0usize, 1, 2, 3], [0, 0, 0, 0], [3, 2, 1, 0], [3, 3, 3, 3]];
        for row in 0..4 {
            for col in 0..4 {
                assert_eq!(rows[row][col], palette[order[row][col]]);
            }
        }
        assert_eq!(last, 0);

        let mut rows = [[0u16; 4]; 4];
        let last = sub_57e560(0xF800, 0x001F, pattern, &mut rows);
        // Descending endpoints: blue c0=31, red c1=31.
        // v16 = (43690*c0 + 21846*c1)>>16 -> red 10, blue 20 = 0xA00A.
        // v17 = (21846*c0 + 43690*c1)>>16 -> red 20, blue 10 = 0x5014.
        assert_eq!(rows[0], [0xF800, 0x001F, 0xA00A, 0x5014]);
        assert_eq!(rows[2], [0x5014, 0xA00A, 0x001F, 0xF800]);
        assert_eq!(rows[3], [0x5014; 4]);
        assert_eq!(last, 0x5014);

        // Green lives in bits 5..10 and is averaged positionally.
        let mut rows = [[0u16; 4]; 4];
        sub_57e560(0, 0x07E0, pattern, &mut rows);
        assert_eq!(rows[0], [0, 0x07E0, 0x03E0, 0]);
    }

    #[test]
    fn sub_5047a0_stores_probe_answer_and_forwards_zero() {
        let mut seen = Vec::new();
        let mut global = -1;
        let answer = sub_5047a0(
            0x55,
            |this, a2| {
                seen.push((this, a2));
                77
            },
            &mut global,
        );
        assert_eq!(answer, 77);
        assert_eq!(global, 77);
        assert_eq!(seen, [(0x55, 0)]);
    }

    #[test]
    fn sub_505530_cycles_other_entries_then_activates_selected() {
        let log = RefCell::new(Vec::new());
        let mut slot = 0u32;
        let mut selector = 99u32;
        let result = sub_505530([10, 20, 30, 40], 2, &mut slot, &mut selector, |v, flag| {
            log.borrow_mut().push((v, flag));
            100 + v as i32 + flag
        });
        assert_eq!(slot, 30);
        assert_eq!(selector, 2);
        assert_eq!(*log.borrow(), [(10, 0), (20, 0), (40, 0), (30, 1)]);
        assert_eq!(result, 131);
    }

    #[test]
    fn sub_5055b0_iterates_until_null_and_restores_first_pointer() {
        let mut calls = Vec::new();
        let mut slot = 0u32;
        assert_eq!(
            sub_5055b0(&[0xAA, 0x11, 0x22, 0, 0x33], &mut slot, |v| calls.push(v)),
            0
        );
        assert_eq!(calls, [0x11, 0x22]);
        assert_eq!(slot, 0xAA);
    }

    #[test]
    fn tiny_ordered_wrappers_keep_call_order() {
        let log = RefCell::new(Vec::new());
        sub_5113b0(|| log.borrow_mut().push(1), || log.borrow_mut().push(2));
        assert_eq!(*log.borrow(), [1, 2]);

        assert_eq!(sub_5113c0(|| 0x1234), 0x1234);

        log.borrow_mut().clear();
        assert_eq!(
            sub_5113d0(
                || log.borrow_mut().push(3),
                || {
                    log.borrow_mut().push(4);
                    9
                }
            ),
            9
        );
        assert_eq!(*log.borrow(), [3, 4]);
    }

    #[test]
    fn sub_511690_registers_priorities_six_one_hundred_one_hundred() {
        let log = RefCell::new(Vec::new());
        let result = sub_511690(
            |priority, cb| {
                log.borrow_mut().push((priority, cb));
                priority + cb as i32
            },
            0x11,
            0x22,
            0x33,
        );
        assert_eq!(*log.borrow(), [(6, 0x11), (100, 0x22), (100, 0x33)]);
        assert_eq!(result, 100 + 0x33);
    }

    #[test]
    fn sub_513b00_probes_then_disconnects_and_returns_three() {
        let hit = RefCell::new(0);
        assert_eq!(
            sub_513b00(9, |a| i32::from(a == 9), || *hit.borrow_mut() += 1),
            3
        );
        assert_eq!(*hit.borrow(), 1);
        assert_eq!(sub_513b00(8, |_| 0, || *hit.borrow_mut() += 1), 3);
        assert_eq!(*hit.borrow(), 1);
    }

    #[test]
    fn close_when_active_thunks_follow_zero_gate() {
        macro_rules! check_thunk {
            ($thunk:expr) => {{
                let seen = RefCell::new(Vec::new());
                let mut gate = 1i32;
                assert_eq!(
                    $thunk(&mut gate, |v| {
                        seen.borrow_mut().push(v);
                        1
                    }),
                    0
                );
                assert_eq!(gate, 1);
                assert_eq!(*seen.borrow(), [0]);

                let mut gate = 0i32;
                assert_eq!($thunk(&mut gate, |_| 55), 0);
                assert_eq!(gate, 0);
            }};
        }
        check_thunk!(sub_514150);
        check_thunk!(sub_514fc0);
        check_thunk!(sub_515660);
        // A non-zero gate stores the close answer back.
        let mut gate = 0x100i32;
        assert_eq!(sub_514150(&mut gate, |_| 0x42), 0);
        assert_eq!(gate, 0x42);
    }

    #[test]
    fn sub_515890_returns_predicate_and_passes_callback_address() {
        let seen = RefCell::new(Vec::new());
        let answer = sub_515890(0x777, |p1, a1, cb, a4| {
            seen.borrow_mut().push((p1, a1, cb, a4));
            1
        });
        assert!(answer);
        assert_eq!(*seen.borrow(), [(0x0085_2758, 0x777, 0x0051_5DE0, 0x777)]);
        assert!(!sub_515890(0, |_, _, _, _| 0));
    }

    #[test]
    fn sub_516b90_and_sub_517a40_copy_global_before_call() {
        let mut global = 0u32;
        let seen = RefCell::new(Vec::new());
        let result = sub_516b90(0x31, 4, &mut global, |a1| {
            seen.borrow_mut().push(a1);
            9
        });
        assert_eq!(result, 9);
        assert_eq!(global, 4);
        assert_eq!(*seen.borrow(), [0x31]);

        let log = RefCell::new(Vec::new());
        assert!(sub_517a40(
            || log.borrow_mut().push(1),
            |arg| {
                log.borrow_mut().push(arg);
                1
            }
        ));
        assert_eq!(*log.borrow(), [1, 4]);
        assert!(!sub_517a40(|| {}, |_| 0));
    }

    #[test]
    fn one_line_tail_wrappers_forward_their_argument() {
        assert_eq!(sub_51bb40(0x1234, |v| v as i32), 0x1234);
        assert_eq!(sub_5239d0(|| -7), -7);
        assert_eq!(sub_534020(|| 0x55), 0x55);
        assert_eq!(sub_54ca10(|| 0x66), 0x66);
        assert_eq!(sub_551b50(0x99, |v| v as i32), 0x99);
        assert_eq!(sub_54a8ac(0xAA, |v, b| (v + b as u32) as i32), 0xAA);
        assert_eq!(
            sub_54a4c0(0x11, -2, 0x33, 0x44, |a1, a2, a3, a4, a5| {
                a1 as i32 + a2 as i32 + a3 + a4 as i32 + a5
            }),
            0x11 - 2 + 0x33 + 0x44
        );
        assert_eq!(
            sub_537890([1, 2, 3, 4, 5, 6, 7, 8, 9], |a| a.iter().sum::<i32>()
                as i16),
            45
        );
        assert_eq!(sub_537af0([1, 2, 3, 4, 5], |a| a[4] as i16 * 2), 10);
    }

    #[test]
    fn sub_51cc50_writes_handle_and_ready_flag() {
        let mut handle = 0u32;
        let mut ready = 0u32;
        let result = sub_51cc50(|| 0xDEAD_BEEF, &mut handle, &mut ready);
        assert_eq!(result, 0xDEAD_BEEF);
        assert_eq!(handle, 0xDEAD_BEEF);
        assert_eq!(ready, 1);
        assert_eq!(sub_51cc50(|| 0, &mut handle, &mut ready), 0);
        assert_eq!(handle, 0);
        assert_eq!(ready, 1);
    }

    #[test]
    fn sub_52f9b0_and_sub_54b2d0_and_sub_54d970_branches() {
        let seen = RefCell::new(Vec::new());
        sub_52f9b0(0x898B30, |v| seen.borrow_mut().push(v));
        assert_eq!(*seen.borrow(), [0x898B30]);

        assert_eq!(sub_54b2d0(false, 5, |_, _| 99), -10);
        assert_eq!(sub_54b2d0(true, 5, |this, b| this as i32 + b), 5);

        assert_eq!(sub_54d970(3, 4, |a, b| a as i32 + b as i32, || 99), 99);
        let called = RefCell::new(false);
        assert_eq!(
            sub_54d970(
                3,
                4,
                |_, _| 0,
                || {
                    *called.borrow_mut() = true;
                    99
                }
            ),
            0
        );
        assert!(!*called.borrow());
    }

    #[test]
    fn sub_52fe50_and_sub_53afd0_report_undefined_branch_as_none() {
        let mut gate = 0u32;
        assert_eq!(sub_52fe50(&mut gate, 7, |_| 99), None);
        assert_eq!(gate, 0);
        let mut gate = 1u32;
        assert_eq!(sub_52fe50(&mut gate, 7, |this| this as i32 + 1), Some(8));
        assert_eq!(gate, 0);

        let log = RefCell::new(Vec::new());
        assert_eq!(
            sub_53afd0(
                0,
                || log.borrow_mut().push(1),
                || {
                    log.borrow_mut().push(2);
                    55
                }
            ),
            Some(55)
        );
        assert_eq!(*log.borrow(), [1, 2]);
        log.borrow_mut().clear();
        assert_eq!(sub_53afd0(1, || log.borrow_mut().push(3), || 0), None);
        assert!(log.borrow().is_empty());
    }

    #[test]
    fn sub_533ff0_runs_mode_two_then_middle_then_mode_two_again() {
        let mut flag = 0xAAu8;
        let log = RefCell::new(Vec::new());
        let result = sub_533ff0(
            &mut flag,
            || {
                log.borrow_mut().push(1);
                0x44
            },
            || log.borrow_mut().push(2),
        );
        assert_eq!(flag, 0);
        assert_eq!(*log.borrow(), [1, 2, 1]);
        assert_eq!(result, 0x44);
    }

    #[test]
    fn sub_5344e0_selects_saved_then_commit_then_zero() {
        let log = RefCell::new(Vec::new());
        let result = sub_5344e0(
            0x99,
            |op, value| {
                log.borrow_mut().push(op as i32 * 1000 + value as i32);
                7
            },
            || {
                log.borrow_mut().push(-1);
                8
            },
        );
        assert_eq!(*log.borrow(), [4153, -1, 4000]);
        assert_eq!(result, 7);
    }

    #[test]
    fn sub_534510_one_shot_mode_chain_and_passthrough() {
        let log = RefCell::new(Vec::new());
        let mut state = 0u32;
        let result = sub_534510(
            &mut state,
            1,
            1,
            |mode| {
                log.borrow_mut().push(100 + mode as i32);
                50 + mode as i32
            },
            || {
                log.borrow_mut().push(999);
                0
            },
        );
        assert_eq!(state, 1);
        assert_eq!(result, 50);
        assert_eq!(*log.borrow(), [999, 102, 999, 101, 999, 100]);

        log.borrow_mut().clear();
        assert_eq!(sub_534510(&mut state, 77, 1, |_| 0, || 0), 77);
        assert!(log.borrow().is_empty());

        // result == 0 and a2 == 0 skip the optional reset calls.
        let mut state = 0u32;
        log.borrow_mut().clear();
        assert_eq!(
            sub_534510(
                &mut state,
                0,
                0,
                |mode| {
                    log.borrow_mut().push(100 + mode as i32);
                    mode as i32
                },
                || 0
            ),
            0
        );
        assert_eq!(*log.borrow(), [102, 101, 100]);
    }

    #[test]
    fn sub_534590_and_sub_5345e0_share_the_seven_call_sequence() {
        let log = RefCell::new(Vec::new());
        let answer = sub_534590(
            0xCAFE,
            |mode| log.borrow_mut().push(100 + mode as i32),
            || log.borrow_mut().push(200),
            || log.borrow_mut().push(301),
            || log.borrow_mut().push(302),
            |op, value| {
                log.borrow_mut().push(op * 10 + value as i32);
                0x1234
            },
        );
        assert_eq!(answer, 0x1234);
        assert_eq!(
            *log.borrow(),
            [102, 200, 301, 302, 200, 301, 302, 46 * 10 + 0xCAFE]
        );

        log.borrow_mut().clear();
        let answer = sub_5345e0(
            |mode| log.borrow_mut().push(100 + mode as i32),
            || log.borrow_mut().push(200),
            || log.borrow_mut().push(301),
            || log.borrow_mut().push(302),
            || {
                log.borrow_mut().push(500);
                0x4321
            },
        );
        assert_eq!(answer, 0x4321);
        assert_eq!(*log.borrow(), [102, 200, 301, 302, 200, 301, 302, 500]);
    }

    #[test]
    fn sub_538150_selects_reset_only_when_low_flag_bit_is_clear() {
        let mode_calls = RefCell::new(Vec::new());
        let reset_calls = RefCell::new(0);
        let result = sub_538150(
            0xE,
            |m| {
                mode_calls.borrow_mut().push(m);
                11
            },
            || {
                *reset_calls.borrow_mut() += 1;
                22
            },
        );
        assert_eq!(result, 22);
        assert_eq!(*mode_calls.borrow(), [2]);
        assert_eq!(*reset_calls.borrow(), 1);

        let result = sub_538150(0xF, |_| 11, || 22);
        assert_eq!(result, 11);
    }

    #[test]
    fn sub_539f30_picks_mode_one_entry_or_default_table() {
        let seen = RefCell::new(Vec::new());
        let result = sub_539f30(1, 3, 0x77, |ptr, count, value| {
            seen.borrow_mut().push((ptr, count, value));
            5
        });
        assert_eq!(result, 5);
        assert_eq!(*seen.borrow(), [(0x0085_3A30 + 96, 120, 0x77)]);
        seen.borrow_mut().clear();
        sub_539f30(0, 3, 0x77, |ptr, count, value| {
            seen.borrow_mut().push((ptr, count, value));
            0
        });
        assert_eq!(*seen.borrow(), [(0x0085_3A10, 120, 0x77)]);
    }

    #[test]
    fn sub_5452c1_probes_four_hex_digit_prf_names_until_open_fails() {
        let names = RefCell::new(Vec::new());
        let result = sub_5452c1(|name| {
            names.borrow_mut().push(name.to_owned());
            if names.borrow().len() < 3 {
                0x100
            } else {
                0
            }
        });
        assert_eq!(result, 0);
        assert_eq!(*names.borrow(), ["0000.prf", "0001.prf", "0002.prf"]);
    }

    #[test]
    fn sub_552110_and_sub_55bfe0_keep_polling_until_zero() {
        let polls = RefCell::new(0);
        assert_eq!(
            sub_552110(|| {
                let mut p = polls.borrow_mut();
                *p += 1;
                if *p < 3 {
                    *p as i32
                } else {
                    0
                }
            }),
            0
        );
        assert_eq!(*polls.borrow(), 3);

        let log = RefCell::new(Vec::new());
        assert_eq!(
            sub_55bfe0(
                || log.borrow_mut().push(1),
                || {
                    log.borrow_mut().push(2);
                    0x77
                }
            ),
            0x77
        );
        assert_eq!(*log.borrow(), [1, 2]);
    }

    #[test]
    fn event_and_process_wrappers_forward_decompiled_arguments() {
        let seen = RefCell::new(Vec::new());
        assert_eq!(
            sub_5469b0(|manual, initial| {
                seen.borrow_mut().push((manual, initial));
                0x1111
            }),
            0x1111
        );
        assert_eq!(*seen.borrow(), [(false, false)]);
        seen.borrow_mut().clear();
        sub_546ac0(|manual, initial| {
            seen.borrow_mut().push((manual, initial));
            0
        });
        assert_eq!(*seen.borrow(), [(true, false)]);

        let seen = RefCell::new(Vec::new());
        assert_eq!(
            sub_546aa0(-1, 0x2222, |a1, a2, timeout| {
                seen.borrow_mut().push((a1, a2, timeout));
                0x3333
            }),
            0x3333
        );
        assert_eq!(*seen.borrow(), [(-1, 0x2222, 0xFFFF_FFFF)]);

        let log = RefCell::new(Vec::new());
        let answer = sub_546b30(
            0x44,
            |h| {
                log.borrow_mut().push((1u8, h));
                1
            },
            |h| {
                log.borrow_mut().push((2u8, h));
                0
            },
        );
        assert_eq!(answer, 0);
        assert_eq!(*log.borrow(), [(1, 0x44), (2, 0x44)]);

        assert_eq!(sub_54da40(|| 0x1234_5678), 0x1234_5678);
        assert_eq!(
            sub_566934("SAVEDATA\\config.dat", |path| {
                assert_eq!(path, "SAVEDATA\\config.dat");
                0x20
            }),
            0x20
        );
    }

    #[test]
    fn sub_53b480_selects_toggles_and_clears_cache() {
        let mut table = SelectionTable {
            selected: 1,
            toggle: 0,
            fields: vec![[1, 0, 0, 0, 0, 0], [2, 0, 0, 0, 0, 0], [3, 0, 0, 0, 0, 0]],
            cache: [7, 8],
        };
        assert_eq!(sub_53b480(&mut table, |f| f[0] == 2), Some(1));
        assert_eq!(table.selected, 1);
        assert_eq!(table.toggle, 1);
        assert_eq!(table.cache, [0, 0]);

        // Matching a different index does not toggle.
        table.cache = [7, 8];
        assert_eq!(sub_53b480(&mut table, |f| f[0] == 3), Some(2));
        assert_eq!(table.selected, 2);
        assert_eq!(table.toggle, 1);
        assert_eq!(table.cache, [0, 0]);

        // No match leaves the state alone.
        table.cache = [7, 8];
        assert_eq!(sub_53b480(&mut table, |f| f[0] == 99), None);
        assert_eq!(table.selected, 2);
        assert_eq!(table.toggle, 1);
        assert_eq!(table.cache, [7, 8]);
    }
}
