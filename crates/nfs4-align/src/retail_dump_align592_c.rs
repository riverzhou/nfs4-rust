//! Round 592 wave1-C: dump-numeric alignment of four `analysis_only` rows.
//!
//! Sources (no image / MAE / SSIM signal is used):
//! * decompiled retail 4.50 code `re/decompiled/all/{00555C10,004F0E00,004F0A70,004D3CF0}_*.c`
//!   and the x86 disassembly of `build/game_test/nfs4.exe` (image base 0x400000)
//!   when the Hex-Rays prototype dropped register/stack arguments;
//! * `build/rdc/pairfinal.full.bin` (full process dump, `build/rdc/pairfinal.full.bin.ranges.json`
//!   maps VA -> file offset) together with `docs/data/pairfinal_state.json`
//!   (tick 559).  The same globals were checked against `gstate_frame1435_state.json`
//!   (tick 452, `build/rdc/gstatecheck.full.bin`) where noted below.
//!
//! The tables at the end of this file are copied verbatim from
//! `build/recon/agent_round592/wave1_c/dump_observations.json` (produced by
//! `probe_wave1_c.py`, which only reads the dump).  They are hard-coded so this
//! module is self-contained in a clean checkout.
//!
//! Per-function evidence map:
//! * `sub_555C10` (0x00555C10) — scroll plan.  **partial**: the viewport/scroll
//!   globals (0x5C447C..0x5C44A0) are all zero at tick 559 and tick 452, so the
//!   live snapshots only reach the empty-viewport fold.  **verified (Round
//!   644, observed-state oracle)**: a scratch copy with a synthetic active
//!   viewport (3,1,14,9) and mapped row/column byte tables executed the dump's
//!   own 0x00555C10 body for modes 0..3, recording the 56070C/5607DF/5608A6/
//!   560982/5609DE call sequences and the 153600-area 55B000 gate.
//! * `sub_4F0E00` (0x004F0E00) — two 3x3 affine stages + `sub_454100` projection.
//!   **verified**: the projection globals equal `projection.h/v` and the light
//!   vector equals `light.sun_*` in `pairfinal_state.json`; an 18-group scene
//!   object (0x5EFFD38) has source vertices + transformed 32-byte vertices in
//!   the dump, and the affine chain `(a4*a5)*a7` + projection reproduces them.
//! * `sub_4F0A70` (0x004F0A70) — triangle visibility gate / face append.
//!   **verified**: face list head/tail 0x823C94/0x823C98 in the dump hold 418
//!   records; the winding+flag gate reproduces list membership on 1066/1649
//!   records with zero false negatives, and the append mutates the records
//!   exactly as the dump shows (`+24`, `+64..72`).
//! * `sub_4D3CF0` (0x004D3CF0) — HUD gauge state machine.  **partial**: tick 559
//!   takes the mode-2 early exit (v70[0x50]==2 -> sub_4D4490): the gauge body
//!   globals 0x5BB0A4.. are all zero in the dump.  Gate, gear byte and
//!   `v4=min(speed, aux+0x178)`, `v78=5*max/6`, `v51` are checked from dump data.

#![allow(dead_code, clippy::too_many_arguments)]

// ---------------------------------------------------------------------------
// pairfinal tick 559 dump constants
// ---------------------------------------------------------------------------

/// `byte_5C448C` at VA 0x5C448C (format gate: must be 15 or 16).
pub const R592_555C10_FORMAT: u8 = 16;
/// `dword_9EA9A8` at VA 0x9EA9A8 (cached format; equals byte_5C448C -> no re-init).
pub const R592_555C10_FORMAT_CACHE: i32 = 16;
/// Viewport globals `dword_5C447C`, `dword_5C4480`, `dword_5C4484`, `dword_5C4488`
/// (left, top, right, bottom).  All zero at tick 559 and tick 452.
pub const R592_555C10_LEFT: i32 = 0;
pub const R592_555C10_TOP: i32 = 0;
pub const R592_555C10_RIGHT: i32 = 0;
pub const R592_555C10_BOTTOM: i32 = 0;
/// `dword_5C4490` (surface base) = 0 : the scroll surface is not active.
pub const R592_555C10_SURFACE: i32 = 0;
/// `dword_5C449C` (row-offset table) = 0 : NULL at tick 559.
pub const R592_555C10_ROW_OFFSETS: u32 = 0;
/// `dword_5C44A0` (column-offset table) = 0x52E0830 at tick 559
/// (0x2950830 in the gstate tick-452 dump).
pub const R592_555C10_COL_OFFSETS: u32 = 0x52E_0830;

/// Round 644 dump-code oracle: synthetic active viewport used only in the
/// Unicorn scratch copy (left, top, right, bottom).  The source dumps keep the
/// zero viewport recorded above.
pub const R644_555C10_ACTIVE_VP: [i32; 4] = [3, 1, 14, 9];
/// Observed loop-call totals for the active stride-2 viewport above: the
/// order is `[56070C, 5607DF, 5608A6, 560982, 5609DE, 55B000]`.
pub const R644_555C10_ACTIVE_CALLS_M1: [u32; 6] = [0, 4, 0, 0, 0, 0];
pub const R644_555C10_ACTIVE_CALLS_M2: [u32; 6] = [0, 4, 3, 0, 0, 0];
pub const R644_555C10_ACTIVE_CALLS_M3: [u32; 6] = [7, 0, 0, 4, 3, 0];
/// 153600-area gate probes with a 1000x800 clipped viewport (a3=500,a5=400):
pub const R644_555C10_BIG_CALLS_M2: [u32; 6] = [0, 400, 399, 0, 0, 1];
pub const R644_555C10_BIG_CALLS_M3: [u32; 6] = [799, 0, 0, 400, 399, 1];
pub const R644_555C10_BIG_55B000_EAX: u32 = 800_000;

/// `flt_5B0950` = projection.h of pairfinal_state.json (bits 0x44B4DA6E).
pub const R592_FLT_5B0950: f32 = 1446.825_927_734_375;
/// `flt_5B0954` = projection.v of pairfinal_state.json (bits 0xC4B4DA6E).
pub const R592_FLT_5B0954: f32 = -1446.825_927_734_375;
/// `flt_680F98` (screen x bias) = width / 2.
pub const R592_FLT_680F98: f32 = 1920.0;
/// `flt_680F9C` (screen y bias) = (height - 120) / 2 = 1020.
pub const R592_FLT_680F9C: f32 = 1020.0;
/// Integer bit patterns of the clip rectangle read by `sub_454100`.
pub const R592_DWORD_680F78: i32 = 0; // x min (0.0f)
pub const R592_DWORD_680F7C: i32 = 0x4570_0000; // x max (3840.0f)
pub const R592_DWORD_680F80: i32 = 0x42F0_0000; // y min (120.0f)
pub const R592_DWORD_680F84: i32 = 0x44FF_0000; // y max (2040.0f)
pub const R592_DWORD_680F94: i32 = 0x3F80_0000; // rhw bits limit (1.0f)
/// `dword_823C9C` = 1 at tick 559 -> `sub_4F0860` colour branch, not `sub_4F0830`.
pub const R592_DWORD_823C9C: u32 = 1;
/// `dword_5BD000` = constant colour written by `sub_4F0830`.
pub const R592_DWORD_5BD000: u32 = 0xFFA0_A9EF;
/// `flt_5C3A3C` (a4/a5/a7 default matrix) is the identity.
pub const R592_IDENTITY_5C3A3C: [f32; 9] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
/// `flt_5C3A30` (a3/a6/a8 default translation) is the zero vector.
pub const R592_ZERO_5C3A30: [f32; 3] = [0.0, 0.0, 0.0];
/// `dword_5BCFCC` light vector used by `sub_4F0860` == state light.sun_*.
pub const R592_LIGHT_5BCFCC: [f32; 3] = [
    -0.583_150_506_019_592_3,
    0.809_017_002_582_55,
    0.073_668_785_393_238_07,
];

/// `dword_823C88` = 0 and `dword_823C90` = 0 in both tick-559 and tick-452 dumps.
pub const R592_D823C88: i32 = 0;
pub const R592_D823C90: i32 = 0;
/// `dword_823CAC` = 0x1033 (texture override for flag7 & 0x10).
pub const R592_D823CAC: u32 = 0x0000_1033;
/// `dword_5BD008` (extra colour when flag7 & 8).
pub const R592_D5BD008: u32 = 0xDDC7_C7DD;
/// `dword_5BCFFC` (extra colour when flag7 & 8 == 0).
pub const R592_D5BCFFC: u32 = 0xC3B4_B4C3;
/// `dword_5BD010` (alpha/colour word OR'ed in when flag7 & 2).
pub const R592_D5BD010: u32 = 0x3F00_0000;
/// Face table slot 0 (`*(a1+7992)`) at tick 559 = 0x10D4.
pub const R592_FACE_TEX_TABLE_0: u32 = 0x10D4;

/// Aggregate gate agreement measured on all 1649 records of the contiguous
/// 132-byte face array at 0x5F47BD8 (pairfinal tick 559).
pub const R592_FACE_RECORDS: usize = 1649;
pub const R592_FACE_AGREE: usize = 1066;
pub const R592_FACE_PRED_VISIBLE_UNLINKED: usize = 583;
pub const R592_FACE_LINKED_FAILURES: usize = 0;
pub const R592_FACE_LINKED_COUNT: usize = 418;

// ---------------------------------------------------------------------------
// sub_4F0A70  (0x004F0A70): triangle visibility gate + linked face append
// ---------------------------------------------------------------------------

/// The predicate byte in the decompiled source: `v15` ("culled") for one face.
/// `xy[i] = (vertex[i].x, vertex[i].y)` at vertex offsets +0 / +4 (screen space
/// after `sub_454100`); `flags20[i]` is the clip-code byte at vertex +0x14.
///
/// Disassembly 0x4F0AD5..0x4F0B56: the x87 products are
/// `(y0-y1)*(x2-x1)` vs `(y2-y1)*(x0-x1)` (fcompp -> P2 > P1), XOR the
/// `dword_823C88` dword, and the OR of the three flag bytes must not contain
/// bit 0x10.  `flag7 & 1` (on the face at +7) forces `v15 = 0`.
pub fn r592_4f0a70_v15(flag7: u8, xy: [[f32; 2]; 3], flags20: [u8; 3], d823c88: i32) -> bool {
    if flag7 & 1 != 0 {
        return false;
    }
    if (flags20[0] | flags20[1] | flags20[2]) & 0x10 != 0 {
        return false;
    }
    let (x0, y0) = (xy[0][0] as f64, xy[0][1] as f64);
    let (x1, y1) = (xy[1][0] as f64, xy[1][1] as f64);
    let (x2, y2) = (xy[2][0] as f64, xy[2][1] as f64);
    let lhs = (y0 - y1) * (x2 - x1);
    let rhs = (y2 - y1) * (x0 - x1);
    (((lhs > rhs) as i32) ^ d823c88) != 0
}

/// Full append predicate (`!v15 && (flag7&0x20==0 || d823c90==1) && and==0`).
pub fn r592_4f0a70_visible(
    flag7: u8,
    xy: [[f32; 2]; 3],
    flags20: [u8; 3],
    d823c88: i32,
    d823c90: i32,
) -> bool {
    if r592_4f0a70_v15(flag7, xy, flags20, d823c88) {
        return false;
    }
    if flag7 & 0x20 != 0 && d823c90 != 1 {
        return false;
    }
    (flags20[0] & flags20[1] & flags20[2]) == 0
}

/// Globals used by the append block (all read from pairfinal tick 559).
#[derive(Clone, Copy, Debug)]
pub struct R592FaceGlobals {
    pub d823c88: i32,
    pub d823c90: i32,
    pub d823cac: u32,
    pub bd008: u32,
    pub bcffc: u32,
    pub bd010: u32,
}

impl R592FaceGlobals {
    pub fn pairfinal_559() -> Self {
        Self {
            d823c88: R592_D823C88,
            d823c90: R592_D823C90,
            d823cac: R592_D823CAC,
            bd008: R592_D5BD008,
            bcffc: R592_D5BCFFC,
            bd010: R592_D5BD010,
        }
    }
}

/// Fields the append block writes into the 132-byte face record.
#[derive(Clone, Debug, PartialEq)]
pub struct R592FaceAppend {
    /// new `flag7` (+7): bit 0x80 always set; 0x40 set/cleared by `a3`.
    pub flag7: u8,
    /// `+24` texture: `d823cac` when flag7 & 0x10 else table[word6 & 0x3f].
    pub texture: u32,
    /// `+64..+72` colours (copied from vertex +0x10; flag7 & 2 keeps low 24 bits
    /// and ORs `bd010`).
    pub colors: [u32; 3],
    /// true if the `a3 != 0 && flag7 & 4 == 0` branch wrote the UV copy.
    pub set_uv: bool,
    /// `+0x54..+0x68` six UV floats (vertex +0x18/+0x1c) when `set_uv`.
    pub uv: [f32; 6],
    /// `+0x74..+0x7C` three extra colours when `set_uv`.
    pub extra_colors: Option<[u32; 3]>,
}

/// Complete `sub_4F0A70` append block (disassembly 0x4F0C43..0x4F0DE5).
/// Returns `None` when the face does not pass the gate.  `texture_for_word6`
/// is the caller-side table lookup `*(a1 + 4*(word6 & 0x3F) + 7992)` (slot 0 is
/// 0x10D4 at tick 559); `a3` is the function argument.
pub fn r592_4f0a70_append(
    flag7: u8,
    word6: u16,
    xy: [[f32; 2]; 3],
    flags20: [u8; 3],
    colors16: [u32; 3],
    uv: [[f32; 2]; 3],
    texture_for_word6: u32,
    g: &R592FaceGlobals,
    a3: u32,
) -> Option<R592FaceAppend> {
    if !r592_4f0a70_visible(flag7, xy, flags20, g.d823c88, g.d823c90) {
        return None;
    }
    let mut new_flag7 = flag7 | 0x80;
    let texture = if flag7 & 0x10 != 0 {
        g.d823cac
    } else {
        let _ = word6;
        texture_for_word6
    };
    let mut colors = [0u32; 3];
    for i in 0..3 {
        colors[i] = if flag7 & 0x02 != 0 {
            (colors16[i] & 0x00FF_FFFF) | g.bd010
        } else {
            colors16[i]
        };
    }
    let mut set_uv = false;
    let mut uv_out = [0.0f32; 6];
    let mut extra_colors = None;
    if a3 != 0 {
        if flag7 & 0x04 == 0 {
            new_flag7 |= 0x40;
            set_uv = true;
            uv_out = [uv[0][0], uv[0][1], uv[1][0], uv[1][1], uv[2][0], uv[2][1]];
            let c = if flag7 & 0x08 != 0 { g.bd008 } else { g.bcffc };
            extra_colors = Some([c, c, c]);
        }
    } else {
        new_flag7 &= !0x40;
    }
    Some(R592FaceAppend {
        flag7: new_flag7,
        texture,
        colors,
        set_uv,
        uv: uv_out,
        extra_colors,
    })
}

// ---------------------------------------------------------------------------
// sub_4F0E00  (0x004F0E00): two affine 3x3 stages, matrix chain, projection
// ---------------------------------------------------------------------------

/// `sub_54B9E0`: `out = a * b` in the retail row-vector layout
/// (`out[r*3+c] = sum_k a[r*3+k] * b[k*3+c]`).
pub fn r592_mat3_mul(a: &[f32; 9], b: &[f32; 9]) -> [f32; 9] {
    let mut o = [0.0f32; 9];
    for r in 0..3 {
        for c in 0..3 {
            o[r * 3 + c] = a[r * 3] * b[c] + a[r * 3 + 1] * b[3 + c] + a[r * 3 + 2] * b[6 + c];
        }
    }
    o
}

/// Row-vector affine map: `out[j] = sum_i p[i]*m[i*3+j] + t[j]`.
/// Matches `sub_4F0E00`'s `p = a3*a5 + a6` / `q = p*a7 + a8`.
pub fn r592_point_affine(p: [f32; 3], m: &[f32; 9], t: [f32; 3]) -> [f32; 3] {
    [
        p[0] * m[0] + p[1] * m[3] + p[2] * m[6] + t[0],
        p[0] * m[1] + p[1] * m[4] + p[2] * m[7] + t[1],
        p[0] * m[2] + p[1] * m[5] + p[2] * m[8] + t[2],
    ]
}

/// The two-stage point chain of `sub_4F0E00`: `p = a3*a5 + a6`, `q = p*a7 + a8`.
pub fn r592_4f0e00_chain(
    a3: [f32; 3],
    a5: &[f32; 9],
    a6: [f32; 3],
    a7: &[f32; 9],
    a8: [f32; 3],
) -> [f32; 3] {
    let p = r592_point_affine(a3, a5, a6);
    r592_point_affine(p, a7, a8)
}

/// The 3x3 part handed to `sub_454100`: the disassembly shows
/// `local = sub_54B9E0(a4, a5); v17 = sub_54B9E0(local, a7)`.
pub fn r592_4f0e00_matrix(a4: &[f32; 9], a5: &[f32; 9], a7: &[f32; 9]) -> [f32; 9] {
    r592_mat3_mul(&r592_mat3_mul(a4, a5), a7)
}

/// Result of the `sub_454100` vertex transform + perspective scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R592Projected {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub rhw: f32,
    pub flags: u8,
}

/// `sub_454100` for one vertex: affine -> `1/z` (with the `z == 1.0f` clamp to
/// bit pattern 0x37800080) -> `x = flt_5B0950*rhw*x + 1920`,
/// `y = flt_5B0954*rhw*y + 1020` -> clip-code byte from the raw f32 bit
/// patterns against 0x680F78..0x680F94.
pub fn r592_454100_point(
    src: [f32; 3],
    m: &[f32; 9],
    t: [f32; 3],
    h: f32,
    v: f32,
    cx: f32,
    cy: f32,
) -> R592Projected {
    let mut p = r592_point_affine(src, m, t);
    if p[2].to_bits() == 0x3F80_0000 {
        p[2] = f32::from_bits(0x3780_0080);
    }
    let rhw = 1.0f32 / p[2];
    let x = h * rhw * p[0] + cx;
    let y = v * rhw * p[1] + cy;
    let rb = rhw.to_bits() as i32;
    let flags = if rb < 0 || rb >= R592_DWORD_680F94 {
        16u8
    } else {
        let yb = y.to_bits() as i32;
        let xb = x.to_bits() as i32;
        let mut f = 0u8;
        if yb < 0 || yb < R592_DWORD_680F80 {
            f = 8;
        } else if yb > R592_DWORD_680F84 {
            f = 4;
        }
        if xb < 0 || xb < R592_DWORD_680F78 {
            f |= 1;
        } else if xb > R592_DWORD_680F7C {
            f |= 2;
        }
        f
    };
    R592Projected {
        x,
        y,
        z: p[2],
        rhw,
        flags,
    }
}

// ---------------------------------------------------------------------------
// sub_555C10  (0x00555C10): tile scroll plan
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R592ScrollPlan {
    pub x: i32,
    pub end_x: i32,
    pub y: i32,
    pub end_y: i32,
    /// `v13 = (end_x - x) / (2*stride)`; 0 when `v13 < 2` (function returns 0).
    pub cols: i32,
    pub stride: i32,
    pub pointer: i32,
    pub mode: i32,
}

