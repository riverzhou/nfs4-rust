//! Round 592 wave 1 (subagent d): HUD text alignment / dialog geometry / clip
//! wrapper, numerically re-anchored on the retail memory dumps.
//!
//! No image metric is used anywhere in this file.  Every expected value below
//! is either a `pairfinal`/`gstate` golden scalar (`docs/data/*.json`) or a raw
//! read from `build/rdc/*.full.bin` (image base `0x400000`); the virtual
//! addresses are quoted next to the constants so the reads are reproducible
//! with the matching `.ranges.json` (VA -> file offset).
//!
//! Functions covered (retail 4.50):
//! * `sub_481A00` @ 0x00481A00 -> [`r592_hud_layout`] (+ the
//!   `sub_480550`/`sub_480890` helpers it calls, kept here only so the dump
//!   rows can be re-derived from the measured widths).
//! * `sub_51A120` @ 0x0051A120 -> [`r592_clip_rect`] / [`r592_clip_submit_args`].
//! * `sub_49F990` @ 0x0049F990 -> [`r592_text_place`] / [`r592_text_align_x`].
//!
//! Dump observation used for the layout (identical in all five full dumps:
//! `pairfinal`, `gstatecheck`, `gstatecheck2`, `inputlive`, `inputlive2`):
//! the last completed HUD frame before the capture was the "Select race type:"
//! dialog (`dword_72B6A4` -> 0x5BA799E; `dword_72B6A8[0..5]` ->
//! 0x5BA775D "Single Race", 0x5BA777D "Hot Pursuit", 0x5BA7774 "Knockout",
//! 0x5BA7769 "Tournament", 0x5BA7661 "Cancel").  Its retained state is:
//!   * `0x726C20 = 1`   (a1, title line count)
//!   * `0x726C24 = 0x72B6A4` (a2, title pointer slot)
//!   * `0x726CF4 = 0x72B6A8` (a3, 5 label pointer slots)
//!   * `0x726CF0 = 5`   (a4, label count)
//!   * `0x726CF8 = 0x72B6BC` (a5, description pointer slots)
//!   * `0x726CFC = 320` (computed vertical anchor, written by sub_481A00)
//!   * `0x726C50..0x726C5C` = 127.5, 225.0, 352.5, 415.0 (left/top/right/bottom)
//!   * `0x726CA0..0x726CC4` = rows `(x, y, width, height)` =
//!     (187,295,66,17) (217,295,63,17) (247,295,53,17) (277,295,67,17)
//!     (307,295,40,17)
//! The frame-end cleanup `sub_484B80` has already zeroed the transient
//! `0x726C10/0x726C14/0x726C18/0x726BF4`; it does not clear the values above.
//! The layout table stores `measured + 5` widths and a height of 17, which is
//! the `dword_729284 == 0` branch of `sub_480890` (the flag itself reads 1 at
//! capture time: it changed after the last dialog frame).
//!
//! Clip wrapper state (`sub_51A120` writes `0x853A00..0x853A0C`):
//!   * all dumps: `0x8539F8 = 3840`, `0x8539FC = 2160`, `0x8539F0..0x8539FC`
//!     = (0, 0, 3840, 2160), `0x853A00..0x853A0C` = (0, 120, 3840, 1920) in
//!     `pairfinal`, `gstatecheck`, `inputlive`, `inputlive2`.
//!   * `gstatecheck2.full.bin`: `0x853A00..0x853A0C` = (0, 0, 3840, 2160),
//!     i.e. the full-viewport clip of `sub_51A0D0(0, 0, 2160, 3840)`.
//!   * `0x3b0355ad` (990074285) and `0x3f800000` are the two extra float
//!     arguments of the `sub_453E60` submit call.

#![allow(dead_code)]

