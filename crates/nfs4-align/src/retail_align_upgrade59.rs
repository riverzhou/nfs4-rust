//! Round 59: full models for the remaining partial rows of the fifth cleanup
//! group (`sub_537F30`, `sub_56CEC0`), re-derived from
//! `re/decompiled/all/`. Only functions modelled end to end are exposed here;
//! the ledger snippet lists only those rows.

#![allow(clippy::too_many_arguments, clippy::needless_range_loop)]

// ---------------------------------------------------------------------------
// sub_537F30 (0x00537F30)
// ---------------------------------------------------------------------------

/// One 24-byte vertex record starting at `flt_5C2EBC + 24*index`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub537f30Vertex {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
    pub color: u32,
    pub flags: u8,
}

/// Viewport/state globals read and written by `sub_537F30`.
#[derive(Clone, Debug, PartialEq)]
pub struct Sub537f30State {
    /// `dword_729284`: nonzero skips the whole routine.
    pub gate: i32,
    /// `dword_8287C0 & 1`: enables the three `sub_469170(6/1, ...)` probes.
    pub trace_enabled: bool,
    /// Bit patterns of the four float clip bounds (`dword_680F78..84`).
    pub x_min_bits: i32,
    pub x_max_bits: i32,
    pub y_min_bits: i32,
    pub y_max_bits: i32,
    /// Bit pattern of `dword_680F94` (near/far depth limit).
    pub w_limit_bits: i32,
    /// Constant z/w copied from `dword_5C2EB4`/`dword_5C2EB8` into every vertex.
    pub z: f32,
    pub w: f32,
    pub vertices: [Sub537f30Vertex; 4],
}

/// The two clip flags tested by `sub_4543D0`: exact raw-bit comparisons after
/// the float-to-int stores of the original compiler.
fn sub_537f30_clip(v: &Sub537f30Vertex, st: &Sub537f30State) -> u8 {
    if v.w < 0.0 || (v.w.to_bits() as i32) >= st.w_limit_bits {
        return 16;
    }
    let mut flags = 0u8;
    if v.y < 0.0 || (v.y.to_bits() as i32) < st.y_min_bits {
        flags = 8;
    } else if (v.y.to_bits() as i32) > st.y_max_bits {
        flags = 4;
    }
    if v.x < 0.0 || (v.x.to_bits() as i32) < st.x_min_bits {
        flags |= 1;
    } else if (v.x.to_bits() as i32) > st.x_max_bits {
        flags |= 2;
    }
    flags
}

/// `sub_537F30` (`0x00537F30`) complete body.
///
/// The routine writes four vertex records (`a1/a2/a5`, `a4/a3/a6`, `a4/a2/a6`,
/// `a1/a3/a5`), computes the two 16-byte clip flags from the *bit patterns* of
/// the converted float coordinates, emits the `sub_469170` notifications in
/// the original order, then calls `sub_4543D0(&v0, &v1)` (modelled by the
/// `clip` closure so the caller can run the real transform). Returns false and
/// does nothing when `dword_729284 != 0`.
pub fn sub_537f30_upgrade(
    st: &mut Sub537f30State,
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: u32,
    a6: u32,
    mut notify: impl FnMut(u32, i32),
    mut clip: impl FnMut(&mut Sub537f30Vertex, &mut Sub537f30Vertex),
) -> bool {
    if st.gate != 0 {
        return false;
    }
    if st.trace_enabled {
        notify(6, 1);
    }
    let fx1 = a1 as f32;
    let fy2 = a2 as f32;
    let fy3 = a3 as f32;
    let fx4 = a4 as f32;
    let x4 = Sub537f30Vertex {
        x: fx4,
        y: fy3,
        z: st.z,
        w: st.w,
        color: a6,
        flags: 0,
    };
    let x3 = Sub537f30Vertex {
        x: fx1,
        y: fy3,
        z: st.z,
        w: st.w,
        color: a5,
        flags: 0,
    };
    let x2 = Sub537f30Vertex {
        x: fx4,
        y: fy2,
        z: st.z,
        w: st.w,
        color: a6,
        flags: 0,
    };
    let x1 = Sub537f30Vertex {
        x: fx1,
        y: fy2,
        z: st.z,
        w: st.w,
        color: a5,
        flags: 0,
    };
    // The four records are stored from the end to the beginning in the
    // original; only the two flags (`unk_5C2ED0/EF0`) are newly overwritten,
    // the other two records keep their previous flags.
    let keep2 = st.vertices[2].flags;
    let keep3 = st.vertices[3].flags;
    st.vertices[2] = x2;
    st.vertices[3] = x3;
    st.vertices[0] = x1;
    st.vertices[1] = Sub537f30Vertex {
        x: x4.x,
        y: x4.y,
        z: x4.z,
        w: x4.w,
        color: x4.color,
        flags: 0,
    };
    st.vertices[0].flags = 0;
    st.vertices[1].flags = 0;
    st.vertices[2].flags = keep2;
    st.vertices[3].flags = keep3;
    notify(1, 0);
    let f0 = sub_537f30_clip(&st.vertices[0], st);
    let f1 = sub_537f30_clip(&st.vertices[1], st);
    st.vertices[0].flags = f0;
    st.vertices[1].flags = f1;
    let (v0, v1) = st.vertices.split_at_mut(1);
    clip(&mut v0[0], &mut v1[0]);
    if st.trace_enabled {
        notify(6, 0);
    }
    true
}

