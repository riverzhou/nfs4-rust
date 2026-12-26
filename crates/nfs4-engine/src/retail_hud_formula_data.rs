#![allow(dead_code)] // generated retail evidence data; kept for cross-reference/alignment
//! Round386: executable formulas for seven HUD-range journal draws whose
//! builders were recovered offline (Round385):
//!   * 4D4490 -> main draws 7158..7160 (three rect3 tachometer atlas quads)
//!   * 4D4C00 -> main draws 7161..7162 (two-pass rect3 needle triangles)
//!   * 4D5B60 -> mirror-tail draws 7392..7393 (two 16-vertex bezel meshes)
//! The generated raw vertex/index words are bit-identical to the validated
//! journal snapshot rows; the engine uses these in place of those rows while
//! all other HUD rows stay on the snapshot path.

const Z: u32 = 0x3780_0080;
const RHW: u32 = 0x3f7f_ff00;
const WHITE: u32 = 0xffff_ffff;

pub struct FormulaDraw {
    pub vertices: Vec<[u32; 8]>,
    pub indices: Vec<u32>,
}

fn raw(x: f32, y: f32, color: u32, u: u32, v: u32) -> [u32; 8] {
    [x.to_bits(), y.to_bits(), Z, RHW, color, 0, u, v]
}

fn quad(x0: f32, y0: f32, x1: f32, y1: f32, color: u32, uv: &[(u32, u32); 4]) -> Vec<[u32; 8]> {
    vec![
        raw(x0, y0, color, uv[0].0, uv[0].1),
        raw(x1, y0, color, uv[1].0, uv[1].1),
        raw(x1, y1, color, uv[2].0, uv[2].1),
        raw(x0, y1, color, uv[3].0, uv[3].1),
    ]
}

const QUAD_UV_7158: [(u32, u32); 4] = [
    (0x3f30_0000, 0x3b80_0000),
    (0x3f80_0000, 0x3b80_0000),
    (0x3f80_0000, 0x3e90_0000),
    (0x3f30_0000, 0x3e90_0000),
];
const QUAD_UV_7159: [(u32, u32); 4] = [
    (0x3f24_0000, 0x3b80_0000),
    (0x3f2d_0000, 0x3b80_0000),
    (0x3f2d_0000, 0x3d98_0000),
    (0x3f24_0000, 0x3d98_0000),
];
const QUAD_UV_7160: [(u32, u32); 4] = [
    (0x3f2d_0000, 0x3b80_0000),
    (0x3f24_0000, 0x3b80_0000),
    (0x3f24_0000, 0x3d98_0000),
    (0x3f2d_0000, 0x3d98_0000),
];

/// `sub_4D4490` reads rect index3 [y0,x0,y1,x1] through `sub_4CEED0`.
fn sub_4d4490_quads() -> Vec<[u32; 8]> {
    let (y0, x0, y1, x1) = (1435.0f32, 3480.0f32, 1755.0f32, 3839.0f32);
    let mut out = quad(x0, y0, x1, y1, WHITE, &QUAD_UV_7158);
    // 4D4490: v19=x0+4.5*57, v20=y0+4.5*66, v21=4.5*10, v22=4.5*18.
    let (cx0, cy0) = (x0 + 4.5f32 * 57.0, y0 + 4.5f32 * 66.0);
    let (w, h) = (4.5f32 * 10.0, 4.5f32 * 18.0);
    let cx1 = cx0 + w;
    out.extend(quad(cx0, cy0, cx1, cy0 + h, WHITE, &QUAD_UV_7159));
    // Third call reuses the second quad's inner edge and 2*w for the far edge.
    let far = w * 2.0 + cx0;
    out.extend(quad(cx1, cy0, far, cy0 + h, WHITE, &QUAD_UV_7160));
    out
}

/// `sub_4D4C00`: rect3 tachometer needle, two passes.  a2=1030.0 is the exact
/// numeric gauge input recovered from the journal vertices.
fn sub_4d4c00_needles(a2: f32) -> Vec<[u32; 8]> {
    let a = [1435.0f32, 3480.0f32, 1755.0f32, 3839.0f32];
    let v11 = (a[3] - a[1]) * 0.012345679104328156f32;
    let v12 = (a[3] - a[1]) * 0.5f32 + a[1];
    let v13 = 0.5f32 * (a[2] - a[0]) + a[0];
    let v8 = a2 * 8.547008474124596e-5f32 + 0.3499999940395355f32;
    let v2 = v8 * 6.2831854820251465f32;
    // x87 computed trig and stored f32; use the same double-rounded libm path.
    let c = (v2 as f64).cos() as f32;
    let s = (v2 as f64).sin() as f32;
    let tip_x = v11 * 1.25f32 * 27.0f32 * c + v12;
    let tip_y = v11 * 1.25f32 * 27.0f32 * s + v13;
    let ratio = c / s;
    let v10 = ((ratio * ratio + 1.0f32) as f64).sqrt() as f32;
    let v5 = v11 * 4.0f32 * 0.5f32 / v10;
    let v7 = 4.0f32 * v11 * 0.5f32 / v10 * (-ratio);
    let bx1 = v12 + v5 - c * 27.0f32 * 0.5f32;
    let by1 = v13 + v7 - s * 27.0f32 * 0.5f32;
    let bx2 = v12 - v5 - c * 13.5f32;
    let by2 = v13 - v7 - s * 13.5f32;
    let base = [(tip_x, tip_y), (bx1, by1), (bx2, by2)];
    let mut out = Vec::with_capacity(6);
    // First pass: dark fill with every y biased by -1.0.
    for &(x, y) in &base {
        out.push(raw(x, y + (-1.0f32), 0xff20_2020, 0, 0));
    }
    // Second pass: red overlay, stored y values +1.0 from the first pass.
    for &(x, y) in &base {
        let darkened = y + (-1.0f32);
        out.push(raw(x, darkened + 1.0f32, 0xffff_0000, 0, 0));
    }
    out
}

/// `sub_4D3A70`: BigSpeedometer needle for rect index2 at countdown speed=0.
/// Same two-pass dark(y-1)/red(base) structure as the tachometer needle, but
/// different rect (row175/176 journal7164/7165) and constants.
fn sub_4d3a70_speedo_needles(a2: f32) -> Vec<[u32; 8]> {
    let a = [1755.0f32, 3381.0f32, 2151.0f32, 3827.0f32];
    let v11 = (a[3] - a[1]) * 0.009999999776482582f32;
    let v12 = (a[3] - a[1]) * 0.5f32 + a[1];
    let v13 = (a[2] - a[0]) * 0.550000011920929f32 + a[0];
    let v8 = a2 * 0.006391142960637808f32 + 0.3499999940395355f32;
    let v2 = v8 * 6.2831854820251465f32;
    let c = (v2 as f64).cos() as f32;
    let s = (v2 as f64).sin() as f32;
    let k = 1.25f32 * 33.33333206176758f32;
    let tip_x = v11 * k * c + v12;
    let tip_y = v11 * k * s + v13;
    let ratio = c / s;
    let v10 = ((ratio * ratio + 1.0f32) as f64).sqrt() as f32;
    let v5 = v11 * 4.0f32 * 0.5f32 / v10;
    let v7 = 4.0f32 * v11 * 0.5f32 / v10 * (-ratio);
    let bx1 = v12 + v5 - c * 33.33333206176758f32 * 0.5f32;
    let by1 = v13 + v7 - s * 33.33333206176758f32 * 0.5f32;
    let bx2 = v12 - v5 - c * 33.33333206176758f32 * 0.5f32;
    let by2 = v13 - v7 - s * 33.33333206176758f32 * 0.5f32;
    let base = [(tip_x, tip_y), (bx1, by1), (bx2, by2)];
    let mut out = Vec::with_capacity(6);
    for &(x, y) in &base {
        out.push(raw(x, y + (-1.0f32), 0xff20_2020, 0, 0));
    }
    for &(x, y) in &base {
        let darkened = y + (-1.0f32);
        out.push(raw(x, darkened + 1.0f32, 0xffff_0000, 0, 0));
    }
    out
}

/// Round729: HUD rows 175 (dark shadow half) / 176 (red half) from the live
/// speed input `a2` of `sub_4D3A70` (0x4D3A70); `sub_4D3950` derives it as
/// `min(|racer+0x43C|, limit)`.  The journal snapshot hard-codes a2 = 0.
pub fn speedometer_needle_row_draw(row: usize, speed: f32) -> Option<FormulaDraw> {
    let n = sub_4d3a70_speedo_needles(speed);
    let (vertices, nv) = match row {
        175 => (n[0..3].to_vec(), 3),
        176 => (n[3..6].to_vec(), 3),
        _ => return None,
    };
    Some(FormulaDraw {
        indices: indices(nv),
        vertices,
    })
}

/// Round669: heading-up minimap rotation for the R505/journal1455 state.
/// `sub_4DC790` sums the vroad node forward (x,z) over 12 samples from the
/// racer's node `+0xF8` forwards (node..node+11) and 12 from it backwards
/// (node..node−11, node counted twice), feeds the sum through `sub_547250`
/// (atan2 / 2π turn) and stores `cos/sin(v*2π)` in `flt_81A574/570`.
/// Node 1065's sum gives 124.398573°, i.e. the two constants below.
const MAP_HEADING_COS: f32 = -0.5649464726448059;
const MAP_HEADING_SIN: f32 = 0.8251276016235352;
/// Round669: `sub_4DBA60` / `sub_4DC790` take the **no-rotation** branch
/// (`v9=v10, v6=v11`) for minimap modes 1 and 3.
const MAP_NORTH_UP_COS: f32 = 1.0;
const MAP_NORTH_UP_SIN: f32 = 0.0;

/// Round669: retail minimap view mode = the HUD slot record's dword +19
/// (`sub_4CEE80(0)+0x4C`), written from `sub_4DDF90`'s `a3` by the
/// `sub_4DE2C0` 0..3 cycle: 0 = small heading-up, 1 = small north-up,
/// 2 = large heading-up, 3 = large north-up.  Modes 1/3 skip the node-heading
/// rotation in `sub_4DBA60`/`sub_4DC790`; modes 2/3 also make `sub_4DDF90`
/// use the full-screen map rect (`a3 > 1`).  The run8 tick451 v4 geometry is
/// exactly the mode-1 (small north-up) picture: same panel rect as R505,
/// route/marker centers unrotated.
pub fn minimap_north_up(mode: u32) -> bool {
    mode == 1 || mode == 3
}

/// `sub_4DBA60`: project the eight gstate_frame1435 racer X/Z positions to
/// slot217 marker centers.  The original x87 keeps each multiply/add chain in
/// extended precision and rounds to f32 at the C float assignment; reproducing
/// that gives all 8 journal centers bit-exact.
#[cfg(test)]
fn sub_4dba60_centers() -> [(f32, f32); 8] {
    sub_4dba60_centers_rot(MAP_HEADING_COS, MAP_HEADING_SIN)
}

/// Round669: parameterised `sub_4DBA60` (cos/sin from `sub_4DC790`).  Pass
/// (1, 0) for the north-up modes 1/3, where the binary does not multiply by
/// the heading at all.
fn sub_4dba60_centers_rot(map_cos: f32, map_sin: f32) -> [(f32, f32); 8] {
    const POS_XZ: [(f32, f32); 8] = [
        (-80.8839340209961, 65.01934814453125),
        (-72.70643615722656, 52.90006637573242),
        (-58.66509246826172, 48.83525466918945),
        (-50.489540100097656, 36.68711471557617),
        (-36.42906188964844, 32.538604736328125),
        (-28.448976516723633, 20.188810348510742),
        (-14.444673538208008, 15.677414894104004),
        (-6.24752140045166, 2.569878339767456),
    ];
    sub_4dba60_centers_xz_rot(&POS_XZ, map_cos, map_sin)
}

/// Round729: `sub_4DBA60` with the racer X/Z positions from the captured
/// state (`racer+0x08`) instead of the hard-coded tick451 grid.  Same
/// x87-extended f32 formula; tick640's captured positions reproduce the RDC
/// marker quad (event 1118) centres exactly.
fn sub_4dba60_centers_xz_rot(
    pos_xz: &[(f32, f32); 8],
    map_cos: f32,
    map_sin: f32,
) -> [(f32, f32); 8] {
    const C: f32 = 0.0010824409546330571;
    const P: f32 = 722.8870849609375;
    const Z: f32 = 104.0914306640625;
    let (a, b) = (map_cos, map_sin);
    let mut out = [(0.0f32, 0.0f32); 8];
    for (i, &(x, z)) in pos_xz.iter().enumerate() {
        // Values below are exact f32, so promoting to f64 models the x87
        // extended intermediates; each cast is one C `float` assignment.
        let v10 = (((x as f64) + P as f64) * C as f64) as f32;
        let v11 = (C as f64 * ((z as f64) + Z as f64)) as f32;
        let v9 = ((v10 as f64) * a as f64 - (v11 as f64) * b as f64) as f32;
        let v6 = (a as f64 * (v11 as f64) + b as f64 * (v10 as f64)) as f32;
        // dword_7C4CF4=0 -> v8=1; index0 layout constants for all markers.
        let cx = (193.5f64 * v9 as f64 + 198.0f64) as f32;
        let cy = (301.5f64 - 193.5f64 * v6 as f64) as f32;
        out[i] = (cx, cy);
    }
    out
}

/// `sub_4DBB70` / `sub_4D12C0`: slot217 markers in journal draw order
/// 7147..7154.  Racer1..7 come first, racer0 last; quad order is
/// UL,UR,LR,LL with static UVs.
///
/// Round 665: the two quad sizes are not constants.  `sub_4DDF90` computes
/// `flt_81A5F8 = flt_81A5FC = W*10/640` and `flt_81A5E8 = flt_81A5EC =
/// W*14/640` from `dword_853A98` (W), and `sub_4DC000`/`sub_4DC790` pass
/// those to `sub_4DBB70`.  The journal1455/pairfinal W=3840 reproduces
/// 60/84 exactly.
///
/// Round 685: the tick451 v4 oracle's 45/63 is **not** a second game-side
/// width.  The game still passes 84/60; the retail THRASH driver's
/// `sub_10039380` (0x10039380) shrinks a 32x32-texture quad drawn through
/// `sub_4D12C0`'s `_THRASH_drawquad@16` call (return address 0x4D155F) around
/// its centre by `*a6 = v72 / v73 = (H/480) / (W/640)` when its centre lies
/// in the live `sub_10038820` grid rectangle.  At 3840x2160 that is
/// `(2160/480)/(3840/640) = 4.5/6.0 = 0.75` on **both** axes, centre fixed:
/// 84 -> 63 and 60 -> 45.  This is what `marker_driver_scale` models.
#[cfg(test)]
fn sub_4dbb70_markers(hud_canvas_width: f32) -> Vec<Vec<[u32; 8]>> {
    sub_4dbb70_markers_rot(
        hud_canvas_width,
        MAP_HEADING_COS,
        MAP_HEADING_SIN,
        1.0,
        None,
    )
}

/// Round 685: `sub_10039380`'s marker shrink factor for the retail THRASH
/// driver.  `sub_10028B40` stores `v72 = H/480` (+0x38) and `W` (+0x18);
/// `sub_10039380` divides `v73 = W/640` into it: `v72 / v73`.  The 0x10039c6a
/// `movsd xmm0,[var_10]` / 0x10039c70 `divsd xmm0,[var_8]` is the factor and
/// 0x1003ba15..0x1003ba48 is the per-vertex `(x-cx)*scale+cx`, `(y-cy)*scale+cy`
/// loop in `sub_1003B640` (caller `a6 == 0x4D155F`).
///
/// At the physical W=dword_853A98=3840, H=2160 this is 0.75; the same
/// `sub_4DDF90`-computed size (84/60) then becomes the v4 oracle's 63/45.
/// (A caller that passes the older "4:3 logical width" 2880 gets 1.0, which
/// is numerically the same final size — 45/63 — but the memory-backed value
/// is W=3840, not 2880.)
pub fn marker_driver_scale(hud_canvas_width: f32) -> f32 {
    if hud_canvas_width <= 0.0 {
        return 1.0;
    }
    (HUD_CANVAS_HEIGHT * 4.0) / (3.0 * hud_canvas_width)
}

/// Round669: slot217 markers with the minimap view rotation.  North-up
/// modes pass (1, 0), which reproduces the run8 v4 marker centers exactly.
fn sub_4dbb70_markers_rot(
    hud_canvas_width: f32,
    map_cos: f32,
    map_sin: f32,
    marker_driver_scale: f32,
    positions: Option<&[(f32, f32); 8]>,
) -> Vec<Vec<[u32; 8]>> {
    let centers = match positions {
        Some(p) => sub_4dba60_centers_xz_rot(p, map_cos, map_sin),
        None => sub_4dba60_centers_rot(map_cos, map_sin),
    };
    let colors = [
        0xfff1_fbffu32,
        0xffee_fbff,
        0xffff_0c00,
        0xffff_d101,
        0xff18_1818,
        0xffe9_f3ff,
        0xff4c_57ff,
        0xffff_d100,
    ];
    let racer_order = [1usize, 2, 3, 4, 5, 6, 7, 0];
    let uv = [
        (0x3c80_0000, 0x3c80_0000),
        (0x3f7c_0000, 0x3c80_0000),
        (0x3f7c_0000, 0x3f7c_0000),
        (0x3c80_0000, 0x3f7c_0000),
    ];
    racer_order
        .iter()
        .map(|&r| {
            let (cx, cy) = centers[r];
            // `(float)((double)W * 14 * flt_599CCF)` in sub_4DDF90; the
            // intermediate is double, the store is f32.
            let k = if r == 0 { 14.0f64 } else { 10.0f64 };
            let size = ((hud_canvas_width as f64 * k * (1.0f32 / 640.0f32) as f64)
                * marker_driver_scale as f64) as f32;
            let (w, h) = (size, size);
            let x0 = cx - w * 0.5f32;
            let y0 = cy - h * 0.5f32;
            let x1 = w * 0.5f32 + cx;
            let y1 = 0.5f32 * h + cy;
            let color = colors[r];
            vec![
                raw(x0, y0, color, uv[0].0, uv[0].1),
                raw(x1, y0, color, uv[1].0, uv[1].1),
                raw(x1, y1, color, uv[2].0, uv[2].1),
                raw(x0, y1, color, uv[3].0, uv[3].1),
            ]
        })
        .collect()
}

const BEZEL_UV_A: [(u32, u32); 16] = [
    (0x3f07_0000, 0x3f01_0000),
    (0x3f0b_0000, 0x3f01_0000),
    (0x3f0b_0000, 0x3f05_0000),
    (0x3f07_0000, 0x3f05_0000),
    (0x3f0b_0000, 0x3f01_0000),
    (0x3f07_0000, 0x3f01_0000),
    (0x3f07_0000, 0x3f05_0000),
    (0x3f0b_0000, 0x3f05_0000),
    (0x3f0b_0000, 0x3f05_0000),
    (0x3f07_0000, 0x3f05_0000),
    (0x3f07_0000, 0x3f01_0000),
    (0x3f0b_0000, 0x3f01_0000),
    (0x3f07_0000, 0x3f05_0000),
    (0x3f0b_0000, 0x3f05_0000),
    (0x3f0b_0000, 0x3f01_0000),
    (0x3f07_0000, 0x3f01_0000),
];
const BEZEL_UV_B: [(u32, u32); 16] = [
    (0x3f0b_0000, 0x3f01_0000),
    (0x3f0b_0000, 0x3f01_0000),
    (0x3f0b_0000, 0x3f05_0000),
    (0x3f0b_0000, 0x3f05_0000),
    (0x3f0b_0000, 0x3f05_0000),
    (0x3f0b_0000, 0x3f05_0000),
    (0x3f0b_0000, 0x3f01_0000),
    (0x3f0b_0000, 0x3f01_0000),
    (0x3f07_0000, 0x3f04_0000),
    (0x3f0b_0000, 0x3f04_0000),
    (0x3f0b_0000, 0x3f04_0000),
    (0x3f07_0000, 0x3f04_0000),
    (0x3f0b_0000, 0x3f04_0000),
    (0x3f07_0000, 0x3f04_0000),
    (0x3f07_0000, 0x3f04_0000),
    (0x3f0b_0000, 0x3f04_0000),
];

fn bezel_mesh(points: &[(f32, f32); 16], uv: &[(u32, u32); 16]) -> Vec<[u32; 8]> {
    points
        .iter()
        .zip(uv.iter())
        .map(|(&(x, y), &(u, v))| raw(x, y, WHITE, u, v))
        .collect()
}

