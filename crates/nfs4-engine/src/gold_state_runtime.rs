//! Round736: runtime loader for a standard `gold_state/tickNNN` directory.
//!
//! `NFS4_GOLD_STATE_DIR` names a `gold_state/tickNNN` tree.  The engine then
//! parses `geometry/{owncar,rivals,mirror}.json` (schema
//! `nfs4-gold-state.geometry@1`, see `docs/GOLD_STATE_GEOMETRY.md`) and
//! uploads the referenced `textures/*.fsh` (SHPI / 0x7D BGRA8888) instead of
//! using the R725/R728/R729 baked Rust arrays and RDC-readback PNG shadows.
//!
//! With the env unset — or the geometry/texture tree incomplete/invalid — the
//! engine keeps its previous baked data (fallback; see `lib.rs`).  Nothing in
//! this module looks at the PNG shadows: only the standard JSON and FSH files.
//!
//! Validation is deliberately strict so a truncated or edited state cannot
//! silently render a different scene: vertex/draw counts, draw-field names,
//! index bounds, contiguous draw coverage and texture-reference indices are
//! all checked before a single byte is uploaded.

use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use serde::Deserialize;

use nfs4_gfx::thrash::Texture;

/// Schema tag of every `geometry/*.json` in the standard state tree.
pub const GEOMETRY_SCHEMA: &str = "nfs4-gold-state.geometry@1";

const DRAW_FIELDS_MESH: &[&str] = &["texture_index", "first_vertex", "vertex_count", "flags"];
const DRAW_FIELDS_MIRROR: &[&str] = &[
    "texture_index",
    "first_vertex",
    "first_index",
    "vertex_count",
    "index_count",
    "state_flags",
    "fog_divisor",
];

/// One `texture_refs[]` entry: draw column `texture_index == index` selects
/// this reference.  `fsh` is the schema's relative path from `geometry/`
/// (e.g. `../textures/tex1005.fsh`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextureRef {
    pub index: u32,
    pub resource_id: u32,
    pub fsh: String,
}

/// Non-indexed cluster (`owncar`, `rivals`): 4-column draws.
#[derive(Debug, Clone)]
pub struct MeshCluster {
    pub tick: u32,
    pub draws: Vec<[u32; 4]>,
    pub verts: Vec<[u32; 8]>,
    pub tex_refs: Vec<TextureRef>,
}

/// Indexed mirror cluster: 7-column draws + a per-draw local index stream.
#[derive(Debug, Clone)]
pub struct MirrorCluster {
    pub tick: u32,
    pub draws: Vec<[u32; 7]>,
    pub verts: Vec<[u32; 8]>,
    pub indices: Vec<u32>,
    pub tex_refs: Vec<TextureRef>,
}

/// Both mesh clusters plus the mirror cluster, all from one state tick.
#[derive(Debug, Clone)]
pub struct GoldGeometry {
    pub tick: u32,
    pub owncar: MeshCluster,
    pub rivals: MeshCluster,
    pub mirror: MirrorCluster,
}

/// A decoded FSH texture, tightly packed RGBA8 top-down (what
/// `ThrashDriver::alloc_texture` takes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedFsh {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// Loaded runtime geometry + uploaded texture handles for the active tick.
/// `*_texs` are indexed directly by the draw's `texture_index` column
/// (0 = no texture; unused/skipped slots stay `None`).
#[derive(Debug, Clone)]
pub struct GoldStateReplay {
    pub tick: u32,
    pub owncar: MeshCluster,
    pub owncar_texs: Vec<Option<Texture>>,
    pub rivals: MeshCluster,
    pub rivals_texs: Vec<Option<Texture>>,
    pub mirror: MirrorCluster,
    pub mirror_texs: Vec<Option<Texture>>,
}

#[derive(Debug, Deserialize)]
struct RawTextureRef {
    index: u32,
    resource_id: u32,
    fsh: String,
}

#[derive(Debug, Deserialize)]
struct RawCluster {
    schema: String,
    tick: u32,
    cluster: String,
    vertex_count: usize,
    draw_count: usize,
    draw_fields: Vec<String>,
    draws: Vec<Vec<u64>>,
    vertices: Vec<[u64; 8]>,
    #[serde(default)]
    indices: Vec<u64>,
    #[serde(default)]
    index_count: Option<usize>,
    #[serde(default)]
    texture_refs: Vec<RawTextureRef>,
    #[serde(default)]
    texture_ids: Vec<u64>,
}