// ---------------------------------------------------------------------------
// sub_56CEC0 (0x0056CEC0)
// ---------------------------------------------------------------------------

/// Global state consumed by `sub_56CEC0`.
#[derive(Clone, Debug, PartialEq)]
pub struct Sub56cec0Env {
    /// `byte_5C448E == 0` gate.
    pub active: bool,
    /// `byte_5C448C` destination format selector (16, 15, 8).
    pub fmt: u32,
    /// `dword_5C447C/x_hi`, `dword_5C4480/y_hi`, in the same pixel units used
    /// by the caller arguments.
    pub x_min: i32,
    pub x_max: i32,
    pub y_min: i32,
    pub y_max: i32,
    /// `dword_5C712C`: 16 alpha/weight entries indexed by a nibble.
    pub weights: [u32; 16],
    /// `dword_5C449C` / `dword_5C44A0`: row/column offsets into the
    /// 16-bit destination buffer.
    pub row_offsets: Vec<i32>,
    pub col_offsets: Vec<i32>,
    /// `dword_5C4498` destination pitch in 16-bit words.
    pub dest_pitch_words: i32,
}

/// Format 16 (RGB565) weighted blend for one destination word.
pub fn sub_56cec0_blend565(word: u16, weight: u32) -> u16 {
    let mut w = weight;
    if w >= 0x1000_0000 {
        if w < 0xFC00_0000 {
            let v14 = ((word as u32) << 16) | ((word as u32) & 0xFF);
            let t = (((word & 0x07E0) as u32) << 8) + (v14 & 0xF800_001F);
            let prod = ((!w >> 24) as u64) * (t as u64);
            let add = (((prod as u32) >> 11) & 0xFF00)
                + ((((prod as u32) >> 5) as u8) as u32)
                + ((prod >> 32) as u32) * 0x1_0000;
            w = w.wrapping_add(add);
        }
        (((w & 0xFC00) >> 5) + ((w as u8 >> 3) as u32) + ((w & 0x00F8_0000) >> 8)) as u16
    } else {
        word
    }
}

/// Format 15 (ARGB1555) weighted blend for one destination word. The caller
/// still applies the unconditional `|= 0x80008000` on the even word.
pub fn sub_56cec0_blend1555(word: u16, weight: u32) -> u16 {
    let mut w = weight;
    if w >= 0x1000_0000 {
        if w < 0xFC00_0000 {
            let v22 = ((w >> 24) as u8 ^ 0xFF) as u64;
            let t = (word & 0x1F) as u64
                + (((word & 0x03E0) as u64) << 9)
                + (((word & 0x7C00) as u64) << 17);
            let prod = v22 * t;
            let add = (((prod as u32) >> 11) & 0xFF00)
                + ((((prod as u32) >> 5) as u8) as u32)
                + ((prod >> 32) as u32) * 0x1_0000;
            w = w.wrapping_add(add);
        }
        (w as u8 >> 3) as u16
            + ((w & 0x00F8_0000) >> 9) as u16
            + ((w & 0xF800) >> 6) as u16
            + 0x8000
    } else {
        word
    }
}

