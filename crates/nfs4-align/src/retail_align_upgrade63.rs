//! Round 63: end-to-end model for `sub_4BEB60` (0x004BEB60).
//!
//! The Hex-Rays listing hides the register parameters of `__userpurge` /
//! `__usercall` helpers.  This model was therefore re-derived from the retail
//! instruction stream at 0x004BEB60..0x004BF2D1: every field access, both
//! scroll transitions, the three status callbacks (`eax=7/9/8`), the six
//! fixed `sub_537820` calls plus both stripe loops, the four `sub_4EC990`
//! query sites, the two `sub_536A10` tail calls and the closing callback
//! (`eax=0`, `ebx=this+0x26`) are reproduced with all register and stack
//! arguments.  Only `sub_4BEB60` is modelled here.

#![allow(clippy::too_many_arguments)]

/// One 8-byte row record at `this + 0x7A + 8*index`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub4beb60Row {
    /// word at `+0x7A` (also the low word of the dword passed to `sub_4BCCF0`).
    pub a: i16,
    /// word at `+0x7C`; added to the running y coordinate after each row.
    pub b: i16,
    /// word at `+0x7E`; copied into the packed draw record and used by `-1` in
    /// the highlight rectangle.
    pub c: i16,
    /// word at `+0x80`; used by `-1` in the highlight rectangle.
    pub d: i16,
}

/// The four 16-bit words of the packed record built on the stack and passed to
/// the callback via `ebx` for `eax=6`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub4beb60Packed {
    /// word at `[ebp-0x54]`: running vertical position.
    pub x: i16,
    /// word at `[ebp-0x52]`: running per-row height accumulator.
    pub y: i16,
    /// word at `[ebp-0x50]`: `row.c`.
    pub row_height: i16,
    /// word at `[ebp-0x4E]`: word at `this+0x6E`.
    pub step: i16,
}

/// Symbolic `ebx` value for the `[this+0x74]` callback.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub4beb60Ptr {
    Null,
    /// `this + 0x26`, used by the closing `eax=0` callback.
    ThisPlus26,
    /// Pointer to `this + 0x7A + 8*index` (`eax=5`).
    Row(usize),
    /// Pointer to the stack-built `Sub4beb60Packed` (`eax=6`).
    Packed(Sub4beb60Packed),
}

/// Argument object of the `sub_4EC990` (`eax = pointer`) queries.  `RectA`
/// points at `this+0xCA` and `RectB` at `this+0xD2`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub4beb60Query {
    Row { index: usize, row: Sub4beb60Row },
    Packed(Sub4beb60Packed),
    RectA { x: i16, y: i16 },
    RectB { x: i16, y: i16 },
}

/// Every observable action of `sub_4BEB60` in program order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sub4beb60Step {
    /// `sub_4BF420(eax=this)`.
    Sub4bf420 { a1: u32 },
    /// `sub_490430()` (`v24`).
    Sub490430,
    /// Indirect call through `[this+0x74]`: `ecx=this`, opcode in `eax`.
    Callback {
        op: u32,
        this: u32,
        edx: i32,
        ebx: Sub4beb60Ptr,
    },
    /// `sub_537820(a1@eax, a2@edx, a3@ecx, a4@ebx, a5..a8 on stack)`.
    Rect {
        eax: i32,
        edx: i32,
        ecx: i32,
        ebx: i32,
        stack: [i32; 4],
    },
    /// `sub_537950(a1@eax, a2@edx, a3@ecx, a4@ebx, a5 on stack)`.
    Outline {
        eax: i32,
        edx: i32,
        ecx: i32,
        ebx: i32,
        a5: i32,
    },
    /// `sub_4BCC10(a1@eax, a2@ecx, a3@ebx, a4 on stack)`.
    Bar { a1: i32, a2: i32, a3: i32, a4: i32 },
    /// `sub_4BCCF0` (three stack arguments).
    Box { a1: i32, a2: i32, a3: i32 },
    /// `sub_4EC990(eax=&query)`.
    Query(Sub4beb60Query),
    /// `sub_536A10(eax, edx, ebx)`.
    String { eax: i32, edx: i32, ebx: i32 },
}

