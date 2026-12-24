//! Round 592 Wave 1-E: dump-numeric alignment for the axis-aligned HUD quad
//! clip family.
//!
//! Functions (retail 4.50, image base `0x400000`):
//! * `sub_537150` @ `0x00537150` — four-corner rectangle, scaled/unscaled
//!   template, per-vertex clip code, `sub_454E60`/`9E7FEC` dispatch.
//! * `sub_537F30` @ `0x00537F30` — four vertices in diagonal order, checker
//!   colours, clip code for the first two vertices only, `sub_4543D0`.
//! * `sub_5384D0` @ `0x005384D0` — cursor-anchored hover rectangle from the
//!   `8ADA8C`/`8ADC04` UI tables, span `flt_5A971C`, clip code for all four.
//!
//! Every oracle below is numeric and comes from one of:
//! * `docs/data/pairfinal_state.json` (tick 559) and
//!   `docs/data/gstate_frame1435_state.json` (tick 452), loaded with
//!   `include_str!` in the tests;
//! * raw reads of `build/rdc/pairfinal.full.bin` and
//!   `build/rdc/gstatecheck2.full.bin` (values are embedded as bit patterns
//!   with the source address in the constant name / comment);
//! * `build/recon/extracted/pairfinal_phase1/journal/drawlist.json` +
//!   `stream.bin` frame 1455 (draw 7394/7403 bbox/z/rhw/colour).
//!
//! No image metric is involved.  The three functions all share the static
//! 4 x 32-byte Rvx scratch area at `0x005C2EBC` (v0), `0x005C2EDC` (v1),
//! `0x005C2EFC` (v2), `0x005C2F1C` (v3); byte `+20` of each 32-byte record is
//! the low byte of the `specular` dword (`unk_5C2ED0/EF0/F10/F30` in the
//! decompiler) and carries the clip code.
//!
//! Dump observations that drive the tests (all `pairfinal.full.bin` unless
//! noted):
//! * `0x680F78/7C/80/84/94` = `0.0/3840.0/120.0/2040.0/1.0`
//!   (`0x00000000`, `0x45700000`, `0x42F00000`, `0x44FF0000`, `0x3F800000`);
//! * `0x5C2EB4` = `0x3F7FFF00` = 0.9999847412109375 and `0x5C2EB8` =
//!   `0x37800080` = 1.5259021893143654e-5 (the shared z/rhw template);
//! * `0x853A00/04/08/0C` = `0, 120, 3840, 1920` (HUD fit area written by
//!   `sub_51A120`; the two scalers `sub_49DDA0`/`sub_49DDF0` use
//!   `853A08*arg/640` and `853A0C*arg/480`);
//! * `0x729284` = 1 and `0x8287C0` = 8 (bit 0 clear: `sub_454E60` path);
//! * the stale quad left at `0x5C2EBC` after the frame is
//!   `(3648,2016),(3840,2016),(3840,2160),(3648,2160)`, colour `0xFFFFFFFF`,
//!   z bits `0x3F7FFF00`, rhw bits `0x37800080`, flags all 0;
//! * `gstatecheck2.full.bin` (frame 1435) has bounds `0..3840 x 0..2160`
//!   (`0x680F84 = 0x45070000`), which is the clip window the stale quad's 0
//!   flags are consistent with; the same stale quad is byte-identical in the
//!   five race snapshots (the dialog snapshot has its own 640x480 quad).
//! * `0x8ADBF4` = 1 (map), `0x8ADA84` = 1 (active), `0x8ADC00` = 6 (slot),
//!   `0x8ADBFC` = 0, `0x9E6D54` = 4066 (tick ms), `0x821B30/34` = 365/460
//!   (cursor), `0x5A971C` = `0x42000000` = 32.0 (span);
//!   `dword_8ADA8C[10*1+6]` @ `0x8ADACC` = 0 and `[10*1+0]` @ `0x8ADAB4` = 0;
//!   the map-1 offset pair @ `0x8ADC84`/`0x8ADC88` is `14/11`.
//!
//! In six of the seven canonical snapshots the override gate `0x729284` is 1,
//! so the bodies of `sub_537F30` and `sub_5384D0` are skipped; the dialog
//! snapshot has gate 0 (640x480) but neither body is called there.  That is
//! why `sub_537150` can be closed against observed journal output (draws 7394
//! and 7403) while the other two are reported `partial` in the ledger rows:
//! their dump constants and their gate/early-return outcomes are asserted
//! here, but no dump exercises their drawing body.  Round 642 ran the
//! dialog dump's `sub_537F30` body (gate 0) with live scratch geometry and
//! caller-immediate colours; see `r642_537f30_dialog_gate0_live_quad_matches_dump_code_oracle`.

#![allow(dead_code, clippy::too_many_arguments, clippy::large_enum_variant)]

// ---------------------------------------------------------------------------
// Dump observation constants (raw bits read from the memory dumps)
// ---------------------------------------------------------------------------

/// `dword_729284` @ `0x00729284`, pairfinal / gstatecheck2 = 1 (override gate).
pub const R592_DUMP_GATE_729284: u32 = 1;
/// `dword_8287C0` @ `0x008287C0`, all seven snapshots = 8 (bit 0 is clear).
pub const R592_DUMP_FLAGS_8287C0: u32 = 8;
/// `dword_729284` @ `0x00729284` in the dialog snapshot = 0 (the six other
/// canonical dumps hold 1).  Dialog therefore opens the `gate == 0` bodies of
/// `sub_537F30` / `sub_5384D0`; neither is called in that snapshot.
pub const R592_DIALOG_GATE_729284: u32 = 0;
/// `dword_680F7C` @ `0x00680F7C` in the dialog snapshot = 640.0f.
pub const R592_DIALOG_X_MAX_BITS: u32 = 0x4420_0000;
/// `dword_680F84` @ `0x00680F84` in the dialog snapshot = 480.0f.
pub const R592_DIALOG_Y_MAX_BITS: u32 = 0x43F0_0000;
/// `dword_853A98` @ `0x00853A98` in the dialog snapshot = 640 (fit width).
pub const R592_DIALOG_AREA_W: i32 = 640;
/// `dword_853A9C` @ `0x00853A9C` in the dialog snapshot = 480 (fit height).
pub const R592_DIALOG_AREA_H: i32 = 480;

/// Round 640 code pin for `sub_537F30` @ `0x00537F30`.
///
/// `pairfinal/gstatecheck/gstatecheck2/inputlive/inputlive2/pause` all hold the
/// static 535 B body (sha256/fnv64 below).  The dialog dump's first 5 bytes
/// are a Frida inline hook left by the Round593-A probe:
/// `E9 CF 8C C7 1C` -> `0x00537F30 + 5 + 0x1CC78CCF = 0x1D1B0C04`.  Removing
/// those 5 bytes, dialog `[5..535]` is byte-identical to the static
/// `[5..535]` (same sha256/fnv64) -> 7/7 normalized bodies.
pub const R592_537F30_CODE_SIZE: usize = 535;
/// sha256 of the 535-byte static body (all dumps except the hooked dialog head).
pub const R592_537F30_CODE_SHA256: &str =
    "d8625282e667018a2e77123286019fa0aa17b8508fe36298170a5b2d974abc46";
/// fnv64 of that 535-byte static body.
pub const R592_537F30_CODE_FNV64: u64 = 0x825D_19AC_48AF_5B42;
/// dialog `[1..5]`: the rel32 of the `E9` inline hook at the function entry.
pub const R592_537F30_DIALOG_HOOK_REL32: u32 = 0x1CC7_8CCF;
/// destination of that hook (`0x00537F30 + 5 + rel32`).
pub const R592_537F30_DIALOG_HOOK_TARGET: u32 = 0x1D1B_0C04;
/// dialog `[5..535]` == static `[5..535]` (530 bytes), sha256.
pub const R592_537F30_DIALOG_BODY_SHA256: &str =
    "01445a3df4dc24b60af0689e57bfd905325525d306a340e9b53d9faf9a0e5452";
/// fnv64 of the normalized 530-byte body.
pub const R592_537F30_DIALOG_BODY_FNV64: u64 = 0x1B0B_8793_F26B_0EFC;
/// number of normalized body bytes (`R592_537F30_CODE_SIZE - 5`).
pub const R592_537F30_DIALOG_BODY_SIZE: usize = 530;

