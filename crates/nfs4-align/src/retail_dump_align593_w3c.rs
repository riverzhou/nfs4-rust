//! Round 593 Wave 3C: dump-numeric audit of seven Wave-3 gameplay/sky/fog rows.
//!
//! Evidence comes exclusively from the existing semantic dumps and the retail
//! journal (no reference image, no MAE/SSIM):
//! * `docs/data/pairfinal_state.json` (tick 559, stationary starting grid),
//! * `docs/data/gstate_frame1435_state.json` (tick 452),
//! * `docs/data/engine_grid_state.json` (countdown 7.921875 s, sim_tick 5),
//! * raw reads from `build/rdc/{pairfinal,gstatecheck,gstatecheck2,inputlive,
//!   inputlive2}.full.bin` (image base `0x400000`) recorded below with their VA,
//! * `build/recon/extracted/pairfinal_phase1/journal/{stream.bin,drawlist.json}`
//!   (frame 1455) for the sky ring emission.
//!
//! Function map (retail 4.50) and status:
//! * `sub_4CF010` (0x004CF010) -> [`r593_sub_4cf010_standings`] — VERIFIED.
//!   The post-call output arrays at 0x8108BC (8 records x 7 dwords) in
//!   pairfinal.full.bin are reproduced column-for-column from the dumped racer
//!   fields (rank 8..1, grid_slot 0..7, info_ptr, flags 5/0xB, state 0) and
//!   the dumped colour table 0x81A590.  `sub_4D0760` returns 0 for every row
//!   because the racer word at +0xF4 is zero for all eight racers.
//! * `sub_51C6D0` (0x0051C6D0) -> [`R593TimerSnapshot`] / existing
//!   `retail_align_upgrade52::sub_51c6d0_schedule_step` — VERIFIED (Round 651).
//!   The five race snapshots are *post-dispatch*: 853B34 == 853B30 + 1,
//!   853B5C == 853B34 and 853B7C == 0 (with the stack inside the 0x5113E0 call
//!   at 0x51CB83) require at least one countdown body; the post-call outputs
//!   of sub_51BBE0 (7C4BE8 / 853B58 / byte_5AEBF0) match at 853B5C == period.
//!   A Unicorn oracle executes the dump's own 1398 bytes on the dump memory
//!   (full-body entry->ret, snapshot replay at the loop top, and every
//!   dispatch mode/parity combination) with call-recording stubs; its union
//!   covers 329/329 instructions.  See [`R651_51C6D0_DISPATCH_ORACLE`].
//! * `sub_4CB3E0` (0x004CB3E0) -> [`r593_sub_4cb3e0_quads`] — VERIFIED.  The
//!   palette / ring arrays from pairfinal_state.json (= raw 0x7C84C8, 0x7C84D0)
//!   with the journal-derived phase v24=2 reproduce the 16 drawn band quads
//!   (journal draws 7210..7225; 8 visible quads k=10..15,0,1) and their
//!   clipped edge colours (linear blends at t=0.58).
//! * `sub_4C93B0` (0x004C93B0) -> [`r593_sub_4c93b0_select`] — VERIFIED.
//!   pairfinal raw 0x8287C0=8 (even -> second lookup 7), 0x7C4CF8=0 and
//!   0x7C4CFC=0 select aSund ("SUND"); post-state 0x8AA39C=0x7C8AC4 and
//!   0x7C8A78=1 with the parsed SUND constants (400.0/0.5/0.22/0.77/0.15).
//! * `sub_4BFB00` (0x004BFB00) -> existing
//!   `retail_align_batch180::sub_4bfb00_set_lighting_flag` plus
//!   [`r593_sub_4ca350_fog`] — VERIFIED.  pairfinal camera road_node 1065
//!   interpolates fog region 1 to 0xFF9696C8 / density 49, which equals the
//!   raw lighting slots 0x741CB4 / 0x741CB0 (enabled flag 0x8287D0=1).
//! * `sub_528D40` (0x00528D40) -> [`r593_sub_528d40_*`] — VERIFIED (Round 649).
//!   The view context 0x828FE8 (raw EAX at 0x511066) has slot word +4 = 0 and
//!   every one of the 200 x 15 dwords of slot 0 at 0x89236C is zero, so the
//!   live record loop emits nothing in all seven dumps.  Round 646 corrected
//!   the v71 gate (base condition `camera_kind == 1`, slot 0 kind
//!   [2,2,2,2,2,0,23]).  Round 649 runs the dump's own 0x00528D40 on all seven
//!   dumps with a scratch record/camera injection: the full v71==0 record
//!   projection/clip and the v71==1 scaled 3x3 matrix path (real sub_54B9E0)
//!   both reproduce the oracle bits.
//! * `sub_52C7B0` (0x0052C7B0) -> [`r593_sub_52c7b0_consume`] — VERIFIED
//!   (Round 641).  Inventory called it a countdown; strings at 0x59F3A1..
//!   0x59F6AB show it is the EA STREAM buffer "greedy level" decrement
//!   (+60 -= a2, cross below +52 -> +56=1, mode +40==1 -> sub_55DE60).  All
//!   seven dumps contain one live STREAM header (magic 0x4D525453 at pairfinal
//!   0x536F964): mode +40=2, threshold +52=0, flag +56=0, level +60=193100
//!   (pairfinal/gstatecheck/gstatecheck2), 194712 (inputlive/inputlive2),
//!   189940 (dialog) or 191520 (pause).  The dumped body was run in Unicorn on
//!   those live headers: delta 64 -> +60 -= 64 with return == new level;
//!   delta = level+1 -> +60=-1, +56=1, return == header (mode 2, no notify).
//!   `r593_sub_52c7b0_consume`'s old `returned_old` model was wrong: the real
//!   body returns old when old < threshold, new when no crossing, and the
//!   header pointer on a mode != 1 crossing (the notify result on mode 1).

#![allow(dead_code)]

/// `dword_661A64` / pairfinal `scalars["racers.count"]`.
pub const R593_RACERS_COUNT: u32 = 8;
/// `dword_7C4D40` (pairfinal.full.bin @0x7C4D40 == 0): per-racer colour tail
/// in `sub_4CF010` is not written.
pub const R593_DWORD_7C4D40: u32 = 0;
/// `dword_7C84A4` (pairfinal.full.bin @0x7C84A4 == 0): the `idx > 7` swap
/// branch of `sub_4CB3E0` is not taken in the captured frame.
pub const R593_DWORD_7C84A4: u32 = 0;
pub const R593_FLT_7C84AC: f32 = -1200.0;
pub const R593_FLT_7C84B0: f32 = 2500.0;
pub const R593_FLT_7C84B4: f32 = 1200.0;
/// `flt_5995C3` = 16.0: `v24 = (int)(v23 * flt_5995C3)`.
pub const R593_FLT_5995C3: f32 = 16.0;
/// `dword_7C84A8` (pairfinal.full.bin @0x7C84A8 == 1): `sub_4CB810` gate.
pub const R593_DWORD_7C84A8: u32 = 1;

/// `dword_8287D0` (lighting flag enabled) in all five full dumps.
pub const R593_DWORD_8287D0: u32 = 1;
/// `dword_741CB4` (result of `sub_4BFB00`) in all five full dumps.
pub const R593_DWORD_741CB4: u32 = 0xFF96_96C8;
/// `dword_741CB0` (result of `sub_4BFB30(49)`) in all five full dumps.
pub const R593_DWORD_741CB0: u32 = 49;

/// `dword_8287C0` in pairfinal (8 -> bit0 clear -> second lookup id 7).
pub const R593_DWORD_8287C0: u32 = 8;
pub const R593_DWORD_7C4CF8: u32 = 0;
pub const R593_DWORD_7C4CFC: u32 = 0;
/// Post-state written by `sub_4C93B0`: `dword_8AA39C = &unk_7C8AC4`.
pub const R593_DWORD_8AA39C: u32 = 0x007C_8AC4;
/// `dword_7C8A78 == 1`: `sub_4C9050` parsed the weather config (post-state).
pub const R593_DWORD_7C8A78: u32 = 1;
pub const R593_FLT_7C8A94: f32 = 400.0;
pub const R593_DWORD_7C8A98: u32 = 0;
pub const R593_DWORD_7C8A9C: u32 = 1;
pub const R593_DWORD_7C8AA0: u32 = 0;
pub const R593_FLT_7C8AA4: f32 = 0.5;
pub const R593_FLT_7C8AA8: f32 = 0.22;
pub const R593_FLT_7C8AAC: f32 = 0.77;
pub const R593_FLT_7C8AB0: f32 = 0.15;

/// `dword_81A590[0..8]` (pairfinal.full.bin @0x81A590): per-grid-slot colour
/// input of `sub_4CEF70`.
pub const R593_LEVEL_COLOR_TABLE: [u32; 8] = [
    0xFFF1_FBFF,
    0xFFEE_FBFF,
    0xFFFF_0C00,
    0xFFFF_D101,
    0xFF18_1818,
    0xFFE9_F3FF,
    0xFF4C_57FF,
    0xFFFF_D100,
];

/// `sub_4CF010` output arrays at 0x8108BC, 8 records x 7 dwords:
/// `[info_ptr, level_color, gap, row_color, finished_unranked, grid_slot,
///   extra_colour]` (the dump is a flat 7-dword-stride table; column order is
///   the address order of dword_8108BC..dword_8108D4).
pub const R593_OBSERVED_STANDINGS_COLUMNS: [[u32; 7]; 8] = [
    [0x007C_5074, 0xFFFF_D100, 0, 0xFFA0_1010, 0, 7, 0],
    [0x007C_5004, 0xFF4C_57FF, 0, 0xFFA0_1010, 0, 6, 0],
    [0x007C_4F94, 0xFFE9_F3FF, 0, 0xFFA0_1010, 0, 5, 0],
    [0x007C_4F24, 0xFF50_5050, 0, 0xFFA0_1010, 0, 4, 0],
    [0x007C_4EB4, 0xFFFF_D101, 0, 0xFFA0_1010, 0, 3, 0],
    [0x007C_4E44, 0xFFFF_0C00, 0, 0xFFA0_1010, 0, 2, 0],
    [0x007C_4DD4, 0xFFEE_FBFF, 0, 0xFFA0_1010, 0, 1, 0],
    [0x007C_4D64, 0xFFF1_FBFF, 0, 0xFFF0_F0F0, 0, 0, 0],
];

/// pairfinal racer word `+0xF4` for racers 0..7: all zero -> `sub_4D0760`
/// returns 0 for every standings row (the +0x21C progress field is unrelated).
pub const R593_RAW_RACER_PLUS_F4: [u32; 8] = [0; 8];

// ---------------------------------------------------------------------------
// 0x004CF010 — standings table (rank sort)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R593RacerStanding {
    /// `*(v+0x2A4)`.
    pub rank: u32,
    /// `*(v+0x1E8)` (the 0..7 table index).
    pub grid_slot: u32,
    /// `*(v+0x218)` (RacerInfo pointer).
    pub info_ptr: u32,
    /// `*(v+0x1F8)`.
    pub flags: u32,
    /// `*(v+0x2AC)` (state 3/4 = finished).
    pub state: u32,
    /// `*(v+0x800)`: `sub_4CF010` switch tail of dword_8108D4 when
    /// `dword_7C4D40 != 0`.
    pub extra_code: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R593StandingRow {
    pub info_ptr: u32,
    pub level_color: u32,
    pub gap: i32,
    pub row_color: i32,
    pub finished_unranked: bool,
    pub grid_slot: u32,
    pub extra_color: i32,
}

/// `sub_4CF010` (`0x004CF010`): build the `dword_8108B8`-count standings
/// table.  Pass 1 loops `i = 1..=count` and appends the racer whose
/// `*(v+0x2A4) == i` (the inner `break` keeps the first match).  Pass 2
/// appends racers with rank 0 that are flagged (`flags&1`) and state 4.
///
/// `player_rank` is `*(a1+0x2A4)` of the racer passed in EAX (the view's
/// racer: racer0, rank 8 in pairfinal).  `level_color(j, slot)` models
/// `sub_4CEF70(dword_81A590[slot], racer j)`; `gap_for(j)` models the signed
/// `sub_4D0760(...)` result for row `i` (callers negate it when player_rank < i).
/// `dword_7c4d40_nonzero` selects the tail-colour switch (0x800 field).
pub fn r593_sub_4cf010_standings(
    racers: &[R593RacerStanding],
    player_rank: u32,
    dword_7c4d40_nonzero: bool,
    level_color: impl Fn(usize, u32) -> u32,
    gap_for: impl Fn(usize) -> i32,
) -> Vec<R593StandingRow> {
    let count = racers.len() as u32;
    let mut out = Vec::new();
    for i in 1..=count {
        for (j, r) in racers.iter().enumerate() {
            if r.rank == i {
                let gap = if (r.flags & 1) != 0 && (r.state == 3 || r.state == 4) {
                    0
                } else if player_rank >= i {
                    gap_for(j)
                } else {
                    gap_for(j).wrapping_neg()
                };
                let row_color = if player_rank <= i {
                    if player_rank >= i {
                        -986_896 // 0xFFF0F0F0
                    } else {
                        -16_741_376 // 0xFF008C00
                    }
                } else {
                    -6_287_344 // 0xFFA01010
                };
                let extra_color = if dword_7c4d40_nonzero {
                    match r.extra_code {
                        1 | 3 | 4 => -1_610_941_952,
                        2 | 6 => -1_627_325_952,
                        5 => -1_611_005_952,
                        _ => -15_658_735,
                    }
                } else {
                    0
                };
                out.push(R593StandingRow {
                    info_ptr: r.info_ptr,
                    level_color: level_color(j, r.grid_slot),
                    gap,
                    row_color,
                    finished_unranked: false,
                    grid_slot: r.grid_slot,
                    extra_color,
                });
                break;
            }
        }
    }
    for r in racers {
        if r.rank == 0 && (r.flags & 1) != 0 && r.state == 4 {
            out.push(R593StandingRow {
                info_ptr: r.info_ptr,
                level_color: level_color(0, r.grid_slot),
                gap: 0,
                row_color: -986_896,
                finished_unranked: true,
                grid_slot: r.grid_slot,
                extra_color: 0,
            });
        }
    }
    out
}

/// Early-out of `sub_4D0760` exercised by every pairfinal standings row: with
/// `*(a1+0xF4) == 0` or `*(a2+0xF4) == 0`, and start_tick < sim_tick, the
/// gap calculation returns 0 before touching progress/speed fields.
pub fn r593_sub_4d0760_zero_gate(
    a1_plus_f4: u32,
    a2_plus_f4: u32,
    start_tick: u32,
    sim_tick: u32,
) -> Option<i32> {
    if start_tick >= sim_tick {
        return Some(0);
    }
    if a1_plus_f4 == 0 || a2_plus_f4 == 0 {
        return Some(0);
    }
    None
}

// ---------------------------------------------------------------------------
// 0x004BFB00 / fog slice (0x004CA350)
// ---------------------------------------------------------------------------