/// `sub_56CEC0` (`0x0056CEC0`), complete span blender.
///
/// `a1..a8` are the original arguments (`a1/a2` start column/row, `a3` byte
/// offset, `a4` source base pointer, `a5` start row, `a6` width in pixels,
/// `a7` height, `a8` source byte stride). `src` and `dst` are the backing
/// buffers; destination indices come from `row_offsets`/`col_offsets` plus the
/// caller's `dst` base. Format 8 and the out-of-range fallback call back into
/// `sub_56e8ec`/`sub_56e660` (the original delegates to them).
///
/// Returns the final low-word result (`v9` in the decompilation).
pub fn sub_56cec0_upgrade(
    env: &Sub56cec0Env,
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    a7: i32,
    a8: i32,
    src: &[u8],
    dst: &mut [u16],
    mut sub_56e8ec: impl FnMut(&[u32; 16], i32, i32, i32, i32, i32, i32) -> i32,
    mut sub_56e660: impl FnMut(i32, i32) -> i32,
) -> i32 {
    let half = (a6 + 1) >> 1;
    let mut v8 = a3 / 2 + a4 + 16 + a8 * a5;
    let mut v35 = a2;
    let in_bounds = env.active
        && a1 >= env.x_min
        && a1 < env.x_max
        && a2 >= env.y_min
        && a2 < env.y_max
        && a6 + a1 >= env.x_min
        && a6 + a1 < env.x_max
        && a7 + a2 >= env.y_min
        && a7 + a2 < env.y_max;
    if in_bounds {
        match env.fmt {
            16 | 15 => {
                let mut last = a8 - half;
                for _ in 0..a7 {
                    let mut out_index =
                        (env.row_offsets[v35 as usize] + env.col_offsets[a1 as usize]) as isize;
                    for _ in 0..half {
                        let b = src[v8 as usize];
                        let idx0 = (b >> 4) as usize;
                        let idx1 = (b & 0xF) as usize;
                        if env.fmt == 16 {
                            let w0 = env.weights[idx0];
                            let mut word0 = dst[out_index as usize];
                            dst[out_index as usize] = sub_56cec0_blend565(word0, w0);
                            let w1 = env.weights[idx1];
                            word0 = dst[out_index as usize + 1];
                            dst[out_index as usize + 1] = sub_56cec0_blend565(word0, w1);
                            last = ((dst[out_index as usize + 1] as u32) & 0xFF) as i32;
                        } else {
                            let w0 = env.weights[idx0];
                            let word0 = dst[out_index as usize];
                            dst[out_index as usize] = sub_56cec0_blend1555(word0, w0);
                            let w1 = env.weights[idx1];
                            let word1 = dst[out_index as usize + 1];
                            dst[out_index as usize + 1] = sub_56cec0_blend1555(word1, w1);
                            dst[out_index as usize] |= 0x8000;
                        }
                        out_index += 2;
                        v8 += 1;
                    }
                    v8 += a8 - half;
                    v35 += 1;
                    if env.fmt == 15 {
                        last = v35;
                    }
                }
                return last;
            }
            8 => {
                let dst_index = env.row_offsets[a2 as usize] + env.col_offsets[a1 as usize] + a1;
                return sub_56e8ec(
                    &env.weights,
                    v8,
                    dst_index,
                    half,
                    a7,
                    a8 - half,
                    env.dest_pitch_words - 2 * half,
                );
            }
            _ => {}
        }
    }
    let mut v9 = 0;
    if a7 > 0 {
        let mut row = a2;
        while row < a7 + a2 {
            v9 = a6;
            let mut col = 0;
            if a6 > 0 {
                let mut base = a1 + 1;
                while col < a6 {
                    let b = src[v8 as usize];
                    v8 += 1;
                    if b >> 4 != 0 {
                        v9 = sub_56e660(base, row);
                    }
                    if b & 0xF != 0 {
                        v9 = sub_56e660(base, row);
                    }
                    col += 2;
                    base += 2;
                }
            }
            v8 += a8 - half;
            row += 1;
        }
    }
    v9
}

// ---------------------------------------------------------------------------
// sub_56B140 (0x0056B140)
// ---------------------------------------------------------------------------

/// Callback table stored at `a1` plus its `+24/+28/+32` fields.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub56b140Layout {
    /// Six format callbacks for formats 4, 8, 15, 16, 24, 32.
    pub callbacks: [Option<usize>; 6],
    /// `*(a1+24)`: user callback which bypasses format conversion.
    pub user_cb: Option<usize>,
    /// `*(a1+28)`: only the value 2 keeps a converted callback un-wrapped.
    pub mode28: i32,
    /// `*(a1+32)`: optional override of `byte_5C448D`.
    pub override_fmt: u8,
}

/// Fields read from the image descriptor (`v4`), plus the `sub_57CC40`
/// result used as its `lo/hi` dwords.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub56b140Image {
    pub fmt: u8,
    pub width: i32,
    pub lo: i32,
    pub hi: i32,
}

/// Globals consumed by the routine.
#[derive(Clone, Debug, PartialEq)]
pub struct Sub56b140Env {
    /// `byte_5C6CFC`: stride table by format low 7 bits.
    pub stride_table: [u8; 128],
    /// `byte_5C448D` default destination format.
    pub default_fmt: u8,
    /// `byte_5C448C` destination format selector.
    pub fmt: u8,
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
    /// `dword_5C4498` destination pitch.
    pub pitch: i32,
    /// `dword_5C449C` / `dword_5C44A0`.
    pub row_offsets: Vec<i32>,
    pub col_offsets: Vec<i32>,
    /// `dword_5C44A4`: nonzero enables the budgeted scroll/advance loop.
    pub vblank: i32,
    /// `dword_5C3990` budget for the advancing loop.
    pub budget: i32,
}