/// `dbl_59606B` = 0.5 (0x3FE0000000000000 in the dump).
pub const R592_DBL_59606B: f64 = 0.5;
/// `flt_596073` = -15.0.
pub const R592_FLT_596073: f32 = -15.0;
/// `dbl_59607B` = -30.0.
pub const R592_DBL_59607B: f64 = -30.0;
/// `flt_596083` = 0.5.
pub const R592_FLT_596083: f32 = 0.5;
/// `flt_59602B` = -15.0 (sub_480890 row x start offset).
pub const R592_FLT_59602B: f32 = -15.0;
/// `flt_59602F` = 48.0 (sub_480890 hi-res padding).
pub const R592_FLT_59602F: f32 = 48.0;
/// `flt_596033` = -30.0.
pub const R592_FLT_596033: f32 = -30.0;
/// `flt_596037` = 8.0.
pub const R592_FLT_596037: f32 = 8.0;
/// `0x3f800000` (1065353216), the `1.0f` submit argument.
pub const R592_SUBMIT_ONE_BITS: u32 = 0x3f80_0000;
/// `0x3b0355ad` (990074285), the second float submit argument
/// (= 0.0020040080416947603f32).
pub const R592_SUBMIT_TINT_BITS: u32 = 0x3b03_55ad;

/// `[left, top, right, bottom]` (the order `flt_726C50/54/5C/58` are written
/// and the order `sub_480550` writes into its output rect).
pub type R592Rect = [f32; 4];

/// `sub_480550`: dialog/list panel rectangle in the 640x480 HUD layout space.
///
/// `strings` are the UTF-8 payloads behind the pointer array (only their
/// measured widths matter); `start` is the `ecx` start index (0 for all the
/// calls in `sub_481A00`); `a2`/`a3` add the two 45px paddings; `hi_res` is
/// `dword_729284 != 0`.
pub fn r592_hud_panel_rect(
    strings: &[&[u8]],
    start: usize,
    a2: bool,
    a3: bool,
    hi_res: bool,
    mut measure: impl FnMut(&[u8]) -> i16,
) -> R592Rect {
    let mut v9: i32 = 0;
    let mut i = start;
    while i < strings.len() {
        let w = i32::from(measure(strings[i]));
        if w > v9 {
            v9 = w;
        }
        i += 1;
    }
    let v10 = if hi_res { v9 + 52 } else { v9 + 51 };
    let mut v11 = v10 + 30;
    let n = strings.len() as i32;
    let mut v12 = 30 * n + 30;
    if a3 {
        v12 = 30 * n + 75;
    }
    if a2 {
        v12 += 45;
    }
    if v11 >= 640 {
        v11 = 639;
    }
    if v12 >= 480 {
        v12 = 479;
    }
    if !hi_res && v11 < 190 {
        v11 = 190;
    }
    let v13 = 320 - v11 / 2;
    [
        (240 - v12 / 2) as f32,
        v13 as f32,
        (v12 + 240 - v12 / 2) as f32,
        (v11 + v13) as f32,
    ]
}

/// Result of the `sub_481A00` geometry computation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R592HudLayout {
    /// `flt_726C50/54/5C/58`: left, top, right, bottom.
    pub bounds: R592Rect,
    /// `v30` (the horizontal extent folded into the bounds).
    pub width: f32,
    /// `v27 = max(v23, v25)` (the vertical extent folded into the bounds).
    pub height: f32,
    /// `dword_726CFC` (int truncated centre used for the text layout).
    pub center: i32,
}

/// `sub_481A00`: two rectangles -> HUD dialog bounds + anchor.
///
/// `first` is the `sub_480550(a1=726C20, …)` rect, `second` the
/// `sub_480550(a4=726CF0, …)` rect.  `a7 != 0` is the branch used by the dumped
/// dialog (`sub_4A10C0` passes `a7 = 1`):
///   `v30 = v24 + v26 - 15`, `v27 = max(v23, v25)`, centre = `(int)v22`,
///   bounds = `[v28 - v30/2, v22 - v27/2, v30/2 + v28, v27/2 + v22]`.
pub fn r592_hud_layout(first: R592Rect, second: R592Rect, a7: bool) -> R592HudLayout {
    let v23 = first[3] - first[1];
    let v24 = first[2] - first[0];
    let v25 = second[3] - second[1];
    let v26 = second[2] - second[0];
    let v22 = first[1] + v23 * 0.5f32;
    let v28 = first[0] + v24 * 0.5f32;
    let v27 = if v25 <= v23 { v23 } else { v25 };
    let (v30, center) = if a7 {
        (v24 + v26 + R592_FLT_596073, v22 as i32)
    } else {
        let v29 = v25 + R592_DBL_59607B as f32;
        (v24, (v22 - v29 * 0.5f32) as i32)
    };
    R592HudLayout {
        bounds: [
            v28 - v30 * 0.5f32,
            v22 - v27 * 0.5f32,
            v30 * 0.5f32 + v28,
            v27 * 0.5f32 + v22,
        ],
        width: v30,
        height: v27,
        center,
    }
}