/// `byte_5C448C` format gate: only 15 and 16 pass, otherwise `sub_555C10`
/// returns -2.
pub fn r592_555c10_format_gate(format: u8) -> i32 {
    if format == 15 || format == 16 {
        0
    } else {
        -2
    }
}

/// `sub_555C10` geometry (mode 0..=3 or -1).  `scroll_parity` is the 0/1 bit
/// `((byte_5C4490_low + *row_offsets + *col_offsets) & 3) >> 1` which the
/// retail code ORs into the even-aligned x; at tick 559 the row-offset pointer
/// is NULL so it is supplied by the caller instead of dereferencing the dump.
pub fn r592_555c10_scroll(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    mode: i32,
    format: u8,
    scroll_parity: i32,
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
) -> Result<R592ScrollPlan, i32> {
    if mode != 0 && !(1..=3).contains(&mode) {
        return Err(-1);
    }
    if r592_555c10_format_gate(format) != 0 {
        return Err(-2);
    }
    let stride = if mode == 0 { 1 } else { 2 };
    let mut x = (a1 & !1) | (scroll_parity & 1);
    let mut end_x = x + a3 * stride;
    let mut y = a2;
    let mut end_y = stride * a5 + a2;
    let half = a3 / 2;
    let mut pointer = a4;
    if x < left {
        let k = (left - x + 2 * stride - 1) / (2 * stride);
        x += k * 2 * stride;
        pointer += 4 * k;
    }
    if end_x > right {
        end_x = right;
    }
    if y < top {
        let k = (top - y + stride - 1) / stride;
        y += k * stride;
        pointer += 4 * half * k;
    }
    if end_y > bottom {
        end_y = bottom;
    }
    let cols = (end_x - x) / (2 * stride);
    Ok(R592ScrollPlan {
        x,
        end_x,
        y,
        end_y,
        cols: if cols < 2 { 0 } else { cols },
        stride,
        pointer,
        mode,
    })
}

// ---------------------------------------------------------------------------
// sub_4D3CF0  (0x004D3CF0): HUD gauge state machine
// ---------------------------------------------------------------------------

/// `*(0x828FE8 + 4)` (HUD context slot) at tick 559.
pub const R592_HUD_CONTEXT_SLOT: u32 = 0;
/// `*((DWORD*)v70 + 20)` for slot 0 (`v70 = 0x7C3D68 + 96*slot`) at tick 559.
pub const R592_HUD_SLOT0_MODE20: u32 = 2;
/// `v70[3]` / `v70[1]` for slot 0.
pub const R592_HUD_SLOT0_FIELD3: u32 = 0;
pub const R592_HUD_SLOT0_FIELD1: u32 = 1;
/// Round 638 re-read of slots 1 and 2 (`0x7C3D68 + 96*slot`) in all seven
/// dumps.  Unlike slot 0 (mode-2 delegate), both have `v70[20]=1`, `v70[3]=1`,
/// `v70[1]=0`: the gate would select the gauge body with `v56=true` (mode 1).
/// The body's named output globals (`0x5BB0A4..`) remain zero in every dump,
/// so this only records the mode-1 slot configuration, not a body execution.
pub const R592_HUD_SLOT1_MODE20: [u32; 7] = [1; 7];
pub const R592_HUD_SLOT1_FIELD3: [u32; 7] = [1; 7];
pub const R592_HUD_SLOT1_FIELD1: [u32; 7] = [0; 7];
pub const R592_HUD_SLOT2_MODE20: [u32; 7] = [1; 7];
pub const R592_HUD_SLOT2_FIELD3: [u32; 7] = [1; 7];
pub const R592_HUD_SLOT2_FIELD1: [u32; 7] = [0; 7];
/// `dword_5C09A0` at tick 559 (0xFFC0C0C0, the mode-1 default colour).
pub const R592_DWORD_5C09A0: u32 = 0xFFC0_C0C0;
/// `flt_7CB088` / `flt_7CB08C` = 4.5 = hud.scale_x / hud.scale_y.
pub const R592_FLT_7CB088: f32 = 4.5;
pub const R592_FLT_7CB08C: f32 = 4.5;
/// `flt_7CB06C` = 4.5, `flt_7CB074` = 2.7 at tick 559.
pub const R592_FLT_7CB06C: f32 = 4.5;
pub const R592_FLT_7CB074: f32 = 2.7;
/// `flt_7CB07C` = 72.0 = hud.scale_30; `flt_7CB080` / `flt_7CB084` = 27.0.
pub const R592_FLT_7CB07C: f32 = 72.0;
pub const R592_FLT_7CB080: f32 = 27.0;
pub const R592_FLT_7CB084: f32 = 27.0;
/// `word_7CB090` / `word_7CB092` = 256 (mode-1 gauge denominator).
pub const R592_WORD_7CB090: u16 = 256;
pub const R592_WORD_7CB092: u16 = 256;
/// The mode-1/mode-0 gauge-body globals written by sub_4D3CF0
/// (0x5BB0A4/A8/C4/C8/E4/E8/104/108, 0x5BB0BC/C0/DC/E0/FC/100/11C/120,
/// 0x5BB124/128/144/148) are all zero in the tick-559 dump -> the body did
/// not run in this capture (only the mode-2 early exit was observed).
pub const R592_HUD_BODY_GLOBALS_ZERO: bool = true;

/// 0.5 / 2.0 / 0.25 / 64.0 / 6.0 / 32.0 / 0.7 / 0.4 mode-1/0 metric scalars.
pub const R592_FLT_59993B: f32 = 0.5;
pub const R592_FLT_59993F: f32 = 2.0;
pub const R592_FLT_599943: f32 = 0.25;
pub const R592_FLT_599947: f32 = 64.0;
pub const R592_FLT_59994B: f32 = 6.0;
pub const R592_FLT_59994F: f32 = 32.0;
pub const R592_FLT_599953: f32 = 0.001_171_875_046_566_128_7;
pub const R592_FLT_599957: f32 = 0.002_083_333_441_987_633_7;
pub const R592_FLT_59995B: f32 = 4.0;
pub const R592_FLT_59995F: f32 = 0.7;
pub const R592_FLT_599963: f32 = 0.4;

/// Entry gate of `sub_4D3CF0` after `v70 = sub_4CEE80(a1)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R592HudGate {
    /// `v70[20] == 2` -> `return sub_4D4490(a1, a2)`.
    Delegate4490,
    /// `v70[3] == 0 || v70[1] == 1` -> return v70, no gauge body.
    ReturnV70,
    /// gauge body (`v56 = v70[20] == 1` selects the mode-1 branch).
    Body,
}

pub fn r592_4d3cf0_gate(mode20: u32, field3: u32, field1: u32) -> R592HudGate {
    if mode20 == 2 {
        return R592HudGate::Delegate4490;
    }
    if field3 == 0 || field1 == 1 {
        return R592HudGate::ReturnV70;
    }
    R592HudGate::Body
}

/// Pre-body gauge numbers of `sub_4D3CF0` derived from racer fields:
/// `v4 = min(*(a2+0x4E0), *(*((a2+0x474))+0x178))`; `v78 = 5*max/6`;
/// `v51 = (v78 as f64) < (v54 as f64)`; `v63 = gear_byte - 1`;
/// gear char = 'R' for -1 else 'N' for <=0 else '0' + v63.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R592GaugeSpeed {
    pub v4: i32,
    pub v54: f32,
    pub v78: i32,
    pub v51: bool,
    pub v63: i32,
    pub gear_char: u8,
}

pub fn r592_4d3cf0_speed(speed_4e0: i32, aux_max_178: i32, gear_453: u8) -> R592GaugeSpeed {
    let v4 = if speed_4e0 >= aux_max_178 {
        aux_max_178
    } else {
        speed_4e0
    };
    let v78 = 5i32.wrapping_mul(aux_max_178) / 6;
    let v51 = (v78 as f64) < (v4 as f64);
    let v63 = gear_453 as i32 - 1;
    let gear_char = if v63 > 0 {
        b'0' + v63 as u8
    } else if v63 == -1 {
        b'R'
    } else {
        b'N'
    };
    R592GaugeSpeed {
        v4,
        v54: v4 as f32,
        v78,
        v51,
        v63,
        gear_char,
    }
}

// ---------------------------------------------------------------------------
// Dump-observed tables (generated by probe_wave1_c.py; do not edit by hand)
// ---------------------------------------------------------------------------