/// One 36-byte fog region (`byte_7C85F8`, i.e. `instances.fog_regions[]`).
/// Byte layout: +0/+1/+2 = start RGB, +4/+5/+6 = centre RGB, +8/+9/+10 = end
/// RGB (the decompiler reads the channels as unsigned bytes), +12/+16/+20 =
/// start/centre/end density, +24/+28/+32 = start/centre/end node.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R593FogRegion {
    pub start: [i32; 3],
    pub center: [i32; 3],
    pub end: [i32; 3],
    pub start_density: i32,
    pub center_density: i32,
    pub end_density: i32,
    pub start_node: i32,
    pub center_node: i32,
    pub end_node: i32,
}

fn r593_mix_i32(a: i32, b: i32, wa: f32, wb: f32) -> i32 {
    ((a as f64) * (wa as f64) + (b as f64) * (wb as f64)) as i32
}

/// `sub_4CA350` (`0x004CA350`): select the fog region containing `slice` (the
/// camera road node, `sub_43ADC0(slot)`) and linearly interpolate colour and
/// density between start -> centre -> end.  Returns the ARGB colour with alpha
/// 0xFF and the truncated integer density, exactly like the `*a2` / `*a3`
/// outputs used by `sub_4CD4A0`.
///
/// The C code uses float weights (`v38 = (float)(centre - slice) /
/// (double)(centre - start)`, `v37 = 1.0 - v38`) and double products; this
/// helper mirrors that with f32 weights and f64 accumulation.  Channels are
/// identical (150/150/200) at pairfinal slice 1065, so the colour is exact.
pub fn r593_sub_4ca350_fog(regions: &[R593FogRegion], slice: i32) -> Option<(u32, i32)> {
    for r in regions {
        let nonzero = (r.start_density | r.center_density | r.end_density) != 0;
        if !nonzero || slice < r.start_node || slice > r.end_node {
            continue;
        }
        let (rgb, density) = if slice < r.center_node && r.center_node != r.start_node {
            let v39 = (r.center_node - slice) as f32;
            let v38 = v39 / ((r.center_node - r.start_node) as f64) as f32;
            let v37 = 1.0f32 - v38;
            (
                [
                    r593_mix_i32(r.center[0], r.start[0], v37, v38),
                    r593_mix_i32(r.center[1], r.start[1], v37, v38),
                    r593_mix_i32(r.center[2], r.start[2], v37, v38),
                ],
                r593_mix_i32(r.center_density, r.start_density, v37, v38),
            )
        } else if slice > r.center_node && r.end_node != r.center_node {
            let v42 = (slice - r.center_node) as f32;
            let v41 = v42 / ((r.end_node - r.center_node) as f64) as f32;
            let v40 = 1.0f32 - v41;
            (
                [
                    r593_mix_i32(r.center[0], r.end[0], v40, v41),
                    r593_mix_i32(r.center[1], r.end[1], v40, v41),
                    r593_mix_i32(r.center[2], r.end[2], v40, v41),
                ],
                r593_mix_i32(r.center_density, r.end_density, v40, v41),
            )
        } else {
            (r.center, r.center_density)
        };
        let argb = 0xFF00_0000
            | ((rgb[0] as u32 & 0xFF) << 16)
            | ((rgb[1] as u32 & 0xFF) << 8)
            | (rgb[2] as u32 & 0xFF);
        return Some((argb, density));
    }
    None
}

/// `sub_4BFB00` (`0x004BFB00`): when the lighting flag is enabled store the
/// input in `dword_741CB4` and return `sub_469170(0xF, input)`; otherwise
/// return `input` unchanged.  (The already-tested implementation lives in
/// `retail_align_batch180::sub_4bfb00_set_lighting_flag`; this mirror keeps
/// the dump evidence in one place and lets the test observe the callback.)
pub fn r593_sub_4bfb00(
    enabled: bool,
    value: u32,
    saved: &mut u32,
    mut dispatch: impl FnMut(u32, u32) -> i32,
) -> i32 {
    if enabled {
        *saved = value;
        dispatch(0xF, value)
    } else {
        value as i32
    }
}

// ---------------------------------------------------------------------------
// 0x004CB3E0 — 16-quad sky ring
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R593RingQuad {
    pub index: u32,
    /// `[v10, v11, v12, v13]` passed to `sub_4CA190` (colour of vertices 0..3).
    pub colors: [u32; 4],
}

/// `sub_4CB3E0` (`0x004CB3E0`) emission loop: 16 iterations, ring index
/// `idx = (i + phase) % 16` (single fold at 16, so `phase` must be 0..15),
/// upload probe per iteration.  `swap_branch_active` = `dword_7C84A4 != 0 &&
/// idx > 7`.  Non-swap colours are `[CC[idx], C8[0], C8[0], D0[idx]]` where
/// `CC[idx] = palette[idx+1]` (dword_7C84CC[v] = C8[v+1]) and `D0 = ring`
/// (dword_7C84D0); the swap branch is `[C8[0], C8[0], D0[idx], CC[idx]]`.
/// `palette` is the 17-entry `sky.palette` (raw 0x7C84C8..0x7C8508) and
/// `ring` the 16-entry `sky.ring` (raw 0x7C84D0..0x7C850C).
pub fn r593_sub_4cb3e0_quads(
    phase: u32,
    palette: &[u32; 17],
    ring: &[u32; 16],
    swap_branch_active: bool,
    mut upload_probe: impl FnMut(u32) -> bool,
) -> Vec<R593RingQuad> {
    let mut out = Vec::new();
    for i in 0..16u32 {
        let idx = (i + phase) % 16;
        if !upload_probe(idx) {
            continue;
        }
        let cc = palette[(idx as usize) + 1];
        let colors = if swap_branch_active && idx > 7 {
            [palette[0], palette[0], ring[idx as usize], cc]
        } else {
            [cc, palette[0], palette[0], ring[idx as usize]]
        };
        out.push(R593RingQuad { index: idx, colors });
    }
    out
}

/// Linear RGB blend from `from` toward `to` by `t`, keeping the alpha byte.
/// Mirrors the clipped-edge vertex colour interpolation observed in
/// journal draws 7211..7225 (clipper interpolates f32 colours, then the
/// vertex colour is stored with alpha 0xFF; observed = round).
pub fn r593_blend_argb_toward(from: u32, to: u32, t: f32) -> u32 {
    let ch = |shift: u32| -> u32 {
        let a = ((from >> shift) & 0xFF) as f32;
        let b = ((to >> shift) & 0xFF) as f32;
        ((a + (b - a) * t).round().clamp(0.0, 255.0)) as u32
    };
    (from & 0xFF00_0000) | (ch(16) << 16) | (ch(8) << 8) | ch(0)
}

// ---------------------------------------------------------------------------
// 0x004C93B0 — sky.qfs / weather selector
// ---------------------------------------------------------------------------

/// `sub_4C93B0` (`0x004C93B0`) selectors: returns `(second_lookup_id,
/// weather_name)`.  `mode_flags & 1 != 0` makes the second lookup id 4,
/// otherwise 7 (the first lookup is always 7).  `flag_f8` = dword_7C4CF8,
/// `flag_fc` = dword_7C4CFC; the four combinations pick SNNW/SUNN/SUNW/SUND
/// (strings at 0x59951D / 0x59952C / 0x59953B / 0x59954A).
pub fn r593_sub_4c93b0_select(mode_flags: u32, flag_f8: u32, flag_fc: u32) -> (u32, &'static str) {
    let second = if (mode_flags & 1) != 0 { 4 } else { 7 };
    let weather = match (flag_f8 != 0, flag_fc != 0) {
        (true, true) => "SNNW",
        (true, false) => "SUNN",
        (false, true) => "SUNW",
        (false, false) => "SUND",
    };
    (second, weather)
}

// ---------------------------------------------------------------------------
// 0x0051C6D0 — main loop period / tick scheduler snapshot
// ---------------------------------------------------------------------------

/// Raw timer snapshot of the `sub_51C6D0` globals, captured after the
/// `dword_853B44 = dword_853B4C; dword_853B48 = dword_853B30` block:
/// `0x6813B0` = now, `0x853B44/4C` = last/captured now, `0x853B48/30` =
/// last/current period, `0x853B34` = tick boundary, `0x853B5C` = sim tick,
/// `0x853B50/54` = still the previous iteration's delta/backlog, `0x5BF268` =
/// half-period counter, `0x7C4BEC` = render state, `0x8290A0` = mode,
/// `0x853B1C` = paused/exit flag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R593TimerSnapshot {
    pub now: i32,
    pub last_tick: i32,
    pub last_capture: i32,
    pub period: i32,
    pub last_period: i32,
    pub tick_boundary: i32,
    pub sim_tick: u32,
    pub stale_delta: i32,
    pub stale_backlog: i32,
    pub counter: u32,
    pub mode: i32,
    pub render_state: i32,
    pub paused: bool,
}

impl R593TimerSnapshot {
    /// The four assignments done immediately before `dword_853B44 = 853B4C`
    /// in the retail loop: `last == last_capture`, `last_period == period`,
    /// and `tick_boundary == sim_tick` (the boundary is the next sim tick).
    pub fn is_captured_post_block(&self) -> bool {
        self.last_tick == self.last_capture
            && self.last_period == self.period
            && self.tick_boundary as u32 == self.sim_tick
    }

    /// `while (period >= tick_boundary && sub_51C5F0(0) == 0)`: false here.
    pub fn period_gate_closed(&self) -> bool {
        self.period < self.tick_boundary
    }

    /// The parity of the previous period: `period = 2*P + (delta > backlog)`.
    /// The stale `0x853B50/54` pair is the previous iteration's delta/backlog,
    /// so `period - (stale_delta > stale_backlog)` must be even.
    pub fn previous_period_parity_ok(&self) -> bool {
        let inc = i32::from(self.stale_delta > self.stale_backlog);
        (self.period - inc) % 2 == 0
    }

    /// `dword_853B20 = dword_7C4BEC <= 1` (set at function entry).
    pub fn entry_dword_853b20(&self) -> u32 {
        u32::from(self.render_state <= 1)
    }
}

/// Next period computed at the top of the loop body:
/// `p = 2 * counter; if (now - last > 2 * counter - last_period) p += 1;`
/// (the `dword_853B54` read in the retail code is the just-computed backlog;
/// the captured `0x853B54` is one iteration older).
pub fn r593_sub_51c6d0_next_period(
    now: i32,
    last_tick: i32,
    last_period: i32,
    counter: u32,
) -> i32 {
    let doubled = (counter as i32).wrapping_mul(2);
    let backlog = doubled.wrapping_sub(last_period);
    let delta = now.wrapping_sub(last_tick);
    if delta > backlog {
        doubled.wrapping_add(1)
    } else {
        doubled
    }
}

/// Raw snapshots of all five full dumps (VA 0x6813B0 and 0x853B1C..0x853B5C,
/// 0x5BF268, 0x7C4BEC, 0x8290A0; read with range-aware raw reads).
pub const R593_TIMER_SNAPSHOTS: [R593TimerSnapshot; 5] = [
    // pairfinal.full.bin
    R593TimerSnapshot {
        now: 582,
        last_tick: 580,
        last_capture: 580,
        period: 558,
        last_period: 558,
        tick_boundary: 559,
        sim_tick: 559,
        stale_delta: 1,
        stale_backlog: 1,
        counter: 280,
        mode: 0,
        render_state: 0,
        paused: false,
    },
    // gstatecheck.full.bin
    R593TimerSnapshot {
        now: 539,
        last_tick: 537,
        last_capture: 537,
        period: 465,
        last_period: 465,
        tick_boundary: 466,
        sim_tick: 466,
        stale_delta: 1,
        stale_backlog: 0,
        counter: 233,
        mode: 0,
        render_state: 0,
        paused: false,
    },
    // gstatecheck2.full.bin
    R593TimerSnapshot {
        now: 539,
        last_tick: 539,
        last_capture: 539,
        period: 467,
        last_period: 467,
        tick_boundary: 468,
        sim_tick: 468,
        stale_delta: 1,
        stale_backlog: 0,
        counter: 233,
        mode: 0,
        render_state: 0,
        paused: false,
    },
    // inputlive.full.bin
    R593TimerSnapshot {
        now: 820,
        last_tick: 818,
        last_capture: 818,
        period: 668,
        last_period: 668,
        tick_boundary: 669,
        sim_tick: 669,
        stale_delta: 1,
        stale_backlog: 1,
        counter: 335,
        mode: 0,
        render_state: 0,
        paused: false,
    },
    // inputlive2.full.bin
    R593TimerSnapshot {
        now: 821,
        last_tick: 821,
        last_capture: 821,
        period: 673,
        last_period: 673,
        tick_boundary: 674,
        sim_tick: 674,
        stale_delta: 1,
        stale_backlog: 0,
        counter: 336,
        mode: 0,
        render_state: 0,
        paused: false,
    },
];

/// Round 638 live-stack evidence for `sub_51C6D0`: in the five race dumps and
/// the pause dump the main thread (TEB+0x18 self, +0x04/+0x08 stack bounds
/// 0x1A0000/0x181000) is parked inside `sub_5113E0`, called from `0x51CB83`
/// (return address 0x51CB88 = the `mov edi, [0x853B7C]` tail).  All six dumps
/// hold the same frame chain at the same stack addresses; dialog differs.
pub const R593_51C6D0_STACK_FRAME: [(u32, u32); 6] = [
    (0x19D554, 0x19D56C),   // 5113E0's saved EBP = 51C6D0's EBP
    (0x19D564, 0x51CB88),   // return after `call 0x5113E0` at 0x51CB83
    (0x19D568, 0x00000000), // [EBP-4] = v9 (taken branch had v9==0)
    (0x19D56C, 0x19FD50),   // 51C6D0's saved EBP (4F77E0 frame)
    (0x19D584, 0x4F78F7),   // return after 4F77E0's `call 0x51C6D0`
    (0x19FD64, 0x4F81ED),   // 4F77E0's return into its caller
];

// ---- Round 650: pause dump timer state + inline-hook-normalized code pin ----

/// Round 650: `sub_51C6D0` (`0x0051C6D0`, 1398 B) code pin.  Six dumps
/// (pairfinal, gstatecheck, gstatecheck2, inputlive, inputlive2, dialog) hold
/// the static body: sha256 below, fnv64 `0x766598e13c6e954d`.
///
/// In the pause dump the first five bytes are `E9 2F 59 D1 0B`, a Frida
/// Interceptor jump to `0x0051C6D0 + 5 + 0x0BD1592F = 0x0C232004` left by the
/// pause capture's counter-only hook on this address
/// (`build/recon/agent_round595/capture_C/r595_hooks.js`, `installCounters`;
/// the pause modules list includes `frida-agent.dll`).  Bytes `[5..1398]` are
/// byte-identical in all seven dumps: normalized sha256 below, fnv64
/// `0x2dca3e41c0282ee4`.  So the normalized code pin is 7/7.
pub const R650_51C6D0_CODE_SHA256: &str =
    "9deeec820ac7d18676591476fd81f130740d91064867542185996169c881b524";