fn to_u32(v: u64, what: &str) -> Result<u32> {
    u32::try_from(v).map_err(|_| anyhow::anyhow!("{what} value {v} exceeds u32"))
}

fn raw_vertex_rows(raw: &RawCluster) -> Result<Vec<[u32; 8]>> {
    if raw.vertices.len() != raw.vertex_count {
        bail!(
            "geometry/{}: vertex_count {} != vertices.len() {}",
            raw.cluster,
            raw.vertex_count,
            raw.vertices.len()
        );
    }
    let mut out = Vec::with_capacity(raw.vertices.len());
    for (i, row) in raw.vertices.iter().enumerate() {
        let mut v = [0u32; 8];
        for (c, &x) in row.iter().enumerate() {
            v[c] = to_u32(x, &format!("vertex[{i}][{c}]"))?;
        }
        out.push(v);
    }
    Ok(out)
}

fn raw_texture_refs(raw: &RawCluster) -> Result<Vec<TextureRef>> {
    let mut refs: Vec<TextureRef> = Vec::with_capacity(raw.texture_refs.len());
    let mut seen = std::collections::BTreeSet::new();
    for r in &raw.texture_refs {
        if !seen.insert(r.index) {
            bail!(
                "geometry/{}: duplicate texture_refs index {}",
                raw.cluster,
                r.index
            );
        }
        if r.index == 0 {
            bail!(
                "geometry/{}: texture_refs index 0 is reserved for 'no texture'",
                raw.cluster
            );
        }
        if r.index > 4096 {
            bail!(
                "geometry/{}: texture_refs index {} exceeds the 4096-slot limit",
                raw.cluster,
                r.index
            );
        }
        if !r.fsh.ends_with(".fsh") {
            bail!(
                "geometry/{}: texture_refs[{}].fsh {:?} is not a .fsh path",
                raw.cluster,
                r.index,
                r.fsh
            );
        }
        refs.push(TextureRef {
            index: r.index,
            resource_id: r.resource_id,
            fsh: r.fsh.clone(),
        });
    }
    refs.sort_by_key(|r| r.index);
    // owncar/rivals carry an extra `texture_ids` list; it must agree with
    // the FSH references (the mapping is by resource id, not by PNG name).
    if !raw.texture_ids.is_empty() {
        let ids: Vec<u32> = raw
            .texture_ids
            .iter()
            .map(|&v| to_u32(v, "texture_ids"))
            .collect::<Result<_>>()?;
        let ref_ids: Vec<u32> = refs.iter().map(|r| r.resource_id).collect();
        if ids != ref_ids {
            bail!(
                "geometry/{}: texture_ids {:?} != texture_refs resource ids {:?}",
                raw.cluster,
                ids,
                ref_ids
            );
        }
    }
    Ok(refs)
}

fn check_header(raw: &RawCluster, expected_cluster: &str, fields: &[&str]) -> Result<()> {
    if raw.schema != GEOMETRY_SCHEMA {
        bail!(
            "geometry/{expected_cluster}.json: schema {:?} != {GEOMETRY_SCHEMA:?}",
            raw.schema
        );
    }
    if raw.cluster != expected_cluster {
        bail!(
            "geometry/{expected_cluster}.json: cluster {:?} != {expected_cluster:?}",
            raw.cluster
        );
    }
    if raw.draws.len() != raw.draw_count {
        bail!(
            "geometry/{expected_cluster}.json: draw_count {} != draws.len() {}",
            raw.draw_count,
            raw.draws.len()
        );
    }
    let got: Vec<&str> = raw.draw_fields.iter().map(String::as_str).collect();
    if got != fields {
        bail!(
            "geometry/{expected_cluster}.json: draw_fields {:?} != expected {:?}",
            got,
            fields
        );
    }
    Ok(())
}