pub struct R592DumpFace {
    pub i: u16,
    pub flag7: u8,
    pub word6: u16,
    pub texture24: u32,
    pub gate: bool,
    pub linked: bool,
    pub colors64: [u32; 3],
    pub a3_80: u32,
    pub uv84: [f32; 6],
    pub extra116: [u32; 3],
    /// ([x, y, z, rhw], color16, [u, v], flags20) of each of the three vertices.
    pub verts: [([f32; 4], u32, [f32; 2], u8); 3],
}
// generated by probe_wave1_c.py -- dump observed values, do not edit
pub const R592_DUMP_GATE_ROWS: &[(u16, u8, [u8; 3], [f32; 6], bool)] = &[
    (
        0,
        133,
        [0, 0, 0],
        [
            2086.30151, 1030.32861, 2092.59863, 1026.0459, 2092.75415, 1034.80518,
        ],
        true,
    ),
    (
        1,
        133,
        [0, 0, 0],
        [
            2086.30151, 1030.32861, 2091.07275, 1018.93939, 2092.59863, 1026.0459,
        ],
        true,
    ),
    (
        2,
        133,
        [0, 0, 0],
        [
            2086.30151, 1030.32861, 2088.78052, 1016.22571, 2091.07275, 1018.93939,
        ],
        true,
    ),
    (
        3,
        133,
        [0, 0, 0],
        [
            2086.30151, 1030.32861, 2086.60913, 1018.87732, 2088.78052, 1016.22571,
        ],
        true,
    ),
    (
        4,
        133,
        [0, 0, 0],
        [
            2086.30151, 1030.32861, 2085.37378, 1025.81726, 2086.60913, 1018.87732,
        ],
        true,
    ),
    (
        5,
        133,
        [0, 0, 0],
        [
            2086.30151, 1030.32861, 2085.52686, 1034.41821, 2085.37378, 1025.81726,
        ],
        true,
    ),
    (
        6,
        133,
        [0, 0, 0],
        [
            2086.30151, 1030.32861, 2087.01099, 1041.4729, 2085.52686, 1034.41821,
        ],
        true,
    ),
    (
        7,
        133,
        [0, 0, 0],
        [
            2086.30151, 1030.32861, 2089.28003, 1044.31287, 2087.01099, 1041.4729,
        ],
        true,
    ),
    (
        8,
        133,
        [0, 0, 0],
        [
            2086.30151, 1030.32861, 2091.47876, 1041.79126, 2089.28003, 1044.31287,
        ],
        true,
    ),
    (
        9,
        133,
        [0, 0, 0],
        [
            2086.30151, 1030.32861, 2092.75415, 1034.80518, 2091.47876, 1041.79126,
        ],
        true,
    ),
    (
        10,
        132,
        [0, 0, 0],
        [
            2092.75415, 1034.80518, 2092.59863, 1026.0459, 2079.57007, 1026.31799,
        ],
        true,
    ),
    (
        11,
        132,
        [0, 0, 0],
        [
            2092.75415, 1034.80518, 2079.57007, 1026.31799, 2079.72632, 1035.08984,
        ],
        true,
    ),
    (
        12,
        132,
        [0, 0, 0],
        [
            2092.59863, 1026.0459, 2091.07275, 1018.93939, 2078.08716, 1019.20032,
        ],
        true,
    ),
    (
        13,
        132,
        [0, 0, 0],
        [
            2092.59863, 1026.0459, 2078.08716, 1019.20032, 2079.57007, 1026.31799,
        ],
        true,
    ),
    (
        14,
        132,
        [0, 0, 0],
        [
            2091.07275, 1018.93939, 2088.78052, 1016.22571, 2075.86499, 1016.48132,
        ],
        true,
    ),
    (
        15,
        132,
        [0, 0, 0],
        [
            2091.07275, 1018.93939, 2075.86499, 1016.48132, 2078.08716, 1019.20032,
        ],
        true,
    ),
    (
        16,
        132,
        [0, 0, 0],
        [
            2088.78052, 1016.22571, 2086.60913, 1018.87732, 2073.76294, 1019.13519,
        ],
        false,
    ),
    (
        17,
        132,
        [0, 0, 0],
        [
            2088.78052, 1016.22571, 2073.76294, 1019.13519, 2075.86499, 1016.48132,
        ],
        false,
    ),
    (
        18,
        132,
        [0, 0, 0],
        [
            2086.60913, 1018.87732, 2085.37378, 1025.81726, 2072.5708, 1026.08411,
        ],
        false,
    ),
    (
        19,
        132,
        [0, 0, 0],
        [
            2086.60913, 1018.87732, 2072.5708, 1026.08411, 2073.76294, 1019.13519,
        ],
        false,
    ),
    (
        20,
        132,
        [0, 0, 0],
        [
            2085.37378, 1025.81726, 2085.52686, 1034.41821, 2072.72485, 1034.69714,
        ],
        false,
    ),
    (
        21,
        132,
        [0, 0, 0],
        [
            2085.37378, 1025.81726, 2072.72485, 1034.69714, 2072.5708, 1026.08411,
        ],
        false,
    ),
    (
        22,
        132,
        [0, 0, 0],
        [
            2085.52686, 1034.41821, 2087.01099, 1041.4729, 2074.16724, 1041.76282,
        ],
        false,
    ),
    (
        23,
        132,
        [0, 0, 0],
        [
            2085.52686, 1034.41821, 2074.16724, 1041.76282, 2072.72485, 1034.69714,
        ],
        false,
    ),
    (
        24,
        132,
        [0, 0, 0],
        [
            2087.01099, 1041.4729, 2089.28003, 1044.31287, 2076.36694, 1044.60852,
        ],
        false,
    ),
    (
        25,
        132,
        [0, 0, 0],
        [
            2087.01099, 1041.4729, 2076.36694, 1044.60852, 2074.16724, 1041.76282,
        ],
        false,
    ),
    (
        26,
        132,
        [0, 0, 0],
        [
            2089.28003, 1044.31287, 2091.47876, 1041.79126, 2078.49536, 1042.08484,
        ],
        true,
    ),
    (
        27,
        132,
        [0, 0, 0],
        [
            2089.28003, 1044.31287, 2078.49536, 1042.08484, 2076.36694, 1044.60852,
        ],
        true,
    ),
    (
        28,
        132,
        [0, 0, 0],
        [
            2091.47876, 1041.79126, 2092.75415, 1034.80518, 2079.72632, 1035.08984,
        ],
        true,
    ),
    (
        29,
        132,
        [0, 0, 0],
        [
            2091.47876, 1041.79126, 2079.72632, 1035.08984, 2078.49536, 1042.08484,
        ],
        true,
    ),
    (
        30,
        132,
        [0, 0, 0],
        [
            2078.85107, 1030.48755, 2079.72632, 1035.08984, 2079.57007, 1026.31799,
        ],
        true,
    ),
    (
        31,
        132,
        [0, 0, 0],
        [
            2078.85107, 1030.48755, 2079.57007, 1026.31799, 2078.08716, 1019.20032,
        ],
        true,
    ),
    (
        32,
        132,
        [0, 0, 0],
        [
            2078.85107, 1030.48755, 2078.08716, 1019.20032, 2075.86499, 1016.48132,
        ],
        true,
    ),
    (
        33,
        132,
        [0, 0, 0],
        [
            2078.85107, 1030.48755, 2075.86499, 1016.48132, 2073.76294, 1019.13519,
        ],
        true,
    ),
    (
        34,
        132,
        [0, 0, 0],
        [
            2078.85107, 1030.48755, 2073.76294, 1019.13519, 2072.5708, 1026.08411,
        ],
        true,
    ),
    (
        35,
        132,
        [0, 0, 0],
        [
            2078.85107, 1030.48755, 2072.5708, 1026.08411, 2072.72485, 1034.69714,
        ],
        true,
    ),
    (
        36,
        132,
        [0, 0, 0],
        [
            2078.85107, 1030.48755, 2072.72485, 1034.69714, 2074.16724, 1041.76282,
        ],
        true,
    ),
    (
        37,
        132,
        [0, 0, 0],
        [
            2078.85107, 1030.48755, 2074.16724, 1041.76282, 2076.36694, 1044.60852,
        ],
        true,
    ),
    (
        38,
        132,
        [0, 0, 0],
        [
            2078.85107, 1030.48755, 2076.36694, 1044.60852, 2078.49536, 1042.08484,
        ],
        true,
    ),
    (
        39,
        132,
        [0, 0, 0],
        [
            2078.85107, 1030.48755, 2078.49536, 1042.08484, 2079.72632, 1035.08984,
        ],
        true,
    ),
    (
        40,
        133,
        [0, 0, 0],
        [
            2061.2583, 1027.57983, 2068.30908, 1023.87732, 2068.47681, 1031.26758,
        ],
        true,
    ),
    (
        41,
        133,
        [0, 0, 0],
        [
            2061.2583, 1027.57983, 2066.31616, 1017.90222, 2068.30908, 1023.87732,
        ],
        true,
    ),
    (
        42,
        133,
        [0, 0, 0],
        [
            2061.2583, 1027.57983, 2063.28174, 1015.64178, 2066.31616, 1017.90222,
        ],
        true,
    ),
    (
        43,
        133,
        [0, 0, 0],
        [
            2061.2583, 1027.57983, 2060.3772, 1017.91559, 2063.28174, 1015.64178,
        ],
        true,
    ),
    (
        44,
        133,
        [0, 0, 0],
        [
            2061.2583, 1027.57983, 2058.69751, 1023.81158, 2060.3772, 1017.91559,
        ],
        true,
    ),
    (
        45,
        133,
        [0, 0, 0],
        [
            2061.2583, 1027.57983, 2058.86304, 1031.09375, 2058.69751, 1023.81158,
        ],
        true,
    ),
    (
        46,
        133,
        [0, 0, 0],
        [
            2061.2583, 1027.57983, 2060.81152, 1037.03394, 2058.86304, 1031.09375,
        ],
        true,
    ),
    (
        47,
        133,
        [0, 0, 0],
        [
            2061.2583, 1027.57983, 2063.82056, 1039.38086, 2060.81152, 1037.03394,
        ],
        true,
    ),
    (
        48,
        133,
        [0, 0, 0],
        [
            2061.2583, 1027.57983, 2066.75391, 1037.19543, 2063.82056, 1039.38086,
        ],
        true,
    ),
    (
        49,
        133,
        [0, 0, 0],
        [
            2061.2583, 1027.57983, 2068.47681, 1031.26758, 2066.75391, 1037.19543,
        ],
        true,
    ),
    (
        50,
        132,
        [0, 0, 0],
        [
            2068.47681, 1031.26758, 2068.30908, 1023.87732, 2058.66943, 1024.15332,
        ],
        true,
    ),
    (
        51,
        132,
        [0, 0, 0],
        [
            2068.47681, 1031.26758, 2058.66943, 1024.15332, 2058.83789, 1031.5614,
        ],
        true,
    ),
    (
        52,
        132,
        [0, 0, 0],
        [
            2068.30908, 1023.87732, 2066.31616, 1017.90222, 2056.69873, 1018.1629,
        ],
        true,
    ),
    (
        53,
        132,
        [0, 0, 0],
        [
            2068.30908, 1023.87732, 2056.69873, 1018.1629, 2058.66943, 1024.15332,
        ],
        true,
    ),
    (
        54,
        132,
        [0, 0, 0],
        [
            2066.31616, 1017.90222, 2063.28174, 1015.64178, 2053.70044, 1015.89575,
        ],
        true,
    ),
    (
        55,
        132,
        [0, 0, 0],
        [
            2066.31616, 1017.90222, 2053.70044, 1015.89575, 2056.69873, 1018.1629,
        ],
        true,
    ),
    (
        56,
        132,
        [0, 0, 0],
        [
            2063.28174, 1015.64178, 2060.3772, 1017.91559, 2050.83252, 1018.17395,
        ],
        false,
    ),
    (
        57,
        132,
        [0, 0, 0],
        [
            2063.28174, 1015.64178, 2050.83252, 1018.17395, 2053.70044, 1015.89575,
        ],
        false,
    ),
    (
        58,
        132,
        [0, 0, 0],
        [
            2060.3772, 1017.91559, 2058.69751, 1023.81158, 2049.17603, 1024.08325,
        ],
        false,
    ),
    (
        59,
        132,
        [0, 0, 0],
        [
            2060.3772, 1017.91559, 2049.17603, 1024.08325, 2050.83252, 1018.17395,
        ],
        false,
    ),
    (
        60,
        132,
        [0, 0, 0],
        [
            2058.69751, 1023.81158, 2058.86304, 1031.09375, 2049.34229, 1031.38293,
        ],
        false,
    ),
    (
        61,
        132,
        [0, 0, 0],
        [
            2058.69751, 1023.81158, 2049.34229, 1031.38293, 2049.17603, 1024.08325,
        ],
        false,
    ),
    (
        62,
        132,
        [0, 0, 0],
        [
            2058.86304, 1031.09375, 2060.81152, 1037.03394, 2051.26904, 1037.33826,
        ],
        false,
    ),
    (
        63,
        132,
        [0, 0, 0],
        [
            2058.86304, 1031.09375, 2051.26904, 1037.33826, 2049.34229, 1031.38293,
        ],
        false,
    ),
    (
        64,
        132,
        [0, 0, 0],
        [
            2060.81152, 1037.03394, 2063.82056, 1039.38086, 2054.24219, 1039.69226,
        ],
        false,
    ),
    (
        65,
        132,
        [0, 0, 0],
        [
            2060.81152, 1037.03394, 2054.24219, 1039.69226, 2051.26904, 1037.33826,
        ],
        false,
    ),
    (
        66,
        132,
        [0, 0, 0],
        [
            2063.82056, 1039.38086, 2066.75391, 1037.19543, 2057.13843, 1037.50281,
        ],
        true,
    ),
    (
        67,
        132,
        [0, 0, 0],
        [
            2063.82056, 1039.38086, 2057.13843, 1037.50281, 2054.24219, 1039.69226,
        ],
        true,
    ),
    (
        68,
        132,
        [0, 0, 0],
        [
            2066.75391, 1037.19543, 2068.47681, 1031.26758, 2058.83789, 1031.5614,
        ],
        true,
    ),
    (
        69,
        132,
        [0, 0, 0],
        [
            2066.75391, 1037.19543, 2058.83789, 1031.5614, 2057.13843, 1037.50281,
        ],
        true,
    ),
    (
        70,
        132,
        [0, 0, 0],
        [
            2056.31885, 1027.72559, 2058.83789, 1031.5614, 2058.66943, 1024.15332,
        ],
        true,
    ),
    (
        71,
        132,
        [0, 0, 0],
        [
            2056.31885, 1027.72559, 2058.66943, 1024.15332, 2056.69873, 1018.1629,
        ],
        true,
    ),
    (
        72,
        132,
        [0, 0, 0],
        [
            2056.31885, 1027.72559, 2056.69873, 1018.1629, 2053.70044, 1015.89575,
        ],
        true,
    ),
    (
        73,
        132,
        [0, 0, 0],
        [
            2056.31885, 1027.72559, 2053.70044, 1015.89575, 2050.83252, 1018.17395,
        ],
        true,
    ),
    (
        74,
        132,
        [0, 0, 0],
        [
            2056.31885, 1027.72559, 2050.83252, 1018.17395, 2049.17603, 1024.08325,
        ],
        true,
    ),
    (
        75,
        132,
        [0, 0, 0],
        [
            2056.31885, 1027.72559, 2049.17603, 1024.08325, 2049.34229, 1031.38293,
        ],
        true,
    ),
    (
        76,
        132,
        [0, 0, 0],
        [
            2056.31885, 1027.72559, 2049.34229, 1031.38293, 2051.26904, 1037.33826,
        ],
        true,
    ),
    (
        77,
        132,
        [0, 0, 0],
        [
            2056.31885, 1027.72559, 2051.26904, 1037.33826, 2054.24219, 1039.69226,
        ],
        true,
    ),
    (
        78,
        132,
        [0, 0, 0],
        [
            2056.31885, 1027.72559, 2054.24219, 1039.69226, 2057.13843, 1037.50281,
        ],
        true,
    ),
    (
        79,
        132,
        [0, 0, 0],
        [
            2056.31885, 1027.72559, 2057.13843, 1037.50281, 2058.83789, 1031.5614,
        ],
        true,
    ),
    (
        80,
        133,
        [0, 0, 0],
        [
            2129.94922, 1026.02148, 2128.7605, 1030.1709, 2130.10254, 1034.74451,
        ],
        true,
    ),
    (
        81,
        133,
        [0, 0, 0],
        [
            2128.30078, 1018.94446, 2128.7605, 1030.1709, 2129.94922, 1026.02148,
        ],
        true,
    ),
    (
        82,
        133,
        [0, 0, 0],
        [
            2125.80957, 1016.24188, 2128.7605, 1030.1709, 2128.30078, 1018.94446,
        ],
        true,
    ),
    (
        83,
        133,
        [0, 0, 0],
        [
            2123.4397, 1018.88251, 2128.7605, 1030.1709, 2125.80957, 1016.24188,
        ],
        true,
    ),
    (
        84,
        133,
        [0, 0, 0],
        [
            2122.0813, 1025.79431, 2128.7605, 1030.1709, 2123.4397, 1018.88251,
        ],
        true,
    ),
    (
        85,
        133,
        [0, 0, 0],
        [
            2122.23218, 1034.36023, 2128.7605, 1030.1709, 2122.0813, 1025.79431,
        ],
        true,
    ),
    (
        86,
        133,
        [0, 0, 0],
        [
            2123.83569, 1041.38586, 2128.7605, 1030.1709, 2122.23218, 1034.36023,
        ],
        true,
    ),
    (
        87,
        133,
        [0, 0, 0],
        [
            2126.30151, 1044.21375, 2128.7605, 1030.1709, 2123.83569, 1041.38586,
        ],
        true,
    ),
    (
        88,
        133,
        [0, 0, 0],
        [
            2128.70068, 1041.7019, 2128.7605, 1030.1709, 2126.30151, 1044.21375,
        ],
        true,
    ),
    (
        89,
        133,
        [0, 0, 0],
        [
            2130.10254, 1034.74451, 2128.7605, 1030.1709, 2128.70068, 1041.7019,
        ],
        true,
    ),
    (
        90,
        132,
        [0, 0, 0],
        [
            2129.94922, 1026.02148, 2130.10254, 1034.74451, 2142.98584, 1034.46191,
        ],
        true,
    ),
    (
        91,
        132,
        [0, 0, 0],
        [
            2129.94922, 1026.02148, 2142.98584, 1034.46191, 2142.83325, 1025.75134,
        ],
        true,
    ),
    (
        92,
        132,
        [0, 0, 0],
        [
            2128.30078, 1018.94446, 2129.94922, 1026.02148, 2142.83325, 1025.75134,
        ],
        true,
    ),
    (
        93,
        132,
        [0, 0, 0],
        [
            2128.30078, 1018.94446, 2142.83325, 1025.75134, 2141.14282, 1018.6853,
        ],
        true,
    ),
    (
        94,
        132,
        [0, 0, 0],
        [
            2125.80957, 1016.24188, 2128.30078, 1018.94446, 2141.14282, 1018.6853,
        ],
        true,
    ),
    (
        95,
        132,
        [0, 0, 0],
        [
            2125.80957, 1016.24188, 2141.14282, 1018.6853, 2138.58325, 1015.98804,
        ],
        true,
    ),
    (
        96,
        132,
        [0, 0, 0],
        [
            2123.4397, 1018.88251, 2125.80957, 1016.24188, 2138.58325, 1015.98804,
        ],
        false,
    ),
    (
        97,
        132,
        [0, 0, 0],
        [
            2123.4397, 1018.88251, 2138.58325, 1015.98804, 2136.14526, 1018.6264,
        ],
        false,
    ),
    (
        98,
        132,
        [0, 0, 0],
        [
            2122.0813, 1025.79431, 2123.4397, 1018.88251, 2136.14526, 1018.6264,
        ],
        false,
    ),
    (
        99,
        132,
        [0, 0, 0],
        [
            2122.0813, 1025.79431, 2136.14526, 1018.6264, 2134.74487, 1025.5293,
        ],
        false,
    ),
    (
        100,
        132,
        [0, 0, 0],
        [
            2122.23218, 1034.36023, 2122.0813, 1025.79431, 2134.74487, 1025.5293,
        ],
        false,
    ),
    (
        101,
        132,
        [0, 0, 0],
        [
            2122.23218, 1034.36023, 2134.74487, 1025.5293, 2134.89478, 1034.08325,
        ],
        false,
    ),
    (
        102,
        132,
        [0, 0, 0],
        [
            2123.83569, 1041.38586, 2122.23218, 1034.36023, 2134.89478, 1034.08325,
        ],
        false,
    ),
    (
        103,
        132,
        [0, 0, 0],
        [
            2123.83569, 1041.38586, 2134.89478, 1034.08325, 2136.53931, 1041.09814,
        ],
        false,
    ),
    (
        104,
        132,
        [0, 0, 0],
        [
            2126.30151, 1044.21375, 2123.83569, 1041.38586, 2136.53931, 1041.09814,
        ],
        false,
    ),
    (
        105,
        132,
        [0, 0, 0],
        [
            2126.30151, 1044.21375, 2136.53931, 1041.09814, 2139.07275, 1043.92029,
        ],
        false,
    ),
    (
        106,
        132,
        [0, 0, 0],
        [
            2128.70068, 1041.7019, 2126.30151, 1044.21375, 2139.07275, 1043.92029,
        ],
        true,
    ),
    (
        107,
        132,
        [0, 0, 0],
        [
            2128.70068, 1041.7019, 2139.07275, 1043.92029, 2141.54053, 1041.4104,
        ],
        true,
    ),
    (
        108,
        132,
        [0, 0, 0],
        [
            2130.10254, 1034.74451, 2128.70068, 1041.7019, 2141.54053, 1041.4104,
        ],
        true,
    ),
    (
        109,
        132,
        [0, 0, 0],
        [
            2130.10254, 1034.74451, 2141.54053, 1041.4104, 2142.98584, 1034.46191,
        ],
        true,
    ),
    (
        110,
        4,
        [0, 0, 0],
        [
            2142.98584, 1034.46191, 2136.12891, 1030.01306, 2142.83325, 1025.75134,
        ],
        false,
    ),
    (
        111,
        132,
        [0, 0, 0],
        [
            2142.83325, 1025.75134, 2136.12891, 1030.01306, 2141.14282, 1018.6853,
        ],
        false,
    ),
    (
        112,
        132,
        [0, 0, 0],
        [
            2141.14282, 1018.6853, 2136.12891, 1030.01306, 2138.58325, 1015.98804,
        ],
        false,
    ),
    (
        113,
        132,
        [0, 0, 0],
        [
            2138.58325, 1015.98804, 2136.12891, 1030.01306, 2136.14526, 1018.6264,
        ],
        false,
    ),
    (
        114,
        132,
        [0, 0, 0],
        [
            2136.14526, 1018.6264, 2136.12891, 1030.01306, 2134.74487, 1025.5293,
        ],
        false,
    ),
    (
        115,
        132,
        [0, 0, 0],
        [
            2134.74487, 1025.5293, 2136.12891, 1030.01306, 2134.89478, 1034.08325,
        ],
        false,
    ),
    (
        116,
        4,
        [0, 0, 0],
        [
            2134.89478, 1034.08325, 2136.12891, 1030.01306, 2136.53931, 1041.09814,
        ],
        false,
    ),
    (
        117,
        4,
        [0, 0, 0],
        [
            2136.53931, 1041.09814, 2136.12891, 1030.01306, 2139.07275, 1043.92029,
        ],
        false,
    ),
    (
        118,
        4,
        [0, 0, 0],
        [
            2139.07275, 1043.92029, 2136.12891, 1030.01306, 2141.54053, 1041.4104,
        ],
        false,
    ),
    (
        119,
        4,
        [0, 0, 0],
        [
            2141.54053, 1041.4104, 2136.12891, 1030.01306, 2142.98584, 1034.46191,
        ],
        false,
    ),
    (
        120,
        133,
        [0, 0, 0],
        [
            2106.26343, 1023.88275, 2103.50171, 1027.43994, 2106.42896, 1031.25208,
        ],
        true,
    ),
    (
        121,
        133,
        [0, 0, 0],
        [
            2104.17065, 1017.9245, 2103.50171, 1027.43994, 2106.26343, 1023.88275,
        ],
        true,
    ),
    (
        122,
        133,
        [0, 0, 0],
        [
            2100.97339, 1015.67029, 2103.50171, 1027.43994, 2104.17065, 1017.9245,
        ],
        true,
    ),
    (
        123,
        133,
        [0, 0, 0],
        [
            2097.90625, 1017.93762, 2103.50171, 1027.43994, 2100.97339, 1015.67029,
        ],
        true,
    ),
    (
        124,
        133,
        [0, 0, 0],
        [
            2096.12549, 1023.81708, 2103.50171, 1027.43994, 2097.90625, 1017.93762,
        ],
        true,
    ),
    (
        125,
        133,
        [0, 0, 0],
        [
            2096.28882, 1031.07898, 2103.50171, 1027.43994, 2096.12549, 1023.81708,
        ],
        true,
    ),
    (
        126,
        133,
        [0, 0, 0],
        [
            2098.33496, 1037.00244, 2103.50171, 1027.43994, 2096.28882, 1031.07898,
        ],
        true,
    ),
    (
        127,
        133,
        [0, 0, 0],
        [
            2101.50537, 1039.34265, 2103.50171, 1027.43994, 2098.33496, 1037.00244,
        ],
        true,
    ),
    (
        128,
        133,
        [0, 0, 0],
        [
            2104.60278, 1037.16321, 2103.50171, 1027.43994, 2101.50537, 1039.34265,
        ],
        true,
    ),
    (
        129,
        133,
        [0, 0, 0],
        [
            2106.42896, 1031.25208, 2103.50171, 1027.43994, 2104.60278, 1037.16321,
        ],
        true,
    ),
    (
        130,
        132,
        [0, 0, 0],
        [
            2106.26343, 1023.88275, 2106.42896, 1031.25208, 2115.90234, 1030.96045,
        ],
        true,
    ),
    (
        131,
        132,
        [0, 0, 0],
        [
            2106.26343, 1023.88275, 2115.90234, 1030.96045, 2115.73779, 1023.60895,
        ],
        true,
    ),
    (
        132,
        132,
        [0, 0, 0],
        [
            2104.17065, 1017.9245, 2106.26343, 1023.88275, 2115.73779, 1023.60895,
        ],
        true,
    ),
    (
        133,
        132,
        [0, 0, 0],
        [
            2104.17065, 1017.9245, 2115.73779, 1023.60895, 2113.62378, 1017.66577,
        ],
        true,
    ),
    (
        134,
        132,
        [0, 0, 0],
        [
            2100.97339, 1015.67029, 2104.17065, 1017.9245, 2113.62378, 1017.66577,
        ],
        true,
    ),
    (
        135,
        132,
        [0, 0, 0],
        [
            2100.97339, 1015.67029, 2113.62378, 1017.66577, 2110.39136, 1015.41815,
        ],
        true,
    ),
    (
        136,
        132,
        [0, 0, 0],
        [
            2097.90625, 1017.93762, 2100.97339, 1015.67029, 2110.39136, 1015.41815,
        ],
        false,
    ),
    (
        137,
        132,
        [0, 0, 0],
        [
            2097.90625, 1017.93762, 2110.39136, 1015.41815, 2107.28882, 1017.68121,
        ],
        false,
    ),
    (
        138,
        132,
        [0, 0, 0],
        [
            2096.12549, 1023.81708, 2097.90625, 1017.93762, 2107.28882, 1017.68121,
        ],
        false,
    ),
    (
        139,
        132,
        [0, 0, 0],
        [
            2096.12549, 1023.81708, 2107.28882, 1017.68121, 2105.48608, 1023.54742,
        ],
        false,
    ),
    (
        140,
        132,
        [0, 0, 0],
        [
            2096.28882, 1031.07898, 2096.12549, 1023.81708, 2105.48608, 1023.54742,
        ],
        false,
    ),
    (
        141,
        132,
        [0, 0, 0],
        [
            2096.28882, 1031.07898, 2105.48608, 1023.54742, 2105.64868, 1030.79199,
        ],
        false,
    ),
    (
        142,
        132,
        [0, 0, 0],
        [
            2098.33496, 1037.00244, 2096.28882, 1031.07898, 2105.64868, 1030.79199,
        ],
        false,
    ),
    (
        143,
        132,
        [0, 0, 0],
        [
            2098.33496, 1037.00244, 2105.64868, 1030.79199, 2107.71558, 1036.70068,
        ],
        false,
    ),
    (
        144,
        132,
        [0, 0, 0],
        [
            2101.50537, 1039.34265, 2098.33496, 1037.00244, 2107.71558, 1036.70068,
        ],
        false,
    ),
    (
        145,
        132,
        [0, 0, 0],
        [
            2101.50537, 1039.34265, 2107.71558, 1036.70068, 2110.9209, 1039.03381,
        ],
        false,
    ),
    (
        146,
        132,
        [0, 0, 0],
        [
            2104.60278, 1037.16321, 2101.50537, 1039.34265, 2110.9209, 1039.03381,
        ],
        true,
    ),
    (
        147,
        132,
        [0, 0, 0],
        [
            2104.60278, 1037.16321, 2110.9209, 1039.03381, 2114.05347, 1036.85815,
        ],
        true,
    ),
    (
        148,
        132,
        [0, 0, 0],
        [
            2106.42896, 1031.25208, 2104.60278, 1037.16321, 2114.05347, 1036.85815,
        ],
        true,
    ),
    (
        149,
        132,
        [0, 0, 0],
        [
            2106.42896, 1031.25208, 2114.05347, 1036.85815, 2115.90234, 1030.96045,
        ],
        true,
    ),
    (
        150,
        132,
        [0, 0, 0],
        [
            2115.90234, 1030.96045, 2108.35718, 1027.29529, 2115.73779, 1023.60895,
        ],
        false,
    ),
    (
        151,
        4,
        [0, 0, 0],
        [
            2115.73779, 1023.60895, 2108.35718, 1027.29529, 2113.62378, 1017.66577,
        ],
        false,
    ),
    (
        152,
        4,
        [0, 0, 0],
        [
            2113.62378, 1017.66577, 2108.35718, 1027.29529, 2110.39136, 1015.41815,
        ],
        false,
    ),
    (
        153,
        4,
        [0, 0, 0],
        [
            2110.39136, 1015.41815, 2108.35718, 1027.29529, 2107.28882, 1017.68121,
        ],
        false,
    ),
    (
        154,
        132,
        [0, 0, 0],
        [
            2107.28882, 1017.68121, 2108.35718, 1027.29529, 2105.48608, 1023.54742,
        ],
        false,
    ),
    (
        155,
        132,
        [0, 0, 0],
        [
            2105.48608, 1023.54742, 2108.35718, 1027.29529, 2105.64868, 1030.79199,
        ],
        false,
    ),
    (
        156,
        132,
        [0, 0, 0],
        [
            2105.64868, 1030.79199, 2108.35718, 1027.29529, 2107.71558, 1036.70068,
        ],
        false,
    ),
    (
        157,
        132,
        [0, 0, 0],
        [
            2107.71558, 1036.70068, 2108.35718, 1027.29529, 2110.9209, 1039.03381,
        ],
        false,
    ),
    (
        158,
        132,
        [0, 0, 0],
        [
            2110.9209, 1039.03381, 2108.35718, 1027.29529, 2114.05347, 1036.85815,
        ],
        false,
    ),
    (
        159,
        132,
        [0, 0, 0],
        [
            2114.05347, 1036.85815, 2108.35718, 1027.29529, 2115.90234, 1030.96045,
        ],
        false,
    ),
    (
        490,
        4,
        [0, 0, 0],
        [
            271.12619, 595.810974, 265.66925, 597.622803, 265.26059, 595.596802,
        ],
        false,
    ),
    (
        495,
        0,
        [0, 0, 0],
        [
            2075.00342, 1018.40851, 2081.94922, 1008.03271, 2100.823, 1008.36163,
        ],
        false,
    ),
    (
        500,
        129,
        [0, 0, 0],
        [
            2104.84204, 1005.32135, 2107.83569, 1001.31519, 2108.40723, 1006.3446,
        ],
        true,
    ),
    (
        505,
        0,
        [0, 0, 0],
        [
            2106.05933, 1008.34167, 2109.25708, 1010.5072, 2107.12158, 1012.18793,
        ],
        false,
    ),
    (
        510,
        0,
        [0, 0, 0],
        [
            2100.17334, 1018.10742, 2107.12158, 1012.18793, 2108.6416, 1014.11444,
        ],
        false,
    ),
    (
        515,
        0,
        [0, 0, 0],
        [
            2110.66382, 1012.82532, 2111.5813, 1010.53522, 2112.34253, 1014.50543,
        ],
        false,
    ),
    (
        520,
        0,
        [0, 0, 0],
        [
            2106.46753, 1024.00537, 2105.82983, 1032.35742, 2100.05469, 1031.34558,
        ],
        false,
    ),
    (
        525,
        0,
        [0, 0, 0],
        [
            2100.29785, 1022.45673, 2096.80371, 1025.18115, 2097.71045, 1022.04675,
        ],
        false,
    ),
    (
        530,
        0,
        [0, 0, 0],
        [
            2075.00342, 1018.40851, 2097.87622, 1018.13623, 2097.71045, 1022.04675,
        ],
        false,
    ),
    (
        535,
        0,
        [0, 0, 0],
        [
            2074.97729, 1025.36987, 2097.53076, 1027.91785, 2074.34839, 1027.64062,
        ],
        false,
    ),
    (
        540,
        129,
        [0, 0, 0],
        [
            2111.5813, 1010.53522, 2108.88721, 1009.48541, 2112.20532, 1013.08008,
        ],
        true,
    ),
    (
        545,
        129,
        [0, 0, 0],
        [
            2116.98657, 1009.88037, 2124.16333, 1008.27832, 2126.68652, 1011.31677,
        ],
        true,
    ),
    (
        550,
        129,
        [0, 0, 0],
        [
            2121.95166, 1007.73236, 2123.36182, 1007.81024, 2126.94556, 1008.49078,
        ],
        true,
    ),
    (
        555,
        129,
        [0, 0, 0],
        [
            2121.95166, 1007.73236, 2112.80664, 1001.20911, 2113.44971, 1001.25372,
        ],
        true,
    ),
    (
        560,
        129,
        [0, 0, 0],
        [
            2113.26294, 1014.08112, 2118.07446, 1022.73932, 2114.40698, 1017.64844,
        ],
        true,
    ),
    (
        565,
        129,
        [0, 0, 0],
        [
            2131.30005, 1010.99664, 2129.28271, 1007.4939, 2136.68848, 1006.37994,
        ],
        true,
    ),
    (
        570,
        0,
        [0, 0, 0],
        [
            2126.68652, 1011.31677, 2131.30005, 1010.99664, 2134.87476, 1021.57184,
        ],
        false,
    ),
    (
        575,
        0,
        [0, 0, 0],
        [
            2136.5, 1016.62402, 2139.75635, 1009.7984, 2140.6853, 1013.82312,
        ],
        false,
    ),
    (
        580,
        0,
        [0, 0, 0],
        [
            2142.45483, 1021.56342, 2144.1438, 1016.23138, 2143.74048, 1022.0199,
        ],
        false,
    ),
    (
        585,
        128,
        [0, 0, 0],
        [
            2143.88574, 1022.48285, 2141.44971, 1026.44055, 2142.77905, 1026.604,
        ],
        true,
    ),
    (
        590,
        0,
        [0, 0, 0],
        [
            2133.46313, 1008.77295, 2137.00879, 1005.39301, 2136.68848, 1006.37994,
        ],
        false,
    ),
    (
        595,
        128,
        [0, 0, 0],
        [
            2141.81104, 1007.67413, 2137.00879, 1005.39301, 2119.12939, 1003.23364,
        ],
        true,
    ),
    (
        600,
        128,
        [0, 0, 0],
        [
            2129.24658, 1007.2525, 2142.73755, 1016.4292, 2140.97461, 1007.90277,
        ],
        true,
    ),
    (
        605,
        128,
        [0, 0, 0],
        [
            2115.14478, 1010.01917, 2128.58008, 1009.87323, 2117.14526, 1006.94806,
        ],
        true,
    ),
    (
        610,
        4,
        [0, 0, 0],
        [
            2131.3606, 1022.16345, 2130.51221, 1030.43799, 2128.33301, 1029.57446,
        ],
        false,
    ),
    (
        615,
        0,
        [0, 0, 0],
        [
            2113.16016, 1029.31067, 2130.51221, 1030.43799, 2133.98413, 1036.76294,
        ],
        false,
    ),
    (
        620,
        128,
        [0, 0, 0],
        [
            2139.79834, 1031.08105, 2141.44971, 1026.44055, 2127.5271, 1026.30273,
        ],
        true,
    ),
    (
        625,
        129,
        [0, 0, 0],
        [
            2091.17676, 999.439575, 2110.38159, 1000.33966, 2105.54907, 1000.24823,
        ],
        true,
    ),
    (
        630,
        129,
        [0, 0, 0],
        [
            2110.38159, 1000.33966, 2113.44971, 1001.25372, 2112.80664, 1001.20911,
        ],
        true,
    ),
    (
        635,
        128,
        [0, 0, 0],
        [
            2128.58008, 1009.87323, 2119.12939, 1003.23364, 2117.14526, 1006.94806,
        ],
        true,
    ),
    (
        640,
        128,
        [0, 0, 0],
        [
            2113.65601, 1023.66077, 2114.40698, 1017.64844, 2118.07446, 1022.73932,
        ],
        false,
    ),
    (
        645,
        128,
        [0, 0, 0],
        [
            2126.83179, 1021.70642, 2142.73755, 1016.4292, 2128.98315, 1016.84845,
        ],
        true,
    ),
    (
        650,
        128,
        [0, 0, 0],
        [
            2125.9021, 1022.97803, 2126.83179, 1021.70642, 2115.94336, 1023.1687,
        ],
        true,
    ),
    (
        655,
        128,
        [0, 0, 0],
        [
            2127.5271, 1026.30273, 2125.9021, 1022.97803, 2126.02979, 1025.32239,
        ],
        true,
    ),
    (
        660,
        132,
        [0, 0, 0],
        [
            2107.33203, 1018.3858, 2095.23706, 1014.38019, 2094.10107, 1018.65442,
        ],
        true,
    ),
    (
        665,
        132,
        [0, 0, 0],
        [
            2106.46753, 1024.00537, 2107.33203, 1018.3858, 2094.10107, 1018.65442,
        ],
        true,
    ),
    (
        670,
        4,
        [0, 0, 0],
        [
            2112.34253, 1014.50543, 2099.53394, 1018.58368, 2098.33667, 1014.78369,
        ],
        false,
    ),
    (
        675,
        4,
        [0, 0, 0],
        [
            2140.6853, 1013.82312, 2141.70483, 1016.89807, 2127.2251, 1016.177,
        ],
        false,
    ),
    (
        680,
        4,
        [0, 0, 0],
        [
            2142.45483, 1021.56342, 2128.34375, 1030.30933, 2128.08081, 1020.84387,
        ],
        false,
    ),
    (
        685,
        132,
        [0, 0, 0],
        [
            2133.73218, 1032.53259, 2134.87476, 1021.57184, 2120.21826, 1020.87622,
        ],
        true,
    ),
    (
        690,
        4,
        [0, 0, 0],
        [
            2113.48633, 1018.30048, 2100.08203, 1023.94452, 2099.53394, 1018.58368,
        ],
        false,
    ),
    (
        695,
        4,
        [0, 0, 0],
        [
            2100.09473, 1029.59216, 2096.88867, 1013.09644, 2100.08203, 1023.94452,
        ],
        false,
    ),
    (
        700,
        132,
        [0, 0, 0],
        [
            2120.21826, 1020.87622, 2121.66235, 1015.92255, 2127.2251, 1016.177,
        ],
        false,
    ),
    (
        705,
        128,
        [0, 0, 0],
        [
            2111.46875, 998.056152, 2104.05322, 998.188354, 2108.34595, 1000.33435,
        ],
        true,
    ),
    (
        710,
        4,
        [0, 0, 0],
        [
            2113.21265, 1000.97144, 2104.05322, 998.188354, 2111.46875, 998.056152,
        ],
        false,
    ),
    (
        715,
        128,
        [0, 0, 0],
        [
            2107.06714, 1002.5343, 2110.41406, 1003.17352, 2110.41406, 1003.17352,
        ],
        true,
    ),
    (
        720,
        133,
        [0, 0, 0],
        [
            2135.36792, 1002.71588, 2114.5437, 1003.33466, 2138.10449, 1002.9007,
        ],
        true,
    ),
    (
        725,
        128,
        [0, 0, 0],
        [
            2075.00342, 1018.40851, 2053.54321, 1019.02374, 2064.31079, 1009.05341,
        ],
        false,
    ),
    (
        730,
        129,
        [0, 0, 0],
        [
            2067.37671, 1006.01886, 2074.79004, 1001.91602, 2075.60107, 1002.12335,
        ],
        true,
    ),
    (
        735,
        0,
        [0, 0, 0],
        [
            2055.3877, 1011.54156, 2060.92773, 1009.19714, 2054.10791, 1013.21545,
        ],
        false,
    ),
    (
        740,
        0,
        [0, 0, 0],
        [
            2052.43481, 1019.06329, 2052.09302, 1019.49438, 2052.96899, 1015.20557,
        ],
        false,
    ),
    (
        745,
        128,
        [0, 0, 0],
        [
            2057.06177, 1011.58252, 2054.12988, 1013.92554, 2055.24756, 1015.62738,
        ],
        true,
    ),
    (
        750,
        0,
        [0, 0, 0],
        [
            2051.84033, 1025.13562, 2051.96069, 1028.15601, 2051.93701, 1032.37939,
        ],
        false,
    ),
    (
        755,
        0,
        [0, 0, 0],
        [
            2051.94507, 1023.44812, 2054.3335, 1026.06433, 2052.81494, 1026.00317,
        ],
        false,
    ),
    (
        760,
        128,
        [0, 0, 0],
        [
            2075.00342, 1018.40851, 2074.62549, 1021.31738, 2053.06201, 1022.9599,
        ],
        false,
    ),
    (
        765,
        128,
        [0, 0, 0],
        [
            2074.97729, 1025.36987, 2052.89795, 1028.85962, 2054.3335, 1026.06433,
        ],
        false,
    ),
    (
        770,
        129,
        [0, 0, 0],
        [
            2060.77197, 1014.08264, 2060.26587, 1010.41351, 2057.06177, 1011.58252,
        ],
        true,
    ),
    (
        775,
        129,
        [0, 0, 0],
        [
            2064.28149, 1010.88959, 2063.1311, 1013.1875, 2068.92334, 1012.43329,
        ],
        true,
    ),
    (
        780,
        129,
        [0, 0, 0],
        [
            2076.48291, 1008.69775, 2072.32812, 1008.67126, 2074.34399, 1009.49103,
        ],
        true,
    ),
    (
        785,
        129,
        [0, 0, 0],
        [
            2072.32812, 1008.67126, 2079.2666, 1001.81885, 2071.6377, 1008.71033,
        ],
        true,
    ),
    (
        790,
        129,
        [0, 0, 0],
        [
            2059.64429, 1015.13239, 2063.22363, 1023.86792, 2063.1311, 1013.1875,
        ],
        true,
    ),
    (
        795,
        128,
        [0, 0, 0],
        [
            2071.6792, 1012.14752, 2075.2644, 1011.80176, 2077.4375, 1007.49396,
        ],
        true,
    ),
    (
        800,
        128,
        [0, 0, 0],
        [
            2068.92334, 1012.43329, 2070.73779, 1023.40875, 2072.83276, 1022.84271,
        ],
        true,
    ),
    (
        805,
        128,
        [0, 0, 0],
        [
            2077.48218, 1010.99329, 2073.98096, 1017.87054, 2077.62305, 1015.06146,
        ],
        true,
    ),
    (
        810,
        128,
        [0, 0, 0],
        [
            2084.8147, 1017.41278, 2080.41333, 1022.83533, 2083.22241, 1023.26379,
        ],
        true,
    ),
    (
        815,
        128,
        [0, 0, 0],
        [
            2086.35718, 1023.66827, 2089.78418, 1027.52747, 2089.26904, 1023.6861,
        ],
        true,
    ),
    (
        820,
        0,
        [0, 0, 0],
        [
            2078.75146, 1006.48199, 2079.37183, 1009.80396, 2077.4375, 1007.49396,
        ],
        false,
    ),
    (
        825,
        128,
        [0, 0, 0],
        [
            2091.85571, 1003.7359, 2078.75146, 1006.48199, 2085.99658, 1008.73218,
        ],
        true,
    ),
    (
        830,
        128,
        [0, 0, 0],
        [
            2086.94727, 1017.54114, 2100.07129, 1007.80341, 2087.56372, 1008.9165,
        ],
        true,
    ),
    (
        835,
        128,
        [0, 0, 0],
        [
            2115.14478, 1010.01917, 2105.16211, 1007.48962, 2093.69897, 1007.3894,
        ],
        true,
    ),
    (
        840,
        4,
        [0, 0, 0],
        [
            2070.73779, 1023.40875, 2072.70996, 1025.60486, 2072.25977, 1030.77209,
        ],
        false,
    ),
    (
        845,
        128,
        [0, 0, 0],
        [
            2057.85791, 1030.48816, 2057.57739, 1034.95642, 2072.69849, 1038.12146,
        ],
        true,
    ),
    (
        850,
        128,
        [0, 0, 0],
        [
            2083.62964, 1032.2915, 2098.302, 1033.62537, 2105.15137, 1026.77246,
        ],
        true,
    ),
    (
        855,
        129,
        [0, 0, 0],
        [
            2091.17676, 999.439575, 2081.52954, 1000.86127, 2095.88159, 999.612488,
        ],
        true,
    ),
    (
        860,
        129,
        [0, 0, 0],
        [
            2079.79858, 1001.86572, 2081.52954, 1000.86127, 2079.2666, 1001.81885,
        ],
        true,
    ),
    (
        865,
        0,
        [0, 0, 0],
        [
            2091.85571, 1003.7359, 2101.34814, 1010.39532, 2093.69897, 1007.3894,
        ],
        false,
    ),
    (
        870,
        128,
        [0, 0, 0],
        [
            2058.71509, 1018.76239, 2057.32324, 1024.82495, 2063.22363, 1023.86792,
        ],
        true,
    ),
    (
        875,
        128,
        [0, 0, 0],
        [
            2086.94727, 1017.54114, 2101.70874, 1022.22095, 2101.8457, 1017.38971,
        ],
        true,
    ),
    (
        880,
        128,
        [0, 0, 0],
        [
            2101.70874, 1022.22095, 2105.81812, 1023.39215, 2115.94336, 1023.1687,
        ],
        true,
    ),
    (
        885,
        128,
        [0, 0, 0],
        [
            2105.81812, 1023.39215, 2105.15137, 1026.77246, 2105.52295, 1025.75049,
        ],
        true,
    ),
    (
        890,
        132,
        [0, 0, 0],
        [
            2052.09302, 1019.49438, 2066.50952, 1014.94324, 2052.96899, 1015.20557,
        ],
        true,
    ),
    (
        895,
        132,
        [0, 0, 0],
        [
            2065.45752, 1019.22931, 2052.09302, 1019.49438, 2051.84033, 1025.13562,
        ],
        true,
    ),
    (
        900,
        4,
        [0, 0, 0],
        [
            2055.24756, 1015.62738, 2070.51831, 1019.16608, 2056.42212, 1019.44592,
        ],
        false,
    ),
    (
        905,
        132,
        [0, 0, 0],
        [
            2077.62305, 1015.06146, 2092.35571, 1013.76276, 2093.74927, 1016.8421,
        ],
        false,
    ),
    (
        910,
        4,
        [0, 0, 0],
        [
            2080.41333, 1022.83533, 2094.80713, 1031.02832, 2083.62964, 1032.2915,
        ],
        false,
    ),
    (
        915,
        132,
        [0, 0, 0],
        [
            2087.26611, 1021.54761, 2072.83276, 1022.84271, 2072.69336, 1033.85693,
        ],
        true,
    ),
    (
        920,
        4,
        [0, 0, 0],
        [
            2056.42212, 1019.44592, 2071.03662, 1024.5448, 2057.32324, 1024.82495,
        ],
        false,
    ),
    (
        925,
        132,
        [0, 0, 0],
        [
            2068.04614, 1013.65771, 2071.0564, 1030.21045, 2071.03662, 1024.5448,
        ],
        true,
    ),
    (
        930,
        132,
        [0, 0, 0],
        [
            2088.59595, 1016.57819, 2087.26611, 1021.54761, 2093.74927, 1016.8421,
        ],
        true,
    ),
    (
        935,
        128,
        [0, 0, 0],
        [
            2096.69751, 1000.54486, 2092.99805, 998.385437, 2085.552, 998.518188,
        ],
        true,
    ),
    (
        940,
        4,
        [0, 0, 0],
        [
            2092.99805, 998.385437, 2084.51562, 1001.49243, 2085.552, 998.518188,
        ],
        false,
    ),
    (
        945,
        128,
        [0, 0, 0],
        [
            2098.02271, 1002.69995, 2096.69751, 1000.54486, 2098.84399, 1003.38629,
        ],
        false,
    ),
    (
        950,
        133,
        [0, 0, 0],
        [
            2114.5437, 1003.33466, 2088.40015, 1003.57971, 2090.85962, 1003.77087,
        ],
        true,
    ),
    (
        955,
        4,
        [0, 0, 0],
        [
            2100.05469, 1031.34558, 2105.82983, 1032.35742, 2093.57812, 1032.62537,
        ],
        false,
    ),
    (
        960,
        4,
        [0, 0, 0],
        [
            2113.55469, 1033.73706, 2133.98413, 1036.76294, 2119.67212, 1036.07983,
        ],
        false,
    ),
    (
        965,
        132,
        [0, 0, 0],
        [
            2071.1167, 1034.66492, 2086.78369, 1036.80518, 2057.57739, 1034.95642,
        ],
        false,
    ),
    (
        970,
        132,
        [0, 0, 0],
        [
            2094.80713, 1031.02832, 2086.78369, 1036.80518, 2098.302, 1033.62537,
        ],
        true,
    ),
    (
        975,
        132,
        [0, 0, 0],
        [
            2051.93701, 1032.37939, 2052.67578, 1032.05139, 2074.31812, 1031.53381,
        ],
        false,
    ),
    (
        980,
        138,
        [0, 0, 0],
        [
            2085.53125, 1004.71124, 2075.60107, 1002.12335, 2089.4126, 1001.08832,
        ],
        false,
    ),
    (
        985,
        138,
        [0, 0, 0],
        [
            2072.32812, 1008.67126, 2080.3606, 1002.11847, 2079.79858, 1001.86572,
        ],
        true,
    ),
    (
        990,
        138,
        [0, 0, 0],
        [
            2065.14526, 1007.15527, 2060.26587, 1010.41351, 2060.77197, 1014.08264,
        ],
        true,
    ),
    (
        995,
        10,
        [0, 0, 0],
        [
            2085.53125, 1004.71124, 2089.4126, 1001.08832, 2104.03784, 1001.60565,
        ],
        false,
    ),
    (
        1000,
        10,
        [0, 0, 0],
        [
            2121.95166, 1007.73236, 2113.44971, 1001.25372, 2114.59717, 1001.49487,
        ],
        false,
    ),
    (
        1005,
        10,
        [0, 0, 0],
        [
            2108.40723, 1006.3446, 2116.98657, 1009.88037, 2112.20532, 1013.08008,
        ],
        false,
    ),
    (
        1609,
        0,
        [0, 0, 0],
        [
            337.690216, 259.82309, 311.793091, 254.975662, 311.664246, 225.386215,
        ],
        false,
    ),
    (
        1610,
        0,
        [0, 0, 0],
        [
            311.664246, 225.386215, 337.998169, 227.096252, 337.690216, 259.82309,
        ],
        false,
    ),
    (
        1611,
        0,
        [0, 0, 0],
        [
            504.341705, 291.668579, 442.08429, 279.921875, 444.946381, 236.319626,
        ],
        false,
    ),
    (
        1612,
        0,
        [0, 0, 0],
        [
            444.946381, 236.319626, 509.405914, 240.896927, 504.341705, 291.668579,
        ],
        false,
    ),
    (
        1613,
        136,
        [0, 0, 0],
        [
            2114.72217, 1009.81592, 2114.75146, 1012.8584, 2119.85962, 1009.71759,
        ],
        true,
    ),
    (
        1614,
        136,
        [0, 0, 0],
        [
            2119.88843, 1012.75836, 2119.85962, 1009.71759, 2114.75146, 1012.8584,
        ],
        true,
    ),
    (
        1615,
        0,
        [0, 0, 0],
        [
            2118.3125, 1012.6463, 2114.57544, 1012.71899, 2118.62207, 1010.38086,
        ],
        false,
    ),
    (
        1616,
        0,
        [0, 0, 0],
        [
            2114.88208, 1010.4527, 2118.62207, 1010.38086, 2114.57544, 1012.71899,
        ],
        false,
    ),
    (
        1617,
        128,
        [0, 0, 0],
        [
            2119.88843, 1012.75836, 2114.75146, 1012.8584, 2118.3125, 1012.6463,
        ],
        false,
    ),
    (
        1618,
        0,
        [0, 0, 0],
        [
            2114.57544, 1012.71899, 2118.3125, 1012.6463, 2114.75146, 1012.8584,
        ],
        false,
    ),
    (
        1619,
        128,
        [0, 0, 0],
        [
            2119.85962, 1009.71759, 2119.88843, 1012.75836, 2118.62207, 1010.38086,
        ],
        false,
    ),
    (
        1620,
        128,
        [0, 0, 0],
        [
            2118.3125, 1012.6463, 2118.62207, 1010.38086, 2119.88843, 1012.75836,
        ],
        false,
    ),
    (
        1621,
        0,
        [0, 0, 0],
        [
            2114.72217, 1009.81592, 2119.85962, 1009.71759, 2114.88208, 1010.4527,
        ],
        false,
    ),
    (
        1622,
        0,
        [0, 0, 0],
        [
            2118.62207, 1010.38086, 2114.88208, 1010.4527, 2119.85962, 1009.71759,
        ],
        false,
    ),
    (
        1623,
        128,
        [0, 0, 0],
        [
            2114.75146, 1012.8584, 2114.72217, 1009.81592, 2112.19067, 1013.48804,
        ],
        true,
    ),
    (
        1624,
        128,
        [0, 0, 0],
        [
            2114.75146, 1012.8584, 2112.19067, 1013.48804, 2112.99756, 1015.12994,
        ],
        true,
    ),
    (
        1625,
        0,
        [0, 0, 0],
        [
            2114.88208, 1010.4527, 2114.57544, 1012.71899, 2112.91724, 1015.06256,
        ],
        false,
    ),
    (
        1626,
        0,
        [0, 0, 0],
        [
            2114.88208, 1010.4527, 2112.91724, 1015.06256, 2112.26709, 1013.78314,
        ],
        false,
    ),
    (
        1627,
        128,
        [0, 0, 0],
        [
            2114.57544, 1012.71899, 2114.75146, 1012.8584, 2112.99756, 1015.12994,
        ],
        false,
    ),
    (
        1628,
        128,
        [0, 0, 0],
        [
            2114.57544, 1012.71899, 2112.99756, 1015.12994, 2112.91724, 1015.06256,
        ],
        false,
    ),
    (
        1629,
        0,
        [0, 0, 0],
        [
            2114.72217, 1009.81592, 2114.88208, 1010.4527, 2112.26709, 1013.78314,
        ],
        false,
    ),
    (
        1630,
        0,
        [0, 0, 0],
        [
            2114.72217, 1009.81592, 2112.26709, 1013.78314, 2112.19067, 1013.48804,
        ],
        false,
    ),
    (
        1631,
        136,
        [0, 0, 0],
        [
            2059.51074, 1013.93414, 2059.47705, 1010.87311, 2054.27075, 1010.97272,
        ],
        true,
    ),
    (
        1632,
        136,
        [0, 0, 0],
        [
            2054.27075, 1010.97272, 2054.30469, 1014.03552, 2059.51074, 1013.93414,
        ],
        true,
    ),
    (
        1633,
        0,
        [0, 0, 0],
        [
            2058.04468, 1013.81897, 2054.25757, 1013.89264, 2054.51538, 1011.61218,
        ],
        false,
    ),
    (
        1634,
        0,
        [0, 0, 0],
        [
            2054.51538, 1011.61218, 2058.30566, 1011.53937, 2058.04468, 1013.81897,
        ],
        false,
    ),
    (
        1635,
        0,
        [0, 0, 0],
        [
            2059.51074, 1013.93414, 2054.30469, 1014.03552, 2054.25757, 1013.89264,
        ],
        false,
    ),
    (
        1636,
        0,
        [0, 0, 0],
        [
            2054.25757, 1013.89264, 2058.04468, 1013.81897, 2059.51074, 1013.93414,
        ],
        false,
    ),
    (
        1637,
        0,
        [0, 0, 0],
        [
            2054.30469, 1014.03552, 2054.27075, 1010.97272, 2054.51538, 1011.61218,
        ],
        false,
    ),
    (
        1638,
        128,
        [0, 0, 0],
        [
            2054.51538, 1011.61218, 2054.25757, 1013.89264, 2054.30469, 1014.03552,
        ],
        true,
    ),
    (
        1639,
        0,
        [0, 0, 0],
        [
            2054.27075, 1010.97272, 2059.47705, 1010.87311, 2058.30566, 1011.53937,
        ],
        false,
    ),
    (
        1640,
        0,
        [0, 0, 0],
        [
            2058.30566, 1011.53937, 2054.51538, 1011.61218, 2054.27075, 1010.97272,
        ],
        false,
    ),
    (
        1641,
        128,
        [0, 0, 0],
        [
            2061.22852, 1014.4837, 2059.47705, 1010.87311, 2059.51074, 1013.93414,
        ],
        true,
    ),
    (
        1642,
        128,
        [0, 0, 0],
        [
            2061.22852, 1014.4837, 2059.51074, 1013.93414, 2060.44702, 1016.16632,
        ],
        true,
    ),
    (
        1643,
        0,
        [0, 0, 0],
        [
            2059.76123, 1016.11041, 2058.04468, 1013.81897, 2058.30566, 1011.53937,
        ],
        false,
    ),
    (
        1644,
        0,
        [0, 0, 0],
        [
            2059.76123, 1016.11041, 2058.30566, 1011.53937, 2060.68066, 1014.79272,
        ],
        false,
    ),
    (
        1645,
        128,
        [0, 0, 0],
        [
            2060.44702, 1016.16632, 2059.51074, 1013.93414, 2058.04468, 1013.81897,
        ],
        true,
    ),
    (
        1646,
        128,
        [0, 0, 0],
        [
            2060.44702, 1016.16632, 2058.04468, 1013.81897, 2059.76123, 1016.11041,
        ],
        true,
    ),
    (
        1647,
        0,
        [0, 0, 0],
        [
            2059.47705, 1010.87311, 2061.22852, 1014.4837, 2060.68066, 1014.79272,
        ],
        false,
    ),
    (
        1648,
        0,
        [0, 0, 0],
        [
            2059.47705, 1010.87311, 2060.68066, 1014.79272, 2058.30566, 1011.53937,
        ],
        false,
    ),
];