/// Dialog snapshot's shared Rvx scratch at `0x005C2EBC` (4 x 32 B):
/// corners (355,201) (387,201) (387,233) (355,233), white, template z/rhw,
/// UV (0,0) (1,0) (1,1) (0,1), all clip flags 0.  This matches the pair-equal
/// write pattern `X_LEFT == 5C2F1C`, `X_RIGHT == 5C2EFC`, `Y_TOP == 5C2EE0`,
/// `Y_BOTTOM == 5C2F20` shared by `sub_536110`, `sub_5365A0`, `sub_536A40`,
/// `sub_537150`, `sub_537C00` and `sub_5384D0`; it does NOT match
/// `sub_537F30`'s write pattern (which would make `5C2EC0 == 5C2F00 == a2`),
/// so it is not evidence that `sub_537F30` ran in dialog.
pub const R592_DIALOG_RVX_X_LEFT_BITS: u32 = 0x43B1_8000; // 355.0
pub const R592_DIALOG_RVX_Y_TOP_BITS: u32 = 0x4349_0000; // 201.0
pub const R592_DIALOG_RVX_X_RIGHT_BITS: u32 = 0x43C1_8000; // 387.0
pub const R592_DIALOG_RVX_Y_BOTTOM_BITS: u32 = 0x4369_0000; // 233.0

/// `dword_680F78` @ `0x00680F78` = 0.0f (`0x00000000`).
pub const R592_DUMP_X_MIN_BITS: u32 = 0x0000_0000;
/// `dword_680F7C` @ `0x00680F7C` = 3840.0f (`0x45700000`).
pub const R592_DUMP_X_MAX_BITS: u32 = 0x4570_0000;
/// `dword_680F80` @ `0x00680F80` = 120.0f (`0x42F00000`).
pub const R592_DUMP_Y_MIN_BITS: u32 = 0x42F0_0000;
/// `dword_680F84` @ `0x00680F84` = 2040.0f (`0x44FF0000`).
pub const R592_DUMP_Y_MAX_BITS: u32 = 0x44FF_0000;
/// `dword_680F94` @ `0x00680F94` = 1.0f (`0x3F800000`), the rhw cut.
pub const R592_DUMP_W_LIMIT_BITS: u32 = 0x3F80_0000;

/// `gstatecheck2.full.bin` frame 1435: `dword_680F80/84` =
/// `0x00000000/0x45070000` = `0.0/2160.0` (full frame clip window).
pub const R592_GSTATE2_Y_MAX_BITS: u32 = 0x4507_0000;

/// `dword_5C2EB4` @ `0x005C2EB4` = 0.9999847412109375f (`0x3F7FFF00`).
pub const R592_DUMP_TEMPLATE_TOP_BITS: u32 = 0x3F7F_FF00;
/// `dword_5C2EB8` @ `0x005C2EB8` = 1.5259021893143654e-5f (`0x37800080`).
pub const R592_DUMP_TEMPLATE_TINY_BITS: u32 = 0x3780_0080;

/// `dword_853A00` @ `0x00853A00` = 0 (HUD fit area left).
pub const R592_DUMP_AREA_X: i32 = 0;
/// `dword_853A04` @ `0x00853A04` = 120 (HUD fit area top).
pub const R592_DUMP_AREA_Y: i32 = 120;
/// `dword_853A08` @ `0x00853A08` = 3840 (HUD fit area width).
pub const R592_DUMP_AREA_W: i32 = 3840;
/// `dword_853A0C` @ `0x00853A0C` = 1920 (HUD fit area height).
pub const R592_DUMP_AREA_H: i32 = 1920;

/// `flt_5A971C` @ `0x005A971C` = 32.0f (`0x42000000`), the `sub_5384D0` span.
pub const R592_DUMP_SPAN_BITS: u32 = 0x4200_0000;
/// `dword_821B30` @ `0x00821B30` = 365 (cursor x, pairfinal).
pub const R592_DUMP_CURSOR_X: i32 = 365;
/// `dword_821B34` @ `0x00821B34` = 460 (cursor y, pairfinal).
pub const R592_DUMP_CURSOR_Y: i32 = 460;
/// `dword_8ADBF4` @ `0x008ADBF4` = 1 (UI map index, pairfinal).
pub const R592_DUMP_MAP_INDEX: i32 = 1;
/// `dword_8ADA84` @ `0x008ADA84` = 1 (UI table active, pairfinal).
pub const R592_DUMP_ACTIVE: i32 = 1;
/// `dword_8ADC00` @ `0x008ADC00` = 6 (current slot, pairfinal).
pub const R592_DUMP_SLOT: i32 = 6;
/// `dword_8ADBFC` @ `0x008ADBFC` = 0 (last 3 ms advance tick, pairfinal).
pub const R592_DUMP_LAST_TICK: i32 = 0;
/// `dword_9E6D54` @ `0x009E6D54` = 4066 (tick ms, pairfinal).
pub const R592_DUMP_TICK_MS: i32 = 4066;
/// `dword_8ADA8C[10*1+6]` @ `0x008ADACC` = 0 (pairfinal, colour gate).
pub const R592_DUMP_COLOR_MAP1_SLOT6: i32 = 0;
/// `dword_8ADA8C[10*1+0]` @ `0x008ADAB4` = 0 (pairfinal, fallback gate).
pub const R592_DUMP_COLOR_MAP1_SLOT0: i32 = 0;
/// `dword_8ADC04[20*1+2*6]` @ `0x008ADC84` = 14 (map-1 slot-6 x offset).
pub const R592_DUMP_OFFSET_X_MAP1_SLOT6: i32 = 14;
/// `dword_8ADC08[20*1+2*6]` @ `0x008ADC88` = 11 (map-1 slot-6 y offset).
pub const R592_DUMP_OFFSET_Y_MAP1_SLOT6: i32 = 11;

/// Journal frame 1455 draw 7394: bbox `[1008,648,1872,864]`, 4 vertices / 6
/// indices, z `1.5e-05` (`0x37800080`), rhw `0.999985` (`0x3F7FFF00`),
/// colour dword `0xFF000000` on all four corners.
pub const R592_JOURNAL_7394_BBOX: [f32; 4] = [1008.0, 648.0, 1872.0, 864.0];
/// Journal frame 1455 draw 7403: bbox `[1386,612,1710,936]`, 4 vertices / 6
/// indices, z `1.5e-05`, rhw `0.999985`, colour dword `0xA0FF0000`.
pub const R592_JOURNAL_7403_BBOX: [f32; 4] = [1386.0, 612.0, 1710.0, 936.0];
/// Draw 7403 vertex colour dword (`stream.bin` offset 16 of each 32-byte Rvx,
/// little-endian bytes `00 00 ff a0`).
pub const R592_JOURNAL_7403_COLOR: u32 = 0xA0FF_0000;
/// Draw 7394 vertex colour dword (little-endian bytes `00 00 00 ff`).
pub const R592_JOURNAL_7394_COLOR: u32 = 0xFF00_0000;

// ---------------------------------------------------------------------------
// Clip window + clip code
// ---------------------------------------------------------------------------

/// The five thresholds the shared clip block reads (`dword_680F78..94`).
/// They are compared as *raw bit patterns* (signed i32) in the retail code;
/// the sign-bit test is kept separate from the magnitude tests.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClipR592 {
    pub x_min_bits: u32,
    pub x_max_bits: u32,
    pub y_min_bits: u32,
    pub y_max_bits: u32,
    pub w_limit_bits: u32,
}

impl ClipR592 {
    /// `pairfinal.full.bin` @ `0x680F78..0x680F94`: `0, 3840, 120, 2040, 1`.
    pub const PAIRFINAL: Self = Self {
        x_min_bits: R592_DUMP_X_MIN_BITS,
        x_max_bits: R592_DUMP_X_MAX_BITS,
        y_min_bits: R592_DUMP_Y_MIN_BITS,
        y_max_bits: R592_DUMP_Y_MAX_BITS,
        w_limit_bits: R592_DUMP_W_LIMIT_BITS,
    };

    /// `gstatecheck2.full.bin` frame 1435 @ `0x680F78..0x680F94`:
    /// `0, 3840, 0, 2160, 1` (full-frame clip while the HUD layer is active).
    pub const GSTATE_FRAME1435_FULL_FRAME: Self = Self {
        x_min_bits: R592_DUMP_X_MIN_BITS,
        x_max_bits: R592_DUMP_X_MAX_BITS,
        y_min_bits: 0x0000_0000,
        y_max_bits: R592_GSTATE2_Y_MAX_BITS,
        w_limit_bits: R592_DUMP_W_LIMIT_BITS,
    };