/// Mutable state of the scrolling-panel object (`this`, 0xF0 bytes).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub4beb60State {
    /// word at `+0x0C`.
    pub min_y: i16,
    /// word at `+0x0E`.
    pub base_y: i16,
    /// word at `+0x58` (`[this+0x56] >> 16`).
    pub row_count: i16,
    /// words at `+0x5A + 2*i`; index 0 seeds `v16`, index `i` advances it.
    pub heights: [i16; 16],
    /// word at `+0x6E` (`[this+0x6C] >> 16`).
    pub step: i16,
    /// word at `+0x70` (`[this+0x6E] >> 16`).
    pub scroll: i16,
    /// word at `+0x78` (`[this+0x76] >> 16`).
    pub row_stride: i16,
    /// row records at `+0x7A + 8*i` (at least `row_count` entries).
    pub rows: Vec<Sub4beb60Row>,
    /// The 14 overlapping 16-bit words at `+0xCA..+0xE4`.  Index 0/1 are the
    /// first rect's x/y (`RectA`), index 4/5 the second rect's x/y (`RectB`).
    /// Indices 8/10 are the zero/active words of the first tail probe and 9/11
    /// those of the second; index 12 is the fourth `sub_4BCC10` argument and
    /// index 13 the third `sub_4BCCF0` argument.
    pub rect_words: [i16; 14],
    /// word at `+0xE8` (also the first draw-loop `j`).
    pub j_start: i16,
    /// word at `+0xEA` (`[this+0xE8] >> 16`).
    pub selected: i16,
    /// word at `+0xEC` (`[this+0xE8]` low word).
    pub state: i16,
    /// word at `+0xEE` (high word of the dword at `+0xEC`).
    pub y: i16,
}

/// Helpers called by `sub_4BEB60`.  Implementations record the call and can
/// choose the return value of each query / predicate.
pub trait Sub4beb60Host {
    fn sub_4bf420(&mut self, a1: u32);
    fn sub_490430(&mut self) -> bool;
    fn callback(&mut self, op: u32, this: u32, edx: i32, ebx: Sub4beb60Ptr) -> i32;
    fn sub_4ec990(&mut self, query: Sub4beb60Query) -> bool;
    fn sub_537820(&mut self, eax: i32, edx: i32, ecx: i32, ebx: i32, stack: [i32; 4]);
    fn sub_537950(&mut self, eax: i32, edx: i32, ecx: i32, ebx: i32, a5: i32);
    fn sub_4bcc10(&mut self, a1: i32, a2: i32, a3: i32, a4: i32);
    fn sub_4bccf0(&mut self, a1: i32, a2: i32, a3: i32);
    fn sub_536a10(&mut self, eax: i32, edx: i32, ebx: i32);
}

/// Colors used by the frame drawing: `var_28` and `var_24`.
pub const SUB_4BEB60_COLOR_A: i32 = 0xFF00AAAAu32 as i32;
pub const SUB_4BEB60_COLOR_B: i32 = 0xFF0000AAu32 as i32;
/// Fill color used by the six modified rectangles: `0x7F000000`.
pub const SUB_4BEB60_FILL: i32 = 0x7F000000;
/// Color used by the three `sub_537950` frame outlines: `0xFF000000`.
pub const SUB_4BEB60_FRAME: i32 = 0xFF000000u32 as i32;