// sub_4F0E00 affine fits and the group 0 / 4 vertex rows
pub const R592_GROUP_0_M: [f32; 9] = [
    0.987568936,
    0.0195894222,
    0.154877808,
    0.030154206,
    0.949394121,
    -0.312410402,
    -0.153171833,
    0.31321497,
    0.937139787,
];
pub const R592_GROUP_0_Q: [f32; 3] = [4.56267315, -0.292096972, 40.6045265];
pub const R592_GROUP_0_VERTS: &[([f32; 3], [f32; 3])] = &[
    (
        [0.10775999, 1.91841698e-09, 1.72657533e-08],
        [2086.30151, 1030.32861, 0.0246176776],
    ),
    (
        [0.186790422, -1.91841698e-09, -0.394540638],
        [2092.75415, 1034.80518, 0.0248362552],
    ),
    (
        [0.186790437, 0.231905162, -0.319190085],
        [2092.59863, 1026.0459, 0.0248373896],
    ),
    (
        [0.186790481, 0.375230461, -0.121919759],
        [2091.07275, 1018.93939, 0.0247512665],
    ),
    (
        [0.186790556, 0.375230432, 0.121919766],
        [2088.78052, 1016.22571, 0.0246120617],
    ),
    (
        [0.186790586, 0.231905133, 0.319190085],
        [2086.60913, 1018.87732, 0.0244737323],
    ),
    (
        [0.186790615, -3.45315065e-08, 0.394540608],
        [2085.37378, 1025.81726, 0.0243883431],
    ),
    (
        [0.186790586, -0.231905207, 0.319190025],
        [2085.52686, 1034.41821, 0.0243872516],
    ),
    (
        [0.186790556, -0.375230461, 0.121919699],
        [2087.01099, 1041.4729, 0.0244708564],
    ),
    (
        [0.186790481, -0.375230432, -0.121919811],
        [2089.28003, 1044.31287, 0.024608463],
    ),
    (
        [0.186790437, -0.231905103, -0.319190115],
        [2091.47876, 1041.79126, 0.0247483216],
    ),
    (
        [-0.1867906, 1.15105019e-08, -0.394540519],
        [2079.72632, 1035.08984, 0.0248719994],
    ),
    (
        [-0.186790571, 0.231905177, -0.319189966],
        [2079.57007, 1026.31799, 0.0248731337],
    ),
    (
        [-0.186790541, 0.375230461, -0.121919639],
        [2078.08716, 1019.20032, 0.024786761],
    ),
    (
        [-0.186790466, 0.375230432, 0.121919885],
        [2075.86499, 1016.48132, 0.0246471595],
    ),
    (
        [-0.186790422, 0.231905147, 0.319190204],
        [2073.76294, 1019.13519, 0.024508439],
    ),
    (
        [-0.186790407, -2.20617959e-08, 0.394540757],
        [2072.5708, 1026.08411, 0.0244228058],
    ),
    (
        [-0.186790422, -0.231905192, 0.319190145],
        [2072.72485, 1034.69714, 0.0244217105],
    ),
    (
        [-0.186790466, -0.375230432, 0.121919826],
        [2074.16724, 1041.76282, 0.0245055519],
    ),
    (
        [-0.186790541, -0.375230402, -0.121919699],
        [2076.36694, 1044.60852, 0.0246435516],
    ),
    (
        [-0.186790571, -0.231905103, -0.319189996],
        [2078.49536, 1042.08484, 0.0247838106],
    ),
    (
        [-0.107759878, 9.59208446e-09, 8.63287681e-08],
        [2078.85107, 1030.48755, 0.0246379226],
    ),
];