    pub fn x_min(self) -> f32 {
        f32::from_bits(self.x_min_bits)
    }
    pub fn x_max(self) -> f32 {
        f32::from_bits(self.x_max_bits)
    }
    pub fn y_min(self) -> f32 {
        f32::from_bits(self.y_min_bits)
    }
    pub fn y_max(self) -> f32 {
        f32::from_bits(self.y_max_bits)
    }
    pub fn w_limit(self) -> f32 {
        f32::from_bits(self.w_limit_bits)
    }
}

/// The shared per-vertex clip code (assembly at `0x005372B5..0x00537322` in
/// `sub_537150`, byte-identical blocks in the sibling functions).
///
/// Exact branch order:
/// 1. `signbit(rhw) || (i32)rhw.bits >= (i32)w_limit.bits` -> `16` only
///    (no x/y bits are added in this case);
/// 2. otherwise `y`: sign bit set or `(i32)y.bits < (i32)y_min.bits` -> `8`,
///    else `(i32)y.bits > (i32)y_max.bits` -> `4`;
/// 3. independently `x`: sign bit set or `(i32)x.bits < (i32)x_min.bits` ->
///    `1`, else `(i32)x.bits > (i32)x_max.bits` -> `2`;
/// 4. the y and x nibbles are OR-ed (`8|2 = 10`, `4|1 = 5`, ...).
///
/// The signed-i32 comparisons of raw bits are the actual retail instructions
/// (`test eax,0x80000000` + `cmp eax,[bound]` + `jl/jle`), so `-0.0` (bits
/// `0x80000000`) is "outside" just like any other negative float.
pub fn clip_code_r592(x: f32, y: f32, rhw: f32, clip: &ClipR592) -> u8 {
    let wb = rhw.to_bits();
    if wb & 0x8000_0000 != 0 || (wb as i32) >= (clip.w_limit_bits as i32) {
        return 16;
    }
    let mut code = 0u8;
    let yb = y.to_bits();
    if yb & 0x8000_0000 != 0 || (yb as i32) < (clip.y_min_bits as i32) {
        code = 8;
    } else if (yb as i32) > (clip.y_max_bits as i32) {
        code = 4;
    }
    let xb = x.to_bits();
    if xb & 0x8000_0000 != 0 || (xb as i32) < (clip.x_min_bits as i32) {
        code |= 1;
    } else if (xb as i32) > (clip.x_max_bits as i32) {
        code |= 2;
    }
    code
}

// ---------------------------------------------------------------------------
// Shared 32-byte Rvx vertex
// ---------------------------------------------------------------------------

/// One 32-byte Rvx corner as these functions write it:
/// `x,y,z,rhw` (f32) + `color` (u32) + `flags` (low byte of the specular
/// dword at `+20`).  `u`/`v` at `+24`/`+28` are not touched by these three
/// functions (the dumped stale quad's 0/1 values are leftovers from an earlier
/// textured quad, and journal draw 7403 still has them).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QuadVertexR592 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub rhw: f32,
    pub color: u32,
    pub flags: u8,
}

impl QuadVertexR592 {
    /// Rebuild the on-disk `specular` dword whose low byte is `flags`.
    pub fn spec_dword(&self, preserved_upper_bytes: u32) -> u32 {
        (preserved_upper_bytes & 0xFFFF_FF00) | self.flags as u32
    }
}

/// Where the quad goes after the clip codes are written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuadDrawPathR592 {
    /// `(dword_8287C0 & 1) == 0`: call `sub_454E60(v0, v1, v3, v2)`.
    Sub454E60,
    /// `(dword_8287C0 & 1) != 0`: `sub_469170(0x2BF, 2)`, `9E7FEC(v0,v1,v2,v3)`,
    /// `sub_469170(0x2BF, 0)`.
    Thrash9e7fec,
}

// ---------------------------------------------------------------------------
// sub_537150
// ---------------------------------------------------------------------------

/// Inputs of `sub_537150` that live in memory (all dump values).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub537150EnvR592 {
    pub gate_729284: u32,
    pub flags_8287c0: u32,
    /// `853A00`/`853A04` are the HUD fit-area origin; the two scalers use only
    /// the extents (`853A08`/`853A0C`) but the origin is carried for context.
    pub area_x_853a00: i32,
    pub area_y_853a04: i32,
    pub area_w_853a08: i32,
    pub area_h_853a0c: i32,
    pub clip: ClipR592,
    pub template_top_bits: u32,
    pub template_tiny_bits: u32,
}

impl Sub537150EnvR592 {
    /// `pairfinal.full.bin` / `gstatecheck2.full.bin` (both gate = 1).
    pub const PAIRFINAL: Self = Self {
        gate_729284: R592_DUMP_GATE_729284,
        flags_8287c0: R592_DUMP_FLAGS_8287C0,
        area_x_853a00: R592_DUMP_AREA_X,
        area_y_853a04: R592_DUMP_AREA_Y,
        area_w_853a08: R592_DUMP_AREA_W,
        area_h_853a0c: R592_DUMP_AREA_H,
        clip: ClipR592::PAIRFINAL,
        template_top_bits: R592_DUMP_TEMPLATE_TOP_BITS,
        template_tiny_bits: R592_DUMP_TEMPLATE_TINY_BITS,
    };

    /// `gstatecheck2.full.bin` frame 1435: full-frame clip, fit area
    /// `0,0,3840,2160`.
    pub const GSTATE_FRAME1435: Self = Self {
        gate_729284: R592_DUMP_GATE_729284,
        flags_8287c0: R592_DUMP_FLAGS_8287C0,
        area_x_853a00: 0,
        area_y_853a04: 0,
        area_w_853a08: 3840,
        area_h_853a0c: 2160,
        clip: ClipR592::GSTATE_FRAME1435_FULL_FRAME,
        template_top_bits: R592_DUMP_TEMPLATE_TOP_BITS,
        template_tiny_bits: R592_DUMP_TEMPLATE_TINY_BITS,
    };
}

/// `sub_49DDA0`: signed 32-bit `arg * dword_853A08 / 640` (truncating `idiv`).
#[inline]
pub fn scale_x_49dda0_r592(value: i32, area_w_853a08: i32) -> i32 {
    value.wrapping_mul(area_w_853a08) / 640
}

/// `sub_49DDF0`: signed 32-bit `arg * dword_853A0C / 480` (truncating `idiv`).
#[inline]
pub fn scale_y_49ddf0_r592(value: i32, area_h_853a0c: i32) -> i32 {
    value.wrapping_mul(area_h_853a0c) / 480
}

/// Result of one `sub_537150` call.
#[derive(Clone, Debug, PartialEq)]
pub struct Sub537150OutcomeR592 {
    pub scaled: bool,
    pub vertices: [QuadVertexR592; 4],
    /// `sub_469170(id, value)` calls in source order.
    pub notifications: Vec<(u32, i32)>,
    pub path: QuadDrawPathR592,
}

/// Full model of `sub_537150` (`0x00537150`, 928 B, 6 callers).
///
/// Arguments follow the `__userpurge` registers: `a1@eax = x_left`,
/// `a2@edx = y_top`, `a3@ecx = y_bottom`, `a4@ebx = x_right`, and
/// `a5..a8` are the colours of v0 (top-left), v1 (top-right), v2
/// (bottom-right), v3 (bottom-left).
///
/// * `gate != 0` (pairfinal = 1): all four z = `0x37800080`,
///   rhw = `0x3F7FFF00`; x via `scale_x_49dda0_r592`, y via
///   `scale_y_49ddf0_r592` (640x480 design coordinates -> 3840x1920 content
///   window at the pairfinal area extents).
/// * `gate == 0`: coordinates unchanged, z = `0x3F7FFF00`,
///   rhw = `0x37800080`.
/// * corners are `(a1,a2)`, `(a4,a2)`, `(a4,a3)`, `(a1,a3)`.
/// * every corner gets the shared clip code in its flags byte.
/// * `sub_469170(1,0)` always; then `(0x2BF,2)` + `9E7FEC` + `(0x2BF,0)` only
///   when `(dword_8287C0 & 1) != 0`, otherwise `sub_454E60(v0,v1,v3,v2)`.
pub fn sub_537150_r592(
    env: &Sub537150EnvR592,
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: u32,
    a6: u32,
    a7: u32,
    a8: u32,
) -> Sub537150OutcomeR592 {
    let scaled = env.gate_729284 != 0;
    let (x0, x1, y0, y1) = if scaled {
        (
            scale_x_49dda0_r592(a1, env.area_w_853a08),
            scale_x_49dda0_r592(a4, env.area_w_853a08),
            scale_y_49ddf0_r592(a2, env.area_h_853a0c),
            scale_y_49ddf0_r592(a3, env.area_h_853a0c),
        )
    } else {
        (a1, a4, a2, a3)
    };
    let (z_bits, w_bits) = if scaled {
        (env.template_tiny_bits, env.template_top_bits)
    } else {
        (env.template_top_bits, env.template_tiny_bits)
    };
    let points = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
    let colors = [a5, a6, a7, a8];
    let z = f32::from_bits(z_bits);
    let rhw = f32::from_bits(w_bits);
    let mut vertices = [QuadVertexR592 {
        x: 0.0,
        y: 0.0,
        z,
        rhw,
        color: 0,
        flags: 0,
    }; 4];
    for i in 0..4 {
        vertices[i].x = points[i].0 as f32;
        vertices[i].y = points[i].1 as f32;
        vertices[i].color = colors[i];
        vertices[i].flags = clip_code_r592(vertices[i].x, vertices[i].y, rhw, &env.clip);
    }
    let mut notifications = vec![(1u32, 0i32)];
    let path = if env.flags_8287c0 & 1 == 0 {
        QuadDrawPathR592::Sub454E60
    } else {
        notifications.push((0x2BF, 2));
        notifications.push((0x2BF, 0));
        QuadDrawPathR592::Thrash9e7fec
    };
    Sub537150OutcomeR592 {
        scaled,
        vertices,
        notifications,
        path,
    }
}