/// `sub_4D5B60`: rect index4 = [14,1380,310,2244], two 16-vertex bezel meshes.
fn sub_4d5b60_bezels() -> (Vec<[u32; 8]>, Vec<[u32; 8]>) {
    // v10=3840*0.0078125, v11=2160*0.0062500000931322575. The original
    // float-to-int stores round to nearest even (928.5 -> 928, 327.5000004 -> 328).
    let v10 = 3840.0f64 * f32::from_bits(0x3c00_0000) as f64; // 0.0078125
    let v11 = 2160.0f64 * f32::from_bits(0x3bcc_cccd) as f64; // 0.0062500000931322575
    let v6 = (1380.0f64 - v10).round_ties_even() as i32;
    let v7 = (14.0f64 - v11).round_ties_even() as i32;
    let v8 = (2244.0f64 - 1380.0 + v10 * 2.0 + 4.5f64).round_ties_even() as i32;
    let v9 = (310.0f64 - 14.0 + v11 * 2.0 + 4.5f64).round_ties_even() as i32;
    let l0 = v6 as f32;
    let l1 = l0 + v10 as f32; // v6+v10
    let r1 = (v8 + v6) as f32 - v10 as f32; // v8+v6-v10
    let r0 = (v8 + v6) as f32;
    let t0 = v7 as f32;
    let t1 = t0 + v11 as f32;
    let b1 = (v9 + v7) as f32 - v11 as f32;
    let b0 = (v9 + v7) as f32;
    // Exact assignment order from sub_4D5B60's two 16-vertex global arrays.
    let a = [
        (l0, t0),
        (l1, t0),
        (l1, t1),
        (l0, t1),
        (r1, t0),
        (r0, t0),
        (r0, t1),
        (r1, t1),
        (r1, b1),
        (r0, b1),
        (r0, b0),
        (r1, b0),
        (l0, b1),
        (l1, b1),
        (l1, b0),
        (l0, b0),
    ];
    let b = [
        (l1, t0),
        (r1, t0),
        (r1, t1),
        (l1, t1),
        (l1, b1),
        (r1, b1),
        (r1, b0),
        (l1, b0),
        (l0, t1),
        (l1, t1),
        (l1, b1),
        (l0, b1),
        (r1, t1),
        (r0, t1),
        (r0, b1),
        (r1, b1),
    ];
    (bezel_mesh(&a, &BEZEL_UV_A), bezel_mesh(&b, &BEZEL_UV_B))
}

/// `sub_4D2960`: four 16-vertex panels (journal6989,7155,7166,7177).
/// q0 is the interior tinted by `color`; q1..q3 are three static-colour border
/// strips. UVs are all zero, and only x/y (plus q0's colour) are written.
fn sub_4d2960_panel(a1: f32, a2: f32, a3: f32, a4: f32, color: u32, tall: bool) -> Vec<[u32; 8]> {
    let (v8, v9, v11) = (27.0f32, 27.0f32, 27.0f32);
    let v10 = if tall { 72.0f32 } else { 27.0f32 };
    let border = 0xff10_0020;
    let points = [
        // q0 interior
        (a1, a2 + v10),
        (a1 + a3, a2 + v10),
        (a1 + a3, a2 + a4 - v11),
        (a1, a2 + a4 - v11),
        // q1 top strip
        (a1 + v8, a2),
        (a1 + a3 - v8, a2),
        (a1 + a3 - v8, a2 + v9),
        (a1 + v8, a2 + v9),
        // q2 middle strip
        (a1, a2 + v9),
        (a1 + a3, a2 + v9),
        (a1 + a3, a2 + v10),
        (a1, a2 + v10),
        // q3 bottom strip
        (a1 + v8, a2 + a4 - v11),
        (a1 + a3 - v8, a2 + a4 - v11),
        (a1 + a3 - v8, a2 + a4),
        (a1 + v8, a2 + a4),
    ];
    points
        .iter()
        .enumerate()
        .map(|(i, &(x, y))| raw(x, y, if i < 4 { color } else { border }, 0, 0))
        .collect()
}

const PANEL_ATLAS_UV_SECOND: [(u32, u32); 16] = [
    (0x3efc_0000, 0x3f07_0000),
    (0x3f03_0000, 0x3f07_0000),
    (0x3f03_0000, 0x3f02_0000),
    (0x3efc_0000, 0x3f02_0000),
    (0x3f03_0000, 0x3f07_0000),
    (0x3efc_0000, 0x3f07_0000),
    (0x3efc_0000, 0x3f02_0000),
    (0x3f03_0000, 0x3f02_0000),
    (0x3f03_0000, 0x3f02_0000),
    (0x3efc_0000, 0x3f02_0000),
    (0x3efc_0000, 0x3f07_0000),
    (0x3f03_0000, 0x3f07_0000),
    (0x3efc_0000, 0x3f02_0000),
    (0x3f03_0000, 0x3f02_0000),
    (0x3f03_0000, 0x3f07_0000),
    (0x3efc_0000, 0x3f07_0000),
];
const PANEL_ATLAS_UV_THIRD: [(u32, u32); 16] = [
    (0x3f03_0000, 0x3f07_0000),
    (0x3f03_0000, 0x3f07_0000),
    (0x3f03_0000, 0x3f02_0000),
    (0x3f03_0000, 0x3f02_0000),
    (0x3f03_0000, 0x3f03_0000),
    (0x3f03_0000, 0x3f03_0000),
    (0x3f03_0000, 0x3f07_0000),
    (0x3f03_0000, 0x3f07_0000),
    (0x3efc_0000, 0x3f09_0000),
    (0x3f03_0000, 0x3f09_0000),
    (0x3f03_0000, 0x3f09_0000),
    (0x3efc_0000, 0x3f09_0000),
    (0x3f02_0000, 0x3f09_0000),
    (0x3efc_0000, 0x3f09_0000),
    (0x3efc_0000, 0x3f09_0000),
    (0x3f02_0000, 0x3f09_0000),
];

/// `sub_4D2960` second (0x5BA854, corner caps) and third (0x5BAA54,
/// reordered/interior ring) 16-vertex atlas meshes. Both use the same panel
/// inputs as `sub_4d2960_panel`, white vertices and static UV tables.
fn sub_4d2960_atlas_blocks(a1: f32, a2: f32, a3: f32, a4: f32) -> (Vec<[u32; 8]>, Vec<[u32; 8]>) {
    let (v8, v9) = (27.0f32, 27.0f32);
    let points = [
        (a1, a2),
        (a1 + v8, a2),
        (a1 + v8, a2 + v9),
        (a1, a2 + v9),
        (a1 + a3 - v8, a2),
        (a1 + a3, a2),
        (a1 + a3, a2 + v9),
        (a1 + a3 - v8, a2 + v9),
        (a1 + a3 - v8, a2 + a4 - v9),
        (a1 + a3, a2 + a4 - v9),
        (a1 + a3, a2 + a4),
        (a1 + a3 - v8, a2 + a4),
        (a1, a2 + a4 - v9),
        (a1 + v8, a2 + a4 - v9),
        (a1 + v8, a2 + a4),
        (a1, a2 + a4),
    ];
    let second: Vec<[u32; 8]> = points
        .iter()
        .zip(PANEL_ATLAS_UV_SECOND.iter())
        .map(|(&(x, y), &(u, v))| raw(x, y, WHITE, u, v))
        .collect();
    // 0x5BAA54 third block copies second-block vertices in this exact order:
    // v1,v4,v7,v2, v13,v8,v11,v14, v3,v2,v13,v12, v7,v6,v9,v8.
    let order = [1usize, 4, 7, 2, 13, 8, 11, 14, 3, 2, 13, 12, 7, 6, 9, 8];
    let third: Vec<[u32; 8]> = order
        .iter()
        .zip(PANEL_ATLAS_UV_THIRD.iter())
        .map(|(&i, &(u, v))| {
            let mut g = second[i];
            g[6] = u;
            g[7] = v;
            g
        })
        .collect();
    (second, third)
}

/// `sub_4D3950`: BigSpeedometer background quad (journal7163, rect index2).
fn sub_4d3950_speedo_bg() -> Vec<[u32; 8]> {
    let (y0, x0, y1, x1) = (1755.0f32, 3381.0f32, 2151.0f32, 3827.0f32);
    quad(
        x0,
        y0,
        x1,
        y1,
        WHITE,
        &[
            (0x3f1d_0000, 0x3e92_0000),
            (0x3f80_0000, 0x3e92_0000),
            (0x3f80_0000, 0x3f21_0000),
            (0x3f1d_0000, 0x3f21_0000),
        ],
    )
}

/// `sub_4D6080`: four rows of damage-meter outline/fill quads (journal
/// 7169..7176). Initial damage fill is zero width; UVs are static .data.
fn sub_4d6080_damage_bars() -> Vec<Vec<[u32; 8]>> {
    let (u0, u1) = (0x3f13_0000u32, 0x3f1a_0000u32);
    let (v0, v1) = (0x3f65_0000u32, 0x3f68_0000u32);
    let uv = [(u0, v0), (u1, v0), (u1, v1), (u0, v1)];
    let mut out = Vec::new();
    for row in 0..4i32 {
        let x = 3309.0f32;
        let y = 69.75f32 + 74.25f32 * row as f32;
        let w = 495.0f32;
        let h = 18.0f32;
        out.push(quad(x, y, x + w, y + h, 0xff00_00ff, &uv));
        let fill = vec![
            raw(x, y, 0xffff_8010, uv[0].0, uv[0].1),
            raw(x, y, 0xffff_0000, uv[1].0, uv[1].1),
            raw(x, y + h, 0xffff_0000, uv[2].0, uv[2].1),
            raw(x, y + h, 0xffff_8010, uv[3].0, uv[3].1),
        ];
        out.push(fill);
    }
    out
}

/// Start-light HUD tail formulas: journal draws 7394..7403.
/// Coordinates stay in journal HUD-fit-local pixels; the caller adds the
/// overlay-layer origin/scale just like the previous hand-built arrays.
fn sub_4d09b0_background() -> Vec<[u32; 8]> {
    let (x0, y0) = (4.5f32 * 224.0, 4.5f32 * 144.0);
    let (x1, y1) = (4.5f32 * (192.0f32 + 224.0), 4.5f32 * (48.0f32 + 144.0));
    vec![
        raw(x0, y0, 0xff00_0000, 0, 0),
        raw(x1, y0, 0xff00_0000, 0, 0),
        raw(x1, y1, 0xff00_0000, 0, 0),
        raw(x0, y1, 0xff00_0000, 0, 0),
    ]
}

/// `sub_4D0D20`: one start-light column, 6 source vertices reordered by
/// `[0,1,2,3,1,4,5,2]` into an 8-vertex mesh. `tint=False` is the white layer
/// (7395/7397/7399/7401), `tint=True` the colour layer (7396/7398/7400/7402).
fn sub_4d0d20_light(column: usize, tint: bool) -> Vec<[u32; 8]> {
    let x0 = 4.5f32 * (224.0f32 + 48.0f32 * column as f32);
    let y0 = 4.5f32 * 144.0f32;
    let w = 4.5f32 * 48.0f32 * 0.5f32;
    let h = 4.5f32 * 48.0f32;
    let src_xy = [
        (x0, y0),
        (x0 + w, y0),
        (x0 + w, y0 + h),
        (x0, y0 + h),
        (x0 + w + w, y0),
        (x0 + w + w, y0 + h),
    ];
    let (u, v, color) = if !tint {
        (
            [0u32, 0x3df0_0000, 0x3df0_0000, 0, 0, 0],
            [
                0x3f34_0000u32,
                0x3f34_0000,
                0x3f73_0000,
                0x3f73_0000,
                0x3f34_0000,
                0x3f73_0000,
            ],
            WHITE,
        )
    } else {
        (
            [
                0x3e04_0000u32,
                0x3e7c_0000,
                0x3e7c_0000,
                0x3e04_0000,
                0x3e04_0000,
                0x3e04_0000,
            ],
            [
                0x3f34_0000u32,
                0x3f34_0000,
                0x3f73_0000,
                0x3f73_0000,
                0x3f34_0000,
                0x3f73_0000,
            ],
            if column == 3 {
                0xff00_ff00
            } else {
                0xffff_0000
            },
        )
    };
    let src: Vec<[u32; 8]> = (0..6)
        .map(|i| raw(src_xy[i].0, src_xy[i].1, color, u[i], v[i]))
        .collect();
    [0usize, 1, 2, 3, 1, 4, 5, 2]
        .iter()
        .map(|&i| src[i])
        .collect()
}

fn sub_4d0c10_go_glow() -> Vec<[u32; 8]> {
    // sub_4D0C10(a1=0xa0ff0000, a2=72, a3=308, a4=136), scale 4.5.
    let (v9, v10) = (4.5f32 * 308.0, 4.5f32 * 136.0);
    let (v7, v8) = (4.5f32 * 72.0, 4.5f32 * 72.0);
    vec![
        raw(v9, v10, 0xa0ff_0000, 0, 0),
        raw(v9 + v7, v10, 0xa0ff_0000, 0x3f80_0000, 0),
        raw(v9 + v7, v10 + v8, 0xa0ff_0000, 0x3f80_0000, 0x3f80_0000),
        raw(v9, v10 + v8, 0xa0ff_0000, 0, 0x3f80_0000),
    ]
}

/// Journal draw id 7394..7403 -> generated start-light tail draw.
pub fn tail_vertices(draw: u32) -> Option<FormulaDraw> {
    let (vertices, nv) = match draw {
        7394 => (sub_4d09b0_background(), 4),
        7395..=7402 => {
            let rel = (draw - 7395) as usize;
            (sub_4d0d20_light(rel / 2, rel % 2 == 1), 8)
        }
        7403 => (sub_4d0c10_go_glow(), 4),
        _ => return None,
    };
    let idx = if nv == 8 {
        vec![0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7]
    } else {
        vec![0, 1, 2, 0, 2, 3]
    };
    Some(FormulaDraw {
        vertices,
        indices: idx,
    })
}

/// Round664: v4 tick451 draw536 (pipeline 537) is ONE indexed draw with 96
/// indices over the 8 lamp quads.  `tail_vertices(7395..=7402)` yields the
/// eight journal draws as separate 12-index meshes; merge them into that one
/// 64-vertex / 96-index mesh without changing any vertex or triangle order.
/// (The trace expands the index stream, so it records 96 vertices = 32
/// triangles for this draw, exactly like the v4 oracle.)
pub fn start_light_lamp_mesh() -> FormulaDraw {
    let mut vertices: Vec<[u32; 8]> = Vec::with_capacity(64);
    let mut indices: Vec<u32> = Vec::with_capacity(96);
    for draw in 7395u32..=7402 {
        let g = tail_vertices(draw).expect("lamp formula");
        let base = vertices.len() as u32;
        vertices.extend_from_slice(&g.vertices);
        indices.extend(g.indices.iter().map(|i| i + base));
    }
    FormulaDraw { vertices, indices }
}

#[derive(Clone, Copy)]
struct FfnGlyph {
    w: u8,
    h: u8,
    x: u8,
    y: u8,
    adv: u8,
    u: i8,
    v: u8,
}

// Exact 640.FFN records used by journal font draws 7180..7209 (bytes: w,h,x,y,adv,u:i8,v).
const FFN640_GLYPHS: &[(u8, FfnGlyph)] = &[
    (
        32,
        FfnGlyph {
            w: 1,
            h: 1,
            x: 0,
            y: 0,
            adv: 6,
            u: -4,
            v: 248,
        },
    ),
    (
        45,
        FfnGlyph {
            w: 8,
            h: 6,
            x: 95,
            y: 0,
            adv: 6,
            u: 0,
            v: 12,
        },
    ),
    (
        46,
        FfnGlyph {
            w: 7,
            h: 7,
            x: 183,
            y: 0,
            adv: 6,
            u: 0,
            v: 16,
        },
    ),
    (
        47,
        FfnGlyph {
            w: 16,
            h: 21,
            x: 0,
            y: 195,
            adv: 13,
            u: -1,
            v: 5,
        },
    ),
    (
        48,
        FfnGlyph {
            w: 14,
            h: 18,
            x: 0,
            y: 114,
            adv: 13,
            u: 0,
            v: 5,
        },
    ),
    (
        49,
        FfnGlyph {
            w: 14,
            h: 18,
            x: 241,
            y: 95,
            adv: 13,
            u: 0,
            v: 5,
        },
    ),
    (
        50,
        FfnGlyph {
            w: 14,
            h: 18,
            x: 225,
            y: 95,
            adv: 13,
            u: 0,
            v: 5,
        },
    ),
    (
        51,
        FfnGlyph {
            w: 14,
            h: 18,
            x: 209,
            y: 95,
            adv: 13,
            u: 0,
            v: 5,
        },
    ),
    // Round671: digits 4..7/code 9 were missing from the journal1455 subset.
    // Records read from 640.FFN (11-byte records at 32 + 11*(code-0x20):
    // u16 char, u8 w, u8 h, u16 x, u16 y, u8 adv, i8 u, u8 v).  0x34 ('4')
    // is the x=193,y=95 glyph the run8 v4 draw487 pen selects for "1:33.84".
    (
        52,
        FfnGlyph {
            w: 14,
            h: 18,
            x: 193,
            y: 95,
            adv: 13,
            u: 0,
            v: 5,
        },
    ),
    (
        53,
        FfnGlyph {
            w: 14,
            h: 18,
            x: 177,
            y: 95,
            adv: 13,
            u: 0,
            v: 5,
        },
    ),
    (
        54,
        FfnGlyph {
            w: 14,
            h: 18,
            x: 161,
            y: 95,
            adv: 13,
            u: 0,
            v: 5,
        },
    ),
    (
        55,
        FfnGlyph {
            w: 14,
            h: 18,
            x: 145,
            y: 95,
            adv: 13,
            u: 0,
            v: 5,
        },
    ),
    (
        56,
        FfnGlyph {
            w: 14,
            h: 18,
            x: 129,
            y: 95,
            adv: 13,
            u: 0,
            v: 5,
        },
    ),
    (
        57,
        FfnGlyph {
            w: 14,
            h: 18,
            x: 113,
            y: 95,
            adv: 13,
            u: 0,
            v: 5,
        },
    ),
    (
        58,
        FfnGlyph {
            w: 7,
            h: 14,
            x: 81,
            y: 23,
            adv: 6,
            u: 0,
            v: 9,
        },
    ),
    (
        65,
        FfnGlyph {
            w: 17,
            h: 18,
            x: 205,
            y: 76,
            adv: 15,
            u: -1,
            v: 5,
        },
    ),
    (
        66,
        FfnGlyph {
            w: 16,
            h: 18,
            x: 127,
            y: 114,
            adv: 15,
            u: 0,
            v: 5,
        },
    ),
    (
        69,
        FfnGlyph {
            w: 14,
            h: 18,
            x: 137,
            y: 76,
            adv: 13,
            u: 0,
            v: 5,
        },
    ),
    (
        71,
        FfnGlyph {
            w: 16,
            h: 18,
            x: 61,
            y: 76,
            adv: 15,
            u: 0,
            v: 5,
        },
    ),
    (
        73,
        FfnGlyph {
            w: 7,
            h: 18,
            x: 57,
            y: 57,
            adv: 8,
            u: 1,
            v: 5,
        },
    ),
    (
        76,
        FfnGlyph {
            w: 14,
            h: 18,
            x: 111,
            y: 57,
            adv: 12,
            u: 0,
            v: 5,
        },
    ),
    (
        77,
        FfnGlyph {
            w: 19,
            h: 18,
            x: 25,
            y: 57,
            adv: 18,
            u: 0,
            v: 5,
        },
    ),
    (
        78,
        FfnGlyph {
            w: 15,
            h: 18,
            x: 65,
            y: 57,
            adv: 16,
            u: 1,
            v: 5,
        },
    ),
    (
        79,
        FfnGlyph {
            w: 17,
            h: 18,
            x: 173,
            y: 57,
            adv: 16,
            u: 0,
            v: 5,
        },
    ),
    (
        80,
        FfnGlyph {
            w: 16,
            h: 18,
            x: 127,
            y: 57,
            adv: 15,
            u: 0,
            v: 5,
        },
    ),
    (
        82,
        FfnGlyph {
            w: 17,
            h: 18,
            x: 177,
            y: 114,
            adv: 15,
            u: 0,
            v: 5,
        },
    ),
    (
        83,
        FfnGlyph {
            w: 16,
            h: 18,
            x: 109,
            y: 114,
            adv: 15,
            u: 0,
            v: 5,
        },
    ),
    (
        84,
        FfnGlyph {
            w: 14,
            h: 18,
            x: 51,
            y: 114,
            adv: 11,
            u: -1,
            v: 5,
        },
    ),
    (
        87,
        FfnGlyph {
            w: 23,
            h: 18,
            x: 209,
            y: 57,
            adv: 20,
            u: -1,
            v: 5,
        },
    ),
    (
        97,
        FfnGlyph {
            w: 14,
            h: 14,
            x: 0,
            y: 38,
            adv: 13,
            u: 0,
            v: 9,
        },
    ),
    (
        99,
        FfnGlyph {
            w: 14,
            h: 14,
            x: 79,
            y: 38,
            adv: 12,
            u: -1,
            v: 9,
        },
    ),
    (
        100,
        FfnGlyph {
            w: 14,
            h: 18,
            x: 81,
            y: 57,
            adv: 13,
            u: 0,
            v: 5,
        },
    ),
    (
        101,
        FfnGlyph {
            w: 14,
            h: 14,
            x: 105,
            y: 23,
            adv: 13,
            u: 0,
            v: 9,
        },
    ),
    (
        103,
        FfnGlyph {
            w: 15,
            h: 20,
            x: 149,
            y: 173,
            adv: 13,
            u: 0,
            v: 6,
        },
    ),
    (
        104,
        FfnGlyph {
            w: 14,
            h: 18,
            x: 233,
            y: 38,
            adv: 13,
            u: 0,
            v: 5,
        },
    ),
    (
        105,
        FfnGlyph {
            w: 7,
            h: 18,
            x: 225,
            y: 38,
            adv: 7,
            u: 0,
            v: 5,
        },
    ),
    (
        108,
        FfnGlyph {
            w: 7,
            h: 18,
            x: 17,
            y: 57,
            adv: 6,
            u: 0,
            v: 5,
        },
    ),
    (
        109,
        FfnGlyph {
            w: 19,
            h: 14,
            x: 15,
            y: 38,
            adv: 18,
            u: 0,
            v: 9,
        },
    ),
    (
        110,
        FfnGlyph {
            w: 14,
            h: 14,
            x: 63,
            y: 38,
            adv: 13,
            u: 0,
            v: 9,
        },
    ),
    (
        111,
        FfnGlyph {
            w: 14,
            h: 14,
            x: 47,
            y: 38,
            adv: 13,
            u: 0,
            v: 9,
        },
    ),
    (
        112,
        FfnGlyph {
            w: 14,
            h: 17,
            x: 159,
            y: 38,
            adv: 13,
            u: 0,
            v: 9,
        },
    ),
    (
        114,
        FfnGlyph {
            w: 10,
            h: 14,
            x: 35,
            y: 38,
            adv: 8,
            u: 0,
            v: 9,
        },
    ),
    (
        115,
        FfnGlyph {
            w: 14,
            h: 14,
            x: 191,
            y: 23,
            adv: 12,
            u: 0,
            v: 9,
        },
    ),
    (
        116,
        FfnGlyph {
            w: 11,
            h: 18,
            x: 145,
            y: 57,
            adv: 8,
            u: -1,
            v: 5,
        },
    ),
    (
        117,
        FfnGlyph {
            w: 14,
            h: 14,
            x: 153,
            y: 23,
            adv: 13,
            u: 0,
            v: 9,
        },
    ),
    (
        118,
        FfnGlyph {
            w: 14,
            h: 14,
            x: 121,
            y: 23,
            adv: 12,
            u: -1,
            v: 9,
        },
    ),
    (
        121,
        FfnGlyph {
            w: 15,
            h: 17,
            x: 201,
            y: 38,
            adv: 12,
            u: -1,
            v: 9,
        },
    ),
];