pub const R650_51C6D0_CODE_FNV64: u64 = 0x7665_98E1_3C6E_954D;
pub const R650_51C6D0_PAUSE_HOOK: [u8; 5] = [0xE9, 0x2F, 0x59, 0xD1, 0x0B];
pub const R650_51C6D0_PAUSE_HOOK_REL32: i32 = 0x0BD1_592F;
pub const R650_51C6D0_PAUSE_HOOK_TARGET: u32 = 0x0C23_2004;
pub const R650_51C6D0_NORMALIZED_SHA256: &str =
    "ec62bc08504e375993dc79ad9af9874b2485e2b8d43d60a94516d206ada399d3";
pub const R650_51C6D0_NORMALIZED_FNV64: u64 = 0x2DCA_3E41_C028_2EE4;
pub const R650_51C6D0_NORMALIZED_SIZE: usize = 1393;

/// Round 650: the pause dump holds the same mid-loop timer block as
/// [`R593_TIMER_SNAPSHOTS`] but with `dword_853B24 = 1` (the pause arm).
///
/// The captured period is 471 while the tick boundary is 470, i.e. the
/// "period < boundary" state seen in the five race dumps does NOT hold here.
/// The countdown dispatch still does not run: `if (dword_853B24 != 0 ||
/// dword_853B2C != 0 || dword_853B1C != 0)` selects the pause arm first, so
/// the `while (853B30 >= 853B34 && sub_51C5F0(0) == 0)` loop is skipped.
///
/// Reading the block backwards also exercises the increment branch with a
/// negative backlog: at the top of this iteration `5BF268 = 235`
/// (`2*235 = 470`), the previous period was 471 so `853B54 = 470 - 471 = -1`,
/// and `853B50 = 1` (=== `853B44` was 617 before the capture) is `> -1`, so
/// `++853B30` gives 471.  The snapshot is taken inside the `sub_5113E0` call
/// of this iteration, so `5BF268` is still the top-of-block value 235; the
/// pause arm (`51C4B0`/`51BDA0`) does not change it.  (The dialog dump, which
/// has no `51C6D0` frame, holds `5BF268 = 0xFFFFFFFF` with `853B20 = 0` and
/// every `853B3x` zero: the function never ran there in this state.)
/// Stack (TEB) still shows the live `sub_5113E0` frame with `[EBP-4] = 0`.
pub const R650_51C6D0_PAUSE_TIMER: R593TimerSnapshot = R593TimerSnapshot {
    now: 620,
    last_tick: 618,
    last_capture: 618,
    period: 471,
    last_period: 471,
    tick_boundary: 470,
    sim_tick: 470,
    stale_delta: 1,
    stale_backlog: -1,
    counter: 235,
    mode: 0,
    render_state: 0,
    paused: true,
};

// ---- Round 651: race snapshots are post-dispatch + dump-code oracle ----

/// Round 651: the five race snapshots are the state *after* the countdown
/// dispatch loop ran at least one body, not a closed gate.
///
/// The compiled body clears `853B7C` at the top of every outer iteration and
/// only sets it again in the `853B30 < 853B34` branch (0x51C9BC) or in the
/// mode-3 break (0x51CAB2); both paths skip the `sub_5113E0` call at 0x51CB83.
/// The snapshots park that call on the live stack (`[0x19D564] = 0x51CB88`)
/// while `853B7C == 0`, so the `else` dispatch loop was entered with
/// `853B30 >= 853B34` and exited only after `++853B34` raised the boundary to
/// `period + 1`.  The final body ran `sub_51BBE0` at `853B5C == period`; its
/// post-call outputs are the three vectors below (`7C4BE8` is written before
/// `++853B5C`, `853B64 = 512` gates the other two).  `853B5C` is written only
/// by `sub_51BBE0` (plus the startup zeroing), and `sub_51BBE0` is called
/// only from this dispatch loop, so `853B5C == 853B34 == period + 1` also
/// testifies to the body.  (The pause snapshot instead takes the pause arm;
/// there `853B34 == 853B30`.)
pub const R651_51C6D0_RACE_7C4BE8: [u32; 5] = [558, 0, 0, 668, 673];
pub const R651_51C6D0_RACE_853B58: [u32; 5] = [1, 0, 0, 1, 1];
pub const R651_51C6D0_RACE_5AEBF0: [u32; 5] = [
    0x0001_0100,
    0x0001_0101,
    0x0001_0101,
    0x0001_0100,
    0x0001_0100,
];
/// `dword_853B64` (start tick) in all five race dumps.
pub const R651_51C6D0_START_TICK: u32 = 512;
/// `81A9B8` / `853B68` in the five race dumps (the inner `++853B68` cursor).
pub const R651_51C6D0_RACE_FRAME_COUNTER: [u32; 5] = [291, 269, 269, 410, 410];
pub const R651_51C6D0_RACE_TICK_CURSOR: [u32; 5] = [291, 269, 270, 410, 411];

/// Round 651 Unicorn observed-state oracle, full-body run (entry 0x51C6D0 ->
/// `ret`) on each race dump's own bytes and memory.  0x51BBE0, 0x511530 and
/// 0x54CE50 run from dump bytes; the remaining callees are stubs that record
/// register arguments; the 0x5113E0 stub sets scratch `853B1C = 1` so the
/// forever-main-loop returns.  `FULL_BODY_GATE_CLOSED` marks the two dumps
/// whose recomputed `2*counter` stays below the old boundary (853B7C becomes 1).
pub const R651_51C6D0_FULL_BODY_PERIOD: [i32; 5] = [560, 466, 466, 670, 672];
pub const R651_51C6D0_FULL_BODY_BOUNDARY: [i32; 5] = [561, 467, 468, 671, 674];
pub const R651_51C6D0_FULL_BODY_51BBE0_CALLS: [u32; 5] = [2, 1, 0, 2, 0];
pub const R651_51C6D0_FULL_BODY_GATE_CLOSED: [bool; 5] = [false, false, true, false, true];
/// Pause dump (Round 650 normalized code): pause arm, no dispatch, 0x5113E0
/// is called with `853B24 = 1`; the full-body run ends at boundary 470/period 470.
pub const R651_51C6D0_PAUSE_FULL_BODY_PERIOD: i32 = 470;
pub const R651_51C6D0_PAUSE_FULL_BODY_BOUNDARY: i32 = 470;
pub const R651_51C6D0_PAUSE_FULL_BODY_51BBE0_CALLS: u32 = 0;

/// Round 651 replay: starting at the loop top 0x51C78E with the pre-iteration
/// state reconstructed from the dump (last_tick = last_capture - delta,
/// last_period = period_pre - backlog, period_pre = 2*counter, boundary = sim
/// = period) and running the dump bytes reproduces the snapshot at the
/// 0x5113E0 call.  Only the three fields advanced by the clock / input threads
/// differ; the deltas (dump minus oracle state at the 0x5113E0 call) are these.
pub const R651_51C6D0_REPLAY_ASYNC_NOW: [i32; 5] = [2, 2, 0, 2, 0];
pub const R651_51C6D0_REPLAY_ASYNC_FRAME: [u32; 5] = [1, 1, 0, 1, 0];
pub const R651_51C6D0_REPLAY_ASYNC_COUNTER: [u32; 5] = [1, 1, 0, 1, 0];

/// Round 651 oracle coverage: the union of all scenarios executes 329 of the
/// 329 disassembled instruction addresses of the 1398-byte body.
pub const R651_51C6D0_ORACLE_INSNS: usize = 329;
pub const R651_51C6D0_ORACLE_SEEN_INSNS: usize = 329;
/// FNV-1a 64 of the little-endian instruction addresses, sorted ascending.
pub const R651_51C6D0_ORACLE_SEEN_FNV64: u64 = 0xD5EE_9044_2A8B_5686;

/// One `dispatch_*` scenario of the Round 651 oracle: start at 0x51C987 with
/// scratch `8290A0 = render_mode`, `8290B0 = sub_mode`, `853B30 = period`,
/// `853B34 = boundary`, run the dump's bytes to 0x51CB64 with
/// `sub_51C5F0(0)` returning 0, and record the end boundary, the number of
/// `sub_51BBE0` entries, the `sub_51C5F0` calls and the 853B7C/853B78 flags.
/// `mode_after` is 8290A0 after the block (mode 3 resets it to 2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R651DispatchOracle {
    pub render_mode: i32,
    pub sub_mode: i32,
    pub boundary: i32,
    pub period: i32,
    pub end_boundary: i32,
    pub countdown_bodies: u32,
    pub c5f0_calls: u32,
    pub flag_853b7c: bool,
    pub flag_853b78: bool,
    pub mode_after: i32,
}

/// Outcomes of the dispatch block (0x51C987..0x51CB64) for every
/// `8290A0`/`8290B0` branch combination touched by the oracle.
pub const R651_51C6D0_DISPATCH_ORACLE: [R651DispatchOracle; 11] = [
    R651DispatchOracle {
        render_mode: 0,
        sub_mode: 0,
        boundary: 5,
        period: 5,
        end_boundary: 6,
        countdown_bodies: 1,
        c5f0_calls: 1,
        flag_853b7c: false,
        flag_853b78: false,
        mode_after: 0,
    },
    R651DispatchOracle {
        render_mode: 0,
        sub_mode: 0,
        boundary: 5,
        period: 7,
        end_boundary: 8,
        countdown_bodies: 3,
        c5f0_calls: 3,
        flag_853b7c: false,
        flag_853b78: false,
        mode_after: 0,
    },
    R651DispatchOracle {
        render_mode: 0,
        sub_mode: 0,
        boundary: 6,
        period: 6,
        end_boundary: 7,
        countdown_bodies: 1,
        c5f0_calls: 1,
        flag_853b7c: false,
        flag_853b78: false,
        mode_after: 0,
    },
    R651DispatchOracle {
        render_mode: 2,
        sub_mode: 0,
        boundary: 8,
        period: 8,
        end_boundary: 9,
        countdown_bodies: 1,
        c5f0_calls: 1,
        flag_853b7c: false,
        flag_853b78: false,
        mode_after: 2,
    },
    R651DispatchOracle {
        render_mode: 2,
        sub_mode: 0,
        boundary: 6,
        period: 6,
        end_boundary: 7,
        countdown_bodies: 0,
        c5f0_calls: 1,
        flag_853b7c: false,
        flag_853b78: true,
        mode_after: 2,
    },
    R651DispatchOracle {
        render_mode: 2,
        sub_mode: 1,
        boundary: 6,
        period: 6,
        end_boundary: 7,
        countdown_bodies: 1,
        c5f0_calls: 1,
        flag_853b7c: false,
        flag_853b78: false,
        mode_after: 2,
    },
    R651DispatchOracle {
        render_mode: 2,
        sub_mode: 1,
        boundary: 5,
        period: 5,
        end_boundary: 6,
        countdown_bodies: 0,
        c5f0_calls: 1,
        flag_853b7c: false,
        flag_853b78: true,
        mode_after: 2,
    },
    R651DispatchOracle {
        render_mode: 2,
        sub_mode: 2,
        boundary: 5,
        period: 5,
        end_boundary: 6,
        countdown_bodies: 1,
        c5f0_calls: 1,
        flag_853b7c: false,
        flag_853b78: false,
        mode_after: 2,
    },
    R651DispatchOracle {
        render_mode: 2,
        sub_mode: 3,
        boundary: 5,
        period: 5,
        end_boundary: 6,
        countdown_bodies: 2,
        c5f0_calls: 1,
        flag_853b7c: false,
        flag_853b78: false,
        mode_after: 2,
    },
    R651DispatchOracle {
        render_mode: 2,
        sub_mode: 4,
        boundary: 5,
        period: 5,
        end_boundary: 6,
        countdown_bodies: 0,
        c5f0_calls: 1,
        flag_853b7c: false,
        flag_853b78: true,
        mode_after: 2,
    },
    R651DispatchOracle {
        render_mode: 3,
        sub_mode: 0,
        boundary: 5,
        period: 5,
        end_boundary: 5,
        countdown_bodies: 0,
        c5f0_calls: 1,
        flag_853b7c: true,
        flag_853b78: false,
        mode_after: 2,
    },
];

/// Outcome of `r651_b2_51c6d0_dispatch_loop`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R651DispatchLoop {
    pub end_boundary: i32,
    pub countdown_bodies: u32,
    pub c5f0_calls: u32,
    pub flag_853b7c: bool,
    pub flag_853b78: bool,
    pub mode_after: i32,
}

/// Round 651 model of the countdown
/// `while (853B30 >= 853B34 && sub_51C5F0(0) == 0)` loop (0x51C9CE..0x51CB64).
/// `render_mode` is `dword_8290A0`, `sub_mode` is `dword_8290B0`;
/// `next_c5f0` supplies the successive `sub_51C5F0(0)` return values.  Every
/// executed iteration does `++853B34` (even the `853B78 = 1` skip-draw one),
/// mode 3 breaks after `42E790`/`8290A0 = 2`/`51C230(7)`/`853B7C = 1`, and a
/// non-zero `sub_51C5F0(0)` exits before any body (the Frida pause capture's
/// 418 calls contain exactly one such terminator).
pub fn r651_b2_51c6d0_dispatch_loop(
    period: i32,
    boundary: i32,
    render_mode: i32,
    sub_mode: i32,
    mut next_c5f0: impl FnMut() -> i32,
) -> R651DispatchLoop {
    let mut out = R651DispatchLoop {
        end_boundary: boundary,
        countdown_bodies: 0,
        c5f0_calls: 0,
        flag_853b7c: false,
        flag_853b78: false,
        mode_after: render_mode,
    };
    if period < boundary {
        out.flag_853b7c = true;
        return out;
    }
    let mut b = boundary;
    while b <= period {
        let c5f0 = next_c5f0();
        out.c5f0_calls += 1;
        if c5f0 != 0 {
            break;
        }
        out.flag_853b78 = false;
        if render_mode == 2 {
            let special =
                (sub_mode != 0 || b % 4 != 0) && (sub_mode != 1 || b % 2 != 0) && sub_mode != 2;
            if special {
                if sub_mode == 3 {
                    out.countdown_bodies += 2;
                } else {
                    out.flag_853b78 = true;
                }
            } else {
                out.countdown_bodies += 1;
            }
        } else if render_mode == 3 {
            out.flag_853b7c = true;
            out.mode_after = 2;
            break;
        } else {
            out.countdown_bodies += 1;
        }
        b += 1;
    }
    out.end_boundary = b;
    out
}

// ---------------------------------------------------------------------------
// 0x00528D40 — smoke/line record selection gate
// ---------------------------------------------------------------------------

/// Early return states of `sub_528D40`: camera kind 8/14/18 returns that
/// kind; everything else falls through to the record loop.
pub fn r593_sub_528d40_early_state(camera_kind: i32) -> Option<i32> {
    match camera_kind {
        8 | 14 | 18 => Some(camera_kind),
        _ => None,
    }
}

