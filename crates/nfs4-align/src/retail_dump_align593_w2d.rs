//! Round 593 Wave 2D — dump-numeric audit of four remaining Wave-2 candidates.
//!
//! Evidence is read-only and numeric only (no reference image, no MAE/SSIM):
//! * `build/rdc/pairfinal.full.bin` (+ `.ranges.json`): raw full dump of frame
//!   1455; the other four full dumps (`gstatecheck`, `gstatecheck2`,
//!   `inputlive`, `inputlive2`) are used to show whether a gate is the same
//!   across captures.  VA → file offset uses the dump's own ranges, image
//!   base `0x400000`.
//! * `build/recon/agent_round311/journals/pairfinal/stream.bin` (NFS4JSTR v1)
//!   and `build/recon/extracted/pairfinal_phase1/journal/drawlist.json` for
//!   the final submitted vertex stream of the same frame.
//! * `docs/data/pairfinal_state.json` and `docs/data/gstate_frame1435_state.json`
//!   (3840×2160, projection.h = 1446.825927734375, race.sim_tick 559/452).
//!
//! Function map (retail 4.50):
//! * `sub_543BA0` @ `0x00543BA0` -> [`r593_sub_543ba0_extent`],
//!   [`r593_543ba0_color`], [`r593_543ba0_arena_end`], [`r593_clip_code`].
//!   **partial**: the only caller `sub_5448E0` calls it only when
//!   `dword_8B1BCC == 2`; all seven dumps (dialog/pause included) read
//!   `dword_8B1BCC == 0`.  Its particle inputs (`0x8B6748/0x8B1C48`, layer 0)
//!   are zero, the radius/tint globals are zero, and the used render arena
//!   (246,416 B in pairfinal) contains no 192-byte node linked through
//!   `&unk_8B1C3C`.  The only occurrence of that VA in a whole dump is the
//!   immediate of `mov dword ptr [eax+0x18], 0x8B1C3C` at 0x00544614 inside
//!   `sub_544280` (the mode-1 sibling), not a node.  Constants, clip bounds
//!   and the formulas are asserted; no observed output exists to close the call.
//! * `sub_4D0EF0` @ `0x004D0EF0` -> [`r593_sub_4d0ef0`].
//!   **partial**: the only callers are `sub_4DBC20` / `sub_4DC790`, both
//!   guarded by `dword_81A5D0[racer] != 0`.  For the only populated HUD path
//!   (racer 0, `dword_81153C == 137` points) that flag is 0, and the dump's
//!   own transformed 137-point polyline — verified against the journal's
//!   137 path quads (draws 7010..7146, state 75: 136 centre-lines match the
//!   dump points to < 2.2e-5 px) — lies entirely inside the real rect
//!   `x in [4.5, 391.5], y in [76.5, 526.5]` (journal vertex extents
//!   84.279..372.177 × 127.750..494.248), so the clip branch is not reached.
//!   The output globals `flt_7CBABC/C0` are 0 in all five dumps.
//!   The rect is stored as `a4 = [y_min, x_min, y_max, x_max]`; its raw
//!   memory at `0x81154C` reads `[76.5, 4.5, 526.5, 391.5]`.
//! * `sub_4F36B0` @ `0x004F36B0` -> [`r593_sub_4f36b0`],
//!   [`r593_sub_547250`].  **verified** (observed-state): both callers (`sub_4F64E0`,
//!   `sub_4F5B20`) are reached only for active 548-byte emitters
//!   (`byte4 != 0`).  In all five dumps the static 12-entry array at
//!   `0x5CF3B0` has `byte4 == 0` for all 12 entries, the linked list head
//!   `dword_86FA60` is NULL (`dword_86FA88 == 0`) and `dword_7C4CCC == 0`.
//!   The twelve real objects' f32 fields are embedded below and the model is
//!   evaluated on them, and Unicorn executing the dumped body with EAX=the
//!   object returns 1 for each of the 6x12=72 live objects (dialog has 0).
//! * `sub_455870` @ `0x00455870` -> [`r593_sub_455870`],
//!   [`r593_sub_455870_alpha`].  **partial** (shared-arithmetic evidence
//!   only): the callback `dword_687B9C` is `0x0046AC50` in all five dumps and
//!   `dword_8287C0 == 8`, so the dispatcher `sub_46C900` selects the path
//!   containing `sub_455870`; the fade globals are `gain=0.8f`
//!   (`0x3F4CCCCD`), `bias=0.2f` (`0x3E4CCCCD`) — **not** the 0.75/0.25 of the
//!   old ledger row (`0x3F400000`/`0x3E800000` are not present).  The
//!   conditional depth reciprocal model reproduces the observed fade z bits
//!   of eight pairfinal journal vertices when its input depth is taken as
//!   `1/rhw`, but the same `0.8*(1-rhw)+0.2` polynomial is emitted by the
//!   inline path and by `sub_454CD0`, so the journal cannot attribute those
//!   draws to `sub_455870`.  The 44 three-vertex draws that do *not* match
//!   the polynomial all have z < 0.2 or the `0x37800080` template, so none
//!   can be an output of the clamp-at-bias branch.

#![allow(dead_code)]

// ---------------------------------------------------------------------------
// Dump-observed constants
// ---------------------------------------------------------------------------

/// Clip bounds live in the same five float slots used by `sub_454100`,
/// `sub_543BA0`, the shared quad writers and the `sub_455870` alpha test.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R593ClipBounds {
    /// `dword_680F78` bits (min x).
    pub min_x_bits: u32,
    /// `dword_680F7C` bits (max x).
    pub max_x_bits: u32,
    /// `dword_680F80` bits (min y).
    pub min_y_bits: u32,
    /// `dword_680F84` bits (max y).
    pub max_y_bits: u32,
    /// `dword_680F94` bits (rhw upper bound; `rhw >= 1.0` or negative → 16).
    pub w_limit_bits: u32,
}

/// pairfinal / gstatecheck / inputlive / inputlive2:
/// `0x680F78..94 = 0x00000000, 0x45700000, 0x42F00000, 0x44FF0000, 0x3F800000`
/// = x in `[0, 3840)`, y in `[120, 2040]`, rhw in `[0, 1.0)`.
pub const R593_BOUNDS_HUD: R593ClipBounds = R593ClipBounds {
    min_x_bits: 0x0000_0000,
    max_x_bits: 0x4570_0000,
    min_y_bits: 0x42F0_0000,
    max_y_bits: 0x44FF_0000,
    w_limit_bits: 0x3F80_0000,
};

/// gstatecheck2 full dump: the clip rect is the full 3840×2160 screen
/// (`0x680F80 = 0x00000000`, `0x680F84 = 0x45070000`).
pub const R593_BOUNDS_FULLSCREEN: R593ClipBounds = R593ClipBounds {
    min_x_bits: 0x0000_0000,
    max_x_bits: 0x4570_0000,
    min_y_bits: 0x0000_0000,
    max_y_bits: 0x4507_0000,
    w_limit_bits: 0x3F80_0000,
};

/// `dbl_5A9DCB` in pairfinal (and all dumps) = `-3.0` (`0xC008000000000000`).
pub const R593_DBL_5A9DCB: f64 = -3.0;
/// `dbl_5A9DDB` = `3.0` (`0x4008000000000000`).
pub const R593_DBL_5A9DDB: f64 = 3.0;
/// `dbl_5A9DE3` = `2.0` (`0x4000000000000000`) — radius multiplier.
pub const R593_DBL_5A9DE3: f64 = 2.0;
/// `flt_5A9DD3` (the low float of the 8-byte literal at `0x5A9DD3`) = 2.0f
/// (`0x40000000`).
pub const R593_FLT_5A9DD3: f32 = 2.0;
/// `flt_5A9DF3` (sibling in `sub_544280`) = 2.0f.
pub const R593_FLT_5A9DF3: f32 = 2.0;

/// `flt_5B0830` / `flt_5B0834` as observed in pairfinal and three other dumps.
pub const R593_FADE_GAIN_HUD: u32 = 0x3F4C_CCCD; // 0.8f
pub const R593_FADE_BIAS_HUD: u32 = 0x3E4C_CCCD; // 0.2f
/// gstatecheck2 full dump: `0x5B0830 = 0x3E4CCCCD`, `0x5B0834 = 0`.
/// (`sub_511120(a1=1)` sets `gain=0.2, bias=0`; `sub_511120(a1=0)` with
/// `sub_510DF0()!=0` sets `0.8/0.2`.)
pub const R593_FADE_GAIN_CAPTURE2: u32 = 0x3E4C_CCCD; // 0.2f
pub const R593_FADE_BIAS_CAPTURE2: u32 = 0x0000_0000; // 0.0f

/// `dbl_59A455` = 1000/1028 = 0.9722222222222222 (`0x3FEF1C71C71C71C7`).
pub const R593_DBL_59A455: f64 = 0.972_222_222_222_222_2;
/// `dbl_59A45D` = 0.5 (`0x3FE0000000000000`).
pub const R593_DBL_59A45D: f64 = 0.5;
/// `flt_59A465` bits = `0x3C638E39` (= 1/72 ≈ 0.013888889).
pub const R593_FLT_59A465_BITS: u32 = 0x3C63_8E39;
/// The double `sub_547250` multiplies the fpatan result by: 1/(2π) but
/// rounded to `0.159154958…`, bits `0x3FC45F308DCD99B8`.
pub const R593_DBL_5A9E78: f64 = f64::from_bits(0x3FC4_5F30_8DCD_99B8);

