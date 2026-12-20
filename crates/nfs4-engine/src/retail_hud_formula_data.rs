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

fn indices(nv: usize) -> Vec<u32> {
    match nv {
        4 => vec![0, 1, 2, 0, 2, 3],
        3 => vec![0, 1, 2],
        16 => (0u32..4)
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
pub fn main_vertices(row: usize) -> Option<FormulaDraw> {
    let (vertices, nv) = match row {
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
pub fn mirror_vertices(row: usize) -> Option<FormulaDraw> {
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
    fn formula_rows_leave_other_hud_rows_untouched() {
        assert!(main_vertices(168).is_none());
        assert!(main_vertices(174).is_none());
        assert!(mirror_vertices(181).is_none());
        assert!(mirror_vertices(184).is_none());
        assert_eq!(main_data::DRAW_COUNT, 221);
        assert_eq!(mirror_data::DRAW_COUNT, 184);
    }
}