/// Parse a non-indexed `owncar` / `rivals` geometry JSON document.
pub fn parse_mesh(bytes: &[u8], expected_cluster: &str) -> Result<MeshCluster> {
    let raw: RawCluster = serde_json::from_slice(bytes).with_context(|| {
        format!("parse geometry/{expected_cluster}.json (schema {GEOMETRY_SCHEMA})")
    })?;
    check_header(&raw, expected_cluster, DRAW_FIELDS_MESH)?;
    let verts = raw_vertex_rows(&raw)?;
    let tex_refs = raw_texture_refs(&raw)?;
    // owncar/rivals use dense 1..=N texture indexes (the mirror's
    // texture_index is a slot number with gaps 13/14, so the dense check is
    // mesh-only; both are covered by the "draw index has a texture_refs
    // entry" check below).
    for (i, r) in tex_refs.iter().enumerate() {
        if r.index as usize != i + 1 {
            bail!(
                "geometry/{expected_cluster}.json: texture_refs indexes must be 1..={} in order, got {:?}",
                tex_refs.len(),
                tex_refs.iter().map(|r| r.index).collect::<Vec<_>>()
            );
        }
    }

    let mut draws = Vec::with_capacity(raw.draw_count);
    let mut cursor = 0usize;
    let mut max_tex = 0u32;
    for (i, row) in raw.draws.iter().enumerate() {
        if row.len() != 4 {
            bail!(
                "geometry/{expected_cluster}.json: draws[{i}] has {} columns, need 4",
                row.len()
            );
        }
        let mut d = [0u32; 4];
        for (c, &x) in row.iter().enumerate() {
            d[c] = to_u32(x, &format!("draws[{i}][{c}]"))?;
        }
        let (tex, first, nv) = (d[0], d[1] as usize, d[2] as usize);
        if first != cursor {
            bail!(
                "geometry/{expected_cluster}.json: draws[{i}].first_vertex {first} is not the contiguous cursor {cursor}"
            );
        }
        let end = first.checked_add(nv).ok_or_else(|| {
            anyhow::anyhow!("geometry/{expected_cluster}.json: draw vertex overflow")
        })?;
        if end > verts.len() {
            bail!(
                "geometry/{expected_cluster}.json: draws[{i}] vertex range {first}..{end} exceeds vertex_count {}",
                verts.len()
            );
        }
        if tex != 0 && !tex_refs.iter().any(|r| r.index == tex) {
            bail!(
                "geometry/{expected_cluster}.json: draws[{i}].texture_index {tex} has no texture_refs entry"
            );
        }
        max_tex = max_tex.max(tex);
        cursor = end;
        draws.push(d);
    }
    if cursor != verts.len() {
        bail!(
            "geometry/{expected_cluster}.json: draws cover {cursor} of {} vertices",
            verts.len()
        );
    }
    for r in &tex_refs {
        max_tex = max_tex.max(r.index);
    }
    let _ = max_tex;
    Ok(MeshCluster {
        tick: raw.tick,
        draws,
        verts,
        tex_refs,
    })
}

