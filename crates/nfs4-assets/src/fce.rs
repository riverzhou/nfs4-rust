//! `FCE` car / prop meshes.
//!
//! Modern files use an 8248-byte header (`0x2038`); `GAMEART/COP1..4.FCE`
//! use a legacy 7940-byte header with shifted fields.  After the header come
//! vertex, normal and 56-byte triangle tables. Vertices are `float[3]`,
//! triangles reference *part-local* vertex indices; the absolute index is
//! `partFirstVertIndices[part] + v[i]`.
//!
//! The format is shared by car bodies (`car.fce`), dashboards (`dash.fce`) and
//! props (`GAMEART/*.FCE`). The magic differs between files, so it is not used
//! for validation.

use crate::AssetError;

pub const FCE_HEADER_SIZE: usize = 8248;
/// Legacy FCE header used by `GAMEART/COP1..4.FCE` (308 bytes shorter; the
/// leading count block is at +4..+24 and later fields shift by -36).
pub const FCE_LEGACY_HEADER_SIZE: usize = 7940;
pub const FCE_TRIANGLE_SIZE: usize = 56;

fn layout_shape_ok(bytes: &[u8], legacy: bool) -> bool {
    let read = |off: usize| -> Option<u32> {
        let b = bytes.get(off..off + 4)?;
        Some(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    };
    let field = |modern: usize| if legacy { modern - 36 } else { modern };
    let (nt_off, nv_off, vo_off, no_off, to_off) = if legacy {
        (4, 8, 16, 20, 24)
    } else {
        (8, 12, 20, 24, 28)
    };
    let header_size = if legacy {
        FCE_LEGACY_HEADER_SIZE
    } else {
        FCE_HEADER_SIZE
    };
    let Some(nt) = read(nt_off).map(|v| v as usize) else {
        return false;
    };
    let Some(nv) = read(nv_off).map(|v| v as usize) else {
        return false;
    };
    let Some(vo) = read(vo_off).map(|v| v as usize) else {
        return false;
    };
    let Some(no) = read(no_off).map(|v| v as usize) else {
        return false;
    };
    let Some(to) = read(to_off).map(|v| v as usize) else {
        return false;
    };
    if nt > 1_000_000 || nv > 1_000_000 {
        return false;
    }
    let Some(parts) = read(field(284)).map(|v| v as usize) else {
        return false;
    };
    if parts > 64 {
        return false;
    }
    let fits = |off: usize, len: usize| {
        header_size
            .checked_add(off)
            .and_then(|x| x.checked_add(len))
            .is_some_and(|end| end <= bytes.len())
    };
    fits(vo, nv.saturating_mul(12))
        && fits(no, nv.saturating_mul(12))
        && fits(to, nt.saturating_mul(FCE_TRIANGLE_SIZE))
}

#[derive(Debug, Clone, Default)]
pub struct FcePart {
    pub name: String,
    pub first_vertex: u32,
    pub vertex_count: u32,
    pub first_triangle: u32,
    pub triangle_count: u32,
    pub position: [f32; 3],
}

#[derive(Debug, Clone, Copy)]
pub struct FceTriangle {
    pub texture_page: u32,
    /// Absolute vertex indices (already offset by the part base).
    pub v: [u32; 3],
    pub uv: [[f32; 2]; 3],
    /// Alternate UV layout (interleaved U,V per corner), kept for comparison
    /// with the documented U0,U1,U2,V0,V1,V2 packing.
    pub uv_interleaved: [[f32; 2]; 3],
    pub flags: u32,
}

#[derive(Debug, Clone, Default)]
pub struct Fce {
    pub vertices: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub triangles: Vec<FceTriangle>,
    pub parts: Vec<FcePart>,
    pub dummies: Vec<[f32; 3]>,
    /// Round 659: the 64-byte ASCII name of each dummy (header +2600 + 64*i),
    /// e.g. `:LICENSE_EURO` used by `sub_507900`'s plate anchor lookup.
    pub dummy_names: Vec<String>,
    pub texture_pages: u32,
    /// FCE header +0x4c: half-width of the model's shadow box (Round 663).
    /// Together with `shadow_height` (+0x50) and `shadow_half_length` (+0x54)
    /// these drive the five per-racer slot-11 car shadow quads; verified
    /// against the tick451 v4 vertex buffer (LDIA 1.0/0.6291/2.235).
    pub shadow_half_width: f32,
    pub shadow_height: f32,
    pub shadow_half_length: f32,
}

fn u32_at(b: &[u8], o: usize) -> Result<u32, AssetError> {
    b.get(o..o + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
        .ok_or(AssetError::Truncated)
}

fn f32_at(b: &[u8], o: usize) -> Result<f32, AssetError> {
    b.get(o..o + 4)
        .map(|s| f32::from_le_bytes([s[0], s[1], s[2], s[3]]))
        .ok_or(AssetError::Truncated)
}

fn name_at(b: &[u8], o: usize) -> String {
    let raw = &b[o..(o + 64).min(b.len())];
    let end = raw.iter().position(|&c| c == 0).unwrap_or(raw.len());
    String::from_utf8_lossy(&raw[..end]).trim().to_string()
}

pub fn parse(bytes: &[u8]) -> Result<Fce, AssetError> {
    if bytes.len() < 32 {
        return Err(AssetError::Truncated);
    }
    let legacy = !layout_shape_ok(bytes, false) && layout_shape_ok(bytes, true);
    let header_size = if legacy {
        FCE_LEGACY_HEADER_SIZE
    } else {
        FCE_HEADER_SIZE
    };
    if bytes.len() < header_size + 64 {
        return Err(AssetError::Truncated);
    }
    let field = |modern: usize| if legacy { modern - 36 } else { modern };
    let n_triangles = u32_at(bytes, if legacy { 4 } else { 8 })? as usize;
    let n_vertices = u32_at(bytes, if legacy { 8 } else { 12 })? as usize;
    let texture_pages = u32_at(bytes, if legacy { 12 } else { 16 })?;
    let vert_off = u32_at(bytes, if legacy { 16 } else { 20 })? as usize;
    let norm_off = u32_at(bytes, if legacy { 20 } else { 24 })? as usize;
    let tri_off = u32_at(bytes, if legacy { 24 } else { 28 })? as usize;
    let n_parts_raw = u32_at(bytes, field(284))? as usize;
    if n_parts_raw > 64 {
        return Err(AssetError::BadValue("FCE part count"));
    }
    let n_parts = n_parts_raw;
    let shadow_half_width = f32_at(bytes, field(0x4c))?;
    let shadow_height = f32_at(bytes, field(0x50))?;
    let shadow_half_length = f32_at(bytes, field(0x54))?;
    if n_vertices > 1_000_000 || n_triangles > 1_000_000 {
        return Err(AssetError::BadValue("FCE table sizes"));
    }
    let vertex_start = header_size + vert_off;
    let normal_start = header_size + norm_off;
    let tri_start = header_size + tri_off;
    if tri_start + n_triangles * FCE_TRIANGLE_SIZE > bytes.len() {
        return Err(AssetError::Truncated);
    }

    let mut vertices = Vec::with_capacity(n_vertices);
    for i in 0..n_vertices {
        let o = vertex_start + i * 12;
        vertices.push([
            f32_at(bytes, o)?,
            f32_at(bytes, o + 4)?,
            f32_at(bytes, o + 8)?,
        ]);
    }
    let mut normals = Vec::with_capacity(n_vertices);
    for i in 0..n_vertices {
        let o = normal_start + i * 12;
        normals.push([
            f32_at(bytes, o)?,
            f32_at(bytes, o + 4)?,
            f32_at(bytes, o + 8)?,
        ]);
    }

    let mut parts = Vec::with_capacity(n_parts);
    for p in 0..n_parts {
        let first_vertex = u32_at(bytes, field(1056) + 4 * p)?;
        let vertex_count = u32_at(bytes, field(1312) + 4 * p)?;
        let first_triangle = u32_at(bytes, field(1568) + 4 * p)?;
        let triangle_count = u32_at(bytes, field(1824) + 4 * p)?;
        parts.push(FcePart {
            name: name_at(bytes, field(3624) + p * 64),
            first_vertex,
            vertex_count,
            first_triangle,
            triangle_count,
            position: [
                f32_at(bytes, field(288) + 12 * p)?,
                f32_at(bytes, field(288) + 12 * p + 4)?,
                f32_at(bytes, field(288) + 12 * p + 8)?,
            ],
        });
    }

    // Retail `COP1.FCE`..`COP4.FCE` use the legacy 7940-byte header and are
    // fully described by the normal part table.  Keep a synthetic part only
    // for a genuinely part-less modern/legacy mesh.
    if parts.is_empty() && n_triangles > 0 {
        parts.push(FcePart {
            name: "implicit".to_string(),
            first_vertex: 0,
            vertex_count: n_vertices as u32,
            first_triangle: 0,
            triangle_count: n_triangles as u32,
            position: [0.0; 3],
        });
    }

    let mut triangles = Vec::with_capacity(n_triangles);
    // Map each triangle to its owning part (tables are contiguous, but clamp
    // against the real triangle count).  A triangle not claimed by any part
    // must not silently borrow part 0's vertex base.
    let mut part_of_tri = vec![None::<usize>; n_triangles];
    for (pi, part) in parts.iter().enumerate() {
        let a = (part.first_triangle as usize).min(n_triangles);
        let b = a
            .saturating_add(part.triangle_count as usize)
            .min(n_triangles);
        for slot in &mut part_of_tri[a..b] {
            *slot = Some(pi);
        }
    }
    for t in 0..n_triangles {
        let o = tri_start + t * FCE_TRIANGLE_SIZE;
        let texture_page = u32_at(bytes, o)?;
        let local = [
            u32_at(bytes, o + 4)?,
            u32_at(bytes, o + 8)?,
            u32_at(bytes, o + 12)?,
        ];
        let part = part_of_tri[t]
            .and_then(|pi| parts.get(pi))
            .ok_or(AssetError::BadValue("FCE triangle has no owning part"))?;
        let base = part.first_vertex;
        let flags = u32_at(bytes, o + 28)?;
        let uv = [
            [f32_at(bytes, o + 32)?, f32_at(bytes, o + 44)?],
            [f32_at(bytes, o + 36)?, f32_at(bytes, o + 48)?],
            [f32_at(bytes, o + 40)?, f32_at(bytes, o + 52)?],
        ];
        let uv_interleaved = [
            [f32_at(bytes, o + 32)?, f32_at(bytes, o + 36)?],
            [f32_at(bytes, o + 40)?, f32_at(bytes, o + 44)?],
            [f32_at(bytes, o + 48)?, f32_at(bytes, o + 52)?],
        ];
        let base = base as u64;
        let v = [
            base + local[0] as u64,
            base + local[1] as u64,
            base + local[2] as u64,
        ];
        if v.iter().any(|&i| i >= vertices.len() as u64) {
            return Err(AssetError::BadValue("FCE vertex index"));
        }
        let v = [v[0] as u32, v[1] as u32, v[2] as u32];
        triangles.push(FceTriangle {
            texture_page,
            v,
            uv,
            uv_interleaved,
            flags,
        });
    }

    let n_dummies = (u32_at(bytes, field(88))? as usize).min(16);
    let mut dummies = Vec::with_capacity(n_dummies);
    let mut dummy_names = Vec::with_capacity(n_dummies);
    for d in 0..n_dummies {
        let o = field(92) + d * 12;
        dummies.push([
            f32_at(bytes, o)?,
            f32_at(bytes, o + 4)?,
            f32_at(bytes, o + 8)?,
        ]);
        dummy_names.push(name_at(bytes, field(2600) + d * 64));
    }

    Ok(Fce {
        vertices,
        normals,
        triangles,
        parts,
        dummies,
        dummy_names,
        texture_pages,
        shadow_half_width,
        shadow_height,
        shadow_half_length,
    })
}

#[cfg(test)]
mod legacy_layout_tests {
    use super::*;

    #[test]
    fn retail_cop_legacy_headers_parse_when_available() {
        // Retail-only regression check: CI machines without E:\NFS4 skip it.
        let root = std::path::Path::new("E:/NFS4/DATA/GAMEART");
        for (name, want_tris) in [
            ("COP1.FCE", 658usize),
            ("COP2.FCE", 439),
            ("COP3.FCE", 537),
            ("COP4.FCE", 704),
        ] {
            let path = root.join(name);
            let Ok(bytes) = std::fs::read(&path) else {
                continue;
            };
            let fce = parse(&bytes).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            assert_eq!(fce.triangles.len(), want_tris, "{name}");
            assert_eq!(fce.parts.len(), 1, "{name}");
            assert_eq!(
                fce.parts[0].name,
                match name {
                    "COP1.FCE" => "bad ass sheriff",
                    "COP2.FCE" => "head",
                    "COP3.FCE" => "redneck_1",
                    "COP4.FCE" => "empire city cop_1",
                    _ => unreachable!(),
                }
            );
        }
    }
}