// (main row, text incl. non-drawing space advance, pen_x bits, base_y bits, scale bits, ARGB)
const FFN640_DRAWS: &[(usize, &str, u32, u32, u32, u32)] = &[
    (191, "LAP", 0x42100000, 0x00000000, 0x402cccc0, 0xff084ac6),
    (192, "/2", 0x43988000, 0x00000000, 0x402cccc0, 0xff808080),
    (193, "1", 0x43720000, 0xc1500000, 0x40900000, 0xffc0c0c0),
    (194, "TIME", 0x44024000, 0x00000000, 0x402cccc0, 0xff084ac6),
    (
        195, "0:00.00", 0x43f20000, 0x42fc0000, 0x402cccc0, 0xffc0c0c0,
    ),
    (
        196, "1:33.18", 0x43f20000, 0x437d0001, 0x402cccc0, 0xff808080,
    ),
    (197, "N", 0x456b8000, 0x44d9c000, 0x40100000, 0xffc0c0c0),
    (
        198, "Engine", 0x454ed000, 0x41900000, 0x40100000, 0xff9c9c9c,
    ),
    (
        199, "Steering", 0x454ed000, 0x42b80000, 0x40100000, 0xff9c9c9c,
    ),
    (200, "Body", 0x454ed000, 0x43260000, 0x40100000, 0xff9c9c9c),
    (
        201,
        "Suspension",
        0x454ed000,
        0x43700000,
        0x40100000,
        0xff9c9c9c,
    ),
    (
        202, "POSITION", 0x41900000, 0x44c46000, 0x402cccc0, 0xff084ac6,
    ),
    (
        203, "Wild 1", 0x41900000, 0x44cd6000, 0x40100000, 0xffffd100,
    ),
    (
        204,
        "------------",
        0x43848000,
        0x44cd6000,
        0x40100000,
        0xffa01010,
    ),
    (
        205, "Sleepy", 0x41900000, 0x44d4e000, 0x40100000, 0xff4c57ff,
    ),
    (
        206,
        "------------",
        0x43848000,
        0x44d4e000,
        0x40100000,
        0xffa01010,
    ),
    (
        207, "Gotcha", 0x41900000, 0x44dc8000, 0x40100000, 0xffe9f3ff,
    ),
    (
        208,
        "------------",
        0x43848000,
        0x44dc8000,
        0x40100000,
        0xffa01010,
    ),
    (209, "Bully", 0x41900000, 0x44e42000, 0x40100000, 0xff505050),
    (
        210,
        "------------",
        0x43848000,
        0x44e42000,
        0x40100000,
        0xffa01010,
    ),
    (
        211, "Scream", 0x41900000, 0x44ebc000, 0x40100000, 0xffffd101,
    ),
    (
        212,
        "------------",
        0x43848000,
        0x44ebc000,
        0x40100000,
        0xffa01010,
    ),
    (213, "Bogey", 0x41900000, 0x44f34000, 0x40100000, 0xffff0c00),
    (
        214,
        "------------",
        0x43848000,
        0x44f34000,
        0x40100000,
        0xffa01010,
    ),
    (215, "Ace", 0x41900000, 0x44fae000, 0x40100000, 0xffeefbff),
    (
        216,
        "------------",
        0x43848000,
        0x44fae000,
        0x40100000,
        0xffa01010,
    ),
    (217, "River", 0x41900000, 0x45014000, 0x40100000, 0xfff1fbff),
    (
        218,
        "------------",
        0x43848000,
        0x45014000,
        0x40100000,
        0xfff0f0f0,
    ),
    (219, "/8", 0x43cc8000, 0x44c46000, 0x402cccc0, 0xff808080),
    (220, "8", 0x43ad0000, 0x44c2a000, 0x40900000, 0xffc0c0c0),
];

fn ffn640_glyph(ch: u8) -> Option<FfnGlyph> {
    FFN640_GLYPHS
        .iter()
        .find(|&&(c, _)| c == ch)
        .map(|&(_, g)| g)
}

/// Generic 640.FFN glyph-quad renderer for journal font draws 7180..7209.
fn ffn640_text(row: usize) -> Option<Vec<[u32; 8]>> {
    let &(_, text, pen_bits, base_bits, scale_bits, color) =
        FFN640_DRAWS.iter().find(|&&(r, _, _, _, _, _)| r == row)?;
    ffn640_text_spec(text, pen_bits, base_bits, scale_bits, color)
}

/// Round671: regenerate one of the two state-dependent FFN640 time rows.
///
/// Retail `sub_4CFBE0` (HUD slot mode 2) formats the current lap clock
/// (`dword_853B5C - racer+560`; zero while the countdown still runs) and the
/// best lap (`min(dword_7C4B28, racer+568 lap times)`; `dword_7C4B28` is the
/// record loaded from RECORDS.DAT by `sub_52C340`) through `sub_4D5100`'s
/// `%d:%02d.%02d` formatter.  Main rows 195 ("current lap") and 196 ("best
/// lap") are those two dynamic lines.  Their pen/base/scale/color and glyph
/// pen loop are the journal1455 snapshot's; only the glyph run changes with
/// the state ticks (run8 tick451: "0:00.00" / "1:33.84", the snapshot's
/// best-lap text being "1:33.18").
pub fn hud_time_row_draw(row: usize, text: &str) -> Option<FormulaDraw> {
    if row != 195 && row != 196 {
        return None;
    }
    hud_state_row_draw(row, text)
}

/// Round727: regenerate any FFN640 text row (191..=220) from state with the
/// journal snapshot's pen/base/scale/ARGB.
///
/// Used by the state-driven HUD rows that are not timers: the gear label
/// (row 197, `sub_4D3CF0`'s `v57 = 'R' / 'N' / '0'+v63`) and the POSITION
/// line (row 219 `/N`, row 220 the big leader digit; `sub_4D6FE0`'s list
/// header).  Changing only the text keeps the recovered glyph pen loop
/// (`ffn640_text_spec`) and therefore the exact snapshot geometry when the
/// state text equals the journal string.
pub fn hud_state_row_draw(row: usize, text: &str) -> Option<FormulaDraw> {
    let &(_, _, pen_bits, base_bits, scale_bits, color) =
        FFN640_DRAWS.iter().find(|&&(r, _, _, _, _, _)| r == row)?;
    let vertices = ffn640_text_spec(text, pen_bits, base_bits, scale_bits, color)?;
    let nv = vertices.len();
    Some(FormulaDraw {
        indices: indices(nv),
        vertices,
    })
}

/// Round727: retail `sub_4D3CF0`'s gear indicator character.  The racer byte
/// is `racer0+0x453`: `v63 = byte - 1`; `v63 == -1` -> `'R'`, `v63 == 0` ->
/// `'N'`, otherwise `'0' + v63` (so byte 2 -> `'1'`).  R725 tick451 has
/// byte 1 -> "N"; tick640 has byte 2 -> "1".
pub fn retail_gear_label(gear_byte: u8) -> char {
    let v63 = gear_byte as i32 - 1;
    if v63 <= 0 {
        if v63 == -1 {
            'R'
        } else {
            'N'
        }
    } else {
        char::from_u32(48 + v63 as u32).unwrap_or('N')
    }
}

/// Round727: measured glyph-box width (`sub_552840`'s `a4 = max_x - min_x`) of
/// a text run in `ffn640_text_spec`'s pen space (before the `(int)` cast the
/// retail code applies when right-anchoring text).
fn ffn640_text_bbox(text: &str, scale: f32) -> Option<(f32, f32)> {
    let mut pen = 0.0f32;
    let mut lo = f32::INFINITY;
    let mut hi = f32::NEG_INFINITY;
    for ch in text.bytes() {
        let g = ffn640_glyph(ch)?;
        if ch != b' ' {
            let x0 = pen + (g.u as f32) * scale;
            let x1 = x0 + (g.w as f32) * scale;
            lo = lo.min(x0);
            hi = hi.max(x1);
        }
        pen += (g.adv as f32) * scale;
    }
    Some((lo, hi))
}

/// Round727: the gear indicator row (197) is right-anchored by the measured
/// text box: retail `sub_4D3CF0` does `x = v49 - (int)width` where
/// `width = sub_552840`'s bbox width.  The journal snapshot stores the pen for
/// the countdown "N" (w=15 -> width 15*2.25 = 33.75, int 33); the tick640 "1"
/// (w=14 -> 31.5, int 31) therefore starts 2 px further right
/// (pen 3768 -> 3770), which is what the gold tick640 frame shows.
/// Other state rows (time, list names) are left-anchored and keep their
/// snapshot pen through `hud_state_row_draw`.
pub fn hud_gear_row_draw(label: &str) -> Option<FormulaDraw> {
    let &(_, snap_text, _pen_bits, _base_bits, scale_bits, _) =
        FFN640_DRAWS.iter().find(|&&(r, _, _, _, _, _)| r == 197)?;
    let scale = f32::from_bits(scale_bits);
    let (sl, sh) = ffn640_text_bbox(snap_text, scale)?;
    let (nl, nh) = ffn640_text_bbox(label, scale)?;
    let dx = (sh - sl).trunc() - (nh - nl).trunc();
    let mut d = hud_state_row_draw(197, label)?;
    if dx != 0.0 {
        for v in d.vertices.iter_mut() {
            v[0] = (f32::from_bits(v[0]) + dx).to_bits();
        }
    }
    Some(d)
}

/// The FFN640 pen loop with explicit text/colour: round666's state-built
/// opponent name rows reuse the journal1455 pen/scale/base and only replace
/// the glyph run and ARGB.
fn ffn640_text_spec(
    text: &str,
    pen_bits: u32,
    base_bits: u32,
    scale_bits: u32,
    color: u32,
) -> Option<Vec<[u32; 8]>> {
    let scale = f32::from_bits(scale_bits);
    let base_y = f32::from_bits(base_bits);
    let mut pen = f32::from_bits(pen_bits);
    let mut out = Vec::new();
    for ch in text.bytes() {
        let g = ffn640_glyph(ch)?;
        if ch != b' ' {
            let x0 = pen + (g.u as f32) * scale;
            let x1 = x0 + (g.w as f32) * scale;
            let y0 = base_y + (g.v as f32) * scale;
            let y1 = y0 + (g.h as f32) * scale;
            let u0 = (g.x as f32 / 256.0).to_bits();
            let v0 = (g.y as f32 / 256.0).to_bits();
            let u1 = ((g.x as u16 + g.w as u16) as f32 / 256.0).to_bits();
            let v1 = ((g.y as u16 + g.h as u16) as f32 / 256.0).to_bits();
            let col = color;
            let make = |x: f32, y: f32, u: u32, v: u32| -> [u32; 8] {
                [x.to_bits(), y.to_bits(), 0, 0x3f7fff58, col, 0, u, v]
            };
            out.push(make(x0, y0, u0, v0));
            out.push(make(x1, y0, u1, v0));
            out.push(make(x1, y1, u1, v1));
            out.push(make(x0, y1, u0, v1));
        }
        pen = pen + (g.adv as f32) * scale;
    }
    Some(out)
}

/// Canonical HUD design height of every `main_data`/`mirror_data` row.  The
/// tables are authored in 3840x2160 space; `draw_retail_hud_main` scales them
/// by `lh / 2160`.
pub const HUD_CANVAS_HEIGHT: f32 = 2160.0;

/// Half-width of the old journal1455 snapshot minimap ribbons.  journal1455
/// was recorded through the project's Rust THRASH driver, whose
/// `ThrashDriver::draw_line_vertices` offsets the quad by `width * 0.5`
/// (`crates/nfs4-gfx/src/thrash.rs`).  With retail's `H/480` width that
/// produced the 4.5px total grid / 2.25px half-width route seen in the
/// journal.  The retail driver itself offsets by the full `width`.
#[cfg(test)]
pub const JOURNAL_MINIMAP_HALF_WIDTH: f32 = 2.25;

/// Round 666: retail `_THRASH_drawlinemesh@12` line half-width (`vulkana`
/// `sub_10037F80` -> `sub_10037FD0`), in HUD design pixels.
///
/// `sub_10037F80` returns `qword_100945C8 = H / 480` only when
/// `byte_11095ACD` (`Display/Widescreen`) is set and the caller is the
/// minimap grid (`sub_4DE520`, return address 0x4DE8DF) or the route-ribbon
/// flush (`sub_4EC690`, 0x4EC6D7); otherwise it returns 1.0.
/// `sub_10037FD0` puts the four quad corners at ±width from the centreline,
/// so the drawn line is `2 * H/480` = 9px at H=2160.  The old journal1455
/// value (4.5px grid, 2.25px half-width) is the Rust driver's halved one,
/// not a 1080p / 4:3-reflow state.
pub fn retail_drawlinemesh_half_width(widescreen: bool, hud_height: f32) -> f32 {
    let scale = hud_height / 480.0;
    if widescreen && scale > 1.001 {
        scale
    } else {
        1.0
    }
}

/// Round666: regenerate one of the eight HUD opponent-list name rows from
/// state.  Retail `sub_4CF010` rebuilds the list every HUD frame by sorting
/// the racers on `rank` (+0x2A4) ascending; the name comes from the 0x70-byte
/// driver record pointed at by racer+0x218 and the colour from
/// `dword_81A590[grid_slot (+0x1E8)]` (built by `sub_4DC260` from the record
/// paint colour, + the `sub_4CEF70` V>=80 floor).
///
/// `rank_row` is the list row in rank order (0 = leader/top).  The journal
/// snapshot's geometry for that row (pen_x, base_y, scale -- main rows
/// 203,205,...,217) is kept: only the glyph run and ARGB change.  Returns
/// `None` if a character has no 640.FFN glyph (caller keeps the snapshot).
pub fn opponent_name_row_draw(rank_row: usize, name: &str, color: u32) -> Option<FormulaDraw> {
    if rank_row >= 8 {
        return None;
    }
    let row = 203 + 2 * rank_row;
    let &(_, _, pen_bits, base_bits, scale_bits, _) =
        FFN640_DRAWS.iter().find(|&&(r, _, _, _, _, _)| r == row)?;
    let vertices = ffn640_text_spec(name, pen_bits, base_bits, scale_bits, color)?;
    let nv = vertices.len();
    Some(FormulaDraw {
        indices: indices(nv),
        vertices,
    })
}

/// Round666: `sub_4CF010`'s row order from per-racer state.  Each entry is
/// `(name, grid_slot, rank, colour)`; ranks 1..N come out ascending, rank-0
/// entries are appended after them (the original's second pass).
pub fn opponent_rows_from_state(entries: &[(String, u32, u32, u32)]) -> Vec<(String, u32)> {
    let mut ranked: Vec<&(String, u32, u32, u32)> = entries.iter().filter(|e| e.2 != 0).collect();
    ranked.sort_by_key(|e| e.2);
    ranked.extend(entries.iter().filter(|e| e.2 == 0));
    ranked.into_iter().map(|e| (e.0.clone(), e.3)).collect()
}

/// Green HUD grid: journal draws6992..7009 (rows3..20), 18 raw quads.
/// IMPORTANT: this is a **journal-data affine fit only** (18/18 x/y words
/// bit-exact); its retail builder/code site was NOT located. Do not describe
/// these constants as decompile-verified. The centreline is
/// xL=center-2.25 / xR=center+2.25 (x center 32.5+47*i, y 81..522) and
/// yBottom/yTop=center±2.25 (y center 103+44*j, x 9..387) for the journal1455
/// half-width 2.25.  Round 666 passes the retail driver half-width instead:
/// `H/480` = 4.5 at the 2160 design height (`retail_drawlinemesh_half_width`).
/// Color0xff005000, UV0, default Z/RHW.
fn green_grid_affine(row: usize, half_width: f32) -> Option<Vec<[u32; 8]>> {
    let i = row.checked_sub(3)?;
    let color = 0xff00_5000;
    let points = if i < 8 {
        let center = 32.5f32 + 47.0f32 * i as f32;
        let xl = center - half_width;
        let xr = center + half_width;
        [(xl, 81.0f32), (xl, 522.0f32), (xr, 522.0f32), (xr, 81.0f32)]
    } else if i < 18 {
        let j = i - 8;
        let center = 103.0f32 + 44.0f32 * j as f32;
        let bottom = center + half_width;
        let top = center - half_width;
        [
            (9.0f32, bottom),
            (387.0f32, bottom),
            (387.0f32, top),
            (9.0f32, top),
        ]
    } else {
        return None;
    };
    Some(
        points
            .iter()
            .map(|&(x, y)| raw(x, y, color, 0, 0))
            .collect(),
    )
}