/// Parse the indexed `mirror` geometry JSON document.
pub fn parse_mirror(bytes: &[u8]) -> Result<MirrorCluster> {
    let raw: RawCluster = serde_json::from_slice(bytes)
        .context("parse geometry/mirror.json (schema nfs4-gold-state.geometry@1)")?;
    check_header(&raw, "mirror", DRAW_FIELDS_MIRROR)?;
    let verts = raw_vertex_rows(&raw)?;
    let tex_refs = raw_texture_refs(&raw)?;
    if let Some(n) = raw.index_count {
        if n != raw.indices.len() {
            bail!(
                "geometry/mirror.json: index_count {n} != indices.len() {}",
                raw.indices.len()
            );
        }
    }
    let mut indices = Vec::with_capacity(raw.indices.len());
    for (i, &v) in raw.indices.iter().enumerate() {
        indices.push(to_u32(v, &format!("indices[{i}]"))?);
    }
    let mut draws = Vec::with_capacity(raw.draw_count);
    let (mut vcursor, mut icursor) = (0usize, 0usize);
    for (i, row) in raw.draws.iter().enumerate() {
        if row.len() != 7 {
            bail!(
                "geometry/mirror.json: draws[{i}] has {} columns, need 7",
                row.len()
            );
        }
        let mut d = [0u32; 7];
        for (c, &x) in row.iter().enumerate() {
            d[c] = to_u32(x, &format!("draws[{i}][{c}]"))?;
        }
        let (tex, fv, fi, nv, ni) = (
            d[0],
            d[1] as usize,
            d[2] as usize,
            d[3] as usize,
            d[4] as usize,
        );
        if fv != vcursor || fi != icursor {
            bail!(
                "geometry/mirror.json: draws[{i}] ranges ({fv},{fi}) are not the contiguous cursors ({vcursor},{icursor})"
            );
        }
        let vend = fv
            .checked_add(nv)
            .ok_or_else(|| anyhow::anyhow!("geometry/mirror.json: vertex range overflow"))?;
        let iend = fi
            .checked_add(ni)
            .ok_or_else(|| anyhow::anyhow!("geometry/mirror.json: index range overflow"))?;
        if vend > verts.len() {
            bail!(
                "geometry/mirror.json: draws[{i}] vertex range {fv}..{vend} exceeds vertex_count {}",
                verts.len()
            );
        }
        if iend > indices.len() {
            bail!(
                "geometry/mirror.json: draws[{i}] index range {fi}..{iend} exceeds index_count {}",
                indices.len()
            );
        }
        for (j, &idx) in indices[fi..iend].iter().enumerate() {
            if idx as usize >= nv {
                bail!(
                    "geometry/mirror.json: draws[{i}] indices[{j}] = {idx} is outside its {nv} local vertices"
                );
            }
        }
        if tex != 0 && !tex_refs.iter().any(|r| r.index == tex) {
            bail!("geometry/mirror.json: draws[{i}].texture_index {tex} has no texture_refs entry");
        }
        vcursor = vend;
        icursor = iend;
        draws.push(d);
    }
    if vcursor != verts.len() {
        bail!(
            "geometry/mirror.json: draws cover {vcursor} of {} vertices",
            verts.len()
        );
    }
    if icursor != indices.len() {
        bail!(
            "geometry/mirror.json: draws cover {icursor} of {} indices",
            indices.len()
        );
    }
    Ok(MirrorCluster {
        tick: raw.tick,
        draws,
        verts,
        indices,
        tex_refs,
    })
}

/// Read the standard state's `geometry/{owncar,rivals,mirror}.json`.
/// `expected_tick` (the engine's `NFS4_R725_MIRROR_TICK` selection) must
/// agree with the `tick` field of all three documents.
pub fn load_geometry(state_dir: &Path, expected_tick: Option<u32>) -> Result<GoldGeometry> {
    let geom_dir = state_dir.join("geometry");
    let read = |name: &str| -> Result<Vec<u8>> {
        let p = geom_dir.join(name);
        std::fs::read(&p).with_context(|| format!("read {}", p.display()))
    };
    let owncar = parse_mesh(&read("owncar.json")?, "owncar")
        .with_context(|| format!("{}", geom_dir.join("owncar.json").display()))?;
    let rivals = parse_mesh(&read("rivals.json")?, "rivals")
        .with_context(|| format!("{}", geom_dir.join("rivals.json").display()))?;
    let mirror = parse_mirror(&read("mirror.json")?)
        .with_context(|| format!("{}", geom_dir.join("mirror.json").display()))?;
    for (name, tick) in [
        ("owncar", owncar.tick),
        ("rivals", rivals.tick),
        ("mirror", mirror.tick),
    ] {
        if tick != owncar.tick {
            bail!(
                "geometry/*.json tick mismatch: owncar={} {name}={tick}",
                owncar.tick
            );
        }
        let _ = name;
    }
    if let Some(want) = expected_tick {
        if owncar.tick != want {
            bail!(
                "geometry tick {} does not match the active replay tick {want}",
                owncar.tick
            );
        }
    }
    Ok(GoldGeometry {
        tick: owncar.tick,
        owncar,
        rivals,
        mirror,
    })
}