// ---------------------------------------------------------------------------
// sub_537F30
// ---------------------------------------------------------------------------

/// Inputs of `sub_537F30` that live in memory.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub537F30EnvR592 {
    pub gate_729284: u32,
    pub flags_8287c0: u32,
    pub clip: ClipR592,
    pub template_top_bits: u32,
    pub template_tiny_bits: u32,
}

impl Sub537F30EnvR592 {
    pub const PAIRFINAL: Self = Self {
        gate_729284: R592_DUMP_GATE_729284,
        flags_8287c0: R592_DUMP_FLAGS_8287C0,
        clip: ClipR592::PAIRFINAL,
        template_top_bits: R592_DUMP_TEMPLATE_TOP_BITS,
        template_tiny_bits: R592_DUMP_TEMPLATE_TINY_BITS,
    };
}

/// Result of one `sub_537F30` call (only produced when the gate is 0).
#[derive(Clone, Debug, PartialEq)]
pub struct Sub537F30OutcomeR592 {
    pub vertices: [QuadVertexR592; 4],
    /// `sub_469170(id, value)` calls in source order.
    pub notifications: Vec<(u32, i32)>,
    /// Always indices `[0, 1]` of `vertices`: `sub_4543D0(v0, v1)`.
    pub clipped_pair: [usize; 2],
}

/// Full model of `sub_537F30` (`0x00537F30`, 535 B, 5 callers).
///
/// * `gate != 0` -> immediate return, no side effects (`None`).  Every dump
///   captured here has `gate = 1`, so this is the only path a dump actually
///   executes.
/// * `gate == 0`: z/rhw template on all four vertices; colours are a5 on the
///   diagonal v0/v3 and a6 on v1/v2; corners are `(a1,a2)`, `(a4,a3)`,
///   `(a4,a2)`, `(a1,a3)` (diagonal order, unlike `sub_537150`).
/// * clip codes are recomputed for **v0 and v1 only**; v2/v3 keep their
///   previous flag bytes (passed in as `previous_flags[2..4]`).
/// * notifications: `(6,1)` before the writes when `8287C0 & 1 != 0`,
///   `(1,0)` after the writes, `(6,0)` after `sub_4543D0` when
///   `8287C0 & 1 != 0`.  With pairfinal's `8287C0 = 8` only `(1,0)` runs.
/// * ends with `sub_4543D0(&v0, &v1)`.
pub fn sub_537f30_r592(
    env: &Sub537F30EnvR592,
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: u32,
    a6: u32,
    previous_flags: [u8; 4],
) -> Option<Sub537F30OutcomeR592> {
    if env.gate_729284 != 0 {
        return None;
    }
    let trace = env.flags_8287c0 & 1 != 0;
    let z = f32::from_bits(env.template_top_bits);
    let rhw = f32::from_bits(env.template_tiny_bits);
    let mut v = [QuadVertexR592 {
        x: 0.0,
        y: 0.0,
        z,
        rhw,
        color: 0,
        flags: 0,
    }; 4];
    // (a1,a2) (a4,a3) (a4,a2) (a1,a3)
    let xs = [a1 as f32, a4 as f32, a4 as f32, a1 as f32];
    let ys = [a2 as f32, a3 as f32, a2 as f32, a3 as f32];
    // a5 -> v0 & v3, a6 -> v1 & v2
    let colors = [a5, a6, a6, a5];
    for i in 0..4 {
        v[i].x = xs[i];
        v[i].y = ys[i];
        v[i].color = colors[i];
        v[i].flags = previous_flags[i];
    }
    v[0].flags = clip_code_r592(v[0].x, v[0].y, rhw, &env.clip);
    v[1].flags = clip_code_r592(v[1].x, v[1].y, rhw, &env.clip);
    let mut notifications = Vec::new();
    if trace {
        notifications.push((6u32, 1i32));
    }
    notifications.push((1u32, 0i32));
    if trace {
        notifications.push((6u32, 0i32));
    }
    Some(Sub537F30OutcomeR592 {
        vertices: v,
        notifications,
        clipped_pair: [0, 1],
    })
}

// ---------------------------------------------------------------------------
// sub_5384D0
// ---------------------------------------------------------------------------

/// Inputs of `sub_5384D0` that live in memory (all pairfinal dump values).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub5384D0StateR592 {
    pub gate_729284: u32,
    pub map_index_8adbf4: i32,
    pub active_8ada84: i32,
    pub cursor_x_821b30: i32,
    pub cursor_y_821b34: i32,
    pub index_8adc00: i32,
    pub tick_ms_9e6d54: i32,
    pub last_tick_8adbfc: i32,
    pub span_5a971c: f32,
    pub clip: ClipR592,
    pub template_top_bits: u32,
    pub template_tiny_bits: u32,
}

impl Sub5384D0StateR592 {
    pub const PAIRFINAL: Self = Self {
        gate_729284: R592_DUMP_GATE_729284,
        map_index_8adbf4: R592_DUMP_MAP_INDEX,
        active_8ada84: R592_DUMP_ACTIVE,
        cursor_x_821b30: R592_DUMP_CURSOR_X,
        cursor_y_821b34: R592_DUMP_CURSOR_Y,
        index_8adc00: R592_DUMP_SLOT,
        tick_ms_9e6d54: R592_DUMP_TICK_MS,
        last_tick_8adbfc: R592_DUMP_LAST_TICK,
        span_5a971c: f32::from_bits(R592_DUMP_SPAN_BITS),
        clip: ClipR592::PAIRFINAL,
        template_top_bits: R592_DUMP_TEMPLATE_TOP_BITS,
        template_tiny_bits: R592_DUMP_TEMPLATE_TINY_BITS,
    };
}

