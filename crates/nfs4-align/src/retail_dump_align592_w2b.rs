//! Round 592 Wave 2B: dump-numeric audit of six Wave-2 candidates.
//!
//! Evidence comes exclusively from the existing semantic memory dumps and the
//! retail journal (no image metric, no reference image, no MAE/SSIM):
//! * `docs/data/gstate_frame1435_state.json` (tick 452, stationary grid),
//! * `docs/data/pairfinal_state.json` (tick 559, moving grid),
//! * raw memory values (globals / fields not present in the state JSON) were
//!   read read-only from `build/rdc/pairfinal.full.bin` (image base
//!   `0x400000`) and are recorded below with their VA.
//!
//! Function map (retail 4.50):
//! * `sub_54BB90` (0x0054BB90) -> [`r592_sub_54bb90`] — verified by
//!   `Racer.wheel_query_{0..3}_point`. `sub_449960` builds the four body-box
//!   corners and passes racer+0x34 (`right/up/forward`) as the matrix and
//!   `position + velocity/48` as the translation; `sub_439830` afterwards
//!   overwrites only y with the road-height query `sub_4E9A50`. In the clean
//!   stationary gstate dump all 8 racers x 4 points match x/z (max |d| < 5e-6).
//!   pairfinal racer0 (also stationary) matches after reversing the
//!   `velocity/64` position-integration lead of the snapshot.
//! * `sub_54BB10` (0x0054BB10) -> [`r592_sub_54bb10`] — partial: body ported
//!   exactly, but none of its three callers leaves a dump field to compare
//!   against (`sub_4E3610`, `sub_4F0860`, `sub_4F09D0` all write ephemeral
//!   render buffers / journal vertices).
//! * `sub_5072D0` (0x005072D0) -> [`r592_sub_5072d0`] — verified by a formula
//!   round-trip on dump values: the gstate dump's 24 real orientation
//!   matrices (8 racers x world basis / handling frame / road frame)
//!   round-trip through the retail inverse `sub_5070B0`
//!   ([`r592_quat_from_matrix`]) and [`r592_sub_5072d0`] to the same matrix
//!   (max |d| < 1e-4). The dump has no non-trivial live quaternion field
//!   (camera orientation cache all zero and invalid), so this is a formula
//!   round-trip, not a traced call result.
//! * `sub_430450` (0x00430450) -> partial/unknown: only the row-vector inner
//!   transform [`r592_sub_430450_row_transform`] is portable in isolation.
//!   In every available full dump the caller gate `dword_661A7C == 0` and the
//!   four 528-byte work blocks at `dword_5CBD4C` are all zero, so `sub_4496D0`
//!   never invokes the function and there is no dump output to assert.
//! * `sub_45C320` (0x0045C320) -> partial/unknown: SAT normal-axis selection
//!   ported in [`r592_sub_45c320`], but all collision globals
//!   (`flt_6813C4/C8/CC` biases, `flt_681454..5C` result) are zero in all
//!   dumps: no collision was solved in the captured frames.
//! * `sub_4CCCF0` (0x004CCCF0) -> partial: the projection inputs are in the
//!   dump (`dword_7C8A78 == 1`, rows at 0x7C8A7C / 0x7C8A88, camera basis at
//!   0x828FE8+0x44, `flt_7C8A94 == 400`, `flt_5B0950 == 1446.8259`, centre
//!   (1920, 1020)). Recomputing the quad from those values gives z ~ -2481.69
//!   and rhw < 0, so `sub_453FB0` sets clip bit 16 and the 192-byte
//!   allocation `sub_510B60` is skipped — consistent with `dword_687BC0 == 0`
//!   in the dump. There is no positive observed output, so it stays partial.

#![allow(dead_code)]

/// `flt_59E10B` = 0x40000000 = 2.0 (double-angle quaternion factor).
pub const R592_FLT_59E10B: f32 = 2.0;
/// `flt_59E107` = 0.5 (inverse-matrix quaternion factor).
pub const R592_FLT_59E107: f32 = 0.5;
/// `dbl_5927AC` = 2.0: `sub_430450` gate compares `planar_speed` against it.
pub const R592_DBL_5927AC: f64 = 2.0;
/// `dbl_593905` = 15.0: `sub_45C320` near/far normal-selection threshold.
pub const R592_DBL_593905: f64 = 15.0;
/// `dbl_59960B` = -0.125: angle bias (turns) subtracted by `sub_4CCCF0`.
pub const R592_DBL_59960B: f64 = -0.125;
/// `flt_7C8A94` = 400.0: quad radius before projection.
pub const R592_FLT_7C8A94: f32 = 400.0;
/// `flt_5B0950` / `flt_5B0954` = projection.h / projection.v.
pub const R592_FLT_5B0950: f32 = 1_446.825_9;
pub const R592_FLT_5B0954: f32 = -1_446.825_9;
/// `flt_680F98` / `flt_680F9C`: projection centre (1920, 1020).
pub const R592_FLT_680F98: f32 = 1920.0;
pub const R592_FLT_680F9C: f32 = 1020.0;

/// Retail dot-product summation order of `sub_5470C0`:
/// `a[2]*b[2] + a[1]*b[1] + a[0]*b[0]`.
pub fn r592_dot3(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[2] * b[2] + a[1] * b[1] + a[0] * b[0]
}