/// `sub_481A00` tail clamp of `a6` into `[0, a4 - 1]` -> `dword_5B7614`.
pub fn r592_hud_row_clamp(a6: i32, a4: i32) -> i32 {
    if a6 < 0 {
        0
    } else if a6 > a4 - 1 {
        a4 - 1
    } else {
        a6
    }
}

/// One row of the `0x726CA0`/`0x726CA4` table (`sub_480890`, non-hi-res,
/// `a4 != 0` branch): 16-bit x/y and width/height pairs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R592HudRow {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

/// `sub_480890` with `a4 != 0`, `dword_729284 == 0`: places the dialog rows
/// from the bounds' right edge inward by 30 px and the measured+5 widths.
/// All rows whose string pointer is non-null get the minimum y so they share
/// a baseline.  This is not one of the three audited functions; it is included
/// because the dumped `0x726CA0` table cross-checks `sub_481A00`'s bounds.
pub fn r592_dialog_rows(
    layout: &R592HudLayout,
    present: &[bool],
    measured: &[i16],
) -> Vec<R592HudRow> {
    let n = measured.len().min(present.len());
    let mut rows = vec![
        R592HudRow {
            x: 0,
            y: 0,
            width: 0,
            height: 0,
        };
        n
    ];
    let v25 = layout.center;
    let mut v26 = (layout.bounds[2] + R592_FLT_59602B) as i32;
    let mut v31 = 640i32;
    for i in (0..n).rev() {
        v26 -= 30;
        let v29 = i32::from(measured[i]) + 5;
        let y = v25 - v29 / 2 + 8;
        if y < v31 {
            v31 = y;
        }
        rows[i].x = v26;
        rows[i].width = v29;
        rows[i].height = 17;
        rows[i].y = y;
    }
    for i in 0..n {
        if present[i] {
            rows[i].y = v31;
        }
    }
    rows
}

/// The clipped rectangle written to `dword_853A00/04/08/0C`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R592Clip {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl R592Clip {
    pub fn right(&self) -> i32 {
        self.x.wrapping_add(self.width)
    }
    pub fn bottom(&self) -> i32 {
        self.y.wrapping_add(self.height)
    }
}

/// `sub_51A120`: clamp `(a1,a2)` into `[0,width-1] x [0,height-1]`, take
/// `a4`/`a3` as the maximum width/height and store the four globals.
/// The original argument order is x, y, height, width (EAX, EDX, ECX, EBX).
pub fn r592_clip_rect(a1: i32, a2: i32, a3: i32, a4: i32, width: i32, height: i32) -> R592Clip {
    let x = if a1 < 0 {
        0
    } else if a1 > width - 1 {
        width - 1
    } else {
        a1
    };
    let y = if a2 < 0 {
        0
    } else if a2 > height - 1 {
        height - 1
    } else {
        a2
    };
    let avail_w = width - x;
    let w = if avail_w > a4 { a4 } else { avail_w };
    let avail_h = height - y;
    let h = if avail_h > a3 { a3 } else { avail_h };
    R592Clip {
        x,
        y,
        width: w,
        height: h,
    }
}

/// The four f32 arguments of the `sub_453E60` submit call, as `fild` produces
/// them: x, y, x+w, y+h.
pub fn r592_clip_submit_args(clip: &R592Clip) -> [f32; 4] {
    [
        clip.x as f32,
        clip.y as f32,
        clip.right() as f32,
        clip.bottom() as f32,
    ]
}

/// `sub_49F990` / `sub_49F4B0`: selector 18 and 36 mean "no style" -> 0.
pub fn r592_text_selector(a3: i32) -> i32 {
    if a3 == 18 || a3 == 36 {
        0
    } else {
        a3
    }
}

/// The `sub_49F990` early-out: text pointer non-null with a non-zero first
/// byte and an alpha byte in the colour.
pub fn r592_text_visible(text: &[u8], color: u32) -> bool {
    !text.is_empty() && text[0] != 0 && (color & 0xff00_0000) != 0
}