/// `sub_4BEB60` (0x004BEB60): full panel update, returns `eax = 0`.
///
/// The two transitions run sequentially and each uses a wrapping 16-bit
/// update with signed 16-bit comparisons.  When the resulting state is 3 the
/// routine returns immediately; otherwise it performs the whole draw sequence
/// recorded in the host.  `a2` is the saved `edx` argument.
pub fn sub_4beb60_upgrade(
    state: &mut Sub4beb60State,
    this: u32,
    a2: i32,
    host: &mut dyn Sub4beb60Host,
) -> i32 {
    if state.state == 2 {
        state.y = state.y.wrapping_add(20);
        if state.y >= 680 {
            state.state = 3;
            state.y = 680;
        }
    }
    if state.state == 1 {
        state.y = state.y.wrapping_sub(20);
        if state.y <= state.min_y {
            state.state = 0;
            state.y = state.min_y;
        }
    }
    if state.state == 3 {
        return 0;
    }

    host.sub_4bf420(this);
    let v24 = host.sub_490430();
    // eax=7 with edx = selected; then eax=9 -> v25 and eax=8 -> v15.
    host.callback(7, this, i32::from(state.selected), Sub4beb60Ptr::Null);
    let v25 = host.callback(9, this, 0, Sub4beb60Ptr::Null);
    let v15 = host.callback(8, this, 0, Sub4beb60Ptr::Null);

    let v2 = i32::from(state.step).min(v15);
    let v23 = v2;
    let v22 = (v2 + 1) * i32::from(state.step);
    let v34 = i32::from(state.row_stride);
    let color_a = SUB_4BEB60_COLOR_A;
    let color_b = SUB_4BEB60_COLOR_B;
    let base_y = i32::from(state.base_y);
    let st = i32::from(state.state);

    // The decompiler only shows the four stack words of these __userpurge
    // calls; the register arguments below come from the instruction stream.
    host.sub_537820(st, base_y, v22 + 4, v34 + 4, [SUB_4BEB60_FILL; 4]);
    host.sub_537950(st, base_y, v22 + 2, v34 + 2, SUB_4BEB60_FRAME);
    host.sub_537820(
        st - 2,
        base_y - 2,
        2,
        v34 + 4,
        [color_a, color_b, color_b, color_a],
    );
    host.sub_537820(st - 2, base_y + v22 + 2, 2, v34 + 4, [color_b; 4]);
    host.sub_537820(
        st - 2,
        base_y - 2,
        v22 + 4,
        2,
        [color_a, color_a, color_b, color_b],
    );
    host.sub_537820(st + v34, base_y - 2, v22 + 4, 2, [color_b; 4]);
    if i32::from(state.scroll) < v15 {
        host.sub_4bcc10(
            i32::from(state.rect_words[1]),
            v22 + 6,
            22,
            i32::from(state.rect_words[12]),
        );
    }
    host.sub_537820(
        st,
        base_y + i32::from(state.step) - 1,
        2,
        v34,
        [color_a, color_b, color_b, color_a],
    );

    // Row-stripe loop: v23 iterations, starting at base_y + step.
    let mut v18 = base_y + i32::from(state.step);
    for _ in 0..v23 {
        host.sub_537820(st, v18, 1, v34, [color_a, color_b, color_b, color_a]);
        v18 += i32::from(state.step);
    }

    // Height-accumulation stripes: starts at base_y + heights[0], and after
    // the iteration at index v19 advances by heights[v19].
    let mut v16 = base_y + i32::from(state.heights[0]);
    let mut v19 = 1i32;
    while v19 < i32::from(state.row_count) {
        host.sub_537820(v16, base_y, v22, 1, [color_a, color_a, color_b, color_b]);
        v16 += i32::from(state.heights[v19 as usize]);
        v19 += 1;
    }

    // `sub_4BCCF0(dword@0x7A, dword@0x7E, word@0xE4)` for the selected row,
    // only when `v25 != 0` and the final state is 0.
    if v25 != 0 && state.state == 0 {
        let r = state.rows[usize::from(state.selected as u16)];
        let a1 = (u32::from(r.a as u16) | (u32::from(r.b as u16) << 16)) as i32;
        let a2 = (u32::from(r.c as u16) | (u32::from(r.d as u16) << 16)) as i32;
        host.sub_4bccf0(a1, a2, i32::from(state.rect_words[13]));
    }

    // `v25 != 0 && a2 != 0` short-circuits the row query; the loop bound is
    // the signed count at +0x58.
    let row_count = i32::from(state.row_count);
    let mut i = 0i32;
    while i < row_count {
        let idx = i as usize;
        let mut flags = 0i32;
        let v4 = v25 != 0
            && a2 != 0
            && host.sub_4ec990(Sub4beb60Query::Row {
                index: idx,
                row: state.rows[idx],
            });
        if i32::from(state.selected) == i {
            flags |= 1;
        }
        if v24 {
            flags |= 2;
        }
        if v4 {
            flags |= 4;
            let r = state.rows[idx];
            host.sub_537950(
                i32::from(r.b) + 1,
                i32::from(r.a),
                i32::from(r.d) - 1,
                i32::from(r.c) - 1,
                -1,
            );
        }
        host.callback(5, this, (flags << 16) | i, Sub4beb60Ptr::Row(idx));
        i += 1;
    }

    // Draw loop.  The query at eax=6 runs whenever a2 != 0 (independently of
    // v25); v25 only gates the `flags |= 4` and the outline call.
    let mut v27 = i32::from(state.step) + base_y;
    let mut v21 = 0i32;
    let mut j = i32::from(state.j_start);
    while v21 < v23 && j < v15 {
        let mut v17 = i32::from(state.y);
        let mut k = 0i32;
        while k < row_count {
            let idx = k as usize;
            let r = state.rows[idx];
            let packed = Sub4beb60Packed {
                x: v27 as i16,
                y: v17 as i16,
                row_height: r.c,
                step: state.step,
            };
            let mut flags = 0i32;
            if i32::from(state.selected) == k {
                flags |= 1;
            }
            if v24 {
                flags |= 2;
            }
            if a2 != 0 && host.sub_4ec990(Sub4beb60Query::Packed(packed)) && v25 != 0 {
                flags |= 4;
                host.sub_537950(
                    i32::from(r.b) + 1,
                    i32::from(r.a),
                    i32::from(r.d) - 1,
                    i32::from(r.c) - 1,
                    -1,
                );
            }
            host.callback(
                6,
                this,
                (flags << 16) | (j << 8) | k,
                Sub4beb60Ptr::Packed(packed),
            );
            v17 = v17.wrapping_add(i32::from(r.b));
            k += 1;
        }
        v27 += i32::from(state.step);
        v21 += 1;
        j += 1;
    }

    if i32::from(state.scroll) < v15 {
        if state.j_start != 0 {
            let active = host.sub_4ec990(Sub4beb60Query::RectA {
                x: state.rect_words[0],
                y: state.rect_words[1],
            });
            let value = if active {
                state.rect_words[10]
            } else {
                state.rect_words[8]
            };
            host.sub_536a10(
                i32::from(value),
                i32::from(state.rect_words[1]),
                i32::from(state.rect_words[0]),
            );
        }
        if i32::from(state.scroll) + i32::from(state.j_start) < v15 {
            let active = host.sub_4ec990(Sub4beb60Query::RectB {
                x: state.rect_words[4],
                y: state.rect_words[5],
            });
            let value = if active {
                state.rect_words[11]
            } else {
                state.rect_words[9]
            };
            host.sub_536a10(
                i32::from(value),
                i32::from(state.rect_words[5]),
                i32::from(state.rect_words[4]),
            );
        }
    }

    host.callback(0, this, 0, Sub4beb60Ptr::ThisPlus26);
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Test host: records every call and lets each scenario choose the return
    /// values of the status callbacks and the `sub_4EC990` query sites.
    #[derive(Default)]
    struct Recorder {
        v24: bool,
        v25: i32,
        v15: i32,
        rows: Vec<bool>,
        packed: bool,
        rect_a: bool,
        rect_b: bool,
        trace: Vec<Sub4beb60Step>,
    }

    impl Recorder {
        fn new(v24: bool, v25: i32, v15: i32) -> Self {
            Self {
                v24,
                v25,
                v15,
                ..Self::default()
            }
        }
    }

    impl Sub4beb60Host for Recorder {
        fn sub_4bf420(&mut self, a1: u32) {
            self.trace.push(Sub4beb60Step::Sub4bf420 { a1 });
        }

        fn sub_490430(&mut self) -> bool {
            self.trace.push(Sub4beb60Step::Sub490430);
            self.v24
        }

        fn callback(&mut self, op: u32, this: u32, edx: i32, ebx: Sub4beb60Ptr) -> i32 {
            self.trace
                .push(Sub4beb60Step::Callback { op, this, edx, ebx });
            match op {
                9 => self.v25,
                8 => self.v15,
                _ => 0,
            }
        }

        fn sub_4ec990(&mut self, query: Sub4beb60Query) -> bool {
            self.trace.push(Sub4beb60Step::Query(query));
            match query {
                Sub4beb60Query::Row { index, .. } => self.rows.get(index).copied().unwrap_or(false),
                Sub4beb60Query::Packed(_) => self.packed,
                Sub4beb60Query::RectA { .. } => self.rect_a,
                Sub4beb60Query::RectB { .. } => self.rect_b,
            }
        }

        fn sub_537820(&mut self, eax: i32, edx: i32, ecx: i32, ebx: i32, stack: [i32; 4]) {
            self.trace.push(Sub4beb60Step::Rect {
                eax,
                edx,
                ecx,
                ebx,
                stack,
            });
        }

        fn sub_537950(&mut self, eax: i32, edx: i32, ecx: i32, ebx: i32, a5: i32) {
            self.trace.push(Sub4beb60Step::Outline {
                eax,
                edx,
                ecx,
                ebx,
                a5,
            });
        }

        fn sub_4bcc10(&mut self, a1: i32, a2: i32, a3: i32, a4: i32) {
            self.trace.push(Sub4beb60Step::Bar { a1, a2, a3, a4 });
        }

        fn sub_4bccf0(&mut self, a1: i32, a2: i32, a3: i32) {
            self.trace.push(Sub4beb60Step::Box { a1, a2, a3 });
        }

        fn sub_536a10(&mut self, eax: i32, edx: i32, ebx: i32) {
            self.trace.push(Sub4beb60Step::String { eax, edx, ebx });
        }
    }

    fn base_state() -> Sub4beb60State {
        Sub4beb60State {
            min_y: 100,
            base_y: 50,
            row_count: 3,
            heights: [10, 20, 30, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            step: 7,
            scroll: 2,
            row_stride: 40,
            rows: vec![
                Sub4beb60Row {
                    a: 11,
                    b: 12,
                    c: 13,
                    d: 14,
                },
                Sub4beb60Row {
                    a: 21,
                    b: 22,
                    c: 23,
                    d: 24,
                },
                Sub4beb60Row {
                    a: 31,
                    b: 32,
                    c: 33,
                    d: 34,
                },
            ],
            rect_words: [
                100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113,
            ],
            j_start: 2,
            selected: 1,
            state: 0,
            y: 8,
        }
    }

    fn rect(eax: i32, edx: i32, ecx: i32, ebx: i32, stack: [i32; 4]) -> Sub4beb60Step {
        Sub4beb60Step::Rect {
            eax,
            edx,
            ecx,
            ebx,
            stack,
        }
    }

    #[test]
    fn retail_align_upgrade63_sub_4beb60_scroll_transitions_and_gate() {
        // state 2: +20; reaching 680 switches to 3 and skips the whole body.
        let mut s = base_state();
        s.state = 2;
        s.y = 660;
        let mut h = Recorder::new(false, 0, 0);
        assert_eq!(sub_4beb60_upgrade(&mut s, 0x1000, 0, &mut h), 0);
        assert_eq!((s.state, s.y), (3, 680));
        assert!(h.trace.is_empty());

        // state 3 at entry: immediate return, nothing changed or called.
        let mut s = base_state();
        s.state = 3;
        s.y = 77;
        let mut h = Recorder::new(true, 1, 1);
        assert_eq!(sub_4beb60_upgrade(&mut s, 0x1000, 1, &mut h), 0);
        assert_eq!((s.state, s.y), (3, 77));
        assert!(h.trace.is_empty());

        // state 2 below the clamp keeps animating and executes the body.
        let mut s = base_state();
        s.state = 2;
        s.y = 100;
        let mut h = Recorder::new(false, 0, 0);
        assert_eq!(sub_4beb60_upgrade(&mut s, 0x1000, 0, &mut h), 0);
        assert_eq!((s.state, s.y), (2, 120));
        assert_eq!(
            &h.trace[..3],
            &[
                Sub4beb60Step::Sub4bf420 { a1: 0x1000 },
                Sub4beb60Step::Sub490430,
                Sub4beb60Step::Callback {
                    op: 7,
                    this: 0x1000,
                    edx: 1,
                    ebx: Sub4beb60Ptr::Null
                }
            ]
        );

        // state 1: -20 until min_y, then state 0 with y = min_y; the body
        // still runs because state 0 is not the early-return state.
        let mut s = base_state();
        s.state = 1;
        s.y = 120;
        let mut h = Recorder::new(false, 0, 0);
        assert_eq!(sub_4beb60_upgrade(&mut s, 0x1000, 0, &mut h), 0);
        assert_eq!((s.state, s.y), (0, 100));
        assert_eq!(h.trace[0], Sub4beb60Step::Sub4bf420 { a1: 0x1000 });

        // state 1 above min_y: -20 only.
        let mut s = base_state();
        s.state = 1;
        s.y = 130;
        let mut h = Recorder::new(false, 0, 0);
        assert_eq!(sub_4beb60_upgrade(&mut s, 0x1000, 0, &mut h), 0);
        assert_eq!((s.state, s.y), (1, 110));
    }

    #[test]
    fn retail_align_upgrade63_sub_4beb60_full_draw_trace() {
        let mut s = base_state();
        let mut h = Recorder::new(true, 1, 3);
        h.rows = vec![true, true, true];
        h.packed = true;
        h.rect_a = true;
        h.rect_b = true;
        let ret = sub_4beb60_upgrade(&mut s, 0x1000, 1, &mut h);
        assert_eq!(ret, 0);
        // 3 status callbacks + 6 fixed rects + bar + 1 rect + 3 stripe rects
        // + 2 height rects + 1 box + 3 row callbacks + 3 draw callbacks + tail
        // query and string + closing callback = 40 steps.
        assert_eq!(h.trace.len(), 40);

        let a = SUB_4BEB60_COLOR_A;
        let b = SUB_4BEB60_COLOR_B;
        let m = SUB_4BEB60_FILL;
        assert_eq!(h.trace[0], Sub4beb60Step::Sub4bf420 { a1: 0x1000 });
        assert_eq!(h.trace[1], Sub4beb60Step::Sub490430);
        assert_eq!(
            h.trace[2],
            Sub4beb60Step::Callback {
                op: 7,
                this: 0x1000,
                edx: 1,
                ebx: Sub4beb60Ptr::Null
            }
        );
        assert_eq!(
            h.trace[3],
            Sub4beb60Step::Callback {
                op: 9,
                this: 0x1000,
                edx: 0,
                ebx: Sub4beb60Ptr::Null
            }
        );
        assert_eq!(
            h.trace[4],
            Sub4beb60Step::Callback {
                op: 8,
                this: 0x1000,
                edx: 0,
                ebx: Sub4beb60Ptr::Null
            }
        );

        // v2 = min(7,3) = 3, v22 = (3+1)*7 = 28, v34 = 40, base_y = 50.
        assert_eq!(h.trace[5], rect(0, 50, 32, 44, [m; 4]));
        assert_eq!(
            h.trace[6],
            Sub4beb60Step::Outline {
                eax: 0,
                edx: 50,
                ecx: 30,
                ebx: 42,
                a5: SUB_4BEB60_FRAME
            }
        );
        assert_eq!(h.trace[7], rect(-2, 48, 2, 44, [a, b, b, a]));
        assert_eq!(h.trace[8], rect(-2, 80, 2, 44, [b; 4]));
        assert_eq!(h.trace[9], rect(-2, 48, 32, 2, [a, a, b, b]));
        assert_eq!(h.trace[10], rect(40, 48, 32, 2, [b; 4]));
        // scroll 2 < v15 3: sub_4BCC10(word@CC, v22+6, 22, word@E2).
        assert_eq!(
            h.trace[11],
            Sub4beb60Step::Bar {
                a1: 101,
                a2: 34,
                a3: 22,
                a4: 112
            }
        );
        assert_eq!(h.trace[12], rect(0, 56, 2, 40, [a, b, b, a]));
        // Three stripe rows at y = 57, 64, 71.
        assert_eq!(h.trace[13], rect(0, 57, 1, 40, [a, b, b, a]));
        assert_eq!(h.trace[14], rect(0, 64, 1, 40, [a, b, b, a]));
        assert_eq!(h.trace[15], rect(0, 71, 1, 40, [a, b, b, a]));
        // Height stripes: 50+heights[0]=60, then 80.
        assert_eq!(h.trace[16], rect(60, 50, 28, 1, [a, a, b, b]));
        assert_eq!(h.trace[17], rect(80, 50, 28, 1, [a, a, b, b]));
        // v25 != 0 and final state 0: sub_4BCCF0 for selected row 1 with the
        // dwords at +0x7A/+0x7E and the word at +0xE4.
        assert_eq!(
            h.trace[18],
            Sub4beb60Step::Box {
                a1: (22 << 16) | 21,
                a2: (24 << 16) | 23,
                a3: 113
            }
        );

        // Per-row flags loop: every row has query true, v24 true, v25 true,
        // so flags are 6 (row 0), 7 (selected row 1), 6 (row 2).
        let mut idx = 19;
        for (i, (flags, r)) in [(6i32, s.rows[0]), (7, s.rows[1]), (6, s.rows[2])]
            .into_iter()
            .enumerate()
        {
            assert_eq!(
                h.trace[idx],
                Sub4beb60Step::Query(Sub4beb60Query::Row { index: i, row: r })
            );
            assert_eq!(
                h.trace[idx + 1],
                Sub4beb60Step::Outline {
                    eax: i32::from(r.b) + 1,
                    edx: i32::from(r.a),
                    ecx: i32::from(r.d) - 1,
                    ebx: i32::from(r.c) - 1,
                    a5: -1
                }
            );
            assert_eq!(
                h.trace[idx + 2],
                Sub4beb60Step::Callback {
                    op: 5,
                    this: 0x1000,
                    edx: (flags << 16) | i as i32,
                    ebx: Sub4beb60Ptr::Row(i)
                }
            );
            idx += 3;
        }

        // Draw loop: j starts at 2 (< 3) so exactly one outer iteration.
        // Packed record: (x=v27=57, y=running y, row.c, step=7).
        let expect_packed = [
            Sub4beb60Packed {
                x: 57,
                y: 8,
                row_height: 13,
                step: 7,
            },
            Sub4beb60Packed {
                x: 57,
                y: 20,
                row_height: 23,
                step: 7,
            },
            Sub4beb60Packed {
                x: 57,
                y: 42,
                row_height: 33,
                step: 7,
            },
        ];
        let expect_flags = [6i32, 7, 6];
        for k in 0..3 {
            let r = s.rows[k];
            assert_eq!(
                h.trace[idx],
                Sub4beb60Step::Query(Sub4beb60Query::Packed(expect_packed[k]))
            );
            assert_eq!(
                h.trace[idx + 1],
                Sub4beb60Step::Outline {
                    eax: i32::from(r.b) + 1,
                    edx: i32::from(r.a),
                    ecx: i32::from(r.d) - 1,
                    ebx: i32::from(r.c) - 1,
                    a5: -1
                }
            );
            assert_eq!(
                h.trace[idx + 2],
                Sub4beb60Step::Callback {
                    op: 6,
                    this: 0x1000,
                    edx: (expect_flags[k] << 16) | (2 << 8) | k as i32,
                    ebx: Sub4beb60Ptr::Packed(expect_packed[k])
                }
            );
            idx += 3;
        }

        // Tail: j_start != 0 queries RectA (true -> word@DE = 110) and calls
        // sub_536A10(eax=110, edx=word@CC=101, ebx=word@CA=100).  The second
        // tail condition is false because 2+2 >= 3.
        assert_eq!(
            h.trace[idx],
            Sub4beb60Step::Query(Sub4beb60Query::RectA { x: 100, y: 101 })
        );
        assert_eq!(
            h.trace[idx + 1],
            Sub4beb60Step::String {
                eax: 110,
                edx: 101,
                ebx: 100
            }
        );
        idx += 2;
        assert_eq!(
            h.trace[idx],
            Sub4beb60Step::Callback {
                op: 0,
                this: 0x1000,
                edx: 0,
                ebx: Sub4beb60Ptr::ThisPlus26
            }
        );
    }

    #[test]
    fn retail_align_upgrade63_sub_4beb60_no_query_branch_and_flags() {
        // a2 = 0 and v25 = 0: neither query site runs.  scroll == v15 skips
        // the bar and both tail conditions.  j_start = 0 gives two outer draw
        // iterations for one row.
        let mut s = base_state();
        s.row_count = 1;
        s.rows.truncate(1);
        s.selected = 0;
        s.j_start = 0;
        s.scroll = 2;
        s.y = 1;
        let mut h = Recorder::new(false, 0, 2);
        assert_eq!(sub_4beb60_upgrade(&mut s, 0x2000, 0, &mut h), 0);
        assert!(!h.trace.iter().any(|t| matches!(t, Sub4beb60Step::Query(_))));
        // Only the one unconditional frame outline remains.
        assert_eq!(
            h.trace
                .iter()
                .filter(|t| matches!(t, Sub4beb60Step::Outline { .. }))
                .count(),
            1
        );
        assert!(!h
            .trace
            .iter()
            .any(|t| matches!(t, Sub4beb60Step::Bar { .. })));
        assert!(!h
            .trace
            .iter()
            .any(|t| matches!(t, Sub4beb60Step::String { .. })));

        // v2 = min(7,2)=2 -> v23=2, v22=(2+1)*7=21, one height-free row flag
        // callback (flags = selected bit = 1) and two draw callbacks whose
        // low bytes encode j=0,1 and k=0.
        let cb5: Vec<_> = h
            .trace
            .iter()
            .filter_map(|t| match t {
                Sub4beb60Step::Callback { op: 5, edx, .. } => Some(*edx),
                _ => None,
            })
            .collect();
        assert_eq!(cb5, vec![(1 << 16) | 0]);
        let cb6: Vec<_> = h
            .trace
            .iter()
            .filter_map(|t| match t {
                Sub4beb60Step::Callback { op: 6, edx, .. } => Some(*edx),
                _ => None,
            })
            .collect();
        assert_eq!(cb6, vec![1 << 16, (1 << 16) | (1 << 8)]);
        // Draw loop ran twice: two callbacks, no outlines.
        assert_eq!(
            h.trace.last(),
            Some(&Sub4beb60Step::Callback {
                op: 0,
                this: 0x2000,
                edx: 0,
                ebx: Sub4beb60Ptr::ThisPlus26
            })
        );
    }

    #[test]
    fn retail_align_upgrade63_sub_4beb60_v25_zero_queries_only_in_draw_loop() {
        // v25 == 0 with a2 != 0: the flags loop short-circuits before
        // sub_4EC990, while the draw loop still queries the packed record but
        // never sets bit 4 or calls sub_537950.
        let mut s = base_state();
        s.scroll = 5; // scroll >= v15 -> no bar/tail
        s.j_start = 4; // 4 < 5: exactly one draw-loop iteration
        let mut h = Recorder::new(false, 0, 5);
        h.packed = true;
        h.rows = vec![true, true, true];
        assert_eq!(sub_4beb60_upgrade(&mut s, 0x3000, 1, &mut h), 0);
        assert_eq!(
            h.trace
                .iter()
                .filter(|t| matches!(t, Sub4beb60Step::Query(Sub4beb60Query::Row { .. })))
                .count(),
            0
        );
        assert_eq!(
            h.trace
                .iter()
                .filter(|t| matches!(t, Sub4beb60Step::Query(Sub4beb60Query::Packed(_))))
                .count(),
            3
        );
        // Only the one unconditional frame outline remains.
        assert_eq!(
            h.trace
                .iter()
                .filter(|t| matches!(t, Sub4beb60Step::Outline { .. }))
                .count(),
            1
        );
        let cb6: Vec<_> = h
            .trace
            .iter()
            .filter_map(|t| match t {
                Sub4beb60Step::Callback { op: 6, edx, .. } => Some(*edx),
                _ => None,
            })
            .collect();
        // selected=1 -> 1, others 0; no bit 2 (v24 false), no bit 4 (v25 0).
        assert_eq!(cb6, vec![4 << 8, (1 << 16) | (4 << 8) | 1, (4 << 8) | 2]);
    }

    #[test]
    fn retail_align_upgrade63_sub_4beb60_tail_second_probe_and_false_values() {
        // j_start = 0: first tail is skipped.  scroll 1 < v15 5, so the
        // second probe runs; RectB false selects word@DC (109) with
        // edx=word@D4 (105), ebx=word@D2 (104).
        let mut s = base_state();
        s.j_start = 0;
        s.scroll = 1;
        s.row_count = 0;
        s.rows.clear();
        let mut h = Recorder::new(false, 0, 5);
        assert_eq!(sub_4beb60_upgrade(&mut s, 0x4000, 0, &mut h), 0);
        let tail: Vec<_> = h
            .trace
            .iter()
            .filter(|t| {
                matches!(
                    t,
                    Sub4beb60Step::Query(Sub4beb60Query::RectB { .. })
                        | Sub4beb60Step::String { .. }
                )
            })
            .cloned()
            .collect();
        assert_eq!(
            tail,
            vec![
                Sub4beb60Step::Query(Sub4beb60Query::RectB { x: 104, y: 105 }),
                Sub4beb60Step::String {
                    eax: 109,
                    edx: 105,
                    ebx: 104
                }
            ]
        );

        // j_start != 0, RectA false selects word@DA (108) with edx=word@CC
        // (101), ebx=word@CA (100).
        let mut s = base_state();
        s.j_start = 1;
        s.scroll = 1;
        s.row_count = 0;
        s.rows.clear();
        let mut h = Recorder::new(false, 0, 3);
        h.rect_b = true;
        assert_eq!(sub_4beb60_upgrade(&mut s, 0x4001, 0, &mut h), 0);
        let tail: Vec<_> = h
            .trace
            .iter()
            .filter(|t| {
                matches!(
                    t,
                    Sub4beb60Step::Query(Sub4beb60Query::RectA { .. })
                        | Sub4beb60Step::Query(Sub4beb60Query::RectB { .. })
                        | Sub4beb60Step::String { .. }
                )
            })
            .cloned()
            .collect();
        assert_eq!(
            tail,
            vec![
                Sub4beb60Step::Query(Sub4beb60Query::RectA { x: 100, y: 101 }),
                Sub4beb60Step::String {
                    eax: 108,
                    edx: 101,
                    ebx: 100
                },
                Sub4beb60Step::Query(Sub4beb60Query::RectB { x: 104, y: 105 }),
                Sub4beb60Step::String {
                    eax: 111,
                    edx: 105,
                    ebx: 104
                }
            ]
        );
    }

    #[test]
    fn retail_align_upgrade63_sub_4beb60_box_requires_v25_and_state_zero() {
        // No rows, v15 = 0: only the fixed frame calls and status callbacks
        // remain.  State 1 above min_y stays 1, so the box is not drawn even
        // though v25 = 1.
        let mut s = base_state();
        s.row_count = 0;
        s.state = 1;
        s.y = 130;
        let mut h = Recorder::new(false, 1, 0);
        assert_eq!(sub_4beb60_upgrade(&mut s, 0x5000, 0, &mut h), 0);
        assert_eq!((s.state, s.y), (1, 110));
        assert!(!h
            .trace
            .iter()
            .any(|t| matches!(t, Sub4beb60Step::Box { .. })));

        // The same state 1 at y = min_y becomes state 0, which triggers the
        // selected-row box: dwords at +0x7A/+0x7E and word at +0xE4.
        let mut s = base_state();
        s.row_count = 0;
        s.state = 1;
        s.y = 120;
        let mut h = Recorder::new(false, 1, 0);
        assert_eq!(sub_4beb60_upgrade(&mut s, 0x5001, 0, &mut h), 0);
        assert_eq!((s.state, s.y), (0, 100));
        let boxes: Vec<_> = h
            .trace
            .iter()
            .filter(|t| matches!(t, Sub4beb60Step::Box { .. }))
            .cloned()
            .collect();
        assert_eq!(
            boxes,
            vec![Sub4beb60Step::Box {
                a1: (22 << 16) | 21,
                a2: (24 << 16) | 23,
                a3: 113
            }]
        );

        // Final state 0 but v25 = 0: no box.
        let mut s = base_state();
        s.row_count = 0;
        s.state = 0;
        let mut h = Recorder::new(false, 0, 0);
        assert_eq!(sub_4beb60_upgrade(&mut s, 0x5002, 0, &mut h), 0);
        assert!(!h
            .trace
            .iter()
            .any(|t| matches!(t, Sub4beb60Step::Box { .. })));
    }
}