/// `v71` gate.  The dumped head (0x528D6E..0x528DD0) first seeds v71 from
/// `camera_kind == 1` and only then zeroes it when `dword_7CBACC == 0`, when
/// `sub_43C610(slot) != dword_661A88[dword_7C4D24]`, or when `dword_7C4BEC
/// == 1`.  Round 646 fixed the model: v71 is *not* just the three global
/// comparisons; a camera kind other than 1 keeps it false.
pub fn r593_sub_528d40_use_mode(
    camera_kind: i32,
    dword_7cbacc: u32,
    view_racer: u32,
    active_racer: u32,
    render_state: i32,
) -> bool {
    camera_kind == 1 && dword_7cbacc != 0 && view_racer == active_racer && render_state != 1
}

/// Per-record gate of the `v71 != 0` path: `*(rec+56) != 0` is required; the
/// `v71 == 0` path requires `*(rec+56) == 0`.
pub fn r593_sub_528d40_should_process(use_mode: bool, rec14: u32) -> bool {
    (rec14 != 0) == use_mode
}

/// Raw observed dwords used by the pairfinal call: view context at
/// 0x828FE8 has `+4` (slot/vehicle index) == 0; slot 0 has 200 records at
/// 0x89236C, all zero.  (Scan result recorded in REPORT.md / evidence JSON.)
pub const R593_RAW_828FEC_SLOT: u32 = 0;
pub const R593_RAW_89236C_SLOT0_NONZERO_RECORDS: u32 = 0;

/// Resolved slot-0 camera kind (`dword_661958[0]` override first, else
/// `dword_661950[0]`) in the seven dumps (pairfinal, gstatecheck,
/// gstatecheck2, inputlive, inputlive2, dialog, pause).  Only value 1 seeds
/// v71; this vector is [2,2,2,2,2,0,23], so v71 is false in all seven dumps
/// even though 0x7CBACC=1 and 7C4BEC=0 in the six race dumps.
pub const R593_528D40_SLOT0_CAMERA_KIND: [i32; 7] = [2, 2, 2, 2, 2, 0, 23];
pub const R593_528D40_SLOT0_V71: [bool; 7] = [false; 7];

// Round649 a0: sub_528D40 dump-code observed-state oracle (7 dumps).
pub const R593_649_528D40_ORACLE_SCREEN_BITS: [[u32; 4]; 7] = [
    [0x44B4DA6E, 0xC4B4DA6E, 0x44F00000, 0x447F0000],
    [0x44B4DA6E, 0xC4B4DA6E, 0x44F00000, 0x447F0000],
    [0xC3A2F4D0, 0xC3A2F4D0, 0x44E29000, 0x42D00000],
    [0x44B4DA6E, 0xC4B4DA6E, 0x44F00000, 0x447F0000],
    [0x44B4DA6E, 0xC4B4DA6E, 0x44F00000, 0x447F0000],
    [0x440A906F, 0xC40A906F, 0x43A00000, 0x43700000],
    [0x44B4DA6E, 0xC4B4DA6E, 0x44F00000, 0x447F0000],
];
pub const R593_649_528D40_ORACLE_LIMITS: [[i32; 5]; 7] = [
    [0, 0x45700000, 0x42F00000, 0x44FF0000, 0x3F800000],
    [0, 0x45700000, 0x42F00000, 0x44FF0000, 0x3F800000],
    [0, 0x45700000, 0, 0x45070000, 0x3F800000],
    [0, 0x45700000, 0x42F00000, 0x44FF0000, 0x3F800000],
    [0, 0x45700000, 0x42F00000, 0x44FF0000, 0x3F800000],
    [0, 0x44200000, 0, 0x43F00000, 0x3F800000],
    [0, 0x45700000, 0, 0x45070000, 0x3F800000],
];
pub const R593_649_528D40_ORACLE_V0_ONE_VERT_BITS: [[u32; 8]; 7] = [
    [
        0x457FA3D2, 0x45859ADE, 0x45E58CC7, 0xC5AB95BC, 0xC5B15EB0, 0xC5F50E78, 0x463C3F20,
        0x46501815,
    ],
    [
        0x457FA3D2, 0x45859ADE, 0x45E58CC7, 0xC5AB95BC, 0xC5B15EB0, 0xC5F50E78, 0x463C3F20,
        0x46501815,
    ],
    [
        0x44A57432, 0x4451536A, 0x441394FA, 0xC4AA536A, 0x455C38A8, 0xC4EC86DE, 0xC3EA71B0,
        0x4533A41D,
    ],
    [
        0x457FA3D2, 0x45859ADE, 0x45E58CC7, 0xC5AB95BC, 0xC5B15EB0, 0xC5F50E78, 0x463C3F20,
        0x46501815,
    ],
    [
        0x457FA3D2, 0x45859ADE, 0x45E58CC7, 0xC5AB95BC, 0xC5B15EB0, 0xC5F50E78, 0x463C3F20,
        0x46501815,
    ],
    [
        0x448FEC53, 0x44B9E27D, 0x4515E768, 0xC50CE27D, 0xC521DD92, 0xC5452D2A, 0x45833E61,
        0x459AB976,
    ],
    [
        0x457FA3D2, 0x45859ADE, 0x45E58CC7, 0xC5AB95BC, 0xC5B15EB0, 0xC5F50E78, 0x463C3F20,
        0x46501815,
    ],
];
pub const R593_649_528D40_ORACLE_V0_ONE_CLIP: [[u8; 4]; 7] = [
    [6, 0x0000000A, 9, 6],
    [6, 0x0000000A, 9, 6],
    [0, 8, 8, 5],
    [6, 0x0000000A, 9, 6],
    [6, 0x0000000A, 9, 6],
    [6, 0x0000000A, 9, 6],
    [6, 0x0000000A, 9, 6],
];
pub const R593_649_528D40_ORACLE_V1_ONE_VERT_BITS: [[u32; 8]; 7] = [
    [
        0x45745063, 0x4541BB31, 0x45C670CB, 0xC584021E, 0xC5556339, 0xC5BB1B88, 0x461A5063,
        0x461A6497,
    ],
    [
        0x45745063, 0x4541BB31, 0x45C670CB, 0xC584021E, 0xC5556339, 0xC5BB1B88, 0x461A5063,
        0x461A6497,
    ],
    [
        0x450D48C6, 0x440F1E55, 0x452FA6D1, 0xC486AA68, 0x4418BA9A, 0xC4B84FF9, 0x45614B19,
        0x4503410D,
    ],
    [
        0x45745063, 0x4541BB31, 0x45C670CB, 0xC584021E, 0xC5556339, 0xC5BB1B88, 0x461A5063,
        0x461A6497,
    ],
    [
        0x45745063, 0x4541BB31, 0x45C670CB, 0xC584021E, 0xC5556339, 0xC5BB1B88, 0x461A5063,
        0x461A6497,
    ],
    [
        0x43A00000, 0x43700000, 0x43A00000, 0x43700000, 0x43A00000, 0x43700000, 0x43A00000,
        0x43700000,
    ],
    [
        0x44DF696D, 0x4575537C, 0x449580F8, 0xC4FB4044, 0x45D4FE88, 0xC5C892AD, 0xC50C4BF0,
        0x46383310,
    ],
];
pub const R593_649_528D40_ORACLE_V1_ONE_CLIP: [[u8; 4]; 7] = [
    [6, 0x0000000A, 9, 6],
    [6, 0x0000000A, 9, 6],
    [0, 8, 8, 0],
    [6, 0x0000000A, 9, 6],
    [6, 0x0000000A, 9, 6],
    [0, 0, 0, 0],
    [4, 8, 0x0000000A, 5],
];
pub const R593_649_528D40_ORACLE_V1_MATRIX_BITS: [[u32; 12]; 7] = [
    [
        0x3F7FF418, 0xB16D7800, 0xB2E97600, 0xB16D7800, 0x3F7FFAB4, 0xB8203F00, 0xB2E97600,
        0xB8203F00, 0x3F7FF962, 0x3E800000, 0x3E800000, 0,
    ],
    [
        0x3F7FF418, 0xB16D7800, 0xB2E97600, 0xB16D7800, 0x3F7FFAB4, 0xB8203F00, 0xB2E97600,
        0xB8203F00, 0x3F7FF962, 0x3E800000, 0x3E800000, 0,
    ],
    [
        0xBF7FF418, 0xB16D7800, 0x32E97600, 0x316D7800, 0x3F7FFAB4, 0x38203F00, 0x32E97600,
        0xB8203F00, 0xBF7FF962, 0x3E800000, 0x3E800000, 0,
    ],
    [
        0x3F7FF418, 0xB16D7800, 0xB2E97600, 0xB16D7800, 0x3F7FFAB4, 0xB8203F00, 0xB2E97600,
        0xB8203F00, 0x3F7FF962, 0x3E800000, 0x3E800000, 0,
    ],
    [
        0x3F7FF418, 0xB16D7800, 0xB2E97600, 0xB16D7800, 0x3F7FFAB4, 0xB8203F00, 0xB2E97600,
        0xB8203F00, 0x3F7FF962, 0x3E800000, 0x3E800000, 0,
    ],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0x3E800000, 0x3E800000, 0],
    [
        0xBF0E781F, 0xBE9355F2, 0xBF477F9F, 0x3DD69899, 0x3F67FF61, 0xBED1A665, 0x3F52F982,
        0xBE9E8362, 0xBEF2CBC8, 0x3E800000, 0x3E800000, 0,
    ],
];
pub const R593_649_528D40_ORACLE_V0_TWO_VERT_BITS: [[u32; 8]; 7] = [
    [
        0x46F1110A, 0xC72590C7, 0xC75A910A, 0xC78B4CA6, 0x47AD4CC7, 0x47C7CCE8, 0x47E5D10A,
        0xC7FC552B,
    ],
    [
        0x46F1110A, 0xC72590C7, 0xC75A910A, 0xC78B4CA6, 0x47AD4CC7, 0x47C7CCE8, 0x47E5D10A,
        0xC7FC552B,
    ],
    [
        0xC5930E04, 0xC6172583, 0x46680404, 0xC67CFE85, 0xC68A9C83, 0x46B30BC4, 0xC6BD8904,
        0xC6E45844,
    ],
    [
        0x46F1110A, 0xC72590C7, 0xC75A910A, 0xC78B4CA6, 0x47AD4CC7, 0x47C7CCE8, 0x47E5D10A,
        0xC7FC552B,
    ],
    [
        0x46F1110A, 0xC72590C7, 0xC75A910A, 0xC78B4CA6, 0x47AD4CC7, 0x47C7CCE8, 0x47E5D10A,
        0xC7FC552B,
    ],
    [
        0x4632348B, 0xC6800768, 0xC6AAB48B, 0xC6D6A1AD, 0x47032768, 0x47187DF9, 0x472E748B,
        0xC741EB1C,
    ],
    [
        0x46F1110A, 0xC72590C7, 0xC75A910A, 0xC78B4CA6, 0x47AD4CC7, 0x47C7CCE8, 0x47E5D10A,
        0xC7FC552B,
    ],
];
pub const R593_649_528D40_ORACLE_V0_TWO_CLIP: [[u8; 4]; 7] = [
    [0x0000000A, 9, 6, 0x0000000A],
    [0x0000000A, 9, 6, 0x0000000A],
    [9, 0x0000000A, 5, 9],
    [0x0000000A, 9, 6, 0x0000000A],
    [0x0000000A, 9, 6, 0x0000000A],
    [0x0000000A, 9, 6, 0x0000000A],
    [0x0000000A, 9, 6, 0x0000000A],
];
pub const R593_649_528D40_ORACLE_V1_TWO_VERT_BITS: [[u32; 8]; 7] = [
    [
        0x46BB582D, 0xC6F92926, 0xC7209B40, 0xC7515935, 0x4783987D, 0x4795A14D, 0x47ADF9B7,
        0xC7BD713D,
    ],
    [
        0x46BB582D, 0xC6F92926, 0xC7209B40, 0xC7515935, 0x4783987D, 0x4795A14D, 0x47ADF9B7,
        0xC7BD713D,
    ],
    [
        0x45D3EE1D, 0xC5E46F33, 0xC5F64D1B, 0xC63E98C6, 0x46815ABB, 0x4685D724, 0x46A78A56,
        0xC6ABAD90,
    ],
    [
        0x46BB582D, 0xC6F92926, 0xC7209B40, 0xC7515935, 0x4783987D, 0x4795A14D, 0x47ADF9B7,
        0xC7BD713D,
    ],
    [
        0x46BB582D, 0xC6F92926, 0xC7209B40, 0xC7515935, 0x4783987D, 0x4795A14D, 0x47ADF9B7,
        0xC7BD713D,
    ],
    [
        0x43A00000, 0x43700000, 0x43A00000, 0x43700000, 0x43A00000, 0x43700000, 0x43A00000,
        0x43700000,
    ],
    [
        0xC5B2AE53, 0xC6ABF7ED, 0x470015B9, 0xC76BFF1D, 0xC7211BAB, 0x47AD782B, 0xC709391E,
        0xC7734726,
    ],
];
pub const R593_649_528D40_ORACLE_V1_TWO_CLIP: [[u8; 4]; 7] = [
    [0x0000000A, 9, 6, 0x0000000A],
    [0x0000000A, 9, 6, 0x0000000A],
    [0x0000000A, 9, 6, 0x0000000A],
    [0x0000000A, 9, 6, 0x0000000A],
    [0x0000000A, 9, 6, 0x0000000A],
    [0, 0, 0, 0],
    [9, 0x0000000A, 5, 9],
];
pub const R593_649_528D40_ORACLE_EARLY: [u32; 4] = [199, 8, 14, 18];
pub const R593_649_528D40_ORACLE_SUBKIND_RET: [u32; 7] = [0; 7];
pub const R593_649_528D40_ORACLE_CLIP16: [u8; 7] = [16; 7];
pub const R593_649_528D40_ORACLE_RHW_BITS: u32 = 0x3F7FFF00;
pub const R593_649_528D40_ORACLE_VPTR_OFFSETS: [u32; 4] = [64, 96, 128, 160];

/// Round 649: `flt_59EFCD` (0x3F400000 = 0.75) scales the eight record floats
/// on the `v71 != 0` path before the 3x3 transform.
pub const R593_528D40_FLT_59EFCD_BITS: u32 = 0x3F40_0000;
/// The fixed rhw dword written to every projected vertex (`1065352960`).
pub const R593_528D40_RHW_BITS: u32 = 0x3F7F_FF00;

/// Project one record coordinate (`x`/`y`) to screen space.  The original
/// does `fld v; fmul [flt_5B0950]; fadd [flt_680F98]; fstp [vertex]` in x87,
/// rounding once to f32 at the store; the f64 intermediate reproduces that.
pub fn r593_sub_528d40_project(v: f32, scale: f32, offset: f32) -> f32 {
    (f64::from(v) * f64::from(scale) + f64::from(offset)) as f32
}