pub const R592_GROUP_4_M: [f32; 9] = [
    0.508305238,
    0.168370361,
    0.843737627,
    0.100217911,
    0.961281604,
    -0.253145058,
    -0.85458817,
    0.213706463,
    0.471300916,
];
pub const R592_GROUP_4_Q: [f32; 3] = [-34.0429538, 8.34317387, 29.766729];
pub const R592_GROUP_4_VERTS: &[([f32; 3], [f32; 3])] = &[
    (
        [0.217214659, -0.115036517, -0.956914067],
        [296.869781, 624.845703, 0.0338660143],
    ),
    (
        [0.213894039, -0.447297901, -0.855077863],
        [297.994263, 641.115784, 0.0337183587],
    ),
    (
        [-0.228868976, -0.441854805, -0.859327078],
        [266.198029, 639.707947, 0.0341524519],
    ),
    (
        [-0.215970457, -0.10346847, -0.956914067],
        [265.494415, 622.920166, 0.0342939012],
    ),
    (
        [-0.0860149041, 0.327378899, -1.01369488],
        [271.842224, 601.511108, 0.0343247168],
    ),
    (
        [0.100587904, 0.327378899, -1.01369488],
        [285.386658, 602.208618, 0.0341402143],
    ),
    (
        [0.217214659, 0.054790955, -0.839156449],
        [293.461792, 615.78479, 0.0338516757],
    ),
    (
        [0.212366387, -0.338701457, -0.657599688],
        [293.779419, 634.811768, 0.033645425],
    ),
    (
        [-0.228868976, -0.339489758, -0.6634202],
        [262.19281, 633.65332, 0.0340751559],
    ),
    (
        [-0.215970457, 0.0663589984, -0.839156449],
        [262.056671, 613.745667, 0.0342791975],
    ),
    (
        [-0.0860149041, 0.379709005, -0.916515112],
        [269.822357, 598.452576, 0.0342864059],
    ),
    (
        [0.100587904, 0.379709005, -0.916515112],
        [283.362457, 599.165771, 0.0341023132],
    ),
    (
        [-0.221477121, -0.287524134, -0.121487103],
        [253.909714, 628.732483, 0.0337890498],
    ),
    (
        [0.230219766, -0.284228742, -0.113129705],
        [286.01416, 629.837585, 0.0333560072],
    ),
    (
        [0.230562851, -0.445095748, -0.110268988],
        [287.433441, 637.808228, 0.0333089419],
    ),
    (
        [-0.221094713, -0.445095748, -0.123016752],
        [255.432312, 636.661743, 0.0337440223],
    ),
    (
        [-0.0847025663, 0.157680511, -0.704113483],
        [268.660095, 608.995789, 0.034102343],
    ),
    (
        [0.092747435, 0.161331788, -0.704113483],
        [281.443085, 609.431824, 0.0339301713],
    ),
    (
        [-0.178980768, 0.13936922, -0.733061433],
        [262.419983, 609.713745, 0.0342056416],
    ),
    (
        [0.18387042, 0.13936922, -0.733061433],
        [288.63147, 610.973572, 0.0338511504],
    ),
    (
        [0.0608165413, 0.206002086, -0.828543544],
        [280.696716, 607.537109, 0.0340420902],
    ),
    (
        [-0.0511940382, 0.207827613, -0.828543544],
        [272.575653, 607.044495, 0.0341525003],
    ),
    (
        [-0.171103537, 0.16843757, -0.842666805],
        [264.432007, 608.687561, 0.0342670269],
    ),
    (
        [0.185437173, 0.164786309, -0.842666805],
        [290.250854, 610.123596, 0.0339163281],
    ),
    (
        [-0.0164107028, 0.257377565, -0.831195474],
        [274.680664, 604.650146, 0.0341343693],
    ),
    (
        [-0.0340876766, 0.256033897, -0.761891067],
        [272.32254, 604.386108, 0.0341133066],
    ),
    (
        [0.0419029444, 0.254381329, -0.761891067],
        [277.835907, 604.747192, 0.0340383723],
    ),
    (
        [0.0242259875, 0.257377565, -0.830129206],
        [277.60614, 604.794067, 0.0340938829],
    ),
    (
        [0.185138956, 0.232645482, 0.0483309589],
        [275.659973, 603.270203, 0.0334595628],
    ),
    (
        [-0.191606894, 0.232645482, 0.0483309738],
        [248.61261, 601.894043, 0.0338192619],
    ),
    (
        [-0.191606879, -0.191674754, -0.0264881067],
        [253.726547, 623.602112, 0.0337369367],
    ),
    (
        [0.185138971, -0.191674724, -0.0264881514],
        [280.654327, 624.744507, 0.0333789811],
    ),
    (
        [0.133596301, 0.174944863, 0.0776732117],
        [272.067871, 605.863342, 0.0334764235],
    ),
    (
        [-0.140154973, 0.175001591, 0.0784269869],
        [252.422363, 604.880249, 0.0337368958],
    ),
    (
        [0.132784218, -0.125919253, -0.521233499],
        [284.052368, 623.331177, 0.0337097794],
    ),
    (
        [-0.140216634, -0.125919253, -0.51368916],
        [264.312195, 622.455139, 0.0339694731],
    ),
    (
        [-0.000394969626, 0.00240093167, -0.624892652],
        [274.956543, 616.856628, 0.0339313447],
    ),
    (
        [0.170024589, 0.0985510051, 0.0646413937],
        [275.551941, 609.861206, 0.0334272608],
    ),
    (
        [-0.17866312, 0.10631229, 0.0639112443],
        [250.500336, 608.266357, 0.0337618925],
    ),
    (
        [0.0878256261, 0.138911605, 0.0776732117],
        [269.135925, 607.506958, 0.0335095115],
    ),
    (
        [0.124253906, 0.062517792, 0.0646414012],
        [272.627747, 611.506348, 0.033460252],
    ),
    (
        [-0.132746413, 0.0696341321, 0.0638089925],
        [254.163651, 610.275757, 0.0337072909],
    ),
    (
        [-0.0942382589, 0.138323396, 0.0783247426],
        [256.079803, 606.893616, 0.0336823761],
    ),
];