/// Resolve a `texture_refs[].fsh` path (relative to `geometry/`) and require
/// that it stays inside the state directory.
pub fn resolve_fsh_path(state_dir: &Path, fsh: &str) -> Result<PathBuf> {
    let root = std::fs::canonicalize(state_dir)
        .with_context(|| format!("canonicalize state dir {}", state_dir.display()))?;
    let candidate = state_dir.join("geometry").join(fsh);
    let resolved = std::fs::canonicalize(&candidate)
        .with_context(|| format!("resolve FSH {}", candidate.display()))?;
    if !resolved.starts_with(&root) {
        bail!(
            "texture_refs fsh {:?} resolves outside the state directory {}",
            fsh,
            root.display()
        );
    }
    Ok(resolved)
}

/// Decode a gold-state FSH (single-entry SHPI, 0x7D BGRA8888) to RGBA8.
/// The parser in `nfs4-assets` is the same one used for the game's archives;
/// 0x7D is required because the state schema promises lossless 8-bit texels.
pub fn read_fsh(path: &Path) -> Result<DecodedFsh> {
    let bytes = std::fs::read(path).with_context(|| format!("read FSH {}", path.display()))?;
    let archive = nfs4_assets::fsh::parse(&bytes)
        .with_context(|| format!("parse FSH {} as SHPI", path.display()))?;
    if archive.len() != 1 {
        bail!(
            "FSH {} has {} entries (standard state textures are single-entry)",
            path.display(),
            archive.len()
        );
    }
    let img = archive
        .image(0)
        .with_context(|| format!("FSH {} entry 0 is not a decodable bitmap", path.display()))?;
    if img.format != nfs4_assets::fsh::FshImage::ENCODE_FORMAT {
        bail!(
            "FSH {} entry 0 format 0x{:02x} is not the standard 0x7D BGRA8888",
            path.display(),
            img.format
        );
    }
    let want = img.width as usize * img.height as usize * 4;
    if img.rgba.len() != want {
        bail!(
            "FSH {} entry 0 decodes to {} RGBA bytes, expected {want}",
            path.display(),
            img.rgba.len()
        );
    }
    Ok(DecodedFsh {
        width: img.width,
        height: img.height,
        rgba: img.rgba.clone(),
    })
}