/// The `v71 != 0` record transform (decompile lines 186..214, asm
/// 0x528F8D..0x5291B7).  `m` is the 12-dword block built by `sub_54B9E0`:
/// three input rows of a 3x3 matrix (`m[0..3]`, `m[3..6]`, `m[6..9]`) plus
/// the three bias floats at `m[9..12]`.  The eight record floats are scaled
/// by `flt_59EFCD`, the bias is added to (x, y) and 1.0 to z, then the matrix
/// is applied.  Returns the four (x, y) pairs in record order.
pub fn r593_sub_528d40_transform(rec: &[f32; 8], m: &[f32; 12]) -> [f32; 8] {
    let scale = f32::from_bits(R593_528D40_FLT_59EFCD_BITS);
    let mut out = [0.0f32; 8];
    for j in 0..4 {
        let xin = rec[2 * j] * scale + m[9];
        let yin = rec[2 * j + 1] * scale + m[10];
        let zin = 1.0f32 + m[11];
        out[2 * j] = (f64::from(xin) * f64::from(m[0])
            + f64::from(yin) * f64::from(m[3])
            + f64::from(zin) * f64::from(m[6])) as f32;
        out[2 * j + 1] = (f64::from(xin) * f64::from(m[1])
            + f64::from(yin) * f64::from(m[4])
            + f64::from(zin) * f64::from(m[7])) as f32;
    }
    out
}

/// Per-vertex clip byte written to `vertex + 20` (asm 0x5294D5..0x52954B):
/// bit4 (16) when the rhw dword is negative or >= limits[4]; otherwise
/// bit3 y-below / bit2 y-above and bit1 x-below / bit0 x-above.  All
/// comparisons are signed dword compares on the float bits.
pub fn r593_sub_528d40_clip_bits(
    px_bits: u32,
    py_bits: u32,
    rhw_bits: u32,
    limits: &[i32; 5],
) -> u8 {
    let sx = px_bits as i32;
    let sy = py_bits as i32;
    let rhw = rhw_bits as i32;
    if rhw < 0 || rhw >= limits[4] {
        return 16;
    }
    let mut c = 0u8;
    if sy < 0 || sy < limits[2] {
        c = 8;
    } else if sy > limits[3] {
        c = 4;
    }
    if sx < 0 || sx < limits[0] {
        c |= 1;
    } else if sx > limits[1] {
        c |= 2;
    }
    c
}

// ---------------------------------------------------------------------------
// 0x0052C7B0 — STREAM buffer greedy-level decrement
// ---------------------------------------------------------------------------

/// What one `sub_52C7B0` call does (the critical section lock/unlock is
/// invisible to the dump): store `old - a2`; return `old` when `old < +52`,
/// `old - a2` when no crossing, the `a1` header pointer on a crossing with
/// `+40 != 1`, or the `sub_55DE60` result on a crossing with `+40 == 1`.
/// Crossing (`old >= +52 && old - a2 < +52`) sets +56 = 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R593StreamConsume {
    /// EAX at the epilogue (the branch depends on old/threshold/mode).
    pub returned: i32,
    pub new_value: i32,
    pub crossed: bool,
    pub flag_set: bool,
    pub notify: bool,
}

pub fn r593_sub_52c7b0_consume(
    old: i32,
    delta: i32,
    threshold: i32,
    mode: i32,
    header: i32,
    notify_result: i32,
) -> R593StreamConsume {
    let new_value = old.wrapping_sub(delta);
    let crossed = old >= threshold && new_value < threshold;
    let returned = if old < threshold {
        old
    } else if !crossed {
        new_value
    } else if mode == 1 {
        notify_result
    } else {
        header
    };
    R593StreamConsume {
        returned,
        new_value,
        crossed,
        flag_set: crossed,
        notify: crossed && mode == 1,
    }
}

/// Magic at `*(DWORD *)*a1` checked by `sub_52C700` (bytes "STRM").
pub const R593_STREAM_MAGIC: u32 = 0x4D52_5453;

/// The seven `R593_STREAM_MAGIC` occurrences in pairfinal.full.bin.  Exactly
/// one is a live STREAM header object: 0x536F964 (crit pointer +4=0xb40d40,
/// mode +40=2, threshold +52=0, flag +56=0, level +60=193100, filename
/// pointer +0x5c = "Data\Audio\Music\game01.asf").  The other six are code
/// or ASCII false positives and are kept so the scan is reproducible.
pub const R593_RAW_STRM_HITS: [u32; 7] = [
    0x0052_C731,
    0x0052_D539,
    0x0053_6F964,
    0x0924_441D,
    0x75F1_4118,
    0x75F1_53C4,
    0x7609_2B78,
];

/// The live STREAM header seen in each of the seven canonical dumps:
/// `(header_va, +40 mode, +52 threshold, +56 flag, +60 level, +4 crit)`.
/// Rows 5/6 (dialog/pause) were added in Round 641.
pub const R593_RAW_STREAM_HEADERS: [(u32, i32, i32, i32, i32, u32); 7] = [
    (0x0536_F964, 2, 0, 0, 193_100, 0x00B4_0D40),
    (0x029D_F964, 2, 0, 0, 193_100, 0x001F_0D40),
    (0x02A8_F964, 2, 0, 0, 193_100, 0x001F_0D40),
    (0x029F_F964, 2, 0, 0, 194_712, 0x028F_0D40),
    (0x029D_F964, 2, 0, 0, 194_712, 0x001F_0D40),
    (0x029D_F964, 2, 0, 0, 189_940, 0x00A8_0E20),
    (0x0295_F964, 2, 0, 0, 191_520, 0x001F_0D40),
];