/// Outcome of one `sub_5384D0` call.
#[derive(Clone, Debug, PartialEq)]
pub enum Sub5384D0OutcomeR592 {
    /// gate != 0, map == -2 or active == 0: function returns the tick value
    /// (`dword_9E6D54`) and writes nothing.
    Gated { result: i32 },
    /// gate == 0 but `dword_8ADA8C[10*map + slot]` is 0 both at the current
    /// slot (v8 falls back to 0) and at the fallback slot: returns `v8`,
    /// writes nothing.  This is the path pairfinal's values select if the
    /// gate is cleared in isolation.
    NoColor { result: i32, selected_slot: i32 },
    /// gate == 0 and a non-zero colour at the selected slot: the quad is
    /// filled, clipped and sent through `sub_454E60`.
    Drawn(Sub5384D0DrawR592),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sub5384D0DrawR592 {
    pub slot: i32,
    /// Vertices as passed to `sub_454E60`: rectangle order, z = 0,
    /// rhw = `0x3F7FFF00`, colour `0xFFFFFFFF`.
    pub vertices: [QuadVertexR592; 4],
    /// `sub_469170(id, value)` calls in order: only `(1, colour)` here.
    pub notifications: Vec<(u32, i32)>,
    /// After `sub_454E60`: z is rewritten to `0x3F7FFF00` and rhw to
    /// `0x37800080` for all four vertices (the function's tail at
    /// `0x0053884A..0x0053888C`).
    pub post_vertices: [QuadVertexR592; 4],
    /// When `dword_8ADBFC + 3 < dword_9E6D54`: new `(dword_8ADC00,
    /// dword_8ADBFC)` = `((old+1)%10, tick)`.
    pub next_index: Option<(i32, i32)>,
    /// Return value: the tick when `next_index` is set, else `old+3`.
    pub result: i32,
}

/// Full model of `sub_5384D0` (`0x005384D0`, 1011 B, 3 callers).
///
/// * gate: `dword_729284 != 0 || dword_8ADBF4 == -2 || dword_8ADA84 == 0`
///   -> return tick, no writes (pairfinal values select this).
/// * `slot = dword_8ADC00`; if `colours[10*map + slot] == 0` then `slot = 0`;
///   if `colours[10*map + slot] == 0` too -> return `slot`, no writes.
/// * otherwise `x0 = cursor_x - dword_8ADC04[20*map + 2*slot]`,
///   `y0 = cursor_y - dword_8ADC08[20*map + 2*slot]`, and the quad is
///   `(x0,y0)`, `(x0+flt_5A971C,y0)`, `(x0+span,y0+span)`, `(x0,y0+span)`
///   with colour `-1`, z 0, rhw `0x3F7FFF00`, clip codes for all four.
/// * `sub_469170(1, colour)`; `sub_454E60`; tail sets z `0x3F7FFF00`, rhw
///   `0x37800080`; then advances the slot every 3 ms and returns the tick.
///
/// `colors_8ada8c` is the flat 9 x 10 `dword_8ADA8C` table
/// (`colors[10*map + slot]`); `xy_offsets_8adc04` is the flat 9 x 10 table of
/// the interleaved `(dword_8ADC04[20*map+2*slot],
/// dword_8ADC08[20*map+2*slot])` pairs.
pub fn sub_5384d0_r592(
    st: &Sub5384D0StateR592,
    colors_8ada8c: &[i32],
    xy_offsets_8adc04: &[[i32; 2]],
) -> Sub5384D0OutcomeR592 {
    if st.gate_729284 != 0 || st.map_index_8adbf4 == -2 || st.active_8ada84 == 0 {
        return Sub5384D0OutcomeR592::Gated {
            result: st.tick_ms_9e6d54,
        };
    }
    let base = st.map_index_8adbf4.wrapping_mul(10);
    let mut slot = st.index_8adc00;
    if colors_8ada8c[(base + slot) as usize] == 0 {
        slot = 0;
    }
    let result = slot;
    if colors_8ada8c[(base + slot) as usize] == 0 {
        return Sub5384D0OutcomeR592::NoColor {
            result,
            selected_slot: slot,
        };
    }
    let off = xy_offsets_8adc04[(base + slot) as usize];
    let x0 = st.cursor_x_821b30 - off[0];
    let y0 = st.cursor_y_821b34 - off[1];
    let span = st.span_5a971c;
    let x1 = (x0 as f32) + span;
    let y1 = (y0 as f32) + span;
    let rhw = f32::from_bits(st.template_top_bits);
    let points = [
        (x0 as f32, y0 as f32),
        (x1, y0 as f32),
        (x1, y1),
        (x0 as f32, y1),
    ];
    let mut vertices = [QuadVertexR592 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
        rhw,
        color: 0xFFFF_FFFF,
        flags: 0,
    }; 4];
    for i in 0..4 {
        vertices[i].x = points[i].0;
        vertices[i].y = points[i].1;
        vertices[i].flags = clip_code_r592(points[i].0, points[i].1, rhw, &st.clip);
    }
    let mut post = vertices;
    for p in &mut post {
        p.z = f32::from_bits(st.template_top_bits);
        p.rhw = f32::from_bits(st.template_tiny_bits);
    }
    let next = st.last_tick_8adbfc.wrapping_add(3);
    let (next_index, result) = if next < st.tick_ms_9e6d54 {
        let new_slot = (st.index_8adc00 + 1) % 10;
        (Some((new_slot, st.tick_ms_9e6d54)), st.tick_ms_9e6d54)
    } else {
        (None, next)
    };
    Sub5384D0OutcomeR592::Drawn(Sub5384D0DrawR592 {
        slot,
        vertices,
        notifications: vec![(1u32, colors_8ada8c[(base + slot) as usize])],
        post_vertices: post,
        next_index,
        result,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn pairfinal() -> Value {
        serde_json::from_str(include_str!("../../../docs/data/pairfinal_state.json")).unwrap()
    }

    fn gstate1435() -> Value {
        serde_json::from_str(include_str!(
            "../../../docs/data/gstate_frame1435_state.json"
        ))
        .unwrap()
    }

    fn scalar_i(v: &Value, k: &str) -> i64 {
        v["scalars"][k].as_i64().unwrap()
    }

    /// The dump values (raw addresses / bit patterns) reproduce the two
    /// golden state JSONs' screen, map-gate and tick fields.
    #[test]
    fn r592e_pairfinal_golden_and_dump_constants() {
        let pf = pairfinal();
        assert_eq!(scalar_i(&pf, "display.screen_width"), 3840);
        assert_eq!(scalar_i(&pf, "display.screen_height"), 2160);
        assert_eq!(scalar_i(&pf, "input.map_flag"), 1);
        assert_eq!(scalar_i(&pf, "input.map_index"), 1);
        assert_eq!(scalar_i(&pf, "input.menu.tick_ms"), 4066);
        assert_eq!(scalar_i(&pf, "race.sim_tick"), 559);
        let gs = gstate1435();
        assert_eq!(scalar_i(&gs, "input.map_flag"), 1);
        assert_eq!(scalar_i(&gs, "input.map_index"), 1);
        assert_eq!(scalar_i(&gs, "input.menu.tick_ms"), 3944);
        assert_eq!(scalar_i(&gs, "race.sim_tick"), 452);

        // Raw bits embedded above (pairfinal.full.bin @ printed addresses).
        assert_eq!(
            R592_DUMP_GATE_729284,
            scalar_i(&pf, "input.map_flag") as u32
        );
        assert_eq!(R592_DUMP_MAP_INDEX, scalar_i(&pf, "input.map_index") as i32);
        assert_eq!(
            R592_DUMP_TICK_MS,
            scalar_i(&pf, "input.menu.tick_ms") as i32
        );
        assert_eq!(R592_DUMP_FLAGS_8287C0, 8);

        let clip = ClipR592::PAIRFINAL;
        assert_eq!(clip.x_min_bits, 0x0000_0000);
        assert_eq!(clip.x_max_bits, 0x4570_0000);
        assert_eq!(clip.y_min_bits, 0x42F0_0000);
        assert_eq!(clip.y_max_bits, 0x44FF_0000);
        assert_eq!(clip.w_limit_bits, 0x3F80_0000);
        assert_eq!(clip.x_min(), 0.0);
        assert_eq!(clip.x_max(), 3840.0);
        assert_eq!(clip.y_min(), 120.0);
        assert_eq!(clip.y_max(), 2040.0);
        assert_eq!(clip.w_limit(), 1.0);

        let t = f32::from_bits(R592_DUMP_TEMPLATE_TOP_BITS);
        let tiny = f32::from_bits(R592_DUMP_TEMPLATE_TINY_BITS);
        assert_eq!(t, 0.999_984_74f32);
        assert_eq!(tiny, 0.000_015_259_022f32);
        assert_eq!(t.to_bits(), 0x3F7F_FF00);
        assert_eq!(tiny.to_bits(), 0x3780_0080);
        assert_eq!(R592_DUMP_SPAN_BITS, 0x4200_0000);
        assert_eq!(f32::from_bits(R592_DUMP_SPAN_BITS), 32.0);
        assert_eq!(R592_DUMP_CURSOR_X, 365);
        assert_eq!(R592_DUMP_CURSOR_Y, 460);
        assert_eq!(R592_DUMP_SLOT, 6);
    }

    /// Branch order and raw-bit comparison semantics of the shared clip code
    /// against pairfinal's own thresholds (`0,3840 / 120,2040 / rhw 1`).
    #[test]
    fn r592e_clip_code_branch_order_uses_pairfinal_thresholds() {
        let c = ClipR592::PAIRFINAL;
        // inside, including exact max/min equality (jle / jge are inclusive)
        assert_eq!(clip_code_r592(0.0, 120.0, 0.5, &c), 0);
        assert_eq!(clip_code_r592(3840.0, 2040.0, 0.5, &c), 0);
        assert_eq!(clip_code_r592(3840.0, 120.0, 0.999_999_94, &c), 0);
        // x outside
        assert_eq!(clip_code_r592(-0.5, 500.0, 0.5, &c), 1);
        assert_eq!(clip_code_r592(3840.5, 500.0, 0.5, &c), 2);
        // y outside: 120 is the pairfinal top, not 0
        assert_eq!(clip_code_r592(100.0, 119.0, 0.5, &c), 8);
        assert_eq!(clip_code_r592(100.0, 2041.0, 0.5, &c), 4);
        assert_eq!(clip_code_r592(100.0, 100.0, 0.5, &c), 8);
        // y and x bits are OR-ed
        assert_eq!(clip_code_r592(5000.0, 100.0, 0.5, &c), 8 | 2);
        assert_eq!(clip_code_r592(5000.0, 3000.0, 0.5, &c), 4 | 2);
        assert_eq!(clip_code_r592(-1.0, 3000.0, 0.5, &c), 4 | 1);
        // rhw: sign bit or >= 1.0 returns 16 ONLY (no x/y bits are added)
        assert_eq!(clip_code_r592(5000.0, 3000.0, 1.0, &c), 16);
        assert_eq!(clip_code_r592(100.0, 500.0, 1.000_000_1, &c), 16);
        assert_eq!(clip_code_r592(100.0, 500.0, -0.0, &c), 16);
        // the signed-i32 bit order also makes -0.0 "outside" for x and y
        assert_eq!(clip_code_r592(-0.0, 500.0, 0.5, &c), 1);
        assert_eq!(clip_code_r592(100.0, -0.0, 0.5, &c), 8);
        // the next float above each bound leaves the inside
        assert_eq!(clip_code_r592(3840.0f32.next_up(), 500.0, 0.5, &c), 2);
        assert_eq!(clip_code_r592(100.0, 2040.0f32.next_up(), 0.5, &c), 4);
        assert_eq!(clip_code_r592(100.0, 120.0f32.next_down(), 0.5, &c), 8);
    }

    /// `sub_537150` scaled branch, fed the two unclipped 4-vertex solid HUD
    /// quads that the journal actually recorded with the scaled template
    /// (z bits `0x37800080`, rhw bits `0x3F7FFF00`):
    /// * draw 7394 bbox `[1008,648,1872,864]`, colour `0xFF000000`;
    /// * draw 7403 bbox `[1386,612,1710,936]`, colour `0xA0FF0000`.
    ///
    /// The 640x480-space inputs are recovered by inverting the dump scalers
    /// (`x*3840/640`, `y*1920/480`); they are exact integers.
    #[test]
    fn r592e_537150_scaled_branch_matches_journal_draws_7394_and_7403() {
        let env = Sub537150EnvR592::PAIRFINAL;
        assert!(env.gate_729284 != 0);
        assert_eq!(env.path_from_flags(), QuadDrawPathR592::Sub454E60);

        // draw 7394: (168,162)-(312,216) in 640x480 -> (1008,648)-(1872,864)
        let a = sub_537150_r592(
            &env,
            168,
            162,
            216,
            312,
            R592_JOURNAL_7394_COLOR,
            R592_JOURNAL_7394_COLOR,
            R592_JOURNAL_7394_COLOR,
            R592_JOURNAL_7394_COLOR,
        );
        assert!(a.scaled);
        assert_eq!(a.vertices[0].x, 1008.0);
        assert_eq!(a.vertices[0].y, 648.0);
        assert_eq!(a.vertices[1].x, 1872.0);
        assert_eq!(a.vertices[1].y, 648.0);
        assert_eq!(a.vertices[2].x, 1872.0);
        assert_eq!(a.vertices[2].y, 864.0);
        assert_eq!(a.vertices[3].x, 1008.0);
        assert_eq!(a.vertices[3].y, 864.0);
        assert_eq!(
            [
                a.vertices[0].x,
                a.vertices[0].y,
                a.vertices[2].x,
                a.vertices[2].y
            ],
            R592_JOURNAL_7394_BBOX
        );
        for v in &a.vertices {
            assert_eq!(v.z.to_bits(), 0x3780_0080);
            assert_eq!(v.rhw.to_bits(), 0x3F7F_FF00);
            assert_eq!(v.color, R592_JOURNAL_7394_COLOR);
            assert_eq!(v.flags, 0);
        }

        // draw 7403: (231,153)-(285,234) -> (1386,612)-(1710,936), dword 0xA0FF0000
        let b = sub_537150_r592(
            &env,
            231,
            153,
            234,
            285,
            R592_JOURNAL_7403_COLOR,
            R592_JOURNAL_7403_COLOR,
            R592_JOURNAL_7403_COLOR,
            R592_JOURNAL_7403_COLOR,
        );
        assert_eq!(
            [
                b.vertices[0].x,
                b.vertices[0].y,
                b.vertices[2].x,
                b.vertices[2].y
            ],
            R592_JOURNAL_7403_BBOX
        );
        assert_eq!(
            [
                b.vertices[0].x,
                b.vertices[0].y,
                b.vertices[1].x,
                b.vertices[1].y,
                b.vertices[2].x,
                b.vertices[2].y,
                b.vertices[3].x,
                b.vertices[3].y,
            ],
            [1386.0, 612.0, 1710.0, 612.0, 1710.0, 936.0, 1386.0, 936.0]
        );
        for v in &b.vertices {
            assert_eq!(v.z.to_bits(), 0x3780_0080);
            assert_eq!(v.rhw.to_bits(), 0x3F7F_FF00);
            assert_eq!(v.color, R592_JOURNAL_7403_COLOR);
            assert_eq!(v.flags, 0);
        }
        // journal draw 7403 still carries unit UVs (537150 never writes +24/+28).
        assert_eq!(b.notifications, vec![(1u32, 0i32)]);
    }

    /// The stale four-vertex Rvx quad left at `0x005C2EBC` in the **five race**
    /// memory dumps is exactly `sub_537150`'s unscaled-gate output for
    /// `a1=3648,a2=2016,a3=2160,a4=3840`, white corners.
    ///
    /// Its stored flag bytes are all 0, which equals the clip code under
    /// `gstatecheck2`'s full-frame bounds (y max 2160) but NOT under
    /// pairfinal's 2040 bottom bound: the stale quad was clipped when a full
    /// frame window was active.  Both facts are asserted numerically.
    #[test]
    fn r592e_537150_unscaled_branch_matches_dumped_stale_quad() {
        // Dumped at 0x5C2EBC..0x5C2F3C (bit-exact values from pairfinal.full.bin).
        let dumped_xy = [
            (3648.0f32, 2016.0f32),
            (3840.0, 2016.0),
            (3840.0, 2160.0),
            (3648.0, 2160.0),
        ];

        let mut env = Sub537150EnvR592::PAIRFINAL;
        env.gate_729284 = 0;
        let out = sub_537150_r592(
            &env,
            3648,
            2016,
            2160,
            3840,
            0xFFFF_FFFF,
            0xFFFF_FFFF,
            0xFFFF_FFFF,
            0xFFFF_FFFF,
        );
        assert!(!out.scaled);
        for i in 0..4 {
            assert_eq!((out.vertices[i].x, out.vertices[i].y), dumped_xy[i]);
            assert_eq!(out.vertices[i].z.to_bits(), 0x3F7F_FF00);
            assert_eq!(out.vertices[i].rhw.to_bits(), 0x3780_0080);
            assert_eq!(out.vertices[i].color, 0xFFFF_FFFF);
        }
        // pairfinal bounds give the stale, now-inconsistent, [0,0,4,4].
        assert_eq!(
            [
                out.vertices[0].flags,
                out.vertices[1].flags,
                out.vertices[2].flags,
                out.vertices[3].flags
            ],
            [0, 0, 4, 4]
        );

        // gstatecheck2 full-frame bounds reproduce the stored flag bytes 0.
        let mut gs = Sub537150EnvR592::GSTATE_FRAME1435;
        gs.gate_729284 = 0;
        let out_gs = sub_537150_r592(
            &gs,
            3648,
            2016,
            2160,
            3840,
            0xFFFF_FFFF,
            0xFFFF_FFFF,
            0xFFFF_FFFF,
            0xFFFF_FFFF,
        );
        assert_eq!(
            [
                out_gs.vertices[0].flags,
                out_gs.vertices[1].flags,
                out_gs.vertices[2].flags,
                out_gs.vertices[3].flags
            ],
            [0, 0, 0, 0]
        );
        for i in 0..4 {
            assert_eq!((out_gs.vertices[i].x, out_gs.vertices[i].y), dumped_xy[i]);
            assert_eq!(out_gs.vertices[i].z.to_bits(), 0x3F7F_FF00);
            assert_eq!(out_gs.vertices[i].rhw.to_bits(), 0x3780_0080);
        }
    }

    /// `(dword_8287C0 & 1)` selects `sub_454E60` (pairfinal has 8 -> clear)
    /// versus the `9E7FEC` trace path; notification order follows the asm.
    #[test]
    fn r592e_537150_notify_order_follows_8287c0_bit() {
        let env = Sub537150EnvR592::PAIRFINAL;
        let out = sub_537150_r592(&env, 10, 200, 300, 400, 1, 2, 3, 4);
        assert_eq!(out.path, QuadDrawPathR592::Sub454E60);
        assert_eq!(out.notifications, vec![(1u32, 0i32)]);

        let mut trace = Sub537150EnvR592::PAIRFINAL;
        trace.flags_8287c0 = R592_DUMP_FLAGS_8287C0 | 1;
        let out = sub_537150_r592(&trace, 10, 200, 300, 400, 1, 2, 3, 4);
        assert_eq!(out.path, QuadDrawPathR592::Thrash9e7fec);
        assert_eq!(
            out.notifications,
            vec![(1u32, 0i32), (0x2BFu32, 2i32), (0x2BFu32, 0i32)]
        );
    }

    /// `sub_537F30`: the pairfinal gate value (1) makes the entry skip the
    /// whole body (`None`, no notifications).  With the gate cleared, the
    /// dump's template/thresholds/`8287C0=8` give the diagonal-order corners,
    /// checker colours, clip codes on v0/v1 only (v2/v3 preserve old flags)
    /// and exactly one `(1,0)` notification.
    #[test]
    fn r592e_537f30_pairfinal_gate_skips_body_and_model_uses_dump_constants() {
        let env = Sub537F30EnvR592::PAIRFINAL;
        assert_eq!(env.gate_729284, R592_DUMP_GATE_729284);
        assert!(sub_537f30_r592(
            &env,
            100,
            100,
            2100,
            4000,
            0x11223344,
            0x55667788,
            [0, 0, 0, 0]
        )
        .is_none());

        let mut open = Sub537F30EnvR592::PAIRFINAL;
        open.gate_729284 = 0;
        let out = sub_537f30_r592(
            &open,
            100,
            100,
            2100,
            4000,
            0x11223344,
            0x55667788,
            [0, 0, 0x77, 0x88],
        )
        .unwrap();
        assert_eq!(
            [
                (out.vertices[0].x, out.vertices[0].y),
                (out.vertices[1].x, out.vertices[1].y),
                (out.vertices[2].x, out.vertices[2].y),
                (out.vertices[3].x, out.vertices[3].y),
            ],
            [
                (100.0, 100.0),
                (4000.0, 2100.0),
                (4000.0, 100.0),
                (100.0, 2100.0)
            ]
        );
        assert_eq!(
            [
                out.vertices[0].color,
                out.vertices[1].color,
                out.vertices[2].color,
                out.vertices[3].color
            ],
            [0x1122_3344, 0x5566_7788, 0x5566_7788, 0x1122_3344]
        );
        for v in &out.vertices {
            assert_eq!(v.z.to_bits(), 0x3F7F_FF00);
            assert_eq!(v.rhw.to_bits(), 0x3780_0080);
        }
        // v0 (100,100): y < 120 -> 8; v1 (4000,2100): y > 2040 -> 4, x > 3840 -> 2.
        // v2/v3 are NOT clipped here and keep the previous flag bytes.
        assert_eq!(out.vertices[0].flags, 8);
        assert_eq!(out.vertices[1].flags, 4 | 2);
        assert_eq!(out.vertices[2].flags, 0x77);
        assert_eq!(out.vertices[3].flags, 0x88);
        assert_eq!(out.notifications, vec![(1u32, 0i32)]);
        assert_eq!(out.clipped_pair, [0, 1]);
    }

    /// Round 640 seven-dump re-read for `sub_537F30`:
    /// * dialog is the only dump with `dword_729284 = 0`; its clip window is
    ///   640x480 (`680F7C=0x44200000`, `680F84=0x43F00000`, `853A98/9C=640/480`).
    /// * dialog's `0x537F30` entry is an `E9 rel32` inline hook (`rel32 =
    ///   0x1CC78CCF`, target `0x1D1B0C04`); after dropping the 5 hook bytes the
    ///   530-byte body equals the static body, so the normalized code pin is
    ///   7/7.
    /// * with the dialog gate 0 and 640x480 window the model draws the four
    ///   diagonal corners; the *observed* dialog scratch at 5C2EBC has the
    ///   pair-equal pattern of the 536110/5365A0/537150 family, NOT the
    ///   `5C2EC0 == 5C2F00` pattern `sub_537F30` would leave, so the dump still
    ///   has no `sub_537F30` call (the row stays partial).
    #[test]
    fn r592e_537f30_dialog_gate_zero_hook_normalization_and_scratch_pattern() {
        assert_eq!(R592_DUMP_GATE_729284, 1);
        assert_eq!(R592_DIALOG_GATE_729284, 0);
        assert_eq!(R592_DIALOG_X_MAX_BITS, 640.0f32.to_bits());
        assert_eq!(R592_DIALOG_Y_MAX_BITS, 480.0f32.to_bits());
        assert_eq!(R592_DIALOG_AREA_W, 640);
        assert_eq!(R592_DIALOG_AREA_H, 480);
        assert_eq!(
            0x0053_7F30i64 + 5 + (R592_537F30_DIALOG_HOOK_REL32 as i32) as i64,
            R592_537F30_DIALOG_HOOK_TARGET as i64
        );
        assert_eq!(R592_537F30_CODE_SIZE - 5, R592_537F30_DIALOG_BODY_SIZE);
        assert_eq!(R592_537F30_CODE_FNV64, 0x825D_19AC_48AF_5B42);
        assert_eq!(R592_537F30_DIALOG_BODY_FNV64, 0x1B0B_8793_F26B_0EFC);

        // Dialog gate 0 + dialog clip: the body model now produces a quad.
        let mut env = Sub537F30EnvR592::PAIRFINAL;
        env.gate_729284 = R592_DIALOG_GATE_729284;
        env.clip.x_max_bits = R592_DIALOG_X_MAX_BITS;
        env.clip.y_max_bits = R592_DIALOG_Y_MAX_BITS;
        let out = sub_537f30_r592(
            &env,
            355,
            201,
            233,
            387,
            0xFFFF_FFFF,
            0xFFFF_FFFF,
            [0, 0, 0, 0],
        )
        .unwrap();
        assert_eq!(
            [
                (out.vertices[0].x, out.vertices[0].y),
                (out.vertices[1].x, out.vertices[1].y),
                (out.vertices[2].x, out.vertices[2].y),
                (out.vertices[3].x, out.vertices[3].y),
            ],
            [
                (355.0, 201.0),
                (387.0, 233.0),
                (387.0, 201.0),
                (355.0, 233.0)
            ]
        );
        // 537F30's model writes 5C2EC0 = 5C2F00 = a2; the dialog scratch has
        // 201 and 233 there, so the observed quad cannot be its output.
        assert_ne!(R592_DIALOG_RVX_Y_TOP_BITS, R592_DIALOG_RVX_Y_BOTTOM_BITS);

        // Actual dialog scratch (pair-equal 536110 family pattern).
        assert_eq!(R592_DIALOG_RVX_X_LEFT_BITS, 355.0f32.to_bits());
        assert_eq!(R592_DIALOG_RVX_Y_TOP_BITS, 201.0f32.to_bits());
        assert_eq!(R592_DIALOG_RVX_X_RIGHT_BITS, 387.0f32.to_bits());
        assert_eq!(R592_DIALOG_RVX_Y_BOTTOM_BITS, 233.0f32.to_bits());
        assert_eq!(R592_DIALOG_RVX_X_LEFT_BITS, 0x43B1_8000);
        assert_eq!(R592_DIALOG_RVX_Y_TOP_BITS, 0x4349_0000);
        assert_eq!(R592_DIALOG_RVX_X_RIGHT_BITS, 0x43C1_8000);
        assert_eq!(R592_DIALOG_RVX_Y_BOTTOM_BITS, 0x4369_0000);
    }

    /// `sub_5384D0` with pairfinal's exact memory values: gate 1 -> return
    /// tick 4066; if only the gate is cleared, slot 6's colour is 0 so the
    /// index falls back to 0, whose colour is also 0 -> return 0, no write.
    /// The table offsets 14/11 would place the quad at cursor-(14,11) =
    /// (351,449) with span 32 (member side), all inside the pairfinal clip.
    #[test]
    fn r592e_5384d0_pairfinal_gate_and_early_return_from_dump_tables() {
        let st = Sub5384D0StateR592::PAIRFINAL;
        let mut colors = [0i32; 90];
        colors[10 * 1 + 6] = R592_DUMP_COLOR_MAP1_SLOT6;
        colors[10 * 1] = R592_DUMP_COLOR_MAP1_SLOT0;
        let mut offsets = [[0i32; 2]; 90];
        for i in 0..10 {
            offsets[10 * 1 + i] = [R592_DUMP_OFFSET_X_MAP1_SLOT6, R592_DUMP_OFFSET_Y_MAP1_SLOT6];
        }
        assert_eq!(st.tick_ms_9e6d54, R592_DUMP_TICK_MS);

        assert_eq!(
            sub_5384d0_r592(&st, &colors, &offsets),
            Sub5384D0OutcomeR592::Gated { result: 4066 }
        );

        let mut open = st;
        open.gate_729284 = 0;
        assert_eq!(
            sub_5384d0_r592(&open, &colors, &offsets),
            Sub5384D0OutcomeR592::NoColor {
                result: 0,
                selected_slot: 0
            }
        );
        // If the dump colour gate ever became non-zero, the geometry is the
        // cursor-anchored 32x32 square (dumped offsets 14/11, span 32).
        let mut lit = colors;
        lit[10 * 1 + 6] = 1;
        lit[10 * 1] = 1;
        match sub_5384d0_r592(&open, &lit, &offsets) {
            Sub5384D0OutcomeR592::Drawn(d) => {
                assert_eq!(d.slot, 6);
                assert_eq!(
                    [
                        (d.vertices[0].x, d.vertices[0].y),
                        (d.vertices[1].x, d.vertices[1].y),
                        (d.vertices[2].x, d.vertices[2].y),
                        (d.vertices[3].x, d.vertices[3].y),
                    ],
                    [
                        (351.0, 449.0),
                        (383.0, 449.0),
                        (383.0, 481.0),
                        (351.0, 481.0)
                    ]
                );
                for v in &d.vertices {
                    assert_eq!(v.color, 0xFFFF_FFFF);
                    assert_eq!(v.flags, 0);
                    assert_eq!(v.z, 0.0);
                    assert_eq!(v.rhw.to_bits(), 0x3F7F_FF00);
                }
                for v in &d.post_vertices {
                    assert_eq!(v.z.to_bits(), 0x3F7F_FF00);
                    assert_eq!(v.rhw.to_bits(), 0x3780_0080);
                }
                assert_eq!(d.notifications, vec![(1u32, 1i32)]);
                assert_eq!(d.next_index, Some((7, 4066)));
                assert_eq!(d.result, 4066);
            }
            other => panic!("expected Drawn, got {other:?}"),
        }
    }

    impl Sub537150EnvR592 {
        /// Tiny helper kept next to the env to make the path assertion read
        /// like the decompiled test `(dword_8287C0 & 1) == 0`.
        fn path_from_flags(&self) -> QuadDrawPathR592 {
            if self.flags_8287c0 & 1 == 0 {
                QuadDrawPathR592::Sub454E60
            } else {
                QuadDrawPathR592::Thrash9e7fec
            }
        }
    }

    /// Round 642 — `sub_537F30` observed-state oracle on the **dialog** dump
    /// (`729284 = 0`, the only dump whose gate opens the body).  The dialog
    /// entry is an inline hook (`E9 CF 8C C7 1C`); its 5 prologue bytes are
    /// restored from pairfinal (patched sha256
    /// `d8625282e667018a2e77123286019fa0aa17b8508fe36298170a5b2d974abc46`,
    /// identical to the static exe).
    ///
    /// Rectangle = the live dialog 4x32-byte Rvx scratch at `0x5C2EBC`,
    /// corners `(355,201)..(387,233)`; the four `(a5,a6)` colour pairs are the
    /// immediates caller `sub_537B20` pushes at `0x537B73..0x537BEE`.  The
    /// dumped body was executed with those 6 args; `0x469170`/`0x4543D0` were
    /// stubbed to record their arguments.  All 4 quads match this model
    /// bit-for-bit (x/y/colour/flags, z/rhw template, `(1,0)` notification,
    /// draw pair `0x5C2EBC/0x5C2EDC`); plus two clip-boundary probes derived
    /// from dialog's `640x480` bounds.  `8287C0 = 8` in all dumps, so the
    /// `(6,1)/(6,0)` trace branch is still synthetic-only.
    #[test]
    fn r642_537f30_dialog_gate0_live_quad_matches_dump_code_oracle() {
        let env = Sub537F30EnvR592 {
            gate_729284: R592_DIALOG_GATE_729284,
            flags_8287c0: R592_DUMP_FLAGS_8287C0,
            clip: ClipR592 {
                x_min_bits: R592_DUMP_X_MIN_BITS,
                x_max_bits: R592_DIALOG_X_MAX_BITS,
                y_min_bits: R592_DUMP_Y_MIN_BITS,
                y_max_bits: R592_DIALOG_Y_MAX_BITS,
                w_limit_bits: R592_DUMP_W_LIMIT_BITS,
            },
            template_top_bits: R592_DUMP_TEMPLATE_TOP_BITS,
            template_tiny_bits: R592_DUMP_TEMPLATE_TINY_BITS,
        };
        // (a1, a2, a3, a4, a5, a6, [(x, y, colour, flags); 4])
        let cases: [(i32, i32, i32, i32, u32, u32, [(f32, f32, u32, u8); 4]); 6] = [
            (
                355,
                200,
                233,
                387,
                0xFF72_7EB3,
                0xFF00_0000,
                [
                    (355.0, 200.0, 0xFF72_7EB3, 0),
                    (387.0, 233.0, 0xFF00_0000, 0),
                    (387.0, 200.0, 0xFF00_0000, 0),
                    (355.0, 233.0, 0xFF72_7EB3, 0),
                ],
            ),
            (
                387,
                200,
                233,
                387,
                0xFF72_7EB3,
                0xFF00_0000,
                [
                    (387.0, 200.0, 0xFF72_7EB3, 0),
                    (387.0, 233.0, 0xFF00_0000, 0),
                    (387.0, 200.0, 0xFF00_0000, 0),
                    (387.0, 233.0, 0xFF72_7EB3, 0),
                ],
            ),
            (
                355,
                200,
                200,
                387,
                0xFF72_7EB3,
                0xFF72_7EB3,
                [
                    (355.0, 200.0, 0xFF72_7EB3, 0),
                    (387.0, 200.0, 0xFF72_7EB3, 0),
                    (387.0, 200.0, 0xFF72_7EB3, 0),
                    (355.0, 200.0, 0xFF72_7EB3, 0),
                ],
            ),
            (
                355,
                232,
                233,
                387,
                0xFF00_0000,
                0xFF00_0000,
                [
                    (355.0, 232.0, 0xFF00_0000, 0),
                    (387.0, 233.0, 0xFF00_0000, 0),
                    (387.0, 232.0, 0xFF00_0000, 0),
                    (355.0, 233.0, 0xFF00_0000, 0),
                ],
            ),
            (
                -100,
                400,
                500,
                700,
                0x1122_3344,
                0x5566_7788,
                [
                    (-100.0, 400.0, 0x1122_3344, 1),
                    (700.0, 500.0, 0x5566_7788, 6),
                    (700.0, 400.0, 0x5566_7788, 0),
                    (-100.0, 500.0, 0x1122_3344, 0),
                ],
            ),
            (
                640,
                480,
                0,
                0,
                0x0102_0304,
                0x0506_0708,
                [
                    (640.0, 480.0, 0x0102_0304, 0),
                    (0.0, 0.0, 0x0506_0708, 8),
                    (0.0, 480.0, 0x0506_0708, 0),
                    (640.0, 0.0, 0x0102_0304, 0),
                ],
            ),
        ];
        for (i, (a1, a2, a3, a4, a5, a6, exp)) in cases.iter().enumerate() {
            let out = sub_537f30_r592(&env, *a1, *a2, *a3, *a4, *a5, *a6, [0, 0, 0, 0]).unwrap();
            for (j, v) in out.vertices.iter().enumerate() {
                let e = exp[j];
                assert_eq!(
                    (v.x, v.y, v.color, v.flags),
                    e,
                    "dialog oracle case {i} vertex {j}"
                );
                assert_eq!(v.z.to_bits(), R592_DUMP_TEMPLATE_TOP_BITS);
                assert_eq!(v.rhw.to_bits(), R592_DUMP_TEMPLATE_TINY_BITS);
            }
            assert_eq!(out.notifications, vec![(1u32, 0i32)]);
            assert_eq!(out.clipped_pair, [0, 1]);
        }
    }
}