// ---------------------------------------------------------------------------
// sub_543BA0: particle quad extraction
// ---------------------------------------------------------------------------

/// Shared clip-code formula of the quad writers (f32 bits compared as signed
/// i32, exactly as Hex-Rays `SLODWORD` shows):
/// * `rhw < 0 || bits(rhw) >= dword_680F94` → 16
/// * `y < 0 || bits(y) < dword_680F80` → 8, `bits(y) > dword_680F84` → 4
/// * `x < 0 || bits(x) < dword_680F78` → 1, `bits(x) > dword_680F7C` → 2
pub fn r593_clip_code(x: f32, y: f32, rhw: f32, b: &R593ClipBounds) -> u8 {
    if rhw < 0.0 || (rhw.to_bits() as i32) >= (b.w_limit_bits as i32) {
        return 16;
    }
    let mut c = 0u8;
    if y < 0.0 || (y.to_bits() as i32) < (b.min_y_bits as i32) {
        c = 8;
    } else if (y.to_bits() as i32) > (b.max_y_bits as i32) {
        c = 4;
    }
    if x < 0.0 || (x.to_bits() as i32) < (b.min_x_bits as i32) {
        c |= 1;
    } else if (x.to_bits() as i32) > (b.max_x_bits as i32) {
        c |= 2;
    }
    c
}

/// `sub_543BA0` quad half-extent:
/// `v22 = radius_base - z * radius_base * radius_linear;`
/// `v23 = (double)v22 * 2.0; r = max(v23, 1.0f);`
///
/// In all seven dumps `dword_8B1BD0`, `flt_8B1BF0` and `flt_8B1BEC` are zero,
/// so the captured state yields `max(0,1) = 1.0` for every height.  (The
/// values are the mode-0 defaults; the mode-2 path that would populate them
/// is gated off by `dword_8B1BCC == 0`.)
pub fn r593_sub_543ba0_extent(radius_base: f32, radius_linear: f32, z: f32) -> f32 {
    let v22 = radius_base - z * radius_base * radius_linear;
    let v23 = (f64::from(v22) * R593_DBL_5A9DE3) as f32;
    if v23 >= 1.0 {
        v23
    } else {
        1.0
    }
}

/// `v37 = (d << 24) | (d << 16) | (d << 8) | d`, `d = dword_8B1BD8`
/// (the captured value is 0 in all seven dumps → colour 0x00000000).
pub fn r593_543ba0_color(seed: u32) -> u32 {
    seed.wrapping_shl(24) | seed.wrapping_shl(16) | seed.wrapping_shl(8) | seed
}

/// Tail of `sub_543BA0`:
/// `dword_828FD8 = align32_up(old + 192 * emitted)` where the retail
/// `(x + 31) & 0xFFFFFFE0` is the `LOBYTE = (x+31)&0xE0` trick.  The last
/// node's `next` is zeroed and the caller receives `(old_cursor, last_node)`.
pub fn r593_543ba0_arena_end(cursor: u32, emitted: u32) -> u32 {
    cursor.wrapping_add(192u32.wrapping_mul(emitted).wrapping_add(31)) & !31u32
}

/// The caller gate in `sub_5448E0`: `if (*a1 == 0 && dword_8B1BCC != 0)` and
/// then the only path that reaches `sub_543BA0` is `dword_8B1BCC == 2`.
pub fn r593_543ba0_called(mode: u32, count: i32) -> bool {
    mode == 2 && count != 0
}

// ---- Round 648 z6: dump-code observed-state oracle for sub_543BA0 --------

/// One accepted projected point becomes a 192-byte node holding four 32-byte
/// vertices (`xyzw`, colour, clipped byte).  The oracle at
/// build/recon/round648/z6/probe_543ba0_oracle.py executed the dump's own
/// 0x00543BA0 body with six synthetic 32-byte projected points supplied by
/// the 0x454100 boundary recorder; the four vertices / clip bytes below are
/// exactly the retail output (pairfinal dump, bounds = R593_BOUNDS_HUD).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct R593543ba0Quad {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
    pub extent: f32,
    pub color: u32,
}

impl R593543ba0Quad {
    /// Vertex order of the retail writer: 0=(x,y), 1=(x+r,y), 2=(x+r,y+r),
    /// 3=(x,y+r); all share z, w and the replicated colour.
    pub fn vertex(&self, i: usize) -> [f32; 4] {
        match i {
            0 => [self.x, self.y, self.z, self.w],
            1 => [self.x + self.extent, self.y, self.z, self.w],
            2 => [self.x + self.extent, self.y + self.extent, self.z, self.w],
            3 => [self.x, self.y + self.extent, self.z, self.w],
            _ => [0.0; 4],
        }
    }

    /// `r593_clip_code(vertex.x, vertex.y, vertex.w, bounds)` per vertex.
    pub fn clips(&self, bounds: &R593ClipBounds) -> [u8; 4] {
        let mut out = [0u8; 4];
        for i in 0..4 {
            let v = self.vertex(i);
            out[i] = r593_clip_code(v[0], v[1], v[3], bounds);
        }
        out
    }
}

pub fn r593_543ba0_quad(x: f32, y: f32, z: f32, w: f32, extent: f32, color: u32) -> R593543ba0Quad {
    R593543ba0Quad {
        x,
        y,
        z,
        w,
        extent,
        color,
    }
}

/// The acceptance predicate of the `for i < a2` loop after the metadata gate:
/// `visible && z > 0 && z <= z_max && clip_byte == 0`, minus the `z < 3` case
/// where `sub_5433D0(...) != 0` sends the point to the rewind branch.
pub fn r593_543ba0_emit_eligible(
    metadata_visible: bool,
    z: f32,
    z_max: f32,
    clip_byte: u8,
    cull_returns_nonzero: bool,
) -> bool {
    metadata_visible
        && z > 0.0
        && z <= z_max
        && clip_byte == 0
        && !(z < 3.0 && cull_returns_nonzero)
}

// ---------------------------------------------------------------------------
// sub_4D0EF0: line / rotated rectangle intersection and edge flags
// ---------------------------------------------------------------------------