// Exact VRoad ref_pt x/z for indices 0,8,...,1080 (136 samples) from vroad.json,
// raw f32 bits. Together with sub4DC260/sub4DC790 constants this generates the
// 136 closed map-route centers; no snapshot vertex words are stored here.
const MAP_ROUTE_VROAD_XZ: [(u32, u32); 136] = [
    (0xbf66e200, 0x3ff3c880),
    (0x41e5fc08, 0xc1a0c0b8),
    (0x426b6cec, 0xc225d5bc),
    (0x42b1cc48, 0xc27b8f1c),
    (0x42ea1708, 0xc2ad6744),
    (0x430d2a78, 0xc2e5160c),
    (0x431ec714, 0xc312deb7),
    (0x4327e04a, 0xc3368b07),
    (0x43280f73, 0xc35b5c74),
    (0x431fb05d, 0xc37f29a9),
    (0x430f92c3, 0xc3900e53),
    (0x42ee2394, 0xc39d955a),
    (0x42aba6c2, 0xc3a57e18),
    (0x42549f70, 0xc3adf8a4),
    (0x4205343c, 0xc3bd028e),
    (0x41e54468, 0xc3cf4eb6),
    (0x416d6aa0, 0xc3e059f4),
    (0xc188e8e0, 0xc3e9d716),
    (0xc2518910, 0xc3ef1bc0),
    (0xc2ae6d96, 0xc3f4ee2a),
    (0xc2e5de94, 0xc4004eab),
    (0xc30c37f3, 0xc406dfa2),
    (0xc32b7839, 0xc40b98e0),
    (0xc34e96eb, 0xc40e5405),
    (0xc3732ef2, 0xc40f4d9e),
    (0xc38be73c, 0xc40f5f66),
    (0xc39e4aa2, 0xc40f881d),
    (0xc3b093c0, 0xc4106310),
    (0xc3c2996e, 0xc4120db3),
    (0xc3d3fc1c, 0xc414d817),
    (0xc3e41c00, 0xc4192d36),
    (0xc3f54495, 0xc41cda48),
    (0xc403cf08, 0xc41e97f8),
    (0xc40d2438, 0xc41e3e04),
    (0xc4162a44, 0xc41bd94a),
    (0xc41e7f86, 0xc417a7a2),
    (0xc4265a78, 0xc4130a92),
    (0xc42f2138, 0xc410e115),
    (0xc43849cc, 0xc410700b),
    (0xc4418e83, 0xc41001a6),
    (0xc44aad31, 0xc40df724),
    (0xc452ee4a, 0xc409b48c),
    (0xc45b84e7, 0xc4072359),
    (0xc46498fe, 0xc4072d1a),
    (0xc46d9524, 0xc408db0a),
    (0xc47657ba, 0xc40b9346),
    (0xc47ee0fc, 0xc40efc37),
    (0xc483c723, 0xc4123128),
    (0xc487e4a8, 0xc415fa28),
    (0xc48b766e, 0xc41b8afd),
    (0xc48ec8f6, 0xc421e7b8),
    (0xc4922a94, 0xc4283698),
    (0xc4963f8c, 0xc42c852d),
    (0xc49adad0, 0xc42c764c),
    (0xc49f7063, 0xc42b6a60),
    (0xc4a3ff10, 0xc429fae8),
    (0xc4a7e766, 0xc4257fc4),
    (0xc4aa9be2, 0xc41e09cf),
    (0xc4ad364c, 0xc4166c88),
    (0xc4b10c78, 0xc411f817),
    (0xc4b5a13e, 0xc4117146),
    (0xc4ba07d4, 0xc40f0df9),
    (0xc4bdeebf, 0xc40a616a),
    (0xc4c050fd, 0xc402a306),
    (0xc4c124cb, 0xc3f332aa),
    (0xc4c07042, 0xc3e10a32),
    (0xc4bf2360, 0xc3cf6248),
    (0xc4be9319, 0xc3bd367a),
    (0xc4bf72fa, 0xc3ab461a),
    (0xc4c182e3, 0xc39ace54),
    (0xc4c40e08, 0xc38b685d),
    (0xc4c693d1, 0xc377f0da),
    (0xc4c8a06f, 0xc356fa68),
    (0xc4c9bab4, 0xc3334827),
    (0xc4c984cd, 0xc30e8f8e),
    (0xc4c7f7e8, 0xc2d7e0c2),
    (0xc4c53142, 0xc29d68f2),
    (0xc4c1bfe2, 0xc25970d4),
    (0xc4be8302, 0xc1e267c0),
    (0xc4bc7b88, 0x4092aae0),
    (0xc4bbcd1c, 0x4223ebc0),
    (0xc4bc31d2, 0x429b57a2),
    (0xc4bd7470, 0x42e2377a),
    (0xc4bf6830, 0x43127d01),
    (0xc4c1ecb5, 0x43315a37),
    (0xc4c491fe, 0x434f7b69),
    (0xc4c53926, 0x43737138),
    (0xc4c389a8, 0x438aacdc),
    (0xc4c02a0e, 0x4396fc21),
    (0xc4bc01e7, 0x439ef769),
    (0xc4b7b138, 0x43a56104),
    (0xc4b35689, 0x43aab70a),
    (0xc4aee38a, 0x43af0c4a),
    (0xc4aa6ecc, 0x43b31418),
    (0xc4a5ed8e, 0x43b6c375),
    (0xc4a16e0a, 0x43bad9bd),
    (0xc49ced6a, 0x43beaf3f),
    (0xc498adfc, 0x43c4cddb),
    (0xc495f024, 0x43d35a42),
    (0xc4934484, 0x43e24a96),
    (0xc48f2e4a, 0x43ea7424),
    (0xc48ab432, 0x43eee8b6),
    (0xc4861f5c, 0x43f0f2f2),
    (0xc4818791, 0x43efafcc),
    (0xc47a013a, 0x43ec926e),
    (0xc471264f, 0x43e7c028),
    (0xc469c2bc, 0x43dcfe25),
    (0xc4637e42, 0x43cf81ee),
    (0xc45b0f30, 0x43c94c68),
    (0xc451da32, 0x43c8f412),
    (0xc448a246, 0x43c8af75),
    (0xc43f8e79, 0x43c5daf2),
    (0xc4369c23, 0x43c1e76e),
    (0xc42daea2, 0x43bda828),
    (0xc424b898, 0x43b948d7),
    (0xc41bc8c0, 0x43b4dfc0),
    (0xc41303bb, 0x43afe55c),
    (0xc40a5c79, 0x43aa09d9),
    (0xc402370a, 0x43a1b24c),
    (0xc3fbec0c, 0x43922b52),
    (0xc3faf3a6, 0x437fadec),
    (0xc3ed0ae0, 0x43696ec6),
    (0xc3dae882, 0x43647f79),
    (0xc3c8a9ca, 0x4361fd89),
    (0xc3b77312, 0x43566403),
    (0xc3a9e4d0, 0x433dbdac),
    (0xc39dad3d, 0x43221277),
    (0xc390f9bf, 0x430761fc),
    (0xc381d62b, 0x42e5c254),
    (0xc35f775b, 0x42d8855c),
    (0xc33aaa52, 0x42d2aa72),
    (0xc31613b5, 0x42c961e6),
    (0xc2e94212, 0x42abc0cc),
    (0xc2ac3870, 0x42836d20),
    (0xc261e638, 0x42308ea0),
    (0xc1d78c68, 0x41b17be0),
];

#[cfg(test)]
fn map_route_centers() -> [(f32, f32); 136] {
    map_route_centers_rot(MAP_HEADING_COS, MAP_HEADING_SIN)
}

/// Round669: parameterised `sub_4DC260` + `sub_4DC790` route centrelines.
/// The heading-up R505/journal1455 state uses the node-1065 cos/sin; the
/// north-up minimap modes (1/3) skip the rotation, i.e. (1, 0).
fn map_route_centers_rot(map_cos: f32, map_sin: f32) -> [(f32, f32); 136] {
    const C: f32 = 0.0010824409546330571;
    const P: f32 = 722.8870849609375;
    const Z: f32 = 104.0914306640625;
    let (a, b) = (map_cos, map_sin);
    let mut out = [(0.0f32, 0.0f32); 136];
    for (i, &(xb, zb)) in MAP_ROUTE_VROAD_XZ.iter().enumerate() {
        let x = f32::from_bits(xb);
        let z = f32::from_bits(zb);
        // sub_4DC260 writes raw, adds offset (f32 store), then multiplies by C (f32 store).
        let nx = ((x + P) * C) as f32;
        let nz = (C * (z + Z)) as f32;
        // sub_4DC790 rotates/scales with x87-extended intermediates, f32 assignments.
        let v138 = (nx as f64 * a as f64 - nz as f64 * b as f64) as f32;
        let v139 = (nz as f64 * a as f64 + nx as f64 * b as f64) as f32;
        out[i] = (
            (193.5f64 * v138 as f64 + 198.0f64) as f32,
            (301.5f64 - 193.5f64 * v139 as f64) as f32,
        );
    }
    out
}

/// Map-route loop segments rows21..156 (draws7010..7145), 136 closed ribbon quads.
/// Data chain is decompile-verified: sub_4DC260 VRoad every8th ref_pt -> normalized
/// 810D3C/D40 -> sub_4DC790 rotation/scale center -> ribbon half-width from
/// `_THRASH_drawlinemesh@12` (vulkana `sub_10037FD0`: ±width about the
/// centreline).  journal1455 used 2.25; the retail driver's width is H/480.
#[cfg(test)]
fn map_route_loop(row: usize, half_width: f32) -> Option<Vec<[u32; 8]>> {
    map_route_loop_rot(row, half_width, MAP_HEADING_COS, MAP_HEADING_SIN)
}

/// Round669: route ribbon rows with the minimap view rotation.  North-up
/// (1, 0) is the run8 tick451 v4 geometry (midpoints match all 136 segments
/// to 2.3e-8 NDC, vs 0.25 for the heading-up R505 constants).
fn map_route_loop_rot(
    row: usize,
    half_width: f32,
    map_cos: f32,
    map_sin: f32,
) -> Option<Vec<[u32; 8]>> {
    let i = row.checked_sub(21)?;
    if i >= 136 {
        return None;
    }
    let c = map_route_centers_rot(map_cos, map_sin);
    let (c0, c1) = (c[i], c[(i + 1) % 136]);
    let (dx, dy) = (c1.0 - c0.0, c1.1 - c0.1);
    let len = (dx * dx + dy * dy).sqrt();
    let ox = (-dy / len) * half_width;
    let oy = (dx / len) * half_width;
    Some(vec![
        raw(c0.0 + ox, c0.1 + oy, WHITE, 0, 0),
        raw(c1.0 + ox, c1.1 + oy, WHITE, 0, 0),
        raw(c1.0 - ox, c1.1 - oy, WHITE, 0, 0),
        raw(c0.0 - ox, c0.1 - oy, WHITE, 0, 0),
    ])
}

/// Row157 / journal7146: start/finish bar across VRoad0. sub_4DBA60 gives the
/// same center as route point0; rotate VRoad0.right with the same constants,
/// extend +/-10 units along it, then draw the same ±half_width ribbon across
/// that bar (journal1455: 2.25 half-width; retail driver: H/480 = 4.5).
#[cfg(test)]
fn map_route_finish_bar(row: usize, half_width: f32) -> Option<Vec<[u32; 8]>> {
    map_route_finish_bar_rot(row, half_width, MAP_HEADING_COS, MAP_HEADING_SIN)
}

/// Round669: finish bar with the minimap view rotation.
fn map_route_finish_bar_rot(
    row: usize,
    half_width: f32,
    map_cos: f32,
    map_sin: f32,
) -> Option<Vec<[u32; 8]>> {
    if row != 157 {
        return None;
    }
    let center = map_route_centers_rot(map_cos, map_sin)[0];
    let rx = -0.6015625f32;
    let rz = -0.78125f32;
    // sub_4DC790 x87-extended rotation of VRoad0.right(x,z).
    let v104 = (rx as f64 * map_cos as f64 - rz as f64 * map_sin as f64) as f32;
    let v80 = (rz as f64 * map_cos as f64 + rx as f64 * map_sin as f64) as f32;
    let plus = (center.0 + 10.0f32 * v104, center.1 - 10.0f32 * v80);
    let minus = (center.0 - 10.0f32 * v104, center.1 + 10.0f32 * v80);
    let (dx, dy) = (minus.0 - plus.0, minus.1 - plus.1);
    let len = (dx * dx + dy * dy).sqrt();
    let ox = (-dy / len) * half_width;
    let oy = (dx / len) * half_width;
    Some(vec![
        raw(plus.0 + ox, plus.1 + oy, WHITE, 0, 0),
        raw(minus.0 + ox, minus.1 + oy, WHITE, 0, 0),
        raw(minus.0 - ox, minus.1 - oy, WHITE, 0, 0),
        raw(plus.0 - ox, plus.1 - oy, WHITE, 0, 0),
    ])
}

fn indices(nv: usize) -> Vec<u32> {
    match nv {
        4 => vec![0, 1, 2, 0, 2, 3],
        3 => vec![0, 1, 2],
        n if n % 4 == 0 => (0u32..(n as u32 / 4))
            .flat_map(|q| {
                let b = q * 4;
                [b, b + 1, b + 2, b, b + 2, b + 3]
            })
            .collect(),
        _ => unreachable!(),
    }
}

/// Main HUD snapshot row index -> generated draw.  Rows 169..173 are journal
/// draws 7158..7162 (draw 6989 is row 0).
#[cfg(test)]
pub fn main_vertices(row: usize) -> Option<FormulaDraw> {
    main_vertices_with_hud_state(row, 3840.0, JOURNAL_MINIMAP_HALF_WIDTH)
}

/// Round 665: same table, but the eight slot217 marker quads use the
/// captured HUD canvas width state (journal1455 default W=3840).  `W` is the
/// state `sub_4DDF90` reads from `dword_853A98` to derive flt_81A5D8/E0/E8/F8.
#[cfg(test)]
pub fn main_vertices_with_hud_width(row: usize, hud_canvas_width: f32) -> Option<FormulaDraw> {
    main_vertices_with_hud_state(row, hud_canvas_width, JOURNAL_MINIMAP_HALF_WIDTH)
}

/// Round 666: like `main_vertices_with_hud_width`, plus the minimap line
/// half-width state consumed by the grid/route/finish-bar quads.
///
/// The 4.5 (not 2.25) value is the retail `_THRASH_drawlinemesh@12` half-width
/// at H=2160 with `Display/Widescreen` on (vulkana `sub_10037F80` ->
/// `sub_10037FD0`): the driver offsets the segment quad by ±(H/480), so the
/// drawn highlight is 9px wide at 2160p.  With Widescreen off the driver
/// returns 1.0.  Pass `JOURNAL_MINIMAP_HALF_WIDTH` for the journal1455
/// snapshot (the old Rust driver's halved width).
#[cfg(test)]
pub fn main_vertices_with_hud_state(
    row: usize,
    hud_canvas_width: f32,
    minimap_half_width: f32,
) -> Option<FormulaDraw> {
    main_vertices_with_hud_state_and_map(row, hud_canvas_width, minimap_half_width, false)
}

/// Round669: like `main_vertices_with_hud_state`, plus the retail minimap
/// view mode's north-up flag (`sub_4CEE80(0)+0x4C` dword +19 via
/// `sub_4DDF90`'s `a3`; see `minimap_north_up`).
///
/// `false` (mode 0/2, heading-up) keeps the R505/journal1455 geometry rotated
/// by the node-1065 heading (`flt_81A574/570`).  `true` (mode 1/3, north-up)
/// takes the binary's unrotated branch in `sub_4DBA60`/`sub_4DC790`, which is
/// the run8 tick451 v4 geometry: route+finish midpoints, marker centers and
/// the four marker quad corners match the run8 oracle to f32 rounding.
pub fn main_vertices_with_hud_state_and_map(
    row: usize,
    hud_canvas_width: f32,
    minimap_half_width: f32,
    map_north_up: bool,
) -> Option<FormulaDraw> {
    main_vertices_with_hud_state_and_map_and_driver_scale(
        row,
        hud_canvas_width,
        minimap_half_width,
        map_north_up,
        1.0,
        None,
    )
}

/// Round 685: as `main_vertices_with_hud_state_and_map`, but the eight
/// slot217 marker quads also get the retail driver's `sub_10039380` centre
/// shrink (`marker_driver_scale(W)` = (H/480)/(W/640) = 0.75 at 3840x2160).
/// Pass 1.0 for the game-side journal1455 values (60/84); the runtime HUD
/// must pass `marker_driver_scale(self.hud_canvas_width)` to model the v4
/// oracle's final 45/63 quad.
pub fn main_vertices_with_hud_state_and_map_and_driver_scale(
    row: usize,
    hud_canvas_width: f32,
    minimap_half_width: f32,
    map_north_up: bool,
    marker_driver_scale: f32,
    marker_positions: Option<&[(f32, f32); 8]>,
) -> Option<FormulaDraw> {
    let (map_cos, map_sin) = if map_north_up {
        (MAP_NORTH_UP_COS, MAP_NORTH_UP_SIN)
    } else {
        (MAP_HEADING_COS, MAP_HEADING_SIN)
    };
    let (vertices, nv) = match row {
        // sub_4D2960 panels: journal6989/7155/7166/7177.  Only 6989 is the
        // sub_4CFA30 rect6 path; 7155 is sub_4D4E80 slot10 idx1 and 7177 is
        // sub_4D6FE0 slot7 idx0/1 (not sub_4CFA30 rect9, which is skipped).
        0 => (
            sub_4d2960_panel(0.0, 0.0, 396.0, 558.0, 0x2f00_7f00, true),
            16,
        ),
        // Map-route closed ribbon loop journal7010..7145 (136 segments), sub4DC260/sub4DC790.
        21..=156 => (
            map_route_loop_rot(row, minimap_half_width, map_cos, map_sin).expect("map route loop"),
            4,
        ),
        // Start/finish bar across VRoad0, journal7146.
        157 => (
            map_route_finish_bar_rot(row, minimap_half_width, map_cos, map_sin)
                .expect("map finish bar"),
            4,
        ),
        // Green grid journal6992..7009: journal-affine geometry, builder unknown.
        3..=20 => (
            green_grid_affine(row, minimap_half_width).expect("green grid row"),
            4,
        ),
        // sub_4D2960 second/third atlas passes: rows1/2,167/168,178/179,189/190.
        1 | 167 | 178 | 189 => {
            let (a1, a2, a3, a4) = match row {
                1 => (0.0, 0.0, 396.0, 558.0),
                167 => (405.0, 0.0, 369.0, 342.0),
                178 => (3282.0, 0.0, 549.0, 342.0),
                _ => (0.0, 1571.0, 500.0, 585.0),
            };
            (sub_4d2960_atlas_blocks(a1, a2, a3, a4).0, 16)
        }
        2 | 168 | 179 | 190 => {
            let (a1, a2, a3, a4) = match row {
                2 => (0.0, 0.0, 396.0, 558.0),
                168 => (405.0, 0.0, 369.0, 342.0),
                179 => (3282.0, 0.0, 549.0, 342.0),
                _ => (0.0, 1571.0, 500.0, 585.0),
            };
            (sub_4d2960_atlas_blocks(a1, a2, a3, a4).1, 16)
        }
        166 => (
            sub_4d2960_panel(405.0, 0.0, 369.0, 342.0, 0x5f10_063f, true),
            16,
        ),
        177 => (
            sub_4d2960_panel(3282.0, 0.0, 549.0, 342.0, 0xff10_0020, false),
            16,
        ),
        188 => (
            sub_4d2960_panel(0.0, 1571.0, 500.0, 585.0, 0x5f10_063f, true),
            16,
        ),
        // sub_4D3950 speedometer background, journal7163.
        174 => (sub_4d3950_speedo_bg(), 4),
        // sub_4D3A70 speedometer needle, journal7164/7165 (speed input 0).
        175 => {
            let n = sub_4d3a70_speedo_needles(0.0);
            (n[0..3].to_vec(), 3)
        }
        176 => {
            let n = sub_4d3a70_speedo_needles(0.0);
            (n[3..6].to_vec(), 3)
        }
        // sub_4D6080 damage meter outline/fill rows, journal7169..7176.
        180..=187 => {
            let bars = sub_4d6080_damage_bars();
            (bars[row - 180].clone(), 4)
        }
        // 640.FFN glyph-quad draws, journal7180..7209 (main rows191..220).
        191..=220 => {
            let glyphs = ffn640_text(row).expect("FFN640 text row");
            let nv = glyphs.len();
            (glyphs, nv)
        }
        // sub_4DBB70 / sub_4DC790 slot217 markers, journal7147..7154.
        158..=165 => {
            let markers = sub_4dbb70_markers_rot(
                hud_canvas_width,
                map_cos,
                map_sin,
                marker_driver_scale,
                marker_positions,
            );
            (markers[row - 158].clone(), 4)
        }
        169 => {
            let q = sub_4d4490_quads();
            let mut it = q.into_iter();
            (
                vec![
                    it.next().unwrap(),
                    it.next().unwrap(),
                    it.next().unwrap(),
                    it.next().unwrap(),
                ],
                4,
            )
        }
        170 => {
            let q = sub_4d4490_quads();
            (q[4..8].to_vec(), 4)
        }
        171 => {
            let q = sub_4d4490_quads();
            (q[8..12].to_vec(), 4)
        }
        172 => {
            let n = sub_4d4c00_needles(1030.0);
            (vec![n[0], n[1], n[2]], 3)
        }
        173 => {
            let n = sub_4d4c00_needles(1030.0);
            (vec![n[3], n[4], n[5]], 3)
        }
        _ => return None,
    };
    Some(FormulaDraw {
        indices: indices(nv),
        vertices,
    })
}