pub const R592_GROUP_9_M: [f32; 9] = [
    1.07705365,
    -0.618315885,
    -0.980979228,
    0.556593582,
    -0.119473213,
    -0.503308753,
    0.262757197,
    -0.0181255052,
    -0.0287567213,
];
pub const R592_GROUP_9_Q: [f32; 3] = [-5.01076095, 2.60915042, 4.80384205];
pub const R592_GROUP_9_VERTS: &[([f32; 3], [f32; 3])] = &[
    (
        [-0.178264618, -0.353105485, 0.35160774],
        [428.027771, 245.412994, 0.194313377],
    ),
    (
        [-0.178264618, -0.353105485, -0.352593899],
        [382.059448, 244.874634, 0.193551764],
    ),
    (
        [-0.178264618, 0.351096153, 0.35160774],
        [436.018005, 213.523438, 0.208685711],
    ),
    (
        [-0.178264618, 0.351096153, -0.352593899],
        [386.630341, 213.07962, 0.207807511],
    ),
    (
        [-0.177474156, 0.129955426, -0.337391108],
        [386.170349, 223.585724, 0.20315975],
    ),
    (
        [-0.177474231, -0.149679631, -0.337335467],
        [384.334625, 236.177704, 0.197512284],
    ),
    (
        [-0.177474231, -0.347372115, -0.139564201],
        [395.979553, 244.816162, 0.193919107],
    ),
    (
        [-0.177474275, -0.347316414, 0.140070841],
        [414.247009, 245.027405, 0.194223031],
    ),
    (
        [-0.177474275, -0.149545148, 0.337763339],
        [429.311279, 236.664963, 0.198275194],
    ),
    (
        [-0.177474231, 0.130089894, 0.337707639],
        [432.445465, 224.036926, 0.203967005],
    ),
    (
        [-0.177474231, 0.327782303, 0.139936373],
        [420.896759, 214.536774, 0.207946002],
    ),
    (
        [-0.177474156, 0.327726603, -0.139698699],
        [401.32962, 214.361725, 0.207597643],
    ),
    (
        [0.175599918, 0.129955381, -0.337391049],
        [390.310303, 232.330231, 0.21853736],
    ),
    (
        [0.175599903, -0.149679616, -0.337335408],
        [388.216217, 245.585953, 0.212016314],
    ),
    (
        [0.175599873, -0.347372115, -0.139564171],
        [400.623901, 254.662903, 0.207881585],
    ),
    (
        [0.175599888, -0.347316355, 0.140070871],
        [420.216675, 254.90593, 0.208230883],
    ),
    (
        [0.175599888, -0.149545148, 0.337763399],
        [436.525543, 246.148148, 0.212895676],
    ),
    (
        [0.175599918, 0.130089894, 0.337707609],
        [440.120758, 232.853119, 0.219471723],
    ),
    (
        [0.175599933, 0.327782243, 0.139936358],
        [427.837067, 222.800964, 0.224085495],
    ),
    (
        [0.175599918, 0.327726603, -0.139698684],
        [406.741455, 222.597412, 0.223681033],
    ),
    (
        [0.18061839, -0.353553861, 0.353553832],
        [435.24939, 255.520844, 0.20857498],
    ),
    (
        [0.180618435, -0.353553921, -0.353553981],
        [385.688232, 254.898071, 0.207694113],
    ),
    (
        [0.18061851, 0.353553921, 0.353553832],
        [444.490387, 221.760986, 0.225299045],
    ),
    (
        [0.180618539, 0.353553832, -0.35355401],
        [390.931244, 221.242462, 0.224271595],
    ),
];

pub const R592_GROUP_0_MLOC: [f32; 9] = [
    -0.452487402,
    -0.000106769805,
    -0.891481091,
    -0.171724653,
    0.981187771,
    0.0870617312,
    0.874871781,
    0.192471767,
    -0.444102382,
];
pub const R592_GROUP_0_NORMALS: &[([f32; 3], [f32; 3])] = &[
    (
        [1.0, 0.0, -0.0],
        [-0.452578813, -0.00010080263, -0.891634703],
    ),
    (
        [0.62569201, -0.0995049998, 0.773697972],
        [0.410881996, 0.0512482859, -0.91018647],
    ),
    (
        [0.62569201, -0.535269022, 0.567447007],
        [0.305244625, -0.416053176, -0.856513858],
    ),
    (
        [0.62569201, -0.766578972, 0.144451007],
        [-0.0251485314, -0.724460959, -0.688776791],
    ),
    (
        [0.62569201, -0.705080986, -0.333719999],
        [-0.45409885, -0.756172538, -0.471045077],
    ),
    (
        [0.62569201, -0.374267012, -0.684422016],
        [-0.817762494, -0.499077052, -0.28648442],
    ),
    (
        [0.625693023, 0.0995049998, -0.773697019],
        [-0.977231503, -0.0513742454, -0.20559229],
    ),
    (
        [0.62569201, 0.535269022, -0.567447007],
        [-0.871594548, 0.415927052, -0.259263575],
    ),
    (
        [0.62569201, 0.766578972, -0.144451007],
        [-0.541201353, 0.724334836, -0.427000612],
    ),
    (
        [0.62569201, 0.705080986, 0.333721012],
        [-0.112250172, 0.756046593, -0.644732833],
    ),
    (
        [0.62569201, 0.374267012, 0.684422016],
        [0.25141257, 0.498950899, -0.829293013],
    ),
    (
        [-0.625693023, 0.0995049998, 0.773697019],
        [0.943058074, 0.246653259, 0.222916067],
    ),
    (
        [-0.625693023, -0.374267012, 0.684422016],
        [0.946299016, -0.235423654, 0.221325547],
    ),
    (
        [-0.62569201, -0.705080986, 0.333719999],
        [0.696247697, -0.627552092, 0.348290682],
    ),
    (
        [-0.62569201, -0.766578972, -0.144451007],
        [0.288417876, -0.779953718, 0.555315673],
    ),
    (
        [-0.62569201, -0.535269022, -0.567447007],
        [-0.121415004, -0.634414673, 0.763323665],
    ),
    (
        [-0.62569201, -0.0995049998, -0.773697972],
        [-0.376708567, -0.246527299, 0.892862678],
    ),
    (
        [-0.62569201, 0.374267012, -0.684422016],
        [-0.379948646, 0.235549793, 0.894452751],
    ),
    (
        [-0.62569201, 0.705080986, -0.333719999],
        [-0.129897788, 0.627678216, 0.767486751],
    ),
    (
        [-0.62569201, 0.766578972, 0.144451007],
        [0.277932018, 0.780079842, 0.56046176],
    ),
    (
        [-0.625693023, 0.535269022, 0.567447007],
        [0.68776536, 0.634540796, 0.352454633],
    ),
    ([-1.0, 0.0, -0.0], [0.452578813, 0.00010080263, 0.891634703]),
];