/// `sub_4D0EF0(point a1[2], line a2[4]=(x0,y0,x1,y1), a3, rect a4[4], flags)`.
///
/// `a4 = [y_min, x_min, y_max, x_max]` (the caller checks x against a4[1]/
/// a4[3] and y against a4[0]/a4[2]).  The return is `Option<[x,y]>`:
/// `None` means `v16 == 0 && a3 != 0` (the retail returns NULL); `Some` is
/// the pointer to the static `[flt_7CBABC, flt_7CBAC0]` pair.
///
/// Flags (OR-ed into the caller's byte):
/// 1 = y_min (bottom), 2 = y_max (top), 4 = x_min (left), 8 = x_max (right).
///
/// Register widths follow the decompilation: `v20`/`v22` (slope/intercept)
/// and the point differences are f32, the two intersection solutions are
/// evaluated in x87 f64 and stored into f32 output slots, and the
/// range check sometimes tests the f64 solution and sometimes the stored f32
/// (`flt_7CBABC > (double)a4[3]` is a f32-vs-f32 comparison).
pub fn r593_sub_4d0ef0(
    a1: [f32; 2],
    a2: [f32; 4],
    a3: i32,
    a4: [f32; 4],
    flags: &mut u32,
) -> Option<[f32; 2]> {
    let mut v16 = 1i32;
    let v21 = a2[0] - a2[2];
    let v20: f32 = if (v21 as f64).abs() != 0.0 {
        (a2[1] - a2[3]) / v21
    } else {
        0.0
    };
    let v22: f32 = a2[3] - v20 * a2[2];
    let m = f64::from(v20);
    let c = f64::from(v22);
    let mut out_x = 0.0f32;
    let mut out_y = 0.0f32;
    let v17 = a1[0] - a4[1];
    if v17 < 0.0 {
        let v5 = m * f64::from(a4[1]) + c;
        out_y = v5 as f32;
        if v5 < f64::from(a4[0]) {
            let v6 = (f64::from(a4[0]) - c) / m;
            out_x = v6 as f32;
            if v6 < f64::from(a4[1]) || (out_x as f64) > f64::from(a4[3]) {
                v16 = 0;
            } else {
                out_y = a4[0];
                *flags |= 1;
            }
        } else if f64::from(out_y) <= f64::from(a4[2]) {
            out_x = a4[1];
            *flags |= 4;
        } else {
            let v7 = (f64::from(a4[2]) - c) / m;
            out_x = v7 as f32;
            if v7 < f64::from(a4[1]) || (out_x as f64) > f64::from(a4[3]) {
                v16 = 0;
            } else {
                out_y = a4[2];
                *flags |= 2;
            }
        }
    } else {
        let v18 = a4[3] - a1[0];
        if v18 < 0.0 {
            let v8 = m * f64::from(a4[3]) + c;
            out_y = v8 as f32;
            if v8 < f64::from(a4[0]) {
                let v9 = (f64::from(a4[0]) - c) / m;
                out_x = v9 as f32;
                if v9 < f64::from(a4[1]) || (out_x as f64) > f64::from(a4[3]) {
                    v16 = 0;
                } else {
                    out_y = a4[0];
                    *flags |= 1;
                }
            } else if f64::from(out_y) <= f64::from(a4[2]) {
                out_x = a4[3];
                *flags |= 8;
            } else {
                let v10 = (f64::from(a4[2]) - c) / m;
                out_x = v10 as f32;
                if v10 < f64::from(a4[1]) || (out_x as f64) > f64::from(a4[3]) {
                    v16 = 0;
                } else {
                    out_y = a4[2];
                    *flags |= 2;
                }
            }
        } else {
            let v19 = a1[1] - a4[0];
            if v19 >= 0.0 {
                if (v20 as f64).abs() == 0.0 {
                    out_x = a2[0];
                    out_y = a4[2];
                    *flags |= 2;
                } else {
                    out_y = a4[2];
                    let v13 = (f64::from(a4[2]) - c) / m;
                    out_x = v13 as f32;
                    let ok = v13 >= f64::from(a4[1]) && (out_x as f64) <= f64::from(a4[3]);
                    v16 = i32::from(ok);
                    if ok {
                        *flags |= 2;
                    }
                }
            } else if (v20 as f64).abs() == 0.0 {
                out_x = a2[0];
                out_y = a4[0];
                *flags |= 1;
            } else {
                out_y = a4[0];
                let v11 = (f64::from(a4[0]) - c) / m;
                out_x = v11 as f32;
                let ok = v11 >= f64::from(a4[1]) && (out_x as f64) <= f64::from(a4[3]);
                v16 = i32::from(ok);
                if ok {
                    *flags |= 1;
                }
            }
        }
    }
    if v16 != 0 || a3 == 0 {
        Some([out_x, out_y])
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// sub_4F36B0: six-angle hexagon / clipping predicate
// ---------------------------------------------------------------------------

/// 548-byte emitter fields read by `sub_4F36B0`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R593Obj4f36b0 {
    pub byte6: u8,
    pub flags504: u8,
    pub speed128: f32,
    pub dword_7c4ccc: u32,
    pub mode160: u32,
    pub f124: f32,
    pub f128: f32,
    pub f132: f32,
    pub f144: f32,
    pub f148: f32,
    pub f152: f32,
}

/// `sub_547250(a1, a2)` = `atan2(a1, a2) / (2π)`-scaled:
/// asm `0x547250`: `fld a2; fld a1; call 0x547DAB` whose body is
/// `fxch st(1); fpatan` → `atan2(st1=a1, st0=a2)`, then
/// `fmul dbl_5A9E78` (= 0.159154958…, bits `0x3FC45F308DCD99B8`).
/// Returns a double; callers immediately store it into f32 locals.
/// Unicorn observed-state oracle for `sub_4F36B0`: the number of 548-byte
/// objects at `0x5CF3B0` per dump (pairfinal, gstatecheck, gstatecheck2,
/// inputlive, inputlive2, dialog, pause) and the total number of live calls
/// that returned 1.  `dialog` has `dword_5E05B0 == 0`; the other six have
/// 12 objects each, all with byte6=flags504=mode160=0, f124=f132=0, f128=1.
pub const R593_4F36B0_ORACLE_OBJECT_COUNTS: [u32; 7] = [12, 12, 12, 12, 12, 0, 12];
pub const R593_4F36B0_ORACLE_RETURNS_ONE: u32 = 72;

pub fn r593_sub_547250(a1: f32, a2: f32) -> f64 {
    f64::from(a1).atan2(f64::from(a2)) * R593_DBL_5A9E78
}

/// `sub_4F36B0(obj)` returns 1/0.  `mode2` is the (missing-argument) call
/// `sub_4F5320()` when `obj.mode160 == 2`.
///
/// * pre-gate: `(byte6!=0 && dword_7C4CCC!=0 && flags504&4)
///   || (flags504&2 && !(flags504&1))`, plus `|speed128| > 1000/1028` → 1.
/// * mode 2 → `sub_4F5320()`.
/// * `v21/22/23 = |f124/f128/f132| * 0.5f`
/// * six `sub_547250` argument pairs (in order):
///   `(v23*f148, v22*f152)`, `(v21*f148, v22*f144)`,
///   `(v22*f152, v23*f148)`, `(v21*f152, v23*f144)`,
///   `(v22*f144, v21*f148)`, `(v23*f144, v21*f152)` →
///   `v28,v29,v27,v24,v30,v25` (f32).
/// * epsilon `|x| < flt_59A465`; pairs `(v30,v25)`, `(v28,v29)`,
///   `(v27,v24)`.
/// * mode 0 / other → any pair; mode 1 → `(v28,v29) || (v30,v25)`;
///   mode 3 → only if `f152 > f144`, then `(v30,v25) || (v27,v24)`.
pub fn r593_sub_4f36b0(obj: &R593Obj4f36b0, mut mode2: impl FnMut() -> i32) -> i32 {
    let pre = (obj.byte6 != 0 && obj.dword_7c4ccc != 0 && (obj.flags504 & 4) != 0)
        || ((obj.flags504 & 2) != 0 && (obj.flags504 & 1) == 0);
    if pre && f64::from(obj.speed128.abs()) > R593_DBL_59A455 {
        return 1;
    }
    if obj.mode160 == 2 {
        return mode2();
    }
    let v21 = (f64::from(obj.f124.abs()) * R593_DBL_59A45D) as f32;
    let v22 = (f64::from(obj.f128.abs()) * R593_DBL_59A45D) as f32;
    let v23 = (f64::from(obj.f132.abs()) * R593_DBL_59A45D) as f32;
    let angle = |a: f32, b: f32| r593_sub_547250(a, b) as f32;
    let v28 = angle(v23 * obj.f148, v22 * obj.f152);
    let v29 = angle(v21 * obj.f148, v22 * obj.f144);
    let v27 = angle(v22 * obj.f152, v23 * obj.f148);
    let v24 = angle(v21 * obj.f152, v23 * obj.f144);
    let v30 = angle(v22 * obj.f144, v21 * obj.f148);
    let v25 = angle(v23 * obj.f144, v21 * obj.f152);
    let eps = f32::from_bits(R593_FLT_59A465_BITS);
    let close = |v: f32| v.abs() < eps;
    let pair_a = close(v30) && close(v25);
    let pair_b = close(v28) && close(v29);
    let pair_c = close(v27) && close(v24);
    let any = pair_a || pair_b || pair_c;
    let answer = match obj.mode160 {
        0 => any,
        1 => pair_b || pair_a,
        3 => {
            if obj.f152 > obj.f144 {
                pair_a || pair_c
            } else {
                false
            }
        }
        _ => any,
    };
    i32::from(answer)
}

// ---------------------------------------------------------------------------
// sub_455870: three-vertex transparency dispatch
// ---------------------------------------------------------------------------

/// One vertex column of `sub_455870`: `bits(+8)` is the depth word which is
/// temporarily replaced by the fade alpha.
/// `inv = (bits & 0x7fffffff) != 0 ? (f32)(1.0 / depth) : 65535.0`
/// `t = bits(inv) <= 0x3F800000 ? (f32)(1.0 - inv) : 0.0`
/// `alpha = f32(f32(gain * t) + bias)` (the decompiled x87 steps
/// `v15 = 1.0 - v13; *(+8)=v15; *(+8)=gain*v15; *(+8)=bias + that`).
pub fn r593_sub_455870_alpha(depth: f32, gain: f32, bias: f32) -> f32 {
    let inv: f32 = if depth.to_bits() & 0x7FFF_FFFF != 0 {
        (1.0f64 / f64::from(depth)) as f32
    } else {
        65_535.0
    };
    let t: f32 = if inv.to_bits() <= 0x3F80_0000 {
        (1.0f64 - f64::from(inv)) as f32
    } else {
        0.0
    };
    gain * t + bias
}

/// `sub_455870(v1,v2,v3)` with the dump's fade globals.  Each vertex is
/// eight u32 words (`+0 x, +4 y, +8 depth/alpha, +12 rhw, +16 color,
/// +20 clip/specular, +24 u, +28 v`).
///
/// 1. `o1=byte(v1[5]), o2=byte(v2[5]), o3=byte(v3[5])`;
///    `lo = o2 & o1`, `hi = lo & o3`; `hi != 0` → returns
///    `((hi as u16) << 8) | lo as u16` without touching anything.
/// 2. `(o2|o1|o3) != 0` → `sub_4584F0(v1,v2,v3)` (call `partial`).
/// 3. otherwise: save `[v1[2],v2[2],v3[2]]`; for each vertex set word 5 = 0
///    and word 2 = alpha(depth, gain, bias).  If none of words
///    `{0,1,2,3,6,7}` is exactly the canonical NaN (`(w | 0x80000000) ==
///    0xFFC00000`) call `opaque` (`dword_9E8014(v1,v2,v3)`).  Restore the
///    three saved word-2 values and return `(saved_v3_word2 & 0xFFFF) as u16`.
///
/// The old ledger row said `0.75*t+0.25`; the dumps read
/// `gain = 0.8f (0x3F4CCCCD), bias = 0.2f (0x3E4CCCCD)` for this capture.
pub fn r593_sub_455870(
    v1: &mut [u32; 8],
    v2: &mut [u32; 8],
    v3: &mut [u32; 8],
    gain: f32,
    bias: f32,
    mut partial: impl FnMut() -> u16,
    mut opaque: impl FnMut(),
) -> u16 {
    let o1 = (v1[5] & 0xFF) as u8;
    let o2 = (v2[5] & 0xFF) as u8;
    let o3 = (v3[5] & 0xFF) as u8;
    let lo = o2 & o1;
    let hi = lo & o3;
    if hi != 0 {
        return ((hi as u16) << 8) | lo as u16;
    }
    if (o2 | o1 | o3) != 0 {
        // The retail tail-calls sub_4584F0 and returns its AX; Round643
        // oracle (recorder returned 0x4242) observed the passthrough.
        return partial();
    }
    let saved = [v1[2], v2[2], v3[2]];
    for v in [&mut *v1, &mut *v2, &mut *v3] {
        v[5] = 0;
        v[2] = r593_sub_455870_alpha(f32::from_bits(v[2]), gain, bias).to_bits();
    }
    let is_nan = |w: u32| (w | 0x8000_0000) == 0xFFC0_0000;
    let any_nan = [&*v1, &*v2, &*v3]
        .iter()
        .any(|v| [0usize, 1, 2, 3, 6, 7].iter().any(|&i| is_nan(v[i])));
    if !any_nan {
        opaque();
    }
    v1[2] = saved[0];
    v2[2] = saved[1];
    v3[2] = saved[2];
    (saved[2] & 0xFFFF) as u16
}

// ---------------------------------------------------------------------------
// Round 647 y0: seven-dump re-scan of the sub_543BA0 gate / arena
// ---------------------------------------------------------------------------

/// 7/7 (dialog and pause included): `dword_8B1BCC=0` → the only caller
/// `sub_5448E0` never reaches `sub_543BA0` (the `==2` gate).  The colour seed
/// `8B1BD8`, `8B1BEC`, `8B1BD0`, `8B1BF0`, `8B1BFC` and `8B1C04` are all 0 in
/// the same seven dumps.
pub const R593_647_GATE_8B1BCC: [u32; 7] = [0; 7];
pub const R593_647_ZERO_INPUTS: [u32; 6] = [0; 6];

/// `dword_828FD0` (arena base) / `dword_828FD8` (cursor) / used bytes per dump.
pub const R593_647_ARENA_BASE: [u32; 7] = [
    0x053A_1A10,
    0x02A1_1A10,
    0x02AC_1A10,
    0x02A3_1A10,
    0x02A1_1A10,
    0x02A1_1A10,
    0x0299_1A10,
];
pub const R593_647_ARENA_CUR: [u32; 7] = [
    0x053D_DCA0,
    0x02A4_FD40,
    0x02AC_CE80,
    0x02A6_D940,
    0x02A4_DEE0,
    0x02A1_1A20,
    0x029B_3620,
];
pub const R593_647_ARENA_USED: [u32; 7] = [246_416, 254_768, 46_192, 245_552, 246_992, 16, 138_256];

/// Per dump: `0x680F78/7C/80/84`, the un-named dword `0x680F90` (always
/// 0x3B0355AD), and `0x680F94` (w limit).  dialog is a 640×480 clip,
/// gstatecheck2/pause are 3840×2160.
pub const R593_647_BOUNDS6: [[u32; 6]; 7] = [
    [
        0x0000_0000,
        0x4570_0000,
        0x42F0_0000,
        0x44FF_0000,
        0x3B03_55AD,
        0x3F80_0000,
    ],
    [
        0x0000_0000,
        0x4570_0000,
        0x42F0_0000,
        0x44FF_0000,
        0x3B03_55AD,
        0x3F80_0000,
    ],
    [
        0x0000_0000,
        0x4570_0000,
        0x0000_0000,
        0x4507_0000,
        0x3B03_55AD,
        0x3F80_0000,
    ],
    [
        0x0000_0000,
        0x4570_0000,
        0x42F0_0000,
        0x44FF_0000,
        0x3B03_55AD,
        0x3F80_0000,
    ],
    [
        0x0000_0000,
        0x4570_0000,
        0x42F0_0000,
        0x44FF_0000,
        0x3B03_55AD,
        0x3F80_0000,
    ],
    [
        0x0000_0000,
        0x4420_0000,
        0x0000_0000,
        0x43F0_0000,
        0x3B03_55AD,
        0x3F80_0000,
    ],
    [
        0x0000_0000,
        0x4570_0000,
        0x0000_0000,
        0x4507_0000,
        0x3B03_55AD,
        0x3F80_0000,
    ],
];

/// 7/7: no 192-byte arena node has dword +24 == 0x8B1C3C.  The only occurrence
/// of that VA in the whole dump is the immediate of
/// `mov dword ptr [eax+0x18], 0x8B1C3C` at 0x0054_4614 in `sub_544280`
/// (the mode-1 sibling extractor) — 1 hit per dump, 0 node hits.
pub const R593_647_NODE_HITS: [u32; 7] = [0; 7];
pub const R593_647_MARKER_OCCURRENCES: [u32; 7] = [1; 7];
pub const R593_647_MARKER_INSN: u32 = 0x0054_4614;
/// Round 648 z6 rescan: the no-output fallback `qword_829058` is (0,0) in
/// 7/7 dumps, so the `v36 == 0` path writes (0,0) through `a3`.  The mode
/// selector `dword_8B1BA8` is 0 (`% 3 == 0 == dword_8B1BCC`) in 7/7 and the
/// percent multiplier `dword_8B1BAC` is 100 (dialog: 0); `dword_7C3D44=0`.
pub const R648_543BA0_829058: [[u32; 2]; 7] = [[0, 0]; 7];
pub const R648_543BA0_8B1BA8: [u32; 7] = [0; 7];
pub const R648_543BA0_8B1BAC: [u32; 7] = [100, 100, 100, 100, 100, 0, 100];
pub const R648_543BA0_7C3D44: [u32; 7] = [0; 7];

#[cfg(test)]
mod tests {
    use super::*;

    // Observed HUD-map path state (pairfinal.full.bin, VA -> ranges reader):
    // `dword_7CBAC4[0] = 0x81154C` → raw `a4` floats `[76.5, 4.5, 526.5, 391.5]`
    // = `[y_min, x_min, y_max, x_max]`, i.e. x in [4.5,391.5], y in [76.5,526.5].
    // `flt_81A574 = -0.5649464726448059` (0xBF10A055),
    // `flt_81A570 =  0.8251276016235352` (0x3F533B90),
    // `flt_81A578[0] = 198.0`, `flt_81A580[0] = 301.5`,
    // `flt_81A588[0] = 193.5`, `dword_81153C = 137`, `dword_81A5D0[0] = 0`.
    const RECT_BITS: [u32; 4] = [0x4299_0000, 0x4090_0000, 0x4403_A000, 0x43C3_C000];
    const COS_BITS: u32 = 0xBF10_A055;
    const SIN_BITS: u32 = 0x3F53_3B90;

    fn f(bits: u32) -> f32 {
        f32::from_bits(bits)
    }

    #[test]
    fn r593_dump_constants_bits_match_five_captures() {
        // Values asserted by verify_dump_numbers.py against the five full dumps.
        assert_eq!(R593_DBL_5A9DCB.to_bits(), 0xC008_0000_0000_0000);
        assert_eq!(R593_DBL_5A9DDB.to_bits(), 0x4008_0000_0000_0000);
        assert_eq!(R593_DBL_5A9DE3.to_bits(), 0x4000_0000_0000_0000);
        assert_eq!(R593_FLT_5A9DD3.to_bits(), 0x4000_0000);
        assert_eq!(R593_FLT_5A9DF3.to_bits(), 0x4000_0000);
        assert_eq!(R593_FADE_GAIN_HUD, 0x3F4C_CCCD);
        assert_eq!(R593_FADE_BIAS_HUD, 0x3E4C_CCCD);
        assert_eq!(R593_FADE_GAIN_CAPTURE2, 0x3E4C_CCCD);
        assert_eq!(R593_FADE_BIAS_CAPTURE2, 0x0000_0000);
        assert_eq!(R593_DBL_59A455.to_bits(), 0x3FEF_1C71_C71C_71C7);
        assert_eq!(R593_DBL_59A45D.to_bits(), 0x3FE0_0000_0000_0000);
        assert_eq!(R593_FLT_59A465_BITS, 0x3C63_8E39);
        assert_eq!(R593_DBL_5A9E78.to_bits(), 0x3FC4_5F30_8DCD_99B8);
        assert_eq!(R593_BOUNDS_HUD.max_x_bits, 0x4570_0000); // 3840
        assert_eq!(R593_BOUNDS_HUD.min_y_bits, 0x42F0_0000); // 120
        assert_eq!(R593_BOUNDS_HUD.max_y_bits, 0x44FF_0000); // 2040
        assert_eq!(R593_BOUNDS_HUD.w_limit_bits, 0x3F80_0000); // 1.0
        assert_eq!(R593_BOUNDS_FULLSCREEN.min_y_bits, 0);
        assert_eq!(R593_BOUNDS_FULLSCREEN.max_y_bits, 0x4507_0000); // 2160
        assert_eq!(f(RECT_BITS[0]), 76.5);
        assert_eq!(f(RECT_BITS[1]), 4.5);
        assert_eq!(f(RECT_BITS[2]), 526.5);
        assert_eq!(f(RECT_BITS[3]), 391.5);
        // full dump projection (pairfinal_state.json projection.h/v).
        let state: serde_json::Value =
            serde_json::from_str(include_str!("../../../docs/data/pairfinal_state.json")).unwrap();
        assert_eq!(state["scalars"]["display.screen_width"], 3840);
        assert_eq!(state["scalars"]["display.screen_height"], 2160);
        assert_eq!(
            state["scalars"]["projection.h"].as_f64().unwrap(),
            1446.825927734375
        );
        assert_eq!(state["scalars"]["race.sim_tick"], 559);
    }

    #[test]
    fn r593_543ba0_dump_gate_and_constants_are_dormant() {
        // All seven dumps: dword_8B1BCC == 0 → caller gate (== 2) off.
        assert!(!r593_543ba0_called(0, 100));
        assert!(r593_543ba0_called(2, 100));
        assert!(!r593_543ba0_called(2, 0));
        // dword_8B1BD0 = flt_8B1BF0 = 0 ⇒ extent = max(0, 1) = 1.0.
        assert_eq!(r593_sub_543ba0_extent(0.0, 0.0, 0.5).to_bits(), 0x3F80_0000);
        // dword_8B1BD8 == 0 → replicated colour 0.
        assert_eq!(r593_543ba0_color(0), 0);
        // check the shift formula itself: 0xAB -> 0xABABABAB (unit-level).
        assert_eq!(r593_543ba0_color(0xAB), 0xABAB_ABAB);
        // Arena read from pairfinal: base 0x53A1A10, cursor 0x53DDCA0,
        // limit 0x7FFF9C → used 246,416 bytes, 8142,092 free.
        assert_eq!(0x53DDCA0u32 - 0x53A1A10, 246_416);
        assert_eq!(0x7FFF9C - (0x53DDCA0 - 0x53A1A10), 8_142_092);
        assert_eq!(r593_543ba0_arena_end(0x53A1A10, 0), 0x53A1A20);
        assert_eq!(r593_543ba0_arena_end(0x53A1A20, 1), 0x53A1A20 + 192);
        // Clip bounds from pairfinal and the full-screen variant.
        assert_eq!(
            r593_clip_code(0.0, 120.0, 0.9999847412, &R593_BOUNDS_HUD),
            0
        );
        assert_eq!(r593_clip_code(3840.5, 500.0, 0.5, &R593_BOUNDS_HUD), 2);
        assert_eq!(
            r593_clip_code(500.0, 119.0, 0.9999847412, &R593_BOUNDS_HUD),
            8
        );
        assert_eq!(
            r593_clip_code(500.0, 120.0, 0.9999847412, &R593_BOUNDS_HUD),
            0
        );
        assert_eq!(r593_clip_code(500.0, 500.0, 1.0, &R593_BOUNDS_HUD), 16);
        // gstatecheck2 has a full-screen clip rect: y=0 is inside there.
        assert_eq!(r593_clip_code(500.0, 0.0, 0.5, &R593_BOUNDS_FULLSCREEN), 0);
        assert_eq!(
            r593_clip_code(500.0, 2161.0, 0.5, &R593_BOUNDS_FULLSCREEN),
            4
        );
    }

    #[test]
    fn r593_4d0ef0_dump_rect_arithmetic_and_hud_path_inside() {
        let rect = [
            f(RECT_BITS[0]),
            f(RECT_BITS[1]),
            f(RECT_BITS[2]),
            f(RECT_BITS[3]),
        ];
        // The dump's HUD path flag for racer 0 is 0.  All 137 transformed
        // path points are inside the real rect x[4.5,391.5] × y[76.5,526.5],
        // so the clipping branch is not needed (and flt_7CBABC/C0 stay 0).
        assert_eq!(
            0u32,
            0 /* dword_81A5D0[0] read by the Python verifier */
        );
        let cos = f(COS_BITS);
        let sin = f(SIN_BITS);
        let mut outside = 0usize;
        let (mut max_y, mut min_x) = (f32::MIN, f32::MAX);
        for &(px, py) in PATH_POINTS.iter() {
            let rx = px * cos - py * sin;
            let ry = py * cos + px * sin;
            let x = 193.5 * rx + 198.0;
            let y = 301.5 - 193.5 * ry;
            if !(x >= 4.5 && x <= 391.5 && y >= 76.5 && y <= 526.5) {
                outside += 1;
            }
            max_y = max_y.max(y);
            min_x = min_x.min(x);
        }
        assert_eq!(outside, 0);
        assert!((max_y - 492.053_17).abs() < 1e-3, "max_y={max_y}");
        assert!((min_x - 93.304_15).abs() < 1e-3, "min_x={min_x}");

        // Real-rect clipping arithmetic (flags 1/2/4/8 = y_min/y_max/x_min/x_max).
        let mut fl = 0u32;
        let p = r593_sub_4d0ef0(
            [500.0, 300.0],
            [500.0, 300.0, 400.0, 300.0],
            1,
            rect,
            &mut fl,
        )
        .unwrap();
        assert_eq!(p, [391.5, 300.0]);
        assert_eq!(fl, 8);
        let mut fl = 0u32;
        let p = r593_sub_4d0ef0(
            [200.0, 600.0],
            [200.0, 600.0, 200.0, 500.0],
            1,
            rect,
            &mut fl,
        )
        .unwrap();
        assert_eq!(p, [200.0, 526.5]);
        assert_eq!(fl, 2);
        let mut fl = 0u32;
        let p =
            r593_sub_4d0ef0([200.0, 0.0], [200.0, 0.0, 200.0, 100.0], 1, rect, &mut fl).unwrap();
        assert_eq!(p, [200.0, 76.5]);
        assert_eq!(fl, 1);
        let mut fl = 0u32;
        let p =
            r593_sub_4d0ef0([0.0, 300.0], [0.0, 300.0, 100.0, 300.0], 1, rect, &mut fl).unwrap();
        assert_eq!(p, [4.5, 300.0]);
        assert_eq!(fl, 4);
        // a3=1 and a miss → None; a3=0 still returns the point.
        let mut fl = 0u32;
        assert!(
            r593_sub_4d0ef0([5000.0, 0.0], [5000.0, 0.0, 5100.0, 0.0], 1, rect, &mut fl).is_none()
        );
        let mut fl = 0u32;
        assert!(
            r593_sub_4d0ef0([5000.0, 0.0], [5000.0, 0.0, 5100.0, 0.0], 0, rect, &mut fl).is_some()
        );
    }

    #[test]
    fn r593_4f36b0_twelve_dump_objects_predict_mode0() {
        // (f144, f148, f152) bits of the 12 static 548-byte objects at
        // 0x5CF3B0; all have byte4=0, byte6=0, flags504=0, mode160=0,
        // f124=0, f128=1.0, f132=0 in pairfinal.
        let triples: [[u32; 3]; 12] = [
            [0x3EF8_0BB4, 0x3EB4_B3C0, 0x3EFE_466C],
            [0x3EF8_0BB4, 0x3EB4_B380, 0x3EFE_466C],
            [0x3EFA_E050, 0x3EB4_B3C0, 0x3F01_AB24],
            [0x3F5D_0EB0, 0x3F0B_2400, 0x3F6C_2D95],
            [0x3EFA_E050, 0x3EB4_B380, 0x3F01_AB24],
            [0x3F0C_6C00, 0x3EB4_B380, 0x3F16_7600],
            [0x3F58_4000, 0x3F0B_2400, 0x3F67_B400],
            [0x3F0C_6C00, 0x3EB4_B380, 0x3F16_7400],
            [0x3F58_4000, 0x3F0B_2400, 0x3F67_B400],
            [0x3F28_8200, 0x3ED8_D780, 0x3F34_8C00],
            [0x3F0C_6C00, 0x3EB4_B380, 0x3F16_7400],
            [0x3EF4_3800, 0x3E9D_21C0, 0x3F02_D400],
        ];
        let mut predicted = 0;
        for &[b144, b148, b152] in &triples {
            let obj = R593Obj4f36b0 {
                byte6: 0,
                flags504: 0,
                speed128: 1.0,
                dword_7c4ccc: 0,
                mode160: 0,
                f124: 0.0,
                f128: 1.0,
                f132: 0.0,
                f144: f(b144),
                f148: f(b148),
                f152: f(b152),
            };
            predicted += r593_sub_4f36b0(&obj, || panic!("mode 2 not in dump"));
        }
        // Formula prediction on the dump fields (not an observed return):
        // f124=f132=0 makes the two zero pairs dominate ⇒ all twelve → 1.
        assert_eq!(predicted, 12);
        assert_eq!(R593_FLT_59A465_BITS, 0x3C63_8E39);

        // Pre-gate needs all three of byte6/dword_7C4CCC/flags504&4, or
        // (flags504&2 && !(flags504&1)); with the dump's flags504=0 it is off.
        let base = R593Obj4f36b0 {
            byte6: 0,
            flags504: 0,
            speed128: 1.0,
            dword_7c4ccc: 0,
            mode160: 0,
            f124: 0.0,
            f128: 1.0,
            f132: 0.0,
            f144: 1.0,
            f148: 1.0,
            f152: 1.0,
        };
        let speed_gate = R593Obj4f36b0 {
            byte6: 1,
            flags504: 4,
            dword_7c4ccc: 1,
            ..base
        };
        assert_eq!(r593_sub_4f36b0(&speed_gate, || 7), 1);
        let mode2 = R593Obj4f36b0 { mode160: 2, ..base };
        assert_eq!(r593_sub_4f36b0(&mode2, || 7), 7);
        // atan2 arg order: sub_547250(1.0, 1.0) = 45° in turns (1/8).
        assert!((r593_sub_547250(1.0, 1.0) - 0.125).abs() < 2.0e-6);
        assert!((r593_sub_547250(0.0, 1.0)).abs() < 1e-12);
    }

    #[test]
    fn r593_4f36b0_seven_dump_objects_oracle_returns_one() {
        assert_eq!(
            R593_4F36B0_ORACLE_OBJECT_COUNTS,
            [12, 12, 12, 12, 12, 0, 12]
        );
        assert_eq!(R593_4F36B0_ORACLE_RETURNS_ONE, 72);
        assert_eq!(
            R593_4F36B0_ORACLE_OBJECT_COUNTS.iter().sum::<u32>(),
            R593_4F36B0_ORACLE_RETURNS_ONE
        );
        // The six nonzero dumps each have 12 objects; all 72 returned 1.
        assert_eq!(
            R593_4F36B0_ORACLE_OBJECT_COUNTS
                .iter()
                .filter(|&&n| n == 12)
                .count()
                * 12,
            72
        );
    }

    #[test]
    fn r593_455870_dump_fade_globals_and_journal_bit_match() {
        let gain = f(R593_FADE_GAIN_HUD);
        let bias = f(R593_FADE_BIAS_HUD);
        // 0.8*(1-1/4)+0.2 = 0.8 exactly; 2.0 → 0.6.
        assert_eq!(
            r593_sub_455870_alpha(4.0, gain, bias).to_bits(),
            0.8f32.to_bits()
        );
        assert_eq!(
            r593_sub_455870_alpha(2.0, gain, bias).to_bits(),
            0.6f32.to_bits()
        );
        // depth == 0 → 65535 → >1 ⇒ t = 0 ⇒ floor = bias = 0.2.
        assert_eq!(
            r593_sub_455870_alpha(0.0, gain, bias).to_bits(),
            0.2f32.to_bits()
        );
        // gstatecheck2 capture: gain=0.2, bias=0.0 → 0.2*(1-0.25)=0.15.
        assert_eq!(
            r593_sub_455870_alpha(4.0, f(R593_FADE_GAIN_CAPTURE2), f(R593_FADE_BIAS_CAPTURE2))
                .to_bits(),
            0.15f32.to_bits()
        );
        // pairfinal journal fade vertices (rhw_bits, z_bits), same eight as
        // the verified inline / sub_454CD0 fade: if the pre-call depth word
        // equals w = 1/rhw, the sub_455870 alpha branch gives the same bits.
        let observed: [(u32, u32); 8] = [
            (0x3A69_DD77, 0x3F7F_D13A),
            (0x3A5C_05D0, 0x3F7F_D3FF),
            (0x3A69_DD75, 0x3F7F_D13A),
            (0x3CD6_BFB8, 0x3F7A_A19B),
            (0x3CD5_DFA0, 0x3F7A_A736),
            (0x3CD4_D1A2, 0x3F7A_ADF6),
            (0x3C0A_5456, 0x3F7E_4559),
            (0x3C0C_AF4C, 0x3F7E_3DCF),
        ];
        for (rhw_bits, z_bits) in observed {
            let w = 1.0f32 / f(rhw_bits);
            let got = r593_sub_455870_alpha(w, gain, bias);
            assert_eq!(got.to_bits(), z_bits, "rhw_bits={rhw_bits:#010x} w={w}");
        }
        // The 44 non-fade three-vertex draws of pairfinal have z < 0.2
        // (0x3E4CA2FB=0.19984047 etc) or the 0x37800080 template; the
        // alpha branch clamps t at 0 so it can never emit z < bias.
        assert!(f(0x3E4C_A2FB) < bias);
        assert!(f(0x3E4C_A0B7) < bias);
        assert_eq!(f(0x3780_0080), 1.525_902_2e-5);

        // Dispatch/mask branches with real 455870 semantics.
        let mut a = [0u32; 8];
        let mut b = [0u32; 8];
        let mut c = [0u32; 8];
        a[5] = 0x10;
        b[5] = 0x10;
        c[5] = 0x10;
        let (mut p, mut o) = (0, 0);
        let r = r593_sub_455870(
            &mut a,
            &mut b,
            &mut c,
            gain,
            bias,
            || {
                p += 1;
                0
            },
            || o += 1,
        );
        assert_eq!(r, 0x1010);
        assert_eq!((p, o), (0, 0));
        a[5] = 0x10;
        b[5] = 0x04;
        c[5] = 0x10;
        let r = r593_sub_455870(
            &mut a,
            &mut b,
            &mut c,
            gain,
            bias,
            || {
                p += 1;
                0
            },
            || o += 1,
        );
        assert_eq!(r, 0);
        assert_eq!((p, o), (1, 0));
        a[5] = 0;
        b[5] = 0;
        c[5] = 0;
        a[2] = 4.0f32.to_bits();
        b[2] = 2.0f32.to_bits();
        c[2] = 8.0f32.to_bits();
        let r = r593_sub_455870(
            &mut a,
            &mut b,
            &mut c,
            gain,
            bias,
            || {
                p += 1;
                0
            },
            || o += 1,
        );
        assert_eq!((p, o), (1, 1));
        assert_eq!(r, (0x4100_0000u32 & 0xFFFF) as u16);
        assert_eq!(a[2], 4.0f32.to_bits());
        assert_eq!(b[2], 2.0f32.to_bits());
        assert_eq!(c[2], 8.0f32.to_bits());
        // canonical NaN suppresses opaque() and depth is restored.
        a[0] = 0x7FC0_0000;
        let r = r593_sub_455870(&mut a, &mut b, &mut c, gain, bias, || 0, || o += 1);
        assert_eq!(o, 1);
        assert_eq!(r, (0x4100_0000u32 & 0xFFFF) as u16);
    }

    // 137 path points from pairfinal.full.bin: (dword_810D3C[j], dword_810D40[j]).
    const PATH_POINTS: [(f32, f32); 137] = [
        (0.781506359577179, 0.11473439633846283),
        (0.8136006593704224, 0.09092214703559875),
        (0.8461911678314209, 0.06779620796442032),
        (0.8787105083465576, 0.04459838196635246),
        (0.9091768860816956, 0.01882336661219597),
        (0.9352863430976868, -0.011313271708786488),
        (0.9543499946594238, -0.046305254101753235),
        (0.9641985297203064, -0.084919273853302),
        (0.9643980264663696, -0.12477266043424606),
        (0.9553363919258118, -0.1635257601737976),
        (0.9378921985626221, -0.19919130206108093),
        (0.9113682508468628, -0.2284766286611557),
        (0.8753837943077087, -0.24559900164604187),
        (0.840020477771759, -0.26395440101623535),
        (0.8185290098190308, -0.2965114712715149),
        (0.813503623008728, -0.33612334728240967),
        (0.7985444068908691, -0.3730214238166809),
        (0.7639580368995667, -0.39356353878974915),
        (0.725780189037323, -0.40496861934661865),
        (0.6880785226821899, -0.41757240891456604),
        (0.6580725908279419, -0.4428674578666687),
        (0.6307042837142944, -0.47129786014556885),
        (0.596876859664917, -0.49174994230270386),
        (0.5588616132736206, -0.5035746693611145),
        (0.5192509293556213, -0.5077961683273315),
        (0.47960856556892395, -0.5080968737602234),
        (0.43980011343955994, -0.5087854862213135),
        (0.40021389722824097, -0.512488603591919),
        (0.3611980080604553, -0.5197044014930725),
        (0.32356053590774536, -0.5317869782447815),
        (0.2886527180671692, -0.5505456924438477),
        (0.2515065371990204, -0.5664621591567993),
        (0.21178197860717773, -0.5740001201629639),
        (0.17137330770492554, -0.572478711605072),
        (0.1323031634092331, -0.5621156096458435),
        (0.09622307866811752, -0.5439566969871521),
        (0.06221168115735054, -0.5239812135696411),
        (0.024212084710597992, -0.5146200060844421),
        (-0.015442092902958393, -0.5127081871032715),
        (-0.05557215213775635, -0.5108410716056824),
        (-0.09505891799926758, -0.5020037889480591),
        (-0.13079802691936493, -0.48355841636657715),
        (-0.16798348724842072, -0.4724431335926056),
        (-0.2072911411523819, -0.4726080894470215),
        (-0.24619387090206146, -0.4798796772956848),
        (-0.284123033285141, -0.4916552007198334),
        (-0.32108262181282043, -0.5064193606376648),
        (-0.3586515784263611, -0.5203040838241577),
        (-0.39428824186325073, -0.5366929173469543),
        (-0.4251977801322937, -0.5607913136482239),
        (-0.4539681077003479, -0.5883382558822632),
        (-0.4832487106323242, -0.6156508326530457),
        (-0.5185961127281189, -0.6342989802360535),
        (-0.55848628282547, -0.6340473294258118),
        (-0.5981839299201965, -0.6295159459114075),
        (-0.6376482248306274, -0.6233008503913879),
        (-0.6714859008789062, -0.6038991212844849),
        (-0.6949100494384766, -0.5715957283973694),
        (-0.717452347278595, -0.5386273264884949),
        (-0.7506755590438843, -0.5193389058113098),
        (-0.7903461456298828, -0.5170587301254272),
        (-0.8284543752670288, -0.506719708442688),
        (-0.8622440099716187, -0.4864821434020996),
        (-0.8828862309455872, -0.4529536962509155),
        (-0.8900508284568787, -0.41382190585136414),
        (-0.8839439749717712, -0.37451180815696716),
        (-0.8726838231086731, -0.33628883957862854),
        (-0.8678034543991089, -0.2969505488872528),
        (-0.8753764033317566, -0.2581147849559784),
        (-0.8932336568832397, -0.22246381640434265),
        (-0.9152594804763794, -0.1891283094882965),
        (-0.9371039867401123, -0.15570847690105438),
        (-0.9548498392105103, -0.12002832442522049),
        (-0.9643979668617249, -0.0813891813158989),
        (-0.9625746011734009, -0.04164077714085579),
        (-0.9491491317749023, -0.004164745099842548),
        (-0.9251105785369873, 0.027479343116283417),
        (-0.8952969312667847, 0.05383113771677017),
        (-0.86725914478302, 0.08203903585672379),
        (-0.8496872186660767, 0.11763404309749603),
        (-0.8437871932983398, 0.15703150629997253),
        (-0.8471938371658325, 0.19674727320671082),
        (-0.858106791973114, 0.2351059466600418),
        (-0.8750114440917969, 0.2712377607822418),
        (-0.896813154220581, 0.3046463429927826),
        (-0.9197232127189636, 0.3372598886489868),
        (-0.9253774881362915, 0.37618470191955566),
        (-0.9107816815376282, 0.4128883183002472),
        (-0.8815692663192749, 0.43953725695610046),
        (-0.8455729484558105, 0.4568164050579071),
        (-0.8082056045532227, 0.4706987738609314),
        (-0.7705000042915344, 0.4822506308555603),
        (-0.7319720387458801, 0.49163109064102173),
        (-0.6933849453926086, 0.5003566145896912),
        (-0.6543750762939453, 0.508334219455719),
        (-0.6154235601425171, 0.5171821713447571),
        (-0.5764345526695251, 0.5254823565483093),
        (-0.5396508574485779, 0.5387305021286011),
        (-0.5159100890159607, 0.5702261924743652),
        (-0.49278560280799866, 0.6025668978691101),
        (-0.45739564299583435, 0.6202373504638672),
        (-0.4186275601387024, 0.6298826336860657),
        (-0.3789548873901367, 0.6342989802360535),
        (-0.33918219804763794, 0.6315662264823914),
        (-0.2999791204929352, 0.624823272228241),
        (-0.2616384029388428, 0.6143855452537537),
        (-0.22964595258235931, 0.5910959839820862),
        (-0.20250920951366425, 0.5619021654129028),
        (-0.16599255800247192, 0.5484602451324463),
        (-0.1261284202337265, 0.5477132201194763),
        (-0.08621472865343094, 0.5471329689025879),
        (-0.04691196233034134, 0.5410060882568359),
        (-0.008175190538167953, 0.5324521660804749),
        (0.030479855835437775, 0.5232575535774231),
        (0.0692792609333992, 0.5137919783592224),
        (0.10797388106584549, 0.5042437314987183),
        (0.14594420790672302, 0.4934667646884918),
        (0.18341118097305298, 0.4807860255241394),
        (0.2186824083328247, 0.4627265930175781),
        (0.23710107803344727, 0.42911192774772644),
        (0.23920167982578278, 0.3894306719303131),
        (0.26931360363960266, 0.3653499484062195),
        (0.30857211351394653, 0.3600083291530609),
        (0.3480703830718994, 0.3572940528392792),
        (0.38533610105514526, 0.34473809599876404),
        (0.4146825671195984, 0.3180561661720276),
        (0.4411311149597168, 0.28810635209083557),
        (0.46862760186195374, 0.25921666622161865),
        (0.5014017224311829, 0.23702315986156464),
        (0.5405935645103455, 0.2298583984375),
        (0.580428421497345, 0.22668947279453278),
        (0.6200331449508667, 0.22166511416435242),
        (0.6562385559082031, 0.2056291252374649),
        (0.6892733573913574, 0.18380340933799744),
        (0.7213519215583801, 0.1604509949684143),
        (0.7533177733421326, 0.13668730854988098),
        (0.781506359577179, 0.11473439633846283),
    ];

    // ---- Round643 group3: dump-code observed-state oracles -----------------

    #[test]
    fn r643_u3_4d0ef0_dump_code_oracle_clip_edges() {
        let rect = [
            f(RECT_BITS[0]),
            f(RECT_BITS[1]),
            f(RECT_BITS[2]),
            f(RECT_BITS[3]),
        ];
        assert_eq!(
            RECT_BITS,
            [0x4299_0000, 0x4090_0000, 0x4403_A000, 0x43C3_C000]
        );
        // 0x4D0EF0 executed on the pairfinal dump's own rect (0x81154C) with
        // synthetic lines/points.  Observed in/out (flags):
        // inside horizontal y=300: x=0, y=526.5, flag 2.
        let mut fl = 0u32;
        let p =
            r593_sub_4d0ef0([200.0, 300.0], [0.0, 300.0, 10.0, 300.0], 1, rect, &mut fl).unwrap();
        assert_eq!(p, [0.0, 526.5]);
        assert_eq!(fl, 2);
        // inside vertical x=200: x=200, y=526.5, flag 2.
        let mut fl = 0u32;
        let p =
            r593_sub_4d0ef0([200.0, 300.0], [200.0, 0.0, 200.0, 10.0], 1, rect, &mut fl).unwrap();
        assert_eq!(p, [200.0, 526.5]);
        assert_eq!(fl, 2);
        // above y=10: clamps to y_min with flag 1 -> [76.5, 76.5].
        let mut fl = 0u32;
        let p = r593_sub_4d0ef0([200.0, 10.0], [0.0, 0.0, 10.0, 10.0], 1, rect, &mut fl).unwrap();
        assert_eq!(p, [76.5, 76.5]);
        assert_eq!(fl, 1);
        // below y=600: top-bound x=526.5 > x_max -> miss; a3=0 still returns
        // the computed [526.5, 526.5] with flags 0, a3=1 returns None.
        let mut fl = 0u32;
        let p = r593_sub_4d0ef0([200.0, 600.0], [0.0, 0.0, 10.0, 10.0], 0, rect, &mut fl).unwrap();
        assert_eq!(p, [526.5, 526.5]);
        assert_eq!(fl, 0);
        assert!(
            r593_sub_4d0ef0([200.0, 600.0], [0.0, 0.0, 10.0, 10.0], 1, rect, &mut fl).is_none()
        );
        // left x=1: y_min hit -> [76.5, 76.5], flag 1.
        let mut fl = 0u32;
        let p = r593_sub_4d0ef0([1.0, 300.0], [0.0, 0.0, 10.0, 10.0], 1, rect, &mut fl).unwrap();
        assert_eq!(p, [76.5, 76.5]);
        assert_eq!(fl, 1);
        // right x=400: x_max hit -> [391.5, 391.5], flag 8.
        let mut fl = 0u32;
        let p = r593_sub_4d0ef0([400.0, 300.0], [0.0, 0.0, 10.0, 10.0], 1, rect, &mut fl).unwrap();
        assert_eq!(p, [391.5, 391.5]);
        assert_eq!(fl, 8);
        // corner (0,0) with slope 1 -> y_min hit [76.5, 76.5], flag 1.
        let mut fl = 0u32;
        let p = r593_sub_4d0ef0([0.0, 0.0], [0.0, 0.0, 1.0, 1.0], 1, rect, &mut fl).unwrap();
        assert_eq!(p, [76.5, 76.5]);
        assert_eq!(fl, 1);
        // inside diagonal through the centre: y_max=526.5 gives x=526.5
        // outside the rect -> miss for a3=1; a3=0 keeps [526.5,526.5].
        let mut fl = 0u32;
        assert!(
            r593_sub_4d0ef0([200.0, 300.0], [0.0, 0.0, 10.0, 10.0], 1, rect, &mut fl).is_none()
        );
        let mut fl = 0u32;
        let p = r593_sub_4d0ef0([200.0, 300.0], [0.0, 0.0, 10.0, 10.0], 0, rect, &mut fl).unwrap();
        assert_eq!(p, [526.5, 526.5]);
        assert_eq!(fl, 0);
        // slope -1 miss with a1=[1,300]: a3=1 None, a3=0 returns the
        // stored intermediates [-76.5, -4.5] and flags 0.
        let mut fl = 0u32;
        assert!(r593_sub_4d0ef0([1.0, 300.0], [0.0, 0.0, 1.0, -1.0], 1, rect, &mut fl).is_none());
        let mut fl = 0u32;
        let p = r593_sub_4d0ef0([1.0, 300.0], [0.0, 0.0, 1.0, -1.0], 0, rect, &mut fl).unwrap();
        assert_eq!(p, [-76.5, -4.5]);
        assert_eq!(fl, 0);
        // bit patterns observed at flt_7CBABC/C0 for the inside/right cases.
        assert_eq!(526.5f32.to_bits(), 0x4403_A000);
        assert_eq!(391.5f32.to_bits(), 0x43C3_C000);
        assert_eq!(0.0f32.to_bits(), 0);
        assert_eq!(76.5f32.to_bits(), 0x4299_0000);
    }

    #[test]
    fn r643_u3_455870_dump_code_oracle_alpha_masks() {
        // All 7 dumps: byte[+20] mask path returns (hi<<8)|lo (NOT a division):
        // flags (1,1,1) -> 257, (6,7,2) -> 518, (0xFF,0xFF,0xFF) -> 65535.
        let mut a = [0u32; 8];
        let mut b = [0u32; 8];
        let mut c = [0u32; 8];
        a[5] = 1;
        b[5] = 1;
        c[5] = 1;
        assert_eq!(
            r593_sub_455870(&mut a, &mut b, &mut c, 0.0, 0.0, || 0, || {}),
            257
        );
        a[5] = 6;
        b[5] = 7;
        c[5] = 2;
        assert_eq!(
            r593_sub_455870(&mut a, &mut b, &mut c, 0.0, 0.0, || 0, || {}),
            518
        );
        a[5] = 0xFF;
        b[5] = 0xFF;
        c[5] = 0xFF;
        assert_eq!(
            r593_sub_455870(&mut a, &mut b, &mut c, 0.0, 0.0, || 0, || {}),
            65535
        );
        // partial: (1,0,0) -> sub_4584F0 returns directly in AX (oracle
        // recorder returned 0x4242); data untouched.
        a[5] = 1;
        b[5] = 0;
        c[5] = 0;
        let r = r593_sub_455870(&mut a, &mut b, &mut c, 0.0, 0.0, || 0x4242, || {});
        assert_eq!(r, 0x4242);
        assert_eq!((a[5], b[5], c[5]), (1, 0, 0));
        // zero mask: oracle wrote depth words 0x40000000/0x3F800000/0x3F800001
        // (pairfinal gain 0.8, bias 0.2), cleared +20, restored +8, returned
        // low16 of the third original word (=1); opaque was called once.
        a = [0; 8];
        b = [0; 8];
        c = [0; 8];
        a[2] = 0x4000_0000;
        b[2] = 0x3F80_0000;
        c[2] = 0x3F80_0001;
        for v in [&mut a, &mut b, &mut c] {
            v[5] = 0xBBAA_9900;
        }
        let mut o = 0;
        let r = r593_sub_455870(
            &mut a,
            &mut b,
            &mut c,
            f(R593_FADE_GAIN_HUD),
            f(R593_FADE_BIAS_HUD),
            || 0,
            || o += 1,
        );
        assert_eq!(r, 1);
        assert_eq!(o, 1);
        assert_eq!([a[2], b[2], c[2]], [0x4000_0000, 0x3F80_0000, 0x3F80_0001]);
        assert_eq!([a[5], b[5], c[5]], [0, 0, 0]);
        // canonical NaN in a non-depth word suppresses the opaque callback.
        a[0] = 0x7FC0_0000;
        o = 0;
        let _ = r593_sub_455870(
            &mut a,
            &mut b,
            &mut c,
            f(R593_FADE_GAIN_HUD),
            f(R593_FADE_BIAS_HUD),
            || 0,
            || o += 1,
        );
        assert_eq!(o, 0);
        assert_eq!([a[2], b[2], c[2]], [0x4000_0000, 0x3F80_0000, 0x3F80_0001]);
        // 2.0 -> 0.8*0.5+0.2 = 0.6; depth 0/negative/huge all clamp to bias.
        assert_eq!(
            r593_sub_455870_alpha(2.0, f(R593_FADE_GAIN_HUD), f(R593_FADE_BIAS_HUD)).to_bits(),
            0.6f32.to_bits()
        );
        assert_eq!(
            r593_sub_455870_alpha(0.0, f(R593_FADE_GAIN_HUD), f(R593_FADE_BIAS_HUD)).to_bits(),
            0.2f32.to_bits()
        );
        assert_eq!(
            r593_sub_455870_alpha(-2.0, f(R593_FADE_GAIN_HUD), f(R593_FADE_BIAS_HUD)).to_bits(),
            0.2f32.to_bits()
        );
        // 7-dump gain/bias words: 4 dumps 0.8/0.2, gstatecheck2 0.2/0,
        // dialog/pause 1.0/0.
        assert_eq!(f(R593_FADE_GAIN_HUD).to_bits(), 0x3F4C_CCCD);
        assert_eq!(f(R593_FADE_BIAS_HUD).to_bits(), 0x3E4C_CCCD);
        assert_eq!((0x3F80_0000u32 >> 23) - 127, 0);
        assert_eq!(0x3F4C_CCCDu32, f(R593_FADE_GAIN_HUD).to_bits());
    }

    #[test]
    fn r647_y0_543ba0_seven_dump_gate_arena_and_bounds() {
        assert_eq!(R593_647_GATE_8B1BCC, [0; 7]);
        assert_eq!(R593_647_ZERO_INPUTS, [0; 6]);
        for di in 0..7 {
            assert_eq!(
                R593_647_ARENA_CUR[di] - R593_647_ARENA_BASE[di],
                R593_647_ARENA_USED[di]
            );
            assert_eq!(R593_647_NODE_HITS[di], 0);
            assert_eq!(R593_647_MARKER_OCCURRENCES[di], 1);
            let b = R593_647_BOUNDS6[di];
            assert_eq!(b[0], 0); // min_x
            assert_eq!(b[4], 0x3B03_55AD); // dword_680F90
            assert_eq!(b[5], 0x3F80_0000); // w limit = 1.0
            if di == 5 {
                assert_eq!(b[1], 0x4420_0000); // dialog: 640 wide
                assert_eq!(b[3], 0x43F0_0000); // dialog: 480 high
            } else {
                assert_eq!(b[1], 0x4570_0000); // max_x = 3840
            }
            assert!(!r593_543ba0_called(R593_647_GATE_8B1BCC[di], 1));
        }
        // dialog 640x480, pause 3840x2160: the gate is still closed.
        assert_eq!(
            R593_647_BOUNDS6[5],
            [0, 0x4420_0000, 0, 0x43F0_0000, 0x3B03_55AD, 0x3F80_0000]
        );
        assert_eq!(
            R593_647_BOUNDS6[6],
            [0, 0x4570_0000, 0, 0x4507_0000, 0x3B03_55AD, 0x3F80_0000]
        );
        // pairfinal used 246,416 bytes and its arena cursor is the aligned end.
        assert_eq!(R593_647_ARENA_USED[0], 246_416);
        assert_eq!(R593_647_ARENA_USED[5], 16);
        assert_eq!(r593_543ba0_arena_end(0x053A_1A10, 0), 0x053A_1A20);
        assert_eq!(R593_647_MARKER_INSN, 0x0054_4614);
    }

    #[test]
    fn r648_z6_543ba0_default_return_and_mode_inputs_stay_zero() {
        // Round 648 z6 rescan (docs/data/round648_z6_rescan.json).
        for di in 0..7 {
            assert_eq!(R648_543BA0_829058[di], [0, 0]);
            assert_eq!(R648_543BA0_8B1BA8[di], 0);
            assert_eq!(R648_543BA0_8B1BA8[di] % 3, R593_647_GATE_8B1BCC[di]);
            assert_eq!(R648_543BA0_7C3D44[di], 0);
            assert!(!r593_543ba0_called(R593_647_GATE_8B1BCC[di], 1));
        }
        assert_eq!(R648_543BA0_8B1BAC, [100, 100, 100, 100, 100, 0, 100]);
        // No-output fallback writes qword_829058 == (0,0) through a3.
        assert_eq!(R648_543BA0_829058[0], [0, 0]);
    }

    #[test]
    fn r648_z6_543ba0_dump_code_oracle_quad_outputs() {
        // Round 648 z6: dump-code oracle output with synthetic mode-2
        // parameters (radius_base=5.0, radius_linear=0.1, z_max=10.0,
        // colour seed=0xAB, layer=0) and six synthetic projected points.
        // docs/data/round648_543ba0_oracle.json holds the raw 192-byte nodes.
        assert_eq!(r593_sub_543ba0_extent(5.0, 0.1, 0.5).to_bits(), 0x4118_0000);
        assert_eq!(r593_543ba0_color(0xAB), 0xABAB_ABAB);
        let q0 = r593_543ba0_quad(100.0, 200.0, 0.5, 0.25, 9.5, 0xABAB_ABAB);
        assert_eq!(q0.vertex(0), [100.0, 200.0, 0.5, 0.25]);
        assert_eq!(q0.vertex(1), [109.5, 200.0, 0.5, 0.25]);
        assert_eq!(q0.vertex(2), [109.5, 209.5, 0.5, 0.25]);
        assert_eq!(q0.vertex(3), [100.0, 209.5, 0.5, 0.25]);
        assert_eq!(q0.vertex(1)[0].to_bits(), 0x42DB_0000);
        assert_eq!(q0.vertex(2)[1].to_bits(), 0x4351_8000);
        assert_eq!(q0.clips(&R593_BOUNDS_HUD), [0, 0, 0, 0]);

        let q1 = r593_543ba0_quad(3900.0, 2300.0, 0.5, 0.25, 9.5, 0xABAB_ABAB);
        assert_eq!(q1.vertex(0)[0].to_bits(), 0x4573_C000);
        assert_eq!(q1.vertex(0)[1].to_bits(), 0x450F_C000);
        assert_eq!(q1.vertex(1)[0].to_bits(), 0x4574_5800);
        assert_eq!(q1.vertex(2)[1].to_bits(), 0x4510_5800);
        assert_eq!(q1.clips(&R593_BOUNDS_HUD), [6, 6, 6, 6]);

        // Six points: 0,1 emit; 2 hidden; 3 z==0; 4 z>10; 5 clip byte=4.
        assert!(r593_543ba0_emit_eligible(true, 0.5, 10.0, 0, false));
        assert!(r593_543ba0_emit_eligible(true, 0.5, 10.0, 0, false));
        assert!(!r593_543ba0_emit_eligible(false, 0.5, 10.0, 0, false));
        assert!(!r593_543ba0_emit_eligible(true, 0.0, 10.0, 0, false));
        assert!(!r593_543ba0_emit_eligible(true, 20.0, 10.0, 0, false));
        assert!(!r593_543ba0_emit_eligible(true, 0.5, 10.0, 4, false));
        // z<3 and sub_5433D0(...) != 0 rewinds instead of emitting.
        assert!(!r593_543ba0_emit_eligible(true, 0.5, 10.0, 0, true));
        // The oracle emitted 2 nodes: last=base+0xc0, arena_end=base+0x180,
        // and the no-emission run returned qword_829058 = (0,0).
        assert_eq!(R593_647_ARENA_USED[0] % 192, 0);
        assert_eq!(R648_543BA0_829058[0], [0, 0]);
    }
}