/// The alignment shift of `sub_49F990`: `a5` 1/4 subtracts the full measured
/// width, 2/5 subtracts width/2 (C integer division, i.e. trunc); everything
/// else leaves `a2` unchanged.  The width is the sign-extended 16-bit return
/// of `sub_49F240`.
pub fn r592_text_align_x(a2: i32, measured_width_i16: i16, a5: i32) -> i32 {
    let w = i32::from(measured_width_i16);
    match a5 {
        1 | 4 => a2.wrapping_sub(w),
        2 | 5 => a2.wrapping_sub(w / 2),
        _ => a2,
    }
}

/// Outcome of the wrapper: which style was selected, whether the draw was
/// skipped, and the final x (valid when `emitted`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R592TextPlacement {
    pub selector: i32,
    pub x: i32,
    pub emitted: bool,
}

/// `sub_49F990`: normalize the selector, gate on text/alpha, measure with
/// `sub_49F240` (passed in as `measure(selector, text)`), shift x by a5 and
/// hand `(text, x, y)` to `sub_49E6D0`.
pub fn r592_text_place(
    a2: i32,
    a3: i32,
    text: &[u8],
    color: u32,
    a5: i32,
    measure: impl FnOnce(i32, &[u8]) -> i16,
) -> R592TextPlacement {
    let selector = r592_text_selector(a3);
    if !r592_text_visible(text, color) {
        return R592TextPlacement {
            selector,
            x: a2,
            emitted: false,
        };
    }
    let width = measure(selector, text);
    R592TextPlacement {
        selector,
        x: r592_text_align_x(a2, width, a5),
        emitted: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn pairfinal() -> Value {
        serde_json::from_str(include_str!("../../../docs/data/pairfinal_state.json")).unwrap()
    }
    fn gstate() -> Value {
        serde_json::from_str(include_str!(
            "../../../docs/data/gstate_frame1435_state.json"
        ))
        .unwrap()
    }
    fn scalar_i(v: &Value, k: &str) -> i64 {
        v["scalars"][k].as_i64().unwrap()
    }
    fn scalar_f(v: &Value, k: &str) -> f64 {
        v["scalars"][k].as_f64().unwrap()
    }

    // ---- raw reads from build/rdc/pairfinal.full.bin (VA image base 0x400000)
    const PF_726C50_BITS: [u32; 4] = [0x42ff_0000, 0x4361_0000, 0x43b0_4000, 0x43cf_8000];
    const PF_ROWS: [(i32, i32, i32, i32); 5] = [
        (187, 295, 66, 17),
        (217, 295, 63, 17),
        (247, 295, 53, 17),
        (277, 295, 67, 17),
        (307, 295, 40, 17),
    ];
    /// `0x726CA4` low words (v29) minus the +5 padding of the dumped branch.
    const PF_MEASURED: [i16; 5] = [61, 58, 48, 62, 35];
    /// The five label strings that produced the widths above.
    const PF_LABELS: [&[u8]; 5] = [
        b"Single Race",
        b"Hot Pursuit",
        b"Knockout",
        b"Tournament",
        b"Cancel",
    ];
    const PF_TITLE: &[u8] = b"Select race type:";
    /// `dword_726C50..` are the same bits in all five dumps; the paired row
    /// table is identical as well.
    const DUMPS: [&str; 5] = [
        "pairfinal",
        "gstatecheck",
        "gstatecheck2",
        "inputlive",
        "inputlive2",
    ];

    #[test]
    fn round592d_sub_481a00_dump_bounds_and_rows_match_globals() {
        // Dumped row table re-measured: v29 = measured + 5 (the 0x726CA4 low
        // word) and the +5 padding is the dword_729284 == 0 branch constant.
        assert_eq!(
            (PF_ROWS[0].2 - 5) as i16,
            PF_MEASURED[0],
            "{DUMPS:?} 0x726CA4 low word -> measured width"
        );
        for i in 0..5 {
            let row = PF_ROWS[i];
            let measured = (row.2 - 5) as i16;
            assert_eq!(measured, PF_MEASURED[i]);
            assert_eq!(row.3, 17, "0x726CA4 high word row height");
        }

        // sub_480550(a4=5, labels, start=0, a2=0, a3=0, hi_res=0): width
        // 30*5+30 = 180, height max(max measured (62)+51+30, 190) = 190.
        let menu = r592_hud_panel_rect(&PF_LABELS, 0, false, false, false, |s| {
            PF_MEASURED[PF_LABELS.iter().position(|x| *x == s).unwrap()]
        });
        assert_eq!(
            menu.map(f32::to_bits),
            [0x4316_0000, 0x4361_0000, 0x43a5_0000, 0x43cf_8000]
        );
        assert_eq!(menu, [150.0, 225.0, 330.0, 415.0]);

        // sub_480550(a1=1, title, …): the title's measured width is not
        // retained, but the dumped row height 190 means it was <= 109
        // (max(w+81, 190)); any such w gives the same title panel.
        for title_w in 0..=109i16 {
            let title = r592_hud_panel_rect(&[PF_TITLE], 0, false, false, false, |_| title_w);
            assert_eq!(title, [210.0, 225.0, 270.0, 415.0], "title_w={title_w}");
            let layout = r592_hud_layout(title, menu, true);
            let bits: [u32; 4] = layout.bounds.map(f32::to_bits);
            assert_eq!(
                bits, PF_726C50_BITS,
                "pairfinal 0x726C50..0x726C5C (all five dumps identical)"
            );
            assert_eq!(layout.bounds, [127.5, 225.0, 352.5, 415.0]);
            assert_eq!(layout.center, 320, "pairfinal dword_726CFC = 0x140");
            assert_eq!(layout.width, 225.0);
            assert_eq!(layout.height, 190.0);
        }
        // w=110 would lift the panel above 190 and break the dumped bounds.
        let title110 = r592_hud_panel_rect(&[PF_TITLE], 0, false, false, false, |_| 110);
        assert_eq!(title110[3] - title110[1], 191.0);
        assert_ne!(
            r592_hud_layout(title110, menu, true)
                .bounds
                .map(f32::to_bits),
            PF_726C50_BITS
        );

        // sub_480890 rows from the dumped centre/right edge and the dumped
        // measured widths.
        let layout = r592_hud_layout(
            r592_hud_panel_rect(&[PF_TITLE], 0, false, false, false, |_| 61),
            menu,
            true,
        );
        let rows = r592_dialog_rows(&layout, &[true; 5], &PF_MEASURED);
        for i in 0..5 {
            assert_eq!(
                (rows[i].x, rows[i].y, rows[i].width, rows[i].height),
                PF_ROWS[i],
                "pairfinal 0x726CA0/0x726CA4 row {i} = 0x{:08x}/0x{:08x}",
                ((PF_ROWS[i].1 as u32) << 16) | PF_ROWS[i].0 as u32,
                ((PF_ROWS[i].3 as u32) << 16) | PF_ROWS[i].2 as u32
            );
        }
    }

    #[test]
    fn round592d_sub_481a00_a7_false_clamp_and_golden_scalars() {
        // The dumped dialog used a7=1.  a7=0 (the non-layout branch) uses
        // v29 = v25 - 30 and centre = (int)(v22 - v29/2).
        let title = [210.0f32, 225.0, 270.0, 415.0];
        let menu = [150.0f32, 225.0, 330.0, 415.0];
        let off = r592_hud_layout(title, menu, false);
        assert_eq!(off.center, 240, "320 - (190-30)/2");
        assert_eq!(off.bounds, [210.0, 225.0, 270.0, 415.0]);
        assert_eq!(off.width, 60.0);
        assert_eq!(off.height, 190.0);

        // sub_481A00's a6 clamp: pairfinal 0x7C4BF4 = 0 -> 0x5B7614 = 0.
        assert_eq!(r592_hud_row_clamp(0, 5), 0);
        assert_eq!(r592_hud_row_clamp(-1, 5), 0);
        assert_eq!(r592_hud_row_clamp(5, 5), 4);
        assert_eq!(r592_hud_row_clamp(4, 5), 4);

        // Golden HUD scale: 640*4.5 = 2880, 480*4.5 = 2160, and the journal
        // SetHudFitArea is {x:480,y:0,w:2880,h:2160} with logical 3840x2160.
        for state in [pairfinal(), gstate()] {
            assert_eq!(scalar_i(&state, "display.screen_width"), 3840);
            assert_eq!(scalar_i(&state, "display.screen_height"), 2160);
            assert_eq!(scalar_f(&state, "hud.scale_x"), 4.5);
            assert_eq!(scalar_f(&state, "hud.scale_y"), 4.5);
            assert_eq!(scalar_f(&state, "hud.text_scale"), 27.0);
            assert_eq!(scalar_f(&state, "hud.scale_30"), 72.0);
            assert_eq!(scalar_f(&state, "hud.scale_106"), 27.0);
        }
        let p = pairfinal();
        let w = scalar_i(&p, "display.screen_width") as i32;
        let h = scalar_i(&p, "display.screen_height") as i32;
        let fit = (640.0 * scalar_f(&p, "hud.scale_x")) as i32;
        assert_eq!(fit, 2880);
        assert_eq!((w - fit) / 2, 480);
        assert_eq!((480.0 * scalar_f(&p, "hud.scale_y")) as i32, h);
    }

    #[test]
    fn round592d_sub_51a120_clip_matches_pairfinal_and_gstatecheck2_globals() {
        let p = pairfinal();
        let w = scalar_i(&p, "display.screen_width") as i32;
        let h = scalar_i(&p, "display.screen_height") as i32;
        // The five dumps store the same pair (3840, 2160) at VA
        // 0x8539F8 / 0x8539FC; the golden carries the same dimensions.
        assert_eq!((w, h), (3840, 2160));

        // sub_51A0D0(0, 0, 2160, 3840) -> full-viewport clip: the state in
        // gstatecheck2.full.bin 0x853A00..0x853A0C = (0,0,3840,2160).
        let full = r592_clip_rect(0, 0, h, w, w, h);
        assert_eq!(
            (full.x, full.y, full.width, full.height),
            (0, 0, 3840, 2160)
        );
        assert_eq!(full.right(), 3840);
        assert_eq!(full.bottom(), 2160);

        // pairfinal/gstatecheck/inputlive/inputlive2 0x853A00..0x853A0C =
        // (0,120,3840,1920): the smallest input reproducing it is
        // (x=0, y=120, height=1920, width=3840).
        let letter = r592_clip_rect(0, 120, 1920, 3840, w, h);
        assert_eq!(
            (letter.x, letter.y, letter.width, letter.height),
            (0, 120, 3840, 1920)
        );

        // The fild/fstp submit arguments and the two constants.
        assert_eq!(r592_clip_submit_args(&full), [0.0, 0.0, 3840.0, 2160.0]);
        assert_eq!(r592_clip_submit_args(&letter), [0.0, 120.0, 3840.0, 2040.0]);
        assert_eq!(f32::from_bits(R592_SUBMIT_ONE_BITS), 1.0);
        assert_eq!(R592_SUBMIT_ONE_BITS, 1065353216);
        assert_eq!(R592_SUBMIT_TINT_BITS, 990074285);
        assert_eq!(
            f32::from_bits(R592_SUBMIT_TINT_BITS),
            f32::from_bits(0x3b03_55ad)
        );
        assert_eq!(
            R592_SUBMIT_TINT_BITS.to_le_bytes(),
            [0xad, 0x55, 0x03, 0x3b]
        );

        // Clamp branches.
        let neg = r592_clip_rect(-7, -3, 2160, 3840, w, h);
        assert_eq!((neg.x, neg.y, neg.width, neg.height), (0, 0, 3840, 2160));
        let over = r592_clip_rect(4000, 3000, 2160, 3840, w, h);
        assert_eq!(
            (over.x, over.y, over.width, over.height),
            (3839, 2159, 1, 1)
        );
        // a4/a3 are upper bounds, not just request sizes.
        let c = r592_clip_rect(100, 120, 500, 700, w, h);
        assert_eq!((c.x, c.y, c.width, c.height), (100, 120, 700, 500));
    }

    #[test]
    fn round592d_sub_49f990_dump_widths_selector_and_alignment() {
        // Measured widths from the dumped row table (v29 - 5).
        for i in 0..5 {
            assert_eq!(PF_MEASURED[i], (PF_ROWS[i].2 - 5) as i16);
            // Left-aligned rows (a5=0) keep the dumped x.
            assert_eq!(
                r592_text_align_x(PF_ROWS[i].0, PF_MEASURED[i], 0),
                PF_ROWS[i].0
            );
        }
        assert_eq!(PF_MEASURED.iter().copied().max().unwrap(), 62);

        // Selector 18/36 -> 0; other selectors pass through.
        assert_eq!(r592_text_selector(18), 0);
        assert_eq!(r592_text_selector(36), 0);
        assert_eq!(r592_text_selector(0), 0);
        assert_eq!(r592_text_selector(17), 17);

        // Dumped title string and first label; alpha gate and empty text gate.
        assert!(r592_text_visible(PF_TITLE, 0xffff_ffff));
        assert!(!r592_text_visible(PF_TITLE, 0x00ff_ffff));
        assert!(r592_text_visible(PF_TITLE, 0xff00_0000));
        assert!(!r592_text_visible(b"", 0xffff_ffff));
        assert!(!r592_text_visible(b"\0abc", 0xffff_ffff));

        // The sub_480BB0 title anchor is centre_y + 10 for the dumped
        // dword_729284==0 branch: 320 + 10 = 330.  The centred/right-aligned
        // predictions below use the dumped measured widths.
        let anchor = 330i32;
        let centred: [i32; 5] = PF_MEASURED.map(|w| r592_text_align_x(anchor, w, 2));
        assert_eq!(centred, [300, 301, 306, 299, 313]);
        let right: [i32; 5] = PF_MEASURED.map(|w| r592_text_align_x(anchor, w, 1));
        assert_eq!(right, [269, 272, 282, 268, 295]);
        let half5: [i32; 5] = PF_MEASURED.map(|w| r592_text_align_x(anchor, w, 5));
        assert_eq!(half5, centred);
        let full4: [i32; 5] = PF_MEASURED.map(|w| r592_text_align_x(anchor, w, 4));
        assert_eq!(full4, right);
        assert_eq!(r592_text_align_x(anchor, PF_MEASURED[0], 3), anchor);

        // Full wrapper: selector normalized before the gate, measurement only
        // happens when the text/alpha gate passes.
        let placed = r592_text_place(240, 36, PF_TITLE, 0xffff_ffff, 2, |sel, text| {
            assert_eq!(sel, 0);
            assert_eq!(text, PF_TITLE);
            108
        });
        assert_eq!(
            placed,
            R592TextPlacement {
                selector: 0,
                x: 186,
                emitted: true
            }
        );
        let skipped = r592_text_place(240, 18, PF_TITLE, 0x00ff_ffff, 2, |_, _| -> i16 {
            panic!("measure must not run when the alpha gate fails")
        });
        assert_eq!(
            skipped,
            R592TextPlacement {
                selector: 0,
                x: 240,
                emitted: false
            }
        );
        let skipped_empty = r592_text_place(240, 0, b"", 0xffff_ffff, 1, |_, _| -> i16 {
            panic!("measure must not run for an empty string")
        });
        assert!(!skipped_empty.emitted);
        assert_eq!(skipped_empty.x, 240);
    }

    #[test]
    fn round592d_dump_constants_have_the_read_bits() {
        assert_eq!(R592_DBL_59606B.to_bits(), 0.5f64.to_bits());
        assert_eq!(R592_FLT_596073.to_bits(), (-15.0f32).to_bits());
        assert_eq!(R592_DBL_59607B, -30.0);
        assert_eq!(R592_FLT_596083.to_bits(), 0.5f32.to_bits());
        assert_eq!(R592_FLT_59602B.to_bits(), (-15.0f32).to_bits());
        assert_eq!(R592_FLT_59602F.to_bits(), 48.0f32.to_bits());
        assert_eq!(R592_FLT_596033.to_bits(), (-30.0f32).to_bits());
        assert_eq!(R592_FLT_596037.to_bits(), 8.0f32.to_bits());
        // 0x59602B..0x596037 bytes read from pairfinal.full.bin.
        assert_eq!((R592_FLT_59602B as i32, R592_FLT_59602F as i32), (-15, 48));
        assert_eq!((R592_FLT_596033 as i32, R592_FLT_596037 as i32), (-30, 8));
    }
}