/// Which callback was resolved for the blit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub56b140Callback {
    /// One of the six callbacks from `Sub56b140Layout::callbacks`.
    Format(usize),
    /// `*(a1+24)` (a user callback in `mode28 == 2` conversion).
    Custom(usize),
    /// `sub_56B110` wrapper around the selected format callback and the
    /// converted inner callback (`dword_A11334`/`dword_A11338`).
    Wrapped { fmt_index: usize, inner: usize },
}

/// Observable result of `sub_56B140`, in addition to callback invocations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub56b140Outcome {
    pub callback: Option<Sub56b140Callback>,
    pub calls: Vec<i32>,
    pub value: i32,
    pub freed: Option<i32>,
    pub converted: bool,
}

/// The six format callback indices selected by `byte_5C448C`.
pub fn sub_56b140_format_callback_index(fmt: u8) -> Option<usize> {
    match fmt {
        4 => Some(0),
        8 => Some(1),
        15 => Some(2),
        16 => Some(3),
        24 => Some(4),
        32 => Some(5),
        _ => None,
    }
}

/// `sub_56B140` (`0x0056B140`), complete blit wrapper.
///
/// `convert_cb` models `sub_56C230` (returns a callback id when conversion is
/// possible); `allocate` models `sub_56C3A0` (returns a new descriptor token
/// and descriptor when no direct callback exists); `free` models `sub_545B30`;
/// `advance` models `sub_55B000`. Every call into the selected row callback is
/// delivered through `on_call` with the destination offset (`v20`) used by the
/// original register argument.
pub fn sub_56b140_upgrade(
    layout: &Sub56b140Layout,
    image: Sub56b140Image,
    a3: i32,
    a4: i32,
    env: &Sub56b140Env,
    mut convert_cb: impl FnMut(&Sub56b140Layout, u8) -> Option<usize>,
    mut allocate: impl FnMut(bool, u8) -> Option<(usize, Sub56b140Image)>,
    mut on_call: impl FnMut(Sub56b140Callback, i32),
    mut free: impl FnMut(usize) -> i32,
    mut advance: impl FnMut() -> i32,
) -> Sub56b140Outcome {
    let mut img = image;
    let target_fmt = if layout.override_fmt != 0 {
        layout.override_fmt
    } else {
        env.default_fmt
    };
    let mut custom = layout.user_cb;
    let mut wrap_inner = None;
    let mut allocated = None;
    let mut converted = false;
    if custom.is_none() && img.fmt != target_fmt {
        if let Some(id) = convert_cb(layout, target_fmt) {
            if layout.mode28 != 2 {
                wrap_inner = Some(id);
            } else {
                custom = Some(id);
            }
            converted = true;
        } else {
            let take = layout.mode28 != 2;
            if let Some((token, new_image)) = allocate(take, target_fmt) {
                allocated = Some(token);
                img = new_image;
                converted = true;
            } else {
                return Sub56b140Outcome {
                    callback: None,
                    calls: Vec::new(),
                    value: 0,
                    freed: None,
                    converted: false,
                };
            }
        }
    }
    let mut stride = ((env.stride_table[(img.fmt & 0x7F) as usize] as i32) + 1) & !1;
    let mut width = img.width;
    let mut skip = img.lo - ((stride * width) >> 3);
    let mut height = img.hi >> 16;
    let mut x = a3;
    let mut y = a4;
    if env.top - y > 0 {
        height -= env.top - y;
        y = env.top;
    }
    if height + y - env.bottom > 0 {
        height = env.bottom - y;
    }
    let left_crop = env.left - x;
    if left_crop > 0 {
        width -= left_crop;
        x = env.left;
        skip += (stride * left_crop) >> 3;
    }
    let right_excess = width + x - env.right;
    if right_excess > 0 {
        width = env.right - x;
        skip += (stride * right_excess) >> 3;
    }
    let fmt_cb_index = sub_56b140_format_callback_index(env.fmt);
    let target = if let Some(id) = custom {
        Some(Sub56b140Callback::Custom(id))
    } else if let Some(idx) = fmt_cb_index {
        if let Some(inner) = wrap_inner {
            Some(Sub56b140Callback::Wrapped {
                fmt_index: idx,
                inner,
            })
        } else {
            layout.callbacks[idx].map(|_| Sub56b140Callback::Format(idx))
        }
    } else {
        None
    };
    let mut outcome = Sub56b140Outcome {
        callback: target,
        calls: Vec::new(),
        value: 0,
        freed: None,
        converted,
    };
    if width <= 0 || height <= 0 {
        if let Some(token) = allocated {
            let r = free(token);
            outcome.freed = Some(r);
            outcome.value = r;
        }
        return outcome;
    }
    let stride_dst = ((env.fmt as i32) + 1) & !1;
    let row_bytes = (width * stride_dst) >> 3;
    let mut dest = env.row_offsets[y as usize] + env.col_offsets[x as usize];
    let pitch = env.pitch;
    let tail = pitch - row_bytes;
    let mut result;
    if env.vblank == 0 {
        if tail != 0 || skip != 0 || matches!(target, Some(Sub56b140Callback::Wrapped { .. })) {
            result = 0;
            for _ in 0..height {
                if let Some(t) = target {
                    on_call(t, dest);
                }
                outcome.calls.push(dest);
                result = tail + row_bytes;
                dest += pitch;
            }
        } else {
            if let Some(t) = target {
                on_call(t, dest);
            }
            outcome.calls.push(dest);
            result = height * row_bytes;
        }
    } else {
        let mut acc = 0;
        let mut rows = height;
        result = 0;
        while rows != 0 {
            if let Some(t) = target {
                on_call(t, dest);
            }
            outcome.calls.push(dest);
            result = skip + ((width * stride) >> 3);
            dest += pitch;
            acc += width;
            if acc > env.budget {
                acc = 0;
                result = advance();
                if result == 0 {
                    outcome.value = 0;
                    return outcome;
                }
            }
            rows -= 1;
        }
    }
    outcome.value = result;
    if let Some(token) = allocated {
        let r = free(token);
        outcome.freed = Some(r);
        outcome.value = r;
    }
    outcome
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bits(v: f32) -> i32 {
        v.to_bits() as i32
    }

    fn base_state() -> Sub537f30State {
        Sub537f30State {
            gate: 0,
            trace_enabled: false,
            x_min_bits: bits(0.0),
            x_max_bits: bits(100.0),
            y_min_bits: bits(0.0),
            y_max_bits: bits(80.0),
            w_limit_bits: bits(200.0),
            z: 0.5,
            w: 1.0,
            vertices: [Sub537f30Vertex {
                x: 0.0,
                y: 0.0,
                z: 0.0,
                w: 0.0,
                color: 0,
                flags: 0x55,
            }; 4],
        }
    }

    #[test]
    fn sub_537f30_upgrade_full_state_and_order() {
        let mut st = base_state();
        let mut events = Vec::new();
        let mut clipped = Vec::new();
        let ran = sub_537f30_upgrade(
            &mut st,
            10,
            20,
            30,
            40,
            0xFF112233,
            0xFF445566,
            |a, b| events.push((a, b)),
            |a, b| clipped.push((a.x, a.y, a.flags, b.x, b.y, b.flags)),
        );
        assert!(ran);
        assert_eq!(events, vec![(1, 0)]);
        assert_eq!(st.vertices[0].x, 10.0);
        assert_eq!(st.vertices[0].y, 20.0);
        assert_eq!(st.vertices[0].color, 0xFF112233);
        assert_eq!(st.vertices[0].flags, 0);
        assert_eq!(st.vertices[1].x, 40.0);
        assert_eq!(st.vertices[1].y, 30.0);
        assert_eq!(st.vertices[1].color, 0xFF445566);
        assert_eq!(st.vertices[2].x, 40.0);
        assert_eq!(st.vertices[2].y, 20.0);
        assert_eq!(st.vertices[2].color, 0xFF445566);
        assert_eq!(st.vertices[2].flags, 0x55);
        assert_eq!(st.vertices[3].x, 10.0);
        assert_eq!(st.vertices[3].y, 30.0);
        assert_eq!(st.vertices[3].color, 0xFF112233);
        assert_eq!(st.vertices[3].flags, 0x55);
        assert_eq!(st.vertices[0].z, 0.5);
        assert_eq!(st.vertices[0].w, 1.0);
        assert_eq!(clipped, vec![(10.0, 20.0, 0, 40.0, 30.0, 0)]);
    }

    #[test]
    fn sub_537f30_upgrade_clip_flags_and_trace() {
        let mut st = base_state();
        st.trace_enabled = true;
        let mut events = Vec::new();
        sub_537f30_upgrade(
            &mut st,
            150,
            20,
            30,
            40,
            1,
            2,
            |a, b| events.push((a, b)),
            |_, _| {},
        );
        assert_eq!(events, vec![(6, 1), (1, 0), (6, 0)]);
        assert_eq!(st.vertices[0].flags, 2);

        // Negative x takes the first branch (1); y out of range gives 8/4.
        let mut st = base_state();
        st.x_min_bits = bits(5.0);
        st.y_max_bits = bits(25.0);
        sub_537f30_upgrade(&mut st, 4, 26, 0, 0, 0, 0, |_, _| {}, |_, _| {});
        assert_eq!(st.vertices[0].flags, 1 | 4);
        // y > max yields 4; x > max yields 2.
        let mut st = base_state();
        sub_537f30_upgrade(&mut st, 101, 81, 0, 0, 0, 0, |_, _| {}, |_, _| {});
        assert_eq!(st.vertices[0].flags, 2 | 4);
        // Depth limit / negative w returns only 16 for both vertices.
        let mut st = base_state();
        sub_537f30_upgrade(&mut st, 101, 81, 0, 0, 0, 0, |_, _| {}, |_, _| {});
        st.w = 300.0;
        sub_537f30_upgrade(&mut st, 0, 0, 0, 0, 0, 0, |_, _| {}, |_, _| {});
        assert_eq!(st.vertices[0].flags, 16);
        assert_eq!(st.vertices[1].flags, 16);
        // Exact limit uses >= (returns 16); just below is accepted.
        let mut st = base_state();
        st.w = 200.0;
        sub_537f30_upgrade(&mut st, 0, 0, 0, 0, 0, 0, |_, _| {}, |_, _| {});
        assert_eq!(st.vertices[0].flags, 16);
        st.w = 199.0;
        sub_537f30_upgrade(&mut st, 0, 0, 0, 0, 0, 0, |_, _| {}, |_, _| {});
        assert_eq!(st.vertices[0].flags, 0);
        // Gate suppresses writes and all callbacks.
        let mut st = base_state();
        st.gate = 1;
        let mut notified = false;
        let mut clipped = false;
        assert!(!sub_537f30_upgrade(
            &mut st,
            1,
            2,
            3,
            4,
            5,
            6,
            |_, _| notified = true,
            |_, _| clipped = true
        ));
        assert!(!notified && !clipped);
        assert_eq!(st.vertices[0].flags, 0x55);
    }

    fn env16() -> Sub56cec0Env {
        let mut weights = [0u32; 16];
        weights[2] = 0x1000_0000;
        weights[1] = 0x8000_0000;
        weights[3] = 0xC800_0000;
        weights[4] = 0xFC00_0000;
        Sub56cec0Env {
            active: true,
            fmt: 16,
            x_min: 0,
            x_max: 10,
            y_min: 0,
            y_max: 10,
            weights,
            row_offsets: (0..10).map(|y| y * 8).collect(),
            col_offsets: vec![0; 10],
            dest_pitch_words: 8,
        }
    }

    #[test]
    fn sub_56cec0_upgrade_rgb565_and_weight_boundaries() {
        // Reference points carried over from round 257 partial tests.
        assert_eq!(sub_56cec0_blend565(0x07E0, 0x1000_0000), 0x0740);
        assert_eq!(sub_56cec0_blend565(0x07E0, 0x8000_0000), 0x03E0);
        assert_eq!(sub_56cec0_blend565(0x07E0, 0xC800_0000), 0x01A0);
        assert_eq!(sub_56cec0_blend565(0x07E0, 0xFC00_0000), 0);
        assert_eq!(sub_56cec0_blend565(0x1234, 0x1000_0000), 0x09F2);
        assert_eq!(sub_56cec0_blend565(0x1234, 0x8000_0000), 0x0109);
        assert_eq!(sub_56cec0_blend565(0xFFFF, 0x8000_0000), 0x7BEF);
        assert_eq!(sub_56cec0_blend565(0x1234, 0x0FFF_FFFF), 0x1234);

        let env = env16();
        let src = [0u8; 16].into_iter().chain([0x21]).collect::<Vec<_>>();
        let mut dst = vec![0u16; 16];
        dst[0] = 0x07E0;
        dst[1] = 0x1234;
        let ret = sub_56cec0_upgrade(
            &env,
            0,
            0,
            0,
            0,
            0,
            2,
            1,
            4,
            &src,
            &mut dst,
            |_, _, _, _, _, _, _| panic!("fmt8 not used"),
            |_, _| panic!("fallback not used"),
        );
        assert_eq!(dst[0], 0x0740);
        assert_eq!(dst[1], 0x0109);
        assert_eq!(ret, 9);

        // Weight 0xFC000000 skips the blend and repacks the weight itself: 0.
        let mut env2 = env16();
        env2.weights[2] = 0xFC00_0000;
        let mut dst2 = vec![0u16; 4];
        dst2[0] = 0xFFFF;
        sub_56cec0_upgrade(
            &env2,
            0,
            0,
            0,
            0,
            0,
            2,
            1,
            4,
            &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x20],
            &mut dst2,
            |_, _, _, _, _, _, _| 0,
            |_, _| 0,
        );
        assert_eq!(dst2[0], 0);
    }

    #[test]
    fn sub_56cec0_upgrade_argb1555_format8_and_fallback() {
        // Format 15: 0x7FFF with weight 0x10000000 gives 0xF39C then the even
        // word is ORed with 0x8000.
        assert_eq!(sub_56cec0_blend1555(0x7FFF, 0x1000_0000), 0xF39C);
        let mut env = env16();
        env.fmt = 15;
        env.weights[2] = 0x1000_0000;
        env.weights[1] = 0x8000_0000;
        let mut src = vec![0u8; 16];
        src.push(0x21);
        let mut dst = vec![0u16; 8];
        dst[0] = 0x7FFF;
        dst[1] = 0x7FFF;
        let ret = sub_56cec0_upgrade(
            &env,
            0,
            0,
            0,
            0,
            0,
            2,
            1,
            4,
            &src,
            &mut dst,
            |_, _, _, _, _, _, _| 0,
            |_, _| 0,
        );
        assert_eq!(dst[0], 0xF39C | 0x8000);
        assert_eq!(dst[1], sub_56cec0_blend1555(0x7FFF, 0x8000_0000));
        assert_eq!(ret, 1);

        // Format 8 delegates with the computed pointer, half width, height,
        // pointer step and destination pitch arguments.
        let mut env8 = env16();
        env8.fmt = 8;
        env8.row_offsets = vec![0; 10];
        let src8 = vec![0u8; 32];
        let mut dst8 = vec![0u16; 8];
        let mut seen = None;
        sub_56cec0_upgrade(
            &env8,
            1,
            2,
            4,
            0,
            0,
            5,
            2,
            6,
            &src8,
            &mut dst8,
            |w, p, d, h, hh, s, pitch| {
                seen = Some((w[0], p, d, h, hh, s, pitch));
                7
            },
            |_, _| 0,
        );
        let (_, p, d, h, hh, s, pitch) = seen.unwrap();
        assert_eq!(p, 4 / 2 + 0 + 16);
        assert_eq!(h, 3); // (5+1)>>1
        assert_eq!((d, hh, s, pitch), (1, 2, 3, 2));
        // note: destination index is row_offsets[2]+col_offsets[1]+a1.

        // Out-of-bounds falls back to nibble callbacks for all rows.
        let mut env9 = env16();
        env9.fmt = 16;
        env9.x_min = 100; // forces out of bounds
        let mut calls = Vec::new();
        let mut src9 = vec![0u8; 24];
        src9[16] = 0x10;
        src9[17] = 0x01;
        src9[20] = 0x10;
        src9[21] = 0x01;
        let mut dst9 = vec![0u16; 8];
        sub_56cec0_upgrade(
            &env9,
            0,
            0,
            0,
            0,
            0,
            4,
            2,
            4,
            &src9,
            &mut dst9,
            |_, _, _, _, _, _, _| 0,
            |x, y| {
                calls.push((x, y));
                1
            },
        );
        assert_eq!(calls, vec![(1, 0), (3, 0), (1, 1), (3, 1)]);
        assert!(dst9.iter().all(|v| *v == 0));
    }

    fn env56() -> Sub56b140Env {
        let mut stride_table = [0u8; 128];
        stride_table[16] = 15;
        stride_table[24] = 23;
        Sub56b140Env {
            stride_table,
            default_fmt: 16,
            fmt: 16,
            left: 0,
            top: 0,
            right: 100,
            bottom: 100,
            pitch: 100,
            row_offsets: (0..100).map(|y| y * 100).collect(),
            col_offsets: vec![0; 100],
            vblank: 0,
            budget: 1000,
        }
    }

    fn layout56() -> Sub56b140Layout {
        Sub56b140Layout {
            callbacks: [Some(10), Some(11), Some(12), Some(13), Some(14), Some(15)],
            user_cb: None,
            mode28: 0,
            override_fmt: 0,
        }
    }

    #[test]
    fn sub_56b140_upgrade_clips_and_calls_all_rows() {
        let mut env = env56();
        env.left = 4;
        env.top = 2;
        env.right = 12;
        env.bottom = 7;
        let layout = layout56();
        let img = Sub56b140Image {
            fmt: 16,
            width: 12,
            lo: 40,
            hi: 8 << 16,
        };
        let mut calls = Vec::new();
        let outcome = sub_56b140_upgrade(
            &layout,
            img,
            0,
            0,
            &env,
            |_, _| panic!("no conversion"),
            |_, _| panic!("no allocation"),
            |cb, dest| calls.push((cb, dest)),
            |_| panic!("no free"),
            || panic!("no advance"),
        );
        // Crop top 2 rows, bottom to y=7 (5 rows), left 4 columns (width 8).
        assert_eq!(outcome.callback, Some(Sub56b140Callback::Format(3)));
        assert_eq!(calls.len(), 5);
        assert_eq!(calls[0], (Sub56b140Callback::Format(3), 200));
        assert_eq!(calls[1].1, 300);
        assert_eq!(calls[4].1, 600);
        assert_eq!(outcome.value, 100);
        assert_eq!(outcome.calls, vec![200, 300, 400, 500, 600]);
    }

    #[test]
    fn sub_56b140_upgrade_single_call_when_exact_fit() {
        let mut env = env56();
        env.pitch = 16;
        let layout = layout56();
        let img = Sub56b140Image {
            fmt: 16,
            width: 8,
            lo: 16,
            hi: 2 << 16,
        };
        let mut calls = Vec::new();
        let outcome = sub_56b140_upgrade(
            &layout,
            img,
            0,
            0,
            &env,
            |_, _| None,
            |_, _| None,
            |cb, dest| calls.push((cb, dest)),
            |_| 0,
            || 0,
        );
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].1, 0);
        assert_eq!(outcome.value, 2 * 16);
    }

    #[test]
    fn sub_56b140_upgrade_vblank_budget_and_conversion_paths() {
        let mut env = env56();
        env.vblank = 1;
        env.budget = 5;
        let layout = layout56();
        let img = Sub56b140Image {
            fmt: 16,
            width: 8,
            lo: 16,
            hi: 2 << 16,
        };
        let mut revents = Vec::new();
        let outcome = sub_56b140_upgrade(
            &layout,
            img,
            0,
            0,
            &env,
            |_, _| None,
            |_, _| None,
            |_, _| {},
            |_| 0,
            || {
                revents.push("advance");
                0
            },
        );
        assert_eq!(revents, vec!["advance"]);
        assert_eq!(outcome.value, 0);

        let mut layout = layout56();
        layout.mode28 = 1;
        let mut env2 = env56();
        env2.fmt = 16;
        let img = Sub56b140Image {
            fmt: 24,
            width: 8,
            lo: 0,
            hi: 1 << 16,
        };
        let mut calls = Vec::new();
        let mut seen_convert = None;
        let outcome = sub_56b140_upgrade(
            &layout,
            img,
            0,
            0,
            &env2,
            |_, target| {
                seen_convert = Some(target);
                Some(777)
            },
            |_, _| None,
            |cb, dest| calls.push((cb, dest)),
            |_| 0,
            || 0,
        );
        assert_eq!(seen_convert, Some(16));
        assert_eq!(
            outcome.callback,
            Some(Sub56b140Callback::Wrapped {
                fmt_index: 3,
                inner: 777
            })
        );
        assert_eq!(calls.len(), 1);

        let mut layout = layout56();
        layout.mode28 = 2;
        let outcome = sub_56b140_upgrade(
            &layout,
            img,
            0,
            0,
            &env2,
            |_, _| Some(778),
            |_, _| None,
            |_, _| {},
            |_| 0,
            || 0,
        );
        assert_eq!(outcome.callback, Some(Sub56b140Callback::Custom(778)));

        let mut layout = layout56();
        layout.user_cb = Some(55);
        let outcome = sub_56b140_upgrade(
            &layout,
            img,
            0,
            0,
            &env2,
            |_, _| panic!("no conversion when a user callback is set"),
            |_, _| None,
            |_, _| {},
            |_| 0,
            || 0,
        );
        assert_eq!(outcome.callback, Some(Sub56b140Callback::Custom(55)));
        assert!(!outcome.converted);

        let mut layout = layout56();
        layout.mode28 = 1;
        let mut alloc_args = None;
        let new_img = Sub56b140Image {
            fmt: 16,
            width: 8,
            lo: 16,
            hi: 1 << 16,
        };
        let outcome = sub_56b140_upgrade(
            &layout,
            img,
            0,
            0,
            &env2,
            |_, _| None,
            |take, fmt| {
                alloc_args = Some((take, fmt));
                Some((99, new_img))
            },
            |_, _| {},
            |token| {
                assert_eq!(token, 99);
                -7
            },
            || 0,
        );
        assert_eq!(alloc_args, Some((true, 16)));
        assert!(outcome.converted);
        assert_eq!(outcome.freed, Some(-7));
        assert_eq!(outcome.value, -7);
    }

    #[test]
    fn sub_56b140_format_callback_table_and_negative_span() {
        assert_eq!(sub_56b140_format_callback_index(4), Some(0));
        assert_eq!(sub_56b140_format_callback_index(8), Some(1));
        assert_eq!(sub_56b140_format_callback_index(15), Some(2));
        assert_eq!(sub_56b140_format_callback_index(16), Some(3));
        assert_eq!(sub_56b140_format_callback_index(24), Some(4));
        assert_eq!(sub_56b140_format_callback_index(32), Some(5));
        assert_eq!(sub_56b140_format_callback_index(0), None);
        assert_eq!(sub_56b140_format_callback_index(255), None);

        let env = env56();
        let layout = layout56();
        let img = Sub56b140Image {
            fmt: 16,
            width: 8,
            lo: 0,
            hi: 1 << 16,
        };
        let mut called = false;
        let mut freed = None;
        let outcome = sub_56b140_upgrade(
            &layout,
            img,
            150,
            0,
            &env,
            |_, _| None,
            |_, _| None,
            |_, _| called = true,
            |t| {
                freed = Some(t);
                5
            },
            || 0,
        );
        assert!(!called);
        assert_eq!(freed, None);
        assert_eq!(outcome.value, 0);
        assert_eq!(outcome.calls.len(), 0);
    }
}