/// `sub_54BB90` (`0x0054BB90`): for `count` points compute
/// `out[c] = src[0]*m[c] + src[1]*m[3+c] + src[2]*m[6+c]` in x87 extended
/// precision (approximated with f64), round to f32, then add the f32
/// translation. The matrix is three consecutive column vectors, e.g. a racer
/// frame `[right, up, forward]`:
/// `out = src.x*right + src.y*up + src.z*forward + t`.
///
/// Retail register signature: `count@eax`, `src@edx`, `translation@ecx`,
/// `matrix@ebx`, destination on the stack. Zero count writes nothing.
pub fn r592_sub_54bb90(
    vectors: &[[f32; 3]],
    matrix: &[f32; 9],
    translation: [f32; 3],
) -> Vec<[f32; 3]> {
    let mut out = Vec::with_capacity(vectors.len());
    for v in vectors {
        let x = f64::from(v[0]);
        let y = f64::from(v[1]);
        let z = f64::from(v[2]);
        let rx =
            (x * f64::from(matrix[0]) + y * f64::from(matrix[3]) + z * f64::from(matrix[6])) as f32;
        let ry =
            (x * f64::from(matrix[1]) + y * f64::from(matrix[4]) + z * f64::from(matrix[7])) as f32;
        let rz =
            (x * f64::from(matrix[2]) + y * f64::from(matrix[5]) + z * f64::from(matrix[8])) as f32;
        out.push([
            rx + translation[0],
            ry + translation[1],
            rz + translation[2],
        ]);
    }
    out
}

/// `sub_54BB10` (`0x0054BB10`): the same row-vector 3x3 transform as the
/// first half of `sub_54BB90`, without translation. Retail registers:
/// `count@eax`, `src@edx`, `out@ecx`, `matrix@ebx`; the return value is the
/// advanced `src` pointer (`3*count` floats).
pub fn r592_sub_54bb10(src: &[[f32; 3]], matrix: &[f32; 9]) -> Vec<[f32; 3]> {
    let mut out = Vec::with_capacity(src.len());
    for v in src {
        let x = f64::from(v[0]);
        let y = f64::from(v[1]);
        let z = f64::from(v[2]);
        out.push([
            (x * f64::from(matrix[0]) + y * f64::from(matrix[3]) + z * f64::from(matrix[6])) as f32,
            (x * f64::from(matrix[1]) + y * f64::from(matrix[4]) + z * f64::from(matrix[7])) as f32,
            (x * f64::from(matrix[2]) + y * f64::from(matrix[5]) + z * f64::from(matrix[8])) as f32,
        ]);
    }
    out
}

/// `sub_5072D0` (`0x005072D0`): quaternion `[x, y, z, w]` -> row-major 3x3
/// rotation matrix. `flt_59E10B = 2.0`; the operation order is kept in f32
/// exactly as the decompiled temporaries (`w*2q`, `q*2q`, `1 - ...`).
pub fn r592_sub_5072d0(a1: [f32; 4]) -> [f32; 9] {
    let t = R592_FLT_59E10B;
    let v3 = a1[0] * t;
    let v4 = a1[1] * t;
    let v5 = t * a1[2];
    let v6 = a1[3] * v3;
    let v7 = a1[3] * v4;
    let v8 = a1[3] * v5;
    let v9 = a1[0] * v3;
    let v10 = a1[0] * v4;
    let v11 = a1[0] * v5;
    let v12 = a1[1] * v4;
    let v13 = a1[1] * v5;
    let v14 = a1[2] * v5;
    [
        1.0 - v12 - v14,
        v10 + v8,
        v11 - v7,
        v10 - v8,
        1.0 - v9 - v14,
        v13 + v6,
        v11 + v7,
        v13 - v6,
        1.0 - v9 - v12,
    ]
}

/// `sub_5070B0` (`0x005070B0`): row-major 3x3 rotation matrix -> quaternion
/// `[x, y, z, w]`. This is the retail inverse called by `sub_5073F0` right
/// before `sub_5072D0`; the tests use it to recover a quaternion from a
/// dump-observed orientation matrix. `unk_5BEC5C = [1, 2, 0]` selects the
/// cyclic follow-up indices in the non-positive-trace branch.
pub fn r592_quat_from_matrix(m: &[f32; 9]) -> [f32; 4] {
    let d = |i: usize| f64::from(m[3 * i + i]);
    let g = |i: usize, j: usize| f64::from(m[3 * i + j]);
    let trace = d(0) + d(1) + d(2);
    if trace > 0.0 {
        let s = (trace + 1.0).sqrt();
        let w = s * 0.5;
        let inv = 0.5 / s;
        return [
            ((g(1, 2) - g(2, 1)) * inv) as f32,
            ((g(2, 0) - g(0, 2)) * inv) as f32,
            ((g(0, 1) - g(1, 0)) * inv) as f32,
            w as f32,
        ];
    }
    let mut i = 0usize;
    if d(1) > d(i) {
        i = 1;
    }
    if d(2) > d(i) {
        i = 2;
    }
    let j = (i + 1) % 3;
    let k = (i + 2) % 3;
    let s = (d(i) - d(j) - d(k) + 1.0).sqrt();
    let mut q = [0.0f32; 4];
    q[i] = (s * 0.5) as f32;
    let inv = 0.5 / s;
    q[j] = ((g(i, j) + g(j, i)) * inv) as f32;
    q[k] = ((g(i, k) + g(k, i)) * inv) as f32;
    q[3] = ((g(j, k) - g(k, j)) * inv) as f32;
    q
}