/// Mirror snapshot row index -> generated draw.  Rows 182/183 are journal
/// draws 7392/7393 (draw 7210 is row 0).
/// Mirror lens-flare rows178..181 (journal7388..7391 = true-retail RDC
/// draws530..533): two slot21(glw3)+slot16(glw0) pairs.  The 4-corner UV
/// template, shared point x/y/z/rhw/spec and alternating texture layout are
/// the same as the main-view lens flare.  Per-pair projected point/depth and
/// colours below are captured THRASH VBO/RDC constants (private VA
/// 0x2d487399.., records stride0xc4); the mirror-camera projection formula
/// that originally produced them is NOT recovered.  This is an exact template
/// expansion of the captured pair parameters, not a derived camera formula.
fn mirror_lens_flare_sprites(row: usize) -> Option<Vec<[u32; 8]>> {
    // (point x,y,z,rhw,specular, yellow slot21 ARGB, glow slot16 ARGB)
    let pairs = [
        (
            0x44e1dd18u32,
            0x4291c8db,
            0x3e49cc37,
            0x3c702ef3,
            0x41193c00,
            0xffe0e027,
            0xb7a1a11c,
        ),
        (
            0x44ed54b1u32,
            0x4297e022,
            0x3e498cd9,
            0x3c81fe1e,
            0x41193c00,
            0xffe0e027,
            0xbda6a61c,
        ),
    ];
    let (pair, second) = match row {
        178 => (0usize, false),
        179 => (0, true),
        180 => (1, false),
        181 => (1, true),
        _ => return None,
    };
    let (x, y, z, rhw, spec, yellow, glow) = pairs[pair];
    let color = if second { glow } else { yellow };
    let v = |u, v| [x, y, z, rhw, color, spec, u, v];
    Some(vec![
        v(0, 0),
        v(0x3f80_0000, 0),
        v(0x3f80_0000, 0x3f80_0000),
        v(0, 0x3f80_0000),
    ])
}

// Round435: pure recovered sub_4CB3E0 upper-sky builder + sub_456C00 clip port.
// No emulator, oracle, or captured vertex tables are used here: only the live
// gstate1435 mirror camera constants and formulas recovered by R406-R433.
#[derive(Clone, Copy)]
struct SkyV {
    x: f32,
    y: f32,
    rhw: f32,
    uh: f32,
    vh: f32,
    ch: [f32; 4],
}
fn sky_v(raw: &[u32; 8]) -> SkyV {
    let x = f32::from_bits(raw[0]);
    let y = f32::from_bits(raw[1]);
    let rhw = f32::from_bits(raw[3]);
    let u = f32::from_bits(raw[6]);
    let v = f32::from_bits(raw[7]);
    let c = raw[4];
    SkyV {
        x,
        y,
        rhw,
        uh: (u as f64 * rhw as f64) as f32,
        vh: (v as f64 * rhw as f64) as f32,
        ch: [
            ((c >> 24) & 255) as f32,
            ((c >> 16) & 255) as f32,
            ((c >> 8) & 255) as f32,
            (c & 255) as f32,
        ],
    }
}
fn sky_out(v: &SkyV, p: usize) -> bool {
    match p {
        0 => v.y < 14.0,
        1 => v.y > 311.0,
        2 => v.x < 1380.0,
        3 => v.x > 2245.0,
        _ => false,
    }
}
fn sky_lerp(a: f32, b: f32, t: f32) -> f32 {
    (a as f64 - (a as f64 - b as f64) * (t as f64)) as f32
}
fn sky_cut(o: &SkyV, i: &SkyV, p: usize) -> SkyV {
    let (oc, ic, bound) = match p {
        0 => (o.y, i.y, 14.0f32),
        1 => (o.y, i.y, 311.0),
        2 => (o.x, i.x, 1380.0),
        3 => (o.x, i.x, 2245.0),
        _ => unreachable!(),
    };
    let t = ((oc as f64 - bound as f64) / (oc as f64 - ic as f64)) as f32;
    let mut z = SkyV {
        x: sky_lerp(o.x, i.x, t),
        y: sky_lerp(o.y, i.y, t),
        rhw: sky_lerp(o.rhw, i.rhw, t),
        uh: sky_lerp(o.uh, i.uh, t),
        vh: sky_lerp(o.vh, i.vh, t),
        ch: [0.0; 4],
    };
    for k in 0..4 {
        z.ch[k] = sky_lerp(o.ch[k], i.ch[k], t);
    }
    if p == 0 {
        z.y = 14.0
    } else if p == 1 {
        z.y = 311.0
    } else if p == 2 {
        z.x = 1380.0
    } else {
        z.x = 2245.0
    }
    z
}
fn sky_clip(mut poly: Vec<SkyV>) -> Vec<SkyV> {
    for p in [1usize, 0, 2, 3] {
        if !poly.iter().any(|v| sky_out(v, p)) {
            continue;
        }
        let mut out = Vec::new();
        let mut prev = *poly.last().unwrap();
        let mut po = sky_out(&prev, p);
        for cur in &poly {
            let co = sky_out(cur, p);
            if !co {
                if po {
                    out.push(sky_cut(&prev, cur, p));
                }
                out.push(*cur);
            } else if !po {
                out.push(sky_cut(&prev, cur, p));
            }
            prev = *cur;
            po = co;
        }
        poly = out;
        if poly.len() < 3 {
            return vec![];
        }
    }
    poly
}
fn sky_pack(v: &SkyV) -> [u32; 8] {
    let inv = (1.0f64 / v.rhw as f64) as f32;
    let u = (v.uh as f64 * inv as f64) as f32;
    let vv = (v.vh as f64 * inv as f64) as f32;
    let z = (0.2f32 as f64 * ((1.0f64 - v.rhw as f64) as f32) as f64) as f32;
    let mut c = [0u32; 4];
    for k in 0..4 {
        c[k] = ((v.ch[k] as f64 + 0.5).floor() as i64).clamp(0, 255) as u32;
    }
    [
        v.x.to_bits(),
        v.y.to_bits(),
        z.to_bits(),
        v.rhw.to_bits(),
        (c[0] << 24) | (c[1] << 16) | (c[2] << 8) | c[3],
        0,
        u.to_bits(),
        vv.to_bits(),
    ]
}
fn sky_world_arrays(bottom_y_bits: u32, top_y_bits: u32) -> (Vec<[f32; 3]>, Vec<[f32; 3]>) {
    let fx = -0.8035888671875f32;
    let fz = 0.581573486328125f32;
    let norm = ((fx as f64) * (fx as f64) + (fz as f64) * (fz as f64)).sqrt();
    let ux = (fx as f64 / norm) as f32;
    let uz = (fz as f64 / norm) as f32;
    let angle = (ux as f64).atan2(uz as f64) * 0.159154958f64;
    let v23 = (((angle + 0.5) as f32) as f64 + 0.22) as f32;
    let frac = ((v23 as f64 * 16.0) - 9.0) as f32;
    let vb = [
        (1200.0f64 * ux as f64) as f32,
        0.0f32,
        (1200.0f64 * uz as f64) as f32,
    ];
    let ax = -ux as f64;
    let az = -uz as f64;
    let bx = -ux as f64;
    let by = 1.0f64;
    let bz = -uz as f64;
    let cx = (-az) * by;
    let cy = az * bx - ax * bz;
    let cz = ax * by;
    let clen = (cx * cx + cy * cy + cz * cz).sqrt();
    let sd = [(cx / clen) as f32, (cy / clen) as f32, (cz / clen) as f32];
    let v27 = (((1200.0f64 * 6.283180236816406f64) as f32 as f64) * 0.0625) as f32;
    let step = [
        (sd[0] as f64 * v27 as f64) as f32,
        (sd[1] as f64 * v27 as f64) as f32,
        (sd[2] as f64 * v27 as f64) as f32,
    ];
    let va = [vb[0] + step[0], vb[1] + step[1], vb[2] + step[2]];
    let step2 = [va[0] - vb[0], va[1] - vb[1], va[2] - vb[2]];
    let seedx = vb[0] - (((8.0f64 + frac as f64) * (step2[0] as f64)) as f32);
    let seedz = vb[2] - (((8.0f64 + frac as f64) * (step2[2] as f64)) as f32);
    let bottom_y = f32::from_bits(bottom_y_bits);
    let top_y = f32::from_bits(top_y_bits);
    let dx = f32::from_bits(0x438a2408);
    let dz = f32::from_bits(0x43bee030);
    let mut bot = Vec::new();
    let mut top = Vec::new();
    let mut x = seedx;
    let mut z = seedz;
    for _ in 0..17 {
        bot.push([x, bottom_y, z]);
        top.push([x, top_y, z]);
        x += dx;
        z += dz;
    }
    (bot, top)
}
fn sky_project(world: &[[f32; 3]]) -> Vec<[f32; 4]> {
    let right = [
        0.5862345099449158f32,
        -3.725290298461914e-7f32,
        0.8100292682647705f32,
    ];
    let up = [
        0.1021728515625f32,
        0.991973876953125f32,
        -0.073944091796875f32,
    ];
    let fwd = [
        -0.8035888671875f32,
        0.12615966796875f32,
        0.581573486328125f32,
    ];
    let foc = -325.91259765625f32;
    let cx_screen = 1812.5f32;
    let cy_screen = 104.0f32;
    world
        .iter()
        .map(|w| {
            let d = [w[0] as f64, w[1] as f64, w[2] as f64];
            let dot = |a: &[f32; 3]| {
                (((a[0] as f64) * d[0]) + ((a[1] as f64) * d[1]) + ((a[2] as f64) * d[2])) as f32
            };
            let v13 = dot(&right);
            let v14 = dot(&up);
            let v15 = dot(&fwd);
            let rhw = (1.0f64 / v15 as f64) as f32;
            let xo = ((foc as f64) * (rhw as f64) * (v13 as f64) + (cx_screen as f64)) as f32;
            let yo = ((foc as f64) * (rhw as f64) * (v14 as f64) + (cy_screen as f64)) as f32;
            [xo, yo, v15, rhw]
        })
        .collect()
}
fn sky_raw_arrays(top_y_bits: u32, bottom_y_bits: u32) -> (Vec<[f32; 4]>, Vec<[f32; 4]>) {
    let (botw, topw) = sky_world_arrays(bottom_y_bits, top_y_bits);
    (sky_project(&botw), sky_project(&topw))
}
fn sky_pano_raw_arrays() -> (Vec<[f32; 4]>, Vec<[f32; 4]>, Vec<[f32; 4]>) {
    // R442: v72 low world y=-88.642097473..., v69 high y=241.357910156...
    let (v72w, v69w) = sky_world_arrays(0xc2b148c1, 0x43715ba0);
    let mut v70 = Vec::new();
    let mut v71 = Vec::new();
    for i in 0..16 {
        let v76 = [
            (v69w[i][0] - v72w[i][0]),
            (v69w[i][1] - v72w[i][1]),
            (v69w[i][2] - v72w[i][2]),
        ];
        let v77 = v76; // flt_7C8B20[i] == 1.0
        let mut p70 = [
            v72w[i][0] + v77[0],
            v72w[i][1] + v77[1],
            v72w[i][2] + v77[2],
        ];
        let p71 = [
            v72w[i + 1][0] + v77[0],
            v72w[i + 1][1] + v77[1],
            v72w[i + 1][2] + v77[2],
        ];
        let v76b = [p70[0] - p71[0], p70[1] - p71[1], p70[2] - p71[2]];
        let v77b = [
            v76b[0] * 0.009999999776482582f32,
            v76b[1] * 0.009999999776482582f32,
            v76b[2] * 0.009999999776482582f32,
        ];
        p70 = [p70[0] + v77b[0], p70[1] + v77b[1], p70[2] + v77b[2]];
        v70.push(p70);
        v71.push(p71);
    }
    (sky_project(&v72w), sky_project(&v70), sky_project(&v71))
}
fn sky_lower_draw(row: usize) -> Option<FormulaDraw> {
    if !(17..=31).contains(&row) {
        return None;
    }
    // Lower builder independently rounds world Y; bits recovered from its Unicorn
    // sub_4CA930 inputs: top=-8.64208984375, bottom=-1208.64208984375.
    let (bot, top) = sky_raw_arrays(0xc10a4600, 0xc497148c);
    let mut recs = Vec::new();
    for i in 0..16 {
        let mut rec = [[0u32; 8]; 4];
        let cols = [
            (top[i], 0u32, 0u32),
            (top[i + 1], 0x3f800000, 0),
            (bot[i + 1], 0x3f800000, 0x3f800000),
            (bot[i], 0, 0x3f800000),
        ];
        for (k, (p, u, v)) in cols.into_iter().enumerate() {
            rec[k] = [
                p[0].to_bits(),
                p[1].to_bits(),
                p[2].to_bits(),
                p[3].to_bits(),
                0xff667573,
                0,
                u,
                v,
            ];
        }
        recs.push(rec);
    }
    let map: [(usize, u8, u32, u8); 15] = [
        (4, 0, 2, 1),
        (5, 0, 2, 0),
        (5, 1, 1, 0),
        (6, 0, 2, 0),
        (6, 1, 1, 0),
        (7, 0, 2, 0),
        (7, 1, 1, 0),
        (8, 0, 2, 0),
        (8, 1, 1, 0),
        (9, 0, 2, 0),
        (9, 1, 1, 0),
        (10, 0, 2, 0),
        (10, 1, 1, 0),
        (11, 0, 1, 0),
        (11, 1, 2, 0),
    ];
    let (ri, tri, count, rot) = map[row - 17];
    let r = &recs[ri];
    let sel = if tri == 0 {
        [r[0], r[1], r[2]]
    } else {
        [r[0], r[2], r[3]]
    };
    let poly: Vec<SkyV> = sel.iter().map(|v| sky_v(v)).collect();
    let poly = sky_clip(poly);
    if poly.len() < 3 {
        return None;
    }
    let n = poly.len();
    let packed: Vec<[u32; 8]> = (0..n)
        .map(|k| sky_pack(&poly[(k + n - rot as usize) % n]))
        .collect();
    if count == 1 {
        return Some(FormulaDraw {
            indices: (0..3u32).collect(),
            vertices: packed,
        });
    }
    let verts = vec![
        packed[0], packed[1], packed[2], packed[0], packed[2], packed[3],
    ];
    Some(FormulaDraw {
        indices: (0..6u32).collect(),
        vertices: verts,
    })
}
fn sky_pano_edges_draw(row: usize) -> Option<FormulaDraw> {
    // R442 pure pano world->v72/v70/v71 projection. Pano vertex u/v bytes zero;
    // actual UV seeds come from record header +0x20.
    let (o1, o2, o3) = sky_pano_raw_arrays();
    // Each pano record uses v0=o2[i], v1=o3[i], v2=o1[i+1], v3=o1[i].
    let recs: Vec<Vec<[f32; 4]>> = vec![
        vec![o2[4], o3[4], o1[5], o1[4]],
        vec![o2[11], o3[11], o1[12], o1[11]],
    ];
    let (rec, tri, count, rot) = match row {
        32 => (&recs[0], 0u8, 2u32, 1u8),
        33 => (&recs[0], 1, 1, 0),
        40 => (&recs[1], 0, 1, 0),
        41 => (&recs[1], 1, 2, 1),
        _ => return None,
    };
    let uv = [
        0u32, 0, 0x3f800000, 0, 0x3f800000, 0x3f800000, 0, 0x3f800000,
    ];
    let raw: Vec<[u32; 8]> = (0..4)
        .map(|k| {
            [
                rec[k][0].to_bits(),
                rec[k][1].to_bits(),
                rec[k][2].to_bits(),
                rec[k][3].to_bits(),
                0xffffffff,
                0,
                uv[2 * k],
                uv[2 * k + 1],
            ]
        })
        .collect();
    let sel = if tri == 0 {
        vec![raw[0], raw[1], raw[2]]
    } else {
        vec![raw[0], raw[2], raw[3]]
    };
    let poly: Vec<SkyV> = sel.iter().map(|v| sky_v(v)).collect();
    let poly = sky_clip(poly);
    if poly.len() < 3 {
        return None;
    }
    let n = poly.len();
    let packed: Vec<[u32; 8]> = (0..n)
        .map(|k| sky_pack(&poly[(k + n - rot as usize) % n]))
        .collect();
    if count == 1 {
        return Some(FormulaDraw {
            indices: (0..3u32).collect(),
            vertices: packed,
        });
    }
    let verts = vec![
        packed[0], packed[1], packed[2], packed[0], packed[2], packed[3],
    ];
    Some(FormulaDraw {
        indices: (0..6u32).collect(),
        vertices: verts,
    })
}
fn sky_upper_draw(row: usize) -> Option<FormulaDraw> {
    if !(1..=15).contains(&row) {
        return None;
    }
    let (bot, top) = sky_raw_arrays(0x44a16b74, 0xc10a460a);
    const B0: [u32; 16] = [
        0xff8282a0, 0xff919196, 0xffa0a08c, 0xffafaf82, 0xffbebe78, 0xffcdcd6e, 0xffdcdc64,
        0xffdcdc64, 0xffcdcd6e, 0xffbebe78, 0xffafaf82, 0xffa0a08c, 0xff919196, 0xff8282a0,
        0xff7373aa, 0xff7373aa,
    ];
    const B3: [u32; 16] = [
        0xff919196, 0xffa0a08c, 0xffafaf82, 0xffbebe78, 0xffcdcd6e, 0xffdcdc64, 0xffdcdc64,
        0xffcdcd6e, 0xffbebe78, 0xffafaf82, 0xffa0a08c, 0xff919196, 0xff8282a0, 0xff7373aa,
        0xff7373aa, 0xff8282a0,
    ];
    let mut recs = Vec::new();
    for i in 0..16 {
        let mut rec = [[0u32; 8]; 4];
        rec[0] = [
            bot[i][0].to_bits(),
            bot[i][1].to_bits(),
            bot[i][2].to_bits(),
            bot[i][3].to_bits(),
            B0[i],
            0,
            0,
            0,
        ];
        rec[1] = [
            top[i][0].to_bits(),
            top[i][1].to_bits(),
            top[i][2].to_bits(),
            top[i][3].to_bits(),
            0xffa0a0c8,
            8,
            0x3f800000,
            0,
        ];
        rec[2] = [
            top[i + 1][0].to_bits(),
            top[i + 1][1].to_bits(),
            top[i + 1][2].to_bits(),
            top[i + 1][3].to_bits(),
            0xffa0a0c8,
            8,
            0x3f800000,
            0x3f800000,
        ];
        rec[3] = [
            bot[i + 1][0].to_bits(),
            bot[i + 1][1].to_bits(),
            bot[i + 1][2].to_bits(),
            bot[i + 1][3].to_bits(),
            B3[i],
            0,
            0,
            0x3f800000,
        ];
        recs.push(rec);
    }
    // journal row -> (record i, triangle ordering, count, cyclic alignment).
    let map: [(usize, u8, u32, u8); 15] = [
        (4, 1, 2, 2),
        (5, 0, 1, 0),
        (5, 1, 2, 1),
        (6, 0, 1, 0),
        (6, 1, 2, 1),
        (7, 0, 1, 0),
        (7, 1, 2, 1),
        (8, 0, 1, 0),
        (8, 1, 2, 1),
        (9, 0, 1, 0),
        (9, 1, 2, 1),
        (10, 0, 1, 0),
        (10, 1, 2, 1),
        (11, 0, 1, 0),
        (11, 1, 2, 0),
    ];
    let (ri, tri, count, rot) = map[row - 1];
    let r = &recs[ri];
    let sel = if tri == 0 {
        [r[0], r[1], r[2]]
    } else {
        [r[0], r[2], r[3]]
    };
    let poly: Vec<SkyV> = sel.iter().map(|v| sky_v(v)).collect();
    let poly = sky_clip(poly);
    if poly.len() < 3 {
        return None;
    }
    let n = poly.len();
    let packed: Vec<[u32; 8]> = (0..n)
        .map(|k| sky_pack(&poly[(k + n - rot as usize) % n]))
        .collect();
    if count == 1 {
        return Some(FormulaDraw {
            indices: indices(3),
            vertices: packed,
        });
    }
    let verts = vec![
        packed[0], packed[1], packed[2], packed[0], packed[2], packed[3],
    ];
    Some(FormulaDraw {
        indices: (0..6u32).collect(),
        vertices: verts,
    })
}