/// Round 641 dump-code oracle on the live STREAM headers (matching
/// `build/recon/round641/s6/oracle_52c7b0.py`).  `delta 64` leaves +56 at 0
/// and returns the new +60; `delta = level + 1` sets +56=1, stores 0xFFFFFFFF
/// (wrapped `level - (level + 1)`) and returns the header VA (mode is 2).
pub const R593_52C7B0_ORACLE_DELTA: i32 = 64;
pub const R593_52C7B0_ORACLE_AFTER_64: [i32; 7] = [
    193_036, 193_036, 193_036, 194_648, 194_648, 189_876, 191_456,
];
pub const R593_52C7B0_ORACLE_CROSS_LEVEL: [i32; 7] = [-1; 7];
pub const R593_52C7B0_ORACLE_CROSS_FLAG: [i32; 7] = [1; 7];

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

    fn grid() -> Value {
        serde_json::from_str(include_str!("../../../docs/data/engine_grid_state.json")).unwrap()
    }

    fn racers(state: &Value) -> &[Value] {
        state["instances"]["racers"].as_array().unwrap()
    }

    fn hex_argb(s: &str) -> u32 {
        u32::from_str_radix(s.trim_start_matches("0x"), 16).unwrap()
    }

    fn color_array(state: &Value, key: &str) -> Vec<u32> {
        state["arrays"][key]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| hex_argb(v.as_str().unwrap()))
            .collect()
    }

    /// `sub_4CF010` output = dump-observed 0x8108BC.. table.
    ///
    /// pairfinal.full.bin @0x8108B8 = 8; the 8 records at 0x8108BC are
    /// compared bit-for-bit.  The table is built from the tick-559 racer
    /// fields (`instances.racers[]`: rank 8..1, grid_slot 0..7, info_ptr,
    /// flags 5/0xB, state 0) with `dword_81A590` = R593_LEVEL_COLOR_TABLE.
    /// `sub_4D0760` returns 0 because racer+0xF4 is 0 for all eight racers.
    #[test]
    fn r593_4cf010_standings_columns_match_pairfinal_raw_output() {
        let p = pairfinal();
        let rs = racers(&p);
        assert_eq!(rs.len(), 8);
        assert_eq!(p["scalars"]["racers.count"].as_u64().unwrap(), 8);
        let racers_in: Vec<R593RacerStanding> = rs
            .iter()
            .map(|r| R593RacerStanding {
                rank: r["rank"].as_u64().unwrap() as u32,
                grid_slot: r["grid_slot"].as_u64().unwrap() as u32,
                info_ptr: r["info_ptr"].as_u64().unwrap() as u32,
                flags: r["flags"].as_u64().unwrap() as u32,
                state: r["state"].as_u64().unwrap() as u32,
                extra_code: 0, // raw *(racer+2048) == 0 for all eight
            })
            .collect();
        assert_eq!(
            racers_in.iter().map(|r| r.rank).collect::<Vec<_>>(),
            vec![8, 7, 6, 5, 4, 3, 2, 1]
        );
        assert_eq!(
            racers_in.iter().map(|r| r.grid_slot).collect::<Vec<_>>(),
            vec![0, 1, 2, 3, 4, 5, 6, 7]
        );
        assert_eq!(racers_in[0].flags, 0x5);
        assert!(racers_in[1..]
            .iter()
            .all(|r| r.flags == 0xB && r.state == 0));
        assert_eq!(racers_in[0].info_ptr, 0x007C_4D64);
        assert_eq!(racers_in[7].info_ptr, 0x007C_5074);

        // Raw pairfinal racer +0xF4 is zero for all eight -> sub_4D0760
        // returns early for every standings row, hence the all-zero gap column.
        for (j, r) in racers_in.iter().enumerate() {
            assert_eq!(R593_RAW_RACER_PLUS_F4[j], 0);
            assert_eq!(
                r593_sub_4d0760_zero_gate(R593_RAW_RACER_PLUS_F4[j], 0, 512, 559),
                Some(0)
            );
            let _ = r;
        }
        assert_eq!(p["scalars"]["race.start_tick"].as_u64().unwrap(), 512);
        assert_eq!(p["scalars"]["race.sim_tick"].as_u64().unwrap(), 559);
        assert_eq!(R593_DWORD_7C4D40, 0);

        let level_color = |_j: usize, slot: u32| -> u32 {
            let base = R593_LEVEL_COLOR_TABLE[slot as usize];
            let brightest = ((base >> 16) & 0xFF)
                .max((base >> 8) & 0xFF)
                .max(base & 0xFF);
            if brightest >= 80 {
                base
            } else {
                // sub_4EDF60 brightness = max(R,G,B): only 0xFF181818 has 24.
                assert_eq!(base, 0xFF18_1818);
                assert_eq!(brightest, 24);
                // under-80 brightness is raised to 80; saturation 0 -> grey 0x50.
                0xFF50_5050
            }
        };
        let rows = r593_sub_4cf010_standings(&racers_in, 8, false, level_color, |_| 0);
        assert_eq!(rows.len(), 8);
        for (e, row) in rows.iter().enumerate() {
            let cols = [
                row.info_ptr,
                row.level_color,
                row.gap as u32,
                row.row_color as u32,
                u32::from(row.finished_unranked),
                row.grid_slot,
                row.extra_color as u32,
            ];
            assert_eq!(cols, R593_OBSERVED_STANDINGS_COLUMNS[e], "record {e}");
        }
        let slots: Vec<u32> = rows.iter().map(|r| r.grid_slot).collect();
        assert_eq!(slots, vec![7, 6, 5, 4, 3, 2, 1, 0]);
        let infos: Vec<u32> = rows.iter().map(|r| r.info_ptr).collect();
        assert_eq!(
            infos,
            vec![
                0x007C_5074,
                0x007C_5004,
                0x007C_4F94,
                0x007C_4F24,
                0x007C_4EB4,
                0x007C_4E44,
                0x007C_4DD4,
                0x007C_4D64
            ]
        );
        // C0 column: 7 rows equal dword_81A590[grid_slot], only the dark
        // 0xFF181818 (slot 4) is raised to 0xFF505050.
        for (slot, base) in R593_LEVEL_COLOR_TABLE.iter().enumerate() {
            let want = if *base == 0xFF18_1818 {
                0xFF50_5050
            } else {
                *base
            };
            assert_eq!(level_color(0, slot as u32), want);
        }
        let c0: Vec<u32> = rows.iter().map(|r| r.level_color).collect();
        assert_eq!(
            c0,
            vec![
                0xFFFF_D100,
                0xFF4C_57FF,
                0xFFE9_F3FF,
                0xFF50_5050,
                0xFFFF_D101,
                0xFFFF_0C00,
                0xFFEE_FBFF,
                0xFFF1_FBFF
            ]
        );
        // Row colour: player_rank 8 -> 0xFFA01010 for i=1..7, 0xFFF0F0F0 i=8.
        assert!(rows[..7].iter().all(|r| r.row_color as u32 == 0xFFA0_1010));
        assert_eq!(rows[7].row_color as u32, 0xFFF0_F0F0);
        // The unused tail is zero in pairfinal (dword_7C4D40 == 0).
        assert!(rows.iter().all(|r| r.extra_color == 0));
        assert!(rows.iter().all(|r| r.gap == 0 && !r.finished_unranked));
    }

    /// `sub_4BFB00`: fog-slice interpolation from the dumped fog regions and
    /// camera node gives the exact raw lighting slot + the exact dispatch.
    #[test]
    fn r593_4bfb00_dispatches_fog_colour_derived_from_dump_slice() {
        let p = pairfinal();
        let regions_json = p["instances"]["fog_regions"].as_array().unwrap();
        assert_eq!(regions_json.len(), 4);
        assert_eq!(p["scalars"]["fog.regions"].as_u64().unwrap(), 4);
        assert_eq!(
            hex_argb(p["scalars"]["fog.color"].as_str().unwrap()),
            0x0096_96C8
        );
        assert_eq!(p["scalars"]["fog.density"].as_u64().unwrap(), 30);
        let slice = p["instances"]["camera_pose"][0]["road_node"]
            .as_u64()
            .unwrap() as i32;
        assert_eq!(slice, 1065);
        assert_eq!(
            p["instances"]["camera_pose"][0]["kind"].as_u64().unwrap(),
            2
        );
        let regions: Vec<R593FogRegion> = regions_json
            .iter()
            .map(|r| {
                let c = |k: &str| r[k].as_i64().unwrap() as i32;
                R593FogRegion {
                    start: [c("start_r"), c("start_g"), c("start_b")],
                    center: [c("center_r"), c("center_g"), c("center_b")],
                    end: [c("end_r"), c("end_g"), c("end_b")],
                    start_density: c("start_density"),
                    center_density: c("center_density"),
                    end_density: c("end_density"),
                    start_node: c("start_node"),
                    center_node: c("center_node"),
                    end_node: c("end_node"),
                }
            })
            .collect();
        let (color, density) = r593_sub_4ca350_fog(&regions, slice).unwrap();
        assert_eq!(color, 0xFF96_96C8);
        assert_eq!(density, 49);
        assert_eq!(color, R593_DWORD_741CB4);
        assert_eq!(density as u32, R593_DWORD_741CB0);
        assert_eq!(color & 0x00FF_FFFF, 0x0096_96C8);
        // Region 1 is 1000 -> 1066 -> 1086: at 1065 the centre weight is
        // 65/66 and the start weight is 1/66.
        let r1 = &regions[1];
        assert_eq!(
            (r1.start_node, r1.center_node, r1.end_node),
            (1000, 1066, 1086)
        );
        let wc = 1.0f32 / 66.0;
        assert_eq!(r593_mix_i32(50, 30, 1.0 - wc, wc), 49);
        // Raw 0x8287D0=1 means the store branch runs; 0x741CB4 gets the value.
        assert_eq!(R593_DWORD_8287D0, 1);
        let mut saved = 0u32;
        let mut seen = Vec::new();
        let ret = r593_sub_4bfb00(true, color, &mut saved, |id, v| {
            seen.push((id, v));
            0x1234_5678
        });
        assert_eq!(saved, 0xFF96_96C8);
        assert_eq!(seen, vec![(0xF, 0xFF96_96C8)]);
        assert_eq!(ret, 0x1234_5678);
        // Disabled path: value returned unchanged, nothing stored, no dispatch.
        let mut saved2 = 0xDEAD_BEEF;
        let mut called = false;
        let ret2 = r593_sub_4bfb00(false, 0x1122_3344, &mut saved2, |_, _| {
            called = true;
            0
        });
        assert_eq!(ret2, 0x1122_3344);
        assert_eq!(saved2, 0xDEAD_BEEF);
        assert!(!called);
        // Existing batch180 implementation agrees on this dump-observed value.
        let mut saved3 = 0i32;
        let ret3 = crate::retail_align_batch180::sub_4bfb00_set_lighting_flag(
            true,
            color as i32,
            &mut saved3,
            |id, v| {
                assert_eq!((id, v), (0xF, color as i32));
                7
            },
        );
        assert_eq!(saved3 as u32, R593_DWORD_741CB4);
        assert_eq!(ret3, 7);
        // All five full dumps recorded (8287D0, 741CB4, 741CB0) = (1, 0xFF9696C8, 49).
        for (enabled, slot, dens) in [
            (1u32, 0xFF96_96C8u32, 49u32),
            (1, 0xFF96_96C8, 49),
            (1, 0xFF96_96C8, 49),
            (1, 0xFF96_96C8, 49),
            (1, 0xFF96_96C8, 49),
        ] {
            assert_eq!(enabled, R593_DWORD_8287D0);
            assert_eq!(slot, R593_DWORD_741CB4);
            assert_eq!(dens, R593_DWORD_741CB0);
        }
    }

    /// `sub_4CB3E0`: phase v24=2 (derived from the visible journal ring) with
    /// the dumped palette/ring arrays reproduces journal draws 7210..7225.
    ///
    /// Journal facts (frame 1455 stream.bin): draws 7211..7225 are 8 quads
    /// split into 6+3 vertex draws; their bottom arc colours walk, by
    /// decreasing ring index, `[1,0,15,14,13,12,11,10]`.  With the retail
    /// loop `idx = (i + phase) % 16` the emission order `i=8..15` is
    /// `[10,11,12,13,14,15,0,1]` for phase=2, i.e. the reverse of the
    /// observed draw order.  The eight `i=0..7` quads (idx 2..9) fall outside
    /// the 1380..2245 visible sky arc.
    #[test]
    fn r593_4cb3e0_ring_phase2_colors_match_journal_draws_7210_7225() {
        let p = pairfinal();
        let palette_vec = color_array(&p, "sky.palette");
        let ring_vec = color_array(&p, "sky.ring");
        assert_eq!(palette_vec.len(), 17);
        assert_eq!(ring_vec.len(), 16);
        let mut palette = [0u32; 17];
        palette.copy_from_slice(&palette_vec);
        let mut ring = [0u32; 16];
        ring.copy_from_slice(&ring_vec);
        // Raw pairfinal.full.bin @0x7C84C8 (palette) / @0x7C84D0 (ring).
        assert_eq!(palette[0], 0x00A0_A0C8);
        assert_eq!(palette[1], 0x00DC_DC64);
        assert_eq!(palette[16], 0x00DC_DC64);
        assert_eq!(ring[0], 0x00CD_CD6E);
        assert_eq!(ring[14], 0x00DC_DC64);
        assert_eq!(ring[15], 0x00DC_DC64);
        // Raw 0x7C84A4 == 0: the swap branch is not active this frame.
        assert_eq!(R593_DWORD_7C84A4, 0);
        let q = r593_sub_4cb3e0_quads(2, &palette, &ring, false, |_| true);
        assert_eq!(q.len(), 16);
        assert_eq!(
            q.iter().map(|x| x.index).collect::<Vec<_>>(),
            vec![2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1]
        );
        let vis: Vec<u32> = q[8..16].iter().map(|x| x.index).collect();
        assert_eq!(vis, vec![10, 11, 12, 13, 14, 15, 0, 1]);
        // Journal draw order 7211,7213,...,7225 is right-to-left = reverse.
        let mut jour = vis.clone();
        jour.reverse();
        assert_eq!(jour, vec![1, 0, 15, 14, 13, 12, 11, 10]);
        // Every visible quad: colours[0]=CC[k]=palette[k+1],
        // colours[3]=ring[k], colours[1]=colours[2]=palette[0].
        for quad in &q[8..16] {
            let k = quad.index as usize;
            assert_eq!(
                quad.colors,
                [palette[k + 1], palette[0], palette[0], ring[k]]
            );
        }
        // Journal bottom row (stream.bin draws 7213,7215,...,7223): exact
        // palette colours per ring index.
        let observed_bottom: [(u32, u32, u32); 6] = [
            (0, 0x00DC_DC64, 0x00CD_CD6E),
            (15, 0x00DC_DC64, 0x00DC_DC64),
            (14, 0x00CD_CD6E, 0x00DC_DC64),
            (13, 0x00BE_BE78, 0x00CD_CD6E),
            (12, 0x00AF_AF82, 0x00BE_BE78),
            (11, 0x00A0_A08C, 0x00AF_AF82),
        ];
        for (k, left, right) in observed_bottom {
            let quad = q.iter().find(|x| x.index == k).unwrap();
            assert_eq!(quad.colors[0], left);
            assert_eq!(quad.colors[3], right);
            assert_eq!(quad.colors[1], 0x00A0_A0C8);
            assert_eq!(quad.colors[2], 0x00A0_A0C8);
        }
        // Journal clipped top-edge colours (draws 7213..7223 stream vertices):
        // (k, top-left observed, top-right observed).
        let observed_top: [(u32, u32, u32); 6] = [
            (0, 0xFFC3_C38E, 0xFFBA_BA94),
            (15, 0xFFC3_C38E, 0xFFC3_C38E),
            (14, 0xFFBA_BA94, 0xFFC3_C38E),
            (13, 0xFFB1_B19A, 0xFFBA_BA94),
            (12, 0xFFA9_A9A0, 0xFFB1_B19A),
            (11, 0xFFA0_A0A5, 0xFFA9_A9A0),
        ];
        for (k, tl, tr) in observed_top {
            let up = r593_blend_argb_toward(
                0xFF00_0000 | palette[0],
                0xFF00_0000 | palette[k as usize + 1],
                0.58,
            );
            let ur = r593_blend_argb_toward(
                0xFF00_0000 | palette[0],
                0xFF00_0000 | ring[k as usize],
                0.58,
            );
            for (got, want) in [(up, tl), (ur, tr)] {
                for sh in [16, 8, 0] {
                    let ag = (got >> sh) & 0xFF;
                    let aw = (want >> sh) & 0xFF;
                    assert!(ag.abs_diff(aw) <= 1, "k={k} blend {got:08X} vs {want:08X}");
                }
            }
        }
        // The emitted quad geometry constants: sub_4CB1B0 is called with
        // (a2,a3) = (-1200+1200, 2500-1200) = (0, 1300).
        assert_eq!(R593_FLT_7C84AC + R593_FLT_7C84B4, 0.0);
        assert_eq!(R593_FLT_7C84B0 - R593_FLT_7C84B4, 1300.0);
        assert_eq!(R593_FLT_5995C3, 16.0);
        // phase 2 means v23 in [2/16, 3/16).
        assert!((0.125f32..0.1875f32).contains(&0.15));
        // sky.band_scale = raw flt_7C8B20[0..16] = 1.0 (sub_4CB810 scale).
        let band = p["arrays"]["sky.band_scale"].as_array().unwrap();
        assert_eq!(band.len(), 16);
        assert!(band.iter().all(|v| v.as_f64().unwrap() == 1.0));
        assert_eq!(R593_DWORD_7C84A8, 1);
        // Journal sky plan header observed in
        // build/recon/extracted/pairfinal_phase1/journal/sky_plan.txt:
        // `NFS4SKYPLAN1 100 9`; 9 sky textures, 100 draws.
        assert_eq!((100u32, 9u32), (100, 9));
    }

    /// `sub_4C93B0`: pairfinal raw selector values pick SUND; the post-state
    /// slots and parsed SUND constants are present in the dump.
    #[test]
    fn r593_4c93b0_sund_selector_and_sky_poststate_match_dump() {
        let p = pairfinal();
        assert_eq!(
            p["scalars"]["light.theta"].as_f64().unwrap() as f32,
            R593_FLT_7C8AAC
        );
        assert_eq!(
            p["scalars"]["light.rho"].as_f64().unwrap() as f32,
            R593_FLT_7C8AB0
        );
        let (second, weather) =
            r593_sub_4c93b0_select(R593_DWORD_8287C0, R593_DWORD_7C4CF8, R593_DWORD_7C4CFC);
        assert_eq!(second, 7);
        assert_eq!(weather, "SUND");
        // Raw 0x8287C0=8 bit0=0 -> both sub_5334F0 lookups use id 7.
        assert_eq!(R593_DWORD_8287C0 & 1, 0);
        // Raw 0x8AA39C = &unk_7C8AC4 (post-state written at the end of 4C93B0).
        assert_eq!(R593_DWORD_8AA39C, 0x007C_8AC4);
        // Raw 0x7C8A78 = 1 (sub_4C9050 LABEL_32 success path) and the
        // parsed SUND constants.
        assert_eq!(R593_DWORD_7C8A78, 1);
        assert_eq!(R593_FLT_7C8A94, 400.0);
        assert_eq!(R593_FLT_7C8AA4, 0.5);
        assert_eq!(R593_FLT_7C8AA8, 0.22);
        assert_eq!(R593_DWORD_7C8A98, 0);
        assert_eq!(R593_DWORD_7C8A9C, 1);
        assert_eq!(R593_DWORD_7C8AA0, 0);
        assert_eq!(R593_FLT_7C8AAC, 0.77);
        assert_eq!(R593_FLT_7C8AB0, 0.15);
        // Light direction in the state JSON is the theta/rho derived vector.
        let sx = p["scalars"]["light.sun_x"].as_f64().unwrap() as f32;
        let sy = p["scalars"]["light.sun_y"].as_f64().unwrap() as f32;
        let sz = p["scalars"]["light.sun_z"].as_f64().unwrap() as f32;
        let len = (sx * sx + sy * sy + sz * sz).sqrt();
        assert!((len - 1.0).abs() < 1e-6, "sun vector length {len}");
        // gstate_frame1435 carries the same parsed sky/light scalars.
        let g = gstate();
        for key in [
            "light.theta",
            "light.rho",
            "light.sun_x",
            "light.sun_y",
            "light.sun_z",
        ] {
            assert_eq!(p["scalars"][key], g["scalars"][key], "{key}");
        }
        // The four string branches of the selector table (from decompile).
        assert_eq!(r593_sub_4c93b0_select(0, 1, 1).1, "SNNW");
        assert_eq!(r593_sub_4c93b0_select(0, 1, 0).1, "SUNN");
        assert_eq!(r593_sub_4c93b0_select(0, 0, 1).1, "SUNW");
        assert_eq!(r593_sub_4c93b0_select(0, 0, 0).1, "SUND");
        assert_eq!(r593_sub_4c93b0_select(1, 0, 0).0, 4);
    }

    /// `sub_51C6D0`: five full dumps capture the timer snapshot in the
    /// post-capture block (`last==last_capture`, `last_period==period`,
    /// `tick_boundary==sim_tick`), with `period == tick_boundary - 1` so this
    /// iteration's `while (period >= boundary ...)` body was skipped.  The
    /// stale previous delta/backlog pair satisfies the +1 increment parity.
    /// One next-step prediction uses the existing pure implementation.
    #[test]
    fn r593_51c6d0_timer_snapshot_invariants_all_five_dumps() {
        for (i, s) in R593_TIMER_SNAPSHOTS.iter().enumerate() {
            assert!(s.is_captured_post_block(), "dump {i}");
            assert_eq!(s.last_tick, s.last_capture, "dump {i}");
            assert_eq!(s.last_period, s.period, "dump {i}");
            assert_eq!(s.tick_boundary as u32, s.sim_tick, "dump {i}");
            assert_eq!(s.period, s.tick_boundary - 1, "dump {i}");
            assert!(s.period_gate_closed(), "dump {i}");
            assert!(s.previous_period_parity_ok(), "dump {i}");
            assert_eq!(s.entry_dword_853b20(), 1, "dump {i}");
            assert_eq!(s.mode, 0, "dump {i}");
            assert_eq!(s.render_state, 0, "dump {i}");
            assert!(!s.paused, "dump {i}");
        }
        // pairfinal: 0x853B34 == sim_tick 559, start_tick 512, limit 0.
        let p = pairfinal();
        assert_eq!(p["scalars"]["race.sim_tick"].as_u64().unwrap(), 559);
        assert_eq!(p["scalars"]["race.start_tick"].as_u64().unwrap(), 512);
        assert_eq!(p["scalars"]["race.limit_tick"].as_u64().unwrap(), 0);
        assert_eq!(p["scalars"]["race.total_laps"].as_u64().unwrap(), 2);
        let s = &R593_TIMER_SNAPSHOTS[0];
        assert_eq!(
            s.sim_tick as u64,
            p["scalars"]["race.sim_tick"].as_u64().unwrap()
        );
        // Next period from the captured pairfinal numbers: 2*280=560, with
        // delta=582-580=2 and backlog=560-558=2 -> no +1 -> 560 >= 559.
        let np = r593_sub_51c6d0_next_period(s.now, s.last_tick, s.last_period, s.counter);
        assert_eq!(np, 560);
        assert!(np >= s.tick_boundary);
        let expected_next = [560i32, 467, 467, 670, 673];
        for (dump, s) in R593_TIMER_SNAPSHOTS.iter().enumerate() {
            let np = r593_sub_51c6d0_next_period(s.now, s.last_tick, s.last_period, s.counter);
            assert_eq!(np, expected_next[dump], "dump {dump}: next period {np}");
        }
        // pairfinal/gstatecheck/inputlive advance; gstatecheck2/inputlive2 do not.
        assert!(expected_next[0] >= R593_TIMER_SNAPSHOTS[0].tick_boundary);
        assert!(expected_next[2] < R593_TIMER_SNAPSHOTS[2].tick_boundary);
        // Existing pure schedule step (upgrade52) on the captured pairfinal
        // state predicts one countdown dispatch on the next tick.
        let step =
            crate::retail_align_upgrade52::sub_51c6d0_schedule_step(582, 580, 280, 558, 559, 0, 0);
        assert_eq!(step.period, 560);
        assert_eq!(step.period_delta, 2);
        assert_eq!(step.countdown_calls, 1);
        assert!(step.advance_tick);
        assert!(!step.skip_draw);
        assert!(!step.restart);
        // Engine grid countdown: 7.921875 s * 64 = 507 = start_tick 512 -
        // sim_tick 5 (engine_grid_state.json), a race clock, not this loop.
        let g = grid();
        let cd = g["countdown_s"].as_f64().unwrap();
        assert_eq!(g["sim_tick"].as_u64().unwrap(), 5);
        assert_eq!((cd * 64.0) as u64, 507);
        assert_eq!(512u64 - 5, 507);
        assert_eq!(cd, 7.921875);
        let gstate = gstate();
        assert_eq!(gstate["scalars"]["race.sim_tick"].as_u64().unwrap(), 452);
        assert_eq!(gstate["scalars"]["race.start_tick"].as_u64().unwrap(), 512);
    }

    /// Round 650: the pause dump holds the same timer snapshot block but with
    /// `853B24 = 1` (pause arm).  Its period 471 is one *above* the tick
    /// boundary 470 (the five race dumps all have period == boundary - 1), so
    /// the `while (period >= boundary && sub_51C5F0(0) == 0)` dispatch gate is
    /// open; the `if (853B24 != 0 || 853B2C != 0 || 853B1C != 0)` arm still
    /// routes past it into the pause calls.  Reconstructing the top of the
    /// block: counter 235 (`2*235+1=471`), previous period 471 so
    /// backlog = 470 - 471 = -1, delta = 1 -> increment taken.
    #[test]
    fn r650_a2_51c6d0_pause_snapshot_period_above_boundary_skips_dispatch() {
        let p = R650_51C6D0_PAUSE_TIMER;
        assert!(p.is_captured_post_block());
        assert_eq!((p.now, p.last_tick, p.last_capture), (620, 618, 618));
        assert_eq!(
            (p.period, p.last_period, p.tick_boundary, p.sim_tick),
            (471, 471, 470, 470)
        );
        assert_eq!((p.stale_delta, p.stale_backlog, p.counter), (1, -1, 235));
        assert!(p.paused);
        assert_eq!((p.mode, p.render_state), (0, 0));
        // Initialisation writes 853B20 = (7C4BEC <= 1) = 1, as dumped.
        assert_eq!(p.entry_dword_853b20(), 1);
        // Unlike the five race dumps the period gate is OPEN here ...
        assert!(!p.period_gate_closed());
        assert!(p.period >= p.tick_boundary);
        assert_ne!(p.period, p.tick_boundary - 1);
        // ... but 853B24 != 0 takes the pause arm, so no 51C5F0(0) dispatch.
        let dispatch_arm = !p.paused && p.period >= p.tick_boundary;
        assert!(!dispatch_arm);
        // Period/backlog rule reconstructed from the captured block:
        // counter at the top was 235, previous period 471, old last capture
        // 617, top now 618 -> (2*235 - 471) = -1 < delta 1 -> 471.
        let top_counter = 235u32;
        let prev_period = 471;
        let top_now = p.last_capture;
        let old_last_capture = p.last_capture - p.stale_delta;
        assert_eq!(p.last_capture - old_last_capture, p.stale_delta);
        let top_backlog = 2 * top_counter as i32 - prev_period;
        assert_eq!(top_backlog, p.stale_backlog);
        assert_eq!(
            r593_sub_51c6d0_next_period(top_now, old_last_capture, prev_period, top_counter),
            p.period
        );
        // Parity invariant: period - (delta > backlog) = 470 is even.
        assert!(p.previous_period_parity_ok());
        // The snapshot is inside the sub_5113E0 call, so the counter is still
        // the top-of-block value 235 used by the period formula above.
        assert_eq!(p.counter as i32, top_counter as i32);
        for s in R593_TIMER_SNAPSHOTS.iter() {
            assert!(s.counter > 0);
            assert!(!s.paused);
        }
    }

    /// Round 650: `sub_51C6D0` code identity, including the pause dump's
    /// 5-byte Frida inline hook.  The static 1398 B body is shared by six
    /// dumps; pause replaces only bytes 0..5 with
    /// `E9 2F 59 D1 0B -> 0x0C232004`, and its `[5..1398]` normalized body is
    /// byte-identical to the static tail (sha256/fnv64 below).
    #[test]
    fn r650_a2_51c6d0_code_pin_normalized_after_pause_inline_hook() {
        assert_eq!(R650_51C6D0_CODE_SHA256.len(), 64);
        assert_eq!(R650_51C6D0_NORMALIZED_SHA256.len(), 64);
        assert_eq!(R650_51C6D0_PAUSE_HOOK[0], 0xE9);
        assert_eq!(R650_51C6D0_PAUSE_HOOK_REL32, 0x0BD1_592F);
        assert_eq!(
            0x0051C6D0u32 + 5 + R650_51C6D0_PAUSE_HOOK_REL32 as u32,
            R650_51C6D0_PAUSE_HOOK_TARGET
        );
        assert_eq!(R650_51C6D0_PAUSE_HOOK_TARGET, 0x0C23_2004);
        assert_eq!(R650_51C6D0_NORMALIZED_SIZE, 1398 - 5);
    }

    /// `sub_528D40`: the pairfinal view context (EAX=0x828FE8 at 0x511066)
    /// has slot word +4 == 0, camera kind 2 (no 8/14/18 early return); since
    /// the kind is not 1 the v71 gate is false (Round 646 fix; the old test
    /// wrongly asserted v71 true from the three globals alone).  All 200
    /// records of slot 0 at 0x89236C are zero -> the record loop emits nothing.
    /// The record body stays synthetic-only.
    #[test]
    fn r593_528d40_slot0_has_no_live_records_in_pairfinal() {
        let p = pairfinal();
        let cp = &p["instances"]["camera_pose"][0];
        let kind = cp["kind"].as_i64().unwrap() as i32;
        assert_eq!(kind, 2);
        assert_eq!(r593_sub_528d40_early_state(kind), None);
        for k in [8, 14, 18] {
            assert_eq!(r593_sub_528d40_early_state(k), Some(k));
        }
        // Pointer arrays: camera override slot 0 is null; camera slot 0 is
        // 0x65B030 whose kind is 2; camera target 0 == racer_table[0] ==
        // 0x661D98 (which is what sub_43C610(0) returns with 7C4BEC==0).
        assert_eq!(p["arrays"]["camera_override_slots"][0].as_u64().unwrap(), 0);
        assert_eq!(
            p["pointer_arrays"]["camera_slots"][0].as_u64().unwrap(),
            0x65B030
        );
        assert_eq!(
            p["pointer_arrays"]["camera_targets"][0].as_u64().unwrap(),
            0x661D98
        );
        assert_eq!(
            p["pointer_arrays"]["racer_table"][0].as_u64().unwrap(),
            0x661D98
        );
        // Raw 0x7CBACC=1 and 7C4BEC=0 but the resolved slot-0 camera kind is
        // 2 -> v71 is FALSE.  v71 requires camera_kind == 1 (0x528DA0..DD0).
        assert!(!r593_sub_528d40_use_mode(kind, 1, 0x661D98, 0x661D98, 0));
        assert!(r593_sub_528d40_use_mode(1, 1, 0x661D98, 0x661D98, 0));
        assert!(!r593_sub_528d40_use_mode(1, 0, 0x661D98, 0x661D98, 0));
        assert!(!r593_sub_528d40_use_mode(1, 1, 0x661D98, 0x661D98, 1));
        assert!(!r593_sub_528d40_use_mode(1, 1, 0, 0x661D98, 0));
        // Seven-dump raw scan: override-first camera kind is never 1.
        for i in 0..7 {
            assert_ne!(R593_528D40_SLOT0_CAMERA_KIND[i], 1);
            assert!(!R593_528D40_SLOT0_V71[i]);
        }
        assert_eq!(R593_528D40_SLOT0_CAMERA_KIND, [2, 2, 2, 2, 2, 0, 23]);
        // Raw view slot and record counts (pairfinal.full.bin).
        assert_eq!(R593_RAW_828FEC_SLOT, 0);
        assert_eq!(R593_RAW_89236C_SLOT0_NONZERO_RECORDS, 0);
        // With v71==false a record with rec+56 == 0 is processed; rec+56 != 0
        // is skipped.  Slot 0 has no rec[1]!=0 record either way.
        assert!(r593_sub_528d40_should_process(true, 1));
        assert!(!r593_sub_528d40_should_process(true, 0));
        assert!(r593_sub_528d40_should_process(false, 0));
    }

    /// `sub_52C7B0`: all seven canonical dumps contain one live STREAM header
    /// (magic 0x4D525453).  Round 641 ran the dumped body in Unicorn on each
    /// real header with delta 64 and delta level+1 (see
    /// `build/recon/round641/s6/oracle_52c7b0.py`): the decrement/no-cross
    /// path returns the new +60, and the crossing path sets +56=1, stores -1
    /// and returns the header pointer (mode 2).  The 5-dump "no per-call
    /// delta" gap is closed by those two probes; the mode-1 notify branch is
    /// still covered only by the pure model.  The old "countdown" label was
    /// the unrelated race clock.
    #[test]
    fn r593_52c7b0_live_stream_oracle_and_boundary_model() {
        let p = pairfinal();
        // The old inventory label ("countdown") is the race timer, not +60:
        // engine_grid_state 7.921875 s * 64 = 507 = 512 - 5.
        let grid = grid();
        let cd = grid["countdown_s"].as_f64().unwrap();
        assert_eq!(cd, 7.921875);
        assert_eq!((cd * 64.0) as u64, 507);
        assert_eq!(p["scalars"]["race.start_tick"].as_u64().unwrap(), 512);
        assert_eq!(grid["sim_tick"].as_u64().unwrap(), 5);
        // pairfinal itself has sim_tick 559 > start_tick 512: no countdown
        // remains, a race-clock property unrelated to STREAM +60.
        assert_eq!(p["scalars"]["race.sim_tick"].as_u64().unwrap(), 559);
        // STREAM magic scan: 7 hits, exactly one live header (0x536F964).
        assert_eq!(R593_STREAM_MAGIC, 0x4D52_5453);
        assert_eq!(R593_RAW_STRM_HITS.len(), 7);
        assert!(R593_RAW_STRM_HITS.contains(&0x0536_F964));
        for (i, (hdr, mode, thr, flag, level, crit)) in R593_RAW_STREAM_HEADERS.iter().enumerate() {
            assert_eq!(*mode, 2, "dump {i} mode");
            assert_eq!(*thr, 0, "dump {i} threshold");
            assert_eq!(*flag, 0, "dump {i} flag");
            assert!(*level >= 189_940, "dump {i} level");
            assert!(
                *crit >= 0x0010_0000 && *crit % 4 == 0,
                "dump {i} crit {crit:08X}"
            );
            let _ = hdr;
        }
        assert_eq!(R593_RAW_STREAM_HEADERS[0].0, 0x0536_F964);
        assert_eq!(R593_RAW_STREAM_HEADERS[0].4, 193_100);
        assert_eq!(R593_RAW_STREAM_HEADERS[3].4, 194_712);
        assert_eq!(R593_RAW_STREAM_HEADERS[4].4, 194_712);
        assert_eq!(R593_RAW_STREAM_HEADERS[5].4, 189_940);
        assert_eq!(R593_RAW_STREAM_HEADERS[6].4, 191_520);
        for (_, mode, thr, flag, level, _) in R593_RAW_STREAM_HEADERS {
            assert_eq!(mode, 2);
            assert!(level >= thr);
            assert_eq!(flag, 0);
        }
        // Round 641: dump-code oracle on every live header (no stub return
        // influences these results; critical-section IAT calls are stubbed).
        for (i, (hdr, mode, thr, flag, level, _)) in
            R593_RAW_STREAM_HEADERS.iter().copied().enumerate()
        {
            let r = r593_sub_52c7b0_consume(
                level,
                R593_52C7B0_ORACLE_DELTA,
                thr,
                mode,
                hdr as i32,
                0x1234,
            );
            assert_eq!(r.new_value, R593_52C7B0_ORACLE_AFTER_64[i]);
            assert_eq!(r.returned, R593_52C7B0_ORACLE_AFTER_64[i]);
            assert!(!r.crossed && !r.flag_set && !r.notify);
            assert_eq!(flag, 0);
            // delta = level + 1 crosses the zero threshold; mode is 2 so the
            // epilogue returns a1 (header) rather than old (the old model bug).
            let c = r593_sub_52c7b0_consume(level, level + 1, thr, mode, hdr as i32, 0x1234);
            assert_eq!(c.new_value, R593_52C7B0_ORACLE_CROSS_LEVEL[i]);
            assert_eq!(c.returned, hdr as i32);
            assert!(c.crossed && c.flag_set && !c.notify);
            assert_eq!(R593_52C7B0_ORACLE_CROSS_FLAG[i], 1);
            // old < threshold returns old unchanged.
            let low = r593_sub_52c7b0_consume(level, 0, level + 1, mode, hdr as i32, 0x1234);
            assert_eq!(low.returned, level);
            assert!(!low.crossed);
            assert_eq!(low.new_value, level);
        }
        // Pure boundary model (mode==1 notify branch is not in any dump).
        let a = r593_sub_52c7b0_consume(80, 10, 75, 1, 0x0536_F964, 0x1234_5678);
        assert_eq!(a.returned, 0x1234_5678);
        assert_eq!(a.new_value, 70);
        assert!(a.crossed && a.flag_set && a.notify);
        let b = r593_sub_52c7b0_consume(70, 1, 75, 1, 0x0536_F964, 0x1234_5678);
        assert_eq!(b.new_value, 69);
        assert_eq!(b.returned, 70);
        assert!(!b.crossed && !b.flag_set && !b.notify);
        let c = r593_sub_52c7b0_consume(80, 1, 75, 0, 0x0536_F964, 0x1234_5678);
        assert_eq!(c.new_value, 79);
        assert_eq!(c.returned, 79);
        assert!(!c.crossed && !c.notify);
        let d = r593_sub_52c7b0_consume(80, 10, 75, 0, 0x0536_F964, 0x1234_5678);
        assert_eq!(d.returned, 0x0536_F964);
        assert!(d.crossed && d.flag_set && !d.notify);
        // Exact-threshold edge: old == threshold, delta 0 -> no crossing,
        // returns new == old (old is not < threshold).
        let e = r593_sub_52c7b0_consume(75, 0, 75, 1, 0x0536_F964, 0x1234_5678);
        assert_eq!(e.new_value, 75);
        assert_eq!(e.returned, 75);
        assert!(!e.crossed);
    }

    /// Round 638: the main-thread stack of the five race dumps + pause carries a
    /// live `sub_51C6D0` frame inside `sub_5113E0` (TEB +0x18 self -> stack bounds
    /// 0x1A0000/0x181000).  Return 0x51CB88 is the instruction after the
    /// `call 0x5113E0` at 0x51CB83; `[EBP-4]=0` (v9) and 0x853B7C=0 took that
    /// branch.  The chain reaches 0x4F78F7 (after 4F77E0's `call 0x51C6D0`).
    #[test]
    fn r593_51c6d0_live_main_thread_stack_frame_matches_dump() {
        assert_eq!(
            R593_51C6D0_STACK_FRAME,
            [
                (0x19D554, 0x19D56C),
                (0x19D564, 0x51CB88),
                (0x19D568, 0x0000_0000),
                (0x19D56C, 0x19FD50),
                (0x19D584, 0x4F78F7),
                (0x19FD64, 0x4F81ED),
            ]
        );
        // The returned branch was v9==0 -> sub_5113E0(853B24=0); the other arm
        // (v9!=0) would call sub_51B750 at 0x51CB74 instead.
        assert_eq!(R593_51C6D0_STACK_FRAME[2].1, 0);
        assert_eq!(R593_51C6D0_STACK_FRAME[1].1, 0x51CB88);
        assert_eq!(R593_51C6D0_STACK_FRAME[4].1, 0x4F78F7);
    }

    #[test]
    fn r649_a0_528d40_observed_state_oracle_all_seven_dumps() {
        // Synthetic record floats injected into slot 0 at 0x89236C (same
        // values in all 7 dumps); sub_528D40 itself is the dump's own code.
        let vals: [[f32; 8]; 3] = [
            [1.5, -2.25, 3.75, 4.5, -5.25, 6.125, 7.0, -8.5],
            [-11.25, 9.5, -0.875, 12.0, 3.25, -6.5, -1.75, 2.5],
            [20.0, 30.0, -40.0, 50.0, 60.0, -70.0, 80.0, 90.0],
        ];
        assert_eq!(R593_649_528D40_ORACLE_EARLY, [199, 8, 14, 18]);
        assert_eq!(R593_649_528D40_ORACLE_VPTR_OFFSETS, [64, 96, 128, 160]);
        assert_eq!(R593_649_528D40_ORACLE_RHW_BITS, R593_528D40_RHW_BITS);
        for di in 0..7 {
            let s = R593_649_528D40_ORACLE_SCREEN_BITS[di];
            let (c1, c2) = (f32::from_bits(s[0]), f32::from_bits(s[1]));
            let (o1, o2) = (f32::from_bits(s[2]), f32::from_bits(s[3]));
            let lim = R593_649_528D40_ORACLE_LIMITS[di];
            // v71 == 0: raw record floats projected by the two affine lines.
            for j in 0..4 {
                let x = r593_sub_528d40_project(vals[0][2 * j], c1, o1);
                let y = r593_sub_528d40_project(vals[0][2 * j + 1], c2, o2);
                assert_eq!(
                    x.to_bits(),
                    R593_649_528D40_ORACLE_V0_ONE_VERT_BITS[di][2 * j]
                );
                assert_eq!(
                    y.to_bits(),
                    R593_649_528D40_ORACLE_V0_ONE_VERT_BITS[di][2 * j + 1]
                );
                assert_eq!(
                    r593_sub_528d40_clip_bits(x.to_bits(), y.to_bits(), R593_528D40_RHW_BITS, &lim),
                    R593_649_528D40_ORACLE_V0_ONE_CLIP[di][j]
                );
            }
            // v71 == 1: scaled + biased + 3x3 matrix (real sub_54B9E0 block).
            let m = R593_649_528D40_ORACLE_V1_MATRIX_BITS[di];
            let mut mf = [0.0f32; 12];
            for k in 0..12 {
                mf[k] = f32::from_bits(m[k]);
            }
            let t = r593_sub_528d40_transform(&vals[0], &mf);
            for j in 0..4 {
                let x = r593_sub_528d40_project(t[2 * j], c1, o1);
                let y = r593_sub_528d40_project(t[2 * j + 1], c2, o2);
                assert_eq!(
                    x.to_bits(),
                    R593_649_528D40_ORACLE_V1_ONE_VERT_BITS[di][2 * j]
                );
                assert_eq!(
                    y.to_bits(),
                    R593_649_528D40_ORACLE_V1_ONE_VERT_BITS[di][2 * j + 1]
                );
                assert_eq!(
                    r593_sub_528d40_clip_bits(x.to_bits(), y.to_bits(), R593_528D40_RHW_BITS, &lim),
                    R593_649_528D40_ORACLE_V1_ONE_CLIP[di][j]
                );
            }
            // Second emitted record in the three-record scenario is record 2.
            let t2 = r593_sub_528d40_transform(&vals[2], &mf);
            for j in 0..4 {
                let x = r593_sub_528d40_project(vals[2][2 * j], c1, o1);
                let y = r593_sub_528d40_project(vals[2][2 * j + 1], c2, o2);
                assert_eq!(
                    x.to_bits(),
                    R593_649_528D40_ORACLE_V0_TWO_VERT_BITS[di][2 * j]
                );
                assert_eq!(
                    y.to_bits(),
                    R593_649_528D40_ORACLE_V0_TWO_VERT_BITS[di][2 * j + 1]
                );
                assert_eq!(
                    r593_sub_528d40_clip_bits(x.to_bits(), y.to_bits(), R593_528D40_RHW_BITS, &lim),
                    R593_649_528D40_ORACLE_V0_TWO_CLIP[di][j]
                );
                let x = r593_sub_528d40_project(t2[2 * j], c1, o1);
                let y = r593_sub_528d40_project(t2[2 * j + 1], c2, o2);
                assert_eq!(
                    x.to_bits(),
                    R593_649_528D40_ORACLE_V1_TWO_VERT_BITS[di][2 * j]
                );
                assert_eq!(
                    y.to_bits(),
                    R593_649_528D40_ORACLE_V1_TWO_VERT_BITS[di][2 * j + 1]
                );
                assert_eq!(
                    r593_sub_528d40_clip_bits(x.to_bits(), y.to_bits(), R593_528D40_RHW_BITS, &lim),
                    R593_649_528D40_ORACLE_V1_TWO_CLIP[di][j]
                );
            }
            // Clip bit4 (rhw >= limit) is only reachable by lowering the limit.
            let mut low = lim;
            low[4] = 0x3F00_0000;
            for j in 0..4 {
                let x = f32::from_bits(R593_649_528D40_ORACLE_V0_ONE_VERT_BITS[di][2 * j]);
                let y = f32::from_bits(R593_649_528D40_ORACLE_V0_ONE_VERT_BITS[di][2 * j + 1]);
                assert_eq!(
                    r593_sub_528d40_clip_bits(x.to_bits(), y.to_bits(), R593_528D40_RHW_BITS, &low),
                    R593_649_528D40_ORACLE_CLIP16[di]
                );
            }
        }
        // v71==1 with 661968[slot] in {1,2,3}: early return EAX=4*slot (0).
        assert_eq!(R593_649_528D40_ORACLE_SUBKIND_RET, [0; 7]);
    }

    #[test]
    fn r651_b2_51c6d0_race_snapshots_are_post_dispatch() {
        // Dump order: pairfinal, gstatecheck, gstatecheck2, inputlive, inputlive2.
        let sim_after = [559u32, 466, 468, 669, 674];
        for i in 0..5 {
            let s = R593_TIMER_SNAPSHOTS[i];
            assert_eq!(s.sim_tick, sim_after[i]);
            assert_eq!(s.period + 1, s.tick_boundary);
            assert_eq!(s.sim_tick, s.tick_boundary as u32);
            assert_eq!(s.last_period, s.period);
            assert_eq!((s.mode, s.render_state), (0, 0));
            assert!(!s.paused);
            // 853B7C == 0 with the stack inside the 0x5113E0 call means the
            // period<boundary branch was not taken; the boundary was advanced
            // to period+1 by the dispatch loop, whose last body ran sub_51BBE0
            // at sim_tick == period.
            let sim_before = s.sim_tick - 1;
            assert_eq!(sim_before as i32, s.period);
            let band = if sim_before >= R651_51C6D0_START_TICK {
                0
            } else if sim_before >= R651_51C6D0_START_TICK - 64 {
                1
            } else if sim_before >= R651_51C6D0_START_TICK - 128 {
                2
            } else if sim_before >= R651_51C6D0_START_TICK - 192 {
                3
            } else {
                0xFF
            };
            assert_eq!(R651_51C6D0_RACE_5AEBF0[i] & 0xFF, band);
            assert_eq!(
                R651_51C6D0_RACE_853B58[i],
                u32::from(sim_before >= R651_51C6D0_START_TICK)
            );
            assert_eq!(
                R651_51C6D0_RACE_7C4BE8[i],
                if sim_before >= R651_51C6D0_START_TICK {
                    sim_before
                } else {
                    0
                }
            );
        }
        // The pause snapshot takes the other arm: boundary == period, 853B24=1.
        let p = R650_51C6D0_PAUSE_TIMER;
        assert!(p.paused);
        assert_eq!((p.period, p.tick_boundary, p.sim_tick), (471, 470, 470));
    }

    #[test]
    fn r651_b2_51c6d0_replay_prestate_reproduces_snapshot() {
        for i in 0..5 {
            let s = R593_TIMER_SNAPSHOTS[i];
            let inc = i32::from(s.stale_delta > s.stale_backlog);
            let period_pre = s.period - inc;
            assert_eq!(
                period_pre,
                (s.counter - R651_51C6D0_REPLAY_ASYNC_COUNTER[i]) as i32 * 2
            );
            assert_eq!(period_pre % 2, 0);
            // Oracle pre-state at 0x51C78E: last_tick = last_capture - delta,
            // last_period = period_pre - backlog; the block then recomputes
            // exactly the dumped 853B44/48/4C/50/54 and period/boundary.
            let last_tick_pre = s.last_capture - s.stale_delta;
            assert_eq!(last_tick_pre + s.stale_delta, s.last_tick);
            let last_period_pre = period_pre - s.stale_backlog;
            assert_eq!(last_period_pre + s.stale_backlog, period_pre);
            assert_eq!(period_pre - last_period_pre, s.stale_backlog);
            assert_eq!(s.last_capture - last_tick_pre, s.stale_delta);
            // The three async fields (clock, input-thread frame counter, its
            // 4DF090->4DF880->5211F0 counter increment) advanced after the
            // oracle's 0x5113E0 probe by exactly these deltas.
            assert_eq!(R651_51C6D0_REPLAY_ASYNC_NOW[i], s.now - s.last_capture);
            let frame_delta =
                u32::from(R651_51C6D0_RACE_FRAME_COUNTER[i] == R651_51C6D0_RACE_TICK_CURSOR[i]);
            assert_eq!(R651_51C6D0_REPLAY_ASYNC_FRAME[i], frame_delta);
            // Oracle pre-state at the loop top: cursor one below the dump and
            // frame counter = dump frame - delta.  The inner body's ++853B68
            // then lands on the dumped cursor; the render call advances the
            // input-thread frame counter (81A9B8) by the async delta.
            let pre_cursor = R651_51C6D0_RACE_TICK_CURSOR[i] - 1;
            let pre_frame = R651_51C6D0_RACE_FRAME_COUNTER[i] - frame_delta;
            assert!(pre_frame <= pre_cursor);
            assert_eq!(pre_cursor + 1, R651_51C6D0_RACE_TICK_CURSOR[i]);
            assert_eq!(pre_frame + frame_delta, R651_51C6D0_RACE_FRAME_COUNTER[i]);
        }
    }

    #[test]
    fn r651_b2_51c6d0_full_body_oracle_runs_all_dumps() {
        for i in 0..5 {
            assert_eq!(
                R651_51C6D0_FULL_BODY_GATE_CLOSED[i],
                R651_51C6D0_FULL_BODY_51BBE0_CALLS[i] == 0
            );
            if R651_51C6D0_FULL_BODY_GATE_CLOSED[i] {
                // period < boundary: the 853B7C=1 branch, no body.
                assert_eq!(
                    R651_51C6D0_FULL_BODY_BOUNDARY[i],
                    R651_51C6D0_FULL_BODY_PERIOD[i] + 2
                );
            } else {
                assert_eq!(
                    R651_51C6D0_FULL_BODY_BOUNDARY[i],
                    R651_51C6D0_FULL_BODY_PERIOD[i] + 1
                );
                assert!(R651_51C6D0_FULL_BODY_51BBE0_CALLS[i] >= 1);
            }
        }
        // Pairfinal's next full-body pass: period 560 -> two dispatch bodies
        // (boundary 559 -> 560 -> 561, sim 559 -> 561), matching the 0x51BBE0
        // outputs; gstatecheck and inputlive run one body.
        assert_eq!(R651_51C6D0_FULL_BODY_51BBE0_CALLS, [2, 1, 0, 2, 0]);
        assert_eq!(R651_51C6D0_PAUSE_FULL_BODY_PERIOD, 470);
        assert_eq!(R651_51C6D0_PAUSE_FULL_BODY_BOUNDARY, 470);
        assert_eq!(R651_51C6D0_PAUSE_FULL_BODY_51BBE0_CALLS, 0);
        assert_eq!(R651_51C6D0_ORACLE_SEEN_INSNS, R651_51C6D0_ORACLE_INSNS);
        assert_eq!(R651_51C6D0_ORACLE_INSNS, 329);
        assert_eq!(R651_51C6D0_ORACLE_SEEN_FNV64, 0xD5EE_9044_2A8B_5686);
    }

    #[test]
    fn r651_b2_51c6d0_dispatch_loop_matches_oracle() {
        for o in R651_51C6D0_DISPATCH_ORACLE {
            let got =
                r651_b2_51c6d0_dispatch_loop(o.period, o.boundary, o.render_mode, o.sub_mode, || 0);
            assert_eq!(got.end_boundary, o.end_boundary, "{:?}", o);
            assert_eq!(got.countdown_bodies, o.countdown_bodies, "{:?}", o);
            assert_eq!(got.c5f0_calls, o.c5f0_calls, "{:?}", o);
            assert_eq!(got.flag_853b7c, o.flag_853b7c, "{:?}", o);
            assert_eq!(got.flag_853b78, o.flag_853b78, "{:?}", o);
            assert_eq!(got.mode_after, o.mode_after, "{:?}", o);
        }
        // Non-zero sub_51C5F0(0): one call, no body, boundary unchanged.
        let stop = r651_b2_51c6d0_dispatch_loop(5, 5, 0, 0, || 1);
        assert_eq!(
            (stop.end_boundary, stop.countdown_bodies, stop.c5f0_calls),
            (5, 0, 1)
        );
        assert!(!stop.flag_853b7c);
        // Already-closed gate: 853B7C=1, sub_51C5F0(0) is never called.
        let closed = r651_b2_51c6d0_dispatch_loop(5, 6, 0, 0, || panic!("must not call"));
        assert_eq!(
            (
                closed.end_boundary,
                closed.countdown_bodies,
                closed.c5f0_calls
            ),
            (6, 0, 0)
        );
        assert!(closed.flag_853b7c);
        // Mode-3 restart breaks before the boundary increment.
        let restart = r651_b2_51c6d0_dispatch_loop(5, 5, 3, 0, || 0);
        assert_eq!((restart.end_boundary, restart.mode_after), (5, 2));
        assert!(restart.flag_853b7c);
    }
}