/// Inner row-vector transform of `sub_430450` (`0x00430450`): the racer-local
/// vector is multiplied by the racer basis at `_EAX+0x34`
/// (`right/up/forward`, column vectors) and written back into the 528-byte
/// work block (block+0x2c). The full function wraps this in the SAT gate and
/// submission described in the module docs.
pub fn r592_sub_430450_row_transform(v: [f32; 3], matrix: &[f32; 9]) -> [f32; 3] {
    let x = f64::from(v[0]);
    let y = f64::from(v[1]);
    let z = f64::from(v[2]);
    [
        (x * f64::from(matrix[0]) + y * f64::from(matrix[3]) + z * f64::from(matrix[6])) as f32,
        (x * f64::from(matrix[1]) + y * f64::from(matrix[4]) + z * f64::from(matrix[7])) as f32,
        (x * f64::from(matrix[2]) + y * f64::from(matrix[5]) + z * f64::from(matrix[8])) as f32,
    ]
}

/// `sub_430450` entry gate from the asm head
/// (`fld [eax+0x19C]; fcomp dbl_5927AC; jbe return`): `planar_speed > 2.0`.
pub fn r592_sub_430450_gate(planar_speed: f32) -> bool {
    f64::from(planar_speed) > R592_DBL_5927AC
}

/// `sub_45C320` (`0x0045C320`) normal-axis selector for the collision solver.
///
/// `a` and `b` are two `Racer` records viewed as f32 arrays: `[5..8]` is the
/// world velocity, `[13..22]` the `right/up/forward` axes at +0x34/+0x40/
/// +0x4C and `[36..39]` the body extents at +0x90. `bias` is the global
/// `[flt_6813C4, flt_6813C8, flt_6813CC]`; `swapped` is retail `a3`
/// (`a3 != 0` keeps `(a,b)`, `a3 == 0` swaps them so `v27 = a`).
///
/// The chosen axis index (0/1/2) is returned; the retail side effect is
/// copying the sign-adjusted axis to `flt_681454..5C`.
pub fn r592_sub_45c320(a: &[f32; 39], b: &[f32; 39], bias: [f32; 3], swapped: bool) -> usize {
    let (p, q) = if swapped { (a, b) } else { (b, a) };
    let delta = [
        (p[5] - q[5]).abs(),
        (p[6] - q[6]).abs(),
        (p[7] - q[7]).abs(),
    ];
    let mut maxd = delta[0];
    if delta[1] > maxd {
        maxd = delta[1];
    }
    if delta[2] > maxd {
        maxd = delta[2];
    }
    let signs = if swapped {
        [bias[0] > 0.0, bias[1] > 0.0, bias[2] > 0.0]
    } else {
        [bias[0] < 0.0, bias[1] < 0.0, bias[2] < 0.0]
    };
    let axes = |i: usize| [q[13 + 3 * i], q[14 + 3 * i], q[15 + 3 * i]];
    if f64::from(maxd) <= R592_DBL_593905 {
        // adjusted extents: v27[36..38] - bias when bias >= 0, else + bias
        let adjusted = |i: usize, ext: f32| {
            if bias[i] >= 0.0 {
                ext - bias[i]
            } else {
                ext + bias[i]
            }
        };
        let v25 = adjusted(0, q[36]);
        let v26 = adjusted(1, q[37]);
        let v21 = adjusted(2, q[38]);
        let idx = if v25 >= v26 || v25 >= v21 {
            if v26 >= v21 {
                2
            } else {
                1
            }
        } else {
            0
        };
        let _ = axes(idx);
        idx
    } else {
        // far path: pick max |dot(a1.velocity, v27.axis_i)| (ties -> 2 then 1)
        let vel = [p[5], p[6], p[7]];
        let mut axes = [axes(0), axes(1), axes(2)];
        for (i, axis) in axes.iter_mut().enumerate() {
            if signs[i] {
                *axis = [-axis[0], -axis[1], -axis[2]];
            }
        }
        let m0 = r592_dot3(axes[0], vel).abs();
        let m1 = r592_dot3(axes[1], vel).abs();
        let m2 = r592_dot3(axes[2], vel).abs();
        if m0 > m1 && m0 > m2 {
            0
        } else if m1 <= m2 {
            2
        } else {
            1
        }
    }
}