pub fn mirror_vertices(row: usize) -> Option<FormulaDraw> {
    if let Some(g) = sky_upper_draw(row) {
        return Some(g);
    }
    if let Some(g) = sky_pano_edges_draw(row) {
        return Some(g);
    }
    if let Some(g) = sky_lower_draw(row) {
        return Some(g);
    }
    if let Some(vertices) = mirror_lens_flare_sprites(row) {
        return Some(FormulaDraw {
            indices: indices(4),
            vertices,
        });
    }
    let (a, b) = sub_4d5b60_bezels();
    let vertices = match row {
        182 => a,
        183 => b,
        _ => return None,
    };
    Some(FormulaDraw {
        indices: indices(16),
        vertices,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::retail_hud_main_data as main_data;
    use crate::retail_hud_mirror_data as mirror_data;

    #[test]
    fn main_formula_rows_equal_journal_snapshot_7158_to_7162() {
        assert_eq!(main_data::DRAWS[169][0..5], [2, 748, 1122, 4, 6]);
        assert_eq!(main_data::DRAWS[170][0..5], [2, 752, 1128, 4, 6]);
        assert_eq!(main_data::DRAWS[171][0..5], [2, 756, 1134, 4, 6]);
        assert_eq!(main_data::DRAWS[172][0..5], [0, 760, 1140, 3, 3]);
        assert_eq!(main_data::DRAWS[173][0..5], [0, 763, 1143, 3, 3]);
        for row in 169..=173 {
            let g = main_vertices(row).expect("formula row");
            let d = main_data::DRAWS[row];
            let (fv, fi, nv, ni) = (d[1] as usize, d[2] as usize, d[3] as usize, d[4] as usize);
            assert_eq!(
                g.vertices,
                &main_data::VERTS[fv..fv + nv],
                "vertices row {row}"
            );
            assert_eq!(
                g.indices,
                &main_data::INDICES[fi..fi + ni],
                "indices row {row}"
            );
        }
    }

    #[test]
    fn main_formula_has_journal_evidence_words() {
        let q = main_vertices(169).unwrap().vertices;
        assert_eq!(
            q[0],
            [
                0x45598000, 0x44b36000, 0x37800080, 0x3f7fff00, 0xffffffff, 0, 0x3f300000,
                0x3b800000
            ]
        );
        assert_eq!(
            q[2],
            [
                0x456ff000, 0x44db6000, 0x37800080, 0x3f7fff00, 0xffffffff, 0, 0x3f800000,
                0x3e900000
            ]
        );
        let q2 = main_vertices(170).unwrap().vertices;
        let q3 = main_vertices(171).unwrap().vertices;
        assert_eq!(q2[0][0], 0x45698800); // 3736.5
        assert_eq!(q2[1][0], q3[0][0]); // 3781.5 is shared by 7159/7160
        assert_eq!((q3[0][0], q3[1][0]), (0x456c5800, 0x456f2800)); // 3781.5,3826.5
        let r = main_vertices(173).unwrap().vertices;
        for (got, (x, y)) in r.iter().zip([
            (0x455c11c9u32, 0x44ce78ed),
            (0x4565b5ac, 0x44c7c272),
            (0x45654a00, 0x44c5b598),
        ]) {
            assert_eq!(
                (got[0], got[1], got[4], got[6], got[7]),
                (x, y, 0xffff0000, 0, 0)
            );
        }
        let dark = main_vertices(172).unwrap().vertices;
        assert_eq!(dark[0][1], 0x44ce58ed);
        assert_eq!(dark[0][4], 0xff202020);
        assert_eq!(main_vertices(173).unwrap().indices, [0, 1, 2]);
    }

    #[test]
    fn mirror_lens_flare_rows_equal_journal_snapshot_7388_to_7391() {
        // Two pairs; true-retail RDC draws530..533. Shared UV template/index.
        let expect = [
            (
                0x44e1dd18u32,
                0x4291c8db,
                0x3e49cc37,
                0x3c702ef3,
                0x41193c00,
                0xffe0e027,
            ),
            (
                0x44e1dd18u32,
                0x4291c8db,
                0x3e49cc37,
                0x3c702ef3,
                0x41193c00,
                0xb7a1a11c,
            ),
            (
                0x44ed54b1u32,
                0x4297e022,
                0x3e498cd9,
                0x3c81fe1e,
                0x41193c00,
                0xffe0e027,
            ),
            (
                0x44ed54b1u32,
                0x4297e022,
                0x3e498cd9,
                0x3c81fe1e,
                0x41193c00,
                0xbda6a61c,
            ),
        ];
        for row in 178..=181 {
            let g = mirror_vertices(row).expect("mirror flare template");
            let d = mirror_data::DRAWS[row];
            let (fv, fi, nv, ni) = (d[1] as usize, d[2] as usize, d[3] as usize, d[4] as usize);
            assert_eq!((nv, ni), (4, 6));
            assert_eq!(
                g.vertices,
                &mirror_data::VERTS[fv..fv + nv],
                "vertices row {row}"
            );
            assert_eq!(
                g.indices,
                &mirror_data::INDICES[fi..fi + ni],
                "indices row {row}"
            );
            let (x, y, z, rhw, spec, color) = expect[row - 178];
            assert_eq!(g.vertices[0], [x, y, z, rhw, color, spec, 0, 0]);
            assert_eq!(g.vertices[1][6..8], [0x3f800000, 0]);
            assert_eq!(g.vertices[2][6..8], [0x3f800000, 0x3f800000]);
            assert_eq!(g.vertices[3][6..8], [0, 0x3f800000]);
            // all four corners share the degenerate point/colour/spec.
            assert!(g
                .vertices
                .iter()
                .all(|v| v[0..6] == [x, y, z, rhw, color, spec]));
        }
        assert!(mirror_vertices(177).is_none());
        assert!(mirror_vertices(184).is_none());
    }

    #[test]
    fn mirror_formula_rows_equal_journal_bezel_7392_7393() {
        assert_eq!(mirror_data::DRAWS[182], [33, 788, 972, 16, 24, 0, 255]);
        assert_eq!(mirror_data::DRAWS[183], [33, 804, 996, 16, 24, 0, 255]);
        for row in 182..=183 {
            let g = mirror_vertices(row).expect("formula row");
            let d = mirror_data::DRAWS[row];
            let (fv, fi, nv, ni) = (d[1] as usize, d[2] as usize, d[3] as usize, d[4] as usize);
            assert_eq!(
                g.vertices,
                &mirror_data::VERTS[fv..fv + nv],
                "vertices row {row}"
            );
            assert_eq!(
                g.indices,
                &mirror_data::INDICES[fi..fi + ni],
                "indices row {row}"
            );
        }
        let a = mirror_vertices(182).unwrap().vertices;
        assert_eq!(
            (a[0][0], a[0][1], a[0][6], a[0][7]),
            (0x44a8c000, 0, 0x3f070000, 0x3f010000)
        );
        assert_eq!((a[15][0], a[15][1]), (0x44a8c000, 0x43a40000));
        let b = mirror_vertices(183).unwrap().vertices;
        assert_eq!((b[0][0], b[0][1]), (0x44ac8000, 0));
        assert_eq!(b.len(), 16);
        assert_eq!(mirror_vertices(182).unwrap().indices.len(), 24);
    }

    #[test]
    fn additional_main_formula_rows_equal_journal_snapshot() {
        // journal6989/7155/7166/7177 panels, 7163 speedo, 7169..7176 bars.
        let rows = [
            0usize, 166, 174, 177, 180, 181, 182, 183, 184, 185, 186, 187, 188,
        ];
        for &row in &rows {
            let g = main_vertices(row).expect("formula row");
            let d = main_data::DRAWS[row];
            let (fv, fi, nv, ni) = (d[1] as usize, d[2] as usize, d[3] as usize, d[4] as usize);
            assert_eq!(
                g.vertices,
                &main_data::VERTS[fv..fv + nv],
                "vertices row {row}"
            );
            assert_eq!(
                g.indices,
                &main_data::INDICES[fi..fi + ni],
                "indices row {row}"
            );
        }
        // Journal6989 first/last words; row166/177/188 first words.
        assert_eq!(
            main_vertices(0).unwrap().vertices[0],
            [0, 0x42900000, 0x37800080, 0x3f7fff00, 0x2f007f00, 0, 0, 0]
        );
        assert_eq!(
            main_vertices(166).unwrap().vertices[0][0..5],
            [0x43ca8000, 0x42900000, 0x37800080, 0x3f7fff00, 0x5f10063f]
        );
        assert_eq!(
            main_vertices(177).unwrap().vertices[0][0..5],
            [0x454d2000, 0x41d80000, 0x37800080, 0x3f7fff00, 0xff100020]
        );
        assert_eq!(
            main_vertices(188).unwrap().vertices[15][0..2],
            [0x41d80000, 0x4506c000]
        );
        // Journal7163 speedo bg corners.
        let s = main_vertices(174).unwrap().vertices;
        assert_eq!(
            s[0][0..8],
            [
                0x45535000, 0x44db6000, 0x37800080, 0x3f7fff00, 0xffffffff, 0, 0x3f1d0000,
                0x3e920000
            ]
        );
        assert_eq!(s[2][0..2], [0x456f3000, 0x45067000]);
        // Journal7169 outline / 7170 zero-width fill /7169..7176 row y bits.
        let o = main_vertices(180).unwrap().vertices;
        assert_eq!(
            o[0][0..8],
            [
                0x454ed000, 0x428b8000, 0x37800080, 0x3f7fff00, 0xff0000ff, 0, 0x3f130000,
                0x3f650000
            ]
        );
        let f = main_vertices(181).unwrap().vertices;
        assert_eq!(f[0][4], 0xffff8010);
        assert_eq!(f[1][4], 0xffff0000);
        assert_eq!(f[0][0], f[1][0]); // zero-width fill at initial damage
        assert_eq!(
            [180usize, 182, 184, 186].map(|r| main_vertices(r).unwrap().vertices[0][1]),
            [0x428b8000, 0x43100000, 0x435a4000, 0x43924000]
        );
    }

    #[test]
    fn start_light_tail_formula_matches_journal_7394_to_7403() {
        assert!(tail_vertices(7393).is_none());
        assert!(tail_vertices(7404).is_none());
        let bg = tail_vertices(7394).unwrap();
        assert_eq!(bg.indices, [0, 1, 2, 0, 2, 3]);
        assert_eq!(
            bg.vertices[0],
            [0x447c0000, 0x44220000, 0x37800080, 0x3f7fff00, 0xff000000, 0, 0, 0]
        );
        assert_eq!(
            bg.vertices[1],
            [0x44ea0000, 0x44220000, 0x37800080, 0x3f7fff00, 0xff000000, 0, 0, 0]
        );
        for d in 7395u32..=7402 {
            let g = tail_vertices(d).unwrap();
            assert_eq!(g.vertices.len(), 8);
            assert_eq!(g.indices, [0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7]);
            // Each column pair has identical geometry; UV/color differs.
            let col = ((d - 7395) / 2) as usize;
            let first_x = match col {
                0 => 0x447c0000,
                1 => 0x44990000,
                2 => 0x44b40000,
                _ => 0x44cf0000,
            };
            assert_eq!(g.vertices[0][0], first_x);
            assert_eq!(g.vertices[0][1], 0x44220000); // y=648
            assert_eq!(
                g.vertices[6][0],
                match col {
                    0 => 0x44990000,
                    1 => 0x44b40000,
                    2 => 0x44cf0000,
                    _ => 0x44ea0000,
                }
            );
            assert_eq!(g.vertices[6][1], 0x44580000); // y=864
        }
        let white = tail_vertices(7395).unwrap().vertices;
        assert_eq!(
            white[0],
            [0x447c0000, 0x44220000, 0x37800080, 0x3f7fff00, 0xffffffff, 0, 0, 0x3f340000]
        );
        assert_eq!(white[6][6..8], [0, 0x3f730000]);
        let red = tail_vertices(7396).unwrap().vertices;
        assert_eq!(
            red[0],
            [
                0x447c0000, 0x44220000, 0x37800080, 0x3f7fff00, 0xffff0000, 0, 0x3e040000,
                0x3f340000
            ]
        );
        assert_eq!(red[5][6..8], [0x3e040000, 0x3f340000]);
        let green = tail_vertices(7402).unwrap().vertices;
        assert_eq!(green[0][4], 0xff00ff00);
        assert_eq!(green[0][6..8], [0x3e040000, 0x3f340000]);
        let go = tail_vertices(7403).unwrap();
        assert_eq!(go.indices, [0, 1, 2, 0, 2, 3]);
        assert_eq!(
            go.vertices[0],
            [0x44ad4000, 0x44190000, 0x37800080, 0x3f7fff00, 0xa0ff0000, 0, 0, 0]
        );
        assert_eq!(
            go.vertices[2],
            [
                0x44d5c000, 0x446a0000, 0x37800080, 0x3f7fff00, 0xa0ff0000, 0, 0x3f800000,
                0x3f800000
            ]
        );
    }

    #[test]
    fn start_light_lamp_mesh_is_one_96_index_draw() {
        let mesh = start_light_lamp_mesh();
        assert_eq!(mesh.vertices.len(), 64);
        assert_eq!(mesh.indices.len(), 96);
        assert_eq!(mesh.indices.len() / 3, 32);
        assert!(mesh
            .indices
            .iter()
            .all(|&i| (i as usize) < mesh.vertices.len()));
        // The index-expanded vertex stream must be bit-identical to the old
        // eight 12-index draws: merging changes only the draw count.
        let expanded: Vec<[u32; 8]> = mesh
            .indices
            .iter()
            .map(|&i| mesh.vertices[i as usize])
            .collect();
        let mut split: Vec<[u32; 8]> = Vec::new();
        for draw in 7395u32..=7402 {
            let g = tail_vertices(draw).unwrap();
            split.extend(g.indices.iter().map(|&i| g.vertices[i as usize]));
        }
        assert_eq!(expanded, split);
        // 96 traced vertices = the v4 draw536 vertexCount.
        assert_eq!(mesh.indices.len(), 96);
    }

    #[test]
    fn speedometer_needle_rows_equal_journal_snapshot_7164_7165() {
        // main rows175/176 = journal7164 dark /7165 red, rect2 at speed=0.
        assert_eq!(main_data::DRAWS[175][0..5], [0, 770, 1152, 3, 3]);
        assert_eq!(main_data::DRAWS[176][0..5], [0, 773, 1155, 3, 3]);
        for row in 175..=176 {
            let g = main_vertices(row).expect("speedo needle formula");
            let d = main_data::DRAWS[row];
            let (fv, fi, nv, ni) = (d[1] as usize, d[2] as usize, d[3] as usize, d[4] as usize);
            assert_eq!(
                g.vertices,
                &main_data::VERTS[fv..fv + nv],
                "vertices row {row}"
            );
            assert_eq!(
                g.indices,
                &main_data::INDICES[fi..fi + ni],
                "indices row {row}"
            );
        }
        let dark = main_vertices(175).unwrap();
        assert_eq!(dark.indices, [0, 1, 2]);
        assert_eq!(
            dark.vertices[0],
            [0x455a6c52, 0x4504a247, 0x37800080, 0x3f7fff00, 0xff202020, 0, 0, 0]
        );
        assert_eq!(dark.vertices[1][0..2], [0x45625035, 0x44f571e7]);
        assert_eq!(dark.vertices[2][0..2], [0x45616947, 0x44f42259]);
        let red = main_vertices(176).unwrap();
        assert_eq!(
            red.vertices[0],
            [0x455a6c52, 0x4504b247, 0x37800080, 0x3f7fff00, 0xffff0000, 0, 0, 0]
        );
        assert_eq!(red.vertices[1][0..2], [0x45625035, 0x44f591e7]);
        assert_eq!(red.vertices[2][0..2], [0x45616947, 0x44f44259]);
    }

    #[test]
    fn round729_speedometer_needle_from_captured_tick640_speed_matches_rdc() {
        // R725 tick640 state: racer0+0x43C = 0.15463373064994812
        // (`sub_4D3950` passes min(|field|, limit) to `sub_4D3A70`).
        let speed = 0.15463373064994812f32;
        let dark = speedometer_needle_row_draw(175, speed).unwrap();
        let red = speedometer_needle_row_draw(176, speed).unwrap();
        // RDC tick640 event 1128 (first 6 of 30 vertices, R725 VB ring 29502),
        // pixel space = Rvx::from_clip of the ring's NDC x/y at 3840x2160.
        // The ring stores NDC, so the px conversion differs by <= 2 ULP.
        let fd = |b: u32| f32::from_bits(b);
        let want_dark = [
            (3493.83837890625f32, 2121.461181640625f32),
            (3621.063720703125, 1963.665283203125),
            (3606.696044921875, 1953.0899658203125),
        ];
        let want_red = [
            (3493.83837890625, 2122.461181640625),
            (3621.063720703125, 1964.665283203125),
            (3606.696044921875, 1954.08984375),
        ];
        for (i, (x, y)) in want_dark.iter().enumerate() {
            assert!((fd(dark.vertices[i][0]) - x).abs() < 1e-3, "dark {i} x");
            assert!((fd(dark.vertices[i][1]) - y).abs() < 1e-3, "dark {i} y");
            assert!(
                (fd(red.vertices[i][0]) - want_red[i].0).abs() < 1e-3,
                "red {i} x"
            );
            assert!(
                (fd(red.vertices[i][1]) - want_red[i].1).abs() < 1e-3,
                "red {i} y"
            );
        }
        assert_eq!(dark.vertices[0][4], 0xff20_2020);
        assert_eq!(red.vertices[0][4], 0xffff_0000);
        // tick451 (speed 0) must still equal the journal snapshot rows.
        for row in 175..=176 {
            assert_eq!(
                speedometer_needle_row_draw(row, 0.0).unwrap().vertices,
                main_vertices(row).unwrap().vertices
            );
        }
    }

    #[test]
    fn round729_marker_centers_from_captured_tick640_positions_match_rdc() {
        // R725 tick640 racer+0x08 X/Z (overlay tick451_racers[0..8].pos).
        let xz: [(f32, f32); 8] = [
            (-80.63130950927734, 64.83673095703125),
            (-58.82895278930664, 45.74525451660156),
            (-44.36368942260742, 37.70556640625),
            (-35.9272575378418, 28.93257713317871),
            (-24.9736270904541, 23.297475814819336),
            (-16.958887100219727, 13.954656600952148),
            (-3.9240639209747314, 6.992604732513428),
            (5.527067184448242, -3.3788208961486816),
        ];
        let c = sub_4dba60_centers_xz_rot(&xz, 1.0, 0.0);
        // RDC tick640 event 1118 = the 8 slot217 marker quads (center of
        // each 45/63 px quad), racer order 1..7,0.
        let want: [(f32, f32); 8] = [
            (332.52197, 266.11760),
            (337.08853, 270.11636),
            (340.11830, 271.80029),
            (341.88533, 273.63782),
            (344.17960, 274.81810),
            (345.85830, 276.77496),
            (348.58847, 278.23319),
            (350.56802, 280.40552),
        ];
        for i in 0..8 {
            assert!(
                (c[i].0 - want[i].0).abs() < 5e-4,
                "center {i} x {} vs {}",
                c[i].0,
                want[i].0
            );
            assert!(
                (c[i].1 - want[i].1).abs() < 5e-4,
                "center {i} y {} vs {}",
                c[i].1,
                want[i].1
            );
        }
    }

    #[test]
    fn marker_rows_equal_journal_snapshot_7147_to_7154() {
        // Rows158..165 = journal7147..7154, tex217 (snapshot texture class3).
        let color_by_row = [
            0xffeefbffu32,
            0xffff0c00,
            0xffffd101,
            0xff181818,
            0xffe9f3ff,
            0xff4c57ff,
            0xffffd100,
            0xfff1fbff,
        ];
        for row in 158..=165 {
            let g = main_vertices(row).expect("marker formula");
            let d = main_data::DRAWS[row];
            assert_eq!(d[0], 3); // TEX_MARKER_SLOT217
            assert_eq!((d[3], d[4]), (4, 6));
            let (fv, fi, nv, ni) = (d[1] as usize, d[2] as usize, d[3] as usize, d[4] as usize);
            assert_eq!(
                g.vertices,
                &main_data::VERTS[fv..fv + nv],
                "vertices row {row}"
            );
            assert_eq!(
                g.indices,
                &main_data::INDICES[fi..fi + ni],
                "indices row {row}"
            );
            assert!(g.vertices.iter().all(|v| v[4] == color_by_row[row - 158]));
            assert_eq!(g.vertices[0][6..8], [0x3c800000, 0x3c800000]);
            assert_eq!(g.vertices[2][6..8], [0x3f7c0000, 0x3f7c0000]);
        }
        // Explicit journal7147 (racer1,60px) and7148 (racer2) boundary words.
        let a = main_vertices(158).unwrap().vertices;
        assert_eq!(a[0][0..2], [0x427fbae4, 0x4331b595]);
        assert_eq!(a[1][0..2], [0x42f7dd72, 0x4331b595]);
        assert_eq!(a[2][0..2], [0x42f7dd72, 0x436db595]);
        let last = main_vertices(165).unwrap().vertices; // racer0,84px
        assert_eq!(last[0][0..2], [0x424b38f8, 0x43288e80]);
        assert_eq!(last[2][0..2], [0x4306ce3e, 0x437c8e80]);
        // Centers at f32 exact: racer1 (93.93251,207.70930), racer0 (92.80563,210.55664).
        let c = sub_4dba60_centers();
        assert_eq!(
            (c[1].0.to_bits(), c[1].1.to_bits()),
            (0x42bbdd72, 0x434fb595)
        );
        assert_eq!(
            (c[0].0.to_bits(), c[0].1.to_bits()),
            (0x42b99c7c, 0x43528e80)
        );
    }

    #[test]
    fn marker_sizes_follow_hud_canvas_width_state() {
        // Round665: sub_4DDF90 flt_81A5F8=flt_81A5FC=W*10/640 (opponents)
        // and flt_81A5E8=flt_81A5EC=W*14/640 (player), with W=dword_853A98.
        // journal1455/pairfinal W=3840 -> 60/84 px; the tick451 v4 oracle
        // has 45/63 px -> W=2880 (45*640/10 = 63*640/14 = 2880).
        let f = f32::from_bits;
        for (w, opp, pl) in [(3840.0f32, 60.0f32, 84.0f32), (2880.0, 45.0, 63.0)] {
            let m = main_vertices_with_hud_width(158, w).unwrap().vertices;
            assert_eq!(f(m[1][0]) - f(m[0][0]), opp, "opponent width at W={w}");
            assert_eq!(f(m[2][1]) - f(m[0][1]), opp, "opponent height at W={w}");
            let p = main_vertices_with_hud_width(165, w).unwrap().vertices;
            assert_eq!(f(p[1][0]) - f(p[0][0]), pl, "player width at W={w}");
            assert_eq!(f(p[2][1]) - f(p[0][1]), pl, "player height at W={w}");
            // Centers are independent of W (sub_4DBA60 uses flt_81A588 etc.).
            let c = sub_4dba60_centers();
            assert_eq!((f(m[0][0]) + f(m[1][0])) * 0.5, c[1].0);
            assert_eq!((f(p[0][0]) + f(p[1][0])) * 0.5, c[0].0);
        }
        // Default (no state) keeps the journal snapshot exactly.
        assert_eq!(
            main_vertices(158).unwrap().vertices,
            main_vertices_with_hud_width(158, 3840.0).unwrap().vertices
        );
    }

    #[test]
    fn font_rows_equal_journal_snapshot_7180_to_7209() {
        // Rows191..220 = journal7180..7209: 201 glyph quads (804 vertices /402 tris).
        let mut total_vertices = 0usize;
        for row in 191..=220 {
            let g = main_vertices(row).expect("FFN640 text formula");
            let d = main_data::DRAWS[row];
            let (fv, fi, nv, ni) = (d[1] as usize, d[2] as usize, d[3] as usize, d[4] as usize);
            assert_eq!(g.vertices.len(), nv, "nv row {row}");
            assert_eq!(
                g.vertices,
                &main_data::VERTS[fv..fv + nv],
                "vertices row {row}"
            );
            assert_eq!(
                g.indices,
                &main_data::INDICES[fi..fi + ni],
                "indices row {row}"
            );
            assert!(g.vertices.iter().all(|v| v[2] == 0 && v[3] == 0x3f7fff58));
            total_vertices += nv;
        }
        assert_eq!(total_vertices, 804);
        // Journal7180 = "LAP": first glyph L at x/y bits from 640.FFN metric.
        let lap = main_vertices(191).unwrap().vertices;
        assert_eq!(
            lap[0],
            [0x42100000, 0x4157fff0, 0, 0x3f7fff58, 0xff084ac6, 0, 0x3ede0000, 0x3e640000]
        );
        assert_eq!(lap[1][0], 0x42939994); // x1 = 36 + 14*2.699996948
        assert_eq!(lap[2][1], 0x42786654); // y1 = 5*scale + 18*scale
                                           // Journal7192 = "Wild 1": space is non-drawing but its advance=6 units shifts '1'.
        let wild = main_vertices(203).unwrap().vertices;
        assert_eq!(wild.len(), 20); // five glyphs; space draws no quad
        assert_eq!(wild[16][0], 0x43070000); // x0 of final '1' = 135.0
        assert_eq!(wild[16][4], 0xffffd100);
        // Journal7193 dashes and7194 "Sleepy" have different colors but same row baseline.
        assert_eq!(main_vertices(204).unwrap().vertices.len(), 48);
        assert_eq!(main_vertices(195).unwrap().vertices[0][4], 0xffc0c0c0);
        assert_eq!(main_vertices(205).unwrap().vertices[0][4], 0xff4c57ff);
        assert_eq!(main_vertices(204).unwrap().vertices[0][4], 0xffa01010);
    }

    #[test]
    fn atlas_panel_rows_equal_journal_snapshot_6990_6991_and_friends() {
        // Rows1/2,167/168,178/179,189/190 = journal6990/6991,7156/7157,
        // 7167/7168,7178/7179: sub_4D2960 second/third atlas blocks.
        let rows = [1usize, 2, 167, 168, 178, 179, 189, 190];
        for &row in &rows {
            let g = main_vertices(row).expect("atlas formula row");
            let d = main_data::DRAWS[row];
            let (fv, fi, nv, ni) = (d[1] as usize, d[2] as usize, d[3] as usize, d[4] as usize);
            assert_eq!((nv, ni), (16, 24));
            assert_eq!(d[0], 2); // atlas slot219 texture class
            assert_eq!(
                g.vertices,
                &main_data::VERTS[fv..fv + nv],
                "vertices row {row}"
            );
            assert_eq!(
                g.indices,
                &main_data::INDICES[fi..fi + ni],
                "indices row {row}"
            );
            assert!(g.vertices.iter().all(|v| v[4] == 0xffff_ffff));
        }
        // Journal6990 second-block first/last raw words.
        let s = main_vertices(1).unwrap().vertices;
        assert_eq!(
            s[0],
            [0, 0, 0x37800080, 0x3f7fff00, 0xffffffff, 0, 0x3efc0000, 0x3f070000]
        );
        assert_eq!(s[1][0..2], [0x41d80000, 0]);
        assert_eq!(s[15][0..2], [0, 0x440b8000]);
        // Journal6991 third-block reordered/interior ring.
        let t = main_vertices(2).unwrap().vertices;
        assert_eq!(
            t[0],
            [0x41d80000, 0, 0x37800080, 0x3f7fff00, 0xffffffff, 0, 0x3f030000, 0x3f070000]
        );
        assert_eq!(t[1][0..2], [0x43b88000, 0]);
        assert_eq!(t[4][0..2], [0x41d80000, 0x4404c000]);
        assert_eq!(t[6][0..2], [0x43b88000, 0x440b8000]);
        assert_eq!(t[12][0..2], [0x43b88000, 0x41d80000]);
        assert_eq!(t[15][0..2], [0x43b88000, 0x4404c000]);
    }

    #[test]
    fn green_grid_rows_equal_journal_snapshot_6992_to_7009() {
        // Journal-affine geometry only (builder code is UNKNOWN), rows3..20.
        let mut nv = 0usize;
        for row in 3..=20 {
            let g = main_vertices(row).expect("green grid row");
            let d = main_data::DRAWS[row];
            let (fv, fi, n, ni) = (d[1] as usize, d[2] as usize, d[3] as usize, d[4] as usize);
            assert_eq!((n, ni), (4, 6));
            assert_eq!(
                g.vertices,
                &main_data::VERTS[fv..fv + n],
                "vertices row {row}"
            );
            assert_eq!(
                g.indices,
                &main_data::INDICES[fi..fi + ni],
                "indices row {row}"
            );
            assert!(g
                .vertices
                .iter()
                .all(|v| v[4] == 0xff00_5000 && v[6] == 0 && v[7] == 0));
            nv += n;
        }
        assert_eq!(nv, 72);
        // Vertical i=0 (journal6992).
        let v = main_vertices(3).unwrap().vertices;
        assert_eq!(
            v[0],
            [0x41f20000, 0x42a20000, 0x37800080, 0x3f7fff00, 0xff005000, 0, 0, 0]
        );
        assert_eq!(v[1][0..2], [0x41f20000, 0x44028000]);
        assert_eq!(v[2][0..2], [0x420b0000, 0x44028000]);
        assert_eq!(v[3][0..2], [0x420b0000, 0x42a20000]);
        // Vertical i=7 (journal6999): xL359.25,xR363.75.
        assert_eq!(
            main_vertices(10).unwrap().vertices[2][0..2],
            [0x43b5e000, 0x44028000]
        );
        // Horizontal j=0 (journal7000): bottom105.25, top100.75, x9..387.
        let h = main_vertices(11).unwrap().vertices;
        assert_eq!(
            h[0],
            [0x41100000, 0x42d28000, 0x37800080, 0x3f7fff00, 0xff005000, 0, 0, 0]
        );
        assert_eq!(h[1][0..2], [0x43c18000, 0x42d28000]);
        assert_eq!(h[2][0..2], [0x43c18000, 0x42c98000]);
        assert_eq!(h[3][0..2], [0x41100000, 0x42c98000]);
        // Horizontal j=9 (journal7009): bottom501.25, top496.75.
        let last = main_vertices(20).unwrap().vertices;
        assert_eq!(last[0][0..2], [0x41100000, 0x43faa000]);
        assert_eq!(last[2][0..2], [0x43c18000, 0x43f86000]);
        assert!(main_vertices(2).is_some()); // row2 atlas still present
    }

    /// Round 666: vulkana `sub_10037F80` returns H/480 only for the two
    /// minimap callers (0x4DE8DF grid, 0x4EC6D7 route) with
    /// `Display/Widescreen` (byte_11095ACD) set; otherwise 1.0.
    #[test]
    fn retail_drawlinemesh_half_width_matches_vulkana_10037f80() {
        assert_eq!(retail_drawlinemesh_half_width(true, 2160.0), 4.5);
        assert_eq!(retail_drawlinemesh_half_width(true, 1080.0), 2.25);
        assert_eq!(retail_drawlinemesh_half_width(false, 2160.0), 1.0);
        assert_eq!(retail_drawlinemesh_half_width(true, 480.0), 1.0);
        assert_eq!(retail_drawlinemesh_half_width(true, 0.0), 1.0);
    }

    /// Round 666: `sub_10037FD0` offsets the quad corners by ±half_width, so
    /// the tick451 v4 draw477 grid (x=28..37 at i=0, y=98.5..107.5 at j=0)
    /// is 9px wide: 2 * (2160/480), not journal1455's halved 4.5px.
    #[test]
    fn minimap_grid_uses_retail_driver_half_width_4_5_at_2160() {
        // Vertical i=0: x = 32.5 ± 4.5, y = 81..522.
        let g = main_vertices_with_hud_state(3, 3840.0, 4.5).unwrap();
        assert_eq!(g.vertices[0][0], 28.0f32.to_bits());
        assert_eq!(g.vertices[2][0], 37.0f32.to_bits());
        assert_eq!(g.vertices[0][1], 81.0f32.to_bits());
        assert_eq!(g.vertices[1][1], 522.0f32.to_bits());
        // Horizontal j=0: y = 103 ± 4.5, x = 9..387.
        let h = main_vertices_with_hud_state(11, 3840.0, 4.5).unwrap();
        assert_eq!(h.vertices[0][1], 107.5f32.to_bits());
        assert_eq!(h.vertices[2][1], 98.5f32.to_bits());
        // All 18 quads: centreline fixed, width 4.5 -> 9, other words equal.
        for row in 3..=20 {
            let old = main_vertices(row).unwrap();
            let new = main_vertices_with_hud_state(row, 3840.0, 4.5).unwrap();
            let axis = if row < 11 { 0 } else { 1 };
            let f = |v: &[u32; 8], k: usize| f32::from_bits(v[k]);
            let span = |q: &[[u32; 8]]| {
                let lo = q.iter().map(|v| f(v, axis)).fold(f32::INFINITY, f32::min);
                let hi = q
                    .iter()
                    .map(|v| f(v, axis))
                    .fold(f32::NEG_INFINITY, f32::max);
                (lo, hi)
            };
            let (olo, ohi) = span(&old.vertices);
            let (nlo, nhi) = span(&new.vertices);
            assert!((ohi - olo - 4.5).abs() < 1e-5, "journal width row {row}");
            assert!((nhi - nlo - 9.0).abs() < 1e-5, "retail width row {row}");
            assert_eq!(olo + ohi, nlo + nhi, "centre row {row}");
            for k in 0..4 {
                assert_eq!(old.vertices[k][2..], new.vertices[k][2..], "row {row} v{k}");
            }
        }
    }

    /// Round 666: route loop + finish bar scale about the same centreline as
    /// journal1455 (2.25 -> 4.5 half-width, total 4.5 -> 9px at 2160).
    #[test]
    fn minimap_route_ribbons_use_retail_driver_half_width_4_5_at_2160() {
        let centers = map_route_centers();
        let f = |v: &[u32; 8], k: usize| f32::from_bits(v[k]);
        for row in 21..=156 {
            let old = main_vertices(row).unwrap();
            let new = main_vertices_with_hud_state(row, 3840.0, 4.5).unwrap();
            let mid = |q: &[[u32; 8]]| {
                (
                    (f(&q[0], 0) + f(&q[3], 0)) * 0.5,
                    (f(&q[0], 1) + f(&q[3], 1)) * 0.5,
                )
            };
            let (mo, mn) = (mid(&old.vertices), mid(&new.vertices));
            let c = centers[row - 21];
            assert!((mo.0 - c.0).abs() < 2e-4 && (mo.1 - c.1).abs() < 2e-4);
            assert!((mo.0 - mn.0).abs() < 1e-3 && (mo.1 - mn.1).abs() < 1e-3);
            let hw = |q: &[[u32; 8]], m: (f32, f32)| {
                let dx = f(&q[0], 0) - m.0;
                let dy = f(&q[0], 1) - m.1;
                (dx * dx + dy * dy).sqrt()
            };
            assert!((hw(&old.vertices, mo) - 2.25).abs() < 2e-3);
            assert!((hw(&new.vertices, mn) - 4.5).abs() < 4e-3);
            for k in 0..4 {
                assert_eq!(old.vertices[k][2..], new.vertices[k][2..]);
            }
        }
        // Finish bar uses the same ±half_width ribbon about VRoad0.
        let old = main_vertices(157).unwrap();
        let new = main_vertices_with_hud_state(157, 3840.0, 4.5).unwrap();
        let d = |q: &[[u32; 8]]| {
            let dx = f(&q[0], 0) - f(&q[3], 0);
            let dy = f(&q[0], 1) - f(&q[3], 1);
            (dx * dx + dy * dy).sqrt()
        };
        assert!((d(&old.vertices) - 4.5).abs() < 2e-3);
        assert!((d(&new.vertices) - 9.0).abs() < 4e-3);
        for k in 0..4 {
            assert_eq!(old.vertices[k][2..], new.vertices[k][2..]);
        }
    }

    /// Round669: run8 tick451 minimap state is view mode 1 (small north-up,
    /// HUD slot 0 `+0x4C` dword +19 = `sub_4DDF90`'s `a3`).  Modes 1/3 take
    /// the unrotated branch of `sub_4DBA60`/`sub_4DC790`, so the route,
    /// finish bar and the eight slot217 markers are the plain unrotated
    /// formula.  Expected words are the run8 tick451 v4 oracle
    /// (primary_seq3720_tick451.bin) draw477/draw478 rows, converted to the
    /// formula's 3840x2160 design coordinates (`(ndc+1)*1920/1080`).
    #[test]
    fn run8_north_up_minimap_route_and_markers_match_v4_words() {
        assert!(!minimap_north_up(0));
        assert!(minimap_north_up(1));
        assert!(!minimap_north_up(2));
        assert!(minimap_north_up(3));

        // draw477 first route segment (v4 108,109,110,113; the v4 buffer is
        // the THRASH 6-vertex expansion [0,1,2,0,2,3] of the 4-vertex quad).
        let r0 = main_vertices_with_hud_state_and_map(21, 2880.0, 4.5, true).unwrap();
        assert_eq!(r0.vertices[0][0..2], [0x43ad4523, 0x438d74d7]);
        assert_eq!(r0.vertices[1][0..2], [0x43b0600d, 0x438fc29f]);
        assert_eq!(r0.vertices[2][0..2], [0x43b30e79, 0x438c2575]);
        assert_eq!(r0.vertices[3][0..2], [0x43aff38f, 0x4389d7ad]);
        // Last route segment (v4 918,919,920,923).
        let rl = main_vertices_with_hud_state_and_map(156, 2880.0, 4.5, true).unwrap();
        assert_eq!(rl.vertices[0][0..2], [0x43aa8042, 0x438b4cf9]);
        assert_eq!(rl.vertices[1][0..2], [0x43ad3a6e, 0x438d6cb4]);
        assert_eq!(rl.vertices[2][0..2], [0x43affe44, 0x4389dfd0]);
        assert_eq!(rl.vertices[3][0..2], [0x43ad4418, 0x4387c015]);
        // finish bar row 157 (v4 924,925,926,929).
        let fb = main_vertices_with_hud_state_and_map(157, 2880.0, 4.5, true).unwrap();
        assert_eq!(fb.vertices[0][0..2], [0x43ad62bb, 0x4390edac]);
        assert_eq!(fb.vertices[1][0..2], [0x43b366bb, 0x43891dac]);
        assert_eq!(fb.vertices[2][0..2], [0x43afd5f7, 0x43865ed8]);
        assert_eq!(fb.vertices[3][0..2], [0x43a9d1f7, 0x438e2ed8]);
        // draw478 row158 = racer_order[0] = racer1, W=2880 (45px square):
        // 4-vertex formula is UL,UR,LR,LL = v4 [0,1,2,5].
        let m0 = main_vertices_with_hud_state_and_map(158, 2880.0, 4.5, true).unwrap();
        assert_eq!(m0.vertices[0][0..2], [0x439bd747, 0x43761e26]);
        assert_eq!(m0.vertices[1][0..2], [0x43b25747, 0x43761e26]);
        assert_eq!(m0.vertices[2][0..2], [0x43b25747, 0x43918f13]);
        assert_eq!(m0.vertices[3][0..2], [0x439bd747, 0x43918f13]);
        // row165 = racer0 (the 63px player marker), v4 [42,43,44,47].
        let m7 = main_vertices_with_hud_state_and_map(165, 2880.0, 4.5, true).unwrap();
        assert_eq!(m7.vertices[0][0..2], [0x43967c0a, 0x436a9450]);
        assert_eq!(m7.vertices[1][0..2], [0x43b5fc0a, 0x436a9450]);
        assert_eq!(m7.vertices[2][0..2], [0x43b5fc0a, 0x4394ca28]);
        assert_eq!(m7.vertices[3][0..2], [0x43967c0a, 0x4394ca28]);

        // Heading-up modes (0/2, `map_north_up=false`) keep the R505/journal
        // snapshot words (journal1455 uses W=3840 and the node-1065 heading).
        assert_eq!(
            main_vertices_with_hud_state_and_map(21, 3840.0, 2.25, false)
                .unwrap()
                .vertices,
            main_vertices(21).unwrap().vertices
        );
        assert_eq!(
            main_vertices_with_hud_state_and_map(158, 3840.0, 2.25, false)
                .unwrap()
                .vertices,
            main_vertices(158).unwrap().vertices
        );
    }

    /// Round 685: the tick451 v4 marker words are the game-side W=3840
    /// (84/60 px) quads after the retail driver `sub_10039380` centre shrink
    /// `(H/480)/(W/640)` = 0.75 -> 63/45.  The old W=2880 value is the same
    /// final geometry (scale 1.0), not a second game-side width.
    #[test]
    fn round685_driver_marker_shrink_from_w3840_equals_tick451_words() {
        let s = marker_driver_scale(3840.0);
        assert!((s - 0.75).abs() < 1e-6, "scale {s}");
        assert_eq!(marker_driver_scale(2880.0), 1.0);
        let f = f32::from_bits;
        for (row, px) in [(158u32, 45.0f32), (165, 63.0)] {
            let shrunk = main_vertices_with_hud_state_and_map_and_driver_scale(
                row as usize,
                3840.0,
                4.5,
                true,
                s,
                None,
            )
            .unwrap();
            let oracle =
                main_vertices_with_hud_state_and_map(row as usize, 2880.0, 4.5, true).unwrap();
            assert_eq!(shrunk.vertices, oracle.vertices, "row {row}");
            assert_eq!(f(shrunk.vertices[1][0]) - f(shrunk.vertices[0][0]), px);
            assert_eq!(f(shrunk.vertices[2][1]) - f(shrunk.vertices[0][1]), px);
        }
        // The game-side formula (journal1455) still has 60/84 at W=3840;
        // the shrink is the driver stage, not a change of sub_4DDF90's W.
        let journal = main_vertices_with_hud_state_and_map(158, 3840.0, 2.25, false).unwrap();
        assert_eq!(journal.vertices, main_vertices(158).unwrap().vertices);
        assert_eq!(f(journal.vertices[1][0]) - f(journal.vertices[0][0]), 60.0);
    }

    #[test]
    fn map_route_loop_rows_equal_journal_snapshot_7010_to_7145() {
        // 136 closed ribbon segments from VRoad every8th ref_pt via sub4DC260/sub4DC790.
        let centers = map_route_centers();
        assert_eq!(
            centers[0],
            (f32::from_bits(0x42bc7f99), f32::from_bits(0x433d43f3))
        );
        assert_eq!(
            centers[1],
            (f32::from_bits(0x42bd15d9), f32::from_bits(0x433589c0))
        );
        assert_eq!(
            centers[2],
            (f32::from_bits(0x42bd5839), f32::from_bits(0x432dce7b))
        );
        let mut nv = 0usize;
        for row in 21..=156 {
            let g = main_vertices(row).expect("map route loop row");
            let d = main_data::DRAWS[row];
            let (fv, fi, n, ni) = (d[1] as usize, d[2] as usize, d[3] as usize, d[4] as usize);
            assert_eq!((n, ni), (4, 6));
            assert_eq!(
                g.vertices,
                &main_data::VERTS[fv..fv + n],
                "vertices row {row}"
            );
            assert_eq!(
                g.indices,
                &main_data::INDICES[fi..fi + ni],
                "indices row {row}"
            );
            assert!(g
                .vertices
                .iter()
                .all(|v| v[4] == 0xffff_ffff && v[6] == 0 && v[7] == 0));
            nv += n;
        }
        assert_eq!(nv, 544);
        // Journal7010 first/last raw screen words.
        let first = main_vertices(21).unwrap().vertices;
        assert_eq!(
            first[0][0..5],
            [0x42c0fec5, 0x433d59cf, 0x37800080, 0x3f7fff00, 0xffffffff]
        );
        assert_eq!(first[1][0..2], [0x42c19505, 0x43359f9c]);
        assert_eq!(first[2][0..2], [0x42b896ad, 0x433573e4]);
        assert_eq!(first[3][0..2], [0x42b8006d, 0x433d2e17]);
        // Last loop segment journal7145.
        let last = main_vertices(156).unwrap().vertices;
        assert_eq!(last[0][0..2], [0x42c02492, 0x43444dc3]);
        assert_eq!(last[2][0..2], [0x42b801c3, 0x433d20a9]);
    }

    #[test]
    fn map_route_finish_bar_matches_journal_snapshot_7146() {
        let g = main_vertices(157).expect("finish bar formula");
        let d = main_data::DRAWS[157];
        let (fv, fi, n, ni) = (d[1] as usize, d[2] as usize, d[3] as usize, d[4] as usize);
        assert_eq!((n, ni), (4, 6));
        assert_eq!(g.vertices, &main_data::VERTS[fv..fv + n]);
        assert_eq!(g.indices, &main_data::INDICES[fi..fi + ni]);
        assert!(g
            .vertices
            .iter()
            .all(|v| v[4] == 0xffff_ffff && v[6] == 0 && v[7] == 0));
        // Journal7146 ribbon vertices (surface endpoints incl +/-2.25px width).
        assert_eq!(
            g.vertices[0][0..5],
            [0x42d07068, 0x433b91a7, 0x37800080, 0x3f7fff00, 0xffffffff]
        );
        assert_eq!(g.vertices[1][0..2], [0x42a90f50, 0x433a780b]);
        assert_eq!(g.vertices[2][0..2], [0x42a88eca, 0x433ef63f]);
        assert_eq!(g.vertices[3][0..2], [0x42cfefe2, 0x43400fdb]);
        assert_eq!(map_route_finish_bar(156, 2.25), None);
        assert_eq!(map_route_finish_bar(158, 2.25), None);
    }

    #[test]
    fn formula_rows_leave_other_hud_rows_untouched() {
        assert!(main_vertices(222).is_none()); // out of HUD main range
        assert!(mirror_vertices(0).is_none());
        assert!(mirror_vertices(177).is_none());
        assert!(mirror_vertices(184).is_none());
        assert_eq!(main_data::DRAW_COUNT, 221);
        assert_eq!(mirror_data::DRAW_COUNT, 184);
        // All 221 main rows are now formula-backed (220 + finish bar row157).
        assert_eq!(
            (0..main_data::DRAW_COUNT)
                .filter(|&r| main_vertices(r).is_some())
                .count(),
            221
        );
        // Mirror formula rows: upper+lower sky 30 + pano edges 4 + 4 lens-flare + 2 bezels.
        assert_eq!(
            (0..mirror_data::DRAW_COUNT)
                .filter(|&r| mirror_vertices(r).is_some())
                .count(),
            40
        );
    }
    #[test]
    fn mirror_sky_lower_rows17_to_31_match_journal_full_raw_u32() {
        for row in 17..=31 {
            let g = mirror_vertices(row).expect("lower sky formula row");
            let d = mirror_data::DRAWS[row];
            let (fv, fi, nv, ni) = (d[1] as usize, d[2] as usize, d[3] as usize, d[4] as usize);
            assert_eq!(
                g.vertices,
                &mirror_data::VERTS[fv..fv + nv],
                "vertices row {row}"
            );
            assert_eq!(
                g.indices,
                &mirror_data::INDICES[fi..fi + ni],
                "indices row {row}"
            );
        }
    }

    #[test]
    fn mirror_sky_pano_edges_rows32_33_40_41_match_journal_full_raw_u32() {
        for row in [32usize, 33, 40, 41] {
            let g = mirror_vertices(row).expect("pano edge formula row");
            let d = mirror_data::DRAWS[row];
            let (fv, fi, nv, ni) = (d[1] as usize, d[2] as usize, d[3] as usize, d[4] as usize);
            assert_eq!(
                g.vertices,
                &mirror_data::VERTS[fv..fv + nv],
                "vertices row {row}"
            );
            assert_eq!(
                g.indices,
                &mirror_data::INDICES[fi..fi + ni],
                "indices row {row}"
            );
        }
    }

    #[test]
    fn mirror_sky_upper_rows1_to_15_match_journal_full_raw_u32() {
        for row in 1..=15 {
            let g = mirror_vertices(row).expect("upper sky formula row");
            let d = mirror_data::DRAWS[row];
            let (fv, fi, nv, ni) = (d[1] as usize, d[2] as usize, d[3] as usize, d[4] as usize);
            assert_eq!(
                g.vertices,
                &mirror_data::VERTS[fv..fv + nv],
                "vertices row {row}"
            );
            assert_eq!(
                g.indices,
                &mirror_data::INDICES[fi..fi + ni],
                "indices row {row}"
            );
        }
    }

    // Round666: HUD opponent list from state (sub_4CF010 order / sub_4DC260,
    // sub_4CEF70 colours) against the tick451 v4 oracle numbers.
    #[test]
    fn opponent_list_colour_from_tick451_paint_hsv_matches_v4_rows() {
        // paint_hsv = R505 tick451 raw_ad4+0xA20 for grid slots 0..7
        // (River, Ace, Scream, Gotcha, Bully, Sleepy, Bogey, Wild 1).
        // `want` = list row colour (sub_4CEF70 V>=80 lift), `raw` =
        // dword_81A590 palette entry (minimap tint) for the same slot.
        let paint = [
            [139u8, 14, 210],
            [50, 13, 212],
            [35, 255, 215],
            [139, 14, 210],
            [0, 0, 5],
            [171, 190, 70],
            [1, 254, 152],
            [35, 254, 178],
        ];
        let want = [
            0xfff1fbffu32,
            0xfffdfff2,
            0xffffd100,
            0xfff1fbff,
            0xff505050,
            0xff4241ff,
            0xffff0701,
            0xffffd101,
        ];
        let raw = [
            0xfff1fbffu32,
            0xfffdfff2,
            0xffffd100,
            0xfff1fbff,
            0xff181818,
            0xff4241ff,
            0xffff0701,
            0xffffd101,
        ];
        for i in 0..8 {
            assert_eq!(
                crate::retail_car_tint::hud_opponent_list_color(paint[i]),
                want[i],
                "grid slot {i}"
            );
            // raw dword_81A590 entry (minimap marker tint, no V>=80 lift)
            assert_eq!(
                crate::retail_car_tint::hud_opponent_raw_palette_color(paint[i]),
                raw[i],
                "raw palette slot {i}"
            );
        }
    }

    #[test]
    fn opponent_name_row_from_state_matches_tick451_glyph_quads() {
        // tick451 draw487 name rows in rank order; W/H = glyph cell 14/18.
        let names = [
            "Wild 1", "Bogey", "Sleepy", "Bully", "Gotcha", "Scream", "Ace", "River",
        ];
        let cols = [
            0xffffd101u32,
            0xffff0701,
            0xff4241ff,
            0xff505050,
            0xfff1fbff,
            0xffffd100,
            0xfffdfff2,
            0xfff1fbff,
        ];
        let mut quads = 0;
        for i in 0..8 {
            let g = opponent_name_row_draw(i, names[i], cols[i]).expect("row");
            assert_eq!(g.indices.len(), g.vertices.len() / 4 * 6);
            quads += g.vertices.len() / 4;
            // every vertex carries the state colour
            assert_eq!(g.vertices[0][4], cols[i]);
        }
        assert_eq!(quads, 41, "tick451 name glyph quads");
        // row0 'W' first vertex: x0/y0 + cell (209,57)/256, colour ffffd101
        // (RHW 0x3f7fff58 = the FFN640 text RHW; colour differs from the
        // journal pairfinal row which is ffffd100).
        let g = opponent_name_row_draw(0, "Wild 1", 0xffffd101).unwrap();
        assert_eq!(
            g.vertices[0],
            [
                0x417c0000,
                0x44cec800,
                0,
                0x3f7fff58,
                0xffff_d101,
                0,
                0x3f510000,
                0x3e640000
            ]
        );
        assert_eq!(
            g.vertices[1],
            [
                0x42870000,
                0x44cec800,
                0,
                0x3f7fff58,
                0xffff_d101,
                0,
                0x3f680000,
                0x3e640000
            ]
        );
        // the journal snapshot row (pairfinal roster) starts at the same pen
        // for "Wild 1" but has the pairfinal colour ffffd100.
        let snap = ffn640_text(203).unwrap();
        assert_eq!(snap[0][4], 0xffff_d100);
    }

    #[test]
    fn opponent_rows_from_state_sort_rank_ascending_and_unranked_last() {
        // tick451 R505 raw_ad4: racer i rank=8-i, grid_slot=i.  The visible
        // order is rank 1..8 -> racer 7..0 -> Wild 1 .. River.
        let names = [
            "River", "Ace", "Scream", "Gotcha", "Bully", "Sleepy", "Bogey", "Wild 1",
        ];
        let mut entries: Vec<(String, u32, u32, u32)> = (0..8)
            .map(|i| (names[i].to_string(), i as u32, (8 - i) as u32, 0))
            .collect();
        entries.reverse(); // also prove the input order does not matter
        let rows: Vec<String> = opponent_rows_from_state(&entries)
            .into_iter()
            .map(|r| r.0)
            .collect();
        assert_eq!(
            rows,
            ["Wild 1", "Bogey", "Sleepy", "Bully", "Gotcha", "Scream", "Ace", "River"]
        );
        // rank 0 entries are appended after rank 1..N (sub_4CF010 second pass)
        entries[0].2 = 0;
        let rows = opponent_rows_from_state(&entries);
        assert_eq!(rows[7].0, entries[0].0);
    }

    #[test]
    fn run8_time_rows_select_the_x193_four_glyph_from_ffn640() {
        // Round671: run8 tick451 main HUD row196 is "1:33.84" (retail
        // sub_4CFBE0 mode 2 formats the saved RECORDS.DAT lap-record tick
        // 6006 through sub_4D5100), not the journal1455 snapshot "1:33.18".
        // The extra glyph is 640.FFN code 0x34 at x=193,y=95 (14x18, adv13,
        // u=0, v=5).  All five digits missing from the journal1455 subset are
        // taken from the same 11-byte-per-glyph FFN record table.
        let g = ffn640_glyph(b'4').expect("x=193 digit 4 glyph");
        assert_eq!(
            (g.w, g.h, g.x, g.y, g.adv, g.u, g.v),
            (14, 18, 193, 95, 13, 0, 5)
        );
        for (ch, x) in [(b'5', 177u8), (b'6', 161), (b'7', 145), (b'9', 113)] {
            let g = ffn640_glyph(ch).expect("FFN640 digit");
            assert_eq!(
                (g.w, g.h, g.x, g.y, g.adv, g.u, g.v),
                (14, 18, x, 95, 13, 0, 5)
            );
        }
        // The snapshot text must reproduce the old row bit-for-bit.
        let snap = ffn640_text(196).unwrap();
        assert_eq!(hud_time_row_draw(196, "1:33.18").unwrap().vertices, snap);
        // Current lap row: run8 tick451 still shows the journal snapshot.
        assert_eq!(
            hud_time_row_draw(195, "0:00.00").unwrap().vertices,
            ffn640_text(195).unwrap()
        );
        // run8 "1:33.84": the first five quads are unchanged; only the last
        // two quads ('8' then the x=193 '4') differ from "1:33.18", and only
        // in UV.  These u/v words are the run8 v4 draw487 offset+32 (ua/va)
        // values (the 12 raw-bit misses of round670).
        let run8 = hud_time_row_draw(196, "1:33.84").unwrap().vertices;
        assert_eq!(run8.len(), 28);
        assert_eq!(run8.len() / 4, 7, "seven glyph quads");
        for i in 0..run8.len() {
            let q = i / 4;
            if q < 5 {
                assert_eq!(run8[i], snap[i], "quad {q}");
            } else {
                assert_eq!(run8[i][..6], snap[i][..6], "xy/z/rhw/color/spec quad {q}");
            }
        }
        let uv = [
            (20usize, 0x3f01_0000u32, 0x3ebe_0000u32),
            (21, 0x3f0f_0000, 0x3ebe_0000),
            (22, 0x3f0f_0000, 0x3ee2_0000),
            (23, 0x3f01_0000, 0x3ee2_0000),
            (24, 0x3f41_0000, 0x3ebe_0000),
            (25, 0x3f4f_0000, 0x3ebe_0000),
            (26, 0x3f4f_0000, 0x3ee2_0000),
            (27, 0x3f41_0000, 0x3ee2_0000),
        ];
        for (i, u, v) in uv {
            assert_eq!(run8[i][6], u, "u word vertex {i}");
            assert_eq!(run8[i][7], v, "v word vertex {i}");
        }
        assert!(hud_time_row_draw(194, "TIME").is_none());
        assert!(hud_time_row_draw(197, "N").is_none());
    }

    #[test]
    fn round727_state_rows_reproduce_the_snapshot_strings_bit_for_bit() {
        // The R725 tick451 gold HUD shows the journal1455 strings for these
        // rows; regenerating from the state text must be bit-identical.
        for (row, text) in [(197usize, "N"), (219, "/8"), (220, "8")] {
            let snap = ffn640_text(row).unwrap_or_else(|| panic!("snapshot row {row}"));
            assert_eq!(
                hud_state_row_draw(row, text).unwrap().vertices,
                snap,
                "row {row} state text {text:?}"
            );
        }
        // The state 'N' keeps the snapshot pen exactly.
        assert_eq!(
            hud_gear_row_draw("N").unwrap().vertices,
            ffn640_text(197).unwrap()
        );
        // tick640 gear byte 2 -> '1': one glyph quad, right-anchored by the
        // measured bbox width: pen 3768 + (33-31) = 3770 px, same ARGB.
        let g = hud_gear_row_draw("1").unwrap();
        assert_eq!(g.vertices.len(), 4);
        assert_eq!(f32::from_bits(g.vertices[0][0]), 3770.0);
        let snap = ffn640_text(197).unwrap();
        assert_eq!(g.vertices[0][4], snap[0][4]);
        // sub_4D3CF0 v57 = 'R' / 'N' / '0'+v63, v63 = byte-1.
        assert_eq!(retail_gear_label(0), 'R');
        assert_eq!(retail_gear_label(1), 'N');
        assert_eq!(retail_gear_label(2), '1');
        assert_eq!(retail_gear_label(7), '6');
        assert_eq!(retail_gear_label(8), '7');
    }

    #[test]
    fn round727_r725_per_run_rosters_sort_to_the_gold_list_order() {
        // R725 tick451 roster (grid_slot 0..7), derived from the gold HUD
        // text colour == list colour(paint_hsv) per slot.  rank = 8 - slot.
        let a = [
            "River", "Bully", "Bogey", "Gotcha", "Wild 1", "Sleepy", "Ace", "Scream",
        ];
        let entries: Vec<(String, u32, u32, u32)> = a
            .iter()
            .enumerate()
            .map(|(i, n)| (n.to_string(), i as u32, (8 - i) as u32, 0))
            .collect();
        let rows: Vec<String> = opponent_rows_from_state(&entries)
            .into_iter()
            .map(|r| r.0)
            .collect();
        assert_eq!(
            rows,
            ["Scream", "Ace", "Sleepy", "Wild 1", "Gotcha", "Bogey", "Bully", "River"]
        );
        // R725 tick640 roster (a separate run with its own driver order).
        let b = [
            "River", "Ace", "Gotcha", "Wild 1", "Scream", "Bogey", "Bully", "Sleepy",
        ];
        let entries: Vec<(String, u32, u32, u32)> = b
            .iter()
            .enumerate()
            .map(|(i, n)| (n.to_string(), i as u32, (8 - i) as u32, 0))
            .collect();
        let rows: Vec<String> = opponent_rows_from_state(&entries)
            .into_iter()
            .map(|r| r.0)
            .collect();
        assert_eq!(
            rows,
            ["Sleepy", "Bully", "Bogey", "Scream", "Wild 1", "Gotcha", "Ace", "River"]
        );
    }
}