/// Number of texture slots needed for a cluster: the largest texture index
/// referenced by a draw or `texture_refs`, plus one (slot 0 is "no texture").
pub fn texture_slot_count(refs: &[TextureRef], max_draw_tex: u32) -> usize {
    let mut max = max_draw_tex;
    for r in refs {
        max = max.max(r.index);
    }
    max as usize + 1
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{retail_hud_mirror_r725_data, retail_owncar_r725_data, retail_rival_r725_data};

    fn gold(tick: u32) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../gold_state")
            .join(format!("tick{tick}"))
    }

    #[test]
    fn owncar_json_matches_the_baked_r725_words_bit_for_bit() {
        for (tick, draws, verts, ids) in [
            (
                451,
                &retail_owncar_r725_data::DRAWS_451[..],
                &retail_owncar_r725_data::VERTS_451[..],
                &retail_owncar_r725_data::TEX_IDS_451[..],
            ),
            (
                640,
                &retail_owncar_r725_data::DRAWS_640[..],
                &retail_owncar_r725_data::VERTS_640[..],
                &retail_owncar_r725_data::TEX_IDS_640[..],
            ),
        ] {
            let bytes = std::fs::read(gold(tick).join("geometry/owncar.json")).unwrap();
            let c = parse_mesh(&bytes, "owncar").unwrap();
            assert_eq!(c.tick, tick);
            assert_eq!(c.draws, draws, "owncar draws tick{tick}");
            assert_eq!(c.verts, verts, "owncar verts tick{tick}");
            let ref_ids: Vec<u32> = c.tex_refs.iter().map(|r| r.resource_id).collect();
            assert_eq!(ref_ids, ids, "owncar texture ids tick{tick}");
            assert_eq!(c.tex_refs.len(), 6);
        }
    }

    #[test]
    fn rivals_640_json_matches_the_baked_r725_words_bit_for_bit() {
        let bytes = std::fs::read(gold(640).join("geometry/rivals.json")).unwrap();
        let c = parse_mesh(&bytes, "rivals").unwrap();
        assert_eq!(c.tick, 640);
        assert_eq!(c.draws, &retail_rival_r725_data::RIVAL_DRAWS_640[..]);
        assert_eq!(c.verts, &retail_rival_r725_data::RIVAL_VERTS_640[..]);
        let ref_ids: Vec<u32> = c.tex_refs.iter().map(|r| r.resource_id).collect();
        assert_eq!(ref_ids, &retail_rival_r725_data::RIVAL_TEX_IDS_640[..]);
    }

    #[test]
    fn mirror_json_matches_the_baked_r725_words_bit_for_bit() {
        for (tick, draws, verts, indices) in [
            (
                451,
                &retail_hud_mirror_r725_data::DRAWS_451[..],
                &retail_hud_mirror_r725_data::VERTS_451[..],
                &retail_hud_mirror_r725_data::INDICES_451[..],
            ),
            (
                640,
                &retail_hud_mirror_r725_data::DRAWS_640[..],
                &retail_hud_mirror_r725_data::VERTS_640[..],
                &retail_hud_mirror_r725_data::INDICES_640[..],
            ),
        ] {
            let bytes = std::fs::read(gold(tick).join("geometry/mirror.json")).unwrap();
            let c = parse_mirror(&bytes).unwrap();
            assert_eq!(c.tick, tick);
            assert_eq!(c.draws, draws, "mirror draws tick{tick}");
            assert_eq!(c.verts, verts, "mirror verts tick{tick}");
            assert_eq!(c.indices, indices, "mirror indices tick{tick}");
            // 31 slots are referenced; the table still spans the old slot
            // numbering 1..=33 (slots 13 and 14 do not exist in either tick).
            assert_eq!(c.tex_refs.len(), 31);
            assert_eq!(c.tex_refs.last().map(|r| r.index), Some(33));
            assert!(c.tex_refs.iter().all(|r| r.index != 13 && r.index != 14));
        }
    }

    #[test]
    fn rival_451_json_is_complete_and_well_formed() {
        let bytes = std::fs::read(gold(451).join("geometry/rivals.json")).unwrap();
        let c = parse_mesh(&bytes, "rivals").unwrap();
        assert_eq!(c.tick, 451);
        assert_eq!(c.draws.len(), 33);
        assert_eq!(c.verts.len(), 16800);
        assert_eq!(c.tex_refs.len(), 10);
    }

    #[test]
    fn both_ticks_load_and_every_referenced_fsh_is_decodable() {
        for tick in [451, 640] {
            let dir = gold(tick);
            let g = load_geometry(&dir, Some(tick)).unwrap();
            let mut n = 0usize;
            for refs in [
                &g.owncar.tex_refs[..],
                &g.rivals.tex_refs[..],
                &g.mirror.tex_refs[..],
            ] {
                for r in refs {
                    let p = resolve_fsh_path(&dir, &r.fsh).unwrap();
                    let f = read_fsh(&p).unwrap();
                    assert_eq!(f.rgba.len(), f.width as usize * f.height as usize * 4);
                    assert!(f.width > 0 && f.height > 0);
                    n += 1;
                }
            }
            assert!(n > 0, "no textures referenced for tick{tick}");
        }
    }

    #[test]
    fn tick_mismatch_is_rejected() {
        let e = load_geometry(&gold(451), Some(640)).unwrap_err();
        assert!(format!("{e:#}").contains("does not match"), "{e:#}");
    }

    #[test]
    fn rejects_truncated_vertex_list_and_out_of_range_index() {
        let bytes = std::fs::read(gold(451).join("geometry/owncar.json")).unwrap();
        let mut v: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        v["vertices"].as_array_mut().unwrap().pop();
        let e = parse_mesh(&serde_json::to_vec(&v).unwrap(), "owncar").unwrap_err();
        assert!(format!("{e:#}").contains("vertex_count"), "{e:#}");

        let mut m: serde_json::Value =
            serde_json::from_slice(&std::fs::read(gold(451).join("geometry/mirror.json")).unwrap())
                .unwrap();
        m["indices"][0] = serde_json::json!(9999);
        let e = parse_mirror(&serde_json::to_vec(&m).unwrap()).unwrap_err();
        assert!(format!("{e:#}").contains("outside its"), "{e:#}");
    }
}