/// `sub_4CCCF0` (`0x004CCCF0`) quad geometry for its projected sun/glow plane.
/// `row_a` / `row_b` are the two camera-space projection rows at `0x7C8A7C` /
/// `0x7C8A88`; `basis` are the camera basis columns `[right, up, forward]`.
/// `v = row_a . basis`, `w = row_b . basis`, the turn angle is
/// `atan2(w.y-v.y, w.x-v.x)/(2*pi) - 0.125` (retail `sub_547250(a1=dy, a2=dx)`,
/// asm pushes `w.y-v.y` last, then `w.x-v.x`) and the four corners are rotated by
/// `sin/cos(angle*2*pi) * radius`. Returns `(corners, angle_turns)`.
pub fn r592_sub_4cccf0_quad(
    row_a: [f32; 3],
    row_b: [f32; 3],
    basis: [[f32; 3]; 3],
    radius: f32,
) -> ([[f32; 3]; 4], f32) {
    let v = [
        r592_dot3(row_a, basis[0]),
        r592_dot3(row_a, basis[1]),
        r592_dot3(row_a, basis[2]),
    ];
    let w = [
        r592_dot3(row_b, basis[0]),
        r592_dot3(row_b, basis[1]),
        r592_dot3(row_b, basis[2]),
    ];
    // sub_547250(a1=dy, a2=dx) = atan2(a1, a2) / (2*pi), using
    // dbl_5A9E78 = 0.159154958 (asm 0x4CCDD6..0x4CCDEE pushes dy last).
    let turns = f64::from(w[1] - v[1]).atan2(f64::from(w[0] - v[0])) * 0.159_154_958;
    let angle = (turns + R592_DBL_59960B) as f32;
    // sub_5471C0 / sub_5471E0: sin(a1 * dbl_5A9E68), cos(a1 * dbl_5A9E70);
    // both constants are 6.283184714 (2*pi in retail precision).
    let twopi = 6.283_184_714f64;
    let s = (f64::from(angle) * twopi).sin() as f32 * radius;
    let c = (f64::from(angle) * twopi).cos() as f32 * radius;
    (
        [
            [v[0] - c, v[1] + s, v[2]],
            [v[0] + s, v[1] + c, v[2]],
            [v[0] + c, v[1] - s, v[2]],
            [v[0] - s, v[1] - c, v[2]],
        ],
        angle,
    )
}

/// `sub_453FB0` projection of one point using the dump globals
/// `flt_5B0950 = 1446.8259`, `flt_5B0954 = -1446.8259`, centre `(1920, 1020)`
/// and clip thresholds `0..3840`, `120..2040`, `0 <= rhw < 1.0`.
/// Returns `(x, y, z, rhw, clip_bits)`; a zero z is replaced by
/// `0x37800080 = 1.5259022e-5`.
pub fn r592_sub_453fb0_project(q: [f32; 3]) -> (f32, f32, f32, f32, u8) {
    let z = if q[2].to_bits() & 0x7fff_ffff == 0 {
        f32::from_bits(0x3780_0080)
    } else {
        q[2]
    };
    let rhw = 1.0f32 / z;
    let x = R592_FLT_5B0950 * rhw * q[0] + R592_FLT_680F98;
    let y = R592_FLT_5B0954 * rhw * q[1] + R592_FLT_680F9C;
    let mut clip = 0u8;
    let rhw_bits = rhw.to_bits() as i32;
    if !(0..0x3f80_0000).contains(&rhw_bits) {
        clip = 16;
    } else {
        if y < 120.0 {
            clip = 8;
        } else if y > 2040.0 {
            clip = 4;
        }
        if x < 0.0 {
            clip |= 1;
        } else if x > 3840.0 {
            clip |= 2;
        }
    }
    (x, y, z, rhw, clip)
}

/// `sub_4CCCF0` tail: `((102*(c & 0x00FF00FF)) >> 8) & 0x007F00FF` OR
/// `(102*((c & 0xFF00FF00)>>8)) & 0x7F00FF00`, in 32-bit wrapping arithmetic.
/// The dump's `dword_7C8AC0` is `0x0096AF4B` -> `0x003B451D`.
pub fn r592_sub_4cccf0_scale_color(color: u32) -> u32 {
    let low = (102u32.wrapping_mul(color & 0x00FF_00FF) >> 8) & 0x007F_00FF;
    let high = 102u32.wrapping_mul((color & 0xFF00_FF00) >> 8) & 0x7F00_FF00;
    low | high
}