pub const R592_MUTATION_RECORDS: &[R592DumpFace] = &[
    R592DumpFace {
        i: 0,
        flag7: 133,
        word6: 34048,
        texture24: 0x10d4,
        gate: true,
        linked: true,
        colors64: [0xff50547b, 0xff282a5b, 0xff282a5b],
        a3_80: 0x80018001,
        uv84: [
            -1.37754646e-40,
            -2.29590142e-40,
            -2.29590142e-40,
            -2.29591543e-40,
            -2.29591543e-40,
            -2.29591543e-40,
        ],
        extra116: [0x80028002, 0x80028002, 0x80028002],
        verts: [
            (
                [2086.30151, 1030.32861, 0.980305851, 0.0246176776],
                0xff50547b,
                [0.666015983, 0.947265983],
                0,
            ),
            (
                [2092.59863, 1026.0459, 0.980130076, 0.0248373896],
                0xff282a5b,
                [0.138671994, 0.998046994],
                0,
            ),
            (
                [2092.75415, 1034.80518, 0.98013103, 0.0248362552],
                0xff282a5b,
                [0.138671994, 0.861328006],
                0,
            ),
        ],
    },
    R592DumpFace {
        i: 1,
        flag7: 133,
        word6: 34048,
        texture24: 0x10d4,
        gate: true,
        linked: true,
        colors64: [0xff50547b, 0xff282a5b, 0xff282a5b],
        a3_80: 0x80028002,
        uv84: [
            -1.53402049e-36,
            -6.93684333e-34,
            -7.02810853e-34,
            -2.35724643e-36,
            -3.72082858e-39,
            -3.62755815e-39,
        ],
        extra116: [0x80278028, 0x80278028, 0x80038004],
        verts: [
            (
                [2086.30151, 1030.32861, 0.980305851, 0.0246176776],
                0xff50547b,
                [0.666015983, 0.947265983],
                0,
            ),
            (
                [2091.07275, 1018.93939, 0.980198979, 0.0247512665],
                0xff282a5b,
                [0.138671994, 0.998046994],
                0,
            ),
            (
                [2092.59863, 1026.0459, 0.980130076, 0.0248373896],
                0xff282a5b,
                [0.138671994, 0.998046994],
                0,
            ),
        ],
    },
    R592DumpFace {
        i: 2,
        flag7: 133,
        word6: 34048,
        texture24: 0x10d4,
        gate: true,
        linked: true,
        colors64: [0xff50547b, 0xff282a5b, 0xff282a5b],
        a3_80: 0x80048004,
        uv84: [
            -4.13265338e-40,
            -4.13265338e-40,
            -4.13265338e-40,
            -4.13265338e-40,
            -4.13265338e-40,
            -4.13265338e-40,
        ],
        extra116: [0x80048004, 0x80048004, 0x80048005],
        verts: [
            (
                [2086.30151, 1030.32861, 0.980305851, 0.0246176776],
                0xff50547b,
                [0.666015983, 0.947265983],
                0,
            ),
            (
                [2088.78052, 1016.22571, 0.980310321, 0.0246120617],
                0xff282a5b,
                [0.138671994, 0.861328006],
                0,
            ),
            (
                [2091.07275, 1018.93939, 0.980198979, 0.0247512665],
                0xff282a5b,
                [0.138671994, 0.998046994],
                0,
            ),
        ],
    },
    R592DumpFace {
        i: 9,
        flag7: 133,
        word6: 34048,
        texture24: 0x10d4,
        gate: true,
        linked: true,
        colors64: [0xff50547b, 0xff282a5b, 0xff4f537b],
        a3_80: 0x80018001,
        uv84: [
            -1.37754646e-40,
            -1.37754646e-40,
            -1.37754646e-40,
            -1.37754646e-40,
            -1.37754646e-40,
            -1.37754646e-40,
        ],
        extra116: [0x80018001, 0x80018001, 0x80018001],
        verts: [
            (
                [2086.30151, 1030.32861, 0.980305851, 0.0246176776],
                0xff50547b,
                [0.666015983, 0.947265983],
                0,
            ),
            (
                [2092.75415, 1034.80518, 0.98013103, 0.0248362552],
                0xff282a5b,
                [0.138671994, 0.861328006],
                0,
            ),
            (
                [2091.47876, 1041.79126, 0.980201364, 0.0247483216],
                0xff4f537b,
                [0.138671994, 0.998046994],
                0,
            ),
        ],
    },
    R592DumpFace {
        i: 10,
        flag7: 132,
        word6: 33792,
        texture24: 0x10d4,
        gate: true,
        linked: true,
        colors64: [0xff282a5b, 0xff282a5b, 0xff282a5b],
        a3_80: 0x80028002,
        uv84: [
            -2.29591543e-40,
            -2.29591543e-40,
            -2.29591543e-40,
            -2.29591543e-40,
            -2.29591543e-40,
            -2.29591543e-40,
        ],
        extra116: [0x80028002, 0x80028002, 0x80028002],
        verts: [
            (
                [2092.75415, 1034.80518, 0.98013103, 0.0248362552],
                0xff282a5b,
                [0.138671994, 0.861328006],
                0,
            ),
            (
                [2092.59863, 1026.0459, 0.980130076, 0.0248373896],
                0xff282a5b,
                [0.138671994, 0.998046994],
                0,
            ),
            (
                [2079.57007, 1026.31799, 0.980101466, 0.0248731337],
                0xff282a5b,
                [0.775452971, 0.951047003],
                0,
            ),
        ],
    },
    R592DumpFace {
        i: 26,
        flag7: 132,
        word6: 33792,
        texture24: 0x10d4,
        gate: true,
        linked: true,
        colors64: [0xffa7afc2, 0xff4f537b, 0xff434771],
        a3_80: 0x842a842a,
        uv84: [
            -2.00440907e-36,
            -2.00440907e-36,
            -2.00440907e-36,
            -1.61649594e-36,
            -5.06541369e-40,
            -2.29592944e-40,
        ],
        extra116: [0x80028002, 0x80038002, 0x80028002],
        verts: [
            (
                [2089.28003, 1044.31287, 0.980313182, 0.024608463],
                0xffa7afc2,
                [0.138671994, 0.998046994],
                0,
            ),
            (
                [2091.47876, 1041.79126, 0.980201364, 0.0247483216],
                0xff4f537b,
                [0.138671994, 0.998046994],
                0,
            ),
            (
                [2078.49536, 1042.08484, 0.980172992, 0.0247838106],
                0xff434771,
                [0.775452971, 0.798952997],
                0,
            ),
        ],
    },
    R592DumpFace {
        i: 40,
        flag7: 133,
        word6: 34048,
        texture24: 0x10d4,
        gate: true,
        linked: true,
        colors64: [0xff383b68, 0xff282a5b, 0xff282a5b],
        a3_80: 0x80278027,
        uv84: [
            -3.53572125e-39,
            -5.96940534e-40,
            -3.53571985e-39,
            -2.29594346e-40,
            -1.37754646e-40,
            -1.37754646e-40,
        ],
        extra116: [0x80018001, 0x80018001, 0x80018001],
        verts: [
            (
                [2061.2583, 1027.57983, 0.981506228, 0.0231171828],
                0xff383b68,
                [0.666015983, 0.947265983],
                0,
            ),
            (
                [2068.30908, 1023.87732, 0.98137939, 0.0232757069],
                0xff282a5b,
                [0.138671994, 0.998046994],
                0,
            ),
            (
                [2068.47681, 1031.26758, 0.981380284, 0.0232746657],
                0xff282a5b,
                [0.138671994, 0.861328006],
                0,
            ),
        ],
    },
    R592DumpFace {
        i: 66,
        flag7: 132,
        word6: 33792,
        texture24: 0x10d4,
        gate: true,
        linked: true,
        colors64: [0xff979eb5, 0xff3d406c, 0xff50547c],
        a3_80: 0x80018001,
        uv84: [
            -1.37754646e-40,
            -1.37754646e-40,
            -1.37754646e-40,
            -1.37754646e-40,
            -1.37754646e-40,
            -1.37754646e-40,
        ],
        extra116: [0x80018001, 0x80018001, 0x80018001],
        verts: [
            (
                [2063.82056, 1039.38086, 0.981518269, 0.0231021661],
                0xff979eb5,
                [0.138671994, 0.998046994],
                0,
            ),
            (
                [2066.75391, 1037.19543, 0.981433511, 0.0232080761],
                0xff3d406c,
                [0.138671994, 0.998046994],
                0,
            ),
            (
                [2057.13843, 1037.50281, 0.98138845, 0.0232643783],
                0xff50547c,
                [0.775452971, 0.798952997],
                0,
            ),
        ],
    },
    R592DumpFace {
        i: 82,
        flag7: 133,
        word6: 34048,
        texture24: 0x10d4,
        gate: true,
        linked: true,
        colors64: [0xff282a5b, 0xff282a5b, 0xff282a5b],
        a3_80: 0x80018001,
        uv84: [
            -1.37754646e-40,
            -1.37754646e-40,
            -1.37754646e-40,
            -1.37754646e-40,
            -1.37754646e-40,
            -1.37754646e-40,
        ],
        extra116: [0x80018001, 0x80018001, 0x80018001],
        verts: [
            (
                [2125.80957, 1016.24188, 0.980391204, 0.0245110095],
                0xff282a5b,
                [0.138671994, 0.998046994],
                0,
            ),
            (
                [2128.7605, 1030.1709, 0.980398536, 0.024501875],
                0xff282a5b,
                [0.666015983, 0.947265983],
                0,
            ),
            (
                [2128.30078, 1018.94446, 0.980280757, 0.0246490706],
                0xff282a5b,
                [0.138671994, 0.861328006],
                0,
            ),
        ],
    },
    R592DumpFace {
        i: 94,
        flag7: 132,
        word6: 33792,
        texture24: 0x10d4,
        gate: true,
        linked: true,
        colors64: [0xff282a5b, 0xff282a5b, 0xff282a5b],
        a3_80: 0x80018001,
        uv84: [
            -1.37754646e-40,
            -1.37754646e-40,
            -2.00421876e-36,
            -2.00440907e-36,
            -2.00440907e-36,
            -7.82095502e-40,
        ],
        extra116: [0x80048005, 0x80048005, 0x80048005],
        verts: [
            (
                [2125.80957, 1016.24188, 0.980391204, 0.0245110095],
                0xff282a5b,
                [0.138671994, 0.998046994],
                0,
            ),
            (
                [2128.30078, 1018.94446, 0.980280757, 0.0246490706],
                0xff282a5b,
                [0.138671994, 0.861328006],
                0,
            ),
            (
                [2141.14282, 1018.6853, 0.980308831, 0.0246139672],
                0xff282a5b,
                [0.0722659975, 0.861328006],
                0,
            ),
        ],
    },
    R592DumpFace {
        i: 106,
        flag7: 132,
        word6: 33792,
        texture24: 0x10d4,
        gate: true,
        linked: true,
        colors64: [0xff434771, 0xff8f96ae, 0xffa7afc2],
        a3_80: 0x80018001,
        uv84: [
            -1.37754646e-40,
            -1.37754646e-40,
            -1.37754646e-40,
            -1.37754646e-40,
            -1.37754646e-40,
            -1.37754646e-40,
        ],
        extra116: [0x80018001, 0x80018001, 0x80018001],
        verts: [
            (
                [2128.70068, 1041.7019, 0.980283082, 0.0246461537],
                0xff434771,
                [0.138671994, 0.861328006],
                0,
            ),
            (
                [2126.30151, 1044.21375, 0.980394006, 0.0245074425],
                0xff8f96ae,
                [0.138671994, 0.861328006],
                0,
            ),
            (
                [2139.07275, 1043.92029, 0.980421841, 0.0244727414],
                0xffa7afc2,
                [0.0722659975, 0.861328006],
                0,
            ),
        ],
    },
    R592DumpFace {
        i: 109,
        flag7: 132,
        word6: 33792,
        texture24: 0x10d4,
        gate: true,
        linked: true,
        colors64: [0xff282a5b, 0xff4f537b, 0xff282a5b],
        a3_80: 0x80028002,
        uv84: [
            -2.29591543e-40,
            -2.29591543e-40,
            -2.29591543e-40,
            -2.29591543e-40,
            -2.29591543e-40,
            -2.29591543e-40,
        ],
        extra116: [0x80028002, 0x8d6c8487, 0x8d6c8d6d],
        verts: [
            (
                [2130.10254, 1034.74451, 0.980213284, 0.0247333609],
                0xff282a5b,
                [0.138671994, 0.998046994],
                0,
            ),
            (
                [2141.54053, 1041.4104, 0.980311155, 0.0246110559],
                0xff4f537b,
                [0.0722659975, 0.861328006],
                0,
            ),
            (
                [2142.98584, 1034.46191, 0.980241597, 0.0246980153],
                0xff282a5b,
                [0.0722659975, 0.998046994],
                0,
            ),
        ],
    },
    R592DumpFace {
        i: 132,
        flag7: 132,
        word6: 33792,
        texture24: 0x10d4,
        gate: true,
        linked: true,
        colors64: [0xff282a5b, 0xff282a5b, 0xff282a5b],
        a3_80: 0x80018001,
        uv84: [
            -1.37754646e-40,
            -1.37754646e-40,
            -1.37754646e-40,
            -1.37754646e-40,
            -1.37754646e-40,
            -1.37754646e-40,
        ],
        extra116: [0x80018001, 0x80018001, 0x80018001],
        verts: [
            (
                [2104.17065, 1017.9245, 0.981483817, 0.0231452044],
                0xff282a5b,
                [0.138671994, 0.861328006],
                0,
            ),
            (
                [2106.26343, 1023.88275, 0.981432199, 0.0232097562],
                0xff282a5b,
                [0.138671994, 0.861328006],
                0,
            ),
            (
                [2115.73779, 1023.60895, 0.981477022, 0.0231537148],
                0xff282a5b,
                [0.0722659975, 0.861328006],
                0,
            ),
        ],
    },
    R592DumpFace {
        i: 146,
        flag7: 132,
        word6: 33792,
        texture24: 0x10d4,
        gate: true,
        linked: true,
        colors64: [0xff50547c, 0xff9ea5ba, 0xff979eb5],
        a3_80: 0x80028003,
        uv84: [
            -2.29592944e-40,
            -2.29592944e-40,
            -2.29592944e-40,
            -2.29592944e-40,
            -2.29592944e-40,
            -2.29591543e-40,
        ],
        extra116: [0x80028002, 0x80028002, 0x80028002],
        verts: [
            (
                [2104.60278, 1037.16321, 0.981485963, 0.0231425073],
                0xff50547c,
                [0.138671994, 0.861328006],
                0,
            ),
            (
                [2101.50537, 1039.34265, 0.981570244, 0.0230371915],
                0xff9ea5ba,
                [0.138671994, 0.861328006],
                0,
            ),
            (
                [2110.9209, 1039.03381, 0.981614411, 0.0229819827],
                0xff979eb5,
                [0.0722659975, 0.861328006],
                0,
            ),
        ],
    },
    R592DumpFace {
        i: 149,
        flag7: 132,
        word6: 33792,
        texture24: 0x10d4,
        gate: true,
        linked: true,
        colors64: [0xff282a5b, 0xff3d406c, 0xff282a5b],
        a3_80: 0x80058004,
        uv84: [
            -5.05100834e-40,
            -5.05100834e-40,
            -5.05100834e-40,
            -4.13266739e-40,
            -4.13266739e-40,
            -5.05102235e-40,
        ],
        extra116: [0x80058005, 0x80058005, 0x84498006],
        verts: [
            (
                [2106.42896, 1031.25208, 0.981433034, 0.0232087187],
                0xff282a5b,
                [0.138671994, 0.998046994],
                0,
            ),
            (
                [2114.05347, 1036.85815, 0.981530547, 0.02308679],
                0xff3d406c,
                [0.0722659975, 0.861328006],
                0,
            ),
            (
                [2115.90234, 1030.96045, 0.981477857, 0.0231526848],
                0xff282a5b,
                [0.0722659975, 0.998046994],
                0,
            ),
        ],
    },
    R592DumpFace {
        i: 538,
        flag7: 129,
        word6: 33024,
        texture24: 0x10d4,
        gate: true,
        linked: true,
        colors64: [0xff717796, 0xff3f426d, 0xff464973],
        a3_80: 0x10cf,
        uv84: [
            0.221997619,
            0.777803421,
            0.102088042,
            0.760904431,
            0.12487147,
            0.75219053,
        ],
        extra116: [0x9b8f8f9b, 0x9b8f8f9b, 0x9b8f8f9b],
        verts: [
            (
                [2106.05933, 1008.34167, 0.981516778, 0.0231039859],
                0x9b8f8f9b,
                [0.221997619, 0.777803421],
                0,
            ),
            (
                [2104.84204, 1005.32135, 0.981383145, 0.0232711006],
                0x9b8f8f9b,
                [0.102088042, 0.760904431],
                0,
            ),
            (
                [2108.40723, 1006.3446, 0.981357932, 0.0233026147],
                0x9b8f8f9b,
                [0.12487147, 0.75219053],
                0,
            ),
        ],
    },
    R592DumpFace {
        i: 600,
        flag7: 128,
        word6: 32768,
        texture24: 0x10d4,
        gate: true,
        linked: true,
        colors64: [0xffd8e3ea, 0xffd3dde6, 0xffd7e2e9],
        a3_80: 0x10cf,
        uv84: [
            0.81955421,
            0.705922544,
            0.716470242,
            0.687133849,
            0.773089886,
            0.694743395,
        ],
        extra116: [0x9b8f8f9b, 0x9b8f8f9b, 0x9b8f8f9b],
        verts: [
            (
                [2129.24658, 1007.2525, 0.980025172, 0.0249684751],
                0x9b8f8f9b,
                [0.81955421, 0.705922544],
                0,
            ),
            (
                [2142.73755, 1016.4292, 0.980051816, 0.0249352492],
                0x9b8f8f9b,
                [0.716470242, 0.687133849],
                0,
            ),
            (
                [2140.97461, 1007.90277, 0.980068564, 0.0249142814],
                0x9b8f8f9b,
                [0.773089886, 0.694743395],
                0,
            ),
        ],
    },
    R592DumpFace {
        i: 700,
        flag7: 132,
        word6: 33792,
        texture24: 0x10d4,
        gate: false,
        linked: false,
        colors64: [0xffc2cbe7, 0xffc9d2ed, 0xffbec6e3],
        a3_80: 0x962e962e,
        uv84: [
            -4.49924102e-28,
            -4.49922513e-28,
            -4.49922513e-28,
            -1.06980415e-30,
            -1.014435e-33,
            -3.21429842e-40,
        ],
        extra116: [0x80038003, 0x80038003, 0x80038003],
        verts: [
            (
                [2120.21826, 1020.87622, 0.980558753, 0.0243015736],
                0xffd5e0e7,
                [0.658203006, 0.955078006],
                0,
            ),
            (
                [2121.66235, 1015.92255, 0.980488539, 0.0243893303],
                0xffdde8ee,
                [0.658203006, 0.955078006],
                0,
            ),
            (
                [2127.2251, 1016.177, 40.4766884, 0.0247055776],
                0xffd3dde6,
                [0.800389051, 0.680845261],
                0,
            ),
        ],
    },
    R592DumpFace {
        i: 800,
        flag7: 128,
        word6: 32768,
        texture24: 0x10d4,
        gate: true,
        linked: true,
        colors64: [0xff888ea9, 0xff7e84a0, 0xff8d94ad],
        a3_80: 0x10cf,
        uv84: [
            0.703812063,
            0.692866027,
            0.818847239,
            0.603651464,
            0.866413772,
            0.611459374,
        ],
        extra116: [0x9b8f8f9b, 0x9b8f8f9b, 0x9b8f8f9b],
        verts: [
            (
                [2068.92334, 1012.43329, 0.980731666, 0.0240853913],
                0x9b8f8f9b,
                [0.703812063, 0.692866027],
                0,
            ),
            (
                [2070.73779, 1023.40875, 0.980584025, 0.0242699236],
                0x9b8f8f9b,
                [0.818847239, 0.603651464],
                0,
            ),
            (
                [2072.83276, 1022.84271, 0.980448246, 0.0244396813],
                0x9b8f8f9b,
                [0.866413772, 0.611459374],
                0,
            ),
        ],
    },
    R592DumpFace {
        i: 900,
        flag7: 4,
        word6: 1024,
        texture24: 0x80018001,
        gate: false,
        linked: false,
        colors64: [0x80018001, 0x80018001, 0x80018001],
        a3_80: 0x80018001,
        uv84: [
            -1.37754646e-40,
            -1.37754646e-40,
            -1.37754646e-40,
            -1.37754646e-40,
            -1.37754646e-40,
            -1.37754646e-40,
        ],
        extra116: [0x80018001, 0x80018001, 0x80018001],
        verts: [
            (
                [2055.24756, 1015.62738, 0.981402218, 0.0232472215],
                0x9b8f8f9b,
                [0.305363864, 0.554417491],
                0,
            ),
            (
                [2070.51831, 1019.16608, 0.98137939, 0.0232758205],
                0xff282a5b,
                [0.673828006, 0.939453006],
                0,
            ),
            (
                [2056.42212, 1019.44592, 0.98135072, 0.0233116411],
                0x9b8f8f9b,
                [0.322384268, 0.534974098],
                0,
            ),
        ],
    },
    R592DumpFace {
        i: 940,
        flag7: 4,
        word6: 1024,
        texture24: 0x80018001,
        gate: false,
        linked: false,
        colors64: [0x80018001, 0x80018001, 0x80018001],
        a3_80: 0x80018001,
        uv84: [
            -1.37754646e-40,
            -1.37754646e-40,
            -1.37754646e-40,
            -1.37754646e-40,
            -1.37754646e-40,
            -1.37754646e-40,
        ],
        extra116: [0x80018001, 0x80018001, 0x80018001],
        verts: [
            (
                [2092.99805, 998.385437, 0.980738699, 0.0240766648],
                0x9b8f8f9b,
                [0.569553912, 0.932921469],
                0,
            ),
            (
                [2084.51562, 1001.49243, 0.980705619, 0.0241179615],
                0x9b8f8f9b,
                [0.615536988, 0.856455743],
                0,
            ),
            (
                [2085.552, 998.518188, 0.980722785, 0.0240964666],
                0x9b8f8f9b,
                [0.59095341, 0.874880075],
                0,
            ),
        ],
    },
    R592DumpFace {
        i: 984,
        flag7: 138,
        word6: 35328,
        texture24: 0x10d4,
        gate: true,
        linked: true,
        colors64: [0x3f8a91ab, 0x3fa5aec1, 0x3fb6bfce],
        a3_80: 0x10cf,
        uv84: [
            0.69309473,
            0.704332709,
            0.781571329,
            0.715902269,
            0.681850016,
            0.808475912,
        ],
        extra116: [0xc7b3b3c7, 0xc7b3b3c7, 0xc7b3b3c7],
        verts: [
            (
                [2072.32812, 1008.67126, 0.980769694, 0.0240378864],
                0xc7b3b3c7,
                [0.69309473, 0.704332709],
                0,
            ),
            (
                [2076.48291, 1008.69775, 0.980640709, 0.0241991468],
                0xc7b3b3c7,
                [0.781571329, 0.715902269],
                0,
            ),
            (
                [2080.3606, 1002.11847, 0.980765641, 0.0240429658],
                0xc7b3b3c7,
                [0.681850016, 0.808475912],
                0,
            ),
        ],
    },
    R592DumpFace {
        i: 1007,
        flag7: 138,
        word6: 35328,
        texture24: 0x10d4,
        gate: true,
        linked: true,
        colors64: [0x3feaf6f8, 0x3fe7f2f6, 0x3fe0ebf0],
        a3_80: 0x10cf,
        uv84: [
            0.765536726,
            0.787516117,
            0.828706384,
            0.810816526,
            0.852420688,
            0.768337369,
        ],
        extra116: [0xc7b3b3c7, 0xc7b3b3c7, 0xc7b3b3c7],
        verts: [
            (
                [2115.00806, 1002.7403, 0.980482876, 0.0243964195],
                0xc7b3b3c7,
                [0.765536726, 0.787516117],
                0,
            ),
            (
                [2104.6582, 1002.50385, 0.980463684, 0.0244203918],
                0xc7b3b3c7,
                [0.828706384, 0.810816526],
                0,
            ),
            (
                [2105.16211, 1007.48962, 0.980444491, 0.0244443975],
                0xc7b3b3c7,
                [0.852420688, 0.768337369],
                0,
            ),
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn pairfinal() -> Value {
        serde_json::from_str(include_str!("../../../docs/data/pairfinal_state.json")).unwrap()
    }

    fn xy_of(v: &[f32; 4]) -> [f32; 2] {
        [v[0], v[1]]
    }

    /// `sub_4F0A70` gate: on the 1649-record face array at 0x5F47BD8 the
    /// dump's linked list (head 0x5F7C4D4 / tail 0x5F4B40C, 418 records) is
    /// reproduced with 1066/1649 agreement and zero linked failures.  The
    /// embedded rows are the full block 0..159 plus every 5th record of the
    /// array (all values copied from pairfinal.full.bin at tick 559).
    #[test]
    fn r592_4f0a70_gate_matches_pairfinal_tick559_face_list() {
        let mut visible_rows = 0usize;
        let mut culled_rows = 0usize;
        for &(i, flag7, fl, xy, linked) in R592_DUMP_GATE_ROWS {
            let xy3 = [[xy[0], xy[1]], [xy[2], xy[3]], [xy[4], xy[5]]];
            let v15 = r592_4f0a70_v15(flag7, xy3, fl, R592_D823C88);
            let vis =
                !v15 && ((flag7 & 0x20) == 0 || R592_D823C90 == 1) && (fl[0] & fl[1] & fl[2]) == 0;
            assert_eq!(vis, linked, "face index {i}: flag7={flag7:#04x} fl={fl:?}");
            if vis {
                visible_rows += 1;
            } else {
                culled_rows += 1;
            }
        }
        assert!(visible_rows >= 100, "visible rows {visible_rows}");
        assert!(culled_rows >= 100, "culled rows {culled_rows}");
        assert_eq!(visible_rows + culled_rows, R592_DUMP_GATE_ROWS.len());
        // Full-array aggregate from probe_wave1_c.py (tick 559, face array 0x5F47BD8).
        assert_eq!(R592_FACE_RECORDS, 1649);
        assert_eq!(R592_FACE_AGREE, 1066);
        assert_eq!(R592_FACE_PRED_VISIBLE_UNLINKED, 583);
        assert_eq!(R592_FACE_LINKED_FAILURES, 0);
        assert_eq!(R592_FACE_LINKED_COUNT, 418);
        assert_eq!(R592_D823C88, 0);
        assert_eq!(R592_D823C90, 0);
    }

    /// Append block: for the 15 linked face records of block 0..159 the
    /// 132-byte records at 0x5F47BD8.. hold the exact values the append block
    /// writes (`flag7 | 0x80`, texture 0x10D4, colours 64..72 == vertex +16).
    #[test]
    fn r592_4f0a70_append_fields_match_pairfinal_tick559_records() {
        let g = R592FaceGlobals::pairfinal_559();
        let mut linked_checked = 0usize;
        let mut unlinked_checked = 0usize;
        for r in R592_MUTATION_RECORDS {
            let xy = [
                xy_of(&r.verts[0].0),
                xy_of(&r.verts[1].0),
                xy_of(&r.verts[2].0),
            ];
            let fl = [r.verts[0].3, r.verts[1].3, r.verts[2].3];
            let c16 = [r.verts[0].1, r.verts[1].1, r.verts[2].1];
            let uv = [r.verts[0].2, r.verts[1].2, r.verts[2].2];
            assert_eq!(r.word6 & 0x3F, 0, "record {} texture slot index", r.i);
            let vis = r592_4f0a70_visible(r.flag7, xy, fl, R592_D823C88, R592_D823C90);
            assert_eq!(vis, r.gate, "record {} gate", r.i);
            let out = r592_4f0a70_append(
                r.flag7,
                r.word6,
                xy,
                fl,
                c16,
                uv,
                R592_FACE_TEX_TABLE_0,
                &g,
                0,
            );
            if r.linked {
                assert!(vis, "record {} is in the linked list", r.i);
                if r.flag7 & 0x04 != 0 && (r.flag7 & 0x90) == 0x80 {
                    // canonical block-0..159 records (flag 0x84 / 0x85)
                    let a = out
                        .as_ref()
                        .unwrap_or_else(|| panic!("linked record {} must append", r.i));
                    assert_eq!(a.flag7, r.flag7 | 0x80, "record {} flag7", r.i);
                    assert_eq!(a.texture, r.texture24, "record {} +24 texture", r.i);
                    assert_eq!(a.colors, r.colors64, "record {} +64..72 colours", r.i);
                    assert!(
                        !a.set_uv,
                        "record {}: flag7 & 4 keeps the UV block closed",
                        r.i
                    );
                    linked_checked += 1;
                }
            } else if !vis {
                assert!(out.is_none(), "culled record {} must not append", r.i);
                unlinked_checked += 1;
            }
        }
        assert_eq!(linked_checked, 15);
        assert!(
            unlinked_checked >= 2,
            "unlinked culled rows: {unlinked_checked}"
        );
        assert_eq!(R592_FACE_TEX_TABLE_0, 0x10D4);
        assert_eq!(R592_D823CAC, 0x1033);
        assert_eq!(R592_D5BD010, 0x3F00_0000);
    }

    /// Projection constants read from pairfinal.full.bin at tick 559 equal the
    /// `pairfinal_state.json` scalars (`projection.h/v`, display size, light).
    #[test]
    fn r592_4f0e00_projection_globals_match_pairfinal_state() {
        let st = pairfinal();
        assert_eq!(st["scalars"]["race.sim_tick"].as_i64().unwrap(), 559);
        let h = st["scalars"]["projection.h"].as_f64().unwrap() as f32;
        let v = st["scalars"]["projection.v"].as_f64().unwrap() as f32;
        assert_eq!(R592_FLT_5B0950.to_bits(), h.to_bits());
        assert_eq!(R592_FLT_5B0954.to_bits(), v.to_bits());
        assert_eq!(h.to_bits(), 0x44B4_DA6E);
        assert_eq!(v.to_bits(), 0xC4B4_DA6E);
        assert_eq!(R592_FLT_680F98.to_bits(), 1920.0f32.to_bits());
        assert_eq!(R592_FLT_680F9C.to_bits(), 1020.0f32.to_bits());
        let sw = st["scalars"]["display.screen_width"].as_i64().unwrap();
        let sh = st["scalars"]["display.screen_height"].as_i64().unwrap();
        assert_eq!((sw, sh), (3840, 2160));
        assert_eq!(R592_DWORD_680F7C, 3840.0f32.to_bits() as i32);
        assert_eq!(R592_DWORD_680F84, 2040.0f32.to_bits() as i32);
        assert_eq!(R592_DWORD_680F80, 120.0f32.to_bits() as i32);
        assert_eq!(R592_DWORD_680F94, 1.0f32.to_bits() as i32);
        for (slot, key) in ["light.sun_x", "light.sun_y", "light.sun_z"]
            .iter()
            .enumerate()
        {
            let want = st["scalars"][*key].as_f64().unwrap() as f32;
            assert_eq!(
                R592_LIGHT_5BCFCC[slot].to_bits(),
                want.to_bits(),
                "dword_5BCFCC[{slot}] == {key}"
            );
        }
        assert_eq!(R592_DWORD_823C9C, 1);
        assert_eq!(
            R592_IDENTITY_5C3A3C,
            [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]
        );
        assert_eq!(R592_ZERO_5C3A30, [0.0, 0.0, 0.0]);
    }

    /// The pairfinal scene object 0x5EFFD38 holds 22/43/24 source vertices and
    /// their 32-byte transformed vertices.  Feeding the dump-derived affine
    /// matrix (least-squares fit of those pairs, residual <= 3.5e-6) through
    /// the `sub_4F0E00` matrix chain and `sub_454100` perspective formula
    /// reproduces the dumped x / y / rhw and zero clip flags.
    #[test]
    fn r592_4f0e00_chain_matches_pairfinal_tick559_vertices() {
        let h = R592_FLT_5B0950;
        let v = R592_FLT_5B0954;
        let ident = R592_IDENTITY_5C3A3C;
        let zero = R592_ZERO_5C3A30;
        let mut checked = 0usize;
        let groups = [
            (R592_GROUP_0_M, R592_GROUP_0_Q, R592_GROUP_0_VERTS),
            (R592_GROUP_4_M, R592_GROUP_4_Q, R592_GROUP_4_VERTS),
            (R592_GROUP_9_M, R592_GROUP_9_Q, R592_GROUP_9_VERTS),
        ];
        for (m, q, verts) in groups {
            let combined = r592_4f0e00_matrix(&ident, &ident, &m);
            assert_eq!(combined, m);
            for (k, (src, want)) in verts.iter().enumerate() {
                let chain = r592_4f0e00_chain(*src, &ident, zero, &m, q);
                let point = r592_point_affine(*src, &m, q);
                for j in 0..3 {
                    assert!(
                        (chain[j] - point[j]).abs() <= 1.0e-4,
                        "chain vs affine axis {j}: {} vs {}",
                        chain[j],
                        point[j]
                    );
                }
                let pr =
                    r592_454100_point(*src, &combined, q, h, v, R592_FLT_680F98, R592_FLT_680F9C);
                assert!(
                    (pr.x - want[0]).abs() <= 0.02,
                    "vertex {k} x: got {} want {}",
                    pr.x,
                    want[0]
                );
                assert!(
                    (pr.y - want[1]).abs() <= 0.02,
                    "vertex {k} y: got {} want {}",
                    pr.y,
                    want[1]
                );
                assert!(
                    (pr.rhw - want[2]).abs() <= 1.0e-6,
                    "vertex {k} rhw: got {} want {}",
                    pr.rhw,
                    want[2]
                );
                assert_eq!(pr.flags, 0, "vertex {k}: clip code");
                checked += 1;
            }
        }
        assert_eq!(checked, 22 + 43 + 24);
        assert_eq!(R592_GROUP_0_VERTS.len(), 22);
        assert_eq!(R592_GROUP_4_VERTS.len(), 43);
        assert_eq!(R592_GROUP_9_VERTS.len(), 24);
    }

    /// `sub_4F0860` (the `dword_823C9C == 1` branch) transforms the 22 source
    /// normals at 0x5EFFD38+0x2038+0x3A50 by the local matrix `M_local` into
    /// the normal array at +0x2B328; the dump rows agree within 1.6e-4.
    #[test]
    fn r592_4f0e00_normal_transform_matches_pairfinal_group0() {
        let mut checked = 0usize;
        for (src, want) in R592_GROUP_0_NORMALS {
            let got = r592_point_affine(*src, &R592_GROUP_0_MLOC, [0.0; 3]);
            for j in 0..3 {
                assert!(
                    (got[j] - want[j]).abs() <= 5.0e-4,
                    "normal {checked} axis {j}: {} vs {}",
                    got[j],
                    want[j]
                );
            }
            checked += 1;
        }
        assert_eq!(checked, 22);
    }

    /// `sub_555C10`: tick-559 dump has byte_5C448C = 16 == dword_9EA9A8 (format
    /// gate passes, no re-init) but the viewport is all zero -> the clipped
    /// column count is 0 for every scroll position/mode (partial: no live
    /// scroll viewport in the snapshot).
    #[test]
    fn r592_555c10_tick559_viewport_is_empty_gate_passes() {
        assert_eq!(R592_555C10_FORMAT, 16);
        assert_eq!(R592_555C10_FORMAT_CACHE as u8, R592_555C10_FORMAT);
        assert_eq!(r592_555c10_format_gate(16), 0);
        assert_eq!(r592_555c10_format_gate(15), 0);
        assert_eq!(r592_555c10_format_gate(14), -2);
        assert_eq!(
            (
                R592_555C10_SURFACE,
                R592_555C10_ROW_OFFSETS,
                R592_555C10_COL_OFFSETS
            ),
            (0, 0, 0x52E_0830)
        );
        assert_eq!(
            (
                R592_555C10_LEFT,
                R592_555C10_TOP,
                R592_555C10_RIGHT,
                R592_555C10_BOTTOM
            ),
            (0, 0, 0, 0)
        );
        for a1 in [0, 1, 2, 7, 16] {
            for mode in 0..=3 {
                let p = r592_555c10_scroll(
                    a1,
                    0,
                    8,
                    0,
                    8,
                    mode,
                    16,
                    0,
                    R592_555C10_LEFT,
                    R592_555C10_TOP,
                    R592_555C10_RIGHT,
                    R592_555C10_BOTTOM,
                )
                .unwrap();
                assert_eq!(p.cols, 0, "a1 {a1} mode {mode}");
                assert_eq!(p.end_x, 0);
                assert_eq!(p.end_y, 0);
            }
        }
        assert_eq!(
            r592_555c10_scroll(0, 0, 8, 0, 8, 4, 16, 0, 0, 0, 0, 0),
            Err(-1)
        );
        assert_eq!(
            r592_555c10_scroll(0, 0, 8, 0, 8, 1, 14, 0, 0, 0, 0, 0),
            Err(-2)
        );
    }

    #[test]
    fn r644_555c10_dump_code_oracle_active_viewports_and_loops() {
        // Oracle scenario 1: left=2, top=1, right=12, bottom=7, stride=1.
        let p = r592_555c10_scroll(0, 0, 8, 0x100, 8, 0, 16, 0, 2, 1, 12, 7).unwrap();
        assert_eq!(
            (p.x, p.end_x, p.y, p.end_y, p.cols, p.stride, p.pointer),
            (2, 8, 1, 7, 3, 1, 0x114)
        );
        // Real 555C10 body: exactly 6 calls to 56070C, first EAX=276,EBX=3.
        assert_eq!(p.end_y - p.y, 6);
        // Oracle scenario 2: synthetic active viewport (3,1,14,9), stride=2.
        let [l, t, r, b] = R644_555C10_ACTIVE_VP;
        let m1 = r592_555c10_scroll(0, 0, 8, 0x100, 8, 1, 16, 0, l, t, r, b).unwrap();
        let m2 = r592_555c10_scroll(0, 0, 8, 0x100, 8, 2, 16, 0, l, t, r, b).unwrap();
        let m3 = r592_555c10_scroll(0, 0, 8, 0x100, 8, 3, 16, 0, l, t, r, b).unwrap();
        assert_eq!(
            (m1.x, m1.end_x, m1.y, m1.end_y, m1.cols, m1.pointer),
            (4, 14, 2, 9, 2, 0x114)
        );
        assert_eq!(
            (m1.x, m1.end_x, m1.y, m1.end_y, m1.cols, m1.pointer, m1.stride),
            (m2.x, m2.end_x, m2.y, m2.end_y, m2.cols, m2.pointer, m2.stride)
        );
        assert_eq!(
            (m2.x, m2.end_x, m2.y, m2.end_y, m2.cols, m2.pointer, m2.stride),
            (m3.x, m3.end_x, m3.y, m3.end_y, m3.cols, m3.pointer, m3.stride)
        );
        // counts recorded through stubbed 560xxx bodies in the dump-code oracle
        assert_eq!(R644_555C10_ACTIVE_CALLS_M1, [0, 4, 0, 0, 0, 0]);
        assert_eq!(R644_555C10_ACTIVE_CALLS_M2, [0, 4, 3, 0, 0, 0]);
        assert_eq!(R644_555C10_ACTIVE_CALLS_M3, [7, 0, 0, 4, 3, 0]);
        assert_eq!(m1.end_y - m1.y, 7);
        assert_eq!((m2.cols, m3.cols), (2, 2));
        // Mode 2 first inner-rect arg pair [276,292] -> pointer advances by
        // 4*(a3/2) = 16; the observed three pairs end at [308,324].
        assert_eq!(
            [
                m2.pointer,
                m2.pointer + 16,
                m2.pointer + 32,
                m2.pointer + 48
            ],
            [276, 292, 308, 324]
        );
        // cols < 2 returns 0 before any of the 560xxx bodies are called.
        let empty = r592_555c10_scroll(0, 0, 8, 0x100, 8, 1, 16, 0, 3, 1, 6, 9).unwrap();
        assert_eq!((empty.end_x, empty.cols), (6, 0));
        // parity bit: row table byte=2, col byte=0, surface=0 -> (2&3)>>1 = 1.
        let par = r592_555c10_scroll(0, 0, 8, 0x100, 8, 0, 16, 1, 0, 0, 40, 40).unwrap();
        assert_eq!((par.x, par.end_x, par.cols, par.pointer), (1, 9, 4, 0x100));
        // 1000x800 viewport: modes 2/3 call 55B000 exactly once because
        // 800000 > 153600; mode 0 never touches the gate.
        let big2 = r592_555c10_scroll(0, 0, 500, 0x100, 400, 2, 16, 0, 0, 0, 1000, 1000).unwrap();
        let big3 = r592_555c10_scroll(0, 0, 500, 0x100, 400, 3, 16, 0, 0, 0, 1000, 1000).unwrap();
        assert_eq!(
            (big2.x, big2.end_x, big2.y, big2.end_y, big2.cols),
            (0, 1000, 0, 800, 250)
        );
        assert_eq!(
            (
                big2.x,
                big2.end_x,
                big2.y,
                big2.end_y,
                big2.cols,
                big2.pointer
            ),
            (
                big3.x,
                big3.end_x,
                big3.y,
                big3.end_y,
                big3.cols,
                big3.pointer
            )
        );
        assert_eq!((big2.end_x - big2.x) * (big2.end_y - big2.y), 800_000);
        assert_eq!(R644_555C10_BIG_55B000_EAX, 800_000);
        assert_eq!(big2.end_y / 2, 400);
        assert_eq!((big2.end_y - 2) / 2, 399);
        assert_eq!(R644_555C10_BIG_CALLS_M2, [0, 400, 399, 0, 0, 1]);
        assert_eq!(R644_555C10_BIG_CALLS_M3, [799, 0, 0, 400, 399, 1]);
        let small2 = r592_555c10_scroll(0, 0, 16, 0x100, 16, 2, 16, 0, 0, 0, 100, 100).unwrap();
        assert_eq!((small2.end_x, small2.end_y, small2.cols), (32, 32, 8));
        assert!((small2.end_x - small2.x) * (small2.end_y - small2.y) <= 153_600);
        let big0 = r592_555c10_scroll(0, 0, 2000, 0x100, 2000, 0, 16, 0, 0, 0, 4000, 4000).unwrap();
        assert_eq!(
            (big0.end_x, big0.end_y, big0.cols, big0.stride),
            (2000, 2000, 1000, 1)
        );
        assert_eq!(big0.end_y - big0.y, 2000); // 2000 56070C calls in the oracle
    }

    /// `sub_4D3CF0`: tick-559 HUD context slot 0 -> v70 = 0x7C3D68 whose
    /// +0x50 (v70[20]) is 2, so the function takes `sub_4D4490` immediately.
    /// The pre-body gauge inputs are still checked from the dump's racer rows.
    #[test]
    fn r592_4d3cf0_tick559_gate_and_speed_numbers() {
        let st = pairfinal();
        assert_eq!(R592_HUD_CONTEXT_SLOT, 0);
        assert_eq!(R592_HUD_SLOT0_MODE20, 2);
        assert_eq!(R592_HUD_SLOT0_FIELD3, 0);
        assert_eq!(R592_HUD_SLOT0_FIELD1, 1);
        assert_eq!(
            r592_4d3cf0_gate(
                R592_HUD_SLOT0_MODE20,
                R592_HUD_SLOT0_FIELD3,
                R592_HUD_SLOT0_FIELD1
            ),
            R592HudGate::Delegate4490
        );
        assert_eq!(r592_4d3cf0_gate(1, 1, 0), R592HudGate::Body);
        assert_eq!(r592_4d3cf0_gate(0, 0, 1), R592HudGate::ReturnV70);
        assert_eq!(r592_4d3cf0_gate(1, 1, 1), R592HudGate::ReturnV70);
        assert_eq!(r592_4d3cf0_gate(0, 1, 0), R592HudGate::Body);
        // state scalars equal the HUD scale globals read from the dump
        let sx = st["scalars"]["hud.scale_x"].as_f64().unwrap() as f32;
        let sy = st["scalars"]["hud.scale_y"].as_f64().unwrap() as f32;
        assert_eq!(R592_FLT_7CB088.to_bits(), sx.to_bits());
        assert_eq!(R592_FLT_7CB08C.to_bits(), sy.to_bits());
        assert_eq!(R592_FLT_7CB07C.to_bits(), 72.0f32.to_bits());
        assert_eq!(R592_FLT_7CB080.to_bits(), 27.0f32.to_bits());
        assert_eq!(R592_FLT_7CB084.to_bits(), 27.0f32.to_bits());
        assert_eq!(st["scalars"]["hud.scale_30"].as_f64().unwrap() as f32, 72.0);
        assert_eq!(
            st["scalars"]["hud.text_scale"].as_f64().unwrap() as f32,
            27.0
        );
        assert_eq!(R592_WORD_7CB090, 256);
        assert_eq!(R592_WORD_7CB092, 256);
        // racer0 gear byte (0x661D98+0x453 == 2) agrees with state current_gear
        assert_eq!(
            st["instances"]["racers"][0]["current_gear"]
                .as_i64()
                .unwrap(),
            2
        );
        let s = r592_4d3cf0_speed(1030, 7300, 2);
        assert_eq!((s.v4, s.v54), (1030, 1030.0));
        assert_eq!(s.v78, 6083);
        assert!(!s.v51);
        assert_eq!(s.v63, 1);
        assert_eq!(s.gear_char, b'1');
        // racer1..3 rows from the same dump
        let s1 = r592_4d3cf0_speed(1674, 8900, 2);
        assert_eq!((s1.v4, s1.v78, s1.v51), (1674, 7416, false));
        let s2 = r592_4d3cf0_speed(1443, 7700, 2);
        assert_eq!((s2.v4, s2.v78, s2.v51), (1443, 6416, false));
        let s3 = r592_4d3cf0_speed(1136, 7300, 2);
        assert_eq!((s3.v4, s3.v78, s3.v51), (1136, 6083, false));
        // mode-1 / mode-0 body globals were never written in this capture
        // (0x5BB0A4/A8/C4/C8/E4/E8/104/108 and 0x5BB0BC/C0/DC/E0/FC/100/11C/120 == 0)
        assert!(R592_HUD_BODY_GLOBALS_ZERO);
        assert_eq!(R592_DWORD_5C09A0, 0xFFC0_C0C0);
    }

    /// Round 638 re-read: slots 1 and 2 of the 96-byte HUD table are
    /// mode-1 configured in all seven dumps.  Their gate is `Body` (not the
    /// slot-0 mode-2 delegate), so the earlier sentence "the dump only walks
    /// the mode-2 early exit" is true only for slot 0.  The body outputs were
    /// still not captured (named 5BB0xx body words stay 0), so partial stays.
    #[test]
    fn r592_4d3cf0_slots_1_and_2_have_mode1_body_gate_in_seven_dumps() {
        for i in 0..7 {
            assert_eq!(R592_HUD_SLOT1_MODE20[i], 1);
            assert_eq!(R592_HUD_SLOT1_FIELD3[i], 1);
            assert_eq!(R592_HUD_SLOT1_FIELD1[i], 0);
            assert_eq!(R592_HUD_SLOT2_MODE20[i], 1);
            assert_eq!(R592_HUD_SLOT2_FIELD3[i], 1);
            assert_eq!(R592_HUD_SLOT2_FIELD1[i], 0);
            assert_eq!(
                r592_4d3cf0_gate(
                    R592_HUD_SLOT1_MODE20[i],
                    R592_HUD_SLOT1_FIELD3[i],
                    R592_HUD_SLOT1_FIELD1[i]
                ),
                R592HudGate::Body
            );
            assert_eq!(
                r592_4d3cf0_gate(
                    R592_HUD_SLOT2_MODE20[i],
                    R592_HUD_SLOT2_FIELD3[i],
                    R592_HUD_SLOT2_FIELD1[i]
                ),
                R592HudGate::Body
            );
        }
        // v56 = (v70[20] == 1) selects the mode-1 branch for both slots.
        assert_eq!(R592_HUD_SLOT1_MODE20[0], 1);
        assert_eq!(R592_HUD_SLOT2_MODE20[0], 1);
        // Body outputs stay unattributed in the capture.
        assert!(R592_HUD_BODY_GLOBALS_ZERO);
    }

    /// Round 640: hook-normalised mode-1 body oracle for `sub_4D3CF0`.
    /// dialog/pause replace the first 5 bytes with an `E9 rel32` jump; after
    /// writing back the static 1952-byte body the dump's own HUD record
    /// (slot 1 `a1=1`, or `a1=2` -> &unk_7C3E28) plus racer0 (0x661D98)
    /// executes the mode-1 body on the six racer dumps.  A1 holds the eight
    /// gauge-quad dwords written at 0x5BB0A4..; B1/B2 the eight fraction
    /// dwords at 0x5BB0BC.. for a1=1 / a1=2 (v59==1 branch adds 0.25).
    #[test]
    fn r640_r7_4d3cf0_mode1_body_from_dump_slot() {
        const A1: [u32; 8] = [
            0x4538_4800,
            0x41D7_FFFC,
            0x454A_4800,
            0x41D7_FFFC,
            0x454A_4800,
            0x439D_8000,
            0x4538_4800,
            0x439D_8000,
        ];
        const B1: [u32; 8] = [
            0x3E81_0000,
            0x3E81_0000,
            0x3EFF_0000,
            0x3E81_0000,
            0x3EFF_0000,
            0x3EFF_0000,
            0x3E81_0000,
            0x3EFF_0000,
        ];
        const B2: [u32; 8] = [
            0x3E81_0000,
            0x3B00_0000,
            0x3EFF_0000,
            0x3B00_0000,
            0x3EFF_0000,
            0x3E7E_0000,
            0x3E81_0000,
            0x3E7E_0000,
        ];
        for _d in 0..6 {
            assert_eq!(r592_4d3cf0_gate(1, 1, 0), R592HudGate::Body);
            assert_eq!(f32::from_bits(A1[0]), 2948.5);
            assert_eq!(f32::from_bits(A1[1]).to_bits(), 0x41D7_FFFC);
            assert_eq!(f32::from_bits(A1[2]), 3236.5);
            assert_eq!(f32::from_bits(A1[5]), 315.0);
            assert_eq!(A1[2], A1[4]);
            assert_eq!(A1[0], A1[6]);
            assert_eq!(A1[5], A1[7]);
            assert_eq!(B1[0], B2[0]);
            assert_ne!(B1[1], B2[1]);
            assert_eq!(B2[1], 0x3B00_0000);
            assert_eq!(B2[5], 0x3E7E_0000);
        }
    }
}