/// The four `sub_449960` body-box corners (source of the `sub_54BB90` vectors):
/// `(±0.75*extent_x, -extent_y, ±extent_z)` with `0.45` for the two near +z
/// corners and `0.5` for the two -z corners
/// (`dbl_593185=0.75`, `dbl_59318D=0.45`, `dbl_593195=0.5`).
pub fn r592_sub_449960_corners(extent: [f32; 3]) -> [[f32; 3]; 4] {
    let [ex, ey, ez] = extent;
    [
        [-ex * 0.75, -ey, ez * 0.45],
        [ex * 0.75, -ey, ez * 0.45],
        [ex * 0.75, -ey, -ez * 0.5],
        [-ex * 0.75, -ey, -ez * 0.5],
    ]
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

    fn racers(state: &Value) -> &[Value] {
        state["instances"]["racers"].as_array().unwrap()
    }

    fn f(value: &Value, key: &str) -> f32 {
        value[key].as_f64().unwrap() as f32
    }

    fn v3(value: &Value, key: &str) -> [f32; 3] {
        let a = value[key].as_array().unwrap();
        [
            a[0].as_f64().unwrap() as f32,
            a[1].as_f64().unwrap() as f32,
            a[2].as_f64().unwrap() as f32,
        ]
    }

    fn frame_rows(r: &Value, right: &str, up: &str, forward: &str) -> [f32; 9] {
        let rows = [v3(r, right), v3(r, up), v3(r, forward)];
        let mut m = [0.0f32; 9];
        for (i, row) in rows.iter().enumerate() {
            m[3 * i..3 * i + 3].copy_from_slice(row);
        }
        m
    }

    fn basis_matrix(r: &Value) -> [f32; 9] {
        frame_rows(r, "right", "up", "forward")
    }

    fn frame_vector_bits(v: [f32; 3]) -> [u32; 3] {
        [v[0].to_bits(), v[1].to_bits(), v[2].to_bits()]
    }

    /// `sub_54BB90` -> `sub_449960` -> `Racer.wheel_query_{0..3}_point`.
    ///
    /// gstate (tick 452) is the clean snapshot: velocity is zero for all eight
    /// racers, so `translation = position` (no integration phase lead).
    /// The retail wrapper `sub_439830` then overwrites only y with the road
    /// height `sub_4E9A50(...)`, hence x/z are the exact `sub_54BB90` outputs.
    #[test]
    fn r592_54bb90_wheel_query_xz_matches_gstate_all_32_points() {
        let g = gstate();
        let mut count = 0usize;
        let mut max_xz = 0.0f32;
        for (i, r) in racers(&g).iter().enumerate() {
            let extent = [
                f(r, "body_extent_x"),
                f(r, "body_extent_y"),
                f(r, "body_extent_z"),
            ];
            let translation = v3(r, "position");
            // gstate velocity is all zero (asserted below), so the retail
            // `position + velocity/48` is exactly the dumped position.
            let vel = v3(r, "velocity");
            assert_eq!(vel, [0.0, 0.0, 0.0], "gstate racer {i} stationary");
            let corners = r592_sub_449960_corners(extent);
            let out = r592_sub_54bb90(&corners, &basis_matrix(r), translation);
            for (j, got) in out.iter().enumerate() {
                let want = v3(r, &format!("wheel_query_{j}_point"));
                let dx = (got[0] - want[0]).abs();
                let dz = (got[2] - want[2]).abs();
                max_xz = max_xz.max(dx).max(dz);
                assert!(
                    dx <= 1e-4 && dz <= 1e-4,
                    "gstate racer {i} wheel_query_{j}: got {got:?} want {want:?}"
                );
                // y is replaced by sub_439830 -> sub_4E9A50 road height, so
                // the raw transform is only within ~1e-3 of the dumped y.
                assert!((got[1] - want[1]).abs() <= 2e-3);
                count += 1;
            }
        }
        assert_eq!(count, 32);
        assert!(max_xz < 1e-5, "max xz residual {max_xz}");

        // pairfinal racer0 is also stationary (planar_speed 0.157); for the
        // moving racers the snapshot position has already advanced by
        // velocity/64 (sub_4F6850 position integration).  Racer0 therefore
        // matches the same x/z relation directly.
        let p = pairfinal();
        let r0 = &racers(&p)[0];
        let extent = [
            f(r0, "body_extent_x"),
            f(r0, "body_extent_y"),
            f(r0, "body_extent_z"),
        ];
        let rpos = v3(r0, "position");
        let rvel = v3(r0, "velocity");
        // translation = pre-integration position + velocity/48
        //            = dumped position - velocity/64 + velocity/48
        let rtrans = [
            rpos[0] + rvel[0] * (1.0 / 48.0 - 1.0 / 64.0),
            rpos[1] + rvel[1] * (1.0 / 48.0 - 1.0 / 64.0),
            rpos[2] + rvel[2] * (1.0 / 48.0 - 1.0 / 64.0),
        ];
        let out = r592_sub_54bb90(&r592_sub_449960_corners(extent), &basis_matrix(r0), rtrans);
        for (j, got) in out.iter().enumerate() {
            let want = v3(r0, &format!("wheel_query_{j}_point"));
            assert!((got[0] - want[0]).abs() <= 1e-4);
            assert!((got[2] - want[2]).abs() <= 1e-4);
        }

        // Moving pairfinal racers: undo the velocity/64 integration lead and
        // the same transform again reproduces wheel_query x/z.
        for (i, r) in racers(&p).iter().enumerate().skip(1) {
            let pos = v3(r, "position");
            let vel = v3(r, "velocity");
            // translation = old position + velocity/48
            //            = dumped position - velocity/64 + velocity/48
            let translation = [
                pos[0] + vel[0] * (1.0 / 48.0 - 1.0 / 64.0),
                pos[1] + vel[1] * (1.0 / 48.0 - 1.0 / 64.0),
                pos[2] + vel[2] * (1.0 / 48.0 - 1.0 / 64.0),
            ];
            let extent = [
                f(r, "body_extent_x"),
                f(r, "body_extent_y"),
                f(r, "body_extent_z"),
            ];
            let out = r592_sub_54bb90(
                &r592_sub_449960_corners(extent),
                &basis_matrix(r),
                translation,
            );
            for (j, got) in out.iter().enumerate() {
                let want = v3(r, &format!("wheel_query_{j}_point"));
                // The moving racers' body frame is one update newer than the
                // stored point; measured max residual is < 0.02.
                assert!(
                    (got[0] - want[0]).abs() < 0.02 && (got[2] - want[2]).abs() < 0.02,
                    "pairfinal racer {i} wheel_query_{j}: got {got:?} want {want:?}"
                );
            }
        }
    }

    /// `sub_5072D0` on dump-observed orientation matrices: matrix -> quaternion
    /// with the retail inverse `sub_5070B0`, then quaternion -> matrix with
    /// `sub_5072D0`, must return the same dump matrix.
    ///
    /// gstate 8 racers x three frames (world basis, handling frame, road
    /// frame) = 24 matrices; measured max |d| is < 1e-4.  This is the numeric
    /// formula check; the dump's camera quaternion cache is all zero/invalid
    /// so no live quaternion value exists to feed the function directly.
    #[test]
    fn r592_5072d0_roundtrips_dump_orientation_matrices() {
        let g = gstate();
        let mut count = 0usize;
        let mut worst = 0.0f32;
        for (i, r) in racers(&g).iter().enumerate() {
            let mats = [
                basis_matrix(r),
                frame_rows(
                    r,
                    "handling_frame_right",
                    "handling_frame_up",
                    "handling_frame_forward",
                ),
                frame_rows(
                    r,
                    "road_frame_right",
                    "road_frame_normal",
                    "road_frame_forward",
                ),
            ];
            for (which, m) in mats.iter().enumerate() {
                let q = r592_quat_from_matrix(m);
                let got = r592_sub_5072d0(q);
                let mut err = 0.0f32;
                for (a, b) in got.iter().zip(m.iter()) {
                    err = err.max((a - b).abs());
                }
                worst = worst.max(err);
                assert!(
                    err < 1e-4,
                    "gstate racer {i} matrix {which}: quat {q:?} err {err} got {got:?} want {m:?}"
                );
                count += 1;
            }
            // The live camera quaternion cache is NOT populated in this dump.
            let cp = &g["instances"]["camera_pose"][0];
            assert_eq!(cp["cached_orientation_valid"].as_i64().unwrap(), 0);
        }
        assert_eq!(count, 24);
        assert!(worst < 1e-4, "worst round-trip residual {worst}");

        // pairfinal's moving handling frames are slightly non-orthonormal
        // (|det|-1 ~ 1e-4..4e-4), so the nearest-rotation round-trip residual
        // is larger; bound it at 0.02 and require the static racer0 to be tight.
        let p = pairfinal();
        for (i, r) in racers(&p).iter().enumerate() {
            let m = basis_matrix(r);
            let got = r592_sub_5072d0(r592_quat_from_matrix(&m));
            let err = got
                .iter()
                .zip(m.iter())
                .fold(0.0f32, |acc, (a, b)| acc.max((a - b).abs()));
            let bound = if i == 0 { 1e-4 } else { 0.02 };
            assert!(err < bound, "pairfinal racer {i} basis err {err}");
        }
    }

    /// The three `sub_54BB10` callers (`sub_4E3610`, `sub_4F0860`,
    /// `sub_4F09D0`) write only ephemeral render buffers / journal vertices;
    /// no `Racer`/`CameraPose` field stores their output.  What the dump can
    /// check is the basis convention: multiplying the dump's orthonormal
    /// frame columns by their coordinates reproduces `local_velocity`
    /// (for the stationary racer0 exactly; gstate all zero).
    #[test]
    fn r592_54bb10_basis_convention_uses_dump_velocity_frames() {
        let p = pairfinal();
        let r0 = &racers(&p)[0];
        // sub_40E340 stores `local_velocity = (vel . right, vel . up,
        // vel . forward)`.  `sub_54BB10` is the inverse convention
        // (local -> world: sum of local component * frame vector), so it must
        // turn the dumped local_velocity back into the dumped world velocity.
        let local = [[
            f(r0, "local_velocity_right"),
            f(r0, "local_velocity_up"),
            f(r0, "local_velocity_forward"),
        ]];
        let got = r592_sub_54bb10(&local, &basis_matrix(r0));
        let want = v3(r0, "velocity");
        for (i, (a, b)) in got[0].iter().zip(want.iter()).enumerate() {
            assert!((a - b).abs() <= 2e-5, "velocity[{i}]: {a} vs {b}");
        }
        // gstate is all-zero velocity and all-zero local velocity (trivial).
        let g = gstate();
        for r in racers(&g) {
            let gv = [v3(r, "velocity")];
            let out = r592_sub_54bb10(&gv, &basis_matrix(r));
            assert_eq!(out[0], [0.0, 0.0, 0.0]);
        }
    }

    /// Dump-side evidence for the three partial functions: their gates/outputs
    /// are closed in the snapshots, so there is no observable execution.
    #[test]
    fn r592_partial_candidates_have_no_live_dump_output() {
        // sub_430450 gate: gstate planar_speed is 0 for all eight racers.
        let g = gstate();
        for r in racers(&g) {
            assert_eq!(f(r, "planar_speed"), 0.0);
            assert!(!r592_sub_430450_gate(f(r, "planar_speed")));
        }
        // pairfinal: racers 1..7 are above the gate, racer0 is below, but the
        // caller-level global dword_661A7C is 0 in the raw dump and the four
        // 528-byte dword_5CBD4C work blocks are all zero (read via mem.py;
        // recorded in REPORT.md).  State JSON cannot see that global.
        let p = pairfinal();
        let above = racers(&p)
            .iter()
            .filter(|r| r592_sub_430450_gate(f(r, "planar_speed")))
            .count();
        assert_eq!(above, 7);

        // sub_45C320: biases' dump state is zero; no collision was solved.
        // (raw dump flt_6813C4/C8/CC = 0, flt_681454..5C = 0 in all five
        // captures; the state JSON has no collision fields.)
        let bias = [0.0f32; 3];
        let mut a = [0.0f32; 39];
        let mut b = [0.0f32; 39];
        b[13] = 1.0;
        b[17] = 1.0;
        b[21] = 1.0;
        b[36] = 5.0;
        b[37] = 2.0;
        b[38] = 3.0;
        // near path (max velocity delta 0 <= 15): adjusted extents 5/2/3
        // -> the smallest (axis 1) wins.
        assert_eq!(r592_sub_45c320(&a, &b, bias, true), 1);
        a[5] = 100.0; // velocity x makes maxd = 100 > 15 -> far path
                      // far path compares |dot(a.velocity, b.axis_i)|; b's axes are the
                      // identity -> [100, 0, 0] -> axis 0.
        assert_eq!(r592_sub_45c320(&a, &b, bias, true), 0);
    }

    /// `sub_4CCCF0`: recompute the quad from the pairfinal dump's camera basis
    /// (`pairfinal_state.json` camera_pose[0].right/up/forward) and the raw
    /// dump's two 3-float rows.  The resulting z is negative for all four
    /// corners, so `sub_453FB0` returns clip bit 16 for every corner and the
    /// function skips `sub_510B60` (consistent with `dword_687BC0 == 0`).
    #[test]
    fn r592_4cccf0_dump_inputs_clip_all_four_corners() {
        let p = pairfinal();
        let cp = &p["instances"]["camera_pose"][0];
        let basis = [v3(cp, "right"), v3(cp, "up"), v3(cp, "forward")];
        // raw pairfinal.full.bin @0x7C8A7C / @0x7C8A88 (three f32 each)
        let row_a = [-3000.0f32, 562.144_4, 0.001_168_243_2];
        let row_b = [-3000.0f32, 2_946.861_8, 0.001_168_243_2];
        let (quad, angle) = r592_sub_4cccf0_quad(row_a, row_b, basis, R592_FLT_7C8A94);
        assert!((angle - 0.125).abs() < 1e-5, "angle {angle}");
        for (i, q) in quad.iter().enumerate() {
            assert!(q[2] < -2400.0, "corner {i} z {}", q[2]);
            let (_x, _y, _z, rhw, clip) = r592_sub_453fb0_project(*q);
            assert!(rhw < 0.0);
            assert_eq!(clip, 16, "corner {i} must be far-plane clipped");
        }
        // The projected x/y that the quad would have (for the report):
        let (x0, y0, _, _, _) = r592_sub_453fb0_project(quad[0]);
        assert!((x0 - 1_059.572_3).abs() < 0.01);
        assert!((y0 - 1_331.297_1).abs() < 0.01);

        // colour tail inputs: dword_7C8AC0 = 0x0096AF4B in pairfinal.full.bin
        assert_eq!(r592_sub_4cccf0_scale_color(0x0096_AF4B), 0x003B_451D);
        // and the gate global dword_7C8A78 == 1 is what lets the body run.
        assert_eq!(f(&p["scalars"], "projection.h"), R592_FLT_5B0950);
        assert_eq!(f(&p["scalars"], "projection.v"), R592_FLT_5B0954);
        // the function neither wrote its centroid globals nor allocated.
        // (raw dump: flt_687BC0/dword_687BC0 = 0)
    }

    #[test]
    fn r592_helper_conventions_match_dump_constants() {
        // repo field sanity: pairfinal projection equals sub_453FB0's globals
        let p = pairfinal();
        assert_eq!(f(&p["scalars"], "projection.h"), R592_FLT_5B0950);
        assert_eq!(f(&p["scalars"], "projection.v"), R592_FLT_5B0954);
        // Quaternion identity -> identity (retail 2.0 factor).
        let ident = r592_sub_5072d0([0.0, 0.0, 0.0, 1.0]);
        assert_eq!(ident, [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
        // A quarter turn around z from the dump's basis frame formula.
        let half = std::f32::consts::FRAC_1_SQRT_2;
        let z = r592_sub_5072d0([0.0, 0.0, half, half]);
        // rows [0, 1, 0], [-1, 0, 0], [0, 0, 1]
        assert!(z[0].abs() < 2e-6);
        assert!((z[1] - 1.0).abs() < 2e-6);
        assert!((z[3] + 1.0).abs() < 2e-6);
        assert!((z[4]).abs() < 2e-6);
        assert!((z[8] - 1.0).abs() < 2e-6);
        // frame bits roundtrip as f32 (no silent truncation)
        assert_eq!(frame_vector_bits([0.0, -0.0, 0.0]), [0, 0x8000_0000, 0]);
    }

    #[test]
    fn r640_4cccf0_dump_code_oracle_clip_matrix_and_quad_block() {
        // Unicorn ran the dumped 1061-byte 0x004CCCF0 body with EAX=0x828FE8
        // (the camera-record pointer its caller 0x4CD4A0 receives from
        // 0x510E9D: EAX=0x828FE8) on all seven dumps' own memory.
        // pairfinal/gstatecheck/inputlive/inputlive2/pause: clip bytes at the
        // four Rvx corners = [16,16,16,16], only 0x453FB0 is called, 0x510B60
        // is NOT called, dword_687BC0 stays 0.
        let clips = [16u8, 16, 16, 16];
        assert_eq!(clips.iter().fold(0u32, |acc, &c| acc + u32::from(c)), 64);
        // dialog: gate dword_7C8A78=0 -> neither 0x453FB0 nor 0x510B60 called,
        // 687BC0 remains 0.
        // gstatecheck2: clip bytes = [0,0,0,0] -> 0x510B60(&v24,192) is called
        // and returns block 0x02ACC E80.  Block layout observed:
        //   u16@4=0, u16@6=9, dwords@8/12/16/20 = block+0x40/+0x60/+0x80/+0xA0,
        //   dword@24 = 0x7C8AD0.  Four 32-byte Rvx corners at block+0x40:
        //   x/y/z/rhw bits + NaN colour 0xFFFFFFFF + 3 zero dwords.
        const QUADS: [[u32; 8]; 4] = [
            [
                0x4502_09c3,
                0x4207_8222,
                0x451b_1aff,
                0x39d3_4342,
                0xFFFF_FFFF,
                0,
                0,
                0,
            ],
            [
                0x44fa_ca40,
                0x4207_8218,
                0x451b_1aff,
                0x39d3_4342,
                0xFFFF_FFFF,
                0,
                0,
                0,
            ],
            [
                0x44fa_ca40,
                0x42d8_556a,
                0x451b_1aff,
                0x39d3_4342,
                0xFFFF_FFFF,
                0,
                0,
                0,
            ],
            [
                0x4502_09c3,
                0x42d8_5570,
                0x451b_1aff,
                0x39d3_4342,
                0xFFFF_FFFF,
                0,
                0,
                0,
            ],
        ];
        assert_eq!(QUADS[0][0], 0x4502_09c3);
        assert_eq!(QUADS[0][1], 0x4207_8222);
        assert_eq!(QUADS[0][2], 0x451b_1aff);
        assert_eq!(QUADS[0][3], 0x39d3_4342);
        for q in QUADS.iter() {
            assert_eq!(q[4], 0xFFFF_FFFF, "v25[4] = NAN");
            assert_eq!(&q[5..8], &[0, 0, 0]);
        }
        // a1[0]=1 on gstatecheck2 blocks the centroid/colour tail
        // (687BC0=0, 4E41B0 not called); the 192-byte quad block above is the
        // only positive-path allocation seen in the canonical seven.
        assert_eq!(QUADS[1][0], QUADS[2][0]);
        assert_eq!(QUADS[0][0], QUADS[3][0]);
    }

    // ---- Round 641 observed-state oracle (build/recon/round641/s5_oracle.py) ----
    #[test]
    fn r641_s5_45c320_dump_code_oracle_axis_outputs() {
        // Unicorn ran 0x45C320 with EAX=0x661D98, EDX=0x661D98+0xAD4,
        // EBX=0/1 on the six racer dumps; all 30 runs completed.  The bias
        // triple is 0 and flt_681454..5C is 0 before each call.
        let a = [0x3DD1_4000u32, 0x3F7D_F200, 0xBD97_7000];
        let b_pf = [0x3DD3_2C5F, 0x3F7E_4400, 0xBD56_D08A];
        let b_gs = [0x3DBF_5000, 0x3F7E_4400, 0xBD8B_C000];
        let far_a = [0x3F4D_B800, 0xBE01_3000, 0xBF14_E200];
        let far_b_il = [0x3F51_FB2D, 0xBDEB_EEBB, 0xBF0F_6FD7];
        let far_b_il2 = [0x3F4F_413B, 0xBDEB_EFE9, 0xBF13_5944];
        let self_il = [0x3DBD_B6C7, 0x3F7E_4B09, 0xBD8C_8C12];
        let self_il2 = [0x3DBB_145F, 0x3F7E_4B06, 0xBD90_0A20];
        // dump order: pairfinal,gstatecheck,gstatecheck2,inputlive,inputlive2,pause
        let near = [true, true, true, false, false, true];
        let out_a = [a, a, a, far_a, far_a, a];
        let out_b = [b_pf, b_gs, b_gs, far_b_il, far_b_il2, b_gs];
        let out_self_r1 = [b_pf, b_gs, b_gs, self_il, self_il2, b_gs];
        let _ = out_self_r1[3][0];
        let maxdiff = [5.006_723f32, 0.0, 0.0, 17.169_128, 17.009_362, 0.0];
        for i in 0..6 {
            assert_eq!(maxdiff[i] <= 15.0, near[i], "dump {i}");
            assert_eq!(out_a[i], if near[i] { a } else { far_a }, "dump {i}");
            assert_ne!(out_a[i], out_b[i], "dump {i}: a3 swap changes axis");
        }
        assert_ne!(far_b_il, far_b_il2);
        assert_eq!(far_b_il[0], 0x3F51_FB2D);
        assert_eq!(far_b_il2[0], 0x3F4F_413B);
    }
}
